/* meta
{"title": "Volcano", "family": "nature", "roles": ["pick"], "energy": 3, "mood": [0.72, 0.30],
 "demo_palette": "ember", "affinity": ["volcano", "lava", "eruption", "magma", "crater"],
 "cover": "world", "disc": [0.72, 0.36, 0.22], "rings": ["none"], "particles": 420000,
 "lens": ["depth", "focus", "streaks"], "sim": {"size": [512, 40], "rate": 240, "fields": 2},
 "clock": [0.45, 0.0, 1.35], "hit_soft": 0.3, "ring_soft": 0.6,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.0, "rim": 0.0, "pulse": 0.0},
 "post": {"bloom": 0.72, "threshold": 0.78, "vignette": 0.52, "ca": 0.08, "grain": 0.28, "punch": 0.14, "punch_impact": 0.35, "flash": 0.06}}
*/
// Volcano. A great mountain erupts at night, far off across the sea, seen from between the pines of the near shore. The cover is the moon.
//
// After jaserand-1985's look of that name (their fork of WaveForm): the rivers that are the notes, the lava that sinks before a drop, the drop that is
// the eruption and the lightning in it are their idea. Made anew twice for the owner, and a third time after "the volcano also somehow looks small
// still, like the scale is way off. Needs more lava in the explosions, needs to look more cinematic and epic and realistic like a real volcano", "not
// seeing any lightning strikes", "the kicks affecting the particles is a little jarring, since it looks like they teleport a bit".
//
// What the song does here:
//   the notes      are the rivers of lava, each with a pitch of its own. A note lets hot rock out at the crater, and that creeps down its gully, slower the
//                  lower it is: what glows on the mountain is the last minute of the song, the newest at the top.
//   its loudness   is the fountain of lava in the crater: every clot is thrown as high as the song was loud when it left, falls back on the slopes, rolls and
//                  goes out there. The light on the slopes, on the ash and in the sky is the song's level now.
//   a kick         throws a sheaf of lava of its own, as much and as high as it is heavy.
//   a build-up     lets the lava sink: nothing more comes over the lip, and the rivers go dark from the top.
//   a drop         is the eruption: lava thrown higher than the mountain's upper half, jet after jet, bombs that draw their arcs and burst on the slopes,
//                  every river full, and a column of ash that climbs out of the picture, lit from below by the fire. Its heavy beats are lightning: bolts
//                  that branch through the ash and strike the summit and the flanks. When it is over the ash thins for half a minute.
//   the song's way is the moon: it rises out of the haze at the beginning and stands high at the end, and we go slowly along the shore.
//   the seed       says on which side the mountain stands, how its gullies run and what stars there are.
//
// How large it is comes from small things: a unit is some 600 m, so the mountain is 3400 m high and 7 km off. Its slopes are long and grow gentle, its gullies
// are many, clots of lava are a pixel or two and take four seconds to fall, lava is a thread and creeps, there are the lights of houses along the
// shore, the sea has only the finest ripples, and air lies between.
//
// The mountain is a height over the ground (height), met by walking the ray (land). The ash is a volume of billows with the burning jet in it, the low
// cloud another. Everything that flies has its whole way worked out from its launch (thrown), and what the song did at that launch is read from a
// row of the simulation that keeps the last eight seconds, so nothing in the air ever changes its way because the song goes on.
// The simulation: row 0 the memory (cell 0: how much of an eruption stands, how far its billows have come up, how strong the fountain is, the fire's light;
// cell 1: the level and the kick, smooth); row 1 the launches, a cell each sixtieth of a second; rows 3 to 36 the rivers.

const float FOC = 1.75, HZ = -0.47, EYE = 0.17;                      // the lens, where the horizon stands in the picture, how high over the water we are
const vec3 AT = vec3(-0.72, 0.0, 12.0);                              // the mountain's middle
const vec2 OVAL = vec2(1.0, 1.42);                                   // it is longer along the coast than toward us
const float TOP = 6.20, RIM = 0.38, FOOT = 11.8;
const float RIVERS = 34.0, LONG = 9.0;                               // how many gullies round it; how far down their cells go
const float SLOTS = 512.0;                                           // launches kept
const float PULL = 1.15;                                             // what a rock falls by: large things fall slowly
const vec3 MOONWAY = vec3(0.84, 0.42, -0.34);                        // where the moonlight on the ground comes from

float sq(float x){ return x * x; }
float bell(float x){ return exp(-x * x); }
float FLIP;                                                          // -1: the mountain stands on the right
float STANDS, RISEN, FOUNT, HEAT, NOW, BEAT;                         // the memory
vec3 EYEAT;

float within(){ return u_time - u_dt * round(u_time / u_dt); }       // this sub-sample's moment in its frame, seconds
float dropAge(){ return u_drop_age + within(); }

void setup(){
    FLIP = u_seed < 0.5 ? 1.0 : -1.0;
    vec4 m = texelFetch(u_sim, ivec2(0, 0), 0), k = texelFetch(u_sim, ivec2(1, 0), 0);
    STANDS = m.x; RISEN = m.y; FOUNT = m.z; HEAT = m.w; NOW = k.x / (1.0 + 0.32 * k.x); BEAT = k.y;
    float s = progress(), w = u_time;
    EYEAT = vec3(0.50 * cos(PI * s) + 0.10 * sin(0.051 * w + 2.0), EYE + 0.05 * sin(0.043 * w + 1.0), 1.10 * smoothstep(0.0, 1.0, s) - 0.35);
}

// ------------------------------------------------------------------------------------------------ colour
vec3 dye(vec3 c){ return c / max(0.03, 0.80 * max(c.r, max(c.g, c.b)) + 0.50 * luma(c)); }
// What glows, by its heat: 0 the last of it, 0.5 the look's own colour, 1 nearly white.
vec3 molten(float h){
    vec3 a = dye(C_MID), b = dye(mix(C_HI, C_MID, 0.30)), w = mix(dye(C_HOT), vec3(1.0), 0.22);
    vec3 c = mix(a * a * 0.22, a, smoothstep(0.06, 0.44, h));
    c = mix(c, b, smoothstep(0.42, 0.76, h));
    return mix(c, w, smoothstep(0.76, 1.12, h));
}
vec3 grey(vec3 c, float k){ return mix(c, vec3(luma(c)), k); }
vec3 night(){ return dye(mix(C_LOW, C_BG, 0.15) + 0.004); }
vec3 moonlight(){ return dye(mix(pow(textureLod(u_art, vec2(0.5), 20.0).rgb, vec3(2.2)) * u_has_art + 0.02, C_LOW, 0.36) + 0.05); }
vec3 spark_(){ return mix(vec3(0.70, 0.80, 1.0), night() / max(luma(night()), 0.05) * 0.75, 0.25); }                                // lightning

