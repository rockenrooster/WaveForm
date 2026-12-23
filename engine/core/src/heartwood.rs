//! Heartwood's tree (shaders/scenes/heartwood.glsl): its wood and its blossoms as solid things, made once a seed, and what the song does
//! to it, worked out once a song. The idea, a tree of light that a song grows out of its cover, each blossom a note that was played, is
//! jaserand-1985's (their fork of WaveForm); this tree is ours.
//!
//! Its boughs are not drawn but grown (reach): the crown is filled with points that want light, and the wood reaches for them step by
//! step from a trunk and a few limbs, forks where they pull it two ways, and leaves off where none is left. Wood is as thick as all the
//! twigs it carries (da Vinci's rule). The roots are grown the same way, down into the water.
//!
//! The world: the water's surface is y = 0, the cover floats on it at the middle, z comes toward us. 1 is half the picture's height.

use crate::analysis::project::Features;
use crate::growth::Growth;
use crate::motion::smooth;
use crate::rng::Pcg64;
use crate::solid::{Geometry, ROWS, State, VERTEX};

type V3 = [f64; 3];

/// The cover's radius at rest, how high its middle floats and how near it is; the shader's own.
pub const SEED: f64 = 0.215;
pub const FLOATS: f64 = 0.165;
pub const NEAR: f64 = 0.16;
/// What is above this grows in size with the song, from here: the cover's upper rim, where the trunk comes out behind it.
pub const PIVOT: f64 = 0.33;
/// The blossoms there are in the end, and those that are only ever in the air. Five petals each, PETAL triangles a petal.
pub const BLOSSOMS: usize = 5200;
pub const LOOSE: usize = 2600;
const PETAL: usize = 4;
/// u_table: PATHS ways from the seed to a twig's end, WIDTH places on each; then the blossoms, two texels each.
pub const WIDTH: usize = 64;
pub const PATHS: usize = 192;

/// What a vertex belongs to (a_1.w).
const WOOD: f64 = 0.0;
const BLOSSOM: f64 = 1.0;
const PETALS: f64 = 2.0;
const ROOT: f64 = 3.0;

fn add(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] + b[i])
}

fn sub(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] - b[i])
}

