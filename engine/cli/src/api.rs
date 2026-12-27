//! The engine as a program another program drives: JSON in, JSON out. This is what the desktop app talks to
//! (docs/UI_PLAN.md is the contract; a change here is a change there).
//!
//!     waveform-engine api info                        one JSON object: songs (with their length), visuals, qualities, estimates,
//!                                                     settings, problems
//!     waveform-engine api render   < job.json         render a job: one JSON object per line as things happen
//!     waveform-engine api still    < request.json     one picture of a visual on a song (for the app's gallery)
//!     waveform-engine api stills   < requests         still requests, one a line, in one process (the app's lane)
//!     waveform-engine api covers   < request.json     every song's cover as a small JPEG (for the app's song list)
//!     waveform-engine api settings < settings.json    save the app's settings to user.json; prints what is now in force
//!     waveform-engine api timeline < request.json     one song for the drop timeline: loudness, hard hits, drops found and pinned
//!     waveform-engine api drops    < request.json     save one song's drops by ear (user.json [drops]), or remove them
//!     waveform-engine api audio    < request.json     a stretch of a song as a WAV file, to listen to round a drop
//!     waveform-engine api lyrics   < request.json     one song's lyrics as they stand, after what the request changes
//!     waveform-engine api speech   < request.json     is the speech model (that times lyrics) here; or download it
//!     waveform-engine api colors   < request.json     one song's colours to start from, and its own; or save them
//!     waveform-engine api encoders < request.json     the graphics card encoder a render here would use ({"gpu": ...} or null)
//!
//! Everything goes to stdout as UTF-8 JSON, one object per line, flushed at once, and nothing else is ever written there, so a
//! reader can parse every line. stderr carries words for the log, never to parse. Exit code 0: done. 1: it could not start or a
//! song failed (the objects say which). 2: the request itself was wrong (one {"event": "error", "message": ...} says why).
//!
//! A job (render):
//!     {"songs": ["Sea of Glass", "Unseen"] | "all" | "new",     which songs, by title; "new" = those with no video yet
//!      "look": "random" | "default" | "<visual id>",            optional, default "random"
//!      "redo": "skip" | "new" | "keep",                         songs that have a video: leave, again with a new look, again as they
//!                                                               are (a new video beside the old: "Song (Opal).mp4", never over it)
//!      "quality": "draft" | "standard" | "high",                optional, default: the settings'
//!      "seed": 0.4821,                                          optional, with a "look": the variation of it, 0..1, as a `still` with
//!                                                               that seed shows it, its ring too; else each song draws its own
//!      "settings": {...}}                                       optional: this run only, same shape as config.toml / user.json
//!
//! Events (render), in order: plan, then per song: song, look, progress..., done | failed; and end, always last. To stop a
//! render, kill the process and its children (ffmpeg): the unfinished video is a .part.mp4 that the next render of that song
//! deletes. To pause it, leave stdin open after the job and send a line {"pause": true}: it stops between two frames, says {"event":
//! "paused"} and leaves the graphics card alone; {"pause": false}: {"event": "resumed"}, and it goes on. The settings that can be changed are SETTINGS below; the rest of config.toml is the engine's and stays in that file.

use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, UNIX_EPOCH};

use serde_json::{Map, Value, json};
use waveform_core::analysis::RATE;
use waveform_core::analysis::drops::{Kept, NextStart, last_start, pin_time};
use waveform_core::analysis::project::project;
use waveform_core::{cache, colors, config, looks, lyrics as lyr, mood, py, scenes, timing};
use waveform_image::pil::Filter;
use waveform_image::{cover, file};
use waveform_media::encode;

use crate::lines::{Hold, Lines};
use crate::pipeline::{card_names, title_of};
use crate::runner::{Front, Job, MB_PER_S, Redo, World, is_song, preflight, run, saved_look, side_look};
use crate::stage::{cover_art, load_cover};
use crate::{guarded, live, speech, stills, win};

const API: u32 = 1;

enum Kind {
    Text,
    Switch,
    Number(f64, f64),
    OneOf(&'static [&'static str]),
    Files,
    Rings,
    Looks,
}

/// What a front end may set (user.json, and a job's "settings"). Everything else in config.toml is left to that file: the drop
/// list, the pins, the quality tables.
const SETTINGS: [(&[&str], Kind); 30] = [
    (&["songs_dir"], Kind::Text),
    (&["output_dir"], Kind::Text),
    (&["added_songs"], Kind::Files), // song files from anywhere, only read (dropped on the app)
    (&["video", "quality"], Kind::Text),
    (&["video", "encoder"], Kind::OneOf(&["cpu", "gpu"])), // "gpu": the graphics card encodes, when one here can
    (&["timing", "drops"], Kind::Switch),                  // false: no drop finding (no ring, no flash, no build-up)
    (&["timing", "fade_in"], Kind::Number(0.0, 10.0)),
    (&["timing", "fade_out"], Kind::Number(0.0, 10.0)),
    (&["timing", "trim_silence"], Kind::Switch),
    (&["react", "camera"], Kind::Number(0.0, 2.0)),     // the zoom on kicks and on a drop
    (&["react", "kick_light"], Kind::Number(0.0, 2.0)), // how much brighter a kick makes the picture
    (&["react", "flash"], Kind::Number(0.0, 2.0)),      // the flash when a drop lands
    (&["react", "voice"], Kind::Number(0.0, 2.0)),      // how much the glow follows the voice and the notes stand out
    (&["react", "stereo"], Kind::Switch),               // each side of the picture follows its own channel
    (&["look", "default"], Kind::Text),
    (&["look", "emblem_colors"], Kind::OneOf(&["cover", "emblem"])),
    (&["look", "badge"], Kind::Text),           // a picture of one's own in the Default looks' disc; "": WaveForm's
    (&["look", "badge_recolor"], Kind::Switch), // a badge in each look's colours (false: its own, everywhere)
    (&["look", "cover_recolor"], Kind::Switch), // the cover in the middle in each look's colours (false: as it is)
    (&["look", "circle"], Kind::Switch),
    (&["look", "rings"], Kind::Rings), // {visual id: ring style}: the ring that look is made with; a look not in it gets the one that suits each song
    (&["look", "favourites"], Kind::Looks), // visual ids the app shows first
    (&["look", "hidden"], Kind::Looks), // visual ids the app puts away: "Fits each song" does not choose them
    (&["look", "lyrics"], Kind::Switch), // lyrics in the video, when a song has them
    (&["look", "lyrics_style"], Kind::OneOf(&lyr::STYLES)),
    (&["look", "lyrics_room"], Kind::Switch), // the figure moves up a little in a song with lyrics
    (&["look", "title_pairing"], Kind::Switch),
    (&["title", "show"], Kind::OneOf(&["intro", "always", "off"])),
    (&["title", "artist"], Kind::Text), // every song's; "": each song's own, from its tags
    (&["title", "tags"], Kind::Switch), // a song's title and artist are read from its file's tags (false: the file's name, no artist)
];

/// Rough cost of a song per second of music, by quality, for the app's "about 1.6 GB, 14 min" before a render: render seconds.
const RENDER_X: [(&str, f64); 4] = [("draft", 0.35), ("standard", 1.0), ("high", 1.9), ("4k", 3.8)];

