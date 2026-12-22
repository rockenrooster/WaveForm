//! How a song feels, so the look picker can give it a scene that fits (looks::Picker::choose). Two numbers, both 0..1 and relative to the
//! library it is in (Scale):
//!
//! - energy, calm .. intense: kicks and hits per second, how much of the song is drops, loudness (the analysis' energy curve).
//! - brightness, dark .. bright: how light the album cover is, and the tone of the mix (where its spectrum's centre of weight sits).
//!
//! Each scene has the same two numbers in its meta ("mood"); the picker looks for the nearest one.

use std::path::{Path, PathBuf};

use rayon::prelude::*;
use serde_json::{Map, Value, json};

use crate::analysis::project::{Features, project};
use crate::analysis::{RATE, SR, mono};
use crate::fft::{Rfft, cabs64, rfft};
use crate::rng::Pcg64;
use crate::{config, np, py};

/// Mean and spread of each measure over the 38 songs of December 2026: the scale of a library that is like them (Scale). Measured from a 60 fps analysis, the upload rate: onset detection finds more kicks at
/// 60 than at 30, so a 30 fps draft would read calmer.
const REF: [(&str, f64, f64); 6] =
    [("kick", 2.286, 0.471), ("hit", 1.855, 0.301), ("drops", 0.415, 0.117), ("energy", 0.623, 0.067), ("tone", 625.0, 85.0), ("cover", 0.396, 0.156)];
/// The spread of place()'s two weighted sums over the same songs.
const SPREAD: (f64, f64) = (0.647, 0.687);
/// How many songs REF counts for in a library's own scale: a few songs say little about a library.
const PRIOR: f64 = 4.0;
/// A library whose songs are all alike does not get their small differences blown up to calm and intense: at least this much of REF's
/// spread.
const NARROWEST: f64 = 0.6;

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

    fn read(v: &Value) -> Option<Measure> {
        let of = |k: &str| v[k].as_f64().filter(|x| x.is_finite());
        Some(Measure { kick: of("kick")?, hit: of("hit")?, drops: of("drops")?, energy: of("energy")?, tone: of("tone")?, cover: of("cover")? })
    }

    /// In REF's order.
    fn all(&self) -> [f64; 6] {
        [self.kick, self.hit, self.drops, self.energy, self.tone, self.cover]
    }
}

/// What a song is placed against: the mean and spread of each measure over a library, and the spread of place()'s two sums.
///
/// "Calm" and "intense" are words about a library. On the scale of the 38 songs WaveForm was made with (Default), a shelf of bright pop, of
/// piano or of ambient lies at one end: every song the calmest or the most intense there is, and all of them with the same few looks. So a
/// library that is clearly not like those songs gets a scale of its own, as its songs are measured (Book). One that is like them keeps
/// theirs: with a few songs measured, its own would only be noise, and each change moves every song's looks a little.
#[derive(Clone, Debug, PartialEq)]
pub struct Scale {
    /// how many songs it was made from; 0: the 38 songs
    pub songs: usize,
    of: [(f64, f64); 6],
    sums: (f64, f64),
}

impl Default for Scale {
    fn default() -> Scale {
        Scale { songs: 0, of: REF.map(|r| (r.1, r.2)), sums: SPREAD }
    }
}

/// To five significant digits: as it is written and read again.
fn short(x: f64) -> f64 {
    format!("{x:.4e}").parse().unwrap_or(x)
}

impl Scale {
    /// The library's own, from its songs measured so far. REF counts for PRIOR songs more, and how far the two lie apart counts as spread:
    /// after one song that is far out on REF, the next one like it is well up the scale, not off its end.
    pub fn of(songs: &[Measure]) -> Scale {
        let n = songs.len() as f64;
        if songs.is_empty() {
            return Scale::default();
        }
        let mut of = [(0.0, 0.0); 6];
        for (k, (_, mean, sd)) in REF.into_iter().enumerate() {
            let x: Vec<f64> = songs.iter().map(|m| m.all()[k]).collect();
            let middle = (PRIOR * mean + x.iter().sum::<f64>()) / (PRIOR + n);
            let far = |x: f64| (x - middle) * (x - middle);
            let var = (PRIOR * (sd * sd + far(mean)) + x.iter().map(|x| far(*x)).sum::<f64>()) / (PRIOR + n);
            of[k] = (short(middle), short(var.sqrt().max(NARROWEST * sd)));
        }
        let half = Scale { songs: songs.len(), of, sums: (1.0, 1.0) };
        let sums: Vec<(f64, f64)> = songs.iter().map(|m| half.sums_of(m)).collect();
        let spread = |of: &dyn Fn(&(f64, f64)) -> f64, usual: f64| {
            let var = (PRIOR * usual * usual + sums.iter().map(|s| of(s) * of(s)).sum::<f64>()) / (PRIOR + n);
            short(var.sqrt().max(NARROWEST * usual))
        };
        Scale { sums: (spread(&|s| s.0, SPREAD.0), spread(&|s| s.1, SPREAD.1)), ..half }
    }

