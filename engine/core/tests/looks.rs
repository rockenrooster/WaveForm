//! How a song gets its look, on WaveForm's own scenes and config.toml: the shuffle bag, the mood, rings, pins, title pairing, and
//! the looks that are asked for by name. (That the same draws give the same picks as before is in the crate's own tests.)

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use serde_json::{Map, Value, json};
use waveform_core::colors::Tuning;
use waveform_core::looks::{Look, Picker, recall, remember, resolve, visuals};
use waveform_core::random::Random;
use waveform_core::scenes::{Manifest, Meta, disc_spec, manifest, palette_names};
use waveform_core::{config, mood};

static ROOT: LazyLock<PathBuf> = LazyLock::new(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
static MAN: LazyLock<Manifest> = LazyLock::new(|| manifest(&ROOT).unwrap());

type Mood = Option<(f64, f64)>;

/// config.toml's settings with some of [look] changed.
fn cfg(change: Value) -> Value {
    let mut all = config::load(&ROOT, None, false).unwrap();
    for (k, v) in change.as_object().unwrap() {
        all["look"][k] = v.clone();
    }
    all
}

fn worlds() -> Vec<String> {
    MAN.0.iter().filter(|m| m.has_role("main")).map(|m| m.id.clone()).collect()
}

fn pick(cfg: &Value, title: &str, seed: u64, mood: Mood, want: Option<&str>) -> Look {
    Picker::new(&ROOT, cfg).unwrap().choose(title, true, &mut Map::new(), &mut Random::new(seed), mood, want, None).unwrap()
}

fn rings_of(id: &str) -> Vec<String> {
    disc_spec(&ROOT, MAN.get(id).unwrap()).unwrap().1.into_iter().map(|r| format!("circle_{r}")).collect()
}

fn ring(look: &Look) -> &str {
    look.circle.as_deref().unwrap()
}

/// Every world once before any comes again, no palette twice in a cycle, each with a ring from its own list; a drop scene is
/// another family's and at least as wild.
#[test]
fn a_shuffle_bag_deals_every_world_and_palette_once() {
    let c = cfg(json!({"palette_source": "random", "drop_scene_chance": 0.7}));
    let picker = Picker::new(&ROOT, &c).unwrap();
    let (mut state, mut rng, mains, palettes) = (Map::new(), Random::new(1), worlds(), palette_names(&ROOT).unwrap());
    let looks: Vec<Look> = mains.iter().map(|_| picker.choose("Some Song", true, &mut state, &mut rng, None, None, None).unwrap()).collect();
    let sorted = |mut v: Vec<String>| {
        v.sort();
        v
    };
    assert_eq!(sorted(looks.iter().map(|l| l.main.clone()).collect()), sorted(mains.clone()));
    // (a look with the badge has the cover's colours or WaveForm's own, never a palette)
    let badge = |l: &Look| MAN.get(&l.main).unwrap().is_emblem();
    let dealt: Vec<&Look> = looks.iter().filter(|l| !badge(l)).collect();
    let n = dealt.len().min(palettes.len());
    assert!(n > 10);
    assert_eq!(dealt[..n].iter().map(|l| &l.palette).collect::<HashSet<_>>().len(), n);
    assert!(looks.iter().any(|l| l.drop.is_some()), "no look got a drop scene");
    for l in &looks {
        assert!(rings_of(&l.main).iter().any(|r| r == ring(l)), "{}: {} is not in its rings", l.main, ring(l));
        assert!((0.0..=1.0).contains(&l.seed) && if badge(l) { l.palette == "cover" } else { palettes.contains(&l.palette) });
        if let Some(d) = &l.drop {
            let (a, b) = (MAN.get(&l.main).unwrap(), MAN.get(d).unwrap());
            assert!(b.has_role("drop") && b.id != a.id && b.num("energy", 0.0) >= a.num("energy", 0.0) && b.str("family") != a.str("family"));
        }
    }
    let calm = |seed| picker.choose("x", false, &mut Map::new(), &mut Random::new(seed), None, None, None).unwrap().drop;
    assert!((0..20).all(|seed| calm(seed).is_none()), "no drops, no drop scene");
    let house = cfg(json!({}));
    assert_eq!(pick(&house, "x", 0, None, None).palette, "cover");
    assert!((0..20).all(|seed| pick(&house, "x", seed, None, None).drop.is_none()), "config.toml pairs no scenes");
    let two = cfg(json!({"scenes": ["halo", "nebula"]}));
    assert!((0..20).all(|seed| ["halo", "nebula"].contains(&pick(&two, "x", seed, None, None).main.as_str())), "[look] scenes ignored");
}

/// A title word picks its scene only with title_pairing on, at a word's start, and not a scene used a moment ago.
#[test]
fn title_words_pair_only_when_asked() {
    let (off, on) = (cfg(json!({})), cfg(json!({"title_pairing": true})));
    assert_eq!(off["look"]["title_pairing"], false, "it must be off in config.toml");
    let words = |id: &str| MAN.get(id).unwrap().get("affinity").as_array().cloned().unwrap_or_default();
    let all: Vec<(String, String)> =
        worlds().iter().flat_map(|id| words(id).into_iter().map(|w| (w.as_str().unwrap().to_owned(), id.clone())).collect::<Vec<_>>()).collect();
    let (word, scene) = all.iter().find(|(w, id)| all.iter().all(|(other, of)| of == id || !w.contains(other.as_str()))).unwrap();
    let title = format!("{}{} Song", word[..1].to_uppercase(), &word[1..]);
    for mood in [None, Some((0.5, 0.5)), Some((0.0, 1.0))] {
        for seed in 0..20 {
            assert_eq!(pick(&off, &title, seed, mood, None).main, pick(&off, "Zzz", seed, mood, None).main, "pairing is off, yet {word} changed the pick");
            assert_eq!(&pick(&on, &title, seed, mood, None).main, scene, "{word}");
        }
    }
    let inside = format!("x{word}");
    assert_eq!(pick(&on, &inside, 0, Some((0.5, 0.5)), None).main, pick(&off, &inside, 0, Some((0.5, 0.5)), None).main, "word starts only");
    let mut state = json!({"recent": [scene]}).as_object().unwrap().clone();
    let picker = Picker::new(&ROOT, &on).unwrap();
    assert_ne!(&picker.choose(&title, true, &mut state, &mut Random::new(0), Some((0.5, 0.5)), None, None).unwrap().main, scene, "recency must win");
}

#[test]
fn pins_and_chosen_rings_hold() {
    let plain = cfg(json!({}));
    assert_eq!((&plain["look"]["pin"]["Aurora Pulse"], &plain["look"]["rings"]), (&json!("cubes"), &json!({})), "config.toml");
    let last = worlds().pop().unwrap();
    let pinned = cfg(json!({"pin": {"Pinned Song": last}}));
    for mood in [None, Some((0.0, 0.0)), Some((1.0, 1.0))] {
        let l = pick(&pinned, "Pinned Song", 3, mood, None);
        assert!(l.main == last && rings_of(&last).iter().any(|r| r == ring(&l)), "{l:?}");
    }
    let none = cfg(json!({"circle": false}));
    assert!((0..10).all(|seed| ring(&pick(&none, "x", seed, Some((0.5, 0.5)), None)) == "circle_none"), "rings off");

    // a world's chosen ring, whatever the song's mood; one the world does not list is not used, and rings off still means none
    let world = visuals(&MAN).into_iter().find(|v| rings_of(v).len() > 1).unwrap();
    let style = rings_of(world).pop().unwrap();
    let chosen = |circle: bool, style: &str| cfg(json!({"circle": circle, "rings": {world: style.trim_start_matches("circle_")}}));
    for mood in [None, Some((0.05, 0.3)), Some((0.95, 0.9))] {
        assert!((0..5).all(|seed| ring(&pick(&chosen(true, &style), "x", seed, mood, Some(world))) == style), "{world} {style}");
    }
    assert!(rings_of(world).iter().any(|r| r == ring(&pick(&chosen(true, "gone"), "x", 0, None, Some(world)))), "a ring it does not list");
    assert_eq!(ring(&pick(&chosen(false, &style), "x", 0, None, Some(world))), "circle_none");

    // a saved look keeps its scene and seed; a retired scene or a ring the world no longer lists is picked again; a pin wins
    let keep = |c: &Value, title: &str, main: &str, circle: &str| {
        let saved = Look { main: main.into(), drop: None, palette: "cover".into(), seed: 0.1234, circle: Some(circle.into()), mood: Some((0.4, 0.4)) };
        Picker::new(&ROOT, c).unwrap().keep(&saved, title, true, &mut Map::new(), &mut Random::new(0), Some((0.4, 0.4))).unwrap()
    };
    let kept = keep(&plain, "x", "nebula", "circle_gone");
    assert!((kept.main.as_str(), kept.seed) == ("nebula", 0.1234) && rings_of("nebula").iter().any(|r| r == ring(&kept)), "{kept:?}");
    let retired = keep(&plain, "x", "_halo", "circle_bars");
    assert!(worlds().contains(&retired.main) && rings_of(&retired.main).iter().any(|r| r == ring(&retired)), "{retired:?}");
    assert_eq!(keep(&pinned, "Pinned Song", "nebula", "circle_none").main, last);
}

/// A look asked for with a seed (the app's picture of it): that seed, and the ring that goes with it, whatever was made before and
/// whatever the dice say; the ring follows the song's energy, and the seed picks between near ones.
#[test]
fn a_seed_brings_its_ring() {
    let plain = cfg(json!({}));
    let world = visuals(&MAN).into_iter().find(|v| rings_of(v).len() > 1).unwrap();
    let ids = rings_of(world);
    let ask = |c: &Value, seed: f64, mood: Mood, dice: u64| {
        let mut state = json!({"recent_circles": ids[..2]}).as_object().unwrap().clone();
        Picker::new(&ROOT, c).unwrap().choose("x", true, &mut state, &mut Random::new(dice), mood, Some(world), Some(seed)).unwrap()
    };
    let ring_for = |mood: Mood, seed: f64| Picker::new(&ROOT, &plain).unwrap().ring_for(world, mood, seed).unwrap();
    for mood in [None, Some((0.1, 0.5)), Some((0.9, 0.5))] {
        for seed in [0.0, 0.37, 0.8123, 1.0] {
            let want = ring_for(mood, seed);
            assert!(ids.contains(&want));
            for dice in 0..6 {
                let l = ask(&plain, seed, mood, dice);
                assert_eq!((l.main.as_str(), l.seed, ring(&l)), (world, seed, want.as_str()), "{mood:?} {seed}");
            }
        }
    }
    let rings = |e: f64| (0..200).map(|k| ring_for(Some((e, 0.5)), f64::from(k) / 200.0)).collect::<Vec<_>>();
    let force = |e: f64| rings(e).iter().map(|r| MAN.get(r).unwrap().num("energy", 0.0)).sum::<f64>();
    assert!(force(0.95) > force(0.05) && rings(0.5).iter().collect::<HashSet<_>>().len() > 1, "the ring must follow the song and vary with the seed");
    let style = ids.last().unwrap();
    let chosen = |circle: bool| cfg(json!({"circle": circle, "rings": {world: style.trim_start_matches("circle_")}}));
    assert_eq!(ring(&ask(&chosen(true), 0.5, Some((0.1, 0.5)), 0)), style, "the ring chosen for the look wins");
    assert_eq!(ring(&ask(&chosen(false), 0.5, Some((0.1, 0.5)), 0)), "circle_none", "rings off: none");
    let own = |seed| Picker::new(&ROOT, &plain).unwrap().choose("x", true, &mut Map::new(), &mut Random::new(1), Some((0.5, 0.5)), None, seed).unwrap().seed;
    assert_eq!(own(Some(0.5)), own(None), "a seed goes with a look that was asked for, not with one picked here");
}

/// Calm songs get calm scenes and calm ring styles, and a batch varies.
#[test]
fn the_mood_chooses() {
    let c = cfg(json!({}));
    let (calm, wild) = (pick(&c, "x", 0, Some((0.05, 0.3)), None), pick(&c, "x", 0, Some((0.95, 0.3)), None));
    let energy = |id: &str| MAN.get(id).unwrap().mood().0;
    assert!(energy(&calm.main) < 0.4 && energy(&wild.main) > 0.4, "{} {}", calm.main, wild.main);
    let of = |id: &str| MAN.get(id).unwrap().num("energy", 0.0);
    assert_eq!(of(ring(&calm)), rings_of(&calm.main).iter().map(|r| of(r)).fold(f64::INFINITY, f64::min));
    assert_eq!(calm.mood, Some((0.05, 0.3)));
    let (picker, mut state) = (Picker::new(&ROOT, &c).unwrap(), Map::new());
    let mains: HashSet<String> =
        (0..3).map(|seed| picker.choose("x", true, &mut state, &mut Random::new(seed), Some((0.5, 0.5)), None, None).unwrap().main).collect();
    assert_eq!(mains.len(), 3, "recently used scenes must step aside");
    let middle = mood::Measure { kick: 2.286, hit: 1.855, drops: 0.415, energy: 0.623, tone: 625.0, cover: 0.396 };
    assert_eq!(mood::place(&middle, &mood::Scale::default()), (0.5, 0.5), "the catalogue's middle");
}

/// Every look "Fits each song" can choose from is chosen for some songs, whatever kind of library it is: none stands so near others on the
/// mood map that it hardly ever wins, as the ten newest did until 2026-12-22 (0.7 % of the songs, where an even share is 4.3 %).
#[test]
fn every_look_gets_songs() {
    let c = cfg(json!({}));
    let (picker, mut rng) = (Picker::new(&ROOT, &c).unwrap(), Random::new(11));
    let mut got: std::collections::BTreeMap<String, usize> = worlds().into_iter().map(|id| (id, 0)).collect();
    const SONGS: usize = 6000;
    let mut state = Map::new();
    for _ in 0..SONGS {
        let mood = (rng.random(), rng.random());
        *got.get_mut(&picker.choose("x", true, &mut state, &mut rng, Some(mood), None, None).unwrap().main).unwrap() += 1;
    }
    let share = |n: usize| n as f64 * got.len() as f64 / SONGS as f64; // 1: an even one
    assert!(got.len() >= 23 && got.values().all(|&n| (0.45..1.9).contains(&share(n))), "{:?}", got.iter().map(|(k, &n)| (k, share(n))).collect::<Vec<_>>());
}

/// A look that lays the badge on something of its own (badge_print) is a badge look, plays the badge's bars and leaves no disc for the
/// badge to be laid over a second time. Without "disc_meter" the bars stand still as they are printed.
#[test]
fn a_look_that_prints_the_badge_plays_its_bars() {
    let prints: Vec<_> = MAN.0.iter().filter(|m| !m.on("wrap") && ["badge_print(", "badge_ball("].iter().any(|f| text(&m.id).contains(f))).collect();
    assert!(prints.iter().any(|m| m.id == "saturn"));
    for m in prints {
        assert!(m.is_emblem() && m.on("disc_meter") && m.str("cover") == "world", "{}", m.id);
    }
}

fn text(id: &str) -> String {
    std::fs::read_to_string(ROOT.join(format!("shaders/scenes/{id}.glsl"))).unwrap()
}

/// The looks with an object of their own that a song can have its badge laid round (the owner's list, 2026-12-22), and no other, have the
/// code for it, all of it under #ifdef WF_WRAP: the look without it is not touched.
#[test]
fn the_looks_that_lay_the_badge_on_their_object() {
    let mut laying: Vec<&str> = MAN.0.iter().filter(|m| m.on("wrap") && !m.on("wrapped")).map(|m| m.id.as_str()).collect();
    laying.sort_unstable();
    assert_eq!(laying, ["blob", "clouds", "eclipse", "eclipse_ii", "ocean", "orbit", "periapsis"]);
    let these = |is: fn(&Meta) -> bool| MAN.0.iter().filter(|m| is(m)).map(|m| m.id.as_str()).collect::<Vec<_>>();
    assert_eq!(these(Meta::always_laid), ["first_light", "revolution"], "the planet's face and the record's label are the badge, whatever the song says");
    assert_eq!(these(|m| m.str("wrapped") == "own"), ["faultline"], "a badge of the user's own stands in its gap, else the cover");
    let gap = MAN.get("faultline").unwrap();
    let picks = |badge: &str| Tuning { badge: Some(badge.into()), ..Tuning::default() };
    assert!(gap.lays_badge(None, "mine.png") && !gap.lays_badge(None, "") && gap.lays_badge(Some(&picks("other.png")), ""));
    assert!(!gap.lays_badge(Some(&picks("cover")), "mine.png"), "the song has its cover there");
    for m in MAN.0.iter() {
        assert_eq!(text(&m.id).contains("#ifdef WF_WRAP"), m.on("wrap") && !m.always_laid(), "{}", m.id);
        assert!(!m.on("wrap") || (0.2..2.0).contains(&m.num("wrap", 0.0)), "{}: \"wrap\" is how large the badge is there at its middle", m.id);
    }
}

/// The channel's own look: asked for, never picked. The looks under Pick are among those picked for a song (the owner, 2026-12-22).
#[test]
fn a_look_is_asked_for_by_name() {
    let c = cfg(json!({}));
    let meta = |id: &str| MAN.get(id).unwrap();
    assert!(meta("emblem").has_role("optin") && meta("emblem").is_emblem());
    // Glasswing and Cymatics are looks of their own, not versions of Default (the owner, 2026-12-15)
    assert!(["default_v4", "cymatics"].iter().all(|id| meta(id).get("roles") == &json!(["main"])));
    assert!(meta("default_v4").is_emblem() && rings_of("default_v4") == ["circle_none"] && meta("default_v4").str("title") == "Glasswing");
    let ask = |name: &str| resolve(name, &c, &MAN).unwrap();
    for name in ["d4", "v4", "default4", "Default v4", "default_v4", "Glasswing", "glasswing"] {
        assert_eq!(ask(name).as_deref(), Some("default_v4"), "{name}"); // its name; its id stays
    }
    assert_eq!((meta("periapsis").str("title"), ask("Gargantua").as_deref()), ("Gargantua", Some("periapsis")));
    assert_eq!(
        (ask("random"), ask(""), ask("default").as_deref(), ask(" D ").as_deref(), ask("ocean").as_deref()),
        (None, None, Some("emblem"), Some("emblem"), Some("ocean"))
    );
    assert_eq!(resolve("default", &cfg(json!({"default": "default_v4"})), &MAN).unwrap().as_deref(), Some("default_v4"));
    assert!(["nope", "circle_bars", "_disctest"].iter().all(|bad| resolve(bad, &c, &MAN).is_err()));

    let mut rng = Random::new(3);
    let picker = Picker::new(&ROOT, &c).unwrap();
    let mut any = || {
        let mood = (rng.random(), rng.random());
        picker.choose("x", true, &mut Map::new(), &mut rng, Some(mood), None, None).unwrap().main
    };
    let picks: HashSet<String> = (0..300).map(|_| any()).collect();
    assert!(picks.len() >= 15 && ["emblem", "default_v2", "default_v3", "ridgeline"].iter().all(|id| !picks.contains(*id)), "{picks:?}");
    let l = pick(&c, "Aurora Pulse", 3, None, Some("emblem")); // asking beats a pin
    assert_eq!((l.main.as_str(), ring(&l), l.palette.as_str()), ("emblem", "circle_none", "cover"));
    assert_eq!(pick(&cfg(json!({"emblem_colors": "emblem"})), "x", 3, None, Some("emblem")).palette, "emblem");

    // a song's look is remembered outside the video folder
    let book = std::env::temp_dir().join(format!("waveform-looks-{}.json", std::process::id()));
    let other = pick(&c, "x", 5, Some((0.3, 0.3)), None);
    remember(&book, &l, "A & B (x)").unwrap();
    remember(&book, &other, "Other").unwrap();
    assert_eq!((recall(&book, "A & B (x)"), recall(&book, "Other"), recall(&book, "none")), (Some(l), Some(other), None));
    std::fs::remove_file(&book).unwrap();
}
