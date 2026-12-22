//! The analysis' curves (stviz/analyze.py): the envelope follower, gaussian smoothing, onsets, the drop finder's drum
//! hits, loudness, the drop finder's four curves, the energy curve's sections, and the impulses and counters projected
//! on a video's frames. Each in numpy's precision and order, step by step: a curve numpy keeps in float32 is float32
//! here, a sum runs in numpy's order (crate::np).

use super::SR;
use crate::np::{self, Mode};

/// `_env`'s coefficients: a = 1 - exp(-1 / (fps * attack)) (1 when attack <= 0), r the same of release.
pub fn env_coefs(fps: usize, attack: f64, release: f64) -> (f64, f64) {
    let a = if attack <= 0.0 { 1.0 } else { 1.0 - (-1.0 / (fps as f64 * attack)).exp() };
    (a, 1.0 - (-1.0 / (fps as f64 * release)).exp())
}

/// `_env_line` of a float32 curve: each step x[i] - y[i-1] worked in double and rounded to float32 (as an array("f")
/// slot rounds it), then y[i-1] + d * coef in double, rounded to float32.
pub fn env_f32(x: &[f32], attack: f64, release: f64, fps: usize) -> Vec<f32> {
    let (a, r) = env_coefs(fps, attack, release);
    let mut out = Vec::with_capacity(x.len());
    let Some(&first) = x.first() else { return out };
    out.push(first);
    let mut prev = first;
    for &v in &x[1..] {
        let d = f64::from((f64::from(v) - f64::from(prev)) as f32);
        let y = (f64::from(prev) + d * if d > 0.0 { a } else { r }) as f32;
        out.push(y);
        prev = y;
    }
    out
}

/// `_env_line` of a float64 curve.
pub fn env_f64(x: &[f64], attack: f64, release: f64, fps: usize) -> Vec<f64> {
    let (a, r) = env_coefs(fps, attack, release);
    let mut out = Vec::with_capacity(x.len());
    let Some(&first) = x.first() else { return out };
    out.push(first);
    let mut prev = first;
    for &v in &x[1..] {
        let d = v - prev;
        let y = prev + d * if d > 0.0 { a } else { r };
        out.push(y);
        prev = y;
    }
    out
}

/// `_env` of a [rows, cols] float64 array, row after row (the spectrum).
pub fn env_rows(x: &mut [f64], cols: usize, attack: f64, release: f64, fps: usize) {
    let (a, r) = env_coefs(fps, attack, release);
    let rows = x.len() / cols;
    for i in 1..rows {
        let (done, rest) = x.split_at_mut(i * cols);
        let prev = &done[(i - 1) * cols..];
        for (y, &p) in rest[..cols].iter_mut().zip(prev) {
            let d = *y - p;
            *y = p + d * if d > 0.0 { a } else { r };
        }
    }
}

/// `_gauss(x, sigma)`: zero-phase gaussian smoothing, edges reflected: the kernel exp(-0.5 ((k - r) / sigma)^2) over
/// its own sum, numpy's float64 convolution, rounded to float32.
pub fn gauss(x: &[f64], sigma: f64) -> Vec<f32> {
    let r = ((sigma * 3.0) as usize).max(1);
    let k: Vec<f64> = (-(r as i64)..=r as i64)
        .map(|j| {
            let x = j as f64 / sigma;
            (-0.5 * (x * x)).exp()
        })
        .collect();
    let total = np::sum(&k);
    let k: Vec<f64> = k.iter().map(|v| v / total).collect();
    np::convolve(&np::pad_reflect(x, r, r), &k, Mode::Valid).into_iter().map(|v| v as f32).collect()
}

pub fn gauss_f32(x: &[f32], sigma: f64) -> Vec<f32> {
    gauss(&x.iter().map(|&v| f64::from(v)).collect::<Vec<_>>(), sigma)
}

