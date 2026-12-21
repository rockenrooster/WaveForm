//! waveform-engine dev pictures <cases.json> <out folder>: Pillow's operations on given pictures, for
//! tools\parity\pictures.py to compare with Pillow's own. A case: {"op", "in": raw 8-bit file, "w", "h", "c", ...,
//! "out": name}; the answer is <out>.raw, and its size a line of <out folder>\sizes.json.

use std::path::Path;
use std::process::ExitCode;

use serde_json::{Map, Value, json};
use waveform_image::font;
use waveform_image::pil::{Filter, Img};

fn read(case: &Value, key: &str) -> Result<Img, String> {
    let path = case[key].as_str().ok_or(format!("a case needs {key:?}"))?;
    let n = |k: &str| case[k].as_u64().map(|v| v as usize).ok_or(format!("a case needs {k:?}"));
    let px = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let im = Img { w: n("w")?, h: n("h")?, c: n("c")?, px };
    if im.px.len() != im.w * im.h * im.c {
        return Err(format!("{path}: {} bytes, not {} x {} x {}", im.px.len(), im.w, im.h, im.c));
    }
    Ok(im)
}

fn run(case: &Value) -> Result<Img, String> {
    let int = |k: &str| case[k].as_i64().ok_or(format!("a case needs {k:?}"));
    let num = |k: &str| case[k].as_f64().ok_or(format!("a case needs {k:?}"));
    let text = |k: &str| case[k].as_str().ok_or(format!("a case needs {k:?}"));
    Ok(match text("op")? {
        "resize" => {
            let filter = match text("filter")? {
                "box" => Filter::Box,
                "bicubic" => Filter::Bicubic,
                "lanczos" => Filter::Lanczos,
                f => return Err(format!("no filter {f:?}")),
            };
            read(case, "in")?.resize(int("to_w")? as usize, int("to_h")? as usize, filter)
        }
        "blur" => read(case, "in")?.gaussian_blur(num("radius")?),
        "to_l" => read(case, "in")?.to_l(),
        "on_black" => read(case, "in")?.on_black(),
        "crop" => read(case, "in")?.crop(int("x0")?, int("y0")?, int("x1")?, int("y1")?),
        "text" => {
            let f = font::font(text("font")?, int("size")? as u32, text("weight")?)?;
            let mut im = Img::new(int("w")? as usize, int("h")? as usize, 1, &[0]);
            f.text(&mut im, num("x")?, num("y")?, text("text")?, int("fill")? as u8);
            im
        }
        op => return Err(format!("no operation {op:?}")),
    })
}

/// Numbers a font gives: [ascent, descent, [length, x0, y0, x1, y1] for each of its texts].
fn metrics(case: &Value) -> Result<Value, String> {
    let f = font::font(case["font"].as_str().unwrap_or_default(), case["size"].as_u64().unwrap_or(0) as u32, case["weight"].as_str().unwrap_or_default())?;
    let texts: Vec<Value> = case["texts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|t| {
            let b = f.bbox(t);
            json!([f.length(t), b.0, b.1, b.2, b.3])
        })
        .collect();
    Ok(json!([f.ascent, f.descent, texts]))
}

pub fn main(args: &[String]) -> Result<ExitCode, String> {
    let [cases, out] = args else { return Err("dev pictures <cases.json> <out folder>".into()) };
    let out = Path::new(out);
    let cases: Vec<Value> = serde_json::from_slice(&std::fs::read(cases).map_err(|e| format!("{cases}: {e}"))?).map_err(|e| e.to_string())?;
    let mut sizes = Map::new();
    for case in &cases {
        let name = case["out"].as_str().ok_or("a case needs \"out\"")?;
        if case["op"] == "metrics" {
            sizes.insert(name.into(), metrics(case)?);
            continue;
        }
        let im = run(case).map_err(|e| format!("{name}: {e}"))?;
        std::fs::write(out.join(format!("{name}.raw")), &im.px).map_err(|e| e.to_string())?;
        sizes.insert(name.into(), json!([im.w, im.h, im.c]));
    }
    std::fs::write(out.join("sizes.json"), Value::Object(sizes).to_string()).map_err(|e| e.to_string())?;
    Ok(ExitCode::SUCCESS)
}

