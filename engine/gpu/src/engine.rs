//! GPU core: scene shader(s) -> bloom -> composite -> RGB bytes ready for ffmpeg. All of the look lives in shaders/. This only moves
//! data: uniforms and textures in, pixels out. The whole per-frame API is Engine::frame().

use std::cell::OnceCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use glow::HasContext;
use waveform_core::analysis::lead::{self, Lead, NOTES};
use waveform_core::analysis::project::Features;
use waveform_core::analysis::{HIST, N_BANDS, RATE, WAVE_N, frame_at};
use waveform_core::colors::{self, Vivid};
use waveform_core::first_light::Flight;
use waveform_core::growth::{self, Growth};
use waveform_core::motion::{self, BEATS, HITS, Row};
use waveform_core::record::{self, Record};
use waveform_core::scenes::{self, Fx, Meta, read_text};
use waveform_core::solid::{Moment, State};
use waveform_core::tape::{self, Tape};
use waveform_core::{badge, billow, rng, solid, voltage};
use waveform_image::cover::Sprite;
use waveform_image::pil::{Filter, Img};

use crate::context::Context;
use crate::field::{self, Field};
use crate::gl::{Kind, Program, Target, Texture};
use crate::lens::{DEPTH_UNIT, Lens};
use crate::lyrics::Track;
use crate::shaders::{self, Asks, FULL, Lib, STRIPS};
use crate::sim::{self, Sim};
use crate::solid::{Solid, UNITS};

/// Per-scene post settings (a scene's meta "post" overrides any of these; between two scenes they are mixed). punch: the house zoom-in
/// on each kick, times this (0: none, for a world whose camera flies: there it reads as the camera jolting forward). punch_impact: the
/// same for a drop's zoom (1 unless a world asks for none: whole-scene zoom can read as camera shake, and the kick's and the drop's
/// light do the work). flash: the drop's white flash times this (Voltage: its own strikes are the flash). ca: chromatic aberration.
#[derive(Clone, Copy, Debug)]
pub struct Post {
    pub bloom: f64,
    pub threshold: f64,
    pub exposure: f64,
    pub vignette: f64,
    pub ca: f64,
    pub grain: f64,
    pub sat: f64,
    pub contrast: f64,
    pub punch: f64,
    pub punch_impact: f64,
    pub flash: f64,
}

impl Post {
    fn of(meta: &Meta) -> Post {
        let p = |key: &str, otherwise: f64| meta.get("post")[key].as_f64().unwrap_or(otherwise);
        Post {
            bloom: p("bloom", 0.9),
            threshold: p("threshold", 0.7),
            exposure: p("exposure", 1.0),
            vignette: p("vignette", 0.35),
            ca: p("ca", 1.0),
            grain: p("grain", 1.0),
            sat: p("sat", 1.0),
            contrast: p("contrast", 1.0),
            punch: p("punch", 1.0),
            punch_impact: p("punch_impact", 1.0),
            flash: p("flash", 1.0),
        }
    }

    fn between(a: &Post, b: &Post, mix: f64) -> Post {
        let l = |x: f64, y: f64| (1.0 - mix) * x + mix * y;
        Post {
            bloom: l(a.bloom, b.bloom),
            threshold: l(a.threshold, b.threshold),
            exposure: l(a.exposure, b.exposure),
            vignette: l(a.vignette, b.vignette),
            ca: l(a.ca, b.ca),
            grain: l(a.grain, b.grain),
            sat: l(a.sat, b.sat),
            contrast: l(a.contrast, b.contrast),
            punch: l(a.punch, b.punch),
            punch_impact: l(a.punch_impact, b.punch_impact),
            flash: l(a.flash, b.flash),
        }
    }
}

/// House style: reactions every scene gets for free, so even a quiet scene lands the big moments. Everything a kick does is scaled by
/// how big the moment is (motion::hit_gain): the owner found the old flat reactions "too much in quiet parts and quiet songs and not
/// enough in big drops".
mod house {
    /// zoom-in on a kick at full size (the song's heaviest kicks inside a drop of an intense song), fraction of the frame. Was 0.019:
    /// "camera shake/zoom for normal kicks is still a little much, reduce 35%"
    pub const PUNCH: f64 = 0.0124;
    /// ... and on a drop impact
    pub const PUNCH_IMPACT: f64 = 0.045;
    /// white flash on drop impact (hides the scene cut)
    pub const FLASH: f64 = 1.0;
    /// resting chromatic aberration at the corners, uv units
    pub const CA: f64 = 0.0015;
    pub const CA_KICK: f64 = 0.006;
    pub const CA_IMPACT: f64 = 0.02;
    /// bloom pump at full size. Not more: on a bright scene it lifts the whole frame on every kick (preview qa, "flash")
    pub const BLOOM_KICK: f64 = 0.14;
    pub const BLOOM_IMPACT: f64 = 0.8;
    /// exposure dip while a drop builds
    pub const BUILD_DIM: f64 = 0.12;
    pub const BUILD_VIGNETTE: f64 = 0.25;
    pub const BUILD_DESAT: f64 = 0.15;
    pub const GRAIN: f64 = 0.018;
    /// share of the frame's bloom screened over the album cover, so a hot ring glows onto it
    pub const COVER_HAZE: f64 = 0.3;
    /// The voice (analysis::lead, since 2026-12-22; Voltage follows it in its own way): the glow and the light as a phrase swells and as it
    /// ends, more and less than the look's own, which stays the average ...
    pub const BLOOM_VOICE: f64 = 0.55;
    pub const LIGHT_VOICE: f64 = 0.10;
    /// ... and in stereo how much brighter the frame's edge is on the side the sound is on, how much darker on the other.
    pub const LEAN: f64 = 0.40;
}

/// How much of a kick's light a world shows: its u_kick, the bloom pump and the colour fringe on a kick are all times this. 0.75 since
/// the owner asked for "less intense normal kick brightness changes, maybe 25% less" in the channel look and then "apply same 25%
/// reduction as we did to default to rest of them". A world that is tuned by hand says its own in meta "kick_light" (emblem: 1, its
/// numbers already hold the reduction). The drop's ring is not a kick: it comes from u_hits and is untouched.
pub const KICK_LIGHT: f64 = 0.75;

/// Where a look finds the billows it asks for.
const BILLOW_UNIT: u32 = 16;

/// A scene compiled for one engine, with the textures it draws into.
pub struct Scene {
    pub id: String,
    pub meta: Meta,
    feedback: bool,
    post: Post,
    kick_light: f64,
    pub disc: [f64; 3],
    /// the ring styles it accepts, without the circle_ prefix
    pub rings: Vec<String>,
    fx: Fx,
    /// it carries the cover in its picture and lets nothing of the ring layer be seen (meta "cover": "world", alpha 0 everywhere;
    /// nor does it mirror it): the layer is not drawn for it
    ringless: bool,
    /// points drawn over it (meta "particles")
    pub particles: i32,
    prog: Program,
    /// what `prog` was compiled with; laid: it has the badge round the look's own body (meta "wrap", a song's own choice)
    asks: Asks,
    /// the other of the two, with the badge there or without, compiled when it is first wanted
    other: Option<Program>,
    /// it follows the voice, the notes and the stereo by itself (Voltage): the house's own answers to them stay out of it
    own_lead: bool,
    /// its solid things (meta "solid")
    solid: Option<Solid>,
    /// what is done to its light on the way to the picture (meta "lens"), and its simulation (meta "sim")
    lens: Option<Lens>,
    sim: Option<Sim>,
    /// its field of models (meta "field")
    field: Option<Field>,
    targets: Vec<Target>,
    cur: usize,
}

impl Scene {
    /// The scene's own program, then its solids', then their lamp's, then its particles' if they are drawn on their own.
    fn programs(&self) -> Vec<&Program> {
        let points = self.lens.iter().flat_map(|l| &l.points);
        let field = self.field.iter().flat_map(|f| std::iter::once(&f.prog).chain(&f.veil));
        std::iter::once(&self.prog).chain(self.solid.iter().flat_map(|s| [&s.prog, &s.dark])).chain(points).chain(field).collect()
    }

    /// The same and its simulation's: all that hear the song.
    fn listeners(&self) -> Vec<&Program> {
        self.programs().into_iter().chain(self.sim.iter().map(|s| &s.prog)).collect()
    }

    /// Where its textures are bound.
    fn wire(p: &Program) {
        p.select();
        let own = UNITS.into_iter().chain(sim::UNITS).chain([("u_depth", DEPTH_UNIT), ("u_billow", BILLOW_UNIT)]).chain(field::UNITS);
        for (name, unit) in ["u_spec", "u_wave", "u_prev", "u_art", "u_noise", "u_ring", "u_memory", "u_land", "u_sprite"].into_iter().zip(0..).chain(own) {
            p.set(name, &[f64::from(unit)]);
        }
    }

