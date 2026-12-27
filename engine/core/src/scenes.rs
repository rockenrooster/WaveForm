//! The scenes as files: their meta, which are listed, what is wrong with them, and the named palettes. No graphics card here: that is
//! waveform-gpu's.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::SystemTime;

use rayon::prelude::*;
use serde_json::{Map, Value};

use crate::{first_light, py, solid};

/// The disc system (docs/ART_DIRECTION.md section 3). A world's meta may set "disc", "rings" and "ring_fx"; these are the
/// defaults: a big centred disc that accepts every ring style.
pub const DISC: [f64; 3] = [0.0, 0.0, 0.36];
pub const RINGS: [&str; 5] = ["bars", "wave", "dots", "scope", "spikes"];

/// What a scene's "roles" may hold (docs/SCENES.md section 1). "pick": a new world that is only used when it is picked by name (the
/// app's Pick gallery) until the owner moves it to "main", where "Fits each song" can choose it. "test": in testing, not in the app at
/// all (no gallery, no render); the preview tool still draws it.
const ROLES: [&str; 7] = ["circle", "drop", "legacy", "main", "optin", "pick", "test"];

/// A world's ring_fx (meta "ring_fx" overrides any of these).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fx {
    pub shade: f64,
    pub rays: f64,
    pub dust: f64,
    pub shock: f64,
    pub rim: f64,
    pub reach: f64,
    pub pulse: f64,
}

impl Default for Fx {
    fn default() -> Fx {
        Fx { shade: 0.6, rays: 1.0, dust: 1.0, shock: 1.0, rim: 1.0, reach: 1.0, pulse: 1.0 }
    }
}

impl Fx {
    const KEYS: [&'static str; 7] = ["shade", "rays", "dust", "shock", "rim", "reach", "pulse"];

    fn slot(&mut self, key: &str) -> Option<&mut f64> {
        Some(match key {
            "shade" => &mut self.shade,
            "rays" => &mut self.rays,
            "dust" => &mut self.dust,
            "shock" => &mut self.shock,
            "rim" => &mut self.rim,
            "reach" => &mut self.reach,
            "pulse" => &mut self.pulse,
            _ => return None,
        })
    }
}

/// A scene's metadata: the JSON inside its leading /* meta {...} */ comment, so adding a scene means adding one file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Meta {
    pub id: String,
    /// "id" first, then the comment's own keys, then "backdrop" when it does not say.
    pub json: Map<String, Value>,
}

impl Meta {
    pub fn get(&self, key: &str) -> &Value {
        self.json.get(key).unwrap_or(&Value::Null)
    }

    /// The look has the badge on its own object whatever a song says ("wrapped": true; Revolution's label).
    pub fn always_laid(&self) -> bool {
        matches!(self.get("wrapped"), Value::Bool(true))
    }

    /// Whether the badge is laid on the look's own object: always (always_laid); when there is one of the user's own, Settings' or one the song picks, and the
    /// song does not have its cover there ("wrapped": "own"; Faultline's gap); or where it can be ("wrap") and the song asks for it.
    pub fn lays_badge(&self, own: Option<&crate::colors::Tuning>, badge: &str) -> bool {
        let theirs = own.and_then(|t| t.badge.as_deref()).map_or(!badge.is_empty(), |pick| pick != "cover");
        self.always_laid() || self.str("wrapped") == "own" && theirs || self.on("wrap") && own.is_some_and(|t| t.wrap)
    }

    pub fn str(&self, key: &str) -> &str {
        self.get(key).as_str().unwrap_or("")
    }

    pub fn num(&self, key: &str, otherwise: f64) -> f64 {
        self.get(key).as_f64().unwrap_or(otherwise)
    }

    /// Python's bool(meta.get(key)).
    pub fn on(&self, key: &str) -> bool {
        match self.get(key) {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => n.as_f64() != Some(0.0),
            Value::String(s) => !s.is_empty(),
            Value::Array(a) => !a.is_empty(),
            Value::Object(o) => !o.is_empty(),
        }
    }

