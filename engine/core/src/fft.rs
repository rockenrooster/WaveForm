//! numpy's real FFT: pocketfft's `rfftp` (numpy 2.5.5 vendors pocketfft at 33ae5dc), for the lengths used here (powers of
//! two: factors 4 and a 2 in front; Whisper's 400, forward: factors 4 and 5), read line by line: the twiddles worked out in
//! double precision as `sincos_2pibyn` does, the factors in its order, `radf5`/`radf4`/`radf2` forward and `radb4`/`radb2`
//! backward with the same operations in the same order. numpy runs these as plain IEEE arithmetic (its x86-64 baseline has no FMA), so the
//! spectra are numpy's to the bit (docs/RUST_PORT_PLAN.md 4.4).
//!
//! Which precision numpy works in is its loop order's choice, not the data's: `np.fft.rfft` of float32 runs the
//! float64 loop (its loops are listed double first, and the normalisation 1 is a Python int, so no float32 loop matches
//! exactly) and rounds the result to complex64: `rfft32` here. `np.fft.irfft` of complex64 runs the float32 loop (its
//! factor is a float32 1/n), but the engine only ever inverts complex128 spectra (a spectrum times a float64 filter).

use std::ops::{Add, Mul, Neg, Sub};

/// The float types numpy's FFT runs in.
pub trait Real: Copy + Default + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Neg<Output = Self> + PartialEq + Send + Sync {
    fn of(v: f64) -> Self;
}

impl Real for f32 {
    fn of(v: f64) -> f32 {
        v as f32
    }
}

impl Real for f64 {
    fn of(v: f64) -> f64 {
        v
    }
}

/// pocketfft's `sincos_2pibyn`: e^(2 pi i k / n) for k in 0..n, from two tables, in double precision.
struct SinCos2PiByN {
    n: usize,
    mask: usize,
    shift: usize,
    v1: Vec<(f64, f64)>,
    v2: Vec<(f64, f64)>,
}

impl SinCos2PiByN {
    fn calc(x: usize, n: usize, ang: f64) -> (f64, f64) {
        let mut x = x << 3;
        if x < 4 * n {
            if x < 2 * n {
                if x < n {
                    return ((x as f64 * ang).cos(), (x as f64 * ang).sin());
                }
                return (((2 * n - x) as f64 * ang).sin(), ((2 * n - x) as f64 * ang).cos());
            }
            x -= 2 * n;
            if x < n {
                return (-(x as f64 * ang).sin(), (x as f64 * ang).cos());
            }
            return (-((2 * n - x) as f64 * ang).cos(), ((2 * n - x) as f64 * ang).sin());
        }
        x = 8 * n - x;
        if x < 2 * n {
            if x < n {
                return ((x as f64 * ang).cos(), -(x as f64 * ang).sin());
            }
            return (((2 * n - x) as f64 * ang).sin(), -((2 * n - x) as f64 * ang).cos());
        }
        x -= 2 * n;
        if x < n {
            return (-(x as f64 * ang).sin(), -(x as f64 * ang).cos());
        }
        (-((2 * n - x) as f64 * ang).cos(), -((2 * n - x) as f64 * ang).sin())
    }

    fn new(n: usize) -> SinCos2PiByN {
        // 0.25L * pi / n in long double, which is double on Windows
        let ang = 0.25 * std::f64::consts::PI / n as f64;
        let nval = (n + 2) / 2;
        let mut shift = 1;
        while (1usize << shift) * (1usize << shift) < nval {
            shift += 1;
        }
        let mask = (1usize << shift) - 1;
        let mut v1 = vec![(1.0, 0.0); mask + 1];
        for (i, v) in v1.iter_mut().enumerate().skip(1) {
            *v = Self::calc(i, n, ang);
        }
        let mut v2 = vec![(1.0, 0.0); nval.div_ceil(mask + 1)];
        for (i, v) in v2.iter_mut().enumerate().skip(1) {
            *v = Self::calc(i * (mask + 1), n, ang);
        }
        SinCos2PiByN { n, mask, shift, v1, v2 }
    }