    /// Its solid things, asked where they are (Engine::load_asked).
    pub(crate) fn ask(&mut self, points: &[f32]) -> Result<(), String> {
        self.solid.as_mut().map_or(Ok(()), |s| s.ask(points))
    }

    pub(crate) fn said(&self) -> Vec<f32> {
        self.solid.as_ref().map(Solid::said).unwrap_or_default()
    }

    /// Its solid things alone, as the last sub-sample drew them: linear light times how much of the pixel they cover, and that. The top
    /// row first; none if it has none.
    pub fn solids(&self) -> Option<Vec<[f32; 4]>> {
        self.solid.as_ref().map(|s| s.drawn.read_light())
    }

    /// How much of each pixel they cover, 0..255, the bottom row first; and some rows of a field of its simulation, as the last frame drawn left them
    /// (flights.rs).
    pub(crate) fn covered(&self) -> Vec<u8> {
        self.solid.as_ref().map(|s| s.drawn.red()).unwrap_or_default()
    }

    pub(crate) fn state(&self, field: u32, first: usize, rows: usize) -> Vec<[f32; 4]> {
        self.sim.as_ref().map(|s| s.rows(field, first, rows)).unwrap_or_default()
    }

    /// The cover moves in its picture (Engine::place).
    pub fn moves(&self) -> bool {
        self.solid.as_ref().is_some_and(|s| s.maker.place.is_some())
    }

    /// It draws on its own frame before (a scene that keeps a history).
    pub fn feedback(&self) -> bool {
        self.feedback
    }

    /// What it drew last, before any post: linear light, and how much of the disc shows (alpha). The top row first.
    pub fn light(&self) -> Vec<[f32; 4]> {
        let held = self.targets.len();
        self.targets[(self.cur + held - 1) % held].read_light()
    }

    /// Clear feedback history (when a feedback scene comes back on screen).
    pub fn reset(&self) {
        for t in &self.targets {
            t.clear();
        }
    }
}

/// config.toml [react]: multipliers on the house reactions, or a song's own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct React {
    pub camera: f64,
    pub kick_light: f64,
    pub flash: f64,
    pub voice: f64,
    /// each side of the picture shows its own channel, and the light leans to the side the sound is on
    pub stereo: bool,
}

impl Default for React {
    fn default() -> React {
        React { camera: 1.0, kick_light: 1.0, flash: 1.0, voice: 1.0, stereo: false }
    }
}

/// Frame i's values as the engine hands them to the shaders: the analysis' scalars, with the kick impulse rebuilt from the
/// drum hits, the camera zoom, the badge's own movement in loud passages, how big the moment is and the hits themselves.
#[derive(Clone, Debug)]
pub struct Scalars {
    pub bass: f64,
    pub mid: f64,
    pub high: f64,
    pub level: f64,
    pub energy: f64,
    pub kick: f64,
    pub hit: f64,
    pub kick_acc: f64,
    pub hit_acc: f64,
    pub flow: f64,
    pub drop: f64,
    pub build: f64,
    pub impact: f64,
    pub loud: f64,
    pub hits: [[f32; 4]; HITS],
    pub zoom: f64,
    pub big: f64,
    pub loud_part: f64,
    pub badge: f64,
    pub dip: f64,
    pub kick_push: f64,
    /// seconds since the last drop began, a soft one too; 99 before the first
    pub drop_age: f64,
    /// the main drops: how many so far, seconds since the last, how many the song has, seconds to the next (motion::drops_at)
    pub drops: [f64; 4],
    pub soft: f64,
    /// the voice, its syllables, its swell (Lead::breath) and the notes, times [react] voice; the side the sound is on, 0 without [react] stereo
    pub voice: f64,
    pub syllable: f64,
    pub breath: f64,
    pub lean: f64,
    pub notes: [[f32; 4]; NOTES],
    /// the last kicks (motion::beats_at)
    pub beats: [[f32; 4]; BEATS],
}

/// The song being rendered, worked out once: its hit table and the motion made of it.
struct Song {
    id: u64,
    /// (song gain, how soft the hits, how soft the ring) the table was made with
    made: (f64, f64, f64),
    table: Vec<Row>,
    push: Vec<f32>,
    /// the badge's movement and each frame's kick weight
    badge: (Vec<f32>, Vec<f32>),
    discharge: Option<Vec<[[f32; 4]; voltage::ROWS]>>,
    /// the whole song as Heartwood's tree remembers it, and as the record Revolution plays
    growth: Option<(Growth, Texture)>,
    record: Option<(Record, Texture)>,
    /// the whole song as First Light shows it, and its flight for one variation of the look
    tape: Option<(Tape, Texture)>,
    rings: Option<(f64, Flight)>,
    /// the spectrum as the looks draw it (lead::rows): how much its notes stand out, whether each side has its own channel
    rows: Option<((f64, bool), Vec<u8>)>,
    /// what each look with solids remembers of it, by its maker
    /// when its first sound is, seconds
    begins: f64,
    states: HashMap<&'static str, Vec<State>>,
    clocks: HashMap<String, Vec<f64>>,
}

#[derive(Clone, Copy, Debug)]
struct Disc {
    at: [f64; 3],
    rest: f64,
    fx: [f64; 4],
    fx2: [f64; 3],
}

/// What frame() takes besides the song and the scenes.
#[derive(Clone, Copy, Debug)]
pub struct Shot<'a> {
    /// how much of the drop scene is on screen (0..1)
    pub mix: f64,
    /// five colours, linear rgb (colors::hex_to_linear)
    pub pal: &'a [[f32; 3]],
    /// 0..1, constant for the render
    pub seed: f64,
    /// global fade to black
    pub fade: f64,
    /// the title's opacity
    pub overlay: f64,
}

pub struct Engine {
    pub ctx: Rc<Context>,
    root: PathBuf,
    pub w: usize,
    pub h: usize,
    /// jittered sub-frames averaged per output frame (anti-aliasing and motion blur)
    samples: usize,
    /// fraction of the frame interval the sub-frames are spread over (0.5 = 180 degrees)
    pub(crate) shutter: f64,
    lib: Lib,
    spec: Texture,
    wave: Texture,
    noise: Texture,
    /// made when a look first reads it
    billow: OnceCell<Texture>,
    pub(crate) black: Rc<Texture>,
    art: Option<Texture>,
    /// what is vivid in it
    vivid: Vivid,
    overlay: Option<Texture>,
    cover: Option<Texture>,
    /// bloom pyramid, half res downwards
    mips: Vec<Target>,
    out: Target,
    p_down: Program,
    p_up: Program,
    p_comp: Program,
    /// drawn in the final pass when set
    pub lyrics: Option<Track>,
    /// the Default looks' lift and scale (lyrics::LAYOUT when they show)
    pub layout: (f64, f64),
    cover_k: f64,
    badge_light: u8,
    /// the badge's two inks, its left side's and its right side's
    inks: [[f64; 3]; 2],
    /// the look lays it round its own body (WF_WRAP): nothing is drawn in the disc
    wrap: bool,
    /// the song's size (motion::song_gain): scales every kick reaction
    pub song: f64,
    /// how smooth its hits are drawn (motion::song_soft)
    pub soft: f64,
    /// the world's own floor on that, for its hits (meta "hit_soft") and for the drop's ring alone (meta "ring_soft")
    pub hit_soft: f64,
    pub ring_soft: f64,
    /// how long the drop's row stays in u_hits (meta "ring_hold")
    pub ring_hold: f64,
    pub react: React,
    /// seconds of picture still to come before the song begins; 0: it plays. The look is shown at its first frame's place, time under 0 and
    /// nothing sounding (meta "lead_in": Revolution's needle comes down first)
    pub before: f64,
    /// the song's own "fit", "vignette" and "brightness" (colors::framing)
    pub cover_fit: f64,
    pub vignette: f64,
    pub cover_light: f64,
    /// share of the frame's bloom screened over the album cover
    pub cover_haze: f64,
    /// where the last frame had its disc: x, y, radius
    pub disc: [f64; 3],
    heard: Option<Song>,
}

fn target(ctx: &Rc<Context>, w: usize, h: usize) -> Result<Target, String> {
    let t = Texture::new(ctx, w, h, 4, Kind::Half, None)?;
    t.clamp();
    Target::new(t)
}

fn bytes_of(v: &[[f32; 2]]) -> Vec<u8> {
    v.iter().flatten().flat_map(|x| x.to_le_bytes()).collect()
}

