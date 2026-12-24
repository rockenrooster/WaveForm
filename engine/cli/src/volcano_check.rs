//! waveform-engine dev volcano-check <song> [--look volcano] [--seed 0.37] [--from 52] [--to 66] [--stones] [--why 54.1]: Volcano's stones and sprays, measured
//! (gpu::flights says how, and why it was written). Does a stone go out in the air, change its size or its way within a frame, hang where it should
//! fall; does a spark go out on its way. --stones: only those (the points take most of the time). --why: every fault of the stones within two frames of that
//! moment, one by one; with a kind of point (--why blast) a few of those that went out, on the frames round it; with "late" every stone that went up by
//! itself long after its drop, with "sea" every one that fell into the sea.
//!
//! --lava [seconds]: the lava that runs instead (gpu::flows), looked at so often: how far down it has come, how fast its skin goes, when it reaches the sea and
//! in how many places; --map <folder> puts the mountain from above there, a picture a look.
//!
//! --look measures a changed copy (`_name.glsl` in shaders\scenes) with the same program. It ends with 1 when a stone went out in the air, or up long after
//! its drop.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use waveform_core::analysis::project::Features;
use waveform_core::{cache, config, motion};
use waveform_gpu::flights::{CLIMBS, Climb, Fall, Fault, Flights, JOLT, LATE, Many, Moment, Sprays, TUG, watch};
use waveform_gpu::flows::Flows;
use waveform_image::file;
use waveform_image::pil::Img;

use crate::stage::find_song;

const USAGE: &str = "dev volcano-check <song> [--look volcano] [--seed 0.37] [--from seconds] [--to seconds] [--stones] [--why seconds|kind|late|sea] [--lava seconds [--map folder]]";

/// The worst moments of some faults: those within a frame together. (time, how many, pixels in all)
fn moments(faults: &[Fault], fps: f64) -> Vec<(f64, usize, f32)> {
    let mut by: BTreeMap<usize, (usize, f32)> = BTreeMap::new();
    for f in faults {
        let m = by.entry(f.frame).or_default();
        *m = (m.0 + 1, m.1 + f.much);
    }
    let mut out: Vec<_> = by.into_iter().map(|(i, (n, px))| (i as f64 / fps, n, px)).collect();
    out.sort_by(|a, b| b.2.total_cmp(&a.2));
    out
}

fn worst(faults: &[Fault], fps: f64, unit: &str) -> String {
    let all = moments(faults, fps);
    all.iter().take(6).map(|(t, n, px)| format!("{t:.2} s ({n}, {px:.0} {unit})")).collect::<Vec<_>>().join(", ")
}

