//! The record Revolution plays (shaders/scenes/revolution.glsl), cut once a song. By jaserand-1985, from their fork of WaveForm; the camera
//! over it is ours (flight.rs).
//!
//! The whole song is one long strip of land, wound from the record's rim to its label: along the strip runs the song, across it the pitch.
//! A shader sees one frame and the last 4.27 s of sound, so the land, and the flight over it, which has to know a drop before it comes,
//! are worked out here.

use crate::analysis::listen::{Heard, PAD};
use crate::analysis::{HOP, N_BANDS, RATE};
use crate::flight::{Flight, Ground, Pose};

/// Places along the whole strip in `u_land`, and pitches across it (each the mean of four of the spectrum's).
pub const ROWS: usize = 8192;
pub const COLS: usize = 32;
const WIDE: usize = N_BANDS / COLS;
/// Seconds a turn takes on average, and the fewest and most turns of a record. This is how fast the land goes by: at 12 s a turn, as it
/// was first, a low flight crossed eleven of its own heights a second (the owner: "moves too fast").
const TURN: f64 = 22.0;
const TURNS: (f64, f64) = (6.0, 14.0);

/// The vec4s of a frame's camera (`u_eye`); the array's size in common.glsl must agree.
pub const EYE: usize = 7;

/// What the shader is told about one frame.
pub struct Heading {
    /// Turns played, their pace a second, the turns the song has, seconds a turn takes on average (`u_spin`).
    pub spin: [f64; 4],
    /// The camera (`u_eye`): where it is and its focal length; the way it looks, and how high over the record it is (0..1); what is up, and
    /// how far ahead what is in focus is. Each row is followed by its pace a second. Last, what is up when the song is over (x, z).
    pub eye: [[f32; 4]; EYE],
}

pub struct Record {
    turns: f64,
    spin: Vec<f64>,
    over: Vec<f64>,
    drops: Vec<(f64, f64, bool)>,
    pub flight: Flight,
    /// the variation of the look the flight is for
    seed: f64,
    /// `ROWS` rows of `COLS` RGBA pixels, the song's beginning first. Red: how loud that pitch was there. Green and blue: the left and the
    /// right channel, alpha: how intense the song was, the same for every pitch.
    pub land: Vec<u8>,
}

impl Record {
    /// `drops`: the start and end of each in seconds, and whether it is a big one. `seed`: the variation of the look (fly).
    pub fn of(h: &Heard, drops: &[(f64, f64, bool)], seed: f64) -> Record {
        Record::new(&h.spec, &h.s.flow, &h.s.energy, h.pcm.get(2 * PAD..).unwrap_or_default(), drops, seed)
    }

    /// `spec` (`N_BANDS` a tick), `flow`, the musical clock, and `energy`, the sections' intensity, at the analysis' rate; `pcm` both channels in
    /// turn, from the song's first sample.
    pub fn new(spec: &[f32], flow: &[f32], energy: &[f32], pcm: &[f32], drops: &[(f64, f64, bool)], seed: f64) -> Record {
        let n = (spec.len() / N_BANDS).max(2);
        let turns = (n as f64 / RATE as f64 / TURN).clamp(TURNS.0, TURNS.1);
        let spin = spin(flow, n, turns);
        let sides = sides(pcm, n);
        let over = over(spec, &sides);
        let land = land(spec, energy, &sides, drops, &spin, turns);
        let flight = flown(turns, &spin, &over, drops, seed);
        Record { turns, spin, over, drops: drops.to_vec(), flight, seed, land }
    }

    /// Have the camera fly as this variation of the look does.
    pub fn fly(&mut self, seed: f64) {
        if seed != self.seed {
            self.flight = flown(self.turns, &self.spin, &self.over, &self.drops, seed);
            self.seed = seed;
        }
    }