    /// The twiddle `idx` in the transform's precision: the product of two table entries in double, then rounded.
    fn get<T: Real>(&self, idx: usize) -> (T, T) {
        if 2 * idx <= self.n {
            let (x1, x2) = (self.v1[idx & self.mask], self.v2[idx >> self.shift]);
            return (T::of(x1.0 * x2.0 - x1.1 * x2.1), T::of(x1.0 * x2.1 + x1.1 * x2.0));
        }
        let idx = self.n - idx;
        let (x1, x2) = (self.v1[idx & self.mask], self.v2[idx >> self.shift]);
        (T::of(x1.0 * x2.0 - x1.1 * x2.1), -T::of(x1.0 * x2.1 + x1.1 * x2.0))
    }
}

struct Factor<T> {
    fct: usize,
    tw: Vec<T>,
}

/// A real FFT of one length (pocketfft's `rfftp`): `forward` gives FFTPACK's half-complex order
/// (r0, r1, i1, r2, i2, ...), `backward` takes it.
pub struct Rfft<T: Real> {
    length: usize,
    fact: Vec<Factor<T>>,
}

#[inline(always)]
fn pm<T: Real>(c: T, d: T) -> (T, T) {
    (c + d, c - d)
}

/// (a + ib) = conj(c + id) * (e + if)
#[inline(always)]
fn mulpm<T: Real>(c: T, d: T, e: T, f: T) -> (T, T) {
    (c * e + d * f, c * f - d * e)
}

impl<T: Real> Rfft<T> {
    pub fn new(length: usize) -> Rfft<T> {
        let mut fact: Vec<Factor<T>> = Vec::new();
        let mut len = length;
        while len.is_multiple_of(4) {
            fact.push(Factor { fct: 4, tw: Vec::new() });
            len >>= 2;
        }
        if len.is_multiple_of(2) {
            len >>= 1;
            fact.push(Factor { fct: 2, tw: Vec::new() });
            let last = fact.len() - 1;
            let (a, b) = (fact[0].fct, fact[last].fct);
            fact[0].fct = b;
            fact[last].fct = a;
        }
        while len.is_multiple_of(5) {
            fact.push(Factor { fct: 5, tw: Vec::new() });
            len /= 5;
        }
        assert!(len == 1 && length >= 2, "an FFT here has a length of twos and fives, not {length}");
        let twid = SinCos2PiByN::new(length);
        let mut l1 = 1;
        let nf = fact.len();
        for (k, f) in fact.iter_mut().enumerate() {
            let (ip, ido) = (f.fct, length / (l1 * f.fct));
            if k < nf - 1 {
                f.tw = vec![T::default(); (ip - 1) * (ido - 1)];
                for j in 1..ip {
                    for i in 1..=(ido - 1) / 2 {
                        let (r, im) = twid.get::<T>(j * l1 * i);
                        f.tw[(j - 1) * (ido - 1) + 2 * i - 2] = r;
                        f.tw[(j - 1) * (ido - 1) + 2 * i - 1] = im;
                    }
                }
            }
            l1 *= ip;
        }
        Rfft { length, fact }
    }

    pub fn len(&self) -> usize {
        self.length
    }

    pub fn is_empty(&self) -> bool {
        false
    }

    /// r2hc in place, unnormalised (numpy's forward transform). `scratch` holds `len()` values.
    pub fn forward(&self, c: &mut [T], scratch: &mut [T]) {
        let n = self.length;
        let (mut p1, mut p2): (&mut [T], &mut [T]) = (&mut c[..n], &mut scratch[..n]);
        let mut in_c = true;
        let mut l1 = n;
        let nf = self.fact.len();
        for k1 in 0..nf {
            let k = nf - k1 - 1;
            let ip = self.fact[k].fct;
            let ido = n / l1;
            l1 /= ip;
            let pass = match ip {
                5 => radf5,
                4 => radf4,
                _ => radf2,
            };
            pass(ido, l1, p1, p2, &self.fact[k].tw);
            std::mem::swap(&mut p1, &mut p2);
            in_c = !in_c;
        }
        if !in_c {
            p2.copy_from_slice(p1);
        }
    }

