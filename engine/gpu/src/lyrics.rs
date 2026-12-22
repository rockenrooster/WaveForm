//! A song's lyrics in one style, for one engine: the pictures of the lines (made when first needed) and what the final pass draws at
//! each moment. Everything is drawn after the grade, like the title card (shaders/post/composite.glsl), so the text never blooms or
//! smears.
//!
//! The styles (config [look] lyrics_style, Settings in the app; the owner chose the first three from draft videos):
//!
//! - karaoke: the line being sung, large, filling with colour from left to right as it is sung; the next one under it, small and dim,
//!   which moves up when its turn comes.
//! - highlight: karaoke's layout, but the line lights up whole when its turn comes: no fill that follows the singing (the owner: "a
//!   version of #1 that doesn't have the sing along animation and just highlights the whole line").
//! - rise: one line; each word rises into place and lights up as it is sung, then settles to white.
//! - cinema: one line, quiet and lightly spaced, as written (capitals were "jarring"); a hairline under it draws itself out as the line
//!   is sung.
//!
//! To make room the figure (badge, spectrum, clock) rises and shrinks a little in a song with lyrics: LAYOUT, applied by the engine to
//! the Default looks, unless Settings say not to (config [look] lyrics_room).

use waveform_core::lyrics::{GAP_CLEAR, Lyric, STYLES};
use waveform_image::lyric::{self, Role};
use waveform_image::text::Face;

use crate::engine::Engine;
use crate::gl::{Kind, Texture};

/// The figure's lift (p units, + is up) and scale in a song with lyrics.
pub const LAYOUT: (f64, f64) = (0.15, 0.85);
/// ... after a gap that cleared the screen, the next line shows this long before it starts.
const PREVIEW: f64 = 1.5;
/// Words per line the word styles animate one by one (the rest go with the last).
const MAX_WORDS: usize = 32;
/// How much a soft band at the bottom darkens the picture under the lyrics: on the worlds, and for cinema.
const SCRIM_WORLD: f64 = 0.42;
const SCRIM_CINEMA: f64 = 0.30;
/// Lines whose pictures stay in video memory.
const KEPT: usize = 14;

struct Pic {
    tex: Texture,
    p: lyric::Pic,
}

/// A line on screen now: whose picture, its centre, its scale, how clear, how far along (each row's), and how it is drawn.
struct Slot {
    pic: (usize, Role),
    at: (f64, f64),
    scale: (f64, f64),
    alpha: f64,
    fill: (f64, f64),
    mode: u8,
    /// rise: each word's x0, x1 (texture u; 2 more on a second row), how far it has risen, its glow
    words: Vec<[f32; 4]>,
}

pub struct Track {
    pub lines: Vec<Lyric>,
    style: &'static str,
    face: Face,
    accent: [f64; 3],
    scrim: f64,
    world: bool,
    pics: Vec<((usize, Role), Pic)>,
}

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How far along the line (texture u) the singing is at t, through each word as it is sung: on its first row, and on the
/// second of a line wrapped on two, which fills once the first has. The last word fills until the line has been sung, when
/// the file says (a held note).
fn filled(lyr: &Lyric, pic: &lyric::Pic, t: f64) -> (f64, f64) {
    let n = lyr.words.len().min(pic.words.len());
    if n == 0 {
        return if t >= lyr.t0 { (1.0, 1.0) } else { (0.0, 0.0) };
    }
    if t < lyr.words[0] {
        return (pic.words[0].0 - 0.002, 0.0);
    }
    for k in 0..n {
        let w0 = lyr.words[k];
        let w1 = if k + 1 < n {
            lyr.words[k + 1]
        } else {
            let letters = waveform_core::py::split(&lyr.text).nth(k).map_or(0, |w| w.chars().count());
            lyr.t1.min(lyr.end.filter(|e| *e > w0).unwrap_or(w0 + 0.6 + 0.08 * letters as f64))
        };
        if t < w1 {
            let along = (t - w0) / (w1 - w0).max(1e-3);
            let a = smooth(along) * 0.85 + 0.15 * along.clamp(0.0, 1.0);
            let u = pic.words[k].0 + a * (pic.words[k].1 - pic.words[k].0);
            return if k < pic.n0 { (u, 0.0) } else { (1.0, u) };
        }
    }
    (1.0, 1.0)
}

