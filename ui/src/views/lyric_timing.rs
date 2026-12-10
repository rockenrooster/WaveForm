//! Timing lyrics by hand: the art director's design, docs/LYRIC_TIMING_PLAN.md. The lyrics are the interface: the
//! song's lines in a list that plays like a lyrics screen, the sung line lit word by word. A line is set by ear (Enter
//! the moment it is sung), trimmed with Earlier and Later, and WaveForm points at the lines it doubts. Tap through
//! times a whole song with the same gesture. Every change is saved a moment later as the song's timing by hand, which
//! WaveForm never times again. The owner: "a nice intuitive interface so that users can time the lyrics themselves".

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Align2, Color32, CursorIcon, FontId, Key, Layout, Modifiers, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};
use serde_json::{Value, json};

use crate::App;
use crate::model::Lyrics;
use crate::player::{Player, Sound};
use crate::theme::{self, CAUTION, CYAN, ERROR, HAIRLINE, HAIRLINE_HOVER, HOVER, PRESSED, QUIET, R_CONTROL, R_PANEL, RAISED, TEXT, VIOLET};

/// Heard before a line.
const PRE_ROLL_S: f64 = 2.0;
/// Heard before the line above, in tap through.
const TAP_PRE_ROLL_S: f64 = 3.0;
/// Taken off every Enter: the key, the frame and the sound card are that late together (late is worse than early).
const TAP_LEAD_S: f64 = 0.06;
const NUDGE_S: f64 = 0.1;
const NUDGE_BIG_S: f64 = 0.5;
const SAVE_AFTER_S: f64 = 1.0;
/// A line starts at least this long after the line above.
const AFTER_S: f64 = 0.05;
/// Earlier and Later play the line again this long after the last press.
const REPLAY_AFTER_S: f64 = 0.35;
/// A stretch with no singing this long gets its own row in the list.
const MUSIC_S: f64 = 6.0;
const UNDO_STEPS: usize = 100;
const ROW_H: f32 = 34.0;
const MUSIC_ROW_H: f32 = 22.0;

/// Why a line's time is doubted.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Check {
    Unheard,
    Odd,
    Moved,
}

impl Check {
    fn from_name(name: &str) -> Option<Check> {
        match name {
            "unheard" => Some(Check::Unheard),
            "odd" => Some(Check::Odd),
            "moved" => Some(Check::Moved),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Check::Unheard => "unheard",
            Check::Odd => "odd",
            Check::Moved => "moved",
        }
    }

    fn words(self) -> &'static str {
        match self {
            Check::Unheard => "not heard clearly",
            Check::Odd => "timing looks odd",
            Check::Moved => "moved: check it",
        }
    }

    fn why(self) -> &'static str {
        match self {
            Check::Unheard => "WaveForm did not hear this line clearly: its time may be off",
            Check::Odd => "Sung too fast or too slow to be right, or on top of the line above",
            Check::Moved => "A line set above it pushed it later",
        }
    }
}

/// One line: its start (none: not timed yet), its words' starts (when known), when it has been sung, and a doubt.
#[derive(Clone, PartialEq, Debug)]
struct Line {
    t0: Option<f64>,
    text: String,
    words: Vec<f64>,
    end: Option<f64>,
    check: Option<Check>,
}

impl Line {
    /// Moves the line and everything timed in it.
    fn shift(&mut self, dt: f64) {
        if let Some(t) = self.t0.as_mut() {
            *t += dt;
        }
        for w in &mut self.words {
            *w += dt;
        }
        if let Some(e) = self.end.as_mut() {
            *e += dt;
        }
    }

    /// When it has been sung: its end, else about 0.42 s a word and 0.6 s more.
    fn sung_end(&self) -> Option<f64> {
        let t = self.t0?;
        Some(self.end.filter(|e| *e > t).unwrap_or(t + 0.42 * self.text.split_whitespace().count() as f64 + 0.6))
    }

    fn json(&self) -> Value {
        json!({"t0": self.t0, "text": self.text, "words": self.words, "end": self.end, "check": self.check.map(Check::name)})
    }
}

/// Sets line `i` to start at `t` (the plan's section 6). It cannot go before the line above (+0.05 s) nor past the
/// song's end; its words and end move with it, or go when they were guesses; its doubt goes. Lines after it that it
/// would now start on top of move to where the line before them has been sung, and are marked "moved". With
/// `all_after`, every line after it moves as far as it did instead. Returns true when the line above stopped it.
fn set_start(lines: &mut [Line], i: usize, t: f64, all_after: bool, song_end: f64) -> bool {
    let lo = lines[..i].iter().rev().find_map(|l| l.t0).map_or(0.0, |p| p + AFTER_S);
    let hi = (song_end - 0.1).max(lo);
    let stopped = t < lo - 1e-9;
    let t = t.clamp(lo, hi);
    let old = lines[i].t0;
    let line = &mut lines[i];
    match old {
        Some(o) if !matches!(line.check, Some(Check::Unheard | Check::Odd)) => line.shift(t - o),
        _ => {
            line.t0 = Some(t);
            line.words.clear();
            line.end = None;
        }
    }
    line.check = None;
    if all_after {
        if let Some(o) = old {
            for l in &mut lines[i + 1..] {
                l.shift(t - o);
            }
        }
        return stopped;
    }
    let mut prev = i;
    for j in i + 1..lines.len() {
        let Some(tj) = lines[j].t0 else { continue };
        let p = lines[prev].t0.unwrap_or(t);
        if tj >= p + AFTER_S - 1e-9 {
            break;
        }
        let to = lines[prev].sung_end().unwrap_or(p).max(p + AFTER_S);
        lines[j].shift(to - tj);
        lines[j].check = Some(Check::Moved);
        prev = j;
    }
    stopped
}

/// The line being sung at `now`: the last one started, until the next starts, or until 1.5 s after it has been sung
/// when the next is more than 4 s after that (as the video clears the screen).
fn lit(lines: &[Line], now: f64) -> Option<usize> {
    let i = lines.iter().rposition(|l| l.t0.is_some_and(|t| t <= now))?;
    let sung = lines[i].sung_end()?;
    let next = lines[i + 1..].iter().find_map(|l| l.t0);
    if next.is_none_or(|n| n - sung > 4.0) && now > sung + 1.5 {
        return None;
    }
    Some(i)
}

/// Where a line is played from: 2 s before it. A doubted line may be far off: from the line above (2 to 10 s before
/// it). A line without a time: 2 s before the timed line above it.
fn play_point(lines: &[Line], i: usize) -> f64 {
    let above = lines[..i].iter().rev().find_map(|l| l.t0);
    let p = match lines[i].t0 {
        Some(t) if lines[i].check.is_some() => above.unwrap_or(t - PRE_ROLL_S).clamp(t - 10.0, t - PRE_ROLL_S),
        Some(t) => t - PRE_ROLL_S,
        None => above.map_or(0.0, |a| a - PRE_ROLL_S),
    };
    p.max(0.0)
}

/// Tap through plays from 3 s before the timed line above the one to tap (from the start when there is none).
fn tap_point(lines: &[Line], i: usize) -> f64 {
    lines[..i].iter().rev().find_map(|l| l.t0).map_or(0.0, |t| (t - TAP_PRE_ROLL_S).max(0.0))
}

/// The next doubted line after `from`, round to the top.
fn next_check(lines: &[Line], from: usize) -> Option<usize> {
    let n = lines.len();
    (1..=n).map(|k| (from + k) % n).find(|&j| lines[j].check.is_some())
}

/// The singing-free stretch between line `i` and the next, when both have a time and it is long enough for a row.
fn music_after(lines: &[Line], i: usize) -> Option<f64> {
    let (a, b) = (lines.get(i)?, lines.get(i + 1)?);
    let gap = b.t0? - a.sung_end()?;
    (gap >= MUSIC_S).then_some(gap)
}

/// 1:04.52: hundredths, cut, not rounded.
fn clock(t: f64) -> String {
    let cs = (t.max(0.0) * 100.0 + 1e-6).floor() as u64;
    format!("{}:{:02}.{:02}", cs / 6000, (cs / 100) % 60, cs % 100)
}

