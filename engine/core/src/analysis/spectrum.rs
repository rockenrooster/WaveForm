//! The spectra: |STFT| as `analyze._stft` makes it (each frame times a float32 Hann window, numpy's rfft of it, which
//! runs in double and is rounded to complex64, and numpy's |z|: crate::fft, to the bit) and the band matrix
//! (`_band_matrix`).

use rayon::prelude::*;

use super::{HOP, LOW_FFT, LOW_RATE, LOW_TOP, LOWS, N_BANDS, SR};
use crate::fft::{Rfft, cabs32};
use crate::np;

/// Threads for one part of the analysis: at most `most`, and at most half the processors (a render may be running).
pub fn workers(most: usize) -> usize {
    let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    most.min(cpus / 2).max(1)
}

/// |STFT| of `x`, frame i centred on sample i * hop, [n, n_fft / 2 + 1] row-major float32. The signal is padded with
/// n_fft / 2 zeros before and n_fft + hop after (np.pad), each frame times the float32 Hann window.
pub fn stft(x: &[f32], n_fft: usize, hop: usize, n: usize) -> Vec<f32> {
    let bins = n_fft / 2 + 1;
    let win: Vec<f32> = np::hanning(n_fft).into_iter().map(|w| w as f32).collect();
    let plan = Rfft::<f64>::new(n_fft);
    let mut out = vec![0f32; n * bins];
    let pad = n_fft / 2;
    let pool = rayon::ThreadPoolBuilder::new().num_threads(workers(4)).build().expect("threads");
    pool.install(|| {
        out.par_chunks_mut(bins * 64).enumerate().for_each(|(chunk, rows)| {
            let mut buf = vec![0f64; n_fft];
            let mut scratch = vec![0f64; n_fft];
            for (r, row) in rows.chunks_exact_mut(bins).enumerate() {
                let i = chunk * 64 + r;
                let start = (i * hop) as isize - pad as isize;
                for (k, slot) in buf.iter_mut().enumerate() {
                    let j = start + k as isize;
                    let v = if j >= 0 && (j as usize) < x.len() { x[j as usize] } else { 0.0 };
                    *slot = f64::from(v * win[k]); // the float32 product, then numpy's double loop
                }
                plan.forward(&mut buf, &mut scratch);
                row[0] = cabs32(buf[0] as f32, 0.0);
                for k in 1..n_fft / 2 {
                    row[k] = cabs32(buf[2 * k - 1] as f32, buf[2 * k] as f32);
                }
                row[n_fft / 2] = cabs32(buf[n_fft - 1] as f32, 0.0);
            }
        });
    });
    out
}

/// The triangular log-spaced filterbank `_band_matrix(n_fft)`: ([N_BANDS, n_fft / 2 + 1] float32 row-major, the band
/// centres in Hz). Low bands are narrower than one FFT bin, so each triangle is widened to at least one bin each side.
pub fn band_matrix(n_fft: usize) -> (Vec<f32>, Vec<f64>) {
    band_matrix_range(n_fft, 30.0, 16000.0)
}

pub fn band_matrix_range(n_fft: usize, fmin: f64, fmax: f64) -> (Vec<f32>, Vec<f64>) {
    let freqs = np::rfftfreq(n_fft, 1.0 / SR as f64);
    let edges = np::geomspace(fmin, fmax, N_BANDS + 2);
    let df = freqs[1];
    let bins = freqs.len();
    let mut w = vec![0f32; N_BANDS * bins];
    for k in 0..N_BANDS {
        let c = edges[k + 1];
        let lo = edges[k].min(c - df);
        let hi = edges[k + 2].max(c + df);
        let row = &mut w[k * bins..(k + 1) * bins];
        for (slot, &f) in row.iter_mut().zip(&freqs) {
            let v = ((f - lo) / (c - lo)).min((hi - f) / (hi - c));
            *slot = v.max(0.0) as f32;
        }
        let total = np::sum(row);
        for slot in row.iter_mut() {
            *slot /= total;
        }
    }
    (w, edges[1..N_BANDS + 1].to_vec())
}

/// Each band's power, [frames, rows of w] float32: the frames' `bins` times each row of w. Worked out in double over the band's own
/// bins and rounded once (numpy's BLAS sums in float32, in an order that changes with the processor and its threads).
pub fn band_power(pw: &[f32], bins: usize, w: &[f32]) -> Vec<f32> {
    let bands = w.len() / bins;
    let spans: Vec<(usize, usize)> = w
        .chunks_exact(bins)
        .map(|row| {
            let a = row.iter().position(|&v| v != 0.0).unwrap_or(0);
            let b = row.iter().rposition(|&v| v != 0.0).map_or(a, |b| b + 1);
            (a, b)
        })
        .collect();
    let mut out = vec![0f32; pw.len() / bins * bands];
    out.par_chunks_mut(bands).zip(pw.par_chunks_exact(bins)).for_each(|(out, p)| {
        for ((slot, &(a, b)), row) in out.iter_mut().zip(&spans).zip(w.chunks_exact(bins)) {
            *slot = (a..b).map(|j| f64::from(p[j]) * f64::from(row[j])).sum::<f64>() as f32;
        }
    });
    out
}

/// A power in dB, float32.
fn decibels(power: f32) -> f32 {
    10.0f32 * log10_f32(power + 1e-12f32)
}

/// What the bands' levels are tilted by, dB: +3 an octave.
pub fn tilt(centres: &[f64]) -> Vec<f64> {
    centres.iter().map(|c| 3.0 * (c / 1000.0).log2()).collect()
}

