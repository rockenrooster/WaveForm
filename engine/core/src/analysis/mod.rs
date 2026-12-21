//! The analysis (stviz/analyze.py): a song's samples -> what drives the pictures, at RATE ticks a second whatever the
//! video's frame rate. Ported step by step with numpy's own arithmetic (crate::np), so its decisions (the drops, the
//! drum hits, the beat) are Python's on every song.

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
