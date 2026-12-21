"""Kintsugi's sheet of lacquer (shaders/scenes/kintsugi.glsl): how it is broken, and what the music does to it.

Two things a shader cannot work out for itself:

geometry(seed)   the fracture, once a render: every shard of the sheet as a solid, cut the way struck ceramic breaks.
                 Cracks run out from the badge; younger ones start on older ones and meet them square on. Pieces are
                 about as big as they are far from the badge. The long cracks part the sheet into plates; each plate is
                 cut again into shards that only a drop sets free. Round the badge stands a ring of slivers, one a note.
timeline(f, w)   the sheet's life, once a song: how far the cracks have run, how wide the plates stand open, the burst
                 of a drop and how it mends, where the gold is still hot, the last kicks. A shader sees one frame and
                 remembers nothing. Worked out on the analysis' own ticks, so every frame rate shows the same.
"""
from __future__ import annotations

import numpy as np

from .analyze import RATE, Features, _drop_scalars, events_of, frames_at

REST = 0.30                       # the badge's resting radius, p units
INNER, COLLAR = 0.262, 0.362      # the slivers' inner and outer end
HALF = (2.42, 1.50)               # the sheet's half size (the frame's is 16/9 x 1)
SLIVERS = 96                      # round the badge, the same bands left and right
PLATE, SHARD = 0.41, 0.150        # how big a plate and a shard are, as a share of their distance from the badge
FLOATS = 20                       # a vertex: five vec4s (_solid)
FAR = 0.05                        # a crack further off than this from a point of the glaze does not matter to it


# --------------------------------------------------------------------------------------------- polygons
# The sheet is cut up in the plane of (log distance, angle): there a piece twice as far out and twice as big looks the
# same, a straight cut is a gentle curve on the sheet, and one size of piece makes small ones by the badge, big ones far off.

def _area(p):
    x, y = p[:, 0], p[:, 1]
    return 0.5 * float(np.dot(x, np.roll(y, -1)) - np.dot(np.roll(x, -1), y))


def _centroid(p):
    x, y = p[:, 0], p[:, 1]
    c = x * np.roll(y, -1) - np.roll(x, -1) * y
    a = c.sum()
    return np.array([((x + np.roll(x, -1)) * c).sum(), ((y + np.roll(y, -1)) * c).sum()]) / (3.0 * a)


def _cut(p, tag, at, d, level):
    """The convex polygon p cut by the line through `at` along d: two polygons, each with its edges' tags (an edge runs
    from its vertex to the next; the new one gets `level`)."""
    n = np.array([-d[1], d[0]])
    s = (p - at) @ n
    halves = []
    for sign in (1.0, -1.0):
        pts, tags = [], []
        for i in range(len(p)):
            j = (i + 1) % len(p)
            a, b = s[i] * sign, s[j] * sign
            if a >= 0:
                pts.append(p[i])
                tags.append(tag[i])
            if (a >= 0) != (b >= 0):
                pts.append(p[i] + (p[j] - p[i]) * (a / (a - b)))
                tags.append(level if a >= 0 else tag[i])
        halves.append((np.array(pts), tags))
    return halves


def _sound(halves, least):
    """Both halves of a cut are pieces worth having."""
    return all(len(h) > 2 and abs(_area(h)) > least for h, _ in halves)


def _shatter(p, tag, size, level, rng, spread):
    """p broken until its pieces are about `size` across: always across its longest way, near the middle, never quite
    square. Some stop early and some late, as in anything that really breaks."""
    out, todo = [], [(p, tag)]
    while todo:
        q, t = todo.pop()
        a = abs(_area(q))
        if a < (size * rng.uniform(*spread)) ** 2 or len(q) < 3:
            out.append((q, t))
            continue
        c = _centroid(q)
        w, v = np.linalg.eigh(np.cov((q - c).T) + 1e-9 * np.eye(2))
        long_, long_len = v[:, 1], np.ptp((q - c) @ v[:, 1])
        turn = rng.normal(0.0, 0.30)
        d = np.array([-long_[1], long_[0]])
        d = np.array([d[0] * np.cos(turn) - d[1] * np.sin(turn), d[0] * np.sin(turn) + d[1] * np.cos(turn)])
        halves = _cut(q, t, c + long_ * long_len * rng.normal(0.0, 0.11), d, level)
        if not _sound(halves, 0.12 * a):
            halves = _cut(q, t, c, np.array([-long_[1], long_[0]]), level)
            if not _sound(halves, 0.05 * a):
                out.append((q, t))
                continue
        todo += halves
    return out


