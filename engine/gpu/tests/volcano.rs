//! Volcano's stones and sprays on a graphics card (gpu::flights): object permanence. What is thrown flies until it lands, whole, and falls by its weight.
//! `cargo test --release -- --include-ignored`, not in CI. The same on a song of one's own: `waveform-engine dev volcano-check`.

use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use waveform_core::analysis::drops::{Rules, drop_part};
use waveform_core::analysis::listen::listen;
use waveform_core::analysis::project::{Features, project};
use waveform_core::analysis::synth_song;
use waveform_gpu::flights::{Climb, Fault, Flights, Stones, watch};

static ROOT: LazyLock<PathBuf> = LazyLock::new(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
/// The synthetic song: a kick every half second, loud from 20 to 40 s, with its only drop at 20 s, which breaks all of the summit that a song can break.
static SONG: LazyLock<Features> = LazyLock::new(|| {
    let heard = Arc::new(listen(&synth_song(), true));
    project(&heard, &drop_part(&heard, None, true, None, Rules::default()), 60)
});

/// One test at a time has the graphics card.
fn alone() -> MutexGuard<'static, ()> {
    static CARD: Mutex<()> = Mutex::new(());
    CARD.lock().unwrap_or_else(PoisonError::into_inner)
}

fn drop() -> usize {
    SONG.events.iter().find(|e| e.2).expect("the synthetic song has a main drop").0
}

/// What the stones do from just before the drop until fourteen seconds after it: looked at once for the tests that ask about it.
static STONES: LazyLock<Stones> = LazyLock::new(|| {
    let _card = alone();
    let mut w = Flights::new(&ROOT, &SONG, "volcano", 0.37, false).unwrap();
    watch(&mut w, drop() - 6, drop() + 14 * 60, |_| {}).0
});

fn says(v: &[Fault]) -> String {
    let mut v = v.to_vec();
    v.sort_by(|a, b| b.much.total_cmp(&a.much));
    let one = |f: &Fault| {
        format!("stone {} at {:.2} s ({:.1} px, {} to {}, {:.2} over the ground)", f.who, f.frame as f64 / 60.0, f.much, f.state.0, f.state.1, f.gap)
    };
    v.iter().take(6).map(one).collect::<Vec<_>>().join("; ")
}

/// The owner, 2026-12-23: "disappearing rocks, reappearing rocks", and before that "object permanence". Every stone of a break is there from the moment it leaves
/// the mountain until it lands, sinks into the lava or falls into the sea, and nothing in the air changes its way at once.
#[test]
#[ignore = "needs a graphics card"]
fn volcano_loses_no_stone() {
    let s = &*STONES;
    println!(
        "{} stones; fall by {:?}; {:.0} % of their rock lost in the air; the worst jolts: {}",
        s.flew,
        s.falls.said(),
        100.0 * s.rock_lost(),
        says(&s.jolted)
    );
    assert!(s.flew > 1000, "only {} stones flew", s.flew);
    assert!(s.vanished.is_empty(), "{} stones go out in the air: {}", s.vanished.len(), says(&s.vanished));
    assert!(s.appeared.is_empty(), "{} stones come out of nothing: {}", s.appeared.len(), says(&s.appeared));
    // (near the ground it is a bounce, and as a plate goes it must start; two pixels a frame of a 1440p picture are 120 a second)
    let high: Vec<Fault> = s.jolted.iter().filter(|f| f.gap > 0.10 && f.much > 2.0 && f.state.0 > 1.5).cloned().collect();
    assert!(high.is_empty(), "{} times a stone changes its way in the air at once: {}", high.len(), says(&high));
}

/// No stone moves before the drop, and on its very frame whole plates do.
#[test]
#[ignore = "needs a graphics card"]
fn volcano_waits_for_the_drop() {
    let _card = alone();
    let mut w = Flights::new(&ROOT, &SONG, "volcano", 0.37, false).unwrap();
    let mut flies = |i: usize| w.stones(i).iter().filter(|s| s.on).count();
    let (before, on_it) = (flies(drop() - 1), flies(drop()));
    assert_eq!(before, 0, "rock flies before the drop");
    assert!(on_it > 20, "only {on_it} stones go on the frame of the drop");
}

