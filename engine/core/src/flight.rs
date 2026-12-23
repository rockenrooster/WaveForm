//! Revolution's camera (shaders/scenes/revolution.glsl): one take through the whole song, planned before its first note.
//!
//! The owner, 2026-12-22, of the flight as it was (up to the sky on a drop, down again after it, every time the same two views): "moves
//! too fast, i like the cinematic panning though", then "should look more like a showcase with no repetitive camera angles/motions". So
//! the song is cut into parts (its opening, its quiet stretches, the builds, the drops, its end), every part is given a shot, and none
//! comes a second time before all of its kind have been seen. Each shot is a place and a slow move of its own (pose); from one to the next
//! the camera glides, and how long it takes goes by how far it is (travel).
//!
//! The world is the record's: its middle is (0, 0, 0), y goes up, the arm's mount stands on the x axis, the needle on the side of z. The
//! label's radius is 1. The land turns, the needle and the arm hardly move.

use std::f64::consts::{PI, TAU};

use crate::analysis::RATE;

pub type V3 = [f64; 3];

/// The record's measures, and the arm's: the shader's own (a test reads them there).
pub const INNER: f64 = 1.25;
pub const OUTER: f64 = 2.90;
pub const PIVOT: f64 = 4.05;
pub const ARM: f64 = 4.4;
/// How high a ridge is, against its width and at the most.
pub const STEEP: f64 = 1.0;
pub const TALLEST: f64 = 0.150;

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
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
    mul(a, 1.0 / dot(a, a).sqrt().max(1e-12))
}

fn mix(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}

fn mix3(a: V3, b: V3, k: f64) -> V3 {
    std::array::from_fn(|i| mix(a[i], b[i], k))
}

fn smoother(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

/// The place on the ground at angle `a`, `r` from the middle, `y` up.
fn polar(a: f64, r: f64, y: f64) -> V3 {
    [r * a.cos(), y, r * a.sin()]
}

/// What the camera has to know of the record at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    /// the needle's distance from the middle, and its bearing
    pub r: f64,
    pub a: f64,
    /// a ridge's width and height
    pub pitch: f64,
    pub tall: f64,
    /// how high over the land the low flight is, in ridges
    pub over: f64,
}

impl Ground {
    /// turn: turns played, of `turns`.
    pub fn new(turn: f64, turns: f64, over: f64) -> Ground {
        let pitch = (OUTER - INNER) / turns;
        let r = OUTER - pitch * (turn + 0.5);
        let a = ((r * r + PIVOT * PIVOT - ARM * ARM) / (2.0 * r * PIVOT)).clamp(-1.0, 1.0).acos();
        Ground { r, a, pitch, tall: (STEEP * pitch).min(TALLEST), over }
    }

    /// How much higher the arm hangs over higher land.
    fn hung(&self) -> f64 {
        (1.3 * self.tall - 0.17).max(0.0)
    }

    /// The needle's point; outwards from there; and along the groove, to where the land comes from and the arm is mounted.
    fn needle(&self) -> (V3, V3, V3) {
        let out = polar(self.a, 1.0, 0.0);
        (mul(out, self.r), out, [out[2], 0.0, -out[0]])
    }

    /// The arm's mount, and where its tube goes into the headshell.
    fn arm(&self) -> (V3, V3) {
        let (tip, _, along) = self.needle();
        ([PIVOT, 0.62 + self.hung(), 0.0], add(add(tip, mul(along, 0.93)), [0.0, 0.475 + self.hung(), 0.0]))
    }

    /// Low behind the needle, `past` from it: the place there, over the valley at the foot of the ridge it raises, and the way that looks
    /// `aside` to the left of the needle.
    fn behind(&self, past: f64, aside: f64) -> (V3, V3) {
        let eye = polar(self.a + past / self.r, self.r - self.pitch * (0.5 - past / self.r / TAU), 0.0);
        let w = unit(sub(self.needle().0, eye));
        (eye, add(mul(w, aside.cos()), mul([-w[2], 0.0, w[0]], -aside.sin())))
    }

