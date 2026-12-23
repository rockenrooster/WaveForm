/* meta
{"title": "Volcano", "family": "nature", "roles": ["pick"], "energy": 3, "mood": [0.72, 0.30],
 "demo_palette": "ember", "affinity": ["volcano", "lava", "eruption", "magma", "crater"],
 "cover": "world", "disc": [0.72, 0.36, 0.22], "rings": ["none"], "particles": 441000,
 "lens": ["depth", "focus", "streaks"], "sim": {"size": [384, 230], "rate": 240},
 "clock": [0.45, 0.0, 1.35], "hit_soft": 0.3, "ring_soft": 0.6,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.0, "rim": 0.0, "pulse": 0.0},
 "post": {"bloom": 0.66, "threshold": 0.80, "vignette": 0.46, "ca": 0.10, "grain": 0.42, "punch": 0.22, "punch_impact": 0.45, "flash": 0.08}}
*/
// Volcano. A mountain of fire at night across a bay. The cover is the moon, far away behind haze and drifting cloud, and all of it stands in the water.
//
// After jaserand-1985's look of that name (their fork of WaveForm): the rivers that are the notes, the lava that sinks before a drop and the drop
// that is the eruption are their idea. Made anew for the owner ("FULLY remaster it like we did with Saturn", "replace bird with volcano explosion"),
// and once more after the first drafts: "badge can be more like the moon in the distant sky, less visible because of atmospheric fog", "need to have
// a lot more detail, look more epic and cinematic, slower lava flows".
//
// What the song does here:
//   the notes      are the rivers of lava, each with a pitch of its own. A note lets hot rock out at the crater, and that creeps down the valley, slower
//                  the lower it is: what glows on the mountain is the last half a minute of the song, the newest at the top. The river whose pitch
//                  sounds now burns brighter along its upper part, up at once and slow to go.
//   its loudness   is the fountain in the crater: every spark is thrown as high as the song was loud when it left. It falls back on the slopes, lies
//                  there glowing, rolls a little and goes out. The light on the slopes, on the clouds and in the water is the song's level now.
//   the wave       runs over the bay toward us: every light's reflection is drawn aside by it, the nearest water the wave's beginning.
//   a kick         flares the crater, throws a handful of rocks of its own, as many and as high as it is heavy, and sends a wave out over the bay from
//                  the shore.
//   a build-up     lets the lava sink: nothing more comes over the lip, the rivers go dark from the top, and the water begins to tremble.
//   a drop         is the eruption: a cloud of ash that boils up from the crater out of the picture, lit from below by the fire and from inside by
//                  lightning, bombs that draw their arcs and hit the slopes and the bay, one wave that runs out over the water, and fresh lava in every
//                  river. When it is over the cloud thins for half a minute and the wind takes it.
//   the song's way is the moon: it rises out of the haze at the beginning and stands high at the end, and we go slowly along the shore.
//   the seed       says on which side the mountain stands, how its valleys run and what stars there are.
//
// The mountain is a height over the ground (height), met by walking the ray (land); snow lies where it is level enough and nothing burns. The bay is a
// flat mirror whose slopes come from a real simulation of water (sim.glsl's water()) and from the wind's small ripples; a ray that meets it goes on from
// there, so whatever there is is mirrored in it. The ash, the clouds that lie against the mountain and the steam where lava meets the sea are volumes of
// billows (u_billow). The rocks that fly are particles with a flight worked out from their throw; each has a twin in the water.
// The simulation, from its lowest row up: row 0 what a frame cannot know (how much of an eruption stands over the crater, how far it has risen, how full the
// rivers are, the crater's heat); row 1 the sound wave as something heavy takes it; rows 3 to 23 the rivers, from the lip to the sea; from row 30 on the bay.

const float FOC = 1.75, HZ = -0.40, EYE = 0.44;                      // the lens, where the horizon stands in the picture, how high over the water we are
const vec3 AT = vec3(-1.62, 0.0, 9.4);                               // the mountain's middle
const float TOP = 4.20, RIM = 0.50, FOOT = 5.20;
const float RIVERS = 21.0, LONG = 4.90;                              // how many round it; how far down their cells go
const vec2 BAY = vec2(12.8, 6.6), MID = vec2(-0.5, 3.0);             // what the simulation covers of the water (x, z), and its middle
const float SEA = 30.0, DEEP = 200.0;                                // its first row, and how many it has
const float PULL = 2.3;                                              // what a rock falls by
const vec3 MOONWAY = vec3(0.86, 0.40, -0.22);                        // where the moonlight on the ground comes from: the side the moon is on, and a little behind us

float sq(float x){ return x * x; }
float bell(float x){ return exp(-x * x); }
float FLIP;                                                          // -1: the mountain stands on the right
float NOW;                                                           // the fire's light on this frame, about 1: the level and the kick, with no memory
float STANDS, RISEN, FILL, HEAT;                                     // the memory: how much of an eruption stands, how far its billows have come up, how full the rivers are, the crater's heat
vec3 EYEAT;
vec2 pool(vec2 W){ vec2 at = (W - MID) / BAY + 0.5; return vec2(at.x, (SEA + at.y * DEEP) * u_sim_size.w); }        // a place on the water, in the grid

float within(){ return u_time - u_dt * round(u_time / u_dt); }       // this sub-sample's moment in its frame, seconds
float dropAge(){ return u_drop_age + within(); }