impl Track {
    /// world: the look is a world, not one of the Default looks (their cover backdrop is calm enough).
    pub fn new(lines: Vec<Lyric>, style: &str, pal: &[[f32; 3]], font_path: &str, world: bool) -> Result<Track, String> {
        let style = STYLES.into_iter().find(|s| *s == style).unwrap_or(STYLES[0]);
        let hot: [f32; 3] = if pal.len() >= 5 { std::array::from_fn(|c| 0.55 * pal[4][c] + 0.45 * pal[3][c]) } else { [1.0, 0.8, 0.5] };
        let top = f64::from(hot[0].max(hot[1]).max(hot[2])).max(1e-3) as f32; // its hue at full brightness
        let accent = hot.map(|c| f64::from(c / top).clamp(0.0, 1.0).powf(1.0 / 2.2)); // the shader lightens it for the letters, not for the glow
        let scrim = if world { SCRIM_WORLD } else { 0.0f64 }.max(if style == "cinema" { SCRIM_CINEMA } else { 0.0 });
        let lines = lines.into_iter().filter(|l| !waveform_core::py::strip(&l.text).is_empty()).collect();
        Ok(Track { lines, style, face: Face::new(font_path)?, accent, scrim, world, pics: Vec::new() })
    }

    fn pic(&mut self, eng: &Engine, key: (usize, Role)) -> Result<&lyric::Pic, String> {
        let at = match self.pics.iter().position(|p| p.0 == key) {
            Some(i) => i,
            None => {
                let p = lyric::pic(&self.face, &self.lines[key.0].text, key.1, eng.w, eng.h)?;
                let tex = Texture::new(&eng.ctx, p.img.w, p.img.h, 4, Kind::Byte, Some(&p.img.px))?;
                tex.mipmaps();
                tex.clamp();
                tex.anisotropy(8.0);
                self.pics.push((key, Pic { tex, p }));
                if self.pics.len() > KEPT {
                    self.pics.remove(0); // a song's worth of lines need not stay in video memory
                }
                self.pics.len() - 1
            }
        };
        Ok(&self.pics[at].1.p)
    }

    /// 0..1: how much of the screen's bottom the lyrics hold now (the title card gives way to them).
    pub fn presence(&self, t: f64) -> f64 {
        self.lines.first().map_or(0.0, |l| smooth((t - (l.t0 - 1.2)) / 1.0))
    }

