//! The song's album cover (docs/ART_DIRECTION.md section 3): what sits in the disc every world is built around (sprite), what
//! worlds reflect (square, enlarged), the backdrop of the channel looks, the badge in a cover's colours, and the hues a palette
//! is made of.
//!
//! The old square-video pipeline baked each cover into the song file as its only video frame, so the cover is that frame minus
//! any black letterbox bars.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use rayon::prelude::*;
use waveform_core::analysis::beats::csum;
use waveform_core::colors::{self, EM_CYAN, EM_VIOLET, Tuning, radians, turn};
use waveform_core::scenes::{self, Meta};
use waveform_core::{config, np};

use crate::file;
use crate::pil::{Filter, Img};

/// How far into a cover the edge of it that lies inside the frame dissolves (backdrop), of the frame's height.
const FEATHER: f64 = 0.26;

/// RGB, with black letterbox bars around the picture cut off.
pub fn crop(img: &Img) -> Img {
    let img = img.to_rgb();
    let bright = |x: usize, y: usize| img.px[(y * img.w + x) * 3..][..3].iter().any(|&v| v > 24);
    let rows: Vec<usize> = (0..img.h).filter(|&y| (0..img.w).any(|x| bright(x, y))).collect();
    let cols: Vec<usize> = (0..img.w).filter(|&x| (0..img.h).any(|y| bright(x, y))).collect();
    match (rows.first(), rows.last(), cols.first(), cols.last()) {
        (Some(&y0), Some(&y1), Some(&x0), Some(&x1)) => img.crop(x0 as i64, y0 as i64, x1 as i64 + 1, y1 as i64 + 1),
        _ => img,
    }
}

/// RGB: the picture's centre square, what the disc shows.
pub fn square(img: &Img) -> Img {
    let side = img.w.min(img.h) as i64;
    let (x, y) = ((img.w as i64 - side) / 2, (img.h as i64 - side) / 2);
    img.to_rgb().crop(x, y, x + side, y + side)
}

/// fn(band of rows) for the rows of a picture, on several threads: each pixel's arithmetic is its own, so the picture is the
/// same as in one go. The bands are half the processors, at most 8, at least 64 rows each.
fn by_rows(img: &Img, f: impl Fn(&[u8]) -> Vec<u8> + Sync) -> Img {
    let cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
    let n = (cpus / 2).min(8).min(img.h / 64).max(1);
    let stride = img.w * img.c;
    let mut bands = Vec::new();
    let mut y = 0;
    for i in 0..n {
        let rows = img.h / n + usize::from(i < img.h % n);
        bands.push(&img.px[y * stride..(y + rows) * stride]);
        y += rows;
    }
    let px: Vec<Vec<u8>> = bands.par_iter().map(|b| f(b)).collect();
    Img { px: px.concat(), ..Img { w: img.w, h: img.h, c: img.c, px: Vec::new() } }
}

/// The smallest (or largest) value within w / 2 pixels each way, the edge pixels repeated outward.
fn rank(img: &Img, w: usize, pick: impl Fn(u8, u8) -> u8 + Sync + Copy) -> Img {
    let (m, c, wd) = (w / 2, img.c, img.w);
    let mut across = img.clone();
    across.px.par_chunks_mut(wd * c).enumerate().for_each(|(y, out)| {
        let row = img.row(y);
        for x in 0..wd {
            for ch in 0..c {
                let from = x.saturating_sub(m)..=(x + m).min(wd - 1);
                out[x * c + ch] = from.map(|k| row[k * c + ch]).reduce(pick).unwrap();
            }
        }
    });
    let mut out = across.clone();
    out.px.par_chunks_mut(wd * c).enumerate().for_each(|(y, line)| {
        for k in y.saturating_sub(m)..=(y + m).min(img.h - 1) {
            for (o, &v) in line.iter_mut().zip(across.row(k)) {
                *o = pick(*o, v);
            }
        }
    });
    out
}

