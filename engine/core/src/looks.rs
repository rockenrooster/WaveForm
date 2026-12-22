//! Choose a look for a song: main scene (world), optional drop scene, ring style, palette, seed.
//!
//! Given the song's mood (crate::mood), the main scene is the one that fits it: the nearest on the (energy, brightness) map in
//! each scene's meta. Scenes used for the last few songs step aside so a batch does not look all the same. The ring style comes
//! from the world's own "rings" list and follows the song's energy the same way.
//!
//! A look can also be asked for (make --look, the menu): "random" is the above, "default" is the channel's own look
//! (config.toml [look] default: the badge with the bars round it and the cover as a faint backdrop), or one visual by name. The
//! channel looks (emblem and the numbered versions of Default) have the role "optin": they are never picked by the program. Nor
//! is a "legacy" visual (ridgeline): retired, kept, there when asked for by name.
//!
//! config.toml [look]:
//!
//! - pin: {song title: scene} decides outright (unless a look was asked for).
//! - title_pairing (default false, or --pair-titles): a song whose title has a scene's affinity word at a word start gets that
//!   scene, if the scene was not used for one of the last 3 songs.
//! - circle = false: every song gets the ring style "none" (disc, rim and shared effects only).
//! - rings: {world: style}: that world's ring, when its "rings" list has it (the app's Ring row, user.json).
//!
//! Without a mood, shuffle bags give variety: no scene or ring style repeats until every one has been used. Palettes come from
//! the album cover, or from their own bag. The generator is Python's (crate::random): a seed drew the same looks when this was
//! Python.

use std::path::Path;

use serde_json::{Map, Value, json};

use crate::random::Random;
use crate::scenes::{self, Manifest, Meta};
use crate::{config, py};

#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// scene id
    pub main: String,
    pub drop: Option<String>,
    /// palettes.json name, or "cover": colours from the album cover, or "emblem": WaveForm's own
    pub palette: String,
    /// 0..1, 4 decimals
    pub seed: f64,
    /// ring style, circle_*.glsl, drawn around the world's disc
    pub circle: Option<String>,
    /// [energy, brightness] the scene was fitted to (mood::place)
    pub mood: Option<(f64, f64)>,
}

impl Look {
    /// As looks.json keeps it.
    pub fn json(&self) -> Value {
        json!({"main": self.main, "drop": self.drop, "circle": self.circle, "palette": self.palette, "seed": self.seed,
               "mood": self.mood.map(|(e, b)| [e, b])})
    }

    /// A look a file holds (looks.json, a sidecar); None when it lacks its scene or seed.
    pub fn read(v: &Value) -> Option<Look> {
        let text = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
        Some(Look {
            main: text("main")?,
            drop: text("drop"),
            palette: v.get("palette").map_or(Some("cover".to_owned()), |p| p.as_str().map(str::to_owned))?,
            seed: v.get("seed")?.as_f64()?,
            circle: text("circle"),
            mood: v.get("mood").and_then(|m| Some((m.get(0)?.as_f64()?, m.get(1)?.as_f64()?))),
        })
    }
}

/// Everything the picker reads: the scenes, the palettes' names and the settings.
pub struct Picker<'a> {
    pub root: &'a Path,
    pub man: Manifest,
    palettes: Vec<String>,
    cfg: &'a Value,
}

/// An affinity word at the start of a word of the title. Word start, not substring: "low" must not fire inside "Halloween".
fn matches(meta: &Meta, title: &str) -> bool {
    let t = title.to_lowercase();
    let words = meta.get("affinity").as_array().into_iter().flatten().filter_map(Value::as_str);
    words
        .into_iter()
        .any(|w| t.match_indices(w).any(|(i, _)| t[..i].chars().next_back().is_some_and(py::is_word) != t[i..].chars().next().is_some_and(py::is_word)))
}

fn strings(state: &Map<String, Value>, key: &str) -> Vec<String> {
    state.get(key).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
}