    /// At `t` seconds of the song. Before it begins (t under 0) the record turns as fast as at its beginning, and the camera is on its way.
    pub fn at(&self, t: f64) -> Heading {
        let x = t * RATE as f64;
        let turned = |x: f64| sample(&self.spin, x) + x.min(0.0) * (sample(&self.spin, 1.0) - self.spin[0]);
        let (played, next) = (turned(x), turned(x + 1.0));
        let seconds = self.spin.len() as f64 / RATE as f64 / self.turns;
        let row = |of: &dyn Fn(&Pose) -> [f64; 4]| {
            let at = |x: f64| {
                let path = &self.flight.path;
                let on = x.clamp(0.0, (path.len() - 1) as f64);
                let (a, b) = (of(&path[on as usize]), of(&path[(on as usize + 1).min(path.len() - 1)]));
                std::array::from_fn::<f64, 4, _>(|k| a[k] + (b[k] - a[k]) * (on.fract() + x.min(0.0)))
            };
            // The pace between the frame's two neighbours: the camera is where it says, whatever moment of the frame is drawn.
            let (now, before, after) = (at(x), at(x - 0.5), at(x + 0.5));
            [now.map(|v| v as f32), std::array::from_fn(|k| ((after[k] - before[k]) * RATE as f64) as f32)]
        };
        let [e, de] = row(&|p| [p.eye[0], p.eye[1], p.eye[2], p.lens]);
        let [f, df] = row(&|p| [p.fwd[0], p.fwd[1], p.fwd[2], p.high]);
        let [u, du] = row(&|p| [p.up[0], p.up[1], p.up[2], p.focus]);
        let home = self.flight.home;
        Heading { spin: [played, (next - played) * RATE as f64, self.turns, seconds], eye: [e, de, f, df, u, du, [home[0] as f32, home[2] as f32, 0.0, 0.0]] }
    }
}

fn flown(turns: f64, spin: &[f64], over: &[f64], drops: &[(f64, f64, bool)], seed: f64) -> Flight {
    let ground = |t: f64| Ground::new(sample(spin, t * RATE as f64), turns, sample(over, t * RATE as f64));
    Flight::new(spin.len() as f64 / RATE as f64, drops, &ground, seed)
}

fn sample(curve: &[f64], x: f64) -> f64 {
    let last = curve.len() - 1;
    let x = x.clamp(0.0, last as f64);
    let lo = x as usize;
    let hi = (lo + 1).min(last);
    curve[lo] + (curve[hi] - curve[lo]) * (x - lo as f64)
}

/// The mean of the values up to `half` before and after each one.
fn blurred(x: &[f64], half: usize) -> Vec<f64> {
    let mut total = vec![0.0; x.len() + 1];
    for (i, v) in x.iter().enumerate() {
        total[i + 1] = total[i] + v;
    }
    (0..x.len())
        .map(|i| {
            let (lo, hi) = (i.saturating_sub(half), (i + half + 1).min(x.len()));
            (total[hi] - total[lo]) / (hi - lo) as f64
        })
        .collect()
}

/// Turns played at each tick: loud passages turn the record a little faster. It ends on its last turn whatever the song did.
fn spin(flow: &[f32], n: usize, turns: f64) -> Vec<f64> {
    let at = |i: usize| flow.get(i.min(flow.len().saturating_sub(1))).copied().map_or(0.0, f64::from);
    let pace: Vec<f64> = (0..n).map(|i| 0.70 + 0.30 * ((at(i + 1) - at(i)) * RATE as f64).clamp(0.4, 1.6)).collect();
    let pace = blurred(&blurred(&pace, 2 * RATE), RATE);
    let mut sum = 0.0;
    let mut out: Vec<f64> = pace.iter().map(|v| (sum, sum += v).0).collect();
    let last = out[n - 1].max(1e-9);
    for v in &mut out {
        *v *= turns / last;
    }
    out
}

/// The left and the right channel's loudness at each tick, 1 the loudest there is in the song.
fn sides(pcm: &[f32], n: usize) -> [Vec<f64>; 2] {
    let loud = [0, 1].map(|c| {
        let at = |i: usize| {
            let piece = &pcm[(2 * i * HOP).min(pcm.len())..(2 * (i + 1) * HOP).min(pcm.len())];
            (piece.chunks_exact(2).map(|x| f64::from(x[c]).powi(2)).sum::<f64>() / (piece.len() / 2).max(1) as f64).sqrt()
        };
        blurred(&(0..n).map(at).collect::<Vec<f64>>(), 2)
    });
    let top = loud.iter().flatten().copied().fold(1e-6, f64::max);
    loud.map(|side| side.into_iter().map(|v| v / top).collect())
}