/// The cover's square blown up to 2560 pixels for worlds that show it large (orbit's ground is the cover at three and a half
/// times its size, bokeh's backdrop fills the frame's height). Plain resampling of a 560 or 1024 pixel cover is soft at that
/// size ("really blurry when blown up"), so its edges are steepened as it grows, in steps of at most 2x: after each Lanczos
/// step an unsharp mask about one source pixel wide, applied only where there is an edge (the covers come out of a video frame,
/// and sharpening their flat areas brings up the codec's blocks), with every pixel held between the darkest and the brightest
/// value in its neighbourhood. That limit keeps the edges crisp without halos or ringing. Nothing is invented: it is the same
/// picture with firmer edges. A cover that is already big enough comes back unchanged.
pub fn enlarge(sq: &Img) -> Img {
    const SIDE: usize = 2560;
    let mut img = sq.to_rgb();
    while img.w < SIDE {
        let k = (SIDE as f64 / img.w as f64).min(2.0);
        let n = (img.w as f64 * k).round_ties_even() as usize;
        let up = img.resize(n, n, Filter::Lanczos);
        let r = 0.62 * k; // about one source pixel
        let w = 2 * r.ceil() as usize + 1;
        let (soft, (lo, hi)) = rayon::join(|| up.gaussian_blur(r), || rayon::join(|| rank(&up, w, u8::min), || rank(&up, w, u8::max)));
        let mut out = up.clone();
        out.px.par_chunks_mut(n * 3).enumerate().for_each(|(y, line)| {
            let (up, soft, lo, hi) = (up.row(y), soft.row(y), lo.row(y), hi.row(y));
            for (x, px) in line.chunks_exact_mut(3).enumerate() {
                let i = x * 3;
                let span = (0..3).map(|c| hi[i + c] - lo[i + c]).max().unwrap(); // the widest of the three channels' spreads
                let t = ((f32::from(span) - 14.0) / 40.0).clamp(0.0, 1.0);
                let edge = t * t * (3.0 - 2.0 * t); // 0 in flat areas and soft gradients, 1 on real edges
                for (c, o) in px.iter_mut().enumerate() {
                    let a = f32::from(up[i + c]);
                    let v = a + 1.5 * edge * (a - f32::from(soft[i + c]));
                    *o = v.clamp(f32::from(lo[i + c]), f32::from(hi[i + c])) as u8;
                }
            }
        });
        img = out;
    }
    img
}

/// What sits in the disc: RGBA, premultiplied.
#[derive(Clone, Debug, PartialEq)]
pub struct Sprite {
    pub img: Img,
    /// 0 no light of its own; 1 the badge lit (Glasswing); 2 its printed equalizer plays
    pub badge_light: u8,
    /// for 2: the ink of its left and right bars
    pub meter: Option<([f64; 3], [f64; 3])>,
    /// the look lays it round its own body (Dress::wrap): it is not drawn in the disc
    pub wrap: bool,
}

/// RGBA, premultiplied, (diameter + 2) square: the picture's centre square as a round disc of that diameter with one
/// transparent pixel all round, a one-pixel soft edge and a darker rim (rim: how much darker; 0 for a badge).
pub fn sprite(img: &Img, diameter: usize, rim: f64) -> Img {
    let (d, side) = (diameter, diameter + 2);
    let radius = d as f64 / 2.0;
    let mut sq = Img::new(side, side, 3, &[0; 3]);
    sq.paste(&square(img).resize(d, d, Filter::Lanczos), 1, 1); // the disc spans the whole square
    let mut out = Img::new(side, side, 4, &[0; 4]);
    let at = |i: usize| i as f64 + 0.5 - side as f64 / 2.0;
    let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    out.px.par_chunks_mut(side * 4).enumerate().for_each(|(y, line)| {
        for (x, px) in line.chunks_exact_mut(4).enumerate() {
            let rr = at(x).hypot(at(y)) / radius;
            let a = ((1.0 - rr) * radius + 0.5).clamp(0.0, 1.0); // one-pixel soft edge
            let t = ((rr - 0.8) / 0.2).clamp(0.0, 1.0);
            let shade = 1.0 - rim * t * t * (3.0 - 2.0 * t);
            for (o, &v) in px.iter_mut().zip(&sq.row(y)[x * 3..x * 3 + 3]) {
                *o = byte(f64::from(f32::from(v) / 255.0) * shade * a);
            }
            px[3] = byte(a);
        }
    });
    out
}

