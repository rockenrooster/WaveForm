//! The drum hits the picture answers (`analyze._hits`), read at FINE frames a second from three curves
//! (`_fine_curves`): the broadband transients, the low band's rise and the 90-250 Hz punch. numpy's precision and order
//! throughout, so a hit lands on the same fine frame with the same strength.

use std::collections::BTreeMap;

use rayon::prelude::*;

use super::spectrum::{band_mean, stft};
use super::{FINE, FINE_HOP, SR};
use crate::fft::Rfft;
use crate::np;

/// `_perc_curve(mono, n)`: dB that at least half of the bands between 150 Hz and 16 kHz rise within 12 ms (the median
/// over the bands of each band's rise over the lower of the two frames 8 and 12 ms before).
pub fn perc_curve(mono: &[f32], n: usize) -> Vec<f32> {
    let s: Vec<f32> = stft(mono, 1024, FINE_HOP, n).into_iter().map(|m| m * m).collect();
    let bins = 513;
    let fr = np::rfftfreq(1024, 1.0 / SR as f64);
    let e = np::geomspace(150.0, 16000.0, 45);
    let bands: Vec<Vec<f32>> = e.windows(2).filter(|w| fr.iter().any(|&f| f >= w[0] && f < w[1])).map(|w| band_mean(&s, bins, 1024, w[0], w[1])).collect();
    drop(s);
    let nb = bands.len();
    let mut b = vec![0f32; n * nb];
    for (k, band) in bands.iter().enumerate() {
        for (i, &v) in band.iter().enumerate() {
            b[i * nb + k] = v;
        }
    }
    let floor: Vec<f32> = np::percentile_axis0(&b, nb, 99.0).into_iter().map(|p| p * 10f64.powf(-4.5) as f32).collect();
    let l: Vec<f32> = b.iter().enumerate().map(|(idx, &v)| 10.0f32 * ((v + floor[idx % nb]) + 1e-20f32).log10()).collect();
    drop(b);
    let mut row = vec![0f32; nb];
    (0..n)
        .map(|i| {
            if i < 3 {
                return 0.0; // D[:3] = 0, the median of zeros
            }
            for (k, slot) in row.iter_mut().enumerate() {
                let (a, c) = (l[(i - 2) * nb + k], l[(i - 3) * nb + k]);
                let low = if a.is_nan() || c.is_nan() { f32::NAN } else { a.min(c) };
                let d = l[i * nb + k] - low;
                *slot = if d.is_nan() {
                    f32::NAN
                } else if d >= 0.0 {
                    d
                } else {
                    0.0
                };
            }
            np::median_mut(&mut row)
        })
        .collect()
}

