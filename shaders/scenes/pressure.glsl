/* meta
{"title": "Pressure", "family": "abstract", "roles": ["pick"], "energy": 2, "mood": [0.6, 0.4], "demo_palette": "static",
 "cover": "world", "disc": [0, 0, 0.3], "rings": ["none"], "lens": ["focus"],
 "sim": {"size": [500, 140], "rate": 240},
 "ring_fx": {"shade": 0, "rays": 0, "dust": 0, "shock": 0, "rim": 0, "pulse": 0},
 "post": {"bloom": 0.6, "threshold": 0.9, "vignette": 0.45, "grain": 0.45, "punch": 0.3, "punch_impact": 0.5, "flash": 0.05, "ca": 0.1}}
*/
// Pressure. A long bar of thick liquid metal on black glass, from side to side of the picture, and the song presses on it from below. (It was a round
// pool. The owner: "is good, but lean into the horizontal rather than circle".) The metal is a real liquid, a simulation, see sim.glsl's syrup().
//   the notes     lift it: twenty-three places in a row under the bar, the low ones in the middle and wide, the high ones toward both ends and small, so
//                 what stands up is a range of hills along the horizon. Each pushes as hard as its pitch is loud on this very frame; what it lifted
//                 leans into its neighbours and sinks back like honey. In a loud part, in a drop and under a kick they rise about twice as high as in a
//                 calm one (the owner: "needs about 2x more range/height to express itself during drops and loud portions and kicks"), the peaks only: what
//                 lies between them stays low.
//   a kick        heaves up the middle and lets the light on the metal swell. A drop sends one swell from the middle out to both ends.
//   the waveform  is the lamp: a wire of light along the foot of the wall, 43 ms of the sound from side to side, and the metal mirrors it. It is as
//                 thick as the metal: it follows the sound within three frames, and flows.
//   a build-up    draws the bar together into a thin, tight rod that trembles like a string; the drop lets go of it and it spreads out, wider than it was.
//   the cover     hangs on the wall behind, out of focus, its light running out along the wall to both sides, and lies in the metal as its reflection.
// The seed turns the places and the bar's outline.
//
// The simulation holds, a cell: x how high the metal stands over the bar's own shape, y how fast it rises, z how much of a note's heat is left in
// it, w how far the bar is spread (the same number in every cell). Its lowest row keeps how hard each place pushes.
const vec2 SPAN = vec2(7.2, 2.016);                                  // what the grid covers, the bar in its middle
const float WALL = 3.1;                                              // how far behind the bar's middle the wall stands
const int PLACES = 23;

float sq(float x){ return x * x; }
float bell(float x){ return exp(-x * x); }

// How far inside the bar's outline a place is, about; s: how far it is spread (1 at rest). A long, blunt lens, its sides never quite straight.
vec2 size(float s){ return vec2(3.04 * (0.88 + 0.12 * s), 0.61 * s); }
float inside(vec2 q, float s){
    vec2 L = size(s);
    float loose = smoothstep(0.55, 1.0, s);
    L.y *= 1.0 + loose * (0.100 * sin(1.9 * q.x + TAU * u_seed + 0.05 * u_time) + 0.075 * sin(3.3 * q.x + 17.0 * u_seed - 0.071 * u_time));
    q.y += loose * 0.025 * sin(1.25 * q.x + 5.0 * u_seed + 0.063 * u_time);
    vec2 e = abs(q) / L, e2 = pow(e + 1e-5, vec2(1.6));
    float k = pow(dot(e2, e), 1.0 / 2.6), far_ = length(e2 / L) / pow(max(k, 1e-4), 1.6);
    return (1.0 - k) / max(far_, 1.0 / L.x);
}
// Place k: xy where, z how wide it lifts, w its pitch.
vec4 place(int k, float s){
    float n = float(k) - 11.0, side = n < 0.0 ? 0.5 : 0.0, t = abs(n) / 11.0;
    vec2 h = hash22(vec2(float(k) + 31.0 * u_seed, 57.0)) - 0.5;
    float x = sign(n) * 2.70 * t * (1.36 - 0.36 * t), gap = 2.70 * (1.36 - 0.72 * t) / 11.0;
    // (one hill nearer, the next farther off; and the two sides take turns at the pitches, so neither is the other's mirror image)
    float z = (mod(n, 2.0) < 0.5 ? -0.085 : 0.115) * (1.0 - 0.45 * t) + 0.05 * h.y;
    return vec4((x + 0.30 * gap * h.x) * mix(0.9, 1.0, s), z * s, k == 11 ? 0.33 : 0.055 + 0.62 * gap, 0.065 + 0.83 * pow((abs(n) + side) / 11.5, 0.88));
}

