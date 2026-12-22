"""Title card: song title and artist in the bottom-left corner (PLAN.md 6.2).

What it looks like: previews/title_card.png
"""
from __future__ import annotations

import os

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont


def _font(path: str, size: int):
    for p in (path, r"C:\Windows\Fonts\bahnschrift.ttf"):
        if p and os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default(size)


def _smoothstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def title_card(w: int, h: int, title: str, artist: str, font_path: str = "") -> Image.Image:
    """RGBA, (w, h), premultiplied alpha, transparent except the bottom-left block. Without an artist (none is set until
    Settings say one) the title stands alone at its foot, with no rule under it."""
    size = round(0.044 * h)
    while size > 8 and _font(font_path, size).getlength(title) > 0.60 * w:      # long titles shrink to fit
        size -= 1
    f_title, f_artist = _font(font_path, size), _font(font_path, round(0.019 * h))
    x0, bottom, gap = round(0.045 * w), round(0.91 * h), round(0.012 * h)

    # everything white is drawn into one coverage mask, bottom line first: artist, rule, title
    mask = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(mask)
    foot = bottom
    if artist.strip():
        y_artist = bottom - f_artist.getbbox("A")[3]
        x = x0
        for ch in artist.upper():                                                # letter-spaced by 0.25 em
            d.text((x, y_artist), ch, fill=round(255 * 0.70), font=f_artist)
            x += f_artist.getlength(ch) + 0.25 * f_artist.size
        y_rule = y_artist - gap
        d.rectangle([x0, y_rule, x0 + round(0.07 * w), y_rule + max(1, round(2 * h / 1440)) - 1], fill=round(255 * 0.60))
        foot = y_rule - gap
    d.text((x0, foot - f_title.getbbox(title)[3]), title, fill=255, font=f_title)

    text = np.asarray(mask, np.float32) / 255.0
    solid = mask.point(lambda v: 255 if v else 0)
    shadow = np.asarray(solid.filter(ImageFilter.GaussianBlur(0.006 * h)), np.float32) / 255.0 * 0.55
    xs, ys = np.arange(w)[None, :], np.arange(h)[:, None]
    # scrim: ink, ridgeline, smoke and cubes put light in this corner; no shadow saves white text on that
    scrim = 0.42 * (1.0 - _smoothstep(0.10 * w, 0.62 * w, xs)) * _smoothstep(0.74 * h, 0.96 * h, ys)

    # "over" in premultiplied space. Scrim and shadow are black: they contribute alpha only.
    alpha = shadow + scrim * (1 - shadow)
    alpha = text + alpha * (1 - text)
    out = np.dstack([text, text, text, alpha])
    return Image.fromarray((np.clip(out, 0, 1) * 255 + 0.5).astype(np.uint8), "RGBA")


def title_alpha(t: float, duration: float, mode: str) -> float:
    """Opacity of the card at time t. intro: in at 1.0-2.2 s, out at 8.0-9.5 s. always: stays in."""
    if mode == "off":
        return 0.0
    rise = float(_smoothstep(1.0, 2.2, t))
    return rise if mode == "always" else rise * (1.0 - float(_smoothstep(8.0, 9.5, t)))