/// (hue, height) of the highest pile of weight w on the hue circle, optionally at least 60 degrees from another hue. 5-degree
/// bins, lightly smoothed; the hue is the weighted mean around the peak.
fn peak(h: &[f64], w: &[f64], away_from: Option<f64>) -> (f64, f64) {
    let tau = std::f64::consts::TAU;
    let mut piles = [0.0f64; 72];
    for (&h, &w) in h.iter().zip(w) {
        piles[(colors::around(h) / tau * 72.0) as usize % 72] += w;
    }
    let mut hist: Vec<f64> = (0..72)
        .map(|i| {
            let at = |k: i32| piles[(i + 72 - k).rem_euclid(72) as usize];
            0.0 + at(-2) * 1.0 + at(-1) * 2.0 + at(0) * 3.0 + at(1) * 2.0 + at(2) * 1.0
        })
        .collect();
    let centres: Vec<f64> = (0..72).map(|i| (f64::from(i) + 0.5) / 72.0 * 2.0 * std::f64::consts::PI).collect();
    if let Some(away) = away_from {
        for (v, c) in hist.iter_mut().zip(&centres) {
            if turn(c - away).abs() <= radians(60.0) {
                *v = 0.0;
            }
        }
    }
    let k = np::argmax(&hist);
    let near = h.iter().zip(w).filter(|(h, _)| turn(*h - centres[k]).abs() < radians(15.0));
    let (re, im): (Vec<f64>, Vec<f64>) = near.map(|(h, w)| (w * h.cos(), w * h.sin())).unzip();
    let (re, im) = csum(&re, &im);
    (im.atan2(re), hist[k])
}

/// (primary hue, second hue, shadow hue, vividness 0.05..1) of a picture, hues in radians on the Oklab circle. The two
/// strongest hues by weight of chroma cubed, so a small vivid area beats a big dull one; the second is at least 60 degrees
/// from the first, or the same when the picture has one colour. The shadow hue is that of its dark parts.
pub fn hues(img: &Img) -> (f64, f64, f64, f64) {
    let small = img.to_rgb().resize(128, 128, Filter::Bicubic);
    let lab: Vec<colors::V3> = small.px.chunks_exact(3).map(|p| colors::oklab_px([p[0], p[1], p[2]].map(colors::decode))).collect();
    let c: Vec<f64> = lab.iter().map(|l| l[1].hypot(l[2])).collect();
    let h: Vec<f64> = lab.iter().map(|l| l[2].atan2(l[1])).collect();
    let mut lit: Vec<bool> = lab.iter().map(|l| l[0] > 0.25).collect(); // near-black never decides a bright colour
    if !c.iter().zip(&lit).any(|(c, l)| *l && *c > 0.01) {
        lit.fill(true);
    }
    let vivid: Vec<f64> = c.iter().zip(&lit).map(|(c, l)| c.powf(3.0) * f64::from(u8::from(*l))).collect();
    let (hp, top) = peak(&h, &vivid, None);
    let (mut hs, second) = peak(&h, &vivid, Some(hp));
    if second < 0.25 * top {
        hs = hp;
    }
    let dark: Vec<f64> = c.iter().zip(&lab).map(|(c, l)| c * f64::from(u8::from(l[0] < 0.4))).collect();
    let hb = if dark.iter().any(|v| *v > 0.0) { peak(&h, &dark, None).0 } else { hp };
    let mut lit_c: Vec<f64> = c.iter().zip(&lit).filter(|(_, l)| **l).map(|(c, _)| *c).collect();
    (hp, hs, hb, (np::percentile_mut(&mut lit_c, 90.0) / 0.10).clamp(0.05, 1.0))
}

/// Five colours in palettes.json's format that match the cover.
pub fn palette(img: &Img) -> Vec<String> {
    colors::cover_palette(hues(img))
}

/// How light the cover is, 0..1, as the look picker reads it (mood::measure's "cover").
pub fn lightness(img: &Img) -> f64 {
    let small = img.to_rgb().resize(96, 96, Filter::Bicubic);
    let l: Vec<f64> = small.px.chunks_exact(3).map(|p| colors::oklab_px([p[0], p[1], p[2]].map(colors::decode))[0]).collect();
    np::mean_f64(&l)
}

/// Oklab L, C, H -> 8-bit rgb, the chroma taken down until it fits on screen (a tenth less at a time, 24 tries at most).
fn in_gamut(l: f64, mut c: f64, h: f64) -> [u8; 3] {
    let (cos, sin) = (h.cos(), h.sin());
    let mut lin = colors::linear_px([l, c * cos, c * sin]);
    for _ in 0..23 {
        if lin.iter().all(|v| (-1e-4..=1.0 + 1e-4).contains(v)) {
            break;
        }
        c *= 0.9;
        lin = colors::linear_px([l, c * cos, c * sin]);
    }
    lin.map(|v| (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0 + 0.5) as u8)
}

