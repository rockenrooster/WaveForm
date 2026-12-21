r"""Phase 3's covers (docs/RUST_PORT_PLAN.md 4.2): everything stviz/cover.py makes of each song's cover, against
image::cover's (waveform-engine dev cover): the cropped cover, its hues and palette, the square enlarged, the sprite, the
backdrop at three fits, the tint, the badge in every palette's colours, the title card and lyric pictures.

  python tools\parity\covers.py --songs "D:\Music\Music\Static Trapeze" [--songs ...] [--badge <picture>] [--only "Song"] [--exe ..]

The pictures stay in .cache\parity\covers only while they are compared.
"""
from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from stviz import cover as C, gl, lyrics as L, overlay  # noqa: E402

EXE = ROOT / "engine" / "target" / "release" / "waveform-engine.exe"
OUT = ROOT / ".cache" / "parity" / "covers"
EXTS = {".flac", ".mp3", ".wav", ".m4a", ".mp4", ".ogg", ".opus", ".aac"}


class _Tex:
    """A stand-in for the engine's textures: keeps the bytes lyrics.Track.pic uploads."""
    def __init__(self, size, c, data): self.size, self.c, self.data = size, c, data
    def build_mipmaps(self): pass
    def release(self): pass


class _Eng:
    def __init__(self, w, h): self.w, self.h, self.ctx = w, h, self
    def texture(self, size, c, data): return _Tex(size, c, data)


def python(song: Path, badge: str) -> dict:
    """{name: an array (a picture) or anything JSON holds}"""
    art = C.load(str(song))
    out = {"cover": np.asarray(art), "hues": list(C.hues(art)), "palette": C.palette(art), "lightness": None}
    from stviz.mood import oklab
    px = np.asarray(art.convert("RGB").resize((96, 96)), np.float64).reshape(-1, 3) / 255
    out["lightness"] = float(oklab(px ** 2.2)[:, 0].mean())
    sq = C.square(art)
    out["enlarge"] = np.asarray(C.enlarge(sq))
    for d in (138, 411, 824):
        out[f"sprite_{d}"] = np.asarray(C.sprite(art, d))
    out["sprite_flat"] = np.asarray(C.sprite(art, 411, rim=0.0))
    own, emb, ice = C.palette(art), C.emblem_palette(), gl.palette_hex()["ice"]
    out["backdrop_own"] = np.asarray(C.backdrop(art, own, 0.25))
    out["backdrop_emblem"] = np.asarray(C.backdrop(art, emb, 0.75, fit=0.4))
    out["backdrop_ice"] = np.asarray(C.backdrop(art, ice, 0.75, fit=1.0))
    out["tint"] = np.asarray(C.tint(art, ["#ff2020", "#101010", "#20ff80", "#777799", "#f0f0ff"], 0.75))
    mark = C.emblem(badge)
    out["emblem"] = np.asarray(mark)
    out["equalizer"] = C._stacked_bars(mark)
    out["meter"] = [[float(v) for v in side] for side in C._meter_colors(mark)]
    out["recolor_cover"] = np.asarray(C.recolor(mark, art))
    out["recolor_ice"] = np.asarray(C.recolor(mark, art, C.palette_hues(ice)))
    title, artist = song.stem, "Static Trapeze"
    for w, h in ((1920, 1080), (640, 360), (2560, 1440)):
        out[f"title_{h}"] = np.asarray(overlay.title_card(w, h, title, artist))
    lines = [title, "Every signal calls, and the AV To Ty line runs on until it has to be broken on two rows by the engine", "Caf\u00e9 \u00fcber \u5149\u306e\u4e2d\u3067"]
    for w, h in ((1920, 1080), (640, 360)):
        track = L.Track(_Eng(w, h), [L.Lyric(0.0, 1.0, t) for t in lines], "karaoke", np.ones((5, 3), np.float32))
        for i in range(len(lines)):
            for role in ("big", "small", "rise", "cinema"):
                p = track.pic(i, role)
                out[f"lyric_{h}_{i}_{role}"] = np.frombuffer(p.tex.data, np.uint8).reshape(p.h, p.w, 4)
                out[f"lyric_{h}_{i}_{role}_at"] = [p.ink_w, [list(w) for w in p.words], p.left, p.base, p.size, p.split, p.n0]
    return out


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--songs", action="append", required=True)
    ap.add_argument("--badge", default="")
    ap.add_argument("--only", default="")
    ap.add_argument("--exe", default=str(EXE))
    a = ap.parse_args()
    only = {s.strip() for s in a.only.split(",") if s.strip()}
    songs = sorted((p for d in a.songs for p in Path(d).iterdir() if p.suffix.lower() in EXTS and (not only or p.stem in only)), key=lambda p: p.stem.lower())
    totals: dict[str, list] = {}
    failed = 0
    for song in songs:
        folder = OUT / song.stem
        shutil.rmtree(folder, ignore_errors=True)
        folder.mkdir(parents=True)
        subprocess.run([a.exe, "dev", "cover", str(song), a.badge, str(folder)], check=True)
        rust = json.loads((folder / "index.json").read_text(encoding="utf-8"))
        bad, soft = [], []
        for name, want in python(song, a.badge).items():
            if name not in rust:
                bad.append(f"{name} missing")
                continue
            if not isinstance(want, np.ndarray):
                same = json.loads(json.dumps(want)) == rust[name]
                totals.setdefault(name, []).append(0 if same else 1)
                if not same:
                    bad.append(f"{name}: {rust[name]} not {want}"[:200])
                continue
            w, h, c = rust[name]
            got = np.fromfile(folder / f"{name}.raw", np.uint8).reshape(h, w, c)
            if got.shape != want.reshape(want.shape[0], want.shape[1], -1).shape:
                bad.append(f"{name}: size {got.shape} not {want.shape}")
                continue
            d = np.abs(got.astype(int) - want.reshape(got.shape))
            totals.setdefault(name, []).append(int(d.max()))
            if d.max() > 2 or d.mean() > 0.25:
                (soft if name.startswith("lyric") and d.max() <= 8 and d.mean() <= 0.25 else bad).append(f"{name}: up to {d.max()}, mean {d.mean():.4f}")
            elif d.max():
                soft.append(f"{name}: up to {d.max()} in {int((d > 0).sum())} of {d.size}")
        shutil.rmtree(folder, ignore_errors=True)
        failed += bool(bad)
        print(f"{song.stem[:34]:<34} {'OUTSIDE: ' + '; '.join(bad[:5]) if bad else 'identical' if not soft else 'within: ' + '; '.join(soft[:5])}", flush=True)
    print(f"\n{len(songs) - failed} of {len(songs)} songs within 4.2; not identical everywhere:", {k: f"{sum(v > 0 for v in vs)} of {len(vs)}, up to {max(vs)}"
                                                                                                   for k, vs in totals.items() if any(vs)} or "nothing")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
