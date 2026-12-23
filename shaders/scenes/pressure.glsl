/* meta
{"title": "Pressure", "family": "abstract", "roles": ["pick"], "energy": 2, "mood": [0.6, 0.4], "demo_palette": "static",
 "cover": "world", "disc": [0, 0, 0.3], "rings": ["none"], "lens": ["focus"],
 "sim": {"size": [320, 232], "rate": 240},
 "ring_fx": {"shade": 0, "rays": 0, "dust": 0, "shock": 0, "rim": 0, "pulse": 0},
 "post": {"bloom": 0.6, "threshold": 0.9, "vignette": 0.45, "grain": 0.45, "punch": 0.3, "punch_impact": 0.5, "flash": 0.05, "ca": 0.1}}
*/
// Pressure. A pool of thick liquid metal on black glass, and the song presses on it from below. (Made anew after the owner's "so big and busy,
// needs a bit more viscosity": one pool in the middle of a dark room, and the metal is a real liquid, a simulation, see sim.glsl's syrup().)
//   the notes     lift it: nineteen places under the pool, the low ones in the middle and wide, the high ones round them and small. Each pushes as
//                 hard as its pitch is loud on this very frame; what it lifted leans into its neighbours and sinks back like honey.
//   a kick        heaves up the middle and lets the light on the metal swell. Only a drop sends a ring through the pool.
//   the waveform  is the lamp: a wire of light along the foot of the wall, 43 ms of the sound from side to side, and the metal mirrors it. It is as
//                 thick as the metal: it follows the sound within three frames, and flows.
//   a build-up    draws the pool together into one tight bead that trembles; the drop lets go of it and it spreads out, wider than it was.
//   the cover     hangs on the wall behind, out of focus, and lies in the metal as its reflection.
// The seed turns the places and the pool's outline.
//
// The simulation holds, a cell: x how high the metal stands over the pool's own shape, y how fast it rises, z how much of a note's heat is left in
// it, w how far the pool is spread (the same number in every cell). Its lowest row keeps how hard each place pushes.
const vec2 SPAN = vec2(4.6, 3.335);                                  // what the grid covers, the pool in its middle
const float WALL = 3.1;                                              // how far behind the pool's middle the wall stands
const int PLACES = 19;

float sq(float x){ return x * x; }
float bell(float x){ return exp(-x * x); }

// How far inside the pool's outline a place is, about; s: how far it is spread.
float inside(vec2 q, float s){
    vec2 e = q / vec2(1.52, 1.08);
    float k = length(e) + 1e-4, a = atan(e.y, e.x);
    float lobes = 0.075 * sin(2.0 * a + TAU * u_seed + 0.05 * u_time) + 0.055 * sin(3.0 * a + 17.0 * u_seed - 0.071 * u_time) + 0.03 * sin(5.0 * a + 5.0 * u_seed + 0.09 * u_time);
    return (s * (1.0 + lobes * smoothstep(0.62, 1.0, s)) - k) * length(q) / k;
}
// Place k: xy where, z how wide it lifts, w its pitch.
vec4 place(int k, float s){
    float ring_ = k == 0 ? 0.0 : k < 7 ? 1.0 : 2.0, n = ring_ == 1.0 ? float(k - 1) : float(k - 7);
    float a = ring_ == 1.0 ? TAU * n / 6.0 : TAU * n / 12.0 + 0.26;
    a += 2.4 * u_seed + 0.18 * (hash11(float(k) + 31.0 * u_seed) - 0.5);
    float r = ring_ * (ring_ == 1.0 ? 0.52 : 0.44) * (1.0 + 0.10 * (hash11(float(k) + 57.0) - 0.5));
    // neighbours are never neighbours in pitch: a melody walks about the pool
    float pitch = k == 0 ? 0.07 : ring_ == 1.0 ? 0.16 + 0.27 * fract(n * 5.0 / 6.0 + 0.09) : 0.44 + 0.46 * fract(n * 5.0 / 12.0 + 0.04);
    return vec4(vec2(cos(a), sin(a)) * r * vec2(1.42, 1.0) * s, k == 0 ? 0.36 : ring_ == 1.0 ? 0.245 : 0.185, pitch);
}