fn rgba(img: &Img) -> std::borrow::Cow<'_, [u8]> {
    match img.c {
        4 => std::borrow::Cow::Borrowed(&img.px),
        _ => std::borrow::Cow::Owned(img.to_rgb().px.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect()),
    }
}

impl Engine {
    pub fn new(root: &Path, w: usize, h: usize, samples: usize) -> Result<Engine, String> {
        let ctx = Rc::new(Context::new()?);
        let post = |name: &str| -> Result<Program, String> {
            let src = read_text(&root.join("shaders").join("post").join(name))?;
            Program::new(&ctx, &shaders::vert(), &src).map_err(|e| format!("{name} failed to compile:\n{e}"))
        };
        let spec = Texture::new(&ctx, N_BANDS, HIST, 2, Kind::Byte, None)?;
        spec.clamp();
        spec.filter(glow::LINEAR_MIPMAP_LINEAR, glow::LINEAR); // mipmapped for specSoft(); spec() and specAt() read level 0
        let wave = Texture::new(&ctx, WAVE_N, 1, 2, Kind::Float, None)?;
        wave.clamp();
        let mut mips = Vec::new();
        let (mut mw, mut mh) = (w / 2, h / 2);
        while mh >= 16 && mips.len() < 7 {
            mips.push(target(&ctx, mw, mh)?);
            (mw, mh) = (mw / 2, mh / 2);
        }
        let (p_down, p_up, p_comp) = (post("down.glsl")?, post("up.glsl")?, post("composite.glsl")?);
        p_down.select();
        for (name, unit) in [("u_a", 0), ("u_b", 1), ("u_r", 2)] {
            p_down.set(name, &[f64::from(unit)]);
        }
        p_comp.select();
        for (unit, name) in ["u_a", "u_b", "u_bloom", "u_overlay", "u_cover", "u_r", "u_l0", "u_l1", "u_l2"].iter().enumerate() {
            p_comp.set(name, &[unit as f64]);
        }
        Ok(Engine {
            root: root.to_owned(),
            w,
            h,
            samples,
            shutter: 0.5,
            lib: Lib {
                common: read_text(&root.join("shaders").join("lib").join("common.glsl"))?,
                sim: read_text(&root.join("shaders").join("lib").join("sim.glsl"))?,
            },
            spec,
            wave,
            noise: Texture::cube(&ctx, 64, &rng::noise_texture())?,
            billow: OnceCell::new(),
            black: Rc::new(Texture::new(&ctx, 1, 1, 4, Kind::Byte, Some(&[0; 4]))?),
            art: None,
            vivid: Vivid::default(),
            overlay: None,
            cover: None,
            mips,
            out: Target::new(Texture::new(&ctx, w, h, 4, Kind::Byte, None)?)?,
            p_down,
            p_up,
            p_comp,
            lyrics: None,
            layout: (0.0, 1.0),
            cover_k: 1.0,
            badge_light: 0,
            inks: [[0.0; 3]; 2],
            wrap: false,
            song: 1.0,
            soft: 0.0,
            hit_soft: 0.0,
            ring_soft: 0.0,
            ring_hold: 0.0,
            react: React::default(),
            before: 0.0,
            cover_fit: 0.0,
            vignette: 1.0,
            cover_light: 1.0,
            cover_haze: house::COVER_HAZE,
            disc: [0.0; 3],
            heard: None,
            ctx,
        })
    }

    /// A scene ready to draw (hidden "_" scenes load too, they are just never picked).
    pub fn load(&self, id: &str) -> Result<Scene, String> {
        let meta = scenes::scene_meta(&self.root, id)?;
        let (disc, rings, fx) = scenes::disc_spec(&self.root, &meta)?;
        let src = read_text(&scenes::scenes_dir(&self.root).join(format!("{id}.glsl")))?;
        let particles = meta.get("particles").as_i64().unwrap_or(0) as i32;
        let maker = match meta.str("solid") {
            "" => None,
            name => Some(solid::maker(name).ok_or_else(|| format!("scene '{id}': nothing makes the solid things \"{name}\""))?),
        };
        // (one that always has the badge on its body has no other half)
        let asks = Asks { laid: meta.always_laid(), ..asked(id, &meta, particles > 0, maker.is_some())? };
        let prog = self.compiled(id, &src, asks)?;
        let solid = maker.map(|m| Solid::new(&self.ctx, id, m, &self.lib, &src, asks, (self.w, self.h), self.samples)).transpose()?;
        let lens = match asks.lens() {
            true => {
                let post = read_text(&self.root.join("shaders").join("post").join("lens.glsl"))?;
                Some(Lens::new(&self.ctx, id, &self.lib, &src, &post, asks, (self.w, self.h))?)
            }
            false => None,
        };
        let sim = asks.sim.then(|| Sim::new(&self.ctx, id, meta.get("sim"), &self.lib, &src, asks)).transpose()?;
        let field = if asks.field {
            let add = read_text(&self.root.join("shaders").join("post").join("add.glsl"))?;
            self.noise.bind(4); // the maps are drawn from it
            Some(Field::new(&self.ctx, id, (meta.on("veil"), meta.get("maps")), &self.lib, &src, &add, asks, (self.w, self.h))?)
        } else {
            None
        };
        let feedback = meta.on("feedback");
        let targets = (0..if feedback { 2 } else { 1 }).map(|_| target(&self.ctx, self.w, self.h)).collect::<Result<_, _>>()?;
        let scene = Scene {
            id: id.to_owned(),
            feedback,
            post: Post::of(&meta),
            kick_light: meta.num("kick_light", KICK_LIGHT),
            disc,
            rings,
            fx,
            ringless: meta.str("cover") == "world" && !feedback && !prog.has("u_ring"),
            own_lead: prog.has("u_discharge"),
            particles,
            prog,
            asks,
            other: None,
            solid,
            lens,
            sim,
            field,
            targets,
            cur: 0,
            meta,
        };
        scene.listeners().into_iter().for_each(Scene::wire);
        Ok(scene)
    }

    fn compiled(&self, id: &str, src: &str, asks: Asks) -> Result<Program, String> {
        let (vertex, fragment) = shaders::scene_sources(&self.lib, src, asks);
        Program::new(&self.ctx, &vertex, &fragment).map_err(|e| format!("scene '{id}' failed to compile (line numbers are for {id}.glsl):\n{e}"))
    }

    /// The look as the song has it: with the badge round its own body when it can and the song says so, else in its disc.
    fn wear(&self, sc: &mut Scene) -> Result<(), String> {
        let want = Asks { laid: self.wrap && sc.meta.on("wrap") || sc.meta.always_laid(), ..sc.asks };
        if sc.asks != want {
            if sc.other.is_none() {
                let src = read_text(&scenes::scenes_dir(&self.root).join(format!("{}.glsl", sc.id)))?;
                let made = self.compiled(&sc.id, &src, want)?;
                Scene::wire(&made);
                sc.other = Some(made);
            }
            std::mem::swap(&mut sc.prog, sc.other.as_mut().unwrap());
            sc.asks = want;
        }
        Ok(())
    }

    /// A look whose solid things are asked where they are instead of drawn (sheet.rs): `said` names outputs of its vertex stage, `each`
    /// numbers a point in all.
    pub(crate) fn load_asked(&self, id: &str, said: &[&str], each: usize) -> Result<Scene, String> {
        let mut scene = self.load(id)?;
        let src = read_text(&scenes::scenes_dir(&self.root).join(format!("{id}.glsl")))?;
        let [(vertex, _), _] = shaders::solid_sources(&self.lib, &src, scene.asks);
        let prog = Program::asked(&self.ctx, &vertex, said).map_err(|e| format!("scene '{id}': {e}"))?;
        Scene::wire(&prog);
        scene.solid.as_mut().ok_or_else(|| format!("scene '{id}' has no solid things"))?.listen(prog, each);
        scene.particles = 0;
        Ok(scene)
    }

