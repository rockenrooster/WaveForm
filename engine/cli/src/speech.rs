//! The speech model that times lyrics: what of it is here, its download, and waveform-speech.exe (speech\), which listens. That
//! program comes with WaveForm; the model (Whisper) and the library that runs it (CTranslate2) are downloaded once, on request,
//! to %LOCALAPPDATA%\WaveForm\speech: pinned files, each checked against its SHA-256 before it is used. They are not in the
//! installer: 1.6 GB that only songs with lyrics need, and every update would carry it again.

use std::io::{BufRead, BufReader, Read, Write};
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

/// CTranslate2 as it is published for Python: a zip file with the library in it. speech\ctranslate2.def names what
/// waveform-speech.exe calls of this very version.
const LIBRARY: &str = "ctranslate2-4.9.2";
const LIBRARY_FROM: &str =
    "https://files.pythonhosted.org/packages/f7/92/0c91d86357376c556e7be18bc06cee59d5587cabd47690f03c127b16c198/ctranslate2-4.9.2-cp314-cp314-win_amd64.whl";
const LIBRARY_ZIP: (u64, &str) = (23391005, "93248dea53395f3d4abd3dcf4164fd94529c8dcaf176f2bd594a1a3956377db0");
/// what is used of it, and each one's size
const LIBRARY_FILES: [(&str, u64); 2] = [("ctranslate2.dll", 65495552), ("libiomp5md.dll", 1614192)];
/// Where the versions of WaveForm with a Python engine kept the same library, among Python's packages.
const PACKAGES: &str = "packages-cp314";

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

/// waveform-speech.exe: beside this program, or in a development folder its own project's build.
fn helper() -> Option<PathBuf> {
    const NAME: &str = "waveform-speech.exe";
    let me = std::env::current_exe().ok()?;
    let built = |d: &Path| d.join("speech").join("target").join("release").join(NAME);
    me.parent().map(|d| d.join(NAME)).into_iter().chain(me.ancestors().skip(1).map(built)).find(|p| p.is_file())
}

/// This is an installed copy (its ffmpeg beside it), not a development folder's.
fn installed() -> bool {
    std::env::current_exe().is_ok_and(|p| p.with_file_name("runtime").join("ffmpeg").join("ffmpeg.exe").is_file())
}

/// The folder with CTranslate2's library, when it is here. An installed copy takes the one a version before it had downloaded
/// for Python, file by file (another of its processes may be at the same), and lets the rest of Python's packages go.
fn library() -> Option<PathBuf> {
    let there = |d: &Path| LIBRARY_FILES.iter().all(|(name, size)| whole(&d.join(name), *size));
    let (dir, old) = (folder().join(LIBRARY), folder().join(PACKAGES).join("ctranslate2"));
    if installed() && !there(&dir) && (there(&old) || dir.is_dir()) {
        let _ = std::fs::create_dir_all(&dir);
        for (name, size) in LIBRARY_FILES {
            if whole(&old.join(name), size) && !whole(&dir.join(name), size) {
                let _ = std::fs::rename(old.join(name), dir.join(name));
            }
        }
        if there(&dir) {
            forget_python();
        }
    }
    [dir, old].into_iter().find(|d| there(d))
}

/// Python's packages of the versions before, and the files they were unpacked from: nothing reads them any more.
fn forget_python() {
    for old in [PACKAGES, "wheels"] {
        let _ = std::fs::remove_dir_all(folder().join(old));
    }
}

/// The model, its library and the program that listens are here: lyrics can be timed.
pub fn ready() -> bool {
    MODEL_FILES.iter().all(|f| whole(&model_dir().join(f.0), f.1)) && library().is_some() && helper().is_some()
}

