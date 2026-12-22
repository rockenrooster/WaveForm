//! What the music does to Voltage's electricity (shaders/scenes/voltage.glsl), worked out once a song.
//!
//! A discharge has a life: it strikes, holds for as long as the music feeds it, lets go and cools. A shader sees one frame and
//! remembers nothing, so those lives are written out here: a block of vec4s for every frame (u_discharge). Nothing is added to the
//! song. It all comes from its own drum hits, drops, loudness and spectrum.
//!
//! Everything is worked out on the analysis' own ticks (RATE, 60 a second) and read at each video frame's moment. A Draft and a High
//! render show the same strikes, and a seek, a still or an export can start in the middle of one. numpy's precision and summation order
//! throughout (measured: a mean over two axes is one pairwise sum, reduceat a segment's first value plus the pairwise sum of the rest, a
//! boolean column mask's sums left to right).

use rayon::prelude::*;

use crate::analysis::curves::env_f32;
use crate::analysis::project::{Features, drop_scalars};
use crate::analysis::spectrum::stft;
use crate::analysis::{HOP, RATE, SR, frame_at};
use crate::fft::{Rfft, cabs32};
use crate::np::{self, Mode};
use crate::rng::Pcg64;

/// Arcs that reach the cage, at most.
pub const ARCS: usize = 12;
/// Bolts far behind, at most.
pub const SKY: usize = 10;
/// Notes that hold a spark of their own.
pub const NOTES: usize = 5;
/// The vec4s of a frame (timeline); the array's size in common.glsl must agree.
pub const ROWS: usize = 4 + 2 * ARCS + SKY + NOTES;
/// Where the notes are looked for, Hz, and how finely.
const NOTE_LOW: f64 = 70.0;
const NOTE_HIGH: f64 = 5200.0;
const PER_OCTAVE: usize = 24;

fn ramp32(x: f32, lo: f64, hi: f64) -> f32 {
    let t = ((x - lo as f32) / (hi - lo) as f32).clamp(0.0, 1.0);
    t * t * (3.0f32 - 2.0f32 * t)
}

/// A power curve on this mix's own scale, 1 at its loud moments, 0 `span` dB under them.
fn level(power: &[f32], span: i32) -> Vec<f32> {
    let db: Vec<f32> = power.iter().map(|&p| 10.0f32 * (p + 1e-12f32).log10()).collect();
    let p97 = f64::from(np::percentile(&db, 97.0));
    let top = if -60.0 > p97 { -60.0 } else { p97 };
    db.iter().map(|&d| (1.0f32 + (d - top as f32) / span as f32).clamp(0.0, 1.0)).collect()
}

/// numpy's pairwise sum of float32 values (crate::np's, from -0.0 in short blocks), without the leading 0 +.
fn pw(v: &[f32]) -> f32 {
    np::pairwise_sum(v)
}