    /// How near a place is to the arm: its mount, its tube (a bend from the mount to the headshell), the headshell over the needle.
    fn to_arm(&self, p: V3) -> f64 {
        let (post, shell) = self.arm();
        let (tip, _, along) = self.needle();
        let bend = add(add(tip, mul(along, 1.95)), [0.0, 0.52 + self.hung(), 0.0]);
        let tube = |k: f64| mix3(mix3(shell, bend, k), mix3(bend, post, k), k);
        let away = |q: V3| dot(sub(p, q), sub(p, q)).sqrt();
        let mut near = (0..=24).map(|k| away(tube(f64::from(k) / 24.0)) - 0.034).fold(f64::MAX, f64::min);
        near = near.min((0..=6).map(|k| away(mix3(add(tip, [0.0, 0.1, 0.0]), shell, f64::from(k) / 6.0)) - 0.17).fold(f64::MAX, f64::min));
        near.min(away(post) - 0.42)
    }
}

/// How far off the sky is, and what a cover in it counts as while the camera is on its way to one that hangs over the record.
const FAR: f64 = 40.0;
const NEAR: f64 = 3.0;

/// Where the camera is, what it looks at and how the cover hangs in the picture.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub eye: V3,
    pub fwd: V3,
    pub up: V3,
    /// its focal length, in half pictures' heights: 1.5 sees 67 degrees from top to bottom, 4 sees 28
    pub lens: f64,
    /// the cover's middle and radius in the picture
    pub moon: [f64; 3],
    /// how far ahead it hangs: what is nearer goes in front of it
    pub away: f64,
    /// 1: it stands in the sky, behind everything there is. 0: it hangs over the record
    sky: f64,
    /// 0: down on the land, in the cover's light .. 1: high over the record, which then is lit as a record is
    pub high: f64,
}

impl Pose {
    /// From `eye` to `at`, leaning over by `roll`.
    fn looking(eye: V3, at: V3, roll: f64, lens: f64, high: f64) -> Pose {
        let fwd = unit(sub(at, eye));
        let right = unit(cross(fwd, [0.0, 1.0, 0.0]));
        let up = cross(right, fwd);
        Pose { eye, fwd, up: add(mul(up, roll.cos()), mul(right, roll.sin())), lens, moon: [0.0, 0.0, 0.29], away: NEAR, sky: 1.0, high }
    }

    /// Over `middle`, `far` from it, `lean` off the straight look down; `way` is up in the picture.
    fn above(middle: V3, way: V3, lean: f64, far: f64, lens: f64) -> Pose {
        let (s, c) = lean.sin_cos();
        let fwd = [s * way[0], -c, s * way[2]];
        Pose { eye: sub(middle, mul(fwd, far)), fwd, up: [c * way[0], s, c * way[2]], lens, moon: [0.0, 0.0, 0.29], away: far, sky: 0.0, high: 1.0 }
    }

    /// The cover at a place in the picture.
    fn with(self, x: f64, y: f64, r: f64) -> Pose {
        Pose { moon: [x, y, r], ..self }
    }

    /// The cover nearer than anything that stands behind the needle: the arm's mount does not go before it.
    fn close(self) -> Pose {
        Pose { away: 1.7, sky: 0.0, ..self }
    }

    /// The cover as a body at `at`, `r` in radius.
    fn hanging(self, at: V3, r: f64) -> Pose {
        let (d, right) = (sub(at, self.eye), cross(self.fwd, self.up));
        let z = dot(d, self.fwd).max(0.05);
        Pose { away: z, sky: 0.0, ..self.with(dot(d, right) / z * self.lens, dot(d, self.up) / z * self.lens, r / z * self.lens) }
    }

    /// Part of the way from one to another. round: Cue's.
    fn toward(&self, to: &Pose, k: f64, round: V3) -> Pose {
        if k <= 0.0 {
            return *self;
        }
        // Over the land it goes in a bow: what stands between two places down there is flown over.
        let flat = ((to.eye[0] - self.eye[0]).powi(2) + (to.eye[2] - self.eye[2]).powi(2)).sqrt();
        let bow = 0.17 * flat * (1.0 - mix(self.high, to.high, k)) * 4.0 * k * (1.0 - k);
        let (mut n, mut all) = between(self, to);
        if dot(n, round) < 0.0 && all > 1.6 {
            (n, all) = (mul(n, -1.0), TAU - all); // it has come to more than half a turn on the way: on the same way round
        }
        let (s, c) = (all * k).sin_cos();
        let turn = |v: V3| add(add(mul(v, c), mul(cross(n, v), s)), mul(n, dot(n, v) * (1.0 - c)));
        let (fwd, up) = (turn(self.fwd), turn(self.up));
        let slide = |a: f64, b: f64| (mix(a.ln(), b.ln(), k)).exp();
        Pose {
            eye: add(mix3(self.eye, to.eye, k), [0.0, bow, 0.0]),
            fwd,
            up,
            lens: slide(self.lens, to.lens),
            moon: [mix(self.moon[0], to.moon[0], k), mix(self.moon[1], to.moon[1], k), slide(self.moon[2], to.moon[2])],
            away: slide(self.away, to.away),
            sky: mix(self.sky, to.sky, k),
            high: mix(self.high, to.high, k),
        }
    }
}

