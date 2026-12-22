//! Where a song's beats are (Beats, beat_grid, beat_map): the one question the drop finder and the picture ask, each of its own
//! drums. The coherence scans run numpy's complex arithmetic as numpy runs it (measured): a complex64 product of a Python complex
//! and float32 times, a complex128 quotient by the periods (Smith's: times 1 / p), the C runtime's cos and sin, numpy's complex
//! pairwise sum and |z|.

use super::RATE;
use crate::fft::cabs64;
use crate::np;

/// (period, phase, step) in seconds; numpy keeps the phase float32.
pub type Grid = (f64, f32, f64);
/// (centre, period, phase, step) of one window's own beat.
pub type Piece = (f64, f64, f64, f64);

pub const MAP_WIN: f64 = 12.0;
pub const MAP_STEP: f64 = 4.0;
pub const MAP_HITS: usize = 20;

/// Python's float `%` (and numpy's remainder): fmod, moved into the divisor's sign; a zero takes its sign.
pub fn py_mod(a: f64, b: f64) -> f64 {
    let m = a % b;
    if m != 0.0 { if (b < 0.0) != (m < 0.0) { m + b } else { m } } else { 0.0f64.copysign(b) }
}

pub fn py_mod32(a: f32, b: f32) -> f32 {
    let m = a % b;
    if m != 0.0 { if (b < 0.0) != (m < 0.0) { m + b } else { m } } else { 0.0f32.copysign(b) }
}

/// numpy's complex pairwise sum (loops_utils.h.src): 4 complex accumulators in blocks of up to 64, halves above that.
fn cpairwise<T: np::Float>(re: &[T], im: &[T]) -> (T, T) {
    let count = re.len();
    let n = 2 * count;
    if n < 8 {
        let (mut rr, mut ri) = (T::from_f64(-0.0), T::from_f64(-0.0));
        for i in 0..count {
            rr = rr + re[i];
            ri = ri + im[i];
        }
        (rr, ri)
    } else if n <= 128 {
        let mut r = [re[0], im[0], re[1], im[1], re[2], im[2], re[3], im[3]];
        let mut i = 8;
        while i < n - (n % 8) {
            let c = i / 2;
            for k in 0..4 {
                r[2 * k] = r[2 * k] + re[c + k];
                r[2 * k + 1] = r[2 * k + 1] + im[c + k];
            }
            i += 8;
        }
        let mut rr = (r[0] + r[2]) + (r[4] + r[6]);
        let mut ri = (r[1] + r[3]) + (r[5] + r[7]);
        while i < n {
            rr = rr + re[i / 2];
            ri = ri + im[i / 2];
            i += 2;
        }
        (rr, ri)
    } else {
        let mut n2 = n / 2;
        n2 -= n2 % 8;
        let c2 = n2 / 2;
        let (a, b) = cpairwise(&re[..c2], &im[..c2]);
        let (c, d) = cpairwise(&re[c2..], &im[c2..]);
        (a + c, b + d)
    }
}

/// `z.sum()` of a complex array: 0 + the pairwise sum.
pub fn csum<T: np::Float>(re: &[T], im: &[T]) -> (T, T) {
    let (a, b) = cpairwise(re, im);
    (T::ZERO + a, T::ZERO + b)
}

/// `(4j * pi) * x` of a float32 array: a weak Python complex times float32 makes complex64, its imaginary part
/// f32(4 pi) * x rounded once.
fn im32(x: f32) -> f32 {
    (4.0 * std::f64::consts::PI) as f32 * x
}

/// `(w * exp(i theta)).sum()` and |that| for one period, theta_j = imag_j * (1 / p) (complex128), w float32.
fn coherence_one(imag: &[f64], w: &[f32], p: f64, re: &mut Vec<f64>, im: &mut Vec<f64>) -> (f64, f64) {
    let scl = 1.0 / p;
    re.clear();
    im.clear();
    for (&v, &wj) in imag.iter().zip(w) {
        let theta = v * scl;
        re.push(f64::from(wj) * theta.cos());
        im.push(f64::from(wj) * theta.sin());
    }
    csum(re, im)
}

