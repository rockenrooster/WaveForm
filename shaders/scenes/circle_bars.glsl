/* meta
{"title": "Circle: bars", "family": "circle", "roles": ["circle"], "energy": 2, "demo_palette": "static"}
*/
// circle_bars -- the halo's radial spectrum bars as a layer over a background scene, the album
// cover in the disc. Mirrored left/right with the bass on top. u_seed sets the bar count.

vec4 scene(vec2 p, vec2 uv){
    vec2 q = p - u_disc.xy;
    float r = length(q), f = abs(atan(q.x, q.y)) / PI, px = 2.0 / u_res.y, R = u_disc.z, k = ring_k(), L = ring_len();
    float NB = floor(mix(48.0, 84.0, hash11(u_seed * 977.0)));       // bars per half circle
    float cell = f * NB, fi = (floor(cell) + 0.5) / NB;
    float amp = pow(spec(fi * 0.80), 1.25);                          // top fifth of the spectrum is mostly empty
    float base = R + 0.030 * k, top = base + (0.010 + amp * (0.24 + 0.10 * u_drop)) * L;
    float dx = (abs(fract(cell) - 0.5) - 0.31) * PI * r / NB;        // 62% duty
    float cov = smoothstep(px, -px, max(dx, max(base - r, r - top)));
    float tip = sat((r - base) / (top - base));
    vec3 col = pal(0.5 + 0.5 * fi) * (0.45 + 1.3 * tip * tip + 0.8 * amp) * cov;
    return circle_finish(col, cov, q, R);
}
