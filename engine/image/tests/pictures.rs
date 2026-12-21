//! What waveform-image makes of a made-up cover, against the hashes of what Pillow and stviz/cover.py made of it
//! (fixtures\pictures.json, by tools\parity\dump.py pictures): the same bytes.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use waveform_core::{colors, scenes};
use waveform_image::pil::{Filter, Img};
use waveform_image::{cover, file, text, title};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture() -> (Img, Value) {
    let dir = root().join("engine/fixtures");
    let made = std::fs::read(dir.join("pictures.json")).unwrap();
    (file::open(&dir.join("cover.png")).unwrap(), serde_json::from_slice(&made).unwrap())
}

fn hash(im: &Img) -> Value {
    let fnv = im.px.iter().fold(0xcbf29ce484222325u64, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
    json!([im.w, im.h, im.c, fnv.to_string()])
}

#[test]
fn pillows_operations() {
    let (art, f) = fixture();
    for case in f["resize"].as_array().unwrap() {
        let filter = match case[0].as_str().unwrap() {
            "lanczos" => Filter::Lanczos,
            "bicubic" => Filter::Bicubic,
            _ => Filter::Box,
        };
        assert_eq!(hash(&art.resize(case[1].as_u64().unwrap() as usize, case[2].as_u64().unwrap() as usize, filter)), case[3], "{case}");
    }
    for case in f["blur"].as_array().unwrap() {
        assert_eq!(hash(&art.gaussian_blur(case[0].as_f64().unwrap())), case[1], "{case}");
    }
    assert_eq!(hash(&art.to_l()), f["to_l"]);
}

#[test]
fn a_covers_pictures() {
    let (art, f) = fixture();
    let ice = scenes::palette_hex(&root()).unwrap().into_iter().find(|p| p.0 == "ice").unwrap().1;
    let mut boxed = Img::new(420, 340, 3, &[0; 3]);
    boxed.paste(&art, 60, 20);
    assert_eq!(hash(&cover::crop(&boxed)), f["crop"]);
    let (hp, hs, hb, vivid) = cover::hues(&art);
    assert_eq!(json!([hp, hs, hb, vivid]), f["hues"]);
    assert_eq!(json!(cover::palette(&art)), f["palette"]);
    assert_eq!(hash(&cover::enlarge(&cover::square(&art))), f["enlarge"]);
    assert_eq!(hash(&cover::sprite(&art, 411, 0.3)), f["sprite"]);
    for case in f["backdrop"].as_array().unwrap() {
        assert_eq!(hash(&cover::backdrop(&art, &ice, 0.75, case[0].as_f64().unwrap())), case[1], "{case}");
    }
    let odd = ["#ff2020", "#101010", "#20ff80", "#777799", "#f0f0ff"].map(String::from);
    assert_eq!(hash(&cover::tint(&art, &odd, 0.75)), f["tint"]);
    let mark = cover::emblem(&root(), "").unwrap();
    assert_eq!(hash(&mark), f["emblem"]);
    assert_eq!(hash(&cover::recolor(&mark, cover::hues(&art))), f["recolor"]);
    assert_eq!(json!(cover::has_equalizer(&root(), "")), f["equalizer"]);
    assert_eq!(json!(cover::meter_colors(&mark)), f["meter"]);
    assert_eq!(colors::emblem_palette().len(), 5);
}

/// Text needs the font Python drew it with: another Windows may have another Bahnschrift, a CI runner none.
#[test]
fn a_title_card() {
    let (_, f) = fixture();
    let Ok(font) = std::fs::read(text::BAHNSCHRIFT) else { return eprintln!("no Bahnschrift here: not checked") };
    if sha1_smol::Sha1::from(font).digest().to_string() != f["font"].as_str().unwrap() {
        return eprintln!("another Bahnschrift: not checked");
    }
    for case in f["title"].as_array().unwrap() {
        let (w, h) = (case[0].as_u64().unwrap() as usize, case[1].as_u64().unwrap() as usize);
        assert_eq!(hash(&title::title_card(w, h, "Velvet AV To Ty\u{f6}", "Some One", "").unwrap()), case[2], "{case}");
    }
    // the font's kerning is found and used (stviz.text's own check)
    let face = text::Face::new("").unwrap();
    assert!(face.kerning('A', 'V') < 0 && face.kerning('T', 'o') < 0);
    let plain: f64 = "AV To".chars().map(|c| face.layout(&c.to_string(), 200, "SemiBold", 0.0).unwrap().glyphs[0].advance).sum();
    assert!(face.layout("AV To", 200, "SemiBold", 0.0).unwrap().width < plain - 5.0);
}
