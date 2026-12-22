//! The drop finder (drops_from: what a drop is, and how well it finds them) and the drops of a song (drop_part). Every curve is in
//! numpy's precision (the loudness sums in double; the sub-bass, highs and bass powers in float32, summed in float32), and every
//! comparison of a float32 in float32: the rules were tuned on those numbers.

use std::collections::{BTreeMap, HashMap};

use super::beats::{Beats, beat_map};
use super::listen::{DropCurves, Heard};
use super::{EXACT, N_BANDS, RATE, SR, frame_at, ms_of};
use crate::np::{self, Mode};

pub const NEW_GAP: f64 = 5.0;
pub const PRE_DARK: f64 = -3.0;
pub const BREAK_S: f64 = 1.0;
pub const LIFT_BASS: f64 = -0.7;
pub const LIFT_GAP: usize = 7;
pub const PICKUP_S: f64 = 0.2;
pub const PICKUP_DB: f64 = 3.0;

/// The finder's optional rules (drops_from says what each does): all on, as the engine runs; `dev drop-rules` turns them one by one
/// to show what each adds or takes away.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    pub arrival_onset: bool,
    /// seconds of other music before a later bright drop that make it main (NEW_GAP; it was 8)
    pub new_gap: f64,
    /// a pre-drop makes the drop after it main only when darker than this (PRE_DARK; off: infinity)
    pub pre_dark: f64,
    pub soft_returns: bool,
    pub chorus_repeat: bool,
    pub returns_inside: bool,
    pub plateau_arrival: bool,
    pub lifts: bool,
    /// a hit whose sub-bass only comes with the next one, a moment later, is a pick-up to that one
    pub pickups: bool,
    /// of two close starts, the one a whole number of half bars from the song's other drops
    pub bars: bool,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules {
            arrival_onset: true,
            new_gap: NEW_GAP,
            pre_dark: PRE_DARK,
            soft_returns: true,
            chorus_repeat: true,
            returns_inside: true,
            plateau_arrival: true,
            lifts: true,
            pickups: true,
            bars: true,
        }
    }
}

/// A drop as the finder returns it: (start, end, main) in ticks; a pinned one also its time and its exact start.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub a: usize,
    pub b: usize,
    pub main: bool,
    /// a drop from the list: its time in seconds (the list's own) and its start in whole 1/EXACT s
    pub pinned: Option<(f64, i64)>,
}

/// One drop of the song's list (config.toml [drops], the app's Drops sheet): its time, main or soft.
#[derive(Clone, Debug, PartialEq)]
pub enum Pin {
    Seconds(f64),
    Text(String),
}

impl Pin {
    /// Python's `str(x)`: a number as repr writes it.
    fn text(&self) -> String {
        match self {
            Pin::Seconds(v) => py_float_repr(*v),
            Pin::Text(s) => s.clone(),
        }
    }
}

/// One drop of a list as it is written: its time in seconds, and whether it is a main one. A number of seconds (73.4), or minutes
/// and seconds ("1:13.4", "1:02:03.5" with hours), "soft" after it for a soft drop. None: it is no time.
pub fn pin_time(text: &str) -> Option<(f64, bool)> {
    let s = text.to_lowercase();
    let main = !s.contains("soft");
    let s = s.replace("soft", "");
    let parts: Vec<&str> = s.trim().split(':').collect();
    if parts.len() > 3 {
        return None;
    }
    let mut t = 0.0;
    for (k, part) in parts.iter().enumerate() {
        let v = part.trim().parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0)?;
        let whole = k + 1 == parts.len() || v.fract() == 0.0; // only the seconds have decimals
        if !whole || (k > 0 && v >= 60.0) {
            return None;
        }
        t = t * 60.0 + v;
    }
    Some((t, main))
}

/// Python's repr of a float (the shortest text that reads back to it; a whole number keeps ".0").
pub fn py_float_repr(v: f64) -> String {
    if v.is_finite() && v == v.trunc() && v.abs() < 1e16 { format!("{v:.1}") } else { format!("{v}") }
}

/// The drops of a song's list that are still the finder's own as it found them: {millisecond in the list: (start tick, end tick, the
/// next found drop's start tick)}, the snapshot saved when its drops were accepted.
pub type Kept = BTreeMap<i64, (usize, usize, Option<NextStart>)>;

#[derive(Clone, Debug, PartialEq)]
pub enum NextStart {
    Tick(usize),
    Placed,
}

/// How sure the finder is of each drop it found: start tick -> (confidence, reason), ("check", "Two possible starts") or (None, None)
/// when it is sure. A review flag for the owner's ear, not a probability. Never for a list by ear.
pub type Evidence = HashMap<usize, (Option<&'static str>, Option<&'static str>)>;

struct Ctx<'a> {
    n: usize,
    fps: usize,
    cs: Vec<f64>,
    cu: Vec<f64>,
    ca: Vec<f64>,
    cb: Vec<f64>,
    lc: Vec<f64>,
    t: f64,
    bfl: Vec<f32>,
    bf1: Vec<f64>,
    b_floor: f64,
    bb: f64,
    sb: f64,
    ab: f64,
    breath: Vec<f64>,
    s3: Vec<f64>,
    s60: Vec<f64>,
    sub: &'a [f32],
    bs: &'a [f32],
    beats: Beats,
    strong: Vec<(usize, f64, f64)>,
    cache: std::cell::RefCell<HashMap<usize, Opening>>,
    spec: Option<&'a [f32]>,
    mid_bands: Vec<usize>,
    rules: Rules,
}

#[derive(Clone, Copy, Debug)]
struct Opening {
    ok: bool,
    f4: f64,
    b1: f64,
    sub_a: f64,
    sub_b: f64,
    br: f64,
    a05: f64,
    a1: f64,
    bass_light: bool,
}

fn f32_powf_cumsum(x: &[f32]) -> Vec<f64> {
    // np.concatenate([[0.0], np.cumsum(10 ** (x / 10))]) of a float32 curve: powf and the sum in float32
    let mut s = 0.0f32;
    std::iter::once(0.0)
        .chain(x.iter().map(|&v| {
            s += 10f32.powf(v / 10.0f32);
            f64::from(s)
        }))
        .collect()
}

fn mean_f32(x: &[f32]) -> f32 {
    np::mean_f32(x)
}

fn min_f64(x: &[f64]) -> f64 {
    x.iter().copied().fold(f64::INFINITY, |a, b| if b < a || b.is_nan() { b } else { a })
}