const float WIRE = 24.0;                                            // the lowest row's cells from here on are the wire: y where it is, z how fast it goes
#ifdef WF_SIM
// How loud a pitch is, against what is round it and against its own last moments, so that a loud part is not one level mass.
float level(float f){
    float now = max(specSoft(f, 0.0, 1.0), 0.94 * specSoft(f, 0.0075, 1.4)), about = specSoft(f, 0.03, 4.0);
    return pow(sat((now - 0.13) / 0.84 + 0.80 * (now - about)), 1.7);
}
// The sound wave at u (0..1, 43 ms from side to side), both channels, without its hiss: every sample of it under one smooth bell.
float swing(float u){
    float at = u * 1024.0 - 0.5, i = floor(at), s = 0.0;
    for(float k = -9.0; k <= 10.0; k++){
        float d = (at - i - k) * PI / 10.5;
        s += dot(texelFetch(u_wave, ivec2(clamp(i + k, 0.0, 1023.0), 0), 0).rg, vec2(0.5)) * (0.5 + 0.5 * cos(d)) * step(abs(d), PI);
    }
    return s / 10.5;
}
void tick(ivec2 c, out vec4 a, out vec4 b){
    b = vec4(0.0);
    vec4 was = cell(c);
    // the pool's width: drawn together slowly by a build-up, let go at once by the drop, wider for as long as it lasts
    float s = u_tick < 1.0 ? 1.0 : was.w, aim = (1.0 + 0.10 * u_drop + 0.10 * u_impact) * (1.0 - 0.40 * smoothstep(0.0, 1.0, u_build));
    s += (aim - s) * u_tick_dt * (aim > s ? 7.5 : 2.6);
    if(c.y == 0){                                                    // how hard the places push: at once up, and it lets go in a third of a second
        a = vec4(0.0, 0.0, 0.0, s);
        if(c.x >= int(WIRE)){
            float to = 1.8 * swing((float(c.x) - WIRE) / (u_sim_size.x - WIRE - 1.0));
            float round_ = cell(ivec2(max(c.x - 1, int(WIRE)), 0)).y + cell(ivec2(c.x + 1, 0)).y - 2.0 * was.y;          // it is stiff: no fine ripple stays on it
            a.z = (to - was.y) / 0.045 + 75.0 * round_;
            a.y = was.y + u_tick_dt * a.z;
            return;
        }
        if(c.x >= PLACES) return;
        float l = level(place(c.x, 1.0).w) * (0.55 + 0.45 * smoothstep(0.05, 0.55, u_energy));
        if(c.x == 0) l = max(l, u_kick * (0.35 + 0.65 * u_big));
        a.x = max(l * (1.0 - 0.85 * u_build), was.x * exp(-u_tick_dt / 0.34));
        return;
    }
    vec2 q = ((vec2(c) + 0.5) * u_sim_size.zw - 0.5) * SPAN;
    float in_ = inside(q, s), room = smoothstep(0.03, 0.34, in_);
    if(in_ < -0.12){ a = vec4(0.0, 0.0, 0.0, s); return; }
    float want = 0.0, loud = 0.0, tall = mix(0.60, 0.92, max(u_drop, 0.8 * u_impact)) * (0.80 + 0.20 * u_energy);
    for(int k = 0; k < PLACES; k++){
        vec4 p = place(k, s);
        float d = length(q - p.xy) / p.z;
        if(d > 2.0) continue;
        float l = cell(ivec2(k, 0)).x, lift = l * exp(-pow(d, 2.8)) * (k == 0 ? 0.62 : k < 7 ? 0.86 : 0.70);          // a finger's round tip from below
        want = max(want, lift * tall);
        loud = max(loud, lift * l);
    }
    // the drop: one ring, from the middle to the rim
    float r = length(q / vec2(1.42, 1.0)), age = u_drop_age + u_late;
    if(age < 1.4) want = max(want, 0.46 * exp(-1.9 * age) * bell((r - 0.10 - 1.25 * age) / 0.17));
    want *= room;
    float push = 640.0 * max(want - was.x, 0.0) - 60.0 * was.x * (1.0 - room);
    push += 26.0 * u_build * u_build * sin(41.0 * u_time + 9.0 * r) * room * bell(r / 0.6);          // the bead trembles
    vec2 h = syrup(c, 50.0, 70.0, 2.6, 25.0, push);                    // honey: a hill is there within three frames and takes a second to go
    a = vec4(h, max(was.z * exp(-u_tick_dt / 0.7), loud * smoothstep(0.30, 0.85, loud)), s);
}
#else

