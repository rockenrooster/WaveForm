//! The looks on a graphics card: every scene compiles and keeps its promises about the disc, the cover, the badge's equalizer,
//! the particles and Voltage's strikes. `cargo test --release -- --include-ignored` on a machine with a graphics card, not in CI.

use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use waveform_core::analysis::drops::{Rules, drop_part};
use waveform_core::analysis::listen::{Heard, listen};
use waveform_core::analysis::project::{Features, project};
use waveform_core::analysis::{N_BANDS, synth_song};
use waveform_core::colors::{self, hex_to_linear};
use waveform_core::rng::Pcg64;
use waveform_core::{motion, scenes, voltage};
use waveform_gpu::{Engine, React, Scene, Shot, badge_px, cover_px};
use waveform_image::cover::{self, Dress, Memo, Sprite};
use waveform_image::file;
use waveform_image::pil::Img;

static ROOT: LazyLock<PathBuf> = LazyLock::new(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
static HEARD: LazyLock<Arc<Heard>> = LazyLock::new(|| Arc::new(listen(&synth_song(), true)));

/// One test at a time has the graphics card.
fn alone() -> MutexGuard<'static, ()> {
    static CARD: Mutex<()> = Mutex::new(());
    CARD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The synthetic song: loud from 20 to 40 s, with its drop at 20 s.
fn song(fps: usize) -> Features {
    project(&HEARD, &drop_part(&HEARD, None, true, None, Rules::default()), fps)
}

fn palette(name: &str) -> Vec<[f32; 3]> {
    let all = scenes::palette_hex(&ROOT).unwrap();
    all.iter().find(|p| p.0 == name).unwrap().1.iter().map(|h| hex_to_linear(h)).collect()
}

fn engine(w: usize, h: usize, samples: usize) -> Engine {
    Engine::new(&ROOT, w, h, samples).unwrap()
}

fn flat(rgb: [u8; 3], side: usize) -> Img {
    Img::new(side, side, 3, &rgb)
}

/// A picture, addressed as the shaders address it: the middle is (0, 0), y goes up, the frame is 2 high.
struct Picture {
    w: usize,
    h: usize,
    px: Vec<[f64; 3]>,
}

impl Picture {
    fn place(&self, i: usize) -> (f64, f64) {
        let (w, h) = (self.w as f64, self.h as f64);
        (((i % self.w) as f64 + 0.5 - w / 2.0) / (h / 2.0), (h / 2.0 - (i / self.w) as f64 - 0.5) / (h / 2.0))
    }

    /// The mean of all three channels where `keep` says.
    fn mean(&self, keep: impl Fn(f64, f64) -> bool) -> f64 {
        let here: Vec<f64> = (0..self.px.len()).filter(|&i| keep(self.place(i).0, self.place(i).1)).flat_map(|i| self.px[i]).collect();
        here.iter().sum::<f64>() / here.len() as f64
    }

    fn at(&self, x: f64, y: f64) -> [f64; 3] {
        let h = self.h as f64 / 2.0;
        self.px[(h - y * h) as usize * self.w + (self.w as f64 / 2.0 + x * h) as usize]
    }

    /// How red it is, red past the brighter of the other two: all of it, and the reddest three pixels of a thousand (a cover that is a small thing in the picture).
    fn redness(&self) -> [f64; 2] {
        let mut red: Vec<f64> = self.px.iter().map(|p| (p[0] - p[1].max(p[2])).max(0.0)).collect();
        red.sort_by(|a, b| b.total_cmp(a));
        [red.len(), red.len() * 3 / 1000].map(|n| red[..n].iter().sum::<f64>() / n as f64)
    }
}

/// Frame i of a scene as a video shows it.
fn frame(eng: &mut Engine, f: &Features, i: usize, scene: &mut Scene, ring: Option<&mut Scene>, pal: &[[f32; 3]], seed: f64) -> Picture {
    let px = eng.frame(f, i, scene, None, ring, &Shot { mix: 0.0, pal, seed, fade: 1.0, overlay: 0.0 });
    Picture { w: eng.w, h: eng.h, px: px.chunks_exact(3).map(|p| [p[0], p[1], p[2]].map(f64::from)).collect() }
}

/// Every scene file compiles, the hidden ones too, and every listed one draws a picture; its alpha says how much of the disc
/// shows. A world that carries the cover in its own picture really shows it.
#[test]
#[ignore = "needs a graphics card"]
fn every_scene_compiles_and_shows_the_cover() {
    let _card = alone();
    let (f, pal) = (song(30), palette("static"));
    let mut eng = engine(320, 180, 1);
    let man = scenes::manifest(&ROOT).unwrap();
    let i = 21 * 30; // one second into the synthetic drop
    let mut own = Vec::new();
    for id in scenes::scene_files(&ROOT, true) {
        let mut sc = eng.load(&id).unwrap_or_else(|e| panic!("{e}"));
        let Some(meta) = man.get(&id) else { continue };
        for j in i - 30..i {
            frame(&mut eng, &f, j, &mut sc, None, &pal, 0.5); // some history for feedback scenes
        }
        let shown = frame(&mut eng, &f, i, &mut sc, None, &pal, 0.5);
        let [x0, y0, r0] = if sc.moves() { eng.disc } else { sc.disc };
        assert!(x0.abs() < 1.7 && y0.abs() < 0.9 && r0 > 0.08 && r0 < 0.6, "{id}: its disc is off the frame");
        let mean = shown.mean(|_, _| true);
        assert!(mean > 1.0 && mean < 200.0, "{id}: the frame is black or blown out ({mean:.1})");
        if sc.feedback() || !["main", "pick", "test", "optin"].iter().any(|r| meta.has_role(r)) {
            continue;
        }
        let seen: Vec<f64> = sc.light().iter().map(|p| f64::from(p[3])).collect();
        let (least, most) = seen.iter().fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(least > -0.01 && most < 1.01, "{id}: alpha must be 0..1, is {least:.2}..{most:.2}");
        if meta.str("cover") == "world" {
            // no disc, no ring, no sprite, anywhere
            assert!(most == 0.0 && sc.rings == ["none"], "{id}: a \"cover\": \"world\" scene returns alpha 0 everywhere and takes no ring");
            own.push((id, shown.redness()));
        } else {
            let disc: Vec<f64> = (0..seen.len()).filter(|&k| (shown.place(k).0 - x0).hypot(shown.place(k).1 - y0) < r0).map(|k| seen[k]).collect();
            let share = disc.iter().sum::<f64>() / disc.len() as f64;
            assert!(share >= 0.88, "{id}: only {:.0} % of the cover is visible", 100.0 * share);
        }
    }
    assert!(!own.is_empty(), "expected at least one scene with \"cover\": \"world\"");
    eng.set_art(&flat([255, 0, 0], 64)).unwrap();
    for (id, bare) in own {
        let mut sc = eng.load(&id).unwrap();
        let red = (i - 30..=i).map(|j| frame(&mut eng, &f, j, &mut sc, None, &pal, 0.5)).last().unwrap().redness();
        // (these colours are strange to a red cover, and what a look lights by it has the palette's then: but the cover itself is there)
        assert!(red[0] > bare[0] + 1.0 || red[1] > bare[1] + 25.0, "{id}: a pure red cover does not redden it ({bare:.1?} -> {red:.1?})");
    }

    // the ring layer hides the world inside its disc (where the cover goes) and adds light around it
    let (mut bg, mut ring) = (eng.load("eclipse").unwrap(), eng.load("circle_bars").unwrap());
    let [x0, y0, _] = bg.disc;
    let plain = frame(&mut eng, &f, i, &mut bg, None, &pal, 0.5);
    let both = frame(&mut eng, &f, i, &mut bg, Some(&mut ring), &pal, 0.5);
    assert!(both.at(x0, y0).iter().all(|c| *c < 40.0) && plain.mean(|_, _| true) > 1.0, "the disc is dark until the cover is laid in");
    let changed = both.px.iter().zip(&plain.px).map(|(a, b)| (0..3).map(|c| (a[c] - b[c]).abs()).sum::<f64>() / 3.0).sum::<f64>() / both.px.len() as f64;
    assert!(changed > 2.0, "the ring layer changed nothing");
}

/// _disctest: disc [0.5, 0.2, 0.2], a band (x 0.52..0.62, above y -0.12) with visibility 0, a mirrored disc_art below. A pure red
/// cover sits at the disc, follows the pulse, vanishes behind the band and shows (mirrored) in the reflection.
#[test]
#[ignore = "needs a graphics card"]
fn the_cover_sits_in_the_disc_and_nowhere_else() {
    let _card = alone();
    let (f, pal) = (song(30), palette("static"));
    let mut eng = engine(640, 360, 1);
    let (mut t, mut ring) = (eng.load("_disctest").unwrap(), eng.load("circle_bars").unwrap());
    let red = flat([255, 0, 0], 64);
    eng.set_art(&red).unwrap();
    eng.set_cover(Some(&Sprite { img: cover::sprite(&red, cover_px(360, &[t.disc]), 0.3), badge_light: 0, meter: None, wrap: false })).unwrap();
    let px = frame(&mut eng, &f, 21 * 30, &mut t, Some(&mut ring), &pal, 0.5);
    let red_at = |x, y| matches!(px.at(x, y), [r, g, b] if r > 150.0 && g < 90.0 && b < 90.0);
    assert!(red_at(0.40, 0.20) && red_at(0.45, 0.30), "the cover must sit at the disc: {:?}", px.at(0.40, 0.20));
    assert!(!red_at(0.0, 0.0) && !red_at(0.5, 0.48), "the cover must not spill past its disc");
    assert!(!red_at(0.57, 0.20), "visibility 0 must hide the cover: {:?}", px.at(0.57, 0.20));
    let hidden: f64 = px.at(0.57, 0.45).iter().sum(); // the band's own blue plus the bloom of the rings beside it is 210 to 300; a ring bar over 500
    assert!(hidden < 380.0, "visibility 0 must hide the ring layer: {hidden}");
    let below = px.at(0.40, -0.44);
    assert!(below[0] > below[1] + 20.0, "disc_art must reflect the cover: {below:?}");
    assert!(eng.disc[..2] == [0.5, 0.2] && eng.disc[2] > 0.2 && eng.disc[2] < 0.23, "{:?}", eng.disc);
}

/// Two banks of printed LEDs, light on dark or dark on light: a badge with an equalizer.
fn printed(ground: u8, bank: u8) -> Img {
    let mut img = flat([ground; 3], 512);
    for top in [120usize, 304] {
        for y in top..=top + 88 {
            let v = if (y - top) % 8 < 2 { 0 } else { bank };
            img.px[(y * 512 + 200) * 3..(y * 512 + 313) * 3].fill(v);
        }
    }
    img
}

/// The sprite a look gets with this badge picture in its middle.
fn with_badge(scene: &Scene, picture: &Path, h: usize, equalizer: bool) -> Arc<Sprite> {
    laid(scene, picture, h, equalizer, false)
}

/// The same, laid round the look's own body when `wrap` says so.
fn laid(scene: &Scene, picture: &Path, h: usize, equalizer: bool, wrap: bool) -> Arc<Sprite> {
    let path = picture.to_string_lossy();
    let dress = Dress {
        root: &ROOT,
        meta: &scene.meta,
        palette: "emblem",
        px: badge_px(h, &[scene.disc], &scene.meta, wrap),
        colors: None,
        badge: "",
        tuned: false,
        disc: Some(&path),
        equalizer,
        wrap,
        fit: 0.0,
        badge_recolor: true,
        cover_recolor: false,
    };
    dress.dress(&Arc::new(flat([200, 30, 30], 200)), &mut Memo::default()).unwrap().1
}

/// The meter's LEDs as the shader lays them (default_v4.glsl, meter): 27 columns, as many bars as the print has.
mod led {
    pub const PITCH: f64 = 0.0615;
    pub const STEP: f64 = 0.0302;
    pub const ROWS: i64 = 18;
    pub const COLS: i64 = 13;
    pub const HALF: (f64, f64) = (0.350, 0.400);
    pub const RAIL: [f64; 2] = [0.127, 0.165];
    pub const FIRST: f64 = 0.006;
    pub const RING: f64 = 0.89;

    /// The rows of a column that fit under the badge's ring.
    pub fn room(col: i64) -> i64 {
        let x = (col.abs() as f64 + HALF.0) * PITCH;
        ROWS.min((((RING * RING - x * x).sqrt() - RAIL[1] - FIRST) / STEP).floor() as i64)
    }

    /// Its pixels (rows, columns) in a w x h frame with a disc of r pixels: its inside, the soft border left out (grow -1), or
    /// with `grow` pixels round it.
    pub fn pixels(col: i64, row: i64, lower: usize, r: f64, (w, h): (usize, usize), grow: f64) -> [std::ops::Range<usize>; 2] {
        let half = HALF.0 * PITCH * r + grow;
        let from = (RAIL[lower] + FIRST + (row as f64 + 0.5 - HALF.1) * STEP) * r - grow;
        let to = (RAIL[lower] + FIRST + (row as f64 + 0.5 + HALF.1) * STEP) * r + grow;
        let (mid_y, x) = (h as f64 / 2.0, w as f64 / 2.0 + col as f64 * PITCH * r);
        let (y0, y1) = if lower == 1 { (mid_y + from, mid_y + to) } else { (mid_y - to, mid_y - from) };
        [y0.ceil() as usize..y1.floor() as usize + 1, (x - half).ceil() as usize..(x + half).floor() as usize + 1]
    }
}

/// A badge's printed equalizer plays the music in every Default look, only for a song whose colours have it play, and never in a
/// world. Its bars are the shader's own LEDs on a plate over the printed ones. The owner, 2026-12-14: a bar's height must not stop
/// where the printed bar did, and no light in a bar's empty part ("thin needles of light"). On a dark badge all the light in the
/// disc is the meter's: at full level every column is lit as far as it fits under the badge's ring, each column is lit from the
/// bottom up with at most one LED coming on at its top, and nothing is lit outside those LEDs but their own small glow.
#[test]
#[ignore = "needs a graphics card"]
fn the_badges_equalizer_plays_and_only_its_leds_light() {
    let _card = alone();
    let (w, h, pal) = (1920usize, 1080usize, palette("static"));
    let dir = std::env::temp_dir().join(format!("waveform-meter-{}", std::process::id()));
    let (light, dark) = (dir.join("light.png"), dir.join("dark.png"));
    file::save(&light, &printed(146, 146)).unwrap();
    file::save(&dark, &printed(0, 200)).unwrap();
    assert!(cover::has_equalizer(&ROOT, &light.to_string_lossy()) && !cover::has_equalizer(&ROOT, ""));

    let mut eng = engine(w, h, 1);
    // no zoom on the kick: the grid stands where the disc is; and no notes standing out: the levels are the ones given here
    eng.react = React { camera: 0.0, voice: 0.0, ..React::default() };
    eng.cover_haze = 0.0; // the picture's bloom over the badge is not the meter's
    let mut ring = eng.load("circle_none").unwrap();
    let ocean = eng.load("ocean").unwrap();
    assert_eq!(with_badge(&ocean, &light, h, true).badge_light, 0, "a world's badge never plays");
    let mut f = song(30);
    let cells: Vec<(usize, i64, i64)> = (0..2)
        .flat_map(|lower| (-led::COLS..=led::COLS).flat_map(move |col| (0..led::room(col)).map(move |row| (lower, col, row))))
        .filter(|&(lower, col, row)| !(lower == 1 && (col == 4 || col == 5) && row < 3)) // the wordmark's tail passes in front of these
        .collect();
    assert_eq!((0..=led::COLS).map(led::room).collect::<Vec<_>>(), [18, 18, 18, 18, 18, 18, 18, 18, 18, 16, 14, 12, 9, 5]);
    let columns = led::COLS as usize + 1;
    let ramp = |from: f64, to: f64| (0..columns).map(|c| from + (to - from) * c as f64 / led::COLS as f64).collect::<Vec<f64>>();
    let mut rng = Pcg64::new(7);
    let mut tests = vec![ramp(0.2, 1.0), ramp(1.0, 0.2), (0..columns).map(|c| (c % 2) as f64).collect(), (0..columns).map(|c| 1.0 - (c % 2) as f64).collect()];
    tests.extend((0..4).map(|_| (0..columns).map(|_| rng.uniform(0.0, 1.0)).collect::<Vec<f64>>()));

    for id in ["default_v4", "emblem", "default_v2", "default_v3"] {
        let mut look = eng.load(id).unwrap();
        let quiet = with_badge(&look, &light, h, false).badge_light;
        assert_eq!((with_badge(&look, &light, h, true).badge_light, quiet), (2, u8::from(id == "default_v4")), "{id}: not chosen, only Glasswing's own light");
        eng.set_cover(Some(&with_badge(&look, &dark, h, true))).unwrap();
        // the frame with each column's band at its level, flat in time: the brightest channel, 0..255
        let mut shot = |eng: &mut Engine, levels: &[f64]| -> Vec<f64> {
            let band = |b: usize| {
                let at = ((b as f64 / 127.0 - 0.085) / 0.803 * led::COLS as f64).clamp(0.0, led::COLS as f64);
                let k = (at as usize).min(columns - 2);
                (levels[k] + (levels[k + 1] - levels[k]) * (at - k as f64)) as f32
            };
            let row: Vec<f32> = (0..N_BANDS).map(band).collect();
            let heard = Arc::make_mut(&mut f.heard);
            heard.spec = row.repeat(heard.n_out);
            f.id += 1 << 40; // another song to the engine: it keeps what it made of one
            frame(eng, &f, 21 * 30, &mut look, Some(&mut ring), &pal, 0.5).px.iter().map(|p| p[0].max(p[1]).max(p[2])).collect()
        };
        let zero = shot(&mut eng, &vec![0.0; columns]);
        let above = |v: Vec<f64>| v.iter().zip(&zero).map(|(a, b)| a - b).collect::<Vec<f64>>();
        let on = above(shot(&mut eng, &vec![1.0; columns]));
        let r = eng.disc[2] * h as f64 / 2.0; // the disc's radius in pixels, this frame
        let pixels = |col, row, lower, grow| {
            let [ys, xs] = led::pixels(col, row, lower, r, (w, h), grow);
            ys.flat_map(move |y| xs.clone().map(move |x| y * w + x))
        };
        for &(lower, col, row) in &cells {
            // full: every LED a column has is lit, at any height, and brighter than unlit even on the rail, in the rail's glow
            let least = pixels(col, row, lower, -1.0).map(|i| on[i]).fold(f64::MAX, f64::min);
            assert!(least > if row >= 2 { 30.0 } else { 12.0 }, "{id}: at full level column {col} is dark in row {row}");
        }
        let mut last = 0;
        for levels in &tests {
            let img = above(shot(&mut eng, levels));
            let mut lit = vec![false; w * h];
            for (col, row) in [4, 5].into_iter().flat_map(|c| (0..3).map(move |r| (c, r))) {
                pixels(col, row, 1, 6.0).for_each(|i| lit[i] = true); // behind the wordmark's tail: not weighed either way
            }
            let mut tops = std::collections::BTreeMap::<(usize, i64), String>::new();
            for &(lower, col, row) in &cells {
                let (mut most, mut sum, mut full) = (0.0f64, 0.0, 0.0);
                for i in pixels(col, row, lower, -1.0) {
                    (most, sum, full) = (most.max(img[i]), sum + img[i], full + on[i]);
                }
                let state = if most <= 2.0 {
                    '0'
                } else if sum > 0.9 * full {
                    '2'
                } else {
                    '1'
                };
                tops.entry((lower, col)).or_default().push(state);
                if state != '0' {
                    pixels(col, row, lower, 6.0).for_each(|i| lit[i] = true);
                }
            }
            for ((_, col), states) in &tops {
                let s = states.trim_end_matches('0');
                let ones = s.matches('1').count();
                let one = !s.contains('0') && s.trim_end_matches('1').trim_matches('2').is_empty() && ones <= 1 + usize::from(s.starts_with('1'));
                assert!(one, "{id}: column {col} is not lit from the bottom up with one LED coming on: {states}");
            }
            for col in 1..led::COLS {
                assert_eq!(tops[&(0, col)], tops[&(0, -col)], "{id}: a bar's count never depends on its neighbours'");
            }
            let in_disc = |i: usize| ((i % w) as f64 + 0.5 - w as f64 / 2.0).hypot((i / w) as f64 + 0.5 - h as f64 / 2.0) < 0.93 * r;
            let stray = (0..w * h).filter(|&i| !lit[i] && in_disc(i)).map(|i| img[i]).fold(0.0, f64::max);
            assert!(stray <= 3.0, "{id}: light outside the lit LEDs and their glow: {stray:.0} of 255");
            last = tops.values().map(|s| s.trim_end_matches('0').len()).sum();
        }
        assert!(last > 100, "{id}: the last spectrum lit hardly anything");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A song's own cover fit, vignette and cover brightness (the Appearance sheet). Fit 0, vignette 1 and brightness 1 are the looks
/// as they were made, to the bit. Fit 1 shows the whole cover with dark sides. The vignette darkens the picture's edges more or
/// less, and never its middle. The brightness lights the cover behind a channel look, and leaves a world that does not spread the
/// cover alone.
#[test]
#[ignore = "needs a graphics card"]
fn the_songs_own_fit_vignette_and_brightness_reach_the_picture() {
    let _card = alone();
    let (f, pal) = (song(30), palette("static"));
    let (i, sq) = (21 * 30, flat([200, 60, 30], 900));
    let mut eng = engine(480, 270, 1);
    eng.set_art(&sq).unwrap();
    let mut crystal = eng.load("crystal").unwrap();
    let mut draw = |eng: &mut Engine, fit: f64, vignette: f64| {
        (eng.cover_fit, eng.vignette) = (fit, vignette);
        let shown = frame(eng, &f, i, &mut crystal, None, &pal, 0.37);
        (crystal.light(), shown)
    };
    let ((w0, plain), (w1, _)) = (draw(&mut eng, 0.0, 1.0), draw(&mut eng, 1.0, 1.0));
    assert!(draw(&mut eng, 0.0, 1.0).0 == w0, "the same frame twice");
    let strip = |w: &[[f32; 4]]| (120..150).flat_map(|y| (80..100).map(move |x| y * 480 + x)).map(|k| f64::from(w[k][0])).sum::<f64>() / 600.0;
    assert!(strip(&w0) - strip(&w1) > 0.003, "cover_stage keeps the cover off its sides");
    let (dark, none) = (draw(&mut eng, 0.0, 2.0).1, draw(&mut eng, 0.0, 0.0).1);
    let corner = |p: &Picture| p.mean(|x, y| x < -1.6 && y > 0.82);
    let middle = |p: &Picture| p.mean(|x, y| x.abs() < 0.04 && y.abs() < 0.04);
    assert!(corner(&none) > corner(&plain) + 2.0 && corner(&dark) < corner(&plain) - 2.0, "the vignette");
    assert!((middle(&dark) - middle(&plain)).abs() < 1.5 && (middle(&none) - middle(&plain)).abs() < 1.5, "the middle");

    let behind = cover::backdrop(&sq, &cover::palette(&sq), 0.25, 0.0);
    for (id, art) in [("emblem", &behind), ("nebula", &sq)] {
        let mut eng = engine(480, 270, 1);
        eng.set_art(art).unwrap();
        let mut look = eng.load(id).unwrap();
        let mut lit = |k: f64| {
            eng.cover_light = k;
            frame(&mut eng, &f, i, &mut look, None, &pal, 0.37)
        };
        let one = lit(1.0);
        assert!(lit(1.0).px == one.px, "{id}: the same frame twice");
        if id == "emblem" {
            let round = |p: &Picture| p.mean(|x, y| x.hypot(y) > 0.74); // round the badge, where the cover shows
            let (low, high) = (round(&lit(0.5)), round(&lit(1.5)));
            assert!(low < round(&one) - 1.0 && high > round(&one) + 1.0, "{id}: brightness {low:.1} {:.1} {high:.1}", round(&one));
        } else {
            assert!(lit(2.0).px == one.px, "{id}: a world without the cover behind keeps its light");
        }
    }
}

/// Largest difference of the light (not the alpha) between two pictures of one size, where `keep` says; and the mean.
fn apart(a: &[[f32; 4]], b: &[[f32; 4]], w: usize, h: usize, keep: impl Fn(f64) -> bool) -> (f64, f64) {
    let far = |i: usize| (((i % w) as f64 + 0.5 - w as f64 / 2.0).hypot((i / w) as f64 + 0.5 - h as f64 / 2.0)) / (h as f64 / 2.0);
    let all: Vec<f64> = (0..a.len()).filter(|&i| keep(far(i))).flat_map(|i| (0..3).map(move |c| f64::from(a[i][c] - b[i][c]))).collect();
    (all.iter().fold(0.0, |m, v| m.max(v.abs())), all.iter().sum::<f64>() / all.len() as f64)
}

fn near(a: &[[f32; 4]], b: &[[f32; 4]]) -> bool {
    a.iter().flatten().zip(b.iter().flatten()).all(|(x, y)| (x - y).abs() <= 0.002 + 0.02 * y.abs())
}

/// A second draw adds light in the same coordinate system. It cannot touch the badge or the visibility, or depend on which frame
/// was drawn last.
#[test]
#[ignore = "needs a graphics card"]
fn particles_light_the_field_and_never_the_badge() {
    let _card = alone();
    let (f, pal) = (song(30), palette("static"));
    let mut eng = engine(480, 270, 2);
    let (mut look, mut ring) = (eng.load("magnetar").unwrap(), eng.load("circle_none").unwrap());
    let count = look.particles;
    assert!(count > 0 && ring.particles == 0);
    let mut read = |i: usize, n: i32, seed: f64| {
        look.particles = n;
        frame(&mut eng, &f, i, &mut look, Some(&mut ring), &pal, seed);
        look.light()
    };
    let i = 21 * 30;
    let (base, lit) = (read(i, 0, 0.0), read(i, count, 0.0));
    assert!(lit.iter().flatten().all(|v| v.is_finite()));
    assert!(base.iter().zip(&lit).all(|(a, b)| a[3] == b[3]), "particles changed the disc's visibility");
    assert_eq!(apart(&lit, &base, 480, 270, |r| r < 0.33).0, 0.0, "light leaked under the badge");
    assert!(apart(&lit, &base, 480, 270, |r| r > 0.7).1 > 0.001, "missing outer field");
    let other = read(i, count, 1.0);
    let moved = other.iter().flatten().zip(lit.iter().flatten()).map(|(a, b)| f64::from((a - b).abs())).sum::<f64>() / (lit.len() * 4) as f64;
    assert!(moved > 0.001, "the seed did not change the field");
    read(0, count, 0.0);
    assert!(near(&read(i, count, 0.0), &lit), "particles left a trail across a seek");
}

/// Voltage's electricity is worked out a song ahead (core::voltage) and read by its shader: the two agree on the table, a strike
/// is on its drum's frame at every frame rate, the sky answers the volume, the badge stays clean.
#[test]
#[ignore = "needs a graphics card"]
fn voltage_strikes_on_its_drums_and_never_on_the_badge() {
    let _card = alone();
    let common = std::fs::read_to_string(ROOT.join("shaders").join("lib").join("common.glsl")).unwrap();
    assert!(common.contains(&format!("u_discharge[{}]", voltage::ROWS)), "common.glsl's u_discharge and voltage::ROWS differ");
    let (arcs, sky) = (4..4 + voltage::ARCS, 4 + 2 * voltage::ARCS..4 + 2 * voltage::ARCS + voltage::SKY);
    let mut standing_at: Vec<Vec<usize>> = Vec::new();
    for fps in [60usize, 30] {
        let (f, pal) = (song(fps), palette("static"));
        let mut eng = engine(480, 270, 2);
        let (mut look, mut ring) = (eng.load("voltage").unwrap(), eng.load("circle_none").unwrap());
        let (count, drop) = (look.particles, f.events[0].0);
        let i = drop + 1; // just after the drop has struck
        let mut read = |i: usize, n: i32| {
            look.particles = n;
            frame(&mut eng, &f, i, &mut look, Some(&mut ring), &pal, 0.37);
            look.light()
        };
        let (base, lit) = (read(i, 0), read(i, count));
        read(0, count);
        assert!(near(&read(i, count), &lit), "the strike depends on the frame drawn before it");
        assert!(lit.iter().all(|p| p[..3].iter().all(|v| v.is_finite()) && p[3] == 1.0));
        assert_eq!(apart(&lit, &base, 480, 270, |r| r < 0.36).0, 0.0, "a strike was drawn on the badge");
        assert!(apart(&lit, &base, 480, 270, |r| r > 0.6).1 > 0.01, "the drop threw nothing at the cage");

        let tab = waveform_core::motion::hit_table(&f, 1.0, 0.0, 0.0);
        let table = voltage::timeline(&f, &waveform_core::badge::motion(&f, &tab).1);
        assert!(table.len() == f.n && table.iter().flatten().flatten().all(|v| v.is_finite()));
        let standing = |i: usize| table[i][arcs.clone()].iter().filter(|a| a[2] > 0.0 && a[3] <= 0.0).count();
        assert!(standing(drop) >= 5 && standing(drop) > standing(drop - 1), "{} arcs on the drop's first frame", standing(drop));
        assert!(table[drop][arcs.clone()].iter().filter(|a| a[2] > 0.0 && a[1] == 0.0).count() >= 4, "the drop's arcs are not its own frame's");
        assert!((0..10 * fps).all(|i| standing(i) <= 1), "a quiet passage holds arcs");
        let light = |from: usize, to: usize| {
            let of = |i: usize| table[i][sky.clone()].iter().map(|s| f64::from(s[2] * (1.0 - s[3]))).sum::<f64>();
            (from * fps..to * fps).map(of).sum::<f64>() / ((to - from) * fps) as f64
        };
        let (quiet, loud) = (light(5, 15), light(24, 34));
        assert!(quiet > 0.0 && quiet < 0.5 * loud, "the sky does not answer the volume: {quiet:.2} and {loud:.2}");
        assert!(table[(51.5 * fps as f64) as usize..].iter().all(|r| r[4..].iter().flatten().all(|v| *v == 0.0)), "silence still has arcs");
        standing_at.push(table.iter().step_by(fps / 30).map(|r| r[arcs.clone()].iter().filter(|a| a[2] > 0.0).count()).collect());
    }
    let pairs = standing_at[0].iter().zip(&standing_at[1]);
    let (n, off) = pairs.fold((0.0, 0.0), |(n, off), (a, b)| (n + 1.0, off + a.abs_diff(*b) as f64));
    assert!(off / n < 0.25, "Draft and High strike differently");
}

/// Saturn's badge is the planet's face (the owner: it "should cover the whole planet sphere and be drawn behind the near planet rings", with "a
/// slight border showing"), and not laid over the picture: the look draws it itself and leaves no disc for the compositor. Its bars play there, above
/// the wordmark and below it, and nothing changes in the sky round it. Where it is dark it is the planet.
#[test]
#[ignore = "needs a graphics card"]
fn saturns_badge_lies_on_the_globe_and_plays() {
    let _card = alone();
    let (w, h, pal) = (960usize, 540usize, palette("static"));
    let dir = std::env::temp_dir().join(format!("waveform-saturn-{}", std::process::id()));
    let badge = dir.join("badge.png");
    file::save(&badge, &printed(0, 200)).unwrap();
    let mut eng = engine(w, h, 1);
    eng.react = React { camera: 0.0, voice: 0.0, ..React::default() };
    let (mut look, mut ring) = (eng.load("saturn").unwrap(), eng.load("circle_none").unwrap());
    let mut f = song(30);
    let mut shot = |eng: &mut Engine, level: f32| {
        let heard = Arc::make_mut(&mut f.heard);
        heard.spec = vec![level; N_BANDS * heard.n_out];
        f.id += 1 << 40;
        let shown = frame(eng, &f, 21 * 30, &mut look, Some(&mut ring), &pal, 0.37);
        assert!(look.light().iter().all(|p| p[3] == 0.0), "it left a disc to be laid over the picture");
        (shown, eng.disc)
    };
    let bare = shot(&mut eng, 0.0).0;
    eng.set_cover(Some(&with_badge(&eng.load("saturn").unwrap(), &badge, h, true))).unwrap();
    let ((dark, disc), (lit, _)) = (shot(&mut eng, 0.0), shot(&mut eng, 1.0));
    // The bars are where the badge has them: over its middle and under it.
    let [x0, y0, r] = disc;
    let bank = |p: &Picture, from: f64, to: f64| p.mean(|x, y| (x - x0).abs() < 0.30 * r && (from * r..to * r).contains(&(y - y0)));
    let (above, below) = (bank(&lit, 0.10, 0.45) - bank(&dark, 0.10, 0.45), bank(&lit, -0.35, -0.12) - bank(&dark, -0.35, -0.12));
    assert!(above > 45.0 && below > 20.0, "the bars do not play on the globe: {above:.1} {below:.1}");
    let far = |p: &Picture| p.mean(|x, y| x < -1.5 && y > 0.7);
    assert!((far(&lit) - far(&dark)).abs() < 3.0, "the sky plays along: {:.1} {:.1}", far(&lit), far(&dark));
    let white = dir.join("white.png");
    file::save(&white, &flat([230; 3], 512)).unwrap();
    eng.set_cover(Some(&with_badge(&eng.load("saturn").unwrap(), &white, h, false))).unwrap();
    let plain = shot(&mut eng, 0.0).0;
    // How much a badge changes the picture, at how far from the globe's middle (the globe ends at 0.92 to 0.95 of r).
    let changed = |p: &Picture, keep: &dyn Fn(f64, f64) -> bool| {
        let px = p.px.iter().zip(&bare.px).map(|(a, b)| std::array::from_fn(|c| (a[c] - b[c]).abs())).collect();
        Picture { w, h, px }.mean(|x, y| keep(x - x0, y - y0))
    };
    let face = |x: f64, y: f64| x.hypot(y) < 0.82 * r && y > -0.05 * r;
    let border = |x: f64, y: f64| (0.90 * r..0.92 * r).contains(&x.hypot(y)) && y > 0.10 * r;
    let rings = |x: f64, y: f64| x.abs() < 0.20 * r && (-0.75 * r..-0.50 * r).contains(&y);
    let (whole, slight, behind, planet) = (changed(&plain, &face), changed(&plain, &border), changed(&plain, &rings), changed(&dark, &face));
    assert!(whole > 140.0, "a white badge does not cover the globe: {whole:.1}");
    assert!(slight < 0.4 * whole, "no border of the planet is left: {slight:.1} of {whole:.1}");
    assert!(behind < 0.15 * whole, "the badge is in front of the near rings: {behind:.1} of {whole:.1}");
    assert!(planet < 6.0, "a dark badge hides the planet: {planet:.1}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A song's badge laid round the look's own object (the owner: "the badge laid on the object like saturn as a new option in appearance"): it is on it,
/// nothing is laid over it a second time, and its bars play there. Without the choice the look is the look it was, to the bit.
#[test]
#[ignore = "needs a graphics card"]
fn a_badge_is_laid_on_the_looks_own_object() {
    let _card = alone();
    let (w, h, pal) = (640usize, 360usize, palette("static"));
    let dir = std::env::temp_dir().join(format!("waveform-laid-{}", std::process::id()));
    let badge = dir.join("badge.png");
    file::save(&badge, &printed(0, 200)).unwrap();
    let mut eng = engine(w, h, 1);
    eng.react = React { camera: 0.0, voice: 0.0, ..React::default() };
    let man = scenes::manifest(&ROOT).unwrap();
    let mut f = song(30);
    for m in man.0.iter().filter(|m| m.on("wrap")) {
        let id = m.id.as_str();
        let (mut look, mut ring) = (eng.load(id).unwrap(), eng.load("circle_none").unwrap());
        let mut shot = |eng: &mut Engine, level: f32| {
            let heard = Arc::make_mut(&mut f.heard);
            heard.spec = vec![level; N_BANDS * heard.n_out];
            f.id += 1 << 40;
            let shown = frame(eng, &f, 21 * 30, &mut look, Some(&mut ring), &pal, 0.37);
            (shown, look.light(), eng.disc)
        };
        let (flat_, round) = (with_badge(&eng.load(id).unwrap(), &badge, h, true), laid(&eng.load(id).unwrap(), &badge, h, true, true));
        assert!(round.wrap && round.badge_light == 2 && !flat_.wrap, "{id}");
        eng.set_cover(Some(&flat_)).unwrap();
        let before = shot(&mut eng, 0.0).0;
        eng.set_cover(Some(&round)).unwrap();
        let ((dark, seen, [x0, y0, r]), (lit, ..)) = (shot(&mut eng, 0.0), shot(&mut eng, 1.0));
        let left = (0..seen.len()).filter(|&k| (dark.place(k).0 - x0).hypot(dark.place(k).1 - y0) < 0.9 * r && seen[k][3] > 0.02).count();
        assert_eq!(left, 0, "{id}: a disc would be laid over the badge");
        // The bars: over the middle of the object. (Orbit's ground has them low in the picture.)
        let (from, to) = if id == "orbit" { (-1.0, -0.35) } else { (y0 + 0.02, y0 + 0.5) };
        let bank = |p: &Picture| p.mean(|x, y| (x - x0).abs() < 0.30 && (from..to).contains(&y));
        let plays = bank(&lit) - bank(&dark);
        println!("{id}: the bars add {plays:.1}");
        assert!(plays > 8.0, "{id}: the badge's bars do not play on it: {plays:.1}");
        eng.set_cover(Some(&flat_)).unwrap();
        assert!(before.px == shot(&mut eng, 0.0).0.px, "{id}: without the choice it must be the look it was");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// First Light is dark until its drop, when the sun comes out from behind the planet, and what it is on a frame does not depend on the frame drawn
/// before it. Another variation is another flight.
#[test]
#[ignore = "needs a graphics card"]
fn first_lights_sun_rises_on_the_drop_and_a_seek_finds_it() {
    let _card = alone();
    let (f, pal) = (song(30), palette("static"));
    let mut eng = engine(480, 270, 2);
    let mut look = eng.load("first_light").unwrap();
    let mut shot = |i: usize, seed: f64| frame(&mut eng, &f, i, &mut look, None, &pal, seed);
    let (night, day) = (shot(19 * 30, 0.37), shot(22 * 30, 0.37));
    let (dark, light) = (night.mean(|_, _| true), day.mean(|_, _| true));
    assert!(light > 1.25 * dark, "the drop brings no light: {dark:.1} before it, {light:.1} in it");
    shot(45 * 30, 0.37);
    assert!(shot(19 * 30, 0.37).px == night.px, "a seek finds another picture");
    assert!(shot(19 * 30, 0.8).px != night.px, "two variations are one flight");
}

/// Heartwood's tree stands in more and more of the picture as the song goes on, and what it is on a frame does not depend on the frame drawn
/// before it: a still and a video show the same tree.
#[test]
#[ignore = "needs a graphics card"]
fn heartwoods_tree_grows_and_a_seek_finds_it_as_it_is() {
    let _card = alone();
    let (f, pal) = (song(30), palette("static"));
    let mut eng = engine(480, 270, 1);
    let (mut look, mut ring) = (eng.load("heartwood").unwrap(), eng.load("circle_none").unwrap());
    let mut wood = |i: usize| -> (f64, Vec<[f32; 4]>, [f64; 3]) {
        frame(&mut eng, &f, i, &mut look, Some(&mut ring), &pal, 0.37);
        let solids = look.solids().unwrap();
        (solids.iter().map(|p| f64::from(p[3])).sum::<f64>() / solids.len() as f64, look.light(), eng.disc)
    };
    let (early, _, near) = wood(30);
    let (late, seen, far) = wood(f.n - 60);
    assert!(early > 0.02 && late > 1.6 * early, "the tree covers {early:.3} of the picture and then {late:.3}");
    assert!(near[2] > 1.2 * far[2], "the camera draws back from it: {near:?} {far:?}");
    wood(300);
    assert!(near_enough(&wood(f.n - 60).1, &seen), "the tree depends on the frame drawn before it");
}

/// Volcano's summit breaks at the song's main drop and not before it: rock flies that was not there, on the frame of the drop itself. What lies about
/// half a minute later is where it fell, and a still, a video and a jump back and forth in the song show the same stones.
#[test]
#[ignore = "needs a graphics card"]
fn volcano_breaks_at_the_drop_and_a_seek_finds_its_rocks_where_they_are() {
    let _card = alone();
    let (f, pal) = (song(30), palette("ember"));
    let drop = (0..f.n).find(|&i| motion::drops_at(&f, i)[0] > 0.5).expect("the synthetic song has a main drop");
    let mut eng = engine(480, 270, 1);
    let mut ring = eng.load("circle_none").unwrap();
    let mut look = eng.load("volcano").unwrap();
    let mut rocks = |i: usize| -> (f64, Vec<[f32; 4]>) {
        frame(&mut eng, &f, i, &mut look, Some(&mut ring), &pal, 0.37);
        let solids = look.solids().unwrap();
        (solids.iter().map(|p| f64::from(p[3])).sum::<f64>(), solids)
    };
    // (what is in the air before the drop is lava that the kicks throw: volcano_waits_for_the_drop, in tests/volcano.rs, asks the stones themselves)
    let before = rocks(drop - 1).0;
    // whole plates of the summit go on the very frame, and they are closed: what they cover has no holes yet
    let (first, plates) = rocks(drop);
    assert!(first - before > 100.0, "{before:.0} pixels of solids before the drop, only {first:.0} on its frame");
    let inside = |k: usize| [k - 1, k + 1, k - 480, k + 480].iter().all(|&j| plates[j][3] > 0.99);
    let holes = (481..plates.len() - 481).filter(|&k| plates[k][3] < 0.6 && inside(k)).count();
    assert!(holes < 3, "{holes} holes in plates that have not parted");
    let flies = rocks(drop + 45).0;
    assert!(flies > 100.0, "{flies:.0} pixels of rock a second and a half later");
    let there: Vec<_> = (drop + 46..drop + 61).map(&mut rocks).collect();
    let (lies, still) = rocks(f.n - 30);
    assert!(lies > 20.0, "nothing is left of it: {lies:.0}");
    rocks(100);
    assert!(rocks(drop + 60).1 == there[14].1, "a frame come back to is not the video's");
    assert!(rocks(f.n - 30).1 == still, "the stones lie elsewhere");
}

/// The owner, 2026-12-24, of a song with a violet cover: "make the render real volcano colors for this draft". Volcano's moon is the cover, and its light lay violet
/// on the rock and the ash whatever colours the song was given. With colours of its own that the cover has not, the night has those; with the cover's own, the cover's.
#[test]
#[ignore = "needs a graphics card"]
fn volcanos_night_takes_the_colours_a_song_is_given() {
    let _card = alone();
    let (f, mut eng) = (song(30), engine(480, 270, 1));
    let art = flat([112, 84, 200], 64);
    eng.set_art(&art).unwrap();
    let mut look = eng.load("volcano").unwrap();
    // of the mountain's moonlit foot, where no lava is: how much bluer than green it is, against how light
    let mut violet = |hex: &[String]| {
        let pal: Vec<[f32; 3]> = hex.iter().map(|h| hex_to_linear(h)).collect();
        let p = frame(&mut eng, &f, 5 * 30, &mut look, None, &pal, 0.37);
        let foot: Vec<[f64; 3]> =
            (0..p.px.len()).filter(|&i| (0.05..0.35).contains(&p.place(i).0) && (-0.32..-0.14).contains(&p.place(i).1)).map(|i| p.px[i]).collect();
        let all = |c: usize| foot.iter().map(|p| p[c]).sum::<f64>();
        println!("red {:.1}, green {:.1}, blue {:.1}", all(0) / foot.len() as f64, all(1) / foot.len() as f64, all(2) / foot.len() as f64);
        (all(2) - all(1)) / (all(0) + all(1) + all(2))
    };
    let fire = ["#060708", "#26303a", "#ff3a08", "#ff8f1c", "#ffe0a0"].map(String::from);
    let (own, given) = (violet(&cover::palette(&art)), violet(&fire));
    assert!(own > 0.10, "in the cover's colours the foot of the mountain is not violet: {own:.3}");
    // (the slate of those colours is a little blue itself: 0.06; the violet was 0.37, and 0.27 when the look went by the colours of the picture before)
    assert!(given < 0.12, "in volcano colours the cover's violet still lies on the rock: {given:.3}");
}

/// near(), but for a single grain here or there.
fn near_enough(a: &[[f32; 4]], b: &[[f32; 4]]) -> bool {
    let off = a.iter().flatten().zip(b.iter().flatten()).filter(|(x, y)| (*x - *y).abs() > 0.002 + 0.02 * y.abs()).count();
    off < a.len() / 2000
}

/// The emblem is in the disc of the channel look and the cover behind it, in the cover's colours.
#[test]
#[ignore = "needs a graphics card"]
fn the_channel_look_shows_the_badge() {
    let _card = alone();
    let (f, red) = (song(30), Arc::new(flat([200, 30, 30], 200)));
    let mut eng = engine(320, 180, 1);
    let (mut look, mut ring) = (eng.load("emblem").unwrap(), eng.load("circle_none").unwrap());
    let cols = cover::palette(&red);
    let dress = Dress {
        root: &ROOT,
        meta: &look.meta,
        palette: "cover",
        px: cover_px(180, &[look.disc]),
        colors: Some(&cols),
        badge: "",
        tuned: false,
        disc: None,
        equalizer: false,
        wrap: false,
        fit: colors::framing(None).0,
        badge_recolor: true,
        cover_recolor: false,
    };
    let (back, sprite) = dress.dress(&red, &mut Memo::default()).unwrap();
    eng.set_art(&back).unwrap();
    eng.set_cover(Some(&sprite)).unwrap();
    let pal: Vec<[f32; 3]> = cols.iter().map(|h| hex_to_linear(h)).collect();
    let px = frame(&mut eng, &f, 21 * 30, &mut look, Some(&mut ring), &pal, 0.5);
    let (middle, all) = (px.mean(|x, y| x.abs() < 0.11 && y.abs() < 0.11), px.mean(|_, _| true));
    assert!(middle > 12.0 && all > 1.0 && all < 200.0, "the emblem must be in the disc: {middle:.1}, {all:.1}");
}

/// The looks that turn the cover's hue into others, and how much of their light on a blue cover is another hue at the least (Cymatics'
/// fringes are too fine to count).
const TURN: [(&str, f64); 5] = [("astrolux", 0.08), ("cymatics", 0.0), ("default_v4", 0.02), ("magnetar", 0.2), ("mandala_ii", 0.2)];

/// A look keeps a warm cover's colours (the owner, of Glasswing on a gold one: "that look always adds pink and blue"): on a gold cover,
/// with none of its picture behind, no look in the app has any light bluer than it is green. Voltage's sparks are violet, as real ones
/// are; the owner approved them on an orange cover. The looks that turn the cover's hue keep to it from red-orange to yellow, and still
/// open a blue cover up into violet or teal.
#[test]
#[ignore = "needs a graphics card"]
fn warm_covers_keep_their_colours() {
    let _one = alone();
    let (f, mut eng) = (song(30), engine(400, 225, 1));
    let mut ring = eng.load("circle_none").unwrap();
    // of what is lit and coloured on a one-colour cover of this hue, how much is what `keep` says: weighed by how coloured it is
    let mut share = |eng: &mut Engine, look: &mut Scene, hue: f64, at: usize, keep: &dyn Fn(&[f64; 3]) -> bool| -> f64 {
        let pal: Vec<[f32; 3]> = colors::stops([hue.to_radians(); 5], 1.0).iter().map(|h| hex_to_linear(h)).collect();
        let p = frame(eng, &f, at * 30, look, Some(&mut ring), &pal, 0.37);
        let most = |c: &[f64; 3]| c[0].max(c[1]).max(c[2]);
        let coloured = |c: &[f64; 3]| most(c) - c[0].min(c[1]).min(c[2]);
        let lit: Vec<&[f64; 3]> = p.px.iter().filter(|c| most(c) > 60.0 && coloured(c) > 25.0).collect();
        assert!(lit.len() > 300, "{} at {at} s: too little light to judge by", look.id);
        lit.iter().filter(|c| keep(c)).map(|c| coloured(c)).sum::<f64>() / lit.iter().map(|c| coloured(c)).sum::<f64>()
    };
    let man = scenes::manifest(&ROOT).unwrap();
    let in_the_app = |m: &scenes::Meta| ["main", "pick", "optin"].iter().any(|r| m.has_role(r));
    let looks: Vec<&str> = man.0.iter().filter(|m| in_the_app(m) && m.id != "voltage").map(|m| m.id.as_str()).collect();
    assert!(TURN.iter().all(|(name, _)| looks.contains(name)), "{looks:?}");
    for name in looks {
        let mut look = eng.load(name).unwrap();
        let turns = TURN.iter().find(|t| t.0 == name).map(|t| t.1);
        let covers: &[(f64, &str)] =
            if turns.is_some() { &[(30.0, "red-orange"), (50.0, "orange"), (70.0, "gold"), (85.0, "yellow")] } else { &[(70.0, "gold")] };
        for (hue, word) in covers {
            for at in [14, 38, 46] {
                let pink = share(&mut eng, &mut look, *hue, at, &|c| c[2] > c[1] + 4.0);
                assert!(pink < 0.03, "{name} on a {word} cover at {at} s: {:.0} % of its light is pink or blue", 100.0 * pink);
            }
        }
        if let Some(least) = turns {
            // a blue cover: some of its light is not its own blue
            let away = share(&mut eng, &mut look, 235.0, 38, &|c| c[0] > c[1] + 12.0 || c[1] > c[2]);
            assert!(away >= least, "{name} on a blue cover: only {:.0} % of its light is another hue", 100.0 * away);
        }
    }
}
