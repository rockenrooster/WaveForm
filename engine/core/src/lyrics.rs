//! A song's lyrics as files: LRC text to timed lines, for the video (parse_lrc) and for the app's timing editor (editor_lines).
//! They come from lyrics/<song title>.lrc (the app writes it; any LRC editor can too):
//!
//! ```text
//! [00:12.40]Take me to your light            a line starts at 12.4 s
//! [00:16.90]<00:16.90>Every <00:17.30>signal <00:18.20>   word times (enhanced LRC), and when the line has been sung
//! [00:21.00]                                  an empty line: a pause (the line before ends here)
//! [offset:+250]                               every time 250 ms earlier ("+" shows lyrics sooner)
//! ```
//!
//! Word times read as other programs write them too (words): a time after each word, one on each syllable, [00:17.30] in the
//! line, a first word without its own. A line ends where the next one starts, or when it has been sung and held a moment,
//! whichever is first: in a long instrumental stretch the screen is clear. Without word times the words are spread over the
//! time the line is sung, in proportion to their length. What the styles look like: waveform-gpu's lyrics.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::py;

pub const STYLES: [&str; 4] = ["karaoke", "highlight", "rise", "cinema"];
/// A gap longer than this between lines clears the screen ...
pub const GAP_CLEAR: f64 = 4.0;
/// Why a line's time is doubted: not heard clearly, timing looks odd, pushed later.
pub const CHECKS: [&str; 3] = ["unheard", "odd", "moved"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lyric {
    pub t0: f64,
    pub t1: f64,
    pub text: String,
    /// start of each word, seconds
    pub words: Vec<f64>,
    /// the file gave them (else estimated)
    pub timed_words: bool,
    /// when it has been sung, when the file says
    pub end: Option<f64>,
}

/// A time at the start of `s`, between one of `open` and one of `close`: minutes, ":", one or two digits, and a fraction
/// of up to three after "." or ":". (seconds, bytes it takes)
fn stamp(s: &str, open: &[u8], close: &[u8]) -> Option<(f64, usize)> {
    let b = s.as_bytes();
    let digits = |from: usize, most: usize| b[from..].iter().take(most).take_while(|c| c.is_ascii_digit()).count();
    if !open.contains(b.first()?) {
        return None;
    }
    let minutes = digits(1, usize::MAX);
    let mut at = 1 + minutes;
    if minutes == 0 || b.get(at) != Some(&b':') {
        return None;
    }
    let from = at + 1;
    let seconds = digits(from, 2);
    if seconds == 0 {
        return None;
    }
    at = from + seconds;
    if matches!(b.get(at), Some(b'.' | b':')) {
        let fraction = digits(at + 1, 3);
        if fraction == 0 {
            return None;
        }
        at += 1 + fraction;
    }
    if !close.contains(b.get(at)?) {
        return None;
    }
    let whole: f64 = s[1..1 + minutes].parse().ok()?;
    let rest: f64 = s[from..at].replace(':', ".").parse().ok()?;
    Some((whole * 60.0 + rest, at + 1))
}

/// _TAG: [mm:ss.xx]
fn tag(s: &str) -> Option<(f64, usize)> {
    stamp(s, b"[", b"]")
}

/// _META: [name:value], alone on its line.
fn meta(line: &str) -> Option<(&str, &str)> {
    let inner = line.strip_prefix('[')?.strip_suffix(']')?;
    let (name, value) = inner.split_once(':')?;
    (!name.is_empty() && name.bytes().all(|c| c.is_ascii_alphabetic() || c == b'#')).then_some((name, value))
}

/// _STAMP.split(token): the text between its times, and the times.
fn split_stamps(token: &str) -> (Vec<String>, Vec<f64>) {
    let (mut bits, mut times, mut now) = (Vec::new(), Vec::new(), String::new());
    let mut at = 0;
    while at < token.len() {
        if let Some((t, n)) = stamp(&token[at..], b"<[", b">]") {
            bits.push(std::mem::take(&mut now));
            times.push(t);
            at += n;
        } else {
            let c = token[at..].chars().next().unwrap();
            now.push(c);
            at += c.len_utf8();
        }
    }
    bits.push(now);
    (bits, times)
}

/// A line's text (after its time t) and, when the file times every word (enhanced LRC), each word's start and when the line has
/// been sung; else none. A time in the text times what follows it: a word, or a syllable within one (the word keeps its first);
/// a time with no word after it, when the line has been sung. So the usual `<00:16.90>Every <00:17.30>signal <00:18.20>` reads,
/// and so do a time after each word (`Every<00:17.30> signal<00:18.20>`), syllables (`<00:16.90>Ev<00:17.05>ery`), `[00:17.30]`
/// in the line and a first word without its own (it starts with the line). Times that go backwards are not used: the words are
/// spread instead.
fn words(rest: &str, t: f64) -> (String, Vec<f64>, Option<f64>) {
    let (mut words, mut starts, mut pending): (Vec<String>, Vec<Option<f64>>, Option<f64>) = Default::default();
    let mut stamped = false;
    for token in py::split(rest) {
        let (bits, times) = split_stamps(token);
        stamped |= !times.is_empty();
        let word = bits.concat();
        if word.is_empty() {
            pending = times.last().copied(); // times alone, between words or after the last
            continue;
        }
        let lead = times.iter().enumerate().filter(|(j, _)| bits[..=*j].iter().all(String::is_empty)).map(|t| *t.1).next_back(); // before its first letter
        let tail = times.iter().enumerate().filter(|(j, _)| bits[j + 1..].iter().all(String::is_empty)).map(|t| *t.1).next_back(); // after its last: the next word's
        starts.push(lead.or(pending));
        words.push(word);
        pending = tail;
    }
    let text = words.join(" ");
    if words.is_empty() || !stamped {
        return (text, Vec::new(), None);
    }
    starts[0] = starts[0].or(Some(t));
    match starts.into_iter().collect::<Option<Vec<f64>>>() {
        Some(starts) if starts.is_sorted() => {
            let end = pending.filter(|p| *p >= starts[starts.len() - 1]);
            (text, starts, end)
        }
        _ => (text, Vec::new(), None),
    }
}

/// The lines of the text without a byte-order mark, stripped, each with the header lines' offset taken out as it goes.
fn body(src: &str, mut line: impl FnMut(&str)) -> f64 {
    let mut offset = 0.0;
    for raw in py::lines(&src.replace('\u{feff}', "")) {
        let l = py::strip(raw);
        match meta(l) {
            Some((name, value)) if tag(l).is_none() => {
                if name.eq_ignore_ascii_case("offset") {
                    offset = py::to_float(value).map_or(offset, |v| v / 1000.0);
                }
            }
            _ => line(l),
        }
    }
    offset
}

/// The times at the start of a line, and where its text begins.
fn tags(line: &str, mut at: usize) -> (Vec<f64>, usize) {
    let mut out = Vec::new();
    while let Some((t, n)) = tag(&line[at..]) {
        out.push(t);
        at += n;
    }
    (out, at)
}

/// The lines of an LRC text, sorted, with their ends and word times.
pub fn parse_lrc(src: &str, duration: Option<f64>) -> Vec<Lyric> {
    type Start = (f64, String, Vec<f64>, Option<f64>);
    let mut starts: Vec<Start> = Vec::new();
    let offset = body(src, |line| {
        let (tags, at) = tags(line, 0);
        let Some(&first) = tags.first() else { return };
        let (text, timed, end) = words(&line[at..], first);
        for &t in &tags {
            starts.push(if tags.len() == 1 { (t, text.clone(), timed.clone(), end) } else { (t, text.clone(), Vec::new(), None) });
        }
    });
    if !outs_of(src).is_empty() {
        // lines left out in the app's timing editor: not shown
        let gone: Vec<(f64, String)> = editor_lines(src).into_iter().filter(|l| l.out).filter_map(|l| Some((l.t0?, l.text))).collect();
        starts.retain(|s| !gone.contains(&(py::round_to(s.0 - offset, 3), py::split(&s.1).collect::<Vec<_>>().join(" "))));
    }
    starts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    for (k, (t, text, timed, end)) in starts.iter().enumerate() {
        if text.is_empty() {
            continue; // a pause: only ends the line before
        }
        let t = *t;
        let next = starts.get(k + 1).map_or(duration.filter(|d| *d != 0.0).unwrap_or(t + 8.0), |s| s.0);
        let (sung, hold) = match end {
            Some(end) if *end > t => (end - t, (end + 1.5).max(t + 2.5)), // the file says when it has been sung
            _ => {
                let sung = (0.42 * py::split(text).count() as f64 + 0.6).max(1.6); // how long a line of n words takes to sing, about
                (sung, t + (sung * 1.5).max(2.5))
            }
        };
        let t1 = if next - t > GAP_CLEAR + sung { next.min(hold) } else { next };
        let mut l = Lyric { t0: t - offset, t1: t1 - offset, text: text.clone(), end: end.map(|e| e - offset), ..Default::default() };
        if timed.is_empty() {
            l.words = estimate(text, l.t0, l.t1.min(l.t0 + sung * 1.1));
        } else {
            l.words = timed.iter().map(|w| w - offset).collect();
            l.timed_words = true;
        }
        out.push(l);
    }
    out
}

/// Word starts spread over [t0, t1) by length: a long word takes longer to sing.
fn estimate(text: &str, t0: f64, t1: f64) -> Vec<f64> {
    let weights: Vec<f64> = py::split(text).map(|w| w.chars().filter(|&c| py::is_word(c)).count() as f64 + 1.5).collect();
    let total = weights.iter().sum::<f64>();
    let mut t = t0;
    weights
        .iter()
        .map(|w| {
            let at = t;
            t += (t1 - t0) * w / total;
            at
        })
        .collect()
}

/// The value of each [name:...] header, whatever its case.
fn headers<'a>(src: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> {
    py::lines(src).into_iter().filter_map(move |raw| {
        let inner = py::strip(raw).strip_prefix('[')?.strip_suffix(']')?;
        let (n, value) = inner.split_once(':')?;
        n.eq_ignore_ascii_case(name).then_some(value)
    })
}