/// `_band(ff, lo, lo_w, hi, hi_w)`: a band-pass with soft edges, worked out only between lo and hi.
pub fn band(ff: &[f64], lo: f64, lo_w: f64, hi: f64, hi_w: f64) -> Vec<f64> {
    let ease = |t: f64| {
        let u = t.clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    let a = ff.partition_point(|&f| f <= lo);
    let b = ff.partition_point(|&f| f < hi);
    let mut out = vec![0f64; ff.len()];
    for i in a..b.max(a) {
        out[i] = ease((ff[i] - lo) / lo_w) * ease((hi - ff[i]) / hi_w);
    }
    out
}

/// `_low_curves(mono, n)`: (lowrise, punch), n frames at FINE. One FFT of the whole song (numpy's rfft of float32: the
/// double loop, rounded to complex64), filtered twice and turned back in double.
pub fn low_curves(mono: &[f32], n: usize) -> (Vec<f64>, Vec<f64>) {
    let len = mono.len();
    let m = len.max(2).next_power_of_two();
    let plan = Rfft::<f64>::new(m);
    let mut buf = vec![0f64; m];
    for (d, &s) in buf.iter_mut().zip(mono) {
        *d = f64::from(s);
    }
    let mut scratch = vec![0f64; m];
    plan.forward(&mut buf, &mut scratch);
    // complex64, as numpy keeps it: each part rounded to float32
    for v in buf.iter_mut() {
        *v = f64::from(*v as f32);
    }
    let ff = np::rfftfreq(m, 1.0 / SR as f64);
    let filtered = |b: &[f64]| -> Vec<f64> {
        // X * band, complex128; hc order: r0, (r1, i1), ..., r_{m/2}
        let mut y = vec![0f64; m];
        y[0] = buf[0] * b[0];
        for k in 1..m / 2 {
            y[2 * k - 1] = buf[2 * k - 1] * b[k];
            y[2 * k] = buf[2 * k] * b[k];
        }
        y[m - 1] = buf[m - 1] * b[m / 2];
        let mut s = vec![0f64; m];
        plan.backward(&mut y, &mut s, 1.0 / m as f64);
        y.truncate(len);
        y
    };
    let power = |x: &[f64], w: usize| -> Vec<f64> {
        let c = np::cumsum0(x.iter().map(|v| v * v));
        (0..n)
            .map(|i| {
                let at = (i * FINE_HOP) as i64;
                let lo = (at - (w / 2) as i64).clamp(0, len as i64) as usize;
                let hi = (at + (w / 2) as i64).clamp(0, len as i64) as usize;
                (c[hi] - c[lo]) / (hi.saturating_sub(lo)).max(1) as f64
            })
            .collect()
    };
    let to_db = |p: Vec<f64>| -> Vec<f64> {
        let floor = np::percentile(&p, 99.0) * 1e-4;
        p.into_iter().map(|v| 10.0 * ((v + floor) + 1e-20).log10()).collect()
    };
    let x = filtered(&band(&ff, 18.0, 30.0, 230.0, 110.0));
    let ldb = to_db(power(&x, (0.020 * SR as f64) as usize));
    drop(x);
    let r = |t: f64| ((t * FINE as f64).round_ties_even() as usize).max(1);
    let (f30, f40, f120) = (r(0.030), r(0.040), r(0.120));
    let at = |t: i64| ldb[t.max(0) as usize];
    let mut med = vec![0f64; f120 - f40 + 1];
    let base: Vec<f64> = (0..n as i64)
        .map(|t| {
            let recent = (t - f30 as i64..t).map(at).fold(f64::INFINITY, |a, b| if b < a || b.is_nan() { b } else { a });
            for (k, slot) in med.iter_mut().enumerate() {
                *slot = at(t - f120 as i64 + k as i64);
            }
            let usual = np::median_mut(&mut med);
            if recent.is_nan() || usual.is_nan() { f64::NAN } else { recent.max(usual) }
        })
        .collect();
    let y = filtered(&band(&ff, 90.0, 30.0, 250.0, 100.0));
    let punch = to_db(power(&y, (0.010 * SR as f64) as usize));
    let lowrise = ldb.iter().zip(&base).map(|(&l, &b)| (l - b).max(0.0)).collect();
    (lowrise, punch)
}

/// `_fine_curves(mono)`: (perc, lowrise, punch) as float32, n = len / FINE_HOP frames at FINE.
pub fn fine_curves(mono: &[f32]) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let n = mono.len() / FINE_HOP;
    let (perc, (lowrise, punch)) = rayon::join(|| perc_curve(mono, n), || low_curves(mono, n));
    (perc, lowrise.into_iter().map(|v| v as f32).collect(), punch.into_iter().map(|v| v as f32).collect())
}

/// `_locmax(o, r)`: where o is positive and the largest within r either way (zeros outside).
pub fn locmax(o: &[f32], r: usize) -> Vec<usize> {
    let n = o.len();
    (0..n)
        .into_par_iter()
        .filter(|&i| {
            if o[i] <= 0.0 || o[i].is_nan() {
                return false;
            }
            let (a, b) = (i.saturating_sub(r), (i + r + 1).min(n));
            let mut big = if i < r || i + r >= n { 0.0f32 } else { f32::NEG_INFINITY };
            for &v in &o[a..b] {
                if v > big || v.is_nan() {
                    big = v;
                }
            }
            o[i] >= big
        })
        .collect()
}

