"""Text set properly for the video: the font's own kerning, its weights, and a fallback for letters it does not have.

Pillow here has no text shaping (no libraqm): it puts every letter at its plain advance, so "AV", "To" or "Ty" keep
gaps a typesetter would close. At the size lyrics are shown that looks cheap. So the pair kerning is read from the
font itself (its OpenType GPOS table, pair adjustment lookups of the "kern" feature, formats 1 and 2, also inside
extension lookups) and every letter is placed by hand. Nothing but the standard library and Pillow.

    face = Face(r"C:\\Windows\\Fonts\\bahnschrift.ttf")
    line = face.layout("Take me to your light", size=72, weight="SemiBold", tracking=0.0)
    mask = face.render(line, scale=2)          # an "L" image, 2x the size, the words' boxes in line.words

A variable font's kerning is read at its default instance (its variation deltas are left out): for the weights in
between the difference is a fraction of a pixel.
"""
from __future__ import annotations

import os
import struct
from dataclasses import dataclass, field
from functools import lru_cache

from PIL import Image, ImageDraw, ImageFont

BAHNSCHRIFT = r"C:\Windows\Fonts\bahnschrift.ttf"
# Letters the main font lacks (CJK, Thai, Hindi, Hebrew, Arabic...) come from the first of these that has them.
FALLBACKS = (r"C:\Windows\Fonts\segoeui.ttf", r"C:\Windows\Fonts\YuGothM.ttc", r"C:\Windows\Fonts\msyh.ttc",
             r"C:\Windows\Fonts\malgun.ttf", r"C:\Windows\Fonts\Nirmala.ttc", r"C:\Windows\Fonts\leelawui.ttf",
             r"C:\Windows\Fonts\seguisym.ttf", r"C:\Windows\Fonts\seguiemj.ttf")


