//! waveform-engine dev kintsugi-check <song> [--seed 0.37] [--from 50] [--to 80], or [--sheets 24] for many sheets at a few moments each:
//! Kintsugi's pieces, measured (gpu::sheet says how, and why it was written). Does any go through another, does any move with a jolt,
//! are the copies of a quick one close enough together to be a blur.

use std::path::Path;
use std::time::Instant;

use waveform_core::analysis::project::Features;
use waveform_core::{badge, cache, config, kintsugi, motion, np, solid};
use waveform_gpu::sheet::{NEAR, PX, Pieces, Sheet, Touch, adrift, flights};

use crate::stage::find_song;

const USAGE: &str = "dev kintsugi-check <song> [--seed 0.37] [--from 50] [--to 80] | <song> --sheets 24";

fn said(pieces: &Pieces, c: &Touch) -> String {
    let far = |i: usize| pieces.shards[i].plate[0].hypot(pieces.shards[i].plate[1]);
    let sliver = if pieces.shards[c.a].sliver || pieces.shards[c.b].sliver { ", a sliver" } else { "" };
    format!("{:.1} px deep, {:.2} and {:.2} from the badge{sliver}", c.deep * PX, far(c.a), far(c.b))
}

/// What was found in the moments looked at.
#[derive(Default)]
struct Found {
    pairs: usize,
    moments: usize,
    /// the deepest, and its frame
    worst: Option<(Touch, usize)>,
}

/// Twelve moments of the first drop and its end, on this many sheets.
fn many(f: &Features, sheet: &mut Sheet, sheets: usize) -> Result<(), String> {
    let fly = flights(f);
    let x = fly.first().ok_or("the song has no drop")?;
    let end = if x.go.is_finite() { x.go } else { x.b - 1.0 };
    let mut when = vec![x.a - 0.5, x.a + 0.6];
    when.extend(np::linspace(x.a + 3.0, end, 4));
    if x.last.is_finite() {
        when.extend(np::linspace(end + 0.8, x.last, 6));
    }
    let (mut total, began) = (0, Instant::now());
    for k in 0..sheets {
        sheet.cut((k as f64 * 0.6180339887).fract())?;
        for t in &when {
            let places = sheet.places((t * f.fps as f64).round_ties_even() as usize);
            let c = sheet.pieces.touching(&places, NEAR, true);
            total += c.len();
            if let Some(worst) = c.first() {
                println!("seed {:.4} at {t:.2} s: {} pairs, {}", sheet.seed, c.len(), said(&sheet.pieces, worst));
            }
        }
    }
    println!("{sheets} sheets, {} moments each: {total} pairs of pieces through each other ({:.0} s)", when.len(), began.elapsed().as_secs_f64());
    Ok(())
}

pub fn main(root: &Path, args: &[String]) -> Result<(), String> {
    let (mut song, mut seed, mut from, mut to, mut sheets) = (None, 0.37, 0.0, 1e9, 0);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut number = || it.next().and_then(|v| v.parse::<f64>().ok()).ok_or(USAGE);
        match a.as_str() {
            "--seed" => seed = number()?,
            "--from" => from = number()?,
            "--to" => to = number()?,
            "--sheets" => sheets = number()? as usize,
            _ => song = Some(a.as_str()),
        }
    }
    let path = find_song(&config::load(root, None, true)?, Some(song.ok_or(USAGE)?), "preview_song")?;
    let f = cache::features(root, &path, 60)?;
    let mut sheet = Sheet::new(root, &f, seed)?;
    if sheets > 0 {
        return many(&f, &mut sheet, sheets);
    }
    let (fps, fly, began) = (f.fps as f64, flights(&f), Instant::now());
    let (first, last) = (((from * fps) as usize).max(1), ((to * fps) as usize).min(f.n - 2));
    let pace = sheet.pace(first, last);
    // half a frame's time, four sub-samples (High)
    let states = kintsugi::timeline(&f, &badge::motion(&f, &motion::hit_table(&f, 1.0, 0.0, 0.0)).1);
    let more = solid::maker("kintsugi").unwrap().more;
    let apart = |i: usize| pace[i - first].0 * 0.5 / (4.0 * f64::from(states[i][more.0][more.1].max(1.0)));
    let most = |v: &dyn Fn(usize) -> f64| (first..=last).map(|i| (v(i), i)).fold((0.0, first), |a, b| if b.0 > a.0 { b } else { a });
    let air = |i: usize| adrift(&f, &fly, i as f64 / fps);
    let (mut above, mut whole) = (Found::default(), Found::default());
    for i in (first..=last).step_by((f.fps / 4).max(1)) {
        let places = sheet.places(i);
        let c = sheet.pieces.touching(&places, NEAR, true);
        let found = if air(i) { &mut above } else { &mut whole };
        found.pairs += c.len();
        found.moments += 1;
        if let Some(c) = c.first().filter(|c| found.worst.is_none_or(|w| c.deep > w.0.deep)) {
            found.worst = Some((*c, i));
        }
    }
    for (name, found) in [("in the air", above), ("in the sheet", whole)] {
        let worst = found.worst.map_or(String::new(), |(c, i)| format!("; the worst at {:.2} s, {}", i as f64 / fps, said(&sheet.pieces, &c)));
        println!("{name}: {} pairs through each other in {} moments{worst}", found.pairs, found.moments);
    }
    let when_adrift = |i: usize, v: f64| if air(i) { v } else { 0.0 };
    let (speed, jolt) = (most(&|i| when_adrift(i, pace[i - first].0)), most(&|i| when_adrift(i, pace[i - first].1)));
    let (gap, at) = most(&apart);
    println!("adrift: at most {:.1} px a frame; the pace changes by {:.1} px a frame at most (at {:.2} s)", speed.0, jolt.0, jolt.1 as f64 / fps);
    println!("copies of a moving edge at High: {gap:.2} px apart at most (at {:.2} s)   [{:.0} s]", at as f64 / fps, began.elapsed().as_secs_f64());
    Ok(())
}