/// `min(value, cap)` of Python: the value unless the cap is smaller.
fn py_min(v: f32, cap: f32) -> f64 {
    f64::from(if cap < v { cap } else { v })
}

/// `_hits(mono)`: the drum hits the picture answers, rows of (time in FINE frames, strength, punch, kick, attack,
/// decay), in time order.
pub fn hits(mono: &[f32]) -> Vec<[f32; 6]> {
    let (perc, lowrise, pdb) = fine_curves(mono);
    hits_from(&perc, &lowrise, &pdb)
}

/// `_hits` on its three curves.
pub fn hits_from(perc: &[f32], lowrise: &[f32], pdb: &[f32]) -> Vec<[f32; 6]> {
    let mut ev: BTreeMap<usize, [f64; 3]> = BTreeMap::new();
    let r = (0.05 * FINE as f64) as usize;
    for k in locmax(perc, r) {
        let x = (perc[k] - 3.0f32) / 1.6f32;
        if x > 0.0 {
            ev.insert(k, [py_min(0.4f32 + 0.5f32 * x, 1.5), py_min(x, 1.0), 0.0]);
        }
    }
    let bb: Vec<usize> = ev.keys().copied().collect();
    let near_max = (0.04 * FINE as f64) as usize;
    for k in locmax(lowrise, r) {
        let x = (lowrise[k] - 6.0f32) / 7.0f32;
        if x <= 0.0 {
            continue;
        }
        let s = py_min(0.4f32 + 0.5f32 * x, 1.5);
        let mut on = k as i64;
        while on > k as i64 - 8 && on > 0 && lowrise[on as usize - 1] >= 0.5f32 * lowrise[k] {
            on -= 1;
        }
        let on = (on + 1) as usize;
        let j = bb.partition_point(|&b| b < on);
        let near: Vec<usize> = bb[j.saturating_sub(1)..(j + 1).min(bb.len())].iter().copied().filter(|&b| b.abs_diff(on) <= near_max).collect();
        if let Some(&b) = near.iter().min_by_key(|&&b| b.abs_diff(on)) {
            let e = ev[&b];
            let xs = py_min(x, 1.0);
            ev.insert(b, [if s > e[0] { s } else { e[0] }, if xs > e[1] { xs } else { e[1] }, s]);
        } else {
            ev.insert(on, [s, py_min(x, 1.0), s]);
        }
    }
    let gap = (0.06 * FINE as f64).round_ties_even() as usize;
    let mut out: Vec<(usize, f64, f64, f64)> = Vec::new();
    for (&k, &[s, pu, lo]) in &ev {
        match out.last_mut() {
            Some(last) if k - last.0 < gap => {
                if s > last.1 {
                    *last = (k, s, if last.2 > pu { last.2 } else { pu }, if last.3 > lo { last.3 } else { lo });
                }
            }
            _ => out.push((k, s, pu, lo)),
        }
    }
    let rd = |t: f64| ((t * FINE as f64).round_ties_even() as usize).max(1);
    let (r40, b25, d0, d1) = (rd(0.040), rd(0.025), rd(0.120), rd(0.220));
    let n = pdb.len();
    out.into_iter()
        .map(|(k, s, pu, lo)| {
            let top = if k < n { pdb[k..(k + r40).min(n)].iter().copied().fold(f32::NEG_INFINITY, f32::max) } else { 0.0 };
            let before = pdb[k.saturating_sub(b25)..k.max(1)].iter().copied().fold(f32::INFINITY, f32::min);
            let (top, before) = (f64::from(top), f64::from(before));
            let after = if k + d0 < n { &pdb[k + d0..(k + d1).min(n)] } else { &pdb[0..0] };
            let decay = if after.is_empty() { 0.0 } else { (top - f64::from(np::median(after))).max(0.0) };
            [k as f32, s as f32, pu as f32, lo as f32, (top - before).max(0.0) as f32, decay as f32]
        })
        .collect()
}
