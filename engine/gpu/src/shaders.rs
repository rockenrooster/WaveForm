//! The shader text, put together from common.glsl, the scene and the pieces here. The looks were tuned and measured with this very
//! text: what the compiler sees must not change by a character.

use std::path::Path;

/// Every full-screen pass (a scene, the ring layer, bloom, the final picture) is drawn as this many bands across the frame, not as
/// one triangle over all of it, and a scene's bands and its particles are handed to the graphics card a piece at a time
/// (Engine::pass). The card's scheduler gives its time to other programs, the desktop's compositor (DWM) first, between pieces of
/// work it has been handed, not inside one. A frame handed over whole kept every other program waiting for the card up to 49 ms at a
/// time (Gargantua at 4K, on a card whose dxdiag says "Graphics Preemption: Primitive"): the desktop stuttered for as long as a video
/// was being made (the owner, 2026-12-20: "the Windows desktop will become less and less responsive over time"). In pieces it waits
/// 5.5 ms at most, and a frame takes as long as before (Gargantua at 4K: 57 to 62 ms a frame before, 58 after; Voltage 27 to 36, then
/// 28 and 29).
///
/// Every pixel is still drawn once, by the same arithmetic from gl_FragCoord (no pass reads an interpolated value), and particles in
/// the order they were, so the picture is the same to the bit. The bands' edges fall on even pixels at every frame size the app makes
/// (a 2x2 block of pixels is never split between two of them).
pub const STRIPS: usize = 4;
/// The vertices of one full-screen pass: two triangles a band.
pub const FULL: i32 = 6 * STRIPS as i32;

/// A text file with every kind of line end a \n: a shader checked out with Windows line ends is then the same text as with Unix ones.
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

/// A full-screen pass's vertex position from gl_VertexID, band by band.
fn grid() -> String {
    // Python writes the band count as float(STRIPS): "4.0"
    format!(
        "\n    int wfB = gl_VertexID / 6, wfK = gl_VertexID - wfB * 6;   // the band, and the corner of its two triangles\n    vec2 wfV = vec2(wfK == 1 || wfK >= 4 ? 1.0 : 0.0, (float(wfB) + (wfK == 2 || wfK == 3 || wfK == 5 ? 1.0 : 0.0)) / {:.1});\n    gl_Position = vec4(wfV * 2.0 - 1.0, 0.0, 1.0);",
        STRIPS as f64
    )
}

/// The vertex shader of every full-screen pass without particles.
pub fn vert() -> String {
    format!("#version 330 core\nvoid main(){{{}\n}}", grid())
}

/// Optional light particles. One program for both draws so that motion blur, the song clock and all texture bindings agree down to
/// the sub-sample. The first FULL vertices are the usual full-screen pass. The others emit light only.
fn point_vert() -> String {
    format!(
        "\nflat out vec4 wfSpot;\nvoid main(){{\n    wfSpot = vec4(0.0);\n    gl_PointSize = 1.0;\n    if(gl_VertexID < {FULL}){{{}\n        return;\n    }}\n    vec2 p;\n    float radius;\n    vec3 light;\n    particle(gl_VertexID - {FULL}, p, radius, light);\n    if(!(radius > 0.0) || any(isnan(p)) || any(isinf(p)) || any(isnan(light)) || any(isinf(light))){{\n        gl_Position = vec4(2.0, 2.0, 2.0, 1.0);\n        return;\n    }}\n    // Broaden subpixel Gaussians for the pixel aperture, conserving their flux.\n    float r = min(radius * 0.5 * u_res.y, 14.0);\n    float w = sqrt(r * r + 0.30);\n    gl_PointSize = ceil(4.5 * w);\n    gl_Position = vec4((p * u_res.y - 2.0 * u_jitter) / u_res, 0.0, 1.0);\n    wfSpot = vec4(clamp(light * (r * r / (w * w)), 0.0, 64.0), gl_PointSize / w);\n}}",
        grid()
    )
}

/// The fragment shader's main, after the scene's own code.
const FOOT: &str = "\n#ifdef WF_PARTICLES\nflat in vec4 wfSpot;\n#endif\nout vec4 o_color;\nvoid main(){\n#ifdef WF_PARTICLES\n    if(wfSpot.w > 0.0){\n        vec2 v = (gl_PointCoord - 0.5) * wfSpot.w;\n        o_color = vec4(wfSpot.rgb * exp(-dot(v, v)) * u_weight, 0.0);\n        return;\n    }\n#endif\n    vec2 fc = gl_FragCoord.xy + u_jitter;\n    vec2 wfP = (fc - 0.5 * u_res) / (0.5 * u_res.y);\n    wf_ear = ear(wfP.x);                                 // each side of the picture hears its own channel\n    vec4 c = scene(wfP, fc / u_res);\n    if (any(isnan(c)) || any(isinf(c))) c = vec4(0.0);   // one NaN pixel is a black square after bloom\n    o_color = clamp(c, 0.0, 64.0) * u_weight;            // cap fireflies\n}";

/// What every stage of a scene begins with. solid: it has solid things (WF_SOLID: common.glsl's part for them).
fn head(common: &str, solid: bool) -> String {
    format!("#version 330 core\n{}{common}\n", if solid { "#define WF_SOLID\n" } else { "" })
}

/// (vertex, fragment) of a scene: `common` is common.glsl's text, `src` the scene's.
pub fn scene_sources(common: &str, src: &str, particles: bool, solid: bool) -> (String, String) {
    let mut pre = head(common, solid);
    let mut vertex = vert();
    if particles {
        pre.push_str("#define WF_PARTICLES\n");
        vertex = format!("{pre}#define WF_VERTEX\n#line 1\n{src}{}", point_vert());
    }
    (vertex, format!("{pre}#line 1\n{src}{FOOT}"))
}

/// (vertex, fragment) of a scene's solid things, and of the same seen from the look's lamp, which only their depth is wanted of.
pub fn solid_sources(common: &str, src: &str) -> [(String, String); 2] {
    let pre = head(common, true);
    let stage = |defines: &str| format!("{pre}{defines}#line 1\n{src}");
    [
        (stage("#define WF_SOLID_VERTEX\n"), stage("#define WF_SOLID_FRAGMENT\n")),
        (stage("#define WF_SOLID_VERTEX\n#define WF_SHADE\n"), "#version 330 core\nvoid main(){}".to_owned()),
    ]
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
