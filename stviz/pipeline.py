"""One song, start to finish (PLAN.md 6.3): analysis, render, encode, flash check, sidecar.

stviz/preview.py clip() is the same loop without the title, fades, flash check and cleanup.
"""
from __future__ import annotations

import json
import os
import sys
import time
from pathlib import Path

import numpy as np

from . import cover
from .config import write_atomic
from .analyze import Features, analyze, drop_mix
from .encode import open_encoder
from .gl import ROOT, Engine, cover_px, hex_to_linear, song_gain, song_soft
from .overlay import title_alpha, title_card
from .preview import flash_rate, luminance_cells, thumb


def _ramp(length: float, x: float) -> float:
    """smoothstep(0, length, x); a length of 0 means no fade."""
    if length <= 0:
        return 1.0
    t = min(max(x / length, 0.0), 1.0)
    return t * t * (3 - 2 * t)


def prepare(song: Path, cfg: dict) -> Features:
    """Analyse first, so the caller can pick the look knowing whether the song has drops."""
    q = cfg["quality"][cfg["video"]["quality"]]
    return analyze(str(song), q["fps"], trim=cfg["timing"]["trim_silence"], drops_at=cfg.get("drops", {}).get(song.stem),
                   find_drops=cfg["timing"].get("drops", True))


def render_song(song: Path, out: Path, cfg: dict, f: Features, look, progress=None) -> dict:
    """Render f with look into out (an .mp4) plus out.look.json. progress(done, total) per frame.
    Writes to a .part file first: an interrupted render never leaves a half video behind."""
    q = cfg["quality"][cfg["video"]["quality"]]
    w, h, mode = q["width"], q["height"], cfg["title"]["show"]
    part, enc, t0 = out.with_suffix(".part.mp4"), None, time.time()
    lum = np.empty((f.n, 144), np.float32)                 # per-frame luminance grid for the flash check
    eng = Engine(w, h, q["samples"])
    try:                                                   # which GPU and driver made it: engine.log, for a crash elsewhere
        print(f"gpu: {eng.ctx.info['GL_RENDERER']} | {eng.ctx.info['GL_VERSION']} | {w}x{h} x{q['samples']}", file=sys.stderr, flush=True)
    except Exception:
        pass
    eng.song = song_gain(look.mood)                        # a calm song hits softer than an intense one, even in its drops
    eng.soft = song_soft(look.mood)                        # and its hits are drawn smoother
    try:
        art = cover.load(str(song))
        a, b = eng.load(look.main), (eng.load(look.drop) if look.drop else None)
        circle = eng.load(look.circle or "circle_none")            # the disc is always on
        eng.hit_soft = float(a.meta.get("hit_soft", 0.0))          # a world that wants its hits softer than the song's (emblem)
        eng.ring_soft = float(a.meta.get("ring_soft", 0.0))        # or only the drop's ring (eclipse, skyline)
        # The look's colours: from the cover, the channel's own or a named palette, or the song's own (the app's Colors)
        own = cover.song_tuning(cfg, song.stem)
        eng.react = cover.reacting(cfg.get("react"), own)          # the owner's multipliers on the house reactions, or the song's own
        name, colors = cover.look_colors(art, look.palette, own)
        shown = colors if cover.recolored(own) or name in ("cover", "emblem") else None    # a named palette's backdrop: as before
        back, disc = cover.dress(art, a.meta, name, cover_px(h, a, b), shown, str(cfg["look"].get("badge") or ""),
                                 tuned=cover.recolored(own), disc=(own or {}).get("badge"))
        eng.set_art(back)                                      # the cover's square, enlarged with firm edges (the channel look: its backdrop)
        eng.set_cover(disc)                                    # the cover in the disc (the channel look: the emblem)
        if mode != "off":
            eng.set_overlay(title_card(w, h, song.stem, cfg["title"]["artist"], cfg["title"]["font"]))
        mix = drop_mix(f, cfg["look"]["drop_scene_share"]) if b else np.zeros(f.n, np.float32)
        pal = hex_to_linear(colors)
        # Lyrics, on every look, when the song has them (lyrics/<title>.lrc). On the Default looks the figure makes room
        # under them (gl applies the layout to those only). They were on the Default looks alone at first; the owner then
        # missed them on a world (Bokeh) and chose "every look".
        from . import timing
        if timing.wanted(cfg, song.stem):
            from . import lyrics
            lines = lyrics.load(ROOT, song.stem, f.duration)
            if lines:
                eng.lyrics = lyrics.Track(eng, lines, timing.style_for(cfg, song.stem), pal, cfg["title"]["font"],
                                          world=a.meta.get("disc_art") != "emblem")
                eng.layout = lyrics.LAYOUT if cfg["look"].get("lyrics_room", True) else (0.0, 1.0)   # Settings: Make room
        enc = open_encoder(str(part), w, h, f.fps, str(song), f.duration, crf=cfg["video"]["crf"], preset=cfg["video"]["preset"])
        for i in range(f.n):
            t = i / f.fps
            fade = _ramp(cfg["timing"]["fade_in"], t) * _ramp(cfg["timing"]["fade_out"], f.duration - t)
            title = title_alpha(t, f.duration, mode) * (1.0 - eng.lyrics.presence(t) if eng.lyrics else 1.0)   # it gives way to lyrics
            frame = eng.frame(f, i, a, b, mix[i], pal=pal, seed=look.seed, fade=fade, overlay=title, circle=circle)
            lum[i] = luminance_cells(thumb(frame, w, h))
            try:
                enc.stdin.write(frame)
            except BrokenPipeError:
                raise RuntimeError("ffmpeg stopped while encoding (disk full? see its message above)") from None
            if progress:
                progress(i + 1, f.n)
        enc.stdin.close()
        if enc.wait() != 0:
            raise RuntimeError(f"ffmpeg failed with exit code {enc.returncode}")
        # the scenes were tuned on two songs; this covers every other song x scene x palette x seed
        flashes = flash_rate(lum, f.fps)
        elapsed = time.time() - t0
        stats = {"frames": f.n, "seconds": elapsed, "fps": f.n / elapsed, "drops": len(f.drops),
                 "flash": float(flashes.max()), "flash_over_s": float((flashes > 3).sum() / f.fps)}
        try:
            os.replace(part, out)
        except PermissionError:
            raise RuntimeError(f'could not overwrite "{out.name}": is it open in a video player?') from None
        side = out.with_suffix(".look.json")
        try:                                               # the song's raw mood measures (tools/replan_looks.py) survive a re-render
            keep = {k: v for k, v in json.loads(side.read_text(encoding="utf-8")).items() if k == "measures"}
        except (OSError, ValueError, AttributeError):
            keep = {}
        try:                                               # the song's look: never half a file after a crash
            write_atomic(side, json.dumps(
                {**keep, "main": look.main, "drop": look.drop, "circle": circle.id, "palette": look.palette, "colors": colors, "own_colors": own,
                 "seed": look.seed, "mood": look.mood,
                 "drops": [list(d) for d in f.drops], "duration": f.duration, "quality": cfg["video"]["quality"],
                 "flash": stats["flash"], "flash_over_s": stats["flash_over_s"]}))
        except OSError as e:                               # the video is made: a sidecar held open is a warning, not a failure
            print(f"warning: {side.name} was not written ({e}); looks.json still keeps the look", file=sys.stderr)
        return stats
    finally:
        if enc is not None and enc.poll() is None:
            enc.kill()
            enc.wait()
        if part.exists():
            part.unlink()
        eng.close()