/// (volume, voice, syllable, starts, pan) per tick, from the stereo mix. volume follows how loud it is within a few hundredths of a
/// second. voice is the sound both channels share in the range a voice or a lead plays in, syllable each new vowel, consonant or note
/// of it: they move in a passage so loud that a level meter no longer does. starts: where one of those begins. pan: -1 left .. 1 right,
/// for 16 bands.
#[allow(clippy::type_complexity)]
fn listen(pcm: &[f32], n: usize) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<bool>, Vec<[f32; 16]>) {
    let size = 2048;
    let win: Vec<f32> = np::hanning(size).into_iter().map(|w| (w / size as f64) as f32).collect();
    let bins = np::rfftfreq(size, 1.0 / SR as f64);
    let lead: Vec<usize> = (0..bins.len()).filter(|&k| bins[k] >= 210.0 && bins[k] < 3200.0).collect();
    let span = (NOTE_HIGH / NOTE_LOW).log2();
    let group: Vec<usize> = bins.iter().map(|&b| (16.0 * (b.max(1.0) / NOTE_LOW).log2() / span).clamp(0.0, 15.0) as usize).collect();
    let edges: Vec<usize> = (0..16).map(|g| group.partition_point(|&x| x < g)).collect();
    let plan = Rfft::<f64>::new(size);
    // one tick's two spectra (complex64, as numpy's rfft of float32 gives them) and its rms
    let tick = |k: usize| -> (Vec<(f32, f32)>, Vec<(f32, f32)>, f32) {
        let base = 4096 - size / 2 + k * HOP;
        // np.mean(block * block, axis=(1, 2)): block is a sliding window over interleaved stereo, and the product keeps
        // that memory order, so the pairwise sum runs over L0^2, R0^2, L1^2, R1^2, ...
        let sq: Vec<f32> = (0..2 * size).map(|j| pcm.get(2 * base + j).map_or(0.0, |v| v * v)).collect();
        let mut specs = Vec::with_capacity(2);
        let mut buf = vec![0f64; size];
        let mut scratch = vec![0f64; size];
        for ch in 0..2 {
            for s in 0..size {
                let v = pcm.get(2 * (base + s) + ch).copied().unwrap_or(0.0);
                buf[s] = f64::from(v * win[s]);
            }
            plan.forward(&mut buf, &mut scratch);
            let mut z = Vec::with_capacity(size / 2 + 1);
            z.push((buf[0] as f32, 0.0));
            for j in 1..size / 2 {
                z.push((buf[2 * j - 1] as f32, buf[2 * j] as f32));
            }
            z.push((buf[size - 1] as f32, 0.0));
            specs.push(z);
        }
        let rms = pw(&sq) / (2 * size) as f32;
        let right = specs.pop().unwrap();
        (specs.pop().unwrap(), right, rms)
    };
    let per: Vec<(f32, [f32; 16], Vec<f32>, Vec<f32>)> = (0..n)
        .into_par_iter()
        .map(|k| {
            let (l, r, rms) = tick(k);
            let band = |z: &[(f32, f32)]| -> [f32; 16] {
                let p: Vec<f32> = z
                    .iter()
                    .map(|&(a, b)| {
                        let m = cabs32(a, b);
                        m * m
                    })
                    .collect();
                std::array::from_fn(|g| {
                    let a = edges[g];
                    let b = if g + 1 < 16 { edges[g + 1] } else { p.len() };
                    if b <= a { p[a] } else { p[a] + pw(&p[a + 1..b]) }
                })
            };
            let (bl, br) = (band(&l), band(&r));
            let pan: [f32; 16] = std::array::from_fn(|g| (br[g] - bl[g]) / (br[g] + bl[g] + 1e-12f32));
            let mut power = Vec::with_capacity(lead.len());
            for &j in &lead {
                let (s0, s1) = (l[j].0 + r[j].0, l[j].1 + r[j].1);
                let (d0, d1) = (l[j].0 - r[j].0, l[j].1 - r[j].1);
                let c = cabs32(s0, s1);
                let common = c * c;
                let d = cabs32(d0, d1);
                let a = common - 0.65f32 * (d * d);
                let b = 0.06f32 * common;
                power.push(if a >= b || a.is_nan() { a } else { b });
            }
            let mag: Vec<f32> = power.iter().map(|p| p.sqrt()).collect();
            (rms, pan, power, mag)
        })
        .collect();
    let mut rms = Vec::with_capacity(n);
    let mut mid = Vec::with_capacity(n);
    let mut flux = Vec::with_capacity(n);
    let mut pan = Vec::with_capacity(n);
    for k in 0..n {
        let (r, p, power, mag) = &per[k];
        rms.push(*r);
        pan.push(*p);
        let mut s = 0.0f32;
        for &v in power {
            s += v;
        }
        mid.push(s);
        let prev: Option<&Vec<f32>> = if k == 0 { None } else { Some(&per[k - 1].3) };
        let mut f = 0.0f32;
        for (j, &m) in mag.iter().enumerate() {
            let before = prev.map_or(0.0, |p| p[j]);
            let d = m - before;
            let rise = if d > 0.0 || d.is_nan() { d } else { 0.0 }; // np.maximum(0, d): NaN goes through
            f += rise * rise;
        }
        flux.push(f);
    }
    let volume = env_f32(&level(&rms, 21), 0.012, 0.092, RATE);
    let voice = env_f32(&level(&mid, 22), 0.014, 0.073, RATE);
    let fresh = level(&flux, 24);
    let sy: Vec<f32> = level(&flux, 16).iter().map(|v| v * v).collect();
    let syllable = env_f32(&sy, 0.0, 0.067, RATE);
    let padded = np::pad_zeros(&fresh, 4, 4);
    let usual = np::convolve(&np::pad_edge(&fresh, 10, 10), &[1.0f32 / 21.0; 21], Mode::Valid);
    let starts: Vec<bool> = (0..n)
        .map(|i| {
            let near = padded[i..i + 9].iter().copied().fold(f32::NEG_INFINITY, f32::max);
            fresh[i] >= near && fresh[i] > usual[i] + 0.10f32 && fresh[i] > 0.15f32
        })
        .collect();
    (volume, voice, syllable, starts, pan)
}

