/* meta
{"title": "Volcano", "family": "nature", "roles": ["pick"], "energy": 3, "mood": [0.72, 0.30],
 "demo_palette": "ember", "affinity": ["volcano", "lava", "eruption", "magma", "crater"],
 "cover": "world", "disc": [0.72, 0.36, 0.22], "rings": ["none"], "particles": 441000,
 "lens": ["depth", "focus", "streaks"], "sim": {"size": [384, 200], "rate": 240},
 "clock": [0.45, 0.0, 1.35], "hit_soft": 0.3, "ring_soft": 0.6,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.0, "rim": 0.0, "pulse": 0.0},
 "post": {"bloom": 0.62, "threshold": 0.80, "vignette": 0.40, "ca": 0.10, "grain": 0.42, "punch": 0.22, "punch_impact": 0.45, "flash": 0.08}}
*/
// Volcano. A mountain of fire at night across a bay, the cover its moon, and both stand in the water.
//
// After jaserand-1985's look of that name (their fork of WaveForm): the rivers that are the notes, the lava that sinks before a drop and the drop
// that is the eruption are their idea. Made anew for the owner ("FULLY remaster it like we did with Saturn", "replace bird with volcano explosion"):
// the bay, the moon, the mountain, the cloud, the rocks and the light are new.
//
// What the song does here:
//   the notes      are the rivers of lava, each with a pitch of its own: it burns as far down the mountain as that is loud on this very frame, and a
//                  brighter place runs on down from the crater with every note. The louder the song, the farther down they all reach.
//   the wave       is the halo round the moon, left channel on the left, right on the right.
//   its loudness   is the fountain in the crater: every spark is thrown as high as the song was loud when it left. It falls back on the slopes, lies
//                  there glowing, rolls a little and goes out. The light on the slopes, on the cloud and in the water is the song's level now.
//   a kick         flares the crater, throws a handful of rocks of its own, as many and as high as it is heavy, and sends a wave out over the bay from
//                  the shore.
//   a build-up     lets the lava sink: the rivers run dry from the top, the crater darkens, and the water begins to tremble.
//   a drop         is the eruption: a cloud of ash that boils up from the crater out of the picture, lit from below by the fire and from inside by
//                  small lightning, bombs that draw their arcs and hit the slopes and the bay, and one wave that runs out over the water. When it is
//                  over the cloud thins for half a minute and the wind takes it.
//   the song's way is the moon: it rises out of the bay at the beginning and stands high at the end.
//   the seed       says on which side the mountain stands, how its valleys run and what stars there are.
//
// The mountain is a height over the ground (height), met by walking the ray (land). The bay is a flat mirror whose slopes come from a real
// simulation of water (sim.glsl's water()) and from the wind's small ripples; a ray that meets it goes on from there, so whatever there is is
// mirrored in it. The cloud is a volume of billows (u_billow). The rocks are particles with a flight worked out from their throw; each has a twin in
// the water. The simulation's first row remembers what a frame cannot know: how much of an eruption stands over the crater, and how far it has risen.

const float FOC = 1.75, HZ = -0.34, EYE = 0.46;                      // the lens, where the horizon stands in the picture, how high over the water we are
const vec3 AT = vec3(-1.80, 0.0, 8.8);                               // the mountain's middle
const float TOP = 3.05, RIM = 0.44, FOOT = 4.25;
const float RIVERS = 21.0, FLOW = 0.62;                              // how many round it; seconds a sound takes for one step down
const vec2 BAY = vec2(12.8, 6.6), MID = vec2(-0.5, 3.2);             // what the simulation covers of the water (x, z), and its middle
const float PULL = 2.3;                                              // what a rock falls by

float sq(float x){ return x * x; }
float bell(float x){ return exp(-x * x); }
float FLIP;                                                          // -1: the mountain stands on the right
float NOW;                                                           // the fire's light on this frame, about 1: the level and the kick, with no memory
float STANDS, RISEN, FILL, HEAT;                                     // the memory: how much of an eruption stands, how far its billows have come up, how full the rivers are, the crater's heat
vec3 EYEAT;

float within(){ return u_time - u_dt * round(u_time / u_dt); }       // this sub-sample's moment in its frame, seconds
float dropAge(){ return u_drop_age + within(); }

void setup(){
    FLIP = u_seed < 0.5 ? 1.0 : -1.0;
    vec4 m = texelFetch(u_sim, ivec2(0), 0);
    STANDS = m.x; RISEN = m.y; FILL = m.z; HEAT = m.w;
    NOW = (0.42 + 1.05 * u_level * u_level + 0.30 * u_level) * (1.0 + 1.15 * u_kick * (0.35 + 0.65 * u_big));
    HEAT *= NOW;
    float in_ = smoothstep(0.0, 10.0, u_time);
    EYEAT = vec3(0.34 * sin(0.047 * u_time + 2.0) * in_, EYE + 0.05 * sin(0.031 * u_time), 0.0);
}

// ------------------------------------------------------------------------------------------------ colour
vec3 dye(vec3 c){ return c / max(0.03, 0.80 * max(c.r, max(c.g, c.b)) + 0.50 * luma(c)); }
// What glows, by its heat: 0 the last of it, 0.5 the look's own colour, 1 white.
vec3 molten(float h){
    vec3 a = dye(C_MID), b = dye(mix(C_HI, C_MID, 0.30)), w = mix(dye(C_HOT), vec3(1.0), 0.30);
    vec3 c = mix(a * a * 0.22, a, smoothstep(0.08, 0.46, h));
    c = mix(c, b, smoothstep(0.42, 0.74, h));
    return mix(c, w, smoothstep(0.72, 1.08, h));
}
vec3 moonlight(){ return dye(mix(pow(textureLod(u_art, vec2(0.5), 20.0).rgb, vec3(2.2)), C_HI, 1.0 - 0.6 * u_has_art) + 0.01); }
vec3 night(){ return mix(dye(C_LOW), dye(C_MID), 0.22); }
// What falls on the ash: the same light with half its colour gone, for ash is grey. (A gold cover's fire under a blue cover's moon would be pink.)
vec3 grey(vec3 c, float k){ return mix(c, vec3(luma(c)), k); }