/// Digits and nothing else, as a number.
fn number(s: &str) -> Option<usize> {
    s.bytes().all(|c| c.is_ascii_digit()).then(|| s.parse().ok()).flatten()
}

/// The lines an LRC's timing doubts, from its [check:3 unheard,7 moved] header: line number (from 1) -> reason.
pub fn checks_of(src: &str) -> BTreeMap<usize, String> {
    let mut out = BTreeMap::new();
    for part in headers(src, "check").flat_map(|v| v.split(',')) {
        let (k, why) = py::strip(part).split_once(' ').unwrap_or((py::strip(part), ""));
        if let (Some(k), true) = (number(k), CHECKS.contains(&py::strip(why))) {
            out.insert(k, py::strip(why).to_owned());
        }
    }
    out
}

/// The lines left out of the video (the app's timing editor: Leave out), from an [out:3,7] header: line numbers from 1,
/// as editor_lines counts them. They keep their time.
pub fn outs_of(src: &str) -> BTreeSet<usize> {
    headers(src, "out").flat_map(|v| v.split(',')).filter_map(|p| number(py::strip(p))).collect()
}

/// A line of an LRC as the app's timing editor shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct EditorLine {
    /// seconds; None: a line kept without a time, written [--:--.--]
    pub t0: Option<f64>,
    pub text: String,
    /// word starts, only when the file times every word
    pub words: Vec<f64>,
    pub end: Option<f64>,
    /// why its time is doubted
    pub check: Option<String>,
    /// left out of the video
    pub out: bool,
}