// ------------------------------------------------------------------------------------------------ the mountain
float cone(float r){
    float u = sat((r - RIM) / (FOOT - RIM));
    return r > RIM ? TOP * pow(1.0 - u, 2.15) : TOP - 0.55 * (1.0 - sq(r / RIM));
}
float round_at(float y){ return RIM + (FOOT - RIM) * (1.0 - pow(sat(y / TOP), 1.0 / 2.15)); }
float ridged(float n){ return 1.0 - abs(2.0 * n - 1.0); }
// Which gully a place lies in, and where across it: -0.5 .. 0.5. q: P * OVAL.
float gully(vec2 q, float r, out float i){
    vec2 d = q / max(r, 1e-3);
    float s = 13.0 * u_seed, w = 1.6 * tnoise(vec3(d * 1.4, r * 0.24 + s)) + (0.62 * tnoise(vec3(d * 3.1, r * 0.62 + s + 3.0)) + 0.22 * tnoise(vec3(d * 8.0, r * 1.7 + s))) * smoothstep(0.4, 1.8, r);
    float a = atan(q.y, q.x) / TAU * RIVERS + w;
    i = mod(floor(a), RIVERS);
    return fract(a) - 0.5;
}
float coast(float X){ return 4.60 + 0.85 * tnoise(vec3(X * 0.42, 3.0, 13.0 * u_seed)) + 0.22 * tnoise(vec3(X * 1.9, 8.0, 1.0)); }           // how far off the land begins (world z)
float ASK = -1e3, RILL, FINE;                                        // how high the one who asks stands; how deep in a gully the place lies; how rough it is there
float height(vec2 P, float fine){
    vec2 q = P * OVAL;
    float r = length(q), i, x = gully(q, r, i), base = cone(r), s = 13.0 * u_seed;
    vec2 d = q / max(r, 1e-3);
    float up = smoothstep(0.02, 1.10, base) * smoothstep(RIM * 0.8, 1.5, r), h = base;
    // spurs and hollows: no side is like another
    h += up * (0.60 * (tnoise(vec3(d * 1.7, 0.16 * r + s + 20.0)) - 0.5) * smoothstep(1.0, 4.5, r) + 0.34 * (tnoise(vec3(P * 0.42, 1.0 + s)) - 0.5));
    // gullies cut into gullies
    float g1 = ridged(tnoise(vec3(d * 5.2 + 0.30 * tnoise(vec3(P * 0.9, s)), 0.24 * r + s))), g2 = ridged(tnoise(vec3(d * 13.0, 0.50 * r + s + 4.0)));
    h -= up * (0.050 + 0.052 * min(r, 5.0)) * (0.62 * g1 * g1 + 0.38 * g2 * g2 - 0.30) + up * (0.026 + 0.020 * min(r, 5.0)) * (0.5 - pow(abs(2.0 * x), 1.2));
    RILL = max(g1 * g1, 0.8 * g2 * g2);
    // the lip is broken, and lowest toward us
    h += 0.16 * bell((r - RIM - 0.05) / 0.22) * (tnoise(vec3(P * 3.6, 2.0 + s)) - 0.50) - 0.17 * bell((d.x - 0.18) / 0.40) * step(d.y, 0.0) * bell((r - RIM) / 0.30);
    // an old vent on its side
    vec2 v = P - vec2(3.55, -2.3);
    float side = length(v);
    h += 0.34 * smoothstep(0.80, 0.12, side) - 0.16 * smoothstep(0.17, 0.03, side);
    FINE = 0.5;
    if(fine > 0.0 && ASK - h < 0.34){
        float g3 = ridged(tnoise(vec3(d * 31.0, 1.1 * r + s + 9.0))), g4 = ridged(tnoise(vec3(d * 70.0, 2.3 * r + s + 2.0)));
        h -= up * (0.052 * g3 * g3 + 0.024 * g4 * g4) * (0.5 + 0.22 * min(r, 4.0));
        vec4 c = textureLod(u_billow, vec3(P.x, 1.6 * h, P.y) * 0.31, 0.0), e = textureLod(u_billow, vec3(P.y, 1.8 * h, P.x) * 1.15 + 0.37, 0.0), f = textureLod(u_billow, vec3(P.x, 2.1 * h, P.y) * 4.1 + 0.71, 0.0);
        h += up * (0.110 * (0.5 - c.g) + 0.060 * (0.5 - c.b) + 0.034 * (0.5 - e.g) + 0.018 * (0.5 - e.b) + 0.010 * (0.5 - f.g)) + (1.0 - up) * 0.018 * (0.5 - e.g);
        RILL = max(RILL, 0.7 * g3 * g3);
        FINE = 0.40 * c.g + 0.32 * e.g + 0.28 * f.g;
    }
    float shore = P.y + AT.z - coast(P.x + AT.x);                    // and the sea begins
    return min(h, shore * (0.24 + 0.75 * smoothstep(0.3, 3.2, shore)) + 0.030 * smoothstep(0.0, 0.12, shore) - 0.012);
}

// ---- the rivers. Each has a row in the simulation: x its heat there, y how much lava lies there, z how loud its pitch is now.
float pitchOf(float i){ return mix(0.05, 0.85, fract(i * 0.618 + 0.13)); }
float widthOf(float i){ float h = hash11(i + 60.0 + 31.0 * u_seed); return 0.50 + 1.9 * h * h * h; }
float reachOf(float i){ float h = hash11(i + 40.0 + 31.0 * u_seed); return 0.9 + 8.0 * h * sqrt(h); }
float pace(float down){ return 0.17 * exp(-down / 4.2); }                                                                   // how fast it creeps, a second
float since(float down){ return 24.7 * exp(down / 4.2); }                                                                   // how long it has been on the way, but for a constant
vec4 river(float i, float down){ return held(vec2(sat(down / LONG), (3.5 + i) * u_sim_size.w)); }
// What the song did at a moment of the last eight seconds: x, y, z the strength of the fountain for low, middle and high clots, w 1 in a drop; and energy, level, how big.
ivec2 slot(float at){ return ivec2(int(mod(floor(at * 60.0 + 0.5), SLOTS)), 1); }

#ifdef WF_SIM
void tick(ivec2 c, out vec4 a, out vec4 b){
    a = cell(c); b = cell1(c);
    float dt = u_tick_dt, age = u_drop_age + u_late, calm = 1.0 - smoothstep(0.0, 0.5, u_build);
    if(c.y == 0){
        b = vec4(0.0);
        if(c.x == 0){
            vec4 m = u_tick < 0.5 ? vec4(0.0, 3.0, 0.3, 0.3) : a;
            float stands = u_drop * (0.66 + 0.34 * smoothstep(0.35, 0.85, u_big)), jet = (0.16 + 0.55 * sq(u_level) + 0.18 * u_energy) * calm + 0.80 * u_drop * (0.75 + 0.45 * exp(-max(age, 0.0) / 2.5) + 0.35 * sq(u_level));
            float heat = 0.16 + 0.10 * calm + 0.42 * sq(u_level) * calm + 0.22 * u_kick * (0.3 + 0.7 * u_big) + 0.80 * u_drop;
            m.x += dt * (stands > m.x ? 2.4 * (stands - m.x) : -0.075 * m.x);
            m.y += dt * (0.060 + 0.050 * u_energy + m.x * (0.17 + 1.15 * exp(-0.55 * min(age, 30.0))));
            m.z += dt * (jet - m.z) * (jet > m.z ? 9.0 : 2.6);
            m.w += dt * (heat - m.w) * (heat > m.w ? 16.0 : 3.2);
            a = m;
        } else if(c.x == 1){
            float now = 0.26 + 1.45 * u_level * u_level + 0.22 * u_level, beat = u_kick * (0.42 + 0.58 * u_big);
            a.x += dt * (now + 1.10 * beat - a.x) * (now + 1.10 * beat > a.x ? 30.0 : 8.0);
            a.y += dt * (beat - a.y) * (beat > a.y ? 24.0 : 5.0);     // a kick swells and sinks: it never snaps
        } else a = vec4(0.0);
        return;
    }
    if(c.y == 1){                                                    // the launches: written once, and then only read
        if(c != slot(u_time)) return;
        vec3 l = vec3(specSoft(0.10, 0.0, 2.4), specSoft(0.33, 0.0, 2.4), specSoft(0.60, 0.0, 2.4));
        a = vec4((0.16 + 0.95 * l * l) * (0.40 + 0.60 * u_energy) * calm, u_drop);
        b = vec4(u_energy, u_level, u_big, calm);
        return;
    }
    b = vec4(0.0);
    if(c.y < 3 || c.y >= 3 + int(RIVERS)){ a = vec4(0.0); return; }
    float i = float(c.y - 3), down = (float(c.x) + 0.5) * u_sim_size.z * LONG, f = pitchOf(i);
    vec4 m = a, up = cell(c - ivec2(1, 0));
    if(u_tick < 0.5){ a = vec4(0.50 * exp(-0.16 * down), smoothstep(0.85, 0.60, down / reachOf(i)), 0.0, 0.0); return; }
    float now = max(specSoft(f, 0.0, 1.2), 0.94 * specSoft(f, 0.0075, 1.6)), about = specSoft(f, 0.06, 4.5), l = sat((now - 0.14) / 0.74 + 0.7 * (now - about));
    float flows = (0.45 + 0.55 * smoothstep(0.05, 0.60, u_energy)) * (1.0 - smoothstep(0.02, 0.45, u_build));
    a.z = m.z + dt * (l - m.z) * (l > m.z ? 18.0 : 2.2);
    if(c.x == 0) up = vec4(flows * (0.26 + 0.85 * sq(a.z) + 0.45 * u_drop), flows, 0.0, 0.0);
    float v = pace(down) * (1.0 + 1.6 * u_drop * exp(-age / 7.0)) / (LONG * u_sim_size.z);
    a.x = m.x + dt * (v * (up.x - m.x) - 0.0125 * m.x);
    a.y = m.y + dt * v * (up.y * smoothstep(1.02, 0.92, down / (reachOf(i) + 1.6 * step(0.5, u_drop))) - m.y);
    a.w = 0.0;
}
#else

