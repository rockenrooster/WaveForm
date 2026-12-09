/* meta
{"title": "Ink", "family": "abstract", "roles": ["main"], "energy": 1, "demo_palette": "royal",
 "affinity": ["velvet", "silver", "gold", "glass", "feather", "weightless", "unspoken", "fragments"],
 "post": {"bloom": 0.6, "threshold": 0.85, "grain": 0.5}}
*/
// ink -- liquid silk. A domain-warped noise field (noise of noise of noise) is read as a height
// map: the palette colours it, its slope lights it. Smooth on purpose: the eye can rest on it
// and YouTube's encoder loves it.

// Fewer octaves and a lower gain than common fbm(): silk has no grit, and the slope gets lit.
float sfbm(vec2 p, int oct){
    float a = 0.5, s = 0.0, n = 0.0;
    for (int i = 0; i < oct; i++){ s += a * vnoise(p); n += a; p = mat2(1.6, 1.2, -1.2, 1.6) * p + 11.7; a *= 0.45; }
    return s / n;
}

vec4 scene(vec2 p, vec2 uv){
    float px = 2.0 / u_res.y, r0 = length(p);
    vec2 dir = p / max(r0, 1e-3);

    // kick: a ripple leaves the centre and shoves the field outward as it passes. The drop sends a big one.
    float ks = (r0 - 1.9 * (1.0 - u_kick)) / 0.20, is = (r0 - 2.4 * (1.0 - u_impact)) / 0.25;
    float rip = exp(-ks * ks) * u_kick * u_kick + exp(-is * is) * u_impact * 2.5;
    vec2 x = (p + dir * rip * 0.05) * (0.85 - 0.18 * u_build);     // build: slow push-in, let go on impact

    // noise of noise of noise. q and r are centred on 0 so a deeper warp breathes instead of drifting.
    // Depth follows the slow section energy; only a little rides the bass, or the whole cloth twitches.
    float t = 0.05 * u_flow;
    float A = 2.3 + 0.5 * u_energy + 0.15 * u_bass + 0.7 * u_drop;
    vec2 q = vec2(sfbm(x + vec2(0.0, t) + 7.0 * u_seed, 3), sfbm(x + vec2(5.2, 1.3) - vec2(t, 0.0), 3)) - 0.5;
    vec2 r = vec2(sfbm(x + A * q + vec2(1.7, 9.2) + 0.6 * t, 3), sfbm(x + A * q + vec2(8.3, 2.8) - 0.5 * t, 3)) - 0.5;
    float f = sfbm(x + A * r, 4);

    // light it: the field is a height map and its screen-space slope is a free normal
    vec2 g = vec2(dFdx(f), dFdy(f)) / px;
    vec3 n = normalize(vec3(-0.55 * g, 1.0));
    vec3 L = normalize(vec3(-0.45, 0.55, 0.70));
    float dif = sat(dot(n, L));
    float sheen = pow(sat(dot(n, normalize(L + vec3(0.0, 0.0, 1.0)))), 40.0);

    float m = smoothstep(0.50 - 0.08 * u_energy, 0.76, f);          // only the high ground carries light
    float cyc = 0.012 * u_flow + 0.010 * u_kick_acc;                // colours drift, and step on every kick
    vec3 alb = mix(pal(0.18 + 0.80 * m), palc(1.4 * length(r) + 0.5 * f + cyc), 0.45);
    vec3 col = C_BG * (0.10 + 0.5 * f);
    col += alb * m * (0.10 + dif * dif) * (0.55 + 0.6 * u_level);
    col += mix(C_HI, C_HOT, 0.5) * sheen * m * (0.5 + 1.2 * u_high);

    // drop: molten veins along the contour lines of the field
    // (few and bold: a dense contour map reads as noise and does not survive compression)
    float iso = abs(fract(f * 5.0 + 2.0 * cyc) - 0.5) / (5.0 * (length(g) + 1e-3));   // distance to nearest contour, p units
    col += C_HOT * ((1.0 - smoothstep(0.003, 0.006 + 1.5 * px, iso)) * 1.6 + glow(iso, 0.012) * 0.35) * m * m * u_drop;
    float sr = (r0 - 2.4 * (1.0 - u_impact)) / 0.07;
    col += C_HOT * exp(-sr * sr) * u_impact * 2.0;

    return vec4(col, 1.0);
}