/// The light of each 8-bit code, looked up instead of raising millions of pixels to a power.
fn decoder() -> [f64; 256] {
    std::array::from_fn(|c| colors::decode(c as u8))
}

/// A badge in a cover's colours, so the two agree in one frame whatever the cover is. Every pixel keeps its lightness and its
/// place in the badge's own gradient (cyan on the left to violet on the right); the gradient is laid from the cover's second
/// hue (where the cyan was) to its primary hue (where the violet was) instead, never more than 100 degrees apart, or, for a
/// cover of one colour, 20 degrees either side of it. So the badge's right half is the palette's primary and its left half the
/// second colour, with any palette, and the bars round it are the same (shaders/scenes/emblem.glsl). A grey cover greys it.
/// White stays white: a hue only shows where there is chroma.
pub fn recolor(img: &Img, (hp, hs, _, vivid): (f64, f64, f64, f64)) -> Img {
    let d = turn(hs - hp);
    let light = decoder();
    by_rows(&img.to_rgb(), |band| {
        band.chunks_exact(3)
            .flat_map(|p| {
                let lab = colors::oklab_px([p[0], p[1], p[2]].map(|c| light[c as usize]));
                let (c, h) = (lab[1].hypot(lab[2]), lab[2].atan2(lab[1]));
                let t = (turn(h - radians(EM_CYAN)) / radians(EM_VIOLET - EM_CYAN)).clamp(-0.3, 1.3); // 0 at the cyan end, 1 at the violet
                let h2 = if d.abs() > 1e-6 { hp + (1.0 - t) * d.clamp(-radians(100.0), radians(100.0)) } else { hp + (t - 0.5) * radians(40.0) };
                in_gamut(lab[0], c * (0.25 + 0.75 * vivid), h2)
            })
            .collect()
    })
}

/// Each pixel's colour `strength` of the way to the colour of its lightness among `cols` (darkest first), its lightness kept.
/// backdrop(): its chroma then a little calmer. vivid (tint()): its hue from that blend, its chroma the blend of the two
/// chromas, so a colour the other side of the wheel does not pass through grey (a red cover in cyan colours came out grey,
/// (102, 110, 112), the first way).
fn toward(img: &Img, cols: &[String], strength: f64, vivid: bool) -> Img {
    let stops: Vec<colors::V3> = cols.iter().map(|h| colors::oklab_px(colors::codes(h).unwrap_or_default().map(colors::decode))).collect();
    let column = |k: usize| stops.iter().map(|s| s[k]).collect::<Vec<f64>>();
    let (sl, sa, sb) = (column(0), column(1), column(2));
    let light = decoder();
    by_rows(img, |band| {
        let lab: Vec<colors::V3> = band.chunks_exact(3).map(|p| colors::oklab_px([p[0], p[1], p[2]].map(|c| light[c as usize]))).collect();
        let l: Vec<f64> = lab.iter().map(|l| l[0]).collect();
        let (ta, tb) = (np::interp(&l, &sl, &sa), np::interp(&l, &sl, &sb)); // the palette's colour at this lightness
        lab.iter()
            .zip(ta.iter().zip(&tb))
            .flat_map(|(lab, (&ta, &tb))| {
                let (a, b) = (lab[1] + strength * (ta - lab[1]), lab[2] + strength * (tb - lab[2]));
                let h = b.atan2(a);
                let c = if vivid {
                    let mine = lab[1].hypot(lab[2]);
                    mine + strength * (ta.hypot(tb) - mine)
                } else {
                    a.hypot(b) * (1.0 - 0.4 * strength) // a palette stop is more vivid than a backdrop should be
                };
                in_gamut(lab[0], c, h)
            })
            .collect()
    })
}

/// A picture laid into a look's five colours, as backdrop() lays the cover behind the Default looks: the song's cover in the
/// middle of a look when Settings have it in each look's colours (config [look] cover_recolor). Every pixel keeps its
/// lightness; its hue and chroma go `strength` of the way to those of the colour of the same lightness. The colours are taken
/// darkest first: one picked by hand may be out of that order.
pub fn tint(img: &Img, cols: &[String], strength: f64) -> Img {
    let mut stops: Vec<(f64, &String)> = cols.iter().map(|h| (colors::hex_lab(h)[0], h)).collect();
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));
    toward(&img.to_rgb(), &stops.into_iter().map(|s| s.1.clone()).collect::<Vec<_>>(), strength, true)
}