/// waveform-engine dev cover <song> <badge or ""> <out folder>: everything image::cover, title and lyric make of a song's
/// cover, for tools\parity\covers.py to compare with Python's.
pub fn cover(args: &[String]) -> Result<ExitCode, String> {
    use waveform_core::{colors, scenes};
    use waveform_image::{cover, file, lyric, text, title};
    let [song, badge, out] = args else { return Err("dev cover <song> <badge or \"\"> <out folder>".into()) };
    let (root, out) = (crate::root()?, Path::new(out));
    let mut index = Map::new();
    let mut put = |name: String, im: &Img| -> Result<(), String> {
        std::fs::write(out.join(format!("{name}.raw")), &im.px).map_err(|e| e.to_string())?;
        index.insert(name, json!([im.w, im.h, im.c]));
        Ok(())
    };
    let frame = waveform_media::first_frame(song).map(|png| file::decode(&png)).transpose()?;
    let art = cover::crop(&frame.map_or_else(|| cover::emblem(&root, ""), Ok)?);
    put("cover".into(), &art)?;
    put("enlarge".into(), &cover::enlarge(&cover::square(&art)))?;
    for d in [138, 411, 824] {
        put(format!("sprite_{d}"), &cover::sprite(&art, d, 0.3))?;
    }
    put("sprite_flat".into(), &cover::sprite(&art, 411, 0.0))?;
    let (own, emblem) = (cover::palette(&art), colors::emblem_palette());
    let ice = scenes::palette_hex(&root)?.into_iter().find(|p| p.0 == "ice").ok_or("no palette ice")?.1;
    put("backdrop_own".into(), &cover::backdrop(&art, &own, 0.25, 0.0))?;
    put("backdrop_emblem".into(), &cover::backdrop(&art, &emblem, 0.75, 0.4))?;
    put("backdrop_ice".into(), &cover::backdrop(&art, &ice, 0.75, 1.0))?;
    let odd = ["#ff2020", "#101010", "#20ff80", "#777799", "#f0f0ff"].map(String::from);
    put("tint".into(), &cover::tint(&art, &odd, 0.75))?;
    let mark = cover::emblem(&root, badge)?;
    put("emblem".into(), &mark)?;
    put("recolor_cover".into(), &cover::recolor(&mark, cover::hues(&art)))?;
    put("recolor_ice".into(), &cover::recolor(&mark, colors::palette_hues(&ice)))?;
    let name = Path::new(song).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    for (w, h) in [(1920, 1080), (640, 360), (2560, 1440)] {
        put(format!("title_{h}"), &title::title_card(w, h, &name, "Static Trapeze", "")?)?;
    }
    let lines = [
        name.as_str(),
        "Every signal calls, and the AV To Ty line runs on until it has to be broken on two rows by the engine",
        "Caf\u{e9} \u{fc}ber \u{5149}\u{306e}\u{4e2d}\u{3067}",
    ];
    let face = text::Face::new("")?;
    let mut said = Map::new();
    for (w, h) in [(1920, 1080), (640, 360)] {
        for (i, line) in lines.iter().enumerate() {
            for (role, name) in [(lyric::Role::Big, "big"), (lyric::Role::Small, "small"), (lyric::Role::Rise, "rise"), (lyric::Role::Cinema, "cinema")] {
                let p = lyric::pic(&face, line, role, w, h)?;
                put(format!("lyric_{h}_{i}_{name}"), &p.img)?;
                said.insert(format!("lyric_{h}_{i}_{name}_at"), json!([p.ink_w, p.words, p.left, p.base, p.size, p.split, p.n0]));
            }
        }
    }
    index.extend(said);
    let (hp, hs, hb, vivid) = cover::hues(&art);
    index.insert("hues".into(), json!([hp, hs, hb, vivid]));
    index.insert("palette".into(), json!(own));
    index.insert("lightness".into(), json!(cover::lightness(&art)));
    index.insert("equalizer".into(), json!(cover::has_equalizer(&root, badge)));
    index.insert("meter".into(), json!(cover::meter_colors(&mark)));
    std::fs::write(out.join("index.json"), Value::Object(index).to_string()).map_err(|e| e.to_string())?;
    Ok(ExitCode::SUCCESS)
}