impl EditorLine {
    pub fn json(&self) -> Value {
        json!({"t0": self.t0, "text": self.text, "words": self.words, "end": self.end, "check": self.check, "out": self.out})
    }
}

/// [--:--] or [--:--.--] at the start of a line.
fn untimed(line: &str) -> usize {
    ["[--:--]", "[--:--.--]"].into_iter().find(|t| line.starts_with(t)).map_or(0, str::len)
}

/// Every line of an LRC for the app's timing editor, in song order. parse_lrc gives the same timed lines to the video,
/// less the ones left out.
pub fn editor_lines(src: &str) -> Vec<EditorLine> {
    type Read = (Vec<Option<f64>>, String, Vec<f64>, Option<f64>);
    let mut read: Vec<Read> = Vec::new();
    let offset = body(src, |line| {
        let from = untimed(line);
        let (tags, at) = tags(line, from);
        let tags: Vec<Option<f64>> = if tags.is_empty() && from > 0 { vec![None] } else { tags.into_iter().map(Some).collect() };
        let Some(first) = tags.first() else { return };
        let (text, timed, end) = words(&line[at..], first.unwrap_or(0.0));
        if !text.is_empty() {
            let alone = tags.len() == 1;
            read.push((tags, text, if alone { timed } else { Vec::new() }, end.filter(|_| alone)));
        }
    });
    let near = |t: f64| py::round_to(t - offset, 3);
    let mut out: Vec<EditorLine> = Vec::new();
    for (tags, text, timed, end) in read {
        for t in tags {
            out.push(EditorLine {
                t0: t.map(near),
                text: text.clone(),
                words: if t.is_some() { timed.iter().map(|&w| near(w)).collect() } else { Vec::new() },
                end: end.filter(|_| t.is_some()).map(near),
                check: None,
                out: false,
            });
        }
    }
    if out.iter().all(|l| l.t0.is_some()) {
        out.sort_by(|a, b| a.t0.unwrap().total_cmp(&b.t0.unwrap())); // a line said twice goes in twice, in order
    }
    for (k, why) in checks_of(src) {
        if let Some(l) = k.checked_sub(1).and_then(|k| out.get_mut(k)) {
            l.check = Some(why);
        }
    }
    for k in outs_of(src) {
        if let Some(l) = k.checked_sub(1).and_then(|k| out.get_mut(k)) {
            l.out = true;
        }
    }
    out
}