/// The shortest turn from one way of standing to another: round which axis, and how far.
fn between(a: &Pose, b: &Pose) -> (V3, f64) {
    let frame = |p: &Pose| [cross(p.fwd, p.up), p.up, mul(p.fwd, -1.0)];
    let (p, q) = (frame(a), frame(b));
    let m: [[f64; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|c| q[c][i] * p[c][j]).sum()));
    let axis = [m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]];
    if dot(axis, axis) < 1e-18 {
        return ([0.0, 1.0, 0.0], 0.0);
    }
    (unit(axis), (((m[0][0] + m[1][1] + m[2][2]) - 1.0) / 2.0).clamp(-1.0, 1.0).acos())
}

/// Which way it faces, on the ground: where it looks, or, looking down, what is up in the picture.
fn facing(p: &Pose) -> f64 {
    let level = |k: usize| p.fwd[k] - p.up[k] * p.fwd[1];
    level(2).atan2(level(0))
}

/// The shots there are. What each shows is said in pose().
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    Touch,
    Wing,
    Lake,
    Oncoming,
    Arm,
    Rim,
    Canyon,
    Tele,
    Crane,
    Saturn,
    Chase,
    Orbit,
    Helix,
    Trail,
    Rest,
}

use Shot::*;

/// What a song without a drop goes through after its opening, and the kinds the others choose from: quiet stretches, builds, the moment a
/// drop lands, a drop that goes on. In the order they are seen; past the end from the start again, seen from the other side.
const PLAIN: [Shot; 12] = [Wing, Rim, Crane, Orbit, Lake, Oncoming, Saturn, Arm, Helix, Tele, Chase, Trail];
const CALM: [Shot; 7] = [Wing, Lake, Oncoming, Arm, Rim, Trail, Helix];
const BUILD: [Shot; 2] = [Canyon, Tele];
const LANDS: [Shot; 3] = [Crane, Saturn, Chase];
const GOES_ON: [Shot; 3] = [Orbit, Helix, Trail];

/// A shot in the song: when the camera sets out for it, how long it takes to get there, which side it is seen from, and which way the
/// camera faced when it set out. A shot that can be had from any side starts from there, so the camera never spins round to get it.
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub shot: Shot,
    pub at: f64,
    pub travel: f64,
    side: f64,
    facing: f64,
    /// the axis it began to turn round
    round: V3,
}

/// Seconds a shot has at the least once the camera is there, and about how long one is in all.
const REST: f64 = 3.5;
const EACH: f64 = 20.0;
/// A build's shot begins this long before the drop.
const BEFORE: f64 = 11.5;
/// The last shot, seconds before the end; later when a drop lands shortly before it, and not at all with less left than the second.
const HOME: f64 = 20.0;
const LATEST: f64 = 8.0;
/// How fast the camera may be on its way, on average: turning, radians a second, and moving, label radii a second.
const TURNING: f64 = 0.155;
const MOVING: f64 = 0.62;

/// Seconds from one place to another.
fn travel(a: &Pose, b: &Pose) -> f64 {
    let d = sub(b.eye, a.eye);
    (between(a, b).1 / TURNING).max(dot(d, d).sqrt() / MOVING).max((b.lens / a.lens).ln().abs() / 0.13).clamp(6.5, 14.0)
}

