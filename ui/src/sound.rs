//! A whole song's sound in memory: cut once by the engine (a WAV file), read off the window's thread, played by
//! `player::Player`, whose position is the sound's own clock. The lyric timing editor, the Drops sheet and the live
//! preview each hold one, for the song they show.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

use eframe::egui;

use crate::engine::Engine;
use crate::player::{Player, Sound};

/// Taken off a moment marked by hand while the song plays: the key, the frame and the sound card are that late together
/// (late is worse than early).
pub const TAP_LEAD_S: f64 = 0.06;
/// In the name of the file a whole song is cut to.
pub const WHOLE: &str = "-whole-";
/// How much of a song is cut at most, seconds.
const LONGEST_S: f64 = 1800.0;
/// Columns of the loudness kept beside the sound.
const LEVEL_POINTS: usize = 2400;

#[derive(Default)]
pub enum Audio {
    #[default]
    None,
    /// The whole song asked of the engine, as a WAV file, and when.
    Asked(PathBuf, Instant),
    /// Read into memory off the window's thread, with its loudness.
    Reading(Receiver<Result<(Sound, Vec<f32>), String>>),
    Ready(Player),
    Failed(String),
}

#[derive(Default)]
pub struct SongSound {
    pub audio: Audio,
    /// The song the sound is of.
    pub song: Option<String>,
    /// Its loudness, 0..1, evenly over it.
    pub level: Vec<f32>,
    /// Playing at this moment of the song without a sound device: the tests, and a picture of the window.
    pub fake_at: Option<f64>,
}

impl SongSound {
    /// Asks the engine for `song`'s sound, unless it is here or on its way already.
    pub fn fetch(&mut self, engine: Option<&Engine>, song: &str) {
        if self.song.as_deref() == Some(song) && !matches!(self.audio, Audio::None | Audio::Failed(_)) {
            return;
        }
        self.audio = Audio::None;
        self.level.clear();
        self.song = Some(song.to_string());
        let Some(engine) = engine else {
            self.audio = Audio::Failed("the engine is not running".into());
            return;
        };
        let key: String = song.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
        // Each ask its own file: a song chosen again while its first cut is still coming is not written over meanwhile.
        static ASKED: AtomicU64 = AtomicU64::new(0);
        let n = ASKED.fetch_add(1, Ordering::Relaxed);
        let out = crate::cache::data_dir().join("audio").join(format!("{key}{WHOLE}{}-{n}.wav", std::process::id()));
        self.audio = Audio::Asked(out.clone(), Instant::now());
        engine.audio(song, 0.0, LONGEST_S, &out); // the engine cuts what there is
    }

    /// The engine's answer: true when the file is the one this sound waits for, which is then read (and deleted).
    pub fn arrived(&mut self, asked: &Path, result: &Result<(PathBuf, f64), String>, ctx: &egui::Context) -> bool {
        if !matches!(&self.audio, Audio::Asked(out, _) if out == asked) {
            return false;
        }
        match result {
            Ok((path, _)) => {
                let (tx, rx) = channel();
                let (path, ctx) = (path.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let read = Sound::read_wav(&path).map(|s| {
                        let level = s.level(LEVEL_POINTS);
                        (s, level)
                    });
                    let _ = std::fs::remove_file(&path);
                    let _ = tx.send(read);
                    ctx.request_repaint();
                });
                self.audio = Audio::Reading(rx);
            }
            Err(message) => self.audio = Audio::Failed(message.clone()),
        }
        true
    }

    /// Called every frame while it is shown. True in the frame the sound has become ready to play.
    pub fn tick(&mut self, ctx: &egui::Context) -> bool {
        if let Audio::Asked(_, since) = &self.audio {
            // The engine cuts a song in seconds. Stuck (a drive gone, a broken file): said, with a way to try again.
            if since.elapsed() > Duration::from_secs(150) {
                self.audio = Audio::Failed("the song took too long to cut".into());
            } else {
                ctx.request_repaint_after(Duration::from_secs(1));
            }
        }
        if let Audio::Reading(rx) = &self.audio {
            match rx.try_recv() {
                Ok(Ok((sound, level))) => {
                    self.level = level;
                    self.audio = Audio::Ready(Player::new(sound));
                    return true;
                }
                Ok(Err(message)) => self.audio = Audio::Failed(message),
                Err(TryRecvError::Disconnected) => self.audio = Audio::Failed("the song could not be read".into()),
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(50)),
            }
        }
        false
    }

    /// The engine was replaced: a sound it was cutting never comes. True when it was waited for (ask again).
    pub fn lost(&mut self) -> bool {
        let waited = matches!(self.audio, Audio::Asked(..));
        if waited {
            self.audio = Audio::None;
        }
        waited
    }

    /// Lets go of the sound (a whole song in memory).
    pub fn clear(&mut self) {
        *self = SongSound::default();
    }

    pub fn player(&mut self) -> Option<&mut Player> {
        match &mut self.audio {
            Audio::Ready(p) => Some(p),
            _ => None,
        }
    }

    pub fn ready(&self) -> bool {
        matches!(self.audio, Audio::Ready(_)) || self.fake_at.is_some()
    }

    /// Asked for and not here yet.
    pub fn coming(&self) -> bool {
        matches!(self.audio, Audio::Asked(..) | Audio::Reading(_)) && self.fake_at.is_none()
    }

    pub fn failed(&self) -> Option<&str> {
        match &self.audio {
            Audio::Failed(why) => Some(why),
            _ => None,
        }
    }

    pub fn playing(&self) -> bool {
        self.fake_at.is_some() || matches!(&self.audio, Audio::Ready(p) if p.playing())
    }

    /// Where the sound is, or where it stopped; none while there is none.
    pub fn now(&self) -> Option<f64> {
        self.fake_at.or(match &self.audio {
            Audio::Ready(p) => Some(p.position()),
            _ => None,
        })
    }

    /// Its length, once it is here.
    pub fn seconds(&self) -> Option<f64> {
        match &self.audio {
            Audio::Ready(p) => Some(p.seconds()),
            _ => None,
        }
    }

    pub fn play(&mut self, t: f64) {
        self.fake_at = None;
        if let Audio::Ready(p) = &mut self.audio
            && let Err(e) = p.play_from(t)
        {
            self.audio = Audio::Failed(e);
        }
    }

    pub fn pause(&mut self) {
        self.fake_at = None;
        if let Some(p) = self.player() {
            p.pause();
        }
    }
}

