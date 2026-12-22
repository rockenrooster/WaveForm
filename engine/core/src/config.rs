//! The settings every entry point runs with: config.toml, then user.json, then what the caller overrides.
//!
//! config.toml is written by hand and keeps its comments. user.json (beside it, optional) is written by programs: the desktop
//! app saves the owner's choices there, in the same shape as config.toml (only the keys it changes). overrides is one run's own
//! choices (a job from the app). Later sources win; tables merge key by key, lists and plain values are replaced whole. The
//! settings are kept as a JSON value in the order the files have them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use serde_json::{Map, Value, json};

/// The song files read (a songs folder, songs added).
pub const EXTS: [&str; 5] = ["flac", "m4a", "mp3", "mp4", "wav"];
/// Of several files of one song, the one used: lossless first, a video last.
const BEST: [&str; 5] = ["flac", "wav", "m4a", "mp3", "mp4"];

/// Keys added after config.toml was first written, with the value that changes nothing.
pub fn defaults() -> Value {
    json!({
        "timing": {"drops": true},
        "video": {"encoder": "cpu"},
        "react": {"camera": 1.0, "kick_light": 1.0, "flash": 1.0, "voice": 1.0, "stereo": false},
        "title": {"tags": true},
        "look": {"favourites": [], "hidden": [], "default": "emblem", "emblem_colors": "cover", "badge": "", "badge_recolor": true, "cover_recolor": false,
                 "lyrics": true, "lyrics_style": "highlight", "lyrics_room": true},
        "added_songs": [],
        "lyrics_off": [],
        "lyrics_styles": {},
        "lyrics_no_parens": [],
        "colors": {},
        "found_drops": {},
        "song_titles": {},
    })
}

/// The songs whose title is not their file's name (load()): {path as path_key() writes it: title}. A song's title never changes
/// while a program runs, so what one load() read holds for the next.
static TITLES: RwLock<Option<HashMap<String, String>>> = RwLock::new(None);

/// A path as TITLES has it: whole, small letters, backslashes.
fn path_key(path: &Path) -> String {
    normpath(&std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()).to_string_lossy()).to_lowercase()
}

/// A song's title: what everything of it is kept by (its video, look, drops, lyrics, colours, cover). It is its file's name without
/// the ending; for a song whose file's name another song had already when it was added, it is the one it was given then (the
/// settings' "song_titles", api settings).
pub fn title_of(song: &Path) -> String {
    if let Some(given) = TITLES.read().unwrap().as_ref().filter(|t| !t.is_empty()).and_then(|t| t.get(&path_key(song)).cloned()) {
        return given;
    }
    song.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// over laid on base, in place: tables key by key, everything else replaced. An error when over puts a plain value where base
/// has a table (a hand-edited "video": "high" would break every later look at cfg["video"]), or a table where base has a plain
/// value.
pub fn merge(base: &mut Value, over: &Value) -> Result<(), String> {
    let Value::Object(over) = over else { return Err("settings must be a table".into()) };
    let Value::Object(base) = base else { return Err("settings must be a table".into()) };
    for (k, v) in over {
        match base.get_mut(k) {
            Some(b @ Value::Object(_)) => {
                if !v.is_object() {
                    return Err(format!("\"{k}\" must be a table"));
                }
                merge(b, v)?;
            }
            Some(_) if v.is_object() => return Err(format!("\"{k}\" must not be a table")),
            _ => {
                base.insert(k.clone(), v.clone());
            }
        }
    }
    Ok(())
}

/// A TOML document as the JSON value Python's tomllib gives (integers stay integers, keys in the file's order).
pub fn toml_to_json(v: &toml::Value) -> Value {
    match v {
        toml::Value::String(s) => Value::String(s.clone()),
        toml::Value::Integer(i) => json!(i),
        toml::Value::Float(f) => json!(f),
        toml::Value::Boolean(b) => Value::Bool(*b),
        toml::Value::Datetime(d) => Value::String(d.to_string()),
        toml::Value::Array(a) => Value::Array(a.iter().map(toml_to_json).collect()),
        toml::Value::Table(t) => Value::Object(t.iter().map(|(k, v)| (k.clone(), toml_to_json(v))).collect::<Map<String, Value>>()),
    }
}

/// `os.path.expanduser` then `os.path.normpath`, as Python does them on Windows.
pub fn expand(path: &str) -> String {
    let mut p = path.to_owned();
    if (p == "~" || p.starts_with("~/") || p.starts_with("~\\"))
        && let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))
    {
        p = format!("{}{}", home.to_string_lossy(), &p[1..]);
    }
    normpath(&p)
}