    /// What is on screen at t, at most three lines. kick: the kick, times how big the moment is.
    fn slots(&mut self, eng: &Engine, t: f64, kick: f64) -> Result<Vec<Slot>, String> {
        let (w, h) = (eng.w as f64, eng.h as f64);
        let mut slots: Vec<Slot> = Vec::new();
        let next = self.lines.partition_point(|l| l.t0 <= t);
        let cur = next.checked_sub(1); // the line being sung or last sung
        let next = (next < self.lines.len()).then_some(next);
        let line = |k: usize| &self.lines[k];
        let lift = if self.style == "cinema" { 0.0 } else { -0.0035 * h * kick };
        let full = |pic, at, scale, alpha, fill, mode| Slot { pic, at, scale, alpha, fill, mode, words: Vec::new() };
        match self.style {
            "karaoke" | "highlight" => {
                let small = f64::from(Role::Small.spec(eng.h).0) / f64::from(Role::Big.spec(eng.h).0);
                let whole = self.style == "highlight"; // the line lights up whole (mode 5), not as it is sung
                let (y_cur, y_next) = (0.868 * h, 0.936 * h);
                if let Some(k) = cur.and_then(|k| k.checked_sub(1)) {
                    // the line before: leaves upwards as this one takes its place
                    let prev = line(k);
                    let o = smooth((t - prev.t1) / 0.28);
                    if o < 1.0 && t >= prev.t0 {
                        slots.push(full((k, Role::Big), (w / 2.0, y_cur - 0.045 * h * o + lift), (1.0, 1.0), 1.0 - o, (1.0, 1.0), if whole { 5 } else { 1 }));
                    }
                }
                if let Some(k) = cur.filter(|&k| t < line(k).t1 + 0.3) {
                    let c = line(k).clone();
                    let m = smooth((t - c.t0) / 0.32); // it was the small line under: it moves up and grows into place
                    let o = smooth((t - c.t1) / 0.28); // after it is sung (and before a pause) it leaves upwards
                    let s = small + (1.0 - small) * m;
                    let y = y_next + (y_cur - y_next) * m - 0.045 * h * o;
                    let alpha = (0.55 + 0.45 * m) * (1.0 - o);
                    let (fill, mode) = if whole {
                        let lit = smooth((t - c.t0 + 0.04) / 0.20); // lit as its turn comes, in a fifth of a second
                        ((lit, lit), 5)
                    } else {
                        (filled(&c, self.pic(eng, (k, Role::Big))?, t), 1) // (row 1, row 2)
                    };
                    slots.push(full((k, Role::Big), (w / 2.0, y + lift), (s, s), alpha, fill, mode));
                }
                if let Some(n) = next {
                    // the line after: small and dim under it
                    let l = &self.lines[n];
                    let together = cur.map(|k| &self.lines[k]).filter(|c| l.t0 - c.t1 < GAP_CLEAR);
                    let appear = together.map_or(l.t0 - PREVIEW, |c| c.t0 + 0.12);
                    let a = 0.55 * smooth((t - appear) / 0.35);
                    if a > 0.002 && t < l.t0 {
                        slots.push(full((n, Role::Big), (w / 2.0, y_next), (small, small), a, (0.0, 0.0), 2));
                    }
                }
            }
            "rise" => {
                let y = 0.884 * h;
                for k in cur.into_iter().chain(next) {
                    let l = self.lines[k].clone();
                    if t < l.t0 - 0.2 || t > l.t1 + 0.5 {
                        continue;
                    }
                    let out = smooth((t - (l.t1 - 0.05)) / 0.20); // leaving: lifts and fades, out of the next one's way
                    let p = self.pic(eng, (k, Role::Rise))?;
                    let words = p
                        .words
                        .iter()
                        .take(MAX_WORDS)
                        .enumerate()
                        .map(|(j, &(x0, x1))| {
                            let ws = l.words.get(j).or(l.words.last()).copied().unwrap_or(l.t0);
                            let r = smooth((t - (ws - 0.06)) / 0.22);
                            let g = (-(t - ws).max(0.0) / 0.5).exp() * r;
                            let row = if j >= p.n0 { 2.0 } else { 0.0 }; // a wrapped line's second row: 2 further on, as the shader looks
                            [(x0 + row) as f32, (x1 + row) as f32, r as f32, g as f32]
                        })
                        .collect();
                    let slot = full((k, Role::Rise), (w / 2.0, y + lift - out * 0.065 * h), (1.0, 1.0), 1.0 - out, (0.0, 0.0), 3);
                    slots.push(Slot { words, ..slot });
                }
            }
            _ => {
                let y = 0.880 * h;
                for k in cur.and_then(|k| k.checked_sub(1)).into_iter().chain(cur).chain(next) {
                    let l = &self.lines[k];
                    let follows = k > 0 && l.t0 - self.lines[k - 1].t1 < 0.3;
                    let a = smooth((t - if follows { l.t0 + 0.02 } else { l.t0 - 0.30 }) / 0.36) * (1.0 - smooth((t - (l.t1 - 0.22)) / 0.22));
                    if a <= 0.002 {
                        continue;
                    }
                    let grow = 1.0 + 0.03 * (1.0 - smooth((t - (l.t0 - 0.30)) / 0.7)); // the spacing settles as it comes in
                    let along = smooth((t - l.t0) / (l.t1 - l.t0).max(0.5));
                    slots.push(full((k, Role::Cinema), (w / 2.0, y), (grow, 1.0), a, (along, along), 4));
                }
            }
        }
        slots.truncate(3);
        Ok(slots)
    }

