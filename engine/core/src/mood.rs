//! How a song feels, so the look picker can give it a scene that fits (looks::Picker::choose). Two numbers, both 0..1 and relative to the
//! channel's own catalogue:
//!
//! - energy, calm .. intense: kicks and hits per second, how much of the song is drops, loudness (the analysis' energy curve).
//! - brightness, dark .. bright: how light the album cover is, and the tone of the mix (where its spectrum's centre of weight sits).
//!
//! Each scene has the same two numbers in its meta ("mood"); the picker looks for the nearest one.

use rayon::prelude::*;
use serde_json::{Value, json};

use crate::analysis::project::{Features, project};
use crate::analysis::{RATE, SR, mono};
use crate::fft::{Rfft, cabs64, rfft};
use crate::rng::Pcg64;
use crate::{np, py};

/// Mean and spread of each measure over the 38 songs of December 2026. New songs are placed against this yardstick, so "calm" keeps
/// meaning the same thing as the catalogue grows. Measured from a 60 fps analysis, the upload rate: onset detection finds more kicks at
/// 60 than at 30, so a 30 fps draft would read calmer.
const REF: [(&str, f64, f64); 6] =
    [("kick", 2.286, 0.471), ("hit", 1.855, 0.301), ("drops", 0.415, 0.117), ("energy", 0.623, 0.067), ("tone", 625.0, 85.0), ("cover", 0.396, 0.156)];
/// The spread of place()'s two weighted sums over the same songs.
const SPREAD: (f64, f64) = (0.647, 0.687);

unsafe extern "C" {
    /// The C runtime's, as Python's math.erf calls it.
    safe fn erf(x: f64) -> f64;
}

/// The raw measures behind place(), kept in the sidecar so the yardstick can be re-tuned later.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Measure {
    pub kick: f64,
    pub hit: f64,
    pub drops: f64,
    pub energy: f64,
    pub tone: f64,
    pub cover: f64,
}

impl Measure {
    pub fn json(&self) -> Value {
        json!({"kick": self.kick, "hit": self.hit, "drops": self.drops, "energy": self.energy, "tone": self.tone, "cover": self.cover})
    }

    fn get(&self, key: &str) -> f64 {
        match key {
            "kick" => self.kick,
            "hit" => self.hit,
            "drops" => self.drops,
            "energy" => self.energy,
            "tone" => self.tone,
            _ => self.cover,
        }
    }
}

/// Peaks above 0.3 per second, counted at 30 frames per second whatever the render rate: REF was measured that way, and at
/// 60 fps one hit's envelope can show two peaks.
fn per_second(x: &[f32], fps: usize) -> f64 {
    let k = ((fps as f64 / 30.0).round_ties_even() as usize).max(1);
    let x: Vec<f32> = x.chunks_exact(k).map(|c| c.iter().copied().fold(f32::NEG_INFINITY, f32::max)).collect();
    let peaks = x.windows(3).filter(|w| w[1] > 0.3 && w[1] >= w[0] && w[1] > w[2]).count();
    peaks as f64 / ((x.len() * k) as f64 / fps as f64)
}

/// Spectral centroid (Hz) of the long-term average spectrum, from 300 windows of the song.
fn tone(pcm: &[f32]) -> f64 {
    const N: usize = 8192;
    let mono = mono(pcm);
    let lo = SR as i64 * 5;
    let hi = (lo + 1).max(mono.len() as i64 - N as i64 - lo);
    let win = np::hanning(N);
    let starts = Pcg64::new(0).integers_i64(lo, hi, 300);
    let plan = Rfft::<f64>::new(N);
    let powers: Vec<Vec<f64>> = starts
        .par_iter()
        .map(|&s| {
            let x: Vec<f64> = (0..N).map(|i| mono.get(s as usize + i).map_or(0.0, |&v| f64::from(v) * win[i])).collect();
            let power = |(re, im): (f64, f64)| {
                let m = cabs64(re, im);
                m * m
            };
            rfft(&plan, &x, &mut Vec::new()).into_iter().map(power).collect()
        })
        .collect();
    let mut mean = vec![0.0; N / 2 + 1];
    for p in &powers {
        for (m, v) in mean.iter_mut().zip(p) {
            *m += v;
        }
    }
    let band: Vec<(f64, f64)> =
        np::rfftfreq(N, 1.0 / SR as f64).into_iter().zip(mean.iter().map(|m| m / 300.0)).filter(|(f, _)| *f > 20.0 && *f < 16000.0).collect();
    let weighted: Vec<f64> = band.iter().map(|(f, p)| f * p).collect();
    let power: Vec<f64> = band.iter().map(|b| b.1).collect();
    np::sum(&weighted) / np::sum(&power).max(1e-12)
}

/// Measured on the analysis' own 60 frames a second whatever the video's: a draft's song has the mood its upload has.
/// cover: how light the song's cover is (image::cover::lightness).
pub fn measure(f: &Features, cover: f64) -> Measure {
    let at60 = (f.fps != RATE).then(|| project(&f.heard, &f.part, RATE));
    let f = at60.as_ref().unwrap_or(f);
    Measure {
        kick: per_second(f.get("kick"), f.fps),
        hit: per_second(f.get("hit"), f.fps),
        drops: py::sum(f.drops.iter().map(|(a, b)| b - a)) / f.duration,
        energy: f64::from(np::mean_f32(f.get("energy"))),
        tone: tone(&f.heard.pcm),
        cover,
    }
}

/// (energy, brightness), each 0..1: 0.5 is the catalogue's middle.
pub fn place(m: &Measure) -> (f64, f64) {
    let z = |key: &str| {
        let (_, mean, spread) = REF.into_iter().find(|r| r.0 == key).unwrap();
        (m.get(key) - mean) / spread
    };
    let e = 0.35 * z("kick") + 0.2 * z("hit") + 0.25 * z("drops") + 0.2 * z("energy");
    let b = 0.6 * z("cover") + 0.4 * z("tone");
    let cdf = |x: f64| 0.5 * (1.0 + erf(x / 2.0f64.sqrt()));
    (py::round_to(cdf(e / SPREAD.0), 3), py::round_to(cdf(b / SPREAD.1), 3))
}
