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
        let mut res = T::from_f64(-0.0);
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

/// `np.percentile(x, [q, ...])` of a float32 array: with q a list, numpy's weight is a float64 array, so the
/// interpolation runs in double (the two neighbours and their float32 difference read as doubles).
pub fn percentile_list_f32(x: &[f32], qs: &[f64]) -> Vec<f64> {
    let mut v = x.to_vec();
    qs.iter()
        .map(|&q| {
            let (lo, hi, gamma) = quantile_index(v.len(), q);
            let b = select(&mut v, hi);
            let a = if lo == hi { b } else { select(&mut v[..hi], lo) };
            let diff = f64::from(b - a);
            if gamma >= 0.5 { f64::from(b) - diff * (1.0 - gamma) } else { f64::from(a) + diff * gamma }
        })
        .collect()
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

/// np.exp of a float32: numpy's own AVX2 loop (Cody and Waite's reduction, a rational polynomial, fused multiply-adds),
/// which the C runtime's expf is not.
#[allow(clippy::excessive_precision)]
pub fn exp32(x: f32) -> f32 {
    const MAGIC: f32 = 12582912.0; // 1.5 x 2^23: adding and taking it away rounds to a whole number
    if x.is_nan() {
        return x;
    }
    if x >= 88.722_84 {
        return f32::INFINITY;
    }
    if x <= -103.972_084 {
        return 0.0;
    }
    let k = (x * std::f32::consts::LOG2_E + MAGIC) - MAGIC;
    let r = k.mul_add(-1.428_606_8e-6, k.mul_add(-6.931_457_5e-1, x));
    let top = [6.757_897e-3, 5.114_512e-2, 2.473_615_4e-1, 7.257_664_6e-1, 1.0].into_iter().fold(5.082_762_6e-4f32, |n, p| n.mul_add(r, p));
    let under = 2.159_509_4e-2f32.mul_add(r, -2.742_335_4e-1).mul_add(r, 1.0);
    // 2^k in two steps, so that a result under the smallest normal number is still rounded once
    let half = (k * 0.5).trunc();
    let two = |k: f32| f32::from_bits(((k as i32 + 127) as u32) << 23);
    top / under * two(half) * two(k - half)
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

// ---------------------------------------------------------------------------------------------------- dot, convolve

/// OpenBLAS's Haswell `ddot` (numpy's float64 `dot` of two contiguous vectors, as `np.convolve` calls it for every
/// output): blocks of 16 in four 4-lane accumulators with FMA, those added lane by lane as the kernel's assembly does,
/// then the rest one by one without FMA. Measured equal to numpy's on this machine (tools\parity: kernels of 12 to 61).
pub fn ddot(x: &[f64], y: &[f64]) -> f64 {
    #[cfg(target_arch = "x86_64")]
    if std::is_x86_feature_detected!("fma") {
        // SAFETY: the processor has FMA; the function only reads the slices.
        return unsafe { ddot_fma(x, y) };
    }
    ddot_lanes(x, y)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "fma,avx2")]
unsafe fn ddot_fma(x: &[f64], y: &[f64]) -> f64 {
    ddot_lanes(x, y)
}

#[inline(always)]
fn ddot_lanes(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len().min(y.len());
    let n1 = n & !15;
    let mut dot = 0.0f64;
    if n1 > 0 {
        let mut acc = [[0.0f64; 4]; 4];
        let mut i = 0;
        while i < n1 {
            for (r, lanes) in acc.iter_mut().enumerate() {
                for (l, a) in lanes.iter_mut().enumerate() {
                    let j = i + 4 * r + l;
                    *a = x[j].mul_add(y[j], *a);
                }
            }
            i += 16;
        }
        let h = |r: usize, l: usize| acc[r][l] + acc[r][l + 2];
        let (a0, a1) = (h(0, 0) + h(1, 0), h(0, 1) + h(1, 1));
        let (b0, b1) = (h(2, 0) + h(3, 0), h(2, 1) + h(3, 1));
        dot = (a0 + b0) + (a1 + b1);
    }
    for i in n1..n {
        dot += y[i] * x[i];
    }
    dot
}

/// OpenBLAS's Haswell `sdot`: blocks of 32 in four 8-lane float32 accumulators with FMA, added as its assembly adds
/// them; the rest's products (each a float32) summed in double, the block's sum added last, rounded to float32.
pub fn sdot(x: &[f32], y: &[f32]) -> f32 {
    #[cfg(target_arch = "x86_64")]
    if std::is_x86_feature_detected!("fma") {
        // SAFETY: the processor has FMA; the function only reads the slices.
        return unsafe { sdot_fma(x, y) };
    }
    sdot_lanes(x, y)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "fma,avx2")]
unsafe fn sdot_fma(x: &[f32], y: &[f32]) -> f32 {
    sdot_lanes(x, y)
}