// ------------------------------------------------------------------------------------------------ the mountain
float cone(float r){
    float u = sat((r - RIM) / (FOOT - RIM));
    return r > RIM ? TOP * pow(1.0 - u, 1.62) - 0.14 * smoothstep(FOOT - 0.7, FOOT + 0.2, r) : TOP - 0.80 * (1.0 - sq(r / RIM));
}
// Which river's valley a place lies in, and where across it: -0.5 .. 0.5. It winds, but never so much that a river would run uphill.
float valley(vec2 P, float r, out float i){
    vec2 d = P / max(r, 1e-3);
    float s = 13.0 * u_seed;
    float w = 1.2 * tnoise(vec3(d * 1.2, r * 0.62 + s)) + (0.42 * tnoise(vec3(d * 2.1, r * 1.9 + s + 3.0)) + 0.12 * tnoise(vec3(d * 5.0, r * 4.6 + s))) * smoothstep(0.5, 1.6, r);
    float a = atan(P.y, P.x) / TAU * RIVERS + w;
    i = mod(floor(a), RIVERS);
    return fract(a) - 0.5;
}
float RILL;                                                          // how deep in a rill the place lies that was last asked for: 0 .. 1
float height(vec2 P, float fine){
    float r = length(P), i, x = valley(P, r, i), h = cone(r);
    float up = smoothstep(FOOT + 0.3, FOOT - 1.5, r) * smoothstep(0.30, 1.0, r), s = 13.0 * u_seed;
    vec2 d = P / max(r, 1e-3);
    h += up * (0.030 + 0.056 * r) * (pow(abs(2.0 * x), 1.2) - 0.50) * (0.55 + 0.9 * tnoise(vec3(P * 0.8, 5.0)));       // ridges between the valleys
    h += up * 0.40 * (tnoise(vec3(P * 0.95, 1.0 + s)) - 0.5);                                                           // shoulders
    h += 0.20 * bell((r - RIM - 0.06) / 0.17) * (tnoise(vec3(P * 3.3, 2.0 + s)) - 0.45);                                // the lip is broken
    // What the rain has cut: rills that run down from the top, finer ones between them.
    RILL = pow(1.0 - abs(2.0 * tnoise(vec3(d * 4.7 + 0.35 * tnoise(vec3(P * 2.0, s)), 0.55 * r + s)) - 1.0), 2.5);
    h -= up * 0.115 * RILL * (0.4 + 0.25 * r);
    if(fine > 0.0){
        float a = pow(1.0 - abs(2.0 * tnoise(vec3(d * 12.0, 1.1 * r + s + 4.0)) - 1.0), 2.0), b = pow(1.0 - abs(2.0 * tnoise(vec3(d * 29.0, 2.3 * r + s + 9.0)) - 1.0), 2.0);
        h -= up * (0.052 * a + 0.021 * b) * (0.45 + 0.22 * r);
        RILL = max(RILL, max(0.75 * a, 0.5 * b));
        // and what has fallen: rock on rock
        vec4 c = textureLod(u_billow, vec3(P.x, 0.9 * h, P.y) * 0.62, 0.0), e = textureLod(u_billow, vec3(P.y, 1.2 * h, P.x) * 2.3 + 0.37, 0.0);
        float rough = smoothstep(FOOT + 0.35, FOOT - 0.4, r) * smoothstep(0.1, 0.5, r);
        h += rough * (0.060 * (0.5 - c.g) + 0.030 * (0.5 - c.b) + 0.016 * (0.5 - e.g) + 0.008 * (0.5 - e.b));
    }
    return h;
}
// How far down the mountain a place is, in steps from the lip.
float stepsDown(float r){ return max(r - RIM, 0.0); }

vec3 heard_(float f, float down){                                    // a pitch as it passes this far down
    float a = min(down * FLOW, 4.0), now = specSoft(f, a / 4.267, 1.2), was = specSoft(f, (a + 0.10) / 4.267, 1.4);
    return vec3(now, 0.45 * now * now * now + 1.5 * sat(now - was), a);
}

#ifdef WF_SIM
void tick(ivec2 c, out vec4 a, out vec4 b){
    b = vec4(0.0);
    float dt = u_tick_dt, age = u_drop_age + u_late;
    if(c.y < 3){
        a = vec4(0.0);
        if(c.y > 0 || c.x > 0) return;
        vec4 m = u_tick < 0.5 ? vec4(0.0, 3.0, 0.4, 0.3) : cell(c);
        float stands = u_drop * (0.62 + 0.38 * smoothstep(0.35, 0.85, u_big)), lava = (0.34 + 0.66 * smoothstep(0.05, 0.60, u_energy)) * (1.0 - smoothstep(0.0, 0.55, u_build));
        float heat = 0.30 * (1.0 - u_build) + 0.45 * sq(u_level) + 0.55 * u_kick * (0.2 + 0.8 * u_big) + 0.75 * u_drop + 0.5 * smoothstep(0.85, 1.0, u_build);
        a.x = m.x + dt * (stands > m.x ? 7.0 * (stands - m.x) : -0.085 * m.x);
        a.y = m.y + dt * (0.17 + 0.16 * u_energy + a.x * (0.42 + 2.9 * exp(-1.1 * min(age, 20.0))));
        a.z = m.z + dt * (lava - m.z) * (lava > m.z ? 0.8 : 1.7);
        a.w = m.w + dt * (heat - m.w) * (heat > m.w ? 26.0 : 3.0);
        return;
    }
    vec2 P = ((vec2(c) + 0.5) * u_sim_size.zw - 0.5) * BAY + MID;
    float shore = distance(P, AT.xz) - FOOT;
    if(shore < 0.0){ a = vec4(0.0); return; }
    float push = 0.0;
    for(int k = 0; k < 3; k++){                                      // the ground shakes: each kick lifts the water along the shore
        float t = u_beats[k].x + u_late;
        if(t >= 0.0 && t < 0.11) push += 6.0 * u_beats[k].y * (0.25 + 0.75 * u_big) * bell((shore - 0.10) / 0.09);
    }
    if(age >= 0.0 && age < 0.22) push += 19.0 * bell((shore - 0.16) / 0.16);
    for(int k = 0; k < 7; k++){                                      // and bombs fall into it
        vec3 h = hash33(vec3(k, 41.0, floor(u_time - age + 0.5)));
        float t = age - 1.7 - 1.5 * h.z;
        vec2 to = P - (AT.xz + (FOOT + 0.35 + 1.5 * h.y) * vec2(cos(-1.57 + 1.9 * (h.x - 0.5)), sin(-1.57 + 1.9 * (h.x - 0.5))));
        if(t > 0.0 && t < 0.07) push -= 120.0 * bell(length(to) / 0.075);
    }
    push += 5.5 * sq(u_build) * sin(TAU * 7.5 * u_time) * sin(11.0 * P.x + 2.0 * sin(3.0 * P.y)) * sin(12.0 * P.y + 1.7 * sin(2.6 * P.x));      // the water trembles
    vec2 e = abs((vec2(c) + 0.5) * u_sim_size.zw - 0.5), h = water(c, 46.0, 20.0, 0.42 + 9.0 * smoothstep(0.42, 0.5, max(e.x, e.y)), push);
    a = vec4(h, 0.0, 0.0);
}
#else