class _Bend:
    """A smooth random field over the (log distance, angle) plane, whole round the circle: it bends every cut the same on
    both its sides, so the pieces still fit to the last grain."""

    def __init__(self, rng):
        k = []
        for amp, freq, n in ((0.030, 2.2, 7), (0.0135, 6.0, 9), (0.0050, 17.0, 12), (0.0021, 45.0, 14)):
            for _ in range(n):
                a = rng.uniform(0, 2 * np.pi)
                k.append((amp / np.sqrt(n / 2), freq * np.cos(a), np.rint(freq * np.sin(a)), *rng.uniform(0, 2 * np.pi, 2)))
        self.k = np.array(k)

    def __call__(self, q):
        amp, fu, fv, a, b = self.k.T
        w = q[:, :1] * fu + q[:, 1:] * fv
        d = np.stack([(np.sin(w + a) * amp).sum(1), (np.sin(w + b) * amp).sum(1)], 1)
        hold = np.clip((q[:, :1] - np.log(COLLAR / REST)) / 0.25, 0.10, 1.0)          # the collar stays round
        return q + d * hold


def _sheet_xy(q):
    r = REST * np.exp(q[:, 0])
    return np.stack([r * np.sin(q[:, 1]), r * np.cos(q[:, 1])], 1)                    # angle 0 is up, clockwise


def fracture(seed: float):
    """[(outline in the plane, its edges' tags, plate number, kind)]: every piece. Tags: 0 the sheet's far edge,
    1 a crack between plates, 2 one inside a plate, 3 a sliver's own sides. kind 0 a shard, 1 a sliver."""
    rng = np.random.default_rng(int(round(seed * 9973)) + 11)
    lo, collar, hi = np.log(INNER / REST), np.log(COLLAR / REST), np.log(np.hypot(*HALF) * 1.02 / REST)
    pieces = []
    for j in range(SLIVERS):
        a, b = (j - 0.5) * 2 * np.pi / SLIVERS, (j + 0.5) * 2 * np.pi / SLIVERS
        pieces.append((np.array([[lo, a], [collar, a], [collar, b], [lo, b]]), [3, 1, 3, 3], -1 - j, 1))
    n = int(rng.integers(11, 15))                                                     # the first cracks
    v = (np.arange(n) + rng.uniform(-0.26, 0.26, n)) * 2 * np.pi / n + rng.uniform(0, 2 * np.pi)
    lean = rng.normal(0.0, 0.16, n)
    plates = []
    for i in range(n):
        a, b = v[i], v[(i + 1) % n] + (2 * np.pi if i == n - 1 else 0)
        sector = np.array([[collar, a], [hi, a + lean[i]], [hi, b + lean[(i + 1) % n]], [collar, b]])
        plates += _shatter(sector, [1, 0, 1, 1], PLATE, 1, rng, (0.72, 1.55))
    number = 0
    for p, t in plates:
        xy = _sheet_xy(p)
        if np.abs(xy[:, 0]).min() > HALF[0] or np.abs(xy[:, 1]).min() > HALF[1]:
            continue
        for q, tq in _shatter(p, t, SHARD, 2, rng, (0.55, 1.75)):
            pieces.append((q, tq, number, 0))
        number += 1
    return pieces, rng


# ---------------------------------------------------------------------------------------------- solids

def _dense(p, tag, step):
    """The outline with a vertex at least every `step`; each vertex's edge's tag; which vertices are the outline's own corners."""
    pts, tags, own = [], [], []
    for i in range(len(p)):
        a, b = p[i], p[(i + 1) % len(p)]
        m = max(1, int(np.ceil(np.hypot(*(b - a)) / step)))
        pts.append(a + (b - a) * (np.arange(m) / m)[:, None])
        tags += [tag[i]] * m
        own += [True] + [False] * (m - 1)
    return np.concatenate(pts), np.array(tags), np.array(own)


