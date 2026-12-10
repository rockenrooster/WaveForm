/* meta
{"title": "Circle: spikes", "family": "circle", "roles": ["circle"], "energy": 2, "demo_palette": "ember"}
*/
// circle_spikes -- many hair-thin needles around the disc, each tipped with a bright point, mirrored left and right
// with the bass at the top, like Default v1's ring. Finer and lighter than the bars. u_seed sets the needle count.
// It used to turn slowly, so it was symmetrical only now and then; the owner: "hold it still".

vec4 scene(vec2 p, vec2 uv){
    float px = 2.0 / u_res.y, R = u_disc.z, k = ring_k(), L = ring_len();
    vec2 q = p - u_disc.xy;
    float r = length(q), f = abs(atan(q.x, q.y)) / PI;
    float NB = floor(mix(110.0, 160.0, hash11(u_seed * 977.0)));     // needles per half circle
    float cell = f * NB, fi = (floor(cell) + 0.5) / NB;
    float amp = pow(spec(fi * 0.80), 1.2);
    float base = R + 0.026 * k, top = base + (0.012 + amp * (0.28 + 0.10 * u_drop)) * L;
    float dx = abs(fract(cell) - 0.5) * PI * r / NB;                 // distance to the needle's centre line
    float line = smoothstep(0.0016 + px, 0.0, dx) * smoothstep(px, -px, max(base - r, r - top));
    float tipd = length(vec2(dx, r - top));
    float tip = glow(tipd, 0.0035 * k) * smoothstep(0.02, 0.08, amp);
    vec3 c = pal(0.55 + 0.45 * fi);
    vec3 col = c * line * (0.5 + 1.2 * amp) + mix(c, C_HOT, 0.6) * tip * (1.0 + 1.5 * amp);
    return circle_finish(col, max(line, sat(tip)), q, R);
}
