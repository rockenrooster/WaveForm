//! waveform-engine make (what "Make Videos.bat" starts): it asks which songs, which look, what to do with finished ones and
//! which quality, each with Enter for the usual answer; or takes the same choices from the command line, for automation.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use waveform_core::{config, difflib, looks, scenes};

use crate::pipeline::title_of;
use crate::runner::{Job, Redo, World, preflight, run};

const HELP: &str = "\
Render music visualizer videos. Without parameters: the simple runner, which asks for everything. The parameters are for automation.

  waveform-engine make [--all | --new | --songs \"Sea of Glass,Unseen\"]
                       [--look random|default|VISUAL] [--quality draft|standard|high] [--force | --keep-look]
                       [--pair-titles] [--no-drops]

  --all            every song
  --new            only songs that have no video yet
  --songs TITLES   comma-separated titles
  --quality NAME   draft, standard or high (default: config.toml)
  --pair-titles    let title words pick the scene (a song called \"Sea ...\" gets the ocean); config.toml title_pairing
  --look LOOK      random: the visual that fits each song (the default). default: the channel's own look. Or one visual by
                   name for every song picked; finished songs are made again with it
  --no-drops       no drop finding: no ring, flash or build (config.toml [timing] drops)
  --force          re-render finished songs with a new look
  --keep-look      re-render finished songs with their saved look";

/// A question, answered in small letters without spaces round it; "q" at the end of the input.
pub fn ask(prompt: &str) -> String {
    print!("{prompt}");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    match std::io::stdin().read_line(&mut line) {
        Ok(n) if n > 0 => line.trim().to_lowercase(),
        _ => "q".into(),
    }
}

/// "1,4,7-9" -> [0, 3, 6, 7, 8] (sorted, unique, 0-based); "a" -> all n.
fn parse_selection(text: &str, n: usize) -> Result<Vec<usize>, String> {
    let text = text.trim().to_lowercase();
    if text == "a" {
        return Ok((0..n).collect());
    }
    let mut picked = std::collections::BTreeSet::new();
    for part in text.split(',').map(str::trim) {
        let (first, last) = part.split_once('-').map_or((part, None), |(a, b)| (a.trim(), Some(b.trim())));
        let number = |s: &str| (!s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())).then(|| s.parse::<usize>().ok()).flatten();
        let (Some(a), Some(b)) = (number(first), last.map_or(number(first), number)) else { return Err(format!("not a number or range: '{part}'")) };
        if a < 1 || a > b || b > n {
            return Err(format!("out of range 1..{n}: '{part}'"));
        }
        picked.extend(a - 1..b);
    }
    Ok(picked.into_iter().collect())
}

fn list_songs(w: &World) {
    let n = w.songs.len();
    println!("StaticTrapeze Visualizer");
    println!("Songs:   {}   ({n} found, {} already rendered)", w.songs_dir.as_deref().unwrap_or(Path::new("")).display(), w.done.len());
    println!("Output:  {}\n", w.out_dir.display());
    let rows = if n > 20 { n.div_ceil(2) } else { n }; // two columns: 38 songs fit one screen
    let cell = |i: usize| {
        let title: String = title_of(&w.songs[i]).chars().take(32).collect();
        format!("{:4}  {title:<32} {:6}", i + 1, if w.done.contains_key(&w.songs[i]) { "[done]" } else { "" })
    };
    for r in 0..rows {
        let line: Vec<String> = [r, r + rows].into_iter().filter(|&i| i < n && (rows < n || i == r)).map(cell).collect();
        println!("{}", line.join("   ").trim_end());
    }
}

/// Question 1: which songs. None: quit.
fn ask_songs(w: &World) -> Option<Vec<PathBuf>> {
    loop {
        let ans = ask("\n1. Songs     numbers and ranges (3   or   1,4,7-9)     a = all     n = new only     q = quit\n> ");
        match ans.as_str() {
            "q" => return None,
            "n" => {
                let new: Vec<PathBuf> = w.songs.iter().filter(|s| !w.done.contains_key(*s)).cloned().collect();
                if !new.is_empty() {
                    return Some(new);
                }
                println!("  Every song already has a video.");
            }
            _ => match parse_selection(&ans, w.songs.len()) {
                Ok(sel) => return Some(sel.into_iter().map(|i| w.songs[i].clone()).collect()),
                Err(e) => println!("  {e}"),
            },
        }
    }
}

/// Question 2: which look. Enter = random: None.
fn ask_look(root: &Path, cfg: &Value, n: usize) -> Result<Option<String>, String> {
    let man = scenes::manifest(root)?;
    let names: Vec<&str> = looks::visuals(&man).into_iter().filter(|v| *v != looks::default_look(cfg)).collect();
    let having = |role: &str| -> Vec<&str> { names.iter().copied().filter(|v| man.get(v).is_some_and(|m| m.has_role(role))).collect() };
    let (old, own) = (having("legacy"), having("optin"));
    println!("\n2. Look      for {}", if n == 1 { "this song".into() } else { format!("these {n} songs") });
    println!("   Enter = random    each song gets the visual that fits it");
    println!("   d     = default   the channel look: the emblem, bars round it, the cover behind");
    if own.contains(&"default_v2") {
        println!("   d2    = default_v2   the same with the spikes ring");
    }
    if own.contains(&"default_v3") {
        println!("   d3    = default_v3   the round spectrum with the particle field");
    }
    let rest: Vec<&str> = names.iter().copied().filter(|v| !old.contains(v) && !own.contains(v)).collect();
    println!("   or one visual by name:  {}", rest.join("  "));
    if !old.is_empty() {
        println!("   legacy:  {}", old.join("  "));
    }
    loop {
        let ans = ask("> ");
        match looks::resolve(&ans, cfg, &man) {
            Ok(look) => return Ok(look),
            Err(e) => match difflib::close(&ans, names.iter().copied()) {
                near if near.is_empty() => println!("  {e}"),
                near => println!("  No visual called \"{ans}\". Did you mean: {}?", near.join(", ")),
            },
        }
    }
}

/// Question 3, only when some of the songs picked already have a video: skip them or make them again.
fn ask_redo(n_old: usize, n: usize, look: Option<&str>) -> Redo {
    let which = if n == 1 && n_old == 1 { "It already has a video.".into() } else { format!("{n_old} of these already have a video.") };
    println!("\n3. Done      {which} Made again, a new video goes beside it, the look in its name.");
    if let Some(look) = look {
        // a look was asked for: again means with that look
        return if ask(&format!("   Enter = make again as {look}     s = skip\n> ")) == "s" { Redo::Skip } else { Redo::New };
    }
    match ask("   Enter = skip     r = make again with a new look     k = make again, keep the look\n> ").as_str() {
        "r" => Redo::New,
        "k" => Redo::Keep,
        _ => Redo::Skip,
    }
}

/// Question 4: the quality. Enter = the one in config.toml [video].
fn ask_quality(cfg: &Value) -> String {
    let cur = cfg["video"]["quality"].as_str().unwrap_or("").to_owned();
    let table: Vec<(&String, &Value)> = cfg["quality"].as_object().into_iter().flatten().collect();
    let first = |name: &str| name.chars().next().map(String::from).unwrap_or_default();
    let distinct = table.iter().map(|(n, _)| first(n)).collect::<std::collections::HashSet<_>>().len() == table.len();
    let key = |name: &str| if distinct { first(name) } else { name.to_owned() }; // two presets with the same first letter: type the name
    println!("\n4. Quality");
    for (name, q) in &table {
        let k = if **name == cur { "Enter".into() } else { key(name) };
        println!("   {k:5} = {name:9} {}x{}, {} fps{}", q["width"], q["height"], q["fps"], if *name == "draft" { "   (a quick check)" } else { "" });
    }
    loop {
        let ans = ask("> ");
        if ans.is_empty() {
            return cur;
        }
        if let Some((name, _)) = table.iter().find(|(n, _)| ans == **n || ans == key(n)) {
            return name.to_string();
        }
        println!("  Enter, or one of: {}", table.iter().map(|(n, _)| key(n)).collect::<Vec<_>>().join(", "));
    }
}

/// The simple runner. None: quit.
fn ask_job(root: &Path, cfg: &Value, w: &World) -> Result<Option<Job>, String> {
    list_songs(w);
    let Some(songs) = ask_songs(w) else { return Ok(None) };
    let look = ask_look(root, cfg, songs.len())?;
    let old = songs.iter().filter(|s| w.done.contains_key(*s)).count();
    let redo = if old > 0 { ask_redo(old, songs.len(), look.as_deref()) } else { Redo::Skip };
    if redo == Redo::Skip && old == songs.len() {
        println!("\nNothing to render: {}", if old == 1 { "it already has a video." } else { "they all have a video already." });
        return Ok(None);
    }
    let quality = ask_quality(cfg);
    Ok(Some(Job { songs, look, redo, quality, seed: None, scale: None }))
}

#[derive(Default)]
struct Args {
    all: bool,
    new: bool,
    songs: Option<String>,
    quality: Option<String>,
    pair_titles: bool,
    look: Option<String>,
    no_drops: bool,
    force: bool,
    keep_look: bool,
}

fn parse(args: &[String]) -> Result<Args, String> {
    let mut a = Args::default();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let (name, given) = arg.split_once('=').map_or((arg.as_str(), None), |(n, v)| (n, Some(v.to_owned())));
        let mut value = || given.clone().or_else(|| it.next().cloned()).ok_or_else(|| format!("argument {name}: expected one argument"));
        match name {
            "--all" => a.all = true,
            "--new" => a.new = true,
            "--songs" => a.songs = Some(value()?),
            "--quality" => a.quality = Some(value()?),
            "--pair-titles" => a.pair_titles = true,
            "--look" => a.look = Some(value()?),
            "--no-drops" => a.no_drops = true,
            "--force" => a.force = true,
            "--keep-look" => a.keep_look = true,
            _ => return Err(format!("unrecognized arguments: {arg}")),
        }
    }
    if usize::from(a.all) + usize::from(a.new) + usize::from(a.songs.is_some()) > 1 {
        return Err("--all, --new and --songs: use one of them".into());
    }
    if a.force && a.keep_look {
        return Err("--force and --keep-look: use one of them".into());
    }
    Ok(a)
}