/// [ticks, NOTES, 4]: the notes sounding now, each with a spark of its own: its place from the song's lowest notes to its highest
/// (0..1), how far its spark reaches (0..1), its age in seconds, its number (+ where it is panned, 0..1). A note begins where something
/// can be heard to begin (starts), at a peak that stands out of the octave round it and has just risen. It keeps its place while it
/// sounds, follows a voice that glides, leaps again when it is struck again, and lets go when it dies away.
fn notes(pcm: &[f32], n: usize, pan: &[[f32; 16]], starts: &[bool], volume: &[f32]) -> Vec<[[f32; 4]; NOTES]> {
    let s64: Vec<f64> = starts.iter().map(|&b| f64::from(u8::from(b))).collect();
    let full = np::convolve(&s64, &[1.0; 6], Mode::Full);
    let begins: Vec<bool> = (0..n).map(|i| full.get(i + 2).is_some_and(|&v| v > 0.0)).collect();
    let size = 4096;
    let mono: Vec<f32> = (0..n * HOP).map(|i| (0.0f32 + (pcm[2 * (4096 + i)] + pcm[2 * (4096 + i) + 1])) / 2.0).collect();
    let mag = stft(&mono, size, HOP, n);
    let bins = size / 2 + 1;
    let hz = SR as f64 / size as f64;
    let count = (PER_OCTAVE as f64 * (NOTE_HIGH / NOTE_LOW).log2()) as usize + 1;
    let c: Vec<f64> = (0..count).map(|k| NOTE_LOW * 2f64.powf(k as f64 / PER_OCTAVE as f64)).collect();
    let at: Vec<usize> = c.iter().map(|&x| (x / hz).floor() as usize).collect();
    let w: Vec<f32> = c.iter().zip(&at).map(|(&x, &a)| (x / hz - a as f64) as f32).collect();
    let half = 2f64.powf(0.5 / PER_OCTAVE as f64);
    let wide: Vec<usize> = (0..count).filter(|&k| c[k] * (half * half - 1.0) > 1.5 * hz).collect();
    let mut db = vec![0f32; n * count];
    for i in 0..n {
        let row = &mag[i * bins..(i + 1) * bins];
        for k in 0..count {
            db[i * count + k] = 20.0f32 * (row[at[k]] * (1.0f32 - w[k]) + row[at[k] + 1] * w[k] + 1e-7f32).log10();
        }
        for &k in &wide {
            let (a, b) = ((c[k] / half / hz) as usize, (c[k] * half / hz) as usize + 2);
            let top = row[a..b.min(bins)].iter().copied().fold(f32::NEG_INFINITY, f32::max);
            db[i * count + k] = 20.0f32 * (top + 1e-7f32).log10();
        }
    }
    let tilt: Vec<f64> = c.iter().map(|&x| 3.0 * (x / 1000.0).log2()).collect();
    for i in 0..n {
        for k in 0..count {
            db[i * count + k] = (f64::from(db[i * count + k]) + tilt[k]) as f32;
        }
    }
    let p995 = np::percentile(&db, 99.5);
    let lvl: Vec<f32> = db.iter().map(|&d| (1.0f32 + (d - p995) / 42.0f32).clamp(0.0, 1.0)).collect();
    let r = PER_OCTAVE / 2;
    let mut stands = vec![0f64; n * count];
    for i in 0..n {
        let row = &db[i * count..(i + 1) * count];
        let padded: Vec<f64> = np::pad_edge(row, r + 1, r).into_iter().map(f64::from).collect();
        let cs = np::cumsum(&padded);
        for k in 0..count {
            stands[i * count + k] = f64::from(row[k]) - (cs[k + 2 * r + 1] - cs[k]) / (2 * r + 1) as f64;
        }
    }
    let rise: Vec<f32> = (0..n * count)
        .map(|idx| {
            let (i, k) = (idx / count, idx % count);
            let before = if i < 4 { db[i * count + k] } else { db[(i - 4) * count + k] };
            db[idx] - before
        })
        .collect();
    let worth: Vec<f64> = (0..n * count)
        .map(|idx| {
            let k = idx % count;
            let m = if c[k] > 170.0 && c[k] < 1900.0 { 1.0 } else { 0.78 };
            f64::from(lvl[idx]) * ((stands[idx] - 3.0) / 12.0).clamp(0.0, 1.3) * m
        })
        .collect();
    let group: Vec<usize> = (0..count).map(|k| (16 * k / count).min(15)).collect();
    let mut out = vec![[[0f32; 4]; NOTES]; n];
    let mut held: [Option<[f64; 8]>; NOTES] = [None; NOTES];
    let (mut number, mut last) = (0i64, -9i64);
    for i in 0..n {
        let mut free: Vec<usize> = (1..count - 1)
            .filter(|&k| {
                let idx = i * count + k;
                db[idx] >= db[idx - 1] && db[idx] > db[idx + 1] && stands[idx] > 5.5 && lvl[idx] > 0.22f32
            })
            .collect();
        let (lv, wt, up) = (&lvl[i * count..(i + 1) * count], &worth[i * count..(i + 1) * count], &rise[i * count..(i + 1) * count]);
        for slot in held.iter_mut() {
            let Some(mut t) = *slot else { continue };
            let (mut best, mut score) = (-1i64, -1.0f64);
            for &q in &free {
                let d = (q as f64 - t[0]).abs();
                if d <= 2.5 && wt[q] - 0.08 * d > score {
                    best = q as i64;
                    score = wt[q] - 0.08 * d;
                }
            }
            if best < 0 {
                t[3] += 1.0;
                t[1] *= 0.86;
                *slot = if t[3] > 5.0 { None } else { Some(t) };
                continue;
            }
            let b = best as usize;
            free.retain(|&q| q != b);
            t[0] += 0.45 * (b as f64 - t[0]);
            let now = f64::from(lv[b]);
            if begins[i] && f64::from(up[b]) > 7.0 && i as f64 - t[2] >= 9.0 {
                number += 1;
                t[2] = i as f64;
                t[4] = number as f64;
                t[5] = now;
                t[6] = ((f64::from(up[b]) - 4.0) / 14.0).min(1.0) * now;
            }
            t[1] += 0.6 * (now - t[1]);
            t[5] = if now > t[5] { now } else { t[5] };
            t[7] += 0.10 * (f64::from(pan[i][group[b]]) - t[7]);
            t[3] = 0.0;
            *slot = if t[1] < 0.60 * t[5] { None } else { Some(t) };
        }
        if begins[i] && i as i64 - last >= 4 && !free.is_empty() {
            let mut cand: Vec<usize> = free.iter().copied().filter(|&q| wt[q] > 0.24 && up[q] > 5.0f32).collect();
            let key = |q: usize| -(wt[q] * (0.5 + f64::from(up[q]).min(16.0) / 16.0));
            cand.sort_by(|&a, &b| key(a).partial_cmp(&key(b)).unwrap());
            cand.truncate(3);
            for q in cand {
                if held.iter().flatten().any(|t| (t[0] - q as f64).abs() < 4.0) {
                    continue;
                }
                let empty: Vec<usize> = (0..NOTES).filter(|&s| held[s].is_none()).collect();
                let s = if !empty.is_empty() {
                    empty[(number as usize) % empty.len()]
                } else {
                    let tired: Vec<f64> = held.iter().map(|t| t.map_or(f64::INFINITY, |t| t[1] * (0.35 + 0.65 * 0.965f64.powf(i as f64 - t[2])))).collect();
                    let s = np::argmin(&tired);
                    if i as f64 - held[s].unwrap()[2] < 8.0 || f64::from(lv[q]) < 1.2 * tired[s] {
                        continue;
                    }
                    s
                };
                number += 1;
                last = i as i64;
                let now = f64::from(lv[q]);
                held[s] =
                    Some([q as f64, now, i as f64, 0.0, number as f64, now, ((f64::from(up[q]) - 2.0) / 14.0).min(1.0) * now, f64::from(pan[i][group[q]])]);
            }
        }
        for s in 0..NOTES {
            let Some(t) = held[s] else { continue };
            let age = (i as f64 - t[2]) / RATE as f64;
            let reach = t[1].powf(1.5) * (0.22 + 0.26 * (-age / 0.35).exp()) + 0.86 * t[6] * (-age / 0.085).exp();
            // reach is a numpy float64 (np.exp of a Python float), so its product with the float32 volume runs in double
            let v = 0.34f32 + 0.86f32 * volume[i];
            out[i][s] = [t[0] as f32, (reach * f64::from(v)) as f32, age as f32, (t[4] + 0.5 + 0.45 * t[7]) as f32];
        }
    }
    // its place: mostly how many of the song's notes are lower
    let sounding: Vec<(usize, usize)> = (0..n).flat_map(|i| (0..NOTES).map(move |s| (i, s))).filter(|&(i, s)| out[i][s][1] > 0.0).collect();
    if !sounding.is_empty() {
        let x: Vec<f32> = sounding.iter().map(|&(i, s)| out[i][s][0]).collect();
        let qs = np::linspace(0.0, 100.0, 33);
        let xp: Vec<f64> = np::percentile_list_f32(&x, &qs).iter().enumerate().map(|(k, p)| p + k as f64 * 1e-4).collect();
        let fp = np::linspace(0.0, 1.0, 33);
        let xs: Vec<f64> = x.iter().map(|&v| f64::from(v)).collect();
        let lower = np::interp(&xs, &xp, &fp);
        for (k, &(i, s)) in sounding.iter().enumerate() {
            out[i][s][0] = (0.80 * lower[k] + f64::from(0.20f32 * x[k] / (count - 1) as f32)) as f32;
        }
    }
    for row in &mut out {
        let top = row.iter().map(|r| r[1]).fold(f32::NEG_INFINITY, f32::max);
        let top = if 1e-6f32 > top { 1e-6f32 } else { top };
        for r in row.iter_mut() {
            let lead = r[1] / top;
            let v = r[1] * (0.66f32 + 0.62f32 * ramp32(lead, 0.70, 1.0));
            r[1] = if v < 1.0 { v } else { 1.0 };
        }
    }
    out
}

