//! What the looks get of a song's cover, its badge and its title, as the owner decided it. (That the pictures are the ones
//! WaveForm always made is tests\pictures.rs.)

use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use serde_json::json;
use waveform_core::colors::{self, Tuning, hex_lab, tuning};
use waveform_core::scenes::{self, Meta, scene_meta};
use waveform_image::cover::{self, Dress, Memo, Sprite};
use waveform_image::pil::Img;
use waveform_image::title::{title_alpha, title_card};

static ROOT: LazyLock<PathBuf> = LazyLock::new(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));

fn flat(rgb: [u8; 3], w: usize, h: usize) -> Img {
    Img::new(w, h, 3, &rgb)
}

fn red() -> Arc<Img> {
    Arc::new(flat([200, 30, 30], 200, 200))
}

fn pixel(img: &Img, x: usize, y: usize) -> Vec<i32> {
    img.px[(y * img.w + x) * img.c..][..img.c].iter().map(|v| i32::from(*v)).collect()
}

/// The sum of a picture's channel.
fn total(img: &Img, channel: usize) -> f64 {
    img.px.iter().skip(channel).step_by(img.c).map(|v| f64::from(*v)).sum()
}

fn hue(lab: [f64; 3]) -> f64 {
    lab[2].atan2(lab[1]).to_degrees()
}

/// Bars round a cover are cut off, its middle square is taken, and its sprite is a disc of the given diameter, premultiplied,
/// darker toward the rim, under glass.
#[test]
fn a_cover_is_cut_to_its_picture_and_its_disc() {
    let mut art = flat([10, 20, 48], 1024, 576); // navy, with a big green area
    art.paste(&flat([40, 200, 140], 600, 350), 100, 100);
    let mut boxed = flat([0; 3], 1024, 1024); // letterboxed like the songs' covers
    boxed.paste(&art, 0, 224);
    let cut = cover::crop(&boxed);
    assert_eq!((cut.w, cut.h, cover::square(&art).w, cover::square(&art).h), (1024, 576, 576, 576));

    let disc = cover::sprite(&flat([200; 3], 300, 200), 100, 0.3);
    assert_eq!((disc.w, disc.h, disc.c), (102, 102, 4), "the diameter and one clear pixel all round");
    let alpha = |x, y| pixel(&disc, x, y)[3];
    assert!(alpha(51, 51) == 255 && alpha(1, 51) > 100 && alpha(0, 51) == 0 && alpha(1, 1) == 0, "a disc of the given diameter");
    assert!(disc.px.chunks_exact(4).all(|p| p[..3].iter().all(|c| u16::from(*c) <= u16::from(p[3]) + 1)), "alpha must be premultiplied");
    assert!(pixel(&disc, 51, 4)[0] < pixel(&disc, 51, 51)[0] - 30, "darker toward the rim");

    let pal: Vec<[f64; 3]> = cover::palette(&art).iter().map(|h| hex_lab(h)).collect();
    assert!(pal.len() == 5 && pal.windows(2).all(|w| w[1][0] > w[0][0]), "stops must go dark to light");
    let off = (hue(pal[2]) - hue(hex_lab("#28c88c")) + 540.0).rem_euclid(360.0) - 180.0;
    assert!(off.abs() < 20.0, "the primary should be the cover's green: {off:.0} degrees off");
    let grey = cover::palette(&flat([128; 3], 64, 64));
    assert!(grey.iter().map(|h| hex_lab(h)).all(|l| l[1].hypot(l[2]) < 0.02), "a grey cover gives a grey palette");
}

