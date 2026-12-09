# WaveForm's own app icon, drawn from scratch (not the channel's emblem): a dark rounded tile in the app's colours
# with a violet-to-cyan mark. Each design has a detailed master (48 px and up) and a simpler one for 16-32 px.
#
#   .venv\Scripts\python.exe tools\app_icon.py            writes ui\assets\icon.png and ui\assets\WaveForm.ico (design c)
#   .venv\Scripts\python.exe tools\app_icon.py a|b|c      another design: a spectrum ring, b mirrored bars, c a wave in a disc
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

BG_TOP, BG_BOT = (0x15, 0x1D, 0x30), (0x07, 0x0B, 0x14)
VIOLET, CYAN = np.array((0xD1, 0x6B, 0xF1), float), np.array((0x17, 0xDE, 0xE0), float)
S = 1024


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


def paint(base, mask, angle=-35):
    """The gradient through mask onto base."""
    g = gradient(base.size[0], angle).convert("RGBA")
    g.putalpha(mask)
    return Image.alpha_composite(base, g)


def bars(size, heights, width_frac, gap_frac):
    """A mirrored waveform: rounded bars centred on the middle line."""
    mask = Image.new("L", (size, size), 0)
    d = ImageDraw.Draw(mask)
    n = len(heights)
    w, g = size * width_frac, size * gap_frac
    x0 = (size - (n * w + (n - 1) * g)) / 2
    for k, h in enumerate(heights):
        x = x0 + k * (w + g)
        half = size * h / 2
        d.rounded_rectangle((x, size / 2 - half, x + w, size / 2 + half), radius=w / 2, fill=255)
    return mask


def ring_bars(size, ring_r, ring_w, n, lens, bar_w):
    """A ring with bars standing out round it, as the app's ring styles draw round a cover."""
    mask = Image.new("L", (size, size), 0)
    d = ImageDraw.Draw(mask)
    c = size / 2
    r = size * ring_r
    d.ellipse((c - r, c - r, c + r, c + r), outline=255, width=round(size * ring_w))
    for k in range(n):
        a = 2 * math.pi * k / n - math.pi / 2
        length = size * lens[k % len(lens)]
        r0 = r + size * ring_w * 0.5 + size * 0.03
        r1 = r0 + length
        ca, sa = math.cos(a), math.sin(a)
        d.line((c + ca * r0, c + sa * r0, c + ca * r1, c + sa * r1), fill=255, width=round(size * bar_w))
        for rr in (r0, r1):                                   # round caps
            e = size * bar_w / 2
            d.ellipse((c + ca * rr - e, c + sa * rr - e, c + ca * rr + e, c + sa * rr + e), fill=255)
    return mask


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


def wave_disc(size, thick, cycles):
    """A gradient disc with a waveform cut through it, fading to flat at the disc's edge."""
    disc = Image.new("L", (size, size), 0)
    c, r = size / 2, size * 0.36
    ImageDraw.Draw(disc).ellipse((c - r, c - r, c + r, c + r), fill=255)
    pts = []
    for i in range(400):
        u = i / 399 * 2 - 1                                    # -1 .. 1 across the disc
        env = math.cos(u * math.pi / 2) ** 2
        pts.append((c + u * r * 0.98, c - r * 0.55 * env * math.sin(u * math.pi * cycles)))
    return disc, stroke(size, pts, thick)


def spectrum_disc(size, n, lens, bar_w, disc_r, small):
    """A gradient disc (a cover) with a ring of bars of varying length round it: what the app makes."""
    m = Image.new("L", (size, size), 0)
    d = ImageDraw.Draw(m)
    c = size / 2
    r = size * disc_r
    d.ellipse((c - r, c - r, c + r, c + r), fill=255)
    hole = size * (disc_r * 0.32)
    d.ellipse((c - hole, c - hole, c + hole, c + hole), fill=0)   # a record's centre: not a sun
    for k in range(n):
        a = 2 * math.pi * k / n - math.pi / 2
        r0 = r + size * (0.045 if not small else 0.06)
        r1 = r0 + size * lens[k % len(lens)]
        ca, sa = math.cos(a), math.sin(a)
        pts = [(c + ca * r0, c + sa * r0), (c + ca * r1, c + sa * r1)]
        m2 = stroke(size, pts, bar_w)
        m = Image.fromarray(np.maximum(np.array(m), np.array(m2)))
        d = ImageDraw.Draw(m)
    return m


def candidate(kind, size_master, small):
    base = tile(size_master)
    if kind == "a":                                            # a disc with a spectrum ring round it
        if small:
            m = spectrum_disc(size_master, 12, [0.09, 0.05], 0.06, 0.22, True)
        else:
            m = spectrum_disc(size_master, 40, [0.10, 0.06, 0.13, 0.04, 0.08, 0.11, 0.05, 0.09], 0.022, 0.22, False)
        return paint(base, m)
    if kind == "b":                                            # mirrored waveform
        if small:
            m = bars(size_master, [0.28, 0.56, 0.72, 0.46, 0.24], 0.11, 0.055)
        else:
            m = bars(size_master, [0.16, 0.34, 0.58, 0.72, 0.48, 0.62, 0.30, 0.14], 0.062, 0.03)
        return paint(base, m, angle=0)
    if kind == "c":                                            # a waveform cut through a disc
        disc, line = wave_disc(size_master, 0.075 if small else 0.05, 2.0 if small else 3.0)
        cut = Image.fromarray((np.array(disc) * (1 - np.array(line) / 255)).astype(np.uint8))
        return paint(base, cut)
    raise ValueError(kind)


SIZES = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]

if __name__ == "__main__":
    kind = (sys.argv[1:] or ["c"])[0]
    assets = Path(__file__).resolve().parent.parent / "ui" / "assets"
    big, small = candidate(kind, S, False), candidate(kind, 512, True)
    imgs = {s: (small if s <= 32 else big).resize((s, s), Image.LANCZOS) for s in SIZES}
    imgs[256].save(assets / "icon.png")
    imgs[256].save(assets / "WaveForm.ico", sizes=[(s, s) for s in SIZES], append_images=[imgs[s] for s in SIZES if s != 256])
    print(f"design {kind}: {assets / 'icon.png'}, {assets / 'WaveForm.ico'}")