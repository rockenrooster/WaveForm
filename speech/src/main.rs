//! waveform-speech.exe <library folder> <model folder>: listens to one song for the engine (engine\cli\src\speech.rs, the Ear of
//! core::timing). Requests on stdin and answers on stdout, one JSON object a line; the end of stdin ends it.
//!
//!     {"do": "open", "song": path, "language": "en" | null}      -> {"seconds": its length}; null: the language it hears
//!     {"do": "hear"}                                             -> {"frac": 0..1} as it goes, then {"words": [[word, start, end], ...]}
//!     {"do": "place", "text": a line, "t0": s, "t1": s}          -> {"words": [[start, end], ...] | null}
//!     what goes wrong: {"error": why}
//!
//! The library is CTranslate2's own ctranslate2.dll with what lies beside it, the model Whisper large-v3 turbo in its format.

mod library;
mod listen;
mod mel;
mod tokens;

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use library::Whisper;
use listen::Listener;
use serde_json::{Value, json};
use tokens::Tokens;

/// A song as one channel at 16 kHz.
fn decode(song: &Path) -> Result<Vec<f32>, String> {
    let args = ["-vn", "-ac", "1", "-ar", "16000", "-f", "f32le", "-"];
    let r = Command::new("ffmpeg").args(["-v", "error", "-i"]).arg(song).args(args).stdin(Stdio::null()).output();
    let r = r.map_err(|e| format!("ffmpeg could not be started: {e}"))?;
    if !r.status.success() || r.stdout.is_empty() {
        let name = song.file_name().unwrap_or_default().to_string_lossy();
        return Err(format!("ffmpeg could not read {name}: {}", String::from_utf8_lossy(&r.stderr).trim()));
    }
    Ok(r.stdout.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
}

fn say(v: &Value) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{v}").and_then(|()| out.flush());
}

fn answer(folders: &(PathBuf, PathBuf), ear: &mut Option<Listener>, req: &Value) -> Result<Value, String> {
    let text = |key: &str| req[key].as_str().ok_or_else(|| format!("a request without {key:?}"));
    if text("do")? == "open" {
        *ear = None; // the one before goes first: each holds the model
        let audio = decode(Path::new(text("song")?))?;
        let cores = std::thread::available_parallelism().map_or(8, |n| n.get());
        let threads = req["threads"].as_u64().map_or((cores / 2).max(4), |n| n as usize); // about the physical cores
        let whisper = Whisper::open(&folders.0, &folders.1, threads)?;
        let listener = Listener::new(whisper, Tokens::read(&folders.1)?, &audio, req["language"].as_str())?;
        let seconds = listener.seconds();
        *ear = Some(listener);
        return Ok(json!({"seconds": seconds}));
    }
    let ear = ear.as_ref().ok_or("no song is open")?;
    match text("do")? {
        "hear" => Ok(json!({"words": ear.hear(&mut |f| say(&json!({"frac": f})))?})),
        "place" => {
            let time = |key: &str| req[key].as_f64().ok_or_else(|| format!("a request without {key:?}"));
            Ok(json!({"words": ear.place(text("text")?, time("t0")?, time("t1")?)?}))
        }
        "mel" => {
            // for the parity check: the spectrogram as raw float32, a band after the other
            let bytes: Vec<u8> = ear.mel().data().iter().flat_map(|v| v.to_le_bytes()).collect();
            std::fs::write(text("out")?, bytes).map_err(|e| e.to_string())?;
            Ok(json!({"bands": ear.mel().bands, "frames": ear.mel().frames}))
        }
        other => Err(format!("it cannot {other:?}")),
    }
}

/// waveform-speech.exe tokens <model folder>: for the parity check, the tokens of each line of stdin and their words.
fn tokens(model: &Path) -> Result<(), String> {
    let mut t = Tokens::read(model)?;
    t.listen_for("en")?;
    say(&json!({"suppressed": t.suppressed()?}));
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let line: String = serde_json::from_str(&line).map_err(|e| e.to_string())?;
        let ids = t.encode(&line);
        say(&json!({"ids": ids, "text": t.decode(&ids), "words": t.words(&ids)}));
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [library, model] = &args[..] else {
        eprintln!("waveform-speech {}: waveform-speech <library folder> <model folder>", env!("CARGO_PKG_VERSION"));
        return ExitCode::from(2);
    };
    if library.as_os_str() == "tokens" {
        return tokens(model).map_or_else(
            |e| {
                eprintln!("{e}");
                ExitCode::FAILURE
            },
            |()| ExitCode::SUCCESS,
        );
    }
    let folders = (library.clone(), model.clone());
    let mut ear = None;
    for line in std::io::stdin().lock().lines().map_while(Result::ok).filter(|l| !l.trim().is_empty()) {
        let done = serde_json::from_str(&line).map_err(|e| e.to_string()).and_then(|req| answer(&folders, &mut ear, &req));
        say(&done.unwrap_or_else(|e| json!({"error": e})));
    }
    ExitCode::SUCCESS
}