    /// hc2r in place, each result times `fct` (numpy's inverse: fct = 1 / n in the transform's precision).
    pub fn backward(&self, c: &mut [T], scratch: &mut [T], fct: T) {
        let n = self.length;
        let (mut p1, mut p2): (&mut [T], &mut [T]) = (&mut c[..n], &mut scratch[..n]);
        let mut in_c = true;
        let mut l1 = 1;
        assert!(n.is_power_of_two(), "nothing here takes an FFT of {n} back");
        for f in &self.fact {
            let ip = f.fct;
            let ido = n / (ip * l1);
            if ip == 4 {
                radb4(ido, l1, p1, p2, &f.tw);
            } else {
                radb2(ido, l1, p1, p2, &f.tw);
            }
            std::mem::swap(&mut p1, &mut p2);
            in_c = !in_c;
            l1 *= ip;
        }
        // copy_and_norm: the result to c, times fct unless it is 1
        let one = T::of(1.0);
        if in_c {
            if fct != one {
                for v in p1.iter_mut() {
                    *v = fct * *v;
                }
            }
        } else if fct != one {
            for (d, s) in p2.iter_mut().zip(p1.iter()) {
                *d = fct * *s;
            }
        } else {
            p2.copy_from_slice(p1);
        }
    }
}

fn radf2<T: Real>(ido: usize, l1: usize, cc: &[T], ch: &mut [T], wa: &[T]) {
    let cc_ = |a: usize, b: usize, c: usize| cc[a + ido * (b + l1 * c)];
    let chi = |a: usize, b: usize, c: usize| a + ido * (b + 2 * c);
    let wa_ = |x: usize, i: usize| wa[i + x * (ido - 1)];
    for k in 0..l1 {
        let (a, b) = pm(cc_(0, k, 0), cc_(0, k, 1));
        ch[chi(0, 0, k)] = a;
        ch[chi(ido - 1, 1, k)] = b;
    }
    if ido & 1 == 0 {
        for k in 0..l1 {
            ch[chi(0, 1, k)] = -cc_(ido - 1, k, 1);
            ch[chi(ido - 1, 0, k)] = cc_(ido - 1, k, 0);
        }
    }
    if ido <= 2 {
        return;
    }
    for k in 0..l1 {
        let mut i = 2;
        while i < ido {
            let ic = ido - i;
            let (tr2, ti2) = mulpm(wa_(0, i - 2), wa_(0, i - 1), cc_(i - 1, k, 1), cc_(i, k, 1));
            let (a, b) = pm(cc_(i - 1, k, 0), tr2);
            ch[chi(i - 1, 0, k)] = a;
            ch[chi(ic - 1, 1, k)] = b;
            let (a, b) = pm(ti2, cc_(i, k, 0));
            ch[chi(i, 0, k)] = a;
            ch[chi(ic, 1, k)] = b;
            i += 2;
        }
    }
}

