//! The drops, the beat and the drum hits, on synthetic songs (docs/AUDIO_TIMING_PLAN.md, docs/AUDIO_TIMING_REVIEW.md): one
//! analysis for every quality, a saved time used as it is, every main drop's ring born on its impact's frame, and the finder's
//! rules for returns and lifts. What the numbers must be to the bit is in the crate's own tests (engine\fixtures).

use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

use waveform_core::analysis::beats::{Beats, beat_map};
use waveform_core::analysis::drops::{Kept, NextStart, Part, Pin, Rules, drop_part, last_start};
use waveform_core::analysis::listen::{Heard, listen};
use waveform_core::analysis::project::{Features, drop_mix, project};
use waveform_core::analysis::spectrum::band_matrix;
use waveform_core::analysis::{EXACT, FINE, LOW_TOP, N_BANDS, RATE, SR, frame_at, frame_of, frames_at, ms_of, synth_song};
use waveform_core::motion::{Row, drops_at, hit_table, hits_at, soft_drop_start};
use waveform_core::rng::Pcg64;
use waveform_core::{badge, cache, config};

/// The synthetic song (kicks every 0.5 s from 1.0 s, loud from 20 to 40 s), heard once.
static SONG: LazyLock<Arc<Heard>> = LazyLock::new(|| Arc::new(listen(&synth_song(), true)));

fn pins(all: &[&str]) -> Vec<Pin> {
    all.iter().map(|p| Pin::Text(p.to_string())).collect()
}

/// The drops of a list by ear, on the synthetic song.
fn placed(list: &[&str], kept: Option<&Kept>) -> Part {
    drop_part(&SONG, Some(&pins(list)), true, kept, Rules::default())
}

fn found(h: &Heard, rules: Rules) -> Part {
    drop_part(h, None, true, None, rules)
}

fn table(f: &Features) -> Vec<Row> {
    hit_table(f, 1.0, 0.0, 0.0)
}

/// Stereo samples of f(t), t in seconds.
fn stereo(seconds: f64, f: impl Fn(f64) -> f64) -> Vec<f32> {
    (0..(seconds * SR as f64) as usize).flat_map(|i| [f(i as f64 / SR as f64) as f32; 2]).collect()
}

/// Kicks and what else sounds, for the beat: rows of (frame at 60, strength, punch, kick).
fn hits(mut rows: Vec<(f64, f32)>) -> Vec<[f32; 4]> {
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(t, s)| [(t * 60.0).round_ties_even() as f32, s, 1.0, s]).collect()
}

/// The beats of a song whose tempo at t is bpm(t).
fn beats(bpm: impl Fn(f64) -> f64, seconds: f64) -> Vec<f64> {
    let (mut out, mut t) = (Vec::new(), 1.0);
    while t < seconds {
        out.push(t);
        t += 60.0 / bpm(t);
    }
    out
}

/// Kicks on the beats (1.0), a hi-hat on each off-beat (0.65), any extra hits: its map, its kicks and its hats, seconds.
fn song(kicks: &[f64], extra: &[(f64, f32)]) -> (Beats, Vec<f64>, Vec<f64>) {
    let hats = kicks.windows(2).map(|w| ((w[0] + w[1]) / 2.0, 0.65f32));
    let all = hits(kicks.iter().map(|&t| (t, 1.0f32)).chain(hats).chain(extra.iter().copied()).collect());
    let of = |s: f32| all.iter().filter(|h| h[1] == s).map(|h| f64::from(h[0]) / 60.0).collect();
    (beat_map(&all, 60), of(1.0), of(0.65))
}

/// The share of moments on the beat.
fn on(b: &Beats, at: &[f64]) -> f64 {
    at.iter().filter(|&&t| b.on(t, 0.045)).count() as f64 / at.len() as f64
}

