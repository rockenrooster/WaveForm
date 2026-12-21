r"""Phase 2's last row: each song's mood measures and its place on the catalogue's scale, Python's against waveform-engine
dev mood's.

  python tools\parity\mood.py --songs "D:\Music\Music\Static Trapeze" [--songs ...] [--only "Song"] [--exe ..]
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from stviz import analyze as A, cover, mood  # noqa: E402

EXE = ROOT / "engine" / "target" / "release" / "waveform-engine.exe"
EXTS = {".flac", ".mp3", ".wav", ".m4a", ".mp4", ".ogg", ".opus", ".aac"}


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--songs", action="append", required=True)
    ap.add_argument("--only", default="")
    ap.add_argument("--exe", default=str(EXE))
    a = ap.parse_args()
    only = {s.strip() for s in a.only.split(",") if s.strip()}
    songs = sorted((p for d in a.songs for p in Path(d).iterdir() if p.suffix.lower() in EXTS and (not only or p.stem in only)), key=lambda p: p.stem.lower())
    same = placed = 0
    for song in songs:
        got = json.loads(subprocess.run([a.exe, "dev", "mood", str(song)], check=True, capture_output=True, text=True, encoding="utf-8").stdout)
        h = A.listen(A.decode(str(song)), True)
        f = A.project(h, A.drop_part(h), 30)                       # a draft's: measured at 60 whatever it is
        m = mood.measure(f, cover.load(str(song)))
        want = {"measures": m, "place": list(mood.place(m))}
        same += got["measures"] == m
        placed += got["place"] == want["place"]
        if got != want:
            print(f"{song.stem[:34]:<34}", {k: (got["measures"][k], m[k]) for k in m if got["measures"][k] != m[k]}, got["place"], want["place"], flush=True)
    print(f"{same} of {len(songs)} songs: every measure identical; {placed} placed the same")
    sys.exit(0 if placed == len(songs) else 1)


if __name__ == "__main__":
    main()
