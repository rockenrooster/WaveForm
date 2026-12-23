//! A song dressed for a look on one engine: what the preview tool's stills and the app's pictures share. The song keeps its
//! cover's pictures, the stage its scenes compiled, so a second picture costs tens of milliseconds.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use serde_json::Value;
use waveform_core::analysis::project::Features;
use waveform_core::analysis::{frame_at, ms_of};
use waveform_core::colors::{self, Tuning};
use waveform_core::scenes::Meta;
use waveform_core::{cache, config, difflib, mood, motion, np};
use waveform_gpu::{Engine, React, Scene, Shot, badge_px};
use waveform_image::cover::{self, Dress, Memo, Sprite};
use waveform_image::file;
use waveform_image::pil::Img;

/// Frames simulated before a still of a feedback scene.
pub const PREROLL: usize = 150;

/// The song's cover without its black bars, or WaveForm's badge when it has no picture.
pub fn load_cover(root: &Path, cfg: &Value, song: &Path) -> Result<Img, String> {
    let frame = waveform_media::first_frame(&song.to_string_lossy()).and_then(|png| file::decode(&png).ok());
    let img = frame.map_or_else(|| cover::emblem(root, cfg["look"]["badge"].as_str().unwrap_or("")), Ok)?;
    Ok(cover::crop(&img))
}

/// load_cover() kept on disk (cache::Cache::cover): ffmpeg takes 0.3 s.
pub fn cover_art(root: &Path, cfg: &Value, song: &Path) -> Result<Img, String> {
    let path = cache::Cache::new(root).cover(song)?;
    if let Ok(img) = file::open(&path) {
        cache::touch(&path);
        return Ok(img.to_rgb());
    }
    let img = load_cover(root, cfg, song)?;
    if let Ok(png) = file::png(&img) {
        let _ = config::write_atomic(&path, &png); // a cache that cannot be written only costs the next run
    }
    Ok(img)
}

/// config.toml [react] with the song's own reactions in its place.
pub fn reacting(cfg: &Value, own: Option<&Tuning>) -> React {
    let of = |key: &str| own.and_then(|t| t.react.iter().find(|r| r.0 == key)).map(|r| r.1).or(cfg["react"][key].as_f64()).unwrap_or(1.0);
    React {
        camera: of("camera"),
        kick_light: of("kick_light"),
        flash: of("flash"),
        voice: of("voice"),
        stereo: cfg["react"]["stereo"].as_bool().unwrap_or(false),
    }
}

pub struct Song {
    pub path: PathBuf,
    pub f: Features,
    pub art: Arc<Img>,
    /// the pictures made of its cover so far
    pub memo: Memo,
    /// the look's colours asked for last: working them out of the cover takes a while
    palettes: Vec<(String, (String, Vec<String>))>,
    measure: Option<mood::Measure>,
    /// where its measures are kept for the library's mood scale (load_song)
    moods: Option<mood::Book>,
    /// the mood scale its pictures are made on
    pub scale: mood::Scale,
    /// the mood of the look it keeps, whose pictures are made: in place of its own
    pub kept_mood: Option<(f64, f64)>,
}

/// What a picture is asked for with, besides the world and the moment (preview's options, an app request's item).
#[derive(Clone, Debug)]
pub struct Ask {
    /// cover, emblem, demo, or a palettes.json name
    pub palette: String,
    /// a ring style, none, or auto: the world's first
    pub ring: String,
    /// the world alone: no ring, no cover
    pub no_disc: bool,
    pub seed: f64,
    /// the song's own colours
    pub tuning: Option<Tuning>,
}

impl Default for Ask {
    fn default() -> Ask {
        Ask { palette: "cover".into(), ring: "auto".into(), no_disc: false, seed: 0.37, tuning: None }
    }
}

impl Song {
    pub fn new(path: PathBuf, f: Features, art: Arc<Img>) -> Song {
        let (memo, palettes, scale) = (Memo::default(), Vec::new(), mood::Scale::default());
        Song { path, f, art, memo, palettes, measure: None, moods: None, scale, kept_mood: None }
    }