/// The coherence of hits at t (weights w) on the eighth notes of each period: |sum w e^(4 pi i t / p)| / sum w, and the
/// sum itself. `imag`: each hit's 4 pi (t - origin) as numpy has it in the precision it is in.
fn scan(imag: &[f64], w: &[f32], ps: &[f64], wsum: f64) -> (Vec<f64>, Vec<(f64, f64)>) {
    let (mut re, mut im) = (Vec::with_capacity(w.len()), Vec::with_capacity(w.len()));
    let mut coh = Vec::with_capacity(ps.len());
    let mut zs = Vec::with_capacity(ps.len());
    for &p in ps {
        let z = coherence_one(imag, w, p, &mut re, &mut im);
        coh.push(cabs64(z.0, z.1) / wsum);
        zs.push(z);
    }
    (coh, zs)
}

/// `np.arange(start, stop, step)` of floats: its length rounded up, then start + i * (the second value - start).
pub fn arange(start: f64, stop: f64, step: f64) -> Vec<f64> {
    let len = ((stop - start) / step).ceil().max(0.0) as usize;
    let mut out = Vec::with_capacity(len);
    if len > 0 {
        out.push(start);
    }
    if len > 1 {
        let second = start + step;
        out.push(second);
        let delta = second - start;
        for i in 2..len {
            out.push(start + i as f64 * delta);
        }
    }
    out
}

/// Python's `round(x)` of a float: the nearest whole number, halves to even.
fn py_round(x: f64) -> f64 {
    x.round_ties_even()
}

/// The song's beat from its drum hits (rows of frame, strength, ...): (period, phase, step) in seconds, or None when the hits keep
/// no steady tempo. A hit is on the beat when (time - phase) is a whole number of steps.
///
/// The 38 songs of December 2026 are all at one fixed, whole tempo each (102 to 150 BPM), and every drop the owner confirmed by
/// ear sits on a beat of it, to a frame: drops of one song are whole beats apart, mostly whole bars. That makes the grid the
/// surest way to tell the drop's kick from the pick-up notes of the fill before it, which are an eighth or a sixteenth off it
/// (Cosmic 0:26.6 against 0:26.8, Velvet Eclipse 1:19.9 against 1:19.7).
///
/// - period: found by how well the hits line up on its eighth notes, scanned from 80 to 200 BPM; a tempo within 0.04 BPM of a
///   whole or half one is that one.
/// - phase: of the two eighths, the beat is the one that holds the hard hits (strength cubed: right on 37 of the 38; the 38th has
///   them on both alike, and for a song like that step is the eighth: either may be the beat).
pub fn beat_grid(hits: &[[f32; 4]], fps: usize) -> Option<Grid> {
    let h: Vec<&[f32; 4]> = hits.iter().filter(|r| r[1] >= 0.6).collect();
    if h.len() < 40 {
        return None;
    }
    let t: Vec<f32> = h.iter().map(|r| r[0] / fps as f32).collect();
    let w: Vec<f32> = h.iter().map(|r| if 1.5 < r[1] { 1.5 } else { r[1] }).collect();
    let wsum = f64::from(np::sum(&w));
    let imag: Vec<f64> = t.iter().map(|&x| f64::from(im32(x))).collect();
    let ps = arange(0.30, 0.75, 0.00005);
    let (coh, _) = scan(&imag, &w, &ps, wsum);
    let p0 = ps[np::argmax(&coh)];
    let fine = arange(p0 - 0.0001, p0 + 0.0001, 0.000005);
    let (cf, _) = scan(&imag, &w, &fine, wsum);
    let mut p = fine[np::argmax(&cf)];
    let top = cf.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if top < 0.35 {
        return None;
    }
    let bpm = 60.0 / p;
    if (bpm - py_round(bpm * 2.0) / 2.0).abs() < 0.04 {
        p = 60.0 / (py_round(bpm * 2.0) / 2.0);
    }
    // the eighths' phase: the complex64 sum of w e^(4 pi i t / P) (a weak P: complex64 throughout, CRT cosf and sinf)
    let p32 = p as f32;
    let scl32 = 1.0f32 / p32;
    let (mut re, mut im) = (Vec::with_capacity(t.len()), Vec::with_capacity(t.len()));
    for (&x, &wj) in t.iter().zip(&w) {
        let theta = im32(x) * scl32;
        re.push(wj * theta.cos());
        im.push(wj * theta.sin());
    }
    let z = csum(&re, &im);
    let half = (p / 2.0) as f32;
    let ph8 = py_mod32(z.1.atan2(z.0) / (2.0 * std::f64::consts::PI) as f32, 1.0) * half;
    let k: Vec<&[f32; 4]> = hits.iter().filter(|r| r[1] >= 0.7).collect();
    let tk: Vec<f32> = k.iter().map(|r| r[0] / fps as f32).collect();
    let wk: Vec<f32> = k.iter().map(|r| r[1].powf(3.0)).collect();
    let on: Vec<f64> = [0.0, 1.0]
        .iter()
        .map(|&c| {
            let shift = (c * p / 2.0) as f32;
            let m: Vec<f32> = tk
                .iter()
                .zip(&wk)
                .map(|(&x, &wj)| {
                    let d = (py_mod32(x - ph8 - shift + half, p32) - half).abs();
                    if d < 0.05f32 { wj } else { 0.0 }
                })
                .collect();
            f64::from(np::sum(&m))
        })
        .collect();
    let (hi, lo) = (on[0].max(on[1]), on[0].min(on[1]));
    let step = if hi >= 1.5 * lo { p } else { p / 2.0 };
    let ph = py_mod32(ph8 + if on[0] >= on[1] { 0.0 } else { (p / 2.0) as f32 }, step as f32);
    Some((p, ph, step))
}