void setup(){
    FLIP = u_seed < 0.5 ? 1.0 : -1.0;
    vec4 m = texelFetch(u_sim, ivec2(0), 0);
    STANDS = m.x; RISEN = m.y; FILL = m.z; HEAT = m.w;
    NOW = (0.42 + 1.05 * u_level * u_level + 0.30 * u_level) * (1.0 + 1.15 * u_kick * (0.35 + 0.65 * u_big));
    HEAT *= NOW;
    // we go along the shore, slowly, and a little up and down as from a boat
    float s = progress(), w = u_time;
    EYEAT = vec3(0.62 * cos(PI * s) + 0.20 * sin(0.061 * w + 2.0), EYE + 0.10 * sin(0.043 * w + 1.0), 0.55 * smoothstep(0.0, 1.0, s) - 0.30 + 0.16 * sin(0.037 * w));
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
    return r > RIM ? TOP * pow(1.0 - u, 1.55) - 0.14 * smoothstep(FOOT - 0.7, FOOT + 0.2, r) : TOP - 0.85 * (1.0 - sq(r / RIM));
}
float round_at(float y){ return RIM + (FOOT - RIM) * (1.0 - pow(sat(y / TOP), 1.0 / 1.55)); }     // how far from its middle the slope is at a height
// Which river's valley a place lies in, and where across it: -0.5 .. 0.5. It winds, but never so much that a river would run uphill.
float valley(vec2 P, float r, out float i){
    vec2 d = P / max(r, 1e-3);
    float s = 13.0 * u_seed;
    float w = 1.2 * tnoise(vec3(d * 1.2, r * 0.55 + s)) + (0.46 * tnoise(vec3(d * 2.1, r * 1.6 + s + 3.0)) + 0.16 * tnoise(vec3(d * 5.0, r * 3.9 + s))) * smoothstep(0.5, 1.6, r);
    float a = atan(P.y, P.x) / TAU * RIVERS + w;
    i = mod(floor(a), RIVERS);
    return fract(a) - 0.5;
}
float ASK = -1e3;                                                    // how high the one who asks stands: far over it the fine things are left out
float RILL, FINE;                                                    // how deep in a rill the place lies that was last asked for, 0 .. 1; and how rough it is there
float height(vec2 P, float fine){
    float r = length(P), i, x = valley(P, r, i), h = cone(r);
    float up = smoothstep(FOOT + 0.3, FOOT - 1.7, r) * smoothstep(0.34, 1.1, r), s = 13.0 * u_seed;
    vec2 d = P / max(r, 1e-3);
    // the great shoulders and spurs: no side is like another
    float spur = tnoise(vec3(d * 1.9, 0.30 * r + s + 20.0)), lump = tnoise(vec3(P * 0.72, 1.0 + s));
    h += up * (0.62 * (spur - 0.5) * smoothstep(0.7, 2.6, r) + 0.46 * (lump - 0.5));
    h += up * (0.034 + 0.066 * r) * (pow(abs(2.0 * x), 1.15) - 0.50) * (0.50 + 1.0 * tnoise(vec3(P * 0.8, 5.0)));       // sharp ridges between the valleys
    // the lip is broken, and lower where the great river goes over it, toward us
    h += 0.30 * bell((r - RIM - 0.05) / 0.20) * (tnoise(vec3(P * 3.1, 2.0 + s)) - 0.50) - 0.34 * bell((d.x - 0.22) / 0.42) * step(d.y, 0.0) * bell((r - RIM) / 0.30);
    // what the rain has cut: rills that run down from the top, finer ones between them
    RILL = pow(1.0 - abs(2.0 * tnoise(vec3(d * 4.7 + 0.35 * tnoise(vec3(P * 2.0, s)), 0.50 * r + s)) - 1.0), 2.5);
    h -= up * 0.150 * RILL * (0.4 + 0.25 * r);
    FINE = 0.5;
    if(fine > 0.0 && ASK - h < 0.26){
        float a = pow(1.0 - abs(2.0 * tnoise(vec3(d * 12.0, 1.0 * r + s + 4.0)) - 1.0), 2.0), b = pow(1.0 - abs(2.0 * tnoise(vec3(d * 29.0, 2.1 * r + s + 9.0)) - 1.0), 2.0);
        h -= up * (0.066 * a + 0.028 * b) * (0.45 + 0.22 * r);
        RILL = max(RILL, max(0.75 * a, 0.5 * b));
        // rock on rock: crags that stand out in bands, blocks, rubble
        vec4 c = textureLod(u_billow, vec3(P.x, 1.5 * h, P.y) * 0.52, 0.0), e = textureLod(u_billow, vec3(P.y, 1.7 * h, P.x) * 1.9 + 0.37, 0.0), f = textureLod(u_billow, vec3(P.x, 2.1 * h, P.y) * 6.3 + 0.71, 0.0);
        float rough = smoothstep(FOOT + 0.35, FOOT - 0.4, r) * smoothstep(0.1, 0.5, r), band = abs(fract(h * 2.6 + 0.9 * c.r) - 0.5);
        h += rough * (0.092 * (0.5 - c.g) + 0.046 * (0.5 - c.b) + 0.030 * (0.5 - e.g) + 0.016 * (0.5 - e.b) + 0.009 * (0.5 - f.g) + 0.030 * smoothstep(0.10, 0.32, band) * smoothstep(0.35, 0.65, c.r));
        FINE = 0.45 * c.g + 0.30 * e.g + 0.25 * f.g;
    }
    return h;
}
// How far down the mountain a place is, in steps from the lip.
float stepsDown(float r){ return max(r - RIM, 0.0); }

// ---- the rivers. Each has a row in the simulation: x its heat there, y how much lava lies there, z how loud its pitch is now, the same all along.
float pitchOf(float i){ return mix(0.05, 0.85, fract(i * 0.618 + 0.13)); }
float widthOf(float i){ float h = hash11(i + 60.0 + 31.0 * u_seed); return 0.42 + 1.15 * h * h * h + 1.05 * bell((i - 17.0) / 0.8) + 0.35 * bell((i - 14.0) / 0.7); }  // (the great one comes down toward us)
float reachOf(float i){ return min(1.1 + 4.4 * hash11(i + 40.0 + 31.0 * u_seed) + 4.0 * bell((i - 17.0) / 0.8), 6.0); }           // how far down it can get at all
float pace(float down){ return 0.25 * exp(-down / 2.6); }                                                                   // how fast it creeps, a second: slower the lower it is
float since(float down){ return 10.4 * exp(down / 2.6); }                                                                    // and how long it has been on the way, but for a constant
vec4 river(float i, float down){ return held(vec2(sat(down / LONG), (3.5 + i) * u_sim_size.w)); }
// The sound wave on the water: u from us (0) to the horizon (1).
float wire(float u){ vec4 c = held(vec2(clamp(u, 0.002, 0.998), 1.5 * u_sim_size.w)); return (c.x + c.y * u_ahead) * smoothstep(0.0, 0.12, u) * smoothstep(1.0, 0.70, u); }