/// One object, a line of its own, at once.
pub fn say(v: &Value) {
    let line = py::dumps(v, None, false) + "\n";
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(line.as_bytes()).and_then(|()| out.flush()); // no reader left: it ends this process itself
}

/// A value as Python's `if` takes it: null, false, 0, "" and empty lists and tables are nothing.
pub fn given(v: Option<&Value>) -> Option<&Value> {
    v.filter(|v| match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    })
}

/// A request's value that must be there.
pub fn need<'a>(req: &'a Value, key: &str) -> Result<&'a Value, String> {
    req.get(key).ok_or_else(|| format!("missing: '{key}'"))
}

fn number(v: &Value) -> Result<f64, String> {
    v.as_f64().or_else(|| v.as_str().and_then(py::to_float)).ok_or_else(|| format!("{} is not a number", py::repr(v)))
}

/// A setting as SETTINGS allows it, or what is wrong with it.
fn checked(name: &str, kind: &Kind, v: &Value) -> Result<Value, String> {
    let wrong = match kind {
        Kind::Files if !v.as_array().is_some_and(|a| a.iter().all(Value::is_string)) => "a list of file paths",
        Kind::Looks if !v.as_array().is_some_and(|a| a.iter().all(Value::is_string)) => "a list of looks",
        Kind::Rings if !v.as_object().is_some_and(|o| o.values().all(Value::is_string)) => "a table of look: ring style",
        Kind::Text | Kind::OneOf(_) if !v.is_string() => "text",
        Kind::Switch if !v.is_boolean() => "true or false",
        Kind::Number(..) if !v.is_number() => "a number",
        Kind::Number(least, most) => {
            let x = v.as_f64().unwrap_or(f64::NAN);
            return if (*least..=*most).contains(&x) { Ok(json!(x)) } else { Err(format!("\"{name}\" must be between {least:?} and {most:?}")) };
        }
        Kind::OneOf(names) if !names.contains(&v.as_str().unwrap_or("")) => return Err(format!("\"{name}\" must be one of: {}", names.join(", "))),
        _ => return Ok(v.clone()),
    };
    Err(format!("\"{name}\" must be {wrong}"))
}

/// What was given, reduced to what SETTINGS allows, values checked. An error names the first thing that is wrong.
fn clean(all: &Value) -> Result<Value, String> {
    fn walk(d: &Value, path: &[&str], out: &mut Map<String, Value>) -> Result<(), String> {
        for (k, v) in d.as_object().ok_or_else(|| format!("\"{}\" must be a table", path.join(".")))? {
            let p = [path, &[k.as_str()]].concat();
            let name = p.join(".");
            if let Some((_, kind)) = SETTINGS.iter().find(|s| s.0 == p) {
                let v = checked(&name, kind, v)?;
                let table = path.iter().fold(&mut *out, |t, part| t.entry(*part).or_insert_with(|| json!({})).as_object_mut().unwrap());
                table.insert(k.clone(), v);
            } else if v.is_object() && SETTINGS.iter().any(|s| s.0.starts_with(&p)) {
                walk(v, &p, out)?;
            } else {
                return Err(format!("\"{name}\" is not a setting a front end may change"));
            }
        }
        Ok(())
    }
    let mut out = Map::new();
    walk(all, &[], &mut out)?;
    Ok(Value::Object(out))
}

/// The values of SETTINGS as they are in force.
fn in_force(cfg: &Value) -> Value {
    let mut out = json!({});
    for (p, _) in &SETTINGS {
        if let Some(v) = config::get(cfg, p) {
            let table = p[..p.len() - 1].iter().fold(&mut out, |t, part| &mut t[*part]);
            table[p[p.len() - 1]] = v.clone();
        }
    }
    out
}

/// `f` of every item, on a few threads (ffmpeg or ffprobe does the work, they only wait); each answer handed on in the items'
/// order, as soon as it can be.
fn several<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync, mut then: impl FnMut(&T, R)) {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(6).min(items.len());
    std::thread::scope(|s| {
        let (tx, rx) = std::sync::mpsc::channel();
        for _ in 0..threads {
            let (tx, next, f) = (tx.clone(), &next, &f);
            s.spawn(move || {
                while let Some((k, item)) = Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|k| Some((k, items.get(k)?))) {
                    let _ = tx.send((k, f(item)));
                }
            });
        }
        drop(tx);
        let (mut early, mut at) = (BTreeMap::new(), 0);
        for (k, r) in rx {
            early.insert(k, r);
            while let Some(r) = early.remove(&at) {
                then(&items[at], r);
                at += 1;
            }
        }
    });
}