/// The cover as the backdrop of the channel look, 16:9: the whole of a wide cover, the middle band of a square one (it fills
/// the frame's width), with its colours pulled toward the look's palette (strength 0..1: how far each colour's hue and chroma
/// go to those of the palette stop of the same lightness). With the cover's own palette that only calms it; with the badge's it
/// brings every cover into the badge's colours, so the two never clash. It is the picture itself, at full sharpness: how soft
/// it is shown is the world's business. (A first version took the lettering out with a median and showed the rest far out of
/// focus; the owner: "the background cover art is super blurry, make it less blurry".)
///
/// fit: 0 as above; 1 the whole cover, black at its sides (a square one) or above and below it (one wider than the frame);
/// between, part of each. Its edges inside the frame dissolve into the black.
pub fn backdrop(img: &Img, cols: &[String], strength: f64, fit: f64) -> Img {
    const W: usize = 1920;
    const H: usize = 1080;
    let img = img.to_rgb();
    let (kx, ky) = (W as f64 / img.w as f64, H as f64 / img.h as f64);
    let (fill, whole) = (kx.max(ky), kx.min(ky));
    let sized = |k: f64, x: usize, y: usize| {
        let to = |n: usize, least: usize| ((n as f64 * k).round_ties_even() as usize).max(least);
        img.resize(to(img.w, x), to(img.h, y), Filter::Lanczos)
    };
    let img = if fit > 0.0 { sized(fill + fit * (whole - fill), 1, 1) } else { sized(fill, W, H) };
    let (cw, ch) = (img.w.min(W), img.h.min(H)); // what of it is in the frame
    let (x, y) = (((img.w - cw) / 2) as i64, ((img.h - ch) / 2) as i64);
    let seen = toward(&img.crop(x, y, x + cw as i64, y + ch as i64), cols, strength, false);
    if (cw, ch) == (W, H) {
        return seen;
    }
    // Weights along one side of it: 1, falling to 0 at an edge that is inside the frame, over as much of the frame as lies
    // outside it there, at most FEATHER of the frame's height.
    let edge = |n: usize, inset: f64| -> Vec<f32> {
        if inset < 1.0 {
            return vec![1.0; n];
        }
        let over = inset.min(FEATHER * H as f64);
        (0..n)
            .map(|i| {
                let t = ((i.min(n - 1 - i) as f64 + 0.5) / over).clamp(0.0, 1.0) as f32;
                t * t * (3.0 - 2.0 * t)
            })
            .collect()
    };
    let (down, across) = (edge(ch, (H - ch) as f64 / 2.0), edge(cw, (W - cw) as f64 / 2.0));
    let mut out = Img::new(W, H, 3, &[0; 3]);
    let (left, top) = ((W - cw) / 2, (H - ch) / 2);
    for (y, down) in down.iter().enumerate() {
        let to = &mut out.px[((top + y) * W + left) * 3..][..cw * 3];
        for ((to, from), across) in to.chunks_exact_mut(3).zip(seen.row(y).chunks_exact(3)).zip(&across) {
            let m = down * across;
            for (o, &v) in to.iter_mut().zip(from) {
                *o = (f32::from(v) * m + 0.5) as u8;
            }
        }
    }
    out
}

/// The badge in the disc of the Default looks, RGB and square: the picture chosen in Settings (config [look] badge), or
/// WaveForm's own (assets/badge.png) when none is chosen or it cannot be read. A transparent one stands on black.
pub fn emblem(root: &Path, own: &str) -> Result<Img, String> {
    let ours = root.join("assets").join("badge.png");
    let mine = (!own.is_empty()).then(|| PathBuf::from(config::expand(own)));
    let img = mine.into_iter().chain([ours.clone()]).find_map(|p| file::open(&p).ok());
    img.map(|i| square(&if i.c == 4 { i.on_black() } else { i })).ok_or_else(|| format!("no badge: {} is missing", ours.display()))
}