impl<'a> Ctx<'a> {
    /// The song's levels and beats, as the rules below ask for them.
    fn new(hits: &[[f32; 4]], curves: &'a DropCurves, fps: usize, spec: Option<&'a [f32]>, rules: Rules) -> Ctx<'a> {
        let (pl, bs, sub, air) = (&curves.pl, &curves.bs[..], &curves.sub[..], &curves.air[..]);
        let n = pl.len();
        let cs = np::cumsum0(pl.iter().map(|&v| 10f64.powf(v / 10.0)));
        let cu = f32_powf_cumsum(sub);
        let idx_mean = |k: usize| -> Vec<f64> {
            (0..n)
                .map(|i| {
                    let (lo, hi) = (i.saturating_sub(k), (i + k).min(n));
                    10.0 * ((cs[hi] - cs[lo]) / (hi - lo).max(1) as f64 + 1e-12).log10()
                })
                .collect()
        };
        let one = vec![1.0 / fps as f64; fps];
        let (l4, lc) = (idx_mean(fps / 8), idx_mean(fps));
        let t = np::percentile(&lc, 95.0);
        let w = 15;
        let padded = np::pad_edge(bs, w, w);
        let bfl: Vec<f32> = (0..n).map(|i| np::percentile(&padded[i..i + 2 * w + 1], 20.0)).collect();
        let to64 = |x: &[f32]| -> Vec<f64> { x.iter().map(|&v| f64::from(v)).collect() };
        let bf1 = np::convolve(&to64(&bfl), &one, Mode::Same);
        let b_floor = np::percentile(&bf1, 95.0);
        let bb = np::percentile(&np::convolve(&to64(bs), &one, Mode::Same), 95.0);
        let sb = np::percentile(&np::convolve(&to64(sub), &one, Mode::Same), 95.0);
        let breath: Vec<f64> = (0..n).map(|i| (l4[i] - t) + 0.5 * (f64::from(bfl[i]) - b_floor).min(0.0)).collect();
        let s3 = np::convolve(&to64(sub), &[1.0 / 18.0; 18], Mode::Same);
        let sub_power: Vec<f64> = sub.iter().map(|&v| f64::from(10f32.powf(v / 10.0f32))).collect();
        let s60: Vec<f64> = np::convolve(&sub_power, &one, Mode::Same).into_iter().map(|v| 10.0 * (v + 1e-12).log10()).collect();
        let ca = f32_powf_cumsum(air);
        let cb = f32_powf_cumsum(bs);
        let ab = np::percentile(&np::convolve(&to64(air), &one, Mode::Same), 95.0);
        let beats = beat_map(hits, fps);
        let strong: Vec<(usize, f64, f64)> = hits
            .iter()
            .filter(|h| h[1] >= 0.7f32 && h[0] > (2 * fps) as f32 && h[0] < (n as i64 - 5 * fps as i64) as f32)
            .map(|h| (h[0] as usize, f64::from(h[1]), f64::from(h[3])))
            .collect();
        let centres = np::geomspace(30.0, 16000.0, N_BANDS + 2);
        let mid_bands: Vec<usize> = (0..N_BANDS).filter(|&k| centres[k + 1] >= 250.0 && centres[k + 1] <= 4000.0).collect();
        Ctx {
            n,
            fps,
            cs,
            cu,
            ca,
            cb,
            lc,
            t,
            bfl,
            bf1,
            b_floor,
            bb,
            sb,
            ab,
            breath,
            s3,
            s60,
            sub,
            bs,
            beats,
            strong,
            cache: Default::default(),
            spec,
            mid_bands,
            rules,
        }
    }

    fn m(&self, a: i64, b: i64) -> f64 {
        self.span(&self.cs, a, b)
    }

    /// 10 log10 of the mean of the curve whose running sums are c, over [max(a, 0), min(b, n)) (a negative end counts
    /// from the back, as Python's index does).
    fn span(&self, c: &[f64], a: i64, b: i64) -> f64 {
        let (a, b) = (a.max(0), b.min(self.n as i64));
        let at = |i: i64| if i < 0 { c[(c.len() as i64 + i) as usize] } else { c[i as usize] };
        10.0 * ((at(b) - at(a)) / (b - a).max(1) as f64 + 1e-12).log10()
    }

    fn ms(&self, a: i64, b: i64) -> f64 {
        self.span(&self.cu, a, b)
    }

    fn bright(&self, a: i64, b: i64) -> f64 {
        self.span(&self.ca, a, b) - self.ab
    }

    fn mbass(&self, a: i64, b: i64) -> f64 {
        self.span(&self.cb, a, b)
    }

    fn onbeat(&self, j: usize) -> bool {
        self.beats.on(j as f64 / self.fps as f64, 0.045)
    }

    /// What the hit at tick j opens, in dB against the song's levels.
    fn f(&self, j: usize) -> Opening {
        if let Some(o) = self.cache.borrow().get(&j) {
            return *o;
        }
        let (fps, n) = (self.fps as i64, self.n as i64);
        let ji = j as i64;
        let w0 = (ji - 3 * fps).max(0);
        let hi = (ji - 1).max(w0 + 1);
        let br = min_f64(&self.breath[w0 as usize..(hi.min(n)) as usize]);
        let (a05, a1, f4, b1) =
            (self.m(ji, ji + fps / 2) - self.t, self.m(ji, ji + fps) - self.t, self.m(ji, ji + 4 * fps) - self.t, self.m(ji - fps, ji) - self.t);
        let slice32 = |a: i64, b: i64| -> &[f32] {
            let (a, b) = (a.clamp(0, n) as usize, b.clamp(0, n) as usize);
            if b > a { &self.sub[a..b] } else { &self.sub[0..0] }
        };
        let sub_a = f64::from(mean_f32(slice32(ji + 2, ji + 20))) - self.sb;
        let sub_b = f64::from(mean_f32(slice32((ji - 30).max(0), ji - 2))) - self.sb;
        let s3 = &self.s3[j..(j + 4 * self.fps).min(self.n)];
        let sub_p = np::percentile(s3, 75.0) - self.sb;
        let mb = f64::from(np::median(&self.bs[j..(j + 4 * self.fps).min(self.n)])) - self.bb;
        let fb = f64::from(np::percentile(&self.bs[(j + 3).min(self.n)..(j + 27).min(self.n)], 20.0)) - self.bb;
        let (x, y) = ((ji - fps).max(0) as usize, (ji - 3).max(1) as usize);
        let bfb = f64::from(mean_f32(&self.bfl[x..y.max(x)])) - self.b_floor;
        let sub_in = sub_a >= -8.0 && sub_p >= -8.0 && (sub_a >= sub_p - 4.0 || (sub_a >= sub_p - 7.0 && a05 >= f4 - 1.5));
        let bass = fb >= mb - 8.0 && mb >= -8.0;
        let top = if a1 > a05 { a1 } else { a05 };
        let arrives = sub_a - sub_b >= 5.0 || fb - bfb >= 8.0 || (top - b1 >= 3.0 && a1 >= f4 - 3.0);
        let breath_ok = br <= -12.0 || sub_a - sub_b >= 10.0;
        let ok = breath_ok && f4 >= -5.0 && sub_in && bass && arrives;
        let o = Opening { ok, f4, b1, sub_a, sub_b, br, a05, a1, bass_light: !(sub_in && bass) && breath_ok && f4 >= -5.0 && arrives };
        self.cache.borrow_mut().insert(j, o);
        o
    }

    fn openings(&self, w0: i64, w1: i64) -> Vec<usize> {
        let opens = |&j: &usize| w0 <= j as i64 && (j as i64) < w1 && self.onbeat(j) && self.f(j).ok && self.pickup(j).is_none();
        self.strong.iter().map(|s| s.0).filter(opens).collect()
    }

    /// The hit that j is only a pick-up to: the next opening within PICKUP_S, when the sub-bass is not there yet between the two
    /// (PICKUP_DB under what comes with it). f() looks a third of a second ahead, so a note of the fill a sixteenth before the drop of a slow
    /// song had the drop's own sub-bass counted as its own: three of the ten main drops of the first three songs marked by ear after the
    /// other rules were made were found there, 0.15 to 0.17 s early (2026-12-22). Anything from 0 to 5 dB finds all ten, and moves no drop of
    /// the 37 songs before.
    fn pickup(&self, j: usize) -> Option<usize> {
        if !self.rules.pickups {
            return None;
        }
        let near = (PICKUP_S * self.fps as f64) as usize;
        let k = self.strong.iter().map(|s| s.0).find(|&k| k > j + 3 && k <= j + near && self.onbeat(k) && self.f(k).ok)?;
        (self.sub_until(j, k) <= self.f(k).sub_a - PICKUP_DB).then_some(k)
    }

    /// The other starts a drop at a could have: openings from 3 s before it to 1 s after that bring the sub-bass nearly as it does.
    fn rivals(&self, a: usize) -> Vec<usize> {
        let (ai, fps) = (a as i64, self.fps as i64);
        let arrives = |j: usize| self.f(j).sub_a - self.f(j).sub_b;
        let here = arrives(a);
        self.openings(ai - 3 * fps, ai + fps + 1).into_iter().filter(|&j| j.abs_diff(a) > self.fps / 6 && arrives(j) >= here - 6.0).collect()
    }

    /// The sub-bass from just after hit j to just before hit k, dB against the song's level.
    fn sub_until(&self, j: usize, k: usize) -> f64 {
        f64::from(mean_f32(&self.sub[(j + 2).min(self.n)..(k - 1).min(self.n)])) - self.sb
    }

    fn first_onset(&self, j: usize) -> usize {
        for &(jj, _, lo) in &self.strong {
            if j as i64 - 8 <= jj as i64 && (jj as i64) < j as i64 - 2 && lo >= 0.6 {
                let top = self.bs[jj..j].iter().copied().fold(f32::NEG_INFINITY, f32::max);
                if f64::from(top) >= self.bb - 12.0 {
                    return jj;
                }
            }
        }
        j
    }

    /// The music stops and starts again right after: that is the drop.
    fn settle(&self, j: usize) -> usize {
        let mut j2 = j;
        for jj in self.openings(j as i64 + 9, j as i64 + 3 * self.fps as i64) {
            let f = self.f(jj);
            if f.b1 <= f.f4 - 4.5 && f.sub_b <= -15.0 {
                j2 = jj;
            }
        }
        self.first_onset(j2)
    }

    fn arrival(&self, jj: usize) -> usize {
        if !self.rules.arrival_onset {
            return jj;
        }
        let f = self.f(jj);
        let here = f.sub_a - f.sub_b;
        self.openings(jj as i64 - self.fps as i64, jj as i64)
            .into_iter()
            .find(|&j2| {
                let g = self.f(j2);
                g.sub_a - g.sub_b >= here + 6.0
            })
            .unwrap_or(jj)
    }

    fn lvl(&self, x: usize, y: usize) -> f64 {
        if y > x { np::median(&self.lc[x..y.min(self.n)]) - self.t } else { -99.0 }
    }

    fn breakdown(&self, j: usize, b: usize) -> Option<usize> {
        let fps = self.fps;
        let window = &self.lc[j.min(self.n)..(j + 8 * fps).min(b).min(self.n).max(j.min(self.n))];
        let reference = if window.is_empty() { f64::NAN } else { np::median(window) };
        let (mut r1, mut r2, mut r3) = (0usize, 0usize, 0usize);
        for e in j + 8 * fps..b {
            r1 = if self.lc[e] < reference - 4.0 { r1 + 1 } else { 0 };
            r2 = if self.bf1[e] < self.b_floor - 20.0 { r2 + 1 } else { 0 };
            r3 = if self.s60[e] < self.sb - 8.0 { r3 + 1 } else { 0 };
            if r1 >= 5 * fps {
                return Some(e + 1 - r1);
            }
            if r2 >= 3 * fps {
                return Some(e + 1 - r2);
            }
            if r3 >= 4 * fps {
                return Some(e + 1 - r3);
            }
        }
        None
    }

    fn breath_min(&self, a: i64, b: i64) -> f64 {
        let (a, b) = (a.max(0) as usize, (b.max(0) as usize).min(self.n));
        min_f64(&self.breath[a.min(b)..b])
    }

    /// Is jj a bigger arrival than the stretch since j?
    fn gain(&self, j: usize, jj: usize) -> bool {
        let fps = self.fps as i64;
        let (j, jj) = (j as i64, jj as i64);
        let (x0, x1) = (j + fps / 2, jj - fps);
        if jj - j < 3 * fps || self.breath_min(jj - (1.5 * fps as f64) as i64, jj) > -12.0 {
            return false;
        }
        let y1 = (jj + 8 * fps).min(self.n as i64);
        self.ms(jj, y1) - self.ms(x0, x1) >= 2.0 || (self.m(jj, y1) - self.m(x0, x1) >= 2.0 && self.m(x0, x1) - self.t <= -3.5)
    }

    /// A section of its own at drop level, the sub-bass arriving with it: not a build-up.
    fn real(&self, j: usize, b: usize) -> bool {
        let fps = self.fps;
        b as i64 - j as i64 >= 6 * fps as i64 && self.m(j as i64, (j + 8 * fps).min(b) as i64) - self.t >= -2.5 && {
            let f = self.f(j);
            f.sub_a - f.sub_b >= 5.0
        }
    }

    /// The mid bands' movement over the 8 s from tick j, as a unit pattern (None when the song ends first).
    fn pattern(&self, j: i64) -> Option<(Vec<f32>, usize)> {
        let spec = self.spec?;
        let rows_total = spec.len() / N_BANDS;
        let a = j.max(0) as usize;
        let b = ((j + 8 * self.fps as i64).max(0) as usize).min(rows_total);
        let rows: Vec<usize> = (a..b.max(a)).step_by(4).collect();
        if rows.len() < 8 * self.fps / 4 {
            return None;
        }
        let k = self.mid_bands.len();
        // Fortran order: column by column
        let mut x = vec![0f32; rows.len() * k];
        for (c, &band) in self.mid_bands.iter().enumerate() {
            let col = &mut x[c * rows.len()..(c + 1) * rows.len()];
            for (slot, &r) in col.iter_mut().zip(&rows) {
                *slot = spec[r * N_BANDS + band];
            }
            let mean = np::mean_f32(col);
            for v in col.iter_mut() {
                *v -= mean;
            }
        }
        let norm = np::sdot(&x, &x).sqrt() + 1e-9f32;
        for v in &mut x {
            *v /= norm;
        }
        Some((x, rows.len()))
    }

    /// How well the 8 s from j repeat the 8 s from any of `refs`, 0..1.
    fn repeats(&self, j: usize, refs: &[usize]) -> f64 {
        let mut best = 0.0f64;
        let half = (self.fps / 2) as i64;
        for &r in refs {
            let p = if (r as i64 - j as i64).abs() >= 4 * self.fps as i64 { self.pattern(r as i64) } else { None };
            let Some((p, _)) = p else { continue };
            let mut lag = -half;
            while lag <= half {
                if let Some((q, _)) = self.pattern(j as i64 + lag) {
                    let prod: Vec<f32> = p.iter().zip(&q).map(|(a, b)| a * b).collect();
                    let v = f64::from(np::sum(&prod));
                    if v > best {
                        best = v;
                    }
                }
                lag += 4;
            }
        }
        best
    }

    /// The 4 s after j against the 4 s before it, as a lift inside a drop.
    fn lifted(&self, j: usize) -> bool {
        let w = 4 * self.fps;
        let Some(spec) = self.spec else { return false };
        if j < w || j + w > self.n {
            return false;
        }
        let rows = spec.len() / N_BANDS;
        let mean0 = |a: usize, b: usize| -> Vec<f32> {
            // spec[a:b].mean(0) of a C-ordered array (cut at its own rows, n_out): row after row, each column's sum
            // one by one, over the count
            let (a, b) = (a.min(rows), b.min(rows));
            let mut s = vec![0f32; N_BANDS];
            for r in a..b {
                for (c, slot) in s.iter_mut().enumerate() {
                    *slot += spec[r * N_BANDS + c];
                }
            }
            s.into_iter().map(|v| v / (b - a) as f32).collect()
        };
        let (sb, sa) = (mean0(j - w, j), mean0(j, j + w));
        let shape = 1.0 - f64::from(np::sdot(&sb, &sa) / (np::sdot(&sb, &sb).sqrt() * np::sdot(&sa, &sa).sqrt() + 1e-9f32));
        let (ji, wi) = (j as i64, w as i64);
        self.m(ji, ji + wi) - self.m(ji - wi, ji) >= 1.3
            && self.bright(ji, ji + wi) - self.bright(ji - wi, ji) >= 0.9
            && self.mbass(ji, ji + wi) - self.mbass(ji - wi, ji) <= LIFT_BASS
            && shape >= 0.008
    }
}

