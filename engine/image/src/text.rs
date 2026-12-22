//! Text set properly for the video: the font's own pair kerning read from its GPOS table, its weights, and a fallback for
//! letters it does not have. Every letter is placed by hand at its hinted advance: at a letter's plain advance "AV", "To" or
//! "Ty" keep gaps a typesetter would close, and at the size lyrics are shown that looks cheap.
//!
//! A variable font's kerning is read at its default instance (its variation deltas are left out): for the weights in between
//! the difference is a fraction of a pixel.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex};

use crate::font::{self, Font};
use crate::pil::Img;
use waveform_core::py::{is_space, split};

pub const BAHNSCHRIFT: &str = r"C:\Windows\Fonts\bahnschrift.ttf";
/// Letters the main font lacks (CJK, Thai, Hindi, Hebrew, Arabic...) come from the first of these that has them.
pub const FALLBACKS: [&str; 8] = [
    r"C:\Windows\Fonts\segoeui.ttf",
    r"C:\Windows\Fonts\YuGothM.ttc",
    r"C:\Windows\Fonts\msyh.ttc",
    r"C:\Windows\Fonts\malgun.ttf",
    r"C:\Windows\Fonts\Nirmala.ttc",
    r"C:\Windows\Fonts\leelawui.ttf",
    r"C:\Windows\Fonts\seguisym.ttf",
    r"C:\Windows\Fonts\seguiemj.ttf",
];

/// The tables of a TrueType or OpenType file (the first font of a collection).
struct Sfnt {
    data: &'static [u8],
    tables: HashMap<[u8; 4], usize>,
}

impl Sfnt {
    fn new(data: &'static [u8]) -> Option<Sfnt> {
        let mut s = Sfnt { data, tables: HashMap::new() };
        let off = if data.get(..4)? == b"ttcf" { s.u32(12)? as usize } else { 0 };
        for i in 0..s.u16(off + 4)? as usize {
            let at = off + 12 + 16 * i;
            s.tables.insert(data.get(at..at + 4)?.try_into().ok()?, s.u32(at + 8)? as usize);
        }
        Some(s)
    }

    fn u16(&self, o: usize) -> Option<u32> {
        Some(u32::from(u16::from_be_bytes(self.data.get(o..o + 2)?.try_into().ok()?)))
    }

    fn i16(&self, o: usize) -> Option<i32> {
        Some(self.u16(o)? as u16 as i16 as i32)
    }

    fn u32(&self, o: usize) -> Option<u32> {
        Some(u32::from_be_bytes(self.data.get(o..o + 4)?.try_into().ok()?))
    }

    /// Unicode code point to glyph id (format 4 and 12 subtables of a Unicode encoding; the first that has it decides).
    fn cmap(&self) -> Option<HashMap<u32, u32>> {
        let base = *self.tables.get(b"cmap")?;
        let mut out = HashMap::new();
        for i in 0..self.u16(base + 2)? as usize {
            let at = base + 4 + 8 * i;
            if !matches!((self.u16(at)?, self.u16(at + 2)?), (3, 1 | 10) | (0, 3 | 4 | 6)) {
                continue;
            }
            let t = base + self.u32(at + 4)? as usize;
            match self.u16(t)? {
                4 => {
                    let segs = self.u16(t + 6)? as usize / 2;
                    let (ends, starts) = (t + 14, t + 16 + 2 * segs);
                    let (deltas, ranges) = (starts + 2 * segs, starts + 4 * segs);
                    for s in 0..segs {
                        let (end, start) = (self.u16(ends + 2 * s)?, self.u16(starts + 2 * s)?);
                        let (delta, ro) = (self.i16(deltas + 2 * s)?, self.u16(ranges + 2 * s)? as usize);
                        for c in start..=end.min(0xFFFE) {
                            let g = if ro == 0 {
                                (c as i32 + delta) & 0xFFFF
                            } else {
                                match self.u16(ranges + 2 * s + ro + 2 * (c - start) as usize)? {
                                    0 => 0,
                                    g => (g as i32 + delta) & 0xFFFF,
                                }
                            };
                            if g != 0 {
                                out.entry(c).or_insert(g as u32);
                            }
                        }
                    }
                }
                12 => {
                    for k in 0..self.u32(t + 12)? as usize {
                        let at = t + 16 + 12 * k;
                        let (start, end, g0) = (self.u32(at)?, self.u32(at + 4)?, self.u32(at + 8)?);
                        for c in start..=end.min(0x10_FFFF) {
                            out.entry(c).or_insert(g0 + c - start);
                        }
                    }
                }
                _ => {}
            }
        }
        Some(out)
    }

