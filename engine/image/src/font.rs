//! A font at a size, as Pillow's ImageFont.truetype draws it: FreeType's hinted outlines (skrifa, a port of FreeType's
//! scaler and TrueType interpreter), its rasterizer (crate::raster) and Pillow's own layout (_imagingft.c without raqm:
//! every glyph at its hinted advance, which is a whole number of pixels, its bitmap on whole pixels).

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

use skrifa::instance::{LocationRef, NormalizedCoord, Size};
use skrifa::outline::{DrawSettings, HintingInstance, HintingOptions, OutlineGlyphCollection, OutlinePen};
use skrifa::raw::TableProvider;
use skrifa::{FontRef, GlyphId, MetadataProvider};

use crate::pil::Img;
use crate::raster::{self, Contour, Pt, Tag};

/// A font file, read once and kept for the life of the program (a handful: the looks' font and the fallbacks).
pub struct FontFile {
    pub path: String,
    pub data: &'static [u8],
    font: FontRef<'static>,
    outlines: OutlineGlyphCollection<'static>,
}

static FILES: LazyLock<Mutex<HashMap<String, Arc<FontFile>>>> = LazyLock::new(Default::default);

/// The font file at `path` (the first font of a collection).
pub fn open(path: &str) -> Result<Arc<FontFile>, String> {
    let mut files = FILES.lock().unwrap();
    if let Some(f) = files.get(path) {
        return Ok(f.clone());
    }
    let data: &'static [u8] = Vec::leak(std::fs::read(path).map_err(|e| format!("{path}: {e}"))?);
    let font = FontRef::from_index(data, 0).map_err(|e| format!("{path} is not a font: {e}"))?;
    let outlines = font.outline_glyphs();
    let file = Arc::new(FontFile { path: path.to_owned(), data, font, outlines });
    files.insert(path.to_owned(), file.clone());
    Ok(file)
}

/// One glyph at a size: its hinted advance and its picture.
pub struct Glyph {
    pub advance: i32, // 26.6, a whole number of pixels
    /// FT_Glyph_Get_CBox in pixels: xMin, yMin, xMax, yMax, y up
    pub cbox: [i32; 4],
    pub left: i32,
    pub top: i32,
    pub w: usize,
    pub h: usize,
    pub coverage: Vec<u8>,
}

pub struct Font {
    file: Arc<FontFile>,
    pub size: u32,
    coords: Vec<NormalizedCoord>,
    hinter: HintingInstance,
    pub ascent: i32,
    pub descent: i32,
    glyphs: Mutex<HashMap<u32, Arc<Glyph>>>,
}

type Key = (String, u32, String);
static FONTS: LazyLock<Mutex<HashMap<Key, Arc<Font>>>> = LazyLock::new(Default::default);
const KEPT: usize = 64;

/// text._font: ImageFont.truetype(path, size), then set_variation_by_name(weight) when it is a variable font that has a
/// named instance of that name ("" or no such name: its own weight).
pub fn font(path: &str, size: u32, weight: &str) -> Result<Arc<Font>, String> {
    let key = (path.to_owned(), size, weight.to_owned());
    if let Some(f) = FONTS.lock().unwrap().get(&key) {
        return Ok(f.clone());
    }
    let f = Arc::new(Font::new(open(path)?, size, weight)?);
    let mut kept = FONTS.lock().unwrap();
    if kept.len() >= KEPT {
        kept.clear();
    }
    kept.insert(key, f.clone());
    Ok(f)
}