const float WIRE = 32.0;                                            // the lowest row's cells from here on are the wire: y where it is, z how fast it goes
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
    // the bar's width: drawn together slowly by a build-up, let go at once by the drop, wider for as long as it lasts
    float s = u_tick < 1.0 ? 1.0 : was.w, aim = (1.0 + 0.12 * u_drop + 0.12 * u_impact) * (1.0 - 0.70 * smoothstep(0.0, 1.0, u_build));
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
        float l = level(place(c.x, 1.0).w) * (0.72 + 0.28 * smoothstep(0.05, 0.55, u_energy));
        if(c.x == 11) l = max(l, u_kick * (0.35 + 0.65 * u_big));
        a.x = max(l * (1.0 - 0.85 * u_build), was.x * exp(-u_tick_dt / 0.34));
        return;
    }
    vec2 q = ((vec2(c) + 0.5) * u_sim_size.zw - 0.5) * SPAN;
    float in_ = inside(q, s), room = smoothstep(0.02, 0.30, in_);
    if(in_ < -0.12){ a = vec4(0.0, 0.0, 0.0, s); return; }
    // how loud the song is says how high it may rise: twice as high in a loud part, a drop or under a kick as in a calm one
    float more = max(max(u_drop, 0.8 * u_impact), smoothstep(0.42, 0.82, u_energy)), want = 0.0, loud = 0.0, tall = mix(0.62, 2.35, more);
    for(int k = 0; k < PLACES; k++){
        vec4 p = place(k, s);
        float d = length((q - p.xy) * vec2(0.86, 1.0)) / (p.z * (1.0 + 0.16 * more));               // (longer than it is deep, and what stands higher stands broader)
        if(d > 2.4) continue;
        float l = cell(ivec2(k, 0)).x, lift = l * exp(-1.15 * pow(d, 1.55)) * (k == 11 ? 0.62 : 0.88 - 0.26 * abs(float(k) - 11.0) / 11.0);          // a finger's round tip from below
        // the height is the peaks': what is low between them stays low. The middle ones, before the cover, a little less than those to the sides
        want = max(want, pow(lift, 1.0 + 0.55 * more) * (k == 11 ? max(tall, 1.24) : tall * mix(0.94, 1.22, abs(float(k) - 11.0) / 11.0)));
        loud = max(loud, lift * l);
    }
    // the drop: one swell, from the middle out to both ends
    float r = abs(q.x), age = u_drop_age + u_late;
    if(age < 1.6) want = max(want, 0.62 * exp(-1.3 * age) * bell((r - 0.10 - 2.7 * age) / 0.21));
    want = 1.95 * tanh(want / 1.95) * room;                          // (and nothing stands before the whole cover)
    float push = 640.0 * max(want - was.x, 0.0) - 60.0 * was.x * (1.0 - room);
    push += 30.0 * u_build * u_build * sin(41.0 * u_time) * sin(5.2 * q.x + 1.3) * room;                // the rod trembles, a string held at both ends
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
const float WIDE = 1.22, LONG = 10.6;                                // its half width; how long the wire is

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
    // its light on the wall: round it, and out to both sides as far as the picture goes, each height in what colours the cover has there
    vec2 off = max(abs(w - HUNG) - WIDE, 0.0);
    vec3 band = art_cap(art_soft(vec2(0.5 + 0.40 * clamp(q.x, -1.0, 1.0), 0.5 + 0.46 * clamp(q.y, -1.0, 1.0)), 5.6) * art_gain(0.11), 0.6);
    c += (GLOW * exp(-1.6 * length(off)) + 0.30 * band * exp(-0.52 * off.x - 2.6 * off.y)) * (1.0 + 1.3 * u_drop) * (1.0 - 0.5 * u_build) * (1.0 - in_);
    float u = 0.5 + w.x / LONG, end = smoothstep(0.50, 0.30, abs(w.x) / LONG);
    vec2 wv = thread(u) * 0.30 * (0.45 + 0.55 * u_energy) * (1.0 - 0.5 * u_build) * smoothstep(0.0, 0.14, u) * smoothstep(1.0, 0.86, u);
    float dy = (w.y - 0.30 - wv.x) / sqrt(1.0 + sq(wv.y / LONG)), thin = 0.011 + 0.75 * blur;
    vec3 tint = mix(even(C_MID), even(C_HI), smoothstep(-2.6, 2.6, w.x));
    return c + end * (mix(tint, even(C_HOT), 0.55) * 5.5 * bell(dy / thin) * 0.011 / thin + tint * 0.16 * glow(w.y - 0.30, 0.11 + blur)) * (0.50 + 0.45 * u_level + 0.55 * u_drop + 0.7 * u_kick * u_big);
}
// The lamps a ray from P sees beside the wall: two tall soft ones at our sides, a long one overhead, as long as the bar.
vec3 lamps(vec3 P, vec3 r, float blur){
    float beat = 0.55 + 0.30 * u_energy + 0.45 * u_drop + 0.55 * u_kick * (0.3 + 0.7 * u_big);
    vec3 q = P + r * ((6.2 - P.x * sign(r.x)) / max(abs(r.x), 1e-3));
    float side = pane(vec2(q.z + 0.4, abs(q.y) - 2.1), vec2(1.15, 1.35), 0.55 + 2.0 * blur) * (q.y < 0.0 ? 0.25 : 1.0);
    vec3 c = (r.x < 0.0 ? even(C_MID) : even(C_HI)) * 0.95 * beat * side * smoothstep(0.02, 0.2, abs(r.x));
    q = P + r * ((4.4 - P.y) / max(r.y, 1e-3));
    vec3 white = mix(even(C_HOT), vec3(1.0), 0.35);
    // the cover's light on the ceiling, large and soft, brightest near the wall: the bar's long side, which leans toward us, has its colours from there
    vec2 at = 0.5 + vec2(0.105 * q.x, 0.15 * (1.2 - q.z));
    vec3 sky = art_cap(art_soft(at, clamp(3.6 + 6.0 * blur, 3.6, 7.0)) * art_gain(0.11), 0.7);
    c += sky * (0.28 + 0.17 * u_energy + 0.30 * u_drop + 0.22 * u_kick * u_big) * (1.0 - 0.45 * u_build) * smoothstep(-1.9, 1.6, q.z) * smoothstep(6.5, 3.5, q.z) * smoothstep(5.2, 2.6, abs(q.x)) * smoothstep(0.02, 0.10, r.y);
    // (as long as the bar, and seen from right under it only, as one behind a grid is: a glint on each hill, a line along the rim)
    // (a white line with the song's colours about it: a wide slope that mirrors it has a sheen of them, not a white patch)
    float at_ = q.z + 2.3;
    vec3 about = mix(even(C_MID), even(C_HI), smoothstep(-1.6, 1.6, q.x)) * 0.30 * bell(at_ / (0.46 + 1.3 * blur));
    c += (white * 1.15 * bell(at_ / (0.15 + 1.3 * blur)) * 0.15 / (0.15 + 0.5 * blur) + about) * beat * smoothstep(2.1 + blur, 0.7, abs(q.x - P.x)) * smoothstep(0.02, 0.05, r.y);
    return c + mix(even(C_MID), even(C_HI), 0.5 + 0.5 * r.x) * (0.007 + 0.022 * beat * sq(sat(0.5 - 0.5 * r.z)) * sat(0.4 + r.y));     // and the dark of the room behind us is not quite dark
}

