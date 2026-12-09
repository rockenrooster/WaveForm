r"""Review sheets from the RENDERED videos in output/ (frames decoded with ffmpeg, nothing re-rendered).

    python tools\batch_sheet.py
writes previews/review/batch_1.jpg ... (16 tiles of 640x360, 4 columns: each song 3 s into its
longest drop, 45 % in without one) and previews/review/batch_quiet.jpg (each song at 5 s, the
quiet opening with the title card, 8 columns of 320x180).
"""
import io
import json
import subprocess
import sys
import tomllib
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
cfg = tomllib.loads((ROOT / "config.toml").read_text(encoding="utf-8"))
OUT, REV = ROOT / cfg["output_dir"], ROOT / "previews" / "review"
REV.mkdir(parents=True, exist_ok=True)
sys.stdout.reconfigure(encoding="utf-8", errors="replace")


def grab(v: Path, t: float, w: int, h: int) -> Image.Image:
    r = subprocess.run(["ffmpeg", "-v", "error", "-ss", f"{t:.3f}", "-i", str(v), "-frames:v", "1",
                        "-vf", f"scale={w}:{h}:flags=lanczos", "-f", "image2pipe", "-c:v", "png", "-"],
                       capture_output=True, check=True)
    return Image.open(io.BytesIO(r.stdout)).convert("RGB")


def label(im: Image.Image, text: str, px: int) -> Image.Image:
    ImageDraw.Draw(im).text((8, 6), text, font=ImageFont.truetype("C:/Windows/Fonts/bahnschrift.ttf", px),
                            fill=(255, 255, 255), stroke_width=2, stroke_fill=(0, 0, 0))
    return im


def sheets(tiles, cols, tw, th, names):
    per = len(tiles) if len(names) == 1 else 16
    for n, k in enumerate(range(0, len(tiles), per)):
        page = tiles[k:k + per]
        img = Image.new("RGB", (cols * tw, -(-len(page) // cols) * th), (12, 12, 16))
        for j, im in enumerate(page):
            img.paste(im, ((j % cols) * tw, (j // cols) * th))
        img.save(REV / names[n], quality=88)
        print(REV / names[n])


vids = sorted(p for p in OUT.glob("*.mp4") if ".part" not in p.name)
peak, quiet = [], []
for v in vids:
    lk = json.loads(v.with_suffix(".look.json").read_text(encoding="utf-8"))
    ring = (lk.get("circle") or "-").removeprefix("circle_")
    t = max(lk["drops"], key=lambda d: d[1] - d[0])[0] + 3.0 if lk["drops"] else 0.45 * lk["duration"]
    peak.append(label(grab(v, t, 640, 360), f"{v.stem} · {lk['main']} + {ring}", 22))
    quiet.append(label(grab(v, 5.0, 320, 180), f"{v.stem} · {lk['main']}", 13))
    print(v.stem, flush=True)
sheets(peak, 4, 640, 360, [f"batch_{i}.jpg" for i in range(1, 1 + -(-len(peak) // 16))])
sheets(quiet, 8, 320, 180, ["batch_quiet.jpg"])