// ------------------------------------------------------------------------------------------------ what flies
// A clot thrown from the crater, t seconds ago: where it is now. It falls on the slope, rolls on and lies there. rests: how long it has lain.
bool thrown(vec3 v, float t, float roll, out vec3 P, out float rests){
    vec3 from = vec3(0.0, TOP - 0.22, 0.0);
    P = from + v * t - vec3(0.0, 0.5 * PULL * t * t, 0.0);
    rests = 0.0;
    float top = v.y / PULL;
    if(t < top || P.y > cone(length(P.xz * OVAL))) return P.y > 0.0;
    float a = top, b = t;
    for(int k = 0; k < 9; k++){
        float m = 0.5 * (a + b);
        vec3 q = from + v * m;
        if(q.y - 0.5 * PULL * m * m > cone(length(q.xz * OVAL))) a = m; else b = m;
    }
    rests = t - a;
    P = from + v * a;
    float r = length(P.xz * OVAL);
    if(r < RIM * 0.9) return false;
    P.xz *= 1.0 + roll * (1.0 - exp(-rests / 2.2)) / max(r, 0.3);
    P.y = height(P.xz, 0.0) + 0.022;
    return true;
}
vec3 throwing(float high, float lean, float way){ float up = sqrt(2.0 * PULL * high); return vec3(cos(way) * lean * up, up, sin(way) * lean * up); }

#ifdef WF_VERTEX
const int FOUNTAIN = 170000, BEATS = 12 * 9000, BOMBS = 60 * 500, JETS = 112000;       // 420000

