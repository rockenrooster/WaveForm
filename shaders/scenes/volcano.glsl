/* meta
{"title": "Volcano", "family": "nature", "roles": ["pick"], "energy": 3, "mood": [0.72, 0.30],
 "demo_palette": "ember", "affinity": ["volcano", "lava", "eruption", "magma", "crater"],
 "cover": "world", "disc": [0.72, 0.36, 0.22], "rings": ["none"], "particles": 425796,
 "lens": ["depth", "focus", "streaks"], "sim": {"size": [512, 40], "rate": 240, "fields": 2},
 "clock": [0.45, 0.0, 1.35], "hit_soft": 0.3, "ring_soft": 0.6,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.0, "rim": 0.0, "pulse": 0.0},
 "post": {"bloom": 0.72, "threshold": 0.78, "vignette": 0.52, "ca": 0.08, "grain": 0.28, "punch": 0.14, "punch_impact": 0.35, "flash": 0.06}}
*/
// Volcano. A great mountain erupts at night, far off across the sea, seen from between the pines of the near shore. The cover is the moon.
//
// After jaserand-1985's look of that name (their fork of WaveForm): the rivers that are the notes, the lava that sinks before a drop, the drop that is
// the eruption and the lightning in it are their idea. Made anew for the owner, whose words of its drafts are in docs/ART_DIRECTION.md: the scale and the
// realism, "I liked how v2 started and moved ever so slowly", lightning that "doesn't come from clouds at all", "attention to detail in the particles,
// physics, smoke (seems too fast), embers".
//
// What the song does here:
//   the notes      are the rivers of lava, each with a pitch of its own. A note lets hot rock out at the crater, and that creeps down its gully; the river
//                  whose pitch sounds now glows brighter near the top at once.
//   its loudness   is the fountain in the crater: every clot leaves as fast as the song was loud at that moment. The fire's light on the slopes, on the ash,
//                  on the sea and in the sky is the song's level now.
//   a kick         is a bubble of gas that bursts in the crater: a sheaf of lava torn out fast, stopped by the air, falling slowly.
//   a build-up     lets the lava sink: nothing more comes over the lip, and the rivers go dark from the top.
//   a drop         is the eruption: the blast, a fountain as high as a tower block for every storey of it, bombs, and a column of ash that climbs, leans with
//                  the wind and spreads under the sky. It stays there and thins for minutes; the next drop goes up into it.
//   its heavy beats are lightning, inside the ash: a glow deep in the cloud, a channel that shows where it runs along the outside, and sometimes one
//                  that leaves the cloud's foot for the slope.
//   the song's way is the moon: it rises out of the haze at the beginning and stands high at the end, and we go slowly along the shore: the mountain is
//                  at one side when it begins.
//   the seed       says on which side the mountain stands, how its gullies run and what stars there are.
//
// How large it is comes from small things and from slow ones. A unit is some 600 m, so the mountain is 3700 m high and 7 km off. From there a rock that is thrown
// 400 m high needs ten seconds and more to fall back, ash climbs at the pace of a lift, lava creeps. Its slopes are long and grow gentle, its gullies are many,
// clots of lava are a pixel or two, there are the lights of houses along the shore, the sea has only the finest ripples, and air lies between.
//
// The mountain is a height over the ground (height), met by walking the ray (land). The ash is a volume (ash): where it is comes from the simulation, which carries
// what left the crater up the column; what it looks like comes from billows that are carried along with it, let go and taken up anew, so that they roll and change.
// Everything that flies has its whole way worked out from its launch (flown: weight, the air's drag, the wind), and what the song did at that launch is read
// from a row of the simulation that keeps the last seventeen seconds: nothing in the air ever changes its way because the song goes on.
// The simulation: row 0 the memory (cell 0: how strong the eruption is, z the fountain, w the fire's light; cell 1: the level with the
// kick, smooth, and z the ash's own clock); row 1 the launches, a cell each thirtieth of a second; row 2 the billows of ash; rows 3 to 36 the rivers.

const float FOC = 1.75, HZ = -0.47, EYE = 0.17;                      // the lens, where the horizon stands in the picture, how high over the water we are
const vec3 AT = vec3(-2.10, 0.0, 12.0);                              // the mountain's middle
const vec2 OVAL = vec2(1.0, 1.42);                                   // it is longer along the coast than toward us
const float TOP = 6.20, RIM = 0.38, FOOT = 11.8;
const float RIVERS = 34.0, LONG = 9.0;                               // how many gullies round it; how far down their cells go
const float SLOTS = 512.0, TICKS = 30.0;                             // launches kept, and how many a second
const float PULL = 0.055;                                            // what a rock falls by (three times as fast as a real one that size of a mountain off: ten seconds, not thirty)
const vec3 WIND = vec3(-0.040, 0.0, 0.012);
const float CLIMB = 9.0;                                             // how high the ash is followed
const vec3 MOONWAY = vec3(0.84, 0.42, -0.34);                        // where the moonlight on the ground comes from

float sq(float x){ return x * x; }
float bell(float x){ return exp(-x * x); }
float FLIP;                                                          // -1: the mountain stands on the right
float STANDS, FOUNT, HEAT, NOW, CLOCK;                               // the memory
vec3 EYEAT;

float within(){ return u_time - u_dt * round(u_time / u_dt); }       // this sub-sample's moment in its frame, seconds
float dropAge(){ return u_drop_age + within(); }

void setup(){
    FLIP = u_seed < 0.5 ? 1.0 : -1.0;
    vec4 m = texelFetch(u_sim, ivec2(0, 0), 0), k = texelFetch(u_sim, ivec2(1, 0), 0);
    STANDS = m.x; FOUNT = m.z; HEAT = m.w; NOW = k.x / (1.0 + 0.32 * k.x); CLOCK = k.z + within() * (0.55 + 0.45 * m.x);
    float s = progress(), w = u_time;
    // the mountain stands at one side when the song begins; we go along the shore ever so slowly, and a little nearer
    EYEAT = vec3(1.05 * cos(PI * s) + 0.05 * sin(0.041 * w + 2.0), EYE + 0.04 * sin(0.037 * w + 1.0), 0.85 * smoothstep(0.0, 1.0, s) - 0.30);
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
    float s = 13.0 * u_seed, w = 1.6 * tnoise(vec3(d * 1.4, r * 0.24 + s)) + (0.62 * tnoise(vec3(d * 3.1, r * 0.62 + s + 3.0)) + 0.22 * tnoise(vec3(d * 8.0, r * 1.7 + s))) * smoothstep(0.36, 1.1, r);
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
    float up = smoothstep(0.02, 1.10, base) * smoothstep(RIM * 0.8, 1.5, r), old = 0.22 + 0.78 * smoothstep(0.6, 3.0, r), h = base;
    // spurs and hollows: no side is like another
    h += up * (0.60 * (tnoise(vec3(d * 1.7, 0.16 * r + s + 20.0)) - 0.5) * smoothstep(1.0, 4.5, r) + 0.34 * (tnoise(vec3(P * 0.42, 1.0 + s)) - 0.5));
    // gullies cut into gullies. None runs straight: they wander, meet and give out
    vec4 w = textureLod(u_billow, vec3(P * 0.21, 0.06 * r + 0.1 * s), 0.0), v_ = textureLod(u_billow, vec3(P.yx * 0.74, 0.09 * r + 0.4), 0.0);
    vec2 e_ = d + (0.105 * vec2(w.a - 0.5, w.r - 0.42) + 0.030 * vec2(v_.a - 0.5, v_.r - 0.42)) * smoothstep(0.3, 1.8, r);
    float g1 = ridged(tnoise(vec3(e_ * 5.2, 0.24 * r + s))), g2 = ridged(tnoise(vec3(e_ * 13.0, 0.50 * r + s + 4.0)));
    h -= up * old * (0.060 + 0.054 * min(r, 5.0)) * (0.62 * g1 * g1 + 0.38 * g2 * g2 - 0.30) + up * (0.026 + 0.020 * min(r, 5.0)) * (0.5 - pow(abs(2.0 * x), 1.2));
    RILL = max(g1 * g1, 0.8 * g2 * g2);
    // the lip is broken, and lowest toward us
    h += 0.16 * bell((r - RIM - 0.05) / 0.22) * (tnoise(vec3(P * 3.6, 2.0 + s)) - 0.50) - 0.17 * bell((d.x - 0.18) / 0.40) * step(d.y, 0.0) * bell((r - RIM) / 0.30);
    // an old vent on its side
    vec2 v = P - vec2(3.55, -2.3);
    float side = length(v);
    h += 0.34 * smoothstep(0.80, 0.12, side) - 0.16 * smoothstep(0.17, 0.03, side);
    FINE = 0.5;
    if(fine > 0.0 && ASK - h < 0.34){
        float g3 = ridged(tnoise(vec3(e_ * 29.0, 1.6 * r + s + 9.0))), g4 = ridged(tnoise(vec3(e_ * 61.0, 3.4 * r + s + 2.0)));
        h -= up * old * (0.060 * g3 * g3 * smoothstep(0.62, 0.34, w.g) + 0.022 * g4 * g4 * smoothstep(0.64, 0.38, v_.g)) * (0.5 + 0.22 * min(r, 4.0));
        vec3 a = vec3(d * r * 0.5 + d * 1.1, 0.0) + vec3(0.0, 0.0, 0.16 * r);                                     // (drawn out down the slope, as scree and flows lie)
        vec4 c = textureLod(u_billow, vec3(P.x, 0.5 * h, P.y) * 0.31, 0.0), e = textureLod(u_billow, a * 1.7 + 0.37, 0.0), f = textureLod(u_billow, vec3(P.x, h, P.y) * 3.7 + 0.71, 0.0);
        h += up * (0.072 * (0.5 - c.g) + 0.030 * (0.5 - c.b) + 0.044 * (0.5 - e.g) + 0.022 * (0.5 - e.b) + 0.009 * (0.5 - f.g)) + (1.0 - up) * 0.018 * (0.5 - f.g);
        RILL = max(RILL, 0.7 * g3 * g3);
        FINE = 0.40 * c.g + 0.32 * e.g + 0.28 * f.g;
    }
    float shore = P.y + AT.z - coast(P.x + AT.x);                    // and the sea begins
    return min(h, shore * (0.24 + 0.75 * smoothstep(0.3, 3.2, shore)) + 0.030 * smoothstep(0.0, 0.12, shore) - 0.012);
}

