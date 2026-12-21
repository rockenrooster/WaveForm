//! Pictures as Pillow holds them, and Pillow 13's own operations on them, ported from its C code (libImaging), not
//! approximated: Resample.c, BoxBlur.c, Convert.c's RGB to L, AlphaComposite.c, Paste.c, Crop.c. The same bytes out.

use rayon::prelude::*;

/// 8 bits a channel, rows from the top: 1 channel (L), 3 (RGB) or 4 (RGBA).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Img {
    pub w: usize,
    pub h: usize,
    pub c: usize,
    pub px: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    Box,
    Bicubic,
    Lanczos,
}

impl Filter {
    fn support(self) -> f64 {
        match self {
            Filter::Box => 0.5,
            Filter::Bicubic => 2.0,
            Filter::Lanczos => 3.0,
        }
    }

    fn at(self, x: f64) -> f64 {
        fn sinc(x: f64) -> f64 {
            if x == 0.0 {
                return 1.0;
            }
            let x = x * std::f64::consts::PI;
            x.sin() / x
        }
        match self {
            Filter::Box => f64::from(u8::from(x > -0.5 && x <= 0.5)),
            Filter::Bicubic => {
                const A: f64 = -0.5;
                let x = x.abs();
                if x < 1.0 {
                    ((A + 2.0) * x - (A + 3.0)) * x * x + 1.0
                } else if x < 2.0 {
                    (((x - 5.0) * x + 8.0) * x - 4.0) * A
                } else {
                    0.0
                }
            }
            Filter::Lanczos => {
                if (-3.0..3.0).contains(&x) {
                    sinc(x) * sinc(x / 3.0)
                } else {
                    0.0
                }
            }
        }
    }
}

const PRECISION_BITS: u32 = 32 - 8 - 2;

fn clip8(v: i32) -> u8 {
    (v >> PRECISION_BITS).clamp(0, 255) as u8
}

struct Coeffs {
    ksize: usize,
    bounds: Vec<(usize, usize)>, // the first source pixel and how many
    kk: Vec<i32>,
}

/// precompute_coeffs and normalize_coeffs_8bpc over the whole side (box 0..in_size).
fn coeffs(in_size: usize, out_size: usize, filter: Filter) -> Coeffs {
    let scale = f64::from(in_size as f32 - 0.0f32) / out_size as f64;
    let filterscale = scale.max(1.0);
    let support = filter.support() * filterscale;
    let ksize = support.ceil() as usize * 2 + 1;
    let inv = 1.0 / filterscale;
    let mut bounds = Vec::with_capacity(out_size);
    let mut kk = vec![0i32; out_size * ksize];
    let mut k = vec![0f64; ksize];
    for xx in 0..out_size {
        let center = 0.0 + (xx as f64 + 0.5) * scale;
        let xmin = ((center - support + 0.5) as i64).max(0) as usize;
        let xmax = ((center + support + 0.5) as i64).min(in_size as i64) as usize - xmin;
        let mut ww = 0.0;
        for (x, slot) in k.iter_mut().enumerate().take(xmax) {
            let w = filter.at(((x + xmin) as f64 - center + 0.5) * inv);
            *slot = w;
            ww += w;
        }
        for (x, &v) in k.iter().enumerate().take(xmax) {
            let v = if ww != 0.0 { v / ww } else { v };
            let one = f64::from(1i32 << PRECISION_BITS);
            kk[xx * ksize + x] = if v < 0.0 { (-0.5 + v * one) as i32 } else { (0.5 + v * one) as i32 };
        }
        bounds.push((xmin, xmax));
    }
    Coeffs { ksize, bounds, kk }
}

fn horizontal(src: &Img, first: usize, rows: usize, w: usize, co: &Coeffs) -> Img {
    let c = src.c;
    let mut out = Img { w, h: rows, c, px: vec![0; w * rows * c] };
    out.px.par_chunks_mut(w * c).enumerate().for_each(|(y, line)| {
        let row = &src.px[(y + first) * src.w * c..(y + first + 1) * src.w * c];
        for (xx, (&(xmin, n), o)) in co.bounds.iter().zip(line.chunks_exact_mut(c)).enumerate() {
            let k = &co.kk[xx * co.ksize..xx * co.ksize + n];
            let from = &row[xmin * c..(xmin + n) * c];
            let mut ss = [1i32 << (PRECISION_BITS - 1); 4];
            for (p, &k) in from.chunks_exact(c).zip(k) {
                for (s, &v) in ss.iter_mut().zip(p) {
                    *s = s.wrapping_add(i32::from(v).wrapping_mul(k));
                }
            }
            for (o, &s) in o.iter_mut().zip(&ss) {
                *o = clip8(s);
            }
        }
    });
    out
}