// ------------------------------------------------------------------------------------------------ what flies
// A rock thrown from the crater, t seconds ago: where it is now. It falls on the slope, rolls on a little and lies there. rests: how long it has lain.
// false: it fell back into the crater, or into the bay.
bool thrown(vec3 v, float t, float roll, out vec3 P, out float rests){
    vec3 from = vec3(0.0, TOP - 0.24, 0.0);
    P = from + v * t - vec3(0.0, 0.5 * PULL * t * t, 0.0);
    rests = 0.0;
    float r = length(P.xz), top = v.y / PULL;
    if(t < top || P.y > cone(r)) return P.y > 0.0;
    float a = top, b = t;
    for(int k = 0; k < 9; k++){
        float m = 0.5 * (a + b);
        vec3 q = from + v * m;
        if(q.y - 0.5 * PULL * m * m > cone(length(q.xz))) a = m; else b = m;
    }
    rests = t - a;
    P = from + v * a;
    r = length(P.xz);
    if(r < RIM * 0.92 || r > FOOT - 0.05) return false;
    r += roll * (1.0 - exp(-rests / 0.7));
    P.xz *= r / max(length(P.xz), 1e-4);
    P.y = height(P.xz, 0.0) + 0.030;
    return r < FOOT - 0.05;
}
vec3 throwing(float high, float lean, float way){ float up = sqrt(2.0 * PULL * high); return vec3(cos(way) * lean * up, up, sin(way) * lean * up); }

#ifdef WF_VERTEX
const int FOUNTAIN = 110000, BEATS = 12 * 7000, BOMBS = 46 * 550, FLY = FOUNTAIN + BEATS + BOMBS;       // each twice: the second is its mirror image