float town(float X){ return 0.05 + 0.80 * bell((X - 2.9) / 0.85) + 0.60 * bell((X + 3.7) / 0.55); }                          // how many houses there are at a place of the shore
vec3 lamplight(float h){ return mix(vec3(1.0, 0.62, 0.28), vec3(1.0, 0.86, 0.66), h); }

// ---- the rivers. Each has a row in the simulation: x its heat there, y how much lava lies there, z how loud its pitch is now.
float pitchOf(float i){ return mix(0.05, 0.85, fract(i * 0.618 + 0.13)); }
float widthOf(float i){ float h = hash11(i + 60.0 + 31.0 * u_seed); return 0.50 + 1.9 * h * h * h; }
float opens(float i){ float h = hash11(i + 80.0 + 31.0 * u_seed); return h < 0.45 ? 0.0 : 0.10 + 1.5 * sq((h - 0.45) / 0.55); }       // where it comes out: at the lip, or lower on the slope
float reachOf(float i){ float h = hash11(i + 40.0 + 31.0 * u_seed); return 0.9 + 8.0 * h * sqrt(h); }
float pace(float down){ return 0.055 * exp(-down / 4.6); }                                                                   // how fast it creeps, a second
float since(float down){ return 83.6 * exp(down / 4.6); }                                                                   // how long it has been on the way, but for a constant
vec4 river(float i, float down){ return held(vec2(sat(down / LONG), (3.5 + i) * u_sim_size.w)); }
// What the song did at a moment of the last seventeen seconds: x, y, z the strength of the fountain for low, middle and high clots, w over 0 in a drop; and energy, level, how big.
ivec2 slot(float at){ return ivec2(int(mod(floor(at * TICKS + 0.5), SLOTS)), 1); }
// The ash is billows. One leaves the crater each quarter of a second by the ash's own clock, climbs ever slower, takes air in and grows, rolls outward as it goes, and
// is swallowed by its neighbours or spreads out under the sky. The simulation keeps where each is and how large (row 2: a cell a billow, xyz from the crater's lip and w its
// radius; field 1: how strong the eruption was when it left, how far it has rolled, to which side of the column it lies, how thick it is by now).
const float BORN = 0.25, LIFT = 3.3, SLOW = 6.4, ROOF = 4.25, OLD = 78.0;
float climbed(float t){ return LIFT * log(1.0 + max(t, 0.0) / SLOW); }                                                       // how high ash is that long after it left
float ageAt(float y){ return SLOW * (exp(max(y, 0.0) / LIFT) - 1.0); }                                                       // and the other way round
float wide(float y){ float k = max(y, 0.0); return 0.27 + 0.68 * k - 0.030 * k * k; }                                        // how wide the column of an eruption is
vec3 spine(float y, float weak){ float k = max(y, 0.0); return vec3(-(0.12 * k + 0.045 * k * k) * (1.0 + 1.3 * weak), y, 0.34 + (0.62 * k - 0.050 * k * k) * (1.0 - 0.4 * weak)); }     // its middle: the wind bends it, away from the moon and from us
vec3 spine(float y){ return spine(y, 0.0); }
float merges(float y, float t){ return min(log2(0.30 * wide(y) * (SLOW + t) / (LIFT * BORN)), 3.4 + smoothstep(18.0, 34.0, t)); }                        // of 2^this billows one is left at that height
float load(float y){ return texelFetch(u_sim1, ivec2(int(mod(floor((CLOCK - ageAt(y)) / BORN), SLOTS)), 2), 0).x; }                  // how strong the eruption was that sent up the ash at that height

#ifdef WF_SIM
void tick(ivec2 c, out vec4 a, out vec4 b){
    a = cell(c); b = cell1(c);
    float dt = u_tick_dt, age = u_drop_age + u_late, calm = 1.0 - smoothstep(0.0, 0.5, u_build);
    if(c.y == 0){
        b = vec4(0.0);
        if(c.x == 0){
            vec4 m = u_tick < 0.5 ? vec4(0.0, 0.0, 0.2, 0.3) : a;
            float jet = (0.10 + 0.42 * sq(u_level) + 0.12 * u_energy) * calm + 0.86 * u_drop * (0.70 + 0.30 * exp(-max(age, 0.0) / 6.0) + 0.30 * sq(u_level));
            float heat = 0.20 + 0.24 * calm + 0.50 * sq(u_level) * calm + 0.26 * u_kick * (0.3 + 0.7 * u_big) + 0.62 * u_drop;
            m.x += dt * (u_drop - m.x) * (u_drop > m.x ? 1.5 : 0.45);
            m.z += dt * (jet - m.z) * (jet > m.z ? 5.0 : 0.9);
            m.w += dt * (heat - m.w) * (heat > m.w ? 16.0 : 1.6);
            a = m;
        } else if(c.x == 1){
            float now = 0.14 + 1.70 * u_level * u_level + 0.20 * u_level, beat = u_kick * (0.42 + 0.58 * u_big);
            a.x += dt * (now + 1.30 * beat - a.x) * (now + 1.30 * beat > a.x ? 34.0 : 8.5);
            if(u_tick < 0.5) a.z = 90.0;
            a.z += dt * (0.55 + 0.45 * cell(ivec2(0, 0)).x + 1.9 * u_drop * step(0.0, u_drop_age) * exp(-max(age, 0.0) / 0.9));     // the ash's own clock: it is driven up at the drop
        } else a = vec4(0.0);
        return;
    }
    if(c.y == 1){                                                    // the launches: written once, and then only read
        if(c != slot(u_time)) return;
        vec3 l = vec3(specSoft(0.10, 0.0, 2.4), specSoft(0.33, 0.0, 2.4), specSoft(0.60, 0.0, 2.4));
        a = vec4((0.16 + 0.95 * l * l) * (0.40 + 0.60 * u_energy) * calm, u_drop * (1.0 + 0.35 * exp(-max(age, 0.0) / 5.0)));
        b = vec4(u_energy, u_level, u_big, calm);
        return;
    }
    if(c.y == 2){                                                    // the billows
        vec4 m = cell(ivec2(0, 0)), k = cell(ivec2(1, 0));
        float N = floor(k.z / BORN), n = N - mod(N - float(c.x), SLOTS), t = k.z - n * BORN, e = b.x;
        if(u_tick < 0.5) e = 0.15;
        if(n == N) e = max(0.11 + 0.08 * u_energy * calm, max(m.x * (0.86 + 0.14 * u_level), u_drop * step(0.0, u_drop_age)));
        vec3 h = hash33(vec3(n, 61.0, 7.0));
        int j = int(n), rank = 0;
        while(rank < 6 && (j & 1) == 0){ j >>= 1; rank++; }
        float y = climbed(t), roof = ROOF + 0.9 * (h.x - 0.5), over = 0.40 * log(1.0 + exp(clamp((y - roof) / 0.40, -20.0, 20.0)));   // under the sky it climbs no more, and goes outward
        y -= over;
        float strong = smoothstep(0.24, 0.80, e), R = wide(y) * mix(0.40, 1.0, strong), turn = 2.39996 * n + 1.4 * (h.y - 0.5), out_ = (0.40 + 0.20 * h.z) * R + 0.95 * over;
        float r = (0.60 + 0.20 * h.y) * R * pow(1.0 - smoothstep(0.0, 1.0, merges(y, t) - float(rank)), 0.6) + 0.10 * over;
        a = vec4(spine(y, 1.0 - strong) + vec3(cos(turn), 0.0, sin(turn)) * out_ + vec3(-0.35, 0.0, 0.10) * over, strong > 0.0 && t > 0.0 ? r : 0.0);
        a.w *= 1.0 - 0.55 * smoothstep(30.0, OLD, t);
        b = vec4(e, 1.5 * log(wide(y) / wide(0.0)) + 0.35 * over, turn, strong * exp(-max(t - 16.0, 0.0) / 30.0) * smoothstep(OLD, 0.6 * OLD, t));
        return;
    }
    b = vec4(0.0);
    if(c.y < 3 || c.y >= 3 + int(RIVERS)){ a = vec4(0.0); return; }
    float i = float(c.y - 3), down = (float(c.x) + 0.5) * u_sim_size.z * LONG, f = pitchOf(i);
    vec4 m = a, up = cell(c - ivec2(1, 0));
    if(u_tick < 0.5){ a = vec4(0.62 * exp(-0.13 * down), smoothstep(1.0, 0.86, down / reachOf(i)), 0.0, 0.0); return; }
    float now = max(specSoft(f, 0.0, 1.2), 0.94 * specSoft(f, 0.0075, 1.6)), about = specSoft(f, 0.06, 4.5), l = sat((now - 0.14) / 0.74 + 0.7 * (now - about));
    float flows = (0.45 + 0.55 * smoothstep(0.05, 0.60, u_energy)) * (1.0 - smoothstep(0.02, 0.45, u_build));
    a.z = m.z + dt * (l - m.z) * (l > m.z ? 18.0 : 2.2);
    if(c.x == 0) up = vec4(flows * (0.26 + 0.85 * sq(a.z) + 0.45 * u_drop), flows, 0.0, 0.0);
    float v = pace(down) * (1.0 + 1.2 * u_drop) / (LONG * u_sim_size.z);
    a.x = m.x + dt * (v * (up.x - m.x) - 0.0055 * m.x);
    a.y = m.y + dt * v * (up.y * smoothstep(1.02, 0.92, down / (reachOf(i) + 1.6 * step(0.5, u_drop))) - m.y);
    a.w = 0.0;
}
#else

