//! `waveform-engine dev <tool>`: the developers' tools (docs/RUST_PORT_PLAN.md section 3).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use waveform_gpu::replay;

pub fn main(args: &[String]) -> Result<ExitCode, String> {
    match args.first().map(String::as_str) {
        Some("gpu-replay") => gpu_replay(&args[1..]),
        Some("stage1") => stage1(&args[1..]),
        Some("dump") => dump(&args[1..]),
        Some("drop-score") => crate::drop_score::main(&args[1..]),
        Some("drop-rules") => crate::drop_score::rules_main(&args[1..]),
        Some("pictures") => crate::dev_pictures::main(&args[1..]),
        Some("cover") => crate::dev_pictures::cover(&args[1..]),
        Some("frames") => crate::dev_pictures::frames(&args[1..]),
        Some("listen") => {
            // a first analysis, timed: the decode, listen(), the finder's drops
            let song = args.get(1).ok_or("dev listen <song>")?;
            let t0 = std::time::Instant::now();
            let pcm = waveform_media::decode(song)?;
            let t1 = t0.elapsed().as_secs_f64();
            let h = waveform_core::analysis::listen::listen(&pcm, true);
            let t2 = t0.elapsed().as_secs_f64();
            let part = waveform_core::analysis::drops::drop_part(&h, None, true, None, Default::default());
            let t3 = t0.elapsed().as_secs_f64();
            println!("decode {t1:.2} s, listen {:.2} s, drops {:.2} s: {:.2} s; {} drops", t2 - t1, t3 - t2, t3, part.events.len());
            Ok(ExitCode::SUCCESS)
        }
        Some("voltage") => {
            // Voltage's u_discharge of a song at 60 fps (the finder's drops, the default hit table), raw float32 to a file
            let [song, out] = &args[1..] else { return Err("dev voltage <song> <out.f32>".into()) };
            let pcm = if song == "synthetic" { waveform_core::analysis::synth_song() } else { waveform_media::decode(song)? };
            let h = std::sync::Arc::new(waveform_core::analysis::listen::listen(&pcm, true));
            let part = waveform_core::analysis::drops::drop_part(&h, None, true, None, Default::default());
            let f = waveform_core::analysis::project::project(&h, &part, 60);
            let tab = waveform_core::motion::hit_table(&f, 1.0, 0.0, 0.0);
            let (_, weights) = waveform_core::badge::motion(&f, &tab);
            let t0 = std::time::Instant::now();
            let tl = waveform_core::voltage::timeline(&f, &weights);
            eprintln!("timeline: {} frames in {:.2} s", tl.len(), t0.elapsed().as_secs_f64());
            let bytes: Vec<u8> = tl.iter().flat_map(|r| r.iter().flat_map(|c| c.iter().flat_map(|v| v.to_le_bytes()))).collect();
            std::fs::write(out, bytes).map_err(|e| e.to_string())?;
            Ok(ExitCode::SUCCESS)
        }
        Some("mood") => {
            // the song's mood measures and its place on the catalogue's scale (the finder's drops), as JSON
            let song = args.get(1).ok_or("dev mood <song>")?;
            let root = crate::root()?;
            let h = std::sync::Arc::new(waveform_core::analysis::listen::listen(&waveform_media::decode(song)?, true));
            let part = waveform_core::analysis::drops::drop_part(&h, None, true, None, Default::default());
            let f = waveform_core::analysis::project::project(&h, &part, 60);
            let frame = waveform_media::first_frame(song).map(|png| waveform_image::file::decode(&png)).transpose()?;
            let art = frame.map_or_else(|| waveform_image::cover::emblem(&root, ""), Ok)?;
            let m = waveform_core::mood::measure(&f, waveform_image::cover::lightness(&waveform_image::cover::crop(&art)));
            let (energy, brightness) = waveform_core::mood::place(&m);
            println!("{}", serde_json::json!({"measures": m.json(), "place": [energy, brightness]}));
            Ok(ExitCode::SUCCESS)
        }
        Some("checks") => {
            let bad = crate::checks::checks(&crate::root()?)?;
            println!("{}", waveform_core::py::repr(&serde_json::Value::from(bad.clone())));
            Ok(if bad.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE })
        }
        Some("selftest") => {
            let line = waveform_core::analysis::selftest::selftest()?;
            println!("{line}");
            Ok(ExitCode::SUCCESS)
        }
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

/// Named arrays in the layout tools\parity\heard.py writes and compares: raw little-endian files, their dtype and
/// shape in index.json.
struct Dump {
    folder: PathBuf,
    index: serde_json::Map<String, serde_json::Value>,
}

impl Dump {
    fn new(folder: &Path) -> Result<Dump, String> {
        std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        for e in std::fs::read_dir(folder).map_err(|e| e.to_string())?.flatten() {
            if e.path().extension().is_some_and(|x| x == "bin") {
                let _ = std::fs::remove_file(e.path());
            }
        }
        Ok(Dump { folder: folder.to_path_buf(), index: serde_json::Map::new() })
    }

    fn raw(&mut self, name: &str, dtype: &str, shape: &[usize], bytes: Vec<u8>) -> Result<(), String> {
        let file = format!("{}.bin", name.replace('/', "_"));
        std::fs::write(self.folder.join(&file), bytes).map_err(|e| e.to_string())?;
        self.index.insert(name.to_owned(), serde_json::json!({"dtype": dtype, "shape": shape, "file": file}));
        Ok(())
    }

    fn f32(&mut self, name: &str, v: &[f32], shape: &[usize]) -> Result<(), String> {
        self.raw(name, "<f4", shape, v.iter().flat_map(|x| x.to_le_bytes()).collect())
    }

    fn f64(&mut self, name: &str, v: &[f64], shape: &[usize]) -> Result<(), String> {
        self.raw(name, "<f8", shape, v.iter().flat_map(|x| x.to_le_bytes()).collect())
    }

    fn i64(&mut self, name: &str, v: &[i64], shape: &[usize]) -> Result<(), String> {
        self.raw(name, "<i8", shape, v.iter().flat_map(|x| x.to_le_bytes()).collect())
    }

    fn value(&mut self, name: &str, v: serde_json::Value) {
        self.index.insert(name.to_owned(), serde_json::json!({ "value": v }));
    }

    fn close(self) -> Result<usize, String> {
        let n = self.index.len();
        let text = serde_json::to_string_pretty(&serde_json::Value::Object(self.index)).map_err(|e| e.to_string())?;
        std::fs::write(self.folder.join("index.json"), text).map_err(|e| e.to_string())?;
        Ok(n)
    }
}

/// `dev dump <song or "synthetic"> <out folder>`: what the Rust analysis works out of one song, under the names
/// tools\parity\heard.py gives Python's (`heard.py --compare <python> <rust>` holds them against each other).
pub fn dump(args: &[String]) -> Result<ExitCode, String> {
    use waveform_core::analysis::{self, hits, listen};
    let [song, out] = args else { return Err("dev dump <song or synthetic> <out folder>".into()) };
    let t0 = std::time::Instant::now();
    let pcm = if song == "synthetic" { analysis::synth_song() } else { waveform_media::decode(song)? };
    let mut trace = listen::Trace::default();
    let h = listen::listen_traced(&pcm, true, Some(&mut trace));
    let seconds = t0.elapsed().as_secs_f64();
    let mut d = Dump::new(Path::new(out))?;
    for (name, v, shape) in &trace.f32s {
        d.f32(name, v, shape)?;
    }
    for (name, v, shape) in &trace.f64s {
        d.f64(name, v, shape)?;
    }
    let mono = analysis::mono(&pcm);
    let (perc, lowrise, punch) = hits::fine_curves(&mono);
    d.f32("fine/perc", &perc, &[perc.len()])?;
    d.f32("fine/lowrise", &lowrise, &[lowrise.len()])?;
    d.f32("fine/punch", &punch, &[punch.len()])?;
    d.value("n", h.n.into());
    d.value("n_out", h.n_out.into());
    d.value("secs", serde_json::json!(h.secs.iter().map(|&(a, b)| [a, b]).collect::<Vec<_>>()));
    d.f64("curve/pl", &h.curves.pl, &[h.n])?;
    d.f32("curve/bs", &h.curves.bs, &[h.n])?;
    d.f32("curve/sub", &h.curves.sub, &[h.n])?;
    d.f32("curve/air", &h.curves.air, &[h.n])?;
    d.value("heard/n", h.n.into());
    d.value("heard/n_out", h.n_out.into());
    d.f32("heard/spec", &h.spec, &[h.n_out, analysis::N_BANDS])?;
    for name in listen::Continuous::NAMES {
        d.f32(&format!("heard/s/{name}"), h.s.get(name), &[h.n_out])?;
    }
    d.f32("heard/hits", &h.hits.concat(), &[h.hits.len(), 6])?;
    d.f32("heard/onsets", &h.onsets.concat(), &[h.onsets.len(), 2])?;
    d.value("heard/secs", serde_json::json!(h.secs.iter().map(|&(a, b)| [a, b]).collect::<Vec<_>>()));
    d.f32("heard/drums", &h.drums.concat(), &[h.drums.len(), 4])?;
    d.value("heard/peak", h.peak.into());
    let t1 = std::time::Instant::now();
    let part = analysis::drops::drop_part(&h, None, true, None, analysis::drops::Rules::default());
    let found = part.found.as_ref().map(|f| {
        f.iter()
            .map(
                |s| serde_json::json!({"t": s.t, "main": s.main, "confidence": s.confidence, "reason": s.reason, "tick": s.tick, "end": s.end, "next": s.next}),
            )
            .collect::<Vec<_>>()
    });
    let mut pj = serde_json::json!({
        "drops": part.drops.iter().map(|&(a, b)| serde_json::json!([a, b])).collect::<Vec<_>>(),
        "rings": part.rings,
        "events": part.events.iter().map(|&(a, b, m)| serde_json::json!([a, b, m])).collect::<Vec<_>>(),
        "exact": part.exact.iter().map(|&(a, b)| serde_json::json!([a, b])).collect::<Vec<_>>(),
    });
    if let Some(f) = found {
        pj["found"] = serde_json::Value::Array(f);
    }
    d.value("part", pj);
    let h = std::sync::Arc::new(h);
    for fps in [60usize, 30] {
        let f = analysis::project::project(&h, &part, fps);
        d.value(&format!("f{fps}/n"), f.n.into());
        for (name, v) in &f.s {
            d.f32(&format!("f{fps}/s/{name}"), v, &[f.n])?;
        }
        d.value(&format!("f{fps}/events"), serde_json::json!(f.events.iter().map(|&(a, b, m)| serde_json::json!([a, b, m])).collect::<Vec<_>>()));
        d.f32(&format!("f{fps}/hits"), &f.hits.concat(), &[f.hits.len(), 6])?;
        d.i64(&format!("f{fps}/hit_ticks"), &f.hit_ticks, &[f.hit_ticks.len()])?;
        use waveform_core::{badge, motion};
        let tab = motion::hit_table(&f, 1.0, 0.0, 0.0);
        d.f32(&format!("f{fps}/table"), &tab.concat(), &[tab.len(), 8])?;
        let tab2 = motion::hit_table(&f, 0.7, 0.3, 0.75);
        d.f32(&format!("f{fps}/table_soft"), &tab2.concat(), &[tab2.len(), 8])?;
        let push = motion::kick_push(&tab2, &f, 0.7);
        d.f32(&format!("f{fps}/kick_push"), &push, &[push.len()])?;
        let (mo, wts) = badge::motion(&f, &tab);
        d.f32(&format!("f{fps}/badge_motion"), &mo, &[mo.len()])?;
        d.f32(&format!("f{fps}/badge_weights"), &wts, &[wts.len()])?;
        if fps == 60 {
            let tl = waveform_core::voltage::timeline(&f, &wts);
            let flat: Vec<f32> = tl.iter().flat_map(|r| r.iter().flatten().copied()).collect();
            d.f32("f60/discharge", &flat, &[tl.len(), waveform_core::voltage::ROWS, 4])?;
        }
        let c = motion::clock(&f, None);
        d.f64(&format!("f{fps}/clock"), &c, &[c.len()])?;
        let c2 = motion::clock(&f, Some((0.16, 0.34, 0.92)));
        d.f64(&format!("f{fps}/clock_paced"), &c2, &[c2.len()])?;
        let at: Vec<usize> = (0..f.n).step_by(5).collect();
        let ka: Vec<(f64, [[f32; 4]; motion::HITS], f64)> = at.iter().map(|&i| motion::hits_at(&tab2, i, fps, 4.8)).collect();
        d.f64(&format!("f{fps}/hits_at_kick"), &ka.iter().map(|x| x.0).collect::<Vec<_>>(), &[at.len()])?;
        d.f64(&format!("f{fps}/hits_at_zoom"), &ka.iter().map(|x| x.2).collect::<Vec<_>>(), &[at.len()])?;
        let rows: Vec<f32> = ka.iter().flat_map(|x| x.1.iter().flatten().copied()).collect();
        d.f32(&format!("f{fps}/hits_at_rows"), &rows, &[at.len(), motion::HITS, 4])?;
        let dip: Vec<f64> = at.iter().map(|&i| motion::dip_at(&tab, i, fps, Some(&wts))).collect();
        d.f64(&format!("f{fps}/dip"), &dip, &[at.len()])?;
        let b = &f.beats;
        d.value(
            &format!("f{fps}/beats"),
            serde_json::json!({
                "grid": b.grid.map(|g| serde_json::json!([g.0, f64::from(g.1), g.2])),
                "start": b.start,
                "pieces": b.pieces.as_ref().map(|p| p.iter().map(|x| x.map(|q| serde_json::json!([q.0, q.1, q.2, q.3]))).collect::<Vec<_>>()),
            }),
        );
    }
    let t_drops = t1.elapsed().as_secs_f64();
    let n = d.close()?;
    println!("  drops and both projections: {t_drops:.2} s");
    println!("{out}: {n} arrays; the analysis took {seconds:.2} s");
    Ok(ExitCode::SUCCESS)
}