    /// Its analysis is another (its drops, a setting): the cover and the pictures made of it stay.
    pub fn heard_again(&mut self, f: Features) {
        (self.f, self.measure) = (f, None);
    }

    pub fn name(&self) -> String {
        config::title_of(&self.path)
    }

    /// The song's measures, worked out once.
    pub fn measure(&mut self) -> mood::Measure {
        *self.measure.get_or_insert_with(|| {
            let m = mood::measure(&self.f, cover::lightness(&self.art));
            if let Some(moods) = &self.moods {
                moods.note(&self.path, &m);
            }
            m
        })
    }

    /// The song's place on the mood map, as a render finds it.
    pub fn mood(&mut self) -> (f64, f64) {
        self.kept_mood.unwrap_or_else(|| mood::place(&self.measure(), &self.scale))
    }

    /// (song_gain, song_soft) of the song's mood.
    pub fn size(&mut self) -> (f64, f64) {
        let m = Some(self.mood());
        (motion::song_gain(m), motion::song_soft(m))
    }

    /// (the palette in force, its five colours): the one asked for, with the song's own colours when the asking holds them.
    pub fn colors(&mut self, root: &Path, world: &Meta, ask: &Ask) -> Result<(String, Vec<String>), String> {
        let name = if ask.palette == "demo" { world.get("demo_palette").as_str().unwrap_or("static") } else { &ask.palette };
        let key = format!("{name} {:?}", ask.tuning);
        if let Some((_, kept)) = self.palettes.iter().find(|p| p.0 == key) {
            return Ok(kept.clone());
        }
        let made = cover::look_colors(root, &self.art, name, ask.tuning.as_ref())?;
        if self.palettes.len() >= 32 {
            self.palettes.remove(0);
        }
        self.palettes.push((key, made.clone()));
        Ok(made)
    }

    /// (the picture behind u_art, the disc's sprite) of the song's cover for this look, a frame h pixels high.
    pub fn pictures(&mut self, root: &Path, cfg: &Value, ask: &Ask, h: usize, world: &Meta, discs: &[[f64; 3]]) -> Result<(Arc<Img>, Arc<Sprite>), String> {
        let own = ask.tuning.as_ref();
        let tuned = own.is_some_and(Tuning::recolored);
        let (name, cols) = if world.is_emblem() && !tuned {
            (if ask.palette == "cover" { "cover" } else { "emblem" }.to_owned(), None) // the channel look: the cover as backdrop, the badge in the disc
        } else {
            let (name, cols) = self.colors(root, world, ask)?;
            (name, Some(cols))
        };
        let wrap = world.on("wrapped") || own.is_some_and(|t| t.wrap) && world.on("wrap");
        let dress = Dress {
            root,
            meta: world,
            palette: &name,
            px: badge_px(h, discs, world, wrap),
            colors: cols.as_deref(),
            badge: cfg["look"]["badge"].as_str().unwrap_or(""),
            tuned,
            disc: own.and_then(|t| t.badge.as_deref()),
            equalizer: own.is_some_and(|t| t.equalizer) && (world.is_emblem() || wrap),
            wrap,
            fit: if world.is_emblem() { colors::framing(own).0 } else { 0.0 },
            badge_recolor: cfg["look"]["badge_recolor"].as_bool().unwrap_or(true),
            cover_recolor: cfg["look"]["cover_recolor"].as_bool().unwrap_or(false),
        };
        dress.dress(&self.art, &mut self.memo)
    }
}

