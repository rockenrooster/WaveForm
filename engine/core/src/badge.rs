//! The badge's motion in loud passages: bass sets its resting size, kicks move it from there. Built once a song from the same analysis
//! as the picture. Its extra matches belong only to the badge: they never move a drop, add a ring, flash the lights or push the camera.
//!
//! Every decision (a held note softened, a kick next to a drop's ring, a quieter copy of a kick found) is made from each kick's own
//! tick at FINE and the analysis' own length and 60 Hz bass, and only then put on the video's frames: the badge does the same at every
//! frame rate (docs/AUDIO_TIMING_REVIEW.md 4).

use crate::analysis::curves::env_f32;
use crate::analysis::hits::band;
use crate::analysis::project::Features;
use crate::analysis::{EXACT, FINE, RATE, SR, frame_at, frames_at};
use crate::fft::Rfft;
use crate::motion::Row;
use crate::np::{self, Mode};

/// (the 90-250 Hz body of a kick at 1200 Hz, its 10 ms power at 240 Hz in dB, the low-passed mono's). The oscilloscope already has
/// low-passed mono, with 4096 samples of padding at each end; a box average before decimation further suppresses high frequencies.
fn punch(f: &Features) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let rate = FINE * 5;
    let step = SR / rate;
    let h = &f.heard;
    let len = h.n_out * (SR / RATE);
    let samples = &h.lp[4096..(4096 + len).min(h.lp.len())];
    let mono: Vec<f32> = samples.chunks_exact(step).map(np::mean_f32).collect();
    let n = mono.len().max(1).next_power_of_two();
    let plan = Rfft::<f64>::new(n.max(2));
    let mut buf = vec![0f64; plan.len()];
    for (d, &s) in buf.iter_mut().zip(&mono) {
        *d = f64::from(s);
    }
    let mut scratch = vec![0f64; plan.len()];
    plan.forward(&mut buf, &mut scratch);
    let b = band(&np::rfftfreq(plan.len(), 1.0 / rate as f64), 90.0, 30.0, 250.0, 100.0);
    let m = plan.len();
    let mut y = vec![0f64; m];
    y[0] = f64::from(buf[0] as f32) * b[0];
    for k in 1..m / 2 {
        y[2 * k - 1] = f64::from(buf[2 * k - 1] as f32) * b[k];
        y[2 * k] = f64::from(buf[2 * k] as f32) * b[k];
    }
    y[m - 1] = f64::from(buf[m - 1] as f32) * b[m / 2];
    plan.backward(&mut y, &mut scratch, 1.0 / m as f64);
    y.truncate(mono.len());
    let level =
        |sq: Vec<f64>| -> Vec<f64> { np::convolve(&sq, &[1.0 / 12.0; 12], Mode::Same).into_iter().step_by(5).map(|p| 10.0 * (p + 1e-14).log10()).collect() };
    let db = level(y.iter().map(|v| v * v).collect());
    let low = level(mono.iter().map(|&v| f64::from(v * v)).collect());
    (y, db, low)
}

/// hits::locmax of a double curve.
fn locmax64(o: &[f64], r: usize) -> Vec<usize> {
    let n = o.len();
    (0..n)
        .filter(|&i| {
            if o[i] <= 0.0 || o[i].is_nan() {
                return false;
            }
            let mut big = if i < r || i + r >= n { 0.0f64 } else { f64::NEG_INFINITY };
            for &v in &o[i.saturating_sub(r)..(i + r + 1).min(n)] {
                if v > big || v.is_nan() {
                    big = v;
                }
            }
            o[i] >= big
        })
        .collect()
}

fn unit(v: &[f64]) -> Vec<f64> {
    let sq: Vec<f64> = v.iter().map(|x| x * x).collect();
    let norm = np::sum(&sq).sqrt();
    let d = if norm > 1e-9 { norm } else { 1e-9 };
    v.iter().map(|x| x / d).collect()
}

