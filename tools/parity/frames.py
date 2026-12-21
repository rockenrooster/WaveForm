r"""Phase 4's gate (docs/RUST_PORT_PLAN.md 4.2): whole frames as a video shows them, made by each engine from the song file
on, its own analysis, pictures and GPU stage: every visual at calm, groove and drop with its ring and the song's cover;
strips of 16 frames 1/60 s apart over a drop; named palettes; a song's own colours; lyrics in every style.

  python tools\parity\frames.py --song "D:\...\Song.flac" [--song ...] [--looks a,b | --looks all] [--strips a,b,c]
                                [--extras] [--res 1280x720] [--samples 4] [--fps 60] [--keep <folder>] [--exe ..]

PSNR 45 dB or more, and no channel off by more than 8 of 255. --keep writes the frames that are not identical as PNGs.
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path
from types import SimpleNamespace

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from stviz import cover, gl, looks, lyrics as L, preview  # noqa: E402

EXE = ROOT / "engine" / "target" / "release" / "waveform-engine.exe"
OUT = ROOT / ".cache" / "parity" / "frames"
LRC = "[00:{0:05.2f}]<00:{0:05.2f}>Every <00:{1:05.2f}>signal <00:{2:05.2f}>calls <00:{3:05.2f}>\n[00:{4:05.2f}]And the AV To Ty line runs on until it has to be broken on two rows by the engine\n[00:{5:05.2f}]Next one\n"


def request(shots, song, a) -> dict:
    return {"song": song, "res": list(map(int, a.res.split("x"))), "samples": a.samples, "fps": a.fps, "shots": shots}


def python(req: dict, out: Path) -> list[int]:
    """The same request through stviz, each shot's RGB to <k>.raw."""
    song = preview.load_song(req["song"], req["fps"])
    w, h = req["res"]
    eng = gl.Engine(w, h, req["samples"])
    where = []
    for k, s in enumerate(req["shots"]):
        a = SimpleNamespace(palette=s.get("palette", "cover"), ring=s.get("ring", "auto"), no_disc=False, seed=s.get("seed", 0.37), tuning=cover.tuning(s.get("tuning")))
        world = preview._load(eng, s["look"])
        eng.lyrics, eng.layout = None, (0.0, 1.0)
        if s.get("lyrics"):
            eng.lyrics = L.Track(eng, L.parse_lrc(s["lyrics"], song.f.duration), s.get("style", "karaoke"), preview._pal(song, world, a),
                                 world=world.meta.get("disc_art") != "emblem")
            eng.layout = L.LAYOUT
        i = min(s["at"], song.f.n - 1) if isinstance(s["at"], int) else preview._frame_index(song.f, str(s["at"]))
        (out / f"{k}.raw").write_bytes(preview.shot(eng, song, world, i, a).tobytes())
        where.append(i)
    eng.close()
    return where


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--song", action="append", required=True)
    ap.add_argument("--looks", default="all")
    ap.add_argument("--at", default="calm,groove,drop")
    ap.add_argument("--strips", default="")
    ap.add_argument("--extras", action="store_true", help="palettes, a song's own colours, rings and lyrics on a few looks")
    ap.add_argument("--res", default="1280x720")
    ap.add_argument("--samples", type=int, default=4)
    ap.add_argument("--fps", type=int, default=60)
    ap.add_argument("--keep")
    ap.add_argument("--exe", default=str(EXE))
    a = ap.parse_args()
    os.environ.setdefault("PYTHONPATH", str(ROOT))
    man = gl.manifest()
    ids = [i for i in (looks.visuals(man) + [k for k in man if "test" in man[k]["roles"]] if a.looks == "all" else a.looks.split(",")) if i]
    worst, bad, same, total = [], 0, 0, 0
    for song in a.song:
        f = preview.features(song, a.fps)
        drop = int(f.events[0][0]) if getattr(f, "events", None) is not None and len(f.events) else preview.moments(f)["drop"]
        t = drop / f.fps
        shots = [{"look": i, "at": at} for i in ids for at in a.at.split(",") if at]
        for i in (s for s in a.strips.split(",") if s):
            shots += [{"look": i, "at": drop - 4 + k} for k in range(16)]
        if a.extras:
            lrc = LRC.format(*(max(t + d, 0.0) % 60 for d in (-3.0, -2.2, -1.5, -0.6, 0.2, 5.0))).replace("[00:", f"[{int(t) // 60:02d}:").replace("<00:", f"<{int(t) // 60:02d}:")
            for look in ("emblem", "nebula", "default_v4"):
                shots += [{"look": look, "at": "drop", "palette": p} for p in ("emblem", "ice", "demo")]
                shots += [{"look": look, "at": "groove", "tuning": t_} for t_ in ({"hue": 40, "vivid": 1.6}, {"stops": [None, "#ff0000", None, "#00ff00", None], "fit": 0.6, "vignette": 1.5, "brightness": 0.4},
                                                                                   {"badge": "cover"}, {"badge": "waveform", "equalizer": True, "react": {"camera": 2.0, "flash": 0.0}})]
                shots += [{"look": look, "at": drop + d, "lyrics": lrc, "style": st} for st in L.STYLES for d in (-100, -20, 30, 200)]
            shots += [{"look": "eclipse", "at": "drop", "ring": r} for r in gl.RINGS]
        folder = OUT / Path(song).stem
        shutil.rmtree(folder, ignore_errors=True)
        (folder / "rust").mkdir(parents=True)
        (folder / "python").mkdir()
        req = request(shots, song, a)
        (folder / "request.json").write_text(json.dumps(req), encoding="utf-8")
        subprocess.run([a.exe, "dev", "frames", str(folder / "request.json"), str(folder / "rust")], check=True)
        where = python(req, folder / "python")
        theirs = json.loads((folder / "rust" / "index.json").read_text(encoding="utf-8"))
        w, h = req["res"]
        for k, s in enumerate(shots):
            x, y = (np.fromfile(folder / who / f"{k}.raw", np.uint8).reshape(h, w, 3) for who in ("rust", "python"))
            d = np.abs(x.astype(int) - y)
            mse = float((d.astype(float) ** 2).mean())
            db = float("inf") if mse == 0 else 10 * np.log10(255 ** 2 / mse)
            total += 1
            same += mse == 0
            what = f"{Path(song).stem[:20]} {s['look']} {s['at']} " + " ".join(f"{q}={str(s[q])[:40]}" for q in ("palette", "ring", "tuning", "style") if q in s)
            out = db < 45 or d.max() > 8 or where[k] != theirs[k]
            bad += out
            if mse:
                worst.append((db, int(d.max()), int((d > 0).sum()), what + ("" if where[k] == theirs[k] else f" FRAME {theirs[k]} not {where[k]}") + (" OUTSIDE" if out else "")))
                if a.keep:
                    Path(a.keep).mkdir(parents=True, exist_ok=True)
                    name = "".join(c if c.isalnum() or c in "._-" else "_" for c in what)[:80]
                    Image.fromarray(np.concatenate([x, y, np.clip(d * 20, 0, 255).astype(np.uint8)], 1)).save(Path(a.keep) / f"{name}.png")
        shutil.rmtree(folder, ignore_errors=True)
        print(f"{Path(song).stem}: {len(shots)} frames compared", flush=True)
    for r in sorted(worst)[:25]:
        print(f"  {r[0]:6.1f} dB, up to {r[1]}, {r[2]} channels: {r[3]}")
    print(f"{same} of {total} frames identical, {total - same - bad} within 4.2, {bad} outside")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
