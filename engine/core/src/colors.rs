//! The colour arithmetic: Oklab, the house palettes, a song's own colours. No pictures here: those are waveform-image's
//! (image::cover). The app's swatches are worked out with these very functions (ui/src/colors.rs).
//!
//! In Oklab (Bjorn Ottosson) "same hue, lighter" looks like the same colour, which is what rebuilding a cover's colours at the
//! palette's lightness needs. numpy's small products are OpenBLAS's, with fused multiply-adds: a picture's rows go one way
//! (`rows`), a single colour another (`one`). The numbers here are theirs to the bit.

use std::f64::consts::{PI, TAU};

use serde_json::{Map, Value};

use crate::py;

pub type V3 = [f64; 3];

// linear sRGB <-> Oklab (Bjorn Ottosson). In Oklab "same hue, lighter" looks like the same colour, which is what
// rebuilding a cover's colours at the palette's lightness needs.
const M1: [V3; 3] = [[0.4122214708, 0.5363325363, 0.0514459929], [0.2119034982, 0.6806995451, 0.1073969566], [0.0883024619, 0.2817188376, 0.6299787005]];
const M2: [V3; 3] = [[0.2104542553, 0.7936177850, -0.0040720468], [1.9779984951, -2.4285922050, 0.4505937099], [0.0259040371, 0.7827717662, -0.8086757660]];
/// np.linalg.inv of the two, as LAPACK gives them.
const M1I: [V3; 3] = [
    [4.076741661347994, -3.3077115904081933, 0.23096992872942793],
    [-1.2684380040921763, 2.6097574006633715, -0.3413193963102196],
    [-0.004196086541837079, -0.7034186144594495, 1.7076147009309446],
];
const M2I: [V3; 3] = [
    [0.9999999984505196, 0.39633779217376774, 0.2158037580607588],
    [1.0000000088817607, -0.10556134232365633, -0.0638541747717059],
    [1.0000000546724108, -0.08948418209496574, -1.2914855378640917],
];

/// Oklab lightness and chroma of the five stops (background .. hot accent): the medians of the 16 hand-made palettes in
/// palettes.json, which every scene was tuned and flash-tested with. Only the hues come from the cover, so a cover palette
/// is exactly as bright as a hand-made one.
pub const LC: [(f64, f64); 5] = [(0.09, 0.033), (0.37, 0.14), (0.70, 0.21), (0.82, 0.16), (0.95, 0.08)];

/// The badge's own two-tone gradient, hues in degrees on the Oklab circle: cyan on its left to violet on its right,
/// through blue: WaveForm's own colours.
pub const EM_CYAN: f64 = 196.0;
pub const EM_VIOLET: f64 = 318.0;
const EM_SHADOW: f64 = 263.0;

/// x @ M.T for the rows of a matrix (two rows or more).
fn rows(x: V3, m: &[V3; 3]) -> V3 {
    m.map(|r| x[2].mul_add(r[2], x[1].mul_add(r[1], x[0] * r[0])))
}

/// x @ M.T for one vector.
fn one(x: V3, m: &[V3; 3]) -> V3 {
    m.map(|r| x[2].mul_add(r[2], x[0].mul_add(r[0], x[1] * r[1])))
}

/// linear rgb -> Oklab: a picture's pixel.
pub fn oklab_px(rgb: V3) -> V3 {
    rows(rows(rgb, &M1).map(f64::cbrt), &M2)
}

/// linear rgb -> Oklab: a colour by itself.
pub fn oklab(rgb: V3) -> V3 {
    one(one(rgb, &M1).map(f64::cbrt), &M2)
}

/// Oklab -> linear rgb, not clipped: a picture's pixel.
pub fn linear_px(lab: V3) -> V3 {
    rows(rows(lab, &M2I).map(|v| v.powf(3.0)), &M1I)
}

/// Oklab -> linear rgb, not clipped: a colour by itself.
pub fn linear(lab: V3) -> V3 {
    one(one(lab, &M2I).map(|v| v.powf(3.0)), &M1I)
}

/// An 8-bit code as linear light.
pub fn decode(code: u8) -> f64 {
    (f64::from(code) / 255.0).powf(2.2)
}