#ifdef WF_SIM
void tick(ivec2 c, out vec4 a, out vec4 b){
    b = vec4(0.0);
    float dt = u_tick_dt, age = u_drop_age + u_late;
    if(c.y >= 3 && c.y < 3 + int(RIVERS)){                           // the rivers: what comes over the lip creeps down, and cools
        float i = float(c.y - 3), down = (float(c.x) + 0.5) * u_sim_size.z * LONG, f = pitchOf(i);
        vec4 m = cell(c), up = cell(c - ivec2(1, 0));
        if(u_tick < 0.5){ a = vec4(0.42 * exp(-0.30 * down), smoothstep(0.75, 0.55, down / reachOf(i)), 0.0, 0.0); return; }
        float now = max(specSoft(f, 0.0, 1.2), 0.94 * specSoft(f, 0.0075, 1.6)), about = specSoft(f, 0.06, 4.5), l = sat((now - 0.14) / 0.74 + 0.7 * (now - about));
        float flows = (0.45 + 0.55 * smoothstep(0.05, 0.60, u_energy)) * (1.0 - smoothstep(0.02, 0.45, u_build));
        a.z = m.z + dt * (l - m.z) * (l > m.z ? 20.0 : 2.4);
        if(c.x == 0) up = vec4(flows * (0.20 + 0.95 * sq(a.z) + 0.35 * u_drop), flows, 0.0, 0.0);
        float v = pace(down) * (1.0 + 1.1 * u_drop * exp(-age / 6.0)) / (LONG * u_sim_size.z);
        a.x = m.x + dt * (v * (up.x - m.x) - 0.026 * m.x);
        a.y = m.y + dt * v * (up.y * smoothstep(1.02, 0.90, down / reachOf(i)) - m.y);
        a.w = 0.0;
        return;
    }
    if(c.y == 1){                                                    // the sound wave, as a heavy string takes it
        float u = (float(c.x) + 0.5) * u_sim_size.z * 1024.0 - 0.5, i = floor(u), s = 0.0;
        for(float k = -12.0; k <= 13.0; k++){
            float x = (u - i - k) * PI / 13.5;
            s += dot(texelFetch(u_wave, ivec2(clamp(i + k, 0.0, 1023.0), 0), 0).rg, vec2(0.5)) * (0.5 + 0.5 * cos(x)) * step(abs(x), PI);
        }
        vec4 m = cell(c), l = cell(ivec2(max(c.x - 1, 0), 1)), r = cell(ivec2(min(c.x + 1, int(u_sim_size.x) - 1), 1));
        float to = 2.0 * s / 13.5, K = 30.0;
        a = vec4(0.0);
        a.y = m.y + dt * (K * K * (to - m.x) - 2.0 * K * m.y + 5000.0 * (l.x + r.x - 2.0 * m.x) + 30.0 * (l.y + r.y - 2.0 * m.y));
        a.x = m.x + dt * a.y;
        return;
    }
    if(c.y < int(SEA)){
        a = vec4(0.0);
        if(c.y > 0 || c.x > 0) return;
        vec4 m = u_tick < 0.5 ? vec4(0.0, 3.0, 0.4, 0.3) : cell(c);
        float stands = u_drop * (0.62 + 0.38 * smoothstep(0.35, 0.85, u_big)), lava = (0.34 + 0.66 * smoothstep(0.05, 0.60, u_energy)) * (1.0 - smoothstep(0.0, 0.55, u_build));
        float heat = 0.30 * (1.0 - u_build) + 0.45 * sq(u_level) + 0.55 * u_kick * (0.2 + 0.8 * u_big) + 0.75 * u_drop + 0.5 * smoothstep(0.85, 1.0, u_build);
        a.x = m.x + dt * (stands > m.x ? 7.0 * (stands - m.x) : -0.085 * m.x);
        a.y = m.y + dt * (0.11 + 0.10 * u_energy + a.x * (0.28 + 2.3 * exp(-0.85 * min(age, 20.0))));
        a.z = m.z + dt * (lava - m.z) * (lava > m.z ? 0.8 : 1.7);
        a.w = m.w + dt * (heat - m.w) * (heat > m.w ? 26.0 : 3.0);
        return;
    }
    vec2 on = (vec2(c) + 0.5 - vec2(0.0, SEA)) / vec2(u_sim_size.x, DEEP), P = (on - 0.5) * BAY + MID;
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
    vec2 e = abs(on - 0.5), h = water(c, 46.0, 20.0, 0.42 + 9.0 * smoothstep(0.42, 0.5, max(e.x, e.y)), push);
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

// How far the sound wave on the bay draws a reflection aside at this height of the picture.
float aside(float y){ float u = sat((y + 1.0) / (HZ + 1.0)); return 0.17 * (1.0 - 0.75 * u) * wire(u); }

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
        float far_ = 1.0 + 3.6 * h.z, wide = 1.3 * far_, on = step(g.z, 0.02 + 0.04 * u_energy + 0.30 * STANDS);
        P = EYEAT + vec3(2.0 * wide * fract(h.x + (0.05 + 0.05 * g.x) * u_clock / wide) - wide, 2.6 * fract(h.y + (0.05 + 0.07 * g.y) * u_clock / 2.6) - 0.4, far_);
        P.xy += 0.14 * (vec2(tnoise(vec3(P.xy * 0.9, 0.23 * u_time + 9.0 * h.z)), tnoise(vec3(P.yx * 0.9, 0.23 * u_time + 5.0 * h.z))) - 0.5) * 2.0;
        if(on < 0.5 || P.y < 0.03) return;
        hot = 0.52 + 0.3 * g.x; power = 0.30 * (0.5 + 0.5 * sin(u_time * (1.5 + 3.0 * g.y) + TAU * g.x)) * smoothstep(2.2, 1.2, P.y); size = 0.0032 + 0.0030 * g.y;
    } else if(n < FOUNTAIN){
        vec3 h = hash33(vec3(n, 21, 7)), r = hash33(vec3(n, 22, 7));
        float lasts = 3.0 + 1.6 * h.z, turn = u_time / lasts + h.x, t = fract(turn) * lasts, round_ = floor(turn);
        t += drawn;
        vec3 g = hash33(vec3(n, 23.0, round_)), way = hash33(vec3(n % 37, 24.0, floor(u_time / 1.7 - t / 1.7)));
        float loud = specSoft(0.06 + 0.55 * r.z, min(t / 4.267, 0.98), 2.0), age = dropAge(), burst = u_drop * step(t, age), calm = 1.0 - smoothstep(0.0, 0.5, u_build);
        float high = (0.34 + 1.05 * loud * loud * (0.35 + 0.65 * u_energy)) * calm + burst * (0.95 + 1.25 * loud) * (0.75 + 0.6 * exp(-0.8 * max(age - t, 0.0)));
        // The blast: whatever was in the air as the drop began has made way, and all of it leaves the crater at once.
        float blast = step(age + drawn, t) * step(age, 4.4) * u_drop, lean = mix(0.02 + 0.12 * way.y, 0.34 * g.y * g.y, 0.45);
        if(blast > 0.5){
            t = age + 0.13 * (1.0 - exp(-age / 0.035)) - 0.10 * g.y * g.y + drawn;                                      // out within three frames of the beat
            high = 0.5 + 2.4 * g.x;
            lean = 0.06 + 0.60 * r.x * sqrt(h.y);
        }
        if(t < 0.0 || g.z > 0.07 + 0.30 * u_energy * calm + 0.62 * max(burst, blast)) return;
        // sheaves that lean each its own way, and what sprays out between them
        float a = TAU * mix(way.x, g.x, max(0.40 + 0.5 * step(0.80, r.x), blast));
        if(!thrown(throwing(1.32 * high * (0.22 + 0.78 * sqrt(r.y)), lean, a), t, 0.30 * h.y, P, rests)) return;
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
        if(!thrown(throwing(1.32 * (0.42 + 1.25 * heavy) * (0.35 + 0.65 * mix(way.z, h.x, 0.5)), 0.08 + 0.42 * mix(way.y, g.y, 0.4), TAU * mix(way.x, g.x, 0.10)), t, 0.34 * h.y, P, rests)) return;
        hot = 1.05 * exp(-t / (1.2 + 2.4 * g.x)); power = 0.50 * (0.4 + 0.6 * heavy) * smoothstep(0.02, 0.25, t); size = 0.0048 + 0.0095 * pow(h.y, 5.0);
    } else {                                                         // the drop's bombs, each with the way it came drawn after it
        int k = (n - FOUNTAIN - BEATS) / 550;
        float x = (float((n - FOUNTAIN - BEATS) % 550) + 0.5) / 550.0, age = dropAge(), number = floor(u_time - age + 0.5);
        vec3 h = hash33(vec3(k, 41.0, number)), g = hash33(vec3(k, 42.0, number)), j = hash33(vec3(n, 43.0, number));
        float t = age - 0.04 - (k < 26 ? 0.55 * h.z * h.z : 0.8 + 7.0 * h.z);
        if(t < 0.0 || t > 7.0) return;
        t -= x * x * 0.62;                                           // this point of the trail was the bomb itself, so long ago
        if(t < 0.0) return;
        if(!thrown(throwing(1.32 * (1.1 + 2.3 * g.z), 0.16 + 0.62 * h.y, TAU * h.x), t, 0.5 * g.y, P, rests)) return;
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
        vec2 at = pool(W.xy), e = vec2(0.0, 1.5 * u_sim_size.w);
        float slope = clamp((held(at + e).x - held(at - e).x) / (3.0 * BAY.y / DEEP), -0.05, 0.05);
        vec2 small = vec2(tnoise(vec3(W.xy * vec2(3.0, 9.0), 0.8 * u_time)), tnoise(vec3(W.xy * vec2(7.0, 21.0), 1.3 * u_time + 5.0))) - 0.5;
        d.y = -EYEAT.y - P.y;
        away = length(d);
        d.y += away * (1.0 - k) * (0.050 * small.x + 0.045 * small.y + 2.0 * slope);
        d.x += away * (1.0 - k) * 0.012 * small.y;
        light *= 0.09 + 1.10 * pow(1.0 - EYEAT.y / (length(vec2(length(d.xz) * k, EYEAT.y))), 5.0);
        wf_depth = length(vec3(d.xz * k, EYEAT.y)) - 0.03;
        size *= 2.2;                                                 // broken up by the small waves: broader, and as much fainter
        light *= 0.16;
    }
    if(d.z < 0.2) return;
    p = vec2(d.x * FLIP, d.y) * FOC / d.z + vec2(0.0, HZ);
    if(mirror) p.x -= FLIP * aside(p.y);                             // and the sound wave draws it aside
    radius = size * FOC / d.z;
    wf_blur = defocus(id < 2 * FLY ? 9.0 : away, 9.0, 0.0030);
}
#else
// ------------------------------------------------------------------------------------------------ the night
vec2 moonAt(){ float s = progress(); return vec2(1.16 - 0.30 * s, 0.24 + 0.66 * sqrt(s) * (1.0 - 0.10 * s)); }    // from the horizon's middle, in the picture
const float MOONR = 0.142;
vec2 craterAt(){ vec3 c = AT + vec3(0.0, TOP, 0.0) - EYEAT; return c.xy / c.z * FOC; }
// High thin cloud in long drifts, a ceiling over us: how thick it is where rd goes through it.
float drift(vec3 rd, float soft){
    vec2 at = rd.xz / (max(rd.y, 0.0) + 0.075);
    float lod = 0.6 + 60.0 * soft + 1.4 * smoothstep(0.12, 0.0, rd.y);
    vec4 a = textureLod(u_billow, vec3(at * vec2(0.060, 0.105) + vec2(0.0016 * u_time, 0.13), 0.21 + 7.0 * u_seed), lod), b = textureLod(u_billow, vec3(at * vec2(0.23, 0.44) + vec2(0.0036 * u_time, 0.4), 0.62), lod);
    return smoothstep(0.34, 0.80, a.r + 0.50 * (b.r - 0.5) + 0.26 * (b.b - 0.5)) * smoothstep(-0.01, 0.10, rd.y);
}
// rd's own light, and no thing before it. soft: how much of the sky one look takes in, in the picture's measure.
vec3 sky(vec3 rd, float soft){
    vec2 at = rd.xy / max(rd.z, 0.08) * FOC;
    float up = max(at.y, 0.0), e = u_energy, cloud = drift(rd, soft);
    vec3 c = C_BG * 0.10 + night() * (0.0070 + 0.040 * exp(-3.0 * up)) + dye(C_MID) * 0.026 * exp(-6.0 * up) * (0.5 + 0.7 * e);
    vec2 v = at - moonAt(), w = (at - craterAt()) * vec2(0.80, 1.0);
    float d = length(v), fire = length(w);
    // stars, thick in one band; the moon drowns those beside it, the cloud those behind it
    vec2 g = rot(-0.6 + 0.9 * u_seed) * at;
    float n = fbm3(vec3(g * 1.6, 4.0 + 9.0 * u_seed)), band = bell((g.y - 0.30) / 0.42), few = smoothstep(0.05, 0.6, up) * smoothstep(0.02, 0.7, d - MOONR) * smoothstep(0.02, 0.0, soft) * sq(1.0 - cloud);
    c += mix(night(), dye(C_HI), n) * band * sq(smoothstep(0.35, 0.85, n)) * 0.060 * smoothstep(0.0, 0.5, up);
    if(few > 0.0) c += mix(vec3(1.0), dye(C_HI), 0.4) * few * (0.50 * stars(at, 14.0) * step(0.90, hash21(floor(at * 14.0) + 90.0)) + (0.20 + 0.25 * band * n) * stars(at + 3.1, 39.0) * step(0.72, hash21(floor((at + 3.1) * 39.0) + 60.0)));
    // the moon: the cover, small and far, seen through all the air between: paler, its light drowned in the haze toward its foot and behind the cloud
    float body = smoothstep(MOONR + 0.0030 + soft, MOONR - 0.0090 - soft, d), over = max(d - MOONR, 0.0), haze = sat(0.24 + 0.66 * exp(-max(at.y - 0.02, 0.0) / 0.20)), veil = 1.0 - (1.0 - 0.85 * cloud) * (1.0 - haze);
    vec2 q = v / MOONR * min(1.0, 0.985 / max(d / MOONR, 1e-3));
    q.x *= FLIP;
    vec3 milk = moonlight() * (0.055 + 0.030 * e);                       // what the air between gives back of its light
    if(body > 0.0){
        vec3 art = u_has_art > 0.5 ? pow(textureLod(u_art, 0.5 + 0.5 * vec2(q.x, -q.y), 0.7 + log2(float(textureSize(u_art, 0).x) * max(0.5 / (MOONR * u_res.y), 0.6 * soft))).rgb, vec3(2.2)) : moonlight() * 0.5;
        art = art_cap(art * clamp(0.30 / max(art_mean(), 0.02), 0.75, 1.9), 0.90);
        art = mix(art, luma(art) * moonlight(), 0.34) * (0.55 + 0.45 * sqrt(max(1.0 - dot(q, q), 0.0)));                   // a ball, and much of its colour lost on the way
        c = mix(c, art * (1.0 - 0.86 * veil) * 0.78 + milk * (0.5 + veil), body);
    }
    c += moonlight() * (0.075 * exp(-over / 0.040) + 0.050 * exp(-over / 0.15) + 0.022 * exp(-over / 0.55)) * (1.0 - body) * (1.0 - 0.35 * cloud) * (0.60 + 0.25 * e + 0.45 * u_level);
    // the cloud itself: dark against the stars, silver by the moon, red over the fire
    vec3 under = molten(0.52) * HEAT * (0.170 * exp(-fire / 0.32) + 0.075 * exp(-fire / 1.0)) + moonlight() * (0.070 * exp(-over / 0.20) + 0.018 * exp(-over / 0.80)) + night() * 0.011;
    c = mix(c, c * 0.45 + under, 0.80 * cloud * (1.0 - 0.75 * body));
    // land far off: two ranges, the farther the paler
    float hx = at.x * 1.1 + 5.0 * u_seed, far1 = 0.030 + 0.110 * sq(fbm(vec2(hx * 1.7, 3.0))) * smoothstep(0.0, 1.1, abs(at.x - 0.25)), far2 = 0.008 + 0.060 * sq(fbm(vec2(hx * 3.1, 9.0))) * smoothstep(0.2, 1.3, abs(at.x - 0.15));
    c = mix(c, night() * 0.026 + milk * 0.35 * exp(-abs(v.x) / 0.5), 0.82 * smoothstep(far1 + 0.003 + soft, far1 - 0.003 - soft, at.y));
    return mix(c, night() * 0.012 + milk * 0.10 * exp(-abs(v.x) / 0.4), 0.90 * smoothstep(far2 + 0.002 + soft, far2 - 0.002 - soft, at.y));
}