/// ft_var_to_normalized: a design location on the font's axes, in FreeType's 16.16 arithmetic, then cut down to the 2.14
/// that skrifa takes. Cut, not rounded: Bahnschrift's SemiBold comes to 32767 / 65536, a hair under a half, and at a
/// half every odd delta would round the other way.
fn normalized(font: &FontRef, design: &[f32]) -> Vec<NormalizedCoord> {
    let div = |a: i64, b: i64| ((a << 16) + (b >> 1)) / b;
    let div_fix = |a: i64, b: i64| if a < 0 { -div(-a, b) } else { div(a, b) };
    let mul_div = |a: i64, b: i64, c: i64| {
        let (ab, s) = (a * b, (a * b).signum() * c.signum());
        s * ((ab.abs() + (c.abs() >> 1)) / c.abs())
    };
    let avar = font.avar().ok();
    let maps = avar.as_ref().map(|a| a.axis_segment_maps());
    let mut out: Vec<i64> = font
        .axes()
        .iter()
        .zip(design)
        .map(|(axis, &v)| {
            let fixed = |x: f32| (f64::from(x) * 65536.0).round() as i64;
            let (lo, def, hi, v) = (fixed(axis.min_value()), fixed(axis.default_value()), fixed(axis.max_value()), fixed(v));
            match v.cmp(&def) {
                std::cmp::Ordering::Greater => {
                    if v >= hi {
                        0x10000
                    } else {
                        div_fix(v - def, hi - def)
                    }
                }
                std::cmp::Ordering::Less => {
                    if v <= lo {
                        -0x10000
                    } else {
                        div_fix(v - def, def - lo)
                    }
                }
                std::cmp::Ordering::Equal => 0,
            }
        })
        .collect();
    if let Some(maps) = maps {
        for (v, map) in out.iter_mut().zip(maps.iter().filter_map(Result::ok)) {
            let pairs: Vec<(i64, i64)> =
                map.axis_value_maps().iter().map(|m| (i64::from(m.from_coordinate().to_bits()) * 4, i64::from(m.to_coordinate().to_bits()) * 4)).collect();
            if let Some(j) = (1..pairs.len()).find(|&j| *v < pairs[j].0) {
                let ((f0, t0), (f1, t1)) = (pairs[j - 1], pairs[j]);
                *v = mul_div(*v - f0, t1 - t0, f1 - f0) + t0;
            }
        }
    }
    out.into_iter().map(|v| NormalizedCoord::from_bits((v / 4) as i16)).collect()
}

/// PIXEL(x): 26.6 to the nearest whole pixel, halves up.
fn pixel(x: i32) -> i32 {
    ((x + 32) & -64) >> 6
}

/// The outline's points back out of the pen's path: every on-curve point it draws to but the ones TrueType leaves out
/// (halfway between two control points), which the rasterizer works out itself, where FreeType does: after the glyph
/// has been moved onto its bitmap.
#[derive(Default)]
struct Points {
    contours: Vec<Contour>,
    segs: Vec<(Vec<Pt>, Pt)>, // the control points of each line (none) or curve, and where it ends
    start: Option<Pt>,
}

fn pt(x: f32, y: f32) -> Pt {
    Pt { x: (f64::from(x) * 64.0).round() as i32, y: (f64::from(y) * 64.0).round() as i32 }
}

fn halfway(a: Pt, b: Pt) -> Pt {
    Pt { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }
}

impl Points {
    fn finish(&mut self) {
        let Some(start) = self.start.take() else { return };
        let segs = std::mem::take(&mut self.segs);
        let conic = |i: usize| segs.get(i).filter(|s| s.0.len() == 1).map(|s| s.0[0]);
        let last = segs.len().wrapping_sub(1);
        let mut c: Contour = Vec::new();
        let implied = matches!((conic(0), conic(last)), (Some(a), Some(z)) if segs[last].1 == start && halfway(z, a) == start);
        if !implied {
            c.push((start, Tag::On));
        }
        for (i, (controls, end)) in segs.iter().enumerate() {
            let tag = if controls.len() == 1 { Tag::Conic } else { Tag::Cubic };
            c.extend(controls.iter().map(|&p| (p, tag)));
            let between = matches!((conic(i), conic(i + 1)), (Some(a), Some(b)) if halfway(a, b) == *end);
            let closing = i == last && *end == start && !controls.is_empty();
            if !between && !closing {
                c.push((*end, Tag::On));
            }
        }
        self.contours.push(c);
    }
}

impl OutlinePen for Points {
    fn move_to(&mut self, x: f32, y: f32) {
        self.finish();
        self.start = Some(pt(x, y));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.segs.push((Vec::new(), pt(x, y)));
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.segs.push((vec![pt(cx, cy)], pt(x, y)));
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        self.segs.push((vec![pt(ax, ay), pt(bx, by)], pt(x, y)));
    }
    fn close(&mut self) {
        self.finish();
    }
}