class _Outlines:
    """Every piece's outline in one array, piece after piece, counter-clockwise: what follows is worked out for all at once."""

    def __init__(self, pieces, bend):
        parts = [_dense(q, t, 0.030 if kind == 0 else 0.055) for q, t, _plate, kind in pieces]
        self.count = np.array([len(x[0]) for x in parts])
        self.start = np.concatenate([[0], np.cumsum(self.count)[:-1]])
        self.piece = np.repeat(np.arange(len(parts)), self.count)
        xy = _sheet_xy(bend(np.concatenate([x[0] for x in parts])))
        tags, own = np.concatenate([x[1] for x in parts]), np.concatenate([x[2] for x in parts])
        i = np.arange(len(xy))
        self.next = np.where(i + 1 < self.start[self.piece] + self.count[self.piece], i + 1, self.start[self.piece])
        cross = lambda: xy[:, 0] * xy[self.next, 1] - xy[self.next, 0] * xy[:, 1]
        turned = (self.sum(cross()) < 0)[self.piece]                       # those that run clockwise are turned round
        back = 2 * self.start[self.piece] + self.count[self.piece] - 1 - i
        before = np.where(back > self.start[self.piece], back - 1, self.start[self.piece] + self.count[self.piece] - 1)
        xy, tags, own = np.where(turned[:, None], xy[back], xy), np.where(turned, tags[before], tags), np.where(turned, own[back], own)
        self.prev = np.empty_like(self.next)
        self.prev[self.next] = i
        self.xy, self.tags = xy, tags
        c = cross()
        self.area = 0.5 * self.sum(c)
        self.mid = np.stack([self.sum((xy[:, k] + xy[self.next, k]) * c) for k in (0, 1)], 1) / (6.0 * self.area)[:, None]
        # how far along the outline each vertex is from the nearest of its piece's corners
        seg = np.hypot(*(xy[self.next] - xy).T)
        run = np.cumsum(seg) - seg
        run -= run[self.start][self.piece]
        ring = self.sum(seg)[self.piece]
        grid = lambda x, fill: self.padded(x, fill)
        gap = np.abs(grid(run, 0.0)[:, :, None] - np.where(grid(own, False), grid(run, 0.0), np.inf)[:, None, :])
        self.gap = np.minimum(gap, np.abs(grid(ring, 1.0)[:, :1, None] - gap)).min(2)[self.piece, i - self.start[self.piece]]

    def sum(self, x):
        return np.add.reduceat(x, self.start)

    def padded(self, x, fill):
        """One row a piece, as long as the longest outline."""
        out = np.full((len(self.start), self.count.max(), *x.shape[1:]), fill, x.dtype)
        out[self.piece, np.arange(len(x)) - self.start[self.piece]] = x
        return out


def _from(o, p, which):
    """How far each point of p ([pieces, points, 2]) is from the nearest stretch of its own piece's outline that `which`
    ([outline] bool) marks: FAR when there is none near."""
    a, d = o.padded(o.xy, 0.0)[:, None], o.padded(o.xy[o.next] - o.xy, 0.0)[:, None]
    on = o.padded(which, False)[:, None]
    ap = p[:, :, None] - a
    t = np.clip((ap * d).sum(3) / np.maximum((d * d).sum(3), 1e-12), 0.0, 1.0)
    far = ((ap - t[..., None] * d) ** 2).sum(3)
    return np.minimum(np.sqrt(np.where(on, far, np.inf).min(2)), FAR)


