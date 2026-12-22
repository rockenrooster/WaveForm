"""Milliseconds a frame of both engines, taking turns, the best of several runs each (docs/RUST_PORT_PLAN.md, phase 4): on a
computer that is doing other things too, only the best runs say how fast an engine is.

    python tools/parity/bench.py --exe engine/target/release/waveform-engine.exe --song <songs folder> [--scenes a,b] [--res WxH] [--runs 5]
"""
import argparse, os, re, subprocess, sys
from pathlib import Path

SRC = Path(__file__).resolve().parents[2]


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--exe", required=True); ap.add_argument("--song", required=True)
    ap.add_argument("--scenes", default="emblem,default_v4,nebula,magnetar"); ap.add_argument("--res", default="2560x1440")
    ap.add_argument("--samples", default="4"); ap.add_argument("--runs", type=int, default=5)
    a = ap.parse_args()
    args = ["bench", "--scenes", a.scenes, "--song", a.song, "--res", a.res, "--samples", a.samples]
    ways = {"python": [sys.executable, "-m", "stviz.preview", *args], "rust": [str(Path(a.exe).resolve()), "preview", *args]}
    best: dict = {}
    for _ in range(a.runs):
        for name, cmd in ways.items():
            out = subprocess.run(cmd, capture_output=True, text=True, cwd=SRC, env=dict(os.environ, PYTHONPATH=str(SRC))).stdout
            for look, ms in re.findall(r"^\s+(\S+)\s+([\d.]+) ms/frame", out, flags=re.M):
                best.setdefault(look, {}).setdefault(name, []).append(float(ms))
    for look, runs in best.items():
        p, r = min(runs["python"]), min(runs["rust"])
        print(f"{look:12s} python {p:6.1f} ms  rust {r:6.1f} ms  ({100 * r / p:.0f} %)   all: {runs}", flush=True)


if __name__ == "__main__":
    main()
