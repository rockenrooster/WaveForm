/* meta
{"title": "Holo Sphere", "family": "spectrum", "roles": ["test"], "energy": 2, "mood": [0.55, 0.50], "demo_palette": "aurora",
 "disc": [0.0, 0.0, 0.26], "rings": ["none"], "hit_soft": 0.5,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.40, "rim": 0.0},
 "post": {"bloom": 0.85, "threshold": 0.80, "vignette": 0.70}}
*/
// holosphere -- the owner's mockup 7 (2026-12-10): a globe of light. The cover is the core, a shell of dots round
// it. Round that a wireframe globe turns slowly, seen almost straight on, its near lines bright and its far ones
// faint, its edge a glowing line. The spectrum stands up in bursts of fine separate needles along three circles:
// round the core, half way out (a low ring of them, all the way round), and round the globe's edge, where they are
// longest; each burst as tall as its band (bass at the top, mirrored down both sides). Three thin rings lie flat
// round the globe's waist, passing behind it and in front; two wide orbits of dust tilt round it, and motes drift.
// Colour: the cover's own, turned round the hue circle from burst to burst. The song's clock: a bright point
// travelling once round the globe's edge.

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
// Neon at t (cyclic): the cover's three colours in turn, each turned round the hue circle (a blue cover gives the
// mockup's cyan, violet and pink; a warm one turns toward rose, hardly toward green), kept strong.
vec3 hue(float t){
    float u = fract(t) * 3.0;
    int i = int(u);
    vec3 a = i == 0 ? C_LOW : (i == 1 ? C_MID : C_HI), b = i == 0 ? C_MID : (i == 1 ? C_HI : C_LOW);
    vec3 c = mix(even(a), even(b), smoothstep(0.0, 1.0, u - float(i)));
    float warm = sat(1.5 * (c.r - c.b) / max(c.r + c.g + c.b, 1e-3));
    c = max(hueRot(c, 1.10 * (sin(TAU * t + 0.9) * (1.0 - 0.62 * warm) - 0.22 * warm) + 0.25 * (1.0 - warm)), 0.0);
    c = max(mix(vec3(luma(c)), c, 1.2), 0.0);
    return even(c) * 2.0;
}

// A grid line of period `per` in v, about a pixel and a half wide whatever the scale.
float gridline(float v, float per){
    float a = abs(fract(v / per + 0.5) - 0.5) * per;
    float w = max(fwidth(v), 1e-5);
    return smoothstep(1.3 * w, 0.25 * w, a);
}

// Bursts of fine needles standing out from a circle of radius rr: NB bursts, NS needles in all, each needle its own
// length. floor_: how tall the needles between the bursts stay (a ring of them all the way round, or none).
vec3 bursts(float r, float th, float rr, float NB, float NS, float tall, float floor_, float open, float ph, float hw0){
    vec3 acc = vec3(0.0);
    float sc = floor(th / (TAU / NS) + 0.5);
    for (int j = -1; j <= 1; j++){
        float s = sc + float(j), a = s * TAU / NS;
        float sb = a * NB / TAU + ph, bi = floor(sb + 0.5), xb = abs(sb - bi) * 2.0;     // 0 on a burst .. 1 half way to the next
        float f = min(abs(a) / PI, 1.0);
        float lv = lvl(f);
        vec2 h = hash22(vec2(s, rr * 100.0 + floor(u_seed * 50.0)));
        float env = pow(sat(1.0 - xb / 0.62), 1.5) * (0.55 + 0.45 * hash11(bi * 7.7 + rr * 31.0));
        float L = (tall * env * (0.30 + 0.38 * open + 0.75 * lv) + floor_ * (0.4 + 0.9 * lv) + 0.02 * env * u_kick * u_big)
                * (0.35 + 0.65 * h.x) * (1.0 - 0.25 * u_build) * (1.0 + 0.08 * u_drop) + 0.004;
        float x = r * sin(th - a), y = r * cos(th - a) - rr;
        float t = y / max(L, 1e-3);
        if (t < 0.0 || t > 1.0) continue;
        float hw = hw0 * (1.0 - 0.75 * t) + 0.0003;
        float body = smoothstep(hw + PX, hw - 0.5 * PX, abs(x));
        vec3 c = hue(bi / NB * 1.7 + 0.31 * rr + 0.10 * t + u_seed);
        acc += c * (body * (0.55 + 0.9 * lv + 0.5 * u_drop) * (1.0 - 0.55 * t) + exp(-x * x / 0.00002) * (1.0 - t) * 0.07 * env);
    }
    return acc;
}

