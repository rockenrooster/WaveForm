//! Does the picture follow the music? `waveform-engine dev response`, measured on the frames themselves, small, one sample, a quarter of a
//! minute round the start of a drop. (tools\response_check.py of the Python engine, 2026-12-21.)
//!
//! The owner's own scale, on Skyward from 34 to 50 s: Suspension, "non responsive", had notes 0.17 and kicks 1.05 (on First Light); the
//! first drafts of Faultline and Pressure, "a little too responsive", 0.55 to 0.64 and 1.7 to 2.1.

use std::path::Path;

use waveform_core::analysis::N_BANDS;
use waveform_core::config;
use waveform_gpu::Shot;

use crate::stage::{Ask, Stage, find_song, load_song};

const HELP: &str = "\
dev response <look> [<look> ...] [--song <title or path>] [--from 34] [--to 50] [--seed 0.37]

    notes   how much of what changes in the picture from frame to frame goes with what changes in the sound at that moment: the
            correlation of the picture's change with the spectrum's, best over -2 .. +12 frames
    late    at how many frames after the sound that is best (0: on the frame)
    kicks   the picture's change in the 4 frames from a kick on, over that in the 6 before it
    moves   how much the picture changes in a frame at all, 0..255, mean
    reads   how much of the picture's own movement (its ten largest patterns) can be told from the spectrum of the same moment alone
            (ridge regression on frames it was not fitted to; 0 none .. 1 all)";

const W: usize = 240;
const H: usize = 135;
/// The cells a picture's patterns are looked for in.
const CELL: usize = 5;

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

/// Pearson's correlation of two rows of one length.
fn together(a: &[f64], b: &[f64]) -> f64 {
    let (ma, mb) = (mean(a), mean(b));
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        ab += (x - ma) * (y - mb);
        aa += (x - ma).powi(2);
        bb += (y - mb).powi(2);
    }
    ab / (aa * bb).sqrt().max(1e-12)
}

/// Rows without what drifts over a second and a half, the first and last 45 of them left out: a drift is no answer to a note.
fn quick(rows: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let (n, wide) = (rows.len(), rows[0].len());
    let mut total = vec![vec![0.0; wide]];
    for row in rows {
        let last = &total[total.len() - 1];
        total.push(last.iter().zip(row).map(|(a, b)| a + b).collect());
    }
    (45..n - 45).map(|i| (0..wide).map(|c| rows[i][c] - (total[i + 46][c] - total[i - 45][c]) / 91.0).collect()).collect()
}

/// Solves A x = B, A symmetric and positive, several right sides at once.
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let n = a.len();
    for i in 0..n {
        let p = a[i][i];
        for v in a[i].iter_mut().chain(b[i].iter_mut()) {
            *v /= p;
        }
        for j in (0..n).filter(|&j| j != i) {
            let k = a[j][i];
            let (row, right) = (a[i].clone(), b[i].clone());
            a[j].iter_mut().zip(&row).for_each(|(v, p)| *v -= k * p);
            b[j].iter_mut().zip(&right).for_each(|(v, p)| *v -= k * p);
        }
    }
    b
}

/// The rows' `many` largest patterns, as how strong each is in every row: the scores of a principal component analysis.
fn patterns(rows: &[Vec<f64>], many: usize) -> Vec<Vec<f64>> {
    let wide = rows[0].len();
    let middle: Vec<f64> = (0..wide).map(|c| rows.iter().map(|r| r[c]).sum::<f64>() / rows.len() as f64).collect();
    let x: Vec<Vec<f64>> = rows.iter().map(|r| r.iter().zip(&middle).map(|(v, m)| v - m).collect()).collect();
    let mut dirs: Vec<Vec<f64>> = (0..many).map(|k| (0..wide).map(|c| ((c * (2 * k + 3) + 7 * k) as f64 * 0.61803).sin()).collect()).collect();
    let scores = |dirs: &[Vec<f64>]| -> Vec<Vec<f64>> { x.iter().map(|r| dirs.iter().map(|d| r.iter().zip(d).map(|(a, b)| a * b).sum()).collect()).collect() };
    for _ in 0..24 {
        let s = scores(&dirs);
        for (k, d) in dirs.iter_mut().enumerate() {
            d.fill(0.0);
            for (r, s) in x.iter().zip(&s) {
                d.iter_mut().zip(r).for_each(|(d, v)| *d += s[k] * v);
            }
        }
        for k in 0..many {
            let (done, rest) = dirs.split_at_mut(k);
            for q in done.iter() {
                let along: f64 = q.iter().zip(&rest[0]).map(|(a, b)| a * b).sum();
                rest[0].iter_mut().zip(q).for_each(|(v, q)| *v -= along * q);
            }
            let long = rest[0].iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-12);
            rest[0].iter_mut().for_each(|v| *v /= long);
        }
    }
    scores(&dirs)
}

