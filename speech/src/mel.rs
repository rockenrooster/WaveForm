//! What Whisper reads: a song's log-mel spectrogram, 100 frames a second (faster-whisper's feature_extractor.py, numpy's
//! arithmetic with it).

use rayon::prelude::*;
use waveform_core::fft::{Rfft, cabs32, rfft32};
use waveform_core::np;

const N_FFT: usize = 400;
const HOP: usize = 160;
const BINS: usize = N_FFT / 2 + 1;
/// Samples a second of the sound it takes.
pub const RATE: usize = 16000;
/// Frames of the 30 s Whisper hears at a time.
pub const WINDOW: usize = 3000;

pub struct Mel {
    pub bands: usize,
    pub frames: usize,
    /// the bands one after the other
    data: Vec<f32>,
}

/// The mel filters, `bands` rows of BINS weights (librosa's slaney scale).
fn filters(bands: usize) -> Vec<f32> {
    const MAX_MEL: f64 = 45.245640471924965;
    let step = (6.4f64).ln() / 27.0; // of the logarithmic part, above 1000 Hz
    let (per_mel, bend) = (200.0 / 3.0, 1000.0 / (200.0 / 3.0));
    let hz = |m: f64| if m >= bend { 1000.0 * (step * (m - bend)).exp() } else { 0.0 + per_mel * m };
    let freqs: Vec<f64> = np::linspace(0.0, MAX_MEL, bands + 2).into_iter().map(hz).collect();
    let bins = np::rfftfreq(N_FFT, 1.0 / RATE as f64);
    let mut out = Vec::with_capacity(bands * BINS);
    for b in 0..bands {
        let (lo, mid, hi) = (freqs[b], freqs[b + 1], freqs[b + 2]);
        let even = 2.0 / (hi - lo); // about the same energy in every band
        out.extend(bins.iter().map(|f| {
            let (up, down) = (-(lo - f) / (mid - lo), (hi - f) / (hi - mid));
            (up.min(down).max(0.0) * even) as f32
        }));
    }
    out
}

/// The spectrogram of a sound at RATE.
pub fn mel(audio: &[f32], bands: usize) -> Mel {
    let half = N_FFT / 2;
    let mut padded = Vec::with_capacity(audio.len() + HOP + N_FFT);
    padded.extend(std::iter::repeat_n(0.0, half));
    padded.extend_from_slice(audio);
    padded.extend(std::iter::repeat_n(0.0, HOP + half));
    let last = padded.len() - half - 1; // the sound with 160 zeros after it, mirrored at both ends
    for k in 1..=half {
        padded[half - k] = padded[half + k];
        padded[last + k] = padded[last - k];
    }
    let window: Vec<f32> = np::hanning(N_FFT + 1)[..N_FFT].iter().map(|v| *v as f32).collect();
    let (weights, plan) = (filters(bands), Rfft::<f64>::new(N_FFT));
    let frames = (padded.len() - N_FFT) / HOP; // the last one is left out
    let columns: Vec<Vec<f32>> = (0..frames)
        .into_par_iter()
        .map_init(Vec::new, |scratch, i| {
            let x: Vec<f32> = padded[i * HOP..][..N_FFT].iter().zip(&window).map(|(a, w)| a * w).collect();
            let power: Vec<f32> = rfft32(&plan, &x, scratch).into_iter().map(|(re, im)| cabs32(re, im)).map(|m| m * m).collect();
            let band = |w: &[f32]| w.iter().zip(&power).fold(0f32, |sum, (w, p)| w.mul_add(*p, sum)); // OpenBLAS's order
            weights.chunks_exact(BINS).map(|w| band(w).max(1e-10).log10()).collect()
        })
        .collect();
    let floor = columns.iter().flatten().copied().fold(f32::NEG_INFINITY, f32::max) - 8.0;
    let mut data = vec![0f32; bands * frames];
    data.par_chunks_exact_mut(frames.max(1)).enumerate().for_each(|(b, row)| {
        for (o, column) in row.iter_mut().zip(&columns) {
            *o = (column[b].max(floor) + 4.0) / 4.0;
        }
    });
    Mel { bands, frames, data }
}

impl Mel {
    /// Frames a..b, filled up with zeros to WINDOW.
    pub fn window(&self, a: usize, b: usize) -> Vec<f32> {
        let b = b.min(self.frames).min(a + WINDOW);
        let mut out = vec![0f32; self.bands * WINDOW];
        for (to, from) in out.chunks_exact_mut(WINDOW).zip(self.data.chunks_exact(self.frames.max(1))) {
            to[..b - a].copy_from_slice(&from[a..b]);
        }
        out
    }

    /// The bands one after the other, for the parity check.
    pub fn data(&self) -> &[f32] {
        &self.data
    }
}