// ------------------------------------------------------------------------------------------------ what flies
// A clot that left the crater t seconds ago with speed v: its weight, the air that holds it back (drag: how much of its speed is gone in a second; a bomb hardly
// feels it, a spatter hangs in it) and the wind, all worked out. It falls on the slope, and rolls on down as it cools. rests: how long since it fell.
vec3 flown(vec3 v, float drag, float t){
    vec3 end = WIND * min(1.0, 2.0 * drag) - vec3(0.0, PULL / drag, 0.0);
    return vec3(0.0, TOP - 0.16, 0.0) + end * t + (v - end) * (1.0 - exp(-drag * t)) / drag;
}
bool thrown(vec3 v, float drag, float t, float roll, bool lies, inout vec3 P, out float rests){       // lies: it is on the ground at P.xz (all by one loop: the slope's height is long to compile)
    float a = 0.0, b = t, m = t;
    rests = 0.0;
    for(int k = 0; k < 14; k++){
        vec3 q = lies ? P : flown(v, drag, m);
        if(k == 13){                                                 // it lies where it fell. It hops once or twice, then rolls, faster and faster at first, and comes to rest
            rests = t - a;
            float s = rests / 2.6, r = length(q.xz * OVAL);
            if(r < RIM * 0.85) return false;                         // (back into the crater)
            q.xz *= 1.0 + roll * (s * s / (1.0 + s * s)) / max(r, 0.3);
        }
        float s = length(q.xz * OVAL);
        if(k == 0 && !lies && (q.y > cone(s) + 0.42 || (s < RIM && q.y > TOP - 0.17))){ P = q; return true; }          // well over the ground
        float h = height(q.xz, 0.0);
        if(lies){ P.y = h; return true; }
        if(k == 13){ P = vec3(q.x, h + 0.012 + 0.030 * roll * abs(sin(4.2 * rests)) * exp(-1.6 * rests), q.z); return true; }
        bool over = s < RIM * 0.9 ? m * PULL < v.y * 0.9 : q.y > h;
        if(k == 0 && q.y > h){ P = q; return true; }
        if(k > 0){ if(over) a = m; else b = m; }                     // when did it meet it?
        m = k == 12 ? a : 0.5 * (a + b);
    }
    return true;
}
// The speed that takes a clot so high, with the air's drag about made good. lean: how far from straight up; way: to which side.
vec3 throwing(float high, float drag, float lean, float way){ float up = sqrt(2.0 * PULL * high) * (1.0 + 1.3 * drag * sqrt(2.0 * high / PULL) * 0.33); return vec3(cos(way) * lean, 1.0, sin(way) * lean) * up; }


vec3 VENT(){ return AT + vec3(0.0, TOP, 0.0); }
// ------------------------------------------------------------------------------------------------ lightning
// It is in the ash and nowhere else. On a heavy beat, where the column is thick enough by now: a flash deep inside (kind 0: only its light is seen), a channel along
// the outside of the column, from high up down to the crater (1), or one from the cloud's side to the slope (2). a, b: its ends, from the crater's lip. on: how bright
// it is at this moment.
struct Bolt { vec3 a, b; float on, who, kind; };
vec3 round_it(float y, float turn, float out_){ return spine(y) + wide(y) * out_ * vec3(sin(turn), 0.0, -cos(turn)); }       // a place on the column: turn 0 is toward us
Bolt bolt(int n){                                                    // two to a beat, of the last four beats
    int k = n / 2, m = n % 2;
    vec4 beat = u_beats[k];
    vec3 h = hash33(vec3(beat.z, 61 + m, 7)), g = hash33(vec3(beat.z, 63 + m, 7)), j = hash33(vec3(beat.z, 65 + m, 7));
    float t = beat.x + within() - (m == 1 ? 0.05 + 0.16 * j.x : 0.0);
    Bolt l = Bolt(vec3(0.0), vec3(0.0), 0.0, 97.0 * fract(beat.z * 0.379 + 0.5 * float(m)) + 1.0, g.z < 0.34 ? 0.0 : g.z < 0.88 ? 1.0 : 2.0);
    if(t < 0.0 || t > 0.80 || beat.y < 0.28 || h.z > (m == 0 ? 0.82 : 0.45)) return l;
    float high = 1.2 + 2.9 * g.x;                                    // where it begins: where there is ash
    for(int i = 0; i < 5 && load(high + 0.25) < 0.40; i++) high *= 0.70;
    if(load(high + 0.25) < 0.40 || high < 0.30) return l;
    float turn = 1.9 * (h.x - 0.5);
    l.a = round_it(high, turn, 0.92);
    l.b = round_it((0.02 + 0.40 * g.y * g.y) * high, turn + 1.5 * (h.y - 0.5), 0.92);
    if(l.kind > 1.5){ float r = 0.60 + 1.7 * h.y; vec2 to = r * vec2(sin(1.25 * turn), -cos(1.25 * turn)) / OVAL; l.a = round_it(0.60 * high, turn, 0.9); l.b = vec3(to.x, cone(r) - TOP + 0.02, to.y); }
    // it strikes on the beat, and again along the same way, two to four times in a third of a second; its last glow dies
    float at[4] = float[4](0.0, 0.050 + 0.045 * j.x, 0.135 + 0.070 * j.y, 0.260 + 0.110 * j.z), big[4] = float[4](1.0, 0.50, 0.80 * step(0.30, j.x), 0.60 * step(0.55, j.y));
    for(int i = 0; i < 4; i++) if(t >= at[i]) l.on = max(l.on, big[i] * (exp(-(t - at[i]) / 0.028) + 0.16 * exp(-(t - at[i]) / 0.110)));
    l.on *= 0.50 + 0.90 * (1.0 - h.z);
    return l;
}
vec3 spark_(){ return mix(vec3(0.72, 0.80, 1.0), night() / max(luma(night()), 0.05) * 0.75, 0.22); }