fn vertical(src: &Img, first: usize, h: usize, co: &Coeffs) -> Img {
    let stride = src.w * src.c;
    let mut out = Img { w: src.w, h, c: src.c, px: vec![0; stride * h] };
    out.px.par_chunks_mut(stride.max(1)).enumerate().for_each_init(
        || vec![0i32; stride],
        |acc, (yy, line)| {
            acc.fill(1 << (PRECISION_BITS - 1));
            let (ymin, n) = co.bounds[yy];
            for (y, &k) in co.kk[yy * co.ksize..yy * co.ksize + n].iter().enumerate() {
                let row = ymin - first + y;
                for (a, &v) in acc.iter_mut().zip(&src.px[row * stride..(row + 1) * stride]) {
                    *a = a.wrapping_add(i32::from(v).wrapping_mul(k));
                }
            }
            for (o, &a) in line.iter_mut().zip(acc.iter()) {
                *o = clip8(a);
            }
        },
    );
    out
}

impl Img {
    pub fn new(w: usize, h: usize, c: usize, fill: &[u8]) -> Img {
        let mut px = Vec::with_capacity(w * h * c);
        for _ in 0..w * h {
            px.extend_from_slice(&fill[..c]);
        }
        Img { w, h, c, px }
    }

    pub fn row(&self, y: usize) -> &[u8] {
        &self.px[y * self.w * self.c..(y + 1) * self.w * self.c]
    }

    /// Image.resize((w, h), filter) of an L or RGB picture: horizontally first, unless the height shrinks by more than
    /// twice as much as the width.
    pub fn resize(&self, w: usize, h: usize, filter: Filter) -> Img {
        assert!(self.c != 4, "an RGBA picture is resized premultiplied (Image.resize): not needed here");
        assert!(w > 0 && h > 0, "height and width must be > 0");
        if (w, h) == (self.w, self.h) {
            return self.clone();
        }
        let (need_h, need_v) = (w != self.w, h != self.h);
        let (dy, dx) = (self.h as i64 - h as i64, self.w as i64 - w as i64);
        let horizontal_first = !(dy > 0 && dy > dx * 2);
        let hco = need_h.then(|| coeffs(self.w, w, filter));
        let vco = coeffs(self.h, h, filter);
        if horizontal_first {
            let first = if need_h { vco.bounds[0].0 } else { 0 };
            let tmp = hco.map(|co| {
                let last = vco.bounds[h - 1];
                horizontal(self, first, last.0 + last.1 - first, w, &co)
            });
            let mid = tmp.as_ref().unwrap_or(self);
            if need_v { vertical(mid, first, h, &vco) } else { tmp.unwrap() }
        } else {
            let mid = if need_v { vertical(self, 0, h, &vco) } else { self.clone() };
            match hco {
                Some(co) => horizontal(&mid, 0, h, w, &co),
                None => mid,
            }
        }
    }

    /// Image.filter(ImageFilter.GaussianBlur(radius)): three passes of the extended box blur, along the rows, then
    /// along the columns.
    pub fn gaussian_blur(&self, radius: f64) -> Img {
        let r = radius as f32;
        if r == 0.0 {
            return self.clone();
        }
        let b = box_radius(r, 3);
        let mut out = self.clone();
        if self.w == 0 || self.h == 0 || b == 0.0 {
            return out;
        }
        out.box_rows(b, 3);
        let mut t = out.transposed();
        t.box_rows(b, 3);
        t.transposed()
    }