#[inline(always)]
fn sdot_lanes(x: &[f32], y: &[f32]) -> f32 {
    let n = x.len().min(y.len());
    let n1 = n & !31;
    let mut mydot = 0.0f32;
    if n1 > 0 {
        let mut acc = [[0.0f32; 8]; 4];
        let mut i = 0;
        while i < n1 {
            for (r, lanes) in acc.iter_mut().enumerate() {
                for (l, a) in lanes.iter_mut().enumerate() {
                    let j = i + 8 * r + l;
                    *a = x[j].mul_add(y[j], *a);
                }
            }
            i += 32;
        }
        let h = |r: usize, l: usize| acc[r][l] + acc[r][l + 4];
        let c: [f32; 4] = std::array::from_fn(|l| (h(0, l) + h(1, l)) + (h(2, l) + h(3, l)));
        mydot = (c[0] + c[1]) + (c[2] + c[3]);
    }
    let mut dot = 0.0f64;
    for i in n1..n {
        dot += f64::from(y[i] * x[i]);
    }
    dot += f64::from(mydot);
    dot as f32
}

/// `np.convolve`'s modes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Valid,
    Same,
    Full,
}

/// The float types `np.convolve` is run in by the engine, with numpy's dot for each.
pub trait Dot: Float + Default {
    fn dot(x: &[Self], y: &[Self]) -> Self;
}

impl Dot for f64 {
    fn dot(x: &[f64], y: &[f64]) -> f64 {
        ddot(x, y)
    }
}

impl Dot for f32 {
    fn dot(x: &[f32], y: &[f32]) -> f32 {
        sdot(x, y)
    }
}

/// `np.convolve(a, v, mode)` with both in one float type (numpy converts both to their common type first): the longer
/// one runs along the reversed other one (`_pyarray_correlate`), each output a BLAS dot, but for a kernel of up to 11
/// values, which numpy's own loop does (`small_correlate`: from 0, one product after another, no FMA).
pub fn convolve<T: Dot>(a: &[T], v: &[T], mode: Mode) -> Vec<T> {
    let (a, v) = if v.len() > a.len() { (v, a) } else { (a, v) };
    assert!(!a.is_empty() && !v.is_empty(), "convolve of an empty array");
    let k: Vec<T> = v.iter().rev().copied().collect();
    let (n1, n2) = (a.len(), k.len());
    let (n_left, n_right, length) = match mode {
        Mode::Valid => (0, 0, n1 - n2 + 1),
        Mode::Same => (n2 / 2, n2 - n2 / 2 - 1, n1),
        Mode::Full => (n2 - 1, n2 - 1, n1 + n2 - 1),
    };
    let mut out = Vec::with_capacity(length);
    let (mut ip1, mut ip2, mut n) = (0usize, n_left, n2 - n_left);
    for _ in 0..n_left {
        out.push(T::dot(&a[ip1..ip1 + n], &k[ip2..ip2 + n]));
        n += 1;
        ip2 -= 1;
    }
    let middle = n1 - n2 + 1;
    if n <= 11 {
        for i in 0..middle {
            let mut s = T::ZERO;
            for m in 0..n {
                s = s + a[i + m] * k[ip2 + m];
            }
            out.push(s);
        }
        ip1 += middle;
    } else {
        for _ in 0..middle {
            out.push(T::dot(&a[ip1..ip1 + n], &k[ip2..ip2 + n]));
            ip1 += 1;
        }
    }
    for _ in 0..n_right {
        n -= 1;
        out.push(T::dot(&a[ip1..ip1 + n], &k[ip2..ip2 + n]));
        ip1 += 1;
    }
    out
}

// ------------------------------------------------------------------------------------------------ the rest of numpy

/// `np.cumsum` in the array's own precision: one after another.
pub fn cumsum<T: Float>(x: &[T]) -> Vec<T> {
    let mut s = T::ZERO;
    x.iter()
        .map(|&v| {
            s = s + v;
            s
        })
        .collect()
}

/// `np.concatenate([[0.0], np.cumsum(x)])` with x read as float64: the running sums the engine takes means from.
pub fn cumsum0(x: impl IntoIterator<Item = f64>) -> Vec<f64> {
    let mut s = 0.0;
    std::iter::once(0.0)
        .chain(x.into_iter().map(|v| {
            s += v;
            s
        }))
        .collect()
}

/// `np.median(x)`: the middle value, or the mean of the two middle values (their sum halved, in the array's precision).
/// NaN if any value is NaN. `x` is left reordered.
pub fn median_mut<T: Float>(x: &mut [T]) -> T {
    assert!(!x.is_empty(), "median of nothing");
    if x.iter().any(|v| v.is_nan()) {
        return T::from_f64(f64::NAN);
    }
    let n = x.len();
    let hi = select(x, n / 2);
    if n % 2 == 1 {
        return hi;
    }
    let lo = select(&mut x[..n / 2], n / 2 - 1);
    // mean of [lo, hi]: 0 + (-0 + lo + hi), divided by 2
    (T::ZERO + ((T::from_f64(-0.0) + lo) + hi)) * T::from_f64(0.5)
}

