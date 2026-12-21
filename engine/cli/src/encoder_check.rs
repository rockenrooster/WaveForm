//! waveform-engine dev encoder-check <song> [--at 61] [--presets draft,high] [--looks emblem,nebula,ocean]: does this PC's
//! graphics card encoder give the same picture as the CPU (x264 CRF 16) or better at each quality's gpu_qp (config.toml)?
//! WaveForm's levels were measured this way on an AMD card (RX 9070 XT, 2026-12-12); NVIDIA and Intel cards use the same levels
//! unmeasured. Run this on a PC with one to measure it.
//!
//! For each quality preset and look: a few seconds of a song rendered by the engine at the preset's size, frame rate and
//! anti-aliasing, converted to YUV as the pipeline does and kept lossless. Then x264 as the pipeline runs it, and this card's
//! encoder (encode::gpu_encoder, the pipeline's own settings) at a range of quantizers. Each is scored against the lossless one:
//! VMAF (mean and worst 1 %, frames paired by number), dark-area PSNR, and the share of the film grain in dark areas that
//! survives. A quantizer passes when it is as good as x264 on all four, on every look (grain within 0.01). Prints the coarsest
//! passing quantizer per preset beside config.toml's. Needs an ffmpeg with libvmaf. Takes 20 to 40 minutes, with the graphics
//! card busy.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

use serde_json::Value;
use waveform_core::config;
use waveform_gpu::Shot;
use waveform_media::encode::{gpu_encoder, video_args};

use crate::stage::{Ask, Stage, find_song, load_song};

/// as the pipeline converts (encode.rs)
const YUV: &str = "scale=out_color_matrix=bt709:out_range=tv:flags=accurate_rnd+full_chroma_int,format=yuv420p";
const QPS: [i64; 6] = [12, 14, 16, 17, 18, 20];
const SECONDS: f64 = 8.0;
/// every 15th frame is scored for grain
const EVERY: usize = 15;

fn ffmpeg(folder: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let r = Command::new("ffmpeg").args(["-hide_banner", "-loglevel", "error"]).args(args).current_dir(folder).stdin(Stdio::null()).output();
    let r = r.map_err(|e| format!("ffmpeg could not be started: {e}"))?;
    if r.status.success() { Ok(r.stdout) } else { Err(String::from_utf8_lossy(&r.stderr).trim().to_owned()) }
}

struct Clip {
    w: usize,
    h: usize,
    fps: usize,
}

/// The seconds from `at`, in this look, lossless: ref.mkv.
fn reference(root: &Path, cfg: &Value, song: &Path, c: &Clip, samples: usize, look: &str, at: f64, folder: &Path) -> Result<(), String> {
    let mut song = load_song(root, cfg, song, c.fps)?;
    let mut stage = Stage::new(root, c.w, c.h, samples)?;
    let world = stage.scene(look)?;
    let (mut world, ask) = (world.borrow_mut(), Ask::default());
    stage.dress(cfg, &mut song, &ask, &world, None)?;
    let (pal, ring) = (stage.pal(&mut song, &world.meta, &ask)?, stage.ring(&world, &ask)?);
    let mut ring = ring.as_ref().map(|r| r.borrow_mut());
    let frame = |t: f64| (t * c.fps as f64).round_ties_even() as usize;
    let (first, last) = (frame(at), frame(at + SECONDS).min(song.f.n));
    let (size, rate) = (format!("{}x{}", c.w, c.h), c.fps.to_string());
    let args = ["-y", "-hide_banner", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", &size, "-r", &rate, "-i", "-", "-vf", YUV];
    let mut ff = Command::new("ffmpeg")
        .args(args)
        .args(["-c:v", "libx264", "-qp", "0", "-preset", "ultrafast", "ref.mkv"])
        .current_dir(folder)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("ffmpeg could not be started: {e}"))?;
    let mut to = ff.stdin.take().ok_or("ffmpeg takes no frames")?;
    for i in first.saturating_sub(2 * c.fps)..last {
        // 2 s before, for looks that build on earlier frames
        let px = stage.eng.frame(&song.f, i, &mut world, None, ring.as_deref_mut(), &Shot { mix: 0.0, pal: &pal, seed: ask.seed, fade: 1.0, overlay: 0.0 });
        if i >= first {
            to.write_all(&px).map_err(|e| format!("ffmpeg stopped: {e}"))?;
        }
    }
    drop(to);
    if ff.wait().is_ok_and(|s| s.success()) { Ok(()) } else { Err("the lossless reference was not written".into()) }
}

