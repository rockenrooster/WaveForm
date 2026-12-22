//! Kintsugi's pieces, measured (shaders/scenes/kintsugi.glsl, core::kintsugi): does any go through another, does any move with a jolt
//! (`waveform-engine dev kintsugi-check`; tests/kintsugi.rs does it on the tests' own song).
//!
//! The owner's notes on the first draft (2026-12-21): "lots of z fighting in the shards", "shards going back to the same place and
//! stopping abruptly is jarring", "kick waves during full shard separations are also jarring for the shards". Measured, that draft had 30
//! to 90 pairs of pieces through each other in a drop, 99 px deep; a kick changed a piece's pace by 35 to 50 px a frame at once, and all
//! of them came home at 19 to 26 px a frame and stood still on the next.
//!
//! Where a piece is on a frame is read back from the look's own vertex stage, fed by the engine: there is no second copy of the motion to
//! keep in step. Lengths are units of the picture's plane; PX makes pixels of a 1440p picture of them.

use std::collections::BTreeMap;
use std::path::Path;

use waveform_core::analysis::project::Features;
use waveform_core::colors::hex_to_linear;
use waveform_core::kintsugi::{self, Flight, Shard, V2};
use waveform_core::{np, scenes};

use crate::engine::{Engine, Scene, Shot};

pub const PX: f64 = 720.0;
/// How far off the eye is (kintsugi.glsl).
const EYE: f64 = 3.6;
/// How far a piece's outline must be inside another to count: 2 px.
pub const NEAR: f64 = 0.003;

type V3 = [f64; 3];

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Where a piece is on a frame, as the camera has it: its middle, and its own x and y axes.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub at: V3,
    pub x: V3,
    pub y: V3,
}

/// Two pieces that go through each other, and how deep.
#[derive(Clone, Copy, Debug)]
pub struct Touch {
    pub a: usize,
    pub b: usize,
    pub deep: f64,
}

/// The pieces of one seed's sheet.
pub struct Pieces {
    pub shards: Vec<Shard>,
    /// each one's upper outline about its middle, the box round it (least x and y, most x and y), and how far it reaches
    outline: Vec<Vec<V2>>,
    bounds: Vec<[f64; 4]>,
    reach: Vec<f64>,
}

impl Pieces {
    pub fn new(seed: f64) -> Pieces {
        let shards = kintsugi::shards(seed);
        let outline: Vec<Vec<V2>> = shards.iter().map(|s| s.upper.iter().map(|p| [p[0] - s.mid[0], p[1] - s.mid[1]]).collect()).collect();
        let bounds = outline
            .iter()
            .map(|o| o.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]));
        let reach = outline.iter().zip(&shards).map(|(o, s)| o.iter().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max) + 0.5 * s.thick);
        Pieces { bounds: bounds.collect(), reach: reach.collect(), outline, shards }
    }

    /// How deep a point of b's own frame is inside b: how far from its nearest face, or none of it.
    fn deep(&self, b: usize, [u, v, w]: V3) -> Option<f64> {
        let (thick, [x0, y0, x1, y1]) = (self.shards[b].thick, self.bounds[b]);
        if !(w < 0.0 && w > -thick && u > x0 && v > y0 && u < x1 && v < y1) {
            return None;
        }
        let o = &self.outline[b];
        let (mut inside, mut nearest) = (false, f64::INFINITY);
        for (i, q) in o.iter().enumerate() {
            let next = o[(i + 1) % o.len()];
            let (e, r) = ([next[0] - q[0], next[1] - q[1]], [u - q[0], v - q[1]]);
            inside ^= (r[1] < 0.0) != (r[1] < e[1]) && r[0] < r[1] * e[0] / e[1];
            let t = ((r[0] * e[0] + r[1] * e[1]) / (e[0] * e[0] + e[1] * e[1]).max(1e-12)).clamp(0.0, 1.0);
            nearest = nearest.min((r[0] - t * e[0]).hypot(r[1] - t * e[1]));
        }
        inside.then(|| nearest.min(-w).min(w + thick))
    }

    /// The pieces that go through each other by more than `least`, the deepest first: every edge of one's upper and lower outline is
    /// looked at in the other's own frame. seen: only what is in the picture.
    pub fn touching(&self, places: &[Place], least: f64, seen: bool) -> Vec<Touch> {
        let shown: Vec<usize> = (0..places.len())
            .filter(|&i| {
                let (at, reach) = (places[i].at, self.reach[i]);
                let w = 1.0 - at[2] / EYE;
                !seen || w > 0.15 && at[0].abs() < 1.95 * w + reach && at[1].abs() < 1.12 * w + reach
            })
            .collect();
        let up: Vec<V3> = places.iter().map(|p| cross(p.x, p.y)).collect();
        let mut found: BTreeMap<(usize, usize), f64> = BTreeMap::new();
        for &a in &shown {
            for &b in &shown {
                let ((pa, pb), (sa, sb)) = ((&places[a], &places[b]), (&self.shards[a], &self.shards[b]));
                let d = sub(pa.at, pb.at);
                if a == b || dot(d, d) >= (self.reach[a] + self.reach[b]).powi(2) {
                    continue;
                }
                let (high, lean) = (dot(d, up[b]), (1.0 - dot(up[a], up[b]).powi(2)).max(0.0).sqrt() * self.reach[a] + sa.thick);
                if high - lean >= 0.0 || high + lean <= -sb.thick {
                    continue; // clear above or below
                }
                for (outline, down) in [(&sa.upper, 0.0), (&sa.under, sa.thick)] {
                    let seen_from_b = |p: &V2| {
                        let q = [p[0] - sa.mid[0], p[1] - sa.mid[1]];
                        let p: V3 = std::array::from_fn(|k| d[k] + q[0] * pa.x[k] + q[1] * pa.y[k] - down * up[a][k]);
                        [dot(p, pb.x), dot(p, pb.y), dot(p, up[b])]
                    };
                    let around: Vec<V3> = outline.iter().map(seen_from_b).collect();
                    for (i, p) in around.iter().enumerate() {
                        let next = around[(i + 1) % around.len()];
                        for t in [0.0, 0.25, 0.5, 0.75] {
                            // points closer together than anything is thick
                            if let Some(deep) = self.deep(b, std::array::from_fn(|k| p[k] + t * (next[k] - p[k]))).filter(|deep| *deep > least) {
                                let worst = found.entry((a.min(b), a.max(b))).or_default();
                                *worst = worst.max(deep);
                            }
                        }
                    }
                }
            }
        }
        let mut out: Vec<Touch> = found.into_iter().map(|((a, b), deep)| Touch { a, b, deep }).collect();
        out.sort_by(|p, q| q.deep.total_cmp(&p.deep));
        out
    }
}