    pub fn has_role(&self, role: &str) -> bool {
        self.get("roles").as_array().is_some_and(|r| r.iter().any(|v| v == role))
    }

    pub fn is_emblem(&self) -> bool {
        self.str("disc_art") == "emblem"
    }

    /// [energy, brightness] of the scene on the mood map.
    pub fn mood(&self) -> (f64, f64) {
        let v = self.get("mood");
        (v[0].as_f64().unwrap_or(0.5), v[1].as_f64().unwrap_or(0.5))
    }
}

pub fn scenes_dir(root: &Path) -> PathBuf {
    root.join("shaders").join("scenes")
}

/// Between "/*", white space, "meta" and the first "*/".
fn meta_comment(src: &str) -> Option<&str> {
    src.match_indices("/*").find_map(|(i, _)| {
        let rest = src[i + 2..].trim_start_matches(py::is_space).strip_prefix("meta")?;
        let rest = rest.trim_start_matches(py::is_space);
        rest.find("*/").map(|end| &rest[..end])
    })
}

/// A text file as Python's read_text gives it: every kind of line end a \n.
pub fn read_text(path: &Path) -> Result<String, String> {
    let s = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(if s.contains('\r') { s.replace("\r\n", "\n").replace('\r', "\n") } else { s })
}

pub fn scene_meta(root: &Path, id: &str) -> Result<Meta, String> {
    let src = read_text(&scenes_dir(root).join(format!("{id}.glsl")))?;
    let mut json = Map::new();
    json.insert("id".into(), id.into());
    if let Some(text) = meta_comment(&src) {
        let own: Map<String, Value> = serde_json::from_str(text).map_err(|e| format!("{id}: its meta comment is not valid JSON ({e})"))?;
        json.extend(own);
    }
    // "backdrop": the look spreads the cover across the frame behind it, so a song's own "fit" and "brightness" change it.
    // Worked out here, so a new look needs no word of it.
    if !json.contains_key("backdrop") {
        let is = json.get("disc_art").is_some_and(|v| v == "emblem") || src.contains("cover_stage(") || src.contains("u_cover_fit");
        json.insert("backdrop".into(), is.into());
    }
    let id = json["id"].as_str().unwrap_or(id).to_owned();
    Ok(Meta { id, json })
}

/// There is a ring of this style (circle_<style>.glsl). One that was there once is taken to stay: every world lists several, and
/// asking a busy disk takes 10 ms each.
pub fn ring_exists(root: &Path, style: &str) -> bool {
    static THERE: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Default::default);
    let path = scenes_dir(root).join(format!("circle_{style}.glsl"));
    let mut there = THERE.lock().unwrap();
    if !there.contains(&path) && path.is_file() {
        there.insert(path.clone());
    }
    there.contains(&path)
}

/// (disc, rings, fx) of a world's meta with the defaults filled in. An error on a malformed value, an unknown ring style or
/// an unknown ring_fx key, naming the scene.
pub fn disc_spec(root: &Path, meta: &Meta) -> Result<([f64; 3], Vec<String>, Fx), String> {
    let id = if meta.id.is_empty() { "?" } else { &meta.id };
    let disc = match meta.json.get("disc") {
        None => Some(DISC),
        Some(v) => v.as_array().and_then(|a| a.iter().map(Value::as_f64).collect::<Option<Vec<f64>>>()).and_then(|a| a.try_into().ok()),
    };
    let disc = disc
        .filter(|d: &[f64; 3]| d[2] > 0.0)
        .ok_or_else(|| format!("{id}: meta 'disc' must be [x, y, radius] with radius > 0, not {}", py::repr(meta.get("disc"))))?;
    let rings: Vec<String> = match meta.json.get("rings") {
        None => RINGS.iter().map(|r| r.to_string()).collect(),
        Some(v) => v.as_array().into_iter().flatten().map(py::show).collect(),
    };
    let missing: Vec<Value> = rings.iter().filter(|r| !ring_exists(root, r)).map(|r| r.as_str().into()).collect();
    if rings.is_empty() || !missing.is_empty() {
        let what = if missing.is_empty() { "empty list".into() } else { py::repr(&Value::Array(missing)) };
        return Err(format!("{id}: meta 'rings' names ring styles that do not exist: {what}"));
    }
    let mut fx = Fx::default();
    let mut extra = Vec::new();
    for (k, v) in meta.get("ring_fx").as_object().into_iter().flatten() {
        match (fx.slot(k), v.as_f64()) {
            (Some(slot), Some(v)) => *slot = v,
            (Some(_), None) => return Err(format!("{id}: ring_fx {k} must be a number, not {}", py::repr(v))),
            (None, _) => extra.push(k.clone()),
        }
    }
    if !extra.is_empty() {
        extra.sort();
        return Err(format!("{id}: unknown ring_fx keys {}; known: {}", py::repr(&Value::from(extra)), Fx::KEYS.join(", ")));
    }
    Ok((disc, rings, fx))
}