pub fn path_for(root: &Path, title: &str) -> PathBuf {
    root.join("lyrics").join(format!("{title}.lrc"))
}

/// A text file from another program (an LRC from a lyrics editor): UTF-8 with or without its mark, UTF-16 with its mark
/// (Notepad's "Unicode"), else Windows' code page for Western languages ("ANSI").
pub fn decode_any(b: &[u8]) -> String {
    if let [a @ (0xFF | 0xFE), c, rest @ ..] = b
        && *a ^ *c == 1
    {
        let unit = if *a == 0xFF { u16::from_le_bytes } else { u16::from_be_bytes };
        let units: Vec<u16> = rest.chunks_exact(2).map(|p| unit([p[0], p[1]])).collect();
        let odd = if rest.len() % 2 == 1 { "\u{fffd}" } else { "" };
        return String::from_utf16_lossy(&units) + odd;
    }
    if let Ok(s) = std::str::from_utf8(b) {
        return s.strip_prefix('\u{feff}').unwrap_or(s).to_owned();
    }
    const HIGH: [char; 32] = [
        '\u{20ac}', '\u{fffd}', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}', '\u{2021}', '\u{2c6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}',
        '\u{fffd}', '\u{17d}', '\u{fffd}', '\u{fffd}', '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}', '\u{2022}', '\u{2013}', '\u{2014}', '\u{2dc}',
        '\u{2122}', '\u{161}', '\u{203a}', '\u{153}', '\u{fffd}', '\u{17e}', '\u{178}',
    ];
    b.iter().map(|&c| if (0x80..0xA0).contains(&c) { HIGH[c as usize - 0x80] } else { c as char }).collect()
}

pub fn read_text_any(path: &Path) -> std::io::Result<String> {
    Ok(decode_any(&std::fs::read(path)?))
}

