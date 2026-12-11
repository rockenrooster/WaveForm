/* meta
{"title": "Wave Flower", "family": "spectrum", "roles": ["pick"], "energy": 2, "mood": [0.55, 0.50], "demo_palette": "vapor",
 "disc": [0.0, 0.0, 0.25], "rings": ["none"], "hit_soft": 0.5,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.40, "rim": 0.0},
 "post": {"bloom": 0.85, "threshold": 0.80, "vignette": 0.70}}
*/
// waveflower -- the owner's mockup 6 (2026-12-10): a flower of fine lines. Two ribbons circle the cover, each a sheet
// of some twenty separate threads rippling into lobes (fourteen outside, twelve inside, turned the other way). The
// threads of a ribbon do not run side by side: the inner ones swing further than the outer ones and a little out
// of step, so on every crest they run together into one hot line and in every trough they fan out, and the ribbon
// reads as a sheet that twists. Each lobe swells with its band of the spectrum (bass at the top, mirrored down
// both sides), the outer threads a moment after the inner, so a beat runs outward through the sheet. Beyond each
// ribbon the same ripple goes on as rows of glitter; glitter rides the threads, and a swirl of it turns round the
// cover. Colour: the cover's own, turned round the hue circle from thread to thread and round the flower.
// The song's clock: a bright bead riding the outermost thread once round.

#define PX (2.0 / u_res.y)
float sqr(float x){ return x * x; }   // pow(x, 2.0) is undefined for x < 0 on some GPUs

const float NC = 25.0;
float ctl(float j, float a){
    j = abs(j);
    j = j > NC - 1.0 ? 2.0 * (NC - 1.0) - j : j;
    return specSoft(0.08 + 0.66 * j / (NC - 1.0), a, 1.6);
}
float lvl(float f, float age){
    float a = age / 4.27, u = f * (NC - 1.0), i = floor(u), t = u - i, t2 = t * t, t3 = t2 * t;
    float s = ((1.0 - 3.0 * t + 3.0 * t2 - t3) * ctl(i - 1.0, a) + (3.0 * t3 - 6.0 * t2 + 4.0) * ctl(i, a)
             + (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) * ctl(i + 1.0, a) + t3 * ctl(i + 2.0, a)) / 6.0;
    return pow(sat((s - 0.18) / 0.82), 1.3);
}

vec3 hueRot(vec3 c, float a){
    const vec3 k = vec3(0.57735);
    float ca = cos(a), sa = sin(a);
    return c * ca + cross(k, c) * sa + k * dot(k, c) * (1.0 - ca);
}
vec3 even(vec3 c){ return c * (0.5 / max(mix(luma(c), 0.45 * max(c.r, max(c.g, c.b)), 0.6), 0.04)); }   // as bright to the eye, blue or gold
// Neon at t (cyclic): the cover's three colours in turn, each turned round the hue circle (a blue cover gives the
// mockup's cyan, violet and pink; a warm one turns toward rose, never toward green), kept strong.
vec3 neon(float t){
    float u = fract(t) * 3.0;
    int i = int(u);
    vec3 a = i == 0 ? C_LOW : (i == 1 ? C_MID : C_HI), b = i == 0 ? C_MID : (i == 1 ? C_HI : C_LOW);
    vec3 c = mix(even(a), even(b), smoothstep(0.0, 1.0, u - float(i)));
    float warm = sat(1.5 * (c.r - c.b) / max(c.r + c.g + c.b, 1e-3));
    c = max(hueRot(c, 1.10 * (sin(TAU * t + 0.9) * (1.0 - 0.62 * warm) - 0.22 * warm) + 0.25 * (1.0 - warm)), 0.0);
    c = max(mix(vec3(luma(c)), c, 1.25), 0.0);
    return even(c) * 2.0;
}

