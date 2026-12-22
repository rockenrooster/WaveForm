//! Hearing a song's words with their times, and finding where a written line is sung (faster-whisper's transcribe.py: a beam
//! search of 5, words timed, no voice filter, each stretch heard for itself).

use std::io::Write;

use flate2::Compression;
use flate2::write::ZlibEncoder;
use waveform_core::{np, py};

use crate::library::{Sound, Whisper};
use crate::mel::{Mel, RATE, WINDOW, mel};
use crate::tokens::Tokens;

/// A word heard: its text, start and end in seconds.
pub type Heard = (String, f64, f64);

/// Frames of the spectrogram a second.
const FRAMES: f64 = 100.0;
/// Seconds between two of the model's moments, and moments a second.
const MOMENT: f64 = 0.02;
const MOMENTS: f64 = 50.0;

pub struct Listener {
    whisper: Whisper,
    tokens: Tokens,
    suppress: Vec<i32>,
    seconds: f64,
    song: Mel,
}

/// What was heard in a stretch of sound, and how sure the model is.
struct Decoded {
    ids: Vec<usize>,
    /// the mean log probability of a token
    sure: f64,
    no_speech: f64,
}

/// Words that belong together in time (one of the model's own segments).
struct Segment {
    start: f64,
    end: f64,
    ids: Vec<usize>,
    words: Vec<Heard>,
}

/// A word as it was aligned: seconds from the start of the stretch.
struct Aligned {
    text: String,
    ids: Vec<usize>,
    start: f64,
    end: f64,
}

/// How many times smaller the text gets when it is packed: a text that repeats itself packs well.
fn repeats(text: &str) -> f64 {
    let mut z = ZlibEncoder::new(Vec::new(), Compression::new(6));
    let packed = z.write_all(text.as_bytes()).and_then(|()| z.finish()).map_or(1, |b| b.len());
    text.len() as f64 / packed as f64
}

/// numpy's round(x, 2).
fn cents(x: f64) -> f64 {
    (x * 100.0).round_ties_even() / 100.0
}

/// Quotes, brackets and marks join the word they belong to; what was joined is left empty.
fn join_marks(words: &mut [Aligned]) {
    const BEFORE: &str = "\"'“¿([{-";
    const AFTER: &str = "\"'.。,，!！?？:：”)]}、";
    let mut to = words.len().saturating_sub(1);
    for i in (0..words.len().saturating_sub(1)).rev() {
        if words[i].text.starts_with(' ') && BEFORE.contains(py::strip(&words[i].text)) {
            let (text, ids) = (std::mem::take(&mut words[i].text), std::mem::take(&mut words[i].ids));
            words[to].text.insert_str(0, &text);
            words[to].ids.splice(0..0, ids);
        } else {
            to = i;
        }
    }
    let mut to = 0;
    for i in 1..words.len() {
        if !words[to].text.ends_with(' ') && AFTER.contains(words[i].text.as_str()) {
            let (text, ids) = (std::mem::take(&mut words[i].text), std::mem::take(&mut words[i].ids));
            words[to].text += &text;
            words[to].ids.extend(ids);
        } else {
            to = i;
        }
    }
}

/// The end of the last word, or of the last segment when none has words.
fn last_end(segments: &[Segment]) -> Option<f64> {
    segments.iter().rev().find_map(|s| s.words.last()).map(|w| w.2).or(segments.last().map(|s| s.end))
}

impl Listener {
    /// language: "en"; None: the one it hears.
    pub fn new(whisper: Whisper, mut tokens: Tokens, audio: &[f32], language: Option<&str>) -> Result<Listener, String> {
        let bands = 128; // large-v3's
        let language = match language {
            Some(l) => l.to_owned(),
            None => detect(&whisper, &mel(&audio[..audio.len().min(4 * 30 * RATE)], bands))?,
        };
        tokens.listen_for(&language)?;
        let suppress = tokens.suppressed()?;
        Ok(Listener { whisper, tokens, suppress, seconds: audio.len() as f64 / RATE as f64, song: mel(audio, bands) })
    }