void particle(int id, out vec2 p, out float radius, out vec3 light){
    setup();
    p = vec2(9.0); radius = 0.0; light = vec3(0.0);
    vec3 P;
    float rests = 0.0, hot = 0.0, power = 0.0, size = 0.0;
    float drawn = 0.045 * wf_shift / max(u_step, 1e-6);              // a spark is drawn as the way it goes in a twentieth of a second, as a photograph by night has it
    bool mirror = id >= FLY && id < 2 * FLY;
    int n = mirror ? id - FLY : id;
    if(id >= 2 * FLY){                                               // embers on the wind, near us: discs of light, out of focus
        vec3 h = hash33(vec3(id, 51, 7)), g = hash33(vec3(id, 52, 7));
        float far_ = 0.7 + 3.6 * h.z, wide = 1.3 * far_, on = step(g.z, 0.02 + 0.05 * u_energy + 0.40 * STANDS);
        P = EYEAT + vec3(2.0 * wide * fract(h.x + (0.05 + 0.05 * g.x) * u_clock / wide) - wide, 2.6 * fract(h.y + (0.05 + 0.07 * g.y) * u_clock / 2.6) - 0.4, far_);
        P.xy += 0.14 * (vec2(tnoise(vec3(P.xy * 0.9, 0.23 * u_time + 9.0 * h.z)), tnoise(vec3(P.yx * 0.9, 0.23 * u_time + 5.0 * h.z))) - 0.5) * 2.0;
        if(on < 0.5 || P.y < 0.03) return;
        hot = 0.52 + 0.3 * g.x; power = 0.55 * (0.5 + 0.5 * sin(u_time * (1.5 + 3.0 * g.y) + TAU * g.x)) * smoothstep(2.2, 1.2, P.y); size = 0.0032 + 0.0030 * g.y;
    } else if(n < FOUNTAIN){
        vec3 h = hash33(vec3(n, 21, 7)), r = hash33(vec3(n, 22, 7));
        float lasts = 3.0 + 1.6 * h.z, turn = u_time / lasts + h.x, t = fract(turn) * lasts, round_ = floor(turn);
        t += drawn;
        vec3 g = hash33(vec3(n, 23.0, round_)), way = hash33(vec3(n % 37, 24.0, floor(u_time / 1.7 - t / 1.7)));
        float loud = specSoft(0.06 + 0.55 * r.z, min(t / 4.267, 0.98), 2.0), age = dropAge(), burst = u_drop * step(t, age), calm = 1.0 - smoothstep(0.0, 0.5, u_build);
        float high = (0.34 + 1.05 * loud * loud * (0.35 + 0.65 * u_energy)) * calm + burst * (0.95 + 1.25 * loud) * (0.75 + 0.6 * exp(-0.8 * max(age - t, 0.0)));
        // The blast: whatever was in the air as the drop began has made way, and all of it leaves the crater at once.
        float blast = step(age + drawn, t) * step(age, 4.4) * u_drop, lean = mix(0.04 + 0.24 * way.y, 0.40 * g.y, 0.30);
        if(blast > 0.5){
            t = age + 0.13 * (1.0 - exp(-age / 0.035)) - 0.10 * g.y * g.y + drawn;                                      // out within three frames of the beat
            high = 0.5 + 2.4 * g.x;
            lean = 0.06 + 0.60 * r.x * sqrt(h.y);
        }
        if(t < 0.0 || g.z > 0.07 + 0.30 * u_energy * calm + 0.62 * max(burst, blast)) return;
        // sheaves that lean each its own way, and what sprays out between them
        float a = TAU * mix(way.x, g.x, max(0.12 + 0.7 * step(0.86, r.x), blast));
        if(!thrown(throwing(high * (0.22 + 0.78 * sqrt(r.y)), lean, a), t, 0.30 * h.y, P, rests)) return;
        hot = 0.98 * exp(-t / (1.2 + 2.6 * h.y * h.y)); power = 0.30 * smoothstep(0.02, mix(0.35, 0.05, blast), t) * (1.0 + 0.9 * blast); size = 0.0042 + 0.0080 * pow(r.x, 5.0);
    } else if(n < FOUNTAIN + BEATS){
        int k = n - FOUNTAIN;
        vec4 beat = u_beats[k % 12];
        float t = beat.x + within(), who = beat.z;
        if(t < 0.0 || t > 4.4) return;
        vec3 h = hash33(vec3(k, 31.0, who)), g = hash33(vec3(k, 32.0, who)), way = hash33(vec3(k / 12 % 19, 33.0, who));
        float heavy = beat.y * (0.40 + 0.60 * u_energy + 0.35 * u_drop);
        if(h.z > 0.10 + 0.95 * heavy) return;
        t = max(t - 0.05 * g.z + drawn, 0.0);
        if(!thrown(throwing((0.42 + 1.25 * heavy) * (0.35 + 0.65 * mix(way.z, h.x, 0.5)), 0.08 + 0.42 * mix(way.y, g.y, 0.4), TAU * mix(way.x, g.x, 0.10)), t, 0.34 * h.y, P, rests)) return;
        hot = 1.05 * exp(-t / (1.2 + 2.4 * g.x)); power = 0.50 * (0.4 + 0.6 * heavy) * smoothstep(0.02, 0.25, t); size = 0.0048 + 0.0095 * pow(h.y, 5.0);
    } else {                                                         // the drop's bombs, each with the way it came drawn after it
        int k = (n - FOUNTAIN - BEATS) / 550;
        float x = (float((n - FOUNTAIN - BEATS) % 550) + 0.5) / 550.0, age = dropAge(), number = floor(u_time - age + 0.5);
        vec3 h = hash33(vec3(k, 41.0, number)), g = hash33(vec3(k, 42.0, number)), j = hash33(vec3(n, 43.0, number));
        float t = age - 0.04 - (k < 26 ? 0.55 * h.z * h.z : 0.8 + 7.0 * h.z);
        if(t < 0.0 || t > 7.0) return;
        t -= x * x * 0.62;                                           // this point of the trail was the bomb itself, so long ago
        if(t < 0.0) return;
        if(!thrown(throwing(1.1 + 2.3 * g.z, 0.16 + 0.62 * h.y, TAU * h.x), t, 0.5 * g.y, P, rests)) return;
        P += (0.012 + 0.055 * x) * (j - 0.5) + vec3(-0.07, 0.05, 0.0) * x * x;
        hot = (1.12 - 0.62 * x) * exp(-t / 5.0); power = 0.95 * sq(1.0 - x) + 0.09; size = (0.0125 - 0.0065 * sqrt(x)) * (0.75 + 0.6 * g.x);
        if(rests > 0.0) power *= step(x, 0.05);
    }
    P += vec3(AT.x, 0.0, AT.z) * (id < 2 * FLY ? 1.0 : 0.0);
    float lying = rests > 0.0 ? 0.62 * exp(-rests / 1.6) : 1.0;
    vec3 d = P - EYEAT;
    float away = length(d);
    light = molten(hot) * power * lying * (0.10 + 1.15 * hot * hot) * (id < 2 * FLY ? 0.35 + 0.65 * NOW : 1.0);
    wf_depth = away - 0.02;
    wf_soft = 0.04;
    if(mirror){                                                      // its image in the bay: seen where the ray to it goes through the water, and as that slopes
        float from = distance(P.xz, AT.xz), k = EYEAT.y / (EYEAT.y + P.y);
        vec3 W = vec3(EYEAT.xz + d.xz * k, 0.0);
        if(P.y < 0.02 || rests > 0.0 || distance(W.xy, AT.xz) < FOOT - 0.1 || (P.z > AT.z && P.y < cone(from) + 0.3)) return;
        light *= smoothstep(cone(from) + 0.02, cone(from) + 0.75, P.y) * smoothstep(-0.98, -0.80, HZ - FOC * (P.y + EYEAT.y) / d.z);       // none stands on the mirrored rim as on a line
        vec2 at = (W.xy - MID) / BAY + 0.5, e = vec2(0.0, 1.5 * u_sim_size.w);
        float slope = clamp((held(at + e).x - held(at - e).x) / (2.0 * e.y * BAY.y), -0.05, 0.05);
        vec2 small = vec2(tnoise(vec3(W.xy * vec2(3.0, 9.0), 0.8 * u_time)), tnoise(vec3(W.xy * vec2(7.0, 21.0), 1.3 * u_time + 5.0))) - 0.5;
        d.y = -EYEAT.y - P.y;
        away = length(d);
        d.y += away * (1.0 - k) * (0.050 * small.x + 0.045 * small.y + 2.0 * slope);
        d.x += away * (1.0 - k) * 0.012 * small.y;
        light *= 0.05 + 0.80 * pow(1.0 - EYEAT.y / (length(vec2(length(d.xz) * k, EYEAT.y))), 5.0);
        wf_depth = length(vec3(d.xz * k, EYEAT.y)) - 0.03;
        size *= 2.2;                                                 // broken up by the small waves: broader, and as much fainter
        light *= 0.16;
    }
    if(d.z < 0.2) return;
    p = vec2(d.x * FLIP, d.y) * FOC / d.z + vec2(0.0, HZ);
    radius = size * FOC / d.z;
    wf_blur = defocus(id < 2 * FLY ? 8.6 : away, 8.6, 0.0075);
}
#else
// ------------------------------------------------------------------------------------------------ the night
vec2 moonAt(){ float s = progress(); return vec2(1.06 - 0.36 * s, 0.17 + 0.60 * sqrt(s) * (1.0 - 0.12 * s)); }    // from the horizon's middle, in the picture
const float MOONR = 0.215;
// rd's own light, and no thing before it. soft: how much of the sky one look takes in, in the picture's measure.
vec3 sky(vec3 rd, float soft){
    vec2 at = rd.xy / max(rd.z, 0.08) * FOC;
    float up = max(at.y, 0.0), e = u_energy;
    vec3 c = C_BG * 0.10 + night() * (0.0065 + 0.030 * exp(-3.4 * up)) + dye(C_MID) * 0.030 * exp(-7.0 * up) * (0.5 + 0.7 * e);
    vec2 v = at - moonAt();
    float d = length(v);
    // stars, thick in one band; the moon drowns those beside it
    vec2 g = rot(-0.6 + 0.9 * u_seed) * at;
    float n = fbm3(vec3(g * 1.6, 4.0 + 9.0 * u_seed)), band = bell((g.y - 0.30) / 0.42), few = smoothstep(0.03, 0.5, up) * smoothstep(0.02, 0.6, d - MOONR) * smoothstep(0.02, 0.0, soft);
    c += mix(night(), dye(C_HI), n) * band * sq(smoothstep(0.35, 0.85, n)) * 0.055 * smoothstep(0.0, 0.5, up);
    if(few > 0.0) c += mix(vec3(1.0), dye(C_HI), 0.4) * few * (0.55 * stars(at, 14.0) * step(0.90, hash21(floor(at * 14.0) + 90.0)) + (0.20 + 0.25 * band * n) * stars(at + 3.1, 39.0) * step(0.72, hash21(floor((at + 3.1) * 39.0) + 60.0)));
    // the moon: the cover, as round as one, in its own light
    float body = smoothstep(MOONR + 0.0015 + soft, MOONR - 0.0015 - soft, d), over = max(d - MOONR, 0.0);
    vec2 q = v / MOONR * min(1.0, 0.985 / max(d / MOONR, 1e-3));
    q.x *= FLIP;
    if(body > 0.0){
        vec3 art = u_has_art > 0.5 ? pow(textureLod(u_art, 0.5 + 0.5 * vec2(q.x, -q.y), log2(float(textureSize(u_art, 0).x) * max(0.5 / (MOONR * u_res.y), 0.6 * soft))).rgb, vec3(2.2)) : moonlight() * 0.5;
        art *= clamp(0.30 / max(art_mean(), 0.02), 0.75, 1.9);
        c = mix(c, art_cap(art, 1.25) * (0.74 + 0.30 * sqrt(max(1.0 - dot(q, q), 0.0))) * (0.92 + 0.22 * e + 0.18 * u_kick * u_big), body);
    }
    c += moonlight() * (0.24 * exp(-over / 0.030) + 0.075 * exp(-over / 0.16) + 0.020 * exp(-over / 0.55)) * (1.0 - body) * (0.62 + 0.25 * e + 0.55 * u_level);
    // its halo: the sound wave now, from the foot of the moon up both sides, the left channel on the left
    if(over > 0.012 && over < 0.13){
        vec2 a = vec2(abs(v.x), v.y);
        float u = atan(a.x, -a.y) / PI, at_ = (0.06 + 0.88 * u) * 1024.0 - 0.5, i = floor(at_), s0 = 0.0, s1 = 0.0;
        bool right = v.x * FLIP > 0.0;
        for(float k = -14.0; k <= 15.0; k++){
            float x = (at_ - i - k) * PI / 15.5;
            vec2 w = texelFetch(u_wave, ivec2(clamp(i + k, 0.0, 1023.0), 0), 0).rg;
            float o = (right ? w.g : w.r) * step(abs(x), PI);
            s0 += o * (0.5 + 0.5 * cos(x)); s1 -= o * 0.5 * sin(x);
        }
        float rise = 0.060 * (0.45 + 0.55 * u_energy) * smoothstep(0.0, 0.05, u) * smoothstep(1.0, 0.95, u), away = d - MOONR - 0.050 - rise * s0 / 15.5;
        away /= sqrt(1.0 + sq(rise * s1 / 15.5 * PI / 15.5 * 0.88 * 1024.0 / (PI * MOONR)));
        c += mix(moonlight(), vec3(1.0), 0.45) * (0.62 * bell(away / (0.0022 + soft)) * 0.0022 / (0.0022 + soft) + 0.040 * exp(-abs(d - MOONR - 0.050) / 0.016)) * (0.18 + 1.15 * u_level) * (1.0 - 0.5 * u_build);
    }
    // land far off on both sides
    float hx = at.x * 1.3 + 5.0 * u_seed, hill = 0.010 + 0.030 * fbm(vec2(hx * 2.0, 1.0)) * smoothstep(0.10, 0.9, abs(at.x - 0.55));
    return mix(c, night() * 0.010, 0.85 * smoothstep(hill + 0.002 + soft, hill - 0.002 - soft, at.y));
}

