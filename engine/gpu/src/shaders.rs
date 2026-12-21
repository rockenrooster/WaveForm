//! The shader text, put together exactly as `stviz/gl.py` does it: `common.glsl`, the scene, `_VERT`, `_POINT_VERT`,
//! `_FOOT` and the same defines, so the GLSL compiler sees the very characters Python handed it.

use std::path::Path;

/// Every full-screen pass is drawn as this many bands across the frame (gl.STRIPS), a scene's handed to the card a band
/// at a time, so the desktop gets the card between them.
pub const STRIPS: usize = 4;
/// The vertices of one full-screen pass: two triangles a band (gl.FULL).
pub const FULL: i32 = 6 * STRIPS as i32;

/// A text file as Python's `Path.read_text(encoding="utf-8")` gives it: universal newlines (`\r\n` and a lone `\r`
/// become `\n`). A shader checked out with Windows line ends is then the same text as with Unix ones.
pub fn read_text(path: &Path) -> Result<String, String> {
    let raw = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = String::from_utf8(raw).map_err(|e| format!("{}: not UTF-8 ({e})", path.display()))?;
    Ok(universal_newlines(&text))
}

pub fn universal_newlines(text: &str) -> String {
    if !text.contains('\r') {
        return text.to_owned();
    }
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// gl._GRID: a full-screen pass's vertex position from gl_VertexID, band by band.
fn grid() -> String {
    // Python writes the band count as float(STRIPS): "4.0"
    format!(
        "\n    int wfB = gl_VertexID / 6, wfK = gl_VertexID - wfB * 6;   // the band, and the corner of its two triangles\n    vec2 wfV = vec2(wfK == 1 || wfK >= 4 ? 1.0 : 0.0, (float(wfB) + (wfK == 2 || wfK == 3 || wfK == 5 ? 1.0 : 0.0)) / {:.1});\n    gl_Position = vec4(wfV * 2.0 - 1.0, 0.0, 1.0);",
        STRIPS as f64
    )
}

/// gl._VERT: the vertex shader of every full-screen pass without particles.
pub fn vert() -> String {
    format!("#version 330 core\nvoid main(){{{}\n}}", grid())
}

/// gl._POINT_VERT: the first FULL vertices are the full-screen pass, the others the scene's particles.
fn point_vert() -> String {
    format!(
        "\nflat out vec4 wfSpot;\nvoid main(){{\n    wfSpot = vec4(0.0);\n    gl_PointSize = 1.0;\n    if(gl_VertexID < {FULL}){{{}\n        return;\n    }}\n    vec2 p;\n    float radius;\n    vec3 light;\n    particle(gl_VertexID - {FULL}, p, radius, light);\n    if(!(radius > 0.0) || any(isnan(p)) || any(isinf(p)) || any(isnan(light)) || any(isinf(light))){{\n        gl_Position = vec4(2.0, 2.0, 2.0, 1.0);\n        return;\n    }}\n    // Broaden subpixel Gaussians for the pixel aperture, conserving their flux.\n    float r = min(radius * 0.5 * u_res.y, 14.0);\n    float w = sqrt(r * r + 0.30);\n    gl_PointSize = ceil(4.5 * w);\n    gl_Position = vec4((p * u_res.y - 2.0 * u_jitter) / u_res, 0.0, 1.0);\n    wfSpot = vec4(clamp(light * (r * r / (w * w)), 0.0, 64.0), gl_PointSize / w);\n}}",
        grid()
    )
}

/// gl._FOOT: the fragment shader's main, after the scene's own code.
const FOOT: &str = "\n#ifdef WF_PARTICLES\nflat in vec4 wfSpot;\n#endif\nout vec4 o_color;\nvoid main(){\n#ifdef WF_PARTICLES\n    if(wfSpot.w > 0.0){\n        vec2 v = (gl_PointCoord - 0.5) * wfSpot.w;\n        o_color = vec4(wfSpot.rgb * exp(-dot(v, v)) * u_weight, 0.0);\n        return;\n    }\n#endif\n    vec2 fc = gl_FragCoord.xy + u_jitter;\n    vec4 c = scene((fc - 0.5 * u_res) / (0.5 * u_res.y), fc / u_res);\n    if (any(isnan(c)) || any(isinf(c))) c = vec4(0.0);   // one NaN pixel is a black square after bloom\n    o_color = clamp(c, 0.0, 64.0) * u_weight;            // cap fireflies\n}";

/// (vertex, fragment) of a scene (gl.Scene): `common` is common.glsl's text, `src` the scene's.
pub fn scene_sources(common: &str, src: &str, particles: bool) -> (String, String) {
    let mut pre = format!("#version 330 core\n{common}\n");
    let mut vertex = vert();
    if particles {
        pre.push_str("#define WF_PARTICLES\n");
        vertex = format!("{pre}#define WF_VERTEX\n#line 1\n{src}{}", point_vert());
    }
    (vertex, format!("{pre}#line 1\n{src}{FOOT}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newlines_as_python_reads_them() {
        assert_eq!(universal_newlines("a\r\nb\rc\nd"), "a\nb\nc\nd");
        assert_eq!(universal_newlines("plain\n"), "plain\n");
    }

    #[test]
    fn the_grid_writes_the_band_count_as_python_does() {
        assert!(vert().contains("/ 4.0);"), "{}", vert());
        assert!(vert().starts_with("#version 330 core\nvoid main(){\n    int wfB"));
        assert!(vert().ends_with("0.0, 1.0);\n}"));
    }
}