/// How a shot looks `x` seconds after the camera set out for it, over ground `g`. Every one is in slow motion of its own, and no two in the
/// same: pull back, pan, push in, crane, orbit, track. side: 1, or -1 for the same from the other side. facing: Cue's.
fn pose(shot: Shot, x: f64, side: f64, facing: f64, g: &Ground) -> Pose {
    let (tip, out, along) = g.needle();
    let at = |o: f64, y: f64, l: f64| add(add(tip, mul(out, o)), add([0.0, y, 0.0], mul(along, l)));
    let level = |eye: V3, way: V3, rise: f64, lens: f64| Pose::looking(eye, add(eye, add(way, [0.0, rise.tan(), 0.0])), 0.0, lens, 0.0);
    match shot {
        // The needle comes down and touches the land, near enough to count the diamond's facets; the camera draws back from it.
        Touch => {
            let k = x.min(30.0);
            Pose::looking(at(0.17 + 0.014 * k, 0.120 + 0.006 * k, -0.33 - 0.026 * k), at(-0.09 - 0.012 * k, 0.165, 0.05), 0.0, 1.5, 0.0).with(-0.86 + 0.012 * k, 0.24, 0.27)
        }
        // Low behind the needle and beside it, over the valley it leaves; the look wanders over the mountains and back.
        Wing => {
            let pan = 0.10 * (0.115 * x + 0.4).sin() * side;
            let (mut eye, way) = g.behind(0.80, 0.55 + pan);
            eye[1] = g.tall * g.over;
            level(eye, way, 0.140, 1.5).with(1.5 * pan.tan() - 0.05, 0.06, 0.29).close()
        }
        // Down between the ridges, closing in: what goes by stands higher than the camera.
        Canyon => {
            let (mut eye, way) = g.behind(0.66 - 0.011 * x.min(16.0), 0.52 * side.max(0.0) + 0.66 * (-side).max(0.0));
            eye[1] = g.tall * 0.72 * g.over;
            level(eye, way, 0.150, 1.55).with(-0.10, 0.09, 0.29 + 0.003 * x.min(16.0)).close()
        }
        // Straight up from the needle until the mountains are the grooves of a record.
        Crane => {
            let way = polar(facing + 0.016 * x * side, 1.0, 0.0);
            Pose::above([0.0; 3], way, 0.05 + 0.006 * x.min(30.0), 5.17, 1.5)
        }
        // Leaning over the record and round it.
        Orbit => {
            let way = polar(facing + (0.12 + 0.024 * x) * side, 1.0, 0.0);
            Pose::above([0.0; 3], way, 0.84, 4.62, 1.5).with(0.0, 0.04, 0.29)
        }
        // On the black glass inside the grooves, a hand over it: the mountains all round, and the cover twice, in the sky and in the lake.
        Lake => {
            let a = g.a + PI + (0.36 + 0.012 * x) * side;
            let eye = polar(a, 0.80, 0.118);
            Pose::looking(eye, polar(g.a + (0.16 - 0.010 * x) * side, g.r, 0.30), 0.0, 1.45, 0.0).with((0.50 - 0.008 * x) * side, 0.27, 0.27)
        }
        // In front of the needle, looking back: it comes on, and what it has played burns behind it.
        Oncoming => Pose::looking(at(-0.50 - 0.007 * x, 0.135 + 0.004 * x, 0.36 + 0.012 * x), at(-0.10, 0.165, -0.24), 0.0, 1.45, 0.0).with(0.66 - 0.006 * x, 0.36, 0.27),
        // Along the arm, from its weight to the headshell, with the record turning under it.
        Arm => {
            let (post, shell) = g.arm();
            let (d, k) = (sub(shell, post), -0.13 + 0.018 * x.min(34.0));
            let away = unit([d[2], 0.0, -d[0]]);
            let away = if dot(away, post) < 0.0 { mul(away, -1.0) } else { away };
            let eye = add(add(post, mul(d, k)), add(mul(away, 0.46), [0.0, 0.44, 0.0]));
            Pose::looking(eye, mix3(add(post, mul(d, k + 0.62)), [0.0, 0.30, 0.0], 0.42), 0.0, 1.55, 0.45).hanging([0.0, 0.98, 0.0], 0.66)
        }
        // Outside the rim, on the side away from the arm: the cover rises over all the mountains at once.
        Rim => {
            let a = g.a + (2.35 + 0.020 * x) * side;
            let eye = polar(a, 3.40, 0.33);
            Pose::looking(eye, polar(a + (0.5 * PI + 0.10) * side, 0.62, 0.62), 0.0, 1.6, 0.14).hanging([0.0, 0.98, 0.0], 0.74)
        }
        // A long lens from the far side: the needle at work, small and sharp, before a cover as big as a mountain. It zooms in.
        Tele => {
            let eye = polar(g.a + (PI - 0.30) * side, 4.35, 0.74);
            Pose::looking(eye, add(tip, add([0.0, 0.52, 0.0], mul(along, 0.10))), 0.0, 2.9 * (0.026 * x.min(20.0)).exp(), 0.26).with(-0.40 * side, 0.30, 0.38)
        }
        // Far out, the record on edge: a planet and its ring, tilted, with the light streaming off it.
        Saturn => {
            // Not from behind the arm's mount, which would stand before the cover.
            let from = (facing + PI).rem_euclid(TAU);
            let a = from.clamp(0.62, TAU - 0.62) + 0.020 * x * if from < PI { 1.0 } else { -1.0 };
            let up = 0.27 + 0.004 * x.min(30.0);
            let eye = polar(a, 6.9 * up.cos(), 6.9 * up.sin());
            Pose::looking(eye, [0.0, 0.46, 0.0], 0.17 * side, 1.95, 0.92).hanging([0.0, 1.10, 0.0], 1.0)
        }
        // Over the needle's shoulder and rising: the trail of light it draws.
        Chase => {
            let up = 0.95 + 0.030 * x.min(26.0);
            Pose::looking(at(0.30 * side, up, -1.05), at(-0.42, 0.0, 0.28), 0.0, 1.45, 0.72).hanging([0.0, 0.52, 0.0], 0.52)
        }
        // Straight down, near the land and off its middle, turning: the grooves go by like weather.
        Helix => {
            let way = polar(facing + (0.10 + 0.034 * x) * side, 1.0, 0.0);
            Pose::above(polar(g.a - 0.55 * side, 0.92, 0.0), way, 0.34, 3.15 + 0.022 * x.min(30.0), 1.5).hanging([0.0, 0.42, 0.0], 0.86)
        }
        // Over what has been played, a little way up, along the grooves to the needle: the land the song has lit.
        Trail => {
            let (a, r) = (g.a + 1.12 - 0.016 * x.min(30.0), mix(g.r, OUTER, 0.45));
            Pose::looking(polar(a, r + 0.10, 0.62 + 0.006 * x.min(30.0)), polar(a - 0.62, r - 0.34, 0.06), 0.0, 1.45, 0.62).hanging([0.0, 0.60, 0.0], 0.42)
        }
        // The whole record, straight and still. The picture the song has painted on it comes to rest upright (Flight::home).
        Rest => Pose::above([0.0; 3], polar(facing, 1.0, 0.0), 0.004, 5.17, 1.5),
    }
}

