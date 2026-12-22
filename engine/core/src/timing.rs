//! Lyrics timed to the singing, automatically, without the listening itself (waveform-speech's; trait Ear).
//!
//! A song's words come from its own tags (LYRICS in a FLAC, the lyrics atom of an MP4, USLT in an MP3) or from
//! lyrics/<title>.txt. A speech model listens to the song and gives the words it hears with their times; those are matched to
//! the written words in order (a global alignment that allows for words it misheard or missed and for words it heard that are
//! not written), so every written word gets the time it is sung. Words it missed take their time from their neighbours. The
//! result is lyrics/<title>.lrc with word times, the lines in doubt marked; a song whose tag already holds timed lyrics (LRC)
//! needs no listening. Here too: timings set by hand in the app's editor.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use crate::difflib::{Matcher, Op, alike};
use crate::lyrics::{CHECKS, EditorLine, STYLES, editor_lines, read_text_any};
use crate::{config, py};

/// The [re:] line of an LRC timed by listening (else it is the owner's).
pub const AUTO: &str = "WaveForm, timed automatically";
/// How lyrics are timed; an LRC timed under older rules is timed again (2: words in ( ) left out; 3: doubted lines marked).
pub const RULES: u32 = 3;
/// The [re:] line of a timing set in the app's editor: never timed again.
pub const HAND: &str = "WaveForm, timed by hand";

/// A word's start and end, seconds.
pub type Span = (f64, f64);

// A section label, not a sung line: any line in [ ] that starts with one of these words ("[Verse 1: name]"), or the word
// with no more than a number, a repeat or another such word after it, bare, in ( ) or quotes, and a colon ("Chorus x2",
// "(Verse 2)", "Instrumental break", "Intro:"), or one ending in a colon ("Verse 1 (live):").
/// A section label, not a sung line: any line in [ ] that starts with one of these words ("[Verse 1: name]"), or the word with
/// no more than a number, a repeat or another such word after it, bare, in ( ) or quotes, and a colon ("Chorus x2", "(Verse
/// 2)", "Instrumental break", "Intro:"), or one ending in a colon ("Verse 1 (live):"). Until 0.1.0.67 a line that only started
/// with one was taken for a label: "Break the silence" never reached the timing.
static SECTION: LazyLock<Regex> = LazyLock::new(|| {
    const KIND: &str = "(?:intro|verse|pre-?chorus|chorus|hook|bridge|drop|break|breakdown|build|outro|instrumental|interlude|refrain|post-?chorus|solo|end)";
    let after = format!(r"\d+(?:st|nd|rd|th)?\s*x?|x\s*\d+|[ivx]+|one|two|three|four|repeat|reprise|again|part|final|{KIND}");
    Regex::new(&format!(
        r#"(?i)^\s*(?:\[\s*{KIND}\b[^\]]*\]|[("']?\s*{KIND}(?:\s*[-\u{{2013}}\u{{2014}}.\#:]?\s*(?:{after})\b)*\s*[)"']?|{KIND}\b[^:]*:)\s*:?\s*$"#
    ))
    .unwrap()
});
static PARENS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\([^()]*\)").unwrap());
static BEFORE_STOP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+([,.!?;:])").unwrap());
static TIME_IN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d:\d").unwrap());
static LRC_LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\[\d+:\d{1,2}(?:[.:]\d{1,3})?\]").unwrap());
static RULES_IN: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"\[re:{}(?: \((\d+)\))?\]", regex::escape(AUTO))).unwrap());

/// The sung lines of a lyrics text: section labels ("[Chorus]", "Intro:") and empty lines left out, and with skip_parens words
/// in ( ) too: backing vocals and echoes sung over or under the line, which the model can place badly. That is a song's own
/// choice, off unless asked for (the owner: "make the () rule opt in"; user.json "lyrics_no_parens"). ( ) may run over a line's
/// end.
pub fn written_lines(text: &str, skip_parens: bool) -> Vec<String> {
    let text = if skip_parens { PARENS.replace_all(text, " ").replace(['(', ')'], " ") } else { text.to_owned() };
    let mut out = Vec::new();
    for raw in py::lines(&text) {
        let line = py::split(raw).collect::<Vec<_>>().join(" ");
        let line = BEFORE_STOP.replace_all(&line, "$1").into_owned(); // "be (oh) ," -> "be,"
        let bracketed = line.starts_with('[') && line.ends_with(']') && py::split(&line).count() <= 3 && !TIME_IN.is_match(&line);
        if line.chars().any(py::is_word) && !SECTION.is_match(&line) && !bracketed {
            out.push(line);
        }
    }
    out
}

