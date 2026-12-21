//! The settings every entry point runs with (stviz/config.py): config.toml, then user.json, then what the caller
//! overrides. Later sources win; tables merge key by key, lists and plain values are replaced whole. The settings are
//! kept as a JSON value in the order the files have them, as Python's dict keeps it.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

/// The song files read (a songs folder, songs added).
pub const EXTS: [&str; 5] = ["flac", "m4a", "mp3", "mp4", "wav"];

/// Keys added after config.toml was first written, with the value that changes nothing (config.DEFAULTS).
pub fn defaults() -> Value {
    json!({
        "timing": {"drops": true},
        "video": {"encoder": "cpu"},
        "react": {"camera": 1.0, "kick_light": 1.0, "flash": 1.0},
        "look": {"default": "emblem", "emblem_colors": "cover", "badge": "", "badge_recolor": true, "cover_recolor": false,
                 "lyrics": true, "lyrics_style": "highlight", "lyrics_room": true},
        "added_songs": [],
        "lyrics_off": [],
        "lyrics_styles": {},
        "lyrics_no_parens": [],
        "colors": {},
        "found_drops": {},
    })
}

/// `merge(base, over)`: over laid on base, in place: tables key by key, everything else replaced. An error when over
/// puts a plain value where base has a table, or a table where base has a plain value.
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

/// `load(overrides, root, user)`: the settings (user=false: config.toml alone).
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

/// `replace(src, dst)`: rename over dst, tried again for a moment while Windows refuses it (another process has dst
/// open), 20 times 50 ms apart.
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

/// `write_atomic(path, data)`: written whole or not at all: a temp file beside it, flushed to disk, renamed over it.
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

/// `inside(path, folder)`: path is folder or somewhere inside it (case and `..` ignored, as Windows does).
pub fn inside(path: &Path, folder: &Path) -> bool {
    let norm = |p: &Path| -> String {
        let p = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        let s = p.to_string_lossy().to_lowercase();
        s.strip_prefix(r"\\?\").map(str::to_owned).unwrap_or(s)
    };
    let (p, f) = (norm(path), norm(folder));
    p == f || p.starts_with(&format!("{}\\", f.trim_end_matches(['\\', '/'])))
}

/// The settings' value at a path of keys, or None.
pub fn get<'a>(cfg: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().try_fold(cfg, |v, k| v.get(*k))
}

/// The song files of a folder, by name.
pub fn songs_in(folder: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(folder)
        .map(|r| {
            r.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().and_then(|x| x.to_str()).is_some_and(|x| EXTS.contains(&x.to_lowercase().as_str())))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn paths_as_python_normalises_them() {
        assert_eq!(normpath("C:/Users/x/../y/./Videos"), r"C:\Users\y\Videos");
        assert_eq!(normpath("a/b/../../.."), "..");
        assert_eq!(normpath(r"\\server\share\x\..\y"), r"\\server\share\y");
    }
}
