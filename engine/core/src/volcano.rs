//! Volcano's rock (shaders/scenes/volcano.glsl): what each main drop breaks out of the summit, cut the way pressure from inside breaks a lid of rock.
//!
//! geometry(seed), once a render: the summit lies in cells between weak lines. For each of the three breaks the cells that go are gathered into
//! plates: leaves round the place where the pressure is, with the first crack between two of them, down the slope toward us, and a wall about them
//! that loses its hold afterwards. A cell is cut into blocks, a block into pieces; every piece is a solid whose faces are its neighbours' own, so all
//! of them together are exactly what is missing, and closed until the moment they part. How they move, fall, roll, lie or sink is the look's
//! simulation; the shape of the ground above and below them is the shader's too, so a corner here is a place (u) and how far it is from the new
//! ground up to the old (0..1).
//!
//! The table has the cells, plates, blocks and pieces, and a picture of the cracks for the map of the ground: whatever the shaders must know of them
//! they read there, so nothing is worked out in two languages.
//!
//! Places are u: x to the right, y toward us, in the crater's round measure (1.42 times as far as it is). Lengths and volumes are true ones.

use std::f64::consts::{PI, TAU};

use rayon::prelude::*;

use crate::analysis::project::Features;
use crate::rng::Pcg64;
use crate::solid::{Geometry, ROWS, State, VERTEX};

/// The cells: columns and rows of a grid, the first of them, and how large one is.
pub const ACROSS: usize = 10;
pub const UP: usize = 13;
pub const CELLS: usize = ACROSS * UP;
const FIRST: [i32; 2] = [-7, -3];
const CELL: f64 = 0.36;
const OVAL: f64 = 1.42;
/// The most there can be of each, and how many of the pieces each break may have.
pub const PIECES: usize = 8192;
pub const BLOCKS: usize = 512;
const SHARE: [usize; 3] = [1600, 2300, 4292];
pub const PLATES: usize = 128;
/// The table: vec4s a row, and the row where each thing begins.
pub const WIDTH: usize = 512;
pub const AT_PLATE: usize = 3;
pub const AT_BLOCK: usize = 5;
pub const AT_FAULT: usize = 7;
pub const AT_PIECE: usize = 9;
pub const AT_SIZE: usize = 25;
pub const AT_CRACK: usize = 41;
/// Places along the cracks that fire comes out of, for each break.
pub const FAULTS: usize = 340;
/// The map of the ground: its cells, a half of its rows beside the other, and the part of the summit it shows.
const MAP: [usize; 2] = [256, 231];
const HALF: usize = 116;
const LOW: [f64; 2] = [-2.5, -1.4];
const SIZE: [f64; 2] = [4.0, 5.1];
/// Blocks of each break that fly as far as the sea, and where in the table's first row it says which pieces those are.
const FAR: [usize; 3] = [3, 4, 6];
pub const AT_FAR: usize = 256;
/// The stones of each break that draw a trail of dust, and where in the first row their pieces' numbers are: those that fly as far as the sea, then
/// great ones, then the largest of the rest, out of the leaves.
pub const TRAILS: usize = 16;
pub const AT_TRAIL: usize = 288;
/// The clots of lava that an explosion throws, large ones and small ones, and the lumps that one can tear into at the most. Every lump is a closed tube, and the shader
/// joins them to a rope or a sheet for as long as they hold together: the rings of a lump, and the corners of one.
pub const GREAT: usize = 80;
pub const SMALL: usize = 256;
pub const BEADS: usize = 6;
pub const PAIR: usize = 2;
const TUBE: [[usize; 2]; 2] = [[12, 18], [10, 10]];
/// How thick the leaves are that the pressure throws open. What lay deeper was crushed or molten: it comes out as fire, dust and ash.
const LID: [f64; 3] = [0.14, 0.17, 0.19];
/// How large the blocks are that a leaf and a part of the wall come apart into, about: volumes.
const BLOCK: [[f64; 2]; 3] = [[0.0035, 0.0060], [0.0060, 0.0100], [0.0090, 0.0160]];
/// Where the pressure is, for each break.
const PRESSED: [V2; 3] = [[-0.02, 0.46], [-0.62, 0.46], [-0.42, 0.86]];

