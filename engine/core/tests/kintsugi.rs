//! Kintsugi's sheet (core::kintsugi) without a graphics card: one seed is one sheet, a drop breaks it on its own frame at every frame
//! rate and it closes again, and both are what the Python engine made (engine\fixtures\kintsugi.json, by tools\parity\dump.py kintsugi).
//! What it looks like, and that no piece goes through another: gpu\tests\kintsugi.rs.

use std::sync::{Arc, LazyLock};

use serde_json::Value;
use waveform_core::analysis::drops::{Rules, drop_part};
use waveform_core::analysis::listen::{Heard, listen};
use waveform_core::analysis::project::{Features, project};
use waveform_core::analysis::synth_song;
use waveform_core::solid::{ROWS, State, VERTEX};
use waveform_core::{badge, kintsugi, motion};

static HEARD: LazyLock<Arc<Heard>> = LazyLock::new(|| Arc::new(listen(&synth_song(), true)));
static PYTHON: LazyLock<Value> = LazyLock::new(|| {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/kintsugi.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("fixtures/kintsugi.json")).unwrap()
});

/// The synthetic song: loud from 20 to 40 s, with its drop at 20 s.
fn song(fps: usize) -> Features {
    project(&HEARD, &drop_part(&HEARD, None, true, None, Rules::default()), fps)
}

fn timeline(f: &Features) -> Vec<State> {
    kintsugi::timeline(f, &badge::motion(f, &motion::hit_table(f, 1.0, 0.0, 0.0)).1)
}

fn numbers(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}

#[test]
fn one_seed_is_one_sheet() {
    let (a, b, c) = (kintsugi::geometry(0.37), kintsugi::geometry(0.37), kintsugi::geometry(0.71));
    assert!(a.vertices == b.vertices && a.table == b.table, "one seed gave two sheets");
    assert!(a.vertices != c.vertices, "two seeds gave one sheet");
    assert!(a.vertices.iter().chain(&a.table).all(|v| v.is_finite()));
    assert!(a.vertices.len().is_multiple_of(3 * 4 * VERTEX) && a.table.len().is_multiple_of(4 * a.width) && a.table.len() / (4 * a.width) > 4096);
    let shards = kintsugi::shards(0.37);
    assert_eq!(shards.iter().filter(|s| s.sliver).count(), 96, "a sliver for every note, the same left and right");
}

/// The room common.glsl has for what a look remembers is what the engine sends.
#[test]
fn the_shader_has_room_for_the_state() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../shaders/lib/common.glsl");
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains(&format!("uniform vec4 u_state[{ROWS}];")));
}

#[test]
fn a_drop_breaks_the_sheet_and_it_mends() {
    let mut told = Vec::new();
    for fps in [60, 30] {
        let f = song(fps);
        let (t, at) = (timeline(&f), |s: f64| (s * fps as f64).round_ties_even() as usize);
        assert_eq!(t.len(), f.n);
        assert!(t.iter().flatten().flatten().all(|v| v.is_finite()));
        let drop = f.events[0].0;
        let burst = |i: usize| t[i][0][3];
        assert!((0..drop).all(|i| burst(i) < 1e-6) && burst(drop + 1) > 0.02, "the burst is not on its drop's frame at {fps} fps");
        let x = &kintsugi::flights(&f.events, &(0..f.n).map(|i| i as f64 / fps as f64).collect::<Vec<f64>>())[0];
        let end = at(x.last + 0.1);
        assert!(end < f.n && x.go.is_finite(), "the test song leaves the pieces no time to come home");
        assert!(burst(end) < 1e-6 && t[end][8][0] == 0.0 && t[end][1][0] > 0.0 && t[end][1][0] < 2.5, "the sheet did not close after the drop");
        let turned = f64::from(t[at(x.last - 0.1)][1][3]) / std::f64::consts::TAU;
        assert!((turned - turned.round()).abs() < 1e-3, "the wheel stopped after {turned:.3} turns: the pieces came home askew");
        let (row, column) = kintsugi::MORE;
        assert!(t.iter().all(|s| (1.0..=6.0).contains(&s[row][column])));
        told.push(t);
    }
    // 30 and 60 fps tell the sheet one story
    for (r, c) in [(0, 0), (0, 2), (0, 3), (1, 2), (2, 0), (2, 1), (3, 0), (3, 1)] {
        let apart = told[0].iter().step_by(2).zip(&told[1]).map(|(x, y)| (x[r][c] - y[r][c]).abs()).fold(0.0, f32::max);
        assert!(apart < 0.12, "u_state[{r}][{c}] is {apart:.2} apart");
    }
}

/// A song that ends in its drop: the pieces stay out.
#[test]
fn a_drop_at_the_end_never_mends() {
    let mut f = song(60);
    f.events = vec![(f.events[0].0, f.n, true)];
    let t = kintsugi::timeline(&f, f.get("kick"));
    let last = t.last().unwrap();
    assert!(last[0][3] > 0.8 && last[8][0] > 0.8 && last[8][1] < 0.0, "a drop at the song's end does not break the sheet");
    assert!(t.iter().all(|s| s[8][2] > 0.0));
}

/// The shapes and the timeline Python made. Its sheet differs in a few threads of gold: which of a crack's two sides comes first hangs on
/// the last bit of a sine, which numpy rounds its own way.
#[test]
fn it_is_the_sheet_python_cut() {
    for case in PYTHON["sheets"].as_array().unwrap() {
        let seed = case["seed"].as_f64().unwrap();
        let g = kintsugi::geometry(seed);
        let (vertices, threads) = (g.vertices.chunks_exact(4 * VERTEX), g.table.chunks_exact(4 * g.width).collect::<Vec<_>>());
        assert_eq!(vertices.len(), case["vertices"].as_u64().unwrap() as usize, "seed {seed}");
        let every = case["every"].as_u64().unwrap() as usize;
        for (k, (mine, theirs)) in vertices.step_by(every).zip(case["some"].as_array().unwrap()).enumerate() {
            let apart = mine.iter().zip(numbers(theirs)).map(|(a, b)| (f64::from(*a) - b).abs()).fold(0.0, f64::max);
            assert!(apart < 1e-6, "seed {seed}: vertex {} is {apart:.1e} off", k * every);
        }
        let count = case["threads"].as_f64().unwrap();
        assert!((threads.len() as f64 - count).abs() <= 3.0, "seed {seed}: {} threads, not {count}", threads.len());
        let found = |place: &[f64]| threads.iter().any(|t| (0..4).all(|k| (f64::from(t[k]) - place[k]).abs() < 1e-5));
        let places: Vec<Vec<f64>> = case["places"].as_array().unwrap().iter().map(numbers).collect();
        let there = places.iter().filter(|p| found(p)).count();
        assert!(there * 100 >= places.len() * 97, "seed {seed}: only {there} of {} cracks are where they were", places.len());
    }
    for case in PYTHON["songs"].as_array().unwrap() {
        let (fps, every) = (case["fps"].as_u64().unwrap() as usize, case["every"].as_u64().unwrap() as usize);
        let t = timeline(&song(fps));
        assert_eq!(t.len(), case["frames"].as_u64().unwrap() as usize);
        for (k, (mine, theirs)) in t.iter().step_by(every).zip(case["some"].as_array().unwrap()).enumerate() {
            for (j, (a, b)) in mine.iter().flatten().zip(numbers(theirs)).enumerate() {
                assert!((f64::from(*a) - b).abs() < 1e-6 * b.abs().max(1.0), "{fps} fps, frame {}: u_state[{}][{}] is {a}, not {b}", k * every, j / 4, j % 4);
            }
        }
    }
}