/// The song's lines; none when it has no lyrics.
pub fn load(root: &Path, title: &str, duration: Option<f64>) -> Vec<Lyric> {
    read_text_any(&path_for(root, title)).map_or(Vec::new(), |s| parse_lrc(&s, duration))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: &[f64], b: &[f64]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.005)
    }

    fn t0s(ls: &[Lyric]) -> Vec<f64> {
        ls.iter().map(|l| l.t0).collect()
    }

    // a small file, by hand
    const SRC: &str = "[ti:Test]\n[offset:+500]\n[00:10.00]First line here\n[00:14.00][00:40.00]Said twice\n[00:18.00]<00:18.00>Timed <00:18.50>words <00:19.25>here\n[00:21.00]\n[00:30.00]After a pause\n";
    const HAND: &str = "[ti:Test]\n[re:WaveForm, timed by hand]\n[check:2 moved,3 unheard]\n[00:05.00]<00:05.00>One <00:05.50>two <00:06.20>\n[00:08.00]Three four\n[--:--.--]Not yet timed\n[00:12.00]Five\n";

    #[test]
    fn a_plain_file() {
        let ls = parse_lrc(SRC, Some(60.0));
        assert!(near(&t0s(&ls), &[9.5, 13.5, 17.5, 29.5, 39.5])); // +500 ms: sooner
        assert!(ls[0].t1 == 13.5 && !ls[0].timed_words && ls[0].words.len() == 3); // ends where the next starts
        assert!(ls[2].timed_words && near(&ls[2].words, &[17.5, 18.0, 18.75])); // word times kept
        assert_eq!(ls[2].t1, 20.5); // the empty line ends it
        assert!(ls[1].words.is_sorted() && ls[1].words[0] == ls[1].t0); // estimated, in order
        assert!(ls[4].t1 < 55.0); // cleared after it is sung
    }

    #[test]
    fn the_timing_editors_lines() {
        let ed = editor_lines(HAND);
        assert_eq!(ed.iter().map(|l| l.t0).collect::<Vec<_>>(), [Some(5.0), Some(8.0), None, Some(12.0)]);
        assert_eq!((&ed[0].words[..], ed[0].end, ed[1].words.len(), ed[1].end), (&[5.0, 5.5][..], Some(6.2), 0, None));
        assert_eq!(ed.iter().map(|l| l.check.as_deref()).collect::<Vec<_>>(), [None, Some("moved"), Some("unheard"), None]);
        let texts = |src: &str| parse_lrc(src, None).into_iter().map(|l| l.text).collect::<Vec<_>>();
        assert_eq!(texts(HAND), ["One two", "Three four", "Five"]); // the video: timed ones only
        let left = HAND.replace("[check:2 moved,3 unheard]", "[check:2 moved,3 unheard]\n[out:2]"); // left out in the editor
        assert_eq!(texts(&left), ["One two", "Five"]);
        assert!((parse_lrc(&left, None)[0].t1 - 7.7).abs() < 0.005); // it clears as before a long gap
        assert_eq!(editor_lines(&left).iter().map(|l| l.out).collect::<Vec<_>>(), [false, true, false, false]);
        assert!(near(&editor_lines(SRC).iter().map(|l| l.t0.unwrap()).collect::<Vec<_>>(), &[9.5, 13.5, 17.5, 29.5, 39.5])); // as parse_lrc
    }

    #[test]
    fn word_times_as_other_programs_write_them() {
        for form in [
            "[00:12.00]<00:12.00>Every <00:12.50>signal <00:13.20>calls <00:14.00>",
            "[00:12.00] <00:12.00> Every <00:12.50> signal <00:13.20> calls <00:14.00>",
            "[00:12.00]Every<00:12.50> signal<00:13.20> calls<00:14.00>",
            "[00:12.00]<00:12.00>Ev<00:12.25>ery <00:12.50>sig<00:12.80>nal <00:13.20>calls <00:14.00>",
            "[00:12.00]Every [00:12.50]signal [00:13.20]calls [00:14.00]",
        ] {
            let l = parse_lrc(&format!("{form}\n[00:20.00]Next"), Some(30.0)).remove(0);
            assert_eq!((l.text.as_str(), l.timed_words, l.end), ("Every signal calls", true, Some(14.0)), "{form}");
            assert!(near(&l.words, &[12.0, 12.5, 13.2]), "{form}");
            let e = &editor_lines(form)[0];
            assert_eq!((&e.words[..], e.end), (&[12.0, 12.5, 13.2][..], Some(14.0)), "{form}");
        }
        for form in ["[00:12.00]Every signal <00:13.20>calls", "[00:12.00]<00:12.50>Every <00:12.00>signal", "[00:12.00]Every signal"] {
            assert!(!parse_lrc(form, None)[0].timed_words && editor_lines(form)[0].words.is_empty(), "{form}"); // untimed, going back, none
        }
    }

    #[test]
    fn files_of_other_programs() {
        assert_eq!(decode_any(b"\xef\xbb\xbfcaf\xc3\xa9"), "caf\u{e9}");
        assert_eq!(decode_any(b"caf\xe9 \x80\x81"), "caf\u{e9} \u{20ac}\u{fffd}");
        assert_eq!(decode_any(b"\xff\xfec\x00\xe9\x00"), "c\u{e9}");
        assert_eq!(decode_any(b"\xfe\xff\x00c\x00\xe9"), "c\u{e9}");
    }

    #[test]
    fn pythons_answers() {
        let f: Value = serde_json::from_str(include_str!("../../fixtures/lyrics.json")).unwrap();
        for case in f.as_array().unwrap() {
            let src = case["src"].as_str().unwrap();
            let lines: Vec<Value> = parse_lrc(src, case["duration"].as_f64())
                .iter()
                .map(|l| json!({"t0": l.t0, "t1": l.t1, "text": l.text, "words": l.words, "timed_words": l.timed_words, "end": l.end}))
                .collect();
            assert_eq!(Value::Array(lines), case["lines"], "{src}");
            assert_eq!(Value::Array(editor_lines(src).iter().map(EditorLine::json).collect()), case["editor"], "{src}");
        }
    }
}