// ------------------------------------------------------------------------------------------------ the cloud
// How thick it is at q (from the crater's lip, y up), and how far out of its middle that is: 0 .. 1 at its edge.
const mat3 TILT = mat3(0.00, 0.80, 0.60, -0.80, 0.36, -0.48, -0.60, -0.48, 0.64);
const float LARGE = 1.30;                                            // it was made for a smaller mountain
float FRONT;                                                         // how high the head of a young eruption has come
float ash(vec3 q, bool fine, out float rho){
    float y = q.y + 0.12;
    rho = 9.0;
    if(y < 0.0) return 0.0;
    float B = STANDS;
    q.x += mix(0.105, 0.034, B) * y * y;                             // the wind takes it away from the moon
    float R = mix(0.13 + 0.135 * y, 0.36 + 0.46 * y, sqrt(B)), stem = length(q.xz) / R;
    float cap = length(vec3(q.x, (y - 0.78 * FRONT) * 1.20, q.z)) / (0.44 + 0.50 * FRONT) + 2.2 * (1.0 - smoothstep(0.05, 0.5, B));
    rho = smin(stem, cap, 0.45) + 1.6 * smoothstep(FRONT - 0.15, FRONT + 0.55, y);
    if(rho > 1.5) return 0.0;
    float least = mix(0.42, 0.72, B), grow = mix(0.15, 0.17, B), S = least + grow * y;                                  // its heads grow as they rise
    vec3 u = TILT * vec3(q.x / S, log(1.0 + y * grow / least) / grow - RISEN / least * 0.62, q.z / S + 7.0 * u_seed) * 0.235;
    vec4 n = textureLod(u_billow, u, fine ? 0.0 : 1.0);
    float d = n.r + 0.55 * (n.g - 0.5) - 0.24 - (0.62 + 0.30 * B) * rho * rho * (1.0 - 0.25 * B);
    if(fine && d > -0.12) d -= 0.32 * (1.0 - textureLod(u_billow, u * 3.1 + 0.4 * n.a, 0.0).g) * (1.0 - sat(1.7 * d)) + 0.20 * (1.0 - textureLod(u_billow, u * 8.3 - 0.3 * n.a, 0.0).g) * (1.0 - sat(1.2 * d));   // small heads eat into the edge of the large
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
    o = (o - AT - vec3(0.0, TOP - 0.10, 0.0)) / LARGE;
    far_ /= LARGE;
    vec3 c = vec3(0.0);
    float wide = mix(1.4, 3.1, STANDS), t0 = max((c.z - wide - o.z) / rd.z, 0.0), t1 = min((c.z + wide - o.z) / rd.z, far_);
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
        vec3 l = mix(glow_, fire, exp(-away / 0.8)) * lit * hot * under * (0.60 / (0.20 + away * away) + 0.26 / (0.4 + away));
        l += moon * 0.17 * exp(-1.9 * s2) * (0.75 + 0.35 * u_energy);
        l += air * (0.020 + 0.018 * sat(0.5 + 0.4 * q.y));
        l += molten(0.95) * 0.6 * smoothstep(0.42, 0.0, q.y) * bell(rho / 0.6) * hot * STANDS;                             // white hot where it leaves the crater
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
        vec3 a = AT + vec3(0.0, TOP - 0.10, 0.0) + LARGE * f.xyz - EYEAT, h = hash33(vec3(u_beats[k].z, 62, 7));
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
    float t = max((-b - sqrt(k)) / a, 0.0), end = (-b + sqrt(k)) / a, was = t, under = -1.0;
    int close_ = 0;
    for(int i = 0; i < 96 && t < end; i++){
        vec3 p = o + d * t;
        if(p.y > TOP + 0.35 && d.y > 0.0) return -1.0;
        float h = p.y - cone(length(p.xz - AT.xz));
        ASK = p.y;
        h = h > 0.95 ? h - 0.75 : p.y - height(p.xz - AT.xz, 1.0);
        if(h < 0.0004 * t){                                          // met it: halve the last step until the place is exact, or the slopes have steps in them
            if(close_++ > 4) return t;
            under = t;
            t = 0.5 * (was + t);
            continue;
        }
        was = t;
        t = under > 0.0 ? 0.5 * (t + under) : t + max(0.42 * h, 0.0035 * t);
        if(under > 0.0 && close_++ > 5) return under;
    }
    return -1.0;
}
vec3 rock(vec3 P, vec3 rd, float t, float px){
    vec2 q = P.xz - AT.xz;
    float r = length(q), s = max(0.0035, 0.7 * px * t), i, x, H[3];
    ASK = -1e3;
    for(int k = 2; k >= 0; k--) H[k] = height(q + (k == 1 ? vec2(s, 0.0) : k == 2 ? vec2(0.0, s) : vec2(0.0)), 1.0);
    float h = H[0], rill = RILL, fine = FINE;
    vec2 lean = vec2(0.0);                                           // how the slope itself lies, without its stones
    for(int k = 0; k < 4; k++){ vec2 e = k == 0 ? vec2(0.07, 0.0) : k == 1 ? vec2(-0.07, 0.0) : k == 2 ? vec2(0.0, 0.07) : vec2(0.0, -0.07); lean += e * height(q + e, 0.0); }
    float level_ = 1.0 / sqrt(1.0 + dot(lean, lean) / sq(2.0 * 0.07 * 0.07));
    x = valley(q, r, i);
    vec3 n = normalize(vec3(h - H[1], s, h - H[2])), moon = normalize(MOONWAY);
    // the shadow of one ridge on the next
    float lit = 1.0;
    for(int k = 1; k <= 7; k++){
        float e = 0.055 * float(k) * (1.0 + 0.45 * float(k));
        vec3 a = vec3(q.x, h + 0.030, q.y) + moon * e;
        lit = min(lit, 0.55 + (a.y - height(a.xz, 0.0)) / (0.03 + 0.16 * e));
    }
    lit = smoothstep(0.0, 1.0, lit);
    float hollow = (0.45 + 0.55 * smoothstep(0.02, 0.30, abs(x))) * (1.0 - 0.62 * rill) * (0.40 + 0.60 * smoothstep(0.80, 0.30, fine)), wet = smoothstep(0.14, 0.02, P.y);

    // the river in its valley: how far from its middle we are, round what rocks it parts, how hot it is here, and what its own pitch does now
    float down = max(r - RIM, 0.0), wide = (0.026 + 0.0200 * r) * widthOf(i), foot = 0.7 * px * t, phase = 0.30 * (since(down) - u_time);
    vec4 m = river(i, down), still = textureLod(u_billow, vec3(x * r * 0.62, down * 0.43, 0.19 * i), 0.0);
    float d = abs(x + 0.10 * (still.a - 0.5)) * TAU * r / RIVERS + 0.55 * wide * (still.g - 0.5), lies = smoothstep(0.08, 0.55, m.y);
    float isle = smoothstep(0.50, 0.66, still.r) * smoothstep(0.045, 0.075, wide) * smoothstep(0.4, 1.0, down);
    float runs = smoothstep(wide + foot, 0.78 * wide - foot, d) * lies * (1.0 - 0.96 * isle), near = lies * exp(-max(d - wide, 0.0) / (0.045 + 0.024 * r));
    float heat = max(m.x, 0.20 * m.y) * (0.86 + 0.22 * NOW) + 0.42 * m.z * m.y * exp(-down / 0.95);

    // rock, and snow on it where it is level enough and nothing burns
    vec4 g = textureLod(u_billow, vec3(q.x, h, q.y) * 0.61, 0.0);
    float snow = smoothstep(0.50, 0.66, level_ + 0.22 * (0.5 - fine) + 0.10 * rill) * smoothstep(1.15, 2.25, h + 0.9 * (g.r - 0.5)) * smoothstep(0.60, 1.25, r + 0.4 * (g.g - 0.5)) * smoothstep(0.25, 0.02, near * (0.35 + m.x));
    vec3 alb = vec3(0.026 + 0.050 * g.a) * mix(vec3(1.0), dye(C_LOW), 0.28) * (1.0 - 0.55 * wet);
    alb = mix(alb, mix(vec3(0.46), night() * 0.40, 0.25) * (0.72 + 0.28 * smoothstep(0.75, 0.30, fine)), 0.95 * snow);
    vec3 col = alb * moonlight() * (4.6 * lit * pow(sat(dot(n, moon)), 1.6) * (0.35 + 0.65 * hollow) * mix(1.0, 0.62, snow) + mix(0.030, 0.075, snow) * hollow) * (0.85 + 0.25 * u_energy);
    col += alb * night() * 0.12 * (0.45 + 0.55 * n.y) * hollow;
    // the crater's light down the slopes, from as high as the fountain stands, and what the lit ash over it throws down
    vec3 fire = vec3(AT.x, TOP + 0.25 + 0.95 * HEAT, AT.z) - P;
    float df = dot(fire, fire);
    col += alb * molten(0.66) * HEAT * (0.35 + 0.65 * HEAT) * 7.0 * sat(0.12 + dot(n, fire / sqrt(df))) / (0.25 + 1.15 * df) * (0.35 + 0.65 * hollow);
    col += alb * molten(0.55) * HEAT * STANDS * 0.55 * (0.4 + 0.6 * n.y) * exp(-(TOP - h) / 1.5) * hollow;
    // the ground beside the lava
    col += molten(0.42) * near * heat * (0.16 + 9.0 * alb.r) * (0.35 + 0.65 * hollow) * 0.30 * (1.0 - runs);

    // the lava: where it is hot all of it glows, where it has cooled a crust lies on it that is torn as it creeps, and only the seams glow
    if(runs > 0.001){
        vec4 c1 = textureLod(u_billow, vec3(x * r * 1.25 + 0.05 * sin(7.0 * down), phase, 0.17 * i), 0.0), c2 = textureLod(u_billow, vec3(x * r * 3.4, 2.7 * phase, 0.17 * i + 0.4), 0.0);
        float torn = 0.62 * c1.g + 0.38 * c2.g, seam = smoothstep(0.60, 0.34, torn), core = smoothstep(0.95 * wide, 0.15 * wide, d), open_ = smoothstep(0.30, 0.95, heat);
        float glow_ = mix(seam * seam * (0.35 + 0.65 * core), 0.55 + 0.45 * seam, open_ * (0.35 + 0.65 * core));
        float hot = sat(0.17 + 0.47 * heat + 0.20 * core * open_ + 0.09 * seam) * (0.55 + 0.45 * glow_);
        vec3 lava = molten(hot) * (0.10 + 2.1 * hot * hot) * glow_ * (0.62 + 0.62 * heat);
        lava += alb * 0.6 * (moonlight() * lit * sat(dot(n, moon)) + 0.05) * (1.0 - glow_);      // (the crust has the moon's light too)
        col = mix(col, lava, runs);
    }
    // inside the crater
    col += molten(0.85) * HEAT * 1.6 * smoothstep(RIM, 0.30 * RIM, r);
    // where the surf runs up
    col += moonlight() * 0.045 * bell((P.y - 0.012 - 0.010 * sin(1.1 * u_time + 5.0 * x * r)) / 0.008);
    float air = 0.34 * smoothstep(4.0, 13.0, t) * (0.35 + 0.65 * exp(-P.y / 1.1));                                         // the air between, thickest over the water
    return mix(col, night() * 0.030 + moonlight() * 0.006 + molten(0.5) * 0.012 * HEAT, air);
}