/// A whole song cut for a song no longer shown (another was chosen, the sheet closed): tens of MB, gone.
pub fn drop_unclaimed(asked: &Path, result: &Result<(PathBuf, f64), String>) {
    if asked.file_name().is_some_and(|n| n.to_string_lossy().contains(WHOLE))
        && let Ok((path, _)) = result
    {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The file asked for is read and deleted; one asked for before, or for another sheet, is not taken.
    #[test]
    fn only_the_sound_waited_for_is_taken() {
        let dir = std::env::temp_dir().join(format!("waveform-sound-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ctx = egui::Context::default();
        let (mine, other) = (dir.join(format!("A{WHOLE}1.wav")), dir.join(format!("B{WHOLE}2.wav")));
        // A second of silence, 16-bit stereo at 8 kHz.
        let mut wav: Vec<u8> = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x02\0\x40\x1f\0\0\0\x7d\0\0\x04\0\x10\0data\0\x7d\0\0".to_vec();
        wav.extend(vec![0u8; 32000]);
        std::fs::write(&mine, &wav).unwrap();
        std::fs::write(&other, &wav).unwrap();
        let mut s = SongSound { audio: Audio::Asked(mine.clone(), Instant::now()), song: Some("A".into()), ..Default::default() };
        assert!(!s.arrived(&other, &Ok((other.clone(), 0.0)), &ctx) && s.coming());
        drop_unclaimed(&other, &Ok((other.clone(), 0.0)));
        assert!(!other.exists(), "nobody waits for it");
        assert!(s.arrived(&mine, &Ok((mine.clone(), 0.0)), &ctx));
        let until = Instant::now() + Duration::from_secs(10);
        while !s.tick(&ctx) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(s.ready() && !s.playing() && s.now() == Some(0.0) && (s.seconds().unwrap() - 1.0).abs() < 1e-9);
        assert_eq!(s.level.len(), LEVEL_POINTS);
        assert!(!mine.exists(), "read into memory: the file goes");
        // A clip that is not a whole song stays where it is.
        let clip = dir.join("clip.wav");
        std::fs::write(&clip, b"x").unwrap();
        drop_unclaimed(&clip, &Ok((clip.clone(), 0.0)));
        assert!(clip.exists());
        s.clear();
        assert!(!s.ready() && s.now().is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_sound_that_cannot_come_says_so() {
        let mut s = SongSound::default();
        s.fetch(None, "A");
        assert_eq!(s.failed(), Some("the engine is not running"));
        let mut s = SongSound { audio: Audio::Asked("x.wav".into(), Instant::now()), ..Default::default() };
        assert!(s.lost() && !s.coming() && !s.lost());
        s.fake_at = Some(12.0);
        assert!(s.playing() && s.now() == Some(12.0));
        s.pause();
        assert!(!s.playing() && s.now().is_none());
    }
}