/// VMAF against the reference: the mean and the worst 1 %.
fn vmaf(folder: &Path, name: &str, fps: usize) -> Result<(f64, f64), String> {
    let log = format!("{name}.json");
    let graph = format!("[0:v]setpts=N/({fps}*TB)[d];[1:v]setpts=N/({fps}*TB)[r];[d][r]libvmaf=n_threads=8:n_subsample=2:log_fmt=json:log_path={log}");
    ffmpeg(folder, &["-i", name, "-i", "ref.mkv", "-lavfi", &graph, "-f", "null", "-"])?;
    let said = std::fs::read_to_string(folder.join(&log)).map_err(|e| format!("{log}: {e}"))?;
    let j: Value = serde_json::from_str(&said).map_err(|e| format!("{log}: {e}"))?;
    let mut all: Vec<f64> = j["frames"].as_array().into_iter().flatten().filter_map(|f| f["metrics"]["vmaf"].as_f64()).collect();
    all.sort_by(f64::total_cmp);
    let mean = j["pooled_metrics"]["vmaf"]["mean"].as_f64().ok_or("libvmaf gave no mean")?;
    Ok((mean, all[((all.len() - 1) as f64 * 0.01) as usize]))
}

/// Every 15th frame's luma, one after another.
fn gray(folder: &Path, name: &str) -> Result<Vec<u8>, String> {
    let pick = format!("select=not(mod(n\\,{EVERY})),format=gray");
    ffmpeg(folder, &["-i", name, "-vf", &pick, "-fps_mode", "passthrough", "-f", "rawvideo", "-"])
}

/// The mean of the 7 x 7 pixels round each (the edge's repeated beyond it).
fn box7(y: &[u8], w: usize, h: usize) -> Vec<f64> {
    let edge = |i: i64, n: usize| i.clamp(0, n as i64 - 1) as usize;
    let mut rows = vec![0.0; w * h];
    for r in 0..h {
        for x in 0..w {
            rows[r * w + x] = (-3..=3).map(|d| f64::from(y[r * w + edge(x as i64 + d, w)])).sum();
        }
    }
    (0..w * h).map(|i| (-3..=3).map(|d| rows[edge((i / w) as i64 + d, h) * w + i % w]).sum::<f64>() / 49.0).collect()
}

/// (share of the reference's dark-area grain kept, dark-area PSNR); dark: a 7 x 7 mean under Y 48 (16 is black).
fn dark_scores(reference: &[u8], made: &[u8], w: usize, h: usize) -> (f64, f64) {
    let (mut grain, mut kept, mut squares, mut n) = (0.0, 0.0, 0.0, 0.0);
    for (a, b) in reference.chunks_exact(w * h).zip(made.chunks_exact(w * h)) {
        let (round_a, round_b) = (box7(a, w, h), box7(b, w, h));
        let dark: Vec<usize> = (0..w * h).filter(|&i| round_a[i] < 48.0).collect();
        if dark.len() < 1000 {
            continue;
        }
        for i in dark {
            let (ya, yb) = (f64::from(a[i]), f64::from(b[i]));
            grain += (ya - round_a[i]).abs();
            kept += (yb - round_b[i]).abs();
            squares += (yb - ya) * (yb - ya);
            n += 1.0;
        }
    }
    if n == 0.0 { (f64::NAN, f64::NAN) } else { (kept / grain, 10.0 * (255.0 * 255.0 / f64::max(squares / n, 1e-9)).log10()) }
}

/// Encodes ref.mkv; its seconds. A graphics card's encoder that crashes is tried again, twice.
fn encode(folder: &Path, name: &str, args: &[String], pix: &str) -> Result<f64, String> {
    let format = format!("format={pix}");
    let all: Vec<&str> = ["-y", "-i", "ref.mkv", "-an", "-vf", &format].into_iter().chain(args.iter().map(String::as_str)).chain([name]).collect();
    for _ in 0..3 {
        let t = Instant::now();
        match ffmpeg(folder, &all) {
            Ok(_) => return Ok(t.elapsed().as_secs_f64()),
            Err(e) => println!("   {name}: the encoder stopped ({e}); again"),
        }
    }
    Err(format!("{name}: the encoder stopped three times"))
}

/// What one encoding of one look scored.
#[derive(Clone, Copy)]
struct Score {
    vmaf: f64,
    worst: f64,
    grain: f64,
    dark: f64,
    mbit: f64,
}

impl Score {
    fn as_good_as(&self, cpu: &Score) -> bool {
        let dark = cpu.grain.is_nan() || (self.dark >= cpu.dark && self.grain >= cpu.grain - 0.01);
        self.vmaf >= cpu.vmaf && self.worst >= cpu.worst && dark
    }
}

