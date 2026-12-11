/* meta
{"title": "Galaxy Bloom", "family": "spectrum", "roles": ["pick"], "energy": 2, "mood": [0.45, 0.55], "demo_palette": "vapor",
 "disc": [0.0, 0.0, 0.30], "rings": ["none"], "hit_soft": 0.5,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.40, "rim": 0.0},
 "post": {"bloom": 0.85, "threshold": 0.80, "vignette": 0.70}}
*/
// galaxy_bloom -- the owner's mockup 2 (2026-12-10): a waveform wrapped round a galaxy. The cover sits where the
// galaxy is, inside two hoops of glass, the galaxy's arms of star dust winding out from under it. Round that the
// song is drawn as one unbroken waveform whose axis is a circle: a fine line swinging in and out across the circle,
// swelling into twelve diamond bursts (one band of the spectrum each, bass at the top, mirrored down both sides)
// with a small ripple between each two. Three ribbons of glass weave in and out through the bursts as petals; dust
// sprays off the bursts' points and warm motes hang round it all.
// Colour: the cover's own, as a pastel family round its hue (a waveform in mother-of-pearl: the mockup's pink, mint
// and lavender when the cover is blue). The song's clock: a spark going once round the outer hoop.

#define PX (2.0 / u_res.y)
float sqr(float x){ return x * x; }   // pow(x, 2.0) is undefined for x < 0 on some GPUs

const float NC = 25.0;
float ctl(float j){
    j = abs(j);
    j = j > NC - 1.0 ? 2.0 * (NC - 1.0) - j : j;
    return specSoft(0.08 + 0.66 * j / (NC - 1.0), 0.0, 1.4);
}
// The spectrum at f (0 bass .. 1 treble) as a smooth curve, above a floor.
float lvl(float f){
    float u = f * (NC - 1.0), i = floor(u), t = u - i, t2 = t * t, t3 = t2 * t;
    float s = ((1.0 - 3.0 * t + 3.0 * t2 - t3) * ctl(i - 1.0) + (3.0 * t3 - 6.0 * t2 + 4.0) * ctl(i)
             + (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) * ctl(i + 1.0) + t3 * ctl(i + 2.0)) / 6.0;
    return pow(sat((s - 0.18) / 0.82), 1.4);
}

// A colour turned round the grey axis by a (radians): its hue moves, its greyness stays.
vec3 hueRot(vec3 c, float a){
    const vec3 k = vec3(0.57735);
    float ca = cos(a), sa = sin(a);
    return c * ca + cross(k, c) * sa + k * dot(k, c) * (1.0 - ca);
}
// Mother-of-pearl at t (cyclic): the cover's three colours in turn, each turned a little round the hue circle (so a
// one-colour cover still shimmers through its neighbouring hues), all at one brightness, then paled by w toward white.
vec3 even(vec3 c){ return c * (0.5 / max(mix(luma(c), 0.45 * max(c.r, max(c.g, c.b)), 0.6), 0.04)); }   // as bright to the eye, blue or gold
vec3 pearl(float t, float w){
    float u = fract(t) * 3.0;
    int i = int(u);
    vec3 a = i == 0 ? C_LOW : (i == 1 ? C_MID : C_HI), b = i == 0 ? C_MID : (i == 1 ? C_HI : C_LOW);
    vec3 c = mix(even(a), even(b), smoothstep(0.0, 1.0, u - float(i)));
    float warm = sat(1.5 * (c.r - c.b) / max(c.r + c.g + c.b, 1e-3));          // a warm colour turns toward rose, hardly toward green
    c = even(max(hueRot(c, 0.80 * (sin(TAU * t + 0.9) * (1.0 - 0.5 * warm) - 0.35 * warm)), 0.0));
    return mix(c, vec3(0.5), w) * 2.0;
}

const float NB = 12.0;            // bursts round the circle
const float HC = 32.0;            // half swings of the line per burst sector (the line's corners)
const float RC = 0.63;            // the circle the waveform swings about

// How far the waveform swings at angle a (0 at the top): the diamond of the burst this angle belongs to (A0 or A1:
// the amplitude of burst b0 and of its neighbour), and the ripple between two bursts.
float swing(float a, float b0, float A0, float A1, float Ar){
    float s = a / (TAU / NB), b = floor(s + 0.5), x = abs(s - b);       // 0 at a burst's middle .. 0.5 half way to the next
    float A = abs(b - b0) < 0.5 ? A0 : A1;
    float burst = A * pow(sat(1.0 - x / 0.365), 1.08);
    float rp = sat(1.0 - abs(x - 0.5) / 0.15);
    return burst + Ar * rp * rp * (3.0 - 2.0 * rp);
}

float bandOf(float b){             // the burst's place in the spectrum: 0 at the top, 1 at the bottom, both sides alike
    float f = abs(b) / (0.5 * NB);
    return f > 1.0 ? 2.0 - f : f;
}

