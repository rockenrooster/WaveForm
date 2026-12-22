//! What carries the tune: the voice or lead, the notes that sound, and the side the sound comes from. Voltage was the first look to
//! follow them (crate::voltage); since 2026-12-22 every look does, through the house's own reactions (waveform_gpu's engine: the glow
//! breathes with the voice, the notes stand out in the spectrum each look draws) and the uniforms u_voice, u_syllable, u_lean and u_notes.
//! The stereo is a switch of its own, off unless it is turned on (the owner, 2026-12-22): each side of the picture then shows its own
//! channel, and the light leans to the side the sound is on.
//!
//! Worked out once a song, on the analysis' own ticks, from the stereo mix as the analysis keeps it. numpy's precision and summation
//! order in sound() and held(): Voltage's arcs come out of them as they did when the owner approved it.

use rayon::prelude::*;

use super::curves::{env_f32, env_rows};
use super::listen::PAD;
use super::spectrum::{band_matrix, band_power, stft};
use super::{HOP, N_BANDS, RATE, SR};
use crate::fft::{Rfft, cabs32};
use crate::np::{self, Mode};

/// Its own version, in its files' names: bump it when what is worked out here changes.
pub const LEAD_V: u32 = 1;
/// Notes held at once, at most.
pub const NOTES: usize = 5;
/// Where the notes are looked for, Hz, and how finely.
const NOTE_LOW: f64 = 70.0;
const NOTE_HIGH: f64 = 5200.0;
const PER_OCTAVE: usize = 24;
/// The places a note can be at: NOTE_LOW and up, PER_OCTAVE an octave.
pub const PLACES: usize = 150;

/// How far a sounding note's bar is lifted towards full, and how much the others give way to it (rows()).
const LIFT: f32 = 0.60;
const HUSH: f32 = 0.05;
/// A sound on one side alone is drawn as if it were this much louder there, dB: its bar on the other side sinks and does not vanish.
const SIDE_DB: f64 = 14.0;

/// The notes held at a tick: each its place (0 .. PLACES), its level (0..1), the tick it began on, ticks since it was last heard, its
/// number, the highest level it had, how hard it began, where it is panned (-1 .. 1).
pub type Held = [Option<[f64; 8]>; NOTES];

pub fn ramp32(x: f32, lo: f64, hi: f64) -> f32 {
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

/// What sound() hears, tick by tick.
pub struct Sound {
    pub volume: Vec<f32>,
    pub voice: Vec<f32>,
    pub syllable: Vec<f32>,
    pub starts: Vec<bool>,
    pub pan: Vec<[f32; 16]>,
    /// the whole sound's power left and right, its high end weighted up as the ear does, the bass left out: it is in the middle
    pub sides: Vec<(f32, f32)>,
}

/// The stereo mix heard. volume follows how loud it is within a few hundredths of a
/// second. voice is the sound both channels share in the range a voice or a lead plays in, syllable each new vowel, consonant or note
/// of it: they move in a passage so loud that a level meter no longer does. starts: where one of those begins. pan: -1 left .. 1 right,
/// for 16 bands.
#[allow(clippy::type_complexity)]
pub fn sound(pcm: &[f32], n: usize) -> Sound {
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
    let per: Vec<(f32, [f32; 16], (f32, f32), Vec<f32>, Vec<f32>)> = (0..n)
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
            // from the fourth band on (180 Hz), each 0.4 of an octave up worth a fifth more
            let side = |b: &[f32; 16]| (3..16).map(|g| b[g] * 1.2f32.powi(g as i32)).sum::<f32>();
            let sides = (side(&bl), side(&br));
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
            (rms, pan, sides, power, mag)
        })
        .collect();
    let mut rms = Vec::with_capacity(n);
    let mut mid = Vec::with_capacity(n);
    let mut flux = Vec::with_capacity(n);
    let mut pan = Vec::with_capacity(n);
    let mut sides = Vec::with_capacity(n);
    for k in 0..n {
        let (r, p, s, power, mag) = &per[k];
        rms.push(*r);
        pan.push(*p);
        sides.push(*s);
        let mut s = 0.0f32;
        for &v in power {
            s += v;
        }
        mid.push(s);
        let prev: Option<&Vec<f32>> = if k == 0 { None } else { Some(&per[k - 1].4) };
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
    Sound { volume, voice, syllable, starts, pan, sides }
}

