//! numpy's own arithmetic where the engine's numbers depend on it (docs/RUST_PORT_PLAN.md 4.4): the pairwise order of
//! its sums along a contiguous axis, `percentile` (linear, with NumPy 2's promotion of a Python number), `hanning`,
//! `geomspace` and `rfftfreq`. Each is numpy 2.5's code read line by line, not a formula that is equal on paper.

/// numpy's `pairwise_sum` (loops_utils.h.src) in the precision of its type: under 8 numbers one by one from 0, up to
/// 128 in 8 running sums combined as ((r0 + r1) + (r2 + r3)) + ((r4 + r5) + (r6 + r7)) and the rest one by one, above
/// that the two halves (cut at a multiple of 8) each so, then added.
pub trait Float: Copy + std::ops::Add<Output = Self> + std::ops::Sub<Output = Self> + std::ops::Mul<Output = Self> + PartialOrd {
    const ZERO: Self;
    fn from_f64(v: f64) -> Self;
    fn to_f64(self) -> f64;
    fn is_nan(self) -> bool;
}

impl Float for f32 {
    const ZERO: f32 = 0.0;
    fn from_f64(v: f64) -> f32 {
        v as f32
    }
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    fn is_nan(self) -> bool {
        f32::is_nan(self)
    }
}

impl Float for f64 {
    const ZERO: f64 = 0.0;
    fn from_f64(v: f64) -> f64 {
        v
    }
    fn to_f64(self) -> f64 {
        self
    }
    fn is_nan(self) -> bool {
        f64::is_nan(self)
    }
}

const PW_BLOCKSIZE: usize = 128;

pub fn pairwise_sum<T: Float>(a: &[T]) -> T {
    let n = a.len();
    if n < 8 {
        let mut res = T::ZERO;
        for &v in a {
            res = res + v;
        }
        res
    } else if n <= PW_BLOCKSIZE {
        let mut r = [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]];
        let mut i = 8;
        while i < n - (n % 8) {
            for k in 0..8 {
                r[k] = r[k] + a[i + k];
            }
            i += 8;
        }
        let mut res = ((r[0] + r[1]) + (r[2] + r[3])) + ((r[4] + r[5]) + (r[6] + r[7]));
        while i < n {
            res = res + a[i];
            i += 1;
        }
        res
    } else {
        let mut n2 = n / 2;
        n2 -= n2 % 8;
        pairwise_sum(&a[..n2]) + pairwise_sum(&a[n2..])
    }
}

/// `x.sum()` of a contiguous float array: the reduction starts from add's identity, 0, and adds the pairwise sum.
pub fn sum<T: Float>(a: &[T]) -> T {
    T::ZERO + pairwise_sum(a)
}

/// `x.mean()` of a contiguous float array, in its own precision: the sum divided by the count.
pub fn mean_f32(a: &[f32]) -> f32 {
    sum(a) / a.len() as f32
}

pub fn mean_f64(a: &[f64]) -> f64 {
    sum(a) / a.len() as f64
}

/// Where `np.percentile(x, q)` (method "linear", q a Python number) takes its two neighbours and its weight:
/// (lower index, upper index, gamma). The virtual index is (n - 1) * (q / 100) in double precision.
fn quantile_index(n: usize, q: f64) -> (usize, usize, f64) {
    let quantile = q / 100.0;
    let virtual_index = (n as f64 - 1.0) * quantile;
    let mut prev = virtual_index.floor();
    let mut next = prev + 1.0;
    if virtual_index >= n as f64 - 1.0 {
        prev = (n - 1) as f64;
        next = (n - 1) as f64;
    }
    if virtual_index < 0.0 {
        prev = 0.0;
        next = 0.0;
    }
    let gamma = virtual_index - virtual_index.floor();
    (prev as usize, next as usize, gamma)
}

/// numpy's `_lerp(a, b, t)` with t a Python float, worked in the array's precision (NumPy 2 casts the weak float to
/// it): a + (b - a) * t, or b - (b - a) * (1 - t) when t >= 0.5.
fn lerp<T: Float>(a: T, b: T, t: f64) -> T {
    let diff = b - a;
    if t >= 0.5 { b - diff * T::from_f64(1.0 - t) } else { a + diff * T::from_f64(t) }
}

/// The k-th smallest of `v` (v is reordered, as np.partition does; any NaN sorts last).
fn select<T: Float>(v: &mut [T], k: usize) -> T {
    let (_, x, _) = v.select_nth_unstable_by(k, |a, b| match (a.is_nan(), b.is_nan()) {
        (false, false) => a.partial_cmp(b).unwrap(),
        (true, true) => std::cmp::Ordering::Equal,
        (true, false) => std::cmp::Ordering::Greater,
        (false, true) => std::cmp::Ordering::Less,
    });
    *x
}

/// `np.percentile(x, q)` of all of `x` (method "linear", q a Python int or float): the same number as numpy, in the
/// array's own precision. NaN if any value is NaN. `x` is left reordered.
pub fn percentile_mut<T: Float>(x: &mut [T], q: f64) -> T {
    assert!(!x.is_empty(), "percentile of nothing");
    if x.iter().any(|v| v.is_nan()) {
        return T::from_f64(f64::NAN);
    }
    let (lo, hi, gamma) = quantile_index(x.len(), q);
    let b = select(x, hi);
    let a = if lo == hi { b } else { select(&mut x[..hi], lo) };
    lerp(a, b, gamma)
}