/// The frames where an onset curve peaks over its own surroundings, at least 0.1 s apart (`_peaks`, and `_onsets`'
/// own loop): over 1.4 times the mean of the second around it plus 8 % of its 99th percentile, and the largest within
/// 0.1 s either way.
pub fn peaks(o: &[f64], fps: usize) -> Vec<usize> {
    let n = o.len();
    let (w, g) = ((0.5 * fps as f64) as usize, ((0.10 * fps as f64) as usize).max(1));
    let c = np::cumsum0(o.iter().copied());
    let floor = 0.08 * np::percentile(o, 99.0);
    let mut out: Vec<usize> = Vec::new();
    for j in 0..n {
        let (a, b) = (j.saturating_sub(w), (j + w + 1).min(n));
        let thr = 1.4 * (c[b] - c[a]) / (b - a) as f64 + floor;
        if o[j] > thr {
            let top = o[j.saturating_sub(g)..(j + g + 1).min(n)].iter().copied().fold(f64::NEG_INFINITY, f64::max);
            if o[j] >= top && out.last().is_none_or(|&p| j - p >= g) {
                out.push(j);
            }
        }
    }
    out
}

/// A spectral flux of the bins in [lo, hi) Hz (`_onsets`, `_drums`): the rise of log(1 + 100 |X| / scale) per bin,
/// float32, its positive part summed over the bins left to right (the bins are a Fortran-ordered copy in numpy), with
/// the first frame 0. `mean`: divided by the number of bins (float32).
fn flux(mag: &[f32], bins: usize, n_fft: usize, lo: f64, hi: f64, scale: f32, mean: bool) -> Vec<f64> {
    let freqs = np::rfftfreq(n_fft, 1.0 / SR as f64);
    let pick: Vec<usize> = (0..bins).filter(|&j| freqs[j] >= lo && freqs[j] < hi).collect();
    let k = 100.0f32 / scale;
    let rows = mag.len() / bins;
    let log: Vec<f32> = (0..rows).flat_map(|i| pick.iter().map(move |&j| (mag[i * bins + j] * k).ln_1p())).collect();
    let m = pick.len();
    let mut o = Vec::with_capacity(rows);
    o.push(0.0);
    for i in 1..rows {
        let mut s = 0.0f32;
        for j in 0..m {
            let d = log[i * m + j] - log[(i - 1) * m + j];
            s += if d > 0.0 { d } else { 0.0 };
        }
        o.push(f64::from(if mean { s / m as f32 } else { s }));
    }
    o
}

/// `_onsets(mag, freqs, lo, hi, fps, scale)`: (the peaks' frames, their strengths 0.3..1 as float32, the curve over its
/// 99th percentile as float32).
pub fn onsets(mag: &[f32], bins: usize, n_fft: usize, lo: f64, hi: f64, fps: usize, scale: f32) -> (Vec<i64>, Vec<f32>, Vec<f32>) {
    let o = flux(mag, bins, n_fft, lo, hi, scale, false);
    let pk = peaks(&o, fps);
    let amp: Vec<f32> = if pk.is_empty() {
        Vec::new()
    } else {
        let at: Vec<f64> = pk.iter().map(|&j| o[j]).collect();
        let p = np::percentile(&at, 90.0) + 1e-9;
        at.iter().map(|&v| (v / p).clamp(0.0, 1.0).powf(1.5) as f32).collect()
    };
    let p99 = np::percentile(&o, 99.0) + 1e-9;
    let curve = o.iter().map(|&v| (v / p99) as f32).collect();
    (pk.into_iter().map(|j| j as i64).collect(), amp, curve)
}