/// Python's float `%`.
fn py_mod(a: f64, b: f64) -> f64 {
    crate::analysis::beats::py_mod(a, b)
}

struct Arc_ {
    born: usize,
    path: f64,
    size: f64,
    land: f64,
    hold: usize,
    stop: usize,
    cool: usize,
    fed: f64,
    end: usize,
    cold: usize,
}

/// The arcs that reach the cage: ([ticks, ARCS, 4] path number, age, current, cooling 0..1; [ticks, ARCS, 4] where on the cage it lands,
/// its size, seconds since it let go, unused). wanted: how many the music can feed. Each arc asks for more than the one before, so they
/// come and go one by one. An arc holds through small dips, then lets go and cools where it is; a hard hit can feed it again before it is
/// cold. On a hit one arc is the strike itself, the rest are smaller the later they come; successive strikes go to opposite sides and
/// work their way round the frame.
#[allow(clippy::type_complexity)]
fn arcs(wanted: &[f32], strike: &[f32], drop: &[bool]) -> (Vec<[[f32; 4]; ARCS]>, Vec<[[f32; 4]; ARCS]>) {
    let n = wanted.len();
    let mut a = vec![[[0f32; 4]; ARCS]; n];
    let mut b = vec![[[0f32; 4]; ARCS]; n];
    let mut rng: Vec<Pcg64> = (0..ARCS).map(|k| Pcg64::new(734 + k as u128)).collect();
    let gate: Vec<f64> = rng.iter_mut().enumerate().map(|(k, r)| k as f64 + r.uniform(0.32, 0.83)).collect();
    let mut live: Vec<Option<Arc_>> = (0..ARCS).map(|_| None).collect();
    let mut beats = 0i64;
    let rt = |x: f64| (RATE as f64 * x).round_ties_even() as usize;
    for i in 0..n {
        let w = f64::from(wanted[i]);
        let hit = f64::from(strike[i]);
        let hard = hit > 0.30 || drop[i];
        beats += i64::from(hard);
        let mut new = 0usize;
        for k in 0..ARCS {
            if live[k].as_ref().is_some_and(|t| i >= t.cold) {
                live[k] = None;
            }
            if live[k].is_none() {
                if w < gate[k] {
                    continue;
                }
                let r = &mut rng[k];
                let long = k < 3 && (new > 0 || !hard);
                let (hold, life) = if long { (r.uniform(0.10, 0.24), r.uniform(0.50, 1.30)) } else { (r.uniform(0.07, 0.15), r.uniform(0.20, 0.55)) };
                let (size, land) = if hard {
                    let power = hit.max(if drop[i] { 1.0 } else { 0.0 });
                    let size = (0.70 + 0.55 * power + 0.45 * f64::from(u8::from(drop[i]))) * [1.0, 0.60, 0.46, 0.38, 0.33][new.min(4)];
                    (size, 0.56 * beats as f64 + 0.381966 * new as f64 + r.uniform(-0.035, 0.035))
                } else {
                    let s = r.uniform(0.36, 0.56);
                    (s, r.uniform(0.0, 1.0))
                };
                let taken: Vec<f64> = live.iter().flatten().map(|o| o.land).collect();
                let spots: Vec<f64> = [0.0, 0.11, -0.11, 0.21, -0.21, 0.32, 0.43].iter().map(|d| land + d).collect();
                let gap: Vec<f64> = spots
                    .iter()
                    .map(|&x| taken.iter().map(|&o| (py_mod(x - o + 0.5, 1.0) - 0.5).abs()).fold(0.5, |m: f64, v| if v < m { v } else { m }))
                    .collect();
                let pick = spots.iter().zip(&gap).find(|(_, g)| **g > 0.085).map_or(spots[np::argmax(&gap)], |(x, _)| *x);
                let land = py_mod(pick, 1.0);
                let cool = rt(if long { r.uniform(0.34, 0.62) } else { r.uniform(0.24, 0.46) });
                let (hold_t, stop) = (i + rt(hold), i + rt(life));
                let end = i + rt(if long { 1.9 } else { 1.1 });
                live[k] = Some(Arc_ { born: i, path: (i * (ARCS + 1) + k + 1) as f64, size, land, hold: hold_t, stop, cool, fed: 1.0, end, cold: stop + cool });
                new += 1;
            } else {
                let t = live[k].as_mut().unwrap();
                if i < t.stop {
                    if i >= t.hold && w < gate[k] - 0.27 {
                        t.stop = i;
                        t.cold = i + t.cool;
                    }
                } else if w >= gate[k] && hard && i < t.end && ((i - t.stop) as f64) < 0.45 * t.cool as f64 {
                    t.stop = i + rt(rng[k].uniform(0.12, 0.34));
                    t.hold = i + rt(0.075);
                    t.cold = t.stop + t.cool;
                }
            }
            let t = live[k].as_mut().unwrap();
            if i < t.stop {
                t.fed += 0.5 * ((w - gate[k] + 0.65).clamp(0.0, 1.0) - t.fed);
            }
            let since = i.saturating_sub(t.stop) as f64;
            a[i][k] = [
                t.path as f32,
                ((i - t.born) as f64 / RATE as f64) as f32,
                ((0.46 + 0.54 * t.fed) * (0.55 + 0.45 * t.size.min(1.6))) as f32,
                (since / t.cool as f64) as f32,
            ];
            b[i][k] = [t.land as f32, t.size as f32, (since / RATE as f64) as f32, 0.0];
        }
    }
    for row in &mut a {
        let load = np::pairwise_sum(&row.iter().map(|x| x[2] * (1.0f32 - x[3])).collect::<Vec<f32>>());
        let load = 0.0f32 + load;
        let div = (1.0f32 + 0.42f32 * (load - 2.1f32).max(0.0)).sqrt();
        for x in row.iter_mut() {
            x[2] /= div;
        }
    }
    (a, b)
}