/// The flight of a whole song: a pose at every tick.
pub struct Flight {
    pub cues: Vec<Cue>,
    pub path: Vec<Pose>,
    /// what is up in the picture when the song is over (level): the cover is printed on the record so that it is upright then
    pub home: V3,
}

impl Flight {
    /// long: the song in seconds; drops: the start and end of each, and whether it is a big one; ground(t).
    pub fn new(long: f64, drops: &[(f64, f64, bool)], ground: &dyn Fn(f64) -> Ground) -> Flight {
        let cues = plan(long, drops, ground);
        let n = ((long * RATE as f64) as usize).max(2);
        let mut path: Vec<Pose> = (0..n).map(|i| at(&cues, i as f64 / RATE as f64, ground)).collect();
        // Where the way leads through the arm it goes over it, and is up there in good time.
        let lift: Vec<f64> = (0..n)
            .map(|i| {
                let near = (1.0 - ground(i as f64 / RATE as f64).to_arm(path[i].eye) / 0.40).clamp(0.0, 1.0);
                0.34 * near * (2.0 - near)
            })
            .collect();
        for (p, up) in path.iter_mut().zip(eased(&lift, RATE * 3 / 2)) {
            p.eye[1] += up;
        }
        let home = polar(facing(&path[n - 1]), 1.0, 0.0);
        Flight { cues, path, home }
    }