#ifdef WF_VERTEX
const int FOUNTAIN = 200000, BEATS = 12 * 6500, BLAST = 56000, BOMBS = 44 * 420, EMBERS = 40000, HOUSES = 126 + 294 + 640;

// How far a jagged way from (0,0,0) to (1,0,0) has come at x: broken near its middle again and again, each half as the whole, and a little straighter each time.
// seg: how long the way is there for its share of x.
vec3 jagged(float x, float key, float rough, out float seg){
    vec3 lo = vec3(0.0), hi = vec3(1.0, 0.0, 0.0);
    float cell_ = 1.0, share = 1.0;
    for(int j = 0; j < 9; j++){
        vec3 r = hash23(vec2(key, cell_));
        vec2 q = hash22(vec2(key + 488.5, cell_));
        float pivot = 0.34 + 0.32 * r.x, w = TAU * r.y, far_ = length(hi - lo) * rough * (0.15 + 1.25 * q.x * q.x);
        vec3 mid = mix(lo, hi, pivot) + far_ * vec3(0.30 * (q.y - 0.5), cos(w), sin(w));
        if(x < pivot){ hi = mid; x /= pivot; cell_ *= 2.0; share *= pivot; }
        else { lo = mid; x = (x - pivot) / (1.0 - pivot); cell_ = 2.0 * cell_ + 1.0; share *= 1.0 - pivot; }
        rough *= 0.95;
    }
    seg = length(hi - lo) / share;
    return mix(lo, hi, x);
}
vec3 along(vec3 A, vec3 D, vec3 q){                                  // q in a frame that runs along D
    float l = length(D);
    vec3 x = D / l, y = normalize(cross(x, abs(x.y) > 0.9 ? vec3(1.0, 0.0, 0.0) : vec3(0.0, 1.0, 0.0))), z = cross(x, y);
    return A + l * (q.x * x + q.y * y + q.z * z);
}
// A point of a flash: the channel itself, its fourteen branches, their twigs. false: nothing there.
const int WAY = 896, BRANCH = 144, TWIG = 40, BOLT = WAY + 14 * BRANCH + 28 * TWIG;       // 4032
bool strikes(int id, out vec3 P, out float power, out float ds){
    int k = id / BOLT, m = id % BOLT;
    Bolt l = bolt(k);
    P = vec3(0.0); power = 0.0; ds = 0.0;
    if(l.on < 0.010 || l.kind < 0.5) return false;
    vec3 D = l.b - l.a;
    float len = length(D), seg, u;
    if(m < WAY){                                                     // the channel
        u = (float(m) + 0.5) / float(WAY);
        P = along(l.a, D, jagged(u, l.who, 0.30, seg));
        ds = len * seg / float(WAY); power = l.on;
    } else {
        int b, n; float x, from;
        bool twig = m >= WAY + 14 * BRANCH;
        if(!twig){ b = (m - WAY) / BRANCH; x = (float((m - WAY) % BRANCH) + 0.5) / float(BRANCH); }
        else { n = (m - WAY - 14 * BRANCH) / TWIG; b = n / 2; x = (float((m - WAY - 14 * BRANCH) % TWIG) + 0.5) / float(TWIG); }
        vec3 h = hash33(vec3(l.who, 71 + b, 7)), g = hash33(vec3(l.who, 91 + b, 7));
        from = 0.02 + 0.88 * (float(b) + h.x) / 14.0;
        if(g.z < 0.20) return false;
        vec3 A = along(l.a, D, jagged(from, l.who, 0.30, seg));
        // it leaves the channel at an acute angle, forward, and is shorter the later it does
        float w = TAU * h.y, tilt = 0.40 + 0.70 * h.z;
        vec3 E = along(vec3(0.0), D, (0.08 + 0.42 * g.x * g.x) * (1.0 - 0.40 * from) * vec3(cos(tilt), sin(tilt) * cos(w), sin(tilt) * sin(w)));
        if(!twig){
            P = along(A, E, jagged(x, l.who + 13.0 + float(b), 0.30, seg));
            ds = length(E) * seg / float(BRANCH); power = (0.10 + 0.24 * g.y) * l.on * (1.0 - 0.80 * x);
        } else {
            float half_ = n % 2 == 0 ? 0.28 : 0.60, w2 = TAU * fract(h.y * 7.0 + 0.4 * float(n % 2)), seg2;
            vec3 A2 = along(A, E, jagged(half_, l.who + 13.0 + float(b), 0.30, seg2)), F = along(vec3(0.0), E, (0.22 + 0.25 * g.y) * vec3(0.72, 0.69 * cos(w2), 0.69 * sin(w2)));
            P = along(A2, F, jagged(x, l.who + 41.0 + float(n), 0.30, seg));
            ds = length(F) * seg / float(TWIG); power = (0.04 + 0.10 * g.y) * l.on * (1.0 - 0.85 * x);
        }
    }
    float y = max(P.y, 0.03), R = wide(y), on_it = l.kind < 1.5 ? 1.0 : smoothstep(0.55, 0.95, P.y / max(l.a.y, 0.1));
    vec3 c = spine(y);                                               // it runs along the near side of the ash, now under its skin, now over it, and never beside it
    float x = P.x - c.x, side = 0.74 * R * x / (0.74 * R + abs(x)) * 1.45;
    P = mix(P, vec3(c.x + side, P.y, c.z - sqrt(max(R * R - side * side, 0.0)) * (0.93 + 0.36 * (tnoise(vec3(P * 2.6)) - 0.5))), on_it);
    P += VENT() - AT;
    return true;
}

