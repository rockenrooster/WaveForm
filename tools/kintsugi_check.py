r"""Kintsugi's pieces, measured (shaders/scenes/kintsugi.glsl, stviz/kintsugi.py): does any go through another, does any move
with a jolt, are the copies of a quick one close enough together to be a blur.

    python tools\kintsugi_check.py "D:\Songs\Song.flac" [--seed 0.37] [--from 50 --to 80]
    python tools\kintsugi_check.py "D:\Songs\Song.flac" --sheets 24        many sheets, a few moments each

The owner's notes on the first draft (2026-12-21): "lots of z fighting in the shards", "shards going back to the same place
and stopping abruptly is jarring", "kick waves during full shard separations are also jarring for the shards". Measured, that
draft had 30 to 90 pairs of pieces through each other in a drop, 99 px deep; a kick changed a piece's pace by 35 to 50 px a
frame at once, and all of them came home at 19 to 26 px a frame and stood still on the next.

Where a piece is on a frame is read back from the look's own vertex stage, fed by the engine: there is no second copy of the
motion to keep in step. All lengths are pixels of a 1440p picture. tests/acceptance.py (5k) uses this on its own song.
"""
from __future__ import annotations

import argparse
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import moderngl
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from stviz import gl, kintsugi as K  # noqa: E402
from stviz.analyze import events_of  # noqa: E402

PX = 720.0                        # pixels a unit of the picture's plane at 1440p
EYE = 3.6                         # how far off the eye is (kintsugi.glsl)
NEAR = 0.003                      # units a piece's outline must be inside another to count: 2 px