/// Take one item from the shuffle bag state[key], refilling it when it runs out.
fn draw(key: &str, candidates: &[String], state: &mut Map<String, Value>, rng: &mut Random) -> Result<String, String> {
    if candidates.is_empty() {
        return Err(format!("nothing to choose from: check the [look] {key} list in config.toml"));
    }
    let held = strings(state, key);
    let mut bag: Vec<String> = held.iter().filter(|k| candidates.contains(k)).cloned().collect();
    if bag.is_empty() {
        bag = candidates.to_vec();
    }
    let pick = rng.choice(&bag).clone();
    bag.remove(bag.iter().position(|k| *k == pick).unwrap());
    let others = held.into_iter().filter(|k| !candidates.contains(k)); // other worlds' styles stay in the bag
    state.insert(key.into(), others.chain(bag).collect::<Vec<_>>().into());
    Ok(pick)
}

/// 1 for a scene not used lately, 0.3 if one of the last 3 songs had it, 0.6 for the 3 before.
fn fresh(k: &str, recent: &[String]) -> f64 {
    recent.iter().rev().position(|r| r == k).map_or(1.0, |i| if i < 3 { 0.3 } else { 0.6 })
}

/// Python's x ** 2: the C runtime's pow.
fn squared(x: f64) -> f64 {
    x.powf(std::hint::black_box(2.0))
}

/// max(ids, key=score): the first of the best.
fn best(ids: &[String], mut score: impl FnMut(&str) -> f64) -> String {
    let mut top = (f64::NEG_INFINITY, &ids[0]);
    for k in ids {
        let s = score(k);
        if s > top.0 {
            top = (s, k);
        }
    }
    top.1.clone()
}

/// A number 0..1 that is always the same for the same text (FNV-1a, 64 bits).
fn chance(text: &str) -> f64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)) as f64 / 2f64.powi(64)
}

/// Short names the menu and --look take besides a scene's own.
fn alias(name: &str) -> &str {
    match name {
        "d2" | "v2" | "default2" => "default_v2",
        "d3" | "v3" | "default3" => "default_v3",
        // Default v4's name since it was finished is Glasswing (its id stays)
        "d4" | "v4" | "default4" | "default v4" | "glasswing" => "default_v4",
        "gargantua" => "periapsis", // the same way
        name => name,
    }
}

/// The visuals a look can be asked for by name: every world, new worlds waiting for the owner (role "pick"), the channel
/// looks (role "optin") and the legacy ones (role "legacy": kept, shown last, never picked for a song by the program).
pub fn visuals(man: &Manifest) -> Vec<&str> {
    man.0.iter().filter(|m| ["main", "pick", "optin", "legacy"].iter().any(|r| m.has_role(r))).map(|m| m.id.as_str()).collect()
}

/// The channel's own look ([look] default).
pub fn default_look(cfg: &Value) -> &str {
    cfg["look"]["default"].as_str().unwrap_or("emblem")
}

/// What was asked for (--look, the menu) as a scene id: None for "random" or nothing (each song gets the visual that fits
/// it), the channel look for "default", else that visual. An error, naming the choices, when there is no such visual.
pub fn resolve(name: &str, cfg: &Value, man: &Manifest) -> Result<Option<String>, String> {
    let name = py::strip(name).to_lowercase();
    if matches!(name.as_str(), "random" | "r" | "") {
        return Ok(None);
    }
    let ids = visuals(man);
    let id = if matches!(name.as_str(), "default" | "d" | "d1" | "v1" | "default_v1") { default_look(cfg) } else { alias(&name) };
    if !ids.contains(&id) {
        return Err(format!("no visual called \"{id}\". Choose random, default or one of: {}", ids.join(", ")));
    }
    Ok(Some(id.to_owned()))
}

