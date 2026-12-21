//! `analyze.selftest()`: the analysis on the synthetic song, and the frame oracles (`dev selftest`, and a test).

use std::sync::Arc;

use super::drops::{Rules, drop_part};
use super::listen::listen;
use super::project::{drop_mix, project};
use super::{FINE, HIST, N_BANDS, RATE, WAVE_N, frame_at, frame_of, ms_of, synth_song};

fn check(ok: bool, what: impl FnOnce() -> String) -> Result<(), String> {
    if ok { Ok(()) } else { Err(what()) }
}

/// The checks of `python -m stviz.analyze --selftest`, in its order; Ok with its line, or the first that fails.
pub fn selftest() -> Result<String, String> {
    let fps = 60usize;
    let kicks: Vec<f64> = (0..98).map(|i| 1.0 + 0.5 * i as f64).collect();
    let pcm = synth_song();
    let h = Arc::new(listen(&pcm, true));
    let part = drop_part(&h, None, true, None, Rules::default());
    let f = project(&h, &part, fps);
    let untrimmed = Arc::new(listen(&pcm, false));
    let ft = project(&untrimmed, &drop_part(&untrimmed, None, true, None, Rules::default()), fps);
    check(ft.duration > 55.9, || "trim=False must keep the silent tail".into())?;
    check(51.5 < f.duration && f.duration < 52.5, || format!("silence trim wrong: {}", f.duration))?;
    check(f.drops.len() == 1 && (f.drops[0].0 - 20.0).abs() < 0.3 && (f.drops[0].1 - 40.0).abs() < 1.5, || format!("{:?}", f.drops))?;
    let kick = f.get("kick");
    let peaks: Vec<usize> = (1..kick.len() - 1).filter(|&i| kick[i] > kick[i - 1] && kick[i] >= kick[i + 1]).collect();
    let err = kicks.iter().map(|&k| peaks.iter().map(|&p| (p as f64 / fps as f64 - k).abs()).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
    check(err <= 1.5 / fps as f64, || format!("kick timing off by {:.0} ms", err * 1000.0))?;
    let kacc = f.get("kick_acc");
    check(kacc[kacc.len() - 1] > 10.0 && kacc.windows(2).all(|w| w[1] >= w[0]), || "kick_acc".into())?;
    let ht: Vec<f64> = f.hits.iter().map(|r| f64::from(r[0]) / fps as f64).collect();
    let worst = kicks.iter().map(|&k| ht.iter().map(|t| (t - k).abs()).fold(f64::INFINITY, f64::min)).fold(0.0, f64::max);
    check(worst <= 1.5 / fps as f64, || "a kick has no drum hit".into())?;
    check(f.hits.len() <= kicks.len() + 2 && f.hits.windows(2).all(|w| f64::from(w[1][0] - w[0][0]) >= 0.06 * fps as f64 - 1.0), || {
        format!("{} hits for {} kicks", f.hits.len(), kicks.len())
    })?;
    let hard: Vec<f32> = f.hits.iter().zip(&ht).filter(|(_, t)| **t > 20.2 && **t < 39.8).map(|(r, _)| r[1]).collect();
    let (lo, hi) = (hard.iter().copied().fold(f32::INFINITY, f32::min), hard.iter().copied().fold(f32::NEG_INFINITY, f32::max));
    check(lo > 0.9 && hi - lo < 0.25, || format!("equal kicks must be equal hits: {lo:.2}..{hi:.2}"))?;
    let build = f.get("build");
    check(build[(19.8 * fps as f64) as usize] > 0.9 && build[(20.2 * fps as f64) as usize] == 0.0, || "build".into())?;
    check(f.spec_slab(100).len() == HIST * N_BANDS && f.wave(100).len() == WAVE_N, || "slab or wave shape".into())?;
    check(f.get("flow").windows(2).all(|w| w[1] > w[0]), || "flow must only grow".into())?;
    let mix = drop_mix(&f, 0.35, 12.0);
    check(mix[19 * fps] == 0.0 && mix[21 * fps] > 0.99 && mix[mix.len() - 1] < 0.05, || "drop_mix".into())?;
    // one timeline for every frame rate
    let fo: Vec<i64> = [2.5 / 60.0, 50.025, 64.05, 144.867, 0.0].iter().map(|&t| frame_of(t, 60)).collect();
    check(fo == [3, 3002, 3843, 8692, 0], || format!("frame_of {fo:?}"))?;
    check(frame_of(8693.0 / 60.0, 30) == 4347 && frame_of(8692.0 / 60.0, 30) == 4346, || "frame_of at 30".into())?;
    let f30 = project(&h, &part, 30);
    check(f30.drops == f.drops && f30.rings == f.rings && f30.n as i64 == frame_of(h.n_out as f64 / RATE as f64, 30), || "the 30 fps drops".into())?;
    for (&(a, b, _), &(s, e)) in f30.events.iter().zip(&f30.drops) {
        check((a as f64 / 30.0 - s).abs() <= 0.5 / 30.0 + 1e-9 && (b as f64 / 30.0 - e).abs() <= 0.5 / 30.0 + 1e-9 && f30.get("impact")[a] == 1.0, || {
            format!("{a} {b} {s} {e}")
        })?;
    }
    let want: Vec<f32> = h.hits.iter().map(|r| frame_at(f64::from(r[0]).round_ties_even() as i64, FINE, 30) as f32).take(f30.hits.len()).collect();
    check(f30.hits.iter().map(|r| r[0]).collect::<Vec<_>>() == want, || "the 30 fps hits' frames".into())?;
    // every event on its frame once, from its own count in integers
    let fa: Vec<i64> = [(3842, FINE, 60), (4991, RATE, 30), (83183, 1000, 30), (64050, 1000, 60), (64050, 1000, 30), (61733, 1000, 60)]
        .iter()
        .map(|&(q, r, v)| frame_at(q, r, v))
        .collect();
    check(fa == [961, 2496, 2495, 3843, 1922, 3704], || format!("frame_at {fa:?}"))?;
    let oracle = |q: i64, r: i64, v: i64| (2 * q * v + r).div_euclid(2 * r);
    for v in [24i64, 25, 30, 50, 60] {
        for r in [FINE as i64, RATE as i64, 1000] {
            let mut q: Vec<i64> = vec![0, 1, 2, 3, 5, 7, 11, 12, 13, 4991, 24002, 57601, 1_000_000_000, 1_000_000_001];
            q.extend((1..400).map(|k| (k * r).div_euclid(2 * v)));
            for &x in &q {
                check(frame_at(x, r as usize, v as usize) == oracle(x, r, v), || format!("frame_at({x}, {r}, {v})"))?;
                if x < 1 << 24 {
                    // a float32 count
                    let x32 = x as f32;
                    check(frame_at(f64::from(x32).round_ties_even() as i64, r as usize, v as usize) == oracle(x, r, v), || format!("float32 {x}"))?;
                }
                if (2 * x * v) % (2 * r) == r {
                    check(frame_at(x, r as usize, v as usize) * 2 * r == 2 * x * v + r, || format!("tie {x} {r} {v}"))?;
                }
            }
        }
    }
    check(frame_at(h.n_out as i64, RATE, 30) == f30.n as i64, || "n at 30".into())?;
    check(ms_of(64.05) == 64050 && ms_of(83.183) == 83183 && ms_of(0.001) == 1, || "ms_of".into())?;
    for k in super::listen::Continuous::NAMES {
        let (a, b) = (f30.get(k), f.get(k));
        check(a.iter().zip(b.iter().step_by(2)).all(|(x, y)| x == y), || format!("{k}: a 30 fps frame reads the 60 Hz curve at its moment"))?;
    }
    check(f30.spec_slab(500) == f.spec_slab(1000), || "the spectrum's history is in seconds".into())?;
    let r = super::drops::py_float_repr;
    Ok(format!("analyze selftest OK: {} kicks, drop ({}, {}), duration {:.2}s", peaks.len(), r(f.drops[0].0), r(f.drops[0].1), f.duration))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_analysis_selftest_passes() {
        let line = super::selftest().unwrap();
        assert_eq!(line, "analyze selftest OK: 99 kicks, drop (20.0, 40.05), duration 52.02s");
    }
}