    /// The weighted sums of a song's measures, (energy, brightness).
    fn sums_of(&self, m: &Measure) -> (f64, f64) {
        let (x, of) = (m.all(), &self.of);
        let [kick, hit, drops, energy, tone, cover] = std::array::from_fn(|k| (x[k] - of[k].0) / of[k].1);
        (0.35 * kick + 0.2 * hit + 0.25 * drops + 0.2 * energy, 0.6 * cover + 0.4 * tone)
    }

    /// Whether these songs are clearly not what it was made from: the mean of one of its measures lies further from its own than chance puts
    /// it (four standard errors), or their spread does.
    fn is_wrong_for(&self, songs: &[Measure]) -> bool {
        let n = songs.len() as f64;
        (0..6).any(|k| {
            let x: Vec<f64> = songs.iter().map(|m| (m.all()[k] - self.of[k].0) / self.of[k].1).collect();
            let mean = x.iter().sum::<f64>() / n;
            let sd = (x.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n).sqrt().max(NARROWEST * REF[k].2 / self.of[k].1);
            mean.abs() > 4.0 / n.sqrt() || (n >= 12.0 && sd.ln().abs() > 4.0 / (2.0 * n).sqrt())
        })
    }

    /// For the app, which hands it back with the pictures and videos it asks for: a picture and its video are made on one scale.
    pub fn json(&self) -> Value {
        json!({"songs": self.songs, "of": self.of.map(|(m, s)| [m, s]), "sums": [self.sums.0, self.sums.1]})
    }

    pub fn read(v: &Value) -> Option<Scale> {
        let pair = |v: &Value| Some((v[0].as_f64()?, v[1].as_f64().filter(|s| *s > 0.0)?));
        let of: Vec<(f64, f64)> = v["of"].as_array()?.iter().map(pair).collect::<Option<_>>()?;
        Some(Scale { songs: v["songs"].as_u64()? as usize, of: of.try_into().ok()?, sums: pair(&v["sums"]).filter(|s| s.0 > 0.0)? })
    }
}

/// What the songs of a library measured so far, and the scale in force, kept in .cache\moods.json. Without the file (an emptied cache) it all
/// starts again: nothing is lost that cannot be measured.
pub struct Book {
    path: PathBuf,
}

impl Book {
    pub fn new(root: &Path) -> Book {
        Book { path: root.join(".cache").join("moods.json") }
    }

    fn key(song: &Path) -> String {
        song.to_string_lossy().to_lowercase()
    }

