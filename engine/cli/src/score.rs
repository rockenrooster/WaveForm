//! `waveform-engine score <song>`: a song written down for another program (core::score, docs/SCORE.md).

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use waveform_core::analysis::project::project;
use waveform_core::config::title_of;
use waveform_core::{cache, config, score};

const HELP: &str = "waveform-engine score <title or path> [--fps 60] [--out <file.json>]: the song's drums, drops, parts and curves for another program";

/// Writes `song` down at `fps` (24, 25, 30, 50 or 60) into `out`; what was written, in short. Its drops are those its videos have.
pub fn write(root: &Path, song: &Path, fps: usize, out: &Path) -> Result<Value, String> {
    if ![24, 25, 30, 50, 60].contains(&fps) {
        return Err("\"fps\" must be 24, 25, 30, 50 or 60".into());
    }
    let title = title_of(song);
    let cfg = config::load(root, None, true)?;
    let trim = cfg["timing"]["trim_silence"].as_bool().unwrap_or(true);
    let find = cfg["timing"]["drops"].as_bool().unwrap_or(true);
    let pins = cache::pins_of(&cfg["drops"][&title]).map_err(|e| format!("The drops of \"{title}\" in config.toml: {e}"))?;
    let kept_on_disk = cache::Cache::new(root);
    let heard = kept_on_disk.heard(song, trim)?;
    let part = kept_on_disk.part(song, &heard, pins.as_deref(), find, trim, cache::kept_drops(song, &cfg, pins.as_deref()).as_ref())?;
    let told = score::write(&title, &project(&heard, &part, fps));
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(out, told.to_string()).map_err(|e| format!("{}: {e}", out.display()))?;
    let count = |k: &str| told[k].as_array().map_or(0, Vec::len);
    Ok(json!({"path": out.to_string_lossy(), "title": title, "fps": fps, "frames": told["frames"], "seconds": told["seconds"],
              "drums": count("drums"), "drops": count("drops"), "parts": count("parts")}))
}

pub fn main(root: &Path, args: &[String]) -> Result<(), String> {
    let (mut song, mut fps, mut out) = (None, 60, None);
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        let mut value = || rest.next().ok_or_else(|| format!("{a} what?\n{HELP}"));
        match a.as_str() {
            "--fps" => fps = value()?.parse().map_err(|_| "--fps takes 24, 25, 30, 50 or 60".to_owned())?,
            "--out" => out = Some(PathBuf::from(value()?)),
            _ if a.starts_with("--") || song.is_some() => return Err(HELP.into()),
            _ => song = Some(a.clone()),
        }
    }
    let song = song.ok_or(HELP)?;
    let path = PathBuf::from(&song);
    let path = if path.is_file() { path } else { crate::api::song_path(root, &song.into())? };
    // Never beside the song: the songs' folder is only read.
    let out = out.unwrap_or_else(|| PathBuf::from(format!("{}.score.json", title_of(&path))));
    println!("{}", write(root, &path, fps, &out)?);
    Ok(())
}