    /// Glyph id to coverage index.
    fn coverage(&self, o: usize) -> Option<HashMap<u32, u32>> {
        let n = self.u16(o + 2)?;
        let mut out = HashMap::new();
        for i in 0..n {
            if self.u16(o)? == 1 {
                out.insert(self.u16(o + 4 + 2 * i as usize)?, i);
                continue;
            }
            let at = o + 4 + 6 * i as usize;
            let (start, end, first) = (self.u16(at)?, self.u16(at + 2)?, self.u16(at + 4)?);
            for g in start..=end {
                out.insert(g, first + g - start);
            }
        }
        Some(out)
    }

    /// Glyph id to class (class 0 for glyphs not listed).
    fn classes(&self, o: usize) -> Option<HashMap<u32, u32>> {
        let mut out = HashMap::new();
        if self.u16(o)? == 1 {
            let start = self.u16(o + 2)?;
            for i in 0..self.u16(o + 4)? {
                out.insert(start + i, self.u16(o + 6 + 2 * i as usize)?);
            }
            return Some(out);
        }
        for i in 0..self.u16(o + 2)? as usize {
            let at = o + 4 + 6 * i;
            let c = self.u16(at + 4)?;
            for g in self.u16(at)?..=self.u16(at + 2)? {
                out.insert(g, c);
            }
        }
        Some(out)
    }

    /// The XAdvance of a ValueRecord at o (0 when the record has none).
    fn x_advance(&self, o: usize, fmt: u32) -> Option<i32> {
        if fmt & 4 == 0 {
            return Some(0);
        }
        self.i16(o + 2 * (fmt & 3).count_ones() as usize) // XPlacement, YPlacement come first
    }

    /// The pair adjustments of the GPOS "kern" feature, in font units.
    fn kerning(&self) -> Option<Kerning> {
        let mut k = Kerning::default();
        let Some(&g) = self.tables.get(b"GPOS") else { return Some(k) };
        let (features, lookups) = (g + self.u16(g + 6)? as usize, g + self.u16(g + 8)? as usize);
        let mut wanted = BTreeSet::new();
        for i in 0..self.u16(features)? as usize {
            let at = features + 2 + 6 * i;
            if self.data.get(at..at + 4)? == b"kern" {
                let f = features + self.u16(at + 4)? as usize;
                for j in 0..self.u16(f + 2)? as usize {
                    wanted.insert(self.u16(f + 4 + 2 * j)? as usize);
                }
            }
        }
        for li in wanted {
            let lk = lookups + self.u16(lookups + 2 + 2 * li)? as usize;
            for s in 0..self.u16(lk + 4)? as usize {
                let mut st = lk + self.u16(lk + 6 + 2 * s)? as usize;
                let mut kind = self.u16(lk)?;
                if kind == 9 {
                    // extension: the real subtable is further on
                    kind = self.u16(st + 2)?;
                    st += self.u32(st + 4)? as usize;
                }
                if kind == 2 {
                    self.pair_pos(st, &mut k)?;
                }
            }
        }
        Some(k)
    }

    fn pair_pos(&self, st: usize, k: &mut Kerning) -> Option<()> {
        let (fmt, cov, vf1, vf2) = (self.u16(st)?, self.u16(st + 2)? as usize, self.u16(st + 4)?, self.u16(st + 6)?);
        let coverage = self.coverage(st + cov)?;
        let size = |f: u32| 2 * (f & 0xFF).count_ones() as usize;
        let (s1, s2) = (size(vf1), size(vf2));
        if fmt == 1 {
            let n = self.u16(st + 8)?;
            for (&first, &ci) in coverage.iter().filter(|(_, ci)| **ci < n) {
                let ps = st + self.u16(st + 10 + 2 * ci as usize)? as usize;
                for j in 0..self.u16(ps)? as usize {
                    let rec = ps + 2 + j * (2 + s1 + s2);
                    let v = self.x_advance(rec + 2, vf1)?;
                    if v != 0 {
                        k.pairs.entry((first, self.u16(rec)?)).or_insert(v);
                    }
                }
            }
        } else if fmt == 2 {
            let (cd1, cd2) = (self.u16(st + 8)? as usize, self.u16(st + 10)? as usize);
            let (n1, n2) = (self.u16(st + 12)?, self.u16(st + 14)?);
            let mut values = HashMap::new();
            for a in 0..n1 {
                for b in 0..n2 {
                    let v = self.x_advance(st + 16 + (a * n2 + b) as usize * (s1 + s2), vf1)?;
                    if v != 0 {
                        values.insert((a, b), v);
                    }
                }
            }
            if !values.is_empty() {
                k.tables.push(ClassTable { covered: coverage.into_keys().collect(), first: self.classes(st + cd1)?, second: self.classes(st + cd2)?, values });
            }
        }
        Some(())
    }
}