fn radf5<T: Real>(ido: usize, l1: usize, cc: &[T], ch: &mut [T], wa: &[T]) {
    let [tr11, ti11, tr12, ti12] = [0.309_016_994_374_947_45, 0.951_056_516_295_153_5, -0.809_016_994_374_947_5, 0.587_785_252_292_473_1].map(T::of);
    let cc_ = |a: usize, b: usize, c: usize| cc[a + ido * (b + l1 * c)];
    let chi = |a: usize, b: usize, c: usize| a + ido * (b + 5 * c);
    let wa_ = |x: usize, i: usize| wa[i + x * (ido - 1)];
    for k in 0..l1 {
        let (cr2, ci5) = pm(cc_(0, k, 4), cc_(0, k, 1));
        let (cr3, ci4) = pm(cc_(0, k, 3), cc_(0, k, 2));
        ch[chi(0, 0, k)] = cc_(0, k, 0) + cr2 + cr3;
        ch[chi(ido - 1, 1, k)] = cc_(0, k, 0) + tr11 * cr2 + tr12 * cr3;
        ch[chi(0, 2, k)] = ti11 * ci5 + ti12 * ci4;
        ch[chi(ido - 1, 3, k)] = cc_(0, k, 0) + tr12 * cr2 + tr11 * cr3;
        ch[chi(0, 4, k)] = ti12 * ci5 - ti11 * ci4;
    }
    for k in 0..l1 {
        for i in (2..ido).step_by(2) {
            let ic = ido - i;
            let turned = |b: usize| mulpm(wa_(b - 1, i - 2), wa_(b - 1, i - 1), cc_(i - 1, k, b), cc_(i, k, b));
            let [(r2, i2), (r3, i3), (r4, i4), (r5, i5)] = [1, 2, 3, 4].map(turned);
            // POCKETFFT_REARRANGE
            let (dr2, di5, di2, dr5) = (r2 + r5, r5 - r2, i2 + i5, i2 - i5);
            let (dr3, di4, di3, dr4) = (r3 + r4, r4 - r3, i3 + i4, i3 - i4);
            let (r1, i1) = (cc_(i - 1, k, 0), cc_(i, k, 0));
            ch[chi(i - 1, 0, k)] = r1 + dr2 + dr3;
            ch[chi(i, 0, k)] = i1 + di2 + di3;
            let (tr2, ti2) = (r1 + tr11 * dr2 + tr12 * dr3, i1 + tr11 * di2 + tr12 * di3);
            let (tr3, ti3) = (r1 + tr12 * dr2 + tr11 * dr3, i1 + tr12 * di2 + tr11 * di3);
            let (tr5, ti5) = (ti11 * dr5 + ti12 * dr4, ti11 * di5 + ti12 * di4);
            let (tr4, ti4) = (ti12 * dr5 - ti11 * dr4, ti12 * di5 - ti11 * di4);
            for (at, back, c, d) in [(i - 1, ic - 1, tr2, tr5), (i, ic, ti5, ti2)] {
                (ch[chi(at, 2, k)], ch[chi(back, 1, k)]) = pm(c, d);
            }
            for (at, back, c, d) in [(i - 1, ic - 1, tr3, tr4), (i, ic, ti4, ti3)] {
                (ch[chi(at, 4, k)], ch[chi(back, 3, k)]) = pm(c, d);
            }
        }
    }
}

fn radf4<T: Real>(ido: usize, l1: usize, cc: &[T], ch: &mut [T], wa: &[T]) {
    let hsqt2 = T::of(std::f64::consts::FRAC_1_SQRT_2); // pocketfft's 0.7071...L, a double on Windows
    let cc_ = |a: usize, b: usize, c: usize| cc[a + ido * (b + l1 * c)];
    let chi = |a: usize, b: usize, c: usize| a + ido * (b + 4 * c);
    let wa_ = |x: usize, i: usize| wa[i + x * (ido - 1)];
    for k in 0..l1 {
        let (tr1, x) = pm(cc_(0, k, 3), cc_(0, k, 1));
        ch[chi(0, 2, k)] = x;
        let (tr2, y) = pm(cc_(0, k, 0), cc_(0, k, 2));
        ch[chi(ido - 1, 1, k)] = y;
        let (a, b) = pm(tr2, tr1);
        ch[chi(0, 0, k)] = a;
        ch[chi(ido - 1, 3, k)] = b;
    }
    if ido & 1 == 0 {
        for k in 0..l1 {
            let ti1 = -hsqt2 * (cc_(ido - 1, k, 1) + cc_(ido - 1, k, 3));
            let tr1 = hsqt2 * (cc_(ido - 1, k, 1) - cc_(ido - 1, k, 3));
            let (a, b) = pm(cc_(ido - 1, k, 0), tr1);
            ch[chi(ido - 1, 0, k)] = a;
            ch[chi(ido - 1, 2, k)] = b;
            let (a, b) = pm(ti1, cc_(ido - 1, k, 2));
            ch[chi(0, 3, k)] = a;
            ch[chi(0, 1, k)] = b;
        }
    }
    if ido <= 2 {
        return;
    }
    for k in 0..l1 {
        let mut i = 2;
        while i < ido {
            let ic = ido - i;
            let (cr2, ci2) = mulpm(wa_(0, i - 2), wa_(0, i - 1), cc_(i - 1, k, 1), cc_(i, k, 1));
            let (cr3, ci3) = mulpm(wa_(1, i - 2), wa_(1, i - 1), cc_(i - 1, k, 2), cc_(i, k, 2));
            let (cr4, ci4) = mulpm(wa_(2, i - 2), wa_(2, i - 1), cc_(i - 1, k, 3), cc_(i, k, 3));
            let (tr1, tr4) = pm(cr4, cr2);
            let (ti1, ti4) = pm(ci2, ci4);
            let (tr2, tr3) = pm(cc_(i - 1, k, 0), cr3);
            let (ti2, ti3) = pm(cc_(i, k, 0), ci3);
            let (a, b) = pm(tr2, tr1);
            ch[chi(i - 1, 0, k)] = a;
            ch[chi(ic - 1, 3, k)] = b;
            let (a, b) = pm(ti1, ti2);
            ch[chi(i, 0, k)] = a;
            ch[chi(ic, 3, k)] = b;
            let (a, b) = pm(tr3, ti4);
            ch[chi(i - 1, 2, k)] = a;
            ch[chi(ic - 1, 1, k)] = b;
            let (a, b) = pm(tr4, ti3);
            ch[chi(i, 2, k)] = a;
            ch[chi(ic, 1, k)] = b;
            i += 2;
        }
    }
}