def _solids(o, plate, rnd, kind, size, thick) -> np.ndarray:
    """All pieces' triangles, FLOATS a vertex:
      0  place on the sheet x, y; height z (0 the glaze, down to -thick); how far from the nearest long crack
      1  normal x, y, z; which face: 0 glaze, 1 broken side, 2 back (for those two the distance above is the depth)
      2  the piece's middle x, y; its plate's middle x, y
      3  a random number of the piece, one of its plate, the piece's size, the middle's distance from its nearest edge
      4  how far from the nearest short crack; the tag of the edge the triangle stands on; how near a corner; kind"""
    xy, nx, pc = o.xy, o.next, o.piece
    n = len(xy)
    e = xy[nx] - xy
    e /= np.maximum(np.hypot(e[:, 0], e[:, 1])[:, None], 1e-9)
    nrm = np.stack([e[:, 1], -e[:, 0]], 1)                                 # outward
    both = nrm + nrm[o.prev]
    mit = both / (np.maximum((both * both).sum(1, keepdims=True), 0.35) * 0.5)   # so that every edge moves in by the same
    vn = both / np.maximum(np.hypot(both[:, 0], both[:, 1])[:, None], 1e-9)
    inr = np.minimum.reduceat(np.abs(((xy - o.mid[pc]) * nrm).sum(1)), o.start)
    rim = np.minimum(0.0145, 0.42 * inr)
    b, thin, r = rim[pc][:, None], thick[pc][:, None], inr[pc][:, None]
    corner = np.exp(-(o.gap / (0.010 + 0.05 * size[pc])) ** 2)
    head = np.concatenate([o.mid, plate, rnd, size[:, None], inr[:, None]], 1)
    long_, short = o.tags == 1, o.tags >= 2
    slot = np.arange(n) - o.start[pc]
    out = []

    def fill(m, p, z, d1, d2, normal, face, who, tag, near):
        v = np.empty((m, FLOATS), np.float32)
        v[:, 0:2], v[:, 2], v[:, 3] = p, z, d1
        v[:, 4:7], v[:, 7] = normal, face
        v[:, 8:16] = head[who]
        v[:, 16], v[:, 17], v[:, 18], v[:, 19] = d2, tag, near, kind[who]
        return v

    def row(p, z, tilt, face, nz=None):
        """The two ends of every edge along one row of the outlines. An edge's tag holds for its whole quad."""
        if face == 0.0:
            d1, d2 = (_from(o, o.padded(p, 0.0), w)[pc, slot] for w in (long_, short))
        else:
            d1, d2 = -z, np.zeros(n)
        normal = np.concatenate([vn * tilt, np.full((n, 1), np.sqrt(1.0 - tilt * tilt) if nz is None else nz)], 1)
        first = fill(n, p, z, d1, d2, normal, face, pc, o.tags, corner)
        last = first[nx]
        last[:, 17] = o.tags
        return first, last

    def strip(a, c):                                                       # quads between two rows
        out.append(np.stack([a[0], a[1], c[1], a[0], c[1], c[0]], 1).reshape(-1, FLOATS))

    def fan(e0, e1, z, d1, d2, nz, face):
        hub = fill(n, o.mid[pc], z, d1, d2, np.array([0.0, 0.0, nz]), face, pc, o.tags, 0.0)
        out.append(np.stack([e0, e1, hub], 1).reshape(-1, FLOATS))

    lip = -0.30 * b[:, 0]
    top = [row(xy, lip, 0.80, 0.0), row(xy - mit * b * 0.42, -0.05 * b[:, 0], 0.32, 0.0), row(xy - mit * b, np.zeros(n), 0.0, 0.0)]
    strip(top[0], top[1])
    strip(top[1], top[2])
    fan(*top[2], 0.0, *(_from(o, o.mid[:, None], w)[pc, 0] for w in (long_, short)), 1.0, 0.0)
    # the broken side: in two rows, the lower one drawn in a little, as a break runs
    under = xy - mit * np.minimum(0.22 * thin, 0.30 * r)
    side = [row(p, z, 1.0, 1.0, nz=-0.12) for p, z in ((xy, lip), (xy - mit * np.minimum(0.05 * thin, 0.10 * r), -0.52 * thin[:, 0]), (under, -thin[:, 0]))]
    strip(side[1], side[0])
    strip(side[2], side[1])
    low = row(under, -thin[:, 0], 0.0, 2.0, nz=-1.0)
    fan(low[1], low[0], -thin[:, 0], thin[:, 0], 0.0, -1.0, 2.0)
    return np.concatenate(out)


def geometry(seed: float) -> tuple[np.ndarray, np.ndarray]:
    """(vertices [n, FLOATS], table [m, 5, 4]) float32. The table, a row a stretch of crack, is what the threads of gold
    are strung on: the place, how long the stretch is, its tag; then for the piece on either side its middle, its random
    number and size; their plates' random numbers; their plates' middles."""
    pieces, rng = fracture(seed)
    o = _Outlines(pieces, _Bend(rng))
    kind = np.array([x[3] for x in pieces])
    _, plate = np.unique([x[2] for x in pieces], return_inverse=True)
    weight = np.bincount(plate, o.area)
    middle = np.stack([np.bincount(plate, o.area * o.mid[:, k]) / weight for k in (0, 1)], 1)
    rnd = np.stack([rng.random(len(pieces)), rng.random(len(weight))[plate]], 1)
    size = np.sqrt(np.abs(o.area))
    thick = np.where(kind == 0, 0.026 + 0.125 * np.minimum(size, 0.34), 0.030)
    v = _solids(o, middle[plate], rnd, kind, size, thick)
    return np.ascontiguousarray(v, np.float32), _threads(o, middle[plate], rnd, kind, size, rng)


