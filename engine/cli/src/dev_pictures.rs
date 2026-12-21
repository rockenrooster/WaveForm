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
