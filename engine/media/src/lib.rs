//! ffmpeg and ffprobe as child processes, with stviz/encode.py's and stviz/analyze.py's argument lists. ffmpeg is found
//! as Python's subprocess finds it: on PATH (the app puts its own copy first).

pub mod encode;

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

/// The song file's first video frame (its cover) as a PNG; None when it has no picture, or none that ffmpeg can read.
pub fn first_frame(path: &str) -> Option<Vec<u8>> {
    let out = Command::new("ffmpeg")
        .args(["-v", "error", "-i", path, "-frames:v", "1", "-f", "image2pipe", "-c:v", "png", "-"])
        .stdin(Stdio::null())
        .output()
        .ok()?;
    (!out.stdout.is_empty()).then_some(out.stdout)
}

/// The lyrics in a song file's tags (any container ffprobe reads): LYRICS in a FLAC, the lyrics atom of an MP4, USLT in an MP3.
pub fn tag_text(path: &str) -> Option<String> {
    let r =
        Command::new("ffprobe").args(["-v", "error", "-show_entries", "format_tags:stream_tags", "-of", "json", path]).stdin(Stdio::null()).output().ok()?;
    let d: serde_json::Value = serde_json::from_str(&String::from_utf8_lossy(&r.stdout)).ok()?;
    let mut tags = d["format"]["tags"].as_object().cloned().unwrap_or_default();
    for s in d["streams"].as_array().into_iter().flatten() {
        tags.extend(s["tags"].as_object().cloned().unwrap_or_default());
    }
    tags.iter().find_map(|(k, v)| {
        let key = k.to_lowercase().replace([' ', '_'], "");
        let held = matches!(key.as_str(), "lyrics" | "unsyncedlyrics" | "uslt" | "\u{a9}lyr") || key.starts_with("lyrics-");
        v.as_str().filter(|v| held && !v.trim().is_empty()).map(|v| v.replace("\r\n", "\n").replace('\r', "\n"))
    })
}

/// Interleaved stereo samples as a 16-bit WAV at SR (the synthetic songs of the tests).
pub fn write_wav(path: &std::path::Path, pcm: &[f32]) -> std::io::Result<()> {
    let bytes = pcm.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + bytes).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    for v in [1u16, 2] {
        out.extend_from_slice(&v.to_le_bytes()); // PCM, two channels
    }
    for v in [SR, SR * 4] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for v in [4u16, 16] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(b"data");
    out.extend_from_slice(&bytes.to_le_bytes());
    out.extend(pcm.iter().flat_map(|v| ((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()));
    std::fs::write(path, out)
}