/// A steady song keeps its one grid; a song whose tempo moves is followed through it, without taking a half or double tempo or
/// the off-beat for the beat; where no beat is clear nothing is said.
#[test]
fn the_beat_is_followed_and_never_guessed() {
    for bpm in [100.0, 128.0, 150.0] {
        let (b, kicks, hats) = song(&beats(|_| bpm, 120.0), &[]);
        assert!(b.pieces.is_none() && (60.0 / b.grid.unwrap().0 - bpm).abs() < 0.05, "{bpm}: {:?}", b.grid);
        assert_eq!((on(&b, &kicks), on(&b, &hats)), (1.0, 0.0), "{bpm}");
    }
    type Tempo = fn(f64) -> f64;
    let moving: [(&str, Tempo, f64); 3] = [
        ("a jump", |t| if t < 60.0 { 120.0 } else { 150.0 }, 120.0),
        ("a ramp", |t| 120.0 + 20.0 * t / 120.0, 120.0),
        ("a long ramp", |t| 100.0 + 60.0 * t / 150.0, 150.0),
    ];
    for (name, bpm, seconds) in moving {
        let (b, kicks, hats) = song(&beats(bpm, seconds), &[]);
        assert!(b.pieces.is_some(), "{name}");
        assert!(on(&b, &kicks) >= 0.95 && on(&b, &hats) <= 0.05, "{name}: {} {}", on(&b, &kicks), on(&b, &hats));
    }
    let steady = beats(|_| 125.0, 120.0);
    let and_of_two: Vec<f64> = steady.iter().step_by(4).map(|t| t + 1.5 * 60.0 / 125.0).collect(); // in every bar
    let (b, kicks, _) = song(&steady, &and_of_two.iter().map(|&t| (t, 0.8)).collect::<Vec<_>>());
    assert!(b.pieces.is_none() && on(&b, &kicks) == 1.0 && on(&b, &and_of_two) == 0.0, "syncopation is not the beat");
    let silence: Vec<f64> = beats(|_| 140.0, 120.0).into_iter().filter(|t| *t < 50.0 || *t > 58.0).collect();
    let (b, kicks, _) = song(&silence, &[]);
    assert!(b.pieces.is_none() && on(&b, &kicks) == 1.0, "the beat carries on after 8 s of silence");
    let (mut rng, mut t) = (Pcg64::new(1), 0.0);
    let mut random = Vec::new();
    while t < 120.0 {
        t += -(1.0 - rng.uniform(0.0, 1.0)).ln() * 0.35;
        random.push((t, rng.uniform(0.6, 1.2) as f32));
    }
    let b = beat_map(&hits(random), 60);
    assert!(b.offset(30.0).is_none() && b.on(1.0, 0.045) && b.on(2.0, 0.045), "no stable beat: nothing is said");
    // one beat for every look and every frame rate; no row for an empty beat
    let (f60, f30) = (project(&SONG, &found(&SONG, Rules::default()), 60), project(&SONG, &found(&SONG, Rules::default()), 30));
    assert!(f60.beats == f30.beats && f60.beats.grid.is_some());
    let none = project(&SONG, &placed(&[], None), 60);
    assert_eq!(table(&none).len(), none.hits.len(), "the beat adds no hit");
}

/// A bass line, a tone and kicks, loud from 20 to 44 s.
fn bed(t: f64) -> f64 {
    let kick = (1..=103).map(|k| k as f64 / 2.0 + 0.5).filter(|&k| k < 52.0 && t >= k && t < k + 0.30);
    kick.map(|k| (2.0 * PI * 60.0 * (t - k)).sin() * (-(t - k) / 0.04).exp()).sum::<f64>() + 0.3 * (2.0 * PI * 440.0 * t).sin()
}

fn loud(t: f64) -> f64 {
    if (20.0..44.0).contains(&t) { 1.0 } else { 0.12 }
}

fn kinds(p: &Part) -> Vec<bool> {
    p.events.iter().map(|e| e.2).collect()
}

/// What it found, its suggestions too: (main, only suggested).
fn told(p: &Part) -> Vec<(bool, bool)> {
    p.found.as_ref().unwrap().iter().map(|s| (s.main, s.suggested)).collect()
}

/// A soft drop the finder is not sure of, inside a main one, is only suggested: the picture has the main drop, to its own end. Put on the song's
/// list with what the finder said of it, it is there, and the main drop ends where it begins.
fn suggested_until_it_is_on_the_list(h: &Heard, p: &Part) {
    assert_eq!((told(p), kinds(p)), (vec![(true, false), (false, true)], vec![true]), "{p:?}");
    let [main, soft] = &p.found.as_ref().unwrap()[..] else { panic!() };
    assert!(main.end == soft.end && main.next.is_none() && soft.next.is_none(), "{p:?}");
    assert_eq!(p.exact, [(main.tick as i64 * 50, soft.end as i64 * 50)]);
    let kept =
        |all: &[&waveform_core::analysis::drops::Sure]| -> Kept { all.iter().map(|s| (ms_of(s.t), (s.tick, s.end, s.next.map(NextStart::Tick)))).collect() };
    // They're right: the drops of the picture and no suggestion. The same picture.
    let one = [Pin::Seconds(main.t)];
    assert_eq!(drop_part(h, Some(&one), true, Some(&kept(&[main])), Rules::default()).exact, p.exact);
    let two = [Pin::Seconds(main.t), Pin::Text(format!("{:.3} soft", soft.t))];
    let own = drop_part(h, Some(&two), true, Some(&kept(&[main, soft])), Rules::default());
    assert_eq!(kinds(&own), [true, false]);
    assert!(own.exact[0].1 <= own.exact[1].0 && own.exact[1] == (soft.tick as i64 * 50, soft.end as i64 * 50), "{:?}", own.exact);
}