# ------------------------------------------------------------------------------------------------ the font file
class _Sfnt:
    """The tables of a TrueType / OpenType file (the first font of a collection)."""

    def __init__(self, path: str):
        self.data = data = open(path, "rb").read()
        off = 0
        if data[:4] == b"ttcf":
            off = struct.unpack_from(">I", data, 12)[0]
        n = struct.unpack_from(">H", data, off + 4)[0]
        self.tables = {}
        for i in range(n):
            tag, _, toff, tlen = struct.unpack_from(">4sIII", data, off + 12 + 16 * i)
            self.tables[tag.decode("latin-1")] = (toff, tlen)

    def u16(self, o): return struct.unpack_from(">H", self.data, o)[0]
    def i16(self, o): return struct.unpack_from(">h", self.data, o)[0]
    def u32(self, o): return struct.unpack_from(">I", self.data, o)[0]

    def units_per_em(self) -> int:
        return self.u16(self.tables["head"][0] + 18)

    def cmap(self) -> dict[int, int]:
        """Unicode code point -> glyph id (format 4 and 12 subtables of a Unicode encoding)."""
        base = self.tables["cmap"][0]
        out: dict[int, int] = {}
        for i in range(self.u16(base + 2)):
            pid, eid, off = struct.unpack_from(">HHI", self.data, base + 4 + 8 * i)
            if (pid, eid) not in ((3, 1), (3, 10), (0, 3), (0, 4), (0, 6)):
                continue
            t = base + off
            fmt = self.u16(t)
            if fmt == 4:
                segs = self.u16(t + 6) // 2
                ends, starts = t + 14, t + 16 + 2 * segs
                deltas, ranges = starts + 2 * segs, starts + 4 * segs
                for s in range(segs):
                    end, start = self.u16(ends + 2 * s), self.u16(starts + 2 * s)
                    delta, ro = self.i16(deltas + 2 * s), self.u16(ranges + 2 * s)
                    for c in range(start, min(end, 0xFFFE) + 1):
                        if ro == 0:
                            g = (c + delta) & 0xFFFF
                        else:
                            g = self.u16(ranges + 2 * s + ro + 2 * (c - start))
                            g = (g + delta) & 0xFFFF if g else 0
                        if g:
                            out.setdefault(c, g)
            elif fmt == 12:
                for k in range(self.u32(t + 12)):
                    start, end, g0 = struct.unpack_from(">III", self.data, t + 16 + 12 * k)
                    for c in range(start, end + 1):
                        out.setdefault(c, g0 + c - start)
        return out

    def _coverage(self, o) -> dict[int, int]:
        """Glyph id -> coverage index."""
        fmt = self.u16(o)
        if fmt == 1:
            return {self.u16(o + 4 + 2 * i): i for i in range(self.u16(o + 2))}
        out = {}
        for i in range(self.u16(o + 2)):
            start, end, first = struct.unpack_from(">HHH", self.data, o + 4 + 6 * i)
            for g in range(start, end + 1):
                out[g] = first + g - start
        return out

    def _classes(self, o) -> dict[int, int]:
        """Glyph id -> class (class 0 for glyphs not listed)."""
        fmt = self.u16(o)
        if fmt == 1:
            start = self.u16(o + 2)
            return {start + i: self.u16(o + 6 + 2 * i) for i in range(self.u16(o + 4))}
        out = {}
        for i in range(self.u16(o + 2)):
            a, b, c = struct.unpack_from(">HHH", self.data, o + 4 + 6 * i)
            for g in range(a, b + 1):
                out[g] = c
        return out

    @staticmethod
    def _value_size(fmt: int) -> int:
        return 2 * bin(fmt & 0xFF).count("1")

    def _x_advance(self, o, fmt: int) -> int:
        """The XAdvance of a ValueRecord at o (0 when the record has none)."""
        if not fmt & 0x0004:
            return 0
        skip = 2 * bin(fmt & 0x0003).count("1")             # XPlacement, YPlacement come first
        return self.i16(o + skip)

    def kerning(self) -> "_Kerning":
        """The pair adjustments of the GPOS "kern" feature, in font units."""
        k = _Kerning()
        if "GPOS" not in self.tables:
            return k
        g = self.tables["GPOS"][0]
        feat_list, lookup_list = g + self.u16(g + 6), g + self.u16(g + 8)
        lookups: set[int] = set()
        for i in range(self.u16(feat_list)):
            tag = self.data[feat_list + 2 + 6 * i: feat_list + 6 + 6 * i]
            if tag == b"kern":
                f = feat_list + self.u16(feat_list + 6 + 6 * i)
                lookups.update(self.u16(f + 4 + 2 * j) for j in range(self.u16(f + 2)))
        for li in sorted(lookups):
            lk = lookup_list + self.u16(lookup_list + 2 + 2 * li)
            ltype = self.u16(lk)
            for s in range(self.u16(lk + 4)):
                st = lk + self.u16(lk + 6 + 2 * s)
                kind = ltype
                if kind == 9:                                  # extension: the real subtable is further on
                    kind, st = self.u16(st + 2), st + self.u32(st + 4)
                if kind == 2:
                    self._pair_pos(st, k)
        return k

    def _pair_pos(self, st: int, k: "_Kerning") -> None:
        fmt, cov, vf1, vf2 = struct.unpack_from(">HHHH", self.data, st)
        coverage = self._coverage(st + cov)
        s1, s2 = self._value_size(vf1), self._value_size(vf2)
        if fmt == 1:
            n = self.u16(st + 8)
            sets = [st + self.u16(st + 10 + 2 * i) for i in range(n)]
            for first, ci in coverage.items():
                if ci >= n:
                    continue
                ps = sets[ci]
                for j in range(self.u16(ps)):
                    rec = ps + 2 + j * (2 + s1 + s2)
                    second = self.u16(rec)
                    v = self._x_advance(rec + 2, vf1)
                    if v:
                        k.pairs.setdefault(first, {}).setdefault(second, v)
        elif fmt == 2:
            cd1, cd2, n1, n2 = struct.unpack_from(">HHHH", self.data, st + 8)
            c1, c2 = self._classes(st + cd1), self._classes(st + cd2)
            matrix = st + 16
            values = {}
            for a in range(n1):
                for b in range(n2):
                    rec = matrix + (a * n2 + b) * (s1 + s2)
                    v = self._x_advance(rec, vf1)
                    if v:
                        values[(a, b)] = v
            if values:
                k.class_tables.append((set(coverage), c1, c2, values))


@dataclass
class _Kerning:
    pairs: dict[int, dict[int, int]] = field(default_factory=dict)
    class_tables: list = field(default_factory=list)

    def get(self, a: int, b: int) -> int:
        """Font units between glyphs a and b. The first subtable that covers the pair decides."""
        v = self.pairs.get(a, {}).get(b)
        if v is not None:
            return v
        for covered, c1, c2, values in self.class_tables:
            if a in covered:
                return values.get((c1.get(a, 0), c2.get(b, 0)), 0)
        return 0


# ------------------------------------------------------------------------------------------------ setting a line
@dataclass
class Glyph:
    ch: str
    x: float              # left edge of its advance, pixels at the layout size
    advance: float
    font: str             # which file draws it (the main font or a fallback)


@dataclass
class Line:
    text: str
    size: int
    weight: str
    glyphs: list[Glyph]
    width: float          # pixels at the layout size
    ascent: int
    descent: int
    words: list[tuple[int, int, float, float]]   # (first char, end char, x0, x1) of each word, pixels


@lru_cache(maxsize=16)
def _sfnt(path: str):
    s = _Sfnt(path)
    return s, s.cmap(), s.kerning(), s.units_per_em()


@lru_cache(maxsize=64)
def _font(path: str, size: int, weight: str):
    f = ImageFont.truetype(path, size)
    if weight:
        try:
            f.set_variation_by_name(weight)
        except (OSError, ValueError):            # not a variable font, or no such instance: its own weight
            pass
    return f