fn length(t: f64) -> String {
    let s = t.max(0.0).round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Tap through, under way: the lines before each tap, for Back a line.
struct Tap {
    taps: Vec<(usize, Vec<Line>)>,
}

#[derive(Default)]
enum Audio {
    #[default]
    None,
    /// The whole song asked of the engine, as a WAV file.
    Asked(PathBuf),
    /// Read into memory off the window's thread, with its loudness.
    Reading(Receiver<Result<(Sound, Vec<f32>), String>>),
    Ready(Player),
    Failed(String),
}

#[derive(Default)]
pub struct Editor {
    /// The editor shows (in the Lyrics sheet's place).
    pub open: bool,
    /// The song whose lines it holds: they are the truth while it shows them.
    song: Option<String>,
    lines: Vec<Line>,
    /// Each line's start when the editor took the song: a time that differs is shown cyan.
    opened: Vec<Option<f64>>,
    selected: usize,
    history: Vec<Vec<Line>>,
    tap: Option<Tap>,
    audio: Audio,
    /// The song the sound is of.
    audio_song: Option<String>,
    level: Vec<f32>,
    /// A drag on the song bar: the time under the pointer.
    scrub: Option<f64>,
    /// Earlier or Later pressed: when last, and whether the song was paused before.
    replay: Option<(Instant, bool)>,
    pause_at: Option<f64>,
    /// The list was scrolled by hand: it stops following for 3 s.
    hand_scrolled: Option<Instant>,
    /// Scroll the selected line to the middle (a key, a button); the line being sung (it changed while playing).
    reveal: bool,
    follow_lit: bool,
    last_lit: Option<usize>,
    /// "It cannot start before the line above." since when.
    stopped_note: Option<Instant>,
    dirty: Option<Instant>,
    in_flight: usize,
    save_error: Option<String>,
    saved_any: bool,
    changed: bool,
    /// A development aid for screenshots: the song shown as playing at this second, without sound.
    fake_at: Option<f64>,
}

impl Editor {
    /// Lets go of the song's lines (another song comes, or they changed from the sheet). Answers to saves still on
    /// their way are then the sheet's.
    pub fn clear(&mut self) {
        self.song = None;
        self.lines.clear();
        self.opened.clear();
        self.history.clear();
        self.tap = None;
        (self.dirty, self.in_flight, self.save_error) = (None, 0, None);
    }

    fn take(&mut self, song: &str, state: &Lyrics) {
        let lines: Vec<Line> = if !state.timed_lines.is_empty() {
            state
                .timed_lines
                .iter()
                .map(|l| Line {
                    t0: l.t0,
                    text: l.text.clone(),
                    words: l.words.clone(),
                    end: l.end,
                    check: l.check.as_deref().and_then(Check::from_name),
                })
                .collect()
        } else {
            state.written_lines.iter().map(|t| Line { t0: None, text: t.clone(), words: Vec::new(), end: None, check: None }).collect()
        };
        self.song = Some(song.to_string());
        self.opened = lines.iter().map(|l| l.t0).collect();
        self.lines = lines;
        self.selected = 0;
        self.history.clear();
        self.tap = None;
        (self.dirty, self.save_error, self.saved_any, self.changed, self.stopped_note) = (None, None, false, false, None);
        self.reveal = true;
    }

    fn player(&mut self) -> Option<&mut Player> {
        match &mut self.audio {
            Audio::Ready(p) => Some(p),
            _ => None,
        }
    }

    fn playing(&self) -> bool {
        self.fake_at.is_some() || matches!(&self.audio, Audio::Ready(p) if p.playing())
    }

    /// The playhead: where the sound is, or where it stopped.
    fn now(&self) -> Option<f64> {
        if let Some(t) = self.fake_at.or(self.scrub) {
            return Some(t);
        }
        match &self.audio {
            Audio::Ready(p) => Some(p.position()),
            _ => None,
        }
    }

    fn seconds(&self, fallback: f64) -> f64 {
        match &self.audio {
            Audio::Ready(p) => p.seconds(),
            _ => fallback,
        }
    }

    fn play(&mut self, t: f64) {
        self.pause_at = None;
        self.fake_at = None;
        if let Audio::Ready(p) = &mut self.audio
            && let Err(e) = p.play_from(t)
        {
            self.audio = Audio::Failed(e);
        }
    }

    fn pause(&mut self) {
        self.pause_at = None;
        self.replay = None;
        self.fake_at = None;
        if let Some(p) = self.player() {
            p.pause();
        }
    }

    fn remember(&mut self) {
        self.history.push(self.lines.clone());
        if self.history.len() > UNDO_STEPS {
            self.history.remove(0);
        }
    }

    fn changed(&mut self) {
        self.dirty = Some(Instant::now());
        self.changed = true;
    }

    fn to_check(&self) -> usize {
        self.lines.iter().filter(|l| l.check.is_some()).count()
    }

    fn timed(&self) -> usize {
        self.lines.iter().filter(|l| l.t0.is_some()).count()
    }

    fn sound_ready(&self) -> bool {
        matches!(self.audio, Audio::Ready(_)) || self.fake_at.is_some()
    }

    /// Sets the selected line's start, with the note when the line above stopped it.
    fn set_selected(&mut self, t: f64, all_after: bool, song_end: f64) {
        let i = self.selected;
        if set_start(&mut self.lines, i, t, all_after, song_end) {
            self.stopped_note = Some(Instant::now());
        }
        self.changed();
    }
}

impl App {
    fn song_seconds(&self, song: &str) -> f64 {
        self.info.as_ref().and_then(|i| i.songs.iter().find(|s| s.title == song)).map_or(180.0, |s| s.seconds)
    }

    /// Opens the editor on the song in the sheet, with line `at` selected (else the first to check, else the first).
    pub fn open_lyric_editor(&mut self, at: Option<usize>) {
        let (Some(song), Some(state)) = (self.lyrics.song.clone(), self.lyrics.state.clone()) else { return };
        let e = &mut self.lyrics.editor;
        if e.song.as_deref() != Some(song.as_str()) || e.lines.is_empty() {
            e.take(&song, &state);
        }
        e.open = true;
        // A visit: the times it changes show cyan, and "Saved" once it has saved.
        e.opened = e.lines.iter().map(|l| l.t0).collect();
        e.saved_any = false;
        e.selected = at.or_else(|| next_check(&e.lines, e.lines.len().saturating_sub(1))).unwrap_or(0).min(e.lines.len().saturating_sub(1));
        e.reveal = true;
        e.hand_scrolled = None;
        let point = if e.lines.is_empty() { 0.0 } else { play_point(&e.lines, e.selected) };
        if let Some(p) = e.player() {
            p.set_position(point);
        }
        self.fetch_lyric_sound(&song);
    }

    /// The whole song, once, from the engine (a WAV file it cuts), read into memory.
    fn fetch_lyric_sound(&mut self, song: &str) {
        let e = &mut self.lyrics.editor;
        if e.audio_song.as_deref() == Some(song) && !matches!(e.audio, Audio::None) {
            return;
        }
        e.audio = Audio::None;
        e.level.clear();
        e.audio_song = Some(song.to_string());
        let Some(engine) = &self.engine else {
            e.audio = Audio::Failed("the engine is not running".into());
            return;
        };
        let key: String = song.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
        let out = crate::cache::data_dir().join("audio").join(format!("{key}-whole-{}.wav", std::process::id()));
        e.audio = Audio::Asked(out.clone());
        engine.audio(song, 0.0, 900.0, &out);
    }

    /// Returns true when the clip was the editor's.
    pub fn lyric_audio_arrived(&mut self, asked: &PathBuf, result: &Result<(PathBuf, f64), String>, ctx: &egui::Context) -> bool {
        let e = &mut self.lyrics.editor;
        if !matches!(&e.audio, Audio::Asked(out) if out == asked) {
            return false;
        }
        match result {
            Ok((path, _)) => {
                let (tx, rx) = channel();
                let (path, ctx) = (path.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let read = Sound::read_wav(&path).map(|s| {
                        let level = s.level(2400);
                        (s, level)
                    });
                    let _ = std::fs::remove_file(&path);
                    let _ = tx.send(read);
                    ctx.request_repaint();
                });
                e.audio = Audio::Reading(rx);
            }
            Err(message) => e.audio = Audio::Failed(message.clone()),
        }
        true
    }

    /// The engine has answered with the song's lyrics (the sheet's own requests): a song chosen in the editor's song
    /// picker comes in; for the song the editor holds, its own lines stay the truth while it shows.
    pub fn lyric_lines_arrived(&mut self, song: &str) {
        let Some(state) = self.lyrics.state.clone() else { return };
        let e = &mut self.lyrics.editor;
        if e.song.as_deref() != Some(song) {
            if e.open {
                e.take(song, &state);
                let point = if e.lines.is_empty() { 0.0 } else { play_point(&e.lines, 0) };
                self.fetch_lyric_sound(song);
                if let Some(p) = self.lyrics.editor.player() {
                    p.set_position(point);
                }
            }
        } else if !e.open && e.dirty.is_none() && e.in_flight == 0 {
            e.song = None; // changed from the sheet (forgotten, given again, timed again): taken afresh next time
        }
    }

    /// The answer to one of the editor's saves.
    pub fn lyric_timing_saved(&mut self, song: String, result: Result<Box<Lyrics>, String>) {
        let e = &mut self.lyrics.editor;
        if e.song.as_deref() == Some(song.as_str()) {
            e.in_flight = e.in_flight.saturating_sub(1);
        }
        match result {
            Ok(state) => {
                if e.song.as_deref() == Some(song.as_str()) {
                    e.save_error = None;
                    e.saved_any = true;
                }
                if self.lyrics.song.as_deref() == Some(song.as_str()) {
                    self.lyrics.state = Some(*state);
                }
            }
            Err(message) => {
                if e.song.as_deref() == Some(song.as_str()) {
                    e.save_error = Some(message);
                } else {
                    self.lyrics.error = Some(format!("{song}: the timing was not saved. {message}"));
                }
            }
        }
    }

    pub fn stop_lyric_playing(&mut self) {
        let e = &mut self.lyrics.editor;
        e.pause();
        e.scrub = None;
        if let Some(tap) = e.tap.take()
            && tap.taps.is_empty()
            && e.history.last() == Some(&e.lines)
        {
            e.history.pop(); // a tap through that tapped nothing leaves nothing to undo
        }
    }

    /// The sound goes with the sheet (a whole song in memory).
    pub fn drop_lyric_sound(&mut self) {
        let e = &mut self.lyrics.editor;
        e.audio = Audio::None;
        e.audio_song = None;
        e.level.clear();
        e.open = false;
    }

    /// Done, or Esc: saved, the sound stopped, back to the Lyrics sheet.
    pub fn leave_lyric_editor(&mut self) {
        self.save_lyric_timing_now();
        self.stop_lyric_playing();
        let e = &mut self.lyrics.editor;
        e.open = false;
        if e.saved_any || e.in_flight > 0 {
            self.refresh(); // the song list and the stills follow the timing
        }
    }

    /// Esc in the editor: tapping ends first (the song pauses), then the editor closes.
    pub fn lyric_escape(&mut self) {
        if self.lyrics.editor.tap.is_some() {
            self.stop_lyric_playing();
        } else {
            self.leave_lyric_editor();
        }
    }

    /// Saves SAVE_AFTER_S after the last change, once nothing is held.
    pub fn save_lyric_timing_when_settled(&mut self, ctx: &egui::Context) {
        let Some(since) = self.lyrics.editor.dirty else { return };
        if self.lyrics.editor.scrub.is_some() || since.elapsed() < Duration::from_secs_f64(SAVE_AFTER_S) {
            ctx.request_repaint_after(Duration::from_millis(250));
            return;
        }
        self.save_lyric_timing_now();
    }

    pub fn save_lyric_timing_now(&mut self) {
        let e = &mut self.lyrics.editor;
        let failed = e.save_error.is_some() && e.in_flight == 0;
        if e.dirty.take().is_none() && !failed {
            return;
        }
        let (Some(engine), Some(song)) = (&self.engine, e.song.clone()) else { return };
        if e.lines.is_empty() {
            return;
        }
        e.in_flight += 1;
        engine.save_lyric_timing(&song, Value::Array(e.lines.iter().map(Line::json).collect()));
    }

    // ------------------------------------------------------------------------------------------------ actions

    fn lyric_select(&mut self, i: usize, play: bool) {
        let e = &mut self.lyrics.editor;
        if e.lines.is_empty() {
            return;
        }
        e.selected = i.min(e.lines.len() - 1);
        e.reveal = true;
        e.hand_scrolled = None;
        if play {
            let t = play_point(&e.lines, e.selected);
            e.play(t);
        }
    }

    fn lyric_play_pause(&mut self) {
        let e = &mut self.lyrics.editor;
        if e.lines.is_empty() || !e.sound_ready() {
            return;
        }
        if e.playing() {
            e.pause();
        } else {
            let t = play_point(&e.lines, e.selected);
            e.play(t);
        }
    }

    fn lyric_starts_now(&mut self, seconds: f64) {
        let e = &mut self.lyrics.editor;
        let Some(now) = e.now().filter(|_| e.playing()) else { return };
        if e.lines.is_empty() {
            return;
        }
        e.remember();
        e.set_selected(now - TAP_LEAD_S, false, seconds);
    }

    fn lyric_nudge(&mut self, dt: f64, all_after: bool, seconds: f64) {
        let e = &mut self.lyrics.editor;
        let Some(t) = e.lines.get(e.selected).and_then(|l| l.t0) else { return };
        e.remember();
        e.set_selected(t + dt, all_after, seconds);
        let was_paused = e.replay.map_or(!e.playing(), |(_, p)| p);
        e.replay = Some((Instant::now(), was_paused));
    }

    fn lyric_its_right(&mut self) {
        let e = &mut self.lyrics.editor;
        let i = e.selected;
        if e.lines.get(i).is_none_or(|l| l.check.is_none()) {
            return;
        }
        e.remember();
        e.lines[i].check = None;
        e.changed();
        if let Some(j) = next_check(&e.lines, i) {
            self.lyric_select(j, true);
        }
    }

    fn lyric_next_check(&mut self) {
        let e = &self.lyrics.editor;
        if let Some(j) = next_check(&e.lines, e.selected) {
            self.lyric_select(j, true);
        }
    }

    fn lyric_undo(&mut self) {
        let e = &mut self.lyrics.editor;
        if e.tap.is_some() {
            return;
        }
        if let Some(lines) = e.history.pop() {
            e.lines = lines;
            e.selected = e.selected.min(e.lines.len().saturating_sub(1));
            e.changed();
        }
    }

    fn lyric_tap_through(&mut self) {
        let e = &mut self.lyrics.editor;
        if e.lines.is_empty() || !e.sound_ready() {
            return;
        }
        e.remember();
        e.tap = Some(Tap { taps: Vec::new() });
        e.reveal = true;
        e.hand_scrolled = None;
        let t = tap_point(&e.lines, e.selected);
        e.play(t);
    }

    fn lyric_tap(&mut self, seconds: f64) {
        let e = &mut self.lyrics.editor;
        let Some(now) = e.now().filter(|_| e.playing()) else { return };
        let i = e.selected;
        let before = e.lines.clone();
        let Some(tap) = e.tap.as_mut() else { return };
        tap.taps.push((i, before));
        e.set_selected(now - TAP_LEAD_S, false, seconds);
        if i + 1 < e.lines.len() {
            e.selected = i + 1;
            e.reveal = true;
        } else {
            e.tap = None; // the last line: the song plays on
        }
    }

    fn lyric_back_a_line(&mut self) {
        let e = &mut self.lyrics.editor;
        let Some((i, lines)) = e.tap.as_mut().and_then(|t| t.taps.pop()) else { return };
        e.lines = lines;
        e.selected = i;
        e.reveal = true;
        e.changed();
        let t = tap_point(&e.lines, i);
        e.play(t);
    }

    fn lyric_tap_pause(&mut self) {
        let e = &mut self.lyrics.editor;
        if e.playing() {
            e.pause();
        } else {
            let t = tap_point(&e.lines, e.selected);
            e.play(t);
        }
    }

    /// The keys, while the editor shows and nothing is typed in or open. Read before the widgets, so that Space and
    /// Enter never press a focused button.
    fn lyric_keys(&mut self, ctx: &egui::Context, seconds: f64) {
        if ctx.text_edit_focused() || egui::Popup::is_any_open(ctx) || self.lyrics.editor.lines.is_empty() {
            return;
        }
        let k = ctx.input_mut(|i| {
            let m = i.modifiers;
            Keys {
                space: i.consume_key(Modifiers::NONE, Key::Space),
                enter: i.consume_key(Modifiers::NONE, Key::Enter),
                left: i.consume_key(Modifiers::NONE, Key::ArrowLeft),
                right: i.consume_key(Modifiers::NONE, Key::ArrowRight),
                up: i.consume_key(Modifiers::NONE, Key::ArrowUp),
                down: i.consume_key(Modifiers::NONE, Key::ArrowDown),
                right_key: i.consume_key(Modifiers::NONE, Key::R),
                next: i.consume_key(Modifiers::NONE, Key::N),
                undo: i.consume_key(Modifiers::COMMAND, Key::Z),
                back: i.consume_key(Modifiers::NONE, Key::Backspace),
                shift: m.shift,
                alt: m.alt,
            }
        });
        if self.lyrics.editor.tap.is_some() {
            if k.enter {
                self.lyric_tap(seconds);
            }
            if k.back {
                self.lyric_back_a_line();
            }
            if k.space {
                self.lyric_tap_pause();
            }
            return;
        }
        if k.space {
            self.lyric_play_pause();
        }
        if k.enter {
            self.lyric_starts_now(seconds);
        }
        let step = if k.shift { NUDGE_BIG_S } else { NUDGE_S };
        if k.left {
            self.lyric_nudge(-step, k.alt, seconds);
        }
        if k.right {
            self.lyric_nudge(step, k.alt, seconds);
        }
        let playing = self.lyrics.editor.playing();
        if k.up {
            let i = self.lyrics.editor.selected.saturating_sub(1);
            self.lyric_select(i, playing);
        }
        if k.down {
            let i = self.lyrics.editor.selected + 1;
            self.lyric_select(i, playing);
        }
        if k.right_key {
            self.lyric_its_right();
        }
        if k.next {
            self.lyric_next_check();
        }
        if k.undo {
            self.lyric_undo();
        }
    }

    /// What happens with time: the sound read, a replay after Earlier or Later, a pause point, the list following.
    fn lyric_tick(&mut self, ctx: &egui::Context) {
        let e = &mut self.lyrics.editor;
        if let Audio::Reading(rx) = &e.audio {
            match rx.try_recv() {
                Ok(Ok((sound, level))) => {
                    let mut player = Player::new(sound);
                    if !e.lines.is_empty() {
                        player.set_position(play_point(&e.lines, e.selected));
                    }
                    e.level = level;
                    e.audio = Audio::Ready(player);
                }
                Ok(Err(message)) => e.audio = Audio::Failed(message),
                Err(TryRecvError::Disconnected) => e.audio = Audio::Failed("the song could not be read".into()),
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(50)),
            }
        }
        if let Some((at, was_paused)) = e.replay
            && at.elapsed().as_secs_f64() >= REPLAY_AFTER_S
        {
            e.replay = None;
            if let Some(t) = e.lines.get(e.selected).and_then(|l| l.t0) {
                e.play((t - PRE_ROLL_S).max(0.0));
                if was_paused {
                    e.pause_at = Some(t + PRE_ROLL_S);
                }
            }
        }
        if let (Some(at), Some(now)) = (e.pause_at, e.now())
            && now >= at
        {
            e.pause();
        }
        if e.replay.is_some() {
            ctx.request_repaint_after(Duration::from_millis(30));
        }
        // The list follows the line being sung, unless it was scrolled by hand in the last 3 s.
        let playing = e.playing();
        let lit_now = if playing { e.now().and_then(|t| lit(&e.lines, t)) } else { None };
        if lit_now != e.last_lit {
            e.last_lit = lit_now;
            if lit_now.is_some() && e.tap.is_none() {
                e.follow_lit = true;
            }
        }
        if playing || e.scrub.is_some() {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        if e.stopped_note.is_some_and(|t| t.elapsed() > Duration::from_secs(3)) {
            e.stopped_note = None;
        }
        if e.stopped_note.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    // ------------------------------------------------------------------------------------------------ the view

    /// The editor, in the Lyrics sheet's whole inside (the plan's section 4).
    pub fn lyric_editor(&mut self, ui: &mut Ui) {
        let full = ui.available_rect_before_wrap();
        ui.advance_cursor_after_rect(full);
        let song = self.lyrics.song.clone().unwrap_or_default();
        let seconds = self.lyrics.editor.seconds(self.song_seconds(&song)).max(1.0);
        self.lyric_tick(ui.ctx());
        self.lyric_keys(ui.ctx(), seconds);
        let (w, h) = (full.width(), full.height());
        let at = |x: f32, y: f32, width: f32, height: f32| Rect::from_min_size(full.min + vec2(x, y), vec2(width, height));

        // The header: Timing, the song, and Done with the save note.
        let mut head = ui.new_child(UiBuilder::new().max_rect(at(0.0, 0.0, w, 30.0)).layout(Layout::left_to_right(Align::Center)));
        head.label(RichText::new("Timing").font(theme::semibold(theme::HEADING)).color(TEXT));
        head.add_space(12.0);
        if let Some(pick) = self.lyrics_song_picker(&mut head) {
            self.load_lyrics(&pick);
        }
        head.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let done = ui.add(egui::Button::new(RichText::new("Done").font(theme::small())).min_size(vec2(0.0, 30.0))).on_hover_text("Esc");
            if done.clicked() {
                done.surrender_focus();
                self.leave_lyric_editor();
            }
            ui.add_space(4.0);
            let e = &self.lyrics.editor;
            if let Some(err) = &e.save_error {
                ui.label(RichText::new(format!("Not saved: {err}")).font(theme::small()).color(ERROR)).on_hover_text(err.as_str());
            } else if e.dirty.is_some() || e.in_flight > 0 {
                ui.label(RichText::new("Saving…").font(theme::small()).color(QUIET));
            } else if e.saved_any {
                ui.label(RichText::new("Saved").font(theme::small()).color(QUIET));
            }
        });

        let state = self.lyrics.state.clone();
        let list_rect = at(0.0, 74.0, w, (h - 98.0 - 74.0).max(40.0));
        if state.is_none() || self.lyrics.editor.lines.is_empty() {
            let words = if state.is_none() { "Reading the song's lyrics…" } else { "No lyrics for this song. Done takes you back to give them." };
            ui.painter().text(list_rect.center(), Align2::CENTER_CENTER, words, theme::small(), QUIET);
            self.lyric_song_row(ui, at(0.0, h - 88.0, w, 44.0), seconds);
            ui.painter().hline(full.left()..=full.right(), full.top() + h - 94.0, Stroke::new(1.0, HAIRLINE));
            self.lyric_buttons(ui, at(0.0, h - 36.0, w, 36.0), seconds, false);
            return;
        }
        let state = state.unwrap_or_default();
        self.lyric_over_row(ui, at(0.0, 38.0, w, 26.0), &state);
        self.lyric_list(ui, list_rect);
        ui.painter().hline(full.left()..=full.right(), full.top() + h - 94.0, Stroke::new(1.0, HAIRLINE));
        self.lyric_song_row(ui, at(0.0, h - 88.0, w, 44.0), seconds);
        self.lyric_buttons(ui, at(0.0, h - 36.0, w, 36.0), seconds, true);
    }

    /// The row over the lines: how the song was timed and what is left to check; in tap through, the banner.
    fn lyric_over_row(&mut self, ui: &mut Ui, rect: Rect, state: &Lyrics) {
        let painter = ui.painter().clone();
        let e = &self.lyrics.editor;
        if e.tap.is_some() {
            painter.rect(rect, R_CONTROL, VIOLET.gamma_multiply(0.14), Stroke::new(1.0, VIOLET.gamma_multiply(0.75)), StrokeKind::Inside);
            let y = rect.center().y;
            painter.circle_filled(pos2(rect.left() + 14.0, y), 4.0, VIOLET);
            let mut x = rect.left() + 26.0;
            x = painter.text(pos2(x, y), Align2::LEFT_CENTER, "Tap through", theme::semibold(12.0), TEXT).right() + 12.0;
            x = painter.text(pos2(x, y), Align2::LEFT_CENTER, "Press", theme::small(), TEXT.gamma_multiply(0.85)).right() + 6.0;
            x = key_box(&painter, pos2(x, y), "Enter", false, true).right() + 6.0;
            painter.text(pos2(x, y), Align2::LEFT_CENTER, "the moment each line starts.", theme::small(), TEXT.gamma_multiply(0.85));
            let next = format!("Next: line {} of {}", e.selected + 1, e.lines.len());
            painter.text(pos2(rect.right() - 12.0, y), Align2::RIGHT_CENTER, next, theme::small(), QUIET);
            return;
        }
        let y = rect.center().y;
        let n = e.lines.len();
        let timed = e.timed();
        let failed = match &e.audio {
            Audio::Failed(why) => Some(why.clone()),
            _ => None,
        };
        if let Some(why) = failed {
            painter.text(pos2(rect.left(), y), Align2::LEFT_CENTER, format!("The song cannot be played: {why}"), theme::small(), CAUTION);
        } else if e.stopped_note.is_some() {
            painter.text(pos2(rect.left(), y), Align2::LEFT_CENTER, "It cannot start before the line above.", theme::small(), CAUTION);
        } else {
            let kind = if e.changed || state.timed.as_deref() == Some("hand") {
                "Your timing"
            } else if timed == 0 {
                "Not timed yet"
            } else {
                match state.timed.as_deref() {
                    Some("auto") => "Timed by listening",
                    _ => "From an LRC",
                }
            };
            let mut text = format!("{kind}  ·  {n} lines");
            if timed == 0 {
                let x = painter.text(pos2(rect.left(), y), Align2::LEFT_CENTER, text, theme::small(), QUIET).right();
                painter.text(pos2(x + 14.0, y), Align2::LEFT_CENTER, "Press Tap through, then Enter the moment each line starts.", theme::small(), QUIET);
            } else {
                if timed < n {
                    text += &format!("  ·  {timed} of {n} lines have a time");
                } else if e.to_check() == 0 && (state.marked || e.changed) {
                    text += "  ·  nothing to check";
                }
                if state.timed.as_deref() == Some("auto") && !state.marked && !e.changed {
                    text += "  ·  time them again to mark the doubtful lines";
                }
                painter.text(pos2(rect.left(), y), Align2::LEFT_CENTER, text, theme::small(), QUIET);
            }
        }
        let count = e.to_check();
        if count > 0 {
            let next = Rect::from_min_size(pos2(rect.right() - 74.0, rect.top()), vec2(74.0, 26.0));
            let response = key_button(ui, next, "Next", Some(("N", false)), Icon::None, Style::Plain, true, "timing-next").on_hover_text("The next line to check");
            if response.clicked() {
                response.surrender_focus();
                self.lyric_next_check();
            }
            let words = painter.text(pos2(next.left() - 12.0, y), Align2::RIGHT_CENTER, format!("{count} to check"), theme::semibold(12.0), CAUTION);
            painter.circle_filled(pos2(words.left() - 10.0, y), 4.0, CAUTION);
        }
    }

    /// The lines, as a lyrics screen.
    fn lyric_list(&mut self, ui: &mut Ui, rect: Rect) {
        let now = self.lyrics.editor.now();
        let playing = self.lyrics.editor.playing();
        let lit_line = if playing || self.lyrics.editor.scrub.is_some() { now.and_then(|t| lit(&self.lyrics.editor.lines, t)) } else { None };
        let follow = self.lyrics.editor.hand_scrolled.is_none_or(|t| t.elapsed() > Duration::from_secs(3));
        let (to_selected, to_lit) = (std::mem::take(&mut self.lyrics.editor.reveal), std::mem::take(&mut self.lyrics.editor.follow_lit));
        let target = if !follow {
            None
        } else if to_selected {
            Some(self.lyrics.editor.selected)
        } else if to_lit {
            lit_line
        } else {
            None
        };
        // A wheel or the scroll bar moves the list by hand.
        let (wheel, pointer, down) = ui.input(|i| (i.smooth_scroll_delta.y != 0.0, i.pointer.hover_pos(), i.pointer.primary_down()));
        if pointer.is_some_and(|p| rect.contains(p)) && (wheel || down && pointer.is_some_and(|p| p.x > rect.right() - 14.0)) {
            self.lyrics.editor.hand_scrolled = Some(Instant::now());
        }
        let mut list = ui.new_child(UiBuilder::new().max_rect(rect));
        let mut clicked = None;
        let e = &self.lyrics.editor;
        let tapping = e.tap.is_some();
        let (sel, lines, opened) = (e.selected, &e.lines, &e.opened);
        egui::ScrollArea::vertical().id_salt("lyric-timing-lines").auto_shrink([false, false]).max_height(rect.height()).show(&mut list, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let row_w = (rect.width() - 12.0).max(100.0);
            for (i, line) in lines.iter().enumerate() {
                let (row, response) = ui.allocate_exact_size(vec2(row_w, ROW_H), Sense::click());
                let response = response.on_hover_cursor(CursorIcon::PointingHand);
                let p = ui.painter();
                let chosen = sel == i;
                let sung = lit_line == Some(i);
                let bg = row.shrink2(vec2(0.0, 1.0));
                if response.is_pointer_button_down_on() {
                    p.rect_filled(bg, R_CONTROL, PRESSED);
                } else if response.hovered() {
                    p.rect_filled(bg, R_CONTROL, HOVER);
                } else if chosen {
                    p.rect_filled(bg, R_CONTROL, RAISED);
                }
                if chosen {
                    p.rect_stroke(bg, R_CONTROL, Stroke::new(1.0, VIOLET), StrokeKind::Inside);
                }
                let y = row.center().y;
                if sung {
                    p.rect_filled(Rect::from_min_max(pos2(row.left() + 4.0, row.top() + 7.0), pos2(row.left() + 7.0, row.top() + 27.0)), 1.5, CYAN);
                }
                // At the right: a doubt, or in tap through what Enter does.
                let mut right_edge = row.right() - 14.0;
                if tapping && chosen {
                    let kb = key_box(p, pos2(right_edge - key_box_width(p, "Enter"), y), "Enter", false, true);
                    right_edge = p.text(pos2(kb.left() - 8.0, y), Align2::RIGHT_CENTER, "when it starts", theme::small(), QUIET).left() - 12.0;
                } else if let Some(check) = line.check {
                    let words = p.text(pos2(right_edge, y), Align2::RIGHT_CENTER, check.words(), theme::small(), CAUTION);
                    p.circle_filled(pos2(row.left() + 18.0, y), 4.0, CAUTION);
                    let dot = Rect::from_center_size(pos2(row.left() + 18.0, y), vec2(14.0, 14.0));
                    if response.hover_pos().is_some_and(|h| words.expand(3.0).contains(h) || dot.contains(h)) {
                        response.clone().on_hover_text_at_pointer(check.why());
                    }
                    right_edge = words.left() - 12.0;
                }
                // The time.
                let changed = line.t0.is_some() && opened.get(i).copied().flatten().is_none_or(|o| (o - line.t0.unwrap_or(o)).abs() > 0.004);
                let time = line.t0.map_or("–".to_string(), clock);
                p.text(pos2(row.left() + 84.0, y), Align2::RIGHT_CENTER, time, theme::small(), if changed { CYAN } else { QUIET });
                // The words, lit as they are sung.
                let base = if tapping && i > sel {
                    QUIET.gamma_multiply(0.75)
                } else if response.hovered() || chosen {
                    TEXT
                } else {
                    TEXT.gamma_multiply(0.80)
                };
                let font = FontId::proportional(theme::LYRIC);
                let mut job = egui::text::LayoutJob::default();
                let words: Vec<&str> = line.text.split_whitespace().collect();
                let timed_words = sung && words.len() == line.words.len();
                for (k, word) in words.iter().enumerate() {
                    let color = if sung {
                        if !timed_words || now.is_some_and(|t| line.words[k] <= t) { TEXT } else { QUIET }
                    } else {
                        base
                    };
                    let sep = if k + 1 < words.len() { " " } else { "" };
                    job.append(&format!("{word}{sep}"), 0.0, egui::TextFormat { font_id: font.clone(), color, ..Default::default() });
                }
                job.wrap = egui::text::TextWrapping { max_width: (right_edge - (row.left() + 100.0)).max(40.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
                let galley = ui.fonts_mut(|f| f.layout_job(job));
                ui.painter().galley(pos2(row.left() + 100.0, y - galley.size().y / 2.0), galley, TEXT);
                if response.clicked() {
                    clicked = Some(i);
                }
                if target == Some(i) {
                    response.scroll_to_me(Some(Align::Center));
                }
                // A long stretch of music after it.
                if let Some(gap) = music_after(lines, i) {
                    let (r, _) = ui.allocate_exact_size(vec2(row_w, MUSIC_ROW_H), Sense::hover());
                    let words = if gap >= 60.0 { format!("{} of music", length(gap)) } else { format!("{:.0} s of music", gap) };
                    let p = ui.painter();
                    let t = p.text(pos2(r.left() + 100.0, r.center().y), Align2::LEFT_CENTER, words, theme::small(), QUIET.gamma_multiply(0.7));
                    p.hline(t.right() + 10.0..=t.right() + 70.0, r.center().y, Stroke::new(1.0, HAIRLINE));
                }
            }
        });
        if let Some(i) = clicked {
            if self.lyrics.editor.tap.is_some() {
                let e = &mut self.lyrics.editor;
                e.selected = i;
                e.reveal = true;
                let t = tap_point(&e.lines, i);
                e.play(t);
            } else {
                self.lyric_select(i, self.lyrics.editor.sound_ready());
            }
        }
    }

    /// The clock and the song bar: the whole song, its lines, the playhead; click or drag to move in it.
    fn lyric_song_row(&mut self, ui: &mut Ui, rect: Rect, seconds: f64) {
        let painter = ui.painter().clone();
        let e = &self.lyrics.editor;
        let failed = matches!(e.audio, Audio::Failed(_));
        let ready = e.sound_ready();
        let now = e.now();
        let time = match now {
            Some(t) if ready => super::drops::player_clock(t),
            _ => "–".to_string(),
        };
        painter.text(pos2(rect.left(), rect.top() + 13.0), Align2::LEFT_CENTER, time, theme::semibold(14.0), TEXT);
        painter.text(pos2(rect.left(), rect.top() + 32.0), Align2::LEFT_CENTER, length(seconds), theme::small(), QUIET);
        let bar = Rect::from_min_max(pos2(rect.left() + 72.0, rect.top()), rect.max);
        painter.rect(bar, R_CONTROL, theme::BG, Stroke::new(1.0, HAIRLINE), StrokeKind::Inside);
        if failed {
            painter.text(bar.center(), Align2::CENTER_CENTER, "The song cannot be played here", theme::small(), QUIET);
            return;
        }
        if !ready {
            return;
        }
        let x_of = |t: f64| bar.left() + 2.0 + ((t / seconds).clamp(0.0, 1.0) as f32) * (bar.width() - 4.0);
        let t_of = |x: f32| (((x - bar.left() - 2.0) / (bar.width() - 4.0)).clamp(0.0, 1.0) as f64) * seconds;
        // The loudness, one column a point.
        if !e.level.is_empty() {
            let n = e.level.len();
            let (mid, half) = (bar.top() + 17.5, 13.5);
            let cols = (bar.width() - 4.0).max(1.0) as usize;
            for c in 0..cols {
                let k = (c * n / cols).min(n - 1);
                let v = e.level[k];
                let x = bar.left() + 2.0 + c as f32 + 0.5;
                let color = theme::accent_at(v * v).gamma_multiply(0.55);
                painter.vline(x, (mid - half * v)..=(mid + half * v).max(mid - half * v + 1.0), Stroke::new(1.0, color));
            }
        }
        // The lines, as small bars.
        let lit_line = now.and_then(|t| lit(&e.lines, t)).filter(|_| e.playing() || e.scrub.is_some());
        for (i, l) in e.lines.iter().enumerate() {
            let Some(t0) = l.t0 else { continue };
            let next = e.lines[i + 1..].iter().find_map(|m| m.t0);
            let end = l.sung_end().unwrap_or(t0).min(next.map_or(f64::INFINITY, |n| n - 0.4)).max(t0);
            let (a, b) = (x_of(t0), x_of(end).max(x_of(t0) + 3.0));
            let chosen = i == e.selected;
            let color = if chosen {
                VIOLET
            } else if lit_line == Some(i) {
                CYAN
            } else if l.check.is_some() {
                CAUTION
            } else {
                TEXT.gamma_multiply(0.38)
            };
            let (y0, y1) = if chosen { (32.0, 41.0) } else { (34.0, 40.0) };
            painter.rect_filled(Rect::from_min_max(pos2(a, bar.top() + y0), pos2(b, bar.top() + y1)), 2.0, color);
        }
        // Hover, click and drag.
        let response = ui.interact(bar, egui::Id::unique("timing-song-bar"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
        if let Some(t) = now {
            let x = x_of(t);
            painter.vline(x, bar.top()..=bar.bottom(), Stroke::new(1.5, Color32::WHITE));
            painter.circle_filled(pos2(x, bar.top()), 3.5, Color32::WHITE);
        }
        let hover = response.hover_pos().or(if response.dragged() { response.interact_pointer_pos() } else { None });
        if let Some(p) = hover {
            let x = p.x.clamp(bar.left() + 2.0, bar.right() - 2.0);
            if !response.dragged() {
                painter.vline(x, bar.top()..=bar.bottom(), Stroke::new(1.0, Color32::WHITE.gamma_multiply(0.30)));
            }
            let words = super::drops::player_clock(t_of(x));
            let galley = painter.layout_no_wrap(words, theme::small(), TEXT);
            let tip = Rect::from_center_size(pos2(x, bar.top() - 14.0), vec2(galley.size().x + 14.0, 21.0));
            let tip = tip.translate(vec2((bar.left() - tip.left()).max(0.0) + (bar.right() - tip.right()).min(0.0), 0.0));
            let layer = egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("timing-bar-tip"));
            let top = ui.ctx().layer_painter(layer);
            top.rect(tip, 5, RAISED, Stroke::new(1.0, HAIRLINE_HOVER), StrokeKind::Inside);
            top.galley(tip.center() - galley.size() / 2.0, galley, TEXT);
        }
        let e = &mut self.lyrics.editor;
        if response.drag_started() {
            e.pause();
        }
        if response.dragged()
            && let Some(p) = response.interact_pointer_pos()
        {
            let t = t_of(p.x);
            e.scrub = Some(t);
            if let Some(pl) = e.player() {
                pl.set_position(t);
            }
        }
        if response.drag_stopped() {
            if let Some(t) = e.scrub.take() {
                e.play(t);
            }
        } else if response.clicked()
            && let Some(p) = response.interact_pointer_pos()
        {
            e.play(t_of(p.x));
        }
    }

    /// The buttons under the song.
    fn lyric_buttons(&mut self, ui: &mut Ui, rect: Rect, seconds: f64, any: bool) {
        let e = &self.lyrics.editor;
        let ready = e.sound_ready() && any;
        let getting = matches!(e.audio, Audio::Asked(_) | Audio::Reading(_) | Audio::None) && e.fake_at.is_none();
        let playing = e.playing();
        let slot = |x: f32, width: f32| Rect::from_min_size(pos2(rect.left() + x, rect.top()), vec2(width, rect.height()));
        let from_right = |x: f32, width: f32| Rect::from_min_size(pos2(rect.right() - x - width, rect.top()), vec2(width, rect.height()));
        if e.tap.is_some() {
            let can_back = e.tap.as_ref().is_some_and(|t| !t.taps.is_empty());
            let (label, icon) = if playing { ("Pause", Icon::Pause) } else { ("Go on", Icon::Play) };
            if key_button(ui, slot(0.0, 136.0), label, Some(("Space", false)), icon, Style::Plain, true, "tap-pause").clicked() {
                self.lyric_tap_pause();
            }
            if key_button(ui, slot(148.0, 220.0), "Line starts now", Some(("Enter", false)), Icon::None, Style::Accent, playing, "tap-now").clicked() {
                self.lyric_tap(seconds);
            }
            if key_button(ui, slot(380.0, 170.0), "Back a line", Some(("Backspace", false)), Icon::None, Style::Plain, can_back, "tap-back")
                .on_hover_text("Takes the last line back and plays from before it")
                .clicked()
            {
                self.lyric_back_a_line();
            }
            if key_button(ui, from_right(0.0, 100.0), "Finish", Some(("Esc", false)), Icon::None, Style::Plain, true, "tap-finish")
                .on_hover_text("Stops tapping. What you tapped is kept")
                .clicked()
            {
                self.stop_lyric_playing();
            }
            return;
        }
        let none_timed = e.timed() == 0;
        let has_time = e.lines.get(e.selected).is_some_and(|l| l.t0.is_some());
        let doubted = e.lines.get(e.selected).is_some_and(|l| l.check.is_some());
        let can_undo = !e.history.is_empty();
        let play_style = if none_timed { Style::Plain } else { Style::Accent };
        if getting && any {
            key_button(ui, slot(0.0, 136.0), "Getting the song…", None, Icon::None, Style::Plain, false, "timing-play");
        } else {
            let (label, icon) = if playing { ("Pause", Icon::Pause) } else { ("Play line", Icon::Play) };
            let r = key_button(ui, slot(0.0, 136.0), label, Some(("Space", false)), icon, play_style, ready, "timing-play")
                .on_hover_text("Plays from just before the selected line");
            if r.clicked() {
                self.lyric_play_pause();
            }
        }
        let shift = ui.input(|i| i.modifiers.shift);
        let alt = ui.input(|i| i.modifiers.alt);
        let step = if shift { NUDGE_BIG_S } else { NUDGE_S };
        if key_button(ui, slot(148.0, 90.0), "Earlier", Some(("←", true)), Icon::None, Style::Plain, has_time && any, "timing-earlier")
            .on_hover_text("0.1 s earlier. Shift: 0.5 s. Alt: this line and every line after it")
            .clicked()
        {
            self.lyric_nudge(-step, alt, seconds);
        }
        if key_button(ui, slot(244.0, 90.0), "Later", Some(("→", false)), Icon::None, Style::Plain, has_time && any, "timing-later")
            .on_hover_text("0.1 s later. Shift: 0.5 s. Alt: this line and every line after it")
            .clicked()
        {
            self.lyric_nudge(step, alt, seconds);
        }
        let r = key_button(ui, slot(346.0, 140.0), "Starts now", Some(("Enter", false)), Icon::None, Style::Plain, playing && any, "timing-now")
            .on_hover_text("The selected line starts at this moment of the song")
            .on_disabled_hover_text("While the song plays");
        if r.clicked() {
            self.lyric_starts_now(seconds);
        }
        if doubted
            && key_button(ui, slot(498.0, 104.0), "It's right", Some(("R", false)), Icon::None, Style::Plain, true, "timing-right")
                .on_hover_text("Its time is right: the mark goes")
                .clicked()
        {
            self.lyric_its_right();
        }
        let (tap_w, tap_gap, tap_style) = if none_timed { (116.0, 10.0, Style::Accent) } else { (100.0, 6.0, Style::Plain) };
        if key_button(ui, from_right(0.0, tap_w), "Tap through", None, Icon::None, tap_style, ready, "timing-tap")
            .on_hover_text("The song plays from the line above. Press Enter the moment each line starts, one after another")
            .clicked()
        {
            self.lyric_tap_through();
        }
        if key_button(ui, from_right(tap_w + tap_gap, 64.0), "Undo", None, Icon::None, Style::Plain, can_undo && any, "timing-undo").on_hover_text("Ctrl+Z").clicked() {
            self.lyric_undo();
        }
    }

    /// A development aid for screenshots (WAVEFORM_SHEET=timing): the editor open with a line selected
    /// (WAVEFORM_TIMING_LINE, from 1), shown as playing at a second (WAVEFORM_TIMING_AT, no sound), or in tap through
    /// with that many lines tapped (WAVEFORM_TIMING_TAP: the lines after them shown untimed).
    pub fn lyric_editor_for_screenshot(&mut self) {
        let var = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
        let line = var("WAVEFORM_TIMING_LINE").map(|n| (n as usize).saturating_sub(1));
        self.open_lyric_editor(line);
        let e = &mut self.lyrics.editor;
        if let Some(n) = var("WAVEFORM_TIMING_TAP").map(|n| n as usize) {
            let n = n.min(e.lines.len().saturating_sub(1));
            for (i, l) in e.lines.iter_mut().enumerate() {
                if i >= n {
                    (l.t0, l.words, l.end, l.check) = (None, Vec::new(), None, None);
                } else {
                    l.check = None;
                }
            }
            e.opened = vec![None; e.lines.len()];
            e.tap = Some(Tap { taps: vec![(n.saturating_sub(1), e.lines.clone())] });
            e.selected = n;
            e.reveal = true;
        }
        if let Some(t) = var("WAVEFORM_TIMING_AT") {
            e.fake_at = Some(t);
        }
    }
}

struct Keys {
    space: bool,
    enter: bool,
    left: bool,
    right: bool,
    up: bool,
    down: bool,
    right_key: bool,
    next: bool,
    undo: bool,
    back: bool,
    shift: bool,
    alt: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Plain,
    Accent,
}

#[derive(Clone, Copy, PartialEq)]
enum Icon {
    None,
    Play,
    Pause,
}

fn key_box_width(painter: &egui::Painter, key: &str) -> f32 {
    (painter.layout_no_wrap(key.to_string(), FontId::proportional(11.0), Color32::WHITE).size().x + 10.0).max(18.0)
}

/// The small box with a key's name, its left edge at `at.x`, centred on `at.y`. Returns its rectangle.
fn key_box(painter: &egui::Painter, at: Pos2, key: &str, on_accent: bool, enabled: bool) -> Rect {
    let font = FontId::proportional(11.0);
    let galley = painter.layout_no_wrap(key.to_string(), font, Color32::WHITE);
    let rect = Rect::from_min_size(pos2(at.x, at.y - 9.0), vec2((galley.size().x + 10.0).max(18.0), 18.0));
    let fade = if enabled { 1.0 } else { 0.45 };
    let (fill, stroke, color) = if on_accent {
        (Color32::WHITE.gamma_multiply(0.22 * fade), Stroke::NONE, Color32::WHITE.gamma_multiply(fade))
    } else {
        (theme::BG, Stroke::new(1.0, HAIRLINE.gamma_multiply(fade.max(0.6))), QUIET.gamma_multiply(fade))
    };
    painter.rect(rect, 4, fill, stroke, StrokeKind::Inside);
    painter.galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, color);
    rect
}