/// A break of a second or more inside a drop, the music back after it, is a soft drop: the owner's returns on Unseen (Halloween
/// Edition) follow breaks of 1.1 and 2.6 s; the dips other songs come back from unmarked last 0.9 s at most.
#[test]
fn a_return_inside_a_drop_is_a_soft_drop() {
    let gap = |from: f64| {
        let quiet = move |t: f64| {
            if t >= 52.0 {
                0.0
            } else if t >= from && t < 32.0 {
                0.001
            } else {
                1.0
            }
        };
        listen(&stereo(58.0, |t| (bed(t) + 0.25 * (2.0 * PI * 45.0 * t).sin()) * loud(t) * quiet(t)), true)
    };
    let (long_break, dip) = (gap(30.75), gap(31.5));
    let p = found(&long_break, Rules::default());
    suggested_until_it_is_on_the_list(&long_break, &p);
    let soft = &p.found.as_ref().unwrap()[1];
    assert!((soft.t - 32.0).abs() < 0.02 && soft.reason == Some("A return inside a drop: soft or none"), "{soft:?}");
    assert_eq!(told(&found(&dip, Rules::default())), [(true, false)], "a half-second dip is no drop");
    assert_eq!(told(&found(&long_break, Rules { returns_inside: false, ..Rules::default() })), [(true, false)], "the rule is what finds it");
}

/// A sustained lift inside a drop (louder, brighter, the bass stepping back, another spectrum) is a soft drop: Unseen
/// (Halloween Edition)'s returns at 1:01.7, 2:01.7 and 2:24.9. Only louder is none.
#[test]
fn a_lift_inside_a_drop_is_a_soft_drop() {
    let song = |hiss: f64, bass: f64| {
        let mut rng = Pcg64::new(0);
        let noise: Vec<f64> = (0..58 * SR + 1).map(|_| (0..12).map(|_| rng.uniform(0.0, 1.0)).sum::<f64>() - 6.0).collect(); // near normal
        let at = |t: f64| (t * SR as f64).round() as usize;
        listen(
            &stereo(58.0, |t| {
                let up = t >= 32.0;
                let high = if up { hiss * (noise[at(t)] - noise[at(t) + 1]) } else { 0.0 };
                let low = 0.35 * (2.0 * PI * 70.0 * t).sin() * if up { bass } else { 1.0 };
                if t >= 52.0 { 0.0 } else { (bed(t) + low + high) * loud(t) * if up { 1.18 } else { 1.0 } }
            }),
            true,
        )
    };
    let (lift, louder) = (song(0.05, 0.7), song(0.0, 1.0));
    let p = found(&lift, Rules::default());
    suggested_until_it_is_on_the_list(&lift, &p);
    let soft = &p.found.as_ref().unwrap()[1];
    assert!((soft.t - 32.0).abs() < 0.02 && soft.reason == Some("A lift inside a drop: soft or none"), "{soft:?}");
    assert_eq!(told(&found(&louder, Rules::default())), [(true, false)], "only louder is no drop");
    assert_eq!(told(&found(&lift, Rules { lifts: false, ..Rules::default() })), [(true, false)], "the rule is what finds it");
}

/// A note of the fill a sixteenth before the drop, in a song slow enough for the beat's grid to take sixteenths for beats: its
/// sub-bass is the drop's, a third of a second on. The drop is the hit the sub-bass comes with (The Hardest Hour 2:18.4 for 2:18.6).
#[test]
fn a_pick_up_is_not_the_drop() {
    let sixteenth = 60.0 / 96.0 / 4.0;
    let drop = sixteenth * 128.0; // 20.0 s
    let song = |fill: bool| {
        let hit =
            move |t: f64, at: f64, hz: f64, long: f64| if t >= at && t < at + 0.5 { (2.0 * PI * hz * (t - at)).sin() * (-(t - at) / long).exp() } else { 0.0 };
        listen(
            &stereo(60.0, |t| {
                let k = (t / sixteenth).floor();
                let beat = (k / 4.0).floor() * 4.0 * sixteenth;
                let loud = t >= drop && t < 45.0;
                // a beat all through, sixteenths of a drum over it (they make the grid), silence for the breath, the fill's last notes
                let quiet = (drop - 1.6..drop).contains(&t);
                let drums = if quiet || t > 52.0 { 0.0 } else { 0.5 * hit(t, beat, 110.0, 0.03) + 0.35 * hit(t, k * sixteenth, 140.0, 0.02) };
                let last = if fill { 0.9 * hit(t, drop - sixteenth, 120.0, 0.04) } else { 0.0 };
                let body = 0.3
                    * (2.0 * PI * 440.0 * t).sin()
                    * if loud {
                        1.0
                    } else if quiet {
                        0.02
                    } else {
                        0.10
                    };
                let bass = if loud { 0.55 * (2.0 * PI * 50.0 * t).sin() + 0.8 * hit(t, beat, 60.0, 0.06) } else { 0.0 };
                if t > 56.0 { 0.0 } else { drums + last + body + bass }
            }),
            true,
        )
    };
    for fill in [false, true] {
        let h = song(fill);
        let first = |rules: Rules| found(&h, rules).found.unwrap().first().map_or(f64::NAN, |s| s.t);
        let (with, without) = (first(Rules::default()), first(Rules { pickups: false, ..Rules::default() }));
        println!("fill {fill}: {with} with the rule, {without} without; the drop is at {drop}");
        assert!((with - drop).abs() < 0.03, "fill {fill}: {with}, not {drop}");
    }
}