/// Where a song's beats are: offset(t) is how far moment t (seconds) is from the nearest beat, on(t, tol) whether it is within tol
/// of one. The one question the drop finder (on its drum hits) and the picture (motion::hit_table, on its own) ask; each asks it
/// of its own drums' beat (beat_map). Where nothing steady says where the beats are, every moment is on one: the beat then decides
/// nothing, and the transients alone do.
///
/// A steady song has one grid that holds everywhere. For a song whose tempo moves, each window has its own beat, MAP_STEP apart: a
/// moment takes the window centred nearest it, and a window with no clear beat of its own says nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Beats {
    pub grid: Option<Grid>,
    pub pieces: Option<Vec<Option<Piece>>>,
    pub start: f64,
}

impl Beats {
    /// Seconds from t to the nearest beat, signed; None where the beat is not known.
    pub fn offset(&self, t: f64) -> Option<f64> {
        match &self.pieces {
            None => {
                let (_, ph, step) = self.grid?;
                Some(py_mod(t - f64::from(ph) + step / 2.0, step) - step / 2.0)
            }
            Some(pieces) => {
                let k = (((t - self.start) / MAP_STEP).round_ties_even() as i64).clamp(0, pieces.len() as i64 - 1) as usize;
                let (_, _, ph, step) = pieces[k]?;
                Some(py_mod(t - ph + step / 2.0, step) - step / 2.0)
            }
        }
    }

    pub fn on(&self, t: f64, tol: f64) -> bool {
        self.offset(t).is_none_or(|d| d.abs() <= tol)
    }
}