struct ClassTable {
    covered: std::collections::HashSet<u32>,
    first: HashMap<u32, u32>,
    second: HashMap<u32, u32>,
    values: HashMap<(u32, u32), i32>,
}

#[derive(Default)]
pub struct Kerning {
    pairs: HashMap<(u32, u32), i32>,
    tables: Vec<ClassTable>,
}

impl Kerning {
    /// Font units between glyphs a and b. The first subtable that covers the pair decides.
    pub fn get(&self, a: u32, b: u32) -> i32 {
        if let Some(&v) = self.pairs.get(&(a, b)) {
            return v;
        }
        let class = |m: &HashMap<u32, u32>, g| m.get(&g).copied().unwrap_or(0);
        self.tables.iter().find(|t| t.covered.contains(&a)).map_or(0, |t| t.values.get(&(class(&t.first, a), class(&t.second, b))).copied().unwrap_or(0))
    }
}

struct Tables {
    cmap: HashMap<u32, u32>,
    kern: Kerning,
    upm: u32,
}

static TABLES: LazyLock<Mutex<HashMap<String, Arc<Tables>>>> = LazyLock::new(Default::default);

fn tables(path: &str) -> Result<Arc<Tables>, String> {
    if let Some(t) = TABLES.lock().unwrap().get(path) {
        return Ok(t.clone());
    }
    let read = |s: &Sfnt| Some(Tables { cmap: s.cmap()?, kern: s.kerning()?, upm: s.u16(s.tables.get(b"head")? + 18)? });
    let t = Sfnt::new(font::open(path)?.data).as_ref().and_then(read).ok_or(format!("{path}: its tables could not be read"))?;
    let t = Arc::new(t);
    TABLES.lock().unwrap().insert(path.to_owned(), t.clone());
    Ok(t)
}

/// One letter of a line: the left edge of its advance and the advance, pixels at the layout size, and which file draws it.
#[derive(Clone, Debug)]
pub struct Glyph {
    pub ch: char,
    pub x: f64,
    pub advance: f64,
    pub font: Arc<str>,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub text: String,
    pub size: u32,
    pub weight: String,
    pub glyphs: Vec<Glyph>,
    /// pixels at the layout size
    pub width: f64,
    pub ascent: i32,
    pub descent: i32,
    /// (first letter, end letter, x0, x1) of each word, pixels
    pub words: Vec<(usize, usize, f64, f64)>,
}

pub struct Face {
    pub path: Arc<str>,
    tables: Arc<Tables>,
}

impl Face {
    /// The font at `path`, or Bahnschrift when it is not there.
    pub fn new(path: &str) -> Result<Face, String> {
        let path = if !path.is_empty() && Path::new(path).exists() { path } else { BAHNSCHRIFT };
        Ok(Face { path: path.into(), tables: tables(path)? })
    }

    fn glyph(&self, ch: char) -> u32 {
        self.tables.cmap.get(&(ch as u32)).copied().unwrap_or(0)
    }

    /// Font units between two letters of this font.
    pub fn kerning(&self, a: char, b: char) -> i32 {
        self.tables.kern.get(self.glyph(a), self.glyph(b))
    }

    fn source(&self, ch: char) -> Arc<str> {
        if self.tables.cmap.contains_key(&(ch as u32)) || is_space(ch) {
            return self.path.clone();
        }
        let has = |p: &&&str| Path::new(p).exists() && tables(p).is_ok_and(|t| t.cmap.contains_key(&(ch as u32)));
        FALLBACKS.iter().find(has).map_or_else(|| self.path.clone(), |p| (*p).into())
    }

    fn font(&self, source: &Arc<str>, size: u32, weight: &str) -> Result<Arc<Font>, String> {
        font::font(source, size, if *source == self.path { weight } else { "" })
    }