/// {frame a ring is born on: its rows}, from the engine's own table.
fn rings(tab: &[Row]) -> BTreeMap<usize, Vec<Row>> {
    let mut born: BTreeMap<usize, Vec<Row>> = BTreeMap::new();
    for r in tab.iter().filter(|r| r[2] > 0.0) {
        born.entry(r[0] as usize).or_default().push(*r);
    }
    born
}

/// A saved time is the drop's time: 30.05 s is frame 1803 at 60 fps, not the kick at 30.0 (a hit within 70 ms used to win), and
/// frame 902 at 30. Each main drop has exactly one ring, born on its impact's frame; a soft drop none.
#[test]
fn a_saved_time_is_the_drops_own_and_its_ring_starts_on_it() {
    let auto = found(&SONG, Rules::default());
    for fps in [30, 60] {
        let f = project(&SONG, &auto, fps);
        assert!(f.drops == auto.drops && f.rings == auto.rings, "the same drops at every quality");
    }
    let cases: [(&[&str], usize, &[usize]); 9] = [
        (&["30.05"], 60, &[1803]),
        (&["30.05"], 30, &[902]),
        (&["30.02"], 60, &[1801]),
        (&["29.98"], 60, &[1799]),
        (&["45.25"], 60, &[2715]),
        (&["30.0", "30.01"], 60, &[1800, 1801]),
        (&["30.0", "30.01"], 30, &[900]),
        (&["30.01 soft", "30.0"], 30, &[900]),
        (&["30.0 soft", "35.0"], 60, &[2100]),
    ];
    for (list, fps, want) in cases {
        let f = project(&SONG, &placed(list, None), fps);
        let tab = table(&f);
        let born = rings(&tab);
        let mains: Vec<usize> = f.events.iter().filter(|e| e.2).map(|e| e.0).collect();
        assert_eq!(mains, want, "{list:?} at {fps}");
        assert_eq!(born.keys().copied().collect::<Vec<_>>(), want, "{list:?} at {fps}");
        for (&a, rows) in &born {
            assert_eq!((rows.len(), f.get("impact")[a]), (1, 1.0), "{list:?} at {fps}");
            let now = hits_at(&tab, a, fps, 0.0).1;
            assert!(now[0][0] == 0.0 && now[0][1] > 0.0, "the ring starts on the impact's frame: {:?}", now[0]);
            if !f.hits.iter().any(|h| h[0] as usize == a) {
                assert_eq!((rows[0][5], rows[0][7]), (0.0, 0.0), "no camera kick or wind-up for a ring alone");
            }
        }
        // a world's "ring_hold" keeps the newest drop's row past the ring's own life (2.25 s), once; without it, gone
        let a = want[want.len() - 1];
        let late = a + 4 * fps;
        assert!(hits_at(&tab, late, fps, 0.0).1.iter().all(|r| r[1] <= 0.0), "the drop's row is gone after its ring's life");
        let kept = hits_at(&tab, late, fps, 6.0).1;
        assert!((kept[0][0] - 4.0).abs() < 1e-6 && kept[0][1] > 0.0 && kept[1..].iter().all(|r| r[1] <= 0.0), "{:?}", &kept[..2]);
        assert_eq!(hits_at(&tab, a, fps, 6.0).1, hits_at(&tab, a, fps, 0.0).1, "and adds nothing while the ring lives");
        let plain = table(&project(&SONG, &placed(&[], None), fps));
        let kicks = |t: &[Row]| t.iter().filter(|r| r[5] > 0.0).count();
        assert_eq!(kicks(&tab), kicks(&plain), "a ring adds no kick");
    }
    // a stronger drum just before or after the mark keeps its own time and weight
    let row = |list: &[&str]| *table(&project(&SONG, &placed(list, None), 60)).iter().find(|r| r[0] == 1800.0).unwrap();
    assert_eq!(row(&["30.02"]), row(&[]));
    let off = project(&SONG, &drop_part(&SONG, None, false, None, Rules::default()), 60);
    assert!(table(&off).iter().all(|r| r[2] <= 0.0), "drops off: no ring");
}

