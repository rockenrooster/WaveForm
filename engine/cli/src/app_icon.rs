//! waveform-engine dev app-icon [sheet folder]: WaveForm's own app icon, drawn from scratch (not the channel's emblem): on a dark
//! rounded tile in the app's colours, a violet-to-cyan disc with a thin rim, and a ring of bars round it whose lengths swell four
//! times (the owner's pick, "D4", 2026-12-09). Each size range has its own drawing, so the small icons stay the same picture, not
//! a blur. It writes ui\assets\icon.png, WaveForm.ico and icon_48.rgba, and assets\badge.png (the Default looks' badge); with a
//! folder, also a sheet of every size there (preview.png).

use std::f64::consts::PI;
use std::path::Path;

use waveform_image::file;
use waveform_image::pil::{Filter, Img};

type Rgb = [f64; 3];
const TOP: Rgb = [21.0, 29.0, 48.0];
const BOTTOM: Rgb = [7.0, 11.0, 20.0];
const EDGE: Rgb = [42.0, 54.0, 85.0];
const VIOLET: Rgb = [209.0, 107.0, 241.0];
const CYAN: Rgb = [23.0, 222.0, 224.0];
const SIZES: [usize; 10] = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256];

/// One drawing per size range, in fractions of the icon's size. Fewer, thicker bars as the icon gets smaller; the rim goes below
/// 24 px (it would be a sub-pixel line). Every one swells four times, the same way round.
struct Master {
    /// the smallest size it draws
    least: usize,
    bars: usize,
    shortest: f64,
    longest: f64,
    width: f64,
    disc: f64,
    /// from the disc to the bars
    gap: f64,
    /// radius and width
    rim: Option<(f64, f64)>,
}

const MASTERS: [Master; 4] = [
    Master { least: 64, bars: 56, shortest: 0.100, longest: 0.165, width: 0.016, disc: 0.180, gap: 0.060, rim: Some((0.205, 0.008)) },
    Master { least: 32, bars: 28, shortest: 0.080, longest: 0.165, width: 0.034, disc: 0.190, gap: 0.070, rim: Some((0.222, 0.020)) },
    Master { least: 24, bars: 16, shortest: 0.070, longest: 0.160, width: 0.055, disc: 0.200, gap: 0.072, rim: Some((0.232, 0.028)) },
    Master { least: 0, bars: 12, shortest: 0.060, longest: 0.150, width: 0.075, disc: 0.205, gap: 0.075, rim: None },
];

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    std::array::from_fn(|c| a[c] * (1.0 - t) + b[c] * t)
}

/// How much of a pixel a shape covers, from its distance to the edge (negative: inside), in fractions of a picture `size` wide.
fn covers(distance: f64, size: usize) -> f64 {
    (0.5 - distance * size as f64).clamp(0.0, 1.0)
}

/// Distance to a line of this half width that starts 1.0 thick and stays so: a ring of radius r.
fn ring(p: f64, r: f64, width: f64) -> f64 {
    (p - (r - width / 2.0)).abs() - width / 2.0
}

/// The disc, its rim and the ring of bars: their cover of the pixel at (x, y) from the middle.
fn mark(m: &Master, x: f64, y: f64, size: usize) -> f64 {
    let p = x.hypot(y);
    let mut d = p - m.disc;
    if let Some((r, w)) = m.rim {
        d = d.min(ring(p, r, w));
    }
    for k in 0..m.bars {
        let a = 2.0 * PI * k as f64 / m.bars as f64 - PI / 2.0;
        let length = m.shortest + (m.longest - m.shortest) * (0.5 + 0.5 * (4.0 * a + PI * 2.25).cos()); // four calm swells
        let (along, across) = (x * a.cos() + y * a.sin(), -x * a.sin() + y * a.cos());
        let from = m.disc + m.gap;
        d = d.min((along - along.clamp(from, from + length)).hypot(across) - m.width / 2.0); // a round-capped line
    }
    covers(d, size)
}

/// Violet to cyan, from bottom left to top right.
fn gradient(x: f64, y: f64) -> Rgb {
    let a = (-35f64).to_radians();
    mix(VIOLET, CYAN, (x * a.cos() + y * a.sin() + 0.5).clamp(0.0, 1.0))
}

fn draw(size: usize, pixel: impl Fn(f64, f64) -> (Rgb, f64)) -> Img {
    let at = |v: usize| (v as f64 + 0.5) / size as f64 - 0.5;
    let px = (0..size * size).flat_map(|i| {
        let (c, a) = pixel(at(i % size), at(i / size));
        [c[0], c[1], c[2], a * 255.0].map(|v| v.round().clamp(0.0, 255.0) as u8)
    });
    Img { w: size, h: size, c: 4, px: px.collect() }
}

/// The transparency of an RGBA picture, alone.
fn alpha(img: &Img) -> Img {
    Img { w: img.w, h: img.h, c: 1, px: img.px.iter().skip(3).step_by(4).copied().collect() }
}