void particle(int id, out vec2 p, out float radius, out vec3 light){
    setup();
    p = vec2(9.0); radius = 0.0; light = vec3(0.0);
    vec3 P;
    float rests = 0.0, hot = 0.0, power = 0.0, size = 0.0, lasts = 1.0;
    float drawn = 0.060 * wf_shift / max(u_step, 1e-6);              // a clot is drawn as the way it goes in a seventeenth of a second, as a photograph by night has it
    if(id < FOUNTAIN){                                               // the fountain: every clot as high as the song was loud when it left
        vec3 h = hash33(vec3(id, 21, 7)), r = hash33(vec3(id, 22, 7));
        float span = 5.6 + 2.6 * h.z, one = floor(u_time / span + h.x), birth = (one - h.x) * span, t = u_time - birth + drawn;
        if(birth < 0.05 || t < 0.0) return;
        vec4 was = texelFetch(u_sim, slot(birth), 0);
        vec3 g = hash33(vec3(id, 23.0, one)), way = hash33(vec3(id % 41, 24.0, floor(birth / 0.9)));
        float loud = r.z < 0.4 ? was.x : r.z < 0.75 ? was.y : was.z;
        if(g.z > 0.10 + 0.75 * loud + 0.40 * was.w) return;
        float high = (0.16 + 1.15 * loud + was.w * (0.90 + 1.50 * way.z)) * (0.14 + 0.86 * sqrt(r.y)), lean = mix(0.04 + 0.16 * way.y, 0.38 * g.y * g.y, 0.55);
        if(!thrown(throwing(high, lean, TAU * mix(way.x, g.x, 0.45 + 0.5 * step(0.75, r.x))), t, 0.55 * h.y * h.y, P, rests)) return;
        hot = 0.98 - 0.15 * t; power = 0.17 + 0.9 * pow(r.x, 9.0); size = 0.0052 + 0.0080 * pow(r.x, 6.0); lasts = 1.2 + 4.0 * h.y;
    } else if(id < FOUNTAIN + BEATS){                                // a kick's own sheaf: it comes out of the crater over a quarter of a second, and nothing in the air knows of it
        int k = (id - FOUNTAIN) / 12;                                 // (never the beat's place in the row in it: at the next kick it has another, and all in the air would jump)
        vec4 beat = u_beats[(id - FOUNTAIN) % 12];
        float who = beat.z, t = beat.x + within();
        if(t < 0.0 || t > 8.0) return;
        vec4 was = texelFetch(u_sim1, slot(u_time - t), 0);
        vec3 h = hash33(vec3(k, 31.0, who)), g = hash33(vec3(k, 32.0, who)), way = hash33(vec3(k % 23, 33.0, who));
        float heavy = beat.y * (0.25 + 0.75 * was.x) * (0.45 + 0.55 * was.w);
        if(h.z > 0.06 + 0.94 * heavy * heavy) return;
        t += drawn - 0.26 * g.z;
        if(t < 0.0) return;
        if(!thrown(throwing((0.30 + 2.2 * heavy) * (0.20 + 0.80 * mix(way.z, h.x, 0.45)), 0.06 + 0.34 * mix(way.y, g.y, 0.5), TAU * mix(way.x, g.x, 0.16)), t, 0.65 * h.y * h.y, P, rests)) return;
        hot = 1.02 - 0.15 * t; power = 0.40 + 1.0 * pow(h.y, 9.0); size = 0.0056 + 0.0085 * pow(h.y, 6.0); lasts = 1.5 + 4.5 * g.x;
    } else if(id < FOUNTAIN + BEATS + BOMBS){                        // bombs, each with the way it came drawn after it
        int n = id - FOUNTAIN - BEATS, k = n / 500;
        float x = (float(n % 500) + 0.5) / 500.0, age = dropAge(), number = floor(u_time - age + 0.5);
        vec3 h = hash33(vec3(k, 41.0, number)), g = hash33(vec3(k, 42.0, number)), j = hash33(vec3(n, 43.0, number));
        float t = age - 0.05 - (k < 24 ? 0.7 * h.z * h.z : 0.9 + 13.0 * h.z);
        if(u_drop_age > 24.0 || t < 0.0 || t > 11.0) return;
        t -= x * x * 0.95;                                           // this point of the trail was the bomb itself, so long ago
        if(t < 0.0) return;
        if(!thrown(throwing(1.5 + 2.6 * g.z, 0.12 + 0.44 * h.y, TAU * h.x), t, 1.1 * g.y, P, rests)) return;
        P += (0.006 + 0.045 * x) * (j - 0.5) + vec3(-0.05, 0.035, 0.0) * x * x;
        hot = 1.12 - 0.62 * x - 0.06 * t; power = 0.85 * sq(1.0 - x) + 0.07; size = (0.0082 - 0.0040 * sqrt(x)) * (0.70 + 0.7 * g.x); lasts = 4.5;
        if(rests > 0.0) power *= step(x, 0.06);
    } else {                                                         // the drop's own lava: the blast, and then jet after jet for as long as the drop lasts
        int k = id - FOUNTAIN - BEATS - BOMBS;
        vec3 h = hash33(vec3(k, 51.0, 3.0)), g, r, way;
        float t, high, lean, turn;
        if(h.z < 0.40){
            float age = dropAge(), number = floor(u_time - age + 0.5);
            if(u_drop_age > 14.0) return;
            g = hash33(vec3(k, 52.0, number)); r = hash33(vec3(k, 53.0, number)); way = hash33(vec3(k % 61, 54.0, number));
            t = age + drawn - 0.18 * g.z;
            high = (0.5 + 3.3 * way.z) * (0.10 + 0.90 * sqrt(r.y)); lean = 0.06 + 0.60 * mix(way.y, g.y, 0.45); turn = mix(way.x, g.x, 0.10);
        } else {
            float span = 7.5 + 2.5 * h.x, one = floor(u_time / span + h.y), birth = (one - h.y) * span;
            t = u_time - birth + drawn;
            if(birth < 0.05 || texelFetch(u_sim, slot(birth), 0).w < 0.5) return;
            float jet = floor(birth / 0.95);
            g = hash33(vec3(k, 52.0, one)); r = hash33(vec3(k, 53.0, one)); way = hash33(vec3(k % 7, 55.0, jet));
            if(fract(birth / 0.95) > 0.45 + 0.5 * way.y) return;     // it comes in jets
            high = (0.7 + 2.3 * way.z) * (0.10 + 0.90 * sqrt(r.y)); lean = 0.04 + 0.44 * mix(way.y, g.y, 0.45); turn = mix(way.x, g.x, 0.22);
        }
        if(t < 0.0 || !thrown(throwing(high, lean, TAU * turn), t, 0.9 * h.y * h.y, P, rests)) return;
        hot = 1.03 - 0.115 * t; power = 0.23 + 1.2 * pow(r.x, 10.0); size = 0.0058 + 0.0090 * pow(r.x, 7.0); lasts = 2.0 + 5.0 * g.x;
    }
    if(P.y < 0.02) return;
    hot = clamp(hot, 0.0, 1.1) * (rests > 0.0 ? 0.92 * exp(-rests / (1.6 * lasts)) : 1.0);
    power *= rests > 0.0 ? 1.5 * exp(-rests / lasts) : 1.0;
    P += vec3(AT.x, 0.0, AT.z);
    vec3 d = P - EYEAT;
    if(d.z < 0.5) return;
    light = molten(hot) * power * (0.05 + 1.15 * hot * hot) * (0.62 + 0.36 * NOW);
    wf_depth = length(d) - 0.03;
    wf_soft = 0.05;
    p = vec2(d.x * FLIP, d.y) * FOC / d.z + vec2(0.0, HZ);
    radius = size * FOC / d.z;
}
#else
// ------------------------------------------------------------------------------------------------ the night
vec2 moonAt(){ float s = progress(); return vec2(1.17 - 0.22 * s, 0.36 + 0.66 * sqrt(s) * (1.0 - 0.12 * s)); }    // from the horizon's middle, in the picture
const float MOONR = 0.092;
vec3 VENT(){ return AT + vec3(0.0, TOP, 0.0); }
vec2 seen(vec3 P){ vec3 c = P - EYEAT; return c.xy / c.z * FOC; }
// ---- lightning on the heavy beats of a drop, and now and then in the smoke of a loud part: where a bolt begins and ends, in the plane of the crater, and how bright it is now
struct Bolt { vec2 a, b; float on, who; };
Bolt bolt(int k){
    vec4 beat = u_beats[k];
    float t = beat.x + within();
    vec3 h = hash33(vec3(beat.z, 61, 7)), g = hash33(vec3(beat.z, 62, 7));
    float may = max(0.85 * smoothstep(0.20, 0.55, STANDS), 0.40 * smoothstep(0.50, 0.80, u_energy)) * step(0.28, beat.y), side = h.x < 0.5 ? -1.0 : 1.0;
    float on = h.z < may ? 1.0 : 0.0;
    // it strikes, goes dim, strikes again along the same way, and dies away
    on *= t < 0.0 || t > 0.60 ? 0.0 : max(max(exp(-t / 0.060), smoothstep(0.110, 0.118, t) * exp(-(t - 0.118) / 0.075) * 0.95), step(0.35, g.z) * smoothstep(0.245, 0.253, t) * exp(-(t - 0.253) / 0.105) * 0.75);
    float big = 0.45 + 0.55 * smoothstep(0.25, 0.7, STANDS), top = (1.5 + 2.4 * h.y) * big;
    vec2 a = vec2(side * (0.10 + 0.30 * top * g.x), top), b;
    float out_ = side * (0.45 + 2.0 * g.y);                          // to the flank, or down into the crater's lip
    b = g.x < 0.62 ? vec2(out_, cone(abs(out_)) - TOP + 0.05) : vec2(side * 0.32 * g.y, 0.05);
    return Bolt(a, b, on, beat.z);
}
// How the sky and the ground are lit by it now: xy where from, z how much.
vec3 strike(){
    vec3 s = vec3(0.0, 1.0, 0.0);
    for(int k = 0; k < 3; k++){ Bolt l = bolt(k); if(l.on > s.z) s = vec3(mix(l.a, l.b, 0.35), l.on); }
    return s;
}
float way_(vec2 q, vec2 A, vec2 B, float who, float rough, out float u){                                                                                // how far q is from a jagged way from A to B
    vec2 d = B - A;
    float len = length(d);
    u = dot(q - A, d) / dot(d, d);
    float v = sat(u), ends = smoothstep(0.0, 0.06, v) * smoothstep(1.0, 0.94, v);
    float off = (tnoise(vec3(v * 3.6 * len + who, who, 1.5)) - 0.5) * 0.44 + (tnoise(vec3(v * 10.0 * len + who, who, 4.5)) - 0.5) * 0.20 + (tnoise(vec3(v * 31.0 * len, who, 9.5)) - 0.5) * 0.085 + (tnoise(vec3(v * 83.0 * len, who, 13.5)) - 0.5) * 0.034;
    vec2 side = vec2(-d.y, d.x) / len;
    return length(q - A - d * v - side * off * rough * ends * min(len, 1.6));
}
vec3 bolts(vec2 q, float px){                                        // q: in the plane of the crater, from its lip
    float core = 0.0, halo = 0.0, u;
    for(int k = 0; k < 3; k++){
        Bolt l = bolt(k);
        if(l.on < 0.015) continue;
        float who = 17.0 * fract(l.who * 0.379), d = way_(q, l.a, l.b, who, 1.0, u), wide = 0.0085 + 0.5 * px;
        core += l.on * bell(d / wide);
        halo += l.on * (0.26 * exp(-d / 0.045) + 0.055 * exp(-d / 0.26));
        for(int j = 0; j < 6; j++){                                  // its branches: they leave it downward, thin out and end in the air
            vec3 h = hash33(vec3(l.who, 71 + j, 7));
            float at = 0.08 + 0.80 * (float(j) + h.x) / 6.0;
            vec2 d0 = l.b - l.a, side = vec2(-d0.y, d0.x) / length(d0), v = vec2(at);
            float off = (tnoise(vec3(at * 3.6 * length(d0) + who, who, 1.5)) - 0.5) * 0.44 + (tnoise(vec3(at * 10.0 * length(d0) + who, who, 4.5)) - 0.5) * 0.20;
            vec2 A = l.a + d0 * at + side * off * min(length(d0), 1.6), B = A + (rot((h.y < 0.5 ? -1.0 : 1.0) * (0.35 + 0.65 * h.z)) * d0) * (0.16 + 0.30 * h.y) * (1.0 - 0.45 * at);
            float e = way_(q, A, B, who + 3.0 + float(j), 0.8, u), thin = 1.0 - 0.85 * sat(u);
            core += 0.55 * l.on * bell(e / (0.0052 + 0.4 * px)) * thin;
            halo += 0.05 * l.on * exp(-e / 0.030) * thin;
        }
    }
    return spark_() * (3.2 * core + 1.4 * halo) + vec3(1.2) * core;
}
// High thin cloud in long drifts, a ceiling over us: how thick it is where rd goes through it.
float drift(vec3 rd, float soft){
    vec2 at = rd.xz / (max(rd.y, 0.0) + 0.060);
    float lod = 0.4 + 60.0 * soft + 1.4 * smoothstep(0.10, 0.0, rd.y);
    vec4 a = textureLod(u_billow, vec3(at * vec2(0.080, 0.130) + vec2(0.0010 * u_time, 0.13), 0.21 + 7.0 * u_seed), lod), b = textureLod(u_billow, vec3(at * vec2(0.33, 0.62) + vec2(0.0022 * u_time, 0.4), 0.62), lod);
    return smoothstep(0.36, 0.84, a.r + 0.50 * (b.r - 0.5) + 0.30 * (b.b - 0.5)) * smoothstep(-0.01, 0.09, rd.y);
}
// rd's own light, and no thing before it. soft: how much of the sky one look takes in, in the picture's measure.
vec3 sky(vec3 rd, float soft){
    vec2 at = rd.xy / max(rd.z, 0.08) * FOC, w = (at - seen(VENT())) * vec2(0.85, 1.0), v = at - moonAt();
    float up = max(at.y, 0.0), e = u_energy, cloud = drift(rd, soft), d = length(v), fire = length(w);
    vec3 flash = strike(), blue = night();
    vec3 c = C_BG * 0.06 + blue * (0.0050 + 0.026 * exp(-2.6 * up) + 0.012 * exp(-9.0 * up));
    // stars: many and small, thick in one band; the moon drowns those beside it, the fire those over it, the cloud those behind it
    vec2 g = rot(-0.6 + 0.9 * u_seed) * at;
    float n = fbm3(vec3(g * 1.6, 4.0 + 9.0 * u_seed)), band = bell((g.y - 0.30) / 0.42), few = smoothstep(0.06, 0.7, up) * smoothstep(0.02, 0.6, d - MOONR) * smoothstep(0.02, 0.0, soft) * sq(1.0 - cloud) * (1.0 - 0.75 * HEAT * exp(-fire / 0.7));
    c += mix(blue, vec3(0.9), 0.35 * n) * band * sq(smoothstep(0.35, 0.85, n)) * 0.040 * smoothstep(0.0, 0.5, up) * (1.0 - 0.7 * HEAT * exp(-fire / 0.9));
    if(few > 0.0) c += mix(vec3(1.0), blue, 0.25) * few * (0.34 * stars(at, 26.0) * step(0.86, hash21(floor(at * 26.0) + 90.0)) + (0.13 + 0.22 * band * n) * stars(at + 3.1, 61.0) * step(0.62, hash21(floor((at + 3.1) * 61.0) + 60.0)));
    // the moon: the cover, small and far, seen through all the air between
    float body = smoothstep(MOONR + 0.0024 + soft, MOONR - 0.0055 - soft, d), over = max(d - MOONR, 0.0), haze = sat(0.22 + 0.62 * exp(-max(at.y - 0.05, 0.0) / 0.22)), veil = 1.0 - (1.0 - 0.85 * cloud) * (1.0 - haze);
    vec2 q = v / MOONR * min(1.0, 0.985 / max(d / MOONR, 1e-3));
    q.x *= FLIP;
    vec3 milk = moonlight() * (0.050 + 0.020 * e);
    if(body > 0.0){
        vec3 art = u_has_art > 0.5 ? pow(textureLod(u_art, 0.5 + 0.5 * vec2(q.x, -q.y), 0.5 + log2(float(textureSize(u_art, 0).x) * max(0.5 / (MOONR * u_res.y), 0.6 * soft))).rgb, vec3(2.2)) : moonlight() * 0.5;
        art = art_cap(art * clamp(0.30 / max(art_mean(), 0.02), 0.75, 1.9), 0.90);
        art = mix(art, luma(art) * moonlight(), 0.40) * (0.55 + 0.45 * sqrt(max(1.0 - dot(q, q), 0.0)));
        c = mix(c, art * (1.0 - 0.86 * veil) * 0.80 + milk * (0.4 + veil), body);
    }
    c += moonlight() * (0.060 * exp(-over / 0.028) + 0.036 * exp(-over / 0.11) + 0.016 * exp(-over / 0.50)) * (1.0 - body) * (1.0 - 0.35 * cloud);
    // the high cloud: dark against the stars, silver by the moon, burning over the fire, white in a flash
    vec3 under = molten(0.64) * HEAT * NOW * (0.15 * exp(-fire / 0.26) + 0.034 * exp(-fire / 0.75)) + moonlight() * (0.055 * exp(-over / 0.20) + 0.014 * exp(-over / 0.80)) + blue * 0.009;
    under += spark_() * flash.z * 0.16 * exp(-length(at - seen(VENT() + vec3(flash.xy, 0.0))) / 0.55);
    c = mix(c, c * 0.40 + under, 0.80 * cloud * (1.0 - 0.75 * body));
    // the air over the fire glows
    c += molten(0.60) * HEAT * NOW * (0.055 * exp(-fire / 0.20) + 0.010 * exp(-fire / 0.70)) + spark_() * flash.z * 0.030 * exp(-fire / 0.8);
    // land far off, range behind range
    float hx = at.x * 1.1 + 5.0 * u_seed, far1 = 0.030 + 0.150 * sq(fbm(vec2(hx * 1.5, 3.0))) * smoothstep(-0.2, 1.1, at.x), far2 = 0.010 + 0.075 * sq(fbm(vec2(hx * 2.9, 9.0))) * smoothstep(0.1, 1.2, at.x);
    c = mix(c, blue * 0.020 + milk * 0.30 * exp(-abs(v.x) / 0.5), 0.75 * smoothstep(far1 + 0.003 + soft, far1 - 0.003 - soft, at.y));
    return mix(c, blue * 0.011 + milk * 0.10 * exp(-abs(v.x) / 0.4), 0.88 * smoothstep(far2 + 0.002 + soft, far2 - 0.002 - soft, at.y));
}

