//! What the app knows: the engine's `info`, the events of a render, and the run in progress.
//! Everything here comes from the engine as JSON; every field has a default so a missing or new
//! field never takes the window down.

use std::collections::BTreeMap;
use std::time::Instant;

use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Info {
    pub root: String,
    pub songs_dir: String,
    pub output_dir: String,
    pub songs: Vec<Song>,
    pub visuals: Vec<Visual>,
    pub default: String,
    pub quality: String,
    pub qualities: BTreeMap<String, Quality>,
    pub estimate: BTreeMap<String, Estimate>,
    /// Kept as JSON: the app sends the whole object back on every change.
    pub settings: Value,
    pub problems: Vec<String>,
    /// Free bytes on the videos folder's drive (0: not known).
    pub free_bytes: f64,
    /// Settings' badge has an equalizer printed above and below its name (the engine's cover.has_equalizer): a song's
    /// Colors sheet then offers to play it. False from an engine before 0.1.0.60.
    pub badge_has_equalizer: bool,
    /// What "calm" and "intense" are measured by in this library (the engine's mood::Scale). Handed back with every picture and video asked
    /// for, so that the two are made on one scale; null from an engine before 0.3.
    pub mood_scale: Value,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Song {
    pub title: String,
    pub file: String,
    /// Added from another folder (dropped on the window), not in the songs folder.
    pub added: bool,
    /// Its title and artist as its title card has them: from its file's tags, or as Settings say.
    pub name: String,
    pub artist: String,
    pub done: bool,
    pub video: Option<String>,
    /// Every video of it, its own first (`video`), then the others, the newest first.
    pub videos: Vec<Video>,
    pub look: Option<SavedLook>,
    pub seconds: f64,
    /// The song's drop list by ear, as the engine reads it (null: the finder's). Part of a still's key.
    pub drops: Option<Value>,
    /// The drops of that list that are still the finder's own as it found them (`Kept`, the snapshot kept when its
    /// drops are accepted), as the engine uses them now; none when there are none. Part of a still's key.
    pub kept: Option<Value>,
    /// "timed" (its video shows them), "written" (not timed yet) or none. Part of a still's key.
    pub lyrics: Option<String>,
    /// Its lyrics are not turned off for it (the Lyrics sheet).
    pub lyrics_on: bool,
    /// When its timed lyrics were last written (0: none). Part of a still's key.
    pub lyrics_stamp: f64,
    /// Lines of its timing that are doubted and not left out: a mark on the Lyrics Edit… button.
    pub lyrics_checks: u32,
    /// Its timing by listening is from before doubtful lines were marked: how sure it is, is not known (a mark too).
    pub lyrics_unmarked: bool,
    /// Its own lyrics style (the Lyrics sheet); none: Settings'. Part of a still's key.
    pub lyrics_style: Option<String>,
    /// Its own colours (the Colours sheet, `colors::Own`); none: each look's own. Part of a still's key.
    pub colors: Option<Value>,
}

/// One of a song's videos, and the id of the look it was made with (none: its sidecar is gone).
#[derive(Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Video {
    pub path: String,
    pub look: Option<String>,
}

impl Video {
    /// "Nebula · Song (Nebula).mp4": how the menus name it.
    pub fn words(&self, info: &Info) -> String {
        let file = std::path::Path::new(&self.path).file_name().map_or(String::new(), |n| n.to_string_lossy().to_string());
        match &self.look {
            Some(id) => format!("{} · {file}", info.look_title(id)),
            None => file,
        }
    }
}

/// One song's lyrics as the engine's `lyrics` command tells them.
#[derive(Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Lyrics {
    /// The timed lines: start in seconds, text.
    pub lines: Vec<(f64, String)>,
    /// "auto" (timed by listening), "hand" (set in the timing editor), "own" (timed lyrics given) or none.
    pub timed: Option<String>,
    /// The written lyrics, and where they are from: "app" (given here) or "song" (the file's tags).
    pub written: Option<String>,
    pub from: Option<String>,
    pub on: bool,
    /// The speech model is downloaded, and how much is left to download when it is not.
    pub model: bool,
    pub to_fetch: f64,
    /// The share of the words the model heard, when they were timed just now.
    pub heard: Option<f64>,
    /// The song's own style (none: Settings'), and Settings' style for every song.
    pub style: Option<String>,
    pub default_style: String,
    /// The song's words in ( ) are left out of its timed lyrics.
    pub skip_parens: bool,
    /// For the timing editor: every line in song order (a line without a time has none), and the written lines when
    /// nothing is timed yet.
    pub timed_lines: Vec<TimedLine>,
    pub written_lines: Vec<String>,
    /// The timing carries its doubts (false: timed by listening before they were marked).
    pub marked: bool,
    /// A timing by hand keeps the one it replaced ("Forget my timing" brings it back).
    pub before: bool,
}