/// A scene's meta and what is wrong with it (nothing: empty). The one test for both the scenes the engine lists (manifest)
/// and the check before a release (check_scenes): what CI would refuse never reaches the app either.
fn checked(root: &Path, stem: &str, palettes: &[(String, Vec<String>)]) -> (Meta, Vec<String>) {
    if stem != stem.to_lowercase() {
        return (Meta::default(), vec![format!("{stem}: a scene's file name must be lower case")]); // a look is asked for in lower case
    }
    let meta = match scene_meta(root, stem) {
        Ok(m) => m,
        Err(e) => return (Meta::default(), vec![if e.starts_with(stem) { e } else { format!("{stem}: {e}") }]),
    };
    let missing: Vec<&str> = ["title", "family", "roles", "energy", "demo_palette"].into_iter().filter(|k| !meta.json.contains_key(*k)).collect();
    if !missing.is_empty() {
        let e = format!("{stem}: meta lacks {}", missing.join(", "));
        return (meta, vec![e]);
    }
    // The app reads title and family as text and energy as a number: another type empties its whole list.
    let mut wrong: Vec<&str> = ["title", "family", "demo_palette"].into_iter().filter(|k| meta.str(k).is_empty()).collect();
    if !meta.get("energy").is_number() {
        wrong.push("energy");
    }
    if !wrong.is_empty() {
        let e = format!("{stem}: meta {} must be text (energy: a number 1 to 3)", wrong.join(", "));
        return (meta, vec![e]);
    }
    let mut bad = Vec::new();
    let roles = meta.get("roles").as_array().filter(|r| !r.is_empty() && r.iter().all(|v| v.as_str().is_some_and(|v| ROLES.contains(&v))));
    if roles.is_none() {
        bad.push(format!("{stem}: roles {} must be some of {}", py::show(meta.get("roles")), ROLES.join(", ")));
    }
    if !palettes.iter().any(|(n, _)| n == meta.str("demo_palette")) {
        bad.push(format!("{stem}: demo_palette {} is not in palettes.json", py::repr(meta.get("demo_palette"))));
    }
    if meta.json.get("particles").is_some_and(|p| !p.as_i64().is_some_and(|p| (0..=2_000_000).contains(&p))) {
        bad.push(format!("{stem}: particles must be a whole number from 0 to 2000000"));
    }
    if let Some(made) = meta.json.get("solid")
        && made.as_str().is_none_or(|name| solid::maker(name).is_none())
    {
        let known: Vec<&str> = solid::MAKERS.iter().map(|m| m.name).collect();
        bad.push(format!("{stem}: solid {} must name what makes its solids (engine\\core\\src\\solid.rs): {}", py::repr(made), known.join(", ")));
    }
    if let Some(field) = meta.json.get("field") {
        if !field.as_str().is_some_and(|name| first_light::FIELDS.contains(&name)) {
            bad.push(format!("{stem}: field {} must be one of {}", py::repr(field), first_light::FIELDS.join(", ")));
        }
        if ["solid", "lens", "sim", "feedback"].iter().any(|k| meta.on(k)) {
            bad.push(format!("{stem}: a look with a field has no solid, lens, sim or feedback"));
        }
    }
    let size = |v: &Value| v.as_array().is_some_and(|v| v.len() == 2 && v.iter().all(|n| n.as_u64().is_some_and(|n| (4..=8192).contains(&n))));
    if meta.json.get("maps").is_some_and(|v| !v.as_array().is_some_and(|v| v.len() <= 4 && v.iter().all(size))) {
        bad.push(format!("{stem}: maps must be up to 4 sizes, each [width, height] from 4 to 8192"));
    }
    if let Some(mood) = meta.json.get("mood") {
        let ok = mood.as_array().is_some_and(|m| m.len() == 2 && m.iter().all(|v| v.as_f64().is_some_and(|v| (0.0..=1.0).contains(&v))));
        if !ok {
            bad.push(format!("{stem}: mood must be [energy, brightness], each 0..1, not {}", py::repr(mood)));
        }
    }
    if let Err(e) = disc_spec(root, &meta) {
        return (Meta::default(), vec![if e.starts_with(stem) { e } else { format!("{stem}: {e}") }]);
    }
    (meta, bad)
}