// ------------------------------------------------------------------------------------------------ the ash, and the lava that burns in it
const float LARGE = 2.15;                                            // units a measure of the ash is long
const mat3 TILT = mat3(0.00, 0.80, 0.60, -0.80, 0.36, -0.48, -0.60, -0.48, 0.64);
float FRONT;                                                         // how high the head of a young eruption has come
float ash(vec3 q, bool fine, out float rho){
    float y = q.y + 0.10;
    rho = 9.0;
    if(y < 0.0) return 0.0;
    float B = STANDS;
    q.x += mix(0.125, 0.050, B) * y * y;                             // the wind takes it away from the moon
    float R = mix(0.10 + 0.115 * y, 0.24 + 0.62 * y, sqrt(B)), stem = length(q.xz) / R;
    float cap = length(vec3(q.x, (y - 0.80 * FRONT) * 1.15, q.z)) / (0.34 + 0.48 * FRONT) + 2.2 * (1.0 - smoothstep(0.05, 0.5, B));
    rho = smin(stem, cap, 0.40) + 1.6 * smoothstep(FRONT - 0.10, FRONT + 0.55, y);
    if(rho > 1.5) return 0.0;
    float least = mix(0.26, 0.40, B), grow = mix(0.13, 0.17, B), S = least + grow * y;                                  // its heads grow as they rise
    vec3 u = TILT * vec3(q.x / S, log(1.0 + y * grow / least) / grow - RISEN / least * 0.62, q.z / S + 7.0 * u_seed) * 0.235;
    vec4 n = textureLod(u_billow, u, fine ? 0.0 : 1.0);
    float d = n.r + 0.60 * (n.g - 0.5) + mix(-0.20, 0.10, B) - (0.62 + 0.24 * B) * rho * rho * (1.0 - 0.25 * B);
    if(fine && d > -0.12){                                           // heads on its heads, and smaller ones on those
        d -= 0.30 * (1.0 - textureLod(u_billow, u * 2.9 + 0.4 * n.a, 0.0).g) * (1.0 - sat(1.5 * d));
        d -= 0.20 * (1.0 - textureLod(u_billow, u * 7.7 - 0.3 * n.a, 0.0).g) * (1.0 - sat(1.1 * d));
        d -= 0.10 * (1.0 - textureLod(u_billow, u * 19.0 + 0.2 * n.a, 0.0).b) * (1.0 - sat(0.9 * d));
    }
    return sat(d * 3.6) * mix(0.34 * (0.35 + 0.65 * u_energy) * smoothstep(3.6, 0.6, y), 1.0, smoothstep(0.02, 0.35, B));
}
// The lava that is thrown too thick to be single clots: a jet that tears into rags as it goes up. How much of it is at q, and how hot.
float lava(vec3 q, out float hot){
    float y = q.y + 0.11, H = 0.06 + 0.92 * FOUNT;
    hot = 0.0;
    if(y < 0.0 || y > H * 1.25) return 0.0;
    float r = length(q.xz), k = y / H, wide = 0.055 + 0.30 * FOUNT * k * (1.35 - 0.62 * k);
    if(r > 1.6 * wide) return 0.0;
    float t = u_time * 0.95;
    vec4 a = textureLod(u_billow, vec3(q.x / (0.30 + 0.75 * wide), 0.9 * y - 0.80 * t, q.z / (0.30 + 0.75 * wide)) * 0.72, 0.0), b = textureLod(u_billow, vec3(q.x / (0.2 + wide), 1.5 * y - 1.25 * t, q.z / (0.2 + wide)) * 2.3 + 0.3, 0.0);
    float d = a.g * 0.70 + b.g * 0.60 - 0.46 - 0.50 * sq(r / wide) - 0.55 * smoothstep(0.15, 0.95, k);
    hot = 0.94 - 0.34 * k - 0.30 * sq(r / wide) + 0.45 * (b.g - 0.5);
    return sat(4.5 * d);
}
vec3 smoke(vec3 o, vec3 rd, float far_, vec3 col, float px){
    o = (o - VENT() + vec3(0.0, 0.10, 0.0)) / LARGE;
    far_ /= LARGE;
    float wide = mix(1.0, 2.8, STANDS), t0 = max((-wide - o.z) / rd.z, 0.0), t1 = min((wide - o.z) / rd.z, far_);
    vec3 a = o - rd * o.z / rd.z;                                    // where it goes by the crater's own plane
    if(rd.z < 0.05 || t1 <= t0 || a.x < -4.4 || a.x > 2.6 || a.y + 0.12 * wide < -0.25) return col;
    const int N = 58;
    float dt = (t1 - t0) / float(N), t = t0 + dt * fract(ign(gl_FragCoord.xy) + 0.618 * floor(u_time * 60.0)), T = 1.0;
    vec3 sum = vec3(0.0), fire = grey(molten(0.82), 0.12), glow_ = grey(molten(0.66), 0.22), moon = grey(moonlight(), 0.55), air = grey(night(), 0.45);
    vec3 rim = normalize(vec3(0.80, 0.42, -0.30)), flash = strike();
    float thick = mix(5.0, 11.0, STANDS), hot = HEAT * NOW, tall = 0.05 + 0.60 * FOUNT;
    vec3 bang = vec3(flash.xy / LARGE, -0.05);
    for(int i = 0; i < N; i++, t += dt){
        vec3 q = o + rd * t;
        float burns, l0 = lava(q, burns);
        if(l0 > 0.01){                                               // burning lava: it shines, and hides what is behind it
            float k = 1.0 - exp(-l0 * 26.0 * dt);
            sum += T * k * molten(burns) * (0.10 + 0.95 * burns * burns);
            T *= 1.0 - 0.85 * k;
        }
        float rho, d = ash(q, true, rho);
        if(d < 0.006) continue;
        // the fire under it and in it, the moon beside it, what comes down from the sky, and lightning
        vec3 to = vec3(0.0, clamp(q.y - 0.25, 0.0, tall), 0.0) - q;
        float away = length(to), r1, r2;
        to /= away;
        float s1 = ash(q + to * 0.11, false, r1) + 0.8 * ash(q + to * 0.32, false, r2), s2 = ash(q + rim * 0.12, false, r1) + 1.2 * ash(q + rim * 0.36, false, r2);
        float under = exp(-1.9 * s1) * (0.13 + 0.87 * exp(-0.6 * rho * rho));
        vec3 l = mix(glow_, fire, exp(-away / 0.5)) * hot * under * (0.60 / (0.10 + away * away) + 0.70 / (0.4 + away));
        l += moon * 0.190 * exp(-2.0 * s2);
        l += air * (0.014 + 0.016 * sat(0.5 + 0.4 * q.y));
        if(flash.z > 0.01){ float b = distance(q, bang); l += spark_() * flash.z * (2.6 * exp(-3.4 * b) + 0.55 * exp(-1.1 * b)) * (0.35 + 0.65 * exp(-1.2 * s2)); }
        float k = 1.0 - exp(-d * thick * dt);
        sum += T * k * l * 0.75;                                     // ash is dark
        T *= 1.0 - k;
        if(T < 0.012) break;
    }
    return col * T + sum;
}

