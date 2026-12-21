//! The analysis kept on disk (stviz/preview.py's cache: heard, analysis, kept_drops, features), in the Rust engine's
//! own folder (.cache\analysis-rs) and format. What it hands out is what Python's hands out: a song's listening once
//! per file and trim, its PCM and low-passed copy rounded to float16 (also the first time), and a small file per drop
//! list.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use half::f16;
use serde_json::{Value, json};

use crate::analysis::drops::{Kept, NextStart, Part, Pin, Rules, Sure, drop_part};
use crate::analysis::listen::{Continuous, DropCurves, Heard, listen};
use crate::analysis::project::{Features, project};
use crate::analysis::{RATE, ms_of};
use crate::config;

/// The Rust cache's own version: bump when the analysis changes what it computes (as preview._CACHE_V).
pub const ANALYSIS_V: u32 = 1;
const MAGIC: &[u8; 4] = b"WFH1";
pub const UNUSED_DAYS: u64 = 60;

/// FNV-1a, 64 bits, as hex: the cache's file keys.
fn fnv(s: &str) -> String {
    let h = s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    format!("{h:016x}")
}

/// The song file as it is now: "size:mtime in ns", as Python's `file_id` writes it (a snapshot of the finder's drops
/// holds for this file only).
pub fn file_id(song: &Path) -> std::io::Result<String> {
    let m = std::fs::metadata(song)?;
    let ns = m.modified()?.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    Ok(format!("{}:{ns}", m.len()))
}

pub fn key(song: &Path, extras: &[String]) -> Result<String, String> {
    let resolved = std::fs::canonicalize(song).unwrap_or_else(|_| song.to_path_buf());
    let id = file_id(song).map_err(|e| format!("{}: {e}", song.display()))?;
    Ok(fnv(&format!("{}|{id}|{ANALYSIS_V}|{}", resolved.display(), extras.join("|"))))
}

/// Where a project keeps its analyses.
pub struct Cache {
    dir: PathBuf,
}

fn put_f32(out: &mut Vec<u8>, v: &[f32]) {
    out.extend_from_slice(&(v.len() as u64).to_le_bytes());
    for x in v {
        out.extend_from_slice(&x.to_le_bytes());
    }
}

fn put_f64(out: &mut Vec<u8>, v: &[f64]) {
    out.extend_from_slice(&(v.len() as u64).to_le_bytes());
    for x in v {
        out.extend_from_slice(&x.to_le_bytes());
    }
}