def _threads(o, middle, rnd, kind, size, rng) -> np.ndarray:
    """Where two pieces share a stretch of crack: found by the middle of each of their edges, which both have (a cut
    bends the same on both sides). A sliver's and a sheet edge's have no partner here."""
    far = o.xy[o.next]
    keep = (kind[o.piece] == 0) & (o.tags >= 1) & (o.tags <= 2)
    mid, ln, who, tag = (0.5 * (o.xy + far))[keep], np.hypot(*(far - o.xy).T)[keep], o.piece[keep], o.tags[keep]
    order = np.argsort(mid[:, 0], kind="stable")
    mid, ln, who, tag = mid[order], ln[order], who[order], tag[order]
    n = len(mid)
    reach = 0.012 + 0.012 * np.hypot(*mid.T)
    best, to = reach.copy(), np.full(n, -1)
    for k in range(1, n):                                                  # each edge against the ones after it, as far as any may reach
        dx = mid[k:, 0] - mid[:-k, 0]
        near = dx < reach[:-k]
        if not near.any():
            break
        d = np.where(near & (who[k:] != who[:-k]), np.hypot(dx, mid[k:, 1] - mid[:-k, 1]), np.inf)
        i = np.flatnonzero(d < best[:-k])
        best[i], to[i] = d[i], i + k
    i = np.flatnonzero(to >= 0)
    j = to[i]
    a, b = who[i], who[j]
    t = np.zeros((len(i), 5, 4), np.float32)
    t[:, 0, :2], t[:, 0, 2], t[:, 0, 3] = 0.5 * (mid[i] + mid[j]), ln[i], tag[i]
    for k, x in ((1, a), (2, b)):
        t[:, k, :2], t[:, k, 2], t[:, k, 3] = o.mid[x], rnd[x, 0], size[x]
    t[:, 3, 0], t[:, 3, 1] = rnd[a, 1], rnd[b, 1]
    t[:, 4, :2], t[:, 4, 2:] = middle[a], middle[b]
    return np.ascontiguousarray(t[rng.permutation(len(t))])


# --------------------------------------------------------------------------------------------- the song

KICKS = 8                         # the last kicks: each runs out through the sheet as a wave
ROWS = 4 + KICKS // 2
AGES = np.zeros((ROWS, 4), bool)  # which of a frame's numbers count seconds (gl.Solid): they run on inside the frame
AGES[1, 0] = True
AGES[4:, 0::2] = True
MORE = (3, 3)                     # where a frame says how many times the usual sub-samples it takes
CLOSE = 2.3                       # seconds a burst sheet takes to come together again