    /// Places every letter: its advance, plus the pair kerning with the letter before it (same font), plus `tracking` em
    /// of letter spacing.
    pub fn layout(&self, text: &str, size: u32, weight: &str, tracking: f64) -> Result<Line, String> {
        let f = font::font(&self.path, size, weight)?;
        let em = f64::from(size);
        let mut glyphs: Vec<Glyph> = Vec::new();
        let mut x = 0.0;
        for ch in text.chars() {
            let src = self.source(ch);
            if let Some(before) = glyphs.last().filter(|g| src == self.path && g.font == self.path) {
                x += f64::from(self.kerning(before.ch, ch)) * em / f64::from(self.tables.upm);
            }
            let advance = self.font(&src, size, weight)?.length(ch.encode_utf8(&mut [0; 4]));
            glyphs.push(Glyph { ch, x, advance, font: src });
            x += advance + tracking * em;
        }
        let width = x - if glyphs.is_empty() { 0.0 } else { tracking * em };
        let mut words = Vec::new();
        let mut i = 0;
        while i < glyphs.len() {
            if is_space(glyphs[i].ch) {
                i += 1;
                continue;
            }
            let j = (i..glyphs.len()).find(|&j| is_space(glyphs[j].ch)).unwrap_or(glyphs.len());
            words.push((i, j, glyphs[i].x, glyphs[j - 1].x + glyphs[j - 1].advance));
            i = j;
        }
        Ok(Line { text: text.to_owned(), size, weight: weight.to_owned(), glyphs, width, ascent: f.ascent, descent: f.descent, words })
    }

    /// The line as an L coverage picture, drawn at `scale` times its layout size, with `pad` em of empty border all round.
    /// (picture, left, top): where the line's origin (its left edge, the top of the ascent) sits in it.
    pub fn render(&self, line: &Line, scale: u32, pad: f64) -> Result<(Img, i32, i32), String> {
        let size = line.size * scale;
        let margin = (pad * f64::from(size)).round_ties_even() as i32;
        let w = (line.width * f64::from(scale)) as i32 + 2 * margin + 2;
        let h = (line.ascent + line.descent) * scale as i32 + 2 * margin;
        let mut img = Img::new(w.max(1) as usize, h.max(1) as usize, 1, &[0]);
        for g in line.glyphs.iter().filter(|g| !is_space(g.ch)) {
            let x = f64::from(margin) + g.x * f64::from(scale);
            self.font(&g.font, size, &line.weight)?.text(&mut img, x, f64::from(margin), g.ch.encode_utf8(&mut [0; 4]), 255);
        }
        Ok((img, margin, margin))
    }
}

/// `text` set at `size`, or smaller (down to 0.78 of it) to fit max_width, or else broken into two balanced rows at the
/// largest size that fits (lyrics are never cut).
pub fn fit(face: &Face, text: &str, size: u32, max_width: f64, weight: &str, tracking: f64) -> Result<Vec<Line>, String> {
    const MIN_SCALE: f64 = 0.78;
    let em = f64::from(size);
    let line = face.layout(text, size, weight, tracking)?;
    if line.width <= max_width {
        return Ok(vec![line]);
    }
    let smaller = ((em * MIN_SCALE) as u32).max((em * max_width / line.width.max(1.0)).round_ties_even() as u32);
    if f64::from(smaller) >= em * MIN_SCALE {
        return Ok(vec![face.layout(text, smaller, weight, tracking)?]);
    }
    let words: Vec<&str> = split(text).collect();
    let mut best: Option<(f64, String, String)> = None;
    for k in 1..words.len() {
        // the break that leaves the rows most even
        let (a, b) = (words[..k].join(" "), words[k..].join(" "));
        let (wa, wb) = (face.layout(&a, size, weight, tracking)?.width, face.layout(&b, size, weight, tracking)?.width);
        let wide = if wb > wa { wb } else { wa };
        if best.as_ref().is_none_or(|(w, ..)| wide < *w) {
            best = Some((wide, a, b));
        }
    }
    let Some((wide, a, b)) = best else { return Ok(vec![face.layout(text, smaller, weight, tracking)?]) };
    let s2 = size.min((em * max_width / wide.max(1.0)) as u32);
    Ok(vec![face.layout(&a, s2, weight, tracking)?, face.layout(&b, s2, weight, tracking)?])
}
