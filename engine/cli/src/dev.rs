//! `waveform-engine dev <tool>`: the developers' tools.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub fn main(args: &[String]) -> Result<ExitCode, String> {
    match args.first().map(String::as_str) {
        Some("dump") => dump(&args[1..]),
        Some("drop-score") => crate::drop_score::main(&args[1..]),
        Some("drop-rules") => crate::drop_score::rules_main(&args[1..]),
        Some("drop-trace") => {
            // what the finder has to go on: every hard hit between two moments, and what it opens
            let song = args.get(1).ok_or("dev drop-trace <song> <from> <to>")?;
            let at = |k: usize, otherwise: f64| args.get(k).map_or(Ok(otherwise), |s| s.parse::<f64>().map_err(|e| format!("{s}: {e}")));
            let h = waveform_core::cache::Cache::new(&crate::root()?).heard(Path::new(song), true)?;
            waveform_core::analysis::drops::trace(&h, at(2, 0.0)?, at(3, f64::INFINITY)?).iter().for_each(|l| println!("{l}"));
            Ok(ExitCode::SUCCESS)
        }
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
            let (energy, brightness) = waveform_core::mood::place(&m, &Default::default());
            println!("{}", serde_json::json!({"measures": m.json(), "place": [energy, brightness]}));
            Ok(ExitCode::SUCCESS)
        }
        Some("moods") => crate::moods::main(&crate::root()?, &args[1..]).map(|()| ExitCode::SUCCESS),
        Some("flight") => flight(&args[1..]).map(|()| ExitCode::SUCCESS),
        Some("response") => crate::response::main(&crate::root()?, &args[1..]).map(|()| ExitCode::SUCCESS),
        Some("checks") => {
            // new-user: of an installed copy, before it is shipped
            let mut bad = crate::checks::checks(&crate::root()?)?;
            if args.get(1).is_some_and(|a| a == "new-user") {
                bad.extend(crate::checks::new_user(&crate::root()?)?);
            }
            println!("{}", waveform_core::py::repr(&serde_json::Value::from(bad.clone())));
            Ok(if bad.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE })
        }
        Some("selftest") => {
            let line = waveform_core::analysis::selftest::selftest()?;
            println!("{line}");
            Ok(ExitCode::SUCCESS)
        }
        Some("timing-selfcheck") => {
            println!("{}", waveform_core::timing::selfcheck()?);
            Ok(ExitCode::SUCCESS)
        }
        Some("time-lyrics") => crate::speech::dev(&crate::root()?, &args[1..]).map(|()| ExitCode::SUCCESS),
        Some("synth-song") => {
            // the tests' synthetic song (kicks every 0.5 s from 1.0 s, loud from 20 to 40 s), or its first seconds
            let out = args.get(1).ok_or("dev synth-song <out.wav> [seconds]")?;
            let mut pcm = waveform_core::analysis::synth_song();
            if let Some(s) = args.get(2) {
                pcm.truncate(s.parse::<usize>().map_err(|_| "dev synth-song <out.wav> [seconds]")? * 2 * waveform_media::SR as usize);
            }
            waveform_media::write_wav(Path::new(out), &pcm).map_err(|e| format!("{out}: {e}"))?;
            Ok(ExitCode::SUCCESS)
        }
        Some("drop-reel") => crate::drop_reel::main(&crate::root()?, args.get(1).map(String::as_str)).map(|()| ExitCode::SUCCESS),
        Some("encoder-check") => crate::encoder_check::main(&crate::root()?, &args[1..]).map(|()| ExitCode::SUCCESS),
        Some("kintsugi-check") => crate::kintsugi_check::main(&crate::root()?, &args[1..]).map(|()| ExitCode::SUCCESS),
        Some("volcano-check") => crate::volcano_check::main(&crate::root()?, &args[1..]),
        Some("all-visuals") => all_visuals(&args[1..]),
        Some("app-icon") => crate::app_icon::main(&crate::root()?, args.get(1).map(Path::new)).map(|()| ExitCode::SUCCESS),
        _ => Err("dev <tool>: checks, selftest, timing-selfcheck, time-lyrics, drop-score, drop-rules, drop-reel, encoder-check, kintsugi-check, volcano-check, all-visuals, app-icon, \
                  synth-song, mood, moods, flight, response, listen, dump"
            .into()),
    }
}

/// Revolution's shots in these songs (core::flight): when each is, and how fast the camera is at the most.
fn flight(args: &[String]) -> Result<(), String> {
    let (seed, songs) = match args {
        [flag, seed, songs @ ..] if flag == "--seed" => (seed.parse().map_err(|_| "--seed is a number from 0 to 1")?, songs),
        songs => (0.37, songs),
    };
    if songs.is_empty() {
        return Err("dev flight [--seed 0.37] <song> [<song> ...]".into());
    }
    let root = crate::root()?;
    let cfg = waveform_core::config::load(&root, None, false)?;
    for song in songs {
        let f = waveform_core::cache::features_with(&root, Path::new(song), 60, &cfg)?;
        let drops: Vec<(f64, f64, bool)> = f.events.iter().map(|&(a, b, main)| (a as f64 / 60.0, b as f64 / 60.0, main)).collect();
        let flight = waveform_core::record::Record::of(&f.heard, &drops, seed).flight;
        let [turning, moving, jolt] = flight.fastest();
        println!(
            "{} ({:.0} s, drops {})",
            waveform_core::config::title_of(Path::new(song)),
            f.duration,
            drops.iter().map(|d| format!("{:.0}-{:.0}", d.0, d.1)).collect::<Vec<_>>().join(" ")
        );
        println!("  {}", flight.cues.iter().map(|c| format!("{:.0} {:?}", c.at, c.shot)).collect::<Vec<_>>().join(", "));
        println!(
            "  at the most {turning:.0} degrees and {moving:.2} label radii a second; its pace changes by {jolt:.4} in a tick at the most (over 0.015 is a jolt)"
        );
    }
    Ok(())
}