pub fn percentile<T: Float>(x: &[T], q: f64) -> T {
    percentile_mut(&mut x.to_vec(), q)
}

/// `np.percentile(x, q, axis=0)` of a row-major [rows, cols] array: one value per column.
pub fn percentile_axis0<T: Float>(x: &[T], cols: usize, q: f64) -> Vec<T> {
    let rows = x.len() / cols;
    let mut col = Vec::with_capacity(rows);
    (0..cols)
        .map(|c| {
            col.clear();
            col.extend((0..rows).map(|r| x[r * cols + c]));
            percentile_mut(&mut col, q)
        })
        .collect()
}

/// `np.hanning(m)`: 0.5 + 0.5 cos(pi k / (m - 1)) for k = 1 - m, 3 - m, ... m - 1, in double precision.
pub fn hanning(m: usize) -> Vec<f64> {
    match m {
        0 => vec![],
        1 => vec![1.0],
        _ => (0..m).map(|k| 0.5 + 0.5 * (std::f64::consts::PI * (1.0 - m as f64 + 2.0 * k as f64) / (m as f64 - 1.0)).cos()).collect(),
    }
}

/// `np.fft.rfftfreq(n, d)`: i * (1 / (n * d)).
pub fn rfftfreq(n: usize, d: f64) -> Vec<f64> {
    let val = 1.0 / (n as f64 * d);
    (0..n / 2 + 1).map(|i| i as f64 * val).collect()
}

/// `np.linspace(start, stop, num)` (endpoint, double precision).
pub fn linspace(start: f64, stop: f64, num: usize) -> Vec<f64> {
    if num == 0 {
        return vec![];
    }
    let div = num - 1;
    let delta = stop - start;
    let mut y: Vec<f64> = (0..num).map(|k| k as f64).collect();
    if div > 0 {
        let step = delta / div as f64;
        if step == 0.0 {
            for v in &mut y {
                *v = *v / div as f64 * delta;
            }
        } else {
            for v in &mut y {
                *v *= step;
            }
        }
    } else {
        for v in &mut y {
            *v *= delta;
        }
    }
    for v in &mut y {
        *v += start;
    }
    if num > 1 {
        y[num - 1] = stop;
    }
    y
}

/// `np.geomspace(start, stop, num)` for positive start and stop: 10 ** linspace(log10 start, log10 stop), the end
/// points set to start and stop themselves.
pub fn geomspace(start: f64, stop: f64, num: usize) -> Vec<f64> {
    let mut y: Vec<f64> = linspace(start.log10(), stop.log10(), num).into_iter().map(|v| 10f64.powf(v)).collect();
    if num > 0 {
        y[0] = start;
        if num > 1 {
            y[num - 1] = stop;
        }
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    /// numpy's own sums, means and percentiles (tools\\parity\\dump.py np) of default_rng(n).random(n), made here again.
    #[test]
    fn reductions_are_numpys() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/np.json");
        let fx: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).expect("fixtures/np.json")).unwrap();
        let qs: Vec<f64> = fx["q"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        for case in fx["cases"].as_array().unwrap() {
            let n = case["n"].as_u64().unwrap() as usize;
            let mut r = crate::rng::Pcg64::new(n as u128);
            let x: Vec<f64> = (0..n).map(|_| r.next_f64()).collect();
            let x32: Vec<f32> = x.iter().map(|&v| v as f32).collect();
            let f = |k: &str| case[k].as_f64().unwrap();
            assert_eq!(sum(&x32), f("sum32") as f32, "sum32 n={n}");
            assert_eq!(sum(&x), f("sum64"), "sum64 n={n}");
            assert_eq!(mean_f32(&x32), f("mean32") as f32, "mean32 n={n}");
            assert_eq!(mean_f64(&x), f("mean64"), "mean64 n={n}");
            for (k, &q) in qs.iter().enumerate() {
                assert_eq!(percentile(&x32, q), case["pct32"][k].as_f64().unwrap() as f32, "percentile f32 n={n} q={q}");
                assert_eq!(percentile(&x, q), case["pct64"][k].as_f64().unwrap(), "percentile f64 n={n} q={q}");
            }
        }
    }

    #[test]
    fn percentile_corner_cases() {
        assert_eq!(percentile(&[1.0f64, 2.0, 3.0, 4.0], 50.0), 2.5);
        assert_eq!(percentile(&[5.0f32], 98.0), 5.0);
        assert_eq!(percentile(&[1.0f64, 2.0], 100.0), 2.0);
        assert_eq!(percentile(&[3.0f64, 1.0, 2.0], 0.0), 1.0);
        assert!(percentile(&[1.0f64, f64::NAN], 50.0).is_nan());
    }

    #[test]
    fn spaces_as_numpy_makes_them() {
        let e = geomspace(30.0, 16000.0, 130);
        assert_eq!((e[0], e[129]), (30.0, 16000.0));
        assert_eq!(rfftfreq(4096, 1.0 / 48000.0)[1], 11.71875);
        assert_eq!(linspace(0.0, 1.0, 5), vec![0.0, 0.25, 0.5, 0.75, 1.0]);
    }
}