/// The notes sounding at each tick. A note begins where something
/// can be heard to begin (starts), at a peak that stands out of the octave round it and has just risen. It keeps its place while it
/// sounds, follows a voice that glides, leaps again when it is struck again, and lets go when it dies away.
pub fn held(pcm: &[f32], n: usize, pan: &[[f32; 16]], starts: &[bool]) -> Vec<Held> {
    let s64: Vec<f64> = starts.iter().map(|&b| f64::from(u8::from(b))).collect();
    let full = np::convolve(&s64, &[1.0; 6], Mode::Full);
    let begins: Vec<bool> = (0..n).map(|i| full.get(i + 2).is_some_and(|&v| v > 0.0)).collect();
    let size = 4096;
    let mono: Vec<f32> = (0..n * HOP).map(|i| (0.0f32 + (pcm[2 * (4096 + i)] + pcm[2 * (4096 + i) + 1])) / 2.0).collect();
    let mag = stft(&mono, size, HOP, n);
    let bins = size / 2 + 1;
    let hz = SR as f64 / size as f64;
    let count = PLACES;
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
    let mut out: Vec<Held> = Vec::with_capacity(n);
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
        out.push(held);
    }
    out
}

/// The song's lead, tick by tick, as the picture follows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lead {
    /// how strong the voice or lead is, 0..1
    pub voice: Vec<f32>,
    /// 1 where a syllable or a note of it begins, falling off in 0.07 s
    pub syllable: Vec<f32>,
    /// the voice against its own last few seconds, -1..1: above 0 as a phrase swells, under it in the pause after. 0 on average, so that
    /// what follows it leaves a look as bright as it was.
    pub breath: Vec<f32>,
    /// the side the sound is on, -1 left .. 1 right, on the song's own scale: a song in mono stays near 0. Slow (half a second), so that an
    /// echo that jumps from side to side sways the light and does not jolt it.
    pub lean: Vec<f32>,
    /// the notes sounding: (where on the spectrum's axis, 0..1; how much it stands out, 0..1; its age in seconds; where it is panned, -1..1)
    pub notes: Vec<[[f32; 4]; NOTES]>,
}

/// The mean over `half` ticks on both sides.
fn around(x: &[f32], half: usize) -> Vec<f32> {
    let sums: Vec<f64> = std::iter::once(0.0)
        .chain(x.iter().scan(0.0, |s, v| {
            *s += f64::from(*v);
            Some(*s)
        }))
        .collect();
    (0..x.len())
        .map(|i| {
            let (a, b) = (i.saturating_sub(half), (i + half + 1).min(x.len()));
            ((sums[b] - sums[a]) / (b - a) as f64) as f32
        })
        .collect()
}

/// How much louder the right channel is than the left in each band of the picture's spectrum ([ticks, N_BANDS]), as the looks' second channel
/// has it: 128 the same, 1 and 255 the bars a full half of their height apart. spec: Heard::spec. The two channels go through the picture's own window and bands, each falling as the bars do, and what the difference is on the
/// bars' scale: 40 dB are its height (listen's picture()).
pub fn sides(pcm: &[f32], n: usize, spec: &[f32]) -> Vec<u8> {
    let (w, _) = band_matrix(4096);
    let power = |ch: usize| {
        let x: Vec<f32> = (0..n * HOP).map(|i| pcm[2 * (PAD + i) + ch]).collect();
        let pw: Vec<f32> = stft(&x, 4096, HOP, n).into_iter().map(|m| m * m).collect();
        let mut bands: Vec<f64> = band_power(&pw, 2049, &w).into_iter().map(f64::from).collect();
        env_rows(&mut bands, N_BANDS, 0.0, 0.14, RATE);
        bands
    };
    let (l, r) = rayon::join(|| power(0), || power(1));
    let mut out = vec![128u8; n * N_BANDS];
    out.par_chunks_mut(N_BANDS).enumerate().for_each(|(i, out)| {
        let at = i * N_BANDS;
        let d: [f64; N_BANDS] = std::array::from_fn(|b| {
            let db = (10.0 * ((r[at + b] + 1e-12) / (l[at + b] + 1e-12)).log10()).clamp(-SIDE_DB, SIDE_DB);
            let y = f64::from(spec[at + b]).clamp(0.0, 1.0).powf(2.0 / 3.0); // the bar on its scale in dB
            let bar = |half: f64| (y + half / 40.0).clamp(0.0, 1.0).powf(1.5);
            if y > 0.0 { 0.5 * (bar(0.5 * db) - bar(-0.5 * db)) } else { 0.0 }
        });
        for (b, slot) in out.iter_mut().enumerate() {
            let near = |k: i64| d[(b as i64 + k).clamp(0, N_BANDS as i64 - 1) as usize];
            let v = 0.25 * near(-1) + 0.5 * near(0) + 0.25 * near(1);
            *slot = (128.0 + (v / 0.5 * 127.0).round()).clamp(1.0, 255.0) as u8;
        }
    });
    out
}