    fn transposed(&self) -> Img {
        let (w, h, c) = (self.w, self.h, self.c);
        let mut out = Img { w: h, h: w, c, px: vec![0; w * h * c] };
        out.px.par_chunks_mut(h * c * 32).enumerate().for_each(|(band, rows)| {
            let x0 = band * 32;
            for y0 in (0..h).step_by(32) {
                for (i, row) in rows.chunks_exact_mut(h * c).enumerate() {
                    let x = x0 + i;
                    for y in y0..(y0 + 32).min(h) {
                        row[y * c..(y + 1) * c].copy_from_slice(&self.px[(y * w + x) * c..(y * w + x + 1) * c]);
                    }
                }
            }
        });
        out
    }

    /// n passes of ImagingHorizontalBoxBlur.
    fn box_rows(&mut self, float_radius: f32, n: usize) {
        let (w, c) = (self.w, self.c);
        let radius = float_radius as i32 as usize;
        let ww = ((1u32 << 24) as f32 / (float_radius * 2.0 + 1.0)) as u32;
        let fw = (1u32 << 24).wrapping_sub((radius as u32 * 2 + 1).wrapping_mul(ww)) / 2;
        let edge_a = (radius + 1).min(w);
        let edge_b = (w as i64 - radius as i64 - 1).max(0) as usize;
        let last = w - 1;
        self.px.par_chunks_mut(w * c).for_each_init(
            || vec![0u8; w * c],
            |tmp, line| {
                for _ in 0..n {
                    for ch in 0..c {
                        let at = |x: usize| u32::from(line[x * c + ch]);
                        let mut acc = at(0).wrapping_mul(radius as u32 + 1);
                        for x in 0..edge_a - 1 {
                            acc = acc.wrapping_add(at(x));
                        }
                        acc = acc.wrapping_add(at(last).wrapping_mul((radius + 1 - edge_a) as u32));
                        let mut put = |x: usize, sub: usize, add: usize, far_l: usize, far_r: usize| {
                            acc = acc.wrapping_add(at(add)).wrapping_sub(at(sub));
                            let bulk = acc.wrapping_mul(ww).wrapping_add((at(far_l) + at(far_r)).wrapping_mul(fw));
                            tmp[x * c + ch] = (bulk.wrapping_add(1 << 23) >> 24) as u8;
                        };
                        if edge_a <= edge_b {
                            for x in 0..edge_a {
                                put(x, 0, x + radius, 0, x + radius + 1);
                            }
                            for x in edge_a..edge_b {
                                put(x, x - radius - 1, x + radius, x - radius - 1, x + radius + 1);
                            }
                            for x in edge_b..=last {
                                put(x, x - radius - 1, last, x - radius - 1, last);
                            }
                        } else {
                            for x in 0..edge_b {
                                put(x, 0, x + radius, 0, x + radius + 1);
                            }
                            for x in edge_b..edge_a {
                                put(x, 0, last, 0, last);
                            }
                            for x in edge_a..=last {
                                put(x, x - radius - 1, last, x - radius - 1, last);
                            }
                        }
                    }
                    line.copy_from_slice(tmp);
                }
            },
        );
    }

    /// Image.convert("L") of an RGB picture: Pillow's integer weights.
    pub fn to_l(&self) -> Img {
        if self.c == 1 {
            return self.clone();
        }
        let px =
            self.px.chunks_exact(self.c).map(|p| ((u32::from(p[0]) * 19595 + u32::from(p[1]) * 38470 + u32::from(p[2]) * 7471 + 0x8000) >> 16) as u8).collect();
        Img { w: self.w, h: self.h, c: 1, px }
    }

    /// Image.convert("RGB"): an L picture three times over, an RGBA one without its alpha.
    pub fn to_rgb(&self) -> Img {
        let px = match self.c {
            1 => self.px.iter().flat_map(|&v| [v, v, v]).collect(),
            4 => self.px.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect(),
            _ => return self.clone(),
        };
        Img { w: self.w, h: self.h, c: 3, px }
    }

    /// Image.crop((x0, y0, x1, y1)): what lies outside the picture is black (0).
    pub fn crop(&self, x0: i64, y0: i64, x1: i64, y1: i64) -> Img {
        let (w, h, c) = ((x1 - x0).max(0) as usize, (y1 - y0).max(0) as usize, self.c);
        let mut out = Img { w, h, c, px: vec![0; w * h * c] };
        let (from, to) = (x0.max(0), x1.min(self.w as i64));
        if from < to {
            for y in y0.max(0)..y1.min(self.h as i64) {
                let src = &self.row(y as usize)[from as usize * c..to as usize * c];
                let at = ((y - y0) as usize * w + (from - x0) as usize) * c;
                out.px[at..at + src.len()].copy_from_slice(src);
            }
        }
        out
    }