/// {song: probe(song)}, kept in .cache/<name> by path, size and modified time: only a song new or changed since is probed (a
/// first start probes 40 songs twice: 5 s one by one).
fn per_song(root: &Path, name: &str, songs: &[PathBuf], probe: impl Fn(&Path) -> Value + Sync) -> HashMap<PathBuf, Value> {
    let path = root.join(".cache").join(name);
    let old: Map<String, Value> = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let key = |s: &PathBuf| {
        let m = std::fs::metadata(s).ok();
        let at = m.as_ref().and_then(|m| m.modified().ok()?.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        format!("{}|{}|{at}", s.display(), m.map_or(0, |m| m.len()))
    };
    let keys: Vec<(PathBuf, String)> = songs.iter().map(|s| (s.clone(), key(s))).collect();
    let mut new = Map::new();
    let mut out = HashMap::new();
    several(
        &keys,
        |(s, k)| old.get(k).cloned().unwrap_or_else(|| probe(s)),
        |(s, k), v| {
            new.insert(k.clone(), v.clone());
            out.insert(s.clone(), v);
        },
    );
    if new != old {
        let _ = config::write_atomic(&path, py::dumps(&Value::Object(new), None, true).as_bytes()); // a folder that is not writable: no cache, same answer
    }
    out
}

pub fn song_path(root: &Path, title: &Value) -> Result<PathBuf, String> {
    let title = py::show(title);
    let hit = World::of(root, &config::load(root, None, true)?).songs.into_iter().find(|s| title_of(s).to_lowercase() == title.to_lowercase());
    hit.ok_or_else(|| format!("no song called \"{title}\""))
}

fn info(root: &Path) -> Result<i32, String> {
    let cfg = config::load(root, None, true)?;
    let world = World::of(root, &cfg);
    let (songs, out_dir) = (&world.songs, &world.out_dir);
    let (mut secs, mut tagged) = (HashMap::new(), HashMap::new());
    if win::which("ffprobe").is_some() {
        // without it the preflight below says so in words
        secs = per_song(root, "durations.json", songs, |s| json!(py::round_to(encode::duration(&s.to_string_lossy()), 2)));
        tagged = per_song(root, "tags.json", songs, |s| {
            let tags = waveform_media::tags(&s.to_string_lossy());
            json!({"lyrics": waveform_media::lyrics_in(&tags).is_some(), "title": tags.get("title"), "artist": tags.get("artist")})
        });
        let _ = std::fs::remove_file(root.join(".cache").join("lyric_tags.json")); // an older version's
    }
    let quality = cfg["video"]["quality"].as_str().unwrap_or("");
    let mut problems = preflight(root, &cfg, world.songs_dir.as_deref(), quality, world.has_added())?;
    if let (true, true, Some(dir)) = (problems.is_empty(), songs.is_empty(), &world.songs_dir) {
        problems.push(format!("No songs in {}", dir.display())); // no folder and no songs: an empty list, not a problem
    }

    let (man, default) = (scenes::manifest(root)?, looks::default_look(&cfg));
    let mut visuals = Vec::new();
    for m in looks::visuals(&man).into_iter().filter_map(|id| man.get(id)) {
        let kinds =
            [("default", m.id == default), ("channel", m.has_role("optin")), ("legacy", m.has_role("legacy")), ("world", m.has_role("main")), ("pick", true)];
        let kind = kinds.iter().find(|k| k.1).unwrap().0; // pick: new, not chosen by "Fits each song" yet
        let order = ["default", "channel", "world", "pick", "legacy"].iter().position(|k| *k == kind);
        visuals.push((
            order,
            &m.id,
            json!({"id": m.id, "title": m.str("title"), "kind": kind, "family": m.str("family"), "rings": scenes::disc_spec(root, m)?.1, "energy": m.get("energy"),
                   "emblem": m.is_emblem(), "backdrop": m.on("backdrop"), // backdrop: spreads the cover behind it, so a song's own fit shows
                   "wrap": m.on("wrap") && !m.on("wrapped"), // it can lay the badge round its own body (a song's own "wrap")
                   "badge": m.on("wrapped") && m.lays_badge(None, cfg["look"]["badge"].as_str().unwrap_or(""))}), // it does so unasked
        ));
    }
    visuals.sort_by_key(|v| (v.0, v.1));

    let rows: Vec<Value> = songs.iter().map(|s| song_row(root, &cfg, &world, s, &secs, &tagged)).collect();
    let gpu = cfg["video"]["encoder"] == "gpu";
    let mut estimate = Map::new();
    for (name, q) in cfg["quality"].as_object().into_iter().flatten() {
        // the same size formula as the runner's plan
        let num = |k: &str| q[k].as_f64().unwrap_or(1.0);
        let scale = (num("width") * num("height") * num("fps") / (2560.0 * 1440.0 * 60.0)).powf(0.6) * if gpu { num("gpu_size") } else { 1.0 };
        let x = RENDER_X.iter().find(|r| r.0 == name).map_or(1.0, |r| r.1);
        estimate.insert(name.clone(), json!({"mb_per_s": py::round_to(MB_PER_S * scale, 3), "render_x": x}));
    }
    let free = out_dir.ancestors().find(|p| p.is_dir()).map_or(0, win::free_bytes); // the folder may not exist yet
    let badge = cfg["look"]["badge"].as_str().unwrap_or("");
    say(&json!({"api": API, "root": root.to_string_lossy(), "songs_dir": world.songs_dir.as_deref().unwrap_or(Path::new("")).to_string_lossy(),
                "output_dir": out_dir.to_string_lossy(), "songs": rows, "visuals": visuals.into_iter().map(|v| v.2).collect::<Vec<_>>(), "default": default,
                "quality": quality, "qualities": cfg["quality"], "estimate": estimate, "settings": in_force(&cfg), "problems": problems, "free_bytes": free,
                "mood_scale": mood::Book::new(root).renew(songs).json(), // handed back with every picture and video asked for
                "badge_has_equalizer": cover::has_equalizer(root, badge)})); // Settings then offers to play it
    Ok(0)
}

/// One song of info's list.
fn song_row(root: &Path, cfg: &Value, world: &World, s: &Path, secs: &HashMap<PathBuf, Value>, tagged: &HashMap<PathBuf, Value>) -> Value {
    let title = title_of(s);
    let videos = world.done.get(s).map(Vec::as_slice).unwrap_or_default();
    let video = videos.first(); // its video: its own, else another of it
    let look = saved_look(root, video.unwrap_or(&world.out_dir.join(format!("{title}.mp4"))));
    let lrc = lyr::path_for(root, &title);
    let at = std::fs::metadata(&lrc).ok().filter(|m| m.is_file()).and_then(|m| m.modified().ok());
    let stamp = at.and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as u64); // a still with lyrics follows their timing
    let (mut checks, mut unmarked) = (0, false); // lines whose timing is doubted, not left out; and a timing by listening from before doubts were marked
    if let Some(body) = (stamp > 0).then(|| lyr::read_text_any(&lrc).ok()).flatten() {
        let gone = lyr::outs_of(&body);
        checks = lyr::checks_of(&body).keys().filter(|k| !gone.contains(k)).count();
        unmarked = timing::is_auto(&body) && timing::rules_of(&body).unwrap_or(0) < 3;
    }
    let tag = |k: &str| tagged.get(s).map_or(&Value::Null, |t| &t[k]);
    let (name, artist) = card_names(cfg, s, tag("title").as_str(), tag("artist").as_str());
    let written = || tag("lyrics") == &Value::Bool(true) || timing::text_path(root, &title).is_file();
    let lyrics = if stamp > 0 { Some("timed") } else { written().then_some("written") };
    let off = cfg["lyrics_off"].as_array().is_some_and(|a| a.iter().any(|t| *t == title));
    json!({"title": title, "name": name, "artist": artist, "file": s.to_string_lossy(), "added": s.parent() != world.songs_dir.as_deref(), "done": video.is_some(),
           "video": video.map(|v| v.to_string_lossy()),
           "videos": videos.iter().map(|v| json!({"path": v.to_string_lossy(), "look": side_look(v).map(|l| l.main)})).collect::<Vec<_>>(),
           "look": look.map(|l| json!({"main": l.main, "circle": l.circle, "palette": l.palette, "seed": l.seed, "mood": l.mood.map(|(e, b)| [e, b])})),
           "drops": cfg["drops"][&title], "kept": kept_list(s, cfg), "seconds": secs.get(s).cloned().unwrap_or(json!(180.0)),
           "lyrics": lyrics, "lyrics_stamp": stamp, "lyrics_checks": checks, "lyrics_unmarked": unmarked, "lyrics_on": !off,
           "lyrics_style": cfg["lyrics_styles"][&title], "colors": cfg["colors"][&title]})
}

