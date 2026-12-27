//! A song written down for another program, frame by frame: what WaveForm's own looks feel of it, so that a scene made in Unreal Engine or Blender can
//! move with the music as they do (docs/SCORE.md). By jaserand-1985, from their fork of WaveForm; a file from either program reads the same.

use serde_json::{Value, json};

use crate::analysis::FINE;
use crate::analysis::project::Features;

/// The curves it holds, a number for each frame.
pub const CURVES: [&str; 10] = ["level", "bass", "mid", "high", "energy", "loud", "kick", "hit", "build", "impact"];

/// Times are in seconds from the song's first frame.
pub fn write(title: &str, f: &Features) -> Value {
    let round = |x: f64, by: f64| (x * by).round() / by;
    let seconds = |frame: usize| round(frame as f64 / f.fps as f64, 1e4);
    let short = |x: f32| round(f64::from(x), 1e3);
    let curves: serde_json::Map<String, Value> = CURVES.iter().map(|name| ((*name).to_owned(), f.get(name).iter().map(|&x| short(x)).collect())).collect();
    let drums: Vec<[f64; 3]> = f.heard.hits.iter().map(|h| [round(f64::from(h[0]) / FINE as f64, 1e4), short(h[1]), short(h[3])]).collect();
    let drops: Vec<Value> = f.events.iter().map(|&(a, b, main)| json!({"start": seconds(a), "end": seconds(b), "main": main})).collect();
    let parts: Vec<Value> = spans(f).iter().map(|p| json!({"part": p.part, "start": seconds(p.start), "end": seconds(p.end)})).collect();
    json!({"title": title, "fps": f.fps, "frames": f.n, "seconds": seconds(f.n), "drums": drums, "drops": drops, "parts": parts, "curves": curves})
}

/// One part of a song, in frames. "open": until the music gets going. "verse": the body of it. "build": the seconds before a drop. "drop".
/// "break": the quiet after one. "last": the last of two drops or more. "end": after the last, or where a song without drops calms down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Span {
    part: &'static str,
    start: usize,
    end: usize,
}

/// Drops nearer than this are one part.
const APART: f64 = 6.;
/// The longest build, which is also how long the picture builds up before a drop (`project::drop_scalars`).
const BUILD: f64 = 8.;

/// What a frame's energy does over the four seconds on each side of it, for finding where the music changes.
struct Turns<'a> {
    fps: f64,
    sums: Vec<f64>,
    kick: &'a [f32],
}

impl<'a> Turns<'a> {
    fn new(f: &'a Features) -> Self {
        let mut sums = vec![0.];
        sums.extend(f.get("energy").iter().scan(0., |sum, &v| {
            *sum += f64::from(v);
            Some(*sum)
        }));
        Self { fps: f.fps as f64, sums, kick: f.get("kick") }
    }

    fn mean(&self, a: usize, b: usize) -> f64 {
        (self.sums[b] - self.sums[a]) / (b - a).max(1) as f64
    }

    /// The largest rise (`way` 1) or fall (-1) from `lo` to `hi` seconds after frame `a`, on the strongest hit near it.
    fn largest(&self, way: f64, a: usize, lo: f64, hi: f64) -> usize {
        let n = self.kick.len();
        let at = |x: f64| (a + (x * self.fps) as usize).min(n - 1);
        let reach = (4. * self.fps) as usize;
        let turn = |i: usize| way * (self.mean(i, (i + reach).min(n)) - self.mean(i.saturating_sub(reach), i));
        let (first, last) = (at(lo), at(hi).max(at(lo)));
        let best = (first..=last).fold((first, f64::MIN), |best, i| if turn(i) > best.1 { (i, turn(i)) } else { best }).0;
        let near = (0.4 * self.fps) as usize;
        let from = best.saturating_sub(near).max(first);
        (from..=(best + near).min(last)).fold(best, |hit, k| if self.kick[k] > self.kick[hit] + 0.05 { k } else { hit })
    }
}