    /// Sets the final pass's lyrics uniforms (and binds up to three line pictures) for time t. kick: the kick times how big
    /// the moment is; impact: a drop landing.
    pub fn bind(&mut self, eng: &Engine, t: f64, kick: f64, impact: f64) {
        // a line whose picture cannot be made (its font went away) is left out, and said once a line
        let slots = self.slots(eng, t, kick).and_then(|slots| {
            slots.iter().try_for_each(|s| self.pic(eng, s.pic).map(|_| ()))?;
            Ok(slots)
        });
        let slots = slots.unwrap_or_else(|e| {
            eprintln!("warning: a line of the lyrics could not be drawn ({e})");
            Vec::new()
        });
        let p = eng.composite();
        p.select();
        for n in 0..3 {
            let unit = 6 + n as u32;
            let name = |what: &str| format!("u_l{what}{n}");
            let Some(s) = slots.get(n) else {
                eng.black.bind(unit);
                p.set(&name("k"), &[1.0, 1.0, 0.0, 0.0]);
                p.set(&name("m"), &[0.0; 4]);
                continue;
            };
            let pic = &self.pics.iter().find(|x| x.0 == s.pic).expect("made above").1;
            pic.tex.bind(unit);
            let (pw, ph, size) = (pic.p.img.w as f64, pic.p.img.h as f64, f64::from(pic.p.size));
            p.set(&name("b"), &[s.at.0, s.at.1, pw / 4.0, ph / 4.0]); // half size on screen: 2x texture
            p.set(&name("k"), &[s.scale.0, s.scale.1, s.alpha.clamp(0.0, 1.0), s.fill.0]);
            let em = 2.0 * size / pw; // one em in texture u (the picture is at 2x)
            // cinema: where its hairline goes, pixels under the picture's centre (under the baseline, clear of g, p, y)
            let rule = if s.mode == 4 { (pic.p.base - 0.5) * ph / 2.0 + 0.42 * size } else { 0.0 };
            p.set(
                &name("m"),
                &match s.mode {
                    1 => [1.0, em, pic.p.split, s.fill.1], // karaoke: a line on two rows, the second's fill under split
                    3 if n < 2 && !s.words.is_empty() => [3.0, em, pic.p.split, s.words.len() as f64],
                    mode => [f64::from(mode), pic.p.left, pic.p.ink_w, rule],
                },
            );
            if !s.words.is_empty() && n < 2 {
                let mut rows = [[0f32; 4]; MAX_WORDS];
                rows[..s.words.len()].copy_from_slice(&s.words);
                p.write(&name("w"), &rows);
            }
        }
        // The band comes in before the first line and goes after the last: not on and off with each line, which was a step
        let scrim = match (self.lines.first(), self.lines.last()) {
            (Some(a), Some(z)) => self.scrim * (smooth((t - (a.t0 - 1.2)) / 1.0) * smooth((z.t1 + 1.5 - t) / 1.5)),
            _ => 0.0,
        };
        let h = eng.h as f64;
        p.set("u_lyr_on", &[f64::from(u8::from(!slots.is_empty() || scrim > 0.002))]);
        p.set("u_lyr_accent", &self.accent);
        p.set("u_lyr_glow", &[0.55 + 0.6 * kick + 1.2 * impact]);
        p.set("u_lyr_scrim", &[scrim]);
        p.set("u_lyr_band", &if self.world { [0.72 * h, 0.96 * h] } else { [0.80 * h, 1.0 * h] });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use waveform_image::pil::Img;

    /// karaoke's fill: a wrapped line's second row waits for the first; a held last word fills until
    /// the line is sung.
    #[test]
    fn the_fill_follows_the_singing() {
        let words = vec![(0.1, 0.4), (0.5, 0.9), (0.2, 0.7)];
        let img = Img { w: 100, h: 100, c: 4, px: Vec::new() };
        let pic = lyric::Pic { img, ink_w: 0.0, words, left: 0.1, base: 0.5, size: 10, split: 0.5, n0: 2 };
        let lyr = Lyric { t0: 10.0, t1: 20.0, text: "One two three".into(), words: vec![10.0, 11.0, 12.0], timed_words: true, end: Some(16.0) };
        let f = |t| filled(&lyr, &pic, t);
        assert!(f(10.5).1 == 0.0 && 0.1 < f(10.5).0 && f(10.5).0 < 0.4 && f(12.5).0 == 1.0 && 0.2 < f(12.5).1 && f(12.5).1 < 0.7);
        assert!(0.2 < f(15.0).1 && f(15.0).1 < 0.7 && f(16.5) == (1.0, 1.0));
    }
}
