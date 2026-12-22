//! Rendering a list of songs: the same thing whether it was asked for step by step (make), on the command line, or by the app
//! (api render), which hears one event per thing that happens. A front end only has to fill in a Job and hand it to run().

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use waveform_core::analysis::project::Features;
use waveform_core::looks::{self, Look, Picker};
use waveform_core::random::Random;
use waveform_core::{config, mood, py, scenes};
use waveform_gpu::Engine;
use waveform_image::cover;
use waveform_media::encode;

use crate::pipeline::{prepare, render_song, title_of};
use crate::stage::load_cover;
use crate::{guarded, speech, win};

/// MiB of video per second of music at 2560x1440 60 fps (measured 3 to 4.5).
pub const MB_PER_S: f64 = 4.5;

/// The songs there are, where their videos go, and which have one.
pub struct World {
    pub songs_dir: Option<PathBuf>,
    pub out_dir: PathBuf,
    pub songs: Vec<PathBuf>,
    /// the songs that have a video: every one of it, the song's own first (config::made)
    pub done: HashMap<PathBuf, Vec<PathBuf>>,
}

pub fn is_song(p: &Path) -> bool {
    p.is_file() && p.extension().is_some_and(|x| config::EXTS.contains(&x.to_string_lossy().to_lowercase().as_str()))
}

fn name_of(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

impl World {
    /// Light on purpose: the quick commands (audio, drops) find their song through it.
    pub fn of(root: &Path, cfg: &Value) -> World {
        // songs_dir "" is no folder at all (the app's Clear): only the songs added from elsewhere are listed.
        let songs_dir = cfg["songs_dir"].as_str().filter(|d| !d.is_empty()).map(PathBuf::from);
        let out_dir = root.join(cfg["output_dir"].as_str().unwrap_or("output"));
        let listed = songs_dir.as_ref().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|e| e.path());
        let mut songs = config::one_a_title(listed.filter(|p| is_song(p)));
        // Songs added from anywhere (dropped on the app), only read like the folder's. A title the folder has already stays
        // the folder's; a file in the videos folder is left out (its video would be written over it).
        let have: Vec<String> = songs.iter().map(|s| title_of(s).to_lowercase()).collect();
        let added = cfg["added_songs"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|name| PathBuf::from(config::expand(name)));
        songs.extend(config::one_a_title(added.filter(|p| is_song(p) && !have.contains(&title_of(p).to_lowercase()) && !config::inside(p, &out_dir))));
        songs.sort_by_key(|p| name_of(p).to_lowercase());
        let done = config::made(root, &out_dir, &songs);
        World { songs_dir, out_dir, songs, done }
    }

    /// Some songs come from elsewhere (added_songs), or no folder is set at all: then a songs folder that does not exist, or
    /// none, is no problem.
    pub fn has_added(&self) -> bool {
        self.songs_dir.as_ref().is_none_or(|d| self.songs.iter().any(|s| s.parent() != Some(d.as_path())))
    }
}