/// `os.path.normpath` on Windows: forward slashes become backslashes, `.` and `x\..` collapse.
pub fn normpath(path: &str) -> String {
    let p = path.replace('/', "\\");
    // the drive: "C:", or a UNC "\\\\server\\share"
    let unc = if let Some(after) = p.strip_prefix("\\\\") {
        let server = after.find('\\').map(|i| i + 2);
        server.map(|s| p[s + 1..].find('\\').map_or(p.len(), |i| s + 1 + i))
    } else {
        None
    };
    let (prefix, rest) = match unc {
        Some(end) => p.split_at(end),
        None if p.len() >= 2 && p.as_bytes()[1] == b':' => p.split_at(2),
        None => ("", p.as_str()),
    };
    let absolute = rest.starts_with('\\');
    let mut parts: Vec<&str> = Vec::new();
    for c in rest.split('\\') {
        match c {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|l| *l != "..") {
                    parts.pop();
                } else if !absolute {
                    parts.push("..");
                }
            }
            _ => parts.push(c),
        }
    }
    let body = parts.join("\\");
    let out = format!("{prefix}{}{body}", if absolute { "\\" } else { "" });
    if out.is_empty() { ".".into() } else { out }
}

/// The settings (user = false: config.toml alone).
pub fn load(root: &Path, overrides: Option<&Value>, user: bool) -> Result<Value, String> {
    let mut cfg = defaults();
    let text = std::fs::read_to_string(root.join("config.toml")).map_err(|e| format!("{}: {e}", root.join("config.toml").display()))?;
    let doc: toml::Table = toml::from_str(&text).map_err(|e| format!("config.toml: {e}"))?;
    merge(&mut cfg, &toml_to_json(&toml::Value::Table(doc)))?;
    let path = root.join("user.json");
    if user && path.is_file() {
        let damaged = |e: String| format!("{} is damaged ({e}). Reset the settings, or fix or delete that file.", path.display());
        let text = std::fs::read_to_string(&path).map_err(|e| damaged(e.to_string()))?;
        let over: Value = serde_json::from_str(&text).map_err(|e| damaged(e.to_string()))?;
        merge(&mut cfg, &over).map_err(damaged)?;
    }
    if let Some(o) = overrides {
        merge(&mut cfg, o)?;
    }
    if let Some(given) = cfg["song_titles"].as_object().filter(|t| !t.is_empty()) {
        let given = given.iter().filter_map(|(path, title)| Some((path_key(Path::new(&expand(path))), title.as_str()?.to_owned())));
        TITLES.write().unwrap().get_or_insert_default().extend(given);
    }
    for k in ["songs_dir", "output_dir"] {
        if let Some(Value::String(s)) = cfg.get(k)
            && !s.is_empty()
        {
            let e = expand(s);
            cfg[k] = Value::String(e);
        }
    }
    Ok(cfg)
}

/// Rename over dst, tried again for a moment while Windows refuses it because another process has dst open (every engine
/// command reads user.json; info reads looks.json): 20 times, 50 ms apart.
pub fn replace(src: &Path, dst: &Path) -> std::io::Result<()> {
    let mut last = None;
    for k in 0..20 {
        match std::fs::rename(src, dst) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                last = Some(e);
                if k < 19 {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
            }
            Err(e) => return Err(e),
        }
    }
    Err(last.unwrap())
}

/// Written whole or not at all: a temp file beside it, flushed to disk, renamed over it. A crash, a killed process or two
/// writers at once never leave half a file (user.json, looks.json, a sidecar, a picture).
pub fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = path.with_file_name(format!("{name}.{}.tmp", std::process::id()));
    let result = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.flush()?;
        f.sync_all()?;
        drop(f);
        replace(&tmp, path)
    })();
    if tmp.exists() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// `os.path.realpath` then `os.path.normcase`: links followed as far as the path exists, small letters, backslashes.