/// How many of them happened as a stone went from one thing it does to another, how large they were and how high over the ground (the middle ones).
fn changes(faults: &[Fault]) -> String {
    let mut by: BTreeMap<(i32, i32), Vec<(f32, f32)>> = BTreeMap::new();
    for f in faults {
        by.entry(((f.state.0 * 2.0).round() as i32, (f.state.1 * 2.0).round() as i32)).or_default().push((f.much, f.gap));
    }
    let mut all: Vec<_> = by.into_iter().collect();
    all.sort_by_key(|a| std::cmp::Reverse(a.1.len()));
    let mid = |v: &[(f32, f32)], pick: fn(&(f32, f32)) -> f32| waveform_core::np::median(&v.iter().map(pick).collect::<Vec<f32>>());
    all.iter()
        .take(5)
        .map(|((a, b), v)| format!("{} to {}: {} ({:.1} px, {:.2} up)", f64::from(*a) / 2.0, f64::from(*b) / 2.0, v.len(), mid(v, |x| x.0), mid(v, |x| x.1)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn spread(m: &Many, scale: f32) -> String {
    let [mid, low, high] = m.said().map(|v| v * scale);
    if m.is_empty() { "none".into() } else { format!("{mid:.3} ({low:.3} to {high:.3}; {} looked at)", m.len()) }
}

fn percent(m: &Many) -> String {
    let [mid, low, high] = m.said().map(|v| 100.0 * v);
    if m.is_empty() { "none".into() } else { format!("{mid:.0} % ({low:.0} to {high:.0}; {} looked at)", m.len()) }
}

fn line(name: &str, says: String) {
    println!("  {name:<44} {says}");
}

/// The table of the points, a line a kind, then the moments when most light went out (or came on) at once.
fn sprays(kinds: &[Sprays], frames: usize, fps: f64) {
    let seconds = frames as f64 / fps;
    println!(
        "  {:<10} {:>7} {:>9} {:>10} {:>10} {:>10}   {:<27} {:>6} {:>6} {:>8} {:>6}",
        "sprays", "seen", "cut, a s", "of light", "come on", "on ground", "fall by, u/s2 (5 to 95 %)", "lost", "px/s", "first px", "half"
    );
    for k in kinds.iter().filter(|k| k.seen > 0.0 && k.class.name != "bolts" && k.class.name != "houses") {
        let share = |v: f64| 100.0 * v / k.light.max(1e-9) * fps;
        let [a, low, high] = k.falls.said();
        println!(
            "  {:<10} {:>7.0} {:>9.1} {:>8.1} % {:>8.1} % {:>8.1} %   {:<27} {:>4.0} % {:>6.0} {:>8.0} {:>4.0} %",
            k.class.name,
            k.seen,
            k.cuts as f64 / seconds,
            share(k.cut),
            share(k.came),
            100.0 * k.doused / k.lay.max(1e-9) * fps,
            if k.falls.is_empty() { "none flies so long".to_owned() } else { format!("{:.3} ({:.3} to {:.3})", -a, -high, -low) },
            100.0 * k.lost.at(50.0),
            k.speed.at(50.0),
            k.first.at(50.0),
            100.0 * k.half as f64 / k.flying.max(1) as f64,
        );
    }
    println!(
        "  (seen: points on a frame. cut: how many go out in the air within a frame, a second, and what of their kind's light in the air that is; come on: the same the"
    );
    println!(
        "  other way. on ground: the same as cut of what lies on the slope and still glows. fall by: half a second after they left and later. lost: of their speed over the ground 0.3 s after they left. px/s: how fast they go in the picture"
    );
    println!(
        "  after half a second. first px: how far from where it left one is first seen. half: of those in the air, streaks of which one end is not there)"
    );
    let most = |pick: fn(&Sprays) -> &Vec<Moment>, n: usize| -> Vec<String> {
        let mut all: Vec<(&str, Moment)> = kinds
            .iter()
            .filter(|k| k.class.name != "bolts" && k.class.name != "houses")
            .flat_map(|k| pick(k).iter().map(|m| (k.class.name.as_str(), *m)))
            .collect();
        all.sort_by(|a, b| b.1.2.total_cmp(&a.1.2));
        all.iter().take(n).map(|(name, (i, n, _, share))| format!("{:.2} s {name} {n} ({:.0} %)", *i as f64 / fps, 100.0 * share)).collect()
    };
    for (what, all) in [
        ("most light out at once in the air", most(|k| &k.worst, 20)),
        ("most light on at once in the air", most(|k| &k.sudden, 10)),
        ("most light out at once on the ground", most(|k| &k.dark, 10)),
    ] {
        println!("  {what}: how many points, of their kind's light in the air");
        all.chunks(5).for_each(|c| println!("    {}", c.join("   ")));
    }
}

/// Those that went up long after their drop, one by one.
fn late(all: &[Climb], most: usize, fps: f64) {
    println!(
        "  went up by themselves long after their drop: which, how large, when its rock went and when it flew alone, how high over the place it left, when it was there, where in the picture"
    );
    for c in all.iter().take(most) {
        println!(
            "    {:5}{}  {:.3} units, {:5.0} px at the most  went {:.2} s ({:.2} s after the drop), alone {:.2} s  {:.2} up at {:.2} s  at {:.0}, {:.0}",
            c.who,
            if c.great { ", one for the sea" } else { "" },
            c.size,
            c.area,
            c.went,
            c.after,
            c.alone as f64 / fps,
            c.up,
            c.top as f64 / fps,
            1280.0 + c.p[0],
            720.0 - c.p[1]
        );
    }
}

/// Those that fell into the sea, one by one.
fn sea(all: &[Fall], fps: f64) {
    println!("  fell into the sea: when, which, how large, how fast (across, down, toward us; units a second), how far before us, where in the picture");
    for s in all {
        println!(
            "    {:7.2} s  {:5}{}  {:.3} units  {:5.2} {:5.2} {:5.2}  {:.2} off  at {:.0}, {:.0}{}",
            s.frame as f64 / fps,
            s.who,
            if s.great { " great" } else { "      " },
            s.size,
            s.pace[0],
            -s.pace[1],
            -s.pace[2],
            s.far,
            1280.0 + s.p[0],
            720.0 - s.p[1],
            if s.splash { "" } else { "  NO SPLASH" }
        );
    }
}

/// --why: a moment's faults one by one, or a few points of a kind on the frames round the one they went out on.
fn reasons(w: &mut Flights, s: &waveform_gpu::flights::Stones, kinds: &[Sprays], word: &str, fps: f64) {
    match word {
        "late" => return late(&s.late, usize::MAX, fps),
        "sea" => return sea(&s.sunk, fps),
        _ => {}
    }
    if let Ok(t) = word.parse::<f64>() {
        let near = |f: &&Fault| (f.frame as f64 - t * fps).abs() < 2.5;
        for (what, all) in [("goes out", &s.vanished), ("comes out of nothing", &s.appeared), ("changes size", &s.popped), ("jolts", &s.jolted)] {
            let mut here: Vec<&Fault> = all.iter().filter(near).collect();
            here.sort_by(|a, b| b.much.total_cmp(&a.much));
            println!("  why {word}: {} {what}", here.len());
            for f in here.iter().take(15) {
                println!(
                    "    frame {} stone {:5}  {:7.1} px  {} to {}  {:.3} up  at {:.0}, {:.0}",
                    f.frame,
                    f.who,
                    f.much,
                    f.state.0,
                    f.state.1,
                    f.gap,
                    1280.0 + f.p[0],
                    720.0 - f.p[1]
                );
            }
        }
        return;
    }
    let Some(k) = kinds.iter().find(|k| k.class.name == word) else { return println!("  why {word}: no such kind") };
    println!(
        "  why {word}: a few that went out in the air. frame: pixel, how bright, where (units from the mountain's middle), height over the ground, what is there"
    );
    let pick = k.some.len().div_ceil(5).max(1);
    for (frame, id) in k.some.iter().step_by(pick) {
        println!("    number {} ({} of its kind), out on frame {frame} ({:.2} s)", id, id - k.class.from, *frame as f64 / fps);
        for i in frame - 3..=frame + 2 {
            let v = w.point(i, *id);
            let there = ["not there", "", "not there, one end is", "one end is not there"][v[10].clamp(0.0, 3.0) as usize];
            println!(
                "      {i}: {:6.1}, {:6.1}  light {:.2}  bright {:.4}  at {:.3}, {:.3}, {:.3}  {:.3} up  {}  {:.3} from where it left  {there}",
                v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]
            );
        }
    }
}

/// --lava: the lava that runs, a line each so many seconds.
fn lava(root: &Path, f: &Features, look: &str, seed: f64, (first, last): (usize, usize), every: f64, map: Option<&Path>) -> Result<(), String> {
    let mut w = Flows::new(root, f, look, seed)?;
    let fps = f.fps as f64;
    println!("       s  down to  height    glows    lava, u3   skin goes, u/s: middle, fastest tenth    into the sea: along, places    steam: puffs, how high");
    let mut first_in = None;
    let step = (every * fps).round().max(1.0) as usize;
    for i in (first..=last).step_by(step) {
        let g = w.grid(i);
        let (r, steam) = (g.reach(-0.9), w.steam());
        if r.shore > 0.0 && first_in.is_none() {
            first_in = Some(i as f64 / fps);
        }
        println!(
            "  {:6.1}  {:7.2}  {:6.2}  {:7.2}  {:10.4}   {:8.3} {:8.3}   {:28.2} {:4}   {:14} {:6.2}",
            i as f64 / fps,
            r.down.min(0.0),
            r.high,
            r.glows,
            r.much,
            r.fast[0],
            r.fast[1],
            r.shore,
            r.mouths,
            steam.len(),
            steam.iter().map(|p| p.at[1] + p.size).fold(0.0, f32::max)
        );
        if let Some(to) = map {
            let (w, h, px) = g.map();
            file::save(&to.join(format!("lava_{:06.1}.png", i as f64 / fps)), &Img { w, h, c: 3, px })?;
        }
    }
    println!("  the sea: {}", first_in.map_or("never reached".to_owned(), |t| format!("reached at {t:.1} s")));
    Ok(())
}

pub fn main(root: &Path, args: &[String]) -> Result<ExitCode, String> {
    let (mut song, mut look, mut seed, mut from, mut to, mut points, mut why) = (None, "volcano".to_owned(), 0.37, 0.0, 1e9, true, Vec::new());
    let (mut runs, mut map) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--look" => look = it.next().ok_or(USAGE)?.clone(),
            "--why" => why.push(it.next().ok_or(USAGE)?.clone()),
            "--stones" => points = false,
            "--lava" => runs = Some(it.next().and_then(|v| v.parse::<f64>().ok()).filter(|v| *v > 0.0).ok_or(USAGE)?),
            "--map" => map = Some(it.next().map(std::path::PathBuf::from).ok_or(USAGE)?),
            "--seed" | "--from" | "--to" => {
                let v = it.next().and_then(|v| v.parse::<f64>().ok()).ok_or(USAGE)?;
                *(match a.as_str() {
                    "--seed" => &mut seed,
                    "--from" => &mut from,
                    _ => &mut to,
                }) = v;
            }
            _ => song = Some(a.as_str()),
        }
    }
    let began = Instant::now();
    let path = find_song(&config::load(root, None, true)?, Some(song.ok_or(USAGE)?), "preview_song")?;
    let f = cache::features(root, &path, 60)?;
    let fps = f.fps as f64;
    let (first, last) = ((from * fps) as usize, ((to * fps) as usize).min(f.n - 1));
    if first >= last {
        return Err(format!("nothing between {from} and {to} s: the song is {:.1} s long", f.duration));
    }
    let drops: Vec<String> =
        (1..f.n).filter(|&i| motion::drops_at(&f, i)[0] > motion::drops_at(&f, i - 1)[0]).map(|i| format!("{:.2}", i as f64 / fps)).collect();
    if let Some(every) = runs {
        println!("{look}, seed {seed}, {}; the song's main drops: {}", path.file_stem().unwrap_or_default().to_string_lossy(), drops.join(", "));
        lava(root, &f, &look, seed, (first, last), every, map.as_deref())?;
        println!("  ({:.0} s)", began.elapsed().as_secs_f64());
        return Ok(ExitCode::SUCCESS);
    }
    let mut w = Flights::new(root, &f, &look, seed, points)?;
    let ready = began.elapsed().as_secs_f64();
    let (s, kinds) = watch(&mut w, first, last, |_| {});
    // what the look says a stone falls by
    let says = |name: &str| w.names.get(name);
    let weight = says("WEIGHT").or_else(|| says("HEAVY").map(|h| h * says("QUICK").unwrap_or(1.0).powi(2)));
    println!(
        "{look}, seed {seed}, {} from {:.2} to {:.2} s, {} frames; the song's main drops: {}",
        path.file_stem().unwrap_or_default().to_string_lossy(),
        first as f64 / fps,
        last as f64 / fps,
        s.frames,
        drops.join(", ")
    );
    println!("  stones ({} flew; pixels are a 1440p picture's)", s.flew);
    let list = |v: &[Fault]| if v.is_empty() { "0".to_owned() } else { format!("{}: {}", v.len(), worst(v, fps, "px")) };
    line("go out in the air", list(&s.vanished));
    line("come out of nothing in the air", list(&s.appeared));
    line("broke off the mountain and never flew", s.never.to_string());
    line(
        &format!("went up by {CLIMBS}, over {LATE} s after the drop"),
        if s.late.is_empty() { "0".into() } else { format!("{}, {} of them for the sea", s.late.len(), s.late.iter().filter(|c| c.great).count()) },
    );
    let (great, dry) = (s.sunk.iter().filter(|x| x.great).count(), s.sunk.iter().filter(|x| !x.splash).count());
    line("fell into the sea", format!("{}, {great} of them great ones; {dry} without a splash", s.sunk.len()));
    line("change size by a twelfth within a frame", list(&s.popped));
    if !s.popped.is_empty() {
        line("  as they go from doing this to that", changes(&s.popped));
    }
    let mut jumps = s.jumps.clone();
    jumps.sort_by(|a, b| b.1.total_cmp(&a.1));
    let all: f32 = jumps.iter().map(|j| j.1).sum();
    line(
        "covered area that comes or goes at once",
        if jumps.is_empty() {
            "0".into()
        } else {
            format!("{all:.0} px: {}", jumps.iter().take(6).map(|(i, px)| format!("{:.2} s ({px:.0} px)", *i as f64 / fps)).collect::<Vec<_>>().join(", "))
        },
    );
    line("of its rock a stone loses in the air", format!("{}; {:.0} % of all of it", percent(&s.shrunk), 100.0 * s.rock_lost()));
    line(&format!("change their way by {JOLT} px a frame at once"), list(&s.jolted));
    if !s.jolted.is_empty() {
        line("  as they go from doing this to that", changes(&s.jolted));
    }
    line("fall by, u/s2, in the first half second", spread(&s.pushed, -1.0));
    line("fall by, u/s2, after that", format!("{}{}", spread(&s.falls, -1.0), weight.map_or(String::new(), |g| format!("; the look says {g:.3}"))));
    line("of its top speed over the ground lost in 0.3 s", percent(&s.lost));
    let slow = s.speed.share_under(15.0);
    line("speed in the picture while they fly, px/s", format!("{}; {:.0} % of the time under 15", spread(&s.speed, 1.0), 100.0 * slow));
    line(
        "on the ground, more than half under it",
        format!("{:.0} % of the time; one goes in or out {:.2} times a second", 100.0 * s.hides(), s.blinks_a_second(f.fps)),
    );
    let l = &s.lava;
    if l.flew > 0 {
        println!("  lava ({} lumps flew, {} at once at the most)", l.flew, l.most);
        line("go out in the air, or while they are seen to lie", list(&l.vanished));
        line(&format!("change their way by {TUG} px a frame at once"), list(&l.jolted));
        line("change size by a quarter within a frame", list(&l.popped));
        line(
            "came down",
            format!(
                "{} on rock, {} in lava, {} in the sea, {} into a wall{}",
                l.down[0],
                l.down[1],
                l.down[2],
                l.down[3],
                l.lowest.map_or(String::new(), |y| format!("; the lowest {y:.2} over the sea"))
            ),
        );
    }
    let mut gone = s.vanished.clone();
    gone.sort_by(|a, b| b.much.total_cmp(&a.much));
    if !gone.is_empty() {
        println!("  the largest that go out in the air: when, which, px, how high over the ground (units), what it did, where in the picture");
        for v in gone.iter().take(12) {
            println!(
                "    {:7.2} s  {:5}  {:6.0} px  {:5.2} up  {} to {}  at {:.0}, {:.0}",
                v.frame as f64 / fps,
                v.who,
                v.much,
                v.gap,
                v.state.0,
                v.state.1,
                1280.0 + v.p[0],
                720.0 - v.p[1]
            );
        }
    }
    if !s.late.is_empty() && !why.iter().any(|w| w == "late") {
        late(&s.late, 12, fps);
    }
    if points {
        sprays(&kinds, s.frames, fps);
    }
    for word in &why {
        reasons(&mut w, &s, &kinds, word, fps);
    }
    println!(
        "  [{ready:.0} s to begin, {:.0} s in all; the look and its stones {:.0} s, points {:.0} s, counting {:.0} s]",
        began.elapsed().as_secs_f64(),
        w.took[0],
        w.took[1],
        w.took[2]
    );
    Ok(if s.vanished.is_empty() && s.late.is_empty() && s.lava.vanished.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}