/// A song's path: `arg` is one, or a title from songs_dir; without it, the song config.toml names under `key`.
pub fn find_song(cfg: &Value, arg: Option<&str>, key: &str) -> Result<PathBuf, String> {
    let arg = arg.filter(|a| !a.is_empty());
    if let Some(p) = arg.map(PathBuf::from).filter(|p| p.is_file()) {
        return Ok(p);
    }
    let songs = config::songs_in(Path::new(cfg["songs_dir"].as_str().unwrap_or("")));
    let titles: Vec<String> = songs.iter().map(|p| config::title_of(p)).collect();
    let want = arg.or(cfg[key].as_str().filter(|k| !k.is_empty())).or(titles.first().map(String::as_str)).ok_or("No songs.")?;
    if let Some(i) = titles.iter().position(|t| t.to_lowercase() == want.to_lowercase()) {
        return Ok(songs[i].clone());
    }
    let near = difflib::close(want, titles.iter().map(String::as_str));
    let hint = if near.is_empty() { String::new() } else { format!(" Did you mean: {}?", near.join(", ")) };
    Err(format!("No song called \"{want}\".{hint}"))
}

/// A song with its analysis (the settings') and its cover, both kept on disk.
pub fn load_song(root: &Path, cfg: &Value, path: &Path, fps: usize) -> Result<Song, String> {
    let art = Arc::new(cover_art(root, cfg, path)?);
    let mut song = Song::new(path.to_owned(), cache::features_with(root, path, fps, cfg)?, art);
    let moods = mood::Book::new(root);
    (song.scale, song.moods) = (moods.scale(), Some(moods));
    Ok(song)
}

