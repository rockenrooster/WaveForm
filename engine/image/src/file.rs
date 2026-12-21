//! Picture files: read as Pillow reads them (the badge someone chose, the cover ffmpeg hands over as a PNG), PNGs written.

use std::io::Cursor;
use std::path::Path;

use waveform_core::config;

use crate::pil::Img;

/// A picture file, as RGB, or RGBA when it is transparent (or has a palette with transparent colours).
pub fn open(path: &Path) -> Result<Img, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    decode(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn decode(bytes: &[u8]) -> Result<Img, String> {
    if bytes.starts_with(b"\x89PNG") {
        return decode_png(bytes);
    }
    let img = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    let (w, h) = (img.width() as usize, img.height() as usize);
    Ok(if img.color().has_alpha() { Img { w, h, c: 4, px: img.into_rgba8().into_raw() } } else { Img { w, h, c: 3, px: img.into_rgb8().into_raw() } })
}

fn decode_png(bytes: &[u8]) -> Result<Img, String> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let indexed = reader.info().color_type == png::ColorType::Indexed;
    let keyed = reader.info().trns.is_some() && !indexed; // one colour of an RGB or grey file said to be clear: Pillow shows it
    let mut px = vec![0; reader.output_buffer_size().ok_or("too large")?];
    let info = reader.next_frame(&mut px).map_err(|e| e.to_string())?;
    px.truncate(info.buffer_size());
    let (w, h) = (info.width as usize, info.height as usize);
    let img = match info.color_type {
        png::ColorType::Grayscale => Img { w, h, c: 1, px }.to_rgb(),
        png::ColorType::GrayscaleAlpha => Img { w, h, c: 4, px: px.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect() },
        png::ColorType::Rgba => Img { w, h, c: 4, px },
        _ => Img { w, h, c: 3, px },
    };
    Ok(if keyed { img.to_rgb() } else { img })
}

/// An L, RGB or RGBA picture as a PNG.
pub fn png(img: &Img) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, img.w as u32, img.h as u32);
    enc.set_color(match img.c {
        1 => png::ColorType::Grayscale,
        3 => png::ColorType::Rgb,
        _ => png::ColorType::Rgba,
    });
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(&img.px).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(out)
}

/// An RGB picture as a JPEG.
pub fn jpeg(img: &Img, quality: u8) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality);
    enc.encode(&img.to_rgb().px, img.w as u32, img.h as u32, image::ExtendedColorType::Rgb8).map_err(|e| e.to_string())?;
    Ok(out)
}

/// A picture file, whole or not at all (the app counts a file there as a picture): .jpg and .jpeg a JPEG of quality 90, any
/// other name a PNG.
pub fn save(path: &Path, img: &Img) -> Result<(), String> {
    let small = path.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
    let bytes = if small == "jpg" || small == "jpeg" { jpeg(img, 90)? } else { png(img)? };
    config::write_atomic(path, &bytes).map_err(|e| format!("{}: {e}", path.display()))
}
