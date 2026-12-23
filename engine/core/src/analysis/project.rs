//! What the analysis heard and the drops found, on a video's frames (Features): the continuous curves read at each frame's moment,
//! every event put on its nearest frame once, the envelopes built on those frames. The spectrum stays at RATE (spec_slab reads it in
//! seconds).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::beats::{Beats, picture_beats};
use super::curves::{acc, env_f32, impulse, sample};
use super::drops::Part;
use super::listen::Heard;
use super::{EXACT, FINE, HIST, N_BANDS, RATE, SR, WAVE_N, frame_at, frame_of};
use crate::np;

/// The scalars a frame hands the shaders (analyze.SCALARS), in that order.
pub const SCALARS: [&str; 14] = ["bass", "mid", "high", "level", "energy", "kick", "hit", "kick_acc", "hit_acc", "flow", "drop", "build", "impact", "loud"];

/// The analysis on a video's frames (analyze.Features).
#[derive(Clone, Debug)]
pub struct Features {
    /// this projection and no other: what is worked out from it is kept by this
    pub id: u64,
    pub fps: usize,
    pub n: usize,
    pub duration: f64,
    /// each of SCALARS, n frames, float32
    pub s: Vec<(&'static str, Vec<f32>)>,
    pub drops: Vec<(f64, f64)>,
    pub rings: Vec<f64>,
    /// the drum hits: (frame, strength, punch, kick, attack, decay)
    pub hits: Vec<[f32; 6]>,
    /// each hit's own moment in ticks of FINE
    pub hit_ticks: Vec<i64>,
    /// the drops on this video's frames: (start frame, end frame, main)
    pub events: Vec<(usize, usize, bool)>,
    pub beats: Beats,
    pub heard: Arc<Heard>,
    pub part: Part,
}

impl Features {
    pub fn get(&self, name: &str) -> &[f32] {
        &self.s.iter().find(|(k, _)| *k == name).unwrap_or_else(|| panic!("no scalar {name}")).1
    }

    /// Frame i's scalars (`scalars(i)`).
    pub fn scalars(&self, i: usize) -> Vec<(&'static str, f64)> {
        self.s.iter().map(|(k, v)| (*k, f64::from(v[i]))).collect()
    }

    /// When the song's first sound is, in seconds: its first sample a hundredth as loud as its loudest (0 for one that is silent throughout).
    pub fn begins(&self) -> f64 {
        let (h, loud) = (&self.heard, (0.01 * self.heard.peak) as f32);
        let from = 2 * super::listen::PAD;
        h.pcm[from..].iter().position(|v| v.abs() > loud).map_or(0.0, |k| (k / 2) as f64 / SR as f64)
    }

    /// [HIST, N_BANDS] bytes: row 0 now, row k k/60 s ago, read from the analysis' own rows whatever the fps.
    pub fn spec_slab(&self, i: usize) -> Vec<u8> {
        let spec = &self.heard.spec;
        let rows = spec.len() / N_BANDS;
        let now = frame_at(i as i64, self.fps, RATE);
        let mut out = vec![0u8; HIST * N_BANDS];
        for k in 0..HIST {
            let idx = now - k as i64;
            if idx < 0 {
                continue;
            }
            let r = (idx as usize).min(rows - 1);
            for b in 0..N_BANDS {
                out[k * N_BANDS + b] = (spec[r * N_BANDS + b] * 255.0f32 + 0.5f32) as u8;
            }
        }
        out
    }

    /// The same of rows that are bytes already, two a band (lead::rows): [HIST, N_BANDS, 2]. Before the song: silence, on neither side.
    pub fn slab_of(&self, rows: &[u8], i: usize) -> Vec<u8> {
        const ROW: usize = 2 * N_BANDS;
        let (now, last) = (frame_at(i as i64, self.fps, RATE) as usize, rows.len() / ROW - 1);
        let mut out = [0u8, 128].repeat(HIST * N_BANDS);
        for (k, to) in out.chunks_exact_mut(ROW).enumerate().take(now + 1) {
            let r = (now - k).min(last);
            to.copy_from_slice(&rows[r * ROW..(r + 1) * ROW]);
        }
        out
    }

