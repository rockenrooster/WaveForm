/* meta
{"title": "Halo", "family": "spectrum", "roles": ["main", "drop"], "energy": 2, "demo_palette": "static",
 "affinity": ["pulse", "static", "echo", "unstoppable"]}
*/
// halo -- radial spectrum ring around the emblem / cover art, dust streaming outward.
// The channel's signature look. u_seed changes the bar count and bars-vs-wave style.

float ring(float r, float r0, float w){ return smoothstep(w, 0.0, abs(r - r0)); }

// Dust motes in log-polar cells, so they keep their shape as they fly outward.
vec3 dust(vec2 p, float R){
    vec3 acc = vec3(0.0);
    float rr = max(length(p), 1e-3), an = atan(p.y, p.x);
    for (int L = 0; L < 3; L++){
        float fl = float(L), na = 10.0 + 6.0 * fl, nr = 2.0 + 0.8 * fl;      // na even: no seam at +-PI
        vec2 g = vec2(an / TAU * na, log(rr) * nr - u_flow * (0.07 + 0.04 * fl));
        vec2 id = floor(g), fr = g - id - 0.5;
        vec3 h = hash23(id + 53.0 * fl + floor(u_seed * 1000.0));
        if (h.z < 0.45) continue;                                            // half the cells are empty
        vec2 dv = (fr - (h.xy - 0.5) * 0.6) * vec2(TAU * rr / na, rr / nr);  // cell units -> p units
        float size = (0.0015 + 0.006 * h.x * h.x) * (0.4 + rr);
        float tw = 0.5 + 0.5 * sin(u_time * (1.0 + 4.0 * h.x) + TAU * h.y);
        acc += mix(C_HI, C_HOT, h.y) * exp(-dot(dv, dv) / (size * size)) * (0.3 + 2.0 * h.x * h.x) * mix(1.0, tw, 0.6);
    }
    return acc * smoothstep(R * 1.05, R * 1.9, rr);
}

vec4 scene(vec2 p, vec2 uv){
    float r = length(p), a = atan(p.x, p.y);          // a = 0 straight up, +-PI straight down
    float f = abs(a) / PI;                             // mirrored left/right: bass on top
    float px = 2.0 / u_res.y;
    float R = 0.36 * (1.0 + 0.045 * u_bass + 0.035 * u_kick);
    vec2 dir = p / max(r, 1e-3);

    // backdrop: slow two-layer haze that brightens with the section, plus stars
    vec2 q = p * rot(0.02 * u_flow);
    float n1 = fbm(q * 1.1 + 5.0 * u_seed + vec2(0.0, 0.03 * u_flow));
    float n2 = fbm(q * 2.3 + 3.0 * n1 - vec2(0.02 * u_flow, 0.0));
    vec3 col = C_BG * (0.25 + 0.4 * n1);
    col += pal(0.2 + 0.6 * n2) * pow(n1 * n2, 2.0) * (0.3 + 0.7 * u_energy);
    col += vec3(stars(q + 3.0, 9.0) + stars(q * rot(1.0) + 7.0, 17.0)) * 0.6;

    // light spilling out from behind the disc
    float rays = fbm(dir * 2.5 + 9.0 * u_seed + 0.05 * u_flow) * fbm(dir * 7.0 - 0.08 * u_flow);
    col += C_MID * rays * exp(-2.4 * max(r - R, 0.0)) * (0.25 + 0.9 * u_mid + 0.8 * u_drop) * 0.5;

    // spectrum ring
    float NB = floor(mix(48.0, 84.0, hash11(u_seed * 977.0)));       // bars per half ring
    bool bars = hash11(u_seed * 977.0 + 5.0) > 0.4;
    float cell = f * NB;
    float fi = bars ? (floor(cell) + 0.5) / NB : f;
    float amp = pow(spec(fi * 0.80), 1.25);                          // top fifth of the spectrum is mostly empty
    float base = R + 0.030, top = base + 0.010 + amp * (0.24 + 0.10 * u_drop);
    float dr = max(base - r, r - top);
    float dx = bars ? (abs(fract(cell) - 0.5) - 0.31) * PI * r / NB : -1.0;   // 62% duty
    float shape = smoothstep(px, -px, max(dx, dr));
    float tip = sat((r - base) / (top - base));
    vec3 bcol = pal(0.5 + 0.5 * fi);                                 // primary -> secondary -> hot around the ring
    col = mix(col, bcol * (0.45 + 1.3 * tip * tip + 0.8 * amp), shape * (bars ? 1.0 : 0.12 + 0.45 * tip));
    if (!bars) col += bcol * glow(r - top, 0.003) * (0.8 + 1.2 * amp);   // bright crest line on the wave
    col += C_HI * ring(r, R + 0.017, 0.002 + px) * 1.2;

    // shock rings: every kick, and a big one on the drop
    col += C_HOT * ring(r, R + 0.10 + 0.9 * (1.0 - u_kick), 0.004 + 0.02 * (1.0 - u_kick)) * u_kick * u_kick * 0.7;
    col += C_HOT * ring(r, R + 2.2 * (1.0 - u_impact), 0.03) * u_impact * 3.0;

    col += dust(p, R) * (0.5 + 0.7 * u_energy + 0.5 * u_high);

    // the disc: art under glass, lit rim
    float disc = smoothstep(px, -px, r - R);
    vec3 ac = u_has_art > 0.5
        ? art(p / (R * (1.0 + 0.02 * u_kick)) * 0.5 + 0.5) * 0.85
        : C_BG * 1.5 + pal(0.35 + 0.5 * n2) * 0.3;
    ac *= (0.9 + 0.25 * u_level) * mix(1.0, 0.6, smoothstep(0.8, 1.0, r / R));
    col = mix(col, ac, disc);
    col += mix(C_MID, C_HOT, u_kick) * ring(r, R, 0.003 + px) * (1.2 + 1.5 * u_kick);

    return vec4(col, 1.0);
}
