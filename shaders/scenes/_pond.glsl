/* meta
{"title": "Pond", "family": "space", "roles": [], "energy": 1, "mood": [0.5, 0.5], "demo_palette": "ember",
 "cover": "world", "disc": [0.0, 0.0, 0.3], "rings": ["none"],
 "sim": {"size": [384, 216], "rate": 240},
 "post": {"bloom": 0.4, "threshold": 0.9, "vignette": 0.0, "ca": 0.0, "grain": 0.0, "punch": 0.0}}
*/
// A test card, no look: water() and syrup() of sim.glsl side by side (tests/sim.rs). The left half is water a drop falls into every second and a half, the
// right half something thick that a finger lifts from below.
#ifdef WF_SIM
void tick(ivec2 c, out vec4 a, out vec4 b){
    vec2 at = vec2(c) - vec2(c.x < 192 ? 96.0 : 288.0, 108.0);
    float beat = fract(u_time / 1.5) * 1.5, push = 0.0;
    b = vec4(0.0);
    if(c.x < 192){
        vec2 drop = at - 40.0 * (hash33(vec3(floor(u_time / 1.5), 1.0, 2.0)).xy - 0.5);
        push = beat < 0.05 ? -260.0 * exp(-dot(drop, drop) / 9.0) : 0.0;
        a = vec4(water(c, 42.0, 30.0, 0.25, push), 0.0, 0.0);
        if(c.x > 189) a = vec4(0.0);
    } else {
        push = beat < 0.45 ? 900.0 * exp(-dot(at, at) / 110.0) : 0.0;
        a = vec4(syrup(c, 26.0, 40.0, 3.0, 9.0, push), 0.0, 0.0);
        if(c.x < 195) a = vec4(0.0);
    }
}
#else
vec4 scene(vec2 p, vec2 uv){
    vec4 s = swell(uv);
    vec3 n = normalize(vec3(-s.yz * vec2(9.0 / 16.0, 1.0) * 0.02, 1.0)), r = reflect(vec3(0.0, 0.0, -1.0), n);
    vec3 c = mix(C_LOW, C_MID, 0.5) * (0.10 + 0.35 * max(0.0, dot(n, normalize(vec3(-0.5, 0.6, 0.6)))));
    c += 1.6 * smoothstep(0.90, 0.99, dot(r, normalize(vec3(-0.35, 0.5, 0.8)))) + 0.05 * s.x;
    return vec4(max(c, 0.0), 0.0);
}
#endif