impl<'a> Picker<'a> {
    pub fn new(root: &'a Path, cfg: &'a Value) -> Result<Picker<'a>, String> {
        Ok(Picker { root, man: scenes::manifest(root)?, palettes: scenes::palette_names(root)?, cfg })
    }

    fn look(&self, key: &str) -> &Value {
        &self.cfg["look"][key]
    }

    fn circles_on(&self) -> bool {
        self.look("circle").as_bool().unwrap_or(true)
    }

    fn allowed(&self, id: &str) -> bool {
        self.look("scenes").as_array().is_none_or(|only| only.is_empty() || only.iter().any(|k| k == id))
    }

    /// Put away in the app: not chosen for a song, only when it is asked for by name.
    fn hidden(&self, id: &str) -> bool {
        self.look("hidden").as_array().is_some_and(|h| h.iter().any(|k| k == id))
    }

    /// The ring styles (circle_* scene ids) the world accepts; only "none" when [look] circle is off.
    pub fn ring_ids(&self, main: &str) -> Result<Vec<String>, String> {
        if !self.circles_on() {
            return Ok(vec!["circle_none".into()]);
        }
        let meta = self.man.get(main).ok_or_else(|| format!("no scene {main:?}"))?;
        Ok(scenes::disc_spec(self.root, meta)?.1.into_iter().map(|r| format!("circle_{r}")).collect())
    }

    /// A ring style from the world's "rings" list. The one chosen for the world ([look] rings, the app's Ring row) when it
    /// lists it. Else, with a mood: the style whose energy (meta 1..3) is nearest the song's, the last two used stepping
    /// aside. Without: a shuffle bag.
    pub fn pick_circle(&self, state: &mut Map<String, Value>, rng: &mut Random, mood: Option<(f64, f64)>, main: &str) -> Result<String, String> {
        let ids = self.ring_ids(main)?;
        let own = format!("circle_{}", self.look("rings")[main].as_str().unwrap_or("None"));
        let recent = strings(state, "recent_circles");
        let pick = if ids.len() == 1 {
            ids[0].clone()
        } else if ids.contains(&own) {
            own
        } else if let Some((energy, _)) = mood {
            let last = &recent[recent.len().saturating_sub(2)..];
            best(&ids, |k| {
                let e = self.man.get(k).map_or(1.0, |m| m.num("energy", 1.0));
                (-0.5 * squared(((e - 1.0) / 2.0 - energy) / 0.3)).exp() * if last.iter().any(|r| r == k) { 0.3 } else { 1.0 } * rng.uniform(0.7, 1.3)
            })
        } else {
            draw("circles", &ids, state, rng)?
        };
        push_last(state, "recent_circles", recent, &pick, 4);
        Ok(pick)
    }

    /// The ring a look asked for with a seed gets: a picture of it and its video must have the same one, so it follows from the look,
    /// the song's mood and the seed alone (pick_circle draws lots and remembers the songs before). The ring chosen for the look when
    /// it lists it; else the style whose energy is near the song's, the seed deciding between near ones.
    pub fn ring_for(&self, main: &str, mood: Option<(f64, f64)>, seed: f64) -> Result<String, String> {
        let ids = self.ring_ids(main)?;
        let own = format!("circle_{}", self.look("rings")[main].as_str().unwrap_or("None"));
        if ids.contains(&own) {
            return Ok(own);
        }
        let energy = mood.map_or(0.5, |m| m.0);
        Ok(best(&ids, |k| {
            let e = self.man.get(k).map_or(1.0, |m| m.num("energy", 1.0));
            (-0.5 * squared(((e - 1.0) / 2.0 - energy) / 0.3)).exp() * (0.7 + 0.6 * chance(&format!("{k}|{seed:.4}")))
        }))
    }

    /// The look's palette: "cover" (colours from the album cover), a palettes.json name, or, for the channel look only,
    /// "emblem" (WaveForm's own colours; config.toml [look] emblem_colors).
    fn palette(&self, main: &str, state: &mut Map<String, Value>, rng: &mut Random, saved: Option<&str>) -> Result<String, String> {
        if self.man.get(main).is_some_and(Meta::is_emblem) {
            return Ok(saved.filter(|s| ["cover", "emblem"].contains(s)).or(self.look("emblem_colors").as_str()).unwrap_or("cover").to_owned());
        }
        if self.look("palette_source") == "cover" {
            return Ok("cover".into());
        }
        if let Some(s) = saved.filter(|s| self.palettes.iter().any(|p| p == s)) {
            return Ok(s.to_owned());
        }
        let only = self.look("palettes").as_array().filter(|a| !a.is_empty());
        let from: Vec<String> = self.palettes.iter().filter(|p| only.is_none_or(|o| o.iter().any(|k| k == p.as_str()))).cloned().collect();
        draw("palettes", &from, state, rng)
    }

    fn pin(&self, title: &str) -> Result<Option<String>, String> {
        match self.look("pin").get(title) {
            None | Some(Value::Null) => Ok(None),
            Some(pin) => match pin.as_str().filter(|p| self.man.get(p).is_some()) {
                Some(p) => Ok(Some(p.to_owned())),
                None => Err(format!("config.toml [look.pin] pins \"{title}\" to \"{}\", which is not a scene", py::show(pin))),
            },
        }
    }

    /// state holds the shuffle bags and the recently used scenes; changed. mood: (energy, brightness) from mood::place, or
    /// None to draw from the shuffle bag. want: a scene id that was asked for (resolve): that visual, whatever the song and
    /// its pin. seed: with want, the variation of it that was asked for (the app: the one its picture shows), and the ring that goes
    /// with it (ring_for). None: one drawn here.
    #[allow(clippy::too_many_arguments)]
    pub fn choose(
        &self,
        title: &str,
        has_drops: bool,
        state: &mut Map<String, Value>,
        rng: &mut Random,
        mood: Option<(f64, f64)>,
        want: Option<&str>,
        seed: Option<f64>,
    ) -> Result<Look, String> {
        let mut mains: Vec<String> = self.man.0.iter().filter(|m| m.has_role("main") && self.allowed(&m.id)).map(|m| m.id.clone()).collect();
        if mains.is_empty() {
            return Err("nothing to choose from: check the [look] scenes list in config.toml".into());
        }
        if mains.iter().any(|k| !self.hidden(k)) {
            mains.retain(|k| !self.hidden(k)); // (every one put away: they all count again, a song needs a look)
        }
        let recent = strings(state, "recent");
        let last3 = &recent[recent.len().saturating_sub(3)..];
        let paired: Vec<String> = if self.look("title_pairing").as_bool().unwrap_or(false) {
            mains.iter().filter(|k| self.man.get(k).is_some_and(|m| matches(m, title)) && fresh(k, last3) == 1.0).cloned().collect()
        } else {
            Vec::new()
        };
        let main = match want.map(str::to_owned).map_or_else(|| self.pin(title), |w| Ok(Some(w)))? {
            Some(main) => main,
            None => match mood {
                None if !paired.is_empty() => rng.choice(&paired).clone(),
                None => draw("scenes", &mains, state, rng)?,
                // the scene nearest the song on the mood map; energy counts more than brightness
                Some((e, b)) => best(if paired.is_empty() { &mains } else { &paired }, |k| {
                    let (se, sb) = self.man.get(k).map_or((0.5, 0.5), Meta::mood);
                    (-0.5 * (squared((se - e) / 0.22) + squared((sb - b) / 0.35))).exp() * fresh(k, &recent) * rng.uniform(0.85, 1.15)
                }),
            },
        };
        let mut bag = strings(state, "scenes");
        if let Some(i) = bag.iter().position(|k| *k == main) {
            bag.remove(i);
            state.insert("scenes".into(), bag.into());
        }
        push_last(state, "recent", recent, &main, 6);
        let palette = self.palette(&main, state, rng, None)?;
        let mut drop = None;
        if has_drops && rng.random() < self.look("drop_scene_chance").as_f64().unwrap_or(0.0) {
            let m = self.man.get(&main).ok_or_else(|| format!("no scene {main:?}"))?;
            // blob (energy 3, geometry) gets no partner on purpose: it carries a drop alone
            let fits = |d: &&Meta| {
                d.has_role("drop") && d.id != main && self.allowed(&d.id) && d.num("energy", 1.0) >= m.num("energy", 1.0) && d.get("family") != m.get("family")
            };
            let partners: Vec<String> = self.man.0.iter().filter(fits).map(|d| d.id.clone()).collect();
            if !partners.is_empty() {
                drop = Some(rng.choice(&partners).clone());
            }
        }
        if let (Some(_), Some(seed)) = (want, seed.map(|s| py::round_to(s, 4))) {
            let circle = Some(self.ring_for(&main, mood, seed)?);
            return Ok(Look { main, drop, palette, seed, circle, mood });
        }
        let seed = py::round_to(rng.random(), 4);
        let circle = Some(self.pick_circle(state, rng, mood, &main)?);
        Ok(Look { main, drop, palette, seed, circle, mood })
    }

    /// A saved look brought up to today's settings for a keep-look re-render: the scene and seed stay, unless the song is
    /// pinned elsewhere or the scene no longer exists (then the whole look is picked again). The ring is picked again when
    /// it is missing or not in the world's rings list any more. No drop scene while drop_scene_chance is 0; cover colours
    /// when palette_source is "cover" (the channel look keeps the colours it was made with).
    pub fn keep(
        &self,
        look: &Look,
        title: &str,
        has_drops: bool,
        state: &mut Map<String, Value>,
        rng: &mut Random,
        mood: Option<(f64, f64)>,
    ) -> Result<Look, String> {
        let pin = self.pin(title)?;
        if !visuals(&self.man).contains(&look.main.as_str()) || pin.is_some_and(|p| p != look.main) {
            return self.choose(title, has_drops, state, rng, mood, None, None);
        }
        let drops = self.look("drop_scene_chance").as_f64().unwrap_or(0.0) != 0.0;
        let drop = look.drop.clone().filter(|d| drops && self.man.get(d).is_some());
        let palette = self.palette(&look.main, state, rng, Some(&look.palette))?;
        let circle = match &look.circle {
            Some(c) if self.ring_ids(&look.main)?.contains(c) => c.clone(),
            _ => self.pick_circle(state, rng, mood, &look.main)?,
        };
        Ok(Look { drop, palette, circle: Some(circle), ..look.clone() })
    }
}

