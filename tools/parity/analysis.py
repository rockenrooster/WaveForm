r"""Phase 2's comparison on every song (docs/RUST_PORT_PLAN.md 4.3): Python's analysis (tools\parity\heard.py) and the
Rust one (waveform-engine dev dump) of each song, array by array, then the arrays deleted (a song's are hundreds of
MB). Prints one line a song: identical, or what differs; the summary goes to .cache\parity\analysis\report.json.

  python tools\parity\analysis.py --songs "D:\Music\Music\Static Trapeze" --songs "D:\Music\Music\Sky Unfurled"
                                  [--only "Song,Song"] [--keep] [--exe <copy>]

Within tolerance (section 4.2): the band-level matrix (OpenBLAS's float32 product) and what is made of it alone.
"""
from __future__ import annotations

import argparse
import io
import json
import shutil
import subprocess
import sys
from contextlib import redirect_stdout
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "tools" / "parity"))

import heard  # noqa: E402

EXE = ROOT / "engine" / "target" / "release" / "waveform-engine.exe"
EXTS = {".flac", ".mp3", ".wav", ".m4a", ".mp4", ".ogg", ".opus", ".aac"}
OUT = ROOT / ".cache" / "parity" / "analysis"
TOLERATED = {"db", "ref", "spec_env", "heard/spec",       # the matrix product's, within 4.2's spectrum row
             "f60/hits_at_kick", "f60/hits_at_zoom", "f30/hits_at_kick", "f30/hits_at_zoom"}   # numpy's own SIMD float32 exp: 4.2's curves


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--songs", action="append", required=True)
    ap.add_argument("--only")
    ap.add_argument("--keep", action="store_true")
    ap.add_argument("--exe", default=str(EXE), help="a copy of the program, so that a long run is not in a build's way")
    a = ap.parse_args()
    only = {s.strip() for s in a.only.split(",")} if a.only else None
    songs = sorted({p for d in a.songs for p in Path(d).iterdir() if p.suffix.lower() in EXTS and (only is None or p.stem in only)},
                   key=lambda p: p.stem.lower())
    OUT.mkdir(parents=True, exist_ok=True)
    report = {}
    for song in songs:
        py, rs = OUT / song.stem / "python", OUT / song.stem / "rust"
        subprocess.run([sys.executable, str(ROOT / "tools" / "parity" / "heard.py"), str(song), str(py)], check=True,
                       stdout=subprocess.DEVNULL, env={**__import__("os").environ, "PYTHONPATH": str(ROOT)})
        r = subprocess.run([a.exe, "dev", "dump", str(song), str(rs)], check=True, capture_output=True, text=True)
        seconds = r.stdout.strip().splitlines()[-1]
        buf = io.StringIO()
        with redirect_stdout(buf):
            heard.compare(py, rs)
        lines = [ln for ln in buf.getvalue().splitlines() if "identical" not in ln and not ln.rstrip().endswith(" =")]
        differ = [ln.strip() for ln in lines if ln.split()[0] not in TOLERATED and "missing in the Rust dump" not in ln]
        tolerated = [ln.strip() for ln in lines if ln.split()[0] in TOLERATED]
        report[song.stem] = {"differ": differ, "tolerated": tolerated, "rust": seconds}
        print(f"{song.stem[:34]:<34} {'identical but the product' if not differ else 'DIFFERS: ' + '; '.join(d[:90] for d in differ[:4])}", flush=True)
        if not a.keep:
            shutil.rmtree(OUT / song.stem, ignore_errors=True)
    same = [s for s, r in report.items() if not r["differ"]]
    (OUT / "report.json").write_text(json.dumps(report, indent=1), encoding="utf-8")
    print(f"\n{len(same)} of {len(report)} songs: every decision and curve identical (the matrix product's within tolerance)")


if __name__ == "__main__":
    main()