    pub fn seconds(&self) -> f64 {
        self.seconds
    }

    fn encode(&self, from: usize, to: usize) -> Result<Sound, String> {
        self.whisper.encode(&self.song.window(from, to), WINDOW)
    }

    /// The tokens in a stretch of sound. A text that repeats itself, or that the model is unsure of, is heard again more loosely.
    fn decode(&self, sound: &Sound) -> Result<Decoded, String> {
        let (mut all, mut varied): (Vec<Decoded>, Vec<usize>) = (Vec::new(), Vec::new());
        for temperature in [0.0, 0.2, 0.4, 0.6, 0.8, 1.0] {
            let h = self.whisper.hear(sound, &self.tokens.start, &self.suppress, temperature)?;
            let n = h.ids.len() as f64;
            let d = Decoded { sure: f64::from(h.score) * n / (n + 1.0), no_speech: f64::from(h.no_speech), ids: h.ids };
            let repeated = repeats(py::strip(&self.tokens.decode(&d.ids))) > 2.4;
            let unsure = d.sure < -1.0;
            if !(repeated || unsure) || (unsure && d.no_speech > 0.6) {
                return Ok(d); // silence is never sure
            }
            if !repeated {
                varied.push(all.len());
            }
            all.push(d);
        }
        // none is good: the surest, of those that do not repeat themselves if there are any
        let from: Vec<usize> = if varied.is_empty() { (0..all.len()).collect() } else { varied };
        let best = from.into_iter().reduce(|a, b| if all[b].sure > all[a].sure { b } else { a }).unwrap();
        Ok(all.swap_remove(best))
    }

    /// The model marks where its segments start and end: the segments, the frame to listen on from, and whether it said there is
    /// nothing after the last.
    fn segments(&self, ids: Vec<usize>, seek: usize, size: usize) -> (Vec<Segment>, usize, bool) {
        let (from, first) = (seek as f64 * 0.01, self.tokens.moments);
        let mark = |t: usize| t >= first;
        let n = ids.len();
        let done = n >= 2 && !mark(ids[n - 2]) && mark(ids[n - 1]);
        let mut cuts: Vec<usize> = (1..n).filter(|&i| mark(ids[i]) && mark(ids[i - 1])).collect();
        let segment = |ids: &[usize], start: f64, end: f64| Segment { start, end, ids: ids.to_vec(), words: Vec::new() };
        if cuts.is_empty() {
            let last = ids.iter().rev().find(|t| mark(**t)).filter(|t| **t != first);
            let seconds = last.map_or(size as f64 * 0.01, |t| (t - first) as f64 * MOMENT);
            return (vec![segment(&ids, from, from + seconds)], seek + size, done);
        }
        if done {
            cuts.push(n);
        }
        let (mut out, mut at) = (Vec::new(), 0);
        let moment = |t: usize| from + (t as f64 - first as f64) * MOMENT;
        for cut in cuts {
            out.push(segment(&ids[at..cut], moment(ids[at]), moment(ids[cut - 1])));
            at = cut;
        }
        let next = if done { size } else { ((ids[at - 1] as i64 - first as i64) * 2).max(0) as usize }; // an unfinished one is heard again
        (out, seek + next, done)
    }

    /// The words of text tokens, each with its time in this stretch of `frames` frames.
    fn align(&self, sound: &Sound, text: &[usize], frames: usize) -> Result<Vec<Aligned>, String> {
        let words = self.tokens.words(&[text, &[self.tokens.end]].concat());
        if text.is_empty() || words.len() <= 1 {
            return Ok(Vec::new());
        }
        let pairs = self.whisper.align(sound, &self.tokens.start, text, frames)?;
        let begins = pairs.iter().enumerate().filter(|(i, p)| *i == 0 || p.0 != pairs[i - 1].0).map(|(_, p)| p.1 as f64 / MOMENTS);
        let begins: Vec<f64> = begins.collect(); // when each token begins
        let (mut out, mut at) = (Vec::new(), 0);
        for (text, ids) in &words[..words.len() - 1] {
            let next = at + ids.len();
            let (Some(&start), Some(&end)) = (begins.get(at), begins.get(next)) else { return Err("the alignment lacks a word".into()) };
            out.push(Aligned { text: text.clone(), ids: ids.clone(), start, end });
            at = next;
        }
        Ok(out)
    }

