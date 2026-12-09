r"""Contact sheet of the planned batch: one still per song from its planned look (output/*.look.json:
scene, ring, cover, cover colours, seed), 3 s into its longest drop (45 % in without a drop).
Writes previews/review/plan_1.jpg, plan_2.jpg, ... with at most 16 tiles of 640x360 each, 4 columns.

    python tools\plan_sheet.py [song,song]
"""
import json
import sys
import tomllib
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
from stviz import cover, gl  # noqa: E402
from stviz.analyze import analyze  # noqa: E402

W, H, TW, TH, COLS, PER = 1280, 720, 640, 360, 4, 16
from stviz.config import load as _load_cfg  # noqa: E402
cfg = _load_cfg()                                                # config.toml, then user.json; "~" expanded
only = sys.argv[1].split(",") if len(sys.argv) > 1 else None
songs = sorted(p for p in Path(cfg["songs_dir"]).iterdir() if p.suffix.lower() == ".mp4" and (not only or p.stem in only))
font = ImageFont.truetype("C:/Windows/Fonts/bahnschrift.ttf", 22)
eng = gl.Engine(W, H, 2)
tiles = []
for song in songs:
    side = ROOT / cfg["output_dir"] / f"{song.stem}.look.json"
    look = json.loads(side.read_text(encoding="utf-8"))
    f = analyze(str(song), 60, trim=cfg["timing"]["trim_silence"])
    art = cover.load(str(song))
    world, ring = eng.load(look["main"]), eng.load(look["circle"] or "circle_none")
    eng.set_art(cover.square(art))
    eng.set_cover(cover.sprite(art, gl.cover_px(H, world)))
    pal = gl.hex_to_linear(look.get("colors") or cover.palette(art))
    t = max(f.drops, key=lambda d: d[1] - d[0])[0] + 3.0 if f.drops else f.duration * 0.45
    i = min(f.n - 1, int(t * f.fps))
    im = Image.frombytes("RGB", (W, H), eng.frame(f, i, world, pal=pal, seed=look["seed"], circle=ring))
    im = im.resize((TW, TH), Image.Resampling.LANCZOS)
    label = f"{song.stem} · {look['main']} + {ring.id.removeprefix('circle_')}"
    ImageDraw.Draw(im).text((10, 8), label, font=font, fill=(255, 255, 255), stroke_width=2, stroke_fill=(0, 0, 0))
    tiles.append(im)
    print(f"{label}  t={t:.1f}s", flush=True)
eng.close()
out_dir = ROOT / "previews" / "review"
out_dir.mkdir(parents=True, exist_ok=True)
for n, k in enumerate(range(0, len(tiles), PER), 1):
    page = tiles[k:k + PER]
    sheet = Image.new("RGB", (COLS * TW, -(-len(page) // COLS) * TH), (12, 12, 16))
    for j, im in enumerate(page):
        sheet.paste(im, ((j % COLS) * TW, (j // COLS) * TH))
    out = out_dir / f"plan_{n}.jpg"
    sheet.save(out, quality=88)
    print(out)