/// Angle wrapped to -pi..pi: the short way round the hue circle.
pub fn turn(x: f64) -> f64 {
    x.sin().atan2(x.cos())
}

pub fn radians(degrees: f64) -> f64 {
    degrees * (PI / 180.0)
}

/// numpy's x % (2 pi).
pub fn around(x: f64) -> f64 {
    py::modulo(x, TAU)
}

/// "#rrggbb" as three codes.
pub fn codes(hex: &str) -> Option<[u8; 3]> {
    let at = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
    Some([at(1)?, at(3)?, at(5)?])
}

/// "#rrggbb" -> Oklab, read as the engine reads a palette.
pub fn hex_lab(hex: &str) -> V3 {
    oklab(codes(hex).unwrap_or_default().map(decode))
}

/// gl.hex_to_linear: a colour as the shaders take it, float32 throughout.
pub fn hex_to_linear(hex: &str) -> [f32; 3] {
    codes(hex).unwrap_or_default().map(|c| (f32::from(c) / 255.0).powf(2.2))
}

/// One colour from its Oklab lightness, chroma and hue (radians) as "#rrggbb", with less chroma (times step) until it fits on
/// screen (within eps). tune() takes finer steps and a hair of room: a colour at the screen's edge read back from "#rrggbb" is
/// a rounding error past it, and 7 % less chroma for that was a visible change.
fn fit_hex(light: f64, mut c: f64, hue: f64, step: f64, tries: usize, eps: f64) -> String {
    let mut lin = [0.0; 3];
    for _ in 0..tries {
        lin = linear([light, c * hue.cos(), c * hue.sin()]);
        if lin.iter().all(|&v| v >= -eps && v <= 1.0 + eps) {
            break;
        }
        c *= step;
    }
    let code = |v: f64| (255.0 * v.clamp(0.0, 1.0).powf(1.0 / 2.2)).round_ties_even() as u8;
    format!("#{:02x}{:02x}{:02x}", code(lin[0]), code(lin[1]), code(lin[2]))
}

/// Five hues (background .. hot accent) -> the five colours, at the house lightness and chroma (LC).
pub fn stops(hues: [f64; 5], vivid: f64) -> Vec<String> {
    LC.iter().zip(hues).map(|(&(light, c), hue)| fit_hex(light, c * vivid, hue, 0.93, 40, 0.0)).collect()
}

/// Five colours that match a cover, from its hues (image::cover::hues): the bright stops its two strongest, the background
/// the hue of its shadows, the low stop halfway, the short way round.
pub fn cover_palette((hp, hs, hb, vivid): (f64, f64, f64, f64)) -> Vec<String> {
    stops([hb, hb + 0.5 * turn(hp - hb), hp, hs, hs], vivid)
}

/// WaveForm's own five colours: the badge's violet as the primary, its cyan as the bright second and the hot accent, over
/// its deep blue shadows.
pub fn emblem_palette() -> Vec<String> {
    let r = radians;
    stops([r(EM_SHADOW), r(290.0), r(EM_VIOLET), r(EM_CYAN), r(EM_CYAN)], 1.0)
}

/// hues()'s answer read off five colours (the main and second stops, the background, how vivid the main is): the badge in
/// a song's own colours. Two hues within 3 degrees are one, as a one-colour cover's are.
pub fn palette_hues(cols: &[String]) -> (f64, f64, f64, f64) {
    let lab: Vec<V3> = cols.iter().map(|h| hex_lab(h)).collect();
    let hue = |k: usize| lab[k][2].atan2(lab[k][1]);
    let (hp, mut hs, hb) = (hue(2), hue(3), hue(0));
    if turn(hs - hp).abs() < radians(3.0) {
        hs = hp;
    }
    (hp, hs, hb, (lab[2][1].hypot(lab[2][2]) / LC[2].1).clamp(0.05, 2.0))
}

/// What is vivid in a cover, for `strange`: of each of its places the way its hue points and how much it counts (its chroma cubed, as image::cover::hues weighs
/// them; what is nearly black does not count).
#[derive(Clone, Debug, Default)]
pub struct Vivid(Vec<V3>);