/// waveform-engine dev frames <request.json> <out folder>: whole frames as a video shows them, from this engine's own
/// analysis on, for tools\parity\frames.py to compare with Python's. The request: {"song", "res": [w, h], "samples", "fps",
/// "shots": [{"look", "at", "ring", "palette", "seed", "tuning", "lyrics": LRC text, "style"}]}; each shot's RGB goes to
/// <k>.raw, and the frame it is to index.json.
pub fn frames(args: &[String]) -> Result<ExitCode, String> {
    use crate::stage::{Ask, Song, Stage, cover_art, frame_index};
    use waveform_core::{cache, colors, config, lyrics, scenes};
    use waveform_gpu::lyrics::{LAYOUT, Track};
    let [request, out] = args else { return Err("dev frames <request.json> <out folder>".into()) };
    let (root, out) = (crate::root()?, Path::new(out));
    let req: Value = serde_json::from_slice(&std::fs::read(request).map_err(|e| format!("{request}: {e}"))?).map_err(|e| e.to_string())?;
    let cfg = config::load(&root, None, true)?;
    let path = Path::new(req["song"].as_str().ok_or("song")?).to_owned();
    let n = |v: &Value, otherwise: u64| v.as_u64().unwrap_or(otherwise) as usize;
    let f = cache::features(&root, &path, n(&req["fps"], 60))?;
    let art = std::sync::Arc::new(cover_art(&root, &cfg, &path)?);
    let mut song = Song::new(path, f, art);
    let mut stage = Stage::new(&root, n(&req["res"][0], 1280), n(&req["res"][1], 720), n(&req["samples"], 4))?;
    let names = scenes::palette_names(&root)?;
    let mut index = Vec::new();
    for (k, s) in req["shots"].as_array().into_iter().flatten().enumerate() {
        let text = |key: &str, otherwise: &str| s[key].as_str().unwrap_or(otherwise).to_owned();
        let ask = Ask {
            palette: text("palette", "cover"),
            ring: text("ring", "auto"),
            no_disc: false,
            seed: s["seed"].as_f64().unwrap_or(0.37),
            tuning: colors::tuning(&s["tuning"], &names)?,
        };
        let world = stage.scene(&text("look", "emblem"))?;
        stage.eng.lyrics = None;
        stage.eng.layout = (0.0, 1.0);
        if let Some(src) = s["lyrics"].as_str() {
            let lines = lyrics::parse_lrc(src, Some(song.f.duration));
            let meta = world.borrow().meta.clone();
            let pal = stage.pal(&mut song, &meta, &ask)?;
            stage.eng.lyrics = Some(Track::new(lines, &text("style", "karaoke"), &pal, "", !meta.is_emblem())?);
            stage.eng.layout = LAYOUT;
        }
        let i = match &s["at"] {
            Value::Number(at) if at.is_u64() => n(&s["at"], 0).min(song.f.n - 1), // a frame's number
            at => frame_index(&song.f, &waveform_core::py::show(at))?,
        };
        let im = stage.shot(&cfg, &mut song, &world, i, &ask)?;
        std::fs::write(out.join(format!("{k}.raw")), &im.px).map_err(|e| e.to_string())?;
        index.push(i);
    }
    std::fs::write(out.join("index.json"), json!(index).to_string()).map_err(|e| e.to_string())?;
    Ok(ExitCode::SUCCESS)
}
