//! One song's lyrics for the app: as they stand, given, timed by hand or by listening, on or off, their style (api lyrics).

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use waveform_core::lyrics::{EditorLine, STYLES, editor_lines, parse_lrc, path_for, read_text_any};
use waveform_core::{config, py, timing};

use crate::api::{change_user, given, list, need, put, say, song_path};
use crate::pipeline::title_of;
use crate::speech;

fn failed(path: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |e| format!("{}: {e}", path.display())
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    config::write_atomic(path, text.as_bytes()).map_err(failed(path))
}

fn rename(from: &Path, to: &Path) -> Result<(), String> {
    config::replace(from, to).map_err(failed(from))
}

/// Gone, or it was not there.
fn remove(path: &Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(failed(path)(e)),
        _ => Ok(()),
    }
}

fn json_lines(lines: &[EditorLine]) -> Value {
    lines.iter().map(EditorLine::json).collect()
}

/// A song's lyric files.
struct Files {
    title: String,
    /// lyrics/<title>.lrc: the timing
    lrc: PathBuf,
    /// lyrics/<title>.txt: the words given in the app, not timed
    txt: PathBuf,
    /// lyrics/<title>.before.lrc: what a timing by hand replaced
    before: PathBuf,
    /// lyrics/<title>.lrc.old: a timing put aside
    old: PathBuf,
}

impl Files {
    fn read(&self) -> Result<String, String> {
        read_text_any(&self.lrc).map_err(failed(&self.lrc))
    }

    /// The timing is the owner's: set by hand, or an LRC given.
    fn own(&self) -> bool {
        self.lrc.is_file() && self.read().is_ok_and(|body| !timing::is_auto(&body))
    }

    /// "text": lyrics given in the app. Plain text is kept to be timed and wins over the song's tags; LRC text (with times) is
    /// used as it is; "" forgets what the app was given. The old timing goes either way (the owner's own LRC is kept beside it).
    ///
    /// Words that are the lines the LRC already times (Save pressed on the way out, a blank line added) leave the timing and its
    /// way back as they are. New words take a timing by hand with them only where they changed: a line that is the same keeps
    /// its times, one corrected a little keeps its start, a new one waits to be set.
    fn give(&self, root: &Path, text: &str) -> Result<(), String> {
        let text = text.replace("\r\n", "\n");
        let text = py::strip(&text);
        let mut carried = Vec::new();
        if self.lrc.is_file() && !text.is_empty() && !timing::is_lrc(text) {
            let body = self.read().unwrap_or_default();
            let old = editor_lines(&body);
            let new = timing::written_lines(text, timing::skip_parens(&config::load(root, None, true)?, &self.title));
            if !old.is_empty() && old.iter().map(|l| py::split(&l.text).collect::<Vec<_>>()).eq(new.iter().map(|l| py::split(l).collect::<Vec<_>>())) {
                return write(&self.txt, &format!("{text}\n"));
            }
            if timing::is_hand(&body) {
                carried = timing::carry_times(&old, &new);
            }
        }
        if self.own() {
            rename(&self.lrc, &self.old)?; // the whole of the old one, kept beside
        }
        remove(&self.lrc)?;
        remove(&self.before)?; // new words: a timing of the old ones is no way back
        if text.is_empty() {
            return remove(&self.txt);
        }
        if timing::is_lrc(text) {
            write(&self.lrc, &format!("{text}\n"))?;
            return remove(&self.txt);
        }
        write(&self.txt, &format!("{text}\n"))?;
        if carried.iter().any(|l| l.t0.is_some()) {
            write(&self.lrc, &timing::hand_lrc(&self.title, &json_lines(&carried))?)?;
        }
        Ok(())
    }