pub struct Answer {
    pub notes: f64,
    pub late: i64,
    pub kicks: f64,
    pub moves: f64,
    pub reads: f64,
}

/// pictures: the luma of each frame, W x H; spec: the spectrum of each; kicks: the frames of the hard hits.
fn measure(pictures: &[Vec<f32>], spec: &[&[f32]], kicks: &[usize]) -> Answer {
    let change = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| f64::from((x - y).abs())).sum::<f64>() / a.len() as f64;
    let d: Vec<f64> = pictures.windows(2).map(|p| change(&p[0], &p[1])).collect(); // the picture's change into frame k + 1
    let s: Vec<f64> = spec.windows(2).map(|p| change(p[0], p[1])).collect();
    let (mut notes, mut late) = (f64::MIN, 0);
    for lag in -2i64..13 {
        let k = lag.unsigned_abs() as usize;
        let c = if lag >= 0 { together(&d[k..], &s[..s.len() - k]) } else { together(&d[..d.len() - k], &s[k..]) };
        if c > notes {
            (notes, late) = (c, lag);
        }
    }
    let kicks: Vec<usize> = kicks.iter().copied().filter(|&i| i > 8 && i + 8 < d.len()).collect();
    let at = |from: usize, to: usize| mean(&d[from..to]);
    let (after, before): (Vec<f64>, Vec<f64>) = kicks.iter().map(|&i| (at(i - 1, i + 3), at(i - 7, i - 1))).unzip();
    let kick = if kicks.is_empty() { f64::NAN } else { mean(&after) / mean(&before).max(1e-6) };

    let small: Vec<Vec<f64>> = pictures
        .iter()
        .map(|p| {
            let cell = |cy: usize, cx: usize| {
                (0..CELL).flat_map(|y| (0..CELL).map(move |x| (cy * CELL + y) * W + cx * CELL + x)).map(|i| f64::from(p[i])).sum::<f64>() / (CELL * CELL) as f64
            };
            (0..H / CELL).flat_map(|cy| (0..W / CELL).map(move |cx| cell(cy, cx))).collect()
        })
        .collect();
    let t = patterns(&quick(&small), 10);
    let bands: Vec<Vec<f64>> = spec.iter().map(|r| r.chunks_exact(4).map(|c| c.iter().map(|v| f64::from(*v)).sum::<f64>() / 4.0).collect()).collect();
    let b = quick(&bands);
    // Two seconds to fit, two to test, in turn.
    let (mut wrong, mut all) = (0.0, 0.0);
    for fit in [0, 1] {
        let part = |want: bool| (0..b.len()).filter(move |i| ((i / 120) % 2 == fit) == want).collect::<Vec<usize>>();
        let (learn, test) = (part(true), part(false));
        let wide = b[0].len();
        let every: Vec<f64> = learn.iter().flat_map(|&i| b[i].iter().copied()).collect();
        let spread = every.iter().map(|v| (v - mean(&every)).powi(2)).sum::<f64>() / every.len() as f64;
        let mut a = vec![vec![0.0; wide]; wide];
        let mut y = vec![vec![0.0; 10]; wide];
        for &i in &learn {
            for r in 0..wide {
                for c in 0..wide {
                    a[r][c] += b[i][r] * b[i][c];
                }
                for c in 0..10 {
                    y[r][c] += b[i][r] * t[i][c];
                }
            }
        }
        for (r, row) in a.iter_mut().enumerate() {
            row[r] += 0.02 * learn.len() as f64 * spread;
        }
        let q = solve(a, y);
        let middle: Vec<f64> = (0..10).map(|c| test.iter().map(|&i| t[i][c]).sum::<f64>() / test.len() as f64).collect();
        for &i in &test {
            for c in 0..10 {
                let told: f64 = (0..wide).map(|r| b[i][r] * q[r][c]).sum();
                wrong += (t[i][c] - told).powi(2);
                all += (t[i][c] - middle[c]).powi(2);
            }
        }
    }
    Answer { notes, late, kicks: kick, moves: mean(&d), reads: (1.0 - wrong / all).max(0.0) }
}