/// A word's letters and digits, small.
fn norm(w: &str) -> String {
    w.to_lowercase().chars().filter(|&c| py::is_word(c) && c != '_').collect()
}

/// Each written word's (start, end) from the heard words, in order; None where nothing heard matches it. A global alignment: a
/// pair scores by how alike the two words are, a written word not heard and a heard word not written cost a little, and heard
/// words before the first and after the last written one are free (an intro the model mistook for words, a repeat at the end).
/// The times, and how many were matched.
pub fn matched(written: &[&str], heard: &[(String, f64, f64)]) -> (Vec<Option<Span>>, usize) {
    const MISS: f64 = -1.0;
    const EXTRA: f64 = -0.45;
    let a: Vec<String> = written.iter().map(|w| norm(w)).collect();
    let b: Vec<String> = heard.iter().map(|h| norm(&h.0)).collect();
    let (n, m) = (a.len(), b.len());
    let long = |s: &str| s.chars().count() > 3;
    let same = |x: &str, y: &str| -> f64 {
        if x == y {
            return if x.is_empty() { 0.0 } else { 2.0 };
        }
        if (!x.is_empty() && !y.is_empty() && x.chars().next() == y.chars().next()) || (long(x) && long(y)) {
            let r = alike(x, y);
            return if r >= 0.6 { 2.0 * r } else { 0.0 }; // sea/see, for/far: sung vowels
        }
        0.0
    };
    #[derive(Clone, Copy, PartialEq)]
    enum Move {
        Pair,
        Missed,
        Extra,
    }
    let at = |i: usize, j: usize| i * (m + 1) + j;
    let mut score = vec![f64::NEG_INFINITY; (n + 1) * (m + 1)];
    let mut moves = vec![Move::Extra; (n + 1) * (m + 1)];
    score[..=m].fill(0.0);
    for i in 1..=n {
        score[at(i, 0)] = score[at(i - 1, 0)] + MISS;
        moves[at(i, 0)] = Move::Missed;
        for j in 1..=m {
            let (mut best, mut how) = (score[at(i - 1, j)] + MISS, Move::Missed);
            let extra = score[at(i, j - 1)] + if i == n { 0.0 } else { EXTRA };
            if extra > best {
                (best, how) = (extra, Move::Extra);
            }
            let s = same(&a[i - 1], &b[j - 1]);
            if s > 0.0 && score[at(i - 1, j - 1)] + s > best {
                (best, how) = (score[at(i - 1, j - 1)] + s, Move::Pair);
            }
            score[at(i, j)] = best;
            moves[at(i, j)] = how;
        }
    }
    let mut out = vec![None; n];
    let (mut i, mut j, mut hits) = (n, m, 0);
    while i > 0 {
        match moves[at(i, j)] {
            Move::Pair => {
                out[i - 1] = Some((heard[j - 1].1, heard[j - 1].2));
                hits += 1;
                (i, j) = (i - 1, j - 1);
            }
            Move::Missed => i -= 1,
            Move::Extra => j -= 1,
        }
    }
    (out, hits)
}

/// Times for the words nothing was heard for: the gap between the heard words either side, shared by length; before the
/// first or after the last heard word, a sung pace of about 0.4 s a word. Starts never go backwards.
pub fn filled(words: &[&str], times: &[Option<Span>], duration: f64) -> Vec<Span> {
    let n = words.len();
    let w: Vec<f64> = words.iter().map(|x| norm(x).chars().count() as f64 + 1.5).collect();
    let mut out: Vec<Span> = times.iter().map(|t| t.unwrap_or((0.0, 0.0))).collect();
    let mut k = 0;
    while k < n {
        if times[k].is_some() {
            k += 1;
            continue;
        }
        let e = (k..n).find(|&e| times[e].is_some()).unwrap_or(n);
        let whole: f64 = w[k..e].iter().sum();
        let span = whole * 0.4 / 4.0; // about 0.4 s for an average word
        let (left, right) = match ((k > 0).then(|| out[k - 1].1), (e < n).then(|| out[e].0)) {
            (None, None) => (0.0, duration.min(span)),
            (None, Some(right)) => ((right - span).max(0.0), right),
            (Some(left), None) => (left, duration.min(left + span)),
            (Some(left), Some(right)) => (left, right),
        };
        let right = right.max(left);
        let mut t = left;
        for q in k..e {
            let d = (right - left) * w[q] / whole;
            out[q] = (t, t + d);
            t += d;
        }
        k = e;
    }
    for q in 1..n {
        if out[q].0 < out[q - 1].0 {
            out[q] = (out[q - 1].0, out[q - 1].0.max(out[q].1));
        }
    }
    out
}