    /// A look of which nothing is drawn but where its solid things are (every pixel they cover white), its simulation running as ever: for who measures
    /// them (flights.rs).
    pub(crate) fn load_bare(&self, id: &str) -> Result<Scene, String> {
        let meta = scenes::scene_meta(&self.root, id)?;
        let (disc, rings, fx) = scenes::disc_spec(&self.root, &meta)?;
        let src = read_text(&scenes::scenes_dir(&self.root).join(format!("{id}.glsl")))?;
        let maker = solid::maker(meta.str("solid")).ok_or_else(|| format!("scene '{id}' has no solid things"))?;
        let asks = asked(id, &meta, meta.num("particles", 0.0) > 0.0, true)?;
        let (white, black) = (
            "#version 330 core\nlayout(location = 0) out vec4 a;\nlayout(location = 1) out vec4 b;\nvoid main(){ a = vec4(1.0); b = vec4(0.0); }",
            "#version 330 core\nout vec4 a;\nvoid main(){ a = vec4(0.0); }",
        );
        let [(vertex, _), _] = shaders::solid_sources(&self.lib, &src, asks);
        let seen = Program::new(&self.ctx, &vertex, white)
            .map_err(|e| format!("scene '{id}': its solids failed to compile (line numbers are for {id}.glsl):\n{e}"))?;
        let dark = Program::new(&self.ctx, "#version 330 core\nvoid main(){ gl_Position = vec4(2.0, 2.0, 2.0, 1.0); }", "#version 330 core\nvoid main(){}")?;
        let scene = Scene {
            id: id.to_owned(),
            feedback: false,
            post: Post::of(&meta),
            kick_light: meta.num("kick_light", KICK_LIGHT),
            disc,
            rings,
            fx,
            ringless: true,
            own_lead: false,
            particles: 0,
            prog: Program::new(&self.ctx, &shaders::vert(), black)?,
            asks,
            other: None,
            solid: Some(Solid::with(&self.ctx, maker, seen, dark, (self.w, self.h), self.samples)?),
            lens: None,
            sim: (asks.sim).then(|| Sim::new(&self.ctx, id, meta.get("sim"), &self.lib, &src, asks)).transpose()?,
            field: None,
            targets: vec![target(&self.ctx, self.w, self.h)?],
            cur: 0,
            meta,
        };
        scene.listeners().into_iter().for_each(Scene::wire);
        Ok(scene)
    }

    /// A vertex stage of a look's that is asked about points and draws nothing: its points' (wf_points()) or its solid things' (wf_solids()), with a main()
    /// of the asker's own behind it, `more`, whose outputs `said` are what it says.
    pub(crate) fn asker(&self, sc: &Scene, solids: bool, more: &str, said: &[&str]) -> Result<Program, String> {
        let src = read_text(&scenes::scenes_dir(&self.root).join(format!("{}.glsl", sc.id)))?;
        let vertex = if solids { shaders::asked_solids(&self.lib, &src, sc.asks, more) } else { shaders::asked_points(&self.lib, &src, sc.asks, more) };
        let p = Program::asked(&self.ctx, &vertex, said).map_err(|e| format!("scene '{}': it cannot be asked:\n{e}", sc.id))?;
        Scene::wire(&p);
        Ok(p)
    }

    /// Tells such a stage what draw() tells the look's own at frame i, which must be the frame drawn last, as a picture of (w, h) pixels with so many
    /// seconds of shutter a sub-sample would have it. It is selected then.
    pub(crate) fn tell_asker(&mut self, p: &Program, sc: &Scene, f: &Features, i: usize, shot: &Shot, (w, h): (usize, usize), step: f64) {
        let u = self.scalars(f, i);
        let disc = Disc { at: sc.disc, rest: sc.disc[2], fx: [0.0; 4], fx2: [0.0; 3] };
        let (now, pace, _) = if p.has("u_clock") || p.has("wfu_clock") { self.clock(f, i, sc) } else { (0.0, 0.0, [0.0; motion::CLOCK_AGO]) };
        p.select();
        for (unit, t) in [&self.spec, &self.wave, &*self.black, self.art.as_ref().unwrap_or(&self.black), &self.noise].into_iter().enumerate() {
            t.bind(unit as u32);
        }
        self.tell(p, sc, f, i, &u, &disc, sc.kick_light * self.react.kick_light, shot, false);
        if let Some(sim) = &sc.sim {
            sim.tell(p);
            sim.bind();
        }
        if let Some(s) = &sc.solid {
            s.lay();
        }
        let flow = f.get("flow");
        let here = i as f64 / f.fps as f64 - self.before;
        for (name, v) in [
            ("u_time", here),
            ("u_flow", u.flow),
            ("u_clock", now),
            ("u_weight", 1.0),
            ("u_ahead", 0.0),
            ("wfu_time", here),
            ("wfu_flow", u.flow),
            ("wfu_clock", now),
            ("wfFlowPace", f64::from(flow[(i + 1).min(f.n - 1)] - flow[i]) * f.fps as f64),
            ("wfClockPace", pace * f.fps as f64),
            ("u_step", step),
        ] {
            p.set(name, &[v]);
        }
        p.set("u_jitter", &[0.0, 0.0]);
        p.set("u_res", &[w as f64, h as f64]);
    }

    // ------------------------------------------------------------------------------ inputs
    /// A picture, mipmapped so that any size of it works.
    fn picture(&self, img: &Img) -> Result<Texture, String> {
        let t = Texture::new(&self.ctx, img.w, img.h, 4, Kind::Byte, Some(&rgba(img)))?;
        t.mipmaps();
        t.clamp();
        Ok(t)
    }

    /// The picture behind u_art: the cover's centre square (cover::square), so a world can reflect the disc with disc_art().
    pub fn set_art(&mut self, img: &Img) -> Result<(), String> {
        self.art = Some(self.picture(img)?);
        let small = img.to_rgb().resize(16, 16, Filter::Box);
        self.vivid = Vivid::of(small.px.chunks_exact(3).map(|p| [p[0], p[1], p[2]].map(colors::decode)));
        Ok(())
    }

    /// Title card: RGBA, frame sized, PREMULTIPLIED alpha, sRGB. Drawn after tone mapping, at the opacity a shot gives.
    pub fn set_overlay(&mut self, img: &Img) -> Result<(), String> {
        assert_eq!((img.w, img.h), (self.w, self.h), "overlay must match the frame size");
        let t = Texture::new(&self.ctx, img.w, img.h, 4, Kind::Byte, Some(&rgba(img)))?;
        t.clamp();
        self.overlay = Some(t);
        Ok(())
    }

    /// What sits in the disc, as cover::sprite() makes it. Drawn after the grade at u_disc (it follows the pulse and the
    /// kick zoom), times the world's visibility, under the title. Build it at cover_px() pixels. None: nothing.
    pub fn set_cover(&mut self, sprite: Option<&Sprite>) -> Result<(), String> {
        self.cover = None;
        self.badge_light = sprite.map_or(0, |s| s.badge_light);
        self.inks = sprite.and_then(|s| s.meter).map_or([[0.0; 3]; 2], |(left, right)| [left, right]);
        self.wrap = sprite.is_some_and(|s| s.wrap);
        if let Some((left, right)) = sprite.and_then(|s| s.meter) {
            self.p_comp.select();
            self.p_comp.set("u_meter_left", &left);
            self.p_comp.set("u_meter_right", &right);
        }
        self.cover_k = 1.0;
        if let Some(s) = sprite {
            assert_eq!(s.img.w, s.img.h, "the cover sprite must be square");
            self.cover = Some(self.picture(&s.img)?);
            self.cover_k = (s.img.w - 2) as f64 / s.img.w as f64;
        }
        Ok(())
    }

    // ------------------------------------------------------------------------------- frame
    /// Vertices first .. first + count of a program in STRIPS draws, each handed to the card at once (glFlush), so that the
    /// desktop gets the card between them. The pieces keep the one draw's order: the picture is the same to the bit.
    fn pass(&self, prog: &Program, mode: u32, first: i32, count: i32) {
        let step = (count + STRIPS as i32 - 1) / STRIPS as i32;
        let mut start = first;
        while start < first + count {
            prog.draw(mode, start, step.min(first + count - start));
            // SAFETY: hands the commands so far to the card.
            unsafe { self.ctx.gl.flush() };
            start += step;
        }
    }

    fn hear(&mut self, f: &Features) {
        // a world may draw every hit softer than the song asks (its rings slower, broader)
        let made = (self.song, self.soft.max(self.hit_soft), self.ring_soft);
        if self.heard.as_ref().is_some_and(|s| s.id == f.id && s.made == made) {
            return;
        }
        let table = motion::hit_table(f, made.0, made.1, made.2);
        let push = motion::kick_push(&table, f, made.0);
        // Changing a look's softness changes camera easing, not which notes the badge follows.
        let old = self.heard.take().filter(|s| s.id == f.id);
        self.heard = Some(match old {
            Some(s) => Song { made, table, push, ..s },
            None => Song {
                id: f.id,
                made,
                badge: badge::motion(f, &table),
                table,
                push,
                discharge: None,
                growth: None,
                record: None,
                tape: None,
                rings: None,
                rows: None,
                begins: f.begins(),
                states: HashMap::new(),
                clocks: HashMap::new(),
            },
        });
    }