    fn read(&self) -> Map<String, Value> {
        std::fs::read(&self.path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    fn write(&self, book: Map<String, Value>) {
        let _ = config::write_atomic(&self.path, py::dumps(&Value::Object(book), None, true).as_bytes()); // not writable: measured again next time
    }

    /// What note() kept of a song.
    pub fn measured(&self, song: &Path) -> Option<Measure> {
        Measure::read(self.read().get("songs")?.get(Self::key(song))?)
    }

    /// Keeps a song's measures.
    pub fn note(&self, song: &Path, m: &Measure) {
        let (mut book, key, new) = (self.read(), Self::key(song), m.json());
        if book.get("songs").and_then(|s| s.get(&key)) == Some(&new) {
            return;
        }
        match book.get_mut("songs") {
            Some(Value::Object(songs)) => _ = songs.insert(key, new),
            _ => _ = book.insert("songs".into(), json!({key: new})),
        }
        self.write(book);
    }

    /// The scale in force.
    pub fn scale(&self) -> Scale {
        self.read().get("scale").and_then(Scale::read).unwrap_or_default()
    }

    /// The scale for this library: the one in force, or a new one (kept) when the songs measured so far are clearly not what that was made
    /// from and a new one moves them by more than a hair (each change makes the app's pictures again). Only where nothing shown before is made on it now: the app's list of songs, and a batch that picks its looks itself.
    pub fn renew(&self, library: &[PathBuf]) -> Scale {
        let mut book = self.read();
        let now = book.get("scale").and_then(Scale::read).unwrap_or_default();
        let songs: Vec<Measure> = library.iter().filter_map(|s| Measure::read(book.get("songs")?.get(Self::key(s))?)).collect();
        if songs.is_empty() || !now.is_wrong_for(&songs) {
            return now;
        }
        // like the 38 songs after all (a library that was exchanged): theirs again
        let new = if Scale::default().is_wrong_for(&songs) { Scale::of(&songs) } else { Scale::default() };
        let moved = |m: &Measure| {
            let (a, b) = (place(m, &now), place(m, &new));
            (a.0 - b.0).abs().max((a.1 - b.1).abs())
        };
        if songs.iter().map(moved).sum::<f64>() < 0.05 * songs.len() as f64 {
            return now;
        }
        book.insert("scale".into(), new.json());
        self.write(book);
        new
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

/// (energy, brightness), each 0..1: 0.5 is the library's middle.
pub fn place(m: &Measure, scale: &Scale) -> (f64, f64) {
    let (e, b) = scale.sums_of(m);
    let cdf = |x: f64| 0.5 * (1.0 + erf(x / 2.0f64.sqrt()));
    (py::round_to(cdf(e / scale.sums.0), 3), py::round_to(cdf(b / scale.sums.1), 3))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Songs spread round a middle, `far` of REF's spreads from REF's in every measure.
    fn shelf(n: usize, far: f64, spread: f64) -> Vec<Measure> {
        let mut rng = Pcg64::new(5);
        let normal = |rng: &mut Pcg64| (0..12).map(|_| rng.uniform(0.0, 1.0)).sum::<f64>() - 6.0;
        (0..n)
            .map(|_| {
                let x: [f64; 6] = REF.map(|(_, mean, sd)| mean + sd * (far + spread * normal(&mut rng)));
                Measure { kick: x[0], hit: x[1], drops: x[2], energy: x[3], tone: x[4], cover: x[5] }
            })
            .collect()
    }

    fn mean(songs: &[Measure], scale: &Scale) -> (f64, f64) {
        let all: Vec<(f64, f64)> = songs.iter().map(|m| place(m, scale)).collect();
        (all.iter().map(|p| p.0).sum::<f64>() / all.len() as f64, all.iter().map(|p| p.1).sum::<f64>() / all.len() as f64)
    }

    /// A library far from the 38 songs lies at the end of their scale, and in the middle of its own; one like them keeps theirs.
    #[test]
    fn a_library_is_its_own_yardstick() {
        let pop = shelf(30, 4.0, 1.0);
        assert!(mean(&pop, &Scale::default()).0 > 0.99);
        assert!(Scale::default().is_wrong_for(&pop[..1]), "one song says it already");
        let own = Scale::of(&pop);
        let (e, b) = mean(&pop, &own);
        assert!((0.5..0.75).contains(&e) && (0.5..0.75).contains(&b), "{e} {b}");
        let places: Vec<f64> = pop.iter().map(|m| place(m, &own).0).collect();
        let (low, high) = (places.iter().copied().fold(1.0, f64::min), places.iter().copied().fold(0.0, f64::max));
        assert!(high - low > 0.3, "they are told apart: {low} to {high}");
        assert!(place(&pop[1], &Scale::of(&pop[..1])).0 < 0.99, "after one song, the next is not off the end");
        for n in [1, 3, 8, 20, 40] {
            assert!(!Scale::default().is_wrong_for(&shelf(n, 0.0, 1.0)), "{n} songs like the 38");
        }
        // all alike: small differences stay small
        let alike = shelf(30, 4.0, 0.05);
        let places: Vec<f64> = alike.iter().map(|m| place(m, &Scale::of(&alike)).0).collect();
        assert!(places.iter().copied().fold(0.0, f64::max) - places.iter().copied().fold(1.0, f64::min) < 0.2);
    }

    /// The scale stays while the library is what it was made from, and comes back as it was written.
    #[test]
    fn the_book_keeps_the_scale() {
        let root = std::env::temp_dir().join(format!("waveform-moods-{}", std::process::id()));
        std::fs::create_dir_all(root.join(".cache")).unwrap();
        let book = Book::new(&root);
        let library: Vec<PathBuf> = (0..30).map(|k| root.join(format!("Song {k}.wav"))).collect();
        assert_eq!((book.scale(), book.renew(&library)), (Scale::default(), Scale::default()));
        let pop = shelf(30, 4.0, 1.0);
        let mut scales = vec![Scale::default()];
        for (s, m) in library.iter().zip(&pop) {
            book.note(s, m);
            let scale = book.renew(&library);
            assert_eq!(book.scale(), scale);
            assert_eq!(Scale::read(&serde_json::from_str(&scale.json().to_string()).unwrap()), Some(scale.clone()));
            if scales.last() != Some(&scale) {
                scales.push(scale);
            }
        }
        assert!((2..=7).contains(&scales.len()), "a new scale now and then: {}", scales.len());
        assert!((0.4..0.8).contains(&mean(&pop, scales.last().unwrap()).0));
        // another library in its place, like the 38 songs: their scale again
        for (s, m) in library.iter().zip(&shelf(30, 0.0, 1.0)) {
            book.note(s, m);
        }
        assert_eq!(book.renew(&library), Scale::default());
        assert_eq!(Scale::read(&json!({"songs": 3, "of": [[1, 0]], "sums": [1, 1]})), None);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