/// The pieces of a sheet on the frames of one song.
pub struct Sheet<'a> {
    f: &'a Features,
    eng: Engine,
    scene: Scene,
    ring: Scene,
    pal: Vec<[f32; 3]>,
    pub seed: f64,
    pub pieces: Pieces,
}

impl<'a> Sheet<'a> {
    pub fn new(root: &Path, f: &'a Features, seed: f64) -> Result<Sheet<'a>, String> {
        let mut eng = Engine::new(root, 64, 36, 1)?;
        eng.shutter = 0.0;
        let (scene, ring) = (eng.load_asked("kintsugi", &["v_w", "v_X", "v_Y"], 9)?, eng.load("circle_none")?);
        let named = scenes::palette_hex(root)?;
        let pal = named.iter().find(|p| p.0 == "static").ok_or("no palette \"static\"")?.1.iter().map(|h| hex_to_linear(h)).collect();
        let mut sheet = Sheet { f, eng, scene, ring, pal, seed, pieces: Pieces::new(seed) };
        sheet.cut(seed)?;
        Ok(sheet)
    }

    /// Another sheet, the same song.
    pub fn cut(&mut self, seed: f64) -> Result<(), String> {
        if seed != self.seed {
            (self.seed, self.pieces) = (seed, Pieces::new(seed));
        }
        let points: Vec<f32> = self.pieces.shards.iter().flat_map(|s| s.vertex).collect();
        self.scene.ask(&points)
    }

    /// Every piece's place on frame i.
    pub fn places(&mut self, i: usize) -> Vec<Place> {
        let shot = Shot { mix: 0.0, pal: &self.pal, seed: self.seed, fade: 1.0, overlay: 0.0 };
        self.eng.frame(self.f, i, &mut self.scene, None, Some(&mut self.ring), &shot);
        let three = |v: &[f32]| [v[0], v[1], v[2]].map(f64::from);
        self.scene.said().chunks_exact(9).map(|v| Place { at: three(v), x: three(&v[3..]), y: three(&v[6..]) }).collect()
    }

    /// (speed, jolt) of frames first ..= last, both inside the song: what the quickest twentieth of the plates in the picture move in a
    /// frame, and how much that changes from one frame to the next, px.
    pub fn pace(&mut self, first: usize, last: usize) -> Vec<(f64, f64)> {
        let mut on_screen = |i: usize| -> Vec<V2> {
            let places = self.places(i);
            let plates = places.iter().zip(&self.pieces.shards).filter(|(_, s)| !s.sliver);
            plates.map(|(p, _)| [0, 1].map(|k| p.at[k] / (1.0 - p.at[2] / EYE).max(0.15) * PX)).collect()
        };
        let top = |mut v: Vec<f64>| if v.is_empty() { 0.0 } else { np::percentile_mut(&mut v, 95.0) };
        let (mut before, mut now) = (on_screen(first - 1), on_screen(first));
        let mut out = Vec::new();
        for i in first..=last {
            let after = on_screen(i + 1);
            let here: Vec<usize> = (0..now.len()).filter(|&k| now[k][0].abs() < 1280.0 && now[k][1].abs() < 720.0).collect();
            let moved = |k: usize| ([0, 1].map(|c| after[k][c] - now[k][c]), [0, 1].map(|c| now[k][c] - before[k][c]));
            let speed = here.iter().map(|&k| moved(k).0).map(|v| v[0].hypot(v[1])).collect();
            let jolt = here.iter().map(|&k| moved(k)).map(|(v, was)| (v[0] - was[0]).hypot(v[1] - was[1])).collect();
            out.push((top(speed), top(jolt)));
            (before, now) = (now, after);
        }
        out
    }
}

/// The song's drops as the pieces live them.
pub fn flights(f: &Features) -> Vec<Flight> {
    let events: Vec<(usize, usize, bool)> = f.events.iter().map(|&(a, b, main)| (a, b + usize::from(b >= f.n), main)).collect();
    kintsugi::flights(&events, &(0..f.n).map(|i| i as f64 / f.fps as f64).collect::<Vec<f64>>())
}

/// Are pieces in the air at t seconds, but for the blows themselves (and the breath before a second one)?
pub fn adrift(f: &Features, fly: &[Flight], t: f64) -> bool {
    let struck = |x: &Flight| {
        x.drops.iter().enumerate().any(|(k, d)| {
            let hit = d.0 as f64 / f.fps as f64;
            t > hit - if k > 0 { 1.05 } else { 0.02 } && t < hit + 0.5
        })
    };
    fly.iter().any(|x| t > x.a && t <= x.last) && !fly.iter().any(struck)
}
