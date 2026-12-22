//! Kintsugi on a graphics card (shaders\scenes\kintsugi.glsl, gpu::solid): whole, its sheet has no gap anywhere; a drop opens it; a
//! frame is the same whatever was drawn before it; the badge stays clean; no piece goes through another, and once thrown none moves
//! with a jolt. `cargo test --release -- --include-ignored`, not in CI. What the song does to the sheet is in core\tests\kintsugi.rs.

use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use waveform_core::analysis::drops::{Rules, drop_part};
use waveform_core::analysis::listen::listen;
use waveform_core::analysis::project::{Features, project};
use waveform_core::analysis::synth_song;
use waveform_core::colors::hex_to_linear;
use waveform_core::{np, scenes};
use waveform_gpu::sheet::{PX, Sheet, flights};
use waveform_gpu::{Engine, Shot};

static ROOT: LazyLock<PathBuf> = LazyLock::new(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));

/// The synthetic song, with its drop at 20 s, at each frame rate.
fn songs() -> [Features; 2] {
    let heard = Arc::new(listen(&synth_song(), true));
    [60, 30].map(|fps| project(&heard, &drop_part(&heard, None, true, None, Rules::default()), fps))
}

fn mean(v: impl Iterator<Item = f32>) -> f64 {
    let all: Vec<f64> = v.map(f64::from).collect();
    all.iter().sum::<f64>() / all.len() as f64
}

/// One test: the graphics card has one user at a time.
#[test]
#[ignore = "needs a graphics card"]
fn the_sheet_is_whole_opens_and_holds_together() {
    let songs = songs();
    let named = scenes::palette_hex(&ROOT).unwrap();
    let pal: Vec<[f32; 3]> = named.iter().find(|p| p.0 == "static").unwrap().1.iter().map(|h| hex_to_linear(h)).collect();
    let (w, h) = (480, 270);
    // how far a pixel is from the middle, in half heights
    let far = |k: usize| ((k % w) as f64 - 239.5).hypot((k / w) as f64 - 134.5) / 135.0;
    for f in &songs {
        let mut eng = Engine::new(&ROOT, w, h, 2).unwrap();
        let (mut scene, mut ring) = (eng.load("kintsugi").unwrap(), eng.load("circle_none").unwrap());
        // the look's own light, and how much of each pixel its pieces cover
        let mut draw = |i: usize| -> (Vec<[f32; 4]>, Vec<f32>) {
            eng.frame(f, i, &mut scene, None, Some(&mut ring), &Shot { mix: 0.0, pal: &pal, seed: 0.37, fade: 1.0, overlay: 0.0 });
            (scene.light(), scene.solids().unwrap().iter().map(|p| p[3]).collect())
        };
        let outside = |v: &[f32]| -> Vec<f32> { v.iter().enumerate().filter(|(k, _)| far(*k) > 0.40).map(|(_, v)| *v).collect() };
        let at = f.events[0].0 + f.fps * 3 / 2;
        let whole = outside(&draw(f.fps / 2).1);
        assert!(whole.iter().all(|c| *c > 0.999), "the sheet has a gap before anything broke it");
        let (lit, cover) = draw(at);
        assert!(lit.iter().flatten().all(|v| v.is_finite() && *v >= 0.0));
        let open = 1.0 - mean(outside(&cover).into_iter());
        assert!(open > 0.15 && open < 0.85, "{open:.2} of the frame is open in a drop");
        assert!(lit.iter().enumerate().all(|(k, p)| far(k) >= 0.28 || p[3] > 0.88), "a piece hides the badge");
        draw(0);
        let again = draw(at).0;
        let same = |a: f32, b: f32| (a - b).abs() <= 0.003 + 0.03 * b.abs();
        assert!(again.iter().flatten().zip(lit.iter().flatten()).all(|(a, b)| same(*a, *b)), "a frame depends on the one drawn before it");
    }

    let f = &songs[0];
    let x = &flights(f)[0];
    let mut sheet = Sheet::new(&ROOT, f, 0.82).unwrap(); // two of its first cracks once crossed
    let frame = |t: f64| (t * 60.0).round_ties_even() as usize;
    let moments: Vec<f64> = [0.5, x.a + 0.4, x.a + 4.0, x.a + 11.0].into_iter().chain(np::linspace(x.go, x.last, 7)).collect();
    for seed in [0.82, 0.11, 0.37] {
        sheet.cut(seed).unwrap();
        for &t in &moments {
            let places = sheet.places(frame(t));
            assert_eq!(places.len(), sheet.pieces.shards.len());
            // 7 px: side by side in the sheet they meet a little, down in the crack
            let c = sheet.pieces.touching(&places, 0.010, t > 1.0);
            assert!(c.is_empty(), "seed {seed}: {} pairs of pieces go through each other at {t:.2} s, {:.0} px deep", c.len(), PX * c[0].deep);
        }
    }
    let first = frame(x.a + 0.5);
    let pace = sheet.pace(first, frame(x.last + 0.2));
    let (k, jolt) = pace.iter().enumerate().fold((0, 0.0), |a, (k, p)| if p.1 > a.1 { (k, p.1) } else { a });
    assert!(jolt < 6.0, "a piece changes its pace by {jolt:.1} px in one frame at {:.2} s", (first + k) as f64 / 60.0);
    assert!(pace.last().unwrap().0 < 1.5, "the pieces are not still when they are home");
}