fn real(path: &Path) -> String {
    let full = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let full = PathBuf::from(normpath(&full.to_string_lossy()));
    let mut rest = Vec::new();
    let mut at = full.as_path();
    let found = loop {
        if let Ok(p) = std::fs::canonicalize(at) {
            break p;
        }
        match (at.parent(), at.file_name()) {
            (Some(up), Some(name)) => {
                rest.push(name.to_owned());
                at = up;
            }
            _ => break at.to_path_buf(),
        }
    };
    let whole = rest.into_iter().rev().fold(found, |p, name| p.join(name));
    let s = whole.to_string_lossy().to_lowercase();
    match s.strip_prefix(r"\\?\unc\") {
        Some(share) => format!(r"\\{share}"),
        None => s.strip_prefix(r"\\?\").map(str::to_owned).unwrap_or(s),
    }
}

/// path is folder or somewhere inside it (case and `..` ignored, as Windows does).
pub fn inside(path: &Path, folder: &Path) -> bool {
    let (p, f) = (real(path), real(folder));
    p == f || p.starts_with(&format!("{}\\", f.trim_end_matches(['\\', '/'])))
}

/// `os.path.normcase(os.path.normpath(a)) == ...`: two folders are the same as Windows writes them.
pub fn same_folder(a: &str, b: &str) -> bool {
    expand(a).to_lowercase() == b.replace('/', "\\").to_lowercase()
}

/// A look's title as a file's name may hold it ("again" when nothing of it may).
pub fn file_name_of(title: &str) -> String {
    let name: String = title.chars().filter(|c| !r#"<>:"/\|?*"#.contains(*c)).collect();
    let name = crate::py::strip(&name);
    if name.is_empty() { "again".into() } else { name.to_owned() }
}

/// Every look's name as a video of it is named ("Song (Opal).mp4"), small letters: each scene's title, and its id.
fn look_names(root: &Path) -> std::collections::HashSet<String> {
    let titles = crate::scenes::manifest(root).unwrap_or_default();
    let titles = titles.0.iter().map(|m| file_name_of(m.str("title")));
    titles.chain(crate::scenes::scene_files(root, true)).map(|n| n.to_lowercase()).collect()
}

/// {song: its videos} for the songs that have any in out_dir: the one under the song's own name first, then the others of it ("Song
/// (Opal).mp4", "Song (Opal 2).mp4"), the newest first. The first is the song's video: another one when its own was moved or deleted
/// (the owner: "Not made" wanted to make again a song that had only "Unseen (Halloween Edition) (Nebula).mp4"). Only a look's name
/// counts in the brackets: "Unseen (Halloween Edition)" is a song of its own, not Unseen made again.
pub fn made(root: &Path, out_dir: &Path, songs: &[PathBuf]) -> HashMap<PathBuf, Vec<PathBuf>> {
    let lower = |p: &Path| p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let files: Vec<(String, PathBuf)> =
        std::fs::read_dir(out_dir).into_iter().flatten().flatten().map(|e| (lower(&e.path()), e.path())).filter(|f| f.0.ends_with(".mp4")).collect();
    let mut names = None;
    let mut out = HashMap::new();
    for s in songs {
        let stem = title_of(s).to_lowercase();
        let mut videos: Vec<PathBuf> = files.iter().filter(|f| f.0 == format!("{stem}.mp4")).map(|f| f.1.clone()).collect();
        let before = format!("{stem} (");
        let mut others: Vec<(std::time::SystemTime, &PathBuf)> = Vec::new();
        for (low, p) in &files {
            let Some(inner) = low.strip_prefix(&before).and_then(|r| r.strip_suffix(").mp4")) else { continue };
            let names = names.get_or_insert_with(|| look_names(root));
            let bare = inner.rsplit_once(' ').filter(|(_, n)| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())).map_or(inner, |t| t.0);
            if names.contains(inner) || names.contains(bare) {
                others.push((std::fs::metadata(p).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), p));
            }
        }
        others.sort_by_key(|o| std::cmp::Reverse(o.0));
        videos.extend(others.into_iter().map(|o| o.1.clone()));
        if !videos.is_empty() {
            out.insert(s.clone(), videos);
        }
    }
    out
}

/// The settings' value at a path of keys, or None.
pub fn get<'a>(cfg: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().try_fold(cfg, |v, k| v.get(*k))
}

/// The song files with one for each title (title_of, whatever its case): Song.flac beside Song.mp3 is one
/// song, read from the FLAC (BEST; of two alike, the first given). A title is what everything of a song is kept by (its video, look,
/// drops, lyrics): listed twice, it was made twice, both times from the MP3.
pub fn one_a_title(paths: impl IntoIterator<Item = PathBuf>) -> Vec<PathBuf> {
    let rank = |p: &Path| p.extension().map(|x| x.to_string_lossy().to_lowercase()).and_then(|x| BEST.iter().position(|b| *b == x)).unwrap_or(BEST.len());
    let mut best: Vec<(String, PathBuf)> = Vec::new();
    for p in paths {
        let key = title_of(&p).to_lowercase();
        match best.iter_mut().find(|b| b.0 == key) {
            Some(b) if rank(&p) < rank(&b.1) => b.1 = p,
            Some(_) => {}
            None => best.push((key, p)),
        }
    }
    best.into_iter().map(|b| b.1).collect()
}

