//! One song, start to finish: analysis, render, encode, flash check, sidecar.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use waveform_core::analysis::project::{Features, drop_mix};
use waveform_core::colors::{self, Tuning};
use waveform_core::looks::Look;
use waveform_core::{cache, config, lyrics, motion, py, scenes, timing};
use waveform_gpu::lyrics::{LAYOUT, Track};
use waveform_gpu::{Engine, Handover, Shot, badge_px};
use waveform_image::cover::{self, Dress, Memo};
use waveform_image::title::{title_alpha, title_card};
use waveform_media::encode::{self, Encoder, Frames, Gpu, Job, Writer};

use crate::stage::{load_cover, reacting};
use crate::stats::{CELLS, Flashes, H, W, luminance_cells, thumb};

/// smoothstep(0, length, x); a length of 0 means no fade.
fn ramp(length: f64, x: f64) -> f64 {
    if length <= 0.0 {
        return 1.0;
    }
    let t = (x / length).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub use waveform_core::config::title_of;

/// The song's title and artist as its title card and its video's own tags have them: the ones in the song file's tags ([title] tags), its
/// file's name where it has no title. An artist set in Settings is every song's.
pub fn names_of(cfg: &Value, song: &Path) -> (String, String) {
    let tags = if cfg["title"]["tags"].as_bool().unwrap_or(true) { waveform_media::tags(&song.to_string_lossy()) } else { Default::default() };
    card_names(cfg, song, tags.get("title").map(String::as_str), tags.get("artist").map(String::as_str))
}

/// names_of() with the file's tags read before.
pub fn card_names(cfg: &Value, song: &Path, title: Option<&str>, artist: Option<&str>) -> (String, String) {
    let from_tags = cfg["title"]["tags"].as_bool().unwrap_or(true);
    let tag = |t: Option<&str>| t.map(str::trim).filter(|t| from_tags && !t.is_empty()).map(str::to_owned);
    let set = cfg["title"]["artist"].as_str().map(str::trim).filter(|a| !a.is_empty()).map(str::to_owned);
    let file = || song.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    (tag(title).unwrap_or_else(file), set.or_else(|| tag(artist)).unwrap_or_default())
}

/// The quality preset a job is made at (config.toml [quality]).
pub fn preset(cfg: &Value) -> &Value {
    &cfg["quality"][cfg["video"]["quality"].as_str().unwrap_or("")]
}

/// Analyse first, so the caller can pick the look knowing whether the song has drops. The job's own settings (its drop list,
/// drops on or off, trim), through the same analysis stills and the Drops timeline read.
pub fn prepare(root: &Path, song: &Path, cfg: &Value) -> Result<Features, String> {
    let fps = preset(cfg)["fps"].as_u64().ok_or("the quality has no fps")? as usize;
    cache::features_with(root, song, fps, cfg)
}

pub struct Stats {
    pub seconds: f64,
    /// flashes a second at worst, of light or of saturated red, of red alone, and for how many seconds either is over 3
    pub flash: f64,
    pub flash_red: f64,
    pub flash_over_s: f64,
    pub encoder: String,
    pub encoder_note: Option<String>,
}

enum Failed {
    /// The graphics card's encoder stopped, or wrote a video that does not show what was rendered.
    Broken(String),
    Other(String),
}

impl From<String> for Failed {
    fn from(e: String) -> Failed {
        Failed::Other(e)
    }
}

/// Render f with look into out (an .mp4) plus out's .look.json. progress(done, total) per frame: how long the render was held there, which
/// does not count as time it took. Writes to a .part file first: an
/// interrupted render never leaves a half video behind.
///
/// With [video] encoder = "gpu" the graphics card encodes, when one here can, at the quality preset's gpu_qp. Its video is
/// checked against the frames that were rendered; if the encoder stopped (AMD's driver crashed once while it was being measured,
/// 2026-12-12, and not again on the same clip) or its video does not show what was rendered, the
/// song is made again on the CPU, and the note says why.
pub fn render_song(
    root: &Path,
    song: &Path,
    out: &Path,
    cfg: &Value,
    f: &Features,
    look: &Look,
    progress: &mut dyn FnMut(usize, usize) -> Duration,
) -> Result<Stats, String> {
    let wants = cfg["video"]["encoder"] == "gpu";
    let gpu = if wants { encode::gpu_encoder() } else { None };
    if wants && gpu.is_none() {
        eprintln!("warning: no graphics card encoder works on this computer: the CPU encodes");
    }
    render_with(root, song, out, cfg, f, look, progress, gpu.as_ref())
}

/// render_song() with the encoder it found: a graphics card's, falling back to the CPU, or None, the CPU.
fn render_with(
    root: &Path,
    song: &Path,
    out: &Path,
    cfg: &Value,
    f: &Features,
    look: &Look,
    progress: &mut dyn FnMut(usize, usize) -> Duration,
    gpu: Option<&Gpu>,
) -> Result<Stats, String> {
    let said = |e: Failed| match e {
        Failed::Broken(e) | Failed::Other(e) => e,
    };
    match render(root, song, out, cfg, f, look, progress, gpu) {
        Err(Failed::Broken(e)) => {
            eprintln!("warning: {}: {e}; made again on the CPU", title_of(song));
            let mut stats = render(root, song, out, cfg, f, look, progress, None).map_err(said)?;
            stats.encoder_note = Some(format!("The graphics card's video was not right ({e}): made again on the CPU."));
            Ok(stats)
        }
        r => r.map_err(said),
    }
}

/// None when the video shows what was rendered: at 12 moments spread over it (clear of the fades), the frame decoded from the
/// file against the 16 x 9 luminance grid the flash check measured from the frame that was sent. Else what is wrong. Encoding
/// moves a cell by a cd/m2 or two; a green or garbled picture by tens.
fn differs(path: &Path, lum: &[[f32; CELLS]], fps: usize, w: usize, h: usize) -> Option<String> {
    let n = lum.len();
    let mut moments: Vec<usize> = (0..12).map(|k| (n as f64 * (0.1 + 0.8 * f64::from(k) / 11.0)) as usize).collect();
    moments.dedup();
    let mut worst = 0.0f64;
    for i in moments {
        let px = match encode::frame_at(&path.to_string_lossy(), i as f64 / fps as f64, w * h * 3) {
            Ok(px) => px,
            Err(e) => return Some(format!("its frame {i} {e}")),
        };
        let cells = luminance_cells(&thumb(&px, w, h));
        let off = |j: usize| lum[j].iter().zip(&cells).map(|(a, b)| f64::from((b - a).abs())).sum::<f64>() / CELLS as f64;
        let near = (i.saturating_sub(1)..=(i + 1).min(n - 1)).map(off).fold(f64::INFINITY, f64::min);
        worst = worst.max(near);
    }
    eprintln!("video check: the decoded frames are within {worst:.1} cd/m2 of the rendered ones");
    (worst >= 12.0).then(|| format!("its picture differs from the rendered one by {worst:.0} cd/m2"))
}

/// A file that goes when this does, unless it has been moved into place.
struct Part<'a>(&'a Path);

