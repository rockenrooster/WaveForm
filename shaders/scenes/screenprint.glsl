/* meta
{"title": "Screenprint", "family": "spectrum", "roles": ["test"], "energy": 2, "mood": [0.40, 0.35], "demo_palette": "sunset",
 "disc": [0.0, 0.0, 0.20], "rings": ["none"], "hit_soft": 0.5,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.0, "rim": 0.0},
 "post": {"bloom": 0.08, "threshold": 1.6, "vignette": 0.45}}
*/
// screenprint -- the owner's mockup 3 (2026-12-10): a record printed in flat inks on dark paper. The cover is the
// record's label. On the record, eight wedges each carry a waveform in one ink (six as rows of teeth, two as ripples),
// the grooves between them; round the record a scalloped band in two inks with a cream line through it, halftone
// dots in its hollows, a sunburst of round-ended bars in sixteen fans (the spectrum: bass at the top, mirrored down
// both sides) and, outside, a ring of sixteen waveform shapes joined end to end: a solid silhouette with cream bars
// in it, then a pair of cream loops, and at the quarters a run of plain bars. No light anywhere: inks on paper, a
// little worn, the paper's grain through all of it.
// The inks: three are the cover's own colours (its main one, a pale one, a deep one), each at an ink's flat value;
// two are the mockup's warm inks, a red and a mustard, as the accent a print like this carries; and a cream.
// The song's clock: a cream notch going once round the record's edge.

#define PX (2.0 / u_res.y)
float sqr(float x){ return x * x; }   // pow(x, 2.0) is undefined for x < 0 on some GPUs

const float NC = 25.0;
float ctl(float j){
    j = abs(j);
    j = j > NC - 1.0 ? 2.0 * (NC - 1.0) - j : j;
    return specSoft(0.08 + 0.66 * j / (NC - 1.0), 0.0, 1.6);
}
float lvl(float f){
    float u = f * (NC - 1.0), i = floor(u), t = u - i, t2 = t * t, t3 = t2 * t;
    float s = ((1.0 - 3.0 * t + 3.0 * t2 - t3) * ctl(i - 1.0) + (3.0 * t3 - 6.0 * t2 + 4.0) * ctl(i)
             + (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) * ctl(i + 1.0) + t3 * ctl(i + 2.0)) / 6.0;
    return pow(sat((s - 0.18) / 0.82), 1.3);
}

// A colour as a printing ink: at the flat value v, its colour kept by s.
vec3 asInk(vec3 c, float v, float s){
    c = mix(vec3(luma(c)), c, s);
    return c * (v / max(luma(c), 0.03));
}
// The five inks, in turn: red, mustard, the cover's main colour, its pale one, its deep one. A drop prints brighter.
vec3 ink(float i){
    int k = int(mod(i, 5.0));
    vec3 c = k == 0 ? mix(vec3(0.520, 0.078, 0.018), asInk(C_MID, 0.16, 1.0), 0.07)
           : k == 1 ? mix(vec3(0.560, 0.300, 0.050), asInk(C_HI, 0.30, 1.0), 0.22)
           : k == 2 ? asInk(C_MID, 0.210, 0.85)
           : k == 3 ? asInk(C_HI, 0.340, 0.75)
           :          asInk(C_LOW, 0.110, 0.90);
    return c * (0.86 + 0.14 * sat(u_energy * 1.6) + 0.34 * u_drop);
}
vec3 cream(){ return mix(vec3(0.74, 0.60, 0.34), asInk(C_HOT, 0.58, 1.0), 0.12) * (0.86 + 0.14 * sat(u_energy * 1.6) + 0.30 * u_drop); }

// Laying an ink: how well it took here (a worn screen print: a speckle of missing ink).
float took(vec2 p, float seed){
    float n = fbm(p * 55.0 + seed * 17.0);
    return smoothstep(0.30, 0.46, n + 0.12);
}
// A halftone screen: dots on a slanted grid, for the inks that are printed as a tint.
float screen_(vec2 p, float size){
    vec2 g = rot(0.5) * p * 105.0;
    return smoothstep(size + 0.10, size - 0.10, length(fract(g) - 0.5));
}

