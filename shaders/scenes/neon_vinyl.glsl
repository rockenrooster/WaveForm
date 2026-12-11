/* meta
{"title": "Neon Vinyl", "family": "spectrum", "roles": ["pick"], "energy": 2, "mood": [0.55, 0.45], "demo_palette": "vapor",
 "disc": [0.0, 0.0, 0.18], "rings": ["none"], "hit_soft": 0.5,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.35, "rim": 0.0},
 "post": {"bloom": 0.80, "threshold": 0.85, "vignette": 0.70}}
*/
// neon_vinyl -- the owner's mockup 8 (2026-12-10): a record with a neon spectrum. The cover is the record's label;
// the record turns slowly, its grooves catching the cover's own colours in two soft wedges of light. Round it a dark
// band carries the song's clock: an arc of neon that grows round it once a song, small ticks inside it and a dotted
// circle outside. Then the spectrum as fine neon bars standing on the band: short all round, rising to fourteen
// peaks, tallest beside the top and the bottom and at the sides (bass at the top, mirrored down both sides), a
// sweep of colour round the circle. Curves of dotted light drift over the bars like a second, slower trace of the
// sound, and a faint dial of thin rings, ticks and cross-hairs frames it all, two far arcs glowing at the sides.
// Colour: the cover's own, turned round the hue circle as the sweep goes round.

#define PX (2.0 / u_res.y)
float sqr(float x){ return x * x; }   // pow(x, 2.0) is undefined for x < 0 on some GPUs

const float NC = 25.0;
float ctl(float j){
    j = abs(j);
    j = j > NC - 1.0 ? 2.0 * (NC - 1.0) - j : j;
    return specSoft(0.08 + 0.66 * j / (NC - 1.0), 0.0, 1.4);
}
float lvl(float f){
    float u = f * (NC - 1.0), i = floor(u), t = u - i, t2 = t * t, t3 = t2 * t;
    float s = ((1.0 - 3.0 * t + 3.0 * t2 - t3) * ctl(i - 1.0) + (3.0 * t3 - 6.0 * t2 + 4.0) * ctl(i)
             + (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) * ctl(i + 1.0) + t3 * ctl(i + 2.0)) / 6.0;
    return pow(sat((s - 0.18) / 0.82), 1.3);
}

vec3 hueRot(vec3 c, float a){
    const vec3 k = vec3(0.57735);
    float ca = cos(a), sa = sin(a);
    return c * ca + cross(k, c) * sa + k * dot(k, c) * (1.0 - ca);
}
vec3 even(vec3 c){ return c * (0.5 / max(mix(luma(c), 0.45 * max(c.r, max(c.g, c.b)), 0.6), 0.04)); }   // as bright to the eye, blue or gold
// The sweep of neon round the circle at t (cyclic): the cover's three colours in turn, each turned round the hue
// circle (a blue cover gives the mockup's cyan, violet and rose; a warm one turns toward rose, hardly toward green).
vec3 sweep(float t){
    float u = fract(t) * 3.0;
    int i = int(u);
    vec3 a = i == 0 ? C_MID : (i == 1 ? C_HI : C_LOW), b = i == 0 ? C_HI : (i == 1 ? C_LOW : C_MID);
    vec3 c = mix(even(a), even(b), smoothstep(0.0, 1.0, u - float(i)));
    float warm = sat(1.5 * (c.r - c.b) / max(c.r + c.g + c.b, 1e-3));
    c = max(hueRot(c, 1.10 * (sin(TAU * t + 2.2) * (1.0 - 0.62 * warm) - 0.22 * warm) + 0.20 * (1.0 - warm)), 0.0);
    c = max(mix(vec3(luma(c)), c, 1.15), 0.0);
    return even(c) * 2.0;
}

const float RV = 0.315;           // the record's edge
const float RB = 0.428;           // the bars' foot: the dark band lies between
const float RA = 0.372;           // the clock's arc

// How tall the peak at the k-th sixteenth of the circle stands: none at the top or the bottom, the tallest either side
// of them, lower ones between.
float peak(float k){
    k = abs(k);
    return k < 0.5 || k > 7.5 ? 0.22 : (mod(k, 2.0) > 0.5 ? (k < 1.5 || k > 6.5 ? 1.0 : 0.88) : (abs(k - 4.0) < 0.5 ? 0.82 : 0.42));
}