// ------------------------------------------------------------------------------------------------ the ground
float land(vec3 o, vec3 d){                                          // how far a ray goes before it meets the land, -1 if it does not
    if(d.z < 0.02) return -1.0;
    float t = max((3.9 - o.z) / d.z, 0.0), end = (AT.z + 5.5 - o.z) / d.z, was = t, under = -1.0;
    int close_ = 0;
    for(int i = 0; i < 120 && t < end; i++){
        vec3 p = o + d * t;
        vec2 q = p.xz - AT.xz;
        if(p.y > TOP + 0.25 && d.y > 0.0) return -1.0;
        float h = p.y - cone(length(q * OVAL));
        ASK = p.y;
        h = h > 1.25 ? h - 0.95 : p.y - height(q, 1.0);
        if(h < 0.0004 * t){
            if(close_++ > 4) return t;
            under = t;
            t = 0.5 * (was + t);
            continue;
        }
        was = t;
        t = under > 0.0 ? 0.5 * (t + under) : t + max(0.45 * h, 0.0022 * t);
        if(under > 0.0 && close_++ > 5) return under;
    }
    return -1.0;
}
// The lights of houses: along the shore, close together in two places, a few up on the slope. at: a place on the ground (world x, and how far inland).
float houses(vec2 at, float px, out float warm){
    float sum = 0.0;
    warm = 0.6;
    for(int j = 0; j < 2; j++){
        float n = j == 0 ? 9.0 : 21.0;
        vec2 g = at * n, i = floor(g);
        vec3 h = hash33(vec3(i, 81.0 + float(j)));
        float town = 0.05 + 0.80 * bell((at.x - 2.9) / 0.85) + 0.60 * bell((at.x + 3.7) / 0.55), near = exp(-max(at.y - 0.04, 0.0) / (0.10 + 0.24 * town));
        if(at.y < 0.03 || h.z > 0.58 * town * near) continue;
        vec2 e = (fract(g) - 0.2 - 0.6 * h.xy) / n;
        float s = max(0.0045, 0.9 * px);
        sum += (0.35 + 0.9 * h.x) * bell(length(e * vec2(1.0, 0.45)) / s) * 0.75 * sq(0.0045 / s) * (0.88 + 0.12 * sin(u_time * (0.7 + 2.0 * h.y) + 40.0 * h.x));
        warm = h.y;
    }
    return sum;
}
vec3 air(vec3 c, vec3 P, vec3 d, float t){                           // the air between: blue, thickest low down, burning near the crater
    float thin = 1.0 - exp(-0.040 * t * (0.30 + 1.0 * exp(-P.y / 0.9)));
    vec3 v = VENT() - P;
    return mix(c, night() * 0.0155 + moonlight() * 0.004 + molten(0.32) * HEAT * NOW * 0.030 * exp(-length(v) / 2.4), thin);
}
vec3 rock(vec3 P, vec3 rd, float t, float px){
    vec2 q = P.xz - AT.xz, e_ = q * OVAL;
    float r = length(e_), s = max(0.0042, 0.75 * px * t), i, H[3];
    ASK = -1e3;
    for(int k = 2; k >= 0; k--) H[k] = height(q + (k == 1 ? vec2(s, 0.0) : k == 2 ? vec2(0.0, s) : vec2(0.0)), 1.0);
    float h = H[0], rill = RILL, fine = FINE, x = gully(e_, r, i);
    vec3 n = normalize(vec3(h - H[1], s, h - H[2])), moon = normalize(MOONWAY);
    float lit = 1.0;                                                 // the shadow of one ridge on the next
    for(int k = 1; k <= 7; k++){
        float e = 0.075 * float(k) * (1.0 + 0.45 * float(k));
        vec3 a = vec3(q.x, h + 0.035, q.y) + moon * e;
        lit = min(lit, 0.55 + (a.y - height(a.xz, 0.0)) / (0.03 + 0.15 * e));
    }
    lit = smoothstep(0.0, 1.0, lit);
    float hollow = (1.0 - 0.60 * rill) * (0.38 + 0.62 * smoothstep(0.80, 0.30, fine)), inland = P.z - coast(P.x);

    // the river in its gully
    float down = max(r - RIM, 0.0), wide = (0.0105 + 0.0058 * min(r, 5.0)) * widthOf(i), foot = 0.8 * px * t, phase = 0.115 * (since(down) - u_time);
    vec4 m = river(i, down), still = textureLod(u_billow, vec3(x * r * 0.9, down * 0.31, 0.19 * i), 0.0);
    float d = abs(x + 0.13 * (still.a - 0.5)) * TAU * r / RIVERS + 0.6 * wide * (still.g - 0.5), lies = smoothstep(0.08, 0.55, m.y);
    float isle = smoothstep(0.50, 0.64, still.r) * smoothstep(0.018, 0.032, wide) * smoothstep(0.5, 1.5, down);
    float runs = smoothstep(wide + foot, max(0.70 * wide - foot, 0.0), d) * min(1.0, (wide + 0.4 * foot) / foot) * lies * (1.0 - 0.96 * isle), near = lies * exp(-max(d - wide, 0.0) / (0.022 + 0.013 * r));
    float heat = max(m.x, 0.20 * m.y) * (0.70 + 0.34 * NOW) + 0.62 * m.z * m.y * exp(-down / 1.9);

    // black rock and ash; snow high up where it is level enough and nothing burns; woods low down
    vec4 g = textureLod(u_billow, vec3(q.x, h, q.y) * 0.37, 0.0);
    float level_ = n.y + 0.16 * (0.5 - fine), snow = smoothstep(0.62, 0.86, level_ + 0.34 * rill - 0.30 * (g.a - 0.35)) * smoothstep(1.7, 3.4, h + 1.6 * (g.r - 0.5)) * smoothstep(0.9, 2.0, r + 0.6 * (g.g - 0.5)) * smoothstep(0.30, 0.02, near * (0.4 + m.x));
    float woods = smoothstep(1.05, 0.55, h + 0.7 * (g.r - 0.5)) * smoothstep(0.02, 0.10, inland);
    vec3 alb = vec3(0.020 + 0.040 * g.a) * mix(vec3(1.0), night(), 0.18);
    alb = mix(alb, vec3(0.011) * (0.6 + 0.8 * textureLod(u_billow, vec3(q * 7.0, h * 6.0), 0.0).a), 0.85 * woods);
    alb = mix(alb, vec3(0.25) * (0.60 + 0.32 * smoothstep(0.75, 0.30, fine)), 0.92 * snow);
    vec3 col = alb * moonlight() * (3.0 * lit * pow(sat(dot(n, moon)), 1.35) * (0.30 + 0.70 * hollow) * mix(1.0, 0.55, snow) + mix(0.030, 0.060, snow) * hollow);
    col += alb * night() * 0.10 * (0.45 + 0.55 * n.y) * hollow;
    // the fire over the crater lights the upper slopes, the burning ash all of them, and lightning everything for a moment
    vec3 fire = vec3(AT.x, TOP + 0.10 + 1.1 * FOUNT, AT.z) - P;
    float df = dot(fire, fire);
    col += alb * molten(0.74) * HEAT * NOW * (0.4 + 0.6 * FOUNT) * 13.0 * sat(0.10 + dot(n, fire / sqrt(df))) / (0.30 + 1.0 * df) * (0.30 + 0.70 * hollow);
    col += alb * molten(0.68) * HEAT * STANDS * 0.60 * (0.4 + 0.6 * n.y) * exp(-(TOP - h) / 2.3) * hollow;
    vec3 flash = strike();
    if(flash.z > 0.01){ vec3 to = VENT() + vec3(flash.xy, -0.6) - P; float a = dot(to, to); col += (alb + 0.004) * spark_() * flash.z * 16.0 * sat(0.15 + dot(n, to / sqrt(a))) / (1.2 + a) * hollow; }
    col += molten(0.36) * near * heat * (0.10 + 9.0 * alb.r) * (0.35 + 0.65 * hollow) * 0.34 * (1.0 - runs);

    if(runs > 0.001){                                                // the lava: white and yellow near the lip, red below, a crust on it that is torn as it creeps
        vec4 c1 = textureLod(u_billow, vec3(x * r * 1.6 + 0.05 * sin(5.0 * down), phase, 0.17 * i), 0.0), c2 = textureLod(u_billow, vec3(x * r * 4.3, 2.7 * phase, 0.17 * i + 0.4), 0.0);
        float torn = 0.62 * c1.g + 0.38 * c2.g, seam = smoothstep(0.62, 0.34, torn), core = smoothstep(0.95 * wide, 0.10 * wide, d), open_ = smoothstep(0.24, 0.85, heat);
        float glow_ = mix(seam * (0.40 + 0.60 * core), 0.55 + 0.45 * seam, open_ * (0.40 + 0.60 * core)), hot = sat(0.17 + 0.48 * heat + 0.16 * core * open_ + 0.10 * seam) * (0.60 + 0.40 * glow_);
        col = mix(col, molten(hot) * (0.12 + 2.6 * hot * hot) * glow_ * (0.70 + 0.60 * heat), runs);
    }
    col += molten(0.80) * HEAT * NOW * 1.7 * smoothstep(RIM, 0.30 * RIM, r);                                                // inside the crater
    col = air(col, P, rd, t);
    float warm, lamps = houses(vec2(P.x, inland), px * t, warm);
    col += mix(vec3(1.0, 0.62, 0.28), vec3(1.0, 0.86, 0.66), warm) * lamps * 1.5;
    return col + moonlight() * 0.020 * bell((inland - 0.012 - 0.010 * sin(0.7 * u_time + 7.0 * P.x)) / 0.012);           // and the surf
}