    /// The most it turns, in degrees, and moves in a second.
    pub fn fastest(&self) -> (f64, f64) {
        let hz = RATE as f64;
        let pairs = || self.path.windows(2);
        let turning = pairs().map(|w| between(&w[0], &w[1]).1).fold(0.0, f64::max) * hz;
        let moving = pairs().map(|w| dot(sub(w[1].eye, w[0].eye), sub(w[1].eye, w[0].eye)).sqrt()).fold(0.0, f64::max) * hz;
        (turning.to_degrees(), moving)
    }
}

/// Never less than any of `x`, and without a corner: the highest within `half` ticks, averaged twice over as many.
fn eased(x: &[f64], half: usize) -> Vec<f64> {
    let around = |x: &[f64], of: &dyn Fn(&[f64]) -> f64| -> Vec<f64> { (0..x.len()).map(|i| of(&x[i.saturating_sub(half)..(i + half + 1).min(x.len())])).collect() };
    if x.iter().all(|v| *v == 0.0) {
        return x.to_vec();
    }
    let mean = |w: &[f64]| w.iter().sum::<f64>() / w.len() as f64;
    let high = around(&around(x, &|w| w.iter().copied().fold(0.0, f64::max)), &|w| w.iter().copied().fold(0.0, f64::max));
    around(&around(&high, &mean), &mean)
}

/// `v`, but never past `most`: it slows down on the way there.
fn held(v: f64, most: f64) -> f64 {
    let (free, rest) = (0.8 * most, 0.2 * most);
    if v.abs() <= free { v } else { v.signum() * (free + rest * (1.0 - (-(v.abs() - free) / rest).exp())) }
}

/// The camera at `t`: every move is eased in and out, and one that sets out before the last is over goes on from where that is.
fn at(cues: &[Cue], t: f64, ground: &dyn Fn(f64) -> Ground) -> Pose {
    let g = ground(t);
    // What was over long ago says nothing any more.
    let first = cues.iter().rposition(|c| c.at + c.travel <= t).unwrap_or(0);
    let mut now: Option<Pose> = None;
    for c in cues[first..].iter().take_while(|c| c.at <= t) {
        let next = pose(c.shot, t - c.at, c.side, c.facing, &g);
        now = Some(now.map_or(next, |p| p.toward(&next, smoother((t - c.at) / c.travel), c.round)));
    }
    let mut p = now.unwrap_or_else(|| pose(Touch, 0.0, 1.0, 0.0, &g));
    // The whole cover is in the picture.
    let r = held(p.moon[2], 0.46);
    p.moon = [held(p.moon[0], 1.70 - r), held(p.moon[1], 0.965 - r), r];
    // It keeps clear of the land under it.
    let floor = 0.62 * g.tall * g.over;
    if p.eye[1] < floor + 0.02 && (INNER..3.2).contains(&p.eye[0].hypot(p.eye[2])) {
        p.eye[1] = floor + 0.02 * ((p.eye[1] - floor) / 0.02 - 1.0).exp();
    }
    // Where it hangs over the record, the cover is as near as it has to be not to dip into the land; where it stands in the sky, the
    // mountains go before it, but only when the camera has all but settled: on the way there the land would swallow it.
    let sinks = -(p.fwd[1] + (p.moon[1] - 1.08 * p.moon[2]) / p.lens * p.up[1]);
    let clear = if sinks > 1e-3 { (p.eye[1] - 0.02 - 0.9 * g.tall * p.high).max(0.05) / sinks } else { f64::MAX };
    let settled = ((p.sky - 0.8) / 0.2).clamp(0.0, 1.0);
    p.away = mix(p.away.min(clear).ln(), FAR.ln(), settled * settled * (3.0 - 2.0 * settled)).exp();
    p
}