vec4 scene(vec2 p, vec2 uv){
    vec2 d = p - u_disc.xy;
    float r = length(d), R = u_disc.z;
    float th = atan(d.x, d.y);                                            // 0 at the top, clockwise
    float open = sat(0.20 + 0.80 * u_energy + 0.30 * u_drop);
    float tc = th / TAU + 0.62 + u_seed;                                  // where on the sweep this angle is
    vec3 line = mix(sweep(tc), vec3(1.0), 0.35);                          // the dial's own pale ink

    // ---- the stage: dark, one lamp's colour to the left and the other's to the right, a glow behind the record
    vec3 col = C_BG * 0.28 + vec3(0.005, 0.008, 0.014);
    col += cover_stage(p, 0.013, 1.7, R * 1.1, 1.05);                  // the cover behind it all, soft and dim, as the Defaults show it
    col += mix(sweep(0.37 + u_seed), sweep(0.87 + u_seed), smoothstep(-1.2, 1.2, p.x)) * (0.0045 + 0.002 * u_energy);
    col += sweep(tc) * exp(-r * r / 0.36) * (0.012 + 0.010 * u_energy + 0.022 * u_drop);
    col += stars(p + 0.002 * u_flow, 20.0) * 0.06;

    // ---- the dial: thin rings, ticks and cross-hairs, faint; two far arcs that glow at the sides
    {
        col += line * (smoothstep(0.0026, 0.0, abs(r - 0.570)) * 0.050 + smoothstep(0.0026, 0.0, abs(r - 0.690)) * 0.060
             + smoothstep(0.0026, 0.0, abs(r - 0.770)) * 0.095);
        float nt = 144.0, tk = floor(th / (TAU / nt) + 0.5), at = tk * TAU / nt;
        float x = r * sin(th - at), y = r * cos(th - at);
        float major = mod(tk, 6.0) < 0.5 ? 1.0 : 0.0;
        float len = 0.011 + 0.016 * major;
        float tick = smoothstep(0.0012 + PX, 0.0012, abs(x)) * step(0.770, y) * step(y, 0.770 + len);
        col += line * tick * (0.13 + 0.14 * major);
        // cross-hairs: up, across and the two diagonals, between the bars and the tick ring
        float a8 = floor(th / (TAU / 8.0) + 0.5) * TAU / 8.0;
        float hx = r * sin(th - a8);
        col += line * smoothstep(0.0013 + PX, 0.0013, abs(hx)) * smoothstep(RB + 0.02, RB + 0.10, r) * smoothstep(0.80, 0.76, r) * 0.045;
        for (int i = 0; i < 2; i++){
            float ro = 0.985 + 0.105 * float(i);
            float side = pow(abs(sin(th)), 12.0);                                              // they glow only at the sides
            float lit = side * (0.30 + 0.30 * open + 0.30 * u_drop) * (0.8 + 0.2 * sin(0.3 * u_time + 2.0 * float(i)));
            col += sweep(tc) * (smoothstep(0.0026, 0.0, abs(r - ro)) * (0.030 + 0.42 * lit) + exp(-abs(r - ro) / 0.018) * 0.07 * lit);
        }
    }

    // ---- curves of dotted light drifting over the bars: a second, slower trace of the sound
    for (int i = 0; i < 3; i++){
        float fi = float(i);
        float c0 = TAU * (fi / 3.0 + 0.04) + 0.035 * u_flow * (i == 1 ? -1.0 : 1.0) + TAU * u_seed;
        float da = atan(sin(th - c0), cos(th - c0));
        float span = smoothstep(0.70, 0.25, abs(da));
        if (span <= 0.0) continue;
        float amp = (0.040 + 0.055 * specSoft(0.18 + 0.2 * fi, 0.0, 4.0) + 0.025 * open) * (1.0 - 0.25 * u_build);
        float hump = exp(-sqr(da / 0.13)) + 0.40 * exp(-sqr((da - 0.30) / 0.08)) + 0.28 * exp(-sqr((da + 0.27) / 0.07));
        float rw = RB + 0.085 + 0.030 * fi + amp * hump * 2.0;
        float dl = r - rw;
        vec3 c = sweep(tc + 0.08);
        col += c * (exp(-dl * dl / 0.0000026) * 0.42 + exp(-abs(dl) / 0.008) * 0.05) * span * (0.30 + 0.35 * open);
        // the dots under the curve: its filling, thinning toward the bars
        vec2 g = vec2(th * 190.0, r * 330.0);
        vec3 h = hash23(floor(g) + 7.0 * fi + floor(u_seed * 71.0));
        float under = step(dl, 0.0) * smoothstep(rw - 0.09, rw, r);
        col += c * step(0.62, h.z) * exp(-dot(fract(g) - 0.2 - 0.6 * h.xy, fract(g) - 0.2 - 0.6 * h.xy) * 34.0) * under * under * span * (0.22 + 0.30 * open);
    }

    // ---- the spectrum: fine neon bars
    {
        const float N = 224.0;
        float sc = floor(th / (TAU / N) + 0.5);
        for (int j = -1; j <= 1; j++){
            float s = sc + float(j), a = s * TAU / N;
            float f = min(abs(s) / (0.5 * N), 1.0);
            float sb = a / (TAU / 16.0), bk = floor(sb + 0.5), xb = abs(sb - bk) * 2.0;     // 0 on a peak .. 1 half way to the next
            float star = peak(bk) * pow(sat(1.0 - xb), 1.7);
            float lv = lvl(f);
            float L = (0.018 + 0.105 * star + 0.022 * open) + (0.035 + 0.200 * star) * lv + 0.030 * star * u_kick * u_big;
            L *= (0.78 + 0.22 * hash11(s * 3.3 + floor(u_seed * 50.0))) * (1.0 - 0.25 * u_build) * (1.0 + 0.08 * u_drop);
            float x = r * sin(th - a), y = r * cos(th - a) - RB;
            float t = y / max(L, 1e-3);
            if (t < 0.0 || t > 1.0) continue;
            float hw = 0.0026;
            float body = smoothstep(hw + PX, hw - 0.5 * PX, abs(x)) * smoothstep(0.0, 0.004, y);
            vec3 c = sweep(a / TAU + 0.62 + u_seed);
            col += c * (body * (0.50 + 0.65 * lv + 0.50 * u_drop) * (1.0 - 0.30 * t) + exp(-x * x / 0.00004) * 0.05 * (1.0 - t));
            col += mix(c, vec3(1.0), 0.55) * exp(-sqr((t - 1.0) * L / 0.004)) * body * 0.45;   // a hot tip
        }
    }

    // ---- the dark band round the record: the song's clock as an arc of neon, ticks inside it, a dotted circle outside
    {
        float band = smoothstep(RV, RV + 0.004, r) * smoothstep(RB, RB - 0.004, r);
        col = mix(col, vec3(0.006, 0.008, 0.013) + C_BG * 0.16, band * 0.90);
        col += line * (smoothstep(0.0028, 0.0, abs(r - RB + 0.002)) * 0.30 + smoothstep(0.0024, 0.0, abs(r - RV - 0.004)) * 0.22);
        float t01 = fract(th / TAU + 1.0);                                   // 0 at the top, clockwise
        float done = smoothstep(0.0015, -0.0015, t01 - progress());
        float da = abs(r - RA);
        col += sweep(tc) * (smoothstep(0.0058, 0.0030, da) * 1.9 + exp(-da / 0.012) * 0.22) * done;
        col += line * smoothstep(0.0022, 0.0, da) * 0.14 * (1.0 - done);
        float nd = 180.0, cd = floor(th / TAU * nd + 0.5);
        vec2 dv = vec2(r * sin(th - cd * TAU / nd), r * cos(th - cd * TAU / nd) - (RB - 0.022));
        col += line * smoothstep(0.0020, 0.0008, length(dv)) * 0.30;
        float a12 = floor(th / (TAU / 12.0) + 0.5) * TAU / 12.0;
        float tx = r * sin(th - a12), ty = r * cos(th - a12);
        col += line * smoothstep(0.0014 + PX, 0.0014, abs(tx)) * step(RV + 0.014, ty) * step(ty, RV + 0.032) * 0.32;
    }

    // ---- the record: black, fine grooves, the cover's colours caught in two soft wedges of light that turn with it
    {
        float rec = smoothstep(RV + PX, RV - PX, r) * step(R, r);
        float spin = 0.20 * u_time + TAU * u_seed;
        float grooves = 0.55 + 0.30 * sin(r * 1500.0) + 0.15 * sin(r * 430.0 + 1.0);
        grooves *= 1.0 - 0.55 * smoothstep(0.0022, 0.0008, abs(fract(r * 19.0 + 0.3) - 0.5) / 19.0);     // the gaps between tracks
        float wedge = pow(abs(cos(th - spin)), 3.0);
        vec2 q = rot(-spin) * d / RV;                                        // the cover, spread over the record and blurred to its colours
        vec3 shine = mix(sweep(tc), art_cap(art_soft(0.5 + 0.42 * vec2(q.x, -q.y), 4.2) * art_gain(0.16), 0.9) * 2.2, 0.75 * u_has_art);
        float land = smoothstep(R, R + 0.012, r) * smoothstep(R + 0.040, R + 0.028, r);     // the smooth run-out round the label
        vec3 vinyl = vec3(0.010, 0.011, 0.016) * (0.7 + 0.5 * grooves) * (1.0 - 0.6 * land)
                   + shine * wedge * (0.120 + 0.210 * grooves) * (1.0 - 0.7 * land) * (0.8 + 0.4 * u_mid + 0.4 * u_drop)
                   + vec3(1.0) * pow(abs(cos(th - spin)), 60.0) * 0.035 * (1.0 - land);
        col = mix(col, vinyl, rec);
        col += line * smoothstep(0.0030, 0.0, abs(r - RV)) * 0.50;           // its edge
        col += mix(sweep(tc), vec3(1.0), 0.5) * smoothstep(0.003, 0.0, abs(r - R - 0.002)) * (0.75 + 0.6 * u_kick * u_big);   // the label's edge
    }
    return vec4(col, 1.0);
}