/// Named arrays in a folder, as numpy reads them (np.fromfile): raw little-endian files, their dtype and shape in index.json.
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

/// `dev dump <song or "synthetic"> <out folder>`: what the analysis works out of one song and what the picture makes of it, as
/// arrays, for a study of a look or of the music with other tools.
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
    let t_lead = std::time::Instant::now();
    let l = h.lead();
    println!("  the lead (voice, notes, side): {:.2} s", t_lead.elapsed().as_secs_f64());
    for (name, v) in [("voice", &l.voice), ("syllable", &l.syllable), ("breath", &l.breath), ("lean", &l.lean)] {
        d.f32(&format!("lead/{name}"), v, &[v.len()])?;
    }
    d.f32("lead/notes", &l.notes.iter().flatten().flatten().copied().collect::<Vec<_>>(), &[l.notes.len(), analysis::lead::NOTES, 4])?;
    d.value("heard/n", h.n.into());
    d.value("heard/n_out", h.n_out.into());
    d.f32("heard/spec", &h.spec, &[h.n_out, analysis::N_BANDS])?;
    d.f32("heard/lows", &h.lows, &[h.n_out, h.lows.len() / h.n_out.max(1)])?;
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
                |s| serde_json::json!({"t": s.t, "main": s.main, "confidence": s.confidence, "reason": s.reason, "tick": s.tick, "end": s.end, "next": s.next, "suggested": s.suggested}),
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

/// waveform-engine dev all-visuals <song> [look,look]: one song, rendered in full in every visual: the channel look ("default")
/// and every world, each a complete video at the quality in config.toml, into output\\all visuals\\<song>\\<nn visual>.mp4. For
/// comparing the visuals on one song. The song's own video and its saved look are not touched.
///
/// A visual keeps its number and its seed from run to run, so a video made again after a change can be compared with the one
/// before and lands on the same file name. New visuals are numbered after the old ones. A legacy visual is made only when it is
/// asked for by name.
fn all_visuals(args: &[String]) -> Result<ExitCode, String> {
    use waveform_core::looks::{Picker, default_look, resolve, visuals};
    use waveform_core::random::Random;
    use waveform_core::{config, mood, scenes};
    use waveform_image::cover;
    // The numbers the first sets were made with (2026-12-08). Never reorder: append.
    const ORDER: [&str; 18] = [
        "emblem",
        "aurora",
        "blob",
        "bokeh",
        "clouds",
        "cubes",
        "eclipse",
        "gridrun",
        "mandala",
        "nebula",
        "ocean",
        "orbit",
        "ridgeline",
        "saturn",
        "skyline",
        "default_v2",
        "default_v3",
        "default_v4",
    ];
    let title = args.first().ok_or("dev all-visuals <song> [look,look]")?;
    let root = crate::root()?;
    let cfg = config::load(&root, None, true)?;
    let song = crate::stage::find_song(&cfg, Some(title), "preview_song")?;
    let man = scenes::manifest(&root)?;
    let mut later: Vec<&str> = visuals(&man).into_iter().filter(|v| !ORDER.contains(v)).collect();
    later.sort_unstable();
    let every: Vec<&str> = ORDER.into_iter().chain(later).collect();
    let mut ids: Vec<String> = every.iter().filter(|v| man.get(v).is_some_and(|m| !m.has_role("legacy"))).map(|v| v.to_string()).collect();
    if let Some(only) = args.get(1) {
        ids = only.split(',').map(|v| resolve(v, &cfg, &man).map(|id| id.unwrap_or_else(|| v.to_owned()))).collect::<Result<_, _>>()?;
    }
    let name = crate::pipeline::title_of(&song);
    let dst = root.join(cfg["output_dir"].as_str().unwrap_or("output")).join("all visuals").join(&name);
    std::fs::create_dir_all(&dst).map_err(|e| format!("{}: {e}", dst.display()))?;
    let f = crate::pipeline::prepare(&root, &song, &cfg)?;
    let feel = mood::place(&mood::measure(&f, cover::lightness(&crate::stage::load_cover(&root, &cfg, &song)?)), &mood::Book::new(&root).scale());
    let picker = Picker::new(&root, &cfg)?;
    for (n, id) in ids.iter().enumerate() {
        let k = every.iter().position(|v| v == id).ok_or_else(|| format!("no visual {id}"))? + 1;
        let shown = if id == default_look(&cfg) { "default" } else { id };
        let out = dst.join(format!("{k:02} {shown}.mp4"));
        let look = picker.choose(&name, !f.drops.is_empty(), &mut serde_json::Map::new(), &mut Random::new(k as u64), Some(feel), Some(id), None)?;
        println!("[{}/{}] {shown}: {}", n + 1, ids.len(), crate::runner::describe(&look));
        let made = crate::pipeline::render_song(&root, &song, &out, &cfg, &f, &look, &mut |_, _| std::time::Duration::ZERO)?;
        println!("      done in {:.0} s -> {}  flash {:.1}/s", made.seconds, out.display(), made.flash);
    }
    println!("{}", dst.display());
    Ok(ExitCode::SUCCESS)
}
