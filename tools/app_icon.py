# WaveForm's own app icon, drawn from scratch (not the channel's emblem): on a dark rounded tile in the app's colours,
# a violet-to-cyan disc with a thin rim, and a ring of bars round it whose lengths swell four times (the owner's pick,
# "D4", 2026-12-09). Each size range has its own drawing, so the small icons stay the same picture, not a blur.
#
#   .venv\Scripts\python.exe tools\app_icon.py              writes ui\assets\icon.png, ui\assets\WaveForm.ico and
#                                                           assets\badge.png (the Default looks' badge)
#   .venv\Scripts\python.exe tools\app_icon.py <folder>     also a sheet of every size there (preview.png)
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

BG_TOP, BG_BOT = (0x15, 0x1D, 0x30), (0x07, 0x0B, 0x14)
VIOLET, CYAN = np.array((0xD1, 0x6B, 0xF1), float), np.array((0x17, 0xDE, 0xE0), float)
SIZES = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]

# One drawing per size range, in fractions of the icon's size. Fewer, thicker bars as the icon gets smaller; the rim
# goes below 24 px (it would be a sub-pixel line). Every one swells four times, the same way round.
MASTERS = [  # (smallest size it draws, bars, shortest, longest, bar width, disc radius, gap to the bars, rim)
    (64, 56, 0.100, 0.165, 0.016, 0.180, 0.060, (0.205, 0.008)),
    (32, 28, 0.080, 0.165, 0.034, 0.190, 0.070, (0.222, 0.020)),
    (24, 16, 0.070, 0.160, 0.055, 0.200, 0.072, (0.232, 0.028)),
    (0, 12, 0.060, 0.150, 0.075, 0.205, 0.075, None),
]


def gradient(size, angle_deg, a=VIOLET, b=CYAN):
    """RGB image going from a to b along angle_deg (0 = left to right)."""
    y, x = np.mgrid[0:size, 0:size] / (size - 1) - 0.5
    t = np.clip(x * math.cos(math.radians(angle_deg)) + y * math.sin(math.radians(angle_deg)) + 0.5, 0, 1)
    rgb = a[None, None] * (1 - t[..., None]) + b[None, None] * t[..., None]
    return Image.fromarray(rgb.astype(np.uint8), "RGB")


def tile(size):
    """The dark rounded tile with a hairline edge."""
    y = np.linspace(0, 1, size)[:, None, None]
    bg = (np.array(BG_TOP) * (1 - y) + np.array(BG_BOT) * y).repeat(size, 1)
    img = Image.fromarray(bg.astype(np.uint8), "RGB").convert("RGBA")
    mask = Image.new("L", (size, size), 0)
    m = size * 0.035
    ImageDraw.Draw(mask).rounded_rectangle((m, m, size - m, size - m), radius=size * 0.22, fill=255)
    img.putalpha(mask)
    edge = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    ImageDraw.Draw(edge).rounded_rectangle((m, m, size - m, size - m), radius=size * 0.22, outline=(0x2A, 0x36, 0x55, 255),
                                           width=max(1, round(size * 0.008)))
    return Image.alpha_composite(img, edge)


def stroke(size, pts, thick):
    """A smooth round-capped line through pts: discs stamped along it (PIL's wide lines are jagged)."""
    m = Image.new("L", (size, size), 0)
    d = ImageDraw.Draw(m)
    e = size * thick / 2
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        n = max(1, int(math.hypot(x1 - x0, y1 - y0) / (e * 0.25)))
        for k in range(n + 1):
            x, y = x0 + (x1 - x0) * k / n, y0 + (y1 - y0) * k / n
            d.ellipse((x - e, y - e, x + e, y + e), fill=255)
    return m