impl Vivid {
    /// small: the cover in a few hundred places, linear light.
    pub fn of(small: impl IntoIterator<Item = V3>) -> Vivid {
        let place = |rgb: V3| {
            let [l, a, b] = oklab_px(rgb);
            let c = a.hypot(b);
            (l > 0.25 && c > 0.004).then(|| [a / c, b / c, c.powi(3)])
        };
        Vivid(small.into_iter().filter_map(place).collect())
    }

    /// How strange five colours (linear, as the shaders have them) are to the cover: 0 they are its own, 1 it has nothing of them. Asked is how much of what is vivid in
    /// it has about the hue of one of the two bright ones. Over a library of 43 songs that is 0.42 or more for the colours made from the cover itself, and 0 for the
    /// colours of fire on a violet one. A grey cover has no hue: nothing is strange to it.
    pub fn strange(&self, pal: &[[f32; 3]]) -> f64 {
        let all: f64 = self.0.iter().map(|p| p[2]).sum();
        if all <= 0.0 {
            return 0.0;
        }
        let near = |colour: &[f32; 3]| {
            let [_, a, b] = oklab(colour.map(f64::from));
            let c = a.hypot(b).max(1e-9);
            self.0.iter().map(|p| p[2] * (((p[0] * a + p[1] * b) / c - 0.80) / 0.12).clamp(0.0, 1.0)).sum::<f64>() / all
        };
        let x = ((0.40 - near(&pal[2]).max(near(&pal[3]))) / 0.25).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    }
}

// ------------------------------------------------------------------- a song's own colours (user.json "colors")

/// The reactions a song may have its own of (Tuning.react), as config [react] names them.
pub const REACTIONS: [&str; 4] = ["camera", "kick_light", "flash", "voice"];

/// A song's own colours, checked and reduced to what changes something (user.json "colors": {title: {...}}, set in the app's
/// Appearance sheet). Every one may be left out. Turning and vividness keep each colour's lightness, so the flash and fog the
/// looks were tested with hold; a colour picked by hand may be brighter (the render measures every video's flashes all the
/// same).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tuning {
    /// "cover", "emblem" or a palettes.json name: the colours to start from, in place of the look's own
    pub from: Option<String>,
    /// degrees, -180..180: every colour turned that far round the Oklab hue circle, its lightness kept
    pub hue: Option<f64>,
    /// 0..2: every colour's chroma times this (0: grey, 1: as it is), its lightness kept
    pub vivid: Option<f64>,
    /// 0..1: how much of the cover a look that spreads it across the picture shows (meta "backdrop"): 0 it fills the frame, its top and
    /// bottom cut, as the looks were made; 1 the whole cover, black at its sides; between, part of each. The owner, 2026-12-15: "most art
    /// is square and tops and bottoms get cut off a lot"
    pub fit: Option<f64>,
    /// 0..2: the look's own vignette times this: 0 none, 1 as the look has it
    pub vignette: Option<f64>,
    /// 0..2: the cover's light in a look that spreads it behind (meta "backdrop"; common.glsl art_soft) times this: 0 dark, 1 as the look
    /// has it. The owner, 2026-12-16: "can cover art brightness settings be added to 'appearance' for styles that support it?"
    pub brightness: Option<f64>,
    /// five "#rrggbb" or None, background to hot accent: a colour picked by hand, used as it is
    pub stops: Option<Vec<Option<String>>>,
    /// what this song has in its middle in every look, in place of Settings' badge (the channel look) or the cover (a world): "cover" the
    /// song's cover, "waveform" WaveForm's badge, or a picture's path
    pub badge: Option<String>,
    /// how this song's picture reacts, in place of Settings' (config [react]): each of REACTIONS 0..2 times WaveForm's own; one left out
    /// follows Settings. Asked for with the sheet: "'How the picture reacts' settings should also be allowed per song under 'colors'"
    /// (2026-12-11)
    pub react: Vec<(&'static str, f64)>,
    /// the badge's printed equalizer plays this song's music (only a badge with the bars). Left out: off. The owner, 2026-12-14: under
    /// colours, off by default
    pub equalizer: bool,
    /// the badge is laid round the look's own body, as on Saturn's globe, in the looks that have one (meta "wrap"): the moon of an eclipse, a
    /// black hole. The owner, 2026-12-22: "styles/looks that have an object like Saturn should have the badge laid on the object like saturn as
    /// a new option in appearance"
    pub wrap: bool,
}