    pub fn scalars(&mut self, f: &Features, i: usize) -> Scalars {
        self.hear(f);
        let song = self.heard.as_ref().unwrap();
        let hush = self.before > 0.0; // before the song: what it does at once is nothing yet
        let at = |name: &str| if hush && ["bass", "mid", "high", "level", "hit", "impact", "loud"].contains(&name) { 0.0 } else { f64::from(f.get(name)[i]) };
        let table: &[Row] = if hush { &[] } else { &song.table };
        let (kick, hits, zoom) = motion::hits_at(table, i, f.fps, self.ring_hold);
        let (energy, drop) = (at("energy"), at("drop"));
        // the wind-up before a beat kick: in grooves and drops (energy 0.45 .. 0.65, or a drop), none in a calm part
        let loud_part = motion::smooth((energy - 0.45) / 0.2).max(motion::smooth((drop - 0.6) / 0.35));
        let k = self.react.voice;
        let lead = (!hush && (k > 0.0 || self.react.stereo)).then(|| f.heard.lead());
        let tick = (frame_at(i as i64, f.fps, RATE) as usize).min(f.heard.n_out.saturating_sub(1));
        let of = |x: fn(&Lead) -> &Vec<f32>| lead.map_or(0.0, |l| k * f64::from(x(l)[tick]));
        let (moves, weights) = &song.badge;
        Scalars {
            bass: at("bass"),
            mid: at("mid"),
            high: at("high"),
            level: at("level"),
            energy,
            kick,
            hit: at("hit"),
            kick_acc: at("kick_acc"),
            hit_acc: at("hit_acc"),
            flow: at("flow") - motion::FLOW_SLOWEST * self.before,
            drop,
            build: at("build"),
            impact: at("impact"),
            loud: at("loud"),
            hits,
            zoom,
            big: self.song * motion::hit_gain(energy, drop),
            loud_part,
            badge: f64::from(moves[i]),
            dip: if loud_part > 0.0 { motion::dip_at(table, i, f.fps, Some(weights)) * loud_part } else { 0.0 },
            kick_push: song.push.get(i).or(song.push.last()).map_or(0.0, |&v| f64::from(v)),
            drop_age: f.events.iter().rev().find(|e| e.0 <= i).map_or(99.0, |e| (i - e.0) as f64 / f.fps as f64),
            drops: motion::drops_at(f, i),
            soft: self.soft,
            voice: of(|l| &l.voice),
            syllable: of(|l| &l.syllable),
            breath: of(|l| &l.breath),
            lean: lead.filter(|_| self.react.stereo).map_or(0.0, |l| f64::from(l.lean[tick])),
            beats: motion::beats_at(table, i, f.fps),
            notes: lead.map_or([[0.0; 4]; NOTES], |l| l.notes[tick].map(|[at, reach, age, pan]| [at, reach * k as f32, age, pan])),
        }
    }

    /// Where a look has its disc at frame i, and how big at rest: the place in its meta, or where its own camera sees the cover.
    fn place(&self, sc: &Scene, i: usize) -> [f64; 3] {
        let song = self.heard.as_ref().unwrap();
        let made = sc.solid.as_ref().and_then(|s| Some((s.maker.place?, song.states.get(s.maker.name)?)));
        made.map_or(sc.disc, |(place, states)| place(&states[i]))
    }