class Sheet:
    """The pieces of one seed's sheet on the frames of one song."""

    def __init__(self, f, seed: float = 0.37, pal=None):
        self.f, self.pal = f, gl.palettes()["static"] if pal is None else pal
        e = self.eng = gl.Engine(64, 36, samples=1, shutter=0.0)
        self.scene, self.ring = e.load("kintsugi"), e.load("circle_none")
        head = "#version 330 core\n#define WF_SOLID\n" + e.common + "\n#define WF_SOLID_VERTEX\n#line 1\n"
        self.prog = e.ctx.program(vertex_shader=head + (gl.SH / "scenes" / "kintsugi.glsl").read_text(encoding="utf-8"), varyings=("v_w", "v_X", "v_Y"))
        gl._set(self.prog, u_spec=0, u_wave=1, u_prev=2, u_art=3, u_noise=4, u_ring=5, **gl.Solid.UNITS)
        self.scene.programs = [self.scene.prog, self.prog]     # nothing is drawn: only the engine's uniforms are wanted
        self.scene.solid.ready = self.scene.solid.draw = self.scene.solid.lamp = lambda *a, **k: None
        e._pass, e._finish = (lambda *a, **k: None), (lambda *a, **k: b"")
        self.vbo = None
        self.cut(seed)

    def close(self):
        self.eng.close()

    def cut(self, seed: float) -> None:
        """Another sheet, the same song."""
        self.seed = seed
        v, _ = K.geometry(seed)
        pieces, rng = K.fracture(seed)
        o = self.o = K._Outlines(pieces, K._Bend(rng))
        one = v[12 * len(o.xy) + 3 * o.start + 2].copy()       # a vertex of every piece, put on its middle: it goes where the piece goes
        assert np.allclose(one[:, 8:10], o.mid, atol=1e-5)
        one[:, :2] = o.mid
        self.sliver, self.from_badge = one[:, 19] > 0.5, np.hypot(one[:, 10], one[:, 11])
        self.thick = np.where(self.sliver, 0.030, 0.026 + 0.125 * np.minimum(one[:, 14], 0.34))
        self.under = K._inset(o, np.minimum(K.TAPER * self.thick, 0.30 * one[:, 15]))
        idx = np.minimum(np.arange(o.count.max())[None], o.count[:, None] - 1) + o.start[:, None]
        self.loc = o.xy[idx] - o.mid[:, None]
        self.box = np.concatenate([self.loc.min(1), self.loc.max(1)], 1)
        self.reach = np.hypot(self.loc[..., 0], self.loc[..., 1]).max(1) + 0.5 * self.thick
        names = [f"a_{i}" for i in range(5)]
        have = [n for n in names if self.prog.get(n, None) is not None]
        if self.vbo is not None:
            self.vao.release()
            self.vbo.release()
        c = self.eng.ctx
        self.vbo = c.buffer(np.ascontiguousarray(one, np.float32).tobytes())
        self.vao = c.vertex_array(self.prog, [(self.vbo, " ".join("4f" if n in have else "4x4" for n in names), *have)])

    def places(self, frames) -> np.ndarray:
        """[frames, pieces, 9]: every piece's middle, and its own x and y axes, as the camera has them."""
        k, out = len(self.thick), []
        for part in np.array_split(np.asarray(frames), max(1, len(frames) // 1500)):
            back = self.eng.ctx.buffer(reserve=len(part) * k * 36)
            for j, i in enumerate(part):
                self.eng.frame(self.f, int(i), self.scene, pal=self.pal, seed=self.seed, circle=self.ring)
                self.vao.transform(back, moderngl.POINTS, buffer_offset=j * k * 36)
            out.append(np.frombuffer(back.read(), np.float32).reshape(len(part), k, 9).copy())
            back.release()
        return np.concatenate(out)

    @property
    def state(self) -> np.ndarray:
        return self.eng._states[K]

    def touching(self, place, least: float = NEAR, seen: bool = True) -> list:
        """[(a, b, depth)]: pieces that go through each other, the deepest first. Every edge of a's upper and lower outline is
        looked at in b's own frame; depth is how far such a point is from b's nearest face. seen: only what is in the picture."""
        o, at, X, Y = self.o, place[:, :3], place[:, 3:6], place[:, 6:9]
        Z = np.cross(X, Y)
        ok = np.ones(len(at), bool)
        if seen:
            w = 1.0 - at[:, 2] / EYE
            ok = (w > 0.15) & (np.abs(at[:, 0]) < 1.95 * w + self.reach) & (np.abs(at[:, 1]) < 1.12 * w + self.reach)
        d = at[:, None] - at[None]
        near = ((d * d).sum(2) < (self.reach[:, None] + self.reach[None]) ** 2) & ok[:, None] & ok[None]
        np.fill_diagonal(near, False)
        a, b = np.nonzero(near)
        dot = lambda p, q: np.einsum("pk,pk->p", p, q)
        high, lean = dot(at[a] - at[b], Z[b]), np.sqrt(np.maximum(1.0 - dot(Z[a], Z[b]) ** 2, 0.0)) * self.reach[a] + self.thick[a]
        go = (high - lean < 0.0) & (high + lean > -self.thick[b])              # the rest pass clear above or below
        a, b = a[go], b[go]
        n = o.count[a]
        row = np.repeat(np.arange(len(a)), n)                                  # every vertex of a, for every pair
        slot = np.arange(len(row)) - np.repeat(np.cumsum(n) - n, n)
        vert = o.start[a][row] + slot
        nxt = o.next[vert] - o.start[a][row] - slot + np.arange(len(row))
        A, B, thick, box, found = a[row], b[row], self.thick[b][row], self.box[b][row], {}
        for low in (False, True):
            q = (self.under if low else o.xy)[vert] - o.mid[A]
            p = at[A] + q[:, :1] * X[A] + q[:, 1:] * Y[A] - (self.thick[A][:, None] * Z[A] if low else 0.0) - at[B]
            x, y, z = dot(p, X[B]), dot(p, Y[B]), dot(p, Z[B])
            hits = []
            for t in (0.0, 0.25, 0.5, 0.75):                                   # points closer together than anything is thick
                u, v, w = (c + t * (c[nxt] - c) for c in (x, y, z))
                m = np.flatnonzero((w < 0.0) & (w > -thick) & (u > box[:, 0]) & (v > box[:, 1]) & (u < box[:, 2]) & (v < box[:, 3]))
                hits.append((row[m], u[m], v[m], np.minimum(-w[m], w[m] + thick[m])))
            k, u, v, updown = (np.concatenate([h[j] for h in hits]) for j in range(4))
            q = self.loc[b[k]]
            e, r = np.roll(q, -1, 1) - q, np.stack([u, v], 1)[:, None] - q
            over = (r[..., 1] < 0.0) != (r[..., 1] < e[..., 1])
            left = r[..., 0] < r[..., 1] * e[..., 0] / np.where(e[..., 1] == 0.0, 1e-12, e[..., 1])
            inside = (over & left).sum(1) % 2 == 1
            t = np.clip((r * e).sum(2) / np.maximum((e * e).sum(2), 1e-12), 0.0, 1.0)
            depth = np.minimum(np.sqrt(((r - t[..., None] * e) ** 2).sum(2).min(1)), updown)
            for j in np.flatnonzero(inside & (depth > least)):
                pair = (int(min(a[k[j]], b[k[j]])), int(max(a[k[j]], b[k[j]])))
                found[pair] = max(found.get(pair, 0.0), float(depth[j]))
        return sorted(((i, j, v) for (i, j), v in found.items()), key=lambda t: -t[2])

    def pace(self, first: int, last: int):
        """(speed, jolt) of frames first .. last: what the quickest twentieth of the plates in the picture move in a frame, and
        how much that changes from one frame to the next, px."""
        s = self.places(range(max(first - 1, 0), min(last + 2, self.f.n)))[:, ~self.sliver, :3]
        s = s[..., :2] / np.maximum(1.0 - s[..., 2:] / EYE, 0.15) * PX
        v = np.diff(s, axis=0)
        speed, jolt = np.hypot(*np.moveaxis(v[1:], 2, 0)), np.hypot(*np.moveaxis(np.diff(v, axis=0), 2, 0))
        here = (np.abs(s[1:-1, :, 0]) < 1280) & (np.abs(s[1:-1, :, 1]) < 720)
        top = lambda q: np.array([np.percentile(r[m], 95) if m.any() else 0.0 for r, m in zip(q, here)])
        return top(speed), top(jolt)


def flights(f) -> list[dict]:
    return K.flights([(a, b + (b >= f.n), m) for a, b, m in events_of(f)], np.arange(f.n) / f.fps)


def adrift(f, fly) -> np.ndarray:
    """The frames on which pieces are in the air, but for the blows themselves (and the breath before a second one)."""
    t = np.arange(f.n) / f.fps
    on = np.zeros(f.n, bool)
    for x in fly:
        on |= (t > x["a"]) & (t <= x["last"])
    for x in fly:
        for k, e in enumerate(x["drops"]):
            on &= ~((t > e[0] / f.fps - (1.05 if k else 0.02)) & (t < e[0] / f.fps + 0.5))
    return on


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("song")
    p.add_argument("--seed", type=float, default=0.37)
    p.add_argument("--from", dest="first", type=float, default=0.0)
    p.add_argument("--to", dest="last", type=float, default=1e9)
    p.add_argument("--sheets", type=int, default=0, help="this many seeds, at twelve moments of the first drop and its end")
    a = p.parse_args()
    from stviz import preview
    f = preview.load_song(a.song, 60).f
    s, t0, fly = Sheet(f, a.seed), time.time(), flights(f)
    say = lambda c: (f"{c[2] * PX:.1f} px deep, {s.from_badge[c[0]]:.2f} and {s.from_badge[c[1]]:.2f} from the badge"
                     + (", a sliver" if s.sliver[c[0]] or s.sliver[c[1]] else ""))
    try:
        if a.sheets:
            x = fly[0]
            end = x["go"] if np.isfinite(x["go"]) else x["b"] - 1.0
            when = [x["a"] - 0.5, x["a"] + 0.6, *np.linspace(x["a"] + 3.0, end, 4)]
            if np.isfinite(x["last"]):
                when += list(np.linspace(end + 0.8, x["last"], 6))
            total = 0
            for k in range(a.sheets):
                s.cut((k * 0.6180339887) % 1.0)
                for t, place in zip(when, s.places([round(t * f.fps) for t in when])):
                    c = s.touching(place)
                    total += len(c)
                    if c:
                        print(f"seed {s.seed:.4f} at {t:.2f} s: {len(c)} pairs, {say(c[0])}")
            print(f"{a.sheets} sheets, {len(when)} moments each: {total} pairs of pieces through each other ({time.time() - t0:.0f} s)")
            return
        i0, i1 = int(a.first * f.fps), min(int(a.last * f.fps), f.n - 1)
        air = adrift(f, fly)
        speed, jolt = np.zeros(f.n), np.zeros(f.n)
        for i in range(i0, i1 + 1, 1200):
            j = min(i + 1199, i1)
            u, v = s.pace(i, j)
            at = max(i, 1)
            speed[at:at + len(u)], jolt[at:at + len(v)] = u, v
        apart = speed * 0.5 / (4 * np.maximum(s.state[:, K.MORE[0], K.MORE[1]], 1))      # half a frame's time, four sub-samples (High)
        frames = np.arange(i0, i1 + 1, max(1, f.fps // 4))
        with ThreadPoolExecutor(4) as ex:
            cuts = [c for part in np.array_split(frames, max(1, len(frames) // 200)) for c in ex.map(s.touching, s.places(part))]
        for name, on in (("in the air", air), ("in the sheet", ~air)):
            c = [(k, i) for k, i in zip(cuts, frames) if on[i]]
            worst = max(c, key=lambda t: t[0][0][2] if t[0] else 0.0, default=([], 0))
            print(f"{name}: {sum(len(k) for k, _ in c)} pairs through each other in {len(c)} moments"
                  + (f"; the worst at {worst[1] / f.fps:.2f} s, {say(worst[0][0])}" if worst[0] else ""))
        j = np.where(air, jolt, 0.0)
        print(f"adrift: at most {np.where(air, speed, 0).max():.1f} px a frame; the pace changes by {j.max():.1f} px a frame at most (at {j.argmax() / f.fps:.2f} s)")
        print(f"copies of a moving edge at High: {apart.max():.2f} px apart at most (at {apart.argmax() / f.fps:.2f} s)   [{time.time() - t0:.0f} s]")
    finally:
        s.close()


if __name__ == "__main__":
    main()