fn put_f16(out: &mut Vec<u8>, v: &[f32]) {
    out.extend_from_slice(&(v.len() as u64).to_le_bytes());
    for x in v {
        out.extend_from_slice(&f16::from_f32(*x).to_bits().to_le_bytes());
    }
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.b.get(self.at..self.at + n)?;
        self.at += n;
        Some(s)
    }

    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }

    fn f64(&mut self) -> Option<f64> {
        Some(f64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }

    fn vf32(&mut self) -> Option<Vec<f32>> {
        let n = self.u64()? as usize;
        Some(self.take(n * 4)?.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
    }

    fn vf64(&mut self) -> Option<Vec<f64>> {
        let n = self.u64()? as usize;
        Some(self.take(n * 8)?.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect())
    }

    fn vf16(&mut self) -> Option<Vec<f32>> {
        let n = self.u64()? as usize;
        Some(self.take(n * 2)?.chunks_exact(2).map(|c| f16::from_bits(u16::from_le_bytes([c[0], c[1]])).to_f32()).collect())
    }
}

/// The samples as the cache keeps them: rounded to float16 (to nearest, ties to even, as numpy's astype).
fn round16(v: &mut [f32]) {
    for x in v {
        *x = f16::from_f32(*x).to_f32();
    }
}

fn encode_heard(h: &Heard) -> Vec<u8> {
    let mut o = Vec::with_capacity(h.pcm.len() * 2 + h.lp.len() * 2 + h.spec.len() * 4 + 4096);
    o.extend_from_slice(MAGIC);
    o.extend_from_slice(&ANALYSIS_V.to_le_bytes());
    o.extend_from_slice(&(h.n as u64).to_le_bytes());
    o.extend_from_slice(&(h.n_out as u64).to_le_bytes());
    o.extend_from_slice(&h.peak.to_le_bytes());
    put_f32(&mut o, &h.spec);
    for k in Continuous::NAMES {
        put_f32(&mut o, h.s.get(k));
    }
    put_f32(&mut o, &h.hits.concat());
    put_f32(&mut o, &h.onsets.concat());
    let secs: Vec<f64> = h.secs.iter().flat_map(|&(a, b)| [a as f64, b as f64]).collect();
    put_f64(&mut o, &secs);
    put_f32(&mut o, &h.drums.concat());
    put_f64(&mut o, &h.curves.pl);
    put_f32(&mut o, &h.curves.bs);
    put_f32(&mut o, &h.curves.sub);
    put_f32(&mut o, &h.curves.air);
    put_f16(&mut o, &h.pcm);
    put_f16(&mut o, &h.lp);
    o
}

fn decode_heard(b: &[u8]) -> Option<Heard> {
    if b.get(..4)? != MAGIC || u32::from_le_bytes(b.get(4..8)?.try_into().ok()?) != ANALYSIS_V {
        return None;
    }
    let mut r = Reader { b, at: 8 };
    let (n, n_out, peak) = (r.u64()? as usize, r.u64()? as usize, r.f64()?);
    let spec = r.vf32()?;
    let mut s = Continuous::default();
    for k in Continuous::NAMES {
        let v = r.vf32()?;
        match k {
            "bass" => s.bass = v,
            "mid" => s.mid = v,
            "high" => s.high = v,
            "level" => s.level = v,
            "energy" => s.energy = v,
            "flow" => s.flow = v,
            _ => s.loud = v,
        }
    }
    let rows = |v: Vec<f32>, w: usize| -> Vec<Vec<f32>> { v.chunks_exact(w).map(<[f32]>::to_vec).collect() };
    let hits = rows(r.vf32()?, 6).into_iter().map(|x| x.try_into().unwrap()).collect();
    let onsets = rows(r.vf32()?, 2).into_iter().map(|x| x.try_into().unwrap()).collect();
    let secs = r.vf64()?.chunks_exact(2).map(|c| (c[0] as usize, c[1] as usize)).collect();
    let drums = rows(r.vf32()?, 4).into_iter().map(|x| x.try_into().unwrap()).collect();
    let curves = DropCurves { pl: r.vf64()?, bs: r.vf32()?, sub: r.vf32()?, air: r.vf32()? };
    let (pcm, lp) = (r.vf16()?, r.vf16()?);
    Some(Heard { n, n_out, spec, s, hits, onsets, secs, drums, curves, pcm, lp, peak })
}

fn pins_key(pins: Option<&[Pin]>) -> String {
    match pins {
        None => "None".into(),
        Some(p) => format!("[{}]", p.iter().map(pin_text).collect::<Vec<_>>().join(",")),
    }
}

/// A pin as the settings hold it, as text (Python's str of it).
pub fn pin_text(p: &Pin) -> String {
    match p {
        Pin::Seconds(v) => crate::analysis::drops::py_float_repr(*v),
        Pin::Text(s) => s.clone(),
    }
}

/// A song's drop list from the settings' JSON (numbers and "61.735 soft").
pub fn pins_of(v: &Value) -> Option<Vec<Pin>> {
    let a = v.as_array()?;
    Some(a.iter().filter_map(|x| x.as_f64().map(Pin::Seconds).or_else(|| x.as_str().map(|s| Pin::Text(s.to_owned())))).collect())
}

fn part_json(p: &Part) -> Value {
    let mut v = json!({
        "drops": p.drops.iter().map(|&(a, b)| json!([a, b])).collect::<Vec<_>>(),
        "rings": p.rings,
        "events": p.events.iter().map(|&(a, b, m)| json!([a, b, m])).collect::<Vec<_>>(),
        "exact": p.exact.iter().map(|&(a, b)| json!([a, b])).collect::<Vec<_>>(),
    });
    if let Some(found) = &p.found {
        v["found"] = Value::Array(
            found
                .iter()
                .map(|s| json!({"t": s.t, "main": s.main, "confidence": s.confidence, "reason": s.reason, "tick": s.tick, "end": s.end, "next": s.next}))
                .collect(),
        );
    }
    v
}

fn static_str(s: &str) -> &'static str {
    // the finder's own reasons and confidences: a small fixed set
    const KNOWN: [&str; 12] = [
        "strong",
        "check",
        "Soft drop or none",
        "A chorus with little bass",
        "Two possible starts",
        "Runs into the next drop",
        "Right after another drop",
        "Main and soft are close",
        "A weak arrival",
        "No clear beat",
        "A return inside a drop: soft or none",
        "A lift inside a drop: soft or none",
    ];
    KNOWN.iter().find(|k| **k == s).copied().unwrap_or("check")
}

