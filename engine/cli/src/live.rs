//! api live: the app's live preview. A look on a song, drawn at any moment that is asked for, as often as it is asked: the app plays the
//! song and asks for the picture of where the sound is. What is shown is what a still, and the video, would show at that moment (without
//! the title card and the fades at both ends).
//!
//! stdin, a JSON object a line:
//!
//!     {"song", "look", "seed", "ring", "palette", "colors", "mood", "mood_scale", "width": 640, "height": 360, "samples": 2}
//!                            what to show, as a `still` item has it; again for another look, song or setting (user.json is read again)
//!     {"t": 61.25}           the picture at that second
//!
//! stdout: {"event": "ready", "look", "ring", "seconds": 180.0, "drops": [[61.2, true], ..], "moments": {"calm", "groove", "drop"}} when it can
//! draw, or {"event": "error", "message"}; for each moment a line {"event": "frame", "t": 61.25, "bytes": n} and then n bytes: the
//! picture, 8 bits of red, green and blue a pixel, the top row first. Of several moments that wait, only the last is drawn. The end of
//! stdin ends the process.

use std::cell::RefCell;
use std::io::Write;
use std::path::Path;
use std::rc::Rc;

use serde_json::{Value, json};
use waveform_core::analysis::{frame_at, ms_of};
use waveform_core::{config, py};
use waveform_gpu::{Scene, Shot};

use crate::api::{need, say};
use crate::guarded;
use crate::lines::{Lines, Next};
use crate::stage::{find_song, moments};
use crate::stills::{Kept, Request, number};

/// The look that is shown, ready to draw.
struct Shown {
    world: Rc<RefCell<Scene>>,
    ring: Option<Rc<RefCell<Scene>>>,
    pal: Vec<[f32; 3]>,
    seed: f64,
}

fn show(root: &Path, kept: &mut Kept, req: &Value) -> Result<Shown, String> {
    let cfg = config::load(root, None, true)?;
    let path = find_song(&cfg, Some(&py::show(need(req, "song")?)), "preview_song")?;
    let size = (number(req, "width", 640.0)? as usize, number(req, "height", 360.0)? as usize, number(req, "samples", 2.0)? as usize);
    if !(64..=3840).contains(&size.0) || !(36..=2160).contains(&size.1) || !(1..=8).contains(&size.2) {
        return Err("a live picture is 64 to 3840 pixels wide, with 1 to 8 samples".into());
    }
    let (song, stage) = kept.ready(root, &cfg, &path, size)?;
    let request = Request::new(root, cfg, &json!({}), song)?;
    let look = request.look(req.get("look"))?;
    let (world, ask, ring_name) = request.set(req, &look, song, stage)?;
    stage.dress(&request.cfg, song, &ask, &world.borrow(), None)?;
    let pal = stage.pal(song, &world.borrow().meta, &ask)?;
    let ring = stage.ring(&world.borrow(), &ask)?;
    world.borrow().reset();
    let shown = Shown { world, ring, pal, seed: ask.seed };
    draw(song.f.n / 3, &shown, kept)?; // the first picture of a look takes longest: its tables are worked out now, not as the sound starts
    let (song, _) = kept.held().ok_or("no song")?;
    let at = |i: usize| py::round_to(i as f64 / song.f.fps as f64, 3);
    let [calm, groove, drop] = moments(&song.f).map(|m| at(m.1));
    let drops: Vec<Value> = song.f.part.events.iter().map(|e| json!([e.0, e.2])).collect();
    say(&json!({"event": "ready", "look": look, "ring": ring_name, "seconds": py::round_to(song.f.duration, 3), "drops": drops,
                "moments": {"calm": calm, "groove": groove, "drop": drop}}));
    Ok(shown)
}

/// Frame i of what is shown.
fn draw(i: usize, shown: &Shown, kept: &mut Kept) -> Result<Vec<u8>, String> {
    let (song, stage) = kept.held().ok_or("no song is shown yet")?;
    let shot = Shot { mix: 0.0, pal: &shown.pal, seed: shown.seed, fade: 1.0, overlay: 0.0 };
    let mut ring = shown.ring.as_ref().map(|r| r.borrow_mut());
    Ok(stage.eng.frame(&song.f, i.min(song.f.n - 1), &mut shown.world.borrow_mut(), None, ring.as_deref_mut(), &shot))
}

pub fn live(root: &Path) -> Result<i32, String> {
    let (mut kept, mut lines, mut shown) = (Kept::default(), Lines::default(), None::<Shown>);
    loop {
        let mut line = match lines.next(true) {
            Next::End => return Ok(0),
            Next::Nothing => continue,
            Next::Line(line) => line,
        };
        // A moment that a newer line has overtaken is not drawn.
        while line.starts_with(b"{\"t\"") {
            match lines.next(false) {
                Next::Line(newer) => line = newer,
                _ => break,
            }
        }
        if line.trim_ascii().is_empty() {
            continue;
        }
        let done = guarded(|| {
            let req: Value =
                serde_json::from_slice(line.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&line)).map_err(|e| format!("the request is not JSON: {e}"))?;
            let Some(t) = req.get("t") else {
                shown = None;
                shown = Some(show(root, &mut kept, &req)?);
                return Ok(());
            };
            let t = t.as_f64().filter(|t| t.is_finite()).ok_or("\"t\" must be a number of seconds")?;
            let shown = shown.as_ref().ok_or("say what to show first")?;
            let fps = kept.held().map_or(60, |(song, _)| song.f.fps);
            let px = draw(frame_at(ms_of(t.max(0.0)), 1000, fps).max(0) as usize, shown, &mut kept)?;
            let mut out = std::io::stdout().lock();
            let head = format!("{{\"event\": \"frame\", \"t\": {t}, \"bytes\": {}}}\n", px.len());
            out.write_all(head.as_bytes()).and_then(|()| out.write_all(&px)).and_then(|()| out.flush()).map_err(|e| e.to_string())
        });
        if let Err(e) = done {
            say(&json!({"event": "error", "message": e}));
        }
    }
}