/// Drum hits as the drop finder reads them -> rows of (frame, strength, punch, kick), in time order: what the beat grid is laid
/// on and what a drop's start is pinned to (drops::drops_from, whose rules were tuned on these numbers). The picture's kicks come
/// from hits::hits, a later and steadier reading of the same drums; this one stays as it is so that no confirmed drop moves.
///
/// A hit is a peak of the low band's onset curve (the kick drum, 30-150 Hz) or of the broadband one (snare, clap: the mid and the
/// high band rising together). The low band alone under-rates half the hard hits of a drop: a snare has little down there, and a
/// kick over a held bass note rises less than the same kick in a gap. (Nova Horizon's drop has a clap every 0.83 s, all as loud as
/// each other to the ear; in the low band they measure 0.9, 0.9, 0.7, 0.7, 0.6, 0.6.)
///
/// - strength: the hit against the song's own hard hits, 0..1.5 (the 90th percentile of its detector's peaks is 1); the larger
///   of the two when both detectors fire.
/// - punch: 0..1 in absolute terms, how sharp the transient is: the low band's jump in dB across the hit, or the broadband flux.
///   A soft bass swell has no punch however regular it is.
/// - kick: the low band's share of it, on the same scale as strength; 0 for a hit that is all snare or clap. A drop starts on a
///   kick.
///
/// Two hits less than 0.12 s apart are one hit, the stronger.
pub fn drums(mag: &[f32], bins: usize, n_fft: usize, fps: usize, scale: f32) -> Vec<[f32; 4]> {
    let low = flux(mag, bins, n_fft, 30.0, 150.0, scale, true);
    let (a, b) = (flux(mag, bins, n_fft, 200.0, 2000.0, scale, true), flux(mag, bins, n_fft, 2000.0, 10000.0, scale, true));
    let snare: Vec<f64> = a.iter().zip(&b).map(|(x, y)| (x * y).sqrt()).collect();
    let low_power: Vec<f32> = {
        let sq: Vec<f32> = mag.iter().map(|m| m * m).collect();
        crate::analysis::spectrum::band_mean(&sq, bins, n_fft, 30.0, 150.0)
    };
    let db: Vec<f32> = low_power.iter().map(|&m| 10.0f32 * (m + 1e-12f32).log10()).collect();
    let n = low.len();
    let mut ev: Vec<(usize, f64, f64, f64)> = Vec::new();
    for (o, kind) in [(&low, 0), (&snare, 1)] {
        let pk = peaks(o, fps);
        if pk.is_empty() {
            continue;
        }
        let at: Vec<f64> = pk.iter().map(|&j| o[j]).collect();
        let p90 = np::percentile(&at, 90.0);
        let floor = if kind == 0 { 0.70 } else { 0.45 };
        let reference = if floor > p90 { floor } else { p90 };
        for &j in &pk {
            let punch = if kind == 0 {
                let top = db[j..(j + 4).min(n)].iter().copied().fold(f32::NEG_INFINITY, f32::max);
                let below = db[j.saturating_sub(4)..j.saturating_sub(1).max(1)].iter().copied().fold(f32::INFINITY, f32::min);
                f64::from(((top - below - 4.0f32) / 8.0f32).clamp(0.0, 1.0))
            } else {
                ((o[j] - 0.30) / 0.35).clamp(0.0, 1.0)
            };
            let s = (o[j] / reference).min(1.5);
            ev.push((j, s, punch, if kind == 0 { s } else { 0.0 }));
        }
    }
    ev.sort_by(|x, y| x.partial_cmp(y).expect("no NaN in the drum hits"));
    let gap = (0.12 * fps as f64).round_ties_even() as usize;
    let near_gap = ((0.05 * fps as f64).round_ties_even() as usize).max(1);
    let mut out: Vec<(usize, f64, f64, f64)> = Vec::new();
    for (j, s, pu, lo) in ev {
        match out.last_mut() {
            Some(last) if j - last.0 < gap => {
                let (k, s0, p0, l0) = *last;
                let near = j - k <= near_gap;
                *last = (if near || s0 >= s { k } else { j }, s0.max(s), p0.max(pu), l0.max(lo));
            }
            _ => out.push((j, s, pu, lo)),
        }
    }
    out.into_iter().map(|(j, s, pu, lo)| [j as f32, s as f32, pu as f32, lo as f32]).collect()
}

/// `_aweight`: A-weighting as a power factor.
pub fn aweight(freqs: &[f64]) -> Vec<f64> {
    let (c2, a2, b2, d2) = (12194.0f64 * 12194.0, 20.6f64 * 20.6, 107.7f64 * 107.7, 737.9f64 * 737.9);
    freqs
        .iter()
        .map(|&f| {
            let f2 = f.max(1.0) * f.max(1.0);
            let ra = (c2 * f2 * f2) / ((f2 + a2) * ((f2 + b2) * (f2 + d2)).sqrt() * (f2 + c2));
            ra * ra
        })
        .collect()
}