    /// "timing": {"lines": [...]}, a timing set by hand (the shape of "timed_lines"): never timed again. The timing it replaces
    /// (by listening, or an LRC given) is kept as <title>.before.lrc; the written lyrics are not touched. Times never go back.
    fn time_by_hand(&self, lines: &Value) -> Result<(), String> {
        let body = timing::hand_lrc(&self.title, lines)?;
        if self.lrc.is_file() && !timing::is_hand(&self.read()?) {
            // the first save by hand keeps what it replaces: a copy (the song has an LRC at every moment) of its own bytes (a
            // file in another code page stays whole)
            let part = self.before.with_file_name(format!("{}.before.lrc.{}.part", self.title, std::process::id()));
            std::fs::copy(&self.lrc, &part).map_err(failed(&part))?;
            rename(&part, &self.before)?;
        }
        write(&self.lrc, &body)
    }

    /// "forget_timing": the timing by hand goes (kept as <title>.lrc.old) and the one before it comes back.
    fn forget_timing(&self) -> Result<(), String> {
        if self.lrc.is_file() && timing::is_hand(&self.read()?) {
            rename(&self.lrc, &self.old)?;
        }
        if self.before.is_file() { rename(&self.before, &self.lrc) } else { Ok(()) }
    }

    /// "time": the written lyrics timed now, by listening. The share of the words the model heard; None when nothing was timed,
    /// or a timing by hand saved meanwhile was kept.
    fn time(&self, root: &Path, song: &Path) -> Result<Option<f64>, String> {
        let title = &self.title;
        let (text, _) =
            speech::written(root, song).ok_or_else(|| format!("{title} has no lyrics to time: give them in the app, or in the song file's tags"))?;
        if timing::is_lrc(&text) {
            return write(&self.lrc, &text).map(|()| None);
        }
        if !speech::ready() {
            return Err("The speech model is not downloaded yet (Settings, Lyrics).".into());
        }
        let seen = if self.lrc.is_file() { Some(self.read()?) } else { None };
        let skip = timing::skip_parens(&config::load(root, None, true)?, title);
        let mut say = |x: f64| say(&json!({"event": "progress", "frac": py::round_to(x, 3)}));
        let (body, heard) = speech::time_lyrics(song, &text, 0.0, &mut say, skip)?;
        Ok(timing::write_if_unchanged(&self.lrc, &body, seen.as_deref())?.then_some(heard))
    }
}

