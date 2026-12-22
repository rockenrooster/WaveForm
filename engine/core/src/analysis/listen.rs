//! Everything the analysis works out of a song that its drops do not change, at RATE, for every frame rate (Heard): nearly all the
//! work. drops::drop_part finds the drops on it and project::project puts both on a video's frames, each in a fraction of a second.
//! crate::cache keeps it on disk, one per song file, so another drop list (placed in the app's Drops sheet, or the finder's own for
//! its timeline) or another quality does not analyse the whole song again.

use super::curves::{self, env_f32};
use super::hits;
use super::spectrum::{self, band_db, band_matrix, stft};
use super::{FINE, HOP, N_BANDS, RATE, frames_at, mono};
use crate::np::{self, Mode};

/// The continuous scalars at RATE (`Heard.s`), each `n_out` long.
#[derive(Clone, Debug, Default)]
pub struct Continuous {
    pub bass: Vec<f32>,
    pub mid: Vec<f32>,
    pub high: Vec<f32>,
    pub level: Vec<f32>,
    pub energy: Vec<f32>,
    pub flow: Vec<f32>,
    pub loud: Vec<f32>,
}

impl Continuous {
    pub const NAMES: [&'static str; 7] = ["bass", "mid", "high", "level", "energy", "flow", "loud"];

    pub fn get(&self, name: &str) -> &[f32] {
        match name {
            "bass" => &self.bass,
            "mid" => &self.mid,
            "high" => &self.high,
            "level" => &self.level,
            "energy" => &self.energy,
            "flow" => &self.flow,
            "loud" => &self.loud,
            _ => panic!("no scalar {name}"),
        }
    }
}

/// The drop finder's four curves, dB a tick: loudness (A-weighted, float64), the bass (45-160 Hz), the sub-bass (30-70 Hz),
/// the highs (5-16 kHz), float32.
#[derive(Clone, Debug, Default)]
pub struct DropCurves {
    pub pl: Vec<f64>,
    pub bs: Vec<f32>,
    pub sub: Vec<f32>,
    pub air: Vec<f32>,
}

/// What listen() heard.
#[derive(Clone, Debug, Default)]
pub struct Heard {
    /// ticks in the file, and ticks to render (the trailing silence trimmed)
    pub n: usize,
    pub n_out: usize,
    /// [n_out, N_BANDS] 0..1, smoothed, per-song normalised
    pub spec: Vec<f32>,
    pub s: Continuous,
    /// the picture's drum hits: (time in FINE frames, strength, punch, kick, attack, decay)
    pub hits: Vec<[f32; 6]>,
    /// the high band's onsets: (tick, strength)
    pub onsets: Vec<[f32; 2]>,
    /// the loud sections the energy curve found, ticks
    pub secs: Vec<(usize, usize)>,
    /// the drum hits as the drop finder reads them: (tick, strength, punch, kick)
    pub drums: Vec<[f32; 4]>,
    pub curves: DropCurves,
    /// stereo, interleaved, padded with 4096 zero frames before and 4096 + HOP after
    pub pcm: Vec<f32>,
    /// the low-passed mono, padded the same way
    pub lp: Vec<f32>,
    pub peak: f64,
}

/// The intermediates of `_listened` the parity harness compares (tools\parity\heard.py), kept when asked for.
#[derive(Default)]
pub struct Trace {
    pub f32s: Vec<(&'static str, Vec<f32>, Vec<usize>)>,
    pub f64s: Vec<(&'static str, Vec<f64>, Vec<usize>)>,
}

impl Trace {
    fn f32(&mut self, name: &'static str, v: &[f32], shape: &[usize]) {
        self.f32s.push((name, v.to_vec(), shape.to_vec()));
    }

    fn f64(&mut self, name: &'static str, v: &[f64], shape: &[usize]) {
        self.f64s.push((name, v.to_vec(), shape.to_vec()));
    }
}

pub const PAD: usize = 4096;

/// `listen(pcm, trim)`: pcm is interleaved stereo float32 at SR.
pub fn listen(pcm: &[f32], trim: bool) -> Heard {
    listen_traced(pcm, trim, None)
}

#[allow(clippy::needless_option_as_deref)]
pub fn listen_traced(pcm: &[f32], trim: bool, mut trace: Option<&mut Trace>) -> Heard {
    let fps = RATE;
    let mono = mono(pcm);
    let n = mono.len().div_ceil(HOP);
    // The picture's drum hits, the short window's spectrum and the low-passed signal need nothing of the long window's
    let ((beat, ms), (lp, pw)) = rayon::join(
        || rayon::join(|| hits::hits(&mono), || stft(&mono, 2048, HOP, n)),
        || rayon::join(|| np::convolve(&mono, &[1.0f32 / 96.0; 96], Mode::Same), || stft(&mono, 4096, HOP, n).into_iter().map(|m| m * m).collect::<Vec<f32>>()),
    );
    if let Some(t) = trace.as_deref_mut() {
        t.f32("mono", &mono, &[mono.len()]);
        t.f32("pw", &pw, &[n, 2049]);
    }
    // --- long window: spectrum picture and band levels
    let (w, centres) = band_matrix(4096);
    let db = band_db(&pw, 2049, &w, &centres);
    let ref_g = np::percentile(&db, 98.0);
    let ref_k = np::percentile_axis0(&db, N_BANDS, 98.0);
    let reference: Vec<f64> = ref_k
        .iter()
        .map(|&k| {
            let k = if k > ref_g - 25.0 || k.is_nan() { k } else { ref_g - 25.0 }; // np.maximum
            0.6 * k + 0.4 * ref_g
        })
        .collect();
    let mut spec: Vec<f64> = db.iter().enumerate().map(|(i, &d)| (((d - reference[i % N_BANDS]) + 40.0) / 40.0).clamp(0.0, 1.0).powf(1.5)).collect();
    curves::env_rows(&mut spec, N_BANDS, 0.0, 0.14, fps);
    if let Some(t) = trace.as_deref_mut() {
        t.f64("db", &db, &[n, N_BANDS]);
        t.f64("ref", &reference, &[N_BANDS]);
        t.f64("spec_env", &spec, &[n, N_BANDS]);
    }
    for row in spec.chunks_exact_mut(N_BANDS) {
        let old = row.to_vec();
        for k in 1..N_BANDS - 1 {
            row[k] = 0.2 * old[k - 1] + 0.6 * old[k] + 0.2 * old[k + 1];
        }
    }
    let level = |lo, hi, rng| spectrum::level(&pw, 2049, 4096, lo, hi, rng);
    let (bass_raw, _) = level(30.0, 150.0, 24.0);
    let (mid_raw, _) = level(250.0, 2000.0, 30.0);
    let (high_raw, _) = level(4000.0, 16000.0, 30.0);
    let (level_raw, level_db) = level(30.0, 16000.0, 36.0);
    // --- short window: onsets
    let scale = np::percentile(&ms, 99.9) + 1e-9f32;
    let (_, _, ko) = curves::onsets(&ms, 1025, 2048, 30.0, 150.0, fps, scale);
    let (hp, ha, ho) = curves::onsets(&ms, 1025, 2048, 2000.0, 10000.0, fps, scale);
    let drums = curves::drums(&ms, 1025, 2048, fps, scale);
    if let Some(t) = trace.as_deref_mut() {
        for (name, v) in [("bass_raw", &bass_raw), ("mid_raw", &mid_raw), ("high_raw", &high_raw), ("level_raw", &level_raw), ("level_db", &level_db)] {
            t.f32(name, v, &[n]);
        }
        t.f32("ms", &ms, &[n, 1025]);
        t.f32("ko", &ko, &[n]);
        t.f32("ho", &ho, &[n]);
        t.f32("ha", &ha, &[ha.len()]);
        t.f32("drums", &drums.concat(), &[drums.len(), 4]);
        t.f32("beat", &beat.concat(), &[beat.len(), 6]);
    }
    // --- intensity, flow, structure
    let kh: Vec<f32> = ko.iter().zip(&ho).map(|(a, b)| a + b).collect();
    let perc_g = curves::gauss_f32(&kh, 0.5 * fps as f64);
    let p95 = np::percentile(&perc_g, 95.0) + 1e-9f32;
    let perc: Vec<f32> = perc_g.iter().map(|&p| (p / p95).clamp(0.0, 1.3)).collect();
    let e_raw: Vec<f32> = (0..n).map(|i| 0.35f32 * level_raw[i] + 0.30f32 * bass_raw[i] + 0.35f32 * perc[i]).collect();
    let (e_fast_g, e_slow_g) = (curves::gauss_f32(&e_raw, 0.1 * fps as f64), curves::gauss_f32(&e_raw, 1.0 * fps as f64));
    let lh = np::percentile_list_f32(&e_slow_g, &[10.0, 98.0]);
    let (lo, hi) = (lh[0], lh[1]);
    let span = if 1e-6 > hi - lo { 1e-6 } else { hi - lo };
    let norm = |x: &[f32]| -> Vec<f64> { x.iter().map(|&v| ((f64::from(v) - lo) / span).clamp(0.0, 1.0)).collect() };
    let (e_fast, e_slow) = (norm(&e_fast_g), norm(&e_slow_g));
    if let Some(t) = trace.as_deref_mut() {
        t.f32("perc_gauss", &perc_g, &[n]);
        t.f32("perc", &perc, &[n]);
        t.f32("e_raw", &e_raw, &[n]);
        t.f32("e_fast_gauss", &e_fast_g, &[n]);
        t.f32("e_slow_gauss", &e_slow_g, &[n]);
        t.f64("e_fast", &e_fast, &[n]);
        t.f64("e_slow", &e_slow, &[n]);
    }
    let loud_line = np::percentile(&level_db, 98.0) - 50.0f32;
    let last_loud = level_db.iter().rposition(|&d| d > loud_line);
    let n_out = match last_loud {
        Some(i) if trim => n.min((i as f64 + 2.0 * fps as f64) as usize),
        _ => n,
    };
    let secs: Vec<(usize, usize)> = curves::find_drops(&e_fast, &e_slow, fps, n)
        .into_iter()
        .filter(|&(a, _)| (a as i64) < n_out as i64 - 4 * fps as i64)
        .map(|(a, b)| (a, b.min(n_out)))
        .collect();
    let flow_g = curves::gauss(&e_fast, 0.25 * fps as f64);
    let flow_rate: Vec<f32> = flow_g.iter().map(|&g| (0.4f32 + 1.2f32 * g) / fps as f32).collect();
    let loud = curves::loudness(&pw, 2049, 4096, fps);
    let s = Continuous {
        bass: env_f32(&bass_raw, 0.010, 0.20, fps),
        mid: env_f32(&mid_raw, 0.020, 0.25, fps),
        high: env_f32(&high_raw, 0.010, 0.18, fps),
        level: env_f32(&level_raw, 0.020, 0.30, fps),
        energy: e_slow.iter().map(|&v| v as f32).collect(),
        flow: np::cumsum(&flow_rate),
        loud,
    };
    if let Some(t) = trace.as_deref_mut() {
        for name in Continuous::NAMES {
            if name != "energy" {
                t.f32(
                    match name {
                        "bass" => "s_full/bass",
                        "mid" => "s_full/mid",
                        "high" => "s_full/high",
                        "level" => "s_full/level",
                        "flow" => "s_full/flow",
                        _ => "s_full/loud",
                    },
                    s.get(name),
                    &[n],
                );
            }
        }
        t.f64("s_full/energy", &e_slow, &[n]);
        t.f32("lp", &lp, &[lp.len()]);
    }
    let cut = |v: &[f32]| v[..n_out].to_vec();
    let s = Continuous {
        bass: cut(&s.bass),
        mid: cut(&s.mid),
        high: cut(&s.high),
        level: cut(&s.level),
        energy: cut(&s.energy),
        flow: cut(&s.flow),
        loud: cut(&s.loud),
    };
    let onsets: Vec<[f32; 2]> = hp.iter().zip(&ha).map(|(&j, &a)| [j as f32, a]).filter(|r| r[0] < n_out as f32).collect();
    let (pl, bs, sub, air) = curves::drop_curves(&pw, 2049, 4096);
    let heard_hits: Vec<[f32; 6]> = beat.iter().copied().filter(|h| frames_at(f64::from(h[0]).round_ties_even() as i64, FINE, RATE) < n_out as i64).collect();
    let mut padded = vec![0f32; (PAD + pcm.len() / 2 + PAD + HOP) * 2];
    padded[PAD * 2..PAD * 2 + pcm.len()].copy_from_slice(pcm);
    let mut lp_padded = vec![0f32; PAD + lp.len() + PAD + HOP];
    lp_padded[PAD..PAD + lp.len()].copy_from_slice(&lp);
    let abs: Vec<f32> = pcm.iter().map(|v| v.abs()).collect();
    let peak = f64::from(np::percentile(&abs, 99.9) * 1.1f32 + 1e-9f32);
    let spec: Vec<f32> = spec[..n_out * N_BANDS].iter().map(|&v| v as f32).collect();
    Heard { n, n_out, spec, s, hits: heard_hits, onsets, secs, drums, curves: DropCurves { pl, bs, sub, air }, pcm: padded, lp: lp_padded, peak }
}