pub fn median<T: Float>(x: &[T]) -> T {
    median_mut(&mut x.to_vec())
}

/// `np.interp(x, xp, fp)` (numpy's C loop): linear between the two points around x, fp's first and last outside.
pub fn interp(x: &[f64], xp: &[f64], fp: &[f64]) -> Vec<f64> {
    let n = xp.len();
    assert!(n > 0 && fp.len() == n, "interp: xp and fp");
    let (lval, rval) = (fp[0], fp[n - 1]);
    if n == 1 {
        return x
            .iter()
            .map(|&v| {
                if v < xp[0] {
                    lval
                } else if v > xp[0] {
                    rval
                } else {
                    fp[0]
                }
            })
            .collect();
    }
    let slopes: Option<Vec<f64>> = (n <= x.len()).then(|| (0..n - 1).map(|i| (fp[i + 1] - fp[i]) / (xp[i + 1] - xp[i])).collect());
    x.iter()
        .map(|&xv| {
            if xv.is_nan() {
                return xv;
            }
            if xv > xp[n - 1] {
                return rval;
            }
            if xv < xp[0] {
                return lval;
            }
            // the last j with xp[j] <= xv
            let j = xp.partition_point(|&p| p <= xv) - 1;
            if j == n - 1 || xp[j] == xv {
                return fp[j];
            }
            let slope = slopes.as_ref().map_or_else(|| (fp[j + 1] - fp[j]) / (xp[j + 1] - xp[j]), |s| s[j]);
            let mut r = slope * (xv - xp[j]) + fp[j];
            if r.is_nan() {
                r = slope * (xv - xp[j + 1]) + fp[j + 1];
                if r.is_nan() && fp[j] == fp[j + 1] {
                    r = fp[j];
                }
            }
            r
        })
        .collect()
}

/// `np.argmax`: the first largest (the first NaN when there is one).
pub fn argmax<T: Float>(x: &[T]) -> usize {
    let mut best = 0;
    for (i, &v) in x.iter().enumerate() {
        if v.is_nan() {
            return i;
        }
        if v > x[best] {
            best = i;
        }
    }
    best
}

/// `np.argmin`: the first smallest (the first NaN when there is one).
pub fn argmin<T: Float>(x: &[T]) -> usize {
    let mut best = 0;
    for (i, &v) in x.iter().enumerate() {
        if v.is_nan() {
            return i;
        }
        if v < x[best] {
            best = i;
        }
    }
    best
}

/// `np.pad(x, (before, after), mode="reflect")`: mirrored about the end values, which are not repeated.
pub fn pad_reflect<T: Copy>(x: &[T], before: usize, after: usize) -> Vec<T> {
    let n = x.len();
    assert!(n > 1 || (before == 0 && after == 0), "reflect needs two values");
    let at = |i: isize| -> T {
        let period = 2 * (n as isize - 1);
        let mut k = i.rem_euclid(period);
        if k >= n as isize {
            k = period - k;
        }
        x[k as usize]
    };
    (-(before as isize)..(n + after) as isize).map(at).collect()
}

/// `np.pad(x, (before, after), mode="edge")`.
pub fn pad_edge<T: Copy>(x: &[T], before: usize, after: usize) -> Vec<T> {
    let (first, last) = (x[0], x[x.len() - 1]);
    std::iter::repeat_n(first, before).chain(x.iter().copied()).chain(std::iter::repeat_n(last, after)).collect()
}

