//! `waveform-engine dev drop-score`: how well the finder does against marks by ear, with its options, its report and its
//! JSON, so that `--compare` shows what a change to the analysis did.
//!
//!   waveform-engine dev drop-score --songs "D:\A" --songs "D:\B" --labels labels.json --out after.json --compare before.json

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use serde_json::{Map, Value, json};
use waveform_core::analysis::drops::{Evidence, Kept, NextStart, Part, Pin, Rules, Sure, drop_part, drops_from, round3};
use waveform_core::analysis::listen::{Heard, listen};
use waveform_core::analysis::project::{Features, drop_mix, project};
use waveform_core::analysis::{RATE, ms_of};
use waveform_core::cache::{Cache, pins_of};
use waveform_core::{config, motion, np};

const AUDIO: [&str; 5] = ["mp4", "m4a", "flac", "mp3", "wav"];
const TOL: f64 = 0.1;
const PROJ_KEYS: [&str; 9] = ["start_off", "end_off", "kind_off", "unexpected", "duplicate", "ring_missing", "ring_duplicate", "ring_unexpected", "impact_off"];
const PIN_KEYS: [&str; 9] = ["rejected", "missing", "duplicate", "unexpected", "kind", "ring_missing", "ring_duplicate", "ring_unexpected", "impact_off"];

fn frame_oracle(q: i64, rate: i64, fps: i64) -> i64 {
    (2 * q * fps + rate).div_euclid(2 * rate)
}

fn round_n(x: f64, n: usize) -> f64 {
    format!("{x:.n$}").parse().unwrap_or(x)
}