/// An RGBA picture made px x px, its colours weighed by their alpha: nothing of what is clear bleeds into the edge.
fn shrink(img: &Img, px: usize) -> Img {
    let weighed = |p: &[u8]| [0, 1, 2].map(|c| ((u32::from(p[c]) * u32::from(p[3]) + 127) / 255) as u8);
    let colours = Img { w: img.w, h: img.h, c: 3, px: img.px.chunks_exact(4).flat_map(weighed).collect() };
    let (colours, alpha) = (colours.resize(px, px, Filter::Lanczos), alpha(img).resize(px, px, Filter::Lanczos));
    let back = |c: u8, a: u8| if a == 0 { 0 } else { (u32::from(c) * 255 / u32::from(a)).min(255) as u8 };
    let all = colours.px.chunks_exact(3).zip(&alpha.px).flat_map(|(c, &a)| [back(c[0], a), back(c[1], a), back(c[2], a), a]);
    Img { w: px, h: px, c: 4, px: all.collect() }
}

/// The icon at px x px: drawn large with the drawing for its size range, then scaled down.
fn icon(px: usize) -> Img {
    let m = MASTERS.iter().find(|m| px >= m.least).unwrap();
    let size = if m.least >= 64 { 1024 } else { 512 };
    let tile = draw(size, |x, y| {
        // a rounded tile with a hairline edge
        let (half, r) = (0.5 - 0.035, 0.22);
        let (qx, qy) = (x.abs() - (half - r), y.abs() - (half - r));
        let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
        let ground = mix(mix(TOP, BOTTOM, y + 0.5), EDGE, covers((d + 0.004).abs() - 0.004, size));
        (mix(ground, gradient(x, y), mark(m, x, y, size)), covers(d, size))
    });
    shrink(&tile, px)
}

/// The badge in the disc of the Default looks, when no picture of one's own is chosen: the icon's mark on a round dark ground,
/// with a hairline ring at the edge. Black outside the circle (the disc is round).
fn badge() -> Img {
    let size = 2048;
    let big = draw(size, |x, y| {
        let p = x.hypot(y);
        let ground = mix(mix(TOP, BOTTOM, y + 0.5), gradient(x, y), mark(&MASTERS[0], x, y, size));
        (mix([0.0; 3], mix(ground, EDGE, covers(ring(p, 0.496, 0.006), size)), covers(p - 0.5, size)), 1.0)
    });
    big.to_rgb().resize(1024, 1024, Filter::Lanczos)
}

/// A Windows icon of these pictures, each stored as a PNG.
fn ico(images: &[Img]) -> Result<Vec<u8>, String> {
    let pngs = images.iter().map(file::png).collect::<Result<Vec<_>, _>>()?;
    let mut out = vec![0, 0, 1, 0];
    out.extend((images.len() as u16).to_le_bytes());
    let mut at = 6 + 16 * images.len();
    for (i, png) in images.iter().zip(&pngs) {
        out.extend([i.w as u8, i.h as u8, 0, 0, 1, 0, 32, 0]); // 256 is written as 0
        out.extend((png.len() as u32).to_le_bytes());
        out.extend((at as u32).to_le_bytes());
        at += png.len();
    }
    out.extend(pngs.concat());
    Ok(out)
}

/// An RGBA picture laid on an RGB one.
fn lay(on: &mut Img, img: &Img, x: usize, y: usize) {
    on.paste_masked(&img.to_rgb(), x as i64, y as i64, &alpha(img));
}

/// Every size on dark and on light, and the small ones four times as large, their pixels as they are.
fn sheet(images: &[Img]) -> Img {
    let mut out = Img::new(1100, 520, 3, &[7, 11, 20]);
    lay(&mut out, &images[images.len() - 1], 20, 20);
    for (row, ground) in [[32u8; 3], [243; 3]].iter().enumerate() {
        let top = 300 + row * 100;
        out.paste(&Img::new(1060, 90, 3, ground), 20, top as i64);
        let mut x = 36;
        for i in images[..images.len() - 1].iter().rev() {
            lay(&mut out, i, x, top + 45 - i.h / 2);
            x += i.w + 24;
        }
    }
    let mut x = 300;
    for i in &images[..4] {
        let px = (0..i.h * 4).flat_map(|y| (0..i.w * 4).flat_map(move |x| i.px[(y / 4 * i.w + x / 4) * 4..][..4].to_vec())).collect();
        lay(&mut out, &Img { w: i.w * 4, h: i.h * 4, c: 4, px }, x, 20);
        x += i.w * 4 + 30;
    }
    out
}

pub fn main(root: &Path, preview: Option<&Path>) -> Result<(), String> {
    let images = SIZES.map(icon);
    if let Some(dir) = preview {
        let out = dir.join("preview.png");
        file::save(&out, &sheet(&images))?;
        file::save(&dir.join("badge.png"), &badge())?;
        println!("{}", out.display());
        return Ok(());
    }
    let assets = root.join("ui").join("assets");
    let write = |name: &str, bytes: &[u8]| std::fs::write(assets.join(name), bytes).map_err(|e| format!("{name}: {e}"));
    file::save(&root.join("assets").join("badge.png"), &badge())?;
    file::save(&assets.join("icon.png"), &images[images.len() - 1])?;
    write("WaveForm.ico", &ico(&images)?)?;
    write("icon_48.rgba", &icon(48).px)?; // the window's own icon (title bar, taskbar): raw RGBA, read without decoding
    println!("{}", assets.display());
    Ok(())
}