/// Bytes fetch() still has to download (0: nothing).
pub fn to_fetch() -> u64 {
    let model: u64 = MODEL_FILES.iter().filter(|f| !whole(&model_dir().join(f.0), f.1)).map(|f| f.1).sum();
    model + if library().is_some() { 0 } else { LIBRARY_ZIP.0 }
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

/// One file of a zip archive, by its name without folders.
fn unzip(zip: &[u8], name: &str) -> Option<Vec<u8>> {
    let u16_at = |i: usize| Some(usize::from(u16::from_le_bytes(zip.get(i..i + 2)?.try_into().ok()?)));
    let u32_at = |i: usize| Some(u32::from_le_bytes(zip.get(i..i + 4)?.try_into().ok()?) as usize);
    let end = zip.windows(4).rposition(|w| w == b"PK\x05\x06")?; // the list of what is in it is at its end
    let (count, mut at) = (u16_at(end + 10)?, u32_at(end + 16)?);
    for _ in 0..count {
        let (method, packed, size) = (u16_at(at + 10)?, u32_at(at + 20)?, u32_at(at + 24)?);
        let (n, extra, comment, header) = (u16_at(at + 28)?, u16_at(at + 30)?, u16_at(at + 32)?, u32_at(at + 42)?);
        let path = std::str::from_utf8(zip.get(at + 46..at + 46 + n)?).ok()?;
        if path.rsplit('/').next() == Some(name) {
            let from = header + 30 + u16_at(header + 26)? + u16_at(header + 28)?;
            let data = zip.get(from..from + packed)?;
            let mut out = Vec::with_capacity(size);
            match method {
                0 => out.extend_from_slice(data),
                _ => drop(flate2::read::DeflateDecoder::new(data).read_to_end(&mut out).ok()?),
            }
            return (out.len() == size).then_some(out);
        }
        at += 46 + n + extra + comment;
    }
    None
}

/// Downloads what is missing, each file checked against its SHA-256; say(bytes done, bytes in all) as it goes. A file that does
/// not check out is deleted and the download fails: nothing unchecked is ever used. What was finished stays: a second try goes
/// on from there.
pub fn fetch(say: &mut dyn FnMut(u64, u64)) -> Result<(), String> {
    let (total, mut done) = (to_fetch(), 0);
    let made = |d: PathBuf| std::fs::create_dir_all(&d).map(|()| d.clone()).map_err(|e| format!("{}: {e}", d.display()));
    if library().is_none() {
        let dir = made(folder().join(LIBRARY))?;
        let zip = dir.join("library.zip");
        download(LIBRARY_FROM, &zip, LIBRARY_ZIP.1, &mut done, total, say)?;
        let bytes = std::fs::read(&zip).map_err(|e| format!("{}: {e}", zip.display()))?;
        for (name, _) in LIBRARY_FILES {
            let file = unzip(&bytes, name).ok_or_else(|| format!("{name} is not in the speech library's download"))?;
            waveform_core::config::write_atomic(&dir.join(name), &file).map_err(|e| format!("{name}: {e}"))?;
        }
        let _ = std::fs::remove_file(&zip);
        if installed() {
            forget_python();
        }
    }
    let m = made(model_dir())?;
    for (name, size, sha) in MODEL_FILES {
        if !whole(&m.join(name), size) {
            download(&format!("{MODEL_FROM}/{name}"), &m.join(name), sha, &mut done, total, say)?;
        }
    }
    if ready() { Ok(()) } else { Err("waveform-speech.exe is missing: install WaveForm again".into()) }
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
        let (Some(exe), Some(library), true) = (helper(), library(), ready()) else { return Err("the speech model is not downloaded".into()) };
        let mut child = Command::new(&exe)
            .arg(library)
            .arg(model_dir())
            // The library's threads sleep while they wait for each other: they spin otherwise, 0.2 s at a time, on cores other programs
            // want. The same words and times, in a third less time on a PC half busy, a fifth of it on a busy one (docs/HISTORY.md).
            .env("KMP_BLOCKTIME", "0")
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

/// waveform-engine dev time-lyrics <song> [text file]: a song's lyrics timed (its written ones, or a text's), as an LRC. Nothing is
/// kept.
pub fn dev(root: &Path, args: &[String]) -> Result<(), String> {
    let song = PathBuf::from(args.first().ok_or("dev time-lyrics <song> [text file]")?);
    let text = match args.get(1) {
        Some(p) => read_text_any(Path::new(p)).map_err(|e| format!("{p}: {e}"))?,
        None => written(root, &song).ok_or("the song has no written lyrics")?.0,
    };
    let (lrc, share) = time_lyrics(&song, &text, 0.0, &mut |f| eprint!("\r{:3.0} %", 100.0 * f), false)?;
    eprintln!("\r{:.0} % of the words heard", 100.0 * share);
    print!("{lrc}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A zip as Python's zipfile writes it: a file stored as it is, one packed, in folders.
    #[test]
    fn a_file_out_of_a_zip() {
        let mut deflate = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        let text = b"words words words words words".repeat(50);
        deflate.write_all(&text).unwrap();
        let files: [(&str, u16, Vec<u8>, usize); 2] =
            [("a/plain.txt", 0, b"as it is".to_vec(), 8), ("a/b/packed.txt", 8, deflate.finish().unwrap(), text.len())];
        let (mut zip, mut list) = (Vec::new(), Vec::new());
        for (name, method, data, size) in &files {
            let at = zip.len() as u32;
            let sizes = [0u32, data.len() as u32, *size as u32].map(u32::to_le_bytes).concat();
            let head = [&method.to_le_bytes()[..], &[0; 4], &sizes, &(name.len() as u16).to_le_bytes(), &[0; 2]].concat();
            zip.extend([b"PK\x03\x04\x14\0\0\0", &head[..], name.as_bytes(), data].concat());
            list.extend([b"PK\x01\x02\x14\0\x14\0\0\0", &head[..], &[0; 10], &at.to_le_bytes(), name.as_bytes()].concat());
        }
        let (n, at) = (files.len() as u16, zip.len() as u32);
        zip.extend(&list);
        zip.extend([b"PK\x05\x06\0\0\0\0", &n.to_le_bytes()[..], &n.to_le_bytes(), &(list.len() as u32).to_le_bytes(), &at.to_le_bytes(), &[0; 2]].concat());
        assert_eq!(unzip(&zip, "plain.txt").as_deref(), Some(&b"as it is"[..]));
        assert_eq!(unzip(&zip, "packed.txt"), Some(text));
        assert_eq!((unzip(&zip, "none.txt"), unzip(&zip[..40], "plain.txt")), (None, None));
    }
}