fn render(root: &Path, job: &Value, rest: Lines) -> Result<i32, String> {
    let over = given(job.get("settings")).map_or_else(|| Ok(json!({})), clean)?;
    let mut cfg = config::load(root, Some(&over), true)?;
    if let Some(rings) = config::get(&over, &["look", "rings"]) {
        cfg["look"]["rings"] = rings.clone(); // the job's own rings, whole: a ring chosen in user.json since is not its
    }
    let world = World::of(root, &cfg);
    let quality = given(job.get("quality")).unwrap_or(&cfg["video"]["quality"]).as_str().unwrap_or("").to_owned();
    let problems = preflight(root, &cfg, world.songs_dir.as_deref(), &quality, world.has_added())?;
    if !problems.is_empty() || world.songs.is_empty() {
        let none = || format!("No songs in {}", world.songs_dir.as_ref().map_or("None".into(), |d| d.display().to_string()));
        say(&json!({"event": "error", "message": if problems.is_empty() { none() } else { problems.join("\n") }}));
        return Ok(1);
    }
    let songs = match job.get("songs") {
        Some(Value::String(s)) if s == "all" => world.songs.clone(),
        None => world.songs.iter().filter(|s| !world.done.contains_key(*s)).cloned().collect(),
        Some(Value::String(s)) if s == "new" => world.songs.iter().filter(|s| !world.done.contains_key(*s)).cloned().collect(),
        Some(Value::Array(want)) if want.iter().all(Value::is_string) => {
            let (mut picked, mut missing) = (Vec::new(), Vec::new());
            for t in want.iter().filter_map(Value::as_str) {
                match world.songs.iter().rfind(|s| title_of(s).to_lowercase() == t.to_lowercase()) {
                    Some(s) if !picked.contains(s) => picked.push(s.clone()),
                    Some(_) => {}
                    None => missing.push(format!("\"{t}\"")),
                }
            }
            if !missing.is_empty() {
                return Err(format!("no song called {}", missing.join(", ")));
            }
            picked
        }
        _ => return Err("\"songs\" must be \"all\", \"new\" or a list of titles".into()),
    };
    let look = looks::resolve(&given(job.get("look")).map_or("random".into(), py::show), &cfg, &scenes::manifest(root)?)?;
    let redo = match given(job.get("redo")).map(py::show).as_deref() {
        None if look.is_some() => Redo::New,
        None | Some("skip") => Redo::Skip,
        Some("new") => Redo::New,
        Some("keep") if look.is_some() => return Err("\"redo\": \"keep\" keeps each song's saved look; \"look\" asks for another. Use one of them.".into()),
        Some("keep") => Redo::Keep,
        Some(_) => return Err("\"redo\" must be skip, new or keep".into()),
    };
    let seed = seed_of(job.get("seed"))?;
    let scale = job.get("mood_scale").and_then(mood::Scale::read);
    let hear = |e: Value| say(&e);
    let hold = Hold::new(rest, &hear);
    run(root, &Job { songs, look, redo, quality, seed, scale }, &mut cfg, &world, false, Some(&Front { hear: &hear, hold: &|| hold.wait() }))
}

/// A look's variation as a request gives it: 0..1, kept to the four decimals a look has; None: none given.
pub fn seed_of(x: Option<&Value>) -> Result<Option<f64>, String> {
    match x.filter(|x| !x.is_null()) {
        None => Ok(None),
        Some(x) => {
            x.as_f64().filter(|s| (0.0..=1.0).contains(s)).map(|s| Some(py::round_to(s, 4))).ok_or_else(|| "\"seed\" must be a number from 0 to 1".into())
        }
    }
}