fn mul(a: V3, k: f64) -> V3 {
    a.map(|v| v * k)
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(a: V3) -> V3 {
    mul(a, 1.0 / dot(a, a).sqrt().max(1e-9))
}

fn mix(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}

/// A point of the curve through `c` (Catmull-Rom), k 0..1 from its first to its last.
fn curve(c: &[V3], k: f64) -> V3 {
    let x = k.clamp(0.0, 1.0) * (c.len() - 1) as f64;
    let i = (x as usize).min(c.len() - 2);
    let (t, p) = (x - i as f64, |j: isize| c[(i as isize + j).clamp(0, c.len() as isize - 1) as usize]);
    let (a, b, d, e) = (p(-1), p(0), p(1), p(2));
    std::array::from_fn(|n| {
        0.5 * (2.0 * b[n] + (d[n] - a[n]) * t + (2.0 * a[n] - 5.0 * b[n] + 4.0 * d[n] - e[n]) * t * t + (3.0 * b[n] - a[n] - 3.0 * d[n] + e[n]) * t * t * t)
    })
}

/// Wood as a list of joints, each after the one it grew from.
#[derive(Default)]
struct Wood {
    at: Vec<V3>,
    from: Vec<usize>,
    /// how thick it is there, and how far from the seed along the wood
    thick: Vec<f64>,
    along: Vec<f64>,
    /// the joint it goes on to; the others that grew from it are forks
    on: Vec<Option<usize>>,
}

impl Wood {
    fn joint(&mut self, at: V3, from: usize) -> usize {
        self.at.push(at);
        self.from.push(from);
        self.at.len() - 1
    }

    /// A limb of `n` joints through `c`, from joint `from` on.
    fn limb(&mut self, c: &[V3], n: usize, from: usize) -> usize {
        (1..=n).fold(from, |last, k| self.joint(curve(c, k as f64 / n as f64), last))
    }

    /// Grow toward the points of `light`, STEP at a time: each pulls the joint nearest to it, and is gone when wood has come near.
    /// bent: where it would rather go. may(joint): of those there are now, whether it may fork.
    fn reach_from(&mut self, light: &[V3], step: f64, sees: f64, near: f64, bent: V3, may: &dyn Fn(usize) -> bool) {
        let far = |a: V3, b: V3| dot(sub(a, b), sub(a, b));
        let closest = |p: V3, joints: &[V3], base: usize, had: (f64, usize)| {
            joints.iter().enumerate().fold(had, |best, (i, q)| if far(p, *q) < best.0 { (far(p, *q), base + i) } else { best })
        };
        let from: Vec<(usize, V3)> = (0..self.at.len()).filter(|&i| may(i)).map(|i| (i, self.at[i])).collect();
        let nearest = |p: V3| from.iter().fold((f64::MAX, 0), |best, (i, q)| if far(p, *q) < best.0 { (far(p, *q), *i) } else { best });
        let mut open: Vec<(V3, (f64, usize))> = light.iter().map(|&p| (p, nearest(p))).collect();
        for _ in 0..260 {
            open.retain(|(_, best)| best.0 > near * near);
            let mut pull: std::collections::BTreeMap<usize, V3> = std::collections::BTreeMap::new();
            for (p, (d, joint)) in open.iter().filter(|(_, best)| best.0 < sees * sees) {
                let to = pull.entry(*joint).or_insert([0.0; 3]);
                *to = add(*to, mul(sub(*p, self.at[*joint]), 1.0 / d.sqrt()));
            }
            let had = self.at.len();
            for (joint, to) in pull {
                let on = add(self.at[joint], mul(unit(add(unit(to), bent)), step));
                // Two points that pull a joint two ways for ever would have it grow the same twig again and again.
                if !self.from.iter().enumerate().skip(joint + 1).any(|(i, &f)| f == joint && far(self.at[i], on) < 0.09 * step * step) {
                    self.joint(on, joint);
                }
            }
            if self.at.len() == had {
                break;
            }
            for (p, best) in &mut open {
                *best = closest(*p, &self.at[had..], had, *best);
            }
        }
    }

    /// Straightens what growing step by step left crooked, but not the limbs that were laid (`first` on).
    fn settle(&mut self, first: usize, times: usize) {
        for _ in 0..times {
            let mut next: Vec<(V3, f64)> = vec![([0.0; 3], 0.0); self.at.len()];
            for i in 1..self.at.len() {
                let sum = &mut next[self.from[i]];
                *sum = (add(sum.0, self.at[i]), sum.1 + 1.0);
            }
            let was = self.at.clone();
            for i in first..was.len() {
                let after = if next[i].1 > 0.0 { mul(next[i].0, 1.0 / next[i].1) } else { continue };
                self.at[i] = add(mul(was[i], 0.4), mul(add(was[self.from[i]], after), 0.3));
            }
        }
    }

    /// tip: how thick a twig is where it ends. power: 2, wood is as thick as all it carries; more, and the trunk is thinner than that.
    fn measure(&mut self, tip: f64, power: f64) {
        let n = self.at.len();
        let mut all = vec![0.0f64; n];
        (self.on, self.along) = (vec![None; n], vec![0.0; n]);
        for i in (1..n).rev() {
            if all[i] == 0.0 {
                all[i] = tip.powf(power);
            }
            let f = self.from[i];
            if self.on[f].is_none_or(|j| all[j] < all[i]) {
                self.on[f] = Some(i);
            }
            all[f] += all[i];
        }
        self.thick = all.iter().map(|v| v.powf(1.0 / power)).collect();
        for i in 1..n {
            let step = sub(self.at[i], self.at[self.from[i]]);
            self.along[i] = self.along[self.from[i]] + dot(step, step).sqrt();
        }
    }

    fn longest(&self) -> f64 {
        self.along.iter().copied().fold(1e-6, f64::max)
    }

    /// The runs of joints without a fork, each with the joint it left the wood at.
    fn runs(&self) -> Vec<Vec<usize>> {
        let mut out = Vec::new();
        for i in 0..self.at.len() {
            if i == 0 || self.on[self.from[i]] != Some(i) {
                let mut run = if i == 0 { vec![] } else { vec![self.from[i]] };
                run.extend(std::iter::successors(Some(i), |&j| self.on[j]));
                if run.len() > 1 {
                    out.push(run);
                }
            }
        }
        out
    }
}

/// A point in a ball, thinner at its middle.
fn somewhere(rng: &mut Pcg64, least: f64) -> V3 {
    loop {
        let p: V3 = std::array::from_fn(|_| rng.uniform(-1.0, 1.0));
        if (least..1.0).contains(&dot(p, p).sqrt()) {
            return p;
        }
    }
}

/// The trunk, its limbs and the crown they grew. Joint 0 is under the seed.
fn crown(rng: &mut Pcg64) -> Wood {
    let mut w = Wood::default();
    w.joint([0.0, 0.10, -0.10], 0);
    let (lean, bow) = (rng.uniform(-0.06, 0.06), if rng.uniform(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 });
    let trunk = [
        [0.0, 0.10, -0.10],
        [0.010 * bow, 0.25, -0.10],
        [0.040 * bow, 0.40, -0.085],
        [0.010 * bow + 0.4 * lean, 0.54, -0.06],
        [-0.060 * bow + 0.8 * lean, 0.68, -0.035],
        [-0.020 * bow + lean, 0.83, -0.02],
        [0.050 * bow + 1.2 * lean, 0.98, 0.0],
    ];
    let height = 26;
    w.limb(&trunk, height, 0);
    // The limbs leave it one after another, each a good third of a turn on from the last, the low ones longest and flattest: out first,
    // level, and up again at their ends, and never straight.
    let (count, turn) = (7, rng.uniform(0.0, 1.0));
    for k in 0..count {
        let up = k as f64 / (count - 1) as f64;
        let from = 1 + ((0.52 + 0.40 * up) * (height - 1) as f64) as usize;
        let a = std::f64::consts::TAU * (turn + 0.381966 * k as f64 + rng.uniform(-0.03, 0.03));
        // Wider than it is deep: seen from any side it fills the picture, but most of it lies across.
        let (out, side) = ([a.cos(), 0.0, 0.78 * a.sin()], [-a.sin(), 0.0, a.cos()]);
        let (long, rise) = (mix(0.90, 0.46, up) * rng.uniform(0.92, 1.08), mix(0.06, 0.34, up));
        let s = |x: f64, y: f64, z: f64| add(w.at[from], add(add(mul(out, long * x), [0.0, long * y, 0.0]), mul(side, long * z)));
        let bend = 0.16 * if k % 2 == 0 { 1.0 } else { -1.0 };
        let c = [
            s(0.0, 0.0, 0.0),
            s(0.20, 0.17 + 0.5 * rise, 0.3 * bend),
            s(0.45, 0.19 + 0.9 * rise, bend),
            s(0.72, 0.13 + 1.2 * rise, 0.2 * bend),
            s(1.0, 0.22 + 1.5 * rise, -0.7 * bend),
        ];
        w.limb(&c, (long / 0.030) as usize, from);
    }
    let laid = w.at.len();
    // The light it reaches for: a wide low dome, hollow underneath, in clumps with air between them.
    let clumps: Vec<(V3, f64)> = (0..92)
        .map(|_| {
            let p = somewhere(rng, 0.45);
            let at = [1.30 * p[0] + lean, 0.95 + 0.36 * p[1].max(-0.45) - 0.24 * (p[0] * p[0] + 0.7 * p[2] * p[2]), 0.95 * p[2]];
            (at, rng.uniform(0.09, 0.17))
        })
        .collect();
    let light: Vec<V3> = (0..3300)
        .map(|i| {
            let (at, wide) = clumps[i % clumps.len()];
            let p = somewhere(rng, 0.0);
            add(at, [wide * p[0], 0.55 * wide * p[1], wide * p[2]])
        })
        .filter(|p| p[1] > 0.52)
        .collect();
    w.reach_from(&light, 0.021, 0.45, 0.034, [0.0, 0.08, 0.0], &|i| i > height * 3 / 5);
    w.settle(laid, 2);
    w.measure(0.00180, 1.88);
    w
}

/// The roots: a wreath of them, wound round the cover's rim from the trunk down on both sides, and what grows from them in the water.
fn roots(rng: &mut Pcg64) -> Wood {
    let mut w = Wood::default();
    w.joint([0.0, PIVOT + 0.20, -0.085], 0);
    let mut ends = Vec::new();
    for k in 0..18 {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        // In front of the rim, on it and behind it; each winds about the others on its way.
        let lane = (k / 2) as f64 / 8.0;
        let (z, off) = (mix(NEAR + 0.040, -0.12, lane), mix(1.015, 1.10, (3.0 * lane).fract()) + rng.uniform(0.0, 0.05));
        let (phase, winds) = (rng.uniform(0.0, std::f64::consts::TAU), rng.uniform(2.2, 3.6));
        let leaves = mix(96.0, 150.0, rng.uniform(0.0, 1.0)); // the degrees from the top where it leaves the rim
        let on = |deg: f64| {
            let a = deg.to_radians();
            // At the top they come together into the trunk's foot.
            let (gather, twist) = ((-(deg / 26.0).powi(2)).exp(), winds * a + phase);
            let r = SEED * (off + 0.045 * twist.sin()) + 0.10 * gather * gather;
            [side * r * a.sin(), FLOATS + r * a.cos(), mix(z + 0.026 * twist.cos(), -0.06, gather)]
        };
        let mut c = vec![[0.0, PIVOT + 0.20, -0.085], [side * 0.012, PIVOT + 0.13, -0.075]];
        c.extend((0..=7).map(|i| on(mix(9.0, leaves, i as f64 / 7.0))));
        let last = c[c.len() - 1];
        let out = side * rng.uniform(0.02, 0.26);
        c.push([last[0] + 0.45 * out, last[1] - 0.10, last[2] + 0.03]);
        c.push([last[0] + out, last[1] - 0.22, last[2] + rng.uniform(-0.05, 0.20)]);
        ends.push(w.limb(&c, 44, 0));
    }
    let laid = w.at.len();
    let light: Vec<V3> = (0..1300)
        .map(|_| {
            let p = somewhere(rng, 0.25);
            [1.45 * p[0], -0.46 + 0.34 * p[1] + 0.10 * p[0].abs(), 0.40 + 0.95 * p[2]]
        })
        .collect();
    // They fork only down there: from the last joints of each.
    let first = ends.iter().map(|e| e - 5).collect::<Vec<usize>>();
    w.reach_from(&light, 0.030, 0.60, 0.060, [0.0, -0.10, 0.0], &|i| first.iter().zip(&ends).any(|(a, b)| (*a..=*b).contains(&i)));
    w.settle(laid, 3);
    w.measure(0.0021, 2.35);
    w
}

/// Its pitch: low notes in the low boughs, the highest at the crown's top.
fn pitch(p: V3) -> f64 {
    0.07 + 0.83 * smooth((p[1] - 0.52) / 0.76).powf(0.85)
}

fn vertex(out: &mut Vec<f32>, rows: [[f64; 4]; VERTEX]) {
    out.extend(rows.iter().flatten().map(|&v| v as f32));
}

/// The wood's skin: rings of vertices round it, joined.
fn bark(w: &Wood, kind: f64, longest: f64, out: &mut Vec<f32>) {
    for run in w.runs() {
        let forks = w.on[run[0]] != Some(run[1]) && run[0] != 0;
        // A fork begins inside the wood it leaves, as thick as it is itself.
        let thick = |k: usize| if k == 0 && forks { w.thick[run[1]] } else { w.thick[run[k]] };
        let sides = |r: f64| {
            if r > 0.030 {
                28
            } else if r > 0.014 {
                16
            } else if r > 0.007 {
                9
            } else if r > 0.0035 {
                5
            } else {
                3
            }
        };
        let n = sides(thick(0));
        let mut rings: Vec<Vec<[[f64; 4]; VERTEX]>> = Vec::new();
        let mut normal = [0.31, 0.11, 0.94];
        for k in 0..run.len() {
            let (before, after) = (w.at[run[k.saturating_sub(1)]], w.at[run[(k + 1).min(run.len() - 1)]]);
            let t = unit(sub(after, before));
            normal = unit(sub(normal, mul(t, dot(normal, t)))); // carried along, so that the skin does not twist
            let (across, joint) = (cross(t, normal), run[k]);
            let r = thick(k) * if k + 1 == run.len() { 0.25 } else { 1.0 };
            let row = |i: usize| {
                let around = i as f64 / n as f64;
                let (s, c) = (std::f64::consts::TAU * around).sin_cos();
                let out = add(mul(normal, c), mul(across, s));
                let p = w.at[joint];
                let note = if kind == ROOT { 0.03 + 0.12 * ((p[0] * 7.3).sin() * 0.5 + 0.5) } else { pitch(p) };
                [
                    [p[0], p[1], p[2], r],
                    [out[0], out[1], out[2], kind],
                    [t[0], t[1], t[2], note],
                    [w.along[joint] / longest, w.along[joint], around, run[1] as f64],
                    [thick(0), 0.0, 0.0, 0.0],
                ]
            };
            rings.push((0..=n).map(row).collect());
        }
        for pair in rings.windows(2) {
            for i in 0..n {
                for v in [pair[0][i], pair[1][i], pair[1][i + 1], pair[0][i], pair[1][i + 1], pair[0][i + 1]] {
                    vertex(out, v);
                }
            }
        }
    }
}

/// A petal's outline, along it and across: narrow where it is held, notched at its end. Its triangles, PETAL of them.
fn petal() -> [[f64; 2]; 3 * PETAL] {
    let (held, left, tip_l, notch, tip_r, right) = ([0.05, 0.0], [0.58, 0.36], [0.97, 0.19], [0.87, 0.0], [0.97, -0.19], [0.58, -0.36]);
    [held, right, left, left, right, notch, left, notch, tip_l, right, tip_r, notch]
}

/// Where a blossom sits: its middle, which way it faces, its pitch, how far along the wood; when it opened (0..1 of the tree's growth).
struct Blossom {
    at: V3,
    up: V3,
    along: f64,
    born: f64,
    dice: [f64; 2],
}

/// How far out the wood reaches, of its whole length, when the tree has grown by `g`; the shader's own (u_state[0].z).
pub fn reaches(g: f64) -> f64 {
    mix(0.60, 1.03, g.clamp(0.0, 1.0).powf(0.80))
}

/// On twigs that are there when they open, and in bunches: a bunch opens within a few notes.
fn blossoms(w: &Wood, rng: &mut Pcg64) -> Vec<Blossom> {
    let longest = w.longest();
    let mut twigs: Vec<usize> = (1..w.at.len()).filter(|&i| w.thick[i] < 0.0044 && w.at[i][1] > PIVOT + 0.20).collect();
    twigs.sort_by(|&a, &b| w.along[a].total_cmp(&w.along[b]));
    let share: Vec<f64> = twigs.iter().map(|&i| w.along[i] / longest).collect();
    let mut out: Vec<Blossom> = Vec::with_capacity(BLOSSOMS);
    let mut twig = 0;
    for i in 0..BLOSSOMS {
        let born = (i as f64 + rng.uniform(0.0, 1.0)) / BLOSSOMS as f64;
        if i % 3 == 0 {
            // Mostly on this year's wood, now and then on older.
            let there = share.partition_point(|&s| s < reaches(born) - 0.03).max(1);
            let k = rng.uniform(0.0, 1.0).powf(0.62);
            twig = twigs[((k * there as f64) as usize).min(there - 1)];
        }
        let (p, before) = (w.at[twig], w.at[w.from[twig]]);
        let off = somewhere(rng, 0.3);
        let at = add(p, mul(off, 0.028));
        let up = unit(add(add(mul(unit(sub(p, before)), 0.5), mul(off, 0.9)), [0.0, 0.35, 0.25]));
        out.push(Blossom { at, up, along: w.along[twig] / longest, born, dice: [rng.uniform(0.0, 1.0), rng.uniform(0.0, 1.0)] });
    }
    out
}

/// The tree of a seed: its vertices as the shader reads them, and the table (WIDTH).
pub fn geometry(seed: f64) -> Geometry {
    let mut rng = Pcg64::new(4100 + (seed.clamp(0.0, 1.0) * 997.0) as u128);
    let (tree, below) = (crown(&mut rng), roots(&mut rng));
    let flowers = blossoms(&tree, &mut rng);
    let mut vertices = Vec::new();
    bark(&tree, WOOD, tree.longest(), &mut vertices);
    bark(&below, ROOT, below.longest(), &mut vertices);
    for b in &flowers {
        for k in 0..5 {
            for [x, y] in petal() {
                let angle = std::f64::consts::TAU * (k as f64 + 0.3 * b.dice[0]) / 5.0;
                vertex(
                    &mut vertices,
                    [
                        [b.at[0], b.at[1], b.at[2], 1.0],
                        [x, y, angle, BLOSSOM],
                        [b.up[0], b.up[1], b.up[2], pitch(b.at)],
                        [b.along, b.born, b.dice[0], b.dice[1]],
                        [0.0; 4],
                    ],
                );
            }
        }
    }
    // Petals on the air: each from a blossom of its own, over and over; the second half only in a drop.
    for i in 0..LOOSE {
        let b = &flowers[(rng.uniform(0.0, 1.0) * BLOSSOMS as f64) as usize % BLOSSOMS];
        let dice = [rng.uniform(0.0, 1.0), rng.uniform(0.0, 1.0), rng.uniform(0.0, 1.0)];
        for [x, y] in petal() {
            vertex(
                &mut vertices,
                [
                    [b.at[0], b.at[1], b.at[2], i as f64 / LOOSE as f64],
                    [x, y, dice[2], PETALS],
                    [b.up[0], b.up[1], b.up[2], pitch(b.at)],
                    [b.along, b.born, dice[0], dice[1]],
                    [0.0; 4],
                ],
            );
        }
    }

    let mut table: Vec<f32> = Vec::new();
    let longest = tree.longest();
    let mut tips: Vec<usize> = (1..tree.at.len()).filter(|&i| tree.on[i].is_none() && tree.along[i] > 0.62 * longest).collect();
    // The first is the one to the crown's top: the song's clock climbs it.
    let top = (0..tips.len()).max_by(|&a, &b| tree.at[tips[a]][1].total_cmp(&tree.at[tips[b]][1])).unwrap();
    tips.swap(0, top);
    for k in 0..PATHS {
        // The joints from a tip back to the seed, turned round, read at even steps of the way.
        let tip = tips[(k * 7919) % tips.len()];
        let mut way: Vec<usize> = std::iter::successors(Some(tip), |&j| (j != 0).then(|| tree.from[j])).collect();
        way.reverse();
        for i in 0..WIDTH {
            let want = i as f64 / (WIDTH - 1) as f64 * tree.along[tip];
            let hi = way.partition_point(|&j| tree.along[j] < want).clamp(1, way.len() - 1);
            let (a, b) = (way[hi - 1], way[hi]);
            let k = ((want - tree.along[a]) / (tree.along[b] - tree.along[a]).max(1e-9)).clamp(0.0, 1.0);
            let p = add(mul(tree.at[a], 1.0 - k), mul(tree.at[b], k));
            table.extend([p[0], p[1], p[2], want / longest].map(|v| v as f32));
        }
    }
    for b in &flowers {
        table.extend([b.at[0], b.at[1], b.at[2], b.along, b.born, pitch(b.at), b.dice[0], b.dice[1]].map(|v| v as f32));
    }
    table.resize(table.len().div_ceil(4 * WIDTH) * 4 * WIDTH, 0.0);
    Geometry { vertices, table, width: WIDTH }
}

/// Nothing in it counts seconds, and it takes no more sub-samples than any look.
pub const AGES: [[bool; 4]; ROWS] = [[false; 4]; ROWS];
pub const MORE: (usize, usize) = (3, 3);

/// u_state for every frame:
///
/// - 0: how far the tree has grown (0..1, never falling), how big it stands (of its whole size), how far out its wood reaches (of its
///   length), how thick that is (of its whole thickness)
/// - 1: the cover's middle in the picture and its radius; where the water meets the tree
/// - 2: how big the world is in the picture; how far the tree has turned; the wind's own clock; how strong it blows
/// - 3: -, -, -, 1
pub fn timeline(f: &Features, _kicks: &[f32]) -> Vec<State> {
    let tree = Growth::new(&f.heard.spec);
    let (energy, drop) = (f.get("energy"), f.get("drop"));
    let (mut turned, mut wind, mut blows) = (0.0, 0.0, 0.0f64);
    let hz = f.fps as f64;
    (0..f.n)
        .map(|i| {
            let g = tree.at(i, f.fps);
            // Fast at first: a young tree is nothing to look at for long.
            let size = mix(0.52, 1.0, g.powf(0.55));
            let zoom = mix(1.30, 0.92, g.powf(0.60));
            let water = mix(-0.46, -0.34, g.powf(0.60));
            let now = 0.30 + 0.55 * f64::from(energy[i]) + 0.75 * f64::from(drop[i]);
            blows += (now - blows) * (1.0 - (-1.0 / (1.6 * hz)).exp());
            let mut s = [[0.0f32; 4]; ROWS];
            s[0] = [g, size, reaches(g), mix(0.42, 1.0, g.powf(0.60))].map(|v| v as f32);
            s[1] = [0.0, water + zoom * FLOATS, zoom * SEED, water].map(|v| v as f32);
            s[2] = [zoom, turned, wind, blows].map(|v| v as f32);
            s[3][3] = 1.0;
            turned += 0.030 / hz;
            wind += (0.35 + 0.95 * blows) / hz;
            s
        })
        .collect()
}

/// Where the cover is in the picture (solid::Maker::place).
pub fn place(s: &State) -> [f64; 3] {
    [s[1][0], s[1][1], s[1][2]].map(f64::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seed_is_a_tree_and_another_is_another() {
        let (a, b, c) = (geometry(0.37), geometry(0.37), geometry(0.82));
        assert!(a.vertices == b.vertices && a.table == b.table && a.vertices != c.vertices);
        for g in [&a, &c] {
            assert_eq!(g.vertices.len() % (12 * VERTEX), 0);
            assert!(g.vertices.iter().chain(&g.table).all(|v| v.is_finite()));
            let many = g.vertices.len() / (4 * VERTEX);
            assert!((250_000..900_000).contains(&many), "{many} vertices");
            assert_eq!(g.table.len(), 4 * WIDTH * (PATHS + (2 * BLOSSOMS).div_ceil(WIDTH)));
        }
    }

    #[test]
    fn the_crown_fills_the_picture_and_its_wood_is_as_thick_as_what_it_carries() {
        for seed in 0..6u128 {
            let mut rng = Pcg64::new(4100 + 160 * seed);
            let w = crown(&mut rng);
            let span = |k: usize| w.at.iter().map(|p| p[k]).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
            let ((left, right), (_, top)) = (span(0), span(1));
            assert!((-1.60..-0.86).contains(&left) && (0.86..1.60).contains(&right) && (1.10..1.46).contains(&top), "{seed}: {left:.2} {right:.2} {top:.2}");
            assert!((3500..14000).contains(&w.at.len()), "{seed}: {} joints", w.at.len());
            assert!((0.055..0.125).contains(&w.thick[1]), "{seed}: a trunk of {:.3}", w.thick[1]);
            assert!((1..w.at.len()).all(|i| w.from[i] < i && w.thick[i] <= w.thick[w.from[i]] + 1e-12));
        }
    }

    /// The shader reads the table and the world with the numbers they are made with.
    #[test]
    fn the_shader_has_the_same_measures() {
        let look = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders/scenes/heartwood.glsl")).unwrap();
        for want in [
            format!("SEED = {SEED}, FLOATS = {FLOATS}, NEAR = {NEAR};"),
            format!("PIVOT = {PIVOT};"),
            format!("WIDE = {WIDTH}, PATHS = {PATHS}, BLOOMS = {BLOSSOMS};"),
        ] {
            assert!(look.contains(&want), "heartwood.glsl lacks: {want}");
        }
    }

    #[test]
    fn a_blossom_opens_on_wood_that_is_there() {
        let mut rng = Pcg64::new(4469);
        let w = crown(&mut rng);
        let flowers = blossoms(&w, &mut rng);
        assert!(flowers.len() == BLOSSOMS && flowers.windows(2).all(|b| b[1].born > b[0].born - 2.0 / BLOSSOMS as f64));
        assert!(flowers.iter().all(|b| b.along <= reaches(b.born)));
        // Low notes low, high notes high, and all of them somewhere.
        let mut seen = [0; 8];
        flowers.iter().for_each(|b| seen[((pitch(b.at) * 8.0) as usize).min(7)] += 1);
        assert!(seen[1..7].iter().all(|&n| n > BLOSSOMS / 60), "{seen:?}");
    }
}
