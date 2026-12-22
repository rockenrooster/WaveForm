//! Kintsugi's sheet of lacquer (shaders/scenes/kintsugi.glsl): how it is broken, and what the music does to it.
//!
//! Two things a shader cannot work out for itself:
//!
//! - geometry(seed): the fracture, once a render: every shard of the sheet as a solid, cut the way struck ceramic breaks. Cracks run
//!   out from the badge; younger ones start on older ones and meet them square on. Pieces are about as big as they are far from the
//!   badge. The long cracks part the sheet into plates; each plate is cut again into shards that only a drop sets free. Round the
//!   badge stands a ring of slivers, one a note.
//! - timeline(f, weights): the sheet's life, once a song: how far the cracks have run, how wide the plates stand open, the burst of a
//!   drop and how it mends, where the gold is still hot, the last kicks. A shader sees one frame and remembers nothing. Worked out on
//!   the analysis' own ticks, so every frame rate shows the same.

use std::f64::consts::TAU;

use rayon::prelude::*;

use crate::analysis::project::{Features, drop_scalars};
use crate::analysis::{RATE, frames_at};
use crate::np;
use crate::rng::Pcg64;
use crate::solid::{Geometry, ROWS, State, VERTEX};

/// The badge's resting radius, p units.
const REST: f64 = 0.30;
/// The slivers' inner and outer end.
const INNER: f64 = 0.262;
const COLLAR: f64 = 0.362;
/// The sheet's half size (the frame's is 16/9 x 1).
const HALF: [f64; 2] = [2.42, 1.50];
/// Round the badge, the same bands left and right.
const SLIVERS: usize = 96;
/// How big a plate and a shard are, as a share of their distance from the badge.
const PLATE: f64 = 0.41;
const SHARD: f64 = 0.150;
/// The numbers of a vertex.
const FLOATS: usize = 4 * VERTEX;
/// How far in a piece's underside is, as a share of its thickness: room to lean beside the next.
const TAPER: f64 = 0.30;
/// A crack further off than this from a point of the glaze does not matter to it.
const FAR: f64 = 0.05;

pub type V2 = [f64; 2];

fn add(a: V2, b: V2) -> V2 {
    [a[0] + b[0], a[1] + b[1]]
}