/// A look that each main drop changes for good is told which one this is, of how many, and when the next one comes. A soft drop does not count.
#[test]
fn a_look_knows_which_main_drop_this_is() {
    let f = Features { events: vec![(600, 900, true), (1000, 1100, false), (1500, 1800, true)], ..project(&SONG, &placed(&["10"], None), 60) };
    let at = |i| drops_at(&f, i);
    assert_eq!(at(0), [0.0, 99.0, 2.0, 10.0]);
    assert_eq!(at(599)[0], 0.0);
    assert_eq!(at(600), [1.0, 0.0, 2.0, 15.0], "on the impact's own frame");
    assert_eq!(at(1000), [1.0, 400.0 / 60.0, 2.0, 500.0 / 60.0], "a soft one changes nothing");
    assert_eq!(at(1560), [2.0, 1.0, 2.0, 99.0]);
}

#[test]
fn a_mark_after_the_music_is_no_drop() {
    let last = last_start(&SONG);
    let end = SONG.n_out as i64 - 2 * 60;
    assert_eq!((frame_of(last, 60), frame_at(ms_of(last) + 1, 1000, 60)), (end - 1, end));
    assert_eq!(placed(&[&last.to_string()], None).events.len(), 1);
    assert!(placed(&[&format!("{:.3}", last + 0.001)], None).events.is_empty());
    assert_eq!(project(&SONG, &placed(&["0.001"], None), 30).events[0].0, 0, "the very first tick takes a drop");
}

/// A drop is put on a video's frame from its own count. Tick 1805 is 30.0833 s, halfway between Draft's frames 902 and 903: the
/// later one, though its millisecond (30.083) rounds down; 30.083 typed by hand is a moment before the tie: 902.
#[test]
fn exact_moments_choose_their_own_frame() {
    let exact = EXACT as i64 / RATE as i64;
    let part =
        Part { drops: vec![(30.083, 40.0)], rings: vec![30.083], events: vec![(30.083, 40.0, true)], exact: vec![(1805 * exact, 2400 * exact)], found: None };
    assert_eq!(project(&SONG, &part, 30).events, [(903, 1200, true)]);
    assert_eq!(project(&SONG, &part, 60).events, [(1805, 2400, true)]);
    let typed = placed(&["30.083"], None);
    assert_eq!((project(&SONG, &typed, 30).events[0].0, project(&SONG, &typed, 60).events[0].0), (902, 1805));
    assert_eq!((frame_at(30083, 1000, 30), frame_at(30084, 1000, 30)), (902, 903));
    // every drum hit on the frame its own count converts to, at every rate
    for fps in [24, 25, 30, 50, 60] {
        let f = project(&SONG, &placed(&[], None), fps);
        for (h, heard) in f.hits.iter().zip(&SONG.hits) {
            let q = f64::from(heard[0]).round_ties_even() as i64;
            assert_eq!(h[0] as i64, (2 * q * fps as i64 + FINE as i64) / (2 * FINE as i64), "{fps}");
        }
    }
    // a soft drop is found on its own first frame, whichever way its start was rounded: 144.867 is frame 8692 (144.8667 s), and
    // its first frame once went unsoftened, a full white flash (the owner: "extra flashy")
    let f = Features { events: vec![(7818, 8632, false), (8692, 9469, false), (9600, 10200, true)], ..project(&SONG, &typed, 60) };
    let at = [7817, 7818, 8691, 8692, 9599, 9600].map(|i| soft_drop_start(&f, i));
    assert_eq!(at, [None, Some(7818), Some(7818), Some(8692), Some(8692), None]);
}