    /// [WAVE_N, 2] float32 -1..1 (left, right), aligned on a rising zero crossing so it holds still (`wave(i)`), from the
    /// padded PCM and low-passed mono as they are kept (float32 here; the cache's float16 copies: `wave16`).
    pub fn wave(&self, i: usize) -> Vec<[f32; 2]> {
        let h = &self.heard;
        let mut c = i * (SR / self.fps) + super::listen::PAD;
        let seg = &h.lp[c - 600..(c + 600).min(h.lp.len())];
        let mut best: Option<(usize, usize)> = None;
        for k in 0..seg.len().saturating_sub(1) {
            if seg[k] < 0.0 && seg[k + 1] >= 0.0 {
                let d = k.abs_diff(600);
                if best.is_none_or(|b| d < b.1) {
                    best = Some((k, d));
                }
            }
        }
        if let Some((z, _)) = best {
            c = c + z - 600;
        }
        let peak = h.peak as f32;
        (0..WAVE_N)
            .map(|k| {
                let (r0, r1) = (c - WAVE_N + 2 * k, c - WAVE_N + 2 * k + 1);
                let l = 0.5f32 * (h.pcm[2 * r0] + h.pcm[2 * r1]) / peak;
                let r = 0.5f32 * (h.pcm[2 * r0 + 1] + h.pcm[2 * r1 + 1]) / peak;
                [l.clamp(-1.0, 1.0), r.clamp(-1.0, 1.0)]
            })
            .collect()
    }
}

/// `events_on(events, fps, n, exact)`: drops in seconds on a video's frames, each start and end on its nearest frame
/// from its exact moment (whole 1/EXACT s) when given, else from the seconds; two on one frame are one drop, main
/// when either is.
pub fn events_on(events: &[(f64, f64, bool)], fps: usize, n: usize, exact: Option<&[(i64, i64)]>) -> Vec<(usize, usize, bool)> {
    let mut frames: Vec<(i64, i64, bool)> = match exact {
        Some(x) => x.iter().zip(events).map(|(&(qa, qb), &(_, _, m))| (frame_at(qa, EXACT, fps), frame_at(qb, EXACT, fps), m)).collect(),
        None => events.iter().map(|&(a, b, m)| (frame_of(a, fps), frame_of(b, fps), m)).collect(),
    };
    frames.sort();
    let mut out: Vec<(usize, usize, bool)> = Vec::new();
    for (a, b, main) in frames {
        if a >= n as i64 {
            continue;
        }
        let b = b.max(a + 1).min(n as i64) as usize;
        let a = a as usize;
        match out.last_mut() {
            Some(last) if last.0 == a => *last = (a, last.1.max(b), last.2 || main),
            _ => out.push((a, b, main)),
        }
    }
    out
}

/// `_drop_scalars(events, fps, n)`: drop (in 0.06 s, out 1.2 s), build (up to 8 s before a drop), impact (1 on a drop's
/// first frame, falling over half a second).
pub fn drop_scalars(events: &[(usize, usize, bool)], fps: usize, n: usize) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let mut mask = vec![0f32; n];
    let mut build = vec![0f32; n];
    let mut impact = vec![0f32; n];
    let mut prev_end = 0i64;
    for &(a, b, _) in events {
        for v in &mut mask[a..b.min(n)] {
            *v = 1.0;
        }
        let m = ((8 * fps) as i64).min(a as i64 - prev_end);
        if m > fps as i64 {
            let m = m as usize;
            let step = 1.0 / m as f64;
            for k in 0..m {
                let y = k as f64 * step;
                build[a - m + k] = (y * y) as f32;
            }
        }
        for (k, v) in impact[a..].iter_mut().enumerate() {
            let e = (-(k as f64 / fps as f64) / 0.5).exp();
            let cur = f64::from(*v);
            *v = (if cur >= e || cur.is_nan() { cur } else { e }) as f32;
        }
        prev_end = b as i64;
    }
    (env_f32(&mask, 0.06, 1.2, fps), build, impact)
}