vec4 scene(vec2 p, vec2 uv){
    vec2 d = p - u_disc.xy;
    float r = length(d), R = u_disc.z;
    float th = atan(d.x, d.y);                                            // 0 at the top, clockwise
    float open = sat(0.20 + 0.80 * u_energy + 0.30 * u_drop);
    float G = 0.635;                                                     // the globe's radius

    // ---- the stage: deep night, a glow where the globe is, a few faint stars
    vec3 col = C_BG * 0.22 + vec3(0.004, 0.006, 0.014);
    col += cover_stage(p, 0.013, 1.7, R * 1.1, 1.00);                  // the cover behind it all, soft and dim, as the Defaults show it
    col += hue(0.2 + u_seed) * exp(-r * r / 0.50) * (0.012 + 0.010 * u_energy + 0.018 * u_drop);
    col += stars(p + 0.002 * u_flow, 16.0) * 0.07;

    // ---- two wide orbits of dust, tilted either way
    for (int i = 0; i < 2; i++){
        float fi = float(i);
        float psi = (fi < 0.5 ? 0.62 : -0.50) + 0.015 * u_flow * (fi < 0.5 ? 1.0 : -1.0);
        vec2 q = rot(psi) * d / vec2(0.98, 0.70 + 0.06 * fi);
        float e = length(q), sd = (e - 1.0) * 0.72, ph = atan(q.y, q.x);
        vec2 g = vec2(ph * 150.0, sd * 240.0 + 0.5);
        vec3 h = hash23(floor(g) + 19.0 * fi + floor(u_seed * 133.0));
        float grain = step(0.50, h.z) * exp(-dot(fract(g) - 0.2 - 0.6 * h.xy, fract(g) - 0.2 - 0.6 * h.xy) * 26.0) * exp(-sd * sd / 0.00012);
        float along = 0.35 + 0.65 * sqr(0.5 + 0.5 * sin(ph + 2.0 * fi + 0.05 * u_flow));
        col += hue(ph / TAU + 0.4 * fi + u_seed) * grain * along * (0.25 + 0.6 * h.x) * (0.5 + 0.5 * open);
    }

    // ---- three thin rings lying flat round the globe's waist: the far half passes behind it
    for (int i = 0; i < 3; i++){
        float fi = float(i);
        float rx = 0.800 + 0.115 * fi, ry = rx * 0.105;
        vec2 q = d / vec2(rx, ry);
        float e = length(q);
        float dist = abs(e - 1.0) / max(length(q / vec2(rx, ry)) / max(e, 1e-4), 1e-3);
        float ph = atan(q.y, q.x);
        float behind = q.y > 0.0 ? smoothstep(G * 0.985, G * 1.02, r) : 1.0;
        float fade = (1.0 - 0.28 * fi) * (0.45 + 0.55 * abs(cos(ph)));                  // brightest where it is seen edge on
        vec2 g = vec2(ph * 140.0 + 0.5 * u_flow * (i == 1 ? -1.0 : 1.0), 0.0);
        vec2 h = hash22(vec2(floor(g.x), fi + 5.0));
        float grain = step(0.60, h.y) * exp(-sqr(fract(g.x) - h.x) * 60.0);
        col += hue(ph / TAU * 0.5 + 0.3 * fi + 0.55 + u_seed) * (exp(-dist * dist / 0.0000020) * (0.42 + 0.5 * grain) + exp(-dist / 0.010) * 0.05)
             * behind * fade * (0.55 + 0.45 * open + 0.3 * u_drop);
    }

    // ---- the globe: a wireframe sphere, tipped a little toward us, turning slowly
    if (r < G) {
        float z = sqrt(max(G * G - r * r, 0.0));
        float tilt = 0.07, spin = 0.05 * u_flow + TAU * u_seed;
        for (int side = 0; side < 2; side++){
            vec3 P = vec3(d.x, d.y, side == 0 ? z : -z) / G;
            P = vec3(P.x, P.y * cos(tilt) - P.z * sin(tilt), P.y * sin(tilt) + P.z * cos(tilt));
            float lon = atan(P.x, P.z) + spin, lat = asin(clamp(P.y, -1.0, 1.0));
            float lines = max(gridline(lon, PI / 18.0) * smoothstep(1.50, 1.30, abs(lat)), gridline(lat, PI / 18.0));
            float near_ = side == 0 ? 1.0 : 0.16;
            vec3 c = hue(th / TAU + 0.15 + 0.25 * P.y + u_seed);
            col += c * lines * near_ * (0.17 + 0.15 * open + 0.10 * u_mid + 0.22 * u_drop) * smoothstep(1.0, 0.93, r / G);
        }
        // the globe's own faint light, gathering at its rim
        col += hue(th / TAU + 0.2 + u_seed) * pow(r / G, 7.0) * (0.09 + 0.05 * u_drop);
    }
    col += hue(th / TAU + 0.2 + u_seed) * (smoothstep(0.0040, 0.0, abs(r - G)) * 0.95 + exp(-abs(r - G) / 0.014) * 0.10) * (0.8 + 0.3 * u_bass + 0.2 * u_drop);

    // ---- the spectrum: bursts round the core, a low ring of needles half way out, and the long bursts round the globe's edge
    col += bursts(r, th, R * 1.115, 10.0, 240.0, 0.135, 0.000, open, 0.0, 0.0017);
    col += bursts(r, th, 0.455, 12.0, 360.0, 0.085, 0.022, open, 0.5, 0.0015);
    col += bursts(r, th, G + 0.002, 12.0 + 2.0 * floor(u_seed * 2.99), 432.0, 0.300, 0.006, open, 0.0, 0.0017);   // twelve, fourteen or sixteen: a song's own

    // ---- the shell of dots round the core, and its edge
    {
        float na = 132.0, rows = 3.0, r0 = R * 1.012, r1 = R * 1.105;
        vec2 g = vec2(th / TAU * na, (r - r0) / (r1 - r0) * rows);
        vec2 id = floor(g), fr = g - id - 0.5;
        fr.x *= (TAU * r / na) / ((r1 - r0) / rows);
        float inrow = step(0.0, id.y) * step(id.y, rows - 1.0);
        float dotm = smoothstep(0.34, 0.14, length(fr)) * inrow * (0.6 + 0.4 * sin(u_time * 2.0 + id.x * 0.7 + id.y));
        col += hue(id.x / na + 0.4 + u_seed) * dotm * (0.45 + 0.6 * u_high);
        col += hue(th / TAU + 0.6 + u_seed) * (smoothstep(0.0035, 0.0, abs(r - R * 1.115)) * 0.9 + exp(-abs(r - R * 1.115) / 0.012) * 0.10);
    }

    // ---- motes drifting round it all
    {
        vec2 g = vec2(th / TAU * 220.0, log(max(r, 0.01)) * 35.0 - 0.25 * u_flow);
        vec2 id = floor(g);
        vec3 h = hash23(id + floor(u_seed * 177.0));
        vec2 dv = g - id - 0.5 - 0.35 * (h.xy - 0.5);
        col += hue(h.x + u_seed) * step(0.93, h.z) * exp(-dot(dv, dv) * 110.0) * (0.25 + 0.7 * h.y) * smoothstep(0.30, 0.45, r) * smoothstep(1.05, 0.80, r) * (0.5 + 0.5 * u_high);
    }

    // ---- the cover's rim and the song's clock: a point travelling round the globe's edge
    col += hue(th / TAU + 0.5 + u_seed) * smoothstep(0.004, 0.0, abs(r - R - 0.002)) * (0.9 + 0.8 * u_kick * u_big);
    float pa = progress() * TAU;
    pa = pa > PI ? pa - TAU : pa;
    vec2 cv = d - G * vec2(sin(pa), cos(pa));
    col += mix(C_HOT, vec3(1.0), 0.5) * (exp(-dot(cv, cv) / 0.00003) * 2.4 + exp(-length(cv) / 0.014) * 0.25);
    return vec4(col, 1.0);
}