// Clots are as pieces of anything torn are: very many small ones, a few large. u: 0..1. All shine alike for their heat, whatever their size.
float clot(float u){ return min(0.0019 * pow(max(1.0 - u, 1e-4), -0.40), 0.0095); }
float drag_(float size){ return 0.00100 / size; }                     // the air stops a small one soon and hardly slows a large one
float cools(float size){ return 3.4 + 1900.0 * size; }               // seconds
void particle(int id, out vec2 p, out float radius, out vec3 light){
    setup();
    p = vec2(9.0); radius = 0.0; light = vec3(0.0);
    vec3 P = vec3(0.0), v = vec3(0.0), core_ = vec3(0.0), j = vec3(0.0);
    float rests = 0.0, hot = 0.0, power = 1.0, size = 0.0, lasts = 1.0, core = 1.0, drag = 0.1, t = 0.0, roll = 0.0, x = 0.0;
    int way_ = 0;                                                    // how it goes: 0 thrown, 1 a bomb, 2 taken up, 3 a house
    float drawn = 0.20 * wf_shift / max(u_step, 1e-6);               // drawn as the way it goes in a fifth of a second: a camera's shutter at night
    int house = id - (FOUNTAIN + BEATS + BLAST + BOMBS + EMBERS + 8 * BOLT);
    if(house >= 0){                                                  // the lights of houses, along the shore, close together in two places, and a few up on the slope. Those by the water stand in it too (scene)
        int k = house < 126 ? 0 : house < 420 ? 1 : 2;
        float N = k == 0 ? 9.0 : k == 1 ? 21.0 : 45.0, i = float(house - (k == 0 ? 63 : k == 1 ? 126 + 147 : 420 + 320));
        vec3 h = hash33(vec3(i, 95.0, k)), g = hash33(vec3(i, 96.0, k));
        float X = (i + 0.2 + 0.6 * h.x) / N, up = k < 2 ? 0.035 + 0.05 * g.x : 0.07 + 0.55 * g.x * g.x * g.x;
        if(h.z > (k < 2 ? 0.70 : 0.55) * town(X)) return;
        P = vec3(X - AT.x, 0.0, coast(X) + up - AT.z);
        way_ = 3; size = (k < 2 ? 0.0027 : 0.0019) + 0.0016 * g.y * g.y;
        light = lamplight(h.y) * (0.9 + 2.2 * h.x) * (0.90 + 0.10 * sin(u_time * (0.7 + 2.0 * h.y) + 40.0 * h.x));
    } else if(id >= FOUNTAIN + BEATS + BLAST + BOMBS + EMBERS){
        float ds;
        if(wf_shift > 0.0) return;                                   // (a bolt does not move)
        if(!strikes(id - FOUNTAIN - BEATS - BLAST - BOMBS - EMBERS, P, power, ds)) return;
        P += vec3(AT.x, 0.0, AT.z);
        vec3 d = P - EYEAT;
        p = vec2(d.x * FLIP, d.y) * FOC / d.z + vec2(0.0, HZ);
        ds *= FOC / d.z;
        radius = max(0.00070, 0.62 * ds);
        light = (spark_() * 0.80 + 0.35) * 7.5 * power * 0.56419 * ds / radius;
        wf_depth = length(d) - 0.06;
        wf_soft = 0.16;
        return;
    }
    if(way_ == 3) ; else if(id < FOUNTAIN){                          // the fountain: every clot as fast as the song was loud when it left; small ones hang in the air, large ones go far
        vec3 h = hash33(vec3(id, 21, 7)), r = hash33(vec3(id, 22, 7));
        float span = 10.5 + 5.0 * h.z, one = floor(u_time / span + h.x), birth = (one - h.x) * span;
        t = u_time - birth + drawn;
        if(birth < 0.05 || t < 0.0) return;
        vec4 was = texelFetch(u_sim, slot(birth), 0);
        vec3 g = hash33(vec3(id, 23.0, one));
        float jet = floor(birth / 0.70), loud = r.z < 0.4 ? was.x : r.z < 0.75 ? was.y : was.z;
        vec3 way = hash33(vec3(id % 5, 24.0, jet));                  // it comes in jets, each with a lean and a force of its own
        if(g.z > 0.13 + 0.80 * loud + 0.90 * was.w * (0.45 + 0.55 * way.z)) return;
        size = clot(r.x);
        drag = drag_(size);
        float high = (0.070 + 0.62 * loud * (0.5 + way.z) + was.w * (0.45 + 1.25 * way.z * way.z)) * (0.04 + 0.96 * pow(r.y, 0.80));
        float a = TAU * mix(way.x, g.x, 0.30 + 0.65 * step(0.72, r.y)), lean = 0.050 * way.y + (0.080 + 0.030 * was.w) * sqrt(-2.0 * log(max(g.y, 2e-3)));
        v = throwing(high, drag, lean, a); roll = 0.9 * h.y * h.y;
        hot = 1.06 * exp(-t / cools(size)); lasts = 1.6 + 420.0 * size;
        core_ = vec3(0.02, 0.10 + 0.34 * FOUNT, 0.42);
    } else if(id < FOUNTAIN + BEATS){                                // a kick: gas bursts in the crater and tears a sheaf of lava out. It is fast for a moment, the air stops it, and it sinks
        int k = (id - FOUNTAIN) / 12;                                 // (never the beat's place in the row in it: at the next kick it has another, and all in the air would jump)
        vec4 beat = u_beats[(id - FOUNTAIN) % 12];
        float who = beat.z;
        t = beat.x + within();
        if(t < 0.0 || t > 16.0) return;
        vec4 was = texelFetch(u_sim1, slot(u_time - t), 0), now_ = texelFetch(u_sim, slot(u_time - t), 0);
        vec3 h = hash33(vec3(k, 31.0, who)), g = hash33(vec3(k, 32.0, who)), way = hash33(vec3(k % 23, 33.0, who));
        float heavy = beat.y * (0.30 + 0.70 * was.x) * (0.60 + 0.40 * now_.w);
        if(h.z > 0.05 + 0.95 * heavy) return;
        t += drawn - 0.14 * g.z * g.z;
        if(t < 0.0) return;
        size = clot(h.y);                                            // it flies in fingers, each its own way and as fast as it was torn off
        drag = 1.35 * drag_(size);
        float fast = (0.17 + mix(0.62, 0.22, smoothstep(0.002, 0.008, size)) * heavy) * (0.30 + 0.70 * way.z) * (0.30 + 0.70 * sqrt(h.x)), lean = 0.05 + 0.50 * mix(way.y * way.y, g.y * g.y, 0.35), a = TAU * mix(way.x, g.x, 0.10);
        v = vec3(cos(a) * lean, 1.0, sin(a) * lean) * fast; roll = h.x * h.x;
        hot = 1.10 * exp(-t / cools(size)); lasts = 1.6 + 420.0 * size;
        core_ = vec3(0.0, 0.26, 1.0);
    } else if(id < FOUNTAIN + BEATS + BLAST){                        // the drop's blast
        int k = id - FOUNTAIN - BEATS;
        float age = dropAge(), number = floor(u_time - age + 0.5);
        if(u_drop_age > 19.0) return;
        vec3 h = hash33(vec3(k, 51.0, number)), g = hash33(vec3(k, 52.0, number)), way = hash33(vec3(k % 71, 54.0, number));
        t = age + drawn - 0.22 * g.z * g.z;
        if(t < 0.0) return;
        size = clot(h.y);
        drag = 1.5 * drag_(size);
        float fast = (0.24 + mix(0.90, 0.24, smoothstep(0.002, 0.008, size)) * way.z * way.z) * (0.25 + 0.75 * sqrt(h.x)), lean = 0.04 + 0.66 * mix(way.y * way.y, g.y * g.y, 0.25), a = TAU * mix(way.x, g.x, 0.06);
        v = vec3(cos(a) * lean, 1.0, sin(a) * lean) * fast; roll = 1.1 * h.z * h.z;
        hot = 1.12 * exp(-t / cools(size)); lasts = 2.0 + 480.0 * size;
        core_ = vec3(0.0, 0.50, 1.0);
    } else if(id < FOUNTAIN + BEATS + BLAST + BOMBS){                // bombs: the air hardly holds them. Each sheds sparks and a thread of smoke on its way, and bursts where it falls
        int n = id - FOUNTAIN - BEATS - BLAST, k = n / 420;
        float age = dropAge(), number = floor(u_time - age + 0.5);
        vec3 h = hash33(vec3(k, 41.0, number)), g = hash33(vec3(k, 42.0, number));
        x = (float(n % 420) + 0.5) / 420.0;
        j = hash33(vec3(n, 43.0, number));
        float t0 = age - 0.05 - (k < 12 ? 0.8 * h.z * h.z : 0.9 + 17.0 * h.z), shed = 2.8 * x * x;
        if(u_drop_age > 36.0 || t0 < 0.0 || t0 > 18.0) return;
        v = throwing(0.34 + 0.95 * g.z * g.z, 0.03, 0.12 + 0.46 * h.y, TAU * h.x);
        way_ = 1; drag = 0.03; t = t0; size = g.x; power = shed;
    } else {                                                         // embers: what is so light that the hot air takes it up with the ash. They flicker, cool and are gone
        int k = id - FOUNTAIN - BEATS - BLAST - BOMBS;
        vec3 h = hash33(vec3(k, 81, 7)), r = hash33(vec3(k, 82, 7));
        float span = 7.0 + 6.0 * h.z, one = floor(u_time / span + h.x), birth = (one - h.x) * span;
        t = u_time - birth + drawn;
        if(birth < 0.05 || t < 0.0) return;
        vec4 was = texelFetch(u_sim, slot(birth), 0);
        vec3 g = hash33(vec3(k, 83.0, one));
        way_ = 2;
        if(g.z > 0.07 + 0.26 * was.x + 0.70 * was.w) return;
        float y = climbed(t) * (0.55 + 0.50 * r.x), big = was.w > 0.5 ? 1.0 : 0.0, R = wide(y) * mix(0.42, 0.95, big), turn = TAU * g.x + 0.16 * t * (0.5 + r.y), out_ = 0.30 + 0.90 * sqrt(g.y);
        P = spine(y, 1.0 - big) + R * out_ * vec3(cos(turn), 0.0, sin(turn)) * smoothstep(-0.2, 2.2, t) - vec3(0.0, 0.0, 0.30 * exp(-t));
        P += 0.50 * R * (vec3(tnoise(vec3(P.xy * 1.7, 0.10 * u_time + 3.0 * h.x)), tnoise(vec3(P.yz * 1.7, 0.11 * u_time + 9.0)), tnoise(vec3(P.zx * 1.7, 0.09 * u_time + 17.0))) - 0.5);
        P.y += TOP;
        hot = 1.00 * exp(-t / (4.5 + 6.5 * r.z)) * (0.82 + 0.18 * sin(u_time * (3.0 + 6.0 * h.y) + 40.0 * g.x)); size = 0.0022 + 0.0012 * step(0.93, g.y); power = 1.0 + 6.0 * pow(fract(g.y * 13.0), 9.0);          // (a few shine far, most are dust)
        core = smoothstep(0.05, 0.35, length(P - vec3(0.0, TOP, 0.0)));
    }
    if(way_ != 2 && !thrown(v, drag, t, roll, way_ == 3, P, rests)) return;
    if(way_ == 1){
        float shed = power, big = size;
        power = 1.0;
        if(rests > 0.0){                                             // a bomb has fallen: pieces of it hop on down the slope
            if(x > 0.70) return;
            float s = rests, hop = 0.040 + 0.060 * j.y, r = length(P.xz * OVAL), out_ = (0.03 + 0.15 * j.x * j.x) * (1.0 - exp(-s / 2.2)) * 1.6;
            vec2 e = normalize(P.xz * OVAL + 1e-4);
            P.xz += e * out_ + vec2(-e.y, e.x) * 0.16 * (j.z - 0.5) * (1.0 - exp(-s / 2.2));
            P.y += cone(r + out_) - cone(r) + max(0.0, hop * s - 0.5 * PULL * 2.2 * s * s) + 0.3 * max(0.0, hop * (s - 1.3) - 0.5 * PULL * 2.2 * (s - 1.3) * (s - 1.3)) * step(1.3, s);
            size = clot(0.85 * j.y); hot = 1.02 * exp(-s / cools(size)); lasts = 3.0 + 4.0 * j.x; rests = 0.6 * s;
        } else {
            if(shed > t) return;
            P = flown(v, drag, t - shed) + shed * (0.55 * WIND + vec3(0.0, -0.010, 0.0)) + (0.001 + 0.013 * shed) * (j - 0.5);
            hot = 1.10 * exp(-t / 26.0) * exp(-shed / 1.3); size = x < 0.03 ? 0.0075 + 0.0040 * big : 0.0022; power = x < 0.03 ? 1.0 : 0.80 * (1.0 - x);
        }
    }
    if(core_.y > 0.0) core = 0.01 + 0.99 * sq(smoothstep(core_.x, core_.y, length((P - vec3(0.0, TOP, 0.0)) * vec3(1.0, core_.z, 1.0))));       // (in the thick of it one hides the other)
    if(way_ < 3 && P.y < 0.02) return;
    hot = clamp(hot, 0.0, 1.12) * (rests > 0.0 ? exp(-rests / (2.4 * lasts)) : 1.0);
    P += vec3(AT.x, 0.0, AT.z);
    vec3 d = P - EYEAT;
    if(d.z < 0.5) return;
    if(way_ < 3) light = molten(hot) * (2.6 * hot * hot * hot * hot + 0.015) * core * power * (0.72 + 0.28 * NOW);
    wf_depth = length(d) - (way_ < 3 ? 0.03 : 0.10);
    wf_soft = 0.08;
    p = vec2(d.x * FLIP, d.y) * FOC / d.z + vec2(0.0, HZ);
    radius = size * FOC / d.z;
}
#else
// ------------------------------------------------------------------------------------------------ the night
vec2 moonAt(){ float s = progress(); return vec2(1.17 - 0.22 * s, 0.36 + 0.66 * sqrt(s) * (1.0 - 0.12 * s)); }    // from the horizon's middle, in the picture
const float MOONR = 0.092;
vec2 seen(vec3 P){ vec3 c = P - EYEAT; return c.xy / c.z * FOC; }
vec3 FLASH;                                                          // how the sky and the ground are lit by lightning now: xy where from, from the crater's lip, z how much
vec3 strike(){
    vec3 s = vec3(0.0, 1.0, 0.0);
    for(int k = 0; k < 8; k++){ Bolt l = bolt(k); float on = l.on * (l.kind < 0.5 ? 0.8 : 1.0); if(on > s.z) s = vec3(mix(l.a, l.b, 0.35).xy, on); }
    return s;
}
// Stars: a pixel or two, most of them faint. N: how many places for one there are across.
float star(vec2 at, float N, float few){
    vec2 g = at * N, i = floor(g);
    vec3 h = hash33(vec3(i, N));
    if(h.z > few) return 0.0;
    float s = 1.5 / u_res.y * (0.75 + 0.55 * step(h.z, 0.04 * few)), m = pow(fract(h.z * 173.0), 5.0);
    return bell(length((fract(g) - 0.15 - 0.70 * h.xy) / N) / s) * (0.10 + 0.90 * m) * (0.90 + 0.10 * sin(u_time * (1.0 + 2.0 * h.x) + 40.0 * h.y));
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
    vec3 flash = FLASH, blue = night();
    vec3 c = C_BG * 0.06 + blue * (0.0050 + 0.026 * exp(-2.6 * up) + 0.012 * exp(-9.0 * up));
    // stars: many and small, thick in one band; the moon drowns those beside it, the fire those over it, the cloud those behind it
    vec2 g = rot(-0.6 + 0.9 * u_seed) * at;
    float n = fbm3(vec3(g * 1.6, 4.0 + 9.0 * u_seed)), band = bell((g.y - 0.30) / 0.42), few = smoothstep(0.06, 0.7, up) * smoothstep(0.02, 0.6, d - MOONR) * smoothstep(0.02, 0.0, soft) * sq(1.0 - cloud) * (1.0 - 0.75 * HEAT * exp(-fire / 0.7));
    c += mix(blue, vec3(0.9), 0.35 * n) * band * sq(smoothstep(0.35, 0.85, n)) * 0.040 * smoothstep(0.0, 0.5, up) * (1.0 - 0.7 * HEAT * exp(-fire / 0.9));
    if(few > 0.0) c += mix(vec3(1.0), blue, 0.25) * few * (1.10 * star(at, 11.0, 0.30) + (0.40 + 0.40 * band * n) * star(at + 3.1, 33.0, 0.30) + (0.04 + 0.60 * band * n) * star(at + 7.7, 96.0, 0.20));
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
    // the drop's blast runs out through the air at the speed of sound, and thin cloud whitens for a moment where it goes
    float gone = dropAge(), wave = gone > 0.0 && gone < 7.0 ? fire * 12.3 / FOC - 0.62 * gone - 0.30 * (1.0 - exp(-gone / 0.4)) : 9.0;
    c += (moonlight() * 0.5 + molten(0.60) * 0.5) * (bell(wave / 0.045) + 0.35 * exp(-max(-wave, 0.0) / 0.35) * step(wave, 0.0)) * exp(-gone / 1.4) * (0.018 + 0.085 * cloud) * smoothstep(-0.02, 0.10, at.y - seen(VENT()).y + 0.25);
    // the air over the fire glows
    c += molten(0.60) * HEAT * NOW * (0.055 * exp(-fire / 0.20) + 0.010 * exp(-fire / 0.70)) + spark_() * flash.z * 0.030 * exp(-fire / 0.8);
    // land far off, range behind range
    float hx = at.x * 1.1 + 5.0 * u_seed, far1 = 0.030 + 0.150 * sq(fbm(vec2(hx * 1.5, 3.0))) * smoothstep(-0.2, 1.1, at.x), far2 = 0.010 + 0.075 * sq(fbm(vec2(hx * 2.9, 9.0))) * smoothstep(0.1, 1.2, at.x);
    c = mix(c, blue * 0.020 + milk * 0.30 * exp(-abs(v.x) / 0.5), 0.75 * smoothstep(far1 + 0.003 + soft, far1 - 0.003 - soft, at.y));
    return mix(c, blue * 0.011 + milk * 0.10 * exp(-abs(v.x) / 0.4), 0.88 * smoothstep(far2 + 0.002 + soft, far2 - 0.002 - soft, at.y));
}

