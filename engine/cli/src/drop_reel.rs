//! waveform-engine dev drop-reel ["Song,Song"]: a few seconds round every drop of every song, one after another: the quickest way
//! to check by ear that each drop's ring, flash and camera hit land on the drop itself. It renders with each song's saved look,
//! small and fast, into previews\review\drop_check_1.mp4, _2, ...
//!
//! On every clip: the song's title, the drop's time and what it is (a main drop with its ring, or a soft drop that only
//! flashes), and a big running clock of the song's own time in tenths of a second, which turns yellow at the frame the drop is
//! set to. A drop that is in the wrong place: read the clock where it should be, and put that time in config.toml [drops], or
//! in the app's Drops editor.
//!
//! It also writes previews\review\drop_check.md: every clip as one line to fill in (leave a line that is right as it is). Each
//! drop is shown from 3.5 s before to 2.5 s after. A song's clips stay in one part, and a part stays near 20 MB.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;
use waveform_core::config;
use waveform_gpu::Shot;
use waveform_image::pil::Img;
use waveform_media::encode::{Encoder, Frames, Job};

use crate::pipeline::title_of;
use crate::preview::write;
use crate::stage::{Ask, Song, Stage, load_song};

const W: usize = 960;
const H: usize = 540;
/// bytes of the pieces of one part; joined they are under half of it
const LIMIT: u64 = 40_000_000;

/// Seconds as the clock on the clips shows them: m:ss.t, cut like a player's clock, not rounded.
fn stamp(t: f64) -> String {
    let d = (t * 10.0 + 1e-6) as i64;
    format!("{}:{:02}.{}", d / 600, d / 10 % 60, d % 10)
}

struct Clip {
    file: PathBuf,
    song: String,
    /// its number among the song's drops, from 1
    k: usize,
    at: f64,
    main: bool,
}

/// The clip's overlay at song time `now`: the title line, and the running clock (yellow once the drop has hit).
fn card(line: &str, now: f64, hit: bool) -> Result<Img, String> {
    let of = |share: f64, all: usize| (all as f64 * share).round_ties_even();
    let mut img = Img::new(W, H, 4, &[0; 4]);
    write(&mut img, line, of(0.02, W) as i64, of(0.03, H) as i64, of(0.045, H) as usize, of(0.004, H) as i64, [255, 255, 255])?;
    let ink = if hit { [255, 225, 60] } else { [255, 255, 255] };
    write(&mut img, &stamp(now), of(0.02, W) as i64, of(0.85, H) as i64, of(0.11, H) as usize, of(0.008, H) as i64, ink)?;
    Ok(img)
}

/// A clip round each drop of one song, in its saved look.
fn clips(root: &Path, cfg: &Value, song: &mut Song, tmp: &Path, out: &mut Vec<Clip>) -> Result<(), String> {
    let side = root.join(cfg["output_dir"].as_str().unwrap_or("output")).join(format!("{}.look.json", song.name()));
    let look: Value = std::fs::read_to_string(side).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let ring = look["circle"].as_str().unwrap_or("circle_none").trim_start_matches("circle_").to_owned();
    let ask = Ask { ring, seed: look["seed"].as_f64().unwrap_or(0.37), ..Ask::default() };
    let mut stage = Stage::new(root, W, H, 2)?;
    let world = stage.scene(look["main"].as_str().unwrap_or("eclipse"))?;
    let mut world = world.borrow_mut();
    stage.dress(cfg, song, &ask, &world, None)?;
    let (pal, circle) = (stage.pal(song, &world.meta, &ask)?, stage.ring(&world, &ask)?);
    let mut circle = circle.as_ref().map(|c| c.borrow_mut());
    let (f, name) = (&song.f, song.name());
    for (k, &(first, _, main)) in f.events.iter().enumerate() {
        // each drop on its own frame, as the video has it
        let fps = f.fps as f64;
        let (from, to) = (first.saturating_sub((3.5 * fps) as usize), f.n.min(first + (2.5 * fps) as usize));
        let (at, kind) = (first as f64 / fps, if main { "MAIN drop: ring" } else { "soft drop: flash, no ring" });
        let line = format!("{name}   {}   {kind}", stamp(at));
        let file = tmp.join(format!("{:03}.mp4", out.len()));
        let mut enc = Encoder::open(&Job {
            out: &file.to_string_lossy(),
            w: W,
            h: H,
            fps: f.fps,
            frames: Frames::Rgb,
            audio: &song.path.to_string_lossy(),
            duration: (to - from) as f64 / fps,
            start: from as f64 / fps,
            lead: 0.0,
            crf: 27,
            preset: "veryfast",
            gpu: None,
            title: "",
            artist: "",
            qp: 0,
        })?;
        let mut shown = None;
        for i in from..to {
            let state = (stamp(i as f64 / fps), i >= first); // the clock moves on a tenth; yellow from the drop's own frame
            if shown.as_ref() != Some(&state) {
                stage.eng.set_overlay(&card(&line, i as f64 / fps, state.1)?)?;
                shown = Some(state);
            }
            let fade = ((i - from + 1) as f64 / (0.2 * fps)).min((to - i) as f64 / (0.2 * fps)).min(1.0);
            let shot = Shot { mix: 0.0, pal: &pal, seed: ask.seed, fade, overlay: 0.9 };
            enc.write(&stage.eng.frame(f, i, &mut world, None, circle.as_deref_mut(), &shot)).map_err(|e| format!("ffmpeg stopped: {e}"))?;
        }
        enc.finish().map_err(|e| e.to_string())?;
        println!("{name}: {at:.2} s  {kind}");
        out.push(Clip { file, song: name.clone(), k: k + 1, at, main });
    }
    if f.events.is_empty() {
        println!("{name}: no drop found");
    }
    Ok(())
}