/// The title stays in the bottom left block, premultiplied, and comes and goes at its times.
#[test]
fn the_title_card_stays_in_its_corner() {
    for (w, h) in [(1280, 720), (2560, 1440)] {
        let card = title_card(w, h, "Unseen (Halloween Edition)", "StaticTrapeze", "").unwrap();
        assert_eq!((card.w, card.h, card.c), (w, h, 4));
        assert!(card.px.iter().skip(3).step_by(4).any(|a| *a > 200), "nothing drawn");
        let outside = |i: usize| i / w < h * 7 / 10 || i % w >= w * 7 / 10;
        assert!(card.px.chunks_exact(4).enumerate().all(|(i, p)| p[3] == 0 || !outside(i)), "it must stay in the bottom left block");
        assert!(card.px.chunks_exact(4).all(|p| p[..3].iter().all(|c| u16::from(*c) <= u16::from(p[3]) + 1)), "alpha must be premultiplied");
    }
    // No artist (a new user's settings): the title alone, lower down, with no rule under it and nothing where the name was
    let lit = |artist: &str| -> Vec<usize> {
        let card = title_card(1280, 720, "Unseen", artist, "").unwrap();
        (0..720).filter(|y| card.px[y * 1280 * 4..][..1280 * 4].chunks_exact(4).any(|p| p[0] > 60)).collect() // rows with something white
    };
    let (one, both) = (lit("  "), lit("StaticTrapeze"));
    let block = |rows: &[usize]| rows[rows.len() - 1] - rows[0] + 1 == rows.len();
    assert!(one[one.len() - 1] <= 655 && one[0] > both[0] + 20, "{} {}", one[0], both[0]);
    assert!(block(&one) && !block(&both), "one block of rows: no rule, no name");
    let intro = |t| title_alpha(t, "intro");
    assert_eq!((intro(0.5), intro(5.0), intro(12.0)), (0.0, 1.0, 0.0));
    assert!([1.6, 8.7].iter().all(|&t| intro(t) > 0.0 && intro(t) < 1.0));
    assert_eq!((title_alpha(100.0, "always"), title_alpha(5.0, "off")), (1.0, 0.0));
}

/// A look's dress, as the engine asks for it.
struct Ask<'a> {
    palette: &'a str,
    /// the song's own colours
    own: Option<&'a [String]>,
    disc: Option<&'a str>,
    badge_recolor: bool,
    cover_recolor: bool,
    fit: f64,
}

const PLAIN: Ask = Ask { palette: "cover", own: None, disc: None, badge_recolor: true, cover_recolor: false, fit: 0.0 };

fn dress(id: &str, art: &Arc<Img>, ask: Ask) -> (Arc<Img>, Arc<Sprite>) {
    let meta: Meta = scene_meta(&ROOT, id).unwrap();
    let named = cover::look_colors(&ROOT, art, ask.palette, None).unwrap().1;
    let dress = Dress {
        root: &ROOT,
        meta: &meta,
        palette: ask.palette,
        px: 100,
        colors: Some(ask.own.unwrap_or(&named)),
        badge: "",
        tuned: ask.own.is_some(),
        disc: ask.disc,
        equalizer: false,
        wrap: false,
        fit: ask.fit,
        badge_recolor: ask.badge_recolor,
        cover_recolor: ask.cover_recolor,
    };
    dress.dress(art, &mut Memo::default()).unwrap()
}

fn same(sprite: &Sprite, picture: &Img, rim: f64) -> bool {
    sprite.img.px == cover::sprite(picture, 100, rim).px
}

fn turned(art: &Img, degrees: f64) -> Vec<String> {
    colors::tune(&cover::palette(art), Some(&Tuning { hue: Some(degrees), ..Tuning::default() }))
}

/// The badge takes a cover's colours and keeps its lightness, or the cover takes the badge's.
#[test]
fn the_channel_look_wears_the_badge_over_the_cover() {
    let (art, mark) = (red(), cover::emblem(&ROOT, "").unwrap());
    let warm = cover::recolor(&mark, cover::hues(&art));
    assert!(total(&warm, 0) > 1.5 * total(&warm, 2), "the emblem must take a red cover's red");
    assert!((cover::lightness(&warm) - cover::lightness(&mark)).abs() < 0.02, "and keep its lightness");
    let (back, sprite) = dress("emblem", &art, Ask { palette: "emblem", ..PLAIN });
    assert_eq!((back.w, back.h, sprite.img.w, sprite.img.c), (1920, 1080, 102, 4));
    assert!(total(&back, 2) / (1920.0 * 1080.0) > 90.0, "the cover must be pulled into the emblem's colours");
    assert!(same(&sprite, &mark, 0.0), "Cyan and violet: the badge as drawn");
    assert!(same(&dress("emblem", &art, PLAIN).1, &warm, 0.0), "in each cover's colours");
    assert!(same(&dress("emblem", &art, Ask { badge_recolor: false, ..PLAIN }).1, &mark, 0.0), "switched off: its own, in the Default looks too");
}