    /// Image.paste(src, (x, y)): the part of it that is inside this picture.
    pub fn paste(&mut self, src: &Img, x: i64, y: i64) {
        self.paste_with(src, x, y, None);
    }

    /// Image.paste(src, (x, y), mask): blended by an L mask of the same size as src.
    pub fn paste_masked(&mut self, src: &Img, x: i64, y: i64, mask: &Img) {
        self.paste_with(src, x, y, Some(mask));
    }

    fn paste_with(&mut self, src: &Img, x: i64, y: i64, mask: Option<&Img>) {
        assert_eq!(self.c, src.c);
        let c = self.c;
        for sy in (-y).max(0)..(src.h as i64).min(self.h as i64 - y) {
            for sx in (-x).max(0)..(src.w as i64).min(self.w as i64 - x) {
                let (from, to) = ((sy as usize * src.w + sx as usize) * c, ((sy + y) as usize * self.w + (sx + x) as usize) * c);
                match mask {
                    None => self.px[to..to + c].copy_from_slice(&src.px[from..from + c]),
                    Some(m) => {
                        let a = u32::from(m.px[sy as usize * m.w + sx as usize]);
                        for i in 0..c {
                            self.px[to + i] = blend(a, self.px[to + i], src.px[from + i]);
                        }
                    }
                }
            }
        }
    }

    /// ImageDraw.draw_bitmap: one ink laid down through an L mask (fill_mask_L), on an L picture.
    pub fn fill_masked(&mut self, ink: u8, x: i64, y: i64, mask: &Img) {
        assert!(self.c == 1 && mask.c == 1);
        let (from, to) = ((-x).max(0), (mask.w as i64).min(self.w as i64 - x));
        if from >= to {
            return;
        }
        for my in (-y).max(0)..(mask.h as i64).min(self.h as i64 - y) {
            let row = &mask.row(my as usize)[from as usize..to as usize];
            let at = (my + y) as usize * self.w + (from + x) as usize;
            for (o, &m) in self.px[at..at + row.len()].iter_mut().zip(row) {
                *o = blend(u32::from(m), *o, ink);
            }
        }
    }

    /// Image.alpha_composite(a flat black opaque picture, this RGBA one).convert("RGB"): a transparent badge on black.
    pub fn on_black(&self) -> Img {
        assert_eq!(self.c, 4);
        const BITS: u32 = 7;
        let shift = |a: u32| ((a >> 8) + a) >> 8;
        let px = self
            .px
            .chunks_exact(4)
            .flat_map(|s| {
                let a = u32::from(s[3]);
                if a == 0 {
                    return [0, 0, 0];
                }
                let outa255 = a * 255 + 255 * (255 - a);
                let coef1 = a * 255 * 255 * (1 << BITS) / outa255;
                let one = |v: u8| (shift(u32::from(v) * coef1 + (0x80 << BITS)) >> BITS) as u8;
                [one(s[0]), one(s[1]), one(s[2])]
            })
            .collect();
        Img { w: self.w, h: self.h, c: 3, px }
    }
}

/// BLEND(mask, in1, in2): in2 over in1 by mask / 255, rounded as Pillow rounds.
fn blend(mask: u32, in1: u8, in2: u8) -> u8 {
    let t = u32::from(in1) * (255 - mask) + u32::from(in2) * mask + 128;
    (((t >> 8) + t) >> 8) as u8
}

/// _gaussian_blur_radius: the box radius whose `passes` passes come nearest a Gaussian of this radius, float by float.
fn box_radius(radius: f32, passes: i32) -> f32 {
    let sigma2 = radius * radius / passes as f32;
    let l_full = (12.0 * f64::from(sigma2) + 1.0).sqrt() as f32;
    let l = ((f64::from(l_full) - 1.0) / 2.0).floor() as f32;
    let mut a = (2.0 * l + 1.0) * (l * (l + 1.0) - 3.0 * sigma2);
    a /= 6.0 * (sigma2 - (l + 1.0) * (l + 1.0));
    l + a
}