fn radb2<T: Real>(ido: usize, l1: usize, cc: &[T], ch: &mut [T], wa: &[T]) {
    let cc_ = |a: usize, b: usize, c: usize| cc[a + ido * (b + 2 * c)];
    let chi = |a: usize, b: usize, c: usize| a + ido * (b + l1 * c);
    let wa_ = |x: usize, i: usize| wa[i + x * (ido - 1)];
    let two = T::of(2.0);
    for k in 0..l1 {
        let (a, b) = pm(cc_(0, 0, k), cc_(ido - 1, 1, k));
        ch[chi(0, k, 0)] = a;
        ch[chi(0, k, 1)] = b;
    }
    if ido & 1 == 0 {
        for k in 0..l1 {
            ch[chi(ido - 1, k, 0)] = two * cc_(ido - 1, 0, k);
            ch[chi(ido - 1, k, 1)] = -two * cc_(0, 1, k);
        }
    }
    if ido <= 2 {
        return;
    }
    for k in 0..l1 {
        let mut i = 2;
        while i < ido {
            let ic = ido - i;
            let (a, tr2) = pm(cc_(i - 1, 0, k), cc_(ic - 1, 1, k));
            ch[chi(i - 1, k, 0)] = a;
            let (ti2, b) = pm(cc_(i, 0, k), cc_(ic, 1, k));
            ch[chi(i, k, 0)] = b;
            let (x, y) = mulpm(wa_(0, i - 2), wa_(0, i - 1), ti2, tr2);
            ch[chi(i, k, 1)] = x;
            ch[chi(i - 1, k, 1)] = y;
            i += 2;
        }
    }
}

