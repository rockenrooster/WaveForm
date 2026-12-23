/* meta
{"title": "Lens", "family": "space", "roles": [], "energy": 1, "mood": [0.5, 0.5], "demo_palette": "ember",
 "cover": "world", "disc": [0.0, 0.0, 0.3], "rings": ["none"], "particles": 2400,
 "lens": ["depth", "focus", "streaks", "sweep"],
 "post": {"bloom": 0.5, "threshold": 0.9, "vignette": 0.0, "ca": 0.0, "grain": 0.0, "punch": 0.0}}
*/
// A test card, no look: what "lens" does (tests/lens.rs). A ball before the focus, one in it, one behind it, on a chequered floor, and lights that
// fly between them: slow ones that hang at every distance, quick ones that rise from the floor and cross behind the ball in the middle.
const float FOC = 1.6, NEAR = 2.2, SHARP = 5.0, FAR_ = 15.0;
const vec3 EYE = vec3(0.0, 1.0, 0.0);

vec3 ball(int k){ return k == 0 ? vec3(-1.35, 0.45, NEAR) : k == 1 ? vec3(0.0, 1.0, SHARP) : vec3(5.4, 1.6, FAR_); }
float size(int k){ return k == 0 ? 0.45 : k == 1 ? 1.0 : 1.6; }

#ifdef WF_VERTEX
void particle(int id, out vec2 p, out float radius, out vec3 light){
    vec3 h = hash33(vec3(id, 3.0, 1.0)), P;
    bool quick = id % 2 == 0;
    float a = fract(h.z + u_time * 0.7);
    if(quick) P = vec3(-3.0 + 6.0 * a, 0.2 + 5.6 * a * (1.0 - a) * (0.4 + 0.8 * h.x), SHARP + 1.4 + 0.6 * h.y);
    else P = vec3((h.x - 0.5) * 16.0, 0.1 + 2.6 * h.y, 1.6 + 16.0 * h.z * h.z);
    vec3 v = P - EYE;
    p = FOC * v.xy / v.z;
    radius = (quick ? 0.012 : 0.016) * FOC / v.z * 1.4;
    light = (quick ? vec3(3.0, 1.2, 0.3) : vec3(0.5, 1.4, 3.0)) * (id % 40 < 20 ? 1.0 : 0.0);
    wf_depth = v.z;
    wf_blur = defocus(v.z, SHARP, 0.05);
}
#else

vec4 scene(vec2 p, vec2 uv){
    vec3 rd = vec3(p / FOC, 1.0);
    float t = 1e5;
    vec3 c = vec3(0.02, 0.025, 0.05) + 0.05 * exp(-6.0 * abs(rd.y));
    if(rd.y < 0.0){
        t = -EYE.y / rd.y;
        vec2 q = EYE.xz + rd.xz * t;
        q.x -= 3.0 * u_time;                                         // the floor runs past, for "sweep"
        vec2 k = step(0.5, fract(q)), w = fwidth(q);
        c = mix(vec3(0.05), vec3(0.45), mix(abs(k.x - k.y), 0.5, smoothstep(0.3, 1.0, max(w.x, w.y)))) * exp(-0.05 * t);
        wf_sweep = vec2(3.0 * FOC / t, 0.0);
    }
    for(int k = 0; k < 3; k++){
        vec3 o = EYE - ball(k);
        float a = dot(rd, rd), b = dot(o, rd), e = b * b - a * (dot(o, o) - size(k) * size(k));
        if(e < 0.0) continue;
        float s = (-b - sqrt(e)) / a;
        if(s > t) continue;
        t = s;
        vec3 n = (o + rd * s) / size(k);
        c = (k == 0 ? vec3(0.7, 0.15, 0.1) : k == 1 ? vec3(0.5) : vec3(0.15, 0.6, 0.2)) * (0.08 + 0.9 * max(0.0, dot(n, normalize(vec3(0.5, 0.8, -0.4)))));
        c += 4.0 * smoothstep(0.992, 0.998, dot(reflect(normalize(rd), n), normalize(vec3(0.5, 0.8, -0.4))));
        c *= 0.6 + 0.4 * step(0.0, sin(18.0 * n.y));
        wf_sweep = vec2(0.0);
    }
    wf_depth = t;
    wf_blur = defocus(t, SHARP, 0.05);
    return vec4(c, 0.0);
}
#endif
