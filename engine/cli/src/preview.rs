//! Look-dev tool: what a video will show (world + ring + cover, colours from the song's cover), as stills, review sheets,
//! strips, clips, timings and whole-song QA numbers.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Instant;

use serde_json::Value;
use waveform_core::analysis::project::drop_mix;
use waveform_core::colors::Tuning;
use waveform_core::lyrics::parse_lrc;
use waveform_core::{colors, config, lyrics, np, scenes};
use waveform_gpu::lyrics::{LAYOUT, Track};
use waveform_gpu::{Scene, Shot};
use waveform_image::file;
use waveform_image::pil::{Filter, Img};
use waveform_image::text::Face;
use waveform_media::encode::{Encoder, Frames, Job};

use crate::stage::{Ask, PREROLL, Song, Stage, find_song, frame_index, load_song, moments};
use crate::stats::{Flashes, H, W, luma, thumb};

const HELP: &str = "\
Look-dev tool: what a video will show (world + ring + cover, colours from the song's cover), as stills, review sheets,
strips, clips, timings and whole-song QA numbers.

    waveform-engine preview still  <scene> [--at calm|groove|drop|<seconds>]      previews/<scene>_<at>.png
    waveform-engine preview strip  <scene> [--at <t>] [--step <s>] [--n <N>]       previews/strip_<scene>.png
    waveform-engine preview review <scene> [--song S] [--others \"A,B,C\"]           previews/review/<scene>.jpg
    waveform-engine preview covers <scene>                                         previews/review/<scene>_covers.jpg
    waveform-engine preview qa     [--scenes a,b] [--song S] [--where 3]           whole-song numbers
    waveform-engine preview sheet  [--scenes a,b] [--tag T]                        calm / groove / drop per scene
    waveform-engine preview catalog [--at drop]                                    every scene, one moment
    waveform-engine preview matrix <scene> [--at drop]                             all the named palettes
    waveform-engine preview clip   <scene> [--drop scene] [--start 40] [--dur 20] [--crf 16]    previews/<scene>.mp4, with audio
    waveform-engine preview reel   [--scenes a,b] [--each seconds] [--crf 16]      previews/showreel.mp4
    waveform-engine preview bench  [--scenes a,b] [--at drop]                      ms per frame at 2560x1440

Options every command takes:
    --song <title or path>     the song (default: preview_song in config.toml; review: review_song; qa: stress_song)
    --ring <style|none|auto>   ring style around the disc; auto = the world's first \"rings\" entry
    --palette cover|emblem|demo|<name>  colours: from the song's cover (default), the channel's own, the scene's demo_palette, or
                               palettes.json
    --no-disc                  the world alone: no ring, no cover
    --badge <png>              this picture in the middle, and --bars: its printed equalizer plays (as the Colors sheet's switch has it)
    --wrap                     the badge is laid round the look's own body, in a look that can (meta \"wrap\")
    --res WxH  --samples N  --seed S  --fps N
    --out <path>               .jpg writes JPEG (quality 90), anything else PNG
still and strip take an --at under 0: before the song, in a look that begins there (meta \"lead_in\"). still also takes --lyrics <file.lrc> [--lyrics-style name]; strip takes --cols N and --tag T.

qa renders at 640x360, 30 fps, 2 samples, with each scene's ring and the song's cover:
    luma   mean picture brightness 0..255 while the song is audible: mean, 5th and 95th percentile
    dark%  share of audible frames that are nearly black (mean < 6): the scene went empty
    fog%   share of frames where over a third of the picture is brighter than 200: washed out
    flash  worst second: flashes over a quarter of the picture. Limit 3
    over%  share of the song above that limit. Must be 0
    red    the same count for flashes to or from saturated red, which the guideline limits separately
    jump   biggest change of the whole picture's mean luminance between two frames, cd/m2 of 200, outside the half second after
           a drop lands (the house flash). One frame of lightning is a single flash, so flash lets it through; this does not.
           Over 15 needs a look
    drop/x picture brightness inside drops divided by outside: a drop has to read as more
    title  mean brightness of the title corner (bottom-left 35 % x 18 %) during the first 10 s
    --where N lists the seconds to look at with strip --at <t> --step 0.033";

const COMMON: &str = "song fps res samples palette ring no-disc badge bars wrap seed out";
type Run = fn(&Preview) -> Result<(), String>;
/// A command, whether it takes a scene, and its own options.
const COMMANDS: [(&str, bool, &str, Run); 11] = [
    ("still", true, "at lyrics lyrics-style", Preview::still),
    ("strip", true, "at step n cols tag", Preview::strip),
    ("review", true, "others", Preview::review),
    ("covers", true, "", Preview::covers),
    ("sheet", false, "scenes tag", Preview::sheet),
    ("catalog", false, "at", Preview::catalog),
    ("matrix", true, "at", Preview::matrix),
    ("clip", true, "drop start dur crf", Preview::clip),
    ("reel", false, "scenes each crf", Preview::reel),
    ("bench", false, "scenes at", Preview::bench),
    ("qa", false, "scenes where", Preview::qa),
];

const REVIEW_OTHERS: &str = "Before We Fall,Fragments of Forever,Unstoppable";
const COVER_SONGS: [&str; 8] =
    ["Aurora Pulse", "Aetheric Horizon", "Before We Fall", "Feather Light", "Fragments of Forever", "Gold to Silver", "Unstoppable", "Above the Clouds"];

struct Preview {
    root: PathBuf,
    cfg: Value,
    scene: String,
    given: HashMap<String, String>,
    fps: usize,
    ask: Ask,
}

/// Text with a black edge (edge 0: none), its top left corner at (x, y), on an RGB or a clear RGBA picture.
pub fn write(img: &mut Img, text: &str, x: i64, y: i64, size: usize, edge: i64, ink: [u8; 3]) -> Result<(), String> {
    let face = Face::new("")?;
    let (mask, _, _) = face.render(&face.layout(text, size as u32, "", 0.0)?, 1, 0.0)?;
    let flat = |v: [u8; 3]| Img::new(mask.w, mask.h, img.c, &[v[0], v[1], v[2], 255][..img.c]);
    let (black, ink) = (flat([0; 3]), flat(ink));
    for (dx, dy) in (-edge..=edge).flat_map(|dy| (-edge..=edge).map(move |dx| (dx, dy))).filter(|(x, y)| x * x + y * y <= edge * edge) {
        img.paste_masked(&black, x + dx, y + dy, &mask);
    }
    img.paste_masked(&ink, x, y, &mask);
    Ok(())
}

/// Labelled thumbnails in a grid, labels above the tiles, or (pad 0) on them, edge to edge.
fn grid(tiles: &[(Img, String)], cols: usize, tw: usize, th: usize, pad: usize) -> Result<Img, String> {
    let mut img = Img::new(tw * cols, (th + pad) * tiles.len().div_ceil(cols), 3, &[8, 8, 10]);
    for (k, (tile, label)) in tiles.iter().enumerate() {
        let (x, y) = ((k % cols * tw) as i64, (k / cols * (th + pad)) as i64);
        img.paste(&tile.resize(tw, th, Filter::Lanczos), x, y + pad as i64);
        if pad > 0 {
            write(&mut img, label, x + 6, y + 4, 17, 0, [235; 3])?;
        } else {
            write(&mut img, label, x + 8, y + 6, (th / 22).max(12), 2, [255; 3])?;
        }
    }
    Ok(img)
}

/// A number as Python's {:w.pf} writes it.
fn cell(v: f64, width: usize, digits: usize) -> String {
    if v.is_nan() { format!("{:>width$}", "nan") } else { format!("{v:width$.digits$}") }
}

impl Preview {
    fn text(&self, key: &str) -> Option<&str> {
        self.given.get(key).map(String::as_str)
    }

    fn num<T: FromStr>(&self, key: &str, otherwise: T) -> Result<T, String> {
        self.text(key).map_or(Ok(otherwise), |v| v.parse().map_err(|_| format!("--{key}: {v} is not a number")))
    }

    fn at(&self) -> &str {
        self.text("at").unwrap_or("drop")
    }

    fn song(&self, arg: Option<&str>, key: &str) -> Result<Song, String> {
        self.song_at(arg, key, self.fps)
    }

    fn song_at(&self, arg: Option<&str>, key: &str, fps: usize) -> Result<Song, String> {
        load_song(&self.root, &self.cfg, &find_song(&self.cfg, arg, key)?, fps)
    }

    fn preview_song(&self) -> Result<Song, String> {
        self.song(self.text("song"), "preview_song")
    }

    fn stage(&self, res: &str) -> Result<Stage, String> {
        let res = self.text("res").unwrap_or(res);
        let size = res.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
        let (w, h) = size.ok_or_else(|| format!("--res {res}: a size is WxH"))?;
        Stage::new(&self.root, w, h, self.num("samples", 4)?)
    }

    /// --scenes, or every world.
    fn worlds(&self) -> Result<Vec<String>, String> {
        let all = || Ok(scenes::manifest(&self.root)?.0.iter().filter(|m| m.has_role("main")).map(|m| m.id.clone()).collect());
        self.text("scenes").map_or_else(all, |s| Ok(s.split(',').map(str::to_owned).collect()))
    }

    /// --out, or this file in previews\.
    fn out(&self, name: &str) -> PathBuf {
        self.text("out").map_or_else(|| self.root.join("previews").join(name), PathBuf::from)
    }

    fn save(&self, img: &Img, name: &str) -> Result<(), String> {
        let out = self.out(name);
        file::save(&out, img)?;
        println!("{}", out.display());
        Ok(())
    }

    fn shot(&self, stage: &mut Stage, song: &mut Song, scene: &str, i: usize) -> Result<Img, String> {
        let world = stage.scene(scene)?;
        stage.shot(&self.cfg, song, &world, i, &self.ask)
    }

    fn ring_name(&self, stage: &mut Stage, scene: &str) -> Result<String, String> {
        let world = stage.scene(scene)?;
        let name = stage.ring_name(&world.borrow(), &self.ask);
        Ok(name.map_or("no disc".into(), |r| format!("ring {r}")))
    }

    fn still(&self) -> Result<(), String> {
        let (scene, at) = (&self.scene, self.at());
        let mut song = self.preview_song()?;
        let mut stage = self.stage("1280x720")?;
        let i = frame_index(&song.f, at)?;
        stage.eng.before = at.parse::<f64>().map_or(0.0, |t| (-t).max(0.0)); // --at -0.5: before the song, in a look that begins there
        if let Some(path) = self.text("lyrics") {
            // the song's lyrics, as a render shows them
            let src = lyrics::read_text_any(Path::new(path)).map_err(|e| format!("{path}: {e}"))?;
            let meta = stage.scene(scene)?.borrow().meta.clone();
            let pal = stage.pal(&mut song, &meta, &self.ask)?;
            let style = self.text("lyrics-style").unwrap_or("karaoke");
            stage.eng.lyrics = Some(Track::new(parse_lrc(&src, Some(song.f.duration)), style, &pal, "", !meta.is_emblem())?);
            stage.eng.layout = LAYOUT;
        }
        let img = self.shot(&mut stage, &mut song, scene, i)?;
        self.save(&img, &format!("{scene}_{at}.png"))?;
        println!("  {}, frame {i}, t={:.2}s, {}, palette {}", song.name(), i as f64 / song.f.fps as f64, self.ring_name(&mut stage, scene)?, self.ask.palette);
        Ok(())
    }

    /// One scene at several moments. --step 10 walks through the song (does it ever go empty?), --step 0.0167 shows consecutive
    /// frames (does anything pop?).
    fn strip(&self) -> Result<(), String> {
        let scene = &self.scene;
        let mut song = self.preview_song()?;
        let mut stage = self.stage("1280x720")?;
        let at = self.text("at").unwrap_or("0");
        let (step, fps) = (self.num("step", 10.0)?, song.f.fps as f64);
        let first = match at.parse::<f64>() {
            Ok(t) if t < 0.0 => (t * fps).round_ties_even() as i64, // before the song
            _ => frame_index(&song.f, at)? as i64,
        };
        let mut tiles = Vec::new();
        for k in 0..self.num("n", 16)? {
            let on = first + (f64::from(k) * step * fps).round_ties_even() as i64;
            let i = on.clamp(0, song.f.n as i64 - 1) as usize;
            stage.eng.before = (-on).max(0) as f64 / fps;
            let drop = if song.f.get("drop")[i] > 0.5 { " DROP" } else { "" };
            tiles.push((self.shot(&mut stage, &mut song, scene, i)?, format!("{scene} t={:.2}s{drop}", on.min(i as i64) as f64 / fps)));
        }
        self.save(&grid(&tiles, self.num("cols", 4)?, 480, 270, 26)?, &format!("strip_{scene}{}.png", self.text("tag").unwrap_or("")))
    }

    /// The art director's sheet: calm, groove and drop on one song, then the drop on three others.
    fn review(&self) -> Result<(), String> {
        let scene = &self.scene;
        let mut main = self.song(self.text("song").or(self.cfg["review_song"].as_str()), "review_song")?;
        let mut stage = self.stage("1280x720")?;
        let ring = self.ring_name(&mut stage, scene)?;
        let mut tiles = Vec::new();
        for (at, i) in moments(&main.f) {
            let more = if at == "calm" { format!("  [{scene}, {ring}]") } else { String::new() };
            tiles.push((self.shot(&mut stage, &mut main, scene, i)?, format!("{at} - {}{more}", main.name())));
        }
        let others = self.text("others").unwrap_or(REVIEW_OTHERS).split(',').map(str::trim).filter(|s| !s.is_empty());
        for name in others.take(3) {
            tiles.push(self.drop_of(&mut stage, name, "drop - ")?);
        }
        self.save(&grid(&tiles, 3, 640, 360, 0)?, &format!("review/{scene}.jpg"))
    }

    /// The scene at the drop of a song, and its label.
    fn drop_of(&self, stage: &mut Stage, name: &str, before: &str) -> Result<(Img, String), String> {
        let mut song = self.song(Some(name), "preview_song")?;
        let i = frame_index(&song.f, "drop")?;
        Ok((self.shot(stage, &mut song, &self.scene, i)?, format!("{before}{}", song.name())))
    }

    /// The scene's drop on 8 songs with different cover colours.
    fn covers(&self) -> Result<(), String> {
        let mut stage = self.stage("1280x720")?;
        let tiles = COVER_SONGS.iter().map(|name| self.drop_of(&mut stage, name, "")).collect::<Result<Vec<_>, _>>()?;
        self.save(&grid(&tiles, 4, 480, 270, 0)?, &format!("review/{}_covers.jpg", self.scene))
    }

    /// Calm, groove and drop of every scene, five scenes a page.
    fn sheet(&self) -> Result<(), String> {
        let mut song = self.preview_song()?;
        let ids = self.worlds()?;
        let mut stage = self.stage("1280x720")?;
        let tag = self.text("tag").unwrap_or("");
        for (page, rows) in ids.chunks(5).enumerate() {
            let mut tiles = Vec::new();
            for id in rows {
                let ring = self.ring_name(&mut stage, id)?;
                for (at, i) in moments(&song.f) {
                    let label = format!("{id}  [{ring}]  {at}  t={:.1}s", i as f64 / song.f.fps as f64);
                    tiles.push((self.shot(&mut stage, &mut song, id, i)?, label));
                }
            }
            let name = if self.text("scenes").is_some() { rows.join("+") } else { page.to_string() };
            let img = grid(&tiles, 3, 640, 360, 28)?;
            if ids.len() > 5 && self.text("out").is_some() {
                let out = self.root.join("previews").join(format!("sheet_{tag}{name}.png")); // more than one page: --out names one file
                file::save(&out, &img)?;
                println!("{}", out.display());
            } else {
                self.save(&img, &format!("sheet_{tag}{name}.png"))?;
            }
        }
        Ok(())
    }

    /// One picture of every scene at the same moment of the song.
    fn catalog(&self) -> Result<(), String> {
        let mut song = self.preview_song()?;
        let mut stage = self.stage("1280x720")?;
        let i = frame_index(&song.f, self.at())?;
        let mut tiles = Vec::new();
        for id in self.worlds()? {
            let label = format!("{id}  [{}]", self.ring_name(&mut stage, &id)?);
            tiles.push((self.shot(&mut stage, &mut song, &id, i)?, label));
        }
        self.save(&grid(&tiles, 5, 512, 288, 26)?, &format!("catalog_{}.png", self.at()))
    }

    /// One scene in every named palette at one moment: finds the palettes a scene cannot carry.
    fn matrix(&self) -> Result<(), String> {
        let (scene, at) = (&self.scene, self.at());
        let mut song = self.preview_song()?;
        let mut stage = self.stage("1280x720")?;
        let i = frame_index(&song.f, at)?;
        let world = stage.scene(scene)?;
        let mut world = world.borrow_mut();
        let ring = stage.ring(&world, &self.ask)?;
        stage.dress(&self.cfg, &mut song, &self.ask, &world, None)?;
        let mut tiles = Vec::new();
        for (name, hex) in scenes::palette_hex(&self.root)? {
            let pal: Vec<[f32; 3]> = hex.iter().map(|h| colors::hex_to_linear(h)).collect();
            tiles.push((stage.render_still(&song.f, &mut world, i, &pal, self.ask.seed, ring.as_ref()), format!("{scene} [{name}] {at}")));
        }
        self.save(&grid(&tiles, 4, 480, 270, 26)?, &format!("matrix_{scene}_{at}.png"))
    }

    fn encoder(&self, stage: &Stage, song: &Song, out: &Path, start: f64, duration: f64) -> Result<Encoder, String> {
        if let Some(dir) = out.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        Encoder::open(&Job {
            out: &out.to_string_lossy(),
            w: stage.eng.w,
            h: stage.eng.h,
            fps: song.f.fps,
            frames: Frames::Rgb,
            audio: &song.path.to_string_lossy(),
            duration,
            start,
            lead: 0.0,
            crf: self.num("crf", 16)?,
            preset: "medium",
            gpu: None,
            title: "",
            artist: "",
            qp: 0,
        })
    }

    fn made(out: &Path, frames: usize, t0: Instant) {
        let s = t0.elapsed().as_secs_f64();
        println!("{}  {frames} frames in {s:.1}s = {:.1} fps", out.display(), frames as f64 / s);
    }

    /// A stretch of the song as its video would show it: the pipeline without looks, fades, title and lyrics.
    fn clip(&self) -> Result<(), String> {
        let mut song = self.preview_song()?;
        let mut stage = self.stage("2560x1440")?;
        let world = stage.scene(&self.scene)?;
        let second = self.text("drop").map(|d| stage.scene(d)).transpose()?;
        let mut world = world.borrow_mut();
        let mut second = second.as_ref().map(|d| d.borrow_mut());
        stage.dress(&self.cfg, &mut song, &self.ask, &world, second.as_deref())?;
        let ring = stage.ring(&world, &self.ask)?;
        let mut ring = ring.as_ref().map(|r| r.borrow_mut());
        let pal = stage.pal(&mut song, &world.meta, &self.ask)?;
        let f = &song.f;
        let mix = if second.is_some() { drop_mix(f, 0.35, 12.0) } else { vec![0.0; f.n] };
        let first = (self.num("start", 0.0)? * f.fps as f64) as usize;
        let last = f.n.min(first + (self.num("dur", 20.0)? * f.fps as f64) as usize);
        let out = self.out(&format!("{}{}.mp4", self.scene, self.text("drop").map(|d| format!("+{d}")).unwrap_or_default()));
        let mut frame = |stage: &mut Stage, i: usize| {
            let shot = Shot { mix: f64::from(mix[i]), pal: &pal, seed: self.ask.seed, fade: 1.0, overlay: 0.0 };
            stage.eng.frame(f, i, &mut world, second.as_deref_mut(), ring.as_deref_mut(), &shot)
        };
        for i in first.saturating_sub(PREROLL)..first {
            frame(&mut stage, i); // warm up feedback history
        }
        let fps = f.fps as f64;
        let mut enc = self.encoder(&stage, &song, &out, first as f64 / fps, last.saturating_sub(first) as f64 / fps)?;
        let t0 = Instant::now();
        for i in first..last {
            enc.write(&frame(&mut stage, i)).map_err(|e| format!("ffmpeg stopped: {e}"))?;
        }
        enc.finish().map_err(|e| e.to_string())?;
        Self::made(&out, last.saturating_sub(first), t0);
        Ok(())
    }

    /// Every scene in one video, a few seconds each over the preview song, its name in the corner: the quickest way to judge the
    /// whole catalogue in motion.
    fn reel(&self) -> Result<(), String> {
        let mut song = self.preview_song()?;
        let mut stage = self.stage("2560x1440")?;
        let (w, h, ids) = (stage.eng.w, stage.eng.h, self.worlds()?);
        let each = ((self.num("each", song.f.duration / ids.len() as f64)? * song.f.fps as f64) as usize).max(1);
        let n = song.f.n.min(each * ids.len());
        let out = self.out("showreel.mp4");
        let mut enc = self.encoder(&stage, &song, &out, 0.0, n as f64 / song.f.fps as f64)?;
        let t0 = Instant::now();
        for (k, id) in ids.iter().enumerate().take(n.div_ceil(each)) {
            // a hard cut to the next scene
            let world = stage.scene(id)?;
            let mut world = world.borrow_mut();
            stage.dress(&self.cfg, &mut song, &self.ask, &world, None)?;
            let (pal, ring) = (stage.pal(&mut song, &world.meta, &self.ask)?, stage.ring(&world, &self.ask)?);
            let mut label = Img::new(w, h, 4, &[0; 4]);
            let name = format!("{}/{}  {id}  [{}]", k + 1, ids.len(), stage.ring_name(&world, &self.ask).map_or("no disc".into(), |r| format!("ring {r}")));
            let of = |share: f64| (h as f64 * share).round_ties_even();
            write(&mut label, &name, (w as f64 * 0.02) as i64, of(0.03) as i64, of(0.028) as usize, of(0.003) as i64, [255; 3])?;
            stage.eng.set_overlay(&label)?;
            let (first, last) = (k * each, n.min((k + 1) * each));
            let mut ring = ring.as_ref().map(|r| r.borrow_mut());
            let from = if world.feedback() { first.saturating_sub(PREROLL) } else { first }; // feedback scenes need history before they are shown
            for i in from..last {
                let quarter = 0.25 * song.f.fps as f64;
                let fade = if i < first { 1.0 } else { ((i - first + 1) as f64 / quarter).min((last - i) as f64 / quarter).min(1.0) };
                let shot = Shot { mix: 0.0, pal: &pal, seed: self.ask.seed, fade, overlay: if i < first { 0.0 } else { 0.85 } };
                let px = stage.eng.frame(&song.f, i, &mut world, None, ring.as_deref_mut(), &shot);
                if i >= first {
                    enc.write(&px).map_err(|e| format!("ffmpeg stopped: {e}"))?;
                }
            }
        }
        enc.finish().map_err(|e| e.to_string())?;
        Self::made(&out, n, t0);
        Ok(())
    }

    /// ms per frame, world + ring + cover, at --res (default 2560x1440).
    fn bench(&self) -> Result<(), String> {
        let mut song = self.preview_song()?;
        let mut stage = self.stage("2560x1440")?;
        let i = frame_index(&song.f, self.at())?;
        println!("{}x{}, {} samples", stage.eng.w, stage.eng.h, self.num("samples", 4)?);
        for id in self.worlds()? {
            let world = stage.scene(&id)?;
            let mut world = world.borrow_mut();
            let (pal, mut ring) = self.dressed(&mut stage, &mut song, &world)?;
            let mut t0 = Instant::now();
            for k in 0..11 {
                if k == 1 {
                    t0 = Instant::now(); // the first frame draws what is drawn once
                }
                let shot = Shot { mix: 0.0, pal: &pal, seed: 0.37, fade: 1.0, overlay: 0.0 };
                let mut ring = ring.as_mut().map(|r| r.borrow_mut());
                stage.eng.frame(&song.f, (i + k).min(song.f.n - 1), &mut world, None, ring.as_deref_mut(), &shot);
            }
            let ms = t0.elapsed().as_secs_f64() * 100.0;
            let ring = stage.ring_name(&world, &self.ask).map_or("no disc".into(), |r| format!("ring {r}"));
            println!("  {id:12} {ms:7.1} ms/frame  {:6.1} fps  ({ring})", 1000.0 / ms);
        }
        Ok(())
    }

    /// The song's cover and size in the engine for this world; its colours and its ring.
    fn dressed(&self, stage: &mut Stage, song: &mut Song, world: &Scene) -> Result<(Vec<[f32; 3]>, Ring), String> {
        stage.dress(&self.cfg, song, &self.ask, world, None)?;
        Ok((stage.pal(song, &world.meta, &self.ask)?, stage.ring(world, &self.ask)?))
    }

    /// Numbers for a whole song per scene: what stills cannot show (empty stretches, fog, flashing).
    fn qa(&self) -> Result<(), String> {
        const FPS: usize = 30;
        let mut song = self.song_at(self.text("song"), "stress_song", FPS)?; // the hardest-hitting song: the worst case for flashing
        let mut stage = Stage::new(&self.root, 640, 360, 2)?;
        println!("{}", song.name());
        println!(
            "{:10} {:7} {:>5} {:>5} {:>5} {:>6} {:>5} {:>6} {:>6} {:>5} {:>5} {:>6} {:>6}",
            "scene", "ring", "luma", "p5", "p95", "dark%", "fog%", "flash", "over%", "red", "jump", "drop/x", "title"
        );
        let n = song.f.n;
        let above = |song: &Song, name: &str, x: f32| -> Vec<bool> { song.f.get(name).iter().map(|v| *v > x).collect() };
        let (audible, in_drop) = (above(&song, "level", 0.15), above(&song, "drop", 0.5));
        let calm: Vec<bool> = song.f.get("impact").iter().map(|v| *v < 0.35).collect();
        for id in self.worlds()? {
            let world = stage.scene(&id)?;
            let mut world = world.borrow_mut();
            let (pal, ring) = self.dressed(&mut stage, &mut song, &world)?;
            let mut ring = ring.as_ref().map(|r| r.borrow_mut());
            let (mut y, mut fog, mut title) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
            let mut flashes = Flashes::default();
            for i in 0..n {
                let shot = Shot { mix: 0.0, pal: &pal, seed: self.ask.seed, fade: 1.0, overlay: 0.0 };
                let px = thumb(&stage.eng.frame(&song.f, i, &mut world, None, ring.as_deref_mut(), &shot), stage.eng.w, stage.eng.h);
                let l = luma(&px);
                y.push(f64::from(np::mean_f32(&l)));
                fog.push(l.iter().filter(|v| **v > 200.0).count() as f64 / l.len() as f64);
                let corner = (H - 16..H).fold(0f32, |sum, r| sum + np::pairwise_sum(&l[r * W..][..56]));
                title.push(f64::from(corner / (16.0 * 56.0)));
                flashes.add(&px);
            }
            let (fl, rf) = flashes.rates(FPS);
            let means: Vec<f32> = flashes.lum.iter().map(|r| np::mean_f32(r)).collect();
            let step: Vec<f32> = (1..n).map(|i| if calm[i] && calm[i - 1] { (means[i] - means[i - 1]).abs() } else { 0.0 }).collect();
            let of = |v: &[f64], keep: &dyn Fn(usize) -> bool| -> Vec<f64> { (0..n).filter(|&i| keep(i)).map(|i| v[i]).collect() };
            let ya = of(&y, &|i| audible[i]);
            let ratio = if in_drop.contains(&true) {
                np::mean_f64(&of(&y, &|i| in_drop[i] && audible[i])) / np::mean_f64(&of(&y, &|i| !in_drop[i] && audible[i])).max(1e-6)
            } else {
                f64::NAN
            };
            let share = |v: &[f64], is: &dyn Fn(f64) -> bool| 100.0 * v.iter().filter(|x| is(**x)).count() as f64 / v.len() as f64;
            let most = |v: &[f64]| v.iter().copied().fold(0.0, f64::max);
            let rname = ring.as_ref().map_or("-".to_owned(), |r| r.id.trim_start_matches("circle_").to_owned());
            let jump = f64::from(step.iter().copied().fold(0.0, f32::max));
            println!(
                "{id:10} {rname:7} {} {} {} {} {} {} {} {} {} {} {}",
                cell(np::mean_f64(&ya), 5, 1),
                cell(np::percentile(&ya, 5.0), 5, 1),
                cell(np::percentile(&ya, 95.0), 5, 1),
                cell(share(&ya, &|v| v < 6.0), 6, 1),
                cell(share(&of(&fog, &|i| audible[i]), &|v| v > 1.0 / 3.0), 5, 1),
                cell(most(&fl), 6, 1),
                cell(share(&fl, &|v| v > 3.0), 6, 1),
                cell(most(&rf), 5, 1),
                cell(jump, 5, 1),
                cell(ratio, 6, 2),
                cell(np::mean_f64(&title[..n.min(10 * FPS)]), 6, 1),
            );
            if let Some(limit) = self.text("where").map(|_| self.num("where", 3.0)).transpose()? {
                // the seconds to look at
                let busy: Vec<usize> = (0..n).filter(|&i| fl[i] >= limit).collect();
                let starts = busy.iter().enumerate().filter(|&(k, i)| k == 0 || i - busy[k - 1] > FPS).map(|(_, i)| format!("{:.1}s", *i as f64 / FPS as f64));
                let starts = starts.collect::<Vec<_>>().join(", ");
                let worst = step.iter().position(|v| f64::from(*v) == jump).unwrap_or(0);
                println!(
                    "           {limit:?}+ flashes/s from: {}   biggest jump at {:.2}s",
                    if starts.is_empty() { "never" } else { &starts },
                    (worst + 1) as f64 / FPS as f64
                );
            }
        }
        Ok(())
    }
}

type Ring = Option<std::rc::Rc<std::cell::RefCell<Scene>>>;

pub fn main(root: &Path, args: &[String]) -> Result<i32, String> {
    let name = args.first().map_or("", String::as_str);
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{HELP}");
        return Ok(if args.is_empty() { 2 } else { 0 });
    }
    let &(_, takes_scene, own, run) = COMMANDS.iter().find(|c| c.0 == name).ok_or_else(|| format!("no preview {name}\n\n{HELP}"))?;
    let known = |o: &str| COMMON.split(' ').chain(own.split(' ')).any(|k| k == o);
    let (mut given, mut scene) = (HashMap::new(), None);
    let mut it = args[1..].iter();
    while let Some(a) = it.next() {
        let Some(option) = a.strip_prefix("--") else {
            if !takes_scene || scene.is_some() {
                return Err(format!("preview {name}: unrecognized: {a}"));
            }
            scene = Some(a.clone());
            continue;
        };
        let (key, value) = option.split_once('=').map_or((option, None), |(k, v)| (k, Some(v.to_owned())));
        if !known(key) || key.is_empty() {
            return Err(format!("preview {name}: unrecognized: {a}"));
        }
        let value = if ["no-disc", "bars", "wrap"].contains(&key) { Some(String::new()) } else { value.or_else(|| it.next().cloned()) };
        given.insert(key.to_owned(), value.ok_or_else(|| format!("--{key} needs a value"))?);
    }
    if takes_scene && scene.is_none() {
        return Err(format!("preview {name} needs a scene"));
    }
    let ring = given.get("ring").cloned().unwrap_or_else(|| "auto".into());
    if ring != "auto" && !scenes::ring_exists(root, &ring) {
        return Err(format!("--ring {ring}: no shaders/scenes/circle_{ring}.glsl"));
    }
    let mut p = Preview { root: root.to_owned(), cfg: config::load(root, None, true)?, scene: scene.unwrap_or_default(), given, fps: 60, ask: Ask::default() };
    p.fps = p.num("fps", 60)?;
    let palette = p.text("palette").unwrap_or("cover").to_owned();
    let (badge, equalizer, wrap) = (p.text("badge").map(str::to_owned), p.text("bars").is_some(), p.text("wrap").is_some());
    let tuning = (badge.is_some() || equalizer || wrap).then(|| Tuning { badge, equalizer, wrap, ..Tuning::default() });
    p.ask = Ask { palette, ring, no_disc: p.text("no-disc").is_some(), seed: p.num("seed", 0.37)?, tuning };
    run(&p)?;
    Ok(0)
}