/// The same choices from command line parameters, for automation.
fn from_args(root: &Path, a: &Args, cfg: &Value, w: &World) -> Result<Job, String> {
    let look = looks::resolve(a.look.as_deref().unwrap_or("random"), cfg, &scenes::manifest(root)?)?;
    if look.is_some() && a.keep_look {
        return Err("--keep-look keeps each song's saved look; --look asks for another. Use one of them.".into());
    }
    let songs = if a.all {
        w.songs.clone()
    } else if a.new {
        w.songs.iter().filter(|s| !w.done.contains_key(*s)).cloned().collect()
    } else {
        let mut picked: Vec<PathBuf> = Vec::new();
        for name in a.songs.as_deref().unwrap_or("").split(',').map(str::trim) {
            let small = name.to_lowercase();
            let titles: Vec<String> = w.songs.iter().map(|s| title_of(s).to_lowercase()).collect();
            match titles.iter().position(|t| *t == small) {
                Some(i) if !picked.contains(&w.songs[i]) => picked.push(w.songs[i].clone()),
                Some(_) => {}
                None => {
                    let near = difflib::close(&small, titles.iter().map(String::as_str));
                    let near: Vec<String> = near.iter().filter_map(|n| titles.iter().position(|t| t == n)).map(|i| title_of(&w.songs[i])).collect();
                    let hint = if near.is_empty() { String::new() } else { format!(" Did you mean: {}?", near.join(", ")) };
                    return Err(format!("No song called \"{name}\".{hint}"));
                }
            }
        }
        picked
    };
    let redo = if a.force || look.is_some() {
        Redo::New
    } else if a.keep_look {
        Redo::Keep
    } else {
        Redo::Skip
    }; // asking for a look makes finished songs again
    Ok(Job { songs, look, redo, quality: cfg["video"]["quality"].as_str().unwrap_or("").to_owned(), seed: None, scale: None })
}