const float FOC = 2.75;
float S, T;                                                          // how far it is spread, and how thick it lies: it is always as much metal
vec3 GLOW;                                                           // the cover's light on the wall round it

float lies(float d){ float e = 0.55 * T + 0.09, k = clamp(d / e, 0.0, 1.0); return T * sqrt(k * (2.0 - k)); }     // the pool at rest: a round rim, level inside
float height(vec2 q){                                                // for the ray's way
    float d = inside(q, S);
    if(d <= 0.0) return 0.0;
    vec2 h = held(q / SPAN + 0.5).xy;
    return max(lies(d) + (h.x + h.y * u_ahead) * smoothstep(0.0, 0.12, d), 0.0);
}
vec3 normal(vec2 q){                                                 // for the light: no cell of the grid shows
    vec4 w = swell(q / SPAN + 0.5);
    const float e = 0.006;
    float d = inside(q, S), m = smoothstep(0.0, 0.12, d);
    vec2 g = vec2(lies(inside(q + vec2(e, 0.0), S)) - lies(inside(q - vec2(e, 0.0), S)), lies(inside(q + vec2(0.0, e), S)) - lies(inside(q - vec2(0.0, e), S))) / (2.0 * e);
    return normalize(vec3(-(g.x + m * w.y / SPAN.x), 1.0, -(g.y + m * w.z / SPAN.y)));
}

// ---- the room
vec3 even(vec3 c){ return c / max(0.04, 0.75 * max(c.r, max(c.g, c.b)) + 0.4 * luma(c)); }
float pane(vec2 q, vec2 half_, float soft){ vec2 e = smoothstep(half_ + soft, half_ - soft, abs(q)); return e.x * e.y; }
const vec2 HUNG = vec2(0.0, 1.98);                                   // the cover's middle on the wall
const float WIDE = 1.22;