// ------------------------------------------------------------------------------------------------ clouds that lie against the mountain, steam at the sea
vec3 vapour(vec3 o, vec3 rd, float far_, vec3 col, float soft){
    vec2 q0 = o.xz - AT.xz;
    float R = FOOT + 0.55, a = dot(rd.xz, rd.xz), b = dot(q0, rd.xz), k = b * b - a * (dot(q0, q0) - R * R);
    if(k <= 0.0) return col;
    float t0 = max((-b - sqrt(k)) / a, 0.0), t1 = min((-b + sqrt(k)) / a, far_);
    if(rd.y > 0.0) t1 = min(t1, (2.55 - o.y) / max(rd.y, 1e-3)); else t1 = min(t1, -o.y / min(rd.y, -1e-3));
    if(t1 <= t0) return col;
    const int N = 20;
    float dt = min((t1 - t0) / float(N), 0.26), t = t1 - dt * float(N) + dt * fract(ign(gl_FragCoord.xy) + 0.618 * floor(u_time * 60.0)), T = 1.0;            // the last of the way, before what it ends at
    vec3 sum = vec3(0.0), silver = mix(grey(moonlight(), 0.45), grey(night(), 0.55), 0.55) * 0.120, ember = molten(0.50);
    for(int n = 0; n < N; n++, t += dt){
        if(t < t0) continue;
        vec3 q = o + rd * t - vec3(AT.x, 0.0, AT.z);
        float r = length(q.xz), out_ = r - round_at(q.y), turn = 0.010 * u_time;
        vec3 u = vec3(q.x * cos(turn) - q.z * sin(turn), 1.5 * q.y, q.x * sin(turn) + q.z * cos(turn));                      // it drifts round the mountain
        vec4 m = textureLod(u_billow, u * 0.150 + 0.3 * u_seed, 0.5 + 40.0 * soft), f = textureLod(u_billow, u * 0.52 + vec3(0.0, -0.010 * u_time, 0.3), 40.0 * soft);
        float lies = bell((q.y - 1.62 - 0.85 * (m.a - 0.5) - 0.16 * q.x) / (0.20 + 0.22 * m.g)) * smoothstep(1.5, 0.15, out_), d = 0.0, warm = 0.0;
        d = sat((m.r + 0.85 * (f.r - 0.5) + 0.55 * (f.g - 0.5) - 0.70 + 0.22 * lies) * 3.0) * lies * 3.4;
        d += 0.55 * exp(-q.y / 0.075) * smoothstep(0.35, 0.85, m.r + 0.5 * (f.r - 0.5)) * smoothstep(FOOT - 0.3, FOOT + 0.35, r);                             // mist on the water
        if(r > FOOT - 0.55 && q.y < 1.25){                                                                                    // and where a river reaches it, steam
            float i, x = valley(q.xz, min(r, FOOT), i), lava = river(i, LONG - 0.35).y * widthOf(i) * bell(x / 0.30);
            float s = lava * bell((r - FOOT + 0.05) / (0.16 + 0.20 * q.y)) * sat((f.g + 0.5 * (textureLod(u_billow, u * 0.9 - vec3(0.0, 0.075 * u_time, 0.0), 0.0).g - 0.5) - 0.40 - 0.55 * q.y) * 2.2);
            d += 1.9 * s;
            warm = s * exp(-q.y / 0.30);
        }
        if(d < 0.004) continue;
        vec3 l = silver * (0.45 + 0.55 * smoothstep(0.75, 0.30, m.g)) * (0.8 + 0.3 * u_energy) + night() * 0.010;
        l += ember * (HEAT * 0.075 * smoothstep(0.6, 2.4, q.y) * smoothstep(0.9, 0.0, out_) + 0.16 * STANDS * HEAT * smoothstep(0.8, 2.5, q.y) + 0.55 * warm);        // the fire above it, the lava under it
        float k_ = 1.0 - exp(-d * dt * 2.4);
        sum += T * k_ * l;
        T *= 1.0 - k_;
    }
    return col * T + sum;
}

