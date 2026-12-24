/* meta
{"title": "Volcano", "family": "nature", "roles": ["pick"], "energy": 3, "mood": [0.72, 0.30],
 "demo_palette": "ember", "affinity": ["volcano", "lava", "eruption", "magma", "crater"],
 "cover": "world", "disc": [0.72, 0.36, 0.22], "rings": ["none"], "particles": 466488,
 "lens": ["depth", "focus", "streaks"], "sim": {"size": [512, 302], "rate": 240, "fields": 2}, "solid": "volcano",
 "clock": [0.45, 0.0, 1.35], "kick_light": 0.30, "hit_soft": 0.3, "ring_soft": 0.6,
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
//   the sound wave is the streak that the fire has on the sea: every light on water wavers, and this one wavers as the wave does. How wide the light lies round it is how loud
//                  the song was: that comes toward us over the water.
//   the pitches    are the lights of the town, bass at the left end of the shore and the highest at the right: each stands in the water as deep as its pitch is loud.
//   the notes      are the rivers of lava, each with a pitch of its own. A note lets hot rock out at the crater, and that creeps down its gully; the river whose pitch sounds
//                  now glows brighter all along its way at once.
//   its loudness   is the fountain in the crater: every clot leaves as fast as the song was loud at that moment. The fire's light near the crater is
//                  the song's level now; on the sky, the haze, the high ash and the sea it follows over a second or two, or the picture's edges would open and shut with every kick.
//   a kick         is a bubble of gas that bursts in the crater and flings a crown of lava out against the sky, in fingers. The air stops it, and it comes down in arcs.
//   a build-up     lets the lava sink: nothing more comes over the lip, and the rivers go dark from the top.
//   a drop         is the eruption: the blast, a fountain up to a kilometre high, bombs, and a column of ash that climbs, leans with the wind and spreads under the sky. When it
//                  is over the ash lets go of the crater, drifts off, swells and thins, and is gone within a minute.
//   a main drop    (u_drops: the drops themselves, not the soft ones) breaks the summit, for good, and the last one the most. The pressure is under it before: six seconds ahead the rock that will go
//                  begins to glow in its cracks, more and more of it, with the notes, and swells; in the last two gas hisses out here and there; in the last quarter of a second nothing gets out
//                  any more, the fountain sinks, and all the light gathers in one crack. On the drop's own frame that one bursts. Whole leaves of the mountain, its skin and its rivers on them, are
//                  thrown open round it, part a few tenths of a second later and fly; the wall that has lost its hold leans over and comes down after them, and rock still falls half a minute later.
//                  Every stone goes on to where it lands: it raises dust, bounces, rolls and lies there to the end of the song, or goes into the lava, and a few great ones fly right over us into the
//                  bay, where the water leaps up, steams, and rings run out that bend every light on it. Meanwhile a lake of lava lies open up there, higher with the bass, torn by the kicks, its
//                  cracks lit by the melody, and runs out over the broken rim in new rivers. In a quiet song it skins over; when the last drop's part is over the fire goes down and leaves it to see.
//   its heavy beats are lightning in the ash: a channel along its near side or out of it to the slope, white for a moment, and a breath of light on the ash round it.
//   the song's way is the moon: it rises out of the haze at the beginning and stands high at the end, and we go slowly along the shore: the mountain is
//                  at one side when it begins.
//   the seed       says on which side the mountain stands, how its gullies run and what stars there are.
//
// How large it is comes from small things and from slow ones. A unit is some 600 m, so the mountain is 3700 m high and 7 km off. From there a rock that is thrown
// 400 m high needs ten seconds and more to fall back, ash as long for its first two kilometres, lava creeps. Its slopes are long and grow gentle, its gullies are many,
// clots of lava are a pixel or two, there are the lights of houses along the shore, the sea has only the finest ripples, and air lies between.
//
// The mountain is a height over the ground (height), met by walking the ray (land). The ash is billows, hundreds of them
// (ash): the simulation says where each is, how large and how far it has rolled, and a place belongs to the one that stands out farthest there. Dust and steam are thinner stuff (puffs), without an
// edge. The rock that breaks is solid (engine\core\src\volcano.rs cuts it, u_table says how), and looks as the mountain does where it lay: rock() is asked for both.
// Everything that flies has its whole way worked out from its launch (flown: weight, the air's drag, the wind), and what the song did at that launch is read
// from a row of the simulation that keeps the last seventeen seconds: nothing in the air ever changes its way because the song goes on.
// The simulation: row 0 the memory (cell 0: how strong the eruption is, y how many drops there were, z the fountain, w the fire's light; cell 1: x the level with the
// kick, smooth, y and w the fire's light and the level over a second or two, z the ash's own clock; 2 to 9 how long each flood has been out, 10 the gully of the first, 11 when the first rock goes, 12 and 13
// where in the picture there is dust or steam, 14 how far the fire has gone down at the end, 15 when something last fell into the sea); row 1 the launches, a cell each thirtieth of a second; row 2
// the billows of ash; rows 3 to 36 the rivers; row 37 the sound wave, both channels, and 38 the pitches, for the light on the sea; row 39 the last snares; row 40 what fell into the sea; rows 41 to 67 the
// stones; 68 and 69 dust and steam; rows 70 to 185 a map of what is broken, 186 to 301 one of the cracks.

const float FOC = 1.75, HZ = -0.47, EYE = 0.17;                      // the lens, where the horizon stands in the picture, how high over the water we are
const vec3 AT = vec3(-2.10, 0.0, 12.0);                              // the mountain's middle
const vec2 OVAL = vec2(1.0, 1.42);                                   // it is longer along the coast than toward us
const float TOP = 6.20, RIM = 0.38, FOOT = 11.8;
const float RIVERS = 34.0, LONG = 9.0;                               // how many gullies round it; how far down their cells go
const float SLOTS = 512.0, TICKS = 30.0;                             // launches kept, and how many a second
const float PULL = 0.055;                                            // what a rock falls by (three times as fast as a real one that size of a mountain off: ten seconds, not thirty)
const float WAVE = 256.0, BANDS = 160.0;                              // rows 37 and 38: the sound wave as the light on the water has it, and how loud each pitch is
const vec3 WIND = vec3(-0.040, 0.0, 0.012);
const vec3 MOONWAY = vec3(0.84, 0.42, -0.34);                        // where the moonlight on the ground comes from

#define KICK (2.5 * u_kick)                                          // (meta "kick_light" 0.30 keeps the engine's own glow from going up and down over the whole picture; here a kick counts as in any look)
#define NIL min(int(u_res.x), 0)                                     // 0, but the card's compiler does not know it: it would write out every short loop as often as it runs, and take a minute
float sq(float x){ return x * x; }
float bell(float x){ return exp(-x * x); }
float FLIP;                                                          // -1: the mountain stands on the right
float CALM, SLOW_NOW;                                                // the fire's light, and the level, as they are over a second or two. All that lights much of the picture follows these: with every kick the sky and the corners
                                                                     // went light and dark, which looks like a vignette that opens and shuts (the owner: "it can be distracting"). A kick lights what is near the crater
float STANDS, FOUNT, HEAT, NOW, CLOCK, LOWS, HIGHS, KIND;            // the memory; how loud the basses and the highest notes are; which kind of eruption this one is
vec3 EYEAT;

float within(){ return u_time - u_dt * round(u_time / u_dt); }       // this sub-sample's moment in its frame, seconds
float dropAge(){ return u_drop_age + within(); }

// No two drops are alike. The first throws highest, the second widest, the third both and the most; then again from the first.
float kindOf(float drops){ return mod(max(floor(drops) - 1.0, 0.0), 3.0); }
float FIRST;                                                         // the gully of the first flood: the one that begins at the lowest place of the first break (cell 10 of row 0)
void wound(float since);
void wells(float bass);
vec3 standsAt(float w){                                              // the mountain stands at one side when the song begins; we go along the shore ever so slowly, and a little nearer
    float s = sat(w / max(u_dur, 1.0));
    return vec3(1.05 * cos(PI * s) + 0.05 * sin(0.041 * w + 2.0), EYE + 0.04 * sin(0.037 * w + 1.0), 0.85 * smoothstep(0.0, 1.0, s) - 0.30);
}
void setup(){
    FLIP = u_seed < 0.5 ? 1.0 : -1.0;
    vec4 m = texelFetch(u_sim, ivec2(0, 0), 0), k = texelFetch(u_sim, ivec2(1, 0), 0);
    STANDS = m.x; FOUNT = m.z; HEAT = m.w; NOW = k.x / (1.0 + 0.32 * k.x); CALM = k.y; SLOW_NOW = k.w; CLOCK = k.z + within() * (0.80 + 0.25 * m.x);
    wound(u_drops.y + within()); FIRST = texelFetch(u_sim, ivec2(10, 0), 0).x;
    LOWS = texelFetch(u_sim, ivec2(8, 38), 0).x; HIGHS = texelFetch(u_sim, ivec2(136, 38), 0).x; wells(LOWS); KIND = kindOf(m.y);
    EYEAT = standsAt(u_time);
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

// ---- what the drops break. Each main drop of the song takes a part of the summit away for good (a soft one only erupts), the last one the most, however many there are. It breaks
// along weak lines that were there from the beginning: up there the rock is in cells, and a cell goes when the damage has come up to its strength. First a piece of the lip toward us,
// then the shoulder beside it, at last what was left between them: a wide breach, open toward us, with lava in it. The high shoulder on the other side stays, so it stays a mountain.
// Places up there: x to the right as in P, y toward us, in the crater's round measure (u). The damage: 0 whole .. 3 the last drop's.
// How that rock is cut up is worked out once a render (engine\core\src\volcano.rs) and stands in u_table: the cells, a column each in its first three rows (where; how strong in each of the
// three breaks, 9: it never goes; how long after the break begins), then the plates that they go in, the blocks, the places along the cracks where fire comes out, the pieces, and a picture of the cracks.
const int CELLS = 130, ACROSS = 10, PIECES = 4608, FAULTS = 340, HALF = 116;
const int AT_PLATE = 3, AT_BLOCK = 5, AT_FAULT = 7, AT_PIECE = 9, AT_SIZE = 18, AT_CRACK = 27;
const vec2 PRESSED[3] = vec2[3](vec2(-0.02, 0.46), vec2(-0.62, 0.46), vec2(-0.42, 0.86));             // where the pressure is under each of them
vec4 told(int row, int k){ return texelFetch(u_table, ivec2(k & 511, row + (k >> 9)), 0); }
float WAS, IS, NEXT, SINCE, LEAST, AHEAD;                            // the damage before the last main drop, after it, after the next one; seconds since the last; what its first cell's time is; seconds to the next
float SWELL, SANK, HOLDS;                                            // how far the pressure has lifted the rock that goes next (0..1); what is left of that where the last one went; 1 in the last moment, when nothing gets out
float stageOf(float drops){ float n = u_drops.z; return drops < 0.5 ? 0.0 : n < 1.5 ? 3.0 : mix(n < 2.5 ? 1.4 : 1.0, 3.0, sat((drops - 1.0) / (n - 1.0))); }
void wound(float since){
    SINCE = since; AHEAD = u_drops.w - (since - u_drops.y);
    WAS = stageOf(u_drops.x - 1.0); IS = stageOf(u_drops.x); NEXT = stageOf(min(u_drops.x + 1.0, u_drops.z));
    vec4 l = texelFetch(u_sim, ivec2(11, 0), 0);
    LEAST = abs(l.z - IS) < 1e-3 ? l.x : l.y;
    SWELL = NEXT > IS ? 0.42 * smoothstep(6.5, 0.5, AHEAD) + 0.58 * smoothstep(0.50, 0.0, AHEAD) : 0.0;
    SANK = u_drops.x > 0.5 ? exp(-max(SINCE, 0.0) / 9.0) : 0.0;
    HOLDS = NEXT > IS ? smoothstep(0.30, 0.05, AHEAD) : 0.0;
}
// When cell g goes in break b, seconds after the last main drop: 1e3 not at that one, -1e3 it went before it. Where a drop makes more than one break they follow each other closely.
float whenOf(int g, int b){ float s = told(1, g)[b]; return s <= WAS ? -1e3 : s > IS ? 1e3 : told(2, g)[b] + 0.10 * float(b) - LEAST; }
// How far the pressure lifts the rock of a break before that goes.
float dome(vec2 u, int b){
    vec2 e = b == 0 ? (u - vec2(-0.02, 0.62)) / vec2(0.44, 0.70) : b == 1 ? (u - vec2(-0.78, 0.50)) / vec2(0.96, 1.15) : (u - vec2(-0.45, 1.05)) / vec2(1.80, 2.35);
    float k = 1.0 - dot(e, e);
    if(k <= 0.0) return 0.0;
    return (b == 0 ? 0.060 : b == 1 ? 0.080 : 0.105) * k * k * (b == 0 ? 1.0 : smoothstep(0.02, -0.30, u.x - 0.27 - 0.40 * (u.y - 0.10)) * smoothstep(0.0, 0.25, u.y + 0.34 - 0.30 * u.x));
}
int lastOf(float damage){ return int(ceil(damage - 1e-3)) - 1; }      // the last of the breaks that so much damage has made
// The ground that each break leaves: a floor that falls toward us and out of the mountain, so that what flows on it flows down the slope.
vec3 floors(vec2 u){
    return vec3(5.66 - 0.55 * (u.y - 0.15) + 1.2 * sq(max(abs(u.x + 0.02) - 0.15, 0.0)),
                5.46 - 0.66 * (u.y - 0.10) + 0.34 * (u.x + 0.50) + 0.5 * sq(max(-0.1 - u.y, 0.0)),
                4.96 - 0.55 * (u.y - 0.10) + 0.20 * (u.x + 0.25) + 0.75 * sq(max(u.x - 0.10, 0.0)) + 0.9 * sq(max(-0.15 - u.y, 0.0)));
}

// The lava that the breaks lay bare. POOL: where it wells up, in u, and how wide it is; LEVEL: how high it is lifted now. It is thick, so it lies in a swelling, and it runs out where the
// rim is broken: a stream for the first drop, one to the left for the second, two more for the last, each on its way down for good.
vec3 POOL; float LEVEL, HURT, MELT;                                  // (HURT: the damage, as the lava has followed it so far. MELT: how deep it lies over the rock at the place asked for last)
float vent(float damage){ return damage < 1.0 ? mix(TOP - 0.16, 5.72, damage) : damage < 2.0 ? mix(5.72, 5.50, damage - 1.0) : mix(5.50, 5.00, damage - 2.0); }          // how high the vent is, after so much damage
vec2 pool_(float d){ return d < 1.0 ? mix(vec2(0.0), vec2(-0.03, 0.22), d) : mix(vec2(-0.03, 0.22), vec2(-0.30, 0.56), smoothstep(1.0, 3.0, d)); }
// Where things leave the crater: its mouth, after so much damage. What flies keeps the mouth it came from (ORIGIN); ORG is the one of now, LOW how much lower it is than it was.
vec3 ORIGIN, ORG; float LOW;
vec3 mouth(float d){ vec2 p = pool_(d); return vec3(p.x, vent(d), -p.y / OVAL.y); }
float hurtAt(float ago){ return ago > SINCE ? WAS : mix(WAS, IS, smoothstep(0.0, 3.2, SINCE - ago)); }          // the damage that long ago (no farther back than the last main drop but one)
float BEATEN(){ return KICK * (0.35 + 0.65 * u_big); }
// Where the lava stands: it follows the damage in a few seconds, and the basses lift it.
void wells(float bass){
    float d = HURT = mix(WAS, IS, smoothstep(0.0, 3.2, SINCE));
    POOL = vec3(pool_(d), 0.24 + 0.175 * d + 0.25 * smoothstep(2.0, 3.0, d));
    LEVEL = 0.03 + 0.050 * bass;
    ORIGIN = ORG = mouth(d); LOW = TOP - 0.16 - ORG.y;
}
// The rivers that the breaks let out: each floods a gully. x: the damage it comes with, y: how far down it goes, z: how wide it is. Where many are side by side below the pool they are one
// sheet, and it parts into fingers farther down.
vec3 flood(float k){
    return k == 4.0 ? vec3(0.30, 5.2, 1.00) : k == 0.0 ? vec3(1.30, 4.6, 0.85) : k == 1.0 ? vec3(1.62, 2.4, 0.60) : k == 3.0 ? vec3(2.12, 5.4, 1.00) : k == 5.0 ? vec3(2.20, 3.1, 0.90) : k == 2.0 ? vec3(2.40, 3.5, 0.75)
         : k == 6.0 ? vec3(2.55, 1.9, 0.75) : k == 7.0 ? vec3(2.70, 3.8, 0.80) : vec3(9.0, 0.0, 0.0);
}
float WIDE, FRONT, WHICH;                                            // of the flood found last: how wide it is there, how far behind its front that is, its gully
// Of flood k at r from the crater's middle: x how wide it is, y how far to the side of its gully, z how far behind its front.
vec3 spill(float k, float r){
    if(k < 0.0 || k > 7.0) return vec3(0.0);
    float T = texelFetch(u_sim, ivec2(2 + int(k), 0), 0).x;
    if(T <= 0.0) return vec3(0.0);
    vec3 f = flood(k);
    float w = f.z * (0.034 + 0.050 * exp(-max(r - 0.45, 0.0) / 0.50) + 0.020 * (tnoise(vec3(r * 2.1, k * 3.7, 2.0)) - 0.35) + 0.010 * (tnoise(vec3(r * 7.0, k * 5.1, 4.0)) - 0.5)) * (0.50 + 0.62 * smoothstep(0.0, 6.0, T)), front = 0.42 + f.y * (1.0 - exp(-T / 15.0));
    w *= smoothstep(0.0, 0.25, r - (k < 0.5 || k == 6.0 ? 0.75 : k == 7.0 ? 1.10 : 0.05));            // (those at the sides come out lower down)
    return vec3(w * (smoothstep(front + 0.02, front - 0.35, r) * 0.7 + 0.3), 0.55 * (tnoise(vec3(r * 1.5, k * 2.3, 7.0)) - 0.5) * smoothstep(0.7, 1.6, r), front - r);
}
// How deep in a flood a place of gully i lies: 1 in its middle, 0 at its banks, less than 0 outside. x: where across the gully, r: how far from the crater's middle.
float flooded(float i, float x, float r){
    float best = -1.0;
    WIDE = 1.0; FRONT = 0.0; WHICH = i;
    float k0 = mod(i - FIRST + 4.0 + 1.5, RIVERS) - 1.5;             // (its number among the floods: the first is 4)
    if(k0 > 8.5) return best;
    for(int n = -1; n <= 1 + NIL; n++){
        vec3 f = textureLod(u_sim1, vec2(max(r - RIM, 0.0) / LONG, (3.5 + mod(i + float(n), RIVERS)) * u_sim_size.w), 0.0).yzw;
        if(f.x < 1e-4) continue;
        float in_ = min(1.0 - abs((x - float(n) + f.y) * TAU * r / RIVERS) / f.x, f.z / (0.6 * f.x));
        if(in_ > best){ best = in_; WIDE = f.x; FRONT = f.z; WHICH = i + float(n); }
    }
    return best;
}
// What the breaks have taken is kept as a map (rows 70 to 185 of the simulation, in two halves side by side): the ground is asked for a hundred times a pixel. Of a place, field 0: x the height
// of the broken floor, times y: 1 where the rock is gone; z how far the nearest weak line is, w how strong the rock is. Field 1: x, y the same before the last main drop, z how much the edge
// of what still stands has crumbled.
const vec2 LOW_U = vec2(-2.5, -1.4), SIZE_U = vec2(4.0, 5.1), CELLS_U = vec2(256.0, 231.0);
bool BEFORE = false;                                                 // (true: ask for the ground as it was before the last main drop)
vec4 mapped(vec2 g, out vec4 b){
    g = clamp(g * CELLS_U, vec2(0.5), CELLS_U - 0.5);
    if(g.y > 115.5) g += vec2(256.0, -115.0);
    g = (g + vec2(0.0, 70.0)) * u_sim_size.zw;
    b = textureLod(u_sim1, g, 0.0);
    return textureLod(u_sim, g, 0.0);
}
float ASK = -1e3, RILL, FINE, CUT, EDGE, WEAK, RUNS;                                        // how high the one who asks stands; how deep in a gully the place lies; how rough it is there; how much rock is gone there;
                                                                     // how far the nearest weak line is; how strong the cell is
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
    vec2 u = vec2(P.x, -OVAL.y * P.y), g = (u - LOW_U) / SIZE_U;
    if(SWELL > 1e-3) h += SWELL * dome(u, lastOf(NEXT));              // the flank swells before it bursts
    if(SANK > 1e-3) h += SANK * dome(u, lastOf(IS));
    CUT = 0.0; EDGE = 9.0; WEAK = 9.0; MELT = 0.0; RUNS = -1.0;
    if(IS > 0.0 && r < 6.5) RUNS = flooded(i, x, r);
    if(NEXT > 0.0 && all(greaterThan(g, vec2(0.0))) && all(lessThan(g, vec2(1.0)))){
        vec4 m1, m = mapped(g, m1);
        EDGE = m.z; WEAK = m.w;
        if(BEFORE) m = m1; else if(m.y < 0.5) h -= m1.z / (1.0 - m.y);     // (shared out over what stands: else a blade as thin as a hair is left along every edge)
        if(m.y > 0.5){ float low = m.x / m.y; CUT = max(h - low, 0.0); h = min(h, low); }
        if(RUNS > -1.0) RUNS = min(RUNS, (vent(HURT) + 0.02 - h) / 0.05);        // (no lava runs from higher than it stands)
        if(IS > 0.0){
            vec2 v = u + 0.05 * vec2(v_.a - 0.5, v_.r - 0.42);
            float p = length((v - POOL.xy) / vec2(1.0, 1.15)) / POOL.z + 0.30 * (v_.g - 0.45) + 0.16 * (w.a - 0.5);
            if(p < 1.5 && (m.y > 0.5 || h < vent(HURT) + 0.25)){
                vec3 bed = floors(v);
                float lies = HURT < 2.0 ? mix(bed.x, bed.y, sat(HURT - 1.0)) : mix(bed.y, bed.z, HURT - 2.0), lava = lies + LEVEL + 0.17 * (1.0 - p * p) - 2.6 * sq(max(p - 0.90, 0.0));       // it bulges where it wells up, and hangs down over the floor
                MELT = max(lava - h, 0.0);
                h = max(h, lava);
            }
        }
    }
    if(RUNS > 0.0) h += 0.42 * WIDE * (1.0 - sq(1.0 - RUNS));          // (it stands over its banks)
    float shore = P.y + AT.z - coast(P.x + AT.x);                    // and the sea begins
    float foot = shore * (0.24 + 0.75 * smoothstep(0.3, 3.2, shore)) + 0.030 * smoothstep(0.0, 0.12, shore) - 0.012, k = 0.45 * smoothstep(0.5, 2.6, shore);
    if(shore < 7.0 && k > 0.0){                                      // the land rises from the shore in low hills, and they run into the slope without an edge
        foot += k * (0.95 * (w.g - 0.44) + 0.55 * (v_.g - 0.45) + 0.50 * (0.45 - g2 * g2) + 0.30 * (FINE - 0.5));
        float x_ = max(k - abs(h - foot), 0.0) / k;
        return min(h, foot) - 0.25 * k * x_ * x_;
    }
    return min(h, foot);
}

float town(float X){ return 0.26 + 0.70 * bell((X - 2.9) / 0.85) + 0.60 * bell((X + 3.7) / 0.55); }                          // how many houses there are at a place of the shore
vec3 lamplight(float h){ return mix(vec3(1.0, 0.62, 0.28), vec3(1.0, 0.86, 0.66), h); }

float pitchAt(float X){ return held(vec2((0.5 + (BANDS - 1.0) * sat((X * FLIP + 5.2) / 10.4)) * u_sim_size.z, 38.5 * u_sim_size.w)).x; }          // how loud the pitch of a place on the shore is: bass on the left, the highest on the right
vec2 waveOn(float s){ return held(vec2((0.5 + (WAVE - 1.0) * sat(s)) * u_sim_size.z, 37.5 * u_sim_size.w)).xz; }
float loudAt(float ago){ float x = max(u_time - ago, 0.0) * TICKS, i = floor(x); return mix(texelFetch(u_sim1, ivec2(int(mod(i, SLOTS)), 1), 0).y, texelFetch(u_sim1, ivec2(int(mod(i + 1.0, SLOTS)), 1), 0).y, x - i); }

// ---- the rivers. Each has a row in the simulation: x its heat there, y how much lava lies there, z how loud its pitch is now.
// Those we see (17 to 33) are the keys of a piano: low on the left of the picture, high on the right.
float pitchOf(float i){ float x = i > 16.5 ? (i - 16.5) / 17.0 : fract(i * 0.618 + 0.13); return mix(0.11, 0.66, u_seed < 0.5 ? x : 1.0 - x); }
float widthOf(float i){ float h = hash11(i + 60.0 + 31.0 * u_seed); return 0.70 + 1.5 * h * h * h; }
float opens(float i){ float h = hash11(i + 80.0 + 31.0 * u_seed); return h < 0.45 ? 0.0 : 0.10 + 1.5 * sq((h - 0.45) / 0.55); }       // where it comes out: at the lip, or lower on the slope
float reachOf(float i){ float h = hash11(i + 40.0 + 31.0 * u_seed); return (i > 16.5 ? 2.4 : 0.9) + 6.5 * h * sqrt(h); }
float pace(float down){ return 0.055 * exp(-down / 4.6); }                                                                   // how fast it creeps, a second
float since(float down){ return 83.6 * exp(down / 4.6); }                                                                   // how long it has been on the way, but for a constant
vec4 river(float i, float down){ return held(vec2(sat(down / LONG), (3.5 + i) * u_sim_size.w)); }
float note(float i, float down){ return held1(vec2(sat(down / LONG), (3.5 + i) * u_sim_size.w)).x; }
// What the song did at a moment of the last seventeen seconds, in row 1: x, y, z the strength of the fountain for low, middle and high clots, w how much of a drop it was, and twice its
// kind; and energy, level, how big.
ivec2 slot(float at){ return ivec2(int(mod(floor(at * TICKS + 0.5), SLOTS)), 1); }
// The ash is billows. One leaves the crater each quarter of a second by the ash's own clock, climbs ever slower, takes air in and grows, rolls outward as it goes. As the column
// widens fewer are needed: some stop growing, the larger ones round them grow past them and take them in. Under the sky they climb no more; the wind carries them off, and with
// the minutes they swell, grow soft and thin and are gone. The simulation keeps where each is and how large (row 2: a cell a billow, xyz from the crater's lip and w its
// radius; field 1: how strong the eruption was when it left, how far it has rolled, to which side of the column it lies, how thick it is by now).
const float BORN = 0.25, LIFT = 3.3, SLOW = 6.4, ROOF = 4.35, OLD = 72.0;
float climbed(float t){ return LIFT * log(1.0 + max(t, 0.0) / SLOW); }                                                       // how high ash is that long after it left
float ageAt(float y){ return SLOW * (exp(max(y, 0.0) / LIFT) - 1.0); }                                                       // and the other way round
float wide(float y){ float k = max(y, 0.0); return 0.21 + 0.42 * k + 0.060 * k * k; }                                        // how wide the column of an eruption is
float blown(float t){ return -(0.030 * t + 0.0024 * t * t) / (1.0 + 0.012 * t); }                                            // how far the wind has carried it by then
vec3 spine(float y, float weak){ float k = max(y, 0.0); return vec3(blown(ageAt(min(k, ROOF))) * (1.0 + 1.6 * weak), y, 0.34 + 1.05 * (1.0 - exp(-k / 1.1)) * (1.0 - 0.3 * weak)); }     // the column's middle: it stands behind the fountain and bends with the wind
vec3 spine(float y){ return spine(y, 0.0); }
float merges(float y, float t){ return min(log2(0.30 * wide(y) * (SLOW + t) / (LIFT * BORN)), 3.4 + smoothstep(18.0, 34.0, t)); }                 // of 2^this billows one is needed at that height
float soft_(float t){ return 1.0 / (1.0 + sq(t / 30.0)); }                                                                  // how sharp its edge is still
float load(float y){ return texelFetch(u_sim1, ivec2(int(mod(floor((CLOCK - ageAt(y)) / BORN), SLOTS)), 2), 0).x - 2.0 * floor(0.5 * texelFetch(u_sim1, ivec2(int(mod(floor((CLOCK - ageAt(y)) / BORN), SLOTS)), 2), 0).x); }                  // how strong the eruption was that sent up the ash at that height

// ---- the rocks. Every piece is a solid whose faces are its neighbours' own (engine\core\src\volcano.rs), so all of them together are exactly what is missing, and closed until they part. A
// place in the rock that break b takes out of cell g is u and s, how far it is from the new ground up to the old one: home() says where that is.
//   1  The pressure throws the first plates open, on the drop's own frame: whole leaves of the mountain, its skin on them, turn over their outer edge.
//   2  A few tenths of a second later they part into blocks, which fly. The wall round them has lost its hold, leans over and comes down after them.
//   3  A block breaks up on its way, or where it strikes; some are great stones, and lose only chips. All bounce, roll and lie, or go into the lava or the sea.
// Rows of the simulation, nine each: ROCKS (where; what it does: 1 with its plate, 2 with its block, 3 by itself, a half more: it lies; 4 its block sinks in the sea, 4.5 it does, 5 gone. How fast; when its plate
// went), LIES (how it lies, a quaternion; how it turns; how hot it was), BLOWS (where and when it last struck hard; how hard, 0 rock 1 water 2 lava, when it last touched the ground, its size
// against what the table says). PUFFS the soft smoke, two rows; SPLASH in row 40; then the map of the ground and that of the cracks.
const int ROCKS = 41, LIES = 50, BLOWS = 59, PUFFS = 68, MAP = 70, CRACKS = 186, SPLASH = 40;
const int BURST = 150, RAISED = 168, STEAM = 12, MIST = 24;                      // puffs out of the breaking rock, those raised by what strikes and rolls, those over the sea where something fell in
const float HEAVY = 0.085, QUICK = 1.10, BLOWN = 7.0;                             // what a rock falls by; and all that was thrown goes a tenth faster than that along the same way
const int FAR_ONES = 13;                                             // so many stones fly as far as the sea; the table's first row says from its place 256 which piece is the heart of each
float whole(vec2 P){ float a = IS, b = NEXT, c = SWELL, d = SANK; IS = NEXT = SWELL = SANK = 0.0; float h = height(P, 0.0); IS = a; NEXT = b; SWELL = c; SANK = d; return h; }          // the mountain as it was in the beginning
int domeAt(float strong){ for(int d = 1; d < 9 + NIL; d++){ float k = stageOf(float(d)); if(strong <= k + 1e-3 || float(d) >= u_drops.z) return lastOf(k); } return 2; }                // (which swelling a cell has gone in)
vec3 home(vec2 u, float s, int g, int b){
    vec2 P = vec2(u.x, -u.y / OVAL.y);
    vec3 strong = told(1, g).xyz, f = floors(u);
    float top = whole(P) + dome(u, domeAt(strong[b]));
    for(int k = 0; k < b + NIL; k++) if(strong[k] < 8.0) top = min(top, f[k]);
    return vec3(P.x, mix(min(f[b], top), top, s), P.y);           // (where the old ground was lower than the new one there is nothing to take)
}
// What was crushed goes on crumbling as it flies, some of it nearly to dust; the heart of a great stone does not. size: the piece's in the table, t: how long ago the plate parted.
float worn(vec4 size, int kind, float t){ return kind > 0 && size.z < 0.5 ? 1.0 : mix(1.0, (0.15 + 0.80 * size.w * size.w * sqrt(size.w)) * (kind > 1 ? 0.55 : 1.0), smoothstep(0.0, 1.1, t)); }
vec3 turned(vec4 q, vec3 v){ return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
vec4 turns(vec4 q, vec3 w, float dt){ vec3 d = 0.5 * dt * w; return normalize(q + vec4(d * q.w + cross(d, q.xyz), -dot(d, q.xyz))); }
// How plate p has moved t seconds after it went: all of it has turned (q) over its hinge and gone by `to`; w and v, how fast. A leaf is thrown open by what is under it, ever faster while that
// has a hold on it; a part of the wall leans over by its own weight and slides.
void lifted(int p, int b, float t, out vec4 q, out vec3 hinge, out vec3 to, out vec3 w, out vec3 v){
    vec4 a = told(AT_PLATE, p), k = told(AT_PLATE + 1, p);
    vec3 way = vec3(a.z, 0.0, -a.w), axis = vec3(-a.w, 0.0, -a.z);
    hinge = vec3(a.x, floors(vec2(a.x, a.y * OVAL.y))[b], -a.y);
    t = max(t, 0.0);
    float ease = k.x > 0.0 ? 0.045 : 0.012, e = exp(-t / ease), run = t - ease * (1.0 - e);
    bool leaf = k.y < 0.5;
    float turn = leaf ? k.z * (run + 1.6 * run * run) : 0.5 * k.z * t * t, far_ = leaf ? k.w * (run + 2.2 * run * run) : 0.5 * k.w * t * t;
    vec3 dir = leaf ? normalize(vec3(0.60 * way.x, 1.0, 0.60 * way.z)) : 0.85 * way - vec3(0.0, 0.52, 0.0);
    q = vec4(axis * sin(0.5 * turn), cos(0.5 * turn));
    to = dir * far_;
    w = axis * (leaf ? k.z * (1.0 - e) * (1.0 + 3.2 * run) : k.z * t);
    v = dir * (leaf ? k.w * (1.0 - e) * (1.0 + 4.4 * run) : k.w * t);
}
// Where number n of the stones goes that fly as far as the sea, and how long that takes it (by its own clock): into the open water before us, wherever we shall be by then.
vec3 goal(int n, float leaves, out float lasts){
    vec3 h = hash33(vec3(n, 131, floor(97.0 * u_seed)));
    lasts = 11.5 + 3.5 * h.x;
    float far_ = mix(2.3, 3.8, h.y), side = mix(-0.60, 0.72, fract(h.z + 0.618 * float(n)));
    vec3 eye = standsAt(leaves + lasts / QUICK);
    return vec3(eye.x + side / FOC * far_ - AT.x, 0.0, eye.z + far_ - AT.z);
}
vec3 VENT(){ return AT + vec3(0.0, TOP, 0.0); }
vec3 air(vec3 c, vec3 P, vec3 d, float t){                           // the air between: blue, thickest low down, burning near the crater
    float thin = 1.0 - exp(-0.040 * t * (0.30 + 1.0 * exp(-P.y / 0.9)));
    vec3 v = VENT() - P;
    return mix(c, night() * 0.0155 + moonlight() * 0.004 + molten(0.32) * CALM * 0.030 * exp(-length(v) / 2.4), thin);
}

vec3 spark_(){ return mix(vec3(0.72, 0.80, 1.0), night() / max(luma(night()), 0.05) * 0.75, 0.22); }
vec3 FLASH;                                                          // how the sky and the ground are lit by lightning now: xy where from, from the crater's lip, z how much

// ------------------------------------------------------------------------------------------------ what the ground looks like
// The skin of lava: plates that have cooled, with tears between them. x: how far it is to the next tear, y: the plate's own number.
vec2 plates(vec2 q, float salt){
    vec2 c0 = floor(q), at = vec2(0.0), who = c0;
    float d1 = 9.0, d2 = 9.0;
    for(int k = 0; k < 9 + NIL; k++){
        vec2 c = c0 + vec2(k % 3 - 1, k / 3 - 1), e = c + 0.5 + 0.80 * (hash22(c + salt) - 0.5) - q;
        float d = dot(e, e);
        if(d < d1){ d2 = d1; d1 = d; who = c; } else d2 = min(d2, d);
    }
    return vec2(0.5 * (sqrt(d2) - sqrt(d1)), hash21(who + salt));
}
// The lava in the open crater, at v (the place in the crater's round measure). Dark plates drift outward from where it wells up, larger and colder the farther they are, and the glow is in the
// tears between them. The basses lift it and tear the skin; a kick sends a ring through it; gas comes up in bubbles that burst; the melody lights the tears. In a quiet song it skins over.
vec3 magma(vec2 v, float facing){
    vec2 e = v - POOL.xy;
    float r = length(e), t = u_time, bass = LOWS, hit = BEATEN(), up = bell(length(e - vec2(0.05, -0.10)) / (0.42 * POOL.z)), stir = sat(0.25 + 0.55 * u_level + 0.35 * STANDS);
    vec4 warp = textureLod(u_billow, vec3(v * 0.9, 0.016 * t), 0.0), fine = textureLod(u_billow, vec3(v * 4.1, 0.3 + 0.03 * t), 0.0);
    float tear = 0.0, cold = 0.0, all = 0.0;
    for(int k = 0; k < 2 + NIL; k++){                                // two pictures of the skin, each carried along, let go and taken up anew
        float c = t / 7.0 + 0.5 * float(k), n = floor(c), f = c - n, w = 1.0 - abs(2.0 * f - 1.0);
        vec2 q = v - (e / max(r, 0.06) * 0.045 + vec2(0.0, 0.030)) * (f - 0.5) * 7.0 + 0.24 * (warp.ra - 0.45) + 0.055 * (fine.gb - 0.45);
        vec2 a = plates(q * vec2(6.2, 4.4), 3.0 + n + 17.0 * float(k)), b = plates(q * vec2(17.0, 12.0), 9.0 + n + 17.0 * float(k));
        float open_ = 0.6 + 1.5 * smoothstep(0.30, 0.65, warp.b) , wide_ = (0.036 + 0.045 * bass + 0.050 * hit) * open_ + 0.16 * up * stir;      // (some tears stand wide open, others have all but healed)
        tear += w * max(smoothstep(wide_ + 0.045, 0.20 * wide_, a.x) * min(open_, 1.3), (0.22 + 0.45 * open_ * stir) * smoothstep(0.45 * wide_ + 0.05, 0.0, b.x));
        cold += w * (a.y - 0.5); all += w;
    }
    tear /= all; cold /= all;
    float ring = 0.0, tune = held(vec2((20.5 + 90.0 * fract(0.7 * v.x + 0.31 * warp.r)) * u_sim_size.z, 38.5 * u_sim_size.w)).x;
    for(int k = 0; k < 3; k++){ vec4 b = u_beats[k]; float a = b.x + within(); if(a < 1.6) ring += b.y * bell((r - 0.42 * a) / 0.050) * exp(-a / 0.5); }
    vec2 g = v * vec2(11.0, 8.0), c = floor(g);                      // bubbles: here and there one comes up, stands for a moment, and bursts
    float own = 0.6 * t + 7.0 * hash21(c), a = fract(own);
    vec3 h = hash33(vec3(c, floor(own)));
    float blow = h.z < 0.10 + 0.34 * bass * stir ? bell(length(fract(g) - 0.3 - 0.4 * h.xy) / (0.09 + 0.20 * a)) * exp(-3.2 * a) : 0.0;
    float heat = 0.10 + 0.06 * cold + 0.09 * (fine.g - 0.45) + (0.47 + 0.07 * stir + 0.29 * tune) * tear + (0.08 + 0.26 * stir + 0.20 * bass) * up * (0.55 + 0.9 * (fine.g - 0.1)) + 0.24 * ring + 0.55 * blow + 0.06 * NOW * stir;
    heat = clamp(heat, 0.03, 1.0);
    return molten(heat) * (0.016 + 2.3 * heat * heat) * (0.80 + 0.35 * NOW);
}
vec4 cracked(vec2 u){ vec2 g = clamp((u - LOW_U) / SIZE_U * CELLS_U, vec2(0.5), CELLS_U - 0.5); if(g.y > 115.5) g += vec2(256.0, -115.0); return textureLod(u_sim, (g + vec2(0.0, float(CRACKS))) * u_sim_size.zw, 0.0); }          // the map of the cracks
bool MOVED = false;                                                  // true: this skin is on a plate or a stone. NOWAT: where that is now; TURNED: how it is turned; GONE_: how long ago it went
vec3 NOWAT;
vec4 TURNED;
float GONE_;
vec3 rock(vec3 P, vec3 rd, float t, float px){
    vec2 q = P.xz - AT.xz, e_ = q * OVAL;
    float r = length(e_), s = max(0.0042, 0.75 * px * t), i, x = gully(e_, r, i), H[7], h, rill, fine, cut_, edge, weak, melt, spill, broad, front, whose, wall = 0.0;
    ASK = -1e3;
    for(int k = 0; k < (wall > 0.0 ? 7 : 3) + NIL; k++){             // the height here, beside here, and for a wall farther to all sides
        H[k] = height(q + (k == 0 ? vec2(0.0) : k == 1 ? vec2(s, 0.0) : k == 2 ? vec2(0.0, s) : k == 3 ? vec2(0.07, 0.0) : k == 4 ? vec2(-0.07, 0.0) : k == 5 ? vec2(0.0, 0.07) : vec2(0.0, -0.07)), k < 3 ? 1.0 : 0.0);
        if(k == 0){
            h = H[0]; rill = RILL; fine = FINE; cut_ = CUT; edge = EDGE; weak = WEAK; melt = MELT; spill = RUNS; broad = WIDE; front = FRONT; whose = WHICH;
            wall = IS > 0.0 && r < 3.4 ? smoothstep(0.015, 0.07, h - P.y) : 0.0;        // broken rock stands upright in places: there the ray has met a wall, below the ground above it
        }
    }
    vec3 n = normalize(vec3(h - H[1], s, h - H[2])), moon = normalize(MOONWAY);
    vec2 v = vec2(q.x, -OVAL.y * q.y);
    if(MOVED){ vec4 m1; edge = mapped((v - LOW_U) / SIZE_U, m1).z; weak = 1.0; }
    float drop_ = h - P.y;
    if(melt > 0.0015){
        vec3 m = magma(v, -dot(n, rd));
        if(drop_ > 0.03){                                            // it goes over a step in the rock: a fall, torn into strands
            float way = q.x + 0.55 * q.y, w = tnoise(vec3(P.y * 2.6, way * 5.0, 1.0)) - 0.5;
            vec4 a = textureLod(u_billow, vec3((way + 0.05 * w) * 3.1, 0.55 * P.y + 0.21 * u_time, 0.3), 0.0), b = textureLod(u_billow, vec3((way + 0.03 * w) * 9.0, 1.5 * P.y + 0.50 * u_time, 0.7), 0.0);
            float torn = 0.6 * a.g + 0.4 * b.g + 0.10 * smoothstep(0.03, 0.5, drop_), hot = sat(0.62 * smoothstep(0.62, 0.30, torn) + 0.10);
            m = mix(m, molten(hot) * (0.016 + 2.3 * hot * hot) * (0.80 + 0.35 * NOW), smoothstep(0.03, 0.07, drop_));
        }
        return air(m, P, rd, t);
    }
    float fresh = max(wall, smoothstep(0.01, 0.10, cut_));
    vec4 grain = vec4(0.5);
    if(fresh > 0.0){
        grain = textureLod(u_billow, vec3(P.x - AT.x, P.y, P.z) * 1.9, 0.0);
        vec4 finer = textureLod(u_billow, vec3(P.x - AT.x, 1.7 * P.y, P.z) * 6.3 + 0.3, 0.0);
        if(wall > 0.0){
            vec2 g = vec2(H[3] - H[4], H[5] - H[6]);
            n = normalize(mix(n, normalize(vec3(-g.x, 0.14, -g.y) + 1e-4), wall));
        }
        n = normalize(n + fresh * (1.15 * (grain.gba - vec3(0.46, 0.42, 0.5)) + 0.70 * (finer.gba - vec3(0.46, 0.42, 0.5))));
        fine = mix(fine, 0.6 * grain.g + 0.4 * finer.g, fresh);
        rill *= 1.0 - fresh;
        h = mix(h, P.y, wall);
    }
    float lit = 1.0;                                                 // the shadow of one ridge on the next
    for(int k = 1; k <= 7 + NIL; k++){
        float e = 0.075 * float(k) * (1.0 + 0.45 * float(k));
        vec3 a = vec3(q.x, h + 0.035, q.y) + moon * e;
        lit = min(lit, 0.55 + (a.y - height(a.xz, 0.0)) / (0.03 + 0.15 * e));
    }
    lit = smoothstep(0.0, 1.0, lit);
    float hollow = (1.0 - 0.60 * rill) * (0.38 + 0.62 * smoothstep(0.80, 0.30, fine)), inland = P.z - coast(P.x);
    vec3 here = P;                                                   // (from here on light falls on it: where it is now)
    if(MOVED){ here = NOWAT; n = turned(TURNED, n); }

    // the river in its gully
    float down = max(r - RIM, 0.0), wide = (0.0105 + 0.0058 * min(r, 5.0)) * widthOf(i), foot = 0.8 * px * t, phase = 0.115 * (since(down) - u_time);
    vec4 m = river(i, down);
    float ran = min(note(i, down), 1.0) * m.y;                       // the light of the last notes, on its way down
    wide *= 1.0 + 0.55 * ran + 0.25 * m.z * exp(-down / 3.6);          // (it swells where it is alight)
    vec4 still = textureLod(u_billow, vec3(x * r * 0.9, down * 0.31, 0.19 * i), 0.0);
    float d = abs(x + 0.13 * (still.a - 0.5)) * TAU * r / RIVERS + 0.6 * wide * (still.g - 0.5), from = max(opens(i), IS > 0.0 ? round_at(vent(HURT) - 0.05 - 0.45 * hash11(i + 21.0)) - RIM : 0.0), lies = smoothstep(0.08, 0.55, m.y) * smoothstep(from - 0.01, from + 0.05, down);
    float isle = smoothstep(0.50, 0.64, still.r) * smoothstep(0.018, 0.032, wide) * smoothstep(0.5, 1.5, down);
    float runs = smoothstep(wide + foot, max(0.70 * wide - foot, 0.0), d) * min(1.0, (wide + 0.4 * foot) / foot) * lies * (1.0 - 0.96 * isle), near = lies * exp(-max(d - wide, 0.0) / (0.022 + 0.013 * r));
    runs *= 1.0 - smoothstep(0.0, 0.03, cut_ + wall); near *= 1.0 - smoothstep(0.0, 0.03, cut_ + wall);          // (where the ground is gone so is its river)
    if(spill > -1.0){                                                // a flood in its gully: as the others, only broader and hotter, and hottest at its front and where it comes out
        float over = smoothstep(-0.5 * foot / broad, 0.5 * foot / broad + 0.10, spill);
        if(over > 0.0){ runs = mix(runs, 1.0, over); wide = broad; d = (1.0 - spill) * broad; }
        near = max(near, exp(-max(-spill, 0.0) * broad / 0.035));
    }
    float heat = max(m.x, 0.20 * m.y) * (0.20 + 0.16 * NOW + 0.20 * STANDS) * (0.70 + 0.55 * hash11(i + 7.0)) + 0.70 * m.z * m.y * exp(-down / 3.6) + 1.70 * ran;              // the river glows with its pitch, and the light of each note runs down it
    if(spill > 0.0) heat = (0.26 + 0.26 * NOW) * exp(-0.10 * down) + 0.52 * exp(-max(r - 0.5, 0.0) / 0.9) + 0.30 * exp(-front / 0.16) + 0.55 * m.z + 1.3 * ran * exp(-0.2 * down);
    if(spill > 0.0) heat = max(heat, 0.12 + 0.34 * exp(-0.16 * down));         // (when the song is quiet it still creeps, dull and slow)

    // black rock and ash; snow high up where it is level enough and nothing burns; woods low down
    vec4 g = textureLod(u_billow, vec3(q.x, h, q.y) * 0.37, 0.0);
    float level_ = n.y + 0.16 * (0.5 - fine), snow = smoothstep(0.62, 0.86, level_ + 0.34 * rill - 0.30 * (g.a - 0.35)) * smoothstep(1.7, 3.4, h + 1.6 * (g.r - 0.5)) * smoothstep(0.9, 2.0, r + 0.6 * (g.g - 0.5)) * smoothstep(0.30, 0.02, near * (0.4 + m.x)) * (1.0 - fresh);
    float woods = smoothstep(1.05, 0.55, h + 0.7 * (g.r - 0.5)) * smoothstep(0.02, 0.10, inland);
    vec3 alb = vec3(0.020 + 0.040 * g.a) * mix(vec3(1.0), night(), 0.18);
    alb = mix(alb, vec3(0.011) * (0.6 + 0.8 * textureLod(u_billow, vec3(q * 7.0, h * 6.0), 0.0).a), 0.85 * woods);
    alb = mix(alb, vec3(0.25) * (0.60 + 0.32 * smoothstep(0.75, 0.30, fine)), 0.92 * snow);
    alb = mix(alb, vec3(0.016 + 0.030 * grain.a) * (0.72 + 0.56 * smoothstep(0.35, 0.65, tnoise(vec3(P.y * 17.0 + 3.0 * grain.r, 2.0, 5.0)))) * mix(vec3(1.0), night(), 0.25), fresh);          // fresh rock: dark, in layers
    vec3 col = alb * moonlight() * (3.0 * lit * pow(sat(dot(n, moon)), 1.35) * (0.30 + 0.70 * hollow) * mix(1.0, 0.55, snow) + mix(0.030, 0.060, snow) * hollow);
    col += alb * night() * 0.10 * (0.45 + 0.55 * n.y) * hollow;
    // the fire over the crater lights the upper slopes, the burning ash all of them, and lightning everything for a moment
    vec3 fire = vec3(AT.x, 0.26 + 1.1 * FOUNT, AT.z) + ORG - here;
    float df = dot(fire, fire);
    col += alb * molten(0.74) * HEAT * NOW * (0.4 + 0.6 * FOUNT) * 13.0 * sat(0.10 + dot(n, fire / sqrt(df))) / (0.30 + 1.0 * df) * (0.30 + 0.70 * hollow);
    col += alb * molten(0.68) * HEAT * STANDS * 0.60 * (0.4 + 0.6 * n.y) * exp(-(TOP - h) / 2.3) * hollow;
    vec3 flash = FLASH;
    if(flash.z > 0.01){ vec3 to = VENT() + vec3(flash.xy, -0.6) - here; float a = dot(to, to); col += (alb + 0.004) * spark_() * flash.z * 16.0 * sat(0.15 + dot(n, to / sqrt(a))) / (1.2 + a) * hollow; }
    col += molten(0.36) * near * heat * (0.10 + 9.0 * alb.r) * (0.35 + 0.65 * hollow) * 0.34 * (1.0 - runs);

    if(MOVED) heat *= 0.25 + 0.75 * exp(-GONE_ / 0.45);
    if(runs > 0.001){                                                // the lava: white and yellow near the lip, red below, a crust on it that is torn as it creeps
        if(spill > 0.0) phase = 1.9 * down - 0.16 * u_time;
        vec4 c1 = textureLod(u_billow, vec3(x * r * 1.6 + 0.05 * sin(5.0 * down), phase, 0.17 * i), 0.0), c2 = textureLod(u_billow, vec3(x * r * 4.3, 2.7 * phase, 0.17 * i + 0.4), 0.0);
        float torn = 0.62 * c1.g + 0.38 * c2.g, seam = smoothstep(0.62, 0.34, torn), core = smoothstep(0.95 * wide, 0.10 * wide, d), open_ = smoothstep(0.24, 0.85, heat);
        float glow_ = mix(seam * (0.40 + 0.60 * core), 0.55 + 0.45 * seam, open_ * (0.40 + 0.60 * core)), hot = sat(0.13 + 0.36 * heat + 0.24 * core * open_ + 0.10 * seam) * (0.60 + 0.40 * glow_);          // white only where it is hottest: its edges are deep in colour
        col = mix(col, molten(hot) * (0.12 + 2.6 * hot * hot) * glow_ * (0.70 + 0.60 * heat), runs);
    }
    bool waits = MOVED || (IS > WAS && SINCE < 30.0 && weak > WAS && weak <= IS);             // (it has lost its hold, and has not come down yet)
    if(waits || (NEXT > IS && weak > IS && weak <= NEXT && AHEAD < 15.0 && AHEAD > 0.0)){       // the rock that goes at the next main drop: light in its cracks, a glint here and there at first, then more and more of them, and wider. In the last moment all of it gathers in the first one
        vec4 lines = cracked(v);
        float held2 = waits ? exp(-(MOVED ? GONE_ : SINCE) / 0.11) : HOLDS;          // (and out of that one it bursts: the others flare up after it)
        float x = waits ? 0.0 : (weak - IS) / (NEXT - IS), close2 = waits ? 1.0 : pow(1.0 - AHEAD / 15.0, 1.15), hard = waits ? 1.0 : smoothstep(2.4, 0.30, AHEAD), on = 0.62 + 0.60 * close2 - 0.62 * x;
        vec4 k1 = textureLod(u_billow, vec3(P.x - AT.x, 1.3 * P.y, P.z) * 1.05 + 0.2, 0.0), k2 = textureLod(u_billow, vec3(P.x - AT.x, 1.3 * P.y, P.z) * 5.3 + 0.6, 0.0), k3 = textureLod(u_billow, vec3(P.x - AT.x, 1.3 * P.y, P.z) * 2.1 + 0.4, 0.0);
        float rag = 0.016 * (k2.a - 0.42) + 0.010 * (k2.g - 0.45), here = smoothstep(0.0, 0.34, on - 1.15 * k1.a + 0.12 + 0.25 * hard);          // (it does not run whole: each stretch opens at its own time)
        if(here > 0.0){
            float tune = held(vec2((8.5 + 110.0 * fract(9.0 * weak)) * u_sim_size.z, 38.5 * u_sim_size.w)).x, vein = smoothstep(0.30, 0.72, k3.a), some = 0.35 + 1.5 * k2.r;
            vec3 far3 = max(vec3(edge, lines.xy) - 0.0060 + rag, 0.0), wide3 = vec3(0.0006 + 0.0034 * here * close2 * vein, 0.0008 + (0.0050 * vein + 0.0030 * hard) * here * close2, 0.0012 + 0.0070 * here * close2 + 0.0105 * hard + 0.0120 * held2) * some;          // any crack, one between two plates, the first
            vec3 lit3 = vec3((0.40 + 0.75 * vein) * (1.0 - 0.80 * held2), (0.55 + 0.65 * vein + 0.30 * hard) * (1.0 - 0.55 * held2), 0.75 + 0.45 * hard + 0.55 * held2) * here * (0.30 + 0.30 * close2 + 0.75 * tune + 0.40 * BEATEN() + 0.30 * NOW * close2) * (waits ? 1.1 * (MOVED ? (0.06 * exp(-GONE_ / 5.0) + 0.94 * exp(-GONE_ / 0.17)) * exp(-max(SINCE - GONE_, 0.0) / 4.0) : exp(-SINCE / 4.0)) : 1.0);
            for(int k_ = 0; k_ < 3 + NIL; k_++){
                float line2 = smoothstep(wide3[k_] + 0.6 * foot, 0.25 * wide3[k_], far3[k_]) * min(1.0, 0.45 + 1.3 * wide3[k_] / (foot + 1e-4)), b = lit3[k_];
                col += molten(min(0.24 + 0.46 * b, 0.84)) * b * (0.95 * line2 + 0.060 * exp(-far3[k_] / 0.022) + 0.016 * close2 * exp(-far3[k_] / 0.10));
            }
        }
    }
    if(IS < 0.01 && !MOVED) col += molten(0.80) * HEAT * NOW * 1.7 * smoothstep(RIM, 0.30 * RIM, r);                                                // inside the crater
    if(IS > 0.0 && r < 5.0){                                         // the open lava lights the broken rock round it, from below; and where the rock tore not long ago it glows itself
        vec3 to = vec3(AT.x + POOL.x, vent(HURT) - 0.05, AT.z - POOL.y / OVAL.y) - P;
        float a = dot(to, to);
        col += (alb + 0.010) * molten(0.62) * (0.7 + 0.8 * NOW + 0.5 * LOWS) * 1.9 * min(HURT, 1.6) * sat(0.10 + dot(n, to / sqrt(a))) / (0.12 + 3.0 * a) * (0.30 + 0.70 * hollow) * (0.55 + 0.9 * smoothstep(0.60, 0.30, fine));
        float seam = smoothstep(0.62, 0.30, grain.g) * smoothstep(0.55, 0.25, grain.b);
        col += molten(0.50) * fresh * seam * (0.30 * exp(-SINCE / 16.0) + 0.12 * exp(-max(P.y - vent(HURT), 0.0) / 0.16));
    }
    col = air(col, here, rd, t);
    if(MOVED) return col;
    return col + moonlight() * 0.020 * bell((inland - 0.012 - 0.010 * sin(0.7 * u_time + 7.0 * P.x)) / 0.012);           // and the surf
}


#ifdef WF_SIM
// The sound wave at u (0..1, 43 ms from end to end), one channel, without its hiss.
float swing(float u, vec2 ear_){
    float at = u * 1024.0 - 0.5, i = floor(at), s = 0.0;
    for(float k = -9.0; k <= 10.0; k++){
        float d = (at - i - k) * PI / 10.5;
        s += dot(texelFetch(u_wave, ivec2(clamp(i + k, 0.0, 1023.0), 0), 0).rg, ear_) * (0.5 + 0.5 * cos(d)) * step(abs(d), PI);
    }
    return s / 10.5;
}
// The map of the ground: what is broken.
void breaking(ivec2 c, inout vec4 a, inout vec4 b){
    if(u_tick > 0.5 && (IS <= WAS || SINCE > 31.0) && a.z > 0.0) return;        // (nothing changes)
    vec4 crack = texelFetch(u_table, ivec2(c.x, AT_CRACK + c.y - MAP), 0);          // whose place this is, how far the nearest crack is, where in the straight plan it lies
    int own = int(floor(crack.x + 0.5));
    vec2 u0 = LOW_U + (vec2(c.x & 255, c.y - MAP + (c.x > 255 ? HALF - 1 : 0)) + 0.5) / CELLS_U * SIZE_U, P = vec2(u0.x, -u0.y / OVAL.y), q = P * OVAL, u = crack.zw;
    float r = length(q), i, x = gully(q, r, i), bed_ = smoothstep(-0.9, 0.30, IS > 0.0 ? flooded(i, x, r) : -1.0);
    vec4 w = textureLod(u_billow, vec3(P * 0.21, 0.06 * r + 1.3 * u_seed), 0.0), v_ = textureLod(u_billow, vec3(P.yx * 0.74, 0.09 * r + 0.4), 0.0);
    vec2 at = own < 0 ? u : told(0, own).xy;
    vec3 s = own < 0 ? vec3(9.0) : told(1, own).xyz, f = floors(u0), z = hash33(vec3(own, 5.0, 1.0));
    float weak = 9.0, side = 9.0, low = 9.0, was = 9.0, open_ = 0.0, went = -2e3, then = 0.0;
    for(int k = 0; k < 3; k++){ float t = own < 0 ? 1e3 : whenOf(own, k); if(SINCE >= t){ low = min(low, f[k]); went = max(went, t); } else weak = min(weak, s[k]); if(s[k] <= WAS) was = min(was, f[k]); }
    if(IS > 0.0 && own >= 0) for(int k = 0; k < 9 + NIL; k++){       // how far it is to where the rock still stands, or no longer does
        int n = own + (k % 3 - 1) + ACROSS * (k / 3 - 1), across = own % ACROSS + k % 3 - 1;
        if(k == 4 || n < 0 || n >= CELLS || across < 0 || across >= ACROSS) continue;
        float t = -2e3;
        for(int j = 0; j < 3; j++){ float e = whenOf(n, j); if(SINCE >= e) t = max(t, e); }
        if((t > -1.9e3) == (low < 8.0)) continue;
        vec2 to = told(0, n).xy;
        float d = dot(0.5 * (to + at) - u, normalize(to - at));
        if(d < side){ side = d; then = max(t, went); open_ = dot(normalize(to - at), normalize(u + vec2(0.0, 0.25))); }          // (and whether that is down the slope from here)
    }
    // broken rock: each cell leaves a face of its own, tilted, and rough at every size; rubble at the foot of what stands, and that has crumbled at its edge
    vec4 g = textureLod(u_billow, vec3(P.x, 0.9 * P.y, 0.3) * 0.9, 0.0), e = textureLod(u_billow, vec3(P.y, P.x, 0.7) * 3.1, 0.0);
    float worn = smoothstep(0.25, 4.5, SINCE - then), torn = side < 0.4 ? max(0.5 + 0.9 * (v_.g - 0.45) + 0.6 * (w.b - 0.40), 0.0) : 0.0, rough = (0.20 * (z.x - 0.5) + dot(u - at, z.yz - 0.5) * 0.70 + 0.17 * (g.g - 0.45) + 0.055 * (e.g - 0.45) + 0.022 * (e.b - 0.45)) * (1.0 - 0.92 * bed_)
        + (0.74 * (0.28 + torn) * exp(-pow(max(side, 0.0) / 0.17, 1.4)) + 0.13 * floor(3.0 * torn * exp(-max(side, 0.0) / 0.13))) * (1.0 - bed_) * smoothstep(0.55, -0.15, open_) * worn;
    a = vec4(low < 8.0 ? low + rough : 0.0, low < 8.0 ? 1.0 : 0.0, crack.y, weak);
    b = vec4(was < 8.0 ? was + rough : 0.0, was < 8.0 ? 1.0 : 0.0, low < 8.0 ? 0.0 : (0.05 + 0.15 * torn) * exp(-max(side, 0.0) / 0.08) * worn, 0.0);
}
// The map of the cracks: x how far the nearest is between two plates of the break to come (or of the last one, while its rock flies), y how far the first crack is, z when after the break begins
// this place goes.
void cracking(ivec2 c, inout vec4 a, inout vec4 b){
    ivec2 at = ivec2(c.x, AT_CRACK + c.y - CRACKS);
    int own = int(floor(texelFetch(u_table, at, 0).x + 0.5));
    bool next = NEXT > IS && (IS <= WAS || SINCE > 9.0 || AHEAD < 7.0);
    vec3 s = own < 0 ? vec3(9.0) : told(1, own).xyz, plate = texelFetch(u_table, at + ivec2(0, HALF), 0).xyz, first = texelFetch(u_table, at + ivec2(0, 2 * HALF), 0).xyz;
    float from = next ? IS : WAS, to = next ? NEXT : IS;
    a = vec4(0.5, 0.5, 9.0, 0.0); b = vec4(0.0);
    for(int k = 0; k < 3; k++) if(s[k] > from && s[k] <= to){ a.x = min(a.x, plate[k]); a.y = min(a.y, first[k]); a.z = min(a.z, told(2, own)[k] + 0.10 * float(k)); }
}
// The rocks.
void rocks(ivec2 c, float dt, inout vec4 a, inout vec4 b){
    int part = (c.y - ROCKS) / 9, row = (c.y - ROCKS) % 9, g = c.x + 512 * row;
    a = b = vec4(0.0);
    vec4 me = told(AT_PIECE, g);
    if(me.w < -0.5) return;
    ivec2 at0 = ivec2(c.x, ROCKS + row), nine = ivec2(0, 9);
    int k = int(me.w + 0.5);
    vec4 B = told(AT_BLOCK, k), how = told(AT_BLOCK + 1, k), size = told(AT_SIZE, g), A = cell(at0), A1 = cell1(at0), T = cell(at0 + nine), B1 = cell1(at0 + nine), S = cell(at0 + 2 * nine), S1 = cell1(at0 + 2 * nine);
    int whose = int(how.w + 0.5), br = whose / CELLS, own = whose - br * CELLS, kind = int(how.y + 0.5), p = int(B.w + 0.5);
    vec3 P = A.xyz, V = A1.xyz, W = B1.xyz, m = hash33(vec3(k, 112, 1)), h = hash33(vec3(g, 111, 1));          // (m: the block's own chances, h: the piece's)
    float state = A.w, leaf = 1.0 - told(AT_PLATE + 1, p).y;
    bool far_ = kind > 1 && size.z < 0.5;                            // the heart of a stone that goes as far as the sea
    if(state < 0.5){
        float when = whenOf(own, br);
        if(SINCE < when || when < -9e2) return;
        vec3 lo = home(B.xy, 0.0, own, br), hi = home(B.xy, 1.0, own, br);
        state = hi.y - lo.y < 0.035 ? 5.0 : 1.0;                     // (there is next to no rock)
        P = mix(lo, hi, B.z); V = W = vec3(0.0); T = vec4(0.0, 0.0, 0.0, 1.0);
        A1.w = u_time - (SINCE - when);
        B1.w = 0.34 + 0.66 * exp(-length((B.xy - PRESSED[br]) / vec2(1.0, OVAL.y)) / 0.55);
        S = vec4(0.0, 0.0, 0.0, -99.0); S1 = vec4(0.0, 0.0, -99.0, pow(clamp((hi.y - lo.y) / size.y, 0.1, 3.0), 0.3333));
    }
    float age = u_time - A1.w, t2 = max(age - how.x, 0.0), leaves = A1.w + how.x;
    if(state > 0.5 && state < 1.5 && age >= how.x){                  // the plate parts: from now on the block goes by itself, away from where the pressure is
        vec4 q; vec3 hinge, to, w, v, from = vec3(PRESSED[br].x, floors(PRESSED[br])[br] - 0.40, -PRESSED[br].y / OVAL.y);
        lifted(p, br, age, q, hinge, to, w, v);
        vec3 r = turned(q, home(B.xy, B.z, own, br) - hinge);
        P = hinge + to + r; T = q; W = w * 0.30 + (leaf > 0.5 ? 1.9 : 1.1) * (m.zxy - 0.5); V = v + cross(w, r);
        vec3 away = P - from;
        float gap = length(away);
        if(leaf > 0.5) V = 0.10 * V * min(1.0, 0.6 / max(length(V), 1e-3)) + normalize(away * vec3(1.0, 1.25, 1.0) + 0.40 * gap * (m - 0.5)) * (0.02 + 0.105 * gap) * (0.26 + 0.45 * m.y + 1.35 * m.x * m.x * m.x * m.x);
        else V = V * min(1.0, 0.16 / max(length(V), 1e-3)) + 0.05 * away / gap + 0.04 * (m - 0.5);
        state = 2.0;
    }
    if(state > 1.5 && state < 4.9){
        bool wet = state > 3.9, piece = state > 2.9 && (!wet || state > 4.2), lies = fract(state) > 0.2 && !wet;
        float rho = max(S1.w * (piece ? size.x * worn(size, kind, t2) : 0.82 * how.z), 0.004), dq = QUICK * dt, H[3], melt = 0.0, lasts;
        vec3 there = goal(kind - 2, leaves, lasts);
        if(!lies){
            if(kind > 1 && t2 < 0.5 && (!piece || far_)){            // what is under it still pushes: it gets the way that ends in the sea
                float left_ = lasts - QUICK * t2;
                V = mix(V, (there - P) / left_ + vec3(0.0, 0.5 * HEAVY * left_, 0.0), t2 + dt >= 0.5 ? 1.0 : 1.0 - exp(-9.0 * dt));
            }
            V.y -= HEAVY * dq;
            P += V * dq * (1.0 + BLOWN * leaf * exp(-t2 / 0.16));    // (the gas is faster than the rock, and carries it for a moment)
            T = turns(T, W, dq);
        }
        for(int j = 0; j < 3 + NIL; j++){ H[j] = height(P.xz + (j == 1 ? vec2(0.03, 0.0) : j == 2 ? vec2(0.0, 0.03) : vec2(0.0)), 0.0); if(j == 0) melt = MELT; }
        float gap = P.y - rho - H[0], into = 0.0;
        if(wet){                                                     // under water
            V = mix(vec3(0.0, -0.11, 0.0), V, exp(-5.0 * dt)); W *= exp(-2.0 * dt);
            if(P.y < -1.7 * rho) state = 5.0;
        } else if(lies){ if(gap > 0.03) state -= 0.5; else if(gap > -mix(1.1, 0.38, smoothstep(0.6, 1.8, H[0])) * rho) P.y -= 0.10 * rho * dt; }          // (the ground it lay on is gone; else it settles in the rubble)
        else if(H[0] < -0.02 && P.y < 0.35 * rho){                   // into the sea
            S = vec4(P.x, rho, P.z, u_time); S1.x = length(V) * rho / 0.07; S1.y = 1.0;
            state = piece ? 4.5 : 4.0;
        } else if(gap < 0.0){
            if(melt > 0.012){                                        // into the lava: it goes under
                if(S1.y != 2.0){ S = vec4(P, u_time); S1.x = length(V) * rho / 0.07; S1.y = 2.0; }
                V = mix(vec3(0.0, -0.045, 0.0), V, exp(-6.0 * dt)); W *= exp(-3.0 * dt);
                if(P.y + 1.8 * rho < H[0]) state = 5.0;
            } else {
                vec3 N = normalize(vec3(H[0] - H[1], 0.03, H[0] - H[2]));
                P += N * min(-gap * N.y, 0.45 * dt);
                into = dot(V, N);
                S1.z = u_time;
                if(into < 0.0){
                    vec3 along = V - into * N;
                    float fast = length(along), back = into < -0.05 ? 0.14 + 0.24 * h.z : 0.0, heavy = smoothstep(0.03, 0.11, rho),
                          rubs = (piece ? mix(0.55 + 0.95 * h.x * h.x, 0.50 + 0.80 * h.x * h.x, heavy) : 0.42 + 0.50 * m.z * m.z) + 1.8 * smoothstep(2.5, 1.3, H[0]);       // (none comes as far as the houses)
                    if(into < -0.09){ S = vec4(P - N * rho, u_time); S1.x = -into * rho / 0.012; S1.y = 0.0; }
                    V = along * max(1.0 - rubs * (1.0 + back) * -into / max(fast, 1e-4), 0.0) - back * into * N;
                    W = mix(cross(N, V) / rho, W, exp(-14.0 * dt));
                    if(piece && fast > 0.06 && mod(u_tick + float(g % 26), 26.0) < 1.0 && hash21(vec2(g, floor((u_tick + float(g % 26)) / 26.0))) < 0.24) V += N * 0.36 * fast;        // (none of them is round)
                    if(t2 > 1.0 && dot(V, V) < 9e-4){ state += 0.5; V = W = vec3(0.0); }
                }
            }
        }
        // the block breaks up: crushed rock soon, a great stone where it first strikes hard. From now on each piece goes by itself
        if(state > 1.9 && state < 2.1 && (into < -0.17 || (t2 > 0.7 && into < 0.0) || (kind == 0 && t2 > (leaf > 0.5 ? 0.03 + 0.75 * m.y * m.y : 0.15 + 0.9 * m.y)) || (kind == 1 && t2 > 0.25 + 0.8 * m.y) || (kind > 1 && t2 > 0.65 + 0.8 * m.y))){
            vec3 o = turned(T, home(me.xy, me.z, own, br) - home(B.xy, B.z, own, br));
            P += o; V += cross(W, o);
            float left_ = lasts - QUICK * t2;
            if(far_) V = (there - P) / left_ + vec3(0.0, 0.5 * HEAVY * left_, 0.0);
            else if(kind == 0 || size.z > 0.5){ if(kind > 1) V *= 0.18 + 0.30 * h.x; V += 0.05 * o / (length(o) + 0.03) + 0.06 * (h - 0.5); W += 3.4 * (h.zxy - 0.5); }
            state = 3.0;
        }
    }
    a = part == 0 ? vec4(P, state) : part == 1 ? T : S;
    b = part == 0 ? vec4(V, A1.w) : part == 1 ? vec4(W, B1.w) : S1;
}
// What fell into the sea: a cell each for the last ones. Where (x, z), when and how hard; how hot it was, how large, and which way it went. A great stone has the cell of its number, and it for
// itself: none of them may go in without a splash. The others take the cells in turn while nothing happens there.
void landed(int n, bool great, inout vec4 a, inout vec4 b){
    ivec2 at = ivec2(n & 511, BLOWS + (n >> 9));
    vec4 S = cell(at), S1 = cell1(at);
    if(S1.y != 1.0 || S.w <= a.z || u_time - S.w > 0.1 || (!great && u_time - a.z < 7.0)) return;
    vec4 V = cell1(at - ivec2(0, 18)), W = cell1(at - ivec2(0, 9));
    a = vec4(S.xz, S.w, clamp(S1.x, great ? 0.6 : 0.25, 1.8)); b = vec4(W.w * exp(-(S.w - V.w) / 9.0), S.y, V.xz);
}
void splashes(ivec2 c, inout vec4 a, inout vec4 b){
    if(c.x >= STEAM){ a = b = vec4(0.0); return; }
    if(u_tick < 0.5){ a = vec4(0.0, 0.0, -99.0, 0.0); b = vec4(0.0); }
    for(int n = c.x; n < PIECES + NIL; n += STEAM) landed(n, false, a, b);
    for(int n = c.x; n < FAR_ONES + NIL; n += STEAM){ int g = int(floor(told(0, 256 + n).x + 0.5)); if(g >= 0) landed(g, true, a, b); }
}
// The soft smoke, a cell each in two rows. The first: where, how large; how fast, since when. The second: how thick, which it is, how much it glows from within, 0 ash 1 dust 2 steam; which way
// it rolls and how far it has, what it will grow to.
void puffed(ivec2 c, float dt, inout vec4 a, inout vec4 b){
    if(c.x >= BURST + RAISED + MIST){ a = b = vec4(0.0); return; }
    vec4 A = cell(ivec2(c.x, PUFFS)), B = cell1(ivec2(c.x, PUFFS)), K = cell(ivec2(c.x, PUFFS + 1)), L = cell1(ivec2(c.x, PUFFS + 1));
    int i = c.x;
    if(i < BURST){                                                   // out of the breaking rock, in fingers: quick at first, and the air stops it
        A = B = K = L = vec4(0.0);
        if(IS > WAS && SINCE < 9.0){
            int finger = i / 5, n = int(u_drops.x);
            vec3 h = hash33(vec3(finger, 121, n)), g = hash33(vec3(i, 122, n)), o = hash33(vec3(i, 123, n));
            int b0 = int(floor(WAS + 1e-3)), br = b0 + finger % max(lastOf(IS) - b0 + 1, 1);
            vec4 f = vec4(0.0, 0.0, 99.0, 0.0);                      // (the crack it comes out of: of a few that chance offers the one that opens first)
            for(int j = 0; j < 4 + NIL; j++){ vec4 e = told(AT_FAULT, br * FAULTS + int(float(FAULTS) * fract(h.x + 0.2718 * float(j) + 0.008 * g.x))); float s = mod(e.w, 10.0); if(s > WAS && s <= IS && e.z < f.z) f = e; }
            float t = SINCE - (f.z + 0.10 * float(br) - LEAST) - 0.02 - 0.55 * h.y * h.y - 0.015 * float(i % 5);
            if(t > 0.0 && t < 8.0){
                vec2 u = f.xy;
                vec3 at = vec3(u.x, 0.0, -u.y / OVAL.y), from = vec3(PRESSED[br].x, floors(PRESSED[br])[br] - 0.45, -PRESSED[br].y / OVAL.y);
                at.y = max(whole(at.xz) + dome(u, lastOf(IS)), floors(u)[br]) - 0.10;
                vec3 dir = normalize(normalize(at - from) + 0.55 * (h.zxy - 0.5) + 0.12 * (g - 0.5));
                float k = 4.6, reach = (0.60 + 1.25 * h.z) * (0.20 + 0.80 * float(i % 5) / 4.0) * (0.66 + 0.27 * float(br)), e = exp(-k * t), up = 0.055;
                A = vec4(at + dir * reach * (1.0 - e) + vec3(0.0, up * t, 0.0) + WIND * 0.8 * t * smoothstep(0.5, 4.0, t), 0.060 + (0.26 + 0.26 * g.z) * (1.0 - exp(-t / 0.60)) + 0.030 * t);
                B = vec4(dir * reach * k * e + vec3(0.0, up, 0.0), u_time - t);
                K = vec4(smoothstep(0.0, 0.05, t) * (0.80 + 0.60 * o.x) * exp(-sq(t / (3.0 + 1.6 * o.y))), float(i) + 0.13 * float(n), exp(-t / 0.50), 0.0);
                L = vec4(atan(dir.x, dir.z), 1.7 * (1.0 - exp(-t / 1.2)) + 0.12 * t, 0.0, 0.0);
            }
        }
    } else if(i < BURST + RAISED){                                   // dust, where a stone strikes or ploughs down the slope: it goes on the way the stone went, runs down the gullies, swells, thins and is gone
        float t = u_time - B.w, lasts = L.w;
        if(u_tick < 0.5){ A = K = L = vec4(0.0); B = vec4(0.0, 0.0, 0.0, -99.0); t = 99.0; lasts = 1.0; }
        if(t > 0.93 * lasts || t < 0.0){                             // it is free: does one of its stones raise some now?
            float best = 0.0;
            for(int n = i - BURST; n < PIECES + NIL; n += RAISED){
                ivec2 at = ivec2(n & 511, BLOWS + (n >> 9));
                vec4 S = cell(at), S1 = cell1(at);
                if(S1.z < u_time - 0.02 || S1.y > 0.5) continue;
                vec4 R = cell(at - ivec2(0, 18)), V = cell1(at - ivec2(0, 18));
                float hits = u_time - S.w < 0.02 ? 0.35 + S1.x : 0.0, rolls = smoothstep(0.10, 0.45, length(V.xyz)) * 0.6 * step(0.985, hash21(vec2(n, u_tick))), rho = S1.w * (R.w < 2.9 ? 0.82 * told(AT_BLOCK + 1, int(told(AT_PIECE, n).w + 0.5)).z : told(AT_SIZE, n).x), much = max(hits, rolls) * rho / 0.05;
                if(R.w < 1.9 || R.w > 3.4 || much < max(best, 0.17)) continue;
                best = much;
                vec3 h = hash33(vec3(n, 124, u_tick));
                float big = min(much, 2.2);
                A = vec4(R.xyz - vec3(0.0, 0.5 * rho, 0.0), 0.7 * rho + 0.012);
                B = vec4(0.45 * V.xyz * vec3(1.0, 0.3, 1.0) + vec3(0.0, 0.035 + 0.03 * h.x, 0.0), u_time);
                K = vec4(0.0, float(n) + 97.0 * h.y, 0.0, 1.0);
                L = vec4(atan(V.x, V.z), 0.0, 0.055 + 0.075 * h.z + 0.095 * sqrt(big), 2.6 + 2.6 * h.y + 1.2 * big);
                t = 0.0; lasts = L.w;
            }
        }
        if(t < lasts && A.w > 0.0){
            float H0 = height(A.xz, 0.0);
            vec2 down = vec2(H0 - height(A.xz + vec2(0.05, 0.0), 0.0), H0 - height(A.xz + vec2(0.0, 0.05), 0.0)) / 0.05;
            vec3 want = vec3(0.26 * down / (1.0 + 0.6 * length(down)), 0.0).xzy * smoothstep(1.0, 0.45, t / lasts) + WIND * 0.7 * smoothstep(0.3, 1.0, t / lasts) + vec3(0.0, 0.030 * smoothstep(0.2, 0.8, t / lasts), 0.0);
            B.xyz += (want - B.xyz) * (1.0 - exp(-1.9 * dt));
            A.xyz += B.xyz * dt;
            A.y = max(A.y, H0 + 0.28 * A.w);
            A.w += dt * ((L.z - A.w) * 0.9 + 0.022);
            K.x = smoothstep(0.0, 0.10, t) * (0.80 + 0.55 * fract(7.3 * K.y)) * exp(-2.9 * t / lasts - sq(1.1 * t / lasts)) * smoothstep(1.0, 0.75, t / lasts);
            L.y += dt * (0.9 * length(B.xyz) / max(A.w, 0.03) + 0.05);
        } else K.x = A.w = 0.0;
    } else {                                                         // over the sea: the spray that hangs in the air, and steam, the more the hotter it was
        int n = i - BURST - RAISED;
        bool low = n >= STEAM;                                       // (a tall one out of the middle, and one that lies wide on the water)
        vec4 s = cell(ivec2(n % STEAM, SPLASH)), s1 = cell1(ivec2(n % STEAM, SPLASH));
        float t = u_time - s.z, big = sqrt(s.w) * (0.7 + 6.0 * s1.y);
        A = B = K = L = vec4(0.0);
        if(t > 0.0 && t < 11.0){
            vec3 h = hash33(vec3(i, floor(7.0 * s.z), 125));
            A = low ? vec4(s.x, big * 0.030 + 0.004 * t, s.y, big * (0.050 + 0.150 * (1.0 - exp(-t / 1.0)) + 0.014 * t))
                    : vec4(s.x, big * (0.020 + 0.120 * (1.0 - exp(-t / 0.55))) + 0.006 * t, s.y, big * (0.030 + 0.085 * (1.0 - exp(-t / 0.9)) + 0.012 * t));
            A.xyz += (WIND * 0.6 + vec3(0.010 * (h.x - 0.5), 0.0, 0.0)) * t * smoothstep(0.0, 5.0, t);
            B = vec4(0.0, 0.0, 0.0, s.z);
            K = vec4(smoothstep(0.0, 0.22, t) * (low ? 1.3 : 1.7) * (0.70 + 0.5 * s1.x) * (0.22 + 0.78 * exp(-t / 1.5)) * exp(-sq(t / (4.0 + 4.0 * s1.x))), float(i) + 31.0 * h.y, 0.0, 2.0);
            L = vec4(TAU * h.z, 0.25 * t, 0.0, 0.0);
        }
    }
    bool first = c.y == PUFFS;
    a = first ? A : K; b = first ? B : L;
}
void tick(ivec2 c, out vec4 a, out vec4 b){
    a = cell(c); b = cell1(c);
    wound(u_drops.y + u_late); wells(cell(ivec2(8, 38)).x); FIRST = cell(ivec2(10, 0)).x;
    float dt = u_tick_dt, age = u_drop_age + u_late, calm = 1.0 - smoothstep(0.0, 0.5, u_build), bursts = IS > WAS ? smoothstep(0.0, 0.28, SINCE) : 1.0, over = 1.0 - 0.74 * cell(ivec2(14, 0)).x;          // (bursts: at a main drop the fire is in the cracks first, then in the crater)
    if(c.y == 0){
        b = vec4(0.0);
        if(c.x == 0){
            vec4 m = u_tick < 0.5 ? vec4(0.0, 0.0, 0.2, 0.3) : a;
            float low = specSoft(0.075, 0.0, 2.2), press = sq(u_build) * (0.70 + 0.30 * sin(u_time * (9.0 + 22.0 * u_build)));    // while a drop builds the crater is a boiler
            float jet = (0.06 + 0.42 * sq(u_level) + 0.10 * u_energy + 0.26 * low * low) * calm + 0.86 * u_drop * (0.25 + 0.75 * bursts) * (0.70 + 0.30 * exp(-max(age, 0.0) / 6.0) + 0.30 * sq(u_level));
            float heat = 0.20 + 0.24 * calm + 0.50 * sq(u_level) * calm + 0.26 * KICK * (0.3 + 0.7 * u_big) + 0.62 * u_drop + 0.55 * press;
            if(u_drop > 0.5 && fract(m.y) < 0.25) m.y = floor(m.y) + 1.5; else if(u_drop < 0.1) m.y = floor(m.y);          // y counts the drops (a half: we are in one)
            m.x += dt * (u_drop - m.x) * (u_drop > m.x ? 1.5 : 0.45);
            jet *= (1.0 - HOLDS) * over; heat *= (1.0 - 0.60 * HOLDS) * (0.35 + 0.65 * over);
            m.z += dt * (jet - m.z) * (jet > m.z ? 9.0 : mix(1.4, 11.0, HOLDS));
            m.w += dt * (heat - m.w) * (heat > m.w ? mix(6.0, 16.0, bursts) : mix(1.6, 7.0, HOLDS));
            a = m;
        } else if(c.x == 1){
            float now = 0.14 + 1.70 * u_level * u_level + 0.20 * u_level + 0.45 * sq(u_build), beat = KICK * (0.42 + 0.58 * u_big);
            a.x += dt * (now + 1.80 * beat - a.x) * (now + 1.80 * beat > a.x ? 36.0 : 8.5);
            if(u_tick < 0.5) a.z = 90.0;
            float loud = a.x / (1.0 + 0.32 * a.x), quick = u_drop > 0.5 && age >= 0.0 && age < 0.7 ? 9.0 : 0.75;                                 // (but a drop is there at once)
            a.y += dt * quick * (cell(ivec2(0, 0)).w * loud - a.y); a.w += dt * quick * (loud - a.w);
            a.z += dt * (0.80 + 0.25 * cell(ivec2(0, 0)).x + 1.3 * u_drop * step(0.0, u_drop_age) * exp(-max(age, 0.0) / 1.5));     // the ash's own clock: it is driven up at the drop
        } else if(c.x < 10){                                         // the floods: how long each has been out
            float at = flood(float(c.x - 2)).x;
            a = vec4(u_tick > 0.5 && (WAS >= at || (IS >= at && SINCE > 0.7 + 0.5 * hash11(float(c.x)))) ? a.x + dt : 0.0, 0.0, 0.0, 0.0);
        } else if(c.x == 10){
            vec2 low = vec2(0.0, 0.5);
            for(int n = 0; n < CELLS + NIL; n++){ vec2 u = told(0, n).xy; if(told(1, n).x < 2.0 && u.y > low.y) low = u; }
            float i, x = gully(vec2(low.x, -low.y), length(low), i);
            a = vec4(i, x, low);
        } else if(c.x == 11){                                        // when the first cell goes of all that the last main drop took, and of those the next one will: so that a break begins on the very frame of its drop
            vec2 least = vec2(99.0);
            for(int n = 0; n < CELLS + NIL; n++){
                vec3 s = told(1, n).xyz, t = told(2, n).xyz + vec3(0.0, 0.10, 0.20);
                for(int j = 0; j < 3; j++){ if(s[j] > WAS && s[j] <= IS) least.x = min(least.x, t[j]); if(s[j] > IS && s[j] <= NEXT) least.y = min(least.y, t[j]); }
            }
            a = vec4(least, IS, 0.0);
        } else if(c.x == 12 || c.x == 13){                           // where in the picture there is soft smoke (12: about the mountain, 13: over the sea), as x / z and y / z from where we stand
            a = vec4(9.0, 9.0, -9.0, -9.0); EYEAT = standsAt(u_time);
            for(int n = c.x == 12 ? 0 : BURST + RAISED; n < (c.x == 12 ? BURST + RAISED : BURST + RAISED + MIST) + NIL; n++){
                vec4 at = cell(ivec2(n, PUFFS));
                if(at.w <= 0.0 || cell(ivec2(n, PUFFS + 1)).x < 0.004) continue;
                vec3 e = at.xyz + vec3(AT.x, 0.0, AT.z) - EYEAT;
                if(e.z < 0.6) continue;
                float wide = at.w * (c.x == 12 ? 2.5 : 1.15) + 0.02;     // (they are drawn out the way they go)
                a = vec4(min(a.xy, (e.xy - wide) / (e.z - min(wide, 0.5))), max(a.zw, (e.xy + wide) / (e.z - min(wide, 0.5))));
            }
        } else if(c.x == 14){                                        // the last main drop's own part is over and the song has grown quiet, or it ends: the fire goes down, and there is time to look at what is left
            float quiet = 1.0 - smoothstep(0.22, 0.55, u_energy), last = u_drops.z > 0.5 && u_drops.x > u_drops.z - 0.5 && u_drop < 0.55 && SINCE > 5.0 ? 1.0 : 0.0, want = max(last * quiet, smoothstep(13.0, 9.0, u_dur - u_time));
            a = vec4(a.x + dt * (want - a.x) * (want > a.x ? 0.9 : 0.5), 0.0, 0.0, 0.0);
        } else if(c.x == 15){                                        // when something last fell into the sea
            a = vec4(-99.0, 0.0, 0.0, 0.0);
            for(int n = 0; n < STEAM + NIL; n++) a.x = max(a.x, cell(ivec2(n, SPLASH)).z);
        } else a = vec4(0.0);
        return;
    }
    if(c.y == 1){                                                    // the launches: written once, and then only read
        if(c != slot(u_time)) return;
        vec3 l = vec3(specSoft(0.10, 0.0, 2.4), specSoft(0.33, 0.0, 2.4), specSoft(0.60, 0.0, 2.4));
        a = vec4((0.16 + 0.95 * l * l) * (0.40 + 0.60 * u_energy) * calm * (1.0 - HOLDS) * over, min(u_drop * bursts * (1.0 + 0.35 * exp(-max(age, 0.0) / 5.0)), 1.9) + 2.0 * kindOf(cell(ivec2(0, 0)).y));
        b = vec4(u_energy, u_level, u_big, over);
        return;
    }
    if(c.y == 2){                                                    // the billows
        vec4 m = cell(ivec2(0, 0)), k = cell(ivec2(1, 0));
        float N = floor(k.z / BORN), n = N - mod(N - float(c.x), SLOTS), t = k.z - n * BORN, e = mod(b.x, 2.0), hurt = floor(0.5 * b.x) / 8.0;
        if(u_tick < 0.5) e = 0.15;
        if(n == N) e = max(0.11 + 0.08 * u_energy * calm, max(m.x * (0.86 + 0.14 * u_level) * (IS > WAS ? smoothstep(0.2, 1.7, SINCE) : 1.0), u_drop * smoothstep(IS > WAS ? 0.3 : 0.0, IS > WAS ? 1.5 : 0.01, age) * (1.0 + 0.36 * exp(-max(age, 0.0) / 1.2))));
        if(n == N) hurt = floor(8.0 * HURT + 0.5) / 8.0;
        vec3 h = hash33(vec3(n, 61.0, 7.0));
        int j = int(n), rank = 0;
        while(rank < 6 && (j & 1) == 0){ j >>= 1; rank++; }
        float stops = rank == 0 ? 1.36 : rank == 1 ? 2.96 : rank == 2 ? 5.45 : rank == 3 ? 21.0 : 1e3, grows = t < stops ? t : stops + 0.5 * (1.0 - exp(-(t - stops) / 0.5));
        float y = climbed(t), y0 = climbed(grows), roof = ROOF + 1.1 * (h.x - 0.5), over = 0.45 * log(1.0 + exp(clamp((y - roof) / 0.45, -20.0, 20.0)));   // under the sky it climbs no more, and goes outward
        float strong = smoothstep(0.24, 0.80, e), size = mix(0.40, 1.0, strong) + 0.26 * smoothstep(1.0, 1.35, e), R = wide(y - over) * size, R0 = wide(min(y0, y - over)) * size;
        float turn = 2.39996 * n + 1.4 * (h.y - 0.5), out_ = (0.40 + 0.20 * h.z) * mix(R0, R, 0.35) + 0.75 * over;
        float r = (0.58 + 0.22 * h.y) * R0 * (1.0 - smoothstep(1.3, 1.9, merges(y - over, t) - float(rank))) + (R0 > 0.8 ? 0.10 * over + 0.016 * max(t - 12.0, 0.0) : 0.0);
        // the whole column sways a little, and nowhere is it straight
        vec2 sway = 0.30 * (y - over) * (vec2(tnoise(vec3(0.21 * n * BORN, 3.0, 1.0)), tnoise(vec3(0.21 * n * BORN, 9.0, 4.0))) - 0.5);
        a = vec4((mouth(hurt) - vec3(0.0, TOP - 0.16, 0.0)) * exp(-t / 5.0) + vec3(blown(t) * (1.0 + 1.6 * (1.0 - strong)), y - over, spine(y - over, 1.0 - strong).z) + vec3(cos(turn) * out_ + sway.x, 0.0, sin(turn) * out_ + sway.y), strong > 0.0 && t > 0.0 && t < OLD ? r : 0.0);
        b = vec4(e + 16.0 * hurt, (0.55 + 1.15 * fract(17.0 * h.z)) * log(wide(y - over) / wide(0.0)) + 0.35 * over, turn, strong / (1.0 + pow(t / 15.0, 4.2)) * smoothstep(OLD, 0.7 * OLD, t));        // the air it takes in thins it, slowly at first
        return;
    }
    if(c.y >= CRACKS){ cracking(c, a, b); return; }
    if(c.y >= MAP){ breaking(c, a, b); return; }
    if(c.y >= PUFFS){ puffed(c, dt, a, b); return; }
    if(c.y >= ROCKS){ rocks(c, dt, a, b); return; }
    if(c.y == SPLASH){ splashes(c, a, b); return; }
    b = vec4(0.0);
    if(c.y == 37){                                                   // x and z where the left and the right wave are, y and w how fast they go: they follow the sound within three frames, and flow
        if(c.x >= int(WAVE)){ a = vec4(0.0); return; }
        float u = (float(c.x) + 0.5) / WAVE;
        vec2 at = a.xz, near_ = cell(ivec2(max(c.x - 1, 0), 37)).xz + cell(ivec2(min(c.x + 1, int(WAVE) - 1), 37)).xz - 2.0 * at, v = (1.8 * vec2(swing(u, vec2(1.0, 0.0)), swing(u, vec2(0.0, 1.0))) - at) / 0.040 + 60.0 * near_;
        at += dt * v;
        a = vec4(at.x, v.x, at.y, v.y);
        return;
    }
    if(c.y == 39){                                                   // the last eight snares: x its number, y when, z how hard
        vec4 s = u_struck[1];
        if(u_tick < 0.5) a = vec4(-1.0, -99.0, 0.0, 0.0);
        if(c.x < 8 && s.z > 0.0 && int(mod(s.x, 8.0)) == c.x && a.x != s.x && s.y + u_late >= 0.0 && s.y + u_late < 0.08) a = vec4(s.x, u_time - s.y - u_late, s.z * (0.55 + 0.45 * s.w), 0.0);
        return;
    }
    if(c.y == 38){
        if(c.x >= int(BANDS)){ a = vec4(0.0); return; }
        float f = 0.04 + 0.80 * (float(c.x) + 0.5) / BANDS, now = max(specSoft(f, 0.0, 1.4), 0.94 * specSoft(f, 0.0075, 1.6)), about = specSoft(f, 0.05, 4.5), l = pow(sat((now - 0.16) / 0.92 + 1.7 * (now - about)), 2.1);
        a.x += dt * (l - a.x) * (l > a.x ? 30.0 : 6.0);
        return;
    }
    if(c.y < 3 || c.y >= 3 + int(RIVERS)){ a = vec4(0.0); return; }
    float i = float(c.y - 3), down = (float(c.x) + 0.5) * u_sim_size.z * LONG, f = pitchOf(i);
    vec4 m = a, up = cell(c - ivec2(1, 0));
    if(u_tick < 0.5){ a = vec4(0.62 * exp(-0.13 * down), smoothstep(1.0, 0.86, down / reachOf(i)), 0.0, 0.0); return; }
    // a note: louder than what is beside it, and than it was itself a moment ago. So a chord is a few rivers, not all of them
    float now = 0.0;
    for(int k = -1; k <= 1; k++) now = max(now, max(specSoft(f + 0.011 * float(k), 0.0, 1.0), 0.94 * specSoft(f + 0.011 * float(k), 0.0075, 1.4)));
    float beside = 0.25 * (specSoft(f - 0.05, 0.0, 2.6) + specSoft(f + 0.05, 0.0, 2.6) + specSoft(f - 0.11, 0.0, 3.0) + specSoft(f + 0.11, 0.0, 3.0)), l = pow(sat((0.60 * now + 1.8 * (now - beside) + 0.45 * (now - specSoft(f, 0.10, 3.5)) - 0.19) / 0.68), 1.4);
    vec4 ran = cell1(c), over_ = cell1(c - ivec2(1, 0));             // field 1, x: the light of each note, on its way down
    b.x = c.x == 0 ? max(ran.x * exp(-dt * 8.0), sat(2.6 * (l - m.z)) * (0.35 + 0.65 * l)) : ran.x + dt * (1.55 / (LONG * u_sim_size.z) * (over_.x - ran.x) - 0.34 * ran.x);
    float flows = (0.45 + 0.55 * smoothstep(0.05, 0.60, u_energy)) * (1.0 - smoothstep(0.02, 0.45, u_build));
    a.z = m.z + dt * (l - m.z) * (l > m.z ? 34.0 : 2.4);
    if(c.x == 0) up = vec4(flows * (0.26 + 0.85 * sq(a.z) + 0.45 * u_drop), flows, 0.0, 0.0);
    float v = pace(down) * (1.0 + 1.2 * u_drop) / (LONG * u_sim_size.z);
    a.x = m.x + dt * (v * (up.x - m.x) - 0.0055 * m.x);
    a.y = m.y + dt * v * (up.y * smoothstep(1.02, 0.92, down / (reachOf(i) + 1.6 * step(0.5, u_drop))) - m.y);
    a.w = 0.0;
    b.yzw = spill(mod(i - FIRST + 4.0, RIVERS), RIM + down);                             // the way of the flood in this gully, if there is one
}
#elif defined(WF_SOLID_VERTEX)
in vec4 a_0, a_1;                                                    // a corner: its place in the rock (u, and how far up), which piece; and what its face is: 0 broken, 1 the mountain's skin, 2 where it lay on what stays
out vec3 at_;                                                        // where it is, and where it was; w: how far up in its rock
out vec4 home_;
out vec4 rock_;                                                      // what its face is; how hot the break is now; how high it lies on its stone, -1 to 1; seconds since it went
flat out vec4 turn_;
flat out ivec3 cell_;                                                // whose rock it was: cell, break; 1: it lies
void main(){
    gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
    at_ = vec3(0.0); home_ = vec4(0.0); rock_ = vec4(0.0); turn_ = vec4(0.0, 0.0, 0.0, 1.0); cell_ = ivec3(0);
#ifndef WF_SHADE
    int g = int(a_0.w + 0.5);
    ivec2 c = ivec2(g & 511, ROCKS + (g >> 9)), nine = ivec2(0, 9);
    vec4 A = texelFetch(u_sim, c, 0);
    if(A.w < 0.5 || A.w > 4.9) return;
    setup();
    vec4 A1 = texelFetch(u_sim1, c, 0), B1 = texelFetch(u_sim1, c + nine, 0), S1 = texelFetch(u_sim1, c + 2 * nine, 0), me = told(AT_PIECE, g), size = told(AT_SIZE, g);
    int k = int(me.w + 0.5);
    vec4 B = told(AT_BLOCK, k), how = told(AT_BLOCK + 1, k);
    int whose = int(how.w + 0.5);
    cell_ = ivec3(whose % CELLS, whose / CELLS, fract(A.w) > 0.2 && A.w < 3.9 ? 1 : 0);
    vec3 was = home(a_0.xy, a_0.z, cell_.x, cell_.y);
    home_ = vec4(was, a_0.z);
    float age = u_time - A1.w, rho;
    if(A.w < 1.5){                                                   // with its plate
        vec3 hinge, to, w, v;
        lifted(int(B.w + 0.5), cell_.y, age, turn_, hinge, to, w, v);
        at_ = hinge + to + turned(turn_, was - hinge);
        rho = 0.3;
    } else {
        bool piece = A.w > 2.9 && (A.w < 3.9 || A.w > 4.2), lies = fract(A.w) > 0.2 && A.w < 3.9;
        vec3 r = was - (piece ? home(me.xy, me.z, cell_.x, cell_.y) : home(B.xy, B.z, cell_.x, cell_.y));
        rho = max(S1.w * (piece ? size.x : how.z), 0.004);
        if(piece){ float l = length(r), most = 1.45 * rho; r *= 0.96 * worn(size, int(how.y + 0.5), age - how.x) * (l > most ? (most + 0.35 * (l - most)) / l : 1.0); }          // (its thinnest corners are the first to go)
        turn_ = turns(texelFetch(u_sim, c + nine, 0), lies ? vec3(0.0) : B1.xyz, QUICK * u_ahead);
        r = turned(turn_, r);
        at_ = A.xyz + (lies ? vec3(0.0) : A1.xyz * QUICK * u_ahead * (1.0 + BLOWN * (1.0 - told(AT_PLATE + 1, int(B.w + 0.5)).y) * exp(-max(age - how.x, 0.0) / 0.16))) + r;
        rock_.z = clamp(r.y / rho, -1.0, 1.0);
    }
    at_ += vec3(AT.x, 0.0, AT.z);
    rock_.x = a_1.x; rock_.y = B1.w * exp(-max(age, 0.0) / (5.0 + 60.0 * rho)); rock_.w = age;
    vec3 e = at_ - EYEAT;
    vec2 p = vec2(e.x * FLIP, e.y) * FOC / e.z + vec2(0.0, HZ);
    gl_Position = vec4(p.x * u_res.y / u_res.x * e.z, p.y * e.z, 1.02532 * e.z - 1.01266, e.z);
    gl_Position.xy -= 2.0 * u_jitter / u_res * e.z;
#endif
}
#elif defined(WF_SOLID_FRAGMENT)
in vec3 at_;
in vec4 home_, rock_;
flat in vec4 turn_;
flat in ivec3 cell_;
layout(location = 0) out vec4 light_;
layout(location = 1) out vec4 far_;
void main(){
    setup();
    vec3 n = normalize(cross(dFdx(at_), dFdy(at_)) + 1e-9), d = at_ - EYEAT, moon = normalize(MOONWAY), lit = moonlight(), glow = vec3(0.0);
    float t = length(d), age = max(rock_.w, 0.0), hollow = 1.0;
    d /= t;
    if(dot(n, d) > 0.0) n = -n;
    vec3 v = home_.xyz, alb;
    vec4 g = textureLod(u_billow, v * 4.6 + 0.3, 0.0), f = textureLod(u_billow, v * 14.0 + 0.7, 0.0);
    bool old = rock_.x > 0.5 && rock_.x < 1.5;                       // the mountain's own skin, or what an earlier break had left there
    vec3 strong = told(1, cell_.x).xyz;
    bool skin = old && (cell_.y == 0 || strong.x > 8.0) && (cell_.y < 2 || strong.y > 8.0);
    float px = 1.0 / (FOC * 0.5 * u_res.y);
    if(skin){                                                        // as it lay there, turned with the plate or the stone that it is on
        MOVED = true; NOWAT = at_; TURNED = turn_; GONE_ = age;
        IS = NEXT = SWELL = SANK = 0.0;
        light_ = vec4(rock(v + vec3(AT.x, 0.0, AT.z), d, t, px), 1.0);
        far_ = vec4(t, 0.0, 0.0, 1.0);
        return;
    } else {
        vec4 finest = textureLod(u_billow, v * 41.0 + 0.2, 0.5);
        n = normalize(n + 0.28 * (g.gba - vec3(0.46, 0.42, 0.5)) + 0.36 * (f.gba - vec3(0.46, 0.42, 0.5)) + 0.30 * (finest.gba - vec3(0.46, 0.42, 0.5)));
        float lies = tnoise(vec3(34.0 * v.y + 3.0 * g.a, 2.0, 5.0)) + 0.5 * tnoise(vec3(90.0 * v.y + 3.0 * g.a, 7.0, 1.0));
        alb = vec3(0.017 + 0.018 * g.a + 0.018 * lies + 0.012 * finest.g) * mix(vec3(1.0), night(), 0.22);
        hollow = 0.72 + 0.28 * smoothstep(0.66, 0.34, 0.5 * g.g + 0.5 * f.g);
    }
    float under = 0.55 + 0.45 * smoothstep(-0.9, 0.5, rock_.z);      // (its lower side is dark)
    vec3 col = alb * lit * (3.0 * pow(sat(dot(n, moon)), 1.35) * (0.30 + 0.70 * hollow) + (cell_.z > 0 ? 0.100 : 0.045) * hollow) * under + alb * night() * 0.10 * (0.45 + 0.55 * n.y) * hollow;
    vec3 fire = vec3(AT.x, 0.26 + 1.1 * FOUNT, AT.z) + ORG - at_;
    float a = dot(fire, fire);
    col += alb * molten(0.74) * HEAT * NOW * (0.4 + 0.6 * FOUNT) * 13.0 * sat(0.10 + dot(n, fire / sqrt(a))) / (0.30 + a) * (0.30 + 0.70 * hollow);
    // what burst it open lights it from below for a moment, and the lake after that
    vec3 low = vec3(AT.x + PRESSED[cell_.y].x, floors(PRESSED[cell_.y])[cell_.y] - 0.10, AT.z - PRESSED[cell_.y].y / OVAL.y) - at_;
    float e = dot(low, low);
    col += (alb + 0.008) * molten(0.66) * (2.6 * exp(-age / 0.55) + 0.5 * NOW * exp(-age / 9.0)) * sat(0.05 + dot(n, low / sqrt(e))) / (0.10 + 2.2 * e);
    // where it broke it glows, in its cracks longest. Its skin does not: the dark side of a stone stays dark
    if(!old){
        vec4 c1 = textureLod(u_billow, v * 1.7 + 0.13, 0.0);
        float thin = 0.010 + 0.050 * rock_.y * rock_.y, vein = max(smoothstep(thin, 0.2 * thin, abs(c1.a - 0.5)), 0.8 * smoothstep(1.6 * thin, 0.2 * thin, abs(g.a - 0.5))), deep_ = sat(1.10 - 1.25 * home_.w),
              hot = rock_.y * max(0.62 * deep_ * (0.75 + 0.5 * f.a), (0.55 + 0.40 * deep_) * vein * smoothstep(0.10, 0.45, rock_.y + 0.3 * deep_));
        glow += molten(min(hot, 0.84)) * (2.0 * hot * hot * hot + 0.25 * hot * hot) * step(0.02, hot);
    }
    if(cell_.z > 0) col *= mix(0.22, 1.0, smoothstep(0.5, 1.7, at_.y));          // (low down it lies among the trees)
    light_ = vec4(air(col + glow, at_, d, t), 1.0);
    far_ = vec4(t, 0.0, 0.0, 1.0);
}
#else

// ------------------------------------------------------------------------------------------------ what flies
// A clot that left the crater t seconds ago with speed v: its weight, the air that holds it back (drag: how much of its speed is gone in a second; a bomb hardly
// feels it, a spatter hangs in it) and the wind, all worked out. It falls on the slope, and rolls on down as it cools. rests: how long since it fell.
// (t runs a tenth faster than the clock for all that is thrown: QUICK)
float FALLS = PULL;                                                  // (a kick's burst is lighter work: see particle())
vec3 flown(vec3 v, float drag, float t){
    vec3 end = WIND * min(1.0, 2.0 * drag) - vec3(0.0, FALLS / drag, 0.0);
    return ORIGIN + end * t + (v - end) * (1.0 - exp(-drag * t)) / drag;
}
bool thrown(vec3 v, float drag, float t, float roll, bool lies, inout vec3 P, out float rests){       // lies: it is on the ground at P.xz (all by one loop: the slope's height is long to compile)
    float a = 0.0, b = t, m = t, now_ = IS, since_ = SINCE, hurt_ = HURT;
    // what left the crater before the last break flies as it would have, over the ground of then. Did it lie on rock that is gone, it went with it
    bool old = !lies && t > QUICK * SINCE && IS > WAS;
    if(old){ IS = WAS; SINCE = 60.0; HURT = WAS; BEFORE = true; }
    rests = 0.0;
    for(int k = 0; k < 15 + NIL; k++){
        if(k == 14){ if(!old) return true; IS = now_; SINCE = since_; HURT = hurt_; BEFORE = false; }
        vec3 q = lies || k == 14 ? P : flown(v, drag, m);
        bool in_ = length((q.xz - ORIGIN.xz) * OVAL) < 0.34;         // over the mouth
        if(k == 13){                                                 // it lies where it fell. It hops once or twice, then rolls, faster and faster at first, and comes to rest
            rests = t - a;
            float s = rests / 2.6, r = length(q.xz * OVAL);
            if(in_) return false;                                    // (back into the crater)
            q.xz *= 1.0 + roll * (s * s / (1.0 + s * s)) / max(r, 0.3);
        }
        float s = length(q.xz * OVAL);
        if(k == 0 && !lies && (q.y > cone(s) + 0.42 || (in_ && q.y > ORIGIN.y - 0.01))){ P = q; IS = now_; SINCE = since_; HURT = hurt_; BEFORE = false; return true; }          // well over the ground
        float h = height(q.xz, 0.0);
        if(lies){ P.y = h; return true; }
        if(k == 14) return h > P.y - 0.09;
        if(k == 13){ if(MELT > 0.01) return false; P = vec3(q.x, h + 0.012 + 0.030 * roll * abs(sin(4.2 * rests)) * exp(-1.6 * rests), q.z); continue; }
        bool over = in_ ? m * FALLS < v.y * 0.9 : q.y > h;
        if(k == 0 && q.y > h){ P = q; IS = now_; SINCE = since_; HURT = hurt_; BEFORE = false; return true; }
        if(k > 0){ if(over) a = m; else b = m; }                     // when did it meet it?
        m = k == 12 ? a : 0.5 * (a + b);
    }
    return true;
}
// The speed that takes a clot so high, with the air's drag about made good. lean: how far from straight up; way: to which side.
vec3 throwing(float high, float drag, float lean, float way){ float up = sqrt(2.0 * PULL * high) * (1.0 + 1.3 * drag * sqrt(2.0 * high / PULL) * 0.33); return vec3(cos(way) * lean, 1.0, sin(way) * lean) * up; }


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
    Bolt l = Bolt(vec3(0.0), vec3(0.0), 0.0, 97.0 * fract(beat.z * 0.379 + 0.5 * float(m)) + 1.0, g.z < 0.12 ? 0.0 : g.z < 0.76 ? 1.0 : 2.0);
    float loud = smoothstep(0.26, 0.50, texelFetch(u_sim1, slot(u_time - beat.x - within()), 0).x);           // (a quiet song has none)
    if(t < 0.0 || t > 0.80 || beat.y < 0.28 || h.z > (m == 0 ? 0.82 : 0.45) || loud < 0.05) return l;
    float want = 1.1 + 3.0 * g.x, high = -9.0;                       // where it begins: in the ash, at the height it would like or as near to it as there is any
    for(int i = 0; i < 8; i++){ float y = 0.45 + 0.52 * (float(i) + 0.5 * h.y); if(load(y + 0.15) >= 0.40 && abs(y - want) < abs(high - want)) high = y; }
    if(high < 0.0) return l;
    float turn = 1.9 * (h.x - 0.5);
    l.a = round_it(high, turn, 0.92);
    l.b = round_it((0.02 + 0.30 * g.y * g.y * g.y) * high, turn + 1.5 * (h.y - 0.5), 0.92);
    l.b.y -= LOW * smoothstep(1.2, 0.3, l.b.y);                       // (down to the mouth, wherever it is by now)
    if(l.kind > 1.5){ float r = 0.60 + 3.0 * h.y * h.y; vec2 to = r * vec2(sin(1.25 * turn), -cos(1.25 * turn)) / OVAL; l.a = round_it(0.60 * high, turn, 0.9); l.b = vec3(to.x, cone(r) - TOP + 0.02, to.y); }
    // it strikes on the beat, and again along the same way, two to four times in a third of a second; its last glow dies
    float at[4] = float[4](0.0, 0.050 + 0.045 * j.x, 0.135 + 0.070 * j.y, 0.260 + 0.110 * j.z), big[4] = float[4](1.0, 0.50, 0.80 * step(0.30, j.x), 0.60 * step(0.55, j.y));
    for(int i = 0; i < 4; i++) if(t >= at[i]) l.on = max(l.on, big[i] * (exp(-(t - at[i]) / 0.030) + 0.20 * exp(-(t - at[i]) / 0.150)));
    l.on *= (0.50 + 0.90 * (1.0 - h.z)) * loud;
    return l;
}

#ifdef WF_VERTEX
const int FOUNTAIN = 200000, BEATS = 12 * 6500, BLAST = 56000, BOMBS = 44 * 420, EMBERS = 40000, HOUSES = 126 + 294 + 640, SNARES = 8 * 900, LANDED = 12 * 26, JETS = 14 * 270, SPRAY = STEAM * 2450;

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
    P = mix(P, vec3(c.x + side, P.y, c.z - sqrt(max(R * R - side * side, 0.0)) * (1.10 + 0.40 * (tnoise(vec3(P * 2.6)) - 0.5))), on_it);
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
    int way_ = 0;                                                    // how it goes: 0 thrown, 1 a bomb, 2 taken up, 3 a house, 4 a light where a piece falls, 5 out of breaking rock
    float drawn = 0.20 * wf_shift / max(u_step, 1e-6);               // drawn as the way it goes in a fifth of a second: a camera's shutter at night
    int extra = id - (FOUNTAIN + BEATS + BLAST + BOMBS + EMBERS + 8 * BOLT + HOUSES);
    if(extra >= 0 && extra < SNARES){                                // a snare: short sharp sprays out of the crater's rim to both sides, gone in less than a second
        int n = extra / 900, k = extra % 900;
        vec4 hit = texelFetch(u_sim, ivec2(n, 39), 0);
        vec3 h = hash33(vec3(k, 101.0, hit.x)), g = hash33(vec3(k, 102.0, hit.x)), way = hash33(vec3(k % 10, 103.0, hit.x));
        t = u_time - hit.y - 0.03 * g.z;
        if(t < 0.0 || t > 1.6 || h.z > 0.15 + 1.1 * hit.z) return;
        size = clot(h.y); drag = 2.9;
        v = normalize(vec3((k % 2 == 0 ? 1.0 : -1.0) * (0.8 + 0.5 * h.x), 0.60 + 0.75 * way.y + 0.55 * g.y, 0.9 * (way.x - 0.5) + 0.45 * (g.x - 0.5))) * (1.2 + 1.7 * hit.z) * (0.45 + 0.55 * way.z) * (0.20 + 0.80 * sqrt(h.x));
        FALLS = 0.55;
        ORIGIN = mouth(hurtAt(t));
        P = flown(v, drag, QUICK * t) + vec3(0.0, 0.20, 0.0);
        way_ = 2; hot = 1.12 * exp(-t / 0.95); power = 2.3;
        core_ = vec3(0.0, 0.14, 1.0);
    } else if(extra >= SNARES && extra < SNARES + LANDED){           // where a large piece of a kick falls the ground round it is lit for a moment
        int k = extra - SNARES, n = k / 12;
        vec4 beat = u_beats[k % 12];
        float who = beat.z;
        t = beat.x + within();
        if(t < 0.3 || t > 9.0) return;
        vec4 was = texelFetch(u_sim1, slot(u_time - t), 0), now_ = texelFetch(u_sim, slot(u_time - t), 0);
        now_.w -= 2.0 * floor(0.5 * now_.w);
        vec3 h = hash33(vec3(n, 35.0, who)), g = hash33(vec3(n, 36.0, who)), all = hash33(vec3(who, 34.0, 7.0));
        float heavy = sat(beat.y * (0.50 + 0.60 * was.x) + 0.10 * now_.w) * was.w, lean = 0.12 + (0.55 + 0.75 * heavy) * h.y, a = TAU * g.x;
        if(h.z > 0.25 + 0.95 * heavy) return;
        drag = 0.55 + 0.35 * h.x;
        v = normalize(vec3(cos(a) * lean + 0.35 * (all.x - 0.5), 1.0, sin(a) * lean + 0.25 * (all.y - 0.5))) * (0.62 + 0.95 * heavy) * (0.55 + 0.45 * g.y);
        FALLS = 0.52; roll = 0.5 * g.z; way_ = 4; size = 0.062 + 0.03 * g.y;
    } else if(extra >= SNARES + LANDED && extra < SNARES + LANDED + JETS){          // the last two seconds before a main drop: gas hisses out of the cracks, here and there, oftener and oftener, and stops
        int n = (extra - SNARES - LANDED) / 270, k = (extra - SNARES - LANDED) % 270;
        if(NEXT <= IS || AHEAD > 2.5 || AHEAD < 0.0) return;
        int b0 = int(floor(IS + 1e-3)), br = b0 + n % max(lastOf(NEXT) - b0 + 1, 1);
        vec4 f = told(AT_FAULT, br * FAULTS + int(float(FAULTS) * hash21(vec2(n, 141.0 + IS))));
        float strong = mod(f.w, 10.0);
        vec3 h = hash33(vec3(k, 142.0, n)), g = hash33(vec3(k, 143.0, n));
        t = 0.62 * fract(h.x + u_time / 0.62) + 0.3 * drawn;
        float then = AHEAD + t, puff_ = hash21(vec2(n, floor(then / 0.17) + 151.0));          // (when it left; each jet comes in puffs of its own)
        if(strong <= IS || strong > NEXT || t < 0.0 || then < 0.24 || puff_ > 0.25 + 0.60 * smoothstep(2.4, 0.5, then)) return;
        vec3 at = vec3(f.x, 0.0, -f.y / OVAL.y), from = vec3(PRESSED[br].x, floors(PRESSED[br])[br] - 0.60, -PRESSED[br].y / OVAL.y);
        at.y = max(whole(at.xz) + SWELL * dome(f.xy, lastOf(NEXT)), floors(f.xy)[br]);
        vec3 dir = normalize(normalize(at - from) + vec3(0.0, 0.75, 0.0) + 0.6 * (hash33(vec3(n, 144.0, 1.0)) - 0.5));
        P = at + (dir + (0.16 + 1.1 * t) * (g - 0.5)) * (0.30 + 0.34 * hash21(vec2(n, floor(then / 0.17) + 171.0))) * (0.25 + 0.75 * h.y) * (1.0 - exp(-6.0 * t)) + vec3(0.0, 0.03 * t, 0.0);
        way_ = 6; size = 0.0022 + 0.0190 * t;
        light = mix(moonlight() * 0.45 + molten(0.45) * 0.25, molten(0.72) * 1.5, exp(-t / 0.10)) * 0.42 * smoothstep(0.62, 0.20, t) * smoothstep(2.4, 1.2, then);
    } else if(extra >= SNARES + LANDED + JETS){                      // a stone falls into the sea: a crown of water, then a column out of its middle, and both fall back. Every third drop is seen in the water below as well
        int e = extra - SNARES - LANDED - JETS, n = e / 2450, k = e % 2450;
        vec4 s = texelFetch(u_sim, ivec2(n, SPLASH), 0), s1 = texelFetch(u_sim1, ivec2(n, SPLASH), 0);
        t = u_time - s.z + 0.35 * drawn;
        if(t < 0.0 || t > 6.0 || s.w <= 0.0) return;
        vec3 h = hash33(vec3(k, 161.0, floor(8.0 * s.z))), g = hash33(vec3(k, 162.0, floor(8.0 * s.z))), way = hash33(vec3(floor(h.x * 13.0), 163.0, floor(8.0 * s.z)));
        float big = s.w * (0.62 + 5.0 * s1.y), T = QUICK * t, a = TAU * (floor(h.x * 13.0) + 0.75 * (g.x + g.y) * 0.5 + way.x) / 13.0, up, out_;
        if(h.y < 0.70){ up = (0.06 + 0.13 * way.y) * (0.20 + 0.80 * sqrt(h.z)); out_ = (0.035 + 0.075 * way.z) * (0.35 + 0.65 * g.z); }
        else { T -= 0.22 + 0.45 * g.z; up = (0.05 + 0.13 * sqrt(h.z)) * (0.8 + 0.4 * g.x * g.x); out_ = 0.050 * g.y * (1.3 - h.z); }
        if(T < 0.0) return;
        up *= sqrt(big); out_ *= sqrt(big);
        float slow = 0.10 + 0.55 * g.y * g.y, go = (1.0 - exp(-slow * T)) / slow, y = (up + HEAVY / slow) * go - HEAVY / slow * T;          // (the fine drops hang in the air)
        if(y < 0.0) return;
        P = vec3(s.x, y, s.y) + vec3(cos(a), 0.0, sin(a)) * (out_ * go + (h.y < 0.64 ? 0.55 : 0.10) * s1.y) + 0.22 * vec3(s1.z, 0.0, s1.w) * go * (0.3 + 0.7 * g.z) + WIND * 0.7 * T * T * slow * 0.2;
        bool below_ = k % 3 == 2;
        if(below_) P.y = -P.y;
        P += vec3(AT.x, 0.0, AT.z);
        vec3 d = P - EYEAT;
        if(d.z < 0.5) return;
        size = 0.0006 + 0.0011 * h.z * h.z * g.x + 0.0007 * T * slow;
        vec3 to = vec3(AT.x, 0.0, AT.z) + ORG - P;
        light = (moonlight() * 0.24 + night() * 0.05 + molten(0.60) * (0.30 + 0.9 * CALM) * 0.12) * 1.45 * (below_ ? 0.30 : 1.0) * (0.35 + 0.65 * smoothstep(0.0, 0.10, y)) * exp(-T / 2.6) * (0.45 + 0.9 * g.z);
        wf_depth = below_ ? length(d) * EYEAT.y / (EYEAT.y - P.y) - 0.01 : length(d) - 0.01;
        wf_soft = 0.02;
        p = vec2(d.x * FLIP, d.y) * FOC / d.z + vec2(0.0, HZ);
        radius = size * FOC / d.z;
        return;
    } else if(extra >= 0) return;
    int house = id - (FOUNTAIN + BEATS + BLAST + BOMBS + EMBERS + 8 * BOLT);
    if(house >= 0 && extra < 0){                                                  // the lights of houses, along the shore, close together in two places, and a few up on the slope. Those by the water stand in it too (scene)
        int k = house < 126 ? 0 : house < 420 ? 1 : 2;
        float N = k == 0 ? 9.0 : k == 1 ? 21.0 : 45.0, i = float(house - (k == 0 ? 63 : k == 1 ? 126 + 147 : 420 + 320));
        vec3 h = hash33(vec3(i, 95.0, k)), g = hash33(vec3(i, 96.0, k));
        float X = (i + 0.2 + 0.6 * h.x) / N, up = k < 2 ? 0.035 + 0.05 * g.x : 0.07 + 0.55 * g.x * g.x * g.x;
        if(h.z > (k < 2 ? 0.70 : 0.55) * town(X)) return;
        P = vec3(X - AT.x, 0.0, coast(X) + up - AT.z);
        way_ = 3; size = (k < 2 ? 0.0027 : 0.0019) + 0.0016 * g.y * g.y;
        light = lamplight(h.y) * (0.9 + 2.2 * h.x) * (0.90 + 0.10 * sin(u_time * (0.7 + 2.0 * h.y) + 40.0 * h.x));
    } else if(extra < 0 && id >= FOUNTAIN + BEATS + BLAST + BOMBS + EMBERS){
        float ds;
        if(wf_shift > 0.0) return;                                   // (a bolt does not move)
        if(!strikes(id - FOUNTAIN - BEATS - BLAST - BOMBS - EMBERS, P, power, ds)) return;
        P += vec3(AT.x, 0.0, AT.z);
        vec3 d = P - EYEAT;
        p = vec2(d.x * FLIP, d.y) * FOC / d.z + vec2(0.0, HZ);
        ds *= FOC / d.z;
        bool halo = id % 5 == 0;                                     // every fifth point is the glow of the hot air round it
        radius = halo ? 0.0065 : max(0.00098, 0.62 * ds);
        light = halo ? spark_() * 0.42 * power * 0.56419 * 5.0 * ds / radius : (spark_() * 0.70 + 0.50) * 15.0 * power * 0.56419 * ds / radius;
        wf_depth = length(d) - 0.06;
        wf_soft = 0.16;
        return;
    }
    if(way_ != 0 || extra >= 0) ; else if(id < FOUNTAIN){                          // the fountain: every clot as fast as the song was loud when it left; small ones hang in the air, large ones go far
        vec3 h = hash33(vec3(id, 21, 7)), r = hash33(vec3(id, 22, 7));
        float span = 10.5 + 5.0 * h.z, one = floor(u_time / span + h.x), birth = (one - h.x) * span;
        t = u_time - birth + drawn;
        if(birth < 0.05 || t < 0.0) return;
        vec4 was = texelFetch(u_sim, slot(birth), 0);
        float kind = floor(0.5 * was.w);
        was.w -= 2.0 * kind;
        vec3 g = hash33(vec3(id, 23.0, one));
        float jet = floor(birth / 0.70), loud = r.z < 0.4 ? was.x : r.z < 0.75 ? was.y : was.z;
        vec3 way = hash33(vec3(id % 5, 24.0, jet));                  // it comes in jets, each with a lean and a force of its own
        if(g.z > 0.13 + 0.62 * loud + 0.62 * was.w * (0.30 + 0.70 * way.z)) return;
        size = clot(r.x);
        drag = drag_(size);
        // the basses are the pressure below: how high all of it goes. Then the drop's own kind
        float high = ((0.050 + 0.62 * loud * (0.5 + way.z)) * (0.65 + 0.85 * was.x) + was.w * (0.45 + 1.25 * way.z * way.z) * (kind < 0.5 ? 1.30 : kind < 1.5 ? 0.80 : 1.15)) * (0.04 + 0.96 * pow(r.y, 0.80));
        float a = TAU * mix(way.x, g.x, 0.30 + 0.65 * step(0.72, r.y)), lean = (0.050 * way.y + (0.080 + 0.030 * was.w) * sqrt(-2.0 * log(max(g.y, 2e-3)))) * mix(1.0, kind < 0.5 ? 0.75 : kind < 1.5 ? 2.1 : 1.55, sat(was.w));
        v = throwing(high, drag, lean, a); roll = 0.9 * h.y * h.y;
        hot = 0.98 * exp(-t / (0.85 * cools(size))); lasts = 1.6 + 420.0 * size; power = 0.72 / (1.0 + (kind < 0.5 ? 1.5 : 0.7) * was.w);          // (one hides the other where they are many)
        core_ = vec3(0.02, 0.10 + 0.34 * FOUNT, 0.42);
    } else if(id < FOUNTAIN + BEATS){                                // a kick: a bubble of gas bursts in the crater and flings a crown of lava out over the rim, in fingers, against the sky. The air stops it, it hangs a moment, and comes down in arcs
        int k = (id - FOUNTAIN) / 12;                                 // (never the beat's place in the row in it: at the next kick it has another, and all in the air would jump)
        vec4 beat = u_beats[(id - FOUNTAIN) % 12];
        float who = beat.z;
        t = beat.x + within();
        if(t < 0.0 || t > 7.0) return;
        if((NEXT > IS && AHEAD + t < 0.46) || (IS > WAS && t > SINCE + 0.02 && t < SINCE + 0.46)) return;          // (in the last moment before a main drop nothing gets out any more)
        vec4 was = texelFetch(u_sim1, slot(u_time - t), 0), now_ = texelFetch(u_sim, slot(u_time - t), 0);
        vec3 h = hash33(vec3(k, 31.0, who)), g = hash33(vec3(k, 32.0, who)), way = hash33(vec3(k % 29, 33.0, who)), all = hash33(vec3(who, 34.0, 7.0));
        now_.w -= 2.0 * floor(0.5 * now_.w);
        float heavy = sat(beat.y * (0.50 + 0.60 * was.x) + 0.10 * now_.w) * was.w, own = IS > WAS && abs(t - SINCE) < 0.03 ? 0.35 : 1.0;          // (own: the kick of a main drop leaves the first look to the crack)
        if(h.y > own * (0.35 + 0.65 * was.w)) return;
        if(k < 26 * 14){                                             // a few large pieces among the sparks, each with a short trail that cools behind it
            int n = k / 14;
            h = hash33(vec3(n, 35.0, who)); g = hash33(vec3(n, 36.0, who));
            x = float(k % 14) / 13.0;
            t += 0.3 * drawn - 0.34 * x;
            if(t < 0.0 || h.z > 0.25 + 0.95 * heavy) return;
            drag = 0.55 + 0.35 * h.x;
            float lean = 0.12 + (0.55 + 0.75 * heavy) * h.y, a = TAU * g.x;
            v = normalize(vec3(cos(a) * lean + 0.35 * (all.x - 0.5), 1.0, sin(a) * lean + 0.25 * (all.y - 0.5))) * (0.62 + 0.95 * heavy) * (0.55 + 0.45 * g.y);
            FALLS = 0.52; roll = 0.5 * g.z;
            size = x < 0.04 ? 0.0105 + 0.0050 * g.y : 0.0046 * (1.0 - 0.6 * x);
            hot = 1.12 * exp(-t / 5.5) * exp(-1.9 * x); lasts = 2.2; power = x < 0.04 ? 1.0 : 1.1 * (1.0 - x);
        } else {
        if(h.z > 0.20 + 0.85 * heavy) return;
        t += 0.45 * drawn - 0.05 * g.z * g.z;                        // (a shorter shutter: it is quick)
        if(t < 0.0) return;
        size = 1.15 * clot(h.y);
        drag = mix(2.0, 0.75, smoothstep(0.0019, 0.0090, size)) * (0.8 + 0.4 * h.x);
        float fast = (1.90 + 2.60 * heavy) * (0.30 + 0.70 * way.z) * (0.30 + 0.70 * sqrt(h.x)) * drag / 2.0, lean = 0.10 + (0.70 + 0.85 * heavy) * mix(way.y, g.y, 0.22), a = TAU * mix(way.x, g.x, 0.07);        // (a heavy one goes farther, and wider)
        vec3 dir = normalize(vec3(cos(a) * lean + 0.35 * (all.x - 0.5), 1.0, sin(a) * lean + 0.25 * (all.y - 0.5)));
        v = dir * fast; roll = h.x * h.x;
        FALLS = 0.52;
        hot = 1.06 * exp(-t / (1.9 + 420.0 * size)); lasts = 0.8 + 260.0 * size;
        power = mix(2.6, 1.25, now_.w > 0.5 ? 1.0 : 0.0);            // (in a drop there is fire enough)
        core_ = vec3(0.02, mix(0.18, 0.55, now_.w > 0.5 ? 1.0 : 0.0), 1.0);
        }
    } else if(id < FOUNTAIN + BEATS + BLAST){                        // the drop's blast
        int k = id - FOUNTAIN - BEATS;
        float age = dropAge(), number = floor(u_time - age + 0.5);
        if(u_drop_age > 19.0) return;
        vec3 h = hash33(vec3(k, 51.0, number)), g = hash33(vec3(k, 52.0, number)), way = hash33(vec3(k % 71, 54.0, number));
        t = age + drawn - 0.22 * g.z * g.z;
        if(IS > WAS && u_drops.y < 19.0 && k % 5 < 3){               // at a main drop most of it comes out of the cracks, each from when it opens: a thin sheet of fire out of the first one, then out of the others as they gape
            int b0 = int(floor(WAS + 1e-3)), br = b0 + int(float(max(lastOf(IS) - b0 + 1, 1)) * g.x), j_ = int(float(FAULTS) * h.z);
            vec4 f = told(AT_FAULT, br * FAULTS + j_);
            float strong = mod(f.w, 10.0);
            if(strong <= WAS || strong > IS) return;
            bool first = f.w > 10.0;
            vec3 o = hash33(vec3(k, 55.0, number)), way = hash33(vec3(j_ / 5, 56.0 + float(br), number));
            vec4 f2 = told(AT_FAULT, br * FAULTS + min(j_ + 1, FAULTS - 1));
            if(abs(f2.w - f.w) < 1e-3 && length(f2.xy - f.xy) < 0.15) f.xy = mix(f.xy, f2.xy, o.x);          // (anywhere along it, not at so many places)
            t = SINCE + 0.5 * drawn - (f.z + 0.10 * float(br) - LEAST) - (first ? 1.10 : 1.30) * o.z * o.z;
            if(t < 0.0) return;
            vec3 at = vec3(f.x, 0.0, -f.y / OVAL.y), from = vec3(PRESSED[br].x, floors(PRESSED[br])[br] - 0.45, -PRESSED[br].y / OVAL.y);
            float low = floors(f.xy)[br];
            at.y = mix(low, max(whole(at.xz) + dome(f.xy, lastOf(IS)), low), 0.35 + 0.60 * o.y);
            size = 0.92 * clot(h.y); drag = mix(5.2, 1.9, smoothstep(0.0019, 0.0090, size)) * (0.8 + 0.4 * g.y);
            v = normalize(normalize(at - from) + (first ? 0.30 : 0.75) * (way.zyx - 0.5) + 0.22 * (o - 0.5)) * (1.0 + 3.4 * way.x * way.x + (first ? 2.0 : 0.0)) * (0.15 + 0.85 * sqrt(h.x));
            ORIGIN = at;
            FALLS = 0.30; roll = g.z * g.z; way_ = 5;
            hot = 1.00 * exp(-t / (0.80 + 360.0 * size)); lasts = 0.8 + 260.0 * size; power = first ? 2.0 : 1.35;
        } else if(IS > WAS && u_drops.y < 19.0) t -= 0.10;            // (and out of the crater after them)
        if(t < 0.0) return;
        if(way_ != 5){
        size = clot(h.y);
        drag = 1.5 * drag_(size);
        float fast = (0.24 + mix(0.90, 0.24, smoothstep(0.002, 0.008, size)) * way.z * way.z) * (0.25 + 0.75 * sqrt(h.x)), lean = (0.04 + 0.66 * mix(way.y * way.y, g.y * g.y, 0.25)) * (KIND < 0.5 ? 0.75 : KIND < 1.5 ? 1.9 : 1.5), a = TAU * mix(way.x, g.x, 0.06);
        fast *= KIND < 0.5 ? 1.20 : KIND < 1.5 ? 0.95 : 1.25;
        v = vec3(cos(a) * lean, 1.0, sin(a) * lean) * fast; roll = 1.1 * h.z * h.z;
        hot = 1.04 * exp(-t / cools(size)); lasts = 2.0 + 480.0 * size; power = IS > WAS && u_drops.y < 19.0 ? 0.90 : 1.0;
        core_ = vec3(0.0, 0.50, 1.0);
        }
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
        was.w -= 2.0 * floor(0.5 * was.w);
        way_ = 2;
        if(g.z > 0.06 + 0.42 * was.z + 0.66 * was.w) return;         // the highest notes are the embers: how many leave, and how they glitter now
        float y = climbed(t) * (0.55 + 0.50 * r.x), big = was.w > 0.5 ? 1.0 : 0.0, R = wide(y) * mix(0.42, 0.95, big), turn = TAU * g.x + 0.16 * t * (0.5 + r.y), out_ = 0.30 + 0.90 * sqrt(g.y);
        P = spine(y, 1.0 - big) + R * out_ * vec3(cos(turn), 0.0, sin(turn)) * smoothstep(-0.2, 2.2, t) - vec3(0.0, 0.0, 0.30 * exp(-t));
        P += 0.50 * R * (vec3(tnoise(vec3(P.xy * 1.7, 0.10 * u_time + 3.0 * h.x)), tnoise(vec3(P.yz * 1.7, 0.11 * u_time + 9.0)), tnoise(vec3(P.zx * 1.7, 0.09 * u_time + 17.0))) - 0.5);
        P.y += TOP;
        hot = 1.00 * exp(-t / (4.5 + 6.5 * r.z)) * (0.82 + 0.18 * sin(u_time * (3.0 + 6.0 * h.y) + 40.0 * g.x)); size = 0.0022 + 0.0012 * step(0.93, g.y); power = (1.0 + 6.0 * pow(fract(g.y * 13.0), 9.0)) * (0.45 + 1.9 * HIGHS);          // (a few shine far, most are dust)
        P += (mouth(hurtAt(t)) - vec3(0.0, TOP - 0.16, 0.0)) * exp(-t / 2.5);
        core = smoothstep(0.05, 0.35, length(P - ORIGIN));
    }
    if(way_ != 3 && way_ != 5 && way_ != 6) ORIGIN = mouth(hurtAt(t));
    if(way_ != 2 && way_ != 6 && !thrown(v, drag, QUICK * t, roll, way_ == 3, P, rests)) return;
    if(way_ == 4){
        if(rests <= 0.0) return;
        hot = 0.62 * exp(-rests / 2.4); power = 0.55 * smoothstep(0.0, 0.05, rests) * exp(-rests / 1.1); rests = 0.0;
    }
    if(way_ == 1){
        float shed = power, big = size;
        power = 1.0;
        if(rests > 0.0){                                             // a bomb has fallen: pieces of it hop on down the slope
            if(x > 0.70) return;
            float s = rests, hop = 0.040 + 0.060 * j.y, r = length(P.xz * OVAL), out_ = (0.010 + 0.150 * j.x * j.x) * (1.0 - exp(-s / 2.2)) * 1.5;
            P.xz += out_ * (0.75 * normalize(P.xz * OVAL + 1e-4) + vec2(cos(TAU * j.z), sin(TAU * j.z)));
            P.y += cone(length(P.xz * OVAL)) - cone(r) + max(0.0, hop * s - 0.5 * PULL * 2.2 * s * s) + 0.3 * max(0.0, hop * (s - 1.3) - 0.5 * PULL * 2.2 * (s - 1.3) * (s - 1.3)) * step(1.3, s);
            size = clot(0.85 * j.y); hot = 0.94 * exp(-s / cools(size)); lasts = 3.0 + 4.0 * j.x; rests = 0.6 * s;
        } else {
            if(shed > QUICK * t) return;
            P = flown(v, drag, QUICK * t - shed) + shed * (0.55 * WIND + vec3(0.0, -0.010, 0.0)) + (0.001 + 0.013 * shed) * (j - 0.5);
            hot = 1.10 * exp(-t / 26.0) * exp(-shed / 1.3); size = x < 0.03 ? 0.0075 + 0.0040 * big : 0.0022; power = x < 0.03 ? 1.0 : 0.80 * (1.0 - x);
        }
    }
    if(core_.y > 0.0) core = 0.01 + 0.99 * sq(smoothstep(core_.x, core_.y, length((P - ORIGIN - vec3(0.0, 0.16, 0.0)) * vec3(1.0, core_.z, 1.0))));       // (in the thick of it one hides the other)
    if(way_ != 3 && P.y < 0.02) return;
    hot = clamp(hot, 0.0, 1.12) * (rests > 0.0 ? exp(-rests / (2.4 * lasts)) : 1.0);
    P += vec3(AT.x, 0.0, AT.z);
    vec3 d = P - EYEAT;
    if(d.z < 0.5) return;
    if(way_ != 3 && way_ != 6) light = molten(hot) * (2.6 * hot * hot * hot * hot + 0.015) * core * power * (0.72 + 0.28 * NOW);
    wf_depth = length(d) - (way_ == 3 ? 0.10 : way_ == 4 ? 0.22 : 0.03);
    wf_soft = 0.08;
    p = vec2(d.x * FLIP, d.y) * FOC / d.z + vec2(0.0, HZ);
    radius = size * FOC / d.z;
}
#else
// ------------------------------------------------------------------------------------------------ the night
vec2 moonAt(){ float s = progress(); return vec2(1.17 - 0.22 * s, 0.36 + 0.66 * sqrt(s) * (1.0 - 0.12 * s)); }    // from the horizon's middle, in the picture
const float MOONR = 0.092;
vec2 seen(vec3 P){ vec3 c = P - EYEAT; return c.xy / c.z * FOC; }
vec3 strike(){
    vec3 s = vec3(0.0, 1.0, 0.0);
    for(int k = 0; k < 8; k++){ Bolt l = bolt(k); float on = 0.40 * l.on; if(on > s.z) s = vec3(mix(l.a, l.b, 0.35).xy, on); }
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
    float n = fbm3(vec3(g * 1.6, 4.0 + 9.0 * u_seed)), band = bell((g.y - 0.30) / 0.42), few = smoothstep(0.06, 0.7, up) * smoothstep(0.02, 0.6, d - MOONR) * smoothstep(0.02, 0.0, soft) * sq(1.0 - cloud) * (1.0 - 0.75 * min(CALM, 1.0) * exp(-fire / 0.7));
    c += mix(blue, vec3(0.9), 0.35 * n) * band * sq(smoothstep(0.35, 0.85, n)) * 0.040 * smoothstep(0.0, 0.5, up) * (1.0 - 0.7 * min(CALM, 1.0) * exp(-fire / 0.9));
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
    vec3 under = molten(0.64) * (0.15 * mix(CALM, HEAT * NOW, 0.30) * exp(-fire / 0.26) + 0.034 * CALM * exp(-fire / 0.75)) + moonlight() * (0.055 * exp(-over / 0.20) + 0.014 * exp(-over / 0.80)) + blue * 0.009;
    under += spark_() * flash.z * 0.13 * exp(-length(at - seen(VENT() + vec3(flash.xy, 0.0))) / 0.30);
    c = mix(c, c * 0.40 + under, 0.80 * cloud * (1.0 - 0.75 * body));
    // the drop's blast runs out through the air at the speed of sound, and thin cloud whitens for a moment where it goes
    float gone = dropAge(), wave = gone > 0.0 && gone < 7.0 ? fire * 12.3 / FOC - 0.62 * gone - 0.30 * (1.0 - exp(-gone / 0.4)) : 9.0;
    c += (moonlight() * 0.5 + molten(0.60) * 0.5) * (0.75 * bell(wave / 0.085) + 0.40 * exp(-max(-wave, 0.0) / 0.40) * step(wave, 0.0)) * exp(-gone / 1.2) * (0.006 + 0.190 * cloud) * smoothstep(-0.02, 0.10, at.y - seen(VENT()).y + 0.25);
    // the air over the fire glows
    c += molten(0.60) * (0.055 * mix(CALM, HEAT * NOW, 0.45) * exp(-fire / 0.20) + 0.010 * CALM * exp(-fire / 0.70)) + spark_() * flash.z * 0.024 * exp(-fire / 0.35);
    // land far off, range behind range
    float hx = at.x * 1.1 + 5.0 * u_seed, far1 = 0.030 + 0.150 * sq(fbm(vec2(hx * 1.5, 3.0))) * smoothstep(-0.2, 1.1, at.x), far2 = 0.010 + 0.075 * sq(fbm(vec2(hx * 2.9, 9.0))) * smoothstep(0.1, 1.2, at.x);
    c = mix(c, blue * 0.020 + milk * 0.30 * exp(-abs(v.x) / 0.5), 0.75 * smoothstep(far1 + 0.003 + soft, far1 - 0.003 - soft, at.y));
    return mix(c, blue * 0.011 + milk * 0.10 * exp(-abs(v.x) / 0.4), 0.88 * smoothstep(far2 + 0.002 + soft, far2 - 0.002 - soft, at.y));
}

// ------------------------------------------------------------------------------------------------ the ash, and the lava that burns in it
const mat3 TILT = mat3(0.00, 0.80, 0.60, -0.80, 0.36, -0.48, -0.60, -0.48, 0.64);
const int WALK = 80;
const bool ALL = false;                                              // (true, and WALK 300: the slow way, to prove the quick one by)
float GAP, ASHAT;                                                    // how far it is to the ash at the least; how far off the ash is that hides what is behind it
ivec2 billow(int who){ return ivec2(who & 511, 2); }
// A billow's own heads at q, about 0. u: q in its own space, where it turns; m: the large ones there.
vec3 within_(vec3 q, int who, vec4 a, out float grown){
    vec4 b = texelFetch(u_sim1, billow(who), 0);
    vec3 u = (q - a.xyz) / a.w, t = vec3(-sin(b.z), 0.0, cos(b.z));
    float c = cos(b.y), s = sin(b.y);
    grown = b.w;
    return TILT * (u * c + cross(t, u) * s + t * dot(t, u) * (1.0 - c)) + fract(float(who) * vec3(0.3719, 0.6180, 0.2371)) * 19.0;
}
float large(vec4 m){ return 0.90 * (m.g - 0.44) + 1.35 * (m.a - 0.5) + 0.42 * (m.r - 0.42); }                                // (none is a ball)
float small(vec3 u, vec4 m, float radius, bool all){                 // heads on its heads, and smaller ones on those. The finest are taken up anew as it grows, so that they stay fine
    vec3 v = u + 0.20 * (m.a - 0.5);
    vec4 a = textureLod(u_billow, v * 0.83, 0.0);
    float d = 0.21 * (a.g - 0.46) + 0.20 * (a.a - 0.5), g = log2(max(radius, 0.05) / 0.22), n = floor(g), f = g - n, z = exp2(n);
    vec4 b = mix(textureLod(u_billow, v * 1.25 * z, 0.0), textureLod(u_billow, v * 2.5 * z, 0.0), f);
    d += 0.075 * (b.g - 0.46) + 0.120 * (b.a - 0.5);
    if(all){ vec4 c = mix(textureLod(u_billow, v * 3.4 * z, 0.0), textureLod(u_billow, v * 6.8 * z, 0.0), f); d += 0.022 * (c.g - 0.46) + 0.085 * (c.a - 0.5); }
    return d;
}
// How thick the ash is at q, from the crater's lip. in_: how deep q lies in it, in a billow's radius; crease: 0 where two billows meet, 1 far from it; h: how far that
// billow stands out there; who: which it is; young: 1 while it is dense and its edge sharp, toward 0 as it is only haze.
float ash(vec3 q, out float in_, out float crease, out float h, out int who, out float young){
    vec2 d = vec2(-9.0);
    vec4 A = vec4(0.0), M = vec4(0.0);
    vec3 U = vec3(0.0);
    float thick = 0.0, sum = 0.0, mine = 0.0, deep = -9.0, sharp = 1.0;
    who = -1; in_ = -9.0; crease = 1.0; h = 0.0; young = 1.0; GAP = 9.0;
    // from the youngest that may reach up to q to the oldest that may reach down to it, over those that are not needed any more
    // (all of them, at any height: the walk steps as far as the nearest is away, and would step over one it had not been told of)
    float n = floor((CLOCK - ageAt(0.50 * q.y - 0.24)) / BORN);
    float under = -0.72 - LOW - q.y;                                 // (none of it is below the crater)
    if(under > 0.0){ GAP = under + 0.02; return 0.0; }
    vec4 air2 = textureLod(u_billow, (q + vec3(0.035, -0.012, 0.0) * CLOCK) * 0.16, 0.0);
    float torn = 1.5 * (air2.a - 0.5) + 0.7 * (air2.r - 0.42);       // what is old is torn by the air it hangs in: no long smooth edges
    for(int j = 0; j < WALK; j++){
        float t = CLOCK - n * BORN;
        if(t > OLD || n < 0.0) break;
        int i = int(n) & 511;
        vec4 a = texelFetch(u_sim, billow(i), 0);
        if(a.w > 0.03){
            float e = a.w - length(q - a.xyz);                       // how deep in it, as a length: a small one inside a large one is not seen
            GAP = min(GAP, -e - 0.34 * a.w);
            if(e > -0.62 * a.w && (e + 0.75 * a.w > d.y || t > 16.0)){    // each with its large heads: the one that stands out farthest here is seen, and where two meet there is a crease as ragged as they are
                float grown;
                vec3 u = within_(q, i, a, grown);
                u += TILT * vec3(0.045 * t, 0.0, 0.03 * t);          // (they change as it goes)
                vec4 m = textureLod(u_billow, u * 0.250, 0.0);
                e += (large(m) + torn * smoothstep(5.0, 22.0, t)) * a.w * smoothstep(-0.62, -0.16, e / a.w);     // (and none breaks loose)
                float s = soft_(t), part = sat(e * 6.5 * s) * grown * mix(1.0, 1.9 * smoothstep(0.34, 0.66, 0.55 * m.r + 0.45 * m.a), smoothstep(9.0, 30.0, t)), k = e - 0.45 * a.w * (1.0 - pow(grown, 0.3));
                sum += part;
                if(k > d.x){ d = vec2(k, d.x); A = a; M = m; U = u; thick = grown; who = i; mine = part; deep = e; sharp = s; } else if(k > d.y) d.y = k;
            }
        }
        float s = exp2(floor(max(merges(min(a.y, ROOF), t) - 0.95, 0.0)));
        n = ALL ? n - 1.0 : (ceil(n / s) - 1.0) * s;
    }
    if(who < 0 || (deep < -0.34 * A.w && sum < 1e-4)) return 0.0;
    float by = (d.x - d.y) / A.w;
    h = large(M);
    float f = small(U, M, A.w, true) * smoothstep(-0.24, 0.0, deep / A.w) * (0.35 + 0.65 * smoothstep(0.0, 0.16, by));       // (no crumbs in the air round it)
    deep += A.w * (f + 0.030 * sq(max(1.0 - by / 0.12, 0.0)));
    in_ = deep / A.w;
    young = smoothstep(0.003, 0.09, thick);
    // round it hangs what has come loose: thin rags that the eye takes for softness
    float loose = smoothstep(-0.34, -0.02, in_) * smoothstep(0.05, -0.08, in_), rags = 0.0;
    if(loose > 0.01){ vec4 a = textureLod(u_billow, U * 0.62 + 0.21, 0.0), b = textureLod(u_billow, U * 1.9 + 0.12 * a.gar, 0.0); rags = 0.050 * loose * smoothstep(0.40, 0.72, 0.60 * a.a + 0.40 * b.a) * thick; }
    crease = mix(1.0, smoothstep(-0.10, 0.42, by + 0.5 * f) * smoothstep(-0.55, 0.45, h + f), 0.25 + 0.75 * young);
    GAP = max(GAP, -0.55 * deep);
    float body = sat(deep * 5.2 * sharp);
    return rags + max(sum - mine, 0.0) + mix(mine * max(1.0 + 3.0 * f, 0.0), body * sqrt(body) * thick, young);
}
float heads(vec3 q, int who){ vec4 a = texelFetch(u_sim, billow(who), 0); float g; vec3 u = within_(q, who, a, g); vec4 m = textureLod(u_billow, u * 0.250, 0.0); return large(m) + small(u, m, a.w, false); }
// The lava that is thrown too thick to be single clots: it wells up, tears into rags and falls apart as it goes. How much of it is at q, and how hot.
float lava(vec3 q, out float hot){
    q -= ORG - vec3(0.0, TOP - 0.16, 0.0);                           // (from its mouth)
    float y = q.y + 0.16, H = (0.05 + 0.56 * FOUNT) * (0.75 + 0.50 * LOWS);
    hot = 0.0;
    if(y < 0.0 || y > H * 1.2) return 0.0;
    float r = length(q.xz), k = y / H, wide = 0.045 + 0.26 * FOUNT * k * (1.35 - 0.60 * k);
    if(r > 1.6 * wide) return 0.0;
    float t = 0.17 * u_time, s = 0.22 + 0.9 * wide;
    vec4 a = textureLod(u_billow, vec3(q.x / s, 1.3 * y - 1.3 * t, q.z / s) * 0.80, 0.0), b = textureLod(u_billow, vec3(q.x / s, 1.7 * y - 1.9 * t, q.z / s) * 2.6 + 0.3, 0.0), c = textureLod(u_billow, vec3(q.x / s, 1.9 * y - 2.3 * t, q.z / s) * 7.0 + 0.7, 0.0);
    float d = a.g * 0.62 + b.g * 0.50 + 0.34 * c.g - 0.60 - 0.50 * sq(r / wide) - 0.62 * smoothstep(0.10, 0.95, k);
    hot = 0.85 - 0.44 * k - 0.34 * sq(r / wide) + 0.45 * (b.g - 0.5) + 0.25 * (c.g - 0.5);
    return sat(4.5 * d);
}
// What the wind takes along day and night: steam and thin ash, a soft veil that leans over. Two pictures of it, each carried along, let go and taken up anew.
float steam(vec3 q, out float much){
    float y = max(q.y + 0.10, 0.0), t = ageAt(y), e = mod(texelFetch(u_sim1, ivec2(int(mod(floor((CLOCK - t) / BORN), SLOTS)), 2), 0).x, 2.0), R = (0.10 + 0.27 * y) * (0.8 + 0.8 * e), sum = 0.0;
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
    return sat((sum - 0.27 - 0.42 * rho * rho) * 2.7) * smoothstep(4.4, 1.5, y) * smoothstep(-0.10, 0.10, q.y);
}
vec3 smoke(vec3 o, vec3 rd, float far_, vec3 col, float px){
    if(rd.z < 0.05) return col;
    o -= VENT();
    vec3 a = o - rd * o.z / rd.z;                                    // where it goes by the crater's own plane
    if(a.y < -3.8 || a.x > 6.5 || a.x < -14.0) return col;
    float t = max((-4.6 - o.z) / rd.z, 0.0), end = min((7.5 - o.z) / rd.z, far_);
    float low_ = LOW * smoothstep(1.5, 0.9, abs(a.x - ORG.x));       // (only over the crater is there ash as deep as that)
    if(rd.y > 0.0){ t = max(t, (-0.70 - low_ - o.y) / rd.y); end = min(end, (ROOF + 2.2 - o.y) / rd.y); } else if(o.y < -0.70 - low_) t = 1e3;
    if(end <= t) return col;
    float T = 1.0, dt = 0.034, jit = fract(ign(gl_FragCoord.xy) + 0.618 * floor(u_time * 60.0));
    vec3 sum = vec3(0.0), fire = grey(molten(0.80), 0.10), glow_ = grey(molten(0.62), 0.20), moon = grey(moonlight(), 0.45), air_ = grey(night(), 0.45), rim = normalize(vec3(0.80, 0.46, -0.38));
    float hot = HEAT * NOW, tall = 0.05 + 0.55 * FOUNT, hides = 0.10 + 0.70 * hash31(vec3(gl_FragCoord.xy, 977.0 * (u_jitter.x + 0.5) + 509.0 * fract(7.13 * u_time)));          // (thin ash dims what flies behind it: one look at the pixel sees it, another does not)
    Bolt l[4];                                                       // those that shine now, four at the most
    int lit = 0;
    for(int k = 0; k < 8; k++){ Bolt b = bolt(k); if(b.on > 0.012 && lit < 4) l[lit++] = b; }
    t += dt * jit;
    for(int i = 0; i < 110 && t < end; i++){
        vec3 q = o + rd * t;
        int who;
        float in_, crease, h, young, d = ash(q, in_, crease, h, who, young), gap = GAP, burns, much, l0 = q.y < 1.0 && dot(q.xz - ORG.xz, q.xz - ORG.xz) < 0.5 ? lava(q, burns) : 0.0;
        if(l0 > 0.01){                                               // burning lava: it shines, and hides what is behind it
            float k = 1.0 - exp(-l0 * 15.0 * dt);
            sum += T * k * molten(burns) * (0.03 + 0.38 * burns * burns);
            T *= 1.0 - 0.85 * k;
        }
        if(d > 0.0002){
            // the fire under it, the moon beside it, what comes down from the sky, and lightning in it
            vec3 to = vec3(ORG.x, clamp(q.y - 0.25, -LOW, tall - LOW), ORG.z) - q, c = spine(q.y);
            float away = length(to), g1 = 0.045 + 0.030 * q.y, side = dot(normalize(vec3(q.x - c.x, 0.25 * wide(q.y), q.z - c.z)), rim);
            to /= away;
            float at[3];                                             // does the billow itself stand between it and the fire, or the moon?
            for(int j = 0; j < 3; j++) at[j] = heads(q + (j == 0 ? vec3(0.0) : (j == 1 ? to : rim) * g1), who);
            float dark = sat((at[1] - at[0]) * 2.3 + 0.46), shade = sat((at[2] - at[0]) * 2.3 + 0.46);
            vec4 b = texelFetch(u_sim, billow(who), 0);
            vec3 n = normalize(q - b.xyz);
            float by_fire = mix(0.15, sat(0.30 + 0.75 * dot(n, to)) * sq(1.0 - dark) * 1.8, young), by_moon = mix(0.20, sat(0.25 + 0.80 * dot(n, rim)) * sq(1.0 - shade) * 1.8, young) * smoothstep(-0.35, 0.55, side), open_ = 0.44 + 0.58 * crease;
            vec3 light = mix(glow_, fire, exp(-away / 0.55)) * mix(CALM, hot, exp(-away / 0.60)) * (0.06 + by_fire) * open_ * (0.20 / (0.10 + away * away) + 0.210 * exp(-away / (0.25 + 1.45 * mix(SLOW_NOW, NOW, 0.25))));
            light += moon * (0.150 * by_moon + 0.007) * open_;
            light += air_ * (0.010 + 0.012 * sat(0.5 + 0.5 * n.y)) * open_;
            for(int k = 0; k < lit; k++){                            // its light, all along its way. Deep in the cloud it is all there is to see of it
                vec3 A = l[k].a, D = l[k].b - A;
                float x = sat(dot(q - A, D) / dot(D, D));
                vec3 p = A + D * x;
                if(l[k].kind < 0.5) p = mix(p, spine(p.y), 0.60);
                float b = distance(q, p);
                vec3 way = (p - q) / max(b, 1e-3);
                float own = sq(1.0 - sat((heads(q + way * g1, who) - at[0]) * 3.2 + 0.5)) * 1.8;          // (the billow's own heads stand in that light as in the fire's)
                light += spark_() * l[k].on * (l[k].kind < 0.5 ? 1.5 : 1.0) * (0.050 / (0.022 + b * b) * exp(-2.0 * b) + 0.095 * exp(-0.80 * b)) * (0.25 + 0.75 * sat(0.40 + 0.8 * dot(n, way))) * (0.22 + 0.86 * own) * (0.45 + 0.55 * crease);
            }
            float k = 1.0 - exp(-d * 34.0 * dt);
            sum += T * k * light;
            T *= 1.0 - k;
            if(T < hides && ASHAT > 9e3) ASHAT = t;
            if(T < 0.012) break;
        }
        dt = clamp(0.30 / (34.0 * d + 1.0), 0.034 + 0.008 * max(q.y, 0.0), mix(0.26, 0.034 + 0.008 * max(q.y, 0.0), smoothstep(0.02, 0.30, young)));       // (haze needs few looks)
        t += d > 0.0002 || l0 > 0.01 ? dt : max(dt, 0.80 * gap);
    }
    if(T > 0.02){                                                    // and the veil
        float t0 = max((-2.0 - o.z) / rd.z, 0.0), t1 = min((3.4 - o.z) / rd.z, min(far_, ASHAT)), T1 = 1.0, st = (t1 - t0) / 26.0;
        if(rd.y > 0.0){ t0 = max(t0, (-0.12 - o.y) / rd.y); t1 = min(t1, (4.6 - o.y) / rd.y); st = (t1 - t0) / 26.0; }
        vec3 s1 = vec3(0.0);
        if(t1 > t0) for(int i = 0; i < 26; i++){
            vec3 q = o + rd * (t0 + (float(i) + jit) * st);
            float much, d = steam(q, much), away = length(q - vec3(ORG.x, 0.3 * tall - LOW, ORG.z));
            if(d < 0.004) continue;
            float k = 1.0 - exp(-d * 1.5 * st * (0.7 + 1.2 * much));
            s1 += T1 * k * (glow_ * mix(CALM, hot, exp(-away / 0.60)) * (0.045 / (0.06 + away * away) + 0.016 / (0.3 + away)) + moon * 0.050 + air_ * 0.020);
            T1 *= 1.0 - k;
        }
        sum += T * s1; T *= T1;
    }
    return col * T + sum;
}

// ------------------------------------------------------------------------------------------------ dust, and steam
// What a break blows out, what a stone raises where it strikes or ploughs down the slope, what hangs over the sea where one fell in: thin smoke without an edge. Each puff is looked through in a
// few places along the ray; where many lie over each other their thickness adds up, whichever is nearer, so nothing pops when two change places.
float thin(vec3 q, float who, vec2 roll){                            // how thick a puff is at q, its middle 0 and its rim 1 from it
    float in_ = 1.0 - dot(q, q);
    if(in_ <= 0.0) return 0.0;
    float c = cos(roll.y), s = sin(roll.y);
    vec3 t = vec3(cos(roll.x), 0.0, -sin(roll.x)), u = TILT * (q * c + cross(t, q) * s + t * dot(t, q) * (1.0 - c)) * 0.25 + fract(who * vec3(0.3719, 0.6180, 0.2371));
    vec4 a = textureLod(u_billow, u, 0.0);
    vec3 e = q + 1.9 * (vec3(a.a, a.r + 0.08, a.g + 0.06) - 0.5);      // (none is a ball: it is drawn out and torn)
    vec4 b = textureLod(u_billow, u * 2.7 + 0.22 * a.gar + 0.31, 0.0), f = textureLod(u_billow, u * 6.1 + 0.20 * b.gar, 0.0);
    float n = 0.46 * a.a + 0.34 * b.a + 0.20 * f.a;
    return max(0.58 - 0.85 * dot(e, e) + 3.5 * (n - 0.50), 0.0) * smoothstep(0.0, 0.60, in_);
}
vec3 puffs(vec3 o, vec3 rd, float far_, vec3 col, int from, int to){
    float all = 0.0, jit = fract(ign(gl_FragCoord.xy) + 0.618 * floor(u_time * 60.0)), at = 0.0;
    vec3 sum = vec3(0.0), moon = grey(moonlight(), 0.30), blue = grey(night(), 0.35), rim = normalize(vec3(0.80, 0.46, -0.38));
    for(int i = from; i < to + NIL; i++){
        vec4 c = texelFetch(u_sim, ivec2(i, PUFFS), 0);
        if(c.w <= 0.0) continue;
        vec3 to = c.xyz + vec3(AT.x, 0.0, AT.z) - o;
        float by = dot(to, rd);
        if(dot(to, to) - by * by > sq(2.4 * c.w + 0.03) || by - 2.4 * c.w > far_) continue;          // (nowhere near: most of them)
        vec4 k = texelFetch(u_sim, ivec2(i, PUFFS + 1), 0);
        if(k.x < 0.004) continue;
        vec4 v = texelFetch(u_sim1, ivec2(i, PUFFS), 0);
        // it is drawn out the way it goes, and dust lies flat on the slope: looked at in a measure in which it is round
        vec3 m = c.xyz + v.xyz * u_ahead + vec3(AT.x, 0.0, AT.z), a0 = (o - m) / c.w, a1 = rd / c.w;
        float fast = length(v.xyz), long_ = k.w > 1.5 ? 1.0 : k.w > 0.5 ? 1.9 : 1.0 + min(0.9 * fast, 1.3);
        vec3 axis = k.w > 0.5 ? normalize(vec3(v.x, 0.0, v.z) + 1e-4) : v.xyz / max(fast, 1e-3);
        a0 -= axis * dot(a0, axis) * (1.0 - 1.0 / long_); a1 -= axis * dot(a1, axis) * (1.0 - 1.0 / long_);
        if(k.w > 0.5 && k.w < 1.5){ a0.y *= 1.5; a1.y *= 1.5; }
        float aa = dot(a1, a1), x = -dot(a0, a1) / aa, h = x * x - (dot(a0, a0) - 1.0) / aa;
        if(h <= 0.0) continue;
        h = sqrt(h);
        float t0 = max(x - h, 0.05), t1 = min(x + h, far_);
        if(t1 <= t0) continue;
        vec2 roll = texelFetch(u_sim1, ivec2(i, PUFFS + 1), 0).xy;
        float ds = (t1 - t0) / 5.0, tau = 0.0, shade = 0.0;
        for(int j = 0; j < 5; j++){
            vec3 q = a0 + a1 * (t0 + (float(j) + jit) * ds);
            float d = thin(q, k.y, roll);
            tau += d;
            shade += d * (0.5 + 0.5 * dot(q, rim) + 0.9 * (0.5 - d));            // (its thin side and the side toward the moon are the light ones)
        }
        if(tau < 1e-4) continue;
        shade = clamp(shade / tau, 0.0, 1.2);
        tau *= ds / c.w * 1.55 * k.x;
        // the fire shines into it and through it; what has just come out of the rock still burns inside
        vec3 q = o + rd * min(x, far_) , f = vec3(AT.x, 0.10 + 0.5 * FOUNT, AT.z) + ORG - q, light = moon * (k.w > 1.5 ? 0.040 + 0.190 * shade : k.w > 0.5 ? 0.033 + 0.155 * shade : 0.014 + 0.095 * shade) + blue * 0.012;
        float a = dot(f, f);
        light += molten(0.60) * mix(CALM, HEAT * NOW, 0.5) * (0.055 / (0.10 + a) + 0.018 * exp(-0.55 * sqrt(a))) * (0.55 + 0.45 * shade);
        light += molten(0.30 + 0.50 * k.z) * k.z * (0.16 + 0.55 * k.z);
        light += spark_() * FLASH.z * 0.10 * exp(-0.35 * a) * (0.4 + 0.6 * shade);
        all += tau; sum += tau * light; at += tau * x;
    }
    if(all < 1e-4) return col;
    float hide = 1.0 - exp(-all);
    if(hide > 0.10 + 0.70 * hash31(vec3(gl_FragCoord.xy, 977.0 * (u_jitter.x + 0.5) + 509.0 * fract(7.13 * u_time)))) ASHAT = min(ASHAT, at / all);          // (thin smoke dims what flies behind it: one look at the pixel sees it, another does not)
    return mix(col, sum / all, hide);
}

// ------------------------------------------------------------------------------------------------ the ground
float land(vec3 o, vec3 d){                                          // how far a ray goes before it meets the land, -1 if it does not
    if(d.z < 0.02) return -1.0;
    CUT = MELT = 0.0; EDGE = 9.0;
    float t = max((3.9 - o.z) / d.z, 0.0), end = (AT.z + 5.5 - o.z) / d.z, was = t, under = -1.0;
    int close_ = 0;
    for(int i = 0; i < 230 && t < end; i++){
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
        t = under > 0.0 ? 0.5 * (t + under) : t + max(CUT > 0.0 || MELT > 0.0 || (IS > 0.0 && EDGE < 9.0) ? min(0.40 * h, EDGE < 0.12 && p.y > 4.6 ? 0.022 : 0.055) : 0.45 * h, IS > 0.0 && EDGE < 9.0 ? 0.0012 * t : 0.0022 * t);          // (broken walls can be thin)
        if(under > 0.0 && close_++ > 5) return under;
    }
    return -1.0;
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
        l += ember * CALM * (0.090 * smoothstep(1.0, 3.0, q.y) + 0.018 + 0.10 * STANDS * smoothstep(0.8, 3.0, q.y)) * exp(-0.22 * r);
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
// Rings run out over it from where a stone fell in, one behind the other, and lie down again. The slope they give the water at W; foam: how white it is there.
vec2 rings(vec2 W, out float foam){
    vec2 g = vec2(0.0);
    foam = 0.0;
    if(u_time - texelFetch(u_sim, ivec2(15, 0), 0).x > 18.0) return g;
    for(int i = 0; i < STEAM + NIL; i++){
        vec4 s = texelFetch(u_sim, ivec2(i, SPLASH), 0);
        float t = u_time - s.z, r = length(W - s.xy - AT.xz), big = s.w, front = 0.05 + 0.185 * t;
        if(t <= 0.0 || t > 18.0 || r > front + 0.10) continue;
        float long_ = 0.052 + 0.0060 * t, a = 0.95 * sqrt(big) * smoothstep(front + 0.06, front - 0.05, r) * smoothstep(0.10 * front, 0.80 * front, r) * exp(-t / 5.5) * sqrt(0.07 / (0.07 + r)) * smoothstep(18.0, 12.0, t);
        g += (W - s.xy - AT.xz) / max(r, 1e-3) * a * cos(TAU * (r - 0.150 * t) / long_);
        foam += big * smoothstep(0.050 + 0.055 * big + 0.012 * t, 0.0, r) * exp(-t / 3.8) * smoothstep(0.0, 0.10, t);
    }
    return g;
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
    // hot air trembles over the crater
    vec2 over_ = at - seen(vec3(AT.x, 0.16, AT.z) + ORG);
    float shimmer = bell(over_.x / (0.05 + 0.35 * max(over_.y, 0.0))) * smoothstep(-0.03, 0.03, over_.y) * exp(-max(over_.y, 0.0) / 0.16) * min(HEAT * NOW, 1.6);
    if(shimmer > 0.01) at += 0.0030 * shimmer * (vec2(tnoise(vec3(at * vec2(70.0, 34.0) - vec2(0.0, 2.6 * u_time), 1.3 * u_time)), tnoise(vec3(at * vec2(70.0, 34.0) - vec2(7.0, 2.6 * u_time), 1.3 * u_time + 5.0))) - 0.5);
    vec3 o = EYEAT, d = normalize(vec3(at.x, at.y - HZ, FOC)), straight = d, col, gain = vec3(1.0), add = vec3(0.0);
    vec2 waves = vec2(0.0);
    float first = 1e3, soft = 0.0, tw = d.y < 0.0 ? -o.y / d.y : 1e4, t = -1.0;
    bool sea = tw * d.z < coast(o.x + d.x * tw) - o.z && tw < 60.0;
    if(sea){                                                         // the sea: go on from there
        vec3 W = o + d * tw;
        first = tw;
        float foam;
        vec2 run = rings(W.xz, foam), g = ripples(W.xz, tw) + run;
        waves = g;
        vec3 n = normalize(vec3(-g.x, 1.0, -g.y)), r = reflect(d, n);
        r.y = abs(r.y) + 1e-3;
        gain = vec3(0.05 + 0.90 * pow(1.0 - sat(-d.y * 0.8), 5.0));
        add = night() * 0.0016;
        // the lights along the shore, drawn out in it
        float X = o.x + d.x * (coast(0.0) - o.z) / d.z, below = (HZ - FOC * o.y / (coast(X) - o.z)) - p.y;
        for(int k = 0; k < 2; k++){
            float N = k == 0 ? 9.0 : 21.0, i = floor(X * N);
            vec3 h = hash33(vec3(i, 95.0, k));
            float w = (X - (i + 0.2 + 0.6 * h.x) / N) + 0.10 * g.x + 0.22 * run.x + (0.0016 + 0.052 * below) * (tnoise(vec3(7.3 * i + 3.0 * float(k), p.y * 74.0, 0.9 * u_time)) + 0.5 * tnoise(vec3(7.3 * i, p.y * 210.0, 1.6 * u_time)) - 0.75);          // (no light stands in water as straight as a rod)
            float at_ = (i + 0.2 + 0.6 * h.x) / N, loud = pitchAt(at_);                // each stands in the water as deep as its pitch is loud: the shore is the song's equalizer
            if(h.z < 0.70 * town(at_)) add += lamplight(h.y) * (0.010 + 0.026 * h.x * h.x + 0.170 * loud) * bell(w / (0.010 + 0.075 * below)) * exp(-below / (0.009 + 0.012 * h.x + 0.135 * loud)) * (0.15 + 1.6 * tnoise(vec3(X * 40.0, p.y * 260.0, 1.2 * u_time))) * clamp(1.0 + 5.0 * run.y, 0.12, 2.4);
        }
        // the fire's own way over it: a broad path of sparks toward us
        float az = at.x - seen(VENT()).x + 0.30 * run.x, out_ = HZ - p.y, sp = tnoise(vec3(W.xz * vec2(16.0, 60.0) + vec2(0.0, 0.5 * u_time), 0.45 * u_time)) * tnoise(vec3(W.xz * vec2(43.0, 170.0) - vec2(0.0, 1.1 * u_time), 0.8 * u_time + 5.0));
        sp += 0.80 * run.y;
        sp *= mix(1.0, 0.30 + 1.5 * tnoise(vec3(W.xz * vec2(110.0, 520.0) + vec2(0.0, 1.6 * u_time), 1.1 * u_time)), 0.85 * smoothstep(3.2, 0.9, tw));      // (near us it is broken finer)
        // It is as wide here as the song was loud when it left the far shore: loudness comes toward us over the water. And along its middle, as in every light on water, runs a
        // line that wavers. It wavers as the sound wave does
        float s_ = sat((out_ - 0.030) / 0.42), was = loudAt(1.7 * s_), broad = (0.045 + 0.40 * out_) * (0.35 + 1.55 * smoothstep(0.10, 0.80, was)), both = (0.035 + 0.30 * out_) * (0.55 + 0.45 * u_energy);
        vec2 line_ = abs(vec2(az) - waveOn(s_) * both + vec2(0.012, -0.012) * out_);                // (two strands: the left channel and the right)
        add += molten(0.56) * mix(CALM, HEAT * NOW, 0.30) * (0.35 + 0.65 * FOUNT) * exp(-sq(az / broad)) * smoothstep(0.03, 0.30, out_) * (0.016 + 0.85 * smoothstep(0.30, 0.62, sp));
        add += (molten(0.74) * 0.8 + 0.10) * (0.30 + 0.70 * HEAT) * mix(SLOW_NOW, NOW, 0.55) * (0.36 * (bell(line_.x / (0.0030 + 0.017 * out_)) + bell(line_.y / (0.0030 + 0.017 * out_))) + 0.06 * (bell(line_.x / (0.012 + 0.075 * out_)) + bell(line_.y / (0.012 + 0.075 * out_)))) * smoothstep(0.034, 0.075, out_) * (0.30 + 1.0 * smoothstep(0.18, 0.60, sp));
        if(foam > 0.0) add += (moonlight() * 0.11 + night() * 0.02 + molten(0.55) * CALM * 0.030) * min(foam, 1.2) * smoothstep(0.30, 0.62, 0.5 * tnoise(vec3(W.xz * vec2(34.0, 60.0), 0.8 * u_time)) + 0.5 * tnoise(vec3(W.xz * vec2(90.0, 160.0), 1.1 * u_time)) + 0.12 * foam);
        o = W + vec3(0.0, 0.002, 0.0);
        d = normalize(r);
        soft = 0.003 + 0.0010 * tw;
    }
    t = land(o, d);
    if(!sea && t > 0.0) first = t;
    float way = t > 0.0 ? t : 1e3;
    col = t > 0.0 ? rock(o + d * t, d, t + (sea ? first : 0.0), px) : sky(d, soft);
    ASHAT = 1e4;
    vec4 s = vec4(0.0);                                              // the rocks, those before the sea too
    float z = 1e4;
    if(IS > 0.0){ s = texelFetch(u_solid, ivec2(gl_FragCoord.xy), 0); if(s.a > 0.004) z = texelFetch(u_solid_z, ivec2(gl_FragCoord.xy), 0).x / s.a; }
    if(!sea){ if(s.a > 0.004 && z < way + 0.02){ col = mix(col, s.rgb / s.a, min(s.a, 1.0)); if(s.a > 0.5) first = way = z; } }
    else if(IS > 0.0 && d.z > 0.1){                                  // in the sea they stand as in a mirror: where the ray goes up there is one, seen from here too
        vec3 far_ = o + d * (AT.z - 0.6 - o.z) / d.z - EYEAT;
        vec2 q = (vec2(far_.x * FLIP, far_.y) * FOC / far_.z + vec2(0.0, HZ)) * vec2(u_res.y / u_res.x, 1.0) * 0.5 + 0.5;
        if(all(greaterThan(q, vec2(0.0))) && all(lessThan(q, vec2(1.0)))){ vec4 m = textureLod(u_solid, q, 1.0); float zm = textureLod(u_solid_z, q, 1.0).x; if(m.a > 0.004 && zm / m.a < way + 0.02 && zm / m.a > 7.0) col = mix(col, m.rgb / m.a, min(m.a, 1.0)); }
    }
    col = smoke(o, d, way, col, px);
    col = vapour(o, d, way, col, soft);
    bool dusty = u_drops.x > 0.5;
    vec4 near_ = texelFetch(u_sim, ivec2(12, 0), 0), wet = texelFetch(u_sim, ivec2(13, 0), 0);          // where in the picture there is dust, and steam
    if(sea){
        vec3 up = o + d * (AT.z - 2.5 - o.z) / max(d.z, 0.1) - EYEAT;          // (about where the mirrored ray comes to the mountain)
        if(dusty && all(greaterThan(up.xy / up.z, near_.xy - 0.12)) && all(lessThan(up.xy / up.z, near_.zw + 0.12))) col = puffs(o, d, way, col, 0, BURST + RAISED);
        for(int n = 0; n < FAR_ONES + NIL; n++){                     // one that comes down near us: its picture in the water comes up to meet it
            int g = int(floor(told(0, 256 + n).x + 0.5));
            if(g < 0) continue;
            vec4 A = texelFetch(u_sim, ivec2(g & 511, ROCKS + (g >> 9)), 0);
            if(A.w < 1.5 || A.w > 4.9 || A.y > 2.6) continue;
            vec3 e = A.xyz + texelFetch(u_sim1, ivec2(g & 511, ROCKS + (g >> 9)), 0).xyz * QUICK * u_ahead + vec3(AT.x, 0.0, AT.z) - EYEAT;
            vec2 from = (at - vec2(0.0, HZ)) - vec2(e.x, -e.y - 2.0 * EYEAT.y) * FOC / e.z, there = e.xy * FOC / e.z + vec2(from.x, -from.y) + 0.10 * vec2(waves.x, waves.y);
            if(length(from) > 0.26 * FOC / e.z) continue;
            vec2 q = vec2(there.x * FLIP * u_res.y / u_res.x, there.y + HZ) * 0.5 + 0.5;
            vec4 m = textureLod(u_solid, q, 1.0);
            float zm = m.a > 0.004 ? textureLod(u_solid_z, q, 1.0).x / m.a : 0.0;
            if(abs(zm - length(e)) < 0.35) col = mix(col, m.rgb / max(m.a, 1e-3), min(m.a, 1.0));
        }
        col = col * gain + add;
        if(s.a > 0.004 && z < first){ col = mix(col, s.rgb / s.a, min(s.a, 1.0)); if(s.a > 0.5) first = z; }
        o = EYEAT; d = straight; way = first; ASHAT = 1e4;
    }
    if(dusty){                                                       // the soft smoke itself
        vec2 to = d.xy / d.z;
        if(all(greaterThan(to, near_.xy)) && all(lessThan(to, near_.zw))) col = puffs(o, d, way, col, 0, BURST + RAISED);
        if(all(greaterThan(to, wet.xy)) && all(lessThan(to, wet.zw))) col = puffs(o, d, way, col, BURST + RAISED, BURST + RAISED + MIST);
    }
    col = mix(col, night() * 0.0010 + spark_() * flash.z * 0.004, tree);
    wf_depth = min(first, ASHAT);                                    // (what flies behind thick ash is not seen, and lightning goes in and out of it)
    return vec4(max(col, 0.0), 0.0);
}
#endif
#endif