/// Pitch `c` at tick `i`; past the end, the last.
fn pitch(spec: &[f32], i: usize, c: usize) -> f64 {
    let i = i.min((spec.len() / N_BANDS).saturating_sub(1));
    spec.get(i * N_BANDS + c * WIDE..).map_or(0.0, |row| row[..WIDE].iter().map(|&v| f64::from(v)).sum::<f64>() / WIDE as f64)
}

/// How high over the land the low flight is at each tick, in ridges: lower where the land about it lies low, so that a quiet song has
/// mountains too.
fn over(spec: &[f32], sides: &[Vec<f64>; 2]) -> Vec<f64> {
    let n = sides[0].len();
    let low = |i: usize| if spec.is_empty() { 0.0 } else { pitch(spec, i, 9) };
    let ridge = |i: usize| 0.20 + 0.31 * (sides[0][i] + sides[1][i]) + 0.45 * low(i).powi(2);
    // The land in view was played since 4 s ago or will be within 18 s. Its high places count most.
    let about = blurred(&(0..n).map(|i| ridge(i).powi(4)).collect::<Vec<f64>>(), 11 * RATE);
    let high: Vec<f64> = (0..n).map(|i| (0.72 + 1.02 * about[(i + 7 * RATE).min(n - 1)].powf(0.25)).min(1.52)).collect();
    blurred(&blurred(&high, 3 * RATE), 3 * RATE)
}