def _ramp(x, lo, hi):
    t = np.clip((x - lo) / (hi - lo), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def _follow(x, up, down):
    """x followed by something with weight: a critically damped spring, stiffer on the way up. Seconds to get there."""
    y, v, out = float(x[0]), 0.0, np.empty(len(x), np.float32)
    dt = 1.0 / RATE
    for i, to in enumerate(np.asarray(x, np.float64)):
        w = 4.7 / (up if to > y else down)
        a = w * w * (to - y) - 2.0 * w * v
        v += a * dt
        y += v * dt
        out[i] = y
    return out


def timeline(f: Features, weights: np.ndarray) -> np.ndarray:
    """[frames, ROWS, 4] float32: u_state for every frame. weights: the kick on each frame, 0..1 (badge.motion).

    0   how far the long cracks have run, how far the short ones, how wide the plates stand open, the burst
    1   seconds since the sheet last closed, how much gold it has, the pressure behind it, how far the burst has turned
    2   how lit the heart is, the slow swell of the music, how far the burst's plates have come apart into shards, how many
        of them the drop's kicks have broken up so far
    3   the camera: yaw, pitch, nearness; how many times the usual sub-samples the frame takes
    4.. the last kicks, two a row: seconds ago, weight"""
    frames = frames_at(np.arange(f.n), f.fps, RATE)                        # each video frame's own tick
    n = int(frames[-1]) + 1
    heard = getattr(f, "_heard", None)
    at = np.arange(n) / RATE

    def curve(k):
        x = heard.s[k] if heard is not None and k in heard.s else np.interp(np.arange(n), frames, f.s[k])
        return np.asarray(x, np.float32)[np.minimum(np.arange(n), len(x) - 1)]

    events = [(int(frames[min(a, f.n - 1)]), int(frames[min(b, f.n - 1)]) + (b >= f.n), main) for a, b, main in events_of(f)]
    energy, level, loud = curve("energy"), curve("level"), curve("loud")
    build = _drop_scalars(events, RATE, n)["build"]
    kicks = np.zeros(n, np.float32)
    np.maximum.at(kicks, frames[:len(weights)], np.clip(np.asarray(weights, np.float32), 0.0, 1.0))
    struck = np.flatnonzero(kicks > 0.04)

    # The burst. It is thrown open in one blow, comes to rest a little nearer, hangs there, and closes by itself.
    burst, shards, turn, big, since, crumbs = np.zeros(n), np.zeros(n), np.zeros(n), np.zeros(n), np.full(n, 99.0), np.zeros(n)
    closed = []
    for k, (a, b, main) in enumerate(events):
        inside, t = at >= at[a], np.maximum(at - at[a], 0.0)               # (the blow is a tick old on the drop's own frame)
        size = 1.0 if main else 0.62
        still = a > 0 and burst[a - 1] > 0.004                             # the last one's pieces are still in the air
        u = t + 1.0 / RATE
        out = size * (0.84 * (1.0 - np.exp(-u / 0.20)) + 0.34 * (1.0 - np.exp(-u / 0.16)) * np.exp(-u / 0.95))
        x = np.clip((at - at[min(b, n - 1)]) / CLOSE, 0.0, 1.0)
        shut = np.where(x < 1.0, 1.0 - x ** 2.1 * (1.7 - 0.7 * x), 0.0)    # drawn in: slow to leave, quick to arrive
        life = np.where(inside, out * shut, 0.0)
        burst = np.maximum(burst, life)
        apart = np.where(inside, size * (1.0 - np.exp(-t / 0.55)) * np.clip(shut * 1.25 - 0.1, 0.0, 1.0), 0.0)
        shards = np.maximum(shards, apart)
        spin = np.cumsum(np.where(inside & (at <= at[min(b, n - 1)] + CLOSE), 0.055 + 0.16 * level, 0.0)) / RATE
        turn = np.where(inside, spin * (1.0 if k % 2 == 0 else -1.0) + (turn[a - 1] if still else 0.0), turn)
        big, since = np.where(inside, size, big), np.where(inside, t, since)
        blows = np.zeros(n)                                                # every kick of the drop breaks a few more plates up
        mine = struck[(struck > a) & (struck < b)]
        np.add.at(blows, mine, kicks[mine])
        crumbs = np.where(inside, np.minimum(_follow(np.cumsum(blows) / 26.0, 0.10, 0.10) + (crumbs[a - 1] if still else 0.0), 1.0), crumbs)
        end = at[min(b, n - 1)] + CLOSE
        nxt = at[events[k + 1][0]] if k + 1 < len(events) else 1e9
        if end < min(nxt, at[-1]):
            closed.append(end)
    knock = kicks.copy()
    hits = getattr(f, "hits", None)
    if hits is not None and len(hits):
        i = frames[np.clip(hits[:, 0].astype(int), 0, f.n - 1)]
        np.maximum.at(knock, i, 0.55 * _ramp(hits[:, 1], 0.40, 1.10) * np.sqrt(build[i]))
    for c in closed:
        i = min(int(round(c * RATE)), n - 1)
        knock[i] = max(knock[i], 0.55)
    healed, gold = np.full(n, 99.0), np.full(n, 0.0)
    for c in closed:
        healed = np.where(at >= c, at - c, healed)
        gold = np.where(at >= c, gold + 1.0, gold)

    # The cracks run as the music pushes them, and have crossed the whole sheet when the first drop strikes.
    push = 0.35 * level * _ramp(loud, 0.05, 0.6) + 0.65 * energy
    np.add.at(push, struck, 9.0 * kicks[struck])
    first = events[0][0] if events else int(0.40 * n)
    total = np.cumsum(push)
    run = np.clip(total / max(float(total[max(first - 1, 1)]), 1e-6), 0.0, 1.0)
    long_ = _follow(0.13 + 0.92 * run ** 0.62, 0.12, 0.12)
    short = np.zeros(n)
    for k, c in enumerate(closed):
        short = np.maximum(short, min(1.0, 0.45 + 0.27 * k) * _ramp(at, c - 0.1, c + 2.4))
    if not events:
        short = 0.8 * _ramp(run, 0.9, 1.0) * _ramp(at, 0.4 * at[-1], 0.7 * at[-1])

    # The plates stand open as the music is big; before a drop they are pressed shut and the sheet bulges.
    press = _follow(build ** 1.3, 0.25, 0.10)
    for a, _b, _m in events:
        press[a:] = np.where(at[a:] - at[a] < 3.0, press[max(a - 1, 0)] * np.exp(-(at[a:] - at[a]) / 0.09), press[a:])   # let go into the blow
    gap = _follow(_ramp(energy, 0.28, 0.78) * (1.0 - 0.75 * build), 0.55, 0.9)
    for c in closed:                                                       # home before the sheet locks; then the gold holds a while
        gap *= 1.0 - _ramp(at, c - 1.6, c - 0.1) * (1.0 - _ramp(at, c + 1.2, c + 5.5))
    swell = _follow(np.clip(0.5 * level + 0.5 * np.minimum(loud, 1.4) / 1.4, 0.0, 1.0), 0.30, 0.6)
    heart = np.clip(0.16 + 0.44 * _follow(np.minimum(loud, 1.3), 0.10, 0.35) + 0.25 * gap + 0.35 * press, 0.0, 1.5)
    heart += 0.95 * big * np.exp(-since / 0.32)                            # a drop's blow

    # The camera is never still and never hurries: it goes with the music's own pace.
    way = np.cumsum(0.10 + 0.17 * energy) / RATE
    calm = 1.0 - 0.75 * press
    amp = (0.050 + 0.145 * _follow(burst, 1.6, 1.8)) * calm
    yaw = amp * (np.sin(1.31 * way) + 0.35 * np.sin(2.9 * way + 1.0))
    pitch = 0.72 * amp * (np.sin(1.03 * way + 1.9) + 0.35 * np.sin(2.3 * way + 0.4))
    near = 0.035 * np.sin(0.7 * way + 0.6) + 0.05 * press - 0.02 * _follow(burst, 0.5, 1.5)

    out = np.zeros((n, ROWS, 4), np.float32)
    out[:, 0] = np.stack([long_, short, gap, burst], 1)
    out[:, 1] = np.stack([healed, gold, press, turn], 1)
    out[:, 2] = np.stack([heart, swell, shards, crumbs], 1)
    out[:, 3, :3] = np.stack([yaw, pitch, near], 1)
    # How far the quickest pieces go in a frame, in copies' worth: a blow is drawn with up to six times the sub-samples.
    speed = np.abs(np.gradient(burst)) * 32.0
    for i in np.flatnonzero(knock > 0.04):
        speed[i:i + 7] = np.maximum(speed[i:i + 7], knock[i] * (0.25 + 0.75 * max(gap[i], min(burst[i], 1.0))) * np.array([2.6, 2.4, 1.9, 1.5, 1.2, 1.1, 1.0])[:n - i])
    out[:, 3, 3] = np.clip(np.ceil(speed + 0.4), 1, 6)
    rows = out[:, 4:].reshape(n, KICKS, 2)
    rows[:, :, 0] = 99.0
    struck = np.flatnonzero(knock > 0.04)
    for j in range(KICKS):                                                 # newest first
        k = np.searchsorted(struck, np.arange(n), side="right") - 1 - j
        ok = k >= 0
        rows[ok, j, 0] = (np.arange(n)[ok] - struck[k[ok]]) / RATE
        rows[ok, j, 1] = knock[struck[k[ok]]]
    return np.ascontiguousarray(out[frames])