impl Lead {
    /// n ticks of the song's padded stereo (Heard::pcm).
    pub fn of(pcm: &[f32], n: usize) -> Lead {
        let s = sound(pcm, n);
        let smooth = env_f32(&s.voice, 0.05, 0.25, RATE);
        let usual = around(&around(&smooth, RATE), RATE); // about two seconds on both sides
        let breath: Vec<f32> = smooth.iter().zip(&usual).map(|(v, u)| (2.4 * (v - u)).clamp(-1.0, 1.0)).collect();
        let breath = around(&breath, 2);

        // The side: power left and right, each over half a second, so that one hat on the left does not pull the light over.
        let half = RATE / 4;
        let side = |k: usize| around(&around(&s.sides.iter().map(|p| if k == 0 { p.0 } else { p.1 }).collect::<Vec<_>>(), half), half);
        let (l, r) = (side(0), side(1));
        let raw: Vec<f32> = l.iter().zip(&r).map(|(l, r)| (r - l) / (r + l + 1e-9)).collect();
        // against its usual place: a mix that sits a little to one side is not a sound on that side
        let heard: Vec<f32> = raw.iter().zip(&s.volume).filter(|(_, v)| **v > 0.3).map(|(p, _)| *p).collect();
        let middle = if heard.is_empty() { 0.0 } else { np::percentile(&heard, 50.0) };
        let off: Vec<f32> = heard.iter().map(|p| (p - middle).abs()).collect();
        let wide = (if off.is_empty() { 0.0 } else { np::percentile(&off, 97.0) }).max(0.10);
        let loud = env_f32(&s.volume, 0.1, 0.4, RATE);
        let lean: Vec<f32> = raw.iter().zip(&loud).map(|(p, v)| ((p - middle) / wide).clamp(-1.0, 1.0) * ramp32(*v, 0.10, 0.45)).collect();
        let lean = around(&lean, half / 2);

        let bands = (16000.0f64 / 30.0).log2();
        let notes = held(pcm, n, &s.pan, &s.starts)
            .iter()
            .enumerate()
            .map(|(i, at)| {
                let top = at.iter().flatten().map(|t| t[1]).fold(1e-6, f64::max);
                let mut out = [[0f32; 4]; NOTES];
                for (slot, t) in out.iter_mut().zip(at) {
                    let Some(t) = t else { continue };
                    let age = (i as f64 - t[2]) / RATE as f64;
                    let hz = NOTE_LOW * 2f64.powf(t[0] / PER_OCTAVE as f64);
                    // the strongest of them leads, and each is clearest as it begins
                    let lead = f64::from(ramp32((t[1] / top) as f32, 0.55, 1.0));
                    let reach = t[1].min(1.0).powf(1.2) * (0.55 + 0.45 * (-age / 0.30).exp()) * (0.45 + 0.55 * lead);
                    // the bands' middles: the first is 1.5 of 130 steps up (spectrum::band_matrix)
                    let band = ((hz / 30.0).log2() / bands * (N_BANDS + 1) as f64 - 1.0) / (N_BANDS - 1) as f64;
                    *slot = [band.clamp(0.0, 1.0) as f32, reach as f32, age as f32, t[7].clamp(-1.0, 1.0) as f32];
                }
                out
            })
            .collect();
        Lead { voice: s.voice, syllable: s.syllable, breath, lean, notes }
    }

    fn columns(&self) -> [&Vec<f32>; 4] {
        [&self.voice, &self.syllable, &self.breath, &self.lean]
    }

    /// As float16, half a megabyte a song.
    pub fn encode(&self) -> Vec<u8> {
        let put = |x: f32| half::f16::from_f32(x).to_bits().to_le_bytes();
        let mut out = b"WFL1".to_vec();
        out.extend_from_slice(&(self.voice.len() as u32).to_le_bytes());
        out.extend(self.columns().into_iter().flatten().flat_map(|x| put(*x)));
        out.extend(self.notes.iter().flatten().flatten().flat_map(|x| put(*x)));
        out
    }