fn radb4<T: Real>(ido: usize, l1: usize, cc: &[T], ch: &mut [T], wa: &[T]) {
    let sqrt2 = T::of(std::f64::consts::SQRT_2);
    let cc_ = |a: usize, b: usize, c: usize| cc[a + ido * (b + 4 * c)];
    let chi = |a: usize, b: usize, c: usize| a + ido * (b + l1 * c);
    let wa_ = |x: usize, i: usize| wa[i + x * (ido - 1)];
    let two = T::of(2.0);
    for k in 0..l1 {
        let (tr2, tr1) = pm(cc_(0, 0, k), cc_(ido - 1, 3, k));
        let tr3 = two * cc_(ido - 1, 1, k);
        let tr4 = two * cc_(0, 2, k);
        let (a, b) = pm(tr2, tr3);
        ch[chi(0, k, 0)] = a;
        ch[chi(0, k, 2)] = b;
        let (a, b) = pm(tr1, tr4);
        ch[chi(0, k, 3)] = a;
        ch[chi(0, k, 1)] = b;
    }
    if ido & 1 == 0 {
        for k in 0..l1 {
            let (ti1, ti2) = pm(cc_(0, 3, k), cc_(0, 1, k));
            let (tr2, tr1) = pm(cc_(ido - 1, 0, k), cc_(ido - 1, 2, k));
            ch[chi(ido - 1, k, 0)] = tr2 + tr2;
            ch[chi(ido - 1, k, 1)] = sqrt2 * (tr1 - ti1);
            ch[chi(ido - 1, k, 2)] = ti2 + ti2;
            ch[chi(ido - 1, k, 3)] = -sqrt2 * (tr1 + ti1);
        }
    }
    if ido <= 2 {
        return;
    }
    for k in 0..l1 {
        let mut i = 2;
        while i < ido {
            let ic = ido - i;
            let (tr2, tr1) = pm(cc_(i - 1, 0, k), cc_(ic - 1, 3, k));
            let (ti1, ti2) = pm(cc_(i, 0, k), cc_(ic, 3, k));
            let (tr4, ti3) = pm(cc_(i, 2, k), cc_(ic, 1, k));
            let (tr3, ti4) = pm(cc_(i - 1, 2, k), cc_(ic - 1, 1, k));
            let (a, cr3) = pm(tr2, tr3);
            ch[chi(i - 1, k, 0)] = a;
            let (b, ci3) = pm(ti2, ti3);
            ch[chi(i, k, 0)] = b;
            let (cr4, cr2) = pm(tr1, tr4);
            let (ci2, ci4) = pm(ti1, ti4);
            let (x, y) = mulpm(wa_(0, i - 2), wa_(0, i - 1), ci2, cr2);
            ch[chi(i, k, 1)] = x;
            ch[chi(i - 1, k, 1)] = y;
            let (x, y) = mulpm(wa_(1, i - 2), wa_(1, i - 1), ci3, cr3);
            ch[chi(i, k, 2)] = x;
            ch[chi(i - 1, k, 2)] = y;
            let (x, y) = mulpm(wa_(2, i - 2), wa_(2, i - 1), ci4, cr4);
            ch[chi(i, k, 3)] = x;
            ch[chi(i - 1, k, 3)] = y;
            i += 2;
        }
    }
}

/// `np.fft.rfft(x, n)`: x cut or padded with zeros to n, the spectrum as (re, im) pairs, n / 2 + 1 of them.
pub fn rfft<T: Real>(plan: &Rfft<T>, x: &[T], scratch: &mut Vec<T>) -> Vec<(T, T)> {
    let n = plan.len();
    let mut buf = vec![T::default(); n];
    let m = x.len().min(n);
    buf[..m].copy_from_slice(&x[..m]);
    scratch.resize(n, T::default());
    plan.forward(&mut buf, scratch);
    let mut out = Vec::with_capacity(n / 2 + 1);
    out.push((buf[0], T::default()));
    for k in 1..n / 2 {
        out.push((buf[2 * k - 1], buf[2 * k]));
    }
    out.push((buf[n - 1], T::default()));
    out
}

/// `np.fft.rfft` of a float32 signal: the float64 transform of it, each part rounded to float32 (complex64).
pub fn rfft32(plan: &Rfft<f64>, x: &[f32], scratch: &mut Vec<f64>) -> Vec<(f32, f32)> {
    let x64: Vec<f64> = x.iter().map(|&v| f64::from(v)).collect();
    rfft(plan, &x64, scratch).into_iter().map(|(re, im)| (re as f32, im as f32)).collect()
}

/// `np.fft.irfft(X, n)` for even n: X's first n / 2 + 1 values, 1 / n applied in the transform's precision.
pub fn irfft<T: Real>(plan: &Rfft<T>, spectrum: &[(T, T)], scratch: &mut Vec<T>) -> Vec<T> {
    let n = plan.len();
    let mut buf = vec![T::default(); n];
    buf[0] = spectrum[0].0;
    for k in 1..n / 2 {
        if k < spectrum.len() {
            buf[2 * k - 1] = spectrum[k].0;
            buf[2 * k] = spectrum[k].1;
        }
    }
    buf[n - 1] = if n / 2 < spectrum.len() { spectrum[n / 2].0 } else { T::default() };
    scratch.resize(n, T::default());
    plan.backward(&mut buf, scratch, T::of(1.0 / n as f64));
    buf
}

