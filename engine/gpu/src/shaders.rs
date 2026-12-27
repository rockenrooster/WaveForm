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

/// The same for a look with a lens: beside its light it says how far out of focus and how quick what a pixel shows is, and how far off it stands.
const LENS_FOOT: &str = "
layout(location = 0) out vec4 o_color;
layout(location = 1) out vec4 o_guide;
layout(location = 2) out float o_depth;
void main(){
    vec2 fc = gl_FragCoord.xy + u_jitter;
    vec2 wfP = (fc - 0.5 * u_res) / (0.5 * u_res.y);
    wf_ear = ear(wfP.x);
    vec4 c = scene(wfP, fc / u_res);
    if (any(isnan(c)) || any(isinf(c))) c = vec4(0.0);
    vec3 g = vec3(clamp(wf_blur, -WF_BLUR_MOST, WF_BLUR_MOST), clamp(wf_sweep, -200.0, 200.0));
    if (any(isnan(g))) g = vec3(0.0);
    o_color = clamp(c, 0.0, 64.0) * u_weight;
    o_guide = vec4(max(g.x, 0.0), max(-g.x, 0.0), g.yz) * u_weight;   // behind the focus and before it apart: an edge between them has both
    o_depth = wf_depth;
}";

/// The points of a look with a lens, each asked where it is as the sub-sample's share of the shutter opens and as it closes.
const POINT_VERTEX: &str = "
out vec4 wfPath;                       // where it is at the two moments: pixels from the frame's middle
out vec4 wfGlow;                       // its light; its Gaussian's width in pixels, 0 for none
out vec3 wfDeep;                       // how far off it is, over how much it fades as something comes before it, its disc's radius out of focus (pixels)
bool wfAsk(int id, float shift, out vec2 p, out float r, out vec3 light, out vec3 deep){
    wf_shift = shift;
    wf_depth = 1e9; wf_soft = 0.0; wf_blur = 0.0;
    p = vec2(0.0); r = 0.0; light = vec3(0.0);
    particle(id, p, r, light);
    deep = vec3(wf_depth, wf_soft > 0.0 ? wf_soft : 0.012 * abs(wf_depth), 0.0);
#ifdef WF_FOCUS
    deep.z = min(abs(wf_blur), WF_BLUR_MOST);
#endif
    return r > 0.0 && !any(isnan(p)) && !any(isinf(p)) && !any(isnan(light)) && !any(isinf(light)) && !any(isnan(deep)) && max(light.r, max(light.g, light.b)) > 1e-6;
}
void main(){
    gl_Position = vec4(0.0);
    wfPath = wfGlow = vec4(0.0);
    wfDeep = vec3(0.0);
    vec2 a, b;
    float ra, rb;
    vec3 la, lb, da, db;
#ifdef WF_STREAKS
    bool on = wfAsk(gl_VertexID, -0.5 * u_step, a, ra, la, da), still = wfAsk(gl_VertexID, 0.5 * u_step, b, rb, lb, db);
    if(!on && !still) return;
    if(!on){ a = b; ra = rb; la = lb = 0.5 * lb; da = db; }
    else if(!still){ b = a; rb = ra; lb = la = 0.5 * la; db = da; }
    else if(length(b - a) > 0.16) a = b;                               // it began again somewhere else between the two
#else
    if(!wfAsk(gl_VertexID, 0.0, a, ra, la, da)) return;
    b = a; rb = ra; lb = la; db = da;
#endif
    float k = 0.5 * u_res.y, r = min(0.5 * (ra + rb) * k, 0.06 * k), w = sqrt(r * r + 0.30);   // a point smaller than a pixel keeps its flux
    wfPath = vec4(a, b) * k - u_jitter.xyxy;
    wfGlow = vec4(clamp(0.5 * (la + lb) * (r * r / (w * w)), 0.0, 64.0), w);
    wfDeep = vec3(0.5 * (da.xy + db.xy), 0.5 * (da.z + db.z) * k);
}";