/// Keeping the finder's drops changes nothing in the picture: the list with the snapshot of their ticks draws what the finder's
/// own analysis draws, at every rate. An edit changes only the drop edited and the one before it; main or soft changed keeps
/// the moments; a time typed by hand is the owner's, even at the very millisecond the finder showed.
#[test]
fn drops_kept_as_found_draw_what_the_finder_draws() {
    let auto = found(&SONG, Rules::default());
    let mut list = Vec::new();
    let mut kept = Kept::new();
    for f in auto.found.as_ref().unwrap().iter().filter(|f| !f.suggested) {
        list.push(if f.main { Pin::Seconds(f.t) } else { Pin::Text(format!("{:.3} soft", f.t)) });
        kept.insert(ms_of(f.t), (f.tick, f.end, f.next.map(NextStart::Tick)));
    }
    let own = drop_part(&SONG, Some(&list), true, Some(&kept), Rules::default());
    assert_eq!((&own.exact, &own.events), (&auto.exact, &auto.events));
    for fps in [24, 25, 30, 50, 60] {
        let (a, b) = (project(&SONG, &auto, fps), project(&SONG, &own, fps));
        assert!(a.events == b.events && ["drop", "impact", "build"].iter().all(|k| a.get(k) == b.get(k)), "{fps}");
        assert!(table(&a) == table(&b) && drop_mix(&a, 0.35, 12.0) == drop_mix(&b, 0.35, 12.0), "{fps}");
    }
    // two drops kept as found: each on its tick (1805 is halfway between Draft's frames 902 and 903) and to the end the finder
    // gave it
    let first = (20000, (1200, 1700, Some(NextStart::Tick(1805))));
    let kept = Kept::from([first.clone(), (30083, (1805, 2400, None))]);
    let two = placed(&["20.0", "30.083 soft"], Some(&kept));
    assert_eq!(two.exact, [(1200 * 50, 1700 * 50), (1805 * 50, 2400 * 50)]);
    for fps in [24, 25, 30, 50, 60] {
        let at = |q| frame_at(q, 60, fps) as usize;
        assert_eq!(project(&SONG, &two, fps).events, [(at(1200), at(1700), true), (at(1805), at(2400), false)]);
    }
    assert_eq!(placed(&["20.0", "30.083"], Some(&kept)).exact, two.exact, "main or soft changed: the same moments");
    let gone = placed(&["20.0"], Some(&kept)); // the one after it removed: its end worked out again
    assert!(gone.exact == placed(&["20.0"], None).exact && gone.exact[0].1 != 1700 * 50, "{:?}", gone.exact);
    let only_first = Kept::from([first]);
    let moved = placed(&["20.0", "31.0 soft"], Some(&only_first)); // the second moved by hand
    assert!(moved.exact == placed(&["20.0", "31.0 soft"], None).exact && moved.exact[1].0 == 31000 * 3, "{:?}", moved.exact);
    let typed = placed(&["20.0", "30.083 soft"], Some(&only_first)); // typed at the millisecond it showed
    assert_eq!((project(&SONG, &typed, 30).events[1].0, project(&SONG, &two, 30).events[1].0), (902, 903));
    let three = placed(&["20.0", "25.0 soft", "30.083 soft"], Some(&kept)); // one placed between: the first's end again
    assert!(three.exact[2] == two.exact[1] && three.exact[0].1 != 1700 * 50, "{:?}", three.exact);
}