impl Font {
    fn new(file: Arc<FontFile>, size: u32, weight: &str) -> Result<Font, String> {
        if size == 0 {
            return Err("font size must be greater than 0, not 0".into());
        }
        let mut coords = Vec::new();
        if !weight.is_empty() {
            let named = file.font.named_instances();
            let name = |id| file.font.localized_strings(id).english_or_first().map(|s| s.to_string()).unwrap_or_default();
            if let Some(i) = named.iter().find(|i| name(i.subfamily_name_id()) == weight) {
                coords = normalized(&file.font, &i.user_coords().collect::<Vec<f32>>());
            }
        }
        let hinter = HintingInstance::new(&file.outlines, Size::new(size as f32), LocationRef::new(&coords), HintingOptions::default())
            .map_err(|e| format!("{}: {e}", file.path))?;
        // FT_Request_Size's metrics: the face's own ascender and descender, scaled, out to whole pixels
        let m = file.font.metrics(Size::unscaled(), LocationRef::default());
        let upem = i64::from(file.font.head().map_err(|e| e.to_string())?.units_per_em().max(1));
        let scale = ((i64::from(size) * 64 * 65536) + (upem >> 1)) / upem;
        let fix = |v: f32| {
            let ab = v as i64 * scale;
            (ab + 0x8000 + (ab >> 63)) >> 16
        };
        let ascent = pixel(((fix(m.ascent) + 63) & -64) as i32);
        let descent = -pixel((fix(m.descent) & -64) as i32);
        Ok(Font { file, size, coords, hinter, ascent, descent, glyphs: Mutex::default() })
    }

    pub fn path(&self) -> &str {
        &self.file.path
    }

    fn gid(&self, ch: char) -> GlyphId {
        self.file.font.charmap().map(ch).unwrap_or_default()
    }

    /// The glyph, hinted and drawn (kept: a line of lyrics draws each letter many times over).
    pub fn glyph(&self, ch: char) -> Arc<Glyph> {
        self.glyph_id(self.gid(ch))
    }

    fn glyph_id(&self, id: GlyphId) -> Arc<Glyph> {
        if let Some(g) = self.glyphs.lock().unwrap().get(&id.to_u32()) {
            return g.clone();
        }
        let g = Arc::new(self.draw(id));
        self.glyphs.lock().unwrap().insert(id.to_u32(), g.clone());
        g
    }

    fn draw(&self, id: GlyphId) -> Glyph {
        let mut pen = Points::default();
        let mut blank = Glyph { advance: 0, cbox: [0; 4], left: 0, top: 0, w: 0, h: 0, coverage: Vec::new() };
        let Some(outline) = self.file.outlines.get(id) else { return blank };
        let metrics = match outline.draw(DrawSettings::hinted(&self.hinter, false), &mut pen) {
            Ok(m) => m,
            Err(_) => return blank,
        };
        pen.finish();
        let advance = metrics.advance_width.unwrap_or_else(|| {
            self.file.font.glyph_metrics(Size::new(self.size as f32), LocationRef::new(&self.coords)).advance_width(id).unwrap_or(0.0).round()
        });
        blank.advance = (f64::from(advance) * 64.0).round() as i32;
        let mut contours = pen.contours;
        if contours.is_empty() {
            return blank;
        }
        let all = || contours.iter().flatten().map(|p| p.0);
        let (x0, x1) = (all().map(|p| p.x).min().unwrap(), all().map(|p| p.x).max().unwrap());
        let (y0, y1) = (all().map(|p| p.y).min().unwrap(), all().map(|p| p.y).max().unwrap());
        let b = [x0 >> 6, y0 >> 6, (x1 + 63) >> 6, (y1 + 63) >> 6];
        let (w, h) = ((b[2] - b[0]) as usize, (b[3] - b[1]) as usize);
        for p in contours.iter_mut().flatten() {
            p.0 = Pt { x: p.0.x - b[0] * 64, y: p.0.y - b[1] * 64 };
        }
        let coverage = raster::render(&contours, w, h, metrics.has_overlaps);
        Glyph { cbox: b, left: b[0], top: b[3], w, h, coverage, ..blank }
    }

    /// text_layout_fallback: each character's glyph and its advance, the old "kern" table's pairs in them the way Pillow
    /// adds them (whole pixels, as 64ths).
    fn layout(&self, text: &str) -> Vec<(Arc<Glyph>, i32)> {
        let kern = self.file.font.kern().ok();
        let upem = i64::from(self.file.font.head().map(|h| h.units_per_em()).unwrap_or(1).max(1));
        let scale = ((i64::from(self.size) * 64 * 65536) + (upem >> 1)) / upem;
        let mut out: Vec<(Arc<Glyph>, i32)> = Vec::new();
        let mut last: Option<GlyphId> = None;
        for ch in text.chars() {
            let id = self.gid(ch);
            if let (Some(kern), Some(before)) = (&kern, last.filter(|b| b.to_u32() != 0 && id.to_u32() != 0)) {
                let units: i64 = kern
                    .subtables()
                    .filter_map(Result::ok)
                    .filter(|t| t.is_horizontal() && !t.is_cross_stream() && !t.is_state_machine() && !t.is_variable())
                    .filter_map(|t| match t.kind() {
                        Ok(skrifa::raw::tables::kern::SubtableKind::Format0(f)) => f.kerning(before, id),
                        _ => None,
                    })
                    .map(i64::from)
                    .sum();
                let ab = units * scale;
                let mut x = (ab + 0x8000 + (ab >> 63)) >> 16;
                if self.size < 25 {
                    x = (x.abs() * i64::from(self.size) + 12) / 25 * x.signum();
                }
                let x = ((x + 32) & -64) as i32;
                if let Some(o) = out.last_mut() {
                    o.1 += pixel(x);
                }
            }
            let g = self.glyph_id(id);
            let adv = g.advance;
            out.push((g, adv));
            last = Some(id);
        }
        out
    }

