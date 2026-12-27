//! waveform-engine: the renderer as a program. `api` answers the desktop app in JSON lines, `preview` is the look-dev tool,
//! `make` the simple runner ("Make Videos.bat"), `score` writes a song down for another program, `dev` the developers' tools.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod api;
mod api_lyrics;
mod app_icon;
mod checks;
mod dev;
mod drop_reel;
mod drop_score;
mod encoder_check;
mod http;
mod kintsugi_check;
mod lines;
mod live;
mod make;
mod moods;
mod pipeline;
mod preview;
mod response;
mod runner;
mod score;
mod speech;
mod stage;
mod stats;
mod stills;
mod volcano_check;
mod win;

/// The project folder: the working directory or the nearest folder above it, or above this program, that holds
/// `shaders\lib\common.glsl`.
pub fn root() -> Result<PathBuf, String> {
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let exe = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf));
    for start in std::iter::once(here).chain(exe) {
        for dir in start.ancestors() {
            if dir.join("shaders").join("lib").join("common.glsl").is_file() {
                return Ok(dir.to_path_buf());
            }
        }
    }
    Err("no shaders\\lib\\common.glsl here, above here or beside the program".into())
}

/// What f gives, a panic in it as words too: whatever goes wrong still reaches who asked.
pub fn guarded<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|e| {
        let said = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()));
        Err(said.unwrap_or_else(|| "something went wrong".into()))
    })
}

fn main() -> ExitCode {
    win::say_where_it_crashes();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("api") => Ok(ExitCode::from(api::main(&args[1..]) as u8)),
        Some("preview") => root().and_then(|r| preview::main(&r, &args[1..])).map(|code| ExitCode::from(code as u8)),
        Some("make") => root().and_then(|r| make::main(&r, &args[1..])).map(|code| ExitCode::from(code as u8)),
        Some("score") => root().and_then(|r| score::main(&r, &args[1..])).map(|()| ExitCode::SUCCESS),
        Some("dev") => dev::main(&args[1..]),
        Some("--version") | None => {
            println!("waveform-engine {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        Some(other) => Err(format!("unknown command {other}: api, preview, make, score or dev")),
    };
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