/// A point's path made a strip that holds all of its light.
const POINT_GEOMETRY: &str = "#version 330 core
layout(points) in;
layout(triangle_strip, max_vertices = 4) out;
uniform vec2 u_res;
in vec4 wfPath[];
in vec4 wfGlow[];
in vec3 wfDeep[];
noperspective out vec2 wfAt;           // along the path from its beginning, and across it: pixels
flat out vec4 wfInk;                   // its light; the path's length
flat out vec4 wfForm;                  // its width, its disc, how far off, how softly it hides
void main(){
    float w = wfGlow[0].w;
    if(!(w > 0.0)) return;
    vec2 a = wfPath[0].xy, d = wfPath[0].zw - a;
    float len = length(d), pad = 2.3 * w + 1.12 * wfDeep[0].z + 0.5;
    vec2 u = len > 1e-3 ? d / len : vec2(1.0, 0.0), v = vec2(-u.y, u.x);
    vec2 low = min(a, a + d) - pad, high = max(a, a + d) + pad;
    if(any(greaterThan(low, 0.5 * u_res)) || any(lessThan(high, -0.5 * u_res))) return;
    for(int k = 0; k < 4; k++){
        wfAt = vec2((k & 1) == 0 ? -pad : len + pad, (k & 2) == 0 ? -pad : pad);
        wfInk = vec4(wfGlow[0].rgb, len);
        wfForm = vec4(w, wfDeep[0].z, wfDeep[0].xy);
        gl_Position = vec4((a + u * wfAt.x + v * wfAt.y) / (0.5 * u_res), 0.0, 1.0);
        EmitVertex();
    }
    EndPrimitive();
}";

const POINT_FRAGMENT: &str = "#version 330 core
uniform float u_weight;
uniform sampler2D u_depth;             // how far off what stands there is
noperspective in vec2 wfAt;
flat in vec4 wfInk, wfForm;
out vec4 o_color;
// How long a disc that flies along is over this place, of the time it flies: its edge as soft as e.
float over(vec2 at, float len, float r, float e){
    float l = max(len, 1.3 * e), s = at.x + 0.5 * (l - len), sum = 0.0;
    for(int k = -2; k <= 2; k++){
        float q = max(r + 0.5 * float(k) * e, 0.0), h = q * q - at.y * at.y;
        if(h > 0.0){ h = sqrt(h); sum += clamp(s + h, 0.0, l) - clamp(s - h, 0.0, l); }
    }
    return sum / (5.0 * l);
}
float erf(float x){ float q = x * x; return sign(x) * sqrt(1.0 - exp(-q * (1.2732395 + 0.147 * q) / (1.0 + 0.147 * q))); }
void main(){
    float w = wfForm.x, disc = wfForm.y, len = wfInk.w;
    // sharp: a Gaussian drawn along its path. Its light is the same however far it flew
    float across = exp(-wfAt.y * wfAt.y / (w * w));
    float sharp = across * (len > 0.02 * w ? (erf(wfAt.x / w) - erf((wfAt.x - len) / w)) * 0.88622693 * w / len : exp(-wfAt.x * wfAt.x / (w * w)));
    float shade = sharp;
    if(disc > 0.25 * w){                                              // out of focus: a disc, a little brighter at its edge, as a lens makes it
        float d = length(vec2(wfAt.x - clamp(wfAt.x, 0.0, len), wfAt.y)), e = 0.55 * w + 0.05 * disc + 0.5;
        float flat_ = over(wfAt, len, disc, e) * mix(0.80 + 0.40 * min(d * d / (disc * disc), 1.0), 1.0, min(len / disc, 1.0));
        flat_ *= w * w / (disc * disc + 0.5 * e * e);
        shade = mix(sharp, flat_, smoothstep(0.25, 1.1, disc / w));
    }
#ifdef WF_DEPTH
    float there = texelFetch(u_depth, ivec2(gl_FragCoord.xy), 0).r;
    shade *= smoothstep(-0.5, 0.5, (there - wfForm.z) / max(wfForm.w, 1e-6));
#endif
    if(!(shade > 0.0)) discard;
    o_color = vec4(wfInk.rgb * shade * u_weight, 0.0);
}";

/// A look's simulation: one tick of one cell.
const SIM_FOOT: &str = "
layout(location = 0) out vec4 o_a;
layout(location = 1) out vec4 o_b;
void main(){
    vec4 a = vec4(0.0), b = vec4(0.0);
    tick(ivec2(gl_FragCoord.xy), a, b);
    if(any(isnan(a)) || any(isinf(a))) a = vec4(0.0);
    if(any(isnan(b)) || any(isinf(b))) b = vec4(0.0);
    o_a = a;
    o_b = b;
}";

/// What a look with a field knows of its camera, in every one of its stages.
const CAMERA: &str = "
uniform vec3 u_cam, u_cam_right, u_cam_up, u_cam_ahead;   // where it is, and its three directions
uniform float u_cam_focal, u_cam_near;   // the ray through p goes along u_cam_focal * u_cam_ahead + p.x * u_cam_right + p.y * u_cam_up; nothing is nearer than u_cam_near
";