/// Join clips with the concat FILTER: every piece is decoded with its own decoder and resampled to one rate. (The concat
/// demuxer decoded every piece with the first piece's settings, and the songs are 44.1 or 48 kHz: a 44.1 kHz song after a 48 kHz
/// one played 9 % fast and its drops sounded early.)
fn join(clips: &[&Clip], out: &Path) -> Result<(), String> {
    let mut graph: String = (0..clips.len()).map(|k| format!("[{k}:v][{k}:a]")).collect();
    graph += &format!("concat=n={}:v=1:a=1[v][a];[a]aresample=48000[ar]", clips.len());
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-v", "error", "-y"]);
    for c in clips {
        cmd.arg("-i").arg(&c.file);
    }
    cmd.args(["-filter_complex", &graph, "-map", "[v]", "-map", "[ar]", "-c:v", "libx264", "-preset", "fast", "-crf", "27", "-pix_fmt", "yuv420p"]);
    let made = cmd.args(["-c:a", "aac", "-b:a", "128k", "-movflags", "+faststart"]).arg(out).status();
    if made.map_err(|e| e.to_string())?.success() { Ok(()) } else { Err(format!("{} was not written", out.display())) }
}

pub fn main(root: &Path, only: Option<&str>) -> Result<(), String> {
    let cfg = config::load(root, None, true)?;
    let mut songs = config::songs_in(Path::new(cfg["songs_dir"].as_str().unwrap_or("")));
    if let Some(only) = only {
        let want: Vec<String> = only.split(',').map(|s| s.trim().to_lowercase()).collect();
        songs.retain(|s| want.contains(&title_of(s).to_lowercase()));
    }
    let dst = root.join("previews").join("review");
    let tmp = std::env::temp_dir().join(format!("waveform-drop-reel-{}", std::process::id()));
    for dir in [&dst, &tmp] {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let mut all = Vec::new();
    let done = songs.iter().try_for_each(|s| clips(root, &cfg, &mut load_song(root, &cfg, s, 60)?, &tmp, &mut all));

    // a song's clips stay together in one part
    let mut parts: Vec<Vec<&Clip>> = Vec::new();
    let mut size = 0;
    for mine in all.chunk_by(|a, b| a.song == b.song) {
        let bytes: u64 = mine.iter().filter_map(|c| std::fs::metadata(&c.file).ok()).map(|m| m.len()).sum();
        if parts.is_empty() || size + bytes > LIMIT {
            parts.push(Vec::new());
            size = 0;
        }
        parts.last_mut().unwrap().extend(mine);
        size += bytes;
    }
    let joined = done.and_then(|()| {
        for (n, part) in parts.iter().enumerate() {
            let out = dst.join(format!("drop_check_{}.mp4", n + 1));
            join(part, &out)?;
            let mb = std::fs::metadata(&out).map_or(0, |m| m.len()) as f64 / 1e6;
            println!("{}  {mb:.1} MB  ({} .. {})", out.display(), part[0].song, part[part.len() - 1].song);
        }
        Ok(())
    });
    let _ = std::fs::remove_dir_all(&tmp);
    joined?;

    // the sheet to fill in: one line per clip, in the order they play
    let mut sheet = "# Drop check\n\nLeave a line as it is when the drop is right. Otherwise write after the arrow, any of:\n\n\
                     - the right time, read off the big clock (like `1:05.8`)\n\
                     - `ring` or `no ring`, when the timing is right and only that is wrong\n\
                     - `not a drop`, to remove it\n\n\
                     A drop that is not shown at all goes on the song's `missing:` line, with `ring` or `no ring` (like `1:42.4 ring`).\n"
        .to_owned();
    for (n, part) in parts.iter().enumerate() {
        for c in part {
            if c.k == 1 {
                sheet += if sheet.contains("\n## ") { "- missing: \n" } else { "" };
                sheet += &format!("\n## {}  (part {})\n", c.song, n + 1);
            }
            sheet += &format!("- {} {} -> \n", stamp(c.at), if c.main { "ring" } else { "no ring" });
        }
    }
    sheet += if all.is_empty() { "" } else { "- missing: \n" };
    let path = dst.join(if only.is_none() { "drop_check.md" } else { "drop_check_some.md" });
    std::fs::write(&path, sheet).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("{}", path.display());
    Ok(())
}
