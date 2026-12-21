//! ffmpeg and ffprobe as child processes, with stviz/encode.py's and stviz/analyze.py's argument lists. ffmpeg is found
//! as Python's subprocess finds it: on PATH (the app puts its own copy first).

use std::process::{Command, Stdio};

/// The analysis' sample rate: ffmpeg resamples every song to it (analyze.SR).
pub const SR: u32 = 48000;

/// Any media file -> interleaved stereo float32 at SR, as `analyze.decode` asks ffmpeg for it. ffmpeg honours the MP4
/// edit list, so sample 0 is presentation time 0 (no AAC priming offset).
pub fn decode(path: &str) -> Result<Vec<f32>, String> {
    let out = Command::new("ffmpeg")
        .args(["-v", "error", "-i", path, "-vn", "-ac", "2", "-ar", &SR.to_string(), "-f", "f32le", "-"])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("ffmpeg could not be started: {e}"))?;
    if !out.status.success() {
        return Err(format!("ffmpeg could not read {path}: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let raw = out.stdout;
    if raw.len() % 8 != 0 {
        return Err(format!("ffmpeg gave {} bytes for {path}: not whole stereo samples", raw.len()));
    }
    Ok(raw.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
}
