r"""Every scene with a circle style, a song's cover in the disc and colours from that cover, one
frame in a drop: a phone-sized contact sheet (previews/circle_preview.jpg).

    python tools\circle_sheet.py "$env:USERPROFILE\Videos\StaticTrapeze Youtube" previews\circle_preview.jpg [scene,scene]
"""
import sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from stviz import cover, gl  # noqa: E402
from stviz.analyze import analyze  # noqa: E402

songs_dir, out = Path(sys.argv[1]), sys.argv[2]
W, H, TW, TH = 1280, 720, 640, 360
PAIRS = [("cubes", "Aurora Pulse"), ("eclipse", "Aetheric Horizon"), ("gridrun", "Before We Fall"),
         ("ridgeline", "Feather Light"), ("mandala", "Fragments of Forever"), ("orbit", "Gold to Silver"),
         ("blob", "Gravity Breaks"), ("skyline", "High Altitude"), ("ocean", "Horizon Bloom"),
         ("clouds", "Unstoppable"), ("aurora", "A World Awakening"),
         ("nebula", "Above the Clouds")]
only = sys.argv[3].split(",") if len(sys.argv) > 3 else None
font = ImageFont.truetype("C:/Windows/Fonts/bahnschrift.ttf", 20)
eng = gl.Engine(W, H, 2)
tiles = []
for k, (scene, song) in enumerate(PAIRS):
    if only and scene not in only:
        continue
    path = str(songs_dir / f"{song}.mp4")
    f = analyze(path, 30)
    art = cover.load(path)
    pal = gl.hex_to_linear(cover.palette(art))
    a = eng.load(scene)
    c = eng.load("circle_" + a.rings[k % len(a.rings)])                 # a ring style the world accepts
    eng.set_art(cover.square(art))
    eng.set_cover(cover.sprite(art, gl.cover_px(H, a)))
    t0 = max(f.drops, key=lambda d: d[1] - d[0])[0] + 3.0 if f.drops else f.duration * 0.45
    i = int(t0 * f.fps)
    for j in range(i - 3, i):
        eng.frame(f, j, a, pal=pal, seed=0.37, circle=c)
    im = Image.frombytes("RGB", (W, H), eng.frame(f, i, a, pal=pal, seed=0.37, circle=c)).resize((TW, TH), Image.Resampling.LANCZOS)
    ImageDraw.Draw(im).text((10, 8), f"{scene} + {c.id.removeprefix('circle_')}  ·  {song}", font=font, fill=(255, 255, 255),
                            stroke_width=2, stroke_fill=(0, 0, 0))
    tiles.append(im)
    print(scene, "done", flush=True)
cols = 2 if len(tiles) > 1 else 1
rows = -(-len(tiles) // cols)
sheet = Image.new("RGB", (cols * TW + (cols - 1) * 6, rows * TH + (rows - 1) * 6), (12, 12, 16))
for n, im in enumerate(tiles):
    sheet.paste(im, ((n % cols) * (TW + 6), (n // cols) * (TH + 6)))
sheet.save(out, quality=88)
eng.close()