/// A song's own colours, checked; None when nothing changes. The error says what is wrong. names: palettes.json's.
pub fn tuning(given: &Value, names: &[String]) -> Result<Option<Tuning>, String> {
    let given = match given {
        Value::Null => return Ok(None),
        Value::Object(m) => m,
        _ => return Err("a song's colors must be a table".into()),
    };
    const KEYS: [&str; 11] = ["from", "hue", "vivid", "stops", "badge", "equalizer", "wrap", "react", "fit", "vignette", "brightness"];
    let first_unknown = |m: &Map<String, Value>, known: &[&str]| m.keys().filter(|k| !known.contains(&k.as_str())).min().cloned();
    if let Some(k) = first_unknown(given, &KEYS) {
        return Err(format!("a song's colors have no {}: from, hue, vivid, stops, badge, equalizer, wrap, react, fit, vignette or brightness", py::text(&k)));
    }
    let set = |k: &str| given.get(k).filter(|v| !v.is_null());
    let mut out = Tuning::default();
    if let Some(src) = set("from") {
        match src.as_str() {
            Some(s) if s == "cover" || s == "emblem" || names.iter().any(|n| n == s) => out.from = Some(s.into()),
            _ => return Err(format!("colors from \"{}\": cover, emblem or one of {}", py::show(src), names.join(", "))),
        }
    }
    for (key, lo, hi, same) in
        [("hue", -180.0, 180.0, 0.0), ("vivid", 0.0, 2.0, 1.0), ("fit", 0.0, 1.0, 0.0), ("vignette", 0.0, 2.0, 1.0), ("brightness", 0.0, 2.0, 1.0)]
    {
        let v = given.get(key).map_or(Some(same), Value::as_f64);
        let v = v.filter(|v| (lo..=hi).contains(v)).ok_or_else(|| format!("\"{key}\" must be a number from {} to {}", py::general(lo), py::general(hi)))?;
        let v = py::round_to(v, 3);
        let slot = match key {
            "hue" => &mut out.hue,
            "vivid" => &mut out.vivid,
            "fit" => &mut out.fit,
            "vignette" => &mut out.vignette,
            _ => &mut out.brightness,
        };
        *slot = (v != same).then_some(v);
    }
    if let Some(stops) = set("stops") {
        let hex = |s: &str| s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|c| c.is_ascii_hexdigit());
        let picked: Option<Vec<Option<String>>> = stops.as_array().filter(|a| a.len() == 5).and_then(|a| {
            a.iter()
                .map(|s| match s {
                    Value::Null => Some(None),
                    Value::String(s) if hex(s) => Some(Some(s.to_lowercase())),
                    _ => None,
                })
                .collect()
        });
        let picked = picked.ok_or("\"stops\" must be five colors, \"#rrggbb\" or null each")?;
        out.stops = picked.iter().any(Option::is_some).then_some(picked);
    }
    if let Some(badge) = set("badge") {
        let ok = badge.as_str().filter(|s| !py::strip(s).is_empty() && s.chars().count() <= 1024);
        out.badge = Some(py::strip(ok.ok_or("\"badge\" must be \"cover\", \"waveform\" or a picture's path")?).into());
    }
    if let Some(react) = set("react") {
        let react = react.as_object().ok_or("\"react\" must be a table: camera, kick_light, flash, voice")?;
        if let Some(k) = first_unknown(react, &REACTIONS) {
            return Err(format!("\"react\" has no {}: camera, kick_light, flash or voice", py::text(&k)));
        }
        for key in REACTIONS {
            let Some(v) = react.get(key).filter(|v| !v.is_null()) else { continue }; // follows Settings
            let v = v.as_f64().filter(|v| (0.0..=2.0).contains(v)).ok_or_else(|| format!("\"react\" {key} must be a number from 0 to 2"))?;
            out.react.push((key, py::round_to(v, 2))); // kept even at 1: it is this song's, whatever Settings say
        }
    }
    for (key, slot) in [("equalizer", &mut out.equalizer), ("wrap", &mut out.wrap)] {
        *slot = match given.get(key) {
            None => false,
            Some(Value::Bool(b)) => *b,
            Some(_) => return Err(format!("\"{key}\" must be true or false")),
        };
    }
    Ok((out != Tuning::default()).then_some(out))
}