/// A folder of its own for a test, and 45 s of the synthetic song in it as a file.
fn kept_song(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("waveform-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let song = dir.join("Kept Song.wav");
    waveform_media::write_wav(&song, &synth_song()[..45 * 2 * SR]).unwrap();
    (dir, song)
}

/// The snapshot as the settings keep it: its file, its drops still in the list, each tick showing as that millisecond.
#[test]
fn a_snapshot_holds_for_its_own_file_only() {
    let (dir, song) = kept_song("snapshot");
    let snap = |rate: usize| {
        let drops = serde_json::json!([{"t": 20.0, "tick": 1200, "end": 1700, "next": null}, {"t": 25.0, "tick": 1499, "end": 1600, "next": null}]);
        serde_json::json!({"found_drops": {"Kept Song": {"file": cache::file_id(&song).unwrap(), "rate": rate, "drops": drops}}})
    };
    let read = |cfg: &serde_json::Value, list: Option<&[&str]>| cache::kept_drops(&song, cfg, list.map(pins).as_deref());
    let cfg = snap(RATE);
    assert_eq!(read(&cfg, Some(&["20.0", "25.0 soft"])), Some(Kept::from([(20000, (1200, 1700, None))])), "1499 shows as 24.983");
    assert_eq!((read(&cfg, Some(&["21.0"])), read(&cfg, None), read(&snap(50), Some(&["20.0"]))), (None, None, None));
    let f = std::fs::File::options().append(true).open(&song).unwrap();
    f.set_modified(f.metadata().unwrap().modified().unwrap() + std::time::Duration::from_secs(1)).unwrap();
    assert_eq!(read(&cfg, Some(&["20.0"])), None, "the song replaced: its ticks are not this file's");
    drop(f);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Another quality or another list does not listen to a song again, and a cache that cannot be written costs only the analysis
/// again.
#[test]
#[ignore = "needs ffmpeg"]
fn the_cache_keeps_a_song_once() {
    let (dir, song) = kept_song("cache");
    let kept = cache::Cache::new(&dir);
    let first = kept.analysis(&song, 60, None, true, true, None).unwrap();
    let files = |end: &str| std::fs::read_dir(kept.analyses()).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(end)).count();
    let other = kept.analysis(&song, 30, Some(&pins(&["21.0", "25.5 soft"])), true, true, None).unwrap();
    assert_eq!((files(".bin"), files(".json"), other.events[0].0), (1, 2, 630), "listened to once, a small file per list");
    assert_eq!(kept.analysis(&song, 60, None, true, true, None).unwrap().events, first.events);
    std::fs::write(dir.join("blocked"), b"").unwrap();
    let blocked = cache::Cache::new(&dir.join("blocked")).analysis(&song, 30, None, true, true, None).unwrap();
    assert_eq!((blocked.n, &blocked.drops), (first.n.div_ceil(2), &first.drops));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Every decision about a drum hit is made once, from its own moment; a video at any rate only puts them on its frames. An
/// unknown beat is the same policy everywhere: a hit there counts as on the beat, whether the song has no steady tempo at all or
/// a stretch of a moving one has no clear beat.
#[test]
fn a_hits_weight_is_the_same_at_every_frame_rate() {
    let at = |fps: usize| project(&SONG, &placed(&[], None), fps);
    let f60 = at(60);
    let (t60, near) = (table(&f60), |a: f32, b: f32| (a - b).abs() < 1e-6);
    for fps in [24, 25, 30, 50] {
        let tab = table(&at(fps));
        assert_eq!(tab.len(), t60.len());
        for ((r, s), heard) in tab.iter().zip(&t60).zip(&SONG.hits) {
            assert!([1, 5, 6, 7].iter().all(|&k| near(r[k], s[k])), "{fps}: {r:?} {s:?}");
            assert_eq!(r[0] as i64, frames_at(heard[0] as i64, FINE, fps));
        }
    }
    let weights = |f: &Features| badge::kick_weights(f, &table(f)).into_iter().filter(|w| *w != 0.0).collect::<Vec<f32>>();
    let (a, b) = (weights(&f60), weights(&at(30)));
    assert!(a.len() == b.len() && a.iter().zip(&b).all(|(x, y)| near(*x, *y)));

    // One transient, a kick under a held bass (its punch up 25 dB and down 22, the low band hardly rising): the same weight with
    // no beat known anywhere and in a stretch of a moving tempo where no beat is clear.
    let mut f = Features {
        n: 600,
        s: vec![("bass", vec![0.8; 600])],
        hits: vec![[60.0, 0.5, 0.6, 0.0, 25.0, 22.0], [120.0, 1.0, 1.0, 1.0, 20.0, 20.0]],
        hit_ticks: vec![240, 480],
        events: Vec::new(),
        drops: Vec::new(),
        rings: Vec::new(),
        ..f60.clone()
    };
    let moving = Beats { grid: Some((0.5, 0.0, 0.5)), pieces: Some(vec![None, Some((8.0, 0.4, 0.0, 0.4))]), start: 2.0 };
    assert_eq!((moving.offset(1.0), Beats::default().offset(1.0)), (None, None));
    let zoom = [Beats::default(), moving].map(|beats| {
        f.beats = beats;
        table(&f).iter().map(|r| r[5]).collect::<Vec<f32>>()
    });
    assert!(zoom[0][0] > 0.0 && zoom[0] == zoom[1], "{zoom:?}");
}

/// Two known kicks, a quieter copy between beats, an unrelated transient and a held note that the low-end jump alone would take
/// for a kick: the badge moves for the three kicks and nothing else.
#[test]
fn the_badge_moves_for_kicks_and_their_quieter_copies_only() {
    let sweep = |s: f64| (2.0 * PI * (60.0 * s + 115.0 * 0.025 * (1.0 - (-s / 0.025).exp()))).sin() * (-s / 0.049).exp();
    let pcm = stereo(5.0, |t| {
        if t >= 4.0 {
            return (2.0 * PI * 62.0 * t).sin();
        }
        let mut x = 0.5 * (2.0 * PI * 48.0 * t).sin();
        for (at, gain) in [(1.0, 0.8), (1.5, 0.8), (2.23, 0.5)] {
            if t >= at && t < at + 0.18 {
                x += gain * sweep(t - at);
            }
        }
        if (3.0..3.18).contains(&t) {
            x += 0.6 * (2.0 * PI * 208.0 * (t - 3.0)).sin() * (-(t - 3.0) / 0.05).exp();
        }
        x
    });
    let h = Arc::new(listen(&pcm, false));
    let part = drop_part(&h, None, false, None, Rules::default());
    for fps in [30usize, 60] {
        let f = project(&h, &part, fps);
        let kick = |frame: f64, weight: f32| -> Row { [frame.round_ties_even() as f32, 0.0, 0.0, 0.0, 0.0, weight, 0.0, 0.0] };
        let tab = [kick(fps as f64, 0.8), kick(1.5 * fps as f64, 0.8), kick(4.0 * fps as f64, 0.9)];
        let (_, weights) = badge::motion(&f, &tab);
        let at: Vec<f64> = weights.iter().enumerate().filter(|w| *w.1 > 0.20).map(|(i, _)| i as f64 / fps as f64).collect();
        assert!(at.len() == 3 && at.iter().zip([1.0, 1.5, 2.23]).all(|(a, b)| (a - b).abs() <= 1.0 / fps as f64), "{at:?}");
        assert_eq!(badge::kick_weights(&f, &tab[..1]).iter().filter(|w| **w != 0.0).count(), 1, "one reference alone is not enough");
    }
}

/// Draft is 720p at 30 fps and every other quality 60, as the owner set them.
#[test]
fn the_qualities_are_the_owners() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let q = &config::load(&root, None, false).unwrap()["quality"];
    assert_eq!((&q["draft"]["width"], &q["draft"]["height"], &q["draft"]["fps"]), (&1280.into(), &720.into(), &30.into()));
    assert!(["standard", "high", "4k"].iter().all(|k| q[k]["fps"] == 60));
}

/// The bass end of the spectrum picture (spectrum::bass_apart): two bass notes are two bars with a dip between them, where one
/// window read a lump; a kick still lights them on its own frame; nothing above LOW_TOP changes; and the drop finder reads the
/// spectrum it always read.
#[test]
fn the_bass_bars_show_the_notes() {
    let note = |f: f64, t: f64| if t > 1.0 { (2.0 * PI * f * t).sin() } else { 0.0 };
    let pcm = stereo(12.0, |t| 0.25 * note(49.0, t) + 0.25 * note(65.4, t) + 0.05 * note(1000.0, t)); // G1 and C2
    let (h, centres) = (listen(&pcm, true), band_matrix(4096).1);
    let (k, plain) = (h.lows.len() / h.n_out, h.plain());
    let above = |s: &[f32]| s.chunks_exact(N_BANDS).flat_map(|r| r[k..].to_vec()).collect::<Vec<f32>>();
    assert!(plain.len() == h.spec.len() && above(&plain) == above(&h.spec) && centres[k - 2] < LOW_TOP.1 && LOW_TOP.1 <= centres[k - 1], "{k}");
    let band = |f: f64| (0..N_BANDS).min_by(|a, b| (centres[*a] - f).abs().total_cmp(&(centres[*b] - f).abs())).unwrap();
    let dip = |s: &[f32]| {
        let (row, a, b) = (&s[6 * 60 * N_BANDS..][..N_BANDS], band(49.0), band(65.4));
        1.0 - row[a + 1..b].iter().copied().fold(f32::INFINITY, f32::min) / row[a].min(row[b])
    };
    assert!(dip(&h.spec) > dip(&plain) + 0.10, "two notes must be two bars: the dip between them is {}, was {}", dip(&h.spec), dip(&plain));

    // kicks on whole seconds, over a held bass note
    let kick = |t: f64| if (1.0..8.0).contains(&t) && t.fract() < 0.25 { (2.0 * PI * 55.0 * t.fract()).sin() * (-t.fract() / 0.05).exp() } else { 0.0 };
    let h = listen(&stereo(8.0, |t| kick(t) + 0.05 * (2.0 * PI * 41.0 * t).sin()), true);
    let lows: Vec<usize> = (0..N_BANDS).filter(|b| centres[*b] < 235.0).collect();
    let plain = h.plain();
    for s in 2..7 {
        // the lows' own rise: half of it on the same frame, give or take one
        let half = |spec: &[f32]| {
            let rise: Vec<f32> = (s * 60 - 12..s * 60 + 8).map(|i| lows.iter().map(|b| spec[i * N_BANDS + b]).sum::<f32>() / lows.len() as f32).collect();
            let (lo, hi) = rise.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
            rise.iter().position(|v| *v > 0.5 * (lo + hi)).unwrap()
        };
        assert!(half(&h.spec).abs_diff(half(&plain)) <= 1, "the kick at {s} s lights the bass bars on frame {} of 20, it was {}", half(&h.spec), half(&plain));
    }
    // silence, and a sound shorter than the long window
    for quiet in [listen(&vec![0.0; 3 * SR * 2], true), listen(&pcm[..SR / 10 * 2], true)] {
        assert!(quiet.spec.iter().all(|v| v.is_finite()));
    }
}
