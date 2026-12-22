"""The JSON interface of both engines, asked the same things: every answer must be the same (docs/RUST_PORT_PLAN.md, phase 5).

    python tools/parity/api.py --exe engine/target/release/waveform-engine.exe --songs <songs folder> [--songs ...] [--quick]

Each engine works in a copy of its own in a temp folder (its settings, its caches, its lyrics); the songs are only read. Python's
is called in this process, Rust's as the app calls it. --quick: three songs instead of all for the timelines and the colours.
Neither finds the speech model: "time" would otherwise listen to the song, for minutes, on every core.
"""
import argparse, functools, io, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path
import numpy as np

SRC = Path(__file__).resolve().parents[2]
print = functools.partial(print, flush=True)


def make_root(at: Path, songs: Path) -> Path:
    for name in ("stviz", "shaders", "assets"):
        shutil.copytree(SRC / name, at / name, ignore=shutil.ignore_patterns("__pycache__"))
    for name in ("config.toml", "palettes.json"):
        shutil.copy2(SRC / name, at / name)
    toml = (at / "config.toml").read_text(encoding="utf-8")
    toml = re.sub(r"^songs_dir\s*=.*$", lambda m: f"songs_dir = '{songs}'", toml, count=1, flags=re.M)
    (at / "config.toml").write_text(toml, encoding="utf-8")
    return at


def lines(text: str) -> list:
    return [json.loads(l) for l in text.splitlines() if l.strip()]


class Python:
    def __init__(self, root: Path):
        sys.path.insert(0, str(root))
        from stviz import api
        assert Path(api.__file__).is_relative_to(root), api.__file__
        self.api, self.root = api, root

    def ask(self, cmd: str, req) -> tuple:
        f = self.root / "request.json"
        f.write_text(req if isinstance(req, str) else json.dumps(req), encoding="utf-8")
        keep, sys.stdout = sys.stdout, io.StringIO()
        try:
            code = self.api.main([cmd] if cmd == "info" else [cmd, str(f)])
            return code, lines(sys.stdout.getvalue())
        finally:
            sys.stdout = keep


class Rust:
    def __init__(self, root: Path, exe: str):
        self.root, self.exe = root, str(Path(exe).resolve())

    def ask(self, cmd: str, req) -> tuple:
        data = b"" if req is None else (req if isinstance(req, str) else json.dumps(req)).encode()
        r = subprocess.run([self.exe, "api", cmd], input=data, capture_output=True, cwd=self.root)
        return r.returncode, lines(r.stdout.decode("utf-8"))


