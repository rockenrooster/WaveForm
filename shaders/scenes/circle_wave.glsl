/* meta
{"title": "Circle: wave", "family": "circle", "roles": ["circle"], "energy": 1, "demo_palette": "aurora"}
*/
// circle_wave -- the spectrum as one smooth, softly filled wave around the disc with a bright
// crest line. The halo's other style, as a layer over a background scene.

vec4 scene(vec2 p, vec2 uv){
    vec2 q = p - u_disc.xy;
    float r = length(q), f = abs(atan(q.x, q.y)) / PI, px = 2.0 / u_res.y, R = u_disc.z, k = ring_k(), L = ring_len();
    float amp = pow(spec(f * 0.80), 1.25);
    float base = R + 0.030 * k, top = base + (0.010 + amp * (0.24 + 0.10 * u_drop)) * L;
    float tip = sat((r - base) / (top - base));
    float cov = smoothstep(px, -px, max(base - r, r - top)) * (0.10 + 0.35 * tip);
    vec3 c = pal(0.45 + 0.35 * f);                                   // primary into secondary: the pale top stop washes out
    vec3 col = c * (0.25 + 0.7 * tip * tip + 0.4 * amp) * cov + mix(c, C_HOT, 0.3) * glow(r - top, 0.003 * k) * (0.8 + 1.2 * amp);
    return circle_finish(col, cov, q, R);
}
