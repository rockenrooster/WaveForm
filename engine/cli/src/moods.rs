//! dev moods: where each song of the library lies on the mood map, on the 38 songs' scale and on the library's own (mood::Scale), and how
//! often "Fits each song" gives each look: many batches of the whole library, each in another order. A look that is hardly ever picked
//! stands too near others on the map (its meta "mood").
//!
//!     waveform-engine dev moods [folder] [--again]
//!
//! A song's measures are taken from .cache\\moods.json when they are there (--again: measured again).

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use serde_json::Map;
use waveform_core::looks::Picker;
use waveform_core::mood::{Book, Measure, Scale, place};
use waveform_core::random::Random;
use waveform_core::{config, scenes};

const BATCHES: u64 = 300;

pub fn main(root: &Path, args: &[String]) -> Result<(), String> {
    let cfg = config::load(root, None, true)?;
    let again = args.iter().any(|a| a == "--again");
    let songs: Vec<PathBuf> = match args.iter().find(|a| !a.starts_with("--")) {
        Some(dir) => config::songs_in(Path::new(dir)),
        None => crate::runner::World::of(root, &cfg).songs,
    };
    if songs.is_empty() {
        return Err("no songs: dev moods [folder]".into());
    }
    let book = Book::new(root);
    let mut measures: Vec<Measure> = Vec::new();
    for s in &songs {
        let m = match book.measured(s).filter(|_| !again) {
            Some(m) => m,
            None => crate::stage::load_song(root, &cfg, s, 60)?.measure(),
        };
        measures.push(m);
    }
    let own = Scale::of(&measures);
    let force = book.renew(&songs);
    println!(
        "{} songs; the scale in force: {}",
        songs.len(),
        if force.songs == 0 { "the 38 songs'".to_owned() } else { format!("the library's own, of {} songs", force.songs) }
    );
    println!("  the 38 songs' scale   the library's   kick  hit   drops  energy  tone  cover");
    let mut order: Vec<usize> = (0..songs.len()).collect();
    order.sort_by(|a, b| measures[*a].energy.total_cmp(&measures[*b].energy));
    for &i in &order {
        let (m, a, b) = (&measures[i], place(&measures[i], &Scale::default()), place(&measures[i], &own));
        println!(
            "  {:.2} {:.2}             {:.2} {:.2}       {:4.2}  {:4.2}  {:4.2}   {:4.2}    {:4.0}  {:4.2}  {}",
            a.0,
            a.1,
            b.0,
            b.1,
            m.kick,
            m.hit,
            m.drops,
            m.energy,
            m.tone,
            m.cover,
            config::title_of(&songs[i])
        );
    }
    let moods: Vec<(f64, f64)> = measures.iter().map(|m| place(m, &force)).collect();
    let picker = Picker::new(root, &cfg)?;
    let mut got: BTreeMap<String, HashMap<usize, u64>> =
        scenes::manifest(root)?.0.iter().filter(|m| m.has_role("main")).map(|m| (m.id.clone(), HashMap::new())).collect();
    let mut together = 0;
    for batch in 0..BATCHES {
        let (mut rng, mut state) = (Random::new(batch), Map::new());
        let mut order: Vec<(f64, usize)> = (0..songs.len()).map(|i| (rng.random(), i)).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut seen: Vec<String> = Vec::new();
        for (_, i) in order {
            let main = picker.choose("", true, &mut state, &mut rng, Some(moods[i]), None, None)?.main;
            *got.entry(main.clone()).or_default().entry(i).or_default() += 1;
            together += u64::from(seen.iter().rev().take(3).any(|s| *s == main));
            seen.push(main);
        }
    }
    let all = BATCHES * songs.len() as u64;
    println!(
        "\nPicked for ({BATCHES} batches of all {} songs; one of the last three looks again: {:.1} %):",
        songs.len(),
        100.0 * together as f64 / all as f64
    );
    let mut rows: Vec<(u64, String)> = got.iter().map(|(id, by)| (by.values().sum(), id.clone())).collect();
    rows.sort_by(|a, b| b.cmp(a));
    for (n, id) in rows {
        let mut by: Vec<(u64, usize)> = got[&id].iter().map(|(i, n)| (*n, *i)).collect();
        by.sort_by(|a, b| b.cmp(a));
        let most: Vec<String> =
            by.iter().take(4).map(|(n, i)| format!("{} {:.0} %", config::title_of(&songs[*i]), 100.0 * *n as f64 / BATCHES as f64)).collect();
        let (e, b) = picker.man.get(&id).map_or((0.5, 0.5), |m| m.mood());
        println!("  {:5.1} %  {id:<12} [{e:.2}, {b:.2}]  {}", 100.0 * n as f64 / all as f64, most.join(", "));
    }
    Ok(())
}