type V2 = [f64; 2];
type V3 = [f64; 3];

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn mix(a: V3, b: V3, k: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn length(a: V3) -> f64 {
    dot(a, a).sqrt()
}

fn unit(a: V3) -> V3 {
    let l = length(a).max(1e-12);
    a.map(|v| v / l)
}

// --------------------------------------------------------------------------------------- the ground, as far as it is needed here
/// common.glsl's hash of two whole numbers.
fn hash22(x: i32, y: i32) -> V2 {
    let h = |mut x: u32| {
        x ^= x >> 16;
        x = x.wrapping_mul(0x7feb_352d);
        x ^= x >> 15;
        x = x.wrapping_mul(0x846c_a68b);
        x ^ (x >> 16)
    };
    let a = h(x as u32 ^ h((y as u32).wrapping_add(0x9e37_79b9)));
    [a, h(a)].map(|v| f64::from(v >> 8) / 16_777_216.0)
}

/// The mountain's plain shape, and the ground each break leaves (cone and floors in the shader): only so that pieces come out about as deep as wide.
fn cone(r: f64) -> f64 {
    if r > 0.38 { 6.20 * (1.0 - ((r - 0.38) / 11.42).clamp(0.0, 1.0)).powf(2.15) } else { 5.65 + 0.55 * (r / 0.38).powi(2) }
}

fn floors([x, y]: V2) -> V3 {
    [
        5.66 - 0.55 * (y - 0.15) + 1.2 * ((x + 0.02).abs() - 0.15).max(0.0).powi(2),
        5.46 - 0.66 * (y - 0.10) + 0.34 * (x + 0.50) + 0.5 * (-0.1 - y).max(0.0).powi(2),
        4.96 - 0.55 * (y - 0.10) + 0.20 * (x + 0.25) + 0.75 * (x - 0.10).max(0.0).powi(2) + 0.9 * (-0.15 - y).max(0.0).powi(2),
    ]
}

/// How strong the rock is at u in each break: it goes when the damage has come up to it (0..1 the first break, 1..2, 2..3). 9: it never does. The
/// high shoulder on the right and the wall behind stay, so it stays a mountain.
fn strength([x, y]: V2) -> V3 {
    let e = |m: V2, r: V2| ((x - m[0]) / r[0]).hypot((y - m[1]) / r[1]);
    let stays = x - 0.27 - 0.40 * (y - 0.10) > 0.0 || y + 0.34 - 0.30 * x < 0.0;
    let h = hash22((x * 91.0).floor() as i32, (y * 91.0).floor() as i32);
    let e = [e([-0.02, 0.62], [0.44, 0.70]), e([-0.78, 0.50], [0.96, 1.15]), e([-0.45, 1.05], [1.80, 2.35])];
    let e: V3 = std::array::from_fn(|k| e[k] + 0.10 * (h[k % 2] - 0.5));
    let goes = [e[0] < 1.0, e[1] < 1.0 && y > -0.42, e[2] < 1.0 && !stays];
    std::array::from_fn(|k| if goes[k] { k as f64 + 0.02 + 0.96 * e[k].max(0.0) } else { 9.0 })
}

/// A smooth random push of every place, the same on both sides of a cut: cracks wander, and the pieces still fit.
struct Bend {
    flat: Vec<[f64; 5]>,
    deep: Vec<[f64; 7]>,
}

impl Bend {
    fn new(rng: &mut Pcg64) -> Bend {
        let mut flat = Vec::new();
        for (amp, wave, n) in [(0.042, 0.95, 9), (0.0150, 0.38, 13), (0.0052, 0.15, 17)] {
            for _ in 0..n {
                let (a, k) = (rng.uniform(0.0, TAU), TAU / wave * rng.uniform(0.7, 1.3));
                flat.push([amp / (f64::from(n) / 2.0).sqrt(), k * a.cos(), k * a.sin(), rng.uniform(0.0, TAU), rng.uniform(0.0, TAU)]);
            }
        }
        let mut deep = Vec::new();
        for (amp, wave, n) in [(0.0125, 0.21, 11), (0.0050, 0.085, 13)] {
            for _ in 0..n {
                let (z, a, k) = (rng.uniform(-1.0, 1.0), rng.uniform(0.0, TAU), TAU / wave * rng.uniform(0.7, 1.3));
                let r = (1.0 - z * z).sqrt();
                let phase: V3 = std::array::from_fn(|_| rng.uniform(0.0, TAU));
                deep.push([amp / (f64::from(n) / 2.0).sqrt(), k * r * a.cos(), k * z, k * r * a.sin(), phase[0], phase[1], phase[2]]);
            }
        }
        Bend { flat, deep }
    }

    /// Where a place of the straight plan is in truth.
    fn at(&self, q: V2) -> V2 {
        let push = |c: usize| self.flat.iter().map(|k| k[0] * (q[0] * k[1] + q[1] * k[2] + k[3 + c]).sin()).sum::<f64>();
        [q[0] + push(0), q[1] + push(1)]
    }

    /// The other way round.
    fn back(&self, p: V2) -> V2 {
        let mut q = p;
        for _ in 0..12 {
            let there = self.at(q);
            q = [q[0] + p[0] - there[0], q[1] + p[1] - there[1]];
        }
        q
    }

    /// Broken faces are rough: how a corner inside the rock is pushed, true lengths.
    fn rough(&self, v: V3) -> V3 {
        std::array::from_fn(|c| self.deep.iter().map(|k| k[0] * (v[0] * k[1] + v[1] * k[2] + v[2] * k[3] + k[4 + c]).sin()).sum())
    }
}

// --------------------------------------------------------------------------------------------------- solids
/// What a face is: broken rock, the mountain's own skin, or where it lay on what stays.
const BROKEN: u8 = 0;
const SKIN: u8 = 1;
const UNDER: u8 = 2;
/// ... or it is no rock at all: a clot of lava. Its corners' first numbers are how far along their lump they are and how far round, 0..1, which lump it is, and the clot's number.
pub const LAVA: u8 = 3;

/// A flat face with its corners in order. A body is convex and closed: x, y up, z toward us, true lengths, y 0 the new ground.
#[derive(Clone)]
struct Face {
    p: Vec<V3>,
    tag: u8,
}

/// What of a body lies on the near side of a plane: n x <= d. The cut is a face of its own.
fn clip(body: &[Face], n: V3, d: f64, tag: u8) -> Vec<Face> {
    let (mut out, mut rim) = (Vec::with_capacity(body.len() + 1), Vec::<V3>::new());
    for f in body {
        let s: Vec<f64> = f.p.iter().map(|v| dot(*v, n) - d).collect();
        if s.iter().all(|x| *x <= 1e-10) {
            out.push(f.clone());
            continue;
        }
        let mut p = Vec::with_capacity(f.p.len() + 1);
        for i in 0..f.p.len() {
            let j = (i + 1) % f.p.len();
            if s[i] <= 1e-10 {
                p.push(f.p[i]);
            }
            if (s[i] <= 1e-10) != (s[j] <= 1e-10) {
                // (from the same end whichever face asks, so that both have the same corner)
                let (a, b, sa, sb) = if s[i] < s[j] { (f.p[i], f.p[j], s[i], s[j]) } else { (f.p[j], f.p[i], s[j], s[i]) };
                let q = mix(a, b, (sa / (sa - sb)).clamp(0.0, 1.0));
                p.push(q);
                rim.push(q);
            }
        }
        p.dedup_by(|a, b| length(sub(*a, *b)) < 1e-9);
        while p.len() > 1 && length(sub(p[0], p[p.len() - 1])) < 1e-9 {
            p.pop();
        }
        if p.len() > 2 {
            out.push(Face { p, tag: f.tag });
        }
    }
    if rim.len() > 2 {
        let m = rim.iter().fold([0.0; 3], |m, v| std::array::from_fn(|i| m[i] + v[i] / rim.len() as f64));
        let x = unit(sub(*rim.iter().max_by(|a, b| length(sub(**a, m)).total_cmp(&length(sub(**b, m)))).unwrap(), m));
        let y = cross(n, x);
        rim.sort_by(|a, b| {
            let turn = |v: &V3| dot(sub(*v, m), y).atan2(dot(sub(*v, m), x));
            turn(a).total_cmp(&turn(b))
        });
        rim.dedup_by(|a, b| length(sub(*a, *b)) < 1e-9);
        while rim.len() > 1 && length(sub(rim[0], rim[rim.len() - 1])) < 1e-9 {
            rim.pop();
        }
        if rim.len() > 2 {
            out.push(Face { p: rim, tag });
        }
    }
    out
}

/// How much a body holds, and its middle.
fn volume(body: &[Face]) -> (f64, V3) {
    let Some(o) = body.first().map(|f| f.p[0]) else { return (0.0, [0.0; 3]) };
    let (mut whole, mut m) = (0.0, [0.0; 3]);
    for f in body {
        for k in 1..f.p.len() - 1 {
            let [a, b, c] = [f.p[0], f.p[k], f.p[k + 1]].map(|v| sub(v, o));
            let v = dot(a, cross(b, c)).abs() / 6.0;
            whole += v;
            for i in 0..3 {
                m[i] += v * (a[i] + b[i] + c[i]) / 4.0;
            }
        }
    }
    (whole, std::array::from_fn(|i| o[i] + m[i] / whole.max(1e-15)))
}

/// Points in a body, each as far from the others as one of a few tries can be.
fn scatter(body: &[Face], n: usize, rng: &mut Pcg64) -> Vec<V3> {
    let all = || body.iter().flat_map(|f| f.p.iter());
    let low: V3 = std::array::from_fn(|i| all().map(|v| v[i]).fold(f64::INFINITY, f64::min));
    let high: V3 = std::array::from_fn(|i| all().map(|v| v[i]).fold(f64::NEG_INFINITY, f64::max));
    let mid = volume(body).1;
    let planes: Vec<(V3, f64)> = body
        .iter()
        .map(|f| {
            let n = unit(cross(sub(f.p[1], f.p[0]), sub(f.p[2], f.p[0])));
            let n = if dot(sub(mid, f.p[0]), n) > 0.0 { n.map(|v| -v) } else { n };
            (n, dot(n, f.p[0]))
        })
        .collect();
    let mut inside = || {
        for _ in 0..60 {
            let p: V3 = std::array::from_fn(|i| rng.uniform(low[i], high[i]));
            if planes.iter().all(|(n, d)| dot(*n, p) < d - 1e-4) {
                return p;
            }
        }
        mid
    };
    let mut out: Vec<V3> = Vec::with_capacity(n);
    for _ in 0..n {
        let far = |p: &V3| out.iter().map(|q| length(sub(*p, *q))).fold(f64::INFINITY, f64::min);
        let best = (0..8).map(|_| inside()).max_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
        out.push(best);
    }
    out
}

/// A body shared out among points, each with a reach of its own (the larger, the more it gets): every part convex, and all of them the whole.
fn share(body: &[Face], points: &[(V3, f64)]) -> Vec<Vec<Face>> {
    let mut out = Vec::new();
    for (i, (p, r)) in points.iter().enumerate() {
        let mut part = body.to_vec();
        for (j, (q, s)) in points.iter().enumerate() {
            let n = sub(*q, *p);
            if i != j && length(n) > 1e-9 {
                part = clip(&part, n, 0.5 * (dot(*q, *q) - dot(*p, *p) - s * s + r * r), BROKEN);
                if part.len() < 4 {
                    break;
                }
            }
        }
        if part.len() > 3 && volume(&part).0 > 1e-7 {
            out.push(part);
        }
    }
    out
}

/// A triangle halved across its longest side until none is too long. Whether a side is halved depends on that side alone, so two faces that share it
/// always agree. top: how high the skin is; the relief of the mountain lies on it, so there the triangles are smaller. most: how long a side may be.
fn refine(t: [V3; 3], top: f64, most: f64, out: &mut Vec<[V3; 3]>) {
    let over = |a: V3, b: V3| length(sub(a, b)) / if a[1].min(b[1]) > top - 1e-6 { most.min(0.055) } else { most };
    let sides = [over(t[0], t[1]), over(t[1], t[2]), over(t[2], t[0])];
    let k = (0..3).max_by(|a, b| sides[*a].total_cmp(&sides[*b])).unwrap();
    if sides[k] <= 1.0 {
        return out.push(t);
    }
    let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
    let m = std::array::from_fn(|i| 0.5 * (a[i] + b[i]));
    refine([a, m, c], top, most, out);
    refine([m, b, c], top, most, out);
}

// ------------------------------------------------------------------------------------------------ the summit
/// A plate: cells that go as one until they part.
#[derive(Clone, Default)]
struct Plate {
    /// the edge it turns over (x, z true lengths), and which way it leans out
    hinge: V2,
    way: V2,
    /// seconds after the break begins
    when: f64,
    /// 0 a leaf that the pressure lifts, 1 a piece of the wall that falls
    kind: f64,
    /// how fast it turns, and how fast it is pushed (a part of the wall: how much faster every second)
    turns: f64,
    push: f64,
    /// how much of the rock's depth it has, from the top
    thick: f64,
}

struct Summit {
    /// every cell and two rows of others round them
    site: Vec<V2>,
    strong: Vec<V3>,
    /// which plate a cell belongs to in each break, -1: none
    plate: Vec<[i32; 3]>,
    plates: Vec<Plate>,
    /// how a cell lies about the pressure in each break: its angle from straight down the slope, and how far out it is (1 the edge)
    lies: Vec<[V2; 3]>,
}

const WIDE: usize = ACROSS + 4;
const HIGH: usize = UP + 4;

/// The place of a grid's cell in the summit's lists, two rows of others about it.
fn at(i: i32, j: i32) -> usize {
    ((j + 2) * WIDE as i32 + i + 2) as usize
}

fn inner(k: usize) -> Option<usize> {
    let (i, j) = ((k % WIDE) as i32 - 2, (k / WIDE) as i32 - 2);
    ((0..ACROSS as i32).contains(&i) && (0..UP as i32).contains(&j)).then(|| j as usize * ACROSS + i as usize)
}

impl Summit {
    fn new(seed: f64, rng: &mut Pcg64) -> Summit {
        let salt = 61 + (97.0 * seed).floor() as i32;
        let grid: Vec<[i32; 2]> = (0..WIDE * HIGH).map(|k| [(k % WIDE) as i32 - 2 + FIRST[0], (k / WIDE) as i32 - 2 + FIRST[1]]).collect();
        let site: Vec<V2> = grid
            .iter()
            .map(|c| {
                let h = hash22(c[0] + salt, c[1] + salt);
                [0, 1].map(|k| (f64::from(c[k]) + 0.5 + 0.66 * (h[k] - 0.5)) * CELL)
            })
            .collect();
        let strong: Vec<V3> = site.iter().enumerate().map(|(k, u)| if inner(k).is_some() { strength(*u) } else { [9.0; 3] }).collect();
        let mut s = Summit { lies: vec![[[0.0, 9.0]; 3]; site.len()], plate: vec![[-1; 3]; site.len()], plates: Vec::new(), site, strong };
        for b in 0..3 {
            s.part(b, rng);
        }
        s
    }

    /// The cells of a break, gathered into plates.
    fn part(&mut self, b: usize, rng: &mut Pcg64) {
        let (from, leaves) = (PRESSED[b], [3usize, 4, 6][b]);
        let cells: Vec<usize> = (0..self.site.len()).filter(|k| self.strong[*k][b] < 8.0).collect();
        for &k in &cells {
            let d = [self.site[k][0] - from[0], (self.site[k][1] - from[1]) / OVAL];
            self.lies[k][b] = [d[0].atan2(d[1]), (self.strong[k][b] - b as f64 - 0.02) / 0.96];
        }
        // leaves round the pressure; the first crack is between the first and the last of them
        let bounds: Vec<f64> = (1..leaves).map(|i| (i as f64 + rng.uniform(-0.22, 0.22)) * TAU / leaves as f64).collect();
        let round = |a: f64| a.rem_euclid(TAU);
        let mut groups: Vec<(f64, Vec<usize>)> = vec![(0.0, Vec::new()); leaves];
        let (inside, outside): (Vec<usize>, Vec<usize>) = cells.iter().partition(|k| self.lies[**k][b][1] < 0.62);
        for k in inside {
            let a = round(self.lies[k][b][0]);
            groups[bounds.iter().filter(|x| a > **x).count()].1.push(k);
        }
        // the wall about them comes down in larger parts, from the crack outward, and last of all what is left at its edge, cell by cell
        let parts = [4usize, 6, 9][b];
        let mut wall: Vec<(f64, Vec<usize>)> = vec![(1.0, Vec::new()); parts];
        let mut last = Vec::new();
        for k in outside {
            let [a, e] = self.lies[k][b];
            if e > 0.87 { last.push((2.0, vec![k])) } else { wall[((round(a) / TAU * parts as f64) as usize).min(parts - 1)].1.push(k) }
        }
        groups.extend(wall);
        groups.extend(last);
        for (kind, cells) in groups {
            if cells.is_empty() {
                continue;
            }
            let n = cells.len() as f64;
            let mean = cells.iter().fold([0.0; 2], |m, k| [m[0] + (self.site[*k][0] - from[0]) / n, m[1] + (self.site[*k][1] - from[1]) / OVAL / n]);
            let way = unit([mean[0], 0.0, mean[1] + if length([mean[0], 0.0, mean[1]]) < 0.04 { 0.1 } else { 0.0 }]);
            let way = [way[0], way[2]];
            let reach = cells
                .iter()
                .flat_map(|k| self.outline(*k))
                .map(|u| (u[0] - from[0]) * way[0] + (u[1] - from[1]) / OVAL * way[1])
                .fold(f64::NEG_INFINITY, f64::max);
            let begins =
                cells.iter().flat_map(|k| self.outline(*k)).map(|u| (u[0] - from[0]) * way[0] + (u[1] - from[1]) / OVAL * way[1]).fold(f64::INFINITY, f64::min);
            // how far round from the first crack: those beside it go on the very frame
            let aside = cells.iter().map(|k| self.lies[*k][b][0].abs()).fold(f64::INFINITY, f64::min) / PI;
            let mid = cells.iter().map(|k| self.lies[*k][b][1]).sum::<f64>() / n;
            let first = cells.iter().any(|k| self.beside(*k, b));
            let when = match kind {
                0.0 if first => 0.0,
                0.0 => 0.030 + 0.11 * aside,
                1.0 => 0.26 + 1.7 * ((mid - 0.62) / 0.25).clamp(0.0, 1.0) + 0.9 * aside * rng.uniform(0.4, 1.0),
                _ => 2.6 + 24.0 * rng.uniform(0.0, 1.0).powf(1.7),
            };
            let plate = Plate {
                hinge: [from[0] + way[0] * reach, from[1] / OVAL + way[1] * reach],
                way,
                when,
                kind: kind.min(1.0),
                // the inner edge of a leaf goes about as fast whatever its size: as fast as a stone must that flies one to three kilometres high
                turns: if kind < 0.5 { rng.uniform(0.52, 0.76) * [0.90, 0.95, 1.05][b] / (reach - begins).max(0.30) } else { rng.uniform(0.45, 0.95) },
                push: if kind < 0.5 { rng.uniform(0.18, 0.28) * [0.9, 1.0, 1.1][b] } else { rng.uniform(0.10, 0.18) },
                thick: if kind < 0.5 { LID[b] } else { 9.0 },
            };
            for k in cells {
                self.plate[k][b] = self.plates.len() as i32;
            }
            self.plates.push(plate);
        }
    }

    /// The cells round one.
    fn about(&self, k: usize) -> impl Iterator<Item = usize> + use<> {
        let (i, j) = ((k % WIDE) as i32, (k / WIDE) as i32);
        (-2..=2)
            .flat_map(move |y| (-2..=2).map(move |x| (i + x, j + y)))
            .filter(move |c| *c != (i, j) && (0..WIDE as i32).contains(&c.0) && (0..HIGH as i32).contains(&c.1))
            .map(|(x, y)| y as usize * WIDE + x as usize)
    }

    /// The first crack runs between these two: straight down the slope from where the pressure is, to the edge.
    fn parted(&self, i: usize, j: usize, b: usize) -> bool {
        let ([a, e], [c, f]) = (self.lies[i][b], self.lies[j][b]);
        e < 0.95 && f < 0.95 && (a > 0.0) != (c > 0.0) && a.abs().max(c.abs()) < 0.62 * PI
    }

    fn beside(&self, k: usize, b: usize) -> bool {
        self.about(k).any(|j| self.touches(k, j) && self.parted(k, j, b))
    }

    /// Whether two cells have an edge in common.
    fn touches(&self, i: usize, j: usize) -> bool {
        let n = [self.site[j][0] - self.site[i][0], self.site[j][1] - self.site[i][1]];
        let d = 0.5 * (n[0] * n[0] + n[1] * n[1]);
        self.outline(i).iter().filter(|u| ((u[0] - self.site[i][0]) * n[0] + (u[1] - self.site[i][1]) * n[1] - d).abs() < 1e-9).count() > 1
    }

    /// A cell's corners in the straight plan, counter-clockwise.
    fn outline(&self, k: usize) -> Vec<V2> {
        let s = self.site[k];
        let mut p: Vec<V2> = vec![[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].into_iter().map(|c| [s[0] + c[0], s[1] + c[1]]).collect();
        for j in self.about(k) {
            let n = [self.site[j][0] - s[0], self.site[j][1] - s[1]];
            let m = [s[0] + 0.5 * n[0], s[1] + 0.5 * n[1]];
            let far = |u: &V2| (u[0] - m[0]) * n[0] + (u[1] - m[1]) * n[1];
            let mut q = Vec::with_capacity(p.len() + 1);
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                let (x, y) = (far(&a), far(&b));
                if x <= 0.0 {
                    q.push(a);
                }
                if (x <= 0.0) != (y <= 0.0) {
                    let t = x / (x - y);
                    q.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
                }
            }
            p = q;
        }
        p
    }

    /// How deep the rock is that break b takes at u, about.
    fn deep(&self, k: usize, b: usize) -> f64 {
        let u = self.site[k];
        let f = floors(u);
        let old = (0..b).filter(|c| self.strong[k][*c] < 8.0).map(|c| f[c]).fold(cone(u[0].hypot(u[1])), f64::min);
        (old - f[b]).max(0.05)
    }

    /// The place's cell, and how far the nearest crack is: any, one between two plates of each break, the first of each break.
    fn cracks(&self, q: V2) -> (Option<usize>, f64, V3, V3) {
        let g = [0, 1].map(|k| ((q[k] / CELL).floor() as i32 - FIRST[k]).clamp(-1, [ACROSS, UP][k] as i32));
        let far = |k: usize| (self.site[k][0] - q[0]).hypot(self.site[k][1] - q[1]);
        let near = (-1..=1).flat_map(|y| (-1..=1).map(move |x| at(g[0] + x, g[1] + y)));
        let own = near.min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap();
        let (mut any, mut plate, mut first) = (0.5f64, [0.5f64; 3], [0.5f64; 3]);
        for j in self.about(own) {
            let n = [self.site[j][0] - self.site[own][0], self.site[j][1] - self.site[own][1]];
            let l = n[0].hypot(n[1]);
            let d = ((0.5 * (self.site[own][0] + self.site[j][0]) - q[0]) * n[0] + (0.5 * (self.site[own][1] + self.site[j][1]) - q[1]) * n[1]) / l;
            any = any.min(d);
            for b in 0..3 {
                if self.plate[own][b] != self.plate[j][b] {
                    plate[b] = plate[b].min(d);
                }
                if self.parted(own, j, b) {
                    first[b] = first[b].min(d);
                }
            }
        }
        (inner(own), any, plate, first)
    }
}

/// A block and what it is cut into.
struct Block {
    mid: V3,
    /// as a ball: its radius
    size: f64,
    /// a great stone, the first of its pieces, with chips about it; else it was crushed
    stone: bool,
    pieces: Vec<Vec<Face>>,
}

/// How large a body is, as a ball.
fn ball(volume: f64) -> f64 {
    (0.75 * volume / PI).cbrt()
}

/// Rock breaks into a few parts, some of those once more, and so on: a few large pieces come of it and very many small ones. fine: the larger, the
/// sooner it stops.
fn shatter(body: Vec<Face>, fine: f64, rng: &mut Pcg64, out: &mut Vec<Vec<Face>>) {
    let size = ball(volume(&body).0);
    if rng.uniform(0.0, 1.0) >= ((size / fine - 0.010) / 0.046).clamp(0.0, 1.0).powf(0.8) {
        return out.push(body);
    }
    // (a body too thin to have points in it stays as it is: they would all lie in its middle, and each get the whole of it)
    let mut points: Vec<(V3, f64)> = Vec::new();
    for p in scatter(&body, rng.uniform(2.4, 5.6) as usize, rng) {
        if points.iter().all(|q| length(sub(p, q.0)) > 0.15 * size) {
            points.push((p, size * rng.uniform(0.0, 1.0)));
        }
    }
    let parts = share(&body, &points);
    if parts.len() < 2 {
        return out.push(body);
    }
    for part in parts {
        shatter(part, fine, rng, out);
    }
}

/// A cell's rock, the uppermost `thick` of the `deep` there is, cut into blocks of about `block`. far: the largest of them has a core that holds
/// together all the way to the sea.
fn cut(outline: &[V2], [deep, thick, block]: V3, far: bool, fine: f64, rng: &mut Pcg64) -> Vec<Block> {
    let foot: Vec<V3> = outline.iter().map(|u| [u[0], deep - thick, u[1] / OVAL]).collect();
    let head: Vec<V3> = foot.iter().map(|v| [v[0], deep, v[2]]).collect();
    let mut body = vec![Face { p: foot.iter().rev().copied().collect(), tag: UNDER }, Face { p: head.clone(), tag: SKIN }];
    for i in 0..foot.len() {
        let j = (i + 1) % foot.len();
        body.push(Face { p: vec![foot[i], foot[j], head[j], head[i]], tag: BROKEN });
    }
    let whole = volume(&body).0;
    let n = ((whole / block * rng.uniform(0.6, 1.3)).round() as usize).clamp(1, 8);
    let points: Vec<(V3, f64)> = scatter(&body, n, rng).into_iter().map(|p| (p, rng.uniform(0.0, 0.11))).collect();
    let mut blocks = share(&body, &points);
    blocks.sort_by(|a, b| volume(b).0.total_cmp(&volume(a).0));
    let mut out = Vec::new();
    for (i, b) in blocks.into_iter().enumerate() {
        let (v, mid) = volume(&b);
        // one in nine is a great stone with chips about it, the others were crushed. No two parts are alike
        let far = far && i == 0;
        let stone = far || rng.uniform(0.0, 1.0) < 0.11;
        let mut pieces = Vec::new();
        if stone {
            // chips all about it, some near and some far: so it is no ball
            let core = if far { rng.uniform(0.036, 0.050) } else { (ball(v) * rng.uniform(0.42, 0.66)).min(0.064) };
            let long = [rng.uniform(0.75, 1.0), rng.uniform(0.85, 1.35), rng.uniform(1.0, 1.7)];
            let mut about: Vec<V3> = Vec::new();
            for _ in 0..11 {
                let way = |rng: &mut Pcg64| unit(std::array::from_fn(|_| rng.normal(0.0, 1.0)));
                let far = |p: &V3| about.iter().map(|q| length(sub(unit(*p), unit(*q)))).fold(f64::INFINITY, f64::min);
                let d = (0..5).map(|_| way(rng)).max_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
                let out = 2.0 * core * rng.uniform(0.72, 1.22);
                about.push(std::array::from_fn(|i| d[i] * long[i] * out));
            }
            let points: Vec<(V3, f64)> = std::iter::once((mid, 0.0)).chain(about.into_iter().map(|p| (std::array::from_fn(|i| mid[i] + p[i]), 0.0))).collect();
            let mut parts = share(&b, &points).into_iter();
            pieces.extend(parts.next());
            for chip in parts {
                shatter(chip, fine, rng, &mut pieces);
            }
        } else {
            shatter(b.clone(), fine, rng, &mut pieces);
        }
        if pieces.is_empty() {
            pieces.push(b);
        }
        out.push(Block { mid, size: ball(v), stone, pieces });
    }
    out
}

/// Everything a break is cut into, for one seed.
struct Broken {
    summit: Summit,
    bend: Bend,
    /// the break and the cell each belongs to, how deep the rock is there, how far it flies (0: it does not), what it is
    blocks: Vec<(usize, usize, f64, usize, Block)>,
}

fn broken(seed: f64) -> Broken {
    let mut rng = Pcg64::new((seed * 9973.0).round() as u128 + 29);
    let bend = Bend::new(&mut rng);
    let summit = Summit::new(seed, &mut rng);
    // the ones that go as far as the sea: out of the leaves, on our side, spread over them. Only what the blast is under is thrown so far: out of
    // the wall, which comes down a second or two later, one shot up by itself with nothing that threw it
    let far: Vec<Vec<usize>> = (0..3)
        .map(|b| {
            let mut near: Vec<(f64, usize)> = (0..summit.site.len())
                .filter(|k| summit.plate[*k][b] >= 0 && summit.plates[summit.plate[*k][b] as usize].kind < 0.5)
                .map(|k| {
                    // (those behind or with little rock only where a small break has no others)
                    let poor = f64::from(summit.lies[k][b][0].abs() > 0.60 * PI) + 2.0 * f64::from(summit.deep(k, b) < 0.18);
                    (hash22(k as i32, 7 * b as i32 + (97.0 * seed) as i32)[0] + 0.8 * (summit.lies[k][b][1] - 0.45).abs() + 9.0 * poor, k)
                })
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            near.iter().take(FAR[b]).map(|c| c.1).collect()
        })
        .collect();
    let cells: Vec<(usize, usize)> = (0..3).flat_map(|b| (0..summit.site.len()).map(move |k| (b, k))).filter(|(b, k)| summit.plate[*k][*b] >= 0).collect();
    let keep = u128::from(rng.next_u64());
    let mut blocks = Vec::new();
    for (b, room) in SHARE.into_iter().enumerate() {
        // as fine as there is room for: a few tries, each a guess from the last one
        let (mut fine, mut best) = (1.5f64, None::<(f64, Vec<_>)>);
        let (mut too_fine, mut fits) = (0.0f64, f64::INFINITY);
        for k in 0..40 {
            let mine: Vec<_> = cells
                .par_iter()
                .filter(|c| c.0 == b)
                .flat_map_iter(|&(b, k)| {
                    let mut rng = Pcg64::new(keep + (b * summit.site.len() + k) as u128);
                    let (deep, plate) = (summit.deep(k, b), &summit.plates[summit.plate[k][b] as usize]);
                    let goes = far[b].iter().position(|c| *c == k).map_or(0, |i| 1 + i + FAR[..b].iter().sum::<usize>());
                    let all = cut(&summit.outline(k), [deep, plate.thick.min(deep), BLOCK[b][usize::from(plate.kind > 0.5)]], goes > 0, fine, &mut rng);
                    all.into_iter().enumerate().map(move |(i, block)| (b, k, deep, if i == 0 { goes } else { 0 }, block))
                })
                .collect();
            let full = mine.iter().map(|b| b.4.pieces.len()).sum::<usize>() as f64 / room as f64;
            if full <= 1.0 {
                fits = fits.min(fine);
                if best.as_ref().is_none_or(|b| full > b.0) {
                    best = Some((full, mine));
                }
            } else {
                too_fine = too_fine.max(fine);
            }
            if best.as_ref().is_some_and(|b| b.0 > 0.88 || k > 8) {
                break;
            }
            // between one that was too fine and one that was not, else as the count says
            fine = if too_fine > 0.0 && fits < f64::INFINITY { (too_fine * fits).sqrt() } else { fine * (full / 0.95).powf(0.36) };
        }
        let (_, mine) = best.expect("a break cut so coarsely that its pieces have room");
        blocks.extend(mine);
    }
    assert!(blocks.len() <= BLOCKS, "the summit has too many blocks");
    Broken { summit, bend, blocks }
}

/// A corner: where it is (u, and how far from the new ground up to the old), which piece, what its face is.
pub fn geometry(seed: f64) -> Geometry {
    let Broken { summit, bend, blocks } = broken(seed);
    let mut table = vec![0f32; 4 * WIDTH * (AT_CRACK + 3 * HALF)];
    let mut put = |row: usize, k: usize, v: [f64; 4]| {
        let at = 4 * (WIDTH * row + k);
        table[at..at + 4].copy_from_slice(&v.map(|x| x as f32));
    };
    for n in 0..FAR.iter().sum() {
        put(0, AT_FAR + n, [-1.0, 0.0, 0.0, 0.0]);
    }
    for k in 0..summit.site.len() {
        if let Some(g) = inner(k) {
            let (u, s) = (summit.site[k], summit.strong[k]);
            put(0, g, [u[0], u[1], 0.0, 0.0]);
            put(1, g, [s[0], s[1], s[2], 0.0]);
            let when = summit.plate[k].map(|p| if p < 0 { 0.0 } else { summit.plates[p as usize].when });
            put(2, g, [when[0], when[1], when[2], 0.0]);
        }
    }
    assert!(summit.plates.len() <= PLATES);
    for (i, p) in summit.plates.iter().enumerate() {
        put(AT_PLATE, i, [p.hinge[0], p.hinge[1], p.way[0], p.way[1]]);
        put(AT_PLATE + 1, i, [p.when, p.kind, p.turns, p.push]);
        put(AT_PLATE, PLATES + i, [p.thick, 0.0, 0.0, 0.0]);
    }
    let mut rng = Pcg64::new((seed * 9973.0).round() as u128 + 31);
    let mut parts = Vec::new();
    let mut n = 0;
    for (i, (b, k, deep, far, block)) in blocks.iter().enumerate() {
        let plate = &summit.plates[summit.plate[*k][*b] as usize];
        let (m, from) = (block.mid, PRESSED[*b]);
        let out_ = ((m[0] - from[0]).hypot(m[2] - from[1] / OVAL) / 0.9).min(1.0);
        // the leaves part from the inside outward; the wall holds together until it has leaned over
        let parts_at = if plate.kind < 0.5 { 0.07 + 0.15 * out_ + 0.09 * rng.uniform(0.0, 1.0) } else { 0.40 + 0.90 * rng.uniform(0.0, 1.0) };
        let kind = if *far > 0 { 1 + far } else { usize::from(block.stone) };
        let mid = bend.at([m[0], m[2] * OVAL]);
        put(AT_BLOCK, i, [mid[0], mid[1], m[1] / deep, f64::from(summit.plate[*k][*b])]);
        put(AT_BLOCK + 1, i, [parts_at, kind as f64, block.size, (inner(*k).unwrap() + CELLS * b) as f64]);
        for (j, piece) in block.pieces.iter().enumerate() {
            let (v, m) = volume(piece);
            let mid = bend.at([m[0], m[2] * OVAL]);
            put(AT_PIECE + n / WIDTH, n % WIDTH, [mid[0], mid[1], m[1] / deep, i as f64]);
            put(AT_SIZE + n / WIDTH, n % WIDTH, [ball(v), *deep, j as f64, rng.uniform(0.0, 1.0)]);
            if *far > 0 && j == 0 {
                put(0, AT_FAR + far - 1, [n as f64, 0.0, 0.0, 0.0]); // the heart of a stone that flies as far as the sea
            }
            parts.push((n, *deep, SIDE[usize::from(j == 0 && kind > 0)], piece));
            n += 1;
        }
    }
    for b in 0..3 {
        let mut n = 0;
        let mut some: Vec<(f64, usize)> = Vec::new();
        for (at, k, _, far, block) in &blocks {
            if *at == b && summit.plates[summit.plate[*k][b] as usize].kind < 0.5 {
                let first = ball(volume(&block.pieces[0]).0);
                some.push((
                    if *far > 0 {
                        9.0
                    } else if block.stone {
                        1.0
                    } else {
                        0.0
                    } + first,
                    n,
                ));
            }
            n += block.pieces.len();
        }
        some.sort_by(|a, b| b.0.total_cmp(&a.0));
        for i in 0..TRAILS {
            put(0, AT_TRAIL + 32 * b + i, [some.get(i).map_or(-1.0, |s| s.1 as f64), 0.0, 0.0, 0.0]);
        }
    }
    for k in n..PIECES {
        put(AT_PIECE + k / WIDTH, k % WIDTH, [0.0, 0.0, 0.0, -1.0]);
    }
    // where the fire comes out: along the cracks between the plates, the first one before all. When each opens, and how strong its rock is (10 more: it is
    // the first crack)
    for b in 0..3 {
        let mut along = Vec::new();
        for k in (0..summit.site.len()).filter(|k| summit.plate[*k][b] >= 0) {
            let p = summit.outline(k);
            for j in summit.about(k).filter(|j| *j > k && summit.plate[*j][b] >= 0 && summit.plate[*j][b] != summit.plate[k][b] && summit.touches(k, *j)) {
                let n = [summit.site[j][0] - summit.site[k][0], summit.site[j][1] - summit.site[k][1]];
                let d = 0.5 * (n[0] * n[0] + n[1] * n[1]);
                let ends: Vec<V2> =
                    p.iter().filter(|u| ((u[0] - summit.site[k][0]) * n[0] + (u[1] - summit.site[k][1]) * n[1] - d).abs() < 1e-9).copied().collect();
                let when = |c: usize| summit.plates[summit.plate[c][b] as usize].when;
                let opens = if when(k) <= when(j) { k } else { j };
                let (when, strong) = (when(opens), summit.strong[opens][b]);
                let first = summit.parted(k, j, b);
                let long = (ends[1][0] - ends[0][0]).hypot(ends[1][1] - ends[0][1]);
                along.push((
                    ends[0],
                    ends[1],
                    when,
                    strong + if first { 10.0 } else { 0.0 },
                    long * if first {
                        3.5
                    } else if when < 0.2 {
                        1.0
                    } else {
                        0.35
                    },
                ));
            }
        }
        let all: f64 = along.iter().map(|a| a.4).sum();
        for i in 0..FAULTS {
            let (mut x, mut k) = ((i as f64 + rng.uniform(0.0, 1.0)) / FAULTS as f64 * all, 0);
            while k + 1 < along.len() && x > along[k].4 {
                x -= along[k].4;
                k += 1;
            }
            let i = b * FAULTS + i;
            let Some((p, q, when, strong, share)) = along.get(k) else { continue };
            let t = (x / share).clamp(0.0, 1.0);
            let u = bend.at([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
            put(AT_FAULT + i / WIDTH, i % WIDTH, [u[0], u[1], *when, *strong]);
        }
    }
    // the picture of the cracks, laid out as the map of the ground is
    let cells: Vec<[[f64; 4]; 3]> = (0..WIDTH * HALF)
        .into_par_iter()
        .map(|k| {
            let (x, y) = (k % WIDTH, k / WIDTH);
            let c = [x % MAP[0], if x < MAP[0] { y } else { y + HALF - 1 }];
            let q = bend.back([0, 1].map(|i| LOW[i] + (c[i] as f64 + 0.5) / MAP[i] as f64 * SIZE[i]));
            let (own, any, plate, first) = summit.cracks(q);
            [[own.map_or(-1.0, |g| g as f64), any, q[0], q[1]], [plate[0], plate[1], plate[2], 0.0], [first[0], first[1], first[2], 0.0]]
        })
        .collect();
    for (k, c) in cells.iter().enumerate() {
        for (i, v) in c.iter().enumerate() {
            put(AT_CRACK + i * HALF + k / WIDTH, k % WIDTH, *v);
        }
    }
    let mut vertices: Vec<f32> = parts
        .par_iter()
        .flat_map_iter(|(n, deep, side, piece)| {
            let mut out = Vec::new();
            for t in triangles(piece, *deep, *side) {
                for v in t.0 {
                    let c = corner(&bend, v, *deep);
                    out.extend([c[0] as f32, c[1] as f32, c[2] as f32, *n as f32, f32::from(t.1), 0.0, 0.0, 0.0]);
                    out.extend([0.0; (VERTEX - 2) * 4]);
                }
            }
            out
        })
        .collect();
    clots(&mut vertices);
    Geometry { vertices, table, width: WIDTH }
}

/// The clots' tubes (LAVA), the large ones first.
fn clots(out: &mut Vec<f32>) {
    for (n, k) in (0..GREAT + SMALL).flat_map(|n| (0..if n < GREAT { BEADS } else { PAIR }).map(move |k| (n, k))) {
        let [rings, round] = TUBE[usize::from(n >= GREAT)];
        for (i, j) in (0..rings).flat_map(|i| (0..round).map(move |j| (i, j))) {
            for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] {
                out.extend([(i + a) as f32 / rings as f32, (j + b) as f32 / round as f32, k as f32, n as f32, f32::from(LAVA), 0.0, 0.0, 0.0]);
                out.extend([0.0; (VERTEX - 2) * 4]);
            }
        }
    }
}

/// How long a side of a triangle may be: on rubble as it comes; on a great stone, which the eye follows and which may come near, short, so that its
/// broken faces are rough and its outline is no polygon.
const SIDE: [f64; 2] = [0.110, 0.020];

/// A piece's faces as triangles, with their tags.
fn triangles(piece: &[Face], deep: f64, most: f64) -> Vec<([V3; 3], u8)> {
    let mut out = Vec::new();
    for f in piece {
        let mut t = Vec::new();
        for k in 1..f.p.len() - 1 {
            refine([f.p[0], f.p[k], f.p[k + 1]], deep, most, &mut t);
        }
        out.extend(t.into_iter().map(|t| (t, f.tag)));
    }
    out
}

/// Where a corner of the straight plan is in the mountain: u, and how far up its rock. On the skin the cracks are where the map has them; below it they
/// are rougher.
fn corner(bend: &Bend, v: V3, deep: f64) -> V3 {
    let s = (v[1] / deep).clamp(0.0, 1.0);
    let k = 1.0 - ((s - 0.75) / 0.25).max(0.0).powi(2);
    let r = bend.rough(v);
    let u = bend.at([v[0] + k * r[0], (v[2] + k * r[2]) * OVAL]);
    [u[0], u[1], (s + 4.0 * s * (1.0 - s) * r[1] / deep).clamp(0.0, 1.0)]
}

/// Nothing: what a song has broken is in the look's simulation.
pub fn timeline(f: &Features, _kicks: &[f32]) -> Vec<State> {
    vec![[[0.0; 4]; ROWS]; f.n]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    const SEEDS: [f64; 4] = [0.0, 0.37, 0.62, 0.991];

    #[test]
    fn the_pieces_are_exactly_what_a_break_takes() {
        for seed in SEEDS {
            let all = broken(seed);
            for b in 0..3 {
                for k in 0..all.summit.site.len() {
                    let mine: Vec<_> = all.blocks.iter().filter(|c| (c.0, c.1) == (b, k)).collect();
                    let goes = all.summit.strong[k][b] < 8.0;
                    assert_eq!(!mine.is_empty(), goes, "seed {seed}: a cell that breaks has rock and no other has");
                    if goes {
                        let p = all.summit.outline(k);
                        let area = 0.5 * (0..p.len()).map(|i| p[i][0] * p[(i + 1) % p.len()][1] - p[(i + 1) % p.len()][0] * p[i][1]).sum::<f64>();
                        let thick = all.summit.plates[all.summit.plate[k][b] as usize].thick.min(mine[0].2);
                        let (has, wants) = (mine.iter().flat_map(|c| &c.4.pieces).map(|p| volume(p).0).sum::<f64>(), area / OVAL * thick);
                        assert!((has / wants - 1.0).abs() < 1e-3, "seed {seed}, break {b}: {has} of {wants}");
                    }
                }
            }
            let n: usize = all.blocks.iter().map(|b| b.4.pieces.len()).sum();
            println!("seed {seed}: {} plates, {} blocks, {n} pieces", all.summit.plates.len(), all.blocks.len());
            assert!(n > 1200, "seed {seed}: only {n} pieces");
        }
    }

    /// Rubble has all sizes, in every break: few large pieces and very many small ones, about as many as there is room for. (All of one size they look like
    /// a cloud of chips; the first cuts were so.)
    #[test]
    fn rubble_has_all_sizes() {
        for seed in SEEDS {
            let all = broken(seed);
            for (b, room) in SHARE.into_iter().enumerate() {
                let mut r: Vec<f64> = all.blocks.iter().filter(|c| c.0 == b).flat_map(|c| &c.4.pieces).map(|p| ball(volume(p).0)).collect();
                r.sort_by(f64::total_cmp);
                let at = |k: f64| r[((r.len() - 1) as f64 * k) as usize];
                let (small, middle, large) = (at(0.05), at(0.5), at(0.95));
                println!("seed {seed}, break {b}: {} pieces, radius {small:.4}, {middle:.4}, {large:.4}, at most {:.4}", r.len(), at(1.0));
                assert!(r.len() <= room && r.len() * 10 > room * 7, "seed {seed}, break {b}: {} pieces of {room}", r.len());
                assert!(large > 1.8 * middle && middle > 1.6 * small, "seed {seed}, break {b}: {small:.4}, {middle:.4}, {large:.4}");
            }
        }
    }

    /// Each edge of a piece belongs to two of its triangles, once each way round or not: nothing gapes.
    #[test]
    fn every_piece_is_closed() {
        let all = broken(0.37);
        let mut open = 0;
        for (_, _, deep, _, block) in &all.blocks {
            for (j, piece) in block.pieces.iter().enumerate() {
                let mut edges = HashMap::<_, usize>::new();
                let key = |v: V3| v.map(|x| (x * 1e6).round() as i64);
                for (t, _) in triangles(piece, *deep, SIDE[usize::from(j == 0 && block.stone)]) {
                    for k in 0..3 {
                        let (a, b) = (key(t[k]), key(t[(k + 1) % 3]));
                        *edges.entry(if a < b { (a, b) } else { (b, a) }).or_default() += 1;
                    }
                }
                open += usize::from(edges.iter().any(|(k, n)| k.0 != k.1 && n % 2 == 1));
            }
        }
        assert_eq!(open, 0, "pieces that gape");
    }

    /// Whatever the seed: the numbers have room for everything, and stones of every break fly as far as the sea, as many as the shader counts or one or two fewer
    /// (a small break has few leaves), none of them a hill or a pebble, and all of them leave with the blast.
    #[test]
    fn some_stones_fly_as_far_as_the_sea() {
        for k in 0..16 {
            let all = broken(k as f64 / 16.0);
            let far: Vec<_> = all.blocks.iter().filter(|b| b.3 > 0).map(|b| (b.3, ball(volume(&b.4.pieces[0]).0))).collect();
            let of = |b: usize| all.blocks.iter().filter(|c| c.0 == b && c.3 > 0).count();
            assert!((0..3).all(|b| (2..=FAR[b]).contains(&of(b))), "seed {k}/16: {}, {} and {} stones", of(0), of(1), of(2));
            assert!((1..=FAR.iter().sum::<usize>()).map(|n| far.iter().filter(|f| f.0 == n).count()).all(|n| n < 2), "seed {k}/16: one number twice");
            assert!(far.iter().all(|f| (0.02..0.09).contains(&f.1)), "seed {k}/16: {far:?}");
            for (b, c, ..) in all.blocks.iter().filter(|b| b.3 > 0) {
                let plate = &all.summit.plates[all.summit.plate[*c][*b] as usize];
                assert!(plate.kind < 0.5 && plate.when < 0.2, "seed {k}/16, break {b}: a stone for the sea leaves {:.2} s after the blast", plate.when);
            }
            assert!(all.summit.plates.len() <= PLATES);
        }
    }

    #[test]
    fn a_break_begins_with_the_leaves_beside_its_first_crack() {
        for seed in SEEDS {
            let s = broken(seed).summit;
            for b in 0..3 {
                let cells: Vec<usize> = (0..s.site.len()).filter(|k| s.plate[*k][b] >= 0).collect();
                let when = |k: &usize| s.plates[s.plate[*k][b] as usize].when;
                let first = cells.iter().filter(|k| when(k) == 0.0).count();
                assert!(first >= 1 && first < cells.len(), "seed {seed}, break {b}: {first} of {} cells go at once", cells.len());
                assert!(cells.iter().any(|k| (0.2..3.5).contains(&when(k))), "seed {seed}, break {b}: no wall comes down after it");
            }
        }
    }

    #[test]
    fn the_picture_of_the_cracks_is_the_plan_s() {
        let (g, all) = (geometry(0.37), broken(0.37));
        assert_eq!(g.vertices.len() % (12 * VERTEX), 0);
        println!("{} triangles, table {} rows", g.vertices.len() / (12 * VERTEX), g.table.len() / (4 * WIDTH));
        // where a cell's site has gone the picture says that cell, and no crack is near
        for k in (0..all.summit.site.len()).filter(|k| all.summit.plate[*k][2] >= 0) {
            let u = all.bend.at(all.summit.site[k]);
            let c = [0, 1].map(|i| ((u[i] - LOW[i]) / SIZE[i] * MAP[i] as f64) as usize);
            let (x, y) = if c[1] < HALF { (c[0], c[1]) } else { (c[0] + MAP[0], c[1] - (HALF - 1)) };
            let at = 4 * (WIDTH * (AT_CRACK + y) + x);
            assert_eq!(g.table[at] as usize, inner(k).unwrap());
            assert!(g.table[at + 1] > 0.02);
        }
        for p in [[0.3, 0.8], [-1.1, 1.9], [0.0, 0.0]] {
            let q = all.bend.back(p);
            let r = all.bend.at(q);
            assert!((r[0] - p[0]).hypot(r[1] - p[1]) < 1e-3, "the way back from {p:?} ends at {r:?}");
        }
    }

    /// Numbers that the shader has too. A piece that only one of the two knows of would hang in the air or never fly.
    #[test]
    fn the_shader_has_the_same_measures() {
        let src = include_str!("../../../shaders/scenes/volcano.glsl");
        let whole = [
            ("CELLS", CELLS),
            ("ACROSS", ACROSS),
            ("PIECES", PIECES),
            ("AT_PLATE", AT_PLATE),
            ("AT_BLOCK", AT_BLOCK),
            ("AT_FAULT", AT_FAULT),
            ("AT_PIECE", AT_PIECE),
            ("AT_SIZE", AT_SIZE),
            ("AT_CRACK", AT_CRACK),
            ("FAULTS", FAULTS),
            ("HALF", HALF),
            ("FAR_ONES", FAR.iter().sum()),
            ("AT_TRAIL", AT_TRAIL),
            ("TRAILS", TRAILS),
            ("GREAT", GREAT),
            ("SMALL", SMALL),
            ("BEADS", BEADS),
            ("PAIR", PAIR),
        ];
        for (name, n) in whole {
            assert!(src.contains(&format!("{name} = {n}")), "volcano.glsl must say {name} = {n}");
        }
        assert!(src.contains("LOW_U = vec2(-2.5, -1.4), SIZE_U = vec2(4.0, 5.1), CELLS_U = vec2(256.0, 231.0)"));
    }
}
