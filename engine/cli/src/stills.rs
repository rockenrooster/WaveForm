//! Pictures for the app's gallery (api still, api stills): one song's looks, each as its video would show it.

use std::io::BufRead;
use std::path::Path;
use std::ptr::null_mut;

use serde_json::{Value, json};
use waveform_core::cache::{self, Asked};
use waveform_core::looks::{self, Picker};
use waveform_core::lyrics::{Lyric, parse_lrc, path_for, read_text_any};
use waveform_core::scenes::{self, Manifest};
use waveform_core::{colors, config, py, timing};
use waveform_gpu::lyrics::{LAYOUT, Track};
use waveform_image::file;
use waveform_image::pil::Img;
use windows_sys::Win32::System::Console::{GetStdHandle, STD_INPUT_HANDLE};
use windows_sys::Win32::System::Pipes::PeekNamedPipe;

use crate::api::{given, need, say, seed_of};
use crate::guarded;
use crate::stage::{Ask, Song, Stage, find_song, frame_index, load_song};

/// Width, height and samples of a picture.
type Size = (usize, usize, usize);
/// The app's own pictures: what a `stills` process gets ready for before it is asked.
const APP: Size = (640, 360, 2);

/// Every shader file's path, size and modified time: one edited, added or removed changes it.
fn shaders_stamp(root: &Path) -> scenes::Stamp {
    scenes::stamp(&["scenes", "lib", "post"].map(|d| root.join("shaders").join(d)))
}

/// What the pictures of one request share.
struct Request<'a> {
    root: &'a Path,
    cfg: Value,
    man: Manifest,
    palettes: Vec<String>,
    /// the palette asked for (for every picture), else each look's own
    palette: Option<String>,
    /// "auto": the one its video has
    ring: String,
    seed: f64,
    lines: Vec<Lyric>,
}

impl Request<'_> {
    /// One of its pictures, with its ring and its seed: `it` is its {"look", "at", "out", "colors", "seed", "ring", "palette"}, the
    /// look resolved.
    fn picture(&self, it: &Value, look: &str, at: &str, song: &mut Song, stage: &mut Stage) -> Result<(Img, String, f64), String> {
        let world = stage.scene(look)?;
        let (meta, rings) = (world.borrow().meta.clone(), world.borrow().rings.clone());
        // a kept channel look keeps the colours it was made with
        let kept_colors = it.get("palette").and_then(Value::as_str).filter(|p| ["cover", "emblem"].contains(p));
        let palette = match &self.palette {
            Some(p) => p.clone(),
            None if meta.is_emblem() => kept_colors.or(self.cfg["look"]["emblem_colors"].as_str()).unwrap_or("cover").to_owned(),
            None => "cover".into(),
        };
        let seed = seed_of(it.get("seed"))?;
        // the ring its video has: the kept look's own, the one chosen for this look, or the one that goes with the seed
        let mut ring = self.ring.clone();
        if ring == "auto" {
            let kept = it.get("ring").and_then(Value::as_str).unwrap_or("");
            let listed = |r: &str| rings.iter().any(|w| w == r).then(|| r.to_owned());
            if let Some(r) = listed(kept.strip_prefix("circle_").unwrap_or(kept)).or_else(|| listed(self.cfg["look"]["rings"][look].as_str()?)) {
                ring = r;
            } else if let Some(seed) = seed {
                let id = Picker::new(self.root, &self.cfg)?.ring_for(look, Some(song.mood()), seed)?;
                ring = id.strip_prefix("circle_").unwrap_or(&id).to_owned();
            }
        }
        let ask = Ask {
            palette,
            ring: ring.clone(),
            no_disc: false,
            seed: seed.unwrap_or(self.seed),
            tuning: colors::tuning(it.get("colors").unwrap_or(&self.cfg["colors"][song.name()]), &self.palettes)?,
        };
        (stage.eng.lyrics, stage.eng.layout) = (None, (0.0, 1.0));
        if !self.lines.is_empty() {
            // the song's lyrics, as its video shows them
            let pal = stage.pal(song, &meta, &ask)?;
            let font = self.cfg["title"]["font"].as_str().unwrap_or("");
            stage.eng.lyrics = Some(Track::new(self.lines.clone(), &timing::style_for(&self.cfg, &song.name()), &pal, font, !meta.is_emblem())?);
            if self.cfg["look"]["lyrics_room"].as_bool().unwrap_or(true) {
                stage.eng.layout = LAYOUT;
            }
        }
        let i = frame_index(&song.f, at)?;
        let img = stage.shot(&self.cfg, song, &world, i, &ask)?;
        Ok((img, if ring == "auto" { rings.first().cloned().unwrap_or_default() } else { ring }, ask.seed))
    }
}