/// Three representative frames: a calm one, a mid-energy one, and a kick inside the first drop.
pub fn moments(f: &Features) -> [(&'static str, usize); 3] {
    let (e, k, d, level) = (f.get("energy"), f.get("kick"), f.get("drop"), f.get("level"));
    let quiet: Vec<usize> = (0..f.n).filter(|&i| i > 3 * f.fps && d[i] < 0.01 && level[i] > 0.15).collect();
    let pool = if quiet.is_empty() { (0..f.n).collect() } else { quiet };
    let kick = |a: usize, b: usize| a + np::argmax(&k[a..b]); // land on a hit so the reactive parts show
    let pick = |pct: f64| {
        let target = np::percentile(&pool.iter().map(|&i| e[i]).collect::<Vec<f32>>(), pct);
        let j = pool[np::argmin(&pool.iter().map(|&i| (e[i] - target).abs()).collect::<Vec<f32>>())];
        kick(j.saturating_sub(f.fps / 2), (j + f.fps / 2).min(f.n))
    };
    let j = f.drops.first().map_or_else(|| np::argmax(e), |d| ((d.0 + 5.0) * f.fps as f64) as usize);
    [("calm", pick(20.0)), ("groove", pick(80.0)), ("drop", kick(j.saturating_sub(f.fps).min(f.n - 1), (j + f.fps).min(f.n)))]
}

/// A still's frame: one of moments(), or a time in seconds on its nearest frame.
pub fn frame_index(f: &Features, at: &str) -> Result<usize, String> {
    if let Some(m) = moments(f).into_iter().find(|m| m.0 == at) {
        return Ok(m.1);
    }
    let t = waveform_core::py::to_float(at).ok_or_else(|| format!("could not convert string to float: '{at}'"))?;
    Ok(frame_at(ms_of(t), 1000, f.fps).clamp(0, f.n as i64 - 1) as usize)
}

/// One engine, its scenes compiled once each, and the cover it holds now.
pub struct Stage {
    pub eng: Engine,
    root: PathBuf,
    scenes: HashMap<String, Rc<RefCell<Scene>>>,
    shown: (Option<Arc<Img>>, Option<Arc<Sprite>>),
}

impl Stage {
    pub fn new(root: &Path, w: usize, h: usize, samples: usize) -> Result<Stage, String> {
        Ok(Stage { eng: Engine::new(root, w, h, samples)?, root: root.to_owned(), scenes: HashMap::new(), shown: (None, None) })
    }

    pub fn scene(&mut self, id: &str) -> Result<Rc<RefCell<Scene>>, String> {
        if let Some(s) = self.scenes.get(id) {
            return Ok(s.clone());
        }
        let s = Rc::new(RefCell::new(self.eng.load(id)?));
        self.scenes.insert(id.to_owned(), s.clone());
        Ok(s)
    }

    /// The name of the ring this world shows: --ring's style, or the world's first; None with --no-disc.
    pub fn ring_name(&self, world: &Scene, ask: &Ask) -> Option<String> {
        (!ask.no_disc).then(|| if ask.ring == "auto" { world.rings[0].clone() } else { ask.ring.clone() })
    }

    pub fn ring(&mut self, world: &Scene, ask: &Ask) -> Result<Option<Rc<RefCell<Scene>>>, String> {
        self.ring_name(world, ask).map(|r| self.scene(&format!("circle_{r}"))).transpose()
    }

    /// Load this song's cover into the engine, the song's size and the world's own softness, as the pipeline sets them. A
    /// picture the engine holds already is not sent again. drop: a second scene for the drops, beside the world.
    pub fn dress(&mut self, cfg: &Value, song: &mut Song, ask: &Ask, world: &Scene, drop: Option<&Scene>) -> Result<(), String> {
        (self.eng.song, self.eng.soft) = song.size();
        self.eng.hit_soft = world.meta.num("hit_soft", 0.0);
        self.eng.ring_soft = world.meta.num("ring_soft", 0.0);
        self.eng.ring_hold = world.meta.num("ring_hold", 0.0);
        self.eng.react = reacting(cfg, ask.tuning.as_ref());
        (self.eng.cover_fit, self.eng.vignette, self.eng.cover_light) = colors::framing(ask.tuning.as_ref());
        let discs: Vec<[f64; 3]> = std::iter::once(world).chain(drop).map(|w| w.disc).collect();
        let (back, sprite) = song.pictures(&self.root, cfg, ask, self.eng.h, &world.meta, &discs)?;
        if !self.shown.0.as_ref().is_some_and(|b| Arc::ptr_eq(b, &back)) {
            self.eng.set_art(&back)?;
            self.shown.0 = Some(back);
        }
        let sprite = (!ask.no_disc).then_some(sprite);
        let same = match (&self.shown.1, &sprite) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if !same {
            self.eng.set_cover(sprite.as_deref())?;
            self.shown.1 = sprite;
        }
        Ok(())
    }

    /// Frame i as it is with these colours, the scene's history made first when it keeps one.
    pub fn render_still(&mut self, f: &Features, world: &mut Scene, i: usize, pal: &[[f32; 3]], seed: f64, ring: Option<&Rc<RefCell<Scene>>>) -> Img {
        let shot = Shot { mix: 0.0, pal, seed, fade: 1.0, overlay: 0.0 };
        let mut ring = ring.map(|r| r.borrow_mut());
        if world.feedback() {
            world.reset();
            for j in i.saturating_sub(PREROLL)..i {
                self.eng.frame(f, j, world, None, ring.as_deref_mut(), &shot);
            }
        }
        let px = self.eng.frame(f, i, world, None, ring.as_deref_mut(), &shot);
        Img { w: self.eng.w, h: self.eng.h, c: 3, px }
    }

    /// The look's colours as the shaders take them.
    pub fn pal(&self, song: &mut Song, world: &Meta, ask: &Ask) -> Result<Vec<[f32; 3]>, String> {
        Ok(song.colors(&self.root, world, ask)?.1.iter().map(|h| colors::hex_to_linear(h)).collect())
    }

    /// One frame as the video would show it: world + ring + cover for this song.
    pub fn shot(&mut self, cfg: &Value, song: &mut Song, world: &Rc<RefCell<Scene>>, i: usize, ask: &Ask) -> Result<Img, String> {
        let mut world = world.borrow_mut();
        self.dress(cfg, song, ask, &world, None)?;
        let pal = self.pal(song, &world.meta, ask)?;
        let ring = self.ring(&world, ask)?;
        Ok(self.render_still(&song.f, &mut world, i, &pal, ask.seed, ring.as_ref()))
    }
}
