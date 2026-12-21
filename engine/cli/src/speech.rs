//! The speech model that times lyrics (stviz/timing.py's half with files and processes): what of it is here, its download, and
//! waveform-speech.exe, which listens. The model and that program are downloaded once, on request, to
//! %LOCALAPPDATA%\WaveForm\speech: pinned files, each checked against its SHA-256 before it is used. They are not in the
//! installer: 1.7 GB that only songs with lyrics need.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use waveform_core::lyrics::{path_for, read_text_any};
use waveform_core::timing::{self, Ear, Span};

use crate::http;
use crate::pipeline::title_of;

/// Whisper large-v3 turbo, converted for CTranslate2. Pinned to one commit.
const MODEL: &str = "large-v3-turbo";
const MODEL_FROM: &str = "https://huggingface.co/mobiuslabsgmbh/faster-whisper-large-v3-turbo/resolve/0a363e9161cbc7ed1431c9597a8ceaf0c4f78fcf";
/// file name, size in bytes, SHA-256
const MODEL_FILES: [(&str, u64, &str); 5] = [
    ("config.json", 2263, "b0253ea6c0d3bea6b1e19e91a02acfd3b53f4467362efcb5a3e6b16c9b3a9b7e"),
    ("preprocessor_config.json", 340, "7ccc62c6f2765af1f3b46c00c9b5894426835a05021c8b9c01eecb6dfb542711"),
    ("tokenizer.json", 2710337, "297b13372ac43916285644fb9687add3cc62ee2a1adb60da3dc25cc94c1871fd"),
    ("vocabulary.json", 1068114, "c69260f2ab26d659b7c398f9a2b2b48ed0df16c3b47d7326782fd9cba71690c1"),
    ("model.bin", 1617884929, "e76620f83d5f5b69efd3d87e3dc180c1bd21df9fbebacfd4335e5e1efcc018da"),
];

/// waveform-speech.exe as it is published (a release of its own, tag speech-v1).
const HELPER_URL: &str = "https://github.com/rockenrooster/WaveForm/releases/download/speech-v1/waveform-speech.exe";
const HELPER: (&str, u64, &str) = ("waveform-speech-v1.exe", 0, "");

fn folder() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_default();
    base.join("WaveForm").join("speech")
}

fn model_dir() -> PathBuf {
    folder().join(MODEL)
}

fn whole(path: &Path, size: u64) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() == size)
}

/// The program that listens: beside this one (a developer's build), or the downloaded one.
fn helper() -> Option<PathBuf> {
    let beside = std::env::current_exe().ok()?.with_file_name("waveform-speech.exe");
    let fetched = folder().join(HELPER.0);
    [beside].into_iter().find(|p| p.is_file()).or_else(|| (HELPER.1 > 0 && whole(&fetched, HELPER.1)).then_some(fetched))
}

/// The model and its program are here: lyrics can be timed.
pub fn ready() -> bool {
    MODEL_FILES.iter().all(|f| whole(&model_dir().join(f.0), f.1)) && helper().is_some()
}

/// Bytes fetch() still has to download (0: ready).
pub fn to_fetch() -> u64 {
    let model: u64 = MODEL_FILES.iter().filter(|f| !whole(&model_dir().join(f.0), f.1)).map(|f| f.1).sum();
    model + if helper().is_some() { 0 } else { HELPER.1 }
}

/// url to dst, checked against its SHA-256 before it takes dst's name; done counts the bytes for say.
fn download(url: &str, dst: &Path, sha: &str, done: &mut u64, total: u64, say: &mut dyn FnMut(u64, u64)) -> Result<(), String> {
    let name = dst.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let part = dst.with_file_name(format!("{name}.part"));
    let failed = |e: std::io::Error| format!("{}: {e}", part.display());
    let mut file = std::fs::File::create(&part).map_err(failed)?;
    let mut hash = Sha256::new();
    http::get(url, &mut |chunk| {
        file.write_all(chunk).map_err(failed)?;
        hash.update(chunk);
        *done += chunk.len() as u64;
        say(*done, total);
        Ok(())
    })
    .map_err(|e| format!("{name} could not be downloaded: {e}"))?;
    drop(file);
    let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if got != sha {
        let _ = std::fs::remove_file(&part);
        return Err(format!("{name} did not download correctly (its checksum is wrong); try again"));
    }
    waveform_core::config::replace(&part, dst).map_err(|e| format!("{}: {e}", dst.display()))
}

/// Downloads what is missing, each file checked against its SHA-256; say(bytes done, bytes in all) as it goes. A file that does
/// not check out is deleted and the download fails: nothing unchecked is ever used. What was finished stays: a second try goes
/// on from there. Then the Python packages an earlier version downloaded go: nothing reads them any more.
pub fn fetch(say: &mut dyn FnMut(u64, u64)) -> Result<(), String> {
    let (total, mut done) = (to_fetch(), 0);
    let m = model_dir();
    std::fs::create_dir_all(&m).map_err(|e| format!("{}: {e}", m.display()))?;
    if helper().is_none() {
        if HELPER.1 == 0 {
            return Err("this version's program for timing lyrics is not published yet".into());
        }
        download(HELPER_URL, &folder().join(HELPER.0), HELPER.2, &mut done, total, say)?;
    }
    for (name, size, sha) in MODEL_FILES {
        if !whole(&m.join(name), size) {
            download(&format!("{MODEL_FROM}/{name}"), &m.join(name), sha, &mut done, total, say)?;
        }
    }
    for e in std::fs::read_dir(folder()).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with("packages-cp") || name == "wheels" {
            let _ = std::fs::remove_dir_all(e.path());
        } else if name.starts_with("waveform-speech-v") && name != HELPER.0 {
            let _ = std::fs::remove_file(e.path()); // an older one
        }
    }
    Ok(())
}