/// Places a point of a model. What is `far` ahead has the depth 0.5 - 0.5 * u_cam_near / far, which is always less than the 0.5 of what fills the
/// picture.
const MODEL_VERTEX: &str = "
layout(location = 0) in vec3 wfOn;
layout(location = 1) in vec3 wfOut;
layout(location = 2) in vec4 wfPlace;         // of the copy: where it is from the eye, and how large
layout(location = 3) in vec4 wfTurn;
uniform vec3 u_moved;                         // how far the field has moved since the middle of the frame, seen from the eye
out vec3 wfAt, wfNormal, wfModel;
flat out float wfSize;
vec3 wfTurned(vec3 v){ return v + 2.0 * cross(wfTurn.xyz, cross(wfTurn.xyz, v) + wfTurn.w * v); }
void main(){
    wfModel = wfOn;
    wfSize = wfPlace.w;
    wfNormal = wfTurned(wfOut);
    wfAt = wfPlace.xyz + u_moved + wfTurned(wfOn * wfPlace.w);
    vec3 c = vec3(dot(wfAt, u_cam_right), dot(wfAt, u_cam_up), dot(wfAt, u_cam_ahead));
    gl_Position = vec4((u_cam_focal * c.xy * u_res.y - 2.0 * u_jitter * c.z) / u_res, -u_cam_near, c.z);
}";

const MODEL_FOOT: &str = "
in vec3 wfAt, wfNormal, wfModel;
flat in float wfSize;
out vec4 o_color;
void main(){
    vec3 c = model(wfAt, normalize(wfNormal), wfModel, wfSize);
    if (any(isnan(c)) || any(isinf(c))) c = vec3(0.0);
    o_color = vec4(clamp(c, 0.0, 64.0), 0.0);
}";

/// What a look has before and between its models without being solid: its own light, and how much of each colour behind it goes through.
const VEIL_FOOT: &str = "
layout(location = 0, index = 0) out vec4 o_light;
layout(location = 0, index = 1) out vec4 o_through;
void main(){
    vec3 light = vec3(0.0), through = vec3(1.0);
    float far = veil((gl_FragCoord.xy + u_jitter - 0.5 * u_res) / (0.5 * u_res.y), light, through);
    if(!(far > u_cam_near) || any(isnan(light)) || any(isinf(light)) || any(isnan(through))) discard;
    gl_FragDepth = 0.5 - 0.5 * u_cam_near / far;
    o_light = vec4(clamp(light, 0.0, 64.0), 0.0);
    through = clamp(through, 0.0, 1.0);
    o_through = vec4(through, dot(through, vec3(1.0 / 3.0)));
}";

const MAP_FOOT: &str = "
uniform vec2 u_map_size;
out vec4 o_color;
void main(){ o_color = vec4(clamp(map(gl_FragCoord.xy / u_map_size), 0.0, 1.0), 0.0, 1.0); }";

/// What a look asks of the engine beside its picture, by its meta: "particles", "solid", "lens", "sim", "field"; laid: the song has its badge round the
/// look's own body (meta "wrap"), which is a program of its own, so that the look without it is the same to the bit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asks {
    pub particles: bool,
    pub solid: bool,
    pub laid: bool,
    pub depth: bool,
    pub focus: bool,
    pub streaks: bool,
    pub sweep: bool,
    pub sim: bool,
    pub field: bool,
}

impl Asks {
    /// Its light goes through a lens (lens.rs): the look says more of a pixel than its colour.
    pub fn lens(self) -> bool {
        self.depth || self.focus || self.streaks || self.sweep
    }

    /// What every stage of the look begins with: the shared text, after the names of what it asked for.
    fn head(self, lib: &Lib) -> String {
        let names = [
            (self.laid, "WRAP"),
            (self.solid, "SOLID"),
            (self.lens(), "LENS"),
            (self.depth, "DEPTH"),
            (self.focus, "FOCUS"),
            (self.streaks, "STREAKS"),
            (self.sweep, "SWEEP"),
        ];
        let said: String = names.iter().filter(|n| n.0).map(|n| format!("#define WF_{}\n", n.1)).collect();
        let more = if self.sim { format!("{}\n", lib.sim) } else { String::new() };
        format!("#version 330 core\n{said}{}\n{more}{}", lib.common, if self.field { CAMERA } else { "" })
    }
}

/// The text the looks share: common.glsl, and sim.glsl for those with a simulation.
pub struct Lib {
    pub common: String,
    pub sim: String,
}