/// What a request sets up stays for the next one: the song's analysis and cover, the pictures made of the cover, the graphics
/// and every scene compiled (a second or more to start, against tens of milliseconds a picture after that). Each is made again
/// when what it came from has changed meanwhile: the song's file (another song: all that is the song's), its drops or a setting
/// that changes its analysis, a shader on disk, the picture's size.
#[derive(Default)]
struct Kept {
    song: Option<(String, Asked, Song)>,
    stage: Option<(Size, scenes::Stamp, Stage)>,
}

impl Kept {
    /// The song and the stage for a request.
    fn ready(&mut self, root: &Path, cfg: &Value, path: &Path, size: Size) -> Result<(&mut Song, &mut Stage), String> {
        let whole = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
        let file = format!("{}|{}", whole.display(), cache::file_id(path).map_err(|e| format!("{}: {e}", path.display()))?);
        let asked = Asked::of(path, cfg);
        if self.song.as_ref().is_some_and(|s| s.0 != file) {
            self.song = None;
        }
        match &mut self.song {
            Some((_, before, _)) if *before == asked => {}
            Some((_, before, song)) => {
                song.heard_again(cache::features_with(root, path, 60, cfg)?); // its cover and the pictures made of it stay
                *before = asked;
            }
            None => {
                self.song = Some((file, asked, load_song(root, cfg, path, 60)?));
            }
        }
        let stamp = shaders_stamp(root);
        if self.stage.as_ref().is_none_or(|s| s.0 != size || s.1 != stamp) {
            self.stage = None; // the graphics of the one before go first
            self.stage = Some((size, stamp, Stage::new(root, size.0, size.1, size.2)?));
        }
        Ok((&mut self.song.as_mut().unwrap().2, &mut self.stage.as_mut().unwrap().2))
    }

    /// One `still` request: a line answered for each of its pictures as it is written, in order. A picture that fails says so
    /// and the rest go on.
    fn batch(&mut self, root: &Path, req: &Value) -> Result<(), String> {
        let cfg = config::load(root, None, true)?; // read again for every request
        let number = |key: &str, otherwise: f64| match req.get(key) {
            Some(v) => v.as_f64().or_else(|| v.as_str().and_then(py::to_float)).ok_or_else(|| format!("{} is not a number", py::repr(v))),
            None => Ok(otherwise),
        };
        let items: Vec<&Value> = match given(req.get("items")).and_then(Value::as_array) {
            Some(all) => all.iter().collect(),
            None => need(req, "out").map(|_| vec![req])?,
        };
        let path = find_song(&cfg, Some(&py::show(need(req, "song")?)), "preview_song")?;
        let size = (number("width", 960.0)? as usize, number("height", 540.0)? as usize, number("samples", 2.0)? as usize);
        let (song, stage) = self.ready(root, &cfg, &path, size)?;
        let no_rings = req.get("ring").is_none() && !cfg["look"]["circle"].as_bool().unwrap_or(true);
        let lrc = path_for(root, &song.name());
        let mut lines = Vec::new();
        if timing::wanted(&cfg, &song.name()) && lrc.is_file() {
            lines = parse_lrc(&read_text_any(&lrc).map_err(|e| format!("{}: {e}", lrc.display()))?, Some(song.f.duration));
        }
        let request = Request {
            root,
            man: scenes::manifest(root)?,
            palettes: scenes::palette_names(root)?,
            palette: req.get("palette").map(py::show),
            ring: if no_rings { "none".into() } else { req.get("ring").map_or("auto".into(), py::show) },
            seed: number("seed", 0.37)?,
            lines,
            cfg,
        };
        for it in items {
            let at = it.get("at").map_or("drop".into(), py::show);
            let mut look = it.get("look").map_or("default".into(), py::show);
            let done = guarded(|| {
                look = looks::resolve(&look, &request.cfg, &request.man)?.unwrap_or_else(|| looks::default_look(&request.cfg).to_owned());
                let out = py::show(need(it, "out")?);
                let (img, ring, seed) = request.picture(it, &look, &at, song, stage)?;
                file::save(Path::new(&out), &img)?;
                Ok((out, ring, seed))
            });
            say(&match done {
                Ok((out, ring, seed)) => json!({"path": out, "look": look, "at": at, "ring": ring, "seed": seed}),
                Err(e) => json!({"path": null, "look": look, "at": at, "message": e}), // a scene that does not compile, a full disk
            });
        }
        Ok(())
    }

    /// The next step of getting ready before the first request, `left` the scenes still to compile: the graphics for the app's
    /// pictures, then every scene the app shows, in the order it asks for them (the Default looks, the rings, the worlds, the
    /// new ones, the legacy ones; not those in testing). False: nothing is left to do. A scene that does not compile is left for
    /// its picture to say so.
    fn warm(&mut self, root: &Path, left: &mut Option<Vec<String>>) -> Result<bool, String> {
        if self.stage.is_none() {
            self.stage = Some((APP, shaders_stamp(root), Stage::new(root, APP.0, APP.1, APP.2)?));
            return Ok(true);
        }
        let left = match left {
            Some(l) => l,
            None => {
                let man = scenes::manifest(root)?;
                let rank = |m: &scenes::Meta| ["optin", "circle", "main", "pick", "legacy"].iter().position(|r| m.has_role(r));
                let mut all: Vec<(usize, String)> = man.0.iter().filter_map(|m| Some((rank(m)?, m.id.clone()))).collect();
                all.sort_by(|a, b| b.cmp(a)); // the last is the next
                left.insert(all.into_iter().map(|s| s.1).collect())
            }
        };
        match (&mut self.stage, left.pop()) {
            (Some((APP, _, stage)), Some(id)) => {
                let _ = stage.scene(&id);
                Ok(true)
            }
            _ => Ok(false), // all done, or a request made other graphics meanwhile
        }
    }
}