// ------------------------------------------------------------------------------------------------ the cloud
// How thick it is at q (from the crater's lip, y up), and how far out of its middle that is: 0 .. 1 at its edge.
const mat3 TILT = mat3(0.00, 0.80, 0.60, -0.80, 0.36, -0.48, -0.60, -0.48, 0.64);
float FRONT;                                                         // how high the head of a young eruption has come
float ash(vec3 q, bool fine, out float rho){
    float y = q.y + 0.12;
    rho = 9.0;
    if(y < 0.0) return 0.0;
    float B = STANDS;
    q.x += mix(0.105, 0.034, B) * y * y;                             // the wind takes it away from the moon
    float R = mix(0.13 + 0.135 * y, 0.33 + 0.30 * y, sqrt(B)), stem = length(q.xz) / R;
    float cap = length(vec3(q.x, (y - 0.78 * FRONT) * 1.20, q.z)) / (0.36 + 0.40 * FRONT) + 2.2 * (1.0 - smoothstep(0.05, 0.5, B));
    rho = smin(stem, cap, 0.45) + 1.6 * smoothstep(FRONT - 0.15, FRONT + 0.55, y);
    if(rho > 1.5) return 0.0;
    float least = mix(0.42, 0.72, B), grow = mix(0.15, 0.17, B), S = least + grow * y;                                  // its heads grow as they rise
    vec3 u = TILT * vec3(q.x / S, log(1.0 + y * grow / least) / grow - RISEN / least * 0.62, q.z / S + 7.0 * u_seed) * 0.235;
    vec4 n = textureLod(u_billow, u, fine ? 0.0 : 1.0);
    float d = n.r + 0.55 * (n.g - 0.5) - 0.24 - 0.62 * rho * rho * (1.0 - 0.25 * B);
    if(fine && d > -0.12) d -= 0.26 * (1.0 - textureLod(u_billow, u * 3.1 + 0.4 * n.a, 0.0).g) * (1.0 - sat(2.0 * d));   // small heads eat into the edge of the large
    return sat(d * 3.4) * mix(0.30 * (0.35 + 0.65 * u_energy) * smoothstep(3.4, 0.7, y), 1.0, smoothstep(0.02, 0.35, B));
}
// Lightning in it, on the heavy beats while it stands: where each flash is, and how bright.
vec4 flash_(int k){
    vec4 beat = u_beats[k];
    float t = beat.x + within();
    vec3 h = hash33(vec3(beat.z, 61, 7));
    float on = step(0.35, beat.y) * step(0.42, h.z) * smoothstep(0.35, 0.7, STANDS) * smoothstep(0.7, 1.2, dropAge());
    on *= exp(-t / 0.075) * (0.55 + 0.45 * cos(TAU * t / 0.055));                                                        // it flickers as it goes out
    float y = 0.7 + 1.5 * h.y;
    return vec4((h.x < 0.5 ? -1.0 : 1.0) * (0.10 + 0.13 * y), y, -0.12 - 0.10 * y, t < 0.5 ? on : 0.0);
}
vec3 smoke(vec3 o, vec3 rd, float far_, vec3 col, float px){
    vec3 c = AT + vec3(0.0, TOP - 0.10, 0.0);
    float wide = mix(1.4, 2.7, STANDS), t0 = max((c.z - wide - o.z) / rd.z, 0.0), t1 = min((c.z + wide - o.z) / rd.z, far_);
    vec3 a = o + rd * (c.z - o.z) / rd.z - c;                        // where it goes by the crater's own plane
    if(rd.z < 0.05 || t1 <= t0 || a.x < -5.4 || a.x > 3.2 || a.y + wide * 0.9 < -0.2) return col;
    const int N = 42;
    float dt = (t1 - t0) / float(N), t = t0 + dt * fract(ign(gl_FragCoord.xy) + 0.618 * floor(u_time * 60.0)), T = 1.0;
    vec3 sum = vec3(0.0), fire = molten(0.80), glow_ = molten(0.60), moon = grey(moonlight(), 0.72), air = grey(night(), 0.65);
    moon = mix(moon, moon * glow_ / max(luma(glow_), 0.05), 0.35);
    vec3 toMoon = normalize(vec3(moonAt() / FOC, 1.0)), rim = normalize(vec3(0.72, 0.42, -0.12));
    vec4 f0 = flash_(0), f1 = flash_(1), f2 = flash_(2);
    float thick = mix(5.0, 9.5, STANDS), hot = HEAT, lit = 0.55 + 0.45 * hot;
    for(int i = 0; i < N; i++, t += dt){
        vec3 q = o + rd * t - c;
        float rho, d = ash(q, true, rho);
        if(d < 0.006) continue;
        // the fire under it, the moon beside it, what comes down from the sky, and its own lightning
        vec3 to = vec3(0.0, 0.02, 0.0) - q;
        float away = length(to), r1, r2;
        to /= away;
        float s1 = ash(q + to * 0.15, false, r1) + 0.8 * ash(q + to * 0.42, false, r2), s2 = ash(q + rim * 0.13, false, r1) + 1.2 * ash(q + rim * 0.38, false, r2);
        float under = exp(-1.55 * s1) * (0.10 + 0.90 * exp(-0.6 * rho * rho));
        vec3 l = mix(glow_, fire, exp(-away / 0.8)) * lit * hot * under * (1.05 / (0.16 + away * away) + 0.30 / (0.4 + away));
        l += moon * 0.17 * exp(-1.9 * s2) * (0.75 + 0.35 * u_energy);
        l += air * (0.020 + 0.018 * sat(0.5 + 0.4 * q.y));
        l += molten(0.95) * 0.9 * smoothstep(0.55, 0.0, q.y) * bell(rho / 0.8) * hot * STANDS;                             // white hot where it leaves the crater
        vec3 bolt = mix(dye(C_HI), vec3(1.0), 0.55);
        l += bolt * 1.5 * (f0.w * exp(-2.6 * distance(q, f0.xyz)) + f1.w * exp(-2.6 * distance(q, f1.xyz)) + f2.w * exp(-2.6 * distance(q, f2.xyz)));
        float k = 1.0 - exp(-d * thick * dt);
        sum += T * k * l;
        T *= 1.0 - k;
        if(T < 0.015) break;
    }
    return col * T + sum;
}
// The bolts themselves, drawn on the cloud's near side.
vec3 bolts(vec3 rd){
    vec3 c = vec3(0.0);
    for(int k = 0; k < 3; k++){
        vec4 f = flash_(k);
        if(f.w < 0.02) continue;
        vec3 a = AT + vec3(0.0, TOP - 0.10, 0.0) + f.xyz - EYEAT, h = hash33(vec3(u_beats[k].z, 62, 7));
        vec2 at = rd.xy / rd.z * FOC, A = a.xy / a.z * FOC, B = A + vec2(0.16 * (h.x - 0.5) - 0.05 * sign(f.x), -0.17 - 0.13 * h.y);
        float u = sat(dot(at - A, B - A) / dot(B - A, B - A)), who = 7.0 * h.z;
        vec2 w = vec2(tnoise(vec3(u * 6.0, who, 1.0)) - 0.5, 0.0) * 0.085 + vec2(tnoise(vec3(u * 21.0, who, 4.0)) - 0.5, 0.0) * 0.030;
        float d = length(at - mix(A, B, u) - w * smoothstep(0.0, 0.12, u));
        c += mix(dye(C_HI), vec3(1.0), 0.65) * f.w * (1.9 * bell(d / 0.0022) + 0.12 * exp(-d / 0.028)) * (1.0 - 0.7 * u);
    }
    return c;
}