/// The owner, of the eighth draft: "the big stray rock at 0:56 that comes out of nowhere long after the 1st explosion [...] still going up at 0:57 and back down at
/// 1:03". Only the blast throws rock up: what comes down later slides, falls and rolls.
#[test]
#[ignore = "needs a graphics card"]
fn volcano_throws_nothing_long_after_the_blast() {
    let late = &STONES.late;
    let one = |c: &Climb| {
        let sea = if c.great { ", one for the sea" } else { "" };
        format!("stone {} ({:.3} units{sea}) goes {:.2} s after the drop and climbs {:.2} units", c.who, c.size, c.after, c.up)
    };
    assert!(late.is_empty(), "{} stones go up long after the blast: {}", late.len(), late.iter().take(6).map(one).collect::<Vec<_>>().join("; "));
}

/// The owner, 2026-12-24: "there should be actual Lava in the explosions". The lava that is thrown keeps the same rule as the stones: every lump of it flies until it comes
/// down, whole and by its weight, and none comes down on the lower slopes, where it would be larger than a house.
#[test]
#[ignore = "needs a graphics card"]
fn volcano_loses_no_lava() {
    let l = &STONES.lava;
    println!(
        "{} lumps of lava flew, {} at once; came down on rock, in lava, in the sea, into a wall: {:?}, the lowest at {:?}",
        l.flew, l.most, l.down, l.lowest
    );
    assert!(l.flew > 200 && l.down[0] + l.down[1] > 150, "only {} lumps of lava flew, and {:?} came down", l.flew, l.down);
    assert!(l.vanished.is_empty(), "{} lumps of lava go out: {}", l.vanished.len(), says(&l.vanished));
    assert!(l.jolted.is_empty(), "{} times one changes its way in the air at once: {}", l.jolted.len(), says(&l.jolted));
    assert!(l.popped.is_empty(), "{} times one changes its size at once: {}", l.popped.len(), says(&l.popped));
    assert!(l.lowest.is_none_or(|y| y > 1.2), "one comes down as low as {:?}", l.lowest);
}

/// None of the great stones that fly as far as the sea goes in without a splash.
#[test]
#[ignore = "needs a graphics card"]
fn volcano_splashes_where_a_great_stone_falls() {
    let great: Vec<_> = STONES.sunk.iter().filter(|s| s.great).collect();
    assert!(great.len() > 8, "only {} great stones reach the sea", great.len());
    let dry: Vec<_> = great.iter().filter(|s| !s.splash).map(|s| format!("stone {} at {:.2} s", s.who, s.frame as f64 / 60.0)).collect();
    assert!(dry.is_empty(), "no splash: {}", dry.join(", "));
}

/// The owner, the same day: "fountain sprays also get cut off for some reason (but not all the time)". No kind of spray loses much of its light in the air within
/// a frame.
#[test]
#[ignore = "needs a graphics card"]
fn volcano_cuts_no_spray() {
    let _card = alone();
    let from = drop();
    let mut w = Flights::new(&ROOT, &SONG, "volcano", 0.37, true).unwrap();
    let (_, kinds) = watch(&mut w, from - 60, from + 8 * 60, |_| {});
    let mut bad = Vec::new();
    for k in &kinds {
        println!("{}: {:.0} seen a frame, {} cuts, {:.2} % of its light", k.class.name, k.seen, k.cuts, 100.0 * k.cut / k.light.max(1e-9));
        bad.extend(
            k.worst
                .iter()
                .filter(|w| w.1 > 20 && w.3 > 0.10)
                .map(|w| format!("{} at {:.2} s: {} points, {:.0} % of its light", k.class.name, w.0 as f64 / 60.0, w.1, 100.0 * w.3)),
        );
    }
    assert!(bad.is_empty(), "sprays are cut in the air: {}", bad.join("; "));
}