/// `(pw * _aweight(freqs)).sum(1)`: the A-weighted power of each frame (float64, each row's sum pairwise).
fn weighted_power(pw: &[f32], bins: usize, n_fft: usize) -> Vec<f64> {
    let wt = aweight(&np::rfftfreq(n_fft, 1.0 / SR as f64));
    let mut row = vec![0f64; bins];
    pw.chunks_exact(bins)
        .map(|r| {
            for ((slot, &p), &w) in row.iter_mut().zip(r).zip(&wt) {
                *slot = f64::from(p) * w;
            }
            np::sum(&row)
        })
        .collect()
}

/// How loud the song sounds now against its own average, as an amplitude ratio: 1 at the song's average loudness, 0.5 six
/// decibels under it, 1.4 three over. A-weighted, a power mean over 0.3 s, then up fast (0.05 s) and down slowly (0.4 s). The
/// average is over the frames that are not near-silence. For visuals that should be as big as the music is loud ("normalized
/// around the actual volume or average volume").
pub fn loudness(pw: &[f32], bins: usize, n_fft: usize, fps: usize) -> Vec<f32> {
    let pl: Vec<f64> = weighted_power(pw, bins, n_fft).into_iter().map(|v| v + 1e-12).collect();
    let k = ((0.3 * fps as f64) as usize).max(1);
    let box_: Vec<f64> = vec![1.0 / k as f64; k];
    let db: Vec<f64> = np::convolve(&pl, &box_, Mode::Same).into_iter().map(|v| 10.0 * (v + 1e-12).log10()).collect();
    let line = np::percentile(&db, 98.0) - 40.0;
    let audible: Vec<f64> = db.iter().filter(|&&d| d > line).map(|&d| 10f64.powf(d / 10.0)).collect();
    let avg = 10.0 * (np::mean_f64(&audible) + 1e-12).log10();
    let ratio: Vec<f32> = db.iter().map(|&d| 10f64.powf((d - avg) / 20.0).clamp(0.0, 2.0) as f32).collect();
    env_f32(&ratio, 0.05, 0.4, fps)
}

/// `_drop_curves`: (loudness, A-weighted, float64; the bass 45-160 Hz, sub-bass 30-70 Hz and highs 5-16 kHz, float32),
/// dB a frame.
pub fn drop_curves(pw: &[f32], bins: usize, n_fft: usize) -> (Vec<f64>, Vec<f32>, Vec<f32>, Vec<f32>) {
    let pl = weighted_power(pw, bins, n_fft).into_iter().map(|v| 10.0 * (v + 1e-12).log10()).collect();
    let band =
        |lo, hi| -> Vec<f32> { crate::analysis::spectrum::band_mean(pw, bins, n_fft, lo, hi).into_iter().map(|m| 10.0f32 * (m + 1e-12f32).log10()).collect() };
    (pl, band(45.0, 160.0), band(30.0, 70.0), band(5000.0, 16000.0))
}

