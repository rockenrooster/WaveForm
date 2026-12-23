//! What a look can ask of the engine beside its picture: a lens (meta "lens") and a simulation (meta "sim"), told from the test cards
//! shaders/scenes/_lens.glsl, _pond.glsl and _cloth.glsl. `cargo test --release -- --include-ignored` with a graphics card, not in CI.

use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use waveform_core::analysis::drops::{Rules, drop_part};
use waveform_core::analysis::listen::listen;
use waveform_core::analysis::project::{Features, project};
use waveform_core::analysis::synth_song;
use waveform_gpu::{Engine, Shot};

static ROOT: LazyLock<PathBuf> = LazyLock::new(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
static SONG: LazyLock<Features> = LazyLock::new(|| {
    let heard = Arc::new(listen(&synth_song(), true));
    project(&heard, &drop_part(&heard, None, true, None, Rules::default()), 30)
});
const PAL: [[f32; 3]; 5] = [[0.01, 0.01, 0.02], [0.3, 0.05, 0.02], [0.8, 0.2, 0.05], [1.0, 0.6, 0.1], [1.0, 0.9, 0.7]];

/// One test at a time has the graphics card.
fn alone() -> MutexGuard<'static, ()> {
    static CARD: Mutex<()> = Mutex::new(());
    CARD.lock().unwrap_or_else(PoisonError::into_inner)
}

type Light = Vec<[f32; 4]>;

/// What a look drew at frame i, before any post.
fn light(eng: &mut Engine, id: &str, frames: impl Iterator<Item = usize>) -> Light {
    let mut look = eng.load(id).unwrap_or_else(|e| panic!("{e}"));
    let shot = Shot { mix: 0.0, pal: &PAL, seed: 0.5, fade: 1.0, overlay: 0.0 };
    for i in frames {
        eng.draw_frame(&SONG, i, &mut look, None, None, &shot);
    }
    look.light()
}