/// {"song": title} -> the song's lyrics as they stand: {"lines": [[start, text], ...] (timed; else []), "timed": "auto" (by
/// listening) | "hand" (set in the app's timing editor) | "own" (an LRC given) | null, "written": text | null, "from": "app" |
/// "song" | null, "on": bool, "model": bool (the speech model is here), "to_fetch": bytes, "timed_lines": [{"t0": seconds |
/// null, "text", "words": [word starts], "end": seconds | null, "check": "unheard" | "odd" | "moved" | null, "out"}, ...]
/// (every line in song order, for the timing editor; from the song's own LRC tag when nothing is timed yet; written lines a
/// timing lacks are in it, untimed), "written_lines": [the lines to time, when not timed], "marked": bool (the timing carries
/// its doubts: false for an automatic one made before they were marked), "before": bool (a timing by hand keeps the one it
/// replaced, which "forget_timing" brings back)}.
///
/// What changes them, in the same request, before the answer: "text", "timing", "forget_timing" and "time" (Files' own words
/// say what each does);
///   "on": bool     the song's lyrics in its video, or not (user.json "lyrics_off");
///   "skip_parens": bool  leave the song's words in ( ) out (user.json "lyrics_no_parens"); the timing made with the other
///                  choice goes, so they are timed again;
///   "style": name  the song's own lyrics style, or null for Settings' (user.json "lyrics_styles"). The answer has "style" (its
///                  own or null) and "default_style" (Settings');
///   "time": true   {"event": "progress", "frac"} lines first; the answer then has "heard": the share of the words heard.
pub fn lyrics(root: &Path, req: &Value) -> Result<i32, String> {
    let song = song_path(root, need(req, "song")?)?;
    let title = title_of(&song);
    let lrc = path_for(root, &title);
    let beside = |end: &str| lrc.with_file_name(format!("{title}{end}"));
    let files = Files { txt: timing::text_path(root, &title), before: beside(".before.lrc"), old: beside(".lrc.old"), title: title.clone(), lrc: lrc.clone() };
    let switch = |key: &str| req.get(key).map(|v| v.as_bool().ok_or_else(|| format!("\"{key}\" must be true or false"))).transpose();

    if let Some(text) = req.get("text") {
        files.give(root, &given(Some(text)).map(py::show).unwrap_or_default())?;
    }
    if let Some(timing) = req.get("timing") {
        files.time_by_hand(&timing["lines"])?;
    }
    if given(req.get("forget_timing")).is_some() {
        files.forget_timing()?;
    }
    if let Some(style) = req.get("style") {
        if !style.is_null() && !style.as_str().is_some_and(|s| STYLES.contains(&s)) {
            return Err(format!("\"style\" must be one of: {}, or null", STYLES.join(", ")));
        }
        change_user(root, |u| put(u, "lyrics_styles", &title, Some(style.clone()).filter(|s| !s.is_null())))?;
    }
    if let Some(skip) = switch("skip_parens")? {
        change_user(root, |u| list(u, "lyrics_no_parens", &title, skip))?;
        if !files.own() {
            remove(&files.lrc)?; // the timing it had was made with the other choice
        }
        remove(&files.before)?;
    }
    if let Some(on) = switch("on")? {
        change_user(root, |u| list(u, "lyrics_off", &title, !on))?;
    }
    let heard = if given(req.get("time")).is_some() { files.time(root, &song)? } else { None };

    let cfg = config::load(root, None, true)?;
    let written = speech::written(root, &song);
    let (text, from) = written.as_ref().map_or((None, None), |(t, from)| (Some(t.as_str()), Some(*from)));
    let (mut lines, mut timed, mut kind, mut marked) = (Vec::new(), Vec::new(), None, true);
    if files.lrc.is_file() {
        let body = files.read()?;
        lines = parse_lrc(&body, None).iter().map(|l| json!([py::round_to(l.t0, 2), l.text])).collect();
        timed = editor_lines(&body); // for the app's timing editor: every line, in order
        let auto = timing::is_auto(&body);
        kind = Some(if timing::is_hand(&body) {
            "hand"
        } else if auto {
            "auto"
        } else {
            "own"
        });
        marked = kind != Some("auto") || timing::rules_of(&body).unwrap_or(0) >= 3;
    } else if let Some(text) = text.filter(|t| timing::is_lrc(t)) {
        timed = editor_lines(text); // the song's own timed lyrics, not copied yet
    }
    let skip = timing::skip_parens(&cfg, &title);
    let to_time = text.filter(|t| !timing::is_lrc(t)).map(|t| timing::written_lines(t, skip)).unwrap_or_default();
    if matches!(kind, Some("hand" | "auto")) && !to_time.is_empty() && !timing::times_lines(&timed, &to_time) {
        // A timing that lacks lines of the words (made when "Break the silence" was taken for a section label, before
        // 0.1.0.67): the editor shows them, untimed, to be set; its save writes them. A render times an automatic one again.
        timed = timing::carry_times(&timed, &to_time);
    }
    let off = cfg["lyrics_off"].as_array().is_some_and(|a| a.iter().any(|t| *t == title));
    let mut answer = json!({"song": title, "lines": lines, "timed": kind, "marked": marked, "before": files.before.is_file(), "written": text, "from": from,
        "on": !off, "model": speech::ready(), "style": cfg["lyrics_styles"][&title],
        "default_style": cfg["look"]["lyrics_style"].as_str().unwrap_or("highlight"), "skip_parens": skip, "timed_lines": json_lines(&timed),
        "written_lines": to_time, "to_fetch": speech::to_fetch()});
    if let Some(share) = heard {
        answer["heard"] = json!(py::round_to(share, 3));
    }
    say(&answer);
    Ok(0)
}