/// The songs of a folder, by name, one file a title.
pub fn songs_in(folder: &Path) -> Vec<PathBuf> {
    let song = |p: &PathBuf| p.extension().and_then(|x| x.to_str()).is_some_and(|x| EXTS.contains(&x.to_lowercase().as_str()));
    let mut v = one_a_title(std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).filter(song));
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A song there in two formats is one song, read from the better file: it was listed twice and made twice, from the MP3.
    #[test]
    fn one_file_a_title() {
        let given = ["a/Song.mp3", "a/song.flac", "a/Song.wav", "a/Clip.mp4", "a/Clip.mp3", "a/Alone.m4a", "b/Alone.m4a"];
        let one: Vec<String> = one_a_title(given.map(PathBuf::from)).iter().map(|p| p.to_string_lossy().into_owned()).collect();
        assert_eq!(one, ["a/song.flac", "a/Clip.mp3", "a/Alone.m4a"]);
        let sorted = |mut v: [&'static str; 5]| {
            v.sort_unstable();
            v
        };
        assert_eq!(sorted(BEST), sorted(EXTS), "every kind of song file has its place");
    }

    /// Two songs called "01 Intro" were one: the second, added from another folder, was never listed.
    #[test]
    fn a_song_can_have_a_title_of_its_own() {
        let root = std::env::temp_dir().join(format!("waveform-titles-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("config.toml"), "songs_dir = \"\"\noutput_dir = \"out\"\n").unwrap();
        let (one, two) = (root.join("A").join("01 Intro.flac"), root.join("B").join("01 Intro.mp3"));
        assert_eq!(one_a_title([one.clone(), two.clone()]), std::slice::from_ref(&one), "the same name: one song in two formats");
        let user = json!({"song_titles": {two.to_string_lossy().replace('\\', "/").to_uppercase(): "01 Intro - B"}});
        std::fs::write(root.join("user.json"), user.to_string()).unwrap();
        load(&root, None, true).unwrap();
        assert_eq!((title_of(&one), title_of(&two)), ("01 Intro".into(), "01 Intro - B".into()));
        assert_eq!(one_a_title([one.clone(), two.clone()]), [one, two]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn merge_as_python_merges() {
        let mut base = json!({"a": {"x": 1, "y": 2}, "b": [1, 2], "c": 3});
        merge(&mut base, &json!({"a": {"y": 5, "z": 6}, "b": [9], "d": "new"})).unwrap();
        assert_eq!(base, json!({"a": {"x": 1, "y": 5, "z": 6}, "b": [9], "c": 3, "d": "new"}));
        assert_eq!(base.as_object().unwrap().keys().collect::<Vec<_>>(), vec!["a", "b", "c", "d"]);
        assert!(merge(&mut base, &json!({"a": 1})).is_err());
        assert!(merge(&mut base, &json!({"c": {"x": 1}})).is_err());
    }

    #[test]
    fn a_songs_video_is_its_own_or_one_of_a_look() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let dir = std::env::temp_dir().join(format!("waveform-made-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for f in
            ["Alone.mp4", "Unseen (Halloween Edition).mp4", "Twice (Nebula).mp4", "Twice (Nebula 2).mp4", "Half (Nebula).part.mp4", "ByName (default_v4).mp4"]
        {
            std::fs::write(dir.join(f), "x").unwrap();
        }
        let old = std::fs::File::options().write(true).open(dir.join("Twice (Nebula 2).mp4")).unwrap();
        old.set_modified(std::time::UNIX_EPOCH).unwrap();
        let songs = ["Alone", "Unseen", "Twice", "Half", "ByName", "Unseen (Halloween Edition)"].map(|s| PathBuf::from(format!("C:/songs/{s}.flac")));
        let got = made(&root, &dir, &songs);
        let name = |p: &PathBuf| p.file_name().unwrap().to_string_lossy().into_owned();
        let video = |k: usize| got.get(&songs[k]).map(|p| name(&p[0]));
        assert_eq!(video(0).as_deref(), Some("Alone.mp4"));
        assert_eq!(video(1), None); // a song of its own, not Unseen made again
        assert_eq!(got[&songs[2]].iter().map(name).collect::<Vec<_>>(), ["Twice (Nebula).mp4", "Twice (Nebula 2).mp4"]); // the newest first
        assert_eq!(video(3), None);
        assert_eq!(video(4).as_deref(), Some("ByName (default_v4).mp4"));
        assert_eq!(video(5).as_deref(), Some("Unseen (Halloween Edition).mp4"));
        std::fs::write(dir.join("Twice.mp4"), "x").unwrap(); // its own name comes first, whatever its age
        assert_eq!(made(&root, &dir, &songs)[&songs[2]].iter().map(name).collect::<Vec<_>>()[0], "Twice.mp4");
        assert!(inside(&dir.join("not/there/../yet"), &dir) && inside(&dir, &dir) && !inside(&dir.join("..").join("other"), &dir));
        drop(old);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!((file_name_of("A: B?"), file_name_of("<>")), ("A B".into(), "again".into()));
    }

    #[test]
    fn paths_as_python_normalises_them() {
        assert_eq!(normpath("C:/Users/x/../y/./Videos"), r"C:\Users\y\Videos");
        assert_eq!(normpath("a/b/../../.."), "..");
        assert_eq!(normpath(r"\\server\share\x\..\y"), r"\\server\share\y");
    }
}