pub fn main(root: &Path, args: &[String]) -> Result<(), String> {
    let (mut looks, mut song, mut from, mut to, mut seed) = (Vec::new(), None, 34.0f64, 50.0f64, 0.37f64);
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        let mut value = || rest.next().ok_or(format!("{a} needs a value\n\n{HELP}"));
        let number = |v: &String| v.parse::<f64>().map_err(|_| format!("{v} is not a number"));
        match a.as_str() {
            "--song" => song = Some(value()?.clone()),
            "--from" => from = number(value()?)?,
            "--to" => to = number(value()?)?,
            "--seed" => seed = number(value()?)?,
            other if other.starts_with('-') => return Err(HELP.into()),
            look => looks.push(look.to_owned()),
        }
    }
    if looks.is_empty() {
        return Err(HELP.into());
    }
    let cfg = config::load(root, None, false)?;
    let mut song = load_song(root, &cfg, &find_song(&cfg, song.as_deref(), "preview_song")?, 60)?;
    let (a, b) = ((60.0 * from) as usize, ((60.0 * to) as usize).min(song.f.n));
    if b < a + 300 {
        return Err("at least five seconds of the song, please".into());
    }
    let kicks: Vec<usize> = song.f.hits.iter().filter(|h| (a..b).contains(&(h[0] as usize)) && h[1] > 0.8).map(|h| h[0] as usize - a).collect();
    println!("{}, {from:.0} to {to:.0} s, {} hard hits\n{:16} notes  late  kicks  moves  reads", song.name(), kicks.len(), "look");
    let ask = Ask { seed, ..Ask::default() };
    for look in &looks {
        let mut stage = Stage::new(root, W, H, 1)?;
        let world = stage.scene(look)?;
        let mut world = world.borrow_mut();
        stage.dress(&cfg, &mut song, &ask, &world, None)?;
        let (pal, ring) = (stage.pal(&mut song, &world.meta, &ask)?, stage.ring(&world, &ask)?);
        let shot = Shot { mix: 0.0, pal: &pal, seed, fade: 1.0, overlay: 0.0 };
        let mut ring = ring.as_ref().map(|r| r.borrow_mut());
        let pictures: Vec<Vec<f32>> = (a..b)
            .map(|i| {
                let px = stage.eng.frame(&song.f, i, &mut world, None, ring.as_deref_mut(), &shot);
                px.chunks_exact(3).map(|p| 0.2126 * f32::from(p[0]) + 0.7152 * f32::from(p[1]) + 0.0722 * f32::from(p[2])).collect()
            })
            .collect();
        let rows: Vec<&[f32]> = (a..b).map(|i| &song.f.heard.spec[i * N_BANDS..(i + 1) * N_BANDS]).collect();
        let m = measure(&pictures, &rows, &kicks);
        println!("{look:16} {:5.2} {:5} {:6.2} {:6.2} {:6.2}", m.notes, m.late, m.kicks, m.moves, m.reads);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture whose every pixel is a band's level follows the sound on its frame, and one that comes five frames late is found out.
    #[test]
    fn what_follows_the_sound_is_told_from_what_does_not() {
        let mut seed = 1u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as f32 / 65536.0
        };
        // notes that start and die away, each band its own
        let mut now = vec![0.0f32; N_BANDS];
        let spec: Vec<Vec<f32>> = (0..720)
            .map(|i| {
                for (b, v) in now.iter_mut().enumerate() {
                    *v *= 0.86;
                    if (i + 3 * (b / 8)) % 24 == 0 && next() < 0.7 {
                        *v = 0.4 + 0.6 * next();
                    }
                }
                now.clone()
            })
            .collect();
        let rows: Vec<&[f32]> = spec.iter().map(Vec::as_slice).collect();
        let picture = |row: &[f32]| -> Vec<f32> { (0..W * H).map(|i| 200.0 * row[(i % W) * N_BANDS / W]).collect() };
        let shown = |late: usize| -> Vec<Vec<f32>> { (0..720).map(|i| picture(&spec[i.max(late) - late])).collect() };
        let (prompt, slow) = (measure(&shown(0), &rows, &[]), measure(&shown(5), &rows, &[]));
        assert!(prompt.notes > 0.98 && prompt.late == 0 && prompt.reads > 0.9, "{:.2} {} {:.2}", prompt.notes, prompt.late, prompt.reads);
        assert!(slow.late == 5 && slow.reads < 0.7 * prompt.reads, "{} {:.2}", slow.late, slow.reads);
    }
}