/// The parts of a song, one after the other from its first frame to its last.
fn spans(f: &Features) -> Vec<Span> {
    let (n, turns) = (f.n, Turns::new(f));
    let seconds = |a: usize, b: usize| (b - a) as f64 / turns.fps;
    let frames = |x: f64| (x * turns.fps) as usize;
    let mut out: Vec<Span> = vec![];
    let mut add = |part, start: usize, end: usize| {
        if end > start {
            out.push(Span { part, start, end });
        }
    };

    let mut drops = f.events.clone();
    drops.dedup_by(|next, last| {
        let one = next.0 < last.1 + frames(APART);
        if one {
            last.1 = last.1.max(next.1);
        }
        one
    });
    if drops.is_empty() {
        let long = seconds(0, n);
        if long < 24. {
            add("verse", 0, n);
        } else {
            let (a, b) = (turns.largest(1., 0, 6., 0.4 * long), turns.largest(-1., 0, 0.6 * long, long - 6.));
            add("open", 0, a);
            add("verse", a, b);
            add("end", b, n);
        }
        return out;
    }

    let mut from = 0;
    for (k, &(a, b, _)) in drops.iter().enumerate() {
        // What leads up to this drop: a build where there is room for one, and before it one part, or two when it is long.
        let gap = seconds(from, a);
        let built = if gap >= 2. * BUILD {
            frames(BUILD)
        } else if gap >= 10. {
            (a - from) / 2
        } else {
            0
        };
        let (rest, quiet) = (a - built, seconds(from, a - built));
        let (first, least) = if k == 0 { ("open", 16.) } else { ("break", 32.) };
        let turn = if quiet >= least { turns.largest(1., from, 6., quiet - 6.) } else { rest };
        add(first, from, turn);
        add("verse", turn, rest);
        add("build", rest, a);
        let last = k > 0 && k + 1 == drops.len();
        add(if last { "last" } else { "drop" }, a, b);
        from = b;
    }
    let tail = seconds(from, n);
    if tail < 4. {
        out.last_mut().expect("a drop").end = n;
    } else {
        let turn = if tail >= 32. { turns.largest(-1., from, 8., tail - 8.) } else { from };
        add("break", from, turn);
        add("end", turn, n);
    }
    out
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::analysis::drops::drop_part;
    use crate::analysis::listen::listen;
    use crate::analysis::project::project;
    use crate::analysis::synth_song;

    /// The synthetic song has a kick every half second from the first second on, and is loud from 20 to 40 s.
    #[test]
    fn a_song_is_written_down_frame_by_frame() {
        let heard = Arc::new(listen(&synth_song(), true));
        let part = drop_part(&heard, None, true, None, Default::default());
        for fps in [30, 60] {
            let f = project(&heard, &part, fps);
            let told = write("Synth", &f);
            assert_eq!((told["fps"].as_u64(), told["frames"].as_u64()), (Some(fps as u64), Some(f.n as u64)));
            let curves = told["curves"].as_object().unwrap();
            assert!(curves.len() == CURVES.len() && curves.values().all(|c| c.as_array().unwrap().len() == f.n));
            let drums: Vec<[f64; 3]> = serde_json::from_value(told["drums"].clone()).unwrap();
            assert!(drums.iter().filter(|d| d[1] > 0.5).count() > 60, "{} drums", drums.len());
            let drop = &told["drops"][0];
            assert!((drop["start"].as_f64().unwrap() - 20.0).abs() < 0.05 && drop["main"] == true, "{drop}");
            // The parts follow each other from the first frame to the last, and one of them is the drop.
            let parts = told["parts"].as_array().unwrap();
            assert_eq!((parts[0]["start"].as_f64(), parts.last().unwrap()["end"].as_f64()), (Some(0.0), told["seconds"].as_f64()));
            assert!(
                parts.windows(2).all(|p| p[0]["end"] == p[1]["start"]) && parts.iter().any(|p| p["part"] == "drop" && p["start"] == drop["start"]),
                "{parts:?}"
            );
        }
    }
}