/// A badge with an equalizer printed above and below its wordmark: evenly spaced dark gaps in a bank of LEDs on each side of
/// it. Averaged across several columns so that isolated edges disappear, and measured on the original mark, whatever the size
/// of the preview or video.
fn stacked_bars(mark: &Img) -> bool {
    let gray = mark.to_l().resize(512, 512, Filter::Lanczos);
    let profile: Vec<f64> = (0..512).map(|y| gray.row(y)[200..312].iter().map(|&v| f64::from(v)).sum::<f64>() / 112.0).collect();
    [&profile[119..207], &profile[305..393]].into_iter().all(|rows| {
        let gap: Vec<f64> = (0..rows.len() - 6).map(|i| rows[i].min(rows[i + 6]) - rows[i + 3]).collect();
        let troughs: Vec<usize> = (1..gap.len() - 1).filter(|&i| gap[i] > 15.0 && gap[i] > gap[i - 1] && gap[i] >= gap[i + 1]).collect();
        troughs.windows(2).filter(|w| (5..=11).contains(&(w[1] - w[0]))).count() >= 5
    })
}

/// The badge (a picture's path; "" WaveForm's) has an equalizer printed above and below its wordmark (the StaticTrapeze badge),
/// so a song's Appearance sheet can offer to play it.
pub fn has_equalizer(root: &Path, badge: &str) -> bool {
    emblem(root, badge).is_ok_and(|m| stacked_bars(&m))
}

/// The brightest ink on each side of the badge, after any palette change. One colour a side survives even when the live bars
/// extend past the printed ones; a median, to ignore isolated stars and white glints.
pub fn meter_colors(mark: &Img) -> ([f64; 3], [f64; 3]) {
    let px = mark.resize(256, 256, Filter::Box);
    let ink = |columns: std::ops::Range<usize>| -> [f64; 3] {
        let bank: Vec<&[u8]> = (58..106).flat_map(|y| columns.clone().map(move |x| (y, x))).map(|(y, x)| &px.px[(y * 256 + x) * 3..][..3]).collect();
        let peak = |p: &[u8]| f64::from(*p.iter().max().unwrap());
        let least = np::percentile(&bank.iter().map(|p| peak(p)).collect::<Vec<f64>>(), 93.0);
        let bright: Vec<&&[u8]> = bank.iter().filter(|p| peak(p) >= least).collect();
        std::array::from_fn(|c| np::median(&bright.iter().map(|p| f64::from(p[c])).collect::<Vec<f64>>()) / 255.0)
    };
    (ink(70..123), ink(140..198))
}

/// (the palette in force, the look's five colours): the look's own ("cover", "emblem" or a palettes.json name), or with the
/// song's own colours their source in its place, then turned, made more or less vivid, and the colours picked by hand.
pub fn look_colors(root: &Path, art: &Img, palette_name: &str, t: Option<&Tuning>) -> Result<(String, Vec<String>), String> {
    let name = t.and_then(|t| t.from.as_deref()).unwrap_or(palette_name);
    let base = match name {
        "cover" => palette(art),
        "emblem" => colors::emblem_palette(),
        name => scenes::palette_hex(root)?.into_iter().find(|p| p.0 == name).ok_or_else(|| format!("no palette {name:?}"))?.1,
    };
    Ok((name.to_owned(), colors::tune(&base, t)))
}

/// What dress() made last for one cover: each picture once, handed out again while the arguments that made it are the same. The
/// backdrop and the recoloured badge take a second or more each. It keeps the MEMO_SIZE used last: each colour tried in the
/// app's Appearance sheet makes another backdrop (6 MB).
#[derive(Default)]
pub struct Memo {
    pictures: Vec<(String, Arc<Img>)>,
    sprites: Vec<(String, Arc<Sprite>)>,
}

/// Pictures a Memo keeps (a cover's backdrops, badges and sprites).
const MEMO_SIZE: usize = 16;

fn kept<T>(held: &mut Vec<(String, Arc<T>)>, key: String, make: impl FnOnce() -> Result<T, String>) -> Result<Arc<T>, String> {
    let entry = match held.iter().position(|(k, _)| *k == key) {
        Some(i) => held.remove(i), // used last: the last to go
        None => (key, Arc::new(make()?)),
    };
    let made = entry.1.clone();
    held.push(entry);
    if held.len() > MEMO_SIZE {
        held.remove(0);
    }
    Ok(made)
}