/// One line of a song's lyrics as the timing editor gets it (`api lyrics` "timed_lines").
#[derive(Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct TimedLine {
    /// Its start; none for a line kept without a time.
    pub t0: Option<f64>,
    pub text: String,
    /// Each word's start, when the timing has them (else the engine spreads the words over the line).
    pub words: Vec<f64>,
    /// When the line has been sung, when the timing says.
    pub end: Option<f64>,
    /// Why its time is doubted: "unheard", "odd" or "moved".
    pub check: Option<String>,
    /// Left out of the video (Leave out): too short to read, or sung over another line. It keeps its time.
    pub out: bool,
}

#[derive(Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct SavedLook {
    pub main: String,
    pub circle: Option<String>,
    /// Which variation of the look it is (the engine's seed, 0..1), and the colours it was made with ("cover", "emblem"):
    /// its pictures are drawn with them, as a video that keeps the look is.
    pub seed: Option<f64>,
    pub palette: Option<String>,
    /// The song's place on the mood map when it was made: how big its kicks are drawn follows from it.
    pub mood: Option<[f64; 2]>,
}

impl SavedLook {
    /// "Ocean, spikes ring", or "Ocean": the look's title as `info` names it.
    pub fn words(&self, info: &Info) -> String {
        let main = info.look_title(&self.main);
        match self.circle.as_deref().map(|c| c.trim_start_matches("circle_")) {
            Some(ring) if !ring.is_empty() && ring != "none" => format!("{main}, {ring} ring"),
            _ => main,
        }
    }
}

impl Info {
    /// The look has an object of its own that a song can have its badge laid round.
    pub fn lays_the_badge(&self, look: &str) -> bool {
        self.visuals.iter().any(|v| v.id == look && v.wrap)
    }