/// {"song": title, "look": visual id | "default", "at": "calm" | "groove" | "drop" | seconds, "width": 960, "height": 540,
/// "ring": "auto", "seed": 0.37, "out": "file.png" | "file.jpg"} -> {"path", "look", "at", "ring", "seed"}
///
/// Several pictures of one song in one go (the app's gallery): "items": [{"look", "at", "out"}, ...] instead of look/at/out. The
/// song is analysed and the GPU set up once; one {"path", "look", "at"} line per picture as it is written, in order. A picture
/// that fails gives {"path": null, "look", "at", "message"} and the rest go on. An item's "colors" are the song's own colours
/// for that picture (null: none), in place of the saved ones (the app's Colours sheet shows them before they are saved). Its "seed"
/// is the variation of the look (0..1): the picture is then the video that a `render` with this look and seed makes, its ring too.
/// Its "ring" (a style, "circle_spikes" or "spikes") and "palette" are those of a look the song keeps (`info`'s "look"), where the
/// look still has them.
pub fn still(root: &Path, req: &Value) -> Result<i32, String> {
    Kept::default().batch(root, req).map(|()| 0)
}

/// The app's picture lane: `still` requests, one JSON object a line on stdin, each answered as `still` answers it, then {"event":
/// "batch"} closes it (a request that fails says {"event": "error", "message"} first). The end of stdin ends the process.
///
/// While no request waits, the process gets ready for one (Kept::warm), a request taking its turn between two steps. The app
/// keeps one such process spare, for the moment it must end the one at work (another song asked for while it is busy).
pub fn lane(root: &Path) -> Result<i32, String> {
    let (mut kept, mut lines) = (Kept::default(), Lines::default());
    let (mut warming, mut left) = (true, None);
    loop {
        match lines.next(!warming) {
            Next::Nothing => warming = guarded(|| kept.warm(root, &mut left)).unwrap_or(false),
            Next::End => return Ok(0),
            Next::Line(line) => {
                let done = guarded(|| {
                    let line = line.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&line);
                    let req: Value = serde_json::from_slice(line).map_err(|e| format!("the request is not JSON: {e}"))?;
                    if !req.is_object() {
                        return Err("the request must be a JSON object".into());
                    }
                    kept.batch(root, &req)
                });
                if let Err(e) = done {
                    say(&json!({"event": "error", "message": e})); // a song that cannot be read, a wrong request
                }
                say(&json!({"event": "batch"}));
            }
        }
    }
}

/// The lines on stdin, read on this thread only. Whether one has come is asked of the pipe (PeekNamedPipe), which does not wait.
/// A thread waiting in a read of stdin would make the process hang: Windows holds every DLL loaded meanwhile (the graphics
/// driver's) until that read returns, as each DLL's C runtime asks the standard handles what they are when it starts.
#[derive(Default)]
struct Lines {
    held: Vec<u8>,
    ended: bool,
}

enum Next {
    Line(Vec<u8>),
    /// none has come yet, and it was not to wait for one
    Nothing,
    End,
}

/// Bytes, or the pipe's end, are there to read without waiting.
fn waiting() -> bool {
    let mut there = 0u32;
    // SAFETY: only asks how much is there; every buffer it could fill is absent.
    let ok = unsafe { PeekNamedPipe(GetStdHandle(STD_INPUT_HANDLE), null_mut(), 0, null_mut(), &mut there, null_mut()) };
    ok == 0 || there > 0 // an error is the pipe's end (or not a pipe): the read says
}

impl Lines {
    fn next(&mut self, wait: bool) -> Next {
        loop {
            if let Some(end) = self.held.iter().position(|b| *b == b'\n') {
                let rest = self.held.split_off(end + 1);
                return Next::Line(std::mem::replace(&mut self.held, rest));
            }
            if self.ended {
                let last = std::mem::take(&mut self.held);
                return if last.is_empty() { Next::End } else { Next::Line(last) };
            }
            if !wait && !waiting() {
                return Next::Nothing;
            }
            let mut stdin = std::io::stdin().lock(); // all it reads is taken at once: nothing waits in its own buffer
            let n = stdin.fill_buf().map_or(0, |b| {
                self.held.extend_from_slice(b);
                b.len()
            });
            stdin.consume(n);
            self.ended = n == 0;
        }
    }
}
