//! `waveform-engine dev <tool>`: the developers' tools (docs/RUST_PORT_PLAN.md section 3).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use waveform_gpu::replay;

pub fn main(args: &[String]) -> Result<ExitCode, String> {
    match args.first().map(String::as_str) {
        Some("gpu-replay") => gpu_replay(&args[1..]),
        Some("stage1") => stage1(&args[1..]),
        _ => Err("dev <tool>: gpu-replay [dump folders] | stage1 <song> <out folder>".into()),
    }
}

/// Writes an RGB frame, top row first, as a PNG.
pub fn write_png(path: &Path, w: usize, h: usize, rgb: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgb).map_err(|e| e.to_string())
}

/// Replays each look's dumped GL calls (tools/parity/dump.py gpu) on the Rust GPU stage and compares the frame with
/// Python's: identical, or within 50 dB (phase 1's gate).
fn gpu_replay(args: &[String]) -> Result<ExitCode, String> {
    let root = crate::root()?;
    // --runs N: the frame's calls N times over, its time the median after the first
    let (runs, args): (usize, Vec<String>) = match args {
        [flag, n, rest @ ..] if flag == "--runs" => (n.parse().map_err(|_| "--runs N")?, rest.to_vec()),
        _ => (1, args.to_vec()),
    };
    let dirs: Vec<PathBuf> = if args.is_empty() {
        let base = root.join(".cache/parity/synthetic/python/gpu");
        let mut v: Vec<PathBuf> = std::fs::read_dir(&base)
            .map_err(|e| format!("{}: {e} (make it with tools\\parity\\dump.py gpu)", base.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.join("index.json").is_file())
            .collect();
        v.sort();
        v
    } else {
        args.iter().map(PathBuf::from).collect()
    };
    let ctx = waveform_gpu::Context::new()?;
    println!("{} ({})", ctx.renderer, ctx.version);
    let mut bad = false;
    for dir in dirs {
        let t = std::time::Instant::now();
        let out = replay::replay_n(&ctx, &dir, &root, runs)?;
        let (db, worst, share) = replay::psnr(&out.rust, &out.python);
        write_png(&dir.join("rust.png"), out.w, out.h, &out.rust)?;
        let same = if db.is_infinite() { "identical".to_owned() } else { format!("{db:.2} dB, worst {worst}, {:.4} % of channels differ", share * 100.0) };
        let src = if out.source_mismatch.is_empty() { "sources as Python's".to_owned() } else { format!("sources differ: {}", out.source_mismatch.join(", ")) };
        println!(
            "{:<12} {same}; {src}; {:.0} ms (compile {:.0}, textures {:.0}, the frame {:.2})",
            out.look,
            t.elapsed().as_secs_f64() * 1000.0,
            out.compile_ms,
            out.textures_ms,
            out.frame_ms
        );
        bad |= db < 50.0 || !out.source_mismatch.is_empty();
    }
    Ok(if bad { ExitCode::FAILURE } else { ExitCode::SUCCESS })
}

fn write_f32(path: &Path, v: &[f32]) -> Result<(), String> {
    let bytes: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

fn write_f64(path: &Path, v: &[f64]) -> Result<(), String> {
    let bytes: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Phase 1's third item: the analysis' first stage on one song (the decode, both STFTs, the band matrix, the band
/// levels), written as raw little-endian arrays for tools\parity\stage1.py to hold against numpy's.
fn stage1(args: &[String]) -> Result<ExitCode, String> {
    use waveform_core::analysis::{self, HOP, spectrum};
    let [song, out] = args else { return Err("dev stage1 <song> <out folder>".into()) };
    let out = PathBuf::from(out);
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let t0 = std::time::Instant::now();
    let pcm = waveform_media::decode(song)?;
    let t_decode = t0.elapsed().as_secs_f64();
    let (mut sum, mut xor) = (0u64, 0u64);
    for c in pcm.chunks_exact(2) {
        let w = u64::from(c[0].to_bits()) | (u64::from(c[1].to_bits()) << 32);
        sum = sum.wrapping_add(w);
        xor ^= w;
    }
    let mono = analysis::mono(&pcm);
    let n = mono.len().div_ceil(HOP);
    let t1 = std::time::Instant::now();
    let long = spectrum::stft(&mono, 4096, HOP, n);
    let t_long = t1.elapsed().as_secs_f64();
    let pw: Vec<f32> = long.iter().map(|m| m * m).collect();
    let (w, centres) = spectrum::band_matrix(4096);
    let t2 = std::time::Instant::now();
    let db = spectrum::band_db(&pw, 2049, &w, &centres);
    let t_db = t2.elapsed().as_secs_f64();
    let mut levels = Vec::new();
    for (lo, hi, rng) in [(30.0, 150.0, 24.0), (250.0, 2000.0, 30.0), (4000.0, 16000.0, 30.0), (30.0, 16000.0, 36.0)] {
        let (raw, d) = spectrum::level(&pw, 2049, 4096, lo, hi, rng);
        levels.push((raw, d));
    }
    let t3 = std::time::Instant::now();
    let short = spectrum::stft(&mono, 2048, HOP, n);
    let t_short = t3.elapsed().as_secs_f64();
    write_f32(&out.join("long.f32"), &long)?;
    write_f32(&out.join("short.f32"), &short)?;
    write_f32(&out.join("W.f32"), &w)?;
    write_f64(&out.join("db.f64"), &db)?;
    let flat: Vec<f32> = levels.iter().flat_map(|(r, _)| r.iter().copied()).chain(levels.iter().flat_map(|(_, d)| d.iter().copied())).collect();
    write_f32(&out.join("levels.f32"), &flat)?;
    let index = serde_json::json!({
        "samples": pcm.len() / 2, "n": n, "sum": sum.to_string(), "xor": xor.to_string(),
        "seconds": {"decode": t_decode, "long": t_long, "db": t_db, "short": t_short, "all": t0.elapsed().as_secs_f64()},
    });
    std::fs::write(out.join("index.json"), serde_json::to_string_pretty(&index).unwrap()).map_err(|e| e.to_string())?;
    Ok(ExitCode::SUCCESS)
}
