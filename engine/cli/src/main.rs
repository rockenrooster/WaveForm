//! waveform-engine: what `python -m stviz.api`, `python -m stviz.preview` and `python -m stviz` do, and the dev tools.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod checks;
mod dev;
mod dev_pictures;
mod drop_score;
mod http;
mod make;
mod pipeline;
mod runner;
mod speech;
mod stage;
mod stats;
mod win;

/// The project folder: the working directory or the nearest folder above it, or above this program, that holds
/// `shaders\lib\common.glsl` (as stviz finds ROOT beside itself).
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

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("make") => root().and_then(|r| make::main(&r, &args[1..])).map(|code| ExitCode::from(code as u8)),
        Some("dev") => dev::main(&args[1..]),
        Some("--version") | None => {
            println!("waveform-engine {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        Some(other) => Err(format!("unknown command {other}: make or dev")),
    };
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