/// The beat of these drum hits (rows of frame, strength, ...) at fps, for any moment of the song.
///
/// A steady song (all 38 of December 2026: one fixed tempo each) keeps its one grid (beat_grid) everywhere. The tempo is taken to
/// move when, in windows of MAP_WIN seconds every MAP_STEP, at least two that hold a clear beat do not sit on that grid: their
/// eighth notes drift from it by more than 25 ms, or they hold a beat of another period much better than the grid's. Then each
/// window has its own beat (local_beats): its period from a scan near the window before's (a half or double tempo is not taken for
/// a change), its phase where its hard hits are, kept on the same eighth as the window before unless its own hits say clearly
/// otherwise. A window with too few hits or no clear beat says nothing: there the transients alone decide. Nothing is ever added
/// on a beat where there is no hit: the map only says where the beats are.
pub fn beat_map(hits: &[[f32; 4]], fps: usize) -> Beats {
    let g = if hits.is_empty() { None } else { beat_grid(hits, fps) };
    let h: Vec<&[f32; 4]> = hits.iter().filter(|r| r[1] >= 0.6).collect();
    if h.len() < 40 {
        return Beats { grid: g, pieces: None, start: 0.0 };
    }
    let t: Vec<f32> = h.iter().map(|r| r[0] / fps as f32).collect();
    let w: Vec<f32> = h.iter().map(|r| if 1.5 < r[1] { 1.5 } else { r[1] }).collect();
    let start = f64::from(t[0] + (MAP_WIN / 2.0) as f32); // float32: t[0] + MAP_WIN / 2 in numpy
    let last = f64::from(t[t.len() - 1]) - MAP_WIN / 2.0;
    let centres = arange(start, (if last > start { last } else { start }) + 1e-9, MAP_STEP);
    let in_window = |c: f64| -> Vec<usize> { (0..t.len()).filter(|&i| (f64::from(t[i]) - c).abs() < MAP_WIN / 2.0).collect() };
    if let Some((p, ph, _)) = g {
        let full = arange(0.30, 0.75, 0.001);
        let mut off = 0;
        for &c in &centres {
            let sel = in_window(c);
            if sel.len() < MAP_HITS {
                continue;
            }
            let ws: Vec<f32> = sel.iter().map(|&i| w[i]).collect();
            let wsum = f64::from(np::sum(&ws)).max(1e-9);
            // on the grid's own period, origin its float32 phase: t - ph in float32, complex64
            let imag: Vec<f64> = sel.iter().map(|&i| f64::from(im32(t[i] - ph))).collect();
            let (sg, z) = scan(&imag, &ws, &[p], wsum);
            if sg[0] >= 0.35 {
                let ang = z[0].1.atan2(z[0].0);
                off += usize::from((ang / (2.0 * std::f64::consts::PI) * p / 2.0).abs() > 0.025);
                continue;
            }
            // another tempo, origin the window's centre (float64): complex128
            let imag: Vec<f64> = sel.iter().map(|&i| 4.0 * std::f64::consts::PI * (f64::from(t[i]) - c)).collect();
            let (coh, _) = scan(&imag, &ws, &full, wsum);
            let j = np::argmax(&coh);
            let other = [0.5, 2.0 / 3.0, 1.0, 1.5, 2.0].iter().map(|r| (full[j] / p - r).abs()).fold(f64::INFINITY, f64::min) > 0.03;
            off += usize::from(coh[j] >= 0.65 && coh[j] >= sg[0] + 0.25 && other);
        }
        if off < 2 {
            return Beats { grid: g, pieces: None, start: 0.0 };
        }
    }
    let mut pieces = local_beats(hits, fps, &t, &w, &centres, g);
    // a window's beat counts when a neighbour's agrees; as Python does it, in place: the one before is already decided
    for i in 0..pieces.len() {
        let near: Vec<Piece> = pieces[i.saturating_sub(1)..i].iter().chain(pieces.get(i + 1..i + 2).unwrap_or(&[])).flatten().copied().collect();
        if let Some(p) = pieces[i]
            && !near.iter().any(|q| (q.1 / p.1 - 1.0).abs() < 0.04)
        {
            pieces[i] = None;
        }
    }
    if pieces.iter().all(Option::is_none) {
        return Beats { grid: g, pieces: None, start: 0.0 };
    }
    Beats { grid: g, pieces: Some(pieces), start }
}

