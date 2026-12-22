//! The picture of a line of lyrics: its letters, a tight blur for the shadow and a wide one for the glow, as the final pass
//! reads them (shaders/post/composite.glsl). Each word glows on its own as it is sung: B holds the glow of the 1st, 3rd, 5th
//! ... word, A of the 2nd, 4th ... So a word's glow never carries its neighbours' (one not shown yet would show through it),
//! and nothing has to be cut out of a shared glow, which is what drew boxes round the words.

use crate::pil::Img;
use crate::text::{Face, fit};

/// What a line is drawn as: its size, weight and letter spacing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Big,
    Small,
    Rise,
    Cinema,
}

impl Role {
    /// (size in px, weight, tracking em) in a frame h pixels high.
    pub fn spec(self, h: usize) -> (u32, &'static str, f64) {
        let px = |k: f64| (k * h as f64).round_ties_even() as u32;
        match self {
            Role::Big => (px(0.050), "SemiBold", 0.0),
            Role::Small => (px(0.029), "Regular", 0.01),
            Role::Rise => (px(0.054), "SemiBold", 0.0),
            Role::Cinema => (px(0.039), "Regular", 0.035),
        }
    }
}

pub struct Pic {
    /// RGBA: R the letters, G the tight blur (shadow), B the wide blur (glow); rise: B the glow of the 1st, 3rd, ... word,
    /// A of the 2nd, 4th, ...
    pub img: Img,
    /// the letters' width on screen, pixels at scale 1
    pub ink_w: f64,
    /// (x0, x1) of each word in texture u (0..1)
    pub words: Vec<(f64, f64)>,
    /// where the letters start, texture u
    pub left: f64,
    /// the first row's baseline, texture v (0 at the top)
    pub base: f64,
    /// the letters' size on screen, pixels
    pub size: u32,
    /// a long line on two rows: between them, texture v (0: one row)
    pub split: f64,
    /// the words on the first row
    pub n0: usize,
}

/// The picture of `text` for a frame w x h, at twice its size on screen.
pub fn pic(face: &Face, text: &str, role: Role, w: usize, h: usize) -> Result<Pic, String> {
    const SCALE: u32 = 2;
    let s = f64::from(SCALE);
    let (size, weight, tracking) = role.spec(h);
    let max_w = if role == Role::Small { 0.70 } else { 0.78 } * w as f64;
    let rows = fit(face, text, size, max_w, weight, tracking)?;
    let drawn = rows.iter().map(|r| face.render(r, SCALE, 1.0)).collect::<Result<Vec<_>, _>>()?;
    let (first, left0, top0) = &drawn[0];
    let mask = match drawn.get(1) {
        None => first.clone(),
        Some((second, _, top1)) => {
            // two rows, centred, the second's baseline 1.18 em lower
            let y2 = i64::from(*top0) + (1.18 * f64::from(rows[0].size) * s).round_ties_even() as i64 - i64::from(*top1);
            let (w, h) = (first.w.max(second.w), (first.h as i64).max(y2 + second.h as i64) as usize);
            let mut mask = Img::new(w, h, 1, &[0]);
            mask.paste(first, ((w - first.w) / 2) as i64, 0);
            mask.paste_masked(second, ((w - second.w) / 2) as i64, y2, second);
            mask
        }
    };
    // The words' spans in u, for karaoke's fill and rise: the first row's, then a wrapped line's second row's
    let mut words = Vec::new();
    for (row, (img, left, _)) in rows.iter().zip(&drawn) {
        let off = ((mask.w - img.w) / 2) as f64 + f64::from(*left);
        words.extend(row.words.iter().map(|&(_, _, x0, x1)| ((off + x0 * s) / mask.w as f64, (off + x1 * s) / mask.w as f64)));
    }
    let tight = mask.gaussian_blur(0.055 * f64::from(size) * s);
    let glow = |im: &Img| im.gaussian_blur(0.26 * f64::from(size) * s);
    let split = f64::from(*top0) + f64::from(rows[0].ascent) * s + 0.34 * f64::from(rows[0].size) * s; // between a wrapped line's two rows
    let n0 = rows[0].words.len();
    let unit = |v: u8| f32::from(v) / 255.0;
    let top = |im: &Img| unit(im.px.iter().copied().max().unwrap_or(0));
    let byte = |v: f32| (v * 255.0 + 0.5) as u8;
    let (blue, alpha, most) = if role == Role::Rise && !words.is_empty() {
        // Each word glows on its own as it is sung: a word's glow never carries its neighbours'
        let mut halves = [Img::new(mask.w, mask.h, 1, &[0]), Img::new(mask.w, mask.h, 1, &[0])];
        for (j, &(u0, u1)) in words.iter().enumerate() {
            let (x0, x1) = (((u0 * mask.w as f64) as i64 - 2).max(0), ((u1 * mask.w as f64) as i64 + 3).min(mask.w as i64));
            let (y0, y1) = match (rows.len(), j < n0) {
                (1, _) => (0, mask.h as i64),
                (_, true) => (0, split as i64),
                _ => (split as i64, mask.h as i64),
            };
            halves[j % 2].paste(&mask.crop(x0, y0, x1, y1), x0, y0);
        }
        let (even, odd) = (glow(&halves[0]), glow(&halves[1]));
        let most = f64::from(top(&even)).max(f64::from(top(&odd)));
        (even, Some(odd), most)
    } else {
        let wide = glow(&mask);
        let most = f64::from(top(&wide));
        (wide, None, most)
    };
    let most = most.max(1e-3) as f32;
    let mut px = Vec::with_capacity(mask.px.len() * 4);
    for i in 0..mask.px.len() {
        px.extend_from_slice(&[
            byte(unit(mask.px[i])),
            byte((unit(tight.px[i]) * 2.0).clamp(0.0, 1.0)),
            byte((unit(blue.px[i]) / most).clamp(0.0, 1.0)),
            alpha.as_ref().map_or(255, |a| byte((unit(a.px[i]) / most).clamp(0.0, 1.0))),
        ]);
    }
    let ink_w = rows.iter().map(|r| r.width).fold(f64::NEG_INFINITY, f64::max);
    Ok(Pic {
        ink_w,
        words,
        left: (((mask.w - first.w) / 2) as f64 + f64::from(*left0)) / mask.w as f64,
        base: (f64::from(*top0) + f64::from(rows[0].ascent) * s) / mask.h as f64,
        size: rows[0].size,
        split: if rows.len() > 1 { split / mask.h as f64 } else { 0.0 },
        n0,
        img: Img { w: mask.w, h: mask.h, c: 4, px },
    })
}