// Where thread tj (0 the innermost .. 1 the outermost; beyond 1 or below 0 the rows of glitter that carry the ripple
// on) of a ribbon runs at angle th. A: the ribbon's swing here; k: how much further the inner threads swing; tw: how
// far out of step the outer ones are. Returns its radius; dr gets its slope.
float thread(float th, float tj, float base, float W, float A, float k, float n, float ph, float tw, out float dr){
    // no two lobes alike: the swing, the lean and the twist all drift slowly round the flower
    A *= 1.0 + 0.24 * sin(3.0 * th + 0.37 * ph + 1.3) + 0.13 * sin(5.0 * th - 0.21 * ph);
    k *= 1.0 + 0.28 * sin(4.0 * th + 2.0 - 0.3 * ph);
    tw *= 1.0 + 0.45 * sin(2.0 * th + 0.8 + 0.5 * ph);
    float Aj = A * (1.0 + k * (0.5 - tj));
    float a = n * th + ph + tw * (tj - 0.5);
    dr = Aj * n * cos(a);
    return base + W * (tj - 0.5) + Aj * sin(a);
}

// One ribbon: M threads, all of them (they cross), and G rows of glitter beyond its outer (side > 0) or inner edge.
vec3 ribbon(float r, float th, float base, float W, float A0, float Ag, float k, float n, float ph, float tw, float hue,
            float side, float open, float lv0, float lvM){
    const int M = 21, G = 4;
    vec3 acc = vec3(0.0);
    float live = (0.78 + 0.22 * open) * (1.0 - 0.25 * u_build) * (1.0 + 0.08 * u_drop);
    for (int j = 0; j < M + G; j++){
        float fj = float(j), tj = fj / float(M - 1);
        bool ghost = j >= M;
        if (ghost) tj = side > 0.0 ? 1.0 + 0.17 * float(j - M + 1) : -0.17 * float(j - M + 1);
        float lv = mix(lv0, lvM, sat(tj));
        float dr, rho = thread(th, tj, base, W, (A0 + Ag * lv) * live, k, n, ph, tw, dr);
        float dist = abs(r - rho) / sqrt(1.0 + dr * dr / max(r * r, 0.0025));
        vec3 c = neon(th / TAU * 3.0 + hue + 0.22 * tj);
        float g = th * 96.0 + 37.0 * fj;
        vec2 h = hash22(vec2(floor(g), fj + 31.0 * floor(hue * 100.0)));
        float steep = 1.0 + dr * dr / max(r * r, 0.0025);                 // a grain stays round where its thread runs steeply
        float at = exp(-sqr(fract(g) - 0.2 - 0.6 * h.x) * 36.0 * steep) * exp(-dist * dist / 0.0000034);
        if (ghost) {
            float fade = 1.0 - float(j - M) / float(G + 1);
            acc += c * step(0.45, h.y) * at * (0.35 + 1.1 * h.x * h.x) * fade * (0.45 + 0.5 * open + 0.6 * u_high);
        } else {
            float line = exp(-dist * dist / 0.0000013);
            acc += c * (line * (0.17 + 0.17 * lv + 0.12 * u_drop) + step(0.80, h.y) * at * (0.9 + 1.2 * h.x) * (0.5 + 0.8 * u_high));
        }
    }
    return acc;
}