// ------------------------------------------------------------------------------------------------ the ash, and the lava that burns in it
const mat3 TILT = mat3(0.00, 0.80, 0.60, -0.80, 0.36, -0.48, -0.60, -0.48, 0.64);
float GAP, ASHAT;                                                    // how far it is to the ash at the least; how far off the ash is that hides what is behind it
// A billow's own heads at q, about 0. u: q in its own space, where it turns; m: the large ones there.
vec3 within_(vec3 q, int who, vec4 a, out float grown){
    vec4 b = texelFetch(u_sim1, ivec2(who, 2), 0);
    vec3 u = (q - a.xyz) / a.w, t = vec3(-sin(b.z), 0.0, cos(b.z));
    float c = cos(b.y), s = sin(b.y);
    grown = b.w;
    return TILT * (u * c + cross(t, u) * s + t * dot(t, u) * (1.0 - c)) + fract(float(who) * vec3(0.3719, 0.6180, 0.2371)) * 19.0;
}
float large(vec4 m){ return 0.84 * (m.g - 0.44) + 0.95 * (m.a - 0.5) + 0.34 * (m.r - 0.42); }                                // (none is a ball)
float small(vec3 u, vec4 m, float radius, bool all){                 // heads on its heads, and smaller ones on those. The finest are taken up anew as it grows, so that they stay fine
    vec3 v = u + 0.20 * (m.a - 0.5);
    float d = 0.30 * (textureLod(u_billow, v * 0.83, 0.0).g - 0.46), g = log2(max(radius, 0.05) / 0.22), n = floor(g), f = g - n, z = exp2(n);
    d += 0.150 * (mix(textureLod(u_billow, v * 1.25 * z, 0.0).g, textureLod(u_billow, v * 2.5 * z, 0.0).g, f) - 0.46);
    if(all) d += 0.080 * (mix(textureLod(u_billow, v * 3.4 * z, 0.0).g, textureLod(u_billow, v * 6.8 * z, 0.0).g, f) - 0.46);
    return d;
}
// How thick the ash is at q, from the crater's lip. in_: how deep q lies in it, in a billow's radius; crease: 0 where two billows meet, 1 far from it; h: how far that
// billow stands out there; who: which it is.
float ash(vec3 q, out float in_, out float crease, out float h, out int who){
    vec2 d = vec2(-9.0);
    vec4 A = vec4(0.0), M = vec4(0.0);
    vec3 U = vec3(0.0);
    float thick = 0.0;
    who = -1; in_ = -9.0; crease = 1.0; h = 0.0; GAP = 9.0;
    // from the youngest that may reach up to q to the oldest that may reach down to it, over those that their neighbours have swallowed
    float t1 = q.y > 0.9 ? OLD : ageAt(2.3 * max(q.y, 0.0) + 0.75), n = floor((CLOCK - ageAt(0.60 * q.y - 0.16)) / BORN);
    for(int j = 0; j < 48; j++){
        float t = CLOCK - n * BORN;
        if(t > t1 || n < 0.0) break;
        int i = int(n) & 511;
        vec4 a = texelFetch(u_sim, ivec2(i, 2), 0);
        if(a.w > 0.03){
            float l = length(q - a.xyz), k = 1.0 - l / a.w;
            GAP = min(GAP, l - 1.34 * a.w);
            if(k > -0.62 && k + 0.75 > d.y){                         // each with its large heads: the one that stands out farthest here is seen, and where two meet there is a crease as ragged as they are
                float grown;
                vec3 u = within_(q, i, a, grown);
                vec4 m = textureLod(u_billow, u * 0.250, 0.0);
                k += large(m);
                if(k > d.x){ d = vec2(k, d.x); A = a; M = m; U = u; thick = grown; who = i; } else if(k > d.y) d.y = k;
            }
        }
        float s = exp2(floor(max(merges(a.y, t), 0.0)));
        n = (ceil(n / s) - 1.0) * s;
    }
    if(d.x < -0.24) return 0.0;
    float by = d.x - d.y;
    h = large(M);
    float f = small(U, M, A.w, true) * smoothstep(-0.24, 0.0, d.x) * (0.35 + 0.65 * smoothstep(0.0, 0.16, by));       // (no crumbs in the air round it)
    in_ = d.x + f + 0.030 * sq(max(1.0 - by / 0.12, 0.0));
    crease = smoothstep(0.0, 0.36, by + 0.5 * f) * smoothstep(-0.32, 0.50, h + f);
    GAP = max(GAP, -0.55 * in_ * A.w);
    return sat(in_ * A.w * 11.0) * thick;
}
float heads(vec3 q, int who){ vec4 a = texelFetch(u_sim, ivec2(who, 2), 0); float g; vec3 u = within_(q, who, a, g); vec4 m = textureLod(u_billow, u * 0.250, 0.0); return large(m) + small(u, m, a.w, false); }
// The lava that is thrown too thick to be single clots: it wells up, tears into rags and falls apart as it goes. How much of it is at q, and how hot.
float lava(vec3 q, out float hot){
    float y = q.y + 0.16, H = 0.05 + 0.80 * FOUNT;
    hot = 0.0;
    if(y < 0.0 || y > H * 1.2) return 0.0;
    float r = length(q.xz), k = y / H, wide = 0.045 + 0.26 * FOUNT * k * (1.35 - 0.60 * k);
    if(r > 1.6 * wide) return 0.0;
    float t = 0.17 * u_time, s = 0.22 + 0.9 * wide;
    vec4 a = textureLod(u_billow, vec3(q.x / s, 1.3 * y - 1.3 * t, q.z / s) * 0.80, 0.0), b = textureLod(u_billow, vec3(q.x / s, 1.7 * y - 1.9 * t, q.z / s) * 2.6 + 0.3, 0.0), c = textureLod(u_billow, vec3(q.x / s, 1.9 * y - 2.3 * t, q.z / s) * 7.0 + 0.7, 0.0);
    float d = a.g * 0.62 + b.g * 0.50 + 0.34 * c.g - 0.60 - 0.50 * sq(r / wide) - 0.62 * smoothstep(0.10, 0.95, k);
    hot = 0.92 - 0.32 * k - 0.30 * sq(r / wide) + 0.45 * (b.g - 0.5) + 0.25 * (c.g - 0.5);
    return sat(4.5 * d);
}
// What the wind takes along day and night: steam and thin ash, a soft veil that leans over. Two pictures of it, each carried along, let go and taken up anew.
float steam(vec3 q, out float much){
    float y = max(q.y + 0.10, 0.0), t = ageAt(y), e = texelFetch(u_sim1, ivec2(int(mod(floor((CLOCK - t) / BORN), SLOTS)), 2), 0).x, R = (0.10 + 0.27 * y) * (0.8 + 0.8 * e), sum = 0.0;
    vec3 c = spine(y, 1.0);
    float rho = length(q.xz - c.xz) / R;
    much = 0.0;
    if(rho > 1.3 || q.y < -0.1 || y > 4.6) return 0.0;
    vec2 p = (q.xz - c.xz) / R;
    for(int k = 0; k < 2; k++){                                      // up the column its pattern lies by when it left: what climbs slower lies closer, and grows wider with it
        float s = CLOCK / 14.0 + 0.5 * float(k), n = floor(s), w = 1.0 - abs(2.0 * (s - n) - 1.0);
        vec4 m = textureLod(u_billow, vec3(p.x * 0.20, 0.42 * log(1.0 + 2.6 * y) - 0.030 * (CLOCK - 14.0 * n), p.y * 0.20) + 0.37 * n + 0.5 * float(k), 0.0), f = textureLod(u_billow, vec3(p.x * 0.55, 1.15 * log(1.0 + 2.6 * y) - 0.085 * (CLOCK - 14.0 * n), p.y * 0.55) + 0.11 * m.a + 0.61 * n, 0.0);
        sum += w * (m.r + 0.55 * (f.g - 0.5) + 0.30 * (f.b - 0.5));
    }
    much = e;
    return sat((sum - 0.22 - 0.36 * rho * rho) * 1.9) * smoothstep(4.4, 1.5, y) * smoothstep(-0.10, 0.10, q.y);
}
vec3 smoke(vec3 o, vec3 rd, float far_, vec3 col, float px){
    ASHAT = 1e4;
    if(rd.z < 0.05) return col;
    o -= VENT();
    vec3 a = o - rd * o.z / rd.z;                                    // where it goes by the crater's own plane
    if(a.y < -1.2 || a.x > 6.0 || a.x < -8.5) return col;
    float t = max((-4.6 - o.z) / rd.z, 0.0), end = min((7.5 - o.z) / rd.z, far_);
    if(rd.y > 0.0){ t = max(t, (-0.70 - o.y) / rd.y); end = min(end, (ROOF + 2.2 - o.y) / rd.y); } else if(o.y < -0.70) return col;
    if(end <= t) return col;
    float T = 1.0, dt = 0.034, jit = fract(ign(gl_FragCoord.xy) + 0.618 * floor(u_time * 60.0));
    vec3 sum = vec3(0.0), fire = grey(molten(0.80), 0.10), glow_ = grey(molten(0.62), 0.20), moon = grey(moonlight(), 0.45), air_ = grey(night(), 0.45), rim = normalize(vec3(0.80, 0.46, -0.38));
    float hot = HEAT * NOW, tall = 0.05 + 0.55 * FOUNT;
    Bolt l[4];                                                       // those that shine now, four at the most
    int lit = 0;
    for(int k = 0; k < 8; k++){ Bolt b = bolt(k); if(b.on > 0.012 && lit < 4) l[lit++] = b; }
    t += dt * jit;
    for(int i = 0; i < 90 && t < end; i++){
        vec3 q = o + rd * t;
        int who;
        float in_, crease, h, d = ash(q, in_, crease, h, who), gap = GAP, burns, much, l0 = q.y < 1.0 && dot(q.xz, q.xz) < 0.5 ? lava(q, burns) : 0.0;
        if(l0 > 0.01){                                               // burning lava: it shines, and hides what is behind it
            float k = 1.0 - exp(-l0 * 15.0 * dt);
            sum += T * k * molten(burns) * (0.05 + 0.62 * burns * burns);
            T *= 1.0 - 0.85 * k;
        }
        if(d > 0.004){
            // the fire under it, the moon beside it, what comes down from the sky, and lightning in it
            vec3 to = vec3(0.0, clamp(q.y - 0.25, 0.0, tall), 0.0) - q, c = spine(q.y);
            float away = length(to), g1 = 0.045 + 0.030 * q.y, side = dot(normalize(vec3(q.x - c.x, 0.25 * wide(q.y), q.z - c.z)), rim);
            to /= away;
            float at[3];                                             // does the billow itself stand between it and the fire, or the moon?
            for(int j = 0; j < 3; j++) at[j] = heads(q + (j == 0 ? vec3(0.0) : (j == 1 ? to : rim) * g1), who);
            float dark = sat((at[1] - at[0]) * 3.2 + 0.5), shade = sat((at[2] - at[0]) * 3.2 + 0.5);
            vec4 b = texelFetch(u_sim, ivec2(who, 2), 0);
            vec3 n = normalize(q - b.xyz);
            float by_fire = sat(0.30 + 0.75 * dot(n, to)) * sq(1.0 - dark) * 1.8, by_moon = sat(0.25 + 0.80 * dot(n, rim)) * sq(1.0 - shade) * 1.8 * smoothstep(-0.35, 0.55, side), open_ = 0.14 + 0.98 * crease;
            vec3 light = mix(glow_, fire, exp(-away / 0.55)) * hot * (0.06 + by_fire) * open_ * (0.20 / (0.10 + away * away) + 0.090 / (0.35 + 0.35 * away));
            light += moon * (0.150 * by_moon + 0.007) * open_;
            light += air_ * (0.010 + 0.012 * sat(0.5 + 0.5 * n.y)) * open_;
            for(int k = 0; k < lit; k++){                            // its light, all along its way. Deep in the cloud it is all there is to see of it
                vec3 A = l[k].a, D = l[k].b - A;
                float x = sat(dot(q - A, D) / dot(D, D));
                vec3 p = A + D * x;
                if(l[k].kind < 0.5) p = mix(p, spine(p.y), 0.60);
                float b = distance(q, p);
                light += spark_() * l[k].on * (l[k].kind < 0.5 ? 1.5 : 1.0) * (0.145 / (0.030 + b * b) * exp(-1.3 * b) + 0.42 * exp(-0.62 * b)) * (0.35 + 0.65 * sat(0.45 + 0.8 * dot(n, normalize(p - q)))) * open_;
            }
            float k = 1.0 - exp(-d * 34.0 * dt);
            sum += T * k * light;
            T *= 1.0 - k;
            if(T < 0.45 && ASHAT > 9e3) ASHAT = t;
            if(T < 0.012) break;
        }
        t += d > 0.004 || l0 > 0.01 ? dt : max(dt, 0.80 * gap);
        dt = 0.034 + 0.008 * max(q.y, 0.0);
    }
    if(T > 0.02){                                                    // and the veil
        float t0 = max((-2.0 - o.z) / rd.z, 0.0), t1 = min((3.4 - o.z) / rd.z, min(far_, ASHAT)), T1 = 1.0, st = (t1 - t0) / 26.0;
        if(rd.y > 0.0){ t0 = max(t0, (-0.12 - o.y) / rd.y); t1 = min(t1, (4.6 - o.y) / rd.y); st = (t1 - t0) / 26.0; }
        vec3 s1 = vec3(0.0);
        if(t1 > t0) for(int i = 0; i < 26; i++){
            vec3 q = o + rd * (t0 + (float(i) + jit) * st);
            float much, d = steam(q, much), away = length(q - vec3(0.0, 0.3 * tall, 0.0));
            if(d < 0.004) continue;
            float k = 1.0 - exp(-d * 1.5 * st * (0.7 + 1.2 * much));
            s1 += T1 * k * (glow_ * hot * (0.10 / (0.06 + away * away) + 0.028 / (0.3 + away)) + moon * 0.050 + air_ * 0.020);
            T1 *= 1.0 - k;
        }
        sum += T * s1; T *= T1;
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
    float d = abs(x + 0.13 * (still.a - 0.5)) * TAU * r / RIVERS + 0.6 * wide * (still.g - 0.5), lies = smoothstep(0.08, 0.55, m.y) * smoothstep(opens(i) - 0.01, opens(i) + 0.05, down);
    float isle = smoothstep(0.50, 0.64, still.r) * smoothstep(0.018, 0.032, wide) * smoothstep(0.5, 1.5, down);
    float runs = smoothstep(wide + foot, max(0.70 * wide - foot, 0.0), d) * min(1.0, (wide + 0.4 * foot) / foot) * lies * (1.0 - 0.96 * isle), near = lies * exp(-max(d - wide, 0.0) / (0.022 + 0.013 * r));
    float heat = max(m.x, 0.20 * m.y) * (0.52 + 0.30 * NOW) * (0.70 + 0.55 * hash11(i + 7.0)) + 0.66 * m.z * m.y * exp(-down / 1.9);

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
    vec3 flash = FLASH;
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
    vec3 sum = vec3(0.0), silver = mix(grey(moonlight(), 0.4), grey(night(), 0.4), 0.5) * 0.060, ember = grey(molten(0.62), 0.2), flash = FLASH;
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
            float w = X - x + 0.010 * tall * sin(5.0 * v + 30.0 * h.x) - 0.0035 * v * v * sin(0.9 * u_time + 20.0 * h.y), side = w < 0.0 ? 0.0 : 1.0, aw = abs(w);
            // branch over branch: each hangs, is as long as it likes, and grows thin toward its tip
            float n_ = 15.0 + 11.0 * h.y, g = (v + 0.42 * aw / tall) * n_ + 7.3 * side, tier = floor(g), f = g - tier;
            vec3 b = hash33(vec3(i + 13.0 * float(j), tier, 5.0 + side));
            float needles = tnoise(vec3(at * vec2(230.0, 150.0), i)) - 0.5 + 0.7 * (tnoise(vec3(at * vec2(560.0, 420.0), i + 3.0)) - 0.5);
            float half_ = tall * 0.170 * pow(1.0 - v, 0.80) * (0.40 + 0.80 * b.x) * (0.22 + 0.78 * pow(1.0 - f, 0.8 + b.y)) * smoothstep(-0.03, 0.10, v) + tall * (0.0035 + 0.017 * needles * (0.3 + 0.7 * (1.0 - v)));
            cover = max(cover, smoothstep(half_ + px, half_ - px, aw) * smoothstep(1.0, 0.985, v));
        }
    }
    float bank = -0.955 + 0.085 * smoothstep(0.35, 1.8, abs(at.x - 0.12)) + 0.030 * tnoise(vec3((at.x + 0.42 * EYEAT.x) * 3.0, 5.0, 1.0)) + 0.010 * tnoise(vec3((at.x + 0.42 * EYEAT.x) * 40.0, 7.0, 1.0));
    return max(cover, smoothstep(bank + px, bank - px, at.y));
}