/// Each window's own beat, or None where it has none clear (beat_map).
fn local_beats(hits: &[[f32; 4]], fps: usize, t: &[f32], w: &[f32], centres: &[f64], g: Option<Grid>) -> Vec<Option<Piece>> {
    let k: Vec<&[f32; 4]> = hits.iter().filter(|r| r[1] >= 0.7).collect();
    let tk: Vec<f32> = k.iter().map(|r| r[0] / fps as f32).collect();
    let wk: Vec<f32> = k.iter().map(|r| r[1].powf(3.0)).collect();
    let mut pieces = Vec::with_capacity(centres.len());
    let mut prev: Option<Piece> = None;
    for &c in centres {
        let sel: Vec<usize> = (0..t.len()).filter(|&i| (f64::from(t[i]) - c).abs() < MAP_WIN / 2.0).collect();
        if sel.len() < MAP_HITS {
            pieces.push(None);
            continue;
        }
        let ws: Vec<f32> = sel.iter().map(|&i| w[i]).collect();
        let wsum = f64::from(np::sum(&ws)).max(1e-9);
        let imag: Vec<f64> = sel.iter().map(|&i| 4.0 * std::f64::consts::PI * (f64::from(t[i]) - c)).collect();
        let reference = prev.map(|p| p.1).or(g.map(|g| g.0));
        let mut ps = match reference {
            Some(r) => arange(0.88 * r, 1.12 * r, 0.0005),
            None => arange(0.30, 0.75, 0.0005),
        };
        let (mut coh, _) = scan(&imag, &ws, &ps, wsum);
        let top = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if let Some(r) = reference
            && top(&coh) < 0.35
        {
            ps = arange(0.30, 0.75, 0.0005);
            coh = scan(&imag, &ws, &ps, wsum).0;
            let octave: Vec<f64> = ps
                .iter()
                .zip(&coh)
                .map(|(&p, &v)| {
                    let near = [0.5, 2.0 / 3.0, 1.0, 1.5, 2.0].iter().map(|q| (p / r - q).abs()).fold(f64::INFINITY, f64::min) < 0.03;
                    if near { v } else { 0.0 }
                })
                .collect();
            if top(&octave) >= 0.8 * top(&coh) {
                coh = octave;
            }
        }
        if top(&coh) < 0.5 {
            pieces.push(None);
            continue;
        }
        let p0 = ps[np::argmax(&coh)];
        let fine = arange(p0 - 0.0005, p0 + 0.0005, 0.00002);
        let (cf, zf) = scan(&imag, &ws, &fine, wsum);
        let best = np::argmax(&cf);
        let p = fine[best];
        let ph8 = c + py_mod(zf[best].1.atan2(zf[best].0) / (2.0 * std::f64::consts::PI), 1.0) * (p / 2.0);
        let on: Vec<f64> = [0.0, 1.0]
            .iter()
            .map(|&e| {
                let m: Vec<f32> = tk
                    .iter()
                    .zip(&wk)
                    .filter(|(x, _)| (f64::from(**x) - c).abs() < MAP_WIN / 2.0)
                    .map(|(&x, &wj)| {
                        let d = (py_mod(f64::from(x) - ph8 - e * p / 2.0 + p / 2.0, p) - p / 2.0).abs();
                        if d < 0.05 { wj } else { 0.0 }
                    })
                    .collect();
                f64::from(np::sum(&m))
            })
            .collect();
        let step = match g {
            Some(g) => {
                if g.2 > 0.75 * g.0 {
                    p
                } else {
                    p / 2.0
                }
            }
            None => {
                if on[0].max(on[1]) >= 1.5 * on[0].min(on[1]) {
                    p
                } else {
                    p / 2.0
                }
            }
        };
        let mut ph = py_mod(ph8 + if on[0] >= on[1] { 0.0 } else { p / 2.0 }, step);
        let reference = match prev {
            Some(q) if (p / q.1 - 1.0).abs() < 0.06 => Some(q),
            _ => g.filter(|g| (p / g.0 - 1.0).abs() < 0.03).map(|g| (c, g.0, f64::from(g.1), g.2)),
        };
        if let Some(r) = reference
            && step == p
        {
            let was = r.2 + ((c - r.2) / r.3).round_ties_even() * r.3;
            let d = py_mod(ph - was + step / 2.0, step) - step / 2.0;
            if d.abs() > step / 4.0 {
                ph = py_mod(ph + p / 2.0, step);
            }
        }
        prev = Some((c, p, ph, step));
        pieces.push(prev);
    }
    pieces
}

/// The beat of the picture's drum hits, worked out on RATE's frames.
pub fn picture_beats(hits: &[[f32; 6]]) -> Beats {
    if hits.is_empty() {
        return Beats::default();
    }
    let rows: Vec<[f32; 4]> =
        hits.iter().map(|h| [super::frame_at(f64::from(h[0]).round_ties_even() as i64, super::FINE, RATE) as f32, h[1], h[2], h[3]]).collect();
    beat_map(&rows, RATE)
}