/// numpy's |z| of a complex64 (its AVX2 loop, which every value goes through): the larger part times
/// sqrt(fma(ratio, ratio, 1)), ratio = smaller / larger; 0 when both are 0.
pub fn cabs32(re: f32, im: f32) -> f32 {
    let (a, b) = (re.abs(), im.abs());
    if a.is_nan() || b.is_nan() {
        return if a.is_infinite() || b.is_infinite() { f32::INFINITY } else { f32::NAN };
    }
    let (larger, smaller) = if a >= b { (a, b) } else { (b, a) };
    if larger == 0.0 || smaller.is_infinite() {
        return if smaller.is_infinite() { f32::INFINITY } else { 0.0 };
    }
    let ratio = smaller / larger;
    ratio.mul_add(ratio, 1.0).sqrt() * larger
}

/// The same for a complex128.
pub fn cabs64(re: f64, im: f64) -> f64 {
    let (a, b) = (re.abs(), im.abs());
    if a.is_nan() || b.is_nan() {
        return if a.is_infinite() || b.is_infinite() { f64::INFINITY } else { f64::NAN };
    }
    let (larger, smaller) = if a >= b { (a, b) } else { (b, a) };
    if larger == 0.0 || smaller.is_infinite() {
        return if smaller.is_infinite() { f64::INFINITY } else { 0.0 };
    }
    let ratio = smaller / larger;
    ratio.mul_add(ratio, 1.0).sqrt() * larger
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv1a(data: &[u8]) -> u64 {
        data.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
    }

    fn bytes32(v: &[(f32, f32)]) -> Vec<u8> {
        v.iter().flat_map(|(a, b)| a.to_le_bytes().into_iter().chain(b.to_le_bytes())).collect()
    }

    fn bytes64(v: &[(f64, f64)]) -> Vec<u8> {
        v.iter().flat_map(|(a, b)| a.to_le_bytes().into_iter().chain(b.to_le_bytes())).collect()
    }

    /// numpy's spectra (tools\\parity\\dump.py fft) of default_rng(n).random(n), as float32 and as float64.
    #[test]
    fn spectra_are_numpys_to_the_bit() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/fft.json");
        let fx: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).expect("fixtures/fft.json")).unwrap();
        for case in fx["cases"].as_array().unwrap() {
            let n = case["n"].as_u64().unwrap() as usize;
            let mut r = crate::rng::Pcg64::new(n as u128);
            let x: Vec<f64> = (0..n).map(|_| r.next_f64()).collect();
            let x32: Vec<f32> = x.iter().map(|&v| v as f32).collect();
            let (p32, p64) = (Rfft::<f32>::new(n), Rfft::<f64>::new(n));
            let (mut s32, mut s64) = (Vec::new(), Vec::new());
            let (y32, y64) = (rfft32(&p64, &x32, &mut s64), rfft(&p64, &x, &mut s64));
            let want = |k: &str| case[k].as_str().unwrap().to_owned();
            assert_eq!(fnv1a(&bytes64(&y64)).to_string(), want("rfft64"), "rfft float64, n={n}");
            assert_eq!(fnv1a(&bytes32(&y32)).to_string(), want("rfft32"), "rfft float32 (the float64 loop, rounded), n={n}");
            let a32: Vec<u8> = y32.iter().flat_map(|&(re, im)| cabs32(re, im).to_le_bytes()).collect();
            assert_eq!(fnv1a(&a32).to_string(), want("abs32"), "abs of complex64, n={n}");
            let a64: Vec<u8> = y64.iter().flat_map(|&(re, im)| cabs64(re, im).to_le_bytes()).collect();
            assert_eq!(fnv1a(&a64).to_string(), want("abs64"), "abs of complex128, n={n}");
            if !n.is_power_of_two() {
                continue; // only ever taken forward
            }
            let b32: Vec<u8> = irfft(&p32, &y32, &mut s32).iter().flat_map(|v| v.to_le_bytes()).collect();
            assert_eq!(fnv1a(&b32).to_string(), want("irfft32"), "irfft float32, n={n}");
            let b64: Vec<u8> = irfft(&p64, &y64, &mut s64).iter().flat_map(|v| v.to_le_bytes()).collect();
            assert_eq!(fnv1a(&b64).to_string(), want("irfft64"), "irfft float64, n={n}");
        }
    }
}