/// The lens' card with only these of its words, and this many sub-samples.
fn card(words: &[&str], samples: usize) -> Light {
    let root = std::env::temp_dir().join(format!("waveform-lens-{}", std::process::id()));
    for dir in ["lib", "post", "scenes"] {
        let (from, to) = (ROOT.join("shaders").join(dir), root.join("shaders").join(dir));
        std::fs::create_dir_all(&to).unwrap();
        for file in std::fs::read_dir(from).unwrap().map(|f| f.unwrap().path()) {
            let name = file.file_name().unwrap().to_string_lossy().into_owned();
            if dir != "scenes" || name == "_lens.glsl" || name.starts_with("circle_") {
                std::fs::copy(&file, to.join(name)).unwrap();
            }
        }
    }
    let path = root.join("shaders/scenes/_lens.glsl");
    let (text, all) = (std::fs::read_to_string(&path).unwrap(), r#"["depth", "focus", "streaks", "sweep"]"#);
    assert!(text.contains(all));
    std::fs::write(&path, text.replace(all, &format!("{words:?}"))).unwrap();
    let drawn = light(&mut Engine::new(&root, W, H, samples).unwrap(), "_lens", std::iter::once(100));
    std::fs::remove_dir_all(&root).unwrap();
    drawn
}
const W: usize = 640;
const H: usize = 360;

/// The sum of light where `keep` says, as the shaders address the picture.
fn sum(l: &Light, keep: impl Fn(f64, f64) -> bool) -> f64 {
    let h = H as f64 / 2.0;
    let place = |k: usize| (((k % W) as f64 + 0.5) / h - W as f64 / H as f64, 1.0 - ((k / W) as f64 + 0.5) / h);
    (0..l.len()).filter(|&k| keep(place(k).0, place(k).1)).map(|k| l[k][..3].iter().map(|v| f64::from(*v)).sum::<f64>()).sum()
}

/// How far apart two pictures are where `keep` says.
fn apart(a: &Light, b: &Light, keep: impl Fn(f64, f64) -> bool) -> f64 {
    sum(&a.iter().zip(b).map(|(a, b)| std::array::from_fn(|c| (a[c] - b[c]).abs())).collect(), keep)
}

fn everywhere(_: f64, _: f64) -> bool {
    true
}

/// A look that says how far off things are ("depth") has its lights hidden by them: the ones that cross behind the ball in the middle are not seen
/// through it, those in the open sky are as they were.
#[test]
#[ignore = "needs a graphics card"]
fn lights_hide_behind_what_stands_before_them() {
    let _card = alone();
    let (open, hidden) = (card(&["streaks"], 4), card(&["streaks", "depth"], 4));
    let (ball, sky) = (|x: f64, y: f64| x.hypot(y) < 0.28, |_: f64, y: f64| y > 0.4);
    let (gone, kept) = (sum(&open, ball) - sum(&hidden, ball), apart(&open, &hidden, sky));
    println!("behind the ball: {gone:.0} gone of {:.0}; in the sky {kept:.4} of {:.0}", sum(&open, ball), sum(&open, sky));
    assert!(gone > 300.0, "the lights behind the ball shine through it");
    assert!(kept == 0.0, "a light with nothing before it was dimmed");
}

/// "focus" blurs what is off the focus and only moves light about: what is in focus stays sharp, and none is made or lost.
#[test]
#[ignore = "needs a graphics card"]
fn what_is_out_of_focus_is_blurred_and_no_light_is_lost() {
    let _card = alone();
    let (sharp, soft) = (card(&["streaks", "depth"], 4), card(&["streaks", "depth", "focus"], 4));
    let (a, b) = (sum(&sharp, everywhere), sum(&soft, everywhere));
    println!("light {a:.0} sharp, {b:.0} through the lens");
    assert!((b / a - 1.0).abs() < 0.03, "the lens made or lost light: {a} {b}");
    // the stripes' edges on the ball before the focus and on the floor in front, against those of the ball in focus
    let edges = |l: &Light, keep: &dyn Fn(f64, f64) -> bool| {
        let down: Light = (0..l.len()).map(|k| std::array::from_fn(|c| if k + W < l.len() { (l[k + W][c] - l[k][c]).abs() } else { 0.0 })).collect();
        sum(&down, keep)
    };
    let (near, middle) = (|x: f64, y: f64| (x + 0.98).hypot(y + 0.40) < 0.25, |x: f64, y: f64| x.hypot(y) < 0.28 && y.abs() > 0.1);
    let (n, m) = (edges(&soft, &near) / edges(&sharp, &near), edges(&soft, &middle) / edges(&sharp, &middle));
    println!("edges left: near {n:.2}, in focus {m:.2}");
    assert!(n < 0.35 && m > 0.7, "near {n:.2}, in focus {m:.2}"); // (a ball in focus is a little out of it where it is nearest)
}

/// "streaks": with one sub-sample a quick light is drawn as the way it flew, with the light it has as a point, and comes nearer to what very many
/// sub-samples show than a point does. "sweep" does the same for a floor that runs past.
#[test]
#[ignore = "needs a graphics card"]
fn what_is_quick_is_drawn_as_its_way() {
    let _card = alone();
    let flight = |x: f64, y: f64| x.abs() > 0.36 && x.abs() < 0.8 && y > -0.05 && y < 0.25; // both sides of the ball in the middle
    // (out of focus a disc hides most of the way it went by itself)
    for (words, nearer) in [(vec!["depth", "streaks"], 0.5), (vec!["depth", "streaks", "focus"], 0.9)] {
        let points: Vec<&str> = words.iter().copied().filter(|w| *w != "streaks").collect();
        let (true_, points, ways) = (card(&words, 48), card(&points, 1), card(&words, 1));
        let (a, b) = (sum(&points, flight), sum(&ways, flight));
        let (p, w) = (apart(&points, &true_, flight), apart(&ways, &true_, flight));
        println!("{words:?}: light {a:.0} as points, {b:.0} as ways; {p:.0} and {w:.0} from the truth");
        assert!((b / a - 1.0).abs() < 0.03 && w < nearer * p, "light {a} {b}, off by {p} {w}");
    }
    let floor = |x: f64, y: f64| y < -0.55 && x > -0.2;
    let (true_, still, swept) = (card(&["depth"], 48), card(&["depth"], 2), card(&["depth", "sweep"], 2));
    let (p, w) = (apart(&still, &true_, floor), apart(&swept, &true_, floor));
    println!("the floor: {p:.0} from the truth, {w:.0} swept");
    assert!(w < 0.7 * p, "the floor is off by {p} and {w}");
}

/// A word that is none of the lens' is refused, by name.
#[test]
#[ignore = "needs a graphics card"]
fn a_lens_is_asked_for_by_its_words() {
    let _card = alone();
    let e = std::panic::catch_unwind(|| card(&["bokeh"], 1)).unwrap_err();
    assert!(e.downcast_ref::<String>().unwrap().contains("\"bokeh\""));
}

/// The state of a simulation at a frame is the song's up to it: come to frame by frame as a video does, at once as a still does, or back from
/// further on as the app does, the picture is the same to the bit. And it moves, and stays whole.
#[test]
#[ignore = "needs a graphics card"]
fn a_still_is_the_videos_frame() {
    let _card = alone();
    for id in ["_pond", "_cloth"] {
        let mut eng = Engine::new(&ROOT, 320, 180, 2).unwrap();
        let video = light(&mut eng, id, 0..=250);
        let still = light(&mut eng, id, std::iter::once(250));
        let back = light(&mut eng, id, [400, 100, 250].into_iter());
        assert!(video == still, "{id}: a still is not the video's frame");
        assert!(video == back, "{id}: a frame come back to is not the video's");
        let later = light(&mut eng, id, std::iter::once(262));
        assert!(video != later && later.iter().flatten().all(|v| v.is_finite()), "{id} stands still");
        let rich = later.iter().map(|p| f64::from(p[0])).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
        assert!(rich.1 > 2.0 * rich.0 + 0.05, "{id} shows nothing: {rich:?}");
    }
}