/// {"out_dir": folder, "size": 160} -> one {"title", "path"} per song as its cover is written (or found there already, made from
/// this very file), then {"event": "end", "count": n}. A song whose cover cannot be read has "path": null.
///
/// Beside each <title>.jpg a <title>.key holds the file it was made from: its path, size and modified time. Any change makes a
/// new one. "Newer than the song" was not enough: the owner's songs moved to FLACs dated before the pictures (made from the
/// old MP4s), and a tagger that puts new art in keeps the file's date.
fn covers(root: &Path, req: &Value) -> Result<i32, String> {
    let cfg = config::load(root, None, true)?;
    let songs = World::of(root, &cfg).songs;
    let dst = PathBuf::from(py::show(need(req, "out_dir")?));
    let size = req.get("size").map_or(Ok(160.0), number)? as usize;
    std::fs::create_dir_all(&dst).map_err(|e| format!("{}: {e}", dst.display()))?;
    let make = |s: &PathBuf| -> Option<String> {
        let title = title_of(s);
        let (out, key) = (dst.join(format!("{title}.jpg")), dst.join(format!("{title}.key")));
        let id = cache::file_id(s).ok()?;
        let whole = std::fs::canonicalize(s).unwrap_or_else(|_| s.clone());
        let whole = whole.to_string_lossy();
        let stamp = format!("{}|{}|{size}", whole.strip_prefix(r"\\?\").unwrap_or(&whole), id.replace(':', "|"));
        if !(out.exists() && std::fs::read_to_string(&key).is_ok_and(|k| k == stamp)) {
            let img = cover::square(&load_cover(root, &cfg, s).ok()?).to_rgb().resize(size, size, Filter::Bicubic);
            config::write_atomic(&out, &file::jpeg(&img, 88).ok()?).ok()?; // whole or not at all: a killed run leaves no half cover
            config::write_atomic(&key, stamp.as_bytes()).ok()?;
        }
        Some(out.to_string_lossy().into_owned())
    };
    let mut n = 0;
    several(&songs, make, |s, path| {
        say(&json!({"title": title_of(s), "path": path}));
        n += usize::from(path.is_some());
    });
    say(&json!({"event": "end", "count": n}));
    Ok(0)
}

fn user_file(root: &Path) -> PathBuf {
    root.join("user.json")
}

/// user.json as a table; {} when there is none. A damaged one is kept beside it as user.damaged-<time>.json, not lost. One that
/// cannot be read just now (held by another program) is an error: it is not damaged.
fn user(root: &Path) -> Result<Map<String, Value>, String> {
    let path = user_file(root);
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Map::new()),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut base = config::load(root, None, false)?;
    if let Ok(held) = serde_json::from_slice::<Value>(&bytes)
        && config::merge(&mut base, &held).is_ok() // an error when the engine could not use it
        && let Value::Object(held) = held
    {
        return Ok(held);
    }
    let _ = std::fs::rename(&path, path.with_file_name(format!("user.damaged-{}.json", win::now_stamp())));
    Ok(Map::new())
}

/// user.json written whole or not at all: a crash or two saves at once never leave half a file.
fn write_user(root: &Path, data: Map<String, Value>) -> Result<(), String> {
    let path = user_file(root);
    config::write_atomic(&path, py::dumps(&Value::Object(data), Some(1), false).as_bytes()).map_err(|e| format!("{}: {e}", path.display()))
}

/// user.json read, changed and written.
pub fn change_user(root: &Path, change: impl FnOnce(&mut Map<String, Value>)) -> Result<(), String> {
    let mut all = user(root)?;
    change(&mut all);
    write_user(root, all)
}

/// A table of user.json with one song's entry put in or taken out; the table goes when it is empty.
pub fn put(user: &mut Map<String, Value>, table: &str, title: &str, value: Option<Value>) {
    let mut held = user.get(table).and_then(Value::as_object).cloned().unwrap_or_default();
    match value {
        Some(v) => held.insert(title.into(), v),
        None => held.shift_remove(title),
    };
    if held.is_empty() {
        user.shift_remove(table);
    } else {
        user.insert(table.into(), Value::Object(held));
    }
}

/// A list of titles in user.json with one put in (last) or taken out; the list goes when it is empty.
pub fn list(user: &mut Map<String, Value>, name: &str, title: &str, on: bool) {
    let mut held: Vec<Value> = user.get(name).and_then(Value::as_array).cloned().unwrap_or_default();
    held.retain(|t| *t != title);
    if on {
        held.push(json!(title));
    }
    if held.is_empty() {
        user.shift_remove(name);
    } else {
        user.insert(name.into(), Value::Array(held));
    }
}

/// Two settings are the same (1 and 1.0 are).
fn same(a: &Value, b: &Value) -> bool {
    a == b || a.as_f64().is_some_and(|x| b.as_f64() == Some(x))
}

/// `new` without the values config.toml already gives them. A value user.json (kept) holds stays chosen, even when it equals
/// today's default, until it is changed: changed back to config.toml's value, it is let go.
fn changed(new: &Value, base: &Value, kept: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    for (k, v) in new.as_object().into_iter().flatten() {
        let (b, held) = (&base[k], kept.get(k));
        if v.is_object() {
            let sub = changed(v, b, held.unwrap_or(&Value::Null));
            if !sub.is_empty() {
                out.insert(k.clone(), Value::Object(sub));
            }
            continue;
        }
        let folder = k == "songs_dir" || k == "output_dir"; // compared as Windows does
        let as_given = match (v, b) {
            (Value::String(v), Value::String(b)) if folder => config::same_folder(v, b),
            _ => same(v, b),
        };
        if !as_given || held.is_some_and(|h| same(v, h)) {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

/// Save the app's settings: user.json in the project folder holds exactly what was given (checked). An empty object puts
/// everything back to config.toml.
fn settings(root: &Path, all: &Value) -> Result<i32, String> {
    let base = config::load(root, None, false)?;
    let old = user(root)?;
    // Only what differs from config.toml, so a later default still reaches you; but a value you chose stays chosen even when it
    // equals today's default.
    let mut new = changed(&clean(all)?, &in_force(&base), &Value::Object(old.clone()));
    // A quality or default look an update renamed or retired is let go, so config.toml's applies. Refusing it would refuse every
    // save: the app sends back what it was told was in force. (config.toml's own are checked before a release: checks().)
    let man = scenes::manifest(root)?;
    let qualities: Vec<&str> = base["quality"].as_object().into_iter().flatten().map(|q| q.0.as_str()).collect();
    for (section, key, known) in [("video", "quality", qualities), ("look", "default", looks::visuals(&man))] {
        if let Some(Value::Object(t)) = new.get_mut(section)
            && t.get(key).and_then(Value::as_str).is_some_and(|v| !known.contains(&v))
        {
            t.shift_remove(key);
            if t.is_empty() {
                new.shift_remove(section);
            }
        }
    }
    let merged = config::load(root, Some(&Value::Object(new.clone())), false)?;
    let folder = |k: &str| merged[k].as_str().unwrap_or("");
    if !folder("songs_dir").is_empty() && config::inside(&root.join(folder("output_dir")), Path::new(folder("songs_dir"))) {
        return Err("The videos folder cannot be the songs folder or inside it: the songs folder is only read.".into());
    }
    // A song added whose name another one in the list has gets a title of its own, and keeps it while it is on the list
    let before = old.get("added_songs").and_then(Value::as_array).cloned().unwrap_or_default();
    let titles = song_titles(root, &merged, old.get("song_titles"), &before);
    if !titles.is_empty() {
        new.insert("song_titles".into(), Value::Object(titles));
    }
    // What the app keeps per song (drops and the finder's they keep as found, lyrics off, their styles, ( ) left out, colours)
    // stays
    for kept in ["drops", "found_drops", "lyrics_off", "lyrics_styles", "lyrics_no_parens", "colors"] {
        if let Some(v) = given(old.get(kept)) {
            new.insert(kept.into(), v.clone());
        }
    }
    // Songs always made with one look ([look.pin]): set by hand in that file only, no screen has them, so a save must not lose them.
    if let Some(pin) = given(old.get("look").and_then(|l| l.get("pin"))) {
        new.entry("look").or_insert_with(|| json!({}))["pin"] = pin.clone();
    }
    write_user(root, new)?;
    say(&json!({"saved": user_file(root).to_string_lossy(), "settings": in_force(&config::load(root, None, true)?)}));
    Ok(0)
}

/// The titles of songs added whose file's name another, different song has already ({path: title}, user.json "song_titles"): the
/// name with its folder's, "01 Intro - Night Drive". Everything of a song is kept by its title, so two songs of one name were one, and
/// the second was never listed. Of two, the one that was there first keeps the plain name. Not another song: one in the same folder, or as
/// long to a second (another format, or a copy, of the same one): the better file is read, as before. `kept`: the titles given
/// before, which stay with their songs while those are on the list; `before`: the songs added before this save.
fn song_titles(root: &Path, cfg: &Value, kept: Option<&Value>, before: &[Value]) -> Map<String, Value> {
    let path_of = |s: &str| PathBuf::from(config::expand(s));
    let same = |a: &Path, b: &Path| a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase();
    let added: Vec<PathBuf> = cfg["added_songs"].as_array().into_iter().flatten().filter_map(Value::as_str).map(path_of).collect();
    let old: Vec<PathBuf> = before.iter().filter_map(Value::as_str).map(path_of).collect();
    let mut titles = Map::new();
    for (path, title) in kept.and_then(Value::as_object).into_iter().flatten() {
        if added.iter().any(|p| same(p, &path_of(path))) {
            titles.insert(path.clone(), title.clone());
        }
    }
    let given = |titles: &Map<String, Value>, p: &Path| titles.iter().find(|t| same(&path_of(t.0), p)).and_then(|t| t.1.as_str().map(str::to_owned));
    let out_dir = root.join(cfg["output_dir"].as_str().unwrap_or("output"));
    let folder = cfg["songs_dir"].as_str().filter(|d| !d.is_empty()).map(|d| config::songs_in(Path::new(d))).unwrap_or_default();
    // the folder's songs first, then those added before, then the new ones, in their order
    let there = added.iter().filter(|p| is_song(p) && !config::inside(p, &out_dir));
    let (first, then): (Vec<_>, Vec<_>) = there.partition(|p| old.iter().any(|o| same(o, p)));
    let mut have: Vec<(String, PathBuf)> = folder.iter().map(|p| (title_of(p).to_lowercase(), p.clone())).collect();
    for p in first.into_iter().chain(then) {
        let title = given(&titles, p).unwrap_or_else(|| p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default());
        let other = have.iter().find(|h| h.0 == title.to_lowercase()).map(|h| h.1.clone());
        let another = other.is_some_and(|o| {
            let length = |p: &Path| encode::duration(&p.to_string_lossy());
            !same(&o, p) && o.parent() != p.parent() && (length(&o) - length(p)).abs() > 1.0
        });
        if !another {
            have.push((title.to_lowercase(), p.clone()));
            continue;
        }
        let album = p.parent().and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "2".into());
        let name = |n: usize| if n == 1 { format!("{title} - {album}") } else { format!("{title} - {album} {n}") };
        let own = (1..).map(name).find(|t| !have.iter().any(|h| h.0 == t.to_lowercase())).unwrap();
        have.push((own.to_lowercase(), p.clone()));
        titles.insert(p.to_string_lossy().into_owned(), json!(own));
    }
    titles
}

/// Seconds as the settings write a soft drop's: two decimals (113.00), three when the millisecond is not 0.
fn ms_text(t: f64) -> String {
    let s = format!("{t:.3}");
    s.strip_suffix('0').map(str::to_owned).unwrap_or(s)
}

/// One drop as the settings write it: 73.4 (main) or "113.00 soft", to the millisecond when it was given so (64.05, "61.735
/// soft"). An error says what is wrong: a time outside the song, or after `last`, the latest moment a drop can start
/// (last_start: none is drawn in the 2 s after the music ends, so none is taken there either).
fn drop_entry(x: &Value, seconds: f64, last: Option<f64>) -> Result<(f64, Value), String> {
    if !(x.is_number() || x.is_string()) {
        return Err("a drop is a time in seconds, or \"<seconds> soft\"".into());
    }
    let said = py::show(x);
    let small = said.to_lowercase();
    let soft = x.is_string() && py::strip(&small).ends_with("soft");
    let t = py::to_float(py::strip(&small.replace("soft", "")))
        .or_else(|| pin_time(&said).map(|p| p.0))
        .ok_or_else(|| format!("\"{said}\" is not a drop: a time in seconds, or \"<seconds> soft\""))?;
    let ms = if t.is_finite() { (t * 1000.0).round_ties_even() } else { 0.0 }; // kept to the millisecond, and judged so
    if ms <= 0.0 || t >= seconds {
        return Err(format!("a drop at {t:.3} s is outside the song (0 to {seconds:.1} s)"));
    }
    if let Some(last) = last.filter(|l| ms > (l * 1000.0).round_ties_even()) {
        return Err(format!("a drop at {t:.3} s is after the music ends: the last place a drop can start is {last:.3} s"));
    }
    let t = ms / 1000.0;
    Ok(if soft { (py::to_float(&ms_text(t)).unwrap_or(t), json!(format!("{} soft", ms_text(t)))) } else { (t, json!(t)) })
}

fn kept_json(kept: &Kept) -> Value {
    let next = |n: &Option<NextStart>| if let Some(NextStart::Tick(t)) = n { json!(t) } else { Value::Null };
    kept.iter().map(|(q, (tick, end, n))| json!({"t": *q as f64 / 1000.0, "tick": tick, "end": end, "next": next(n)})).collect()
}

/// The drops of the song's list that are still the finder's as it found them, as the engine uses them now: [{"t", "tick",
/// "end", "next"}], or null.
fn kept_list(song: &Path, cfg: &Value) -> Value {
    let pins = cache::pins_of(&cfg["drops"][title_of(song)]).ok().flatten();
    cache::kept_drops(song, cfg, pins.as_deref()).map_or(Value::Null, |k| kept_json(&k))
}

/// Where the song's drops are from: the app's list (user.json), config.toml's, or neither (null: the finder's own).
fn source(in_user: bool, pinned: &Value) -> Option<&'static str> {
    if in_user { Some("app") } else { (!pinned.is_null()).then_some("config") }
}

/// {"song": title, "points": 1200} -> {"title", "seconds", "last": the latest moment a drop can start (none is drawn in the 2 s
/// after the music), "level": [points x 0..1, the loudness, peak per slot], "hits": [[seconds, strength], ...] the hard hits
/// (the editor snaps a drop to one within 0.12 s; a saved time is used as it is), "found": [{"t", "main", "confidence":
/// "strong" | "check", "reason": why it deserves a listen (only with "check"), "tick", "end": where it starts and ends and
/// "next": where the next one starts, in ticks of RATE, "suggested": a soft drop it is not sure of, which no picture has until it is put on
/// the song's list}] what the drop finder finds on its own (a list by ear has no
/// confidence: it is the truth), "pinned": the song's list by ear or null, "kept": the drops of that list that are still the
/// finder's as it found them (saved with it: drops) or null, "file": the song file as read (its size and age: a list saved
/// with "kept" names it), "source": "app" (user.json), "config" (config.toml) or null}. The analysis is the one renders and
/// stills read (cached in .cache, one a song for every quality), so a second call is quick.
fn timeline(root: &Path, req: &Value) -> Result<i32, String> {
    let song = song_path(root, need(req, "song")?)?;
    let title = title_of(&song);
    let cfg = config::load(root, None, true)?;
    let (kept_on_disk, trim) = (cache::Cache::new(root), cfg["timing"]["trim_silence"].as_bool().unwrap_or(true));
    let heard = kept_on_disk.heard(&song, trim)?;
    let part = kept_on_disk.part(&song, &heard, None, true, trim, None)?;
    let f = project(&heard, &part, 60);
    let points = (req.get("points").map_or(Ok(1200.0), number)? as usize).clamp(100, 4000);
    let level = f.get("level");
    let step = level.len() as f64 / points as f64;
    let edge = |k: usize| if k == points { level.len() } else { (k as f64 * step) as usize };
    let peaks: Vec<f64> =
        (0..points).map(|k| (edge(k), edge(k + 1))).map(|(a, b)| f64::from(level[a..b.max(a + 1)].iter().copied().fold(f32::NEG_INFINITY, f32::max))).collect();
    let top = peaks.iter().copied().fold(1e-6, f64::max);
    let hits: Vec<[f64; 2]> =
        f.hits.iter().filter(|h| h[1] >= 0.6).map(|h| [py::round_to(f64::from(h[0]) / f.fps as f64, 3), py::round_to(f64::from(h[1]), 2)]).collect();
    let found: Vec<Value> = part
        .found
        .iter()
        .flatten()
        .map(|x| {
            let mut v = json!({"t": py::round_to(x.t, 3), "main": x.main, "confidence": x.confidence});
            if let Some(why) = x.reason {
                v["reason"] = json!(why);
            }
            (v["tick"], v["end"], v["next"], v["suggested"]) = (json!(x.tick), json!(x.end), json!(x.next), json!(x.suggested));
            v
        })
        .collect();
    let mine = user(root)?.get("drops").is_some_and(|d| !d[&title].is_null());
    let pinned = &cfg["drops"][&title];
    cache::pins_of(pinned).map_err(|e| format!("The drops of \"{title}\" in config.toml: {e}"))?;
    say(&json!({"title": title, "seconds": py::round_to(f.duration, 3), "last": last_start(&heard),
                "level": peaks.iter().map(|p| py::round_to(p / top, 3)).collect::<Vec<_>>(), "hits": hits, "found": found, "pinned": pinned,
                "kept": kept_list(&song, &cfg), "file": cache::file_id(&song).map_err(|e| e.to_string())?, "source": source(mine, pinned)}));
    Ok(0)
}

/// What user.json [found_drops] keeps for a list saved with "kept" (the drops in it that are still the finder's, as the editor
/// sends them): {"file", "rate", "drops": [{"t", "tick", "end", "next"}]}, each drop at a millisecond of the saved list whose
/// tick shows as it; None when none is, or the timeline was read from another file (the song was replaced since: its ticks are
/// another song's).
fn found_snapshot(song: &Path, saved: &Value, kept: Option<&Value>, file: Option<&Value>) -> Option<Value> {
    let now = cache::file_id(song).ok()?;
    let kept = kept?.as_array().filter(|k| !k.is_empty())?;
    if file.is_some_and(|f| !f.is_null() && *f != now) {
        return None;
    }
    let mut snap = json!({"file": now, "rate": RATE, "drops": kept.iter().filter(|e| e.is_object()).collect::<Vec<_>>()});
    let good = cache::kept_drops(song, &json!({"found_drops": {title_of(song): snap}}), cache::pins_of(saved).ok()?.as_deref())?;
    snap["drops"] = kept_json(&good);
    Some(snap)
}

/// {"song": title, "drops": [73.4, "113.0 soft", ...] | null, "kept": [{"t", "tick", "end", "next"}, ...], "file"} -> {"saved",
/// "pinned", "kept", "source"}. The list goes to user.json [drops] (config.toml keeps its own list; this one wins for the song),
/// each time as given, to the millisecond. null removes it: the song goes back to its config.toml list, or to the drop finder.
/// A drop after the music has ended (last_start, on the song's analysis: the timeline made it) is refused, not saved and left
/// out of the video.
/// "kept": the drops of the list that are still the finder's own as it found them (the timeline's "found" ticks), saved with it
/// in the same write (user.json [found_drops]), for "file" (the timeline's: none given, the song file now): the engine then
/// draws them exactly as found (docs/AUDIO_TIMING_REVIEW.md 3). A save without it keeps none: every drop of the list is then a
/// time placed by ear.
fn drops(root: &Path, req: &Value) -> Result<i32, String> {
    let song = song_path(root, need(req, "song")?)?;
    let title = title_of(&song);
    let (mut saved, mut snap) = (None, None);
    match req.get("drops") {
        None | Some(Value::Null) => {}
        Some(Value::Array(want)) => {
            let seconds = encode::duration(&song.to_string_lossy());
            let mut last = None;
            if !want.is_empty() {
                let trim = config::load(root, None, true)?["timing"]["trim_silence"].as_bool().unwrap_or(true);
                last = Some(last_start(&*cache::Cache::new(root).heard(&song, trim)?));
            }
            let mut entries = want.iter().map(|x| drop_entry(x, seconds, last)).collect::<Result<Vec<_>, _>>()?;
            entries.sort_by(|a, b| a.0.total_cmp(&b.0));
            let all: Value = entries.into_iter().map(|e| e.1).collect();
            snap = found_snapshot(&song, &all, req.get("kept"), req.get("file"));
            saved = Some(all);
        }
        Some(_) => return Err("\"drops\" must be a list of drops ([] for none), or null".into()),
    }
    let mine = saved.is_some();
    change_user(root, |u| {
        put(u, "drops", &title, saved);
        put(u, "found_drops", &title, snap); // the finder's drops a list keeps as found: saved with it
    })?;
    let cfg = config::load(root, None, true)?;
    let pinned = &cfg["drops"][&title];
    say(&json!({"saved": user_file(root).to_string_lossy(), "pinned": pinned, "kept": kept_list(&song, &cfg), "source": source(mine, pinned)}));
    Ok(0)
}

/// {"song": title} -> {"title", "cover": five colours from its cover, "emblem": the channel's own, "palettes": {name: five},
/// "colors": the song's own (user.json [colors]) or null, "lightness": the Oklab lightness the looks were tested with, per
/// stop}: what the app's Colors sheet starts from. Colours are "#rrggbb", background to hot accent. {"song", "set": {...} |
/// null} saves the song's own colours instead, and how its picture reacts (colors::tuning says what they may hold; null or {}:
/// none, the look's own colours and Settings' reactions again) -> {"saved", "colors"}.
fn song_colors(root: &Path, req: &Value) -> Result<i32, String> {
    let song = song_path(root, need(req, "song")?)?;
    let title = title_of(&song);
    if let Some(set) = req.get("set") {
        let own = colors::tuning(set, &scenes::palette_names(root)?)?.map(|t| t.json());
        change_user(root, |u| put(u, "colors", &title, own.clone()))?;
        say(&json!({"saved": user_file(root).to_string_lossy(), "colors": own}));
        return Ok(0);
    }
    let cfg = config::load(root, None, true)?;
    let art = cover_art(root, &cfg, &song)?; // kept on disk like the pictures' (ffmpeg: 0.3 s)
    let palettes: Map<String, Value> = scenes::palette_hex(root)?.into_iter().map(|(k, v)| (k, json!(v))).collect();
    say(&json!({"title": title, "cover": cover::palette(&art), "emblem": colors::emblem_palette(), "palettes": palettes, "colors": cfg["colors"][&title],
                "lightness": colors::LC.map(|c| c.0)}));
    Ok(0)
}

/// {} -> {"gpu": {"maker": "AMD", "codec": "h264_amf"} | null}: the graphics card encoder a render here would use with [video]
/// encoder = "gpu" (the first of NVIDIA, AMD, Intel whose test encode decodes right). A second or two: a test encode per mode
/// tried.
fn encoders() -> Result<i32, String> {
    say(&json!({"gpu": encode::gpu_encoder().map(|g| json!({"maker": g.maker, "codec": g.codec}))}));
    Ok(0)
}

/// {"song": title, "start": seconds, "seconds": 10, "out": "clip.wav"} -> {"path"}: that stretch of the song as 16-bit WAV,
/// decoded by ffmpeg exactly as the analysis hears it (the edit list honoured).
fn audio(root: &Path, req: &Value) -> Result<i32, String> {
    let song = song_path(root, need(req, "song")?)?;
    let out = PathBuf::from(py::show(need(req, "out")?));
    let num = |k: &str, otherwise: f64| req.get(k).map_or(Ok(otherwise), number);
    let (start, dur) = (num("start", 0.0)?.max(0.0), num("seconds", 10.0)?.clamp(0.5, 1800.0)); // a whole song: timing lyrics
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let mut rate = "48000";
    if dur > 900.0 {
        // past 15 minutes: no more memory in the app than 15. When ffprobe cannot say: the long side, so that it fits
        let mut probe = Command::new("ffprobe");
        probe.args(["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0"]).arg(&song);
        let said = encode::output(&mut probe, Duration::from_secs(30)).ok();
        let long = said.and_then(|r| String::from_utf8_lossy(&r.stdout).trim().parse::<f64>().ok()).is_none_or(|s| s - start > 900.0);
        rate = if long { "24000" } else { "48000" };
    }
    let part = out.with_file_name(format!("{}.{}.part.wav", title_of(&out), std::process::id())); // a killed cut leaves no half clip under the name
    let mut cut = Command::new("ffmpeg");
    cut.args(["-y", "-v", "error", "-ss", &format!("{start:.3}"), "-t", &format!("{dur:.3}"), "-i"]).arg(&song);
    cut.args(["-vn", "-ac", "2", "-ar", rate, "-c:a", "pcm_s16le"]).arg(&part);
    let done = match encode::output(&mut cut, Duration::from_secs(120)) {
        Err(e) if e.kind() == std::io::ErrorKind::TimedOut => Err("cutting the song took too long: is the drive it is on still there?".into()),
        Err(e) => Err(format!("ffmpeg could not be started: {e}")),
        Ok(r) if !r.status.success() => {
            let said = String::from_utf8_lossy(&r.stderr).trim().chars().rev().take(300).collect::<Vec<_>>();
            Err(format!("ffmpeg could not cut the song: {}", said.into_iter().rev().collect::<String>()))
        }
        Ok(_) => config::replace(&part, &out).map_err(|e| format!("{}: {e}", out.display())),
    };
    let _ = std::fs::remove_file(&part); // whatever happened, no half clip stays
    done?;
    say(&json!({"path": out.to_string_lossy(), "start": start, "seconds": dur}));
    Ok(0)
}

/// {"song": title, "fps": 60, "out": path} -> {"path", "title", "fps", "frames", "seconds", "drums", "drops", "parts"}: the song written down for
/// another program (docs/SCORE.md).
fn score(root: &Path, req: &Value) -> Result<i32, String> {
    let song = song_path(root, need(req, "song")?)?;
    let fps = req.get("fps").map_or(Ok(60.0), number)?;
    say(&crate::score::write(root, &song, fps as usize, Path::new(&py::show(need(req, "out")?)))?);
    Ok(0)
}

/// {} -> {"ready": bool, "to_fetch": bytes}: is the speech model (that times lyrics) here. {"fetch": true} downloads what is
/// missing first, with {"event": "progress", "done": bytes, "total": bytes} lines.
fn speech_model(req: &Value) -> Result<i32, String> {
    if given(req.get("fetch")).is_some() {
        let mut last: Option<Instant> = None;
        speech::fetch(&mut |done, total| {
            if done >= total || last.is_none_or(|t| t.elapsed() >= Duration::from_millis(250)) {
                last = Some(Instant::now());
                say(&json!({"event": "progress", "done": done, "total": total}));
            }
        })?;
    }
    say(&json!({"ready": speech::ready(), "to_fetch": speech::to_fetch()}));
    Ok(0)
}

const COMMANDS: &str = "info, render, still, stills, live, covers, settings, timeline, drops, audio, score, lyrics, speech, colors or encoders";

fn command(root: &Path, args: &[String]) -> Result<i32, String> {
    let cmd = args.first().map_or("", String::as_str);
    match cmd {
        "info" => return info(root),
        "stills" => return stills::lane(root), // requests one a line, as they come
        "live" => return live::live(root),     // the same
        "render" | "still" | "covers" | "settings" | "timeline" | "drops" | "audio" | "score" | "lyrics" | "speech" | "colors" | "encoders" => {}
        _ => return Err(format!("say what to do: {COMMANDS} (waveform-engine api)")),
    }
    let mut rest = Lines::default();
    let req: Value = match args.get(1) {
        None if cmd == "render" => rest.first_json()?.unwrap_or_else(|| json!({})), // stdin stays open: it can be paused
        from => {
            let mut src = Vec::new();
            match from {
                Some(path) => src = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?,
                None => {
                    std::io::stdin().lock().read_to_end(&mut src).map_err(|e| e.to_string())?;
                }
            }
            let src = src.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&src);
            if src.is_empty() { json!({}) } else { serde_json::from_slice(src).map_err(|e| format!("the request is not JSON: {e}"))? }
        }
    };
    if !req.is_object() {
        return Err("the request must be a JSON object".into());
    }
    match cmd {
        "render" => render(root, &req, rest),
        "still" => stills::still(root, &req),
        "covers" => covers(root, &req),
        "settings" => settings(root, &req),
        "timeline" => timeline(root, &req),
        "drops" => drops(root, &req),
        "audio" => audio(root, &req),
        "score" => score(root, &req),
        "lyrics" => crate::api_lyrics::lyrics(root, &req),
        "speech" => speech_model(&req),
        "colors" => song_colors(root, &req),
        _ => encoders(),
    }
}

pub fn main(args: &[String]) -> i32 {
    guarded(|| command(&crate::root()?, args)).unwrap_or_else(|e| {
        say(&json!({"event": "error", "message": e})); // a wrong request, a broken settings file, anything else: as words
        2
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_checked_one_by_one() {
        let ok = json!({"video": {"encoder": "gpu"}, "react": {"camera": 1}, "added_songs": ["a.wav"], "look": {"rings": {"emblem": "wave"}}});
        assert_eq!(
            clean(&ok).unwrap(),
            json!({"video": {"encoder": "gpu"}, "react": {"camera": 1.0}, "added_songs": ["a.wav"], "look": {"rings": {"emblem": "wave"}}})
        );
        for (bad, why) in [
            (json!({"react": {"camera": 9}}), "\"react.camera\" must be between 0.0 and 2.0"),
            (json!({"react": {"camera": true}}), "\"react.camera\" must be a number"),
            (json!({"look": {"rings": {"emblem": 3}}}), "\"look.rings\" must be a table of look: ring style"),
            (json!({"video": {"encoder": "fast"}}), "\"video.encoder\" must be one of: cpu, gpu"),
            (json!({"look": {"hidden": "ocean"}}), "\"look.hidden\" must be a list of looks"),
            (json!({"look": {"lyrics": 1}}), "\"look.lyrics\" must be true or false"),
            (json!({"added_songs": "x"}), "\"added_songs\" must be a list of file paths"),
            (json!({"quality": {"draft": {}}}), "\"quality\" is not a setting a front end may change"),
            (json!({"video": 3}), "\"video\" is not a setting a front end may change"),
        ] {
            assert_eq!(clean(&bad).unwrap_err(), why);
        }
    }

    #[test]
    fn only_what_differs_is_kept_but_a_choice_stays() {
        let base = json!({"video": {"quality": "high"}, "react": {"flash": 1}, "songs_dir": r"C:\Songs"});
        let new = json!({"video": {"quality": "high"}, "react": {"flash": 1.0}, "songs_dir": "c:/songs/"});
        assert!(changed(&new, &base, &json!({})).is_empty());
        let kept = json!({"video": {"quality": "high"}});
        assert_eq!(Value::Object(changed(&new, &base, &kept)), kept);
        let other = json!({"video": {"quality": "draft"}, "react": {"flash": 0.5}});
        assert_eq!(Value::Object(changed(&other, &base, &json!({}))), other);
    }

    #[test]
    fn a_drop_as_the_settings_write_it() {
        let entry = |x: Value| drop_entry(&x, 60.0, Some(50.0)).map(|e| e.1);
        assert_eq!(entry(json!(30.5)), Ok(json!(30.5)));
        assert_eq!(entry(json!(31.2344)), Ok(json!(31.234)));
        assert_eq!(entry(json!("45 soft")), Ok(json!("45.00 soft")));
        assert_eq!(entry(json!("30.0834 Soft ")), Ok(json!("30.083 soft")));
        assert_eq!((entry(json!("0:20.5")), entry(json!("0:45 soft"))), (Ok(json!(20.5)), Ok(json!("45.00 soft"))));
        assert_eq!(entry(json!(0.0004)).unwrap_err(), "a drop at 0.000 s is outside the song (0 to 60.0 s)");
        assert_eq!(entry(json!(50.5)).unwrap_err(), "a drop at 50.500 s is after the music ends: the last place a drop can start is 50.000 s");
        assert_eq!(entry(json!("soon")).unwrap_err(), "\"soon\" is not a drop: a time in seconds, or \"<seconds> soft\"");
        assert!(entry(json!(true)).is_err());
    }
}