/// Which shot when.
fn plan(long: f64, drops: &[(f64, f64, bool)], ground: &dyn Fn(f64) -> Ground) -> Vec<Cue> {
    // What each part of the song asks for, in order: when, which kind, and whether it is to the moment, whatever else has to make way.
    let mut asked: Vec<(f64, &[Shot], bool)> = vec![];
    let fill = |asked: &mut Vec<(f64, &[Shot], bool)>, from: f64, to: f64, kind: &'static [Shot]| {
        let n = ((to - from) / EACH).round().max(1.0) as usize;
        asked.extend((0..n).map(|k| (from + (to - from) * k as f64 / n as f64, kind, false)));
    };
    // The opening has a shot of its own.
    let mut quiet = 12.0;
    for &(from, to, _) in drops {
        let build = from - quiet > BEFORE + 9.0;
        let until = if build { from - BEFORE } else { from };
        if until - quiet > 9.0 {
            fill(&mut asked, quiet, until, &CALM);
        }
        if build {
            asked.push((from - BEFORE, &BUILD, false));
        }
        asked.push((from, &LANDS, true));
        if to - from > 24.0 {
            fill(&mut asked, from + (0.5 * (to - from)).min(16.0), to.min(long - HOME).max(from + 17.0), &GOES_ON);
        }
        quiet = to;
    }
    let home = drops.last().map_or(0.0, |d| d.0 + 13.0).max(long - HOME);
    if home - quiet > 9.0 {
        fill(&mut asked, quiet, home, if drops.is_empty() { &PLAIN } else { &CALM });
    }
    if home < long - LATEST {
        asked.push((home, &[Rest], true));
    }

    let mut cues = vec![Cue { shot: Touch, at: 0.0, travel: 0.0, side: 1.0, facing: 0.0, round: [0.0, 1.0, 0.0] }];
    for (i, &(when, kind, first)) in asked.iter().enumerate() {
        // The song may be too short for its opening, or for its end.
        if when <= 0.5 || when >= long - 1.0 {
            continue;
        }
        if first {
            // What set out too short a time ago to be seen at all makes way.
            while cues.len() > 1 && cues[cues.len() - 1].at + cues[cues.len() - 1].travel > when && !LANDS.contains(&cues[cues.len() - 1].shot) {
                cues.pop();
            }
        }
        let last = cues[cues.len() - 1];
        let t = if first { when } else { when.max(last.at + last.travel + REST) };
        let next = asked[i + 1..].iter().find(|a| a.2 || a.1 != kind).map_or(long, |a| a.0);
        let now = at(&cues, t, ground);
        // The first of its kind that has not been seen, or not as often as others; one that is too far off for the time there is lets the next
        // go before it. If none fits, the shot that is on goes on.
        let seen = |shot: Shot| cues.iter().filter(|c| c.shot == shot).count();
        let least = kind.iter().map(|&shot| seen(shot)).min().unwrap_or(0);
        let mut ones: Vec<Shot> = kind.to_vec();
        ones.sort_by_key(|&shot| seen(shot));
        let cue = |shot: Shot| {
            let (side, facing) = (if seen(shot).is_multiple_of(2) { 1.0 } else { -1.0 }, facing(&now));
            let there = pose(shot, 0.0, side, facing, &ground(t));
            let (round, turn) = between(&now, &there);
            (Cue { shot, at: t, travel: travel(&now, &there), side, facing, round }, turn)
        };
        // Not one it would have to turn right round for, if it can be helped.
        let fits = |(c, turn): &(Cue, f64)| c.shot != last.shot && seen(c.shot) == least && c.at + c.travel + REST <= next && *turn < 2.6;
        let one = ones.iter().map(|&shot| cue(shot)).find(fits).or_else(|| first.then(|| cue(ones[0]))).map(|c| c.0);
        cues.extend(one);
    }
    cues
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A song of `long` seconds whose record turns evenly.
    fn flown(long: f64, drops: &[(f64, f64, bool)]) -> (Flight, impl Fn(f64) -> Ground) {
        let turns = (long / 22.0).clamp(6.0, 14.0);
        let ground = move |t: f64| Ground::new((t / long).clamp(0.0, 1.0) * turns, turns, 1.35);
        (Flight::new(long, drops, &ground), ground)
    }

    /// Songs as they come: none, one, two or three drops, close ones, long ones, one at the very start, one to the very end.
    fn songs() -> Vec<(f64, Vec<(f64, f64, bool)>)> {
        vec![
            (169.0, vec![(41.2, 65.0, true), (82.3, 118.0, false), (126.9, 150.0, true)]),
            (214.0, vec![(58.0, 88.0, true), (140.0, 178.0, true)]),
            (240.0, vec![]),
            (187.0, vec![(96.0, 125.0, true)]),
            (262.0, vec![(30.0, 45.0, false), (52.0, 80.0, true), (118.0, 131.0, false), (160.0, 230.0, true)]),
            (150.0, vec![(4.0, 30.0, true), (120.0, 150.0, true)]),
            (201.0, (0..6).map(|k| (30.0 + 26.0 * f64::from(k), 38.0 + 26.0 * f64::from(k), k % 2 == 0)).collect()),
            (24.0, vec![(12.0, 20.0, true)]),
            (5.0, vec![]),
        ]
    }

    #[test]
    fn no_shot_comes_twice_before_all_of_its_kind_have_been_seen() {
        for (long, drops) in songs() {
            let shots: Vec<Shot> = flown(long, &drops).0.cues.iter().map(|c| c.shot).collect();
            // The one that comes again is one of a kind that has no other left.
            for (i, shot) in shots.iter().enumerate().filter(|(i, s)| shots[..*i].contains(s)) {
                let kinds = [&CALM[..], &BUILD, &LANDS, &GOES_ON, &PLAIN];
                assert!(kinds.iter().any(|k| k.contains(shot) && k.iter().all(|s| shots[..i].contains(s))), "{long}: {shots:?}");
            }
            assert!(shots.windows(3).all(|w| w[0] != w[1] && w[0] != w[2]), "{long}: {shots:?}");
            if long > 60.0 {
                assert!(shots[0] == Touch && *shots.last().unwrap() == Rest && shots.len() >= 6, "{long}: {shots:?}");
            }
        }
        // The song this was tuned with sees ten of the fifteen.
        assert!(flown(songs()[0].0, &songs()[0].1).0.cues.len() >= 9);
    }

    /// The owner: "moves too fast". A pan of 24 degrees a second at the most, and most of the time far less; nothing starts, stops or turns
    /// round with a jolt.
    #[test]
    fn the_camera_is_slow_and_never_jolts() {
        for (long, drops) in songs() {
            let path = flown(long, &drops).0.path;
            let hz = RATE as f64;
            let turning: Vec<f64> = path.windows(2).map(|w| between(&w[0], &w[1]).1 * hz).collect();
            let moving: Vec<V3> = path.windows(2).map(|w| mul(sub(w[1].eye, w[0].eye), hz)).collect();
            let most = |v: &[f64]| v.iter().copied().fold(0.0, f64::max);
            let mut calm = turning.clone();
            calm.sort_by(f64::total_cmp);
            assert!(most(&turning).to_degrees() < 25.0, "{long}: {:.1} degrees a second", most(&turning).to_degrees());
            assert!(calm[calm.len() / 2].to_degrees() < 6.0, "{long}: {:.1} at the middle", calm[calm.len() / 2].to_degrees());
            let jolts: Vec<f64> = moving.windows(2).map(|w| dot(sub(w[1], w[0]), sub(w[1], w[0])).sqrt()).collect();
            assert!(most(&jolts) < 0.030, "{long}: {:.4} at {:.2} s", most(&jolts), jolts.iter().position(|j| *j == most(&jolts)).unwrap() as f64 / hz);
        }
    }

    #[test]
    fn the_camera_keeps_clear_of_the_arm_and_the_land_and_the_cover_in_the_picture() {
        for (long, drops) in songs() {
            let (flight, ground) = flown(long, &drops);
            for (i, p) in flight.path.iter().enumerate() {
                let t = i as f64 / RATE as f64;
                let g = ground(t);
                assert!(g.to_arm(p.eye) > 0.10, "{long}: {:.3} from the arm at {t:.1} s", g.to_arm(p.eye));
                assert!(p.eye[1] > 0.55 * g.tall, "{long}: {:.3} high at {t:.1} s", p.eye[1]);
                let [x, y, r] = p.moon;
                assert!(x.abs() + r < 1.72 && y.abs() + r < 0.99 && (0.18..0.52).contains(&r), "{long}: the cover is at {x:.2} {y:.2} {r:.2} at {t:.1} s");
                let square = [dot(p.fwd, p.fwd) - 1.0, dot(p.up, p.up) - 1.0, dot(p.fwd, p.up)];
                assert!(square.iter().all(|v| v.abs() < 1e-6), "{long}: {square:?} at {t:.1} s");
            }
        }
    }

    #[test]
    fn a_drop_is_where_the_camera_sets_out() {
        let (long, drops) = &songs()[1];
        let cues = flown(*long, drops).0.cues;
        for (from, _, _) in drops {
            assert!(cues.iter().any(|c| c.at == *from && LANDS.contains(&c.shot)), "{cues:?}");
        }
    }
}