/// [ticks, SKY, 4]: the storm far behind: each bolt's number, age, strength, and how far it is spent (0..1). How many a hit lights, how
/// bright they are and how long they last all go with the volume it lands in: one faint bolt for a soft kick in a quiet passage, half the
/// sky for a hard one at full volume, every step between. The owner, 2026-12-16: "tune down the background bolts to be 20% less bright
/// and fire 20% less often": every fifth hit that would light the sky (a drop's never) lights nothing, and every bolt is 0.8 as strong.
fn sky(volume: &[f32], kicks: &[f32], snap: &[f32], syllable: &[f32], drop: &[bool]) -> Vec<[[f32; 4]; SKY]> {
    let n = volume.len();
    let mut out = vec![[[0f32; 4]; SKY]; n];
    let (mut until, mut strong) = ([0usize; SKY], [0f64; SKY]);
    let (mut prev, mut count) = (-(RATE as i64), 0usize);
    for i in 0..n {
        if !(kicks[i] > 0.025f32 || snap[i] > 0.30f32 || drop[i]) {
            continue;
        }
        let v = f64::from(volume[i]);
        let d = f64::from(u8::from(drop[i]));
        let drum = f64::from(kicks[i]).max(d);
        let accent = drum.max(f64::from(snap[i]) * (0.48 + 0.30 * f64::from(syllable[i])));
        if drum == 0.0 && (((i as i64 - prev) as f64) < 0.16 * RATE as f64 || accent * v < 0.14) {
            continue;
        }
        prev = i as i64;
        count += 1;
        if count % 5 == 0 && !drop[i] {
            continue;
        }
        let bolts = if drum > 0.0 { 1 + (4.8 * v.powf(1.5) * drum + 0.25) as usize + 2 * usize::from(drop[i]) } else { 1 + (1.5 * v * accent) as usize };
        let power = 0.8 * (0.20 + 0.80 * v.powf(1.2)) * (0.35 + 0.65 * accent);
        for j in 0..bolts {
            let weight = power / (1.0 + 0.36 * j as f64);
            let left: Vec<f64> = (0..SKY).map(|s| if until[s] > i { strong[s] * (until[s] - i) as f64 } else { 0.0 }).collect();
            let s = np::argmin(&left);
            if until[s] > i && !drop[i] && weight * RATE as f64 * 0.3 < left[s] {
                break;
            }
            let life = ((0.22 + 0.42 * v - 0.025 * j as f64) * RATE as f64).round_ties_even().max(2.0) as usize;
            let end = n.min(i + life);
            for row in out.iter_mut().take(end.max(until[s])).skip(i) {
                row[s] = [0.0; 4];
            }
            until[s] = end;
            strong[s] = weight;
            for (k, row) in out.iter_mut().enumerate().take(end).skip(i) {
                let age = (k - i) as f64;
                row[s] = [(i * (SKY + 1) + j + 1) as f32, (age / RATE as f64) as f32, weight as f32, (age / life as f64) as f32];
            }
        }
    }
    out
}