    /// A visual's title ("Default v3" for default_v3); the id when this version does not have it.
    pub fn look_title(&self, id: &str) -> String {
        self.visuals.iter().find(|v| v.id == id).map_or(id.to_string(), |v| v.title.clone())
    }
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Visual {
    pub id: String,
    pub title: String,
    /// default, channel, world or legacy.
    pub kind: String,
    /// A channel look (the emblem in its disc): its colours are the cover's or the channel's, as Settings say.
    pub emblem: bool,
    /// The look spreads the song's cover behind it: a song's own cover fit (the Appearance sheet) shows in it.
    pub backdrop: bool,
    /// The look has an object of its own that a song can have its badge laid round (the Appearance sheet).
    pub wrap: bool,
    /// It shows Settings' badge on its own object unasked: the label of Revolution's record, what stands in Faultline's gap.
    pub badge: bool,
    /// The ring styles round the cover this look can have (its scene's "rings"), the first the one its pictures show
    /// unless one is chosen for it (Settings' look.rings, the Look column's Ring row).
    pub rings: Vec<String>,
}

/// What a song's colours start from (`api colors`): five colours each, "#rrggbb", background to hot accent.
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Palettes {
    pub title: String,
    pub cover: Vec<String>,
    pub emblem: Vec<String>,
    pub palettes: BTreeMap<String, Vec<String>>,
    /// The song's own colours as saved, or null.
    pub colors: Option<Value>,
    /// The Oklab lightness of each stop the looks were tested with.
    pub lightness: Vec<f64>,
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(default)]
pub struct Quality {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub samples: u32,
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(default)]
pub struct Estimate {
    pub mb_per_s: f64,
    pub render_x: f64,
}

/// One song on the drop timeline (`api timeline`).
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Timeline {
    pub title: String,
    pub seconds: f64,
    /// The latest moment a drop can start: none is drawn in the 2 s after the music ends, and the engine refuses one
    /// there. None from an engine before 0.1.0.60: the end of the song.
    pub last: Option<f64>,
    /// Loudness, 0..1, evenly over the song.
    pub level: Vec<f32>,
    /// [seconds, strength] of the hard hits: the editor snaps a drop to one within 0.12 s (Alt does not).
    pub hits: Vec<[f64; 2]>,
    /// What the drop finder finds on its own.
    pub found: Vec<Found>,
    /// The song's list by ear (`73.4`, `\"113.0 soft\"`), or none.
    pub pinned: Option<Vec<Value>>,
    /// The drops of that list that are still the finder's, as it found them (saved with the list when it was accepted).
    pub kept: Option<Vec<Kept>>,
    /// The song file as the engine read it (its size and age): a snapshot saved with the list holds for this file only.
    pub file: Option<String>,
    /// `app` (placed in the app), `config` (config.toml) or none.
    pub source: Option<String>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Found {
    pub t: f64,
    pub main: bool,
    /// How sure the finder is of it: "strong", or "check" (worth a listen). None from an engine before 0.1.0.60.
    pub confidence: Option<String>,
    /// Why it is worth a listen ("Two possible starts", "Main and soft are close", ...); with "check" only.
    pub reason: Option<String>,
    /// Where it starts and ends, and where the next drop the finder found starts, in the engine's ticks (60 a second;
    /// `t` is the start to the millisecond). None from an engine before 0.1.0.61.
    pub tick: Option<i64>,
    pub end: Option<i64>,
    pub next: Option<i64>,
    /// A soft drop it is not sure of: only shown, and in no picture until it is put on the song's list.
    pub suggested: bool,
}

/// A drop of the list that is still the finder's own, as found (docs/AUDIO_TIMING_REVIEW.md 3): `t` its time in the
/// list, its start and end ticks and the start tick of the drop that followed it when it was found. Saved with the
/// list, so that keeping the finder's drops (They're right, Use what the finder found) changes nothing in the picture:
/// the engine starts it on its tick and, while the drop after it is still the same, ends it where the finder did.
#[derive(Deserialize, serde::Serialize, Clone, Copy, PartialEq, Debug, Default)]
pub struct Kept {
    pub t: f64,
    pub tick: i64,
    pub end: i64,
    pub next: Option<i64>,
}

impl Kept {
    /// A found drop as the snapshot keeps it (none from an engine that gives no ticks).
    pub fn of(found: &Found) -> Option<Kept> {
        Some(Kept { t: found.t, tick: found.tick?, end: found.end?, next: found.next })
    }
}

impl Found {
    /// Why the finder is not sure of this drop, when it is not.
    pub fn doubt(&self) -> Option<&str> {
        (self.confidence.as_deref() == Some("check")).then(|| self.reason.as_deref().unwrap_or("Worth a listen"))
    }
}

/// One line of `render`.
#[derive(Deserialize, Debug)]
#[serde(tag = "event", rename_all = "lowercase")]
pub enum Event {
    Plan {
        #[serde(default)]
        songs: Vec<String>,
        #[serde(default)]
        quality: String,
        #[serde(default)]
        need_bytes: f64,
        #[serde(default)]
        output_dir: String,
    },
    Song {
        index: usize,
        of: usize,
        title: String,
    },
    Look {
        index: usize,
        /// The video it is made into: the song's own name, or beside a video there already ("Song (Opal).mp4").
        #[serde(default)]
        out: String,
        #[serde(default)]
        text: String,
        #[serde(default)]
        seconds: f64,
        #[serde(default)]
        look: SavedLook,
    },
    Progress {
        index: usize,
        frame: f64,
        frames: f64,
        #[serde(default)]
        fps: f64,
        #[serde(default)]
        eta_s: f64,
    },
    Done {
        title: String,
        path: String,
        #[serde(default)]
        seconds: f64,
        #[serde(default)]
        flash: f64,
        /// Of saturated red alone (`flash` is the worse of light and red).
        #[serde(default)]
        flash_red: f64,
        #[serde(default)]
        flash_over_s: f64,
        /// The graphics card's video was not right and the song was made again on the CPU: why.
        #[serde(default)]
        encoder_note: Option<String>,
    },
    Failed {
        title: String,
        message: String,
    },
    End {
        #[serde(default)]
        rendered: usize,
        #[serde(default)]
        failed: usize,
    },
    Error {
        message: String,
    },
    /// Held between two frames, as it was asked; and going on again.
    Paused,
    Resumed,
    /// The song's lyrics being timed by listening, before its frames.
    Lyrics {
        index: usize,
        #[serde(default)]
        frac: f64,
    },
    #[serde(other)]
    Other,
}

impl Current {
    /// The half-written video a stopped or crashed render of it leaves: beside the video it was being made into.
    pub fn part(&self, output_dir: &str) -> std::path::PathBuf {
        match &self.out {
            Some(out) => std::path::Path::new(out).with_extension("part.mp4"),
            None => std::path::Path::new(output_dir).join(format!("{}.part.mp4", self.title)),
        }
    }
}

pub struct Current {
    pub index: usize,
    pub of: usize,
    pub title: String,
    /// None while the engine listens to the song (between `song` and `look`).
    pub look: Option<String>,
    /// The look's id, once the engine has said.
    pub look_id: String,
    /// The video it is made into, once the engine has said (`look`): its unfinished `.part.mp4` is beside it.
    pub out: Option<String>,
    pub song_seconds: f64,
    pub frame: f64,
    pub frames: f64,
    pub fps: f64,
    pub eta_s: f64,
    pub at: Instant,
    /// How far the timing of its lyrics is, while that runs.
    pub lyrics: Option<f64>,
}

pub struct Finished {
    pub title: String,
    pub path: Option<String>,
    pub seconds: f64,
    pub flash: f64,
    pub flash_red: f64,
    pub flash_over_s: f64,
    pub message: Option<String>,
    /// Said about a video that was made all the same (the graphics card's was not right: made on the CPU).
    pub note: Option<String>,
}

impl Finished {
    /// A song that was not made, and why.
    pub fn not_made(title: String, why: impl Into<String>) -> Finished {
        Finished { title, path: None, seconds: 0.0, flash: 0.0, flash_red: 0.0, flash_over_s: 0.0, message: Some(why.into()), note: None }
    }
}

/// How long songs take to make on this PC, learned from the finished ones: seconds of work for a second of music, by "quality|encoder|look",
/// and by "quality|encoder|*" over every look. The engine's own estimate (`Estimate::render_x`, one PC's numbers) only stands in until a
/// song has been made.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, Deserialize)]
#[serde(transparent)]
pub struct Speeds(BTreeMap<String, f64>);

/// What a song costs besides its picture: the engine's start, the song listened to, the file finished.
const SONG_EXTRA_S: f64 = 6.0;

impl Speeds {
    fn key(quality: &str, gpu: bool, look: &str) -> String {
        format!("{quality}|{}|{look}", if gpu { "gpu" } else { "cpu" })
    }

    /// A finished song: `seconds` of work for `song_seconds` of music.
    pub fn learn(&mut self, quality: &str, gpu: bool, look: &str, seconds: f64, song_seconds: f64) {
        if song_seconds < 30.0 || seconds <= 0.0 {
            return; // the fixed costs would be most of it
        }
        let x = seconds / song_seconds;
        for (key, new) in [(Self::key(quality, gpu, look), 0.5), (Self::key(quality, gpu, "*"), 0.3)] {
            self.0.entry(key).and_modify(|held| *held += new * (x - *held)).or_insert(x);
        }
    }

    /// Seconds of work for a second of music. A look not made yet: the average of the quality's; a quality not made yet: the engine's
    /// estimate, times how much slower or faster this PC has been than those estimates.
    pub fn x(&self, info: &Info, quality: &str, gpu: bool, look: Option<&str>) -> f64 {
        let held = |look: &str| self.0.get(&Self::key(quality, gpu, look)).copied();
        if let Some(x) = look.and_then(held).or_else(|| held("*")) {
            return x;
        }
        let guess = |quality: &str| info.estimate.get(quality).map(|e| e.render_x).filter(|x| *x > 0.0);
        let (mut same, mut other) = (Vec::new(), Vec::new());
        for (key, x) in &self.0 {
            let mut parts = key.split('|');
            if let (Some(q), Some(encoder), Some("*")) = (parts.next(), parts.next(), parts.next())
                && let Some(g) = guess(q)
            {
                if (encoder == "gpu") == gpu { &mut same } else { &mut other }.push((x / g).ln());
            }
        }
        let known = if same.is_empty() { other } else { same };
        let pace = if known.is_empty() { 1.0 } else { (known.iter().sum::<f64>() / known.len() as f64).exp() };
        guess(quality).unwrap_or(1.0) * pace
    }

    /// Seconds to make a song that long.
    pub fn seconds(&self, info: &Info, song_seconds: f64, quality: &str, gpu: bool, look: Option<&str>) -> f64 {
        song_seconds * self.x(info, quality, gpu, look) + SONG_EXTRA_S
    }
}

/// A song waiting in the render queue, with everything chosen for it when it was added: the look, what to do if it is
/// made already, the quality and the settings (reactions, title card, ring, fades). Changes made after it was added go
/// to the songs added after them. Its drops are its own anyway (saved per song); the folders are the app's.
#[derive(Clone, Debug, serde::Serialize, Deserialize)]
pub struct Queued {
    pub title: String,
    /// "random" (fits its mood, or the look the song keeps), "default", or a visual id.
    pub look: String,
    /// The look as the queue shows it.
    pub look_words: String,
    pub redo: crate::Redo,
    /// What to do if it is made already as it was chosen; `redo` is New instead while another video of it comes before it
    /// (App::settle_queue). None: a queue kept from before 0.3.
    #[serde(default)]
    pub asked: Option<crate::Redo>,
    pub quality: String,
    /// The settings object as it was (the engine's SETTINGS), without the folders.
    pub settings: Value,
    /// The variation of the look its picture showed (0..1): the video is made with it. None: the engine draws one (Fits
    /// each song, whose look is not known yet, or a queue kept from before 0.2.0.0).
    #[serde(default)]
    pub seed: Option<f64>,
    /// The mood scale that picture was made on (Info::mood_scale). Null: the one in force.
    #[serde(default)]
    pub mood_scale: Value,
}

impl Queued {
    /// The engine job that makes it.
    pub fn job(&self) -> Value {
        let mut job = serde_json::json!({"songs": [self.title], "look": self.look, "redo": self.redo.word(), "quality": self.quality, "settings": self.settings});
        if let Some(seed) = self.seed {
            job["seed"] = seed.into();
        }
        if !self.mood_scale.is_null() {
            job["mood_scale"] = self.mood_scale.clone();
        }
        job
    }

    /// The graphics card encodes it.
    pub fn gpu(&self) -> bool {
        self.settings.pointer("/video/encoder").and_then(Value::as_str) == Some("gpu")
    }

    /// The look it is made with, when that is known before the engine picks one.
    pub fn look_id(&self) -> Option<&str> {
        match self.look.as_str() {
            "random" => None,
            "default" => self.settings.pointer("/look/default").and_then(Value::as_str),
            id => Some(id),
        }
    }
}

/// A render, from Render until the queue is empty (or a stop): one engine job per song.
pub struct Run {
    /// The engine job in progress (Msg::Render carries it).
    pub id: u64,
    pub quality: String,
    pub output_dir: String,
    pub current: Option<Current>,
    pub finished: Vec<Finished>,
    pub rendered: usize,
    pub failed: usize,
    /// The whole run is over (the queue went empty, or it was stopped or broke).
    pub ended: bool,
    /// The engine said `end` for the job in progress.
    pub job_done: bool,
    pub stopped: bool,
    /// The engine holds the render between two frames.
    pub paused: bool,
    /// What was asked last: hold it, or go on. The engine answers after the frame it is at (`paused`).
    pub pause_asked: bool,
    pub error: Option<String>,
    /// Seconds of music per song, for the time left in the batch.
    pub lengths: BTreeMap<String, f64>,
    pub video_fps: f64,
}

impl Run {
    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Plan { quality, output_dir, .. } => {
                self.quality = quality;
                self.output_dir = output_dir;
            }
            Event::Song { index, of, title } => {
                let song_seconds = self.lengths.get(&title).copied().unwrap_or(180.0);
                self.current = Some(Current {
                    index,
                    of,
                    title,
                    look: None,
                    look_id: String::new(),
                    out: None,
                    song_seconds,
                    frame: 0.0,
                    frames: 0.0,
                    fps: 0.0,
                    eta_s: 0.0,
                    at: Instant::now(),
                    lyrics: None,
                });
            }
            Event::Look { index, out, text, seconds, look } => {
                if let Some(current) = self.current.as_mut().filter(|c| c.index == index) {
                    current.look = Some(text);
                    current.look_id = look.main;
                    current.out = (!out.is_empty()).then_some(out);
                    current.song_seconds = seconds;
                }
            }
            Event::Progress { index, frame, frames, fps, eta_s } => {
                if let Some(current) = self.current.as_mut().filter(|c| c.index == index) {
                    (current.frame, current.frames, current.fps, current.eta_s, current.at) = (frame, frames, fps, eta_s, Instant::now());
                    current.lyrics = None;
                }
            }
            Event::Lyrics { index, frac } => {
                if let Some(current) = self.current.as_mut().filter(|c| c.index == index) {
                    (current.lyrics, current.at) = (Some(frac), Instant::now());
                }
            }
            Event::Done { title, path, seconds, flash, flash_red, flash_over_s, encoder_note } => {
                self.finished.push(Finished { title, path: Some(path), seconds, flash, flash_red, flash_over_s, message: None, note: encoder_note });
                self.rendered += 1;
                self.current = None;
            }
            Event::Failed { title, message } => {
                self.finished.push(Finished::not_made(title, message));
                self.failed += 1;
                self.current = None;
            }
            Event::Paused | Event::Resumed => {
                self.paused = matches!(event, Event::Paused);
                if let Some(current) = self.current.as_mut() {
                    // The time left stands still meanwhile: it was as of the last word from the engine.
                    current.eta_s = if self.paused { (current.eta_s - current.at.elapsed().as_secs_f64()).max(0.0) } else { current.eta_s };
                    current.at = Instant::now();
                }
            }
            // One job of the queue: its songs were counted as they were done or failed.
            Event::End { .. } => (self.job_done, self.current) = (true, None),
            Event::Error { message } => {
                self.error = Some(message);
            }
            Event::Other => {}
        }
    }

