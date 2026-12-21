//! The analysis (stviz/analyze.py): a song's samples -> what drives the pictures, at RATE ticks a second whatever the
//! video's frame rate. Ported step by step with numpy's own arithmetic (crate::np), so its decisions (the drops, the
//! drum hits, the beat) are Python's on every song.

pub mod beats;
pub mod curves;
pub mod drops;
pub mod hits;
pub mod listen;
pub mod project;
pub mod selftest;
pub mod spectrum;

/// The analysis' sample rate (ffmpeg resamples to this).
pub const SR: usize = 48000;
/// The analysis' own frames ("ticks") a second, whatever the video's.
pub const RATE: usize = 60;
pub const HOP: usize = SR / RATE;
/// Log-spaced spectrum bands, 30 Hz .. 16 kHz.
pub const N_BANDS: usize = 128;
/// Spectrum history rows handed to the shaders, one per tick (4.27 s).
pub const HIST: usize = 256;
/// Waveform points a frame (2048 samples decimated by two, about 43 ms).
pub const WAVE_N: usize = 1024;
/// The drum hits are read at this many frames a second, whatever the video's rate.
pub const FINE: usize = 240;
pub const FINE_HOP: usize = SR / FINE;

/// The mono mix `pcm.mean(1)` of interleaved stereo: (L + R) rounded to float32, halved.
pub fn mono(pcm: &[f32]) -> Vec<f32> {
    pcm.chunks_exact(2).map(|s| (0.0f32 + (s[0] + s[1])) / 2.0).collect()
}

/// `frame_of(t, fps)`: the frame a moment t (seconds) is shown on: the nearest, a moment halfway on the later one (and
/// 1e-6 of a frame so a halfway moment written in milliseconds does not fall short by a float's last digit).
pub fn frame_of(t: f64, fps: usize) -> i64 {
    (t * fps as f64 + 0.5 + 1e-6).floor() as i64
}

/// `frame_at(q, rate, fps)`: the frame (at fps) of a moment that is a whole number q of 1/rate s, frame_of's rule in
/// integers.
pub fn frame_at(q: i64, rate: usize, fps: usize) -> i64 {
    (2 * q * fps as i64 + rate as i64).div_euclid(2 * rate as i64)
}

/// `frames_at` for one count.
pub fn frames_at(q: i64, rate: usize, fps: usize) -> i64 {
    frame_at(q, rate, fps)
}

/// `ms_of(t)`: a time placed by hand, in whole milliseconds (Python's round: halves to even).
pub fn ms_of(t: f64) -> i64 {
    (t * 1000.0).round_ties_even() as i64
}

/// EXACT = lcm(RATE, 1000): a drop's start and end are kept as whole 1/EXACT s.
pub const EXACT: usize = 3000;

/// `synth_song()`: the deterministic 56 s test song, interleaved stereo float32: a kick every 0.5 s from 1.0 s, quiet
/// 0-20 s, loud 20-40 s (the "drop"), quiet 40-50 s, then 6 s of silence. As numpy works it out, in double.
pub fn synth_song() -> Vec<f32> {
    let n = 56 * SR;
    let t: Vec<f64> = (0..n).map(|i| i as f64 / SR as f64).collect();
    let mut x = vec![0f64; n];
    let w60 = 2.0 * std::f64::consts::PI * 60.0;
    let mut k = 1.0f64;
    let delta = (1.0f64 + 0.5) - 1.0;
    let count = ((50.0f64 - 1.0) / 0.5).ceil() as usize;
    for i in 0..count {
        if i > 0 {
            k = 1.0 + i as f64 * delta;
        }
        for (xv, &tv) in x.iter_mut().zip(&t) {
            if tv >= k && tv < k + 0.30 {
                *xv += (w60 * (tv - k)).sin() * (-(tv - k) / 0.04).exp();
            }
        }
    }
    let w440 = 2.0 * std::f64::consts::PI * 440.0;
    let mut out = Vec::with_capacity(2 * n);
    for (xv, &tv) in x.iter().zip(&t) {
        let gain = if (20.0..40.0).contains(&tv) { 1.0 } else { 0.12 };
        let v = if tv >= 50.0 { 0.0 } else { (xv + 0.3 * (w440 * tv).sin()) * gain };
        out.push(v as f32);
        out.push(v as f32);
    }
    out
}