/// Everything that would otherwise fail later, in plain words. elsewhere: there are songs added from other folders (the app),
/// so a songs folder that does not exist is no problem.
pub fn preflight(root: &Path, cfg: &Value, songs_dir: Option<&Path>, quality: &str, elsewhere: bool) -> Result<Vec<String>, String> {
    let mut bad = Vec::new();
    for tool in ["ffmpeg", "ffprobe"] {
        if win::which(tool).is_none() {
            bad.push(format!("{tool} was not found. Install ffmpeg (for example: winget install Gyan.FFmpeg), then open a new window."));
        }
    }
    match songs_dir {
        None if !elsewhere => bad.push("No songs folder is set. Set songs_dir in config.toml, or add songs in the app.".into()), // no folder: only songs added in the app
        Some(d) if !d.is_dir() => {
            if !elsewhere {
                bad.push(format!("The songs folder does not exist: {}\n   Set songs_dir in config.toml.", d.display()));
            }
        }
        // a video named like its song would replace it
        Some(d) if config::inside(&root.join(cfg["output_dir"].as_str().unwrap_or("output")), d) => {
            bad.push("The videos folder is the songs folder or inside it, and the songs folder is only read. Choose another videos folder (output_dir).".into())
        }
        _ => {}
    }
    // every song's look: never rendered over blind
    let book = root.join("looks.json");
    if book.is_file() {
        let read = std::fs::read_to_string(&book).map_err(|e| e.to_string());
        let held = read.and_then(|s| serde_json::from_str::<Value>(&s).map_err(|e| e.to_string()));
        if let Err(e) = held.and_then(|v| if v.is_object() { Ok(()) } else { Err("it is not a table of looks".into()) }) {
            bad.push(format!("{} could not be read ({e}). It holds every song's look: fix it, or close what holds it.", book.display()));
        }
    }
    let presets = cfg["quality"].as_object().ok_or("config.toml has no [quality]")?;
    if !presets.contains_key(quality) {
        bad.push(format!("Unknown quality \"{quality}\". Choose one of: {}.", presets.keys().cloned().collect::<Vec<_>>().join(", ")));
    }
    let man = scenes::manifest(root)?;
    let palettes = scenes::palette_names(root)?;
    let texts = |v: &Value| -> Vec<String> {
        let list = v.as_array().into_iter().flatten().map(py::show);
        list.chain(v.as_object().into_iter().flatten().map(|(_, v)| py::show(v))).collect()
    };
    let look = &cfg["look"];
    let mut unknown: Vec<String> = texts(&look["scenes"]).into_iter().filter(|s| man.get(s).is_none()).collect();
    unknown.extend(texts(&look["palettes"]).into_iter().filter(|p| !palettes.contains(p)));
    unknown.extend(texts(&look["pin"]).into_iter().filter(|s| man.get(s).is_none()));
    bad.extend(man.0.iter().filter_map(|m| scenes::disc_spec(root, m).err()).map(|e| format!("Scene meta: {e}")));
    if !unknown.is_empty() {
        bad.push(format!("config.toml [look] names scenes or palettes that do not exist: {}", unknown.join(", ")));
    }
    let one_of = |key: &str, otherwise: &str| look[key].as_str().unwrap_or(otherwise).to_owned();
    let (emblem, source) = (one_of("emblem_colors", "cover"), one_of("palette_source", ""));
    if !["cover", "emblem"].contains(&emblem.as_str()) {
        bad.push(format!("config.toml [look] emblem_colors must be \"cover\" or \"emblem\", not \"{emblem}\""));
    }
    if !["cover", "random"].contains(&source.as_str()) {
        bad.push(format!("config.toml [look] palette_source must be \"cover\" or \"random\", not \"{source}\""));
    }
    if let Err(e) = Engine::new(root, 64, 36, 1) {
        bad.push(format!(
            "Could not start OpenGL 3.3 on the graphics card. This happens over Remote Desktop or with a missing graphics driver.\n   Details: {e}"
        ));
    }
    Ok(bad)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Redo {
    Skip,
    /// again, with a new look
    New,
    /// again, as they are
    Keep,
}

/// What one run renders.
pub struct Job {
    pub songs: Vec<PathBuf>,
    /// a visual asked for, by scene id; None: each song gets the one that fits it
    pub look: Option<String>,
    /// songs that already have a video
    pub redo: Redo,
    /// a key of config.toml [quality]
    pub quality: String,
    /// the variation of the look asked for, 0..1 (the app: the one its picture shows); None: each song draws one
    pub seed: Option<f64>,
    /// the mood scale the picture of a look asked for was made on (the app); None: the one in force
    pub scale: Option<mood::Scale>,
}

pub fn fmt(seconds: f64) -> String {
    let s = seconds.round_ties_even() as u64;
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

fn gb(b: f64) -> String {
    format!("{:.1} GB", b / f64::from(1u32 << 30))
}

pub fn describe(look: &Look) -> String {
    let drop = look.drop.as_ref().map(|d| format!(" -> {d} on drops")).unwrap_or_default();
    let circle = look.circle.as_ref().map(|c| format!(" + ring {}", c.strip_prefix("circle_").unwrap_or(c))).unwrap_or_default();
    let palette = match look.palette.as_str() {
        "cover" => "colors from the cover".to_owned(),
        "emblem" => "the channel's own colors".to_owned(),
        p => format!("palette {p}"),
    };
    let mood = look.mood.map(|(e, b)| format!(" | song energy {e:.2}, brightness {b:.2}")).unwrap_or_default();
    format!("{}{drop}{circle} | {palette} | seed {:.4}{mood}", look.main, look.seed)
}

/// The look a video's sidecar says it was made with.
pub fn side_look(video: &Path) -> Option<Look> {
    let side = std::fs::read_to_string(video.with_extension("look.json")).ok()?;
    Look::read(&serde_json::from_str::<Value>(&side).ok()?)
}

/// The look a finished video was made with: its sidecar, or, when that is gone, what looks.json remembers for the song.
pub fn saved_look(root: &Path, video: &Path) -> Option<Look> {
    side_look(video).or_else(|| looks::recall(&root.join("looks.json"), &title_of(video)))
}

/// Where a song's new video goes: its own name, or, when a video is there already, that name with the new look's appended,
/// "Song (Opal).mp4", then "Song (Opal 2).mp4": making a song again never writes over a video (the owner, 2026-12-11). The video under
/// the song's own name stays the song's: its look is the one the app shows.
fn video_name(root: &Path, base: &Path, look: &Look) -> Result<PathBuf, String> {
    if !base.exists() {
        return Ok(base.to_owned());
    }
    let man = scenes::manifest(root)?;
    let title = man.get(&look.main).map(|m| m.str("title")).filter(|t| !t.is_empty()).unwrap_or(&look.main);
    let name = config::file_name_of(title);
    let stem = title_of(base);
    let free =
        (1..10000).map(|n| base.with_file_name(format!("{stem} ({name}{}).mp4", if n == 1 { String::new() } else { format!(" {n}") }))).find(|p| !p.exists());
    free.ok_or_else(|| format!("no free name for another video of {stem}"))
}

/// Says (done, total) of a song's frames at most four times a second: frames a second and the seconds left. The clock starts
/// after the engine is set up and frame 1, and stands while the render is held (hold: how long it was, between two frames).
fn progress(hold: impl Fn() -> Duration, mut say: impl FnMut(usize, usize, f64, f64)) -> impl FnMut(usize, usize) -> Duration {
    let (mut t0, mut last) = (Instant::now(), Instant::now());
    move |done, total| {
        let now = Instant::now();
        if done == 1 {
            (t0, last) = (now, now);
        } else if done == total || now - last >= Duration::from_millis(250) {
            last = now;
            let fps = (done - 1) as f64 / (now - t0).as_secs_f64().max(1e-6);
            say(done, total, fps, (total - done) as f64 / fps.max(1e-6));
        }
        let held = hold();
        (t0, last) = (t0 + held, last + held);
        held
    }
}

/// A front end that drives a render: it hears one event per thing that happens (docs/UI_PLAN.md is the contract), and may hold it.
pub struct Front<'a> {
    pub hear: &'a dyn Fn(Value),
    /// asked between two frames: waits while the render is paused, and says how long it was
    pub hold: &'a dyn Fn() -> Duration,
}

/// Render a job. confirm: show what is about to happen and wait for Enter (the simple runner). front: given one, nothing is said on
/// the console: it hears it instead.
pub fn run(root: &Path, job: &Job, cfg: &mut Value, world: &World, confirm: bool, front: Option<&Front>) -> Result<i32, String> {
    let emit = front.map(|f| f.hear);
    let tell = |e: Value| {
        if let Some(emit) = emit {
            emit(e);
        }
    };
    macro_rules! say {
        ($($t:tt)*) => { if emit.is_none() { println!($($t)*) } };
    }
    cfg["video"]["quality"] = json!(job.quality);
    let cfg = &*cfg;
    let q = &cfg["quality"][&job.quality];
    let book = root.join("looks.json");
    let known = |s: &PathBuf| world.done.contains_key(s) || looks::recall(&book, &title_of(s)).is_some(); // has a look to keep, even if its video is gone
    let known: Vec<bool> = job.songs.iter().map(known).collect();
    let todo: Vec<(&PathBuf, bool)> = job.songs.iter().zip(known).filter(|(s, _)| job.redo != Redo::Skip || !world.done.contains_key(*s)).collect();
    let skipped = job.songs.len() - todo.len();
    if todo.is_empty() {
        say!("\nNothing to render.{}", if skipped > 0 { format!(" {skipped} already done.") } else { String::new() });
        tell(json!({"event": "end", "rendered": 0, "skipped": skipped, "failed": 0, "checks": 0, "seconds": 0.0}));
        return Ok(0);
    }
    let out_dir = &world.out_dir;
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let num = |k: &str| q[k].as_f64().unwrap_or(1.0);
    let mut scale = (num("width") * num("height") * num("fps") / (2560.0 * 1440.0 * 60.0)).powf(0.6); // bitrate grows slower than pixels
    if cfg["video"]["encoder"] == "gpu" {
        scale *= num("gpu_size"); // the graphics card's videos are bigger at the same quality
    }
    let need = todo.iter().map(|(s, _)| encode::duration(&s.to_string_lossy())).sum::<f64>() * MB_PER_S * f64::from(1 << 20) * scale;
    let free = win::free_bytes(out_dir);
    let what = match &job.look {
        None if job.redo == Redo::Keep => "their saved looks".to_owned(),
        None => "random look".to_owned(),
        Some(l) if l == looks::default_look(cfg) => "the channel look".to_owned(),
        Some(l) => format!("look {l}"),
    };
    let anchor: PathBuf = out_dir.components().take(2).collect();
    say!("\n{} to render, {what}, {} quality: about {} needed, {} free on {}", todo.len(), job.quality, gb(need), gb(free as f64), anchor.display());
    let titles: Vec<String> = todo.iter().map(|(s, _)| title_of(s)).collect();
    tell(json!({"event": "plan", "songs": titles, "skipped": skipped, "quality": job.quality, "need_bytes": need as u64, "free_bytes": free,
                "output_dir": out_dir.to_string_lossy()}));
    if need > free as f64 {
        say!("Warning: that may not fit. Free some space, choose fewer songs or a lower quality.");
        if confirm && crate::make::ask("Continue anyway? (y/N) ") != "y" {
            return Ok(0);
        }
    } else if confirm && crate::make::ask("Enter = start     q = cancel\n> ") == "q" {
        return Ok(0);
    }

    let state_path = root.join("state.json");
    let (mut rng, mut state) = (Random::from_system(), looks::load_state(&state_path));
    // A song's place on the mood map. A look picked here is picked on the library's newest scale.
    let moods = mood::Book::new(root);
    let place = |f: &Features, song: &Path| -> Result<(f64, f64), String> {
        let m = mood::measure(f, cover::lightness(&load_cover(root, cfg, song)?));
        moods.note(song, &m);
        let scale = if job.look.is_none() { moods.renew(&world.songs) } else { job.scale.clone().unwrap_or_else(|| moods.scale()) };
        Ok(mood::place(&m, &scale))
    };
    let (mut rendered, mut failed, mut checks) = (0, 0, 0);
    let t_all = Instant::now();
    win::awake(true);
    win::catch_ctrl_c();
    for (k, (song, known)) in todo.iter().enumerate().map(|(k, t)| (k + 1, t)) {
        let title = title_of(song);
        say!("\n[{k}/{}] {title}", todo.len());
        tell(json!({"event": "song", "index": k, "of": todo.len(), "title": title}));
        let base = out_dir.join(format!("{title}.mp4"));
        let made = guarded(|| {
            let _ = std::fs::remove_file(base.with_extension("part.mp4")); // what a render that was killed left behind
            let f = prepare(root, song, cfg)?;
            let picker = Picker::new(root, cfg)?;
            // A song keeps its look when asked to, and when its video is simply gone (it is made again as it was)
            let keeps = job.look.is_none() && *known && (job.redo == Redo::Keep || (job.redo == Redo::Skip && !world.done.contains_key(*song)));
            let saved = if keeps { saved_look(root, &base) } else { None };
            let feel = || place(&f, song);
            let look = match &saved {
                None => {
                    if keeps {
                        say!("      no usable saved look: picking a new one");
                    }
                    picker.choose(&title, !f.drops.is_empty(), &mut state, &mut rng, Some(feel()?), job.look.as_deref(), job.seed)?
                }
                Some(saved) => {
                    // same scene and seed, today's settings for the rest
                    let mood = saved.mood.map_or_else(feel, Ok)?;
                    let look = picker.keep(saved, &title, !f.drops.is_empty(), &mut state, &mut rng, Some(mood))?;
                    if look.main != saved.main {
                        say!("      saved scene {} is retired or pinned elsewhere: picked again", saved.main);
                    } else if look.circle != saved.circle {
                        say!("      saved ring {} does not suit {} any more: picked again", saved.circle.as_deref().unwrap_or("None"), look.main);
                    }
                    look
                }
            };
            looks::save_state(&state_path, &state)?;
            let out = video_name(root, &base, &look)?; // a video there already: a new one beside it
            if out != base {
                let _ = std::fs::remove_file(out.with_extension("part.mp4"));
                say!("      {} is there already: this one is {}", name_of(&base), name_of(&out));
            }
            say!("      look: {}", describe(&look));
            tell(json!({"event": "look", "index": k, "title": title, "out": out.to_string_lossy(), "text": describe(&look),
                        "drops": f.drops.iter().map(|d| [d.0, d.1]).collect::<Vec<_>>(), "rings": f.rings, "seconds": f.duration,
                        "look": {"main": look.main, "drop": look.drop, "circle": look.circle, "palette": look.palette, "seed": look.seed,
                                 "mood": look.mood.map(|(e, b)| [e, b])}}));
            // lyrics show on every look
            let note = speech::prepare(root, song, cfg, f.duration, &mut |x| match emit {
                Some(_) => tell(json!({"event": "lyrics", "index": k, "title": title, "frac": py::round_to(x, 3)})),
                None => {
                    print!("\r      timing the lyrics {:3.0}%", x * 100.0);
                    let _ = std::io::stdout().flush();
                }
            });
            if !note.is_empty() {
                say!("\r      {note}");
            }
            let hold = || front.map_or(Duration::ZERO, |f| (f.hold)());
            let mut show = progress(hold, |done, total, fps, eta| match emit {
                Some(_) => {
                    tell(json!({"event": "progress", "index": k, "frame": done, "frames": total, "fps": py::round_to(fps, 1), "eta_s": py::round_to(eta, 1)}))
                }
                None => {
                    let full = 20 * done / total;
                    let (bar, rest) = ("\u{2588}".repeat(full), "\u{2591}".repeat(20 - full));
                    print!("\r      {bar}{rest} {:3}%  {fps:4.0} fps   ETA {}   ", 100 * done / total, fmt(eta)); // the bar
                    let _ = std::io::stdout().flush();
                }
            });
            let stats = render_song(root, song, &out, cfg, &f, &look, &mut show)?;
            if let Err(e) = looks::remember(&book, &look, &title) {
                eprintln!("warning: the look of {title} was not kept in looks.json: {e}"); // the video is made: say so, and warn about the record
            }
            let mb = std::fs::metadata(&out).map_or(0, |m| m.len()) as f64 / f64::from(1 << 20);
            tell(
                json!({"event": "done", "index": k, "title": title, "path": out.to_string_lossy(), "seconds": py::round_to(stats.seconds, 1), "mb": py::round_to(mb, 1),
                        "flash": py::round_to(stats.flash, 2), "flash_red": py::round_to(stats.flash_red, 2), "flash_over_s": py::round_to(stats.flash_over_s, 1), "encoder": stats.encoder,
                        "encoder_note": stats.encoder_note}),
            );
            let shown = out.strip_prefix(root).unwrap_or(&out).display().to_string();
            say!("\r{}\r      done in {} -> {shown} ({mb:.0} MB, {})", " ".repeat(72), fmt(stats.seconds), stats.encoder);
            if let Some(note) = &stats.encoder_note {
                say!("      {note}");
            }
            if stats.flash_over_s > 0.0 {
                checks += 1;
                say!(
                    "      flashing{}: up to {:.1} per second for {:.1} s (limit 3). Make it again with a new look (pick the song again, then r) if you want it calmer.",
                    if stats.flash_red > 3.0 { " red" } else { "" },
                    stats.flash,
                    stats.flash_over_s
                );
            }
            Ok(())
        });
        if win::stopped() {
            say!("\n\nStopped (Ctrl+C). The song in progress was not saved.");
            tell(json!({"event": "stopped"}));
            break;
        }
        match made {
            Ok(()) => rendered += 1,
            Err(e) => {
                failed += 1;
                say!("\n      FAILED: {e}");
                // ffmpeg refusing the song's file: said in plain words (the log keeps it all)
                let why = if e.starts_with("ffmpeg could not read") {
                    format!("ffmpeg could not read {}. Is the file whole and playable?", name_of(song))
                } else {
                    e.clone()
                };
                tell(json!({"event": "failed", "index": k, "title": title, "message": why}));
                let log = std::fs::OpenOptions::new().create(true).append(true).open(out_dir.join("_errors.log"));
                let _ = log.and_then(|mut l| writeln!(l, "{}  {}\n{e}\n", win::now_text(), name_of(song)));
            }
        }
    }
    win::release_ctrl_c();
    win::awake(false);

    let seconds = t_all.elapsed().as_secs_f64();
    let flashing = if checks > 0 { format!(", {checks} to check for flashing") } else { String::new() };
    say!("\nRendered {rendered}, skipped {skipped}, failed {failed}{flashing}. Total time {}.", fmt(seconds));
    if failed > 0 {
        say!("Errors are logged in {}", out_dir.join("_errors.log").display());
    }
    tell(json!({"event": "end", "rendered": rendered, "skipped": skipped, "failed": failed, "checks": checks, "seconds": py::round_to(seconds, 1)}));
    Ok(i32::from(failed > 0))
}