// ------------------------------------------------------------------------------------------------ cloud that lies along the slopes, and mist over the sea
vec3 vapour(vec3 o, vec3 rd, float far_, vec3 col, float soft){
    if(rd.z < 0.05) return col;
    float t0 = (AT.z - 7.9 - o.z) / rd.z, t1 = min((AT.z + 1.5 - o.z) / rd.z, far_);
    if(rd.y > 0.0) t1 = min(t1, (3.3 - o.y) / max(rd.y, 1e-3)); else t1 = min(t1, -o.y / min(rd.y, -1e-3));
    if(t1 <= t0) return col;
    const int N = 26;
    float dt = min((t1 - t0) / float(N), 0.24), t = t1 - dt * float(N) + dt * fract(ign(gl_FragCoord.xy) + 0.618 * floor(u_time * 60.0)), T = 1.0;
    vec3 sum = vec3(0.0), silver = mix(grey(moonlight(), 0.4), grey(night(), 0.4), 0.5) * 0.060, ember = grey(molten(0.62), 0.2), flash = strike();
    for(int n = 0; n < N; n++, t += dt){
        if(t < t0) continue;
        vec3 q = o + rd * t - vec3(AT.x, 0.0, AT.z);
        float r = length(q.xz * OVAL), out_ = r - round_at(q.y);
        vec3 u = vec3(q.x + 0.010 * u_time, 2.6 * q.y, q.z);
        vec4 m = textureLod(u_billow, u * 0.088 + 0.3 * u_seed, 0.3 + 40.0 * soft), f = textureLod(u_billow, u * 0.31 + vec3(0.0, 0.0, 0.3), 40.0 * soft), k = textureLod(u_billow, u * 1.05 + 0.6, 40.0 * soft);
        float y1 = q.y - 2.05 - 1.10 * (m.a - 0.5) - 0.12 * q.x - 0.35 * (f.a - 0.5), y2 = q.y - 0.62 - 0.40 * (m.g - 0.5) + 0.03 * q.x, near = smoothstep(2.6, 0.2, out_);
        float lies = max(bell(y1 / 0.17) * near, 0.95 * bell(y2 / 0.13) * smoothstep(5.0, 1.0, out_));
        float d = sat((m.r + 0.75 * (f.r - 0.5) + 0.40 * (f.g - 0.5) + 0.22 * (k.g - 0.5) - 0.74 + 0.20 * lies) * 2.6) * lies * 2.6;
        d += 0.38 * exp(-q.y / 0.060) * smoothstep(0.35, 0.85, m.r + 0.5 * (f.r - 0.5));
        if(d < 0.004) continue;
        vec3 l = silver * (0.45 + 0.55 * smoothstep(0.75, 0.30, f.g)) + night() * 0.006;
        l += ember * HEAT * NOW * (0.090 * smoothstep(1.0, 3.0, q.y) + 0.018 + 0.10 * STANDS * smoothstep(0.8, 3.0, q.y)) * exp(-0.22 * r);
        l += spark_() * flash.z * 0.10 * exp(-0.30 * r);
        float k_ = 1.0 - exp(-d * dt * 2.0);
        sum += T * k_ * l;
        T *= 1.0 - k_;
    }
    return col * T + sum;
}

