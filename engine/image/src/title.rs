//! Title card: song title and artist in the bottom-left corner.

use std::path::Path;
use std::sync::Arc;

use waveform_core::py;

use crate::font::{self, Font};
use crate::pil::Img;
use crate::text::BAHNSCHRIFT;

fn face(path: &str, size: u32) -> Result<Arc<Font>, String> {
    let path = [path, BAHNSCHRIFT].into_iter().find(|p| !p.is_empty() && Path::new(p).exists());
    font::font(path.ok_or("no font: Bahnschrift, which ships with Windows, is missing")?, size, "")
}

fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn round(x: f64) -> i64 {
    x.round_ties_even() as i64
}

/// RGBA, (w, h), premultiplied alpha, transparent except the bottom-left block. Without an artist (none is set until Settings say
/// one) the title stands alone at its foot, with no rule under it.
pub fn title_card(w: usize, h: usize, title: &str, artist: &str, font_path: &str) -> Result<Img, String> {
    let (fw, fh) = (w as f64, h as f64);
    let mut size = round(0.044 * fh);
    while size > 8 && face(font_path, size as u32)?.length(title) > 0.60 * fw {
        size -= 1; // long titles shrink to fit
    }
    let (f_title, f_artist) = (face(font_path, size as u32)?, face(font_path, round(0.019 * fh) as u32)?);
    let (x0, bottom, gap) = (round(0.045 * fw), round(0.91 * fh), round(0.012 * fh));

    // everything white is drawn into one coverage mask, bottom line first: artist, rule, title
    let mut mask = Img::new(w, h, 1, &[0]);
    let mut foot = bottom;
    if !py::strip(artist).is_empty() {
        let y_artist = bottom - i64::from(f_artist.bbox("A").3);
        let mut x = x0 as f64;
        for ch in artist.to_uppercase().chars() {
            // letter-spaced by 0.25 em
            let ch = ch.to_string();
            f_artist.text(&mut mask, x, y_artist as f64, &ch, round(255.0 * 0.70) as u8);
            x += f_artist.length(&ch) + 0.25 * f64::from(f_artist.size);
        }
        let y_rule = y_artist - gap;
        let (rule_w, rule_h) = (round(0.07 * fw), round(2.0 * fh / 1440.0).max(1));
        for y in y_rule.max(0)..(y_rule + rule_h).min(h as i64) {
            for x in x0.max(0)..=(x0 + rule_w).min(w as i64 - 1) {
                mask.px[y as usize * w + x as usize] = round(255.0 * 0.60) as u8;
            }
        }
        foot = y_rule - gap;
    }
    f_title.text(&mut mask, x0 as f64, (foot - i64::from(f_title.bbox(title).3)) as f64, title, 255);

    let solid = Img { w, h, c: 1, px: mask.px.iter().map(|&v| if v > 0 { 255 } else { 0 }).collect() };
    let shadow = solid.gaussian_blur(0.006 * fh);
    // scrim: ink, ridgeline, smoke and cubes put light in this corner; no shadow saves white text on that
    let across: Vec<f64> = (0..w).map(|x| 0.42 * (1.0 - smoothstep(0.10 * fw, 0.62 * fw, x as f64))).collect();
    let down: Vec<f64> = (0..h).map(|y| smoothstep(0.74 * fh, 0.96 * fh, y as f64)).collect();

    // "over" in premultiplied space. Scrim and shadow are black: they contribute alpha only.
    let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let mut px = Vec::with_capacity(w * h * 4);
    for (i, (&m, &s)) in mask.px.iter().zip(&shadow.px).enumerate() {
        let text = f32::from(m) / 255.0;
        let shadow = f32::from(s) / 255.0 * 0.55;
        let scrim = across[i % w] * down[i / w];
        let alpha = f64::from(shadow) + scrim * f64::from(1.0 - shadow);
        let alpha = f64::from(text) + alpha * f64::from(1.0 - text);
        let t = byte(f64::from(text));
        px.extend_from_slice(&[t, t, t, byte(alpha)]);
    }
    Ok(Img { w, h, c: 4, px })
}

/// Opacity of the card at time t. intro: in at 1.0-2.2 s, out at 8.0-9.5 s. always: stays in.
pub fn title_alpha(t: f64, mode: &str) -> f64 {
    let rise = smoothstep(1.0, 2.2, t);
    match mode {
        "off" => 0.0,
        "always" => rise,
        _ => rise * (1.0 - smoothstep(8.0, 9.5, t)),
    }
}