impl Tuning {
    /// As user.json and the sidecar hold it: only what is set, in tuning()'s order.
    pub fn json(&self) -> Value {
        let mut out = Map::new();
        let mut put = |k: &str, v: Option<Value>| {
            if let Some(v) = v {
                out.insert(k.into(), v);
            }
        };
        put("from", self.from.clone().map(Value::from));
        put("hue", self.hue.map(Value::from));
        put("vivid", self.vivid.map(Value::from));
        put("fit", self.fit.map(Value::from));
        put("vignette", self.vignette.map(Value::from));
        put("brightness", self.brightness.map(Value::from));
        put("stops", self.stops.clone().map(Value::from));
        put("badge", self.badge.clone().map(Value::from));
        put("react", (!self.react.is_empty()).then(|| Value::Object(self.react.iter().map(|&(k, v)| (k.to_owned(), v.into())).collect())));
        put("equalizer", self.equalizer.then_some(Value::Bool(true)));
        put("wrap", self.wrap.then_some(Value::Bool(true)));
        Value::Object(out)
    }

    /// The song's own colours change its colours (not only its badge, its equalizer, where it lies, how it reacts or its cover's fit,
    /// vignette and brightness).
    pub fn recolored(&self) -> bool {
        self.from.is_some() || self.hue.is_some() || self.vivid.is_some() || self.stops.is_some()
    }
}

/// (fit, vignette, brightness) of a song's own colours: how much of its cover a look spreads behind it shows, the look's
/// vignette times what, and that cover's light times what. (0, 1, 1) as the looks were made.
pub fn framing(t: Option<&Tuning>) -> (f64, f64, f64) {
    t.map_or((0.0, 1.0, 1.0), |t| (t.fit.unwrap_or(0.0), t.vignette.unwrap_or(1.0), t.brightness.unwrap_or(1.0)))
}

/// The song's own colours from the settings (user.json "colors"); a broken entry is said and left out, it does not stop a
/// render.
pub fn song_tuning(cfg: &Value, title: &str, names: &[String]) -> Option<Tuning> {
    tuning(&cfg["colors"][title], names).unwrap_or_else(|e| {
        eprintln!("warning: {title}: its own colors are not used ({e})");
        None
    })
}