/// What listen() heard and drop_part() found, on the frames of a video at fps.
pub fn project(h: &Arc<Heard>, part: &Part, fps: usize) -> Features {
    assert!(SR.is_multiple_of(fps), "fps must divide 48000 (24, 25, 30, 50, 60)");
    let n = frame_at(h.n_out as i64, RATE, fps).max(1) as usize;
    let mut s: Vec<(&'static str, Vec<f32>)> = Vec::new();
    let cont: Vec<(&'static str, Vec<f32>)> = super::listen::Continuous::NAMES.iter().map(|&k| (k, sample(h.s.get(k), fps, n))).collect();
    let mut hits: Vec<[f32; 6]> = Vec::new();
    let mut ticks = Vec::new();
    let mut kf = Vec::new();
    for row in &h.hits {
        let f = frame_at(f64::from(row[0]).round_ties_even() as i64, FINE, fps);
        if f < n as i64 {
            let mut r = *row;
            ticks.push(f64::from(row[0]).round_ties_even() as i64);
            r[0] = f as f32;
            hits.push(r);
            kf.push(f as usize);
        }
    }
    let ba: Vec<f32> = hits
        .iter()
        .map(|r| {
            let x = ((r[1] - 0.40f32) / 0.50f32).clamp(0.0, 1.0);
            x * x * (3.0f32 - 2.0f32 * x)
        })
        .collect();
    let (mut hf, mut ha) = (Vec::new(), Vec::new());
    for o in &h.onsets {
        let f = frame_at(f64::from(o[0]).round_ties_even() as i64, RATE, fps);
        if f < n as i64 {
            hf.push(f as usize);
            ha.push(o[1]);
        }
    }
    let events = events_on(&part.events, fps, n, Some(&part.exact));
    let (drop, build, impact) = drop_scalars(&events, fps, n);
    let get = |k: &str| cont.iter().find(|(name, _)| *name == k).unwrap().1.clone();
    for name in SCALARS {
        let v = match name {
            "kick" => impulse(n, &kf, &ba, fps, 0.18),
            "hit" => impulse(n, &hf, &ha, fps, 0.12),
            "kick_acc" => acc(n, &kf, &ba, fps, 0.12),
            "hit_acc" => acc(n, &hf, &ha, fps, 0.12),
            "drop" => drop.clone(),
            "build" => build.clone(),
            "impact" => impact.clone(),
            other => get(other),
        };
        s.push((name, v));
    }
    static MADE: AtomicU64 = AtomicU64::new(1);
    Features {
        id: MADE.fetch_add(1, Ordering::Relaxed),
        fps,
        n,
        duration: n as f64 / fps as f64,
        s,
        drops: part.drops.clone(),
        rings: part.rings.clone(),
        hits,
        hit_ticks: ticks,
        events,
        beats: picture_beats(&h.hits),
        heard: Arc::clone(h),
        part: part.clone(),
    }
}

/// How much of the *drop scene* is on screen, 0..1 a frame (0: the main scene).
///
/// It shows off the opening of each drop instead of the whole of it, so the main scene keeps at least 1 - share of the screen time:
/// the drop scene stays a reward, not the new normal. It cuts in within about 4 frames (the impact flash hides the cut) and eases
/// back out over about 2.5 s, on the drops' own frames, leaving on a strong hit.
pub fn drop_mix(f: &Features, share: f64, min_len: f64) -> Vec<f32> {
    let mut mask = vec![0f32; f.n];
    if f.events.is_empty() {
        return mask;
    }
    let budget = min_len.max(share * f.duration / f.events.len() as f64);
    let kick = f.get("kick");
    let third = f.fps / 3;
    for &(a, b, _) in &f.events {
        let mut j = if (b - a) as f64 / f.fps as f64 - budget < 6.0 { b } else { a + frame_of(budget, f.fps) as usize };
        if j < b {
            let lo = j.saturating_sub(third);
            j = lo + np::argmax(&kick[lo..(j + third).min(kick.len())]);
        }
        for v in &mut mask[a..j.min(f.n)] {
            *v = 1.0;
        }
    }
    env_f32(&mask, 0.03, 0.8, f.fps)
}
