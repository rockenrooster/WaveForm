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
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Song {
    pub title: String,
    pub file: String,
    pub done: bool,
    pub video: Option<String>,
    pub look: Option<SavedLook>,
    pub seconds: f64,
    /// The song's drop list by ear, as the engine reads it (null: the finder's). Part of a still's key.
    pub drops: Option<Value>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct SavedLook {
    pub main: String,
    pub circle: Option<String>,
}

impl SavedLook {
    /// "ocean, spikes ring", or "ocean".
    pub fn words(&self) -> String {
        match self.circle.as_deref().map(|c| c.trim_start_matches("circle_")) {
            Some(ring) if !ring.is_empty() && ring != "none" => format!("{}, {ring} ring", self.main),
            _ => self.main.clone(),
        }
    }
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Visual {
    pub id: String,
    pub title: String,
    /// default, channel, world or legacy.
    pub kind: String,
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

/// One song on the drop timeline (`stviz.api timeline`).
#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct Timeline {
    pub title: String,
    pub seconds: f64,
    /// Loudness, 0..1, evenly over the song.
    pub level: Vec<f32>,
    /// [seconds, strength] of the hard hits: a drop is put on one within 0.07 s.
    pub hits: Vec<[f64; 2]>,
    /// What the drop finder finds on its own.
    pub found: Vec<Found>,
    /// The song's list by ear (`73.4`, `\"113.0 soft\"`), or none.
    pub pinned: Option<Vec<Value>>,
    /// `app` (placed in the app), `config` (config.toml) or none.
    pub source: Option<String>,
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(default)]
pub struct Found {
    pub t: f64,
    pub main: bool,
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
        #[serde(default)]
        text: String,
        #[serde(default)]
        seconds: f64,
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
        #[serde(default)]
        flash_over_s: f64,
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
    #[serde(other)]
    Other,
}

pub struct Current {
    pub index: usize,
    pub of: usize,
    pub title: String,
    /// None while the engine listens to the song (between `song` and `look`).
    pub look: Option<String>,
    pub song_seconds: f64,
    pub frame: f64,
    pub frames: f64,
    pub fps: f64,
    pub eta_s: f64,
    pub at: Instant,
}

pub struct Finished {
    pub title: String,
    pub path: Option<String>,
    pub seconds: f64,
    pub flash: f64,
    pub flash_over_s: f64,
    pub message: Option<String>,
}

/// A render, from Render to the engine's `end` (or a stop).
pub struct Run {
    /// Which render this is (Msg::Render carries it).
    pub id: u64,
    pub songs: Vec<String>,
    pub quality: String,
    pub output_dir: String,
    pub current: Option<Current>,
    pub finished: Vec<Finished>,
    pub rendered: usize,
    pub failed: usize,
    pub ended: bool,
    pub stopped: bool,
    pub error: Option<String>,
    /// Seconds of music per song, for the time left in the batch.
    pub lengths: BTreeMap<String, f64>,
    pub video_fps: f64,
}

impl Run {
    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Plan { songs, quality, output_dir, .. } => {
                self.songs = songs;
                self.quality = quality;
                self.output_dir = output_dir;
            }
            Event::Song { index, of, title } => {
                let song_seconds = self.lengths.get(&title).copied().unwrap_or(180.0);
                self.current = Some(Current { index, of, title, look: None, song_seconds, frame: 0.0, frames: 0.0, fps: 0.0, eta_s: 0.0, at: Instant::now() });
            }
            Event::Look { index, text, seconds } => {
                if let Some(current) = self.current.as_mut().filter(|c| c.index == index) {
                    current.look = Some(text);
                    current.song_seconds = seconds;
                }
            }
            Event::Progress { index, frame, frames, fps, eta_s } => {
                if let Some(current) = self.current.as_mut().filter(|c| c.index == index) {
                    (current.frame, current.frames, current.fps, current.eta_s, current.at) = (frame, frames, fps, eta_s, Instant::now());
                }
            }
            Event::Done { title, path, seconds, flash, flash_over_s } => {
                self.finished.push(Finished { title, path: Some(path), seconds, flash, flash_over_s, message: None });
                self.rendered += 1;
                self.current = None;
            }
            Event::Failed { title, message } => {
                self.finished.push(Finished { title, path: None, seconds: 0.0, flash: 0.0, flash_over_s: 0.0, message: Some(message) });
                self.failed += 1;
                self.current = None;
            }
            Event::End { rendered, failed } => {
                (self.rendered, self.failed, self.ended, self.current) = (rendered, failed, true, None);
            }
            Event::Error { message } => {
                self.error = Some(message);
            }
            Event::Other => {}
        }
    }

    /// Seconds left for the song in progress and for the whole batch, once the engine says.
    pub fn time_left(&self) -> Option<(f64, f64)> {
        let current = self.current.as_ref()?;
        if current.fps <= 0.0 {
            return None;
        }
        let song = (current.eta_s - current.at.elapsed().as_secs_f64()).max(0.0);
        // The songs after this one, at the speed this one renders, plus the analysis of each.
        let rest: f64 =
            self.songs.iter().skip(current.index).map(|t| self.lengths.get(t).copied().unwrap_or(180.0) * self.video_fps / current.fps + 15.0).sum();
        Some((song, song + rest))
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
        assert_eq!(info.songs[0].look.as_ref().unwrap().words(), "ocean, spikes ring");
    }

    #[test]
    fn a_run_follows_the_events() {
        let mut run = Run {
            id: 1,
            songs: vec![],
            quality: String::new(),
            output_dir: String::new(),
            current: None,
            finished: vec![],
            rendered: 0,
            failed: 0,
            ended: false,
            stopped: false,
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
        let (song, all) = run.time_left().unwrap();
        assert!((song - 190.0).abs() < 1.0 && (all - (190.0 + 200.0 * 60.0 / 30.0 + 15.0)).abs() < 1.0, "{song} {all}");
        run.apply(serde_json::from_str(r#"{"event":"failed","index":1,"title":"A","message":"no"}"#).unwrap());
        run.apply(serde_json::from_str(r#"{"event":"end","rendered":0,"skipped":0,"failed":1,"checks":0,"seconds":1}"#).unwrap());
        assert!(run.ended && run.failed == 1 && run.finished[0].message.as_deref() == Some("no"));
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