def mark(size, bars, lo, hi, width, disc_r, gap, rim):
    """The disc, its rim and the ring of bars, as one mask."""
    m = Image.new("L", (size, size), 0)
    d = ImageDraw.Draw(m)
    c = size / 2
    d.ellipse((c - size * disc_r, c - size * disc_r, c + size * disc_r, c + size * disc_r), fill=255)
    if rim:
        r = size * rim[0]
        d.ellipse((c - r, c - r, c + r, c + r), outline=255, width=max(1, round(size * rim[1])))
    out = np.array(m)
    for k in range(bars):
        a = 2 * math.pi * k / bars - math.pi / 2
        length = lo + (hi - lo) * (0.5 + 0.5 * math.cos(4 * a + math.pi * 2.25))   # four calm swells
        r0, r1 = size * (disc_r + gap), size * (disc_r + gap + length)
        ca, sa = math.cos(a), math.sin(a)
        out = np.maximum(out, np.array(stroke(size, [(c + ca * r0, c + sa * r0), (c + ca * r1, c + sa * r1)], width)))
    return Image.fromarray(out)


def icon(px):
    """The icon at px x px: drawn large with the drawing for its size range, then scaled down."""
    master = next(m for m in MASTERS if px >= m[0])
    size = 1024 if master[0] >= 64 else 512
    img = tile(size)
    g = gradient(size, -35).convert("RGBA")
    g.putalpha(mark(size, *master[1:]))
    return Image.alpha_composite(img, g).resize((px, px), Image.LANCZOS)


def badge(px=1024):
    """The badge in the disc of the Default looks (assets/badge.png), when no picture of one's own is chosen: the
    icon's mark on a round dark ground, with a hairline ring at the edge. Black outside the circle (the disc is round)."""
    size = 2048
    y = np.linspace(0, 1, size)[:, None, None]
    bg = (np.array(BG_TOP) * (1 - y) + np.array(BG_BOT) * y).repeat(size, 1)
    img = Image.fromarray(bg.astype(np.uint8), "RGB").convert("RGBA")
    g = gradient(size, -35).convert("RGBA")
    g.putalpha(mark(size, *MASTERS[0][1:]).resize((size, size)))
    img = Image.alpha_composite(img, g)
    ring = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    ImageDraw.Draw(ring).ellipse((size * 0.004, size * 0.004, size * 0.996, size * 0.996), outline=(0x2A, 0x36, 0x55, 255), width=round(size * 0.006))
    img = Image.alpha_composite(img, ring)
    round_mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(round_mask).ellipse((0, 0, size - 1, size - 1), fill=255)
    out = Image.new("RGB", (size, size), (0, 0, 0))
    out.paste(img.convert("RGB"), (0, 0), round_mask)
    return out.resize((px, px), Image.LANCZOS)


if __name__ == "__main__":
    badge().save(Path(__file__).resolve().parent.parent / "assets" / "badge.png")
    assets = Path(__file__).resolve().parent.parent / "ui" / "assets"
    imgs = {s: icon(s) for s in SIZES}
    imgs[256].save(assets / "icon.png")
    imgs[256].save(assets / "WaveForm.ico", sizes=[(s, s) for s in SIZES], append_images=[imgs[s] for s in SIZES if s != 256])
    # The window's own icon (title bar, taskbar), from the 32-48 px drawing: raw RGBA, read without decoding.
    (assets / "icon_48.rgba").write_bytes(icon(48).convert("RGBA").tobytes())
    print(f"{assets / 'icon.png'}, {assets / 'WaveForm.ico'}, {assets / 'icon_48.rgba'}")
    if len(sys.argv) > 1:                                     # a preview: every size on dark and on light, and 4x
        out = Path(sys.argv[1])
        out.mkdir(parents=True, exist_ok=True)
        sheet = Image.new("RGB", (1100, 520), (0x07, 0x0B, 0x14))
        sheet.paste(imgs[256], (20, 20), imgs[256])
        for j, bg in enumerate([(0x20, 0x20, 0x20), (0xF3, 0xF3, 0xF3)]):
            y0 = 300 + j * 100
            sheet.paste(Image.new("RGB", (1060, 90), bg), (20, y0))
            x = 36
            for s in reversed(SIZES[:-1]):
                sheet.paste(imgs[s], (x, y0 + 45 - s // 2), imgs[s])
                x += s + 24
        x = 300
        for s in (16, 20, 24, 32):                            # the small ones at 4x, pixels as they are
            big = imgs[s].resize((s * 4, s * 4), Image.NEAREST)
            sheet.paste(big, (x, 20), big)
            x += s * 4 + 30
        sheet.save(out / "preview.png")
        print(out / "preview.png")