impl Drop for Part<'_> {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.0);
    }
}

/// render_song() with one encoder: the graphics card's or, None, the CPU.
fn render(
    root: &Path,
    song: &Path,
    out: &Path,
    cfg: &Value,
    f: &Features,
    look: &Look,
    progress: &mut dyn FnMut(usize, usize) -> Duration,
    gpu: Option<&Gpu>,
) -> Result<Stats, Failed> {
    let q = preset(cfg);
    let int = |k: &str| q[k].as_u64().map(|v| v as usize).ok_or_else(|| format!("the quality has no {k}"));
    let (w, h, samples) = (int("width")?, int("height")?, int("samples")?);
    let name = title_of(song);
    let num = |a: &str, b: &str, otherwise: f64| cfg[a][b].as_f64().unwrap_or(otherwise);
    let mode = cfg["title"]["show"].as_str().unwrap_or("intro");
    let font = cfg["title"]["font"].as_str().unwrap_or("");
    let t0 = Instant::now();
    let part_path = out.with_extension("part.mp4");
    let part = Part(&part_path);

    let mut eng = Engine::new(root, w, h, samples)?;
    eprintln!("gpu: {} | {} | {w}x{h} x{samples}", eng.ctx.renderer, eng.ctx.version); // which GPU and driver made it: engine.log, for a crash elsewhere
    eng.song = motion::song_gain(look.mood); // a calm song hits softer than an intense one, even in its drops
    eng.soft = motion::song_soft(look.mood); // and its hits are drawn smoother
    let art = Arc::new(load_cover(root, cfg, song)?);
    let mut a = eng.load(&look.main)?;
    let mut b = look.drop.as_deref().map(|d| eng.load(d)).transpose()?;
    let mut circle = eng.load(look.circle.as_deref().unwrap_or("circle_none"))?; // the disc is always on
    eng.hit_soft = a.meta.num("hit_soft", 0.0); // a world that wants its hits softer than the song's (emblem)
    eng.ring_soft = a.meta.num("ring_soft", 0.0); // or only the drop's ring (eclipse, skyline)
    eng.ring_hold = a.meta.num("ring_hold", 0.0); // a drop's row kept longer (cymatics' wave train)

    // The look's colours: from the cover, WaveForm's own or a named palette, or the song's own (the app's Colors)
    let own = colors::song_tuning(cfg, &name, &scenes::palette_names(root)?);
    let own = own.as_ref();
    eng.react = reacting(cfg, own); // the owner's multipliers on the house reactions, or the song's own
    (eng.cover_fit, eng.vignette, eng.cover_light) = colors::framing(own); // how much of its cover a look spreads behind shows, its vignette, its light
    let (palette, cols) = cover::look_colors(root, &art, &look.palette, own)?;
    let tuned = own.is_some_and(Tuning::recolored);
    let discs: Vec<[f64; 3]> = std::iter::once(a.disc).chain(b.as_ref().map(|b| b.disc)).collect();
    let wrap = a.meta.lays_badge(own, cfg["look"]["badge"].as_str().unwrap_or(""));
    let dress = Dress {
        root,
        meta: &a.meta,
        palette: &palette,
        px: badge_px(h, &discs, &a.meta, wrap),
        colors: (tuned || palette == "cover" || palette == "emblem").then_some(cols.as_slice()), // a named palette's backdrop: as before
        badge: cfg["look"]["badge"].as_str().unwrap_or(""),
        tuned,
        disc: own.and_then(|t| t.badge.as_deref()),
        equalizer: own.is_some_and(|t| t.equalizer),
        wrap,
        fit: eng.cover_fit,
        badge_recolor: cfg["look"]["badge_recolor"].as_bool().unwrap_or(true),
        cover_recolor: cfg["look"]["cover_recolor"].as_bool().unwrap_or(false),
    };
    let (back, sprite) = dress.dress(&art, &mut Memo::default())?;
    eng.set_art(&back)?; // the cover's square, enlarged with firm edges (the channel look: its backdrop)
    eng.set_cover(Some(&sprite))?; // the cover in the disc (the channel look, or a badge the song picked: the badge)
    let (title, artist) = names_of(cfg, song);
    if mode != "off" {
        eng.set_overlay(&title_card(w, h, &title, &artist, font)?)?;
    }
    let mix = if b.is_some() { drop_mix(f, num("look", "drop_scene_share", 0.35), 12.0) } else { vec![0.0; f.n] };
    let pal: Vec<[f32; 3]> = cols.iter().map(|h| colors::hex_to_linear(h)).collect();
    // Lyrics, on every look, when the song has them (lyrics/<title>.lrc). On the Default looks the figure makes room under them
    // (the engine applies the layout to those only).
    if timing::wanted(cfg, &name) {
        let lines = lyrics::load(root, &name, Some(f.duration));
        if !lines.is_empty() {
            eng.lyrics = Some(Track::new(lines, &timing::style_for(cfg, &name), &pal, font, !a.meta.is_emblem())?);
            eng.layout = if cfg["look"]["lyrics_room"].as_bool().unwrap_or(true) { LAYOUT } else { (0.0, 1.0) }; // Settings: Make room
        }
    }

    // x264's settings: the quality's own (Draft's, quicker ones), else [video]'s
    let x264 = |k: &str| q.get(k).unwrap_or(&cfg["video"][k]);
    let (crf, qp) = (x264("crf").as_i64().unwrap_or(16), q["gpu_qp"].as_i64().unwrap_or(16));
    // The card hands the frames over as the encoder takes them, a little behind the drawing; a size it cannot do so, or a card that
    // refuses, gives them as RGB, each read back as it is drawn.
    let mut hand =
        if Handover::fits(w, h) { Handover::new(&eng, (W, H)).map_err(|e| eprintln!("warning: frames are read back one by one: {e}")).ok() } else { None };
    // A look that begins before its song (meta "lead_in", seconds until the first sound): as many frames of it alone as the song leaves too few.
    let ahead = ((a.meta.num("lead_in", 0.0) - f.begins()).max(0.0) * f.fps as f64).ceil() as usize;
    let mut enc = Writer::new(Encoder::open(&Job {
        out: &part_path.to_string_lossy(),
        w,
        h,
        fps: f.fps,
        frames: if hand.is_some() { Frames::Nv12 } else { Frames::Rgb },
        audio: &song.to_string_lossy(),
        duration: f.duration,
        start: 0.0,
        lead: ahead as f64 / f.fps as f64,
        crf,
        preset: x264("preset").as_str().unwrap_or("medium"),
        gpu,
        qp,
        title: &title,
        artist: &artist,
    })?);
    let stopped = |i: usize| match gpu {
        Some(g) => Failed::Broken(format!("the {} encoder stopped at frame {i}", g.maker)),
        None => Failed::Other("ffmpeg stopped while encoding (disk full? see its message above)".into()),
    };
    let (mut flashes, mut held) = (Flashes::default(), Duration::ZERO);
    let (fade_in, fade_out) = (num("timing", "fade_in", 0.0), num("timing", "fade_out", 0.0));
    let fade_in = if ahead > 0 { fade_in.min(0.35) } else { fade_in }; // what comes before the song is there to be seen
    for (k, (i, &mix)) in std::iter::repeat_n((0, &mix[0]), ahead).chain(mix.iter().enumerate()).enumerate() {
        eng.before = ahead.saturating_sub(k) as f64 / f.fps as f64;
        let t = i as f64 / f.fps as f64 - eng.before;
        let fade = ramp(fade_in, k as f64 / f.fps as f64) * ramp(fade_out, f.duration - t);
        let overlay = title_alpha(t, mode) * eng.lyrics.as_ref().map_or(1.0, |l| 1.0 - l.presence(t)); // it gives way to lyrics
        let shot = Shot { mix: f64::from(mix), pal: &pal, seed: look.seed, fade, overlay };
        if let Some(hand) = &mut hand {
            eng.draw_frame(f, i, &mut a, b.as_mut(), Some(&mut circle), &shot);
            if let Some(frame) = hand.send(&eng, enc.buffer())? {
                flashes.add(&frame.thumb);
                enc.write(frame.nv12).map_err(stopped)?;
            }
        } else {
            let frame = eng.frame(f, i, &mut a, b.as_mut(), Some(&mut circle), &shot);
            flashes.add(&thumb(&frame, w, h));
            enc.write(frame).map_err(stopped)?;
        }
        held += progress(k + 1, f.n + ahead);
    }
    while let Some(frame) = hand.as_mut().map(|h| h.collect(enc.buffer())).transpose()?.flatten() {
        flashes.add(&frame.thumb);
        enc.write(frame.nv12).map_err(stopped)?;
    }
    let code = enc.finish().map_err(stopped)?.map_err(|e| e.to_string())?;
    if code != 0 {
        return Err(match gpu {
            Some(g) => Failed::Broken(format!("the {} encoder failed (exit code {:#x})", g.maker, code as u32)),
            None => Failed::Other(format!("ffmpeg failed with exit code {code}")),
        });
    }
    if gpu.is_some()
        && let Some(wrong) = differs(&part_path, &flashes.lum, f.fps, w, h)
    {
        return Err(Failed::Broken(wrong));
    }

    // the scenes were tuned on two songs; this covers every other song x scene x palette x seed
    let (light, red) = flashes.rates(f.fps);
    let most = |v: &[f64]| v.iter().copied().fold(0.0, f64::max);
    let stats = Stats {
        seconds: (t0.elapsed() - held).as_secs_f64(),
        flash: most(&light).max(most(&red)),
        flash_red: most(&red),
        flash_over_s: light.iter().zip(&red).filter(|(l, r)| l.max(**r) > 3.0).count() as f64 / f.fps as f64,
        encoder: encode::describe(gpu, crf, qp),
        encoder_note: None,
    };
    if let Err(e) = std::fs::rename(&part_path, out) {
        return Err(Failed::Other(match e.raw_os_error() {
            Some(5 | 32 | 33) => format!("could not overwrite \"{}\": is it open in a video player?", out.file_name().unwrap_or_default().to_string_lossy()),
            _ => e.to_string(),
        }));
    }
    std::mem::forget(part); // it is the video now
    sidecar(out, cfg, f, look, &circle.id, &cols, own, &stats, ahead as f64 / f.fps as f64);
    Ok(stats)
}