def differences(a, b, at="") -> list:
    if isinstance(a, dict) and isinstance(b, dict):
        if list(a) != list(b):
            return [f"{at}: keys {list(a)} / {list(b)}"]
        return [d for k in a for d in differences(a[k], b[k], f"{at}.{k}")]
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            return [f"{at}: {len(a)} / {len(b)} entries"]
        return [d for k, (x, y) in enumerate(zip(a, b)) for d in differences(x, y, f"{at}[{k}]")]
    same = a == b and type(a) is type(b)
    return [] if same else [f"{at}: {str(a)[:160]!r} / {str(b)[:160]!r}"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--exe", required=True); ap.add_argument("--songs", action="append", required=True); ap.add_argument("--quick", action="store_true")
    a = ap.parse_args()
    bad = asked = 0
    for folder in a.songs:
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as d:
            d = Path(d)
            os.environ["LOCALAPPDATA"] = str(d)                      # where the speech model would be
            py, rs = Python(make_root(d / "p", Path(folder))), Rust(make_root(d / "r", Path(folder)), a.exe)

            def plain(answer, root: Path):
                """The answer without what must differ: its folder's name, the space left on the drive, the program's name."""
                text = json.dumps(answer, ensure_ascii=False).replace(json.dumps(str(root))[1:-1], "<root>")
                text = text.replace("(python -m stviz.api)", "(waveform-engine api)")            # the program's own name
                return json.loads(re.sub(r'"(free_bytes|to_fetch)": \d+', r'"\1": 0', text))     # (the speech library's download is smaller)

            def ask(cmd, req=None, loose=False):
                nonlocal bad, asked
                one, two = plain(py.ask(cmd, req), py.root), plain(rs.ask(cmd, req), rs.root)
                asked += 1
                if loose:                                            # the words of an error in the request's JSON are each language's own
                    one, two = [[c, [o.get("event") for o in out]] for c, out in (one, two)]
                diff = differences(one, two)
                if diff:
                    bad += 1
                    print(f"DIFFERENT {cmd} {json.dumps(req)[:150]}")
                    for line in diff[:6]:
                        print("   ", line)
                return one[1]

            songs = [s["title"] for s in ask("info")[0]["songs"]]
            some = songs[:3] if a.quick else songs
            print(f"{folder}: {len(songs)} songs")
            for t in some:
                ask("timeline", {"song": t})
                ask("colors", {"song": t})
                ask("lyrics", {"song": t})
            for t in some[:2]:
                tl = ask("timeline", {"song": t, "points": 333})[0]
                entries = [f["t"] if f["main"] else f"{f['t']:.3f} soft" for f in tl["found"]]
                kept = [{k: f[k] for k in ("t", "tick", "end", "next")} for f in tl["found"]]
                ask("drops", {"song": t, "drops": entries, "kept": kept, "file": tl["file"]})
                ask("timeline", {"song": t})
                ask("drops", {"song": t, "drops": [61.5, "45.25 soft", 12], "kept": kept})
                ask("info")
                for want in ([99999], [-1], ["x soft"], [True], "no", [tl["last"]], [round(tl["last"] + 0.4, 3)], ["7.0004 SOFT"], [], None):
                    ask("drops", {"song": t, "drops": want})
                own = {"from": "ember", "hue": 30, "vivid": 1.2, "stops": [None, None, "#FF0000", None, None], "react": {"flash": 0}}
                for c in (own, {**own, "equalizer": True}, {**own, "equalizer": "on"}, {"badge": "cover"}, {"hue": 0, "vivid": 1}, {"glow": 1}, {"react": {"zoom": 1}}, None):
                    ask("colors", {"song": t, "set": c})
                words = "[Chorus]\nFirst line here (oh)\n\nSecond line\nBreak the silence"
                hand = [{"t0": 10.0, "text": "First line here (oh)", "words": [10.0, 10.4, 10.9, 11.2], "end": 11.6}, {"t0": None, "text": "Second line", "check": "odd"},
                        {"t0": 20, "text": "Break the silence", "out": True}]
                for r in ({"text": words}, {"on": False}, {"style": "rise"}, {"style": "halo"}, {"style": None}, {"skip_parens": True}, {"skip_parens": False}, {"on": "x"},
                          {"timing": {"lines": hand}}, {"timing": {"lines": []}}, {"timing": 3}, {"text": words.replace("Second line", "Second lines\nNew")}, {"text": words + "\n\n"},
                          {"forget_timing": True}, {"text": "[00:10.00]First\n[00:14.5]Second <00:15.00>line\n[re:x]"}, {"timing": {"lines": hand}}, {"forget_timing": True},
                          {"time": True}, {"text": ""}, {"time": True}):
                    ask("lyrics", {"song": t, **r})
                ask("info")
                for start, seconds in ((20, 3), (0, 1800), (-4, 0.1)):
                    out = [e.root / "clip.wav" for e in (py, rs)]
                    for e, o in zip((py, rs), out):
                        e.ask("audio", {"song": t, "start": start, "seconds": seconds, "out": str(o)})
                    asked += 1
                    if out[0].read_bytes() != out[1].read_bytes():
                        bad += 1
                        print(f"DIFFERENT audio {t} {start} {seconds}")
            # pictures: a look's variation by its seed, the ring that goes with it, a kept look's own ring and colours
            looks = [v["id"] for v in ask("info")[0]["visuals"]]
            for t in some[:2]:
                items = [{"look": l, "at": "groove", "seed": s} for l in looks for s in (0.0, 0.4821)] + [{"look": l, "at": 30} for l in looks[:6]] + \
                        [{"look": "clouds", "at": "drop", "seed": 0.7, "ring": r} for r in ("circle_spikes", "bars", "gone", None)] + \
                        [{"look": "emblem", "at": "calm", "palette": c, "seed": 0.12345} for c in ("cover", "emblem", "ember")] + \
                        [{"look": "ocean", "at": "calm", "seed": x} for x in (2, "0.5", True, 1)]
                if a.quick:
                    items = items[-26:]
                got = []
                for e in (py, rs):
                    e.ask("settings", {"look": {"rings": {"skyline": "dots"}, "emblem_colors": "emblem"}})
                    mine = [{**it, "out": str(e.root / "pic" / f"{k}.png")} for k, it in enumerate(items)]
                    got.append(e.ask("still", {"song": t, "width": 320, "height": 180, "items": mine}))
                from PIL import Image
                for k, it in enumerate(items):
                    asked += 1
                    one, two = plain(got[0][1][k], py.root), plain(got[1][1][k], rs.root)
                    diff = differences(one, two)
                    if not diff and one["path"]:
                        x, y = (np.asarray(Image.open(e.root / "pic" / f"{k}.png").convert("RGB")).astype(int) for e in (py, rs))
                        if np.abs(x - y).max() > 1 or (x != y).mean() > 0.001:
                            diff = [f"the picture: up to {np.abs(x - y).max()} apart, {100 * (x != y).mean():.2f} % of its values"]
                    if diff:
                        bad += 1
                        print(f"DIFFERENT still {json.dumps(it)}", *diff[:3], sep="\n    ")
            for s in ({"react": {"camera": 0.5}}, {"react": {"camera": 1}}, {"react": {"camera": 9}}, {"video": {"quality": "gone"}}, {"look": {"default": "gone"}}, {"video": {"encoder": "gpu"}},
                      {"look": {"rings": {"emblem": "wave", "default_v3": 3}}}, {"look": {"rings": {"emblem": "wave"}}}, {"look": {"lyrics_style": "halo"}}, {"title": {"artist": "Ä B"}}, {"quality": {}},
                      {"added_songs": "x"}, {"output_dir": str(folder) + "/videos"}, {"output_dir": "videos", "added_songs": ["C:/no/such.wav"]}, {"songs_dir": ""}, {"video": 3}, {}):
                ask("settings", s)
                ask("info")
            for e in (py, rs):                                            # a look pinned by hand stays, whatever is saved
                u = json.loads((e.root / "user.json").read_text(encoding="utf-8"))
                (e.root / "user.json").write_text(json.dumps({**u, "look": {"pin": {some[0]: "ocean"}}}), encoding="utf-8")
            for s in ({"look": {"circle": False}}, {}):
                ask("settings", s)
            for cmd, req in (("render", {"songs": "all", "look": "ocean", "seed": 2}), ("render", {"songs": "all", "seed": "x"}), ("render", {"songs": ["No Such"]}), ("render", {"songs": 3}), ("render", {"songs": "all", "look": "nothing"}), ("render", {"songs": "all", "redo": "x"}),
                             ("render", {"songs": "new", "look": "nebula", "redo": "keep"}), ("render", {"songs": "all", "quality": "8k"}), ("render", {"songs": []}), ("timeline", {}),
                             ("timeline", {"song": "none"}), ("drops", {"song": 3}), ("still", {}), ("nothing", {}), ("speech", {}), ("encoders", {}), ("covers", {})):
                ask(cmd, req)
            ask("settings", "not json", loose=True)
            ask("settings", "[1]")
            ask("settings", "")
            (py.root / "user.json").write_text("{broken", encoding="utf-8"); (rs.root / "user.json").write_text("{broken", encoding="utf-8")
            ask("info", loose=True)
            ask("settings", {"react": {"camera": 0.5}})
            aside = [len(list(e.root.glob("user.damaged-*.json"))) for e in (py, rs)]
            if aside != [1, 1]:
                bad += 1; print("DIFFERENT damaged settings kept aside:", aside)
            sys.path.remove(str(py.root))
            for name in [m for m in sys.modules if m.split(".")[0] == "stviz"]:
                del sys.modules[name]
    print(f"{asked - bad} of {asked} answers the same")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
