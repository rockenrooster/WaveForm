/* meta
{"title": "Cloth", "family": "space", "roles": [], "energy": 1, "mood": [0.5, 0.5], "demo_palette": "ember",
 "cover": "world", "disc": [0.0, 0.0, 0.3], "rings": ["none"], "particles": 0,
 "sim": {"size": [96, 64], "rate": 960, "fields": 2},
 "post": {"bloom": 0.4, "threshold": 0.9, "vignette": 0.0, "ca": 0.0, "grain": 0.0, "punch": 0.0}}
*/
// A test card, no look: cloth() of sim.glsl (tests/sim.rs). A cloth hangs from four points of its upper hem in a wind that turns. Drawn as the light
// falls on it, met by the ray in the front-most of its cells.
const float REST = 0.032;
#ifdef WF_SIM
void tick(ivec2 c, out vec4 a, out vec4 b){
    vec2 at = (vec2(c) - vec2(47.5, 63.0)) * REST;
    if(u_tick < 0.5){
        bool held_ = c.y == 63 && c.x % 31 < 2;
        a = vec4(at.x * 0.93, 0.95 + at.y, 0.02 * sin(9.0 * at.x), held_ ? 0.0 : 1.0);
        b = vec4(0.0);
        return;
    }
    vec3 x = cell(c).xyz, across = cell(c + ivec2(1, 0)).xyz - cell(c - ivec2(1, 0)).xyz, up = cell(c + ivec2(0, 1)).xyz - cell(c - ivec2(0, 1)).xyz;
    vec3 n = normalize(cross(across, up) + 1e-6), wind = vec3(1.2 * sin(0.5 * u_time), 0.3, 2.6 * sin(1.3 * u_time + 1.7 * x.x)) - cell1(c).xyz;
    cloth(c, vec3(0.0, -4.0, 0.0) + 1.6 * dot(n, wind) * n, REST, 0.35, a, b);
}
#else
vec4 scene(vec2 p, vec2 uv){
    // the cloth is a sheet whose cells stay near their own place in the picture: look for the one that covers p
    vec2 g = vec2(p.x / (REST * 0.93) + 47.5, (p.y - 0.95) / REST + 63.0);
    for(int k = 0; k < 14; k++){
        vec2 q = clamp(g, vec2(0.0), vec2(94.99, 62.99)), i = floor(q), f = q - i;
        ivec2 c = ivec2(i);
        vec3 a = cell(c).xyz, b = cell(c + ivec2(1, 0)).xyz, d = cell(c + ivec2(0, 1)).xyz, e = cell(c + ivec2(1, 1)).xyz;
        vec3 at = mix(mix(a, b, f.x), mix(d, e, f.x), f.y);
        g += 0.8 * (p - at.xy) / REST;
    }
    vec3 bg = vec3(0.02);
    if(any(lessThan(g, vec2(0.0))) || any(greaterThan(g, vec2(95.0, 63.0)))) return vec4(bg, 0.0);
    ivec2 c = ivec2(floor(g));
    vec3 across = cell(c + ivec2(2, 0)).xyz - cell(c - ivec2(1, 0)).xyz, up = cell(c + ivec2(0, 2)).xyz - cell(c - ivec2(0, 1)).xyz;
    vec3 n = normalize(cross(across, up));
    float l = dot(n, normalize(vec3(-0.5, 0.5, 0.7)));
    vec2 k = step(0.5, fract(g / 16.0));
    return vec4(mix(C_MID, C_HI, abs(k.x - k.y)) * (0.12 + 0.9 * max(l, 0.0)) + 0.5 * pow(max(l, 0.0), 24.0), 0.0);
}
#endif
