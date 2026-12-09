/* meta
{"title": "Circle: scope", "family": "circle", "roles": ["circle"], "energy": 1, "demo_palette": "toxic"}
*/
// circle_scope -- the waveform itself wrapped around the disc: two glowing lines (left and right
// channel) that shiver with the sound over a faint fill. Mirrored left/right, so no seam.

vec4 scene(vec2 p, vec2 uv){
    vec2 q = p - u_disc.xy;
    float r = length(q), f = abs(atan(q.x, q.y)) / PI, px = 2.0 / u_res.y, R = u_disc.z, k = ring_k(), L = ring_len();
    vec2 w = wave(0.02 + 0.96 * f) * (0.55 + 0.9 * u_level);
    float rest = R + 0.02 * k + 0.07 * L, reach = (0.065 + 0.03 * u_drop) * L;
    float l1 = rest + reach * w.x, l2 = rest + reach * w.y;
    float fill = smoothstep(px, -px, max(R + 0.02 * k - r, r - max(l1, l2))) * 0.18;
    vec3 col = C_MID * fill * 0.6;
    col += mix(C_MID, C_HOT, 0.3 + 0.5 * u_kick) * glow(r - l1, 0.0028 * k + px) * 1.6;
    col += mix(C_HI, C_HOT, 0.3 + 0.5 * u_kick) * glow(r - l2, 0.0028 * k + px) * 1.2;
    float cov = max(fill, max(smoothstep(0.004 * k + px, 0.0, abs(r - l1)), smoothstep(0.004 * k + px, 0.0, abs(r - l2))));
    return circle_finish(col, cov, q, R);
}