/// How a world dresses in a song's cover (dress()).
pub struct Dress<'a> {
    pub root: &'a Path,
    pub meta: &'a Meta,
    pub palette: &'a str,
    /// the sprite's diameter
    pub px: usize,
    /// the look's five colours (look_colors); None: worked out from the palette
    pub colors: Option<&'a [String]>,
    /// Settings' badge ([look] badge)
    pub badge: &'a str,
    /// the colours are the song's own: a badge takes them, whatever their source
    pub tuned: bool,
    /// the song's own choice for its middle: "cover" its cover, as it is; "waveform" WaveForm's badge; else a picture's path, in place
    /// of Settings' badge. None: Settings' in the channel look, the cover in a world. A world shows a badge only when the song picks
    /// one (the owner, 2026-12-15): in its disc, or, in a world that paints the cover itself (meta "cover": "world"), where it paints
    /// the cover
    pub disc: Option<&'a str>,
    /// the badge's printed equalizer plays the music: the song's own choice, off unless chosen (WaveForm is not only the owner's, and
    /// another badge with bars above and below its name must not get the StaticTrapeze layout). With it, a look whose meta has
    /// "disc_light" (Glasswing) or "disc_meter" (the other Default looks) gets the sprite's badge_light 2 for a badge with the printed
    /// bars, and its scene draws the meter (common.glsl) under the disc; without it, or for another badge, Glasswing lights the badge
    /// its own way (1) and the others not at all
    pub equalizer: bool,
    /// the badge is laid round the look's own body (a song's own choice, in a look whose meta has "wrap"): the song's pick for its middle, else
    /// Settings' badge, in a world too, and its equalizer plays there. A world keeps the cover as its picture
    pub wrap: bool,
    /// how much of the cover the channel look's backdrop shows. A world gets it as u_cover_fit instead: its picture here is the cover's
    /// square whatever it is
    pub fit: f64,
    /// a badge takes the look's colours in every look, as in the Default looks (recolor): the cover's hues, a named palette's or the
    /// song's own; with WaveForm's own ("emblem", "Cyan and violet") it keeps its own ([look] badge_recolor, on unless switched off).
    /// cover_recolor: the song's cover in the middle (the disc, and the picture a world shows of it) laid into the look's colours
    /// (tint()), off unless switched on; the owner, 2026-12-20. The Default looks' backdrop is pulled into their colours either way
    pub badge_recolor: bool,
    pub cover_recolor: bool,
}