pub fn main(root: &Path, args: &[String]) -> Result<(), String> {
    let (mut song, mut at, mut presets, mut looks) = (None, 61.0, String::new(), "emblem,nebula,ocean".to_owned());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || it.next().cloned().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--at" => at = value()?.parse().map_err(|_| "--at: a time in seconds")?,
            "--presets" => presets = value()?,
            "--looks" => looks = value()?,
            _ if song.is_none() && !a.starts_with("--") => song = Some(a.clone()),
            _ => return Err("dev encoder-check <song> [--at 61] [--presets draft,high] [--looks emblem,nebula,ocean]".into()),
        }
    }
    let song = song.ok_or("dev encoder-check needs a song (one with a drop at --at is best)")?;
    if !String::from_utf8_lossy(&ffmpeg(Path::new("."), &["-filters"])?).contains("libvmaf") {
        return Err("This ffmpeg has no libvmaf: use a build with it (gyan.dev's full build has it).".into());
    }
    let gpu = gpu_encoder().ok_or("No graphics card encoder works on this PC: nothing to check.")?;
    let cfg = config::load(root, None, false)?;
    let song = find_song(&cfg, Some(&song), "preview_song")?;
    let all: Vec<String> = cfg["quality"].as_object().into_iter().flatten().map(|q| q.0.clone()).collect();
    let presets: Vec<String> = if presets.is_empty() { all } else { presets.split(',').map(str::to_owned).collect() };
    let looks: Vec<&str> = looks.split(',').filter(|l| !l.is_empty()).collect();
    println!("{} ({}), settings {}; quantizers {QPS:?}; {}; {}", gpu.maker, gpu.codec, gpu.args.join(" "), presets.join(", "), looks.join(", "));
    let work = std::env::temp_dir().join(format!("waveform-encoder-check-{}", std::process::id()));
    let mut verdicts = Vec::new();
    let done = presets.iter().try_for_each(|preset| -> Result<(), String> {
        let q = &cfg["quality"][preset];
        let int = |k: &str| q[k].as_u64().map(|v| v as usize).ok_or_else(|| format!("no quality {preset}"));
        let c = Clip { w: int("width")?, h: int("height")?, fps: int("fps")? };
        let (crf, speed) = (cfg["video"]["crf"].as_i64().unwrap_or(16), cfg["video"]["preset"].as_str().unwrap_or("medium"));
        let mut ways = vec![("x264".to_owned(), video_args(c.fps, crf, speed, None, 0))];
        ways.extend(QPS.map(|qp| (format!("qp{qp}"), video_args(c.fps, crf, speed, Some(&gpu), qp))));
        let mut scores: Vec<Vec<Score>> = vec![Vec::new(); ways.len()]; // a way a row, a look a column
        for look in &looks {
            let folder = work.join(format!("{preset}_{look}"));
            std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
            reference(root, &cfg, &song, &c, int("samples")?, look, at, &folder)?;
            let original = gray(&folder, "ref.mkv")?;
            for ((name, (args, pix)), row) in ways.iter().zip(&mut scores) {
                let file = format!("{name}.mp4");
                let secs = encode(&folder, &file, args, pix)?;
                let (vmaf, worst) = vmaf(&folder, &file, c.fps)?;
                let (grain, dark) = dark_scores(&original, &gray(&folder, &file)?, c.w, c.h);
                let mbit = std::fs::metadata(folder.join(&file)).map_or(0, |m| m.len()) as f64 * 8.0 / 1e6 / SECONDS;
                println!(
                    "{preset:9} {look:8} {name:5} {mbit:7.1} Mbit/s {:5.0} fps  VMAF {vmaf:6.2} worst 1 % {worst:6.2}  dark grain kept {grain:5.3}  dark PSNR {dark:5.2}",
                    SECONDS * c.fps as f64 / secs
                );
                row.push(Score { vmaf, worst, grain, dark, mbit });
            }
            let _ = std::fs::remove_dir_all(&folder);
        }
        let cpu = &scores[0];
        let good = |row: &Vec<Score>| row.iter().zip(cpu).all(|(g, x)| g.as_good_as(x));
        let passing = scores[1..].iter().take_while(|r| good(r)).count(); // the coarsest with every finer one passing too
        let size = |row: &Vec<Score>| row.iter().zip(cpu).map(|(g, x)| g.mbit / x.mbit).sum::<f64>() / cpu.len() as f64;
        let set = q["gpu_qp"].as_i64();
        verdicts.push(match passing.checked_sub(1).map(|k| (QPS[k], size(&scores[k + 1]))) {
            None => format!("{preset:9} no quantizer tried is as good as x264"),
            Some((ok, size)) => {
                let judge = set.map(|s| format!("  config.toml's QP {s}{}", if s <= ok { " passes" } else { " is too coarse here" })).unwrap_or_default();
                format!("{preset:9} QP {ok} or finer is as good as x264 or better (size {size:.1}x){judge}")
            }
        });
        Ok(())
    });
    let _ = std::fs::remove_dir_all(&work);
    println!();
    for v in verdicts {
        println!("{v}");
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grain_that_is_gone_is_seen() {
        let (w, h) = (64, 48);
        let noisy: Vec<u8> = (0..w * h).map(|i| if (i * 7919) % 13 < 6 { 30 } else { 26 }).collect();
        let (kept, db) = dark_scores(&noisy, &noisy, w, h);
        assert!((kept - 1.0).abs() < 1e-12 && db > 100.0);
        let (kept, db) = dark_scores(&noisy, &vec![28; w * h], w, h);
        assert!(kept < 1e-9 && (db - 10.0 * (255.0f64 * 255.0 / 4.0).log10()).abs() < 1e-9);
        assert!(dark_scores(&vec![200; w * h], &noisy, w, h).0.is_nan()); // nothing dark in it
        assert_eq!(box7(&[7; 100], 10, 10), vec![7.0; 100]);
    }
}