    /// Times the words of the segments heard from frame `seek` on. spoke: when the last word before them ended.
    fn time_words(&self, segments: &mut [Segment], sound: &Sound, seek: usize, frames: usize, mut spoke: f64) -> Result<(), String> {
        const ENDS: &str = ".。!！?？";
        let text = |s: &Segment| s.ids.iter().copied().filter(|t| *t < self.tokens.end).collect::<Vec<usize>>();
        let mut words = self.align(sound, &segments.iter().flat_map(text).collect::<Vec<_>>(), frames)?;
        let lengths: Vec<f64> = words.iter().map(|w| w.end - w.start).filter(|d| *d != 0.0).collect();
        let usual = if lengths.is_empty() { 0.0 } else { np::median(&lengths) }.min(0.7);
        let most = usual * 2.0;
        if !lengths.is_empty() {
            // a mark at the end of a sentence, and the word after it, are not longer than two usual words
            for i in 1..words.len() {
                if words[i].end - words[i].start > most {
                    if ENDS.contains(words[i].text.as_str()) {
                        words[i].end = words[i].start + most;
                    } else if ENDS.contains(words[i - 1].text.as_str()) {
                        words[i].start = words[i].end - most;
                    }
                }
            }
        }
        join_marks(&mut words);
        let offset = seek as f64 / FRAMES;
        let mut words = words.into_iter().peekable();
        for s in segments {
            let (size, mut taken) = (text(s).len(), 0);
            while taken < size {
                let Some(w) = words.next() else { break };
                taken += w.ids.len();
                if !w.text.is_empty() {
                    s.words.push((w.text, cents(offset + w.start), cents(offset + w.end)));
                }
            }
            let n = s.words.len();
            if n == 0 {
                continue;
            }
            let long = |w: &[Heard], i: usize| w[i].2 - w[i].1 > most;
            // the first and second word after a pause are not longer than two usual words
            if s.words[0].2 - spoke > usual * 4.0 && (long(&s.words, 0) || (n > 1 && s.words[1].2 - s.words[0].1 > most * 2.0)) {
                if n > 1 && long(&s.words, 1) {
                    let between = (s.words[1].2 / 2.0).max(s.words[1].2 - most);
                    (s.words[0].2, s.words[1].1) = (between, between);
                }
                s.words[0].1 = (s.words[0].2 - most).max(0.0);
            }
            // the segment's own start and end, when its first or last word is too long
            if s.start < s.words[0].2 && s.start - 0.5 > s.words[0].1 {
                s.words[0].1 = (s.words[0].2 - usual).min(s.start).max(0.0);
            } else {
                s.start = s.words[0].1;
            }
            let last = &mut s.words[n - 1];
            if s.end > last.1 && s.end + 0.5 < last.2 {
                last.2 = (last.1 + usual).max(s.end);
            } else {
                s.end = last.2;
            }
            spoke = s.end;
        }
        Ok(())
    }