fn land(spec: &[f32], energy: &[f32], sides: &[Vec<f64>; 2], drops: &[(f64, f64, bool)], spin: &[f64], turns: f64) -> Vec<u8> {
    let mut out = vec![0; ROWS * COLS * 4];
    let n = spec.len() / N_BANDS;
    if n == 0 {
        return out;
    }
    let heat: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 / RATE as f64;
            let drop = drops.iter().any(|&(a, b, _)| (a..b).contains(&t));
            0.55 * energy.get(i).copied().map_or(0.0, f64::from).clamp(0.0, 1.0) + if drop { 0.45 } else { 0.0 }
        })
        .collect();
    let heat = blurred(&heat, 4);
    let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    for (k, row) in out.chunks_exact_mut(4 * COLS).enumerate() {
        let edge = |k: usize| spin.partition_point(|&s| s < k as f64 / ROWS as f64 * turns);
        // Where the middle of this row was played, between two ticks, and every tick inside the row.
        let mid = (k as f64 + 0.5) / ROWS as f64 * turns;
        let hi = spin.partition_point(|&s| s < mid).clamp(1, spin.len() - 1);
        let part = ((mid - spin[hi - 1]) / (spin[hi] - spin[hi - 1]).max(1e-12)).clamp(0.0, 1.0);
        let inside = edge(k)..edge(k + 1);
        let read = |of: &dyn Fn(usize) -> f64| {
            let between = of(hi - 1) * (1.0 - part) + of(hi) * part;
            inside.clone().map(of).fold(between, f64::max)
        };
        let shared = [read(&|i| sides[0][i.min(n - 1)].sqrt()), read(&|i| sides[1][i.min(n - 1)].sqrt()), read(&|i| heat[i.min(n - 1)])].map(byte);
        for (c, pixel) in row.chunks_exact_mut(4).enumerate() {
            pixel[0] = byte(read(&|i| pitch(spec, i, c)));
            pixel[1..].copy_from_slice(&shared);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::SR;

    const S: usize = RATE;

    /// 170 s: quiet, a drop from 60 to 80 s, a close one from 90 to 100 s, quiet to the end; a note in band 40 at 20 s.
    fn song() -> Record {
        let loud = |i: usize| (60 * S..80 * S).contains(&i) || (90 * S..100 * S).contains(&i);
        let spec: Vec<f32> = (0..170 * S)
            .flat_map(|i| {
                let mut row = [if loud(i) { 0.6 } else { 0.1 }; N_BANDS];
                if (20 * S..20 * S + 30).contains(&i) {
                    row[40..44].fill(1.0);
                }
                row
            })
            .collect();
        let mut sum = 0.0;
        let flow: Vec<f32> = (0..170 * S).map(|i| (sum += if loud(i) { 1.4 } else { 0.5 } / S as f32, sum).1).collect();
        let energy: Vec<f32> = (0..170 * S).map(|i| if loud(i) { 1.0 } else { 0.2 }).collect();
        let pcm: Vec<f32> = (0..170 * SR).flat_map(|i| if loud(i * S / SR) { [0.5, 0.25] } else { [0.05, 0.0] }).collect();
        Record::new(&spec, &flow, &energy, &pcm, &[(60.0, 80.0, true), (90.0, 100.0, true)], 0.37)
    }

    #[test]
    fn the_whole_song_is_on_the_record_and_a_note_is_where_it_was_played() {
        let r = song();
        assert!(r.spin.is_sorted() && r.spin[0] == 0.0 && (r.spin.last().unwrap() - r.turns).abs() < 1e-9);
        let lit: Vec<usize> = (0..ROWS).filter(|k| r.land[(k * COLS + 10) * 4] == 255).collect();
        let place = |tick: usize| (r.spin[tick] / r.turns * ROWS as f64) as usize;
        assert!(lit[0].abs_diff(place(20 * S)) <= 1 && lit.last().unwrap().abs_diff(place(20 * S + 29)) <= 1, "{lit:?}");
        let there = |s: usize| &r.land[place(s * S) * COLS * 4..][..4];
        assert!(there(70)[1] > there(70)[2] && there(70)[3] > there(40)[3], "{:?} {:?}", there(70), there(40));
    }

    /// A turn of the record, and so the land under the low flight, takes 17 s at the least.
    #[test]
    fn the_land_goes_by_slowly() {
        let r = song();
        let pace = r.spin.windows(2).map(|w| (w[1] - w[0]) * S as f64).fold(0.0, f64::max);
        assert!(pace < 1.0 / 17.0, "{pace}");
    }

    /// What the shader measures the record with is what the camera is flown by.
    #[test]
    fn the_shader_has_the_same_measures() {
        use crate::flight::{ARM, INNER, OUTER, PIVOT, STEEP, TALLEST};
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders");
        let read = |name: &str| std::fs::read_to_string(root.join(name)).unwrap();
        let (look, common) = (read("scenes/revolution.glsl"), read("lib/common.glsl"));
        for want in [
            format!("LROWS = {ROWS}.0, LCOLS = {COLS}.0;"),
            format!("INNER = {INNER:.2}, OUTER = {OUTER:.2},"),
            format!("PIVOT = {PIVOT:.2}, ARM = {ARM:.1};"),
            format!("TALL = min({STEEP:.1} * PIT, {TALLEST:.3});"),
            "HUNG = max(0.0, 1.3 * TALL - 0.17);".to_owned(),
        ] {
            assert!(look.contains(&want), "revolution.glsl lacks: {want}");
        }
        assert!(common.contains(&format!("u_eye[{EYE}]")), "common.glsl");
    }

    /// A video may begin before its song (Revolution's needle comes down first): the record turns then as it does at the song's beginning, and
    /// neither it nor the camera jumps where the song sets in.
    #[test]
    fn before_the_song_it_turns_already() {
        let r = song();
        let (a, b, c) = (r.at(-1.0 / 60.0), r.at(0.0), r.at(1.0 / 60.0));
        assert!(b.spin[0] == 0.0 && a.spin[0] < 0.0 && (a.spin[0] + c.spin[0]).abs() < 1e-6, "{:?} {:?} {:?}", a.spin, b.spin, c.spin);
        let step = |p: &Heading, q: &Heading| std::array::from_fn::<f32, 3, _>(|k| q.eye[0][k] - p.eye[0][k]);
        assert!(step(&a, &b).iter().zip(step(&b, &c)).all(|(x, y)| (x - y).abs() < 1e-4));
        assert!(r.at(-1.2).eye.iter().flatten().all(|v| v.is_finite()));
    }

    #[test]
    fn it_reads_the_same_at_every_rate_and_a_short_silence_is_a_record_too() {
        let r = song();
        for fps in [24, 25, 30, 50] {
            assert_eq!(r.at((63 * fps) as f64 / fps as f64).eye, r.at(63.0).eye, "{fps}");
        }
        let none = Record::new(&[], &[], &[], &[], &[], 0.37);
        let at = none.at(0.05);
        assert!(at.spin.iter().all(|v| v.is_finite()) && at.eye.iter().flatten().all(|v| v.is_finite()) && none.land.iter().all(|&v| v == 0));
    }
}