/// waveform-speech.exe with one song's sound: a request a line to it, an answer a line back.
struct Listener {
    child: Child,
    to: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    seconds: f64,
}

impl Listener {
    fn new(song: &Path, text: &str) -> Result<Listener, String> {
        let exe = helper().filter(|_| ready()).ok_or("the speech model is not downloaded")?;
        let mut child = Command::new(&exe)
            .arg(model_dir())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{} could not be started: {e}", exe.display()))?;
        let (to, from) = (child.stdin.take(), BufReader::new(child.stdout.take().ok_or("no output")?));
        let mut l = Listener { child, to, from, seconds: 0.0 };
        let language = if timing::english(text) { json!("en") } else { Value::Null };
        let said = l.ask(&json!({"do": "open", "song": song.to_string_lossy(), "language": language}), &mut |_| ())?;
        l.seconds = said["seconds"].as_f64().unwrap_or(0.0);
        Ok(l)
    }

    fn ask(&mut self, request: &Value, say: &mut dyn FnMut(f64)) -> Result<Value, String> {
        let gone = |_| "the program that listens ended before it answered".to_owned();
        let to = self.to.as_mut().ok_or_else(|| gone(()))?;
        writeln!(to, "{request}").and_then(|()| to.flush()).map_err(|_| gone(()))?;
        loop {
            let mut line = String::new();
            if self.from.read_line(&mut line).unwrap_or(0) == 0 {
                return Err(gone(()));
            }
            let v: Value = serde_json::from_str(&line).map_err(|e| format!("the program that listens said something odd ({e})"))?;
            if let Some(e) = v["error"].as_str() {
                return Err(e.to_owned());
            }
            match v["frac"].as_f64() {
                Some(f) => say(f),
                None => return Ok(v),
            }
        }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.to = None; // the end of its input ends it
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Ear for Listener {
    fn seconds(&self) -> f64 {
        self.seconds
    }

    fn hear(&mut self, say: &mut dyn FnMut(f64)) -> Result<Vec<(String, f64, f64)>, String> {
        let v = self.ask(&json!({"do": "hear"}), say)?;
        serde_json::from_value(v["words"].clone()).map_err(|e| e.to_string())
    }

    fn place(&mut self, text: &str, t0: f64, t1: f64) -> Result<Option<Vec<Span>>, String> {
        let v = self.ask(&json!({"do": "place", "text": text, "t0": t0, "t1": t1}), &mut |_| ())?;
        serde_json::from_value(v["words"].clone()).map_err(|e| e.to_string())
    }
}

/// The LRC for a song and its written lyrics, and the share of written words the model heard.
pub fn time_lyrics(song: &Path, text: &str, duration: f64, say: &mut dyn FnMut(f64), skip_parens: bool) -> Result<(String, f64), String> {
    if timing::written_lines(text, skip_parens).is_empty() {
        return Ok((String::new(), 0.0));
    }
    let mut ear = Listener::new(song, text)?;
    timing::time_lyrics(&mut ear, text, duration, &title_of(song), say, skip_parens)
}

/// A song's written lyrics and where they are from: "app" (lyrics/<title>.txt) or "song" (its tags).
pub fn written(root: &Path, song: &Path) -> Option<(String, &'static str)> {
    timing::written(root, &title_of(song), || waveform_media::tag_text(&song.to_string_lossy()))
}

/// Before a render: the song's lyrics timed, when they show and are not timed yet. The written ones are timed by listening, or
/// taken as they are when the song's tag already holds timed lyrics. What it did, in a few words ("" when nothing was
/// needed); a failure is said, not raised: the video is made without lyrics.
pub fn prepare(root: &Path, song: &Path, cfg: &Value, duration: f64, say: &mut dyn FnMut(f64)) -> String {
    let title = title_of(song);
    let out = path_for(root, &title);
    if !timing::wanted(cfg, &title) {
        return String::new();
    }
    let skip = timing::skip_parens(cfg, &title);
    let mut seen = None;
    if out.is_file() {
        let Ok(now) = read_text_any(&out) else { return String::new() };
        let lacks = || {
            let text = written(root, song).map(|w| w.0);
            timing::is_auto(&now) && !timing::times_written(&now, text.as_deref(), skip)
        };
        if !(ready() && (timing::stale(&now) || lacks())) {
            return String::new(); // timed already, or the owner's own: as it is
        }
        seen = Some(now);
    }
    let Some((text, _)) = written(root, song) else { return String::new() };
    let (lrc, note) = if timing::is_lrc(&text) {
        (text, "timed lyrics from the song's tags".to_owned())
    } else if !ready() {
        return "lyrics not timed: the speech model is not downloaded (Settings, Lyrics)".into();
    } else {
        match time_lyrics(song, &text, duration, say, skip) {
            Ok((lrc, share)) => (lrc, format!("lyrics timed by listening ({:.0}% of the words heard)", share * 100.0)),
            Err(e) => return format!("lyrics not timed: {e}"), // out of memory, a damaged model: the video goes on
        }
    };
    match timing::write_if_unchanged(&out, &lrc, seen.as_deref()) {
        Ok(true) => note,
        Ok(false) => "lyrics changed while they were being timed by listening (a timing by hand?): kept as they are. If they are still being timed, make the video again afterwards".into(),
        Err(e) => format!("lyrics not timed: {e}"),
    }
}