    /// The whole song, for the looks among these that read it: worked out and sent to the card once a song, when one is first drawn; the
    /// camera's way through it once for each variation of the look.
    fn remember<'a>(&mut self, f: &Features, looks: impl Iterator<Item = &'a Scene>, seed: f64) {
        let song = self.heard.as_mut().unwrap();
        for p in looks.flat_map(Scene::listeners) {
            if p.has("u_memory") && song.growth.is_none() {
                let tree = Growth::new(&f.heard.spec);
                let rings =
                    Texture::new(&self.ctx, growth::COLS, growth::ROWS, 1, Kind::Byte, Some(&tree.rings)).expect("the song's memory on the graphics card");
                rings.clamp();
                song.growth = Some((tree, rings));
            }
            if p.has("u_land") && song.record.is_none() {
                let second = |i: usize| i as f64 / f.fps as f64;
                let drops: Vec<(f64, f64, bool)> = f.events.iter().map(|&(a, b, main)| (second(a), second(b), main)).collect();
                let record = Record::of(&f.heard, &drops, seed);
                let land =
                    Texture::new(&self.ctx, record::COLS, record::ROWS, 4, Kind::Byte, Some(&record.land)).expect("the song's record on the graphics card");
                land.clamp();
                land.mipmaps();
                song.record = Some((record, land));
            }
            if p.has("u_tape") && song.tape.is_none() {
                let told = Tape::of(f, &song.table, self.song);
                let t = Texture::new(&self.ctx, tape::COLS, tape::ROWS, 4, Kind::Byte, Some(&told.told)).expect("the song's tape on the graphics card");
                t.clamp();
                song.tape = Some((told, t));
            }
            if p.has("u_cam") && song.rings.as_ref().is_none_or(|r| r.0 != seed) {
                song.rings = Some((seed, Flight::of(f, seed)));
            }
            if let Some((record, _)) = song.record.as_mut().filter(|_| p.has("u_eye")) {
                record.fly(seed);
            }
        }
    }

    /// Scene sc's own clock at frame i: (its reading, how far it moves in this frame, how far it stood behind before).
    fn clock(&mut self, f: &Features, i: usize, sc: &Scene) -> (f64, f64, [f64; motion::CLOCK_AGO]) {
        let pace = sc.meta.get("clock").as_array().map(|p| (p[0].as_f64().unwrap_or(0.0), p[1].as_f64().unwrap_or(0.0), p[2].as_f64().unwrap_or(0.0)));
        let w = self.heard.as_mut().unwrap().clocks.entry(sc.id.clone()).or_insert_with(|| motion::clock(f, pace));
        let i = i.min(w.len() - 1);
        let slowest = pace.map_or(motion::FLOW_SLOWEST, |(a, b, _)| a + b * motion::FLOW_SLOWEST);
        (w[i], w[(i + 1).min(w.len() - 1)] - w[i], motion::clock_ago(w, i, f.fps, slowest))
    }

    /// Render video frame i. width x height x 3 bytes, RGB, top row first.
    ///
    /// a, b: main scene, optional drop scene (shot.mix: how much of b is on screen). A scene that is fully off screen is not
    /// rendered, except feedback scenes: those keep simulating so they are already alive when they cut in.
    /// circle: the ring layer, a circle_*.glsl scene drawn over a / b, both times the world's alpha ("disc visibility").
    /// The disc is the main scene's, lerped toward the drop scene's by mix.
    pub fn frame(&mut self, f: &Features, i: usize, a: &mut Scene, b: Option<&mut Scene>, circle: Option<&mut Scene>, shot: &Shot) -> Vec<u8> {
        self.draw_frame(f, i, a, b, circle, shot);
        self.out.read()
    }

    /// The finished frame, as draw_frame() left it on the card: 8 bits a channel, the first row the top one.
    pub fn shown(&self) -> &Texture {
        &self.out.tex
    }

    /// frame() without reading it back: it stays on the card (shown(), Handover).
    pub fn draw_frame(&mut self, f: &Features, i: usize, a: &mut Scene, mut b: Option<&mut Scene>, circle: Option<&mut Scene>, shot: &Shot) {
        for sc in [Some(&mut *a), b.as_deref_mut()].into_iter().flatten() {
            self.wear(sc).expect("the look with the badge round its own body");
        }
        let mut u = self.scalars(f, i);
        // The notes stand out of the spectrum it draws, and in stereo each side of the picture shows its own channel, unless it follows
        // them itself.
        let (k, stereo) = if a.own_lead { (0.0, false) } else { (self.react.voice, self.react.stereo) };
        let song = self.heard.as_mut().unwrap();
        if song.rows.as_ref().is_none_or(|r| r.0 != (k, stereo)) {
            let (lead, sides) = ((k > 0.0).then(|| (f.heard.lead(), k as f32)), stereo.then(|| f.heard.sides()));
            song.rows = Some(((k, stereo), lead::rows(&f.heard.spec, lead, sides)));
        }
        if self.before > 0.0 {
            self.spec.write(&[0u8, 128].repeat(HIST * N_BANDS));
            self.wave.write(&bytes_of(&[[0.0; 2]; WAVE_N]));
        } else {
            self.spec.write(&f.slab_of(&song.rows.as_ref().unwrap().1, i));
            self.wave.write(&bytes_of(&f.wave(i)));
        }
        self.spec.mipmaps();
        if [Some(&*a), b.as_deref()].into_iter().flatten().flat_map(Scene::listeners).any(|p| p.has("u_discharge") || p.has("u_struck")) {
            let song = self.heard.as_mut().unwrap();
            if song.discharge.is_none() {
                song.discharge = Some(voltage::timeline(f, &song.badge.1));
            }
        }
        self.remember(f, [Some(&*a), b.as_deref()].into_iter().flatten(), shot.seed);
        for made in [Some(&*a), b.as_deref()].into_iter().flatten().filter_map(|sc| sc.solid.as_ref()) {
            let Song { states, badge, .. } = self.heard.as_mut().unwrap();
            states.entry(made.maker.name).or_insert_with(|| (made.maker.timeline)(f, &badge.1));
        }
        for sc in [Some(&mut *a), b.as_deref_mut()].into_iter().flatten() {
            self.simulate(sc, f, i, shot);
        }
        // A world may bring a soft drop in gradually (meta "soft_rise", seconds): the drop's light in the world and the
        // engine's flash, bloom, colour fringe and drop zoom swell in over that long, and a build-up lets go over it, where a drop
        // lands in one frame. Nebula (the owner: its soft drop's flash "should be more soft/gradual", "only for nebula"). A main
        // drop always lands in one.
        let rise = a.meta.num("soft_rise", 0.0);
        if rise > 0.0
            && let Some(fa) = motion::soft_drop_start(f, i)
            && ((i - fa) as f64 / f.fps as f64) < rise
        {
            let g = motion::smooth((i - fa) as f64 / f.fps as f64 / rise);
            let pre = |k: &str| f64::from(f.get(k)[fa.saturating_sub(1)]); // the frame before the drop: from there, not from 0
            u.impact = pre("impact") + g * (u.impact - pre("impact"));
            u.drop = pre("drop") + g * (u.drop - pre("drop"));
            u.build = u.build.max((1.0 - g) * pre("build"));
            u.big = self.song * motion::hit_gain(u.energy, u.drop);
        }
        let mix = if b.is_some() { shot.mix } else { 0.0 };
        let kick_light = {
            let b: &Scene = b.as_deref().unwrap_or(a);
            ((1.0 - mix) * a.kick_light + mix * b.kick_light) * self.react.kick_light
        };
        // the voice's glow and the lean are the house's: not on a look that does it itself
        let own = |s: &Scene| if s.own_lead { 0.0 } else { 1.0 };
        let house_lead = (1.0 - mix) * own(a) + mix * own(b.as_deref().unwrap_or(a));
        (u.breath, u.lean) = (u.breath * house_lead, u.lean * house_lead);
        let mut disc = disc_uniforms(a, b.as_deref().unwrap_or(a), [&*a, b.as_deref().unwrap_or(a)].map(|s| self.place(s, i)), mix, &u);
        if self.layout != (0.0, 1.0) && a.meta.is_emblem() {
            // lyrics: the figure makes room under it
            let (lift, s) = self.layout;
            let [x, y, r] = disc.at;
            disc.at = [x * s, y * s + lift, r * s];
            disc.rest *= s;
        }
        self.disc = disc.at;
        let post = Post::between(&a.post, &b.as_deref().unwrap_or(a).post, mix);
        // first the ring layer: a world may mirror it (u_ring). Where nothing of it would be seen it is black, not drawn.
        let unseen = (a.ringless && b.as_deref().is_none_or(|b| b.ringless)).then(|| self.black.clone());
        let ring: Option<&Scene> = match circle {
            Some(c) => {
                if unseen.is_none() {
                    self.draw(c, f, i, &u, &disc, kick_light, shot, None);
                }
                Some(c)
            }
            None => None,
        };
        let ring_tex = ring.map(|c| unseen.as_deref().unwrap_or_else(|| c.drawn()));
        let drew_a = mix < 0.999 || a.feedback;
        if drew_a {
            self.draw(a, f, i, &u, &disc, kick_light, shot, ring_tex);
        }
        let drew_b = match &mut b {
            Some(b) if mix > 0.001 || b.feedback => {
                self.draw(b, f, i, &u, &disc, kick_light, shot, ring_tex);
                true
            }
            _ => false,
        };
        let (a, b) = (&*a, b.map(|b| &*b));
        // (a feedback scene keeps simulation state in alpha: for it visibility is 1)
        let (sa, sb): (&Scene, &Scene) = match b {
            Some(b) if !drew_a => (b, b),
            b => (a, b.unwrap_or(a)),
        };
        let (ta, tb) = (if drew_a { a } else { sb }, if drew_b { sb } else { a });
        let vis_use = [sa, sb].map(|s| if s.feedback { 0.0 } else { 1.0 });
        // An opaque ring hides the scene under the badge. Each world can use that space for its own light map, even through a
        // crossfade. (a Default look with "disc_meter" uses it only for the badge's own equalizer)
        let lit = ring.is_some() && self.badge_light != 0;
        let disc_light = [sa, sb].map(|s| f64::from(u8::from(lit && (s.meta.on("disc_light") || (self.badge_light == 2 && s.meta.on("disc_meter"))))));
        let mut track = self.lyrics.take();
        let time = i as f64 / f.fps as f64;
        self.finish(ta.drawn(), tb.drawn(), mix, &post, &u, time, i, shot, ring_tex, vis_use, disc_light, &disc, kick_light, track.as_mut());
        self.lyrics = track;
    }

    /// What the song does at frame i, told to one of a look's programs, which is selected. lit: there is a ring layer, and so a picture in the disc.
    fn tell(&self, p: &Program, sc: &Scene, f: &Features, i: usize, u: &Scalars, disc: &Disc, kick_light: f64, shot: &Shot, lit: bool) {
        p.set("u_res", &[self.w as f64, self.h as f64]);
        p.set("u_dt", &[1.0 / f.fps as f64]);
        p.set("u_dur", &[f.duration]);
        p.set("u_seed", &[shot.seed]);
        p.set("u_begins", &[self.heard.as_ref().map_or(0.0, |s| s.begins)]);
        p.set("u_has_art", &[if self.art.is_some() { 1.0 } else { 0.0 }]);
        p.set("u_strange", &[self.vivid.strange(shot.pal)]);
        p.set("u_big", &[u.big]);
        p.set("u_kick_push", &[u.kick_push]);
        p.set("u_badge_light", &[if lit { f64::from(self.badge_light) } else { 0.0 }]);
        p.set("u_cover_fit", &[self.cover_fit]);
        p.set("u_cover_light", &[if sc.meta.on("backdrop") { self.cover_light } else { 1.0 }]); // a world's own ghost of the cover keeps its light
        p.set("u_disc", &disc.at);
        p.set("u_disc0", &[disc.rest]);
        p.set("u_fx", &disc.fx);
        p.set("u_fx2", &disc.fx2);
        for (name, v) in [
            ("u_bass", u.bass),
            ("u_mid", u.mid),
            ("u_high", u.high),
            ("u_level", u.level),
            ("u_energy", u.energy),
            ("u_hit", u.hit),
            ("u_kick_acc", u.kick_acc),
            ("u_hit_acc", u.hit_acc),
            ("u_drop", u.drop),
            ("u_build", u.build),
            ("u_impact", u.impact),
            ("u_loud", u.loud),
            ("u_drop_age", u.drop_age),
            ("u_soft", u.soft),
            ("u_voice", u.voice),
            ("u_syllable", u.syllable),
            ("u_lean", u.lean),
            ("u_kick", u.kick * kick_light), // a kick's light, as much as this world shows of it
        ] {
            p.set(name, &[v]);
        }
        p.set("u_drops", &u.drops);
        p.write("u_pal", shot.pal);
        p.write("u_hits", &u.hits);
        p.write("u_notes", &u.notes);
        p.write("u_beats", &u.beats);
        if p.has("u_billow") {
            let made = || {
                let t = Texture::cube(&self.ctx, billow::SIDE, &billow::texture()).expect("the billows on the graphics card");
                t.mipmaps();
                t
            };
            self.billow.get_or_init(made).bind(BILLOW_UNIT);
        }
        let Some(song) = &self.heard else { return };
        if p.has("u_sprite") || p.has("u_ink_left") {
            // (the ring layer has none: it is drawn before there is a picture to lay anywhere)
            let sprite = self.cover.as_ref().filter(|_| lit);
            sprite.unwrap_or(&self.black).bind(8);
            p.set("u_sprite_k", &[if sprite.is_some() { self.cover_k } else { 0.0 }]);
            p.set("u_ink_left", &self.inks[0]);
            p.set("u_ink_right", &self.inks[1]);
        }
        if let Some(d) = &song.discharge {
            p.write("u_discharge", &d[i]);
            p.write("u_struck", &d[i][2..4]);
        }
        if let Some((tree, rings)) = song.growth.as_ref().filter(|_| p.has("u_memory")) {
            rings.bind(6);
            p.set("u_grown", &[tree.at(i, f.fps)]);
        }
        if let Some((told, t)) = song.tape.as_ref().filter(|_| p.has("u_tape")) {
            t.bind(field::UNITS[4].1);
            p.set("u_tape_pace", &[told.pace]);
        }
        if let Some((record, land)) = song.record.as_ref().filter(|_| p.has("u_land")) {
            land.bind(7);
            let at = record.at(i as f64 / f.fps as f64 - self.before);
            p.set("u_spin", &at.spin);
            p.write("u_eye", &at.eye);
        }
    }

    /// A look's simulation brought to frame i: the frames from where it stands, or from a state it kept, each with its own music (sim.rs).
    fn simulate(&mut self, sc: &mut Scene, f: &Features, i: usize, shot: &Shot) {
        let Some(mut sim) = sc.sim.take() else { return };
        if let Some(s) = &mut sc.solid {
            s.ready(shot.seed).expect("the look's solid things on the graphics card");
            s.lay();
        }
        let run = {
            use std::hash::{DefaultHasher, Hash, Hasher};
            let mut h = DefaultHasher::new();
            let (made, r) = ((self.song, self.soft.max(self.hit_soft), self.ring_soft), &self.react);
            (f.id, f.fps, r.stereo).hash(&mut h);
            [made.0, made.1, made.2, self.ring_hold, shot.seed, r.camera, r.kick_light, r.flash, r.voice].map(f64::to_bits).hash(&mut h);
            h.finish()
        };
        let from = sim.from(run, i);
        for j in from..=i {
            if from < i {
                self.spec.write(&f.slab_of(&self.heard.as_ref().unwrap().rows.as_ref().unwrap().1, j));
                self.spec.mipmaps();
                self.wave.write(&bytes_of(&f.wave(j)));
            }
            let u = self.scalars(f, j);
            let disc = Disc { at: sc.disc, rest: sc.disc[2], fx: [0.0; 4], fx2: [0.0; 3] };
            sim.prog.select();
            for (unit, t) in [(0, &self.spec), (1, &self.wave), (4, &self.noise)] {
                t.bind(unit);
            }
            self.tell(&sim.prog, sc, f, j, &u, &disc, sc.kick_light * self.react.kick_light, shot, false);
            sim.prog.set("u_flow", &[u.flow]);
            sim.step(j, f.n, f.fps);
        }
        sc.sim = Some(sim);
    }

    /// Render one scene into its own texture. ring: this frame's ring layer, for a world that shows it a second time (a
    /// reflection on water: common.glsl ring_light); the ring layer itself gets none.
    fn draw(&mut self, sc: &mut Scene, f: &Features, i: usize, u: &Scalars, disc: &Disc, kick_light: f64, shot: &Shot, ring: Option<&Texture>) {
        let clock = (sc.prog.has("u_clock") || sc.prog.has("u_clock_ago")).then(|| self.clock(f, i, sc));
        let gl = &self.ctx.gl;
        if let Some(s) = &mut sc.solid {
            s.ready(shot.seed).expect("the look's solid things on the graphics card");
        }
        let (dst, held) = (sc.cur, sc.targets.len());
        sc.cur = (sc.cur + 1) % held;
        let sc = &*sc;
        let moment = sc.solid.as_ref().map(|s| s.maker.moment(&self.heard.as_ref().unwrap().states[s.maker.name], i, f.fps));
        let times = sc.solid.as_ref().zip(moment.as_ref()).map_or(1, |(s, m)| s.maker.times(m));
        let mut n = if sc.feedback { 1 } else { self.samples } * times; // feedback scenes are already temporally smooth
        let flown = sc.field.as_ref().map(|field| {
            let flight = &self.heard.as_ref().unwrap().rings.as_ref().unwrap().1;
            let step = 1.0 / f.fps as f64;
            let seen = field.see(flight, (i as f64 * step - self.before, step, self.shutter), (self.w, self.h), n);
            n = seen.samples;
            field.lay();
            (field, flight, seen)
        });
        sc.targets[dst].clear();
        let prev = if sc.feedback { &sc.targets[(dst + held - 1) % held].tex } else { &self.black };
        for (unit, t) in
            [&self.spec, &self.wave, prev, self.art.as_ref().unwrap_or(&self.black), &self.noise, ring.unwrap_or(&self.black)].into_iter().enumerate()
        {
            t.bind(unit as u32);
        }
        let fps = f.fps as f64;
        let (dt, here) = (1.0 / fps, i as f64 / fps - self.before);
        let remember = |p: &Program, m: &Option<Moment>, off: f64| {
            if let Some(m) = m {
                p.write("u_state", &m.at(off));
            }
        };
        let programs = sc.programs();
        for p in &programs {
            p.select();
            self.tell(p, sc, f, i, u, disc, kick_light, shot, ring.is_some());
            remember(p, &moment, 0.0);
            if let Some(sim) = &sc.sim {
                sim.tell(p);
                sim.bind();
            }
        }
        let p = &sc.prog;
        let flow = f.get("flow");
        let dflow = f64::from(flow[(i + 1).min(f.n - 1)] - flow[i]);
        let (now, step, behind) = clock.unwrap_or((0.0, 0.0, [0.0; motion::CLOCK_AGO]));
        // where a program stands in time: off of a frame from the frame's own moment
        let moment_of = |p: &Program, off: f64, jitter: [f64; 2], weight: f64| {
            p.select();
            p.set("u_time", &[here + off * dt]);
            p.set("u_flow", &[u.flow + off * dflow]);
            p.set("u_jitter", &jitter);
            p.set("u_weight", &[weight]);
            p.set("u_clock", &[now + off * step]);
            p.set("u_ahead", &[off * dt]); // of the simulation's state, which is the frame's
        };
        // the same three for points drawn as their way, which ask for the moments round this one too (shaders::point_sources)
        let around = |p: &Program, off: f64| {
            for (name, v) in [
                ("wfu_time", here + off * dt),
                ("wfu_flow", u.flow + off * dflow),
                ("wfu_clock", now + off * step),
                ("wfFlowPace", dflow * fps),
                ("wfClockPace", step * fps),
                ("u_step", self.shutter * dt / n as f64),
            ] {
                p.set(name, &[v]);
            }
        };
        if let Some(s) = &sc.solid {
            moment_of(&s.dark, 0.0, [0.0, 0.0], 1.0); // seen from the lamp once a frame, at its middle: a shadow is soft enough
            s.lamp();
        }
        let blend = |on: bool| {
            // SAFETY: state of this context, put back when the scene is drawn.
            unsafe { if on { gl.enable(glow::BLEND) } else { gl.disable(glow::BLEND) } }
        };
        // SAFETY: state of this context, put back below.
        unsafe {
            gl.blend_func(glow::ONE, glow::ONE);
            if sc.particles > 0 && sc.lens.is_none() {
                gl.enable(glow::PROGRAM_POINT_SIZE);
            }
        }
        if let Some(lens) = &sc.lens {
            lens.begin();
        }
        for s in 0..n {
            // jittered in space AND time, averaged by additive blending
            let off = ((s as f64 + 0.5) / n as f64 - 0.5) * self.shutter;
            let jitter = if n > 1 { [motion::halton(s + 1, 2) - 0.5, motion::halton(s + 1, 3) - 0.5] } else { [0.0, 0.0] };
            if let Some(made) = &sc.solid {
                moment_of(&made.prog, off, jitter, 1.0 / n as f64);
                remember(&made.prog, &moment, off);
                made.draw();
            }
            if let Some((field, flight, seen)) = &flown {
                let view = flight.at(here + off * dt, self.w as f64 / self.h as f64);
                let ready = |p: &Program| {
                    moment_of(p, off, jitter, 1.0);
                    Field::fly(p, &view, seen);
                };
                ready(&field.prog);
                field.begin(seen);
                ready(p);
                self.pass(p, glow::TRIANGLES, 0, FULL);
                if sc.particles > 0 {
                    self.pass(p, glow::POINTS, FULL, sc.particles);
                }
                if let Some(veil) = &field.veil {
                    ready(veil);
                    field.glass();
                    self.pass(veil, glow::TRIANGLES, 0, FULL);
                }
                field.end(&sc.targets[dst], 1.0 / n as f64);
                continue;
            }
            moment_of(p, off, jitter, 1.0 / n as f64);
            remember(p, &moment, off);
            p.write("u_clock_ago", &behind.map(|b| [(b + off * step) as f32])); // behind this sub-sample's own moment
            if let Some(lens) = &sc.lens {
                lens.look();
                self.pass(p, glow::TRIANGLES, 0, FULL);
                if let Some(points) = &lens.points {
                    moment_of(points, off, jitter, 1.0 / n as f64);
                    around(points, off);
                    remember(points, &moment, off);
                    points.write("u_clock_ago", &behind.map(|b| [(b + off * step) as f32]));
                    lens.light();
                    self.pass(points, glow::POINTS, 0, sc.particles);
                }
                continue;
            }
            sc.targets[dst].draw_into();
            blend(true);
            self.pass(p, glow::TRIANGLES, 0, FULL);
            if sc.particles > 0 {
                self.pass(p, glow::POINTS, FULL, sc.particles);
            }
        }
        blend(false);
        if let Some(lens) = &sc.lens {
            lens.finish(&sc.targets[dst], self.shutter * dt / n as f64);
        }
        if sc.particles > 0 {
            // SAFETY: as above.
            unsafe { gl.disable(glow::PROGRAM_POINT_SIZE) };
        }
    }

    /// Bloom, then the final picture: both scenes, the ring layer, the cover, the grade, the title, the lyrics.
    fn finish(
        &self,
        ta: &Texture,
        tb: &Texture,
        mix: f64,
        post: &Post,
        u: &Scalars,
        time: f64,
        i: usize,
        shot: &Shot,
        ring: Option<&Texture>,
        vis_use: [f64; 2],
        disc_light: [f64; 2],
        disc: &Disc,
        kick_light: f64,
        lyrics: Option<&mut Track>,
    ) {
        let gl = &self.ctx.gl;
        let (kick, imp, big, build) = (u.kick, u.impact, u.big, u.build);
        let (kl, cam, fl) = (kick_light, self.react.camera, self.react.flash);
        let over = |t: &Texture| [1.0 / t.w as f64, 1.0 / t.h as f64];

        let (mut sa, mut sb, mut m) = (ta, tb, mix); // bloom: walk down the pyramid ...
        let p = &self.p_down;
        for (k, level) in self.mips.iter().enumerate() {
            level.draw_into();
            sa.bind(0);
            sb.bind(1);
            ring.filter(|_| k == 0).unwrap_or(&self.black).bind(2); // circle layer joins in the first pass
            p.select();
            p.set("u_mix", &[m]);
            p.set("u_texel", &over(sa));
            p.set("u_inv_dst", &over(&level.tex));
            p.set("u_threshold", &[if k == 0 { post.threshold } else { -1.0 }]);
            p.set("u_vis_use", &if k == 0 { vis_use } else { [0.0, 0.0] });
            p.draw(glow::TRIANGLES, 0, FULL);
            (sa, sb, m) = (&level.tex, &level.tex, 0.0);
        }
        // SAFETY: state of this context, put back below.
        unsafe {
            gl.enable(glow::BLEND); // ... and lerp each level back into the one above
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
        }
        let p = &self.p_up;
        for k in (0..self.mips.len().saturating_sub(1)).rev() {
            let (level, s) = (&self.mips[k], &self.mips[k + 1].tex);
            level.draw_into();
            s.bind(0);
            p.select();
            p.set("u_texel", &over(s));
            p.set("u_inv_dst", &over(&level.tex));
            p.set("u_r", &[0.65]);
            p.draw(glow::TRIANGLES, 0, FULL);
        }
        // SAFETY: as above.
        unsafe { gl.disable(glow::BLEND) };

        self.out.draw_into();
        let (overlay, cover) = (self.overlay.as_ref().unwrap_or(&self.black), self.cover.as_ref().filter(|_| !self.wrap).unwrap_or(&self.black));
        for (unit, t) in [ta, tb, &self.mips[0].tex, overlay, cover, ring.unwrap_or(&self.black)].into_iter().enumerate() {
            t.bind(unit as u32);
        }
        let p = &self.p_comp;
        p.select();
        p.set("u_res", &[self.w as f64, self.h as f64]);
        p.set("u_mix", &[mix]);
        p.set("u_frame", &[i as f64]);
        p.set("u_fade", &[shot.fade]);
        p.set("u_overlay_a", &[shot.overlay]);
        p.set("u_disc_light", &disc_light);
        p.set("u_disc", &disc.at);
        p.set("u_cover_k", &[self.cover_k]);
        p.set("u_vis_use", &vis_use);
        p.set("u_cover_haze", &[self.cover_haze]);
        p.set(
            "u_bloom_k",
            &[post.bloom * (1.0 + house::BLOOM_KICK * kl * kick * (0.2 + 0.8 * big) + house::BLOOM_IMPACT * fl * imp + house::BLOOM_VOICE * u.breath)],
        );
        p.set("u_exposure", &[post.exposure * (1.0 - house::BUILD_DIM * build) * (1.0 + house::LIGHT_VOICE * u.breath)]);
        p.set("u_lean", &[house::LEAN * u.lean]);
        p.set("u_vignette", &[post.vignette + house::BUILD_VIGNETTE * build]);
        p.set("u_vignette_k", &[self.vignette]);
        p.set("u_ca", &[post.ca * (house::CA + house::CA_KICK * kl * kick * big + house::CA_IMPACT * fl * imp)]);
        p.set("u_grain", &[post.grain * house::GRAIN]);
        p.set("u_sat", &[post.sat * (1.0 - house::BUILD_DESAT * build)]);
        p.set("u_contrast", &[post.contrast]);
        p.set("u_flash", &[house::FLASH * post.flash * fl * imp.powf(6.0)]); // ~5 frames: a flash, not a fog
        p.set("u_punch", &[cam * (post.punch * house::PUNCH * u.zoom * big + post.punch_impact * house::PUNCH_IMPACT * imp * self.song)]);
        match lyrics {
            Some(track) => track.bind(self, time, kick * big, imp),
            None => p.set("u_lyr_on", &[0.0]),
        }
        p.select(); // (making a line's picture leaves the program selected, but it costs nothing to say so)
        p.draw(glow::TRIANGLES, 0, FULL);
    }

    /// The final pass's program, for the lyrics' uniforms.
    pub(crate) fn composite(&self) -> &Program {
        &self.p_comp
    }
}