/// A world has a badge in its middle only when the song picks one in its Colors sheet (the owner, 2026-12-15): in the look's
/// colours, as in the Default looks, unless Settings keep badges in their own (2026-12-20). Else it has the cover.
#[test]
fn a_world_wears_a_badge_only_when_the_song_picks_one() {
    let (art, mark) = (red(), cover::emblem(&ROOT, "").unwrap());
    let (picture, middle) = dress("ocean", &art, PLAIN);
    assert!(picture.w == picture.h && picture.w >= 2560 && same(&middle, &art, 0.3), "the cover's square, the cover in the disc");
    assert!(same(&dress("ocean", &art, Ask { disc: Some("cover"), ..PLAIN }).1, &art, 0.3));
    let badge = |ask: Ask| dress("ocean", &art, Ask { disc: Some("waveform"), ..ask }).1;
    let warm = cover::recolor(&mark, cover::hues(&art));
    assert!(same(&badge(Ask { badge_recolor: false, ..PLAIN }), &mark, 0.0), "in its own colours");
    assert!(same(&badge(PLAIN), &warm, 0.0), "in the cover's colours");
    let own = turned(&art, 180.0);
    assert!(same(&badge(Ask { own: Some(&own), ..PLAIN }), &cover::recolor(&mark, colors::palette_hues(&own)), 0.0), "in the song's own colours");
    let (name, named) = scenes::palette_hex(&ROOT).unwrap().remove(0);
    assert!(same(&badge(Ask { palette: &name, ..PLAIN }), &cover::recolor(&mark, colors::palette_hues(&named)), 0.0), "in a named palette's");
    // a world that paints the cover itself (no disc) paints the badge in its place
    let painted = dress("nebula", &art, Ask { disc: Some("waveform"), ..PLAIN }).0;
    assert!(painted.px == cover::enlarge(&warm).px, "the badge, not the red cover");
}

/// The cover in the middle as it is, or with Settings' cover_recolor laid into the look's colours: a quarter of the way to its
/// own, three quarters to any others, in a world's disc and in what it paints of the cover.
#[test]
fn a_cover_takes_the_looks_colours_only_when_asked() {
    let art = red();
    let calm = cover::tint(&art, &cover::palette(&art), 0.25);
    let (picture, middle) = dress("ocean", &art, Ask { cover_recolor: true, ..PLAIN });
    assert!(same(&middle, &calm, 0.3) && picture.px == cover::enlarge(&cover::square(&calm)).px, "its own colours: calmed");
    let own = turned(&art, 180.0);
    let cyan = pixel(&dress("ocean", &art, Ask { cover_recolor: true, own: Some(&own), ..PLAIN }).1.img, 50, 50);
    assert!(cyan[2] > cyan[0] + 60, "a red cover in turned colours is cyan: {cyan:?}");
    assert!(same(&dress("ocean", &art, Ask { own: Some(&own), ..PLAIN }).1, &art, 0.3), "off: the cover as it is");
    let channel = |on| dress("emblem", &art, Ask { palette: "emblem", disc: Some("cover"), cover_recolor: on, ..PLAIN }).1;
    assert!(same(&channel(true), &cover::tint(&art, &colors::emblem_palette(), 0.75), 0.3), "a Default look's cover, in its colours");
    assert!(same(&channel(false), &art, 0.3), "off: as it is");
}