fn sub(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn scale(a: V2, k: f64) -> V2 {
    [a[0] * k, a[1] * k]
}

fn dot(a: V2, b: V2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn cross(a: V2, b: V2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn length(a: V2) -> f64 {
    a[0].hypot(a[1])
}

// --------------------------------------------------------------------------------------------- polygons
// The sheet is cut up in the plane of (log distance, angle): there a piece twice as far out and twice as big looks the same, a
// straight cut is a gentle curve on the sheet, and one size of piece makes small ones by the badge, big ones far off.

/// A polygon and its edges' tags (an edge runs from its vertex to the next): 0 the sheet's far edge, 1 a crack between plates, 2 one
/// inside a plate, 3 a sliver's own sides.
type Tagged = (Vec<V2>, Vec<u8>);

fn round(p: &[V2]) -> impl Iterator<Item = (V2, V2)> + '_ {
    p.iter().enumerate().map(|(i, a)| (*a, p[(i + 1) % p.len()]))
}

fn area(p: &[V2]) -> f64 {
    0.5 * (round(p).map(|(a, b)| a[0] * b[1]).sum::<f64>() - round(p).map(|(a, b)| b[0] * a[1]).sum::<f64>())
}

fn centroid(p: &[V2]) -> V2 {
    let whole: f64 = round(p).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum();
    let along = |k: usize| round(p).map(|(a, b)| (a[k] + b[k]) * (a[0] * b[1] - b[0] * a[1])).sum::<f64>();
    [along(0) / (3.0 * whole), along(1) / (3.0 * whole)]
}

/// The convex polygon p cut by the line through `at` along d: two polygons, each with its edges' tags (the new one gets `level`).
fn cut((p, tag): &Tagged, at: V2, d: V2, level: u8) -> [Tagged; 2] {
    let n = [-d[1], d[0]];
    let s: Vec<f64> = p.iter().map(|q| dot(sub(*q, at), n)).collect();
    [1.0, -1.0].map(|sign| {
        let (mut pts, mut tags) = (Vec::new(), Vec::new());
        for i in 0..p.len() {
            let j = (i + 1) % p.len();
            let (a, b) = (s[i] * sign, s[j] * sign);
            if a >= 0.0 {
                pts.push(p[i]);
                tags.push(tag[i]);
            }
            if (a >= 0.0) != (b >= 0.0) {
                pts.push(add(p[i], scale(sub(p[j], p[i]), a / (a - b))));
                tags.push(if a >= 0.0 { level } else { tag[i] });
            }
        }
        (pts, tags)
    })
}

/// Both halves of a cut are pieces worth having.
fn sound(halves: &[Tagged; 2], least: f64) -> bool {
    halves.iter().all(|(h, _)| h.len() > 2 && area(h).abs() > least)
}

/// The unit eigenvector of the larger eigenvalue of [[a, b], [b, c]], a positive one, with the sign LAPACK gives it (dlaev2, by way of
/// dsteqr): which way a piece's longest side points decides where it is cut.
fn longest_way(a: f64, b: f64, c: f64) -> V2 {
    let (sum, diff, twice) = (a + c, a - c, b + b);
    let (far, wide) = (diff.abs(), twice.abs());
    let rt = if far > wide {
        far * (1.0 + (wide / far).powi(2)).sqrt()
    } else if far < wide {
        wide * (1.0 + (far / wide).powi(2)).sqrt()
    } else {
        wide * std::f64::consts::SQRT_2
    };
    let first = if sum < 0.0 { -1 } else { 1 };
    let (cs, second) = if diff >= 0.0 { (diff + rt, 1) } else { (diff - rt, -1) };
    let (cs1, sn1) = if cs.abs() > wide {
        let ct = -twice / cs;
        let sn = 1.0 / (1.0 + ct * ct).sqrt();
        (ct * sn, sn)
    } else if wide == 0.0 {
        (1.0, 0.0)
    } else {
        let tn = -cs / twice;
        let cs = 1.0 / (1.0 + tn * tn).sqrt();
        (cs, tn * cs)
    };
    if first == second { [-sn1, cs1] } else { [cs1, sn1] }
}

/// p broken until its pieces are about `size` across: always across its longest way, near the middle, never quite square. Some stop
/// early and some late, as in anything that really breaks.
fn shatter(p: Tagged, size: f64, level: u8, rng: &mut Pcg64, spread: (f64, f64)) -> Vec<Tagged> {
    let (mut out, mut todo) = (Vec::new(), vec![p]);
    while let Some(q) = todo.pop() {
        let a = area(&q.0).abs();
        if a < (size * rng.uniform(spread.0, spread.1)).powi(2) || q.0.len() < 3 {
            out.push(q);
            continue;
        }
        let c = centroid(&q.0);
        let from: Vec<V2> = q.0.iter().map(|v| sub(*v, c)).collect();
        let n = from.len() as f64;
        let mean = scale(from.iter().fold([0.0; 2], |m, v| add(m, *v)), 1.0 / n);
        let about: Vec<V2> = from.iter().map(|v| sub(*v, mean)).collect();
        let cov = |i: usize, j: usize| about.iter().map(|v| v[i] * v[j]).sum::<f64>() * (1.0 / (n - 1.0));
        let long = longest_way(cov(0, 0) + 1e-9, cov(1, 0), cov(1, 1) + 1e-9);
        let reach = from.iter().map(|v| dot(*v, long));
        let span = reach.clone().fold(f64::NEG_INFINITY, f64::max) - reach.fold(f64::INFINITY, f64::min);
        let turn = rng.normal(0.0, 0.30);
        let d = [-long[1], long[0]];
        let turned = [d[0] * turn.cos() - d[1] * turn.sin(), d[0] * turn.sin() + d[1] * turn.cos()];
        let mut halves = cut(&q, add(c, scale(scale(long, span), rng.normal(0.0, 0.11))), turned, level);
        if !sound(&halves, 0.12 * a) {
            halves = cut(&q, c, d, level);
            if !sound(&halves, 0.05 * a) {
                out.push(q);
                continue;
            }
        }
        todo.extend(halves);
    }
    out
}

/// A smooth random field over the (log distance, angle) plane, whole round the circle: it bends every cut the same on both its sides,
/// so the pieces still fit to the last grain.
struct Bend(Vec<[f64; 5]>);

impl Bend {
    fn new(rng: &mut Pcg64) -> Bend {
        let mut k = Vec::new();
        for (amp, freq, n) in [(0.030, 2.2f64, 7), (0.0135, 6.0, 9), (0.0050, 17.0, 12), (0.0021, 45.0, 14)] {
            for _ in 0..n {
                let a = rng.uniform(0.0, TAU);
                let turns = (freq * a.sin()).round_ties_even();
                k.push([amp / (f64::from(n) / 2.0).sqrt(), freq * a.cos(), turns, rng.uniform(0.0, TAU), rng.uniform(0.0, TAU)]);
            }
        }
        Bend(k)
    }

    fn at(&self, q: V2) -> V2 {
        let moved = |phase: usize| np::sum(&self.0.iter().map(|k| (q[0] * k[1] + q[1] * k[2] + k[phase]).sin() * k[0]).collect::<Vec<f64>>());
        let hold = ((q[0] - (COLLAR / REST).ln()) / 0.25).clamp(0.10, 1.0); // the collar stays round
        [q[0] + moved(3) * hold, q[1] + moved(4) * hold]
    }
}

/// Angle 0 is up, clockwise.
fn on_the_sheet(q: V2) -> V2 {
    let r = REST * q[0].exp();
    [r * q[1].sin(), r * q[1].cos()]
}

/// A piece in the plane, its plate's number, and whether it is a sliver.
pub struct Piece {
    pub outline: Vec<V2>,
    pub tags: Vec<u8>,
    plate: i64,
    pub sliver: bool,
}

/// Every piece, and the generator where the cracks left it.
fn fracture(seed: f64) -> (Vec<Piece>, Pcg64) {
    let mut rng = Pcg64::new(((seed * 9973.0).round_ties_even() as i64 + 11) as u128);
    let (lo, collar, hi) = ((INNER / REST).ln(), (COLLAR / REST).ln(), (length(HALF) * 1.02 / REST).ln());
    let mut pieces = Vec::new();
    for j in 0..SLIVERS {
        let (a, b) = ((j as f64 - 0.5) * 2.0 * std::f64::consts::PI / SLIVERS as f64, (j as f64 + 0.5) * 2.0 * std::f64::consts::PI / SLIVERS as f64);
        pieces.push(Piece { outline: vec![[lo, a], [collar, a], [collar, b], [lo, b]], tags: vec![3, 1, 3, 3], plate: -1 - j as i64, sliver: true });
    }
    let n = rng.integers_i64(11, 15, 1)[0] as usize; // the first cracks
    let about: Vec<f64> = (0..n).map(|_| rng.uniform(-0.26, 0.26)).collect();
    let first = rng.uniform(0.0, TAU);
    let v: Vec<f64> = about.iter().enumerate().map(|(i, u)| (i as f64 + u) * 2.0 * std::f64::consts::PI / n as f64 + first).collect();
    let mut lean: Vec<f64> = (0..n).map(|_| rng.normal(0.0, 0.16)).collect();
    for _ in 0..200 {
        // no two of them may meet on the way out
        let far: Vec<f64> = v.iter().zip(&lean).map(|(a, b)| a + b).collect();
        let next = |i: usize| if i + 1 < n { far[i + 1] } else { far[0] + TAU };
        let tight: Vec<f64> = (0..n).map(|i| (0.4 * 2.0 * std::f64::consts::PI / n as f64 - (next(i) - far[i])).max(0.0) / 2.0).collect();
        if tight.iter().copied().fold(0.0, f64::max) < 1e-6 {
            break;
        }
        for i in 0..n {
            lean[i] += tight[(i + n - 1) % n] - tight[i];
        }
    }
    let mut plates = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        let (a, b) = (v[i], v[j] + if i == n - 1 { TAU } else { 0.0 });
        let sector = vec![[collar, a], [hi, a + lean[i]], [hi, b + lean[j]], [collar, b]];
        plates.extend(shatter((sector, vec![1, 0, 1, 1]), PLATE, 1, &mut rng, (0.72, 1.55)));
    }
    let mut number = 0;
    for p in plates {
        let nearest = |k: usize| p.0.iter().map(|q| on_the_sheet(*q)[k].abs()).fold(f64::INFINITY, f64::min);
        if nearest(0) > HALF[0] || nearest(1) > HALF[1] {
            continue;
        }
        for (outline, tags) in shatter(p, SHARD, 2, &mut rng, (0.55, 1.75)) {
            pieces.push(Piece { outline, tags, plate: number, sliver: false });
        }
        number += 1;
    }
    (pieces, rng)
}

// ---------------------------------------------------------------------------------------------- solids

/// One piece's outline on the sheet, counter-clockwise, with a vertex at least every so often.
struct Outline {
    xy: Vec<V2>,
    /// each vertex's edge's tag
    tags: Vec<u8>,
    /// how far along the outline each vertex is from the nearest of the piece's corners
    gap: Vec<f64>,
    area: f64,
    mid: V2,
}

/// A sum as numpy's add.reduceat takes it: the first value, then the pairwise sum of the rest.
fn total(x: impl Iterator<Item = f64>) -> f64 {
    let all: Vec<f64> = x.collect();
    if all.len() < 2 { all.first().copied().unwrap_or(0.0) } else { all[0] + np::pairwise_sum(&all[1..]) }
}

impl Outline {
    fn new(piece: &Piece, bend: &Bend) -> Outline {
        let step = if piece.sliver { 0.055 } else { 0.030 };
        let (mut xy, mut tags, mut own) = (Vec::new(), Vec::new(), Vec::new());
        for ((a, b), tag) in round(&piece.outline).zip(&piece.tags) {
            let m = ((length(sub(b, a)) / step).ceil() as usize).max(1);
            for k in 0..m {
                xy.push(on_the_sheet(bend.at(add(a, scale(sub(b, a), k as f64 / m as f64)))));
                tags.push(*tag);
                own.push(k == 0);
            }
        }
        let n = xy.len();
        if total(round(&xy).map(|(a, b)| cross(a, b))) < 0.0 {
            // one that runs clockwise is turned round: an edge's tag then stands at its other end
            xy.reverse();
            own.reverse();
            tags = (0..n).map(|i| tags[(2 * n - 2 - i) % n]).collect();
        }
        let whole = total(round(&xy).map(|(a, b)| cross(a, b)));
        let area = 0.5 * whole;
        let mid = [0, 1].map(|k| total(round(&xy).map(|(a, b)| (a[k] + b[k]) * cross(a, b))) / (6.0 * area));
        let seg: Vec<f64> = round(&xy).map(|(a, b)| length(sub(b, a))).collect();
        let ring = total(seg.iter().copied());
        let mut at = 0.0;
        let run: Vec<f64> = seg
            .iter()
            .map(|s| {
                let here = at;
                at += s;
                here
            })
            .collect();
        let corners: Vec<f64> = (0..n).filter(|i| own[*i]).map(|i| run[i]).collect();
        let near = |x: f64| {
            corners.iter().fold(f64::INFINITY, |least, c| {
                let gap = (x - c).abs();
                least.min(gap).min((ring - gap).abs())
            })
        };
        Outline { gap: run.iter().map(|x| near(*x)).collect(), xy, tags, area, mid }
    }

    fn len(&self) -> usize {
        self.xy.len()
    }

    fn next(&self, i: usize) -> usize {
        (i + 1) % self.len()
    }

    fn prev(&self, i: usize) -> usize {
        (i + self.len() - 1) % self.len()
    }

    /// Each edge's direction, one long.
    fn along(&self, p: &[V2]) -> Vec<V2> {
        round(p).map(|(a, b)| scale(sub(b, a), 1.0 / length(sub(b, a)).max(1e-9))).collect()
    }

    /// How far p is from the nearest stretch of the outline that `which` marks: FAR when there is none near.
    fn from(&self, p: V2, which: impl Fn(u8) -> bool) -> f64 {
        let mut least = f64::INFINITY;
        for ((a, b), tag) in round(&self.xy).zip(&self.tags) {
            if which(*tag) {
                let (d, ap) = (sub(b, a), sub(p, a));
                let t = (dot(ap, d) / dot(d, d).max(1e-12)).clamp(0.0, 1.0);
                let off = sub(ap, scale(d, t));
                least = least.min(dot(off, off));
            }
        }
        least.sqrt().min(FAR)
    }

    /// The outline drawn in by `by`: every edge by the same, less only where a sharp tip has not the room, so that no edge crosses the
    /// one over against it or turns round.
    fn inset(&self, by: f64) -> Vec<V2> {
        let (n, e) = (self.len(), self.along(&self.xy));
        let out: Vec<V2> = e.iter().map(|e| [e[1], -e[0]]).collect();
        let mit: Vec<V2> = (0..n)
            .map(|i| {
                let both = add(out[i], out[self.prev(i)]);
                scale(both, 1.0 / (dot(both, both).max(0.35) * 0.5)) // so that every edge moves in by the same
            })
            .collect();
        // from each vertex straight in: how far to the outline's other side
        let mut way: Vec<f64> = (0..n)
            .map(|i| {
                let long = length(mit[i]).max(1e-9);
                let (p, d) = (self.xy[i], scale(mit[i], -1.0 / long));
                let mut least = f64::INFINITY;
                for (k, (a, b)) in round(&self.xy).enumerate() {
                    let seg = sub(b, a);
                    let det = cross(d, seg);
                    if det.abs() < 1e-12 || k == i || k == self.prev(i) {
                        continue; // (not the two edges it stands on itself)
                    }
                    let (t, u) = (cross(sub(a, p), seg) / det, cross(sub(a, p), d) / det);
                    if (0.0..=1.0).contains(&u) && t > 1e-7 {
                        least = least.min(t);
                    }
                }
                by.min(0.42 * least / long)
            })
            .collect();
        let drawn = |way: &[f64]| -> Vec<V2> { (0..n).map(|i| sub(self.xy[i], scale(mit[i], way[i]))).collect() };
        for _ in 0..40 {
            let q = drawn(&way);
            let turned: Vec<usize> = (0..n).filter(|&i| dot(sub(q[self.next(i)], q[i]), e[i]) <= 0.0).collect();
            if turned.is_empty() {
                break;
            }
            for &i in &turned {
                way[i] *= 0.6;
            }
            for &i in &turned {
                way[self.next(i)] *= 0.6;
            }
        }
        drawn(&way)
    }

    /// How far its middle is from its nearest edge.
    fn room(&self) -> f64 {
        self.xy.iter().zip(self.along(&self.xy)).map(|(p, e)| dot(sub(*p, self.mid), [e[1], -e[0]]).abs()).fold(f64::INFINITY, f64::min)
    }

    /// The outline of its lower side.
    fn under(&self, thick: f64) -> Vec<V2> {
        self.inset((TAPER * thick).min(0.30 * self.room()))
    }

    /// Where the triangles of the piece's flat part (outline q) meet: its middle, or for a hollow one, whose middle does not see all of
    /// its outline, a place that does.
    fn hub(&self, q: &[V2]) -> V2 {
        let inward: Vec<V2> = self.along(q).iter().map(|e| [-e[1], e[0]]).collect();
        // how far inside its worst edge it is, and which that is
        let sees = |h: V2| {
            q.iter().zip(&inward).enumerate().fold((f64::INFINITY, 0), |worst, (i, (q, inward))| {
                let d = dot(sub(h, *q), *inward);
                if d < worst.0 { (d, i) } else { worst }
            })
        };
        let mut h = self.mid;
        let (mut room, mut edge) = sees(h);
        if room > 2e-4 {
            return h;
        }
        let (mut best, mut most) = (h, room);
        for k in 0..200 {
            h = add(h, scale(inward[edge], 0.10 * self.area.abs().sqrt() / (1.0 + 0.15 * f64::from(k))));
            (room, edge) = sees(h);
            if room > most {
                (best, most) = (h, room);
            }
        }
        best
    }
}

/// What every vertex of a piece carries: its middle, its plate's, its two random numbers, its size and thickness.
struct Look {
    plate: V2,
    rnd: V2,
    size: f64,
    thick: f64,
    sliver: bool,
}

type Vertex = [f32; FLOATS];

/// A piece's triangles, FLOATS a vertex:
///
/// - 0: place on the sheet x, y; height z (0 the glaze, down to -thick); how far from the nearest long crack
/// - 1: normal x, y, z; which face: 0 glaze, 1 broken side, 2 back (for those two the distance above is the depth)
/// - 2: the piece's middle x, y; its plate's middle x, y
/// - 3: a random number of the piece, one of its plate, the piece's size, the middle's distance from its nearest edge
/// - 4: how far from the nearest short crack; the tag of the edge the triangle stands on; how near a corner; kind
///
/// In parts, as they are drawn: the glaze's lip, its slope, its flat, the broken side in two rows, the back.
fn solid(o: &Outline, x: &Look) -> [Vec<Vertex>; 6] {
    let n = o.len();
    let nrm: Vec<V2> = o.along(&o.xy).iter().map(|e| [e[1], -e[0]]).collect(); // outward
    let vn: Vec<V2> = (0..n)
        .map(|i| {
            let both = add(nrm[i], nrm[o.prev(i)]);
            scale(both, 1.0 / length(both).max(1e-9))
        })
        .collect();
    let (inr, thin) = (o.room(), x.thick);
    let b = 0.0145f64.min(0.42 * inr);
    let (inner, under) = (o.inset(b), o.under(thin));
    let between = |p: &[V2], k: f64| -> Vec<V2> { o.xy.iter().zip(p).map(|(a, p)| add(*a, scale(sub(*p, *a), k))).collect() };
    let corner: Vec<f64> = o.gap.iter().map(|g| (-(g / (0.010 + 0.05 * x.size)).powi(2)).exp()).collect();
    let (long, short) = (|t: u8| t == 1, |t: u8| t >= 2);
    let vertex = |p: V2, z: f64, d: V2, normal: [f64; 3], face: f64, tag: u8, near: f64| -> Vertex {
        let all = [
            p[0],
            p[1],
            z,
            d[0],
            normal[0],
            normal[1],
            normal[2],
            face,
            o.mid[0],
            o.mid[1],
            x.plate[0],
            x.plate[1],
            x.rnd[0],
            x.rnd[1],
            x.size,
            inr,
            d[1],
            f64::from(tag),
            near,
            f64::from(u8::from(x.sliver)),
        ];
        all.map(|v| v as f32)
    };
    // the two ends of every edge along one row of the outline; an edge's tag holds for its whole quad
    let row = |p: &[V2], z: f64, tilt: f64, face: f64, nz: f64| -> [Vec<Vertex>; 2] {
        let first: Vec<Vertex> = (0..n)
            .map(|i| {
                let d = if face == 0.0 { [o.from(p[i], long), o.from(p[i], short)] } else { [-z, 0.0] };
                vertex(p[i], z, d, [vn[i][0] * tilt, vn[i][1] * tilt, nz], face, o.tags[i], corner[i])
            })
            .collect();
        let last = (0..n)
            .map(|i| {
                let mut v = first[o.next(i)];
                v[17] = f32::from(o.tags[i]);
                v
            })
            .collect();
        [first, last]
    };
    let up = |tilt: f64| (1.0 - tilt * tilt).sqrt();
    // quads between two rows
    let strip =
        |a: &[Vec<Vertex>; 2], c: &[Vec<Vertex>; 2]| -> Vec<Vertex> { (0..n).flat_map(|i| [a[0][i], a[1][i], c[1][i], a[0][i], c[1][i], c[0][i]]).collect() };
    let fan = |e0: &[Vertex], e1: &[Vertex], at: V2, z: f64, d: V2, nz: f64, face: f64| -> Vec<Vertex> {
        (0..n).flat_map(|i| [e0[i], e1[i], vertex(at, z, d, [0.0, 0.0, nz], face, o.tags[i], 0.0)]).collect()
    };
    let lip = -0.30 * b;
    let top = [row(&o.xy, lip, 0.80, 0.0, up(0.80)), row(&between(&inner, 0.42), -0.05 * b, 0.32, 0.0, up(0.32)), row(&inner, 0.0, 0.0, 0.0, 1.0)];
    let hub = o.hub(&inner);
    // the broken side: in two rows, the lower one drawn in a little, as a break runs
    let side = [row(&o.xy, lip, 1.0, 1.0, -0.12), row(&between(&under, 0.36), -0.52 * thin, 1.0, 1.0, -0.12), row(&under, -thin, 1.0, 1.0, -0.12)];
    let low = row(&under, -thin, 0.0, 2.0, -1.0);
    [
        strip(&top[0], &top[1]),
        strip(&top[1], &top[2]),
        fan(&top[2][0], &top[2][1], hub, 0.0, [o.from(hub, long), o.from(hub, short)], 1.0, 0.0),
        strip(&side[1], &side[0]),
        strip(&side[2], &side[1]),
        fan(&low[1], &low[0], o.hub(&under), -thin, [thin, 0.0], -1.0, 2.0),
    ]
}

/// All pieces of this seed's sheet, and the generator where they left it.
fn sheet(seed: f64) -> (Vec<Outline>, Vec<Look>, Pcg64) {
    let (pieces, mut rng) = fracture(seed);
    let bend = Bend::new(&mut rng);
    let outlines: Vec<Outline> = pieces.par_iter().map(|p| Outline::new(p, &bend)).collect();
    let mut numbers: Vec<i64> = pieces.iter().map(|p| p.plate).collect();
    numbers.sort_unstable();
    numbers.dedup();
    let plate: Vec<usize> = pieces.iter().map(|p| numbers.binary_search(&p.plate).unwrap()).collect();
    let mut weight = vec![0.0; numbers.len()];
    let mut middle = vec![[0.0; 2]; numbers.len()];
    for (o, &p) in outlines.iter().zip(&plate) {
        weight[p] += o.area;
        middle[p] = add(middle[p], scale(o.mid, o.area));
    }
    let own: Vec<f64> = (0..pieces.len()).map(|_| rng.next_f64()).collect();
    let shared: Vec<f64> = (0..weight.len()).map(|_| rng.next_f64()).collect();
    let looks = (0..pieces.len())
        .map(|i| {
            let (size, p, sliver) = (outlines[i].area.abs().sqrt(), plate[i], pieces[i].sliver);
            let thick = if sliver { 0.030 } else { 0.026 + 0.125 * size.min(0.34) };
            Look { plate: [middle[p][0] / weight[p], middle[p][1] / weight[p]], rnd: [own[i], shared[p]], size, thick, sliver }
        })
        .collect();
    (outlines, looks, rng)
}

/// The sheet of this seed. The table, a row a stretch of crack, is what the threads of gold are strung on: the place, how long the
/// stretch is, its tag; then for the piece on either side its middle, its random number and size; their plates' random numbers; their
/// plates' middles.
pub fn geometry(seed: f64) -> Geometry {
    let (outlines, looks, mut rng) = sheet(seed);
    let solids: Vec<[Vec<Vertex>; 6]> = outlines.par_iter().zip(&looks).map(|(o, x)| solid(o, x)).collect();
    let vertices = (0..6).flat_map(|part| solids.iter().flat_map(move |s| s[part].iter().flatten().copied())).collect();
    Geometry { vertices, table: threads(&outlines, &looks, &mut rng), width: 5 }
}

/// One of the sheet's pieces, for what measures them (gpu::sheet).
pub struct Shard {
    /// the outlines of its two sides on the whole sheet
    pub upper: Vec<V2>,
    pub under: Vec<V2>,
    pub mid: V2,
    /// its plate's middle
    pub plate: V2,
    pub thick: f64,
    pub sliver: bool,
    /// a vertex of it put on its middle: it goes where the piece goes
    pub vertex: [f32; FLOATS],
}

/// The pieces of geometry(seed).
pub fn shards(seed: f64) -> Vec<Shard> {
    let (outlines, looks, _) = sheet(seed);
    let shard = |(o, x): (&Outline, &Look)| {
        let mut vertex = solid(o, x)[2][2]; // (the middle of its flat part)
        (vertex[0], vertex[1]) = (o.mid[0] as f32, o.mid[1] as f32);
        Shard { upper: o.xy.clone(), under: o.under(x.thick), mid: o.mid, plate: x.plate, thick: x.thick, sliver: x.sliver, vertex }
    };
    outlines.par_iter().zip(&looks).map(shard).collect()
}

/// Where two pieces share a stretch of crack: found by the middle of each of their edges, which both have (a cut bends the same on both
/// sides). A sliver's and a sheet edge's have no partner here.
fn threads(outlines: &[Outline], looks: &[Look], rng: &mut Pcg64) -> Vec<f32> {
    struct Edge {
        mid: V2,
        long: f64,
        who: usize,
        tag: u8,
    }
    let mut edges = Vec::new();
    for (who, (o, x)) in outlines.iter().zip(looks).enumerate() {
        for ((a, b), tag) in round(&o.xy).zip(&o.tags) {
            if !x.sliver && (1..=2).contains(tag) {
                edges.push(Edge { mid: [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])], long: length(sub(b, a)), who, tag: *tag });
            }
        }
    }
    edges.sort_by(|a, b| a.mid[0].total_cmp(&b.mid[0]));
    let n = edges.len();
    let reach: Vec<f64> = edges.iter().map(|e| 0.012 + 0.012 * length(e.mid)).collect();
    let (mut best, mut to) = (reach.clone(), vec![None; n]);
    for k in 1..n {
        // each edge against the ones after it, as far as any may reach
        let mut any = false;
        for i in 0..n - k {
            let (a, b) = (&edges[i], &edges[i + k]);
            let dx = b.mid[0] - a.mid[0];
            if dx < reach[i] {
                any = true;
                let d = dx.hypot(b.mid[1] - a.mid[1]);
                if a.who != b.who && d < best[i] {
                    (best[i], to[i]) = (d, Some(i + k));
                }
            }
        }
        if !any {
            break;
        }
    }
    let rows: Vec<[f64; 20]> = (0..n)
        .filter_map(|i| {
            let (e, f) = (&edges[i], &edges[to[i]?]);
            let (a, b) = (e.who, f.who);
            let mid = scale(add(e.mid, f.mid), 0.5);
            let side = |x: usize| [outlines[x].mid[0], outlines[x].mid[1], looks[x].rnd[0], looks[x].size];
            let row = [
                [mid[0], mid[1], e.long, f64::from(e.tag)],
                side(a),
                side(b),
                [looks[a].rnd[1], looks[b].rnd[1], 0.0, 0.0],
                [looks[a].plate[0], looks[a].plate[1], looks[b].plate[0], looks[b].plate[1]],
            ];
            Some(row.concat().try_into().unwrap())
        })
        .collect();
    rng.permutation(rows.len()).into_iter().flat_map(|i| rows[i].map(|v| v as f32)).collect()
}