/// A button of the editor: its words, the key that does the same in a small box (before or after them), an icon.
#[allow(clippy::too_many_arguments)]
fn key_button(ui: &mut Ui, rect: Rect, label: &str, key: Option<(&str, bool)>, icon: Icon, style: Style, enabled: bool, id: &str) -> Response {
    let response = ui.interact(rect, egui::Id::unique(id), if enabled { Sense::click() } else { Sense::hover() });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    let painter = ui.painter();
    let hover = ui.ctx().animate_bool_with_time(response.id, enabled && response.hovered(), theme::EASE);
    let pressed = enabled && response.is_pointer_button_down_on();
    let accent = style == Style::Accent && enabled;
    let (font, color) = if accent {
        (theme::semibold(14.0), Color32::WHITE)
    } else if enabled {
        (theme::small(), TEXT)
    } else {
        (theme::small(), QUIET.gamma_multiply(0.6))
    };
    if accent {
        let glow = VIOLET.gamma_multiply(0.10 + 0.08 * hover);
        for k in 1..=4u8 {
            painter.rect_filled(rect.expand(k as f32 * 2.0).translate(vec2(0.0, 3.0)), R_PANEL + k * 2, glow.gamma_multiply(1.0 / k as f32));
        }
        let fill = if pressed { VIOLET.gamma_multiply(0.78) } else { VIOLET.lerp_to_gamma(Color32::WHITE, 0.12 * hover) };
        painter.rect(rect, R_PANEL, fill, Stroke::new(1.0, VIOLET), StrokeKind::Inside);
    } else if !enabled {
        painter.rect(rect, R_CONTROL, RAISED.gamma_multiply(0.55), Stroke::new(1.0, HAIRLINE.gamma_multiply(0.7)), StrokeKind::Inside);
    } else if pressed {
        painter.rect(rect, R_CONTROL, PRESSED, Stroke::new(1.0, VIOLET), StrokeKind::Inside);
    } else {
        let fill = RAISED.lerp_to_gamma(HOVER, hover);
        let stroke = HAIRLINE.lerp_to_gamma(HAIRLINE_HOVER, hover);
        painter.rect(rect, R_CONTROL, fill, Stroke::new(1.0, stroke), StrokeKind::Inside);
    }
    // The pieces, centred together: [key] icon words [key].
    let galley = painter.layout_no_wrap(label.to_string(), font, color);
    let key_w = key.map_or(0.0, |(k, _)| {
        let g = painter.layout_no_wrap(k.to_string(), FontId::proportional(11.0), color);
        (g.size().x + 10.0).max(18.0) + 8.0
    });
    let icon_w = if icon == Icon::None { 0.0 } else { 16.0 };
    let total = galley.size().x + key_w + icon_w;
    let mut x = rect.center().x - total / 2.0;
    let y = rect.center().y;
    if let Some((k, true)) = key {
        x = key_box(painter, pos2(x, y), k, accent, enabled).right() + 8.0;
    }
    match icon {
        Icon::Play => {
            let pts = vec![pos2(x, y - 5.5), pos2(x + 9.5, y), pos2(x, y + 5.5)];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
            x += icon_w;
        }
        Icon::Pause => {
            for dx in [0.0, 6.0] {
                painter.rect_filled(Rect::from_min_size(pos2(x + dx, y - 5.5), vec2(3.0, 11.0)), 0.5, color);
            }
            x += icon_w;
        }
        Icon::None => {}
    }
    painter.galley(pos2(x, y - galley.size().y / 2.0), galley.clone(), color);
    x += galley.size().x;
    if let Some((k, false)) = key {
        key_box(painter, pos2(x + 8.0, y), k, accent, enabled);
    }
    if response.clicked() {
        response.surrender_focus();
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(t: Option<f64>, text: &str) -> Line {
        Line { t0: t, text: text.into(), words: Vec::new(), end: None, check: None }
    }

    fn starts(lines: &[Line]) -> Vec<Option<f64>> {
        lines.iter().map(|l| l.t0.map(|t| (t * 1000.0).round() / 1000.0)).collect()
    }

    #[test]
    fn a_line_set_takes_its_words_and_is_stopped_by_the_line_above() {
        let mut lines = vec![
            line(Some(10.0), "first line"),
            Line { t0: Some(14.0), text: "second one here".into(), words: vec![14.0, 14.4, 14.9], end: Some(15.5), check: None },
            line(Some(20.0), "third"),
        ];
        assert!(!set_start(&mut lines, 1, 14.5, false, 200.0));
        assert_eq!(lines[1].words, vec![14.5, 14.9, 15.4]);
        assert_eq!(lines[1].end, Some(16.0));
        assert!(set_start(&mut lines, 1, 5.0, false, 200.0), "the line above stops it");
        assert_eq!(starts(&lines)[1], Some(10.05));
    }

    #[test]
    fn a_start_past_later_lines_moves_and_marks_them() {
        let mut lines = vec![line(Some(10.0), "a b"), line(Some(12.0), "c d e"), line(Some(14.0), "f"), line(Some(30.0), "g")];
        set_start(&mut lines, 0, 13.0, false, 200.0);
        // line 2 goes to where line 1 has been sung (13 + 0.42 x 2 + 0.6), line 3 to where line 2 has; line 4 is clear
        assert_eq!(starts(&lines), vec![Some(13.0), Some(14.44), Some(16.30), Some(30.0)]);
        assert_eq!(lines.iter().map(|l| l.check).collect::<Vec<_>>(), vec![None, Some(Check::Moved), Some(Check::Moved), None]);
    }

    #[test]
    fn a_doubted_line_set_by_hand_loses_its_guessed_words() {
        let mut lines = vec![Line { t0: Some(10.0), text: "a b".into(), words: vec![10.0, 10.5], end: Some(11.0), check: Some(Check::Unheard) }];
        set_start(&mut lines, 0, 12.0, false, 200.0);
        assert_eq!((lines[0].t0, lines[0].words.len(), lines[0].end, lines[0].check), (Some(12.0), 0, None, None));
    }

    #[test]
    fn alt_moves_the_line_and_every_line_after_it() {
        let mut lines = vec![line(Some(10.0), "a"), line(Some(12.0), "b"), line(None, "c"), line(Some(14.0), "d")];
        lines[3].check = Some(Check::Odd);
        set_start(&mut lines, 1, 12.5, true, 200.0);
        assert_eq!(starts(&lines), vec![Some(10.0), Some(12.5), None, Some(14.5)]);
        assert_eq!(lines[3].check, Some(Check::Odd), "the lines after keep their marks");
    }

    #[test]
    fn play_points_and_the_line_being_sung() {
        let mut lines = vec![line(Some(10.0), "a b c"), line(Some(30.0), "d"), line(None, "e")];
        assert_eq!(play_point(&lines, 0), 8.0);
        lines[1].check = Some(Check::Unheard);
        assert_eq!(play_point(&lines, 1), 20.0, "a doubted line plays from the line above, at most 10 s before");
        assert_eq!(play_point(&lines, 2), 28.0);
        assert_eq!(tap_point(&lines, 0), 0.0);
        assert_eq!(tap_point(&lines, 2), 27.0);
        assert_eq!(lit(&lines, 11.0), Some(0));
        assert_eq!(lit(&lines, 20.0), None, "cleared 1.5 s after it has been sung, before a long gap");
        assert_eq!(lit(&lines, 30.5), Some(1));
        assert_eq!(music_after(&lines, 0).map(|g| (g * 100.0).round() / 100.0), Some(18.14));
        assert_eq!(next_check(&lines, 1), Some(1));
        assert_eq!(clock(64.529), "1:04.52");
    }

    #[test]
    fn a_tap_through_pass_and_back_a_line() {
        let mut e = Editor { lines: vec![line(None, "a"), line(None, "b"), line(None, "c")], ..Editor::default() };
        e.remember();
        e.tap = Some(Tap { taps: Vec::new() });
        for (i, t) in [(0, 5.0), (1, 8.0)] {
            let before = e.lines.clone();
            e.tap.as_mut().unwrap().taps.push((i, before));
            e.selected = i;
            e.set_selected(t, false, 200.0);
        }
        assert_eq!(starts(&e.lines), vec![Some(5.0), Some(8.0), None]);
        let (i, lines) = e.tap.as_mut().unwrap().taps.pop().unwrap();
        e.lines = lines;
        assert_eq!((i, starts(&e.lines)), (1, vec![Some(5.0), None, None]), "Back a line");
        e.tap = None;
        let undone = e.history.pop().unwrap();
        assert_eq!(starts(&undone), vec![None, None, None], "the pass is one undo step");
    }
}
