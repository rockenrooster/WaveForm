/* meta
{"title": "Circle: dots", "family": "circle", "roles": ["circle"], "energy": 3, "demo_palette": "vapor"}
*/
// circle_dots -- LED meter columns around the disc: each band is a stack of dots that light up to
// its level, low dots in the primary colour, the top ones hot. Unlit dots stay faintly visible.
// ring_fx reach sets how many dots a column has (11 at reach 1).

vec4 scene(vec2 p, vec2 uv){
    vec2 q = p - u_disc.xy;
    float r = length(q), f = abs(atan(q.x, q.y)) / PI, px = 2.0 / u_res.y, R = u_disc.z, k = ring_k();
    float NB = floor(mix(32.0, 48.0, hash11(u_seed * 977.0)));       // columns per half circle
    float cell = f * NB, fi = (floor(cell) + 0.5) / NB;
    float amp = sat(pow(spec(fi * 0.80), 1.1) * (1.0 + 0.2 * u_drop));
    float N = max(3.0, floor(11.0 * u_fx2.y + 0.5));                // dots per column
    float base = R + 0.040 * k, gap = 0.021 * k, rd = 0.0072 * k;
    float j = floor((r - base) / gap);
    vec2 d = vec2((fract(cell) - 0.5) * PI * (base + (j + 0.5) * gap) / NB, (fract((r - base) / gap) - 0.5) * gap);
    float dot_ = smoothstep(rd + px, rd - px, length(d)) * step(0.0, j) * step(j, N - 1.0);
    float lit = step((j + 0.5) / N, amp);
    float cov = dot_ * mix(0.18, 1.0, lit);
    vec3 col = pal(0.45 + 0.55 * j / (N - 1.0)) * dot_ * mix(0.06, 1.6, lit);
    return circle_finish(col, cov, q, R);
}