/// The song's drops: each starts on the very hit the drop begins on. main: it is a main drop and gets the ring; the others ("soft
/// drops": a pre-drop, the same drop back after a short break, a step up inside a drop) only flash. `secs`: the loud sections the
/// energy curve found (curves::find_drops); `hits`: curves::drums; `pins`: the song's drops by ear, below.
///
/// What a drop is, measured on the owner's verdicts on every drop of every song (2026-12-08, two rounds: 78 main drops and 11 soft
/// ones in the 38 songs). With no song pinned the rules below found 75 of the 78 main drops, 74 of them with their ring, and put
/// two rings where the list has no main drop (both in Weightless); the detector before them, with eight songs pinned, found 37:
///
/// - It is on the beat (beat_map: the song's grid, or each stretch's own where the tempo moves), and it is a hard hit: a kick, or a
///   snare or crash the bass comes in under.
/// - The sub-bass arrives with it: in the third of a second after the hit the sub-bass is at the level it keeps for the next
///   seconds, and before the hit it was lower. This is what the ear calls "the drop": of the hits of a fill, the kicks before the
///   drop have no sub-bass yet ("it picked the low sound before the big drop"), and a kick a beat after it is "too late". When the
///   sub-bass was there before (a rumble, a riser), the loudness has to step up instead, by 3 dB, to the plateau.
/// - Before it comes a breath: near silence, or the bass cut out (a build-up has no bass).
/// - The seconds after it are loud (within 5 dB of the song's loud plateau, by A-weighted loudness) and have bass.
///
/// Such a hit is an "opening". A loud section starts at its first opening (searched 4 s either side of the energy curve's edge,
/// which is early when the build-up is loud and late when the drop starts quietly). Then:
///
/// - If the music stops and starts again within 3 s, the second start is the drop (Tidal Ascent 1:08.6).
/// - If a later opening within 20 s is a bigger arrival (2 dB more sub-bass than the stretch between, or 2 dB louder when that
///   stretch was well under the plateau), it is the drop, and the stretch before it was its build-up (Nova Horizon, Sea of Glass)
///   or, when it was a section of its own at drop level, a pre-drop: a soft drop (Unwavering 0:39 before 0:50, "a pre drop (soft
///   drop)"). It starts where that arrival begins: at an opening up to a second before it that brings 6 dB more of the sub-bass
///   (Nova Horizon 2:20.08, not the louder hit after it at 2:20.52; Rules::arrival_onset).
/// - A breakdown inside the section ends the drop (5 s well under it, or the bass gone 3 s, or the sub-bass gone 4 s: a build-up);
///   the next opening after it starts a new one. An opening 12 s or more into a drop that is 2 dB louder than the 9 s before it is a
///   step up: a soft drop ("a soft drop at 2:03").
/// - A kick that opens a plateau well above the 9 s before it, where the energy curve found nothing, is a drop too (Valkyrie
///   Ascent's two).
/// - Main or soft. The song's first drop is main. A later one is main when it is bright (its highs within 2.7 dB of the song's
///   bright level: of the owner's 40 later main drops the darkest is at -2.2, and a section with drums and bass that is darker than
///   -3 is what they call a soft drop: Skyward 1:22, Feather Light 1:42) AND it is a new arrival: at least NEW_GAP (5) s of other
///   music came before it (it was 8: Velvet Eclipse 1:19.7, back after 5.6 s, is a main drop), or it follows its own pre-drop, or it
///   is 2.5 dB louder than the drop before it (Aetheric Horizon 1:23, back after 4 s and twice as big; a step up that much louder
///   likewise, Unbroken 1:42). The same drop back after a short break is soft. A short section that runs straight into a bigger one
///   is that one's pre-drop (a soft drop, if the sub-bass arrives with it) or its build-up (nothing).
/// - A dark return between the drops, which the sections above have no drop for, is a soft drop (Rules::soft_returns: Skyward 1:22,
///   Feather Light 1:42, Beyond Gravity 1:26). The weakest of these rules: on the held-out songs of `dev drop-score` it found no
///   soft drop and one that is none.
/// - A chorus with little bass that repeats a drop found is a drop of its own (Rules::chorus_repeat: Weightless 0:41, "a drop with
///   no bass at all", whose next 8 s repeat a later drop's), and the bassier section after it is then its return (no ring at
///   0:54.9).
/// - The music back after a break of a second or more inside a drop is a soft drop (Rules::returns_inside: Unseen (Halloween
///   Edition) 1:09.4 and 2:10.3).
/// - A pre-drop makes the drop after it main only when it is darker than PRE_DARK (-3 dB, the soft-drop line above): one as bright
///   as a drop is that drop, and what follows is it back (Weightless 1:24.0 after 1:08.6 at -2.7; Unwavering's, Cosmic's and Before
///   We Fall's are -3.3 to -4.7).
/// - Out of near silence (the 1.5 s before it reach -30 dB) straight to the song's plateau (within 1.5 dB) is an arrival even with
///   no 3 dB rise over the 9 s before (Rules::plateau_arrival: Before We Fall 1:06.5).
/// - A note of the fill just before the drop, whose sub-bass only comes with the hit after it, is not its start (Rules::pickups: The Hardest
///   Hour 2:18.4, a sixteenth before the drop).
/// - Of two close starts in a song of one steady tempo, the one on the half bars counted from its other drops (Rules::bars). It moves no
///   drop of the 40 songs marked by ear: none of their ties is decided wrongly in a steady song.
/// - A sustained lift inside a drop is a soft drop (Rules::lifts: louder, brighter, the bass stepping back, another spectrum: Unseen
///   (Halloween Edition) 1:01.7, 2:01.7, 2:24.9; it also fires on four lifts the owner's lists leave out, no ring on any).
///
/// A drop's gesture is taken from its first onset: a kick a sixteenth before the beat with the bass already coming in is where it
/// starts (Above the Clouds: "0:51.1 is perfect", 0.09 s before the beat).
///
/// 2026-12-14, on the 37 songs found of the owner's 38 (`dev drop-score`; the lists of config.toml and the app's own): 74 of 76 main
/// drops found, all 74 with their ring, 3 rings where the list has no main drop, 12 of 15 soft drops (24 predicted); the same at
/// every frame rate. Every drop found comes with how sure the finder is (Evidence).
///
/// 2026-12-22, with three newer songs marked by ear since (none of the rules had seen them): 7 of their 10 main drops were found, the other
/// three a sixteenth early; with Rules::pickups, made for those, all 10. A soft drop it is not sure of is only suggested (Sure::suggested).
///
/// Known limits: which of two similar arrivals a listener calls the main drop is a matter of the tune, not of the levels (Weightless
/// 0:41, a drop with no bass at all; Nova Horizon's second build-up measures like Gold to Silver's drop), so the owner's list, when
/// there is one, is the truth:
///
/// - pins: config.toml [drops] or the app's Drops sheet, the song's whole list. A number is a main drop, "113.0 soft" a soft one.
///   Each starts at that very time (placed by ear, snapped in the editor or typed to the millisecond: a saved time is the truth, no
///   hit near it is looked for), and runs to the end of the loud section it is in, or to the first breakdown, and always ends before
///   the next one. It comes back with its time and its start in whole 1/EXACT s (Found::pinned).
/// - kept (Kept): such a drop starts on its tick, not its millisecond; and while the drop after it is still that one (or none
///   follows, as none did), it ends where the finder ended it. Any other is worked out as above: accepting the finder's drops changes
///   nothing in the picture, and an edit changes only the drop edited and the one before it.
#[allow(clippy::too_many_lines)]
pub fn drops_from(
    secs: &[(usize, usize)],
    hits: &[[f32; 4]],
    curves: &DropCurves,
    fps: usize,
    pins: Option<&[Pin]>,
    mut evidence: Option<&mut Evidence>,
    spec: Option<&[f32]>,
    kept: Option<&Kept>,
    rules: Rules,
) -> Vec<Found> {
    let cx = Ctx::new(hits, curves, fps, spec, rules);
    let n = cx.n;
    let fpsi = fps as i64;

    if let Some(pins) = pins {
        let empty = Kept::new();
        let kept = kept.unwrap_or(&empty);
        let mut want: Vec<(i64, bool)> = pins
            .iter()
            .filter_map(|x| pin_time(&x.text())) // (what is no time was refused before: cache::pins_of)
            .map(|(t, main)| (ms_of(t), main))
            .collect();
        want.sort();
        let starts: Vec<(i64, bool)> = want.iter().map(|&(q, _)| kept.get(&q).map_or((frame_at(q, 1000, fps), false), |k| (k.0 as i64, true))).collect();
        let mut out = Vec::new();
        for (k, (&(q, main), &(a, as_found))) in want.iter().zip(&starts).enumerate() {
            if !(0 <= a && a < n as i64 - 2 * fpsi) {
                continue;
            }
            let after = starts.get(k + 1).copied();
            let nxt = after.map_or(n as i64, |s| s.0);
            let expect = after.map(|s| if s.1 { NextStart::Tick(s.0 as usize) } else { NextStart::Placed });
            let b = if as_found && kept[&q].2 == expect {
                (kept[&q].1 as i64).min(n as i64)
            } else {
                let inside = secs.iter().find(|&&(sa, sb2)| sa as i64 - 4 * fpsi <= a && a < sb2 as i64).map(|s| s.1 as i64);
                let mut b = inside.unwrap_or(a + 60 * fpsi).min(nxt - fpsi).min(n as i64);
                if b > a + 8 * fpsi
                    && let Some(e) = cx.breakdown(a as usize, b.max(0) as usize)
                {
                    b = e as i64;
                }
                b.max(a + 4 * fpsi).min((nxt - fpsi / 4).max(a + fpsi)).min(n as i64)
            };
            let exact = if as_found { a * (EXACT / RATE) as i64 } else { q * (EXACT / 1000) as i64 };
            out.push(Found { a: a as usize, b: b.max(0) as usize, main, pinned: Some((q as f64 / 1000.0, exact)) });
        }
        return out;
    }

    let mut found: Vec<(usize, usize, &'static str)> = Vec::new();
    let mut todo: std::collections::VecDeque<(usize, usize, &'static str)> = secs.iter().map(|&(a, b)| (a, b, "edge")).collect();
    while let Some((a, mut b, mut kind)) = todo.pop_front() {
        let mut j = a;
        if kind == "edge" {
            let (ai, bi) = (a as i64, b as i64);
            let mut c = cx.openings(ai - 4 * fpsi, (ai + 4 * fpsi).min(bi - 4 * fpsi).max(ai + fpsi));
            if c.is_empty() {
                let mut near: Vec<(f64, usize)> = cx
                    .strong
                    .iter()
                    .filter(|&&(jj, _, lo)| lo >= 0.6 && ((jj as i64 - ai).abs() as f64) <= 0.4 * fps as f64)
                    .map(|&(jj, s, _)| ((jj as i64 - ai).abs() as f64 / fps as f64 - 0.5 * s, jj))
                    .collect();
                near.sort_by(|x, y| x.partial_cmp(y).unwrap());
                j = near.first().map_or(a, |x| x.1);
                c = cx.openings(j as i64 + fpsi, (j as i64 + 32 * fpsi).min(bi - 6 * fpsi));
            }
            if let Some(&c0) = c.first() {
                j = cx.settle(c0);
                kind = "open";
            }
            let mut moved = true;
            while moved {
                moved = false;
                for jj in cx.openings(j as i64 + 3 * fpsi, (j as i64 + 20 * fpsi).min(b as i64 - 6 * fpsi)) {
                    if cx.gain(j, jj) {
                        let jj = cx.arrival(jj);
                        let pre_end = jj - fps / 2;
                        if kind == "open" && cx.real(j, pre_end) {
                            found.push((j, pre_end, "pre"));
                        }
                        j = cx.settle(jj);
                        kind = "open";
                        moved = true;
                        break;
                    }
                }
            }
        }
        let e = cx.breakdown(j, b);
        let ji = j as i64;
        let limit = e.unwrap_or(b) as i64 - 8 * fpsi;
        let up = cx.openings(ji + 12 * fpsi, limit).into_iter().find(|&jj| {
            cx.breath_min(jj as i64 - (1.5 * fps as f64) as i64, jj as i64) <= -12.0
                && cx.m(jj as i64, jj as i64 + 8 * fpsi) - cx.m(jj as i64 - 9 * fpsi, jj as i64 - fpsi) >= 2.0
        });
        if let Some(up) = up {
            let ui = up as i64;
            let k2 = if cx.m(ui, ui + 8 * fpsi) - cx.m(ui - 9 * fpsi, ui - fpsi) >= 2.5 { "UP" } else { "up" };
            todo.push_front((cx.settle(up), b, k2));
            b = up - fps / 2;
        } else if let Some(e) = e {
            let nxt = cx.openings(e as i64, b as i64 - 8 * fpsi);
            if let Some(&x) = nxt.first() {
                todo.push_front((cx.settle(x), b, "open"));
            }
            b = e;
        }
        if b as i64 - j as i64 >= 6 * fpsi {
            found.push((j, b, kind));
        }
    }
    let spans = |found: &[(usize, usize, &str)]| -> Vec<(usize, usize)> {
        let mut s: Vec<(usize, usize)> = found.iter().map(|x| (x.0, x.1)).collect();
        s.sort();
        s
    };
    let mut sp = spans(&found);
    for j0 in cx.openings(20 * fpsi, n as i64 - 12 * fpsi) {
        let j = cx.settle(j0);
        if sp.iter().any(|&(a, b)| [j0, j].iter().any(|&x| a as i64 - 3 * fpsi <= x as i64 && x as i64 <= b as i64 + 2 * fpsi)) {
            continue;
        }
        let ji = j as i64;
        let y1 = ji + 8 * fpsi;
        let plateau = cx.rules.plateau_arrival && cx.breath_min((ji - 3 * fpsi / 2).max(0), (ji - 1).max(1)) <= -30.0 && cx.f(j).f4 >= -1.5;
        if cx.m(ji, y1) - cx.t >= -2.5
            && (cx.m(ji, y1) - cx.m(ji - 9 * fpsi, ji - fpsi) >= 3.0 || cx.ms(ji, y1) - cx.ms(ji - 9 * fpsi, ji - fpsi) >= 5.0 || plateau)
        {
            let mut after: Vec<(usize, usize, &str)> = found.iter().copied().filter(|x| x.0 > j).collect();
            after.sort();
            let lim = after.first().map_or(n, |x| x.0) - fps;
            let mut e = cx.breakdown(j, lim);
            if e.is_none()
                && let Some(&first) = after.first()
            {
                if cx.gain(j, first.0) {
                    continue;
                }
                if let Some(pos) = found.iter().position(|x| *x == first) {
                    found.remove(pos);
                }
                e = Some(first.1);
            }
            let e = e.unwrap_or(lim);
            if e as i64 - ji >= 8 * fpsi {
                found.push((j, e, "scan"));
                sp = spans(&found);
            }
        }
    }

    // Dark returns between the drops the sections above have no drop for ("a section with drums and bass that is darker than -3
    // is what they call a soft drop"): an opening 6 s or more from every drop (and not inside one) whose next 8 s are dark
    // (4.5 dB under the song's bright level) and loud (within 3.5 dB of its plateau), and up on the bars before it (1 dB louder
    // over the next 4 s and 8 s, 2 dB more sub-bass): sustained, not a fill. A return: the music went on through the break (its
    // dip stays above -24 dB); a dark start out of near silence is a new section, which the owner hears as a main drop as often
    // as no drop at all, and is left alone. The first of a run; it runs to the next breakdown or drop, 30 s at most.
    if cx.rules.soft_returns {
        let mut out: Vec<(usize, usize, &'static str)> = Vec::new();
        for j in cx.openings(20 * fpsi, n as i64 - 12 * fpsi) {
            let ji = j as i64;
            if found.iter().chain(out.iter()).any(|&(a, b, _)| a as i64 - 6 * fpsi <= ji && j <= b) || cx.f(j).br <= -24.0 {
                continue;
            }
            let before = (ji - 4 * fpsi, ji - fpsi / 4);
            if cx.bright(ji, ji + 8 * fpsi) > -4.5 || cx.f(j).f4 < -3.5 {
                continue;
            }
            if cx.m(ji, ji + 4 * fpsi) - cx.m(before.0, before.1) < 1.0
                || cx.m(ji, ji + 8 * fpsi) - cx.m(before.0, before.1) < 1.0
                || cx.ms(ji, ji + 4 * fpsi) - cx.ms(before.0, before.1) < 2.0
            {
                continue;
            }
            let next_start = found.iter().map(|x| x.0).filter(|&a| a > j).min().unwrap_or(n);
            let lim = (next_start as i64 - fpsi).min(ji + 30 * fpsi).min(n as i64).max(0) as usize;
            let e = cx.breakdown(j, lim).unwrap_or(lim);
            if e as i64 - ji >= 6 * fpsi {
                out.push((j, e, "soft"));
            }
        }
        found.extend(out);
    }
    // Bass-light choruses: a hit on the beat that the sections above have no drop for, after a break (the 3 s before it reach
    // -20 dB), loud after it (within 3 dB of the plateau), whose only fault as an opening is the bass, and whose next 8 s repeat a
    // drop found (the mid bands' movement, 0.6 or more) is a drop: the same chorus as that drop, with little or no bass. Of the
    // hits of the second that follows, the one with the biggest step up (Weightless 0:41.15, not the 0:40.72 before it).
    if cx.rules.chorus_repeat && spec.is_some() {
        let refs: Vec<usize> = found.iter().filter(|x| x.2 != "pre" && x.2 != "up").map(|x| x.0).collect();
        let mut out: Vec<(usize, usize, &'static str)> = Vec::new();
        for &(j, _, _) in &cx.strong {
            let ji = j as i64;
            if !(20 * fpsi <= ji && ji <= n as i64 - 12 * fpsi && cx.onbeat(j))
                || found.iter().chain(out.iter()).any(|&(a, b, _)| a as i64 - 3 * fpsi <= ji && j <= b)
            {
                continue;
            }
            let f = cx.f(j);
            if f.ok || !f.bass_light || f.br > -20.0 || f.f4 < -3.0 || cx.repeats(j, &refs) < 0.6 {
                continue;
            }
            let run: Vec<usize> = cx.strong.iter().map(|s| s.0).filter(|&jj| j <= jj && jj <= j + fps && cx.onbeat(jj)).collect();
            let step_up = |x: usize| {
                let g = cx.f(x);
                (if g.a1 > g.a05 { g.a1 } else { g.a05 }) - g.b1
            };
            // max(run, key=...): the first of the largest
            let mut jj = run[0];
            for &x in &run[1..] {
                if step_up(x) > step_up(jj) {
                    jj = x;
                }
            }
            let next_start = found.iter().map(|x| x.0).filter(|&a| a > jj).min().unwrap_or(n);
            let lim = (next_start as i64 - fpsi).min(n as i64).max(0) as usize;
            let e = cx.breakdown(jj, lim).unwrap_or(lim);
            if e as i64 - jj as i64 >= 6 * fpsi {
                out.push((jj, e, "chorus"));
            }
        }
        found.extend(out);
    }
    found.sort();

    let doubt = |a: usize, kind: &str, main: bool, flip: Option<f64>, gap: Option<f64>| -> (Option<&'static str>, Option<&'static str>) {
        let _ = main;
        if kind == "soft" {
            return (Some("check"), Some("Soft drop or none"));
        }
        if kind == "chorus" {
            return (Some("check"), Some("A chorus with little bass"));
        }
        let f = cx.f(a);
        if !cx.rivals(a).is_empty() {
            return (Some("check"), Some("Two possible starts"));
        }
        if kind == "pre" {
            return (Some("check"), Some("Runs into the next drop"));
        }
        if gap.is_some_and(|g| g < 4.0) {
            return (Some("check"), Some("Right after another drop"));
        }
        if flip.is_some_and(|f| f < 1.0) {
            return (Some("check"), Some("Main and soft are close"));
        }
        if !f.ok || f.f4 < -4.0 {
            return (Some("check"), Some("A weak arrival"));
        }
        if cx.beats.offset(a as f64 / fps as f64).is_none() {
            return (Some("check"), Some("No clear beat"));
        }
        (None, None)
    };

    let mut out: Vec<(usize, usize, bool)> = Vec::new();
    let (mut end, mut prev, mut plv, mut pbr, mut first): (Option<usize>, Option<&str>, f64, f64, bool) = (None, None, 0.0, 0.0, true);
    let found_all = found.clone();
    for (i, &(a, b, kind0)) in found_all.iter().enumerate() {
        let mut kind = kind0;
        if kind == "soft" {
            if let Some(ev) = evidence.as_deref_mut() {
                ev.insert(a, doubt(a, kind, false, None, None));
            }
            out.push((a, b, false));
            continue;
        }
        let nx = found_all[i + 1..].iter().find(|x| x.2 != "soft");
        if !["pre", "up", "UP", "chorus"].contains(&kind)
            && let Some(&(na, nb, nk)) = nx
            && !["pre", "up", "UP"].contains(&nk)
            && (na as i64 - b as i64) < 6 * fpsi
        {
            let dl = cx.lvl(na, nb) - cx.lvl(a, b);
            let dsb = cx.ms(na as i64, nb as i64) - cx.ms(a as i64, b as i64);
            if (b - a < 30 * fps && dl >= 1.5) || (b - a < 20 * fps && dsb >= 1.0 && dl + dsb >= 2.0) {
                if !(kind == "open" && cx.real(a, b)) {
                    continue; // a build-up
                }
                kind = "pre";
            }
        }
        if a < 20 * fps && cx.lvl(a, b) < -1.0 && kind != "pre" {
            continue; // the intro
        }
        let lv = cx.lvl(a, b);
        let br8 = cx.bright(a as i64, (a + 8 * fps).min(b) as i64);
        let led = prev == Some("pre") && pbr < rules.pre_dark;
        let gap_frames = end.map(|e| a as i64 - e as i64);
        let main = !["pre", "up"].contains(&kind)
            && (first || (br8 >= -2.7 && (gap_frames.is_some_and(|g| g as f64 >= rules.new_gap * fps as f64) || led || kind == "UP" || lv >= plv + 2.5)));
        if let Some(ev) = evidence.as_deref_mut() {
            let mut flip = None;
            if !["pre", "up"].contains(&kind) && !first {
                let mb = (br8 + 2.7) / 0.7;
                let gap_s = gap_frames.map_or(f64::NAN, |g| g as f64 / fps as f64);
                let ma = ((gap_s - rules.new_gap) / 1.5).max((lv - plv - 2.5) / 0.7).max(if led || kind == "UP" { 9.0 } else { -9.0 });
                flip = Some(if main { mb.min(ma) } else { (-mb).max(0.0) + (-ma).max(0.0) });
            }
            ev.insert(a, doubt(a, kind, main, flip, gap_frames.map(|g| g as f64 / fps as f64)));
        }
        out.push((a, b, main));
        end = Some(b);
        prev = Some(kind);
        plv = lv;
        pbr = br8;
        first = first && !main;
    }
    // Of two close starts, the one on the song's bars: a drop with a rival (rivals()) that lies between the half bars counted from the
    // drops that have none goes to the one rival on them. In a song of one steady tempo only: 48 of its 53 later drops are whole half bars
    // from its first, 42 whole bars (40 songs, 2026-12-22); where the tempo moves nothing can be counted.
    if let (true, None, Some((period, ..))) = (cx.rules.bars, &cx.beats.pieces, cx.beats.grid) {
        let sure: Vec<usize> = out.iter().filter(|x| x.2 && cx.rivals(x.0).is_empty()).map(|x| x.0).collect();
        for k in 0..out.len() {
            let (a, b, _) = out[k];
            let to = on_the_bars(a, &cx.rivals(a), &sure, 2.0 * period * fps as f64);
            let free = k == 0 || out[k - 1].1 < to;
            if to != a && free && to + 6 * fps <= b {
                out[k].0 = to;
                if let Some(ev) = evidence.as_deref_mut() {
                    ev.insert(to, (Some("check"), Some("Two possible starts")));
                }
            }
        }
    }
    // Returns after a short break inside a drop: an opening 8 s or more into a drop and 4 s or more before its end, after a break
    // that reaches -30 dB in the 1.5 s before it and lasts BREAK_S (1 s) or more (the breath under -12 dB), loud after it (within
    // 3 dB of the plateau): from there the drop goes on as a soft drop (its flash, no ring). The first of each drop. The owner's
    // returns on Unseen (Halloween Edition) follow breaks of 1.1 and 2.6 s; the dips the music comes back from unmarked in other
    // songs last 0.9 s at most (Fragments of Forever, The Infinite Inside, Subharmonic Horizon, Unspoken).
    if cx.rules.returns_inside {
        let the_break = |j: usize| -> (f64, f64) {
            let w0 = (j as i64 - 3 * fpsi / 2).max(1) as usize;
            let low = w0 + np::argmin(&cx.breath[w0..j - 1]);
            let (mut s, mut e) = (low, low);
            while s as i64 > j as i64 - 6 * fpsi && cx.breath[s - 1] <= -12.0 {
                s -= 1;
            }
            while e < j - 1 && cx.breath[e + 1] <= -12.0 {
                e += 1;
            }
            ((e - s + 1) as f64 / fps as f64, cx.m(j as i64, j as i64 + 4 * fpsi) - cx.m(s as i64 - 4 * fpsi, s as i64))
        };
        let cut_at = |j: usize| -> bool {
            let ji = j as i64;
            if cx.breath_min((ji - 3 * fpsi / 2).max(0), ji - 1) > -30.0 || cx.f(j).f4 < -3.0 {
                return false;
            }
            the_break(j).0 >= BREAK_S
        };
        let mut res = Vec::new();
        for &(a, b, main) in &out {
            let cut = cx.openings(a as i64 + 8 * fpsi, b as i64 - 4 * fpsi).into_iter().find(|&j| cut_at(j));
            match cut {
                None => res.push((a, b, main)),
                Some(cut) => {
                    res.push((a, cut - fps / 4, main));
                    res.push((cut, b, false));
                    if let Some(ev) = evidence.as_deref_mut() {
                        ev.insert(cut, (Some("check"), Some("A return inside a drop: soft or none")));
                    }
                }
            }
        }
        out = res;
    }
    // Sustained changes inside a drop: a hard hit on the beat 6 s or more into a drop or its return and 4 s or more before its
    // end, 8 s or more from any other start, after which the music is lifted (lifted(): the second half of a drop, a lead coming
    // in) is a soft drop from there (no ring, its flash). The first of a run. Unseen (Halloween Edition) 1:01.7, 2:01.7 and 2:24.9.
    if cx.rules.lifts {
        let mut starts: Vec<usize> = out.iter().map(|x| x.0).collect();
        let mut res = Vec::new();
        for &(a, b, main) in &out {
            let cut = cx.strong.iter().map(|s| s.0).find(|&j| {
                a + 6 * fps <= j && j as i64 <= b as i64 - 4 * fpsi && cx.onbeat(j) && starts.iter().all(|&x| j.abs_diff(x) >= LIFT_GAP * fps) && cx.lifted(j)
            });
            match cut {
                None => res.push((a, b, main)),
                Some(cut) => {
                    res.push((a, cut - fps / 4, main));
                    res.push((cut, b, false));
                    starts.push(cut);
                    if let Some(ev) = evidence.as_deref_mut() {
                        ev.insert(cut, (Some("check"), Some("A lift inside a drop: soft or none")));
                    }
                }
            }
        }
        out = res;
    }
    out.into_iter().map(|(a, b, main)| Found { a, b, main, pinned: None }).collect()
}

/// Start `a` of a drop, or the one of `rivals` that is a whole number of half bars (`half_bar`, in ticks) from the nearest of the drops `sure`,
/// to 0.15 of a beat, when `a` itself is three quarters of a beat or more off them.
fn on_the_bars(a: usize, rivals: &[usize], sure: &[usize], half_bar: f64) -> usize {
    let off = |x: usize| {
        let from = |s: &usize| ((x as f64 - *s as f64) / half_bar).abs();
        sure.iter().map(|s| 2.0 * (from(s) - from(s).round()).abs()).fold(f64::INFINITY, f64::min)
    };
    let on: Vec<usize> = rivals.iter().copied().filter(|&x| off(x) <= 0.15).collect();
    if sure.is_empty() || off(a) < 0.75 || on.len() != 1 { a } else { on[0] }
}

/// What the finder has to go on between two moments (seconds), a line a hard hit, for `dev drop-trace`: when it is, its strength, how much
/// of it is kick, how far it is from the beat, and what it opens (Opening), in dB against the song's levels.
pub fn trace(h: &Heard, from: f64, to: f64) -> Vec<String> {
    let plain = h.plain();
    let cx = Ctx::new(&h.drums, &h.curves, RATE, Some(&plain), Rules::default());
    let mut out = vec![format!("beat: {:?}{}", cx.beats.grid, if cx.beats.pieces.is_some() { ", each stretch's own" } else { "" })];
    out.push("    time   hit  kick  beat ms  open  breath  before  0.5 s   1 s    4 s   sub before  after  first onset  to the next hit".into());
    for &(j, s, lo) in cx.strong.iter().filter(|s| (from..=to).contains(&(s.0 as f64 / RATE as f64))) {
        let (t, f) = (j as f64 / RATE as f64, cx.f(j));
        let off = cx.beats.offset(t).map_or("  -".into(), |o| format!("{:+4.0}", o * 1000.0));
        out.push(format!(
            "{t:8.3}  {s:4.2}  {lo:4.2}  {off:>6}   {}  {:6.1}  {:6.1}  {:5.1}  {:5.1}  {:5.1}  {:6.1}  {:9.1}  {:8.3}  {}",
            if f.ok && cx.onbeat(j) {
                " yes"
            } else if f.ok {
                "(ok)"
            } else {
                "  - "
            },
            f.br,
            f.b1,
            f.a05,
            f.a1,
            f.f4,
            f.sub_b,
            f.sub_a,
            cx.first_onset(j) as f64 / RATE as f64,
            cx.strong.iter().map(|s| s.0).find(|&k| k > j + 3 && k <= j + 14).map_or(String::new(), |k| {
                let to = format!("{:6.1} in {:.3} s, then {:.1}", cx.sub_until(j, k), (k - j) as f64 / RATE as f64, cx.f(k).sub_a);
                if cx.pickup(j).is_some() { format!("{to}: a pick-up") } else { to }
            })
        ));
    }
    out
}

/// One drop the finder found, with how sure it is (Evidence), and what a list that keeps it saves (Kept).
#[derive(Clone, Debug, PartialEq)]
pub struct Sure {
    pub t: f64,
    pub main: bool,
    pub confidence: &'static str,
    pub reason: Option<&'static str>,
    pub tick: usize,
    pub end: usize,
    pub next: Option<usize>,
    /// A soft drop it is not sure of: shown in the app for the owner's ear, and not in the picture until it is put on the song's list. Half of
    /// them are none (13 of 24 were right on the 40 songs marked by ear, 2026-12-22).
    pub suggested: bool,
}

/// The song's drops on what listen() heard. drops, rings and events are in seconds, to the millisecond: what the editor shows and
/// saves. exact has each start and end exactly, in whole 1/EXACT s: a drop the finder found starts on its tick, one from the list at
/// its own millisecond, and every end is a tick. project::project puts each on a video's frame from `exact` (frame_at), so a tick
/// halfway between two of Draft's frames goes on the later one whatever its millisecond rounds to. found: the finder's own, with how
/// sure it is; its suggestions (Sure::suggested) are there and nowhere else.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub drops: Vec<(f64, f64)>,
    pub rings: Vec<f64>,
    pub events: Vec<(f64, f64, bool)>,
    pub exact: Vec<(i64, i64)>,
    pub found: Option<Vec<Sure>>,
}

/// Python's `round(x, 3)` of a float: to the nearest thousandth as repr would print it (correctly rounded decimal).
pub fn round3(x: f64) -> f64 {
    // Python rounds the exact binary value to 3 decimals, halves to even, then reads the decimal back.
    let s = format!("{x:.3}"); // Rust formats the exact value correctly rounded, ties to even
    s.parse().unwrap_or(x)
}

/// The drops of a song: pins and kept as drops_from takes them. find_drops false: the song has no drops at all, so no ring, no
/// flash, no build (config.toml [timing] drops).
pub fn drop_part(h: &Heard, pins: Option<&[Pin]>, find_drops: bool, kept: Option<&Kept>, rules: Rules) -> Part {
    let n_out = h.n_out;
    let mut evidence: Option<Evidence> = pins.is_none().then(Evidence::new);
    let plain = h.plain();
    let spec = Some(&plain[..]);
    let found = if find_drops {
        drops_from(&h.secs, &h.drums, &h.curves, RATE, pins, evidence.as_mut(), spec, if pins.is_some() { kept } else { None }, rules)
    } else {
        Vec::new()
    };
    let mut part = Part::default();
    let mut sure: Vec<Sure> = Vec::new();
    for d in &found {
        if d.a as i64 >= n_out as i64 - 2 * RATE as i64 {
            continue;
        }
        let b = d.b.min(n_out);
        let start = d.pinned.map_or_else(|| round3(d.a as f64 / RATE as f64), |p| p.0);
        let mut suggested = false;
        if let Some(ev) = &evidence {
            let (confidence, reason) = ev.get(&d.a).copied().unwrap_or((None, None));
            suggested = !d.main && confidence == Some("check");
            if suggested {
                // One inside a drop does not end it: the drop, and a suggestion before this one in it, go on to its end.
                let goes_on = |end: usize| end <= d.a && d.a <= end + RATE / 4;
                let within = sure.iter().rev().take_while(|s| goes_on(s.end)).count();
                let k = sure.len();
                for s in &mut sure[k - within..] {
                    s.end = b;
                }
                if within > 0
                    && let Some(last) = part.exact.last_mut().filter(|e| goes_on((e.1 / (EXACT / RATE) as i64) as usize))
                {
                    last.1 = b as i64 * (EXACT / RATE) as i64;
                    part.events.last_mut().unwrap().1 = round3(b as f64 / RATE as f64);
                }
            }
            sure.push(Sure { t: start, main: d.main, confidence: confidence.unwrap_or("strong"), reason, tick: d.a, end: b, next: None, suggested });
        }
        if !suggested {
            part.events.push((start, round3(b as f64 / RATE as f64), d.main));
            part.exact.push((d.pinned.map_or(d.a as i64 * (EXACT / RATE) as i64, |p| p.1), b as i64 * (EXACT / RATE) as i64));
        }
    }
    part.drops = part.events.iter().map(|e| (e.0, e.1)).collect();
    part.rings = part.events.iter().filter(|e| e.2).map(|e| e.0).collect();
    if evidence.is_some() {
        // the drop after each that is in the picture
        let mut after = None;
        for s in sure.iter_mut().rev() {
            s.next = after;
            if !s.suggested {
                after = Some(s.tick);
            }
        }
        part.found = Some(sure);
    }
    part
}

/// The latest moment a drop can start (seconds, a whole millisecond): drop_part keeps none in the last 2 s of what is rendered. The
/// latest millisecond whose tick (frame_at) is still before them: what the api takes is what the engine draws.
pub fn last_start(h: &Heard) -> f64 {
    let last = h.n_out as i64 - 2 * RATE as i64 - 1;
    ((2000 * (last + 1) - 1001).div_euclid(2 * RATE as i64)) as f64 / 1000.0
}

#[allow(dead_code)]
const _SR: usize = SR;

#[cfg(test)]
mod tests {
    use super::pin_time;

    /// Two starts three beats apart, the song's other drops at whole half bars from the second: it is that one. Only half a beat off them, on
    /// them already, no other drop to count from, two rivals on them, or none: it stays.
    #[test]
    fn two_starts_are_told_apart_by_the_bars() {
        use super::on_the_bars;
        let half_bar = 48.0; // two beats of 150 BPM in ticks
        let sure = [1000, 1000 + 48 * 40];
        let on = 1000 + 48 * 17;
        assert_eq!(on_the_bars(on - 72, &[on], &sure, half_bar), on);
        assert_eq!(on_the_bars(on - 36, &[on], &sure, half_bar), on - 36);
        assert_eq!(on_the_bars(on, &[on - 72], &sure, half_bar), on);
        assert_eq!(on_the_bars(on - 72, &[on], &[], half_bar), on - 72);
        assert_eq!(on_the_bars(on - 72, &[on, on - 48], &sure, half_bar), on - 72);
        assert_eq!(on_the_bars(on - 72, &[on - 20], &sure, half_bar), on - 72);
    }

    /// "0:20.5" in config.toml was a drop at 0:00, and nothing said so.
    #[test]
    fn a_drops_time_is_seconds_or_minutes_and_seconds() {
        for (text, want) in [
            ("73.4", (73.4, true)),
            ("113.0 soft", (113.0, false)),
            ("0:20.5", (20.5, true)),
            (" 1:13.4 Soft ", (73.4, false)),
            ("2:07", (127.0, true)),
            ("1:02:03.5", (3723.5, true)),
        ] {
            let got = pin_time(text).unwrap();
            assert!((got.0 - want.0).abs() < 1e-9 && got.1 == want.1, "{text}: {got:?}");
        }
        for bad in ["", "soft", "soon", "1:75", "1.5:20", "1:2:3:4", "-3", "nan", "1:-5", "1,5"] {
            assert_eq!(pin_time(bad), None, "{bad}");
        }
    }
}