// ------------------------------------------------------------------------------------------------ the sea, and the pines of the near shore
vec2 ripples(vec2 W, float far_){                                    // only fine ones: the sea is wide. They lie across our way, so that every light stands in it as a long broken streak
    float e = 0.5, n0, n1, n2;
    vec3 a = vec3(W * vec2(9.0, 34.0) + vec2(0.05, 0.35) * u_time, 0.30 * u_time), b = vec3(W * vec2(31.0, 120.0) - vec2(0.2, 0.9) * u_time, 0.55 * u_time + 7.0), c = vec3(W * vec2(1.5, 5.0) + vec2(0.0, 0.06) * u_time, 0.08 * u_time + 3.0);
    n0 = tnoise(a); n1 = tnoise(b); n2 = tnoise(c);
    vec2 r = vec2(tnoise(a + vec3(e, 0.0, 0.0)) - n0, tnoise(a + vec3(0.0, e, 0.0)) - n0) * vec2(0.034, 0.34);
    r += vec2(tnoise(b + vec3(e, 0.0, 0.0)) - n1, tnoise(b + vec3(0.0, e, 0.0)) - n1) * vec2(0.036, 0.40) * smoothstep(5.0, 0.8, far_);
    r += vec2(tnoise(c + vec3(e, 0.0, 0.0)) - n2, tnoise(c + vec3(0.0, e, 0.0)) - n2) * vec2(0.016, 0.12);
    return r * (0.65 + 0.35 * u_energy) / (1.0 + 0.04 * far_);
}
// How much of a pixel is pine or bank. at: the picture, x as the mountain has it (its own side is the open one).
float pines(vec2 at, float px){
    float cover = 0.0;
    for(int j = 0; j < 3; j++){
        float n = j == 0 ? 3.6 : j == 1 ? 6.5 : 11.0, X = at.x + EYEAT.x * (j == 0 ? 0.42 : j == 1 ? 0.26 : 0.16) + 7.0 * float(j), i0 = floor(X * n);
        for(int k = -1; k <= 1; k++){
            float i = i0 + float(k);
            vec3 h = hash33(vec3(i, 91.0 + float(j), 3.0));
            float x = (i + 0.2 + 0.6 * h.x) / n, place = x - 7.0 * float(j);
            // they stand high at both sides of the picture and leave its middle open
            float edge_ = smoothstep(0.62, 1.78, abs(place - 0.12)), tall = (j == 0 ? 0.95 : j == 1 ? 0.62 : 0.36) * (0.55 + 0.55 * h.y) * edge_ * (place > 0.0 ? 0.72 : 1.0), foot = -1.03 + 0.10 * edge_;
            if(tall < 0.07 || h.z > 0.80) continue;
            float v = (at.y - foot) / tall;
            if(v < 0.0 || v > 1.0) continue;
            float w = X - x + 0.012 * tall * sin(9.0 * v + 30.0 * h.x) - 0.0035 * v * v * sin(0.9 * u_time + 20.0 * h.y), tier = fract(v * (9.0 + 5.0 * h.y)), jag = tnoise(vec3(at * vec2(160.0, 90.0), i));
            float half_ = tall * 0.155 * pow(1.0 - v, 0.85) * (0.42 + 0.62 * (1.0 - tier) + 0.45 * (jag - 0.5)) * smoothstep(0.02, 0.12, v) + 0.0040 * tall;
            cover = max(cover, smoothstep(half_ + px, half_ - px, abs(w)) * smoothstep(1.0, 0.985, v));
        }
    }
    float bank = -0.955 + 0.085 * smoothstep(0.35, 1.8, abs(at.x - 0.12)) + 0.030 * tnoise(vec3((at.x + 0.42 * EYEAT.x) * 3.0, 5.0, 1.0)) + 0.010 * tnoise(vec3((at.x + 0.42 * EYEAT.x) * 40.0, 7.0, 1.0));
    return max(cover, smoothstep(bank + px, bank - px, at.y));
}

vec4 scene(vec2 p, vec2 uv){
    setup();
    float age = dropAge(), px = 1.0 / (FOC * 0.5 * u_res.y);
    FRONT = age < 90.0 ? 0.35 + 3.3 * (1.0 - exp(-age / 2.6)) + 0.13 * age : 9.0;
    if(STANDS < 0.03) FRONT = 9.0;
    vec2 at = vec2(p.x * FLIP, p.y);
    float tree = pines(at, 1.3 / u_res.y);
    vec3 flash = strike();
    if(tree > 0.995){                                                // black against all of it, the fire on their edges
        wf_depth = 0.3;
        return vec4(night() * 0.0010 + spark_() * flash.z * 0.004, 0.0);
    }
    vec3 o = EYEAT, d = normalize(vec3(at.x, p.y - HZ, FOC)), col, gain = vec3(1.0), add = vec3(0.0);
    float first = 1e3, soft = 0.0, tw = d.y < 0.0 ? -o.y / d.y : 1e4, t = -1.0;
    bool sea = tw * d.z < coast(o.x + d.x * tw) - o.z && tw < 60.0;
    if(sea){                                                         // the sea: go on from there
        vec3 W = o + d * tw;
        first = tw;
        vec2 g = ripples(W.xz, tw);
        vec3 n = normalize(vec3(-g.x, 1.0, -g.y)), r = reflect(d, n);
        r.y = abs(r.y) + 1e-3;
        gain = vec3(0.05 + 0.90 * pow(1.0 - sat(-d.y * 0.8), 5.0));
        add = night() * 0.0016;
        // the lights along the shore, drawn out in it
        float X = o.x + d.x * (coast(0.0) - o.z) / d.z, below = (HZ - FOC * o.y / (coast(X) - o.z)) - p.y;
        for(int k = 0; k < 2; k++){
            float N = k == 0 ? 9.0 : 21.0, i = floor(X * N);
            vec3 h = hash33(vec3(i, 95.0, k));
            float town = 0.05 + 0.80 * bell((X - 2.9) / 0.85) + 0.60 * bell((X + 3.7) / 0.55), w = (X - (i + 0.2 + 0.6 * h.x) / N) + 0.10 * g.x;
            if(h.z < 0.70 * town) add += mix(vec3(1.0, 0.62, 0.28), vec3(1.0, 0.86, 0.66), h.y) * (0.020 + 0.055 * h.x * h.x) * bell(w / (0.012 + 0.09 * below)) * exp(-below / (0.016 + 0.045 * h.x)) * (0.15 + 1.6 * tnoise(vec3(X * 40.0, p.y * 260.0, 1.2 * u_time)));
        }
        // the fire's own way over it: a broad path of sparks toward us
        float az = at.x - seen(VENT()).x, out_ = HZ - p.y, sp = tnoise(vec3(W.xz * vec2(16.0, 60.0) + vec2(0.0, 0.5 * u_time), 0.45 * u_time)) * tnoise(vec3(W.xz * vec2(43.0, 170.0) - vec2(0.0, 1.1 * u_time), 0.8 * u_time + 5.0));
        add += molten(0.56) * HEAT * NOW * (0.35 + 0.65 * FOUNT) * exp(-sq(az / (0.13 + 0.42 * out_))) * smoothstep(0.03, 0.30, out_) * (0.016 + 0.85 * smoothstep(0.30, 0.62, sp));
        o = W + vec3(0.0, 0.002, 0.0);
        d = normalize(r);
        soft = 0.003 + 0.0010 * tw;
    }
    t = land(o, d);
    if(!sea && t > 0.0) first = t;
    float way = t > 0.0 ? t : 1e3;
    col = t > 0.0 ? rock(o + d * t, d, t + (sea ? first : 0.0), px) : sky(d, soft);
    col = smoke(o, d, way, col, px);
    col = vapour(o, d, way, col, soft);
    // the bolts, in the plane of the crater, before the ash
    float plane = (AT.z - o.z) / max(d.z, 0.05);
    if(flash.z > 0.015 && way > plane - 1.6) col += bolts((o + d * plane - VENT()).xy, px * plane) * (sea ? 0.5 : 1.0);
    col = col * gain + add;
    col = mix(col, night() * 0.0010 + spark_() * flash.z * 0.004, tree);
    wf_depth = first;
    return vec4(max(col, 0.0), 0.0);
}
#endif
#endif