/// Five colours after a song's own colours (its "from" is look_colors()'s).
pub fn tune(base: &[String], t: Option<&Tuning>) -> Vec<String> {
    let Some(t) = t else { return base.iter().map(|h| h.to_lowercase()).collect() };
    let (turned, vivid) = (radians(t.hue.unwrap_or(0.0)), t.vivid.unwrap_or(1.0));
    base.iter()
        .enumerate()
        .map(|(i, hex)| match t.stops.as_ref().and_then(|s| s.get(i).cloned().flatten()) {
            Some(mine) => mine.to_lowercase(),
            None if turned == 0.0 && vivid == 1.0 => hex.to_lowercase(),
            None => {
                let lab = hex_lab(hex);
                fit_hex(lab[0], lab[1].hypot(lab[2]) * vivid, lab[2].atan2(lab[1]) + turned, 0.98, 120, 1e-4)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    /// Colours made from a cover are its own, whatever the cover; fire is strange to a violet one, and nothing to a grey one.
    #[test]
    fn colours_are_strange_to_a_cover_that_has_none_of_them() {
        let linear = |hex: &str| hex_to_linear(hex).map(f64::from);
        let fire = ["#060708", "#26303a", "#ff3a08", "#ff8f1c", "#ffe0a0"].map(hex_to_linear);
        for cover in ["#7054c8", "#c86a28", "#2f8f6a", "#b03050", "#3a78c8"] {
            let lab = hex_lab(cover);
            let hue = lab[2].atan2(lab[1]);
            let own: Vec<[f32; 3]> = cover_palette((hue, hue, hue, 1.0)).iter().map(|h| hex_to_linear(h)).collect();
            assert_eq!(Vivid::of([linear(cover)]).strange(&own), 0.0, "{cover}");
        }
        assert_eq!(Vivid::of([linear("#7054c8"), linear("#101018")]).strange(&fire), 1.0);
        assert_eq!(Vivid::of([linear("#c86a28")]).strange(&fire), 0.0);
        assert_eq!(Vivid::of([linear("#808080"), linear("#202020")]).strange(&fire), 0.0);
        // one that has a little of both: as strange as it has little of it, never more than all
        let both = Vivid::of([linear("#7054c8"), linear("#7054c8"), linear("#d0622a")]).strange(&fire);
        assert!((0.0..1.0).contains(&both), "{both}");
    }

    fn fixture() -> Value {
        serde_json::from_str(include_str!("../../fixtures/colors.json")).unwrap()
    }

    #[test]
    fn colour_arithmetic_is_numpys() {
        let f = fixture();
        let v3 = |v: &Value| -> V3 { std::array::from_fn(|i| v[i].as_f64().unwrap()) };
        type Case = (&'static str, fn(V3) -> V3);
        let cases: [Case; 4] = [("oklab", oklab), ("oklab_px", oklab_px), ("linear", linear), ("linear_px", linear_px)];
        for (key, fun) in cases {
            for case in f[key].as_array().unwrap() {
                assert_eq!(fun(v3(&case[0])), v3(&case[1]), "{key} {}", case[0]);
            }
        }
        for case in f["turn"].as_array().unwrap() {
            let x = case[0].as_f64().unwrap();
            assert_eq!((turn(x), around(x)), (case[1].as_f64().unwrap(), case[2].as_f64().unwrap()));
        }
    }

    #[test]
    fn palettes_are_pythons() {
        let f = fixture();
        let hexes = |v: &Value| -> Vec<String> { serde_json::from_value(v.clone()).unwrap() };
        assert_eq!(emblem_palette(), hexes(&f["emblem"]));
        let names = strings(&["static", "ember"]);
        for case in f["tune"].as_array().unwrap() {
            let t = tuning(&case[1], &names).unwrap();
            assert_eq!(tune(&hexes(&case[0]), t.as_ref()), hexes(&case[2]), "{}", case[1]);
        }
        for case in f["cover_palette"].as_array().unwrap() {
            let h: Vec<f64> = serde_json::from_value(case[0].clone()).unwrap();
            assert_eq!(cover_palette((h[0], h[1], h[2], h[3])), hexes(&case[1]));
        }
        for case in f["palette_hues"].as_array().unwrap() {
            let want: Vec<f64> = serde_json::from_value(case[1].clone()).unwrap();
            assert_eq!(palette_hues(&hexes(&case[0])), (want[0], want[1], want[2], want[3]));
        }
        for case in f["tuning"].as_array().unwrap() {
            let got = tuning(&case[0], &names).map(|t| t.map_or(Value::Null, |t| t.json()));
            // (Python had no "wrap", which came on 2026-12-22)
            let want = if let Some(e) = case[1].as_str() { Err(e.replace("equalizer, react", "equalizer, wrap, react")) } else { Ok(case[1].clone()) };
            assert_eq!(got, want, "{}", case[0]);
        }
    }

    #[test]
    fn what_a_tuning_says() {
        let names = strings(&["static"]);
        let t = tuning(&json!({"fit": 0.5, "badge": " cover "}), &names).unwrap().unwrap();
        assert!(!t.recolored() && t.badge.as_deref() == Some("cover"));
        assert_eq!(framing(Some(&t)), (0.5, 1.0, 1.0));
        assert_eq!(framing(None), (0.0, 1.0, 1.0));
        assert!(tuning(&json!({"hue": 0, "vivid": 1.0}), &names).unwrap().is_none());
    }
}