    /// What encode() wrote, of a song of n ticks.
    pub fn decode(b: &[u8], n: usize) -> Option<Lead> {
        if b.get(..4)? != b"WFL1" || b.get(4..8)? != (n as u32).to_le_bytes() || b.len() != 8 + 2 * n * (4 + 4 * NOTES) {
            return None;
        }
        let all: Vec<f32> = b[8..].chunks_exact(2).map(|c| half::f16::from_le_bytes([c[0], c[1]]).to_f32()).collect();
        let column = |k: usize| all[k * n..(k + 1) * n].to_vec();
        let notes = all[4 * n..].chunks_exact(4 * NOTES).map(|row| std::array::from_fn(|s| std::array::from_fn(|k| row[4 * s + k]))).collect();
        Some(Lead { voice: column(0), syllable: column(1), breath: column(2), lean: column(3), notes })
    }
}

/// The spectrum as the looks draw it, [ticks, N_BANDS, 2] bytes: how loud, and which side is louder. spec: Heard::spec. lead: its notes stand
/// out by that much, 1 as the house has it (config.toml [react] voice): each lifts its own band and the one on either side, everything
/// else over the bass gives way a little; a lift lets go over 0.14 s, as the bars fall. sides: sides(), None: both sides the same.
pub fn rows(spec: &[f32], lead: Option<(&Lead, f32)>, sides: Option<&[u8]>) -> Vec<u8> {
    let fall = (-1.0 / (RATE as f32 * 0.14)).exp();
    let (mut lift, mut hush) = ([0f32; N_BANDS], 0f32);
    let mut out = Vec::with_capacity(2 * spec.len());
    for (i, row) in spec.chunks_exact(N_BANDS).enumerate() {
        let mut now = [0f32; N_BANDS];
        let mut top = 0f32;
        for &[at, reach, ..] in lead.and_then(|(l, _)| l.notes.get(i)).into_iter().flatten().filter(|t| t[1] > 0.0) {
            let b = at * (N_BANDS - 1) as f32;
            for (j, slot) in now.iter_mut().enumerate().take((b + 4.0) as usize).skip((b - 3.0).max(0.0) as usize) {
                let d = (j as f32 - b) / 1.1;
                *slot = slot.max(reach * (-d * d).exp());
            }
            top = top.max(reach);
        }
        hush = top.max(hush * fall);
        let k = lead.map_or(0.0, |l| l.1);
        for (j, (v, l)) in row.iter().zip(&mut lift).enumerate() {
            *l = now[j].max(*l * fall);
            let over = ((j as f32 - 26.0) / 10.0).clamp(0.0, 1.0); // from 110 Hz on: the kick's and the bass' bars are theirs
            let v = v * (1.0 - HUSH * k * hush * over) + LIFT * k * *l * (1.0 - v) * (0.35 + 0.65 * v) * over.max(0.4);
            out.push((v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            out.push(sides.map_or(128, |s| s[i * N_BANDS + j]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sung line: 220 Hz (with its overtones) for a second and a half, a pause, 330 Hz on the left, then 440 Hz on the right, over a soft
    /// noise in the middle.
    fn song() -> (Vec<f32>, usize) {
        let n = 12 * RATE;
        let mut pcm = vec![0f32; 2 * (PAD + n * HOP + PAD + HOP)];
        let mut rng = crate::rng::Pcg64::new(3);
        for i in 0..n * HOP {
            let t = i as f64 / SR as f64;
            let (hz, on, side) = match t {
                t if (1.0..2.5).contains(&t) => (220.0, true, 0.0),
                t if (4.0..6.0).contains(&t) => (330.0, true, -0.8),
                t if (8.0..10.0).contains(&t) => (440.0, true, 0.8),
                _ => (0.0, false, 0.0),
            };
            let tone = if on { (1..5).map(|k| (std::f64::consts::TAU * hz * f64::from(k) * t).sin() / f64::from(k * k)).sum::<f64>() * 0.35 } else { 0.0 };
            let hiss = 0.004 * (rng.uniform(0.0, 1.0) - 0.5);
            pcm[2 * (PAD + i)] = (tone * (1.0 - side) + hiss) as f32;
            pcm[2 * (PAD + i) + 1] = (tone * (1.0 + side) + hiss) as f32;
        }
        (pcm, n)
    }

    /// The voice swells and rests, the notes are where they are played, and the light goes to their side.
    #[test]
    fn a_sung_line_is_followed() {
        let (pcm, n) = song();
        let l = Lead::of(&pcm, n);
        let sides = sides(&pcm, n, &vec![0.6; n * N_BANDS]);
        let at = |t: f64| (t * RATE as f64) as usize;
        assert!(l.voice[at(2.0)] > 0.7 && l.voice[at(3.4)] < 0.2, "{} {}", l.voice[at(2.0)], l.voice[at(3.4)]);
        assert!(l.breath[at(1.6)] > 0.2 && l.breath[at(3.4)] < -0.2, "{} {}", l.breath[at(1.6)], l.breath[at(3.4)]);
        let mean = l.breath.iter().sum::<f32>() / n as f32;
        assert!(mean.abs() < 0.12, "no brighter on average: {mean}");
        assert!(l.lean[at(2.0)].abs() < 0.15 && l.lean[at(5.0)] < -0.6 && l.lean[at(9.0)] > 0.6, "{} {} {}", l.lean[at(2.0)], l.lean[at(5.0)], l.lean[at(9.0)]);
        // the strongest note is the one played, on the spectrum's own axis (band_matrix's middles)
        let middles = crate::analysis::spectrum::band_matrix(4096).1;
        for (t, hz) in [(1.6, 220.0), (4.6, 330.0), (8.6, 440.0)] {
            let best = l.notes[at(t)].iter().max_by(|a, b| a[1].total_cmp(&b[1])).unwrap();
            let heard = middles[(best[0] * (N_BANDS - 1) as f32).round() as usize];
            assert!(best[1] > 0.3 && (heard / hz).log2().abs() < 0.08, "{t}: {hz} Hz heard at {heard:.0}, {best:?}");
        }
        assert!(l.notes[at(3.6)].iter().all(|t| t[1] == 0.0), "nothing sounds in the pause");
        // the bars of its band: the same on both sides, higher on the left, higher on the right
        for (t, hz, side) in [(2.0, 220.0, 0i32), (5.0, 330.0, -1), (9.0, 440.0, 1)] {
            let band = middles.iter().position(|m| *m >= hz).unwrap();
            let got = i32::from(sides[at(t) * N_BANDS + band]) - 128;
            assert!(if side == 0 { got.abs() <= 2 } else { got * side > 30 }, "{t}: {got}");
        }
        // half a megabyte a song, and the same again from it
        let kept = Lead::decode(&l.encode(), n).unwrap();
        assert!(l.breath.iter().zip(&kept.breath).all(|(a, b)| (a - b).abs() < 1e-3) && Lead::decode(&kept.encode(), n) == Some(kept));
        assert_eq!(Lead::decode(&l.encode(), n - 1), None);
    }

    /// The bar of a note that sounds is higher, its neighbours' a little lower, the bass' the same; nothing at 0, nothing without notes.
    #[test]
    fn notes_stand_out_of_the_spectrum() {
        let spec = vec![0.5f32; 3 * N_BANDS];
        let mut l = Lead { notes: vec![[[0.0; 4]; NOTES]; 3], ..Lead::default() };
        let plain = vec![128u8; 6 * N_BANDS]; // half full, the same on both sides
        assert_eq!((rows(&spec, Some((&l, 1.0)), None), rows(&spec, None, None)), (plain.clone(), plain.clone()));
        l.notes[1][2] = [60.0 / 127.0, 1.0, 0.0, 0.0];
        assert_eq!(rows(&spec, Some((&l, 0.0)), None), plain);
        let t = rows(&spec, Some((&l, 1.0)), None);
        let row = |i: usize| t[2 * i * N_BANDS..2 * (i + 1) * N_BANDS].iter().copied().step_by(2).collect::<Vec<u8>>();
        assert_eq!(row(0), &plain[..N_BANDS]);
        assert!(row(1)[60] > 140 && row(1)[80] < 128 && row(1)[80] > 105 && row(1)[..20].iter().all(|&v| v == 128), "{:?}", row(1));
        assert!(row(2)[60] > 128 && row(2)[60] <= row(1)[60], "it lets go slowly");
        // the sides beside it, when the stereo is on
        let mut sides = vec![128; 3 * N_BANDS];
        sides[N_BANDS + 5] = 168;
        let t = rows(&spec, Some((&l, 1.0)), Some(&sides));
        assert_eq!((t[2 * (N_BANDS + 5) + 1], t[2 * (N_BANDS + 6) + 1]), (168, 128));
    }
}