/// `np.pad(x, (before, after))` with zeros (mode "constant").
pub fn pad_zeros<T: Float>(x: &[T], before: usize, after: usize) -> Vec<T> {
    std::iter::repeat_n(T::ZERO, before).chain(x.iter().copied()).chain(std::iter::repeat_n(T::ZERO, after)).collect()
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

    fn fnv1a(data: &[u8]) -> String {
        data.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)).to_string()
    }

    fn bytes<T: Copy>(v: &[T]) -> Vec<u8> {
        // SAFETY: plain floats, read as their bytes
        unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), std::mem::size_of_val(v)) }.to_vec()
    }

    /// numpy's convolve, median, interp, cumsum and pad (tools\\parity\\dump.py np), to the bit.
    #[test]
    fn convolve_and_the_rest_are_numpys() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/np.json");
        let fx: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).expect("fixtures/np.json")).unwrap();
        for c in fx["convolve"].as_array().unwrap() {
            let (seed, n, k) = (c["seed"].as_u64().unwrap(), c["n"].as_u64().unwrap() as usize, c["k"].as_u64().unwrap() as usize);
            let mode = match c["mode"].as_str().unwrap() {
                "same" => Mode::Same,
                "valid" => Mode::Valid,
                _ => Mode::Full,
            };
            let mut r = crate::rng::Pcg64::new(u128::from(seed));
            let x: Vec<f64> = (0..n).map(|_| r.next_f64() * 2.0 - 1.0).collect();
            let v: Vec<f64> = (0..k).map(|_| r.next_f64()).collect();
            let got = if c["f32"].as_bool().unwrap() {
                let (x, v): (Vec<f32>, Vec<f32>) = (x.iter().map(|&a| a as f32).collect(), v.iter().map(|&a| a as f32).collect());
                let y = convolve(&x, &v, mode);
                assert_eq!(y.len() as u64, c["len"].as_u64().unwrap());
                fnv1a(&bytes(&y))
            } else {
                let y = convolve(&x, &v, mode);
                assert_eq!(y.len() as u64, c["len"].as_u64().unwrap());
                fnv1a(&bytes(&y))
            };
            assert_eq!(got, c["fnv"].as_str().unwrap(), "convolve seed {seed} n {n} k {k} {:?} f32 {}", mode, c["f32"]);
        }
        for m in fx["median"].as_array().unwrap() {
            let n = m["n"].as_u64().unwrap() as usize;
            let mut r = crate::rng::Pcg64::new(100 + n as u128);
            let x: Vec<f64> = (0..n).map(|_| r.next_f64() * 2.0 - 1.0).collect();
            let x32: Vec<f32> = x.iter().map(|&a| a as f32).collect();
            assert_eq!(median(&x), m["m64"].as_f64().unwrap(), "median f64 n={n}");
            assert_eq!(median(&x32), m["m32"].as_f64().unwrap() as f32, "median f32 n={n}");
        }
        let mut r = crate::rng::Pcg64::new(77);
        let fp: Vec<f64> = (0..1000).map(|_| r.next_f64() * 2.0 - 1.0).collect();
        let xp: Vec<f64> = (0..1000).map(|i| i as f64).collect();
        let pos: Vec<f64> = (0..2000).map(|i| (i as f64 * (60.0 / 30.0)).min(999.0)).collect();
        let pos2: Vec<f64> = (0..500).map(|i| (i as f64 * (60.0 / 25.0)).min(999.0)).collect();
        assert_eq!(fnv1a(&bytes(&interp(&pos, &xp, &fp))), fx["interp"][0].as_str().unwrap(), "interp 60 -> 30");
        assert_eq!(fnv1a(&bytes(&interp(&pos2, &xp, &fp))), fx["interp"][1].as_str().unwrap(), "interp 60 -> 25");
        assert_eq!(fnv1a(&bytes(&cumsum(&fp))), fx["cumsum"][0].as_str().unwrap(), "cumsum f64");
        let fp32: Vec<f32> = fp.iter().map(|&a| a as f32).collect();
        assert_eq!(fnv1a(&bytes(&cumsum(&fp32))), fx["cumsum"][1].as_str().unwrap(), "cumsum f32");
        assert_eq!(fnv1a(&bytes(&pad_reflect(&fp[..10], 4, 4))), fx["pad"][0].as_str().unwrap(), "pad reflect");
        assert_eq!(fnv1a(&bytes(&pad_edge(&fp[..10], 3, 5))), fx["pad"][1].as_str().unwrap(), "pad edge");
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

    #[test]
    fn exp_of_a_float32_is_numpys() {
        for (x, y) in [
            (3230204122, 1013087686),
            (3239026686, 956594491),
            (3245470894, 881939817),
            (3243571608, 903761248),
            (3243902182, 899821832),
            (3242403477, 917065883),
            (3229504971, 1016725246),
            (3247536324, 844738218),
            (3242750129, 913526265),
            (3229978024, 1014777426),
            (3231347524, 1006849273),
            (3237835963, 968781488),
            (3247117458, 854718532),
            (3243039110, 909685404),
            (3223674538, 1033540775),
            (3202345657, 1059409944),
            (3233507185, 993757580),
            (3246801573, 861732948),
            (3223027115, 1035231656),
            (3246790851, 862032195),
            (3254859650, 673729662),
            (3253706248, 702351917),
            (3250592981, 774092301),
            (3263992216, 214051027),
            (3261717186, 357140024),
            (1108956595, 1528693056),
            (3264886268, 131650152),
            (3250184667, 783440346),
            (0, 1065353216),
            (3199750636, 1060281066),
            (3212836864, 1052531377),
            (1065353216, 1076754517),
        ] {
            assert_eq!(exp32(f32::from_bits(x)).to_bits(), y, "exp({})", f32::from_bits(x));
        }
    }
}