// ------------------------------------------------------------------------------------------------ the rocks before us
float reef(vec2 P){
    const vec4 AT_[6] = vec4[6](vec4(2.85, 2.55, 1.25, 0.34), vec4(1.72, 2.90, 0.34, 0.15), vec4(3.3, 4.1, 1.1, 0.36), vec4(-2.75, 2.75, 1.05, 0.28), vec4(-1.86, 3.35, 0.30, 0.13), vec4(1.18, 3.75, 0.20, 0.09));
    vec2 w = P + 0.34 * (vec2(tnoise(vec3(P * 2.1, 3.0)), tnoise(vec3(P * 2.1, 8.0))) - 0.5);
    float h = -0.10;
    for(int k = 0; k < 6; k++){ vec2 e = (w - AT_[k].xy) / AT_[k].z; h = max(h, AT_[k].w * (1.0 - sqrt(dot(e, e) + 0.01)) + 0.01); }
    if(h < -0.09) return h;
    // broken along two ways, as basalt is: edges and ledges, no round thing
    float a = 1.0 - abs(2.0 * tnoise(vec3(P * mat2(3.1, 1.2, -1.9, 4.6), 1.0)) - 1.0), b = 1.0 - abs(2.0 * tnoise(vec3(P * mat2(9.0, -4.0, 6.0, 11.0), 5.0)) - 1.0), c = 1.0 - abs(2.0 * tnoise(vec3(P * 31.0, 9.0)) - 1.0);
    h += (0.17 * (a * a - 0.42) + 0.070 * (b - 0.5)) * smoothstep(-0.10, 0.10, h) + 0.016 * (c - 0.5);
    float ledge = h * 26.0;
    return mix(h, (floor(ledge) + smoothstep(0.25, 0.75, fract(ledge))) / 26.0, 0.55);
}
float before(vec3 o, vec3 d){                                        // how far to the rocks before us, -1: none that way
    if(d.y > -0.004) return -1.0;
    float t = max((0.50 - o.y) / d.y, 0.0), end = min(-o.y / d.y, 6.5), step_ = (end - t) / 30.0, was = t;
    for(int k = 0; k < 30; k++){
        t += step_;
        vec3 p = o + d * t;
        if(p.y < reef(p.xz)){
            for(int j = 0; j < 5; j++){ float m = 0.5 * (was + t); vec3 q = o + d * m; if(q.y < reef(q.xz)) t = m; else was = m; }
            return t;
        }
        was = t;
    }
    return -1.0;
}