fn check_header(checks: &BTreeMap<usize, String>) -> String {
    format!("[check:{}]", checks.iter().map(|(k, why)| format!("{k} {why}")).collect::<Vec<_>>().join(","))
}

fn stamp(t: f64) -> String {
    let t = t.max(0.0);
    format!("{:02}:{:05.2}", (t / 60.0).floor() as u64, py::modulo(t, 60.0))
}

/// Enhanced LRC: each line's start, each word's start, and the line's end after its last word. checks: the lines whose time
/// is doubted, as a [check:] header the app's editor shows.
pub fn to_lrc(lines: &[String], times: &[Span], title: &str, note: &str, checks: &BTreeMap<usize, String>) -> String {
    let mut out = Vec::new();
    if !title.is_empty() {
        out.push(format!("[ti:{title}]"));
    }
    if !note.is_empty() {
        out.push(format!("[re:{note}]"));
    }
    if !checks.is_empty() {
        out.push(check_header(checks));
    }
    let mut k = 0;
    for line in lines {
        let ws: Vec<&str> = py::split(line).collect();
        let ts = &times[k..k + ws.len()];
        k += ws.len();
        let body = ws.iter().zip(ts).map(|(w, t)| format!("<{}>{w}", stamp(t.0))).collect::<Vec<_>>().join(" ");
        out.push(format!("[{}]{body} <{}>", stamp(ts[0].0), stamp(ts[ts.len() - 1].1)));
    }
    out.join("\n") + "\n"
}