fn push_last(state: &mut Map<String, Value>, key: &str, mut held: Vec<String>, new: &str, most: usize) {
    held.push(new.to_owned());
    held.drain(..held.len().saturating_sub(most));
    state.insert(key.into(), held.into());
}

/// Keep a song's look in looks.json (the engine's folder): the copy that does not live beside the videos. A video folder
/// gets emptied, and with the sidecars every song's scene, ring and seed would go.
pub fn remember(path: &Path, look: &Look, title: &str) -> Result<(), String> {
    let refused = |e: String| {
        format!(
            "{} could not be read ({e}); it holds every song's look, so it was left as it is. Fix it or close what holds it, then render again.",
            path.display()
        )
    };
    let mut book = Map::new();
    for attempt in 0.. {
        // another engine process may be replacing it this moment
        match std::fs::read_to_string(path) {
            Ok(text) => {
                match serde_json::from_str(&text).map_err(|e| refused(e.to_string()))? {
                    Value::Object(b) => book = b,
                    _ => return Err(format!("{} is not a table of looks; it was left as it is.", path.display())),
                }
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
            Err(e) if matches!(e.raw_os_error(), Some(5 | 32 | 33)) && attempt < 19 => std::thread::sleep(std::time::Duration::from_millis(50)),
            Err(e) => return Err(refused(e.to_string())), // never write over every other song's look
        }
    }
    book.insert(title.into(), look.json());
    let mut all: Vec<(String, Value)> = book.into_iter().collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    config::write_atomic(path, py::dumps(&Value::Object(all.into_iter().collect()), Some(1), true).as_bytes()).map_err(|e| format!("{}: {e}", path.display()))
}

/// The look remember() kept for this song.
pub fn recall(path: &Path, title: &str) -> Option<Look> {
    Look::read(serde_json::from_str::<Value>(&std::fs::read_to_string(path).ok()?).ok()?.get(title)?)
}

/// The shuffle bags and the recently used scenes ({} when there are none yet, or the file is broken).
pub fn load_state(path: &Path) -> Map<String, Value> {
    std::fs::read_to_string(path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

pub fn save_state(path: &Path, state: &Map<String, Value>) -> Result<(), String> {
    config::write_atomic(path, py::dumps(&Value::Object(state.clone()), None, true).as_bytes()).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixtures() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/looks")
    }

    /// The same draws from the same generator, the same picks: made-up scenes (fixtures\looks), many songs, moods, pins and
    /// settings, one shuffle bag through each run.
    #[test]
    fn picks_what_python_picks() {
        let root = fixtures();
        let cases: Vec<Value> = serde_json::from_slice(&std::fs::read(root.join("picks.json")).unwrap()).unwrap();
        let mut picks = 0;
        for run in &cases {
            let picker = Picker::new(&root, &run["cfg"]).ok().unwrap();
            let mut rng = Random::new(run["seed"].as_u64().unwrap());
            let mut state = Map::new();
            for song in run["songs"].as_array().unwrap() {
                let mood = song["mood"].as_array().map(|m| (m[0].as_f64().unwrap(), m[1].as_f64().unwrap()));
                let (title, drops) = (song["title"].as_str().unwrap(), song["drops"].as_bool().unwrap());
                let got = match Look::read(&song["saved"]) {
                    Some(saved) => picker.keep(&saved, title, drops, &mut state, &mut rng, mood),
                    None => picker.choose(title, drops, &mut state, &mut rng, mood, song["want"].as_str(), song["ask"].as_f64()),
                };
                let got = got.map_or_else(Value::from, |l| l.json());
                assert_eq!(got, song["look"], "{} {title}", run["cfg"]["look"]);
                assert_eq!(Value::Object(state.clone()), song["state"], "{title}");
                picks += 1;
            }
        }
        assert!(picks > 500);
    }

    /// A look put away in the app is never picked for a song, but is there when it is asked for; with all of them put away, all count.
    #[test]
    fn a_hidden_look_is_not_picked() {
        let root = fixtures();
        let mains: Vec<String> = scenes::manifest(&root).unwrap().0.iter().filter(|m| m.has_role("main")).map(|m| m.id.clone()).collect();
        assert!(mains.len() > 2);
        let picks = |hidden: &[String]| {
            let cfg = json!({"look": {"hidden": hidden, "palette_source": "cover"}});
            let picker = Picker::new(&root, &cfg).ok().unwrap();
            let (mut rng, mut state) = (Random::new(7), Map::new());
            let mood = |k: usize| Some((k as f64 / 40.0, 1.0 - k as f64 / 40.0));
            let all: std::collections::BTreeSet<String> =
                (0..40).map(|k| picker.choose("x", false, &mut state, &mut rng, mood(k), None, None).unwrap().main).collect();
            assert_eq!(picker.choose("x", false, &mut state, &mut rng, mood(3), Some(&mains[0]), Some(0.5)).unwrap().main, mains[0]);
            all
        };
        assert!(picks(&[]).contains(&mains[0]));
        assert!(!picks(&mains[..1]).contains(&mains[0]));
        assert!(!picks(&mains).is_empty());
    }

    #[test]
    fn a_name_is_a_visual_or_says_what_there_is() {
        let man = scenes::manifest(&fixtures()).unwrap();
        let cfg = json!({"look": {"default": "badge"}});
        assert_eq!(resolve(" Random ", &cfg, &man), Ok(None));
        assert_eq!(resolve("d", &cfg, &man), Ok(Some("badge".into())));
        assert_eq!(resolve("ALPHA", &cfg, &man), Ok(Some("alpha".into())));
        assert_eq!(
            resolve("sun", &cfg, &man),
            Err("no visual called \"sun\". Choose random, default or one of: alpha, badge, beta, delta, epsilon, gamma, old".into())
        );
    }

    #[test]
    fn looks_are_remembered() {
        let path = std::env::temp_dir().join(format!("waveform-looks-{}.json", std::process::id()));
        let look = Look { main: "alpha".into(), drop: None, palette: "cover".into(), seed: 0.25, circle: Some("circle_none".into()), mood: Some((0.5, 0.125)) };
        remember(&path, &look, "Zed").unwrap();
        remember(&path, &Look { mood: None, ..look.clone() }, "Caf\u{e9}").unwrap();
        assert_eq!((recall(&path, "Zed"), recall(&path, "Nope")), (Some(look), None));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("{\n \"Caf\\u00e9\": {\n  \"main\": \"alpha\",\n  \"drop\": null,\n  \"circle\": \"circle_none\","), "{text}");
        std::fs::write(&path, "[]").unwrap();
        assert!(
            remember(
                &path,
                &recall(&path, "x").unwrap_or(Look { main: "a".into(), drop: None, palette: "p".into(), seed: 0.0, circle: None, mood: None }),
                "x"
            )
            .is_err()
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[]"); // left as it is
        std::fs::remove_file(&path).unwrap();
    }
}
