r"""Phase 3's first comparison (docs/RUST_PORT_PLAN.md 4.4): Pillow's own operations against waveform-image's ports of
them, byte for byte: resizing, the blur, conversions, crops, and text in every font the looks use. Exits 1 when a
picture operation differs at all, or a text by more than 4.2 allows (a few edge pixels of Bahnschrift's SemiBold do, by
up to 4 of 255: skrifa keeps an axis' position in 2.14 where FreeType has 16.16).

  python tools\parity\pictures.py [--exe <waveform-engine.exe>] [--only resize,blur,text]
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from stviz import text as T  # noqa: E402

EXE = ROOT / "engine" / "target" / "release" / "waveform-engine.exe"
OUT = ROOT / ".cache" / "parity" / "pictures"
MODE = {1: "L", 3: "RGB", 4: "RGBA"}
FILTER = {"box": Image.Resampling.BOX, "bicubic": Image.Resampling.BICUBIC, "lanczos": Image.Resampling.LANCZOS}


def picture(rng, w: int, h: int, c: int, kind: str) -> np.ndarray:
    """noise; hard edges (letters and blocks on flat ground); smooth gradients."""
    if kind == "noise":
        return rng.integers(0, 256, (h, w, c), np.uint8)
    y, x = np.mgrid[0:h, 0:w]
    if kind == "smooth":
        a = np.stack([127.5 + 127.4 * np.sin(x / (7.0 + 11 * k) + y / (13.0 + 5 * k) + k) for k in range(c)], -1)
        return a.astype(np.uint8)
    a = np.zeros((h, w, c), np.uint8)
    for _ in range(24):
        x0, y0 = int(rng.integers(0, w)), int(rng.integers(0, h))
        a[y0:y0 + int(rng.integers(1, h // 2 + 2)), x0:x0 + int(rng.integers(1, w // 2 + 2))] = rng.integers(0, 256, c)
    return a


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--exe", default=str(EXE))
    ap.add_argument("--only", default="")
    a = ap.parse_args()
    only = {s for s in a.only.split(",") if s}
    shutil.rmtree(OUT, ignore_errors=True)
    (OUT / "in").mkdir(parents=True)
    (OUT / "rust").mkdir()
    rng = np.random.default_rng(5)
    cases, mine = [], {}

    def add(name: str, case: dict, want) -> None:
        if only and case["op"] not in only:
            return
        case["out"] = name
        cases.append(case)
        mine[name] = want

    pics = {}
    for kind in ("noise", "edges", "smooth"):
        for w, h, c in ((97, 61, 3), (560, 560, 3), (640, 360, 1), (33, 480, 3), (1, 7, 1), (5, 3, 3), (256, 256, 4)):
            arr = picture(rng, w, h, c, kind)
            path = OUT / "in" / f"{kind}_{w}x{h}x{c}.raw"
            path.write_bytes(arr.tobytes())
            pics[(kind, w, h, c)] = (Image.fromarray(arr[..., 0] if c == 1 else arr, MODE[c]), str(path))
    for (kind, w, h, c), (im, path) in pics.items():
        base = {"in": path, "w": w, "h": h, "c": c}
        tag = f"{kind}_{w}x{h}x{c}"
        if c == 4:
            flat = Image.alpha_composite(Image.new("RGBA", im.size, (0, 0, 0, 255)), im).convert("RGB")
            add(f"on_black {tag}", {"op": "on_black", **base}, flat)
            continue
        for f in FILTER:
            for tw, th in ((w, h * 2), (max(w // 3, 1), max(h // 3, 1)), (128, 128), (w * 2 + 1, h * 2 - 1), (max(w // 2, 1), max(h // 9, 1)), (512, 512), (w, h)):
                add(f"resize {tag} {f} {tw}x{th}", {"op": "resize", **base, "filter": f, "to_w": tw, "to_h": th}, im.resize((tw, th), FILTER[f]))
        for r in (0, 0.3, 0.62, 1.0, 1.24, 2.0, 3.96, 6.48, 12.96, 25.0, 37.44, 90.0):
            add(f"blur {tag} {r}", {"op": "blur", **base, "radius": r}, im.filter(ImageFilter.GaussianBlur(r)))
        if c == 3:
            add(f"to_l {tag}", {"op": "to_l", **base}, im.convert("L"))
        for box in ((0, 0, w, h), (-4, -3, w + 5, h // 2 + 1), (w // 3, h // 4, w // 2 + 1, h)):
            add(f"crop {tag} {box}", {"op": "crop", **base, **dict(zip(("x0", "y0", "x1", "y1"), box))}, im.crop(box))

    latin = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.,:;!?'\"()[]{}<>&@#%*+-=/\\|_~^`$" \
            "\u00c0\u00c9\u00d1\u00d6\u00dc\u00df\u00e0\u00e9\u00ea\u00eb\u00ee\u00f1\u00f4\u00f6\u00f8\u00fc\u0153\u20ac\u2013\u2014\u2018\u2019\u201c\u201d\u2026\u2022\u0416\u0436\u042f\u03a9\u03bb"
    extra = {T.FALLBACKS[0]: latin + "\u0259\u1ebf", T.FALLBACKS[1]: "\u3042\u30a2\u6f22\u5b57\u3001\u5149\u306e\u4e2d\u3067", T.FALLBACKS[2]: "\u6c49\u5b57\u5149\u4e0e\u58f0\u97f3",
             T.FALLBACKS[3]: "\ube5b\uc18d\uc73c\ub85c", T.FALLBACKS[4]: "\u0939\u093f\u0928\u094d\u0926\u0940", T.FALLBACKS[5]: "\u0e41\u0e2a\u0e07\u0e2a\u0e27\u0e48\u0e32\u0e07",
             T.FALLBACKS[6]: "\u2605\u266b\u2764\u2192", T.FALLBACKS[7]: "\U0001f600\u2764\U0001f3b5"}
    sizes = (10, 16, 21, 27, 42, 56, 63, 72, 84, 108, 144, 216)
    for path, chars, weights in [(T.BAHNSCHRIFT, latin, ("", "Regular", "SemiBold", "Bold", "Light", "SemiBold Condensed"))] + [(p, extra[p], ("",)) for p in T.FALLBACKS]:
        for weight in weights:
            for size in sizes:
                f = T._font.__wrapped__(path, size, weight)
                texts = list(chars) + ["AV To Tyr", "Velvet Eclipse", ""]
                name = f"{Path(path).stem} {weight or '-'} {size}"
                add(f"metrics {name}", {"op": "metrics", "font": path, "size": size, "weight": weight, "texts": texts},
                    [*f.getmetrics(), [[f.getlength(t), *f.getbbox(t)] for t in texts]])
                cell, cols = int(size * 1.7) + 6, 16
                im = Image.new("L", (cell * cols, cell * (len(chars) // cols + 2)), 0)
                d = ImageDraw.Draw(im)
                # every letter alone on a sheet of its own cells: one case a letter, so that a difference names the letter
                for i, ch in enumerate(chars):
                    x, y = 3 + 0.37 * (i % 5), 2.0
                    one = Image.new("L", (cell, cell), 0)
                    ImageDraw.Draw(one).text((x, y), ch, fill=255, font=f)
                    add(f"text {name} U+{ord(ch):04X}", {"op": "text", "font": path, "size": size, "weight": weight, "text": ch, "x": x, "y": y, "w": cell, "h": cell,
                                                         "fill": 255}, one)
                line = Image.new("L", (cell * 9, cell), 0)
                ImageDraw.Draw(line).text((5, 3), "Velvet AV To", fill=178, font=f)
                add(f"text {name} line", {"op": "text", "font": path, "size": size, "weight": weight, "text": "Velvet AV To", "x": 5, "y": 3, "w": cell * 9, "h": cell,
                                          "fill": 178}, line)
                del d, im

    (OUT / "cases.json").write_text(json.dumps(cases), encoding="utf-8")
    subprocess.run([a.exe, "dev", "pictures", str(OUT / "cases.json"), str(OUT / "rust")], check=True)
    sizes_rs = json.loads((OUT / "rust" / "sizes.json").read_text(encoding="utf-8"))
    kinds: dict[str, list] = {}
    for case in cases:
        name, want = case["out"], mine[case["out"]]
        if case["op"] == "metrics":
            got = sizes_rs[name]
            bad = [] if got[:2] == want[:2] else [f"ascent, descent {got[:2]} not {want[:2]}"]
            bad += [f"{t!r}: {g} not {w}" for t, g, w in zip(case["texts"], got[2], want[2]) if [float(v) for v in g] != [float(v) for v in w]]
            kinds.setdefault("metrics", []).append((name, len(bad), bad[:3]))
            continue
        w, h, c = sizes_rs[name]
        got = np.fromfile(OUT / "rust" / f"{name}.raw", np.uint8).reshape(h, w, c).astype(int)
        ref = np.asarray(want).reshape(want.height, want.width, -1).astype(int)
        d = np.abs(got - ref) if got.shape == ref.shape else np.full((1, 1, 1), 999)
        kinds.setdefault(case["op"], []).append((name, int(d.max(initial=0)), float(d.mean()) if d.size else 0.0))
    worst = 0
    for kind, rows in kinds.items():
        off = [r for r in rows if r[1]]
        worst += sum(kind != "text" or r[1] > 8 or r[2] > 1.0 for r in off)
        print(f"{kind:9s} {len(rows) - len(off)} of {len(rows)} identical")
        for r in sorted(off, key=lambda r: -r[1])[:12]:
            print("   ", *r)
    shutil.rmtree(OUT, ignore_errors=True)
    sys.exit(1 if worst else 0)


if __name__ == "__main__":
    main()