/// The song cut at its intensity steps, the top tier of the parts its loud sections: (start, end) in frames, each at least 8 s.
///
/// e_*: intensity, about 0..1 (fast: 0.1 s of smoothing, slow: 1 s). Songs here are loud most of the time, so "loud" is not
/// enough: a loud section is a part within 0.15 of the song's most intense part. A verse with bass under it stays out; the
/// section after it does not.
pub fn find_drops(e_fast: &[f64], e_slow: &[f64], fps: usize, n: usize) -> Vec<(usize, usize)> {
    let w = 4 * fps;
    let c = np::cumsum0(e_slow.iter().copied());
    let mean = |a: i64, b: i64| -> f64 {
        let (a, b) = (a.clamp(0, n as i64) as usize, b.clamp(0, n as i64) as usize);
        (c[b] - c[a]) / (b.saturating_sub(a)).max(1) as f64
    };
    let jump: Vec<f64> = (0..n as i64).map(|i| mean(i, i + w as i64) - mean(i - w as i64, i)).collect();
    let f = (0.25 * fps as f64) as usize;
    let cf = np::cumsum0(e_fast.iter().copied());
    let fine: Vec<f64> = (0..n)
        .map(|i| {
            let (hi, lo) = ((i + f).min(n), i.saturating_sub(f));
            (cf[hi] - 2.0 * cf[i] + cf[lo]) / f as f64
        })
        .collect();
    let (nb, r) = (2 * fps, (0.75 * fps as f64) as usize);
    let mut cuts = vec![0usize];
    for j in 0..n {
        if jump[j].abs() <= 0.15 {
            continue;
        }
        let (lo, hi) = (j.saturating_sub(nb), (j + nb + 1).min(n));
        let top = jump[lo..hi].iter().map(|v| v.abs()).fold(f64::NEG_INFINITY, f64::max);
        if jump[j].abs() < top {
            continue;
        }
        let sign = if jump[j] > 0.0 {
            1.0
        } else if jump[j] < 0.0 {
            -1.0
        } else {
            0.0
        };
        let from = j.saturating_sub(r);
        let wv: Vec<f64> = fine[from..(j + r + 1).min(n)].iter().map(|v| v * sign).collect();
        let s = from + np::argmax(&wv);
        if s as i64 - *cuts.last().unwrap() as i64 > fps as i64 {
            cuts.push(s);
        }
    }
    cuts.push(n);
    let segs: Vec<(usize, usize, f64)> = cuts.windows(2).map(|p| (p[0], p[1], np::mean_f64(&e_slow[p[0]..p[1]]))).collect();
    let top = segs.iter().map(|s| s.2).fold(f64::NEG_INFINITY, f64::max);
    let mut drops: Vec<(usize, usize)> = Vec::new();
    for (k, &(a, b, m)) in segs.iter().enumerate() {
        if k == 0 || m < (top - 0.15).max(0.6) {
            continue;
        }
        match drops.last_mut() {
            Some(last) if (a as i64 - last.1 as i64) < 3 * fps as i64 => last.1 = b,
            _ => drops.push((a, b)),
        }
    }
    drops.into_iter().filter(|(a, b)| b - a >= 8 * fps).collect()
}

/// `_impulse(n, peaks, amp, fps, tau)`: an instant rise to each onset's strength (the stronger of two on one frame),
/// falling by exp(-1 / (fps tau)) a frame, worked in double, kept as float32.
pub fn impulse(n: usize, peaks: &[usize], amp: &[f32], fps: usize, tau: f64) -> Vec<f32> {
    let mut imp = vec![0f32; n];
    for (&p, &a) in peaks.iter().zip(amp) {
        if a > imp[p] {
            imp[p] = a;
        }
    }
    let k = (-1.0 / (fps as f64 * tau)).exp();
    let mut v = 0.0f64;
    imp.iter()
        .map(|&x| {
            let d = v * k;
            v = if f64::from(x) > d { f64::from(x) } else { d };
            v as f32
        })
        .collect()
}

/// `_acc(n, peaks, amp, fps, ease)`: an onset counter that eases up by each onset's strength over `ease` seconds.
pub fn acc(n: usize, peaks: &[usize], amp: &[f32], fps: usize, ease: f64) -> Vec<f32> {
    let m = ((ease * fps as f64) as usize).max(1);
    let ramp = np::linspace(0.0, 1.0, m + 1);
    let curve: Vec<f64> = ramp.iter().map(|&r| r * r * (3.0 - 2.0 * r)).collect();
    let step: Vec<f64> = curve.windows(2).map(|w| w[1] - w[0]).collect();
    let mut inc = vec![0f32; n + m];
    for (&p, &a) in peaks.iter().zip(amp) {
        for (k, &s) in step.iter().enumerate() {
            if p + k < inc.len() {
                inc[p + k] = (f64::from(inc[p + k]) + s * f64::from(a)) as f32;
            }
        }
    }
    np::cumsum(&inc[..n])
}

/// `_sample(x, fps, n)`: a curve at RATE read at the moments of a video's n frames (linear between two ticks).
pub fn sample(x: &[f32], fps: usize, n: usize) -> Vec<f32> {
    if fps == super::RATE {
        return x[..n.min(x.len())].to_vec();
    }
    let last = (x.len() - 1) as f64;
    let pos: Vec<f64> = (0..n).map(|i| (i as f64 * (super::RATE as f64 / fps as f64)).min(last)).collect();
    let xp: Vec<f64> = (0..x.len()).map(|i| i as f64).collect();
    let fp: Vec<f64> = x.iter().map(|&v| f64::from(v)).collect();
    np::interp(&pos, &xp, &fp).into_iter().map(|v| v as f32).collect()
}