pub fn main(root: &Path, args: &[String]) -> Result<i32, String> {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{HELP}");
        return Ok(0);
    }
    let a = match parse(args) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{HELP}\n\nwaveform-engine make: error: {e}");
            return Ok(2);
        }
    };
    let mut cfg = match config::load(root, None, true) {
        Ok(cfg) => cfg,
        Err(e) => {
            println!("Could not read the settings (config.toml, user.json): {e}");
            return Ok(1);
        }
    };
    if a.no_drops {
        cfg["timing"]["drops"] = json!(false);
    }
    if let Some(q) = &a.quality {
        cfg["video"]["quality"] = json!(q);
    }
    if a.pair_titles {
        cfg["look"]["title_pairing"] = json!(true);
    }
    cfg["added_songs"] = json!([]); // the runner lists the songs folder alone
    let w = World::of(root, &cfg);
    let mut bad = preflight(root, &cfg, w.songs_dir.as_deref(), cfg["video"]["quality"].as_str().unwrap_or(""), false)?;
    if bad.is_empty() && w.songs.is_empty() {
        let exts: Vec<String> = config::EXTS.iter().map(|e| format!(".{e}")).collect();
        bad.push(format!("No songs ({}) in {}", exts.join(" "), w.songs_dir.as_deref().unwrap_or(Path::new("")).display()));
    }
    if !bad.is_empty() {
        println!("Cannot start:\n");
        for b in bad {
            println!(" - {b}");
        }
        return Ok(1);
    }
    let simple = !(a.all || a.new || a.songs.is_some()); // no songs named on the command line: ask for everything
    let job = if simple {
        match ask_job(root, &cfg, &w)? {
            Some(job) => job,
            None => return Ok(0),
        }
    } else {
        match from_args(root, &a, &cfg, &w) {
            Ok(job) => job,
            Err(e) => {
                println!("{e}");
                return Ok(1);
            }
        }
    };
    run(root, &job, &mut cfg, &w, simple, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selections() {
        assert_eq!(parse_selection("1,4,7-9", 9), Ok(vec![0, 3, 6, 7, 8]));
        assert_eq!(parse_selection(" A ", 3), Ok(vec![0, 1, 2]));
        assert_eq!(parse_selection("2, 2 - 3", 3), Ok(vec![1, 2]));
        for bad in ["", "x", "0", "4", "3-2", "1-", "1,,2"] {
            assert!(parse_selection(bad, 3).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn parameters() {
        let args = |s: &str| s.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        let a = parse(&args("--songs=Unseen --look nebula --quality draft --no-drops")).ok().unwrap();
        assert_eq!((a.songs.as_deref(), a.look.as_deref(), a.quality.as_deref(), a.no_drops), (Some("Unseen"), Some("nebula"), Some("draft"), true));
        for bad in ["--all --new", "--force --keep-look", "--songs", "--sing"] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
    }
}