// How the water slopes at W. far_: how far off it is.
vec2 slopes(vec2 W, float far_){
    vec4 s = swell(pool(W));
    vec2 g = clamp(s.yz / (BAY * vec2(1.0, 1.0 / (DEEP * u_sim_size.w))), -0.35, 0.35), at = W * vec2(1.0, 1.0);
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
    FRONT = age < 60.0 ? 0.50 + 4.6 * (1.0 - exp(-age / 1.35)) + 0.22 * age : 9.0;
    if(STANDS < 0.03) FRONT = 9.0;
    vec3 o = EYEAT, d = normalize(vec3(p.x * FLIP, p.y - HZ, FOC)), col, gain = vec3(1.0), add = vec3(0.0);
    // the rocks before us: black and wet, the fire and the moon on their edges
    float stone = before(o, d);
    if(stone > 0.0){
        vec3 P = o + d * stone;
        float e = max(0.004, px * stone), h = reef(P.xz);
        vec3 n = normalize(vec3(h - reef(P.xz + vec2(e, 0.0)), e, h - reef(P.xz + vec2(0.0, e)))), r = reflect(d, n);
        vec3 toFire = normalize(AT + vec3(0.0, 0.85 * TOP, 0.0) - P), toMoon = normalize(vec3(moonAt() / FOC, 1.0));
        float skin = 0.05 + 0.95 * pow(1.0 - sat(-dot(d, n)), 4.0), grain = textureLod(u_billow, vec3(P.xz * 2.7, P.y * 3.0), 0.0).g;
        col = night() * (0.0025 + 0.0035 * sat(n.y)) * (1.2 - grain);
        col += (molten(0.50) * HEAT * (0.60 * pow(sat(dot(r, toFire)), 12.0) + 0.018 * sat(dot(n, toFire))) + moonlight() * (0.50 * pow(sat(dot(r, toMoon)), 24.0) + 0.010 * sat(dot(n, toMoon)))) * (0.12 + 0.88 * skin) * (1.25 - grain) * 0.75;
        col += moonlight() * 0.035 * bell((P.y - 0.010 - 0.012 * tnoise(vec3(P.xz * 9.0, 0.5 * u_time))) / 0.010);
        wf_depth = stone;
        wf_blur = min(defocus(stone, 9.0, 0.0008), 0.0);
        return vec4(max(col, 0.0), 0.0);
    }
    float first = 1e3, soft = 0.0, t = land(o, d), tw = d.y < 0.0 ? -o.y / d.y : 1e4;
    if(tw < 60.0 && (t < 0.0 || tw < t)){                            // the bay: go on from there
        vec3 W = o + d * tw;
        first = tw;
        vec2 g = slopes(W.xz, tw);
        vec3 n = normalize(vec3(-g.x, 1.0, -g.y)), r = reflect(d, n);
        r.y = abs(r.y) + 1e-3;
        r.x += aside(p.y) / FOC;                                     // the sound wave runs over it
        float dark = 1.0;                                            // and the rocks stand in it
        for(int k = 1; k <= 6; k++){ float e = 0.10 * float(k) * (1.0 + 0.35 * float(k)); vec2 q = W.xz + r.xz * e; dark = min(dark, smoothstep(0.02, -0.04, reef(q) - r.y * e)); }
        float f = 0.02 + 0.98 * pow(1.0 - sat(-dot(d, n)), 5.0), shore = distance(W.xz, AT.xz) - FOOT;
        gain = vec3(sat(1.55 * f + 0.05)) * 0.92 * mix(0.10, 1.0, dark);
        add = night() * 0.0042 + molten(0.45) * HEAT * 0.022 * exp(-max(shore, 0.0) / 0.55);
        o = W + vec3(0.0, 0.002, 0.0);
        d = normalize(r);
        soft = 0.004 + 0.0016 * tw;
        t = land(o, d);
    } else if(t > 0.0) first = t;
    float way = t > 0.0 ? t : 1e3;
    col = t > 0.0 ? rock(o + d * t, d, t + (first < 1e3 && soft > 0.0 ? first : 0.0), px) : sky(d, soft);
    col = smoke(o, d, way, col, px);
    col = vapour(o, d, way, col, soft);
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
    wf_blur = min(defocus(first, 9.0, 0.0030), 0.0);                 // what is near us is out of focus; behind the mountain all is sharp
    return vec4(max(col, 0.0), 0.0);
}
#endif
#endif