// Where a ray meets the metal, or -1.
float meets(vec3 o, vec3 d, float top){
    float t0 = d.y < 0.0 ? max((top - o.y) / d.y, 0.0) : 0.0, t1 = d.y < 0.0 ? -o.y / d.y : (top - o.y) / max(d.y, 1e-4);
    float t = t0, was = t0;
    for(int k = 0; k < 150 && t < t1; k++){
        vec3 p = o + d * t;
        float h = height(p.xz), gap = p.y - h;
        if(h > 0.0 && gap < 0.0){
            float a = was, b = t;
            for(int j = 0; j < 9; j++){ float m = 0.5 * (a + b); vec3 q = o + d * m; if(q.y < height(q.xz)) b = m; else a = m; }
            return b;
        }
        was = t;
        t += clamp(0.19 * gap, 0.006, 0.20);
    }
    return -1.0;
}

vec4 scene(vec2 p, vec2 uv){
    S = held(vec2(0.5)).w;
    if(S < 0.1) S = 1.0;
    T = min(0.130 / pow(S, 1.1), 0.165);
    GLOW = 0.10 * art_soft(vec2(0.5), 7.5) * art_gain(0.11);
    // we stand before it, low, and lean a little from side to side
    float lean_ = sin(0.081 * u_time + TAU * u_seed) * smoothstep(0.0, 8.0, u_time);
    vec3 eye = vec3(1.05 * lean_, 1.66 + 0.16 * sin(0.057 * u_time + 2.0), -5.6), to = vec3(eye.x, 0.90, 0.0), fwd = normalize(to - eye);
    p.x -= FOC * eye.x / dot(vec3(eye.x, 0.1, 0.0) - eye, fwd);      // (the bar stays level and in the middle, and the wall goes by behind it)
    vec3 rd = ray(p, eye, to, 0.0, FOC), P = eye, back = vec3(0.0);
    float px = 1.0 / (FOC * u_res.y * 0.5), top = T + 2.05, focus = dot(vec3(0.0, 0.2, -0.30) - eye, fwd), level_ = dot(rd, fwd), foot = -eye.y / min(rd.y, -1e-4), end = (WALL - eye.z) / rd.z;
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
    bool metal = t > 0.0;
    if(metal){
        P += rd * t;
        way += t;
        vec3 n = normal(P.xz);
        if(dot(n, rd) > -0.02) n = normalize(n - rd * (dot(n, rd) + 0.02));
        float facing = sat(-dot(rd, n));
        // a loud note's heat, deep in the hill it made
        float hot = held(P.xz / SPAN + 0.5).z;
        col = gain * mix(even(C_MID), even(C_HI), smoothstep(-1.8, 1.8, P.x)) * hot * hot * (0.05 + 1.7 * pow(facing, 3.0)) * (0.5 + 0.6 * u_drop);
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
        else if(metal) w.y = 0.30 + max(w.y - 0.30, 0.0) * 1.75 + min(w.y - 0.30, 0.0);          // (the metal's level top has the cover's middle in it, not its foot)
        if(abs(w.y) < 6.0) col += gain * wall(vec2(w.x, abs(w.y)), blur * s + px * (way + s));
    }
    wf_blur = defocus(far_ * level_, focus, 0.026);
    return vec4(max(col, 0.0), 0.0);
}
#endif