// ------------------------------------------------------------------------------------------------ the ground and the water
float land(vec3 o, vec3 d){                                          // how far a ray goes before it meets the mountain, -1 if it does not
    vec2 q = o.xz - AT.xz;
    float a = dot(d.xz, d.xz), b = dot(q, d.xz), k = b * b - a * (dot(q, q) - sq(FOOT + 0.05));
    if(k <= 0.0) return -1.0;
    float t = max((-b - sqrt(k)) / a, 0.0), end = (-b + sqrt(k)) / a, was = t;
    for(int i = 0; i < 72 && t < end; i++){
        vec3 p = o + d * t;
        if(p.y > TOP + 0.20 && d.y > 0.0) return -1.0;
        float h = p.y - height(p.xz - AT.xz, 1.0);
        if(h < 0.0010 * t) return t;
        was = t;
        t += max(0.42 * h, 0.0035 * t);
    }
    return -1.0;
}
vec3 rock(vec3 P, vec3 rd, float t, float px){
    vec2 q = P.xz - AT.xz;
    float r = length(q), s = max(0.003, 0.7 * px * t), h = height(q, 1.0), rill = RILL, i, x = valley(q, r, i);
    vec3 n = normalize(vec3(h - height(q + vec2(s, 0.0), 1.0), s, h - height(q + vec2(0.0, s), 1.0)));
    vec4 g = textureLod(u_billow, vec3(q.x, h, q.y) * 0.61, 0.0);
    // the valleys lie in their own shade
    float hollow = (0.40 + 0.60 * smoothstep(0.02, 0.30, abs(x))) * (1.0 - 0.72 * rill) * (0.55 + 0.45 * smoothstep(0.75, 0.30, g.g)), wet = smoothstep(0.10, 0.02, P.y);
    vec3 alb = vec3(0.030 + 0.045 * g.a) * mix(vec3(1.0), dye(C_LOW), 0.30) * (1.0 - 0.55 * wet);
    vec3 moon = normalize(vec3(0.78, 0.50, -0.38));
    vec3 col = alb * moonlight() * (1.55 * pow(sat(dot(n, moon)), 1.5) + 0.03) * (0.25 + 0.75 * hollow) * (0.9 + 0.3 * u_energy);
    col += alb * night() * 0.20 * (0.45 + 0.55 * n.y) * hollow;
    // the crater's light down the slopes, from as high as the fountain stands
    vec3 fire = vec3(AT.x, TOP + 0.20 + 0.75 * HEAT, AT.z) - P;
    float df = dot(fire, fire);
    col += alb * molten(0.68) * HEAT * (0.35 + 0.65 * HEAT) * 7.5 * sat(0.10 + dot(n, fire / sqrt(df))) / (0.25 + 1.35 * df) * (0.35 + 0.65 * hollow);

    // the rivers: melt in the valley's bottom, white where it runs fastest, a crust that tears and drifts down with it
    float down = stepsDown(r), f = fract(i * 0.618 + 0.13), own = hash11(i + 40.0 + 31.0 * u_seed);
    vec3 hear = heard_(mix(0.05, 0.85, f), down);
    float reach = (0.9 + 3.6 * own) * (0.35 + 0.85 * FILL), full = smoothstep(reach + 0.25, reach - 0.35, down) * FILL * step(0.10, own);
    full *= smoothstep(0.0, 0.5, down - 4.5 * smoothstep(0.02, 0.75, u_build));                                           // a build-up drains them from the top
    if(dropAge() < 3.0) full = max(full, smoothstep(0.15, -0.35, down - 2.6 * dropAge()) * step(0.10, own));              // and the drop fills them again from there
    float d = abs(x) * TAU * r / RIVERS, wide = (0.020 + 0.0135 * r) * (0.50 + 0.95 * hash11(i + 60.0)) * (0.55 + 0.45 * full), foot = 0.7 * px * t;
    float along = down * 1.25 - 0.42 * u_clock;
    vec4 c1 = textureLod(u_billow, vec3(x * r * 1.5, along * 0.55, 0.17 * i), 0.0), c2 = textureLod(u_billow, vec3(x * r * 4.1, along * 1.6, 0.17 * i + 0.4), 0.0);
    float runs = smoothstep(wide + foot, 0.55 * wide - foot, d + 0.6 * wide * (c1.a - 0.5)), seam = smoothstep(0.62, 0.30, 0.6 * c1.g + 0.4 * c2.g), core = smoothstep(0.55 * wide, 0.0, d);
    // its pitch now: up at once, down in a fifth of a second. As far as that it burns
    float pitch = mix(0.05, 0.85, f), loud = max(specSoft(pitch, 0.0, 1.0), max(0.90 * specSoft(pitch, 0.05 / 4.267, 1.4), 0.72 * specSoft(pitch, 0.13 / 4.267, 1.8)));
    float level = sat((loud - 0.16) / 0.72), burns = smoothstep(0.0, 0.10, level) * smoothstep(4.1 * level + 0.35, 4.1 * level - 0.55, down) * (0.35 + 0.85 * level);
    float melt = full * (0.16 + 0.12 * u_energy + 1.25 * burns + 1.3 * hear.y + 0.18 * u_drop), cool = exp(-0.20 * down);
    float heat_ = sat((0.12 + 0.30 * seam + 0.20 * core + 0.34 * burns + 0.40 * hear.y) * (0.62 + 0.38 * cool));
    col = mix(col, molten(heat_) * (0.10 + 1.25 * heat_ * heat_) * (0.35 + 0.65 * seam + 0.5 * core) * (0.22 + 1.05 * melt) * 1.35, runs * smoothstep(0.02, 0.35, full));
    col += molten(0.46) * full * melt * (0.55 * exp(-max(d - wide, 0.0) / (0.030 + 0.020 * r)) + 0.12 * exp(-d / 0.20)) * (0.10 + 2.2 * alb.r * 14.0 * hollow) * 0.38 * (1.0 - runs);
    // inside the crater
    col += molten(0.85) * HEAT * 1.6 * smoothstep(RIM, 0.30 * RIM, r);
    // where the surf runs up
    col += moonlight() * 0.05 * bell((P.y - 0.012 - 0.010 * sin(1.1 * u_time + 5.0 * x * r)) / 0.008);
    return mix(col, night() * 0.022 + molten(0.5) * 0.010 * HEAT, 0.22 * smoothstep(5.0, 11.0, t));                        // the air between
}
// How the water slopes at W. far_: how far off it is.
vec2 slopes(vec2 W, float far_){
    vec4 s = swell((W - MID) / BAY + 0.5);
    vec2 g = clamp(s.yz / BAY * 1.0, -0.35, 0.35), at = W * vec2(1.0, 1.0);
    // the wind's ripples: three trains of noise, finer and fainter
    float wind = 0.40 + 0.40 * u_energy;
    vec3 a = vec3(at * vec2(2.2, 4.4) + vec2(0.06, 0.18) * u_time, 0.10 * u_time), b = vec3(at.yx * vec2(9.0, 5.2) - vec2(0.24, 0.1) * u_time, 0.18 * u_time + 7.0), c = vec3(at * vec2(13.0, 27.0) + vec2(0.12, 0.4) * u_time, 0.35 * u_time);
    float n0 = tnoise(a), n1 = tnoise(b), n2 = tnoise(c);
    vec2 r = 0.026 * vec2(tnoise(a + vec3(0.2, 0.0, 0.0)) - n0, tnoise(a + vec3(0.0, 0.2, 0.0)) - n0) / 0.2 * 1.3;
    r += 0.020 * vec2(tnoise(b + vec3(0.0, 0.2, 0.0)) - n1, tnoise(b + vec3(0.2, 0.0, 0.0)) - n1) / 0.2 * smoothstep(9.0, 3.0, far_);
    r += 0.014 * vec2(tnoise(c + vec3(0.2, 0.0, 0.0)) - n2, tnoise(c + vec3(0.0, 0.2, 0.0)) - n2) / 0.2 * smoothstep(5.0, 1.5, far_);
    return (g + r * wind) / (1.0 + 0.030 * far_ * far_);
}