// The wire at u (0..1 along it): x how far it swings, y how steep it is there (per 1 of u). It is the sound wave drawn through the same thick stuff: each place of
// it follows the wave within three frames and never jumps, so it flows (the wave itself, a new one every frame, twitched).
vec2 thread(float u){
    float n = u_sim_size.x - WIRE, g = clamp(u, 0.0, 1.0) * (n - 1.0), i = floor(g), f = g - i, e = 1.0 - f;
    vec4 w = vec4(e * e * e / 6.0, 2.0 / 3.0 - 0.5 * f * f * (2.0 - f), 2.0 / 3.0 - 0.5 * e * e * (2.0 - e), f * f * f / 6.0), d = vec4(-0.5 * e * e, 0.5 * f * (3.0 * f - 4.0), 0.0, 0.5 * f * f);
    d.z = -(d.x + d.y + d.w);
    vec2 s = vec2(0.0);
    for(int k = 0; k < 4; k++){
        vec4 c = cell(ivec2(int(clamp(WIRE + i + float(k) - 1.0, WIRE, u_sim_size.x - 1.0)), 0));
        s += (c.y + c.z * u_ahead) * vec2(w[k], d[k] * (n - 1.0));
    }
    return s;
}
vec3 wall(vec2 w, float blur){                                       // blur: how much of the wall one look takes in
    vec2 q = (w - HUNG) / WIDE;
    float in_ = pane(q, vec2(1.0), 0.02 + blur / WIDE);
    vec3 art = art_cap(art_soft(0.5 + 0.482 * clamp(q, -1.0, 1.0), clamp(log2(1.0 + 1024.0 * 0.5 * blur / WIDE), 0.6, 8.0)) * art_gain(0.11), 0.95);
    vec3 c = C_BG * 0.012 + art * in_ * (0.55 + 0.30 * u_energy + 0.62 * u_drop + 0.30 * u_kick * u_big) * (1.0 - 0.45 * u_build);
    c += GLOW * (1.0 + 1.6 * u_drop) * exp(-1.6 * length(max(abs(w - HUNG) - WIDE, 0.0))) * (1.0 - in_);                                           // its light on the wall
    float u = 0.5 + w.x / 7.2, end = smoothstep(3.5, 1.4, abs(w.x));
    vec2 wv = thread(u) * 0.30 * (0.45 + 0.55 * u_energy) * (1.0 - 0.5 * u_build) * smoothstep(0.0, 0.14, u) * smoothstep(1.0, 0.86, u);
    float dy = (w.y - 0.30 - wv.x) / sqrt(1.0 + sq(wv.y / 7.2)), thin = 0.011 + 0.75 * blur;
    vec3 tint = mix(even(C_MID), even(C_HI), smoothstep(-1.6, 1.6, w.x));
    return c + end * (mix(tint, even(C_HOT), 0.55) * 5.5 * bell(dy / thin) * 0.011 / thin + tint * 0.16 * glow(w.y - 0.30, 0.11 + blur)) * (0.50 + 0.45 * u_level + 0.55 * u_drop + 0.7 * u_kick * u_big);
}
// The lamps a ray from P sees beside the wall: two tall soft ones at our sides, a broad one overhead.
vec3 lamps(vec3 P, vec3 r, float blur){
    float beat = 0.55 + 0.30 * u_energy + 0.45 * u_drop + 0.55 * u_kick * (0.3 + 0.7 * u_big);
    vec3 q = P + r * ((4.6 - P.x * sign(r.x)) / max(abs(r.x), 1e-3));
    float side = pane(vec2(q.z + 0.4, abs(q.y) - 2.1), vec2(1.15, 1.35), 0.55 + 2.0 * blur) * (q.y < 0.0 ? 0.25 : 1.0);
    vec3 c = (r.x < 0.0 ? even(C_MID) : even(C_HI)) * 0.95 * beat * side * smoothstep(0.02, 0.2, abs(r.x));
    q = P + r * ((4.4 - P.y) / max(r.y, 1e-3));
    return c + mix(even(C_HOT), vec3(1.0), 0.35) * 0.95 * beat * pane(q.xz - vec2(0.0, -2.3), vec2(1.7, 0.62), 0.5 + 2.0 * blur) * smoothstep(0.02, 0.05, r.y);
}

// Where a ray meets the metal, or -1.
float meets(vec3 o, vec3 d, float top){
    float t0 = d.y < 0.0 ? max((top - o.y) / d.y, 0.0) : 0.0, t1 = d.y < 0.0 ? -o.y / d.y : (top - o.y) / max(d.y, 1e-4);
    float t = t0, was = t0;
    for(int k = 0; k < 90 && t < t1; k++){
        vec3 p = o + d * t;
        float h = height(p.xz), gap = p.y - h;
        if(h > 0.0 && gap < 0.0){
            float a = was, b = t;
            for(int j = 0; j < 9; j++){ float m = 0.5 * (a + b); vec3 q = o + d * m; if(q.y < height(q.xz)) b = m; else a = m; }
            return b;
        }
        was = t;
        t += clamp(0.30 * gap, 0.006, 0.16);
    }
    return -1.0;
}