/// Quieter repetitions of the song's own kicks, even between beats: [(tick at FINE, weight)]. A held bass can hide the low-end jump, and
/// there may be no click at all: so the shape of each short, prominent punch is compared with two or more separate known kicks. A beat
/// position or a peak in the bass alone is not enough. known: the kicks' own ticks at FINE, in time order; weights: theirs.
fn recover(f: &Features, weights: &[f64], known: &[i64], wave: &[f64], db: &[f64]) -> Vec<(i64, f64)> {
    if weights.iter().filter(|&&w| w >= 0.60).count() < 2 {
        return Vec::new();
    }
    let floor = np::percentile(db, 98.0) - 9.0;
    let shifted: Vec<f64> = db.iter().map(|d| d - floor).collect();
    let peaks: Vec<usize> = locmax64(&shifted, (0.06 * FINE as f64).round_ties_even() as usize).into_iter().filter(|&p| p > 15 && p + 33 < db.len()).collect();
    let med = |p: usize, a: i64, b: i64| -> f64 {
        let mut v: Vec<f64> = (a..b).map(|k| db[(p as i64 + k) as usize]).collect();
        np::median_mut(&mut v)
    };
    let mut kept: Vec<(usize, f64, f64)> = Vec::new();
    for &p in &peaks {
        let (rise, fall) = (db[p] - med(p, -15, -6), db[p] - med(p, 15, 34));
        if rise >= 9.0 && fall >= 6.0 {
            kept.push((p, rise, fall));
        }
    }
    let pos: Vec<i64> = kept.iter().map(|k| k.0 as i64 - 4).collect();
    let near: Vec<usize> = pos
        .iter()
        .map(|&q| {
            let ix = known.partition_point(|&k| k < q);
            let (li, ri) = (ix.saturating_sub(1), ix.min(known.len() - 1));
            if (q - known[li]).abs() < (q - known[ri]).abs() { li } else { ri }
        })
        .collect();
    let gap: Vec<f64> = pos.iter().zip(&near).map(|(&q, &i)| (q - known[i]).abs() as f64 / FINE as f64).collect();
    let mut refs: Vec<usize> = (0..kept.len())
        .filter(|&i| gap[i] <= 0.04 && weights[near[i]] >= 0.60 && kept[i].1 >= 11.0 && kept[i].2 >= 9.0 && db[kept[i].0] >= floor + 4.0)
        .collect();
    // np.unique(near[refs], return_index=True): the first of each near kick, in the order of the kicks
    let mut seen = std::collections::BTreeMap::new();
    for &r in &refs {
        seen.entry(near[r]).or_insert(r);
    }
    refs = seen.into_values().collect();
    let bass = &f.heard.s.bass;
    let missing: Vec<usize> = (0..kept.len())
        .filter(|&i| {
            let a = (frames_at(pos[i], FINE, RATE).max(0) as usize).min(bass.len() - 1);
            gap[i] >= 0.06 && bass[a] >= 0.45f32
        })
        .collect();
    if refs.len() < 2 || missing.is_empty() {
        return Vec::new();
    }
    if refs.len() > 24 {
        let picks = np::linspace(0.0, (refs.len() - 1) as f64, 24);
        refs = picks.iter().map(|&x| refs[x as usize]).collect();
    }
    let start = |i: usize| kept[i].0 as i64 * 5 - 48;
    let window = |s: i64| -> &[f64] { &wave[s as usize..s as usize + 144] };
    let templates: Vec<Vec<f64>> = refs.iter().map(|&r| unit(window(start(r)))).collect();
    let mut levels: Vec<f64> = refs.iter().map(|&r| db[kept[r].0]).collect();
    let ref_level = np::median_mut(&mut levels);
    let mut out = Vec::new();
    for &i in &missing {
        // the best of each template over 13 ms of jitter, then the second best of those
        let mut score = vec![f64::NEG_INFINITY; templates.len()];
        for lag in -16i64..=16 {
            let shape = unit(window(start(i) + lag));
            for (s, t) in score.iter_mut().zip(&templates) {
                let v = np::ddot(&shape, t);
                if v > *s {
                    *s = v;
                }
            }
        }
        let mut sorted = score.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let m = sorted[sorted.len() - 2];
        if m >= 0.78 {
            let rel = ((db[kept[i].0] - ref_level + 10.0) / 10.0).clamp(0.0, 1.0);
            out.push((pos[i], (0.43 + 0.41 * rel) * m));
        }
    }
    out
}

