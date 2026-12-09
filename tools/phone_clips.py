r"""Phone-sized clips of rendered videos (each under 30 MB): 2-pass x264, BT.709 tags, AAC.

    python tools\phone_clips.py ["Song,Song"]      # default: the list below
writes previews/clips/<song>.mp4 for the list below: 45 s around the longest drop at 1080p60, or
the opening at 720p30.
"""
import json
import subprocess
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
cfg = tomllib.loads((ROOT / "config.toml").read_text(encoding="utf-8"))
OUT, DST = ROOT / cfg["output_dir"], ROOT / "previews" / "clips"
DST.mkdir(parents=True, exist_ok=True)
TAGS = "setparams=range=tv:colorspace=bt709:color_primaries=bt709:color_trc=bt709"
# song, mode: "drop" = 45 s around the longest drop at 1080p60, "open" = first 75 s at 720p30
CLIPS = [("Aurora Pulse", "drop"), ("Before We Fall", "drop"), ("Velvet Eclipse", "drop"),
         ("Unseen (Halloween Edition)", "open"), ("Skyward", "drop")]

import sys
if len(sys.argv) > 1:                                        # only these songs: 45 s around the drop unless listed as "open"
    modes = dict(CLIPS)
    CLIPS = [(s.strip(), modes.get(s.strip(), "drop")) for s in sys.argv[1].split(",")]

for song, mode in CLIPS:
    src = OUT / f"{song}.mp4"
    lk = json.loads(src.with_suffix(".look.json").read_text(encoding="utf-8"))
    if mode == "drop":
        a = max(lk["drops"], key=lambda d: d[1] - d[0])[0] if lk["drops"] else 0.45 * lk["duration"]
        start, dur, vf, rate, vb = max(0.0, a - 10.0), 45.0, "scale=1920:1080:flags=lanczos", "60", "4600k"
    else:
        start, dur, vf, rate, vb = 0.0, 75.0, "scale=1280:720:flags=lanczos,fps=30", "30", "2400k"
    out = DST / f"{song} - {lk['main']}.mp4"
    with tempfile.TemporaryDirectory() as d:
        log = str(Path(d) / "pass")
        base = ["ffmpeg", "-v", "error", "-y", "-ss", f"{start:.3f}", "-t", f"{dur:.3f}", "-i", str(src),
                "-vf", f"{vf},{TAGS}", "-r", rate, "-c:v", "libx264", "-preset", "slow", "-b:v", vb,
                "-pix_fmt", "yuv420p", "-color_range", "tv", "-colorspace", "bt709", "-color_primaries", "bt709",
                "-color_trc", "bt709", "-passlogfile", log]
        subprocess.run(base + ["-pass", "1", "-an", "-f", "null", "NUL"], check=True)
        subprocess.run(base + ["-pass", "2", "-c:a", "aac", "-b:a", "96k", "-movflags", "+faststart", str(out)], check=True)
    mb = out.stat().st_size / 1e6
    print(f"{out}  {mb:.1f} MB{'  OVER 30 MB' if mb >= 30 else ''}", flush=True)