vec4 scene(vec2 p, vec2 uv){
    vec2 d = p - u_disc.xy;
    float r = length(d), R = u_disc.z;
    float th = atan(d.x, d.y);                                          // 0 at the top, clockwise
    float open = sat(0.20 + 0.80 * u_energy + 0.30 * u_drop);
    float live = (1.0 - 0.25 * u_build) * (1.0 + 0.10 * u_drop);

    // ---- the stage: deep blue night, a breath of the cover's colour behind the bloom, a few faint stars
    vec3 col = C_BG * 0.30 + mix(C_LOW, C_MID, 0.4) * 0.008 + vec3(0.005, 0.006, 0.016);
    col += cover_stage(p, 0.013, 1.7, R * 1.1, 1.00);                  // the cover behind it all, soft and dim, as the Defaults show it
    col += pearl(0.55 + u_seed, 0.45) * exp(-r * r / 0.55) * (0.016 + 0.012 * u_energy + 0.022 * u_drop);
    col += stars(p + 0.002 * u_flow, 14.0) * 0.08;

    // ---- three ribbons of glass weaving through the bursts: each a band seen now flat, now on edge
    for (int i = 0; i < 3; i++){
        float fi = float(i);
        float nl = 4.0 + fi + floor(u_seed * 2.99);                         // five, six and seven petals (a song's own count): they never line up
        float amp = 0.135 + 0.030 * open + 0.012 * fi;
        float ph = nl * th + 2.1 * fi + (0.09 - 0.07 * fi) * u_flow + TAU * u_seed;
        float rr = RC + 0.020 + amp * sin(ph);
        float dr = (r - rr) / sqrt(1.0 + sqr(nl * amp * cos(ph) / max(r, 0.1)));
        float w = 0.0040 + 0.0130 * (0.5 + 0.5 * sin(2.0 * th + 2.1 * fi + 0.05 * u_flow));       // the band turns
        float ad = abs(dr);
        float edge = exp(-sqr((ad - w) / 0.0012));
        float fill = smoothstep(w + 0.002, w - 0.004, ad);
        float along = 0.25 + 0.75 * pow(0.5 + 0.5 * sin(th * 2.0 + 2.0 * fi + 0.05 * u_flow), 1.5);
        col += pearl(th / TAU * 0.5 + 0.33 * fi + 0.10 + u_seed, 0.50) * (0.15 * edge + 0.022 * fill * (0.4 + 0.6 * sat(0.5 + 0.5 * dr / w)) + 0.012 * exp(-ad / 0.02)) * along
             * (0.35 + 0.40 * open + 0.25 * u_drop) * (1.0 + 0.15 * u_mid);
    }

    // ---- the waveform: one line through the corners of its swings, drawn as the joined segments nearest the pixel
    {
        float b0 = floor(th / (TAU / NB) + 0.5);
        float b1 = b0 + (th - b0 * TAU / NB >= 0.0 ? 1.0 : -1.0);
        float lv0 = lvl(bandOf(b0)), lv1 = lvl(bandOf(b1));
        float base = 0.075 + 0.050 * open + 0.022 * u_bass + 0.018 * u_kick * u_big;
        float A0 = (base + 0.105 * lv0) * live, A1 = (base + 0.105 * lv1) * live;
        float Ar = (0.014 + 0.030 * 0.5 * (lv0 + lv1) + 0.010 * open) * live;
        float da = TAU / (NB * HC);
        float m0 = floor(th / da);
        vec2 v[4];
        for (int j = 0; j < 4; j++){
            float m = m0 - 1.0 + float(j), a = m * da;
            float sg = mod(m, 2.0) < 0.5 ? 1.08 : -0.92;                   // out a little further than in
            float rr = RC + sg * swing(a, b0, A0, A1, Ar);
            v[j] = rr * vec2(sin(a), cos(a));
        }
        float dl = min(min(sdSeg(d, v[0], v[1]), sdSeg(d, v[1], v[2])), sdSeg(d, v[2], v[3]));
        float E = swing(th, b0, A0, A1, Ar);
        float core = smoothstep(0.0011 + PX, 0.0011 - 0.6 * PX, dl);
        float halo = exp(-dl * dl / 0.000020);
        float tall = sat(E / 0.17);
        vec3 c = pearl(th / TAU + 0.10 * (r - RC) / 0.2 + 0.05 + u_seed, 0.44);
        col += c * (core * (0.46 + 0.22 * tall + 0.30 * u_drop) + halo * (0.030 + 0.04 * tall + 0.04 * u_drop));
        // a soft light inside each burst, steady (from the slow energy): the bloom the look is named for
        col += c * exp(-sqr((r - RC) / (0.6 * E + 0.02))) * tall * (0.020 + 0.030 * u_energy + 0.040 * u_drop);
    }

    // ---- dust spraying off the bursts' points, and warm motes hanging round the bloom
    {
        vec2 g = vec2(th / TAU * 300.0, log(max(r, 0.01)) * 47.7 - 0.30 * u_flow);   // square cells in log-polar
        vec2 id = floor(g);
        vec3 hh = hash23(id + floor(u_seed * 300.0));
        vec2 dv = g - id - 0.5 - 0.40 * (hh.xy - 0.5);
        float s = th / (TAU / NB), near_ = sat(1.0 - abs(s - floor(s + 0.5)) / 0.22);     // thickest over a burst's point
        float zone = smoothstep(RC + 0.06, RC + 0.19, r) * smoothstep(0.98, 0.80, r);
        float mote = step(0.93 - 0.40 * near_ * near_, hh.z) * exp(-dot(dv, dv) * 110.0) * zone;
        col += pearl(hh.x + u_seed, 0.45) * mote * (0.20 + 0.8 * hh.y) * (0.30 + 0.5 * open + 0.7 * u_high + 0.5 * u_drop);
    }
    for (int i = 0; i < 14; i++){
        float fi = float(i), ph = u_time / 7.0 + hash11(fi * 3.7);
        vec3 h = hash33(vec3(fi, floor(ph), floor(u_seed * 97.0)));
        float ang = TAU * h.x, rr = 0.72 + 0.34 * h.y;
        vec2 v = d - rr * vec2(sin(ang), cos(ang));
        float life = sin(PI * fract(ph));
        float sz = 0.0020 + 0.0022 * h.z;
        col += mix(pearl(h.z, 0.30), C_HOT, 0.35) * (exp(-dot(v, v) / (sz * sz)) + 0.16 * exp(-length(v) / (4.0 * sz)))
             * life * life * (0.30 + 0.60 * h.z) * (0.6 + 0.4 * open);
    }

    // ---- the two hoops of glass, a little out of true with each other, and the galaxy's dust winding out to them
    float r1 = R * 1.19, r2 = R * 1.36;
    {
        float spiral = th + 3.4 * log(max(r / R, 0.05)) - 0.05 * u_flow;
        float arms = pow(0.5 + 0.5 * cos(2.0 * spiral), 2.5);
        vec2 sg = vec2(spiral * 44.0, r * 300.0);
        vec3 sh = hash23(floor(sg));
        float grain = step(0.80, sh.z) * exp(-dot(fract(sg) - sh.xy, fract(sg) - sh.xy) * 40.0);
        float band = smoothstep(R, R * 1.03, r) * smoothstep(r2 + 0.05, R * 1.05, r);
        col += pearl(0.20 + 0.30 * sh.x + u_seed, 0.45) * (arms * 0.10 + grain * (0.10 + 0.9 * arms)) * band * (0.55 + 0.5 * u_mid + 0.3 * u_drop);
        col += pearl(0.10 + u_seed, 0.5) * exp(-max(r - R, 0.0) / 0.030) * (0.10 + 0.09 * u_bass) * step(R, r);     // the core's light
    }
    for (int i = 0; i < 2; i++){
        float fi = float(i);
        vec2 c0 = (fi < 0.5 ? vec2(-0.006, 0.004) : vec2(0.007, -0.006)) * (R / 0.30);
        float rh = fi < 0.5 ? r1 : r2;
        vec2 q = d - c0;
        float dh = length(q) - rh, ah = atan(q.x, q.y);
        float wall = 0.010 + 0.004 * fi;                                              // the hoop's wall, seen through
        float lit = 0.35 + 0.65 * pow(abs(cos(0.5 * (ah + 0.8 + 2.4 * fi))), 5.0);     // where the glass catches the light
        float glass = exp(-sqr(dh / 0.0017)) * 0.80                              // its outer edge
                    + exp(-sqr((dh + wall) / 0.0014)) * 0.30                     // its inner edge
                    + smoothstep(0.001, -0.002, dh) * smoothstep(-wall - 0.002, -wall + 0.002, dh) * 0.10
                    + exp(-abs(dh) / 0.016) * 0.045;
        col += pearl(ah / TAU * 0.5 + 0.55 + 0.25 * fi + u_seed, 0.55) * glass * lit * (0.85 + 0.35 * u_bass + 0.30 * u_drop);
    }
    col += pearl(0.0 + u_seed, 0.6) * smoothstep(0.004, 0.0, abs(r - R - 0.002)) * (1.0 + 0.8 * u_kick * u_big);

    // ---- the song's clock: a spark on the outer hoop
    float pa = progress() * TAU;
    pa = pa > PI ? pa - TAU : pa;
    vec2 cv = d - vec2(0.007, -0.006) * (R / 0.30) - r2 * vec2(sin(pa), cos(pa));
    col += mix(C_HOT, vec3(1.0), 0.5) * (exp(-dot(cv, cv) / 0.000022) * 2.4 + exp(-length(cv) / 0.012) * 0.25);

    // ---- a breath of the galaxy over the cover: its arms as a faint sheen, its core a soft light (the cover shows through)
    float vis = 1.0;
    if (r < R) {
        float q = r / R;
        float sw = pow(0.5 + 0.5 * cos(2.0 * (th + 3.4 * log(max(q, 0.03)) - 0.05 * u_flow)), 3.0);
        col = pearl(0.15 + 0.3 * q + u_seed, 0.6) * (0.9 + 1.2 * sw) + vec3(1.0) * exp(-q * q / 0.02) * 1.5;
        vis = 1.0 - min(0.045 * sw * smoothstep(1.0, 0.3, q) + 0.06 * exp(-q * q / 0.03) + 0.07 * smoothstep(0.78, 1.0, q), 0.11);
    }
    return vec4(col, vis);
}