vec4 scene(vec2 p, vec2 uv){
    setup();
    float age = dropAge(), px = 1.0 / (FOC * 0.5 * u_res.y);
    FRONT = age < 60.0 ? 0.60 + 4.7 * (1.0 - exp(-age / 0.85)) + 0.25 * age : 9.0;
    if(STANDS < 0.03) FRONT = 9.0;
    vec3 o = EYEAT, d = normalize(vec3(p.x * FLIP, p.y - HZ, FOC)), col, gain = vec3(1.0), add = vec3(0.0);
    float first = 1e3, soft = 0.0, t = land(o, d), tw = d.y < 0.0 ? -o.y / d.y : 1e4;
    if(tw < 60.0 && (t < 0.0 || tw < t)){                            // the bay: go on from there
        vec3 W = o + d * tw;
        first = tw;
        vec2 g = slopes(W.xz, tw);
        vec3 n = normalize(vec3(-g.x, 1.0, -g.y)), r = reflect(d, n);
        r.y = abs(r.y) + 1e-3;
        float f = 0.02 + 0.98 * pow(1.0 - sat(-dot(d, n)), 5.0), shore = distance(W.xz, AT.xz) - FOOT;
        gain = vec3(f) * 0.90;
        add = night() * 0.0042 + molten(0.45) * HEAT * 0.022 * exp(-max(shore, 0.0) / 0.55);
        o = W + vec3(0.0, 0.002, 0.0);
        d = normalize(r);
        soft = 0.004 + 0.0016 * tw;
        t = land(o, d);
    } else if(t > 0.0) first = t;
    float way = t > 0.0 ? t : 1e3;
    col = t > 0.0 ? rock(o + d * t, d, t + (first < 1e3 && soft > 0.0 ? first : 0.0), px) : sky(d, soft);
    col = smoke(o, d, way, col, px);
    if(t < 0.0){
        col += bolts(d) * (soft > 0.0 ? 0.6 : 1.0);
        // the glow over the crater, and the blast: a breath of light that runs out through the air
        vec3 c = AT + vec3(0.0, TOP - 0.02, 0.0) - EYEAT;
        vec2 v = d.xy / d.z * FOC - c.xy / c.z * FOC + vec2(0.0, soft > 0.0 ? 0.0 : 0.0);
        col += molten(0.72) * HEAT * (0.16 * exp(-dot(v * vec2(0.8, 1.5), v * vec2(0.8, 1.5)) / 0.004) + 0.060 * exp(-length(v) / 0.10) + 0.016 * exp(-length(v) / 0.42));
        if(age < 1.3){
            float x = (length(v) - 0.06 - 1.7 * age) / (0.05 + 0.16 * age);
            col += mix(molten(0.8), vec3(1.0), 0.2) * (x < 0.0 ? exp(1.3 * x) : bell(1.6 * x)) * 0.085 * exp(-3.0 * age) * smoothstep(0.0, 0.05, age);
        }
    }
    col = col * gain + add;
    wf_depth = first;
    wf_blur = min(defocus(first, 8.6, 0.0075), 0.0);                 // what is near us is out of focus; behind the mountain all is sharp
    return vec4(max(col, 0.0), 0.0);
}
#endif
#endif