vec4 scene(vec2 p, vec2 uv){
    vec2 d = p - u_disc.xy;
    float r = length(d), R = u_disc.z, k = 0.935 + 0.035 * u_drop;    // the print's size. The disc is only the label
    float th = atan(d.x, d.y);                                            // 0 at the top, clockwise
    float open = sat(0.25 + 0.75 * u_energy + 0.25 * u_drop);
    float live = 1.0 - 0.25 * u_build;

    // ---- the paper: dark, fibres and grain
    vec3 paper = C_BG * 0.45 + vec3(0.021, 0.030, 0.040);
    float fib = fbm(vec2(p.x * 3.0, p.y * 90.0) + 3.0) * 0.5 + fbm(p * 70.0) * 0.5;
    float speck = smoothstep(0.72, 0.80, fbm(p * 150.0 + 9.0));
    paper *= (0.80 + 0.34 * fib + 0.25 * speck) * (1.0 + 0.38 * u_drop);       // the whole print a shade lighter in a drop
    vec3 col = paper;

    // the ink layers below are drawn with `lay`: mix toward the ink where it is, as much as it took
    #define lay(c, m, s) col = mix(col, (c) * (0.90 + 0.14 * fib), sat(m) * took(p, s))

    // ---- the cover, printed first and faintly across the sheet (every visual shows the cover; the owner, 2026-12-11):
    // a coarse halftone of its light in its own colours, as a dark ink just over the paper, fading out at the sheet's
    // edges and under the print. In a print it is a layer of ink like the rest, not a light.
    {
        float asp = u_res.x / u_res.y;
        vec2 c = p / 0.95;
        vec2 e = vec2(asp, 1.0) - abs(c);
        float m = smoothstep(0.0, 0.46, e.x) * smoothstep(0.0, 0.40, e.y);
        vec3 cv = art_soft(c / (2.0 * asp) + 0.5, 1.9);
        float v = sat(luma(cv) * art_gain(0.20) * 2.4);                     // its light: about 0.5 where it is as bright as it is on average
        vec2 g = rot(0.26) * p * 64.0;
        float dot_ = smoothstep(0.10, -0.10, length(fract(g) - 0.5) - (0.06 + 0.40 * v));   // bigger dots where it is lighter
        vec3 tint = asInk(mix(cv, C_MID, 0.25), 0.070, 0.75) * (1.0 + 0.38 * u_drop);   // lighter in a drop, as the paper is
        lay(tint, dot_ * m * m * mix(0.30, 0.85, smoothstep(0.42, 1.05, r)) * u_has_art, 60.0);   // no cover: no dots
    }

    // ---- the outer ring: sixteen waveform shapes joined end to end. Always printed (a print does not fade in): in a
    // quiet passage the shapes are low, and the music raises them
    {
        const float NU = 16.0;
        const float show = 1.0;
        float rb = 0.815 * k, half_ = 0.5 * TAU / NU;
        float u = floor(th / (TAU / NU) + 0.5), au = u * TAU / NU;
        float x = (th - au) / half_;                                     // -1 .. 1 across the unit
        float f = abs(u) / (0.5 * NU);
        float lv = lvl(f);
        vec2 hs = hash22(vec2(u, floor(u_seed * 23.0) + 4.0));
        float yr = abs(r - rb);
        bool quarter = mod(u, 4.0) < 0.5;
        // the silhouette (x -1 .. 0.4) with its cream bars; at the quarters only the bars, in mustard
        float xb = (x + 0.225) / 0.775;
        float H = (0.036 + 0.050 * lv + 0.010 * open) * k * live;
        #define SIL(q) (H * pow(max(1.0 - (q) * (q), 0.0), 0.40) * (0.58 + 0.42 * cos((q) * (4.2 + 2.2 * hs.x) + TAU * hs.y + 0.5 * u_flow)))
        if (abs(xb) < 1.0) {
            float hB = SIL(xb);
            if (!quarter) lay(ink(u * 3.0 + floor(u_seed * 5.0) + (mod(u, 5.0) < 0.5 ? 1.0 : 0.0)), smoothstep(hB + PX, hB - PX, yr) * show, 1.0 + u);
            float nb = quarter ? 5.1 : 4.6;
            float jb = floor(xb * nb + 0.5), xj = jb / nb;
            float hj = abs(xj) < 0.97 ? SIL(xj) * (quarter ? 1.25 : 0.66) : 0.0;
            float arc = (xb - xj) * 0.775 * half_ * r, hw = 0.0040 * k;
            float bar = smoothstep(hw + PX, hw - PX, length(vec2(arc, max(yr - max(hj - hw, 0.0), 0.0)))) * step(hw, hj);
            lay(quarter ? ink(1.0) : cream(), bar * show, 3.0 + u);
        }
        // the pair of cream loops (x 0.4 .. 1): pointed at both ends, one inside the other
        float xl = (x - 0.775) / 0.225 + 0.9 * (r - rb) / (0.225 * half_ * r) * 0.22;          // the loops lean a little
        if (abs(xl) < 1.0) {
            float HL = (0.070 + 0.034 * lv + 0.008 * open) * k * live, wl = 0.225 * half_ * r;
            float lw = 0.0030 * k;
            float h1 = HL * (1.0 - xl * xl), s1 = HL * 2.0 * abs(xl) / wl;
            float m = smoothstep(lw + PX, lw - PX, abs(yr - h1) / sqrt(1.0 + s1 * s1));
            float x2 = xl / 0.62;
            if (abs(x2) < 1.0) {
                float h2 = 0.70 * HL * (1.0 - x2 * x2), s2 = 0.70 * HL * 2.0 * abs(x2) / (0.62 * wl);
                m = max(m, smoothstep(lw + PX, lw - PX, abs(yr - h2) / sqrt(1.0 + s2 * s2)));
            }
            lay(cream(), m * show, 5.0 + u);
        }
    }

    // ---- the sunburst: round-ended bars in sixteen fans of nine, one ink to a fan
    {
        const float NBAR = 144.0;
        const float show = 1.0;
        float r0 = 0.553 * k;
        float sc = floor(th / (TAU / NBAR) + 0.5), a = sc * TAU / NBAR;
        float f = min(abs(sc) / (0.5 * NBAR), 1.0);
        float lv = lvl(f);
        float pos = mod(sc + 4.0, 9.0) / 8.0, tri = 1.0 - abs(2.0 * pos - 1.0);          // each fan rises to a point
        float grp = floor((sc + 4.0) / 9.0);
        float L = (0.020 + 0.050 * tri + (0.025 + 0.085 * tri) * lv + 0.022 * open * tri + 0.012 * u_kick * u_big) * k * live;
        float x = r * sin(th - a), y = r * cos(th - a) - r0;
        float hw = 0.0050 * k;
        float ya = clamp(y, hw, max(L - hw, hw));
        float bar = smoothstep(hw + PX, hw - PX, length(vec2(x, y - ya)));
        float gi = mod(grp + 16.0, 4.0);
        vec3 c = gi < 0.5 ? ink(1.0) : (gi < 1.5 ? ink(3.0) : (gi < 2.5 ? cream() : ink(0.0)));
        lay(c, bar * show, 7.0 + grp);
    }

    // ---- the scalloped band round the record: a mustard scallop behind, the red band with a cream line through it,
    // and halftone dots in the hollows between the scallops
    {
        const float NS = 24.0;
        float amp = 0.017 * k * (0.70 + 0.35 * u_bass);
        float sA = abs(sin(0.5 * NS * th + 0.15 * u_flow)), sB = abs(cos(0.5 * NS * th + 0.15 * u_flow));
        float eB = 0.497 * k + amp * 1.25 * sB;                                         // the scallop behind, half a step round
        float eA = 0.474 * k + amp * sA;                                                // the band's own edge
        // the halftone in the hollows: dots on a polar grid, largest deep in the hollow
        float na = 168.0, r0 = 0.478 * k, wdt = 0.058 * k, nr = 6.0;
        vec2 g = vec2(th / TAU * na, (r - r0) / wdt * nr);
        vec2 id = floor(g), fr = g - id - 0.5;
        fr.x *= (TAU * r / na) / (wdt / nr);
        float tq = (id.y + 0.5) / nr;
        float size = 0.46 * (1.0 - 0.85 * tq) * (0.70 + 0.30 * u_high) * step(0.0, id.y) * step(id.y, nr - 1.0);
        float sect = mod(floor(th / (TAU / 8.0) + 0.5) + 8.0, 3.0);                       // the dots change ink round the print
        lay(sect < 0.5 ? ink(1.0) : (sect < 1.5 ? ink(0.0) : ink(3.0)), smoothstep(size + 0.08, size - 0.08, length(fr)), 13.0);
        lay(ink(1.0), smoothstep(PX, -PX, r - eB) * smoothstep(-PX, PX, r - 0.440 * k), 20.0);
        lay(ink(4.0), smoothstep(0.0022 * k + PX, 0.0022 * k - PX, abs(r - eB)), 24.0);
        lay(ink(0.0), smoothstep(PX, -PX, r - eA) * smoothstep(-PX, PX, r - 0.440 * k), 21.0);
        float eC = 0.452 * k + amp * 0.62 * sA;
        lay(cream(), smoothstep(0.0048 * k + PX, 0.0048 * k - PX, abs(r - eC)), 22.0);
        lay(ink(4.0), smoothstep(0.0020 * k + PX, 0.0020 * k - PX, abs(r - eA)), 23.0);
    }

    // ---- the record: black, grooves, eight wedges that carry a waveform each, a cream rim
    {
        float rr = 0.432 * k;
        float rec = smoothstep(PX, -PX, r - rr);
        vec3 vinyl = vec3(0.008, 0.010, 0.013) + paper * 0.30;
        vinyl *= 0.86 + 0.22 * (0.5 + 0.5 * sin(r * 900.0));
        col = mix(col, vinyl, rec);
        float spin = 0.12 * u_time + TAU * u_seed;                         // the record turns, slowly
        float ths = th - spin;
        const float NW = 8.0;
        float w = floor(ths / (TAU / NW) + 0.5), aw = w * TAU / NW;
        float x = (ths - aw) / (0.5 * TAU / NW);                           // -1 .. 1 across the wedge
        float inner = R + 0.030 * k, outer = rr - 0.026 * k;
        float t = (r - inner) / (outer - inner);                           // 0 .. 1 out across the record
        float inw = step(0.0, t) * step(t, 1.0);
        float lv = lvl(abs(fract((w + 2.0) / NW) - 0.5) * 2.0);
        float wm = mod(w + 8.0, 4.0), m;
        if (wm > 0.5) {
            // a waveform as a row of teeth across the wedge: each tooth a barb, its reach a wave along the radius
            float nt = 10.0, j = floor(t * nt), saw = fract(t * nt);
            float wave_ = 0.66 + 0.34 * sin(j * (1.25 + 0.2 * wm) + 0.6 * u_flow + w);
            float reach = (0.62 + 0.30 * lv + 0.10 * open) * (0.30 + 0.70 * sat(t + 0.06)) * wave_ * live + 0.07;
            float barb = reach * (1.0 - 0.86 * saw);                         // wide at its root, a point at its tip
            m = smoothstep(barb + 0.025, barb - 0.025, abs(x)) * smoothstep(0.0, 0.10, saw);
            if (wm > 2.5) m *= 0.45 + 0.55 * screen_(d, 0.36);               // one in three is printed as a tint
        } else {
            // ripples: wavy lines closing round a small eye
            float wv = t * 8.0 - 0.9 * exp(-sqr(x / 0.35)) * (0.5 + 0.6 * lv) * sin(PI * sat(t)) + 0.20 * sin(x * 8.0 + 0.6 * u_flow) * (0.5 + lv);
            m = smoothstep(0.30, 0.14, abs(fract(wv) - 0.5)) * smoothstep(0.92, 0.70, abs(x) / (0.45 + 0.55 * t));
        }
        float wi = mod(w + 8.0, 8.0);
        vec3 c = wi < 0.5 ? ink(3.0) : wi < 1.5 ? cream() : wi < 2.5 ? ink(1.0) : wi < 3.5 ? ink(2.0) : wi < 4.5 ? ink(0.0)
               : wi < 5.5 ? cream() : wi < 6.5 ? ink(1.0) : ink(3.0);
        lay(c, m * inw * rec, 31.0 + w);
        lay(cream(), smoothstep(0.0034 * k + PX, 0.0034 * k - PX, abs(r - rr + 0.008 * k)), 41.0);
        // the label's ring round the cover
        lay(ink(1.0), smoothstep(0.0075 * k + PX, 0.0075 * k - PX, abs(r - R - 0.010 * k)), 42.0);
        lay(ink(4.0), smoothstep(0.0016 * k + PX, 0.0016 * k - PX, abs(r - R - 0.010 * k)), 44.0);
        // the song's clock: a cream notch on the record's edge
        float pa = progress() * TAU;
        pa = pa > PI ? pa - TAU : pa;
        vec2 nv = d - (rr - 0.008 * k) * vec2(sin(pa), cos(pa));
        lay(cream(), smoothstep(0.011 * k + PX, 0.011 * k - PX, length(nv)), 43.0);
        lay(ink(0.0), smoothstep(0.005 * k + PX, 0.005 * k - PX, length(nv)), 45.0);
    }
    return vec4(col, 1.0);
}