fn part_of(v: &Value) -> Option<Part> {
    let pair = |x: &Value| Some((x.get(0)?.as_f64()?, x.get(1)?.as_f64()?));
    let events: Vec<(f64, f64, bool)> =
        v["events"].as_array()?.iter().map(|e| Some((e.get(0)?.as_f64()?, e.get(1)?.as_f64()?, e.get(2)?.as_bool()?))).collect::<Option<_>>()?;
    let exact: Vec<(i64, i64)> = v["exact"].as_array()?.iter().map(|e| Some((e.get(0)?.as_i64()?, e.get(1)?.as_i64()?))).collect::<Option<_>>()?;
    let drops: Vec<(f64, f64)> = v["drops"].as_array()?.iter().map(pair).collect::<Option<_>>()?;
    let rings: Vec<f64> = v["rings"].as_array()?.iter().map(Value::as_f64).collect::<Option<_>>()?;
    let found = match v.get("found") {
        Some(Value::Array(a)) => Some(
            a.iter()
                .map(|f| {
                    Some(Sure {
                        t: f["t"].as_f64()?,
                        main: f["main"].as_bool()?,
                        confidence: static_str(f["confidence"].as_str()?),
                        reason: f["reason"].as_str().map(static_str),
                        tick: f["tick"].as_u64()? as usize,
                        end: f["end"].as_u64()? as usize,
                        next: f["next"].as_u64().map(|x| x as usize),
                    })
                })
                .collect::<Option<Vec<_>>>()?,
        ),
        _ => None,
    };
    Some(Part { drops, rings, events, exact, found })
}

impl Cache {
    pub fn new(root: &Path) -> Cache {
        Cache { dir: root.join(".cache").join("analysis-rs") }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// `heard(song, trim)`: listen() of the song, kept on disk, its PCM and low-passed copy as float16.
    pub fn heard(&self, song: &Path, trim: bool) -> Result<Arc<Heard>, String> {
        self.prune();
        let path = self.dir.join(format!("heard-{}.bin", key(song, &["heard".into(), trim.to_string()])?));
        if let Some(h) = read(&path).and_then(|b| decode_heard(&b)) {
            touch(&path);
            return Ok(Arc::new(h));
        }
        let pcm = waveform_decode(song)?;
        let mut h = listen(&pcm, trim);
        round16(&mut h.pcm);
        round16(&mut h.lp);
        let _ = config::write_atomic(&path, &encode_heard(&h));
        Ok(Arc::new(h))
    }

    /// The drop part of a song for one list (None: the finder's own), kept on disk.
    pub fn part(&self, song: &Path, h: &Heard, pins: Option<&[Pin]>, find: bool, trim: bool, kept: Option<&Kept>) -> Result<Part, String> {
        let kept_key = kept.map(|k| format!("{k:?}")).unwrap_or_default();
        let path = self.dir.join(format!("drops-{}.json", key(song, &[trim.to_string(), find.to_string(), pins_key(pins), kept_key])?));
        if let Some(p) = read(&path).and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| part_of(&v)) {
            touch(&path);
            return Ok(p);
        }
        let p = drop_part(h, pins, find, kept, Rules::default());
        let _ = config::write_atomic(&path, serde_json::to_string(&part_json(&p)).unwrap_or_default().as_bytes());
        Ok(p)
    }

    /// `analysis(song, fps, drops_at, find, trim, kept)`: the song's analysis on a video's frames at fps.
    pub fn analysis(&self, song: &Path, fps: usize, pins: Option<&[Pin]>, find: bool, trim: bool, kept: Option<&Kept>) -> Result<Features, String> {
        let h = self.heard(song, trim)?;
        let part = self.part(song, &h, pins, find, trim, kept)?;
        Ok(project(&h, &part, fps))
    }

    /// Once a run: the analyses nothing has read for UNUSED_DAYS days go, and the half-written files of a run stopped.
    pub fn prune(&self) {
        static DONE: std::sync::Once = std::sync::Once::new();
        DONE.call_once(|| {
            let Ok(entries) = std::fs::read_dir(&self.dir) else { return };
            let now = std::time::SystemTime::now();
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                let age = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| now.duration_since(t).ok()).map_or(0, |d| d.as_secs());
                if ((name.ends_with(".bin") || name.ends_with(".json") || name.ends_with(".png")) && age > UNUSED_DAYS * 86400)
                    || (name.ends_with(".tmp") && age > 86400)
                {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        });
    }
}

