//! The spectra: |STFT| as `analyze._stft` makes it (each frame times a float32 Hann window, numpy's rfft of it, which
//! runs in double and is rounded to complex64, and numpy's |z|: crate::fft, to the bit) and the band matrix
//! (`_band_matrix`).

use rayon::prelude::*;

use super::{N_BANDS, SR};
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

/// `10 * np.log10(pw @ W.T + 1e-12) + 3.0 * np.log2(centres / 1000.0)`: the band levels in dB with a +3 dB/oct tilt,
/// [n, N_BANDS] in double precision (a float32 product and log, the tilt added in double). The product is worked out
/// in double over each band's own bins and rounded once (numpy's BLAS sums in float32 in its own order).
pub fn band_db(pw: &[f32], bins: usize, w: &[f32], centres: &[f64]) -> Vec<f64> {
    let n = pw.len() / bins;
    let spans: Vec<(usize, usize)> = (0..N_BANDS)
        .map(|k| {
            let row = &w[k * bins..(k + 1) * bins];
            let a = row.iter().position(|&v| v != 0.0).unwrap_or(0);
            let b = row.iter().rposition(|&v| v != 0.0).map_or(a, |b| b + 1);
            (a, b)
        })
        .collect();
    let tilt: Vec<f64> = centres.iter().map(|c| 3.0 * (c / 1000.0).log2()).collect();
    let mut db = vec![0f64; n * N_BANDS];
    db.par_chunks_mut(N_BANDS).enumerate().for_each(|(i, out)| {
        let p = &pw[i * bins..(i + 1) * bins];
        for k in 0..N_BANDS {
            let (a, b) = spans[k];
            let wk = &w[k * bins..(k + 1) * bins];
            let m = (a..b).map(|j| f64::from(p[j]) * f64::from(wk[j])).sum::<f64>() as f32;
            out[k] = f64::from(10.0f32 * log10_f32(m + 1e-12f32)) + tilt[k];
        }
    });
    db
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