/// Every scene file's name without .glsl, in the order Python lists them, the hidden ones ("_") left out.
pub fn scene_files(root: &Path, hidden: bool) -> Vec<String> {
    let names = std::fs::read_dir(scenes_dir(root)).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned());
    let mut files: Vec<String> = names.filter(|n| n.to_lowercase().ends_with(".glsl")).collect();
    files.sort_by_key(|n| n.to_lowercase());
    files.into_iter().map(|n| n[..n.len() - 5].to_owned()).filter(|n| hidden || !n.starts_with('_')).collect()
}

/// Every pickable scene: shaders/scenes/*.glsl minus files starting with "_", in order.
#[derive(Clone, Debug, Default)]
pub struct Manifest(pub Arc<Vec<Meta>>);

impl Manifest {
    pub fn get(&self, id: &str) -> Option<&Meta> {
        self.0.iter().find(|m| m.id == id)
    }

    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|m| m.id.as_str())
    }
}

/// Files' names, sizes and times: while they are the same, so is what was read from them. One look at each folder (a listing
/// brings them along).
pub type Stamp = Vec<(PathBuf, u64, Option<SystemTime>)>;

pub fn stamp(dirs: &[PathBuf]) -> Stamp {
    let files = dirs.iter().flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten());
    let mut out: Stamp = files.filter_map(|e| Some((e.path(), e.metadata().ok()?))).map(|(p, m)| (p, m.len(), m.modified().ok())).collect();
    out.sort();
    out
}

/// A scene whose meta is broken is left out (and named once on stderr, which the app keeps in engine.log): one unfinished
/// scene must not stop every song from being listed. check_scenes() names it as an error, and CI and a release refuse it.
/// Read once, and again when a scene file changes.
pub fn manifest(root: &Path) -> Result<Manifest, String> {
    static KEPT: Mutex<Option<(Stamp, Manifest)>> = Mutex::new(None);
    static SKIPPED: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);
    let now = stamp(&[scenes_dir(root)]);
    if let Some((_, man)) = KEPT.lock().unwrap().as_ref().filter(|k| k.0 == now) {
        return Ok(man.clone());
    }
    let palettes = palette_hex(root)?;
    let mut out = Vec::new();
    for (stem, (meta, problems)) in all_checked(root, &palettes) {
        if problems.is_empty() {
            out.push(meta);
        } else if SKIPPED.lock().unwrap().insert(stem) {
            eprintln!("scene left out: {}", problems.join("; "));
        }
    }
    let man = Manifest(Arc::new(out));
    *KEPT.lock().unwrap() = Some((now, man.clone()));
    Ok(man)
}