/// (vertex, fragment) of a scene: `src` is its file's text.
pub fn scene_sources(lib: &Lib, src: &str, asks: Asks) -> (String, String) {
    let mut pre = asks.head(lib);
    if asks.lens() {
        return (vert(), format!("{pre}#line 1\n{src}{LENS_FOOT}"));
    }
    let mut vertex = vert();
    if asks.particles {
        pre.push_str("#define WF_PARTICLES\n");
        vertex = format!("{pre}#define WF_VERTEX\n#line 1\n{src}{}", point_vert());
    }
    (vertex, format!("{pre}#line 1\n{src}{FOOT}"))
}

/// (vertex, geometry, fragment) of the points of a look with a lens. In them u_time, u_flow and u_clock are wf_shift seconds later than the
/// sub-sample's own moment: what flies is asked where it is twice.
pub fn point_sources(lib: &Lib, src: &str, asks: Asks) -> [String; 3] {
    let mut head = asks.head(lib);
    for (name, pace) in [("u_time", "1.0"), ("u_flow", "wfFlowPace"), ("u_clock", "wfClockPace")] {
        let (said, own) = (format!("uniform float {name};"), format!("wf{}", name));
        assert_eq!(head.matches(&said).count(), 1, "common.glsl must say \"{said}\" once");
        let pace_of = if pace == "1.0" { String::new() } else { format!(" uniform float {pace};") };
        head = head.replacen(&said, &format!("uniform float {own};{pace_of}\n#define {name} ({own} + wf_shift * {pace})\n"), 1);
    }
    let depth = if asks.depth { "#version 330 core\n#define WF_DEPTH" } else { "#version 330 core" };
    [
        format!("{head}#define WF_PARTICLES\n#define WF_VERTEX\n#line 1\n{src}{POINT_VERTEX}"),
        POINT_GEOMETRY.to_owned(),
        POINT_FRAGMENT.replacen("#version 330 core", depth, 1),
    ]
}

/// The vertex stage of a look's points, to be asked and not drawn (gl::Program::asked): it is wf_points() there, and `more` has the main() that calls it.
pub fn asked_points(lib: &Lib, src: &str, asks: Asks, more: &str) -> String {
    let [vertex, _, _] = point_sources(lib, src, asks);
    format!("{}\n#undef main\n{more}", vertex.replacen("#line 1\n", "#define main wf_points\n#line 1\n", 1))
}

/// The same of its solid things: wf_solids().
pub fn asked_solids(lib: &Lib, src: &str, asks: Asks, more: &str) -> String {
    let [(vertex, _), _] = solid_sources(lib, src, asks);
    format!("{}\n#undef main\n{more}", vertex.replacen("#line 1\n", "#define main wf_solids\n#line 1\n", 1))
}

/// (vertex, fragment) of a look's simulation (sim.rs): its tick(), drawn over the grid.
pub fn sim_sources(lib: &Lib, src: &str, asks: Asks) -> (String, String) {
    let head = Asks { sim: true, ..asks }.head(lib).replacen("#version 330 core\n", "#version 330 core\n#define WF_SIM\n", 1);
    (vert(), format!("{head}#line 1\n{src}{SIM_FOOT}"))
}

/// A look's file with something more defined, and another end.
fn stage(lib: &Lib, src: &str, asks: Asks, defined: &str, foot: &str) -> String {
    format!("{}#define {defined}\n#line 1\n{src}{foot}", asks.head(lib))
}

/// (vertex, fragment) of the models of a look with a field (field.rs): its model() lights them.
pub fn model_sources(lib: &Lib, src: &str, asks: Asks) -> (String, String) {
    (format!("{}{MODEL_VERTEX}", asks.head(lib)), stage(lib, src, asks, "WF_MODEL", MODEL_FOOT))
}

/// ... and of what it has before and between them: its veil().
pub fn veil_sources(lib: &Lib, src: &str, asks: Asks) -> (String, String) {
    (vert(), stage(lib, src, asks, "WF_VEIL", VEIL_FOOT))
}

/// ... and of map k of those that it draws once: its map().
pub fn map_sources(lib: &Lib, src: &str, asks: Asks, k: usize) -> (String, String) {
    (vert(), stage(lib, src, asks, &format!("WF_MAP {k}"), MAP_FOOT))
}

/// (vertex, fragment) of a scene's solid things, and of the same seen from the look's lamp, which only their depth is wanted of.
pub fn solid_sources(lib: &Lib, src: &str, asks: Asks) -> [(String, String); 2] {
    let pre = Asks { solid: true, ..asks }.head(lib);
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