    /// Seconds left for the song in progress, and for it and the songs waiting after it, once the engine says how fast it goes. `waiting_s`: what
    /// the waiting ones take, each at its own quality and look (Speeds); `expected`: this one's seconds of work for a second of music. A
    /// PC that goes slower or faster at this one than expected (something else runs too) is taken to go on so.
    pub fn time_left(&self, waiting_s: f64, expected: f64) -> Option<(f64, f64)> {
        let current = self.current.as_ref()?;
        if current.fps <= 0.0 {
            return None;
        }
        let since = if self.paused { 0.0 } else { current.at.elapsed().as_secs_f64() };
        let song = (current.eta_s - since).max(0.0);
        let pace = (self.video_fps / current.fps / expected.max(1e-6)).clamp(0.2, 10.0);
        Some((song, song + waiting_s * pace))
    }
}

/// "1:52", "1:04:10".
pub fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0).round() as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

/// "14 min", "2 h 10 min", "under a minute".
pub fn duration_words(seconds: f64) -> String {
    let m = (seconds / 60.0).round() as u64;
    match m {
        0 => "under a minute".into(),
        1..=59 => format!("{m} min"),
        _ if m.is_multiple_of(60) => format!("{} h", m / 60),
        _ => format!("{} h {} min", m / 60, m % 60),
    }
}