/// A list as the settings hold it (73.4 main, "113.0 soft") -> [(seconds, main)], sorted.
fn parse_marks(list: &Value) -> Vec<(f64, bool)> {
    let mut v: Vec<(f64, bool)> = list
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| match x {
                    Value::Number(n) => n.as_f64().map(|t| (t, true)),
                    Value::String(s) => {
                        let l = s.to_lowercase();
                        l.replace("soft", "").trim().parse::<f64>().ok().map(|t| (t, !l.contains("soft")))
                    }
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

fn heldout(title: &str) -> bool {
    // re.sub(r"\s*\(.*?\)", "", title).strip().lower()
    let c: Vec<char> = title.chars().collect();
    let (mut out, mut i) = (String::new(), 0);
    while i < c.len() {
        let mut j = i;
        while j < c.len() && c[j].is_whitespace() {
            j += 1;
        }
        if j < c.len()
            && c[j] == '('
            && let Some(close) = (j + 1..c.len()).find(|&k| c[k] == ')')
        {
            i = close + 1;
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    let group = out.trim().to_lowercase();
    let hex = sha1_smol::Sha1::from(group.as_bytes()).digest().to_string();
    u64::from_str_radix(&hex[..8], 16).unwrap_or(0).is_multiple_of(4)
}

/// One to one, nearest pairs first, within tol seconds (inclusive).
fn matches(preds: &[(f64, bool)], marks: &[(f64, bool)], tol: f64) -> Vec<(usize, usize)> {
    let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
    for (i, p) in preds.iter().enumerate() {
        for (j, m) in marks.iter().enumerate() {
            if (p.0 - m.0).abs() <= tol + 1e-9 {
                pairs.push(((p.0 - m.0).abs(), i, j));
            }
        }
    }
    pairs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let (mut up, mut um, mut out) = (std::collections::HashSet::new(), std::collections::HashSet::new(), Vec::new());
    for (_, i, j) in pairs {
        if !up.contains(&i) && !um.contains(&j) {
            up.insert(i);
            um.insert(j);
            out.push((i, j));
        }
    }
    out
}

fn score(preds: &[(f64, bool)], marks: &[(f64, bool)]) -> Value {
    let pairs = matches(preds, marks, TOL);
    let pm: HashMap<usize, usize> = pairs.iter().copied().collect();
    let mp: HashMap<usize, usize> = pairs.iter().map(|&(i, j)| (j, i)).collect();
    let count = |m: bool, v: &[(f64, bool)]| v.iter().filter(|x| x.1 == m).count();
    let (mut main_found, mut main_ring, mut soft_ok, mut main_extra, mut soft_extra, mut main_as_soft, mut soft_as_main, mut missed, mut false_pos) =
        (0, 0, 0, 0, 0, 0, 0, 0, 0);
    let (mut errors, mut notes): (Vec<f64>, Vec<String>) = (Vec::new(), Vec::new());
    for (j, &(t, main)) in marks.iter().enumerate() {
        let Some(&i) = mp.get(&j) else {
            missed += 1;
            notes.push(format!("missed {} {t:.2}", if main { "main" } else { "soft" }));
            continue;
        };
        let (pt, pmain) = preds[i];
        errors.push(round_n(pt - t, 4));
        if main {
            main_found += 1;
            main_ring += usize::from(pmain);
            if !pmain {
                main_as_soft += 1;
                notes.push(format!("{t:.2} main found soft"));
            }
        } else {
            soft_ok += usize::from(!pmain);
            if pmain {
                soft_as_main += 1;
                notes.push(format!("ring on the soft drop {t:.2}"));
            }
        }
    }
    for (i, &(t, main)) in preds.iter().enumerate() {
        let hit_main = pm.get(&i).is_some_and(|&j| marks[j].1);
        if main && !hit_main {
            main_extra += 1;
        }
        if !main && pm.get(&i).is_none_or(|&j| marks[j].1) {
            soft_extra += 1;
        }
        if !pm.contains_key(&i) {
            false_pos += 1;
            notes.push(format!("{} at {t:.2}, not in the list", if main { "ring" } else { "soft" }));
        }
    }
    json!({"main_marks": count(true, marks), "soft_marks": count(false, marks), "main_preds": count(true, preds), "soft_preds": count(false, preds),
           "main_found": main_found, "main_ring": main_ring, "soft_ok": soft_ok, "main_extra": main_extra, "soft_extra": soft_extra,
           "main_as_soft": main_as_soft, "soft_as_main": soft_as_main, "missed": missed, "false_pos": false_pos, "errors": errors, "notes": notes})
}

fn ring_score(ring_times: &[f64], marks: &[(f64, bool)]) -> Value {
    let mains: Vec<(f64, bool)> = marks.iter().filter(|m| m.1).map(|m| (m.0, true)).collect();
    let rp: Vec<(f64, bool)> = ring_times.iter().map(|&t| (t, true)).collect();
    let pairs = matches(&rp, &mains, TOL);
    json!({"right": pairs.len(), "of": mains.len(), "extra": ring_times.len() - pairs.len()})
}

fn flagged(found: &Value, marks: &[(f64, bool)]) -> Vec<(String, bool, String)> {
    let f = found.as_array().cloned().unwrap_or_default();
    let preds: Vec<(f64, bool)> = f.iter().map(|x| (x["t"].as_f64().unwrap(), x["main"].as_bool().unwrap())).collect();
    let pm: HashMap<usize, usize> = matches(&preds, marks, TOL).into_iter().collect();
    f.iter()
        .enumerate()
        .map(|(i, x)| {
            let right = pm.get(&i).is_some_and(|&j| marks[j].1 == x["main"].as_bool().unwrap());
            (x["confidence"].as_str().unwrap_or("").to_owned(), right, x["reason"].as_str().unwrap_or("").to_owned())
        })
        .collect()
}

fn total(rows: &[&Value]) -> Value {
    let mut out = Map::new();
    if let Some(first) = rows.first() {
        for (k, _) in first.as_object().unwrap() {
            if k != "errors" && k != "notes" {
                out.insert(k.clone(), json!(rows.iter().map(|r| r[k].as_u64().unwrap_or(0)).sum::<u64>()));
            }
        }
    }
    out.insert("errors".into(), json!(rows.iter().flat_map(|r| r["errors"].as_array().cloned().unwrap_or_default()).collect::<Vec<_>>()));
    Value::Object(out)
}

fn table(t: &Value) -> String {
    let e: Vec<f64> = t["errors"]
        .as_array()
        .map(|a| a.iter().map(|x| x.as_f64().unwrap() * 1000.0).collect())
        .filter(|v: &Vec<f64>| !v.is_empty())
        .unwrap_or_else(|| vec![0.0]);
    let worst = e.iter().map(|x| x.abs()).fold(f64::NEG_INFINITY, f64::max);
    let g = |k: &str| t[k].as_u64().unwrap_or(0);
    format!(
        "main found {}/{}, with ring {}/{}, main without a main mark {}; soft right {}/{} (of {} soft predicted); swaps main->soft {}, soft->main {}; missed {}, false {}; error mean {:+.0} ms, median {:+.0}, worst {:.0}",
        g("main_found"),
        g("main_marks"),
        g("main_ring"),
        g("main_marks"),
        g("main_extra"),
        g("soft_ok"),
        g("soft_marks"),
        g("soft_preds"),
        g("main_as_soft"),
        g("soft_as_main"),
        g("missed"),
        g("false_pos"),
        np::mean_f64(&e),
        np::median(&e),
        worst
    )
}

fn ring_frames(f: &Features) -> Vec<i64> {
    motion::hit_table(f, 1.0, 0.0, 0.0).iter().filter(|r| r[2] > 0.0).map(|r| f64::from(r[0]).round_ties_even() as i64).collect()
}

type Src = (usize, usize, bool, String, Option<String>);

fn source_drops(h: &Heard) -> Vec<Src> {
    source_drops_with(h, Rules::default())
}

fn source_drops_with(h: &Heard, rules: Rules) -> Vec<Src> {
    let mut ev = Evidence::new();
    let raw = drops_from(&h.secs, &h.drums, &h.curves, RATE, None, Some(&mut ev), Some(&h.plain()), None, rules);
    raw.into_iter()
        .filter(|d| (d.a as i64) < h.n_out as i64 - 2 * RATE as i64)
        .map(|d| {
            let (c, w) = ev.get(&d.a).copied().unwrap_or((None, None));
            (d.a, d.b.min(h.n_out), d.main, c.unwrap_or("strong").to_owned(), w.map(str::to_owned))
        })
        .collect()
}

fn expected_auto(src: &[Src], fps: i64, n: i64) -> Vec<(i64, i64, bool, Vec<usize>)> {
    let mut s: Vec<&Src> = src.iter().collect();
    s.sort_by(|a, b| (a.0, a.1, a.2, &a.3, &a.4).cmp(&(b.0, b.1, b.2, &b.3, &b.4)));
    let mut out: Vec<(i64, i64, bool, Vec<usize>)> = Vec::new();
    for (i, x) in s.iter().enumerate() {
        let fa = frame_oracle(x.0 as i64, RATE as i64, fps);
        if fa >= n {
            continue;
        }
        let fb = frame_oracle(x.1 as i64, RATE as i64, fps).max(fa + 1).min(n);
        match out.last_mut() {
            Some(last) if last.0 == fa => {
                last.1 = last.1.max(fb);
                last.2 = last.2 || x.2;
                last.3.push(i);
            }
            _ => out.push((fa, fb, x.2, vec![i])),
        }
    }
    out
}

fn counter(v: impl IntoIterator<Item = i64>) -> Vec<(i64, usize)> {
    // insertion-ordered counts (Python's Counter keeps first-seen order)
    let mut out: Vec<(i64, usize)> = Vec::new();
    for x in v {
        match out.iter_mut().find(|e| e.0 == x) {
            Some(e) => e.1 += 1,
            None => out.push((x, 1)),
        }
    }
    out
}

fn output_report(src: &[Src], events: &[(usize, usize, bool)], rings: &[i64], impact: &[f32], fps: i64, n: i64, marks: &[(f64, bool)]) -> Value {
    let preds: Vec<(f64, bool)> = events.iter().map(|e| (e.0 as f64 / fps as f64, e.2)).collect();
    let want = expected_auto(src, fps, n);
    let got: HashMap<i64, (i64, bool)> = events.iter().map(|e| (e.0 as i64, (e.1 as i64, e.2))).collect();
    let starts = counter(events.iter().map(|e| e.0 as i64));
    let rc = counter(rings.iter().copied());
    let rcount = |a: i64| rc.iter().find(|e| e.0 == a).map_or(0, |e| e.1);
    let mains: Vec<i64> = {
        let mut seen = Vec::new();
        for e in events.iter().filter(|e| e.2) {
            if !seen.contains(&(e.0 as i64)) {
                seen.push(e.0 as i64);
            }
        }
        seen
    };
    let mut srt: Vec<&Src> = src.iter().collect();
    srt.sort_by(|a, b| (a.0, a.1, a.2, &a.3, &a.4).cmp(&(b.0, b.1, b.2, &b.3, &b.4)));
    let found: Vec<Value> = events
        .iter()
        .map(|&(a, _, main)| {
            let ids = want.iter().find(|w| w.0 == a as i64).map(|w| w.3.clone()).unwrap_or_default();
            let mut mine: Vec<&Src> = ids.iter().map(|&i| srt[i]).filter(|s| s.2 == main).collect();
            if mine.is_empty() {
                mine = ids.iter().map(|&i| srt[i]).collect();
            }
            let check: Vec<&&Src> = mine.iter().filter(|s| s.3 == "check").collect();
            json!({"t": a as f64 / fps as f64, "main": main, "confidence": if check.is_empty() { "strong" } else { "check" },
                   "reason": check.first().and_then(|s| s.4.clone())})
        })
        .collect();
    let sec = |a: i64| round3(a as f64 / fps as f64);
    let want_starts: Vec<i64> = want.iter().map(|w| w.0).collect();
    let proj = json!({
        "start_off": want.iter().filter(|w| !got.contains_key(&w.0)).map(|w| sec(w.0)).collect::<Vec<_>>(),
        "end_off": want.iter().filter(|w| got.get(&w.0).is_some_and(|g| g.0 != w.1)).map(|w| sec(w.0)).collect::<Vec<_>>(),
        "kind_off": want.iter().filter(|w| got.get(&w.0).is_some_and(|g| g.1 != w.2)).map(|w| sec(w.0)).collect::<Vec<_>>(),
        "unexpected": starts.iter().filter(|s| !want_starts.contains(&s.0)).map(|s| sec(s.0)).collect::<Vec<_>>(),
        "duplicate": starts.iter().filter(|s| s.1 > 1).map(|s| sec(s.0)).collect::<Vec<_>>(),
        "ring_missing": mains.iter().filter(|&&a| rcount(a) == 0).map(|&a| sec(a)).collect::<Vec<_>>(),
        "ring_duplicate": rc.iter().filter(|e| e.1 > 1).map(|e| sec(e.0)).collect::<Vec<_>>(),
        "ring_unexpected": rc.iter().filter(|e| !mains.contains(&e.0)).map(|e| sec(e.0)).collect::<Vec<_>>(),
        "impact_off": starts.iter().filter(|s| (s.0 as usize) < impact.len() && (f64::from(impact[s.0 as usize]) - 1.0).abs() > 1e-6).map(|s| sec(s.0)).collect::<Vec<_>>(),
    });
    let ring_times: Vec<f64> = rings.iter().map(|&a| a as f64 / fps as f64).collect();
    json!({"preds": preds.iter().map(|p| json!([p.0, p.1])).collect::<Vec<_>>(), "found": found, "rings": ring_score(&ring_times, marks), "projection": proj})
}

fn pinned_report(marks: &[(f64, bool)], events: &[(usize, usize, bool)], rings: &[i64], impact: &[f32], fps: i64, lo: i64, hi: i64) -> Value {
    let mut exp: Vec<(i64, bool)> = Vec::new();
    let mut rejected = Vec::new();
    for &(t, main) in marks {
        let ms = ms_of(t);
        if ms <= 0 || !(lo <= frame_oracle(ms, 1000, RATE as i64) && frame_oracle(ms, 1000, RATE as i64) <= hi) {
            rejected.push(round3(t));
            continue;
        }
        let fr = frame_oracle(ms, 1000, fps);
        match exp.iter_mut().find(|e| e.0 == fr) {
            Some(e) => e.1 = e.1 || main,
            None => exp.push((fr, main)),
        }
    }
    let starts = counter(events.iter().map(|e| e.0 as i64));
    let kinds: HashMap<i64, bool> = events.iter().map(|e| (e.0 as i64, e.2)).collect();
    let rc = counter(rings.iter().copied());
    let rcount = |a: i64| rc.iter().find(|e| e.0 == a).map_or(0, |e| e.1);
    let exp_get = |a: i64| exp.iter().find(|e| e.0 == a).map(|e| e.1);
    let sec = |a: i64| round3(a as f64 / fps as f64);
    let mut out = json!({
        "marks": marks.len(), "expected": exp.len(), "rejected": rejected,
        "missing": exp.iter().filter(|e| !starts.iter().any(|s| s.0 == e.0)).map(|e| sec(e.0)).collect::<Vec<_>>(),
        "duplicate": starts.iter().filter(|s| s.1 > 1).map(|s| sec(s.0)).collect::<Vec<_>>(),
        "unexpected": starts.iter().filter(|s| exp_get(s.0).is_none()).map(|s| sec(s.0)).collect::<Vec<_>>(),
        "kind": exp.iter().filter(|e| kinds.get(&e.0).is_some_and(|k| *k != e.1)).map(|e| sec(e.0)).collect::<Vec<_>>(),
        "ring_missing": exp.iter().filter(|e| e.1 && rcount(e.0) == 0).map(|e| sec(e.0)).collect::<Vec<_>>(),
        "ring_duplicate": rc.iter().filter(|e| e.1 > 1).map(|e| sec(e.0)).collect::<Vec<_>>(),
        "ring_unexpected": rc.iter().filter(|e| exp_get(e.0) != Some(true)).map(|e| sec(e.0)).collect::<Vec<_>>(),
        "impact_off": exp.iter().filter(|e| (e.0 as usize) < impact.len() && (f64::from(impact[e.0 as usize]) - 1.0).abs() > 1e-6).map(|e| sec(e.0)).collect::<Vec<_>>(),
        "ends": events.iter().map(|e| json!([sec(e.0 as i64), sec(e.1 as i64)])).collect::<Vec<_>>(),
    });
    let clean = !PIN_KEYS.iter().any(|k| out[*k].as_array().is_some_and(|a| !a.is_empty()));
    out["clean"] = json!(clean);
    out
}

/// What the editor saves when it keeps the finder's drops: the list as the settings write it and the snapshot.
fn editor_entries(part: &Part) -> (Vec<Pin>, Kept) {
    let (mut entries, mut kept) = (Vec::new(), Kept::new());
    for f in part.found.iter().flatten().filter(|f| !f.suggested) {
        let q = ms_of(f.t);
        let s = format!("{:.3}", q as f64 / 1000.0);
        entries.push(if f.main {
            Pin::Seconds(q as f64 / 1000.0)
        } else {
            Pin::Text(format!("{} soft", if s.ends_with('0') { &s[..s.len() - 1] } else { &s }))
        });
        kept.insert(q, (f.tick, f.end, f.next.map(NextStart::Tick)));
    }
    (entries, kept)
}

fn approval_report(cache: &Cache, path: &Path, h: &Arc<Heard>, auto: &Part, fps: usize, trim: bool) -> Result<Value, String> {
    let (entries, kept) = editor_entries(auto);
    let fa = project(h, auto, fps);
    cache.analysis(path, fps, Some(&entries), true, trim, Some(&kept))?; // written to the cache ...
    let fb = cache.analysis(path, fps, Some(&entries), true, trim, Some(&kept))?; // ... and read back
    let mut diffs: Vec<&str> = Vec::new();
    if fa.events != fb.events {
        diffs.push("frames");
    }
    for k in ["drop", "impact", "build"] {
        if fa.get(k) != fb.get(k) {
            diffs.push(k);
        }
    }
    let rows = |f: &Features| -> Vec<[f32; 3]> { motion::hit_table(f, 1.0, 0.0, 0.0).iter().map(|r| [r[0], r[1], r[2]]).collect() };
    if rows(&fa) != rows(&fb) {
        diffs.push("rings and kicks");
    }
    if drop_mix(&fa, 0.35, 12.0) != drop_mix(&fb, 0.35, 12.0) {
        diffs.push("scene mix");
    }
    let plain = project(h, &drop_part(h, Some(&entries), true, None, Rules::default()), fps);
    let f = fps as f64;
    let without: Vec<Value> = fa
        .events
        .iter()
        .zip(&plain.events)
        .filter(|(x, y)| (x.0, x.1) != (y.0, y.1))
        .map(|(x, y)| json!([round3(x.0 as f64 / f), round3(x.1 as f64 / f), round3(y.1 as f64 / f)]))
        .collect();
    Ok(json!({"same": diffs.is_empty(), "diffs": diffs, "without": without}))
}

fn problems(r: &Value, keys: &[&str]) -> Vec<String> {
    keys.iter()
        .filter_map(|k| {
            let a = r[*k].as_array()?;
            (!a.is_empty()).then(|| format!("{k} {}", a.iter().map(|x| format!("{:.3}", x.as_f64().unwrap_or(f64::NAN))).collect::<Vec<_>>().join(", ")))
        })
        .collect()
}

struct Args {
    songs: Vec<PathBuf>,
    settings: Option<PathBuf>,
    labels: Option<PathBuf>,
    fps: Vec<usize>,
    only: Option<String>,
    out: Option<PathBuf>,
    compare: Option<PathBuf>,
    no_pinned: bool,
    fresh: bool,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut a = Args { songs: vec![], settings: None, labels: None, fps: vec![60, 30], only: None, out: None, compare: None, no_pinned: false, fresh: false };
    let mut it = args.iter();
    while let Some(x) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| format!("{x} needs a value"));
        match x.as_str() {
            "--songs" => a.songs.push(PathBuf::from(val()?)),
            "--settings" => a.settings = Some(PathBuf::from(val()?)),
            "--labels" => a.labels = Some(PathBuf::from(val()?)),
            "--fps" => {
                a.fps = val()?.split(',').filter(|s| !s.trim().is_empty()).map(|s| s.trim().parse().map_err(|_| "--fps 60,30")).collect::<Result<_, _>>()?
            }
            "--only" => a.only = Some(val()?),
            "--out" => a.out = Some(PathBuf::from(val()?)),
            "--compare" => a.compare = Some(PathBuf::from(val()?)),
            "--no-pinned" => a.no_pinned = true,
            "--fresh" => a.fresh = true,
            other => return Err(format!("drop-score: unknown option {other}")),
        }
    }
    Ok(a)
}

pub fn main(args: &[String]) -> Result<ExitCode, String> {
    let a = parse(args)?;
    let root = crate::root()?;
    let cfg = config::load(&root, None, false)?;
    let folders: Vec<PathBuf> = if a.songs.is_empty() { vec![PathBuf::from(cfg["songs_dir"].as_str().unwrap_or(""))] } else { a.songs.clone() };
    let labels: Value = match &a.labels {
        Some(p) if p.is_file() => serde_json::from_str(&std::fs::read_to_string(p).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?,
        _ => {
            let base = cfg.get("drops").cloned().unwrap_or(json!({}));
            let mut combined = base.clone();
            if let Some(s) = &a.settings {
                let user: Value = serde_json::from_str(&std::fs::read_to_string(s).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
                if let (Some(c), Some(d)) = (combined.as_object_mut(), user.get("drops").and_then(Value::as_object)) {
                    for (k, v) in d {
                        c.insert(k.clone(), v.clone());
                    }
                }
            }
            let l = json!({"config": base, "combined": combined});
            if let Some(p) = &a.labels {
                std::fs::write(p, serde_json::to_string_pretty(&l).unwrap()).map_err(|e| e.to_string())?;
            }
            l
        }
    };
    let mut titles: Vec<String> = labels["combined"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    if let Some(only) = &a.only {
        let want: Vec<String> = only.split(',').map(|s| s.trim().to_lowercase()).collect();
        titles.retain(|t| want.contains(&t.to_lowercase()));
    }
    titles.sort();
    let files: Vec<PathBuf> = folders
        .iter()
        .filter(|d| d.is_dir())
        .flat_map(|d| {
            let mut v: Vec<PathBuf> = std::fs::read_dir(d).into_iter().flatten().filter_map(|e| e.ok().map(|e| e.path())).collect();
            v.sort();
            v
        })
        .filter(|p| p.extension().and_then(|x| x.to_str()).is_some_and(|x| AUDIO.contains(&x.to_lowercase().as_str())))
        .collect();
    let (mut found, mut missing, mut ambiguous): (BTreeMap<String, PathBuf>, Vec<String>, Vec<String>) = (BTreeMap::new(), vec![], vec![]);
    for t in &titles {
        let hits: Vec<&PathBuf> = files.iter().filter(|p| p.file_stem().is_some_and(|s| s.to_string_lossy().to_lowercase() == t.to_lowercase())).collect();
        match hits.len() {
            0 => missing.push(t.clone()),
            1 => {
                found.insert(t.clone(), hits[0].clone());
            }
            _ => ambiguous.push(t.clone()),
        }
    }
    let dash = |v: &[String]| if v.is_empty() { "-".to_owned() } else { v.join(", ") };
    println!("{} songs found; missing {}: {}; ambiguous {}: {}", found.len(), missing.len(), dash(&missing), ambiguous.len(), dash(&ambiguous));
    if found.is_empty() {
        eprintln!("no song matched: nothing scored");
        return Ok(ExitCode::from(1));
    }
    let trim = cfg["timing"]["trim_silence"].as_bool().unwrap_or(true);
    let marks = |kind: &str, title: &str| -> Vec<(f64, bool)> { labels[kind].get(title).map(parse_marks).unwrap_or_default() };
    let cache = Cache::new(&root);
    let mut songs = Map::new();
    let mut seconds = Map::new();
    for (title, path) in &found {
        let t0 = std::time::Instant::now();
        let h: Arc<Heard> = if a.fresh { Arc::new(listen(&waveform_media::decode(&path.to_string_lossy())?, trim)) } else { cache.heard(path, trim)? };
        let mut row = Map::new();
        row.insert("heldout".into(), json!(heldout(title)));
        let src = source_drops(&h);
        let preds: Vec<(f64, bool)> = src.iter().map(|s| (s.0 as f64 / RATE as f64, s.2)).collect();
        let mut source = json!({
            "preds": preds.iter().map(|p| json!([p.0, p.1])).collect::<Vec<_>>(),
            "found": src.iter().map(|s| json!({"t": s.0 as f64 / RATE as f64, "main": s.2, "confidence": s.3, "reason": s.4})).collect::<Vec<_>>(),
        });
        for k in ["config", "combined"] {
            source[k] = score(&preds, &marks(k, title));
        }
        row.insert("source".into(), source);
        let auto = drop_part(&h, None, true, None, Rules::default());
        let pins = labels["combined"].get(title).and_then(|v| pins_of(v).ok().flatten());
        let pinned = if a.no_pinned { None } else { Some(drop_part(&h, pins.as_deref(), true, None, Rules::default())) };
        // What a picture has of them: all but the soft drops it only suggests (Sure::suggested), which are counted apart.
        let (drawn, only): (Vec<&Sure>, Vec<&Sure>) = auto.found.iter().flatten().partition(|s| !s.suggested);
        let drawn: Vec<Src> = drawn.iter().map(|s| (s.tick, s.end, s.main, s.confidence.to_owned(), s.reason.map(str::to_owned))).collect();
        let told: Vec<(f64, bool)> = only.iter().map(|s| (s.tick as f64 / RATE as f64, false)).collect();
        let soft_marks: Vec<(f64, bool)> = marks("combined", title).into_iter().filter(|m| !m.1).collect();
        row.insert("suggested".into(), json!({"of": told.len(), "right": matches(&told, &soft_marks, TOL).len()}));
        for &fps in &a.fps {
            let f = project(&h, &auto, fps);
            let n = frame_oracle(h.n_out as i64, RATE as i64, fps as i64).max(1);
            let mut o = output_report(&drawn, &f.events, &ring_frames(&f), f.get("impact"), fps as i64, n, &marks("combined", title));
            let op: Vec<(f64, bool)> = o["preds"].as_array().unwrap().iter().map(|p| (p[0].as_f64().unwrap(), p[1].as_bool().unwrap())).collect();
            for k in ["config", "combined"] {
                // (a soft drop it suggests is not missed)
                let all = marks(k, title);
                let seen: Vec<usize> = matches(&told, &all, TOL).into_iter().map(|m| m.1).collect();
                let left: Vec<(f64, bool)> = all.iter().enumerate().filter(|(j, m)| m.1 || !seen.contains(j)).map(|(_, m)| *m).collect();
                o[k] = score(&op, &left);
            }
            if auto.found.as_ref().is_some_and(|f| !f.is_empty()) {
                o["approval"] = approval_report(&cache, path, &h, &auto, fps, trim)?;
            }
            if let Some(p) = &pinned {
                let g = project(&h, p, fps);
                o["pinned"] =
                    pinned_report(&marks("combined", title), &g.events, &ring_frames(&g), g.get("impact"), fps as i64, 0, h.n_out as i64 - 2 * RATE as i64 - 1);
            }
            row.insert(fps.to_string(), o);
        }
        seconds.insert(title.clone(), json!(round_n(t0.elapsed().as_secs_f64(), 2)));
        let src_notes: Vec<String> = row["source"]["combined"]["notes"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_owned()).collect();
        let mut parts = vec![format!("source: {}", if src_notes.is_empty() { "ok".to_owned() } else { src_notes.join("; ") })];
        for &fps in &a.fps {
            let o = &row[&fps.to_string()];
            let mut only: Vec<String> =
                o["combined"]["notes"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_owned()).filter(|n| !src_notes.contains(n)).collect();
            only.sort();
            only.dedup();
            let proj = problems(&o["projection"], &PROJ_KEYS);
            if only.is_empty() && proj.is_empty() {
                parts.push(format!("{fps}: same"));
            } else {
                let mut bits = Vec::new();
                if !only.is_empty() {
                    bits.push(format!("frames: {}", only.join("; ")));
                }
                if !proj.is_empty() {
                    bits.push(format!("projection: {}", proj.join("; ")));
                }
                parts.push(format!("{fps}: {}", bits.join("; ")));
            }
            if !a.no_pinned && !o["pinned"]["clean"].as_bool().unwrap_or(true) {
                parts.push(format!("{fps} pinned: {}", problems(&o["pinned"], &PIN_KEYS).join("; ")));
            }
            if o.get("approval").is_some_and(|ap| !ap["same"].as_bool().unwrap_or(true)) {
                parts.push(format!(
                    "{fps} approval changes: {}",
                    o["approval"]["diffs"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect::<Vec<_>>().join(", ")
                ));
            }
        }
        let clean = parts.iter().all(|p| p.ends_with("ok") || p.ends_with("same"));
        println!("{} {:<28} {}", if clean { "  " } else { "!!" }, title, parts.join(" | "));
        songs.insert(title.clone(), Value::Object(row));
    }
    println!();
    type Split = (&'static str, fn(&Value) -> bool);
    let splits: [Split; 3] = [("all", |_| true), ("tuning", |r| !r["heldout"].as_bool().unwrap()), ("held-out", |r| r["heldout"].as_bool().unwrap())];
    for kind in ["config", "combined"] {
        for (part, keep) in &splits {
            let rows: Vec<&Value> = songs.values().filter(|r| keep(r)).map(|r| &r["source"][kind]).collect();
            if !rows.is_empty() {
                println!("source  {kind:<8} {part:<8} {:>2} songs: {}", rows.len(), table(&total(&rows)));
            }
        }
    }
    for (part, keep) in &splits[1..] {
        let fl: Vec<(String, bool, String)> =
            songs.iter().filter(|(_, r)| keep(r)).flat_map(|(t, r)| flagged(&r["source"]["found"], &marks("combined", t))).collect();
        for c in ["strong", "check"] {
            let got: Vec<&(String, bool, String)> = fl.iter().filter(|x| x.0 == c).collect();
            let mut reasons: Vec<&str> = got.iter().map(|x| x.2.as_str()).collect();
            reasons.sort();
            reasons.dedup();
            println!(
                "source  {part:<8} {c:<6}: {} of {} wrong{}",
                got.iter().filter(|x| !x.1).count(),
                got.len(),
                if c == "check" && !got.is_empty() { format!("  ({})", reasons.join(", ")) } else { String::new() }
            );
        }
    }
    let told = |k: &str| songs.values().map(|r| r["suggested"][k].as_u64().unwrap_or(0)).sum::<u64>();
    println!("soft drops suggested, not drawn until they are put on a song's list: {} of {} right", told("right"), told("of"));
    println!();
    for &fps in &a.fps {
        let key = fps.to_string();
        for kind in ["config", "combined"] {
            let rows: Vec<&Value> = songs.values().map(|r| &r[&key][kind]).collect();
            println!("{fps:>2} fps   {kind:<8} all      {:>2} songs: {}", rows.len(), table(&total(&rows)));
        }
        let rs: Vec<&Value> = songs.values().map(|r| &r[&key]["rings"]).collect();
        let sum = |k: &str| rs.iter().map(|x| x[k].as_u64().unwrap_or(0)).sum::<u64>();
        println!("{fps:>2} fps   rings, from the ring rows: {}/{} main marks with a ring, {} rings without a main mark", sum("right"), sum("of"), sum("extra"));
        let pr: Vec<String> = PROJ_KEYS
            .iter()
            .map(|k| format!("{} {}", songs.values().map(|r| r[&key]["projection"][*k].as_array().map_or(0, Vec::len)).sum::<usize>(), k.replace('_', " ")))
            .collect();
        println!("{fps:>2} fps   projection (oracle): {}", pr.join(", "));
        let mut lost = Vec::new();
        for (t, r) in &songs {
            let src_notes: Vec<&str> = r["source"]["combined"]["notes"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
            let mut notes: Vec<&str> =
                r[&key]["combined"]["notes"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).filter(|n| !src_notes.contains(n)).collect();
            notes.sort();
            notes.dedup();
            for n in notes.iter().filter(|n| n.starts_with("missed")) {
                lost.push(format!("{t} {}", n.split_whitespace().last().unwrap_or("")));
            }
        }
        println!("{fps:>2} fps   output-only misses (the frame grid, not the finder): {}", if lost.is_empty() { "none".to_owned() } else { lost.join(", ") });
        let fl: Vec<(String, bool, String)> = songs.iter().flat_map(|(t, r)| flagged(&r[&key]["found"], &marks("combined", t))).collect();
        println!(
            "{fps:>2} fps   confidence: {}",
            ["strong", "check"]
                .iter()
                .map(|c| format!("{c} {} of {} wrong", fl.iter().filter(|x| x.0 == *c && !x.1).count(), fl.iter().filter(|x| x.0 == *c).count()))
                .collect::<Vec<_>>()
                .join("; ")
        );
        let ap: Vec<(&String, &Value)> = songs.iter().filter(|(_, r)| r[&key].get("approval").is_some()).map(|(t, r)| (t, &r[&key]["approval"])).collect();
        if !ap.is_empty() {
            let wo: Vec<(&String, &Value)> = ap
                .iter()
                .flat_map(|(t, r)| r["without"].as_array().unwrap().iter().map(move |x| (*t, x)))
                .filter(|(_, x)| (x[1].as_f64().unwrap() - x[2].as_f64().unwrap()).abs() > 0.5)
                .collect();
            println!(
                "{fps:>2} fps   approval: {} of {} songs draw the finder's drops kept as found exactly as found; with no snapshot {} drops would change, {} ends by over 0.5 s{}",
                ap.iter().filter(|(_, r)| r["same"].as_bool().unwrap()).count(),
                ap.len(),
                ap.iter().map(|(_, r)| r["without"].as_array().unwrap().len()).sum::<usize>(),
                wo.len(),
                if wo.is_empty() {
                    String::new()
                } else {
                    format!(
                        ": {}",
                        wo.iter().map(|(t, x)| format!("{t} {:.3} -> {:.3}", x[1].as_f64().unwrap(), x[2].as_f64().unwrap())).collect::<Vec<_>>().join(", ")
                    )
                }
            );
        }
        if !a.no_pinned {
            let p: Vec<&Value> = songs.values().map(|r| &r[&key]["pinned"]).collect();
            let s = |k: &str| p.iter().map(|x| x[k].as_u64().unwrap_or(0)).sum::<u64>();
            println!(
                "{fps:>2} fps   pinned: {} marks ({} frames after merging): {}; {} of {} songs clean",
                s("marks"),
                s("expected"),
                PIN_KEYS
                    .iter()
                    .map(|k| format!("{} {}", p.iter().map(|x| x[*k].as_array().map_or(0, Vec::len)).sum::<usize>(), k.replace('_', " ")))
                    .collect::<Vec<_>>()
                    .join(", "),
                p.iter().filter(|x| x["clean"].as_bool().unwrap_or(false)).count(),
                p.len()
            );
        }
        println!();
    }
    if let Some(c) = a.compare.as_ref().filter(|c| c.is_file()) {
        let old: Value = serde_json::from_str(&std::fs::read_to_string(c).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        println!("Changed since {}", c.display());
        for (title, row) in &songs {
            let Some(before) = old["songs"].get(title) else { continue };
            let keys: Vec<String> = std::iter::once("source".to_owned()).chain(a.fps.iter().map(usize::to_string)).collect();
            for key in keys {
                if before.get(&key).and_then(|b| b.get("combined")).is_none() {
                    continue;
                }
                let (o, n) = (&before[&key]["combined"]["notes"], &row[&key]["combined"]["notes"]);
                let join = |v: &Value| {
                    let s: Vec<&str> = v.as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
                    if s.is_empty() { "ok".to_owned() } else { s.join("; ") }
                };
                if o != n {
                    println!("   {title} {key}: {}  ->  {}", join(o), join(n));
                }
                for k in ["projection", "pinned"] {
                    if let (Some(b), Some(r)) = (before[&key].get(k), row[&key].get(k)) {
                        let keys: &[&str] = if k == "projection" { &PROJ_KEYS } else { &PIN_KEYS };
                        let (bo, bn) = (problems(b, keys), problems(r, keys));
                        if bo != bn {
                            println!(
                                "   {title} {key} {k}: {}  ->  {}",
                                if bo.is_empty() { "ok".into() } else { bo.join("; ") },
                                if bn.is_empty() { "ok".into() } else { bn.join("; ") }
                            );
                        }
                        if k == "pinned" && b["ends"] != r["ends"] {
                            let moved: Vec<String> = b["ends"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .zip(r["ends"].as_array().unwrap())
                                .filter(|(x, y)| x != y)
                                .take(6)
                                .map(|(x, y)| format!("{x} -> {y}"))
                                .collect();
                            println!("   {title} {key} pinned ends: {}", moved.join(", "));
                        }
                    }
                }
            }
        }
    }
    if let Some(out) = &a.out {
        let result = json!({"labels": labels, "missing": missing, "ambiguous": ambiguous, "songs": songs, "seconds": seconds, "rates": a.fps});
        std::fs::write(out, serde_json::to_string_pretty(&result).unwrap()).map_err(|e| e.to_string())?;
    }
    Ok(ExitCode::SUCCESS)
}

/// `waveform-engine dev drop-rules --songs A --songs B --labels labels.json [--out rules.json]`:
/// what each of the finder's optional rules does, every rule switched off in turn.
pub fn rules_main(args: &[String]) -> Result<ExitCode, String> {
    let (mut songs, mut labels_path, mut out) = (Vec::new(), None, None);
    let mut it = args.iter();
    while let Some(x) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| format!("{x} needs a value"));
        match x.as_str() {
            "--songs" => songs.push(PathBuf::from(val()?)),
            "--labels" => labels_path = Some(PathBuf::from(val()?)),
            "--out" => out = Some(PathBuf::from(val()?)),
            other => return Err(format!("drop-rules: unknown option {other}")),
        }
    }
    let labels_path = labels_path.ok_or("drop-rules needs --labels")?;
    let labels: Value = serde_json::from_str(&std::fs::read_to_string(&labels_path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let marks: BTreeMap<String, Vec<(f64, bool)>> =
        labels["combined"].as_object().ok_or("labels: combined")?.iter().map(|(t, v)| (t.clone(), parse_marks(v))).collect();
    let root = crate::root()?;
    let cfg = config::load(&root, None, false)?;
    let trim = cfg["timing"]["trim_silence"].as_bool().unwrap_or(true);
    let files: Vec<PathBuf> = songs
        .iter()
        .filter(|d| d.is_dir())
        .flat_map(|d| {
            let mut v: Vec<PathBuf> = std::fs::read_dir(d).into_iter().flatten().filter_map(|e| e.ok().map(|e| e.path())).collect();
            v.sort();
            v
        })
        .filter(|p| p.extension().and_then(|x| x.to_str()).is_some_and(|x| AUDIO.contains(&x.to_lowercase().as_str())))
        .collect();
    let cache = Cache::new(&root);
    let mut heards: BTreeMap<String, Arc<Heard>> = BTreeMap::new();
    let mut missing = Vec::new();
    for t in marks.keys() {
        let hits: Vec<&PathBuf> = files.iter().filter(|p| p.file_stem().is_some_and(|s| s.to_string_lossy().to_lowercase() == t.to_lowercase())).collect();
        match hits.len() {
            0 => missing.push(t.clone()),
            1 => {
                heards.insert(t.clone(), cache.heard(hits[0], trim)?);
            }
            _ => {}
        }
    }
    println!("{} songs; missing {}", heards.len(), if missing.is_empty() { "-".to_owned() } else { missing.join(", ") });
    type Preds = BTreeMap<String, Vec<(f64, bool, String, Option<String>)>>;
    let run = |rules: Rules| -> (Value, Preds) {
        let mut rows = Vec::new();
        let mut preds = Preds::new();
        for (t, h) in &heards {
            let src = source_drops_with(h, rules);
            let p: Vec<(f64, bool)> = src.iter().map(|s| (s.0 as f64 / RATE as f64, s.2)).collect();
            preds.insert(t.clone(), src.iter().map(|s| (round3(s.0 as f64 / RATE as f64), s.2, s.3.clone(), s.4.clone())).collect());
            rows.push(score(&p, marks.get(t).map_or(&[][..], |m| &m[..])));
        }
        let refs: Vec<&Value> = rows.iter().collect();
        (total(&refs), preds)
    };
    let confidence = |preds: &Preds| -> BTreeMap<String, (usize, usize)> {
        let mut out: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        for (t, ps) in preds {
            let found = Value::Array(ps.iter().map(|p| json!({"t": p.0, "main": p.1, "confidence": p.2, "reason": p.3})).collect());
            for (c, ok, _) in flagged(&found, marks.get(t).map_or(&[][..], |m| &m[..]))
                .into_iter()
                .zip(found.as_array().unwrap())
                .map(|(fl, f)| (format!("{} {}", if f["main"].as_bool().unwrap() { "main" } else { "soft" }, fl.0), fl.1, ()))
            {
                let e = out.entry(c).or_default();
                e.0 += usize::from(ok);
                e.1 += 1;
            }
        }
        out
    };
    let (base_total, base_preds) = run(Rules::default());
    let mut report = Map::new();
    let conf = confidence(&base_preds);
    report.insert(
        "all rules".into(),
        json!({"total": base_total, "confidence": conf.iter().map(|(k, v)| (k.clone(), json!([v.0, v.1]))).collect::<Map<_, _>>()}),
    );
    println!("{:<16} {}", "all rules", table(&base_total));
    type Off = (&'static str, fn(&mut Rules));
    let offs: [Off; 10] = [
        ("ARRIVAL_ONSET", |r| r.arrival_onset = false),
        ("NEW_GAP", |r| r.new_gap = 8.0),
        ("SOFT_RETURNS", |r| r.soft_returns = false),
        ("CHORUS_REPEAT", |r| r.chorus_repeat = false),
        ("RETURNS_INSIDE", |r| r.returns_inside = false),
        ("PRE_DARK", |r| r.pre_dark = f64::INFINITY),
        ("PLATEAU_ARRIVAL", |r| r.plateau_arrival = false),
        ("LIFTS", |r| r.lifts = false),
        ("PICKUPS", |r| r.pickups = false),
        ("BARS", |r| r.bars = false),
    ];
    for (name, off) in offs {
        let mut rules = Rules::default();
        off(&mut rules);
        let (tot, preds) = run(rules);
        let drops = |p: &Preds, t: &str| -> Vec<(f64, bool)> {
            let mut v: Vec<(f64, bool)> = p.get(t).map(|x| x.iter().map(|y| (y.0, y.1)).collect()).unwrap_or_default();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            v.dedup();
            v
        };
        let right = |t: &str, x: &(f64, bool)| marks.get(t).is_some_and(|m| m.iter().any(|&(mt, mm)| (x.0 - mt).abs() <= TOL + 1e-9 && x.1 == mm));
        let mut made = Vec::new();
        let mut took = Vec::new();
        for t in heards.keys() {
            let (b, r) = (drops(&base_preds, t), drops(&preds, t));
            for x in b.iter().filter(|x| !r.contains(x)) {
                made.push((t.clone(), x.0, if x.1 { "main" } else { "soft" }, if right(t, x) { "right" } else { "not in the list" }));
            }
            for x in r.iter().filter(|x| !b.contains(x)) {
                took.push((t.clone(), x.0, if x.1 { "main" } else { "soft" }, if right(t, x) { "right" } else { "not in the list" }));
            }
        }
        println!("{:<16} {}", format!("{name} off"), table(&tot));
        for (t, x, k, v) in &made {
            println!("      with the rule only: {t} {x:.2} {k} ({v})");
        }
        for (t, x, k, v) in &took {
            println!("      without it only:    {t} {x:.2} {k} ({v})");
        }
        report.insert(name.into(), json!({"total": tot, "with_rule_only": made.iter().map(|m| json!([m.0, m.1, m.2, m.3])).collect::<Vec<_>>(), "without_rule_only": took.iter().map(|m| json!([m.0, m.1, m.2, m.3])).collect::<Vec<_>>()}));
    }
    println!("\nconfidence, all rules on (right = matched to a mark of its own kind):");
    for (k, (ok, n)) in &conf {
        println!("   {k:<12} {:>2} of {n:>2} wrong", n - ok);
    }
    let e: Vec<f64> = base_total["errors"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap() * 1000.0).collect();
    let abs: Vec<f64> = e.iter().map(|x| x.abs()).collect();
    println!(
        "signed timing error of matched drops: mean {:+.1} ms, median {:+.1}, 90% within {:.0} ms",
        np::mean_f64(&e),
        np::median(&e),
        np::percentile(&abs, 90.0)
    );
    if let Some(o) = out {
        std::fs::write(o, serde_json::to_string_pretty(&Value::Object(report)).unwrap()).map_err(|e| e.to_string())?;
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use waveform_core::analysis::listen::listen;
    use waveform_core::analysis::project::project;
    use waveform_core::analysis::synth_song;

    /// The checks (docs/AUDIO_TIMING_REVIEW.md 1) are clean on the engine's own drops, and each one fails when its own fault is put
    /// in: a pin gone, an impact a frame late, a ring twice, a mark the engine refuses, Draft's event a frame off while its source
    /// time stays. A mark that goes missing never shrinks the count.
    #[test]
    fn every_fault_is_seen() {
        let h = Arc::new(listen(&synth_song(), true)); // kicks every 0.5 s from 1.0 s, loud from 20 to 40 s
        let (marks, hi) = ([(21.0, true), (30.5, false)], h.n_out as i64 - 2 * RATE as i64 - 1);
        let oracle = [(3842, 240, 60), (4991, 60, 30), (83183, 1000, 30), (64050, 1000, 60), (64050, 1000, 30), (61733, 1000, 60)];
        assert_eq!(oracle.map(|(q, r, fps)| frame_oracle(q, r, fps)), [961, 2496, 2495, 3843, 1922, 3704]);
        let list = [Pin::Text("21.0".into()), Pin::Text("30.5 soft".into())];
        for fps in [30usize, 60] {
            let f = project(&h, &drop_part(&h, Some(&list), true, None, Rules::default()), fps);
            let (rings, impact) = (ring_frames(&f), f.get("impact").to_vec());
            let report = |marks: &[(f64, bool)], events: &[(usize, usize, bool)], rings: &[i64], impact: &[f32]| {
                pinned_report(marks, events, rings, impact, fps as i64, 0, hi)
            };
            let ok = report(&marks, &f.events, &rings, &impact);
            assert_eq!((&ok["clean"], &ok["marks"], &ok["expected"]), (&json!(true), &json!(2), &json!(2)));
            let gone = report(&marks, &f.events[1..], &rings, &impact);
            assert_eq!((&gone["clean"], &gone["marks"], &gone["missing"]), (&json!(false), &json!(2), &json!([21.0])));
            let mut late = impact.clone();
            late.rotate_right(1);
            assert_eq!(report(&marks, &f.events, &rings, &late)["impact_off"], json!([21.0, 30.5]));
            assert_eq!(report(&marks, &f.events, &[&rings[..], &rings[..1]].concat(), &impact)["ring_duplicate"], json!([21.0]));
            let all_main: Vec<(usize, usize, bool)> = f.events.iter().map(|e| (e.0, e.1, true)).collect();
            assert_eq!(report(&marks, &all_main, &rings, &impact)["kind"], json!([30.5]));
            let after = report(&[&marks[..], &[((hi + 1) as f64 / RATE as f64, true)]].concat(), &f.events, &rings, &impact);
            assert!(after["rejected"] != json!([]) && after["marks"] == 3 && after["clean"] == false, "{after}");

            // the finder's own, before anything is rounded
            let (src, f) = (source_drops(&h), project(&h, &drop_part(&h, None, true, None, Rules::default()), fps));
            let n = f.n as i64;
            let out = |events: &[(usize, usize, bool)]| output_report(&src, events, &ring_frames(&f), f.get("impact"), fps as i64, n, &marks);
            let ok = out(&f.events);
            assert!(!src.is_empty() && ok["projection"]["start_off"] == json!([]) && ok["projection"]["ring_missing"] == json!([]), "{ok}");
            assert_eq!((ok["preds"].as_array().unwrap().len(), ok["found"].as_array().unwrap().len()), (f.events.len(), f.events.len()));
            let mut moved = f.events.clone();
            moved[0].0 += 1;
            let bad = out(&moved);
            assert!(bad["projection"]["start_off"] != json!([]) && bad["projection"]["unexpected"] != json!([]), "{bad}");
        }
    }
}