/// The newest of these events: its number, how long ago, how hard, the volume then.
fn last(events: &[f32], volume: &[f32]) -> Vec<[f32; 4]> {
    let mut l = 0usize;
    events
        .iter()
        .enumerate()
        .map(|(at, &e)| {
            if e > 0.0 && at > l {
                l = at;
            }
            [l as f32, ((at - l) as f64 / RATE as f64) as f32, events[l], volume[l]]
        })
        .collect()
}

/// [frames, ROWS, 4] float32: u_discharge for every frame. weights: the kick on each frame, 0..1 (badge::motion). The rows:
///
/// - 0: volume, voice, syllable
/// - 1: thump, snap, pull
/// - 2: the last kick: its number, age, weight, the volume then
/// - 3: the last snare or stab, the same
/// - from 4: the arcs, then the arcs again (arcs()), the sky (sky()), the notes (notes())
pub fn timeline(f: &Features, weights: &[f32]) -> Vec<[[f32; 4]; ROWS]> {
    let frames: Vec<usize> = (0..f.n).map(|i| frame_at(i as i64, f.fps, RATE) as usize).collect();
    let n = frames[frames.len() - 1] + 1;
    let h = &f.heard;
    let curve = |x: &[f32]| -> Vec<f32> { (0..n).map(|i| x[i.min(x.len() - 1)]).collect() };
    let ticks = |x: &[f32]| -> Vec<f32> {
        let mut out = vec![0f32; n];
        for (k, &v) in x.iter().enumerate().take(frames.len()) {
            if v > out[frames[k]] {
                out[frames[k]] = v;
            }
        }
        out
    };
    let events: Vec<(usize, usize, bool)> =
        f.events.iter().map(|&(a, b, main)| (frames[a.min(f.n - 1)], frames[b.min(f.n - 1)] + usize::from(b >= f.n), main)).collect();
    let (energy, bass) = (curve(&h.s.energy), curve(&h.s.bass));
    let (_, build, _) = drop_scalars(&events, RATE, n);
    let (quick, voice, syllable, starts, pan) = listen(&h.pcm, n);
    let loud = curve(&h.s.loud);
    let volume: Vec<f32> = (0..n).map(|i| 0.50f32 * quick[i] + 0.29f32 * ramp32(loud[i], 0.33, 1.39) + 0.21f32 * energy[i]).collect();
    let mut drop = vec![false; n];
    let mut section = vec![0f32; n];
    for &(a, b, main) in &events {
        drop[a] = true;
        for v in &mut section[a..b.min(n)] {
            *v = if main { 1.0 } else { 0.70 };
        }
    }
    let kicks = ticks(&weights.iter().map(|w| w.clamp(0.0, 1.0)).collect::<Vec<f32>>());
    let mut snap = vec![0f32; f.n];
    for r in &f.hits {
        let v = ramp32(r[1], 0.45, 1.35) * (0.42f32 + 0.58f32 * r[2]);
        let k = r[0] as usize;
        if v > snap[k] {
            snap[k] = v;
        }
    }
    let snap: Vec<f32> = ticks(&snap).iter().zip(&kicks).map(|(s, k)| s * (1.0f32 - k)).collect();
    let (thump, crack) = (env_f32(&kicks, 0.0, 0.088, RATE), env_f32(&snap, 0.0, 0.061, RATE));
    let lead = (RATE as f64 * 0.085).round_ties_even() as usize;
    let mut pull = vec![0f32; n];
    for i in 0..n {
        if !(kicks[i] > 0.42f32 || drop[i]) {
            continue;
        }
        let start = i.saturating_sub(lead);
        let top = f64::from(kicks[i]).max(f64::from(u8::from(drop[i])));
        for (m, slot) in pull[start..i].iter_mut().enumerate() {
            let x = (m + 1) as f64 / lead as f64;
            let v = top * (x * x);
            if v > f64::from(*slot) {
                *slot = v as f32;
            }
        }
    }
    for (p, t) in pull.iter_mut().zip(&thump) {
        *p *= 1.0f32 - t;
    }
    let field: Vec<f32> = (0..n).map(|i| 0.55f32 * energy[i] + 0.27f32 * volume[i] + 0.18f32 * bass[i]).collect();
    let drop_env = env_f32(&drop.iter().map(|&d| f32::from(u8::from(d))).collect::<Vec<f32>>(), 0.0, 0.092, RATE);
    let wanted: Vec<f32> = (0..n)
        .map(|i| {
            let steady = (6.8f32 * (field[i] - 0.50f32)).max(0.0) + section[i] * (0.38f32 + 0.82f32 * volume[i]);
            let thrust = thump[i] * (1.9f32 + 3.6f32 * volume[i]) + 1.27f32 * crack[i] + 0.82f32 * syllable[i];
            let w = (steady + thrust * ramp32(field[i] + 0.16f32 * section[i], 0.29, 0.88)) * (1.0f32 - 0.65f32 * build[i].powf(3.0));
            let floor = drop_env[i] * (6.8f32 + 4.7f32 * field[i]);
            if w >= floor || w.is_nan() { w } else { floor }
        })
        .collect();
    let (arc_a, arc_b) = arcs(&wanted, &kicks, &drop);
    let skies = sky(&volume, &kicks, &snap, &syllable, &drop);
    let nts = notes(&h.pcm, n, &pan, &starts, &volume);
    let lk = last(&kicks.iter().map(|&k| if k > 0.025f32 { k } else { 0.0 }).collect::<Vec<f32>>(), &volume);
    let ls = last(&snap.iter().map(|&s| if s > 0.28f32 { s } else { 0.0 }).collect::<Vec<f32>>(), &volume);
    frames
        .iter()
        .map(|&t| {
            let mut row = [[0f32; 4]; ROWS];
            row[0] = [volume[t], voice[t], syllable[t], 0.0];
            row[1] = [thump[t], crack[t], pull[t], 0.0];
            row[2] = lk[t];
            row[3] = ls[t];
            row[4..4 + ARCS].copy_from_slice(&arc_a[t]);
            row[4 + ARCS..4 + 2 * ARCS].copy_from_slice(&arc_b[t]);
            row[4 + 2 * ARCS..4 + 2 * ARCS + SKY].copy_from_slice(&skies[t]);
            row[4 + 2 * ARCS + SKY..].copy_from_slice(&nts[t]);
            row
        })
        .collect()
}