/// "1.6 GB", "540 MB".
pub fn size_words(megabytes: f64) -> String {
    if megabytes >= 1000.0 { format!("{:.1} GB", megabytes / 1024.0) } else { format!("{:.0} MB", megabytes.max(1.0)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_lines_parse_and_unknown_ones_do_not_fail() {
        let plan: Event =
            serde_json::from_str(r#"{"event":"plan","songs":["A"],"skipped":0,"quality":"high","need_bytes":1e9,"free_bytes":2,"output_dir":"x"}"#).unwrap();
        assert!(matches!(plan, Event::Plan { ref songs, .. } if songs == &["A"]));
        let other: Event = serde_json::from_str(r#"{"event":"stopped"}"#).unwrap();
        assert!(matches!(other, Event::Other));
        assert!(serde_json::from_str::<Event>(r#"{"no":"event"}"#).is_err());
        let info: Info = serde_json::from_str(r#"{"songs":[{"title":"A","look":{"main":"ocean","circle":"circle_spikes","seed":1}}],"new_key":1}"#).unwrap();
        assert_eq!(info.songs[0].look.as_ref().unwrap().words(&info), "ocean, spikes ring");
    }

    #[test]
    fn a_run_follows_the_events() {
        let mut run = Run {
            id: 1,
            quality: String::new(),
            output_dir: String::new(),
            current: None,
            finished: vec![],
            rendered: 0,
            failed: 0,
            ended: false,
            job_done: false,
            stopped: false,
            paused: false,
            pause_asked: false,
            error: None,
            lengths: [("A".to_string(), 100.0), ("B".to_string(), 200.0)].into(),
            video_fps: 60.0,
        };
        for line in [
            r#"{"event":"plan","songs":["A","B"],"quality":"high","need_bytes":1,"output_dir":"o"}"#,
            r#"{"event":"song","index":1,"of":2,"title":"A"}"#,
            r#"{"event":"look","index":1,"title":"A","text":"ocean","seconds":100}"#,
            r#"{"event":"progress","index":1,"frame":300,"frames":6000,"fps":30,"eta_s":190}"#,
        ] {
            run.apply(serde_json::from_str(line).unwrap());
        }
        // 30 of 60 frames a second: 2 s of work for a second of music, as expected; then half as fast as expected.
        let (song, all) = run.time_left(400.0, 2.0).unwrap();
        assert!((song - 190.0).abs() < 1.0 && (all - 590.0).abs() < 1.0, "{song} {all}");
        assert!((run.time_left(400.0, 1.0).unwrap().1 - 990.0).abs() < 1.0);
        // Paused: the time left stands still, and goes on from there.
        run.current.as_mut().unwrap().at -= std::time::Duration::from_secs(10);
        run.apply(serde_json::from_str(r#"{"event":"paused"}"#).unwrap());
        run.current.as_mut().unwrap().at -= std::time::Duration::from_secs(20); // (not minutes: a PC just started has no moment that long ago)
        assert!(run.paused && (run.time_left(0.0, 2.0).unwrap().0 - 180.0).abs() < 1.0);
        run.apply(serde_json::from_str(r#"{"event":"resumed"}"#).unwrap());
        assert!(!run.paused && (run.time_left(0.0, 2.0).unwrap().0 - 180.0).abs() < 1.0);
        run.apply(serde_json::from_str(r#"{"event":"failed","index":1,"title":"A","message":"no"}"#).unwrap());
        run.apply(serde_json::from_str(r#"{"event":"end","rendered":0,"skipped":0,"failed":1,"checks":0,"seconds":1}"#).unwrap());
        assert!(run.job_done && !run.ended && run.failed == 1 && run.finished[0].message.as_deref() == Some("no"));
    }

    /// "all:" counted every waiting song at the current one's speed: with a Draft running, a 3-minute 4K song was a minute.
    #[test]
    fn a_waiting_song_is_counted_at_its_own_quality() {
        let info: Info = serde_json::from_str(r#"{"estimate": {"draft": {"render_x": 0.35}, "high": {"render_x": 1.9}, "4k": {"render_x": 3.8}}}"#).unwrap();
        let mut speeds = Speeds::default();
        assert!((speeds.seconds(&info, 180.0, "4k", false, Some("ocean")) - (180.0 * 3.8 + SONG_EXTRA_S)).abs() < 1e-9, "nothing made yet: the engine's own");
        // This PC takes twice the engine's estimate for Draft: 4K is taken to be twice too, until one has been made.
        speeds.learn("draft", false, "ocean", 126.0, 180.0);
        assert!((speeds.x(&info, "4k", false, None) - 7.6).abs() < 1e-9);
        assert!((speeds.x(&info, "draft", false, Some("nebula")) - 0.7).abs() < 1e-9, "a look not made yet: the quality's average");
        speeds.learn("4k", false, "nebula", 1800.0, 180.0);
        assert!((speeds.x(&info, "4k", false, Some("nebula")) - 10.0).abs() < 1e-9);
        // The next one like it counts for half, and the graphics card's songs are kept apart.
        speeds.learn("4k", false, "nebula", 900.0, 180.0);
        assert!((speeds.x(&info, "4k", false, Some("nebula")) - 7.5).abs() < 1e-9);
        speeds.learn("4k", true, "nebula", 360.0, 180.0);
        assert_eq!((speeds.x(&info, "4k", true, Some("nebula")), speeds.x(&info, "4k", false, Some("nebula"))), (2.0, 7.5));
        speeds.learn("high", true, "nebula", 9.0, 3.0);
        assert!(!speeds.0.contains_key("high|gpu|*"), "a few seconds of music say nothing");
        let back: Speeds = serde_json::from_str(&serde_json::to_string(&speeds).unwrap()).unwrap();
        assert_eq!(back, speeds);
    }

    #[test]
    fn a_queued_song_keeps_its_own_choices() {
        let settings = serde_json::json!({"react": {"flash": 0.5}, "title": {"show": "off"}});
        let queued = Queued {
            title: "A".into(),
            look: "ocean".into(),
            look_words: "Ocean".into(),
            redo: crate::Redo::New,
            asked: None,
            quality: "draft".into(),
            settings: settings.clone(),
            seed: Some(0.4821),
            mood_scale: serde_json::json!({"songs": 0}),
        };
        let job = queued.job();
        assert_eq!(
            job,
            serde_json::json!({"songs": ["A"], "look": "ocean", "redo": "new", "quality": "draft", "settings": settings, "seed": 0.4821, "mood_scale": {"songs": 0}})
        );
        // Kept across a restart (main.rs Saved.queue).
        let back: Vec<Queued> = serde_json::from_str(&serde_json::to_string(&[&queued]).unwrap()).unwrap();
        assert_eq!(back[0].job(), job);
        // A queue kept from before 0.2.0.0 has no variation: the engine draws one, as it did then.
        let mut old = serde_json::to_value(&queued).unwrap();
        old.as_object_mut().unwrap().remove("seed");
        old.as_object_mut().unwrap().remove("mood_scale");
        let old: Queued = serde_json::from_value(old).unwrap();
        assert!(old.seed.is_none() && old.job().get("seed").is_none() && old.job().get("mood_scale").is_none());
    }

    #[test]
    fn a_song_made_again_leaves_its_half_video_beside_the_new_name() {
        let mut run = Run {
            id: 1,
            quality: String::new(),
            output_dir: r"C:\videos".into(),
            current: None,
            finished: vec![],
            rendered: 0,
            failed: 0,
            ended: false,
            job_done: false,
            stopped: false,
            paused: false,
            pause_asked: false,
            error: None,
            lengths: Default::default(),
            video_fps: 60.0,
        };
        run.apply(serde_json::from_str(r#"{"event":"song","index":1,"of":1,"title":"A"}"#).unwrap());
        let part = |run: &Run| run.current.as_ref().map(|c| c.part(&run.output_dir));
        assert_eq!(part(&run), Some(std::path::PathBuf::from(r"C:\videos\A.part.mp4")), "before the engine has said");
        // A.mp4 is there already: the engine makes this one beside it, its look in its name.
        run.apply(serde_json::from_str(r#"{"event":"look","index":1,"title":"A","out":"C:\\videos\\A (Opal).mp4","text":"opal","seconds":100}"#).unwrap());
        assert_eq!(part(&run), Some(std::path::PathBuf::from(r"C:\videos\A (Opal).part.mp4")), "a Stop removes this one, not A's");
    }

    #[test]
    fn words_for_times_and_sizes() {
        assert_eq!(clock(112.0), "1:52");
        assert_eq!(clock(3850.0), "1:04:10");
        assert_eq!(duration_words(14.0 * 60.0), "14 min");
        assert_eq!(duration_words(130.0 * 60.0), "2 h 10 min");
        assert_eq!(size_words(1640.0), "1.6 GB");
        assert_eq!(size_words(540.0), "540 MB");
    }
}