/// The bands' levels in dB with their tilt, in double precision (the log in float32).
pub fn band_db(bands: &[f32], tilt: &[f64]) -> Vec<f64> {
    bands.chunks_exact(tilt.len()).flat_map(|row| row.iter().zip(tilt).map(|(p, t)| f64::from(decibels(*p)) + t)).collect()
}

/// |STFT|^2 of the bass alone, [n, LOW_FFT / 2 + 1], frame i centred on tick i as stft's are. The sound is taken down to LOW_RATE
/// first (a 321-tap low-pass, flat to 400 Hz), so the long window costs next to nothing.
pub fn low_spectrum(mono: &[f32], n: usize) -> Vec<f32> {
    let (step, half) = (SR / LOW_RATE, 160usize);
    let window = np::hanning(2 * half + 1);
    let sinc = |x: f64| {
        let y = std::f64::consts::PI * x;
        let y = if y == 0.0 { f64::EPSILON } else { y };
        y.sin() / y
    };
    let mut taps: Vec<f32> = (0..=2 * half).map(|i| (sinc((i as f64 - half as f64) * 0.8 / step as f64) * window[i]) as f32).collect();
    let total = np::sum(&taps);
    taps.iter_mut().for_each(|v| *v /= total);
    let at = |j: isize| usize::try_from(j).ok().and_then(|j| mono.get(j)).copied().unwrap_or(0.0);
    let low: Vec<f32> = (0..(mono.len() + step).div_ceil(step))
        .into_par_iter()
        .map(|r| {
            let first = (r * step) as isize - half as isize;
            taps.iter().enumerate().fold(0f32, |sum, (j, t)| sum + at(first + j as isize) * t)
        })
        .collect();
    stft(&low, LOW_FFT, HOP / step, n).into_iter().map(|m| m * m).collect()
}

/// The bass bands' levels, dB [ticks, bands under LOW_TOP], with its notes told apart. bands: every band's power as the 85 ms window
/// reads it; lows: low_spectrum. How loud the bass is stays that window's, so a kick comes when it always did; how it is shared out
/// among the bands goes LOWS of the way (in dB) to what the long window hears.
pub fn bass_apart(bands: &[f32], centres: &[f64], lows: &[f32]) -> Vec<f64> {
    let (top, bins) = (centres.iter().take_while(|c| **c < LOW_TOP.1).count(), LOW_FFT / 2 + 1);
    let wide = SR / LOW_RATE * LOW_FFT; // the same bins: 1500 / 512 = 48000 / 16384 Hz
    let (w, _) = band_matrix(wide);
    let w: Vec<f32> = w.chunks_exact(wide / 2 + 1).take(top).flat_map(|row| row[..bins].to_vec()).collect();
    let low = band_power(lows, bins, &w);
    let far: Vec<f64> = centres[..top].iter().map(|c| LOWS * ((LOW_TOP.1 / c).log2() / (LOW_TOP.1 / LOW_TOP.0).log2()).clamp(0.0, 1.0)).collect();
    let mut out = Vec::with_capacity(low.len());
    for (heard, now) in low.chunks_exact(top).zip(bands.chunks_exact(centres.len())) {
        let (all, now) = (np::sum(heard).max(1e-20f32), &now[..top]);
        let loud = np::sum(now);
        for k in 0..top {
            let (was, apart) = (decibels(now[k]), decibels(loud * (heard[k] / all)));
            out.push(f64::from(was) + far[k] * f64::from(apart - was));
        }
    }
    out
}

/// numpy's float32 log10: the C runtime's log10f, as Rust's own calls it (numpy has no SIMD log10 of its own on this
/// processor; measured: equal on 20000 values, where log10 in double and rounded differs on 26).
pub fn log10_f32(x: f32) -> f32 {
    x.log10()
}

/// `x[:, (freqs >= lo) & (freqs < hi)].mean(1)` of a [rows, bins] float32 array. A boolean mask on the columns gives
/// numpy a Fortran-ordered copy, so each row's sum runs left to right over its columns (its iterator steps the rows
/// innermost), not pairwise as a row of a C-ordered array would.
pub fn band_mean(x: &[f32], bins: usize, n_fft: usize, lo: f64, hi: f64) -> Vec<f32> {
    let freqs = np::rfftfreq(n_fft, 1.0 / SR as f64);
    let pick: Vec<usize> = (0..bins).filter(|&j| freqs[j] >= lo && freqs[j] < hi).collect();
    let count = pick.len() as f32;
    x.chunks_exact(bins)
        .map(|row| {
            let mut sum = 0.0f32;
            for &j in &pick {
                sum += row[j];
            }
            sum / count
        })
        .collect()
}

/// `level(lo, hi, rng)` of `_listened`: the mean power of the bins in [lo, hi) Hz in dB (float32), and that against its
/// own 98th percentile, `rng` dB of range, clipped to 0..1.
pub fn level(pw: &[f32], bins: usize, n_fft: usize, lo: f64, hi: f64, rng: f32) -> (Vec<f32>, Vec<f32>) {
    let d: Vec<f32> = band_mean(pw, bins, n_fft, lo, hi).into_iter().map(|m| 10.0f32 * log10_f32(m + 1e-12f32)).collect();
    let p = np::percentile(&d, 98.0);
    let raw = d.iter().map(|&v| ((v - p + rng) / rng).clamp(0.0, 1.0)).collect();
    (raw, d)
}