    /// FreeTypeFont.getlength: pixels.
    pub fn length(&self, text: &str) -> f64 {
        f64::from(self.layout(text).iter().map(|g| g.1).sum::<i32>()) / 64.0
    }

    /// bounding_box_and_anchors with anchor "la": (width, height, x offset, y offset).
    fn bounds(&self, glyphs: &[(Arc<Glyph>, i32)]) -> (i32, i32, i32, i32) {
        let (mut x0, mut x1, mut y0, mut y1, mut position) = (0, 0, 0, 0, 0);
        for (g, adv) in glyphs {
            let px = pixel(position);
            position += adv;
            x1 = x1.max(pixel(position)).max(g.cbox[2] + px);
            x0 = x0.min(g.cbox[0] + px);
            y1 = y1.max(g.cbox[3]);
            y0 = y0.min(g.cbox[1]);
        }
        let anchor = if glyphs.is_empty() { 0 } else { self.ascent };
        (x1 - x0, y1 - y0, x0, anchor - y1)
    }

    /// FreeTypeFont.getbbox: (left, top, right, bottom) from the text's origin (its left end, the top of the ascent).
    pub fn bbox(&self, text: &str) -> (i32, i32, i32, i32) {
        let (w, h, x, y) = self.bounds(&self.layout(text));
        (x, y, x + w, y + h)
    }

    /// FreeTypeFont.getmask2: the text's coverage, and where its corner is from the whole-pixel part of its origin.
    /// start: the fraction of a pixel the origin has beyond that.
    fn mask(&self, text: &str, start: (f32, f32)) -> (Img, i32, i32) {
        let glyphs = self.layout(text);
        let (w, h, xo, yo) = self.bounds(&glyphs);
        let (w, h) = (w + f64::from(start.0).ceil() as i32, h + f64::from(start.1).ceil() as i32);
        let mut im = Img::new(w.max(0) as usize, h.max(0) as usize, 1, &[0]);
        if glyphs.is_empty() || w == 0 || h == 0 {
            return (im, xo, yo);
        }
        let (mut x, mut x_min, mut y_max) = (0, 0, 0);
        for (g, adv) in &glyphs {
            y_max = y_max.max(g.top);
            x_min = x_min.min(g.left + pixel(x));
            x += adv;
        }
        let mut x = f64::from((-x_min as f32 + 0.0 + start.0) * 64.0).round() as i32;
        let py = pixel(f64::from((-y_max as f32 - 0.0 - start.1) * 64.0).round() as i32);
        for (g, adv) in &glyphs {
            let (xx, yy) = (pixel(x) + g.left, -(py + g.top));
            let (from, to) = ((-xx).max(0), (g.w as i32).min(w - xx));
            for (row, line) in g.coverage.chunks_exact(g.w.max(1)).enumerate() {
                let y = yy + row as i32;
                if y < 0 || y >= h {
                    continue;
                }
                for k in from..to {
                    let a = u32::from(line[k as usize]);
                    if a > 0 {
                        let t = &mut im.px[(y * w + xx + k) as usize];
                        let under = u32::from(*t) * (255 - a) + 128;
                        *t = if *t > 0 { (a + (((under >> 8) + under) >> 8)).min(255) as u8 } else { a as u8 };
                    }
                }
            }
            x += adv;
        }
        (im, xo, yo)
    }

    /// ImageDraw.text((x, y), text, fill, font) on an L picture.
    pub fn text(&self, im: &mut Img, x: f64, y: f64, text: &str, fill: u8) {
        let (mask, xo, yo) = self.mask(text, (x.fract() as f32, y.fract() as f32));
        im.fill_masked(fill, x.trunc() as i64 + i64::from(xo), y.trunc() as i64 + i64::from(yo), &mask);
    }
}