class Face:
    def __init__(self, path: str = BAHNSCHRIFT):
        self.path = path if path and os.path.exists(path) else BAHNSCHRIFT
        self._s, self.cmap, self.kern, self.upm = _sfnt(self.path)

    def _source(self, ch: str) -> str:
        if ord(ch) in self.cmap or ch.isspace():
            return self.path
        for p in FALLBACKS:
            if os.path.exists(p) and ord(ch) in _sfnt(p)[1]:
                return p
        return self.path

    def layout(self, text: str, size: int, weight: str = "SemiBold", tracking: float = 0.0) -> Line:
        """Places every letter: its advance, plus the pair kerning with the letter before it (same font), plus
        `tracking` em of letter spacing."""
        f = _font(self.path, size, weight)
        glyphs, x, prev = [], 0.0, None
        for ch in text:
            src = self._source(ch)
            fnt = f if src == self.path else _font(src, size, "")
            if prev is not None and src == self.path and prev[1] == self.path:
                a, b = self.cmap.get(ord(prev[0]), 0), self.cmap.get(ord(ch), 0)
                x += self.kern.get(a, b) * size / self.upm
            adv = fnt.getlength(ch)
            glyphs.append(Glyph(ch, x, adv, src))
            x += adv + tracking * size
            prev = (ch, src)
        width = x - (tracking * size if glyphs else 0.0)
        ascent, descent = f.getmetrics()
        words, i = [], 0
        while i < len(text):
            if text[i].isspace():
                i += 1
                continue
            j = i
            while j < len(text) and not text[j].isspace():
                j += 1
            words.append((i, j, glyphs[i].x, glyphs[j - 1].x + glyphs[j - 1].advance))
            i = j
        return Line(text, size, weight, glyphs, width, ascent, descent, words)

    def render(self, line: Line, scale: int = 2, pad: float = 0.6) -> tuple[Image.Image, int, int]:
        """The line as an "L" coverage image, drawn at `scale` times its layout size (for crisp edges after any
        transform), with `pad` em of empty border all round (room for its glow). Returns (image, left, top): where
        the line's origin (its left edge, top of the ascent) sits in the image, in image pixels."""
        s = scale
        size = line.size * s
        margin = round(pad * size)
        w = int(line.width * s) + 2 * margin + 2
        h = (line.ascent + line.descent) * s + 2 * margin
        img = Image.new("L", (max(w, 1), max(h, 1)), 0)
        d = ImageDraw.Draw(img)
        for g in line.glyphs:
            if g.ch.isspace():
                continue
            fnt = _font(g.font, size, line.weight if g.font == self.path else "")
            d.text((margin + g.x * s, margin), g.ch, fill=255, font=fnt)
        return img, margin, margin


def fit(face: Face, text: str, size: int, max_width: float, weight: str = "SemiBold", tracking: float = 0.0,
        min_scale: float = 0.78) -> list[Line]:
    """`text` set at `size`, or smaller (down to min_scale of it) to fit max_width, or else broken into two
    balanced rows at the largest size that fits (lyrics are never cut)."""
    line = face.layout(text, size, weight, tracking)
    if line.width <= max_width:
        return [line]
    smaller = max(int(size * min_scale), round(size * max_width / max(line.width, 1)))
    if smaller >= size * min_scale:
        return [face.layout(text, smaller, weight, tracking)]
    words = text.split()
    best, best_w = None, None
    for k in range(1, len(words)):                       # the break that leaves the rows most even
        a, b = " ".join(words[:k]), " ".join(words[k:])
        wa, wb = face.layout(a, size, weight, tracking).width, face.layout(b, size, weight, tracking).width
        if best_w is None or max(wa, wb) < best_w:
            best, best_w = (a, b), max(wa, wb)
    if best is None:
        return [face.layout(text, smaller, weight, tracking)]
    s2 = min(size, int(size * max_width / max(best_w, 1)))
    return [face.layout(best[0], s2, weight, tracking), face.layout(best[1], s2, weight, tracking)]


if __name__ == "__main__":                                 # a self-check: the font's kerning is found and used
    face = Face()
    pairs = {p: face.kern.get(face.cmap[ord(p[0])], face.cmap[ord(p[1])]) for p in ("AV", "To", "Ty", "LT", "Wa", "ov")}
    print("upm", face.upm, "kerning (font units):", pairs)
    assert pairs["AV"] < 0 and pairs["To"] < 0, "no kerning read from the font"
    a = face.layout("AV To", 200)
    plain = sum(face.layout(c, 200).glyphs[0].advance for c in "AV To")
    print(f"'AV To' at 200 px: {a.width:.1f} px kerned, {plain:.1f} px plain")
    assert a.width < plain - 5
    print("text OK")