fn key(line: &str) -> String {
    py::split(line).map(norm).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The timing has the lines `new` has, whatever their punctuation and case.
pub fn times_lines(old: &[EditorLine], new: &[String]) -> bool {
    old.iter().map(|l| key(&l.text)).eq(new.iter().map(|t| key(t)))
}

/// A timing by hand carried over to corrected words: a new line that is an old line keeps its time, its word times, its end,
/// its doubt and whether it is left out; one changed a little keeps its start and end (and stays out), not its word times;
/// any other new line has no time yet. Lines keep their order, so times never go back.
pub fn carry_times(old: &[EditorLine], new: &[String]) -> Vec<EditorLine> {
    let a: Vec<String> = old.iter().map(|l| key(&l.text)).collect();
    let b: Vec<String> = new.iter().map(|t| key(t)).collect();
    let mut out: Vec<EditorLine> =
        new.iter().map(|t| EditorLine { t0: None, text: t.clone(), words: Vec::new(), end: None, check: None, out: false }).collect();
    for (op, i1, i2, j1, j2) in Matcher::new(&a, &b, false).opcodes() {
        for k in 0..(i2 - i1).min(j2 - j1) {
            let (o, to) = (&old[i1 + k], &mut out[j1 + k]);
            if op == Op::Equal {
                *to = EditorLine { text: std::mem::take(&mut to.text), ..o.clone() };
            } else if o.t0.is_some() && alike(&a[i1 + k], &b[j1 + k]) >= 0.6 {
                (to.t0, to.end, to.out) = (o.t0, o.end, o.out);
            }
        }
    }
    out
}

/// Whether the words are English, so that the language need not be detected.
pub fn english(text: &str) -> bool {
    const COMMON: [&str; 30] = [
        "the", "and", "i", "you", "to", "a", "me", "my", "in", "is", "it", "of", "on", "be", "we", "your", "im", "so", "no", "all", "this", "that", "what",
        "are", "for", "with", "can", "dont", "now", "its",
    ];
    let ws: Vec<String> = py::split(text).map(norm).collect();
    !ws.is_empty() && ws.iter().filter(|w| COMMON.contains(&w.as_str())).count() as f64 >= 0.08 * ws.len() as f64
}

/// Where line words k..k+n can be: between the last timed word before them and the first one after, at most 30 s, around its
/// own heard words when it has some.
fn window(times: &[Option<Span>], k: usize, n: usize, duration: f64) -> (f64, f64) {
    let left = times[..k].iter().rev().flatten().next().map(|t| t.1);
    let right = times[k + n..].iter().flatten().next().map(|t| t.0);
    let (mut lo, mut hi) = (left.unwrap_or(0.0), right.unwrap_or(duration));
    if hi - lo > 30.0 {
        if let Some(own) = times[k..k + n].iter().flatten().next() {
            lo = lo.max(own.0 - 8.0);
            hi = hi.min(lo + 30.0);
        } else if left.is_some() {
            hi = lo + 30.0;
        } else {
            lo = hi - 30.0;
        }
    }
    (lo, hi)
}

/// What listens: the words it hears in the song, and a written line's words placed in a stretch of the sound.
pub trait Ear {
    /// Seconds of sound.
    fn seconds(&self) -> f64;
    /// The words it hears, (word, start, end), in order; say: how far through the song, 0..1. Not told the lyrics: told, it can write
    /// them into an instrumental stretch, and a wrong word does no harm here (place() fixes the line).
    fn hear(&mut self, say: &mut dyn FnMut(f64)) -> Result<Vec<(String, f64, f64)>, String>;
    /// The words of a written line aligned to the sound between t0 and t1 (at most 30 s), or None when it cannot say.
    fn place(&mut self, text: &str, t0: f64, t1: f64) -> Result<Option<Vec<Span>>, String>;
}

/// The LRC for a song and its written lyrics, and the share of written words the model heard (0..1). The lines it is not
/// sure of are marked in it (doubts()).
pub fn time_lyrics(ear: &mut dyn Ear, text: &str, duration: f64, title: &str, say: &mut dyn FnMut(f64), skip_parens: bool) -> Result<(String, f64), String> {
    let lines = written_lines(text, skip_parens);
    let words: Vec<&str> = lines.iter().flat_map(|l| py::split(l)).collect();
    if words.is_empty() {
        return Ok((String::new(), 0.0));
    }
    let duration = if duration > 0.0 { duration } else { ear.seconds() };
    let (mut times, hits) = matched(&words, &ear.hear(&mut |f| say(0.92 * f))?);
    let heard = times.clone(); // what was heard, before any placing: the doubts are read from it
    let mut placed = vec![false; lines.len()];
    let mut k = 0;
    for (i, line) in lines.iter().enumerate() {
        // a line with words it did not hear, or heard far apart: placed again
        let n = py::split(line).count();
        let own: Vec<Span> = times[k..k + n].iter().flatten().copied().collect();
        if own.len() < n || own[n - 1].1 - own[0].0 > 2.0 * n as f64 + 4.0 {
            if own.len() == n {
                times[k..k + n].fill(None);
            }
            let (mut lo, mut hi) = window(&times, k, n, duration);
            // the timed words either side go with it: they take up the sound before and after the line, so its first word
            // starts where it is sung, not where the stretch of sound starts
            let all = |a: usize, b: usize| times[a..b].iter().all(Option::is_some);
            let before: Vec<usize> = (k.saturating_sub(2)..k).filter(|&q| all(q, k)).collect();
            let mut after: Vec<usize> = (k + n..(k + n + 2).min(words.len())).filter(|&q| all(k + n, q + 1)).collect();
            if let Some(&q) = before.first() {
                lo = lo.min(times[q].unwrap().0);
            }
            match after.last().map(|&q| times[q].unwrap().1).filter(|end| end - lo <= 30.0) {
                Some(end) => hi = hi.max(end),
                None => {
                    after.clear();
                    hi = hi.min(lo + 30.0);
                }
            }
            let around: Vec<&str> = before.iter().map(|&q| words[q]).chain([line.as_str()]).chain(after.iter().map(|&q| words[q])).collect();
            let got = if hi - lo >= 0.25 * n as f64 { ear.place(&around.join(" "), lo, hi)? } else { None };
            if let Some(got) = got {
                for (t, g) in times[k..k + n].iter_mut().zip(&got[before.len()..before.len() + n]) {
                    *t = Some(*g);
                }
                placed[i] = true;
            }
        }
        k += n;
    }
    say(1.0);
    let full = filled(&words, &times, duration);
    let marks = doubts(&lines, &heard, &placed, &full);
    Ok((to_lrc(&lines, &full, title, &format!("{AUTO} ({RULES})"), &marks), hits as f64 / words.len() as f64))
}

/// Line number (from 1) -> "unheard" or "odd" for the lines whose time may be wrong, for the app's timing editor to point at
/// (the art director's starting rule, docs/LYRIC_TIMING_PLAN.md 10.4). Not tuned against lines known right or wrong: no song
/// has exact timed lyrics yet. heard: each word's times as the model heard them; placed: the line was aligned to the sound
/// again; full: the final times.
pub fn doubts(lines: &[String], heard: &[Option<Span>], placed: &[bool], full: &[Span]) -> BTreeMap<usize, String> {
    let mut out = BTreeMap::new();
    let mut k = 0;
    let mut before: Option<f64> = None;
    for (i, line) in lines.iter().enumerate() {
        let n = py::split(line).count();
        let h = heard[k..k + n].iter().flatten().count();
        let (s, e, words) = (full[k].0, full[k + n - 1].1, n as f64);
        if (h as f64) < 0.5 * words || !(heard[k].is_some() || placed[i]) {
            out.insert(i + 1, "unheard".to_owned());
        } else if (n >= 3 && e - s < 0.15 * words) || e - s > 2.0 * words + 4.0 || before.is_some_and(|b| s - b < 0.3) {
            out.insert(i + 1, "odd".to_owned()); // too fast, too slow, or right on the line before
        }
        before = Some(s);
        k += n;
    }
    out
}

/// An LRC timed by listening (else the owner's own, never touched).
pub fn is_auto(lrc: &str) -> bool {
    lrc.contains(&format!("[re:{AUTO}"))
}

/// A timing set by hand in the app's editor.
pub fn is_hand(lrc: &str) -> bool {
    lrc.contains(&format!("[re:{HAND}"))
}

/// The rules an automatic timing was made under (None: not automatic).
pub fn rules_of(lrc: &str) -> Option<u32> {
    RULES_IN.captures(lrc).map(|c| c.get(1).and_then(|n| n.as_str().parse().ok()).unwrap_or(1))
}

/// Timed automatically under rules older than RULES: timed again when its song is made.
pub fn stale(lrc: &str) -> bool {
    rules_of(lrc).is_some_and(|r| r < RULES)
}

/// The LRC of a timing set by hand (the app's editor): every line in song order. A line without a time is kept as
/// [--:--.--] (not in the video); word times and the end only when every word has one. A line left out keeps its time and is
/// listed in an [out:] header. Times never go back (two lines may start together).
pub fn hand_lrc(title: &str, lines: &Value) -> Result<String, String> {
    let lines = lines.as_array().filter(|l| !l.is_empty()).ok_or("\"timing\" needs \"lines\": a list of {\"t0\", \"text\", ...}")?;
    let (mut body, mut checks, mut outs) = (Vec::new(), BTreeMap::new(), Vec::new());
    let mut before: Option<f64> = None;
    for (k, l) in lines.iter().enumerate().map(|(k, l)| (k + 1, l)) {
        let l = l.as_object().ok_or_else(|| format!("timing line {k} is not an object"))?;
        let said = l.get("text").filter(|t| !t.is_null()).map(py::show).unwrap_or_default();
        let ws: Vec<&str> = py::split(&said).collect();
        let text = ws.join(" ");
        if text.is_empty() {
            return Err(format!("timing line {k} has no words"));
        }
        if let Some(why) = l.get("check").and_then(Value::as_str).filter(|w| CHECKS.contains(w)) {
            checks.insert(k, why.to_owned());
        }
        if l.get("out") == Some(&Value::Bool(true)) {
            outs.push(k.to_string());
        }
        let number =
            |v: &Value| v.as_f64().or_else(|| v.as_str().and_then(py::to_float)).ok_or_else(|| format!("timing line {k}: {} is not a time", py::repr(v)));
        let Some(t0) = l.get("t0").filter(|t| !t.is_null()) else {
            body.push(format!("[--:--.--]{text}"));
            continue;
        };
        let t0 = number(t0)?.max(0.0);
        if before.is_some_and(|b| py::round_to(t0, 2) < py::round_to(b, 2)) {
            return Err(format!("timing line {k} ({}) starts before the line before it", text.chars().take(40).collect::<String>()));
        }
        before = Some(t0);
        let wt = l.get("words").and_then(Value::as_array).into_iter().flatten().map(number).collect::<Result<Vec<f64>, _>>()?;
        if wt.len() == ws.len() {
            let sung = ws.iter().zip(&wt).map(|(w, t)| format!("<{}>{w}", stamp(*t))).collect::<Vec<_>>().join(" ");
            let end = l.get("end").filter(|e| !e.is_null()).map(number).transpose()?.map(|e| format!(" <{}>", stamp(e))).unwrap_or_default();
            body.push(format!("[{}]{sung}{end}", stamp(t0)));
        } else {
            body.push(format!("[{}]{text}", stamp(t0)));
        }
    }
    let mut out = vec![format!("[ti:{title}]"), format!("[re:{HAND}]")];
    if !checks.is_empty() {
        out.push(check_header(&checks));
    }
    if !outs.is_empty() {
        out.push(format!("[out:{}]", outs.join(",")));
    }
    out.extend(body);
    Ok(out.join("\n") + "\n")
}

/// Lyrics given in the app, not timed: lyrics/<title>.txt. They win over the song's own tags.
pub fn text_path(root: &Path, title: &str) -> PathBuf {
    root.join("lyrics").join(format!("{title}.txt"))
}

/// A song's written lyrics and where they are from: (text, "app") from lyrics/<title>.txt, (text, "song") from its tags (tag:
/// what reads them).
pub fn written(root: &Path, title: &str, tag: impl FnOnce() -> Option<String>) -> Option<(String, &'static str)> {
    let given = read_text_any(&text_path(root, title)).ok().filter(|t| !py::strip(t).is_empty());
    given.map(|t| (t, "app")).or_else(|| tag().filter(|t| !py::strip(t).is_empty()).map(|t| (t, "song")))
}

/// Timed lyrics (LRC): two lines or more that start with a time.
pub fn is_lrc(text: &str) -> bool {
    py::lines(text).into_iter().filter(|l| LRC_LINE.is_match(l)).count() >= 2
}

fn listed(cfg: &Value, key: &str, title: &str) -> bool {
    cfg[key].as_array().is_some_and(|a| a.iter().any(|t| t == title))
}

/// A song's lyrics style: its own (user.json "lyrics_styles"), else Settings' for every song.
pub fn style_for(cfg: &Value, title: &str) -> String {
    let own = cfg["lyrics_styles"][title].as_str().filter(|s| STYLES.contains(s));
    own.or(cfg["look"]["lyrics_style"].as_str()).unwrap_or("highlight").to_owned()
}

/// The song's words in ( ) are left out (its Lyrics editor).
pub fn skip_parens(cfg: &Value, title: &str) -> bool {
    listed(cfg, "lyrics_no_parens", title)
}

/// Lyrics show in this song's video, when it has them: on in Settings and not turned off for the song.
pub fn wanted(cfg: &Value, title: &str) -> bool {
    cfg["look"]["lyrics"].as_bool().unwrap_or(true) && !listed(cfg, "lyrics_off", title)
}

/// Writes `text` unless the file changed since it was read as `seen` (None: it was not there). Timing by listening takes
/// minutes, and the app's editor may save a timing by hand meanwhile: that is never written over. True when written.
pub fn write_if_unchanged(path: &Path, text: &str, seen: Option<&str>) -> Result<bool, String> {
    let now = if path.is_file() {
        match read_text_any(path) {
            Ok(t) => Some(t),
            Err(_) => return Ok(false), // cannot be read: not written over blind
        }
    } else {
        None
    };
    if now.as_deref() != seen {
        return Ok(false);
    }
    config::write_atomic(path, text.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(true)
}

/// The LRC times the lines of the song's written words. An automatic timing that does not (made before 0.1.0.67, when a line
/// such as "Break the silence" was taken for a section label) is timed again.
pub fn times_written(lrc: &str, text: Option<&str>, skip: bool) -> bool {
    text.is_none_or(|t| is_lrc(t) || times_lines(&editor_lines(lrc), &written_lines(t, skip)))
}

/// The matching checked, no model needed (`dev timing-selfcheck`, and a test).
pub fn selfcheck() -> Result<&'static str, String> {
    use crate::lyrics::parse_lrc;
    let check = |ok: bool, what: &str| if ok { Ok(()) } else { Err(format!("timing: {what}")) };
    let near = |a: f64, b: f64| (a - b).abs() < 0.01;
    let text = "\"Intro\"\n[Chorus]\nAbove the clouds, a sea of white (white)\n(Oh-oh, oh-oh)\n\nUp here (up here), I\u{2019}m safe as I can be\nUnstoppable (Unstop-\npable)\n";
    check(written_lines(text, false)[0] == "Above the clouds, a sea of white (white)", "( ) kept unless asked")?;
    let lines = written_lines(text, true);
    check(lines == ["Above the clouds, a sea of white", "Up here, I\u{2019}m safe as I can be", "Unstoppable"], &format!("{lines:?}"))?;
    // Labels go; a sung line that only starts with a label's word stays (before 0.1.0.67 it went too)
    let labels = "[Verse 1: Name]\nChorus x2\n(Verse 2)\nInstrumental break\nIntro - Instrumental\nPre-Chorus 2:\nVerse 1 (live):\n[Drop]\nBridge\n";
    let sung = ["Break the silence", "Drop it low", "End of the road", "(Break it down)", "Hook, line and sinker", "Drop!"];
    let got = written_lines(&format!("{labels}{}", sung.join("\n")), false);
    check(got == sung, &format!("{got:?}"))?;
    let line = |t0: Option<f64>, text: &str| EditorLine { t0, text: text.into(), words: Vec::new(), end: None, check: None, out: false };
    check(times_lines(&[line(None, "Hit my chest!")], &["hit my chest".into()]) && !times_lines(&[line(None, "a")], &["a".into(), "b".into()]), "times_lines")?;
    check(stale(&format!("[re:{AUTO}]\n")) && !stale(&format!("[re:{AUTO} ({RULES})]\n")) && !stale("[00:01.00]own\n"), "stale")?;
    check(is_auto(&format!("[re:{AUTO} ({RULES})]")) && !is_auto("[re:my editor]"), "is_auto")?;
    let words: Vec<&str> = lines.iter().flat_map(|l| py::split(l)).collect();
    // heard: a made-up word in the intro, "sea" misheard as "see", "of white" missed, an extra "oh", "I'm" as "Im"
    let heard: Vec<(String, f64, f64)> = [
        ("Thanks", 1.0, 1.4),
        ("above", 10.0, 10.4),
        ("the", 10.4, 10.5),
        ("clouds", 10.5, 11.0),
        ("a", 11.0, 11.1),
        ("see", 11.1, 11.5),
        ("oh", 13.0, 13.2),
        ("up", 15.0, 15.3),
        ("here", 15.3, 15.8),
        ("Im", 16.0, 16.2),
        ("safe", 16.2, 16.6),
        ("as", 16.6, 16.7),
        ("I", 16.7, 16.8),
        ("can", 16.8, 17.0),
        ("be", 17.0, 17.5),
        ("unstoppable", 20.0, 21.0),
        ("unstoppable", 22.0, 23.0),
    ]
    .map(|(w, a, b)| (w.to_owned(), a, b))
    .to_vec();
    let (times, hits) = matched(&words, &heard);
    check(hits == 14, &format!("{hits} matched, not 14"))?;
    check(times[0] == Some((10.0, 10.4)) && times[4] == Some((11.1, 11.5)) && times[5].is_none(), "the first line's words")?;
    check(times[9] == Some((16.0, 16.2)) && times[times.len() - 1] == Some((20.0, 21.0)), "the others'")?;
    let full = filled(&words, &times, 30.0);
    check(11.5 <= full[5].0 && full[5].0 < full[6].0 && full[6].0 < full[6].1 && full[6].1 <= 15.0, "\"of white\" between \"sea\" and \"Up\"")?;
    check(full.is_sorted_by(|a, b| a.0 <= b.0), "starts in order")?;
    let parsed = parse_lrc(&to_lrc(&lines, &full, "Song", "test", &BTreeMap::new()), Some(30.0));
    check(parsed.iter().map(|p| &p.text).eq(&lines) && parsed.iter().all(|p| p.timed_words), "the LRC reads back")?;
    check(near(parsed[0].t0, 10.0) && near(parsed[1].words[3], 16.2) && parsed[0].t1 <= parsed[1].t0, "with its times")?;
    // doubts: lines 1 to 3 heard, then a line nothing was heard of and that was not placed again
    let with = |a: &[String], b: &str| a.iter().cloned().chain([b.to_owned()]).collect::<Vec<_>>();
    let marks = doubts(
        &with(&lines, "never heard here"),
        &times.iter().copied().chain([None; 3]).collect::<Vec<_>>(),
        &[false; 4],
        &full.iter().copied().chain([(25.0, 25.3), (25.3, 25.6), (25.6, 26.0)]).collect::<Vec<_>>(),
    );
    check(marks == BTreeMap::from([(4, "unheard".into())]), &format!("{marks:?}"))?;
    let fast = doubts(&["a b c d".into()], &[Some((1.0, 1.1)); 4], &[false], &[(1.0, 1.05), (1.05, 1.1), (1.1, 1.15), (1.15, 1.2)]);
    check(fast == BTreeMap::from([(1, "odd".into())]), "a line sung too fast")?;
    let lrc = to_lrc(&lines, &full, "Song", &format!("{AUTO} ({RULES})"), &BTreeMap::from([(2, "odd".into())]));
    let marked: Vec<Option<String>> = editor_lines(&lrc).into_iter().map(|l| l.check).collect();
    check(marked == [None, Some("odd".into()), None] && rules_of(&lrc) == Some(RULES) && !stale(&lrc), "doubts read back")?;
    check(rules_of(&format!("[re:{AUTO} (2)]")) == Some(2) && rules_of(&format!("[re:{AUTO}]")) == Some(1) && rules_of("[re:x]").is_none(), "rules_of")?;
    // a timing set by hand: kept lines without a time, its doubts, word times only when every word has one
    let hand = hand_lrc(
        "Song",
        &serde_json::json!([{"t0": 10.0, "text": "One two", "words": [10.0, 10.4], "end": 11.0}, {"t0": null, "text": "Not yet"},
                            {"t0": 12.5, "text": "Three four", "words": [12.5], "check": "moved"}]),
    )?;
    check(is_hand(&hand) && !is_auto(&hand) && !stale(&hand), &hand)?;
    check(hand.contains("[00:10.00]<00:10.00>One <00:10.40>two <00:11.00>") && hand.contains("[--:--.--]Not yet"), &hand)?;
    check(hand.contains("[00:12.50]Three four") && hand.contains("[check:3 moved]"), &hand)?;
    let ed = editor_lines(&hand);
    check(ed.iter().map(|l| l.t0).eq([Some(10.0), None, Some(12.5)]) && ed[2].check.as_deref() == Some("moved") && ed[0].end == Some(11.0), "read back")?;
    check(parse_lrc(&hand, None).iter().map(|p| p.text.as_str()).eq(["One two", "Three four"]), "the video's lines")?;
    for bad in [serde_json::json!([{"t0": 5.0, "text": "a"}, {"t0": 4.9, "text": "b"}]), serde_json::json!([{"t0": 1.0, "text": " "}]), serde_json::json!([])] {
        check(hand_lrc("Song", &bad).is_err(), &format!("accepted {bad}"))?;
    }
    Ok("timing OK")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_self_check() {
        assert_eq!(selfcheck(), Ok("timing OK"));
    }

    /// The Python engine's own answers on made-up lyrics (fixtures/timing.json).
    #[test]
    fn pythons_answers() {
        let f: Value = serde_json::from_str(include_str!("../../fixtures/timing.json")).unwrap();
        let strings = |v: &Value| -> Vec<String> { serde_json::from_value(v.clone()).unwrap() };
        for c in f["written"].as_array().unwrap() {
            assert_eq!(written_lines(c[0].as_str().unwrap(), c[1].as_bool().unwrap()), strings(&c[2]), "{}", c[0]);
        }
        for c in f["match"].as_array().unwrap() {
            let words = strings(&c["words"]);
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            let heard: Vec<(String, f64, f64)> = serde_json::from_value(c["heard"].clone()).unwrap();
            let (times, hits) = matched(&words, &heard);
            assert_eq!(serde_json::json!([times, hits]), c["times"]);
            assert_eq!(serde_json::json!(filled(&words, &times, c["duration"].as_f64().unwrap())), c["filled"]);
        }
        for c in f["carry"].as_array().unwrap() {
            let got: Vec<Value> = carry_times(&editor_lines(c[0].as_str().unwrap()), &strings(&c[1])).iter().map(EditorLine::json).collect();
            assert_eq!(Value::Array(got), c[2]);
        }
        for c in f["time"].as_array().unwrap() {
            struct Fake(Value, usize);
            impl Ear for Fake {
                fn seconds(&self) -> f64 {
                    self.0["seconds"].as_f64().unwrap()
                }
                fn hear(&mut self, _: &mut dyn FnMut(f64)) -> Result<Vec<(String, f64, f64)>, String> {
                    Ok(serde_json::from_value(self.0["heard"].clone()).unwrap())
                }
                fn place(&mut self, text: &str, t0: f64, t1: f64) -> Result<Option<Vec<Span>>, String> {
                    let ask = &self.0["asked"][self.1];
                    self.1 += 1;
                    assert_eq!(serde_json::json!([text, t0, t1]), ask[0]);
                    Ok(serde_json::from_value(ask[1].clone()).unwrap())
                }
            }
            let mut ear = Fake(c.clone(), 0);
            let (lrc, share) = time_lyrics(&mut ear, c["text"].as_str().unwrap(), 0.0, "Song", &mut |_| (), false).unwrap();
            assert_eq!((lrc.as_str(), share), (c["lrc"].as_str().unwrap(), c["share"].as_f64().unwrap()));
        }
    }
}