fn read(path: &Path) -> Option<Vec<u8>> {
    let mut f = std::fs::File::open(path).ok()?;
    let mut b = Vec::new();
    f.read_to_end(&mut b).ok()?;
    Some(b)
}

/// A file read is marked as used (its modified time), for the pruning.
pub fn touch(path: &Path) {
    if let Ok(f) = std::fs::OpenOptions::new().append(true).open(path) {
        let _ = f.set_modified(std::time::SystemTime::now());
        let _ = (&f).flush();
    }
}

/// The song decoded at SR, interleaved stereo (ffmpeg, as analyze.decode).
fn waveform_decode(song: &Path) -> Result<Vec<f32>, String> {
    let out = std::process::Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(song)
        .args(["-vn", "-ac", "2", "-ar", "48000", "-f", "f32le", "-"])
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("ffmpeg could not be started: {e}"))?;
    if !out.status.success() {
        return Err(format!("ffmpeg could not read {}: {}", song.display(), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(out.stdout.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
}

/// `kept_drops(song, cfg, drops_at)`: the drops of the song's list still the finder's own as it found them (the
/// settings' "found_drops" snapshot), when it was taken of this file at this rate.
pub fn kept_drops(song: &Path, cfg: &Value, pins: Option<&[Pin]>) -> Option<Kept> {
    let pins = pins.filter(|p| !p.is_empty())?;
    let stem = song.file_stem()?.to_string_lossy().into_owned();
    let snap = cfg.get("found_drops").and_then(|f| f.get(&stem)).filter(|s| s.is_object())?;
    if snap.get("rate").and_then(Value::as_i64) != Some(RATE as i64) {
        return None;
    }
    if snap.get("file").and_then(Value::as_str) != Some(file_id(song).ok()?.as_str()) {
        return None;
    }
    let listed: std::collections::HashSet<i64> =
        pins.iter().filter_map(|p| pin_text(p).to_lowercase().replace("soft", "").trim().parse::<f64>().ok()).map(ms_of).collect();
    let mut out = Kept::new();
    for e in snap.get("drops").and_then(Value::as_array).into_iter().flatten() {
        let (Some(t), Some(tick), Some(end)) =
            (e.get("t").and_then(Value::as_f64), e.get("tick").and_then(Value::as_i64), e.get("end").and_then(Value::as_i64))
        else {
            continue;
        };
        if e.get("tick").is_some_and(Value::is_boolean) || e.get("end").is_some_and(Value::is_boolean) {
            continue;
        }
        let next = match e.get("next") {
            None | Some(Value::Null) => None,
            Some(v) if v.is_i64() => Some(NextStart::Tick(v.as_i64().unwrap() as usize)),
            Some(_) => continue,
        };
        let q = ms_of(t);
        if listed.contains(&q) && 0 <= tick && tick < end && (tick as f64 * 1000.0 / RATE as f64).round_ties_even() as i64 == q {
            out.insert(q, (tick as usize, end as usize, next));
        }
    }
    (!out.is_empty()).then_some(out)
}

/// `features(song, fps, pins="config")`: the analysis with the settings in force (config.toml, then user.json).
pub fn features(root: &Path, song: &Path, fps: usize) -> Result<Features, String> {
    features_with(root, song, fps, &config::load(root, None, true)?)
}

/// The analysis with these settings: the song's drop list in them, its kept snapshot, drop finding on or off, trim.
pub fn features_with(root: &Path, song: &Path, fps: usize, cfg: &Value) -> Result<Features, String> {
    let a = Asked::of(song, cfg);
    Cache::new(root).analysis(song, fps, a.pins.as_deref(), a.find, a.trim, a.kept.as_ref())
}

/// What a song's analysis depends on besides its file.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub pins: Option<Vec<Pin>>,
    pub kept: Option<Kept>,
    pub find: bool,
    pub trim: bool,
}

impl Asked {
    pub fn of(song: &Path, cfg: &Value) -> Asked {
        let stem = song.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let pins = cfg.get("drops").and_then(|d| d.get(&stem)).and_then(pins_of);
        Asked {
            kept: kept_drops(song, cfg, pins.as_deref()),
            pins,
            find: cfg["timing"].get("drops").and_then(Value::as_bool).unwrap_or(true),
            trim: cfg["timing"]["trim_silence"].as_bool().unwrap_or(true),
        }
    }

    /// While it is the same, so is the analysis (not the frame rate's: every rate is projected from one analysis).
    pub fn key(&self, song: &Path) -> Result<String, String> {
        key(song, &[format!("{self:?}")])
    }
}
