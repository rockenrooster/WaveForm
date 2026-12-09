/* meta
{"title": "Smoke", "family": "fluid", "roles": ["main", "drop"], "energy": 2, "feedback": true, "demo_palette": "vapor",
 "affinity": ["undertow", "velvet", "shadow", "unseen", "fragments"], "post": {"bloom": 0.7, "threshold": 0.9}}
*/
// smoke -- ink in water. Emitters inject dye, a curl-noise flow carries it; the previous frame
// IS the simulation state (feedback scene). Everything is scaled by u_dt so 30 and 60 fps match.

vec4 scene(vec2 p, vec2 uv){
    float asp = u_res.x / u_res.y;

    // flow field: one big slow swirl plus finer turbulence, pushed outward by kicks
    vec2 v = curl(p * 0.9 + vec2(0.0, 0.03 * u_flow) + 3.0 * u_seed) * 0.5
           + curl(p * 2.6 - vec2(0.05 * u_flow, 0.0)) * 0.18;
    v *= 0.25 + 0.5 * u_energy + 0.4 * u_bass;
    v += p * (0.02 + 0.30 * u_kick + 0.8 * u_impact);

    // carry last frame's dye along the flow, let it fade toward a faint background tint
    vec3 c = texture(u_prev, uv - v * u_dt * vec2(0.5 / asp, 0.5)).rgb;
    float keep = exp(-u_dt * (0.30 + 0.35 * u_drop));
    c = c * keep + C_BG * 0.25 * (1.0 - keep);

    // emitters: one per band on slow Lissajous orbits, each breathing with its part of the spectrum
    float t = 0.22 * u_flow;
    for (int k = 0; k < 6; k++){
        float fk = float(k), ph = TAU * hash11(fk * 13.0 + floor(u_seed * 1000.0));
        vec2 e = vec2(1.25 * sin(t * (0.7 + 0.23 * fk) + ph), 0.62 * cos(t * (0.9 + 0.17 * fk) + 1.7 * ph));
        float lvl = pow(spec((fk + 0.5) / 6.0 * 0.8), 1.6);
        float rad = 0.030 + 0.09 * lvl + 0.05 * u_kick;
        float d = length(p - e);
        vec3 dye = palc(fk / 6.0 + 0.03 * u_kick_acc);            // colours rotate a little on every kick
        c += dye * exp(-d * d / (rad * rad)) * (0.10 + 1.3 * lvl) * (1.0 + 0.5 * u_drop) * 9.0 * u_dt;   // a drop pours more dye in
    }
    // the drop throws a ring of hot dye out from the centre
    float ring = (length(p) - 0.25) / 0.06;                       // not pow(x, 2.0): undefined for negative x
    c += C_HOT * exp(-ring * ring) * u_impact * 30.0 * u_dt;

    return vec4(min(c, 3.0), 1.0);                                // cap: dye that piles up must stay coloured, not white
}