// --------------------------------------------------------------------------------------------- the song

/// The last kicks: each runs out through the sheet as a wave.
const KICKS: usize = 8;
/// Which of a frame's numbers count seconds: they run on inside the frame.
pub const AGES: [[bool; 4]; ROWS] = {
    let mut ages = [[false; 4]; ROWS];
    ages[1][0] = true;
    ages[8][1] = true;
    let mut row = 4;
    while row < 8 {
        (ages[row][0], ages[row][2]) = (true, true);
        row += 1;
    }
    ages
};
/// Where a frame says how many times the usual sub-samples it takes: row, column.
pub const MORE: (usize, usize) = (3, 3);
/// After a drop the plates come home one after another, from the badge outward: each takes PACE seconds, and sets off the later the
/// farther out it belongs (MEND, units a second: the shader's own number too).
const PACE: f64 = 3.1;
const MEND: f64 = 1.7;
/// The first set off this long before the drop is over, too slowly to be seen yet.
const LEAD: f64 = 0.5;
/// A drop that strikes sooner than this after the last one finds the pieces still in the air.
const NEXT: f64 = 2.6;
/// How far from the badge the picture's corners are.
const CORNER: f64 = 2.05;

fn ramp(x: f64, lo: f64, hi: f64) -> f64 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// ramp() in float32.
fn ramp32(x: f32, lo: f64, hi: f64) -> f32 {
    let t = ((x - lo as f32) / (hi - lo) as f32).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// From 0 to 1 with no speed at either end, nor any sudden change of it.
fn glide(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * x * (10.0 + x * (6.0 * x - 15.0))
}

/// How far out a drop's blow has thrown the pieces after t seconds: most of the way at once, then ever slower, never back.
fn far_thrown(t: f64) -> f64 {
    0.82 * (1.0 - (-t / 0.13).exp()) + 0.14 * (1.0 - (-t / 1.0).exp()) + 0.18 * (1.0 - (-t / 9.0).exp())
}

/// A drop as the pieces live it: thrown out, adrift, home again, seconds. go, gold and last are infinite when the song ends first: they
/// stay out.
pub struct Flight {
    /// when they are thrown, and when the last of its drops is over
    pub a: f64,
    pub b: f64,
    /// (start tick, main) of its drops
    pub drops: Vec<(usize, bool)>,
    /// when the first set off home, and how long each takes
    pub go: f64,
    pub pace: f64,
    /// when the crack at the badge has closed and fills
    pub gold: f64,
    /// when the last one in the picture is home
    pub last: f64,
}

/// The song's drops, (start, end, main) in ticks of `at`: those that follow so close on each other that the pieces are still in the air
/// are one flight.
pub fn flights(events: &[(usize, usize, bool)], at: &[f64]) -> Vec<Flight> {
    let mut out: Vec<Flight> = Vec::new();
    for &(a, b, main) in events {
        let end = at[b.min(at.len() - 1)];
        match out.last_mut() {
            Some(x) if at[a] - x.b < NEXT => {
                x.drops.push((a, main));
                x.b = end;
            }
            _ => out.push(Flight { a: at[a], b: end, drops: vec![(a, main)], go: 0.0, pace: 0.0, gold: 0.0, last: 0.0 }),
        }
    }
    let over = (CORNER - COLLAR) / MEND;
    for k in 0..out.len() {
        let free = out.get(k + 1).map_or(at[at.len() - 1], |x| x.a) - out[k].b;
        let x = &mut out[k];
        (x.pace, x.go) = if free >= NEXT { (PACE.min(LEAD + free - 0.2 - over), x.b - LEAD) } else { (PACE, f64::INFINITY) };
        x.gold = x.go + 0.93 * x.pace - COLLAR / MEND;
        x.last = x.go + x.pace + over;
    }
    out
}

/// x followed by something with weight: a critically damped spring, stiffer on the way up. Seconds to get there. (Each tick is the
/// spring's own exact path towards that tick's x, so a stiff one does not shake.)
fn follow(x: impl IntoIterator<Item = f64>, up: f64, down: f64) -> Vec<f32> {
    let dt = 1.0 / RATE as f64;
    let stiff = [up, down].map(|t| (4.7 / t, (-4.7 * dt / t).exp()));
    let (mut y, mut v) = (None, 0.0f64);
    x.into_iter()
        .map(|to| {
            let from = y.unwrap_or(to);
            let (w, e) = stiff[usize::from(to <= from)];
            let off = from - to;
            let c = (v + w * off) * dt;
            v = (v - w * c) * e;
            let here = to + (off + c) * e;
            y = Some(here);
            here as f32
        })
        .collect()
}

/// How far round a flight has turned: slow, a little quicker when the music is big, still again before the first plate is home, and by
/// then a whole number of times round. One too short for that swings out a little way and back instead.
fn wheel(at: &[f64], x: &Flight, level: &[f32]) -> Vec<f64> {
    let stop = x.go + 0.80 * x.pace;
    let rate = |t: f64, level: f32| {
        let on = f64::from(0.055f32 + 0.16f32 * level) * (1.0 + 1.6 * (-(t - x.a).max(0.0) / 0.9).exp());
        if t >= x.a { on } else { 0.0 }
    };
    let summed = |each: &dyn Fn(f64, f32) -> f64| -> Vec<f64> {
        let mut sum = 0.0;
        at.iter()
            .zip(level)
            .map(|(t, l)| {
                sum += each(*t, *l);
                sum / RATE as f64
            })
            .collect()
    };
    if !stop.is_finite() {
        return summed(&rate);
    }
    let way = summed(&|t, l| rate(t, l) * (1.0 - glide((t - stop) / 2.6 + 1.0)));
    let end = way[way.len() - 1];
    let round = TAU * (end / TAU).round_ties_even().max(1.0);
    let long = stop - x.a;
    if round / long > 0.42 {
        return at.iter().map(|t| 0.55f64.min(0.05 * long) * (std::f64::consts::PI * ((t - x.a) / long).clamp(0.0, 1.0)).sin().powi(2)).collect();
    }
    way.into_iter().map(|w| w * (round / end)).collect()
}

/// numpy's gradient of a curve.
fn gradient(x: &[f64]) -> Vec<f64> {
    let last = x.len() - 1;
    (0..=last)
        .map(|i| {
            if i == 0 {
                x[1] - x[0]
            } else if i == last {
                x[last] - x[last - 1]
            } else {
                (x[i + 1] - x[i - 1]) / 2.0
            }
        })
        .collect()
}

/// u_state for every frame. weights: the kick on each frame, 0..1 (badge::motion). The rows:
///
/// - 0: how far the long cracks have run, how far the short ones, how wide the plates stand open, the burst as a whole
/// - 1: seconds since the gold began to run into the closing sheet, how much of it there is, the pressure behind the sheet, how far
///   round the burst has turned
/// - 2: how lit the heart is, the slow swell of the music, how far the burst's plates have come apart into shards, how many of them the
///   drop's kicks have broken up so far
/// - 3: the camera: yaw, pitch, nearness; how many times the usual sub-samples the frame takes
/// - from 4: the last kicks, two a row: seconds ago, weight
/// - 8: how far out the drop has thrown the pieces; seconds since the first set off home (before that, below 0); how long each takes
pub fn timeline(f: &Features, weights: &[f32]) -> Vec<State> {
    let frames: Vec<usize> = (0..f.n).map(|i| frames_at(i as i64, f.fps, RATE) as usize).collect(); // each video frame's own tick
    let n = frames[f.n - 1] + 1;
    let at: Vec<f64> = (0..n).map(|i| i as f64 / RATE as f64).collect();
    let curve = |name: &str| -> Vec<f32> {
        let x = f.heard.s.get(name);
        (0..n).map(|i| x[i.min(x.len() - 1)]).collect()
    };
    let events: Vec<(usize, usize, bool)> =
        f.events.iter().map(|&(a, b, main)| (frames[a.min(f.n - 1)], frames[b.min(f.n - 1)] + usize::from(b >= f.n), main)).collect();
    let (energy, level, loud) = (curve("energy"), curve("level"), curve("loud"));
    let build = drop_scalars(&events, RATE, n).1;
    let mut kicks = vec![0f32; n];
    for (i, w) in frames.iter().zip(weights) {
        kicks[*i] = kicks[*i].max(w.clamp(0.0, 1.0));
    }
    let struck: Vec<usize> = (0..n).filter(|i| kicks[*i] > 0.04).collect();

    // The burst. A drop throws all pieces out in one blow; they drift on, ever slower, while the whole of it turns like a wheel; and when
    // it is over they come home, the wheel having gone round just so often that nothing has to turn back.
    let zeros = || vec![0f64; n];
    let (mut burst, mut shards, mut turn, mut big, mut since, mut crumbs) = (zeros(), zeros(), zeros(), zeros(), vec![99.0; n], zeros());
    let (mut thrown, mut home, mut pace, mut going) = (zeros(), vec![-99.0; n], vec![PACE; n], zeros());
    let tick = 1.0 / RATE as f64;
    let fly = flights(&events, &at);
    for (k, x) in fly.iter().enumerate() {
        let (mut out, mut apart, mut most) = (zeros(), zeros(), 0.0f64);
        for &(a, main) in &x.drops {
            let size = if main { 1.0 } else { 0.62 };
            let more = (size - most).max(0.0);
            for i in 0..n {
                let t = at[i] - at[a];
                let hit = t >= 0.0; // (the blow is a tick old on the drop's own frame)
                if hit {
                    out[i] += more * far_thrown(t + tick);
                    apart[i] += more * (1.0 - (-t / 0.55).exp());
                }
                if most > 0.0 {
                    // still in the air: a breath drawn in, and out again with the blow
                    out[i] *= 1.0 - 0.30 * if hit { (-(t + tick) / 0.13).exp() } else { glide(1.0 + t + tick) };
                }
                if hit {
                    (big[i], since[i]) = (size, t);
                }
            }
            most = most.max(size);
        }
        // how much of its way a plate R out still has
        let left = |r: f64, t: f64| 1.0 - glide((t - x.go - (r - COLLAR) / MEND) / x.pace);
        let homing = gradient(&at.iter().map(|t| left(0.5, *t)).collect::<Vec<f64>>());
        let wheel = wheel(&at, x, &level);
        let mut blows = 0.0; // every kick of the drop breaks a few more plates up
        let broken = follow(
            (0..n).map(|i| {
                if kicks[i] > 0.04 && at[i] > x.a && at[i] < x.b {
                    blows += f64::from(kicks[i]);
                }
                blows / 26.0
            }),
            0.8,
            0.8,
        );
        for i in 0..n {
            let on = at[i] >= x.a && at[i] <= x.last;
            if on {
                burst[i] = burst[i].max(out[i] * left(0.9, at[i]));
                going[i] = going[i].max(out[i] * homing[i].abs() * RATE as f64);
                (thrown[i], shards[i]) = (out[i], apart[i]);
                turn[i] = wheel[i] * if k % 2 == 0 { 1.0 } else { -1.0 };
            } else {
                (burst[i], going[i]) = (burst[i].max(0.0), going[i].max(0.0));
            }
            if at[i] >= x.a {
                (home[i], pace[i], crumbs[i]) = ((at[i] - x.go).max(-99.0), x.pace, f64::from(broken[i].min(1.0)));
            }
        }
    }
    let closed: Vec<&Flight> = fly.iter().filter(|x| x.last < at[n - 1]).collect();
    let mut knock = kicks.clone();
    for h in &f.hits {
        let i = frames[(h[0] as i64).clamp(0, f.n as i64 - 1) as usize];
        knock[i] = knock[i].max(0.55f32 * ramp32(h[1], 0.40, 1.10) * build[i].sqrt());
    }
    let (mut healed, mut gold) = (vec![99.0; n], zeros());
    for x in &closed {
        for i in 0..n {
            if at[i] >= x.gold {
                healed[i] = at[i] - x.gold;
            }
            gold[i] += ramp(at[i], x.gold, x.gold + 2.5);
        }
    }

    // The cracks run as the music pushes them, and have crossed the whole sheet when the first drop strikes.
    let mut push: Vec<f32> = (0..n).map(|i| 0.35f32 * level[i] * ramp32(loud[i], 0.05, 0.6) + 0.65f32 * energy[i]).collect();
    for &i in &struck {
        push[i] += 9.0f32 * kicks[i];
    }
    let first = events.first().map_or((0.40 * n as f64) as usize, |e| e.0);
    let total = np::cumsum(&push);
    let full = f64::from(total[(first as i64 - 1).max(1) as usize]).max(1e-6) as f32;
    let run: Vec<f32> = total.iter().map(|t| (t / full).clamp(0.0, 1.0)).collect();
    let long = follow(run.iter().map(|r| f64::from(0.13f32 + 0.92f32 * r.powf(0.62))), 0.12, 0.12);
    let mut short = zeros();
    for (k, x) in closed.iter().enumerate() {
        for i in 0..n {
            short[i] = short[i].max(1.0f64.min(0.45 + 0.27 * k as f64) * ramp(at[i], x.gold, x.gold + 2.5));
        }
    }
    if events.is_empty() {
        let end = at[n - 1];
        short = (0..n).map(|i| f64::from(0.8f32 * ramp32(run[i], 0.9, 1.0)) * ramp(at[i], 0.4 * end, 0.7 * end)).collect();
    }

    // The plates stand open as the music is big; before a drop they are pressed shut and the sheet bulges.
    let mut press = follow(build.iter().map(|b| f64::from(b.powf(1.3))), 0.25, 0.10);
    for &(a, ..) in &events {
        let held = f64::from(press[a.saturating_sub(1)]);
        for i in a..n {
            let t = at[i] - at[a];
            if t < 3.0 {
                press[i] = (held * (-t / 0.09).exp()) as f32; // let go into the blow
            }
        }
    }
    let mut gap = follow((0..n).map(|i| f64::from(ramp32(energy[i], 0.28, 0.78) * (1.0f32 - 0.75f32 * build[i]))), 0.55, 0.9);
    for x in &closed {
        // shut before the first plate is home; then the gold holds a while
        for i in 0..n {
            let shut = 1.0 - ramp(at[i], x.go, x.go + 0.7 * x.pace) * (1.0 - ramp(at[i], x.last + 0.3, x.last + 4.6));
            gap[i] = (f64::from(gap[i]) * shut) as f32;
        }
    }
    let swell = follow((0..n).map(|i| f64::from((0.5f32 * level[i] + 0.5f32 * loud[i].min(1.4) / 1.4f32).clamp(0.0, 1.0))), 0.30, 0.6);
    let beat = follow(loud.iter().map(|l| f64::from(l.min(1.3))), 0.10, 0.35);
    let heart: Vec<f32> = (0..n)
        .map(|i| {
            let lit = (0.16f32 + 0.44f32 * beat[i] + 0.25f32 * gap[i] + 0.35f32 * press[i]).clamp(0.0, 1.5);
            (f64::from(lit) + 0.95 * big[i] * (-since[i] / 0.32).exp()) as f32 // a drop's blow
        })
        .collect();

    // The camera is never still and never hurries: it goes with the music's own pace.
    let way: Vec<f32> = np::cumsum(&energy.iter().map(|e| 0.10f32 + 0.17f32 * e).collect::<Vec<f32>>()).iter().map(|w| w / RATE as f32).collect();
    let (slow, quick) = (follow(burst.iter().copied(), 1.6, 1.8), follow(burst.iter().copied(), 0.5, 1.5));
    let camera = |i: usize| -> [f32; 3] {
        let (w, amp) = (way[i], (0.050f32 + 0.145f32 * slow[i]) * (1.0f32 - 0.75f32 * press[i]));
        [
            amp * ((1.31f32 * w).sin() + 0.35f32 * (2.9f32 * w + 1.0).sin()),
            0.72f32 * amp * ((1.03f32 * w + 1.9).sin() + 0.35f32 * (2.3f32 * w + 0.4).sin()),
            0.035f32 * (0.7f32 * w + 0.6).sin() + 0.05f32 * press[i] - 0.02f32 * quick[i],
        ]
    };

    // How far the quickest pieces go in a frame, in copies' worth (a fine line shows as so many lines when its copies lie farther apart
    // than it is wide): a blow is drawn with up to six times the sub-samples.
    let (pushed, turned) = (gradient(&thrown), gradient(&turn)); // (both are put back to 0 at once when all are home)
    let mut speed: Vec<f64> = (0..n)
        .map(|i| {
            let (out, round) = (pushed[i].abs() * f64::from(u8::from(pushed[i] > -0.2)), turned[i].abs() * f64::from(u8::from(turned[i].abs() < 0.1)));
            60.0 * out + 1.5 * going[i] + 1.6 * RATE as f64 * round
        })
        .collect();
    let knocked: Vec<usize> = (0..n).filter(|i| knock[*i] > 0.04).collect();
    for &i in &knocked {
        let much = f64::from(knock[i] * (0.25f32 + 0.75f32 * gap[i])) * (1.0 - burst[i].min(1.0));
        for (slot, w) in speed[i..].iter_mut().zip([2.6, 2.4, 1.9, 1.5, 1.2, 1.1, 1.0]) {
            *slot = slot.max(much * w);
        }
    }
    let row = |i: usize| -> State {
        let mut out = [[0f32; 4]; ROWS];
        out[0] = [long[i], short[i] as f32, gap[i], burst[i] as f32];
        out[1] = [healed[i] as f32, gold[i] as f32, press[i], turn[i] as f32];
        out[2] = [heart[i], swell[i], shards[i] as f32, crumbs[i] as f32];
        let [yaw, pitch, near] = camera(i);
        out[3] = [yaw, pitch, near, (speed[i] + 0.4).ceil().clamp(1.0, 6.0) as f32];
        let so_far = knocked.partition_point(|k| *k <= i);
        for j in 0..KICKS {
            // newest first
            let kick = so_far.checked_sub(j + 1).map(|k| knocked[k]);
            out[4 + j / 2][j % 2 * 2] = kick.map_or(99.0, |k| ((i - k) as f64 / RATE as f64) as f32);
            out[4 + j / 2][j % 2 * 2 + 1] = kick.map_or(0.0, |k| knock[k]);
        }
        out[8] = [thrown[i] as f32, home[i] as f32, pace[i] as f32, 0.0];
        out
    };
    frames.iter().map(|&i| row(i)).collect()
}