/// checked() of every scene, a few files read at a time.
fn all_checked(root: &Path, palettes: &[(String, Vec<String>)]) -> Vec<(String, (Meta, Vec<String>))> {
    scene_files(root, false).into_par_iter().map(|stem| (stem.clone(), checked(root, &stem, palettes))).collect()
}

/// Everything wrong with the scenes' meta, one sentence each; empty when all are fine. Needs no GPU, so CI runs it on every
/// push and a release runs it before building.
pub fn check_scenes(root: &Path) -> Result<Vec<String>, String> {
    let palettes = palette_hex(root)?;
    Ok(all_checked(root, &palettes).into_iter().flat_map(|(_, (_, problems))| problems).collect())
}

/// palettes.json as it is: (name, five "#rrggbb"), background to hot accent, in the file's order.
pub fn palette_hex(root: &Path) -> Result<Vec<(String, Vec<String>)>, String> {
    let path = root.join("palettes.json");
    let all: Map<String, Value> = serde_json::from_str(&read_text(&path)?).map_err(|e| format!("{}: {e}", path.display()))?;
    all.into_iter().map(|(k, v)| Ok((k.clone(), serde_json::from_value(v).map_err(|e| format!("{}: {k}: {e}", path.display()))?))).collect()
}

/// The palettes' names, in the file's order.
pub fn palette_names(root: &Path) -> Result<Vec<String>, String> {
    Ok(palette_hex(root)?.into_iter().map(|p| p.0).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn every_scene_file_is_fine_and_listed() {
        assert_eq!(check_scenes(&root()).unwrap(), Vec::<String>::new());
        let man = manifest(&root()).unwrap();
        assert_eq!(man.0.len(), scene_files(&root(), false).len());
        let nebula = man.get("nebula").unwrap();
        assert_eq!((nebula.str("title"), nebula.mood(), nebula.has_role("main")), ("Nebula", (0.36, 0.25), true));
        let (disc, rings, fx) = disc_spec(&root(), nebula).unwrap();
        assert_eq!((disc, rings, fx.shock, fx.reach), (DISC, vec!["none".to_owned()], 0.0, 1.0));
        assert_eq!(palette_hex(&root()).unwrap().len(), 16);
    }

    #[test]
    fn a_broken_scene_is_named() {
        let dir = std::env::temp_dir().join(format!("waveform-scenes-{}", std::process::id()));
        std::fs::create_dir_all(scenes_dir(&dir)).unwrap();
        std::fs::copy(root().join("palettes.json"), dir.join("palettes.json")).unwrap();
        let put = |name: &str, meta: &str| std::fs::write(scenes_dir(&dir).join(name), format!("/* meta\n{meta}\n*/\nvoid x(){{}}")).unwrap();
        put("circle_none.glsl", r#"{"title": "None", "family": "circle", "roles": ["circle"], "energy": 1, "demo_palette": "ember", "rings": ["none"]}"#);
        put("a.glsl", r#"{"title": "A", "family": "x", "roles": ["man"], "energy": 1, "demo_palette": "embers", "rings": ["none"], "mood": [2, 0]}"#);
        put("b.glsl", r#"{"title": "B"}"#);
        put("c.glsl", r#"{"title": "", "family": "x", "roles": ["main"], "energy": "1", "demo_palette": "ember"}"#);
        put("d.glsl", r#"{"title": "D", "family": "x", "roles": ["main"], "energy": 1, "demo_palette": "ember", "rings": ["none"], "ring_fx": {"glow": 1}}"#);
        let bad = check_scenes(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            bad,
            [
                "a: roles ['man'] must be some of circle, drop, legacy, main, optin, pick, test",
                "a: demo_palette 'embers' is not in palettes.json",
                "a: mood must be [energy, brightness], each 0..1, not [2, 0]",
                "b: meta lacks family, roles, energy, demo_palette",
                "c: meta title, energy must be text (energy: a number 1 to 3)",
                "d: unknown ring_fx keys ['glow']; known: shade, rays, dust, shock, rim, reach, pulse",
            ]
        );
    }
}