/// Fit 0 is the backdrop as it was made; fit 1 shows the whole cover with dark sides, its edges dissolving into them.
#[test]
fn a_backdrop_shows_as_much_of_the_cover_as_the_song_wants() {
    let names = scenes::palette_names(&ROOT).unwrap();
    let t = tuning(&json!({"fit": 0.5, "vignette": 1.4, "brightness": 0.8, "hue": 0}), &names).unwrap().unwrap();
    assert_eq!((t.json(), t.recolored(), colors::framing(Some(&t))), (json!({"fit": 0.5, "vignette": 1.4, "brightness": 0.8}), false, (0.5, 1.4, 0.8)));
    assert_eq!((tuning(&json!({"fit": 0, "vignette": 1, "brightness": 1}), &names), colors::framing(None)), (Ok(None), (0.0, 1.0, 1.0)));
    for bad in [json!({"fit": 1.5}), json!({"vignette": -0.1}), json!({"fit": true}), json!({"brightness": 2.5}), json!({"brightness": "1"})] {
        assert!(tuning(&bad, &names).is_err(), "{bad}");
    }
    let art = Arc::new(flat([200, 60, 30], 900, 900));
    let whole = cover::backdrop(&art, &cover::palette(&art), 0.25, 1.0);
    let light = |x, y| pixel(&whole, x, y).iter().sum::<i32>();
    assert!((0..1080).all(|y| (0..420).chain(1500..1920).all(|x| light(x, y) == 0)), "dark at its sides");
    assert!(light(960, 0) > 100 && light(960, 1079) > 100, "the whole of it, top to bottom");
    assert!(light(425, 540) * 2 < light(960, 540), "its edges dissolve into the dark");
    assert!(dress("emblem", &art, Ask { fit: 1.0, ..PLAIN }).0.px == whole.px, "the song's fit in the channel look");
    let spreads = |id: &str| scene_meta(&ROOT, id).unwrap().on("backdrop");
    assert_eq!((spreads("emblem"), spreads("crystal"), spreads("ocean")), (true, true, false));
}

/// A song can have its badge laid round a look's own object: the look gets the badge, the song's own or Settings', with its bars when they play,
/// and keeps the cover as its picture; Orbit's ground is the badge. With the cover in the middle, that is laid there.
#[test]
fn a_badge_for_the_looks_own_object() {
    let art = red();
    let laid = |id: &str, disc: Option<&str>| {
        let meta: Meta = scene_meta(&ROOT, id).unwrap();
        let named = cover::look_colors(&ROOT, &art, "cover", None).unwrap().1;
        let dress = Dress {
            root: &ROOT,
            meta: &meta,
            palette: "cover",
            px: 100,
            colors: Some(&named),
            badge: "",
            tuned: false,
            disc,
            equalizer: true,
            wrap: true,
            fit: 0.0,
            badge_recolor: false,
            cover_recolor: false,
        };
        dress.dress(&art, &mut Memo::default()).unwrap()
    };
    let mark = cover::emblem(&ROOT, "").unwrap();
    for id in ["ocean", "periapsis", "eclipse"] {
        let (back, sprite) = laid(id, None);
        assert!(sprite.wrap && same(&sprite, &mark, 0.0) && sprite.badge_light == 0, "{id}: WaveForm's badge, which has no bars");
        assert!(*back == cover::enlarge(&cover::square(&art)), "{id}: the cover stays its picture");
        let (_, sprite) = laid(id, Some("cover"));
        assert!(sprite.wrap && same(&sprite, &art, 0.3), "{id}: the cover on it");
    }
    let (back, sprite) = laid("orbit", None);
    assert!(sprite.wrap && *back == cover::enlarge(&mark), "Orbit's ground is the badge");
    let choice = |v| tuning(&v, &[]);
    assert_eq!(choice(json!({"wrap": true})).unwrap().unwrap().json(), json!({"wrap": true}));
    assert!(
        !choice(json!({"wrap": true})).unwrap().unwrap().recolored() && choice(json!({"wrap": "yes"})).is_err() && choice(json!({"wrap": false})) == Ok(None)
    );
}

/// A song's equalizer is on or off, and changes no colour.
#[test]
fn the_equalizer_is_a_songs_own_choice() {
    let t = |v| tuning(&v, &[]);
    assert_eq!(t(json!({"equalizer": true})).unwrap().unwrap().json(), json!({"equalizer": true}));
    assert_eq!(t(json!({"equalizer": false})), Ok(None));
    assert!(!t(json!({"equalizer": true, "badge": "cover"})).unwrap().unwrap().recolored() && t(json!({"equalizer": "yes"})).is_err());
}