impl Scene {
    /// The texture it was drawn into last.
    fn drawn(&self) -> &Texture {
        let held = self.targets.len();
        &self.targets[(self.cur + held - 1) % held].tex
    }
}

/// What a look asks of the engine, by its meta.
fn asked(id: &str, meta: &Meta, particles: bool, solid: bool) -> Result<Asks, String> {
    let mut asks = Asks { particles, solid, sim: !meta.get("sim").is_null(), field: !meta.get("field").is_null(), ..Asks::default() };
    for word in meta.get("lens").as_array().into_iter().flatten() {
        *match word.as_str() {
            Some("depth") => &mut asks.depth,
            Some("focus") => &mut asks.focus,
            Some("streaks") => &mut asks.streaks,
            Some("sweep") => &mut asks.sweep,
            _ => return Err(format!("scene '{id}': \"lens\" is a list of \"depth\", \"focus\", \"streaks\" and \"sweep\", not {word}")),
        } = true;
    }
    Ok(asks)
}

/// at: where each of the two has its disc now (Engine::place).
fn disc_uniforms(a: &Scene, b: &Scene, at: [[f64; 3]; 2], mix: f64, u: &Scalars) -> Disc {
    let lerp = |x: f64, y: f64| (1.0 - mix) * x + mix * y;
    let [x, y, r0] = std::array::from_fn(|k| lerp(at[0][k], at[1][k]));
    let (p, q) = (&a.fx, &b.fx);
    let r = motion::disc_radius(r0, lerp(p.pulse, q.pulse), u.bass, u.kick, Some(u.zoom), Some((u.loud_part, u.badge)), u.dip, u.big);
    Disc {
        at: [x, y, r],
        rest: r0,
        fx: [lerp(p.shade, q.shade), lerp(p.rays, q.rays), lerp(p.dust, q.dust), lerp(p.shock, q.shock)],
        fx2: [lerp(p.rim, q.rim), lerp(p.reach, q.reach), 0.0],
    }
}

/// cover_px(), or for a badge the look lays round its own body (wrap): as large as it is there at its middle, where it bulges (meta "wrap").
pub fn badge_px(h: usize, discs: &[[f64; 3]], meta: &Meta, wrap: bool) -> usize {
    if wrap { cover_px(h, &[[0.0, 0.0, meta.num("wrap", 0.5)]]) } else { cover_px(h, discs) }
}

/// Diameter in pixels to build the cover sprite at for a frame `h` pixels high: the largest resting disc of the given worlds,
/// plus room for the pulse.
pub fn cover_px(h: usize, discs: &[[f64; 3]]) -> usize {
    let r = discs.iter().map(|d| d[2]).reduce(f64::max).unwrap_or(scenes::DISC[2]);
    ((r * h as f64 * 1.06).ceil() as usize).max(8)
}