vec4 scene(vec2 p, vec2 uv){
    setup();
    float px = 1.0 / (FOC * 0.5 * u_res.y);
    vec2 at = vec2(p.x * FLIP, p.y);
    float tree = pines(at, 1.3 / u_res.y);
    vec3 flash = FLASH = strike();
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
            float w = (X - (i + 0.2 + 0.6 * h.x) / N) + 0.10 * g.x;
            if(h.z < 0.70 * town((i + 0.2 + 0.6 * h.x) / N)) add += lamplight(h.y) * (0.020 + 0.055 * h.x * h.x) * bell(w / (0.012 + 0.09 * below)) * exp(-below / (0.016 + 0.045 * h.x)) * (0.15 + 1.6 * tnoise(vec3(X * 40.0, p.y * 260.0, 1.2 * u_time)));
        }
        // the fire's own way over it: a broad path of sparks toward us
        float az = at.x - seen(VENT()).x, out_ = HZ - p.y, sp = tnoise(vec3(W.xz * vec2(16.0, 60.0) + vec2(0.0, 0.5 * u_time), 0.45 * u_time)) * tnoise(vec3(W.xz * vec2(43.0, 170.0) - vec2(0.0, 1.1 * u_time), 0.8 * u_time + 5.0));
        sp *= mix(1.0, 0.30 + 1.5 * tnoise(vec3(W.xz * vec2(110.0, 520.0) + vec2(0.0, 1.6 * u_time), 1.1 * u_time)), 0.85 * smoothstep(3.2, 0.9, tw));      // (near us it is broken finer)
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
    col = col * gain + add;
    col = mix(col, night() * 0.0010 + spark_() * flash.z * 0.004, tree);
    wf_depth = sea ? first : min(first, ASHAT);                      // (what flies behind thick ash is not seen, and lightning goes in and out of it)
    return vec4(max(col, 0.0), 0.0);
}
#endif
#endif