/// One weight per attack frame, held notes softened, quieter copies found. The hit table stays as it is for the camera and the lights.
pub fn kick_weights(f: &Features, tab: &[Row]) -> Vec<f32> {
    let mut weights = vec![0f32; f.n];
    let kicks: Vec<&Row> = tab.iter().filter(|r| r[5] > 0.0).collect();
    let frames: Vec<usize> = kicks.iter().map(|r| r[0] as usize).collect();
    for (&a, r) in frames.iter().zip(&kicks) {
        weights[a] = r[5];
    }
    if frames.is_empty() || f.n < f.fps {
        return weights;
    }
    let (wave, db, low) = punch(f);
    // each kick's own tick (a frame with no hit of its own: the frame's moment)
    let mut own = std::collections::HashMap::new();
    for (h, &q) in f.hits.iter().zip(&f.hit_ticks) {
        own.insert(h[0] as i64, q);
    }
    let ticks: Vec<i64> =
        frames.iter().map(|&a| *own.get(&(a as i64)).unwrap_or(&((a as f64 * FINE as f64 / f.fps as f64).round_ties_even() as i64))).collect();
    let mut w: Vec<f64> = kicks.iter().map(|r| f64::from(r[5])).collect();
    let t: Vec<f64> = ticks.iter().map(|&q| q as f64 / FINE as f64).collect();
    let end = f.heard.n_out as f64 / RATE as f64;
    let ring: Vec<f64> = f.part.exact.iter().zip(&f.part.events).filter(|(_, e)| e.2).map(|((qa, _), _)| *qa as f64 / EXACT as f64).collect();
    let at_drop: Vec<bool> = t.iter().map(|&x| !ring.is_empty() && ring.iter().map(|r| (x - r).abs()).fold(f64::INFINITY, f64::min) <= 0.05 + 1e-9).collect();
    let spaced: Vec<bool> = (0..t.len()).map(|i| (t.get(i + 1).copied().unwrap_or(end) - t[i]) >= 0.18 && !at_drop[i]).collect();
    let last = db.len() as i64 - 1;
    for i in (0..t.len()).filter(|&i| spaced[i]) {
        let at = ticks[i];
        let early: Vec<usize> = (-2i64..14).map(|k| (at + k).clamp(0, last) as usize).collect();
        let late: Vec<usize> = (25i64..44).map(|k| (at + k).clamp(0, last) as usize).collect();
        let peak = early.iter().map(|&k| low[k]).fold(f64::NEG_INFINITY, f64::max);
        let body = early.iter().map(|&k| db[k]).fold(f64::NEG_INFINITY, f64::max);
        let mut lv: Vec<f64> = late.iter().map(|&k| low[k]).collect();
        let mean = np::sum(&lv) / lv.len() as f64;
        let dev: Vec<f64> = lv.iter().map(|v| (v - mean) * (v - mean)).collect();
        let std = (np::sum(&dev) / lv.len() as f64).sqrt();
        let fall = peak - np::median_mut(&mut lv);
        let held = ((2.2 - fall) / 1.2).clamp(0.0, 1.0) * ((1.2 - std) / 0.5).clamp(0.0, 1.0);
        let mut dl: Vec<f64> = late.iter().map(|&k| db[k]).collect();
        let bite = ((body - peak + 20.0) / 6.0).clamp(0.0, 1.0) * ((body - np::median_mut(&mut dl) - 4.0) / 3.0).clamp(0.0, 1.0);
        w[i] *= 1.0 - held * (1.0 - bite);
    }
    for (&a, &x) in frames.iter().zip(&w) {
        weights[a] = x as f32;
    }
    let mut order: Vec<usize> = (0..ticks.len()).collect();
    order.sort_by_key(|&i| ticks[i]);
    let w_sorted: Vec<f64> = order.iter().map(|&i| w[i]).collect();
    let t_sorted: Vec<i64> = order.iter().map(|&i| ticks[i]).collect();
    for (tick, x) in recover(f, &w_sorted, &t_sorted, &wave, &db) {
        let a = frame_at(tick, FINE, f.fps);
        if 0 <= a && (a as usize) < f.n {
            weights[a as usize] = x as f32;
        }
    }
    weights
}

/// (the loud-section radius change, before scene and song gain; the kicks' weights).
pub fn motion(f: &Features, tab: &[Row]) -> (Vec<f32>, Vec<f32>) {
    let bass = env_f32(f.get("bass"), 0.080, 0.090, f.fps);
    let weights = kick_weights(f, tab);
    let frames: Vec<usize> = (0..f.n).filter(|&i| weights[i] != 0.0).collect();
    let mut pulse = vec![0f32; f.n];
    let reach = (0.18 * f.fps as f64).round_ties_even() as usize;
    for (k, &i) in frames.iter().enumerate() {
        let stop = frames.get(k + 1).copied().unwrap_or(f.n);
        let end = reach.min((stop as i64 - i as i64 - 1).max(1) as usize);
        let peak = usize::from(f.fps >= 50 && end >= 3);
        if peak == 1 {
            pulse[i] = 0.60f32 * weights[i];
        }
        let m = end - peak;
        for k2 in 0..m {
            let t = k2 as f64 / m as f64;
            if i + peak + k2 < f.n {
                pulse[i + peak + k2] = (f64::from(weights[i]) * (1.0 - t * t * (3.0 - 2.0 * t))) as f32;
            }
        }
    }
    let out = bass.iter().zip(&pulse).map(|(&b, &p)| 0.025f32 * b + 0.055f32 * p).collect();
    (out, weights)
}