/// The song's look beside its video: never half a file after a crash. The video is made by now: a sidecar held open is a
/// warning, not a failure.
fn sidecar(out: &Path, cfg: &Value, f: &Features, look: &Look, circle: &str, cols: &[String], own: Option<&Tuning>, stats: &Stats, lead: f64) {
    let side = out.with_extension("look.json");
    let mut all = Map::new();
    let old: Option<Value> = std::fs::read_to_string(&side).ok().and_then(|s| serde_json::from_str(&s).ok());
    if let Some(measures) = old.as_ref().and_then(|o| o.get("measures")) {
        all.insert("measures".into(), measures.clone()); // the song's raw mood measures (dev replan-looks) survive a re-render
    }
    let new = json!({
        "main": look.main, "drop": look.drop, "circle": circle, "palette": look.palette, "colors": cols, "own_colors": own.map(Tuning::json),
        "seed": look.seed, "mood": look.mood.map(|(e, b)| [e, b]), "drops": f.drops.iter().map(|d| [d.0, d.1]).collect::<Vec<_>>(),
        "duration": f.duration, "quality": cfg["video"]["quality"], "encoder": stats.encoder, "flash": stats.flash, "flash_red": stats.flash_red,
        "flash_over_s": stats.flash_over_s,
    });
    if let Value::Object(new) = new {
        all.extend(new);
    }
    all.remove("lead_in");
    if lead > 0.0 {
        all.insert("lead_in".into(), json!(py::round_to(lead, 3))); // the picture that comes before the song: its times are the song's
    }
    if let Err(e) = config::write_atomic(&side, py::dumps(&Value::Object(all), None, true).as_bytes()) {
        eprintln!("warning: {} was not written ({e}); looks.json still keeps the look", side.file_name().unwrap_or_default().to_string_lossy());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::process::Command;
    use waveform_core::analysis::{SR, synth_song};

    /// 16 s of the synthetic song (a kick every 0.5 s from 1.0 s) in a folder of its own, and a small, quick quality.
    fn setup(name: &str, w: usize, h: usize) -> (PathBuf, PathBuf, PathBuf, Value) {
        let dir = std::env::temp_dir().join(format!("waveform-pipeline-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let song = dir.join("Song.wav");
        waveform_media::write_wav(&song, &synth_song()[..16 * 2 * SR]).unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut cfg = config::load(&root, None, false).unwrap();
        cfg["quality"]["test"] = json!({"width": w, "height": h, "fps": 30, "samples": 1, "gpu_qp": 18});
        cfg["video"]["quality"] = json!("test");
        cfg["title"]["show"] = json!("off");
        cfg["timing"]["drops"] = json!(false);
        (root, dir, song, cfg)
    }

    /// The song's analysis, not kept in this folder's cache.
    fn heard(dir: &Path, song: &Path, cfg: &Value) -> Features {
        cache::features_with(dir, song, 30, cfg).unwrap()
    }

    fn look(main: &str, palette: &str) -> Look {
        Look { main: main.into(), drop: None, palette: palette.into(), seed: 0.5, circle: None, mood: None }
    }

    /// The names on the title card: the song's own tags, its file's name, or what Settings say.
    #[test]
    fn a_title_card_has_the_songs_own_names() {
        let names = |cfg: &Value, title: Option<&str>, artist: Option<&str>| card_names(cfg, Path::new("C:/songs/01 Intro.flac"), title, artist);
        let cfg = json!({"title": {"artist": ""}});
        let is = |t: &str, a: &str| (t.to_owned(), a.to_owned());
        assert_eq!(names(&cfg, Some("Intro "), Some("Night Drive")), is("Intro", "Night Drive"));
        assert_eq!(names(&cfg, None, Some(" ")), is("01 Intro", ""));
        assert_eq!(names(&json!({"title": {"artist": "Mine"}}), Some("Intro"), Some("Night Drive")), is("Intro", "Mine"));
        assert_eq!(names(&json!({"title": {"artist": "", "tags": false}}), Some("Intro"), Some("Night Drive")), is("01 Intro", ""));
    }

    /// The _sync scene is white in proportion to u_kick: in the encoded file, every kick's frame is the brightest near it.
    #[test]
    #[ignore = "needs a graphics card and ffmpeg"]
    fn a_kick_is_on_its_own_frame_in_the_video() {
        let (root, dir, song, cfg) = setup("sync", 320, 180);
        let out = dir.join("sync.mp4");
        let f = heard(&dir, &song, &cfg);
        let stats = render_song(&root, &song, &out, &cfg, &f, &look("_sync", "mono"), &mut |_, _| Duration::ZERO).unwrap();
        assert!(stats.encoder.starts_with("CPU") && stats.encoder_note.is_none());
        let args = ["-vf", "scale=16:9", "-pix_fmt", "gray", "-f", "rawvideo", "-"];
        let raw = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(&out).args(args).output().unwrap().stdout;
        let light: Vec<u32> = raw.chunks_exact(16 * 9).map(|f| f.iter().map(|v| u32::from(*v)).sum()).collect();
        for k in 10..28 {
            let j = k * 15; // the kick at k / 2 seconds
            let peak = (j - 5..j + 6).rev().max_by_key(|i| light[*i]).unwrap();
            assert!(peak.abs_diff(j) <= 1, "the flash for the kick at {} s is on frame {peak}, expected {j}", k as f64 / 2.0);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A look with a "lead_in" is on screen before the song: as long as it asks for until the first sound, and picture and sound of the file begin
    /// together (the owner, of Revolution: "music should only start when needle touches").
    #[test]
    #[ignore = "needs a graphics card and ffmpeg"]
    fn a_look_may_begin_before_its_song() {
        let (root, dir, song, cfg) = setup("start", 320, 180);
        let quiet = (0.3 * SR as f64) as usize * 2; // 0.3 s of silence, then the loud part
        waveform_media::write_wav(&song, &[vec![0.0; quiet], synth_song()[20 * 2 * SR..26 * 2 * SR].to_vec()].concat()).unwrap();
        let (f, out) = (heard(&dir, &song, &cfg), dir.join("start.mp4"));
        assert!((f.begins() - 0.3).abs() < 0.02, "the first sound: {}", f.begins());
        let mut told = (0, 0);
        render_song(&root, &song, &out, &cfg, &f, &look("_start", "mono"), &mut |done, all| {
            told = (done, all);
            Duration::ZERO
        })
        .unwrap();
        let ahead = ((1.0 - f.begins()) * 30.0).ceil() as usize;
        assert_eq!(told, (f.n + ahead, f.n + ahead));
        let args = ["-vf", "scale=16:9", "-pix_fmt", "gray", "-f", "rawvideo", "-"];
        let raw = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(&out).args(args).output().unwrap().stdout;
        let white = raw.chunks_exact(16 * 9).position(|f| f.iter().map(|v| u32::from(*v)).sum::<u32>() > 16 * 9 * 128).unwrap() as f64 / 30.0;
        let pcm = waveform_media::decode(&out.to_string_lossy()).unwrap();
        let sound = pcm.iter().position(|v| v.abs() > 0.02).unwrap() as f64 / 2.0 / SR as f64;
        assert!(
            (raw.len() / (16 * 9)).abs_diff(f.n + ahead) <= 1 && (white - sound).abs() < 0.05 && (sound - 1.0).abs() < 0.08,
            "picture {white:.3} s, sound {sound:.3} s"
        );
        let side: Value = serde_json::from_str(&std::fs::read_to_string(out.with_extension("look.json")).unwrap()).unwrap();
        assert_eq!(side["lead_in"], json!(py::round_to(ahead as f64 / 30.0, 3)));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The frames the card hands over are those ffmpeg made of the RGB, to a step or two of 255 a pixel: every frame, in order, and the small
    /// copy the flash check measures to the bit.
    #[test]
    #[ignore = "needs a graphics card and ffmpeg"]
    fn the_cards_frames_are_ffmpegs() {
        let (root, dir, song, cfg) = setup("nv12", 640, 360);
        let f = heard(&dir, &song, &cfg);
        let (w, h) = (640, 360);
        for (id, palette) in [("emblem", "nebula"), ("aurora", "aurora"), ("default_v4", "ember")] {
            let mut eng = Engine::new(&root, w, h, 2).unwrap();
            let (mut a, mut ring) = (eng.load(id).unwrap(), eng.load("circle_none").unwrap());
            let pal: Vec<[f32; 3]> =
                scenes::palette_hex(&root).unwrap().iter().find(|p| p.0 == palette).unwrap().1.iter().map(|h| colors::hex_to_linear(h)).collect();
            let shot = Shot { mix: 0.0, pal: &pal, seed: 0.5, fade: 1.0, overlay: 0.0 };
            let (mut rgb, mut got) = (Vec::new(), Vec::new());
            for i in 100..108 {
                rgb.push(eng.frame(&f, i, &mut a, None, Some(&mut ring), &shot));
            }
            let mut hand = Handover::new(&eng, (W, H)).unwrap();
            for i in 100..108 {
                eng.draw_frame(&f, i, &mut a, None, Some(&mut ring), &shot);
                got.extend(hand.send(&eng, vec![9; 3]).unwrap());
            }
            while let Some(frame) = hand.collect(Vec::new()).unwrap() {
                got.push(frame);
            }
            assert_eq!(got.len(), rgb.len());
            let raw = dir.join("frames.rgb");
            std::fs::write(&raw, rgb.concat()).unwrap();
            let as_ffmpeg = Command::new("ffmpeg")
                .args(["-v", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "640x360", "-i"])
                .arg(&raw)
                .args(["-vf", "scale=out_color_matrix=bt709:out_range=tv:flags=accurate_rnd+full_chroma_int,format=nv12", "-f", "rawvideo", "-"])
                .output()
                .unwrap()
                .stdout;
            for (k, (frame, want)) in got.iter().zip(as_ffmpeg.chunks_exact(w * h * 3 / 2)).enumerate() {
                assert_eq!(frame.thumb, thumb(&rgb[k], w, h), "{id}: frame {k}'s small copy");
                let off: Vec<u8> = frame.nv12.iter().zip(want).map(|(a, b)| a.abs_diff(*b)).collect();
                let (most, mean) = (*off.iter().max().unwrap(), off.iter().map(|v| f64::from(*v)).sum::<f64>() / off.len() as f64);
                if k == 0 {
                    eprintln!("{id}: at most {most} of 255 off, {mean:.4} on average");
                }
                assert!(frame.nv12.len() == want.len() && most <= 2 && mean < 0.05, "{id}: frame {k} is up to {most} off, {mean:.3} on average");
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The check that a card's video shows what was rendered passes the video it was made from and refuses its negative; a card's
    /// encoder that will not start leaves a video made on the CPU, and a note saying why.
    #[test]
    #[ignore = "needs a graphics card and ffmpeg"]
    fn a_card_that_fails_leaves_the_song_to_the_cpu() {
        let (root, dir, song, cfg) = setup("card", 640, 360);
        let (out, f) = (dir.join("again.mp4"), heard(&dir, &song, &cfg));
        let broken = Gpu { maker: "Test", codec: "h264_amf", args: &["-rc", "no_such_mode"] };
        let stats = render_with(&root, &song, &out, &cfg, &f, &look("aurora", "static"), &mut |_, _| Duration::ZERO, Some(&broken)).unwrap();
        assert_eq!(stats.encoder, encode::describe(None, 16, 18));
        assert!(stats.encoder_note.is_some_and(|n| n.contains("CPU")) && out.is_file() && !out.with_extension("part.mp4").exists());

        let decoded = |video: &Path| -> Vec<[f32; CELLS]> {
            let args = ["-vf", "scale=in_color_matrix=bt709:in_range=tv:flags=accurate_rnd+full_chroma_int,format=rgb24", "-f", "rawvideo", "-"];
            let raw = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(video).args(args).output().unwrap().stdout;
            raw.chunks_exact(640 * 360 * 3).map(|f| luminance_cells(&thumb(f, 640, 360))).collect()
        };
        let lum = decoded(&out);
        assert!(lum.len().abs_diff(f.n) <= 1 && differs(&out, &lum, 30, 640, 360).is_none());
        let negative = dir.join("negative.mp4");
        assert!(Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(&out).args(["-vf", "negate", "-an"]).arg(&negative).status().unwrap().success());
        assert!(differs(&negative, &lum, 30, 640, 360).is_some(), "a negative passed the check");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
