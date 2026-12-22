"""The same songs rendered by both engines (docs/RUST_PORT_PLAN.md, phase 5): the same events, the same video, the same sidecar.

    python tools/parity/render.py --exe engine/target/release/waveform-engine.exe [--quality draft]

Synthetic songs only, in a temp folder. Every look is a saved one ("redo": "keep"), so both engines draw the same scene, seed and
ring; lyrics, own colours and a badge's place are among the cases. x264 gives the same stream for the same frames, so the videos'
streams are compared by their hash, and frame by frame when they differ.
"""
import argparse, functools, hashlib, json, os, re, shutil, subprocess, sys, tempfile, wave
from pathlib import Path
import numpy as np

SRC = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(SRC))
from stviz import analyze as A                                    # noqa: E402
print = functools.partial(print, flush=True)

CASES = {            # song: (seconds, saved look, its colours, its lyrics)
    "Calm Kicks": (24, {"main": "emblem", "drop": None, "circle": "circle_none", "palette": "cover", "seed": 0.25, "mood": [0.2, 0.4]}, None, None),
    "The Drop": (56, {"main": "nebula", "drop": None, "circle": "circle_none", "palette": "cover", "seed": 0.6, "mood": [0.7, 0.3]}, None, None),
    "Bars & Lyrics (x)": (30, {"main": "eclipse", "drop": None, "circle": "circle_bars", "palette": "cover", "seed": 0.9, "mood": [0.9, 0.8]}, None,
                          "[00:02.00]<00:02.00>First <00:02.40>line <00:02.90>here <00:03.50>\n[00:06.00]The second line of this song\n[00:21.00]Drop\n"),
    "Glasswing": (32, {"main": "default_v4", "drop": None, "circle": "circle_none", "palette": "cover", "seed": 0.1, "mood": [0.5, 0.5]},
                  {"from": "ember", "hue": 20.0, "react": {"camera": 1.5}, "badge": "cover"}, "[00:04.00]Sung over the wings\n[00:09.00]And gone\n"),
}


def make_root(at: Path, dir: Path) -> None:
    for name in ("stviz", "shaders", "assets"):
        shutil.copytree(SRC / name, at / name, ignore=shutil.ignore_patterns("__pycache__"))
    for name in ("config.toml", "palettes.json"):
        shutil.copy2(SRC / name, at / name)
    toml = (at / "config.toml").read_text(encoding="utf-8")
    toml = re.sub(r"^songs_dir\s*=.*$", lambda m: f"songs_dir = '{dir / 'songs'}'", toml, count=1, flags=re.M)
    (at / "config.toml").write_text(re.sub(r"^output_dir\s*=.*$", 'output_dir = "out"', toml, count=1, flags=re.M), encoding="utf-8")
    (at / "looks.json").write_text(json.dumps({t: c[1] for t, c in CASES.items()}), encoding="utf-8")
    (at / "user.json").write_text(json.dumps({"colors": {t: c[2] for t, c in CASES.items() if c[2]}}), encoding="utf-8")
    (at / "lyrics").mkdir()
    for t, c in CASES.items():
        if c[3]:
            (at / "lyrics" / f"{t}.lrc").write_text(c[3], encoding="utf-8")


def stream(path: Path, kind: str) -> bytes:
    return subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-map", f"0:{kind}", "-c", "copy", "-f", "data", "-"], capture_output=True, check=True).stdout


def frames(path: Path) -> np.ndarray:
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-vf", "scale=320:180:flags=area,format=gray", "-f", "rawvideo", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.uint8).reshape(-1, 180 * 320).astype(np.int16)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--exe", required=True); ap.add_argument("--quality", default="draft")
    a = ap.parse_args()
    bad = 0
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as d:
        d = Path(d)
        (d / "songs").mkdir()
        os.environ["LOCALAPPDATA"] = str(d)
        pcm = (np.clip(A.synth_song(), -1, 1) * 32767).astype("<i2")
        for title, case in CASES.items():
            with wave.open(str(d / "songs" / f"{title}.wav"), "wb") as w:
                w.setnchannels(2); w.setsampwidth(2); w.setframerate(48000); w.writeframes(pcm[: 48000 * case[0]].tobytes())
        said = {}
        for name, cmd in (("python", [sys.executable, "-X", "utf8", "-m", "stviz.api", "render"]), ("rust", [str(Path(a.exe).resolve()), "api", "render"])):
            root = d / name
            make_root(root, d)
            job = {"songs": list(CASES), "redo": "keep", "quality": a.quality}
            r = subprocess.run(cmd, input=json.dumps(job).encode(), capture_output=True, cwd=root, env=dict(os.environ, PYTHONPATH=str(root)))
            out = [json.loads(l) for l in r.stdout.decode("utf-8").splitlines() if l.strip()]
            if r.returncode:
                print(name, "exit", r.returncode, out[-3:], r.stderr.decode("utf-8", "replace")[-1500:])
                return 1
            took = {o["title"]: o["seconds"] for o in out if o["event"] == "done"}
            print(f"{name}: " + ", ".join(f"{t} {s:.0f} s" for t, s in took.items()))
            said[name] = out

        def told(name: str) -> list:
            """The events without what must differ: the clock, and each engine's own folder."""
            text = json.dumps([{k: v for k, v in o.items() if k not in ("free_bytes",) and not (o["event"] in ("done", "end") and k == "seconds")}
                               for o in said[name] if o["event"] != "progress"], ensure_ascii=False)
            return json.loads(text.replace(json.dumps(str(d / name))[1:-1], "<root>"))
        for one, two in zip(told("python"), told("rust")):
            if one != two:
                bad += 1
                print("DIFFERENT event\n   ", one, "\n   ", two)
        for t in CASES:
            one, two = (d / n / "out" / f"{t}.mp4" for n in ("python", "rust"))
            sides = [json.loads(p.with_suffix(".look.json").read_text(encoding="utf-8")) for p in (one, two)]
            same = [hashlib.sha256(stream(one, k)).digest() == hashlib.sha256(stream(two, k)).digest() for k in ("v", "a")]
            words = "video identical" if same[0] else "video streams differ"
            if not same[0]:
                x, y = frames(one), frames(two)
                far = np.abs(x - y) if x.shape == y.shape else None
                words += f": {x.shape[0]} / {y.shape[0]} frames" + ("" if far is None else f", up to {far.max()} of 255, mean {far.mean():.4f}, worst frame {int(far.mean(1).argmax())}")
                bad += far is None or far.mean(1).max() > 0.5
            words += ", sound identical" if same[1] else ", SOUND DIFFERS"
            words += ", sidecar the same" if sides[0] == sides[1] else f", SIDECAR DIFFERS {sides}"
            bad += (not same[1]) + (sides[0] != sides[1])
            print(f"{t}: {words}")
    print("the same" if not bad else f"{bad} differences")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
