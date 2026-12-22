//! The analysis: a song's samples -> what drives the pictures.
//!
//! The song is analysed once, at RATE (60) ticks a second, whatever the video's frame rate: every quality preset, the editor's
//! timeline and every still read the same events (drops, sections, drum hits). A video's frames are projected from it
//! (project::project): row i describes the audio at t = i / fps, a continuous value read at that moment, a discrete event (a drum
//! hit, a drop, the end of a section) put on its nearest frame once (frame_of), and the envelopes built on those frames, so a
//! 30 fps draft never loses an impact on an odd frame.
//!
//! Because rendering is offline the analysis is allowed to look ahead. That is what makes the visuals feel "tight": impulses
//! peak on the exact frame of the hit, and `build` ramps up before a drop that a live visualizer could not know was coming.
//!
//! It was written in Python on numpy first (docs/RUST_PORT_PLAN.md) and is carried over with numpy's own arithmetic (crate::np):
//! a drop, a hit or a beat that hangs on a threshold is decided as it was when the owner checked the songs by ear. So where a
//! comment here says what numpy or Python does, that is what the numbers depend on.

pub mod beats;
pub mod curves;
pub mod drops;
pub mod hits;
pub mod lead;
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

/// How far the bass bars go toward the long window's reading: 0 as they were, 1 all the way. The bass end of the spectrum picture
/// (spectrum::bass_apart): one 85 ms window tells apart notes 12 Hz and more from each other: a third of the bands (30-235 Hz)
/// read 18 numbers between them, and the bass bars of every look rose and fell as one lump. The owner, shown both ends in two
/// looks (2026-12-21): "do an 'in between'".
pub const LOWS: f64 = 0.5;
/// The long window: the sound at this rate, and this many samples of it: a third of a second.
pub const LOW_RATE: usize = 1500;
pub const LOW_FFT: usize = 512;
/// Hz: under the first all of LOWS, from the second on nothing changes.
pub const LOW_TOP: (f64, f64) = (198.0, 300.0);

/// The mono mix `pcm.mean(1)` of interleaved stereo: (L + R) rounded to float32, halved.
pub fn mono(pcm: &[f32]) -> Vec<f32> {
    pcm.chunks_exact(2).map(|s| (0.0f32 + (s[0] + s[1])) / 2.0).collect()
}

/// The frame a moment t (seconds) is shown on at fps: the nearest one, and a moment halfway between two frames on the later one.
/// The one rule for every event (a drum hit, a drop, its ring, the end of a section) at every rate, and from the moment itself:
/// never through another rate's frames, never cut off. The 1e-6 of a frame keeps a halfway moment written in milliseconds
/// (50.025 s at 60 fps) from falling short by a float's last digit.
pub fn frame_of(t: f64, fps: usize) -> i64 {
    (t * fps as f64 + 0.5 + 1e-6).floor() as i64
}

/// The frame (at fps) of a moment that is a whole number q of 1/rate s: a drum hit's tick at FINE, a drop's or an onset's at
/// RATE, a time placed by hand in milliseconds (rate 1000). frame_of's rule in integers, so exactly: an event is put on a
/// video's frame once, from its own count, never through seconds or another rate's frames (docs/AUDIO_TIMING_REVIEW.md 2: a tie
/// divided in float32, or rounded to the millisecond first, went to the earlier frame).
pub fn frame_at(q: i64, rate: usize, fps: usize) -> i64 {
    (2 * q * fps as i64 + rate as i64).div_euclid(2 * rate as i64)
}

/// `frames_at` for one count.
pub fn frames_at(q: i64, rate: usize, fps: usize) -> i64 {
    frame_at(q, rate, fps)
}

/// A time placed by hand, in whole milliseconds (halves to even).
pub fn ms_of(t: f64) -> i64 {
    (t * 1000.0).round_ties_even() as i64
}

/// EXACT = lcm(RATE, 1000): a drop's start and end are kept as whole 1/EXACT s.
pub const EXACT: usize = 3000;

/// The deterministic 56 s test song, interleaved stereo float32: a kick every 0.5 s from 1.0 s, quiet 0-20 s, loud 20-40 s (the
/// "drop"), quiet 40-50 s, then 6 s of silence. Worked out in double.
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