vec4 scene(vec2 p, vec2 uv){
    vec2 d = p - u_disc.xy;
    float r = length(d), R = u_disc.z;
    float th = atan(d.x, d.y);                                            // 0 at the top, clockwise
    float open = sat(0.20 + 0.80 * u_energy + 0.30 * u_drop);
    float f = min(abs(th) / PI, 1.0);

    // ---- the stage
    vec3 col = C_BG * 0.25 + vec3(0.005, 0.005, 0.014);
    col += cover_stage(p, 0.013, 1.7, R * 1.1, 0.95);                  // the cover behind it all, soft and dim, as the Defaults show it
    col += neon(0.15 + u_seed) * exp(-r * r / 0.55) * (0.010 + 0.008 * u_energy + 0.016 * u_drop);
    col += stars(p + 0.002 * u_flow, 18.0) * 0.08;

    // ---- faint rings behind, like the lines a still surface keeps
    col += neon(0.4 + u_seed) * smoothstep(0.30, 0.0, abs(fract(r * 46.0) - 0.5) * 2.0) * smoothstep(0.40, 0.55, r)
         * smoothstep(1.00, 0.78, r) * (0.010 + 0.008 * open);

    // ---- the two ribbons
    float lv0 = lvl(f, 0.0), lvM = lvl(f, 0.16);
    float sp = TAU * u_seed;
    float A1 = 0.056, G1 = 0.050, A2 = 0.034, G2 = 0.032;
    float n1 = 12.0 + 2.0 * floor(u_seed * 2.99);                        // lobes: fourteen as in the mockup, twelve or sixteen for some songs
    if (r > 0.40) col += ribbon(r, th, 0.665, 0.112, A1, G1, 1.55, n1, 0.05 * u_flow + sp, 0.95, 0.00 + u_seed, 1.0, open, lv0, lvM);
    if (r < 0.66) col += ribbon(r, th, 0.455, 0.082, A2, G2, 1.50, n1 - 2.0, 2.0 - 0.06 * u_flow + sp, -0.85, 0.38 + u_seed, -1.0, open, lv0, lvM) * 0.9;

    // ---- glitter drifting round the threads and a swirl of it round the cover
    {
        vec2 g = vec2(th / TAU * 300.0, log(max(r, 0.01)) * 47.7 - 0.30 * u_flow);   // square cells in log-polar
        vec2 id = floor(g);
        vec3 h = hash23(id + floor(u_seed * 211.0));
        vec2 dv = g - id - 0.5 - 0.35 * (h.xy - 0.5);
        float mote = step(0.86, h.z) * exp(-dot(dv, dv) * 90.0) * smoothstep(0.30, 0.42, r) * smoothstep(1.02, 0.82, r);
        col += neon(th / TAU + h.x * 0.3 + u_seed) * mote * (0.30 + 0.8 * h.y) * (0.4 + 0.6 * u_high + 0.3 * u_drop);
        float spi = th + 3.6 * log(max(r / R, 0.05)) - 0.08 * u_flow;
        float arms = pow(0.5 + 0.5 * cos(3.0 * spi), 3.0);
        vec2 sg = vec2(spi * 46.0, r * 320.0);
        vec3 sh = hash23(floor(sg));
        float grain = step(0.66, sh.z) * exp(-dot(fract(sg) - sh.xy, fract(sg) - sh.xy) * 34.0);
        col += neon(0.6 + 0.4 * sh.x + th / TAU + u_seed) * (arms * 0.10 + grain * (0.35 + 1.1 * arms)) * smoothstep(R, R * 1.05, r)
             * smoothstep(0.385, R * 1.12, r) * (0.6 + 0.5 * u_mid + 0.3 * u_drop);
    }

    // ---- the cover's rim, and the song's clock on the outermost thread
    col += neon(th / TAU + 0.5 + u_seed) * (smoothstep(0.004, 0.0, abs(r - R - 0.002)) * (1.0 + 0.8 * u_kick * u_big)
         + exp(-max(r - R, 0.0) / 0.02) * 0.08 * step(R, r));
    float pa = progress() * TAU;
    pa = pa > PI ? pa - TAU : pa;
    float fp = min(abs(pa) / PI, 1.0), drc;
    float live = (0.78 + 0.22 * open) * (1.0 - 0.25 * u_build) * (1.0 + 0.08 * u_drop);
    float rc = thread(pa, 1.0, 0.665, 0.112, (A1 + G1 * lvl(fp, 0.16)) * live, 1.55, n1, 0.05 * u_flow + sp, 0.95, drc);
    vec2 cv = d - rc * vec2(sin(pa), cos(pa));
    col += mix(C_HOT, vec3(1.0), 0.5) * (exp(-dot(cv, cv) / 0.000025) * 2.4 + exp(-length(cv) / 0.014) * 0.25);
    return vec4(col, 1.0);
}