    /// The words it hears, in order. Not told the lyrics: told, it can write them into an instrumental stretch.
    pub fn hear(&self, say: &mut dyn FnMut(f64)) -> Result<Vec<Heard>, String> {
        let end = self.song.frames.saturating_sub(1);
        let (mut out, mut seek, mut spoke) = (Vec::new(), 0, 0.0);
        while seek < end {
            let size = WINDOW.min(end - seek);
            let sound = self.encode(seek, seek + size)?;
            let d = self.decode(&sound)?;
            if d.no_speech > 0.6 && d.sure <= -1.0 {
                seek += size;
                continue;
            }
            let (mut segments, mut next, done) = self.segments(d.ids, seek, size);
            self.time_words(&mut segments, &sound, seek, size, spoke)?;
            if let Some(last) = last_end(&segments) {
                if !done && last > seek as f64 * 0.01 {
                    next = (last * FRAMES).round_ties_even() as usize;
                }
                spoke = last;
            }
            seek = next;
            for s in segments {
                if s.start != s.end && !py::strip(&self.tokens.decode(&s.ids)).is_empty() {
                    say((s.end / self.seconds.max(1e-3)).min(1.0));
                    out.extend(s.words.into_iter().map(|w| (py::strip(&w.0).to_owned(), w.1, w.2)).filter(|w| !w.0.is_empty()));
                }
            }
        }
        Ok(out)
    }

    /// The words of a written line aligned to the sound between t0 and t1 (at most 30 s): each word's start and end, or None when
    /// it cannot say.
    pub fn place(&self, text: &str, t0: f64, t1: f64) -> Result<Option<Vec<(f64, f64)>>, String> {
        let from = (t0 * FRAMES) as i64;
        let (a, b) = (from.max(0), ((t1 * FRAMES) as i64).min(self.song.frames as i64).min(from + WINDOW as i64));
        if b - a < 20 {
            return Ok(None);
        }
        let sound = self.encode(a as usize, b as usize)?;
        let words = self.align(&sound, &self.tokens.encode(&format!(" {text}")), (b - a) as usize)?;
        let at = a as f64 / FRAMES;
        let whole = words.len() == py::split(text).count();
        Ok(whole.then(|| words.iter().map(|w| (at + w.start, at + w.end)).collect()))
    }

    /// The spectrogram, for the parity check.
    pub fn mel(&self) -> &Mel {
        &self.song
    }
}

/// The language sung in the first four stretches of 30 s: the first the model is surer of than not, else the one it named most.
fn detect(whisper: &Whisper, song: &Mel) -> Result<String, String> {
    let mut named: Vec<(String, usize)> = Vec::new();
    for from in (0..song.frames.min(4 * WINDOW)).step_by(WINDOW) {
        let all = whisper.languages(&whisper.encode(&song.window(from, from + WINDOW), WINDOW)?)?;
        let (language, share) = all.into_iter().next().ok_or("the speech model named no language")?;
        if share > 0.5 {
            return Ok(language);
        }
        match named.iter_mut().find(|n| n.0 == language) {
            Some(n) => n.1 += 1,
            None => named.push((language, 1)),
        }
    }
    named.into_iter().reduce(|a, b| if b.1 > a.1 { b } else { a }).map(|n| n.0).ok_or_else(|| "the song is empty".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str) -> Aligned {
        Aligned { text: text.into(), ids: vec![1], start: 0.0, end: 0.0 }
    }

    #[test]
    fn marks_join_the_words_they_belong_to() {
        let mut words = [" \"", "Stay", " with", " me", ",", " (", "oh", ")", "!\""].map(word);
        join_marks(&mut words);
        let texts: Vec<(&str, usize)> = words.iter().map(|w| (w.text.as_str(), w.ids.len())).collect();
        assert_eq!(texts, [("", 0), (" \"Stay", 2), (" with", 1), (" me,", 2), ("", 0), ("", 0), (" (oh)", 3), ("", 0), ("!\"", 1)]);
    }

    #[test]
    fn a_text_that_repeats_itself_is_seen() {
        assert!(repeats(&"la la la la ".repeat(20)) > 2.4 && repeats("Above the clouds, a sea of white") < 1.0);
    }

    #[test]
    fn numbers_round_as_numpys_do() {
        assert_eq!((cents(1.005), cents(2.675), cents(0.125), cents(7.0)), (1.0, 2.68, 0.12, 7.0));
    }
}