vec4 scene(vec2 p, vec2 uv){
    S = held(vec2(0.5)).w;
    if(S < 0.1) S = 1.0;
    T = min(0.125 / (S * S), 0.42);
    GLOW = 0.10 * art_soft(vec2(0.5), 7.5) * art_gain(0.11);
    // we stand before it, low, and lean a little from side to side
    float lean_ = sin(0.081 * u_time + TAU * u_seed) * smoothstep(0.0, 8.0, u_time);
    vec3 eye = vec3(0.62 * lean_, 1.62 + 0.14 * sin(0.057 * u_time + 2.0), -5.5), to = vec3(0.0, 0.86, 0.0);
    vec3 rd = ray(p, eye, to, 0.0, FOC), P = eye, back = vec3(0.0);
    float px = 1.0 / (FOC * u_res.y * 0.5), top = T + 1.15, focus = length(eye - vec3(0.0, 0.2, -0.45)), foot = -eye.y / min(rd.y, -1e-4), end = (WALL - eye.z) / rd.z;
    // One way, whatever it meets: the metal, or first the glass, which mirrors the metal and the room; and in the metal the room.
    float gain = 1.0, blur = 0.0, way = 0.0, t = meets(eye, rd, top), far_ = t;
    bool glass = t < 0.0 && foot < end;
    if(glass){
        P = eye + rd * foot;
        far_ = way = foot;
        rd.y = -rd.y;
        gain = 2.2 * (0.045 + 0.70 * pow(1.0 - rd.y, 5.0)) * (1.0 - 0.75 * exp(-max(-inside(P.xz, S), 0.0) / 0.05));
        blur = 0.03;
        t = meets(P + rd * 0.004, rd, top);
    } else if(t < 0.0) far_ = end;
    vec3 col = vec3(0.0);
    if(t > 0.0){
        P += rd * t;
        way += t;
        vec3 n = normal(P.xz);
        if(dot(n, rd) > -0.02) n = normalize(n - rd * (dot(n, rd) + 0.02));
        float facing = sat(-dot(rd, n));
        // a loud note's heat, deep in the hill it made
        float hot = held(P.xz / SPAN + 0.5).z;
        col = gain * mix(even(C_MID), even(C_HI), smoothstep(-0.8, 0.8, P.x)) * hot * hot * (0.05 + 1.7 * pow(facing, 3.0)) * (0.5 + 0.6 * u_drop);
        // how much of the room a pixel holds: by how much the metal turns within it
        vec2 step_ = rd.xz * (px * way / max(facing, 0.12));
        blur = 0.012 + min(1.1 * length(normal(P.xz + 0.5 * step_) - normal(P.xz - 0.5 * step_)), 0.35);
        rd = reflect(rd, n);
        // where the metal itself stands higher that way it hides the room, and is as dark as it is
        float clear_ = 1.0, s = 0.02;
        for(int k = 0; k < 12; k++){
            vec3 q = P + rd * s;
            if(q.y > top || q.y < 0.0) break;
            clear_ = min(clear_, 0.5 + 5.0 * (q.y - height(q.xz)) / s);
            s *= 1.45;
        }
        clear_ = smoothstep(0.0, 1.0, clear_);
        vec3 skin = mix(vec3(1.0), even(C_MID), 0.10) * (0.66 + 0.34 * pow(1.0 - facing, 5.0));
        col += gain * skin * (1.0 - clear_) * 0.05 * even(C_MID);
        gain *= clear_;
        col += gain * skin * lamps(P, rd, blur);
        P += n * 0.003;
    }
    if(rd.z > 0.02){                                                 // the wall, straight or in what mirrors it
        float s = (WALL - P.z) / rd.z;
        vec2 w = P.xy + rd.xy * s;
        if(w.y < 0.0) gain *= 0.22;                                  // the glass gives it back, dimmer
        if(abs(w.y) < 6.0) col += gain * wall(vec2(w.x, abs(w.y)), blur * s + px * (way + s));
    }
    wf_blur = defocus(far_, focus, 0.026);
    return vec4(max(col, 0.0), 0.0);
}
#endif