impl Dress<'_> {
    fn the_colors(&self, art: &Img) -> Result<Vec<String>, String> {
        self.colors.map_or_else(|| Ok(look_colors(self.root, art, self.palette, None)?.1), |c| Ok(c.to_vec()))
    }

    /// (what its keys add, the picture): the song's cover as this look shows it, as it is or in the look's colours. Its own
    /// colours only calm it, a quarter of the way; any others take it three quarters of the way.
    fn the_cover(&self, art: &Arc<Img>, memo: &mut Memo) -> Result<(String, Arc<Img>), String> {
        if !self.cover_recolor {
            return Ok((String::new(), art.clone()));
        }
        let cols = self.the_colors(art)?;
        let k = if self.palette == "cover" && !self.tuned { 0.25 } else { 0.75 };
        let key = format!("tint {cols:?} {k}");
        let pic = kept(&mut memo.pictures, key.clone(), || Ok(tint(art, &cols, k)))?;
        Ok((key, pic))
    }

    /// (key, the picture) of the badge b as this look shows it. One key, one picture, in every look.
    fn the_badge(&self, art: &Img, b: &str, memo: &mut Memo) -> Result<(String, Arc<Img>), String> {
        let (key, hv) = if !self.badge_recolor || (self.palette == "emblem" && !self.tuned) {
            (format!("badge {b:?} as it is"), None)
        } else if let (true, Some(cols)) = (self.tuned, self.colors) {
            (format!("badge {b:?} tuned {cols:?}"), Some(colors::palette_hues(cols)))
        } else if self.palette == "cover" {
            (format!("badge {b:?} cover"), Some((0.0, 0.0, 0.0, 0.0))) // the cover's own hues, below
        } else {
            let cols = self.the_colors(art)?; // a named palette's
            (format!("badge {b:?} palette {cols:?}"), Some(colors::palette_hues(&cols)))
        };
        let of_cover = key.ends_with(" cover");
        let pic = kept(&mut memo.pictures, key.clone(), || {
            let mark = emblem(self.root, b)?;
            Ok(match hv {
                None => mark,
                Some(_) if of_cover => recolor(&mark, hues(art)),
                Some(hv) => recolor(&mark, hv),
            })
        })?;
        Ok((key, pic))
    }

    /// What a world gets of a song's cover: (the picture behind u_art, the disc's sprite). Every world but one: the cover's
    /// square, enlarged, and the cover in the disc. The channel look: the cover as backdrop() and the badge in the disc.
    pub fn dress(&self, art: &Arc<Img>, memo: &mut Memo) -> Result<(Arc<Img>, Arc<Sprite>), String> {
        let wrap = self.wrap;
        let plain = |img: Img| Sprite { img, badge_light: 0, meter: None, wrap };
        let px = self.px;
        let cover_sprite =
            |memo: &mut Memo, key: &str, pic: &Img| kept(&mut memo.sprites, format!("sprite {px} {wrap} {key}"), || Ok(plain(sprite(pic, px, 0.3))));
        if !self.meta.is_emblem() {
            let big = |memo: &mut Memo, key: &str, pic: &Img| kept(&mut memo.pictures, format!("big {key}"), || Ok(enlarge(&square(pic))));
            if wrap && self.disc != Some("cover") {
                let badge = self.disc.unwrap_or(self.badge);
                // (Orbit: the badge is the ground, in the cover's place. Every other look keeps the cover as its picture)
                let (key, pic) = if self.meta.on("wrap_ground") {
                    self.the_badge(art, if badge == "waveform" { "" } else { badge }, memo)?
                } else {
                    self.the_cover(art, memo)?
                };
                return Ok((big(memo, &key, &pic)?, self.the_mark(art, badge, memo)?));
            }
            let Some(disc) = self.disc.filter(|d| *d != "cover") else {
                let (key, pic) = self.the_cover(art, memo)?;
                return Ok((big(memo, &key, &pic)?, cover_sprite(memo, &key, &pic)?));
            };
            let (key, mark) = self.the_badge(art, if disc == "waveform" { "" } else { disc }, memo)?;
            let back = if self.meta.str("cover") == "world" {
                kept(&mut memo.pictures, format!("big of {key}"), || Ok(enlarge(&mark)))? // a world that paints the cover itself (no disc) paints the badge in its place
            } else {
                let (key, pic) = self.the_cover(art, memo)?; // a world with a disc keeps the cover behind it
                big(memo, &key, &pic)?
            };
            return Ok((back, kept(&mut memo.sprites, format!("sprite of {key} {px} 0"), || Ok(plain(sprite(&mark, px, 0.0))))?));
        }
        let own = self.palette != "cover";
        let back = kept(&mut memo.pictures, format!("backdrop {own} {:?} {}", self.colors, self.fit), || {
            let made = if own { colors::emblem_palette } else { || Vec::new() };
            let cols = self.colors.map_or_else(|| if own { made() } else { palette(art) }, <[String]>::to_vec);
            Ok(backdrop(art, &cols, if own { 0.75 } else { 0.25 }, self.fit))
        })?;
        if self.disc == Some("cover") {
            let (key, pic) = self.the_cover(art, memo)?;
            return Ok((back, cover_sprite(memo, &key, &pic)?));
        }
        Ok((back, self.the_mark(art, self.disc.unwrap_or(self.badge), memo)?))
    }

    /// The badge as a look with one gets it, its equalizer playing when it is to. badge: "waveform" WaveForm's, or a picture's path.
    fn the_mark(&self, art: &Img, badge: &str, memo: &mut Memo) -> Result<Arc<Sprite>, String> {
        let (px, wrap) = (self.px, self.wrap);
        let (key, mark) = self.the_badge(art, if badge == "waveform" { "" } else { badge }, memo)?;
        let lit = self.meta.on("disc_light") && !wrap;
        let play = (lit || wrap || self.meta.on("disc_meter")) && self.equalizer;
        kept(&mut memo.sprites, format!("sprite of {key} {px} {lit} {play} {wrap}"), || {
            let img = sprite(&mark, px, 0.0);
            let bars = play && stacked_bars(&mark);
            Ok(Sprite { img, badge_light: if bars { 2 } else { u8::from(lit) }, meter: bars.then(|| meter_colors(&mark)), wrap })
        })
    }
}
