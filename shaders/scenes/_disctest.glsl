/* meta
{"title": "Disc test", "family": "abstract", "roles": ["main"], "energy": 1, "mood": [0.5, 0.5], "demo_palette": "static",
 "disc": [0.5, 0.2, 0.2], "rings": ["bars", "none"], "ring_fx": {"shade": 0.4}}
*/
// _disctest -- engine check for the disc contract (hidden: never picked). An off-centre small
// disc over a plain gradient; a vertical band (x 0.52..0.62, above the water line) stands in
// front of the disc and ring (returns visibility 0); below the water line the cover is mirrored
// with disc_art. tests/acceptance.py measures it; `preview still _disctest --ring bars` shows it.

vec4 scene(vec2 p, vec2 uv){
    float px = 2.0 / u_res.y, water = -0.12;
    vec3 col = mix(C_BG * 0.5, C_LOW * 0.35, sat(uv.y)) + C_MID * 0.03 * sat(1.0 - abs(p.x) * 0.5);
    float below = smoothstep(px, -px, p.y - water);
    vec2 m = vec2(p.x, 2.0 * water - p.y);                                   // mirrored about the water line
    float refl = smoothstep(px, -px, disc_sd(m)) * below;
    col = mix(col, C_BG * 0.25, below);
    col = mix(col, disc_art(m) * 0.6, refl);
    float band = smoothstep(-px, px, p.x - 0.52) * smoothstep(px, -px, p.x - 0.62) * (1.0 - below);
    col = mix(col, C_LOW * 0.3, band);
    return vec4(col, 1.0 - band);
}
