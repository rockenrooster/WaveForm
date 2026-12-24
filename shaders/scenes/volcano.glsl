/* meta
{"title": "Volcano", "family": "nature", "roles": ["pick"], "energy": 3, "mood": [0.72, 0.30],
 "demo_palette": "ember", "affinity": ["volcano", "lava", "eruption", "magma", "crater"],
 "cover": "world", "disc": [0.72, 0.36, 0.22], "rings": ["none"], "particles": 634536,
 "lens": ["depth", "focus", "streaks"], "sim": {"size": [512, 1399], "rate": 240, "fields": 2}, "solid": "volcano",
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
//   a kick         is a bubble of gas that bursts in the crater and flings a crown of lava out against the sky, in fingers. It flies out in arcs and rains on the slopes.
//   a build-up     lets the lava sink: nothing more comes over the lip, and the rivers go dark from the top.
//   a drop         is the eruption: the blast, a fountain up to a kilometre high, bombs, and a column of ash that climbs, leans with the wind and spreads under the sky. When it
//                  is over the ash lets go of the crater, drifts off, swells and thins, and is gone within a minute.
//   a main drop    (u_drops: the drops themselves, not the soft ones) breaks the summit, for good, and the last one the most. The pressure is under it before: six seconds ahead the rock that will go
//                  begins to glow in its cracks, more and more of it, with the notes, and swells; in the last two gas hisses out here and there; in the last quarter of a second nothing gets out
//                  any more, the fountain sinks, and all the light gathers in one crack. On the drop's own frame that one bursts. Whole leaves of the mountain, its skin and its rivers on them, are
//                  thrown open round it, part within a few tenths of a second, break up on their way and fly, driven apart by the gas; the wall that has lost its hold leans over and comes down after them, and rock still falls half a minute later.
//                  Every stone goes on to where it lands, the largest with a trail of dust: it bounces, throws sparks while it is hot, rolls and lies there to the end of the song, or goes into the lava, and a few great ones fly right over us into the
//                  bay: the water is torn to spray that shoots up in fingers round each, a stem surges out of the middle, all of it falls back, and a wave runs out that bends every light and comes to the shore before us. Meanwhile a lake of lava lies open up there. The bass holds it up while a note sounds and lets it
//                  sink in the gaps, its cracks and the fire's light with it; the melody lights the cracks. And it runs out (flows): over its rim and down the mountain, where the ground lets it, in channels with dark banks that part and meet,
//                  with its skin in rafts on it; what the next drops leave of an older flow has become rock. A kick one hears sends a surge over the lip, that runs down them. Some forty seconds after the first break it is down at the sea and
//                  pours into it (shores), from then on to the end of the song. Wherever fire meets water steam boils up (plumes), columns of it, burning at their foot and grey by the moon, that lean with the wind and tear; at each kick one
//                  hears they are fuller for a moment, and the water throws up rags of lava and white spray there (surfs). A house that the lava comes to burns down, and its lamp is out for good, in the water too. From the second break on there is no hole any more for a
//                  fountain to stand in: at every kick one hears, the lake itself swells into domes, bursts over its whole width and falls back, and a ring runs out to its rim (stirs). Between them a low ragged
//                  curtain stands along it, as high as the song is loud. In a quiet song it skins over; when the last drop's part is over the fire goes down and leaves it to see.
//   its heavy beats are lightning (storms): from over the picture's edge down through the ash to the slope, or out of the thick of the ash, white for a moment on the beat's own frame, and a breath of light on the ash round
//                  it. Nobody sees where it begins. A weak beat is only light deep in the ash.
//   its main drops rain embers on the shore as well, and some of them set small fires near the town (fires), more after each drop. They burn on while the mountain comes to rest.
//   the song's way is the moon: it rises out of the haze at the beginning and stands high at the end, and we go slowly along the shore: the mountain is
//                  at one side when it begins.
//   the seed       says on which side the mountain stands, how its gullies run and what stars there are.
//
// How large it is comes from small things and from slow ones. A unit is some 600 m, so the mountain is 3700 m high and 7 km off. What is thrown
// falls as fast over the picture as in films of real eruptions, which are taken from nearer (WEIGHT): 400 m high and back in four seconds. Ash needs ten for its first two kilometres, lava creeps. Its slopes are long and grow gentle, its gullies are many,
// clots of lava are a pixel or two, there are the lights of houses along the shore, the sea has only the finest ripples, and air lies between.
//
// The mountain is a height over the ground (height), met by walking the ray (land). The ash is billows, hundreds of them
// (ash): the simulation says where each is, how large and how far it has rolled, and those that overlap are one mass. Dust and the mist over the bay are thinner stuff (puffs), without an
// edge; the steam where lava goes into the sea has heads again, but soft ones (steams). The rock that breaks is solid (engine\core\src\volcano.rs cuts it, u_table says how), and looks as the mountain does where it lay: rock() is asked for both.
// Every spark has its whole way worked out from its launch (flown: a moment of gas, then its weight), and what the song did at that launch is read
// from a row of the simulation that keeps the last seventeen seconds: nothing in the air ever changes its way because the song goes on.
// The simulation: row 0 the memory (cell 0: how strong the eruption is, y how many drops there were, z the fountain, w the fire's light; cell 1: x the level with the
// kick, smooth, y and w the fire's light and the level over a second or two, z the ash's own clock; 11 when the first rock goes, 12 and 13
// where in the picture there is dust or steam, 14 how far the fire has gone down at the end, 15 when something last fell into the sea, 16 to 19 the last kicks that the open lake heeds, 20 how high the basses hold it, 21 the fire's light over it); row 1 the launches, a cell each thirtieth of a second, and which kick each waited for; row 2
// the billows of ash; rows 3 to 36 the rivers; row 37 the sound wave, both channels, and 38 the pitches, for the light on the sea; row 39 the snares, kicks and drops that still have something in the air, the bolts (from BOLT_AT on) and the fires near the town (FIRE_AT); row 40 the splashes in the bay; rows 41 to 88 the
// stones; 89 and 90 dust and steam; rows 91 to 206 a map of what is broken, 207 to 322 one of the cracks; from 323 on what is said at SPLAT_AT; 331 the shore, 332 and 333 the steam, 334 what happens at the
// water's edge (SEA_AT, PLUME_AT, SURF_AT: shores(), plumes(), surfs() say what their cells hold); from FLOW_AT on the lava that runs.

const float FOC = 1.75, HZ = -0.47, EYE = 0.17;                      // the lens, where the horizon stands in the picture, how high over the water we are
const vec3 AT = vec3(-2.10, 0.0, 12.0);                              // the mountain's middle
const vec2 OVAL = vec2(1.0, 1.42);                                   // it is longer along the coast than toward us
const float TOP = 6.20, RIM = 0.38, FOOT = 11.8;
const float RIVERS = 34.0, LONG = 9.0;                               // how many gullies round it; how far down their cells go
const float SLOTS = 512.0, TICKS = 30.0;                             // launches kept, and how many a second
const float WEIGHT = 0.40;                                           // what everything falls by that is thrown, stones, lava, sparks and spray alike, units a second a second. Speeds are said as heights (upTo), and how long things take as shares of PACE
const float PACE = sqrt(0.30 / WEIGHT);
float upTo(float high){ return sqrt(2.0 * WEIGHT * high); }
const float WAVE = 256.0, BANDS = 160.0;                              // rows 37 and 38: the sound wave as the light on the water has it, and how loud each pitch is
const int SNARED = 14, KICKED = 24, KICK_AT = 16, DROP_AT = 40, LIST = 48, BOLT_AT = 64, FIRE_AT = 72, BURNS = 16;                                    // row 39: so many snares and kicks can be in the air at once; where the kicks, the last two drops and the list of the free cells are
float flies(float heavy){ return (5.6 + 4.2 * heavy) * PACE; }                 // how long a kick's clots are in the air and glow on the ground, at the most
const vec3 WIND = vec3(-0.040, 0.0, 0.012);
const vec3 MOONWAY = vec3(0.84, 0.42, -0.34);                        // where the moonlight on the ground comes from

#define KICK (2.5 * u_kick)                                          // (meta "kick_light" 0.30 keeps the engine's own glow from going up and down over the whole picture; here a kick counts as in any look)
#define NIL min(int(u_res.x), 0)                                     // 0, but the card's compiler does not know it: it would write out every short loop as often as it runs, and take a minute
float sq(float x){ return x * x; }
float bell(float x){ return exp(-x * x); }
float FLIP;                                                          // -1: the mountain stands on the right
float CALM, SLOW_NOW;                                                // the fire's light, and the level, as they are over a second or two. All that lights much of the picture follows these: with every kick the sky and the corners
                                                                     // went light and dark, which looks like a vignette that opens and shuts (the owner: "it can be distracting"). A kick lights what is near the crater
float FAR_;                                                          // the fire's light as the sky and the sea have it (NOW, but calmer over the open lake)
float STANDS, FOUNT, HEAT, NOW, CLOCK, LOWS, HIGHS, KIND;            // the memory; how loud the basses and the highest notes are; which kind of eruption this one is
vec3 EYEAT;

float within(){ return u_time - u_dt * round(u_time / u_dt); }       // this sub-sample's moment in its frame, seconds
float dropAge(){ return u_drop_age + within(); }

// No two drops are alike. The first throws highest, the second widest, the third both and the most; then again from the first.
float kindOf(float drops){ return mod(max(floor(drops) - 1.0, 0.0), 3.0); }
void wound(float since);
void wells(float bass);
float overLake(float now);
vec3 standsAt(float w){                                              // the mountain stands at one side when the song begins; we go along the shore ever so slowly, and a little nearer
    float s = sat(w / max(u_dur, 1.0));
    return vec3(1.05 * cos(PI * s) + 0.05 * sin(0.041 * w + 2.0), EYE + 0.04 * sin(0.037 * w + 1.0), 0.85 * smoothstep(0.0, 1.0, s) - 0.30);
}
void setup(){
    FLIP = u_seed < 0.5 ? 1.0 : -1.0;
    vec4 m = texelFetch(u_sim, ivec2(0, 0), 0), k = texelFetch(u_sim, ivec2(1, 0), 0);
    STANDS = m.x; FOUNT = m.z; HEAT = m.w; NOW = k.x / (1.0 + 0.32 * k.x); CALM = k.y; SLOW_NOW = k.w; CLOCK = k.z + within() * (0.80 + 0.25 * m.x);
    wound(u_drops.y + within());
    LOWS = texelFetch(u_sim, ivec2(8, 38), 0).x; HIGHS = texelFetch(u_sim, ivec2(136, 38), 0).x; wells(LOWS); KIND = kindOf(m.y); FAR_ = NOW; NOW = overLake(NOW);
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
// The same hue with the white taken out of it, when the colours are pale: a cover of pale violet makes pale lava, and bright as that is it would look like milk. What is all but white stays so, and orange is as it is.
vec3 rich(vec3 c){
    vec2 a = vec2(min(C_MID.r, min(C_MID.g, C_MID.b)), max(C_MID.r, max(C_MID.g, C_MID.b))), b = vec2(min(c.r, min(c.g, c.b)), max(c.r, max(c.g, c.b)) + 1e-5);
    float white = 1.05 * smoothstep(0.06, 0.20, a.x / max(a.y, 1e-3)) * (1.0 - b.x / b.y) * b.x;
    return (c - white) * b.y / (b.y - white);
}
vec3 night(){ return dye(mix(C_LOW, C_BG, 0.15) + 0.004); }
// The moon is the cover, and its light has the cover's colour. But a song may be given colours of its own that the cover has not (real volcano colours for a violet one): then the night has those, or its violet would
// lie on the rock and the ash all the same.
vec3 moonlight(){ return dye(mix(pow(textureLod(u_art, vec2(0.5), 20.0).rgb, vec3(2.2)) * u_has_art + 0.02, C_LOW, mix(0.36, 1.0, u_strange)) + 0.05); }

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
const int CELLS = 130, ACROSS = 10, PIECES = 8192, FAULTS = 340, HALF = 116;
const int AT_PLATE = 3, AT_BLOCK = 5, AT_FAULT = 7, AT_PIECE = 9, AT_SIZE = 25, AT_CRACK = 41;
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
// The last of it comes down half a minute later, but always before the next main drop: else it would have to vanish then.
float whenOf(int g, int b){ float s = told(1, g)[b], t = told(2, g)[b]; return s <= WAS ? -1e3 : s > IS ? 1e3 : min(t, 2.2 + (t - 2.2) * sat((SINCE + AHEAD - 3.0) / 25.0)) + 0.10 * float(b) - LEAST; }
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

// The lava that the breaks lay bare. POOL: where it wells up, in u, and how wide it is; LEVEL: how high it is lifted now. It is thick, so it lies in a swelling, and it runs out where its
// rim is low (flows, in the simulation).
vec3 POOL; float LEVEL, HURT, MELT;                                  // (HURT: the damage, as the lava has followed it so far. MELT: how deep it lies over the rock at the place asked for last)
float vent(float damage){ return damage < 1.0 ? mix(TOP - 0.16, 5.72, damage) : damage < 2.0 ? mix(5.72, 5.50, damage - 1.0) : mix(5.50, 5.00, damage - 2.0); }          // how high the vent is, after so much damage
vec2 pool_(float d){ return d < 1.0 ? mix(vec2(0.0), vec2(-0.03, 0.22), d) : mix(vec2(-0.03, 0.22), vec2(-0.30, 0.56), smoothstep(1.0, 3.0, d)); }
// Where things leave the crater: its mouth, after so much damage. What flies keeps the mouth it came from (ORIGIN); ORG is the one of now, LOW how much lower it is than it was.
vec3 ORIGIN, ORG; float LOW;
vec3 mouth(float d){ vec2 p = pool_(d); return vec3(p.x, vent(d), -p.y / OVAL.y); }
float hurtAt(float ago){ return ago > SINCE ? WAS : mix(WAS, IS, smoothstep(0.0, 3.2, SINCE - ago)); }          // the damage that long ago (no farther back than the last main drop but one)
float BEATEN(){ return KICK * (0.35 + 0.65 * u_big); }
// Where the lava stands: it follows the damage in a few seconds, and the basses lift it.
vec3 poolOf(float d){ return vec3(pool_(d), 0.24 + 0.175 * d + 0.25 * smoothstep(2.0, 3.0, d)); }
void wells(float bass){
    float d = HURT = mix(WAS, IS, smoothstep(0.0, 3.2, SINCE));
    POOL = poolOf(d);
    LEVEL = 0.03 + 0.050 * bass;
    ORIGIN = ORG = mouth(d); LOW = TOP - 0.16 - ORG.y;
}
// Once the pool is open there is no hole any more that a fountain could stand in: the lake itself erupts, over its whole width. At a kick gas comes up under it in four places side by side, other ones each
// time. There the lava swells into domes, quickly; their skin tears and the fire shows; they burst, and what they held flies off in rags and sparks; and the lake falls back heavily before the next beat,
// while a ring runs out to the rim and slops over it. Between the kicks the basses hold the whole level up. All of this follows from a kick's moment, its number and its weight and from nothing else, so
// the ground, its glow, the rags and the sparks tell of the same places.
const float HEEDS = 0.04;                                            // a lighter kick does not stir the lake
const float WAITS = 0.6;                                             // so long a clot of the lake waits for the next kick to go with, seconds; then it leaves by itself
const float BURSTS = 0.045;                                          // a dome stands for so long before it bursts
const int SPOUTS = 4, KEPT = 4;                                      // places a kick; kicks that still stir the lake
float lakes(float d){ return smoothstep(1.10, 2.00, d); }            // how much of a lake there is after so much damage: at the first break it is a hole, and one fountain stands over it
float stands(vec2 v, float d){                                       // how high the lava stands at v while nothing stirs it
    vec3 bed = floors(v), pool = poolOf(d);
    return (d < 2.0 ? mix(bed.x, bed.y, sat(d - 1.0)) : mix(bed.y, bed.z, d - 2.0)) + 0.055 + 0.17 * (1.0 - min(dot((v - pool.xy) / vec2(1.0, 1.15), (v - pool.xy) / vec2(1.0, 1.15)) / sq(pool.z), 1.3));
}
float overLake(float now){ float x = texelFetch(u_sim, ivec2(17 + KEPT, 0), 0).x; return mix(now, x / (1.0 + 0.32 * x), lakes(HURT)); }          // the fire's light: over the lake it hangs on the kicks more than on the loudness
int mainOf(float who){ return hash11(who + 311.0) < 0.5 ? 1 : 2; }   // the largest of a kick's four places: now left of the middle, now right of it
// Place j of kick `who`: xy where it is (u), z how wide, w how hard it throws, 1 the hardest.
vec4 spout(float who, int j, vec3 pool, float heavy){
    vec3 h = hash33(vec3(who, 201.0 + float(j), 7.0));
    float most = j == mainOf(who) ? 1.0 : 0.0;
    return vec4(pool.xy + pool.z * vec2(0.37 * (float(j) - 1.5) - 0.05 + 0.20 * (h.x - 0.5), 0.10 + 0.70 * (h.y - 0.5)), pool.z * (0.15 + 0.10 * h.z + 0.10 * most) * (0.45 + 0.55 * heavy), mix(0.12 + 0.60 * h.z * h.z, 1.0, most));
}
float domeOf(vec3 pool, float heavy, float w){ return 0.245 * pow(pool.z, 0.6) * heavy * (0.30 + 0.70 * w); }          // how high its dome swells
float lagOf(float who, int j){ return j == mainOf(who) ? 0.0 : 0.015 + 0.105 * hash21(vec2(who, 231.0 + float(j))); }          // (they do not go all at once)
// The lake now (stirs() says it, for the picture only: in the simulation and for what lands on it, it lies still).
int DOMES = 0, RINGS = 0;
vec4 DOME_[SPOUTS * KEPT], FLING_[SPOUTS * KEPT], RING_[KEPT];       // where, how wide, how high it stands now; how long ago it burst, how far that has carried what it threw by now (for each unit a second), how fast the fastest was, its own number; where, how far out the ring is, how high
float FROM_[SPOUTS * KEPT];                                          // how high the rags start: the top of the dome that burst
float OPEN_[SPOUTS * KEPT], FLARE = 0.0, SOARS = 0.0, BREATH = 0.0;  // how much of the fire shows; that of all of them; how high the rags fly at the most; how high the basses hold the lake (0..1)
float opened(float a, float w, float heavy){ return smoothstep(0.030, 0.085, a) * exp(-max(a - 0.085, 0.0) / 0.24) * (0.45 + 0.55 * w) * sat(0.25 + heavy); }          // how much of the fire a dome shows, so long after it began to swell
float swells(float a){ return a <= 0.0 ? 0.0 : (1.0 - exp(-pow(a / 0.030, 1.3))) * (1.18 * exp(-pow(a / 0.26, 2.2)) - 0.18 * bell((a - 0.46) / 0.17)); }          // up within four frames, down like a weight, a little too far, and level again
void stirs(vec2 p){                                                  // (p: the place in the picture. Only what is near the lake, or its mirror image, needs to know)
    FLARE = texelFetch(u_sim, ivec2(17 + KEPT, 0), 0).y;
    if(IS <= 0.0) return;
    vec3 c = vec3(AT.x, 0.0, AT.z) + ORG - EYEAT;
    vec2 by_ = (vec2(p.x * FLIP, abs(p.y - HZ)) - c.xy / c.z * FOC) * c.z / FOC;
    if(abs(by_.x) > POOL.z + 0.75 || by_.y < -1.1 || by_.y > 2.6) return;
    BREATH = sat(texelFetch(u_sim, ivec2(16 + KEPT, 0), 0).x);
    LEVEL = 0.005 + 0.150 * BREATH;
    for(int k = 0; k < KEPT + NIL; k++){
        vec4 b = texelFetch(u_sim, ivec2(16 + k, 0), 0);             // a kick: when, its number, how heavy, how much of a drop it was; and the damage then
        float a = u_time - b.x, d = texelFetch(u_sim1, ivec2(16 + k, 0), 0).x;
        if(a < 0.0 || a > 1.5 || b.z < 0.01 || d <= 0.0) continue;
        vec3 pool = poolOf(d);
        for(int j = 0; j < SPOUTS + NIL; j++){
            vec4 s = spout(b.y, j, pool, b.z);
            float a_ = a - lagOf(b.y, j), f = a_ - BURSTS;
            if(a_ <= 0.0) continue;
            DOME_[DOMES] = vec4(s.xyz, domeOf(pool, b.z, s.w) * swells(a_));
            FROM_[DOMES] = stands(s.xy, d) + 0.70 * domeOf(pool, b.z, s.w);
            OPEN_[DOMES] = opened(a_, s.w, b.z);
            float high = pow(pool.z, 0.5) * (0.05 + b.z * b.z * (0.65 + 1.25 * min(b.w, 1.4))) * s.w, fast = sqrt(2.0 * WEIGHT * high), go = f + 0.15 * (1.0 - exp(-max(f, 0.0) / 0.075));
            FLING_[DOMES] = vec4(f, go, fast, b.y + 0.37 * float(j));
            SOARS = max(SOARS, FROM_[DOMES] + (f > 0.0 && f < 1.25 ? 1.15 * fast * go - 0.5 * WEIGHT * f * f : 0.0) - ORG.y);
            DOMES++;
        }
        vec4 s = spout(b.y, mainOf(b.y), pool, b.z);
        RING_[RINGS++] = vec4(s.xy, 0.5 * s.z + 1.55 * a, 0.050 * b.z * pow(pool.z, 0.6) * smoothstep(0.03, 0.12, a) * exp(-a / 0.42));
    }
}
// Where a ray goes into the first burst and out of the last (in after out: it meets none). o: from the crater's lip.
vec2 burstsOn(vec3 o, vec3 rd){
    vec2 way = vec2(1e9, -1e9), d = vec2(rd.x, OVAL.y * rd.z);
    for(int n = 0; n < DOMES + NIL; n++){
        vec4 f = FLING_[n];
        if(f.x <= 0.0 || f.x > 1.25) continue;
        float R = 1.1 * (0.80 * DOME_[n].z + 0.40 * f.z * f.y), top = FROM_[n] - TOP + 1.25 * f.z * f.y - 0.5 * WEIGHT * f.x * f.x, low = FROM_[n] - TOP - 0.5 * WEIGHT * f.x * f.x - 0.05;
        vec2 e = vec2(o.x, OVAL.y * o.z) - vec2(DOME_[n].x, -DOME_[n].y);
        float a = dot(d, d), b = dot(e, d), h = b * b - a * (dot(e, e) - R * R);
        if(h <= 0.0) continue;
        vec2 w = (vec2(-1.0, 1.0) * sqrt(h) - b) / a, y = o.y + rd.y * w;
        if(max(y.x, y.y) < low || min(y.x, y.y) > top) continue;
        way = vec2(min(way.x, w.x), max(way.y, w.y));
    }
    return way;
}
float SWOLL = 0.0, CREST = 0.0;                                      // at the place asked for last: how far the lava is lifted there, and how much of the ring is there
float heave(vec2 v){
    float up = 0.0; SWOLL = 0.0; CREST = 0.0;
    for(int k = 0; k < DOMES; k++){ vec2 e = (v - DOME_[k].xy) / DOME_[k].z; float d = max(1.0 - 0.72 * dot(e, e), 0.0); up += DOME_[k].w * d * d * (3.0 - 2.0 * d); }
    SWOLL = up;
    for(int k = 0; k < RINGS; k++){ float e = bell((length((v - RING_[k].xy) / vec2(1.0, 1.10)) - RING_[k].z) / 0.105); up += RING_[k].w * e; CREST += RING_[k].w * e; }
    return up;
}
// What the breaks have taken is kept as a map (rows 91 to 206 of the simulation, in two halves side by side): the ground is asked for a hundred times a pixel. Of a place, field 0: x the height
// of the broken floor, times y: 1 where the rock is gone; z how far the nearest weak line is, w how strong the rock is. Field 1: x, y the same before the last main drop, z how much the edge
// of what still stands has crumbled.
const vec2 LOW_U = vec2(-2.5, -1.4), SIZE_U = vec2(4.0, 5.1), CELLS_U = vec2(256.0, 231.0);
bool BEFORE = false;                                                 // (true: ask for the ground as it was before the last main drop)
vec4 mapped(vec2 g, out vec4 b){
    g = clamp(g * CELLS_U, vec2(0.5), CELLS_U - 0.5);
    if(g.y > 115.5) g += vec2(256.0, -115.0);
    g = (g + vec2(0.0, 91.0)) * u_sim_size.zw;
    b = textureLod(u_sim1, g, 0.0);
    return textureLod(u_sim, g, 0.0);
}
// The lava that runs (flows(), in the simulation): a grid over the front of the mountain, square in P, from behind the lake to the sea and a little way into it. Its first half: how high the rock is, how thick the lava on it,
// how hot, how long ago it came there; how fast it goes (x, z), how the lake's rim wanders there, how thick the lava was over the last second or two. The second: where its skin was, twice, each taken up anew in turn; how
// old that is, how much light falls on the ground there.
const int SEA_AT = 331, PLUME_AT = 332, SURF_AT = 334, FLOW_AT = 335, FLOW_ROWS = 532;
const vec2 FLOW_LOW = vec2(-4.08, -7.56), FLOW_CELLS = vec2(512.0, 532.0);
const float FLOW_CELL = 0.015;
const float ANEW = 5.2;                                              // seconds: so long its skin is carried along before it is taken up anew
float lower(float z){ return smoothstep(-2.2, -3.2, z); }                 // how far down one is where the mountain has grown gentle (z as in P)
float eases(float z){ return lower(z) + smoothstep(-5.3, -6.3, z); }                              // the same, and up to 2 where it is nearly flat before the sea
const float RIDES = 0.31;                                            // how fast its skin goes at the most, units a second (the owner, of the tenth draft, where it was twice that: "slow down the lava flows about 50%")
bool BARE = false;                                                   // (true: ask for the rock alone, as it lies there without the pressure under it)
float WANDERS;                                                       // how the lake's rim wanders at the place asked for last
vec4 smoothly(vec2 g, int half_, int field);
bool onFlow(vec2 P, out vec2 g){ g = (P - FLOW_LOW) / FLOW_CELL; return all(greaterThan(g, vec2(1.0))) && all(lessThan(g, FLOW_CELLS - 1.0)); }
vec2 rides(vec2 v){ float s = length(v); return v / max(s, 1e-5) * RIDES * (1.0 - exp(-7.5 * s)) * smoothstep(0.004, 0.030, s); }          // how fast its skin goes: the mass under it is slower, the more the deeper it lies
vec2 flowAt(vec2 g, int half_){ return (g + vec2(0.0, float(FLOW_AT + half_ * FLOW_ROWS))) * u_sim_size.zw; }
float ASK = -1e3, RILL, FINE, CUT, EDGE, WEAK;                                        // how high the one who asks stands; how deep in a gully the place lies; how rough it is there; how much rock is gone there;
                                                                     // how far the nearest weak line is; how strong the cell is
// The lake has a rim of its own making, where what it spills has frozen. That is low in a few places, and through three of them it has melted itself a way out, left, right and toward us. x: how high the rim stands at u;
// y: how high the bed of such a way lies there, z: how far one is in it (0..1).
float lying(vec2 v, float d){ vec3 bed = floors(v); return d < 2.0 ? mix(bed.x, bed.y, sat(d - 1.0)) : mix(bed.y, bed.z, d - 2.0); }          // the floor under the lake, after so much damage
float round_(vec2 v, vec3 pool, float wanders){ return length((v - pool.xy) / vec2(1.0, 1.15)) / pool.z + wanders; }          // how far out from the lake's middle, 1 at its rim
vec3 banked(vec2 v, float wanders){
    float d = SINCE < 0.5 && WAS > 0.0 ? WAS : IS, grown = SINCE < 0.5 ? 1.0 - SINCE / 0.5 : smoothstep(1.5, 7.0, SINCE);          // (the one before goes with the rock, the next one takes its time)
    vec3 pool = poolOf(d);
    float p = round_(v, pool, wanders);
    if(p < 0.70 || p > 2.6 || grown <= 0.0) return vec3(-9.0, 9.0, 0.0);
    float a = atan(v.x - pool.x, v.y - pool.y), gap = tnoise(vec3(2.7 * cos(a), 2.7 * sin(a), 5.0 + 13.0 * u_seed + d)), way = 0.0;
    for(int j = 0; j < 3; j++) way = max(way, bell((a + 0.85 - 0.85 * float(j) - 0.40 * (hash21(vec2(j, 191.0 + d)) - 0.5) + 0.35 * (wanders + 0.02)) / (0.10 + 0.05 * pool.z)));
    return vec3(lying(v, d) + mix(-0.05, 0.12, smoothstep(0.38, 0.60, gap * (1.0 - way))) * grown - 1.1 * pool.z * abs(p - 1.0), lying(v, d) - 0.030, grown * smoothstep(0.25, 0.80, way) * smoothstep(0.80, 0.95, p));
}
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
    float lift = 0.0;
    if(!BARE && SWELL > 1e-3) lift += SWELL * dome(u, lastOf(NEXT));   // the flank swells before it bursts
    if(!BARE && SANK > 1e-3) lift += SANK * dome(u, lastOf(IS));
    h += lift;
    CUT = 0.0; EDGE = 9.0; WEAK = 9.0; MELT = 0.0;
    WANDERS = 0.30 * (v_.g - 0.45) + 0.16 * (w.a - 0.5);
    if(NEXT > 0.0 && all(greaterThan(g, vec2(0.0))) && all(lessThan(g, vec2(1.0)))){
        vec4 m1, m = mapped(g, m1);
        EDGE = m.z; WEAK = m.w;
        if(BEFORE) m = m1; else if(m.y < 0.5) h -= m1.z / (1.0 - m.y);     // (shared out over what stands: else a blade as thin as a hair is left along every edge)
        if(m.y > 0.5){ float low = m.x / m.y; CUT = max(h - low, 0.0); CUT *= smoothstep(0.02, 0.13, CUT); h -= CUT; }          // (where it takes next to nothing the old ground stays: else a ledge as high as a man runs across the slope)
        if(IS > 0.0){ vec3 k = banked(u, WANDERS); if(m.y > 0.5) h = max(h, k.x); float cut2 = max(h - k.y, 0.0) * k.z; h -= cut2; CUT += cut2; }
    }
    float shore = P.y + AT.z - coast(P.x + AT.x);                    // and the sea begins
    float foot = shore * (0.24 + 0.75 * smoothstep(0.3, 3.2, shore)) + 0.030 * smoothstep(0.0, 0.12, shore) - 0.012, k = 0.45 * smoothstep(0.5, 2.6, shore);
    if(shore < 7.0 && k > 0.0){                                      // the land rises from the shore in low hills, and they run into the slope without an edge
        foot += k * (0.95 * (w.g - 0.44) + 0.55 * (v_.g - 0.45) + 0.50 * (0.45 - g2 * g2) + 0.30 * (FINE - 0.5));
        float x_ = max(k - abs(h - foot), 0.0) / k;
        h = min(h, foot) - 0.25 * k * x_ * x_;
    } else h = min(h, foot);
    if(IS > 0.0 && !BARE && !BEFORE){                                // the lava on it, the lake's and what runs out of that
        vec2 g_;
        if(onFlow(P, g_)){
            vec4 l = textureLod(u_sim, flowAt(g_, 0), 0.0);
#ifdef WF_VERTEX
            l.y = textureLod(u_sim1, flowAt(g_, 0), 0.0).w;
#endif
            l.y -= 0.008 * sat(1.6 * v_.r + 1.2 * FINE - 0.75) * smoothstep(0.040, 0.012, l.y);          // (its edge is not as smooth as the grid)
            if(l.y > 0.0015){
                float bed = max(mix(h, l.x + lift, smoothstep(0.010, 0.040, l.y)), h - 0.06), top = bed + l.y;          // (thin it follows the rock, thick it is smooth, and nothing small stands out of it)
                if(l.x + lift - h <= 0.030 + 0.050 * lower(P.y) && l.x + lift - h > -0.075) h = min(h, bed);
                else {                                              // (at a wall only the cells that hold any say how high it stands: it lies level against that, and does not climb it)
                    vec2 i = floor(g_ - 0.5), f = g_ - 0.5 - i;
                    float sum = 0.0, all = 1e-5, most = 0.0;
                    for(int k = 0; k < 4 + NIL; k++){ ivec2 o = ivec2(k % 2, k / 2); vec4 e = texelFetch(u_sim, ivec2(i) + o + ivec2(0, FLOW_AT), 0); float w = (o.x == 0 ? 1.0 - f.x : f.x) * (o.y == 0 ? 1.0 - f.y : f.y) * smoothstep(0.001, 0.006, e.y); sum += w * (e.x + e.y); all += w; most = max(most, e.y); }
                    top = min(sum / all + lift, h + most);
                }
                top += heave(u) * smoothstep(0.03, 0.10, l.y);
                MELT = max(top - h, 0.0);
                h = max(h, top);
            }
        }
    }
    return h;
}

float town(float X){ return 0.26 + 0.70 * bell((X - 2.9) / 0.85) + 0.60 * bell((X + 3.7) / 0.55); }                          // how many houses there are at a place of the shore
vec3 lamplight(float h){ return mix(vec3(1.0, 0.62, 0.28), vec3(1.0, 0.86, 0.66), h); }

float pitchAt(float X){ return held(vec2((0.5 + (BANDS - 1.0) * sat((X * FLIP + 5.2) / 10.4)) * u_sim_size.z, 38.5 * u_sim_size.w)).x; }          // how loud the pitch of a place on the shore is: bass on the left, the highest on the right
vec2 waveOn(float s){ return held(vec2((0.5 + (WAVE - 1.0) * sat(s)) * u_sim_size.z, 37.5 * u_sim_size.w)).xz; }
float loudAt(float ago){ float x = max(u_time - ago, 0.0) * TICKS, i = floor(x); return mix(texelFetch(u_sim1, ivec2(int(mod(i, SLOTS)), 1), 0).y, texelFetch(u_sim1, ivec2(int(mod(i + 1.0, SLOTS)), 1), 0).y, x - i); }

// ---- SURF: what is known of it in every stage. Row SURF_AT: from 0 on the blasts at the mouths, SPITS that a kick sets off and LESSER that come by themselves (a: where, as in P, x and z; when; how high it throws. b: its number, which way it leans along
// the shore, how hot, how high the ground is there); SPIT_LIST the last kick's number, the cell the next great one takes, when the next lesser one comes, its cell (b.x: how many of those there were); MOUTHS how much goes into the sea in all, from where to
// where, the most at one place (b: from where to where anything burns at the shore); from CATCH_AT on what the lava has set alight, HOMES houses, then trees (a: where, when; b: how long it burns, how large it is, 0, its number); from LAMP_AT on field a when
// the lava came to each of the town's lamps, four a cell (0: it has not), field b the light along the shore, a cell each two columns of the grid: of what goes into the sea, of what burns, of the blasts
const int SPITS = 14, SPIT = 330, LESSER = 18, LESS = 90, HOMES = 12, CATCHES = 20, CATCH = 138;
const int SPIT_LIST = 64, MOUTHS = 65, CATCH_AT = 96, LAMP_AT = 128, LAMPS = 126 + 294 + 640, GLOWS = 256;
float much_(float flux){ return 1.0 - exp(-flux / 0.0022); }          // how much of a mouth it is, 0..1
vec3 glowAt(float X){ return held1(vec2((float(LAMP_AT) + clamp((X - FLOW_LOW.x) / (2.0 * FLOW_CELL), 0.5, float(GLOWS) - 0.5)) * u_sim_size.z, (float(SURF_AT) + 0.5) * u_sim_size.w)).xyz; }
// Lamp `house` of the town: where it stands (as in P, on the plan), and its chances. false: there is none
bool lampAt(int house, out vec3 P, out vec3 h, out vec3 g){
    int k = house < 126 ? 0 : house < 420 ? 1 : 2;
    float N = k == 0 ? 9.0 : k == 1 ? 21.0 : 45.0, i = float(house - (k == 0 ? 63 : k == 1 ? 126 + 147 : 420 + 320));
    h = hash33(vec3(i, 95.0, k)); g = hash33(vec3(i, 96.0, k));
    float X = (i + 0.2 + 0.6 * h.x) / N, up = k < 2 ? 0.035 + 0.05 * g.x : 0.07 + 0.55 * g.x * g.x * g.x;
    P = vec3(X - AT.x, 0.0, coast(X) + up - AT.z);
    return h.z <= (k < 2 ? 0.70 : 0.55) * town(X);
}
// How much of it shines: none any more once the lava has come to it
float lampOn(int house){
    if(house < 0 || house >= LAMPS) return 0.0;
    float gone = texelFetch(u_sim, ivec2(LAMP_AT + (house >> 2), SURF_AT), 0)[house & 3];
    return gone > 0.0 ? smoothstep(0.45, 0.0, u_time - gone) : 1.0;
}
// How strong the thing that lies in cell s of CATCHES burns now. a, b: its cell
float catches(int s, out vec4 a, out vec4 b){
    a = texelFetch(u_sim, ivec2(CATCH_AT + s, SURF_AT), 0); b = texelFetch(u_sim1, ivec2(CATCH_AT + s, SURF_AT), 0);
    float ago = u_time - a.w;
    return ago <= 0.0 || ago >= b.x ? 0.0 : smoothstep(0.0, 0.9, ago) * smoothstep(0.0, 2.5, b.x - ago) * b.y;
}
// ---- SURF end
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
float load(float y){ return texelFetch(u_sim1, ivec2(int(mod(floor((CLOCK - ageAt(y)) / BORN), SLOTS)), 2), 0).x - 2.0 * floor(0.5 * texelFetch(u_sim1, ivec2(int(mod(floor((CLOCK - ageAt(y)) / BORN), SLOTS)), 2), 0).x); }                  // how strong the eruption was that sent up the ash at that height

// ---- the rocks. Every piece is a solid whose faces are its neighbours' own (engine\core\src\volcano.rs), so all of them together are exactly what is missing, and closed until they part. A
// place in the rock that break b takes out of cell g is u and s, how far it is from the new ground up to the old one: home() says where that is.
//   1  The pressure throws the first plates open, on the drop's own frame: whole leaves of the mountain, its skin on them, turn over their outer edge.
//   2  A few tenths of a second later they part into blocks, and each goes on as fast as its place in the leaf went. The wall round them has lost its hold, leans over and comes down after them.
//   3  A block comes apart piece by piece on its way, or all at once where it strikes; some are great stones, and lose only chips. All bounce, roll and lie, or go into the lava or the sea.
// From the moment it is loose nothing holds a stone back: it slows only by its weight, turns over, falls faster and faster, and lands. Nothing stops, jumps or goes out in the air.
// Rows of the simulation, sixteen each: ROCKS (where; what it does: 1 with its plate, 2 with its block, 3 by itself, a half more: it lies; 4 its block sinks in the sea, 4.5 it does, 5 gone. How fast; when its plate
// went), LIES (how it lies, a quaternion; how it turns; when it left its block), BLOWS (where and when it last struck hard; how hard, 0 rock 1 water 2 lava, when it last touched the ground, its size
// against what the table says). PUFFS the soft smoke, two rows; SPLASH in row 40; then the map of the ground and that of the cracks.
const int EACH = 16, ROCKS = 41, LIES = 57, BLOWS = 73, PUFFS = 89, MAP = 91, CRACKS = 207, SPLASH = 40;
const int AT_TRAIL = 288, TRAILS = 16, LINKS = 8, JETTED = 40;                     // (the stones of each break that draw a trail: in the table's first row, 32 places a break; the puffs of a trail)
const int BURST = JETTED + TRAILS * LINKS, RAISED = 168, MIST = 136;                 // puffs out of the breaking rock (jets out of the cracks, then trails), those raised by what strikes and rolls, those over the sea where something fell in
// Past the map of the cracks: SPLAT_AT what hot thing struck the slope last and left lava there, 64 cells (the first 32 the clots', then the stones'); CLOT_AT four rows for the clots of lava that fly; BRAND_AT three for the
// stones that burn; from FLOW_AT on the lava that runs.
const int SPLAT_AT = 323, CLOT_AT = 324, BRAND_AT = 328;
// The steam where lava goes into the sea, rows PLUME_AT and the next: RISEN puffs that carry it up, the first BRIEF of them soon gone, those up to MIDDLING a little later; then COUGHS out of a kick, eight to each, and
// HISSES where a stone that burns has gone into the bay, eight to each too. From TILE_AT on, in both rows, which of them stand before each tile of the picture's part that BOX_AT names (a bit a puff, 24 to a number), so that a look asks only for those; BOX_AT + 1 is that part as it is now.
const int BRIEF = 42, MIDDLING = 84, RISEN = 133, COUGHS = 32, HISSES = 24, TILE_AT = 192, TILED = 300, TILES_X = 40, TILES_Y = 15, BOX_AT = 510;
const float VENTS = 7.0;                                             // it comes out in so many places at the most, each for a dozen seconds
const int FAR_ONES = 13;                                             // so many stones fly as far as the sea; the table's first row says from its place 256 which piece is the heart of each
const int STEAM = 36, OTHERS = 23, WETS = 64;                        // so many splashes there can be in the bay at once, the great stones' cells first, then these others; from this cell on row 40 lists those still to be seen
// A stone as large as a house comes down out of the sky into the bay. At that size water does not stand in sheets: it is torn to spray at once, a white boiling mass that shoots out and up in blunt fingers, each its
// own way and as far as it likes, ragged, broader and thinner toward its head. By its weight alone (WEIGHT) each bends over, tears into curtains and falls; and out of the middle, when the hole has closed, surges
// a thick stem of it, higher than the fingers, slows, leans and falls into itself. who: the splash's own number. c: which way the finger goes, a unit vector; its head's speed, across, up, away from us.
float whose(vec4 s){ return floor(997.0 * fract(7.13 * s.z)); }
float fingers(float who, float high){ return floor(mix(6.0, 12.0, smoothstep(0.10, 0.40, high)) + 7.0 * hash11(who + 7.0)); }
vec3 finger(float f, float who, float high, vec2 way, out vec2 c){
    vec3 h = hash33(vec3(f, 163.0, who));
    float a = TAU * (f + 0.1 + 0.8 * h.x) / fingers(who, high);
    c = vec2(cos(a), sin(a));
    float up = sqrt(2.0 * WEIGHT * high * (0.34 + 0.92 * h.y * h.y) * (1.0 + 0.22 * dot(c, way)));
    vec2 out_ = up * (c * (0.17 + 0.24 * h.z + 0.24 * (1.0 - h.y)) + 0.11 * way);
    return vec3(out_.x, up, out_.y);
}
vec4 stem(float who, float high, vec2 way){                          // the column's head: its speed; w: how long after the strike it leaves
    vec3 h = hash33(vec3(1.0, 166.0, who));
    float up = sqrt(2.0 * WEIGHT * high * (1.25 + 0.40 * h.y));
    return vec4(up * (0.24 * (h.z - 0.5) - 0.05 * way.x), up, up * (0.24 * (h.x - 0.5) - 0.05 * way.y), (0.34 + 0.14 * h.x) * sqrt(2.0 * high / WEIGHT));
}
int puffsOf(float high, float t){ return high < 0.06 || t > 16.0 * sqrt(high / 0.55) ? 0 : high > 0.30 ? 9 : 3; }          // how many puffs of mist it has so long after
float whole(vec2 P){ float a = IS, b = NEXT, c = SWELL, d = SANK; IS = NEXT = SWELL = SANK = 0.0; float h = height(P, 0.0); IS = a; NEXT = b; SWELL = c; SANK = d; return h; }          // the mountain as it was in the beginning
int domeAt(float strong){ for(int d = 1; d < 9 + NIL; d++){ float k = stageOf(float(d)); if(strong <= k + 1e-3 || float(d) >= u_drops.z) return lastOf(k); } return 2; }                // (which swelling a cell has gone in)
vec3 home(vec2 u, float s, int g, int b){
    vec2 P = vec2(u.x, -u.y / OVAL.y);
    vec3 strong = told(1, g).xyz, f = floors(u);
    float top = whole(P) + dome(u, domeAt(strong[b]));
    for(int k = 0; k < b + NIL; k++) if(strong[k] < 8.0) top = min(top, f[k]);
    return vec3(P.x, mix(min(f[b], top), top, s), P.y);           // (where the old ground was lower than the new one there is nothing to take)
}
// What was crushed goes on crumbling once it has left its block, its corners first, a large piece more than a small one; the heart of a great stone does not. size: the piece's in the table, t: how long ago it left.
float worn(vec4 size, int kind, float t){ return kind > 0 && size.z < 0.5 ? 1.0 : mix(1.0, mix(0.72, 0.34, smoothstep(0.012, 0.045, size.x)) + 0.28 * size.w * size.w, smoothstep(0.0, 1.4, t)); }
// How hot the rock of a block was where it broke, 0 cold .. 1 all but molten: the nearer to the pressure and the deeper it lay the likelier, and a chance of its own, so that whole groups of stones burn and others stay black.
float warmth(vec4 B, int b){
    float near_ = exp(-length((B.xy - PRESSED[b]) / vec2(1.0, OVAL.y)) / 0.62), x = 0.41 + 0.95 * near_ + 0.40 * (0.5 - B.z) - hash21(floor(B.xy * 977.0));
    return 0.16 + 0.84 * smoothstep(-0.25, 0.50, x);
}
// How hot piece n is t seconds after its rock went: a pebble is black in ten seconds, a great stone glows for most of a minute, and no two of a heap go dark together. The great ones are those that lay in the fire.
float heatOf(int n, float t){
    vec4 size = told(AT_SIZE, n);
    int k = int(told(AT_PIECE, n).w + 0.5);
    vec4 how = told(AT_BLOCK + 1, k);
    float hot = warmth(told(AT_BLOCK, k), int(how.w + 0.5) / CELLS);
    bool heart = how.y > 0.5 && size.z < 0.5;
    if(heart) hot = max(hot, how.y > 1.5 ? 0.92 : 0.50);
    return hot * exp(-max(t, 0.0) / ((11.0 + 380.0 * size.x) * (heart ? 1.0 : 0.45 + 1.0 * hash21(vec2(n, 119.0)))));
}
// The stones that trail fire: the largest and hottest of a break, LISTED of them, told one after another in the last second before it (row BRAND_AT, a cell each. a: its piece, how hot it was, how large, how it ranks; b.x: of which
// drop it is). Where each of them was at every APART of the last two seconds stands in the two rows after that, MARKS cells to a stone (a: where, when; b: how fast, what it did): so what has come off a stone left it where it was
// then, however often it has struck since. From HIT_AT on the last hard strikes of hot stones, BLOWN of them (a: where, when; b: how hard and hot, how hot, how large the stone; and BLOWN cells on a: how fast it went, whose).
const int LISTED = 72, MARKS = 14, HIT_AT = 128, BLOWN = 192;
const float APART = 0.16;
ivec2 pathCell(int n, int j){ int q = n * MARKS + j; return ivec2(q & 511, BRAND_AT + 1 + (q >> 9)); }
float burstFor(float much){ return 1.5 + 0.9 * min(much, 3.0); }          // seconds: so long the embers of a strike glow
vec3 turned(vec4 q, vec3 v){ return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
vec4 turns(vec4 q, vec3 w, float dt){ vec3 d = 0.5 * dt * w; return normalize(q + vec4(d * q.w + cross(d, q.xyz), -dot(d, q.xyz))); }
// How plate p has moved t seconds after it went: all of it has turned (q) over its hinge and gone by `to`; w and v, how fast. A leaf is thrown open by what is under it, at once and then a little
// faster while that has a hold on it; a part of the wall leans over by its own weight and slides. (It leans only a little: turned over its outer edge the inner one goes up, and once it parted that was thrown into
// the air, a second or two after the blast, by nothing.)
void lifted(int p, int b, float t, out vec4 q, out vec3 hinge, out vec3 to, out vec3 w, out vec3 v){
    vec4 a = told(AT_PLATE, p), k = told(AT_PLATE + 1, p);
    vec3 way = vec3(a.z, 0.0, -a.w), axis = vec3(-a.w, 0.0, -a.z);
    hinge = vec3(a.x, floors(vec2(a.x, a.y * OVAL.y))[b], -a.y);
    hinge.y = max(hinge.y, whole(hinge.xz) - told(AT_PLATE, 128 + p).x);          // (it turns over its own lower edge)
    t = max(t, 0.0);
    float ease = k.x > 0.0 ? 0.045 : 0.014, e = exp(-t / ease), run = t - ease * (1.0 - e);
    bool leaf = k.y < 0.5;
    float turn = leaf ? k.z * run * (1.0 + 0.5 * run) : 0.18 * k.z * t * t, far_ = leaf ? k.w * run * (1.0 + 0.5 * run) : 0.62 * k.w * t * t;
    vec3 dir = leaf ? normalize(vec3(0.60 * way.x, 1.0, (way.z > 0.0 ? 0.20 : 0.60) * way.z)) : 0.85 * way - vec3(0.0, 0.52, 0.0);
    q = vec4(axis * sin(0.5 * turn), cos(0.5 * turn));
    to = dir * far_;
    w = axis * (leaf ? k.z * (1.0 - e) * (1.0 + run) : 0.36 * k.z * t);
    v = dir * (leaf ? k.w * (1.0 - e) * (1.0 + run) : 1.24 * k.w * t);
}
// Where number n of the stones goes that fly as far as the sea, and how long that takes it: into the open water before us, wherever we shall be by then.
vec3 goal(int n, float leaves, out float lasts){
    vec3 h = hash33(vec3(n, 131, floor(97.0 * u_seed)));
    lasts = 7.8 + 1.8 * h.x;
    float far_ = mix(2.3, 3.8, h.y), side = mix(-0.60, 0.72, fract(h.z + 0.618 * float(n)));
    vec3 eye = standsAt(leaves + lasts);
    return vec3(eye.x + side / FOC * far_ - AT.x, 0.0, eye.z + far_ - AT.z);
}
// ---- CLOTS: what of the lava itself an explosion throws (the owner: "there should be actual Lava in the explosions"), for every stage. A rope of it flies in as many lumps as it will tear into (its beads), each by its
// weight alone from a speed of its own: so it grows longer by itself as its ends part, bends, thins between the lumps and tears there. All of that follows from its launch. The simulation keeps, in four rows from CLOT_AT:
// two with a cell a rope (when it left, 0: there is none, its number, how large it is: the radius of a ball of all of it, how many beads; from where, how flat it is, 1 round .. 6 a sheet. Then how fast it goes, and how slowly a skin grows on it;
// by how much faster its one end goes than its middle), and two with a cell a bead, the large ropes' and the small ones' (where it came down, and when, 0: not yet; which way the ground looks there, x and z, what it was, 0 rock 1 lava 2 the
// sea 3 deep in the rock behind a wall, and how fast it struck).
const int GREAT = 80, SMALL = 256, BEADS = 6, PAIR = 2, DROPLETS = 36, DROPLET = 12;             // (as many as there are tubes for: engine\core\src\volcano.rs); points that come off a large one, a small one
const float DOWN = 2.8;                                              // so long after it came down it is cold, and has sunk into what it lies on, seconds; the farther down the slope, the sooner
float stays(float y){ return DOWN * mix(0.12, 1.0, smoothstep(1.5, 3.3, y)); }
struct Rope { float when, who, big, beads, flat_, open_; vec3 from, v, apart; };
Rope rope(int i){
    vec4 a = texelFetch(u_sim, ivec2(i, CLOT_AT), 0), b = texelFetch(u_sim1, ivec2(i, CLOT_AT), 0);
    vec4 c = texelFetch(u_sim, ivec2(i, CLOT_AT + 1), 0);
    return Rope(a.x, a.y, a.z, a.w, b.w, c.w, b.xyz, c.xyz, texelFetch(u_sim1, ivec2(i, CLOT_AT + 1), 0).xyz);
}
ivec2 beadCell(int i, float k){ return i < GREAT ? ivec2(i * BEADS + int(k + 0.5), CLOT_AT + 2) : ivec2((i - GREAT) * PAIR + int(k + 0.5), CLOT_AT + 3); }
float along_(Rope r, float k){ return 2.0 * (k + 0.5) / r.beads - 1.0; }                     // where on the rope a bead is, -1..1
float ballOf(Rope r, float k){ float h = hash21(vec2(r.who, 311.0 + k)); return r.big * pow((0.30 + 1.9 * h * h) / (0.933 * r.beads), 0.33333); }          // how large it is: the radius of a ball of it
vec3 paceOf(Rope r, float k){                                        // (a rope bends once, more toward one end than the other, and its lumps do not lie evenly on it: it does not wave)
    float x = along_(r, k) + 0.90 * (hash21(vec2(r.who, 316.0 + k)) - 0.5) / r.beads;
    vec3 g = hash33(vec3(r.who, 313.0, 1.0)), v = r.v + r.apart * x + cross(r.apart, normalize(g - 0.4987)) * (0.85 * (x * x - 0.33) + 0.9 * (g.x - 0.5) * x * x * x);
    v.z = max(v.z, -0.16 - 0.32 * g.y);                              // (none comes nearer to us than the stones do, and none flies as far as the lower slopes: there it would be large, and the mountain small)
    float lasts = (v.y + sqrt(v.y * v.y + 2.0 * WEIGHT * max(r.from.y - 1.9, 0.0))) / WEIGHT, far_ = length((r.from.xz + v.xz * lasts) * OVAL);
    return vec3(v.x, v.y, v.z) * (far_ > 4.6 ? vec3(4.6 / far_, 1.0, 4.6 / far_) : vec3(1.0));
}
float gone_(float t){ return t + 0.09 * (1.0 - exp(-t / 0.075)); }      // (the gas that tore it off carries it on for a moment)
vec3 beadAt(Rope r, float k, float t){ return r.from + normalize(r.apart + 1e-5) * along_(r, k) * 0.7 * r.big + paceOf(r, k) * gone_(t) - vec3(0.0, 0.5 * WEIGHT * t * t, 0.0); }
float tears(Rope r, float k){                                        // when the neck before bead k has torn (the rope's ends never had one): at its own time, but always before the rope is a thread
    if(k < 0.5 || k > r.beads - 0.5) return 0.0;
    float long_ = (6.0 * r.big * pow(r.beads, 0.6667) - 1.4 * r.big) / (2.0 * length(r.apart) + 1e-4);          // (then there is six times as much rope to a lump as that is thick)
    return min(0.40 + 0.75 * hash21(vec2(r.who, 314.0 + k)), max(long_, 0.10) * (0.7 + 0.5 * hash21(vec2(r.who, 317.0 + k))));
}
// ---- CLOTS end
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
// The grid at g without a trace of its cells (a cubic B-spline, by four looks).
vec4 smoothly(vec2 g, int half_, int field){
    vec2 a = g - 0.5, i = floor(a), f = a - i, e = 1.0 - f, w0 = e * e * e / 6.0, w1 = 2.0 / 3.0 - 0.5 * f * f * (2.0 - f), w3 = f * f * f / 6.0, w2 = 1.0 - w0 - w1 - w3, s0 = w0 + w1, s1 = w2 + w3, p0 = i - 0.5 + w1 / s0, p1 = i + 1.5 + w3 / s1;
    vec4 sum = vec4(0.0);
    for(int k = 0; k < 4 + NIL; k++){ vec2 q = vec2(k % 2 == 0 ? p0.x : p1.x, k < 2 ? p0.y : p1.y), at = flowAt(q, half_); sum += (k % 2 == 0 ? s0.x : s1.x) * (k < 2 ? s0.y : s1.y) * (field == 0 ? textureLod(u_sim, at, 0.0) : textureLod(u_sim1, at, 0.0)); }
    return sum;
}
// The lava at P (v: the same in the crater's round measure), in the lake and wherever it runs: one skin, and it is carried along (skins()). Where it is fresh it is all fire; dark plates grow on it, the older the closer, and between
// them it glows; where it is torn along (at the lip, in a fall, at a channel's sides) they part again, and where it is thin and slow it is a dark bank. In the lake the basses lift it and tear the skin; a kick throws
// it open where its domes swell, and what bursts there is white for a moment and skins over again; its ring runs out as a line of torn skin; gas comes up in bubbles that burst; the melody lights the tears.
vec2 SKIN_;                                                          // where the place asked for last was when its skin was taken up
float LAVA_;                                                         // how much of what was asked for last is crust, on which light falls
vec3 magma(vec2 P, vec2 v, float px_){
    vec2 at; onFlow(P, at);
    vec4 l = textureLod(u_sim, flowAt(at, 0), 0.0), m = textureLod(u_sim1, flowAt(at, 0), 0.0), X = smoothly(at, 1, 0), Y = textureLod(u_sim1, flowAt(at, 1), 0.0);
    vec4 Xx = smoothly(at + vec2(1.0, 0.0), 1, 0) - X, Xy = smoothly(at + vec2(0.0, 1.0), 1, 0) - X;
    float r = length(v - POOL.xy), p = round_(v, POOL, m.z), in_ = smoothstep(1.06, 0.82, p), t = u_time, lake = lakes(HURT), fast = length(rides(m.xy)) * 0.62 / RIDES, surge = Y.z * (1.0 - in_) * mix(0.35, 1.0, smoothstep(1.00, 1.35, p)), lip = smoothstep(1.55, 1.00, p) * (1.0 - in_);
    float bass = mix(LOWS, BREATH, lake), hit = BEATEN() * (1.0 - 0.6 * lake), up = in_ * bell(length(v - POOL.xy - vec2(0.05, -0.10)) / (0.42 * POOL.z)) * (1.0 - 0.72 * lake), stir = sat(0.25 + 0.55 * u_level + 0.35 * STANDS);
    heave(v);
    float swoll = sat(SWOLL / 0.15), crest = sat(CREST / 0.030), burst = 0.0;
    vec4 warp = textureLod(u_billow, vec3(v * 0.9, 0.016 * t), 0.0), fine = textureLod(u_billow, vec3(v * 4.1, 0.3 + 0.03 * t), 0.0);
    for(int k = 0; k < DOMES; k++){ vec2 a = (v + 0.10 * (warp.ra - 0.45) + 0.05 * (fine.ga - 0.45) - DOME_[k].xy) / DOME_[k].z; burst += OPEN_[k] * exp(-1.7 * dot(a, a)); }
    burst = smoothstep(0.38, 0.66, burst + 0.50 * (fine.g - 0.50) + 0.25 * (warp.b - 0.5));          // (a hole with a torn edge, that closes from there)
    // the skin: how much of it has grown
    float grown = 1.0 - exp(-Y.x / mix(1.9, 4.62, smoothstep(0.45, 0.95, l.z))), tear = 0.0, cold = 0.0, all = 0.0, wool = 0.0;
    float quick = smoothstep(0.08, 0.42, fast), narrow = smoothstep(0.62, 0.16, l.z);
    vec2 along_ = m.xy / max(length(m.xy), 1e-4) * mix(0.25, 0.80, quick);          // (part of a cell, the way it goes)
    for(int k = 0; k < 2 + NIL; k++){                                // two pictures of it, each carried along, let go and taken up anew
        float c = t / ANEW + 0.5 * float(k), n = floor(c), f = c - n, w = smoothstep(0.15, 0.85, 1.0 - abs(2.0 * f - 1.0)) + 1e-3, salt = n + 17.0 * float(k);
        vec2 q = k == 0 ? X.xy : X.zw, qx = k == 0 ? Xx.xy : Xx.zw, qy = k == 0 ? Xy.xy : Xy.zw, step_ = (qx * along_.x + qy * along_.y);
        float squeezed = sqrt(max(dot(qx, qx), dot(qy, qy))) / FLOW_CELL, far_ = smoothstep(2.5, 7.0, squeezed), lod = 2.8 + log2(max(squeezed, 1.0)), streak = 0.0;          // (where it is sheared so much that its lines run together it is one tone)
        vec4 own = textureLod(u_billow, vec3(q * 1.7, 0.37 * salt), 1.0), own2 = vec4(0.0);
        for(int j = 0; j < 5 + NIL; j++) own2 += 0.2 * textureLod(u_billow, vec3((q + step_ * (float(j) - 2.0)) * 8.0, 0.37 * salt + 0.5), lod);          // (its grain is drawn out along the way it goes)
        streak = 0.5 + 2.1 * (0.6 * own2.g + 0.4 * own2.a - 0.47) + 0.5 * (own.g - 0.45);
        q += mix(0.016, 0.13, in_) * (own.ra - 0.45) + mix(0.010, 0.045, in_) * (own2.gb - 0.45);
        vec2 a = plates(q * 6.2, 3.0 + salt), b = plates(q * 17.0, 9.0 + salt);
        float some = 0.45 + 1.1 * smoothstep(0.30, 0.65, own.b), shut = smoothstep(0.32, 0.56, textureLod(u_billow, vec3(q * 3.1, 0.37 * salt + 0.8), 0.0).g), heals = mix(1.0, smoothstep(0.44, 0.68, warp.b + 0.16 * bass + 0.45 * swoll + 0.40 * crest), lake);          // (some tears stand wide open, others have all but healed; over the open lake whole stretches of the net have, and the basses open them)
        float open_ = some * (0.25 + 0.75 * heals), wide1 = (0.030 + 0.045 * bass + 0.050 * hit) * open_ + 0.022 * lake + 0.16 * up * stir + 0.050 * swoll + 0.040 * crest, one1 = smoothstep(wide1 + 0.045, 0.20 * wide1, a.x), two1 = smoothstep(0.45 * wide1 + 0.05, 0.0, b.x);
        // what runs: rafts of skin, long ones where it is quick; they close up into plates of all sizes, large ones here and small ones there, and some of the seams heal
        float raft = smoothstep(-0.07, 0.07, 0.28 + 0.56 * grown - 0.22 * quick * smoothstep(0.35, 0.80, l.z) - 0.35 * surge + 0.25 * narrow + 0.20 * lip + 0.22 * grown * smoothstep(0.35, 0.05, quick) - streak), wide2 = mix(0.10, 0.012, smoothstep(0.2, 0.95, grown)) * (0.4 + 0.9 * shut) * (1.0 - 0.55 * narrow), small_ = smoothstep(0.42, 0.60, own.a);
        float seams = max(smoothstep(wide2 + 0.035, 0.2 * wide2, a.x), small_ * smoothstep(wide2 + 0.05, 0.2 * wide2, b.x)) * (0.10 + 0.90 * shut) * mix(1.0, 0.45, narrow);
        tear += w * mix(mix(max(1.0 - raft, 0.85 * seams), 0.75 - 0.6 * grown, far_), mix(max(one1 * min(max(open_, 0.62 * lake) + swoll, 1.3), (0.22 + 0.45 * open_ * stir) * heals * two1), 0.25, far_), in_);
        cold += w * (a.y - 0.5); wool += w * streak; all += w;
    }
    tear /= all; cold /= all; wool = wool / all - 0.05;
    float ring = 0.0, tune = held(vec2((20.5 + 90.0 * fract(0.7 * v.x + 0.31 * warp.r)) * u_sim_size.z, 38.5 * u_sim_size.w)).x;
    if(lake < 1.0) for(int k = 0; k < 3; k++){ vec4 b = u_beats[k]; float a = b.x + within(); if(a < 1.6) ring += in_ * (1.0 - lake) * b.y * bell((r - 0.42 * a) / 0.050) * exp(-a / 0.5); }
    vec2 g = v * vec2(11.0, 8.0), c = floor(g);                      // bubbles: here and there one comes up, stands for a moment, and bursts
    float own = 0.6 * t + 7.0 * hash21(c), a = fract(own);
    vec3 h = hash33(vec3(c, floor(own)));
    float blow = h.z < 0.10 + 0.34 * bass * stir ? in_ * bell(length(fract(g) - 0.3 - 0.4 * h.xy) / (0.09 + 0.20 * a)) * exp(-3.2 * a) : 0.0;
    float heat = 0.10 + 0.06 * cold + 0.09 * (wool - 0.45) + (mix(0.47, 0.30, lake) + 0.07 * stir + mix(0.29, 0.20, lake) * tune + lake * (0.17 * bass - 0.04 + 0.10 * swoll + 0.18 * crest)) * tear + (0.08 + 0.26 * stir + 0.20 * bass) * up * (0.55 + 0.9 * (fine.g - 0.1)) + 0.24 * ring + 0.16 * crest + 0.55 * blow + 0.06 * NOW * stir;
    // what runs: the fire in it is as hot as the lava is there, and its skin cools within a second or two
    float fire = 0.24 + 0.46 * l.z - 0.14 * (1.0 - exp(-Y.x / 3.2)) + 0.08 * tune + 0.09 * smoothstep(0.20, 0.55, fast) + 0.18 * exp(-l.w / 2.4) + 0.36 * (wool - 0.45) + 0.24 * surge - 0.07 * lip - 0.075 * smoothstep(-3.8, -6.6, P.y), dull = 0.05 + 0.10 * l.z * l.z + 0.05 * cold + 0.07 * (wool - 0.45);
    heat = mix(mix(dull, fire, sat(tear)), heat, in_);
    heat = mix(heat, 0.97 + 0.55 * (fine.g - 0.45), burst);
    heat = clamp(heat, 0.03, 1.08);
    LAVA_ = 1.0 - smoothstep(0.12, 0.34, heat); SKIN_ = fract(t / ANEW) > 0.25 && fract(t / ANEW) < 0.75 ? X.xy : X.zw;
    return rich(molten(heat)) * (0.016 + mix(2.3, 1.75, lake * in_) * heat * heat) * mix(0.80 + 0.35 * NOW, 0.80 + 0.18 * NOW, lake * in_);
}
vec4 cracked(vec2 u){ vec2 g = clamp((u - LOW_U) / SIZE_U * CELLS_U, vec2(0.5), CELLS_U - 0.5); if(g.y > 115.5) g += vec2(256.0, -115.0); return textureLod(u_sim, (g + vec2(0.0, float(CRACKS))) * u_sim_size.zw, 0.0); }          // the map of the cracks
bool MOVED = false;                                                  // true: this skin is on a plate or a stone. NOWAT: where that is now; TURNED: how it is turned; GONE_: how long ago it went
vec3 NOWAT;
vec4 TURNED;
float GONE_;
vec3 rock(vec3 P, vec3 rd, float t, float px){
    vec2 q = P.xz - AT.xz, e_ = q * OVAL;
    float r = length(e_), s = max(0.0042, 0.75 * px * t), i, x = gully(e_, r, i), H[7], h, rill, fine, cut_, edge, weak, melt, wall = 0.0;
    ASK = -1e3;
    for(int k = 0; k < (wall > 0.0 ? 7 : 3) + NIL; k++){             // the height here, beside here, and for a wall farther to all sides
        H[k] = height(q + (k == 0 ? vec2(0.0) : k == 1 ? vec2(s, 0.0) : k == 2 ? vec2(0.0, s) : k == 3 ? vec2(0.07, 0.0) : k == 4 ? vec2(-0.07, 0.0) : k == 5 ? vec2(0.0, 0.07) : vec2(0.0, -0.07)), k < 3 ? 1.0 : 0.0);
        if(k == 0){
            h = H[0]; rill = RILL; fine = FINE; cut_ = CUT; edge = EDGE; weak = WEAK; melt = MELT;
            wall = IS > 0.0 && r < 3.4 ? smoothstep(0.015, 0.07, h - P.y) : 0.0;        // broken rock stands upright in places: there the ray has met a wall, below the ground above it
        }
    }
    vec3 n = normalize(vec3(h - H[1], s, h - H[2])), moon = normalize(MOONWAY);
    vec2 v = vec2(q.x, -OVAL.y * q.y);
    if(MOVED){ vec4 m1; edge = mapped((v - LOW_U) / SIZE_U, m1).z; weak = 1.0; }
    float drop_ = h - P.y;
    float dead = 0.0;
    if(IS > 0.0 && !MOVED && melt <= 0.0015 && drop_ > 0.012){       // (a small step with old lava above it and below: that has gone over it as well)
        vec2 g_;
        if(onFlow(q, g_) && min(textureLod(u_sim, flowAt(g_ + vec2(0.0, 4.0), 0), 0.0).y, textureLod(u_sim, flowAt(g_ - vec2(0.0, 4.0), 0), 0.0).y) > 0.003){ melt = 0.002; dead = 1.0; }
    } else if(melt > 0.0015 && drop_ > 0.015){
        vec2 g_;
        if(onFlow(q, g_)){ vec4 a = textureLod(u_sim, flowAt(g_, 0), 0.0), b = textureLod(u_sim1, flowAt(g_, 0), 0.0); dead = smoothstep(0.0065, 0.0035, a.y * length(b.xy)) * smoothstep(0.015, 0.04, drop_); }          // (only what really runs over its edge hangs down a wall as a fall: else that is dark and cold)
    }
    if(melt > 0.0015){
        vec3 m = magma(q, v, px * t) * (1.0 - dead);
        LAVA_ = max(LAVA_, dead);
        if(LAVA_ > 0.01){
            vec4 e = textureLod(u_billow, vec3(SKIN_ * 6.0, 0.7), 0.0), f = textureLod(u_billow, vec3(SKIN_ * 21.0, 0.2), 0.0);
            vec3 n2 = normalize(n + 0.85 * (e.gba - vec3(0.46, 0.42, 0.5)) + 0.60 * (f.gba - vec3(0.46, 0.42, 0.5))), fire = vec3(AT.x, 0.26 + 1.1 * FOUNT, AT.z) + ORG - P;
            float a = dot(fire, fire), rough = 0.35 + 0.65 * smoothstep(0.60, 0.34, 0.6 * e.g + 0.4 * f.g);
            m += LAVA_ * (0.013 + 0.012 * e.a) * mix(vec3(1.0), night(), 0.2) * rough * (moonlight() * (3.0 * pow(sat(dot(n2, moon)), 1.35) + 0.045) + night() * 0.06 + molten(0.74) * HEAT * NOW * (0.4 + 0.6 * FOUNT) * 13.0 * sat(0.10 + dot(n2, fire / sqrt(a))) / (0.30 + a));
            m += LAVA_ * moonlight() * 0.030 * pow(sat(dot(n2, normalize(moon - rd))), 24.0);
        }
        if(DOMES > 0){                                               // (and its dark skin lies in the light of the fire over it: so one sees how it swells)
            vec3 to = vec3(AT.x, 0.30 + 0.25 * SOARS, AT.z) + ORG - P;
            float a = dot(to, to);
            m += vec3(0.030) * molten(0.70) * HEAT * (0.30 * NOW + 1.0 * FLARE) * lakes(HURT) * sat(0.05 + dot(n, to / sqrt(a))) / (0.25 + a) * 1.1;
        }
        if(drop_ > 0.03 && dead < 0.5){                              // it goes over a step in the rock: a fall, torn into strands
            float way = q.x + 0.55 * q.y, w = tnoise(vec3(P.y * 2.6, way * 5.0, 1.0)) - 0.5;
            vec4 a = textureLod(u_billow, vec3((way + 0.05 * w) * 3.1, 0.55 * P.y + 0.105 * u_time, 0.3), 0.0), b = textureLod(u_billow, vec3((way + 0.03 * w) * 9.0, 1.5 * P.y + 0.25 * u_time, 0.7), 0.0);
            float torn = 0.6 * a.g + 0.4 * b.g + 0.10 * smoothstep(0.03, 0.5, drop_), hot = sat(0.62 * smoothstep(0.62, 0.30, torn) + 0.10);
            m = mix(m, molten(hot) * (0.016 + 2.3 * hot * hot) * (0.80 + 0.35 * NOW), smoothstep(0.03, 0.07, drop_) * (1.0 - lower(q.y)));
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
    float heat = max(m.x, 0.20 * m.y) * (0.20 + 0.16 * NOW + 0.20 * STANDS) * (0.70 + 0.55 * hash11(i + 7.0)) + 0.70 * m.z * m.y * exp(-down / 3.6) + 1.70 * ran;              // the river glows with its pitch, and the light of each note runs down it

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
    if(flash.z > 0.01){ vec3 to = VENT() + vec3(flash.xy, -0.6) - here; float a = dot(to, to); col += (alb + 0.004) * spark_() * flash.z * 30.0 * sat(0.15 + dot(n, to / sqrt(a))) / (1.2 + a) * hollow; }
    vec2 near_;
    if(IS > 0.0 && !MOVED && onFlow(q, near_)){ float l = textureLod(u_sim1, flowAt(near_, 1), 0.0).y; col += molten(0.34 + 0.12 * l) * l * (0.10 + 9.0 * alb.r) * (0.35 + 0.65 * hollow) * 0.20 * (0.7 + 0.4 * NOW); }          // (what runs lights the rock beside it)
    col += molten(0.36) * near * heat * (0.10 + 9.0 * alb.r) * (0.35 + 0.65 * hollow) * 0.34 * (1.0 - runs);

    if(MOVED) heat *= 0.25 + 0.75 * exp(-GONE_ / 0.45);
    if(runs > 0.001){                                                // the lava: white and yellow near the lip, red below, a crust on it that is torn as it creeps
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
        col += (alb + 0.010) * molten(0.62) * (mix(0.7, 0.35, lakes(HURT)) + 0.8 * NOW + 0.5 * LOWS + 1.1 * FLARE) * 1.9 * min(HURT, 1.6) * sat(0.10 + dot(n, to / sqrt(a))) / (0.12 + 3.0 * a) * (0.30 + 0.70 * hollow) * (0.55 + 0.9 * smoothstep(0.60, 0.30, fine));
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
    float r = length(q), i, x = gully(q, r, i), bed_ = IS > 0.0 ? smoothstep(3.7, 2.3, length((u0 - POOL.xy) / vec2(1.0, 1.15)) / POOL.z) * smoothstep(-1.0, -0.2, (u0.y - POOL.y) / POOL.z) : 0.0;          // (where the lava lies and leaves its lake the floor is worn: no stairs)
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
    float worn = smoothstep(0.25, 4.5, SINCE - then), torn = side < 0.4 ? max(0.5 + 0.9 * (v_.g - 0.45) + 0.6 * (w.b - 0.40), 0.0) : 0.0, rough = (0.20 * (z.x - 0.5) + dot(u - at, z.yz - 0.5) * 0.70) * (1.0 - 0.94 * bed_) + (0.17 * (g.g - 0.45) + 0.055 * (e.g - 0.45) + 0.022 * (e.b - 0.45)) * (1.0 - 0.25 * bed_) + 0.17 * bed_ * smoothstep(0.7, 1.3, length((u0 - POOL.xy) / vec2(1.0, 1.15)) / POOL.z) * (tnoise(vec3((u0.x - 0.10 * u0.y) * 4.6 + 0.8 * (w.b - 0.4), 0.55 * u0.y, 9.0 + 7.0 * u_seed)) - 0.55) - 0.10 * bed_ * smoothstep(1.4, 2.0, (u0.y - POOL.y) / 1.15 / POOL.z) * smoothstep(0.80, 0.40, abs(u0.x - POOL.x) / POOL.z)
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
// The rocks. Each piece works out its block's way for itself until it leaves it, so in all that a block does only the block's own chances (m) may count, not the piece's (h): else it would come apart.
void rocks(ivec2 c, float dt, inout vec4 a, inout vec4 b){
    int part = (c.y - ROCKS) / EACH, row = (c.y - ROCKS) % EACH, g = c.x + 512 * row;
    a = b = vec4(0.0);
    vec4 me = told(AT_PIECE, g);
    if(me.w < -0.5) return;
    ivec2 at0 = ivec2(c.x, ROCKS + row), next_ = ivec2(0, EACH);
    int k = int(me.w + 0.5);
    vec4 B = told(AT_BLOCK, k), how = told(AT_BLOCK + 1, k), size = told(AT_SIZE, g), A = cell(at0), A1 = cell1(at0), T = cell(at0 + next_), B1 = cell1(at0 + next_), S = cell(at0 + 2 * next_), S1 = cell1(at0 + 2 * next_);
    int whose = int(how.w + 0.5), br = whose / CELLS, own = whose - br * CELLS, kind = int(how.y + 0.5), p = int(B.w + 0.5);
    vec3 P = A.xyz, V = A1.xyz, W = B1.xyz, m = hash33(vec3(k, 112, 1)), h = hash33(vec3(g, 111, 1)), from = vec3(PRESSED[br].x, floors(PRESSED[br])[br] - 0.40, -PRESSED[br].y / OVAL.y);
    float state = A.w, leaf = 1.0 - told(AT_PLATE + 1, p).y, broke = B1.w;
    bool far_ = kind > 1 && size.z < 0.5;                            // the heart of a stone that goes as far as the sea
    if(state < 0.5){
        float when = whenOf(own, br);
        if(SINCE < when || when < -9e2) return;
        vec3 lo = home(B.xy, 0.0, own, br), hi = home(B.xy, 1.0, own, br);
        state = hi.y - lo.y < 0.035 ? 5.0 : 1.0;                     // (there is next to no rock)
        P = mix(lo, hi, B.z); V = W = vec3(0.0); T = vec4(0.0, 0.0, 0.0, 1.0); broke = 1e6;
        A1.w = u_time - (SINCE - when);
        S = vec4(0.0, 0.0, 0.0, -99.0); S1 = vec4(0.0, 0.0, -99.0, pow(clamp((hi.y - lo.y) / size.y, 0.1, 3.0), 0.3333));
    }
    float age = u_time - A1.w, t2 = max(age - how.x, 0.0), leaves = A1.w + how.x;
    if(state > 0.5 && state < 1.5 && age >= how.x){                  // the plate parts: from now on the block goes by itself, as fast as its place in the plate went, and a little away from where the pressure is
        vec4 q; vec3 hinge, to, w, v;
        lifted(p, br, age, q, hinge, to, w, v);
        vec3 r = turned(q, home(B.xy, B.z, own, br) - hinge);
        P = hinge + to + r; T = q; W = w + (leaf > 0.5 ? 2.6 : 1.6) * (m.zxy - 0.5);
        V = v + cross(w, r) + (leaf > 0.5 ? 0.10 : 0.07) * (m - 0.5);
        if(leaf < 0.5) V.y = min(V.y, 0.06);
        state = 2.0;
    }
    if(state > 1.5 && state < 4.9){
        bool wet = state > 3.9, piece = state > 2.9 && (!wet || state > 4.2), lies = fract(state) > 0.2 && !wet;
        float rho = max(S1.w * (piece ? size.x * worn(size, kind, u_time - broke) : 0.82 * how.z), 0.004), H[3], melt = 0.0, lasts;
        vec3 there = goal(kind - 2, leaves, lasts);
        if(!lies){
            vec3 pull = vec3(0.0, -WEIGHT, 0.0), own_ = piece ? h : m;
            // what is under it still pushes for a moment. Gas that swells drives everything apart the more the farther it is already, so a leaf does not keep its shape in the air; and some it throws hard
            if(leaf > 0.5 && t2 < 0.9) pull += ((P - from) * vec3(0.66, 0.45, 0.46) * (0.42 + 0.60 * m.x) + normalize(P - from) * 0.34 * m.y * m.y * m.y * m.y * m.y) * exp(-t2 / 0.14) / 0.14 + (kind > 1 && (!piece || far_) ? 0.0 : 9.0) * vec3(clamp(V.x, -0.40 - 0.55 * own_.z, 0.40 + 0.55 * own_.z) - V.x, 0.0, max(-0.18 - 0.36 * own_.x - V.z, 0.0));       // (none but the great ones comes far toward us: near by a stone is large, and the mountain small)
            P += V * dt + 0.5 * pull * dt * dt; V += pull * dt;
            if(far_ && piece && t2 < 0.75){                          // and the heart of one of these gets the way that ends in the sea. (Its chips have left it by then: they fall on the mountain)
                float left_ = lasts - t2;
                V = mix(V, (there - P) / left_ + vec3(0.0, 0.5 * WEIGHT * left_, 0.0), t2 + dt >= 0.75 ? 1.0 : 1.0 - exp(-8.0 * dt));
            }
            T = turns(T, W, dt);
        }
        // the ground as it is drawn, every ridge of it: over a smoother one a stone that rolls would go under and come out again
        ASK = P.y - rho;
        for(int j = 0; j < 3 + NIL; j++){ H[j] = height(P.xz + (j == 1 ? vec2(0.035, 0.0) : j == 2 ? vec2(0.0, 0.035) : vec2(0.0)), 1.0); float deep = MELT; if(j == 0){ melt = deep; if(P.y - 2.5 * rho > H[0]) break; } if(lies || melt < 1.6 * rho) H[j] -= deep; }          // (lava that is not as deep as the stone is only on the rock on which that lands and lies)
        vec3 N = P.y - 2.5 * rho > H[0] ? vec3(0.0, 1.0, 0.0) : normalize(vec3(H[0] - H[1], 0.035, H[0] - H[2]));
        float gap = (P.y - H[0]) * N.y - rho, into = 0.0;            // (square to the slope: straight down, a stone on a steep one would lie half in it)
        if(leaf > 0.5 && t2 < 0.45 && V.y > 0.0) gap = max(gap, 0.0);   // (it leaves the hole that it lay in: what still stands round it does not hold it)
        if(wet){                                                     // under water
            V = mix(vec3(0.0, -0.16, 0.0), V, exp(-5.0 * dt)); W *= exp(-2.0 * dt);
            if(P.y < -1.7 * rho) state = 5.0;
        } else if(lies){
            if(gap > 0.03){                                          // the ground it lay on is gone, and most of what lay there was thrown up with it
                state -= 0.5;
                if(IS > WAS && SINCE < 1.5){ vec3 from2 = vec3(PRESSED[lastOf(IS)].x, vent(IS) - 0.5, -PRESSED[lastOf(IS)].y / OVAL.y); V = normalize(P - from2 + 0.3 * (h - 0.5)) * (0.30 + 0.60 * h.x); W = 5.0 * (h.zxy - 0.5); }
            } else if(gap > -0.18 * rho) P.y -= (gap > 0.0 ? 0.06 : 0.20 * rho) * dt;      // (else it settles a little in the rubble, and goes with the flank as that swells and sinks. Lava runs over it)
            else P.y += min(-gap - 0.18 * rho, 0.30 * dt);
        } else if(H[0] < -0.02 && P.y < 0.35 * rho){                 // into the sea
            S = vec4(P.x, rho, P.z, u_time); S1.x = length(V) * rho / 0.10; S1.y = 1.0;
            state = piece ? 4.5 : 4.0;
        } else if(gap < 0.0){
            if(melt > 0.012 && melt >= 1.6 * rho){                   // into the lava: it goes under
                if(S1.y != 2.0){ S = vec4(P, u_time); S1.x = length(V) * rho / 0.10; S1.y = 2.0; }
                V = mix(vec3(0.0, -0.075, 0.0), V, exp(-6.0 * dt)); W *= exp(-3.0 * dt);
                if(P.y + 1.8 * rho < H[0]) state = 5.0;
            } else {
                vec3 luck = piece ? h : m;
                P += N * min(-gap, (piece ? 1.00 : 0.40) * dt);          // (not at once: that would be a jerk)
                into = dot(V, N);
                S1.z = u_time;
                if(into < 0.0){
                    vec3 along = V - into * N;
                    float fast = length(along), back = into < -0.10 ? 0.16 + 0.26 * luck.z : 0.0, heavy = smoothstep(0.02, 0.07, rho),
                          rubs = (piece ? mix(0.55 + 0.95 * h.x * h.x, 0.50 + 0.80 * h.x * h.x, heavy) : 0.42 + 0.50 * m.z * m.z) + 1.8 * smoothstep(2.5, 1.3, H[0]);       // (none comes as far as the houses)
                    if(into < -0.16){ S = vec4(P - N * rho, u_time); S1.x = -into * rho / 0.018; S1.y = 0.0; }
                    V = along * max(1.0 - rubs * (1.0 + back) * -into / max(fast, 1e-4), 0.0) - back * into * N;
                    vec3 rolls = cross(N, V) / rho;
                    W = mix(rolls * min(1.0, 14.0 / max(length(rolls), 1e-3)), W, exp(-14.0 * dt));
                    if(t2 > 1.0 && dot(V, V) < 0.0025){ state += 0.5; V = W = vec3(0.0); }
                }
            }
        }
        // the block comes apart: crushed rock soon and piece by piece, a great stone loses its chips and goes on; where it strikes all of it at once. From now on each piece goes by itself, as fast as it went in the block
        float holds = kind == 0 ? (leaf > 0.5 ? 0.02 + 0.22 * m.y * m.y : 0.06 + 0.50 * m.y) + 0.42 * h.x * h.x : kind > 1 ? 0.02 + 0.10 * h.x : size.z < 0.5 ? 1.30 : 0.10 + 0.40 * m.y + 0.65 * h.x;
        if(state > 1.9 && state < 2.1 && (into < -0.25 || (t2 > 0.7 && into < 0.0) || t2 > holds)){
            vec3 o = turned(T, home(me.xy, me.z, own, br) - home(B.xy, B.z, own, br));
            P += o; V += cross(W, o);
            if(kind == 0 || size.z > 0.5){ V += (leaf > 0.5 ? 0.08 + 0.24 * h.y : 0.04 + 0.12 * h.y) * o / (length(o) + 0.02) + (leaf > 0.5 ? 0.18 : 0.10) * (h.yzx - 0.5); W += (into < -0.25 ? 7.0 : 3.6) * (h.zxy - 0.5); }
            broke = u_time; state = 3.0;
        }
    }
    a = part == 0 ? vec4(P, state) : part == 1 ? T : S;
    b = part == 0 ? vec4(V, A1.w) : part == 1 ? vec4(W, broke) : S1;
}
// The splashes in the bay, a cell each: first those of the great stones, by their numbers (none of them may go in without one), then the others', which take the cells in turn once the water of the last one
// there is down. Where (x, z), when, and how high the water goes: the higher the larger and the quicker the stone was; how hot that was, how large, and which way it went over the sea. From WETS on the same of
// those that are still to be seen, the farthest first.
float seenFor(float high){ return 1.5 + 22.0 * sqrt(high); }         // seconds: the wave that runs out is the last of it
void landed(int n, bool great, inout vec4 a, inout vec4 b){
    ivec2 at = ivec2(n & 511, BLOWS + (n >> 9));
    vec4 S = cell(at), S1 = cell1(at);
    if(S1.y != 1.0 || S.w <= a.z || u_time - S.w > 0.1 || (!great && u_time - a.z < 1.0 + 9.0 * sqrt(a.w))) return;
    int k = int(told(AT_PIECE, n).w + 0.5);
    vec4 how = told(AT_BLOCK + 1, k), V = cell1(at - ivec2(0, 2 * EACH));
    if(!great && how.y > 1.5 && told(AT_SIZE, n).z < 0.5) return;    // (it has a cell of its own)
    float rho = max(S.y, 0.002), fast = S1.x * 0.10 / rho;
    a = vec4(S.xz, S.w, clamp(0.51 * pow(rho / 0.060, 0.50) * pow(fast / 2.55, 0.80), great ? 0.36 : 0.0, 0.62)); b = vec4(heatOf(n, S.w - V.w), rho, V.xz);
}
void splashes(ivec2 c, inout vec4 a, inout vec4 b){
    if(c.x >= WETS && c.x < WETS + STEAM){
        a = vec4(0.0, 0.0, -99.0, 0.0); b = vec4(0.0);
        for(int n = 0; n < STEAM + NIL; n++){
            vec4 s = cell(ivec2(n, SPLASH));
            if(s.w <= 0.0 || u_time - s.z > seenFor(s.w)) continue;
            int before = 0;
            for(int m = 0; m < STEAM + NIL; m++){ vec4 o = cell(ivec2(m, SPLASH)); if(o.w > 0.0 && u_time - o.z <= seenFor(o.w) && (o.y > s.y || (o.y == s.y && m < n))) before++; }
            if(before == c.x - WETS){ a = s; b = cell1(ivec2(n, SPLASH)); break; }
        }
        return;
    }
    if(c.x >= STEAM){ a = b = vec4(0.0); return; }
    if(u_tick < 0.5){ a = vec4(0.0, 0.0, -99.0, 0.0); b = vec4(0.0); }
    if(c.x < FAR_ONES){ int g = int(floor(told(0, 256 + c.x).x + 0.5)); if(g >= 0) landed(g, true, a, b); }
    else for(int n = c.x - FAR_ONES; n < PIECES + NIL; n += STEAM - FAR_ONES) landed(n, false, a, b);
}
// The soft smoke, a cell each in two rows. The first: where, how large; how fast, since when. The second: how thick, which it is, how much it glows from within, 0 ash 1 dust 2 steam; which way
// it rolls and how far it has, what it will grow to.
void puffed(ivec2 c, float dt, inout vec4 a, inout vec4 b){
    if(c.x >= BURST + RAISED + MIST){ a = b = vec4(0.0); return; }
    vec4 A = cell(ivec2(c.x, PUFFS)), B = cell1(ivec2(c.x, PUFFS)), K = cell(ivec2(c.x, PUFFS + 1)), L = cell1(ivec2(c.x, PUFFS + 1));
    int i = c.x;
    if(i < JETTED){                                                  // out of the breaking rock, in fingers: quick at first, and the air stops it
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
                dir = normalize(vec3(dir.xy, max(dir.z, -0.30)));       // (one that comes straight at us is a ball)
                float k = 4.6, reach = (0.60 + 1.25 * h.z) * (0.38 + 0.62 * float(i % 5) / 4.0) * (0.66 + 0.27 * float(br)), e = exp(-k * t), up = 0.055;
                A = vec4(at + dir * reach * (1.0 - e) + vec3(0.0, up * t, 0.0) + WIND * 0.8 * t * smoothstep(0.5, 4.0, t), 0.060 + (0.26 + 0.26 * g.z) * (1.0 - exp(-t / 0.60)) + 0.030 * t);
                B = vec4(dir * reach * k * e + vec3(0.0, up, 0.0), u_time - t);
                K = vec4(smoothstep(0.0, 0.05, t) * (0.80 + 0.60 * o.x) * exp(-sq(t / (3.0 + 1.6 * o.y))), float(i) + 0.13 * float(n), exp(-t / 0.50), 0.0);
                L = vec4(atan(dir.x, dir.z), 1.7 * (1.0 - exp(-t / 1.2)) + 0.12 * t, 0.0, 0.0);
            }
        }
    } else if(i < BURST){                                            // the trail of a great stone: a puff comes off it four times a second as long as it flies, hangs in the air, swells and thins
        int q = (i - JETTED) / LINKS, e = (i - JETTED) % LINKS, n = IS > 0.0 ? int(floor(told(0, AT_TRAIL + 32 * lastOf(IS) + q).x + 0.5)) : -1;
        const float EVERY = 0.24, LIVES = EVERY * float(LINKS);
        if(u_tick < 0.5){ A = K = L = vec4(0.0); B = vec4(0.0, 0.0, 0.0, -99.0); }
        if(n >= 0){
            ivec2 at = ivec2(n & 511, ROCKS + (n >> 9));
            vec4 R = cell(at), V = cell1(at);
            float begun = V.w + told(AT_BLOCK + 1, int(told(AT_PIECE, n).w + 0.5)).x, turn = (u_time - begun) / EVERY - float(e), fresh = turn >= 0.0 ? mod(turn, float(LINKS)) * EVERY : 9.0;
            if(R.w > 1.9 && R.w < 3.1 && fresh < dt && cell1(at + ivec2(0, 2 * EACH)).z < begun){
                vec3 h = hash33(vec3(n, 126, u_tick));
                float rho = cell1(at + ivec2(0, 2 * EACH)).w * told(AT_SIZE, n).x, old = u_time - begun, hot = heatOf(n, old);
                A = vec4(R.xyz, 0.55 * rho + 0.014);
                B = vec4(0.42 * V.xyz + 0.30 * (h.zxy - 0.5) * length(V.xyz), u_time);
                K = vec4(0.0, float(n) + 97.0 * h.y, max(exp(-old / 0.7), 0.95 * hot), 0.0);
                L = vec4(atan(V.x, V.z), 0.0, 0.050 + 0.055 * h.z + 1.4 * rho, max(exp(-old / 3.6), 0.85 * sqrt(hot)));
            }
        }
        float t = u_time - B.w;
        if(t < LIVES && A.w > 0.0){
            A.xyz += B.xyz * dt;
            vec3 q = 2.3 * A.xyz + vec3(0.0, 0.0, 0.31 * u_time);
            B.xyz = mix(2.2 * WIND + 0.24 * (vec3(tnoise(q), tnoise(q.yzx + 5.0), tnoise(q.zxy + 9.0)) - vec3(0.5, 0.42, 0.5)), B.xyz, exp(-2.6 * dt));          // (the air it hangs in is not at rest: it tears)
            A.w += dt * ((L.z - A.w) * 1.3 + 0.014);
            K.x = smoothstep(0.0, 0.05, t) * (0.55 + 1.9 * fract(K.y * 7.31)) * L.w * exp(-1.5 * t / LIVES) * smoothstep(1.0, 0.55, t / LIVES); K.z *= exp(-dt / 0.15);
            L.y += dt * (0.5 * length(B.xyz) / max(A.w, 0.03) + 0.05);
        } else K.x = A.w = 0.0;
    } else if(i < BURST + RAISED){                                   // dust, where a stone strikes or ploughs down the slope: it goes on the way the stone went, runs down the gullies, swells, thins and is gone
        float t = u_time - B.w, lasts = L.w;
        if(u_tick < 0.5){ A = K = L = vec4(0.0); B = vec4(0.0, 0.0, 0.0, -99.0); t = 99.0; lasts = 1.0; }
        if(t > 0.93 * lasts || t < 0.0){                             // it is free: does one of its stones raise some now?
            float best = 0.0;
            for(int n = i - BURST; n < PIECES + NIL; n += RAISED){
                ivec2 at = ivec2(n & 511, BLOWS + (n >> 9));
                vec4 S = cell(at), S1 = cell1(at);
                float left = u_time - cell1(at - ivec2(0, EACH)).w;
                bool parts = i % 2 == 0 && left >= 0.0 && left < 0.02;       // (it has just left its block: where rock comes apart there is dust, and that goes with it for a while)
                if((S1.z < u_time - 0.02 || S1.y > 0.5) && !parts) continue;
                vec4 R = cell(at - ivec2(0, 2 * EACH)), V = cell1(at - ivec2(0, 2 * EACH));
                float hits = u_time - S.w < 0.02 ? 0.35 + S1.x : 0.0, rolls = smoothstep(0.18, 0.80, length(V.xyz)) * 0.6 * step(0.985, hash21(vec2(n, u_tick))), rho = S1.w * (R.w < 2.9 ? 0.82 * told(AT_BLOCK + 1, int(told(AT_PIECE, n).w + 0.5)).z : told(AT_SIZE, n).x), much = max(max(hits, rolls), parts ? 0.45 : 0.0) * rho / 0.05;
                if(R.w < 1.9 || R.w > 3.4 || much < max(best, 0.17)) continue;
                best = much;
                vec3 h = hash33(vec3(n, 124, u_tick));
                float big = min(much, 2.2);
                A = vec4(R.xyz - vec3(0.0, 0.5 * rho, 0.0), 0.7 * rho + 0.012);
                B = vec4(0.45 * V.xyz * vec3(1.0, 0.3, 1.0) + vec3(0.0, 0.035 + 0.03 * h.x, 0.0), u_time);
                K = vec4(0.0, float(n) + 97.0 * h.y, 0.42 * heatOf(n, u_time - V.w) * min(hits, 1.0), 1.0);          // (a hot stone lights the dust that it throws up)
                L = vec4(atan(V.x, V.z), 0.0, 0.065 + 0.090 * h.z + 0.115 * sqrt(big), 2.6 + 2.6 * h.y + 1.2 * big);
                if(parts && R.y - height(R.xz, 0.0) > 0.12){ A.w = 0.9 * rho + 0.020; B.xyz = 0.60 * V.xyz; L.zw = vec2(0.17 + 0.13 * h.z + 2.4 * rho, 2.0 + 1.8 * h.y); }
                t = 0.0; lasts = L.w;
            }
        }
        if(t < lasts && A.w > 0.0){
            float H0 = height(A.xz, 0.0);
            vec2 down = vec2(H0 - height(A.xz + vec2(0.05, 0.0), 0.0), H0 - height(A.xz + vec2(0.0, 0.05), 0.0)) / 0.05;
            vec3 want = vec3(0.26 * down / (1.0 + 0.6 * length(down)), 0.0).xzy * smoothstep(1.0, 0.45, t / lasts) * smoothstep(0.40, 0.12, A.y - H0) + WIND * 0.7 * smoothstep(0.3, 1.0, t / lasts) + vec3(0.0, 0.030 * smoothstep(0.2, 0.8, t / lasts), 0.0);
            B.xyz += (want - B.xyz) * (1.0 - exp(-1.9 * dt));
            A.xyz += B.xyz * dt;
            A.y = max(A.y, H0 + 0.28 * A.w);
            A.w += dt * ((L.z - A.w) * 0.9 + 0.022);
            K.x = smoothstep(0.0, 0.10, t) * (1.70 + 1.10 * fract(7.3 * K.y)) * exp(-2.9 * t / lasts - sq(1.1 * t / lasts)) * smoothstep(1.0, 0.75, t / lasts);
            L.y += dt * (0.9 * length(B.xyz) / max(A.w, 0.03) + 0.05);
            K.z *= exp(-dt / 0.32);
        } else K.x = A.w = 0.0;
    } else {                                                         // over the sea: the thick of a splash. The foam at its foot, four that ride up with its fingers, one in their midst, two on the stem: they fall back with the water; and the last thin mist, that alone drifts off
        int which = i - BURST - RAISED, has = 0;                     // (they lie side by side, those of the splashes that are to be seen, so that nobody asks for more than there are)
        vec4 s = vec4(0.0), s1 = vec4(0.0);
        for(int m = 0; m < STEAM + NIL; m++){
            vec4 o = cell(ivec2(WETS + m, SPLASH));
            if(o.w <= 0.0) break;
            has = puffsOf(o.w, u_time - o.z);
            if(which < has){ s = o; s1 = cell1(ivec2(WETS + m, SPLASH)); break; }
            which -= has;
        }
        A = B = K = L = vec4(0.0);
        if(s.w > 0.0){
            if(has < 9) which = which == 0 ? 0 : which == 1 ? 5 : 8;     // (a small one has three)
            float who = whose(s), T = u_time - s.z, big = s.w / 0.55, quick = sqrt(big), t = T / quick, up = sqrt(2.0 * s.w / WEIGHT), thick = 0.0, wide = 0.0;
            vec3 h = hash33(vec3(which, 125.0, who)), at = vec3(0.0), v = vec3(0.0);
            if(which == 0){ at.y = 0.030 * big; wide = 0.070 + 0.17 * (1.0 - exp(-t / 0.30)) + 0.015 * t; thick = 2.2 * exp(-sq(t / 2.6)); }
            else if(which < 8){
                float after = T, part = 0.52;
                if(which < 5){ vec2 c; float n = fingers(who, s.w); v = finger(floor((float(which) - 1.0 + 0.8 * h.x) * n / 4.0), who, s.w, s1.zw, c); part = 0.58 + 0.16 * h.y; at.xz = c * 0.8 * s1.y; wide = 0.045 + 0.085 * (1.0 - exp(-t / 0.7)); thick = 2.0; }
                else if(which == 5){ v = vec3(0.10 * s1.z, 0.95 * WEIGHT * up, 0.10 * s1.w); part = 0.55; wide = 0.075 + 0.12 * (1.0 - exp(-t / 0.6)); thick = 1.7; }
                else { vec4 q = stem(who, s.w, s1.zw); v = q.xyz; after = T - q.w; part = which == 6 ? 0.42 : 0.76; wide = (which == 6 ? 0.080 : 0.070) + 0.050 * (1.0 - exp(-max(after, 0.0) / 0.8)); thick = 2.4; }
                float gone = max(after, 0.0) * WEIGHT / max(v.y * part, 1e-3);      // (1: at its highest, 2: down again)
                at += v * part * max(after, 0.0) - vec3(0.0, 0.5 * WEIGHT * sq(max(after, 0.0)), 0.0);
                v = v * part - vec3(0.0, WEIGHT * after, 0.0);
                thick *= smoothstep(0.0, 0.10, after) * smoothstep(2.0, 0.7, gone) * (which < 6 ? mix(1.0, 0.45, smoothstep(0.4, 1.2, gone)) : 1.0);
            } else {
                at = vec3(0.10 * s1.z * (1.0 - exp(-t / 2.0)), 0.10 + 0.10 * (1.0 - exp(-t / 2.5)) + 0.006 * t, 0.10 * s1.w * (1.0 - exp(-t / 2.0))) * big + (WIND * 0.9 + vec3(0.012 * (h.x - 0.5), 0.0, 0.0)) * T * smoothstep(0.5, 6.0, T);
                wide = 0.16 + 0.14 * (1.0 - exp(-t / 2.5)) + 0.022 * t;
                thick = smoothstep(0.8, 3.2, t) * (0.62 + 0.5 * s1.x) * (0.25 + 0.75 * exp(-max(t - 3.0, 0.0) / 3.0)) * smoothstep(16.0, 9.0, t);
            }
            A = vec4(s.x + at.x, at.y, s.y + at.z, wide * big);
            B = vec4(v, s.z);
            K = vec4(at.y < -0.5 * A.w ? 0.0 : thick, 40.0 * h.z + 31.0 * h.y + 3.0 * float(which), which == 8 ? 0.0 : 0.85 * s1.x * exp(-t / (which == 0 ? 0.55 : 0.30)), 2.0);          // (the fire of the stone in it, till the water has it)
            L = vec4(TAU * h.z, (which == 8 ? 0.10 : 0.9 * (1.0 - exp(-t / 1.5))) * t * 0.5, 0.0, 0.0);
        }
    }
    bool first = c.y == PUFFS;
    a = first ? A : K; b = first ? B : L;
}
// Lightning, two bolts to a beat. All of it is settled on the beat, once: from there to there (a, b, from the crater's lip), when, and in b.w four times its kind and how strong it is.
//   0 light deep in the cloud and no more (a weak beat has no other)   1 out of the ash and down to the ground   2 from over the picture's edge down to the ground
// Where it begins is never seen (the owner: "it should be either off screen or obscured by cloud or smoke"): in the middle of the ash, where that is thick from below it to above it, or outside the
// picture, and that only when the ash has come up so far. As long as there is none there is no lightning.
void storms(int i, inout vec4 a, inout vec4 b){
    if(u_tick < 0.5){ a = vec4(0.0, 0.0, 0.0, -99.0); b = vec4(0.0); }
    vec4 k = u_beats[0];
    float ks = k.x + u_late, last = -99.0, strong = smoothstep(0.05, 0.70, k.w) * smoothstep(0.26, 0.50, u_energy), high = -9.0;
    if(k.z == cell(ivec2(LIST, 39)).x || ks < 0.0 || ks >= 0.08 || int(mod(k.z, 4.0)) != i / 2) return;
    a = vec4(0.0, 0.0, 0.0, u_time - ks); b = vec4(0.0);
    for(int n = 0; n < 8 + NIL; n++){ vec4 o = cell(ivec2(BOLT_AT + n, 39)); if(cell1(ivec2(BOLT_AT + n, 39)).w > 0.0) last = max(last, o.w); }
    bool again = a.w - last < 0.28;                                  // (beats that run into one another are one bolt that flickers)
    if(again) strong *= 0.45;
    int m = i % 2;
    vec3 h = hash33(vec3(k.z, 61 + m, 7)), g = hash33(vec3(k.z, 63 + m, 7));
    CLOCK = cell(ivec2(1, 0)).z;
    // (there is ash where it comes into the picture: out of a clear sky it looks wrong)
    bool over = load(2.1) > 0.38 && load(2.55) > 0.38, weak = k.w < 0.34 || again;
    if(strong < 0.04 || (m == 1 && (weak || (over && (k.w < 0.60 || h.z > 0.62))))) return;
    float want = 1.0 + 1.7 * g.x;
    for(int n = 0; n < 8 + NIL; n++){ float y = 0.55 + 0.36 * float(n); if(load(y - 0.25) > 0.38 && load(y) > 0.38 && load(y + 0.35) > 0.38 && abs(y - want) < abs(high - want)) high = y; }
    if(high < 0.0) return;
    // (as long as the ash is low, all of it lights up from within beside the bolt. Every channel runs down to the ground: a piece of one between two billows looks like a thing that hangs in the air)
    float kind = weak || (m == 1 && !over) ? 0.0 : !over ? 1.0 : m == 0 || g.y < 0.60 ? 2.0 : 0.0, side = (fract(0.618 * k.z + 0.5 * float(m)) < 0.5 ? -1.0 : 1.0) * (0.15 + 1.05 * h.x), r = 0.50 + (kind > 1.5 ? 1.7 : 1.3) * h.y * sqrt(h.y);
    a.xyz = spine(high) + wide(high) * vec3(0.40 * (g.z - 0.5), 0.0, 0.10);
    if(kind > 1.5) a.xyz = vec3(-0.10 + 0.5 * side + 0.7 * (g.z - 0.5), 5.2, spine(ROOF).z - 1.0);
    vec2 to = r * vec2(sin(side), -cos(side)) / OVAL;
    b.xyz = vec3(to.x, height(to, 0.0) - TOP + 0.01, to.y);
    if(kind < 0.5){ float y = max(high - 0.5 - 0.7 * h.y, 0.45); b.xyz = spine(y) + wide(y) * vec3(0.9 * side, 0.0, 0.05); }
    b.w = 4.0 * kind + min(strong * (0.80 + 0.30 * h.z) * (m == 0 ? 1.0 : 0.6) * (kind < 0.5 ? 2.6 : 1.0), 3.5);
}
// Embers come down on the shore, and near the town some of them set a small fire (the owner's idea). Where it burns (as in P) and when its ember lands there; when that left the crater, out of which
// mouth (the damage), how long the fire lasts, how large it gets. The last main drop sets eight, the one before five, the one before that three, and they burn on while the mountain comes to rest.
void fires(int i, inout vec4 a, inout vec4 b){
    if(u_tick < 0.5){ a = vec4(0.0, 0.0, 0.0, -1.0); b = vec4(0.0); }
    float which = u_drops.z - (i < 8 ? 0.0 : i < 13 ? 1.0 : 2.0), since = u_drops.y + u_late;
    if(which < 0.5 || (u_tick < 0.5 ? u_drops.x < which : u_drops.x != which || since < 0.0 || since > 0.08 || a.w > 0.0)) return;
    vec3 h = hash33(vec3(i, 181, floor(97.0 * u_seed))), g = hash33(vec3(i, 182, floor(97.0 * u_seed)));
    float X = 0.0, best = -1.0;                                      // (where there are houses)
    for(int n = 0; n < 4 + NIL; n++){ float x = mix(-3.3, 3.4, hash21(vec2(i * 4 + n, 183.0 + floor(97.0 * u_seed)))), many = town(x) * (0.6 + 0.4 * hash21(vec2(i * 4 + n, 184.0))); if(many > best){ best = many; X = x; } }
    vec3 P = vec3(X - AT.x, 0.0, coast(X) + 0.10 + 0.46 * h.z * h.z - AT.z);
    ASK = -1e3; P.y = height(P.xz, 1.0) + 0.004;                      // (on the ground as it is drawn)
    // (a picture that begins in the middle of the song does not know when an earlier drop was)
    float drop = u_time - since - 35.0 * (u_drops.x - which), leaves = drop + 0.25 + 6.0 * h.x * h.x, d = mix(stageOf(which - 1.0), stageOf(which), smoothstep(0.0, 3.2, leaves - drop)), up = upTo(0.4 + 1.5 * g.y);
    a = vec4(P, leaves + (up + sqrt(up * up + 2.0 * WEIGHT * max(mouth(d).y - P.y, 0.1))) / WEIGHT);
    b = vec4(leaves, d, 28.0 + 40.0 * g.z, 0.60 + 0.80 * g.x);
}
// ---- CLOTS (what of the lava itself is thrown): rows CLOT_AT on, and their cells of SPLAT_AT
float weighs(vec4 k, float in_, float over);
float shows(float ago, float over);
// How many free cells of its kind come before this one: the first of them are taken.
int queue(int i){
    int n = 0;
    for(int j = i < GREAT ? 0 : GREAT; j < i + NIL; j++) if(cell(ivec2(j, CLOT_AT)).x <= 0.0) n++;
    return n;
}
// Does rope i leave now, and how? At a main drop most of them come out of the cracks as those open, some from under the pressure; at a kick out of the lake's domes as those burst; before the first break, and at a soft drop,
// a few small ones out of the crater.
bool leaves(int i, float dt, out vec4 a0, out vec4 b0, out vec4 a1, out vec4 b1){
    a0 = b0 = a1 = b1 = vec4(0.0);
    bool great = i < GREAT;
    vec4 k = u_beats[0], list = cell(ivec2(LIST, 39));
    float ks = k.x + u_late, age = u_drop_age + u_late, after = -1.0, high = 0.0, stretch = 0.0, id = 0.0, slow = 1.0, lake = lakes(HURT);
    vec3 at = vec3(0.0), dir = vec3(0.0, 1.0, 0.0);
    if(IS > WAS && SINCE < 1.6){
        vec3 h = hash33(vec3(i, 321, int(u_drops.x))), g = hash33(vec3(i, 322, int(u_drops.x))), o = hash33(vec3(i, 323, int(u_drops.x)));
        if(h.x > (great ? 0.72 : 0.56)) return false;
        int b0_ = int(floor(WAS + 1e-3)), br = b0_ + i % max(lastOf(IS) - b0_ + 1, 1);
        vec4 f = vec4(0.0, 0.0, 99.0, 0.0);                          // (the crack: of a few that chance offers the one that opens first)
        for(int j = 0; j < 4 + NIL; j++){ vec4 e = told(AT_FAULT, br * FAULTS + int(float(FAULTS) * fract(h.y + 0.2718 * float(j)))); float s = mod(e.w, 10.0); if(s > WAS && s <= IS && e.z < f.z) f = e; }
        bool under = h.z < 0.30;
        float when = under ? 0.42 + 0.55 * g.x : f.z + 0.10 * float(br) - LEAST + 0.02 + (great ? 0.30 : 0.75) * g.x * g.x;
        if(f.z > 90.0 || SINCE < when || SINCE >= when + 2.1 * dt) return false;
        vec3 from = vec3(PRESSED[br].x, floors(PRESSED[br])[br] - 0.45, -PRESSED[br].y / OVAL.y);
        if(under) f.xy = PRESSED[br] + 0.30 * (g.yz - 0.5);
        at = vec3(f.x, 0.0, -f.y / OVAL.y);
        float low = floors(f.xy)[br];
        at.y = under ? low : mix(low, max(whole(at.xz) + dome(f.xy, lastOf(IS)), low), 0.30 + 0.45 * g.y);
        dir = normalize(at - from) + 0.75 * (o - 0.5);
        dir = normalize(vec3(dir.x, max(dir.y, 0.35), clamp(dir.z, -0.75, 0.35)));
        after = SINCE - when; high = (great ? 0.40 : 0.30) + 1.80 * g.z * g.z; stretch = 0.16 + 0.36 * o.y; id = 7.0 + u_drops.x;
    } else {
        bool kick = k.z != list.x && ks >= 0.0 && ks < 0.08, soft = age >= 0.0 && age < 0.08 && u_time - age - cell1(ivec2(LIST, 39)).y > 0.2 && IS <= WAS;
        if(!kick && !soft) return false;
        float calm = 1.0 - smoothstep(0.0, 0.5, u_build), bursts = IS > WAS ? smoothstep(0.0, 0.28, SINCE) : 1.0, over = 1.0 - 0.74 * cell(ivec2(14, 0)).x, in_ = min(u_drop * bursts * (1.0 + 0.35 * exp(-max(age, 0.0) / 5.0)), 1.9),
              heavy = soft ? 1.0 : weighs(k, in_, over) * min(shows(ks, over) / (0.35 + 0.65 * over), 1.0) * mix(smoothstep(0.05, 0.70, k.w), 1.0, lake);
        float many = heavy * heavy * (great ? mix(0.8, 2.4 + 4.6 * min(in_, 1.2), lake) : mix(3.0 + 3.0 * min(in_, 1.0), 4.0 + 12.0 * min(in_, 1.2), lake)) * (soft ? 3.0 : 1.0) * calm;
        id = soft ? 3.0 + floor(u_time) : k.z;
        many += hash21(vec2(id, 331.0 + float(great))) - 0.5;
        if(heavy < 0.12 || float(queue(i)) >= many) return false;
        vec3 h = hash33(vec3(i, 332, int(id))), g = hash33(vec3(i, 333, int(id)));
        float round_ = TAU * h.x, lean = 0.10 + 0.65 * h.y;
        if(lake > 0.5){
            int j = i % 3 == 0 ? int(3.999 * h.z) : mainOf(k.z);
            vec3 pool = poolOf(HURT);
            vec4 s = spout(k.z, j, pool, heavy);
            vec2 to = s.xy + s.z * 0.55 * sqrt(h.y) * vec2(cos(round_), -sin(round_));
            at = vec3(to.x, stands(to, HURT) - 0.02, -to.y / OVAL.y);
            after = ks - lagOf(k.z, j) - BURSTS - 0.05 * g.x;
            high = pow(pool.z, 0.5) * (0.06 + heavy * heavy * (0.40 + 0.85 * min(in_, 1.4))) * s.w * (0.45 + 0.75 * g.y);
        } else {
            at = mouth(HURT) + vec3(0.10 * cos(round_), 0.0, 0.10 * sin(round_)); after = ks - 0.02 - 0.05 * g.x;
            high = (0.20 + 0.75 * heavy * (0.4 + g.y)) * (great ? 0.8 : 1.0);
        }
        dir = normalize(vec3(cos(round_) * lean, 1.0, sin(round_) * lean)); stretch = 0.16 + 0.40 * g.z; slow = 1.0 + 0.9 * lake;
    }
    // It is drawn out along its way: its head goes half as fast again as its middle, its tail half as fast. As many lumps as a jet of that length and thickness breaks into. Very many small, a few large
    vec3 e = hash33(vec3(i, 341, int(id))), o = hash33(vec3(i, 342, int(id))), way = normalize(dir * 1.3 + 1.1 * (o - 0.5));
    float big = great ? 0.056 + 0.036 * e.x + 0.050 * pow(e.x, 8.0) : 0.022 + 0.026 * e.x * e.x, fast = upTo(high), long_ = 1.4 * big + 2.0 * stretch * fast, beads = clamp(floor(long_ / (8.0 * sqrt(1.333 * big * big * big / long_)) + 0.3 + 0.8 * o.z), 1.0, great ? 5.0 : 2.0);
    a0 = vec4(u_time - after, float(i) + 331.0 * id, big, beads);
    b0 = vec4(at - way * 1.3 * big, great && big > 0.085 ? 2.6 + 1.6 * e.z : 1.2 + 1.4 * e.z);
    vec3 v = dir * fast, more = way * stretch * fast;
    a1 = vec4(v, slow); b1 = vec4(more, 0.0);
    return true;
}
void clots(ivec2 c, float dt, inout vec4 a, inout vec4 b){
    int row = c.y - CLOT_AT;
    if(u_tick < 0.5 || (row < 2 && c.x >= GREAT + SMALL)){ a = b = vec4(0.0); return; }
    if(row < 2){                                                     // the ropes
        Rope r = rope(c.x);
        if(r.when > 0.0){
            if(row > 0 || u_time < r.when) return;
            float last = 0.0;
            for(int k = 0; k < int(r.beads + 0.5) + NIL; k++){ float w = cell(beadCell(c.x, float(k))).w; last = w < r.when ? 1e9 : max(last, w); }
            if(u_time - last > DOWN || u_time - r.when > 14.0) a = b = vec4(0.0);          // all of it is down, and has sunk in: another may have its cell
            return;
        }
        vec4 a0, b0, a1, b1;
        if(leaves(c.x, dt, a0, b0, a1, b1)){ a = row == 0 ? a0 : a1; b = row == 0 ? b0 : b1; }
        return;
    }
    int i = row == 2 ? c.x / BEADS : GREAT + c.x / PAIR;              // the beads: where each comes down
    float k = float(row == 2 ? c.x % BEADS : c.x % PAIR), H[3], melt = 0.0;
    Rope r = rope(i);
    if(r.when <= 0.0 || k > r.beads - 0.5){ a = b = vec4(0.0); return; }
    if(a.w >= r.when) return;
    a = b = vec4(0.0);
    float t = u_time - r.when, rho = ballOf(r, k);
    if(t < 0.10) return;
    vec3 P = beadAt(r, k, t), v = paceOf(r, k) - vec3(0.0, WEIGHT * t, 0.0);
    if(v.y > 0.0 || P.y - rho > cone(length(P.xz * OVAL)) + 0.42) return;
    ASK = P.y - rho;
    for(int j = 0; j < 3 + NIL; j++){ H[j] = height(P.xz + (j == 1 ? vec2(0.05, 0.0) : j == 2 ? vec2(0.0, 0.05) : vec2(0.0)), 1.0); if(j == 0){ melt = MELT; if(P.y - 0.50 * rho > max(H[0], 0.0)) return; } }
    bool inside = P.y < max(H[0], 0.0) - 0.03 - 1.9 * rho;           // (it flew into a wall: the rock hides it, and it goes on. It is only gone when it is so deep that it cannot come out again)
    if(inside && P.y > H[0] - 0.7) return;
    vec3 N = H[0] < 0.0 ? vec3(0.0, 1.0, 0.0) : normalize(vec3(H[0] - H[1], 0.05, H[0] - H[2]));
    a = vec4(P, u_time); b = vec4(N.x, N.z, inside ? 3.0 : H[0] < 0.0 ? 2.0 : melt > 0.012 ? 1.0 : 0.0, length(v));
}
void clotSplat(int n, inout vec4 a, inout vec4 b){
    if(u_time - a.z < 0.15) return;
    for(int j = n; j < 1024 + NIL; j += 32){
        ivec2 at = ivec2(j & 511, CLOT_AT + 2 + (j >> 9));
        vec4 d = cell(at), e = cell1(at);
        if(d.w <= a.z || u_time - d.w > 0.4 || d.w <= 0.0 || e.z > 0.5) continue;
        bool great = j < 512;
        int i = great ? j / BEADS : GREAT + (j - 512) / PAIR;
        float k = float(great ? j % BEADS : (j - 512) % PAIR);
        Rope r = rope(i);
        vec3 v = paceOf(r, k);
        a = vec4(d.xz, u_time, ballOf(r, k)); b = vec4(0.55 + 0.40 * exp(-(d.w - r.when) / 4.0), v.xz, float(j));
        return;
    }
}
// ---- CLOTS end
// ---- BRANDS (the stones that burn): rows BRAND_AT on, and their cells of SPLAT_AT
// Did piece n strike rock in the last tick, and how: x how hard and hot, y how hot, z how large.
vec3 struckNow(int n, float dt){
    ivec2 at = ivec2(n & 511, BLOWS + (n >> 9));
    vec4 S = cell(at);
    if(u_time - S.w > 1.5 * dt) return vec3(0.0);
    vec4 S1 = cell1(at), size = told(AT_SIZE, n);
    if(S1.y > 0.5) return vec3(0.0);
    float hot = heatOf(n, S.w - cell1(at - ivec2(0, 2 * EACH)).w);
    return vec3(min(S1.x, 3.0) * smoothstep(0.18, 0.60, hot), hot, size.x);
}
void brands(ivec2 c, float dt, inout vec4 a, inout vec4 b){
    if(u_tick < 0.5){ a = c.y == BRAND_AT && c.x < LISTED ? vec4(-1.0, 0.0, 0.0, 0.0) : vec4(0.0, 0.0, 0.0, -99.0); b = c.y == BRAND_AT && c.x < LISTED ? vec4(-1.0, 0.0, 0.0, 0.0) : vec4(0.0); }
    if(c.y > BRAND_AT){                                              // where they were
        int q = 512 * (c.y - BRAND_AT - 1) + c.x, n = q / MARKS;
        float turn = floor(u_time / APART);
        if(n >= LISTED || int(mod(turn, float(MARKS))) != q % MARKS || a.w > turn * APART - 1.5 * dt) return;
        int g = int(floor(cell(ivec2(n, BRAND_AT)).x + 0.5));
        ivec2 at = ivec2(g & 511, ROCKS + (g >> 9));
        a = g < 0 ? vec4(0.0, 0.0, 0.0, -99.0) : vec4(cell(at).xyz, u_time - dt); b = g < 0 ? vec4(0.0) : vec4(cell1(at).xyz, cell(at).w);
        return;
    }
    if(c.x < LISTED){                                                // which they are: the best that comes after the one before
        bool soon = NEXT > IS && AHEAD < 1.0 && (u_drops.x < 0.5 || SINCE > 11.0);
        float drop = u_drops.x + (soon ? 1.0 : 0.0), from = soon ? IS : WAS, to = soon ? NEXT : IS, below = 1e9;
        if(drop < 0.5 || b.x == drop) return;
        if(c.x > 0){ if(cell1(c - ivec2(1, 0)).x != drop) return; below = cell(c - ivec2(1, 0)).w; }
        a = vec4(-1.0, 0.0, 0.0, 0.0); b = vec4(drop, 0.0, 0.0, 0.0);
        for(int n = 0; n < PIECES + NIL; n++){
            vec4 me = told(AT_PIECE, n), size = told(AT_SIZE, n);
            if(me.w < -0.5) break;
            if(size.x < 0.014) continue;
            int k = int(me.w + 0.5);
            vec4 how = told(AT_BLOCK + 1, k);
            int whose = int(how.w + 0.5), br = whose / CELLS;
            float strong = told(1, whose - br * CELLS)[br];
            if(strong <= from || strong > to) continue;
            float hot = heatOf(n, 0.0), ranks = size.x * (how.y > 0.5 && size.z < 0.5 ? 1.5 : 1.0) * (0.10 + hot * hot) + 1e-8 * float(n);
            if(ranks < below && ranks > a.w) a = vec4(n, hot, size.x, ranks);
        }
        return;
    }
    if(c.x < HIT_AT){ a = b = vec4(0.0); return; }
    int e = (c.x - HIT_AT) % BLOWN, who = -1;                         // the strikes: a cell takes the hardest of its own stones' as soon as the embers of the last one are out
    ivec2 own = ivec2(HIT_AT + e, BRAND_AT);
    if(u_time - cell(own).w < burstFor(cell1(own).x) + 0.1) return;
    vec3 best = vec3(0.16, 0.0, 0.0);
    for(int n = e; n < PIECES + NIL; n += BLOWN){ vec3 s = struckNow(n, dt); if(s.x > best.x){ best = s; who = n; } }
    if(who < 0) return;
    ivec2 at = ivec2(who & 511, BLOWS + (who >> 9));
    if(c.x < HIT_AT + BLOWN){ a = cell(at); b = vec4(best, 0.0); } else { a = vec4(cell1(at - ivec2(0, 2 * EACH)).xyz, who); b = vec4(0.0); }
}
// The large hot ones leave a little lava where they strike hard.
void stoneSplat(int n, inout vec4 a, inout vec4 b){
    if(u_tick < 0.5 || u_time - a.z < 0.15) return;
    vec3 best = vec3(0.45, 0.0, 0.0);
    int who = -1;
    for(int m = n; m < PIECES + NIL; m += 32){ vec3 s = struckNow(m, u_tick_dt); if(s.z > 0.016 && s.x > best.x){ best = s; who = m; } }
    if(who < 0) return;
    ivec2 at = ivec2(who & 511, BLOWS + (who >> 9));
    vec4 S = cell(at), V = cell1(at - ivec2(0, 2 * EACH));
    a = vec4(S.x, S.z, S.w, 0.42 * best.z * smoothstep(0.25, 0.80, best.y)); b = vec4(best.y, V.x, V.z, who);
}
// ---- BRANDS end
// ---- FLOWS (the lava that runs): rows FLOW_AT on
// Its skin is carried along: where each place of it was when it was last taken up anew, twice, half a turn apart. a: those two places (as in P); b: how long ago the skin there was torn open, how much light falls there
vec4 carried(ivec2 c, vec2 by, int field){                           // the field at c + by cells, smoothly
    vec2 at = vec2(c - ivec2(0, FLOW_AT + FLOW_ROWS)) + by, i = floor(at), f = at - i;
    vec2 w[4] = vec2[4](f * (-0.5 + f * (1.0 - 0.5 * f)), 1.0 + f * f * (-2.5 + 1.5 * f), f * (0.5 + f * (2.0 - 1.5 * f)), f * f * (-0.5 + 0.5 * f)), e = 1.0 - f;
    w[0] = mix(w[0], e * e * e / 6.0, 0.20); w[1] = mix(w[1], 2.0 / 3.0 - 0.5 * f * f * (2.0 - f), 0.20); w[2] = mix(w[2], 2.0 / 3.0 - 0.5 * e * e * (2.0 - e), 0.20); w[3] = mix(w[3], f * f * f / 6.0, 0.20);          // (a fifth of a softer one: it takes away what the grid would ring with)
    vec4 sum = vec4(0.0);
    for(int y = 0; y < 4; y++) for(int x = 0; x < 4; x++){
        ivec2 g = ivec2(clamp(int(i.x) + x - 1, 0, 511), FLOW_AT + FLOW_ROWS + clamp(int(i.y) + y - 1, 0, FLOW_ROWS - 1));
        sum += w[x].x * w[y].y * (field == 0 ? cell(g) : cell1(g));
    }
    return sum;
}
// The gentle ground before the mountain has the beds of older flows. They wander, part and meet, and what runs keeps together in them. How much higher the rock is there, for the lava alone (a bed is lower, the banks beside
// it are higher, and all of it is rough): the ground is drawn without them, so what runs stands on it with a blunt edge, as such flows do.
float beds(vec2 P){
    float low = lower(P.y), s = 13.0 * u_seed, d = 0.0;
    if(low <= 0.0) return 0.0;
    vec2 w = vec2(tnoise(vec3(P * 0.80, s + 31.0)), tnoise(vec3(P * 0.80, s + 37.0))) - 0.5, v = vec2(tnoise(vec3(P * 2.7, s + 41.0)), tnoise(vec3(P * 2.7, s + 43.0))) - 0.5;
    for(int k = 0; k < 2 + NIL; k++){
        float side = k == 0 ? 1.0 : -1.0, u = (P.x * (1.0 + 0.10 * (P.y + 4.5)) + side * 0.18 * (P.y + 5.0) + 0.75 * w[k] + 0.24 * v[k]) * 1.3 + 0.37 * float(k) + s, e = abs(fract(u) - 0.5) / 1.3;
        d = max(d, smoothstep(0.17, 0.35 * 0.17, e * (1.0 + 0.8 * v[1 - k])));
    }
    return low * (0.045 * (1.0 - d) - 0.04 * d + 0.022 * (tnoise(vec3(P * 8.0, s + 47.0)) - 0.5) + 0.5 * 0.022 * (tnoise(vec3(P * 21.0, s + 53.0)) - 0.5));
}
float cake(vec2 e, float r, float who){ return r * (1.5 + 1.6 * tnoise(vec3(2.2 * e / max(length(e), 1e-4), who))); }          // how far what fell there with a radius of r has spread to that side
ivec2 c_(ivec2 at, ivec2 by){ return ivec2(clamp(at.x + by.x, 0, 511), FLOW_AT + FLOW_ROWS + clamp(at.y - FLOW_AT + by.y, 0, FLOW_ROWS - 1)); }
void skins(ivec2 at, float dt, inout vec4 a, inout vec4 b){          // at: the cell of the first half
    vec2 P = FLOW_LOW + (vec2(at.x, at.y - FLOW_AT) + 0.5) * FLOW_CELL;
    if(u_tick < 0.5){ a = P.xyxy; b = vec4(14.0, 0.0, 0.0, 0.0); return; }
    if(IS <= 0.0) return;
    vec4 l = cell(at), m = cell1(at);
    if((int(u_tick) & 3) == 3){
        ivec2 c = at + ivec2(0, FLOW_ROWS);
        float p = round_(vec2(P.x, -OVAL.y * P.y), POOL, m.z), go = length(m.xy);
        vec2 by = -rides(m.xy) * mix(1.0, 0.30, smoothstep(1.05, 0.75, p)) * 4.0 * dt / FLOW_CELL;
        if(dot(by, by) > 1e-8){ a = carried(c, by, 0); b.x = max(carried(c, by, 1).x, 0.0); }
        // what a kick sends over the lip: a wave that runs down on it, faster than all else, and is gone within a second or so
        b.z = go > 0.01 ? clamp(carried(c, -m.xy / go * 0.50 * smoothstep(0.012, 0.05, go) * 4.0 * dt / FLOW_CELL, 1).z, 0.0, 1.5) * exp(-4.0 * dt / 1.2) : 0.0;
        if(p > 0.72 && p < 1.04) for(int k = 0; k < KEPT + NIL; k++){ vec4 o = cell(ivec2(16 + k, 0)); float ago = u_time - o.x; if(ago >= 0.0 && ago < 0.09) b.z = max(b.z, sat(1.25 * o.z)); }
        b.x += 4.0 * dt;
        vec4 vE = cell1(at + ivec2(1, 0)), vW = cell1(at - ivec2(1, 0)), vN = cell1(ivec2(at.x, min(at.y + 1, FLOW_AT + FLOW_ROWS - 1))), vS = cell1(ivec2(at.x, max(at.y - 1, FLOW_AT)));
        float torn = 1.5 * (length(vE.xy - vW.xy) + length(vN.xy - vS.xy)) / (2.0 * FLOW_CELL), opens = 0.5 * min(0.09 * max(torn - 0.5, 0.0), 0.45) * smoothstep(0.35, 0.80, l.z);
        opens += 0.4 * b.z;
        // before the mountain it is quick only in its channels, and there it stays open; and it tears where it goes over the edge into the sea
        float off = P.y - cell(ivec2(at.x, SEA_AT)).x;
        opens += smoothstep(0.03, 0.11, go) * smoothstep(0.40, 0.70, l.z) * (0.22 * smoothstep(-3.2, -4.6, P.y) * (1.0 - 0.6 * cell(ivec2(14, 0)).x) + 0.9 * smoothstep(0.16, 0.02, off));
        if(p < 1.1){
            opens += 1.2 * bell(p / 0.35);
            for(int k = 0; k < KEPT + NIL; k++){
                vec4 o = cell(ivec2(16 + k, 0));
                float ago = u_time - o.x, d = cell1(ivec2(16 + k, 0)).x;
                if(ago < 0.4 && d > 0.0) for(int j = 0; j < SPOUTS + NIL; j++){ vec4 z = spout(o.y, j, poolOf(d), o.z); vec2 e = (vec2(P.x, -OVAL.y * P.y) - z.xy) / z.z; float g = ago - lagOf(o.y, j); if(g > 0.03 && g < 0.16 && dot(e, e) < 1.4) opens += 30.0; }
            }
        }
        b.x *= exp(-4.0 * dt * opens);
        for(int k = 0; k < 2; k++){ float f = fract(u_time / ANEW + 0.5 * float(k)); if(f < 4.5 * dt / ANEW){ if(k == 0) a.xy = P; else a.zw = P; } }
    }
    if(cell(ivec2(64, SPLAT_AT)).x > 0.5) for(int n = 0; n < 16 + NIL; n++){ vec4 o = cell(ivec2(65 + n, SPLAT_AT)); if(o.w <= 0.0) break; vec2 e = P - o.xy; if(dot(e, e) < sq(cake(e, o.w, cell1(ivec2(65 + n, SPLAT_AT)).w))) b.x = 0.0; }
    else if(l.y < 0.002) b.x = 14.0;                                      // (at its edges it is cold)
    // after the last break a hump on which it stands still, with fire running by on both sides, is undermined, sinks and goes under
    if(IS > 2.5 && SINCE > 4.0 && SINCE < 34.0 && length(m.xy) < 0.035){
        float both = 1.0;
        for(int k = 0; k < 2; k++){ float one = 0.0; for(int j = 1; j < 4; j++){ ivec2 o = at + ivec2((k == 0 ? -4 : 4) * j, 0); if(o.x < 0 || o.x > 511) continue; vec4 e = cell(o); one = max(one, smoothstep(0.45, 0.60, e.z) * smoothstep(0.008, 0.016, e.y) * smoothstep(0.03, 0.07, length(cell1(o).xy))); } both *= one; }
        b.w = min(b.w + dt * 0.016 * both, 0.07);
    } else if(u_tick < 0.5 || (IS > WAS && SINCE < 0.1)) b.w = 0.0;
    // its light on the ground beside it: what the cells round it have, a little less
    vec4 E = cell1(c_(at, ivec2(1, 0))), W = cell1(c_(at, ivec2(-1, 0))), N = cell1(c_(at, ivec2(0, 1))), S = cell1(c_(at, ivec2(0, -1)));
    b.y = max(0.25 * (E.y + W.y + N.y + S.y) * 0.988, l.y > 0.003 ? l.z * l.z : 0.0);
}
// Lava is a thick liquid that does not move at all until it is heaped high enough (h_: what it holds). The hotter the quicker. All follows from that: it runs together in the gullies, leaves banks where it is thin and cold,
// piles up before a ridge, goes round it or over it, falls over steps, and its front is blunt and creeps.
// What goes over from the cell A to the cell B beside it in a tick, as thickness of A's; less than 0: the other way. across: how the surface falls along the edge between them. (Both work out the same.)
const float MOST_ = 0.24;                                            // no lava goes faster than that, units a second
float over_(vec4 A, vec4 B, float across, float low, float dt){
    float s = (A.x + A.y - B.x - B.y) / FLOW_CELL;
    vec4 U = s > 0.0 ? A : B;
    float h = min(max(A.x + A.y, B.x + B.y) - max(A.x, B.x), U.y);    // (so deep it stands over the step between the two)
    if(h < 1e-4) return 0.0;
    float cold = 1.0 - U.z, S = sqrt(s * s + across * across), x = 0.0026 * mix(1.0, 0.3, min(low, 1.0)) * exp(3.4 * cold) / max(S * h, 1e-6);
    if(x >= 1.0) return 0.0;
    float d = min(230.0 * mix(1.0, 8.0, min(low, 1.0)) * (1.0 + 2.5 * max(low - 1.0, 0.0)) * exp(-3.6 * cold) * h * h * h * (1.0 - 1.5 * x + 0.5 * x * x * x), 0.21 * FLOW_CELL * FLOW_CELL / dt), q_ = clamp(d * s, -MOST_ * h, MOST_ * h);
    return clamp(q_ * dt / FLOW_CELL, -0.22 * B.y, 0.22 * A.y);
}
vec4 lava_(ivec2 c, ivec2 by){ return cell(ivec2(clamp(c.x + by.x, 0, 511), clamp(c.y + by.y, FLOW_AT, FLOW_AT + FLOW_ROWS - 1))); }
void flows(ivec2 c, float dt, inout vec4 a, inout vec4 b){
    int row = c.y - FLOW_AT;
    if(row >= FLOW_ROWS){ skins(ivec2(c.x, c.y - FLOW_ROWS), dt, a, b); return; }
    vec2 P = FLOW_LOW + (vec2(c.x, row) + 0.5) * FLOW_CELL, u = vec2(P.x, -OVAL.y * P.y);
    // the rock: as it is drawn. Once, and while a break is under way each cell again sixteen times a second. Where it goes the lava on it goes with it; and what lies bare then, near the vent, is molten: it pours out at once
    bool anew = u_tick < 0.5;
    if(anew || (IS > 0.0 && SINCE < 34.0 && ((int(u_tick) ^ (c.x + 5 * c.y)) & 15) == 0)){
        ASK = -1e3; BARE = true;
        float z = height(P, 1.0);
        if(anew) a = b = vec4(0.0);
        if(z < a.x - 0.03) a.yzw = SINCE < 6.0 ? vec3(min(0.6 * (a.x - z), IS > 1.5 ? 0.050 : 0.085) * smoothstep(IS > 1.5 ? 1.9 : 3.4, 0.9, round_(u, poolOf(IS), WANDERS)) * smoothstep(-0.7, -0.1, (u.y - poolOf(IS).y) / poolOf(IS).z), 1.0, 0.0) : vec3(0.0);
        a.x = z - cell1(c + ivec2(0, FLOW_ROWS)).w + (z > 0.0 ? max(beds(P) * smoothstep(0.0, 0.015, z), min(0.006 - 0.75 * z, 0.0)) : 0.0); b.z = WANDERS;
        if(anew) return;
    }
    if(IS <= 0.0) return;
    vec4 E = lava_(c, ivec2(1, 0)), W = lava_(c, ivec2(-1, 0)), N = lava_(c, ivec2(0, 1)), S = lava_(c, ivec2(0, -1));
    float p = round_(u, POOL, b.z), rises = 0.0, top = -9.0;
    if(p < 1.0){                                                     // the lake: it is held as high as the vent holds it. A kick lifts it, and it brims over
        for(int k = 0; k < KEPT + NIL; k++){ vec4 o = cell(ivec2(16 + k, 0)); float t = u_time - o.x; if(t < 1.0) rises = max(rises, 0.060 * o.z * smoothstep(0.0, 0.06, t) * exp(-t / 0.16)); }
        top = lying(u, HURT) + 0.005 + (0.150 * sat(cell(ivec2(16 + KEPT, 0)).x) + rises) * mix(1.0, 0.75, smoothstep(0.55, 0.90, p)) - 0.07 * cell(ivec2(14, 0)).x + 0.17 * (1.0 - p * p) - 2.6 * sq(max(p - 0.90, 0.0));
    }
    if(a.y + E.y + W.y + N.y + S.y > 1e-5){
        vec4 NE = lava_(c, ivec2(1, 1)), NW = lava_(c, ivec2(-1, 1)), SE = lava_(c, ivec2(1, -1)), SW = lava_(c, ivec2(-1, -1));
        float n = N.x + N.y, s = S.x + S.y, e = E.x + E.y, w = W.x + W.y, k = 0.25 / FLOW_CELL;
        vec4 out_ = vec4(over_(a, E, (n + NE.x + NE.y - s - SE.x - SE.y) * k, eases(P.y), dt), over_(a, W, (n + NW.x + NW.y - s - SW.x - SW.y) * k, eases(P.y), dt), over_(a, N, (e + NE.x + NE.y - w - NW.x - NW.y) * k, eases(P.y + 0.5 * FLOW_CELL), dt), over_(a, S, (e + SE.x + SE.y - w - SW.x - SW.y) * k, eases(P.y - 0.5 * FLOW_CELL), dt));
        vec4 in_ = max(-out_, 0.0);
        float gone = dot(max(out_, 0.0), vec4(1.0)), h = max(a.y - gone + dot(in_, vec4(1.0)), 0.0);
        if(h > 1e-5) a.z = ((a.y - gone) * a.z + dot(in_, vec4(E.z, W.z, N.z, S.z))) / h; else a.z = 0.0;
        vec2 v = 0.5 * vec2(out_.x - out_.y, out_.z - out_.w) * FLOW_CELL / dt / max(h, 0.006);
        b.xy += (v - b.xy) * (1.0 - exp(-dt / 0.07));
        a.y = h;
        a.z *= exp(-dt * 0.00045 * (1.0 + 8.0 * cell(ivec2(14, 0)).x) / (h + 0.006) * mix(1.0, (0.05 + 0.05 * cell(ivec2(14, 0)).x) * min(0.03 / (h + 0.006), 3.0), lower(P.y)));          // (and when the fire goes down at the end, sooner)
    } else b.xy = vec2(0.0);
    if(top > -8.0 && p < 0.93){ a.y = max(top - a.x, 0.0); a.z += (1.0 - a.z) * (1.0 - exp(-dt / 0.2)); }
    if(cell(ivec2(64, SPLAT_AT)).x > 0.5) for(int n = 0; n < 16 + NIL; n++){          // what a clot or a hot stone has just left here: a cake with a ragged edge, there within a tenth of a second
        vec4 o = cell(ivec2(65 + n, SPLAT_AT)), hot = cell1(ivec2(65 + n, SPLAT_AT));
        if(o.w <= 0.0) break;
        vec2 e = P - o.xy;
        float R = max(cake(e, o.w, hot.w), 1.2 * FLOW_CELL), q = dot(e, e) / sq(R);
        if(q < 1.0){ float more = 2.667 * o.w * sq(o.w / R) * (1.0 - q) * dt / 0.10; a.z = (a.y * a.z + more * hot.x) / (a.y + more); a.y += more; }
    }
    if(row < 5 || a.x < -0.02) a.y *= 0.97;                          // (the end of the grid, and the sea)
    a.w = a.y > 0.003 ? a.w + dt : 0.0;
    b.w += (a.y - b.w) * (1.0 - exp(-dt / 1.2));
}
// ---- FLOWS end
// ---- SHORE: row SEA_AT, a cell for each column of the grid of the lava that runs. a: where the sea begins there (z, as in P), how much lava goes into it there now (its thickness times how fast it goes, units squared a
// second, over the last third of a second), how hot that is, when the first of it came (-1: never yet); b: the same as a.y over a tenth of a unit to both sides, how much has gone in there in all, 0, 0
void shores(ivec2 c, float dt, inout vec4 a, inout vec4 b){
    float X = FLOW_LOW.x + (float(c.x) + 0.5) * FLOW_CELL;
    if(u_tick < 0.5){ a = vec4(coast(X + AT.x) - AT.z, 0.0, 0.0, -1.0); b = vec4(0.0); }
    if(IS <= 0.0) return;
    float now = 0.0, hot = 0.0;
    int row = int((a.x - FLOW_LOW.y) / FLOW_CELL);
    for(int k = 0; k < 6 + NIL; k++){ ivec2 g = ivec2(c.x, FLOW_AT + row + 1 + k); vec4 l = cell(g); float much = l.y * max(-cell1(g).y, 0.0) * smoothstep(0.25, 0.45, l.z); if(much > now){ now = much; hot = l.z; } }
    a.y += (now - a.y) * (1.0 - exp(-dt / 0.33));
    if(now > 0.0) a.z += (hot - a.z) * (1.0 - exp(-dt / 0.33));
    if(a.w < 0.0 && a.y > 0.0002) a.w = u_time;
    b.y += dt * now;
    float sum = 0.0, all = 0.0;
    for(int k = -8; k <= 8; k++){ float w = exp(-0.02 * float(k * k)); sum += w * cell(ivec2(clamp(c.x + k, 0, 511), SEA_AT)).y; all += w; }
    b.x = sum / all;
}
// ---- SHORE end
// ---- STEAM: rows PLUME_AT and the next, a cell a puff of what rises where lava goes into the sea
// One of the columns where lava goes in, the more goes in there the likelier (more: how much that counts). all: how much goes in altogether, units cubed a second.
int mouthOf(float r, float more, out float all){
    float sum = 0.0, to = 0.0;
    all = 0.0;
    for(int k = 0; k < 512 + NIL; k++){ float f = cell(ivec2(k, SEA_AT)).y; all += f * FLOW_CELL; to += f > 1e-5 ? pow(f, more) : 0.0; }
    to *= r;
    for(int k = 0; k < 512 + NIL; k++){ float f = cell(ivec2(k, SEA_AT)).y; if(f <= 1e-5) continue; sum += pow(f, more); if(sum >= to) return k; }
    return 256;
}
// Row 1: where, how large; how fast, when it was born. Row 2: how thick, its number, how much the lava lights it, how much of the moon gets to it; which way it rolls and how far it has, how strong the place is that it came
// from, how strong the kick was. All else follows from its number and those.
void plumes(ivec2 c, float dt, inout vec4 a, inout vec4 b){
    a = b = vec4(0.0);
    if(u_tick < 0.5 || IS <= 0.0) return;
    int row = c.y - PLUME_AT, i = c.x;
    if(i >= BOX_AT){                                                 // the part of the picture it takes up, as x / z and y / z from where we stand, and about how far off it is
        if(row == 0) return;
        if(i == BOX_AT){ a = cell(ivec2(BOX_AT + 1, c.y)); b = cell1(ivec2(BOX_AT + 1, c.y)); return; }
        a = vec4(9.0, 9.0, -9.0, -9.0); EYEAT = standsAt(u_time);
        for(int n = 0; n < TILE_AT + NIL; n++){
            vec4 P = cell(ivec2(n, PLUME_AT));
            if(P.w <= 0.0) continue;
            vec3 e = P.xyz + vec3(AT.x, 0.0, AT.z) - EYEAT;
            float wide = 1.55 * P.w / (e.z - P.w) + 0.006;
            a = vec4(min(a.xy, e.xy / e.z - wide), max(a.zw, e.xy / e.z + wide)); if(n < RISEN) b.xy += vec2(P.z, 1.0);
        }
        for(int k = 0; k < 128 + NIL; k++){                          // (and the bank along all the water that lava goes into)
            ivec2 g = ivec2(4 * k, SEA_AT);
            if(cell1(g).x < 1e-6) continue;
            vec3 e = vec3(FLOW_LOW.x + (float(g.x) + 0.5) * FLOW_CELL + AT.x, 0.0, cell(g).x + AT.z) - EYEAT;
            a = vec4(min(a.xy, vec2(e.x - 0.10, e.y - 0.02) / e.z), max(a.zw, vec2(e.x + 0.10, e.y + 0.24) / e.z));
        }
        b = vec4(b.y > 0.0 ? b.x / b.y : cell(ivec2(256, SEA_AT)).x, 0.0, 0.0, 0.0);
        return;
    }
    if(i >= TILE_AT){                                                // who stands before this tile
        int n = i - TILE_AT;
        if(n >= TILED) return;
        n += TILED * row;
        vec4 box = cell(ivec2(BOX_AT + 1, PLUME_AT + 1));
        if(box.z <= box.x) return;
        EYEAT = standsAt(u_time);
        vec2 size = (box.zw - box.xy) / vec2(TILES_X, TILES_Y), lo = box.xy + size * vec2(n % TILES_X, n / TILES_X);
        for(int k = 0; k < TILE_AT + NIL; k++){
            vec4 P = cell(ivec2(k, PLUME_AT));
            if(P.w <= 0.0) continue;
            vec3 e = P.xyz + vec3(AT.x, 0.0, AT.z) - EYEAT;
            vec2 m = e.xy / e.z, off = max(max(lo - m, m - lo - size), 0.0);
            if(dot(off, off) >= sq(1.55 * P.w / (e.z - P.w) + 0.005)) continue;
            float bit = exp2(float(k % 24));
            int word = k / 24;
            if(word < 4) a[word] += bit; else b[word - 4] += bit;
        }
        return;
    }
    vec4 A = cell(ivec2(i, PLUME_AT)), B = cell1(ivec2(i, PLUME_AT)), K = cell(ivec2(i, PLUME_AT + 1)), L = cell1(ivec2(i, PLUME_AT + 1));
    bool stone = i >= RISEN + COUGHS, kick = i >= RISEN && !stone, fresh = false;
    vec4 from = vec4(0.0);
    float later = 0.0, hit = 0.0, every = i < BRIEF ? 3.6 : i < MIDDLING ? 7.0 : 13.4;
    if(stone){                                                       // (the first eight that are free take a splash that none of the others has yet)
        int g = -1;
        for(int j = 2; j >= 0; j--) if(u_time - cell1(ivec2(RISEN + COUGHS + 8 * j, PLUME_AT)).w > 9.0) g = j;
        if(g == (i - RISEN - COUGHS) / 8) for(int n = 0; n < STEAM + NIL; n++){
            vec4 s = cell(ivec2(n, SPLASH));
            float ago = u_time - s.z, hot = cell1(ivec2(n, SPLASH)).x;
            if(s.w < 0.10 || ago < 0.0 || ago > 0.10 || hot < 0.12) continue;
            bool has = false;
            for(int j = 0; j < 3 + NIL; j++) if(abs(cell1(ivec2(RISEN + COUGHS + 8 * j, PLUME_AT + 1)).w - s.z) < 1e-3) has = true;
            if(!has){ fresh = true; from = s; hit = hot; }
        }
    } else if(!kick){                                                // (each has its turn, evenly spread over those of its kind that its vent has, and is gone when that comes again)
        int from_ = i < BRIEF ? 0 : i < MIDDLING ? BRIEF : MIDDLING, own = (i - from_) / int(VENTS);
        fresh = fract(u_time / every + (float(own) + 0.35 * hash21(vec2(i, 267.0))) / (i < MIDDLING ? 6.0 : 7.0) + 0.39 * float(i % int(VENTS))) * every < dt;
    }
    else {
        vec4 k = u_beats[0];
        float ks = k.x + u_late;
        hit = smoothstep(0.10, 0.70, k.w) * (0.45 + 0.55 * u_energy);
        if(k.z != cell(ivec2(LIST, 39)).x && ks >= 0.0 && ks < 0.08 && hit > 0.12){          // (the first eight that are free)
            int g = (i - RISEN) / 8;
            fresh = true;
            for(int j = 0; j <= g + NIL; j++){ bool rests = u_time - cell1(ivec2(RISEN + 8 * j, PLUME_AT)).w > 6.0; if(rests == (j < g)) fresh = false; }
            later = -ks + 0.030 * float(i % 8) * (0.5 + hash21(vec2(i, 265.0 + k.z)));
        }
    }
    if(fresh){
        vec3 h = hash33(vec3(i, 261.0, floor(u_time * 97.0))), g = hash33(vec3(i, 262.0, floor(u_time * 97.0)));
        float all;
        mouthOf(0.0, 0.5, all);
        // the vents: the more goes in the more of them there are, side by side along all of it, so that no large mouth is without; each stays where it is for a while and has puffs of its own, as many a second whatever goes in:
        // so what comes out of one is a column and not a row of balls. What a kick throws up goes up in them
        float many = clamp(ceil(all / 0.0007), 1.0, VENTS), v = kick ? float((i % 8) % int(many)) : float(i % int(VENTS)), turn = floor(u_time / 12.0 + 0.37 * v);
        A = K = L = vec4(0.0); B = vec4(0.0, 0.0, 0.0, u_time + later);
        if(stone){
            float k = float(i % 8);
            B = vec4(0.03 * (h.x - 0.5), 0.05, 0.0, from.z + 0.20 + 0.42 * k + 0.25 * h.y);
            A = vec4(from.x + 0.05 * (g.x - 0.5), 0.004, from.y + 0.04 * (g.y - 0.5), 0.01);
            K = vec4(0.0, float(i) + 512.0 * floor(mod(u_time * 13.0, 997.0)) + g.y, 0.0, 1.0);
            L = vec4(TAU * g.z, 0.0, min(0.25 + 0.75 * hit, 1.0) * min(from.w / 0.45, 1.0) * (1.0 - 0.07 * k), from.z);
        } else
        if(all > 2e-6 && v < many){
            int x = mouthOf((v + 0.15 + 0.70 * hash21(vec2(v, 266.0 + turn))) / many, 0.6, all);
            float p = 0.0;                                           // how much goes in about there
            for(int k = -10; k <= 10; k++) p += cell(ivec2(clamp(x + k, 0, 511), SEA_AT)).y;
            p = min(p * FLOW_CELL / 0.0011, 1.4) * (0.22 + 0.78 * (1.0 - exp(-(u_time - max(cell(ivec2(x, SEA_AT)).w, 0.0)) / 6.0)));          // (a wisp when the first of it touches)
            A = vec4(FLOW_LOW.x + (float(x) + 0.5) * FLOW_CELL + (0.030 + 0.050 * min(p, 1.0)) * (h.y + h.z - 1.0), 0.004, cell(ivec2(x, SEA_AT)).x - 0.010 - 0.035 * g.x, 0.01);
            K = vec4(0.0, float(i) + 512.0 * floor(mod(u_time * 13.0, 997.0)) + g.y, 0.0, 1.0);
            L = vec4(TAU * g.z, 0.0, p, hit);
            B.xyz = vec3(0.03 * (g.x - 0.5), 0.05, 0.0);
        }
    }
    float t = u_time - B.w;
    if(A.w > 0.0 && t >= 0.0){
        vec3 h = hash33(vec3(floor(K.y), 263.0, 5.0));
        float q = sqrt(min(L.z, 1.0)), lives, grows, up, thick, first;
        if(stone){ lives = 2.8 + 2.4 * h.x; grows = (0.080 + 0.065 * h.y) * (0.5 + 0.5 * q); up = (0.12 + 0.06 * h.z) * (0.5 + 0.5 * q); thick = 0.22 + 0.45 * q; first = 0.35; }
        else if(kick){ lives = 3.6 + 2.3 * h.x; grows = (0.070 + 0.100 * h.y) * (0.45 + 0.55 * q) * (0.6 + 0.5 * L.w); up = (0.16 + 0.24 * h.z) * (0.5 + 0.5 * q) * (0.5 + 0.6 * L.w); thick = (0.6 + 0.4 * q) * (0.5 + 0.5 * L.w); first = 0.10; }
        else {                                                       // (large ones take the small ones in: of what leaves the water half is not needed any more by the time the rest has grown)
            float rank = i < BRIEF ? 0.0 : i < MIDDLING ? 1.0 : 2.0;
            lives = rank < 0.5 ? 2.4 + 1.1 * h.x : rank < 1.5 ? 4.8 + 2.0 * h.x : 7.5 + 5.6 * (0.30 * h.x + 0.70 * q);
            grows = mix(0.075, 0.24, q) * (0.75 + 0.50 * h.y) * (rank < 0.5 ? 0.55 : rank < 1.5 ? 0.78 : 1.10); up = mix(0.080, 0.27, q) * (0.88 + 0.24 * h.z); thick = 0.5 + 0.5 * q; first = 0.30;
        }
        float x = t / lives;
        vec3 w = 2.3 * A.xyz + vec3(0.0, -0.30 * u_time, 0.11 * u_time);
        w = vec3(tnoise(w), tnoise(w.yzx + 5.0), tnoise(w.zxy + 9.0)) - 0.5;
        // it is quick at first and ever slower; the higher the more the wind has it
        float late = 2.4, air_ = 0.45 + 1.9 * A.y;
        vec3 want = vec3(WIND.x * air_, up * ((kick ? 0.12 : 0.24) + 0.80 * exp(-t / late)), WIND.z * air_) + w * vec3(0.13, 0.05, 0.09) * smoothstep(0.0, 2.0, t);
        B.xyz += (want - B.xyz) * (1.0 - exp(-4.0 * dt));
        A.xyz += B.xyz * dt;
        A.y = max(A.y, 0.004);
        A.w = 0.020 + 0.34 * grows + (0.66 * grows) * (1.0 - exp(-t / 2.4)) + 0.0085 * t;
        K.x = thick * smoothstep(0.0, first, t) * exp(-1.9 * x * x - 0.5 * x) * smoothstep(1.0, 0.62, x);
        L.y += dt * (0.55 * length(B.xyz) / max(A.w, 0.03) + 0.04);
        // the lava's light on it: what goes into the sea about there, and the streams behind
        float at = (A.x - FLOW_LOW.x) / FLOW_CELL, sum = 0.0, all = 0.0, back = 0.0;
        for(int k = -8; k <= 8; k++){ float w_ = exp(-0.030 * float(k * k)); sum += w_ * cell(ivec2(clamp(int(at) + 3 * k, 0, 511), SEA_AT)).y; all += w_; }
        int shore_ = FLOW_AT + FLOW_ROWS + int((cell(ivec2(clamp(int(at), 0, 511), SEA_AT)).x - FLOW_LOW.y) / FLOW_CELL);
        for(int k = 0; k < 6 + NIL; k++) back += cell1(ivec2(clamp(int(at) + 5 * (k % 3) - 5, 0, 511), shore_ + 3 + 9 * (k / 3) + 4 * (k % 3))).y / 6.0;
        float shines = stone ? 0.8 * exp(-max(u_time - L.w, 0.0) / 0.7) : 1.0 - exp(-(sum / all / 0.0014 + 1.0 * back));
        K.z += (shines - K.z) * (1.0 - exp(-dt / (t < 0.1 ? 0.01 : 0.35)));
        // and the moon's: what of the others stands in its way
        float before = 0.0;
        vec3 rim = normalize(vec3(0.80, 0.46, -0.38));
        for(int n = 0; n < TILE_AT + NIL; n++){
            vec4 P = cell(ivec2(n, PLUME_AT));
            if(P.w <= 0.0 || n == i) continue;
            vec3 e = P.xyz - A.xyz;
            float along = dot(e, rim);
            if(along > 0.0) before += cell(ivec2(n, PLUME_AT + 1)).x * exp(-(dot(e, e) - along * along) / sq(0.62 * P.w)) * smoothstep(0.0, 0.5, along / (P.w + A.w)) * min(P.w / 0.10, 1.4);
        }
        K.w += (exp(-0.55 * before) - K.w) * (1.0 - exp(-dt / 0.30));
        if(x >= 1.0) A.w = K.x = 0.0;
    }
    a = row == 0 ? A : K; b = row == 0 ? B : L;
}
// ---- STEAM end
// ---- SURF: row SURF_AT, what happens where the lava meets the water: a cell a burst
void surfs(int i, float dt, inout vec4 a, inout vec4 b){
    bool blast_ = i < SPITS + LESSER, burns_ = i >= CATCH_AT && i < CATCH_AT + CATCHES;
    if(u_tick < 0.5){ a = blast_ ? vec4(0.0, 0.0, -99.0, 0.0) : burns_ ? vec4(0.0, 0.0, 0.0, -99.0) : i == SPIT_LIST ? vec4(-1.0, 0.0, 0.0, 0.0) : vec4(0.0); b = vec4(0.0); return; }
    if(IS <= 0.0) return;
    if(i == MOUTHS){
        a = vec4(0.0, 9.0, -9.0, 0.0); b = vec4(9.0, -9.0, 0.0, 0.0);
        for(int c = 0; c < 512 + NIL; c++){ float f = cell(ivec2(c, SEA_AT)).y, X = FLOW_LOW.x + (float(c) + 0.5) * FLOW_CELL; if(f > 0.00025){ a.x += f * FLOW_CELL; a.y = min(a.y, X); a.z = max(a.z, X); a.w = max(a.w, f); } }
        b.xy = a.yz;
        for(int s = 0; s < CATCHES + NIL; s++){ vec4 e = cell(ivec2(CATCH_AT + s, SURF_AT)); if(u_time - e.w < cell1(ivec2(CATCH_AT + s, SURF_AT)).x) b.xy = vec2(min(b.x, e.x), max(b.y, e.x)); }
        return;
    }
    vec4 list = cell(ivec2(SPIT_LIST, SURF_AT)), all = cell(ivec2(MOUTHS, SURF_AT)), k = u_beats[0];
    if(blast_ || i == SPIT_LIST){                                    // the blasts: one at every kick that is heard, where much goes in, and lesser ones between, each written once
        float many = cell1(ivec2(SPIT_LIST, SURF_AT)).x, ks = k.x + u_late, strong = smoothstep(0.05, 0.70, k.w) * (0.55 + 0.45 * u_energy);
        bool any = all.w > 0.0006, kick = k.z != list.x && ks >= 0.0 && ks < 0.08, great = any && kick && strong > 0.12, less = any && u_time >= list.z;
        if(i == SPIT_LIST){
            if(kick) a.x = k.z;
            if(great) a.y = mod(list.y + 1.0, float(SPITS));
            if(less){ a.w = mod(list.w + 1.0, float(LESSER)); a.z = u_time + (0.10 + 0.50 * hash21(vec2(many, 413.0))) / (0.45 + 0.55 * much_(all.w)); b.x = many + 1.0; }
            return;
        }
        bool large = i < SPITS;
        if(!(large ? great && i == int(list.y) : less && i - SPITS == int(list.w))) return;
        float who = large ? k.z : 5000.0 + many, best = -1.0, flux = 0.0;
        int from = int((all.y - FLOW_LOW.x) / FLOW_CELL), to = int((all.z - FLOW_LOW.x) / FLOW_CELL), at = from;
        for(int n = 0; n < 10 + NIL; n++){ vec2 h = hash22(vec2(who, 411.0 + float(n))); int c = clamp(from + int(h.x * float(to - from + 1)), 0, 511); float f = cell(ivec2(c, SEA_AT)).y, w = f * (large ? 0.55 + 0.45 * h.y : 0.15 + 0.85 * h.y); if(w > best){ best = w; at = c; flux = f; } }
        vec3 h = hash33(vec3(who, 412.0, 1.0)), g = hash33(vec3(who, 412.0, 2.0));
        vec4 sea = cell(ivec2(at, SEA_AT));
        float M = much_(flux), high = large ? (0.055 + 0.225 * strong * strong * (0.50 + 0.50 * h.x)) * sqrt(M) : (0.016 + 0.070 * h.x * h.x * h.x) * sqrt(M);
        a = vec4(FLOW_LOW.x + (float(at) + g.x) * FLOW_CELL, sea.x - 0.004 - 0.020 * g.y, u_time - (large ? ks : 0.0), high);
        b = vec4(who, 0.9 * (h.y - 0.5), 0.80 + 0.20 * sea.z, 0.004);
        return;
    }
    if(burns_){                                                      // what it sets alight: a house as it comes to its lamp, a tree here and there beside it on the lower slope
        int s = i - CATCH_AT;
        vec2 g_;
        bool free_ = u_time - a.w > b.x;
        if(!free_){                                                  // (the lava goes over it, and it is gone soon)
            if(s >= HOMES && onFlow(a.xz, g_) && cell(ivec2(g_) + ivec2(0, FLOW_AT)).y > 0.004) b.x = min(b.x, u_time - a.w + 2.5);
            return;
        }
        if(s < HOMES){
            for(int n = s; n < LAMPS + NIL; n += HOMES){
                float when = cell(ivec2(LAMP_AT + (n >> 2), SURF_AT))[n & 3];
                if(when <= 0.0 || u_time - when > 0.4) continue;
                vec3 P, h, g;
                lampAt(n, P, h, g);
                if(!onFlow(P.xz, g_)) continue;
                P.y = cell(ivec2(g_) + ivec2(0, FLOW_AT)).x + 0.004;
                a = vec4(P, u_time); b = vec4(6.0 + 5.0 * g.z, 0.55 + 0.45 * g.y, 0.0, float(n));
                break;
            }
        } else {
            vec3 h = hash33(vec3(u_tick, float(i), 421.0)), g = hash33(vec3(u_tick, float(i), 422.0));
            ivec2 c = ivec2(8 + int(h.x * 496.0), FLOW_AT + 8 + int(h.y * 250.0));
            vec4 l = cell(c);
            if(l.y > 0.001 || l.x < 0.05 || l.x > 0.95 || h.z > 0.20) return;
            float near = 0.0;
            for(int n = 0; n < 4 + NIL; n++){ vec4 e = cell(c + ivec2(n == 0 ? 3 : n == 1 ? -3 : 0, n == 2 ? 3 : n == 3 ? -3 : 0)); if(e.y > 0.006 && e.w < 6.0) near = max(near, e.z); }
            if(near < 0.45) return;
            a = vec4(FLOW_LOW.x + (float(c.x) + 0.5) * FLOW_CELL, l.x + 0.003, FLOW_LOW.y + (float(c.y - FLOW_AT) + 0.5) * FLOW_CELL, u_time); b = vec4(7.0 + 8.0 * g.x, 0.30 + 0.45 * g.y * g.y, 1.0, 2000.0 + floor(900.0 * g.z));
        }
        return;
    }
    if(i < LAMP_AT || i >= LAMP_AT + max((LAMPS + 3) / 4, GLOWS)) return;
    if((int(u_tick) & 7) == (i & 7)) for(int j = 0; j < 4 + NIL; j++){          // the lamps that the lava has come to: they are out for good
        int n = 4 * (i - LAMP_AT) + j;
        vec3 P, h, g;
        vec2 g_;
        if(n >= LAMPS || a[j] > 0.0 || !lampAt(n, P, h, g) || !onFlow(P.xz, g_)) continue;
        ivec2 c = ivec2(g_) + ivec2(0, FLOW_AT);
        if(max(max(cell(c).y, cell(c + ivec2(0, 2)).y), max(cell(c + ivec2(1, 0)).y, cell(c - ivec2(1, 0)).y)) > 0.0025) a[j] = u_time;
    }
    if(i < LAMP_AT + GLOWS){                                         // the light along the shore
        int c = 2 * (i - LAMP_AT);
        float X = FLOW_LOW.x + float(c + 1) * FLOW_CELL, toes = 0.30 + 1.25 * smoothstep(0.34, 0.72, tnoise(vec3(X * 9.0, 0.06 * u_time, 31.0)));
        b = vec4(much_(0.5 * (cell(ivec2(c, SEA_AT)).y + cell(ivec2(c + 1, SEA_AT)).y)) * toes, 0.0, 0.0, 0.0);
        for(int s = 0; s < CATCHES + NIL; s++){ vec4 e, f; float on = catches(s, e, f); if(on > 0.0) b.y += on * bell((X - e.x) / 0.030); }
        for(int n = 0; n < SPITS + LESSER + NIL; n++){ vec4 e = cell(ivec2(n, SURF_AT)); float ago = u_time - e.z; if(e.w > 0.0 && ago < 2.0) b.z += min(5.0 * e.w, 1.0) * bell((X - e.x) / (0.035 + 0.20 * e.w)) * smoothstep(0.0, 0.03, ago) * exp(-ago / 0.32); }
    }
}
// ---- SURF end
// What hot thing struck the slope and left lava there, a cell each, written once. a: where (x and z from the mountain's middle), when, how much (the radius of a ball of it, units); b: how hot (0..1), how fast it went along
// the ground (x, z), whose it was. The lava that runs takes it up within a tenth of a second, so a cell is not used again before 0.15 s have gone.
void splats(ivec2 c, inout vec4 a, inout vec4 b){
    if(u_tick < 0.5){ a = vec4(0.0, 0.0, -99.0, 0.0); b = vec4(0.0); }
    if(c.x < 32) clotSplat(c.x, a, b); else if(c.x < 64) stoneSplat(c.x - 32, a, b);
    else {                                                           // cell 64: how many of them are fresh; the next sixteen: those
        a = b = vec4(0.0);
        if(c.x > 80) return;
        int has = 0;
        for(int n = 0; n < 64 + NIL; n++){ vec4 s = cell(ivec2(n, SPLAT_AT)); float ago = u_time - s.z; if(s.w > 0.0 && ago >= 0.0 && ago < 0.10){ if(has == c.x - 65){ a = s; b = cell1(ivec2(n, SPLAT_AT)); return; } has++; } }
        if(c.x == 64) a.x = float(has);
    }
}
// How heavy a kick is in the crater. Over the open lake only as far as one hears it (k.w, how much of its light there is): many a hit in the songs is as hard as the others and drowned by the bass, and a lake that
// leaps at those looks off the beat however exact it is.
float weighs(vec4 k, float in_, float over){ return sat(k.y * (0.50 + 0.60 * u_energy) + 0.10 * in_) * over * mix(1.0, smoothstep(0.05, 0.70, k.w), lakes(HURT)); }
float shows(float ago, float over){ return NEXT > IS && AHEAD < 0.46 ? 0.0 : (0.35 + 0.65 * over) * (IS > WAS && abs(SINCE - ago) < 0.03 ? 0.35 : 1.0); }          // and how much of it is shown
void tick(ivec2 c, out vec4 a, out vec4 b){
    a = cell(c); b = cell1(c);
    wound(u_drops.y + u_late); wells(cell(ivec2(8, 38)).x);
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
        } else if(c.x == 15){                                        // when something last fell into the sea, how many splashes are still to be seen, how many puffs they have in all
            a = vec4(-99.0, 0.0, 0.0, 0.0);
            for(int n = 0; n < STEAM + NIL; n++){ vec4 s = cell(ivec2(n, SPLASH)); a.x = max(a.x, s.z); if(s.w > 0.0 && u_time - s.z <= seenFor(s.w)){ a.y += 1.0; a.z += float(puffsOf(s.w, u_time - s.z)); } }
        } else if(c.x >= 16 && c.x < 16 + KEPT){                     // the last kicks that the open lake heeds, the newest first: when, its number, how heavy, how much of a drop it was; and the damage then
            vec4 k = u_beats[0];
            float ks = k.x + u_late, in_ = min(u_drop * bursts * (1.0 + 0.35 * exp(-max(age, 0.0) / 5.0)), 1.9), heavy = weighs(k, in_, over) * min(shows(ks, over) / (0.35 + 0.65 * over), 1.0);
            b = cell1(c);
            if(u_tick < 0.5){ a = vec4(-99.0, 0.0, 0.0, 0.0); b = vec4(0.0); }
            else if(k.z != cell(ivec2(LIST, 39)).x && ks >= 0.0 && ks < 0.08 && heavy > HEEDS){
                if(c.x > 16){ a = cell(c - ivec2(1, 0)); b = cell1(c - ivec2(1, 0)); }
                else { a = vec4(u_time - ks, k.z, heavy, in_); b = vec4(HURT, over, 0.0, 0.0); }
            }
        } else if(c.x == 16 + KEPT){                                 // how high the basses hold the lake (x: 0..1, y how fast that goes): up with the note, and heavily down when it ends, without a tremble
            float want = u_bass * u_bass * u_bass, k = want > a.x ? 27.0 : 15.0;
            if(u_tick < 0.5) a = vec4(0.0);
            a.y += dt * (k * k * (want - a.x) - 2.0 * 0.85 * k * a.y);
            a.x += dt * a.y;
        } else if(c.x == 17 + KEPT){                                 // the fire's light over the open lake: it hangs on the kicks and the basses, for between them the lake lies dark
            float want = 0.10 + 0.62 * u_bass * u_bass * u_bass * (0.35 + 0.65 * u_energy) + 0.25 * u_level * u_level + 0.45 * sq(u_build) + 2.15 * KICK * (0.42 + 0.58 * u_big);
            a = vec4(u_tick < 0.5 ? 0.0 : a.x + dt * (want - a.x) * (want > a.x ? 36.0 : 9.5), 0.0, 0.0, 0.0);
            for(int k = 0; k < KEPT + NIL; k++){                     // y: and how much of it shows in the domes that burst
                vec4 o = cell(ivec2(16 + k, 0));
                float ago = u_time - o.x, d = cell1(ivec2(16 + k, 0)).x;
                if(ago < 1.5 && d > 0.0) for(int j = 0; j < SPOUTS + NIL; j++) a.y += 0.40 * opened(ago - lagOf(o.y, j), spout(o.y, j, poolOf(d), o.z).w, o.z) * lakes(d);
            }
        } else a = vec4(0.0);
        return;
    }
    if(c.y == 1){                                                    // the launches: written once, and then only read
        // Over the open lake a clot does not leave whenever it likes: it goes with the next kick, if one comes within WAITS. So all that left (would have left) in that time before a kick is told of it, once: z when it
        // was, w its number and, behind the point, how heavy.
        vec4 k = u_beats[0], list = cell(ivec2(LIST, 39));
        float ks = k.x + u_late, now = floor(u_time * TICKS + 0.5), ago = mod(now - float(c.x), SLOTS), in_ = min(u_drop * bursts * (1.0 + 0.35 * exp(-max(age, 0.0) / 5.0)), 1.9);
        float heavy = weighs(k, in_, over) * min(shows(ks, over) / (0.35 + 0.65 * over), 1.0);
        bool kick = k.z != list.x && ks >= 0.0 && ks < 0.08 && heavy > HEEDS;
        vec4 last = cell(ivec2(16, 0));                              // (the newest that is over: this one, if it is now)
        if(kick) last = vec4(u_time - ks, k.z, heavy, 0.0);
        vec2 with = vec2(max(last.x, 0.01), floor(last.y + 0.5) + 0.98 * sat(last.z));
        if(ago < 0.5){
            vec3 l = vec3(specSoft(0.10, 0.0, 2.4), specSoft(0.33, 0.0, 2.4), specSoft(0.60, 0.0, 2.4));
            a = vec4((0.16 + 0.95 * l * l) * (0.40 + 0.60 * u_energy) * calm * (1.0 - HOLDS) * over, min(u_drop * bursts * (1.0 + 0.35 * exp(-max(age, 0.0) / 5.0)), 1.9) + 2.0 * kindOf(cell(ivec2(0, 0)).y));
            b = vec4(u_energy, u_level, last.x > (now - 0.5) / TICKS ? with : vec2(0.0));
        } else if(kick && ago <= WAITS * TICKS && b.z <= 0.0) b.zw = with;
        return;
    }
    if(c.y == 2){                                                    // the billows
        vec4 m = cell(ivec2(0, 0)), k = cell(ivec2(1, 0));
        float N = floor(k.z / BORN), n = N - mod(N - float(c.x), SLOTS), t = k.z - n * BORN, e = mod(b.x, 2.0), hurt = floor(0.5 * b.x) / 8.0;
        if(u_tick < 0.5) e = 0.15;
        if(n == N) e = max(0.11 + 0.08 * u_energy * calm, max(m.x * (0.86 + 0.14 * u_level) * (IS > WAS ? smoothstep(0.2, 1.7, SINCE) : 1.0), u_drop * smoothstep(IS > WAS ? 0.3 : 0.0, IS > WAS ? 1.5 : 0.01, age) * (1.0 + 0.36 * exp(-max(age, 0.0) / 1.2))));
        // As long as the volcano breathes ash comes out of it, a thin column under a quiet fountain; and none ends at once: each billow is a little weaker than the one before, so its foot grows thin and lifts off
        if(n == N && m.y > 0.9) e = max(e, max((0.25 + 0.50 * m.z) * over * calm, mod(cell1(ivec2((c.x + 511) & 511, 2)).x, 2.0) * exp(-BORN / mix(4.5, 0.45, max(HOLDS, IS > WAS ? smoothstep(1.4, 0.6, SINCE) : 0.0)))) * (IS > WAS ? smoothstep(0.1, 0.9, SINCE) : 1.0));
        if(n == N) hurt = floor(8.0 * HURT + 0.5) / 8.0;
        vec3 h = hash33(vec3(n, 61.0, 7.0));
        int j = int(n), rank = 0;
        while(rank < 6 && (j & 1) == 0){ j >>= 1; rank++; }
        float stops = rank == 0 ? 1.36 : rank == 1 ? 2.96 : rank == 2 ? 5.45 : rank == 3 ? 21.0 : 1e3, grows = t < stops ? t : stops + 0.5 * (1.0 - exp(-(t - stops) / 0.5));
        float y = climbed(t), y0 = climbed(grows), roof = ROOF + 1.1 * (h.x - 0.5), over = 0.45 * log(1.0 + exp(clamp((y - roof) / 0.45, -20.0, 20.0)));   // under the sky it climbs no more, and goes outward
        float strong = smoothstep(0.24, 0.80, e), size = mix(0.40, 1.0, strong) + 0.26 * smoothstep(1.0, 1.35, e), R = wide(y - over) * size, R0 = wide(min(y0, y - over)) * size;
        float turn = 2.39996 * n + 1.4 * (h.y - 0.5), large_ = fract(7.0 * h.y), left = 1.0 - smoothstep(1.3, 1.9, merges(y - over, t) - float(rank)), out_ = (0.26 + 0.46 * h.z) * mix(0.72, 1.0, large_) * mix(0.10, 1.0, left) * mix(R0, R, 0.35) + 0.75 * over;
        float r = (0.46 + 0.38 * large_) * R0 * left + (R0 > 0.8 ? 0.10 * over + 0.016 * max(t - 12.0, 0.0) : 0.0);
        // the whole column sways a little, and nowhere is it straight
        vec2 sway = 0.30 * (y - over) * (vec2(tnoise(vec3(0.21 * n * BORN, 3.0, 1.0)), tnoise(vec3(0.21 * n * BORN, 9.0, 4.0))) - 0.5);
        a = vec4((mouth(hurt) - vec3(0.0, TOP - 0.16, 0.0)) * exp(-t / 5.0) + vec3(blown(t) * (1.0 + 1.6 * (1.0 - strong)), y - over, spine(y - over, 1.0 - strong).z) + vec3(cos(turn) * out_ + sway.x, 0.0, sin(turn) * out_ + sway.y), strong > 0.0 && t > 0.0 && t < OLD ? r : 0.0);
        b = vec4(e + 16.0 * hurt, (0.90 + 1.10 * fract(17.0 * h.z)) * log(wide(y - over) / wide(0.0)) + 0.35 * over, turn, smoothstep(0.0, 0.40, strong) / (1.0 + pow(t / 15.0, 4.2)) * smoothstep(OLD, 0.7 * OLD, t));        // the air it takes in thins it, slowly at first
        return;
    }
    if(c.y >= FLOW_AT){ flows(c, dt, a, b); return; }
    if(c.y == SURF_AT){ surfs(c.x, dt, a, b); return; }
    if(c.y >= PLUME_AT){ plumes(c, dt, a, b); return; }
    if(c.y == SEA_AT){ shores(c, dt, a, b); return; }
    if(c.y >= BRAND_AT){ brands(c, dt, a, b); return; }
    if(c.y >= CLOT_AT){ clots(c, dt, a, b); return; }
    if(c.y == SPLAT_AT){ splats(c, a, b); return; }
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
    if(c.y == 39 && c.x >= BOLT_AT){ b = cell1(c); if(c.x < FIRE_AT) storms(c.x - BOLT_AT, a, b); else if(c.x < FIRE_AT + BURNS) fires(c.x - FIRE_AT, a, b); else a = b = vec4(0.0); return; }
    if(c.y == 39){                                                   // what the drums and the drops set flying: each has a cell to itself until all of it is down again, so that nothing goes out in the air because something else was struck
        // a snare: its number, when, how hard, 1; and the damage then (whose mouth it came out of)
        // a kick: its number, when, how heavy, how much of it is shown; the damage then, how much of a drop it was
        // a drop: its number, when, its kind, 1 if it breaks the summit; the damage before it, after it, when its first cell goes, the damage then
        // the list: the last kick's number, the cell the next one takes, the same of the snares; how many drops there were, when the last, and when the last kick
        b = cell1(c);
        if(u_tick < 0.5){ a = c.x == LIST ? vec4(-1.0, 0.0, -1.0, 0.0) : vec4(-1.0, -99.0, 0.0, 0.0); b = c.x == LIST ? vec4(0.0, -99.0, 0.0, 0.0) : vec4(0.0); return; }
        vec4 list = cell(ivec2(LIST, 39)), gone = cell1(ivec2(LIST, 39)), s = u_struck[1], k = u_beats[0];
        float ks = k.x + u_late, ss = s.y + u_late;                  // seconds since each
        bool kick = k.z != list.x && ks >= 0.0 && ks < 0.08, snare = s.z > 0.0 && s.x != list.z && ss >= 0.0 && ss < 0.08, drop = age >= 0.0 && age < 0.08 && u_time - age - gone.y > 0.2;
        if(c.x < SNARED){ if(snare && int(list.w) == c.x){ a = vec4(s.x, u_time - ss, s.z * (0.55 + 0.45 * s.w), 1.0); b = vec4(HURT, 0.0, 0.0, 0.0); } }
        else if(c.x >= KICK_AT && c.x < KICK_AT + KICKED){
            if(kick && int(list.y) == c.x - KICK_AT){
                float in_ = min(u_drop * bursts * (1.0 + 0.35 * exp(-max(age, 0.0) / 5.0)), 1.9);
                a = vec4(k.z, u_time - ks, weighs(k, in_, over),
                         shows(ks, over));          // (in the last moment before a main drop nothing gets out any more, and the drop's own kick leaves the first look to the crack)
                b = vec4(HURT, in_, 0.0, 0.0);
            }
        } else if(c.x == DROP_AT || c.x == DROP_AT + 1){
            if(drop && int(mod(gone.x, 2.0)) == c.x - DROP_AT){ a = vec4(floor(u_time - age + 0.5), u_time - age, kindOf(floor(cell(ivec2(0, 0)).y) + 1.0), IS > WAS && abs(SINCE - age) < 0.03 ? 1.0 : 0.0); b = vec4(WAS, IS, LEAST, HURT); }
        } else if(c.x == LIST){                                      // the next one takes the cell whose own is down first
            float first = 1e9;
            for(int n = 0; n < KICKED + NIL; n++){ vec4 o = cell(ivec2(KICK_AT + n, 39)); float down = o.w > 0.0 ? o.y + flies(o.z) : o.y; if(down < first && !(kick && n == int(list.y))){ first = down; a.y = float(n); } }
            first = 1e9;
            for(int n = 0; n < SNARED + NIL; n++){ float when = cell(ivec2(n, 39)).y; if(when < first && !(snare && n == int(list.w))){ first = when; a.w = float(n); } }
            b = gone;
            if(kick){ a.x = k.z; b.z = u_time; }
            if(snare) a.z = s.x;
            if(drop) b.xy = vec2(gone.x + 1.0, u_time - age);
        }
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
    b.yzw = vec3(0.0);
}
#elif defined(WF_SOLID_VERTEX)
in vec4 a_0, a_1;                                                    // a corner: its place in the rock (u, and how far up), which piece; and what its face is: 0 broken, 1 the mountain's skin, 2 where it lay on what stays
out vec3 at_;                                                        // where it is, and where it was; w: how far up in its rock
out vec4 home_;
out vec4 rock_;                                                      // what its face is; how hot the break is now; how high it lies on its stone, -1 to 1; seconds since it went
flat out vec2 brand_;                                                 // how large its stone is, units; a chance of its block's
flat out vec4 turn_;
flat out ivec3 cell_;                                                // whose rock it was: cell, break; 1: it lies
// ---- CLOTS: a corner of one (a_1.x 3)
out vec3 skin_;                                                      // which way its surface looks there
flat out float skins_;
// What line() goes by: the beads before this one, itself and the next; how large they are; how long the rope is for each, how large all of it; the drop that it draws together into: half its length, how thick, its tail, which
// side that is on, its bend, which way it lies and bends; how far the necks to both sides are pinched (1: torn), and how far each half has drawn back since.
vec3 K0, K1, K2, KWAY, KSIDE; float KB0, KB1, KB2, KSTEP, KBIG, KHALF, KTHICK, KTAIL, KEND, KBEND; vec2 KNECK, KBACK;
// The middle line at f of its bead, -0.5..0.5, and how thick it is there: first a rope, then a rope with beads on it, whose necks pinch off; then each draws its ends in and is a drop, with a tail for a while.
void line(float f, out vec3 q, out float r){
    float w0 = 0.5 * sq(0.5 - f), w1 = 0.75 - f * f, w2 = 0.5 * sq(0.5 + f), half_ = smoothstep(-0.5, 0.5, f), neck = mix(KNECK.x, KNECK.y, half_), back = mix(KBACK.x, KBACK.y, half_), s = 2.0 * f, tail = KTAIL * smoothstep(-0.2, 1.0, s * KEND), x = s * (1.0 + 1.3 * tail);
    q = mix(w0 * K0 + w1 * K1 + w2 * K2, K1 + KHALF * (KWAY * x + KSIDE * KBEND * (x * x - 0.3)), back);
    float tube = min(1.3333 * (w0 * KB0 * KB0 * KB0 + w1 * KB1 * KB1 * KB1 + w2 * KB2 * KB2 * KB2) / KSTEP, sq(0.62 * KBIG)) * max(1.0 + neck * cos(TAU * f), 0.0), fat = KTHICK * (1.0 - 0.62 * tail);
    r = sqrt(max(mix(tube, fat * fat * max(1.0 - s * s, 0.0), back), 0.0));
}
// How uneven it is: its own space (m) against how thick it is there. Lumps and hollows, large ones and smaller ones on them.
float puffy(vec3 m){ vec4 a = textureLod(u_billow, m, 0.0), b = textureLod(u_billow, m * 2.2 + 0.37, 0.0); return clamp(1.0 + 1.70 * (a.a - 0.5) + 1.10 * (a.g - 0.46) + 0.85 * (b.a - 0.5) + 0.40 * (b.g - 0.46), 0.35, 1.8); }
void clotCorner(){
    int i = int(a_0.w + 0.5);
    float when = texelFetch(u_sim, ivec2(i, CLOT_AT), 0).x;
    if(when <= 0.0 || u_time <= when) return;
    FLIP = u_seed < 0.5 ? 1.0 : -1.0; EYEAT = standsAt(u_time);
    Rope r = rope(i);
    float k = a_0.z, f = a_0.x - 0.5, x = k + a_0.x, turn = TAU * a_0.y, t = u_time - when;
    if(k > r.beads - 0.5) return;
    vec4 down = texelFetch(u_sim, beadCell(i, k), 0), on_ = texelFetch(u_sim1, beadCell(i, k), 0);
    bool hits = down.w >= when && u_time >= down.w, lies = hits && on_.z < 2.5, one = r.beads < 1.5, first = k < 0.5, last = k > r.beads - 1.5, sunk = hits && u_time - down.w > (lies ? stays(down.y) : 0.0);
    if(sunk) return;
    float then = lies ? down.w - when : t, go = gone_(then), d0 = first ? 0.0 : texelFetch(u_sim, beadCell(i, k - 1.0), 0).w, d2 = last ? 0.0 : texelFetch(u_sim, beadCell(i, k + 1.0), 0).w;
    vec3 out_ = normalize(r.apart + 1e-5), h = hash33(vec3(r.who, 315.0, k)), axis = normalize(h - 0.4987);
    KBIG = r.big; KSTEP = max((1.4 * r.big + 2.0 * length(r.apart) * go) / r.beads, 1e-4);
    K1 = beadAt(r, k, then); K0 = first ? K1 : beadAt(r, k - 1.0, then); K2 = last ? K1 : beadAt(r, k + 1.0, then);
    if(one){ K0 = K1 - out_ * KSTEP; K2 = K1 + out_ * KSTEP; } else if(first) K0 = 2.0 * K1 - K2; else if(last) K2 = 2.0 * K1 - K0;
    KB1 = ballOf(r, k); KB0 = first ? KB1 : ballOf(r, k - 1.0); KB2 = last ? KB1 : ballOf(r, k + 1.0);
    // when its necks tear; and at once when it comes down, or the one beside it does
    vec2 torn = vec2(tears(r, k), tears(r, k + 1.0)), hit = vec2(d0 >= when && d0 > 0.0 ? d0 - when : 1e3, d2 >= when && d2 > 0.0 ? d2 - when : 1e3);
    if(lies) hit = min(hit, vec2(then));
    KNECK = max(smoothstep(0.30 * torn, torn + 1e-3, vec2(t)), smoothstep(vec2(0.0), vec2(0.05), t - hit));
    torn = min(torn, hit + 0.05);
    vec2 since2 = max(t - torn, 0.0);
    KBACK = 1.0 - exp(-since2 / mix(vec2(0.24), vec2(0.60), lessThan(torn, vec2(1e-3))) / (0.7 + 5.0 * KB1));
    // by itself it turns over, quivers, and is round in the end
    float own = max(t - max(torn.x, torn.y), 0.0), spin = (h.x - 0.5) * 7.0 * (lies ? max(then - max(torn.x, torn.y), 0.0) : own), ca = cos(spin), sa = sin(spin), e = 1.30 + 1.10 * h.y * h.y + 0.40 * exp(-own / 0.8) * cos(own * 1.1 / (0.06 + KB1));
    KWAY = normalize(K2 - K0 + 1e-6);
    KSIDE = normalize(cross(KWAY, axis) + 1e-5);
    KWAY = normalize(KWAY * ca + cross(axis, KWAY) * sa + axis * dot(axis, KWAY) * (1.0 - ca)); KSIDE = normalize(KSIDE - KWAY * dot(KSIDE, KWAY));
    KHALF = KB1 * pow(e, 0.6667); KTHICK = KB1 * pow(e, -0.3333);
    KEND = h.y < 0.5 ? -1.0 : 1.0; KTAIL = (h.z < 0.60 ? 1.0 : 0.45) * (0.30 + 0.70 * exp(-own / 1.6)); KBEND = (h.x < 0.5 ? -1.0 : 1.0) * (0.15 + 0.50 * h.z) * (0.35 + 0.65 * exp(-own / 1.2));
    vec3 q, q1, q2; float rad, r1, r2;
    line(f, q, rad); line(max(f - 0.03, -0.5), q1, r1); line(min(f + 0.03, 0.5), q2, r2);
    vec3 T = q2 - q1;
    float run = length(T);
    T = run > 1e-6 ? T / run : KWAY;
    vec3 N = normalize(cross(T, normalize(cross(r.apart, r.v) + 0.02 * axis)) + 1e-5 * axis), B = cross(T, N);
    float drawn_ = 0.5 * (KBACK.x + KBACK.y), wide = mix(1.12 + 0.25 * h.z, r.flat_, exp(-t / 0.7) * (1.0 - 0.8 * drawn_)), phi = TAU * h.z + 1.8 * (a_0.x - 0.5) * (h.y - 0.5) + spin, cp = cos(phi), sp = sin(phi), ct = cos(turn), st = sin(turn);
    vec3 N_ = N * cp + B * sp; B = B * cp - N * sp; N = N_;
    vec3 from = fract(r.who * vec3(0.3719, 0.6180, 0.2371)), m = vec3(0.115 * ct, 0.115 * st, 0.20 * x) + from;
    float g = puffy(m), gt = (puffy(vec3(0.115 * cos(turn + 0.3), 0.115 * sin(turn + 0.3), 0.20 * x) + from) - g) / 0.3 / g, g1 = puffy(m - vec3(0.0, 0.0, 0.012)), g2 = puffy(m + vec3(0.0, 0.0, 0.012)), a1 = rad * sqrt(wide) * g, a2 = rad / sqrt(wide) * g;
    vec3 o = q - K1 + (N * ct * a1 + B * st * a2) * smoothstep(0.0, 0.10, t), P = K1 + o, n = normalize(normalize(N * (ct * a2 + st * a2 * gt) + B * (st * a1 - ct * a1 * gt) + 1e-7) - T * clamp((r2 * g2 - r1 * g1) / max(run, 1e-5), -5.0, 5.0));
    float rim = rad * g;                                             // (how thick it is there; of a cake: less than 0, how far from its middle)
    if(lies){                                                        // it is down: it spatters into a cake that lies on the slope as that is, runs down it a little, and sinks into it when it is cold; in the lava at once
        float ago = u_time - down.w, flat2 = 1.0 - exp(-ago / 0.055), sink = on_.z > 0.5 ? smoothstep(0.0, 0.35, ago) : smoothstep(0.55, 1.0, ago / stays(down.y));
        vec3 up = vec3(on_.x, sqrt(max(1.0 - on_.x * on_.x - on_.y * on_.y, 0.05)), on_.y), side = vec3(up.x, 0.0, up.z);
        side = normalize(side - up * dot(side, up) + 1e-5);
        float over = dot(o, up);
        vec3 flat_ = o - up * over;
        flat_ *= 1.55 * mix(1.0, min(1.0, KB1 / max(length(flat_), 1e-4)), 0.6) * (0.45 + 0.20 * g + 0.35 * puffy(m * 2.4 + 0.2));          // (rounder than it flew, with a ragged rim)
        float runs = max(dot(flat_, side), 0.0);
        flat_ += side * runs * (0.5 + 0.9 * h.y) * (1.0 - exp(-ago / 1.6));
        vec3 cake = K1 + flat_ * (1.0 + 0.25 * (1.0 - exp(-ago / 0.5)));
        ASK = -1e3;
        setup();
        cake.y = height(cake.xz, 1.0) + 0.010 + over * 0.30 - 1.0 * KB1 * max(sink, smoothstep(0.004, 0.025, MELT) * smoothstep(0.10, 0.60, ago));          // (or lava has come to where it lies)
        P = mix(P, cake, flat2);
        n = normalize(mix(n, normalize(up * (0.6 + max(dot(n, up), 0.0)) + 0.8 * (n - up * dot(n, up))), flat2));
        rim = mix(rim, -length(flat_) / (1.5 * KB1), step(0.10, ago));
    }
    skin_ = n;
    home_ = vec4(m, rim);
    rock_ = vec4(3.0, lies ? u_time - down.w : 0.0, KB1, t);
    skins_ = r.open_;
    cell_ = ivec3(i, int(k + 0.5), lies ? 1 : 0);
    turn_ = vec4(h, r.flat_);
    at_ = P + vec3(AT.x, 0.0, AT.z);
    vec3 e_ = at_ - EYEAT;
    vec2 p = vec2(e_.x * FLIP, e_.y) * FOC / e_.z + vec2(0.0, HZ);
    gl_Position = vec4(p.x * u_res.y / u_res.x * e_.z, p.y * e_.z, 1.02532 * e_.z - 1.01266, e_.z);
    gl_Position.xy -= 2.0 * u_jitter / u_res * e_.z;
}
// ---- CLOTS end
void main(){
    gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
    at_ = vec3(0.0); home_ = vec4(0.0); rock_ = vec4(0.0); turn_ = vec4(0.0, 0.0, 0.0, 1.0); cell_ = ivec3(0); brand_ = vec2(0.03, 0.5);
#ifndef WF_SHADE
    if(a_1.x > 2.5){ rock_.x = a_1.x; clotCorner(); return; }
    int g = int(a_0.w + 0.5);
    ivec2 c = ivec2(g & 511, ROCKS + (g >> 9)), next_ = ivec2(0, EACH);
    vec4 A = texelFetch(u_sim, c, 0);
    if(A.w < 0.5 || A.w > 4.9) return;
    setup();
    vec4 A1 = texelFetch(u_sim1, c, 0), B1 = texelFetch(u_sim1, c + next_, 0), S1 = texelFetch(u_sim1, c + 2 * next_, 0), me = told(AT_PIECE, g), size = told(AT_SIZE, g);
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
        if(piece){ float l = length(r), most = 1.45 * rho, since2 = u_time - B1.w; r *= worn(size, int(how.y + 0.5), since2) * mix(1.0, l > most ? (most + 0.35 * (l - most)) / l : 1.0, smoothstep(0.0, 1.0, since2)); }          // (its thinnest corners are the first to go)
        turn_ = turns(texelFetch(u_sim, c + next_, 0), lies ? vec3(0.0) : B1.xyz, u_ahead);
        r = turned(turn_, r);
        at_ = A.xyz + (lies ? vec3(0.0) : A1.xyz * u_ahead) + r;
        rock_.z = clamp(r.y / rho, -1.0, 1.0);
    }
    at_ += vec3(AT.x, 0.0, AT.z);
    brand_ = vec2(max(size.x, 0.004), hash21(vec2(k, 117.0)));
    rock_.x = a_1.x; rock_.y = heatOf(g, age); rock_.w = age;
    vec3 e = at_ - EYEAT;
    vec2 p = vec2(e.x * FLIP, e.y) * FOC / e.z + vec2(0.0, HZ);
    gl_Position = vec4(p.x * u_res.y / u_res.x * e.z, p.y * e.z, 1.02532 * e.z - 1.01266, e.z);
    gl_Position.xy -= 2.0 * u_jitter / u_res * e.z;
#endif
}
#elif defined(WF_SOLID_FRAGMENT)
in vec3 at_;
in vec4 home_, rock_;
flat in vec2 brand_;
flat in vec4 turn_;
flat in ivec3 cell_;
layout(location = 0) out vec4 light_;
layout(location = 1) out vec4 far_;
// The noise at v, f times to a unit, no finer than a pixel sees it: what flies and turns would glitter with anything finer. foot: units to a pixel there.
vec4 grit(vec3 v, float f, float from, float foot){ return textureLod(u_billow, v * f + from, max(log2(128.0 * f * foot) - 1.0, 0.0)); }
// ---- CLOTS: its face
in vec3 skin_;
flat in float skins_;
// Lava, not a lamp and not paper: folded, bright yellow beside deep red, darker where it turns away from us, white only at the very first. A dark skin grows on it, on what stands out and what is thin first, and tears: between its
// pieces one sees into it.
void clotFace(){
    vec3 n = normalize(skin_ + 1e-9), d = at_ - EYEAT, m = home_.xyz;
    float t = length(d), age = max(rock_.w, 0.0), lies = rock_.y, big = rock_.z, foot = max(length(dFdx(m)), length(dFdy(m)));
    d /= t;
    if(dot(n, d) > 0.0) n = -n;
    m = (m - 0.5) * vec3(1.0, 1.0, 0.55) * (0.75 + 7.0 * big) + 0.5;  // (its folds lie along it, the way it was drawn out; the larger it is, the more of them)
    foot *= 0.75 + 7.0 * big;
    vec4 a = textureLod(u_billow, m * 2.1 + 0.13, max(log2(269.0 * foot), 0.0)), b = textureLod(u_billow, (m + 0.10 * (a.gar - 0.46)) * 4.6 + 0.41, max(log2(589.0 * foot), 0.0)), c = textureLod(u_billow, (m + 0.06 * (b.gar - 0.46)) * 11.0 + 0.7, max(log2(1408.0 * foot), 0.0));
    float see = sat(-dot(n, d)), sheet = smoothstep(2.4, 2.8, turn_.w) * smoothstep(0.12, 0.70, age) * (1.0 - smoothstep(0.0, 0.15, lies)), hole = 0.50 * a.g + 0.35 * b.g + 0.30 * (a.a - 0.5) + 0.10;
    if(hole < 0.475 * sheet) discard;                                // (a sheet tears open where it is thinnest)
    float out_ = max(-home_.w, 0.0), thin = lies > 0.0 ? smoothstep(0.35, 1.05, out_) : smoothstep(0.050, 0.008, home_.w), pace_ = (1.9 + 26.0 * big * (1.0 - 0.4 * thin)) * skins_, grown = 1.0 - exp(-max(age - 0.15, 0.0) / pace_), high = 0.42 * a.g + 0.36 * b.g + 0.22 * c.g,          // (high: what stands out)
          anew = lies > 0.0 ? exp(-lies / 2.6) : 0.0, edge = mix(mix(0.66, lies > 0.0 ? 0.330 : 0.368, grown), 0.500, 0.90 * anew) - 0.10 * out_ * out_ * (1.0 - exp(-lies / 0.9)), open_ = smoothstep(edge + 0.045, edge - 0.045, high + 0.05 * (c.a - 0.5)), crack = smoothstep(0.012 + 0.075 * a.r, 0.004, abs(b.a - 0.5 + 0.45 * (c.a - 0.5))) * smoothstep(0.38, 0.52, a.b + 0.5 * (c.r - 0.42)) * smoothstep(0.05, 0.4, grown),
          fold = smoothstep(0.35, 0.63, 0.50 * b.a + 0.32 * c.a + 0.18 * a.r + 0.25 * (c.b - 0.42)), inside = exp(-(age + 0.7 * lies) / ((6.5 + 90.0 * big) * skins_)), limb = 0.58 + 0.42 * pow(see, 0.7);
    float hot = (inside * (0.58 + 0.40 * fold) + 0.10 * grown + 0.14 * exp(-age / 0.25) + (lies > 0.0 ? 0.20 * exp(-lies / 0.7) : 0.0)) * limb * mix(1.0, 0.90, thin) + 0.24 * (c.g - 0.46), skin = (0.14 + 0.24 * exp(-0.8 * age)) * inside * limb;
    float h = clamp(max(mix(skin, hot, open_), (0.46 + 0.38 * inside) * inside * crack * limb), 0.0, 1.0);
    vec3 glow = molten(h) * (0.03 * h + 2.2 * h * h * h), alb = vec3(0.007 + 0.009 * b.a), moon = normalize(MOONWAY), fire = vec3(AT.x, clamp(at_.y - ORG.y, 0.10, 0.26 + 1.1 * FOUNT), AT.z) + ORG - at_;
    n = normalize(n + (1.0 - open_) * (0.45 * (b.gba - vec3(0.46, 0.42, 0.5)) + 0.45 * (a.gba - vec3(0.46, 0.42, 0.5)) + 0.25 * (c.gba - vec3(0.46, 0.42, 0.5))));
    float e = dot(fire, fire), lit = HEAT * NOW * (0.4 + 0.6 * FOUNT) * (11.0 / (0.75 + e) + 1.8 / (0.6 + sqrt(e)));
    fire /= sqrt(e);
    vec3 col = alb * moonlight() * (3.0 * pow(sat(dot(n, moon)), 1.35) + 1.2 * sq(1.0 - see) * sat(0.25 + dot(n, moon)) + 0.05) + alb * molten(0.74) * lit * sat(0.10 + dot(n, fire));
    vec3 low = vec3(AT.x + POOL.x, vent(HURT) - 0.2, AT.z - POOL.y / OVAL.y) - at_;
    e = dot(low, low);
    col += IS > 0.0 ? (alb + 0.006) * molten(0.60) * (0.5 + 0.8 * NOW + 0.8 * FLARE) * min(HURT, 1.6) * sat(0.35 + 0.65 * dot(n, low / sqrt(e))) / (0.25 + 1.3 * e) : vec3(0.0);
    light_ = vec4(air(col + glow, at_, d, t), 1.0);
    far_ = vec4(t, sq(t - 12.0), t - 12.0, 1.0);
}
// ---- CLOTS end
void main(){
    setup();
    if(rock_.x > 2.5){ clotFace(); return; }
    vec3 n = normalize(cross(dFdx(at_), dFdy(at_)) + 1e-9), d = at_ - EYEAT, moon = normalize(MOONWAY), lit = moonlight(), v = home_.xyz;
    float t = length(d), age = max(rock_.w, 0.0), px = 1.0 / (FOC * 0.5 * u_res.y), foot = px * t;
    d /= t;
    if(dot(n, d) > 0.0) n = -n;
    bool old = rock_.x > 0.5 && rock_.x < 1.5;                       // the mountain's own skin, or what an earlier break had left there
    vec3 strong = told(1, cell_.x).xyz;
    bool skin = old && (cell_.y == 0 || strong.x > 8.0) && (cell_.y < 2 || strong.y > 8.0);
    if(skin){                                                        // as it lay there, turned with the plate or the stone that it is on
        MOVED = true; NOWAT = at_; TURNED = turn_; GONE_ = age;
        IS = NEXT = SWELL = SANK = 0.0;
        light_ = vec4(rock(v + vec3(AT.x, 0.0, AT.z), d, t, px), 1.0);
        far_ = vec4(t, sq(t - 12.0), t - 12.0, 1.0);
        if(rock_.y > 0.40){                                          // the fire shows through the skin of what lay in it: a net of cracks, that opens after it has gone
            float wide_ = clamp(0.115 / brand_.x, 1.8, 7.5), hot = smoothstep(0.40, 0.95, rock_.y) * smoothstep(0.05, 0.60, age), thin = 0.012 + 0.030 * hot + 0.8 * foot * wide_;
            vec4 c = grit(v, wide_, 0.41 + brand_.y, foot);
            float vein = max(smoothstep(thin, 0.25 * thin, abs(c.a - 0.5 + 0.10 * (c.g - 0.5))) * smoothstep(0.62, 0.40, c.b), smoothstep(0.20 + 0.22 * hot, 0.10 + 0.16 * hot, c.g));
            light_.rgb = light_.rgb * mix(1.0, 0.17, smoothstep(0.40, 0.70, rock_.y)) + molten(0.40 + 0.34 * hot) * hot * 1.25 * vein;          // (and no snow lies on it any more)
        }
        return;
    }
    vec4 b = grit(v, 1.7, 0.13, foot), g = grit(v, 4.6, 0.3, foot), f = grit(v, 14.0, 0.7, foot), finest = grit(v, 41.0, 0.2, foot);
    const vec3 MID = vec3(0.46, 0.42, 0.5);
    vec3 m = normalize(n + 0.46 * (g.gba - MID) + 0.60 * (f.gba - MID) + 0.45 * (finest.gba - MID));
    if(dot(m, d) < 0.15) n = m;
    float lies = tnoise(vec3(34.0 * v.y + 3.0 * g.a, 2.0, 5.0)) + 0.5 * tnoise(vec3(90.0 * v.y + 3.0 * g.a, 7.0, 1.0)), hollow = 0.62 + 0.38 * smoothstep(0.60, 0.36, 0.5 * g.g + 0.5 * f.g);
    vec3 alb = vec3(0.017 + 0.018 * g.a + 0.018 * lies + 0.012 * finest.g) * mix(vec3(1.0), night(), 0.22);
    // the moon: on the side it stands at, and as a thin bright edge, by which a dark stone is told from dark ash
    float under = 0.55 + 0.45 * smoothstep(-0.9, 0.5, rock_.z), down = smoothstep(0.30, 0.02, at_.y - height(at_.xz - AT.xz, 0.0));          // (its lower side is dark. down: it is at the ground, 1, or well over it)
    vec3 col = alb * lit * (3.4 * pow(sat(dot(n, moon)), 1.35) * (0.30 + 0.70 * hollow) + 4.0 * sq(1.0 - sat(-dot(n, d))) * sat(0.25 + dot(n, moon)) + mix(0.045, 0.100, down) * hollow) * under + alb * night() * 0.10 * (0.45 + 0.55 * n.y) * hollow;
    // the fire, from where the fountain is nearest
    vec3 fire = vec3(AT.x, clamp(at_.y - ORG.y, 0.10, 0.26 + 1.1 * FOUNT), AT.z) + ORG - at_;
    float a = dot(fire, fire);
    col += alb * molten(0.74) * HEAT * NOW * (0.4 + 0.6 * FOUNT) * sat(0.10 + dot(n, fire / sqrt(a))) * (11.0 / (0.75 + a) + 1.8 / (0.6 + sqrt(a))) * (0.30 + 0.70 * hollow);
    // what burst it open lights it from below for a moment, and the lake after that
    vec3 low = vec3(AT.x + PRESSED[cell_.y].x, floors(PRESSED[cell_.y])[cell_.y] - 0.10, AT.z - PRESSED[cell_.y].y / OVAL.y) - at_;
    float e = dot(low, low);
    col += (alb + 0.008) * molten(0.66) * (2.6 * exp(-age / 0.55) + 0.5 * NOW * exp(-age / 9.0)) * sat(0.05 + dot(n, low / sqrt(e))) / (0.10 + 2.2 * e);
    col *= mix(1.0, mix(0.22, 1.0, smoothstep(0.5, 1.7, at_.y)), down);          // (low down it is among the trees: it goes in between them as it falls, not when it comes to rest)
    // Where it broke it glows: the deeper it lay, the hotter. A crust grows over that, and its cracks stay open longest. No two parts of the rock were as hot as each other. Its old skin does not
    // glow: the dark side of a stone stays dark
    col *= mix(1.0, 0.34, smoothstep(0.35, 0.70, rock_.y) * smoothstep(0.020, 0.045, brand_.x));          // (what lay in the fire is charred: the moon finds little on it)
    vec3 glow = vec3(0.0);
    {
        // the crust lies on it in round plates, two or three to a stone's width and smaller ones on those, and between them one sees into it. The hotter the place, the less of them there is
        // (however large it is no plate is wider than some seven pixels from here, one side of it has burnt out and the other is still open, and only the deepest cracks come near to yellow)
        float wide_ = clamp(0.19 / brand_.x, 3.4, 8.0);
        vec4 c = grit(v, wide_, 0.41 + brand_.y, foot), e_ = grit(v, 2.9 * wide_, 0.17, foot), s_ = grit(v, 0.26 * wide_, 0.63 + brand_.y, foot);
        float large_ = smoothstep(0.022, 0.050, brand_.x), deep_ = sat(1.12 - 1.10 * home_.w), hot = rock_.y * (old ? mix(0.42, 0.86, large_) : 0.48 + 0.60 * deep_) * mix(mix(0.92, 0.42, large_), 1.12, smoothstep(0.36, 0.60, s_.a)), plate = 0.58 * c.g + 0.42 * e_.g, gap = mix(0.24, mix(0.84, 0.60, large_), sat(hot)),
              open_ = smoothstep(gap + 0.07, gap - 0.10, plate), in_ = clamp(mix(0.30 + 0.50 * hot + 0.55 * (gap - plate), 0.36 + 0.22 * hot + 0.25 * (gap - plate) + 1.30 * max(gap - plate - 0.13, 0.0), large_), 0.16, 0.84);
        glow = molten(in_) * (0.15 * in_ + 3.1 * in_ * in_) * open_ * smoothstep(0.05, 0.24, hot) * (0.66 + 0.34 * sat(-dot(n, d))) + molten(0.28) * 0.16 * smoothstep(0.10, 0.80, hot) * (1.0 - open_);
    }
    light_ = vec4(air(col + glow, at_, d, t), 1.0);
    far_ = vec4(t, sq(t - 12.0), t - 12.0, 1.0);                     // (how far off, and the same from the mountain's middle on, where a half float still tells hundredths; its square says whether two depths are mixed)
}
#else

// ------------------------------------------------------------------------------------------------ what flies
// All that can be seen one by one from seven kilometres off is metres wide, and the air does not hold such a thing: it is a thrown stone. By its weight alone (WEIGHT, the same for all) it goes up ever
// slower, turns over, and falls faster and faster until it meets the ground. Only at the very beginning the gas that tore it off carries it on (gas: as far as it would go in so many seconds more), and
// has let go of it before it is well out of the crater.
const float LETS_GO = 0.075;
vec3 flown(vec3 v, float gas, float t){ return ORIGIN + v * (t + gas * (1.0 - exp(-t / LETS_GO))) - vec3(0.0, 0.5 * WEIGHT * t * t, 0.0); }
// The speed that takes a stone so high; and one that goes so high, lean from straight up, to that side.
vec3 throwing(float high, float lean, float way){ return vec3(cos(way) * lean, 1.0, sin(way) * lean) * upTo(high); }
float LATE = 0.0;                                                    // how much later than now the place asked for is: a point is drawn as its way, from a little earlier to a little later
bool HOLE = true;                                                    // it came out of the crater, and is lost when it falls back in there
float SINKS = 1.0;                                                   // how much of its light is left: what falls into the lava goes under within a quarter of a second, and what lay on rock that breaks away is thrown up with it and goes out
// How long ago the rock at P went that the last break takes, 0: it stands, or it is none of that rock. (Whose place that is stands in the picture of the cracks, in the table, laid out as the map of the
// ground is.)
float goneAt(vec2 P){
    vec2 at = (vec2(P.x, -OVAL.y * P.y) - LOW_U) / SIZE_U;
    if(any(lessThan(at, vec2(0.0))) || any(greaterThanEqual(at, vec2(1.0)))) return 0.0;
    ivec2 g = ivec2(at * CELLS_U);
    if(g.y >= HALF) g += ivec2(256, 1 - HALF);
    int own = int(floor(texelFetch(u_table, ivec2(g.x, AT_CRACK + g.y), 0).x + 0.5));
    float ago = 0.0;
    if(own >= 0) for(int b = 0; b < 3; b++){ float when = whenOf(own, b); if(when > -9e2) ago = max(ago, SINCE - when); }
    return ago;
}
// Where it is now, and how long it has been down (rests). When and where it meets the ground follows from its launch and from nothing else, so it is the same whenever it is asked: a clot that has once come
// down does not fly on behind the ridge it struck, and none goes out in the air. It springs up again twice (hop.x: how much of its speed it keeps), goes on the way it came (hop.yz: a splinter its own way
// besides) and rolls down at last (hop.w). false: it is back in the crater, has gone under in the lava, or went with the rock it lay on (SINKS: the last of it).
// (all by one loop: the slope's height is long to compile. It is asked for as it is drawn, or what lies there would go under and come up again)
bool thrown(vec3 v, float gas, float t, vec4 hop, bool lies, inout vec3 P, out float rests){                  // lies: it is on the ground at P.xz
    const int LOOKS = 7;
    rests = 0.0;
    float top = max(v.y / WEIGHT, 0.02), a = top, b = (v.y + sqrt(v.y * v.y + 2.0 * WEIGHT * ORIGIN.y)) / WEIGHT, fa = 1.0, fb = -1.0, m = top, guess = b, side = 0.0, lift = 0.0;
    if(!lies){
        P = flown(v, gas, t);
        if(P.y > cone(length(P.xz * OVAL)) + 0.42) return true;      // well over the ground
        float hi = b, lo = top;                                      // when would it meet a mountain without gullies? From there on it is looked for
        for(int k = 0; k < 9 + NIL; k++){ guess = 0.5 * (lo + hi); vec3 q = flown(v, gas, guess); if(q.y > cone(length(q.xz * OVAL))) lo = guess; else hi = guess; }
        vec3 q = flown(v, gas, b);
        fb = min(q.y - cone(length(q.xz * OVAL)), -0.05);
    }
    float is_ = IS, next_ = NEXT, since_ = SINCE, hurt_ = HURT, swell_ = SWELL, sank_ = SANK;
    bool breaks = !lies && IS > WAS && SINCE < 32.0, there = true;
    for(int k = 0; k < LOOKS + 1 + NIL; k++){
        vec3 q = lies || k == LOOKS ? P : flown(v, gas, m);
        IS = is_; NEXT = next_; SINCE = since_; HURT = hurt_; SWELL = swell_; SANK = sank_; BEFORE = false;
        float went = breaks ? goneAt(q.xz) : 0.0;                    // does the rock no longer stand there that stood there when it came by, or lay there? Then it was over the ground of before
        bool then = went > 0.0 && (k < LOOKS ? t - m : rests) - LATE > went;
        if(then){ IS = WAS; NEXT = is_; SWELL = exp(-max(since_ - went, 0.0) / 9.0); SANK = 0.0; SINCE = 60.0; HURT = WAS; BEFORE = true; }
        ASK = k < LOOKS ? q.y : -1e3;
        float h = height(q.xz, lies ? 0.0 : 1.0);
        if(lies){ P.y = h; break; }
        if(k == LOOKS){
            P.y = h + 0.006 + lift;
            if(then){ P.y += 0.70 * went; SINKS = 1.0 - went / 0.45; }
            else if(MELT > 0.0) SINKS = max(1.0 - 4.0 * rests, 1.0 - smoothstep(0.0, 0.04, MELT));          // (or the lava has come up to where it lies)
            there = SINKS > 0.0;
            break;
        }
        float f = q.y - h;
        if(k == 0){ fa = max(f, 0.05); m = guess; }                  // (one that is under the ground at its highest was thrown against the crater's wall: it comes down on top of that. No sharp line between the two, or a clot that just clears the rim would blink)
        else {
            if(f > 0.0){ a = m; fa = f; if(side > 0.5) fb *= 0.5; side = 1.0; } else { b = m; fb = f; if(side < -0.5) fa *= 0.5; side = -1.0; }
            if(k < LOOKS - 1) m = a + (b - a) * fa / (fa - fb);
        }
        if(t < a || (k == LOOKS - 1 && t < m)) break;                // it has not met it yet
        if(k < LOOKS - 1) continue;
        rests = t - m;
        P = flown(v, gas, m);
        if(HOLE && length((P.xz - ORIGIN.xz) * OVAL) < 0.34){ SINKS = 1.0 - 4.0 * rests; there = SINKS > 0.0; break; }
        float up = hop.x * min(WEIGHT * m - v.y, 1.8), long_ = 2.0 * up / WEIGHT, s2 = clamp(rests - long_, 0.0, 0.4 * long_), s = max(rests - long_, 0.0) / (2.0 * PACE);
        lift = max(rests < long_ ? (up - 0.5 * WEIGHT * rests) * rests : (0.4 * up - 0.5 * WEIGHT * s2) * s2, 0.0);
        P.xz += (0.32 * v.xz + hop.yz) * (min(rests, long_) + 0.5 * s2 + 0.30 * (1.0 - exp(-max(rests - 1.4 * long_, 0.0) / 0.6)));
        P.xz *= 1.0 + hop.w * (s * s / (1.0 + s * s)) / max(length(P.xz * OVAL), 0.3);
    }
    IS = is_; NEXT = next_; SINCE = since_; HURT = hurt_; SWELL = swell_; SANK = sank_; BEFORE = false;
    return there;
}


// ------------------------------------------------------------------------------------------------ lightning
// On the beat's own frame, as strong as the beat is loud: a weak one is light deep in the ash, a heavy one a channel out of it, and a second one beside that where it is heaviest. Where it runs is
// settled in the simulation (storms). a, b: its ends, from the crater's lip. on: how bright it is at this moment.
// How strong fire n near the town burns now (0: not), and how it flickers. a, b: its cell (fires).
float burning(int n, out vec4 a, out vec4 b, out float flickers){
    a = texelFetch(u_sim, ivec2(FIRE_AT + n, 39), 0); b = texelFetch(u_sim1, ivec2(FIRE_AT + n, 39), 0);
    flickers = 0.72 + 0.56 * tnoise(vec3(5.0 * u_time, float(n) * 7.0, 1.0)) + 0.20 * (tnoise(vec3(13.0 * u_time, float(n) * 7.0, 5.0)) - 0.5);
    float ago = u_time - a.w;
    return a.w <= 0.0 || ago <= 0.0 ? 0.0 : smoothstep(0.0, 5.0, ago) * (1.0 - smoothstep(0.62, 1.0, ago / b.z)) * b.w;
}
struct Bolt { vec3 a, b; float on, who, kind; };
Bolt bolt(int n){
    vec4 a = texelFetch(u_sim, ivec2(BOLT_AT + n, 39), 0), b = texelFetch(u_sim1, ivec2(BOLT_AT + n, 39), 0);
    float kind = floor(0.25 * b.w), strong = b.w - 4.0 * kind, t = u_time - a.w;
    Bolt l = Bolt(a.xyz, b.xyz, 0.0, 97.0 * fract(a.w * 0.379 + 0.5 * float(n % 2)) + 1.0, kind);
    if(strong <= 0.0 || t < -0.6 * u_dt || t > 0.70) return l;
    // all of it is there on the beat. It strikes along the same way once or twice more, weaker each time, so that the beat is what one sees; its last glow dies
    t = max(t, 0.0);
    vec3 j = hash33(vec3(l.who, 65.0, 7.0));
    float at[3] = float[3](0.0, 0.062 + 0.030 * j.x, 0.150 + 0.060 * j.y), big[3] = float[3](1.0, 0.45, 0.28 * step(0.35, j.z));
    for(int i = 0; i < 3; i++) if(t >= at[i]) l.on = max(l.on, big[i] * (exp(-(t - at[i]) / 0.032) + 0.20 * exp(-(t - at[i]) / 0.140)));
    l.on *= 1.25 * strong;
    return l;
}
// How much of it is seen at u of its way: out of the ash it comes little by little, and nobody can say where it began. (It is so bright that a hundredth of it still shines: so by powers.)
float comesOut(float kind, float u){ return kind > 1.5 ? 1.0 : pow(smoothstep(0.02, 0.62, u), 6.0); }

#ifdef WF_VERTEX
const int FLAMES = 213, RAIN = 56, TAIL = 12;                         // points of one fire near the town; embers that come down on the shore after a main drop, and points of each
const int CROWN = 4000, BLASTED = 38000, BOMB = 36, BURST_ = 90, SNARE = 700;                    // points of one kick, one drop's blast, one bomb; bombs a blast throws; points of one snare
const int DROPS = 4400, DRIPS = 420;                                  // points of one splash in the bay: a great stone's, any other's
const int CLOT_POINTS = GREAT * DROPLETS + SMALL * DROPLET;                                          // sparks and drops that come off the clots
const int MOST = 240, MANY_OF = 100, SOME = 60, BRAND_POINTS = 16 * MOST + 24 * MANY_OF + 32 * SOME, BITS = 40;                                         // fire and sparks of the stones that burn
const int FLOW_POINTS = 900;                                          // what rises from the lava that runs
const int SHORE_POINTS = SPITS * SPIT + LESSER * LESS + CATCHES * CATCH;                                        // what the water throws up where it meets the lava
const int FOUNTAIN = 200000, BEATS = KICKED * CROWN, BLAST = 2 * BLASTED, BOMBS = 440 * BOMB + 2 * BURST_ * BOMB, EMBERS = 40000, HOUSES = 126 + 294 + 640, SNARES = SNARED * SNARE, JETS = 14 * 270, SPRAY = FAR_ONES * DROPS + OTHERS * DRIPS, STRUCK = PIECES * 4 + BLOWN * BITS, FIRES = BURNS * FLAMES + RAIN * TAIL, CLOTTED = CLOT_POINTS, BRANDED = BRAND_POINTS, SEETHED = FLOW_POINTS, SHORED = SHORE_POINTS;

// How far a jagged way from (0,0,0) to (1,0,0) has come at x: broken near its middle again and again, each half as the whole, and a little straighter each time.
// seg: how long the way is there for its share of x.
vec3 jagged(float x, float key, float rough, out float seg){
    vec3 lo = vec3(0.0), hi = vec3(1.0, 0.0, 0.0);
    float cell_ = 1.0, share = 1.0;
    for(int j = 0; j < 9; j++){
        vec3 r = hash23(vec2(key, cell_));
        vec2 q = hash22(vec2(key + 488.5, cell_));
        float pivot = 0.34 + 0.32 * r.x, w = TAU * r.y, far_ = length(hi - lo) * rough * (j == 0 ? 0.50 : j == 1 ? 0.75 : 1.0) * (0.15 + 1.25 * q.x * q.x);          // (never far from the straight way: its light in the ash is laid along that)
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
const int WAY = 1792, BRANCH = 240, TWIG = 40, BOLT = WAY + 14 * BRANCH + 28 * TWIG;      // 6272
bool strikes(int id, out vec3 P, out float power, out float ds){
    int k = id / BOLT, m = id % BOLT;
    Bolt l = bolt(k);
    P = vec3(0.0); power = 0.0; ds = 0.0;
    if(l.on < 0.010 || l.kind < 0.5) return false;
    vec3 D = l.b - l.a;
    float len = length(D), seg, u, where, bends = mix(0.30, 0.17, smoothstep(1.0, 4.0, len));
    if(m < WAY){                                                     // the channel
        u = (float(m) + 0.5) / float(WAY);
        P = along(l.a, D, jagged(u, l.who, bends, seg));
        ds = len * seg / float(WAY); power = l.on * (1.0 + 1.2 * smoothstep(0.96, 1.0, u)); where = u;          // (and where it strikes the ground)
    } else {
        int b, n; float x, from;
        bool twig = m >= WAY + 14 * BRANCH;
        if(!twig){ b = (m - WAY) / BRANCH; x = (float((m - WAY) % BRANCH) + 0.5) / float(BRANCH); }
        else { n = (m - WAY - 14 * BRANCH) / TWIG; b = n / 2; x = (float((m - WAY - 14 * BRANCH) % TWIG) + 0.5) / float(TWIG); }
        vec3 h = hash33(vec3(l.who, 71 + b, 7)), g = hash33(vec3(l.who, 91 + b, 7));
        from = where = 0.02 + 0.88 * (float(b) + h.x) / 14.0;
        if(g.z < 0.20) return false;
        vec3 A = along(l.a, D, jagged(from, l.who, bends, seg));
        // it leaves the channel at an acute angle, forward, and is shorter the later it does
        float w = TAU * h.y, tilt = 0.40 + 0.70 * h.z;
        vec3 E = along(vec3(0.0), D, (0.08 + 0.42 * g.x * g.x) * (1.0 - 0.40 * from) * mix(1.0, 0.62, smoothstep(1.0, 4.0, len)) * vec3(cos(tilt), sin(tilt) * cos(w), sin(tilt) * sin(w)));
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
    power *= comesOut(l.kind, where);
    if(power < 1e-4) return false;
    // it begins in the middle of the ash, breaks out through the skin of it toward us, runs along that, now under it, now over it, and then leaves it for the ground
    float y = max(P.y, 0.03), R = wide(y), on_it = l.kind > 1.5 ? smoothstep(0.30, 1.30, P.y) : smoothstep(0.03, 0.27, where) * smoothstep(0.92, 0.55, where);
    vec3 c = spine(y);
    P.z = mix(P.z, min(P.z, c.z - sqrt(max(R * R - sq(P.x - c.x), 0.0)) * (1.22 + 0.30 * (tnoise(vec3(P * 2.6)) - 0.5))), on_it);          // (only how far off it is: moved sideways too it would run in straight lines)
    P += VENT() - AT;
    return true;
}

// Clots are as pieces of anything torn are: very many small ones, a few large. u: 0..1. All shine alike for their heat, whatever their size.
float clot(float u){ return min(0.0019 * pow(max(1.0 - u, 1e-4), -0.40), 0.0095); }
float cools(float size){ return 3.4 + 1900.0 * size; }               // seconds
// Is it a drop of a splash that is none any more, or was none yet? (most are: it is told before anything else is asked)
bool dry(int id){
    int e = id - (FOUNTAIN + BEATS + BLAST + BOMBS + EMBERS + 8 * BOLT + HOUSES + SNARES + JETS);
    if(e < 0 || e >= SPRAY) return false;
    vec4 s = texelFetch(u_sim, ivec2(e < FAR_ONES * DROPS ? e / DROPS : FAR_ONES + (e - FAR_ONES * DROPS) / DRIPS, SPLASH), 0);
    return s.w < 0.015 || u_time < s.z || u_time - s.z > 1.0 + 8.0 * sqrt(s.w);
}
// ---- STEAM: how much of a light comes through what stands before it. d: from us to the light. (The town's lamps count as nearer than they are, or the ground would hide them: so nothing else hides them either)
float veiled(vec3 d){
    vec4 box = texelFetch(u_sim, ivec2(BOX_AT, PLUME_AT + 1), 0);
    vec2 g = (d.xy / d.z - box.xy) / max(box.zw - box.xy, 1e-4);
    if(box.z <= box.x || any(lessThan(g, vec2(0.0))) || any(greaterThanEqual(g, vec2(1.0)))) return 1.0;
    int n_ = int(g.y * float(TILES_Y)) * TILES_X + int(g.x * float(TILES_X));
    vec4 in0 = texelFetch(u_sim, ivec2(TILE_AT + n_ % TILED, PLUME_AT + n_ / TILED), 0), in1 = texelFetch(u_sim1, ivec2(TILE_AT + n_ % TILED, PLUME_AT + n_ / TILED), 0);
    float far_ = length(d), tau = 0.0;
    for(int w = 0; w < 8 + NIL; w++){
        uint m = uint(w < 4 ? in0[w] : in1[w - 4]);
        for(int n = 0; n < 24 && m != 0u; n++){
            uint low = m & (~m + 1u); m ^= low;
            int i = 24 * w + int(log2(float(low)) + 0.5);
            vec4 c = texelFetch(u_sim, ivec2(i, PLUME_AT), 0);
            vec3 mid = c.xyz + vec3(AT.x, 0.0, AT.z) - EYEAT;
            float by = dot(mid, d) / far_, h = sq(c.w) - dot(mid, mid) + by * by;
            if(h > 0.0 && by < far_ + 0.04) tau += 2.6 * texelFetch(u_sim, ivec2(i, PLUME_AT + 1), 0).x / (0.05 + pow(c.w, 0.85)) * h / c.w;
        }
    }
    return exp(-tau);
}
// ---- STEAM end
// A point at P (from the mountain's middle), so large: where it is in the picture. near: so much nearer than it is it counts when something hides it. false: it is behind us.
bool placed(vec3 P, float size, float near, out vec2 p, out float radius){
    vec3 d = P + vec3(AT.x, 0.0, AT.z) - EYEAT;
    p = vec2(9.0); radius = 0.0;
    if(d.z < 0.5) return false;
    wf_depth = length(d) - near; wf_soft = 0.08;
    p = vec2(d.x * FLIP, d.y) * FOC / d.z + vec2(0.0, HZ); radius = size * FOC / d.z;
    return true;
}
// ---- CLOTS: point e of CLOT_POINTS. drawn: so many seconds later than now it is asked for (its way through the shutter)
// Drops and sparks that come off a clot as it flies, each from where the clot was then, and a handful that it throws up where it strikes.
void clotPoint(int e, float drawn, out vec2 p, out float radius, inout vec3 light){
    p = vec2(9.0); radius = 0.0;
    bool great = e < GREAT * DROPLETS;
    int i = great ? e / DROPLETS : GREAT + (e - GREAT * DROPLETS) / DROPLET, j = great ? e % DROPLETS : (e - GREAT * DROPLETS) % DROPLET;
    float when = texelFetch(u_sim, ivec2(i, CLOT_AT), 0).x;
    if(when <= 0.0 || u_time <= when) return;
    Rope r = rope(i);
    vec3 h = hash33(vec3(r.who, 351.0, j)), g = hash33(vec3(r.who, 352.0, j));
    float k = floor(h.x * r.beads), t = u_time - when, hot, size;
    vec4 down = texelFetch(u_sim, beadCell(i, k), 0), on_ = texelFetch(u_sim1, beadCell(i, k), 0);
    bool lies = down.w >= when;
    vec3 P;
    if(j % 4 == 3){                                                  // where it strikes
        float s = u_time - down.w;
        if(!lies || s < 0.0 || s > 0.9 || on_.z > 2.5) return;
        s = max(s + 0.6 * drawn, 0.0);
        vec3 up = vec3(on_.x, 0.8, on_.y);
        P = down.xyz + (vec3(g.x - 0.5, 0.25 + 0.75 * g.y, g.z - 0.5) + 0.35 * up) * upTo(0.05 + 0.09 * on_.w * on_.w) * (0.35 + 0.65 * h.y) * s - vec3(0.0, 0.5 * WEIGHT * s * s, 0.0);
        hot = 1.00 * exp(-s / (0.40 + 0.35 * h.z)); size = 0.0024 + 0.0034 * h.z * h.z;
    } else {
        float life = 0.30 + 0.55 * h.y, n = t / life + h.z, ago = fract(n) * life, then = t - ago;
        vec3 o = hash33(vec3(floor(n) * 64.0 + float(j), 353.0, r.who));
        if(then < 0.03 || (lies && then > down.w - when) || o.x > 0.95 * exp(-then / 1.6)) return;
        ago = max(ago + 0.8 * drawn, 0.0);
        vec3 v = paceOf(r, k) * (1.0 + 1.2 * exp(-then / 0.075)) - vec3(0.0, WEIGHT * then, 0.0);
        P = beadAt(r, k, then) + ballOf(r, k) * 0.7 * (g - 0.5) + (v * (0.80 + 0.25 * o.y) + (0.10 + 0.25 * length(r.apart)) * (o.yzx - 0.5)) * ago - vec3(0.0, 0.5 * WEIGHT * ago * ago, 0.0);
        hot = 0.98 * exp(-then / 3.2) * exp(-ago / (0.35 + 0.35 * o.z)); size = 0.0018 + 0.0028 * o.z * o.z;
    }
    if(P.y < 0.02 || hot < 0.08 || !placed(P, size, 0.03, p, radius)) return;
    light = molten(hot) * 2.4 * hot * hot * hot;
}
// ---- CLOTS end
// ---- BRANDS: point e of BRAND_POINTS
// Where listed stone n was at the moment `then`, how fast it went, and what it did (rows after BRAND_AT). false: that is not known, or it had not gone yet.
bool wasAt(int n, int g, float then, out vec3 P, out vec3 V, out float did){
    ivec2 at = ivec2(g & 511, ROCKS + (g >> 9));
    float now = u_time - wf_shift - u_ahead, i = floor(then / APART), end = (i + 1.0) * APART;
    vec4 b = vec4(texelFetch(u_sim, at, 0).xyz, now), w = vec4(texelFetch(u_sim1, at, 0).xyz, texelFetch(u_sim, at, 0).w);
    P = b.xyz + w.xyz * (then - now); V = w.xyz; did = w.w;
    if(then >= now - 1e-3) return did > 1.9 && did < 3.9;
    ivec2 c0 = pathCell(n, int(mod(i, float(MARKS)))), c1 = pathCell(n, int(mod(i + 1.0, float(MARKS))));
    vec4 a = texelFetch(u_sim, c0, 0), v = texelFetch(u_sim1, c0, 0);
    did = v.w;
    if(abs(a.w - i * APART) > 0.02 || did < 1.9 || did > 3.9) return false;
    if(end < now - 0.006){ b = texelFetch(u_sim, c1, 0); w = texelFetch(u_sim1, c1, 0); if(abs(b.w - end) > 0.02) return false; }
    float h = b.w - a.w, x = sat((then - a.w) / max(h, 1e-4)), y = x * x * (3.0 - 2.0 * x), k = x * (1.0 - x);
    P = mix(a.xyz, b.xyz, y) + h * k * ((1.0 - x) * v.xyz - x * w.xyz);          // (a curve with both ends' speeds: exact for what flies by its weight)
    V = mix(v.xyz, w.xyz, x);
    return true;
}
void brandPoint(int e, float drawn, out vec2 p, out float radius, inout vec3 light){
    p = vec2(9.0); radius = 0.0;
    int n, k, many;                                                  // most of the fire is the first ones'
    if(e < 16 * MOST){ many = MOST; n = e / MOST; } else if((e -= 16 * MOST) < 24 * MANY_OF){ many = MANY_OF; n = 16 + e / MANY_OF; } else { e -= 24 * MANY_OF; many = SOME; n = 40 + e / SOME; }
    k = e % many;
    vec4 who = texelFetch(u_sim, ivec2(n, BRAND_AT), 0);
    if(who.x < -0.5) return;
    int g = int(who.x + 0.5);
    float went = texelFetch(u_sim1, ivec2(g & 511, ROCKS + (g >> 9)), 0).w, rho = who.z, kind = fract(0.618034 * float(k)), did;
    if(u_time - went < 0.0 || u_time - went > 45.0) return;
    vec3 h = hash33(vec3(k, 191.0, who.x)), j = hash33(vec3(k, 192.0, who.x)), P, V;
    if(k < 2){                                                       // its light on the air and on the ground beside it
        if(!wasAt(n, g, u_time, P, V, did)) return;
        float hot = heatOf(g, u_time - went);
        light = molten(0.30 + 0.30 * hot) * hot * hot * (k == 0 ? 0.012 : 0.006);
        placed(P, rho * (k == 0 ? 3.0 : 7.5) + 0.006, 0.12, p, radius);
        return;
    }
    // each point leaves the stone, has its time, and leaves it anew
    float big = sqrt(rho / 0.05), life = kind < 0.42 ? (0.17 + mix(0.38, 0.60, smoothstep(0.035, 0.060, rho)) * h.x * h.x) * max(big, 0.8) : kind < 0.72 ? 0.45 + 0.95 * h.x : kind < 0.78 ? 0.9 + 0.6 * h.x : 1.1 + 0.85 * h.x, one = floor(u_time / life + h.y), t = u_time - (one - h.y) * life, f = t / life;
    vec3 o = hash33(vec3(k, 193.0 + mod(one, 1024.0), who.x)), way = normalize(o - 0.5 + 1e-3);
    if(!wasAt(n, g, u_time - t + (kind < 0.42 ? 0.45 * drawn : 0.0), P, V, did)) return;
    float hot = heatOf(g, u_time - t - went), fast = length(V), lies = did > 1.9 && fract(did) > 0.2 ? 1.0 : 0.0, size, burns;
    if(hot < 0.25) return;
    if(kind >= 0.78){                                                // smoke: it comes to rest in the air, which is not still, drifts off, swells and tears. Lit by the stone at its root, after that only by the moon
        float thick = smoothstep(0.34, 0.66, tnoise(vec3(5.0 * (u_time - t), 7.0 * h.z, who.x)));
        vec3 q = vec3(1.9 * P.xy, 1.9 * P.z + 0.25 * u_time);
        P += way * rho * 0.6 + V * 0.12 * (1.0 - exp(-t / 0.12)) + 2.6 * WIND * t + vec3(0.0, 0.035 * t, 0.0) + 0.42 * t * (vec3(tnoise(q), tnoise(q.yzx + 5.0), tnoise(q.zxy + 9.0)) - 0.5) + 0.05 * t * (j - 0.5);
        size = 0.30 * rho + 0.008 + 0.034 * t * (0.6 + 0.8 * j.x);
        light = (molten(0.46) * 0.085 * hot * exp(-t / 0.16) + (moonlight() * 0.85 + vec3(luma(moonlight()))) * 0.0042) * thick * (0.4 + 0.6 * smoothstep(0.1, 0.8, fast)) * smoothstep(0.0, 0.12, f) * smoothstep(1.0, 0.30, f);
    } else if(kind < 0.42){                                          // flames: gas that burns, stops in the air at once, licks upward and tears off
        float s = t;
        // (the tail is as bright however fast the stone goes: the shorter it is the more of its points lie on one another)
        float long_ = 0.25 * fast * big + 1.3 * rho;
        P += way * rho * mix(0.90, 0.25, f) + V * 0.05 * (1.0 - exp(-s / 0.05)) + vec3(0.0, (0.08 + 0.22 * h.z) * s * big, 0.0) + 0.045 * big * f * (vec3(tnoise(vec3(P.xy * 11.0, 4.0 * u_time)), 0.5, tnoise(vec3(P.zy * 11.0, 4.0 * u_time + 7.0))) - 0.5);
        size = rho * mix(0.40, 0.10, sqrt(f)) * (0.6 + 0.6 * j.x) + 0.0010; burns = mix(0.84, 0.40, f) * (0.82 + 0.18 * hot);
        light = molten(burns) * burns * burns * min(mix(3.6, 6.5, smoothstep(0.035, 0.060, rho)) * long_ / (float(many) * rho), 0.34) * smoothstep(0.32, 0.75, hot) * smoothstep(0.0, 0.25, f) * sq(smoothstep(1.0, 0.25, f)) * max(smoothstep(0.20, 1.0, fast), 0.50 * lies);
    } else {                                                         // sparks that are left behind, and drops of what is molten: they fall
        bool drop_ = kind >= 0.72;
        if(o.z > (drop_ ? smoothstep(0.45, 0.90, hot) : 1.0) * smoothstep(0.05, 0.60, fast)) return;
        float s = max(t + drawn, 0.0);
        P += way * rho * 0.85 + (V * (drop_ ? 0.80 : 0.35 + 0.50 * j.x) + (drop_ ? 0.06 : 0.26) * (hash33(vec3(k, 194.0 + mod(one, 1024.0), who.x)) - 0.5)) * s - vec3(0.0, 0.5 * WEIGHT * s * s, 0.0);
        size = drop_ ? 0.0030 + 0.0022 * j.y : 0.0013 + 0.0014 * j.y * j.y; burns = (drop_ ? 0.92 : 1.0) * (0.70 + 0.30 * hot) * exp(-t / (drop_ ? 1.6 : 0.75));
        light = molten(burns) * 2.4 * burns * burns * burns * smoothstep(0.0, 0.12, f) * smoothstep(1.0, 0.50, f);
    }
    if(P.y < 0.0) return;                                            // (the sea puts it out)
    placed(P, size, 0.02, p, radius);
}
// ---- BRANDS end
// ---- FLOWS: point e of FLOW_POINTS. Where it is hottest and quickest the lava spits: a spark hops off it, goes on with it, falls back and is gone
void flowPoint(int e, float drawn, out vec2 p, out float radius, inout vec3 light){
    p = vec2(9.0); radius = 0.0;
    if(IS <= 0.0) return;
    vec3 h = hash33(vec3(e, 211.0, 7.0));
    float span = 0.8 + 0.8 * h.x, turn = u_time / span + h.y, t = fract(turn) * span + drawn;
    vec3 a = hash33(vec3(e, 212.0, floor(turn))), b = hash33(vec3(e, 213.0, floor(turn)));
    vec2 P = vec2(POOL.x, -POOL.y / OVAL.y) + POOL.z * vec2(3.6 * (a.x - 0.5) - 0.2, 0.3 - 2.6 * a.y), g;
    if(t < 0.0 || !onFlow(P, g)) return;
    ivec2 c = ivec2(g) + ivec2(0, FLOW_AT);
    vec4 l = texelFetch(u_sim, c, 0), m = texelFetch(u_sim1, c, 0);
    float on = smoothstep(0.55, 0.80, l.z) * smoothstep(0.045, 0.11, length(m.xy)) * smoothstep(0.006, 0.014, l.y), y = upTo(0.012 + 0.080 * b.x * b.x) * t - 0.5 * WEIGHT * t * t, hot = 0.98 * exp(-t / 0.55);
    if(on < 0.01 || y < 0.0) return;
    vec2 goes = rides(m.xy) + 0.12 * (b.yz - 0.5);
    if(!placed(vec3(P.x + goes.x * t, l.x + l.y + y, P.y + goes.y * t), 0.0014 + 0.0012 * a.z, 0.06, p, radius)) return;
    light = molten(hot) * 2.2 * hot * hot * hot * on;
}
// ---- FLOWS end
// ---- SURF: point e of SHORE_POINTS, what the water throws up where it meets the lava
float bank(vec2 P){ vec2 g; if(!onFlow(P, g)) return 0.0; vec4 l = textureLod(u_sim, flowAt(g, 0), 0.0); return max(l.x + l.y, 0.0); }          // how high the ground is at the shore, with the lava on it (0: the sea)
void shorePoint(int e, float drawn, out vec2 p, out float radius, inout vec3 light){
    p = vec2(9.0); radius = 0.0;
    if(IS <= 0.0) return;
    if(e >= SPITS * SPIT + LESSER * LESS){                           // what burns: a house, a tree. Tongues that lick up and tear off, a few sparks, its light on the ground, a little smoke (as the fires near the town)
        e -= SPITS * SPIT + LESSER * LESS;
        int s = e / CATCH, k = e % CATCH;
        vec4 a, b;
        float burns = catches(s, a, b), ago = u_time - a.w;
        if(burns < 0.01) return;
        float beats_ = 0.72 + 0.56 * tnoise(vec3(5.0 * u_time, b.w * 7.0, 1.0)), foot = max(a.y, bank(a.xz) + 0.002), size, hot;
        vec3 h = hash33(vec3(k, 431.0, b.w)), P;
        if(k < 112){
            int one_ = k / 7, up_ = k % 7;
            vec3 m = hash33(vec3(one_, 432.0, b.w));
            float life = 0.26 + 0.34 * m.x, f = fract(u_time / life + m.y), one = floor(u_time / life + m.y), h_ = float(up_) / 6.0, wide_ = (0.013 + 0.022 * b.y) * (b.z > 0.5 ? 0.85 : 1.0);
            vec3 o = hash33(vec3(one_, one, 433.0 + b.w));
            if(o.z > 0.40 + burns) return;
            float tall = (0.008 + 0.036 * burns) * (b.z > 0.5 ? 1.25 : 1.0) * beats_ * (0.35 + 0.95 * o.y * o.y) * smoothstep(0.0, 0.35, f), leans = 0.012 * (tnoise(vec3(4.0 * u_time + 2.0 * h_, float(one_) * 3.0, b.w)) - 0.5);
            P = vec3(a.x + (m.z - 0.5 + 0.25 * (o.x - 0.5)) * wide_ + (0.30 * WIND.x + leans) * h_ * h_, foot + 0.002 + tall * h_ + 0.5 * tall * smoothstep(0.55, 1.0, f), a.z + 0.4 * (o.y - 0.5) * wide_);
            size = (0.0024 + 0.0020 * burns) * (1.0 - 0.50 * h_) * (0.7 + 0.5 * o.y); hot = mix(0.95, 0.52, h_) * (0.84 + 0.16 * beats_);
            light = molten(hot) * hot * hot * mix(0.30, 0.52, sat(2.0 * h_)) * smoothstep(0.0, 0.15, f) * smoothstep(1.0, 0.60, f) * sat(1.7 * burns);
        } else if(k < 124){
            float life = 1.4 + 1.4 * h.x, f = fract(u_time / life + h.y), one = floor(u_time / life + h.y), t = f * life;
            vec3 o = hash33(vec3(k, one, 434.0 + b.w));
            if(o.z > 0.75 * burns) return;
            P = vec3(a.x, foot, a.z) + vec3(0.030 * (o.x - 0.5) + WIND.x * t + 0.040 * (tnoise(vec3(1.7 * u_time, o.x * 40.0, 2.0)) - 0.5) * f, 0.012 + (0.05 + 0.06 * o.y) * t, 0.01 * (o.y - 0.5));
            size = 0.0018; hot = 0.88 * exp(-t / 1.2); light = molten(hot) * 1.5 * hot * hot * smoothstep(1.0, 0.8, f);
        } else if(k < 127){
            P = vec3(a.x, foot + 0.014, a.z - 0.02); size = (0.028 + 0.036 * float(k - 124)) * (0.7 + 0.5 * b.y);
            light = molten(0.58) * burns * beats_ * (k == 124 ? 0.046 : k == 125 ? 0.015 : 0.007);
        } else {
            float life = 6.0 + 2.0 * h.x, f = fract(u_time / life + h.y), t = f * life;
            P = vec3(a.x, foot, a.z) + vec3(1.5 * WIND.x * t * (0.4 + f) + 0.040 * (tnoise(vec3(0.35 * u_time, 3.0 * h.x, b.w)) - 0.5) * f, 0.022 + 0.045 * t * (1.0 - 0.30 * f), 0.0);
            size = 0.014 + 0.070 * f; light = (molten(0.50) * 0.030 * exp(-6.0 * f) + moonlight() * 0.0055 + night() * 0.0024) * burns * smoothstep(0.0, 0.06, f) * smoothstep(1.0, 0.45, f) * smoothstep(0.0, 2.0, ago - t + 2.0);
        }
        if(!placed(P, size, 0.30, p, radius)) return;
        radius = max(radius, 0.00080);
        return;
    }
    // a blast where water has got at the lava: a ragged fan of glowing rags and drops, and white spray among them. All of it flies by its weight until it comes down on the bank, where it lies and goes out, or in the sea, which puts it out at once
    bool great = e < SPITS * SPIT;
    if(!great) e -= SPITS * SPIT;
    int n = great ? e / SPIT : SPITS + e / LESS, k = great ? e % SPIT : e % LESS;
    vec4 a = texelFetch(u_sim, ivec2(n, SURF_AT), 0), b = texelFetch(u_sim1, ivec2(n, SURF_AT), 0);
    float V = upTo(max(a.w, 0.0)), t = u_time - a.z;
    if(a.w <= 0.0 || t < 0.0 || t > 2.0 * V / WEIGHT + 1.6) return;
    vec3 h = hash33(vec3(k, 441.0, b.x)), g = hash33(vec3(k, 442.0, b.x)), v;
    float kind = fract(0.618034 * float(k)), size, hot = 0.0, late, ink = 1.0;
    bool spray = kind > 0.80, rag = kind < 0.56;
    if(rag){                                                         // what belongs to one rag leaves together, its head first, and draws out on the way
        float r = floor(h.x * (great ? 11.0 : 4.0)), u = h.y;
        vec3 o = hash33(vec3(r, 443.0, b.x)), q = hash33(vec3(r, 444.0, b.x));
        float lean = b.y + 1.25 * (o.x - 0.5), fast = V * (0.30 + 0.70 * sqrt(o.z)) * (0.66 + 0.34 * u);
        v = fast * (vec3(lean, 1.0, -0.55 * q.x + 0.22) + 0.10 * (g - 0.5));
        late = 0.075 * (1.0 - u) + 0.05 * q.y;
        size = (0.0014 + 0.0024 * q.z * q.z) * (0.45 + 0.85 * sin(PI * (0.12 + 0.80 * u))); hot = b.z * (0.98 - 0.10 * q.y);
        ink = 0.60;
    } else {
        vec3 o = vec3(h.x + g.x - 1.0, h.y, g.y);
        v = V * (spray ? 0.72 : 1.0) * sqrt(0.06 + 0.94 * h.y * h.y) * vec3(b.y + 1.10 * o.x, 1.0, -0.60 * o.z + 0.22);
        late = (spray ? 0.12 : 0.09) * g.z * g.z;
        size = spray ? 0.0055 + 0.0060 * h.z : 0.0010 + 0.0016 * h.z * h.z * h.z; hot = b.z * 0.96;
    }
    float T = t - late + (spray ? 0.4 : 0.75) * drawn, down = 0.0, y1 = 0.0;
    if(t < late) return;
    T = max(T, 0.0);
    vec3 from = vec3(a.x + 0.018 * (g.x - 0.5), b.w, a.y), P;
    for(int j = 0; j < 3 + NIL; j++){ down = (v.y + sqrt(max(v.y * v.y + 2.0 * WEIGHT * (from.y - y1), 0.0))) / WEIGHT; y1 = bank(from.xz + v.xz * down); }
    float rests = max(T - down, 0.0), at = min(T, down);
    P = from + v * at - vec3(0.0, 0.5 * WEIGHT * at * at, 0.0);
    P.y = max(P.y, 0.0015);
    if(spray){
        float turns_ = at * WEIGHT / max(v.y, 1e-3);                 // (1: at its highest, 2: down)
        if(rests > 0.0) return;
        size *= 1.0 + 1.6 * (1.0 - exp(-at / 0.45));
        vec3 pale = mix(moonlight(), vec3(luma(moonlight())), 0.62);
        light = (pale * 0.42 + molten(0.55) * 0.40 * exp(-at / 0.35)) * 0.190 * sq(0.0060 / size) * smoothstep(0.02, 0.32, at) * smoothstep(2.0, 1.1, turns_);
    } else {
        if(y1 <= 0.0005){ if(rests > 0.06) return; ink *= 1.0 - rests / 0.06; }          // (the sea puts it out)
        hot *= exp(-at / (0.9 + 260.0 * size)) * exp(-rests / 0.45);
        if(hot < 0.16) return;
        light = mix(molten(hot), rich(molten(hot)), 0.7) * 2.5 * hot * hot * hot * hot * ink * (0.12 + 0.88 * smoothstep(0.0, 0.26, at));          // (all of it in one place would be a lamp)
    }
    if(!placed(P, size, 0.25, p, radius)) return;
    radius = max(radius, 0.00070);
}
// ---- SURF end
void particle(int id, out vec2 p, out float radius, out vec3 light){
    if(dry(id)){ p = vec2(9.0); radius = 0.0; light = vec3(0.0); return; }
    setup();
    LEVEL = 0.055;                                                   // (what comes down on the lake meets it at rest: else it would come down at another moment with every bass)
    p = vec2(9.0); radius = 0.0; light = vec3(0.0);
    vec3 P = vec3(0.0), v = vec3(0.0), j = vec3(0.0);
    vec4 hop = vec4(0.12, 0.0, 0.0, 0.0);
    float rests = 0.0, hot = 0.0, power = 1.0, size = 0.0, lasts = 1.0, foot = 0.0, core = 1.0, gas = 0.0, t = 0.0, x = 0.0, ends = 1.0, own = hash11(float(id)), fresh = -1.0, weak_ = 0.0;          // foot: so far from the mouth its light comes up; ends: its own time runs out (it lies on the ground by then, and is cold); fresh: how hot what the blow lays bare is
    int way_ = 0;                                                    // how it goes: 0 thrown, 2 taken up, 3 a house, 4 a light where a piece falls, 5 out of breaking rock, 6 gas
    float drawn = 0.12 * wf_shift / max(u_step, 1e-6);               // drawn as the way it goes in an eighth of a second: a camera's shutter at night
    int extra = id - (FOUNTAIN + BEATS + BLAST + BOMBS + EMBERS + 8 * BOLT + HOUSES);
    if(extra >= SNARES + JETS + SPRAY + STRUCK + FIRES){             // the clots', the burning stones' and the running lava's own
        int e = extra - SNARES - JETS - SPRAY - STRUCK - FIRES;
        if(e < CLOTTED) clotPoint(e, drawn, p, radius, light); else if(e < CLOTTED + BRANDED) brandPoint(e - CLOTTED, drawn, p, radius, light); else if(e < CLOTTED + BRANDED + SEETHED) flowPoint(e - CLOTTED - BRANDED, drawn, p, radius, light); else shorePoint(e - CLOTTED - BRANDED - SEETHED, drawn, p, radius, light);
        return;
    }
    if(extra >= 0 && extra < SNARES){                                // a snare: short sharp sprays out of the crater's rim to both sides, that soon go out
        int n = extra / SNARE, k = extra % SNARE;
        vec4 hit = texelFetch(u_sim, ivec2(n, 39), 0);
        vec3 h = hash33(vec3(k, 101.0, hit.x)), g = hash33(vec3(k, 102.0, hit.x)), way = hash33(vec3(k % 10, 103.0, hit.x));
        t = u_time - hit.y - 0.03 * g.z;
        if(t < 0.0 || t > 2.6 || h.z > 0.15 + 1.1 * hit.z) return;
        ends = smoothstep(2.6, 1.8, t);
        LATE = max(t + drawn, 0.0) - t; t += LATE;
        size = clot(h.y); gas = 0.12; hop = vec4(0.08, 0.0, 0.0, 0.0);
        float hurt = texelFetch(u_sim1, ivec2(n, 39), 0).x;
        ORIGIN = mouth(hurt) + vec3(0.0, 0.10, 0.0);
        weak_ = lakes(hurt);
        if(weak_ > 0.0){                                             // (over the open lake: here and there round its rim)
            vec3 pool = poolOf(hurt);
            float round_ = TAU * (way.x + 0.02 * g.x);
            vec2 at = pool.xy + pool.z * (0.62 + 0.20 * way.z) * vec2(cos(round_), sin(round_));
            ORIGIN = mix(ORIGIN, vec3(at.x, stands(at, hurt), -at.y / OVAL.y), weak_);
        }
        v = normalize(vec3((k % 2 == 0 ? 1.0 : -1.0) * (0.8 + 0.5 * h.x), 0.60 + 0.75 * way.y + 0.55 * g.y, 0.9 * (way.x - 0.5) + 0.45 * (g.x - 0.5))) * upTo(0.26 + 0.90 * hit.z) * (0.45 + 0.55 * way.z) * (0.20 + 0.80 * sqrt(h.x));
        hot = 1.12 * exp(-t / 1.5); power = 1.8 - 0.6 * weak_; hot *= 1.0 - weak_ * (0.42 - 0.22 * hit.z); lasts = 0.8;
        foot = 0.14;
    } else if(extra >= SNARES && extra < SNARES + JETS){             // the last two seconds before a main drop: gas hisses out of the cracks, here and there, oftener and oftener, and stops
        int n = (extra - SNARES) / 270, k = (extra - SNARES) % 270;
        bool gone = IS > WAS && SINCE < 0.7;                         // (its last puffs are still in the air when the rock breaks)
        float now_ = gone ? WAS : IS, next_ = gone ? IS : NEXT, ahead = gone ? -SINCE : AHEAD;
        if(next_ <= now_ || ahead > 2.5) return;
        int b0 = int(floor(now_ + 1e-3)), br = b0 + n % max(lastOf(next_) - b0 + 1, 1);
        vec4 f = told(AT_FAULT, br * FAULTS + int(float(FAULTS) * hash21(vec2(n, 141.0 + now_))));
        float strong = mod(f.w, 10.0);
        vec3 h = hash33(vec3(k, 142.0, n)), g = hash33(vec3(k, 143.0, n));
        t = 0.62 * fract(h.x + u_time / 0.62);
        float then = ahead + t, puff_ = hash21(vec2(n, floor(then / 0.17) + 151.0));          // (when it left; each jet comes in puffs of its own)
        if(strong <= now_ || strong > next_ || t < 0.0 || then < 0.24 || puff_ > 0.25 + 0.60 * smoothstep(2.4, 0.5, then)) return;
        t = max(t + 0.5 * drawn, 0.0);
        vec3 at = vec3(f.x, 0.0, -f.y / OVAL.y), from = vec3(PRESSED[br].x, floors(PRESSED[br])[br] - 0.60, -PRESSED[br].y / OVAL.y);
        at.y = max(whole(at.xz) + (gone ? 1.0 : SWELL) * dome(f.xy, lastOf(next_)), floors(f.xy)[br]);
        vec3 dir = normalize(normalize(at - from) + vec3(0.0, 0.75, 0.0) + 0.6 * (hash33(vec3(n, 144.0, 1.0)) - 0.5));
        P = at + (dir + (0.16 + 1.1 * t) * (g - 0.5)) * (0.30 + 0.34 * hash21(vec2(n, floor(then / 0.17) + 171.0))) * (0.25 + 0.75 * h.y) * (1.0 - exp(-6.0 * t)) + vec3(0.0, 0.03 * t, 0.0);
        way_ = 6; size = 0.0022 + 0.0190 * t;
        light = mix(moonlight() * 0.42 + molten(0.45) * 0.25 * exp(-t / 0.14), molten(0.72) * 1.5, exp(-t / 0.10)) * 0.42 * smoothstep(0.62, 0.20, t) * smoothstep(2.4, 1.2, then);
    } else if(extra >= SNARES + JETS + SPRAY + STRUCK){              // embers come down on the shore: first those that set something alight there, each with its fire, then the others
        int e = extra - SNARES - JETS - SPRAY - STRUCK, n = e / FLAMES, k = e % FLAMES;
        bool sets = e < BURNS * FLAMES;
        vec3 from; vec4 a = vec4(0.0), b = vec4(0.0);
        float burns = 0.0, beats_ = 0.0;
        if(sets){ burns = burning(n, a, b, beats_); if(a.w <= 0.0) return; }
        else {
            e -= BURNS * FLAMES; n = e / TAIL; k = e % TAIL;
            vec3 h = hash33(vec3(n, 185.0, u_drops.x)), g = hash33(vec3(n, 186.0, u_drops.x));
            float X = mix(-3.9, 3.9, h.y), left_ = 0.2 + 9.0 * h.x * h.x, up = upTo(0.3 + 1.6 * g.y);
            if(IS <= WAS || SINCE > 24.0) return;
            a.xyz = vec3(X - AT.x, 0.0, coast(X) + mix(-1.0, 0.8, g.x) - AT.z); a.y = g.x > 0.56 ? cone(length(a.xz * OVAL)) : 0.0;
            b = vec4(u_time - SINCE + left_, mix(WAS, IS, smoothstep(0.0, 3.2, left_)), 0.0, 0.0); a.w = b.x + (up + sqrt(up * up + 2.0 * WEIGHT * max(mouth(b.y).y - a.y, 0.1))) / WEIGHT;
        }
        vec3 h = hash33(vec3(k, 187.0, n)), g = hash33(vec3(k, 188.0, n));
        float all_ = a.w - b.x, ago = u_time - a.w;
        if(k < TAIL){                                                // the ember: one bright clot, and what comes off it behind it
            t = u_time - b.x - 0.045 * float(k) * (0.6 + 0.8 * h.x);
            if(t < 0.0) return;
            float down = t - all_;
            t = clamp(t + drawn, 0.0, all_);
            from = mouth(b.y); v = (a.xyz - from) / all_ + vec3(0.0, 0.5 * WEIGHT * all_, 0.0);
            P = from + v * t - vec3(0.0, 0.5 * WEIGHT * t * t, 0.0) + (k == 0 ? 0.0 : 0.010) * (g - 0.5);
            hot = (k == 0 ? 0.92 : 0.80 - 0.035 * float(k)) * exp(-t / 22.0) * exp(-max(down, 0.0) / (sets ? 0.5 : 0.9));
            if(hot < 0.10 || (down > 0.0 && a.y <= 0.0)) return;     // (the sea puts it out)
            size = k == 0 ? 0.0062 : 0.0030; light = molten(hot) * 2.6 * hot * hot * hot * hot * (k == 0 ? 1.5 : 0.8);
        } else if(ago <= 0.0 || !sets || (k >= 26 && burns < 0.02)) return;
        else if(k < 26){                                             // where it strikes sparks fly
            if(ago > 1.0) return;
            float t2 = max(ago + drawn, 0.0);
            P = a.xyz + vec3(g.x - 0.5, 0.3 + 0.7 * g.y, g.z - 0.5) * upTo(0.090) * (0.4 + 0.6 * h.x) * t2 - vec3(0.0, 0.5 * WEIGHT * t2 * t2, 0.0);
            size = 0.0034; hot = 0.95 * exp(-t2 / 0.5); light = molten(hot) * 2.2 * hot * hot * hot;
        } else if(k < 180){                                          // flames: tongues that lick up and tear off, a chain of points each; a few tall ones among many low, along a strip that creeps on
            int one_ = (k - 26) / 7, up_ = (k - 26) % 7;
            vec3 m = hash33(vec3(one_, 189.5, n));
            float life = 0.28 + 0.40 * m.x, f = fract(u_time / life + m.y), one = floor(u_time / life + m.y), wide_ = 0.016 + 0.095 * smoothstep(1.0, 26.0, ago) * b.w, h_ = float(up_) / 6.0, place = floor(m.z * 7.0);
            vec3 o = hash33(vec3(one_, one, 189.0 + float(n))), where = hash33(vec3(place, 190.0, n));
            if(o.z > 1.15 * burns) return;
            float x_ = (place + 0.8 * (where.x - 0.5)) / 6.0 - 0.5 + 0.13 * (o.x - 0.5), here = 0.35 + 1.30 * tnoise(vec3(2.3 * u_time, place * 9.0, float(n) * 7.0 + 3.0));          // (it burns in seven places side by side, now one higher, now another)
            float tall = (0.016 + 0.070 * burns) * here * beats_ * (1.0 - 0.9 * x_ * x_) * (0.35 + 0.95 * o.y * o.y) * smoothstep(0.0, 0.35, f), leans = 0.018 * (tnoise(vec3(4.0 * u_time + 2.0 * h_, float(one_) * 3.0, float(n))) - 0.5);
            P = a.xyz + vec3(x_ * wide_ + (0.30 * WIND.x + leans) * h_ * h_, 0.002 + 0.014 * where.y * smoothstep(3.0, 20.0, ago) + tall * h_ + 0.5 * tall * smoothstep(0.55, 1.0, f), 0.35 * (o.y - 0.5) * wide_);
            size = (0.0030 + 0.0034 * burns) * (1.0 - 0.50 * h_) * (0.7 + 0.5 * o.y); hot = mix(0.95, 0.50, h_) * (0.84 + 0.16 * beats_);
            light = molten(hot) * hot * hot * mix(0.34, 0.62, sat(2.0 * h_)) * smoothstep(0.0, 0.15, f) * smoothstep(1.0, 0.60, f);
        } else if(k < 192){                                          // sparks go up from it with the hot air
            float life = 1.6 + 1.8 * h.x, f = fract(u_time / life + h.y), one = floor(u_time / life + h.y), t2 = f * life;
            vec3 o = hash33(vec3(k, one, 191.0 + float(n)));
            if(o.z > 0.80 * burns) return;
            P = a.xyz + vec3(0.070 * (o.x - 0.5) + WIND.x * t2 + 0.050 * (tnoise(vec3(1.7 * u_time, o.x * 40.0, 2.0)) - 0.5) * f, 0.020 + (0.07 + 0.08 * o.y) * t2, 0.02 * (o.y - 0.5));
            size = 0.0021; hot = 0.88 * exp(-t2 / 1.4); light = molten(hot) * 1.6 * hot * hot;
        } else if(k < 195){                                          // its light in the air and on the ground round it
            P = a.xyz + vec3(0.0, 0.020, -0.02); size = (0.045 + 0.060 * float(k - 192)) * (0.7 + 0.5 * b.w);
            light = molten(0.58) * burns * beats_ * (k == 192 ? 0.070 : k == 193 ? 0.022 : 0.010);
        } else {                                                     // its smoke, thin, lit from below, bent over by the wind
            float life = 8.0 + 3.0 * h.x, f = fract(u_time / life + h.y), t2 = f * life;
            P = a.xyz + vec3(1.5 * WIND.x * t2 * (0.4 + f) + 0.060 * (tnoise(vec3(0.35 * u_time, 3.0 * h.x, float(n))) - 0.5) * f, 0.030 + 0.052 * t2 * (1.0 - 0.30 * f), 0.03 * (g.y - 0.5));
            size = 0.020 + 0.105 * f; light = (molten(0.50) * 0.034 * exp(-6.0 * f) + moonlight() * 0.0060 + night() * 0.0026) * burns * smoothstep(0.0, 0.06, f) * smoothstep(1.0, 0.45, f);
        }
        if(sets && k >= TAIL) P.y = max(P.y, a.y);
        P += vec3(AT.x, 0.0, AT.z);
        vec3 d = P - EYEAT;
        if(d.z < 0.5) return;
        wf_depth = length(d) - (sets && k >= TAIL ? 0.40 : 0.05);          // (we look along the ground: every ridge before it would hide its foot)
        wf_soft = 0.05;
        p = vec2(d.x * FLIP, d.y) * FOC / d.z + vec2(0.0, HZ);
        radius = max(size * FOC / d.z, 0.00085);
        return;
    } else if(extra >= SNARES + JETS + SPRAY){                       // a hot stone strikes the slope: a handful of sparks fly up from it, fall and go out
        int e = extra - SNARES - JETS - SPRAY, n = e / 4, k = e % 4;
        if(e >= PIECES * 4){                                         // where a hot one strikes hard it bursts: embers fly up from it by their weight, hop on down the slope, roll and lie there glowing, and the ground is lit for a moment
            e -= PIECES * 4; n = e / BITS; k = e % BITS;
            vec4 it = texelFetch(u_sim, ivec2(HIT_AT + n, BRAND_AT), 0), how = texelFetch(u_sim1, ivec2(HIT_AT + n, BRAND_AT), 0), V = texelFetch(u_sim, ivec2(HIT_AT + BLOWN + n, BRAND_AT), 0);
            float much = how.x, all_ = burstFor(much);
            t = u_time - it.w;
            if(much <= 0.0 || t < 0.0 || t > all_) return;
            vec3 h = hash33(vec3(k, 173.0, V.w)), g = hash33(vec3(k, 174.0, floor(8.0 * it.w)));
            vec2 out_ = it.xz / max(length(it.xz), 0.05);
            if(k == 0){ way_ = 2; P = it.xyz; size = 0.030 + 0.030 * much; light = molten(0.55) * 0.16 * min(much, 1.6) * smoothstep(0.0, 0.03, t) * exp(-t / 0.20); placed(P, size, 0.14, p, radius); return; }
            if(h.z > 0.22 + 0.42 * much) return;
            LATE = max(t + drawn, 0.0) - t; t += LATE;
            vec3 up = normalize(vec3(0.75 * out_.x, 1.0, 0.75 * out_.y));
            ORIGIN = it.xyz + 0.006 * up; HOLE = false;
            v = 0.42 * V.xyz + (up * (0.35 + 0.75 * g.y) + 1.25 * (vec3(g.x, h.x, g.z) - 0.5)) * upTo(0.045 + 0.115 * much) * (0.45 + 0.75 * h.y);
            v.y = max(v.y, 0.04);
            bool chunk = k < 7;
            size = chunk ? 0.0034 + 0.05 * how.z * g.z : 0.0013 + 0.0019 * h.y * h.y; hop = vec4(0.10 + 0.24 * g.z, 0.05 * (g.x - 0.5), 0.05 * (g.z - 0.5), (chunk ? 0.9 : 0.5) * h.x);
            hot = (0.72 + 0.28 * how.y) * exp(-t / (chunk ? 3.4 : 1.7)); lasts = chunk ? 1.5 : 0.7; power = chunk ? 1.2 : 1.35; fresh = 0.0; ends = smoothstep(all_, all_ - 1.0, t);
        } else {
        ivec2 at = ivec2(n & 511, BLOWS + (n >> 9));
        vec4 S = texelFetch(u_sim, at, 0), S1 = texelFetch(u_sim1, at, 0), me = told(AT_PIECE, n);
        t = u_time - S.w;
        if(me.w < -0.5 || t < -0.05 || t > 1.5 || S1.y > 0.5) return;
        t = max(t + drawn, 0.0);
        float warm = heatOf(n, S.w - texelFetch(u_sim1, at - ivec2(0, 2 * EACH), 0).w), hard = min(S1.x, 1.6);
        vec3 h = hash33(vec3(k, 171.0, n)), g = hash33(vec3(floor(8.0 * S.w), 172.0, e));
        if(h.z > 0.15 + 1.1 * hard * warm) return;
        P = S.xyz + vec3(0.0, 0.004, 0.0) + vec3(g.x - 0.5, 0.35 + 0.65 * g.y, g.z - 0.5) * upTo(0.03 + 0.13 * hard) * (0.4 + 0.6 * h.x) * t - vec3(0.0, 0.5 * WEIGHT * t * t, 0.0);
        way_ = 2; size = 0.0015 + 0.0016 * h.y * h.y; hot = (0.60 + 0.50 * warm) * exp(-t / (0.25 + 0.45 * h.y)); power = 1.1; ends = smoothstep(1.5, 1.0, t);
        }
    } else if(extra >= SNARES + JETS){                               // a splash in the bay (finger, stem). Most of its drops are large, soft and faint and melt into one mass; at the heads and in what falls they are fine and sharp. Every third is seen in the water below as well
        int e = extra - SNARES - JETS;
        bool great = e < FAR_ONES * DROPS;
        if(!great) e -= FAR_ONES * DROPS;
        int k = great ? e % DROPS : e % DRIPS;
        ivec2 cell_ = ivec2(great ? e / DROPS : FAR_ONES + e / DRIPS, SPLASH);
        vec4 s = texelFetch(u_sim, cell_, 0), s1 = texelFetch(u_sim1, cell_, 0);
        t = max(u_time - s.z + 0.7 * drawn, 0.0);
        float who = whose(s), big = s.w / 0.55, quick = sqrt(big), kind = fract(0.618034 * float(k)), T, part, soft = 0.0, ink = 1.0, thin_ = 1.0, skin = 0.03;
        vec3 h = hash33(vec3(k, 161.0, who)), g = hash33(vec3(k, 162.0, who)), o_ = hash33(vec3(k, 167.0, who)), V, q = vec3(0.0);
        vec3 aside = vec3(h.x + g.x - 1.0, h.y + g.y - 1.0, h.z + g.z - 1.0);           // (nearer the middle more often)
        vec2 c;
        float f = floor(o_.x * fingers(who, s.w));
        V = finger(f, who, s.w, s1.zw, c);
        vec4 up_ = stem(who, s.w, s1.zw);
        if(kind < 0.50 || (kind >= 0.72 && kind < 0.91)){            // the fingers: the mass of each, its head, and the rain out of it
            bool mass = kind < 0.42, veil = kind >= 0.42 && kind < 0.50, rain = kind >= 0.83;
            if(veil){ float a = TAU * g.z; c = vec2(cos(a), sin(a)); V = vec3(c.x * 0.34, 1.0, c.y * 0.34) * V.y * 0.72; }          // (thin veils between them)
            part = mass || veil ? 0.20 + 0.80 * sqrt(o_.y) : rain ? 0.45 + 0.55 * o_.y : 0.82 + 0.30 * o_.y * o_.y;
            T = t - (mass ? 0.13 * o_.z * o_.z * quick : 0.05 * o_.z);          // (it goes on for a moment: the last of a finger trails behind)
            q = vec3(c.x, 0.0, c.y) * 0.8 * s1.y + (V * part + aside * V.y * (veil ? 0.22 : 0.035 + 0.135 * part * part)) * T;
            float turns_ = T * WEIGHT / max(V.y * part, 1e-3), lump = tnoise(vec3(8.0 * part + 13.0 * f, 2.8 * aside.x + 5.0, who));          // (1: at its highest, 2: down)
            if(mass || veil){ soft = 1.0; ink = (veil ? 0.45 : 1.0) * (0.12 + 1.85 * smoothstep(0.30, 0.70, lump)) * mix(1.0, 0.30, smoothstep(0.7, 1.9, turns_)) * (0.22 + 0.78 * smoothstep(0.0, 0.9 * quick, t) + 1.2 * exp(-t / 0.07)); thin_ = part * part * (0.75 + 0.5 * length(aside)); }
            else ink = rain ? smoothstep(0.85, 1.25, turns_) : exp(-0.8 * turns_);
        } else if(kind < 0.72){                                      // the stem: a surge that lasts a quarter of a second, blunt at its head
            part = 0.16 + 0.84 * pow(o_.y, 0.55);
            T = t - up_.w - 0.22 * o_.z * quick;
            q = aside * (0.052 * big + vec3(0.12, 0.05, 0.12) * quick * T * (0.35 + 0.65 * part)) + up_.xyz * part * T;
            float turns_ = T * WEIGHT / (up_.y * part);
            soft = kind < 0.68 ? 1.25 : 0.0;
            ink = soft > 0.0 ? (0.35 + 1.30 * smoothstep(0.30, 0.70, tnoise(vec3(7.0 * part, 2.0 * aside.x + 9.0, who + 3.0)))) * mix(1.0, 0.35, smoothstep(0.9, 1.9, turns_)) * (0.16 + 0.64 * smoothstep(0.0, 1.1 * quick, T)) : 1.0;
            thin_ = 0.55 * part * part + 0.45 * abs(aside.x);
        } else if(kind < 0.96){                                      // the strike: a sheet that shoots out flat over the sea, and the air stops it
            T = t;
            float a = TAU * g.z;
            c = vec2(cos(a), sin(a));
            q = vec3(c.x, 0.0, c.y) * (0.9 * s1.y + (0.9 + 1.9 * o_.y) * quick * (1.0 - exp(-4.5 * T)) / 4.5) + vec3(0.0, sqrt(2.0 * WEIGHT * big * (0.004 + 0.050 * o_.z * o_.z)) * T, 0.0);
            soft = k % 2 == 0 ? 0.75 : 0.0; ink = (soft > 0.0 ? 2.4 : 1.5) * exp(-T / 0.26); skin = 0.004;
        } else {                                                     // and where the water comes down it throws up drops once more
            bool mid = kind > 0.985;
            part = 0.25 + 0.75 * o_.y;
            vec3 W = mid ? up_.xyz : V;
            float down = (mid ? up_.w : 0.0) + 2.0 * W.y * part / WEIGHT, a = TAU * g.z;
            T = t - down;
            q = vec3(c.x, 0.0, c.y) * (mid ? 0.0 : 0.8 * s1.y) + vec3(W.x, 0.0, W.z) * part * down + vec3(cos(a), 0.0, sin(a)) * (0.03 + 0.12 * h.x) * quick * T + aside * vec3(0.05, 0.0, 0.05) * big + vec3(0.0, sqrt(2.0 * WEIGHT * big * (0.010 + 0.065 * h.y * h.y)) * T, 0.0);
        }
        if(T < 0.0) return;
        q.y -= 0.5 * WEIGHT * T * T;
        if(q.y < 0.0) return;
        bool below_ = k % 3 == 2;
        P = vec3(s.x + AT.x, 0.0, s.y + AT.z) + vec3(q.x, below_ ? -q.y : q.y, q.z);
        vec3 d = P - EYEAT;
        if(d.z < 0.5) return;
        // a soft one swells as it flies, and its light spreads over all of it
        size = soft > 0.0 ? big * soft * (0.55 + 0.9 * g.x * g.x) * (0.0125 + 0.0170 * (1.0 - exp(-T / (0.8 * quick)))) * (great ? 1.0 : 1.35) : (0.0007 + 0.0015 * g.x * g.x * g.x) * (0.65 + 0.35 * big);
        float moon_ = sat(0.50 + 0.55 * q.x * sign(MOONWAY.x) / (0.30 * big) + 0.20 * aside.x);          // (the side toward the moon is the light one)
        vec3 pale = mix(moonlight(), vec3(luma(moonlight())), 0.62), fire = mix(molten(0.62), vec3(luma(molten(0.62))), 0.35) * mix(CALM, HEAT * NOW, 0.35), inside = molten(0.66) * s1.x * exp(-t / (0.42 * quick)) * exp(-length(q) / (0.22 * big));
        if(soft > 0.0) light = (pale * (0.16 + 0.84 * moon_ * moon_) * (0.14 + 0.86 * thin_) + fire * 0.42 * thin_ * thin_ + inside * 2.4) * (great ? 0.052 : 0.085) * ink * sq(0.0125 * big * soft / size) * smoothstep(0.0, skin * big, q.y);
        else light = (pale * (0.16 + 0.62 * moon_) + fire * 0.16 + inside * 1.6) * ink * (0.45 + 0.9 * g.y) * exp(-T / 3.0);
        if(below_) light *= 0.42 * smoothstep(0.30, 0.65, tnoise(vec3(P.x * 14.0, (P.y + 0.1 * P.z) * 150.0, 2.2 * u_time)));          // (broken by the ripples)
        wf_depth = below_ ? length(d) * EYEAT.y / (EYEAT.y - P.y) - 0.01 : length(d) - (soft > 0.0 ? 0.05 : 0.02);
        wf_soft = soft > 0.0 ? 0.12 : 0.02;
        p = vec2(d.x * FLIP, d.y) * FOC / d.z + vec2(0.0, HZ);
        radius = size * FOC / d.z;
        return;
    }
    int house = id - (FOUNTAIN + BEATS + BLAST + BOMBS + EMBERS + 8 * BOLT);
    if(house >= 0 && extra < 0){                                                  // the lights of houses, along the shore, close together in two places, and a few up on the slope. Those by the water stand in it too (scene)
        vec3 h, g;
        float on = u_drops.x > 0.5 ? lampOn(house) : 1.0;            // (the lava takes those that it comes to)
        if(!lampAt(house, P, h, g) || on <= 0.0) return;
        way_ = 3; size = (house < 420 ? 0.0027 : 0.0019) + 0.0016 * g.y * g.y;
        light = lamplight(h.y) * (0.9 + 2.2 * h.x) * (0.90 + 0.10 * sin(u_time * (0.7 + 2.0 * h.y) + 40.0 * h.x)) * on;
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
        wf_soft = 0.45;
        return;
    }
    if(way_ != 0 || extra >= 0) ; else if(id < FOUNTAIN){                          // the fountain: every clot as fast as the song was loud when it left
        vec3 h = hash33(vec3(id, 21, 7)), r = hash33(vec3(id, 22, 7));
        // the higher it may go the longer it has to itself, until it is down and cold. Only then is it thrown anew
        float tall = 0.04 + 0.96 * pow(r.y, 0.80), span = (2.8 + 9.0 * sqrt(tall) + 0.8 * h.z) * PACE, one = floor(u_time / span + h.x), birth = (one - h.x) * span;
        if(birth < 0.05) return;
        t = u_time - birth;
        float hurt = hurtAt(t);
        ORIGIN = mouth(hurt);
        ends = smoothstep(span, span - 1.0, t);
        vec4 was = texelFetch(u_sim, slot(birth), 0);
        float kind = floor(0.5 * was.w);
        was.w -= 2.0 * kind;
        vec3 g = hash33(vec3(id, 23.0, one));
        float jet = floor(birth / 0.70), loud = r.z < 0.4 ? was.x : r.z < 0.75 ? was.y : was.z;
        vec3 way = hash33(vec3(id % 5, 24.0, jet));                  // it comes in jets, each with a lean and a force of its own
        size = clot(r.x);
        if(fract(own * 57.0) < lakes(hurt)){                         // over the open lake: three of four go with the next kick, out of one of its domes; the others, and what waited in vain, are the low ragged curtain along the lake, as high as the song is loud
            vec4 with = texelFetch(u_sim1, slot(birth), 0);
            vec3 pool = poolOf(hurt), q = hash33(vec3(id, 25.0, one));
            bool curtain = q.z > 0.76;
            float heavy = fract(with.w) / 0.98, who = floor(with.w), from = -0.01, high, lean, shows_ = 1.0, few = pow(pool.z, 1.3), a = TAU * q.y, e = sqrt(q.x);
            vec2 at;
            if(!curtain && with.z > 0.0){
                int j = g.x < 0.34 ? mainOf(who) : int(3.999 * fract(g.x * 13.0));
                vec4 s = spout(who, j, pool, heavy);
                // it is torn into rags: what belongs to one leaves its place together, nearly as fast, and is drawn out on the way. One in four is a spark by itself
                vec3 c = floor(vec3(34.0 * q.x, 0.0, 0.0)), rag = hash33(vec3(who + 0.13 * float(j), 26.0, c.x)), more = hash33(vec3(who + 0.13 * float(j), 27.0, c.x));
                bool alone = fract(q.y * 31.0) < 0.26;
                if(!alone){ e = sqrt(rag.x); a = TAU * rag.y + 0.35 * (q.y - 0.5); }
                t = u_time - with.z - lagOf(who, j) - BURSTS - 0.06 * (alone ? g.y * g.y : more.x);
                if(t < 0.0 || g.z > few * (alone ? 1.0 : 0.85) * (0.15 + 0.60 * heavy + 0.55 * was.w)) return;          // (few: a small lake throws less than a wide one)
                at = s.xy + s.z * (0.80 * e * vec2(cos(a), sin(a)) + (alone ? 0.0 : 0.16) * (h.xz - 0.5));
                from = domeOf(pool, heavy, s.w) * (0.85 - 0.60 * e * e);
                high = (0.04 + 0.34 * heavy * (0.4 + loud) + was.w * (0.30 + 2.30 * heavy * heavy) * sqrt(pool.z) * (kind < 0.5 ? 1.15 : kind < 1.5 ? 0.90 : 1.10)) * s.w * (1.0 - 0.45 * e * e);
                if(alone) high *= tall; else high *= min(sq((0.34 + 0.66 * rag.z) * (0.86 + 0.28 * g.y)), 0.10 + 1.4 * tall);
                lean = 0.06 + 0.62 * e + (alone ? 0.20 : 0.05) * h.y; a += (alone ? 0.9 : 0.12) * (h.z - 0.5); gas = 0.15;
                hot = alone ? 0.86 : 0.74 + 0.22 * more.y; lasts = (0.95 + 420.0 * size) * (1.0 + 0.45 * was.w); power = (alone ? 1.35 : 2.40 * (0.35 + 1.3 * more.z * more.z)) * (0.6 + 0.4 * heavy);          // (rather cooler and many than white and faint: a faint white spark is grey) size *= alone ? 1.0 : 1.55; shows_ = 0.62; fresh = more.x < 0.12 ? -1.0 : 0.0;
            } else {
                t -= curtain ? 0.0 : WAITS + 0.07;                   // (whether a kick would come was not known before)
                loud = max(was.x, 0.7 * loud);
                if(t < 0.0 || g.z > few * (0.04 + 0.80 * loud * loud + 0.25 * was.w * loud)) return;
                at = pool.xy + pool.z * vec2(1.35 * (way.x - 0.5) + 0.30 * (q.x - 0.5), -0.24 + 0.42 * (way.y - 0.5) + 0.12 * (g.y - 0.5));
                high = (0.02 + 0.34 * loud * loud + 0.30 * was.w * loud * loud) * (0.25 + 1.10 * way.z * way.z) * sqrt(pool.z) * tall;
                lean = 0.05 + 0.35 * q.x; gas = 0.05;
                hot = 0.82; lasts = 0.9 + 300.0 * size; power = 1.00; shows_ = 0.8; fresh = 0.0;
            }
            high /= sqrt(sqrt(1.0 + sq(sq(high / 2.6))));
            ORIGIN = vec3(at.x, stands(at, hurt) + from, -at.y / OVAL.y);
            LATE = max(t + shows_ * drawn, 0.0) - t; t += LATE;          // (rags are seen as rags, not as lines)
            v = throwing(high, lean, a); hop = vec4(0.06 + 0.16 * h.y, 0.0, 0.0, 0.9 * h.y * h.y);
            hot *= exp(-t / lasts); lasts = 0.9 + 260.0 * size; foot = 0.16;          // (they cool on their way: what is still up there from the last beat glows, and does not hide this one)
        } else {
        LATE = max(t + 1.4 * drawn, 0.0) - t; t += LATE;
        if(g.z > 0.20 + 1.10 * loud + 0.62 * was.w * (0.30 + 0.70 * way.z)) return;
        // the basses are the pressure below: how high all of it goes. Then the drop's own kind
        float high = (0.050 + 0.62 * loud * (0.5 + way.z)) * (0.65 + 0.85 * was.x) + was.w * (0.45 + 1.25 * way.z * way.z) * (kind < 0.5 ? 1.30 : kind < 1.5 ? 0.80 : 1.15);
        high *= tall / sqrt(sqrt(1.0 + sq(sq(high / 3.0))));         // (none higher than three units: it would leave the picture)
        float a = TAU * mix(way.x, g.x, 0.30 + 0.65 * step(0.72, r.y)), lean = (0.050 * way.y + (0.080 + 0.030 * was.w) * sqrt(-2.0 * log(max(g.y, 2e-3)))) * mix(1.0, kind < 0.5 ? 0.75 : kind < 1.5 ? 2.1 : 1.55, sat(was.w));
        v = throwing(high, lean, a); gas = 0.05; hop = vec4(0.06 + 0.16 * h.y, 0.0, 0.0, 0.9 * h.y * h.y);
        hot = 0.98 * exp(-t / (0.85 * cools(size))); lasts = 0.9 + 260.0 * size; power = 0.72 / (1.0 + (kind < 0.5 ? 1.5 : 0.7) * was.w);          // (one hides the other where they are many)
        foot = 0.08 + 0.18 * FOUNT;
        }
    } else if(id < FOUNTAIN + BEATS){                                // a kick: a bubble of gas bursts in the crater and flings a crown of lava out over the rim, in fingers, against the sky. They turn over and come down on the slopes in arcs
        int n = (id - FOUNTAIN) / CROWN, k = (id - FOUNTAIN) % CROWN;
        vec4 hit = texelFetch(u_sim, ivec2(KICK_AT + n, 39), 0), about = texelFetch(u_sim1, ivec2(KICK_AT + n, 39), 0);
        float who = hit.x, heavy = hit.z, all_ = flies(heavy), lake = lakes(about.x);
        t = u_time - hit.y;
        if(t < 0.0 || t > all_ || hit.w <= 0.0) return;
        ends = smoothstep(all_, all_ - 1.0, t);
        if(n == int(texelFetch(u_sim, ivec2(LIST, 39), 0).y)) ends *= smoothstep(0.30, 0.04, u_time - texelFetch(u_sim1, ivec2(LIST, 39), 0).z);          // (so many kicks that the next one takes its cell: its last sparks go out first)
        vec3 h = hash33(vec3(k, 31.0, who)), g = hash33(vec3(k, 32.0, who)), way = hash33(vec3(k % 29, 33.0, who)), all = hash33(vec3(who, 34.0, 7.0));
        if(h.y > hit.w) return;
        ORIGIN = mouth(about.x);
        int side = (k < 26 * 14 ? k / 14 : k % 29) % 9;                // (over the open lake it is the skin of the domes that flies apart: four of nine fingers from the largest, the others from those beside it, each from its own side)
        vec4 dome = spout(who, side < 4 ? mainOf(who) : side % 4, poolOf(about.x), heavy);
        float high = mix(0.34 + 1.40 * heavy, 0.04 + (1.69 * heavy * sqrt(heavy)) * (0.25 + 0.75 * dome.w), lake);          // (a heavy one goes farther, and wider)
        gas = 0.15;                                                  // (the bubble throws it open; from there on every piece is on its own)
        bool large_ = k < 26 * 14;
        float from = TAU * (large_ ? hash33(vec3(k / 14, 36.0, who)).x : mix(way.x, g.x, 0.07));
        vec2 at = dome.xy + 0.72 * dome.z * vec2(cos(from), -sin(from));
        ORIGIN = mix(ORIGIN, vec3(at.x, stands(at, about.x) + 0.55 * domeOf(poolOf(about.x), heavy, dome.w), -at.y / OVAL.y), lake);
        if(large_){                                                  // a few large pieces among the sparks, each with a short trail that cools behind it; and where it falls the ground round it is lit for a moment
            int m = k / 14, i = k % 14;
            h = hash33(vec3(m, 35.0, who)); g = hash33(vec3(m, 36.0, who)); j = hash33(vec3(k, 37.0, who));
            if(h.z > mix(0.25, 0.04, lake) + (0.95 - 0.45 * lake) * heavy) return;          // (over the open lake the large ones are clots)
            x = float(min(i, 12)) / 12.0; own = h.x;
            t -= i < 13 ? 0.26 * x : 0.0;
            if(t < 0.0) return;
            LATE = max(t + 0.6 * drawn, 0.0) - t; t += LATE;
            float lean = 0.12 + (0.55 + 0.75 * heavy) * h.y, a = TAU * g.x;
            v = normalize(vec3(cos(a) * lean + 0.35 * (all.x - 0.5), 1.0, sin(a) * lean + 0.25 * (all.y - 0.5))) * upTo(high) * (0.65 + 0.40 * g.y);
            if(i < 13){
                size = i == 0 ? 0.0105 + 0.0050 * g.y : 0.0046 * (1.0 - 0.6 * x);
                hop = vec4(0.08 + 0.25 * j.x, 0.16 * j.y * vec2(cos(TAU * j.z), sin(TAU * j.z)), i == 0 ? 0.5 * g.z : 0.3 * j.x);
                hot = 1.12 * (1.0 - 0.26 * lake * (1.0 - heavy)) * exp(-t / 5.5) * exp(-1.9 * x); lasts = i == 0 ? 2.2 : 1.2; power = i == 0 ? 1.0 : 1.1 * (1.0 - x);
            } else { way_ = 4; size = 0.034 + 0.02 * g.y; }
        } else {
            if(h.z > 0.20 + 0.85 * heavy) return;
            t -= 0.05 * g.z * g.z;
            if(t < 0.0) return;
            LATE = max(t + mix(2.0, 1.1, lake) * drawn, 0.0) - t; t += LATE;                           // (the small ones are drawn as a camera has them that stays open for a quarter of a second: lines that bend over)
            size = clot(0.96 * h.y);
            float lean = 0.10 + (0.70 + 0.85 * heavy) * mix(way.y, g.y, 0.22), a = TAU * mix(way.x, g.x, 0.07);
            v = normalize(vec3(cos(a) * lean + 0.35 * (all.x - 0.5), 1.0, sin(a) * lean + 0.25 * (all.y - 0.5))) * upTo(high) * (0.55 + 0.55 * way.z) * (0.26 + 0.74 * pow(h.x, 0.40));
            hop = vec4(0.06 + 0.14 * g.z, 0.0, 0.0, 0.7 * h.x * h.x);
            hot = mix(1.06, 0.88, lake) * exp(-t / (1.6 + 560.0 * size)); lasts = 0.8 + 260.0 * size;
            power = mix(mix(3.6, 2.4, sat(about.y)), 2.70 * poolOf(about.x).z, lake);                     // (in a drop there is fire enough)
            foot = mix(0.20, 0.28, sat(about.y));
        }
    } else if(id < FOUNTAIN + BEATS + BLAST){                        // a drop's blast: the last one's, and what the one before still has in the air
        int k = (id - FOUNTAIN - BEATS) % BLASTED, set_ = DROP_AT + (id - FOUNTAIN - BEATS) / BLASTED;
        vec4 it = texelFetch(u_sim, ivec2(set_, 39), 0), broke = texelFetch(u_sim1, ivec2(set_, 39), 0);
        float number = it.x, kind = it.z;
        t = u_time - it.y;
        if(t < 0.0 || t > 14.0) return;
        ends = smoothstep(14.0, 12.5, t);
        vec3 h = hash33(vec3(k, 51.0, number)), g = hash33(vec3(k, 52.0, number)), way = hash33(vec3(k % 71, 54.0, number));
        gas = 0.11;
        if(it.w > 0.5 && k % 5 < 3){                                 // at a main drop most of it comes out of the cracks, each from when it opens: a thin sheet of fire out of the first one, then out of the others as they gape
            int b0 = int(floor(broke.x + 1e-3)), br = b0 + int(float(max(lastOf(broke.y) - b0 + 1, 1)) * g.x), j_ = int(float(FAULTS) * h.z);
            vec4 f = told(AT_FAULT, br * FAULTS + j_);
            float strong = mod(f.w, 10.0);
            if(strong <= broke.x || strong > broke.y) return;
            bool first = f.w > 10.0;
            vec3 o = hash33(vec3(k, 55.0, number)), way = hash33(vec3(j_ / 5, 56.0 + float(br), number));
            vec4 f2 = told(AT_FAULT, br * FAULTS + min(j_ + 1, FAULTS - 1));
            if(abs(f2.w - f.w) < 1e-3 && length(f2.xy - f.xy) < 0.15) f.xy = mix(f.xy, f2.xy, o.x);          // (anywhere along it, not at so many places)
            t -= f.z + 0.10 * float(br) - broke.z + (first ? 1.10 : 1.30) * o.z * o.z;
            if(t < 0.0) return;
            float falls = smoothstep(0.9, 2.2, t), stays = hash21(vec2(k, 57.0)), drips = step(0.8, hash21(vec2(k, 58.0)));
            LATE = max(t + mix(1.0, drips > 0.5 ? 0.15 : 0.25 + 1.5 * stays * stays, falls) * drawn, 0.0) - t; t += LATE;
            vec3 at = vec3(f.x, 0.0, -f.y / OVAL.y), from = vec3(PRESSED[br].x, floors(PRESSED[br])[br] - 0.45, -PRESSED[br].y / OVAL.y);
            float low = floors(f.xy)[br];
            at.y = mix(low, max(whole(at.xz) + dome(f.xy, lastOf(broke.y)), low), 0.35 + 0.60 * o.y);
            size = 0.92 * clot(h.y);
            v = normalize(normalize(at - from) + (first ? 0.30 : 0.75) * (way.zyx - 0.5) + 0.22 * (o - 0.5)) * upTo(first ? 0.50 + 1.40 * way.x * way.x : 0.12 + 0.95 * way.x * way.x) * (0.15 + 0.85 * sqrt(h.x));
            ORIGIN = at;
            hop = vec4(0.06 + 0.20 * g.z, 0.0, 0.0, g.z * g.z); way_ = 5;
            hot = 1.04 * exp(-t / (2.6 + 480.0 * size)); lasts = 0.8 + 260.0 * size; power = first ? 1.8 : 1.35;
            power *= mix(1.0, 1.7 * sq(smoothstep(0.35, 1.0, stays)), falls);          // (most of it has gone out before it is down again)
            if(drips > 0.5){ size *= mix(1.0, 1.35, falls); v.xz += 0.05 * (o.xz - 0.5); }
        } else {
            t -= (it.w > 0.5 ? 0.10 : 0.0) + 0.22 * g.z * g.z;       // (and out of the crater after them)
            if(t < 0.0) return;
            LATE = max(t + drawn, 0.0) - t; t += LATE;
            ORIGIN = mouth(broke.w);
            size = clot(mix(h.y, 1.0, 0.25 * h.y));
            float high = (0.12 + 2.3 * way.z * way.z) * (kind < 0.5 ? 1.25 : kind < 1.5 ? 0.85 : 1.30), lean = (0.05 + 0.75 * mix(way.y * way.y, g.y * g.y, 0.25)) * (kind < 0.5 ? 0.75 : kind < 1.5 ? 1.7 : 1.4), a = TAU * mix(way.x, g.x, 0.06);
            v = throwing(high, lean, a) * (0.25 + 0.75 * sqrt(h.x)); hop = vec4(0.08 + 0.20 * g.x, 0.0, 0.0, 1.1 * h.z * h.z);
            hot = 1.04 * exp(-t / cools(size)); lasts = 1.2 + 320.0 * size; power = it.w > 0.5 ? 0.90 : 1.0;
            foot = 0.26;
        }
    } else if(id < FOUNTAIN + BEATS + BLAST + BOMBS){                // bombs: large glowing pieces, in high arcs, each with a train of sparks behind it, that rain on the slopes as long as a drop lasts. Where one strikes it bursts, and its pieces hop on down
        int m = id - FOUNTAIN - BEATS - BLAST, k = m / BOMB, i = m % BOMB;
        vec3 h, g;
        float high, shed;
        x = float(min(i, BOMB - 2)) / float(BOMB - 2);
        if(k < 2 * BURST_){                                          // those that the blast itself throws, the last one's and the one's before
            vec4 it = texelFetch(u_sim, ivec2(DROP_AT + k / BURST_, 39), 0);
            h = hash33(vec3(k % BURST_, 41.0, it.x)); g = hash33(vec3(k % BURST_, 42.0, it.x)); j = hash33(vec3(m, 43.0, it.x));
            t = u_time - it.y - 0.05 - 0.9 * h.z * h.z;
            if(t < 0.0 || t > 15.0 || g.y > 0.55) return;             // (the others are clots)
            ends = smoothstep(15.0, 14.0, t);
            ORIGIN = mouth(texelFetch(u_sim1, ivec2(DROP_AT + k / BURST_, 39), 0).w);
            high = 0.35 + 2.3 * g.z * g.z;
        } else {                                                     // and those that come after them, one by one
            vec3 r = hash33(vec3(k, 44.0, 7.0));
            float span = 12.5 + 2.5 * r.z, one = floor(u_time / span + r.x), birth = (one - r.x) * span;
            if(birth < 0.05) return;
            t = u_time - birth;
            ends = smoothstep(span, span - 1.0, t);
            float was = texelFetch(u_sim, slot(birth), 0).w;
            was -= 2.0 * floor(0.5 * was);
            h = hash33(vec3(k, 45.0, one)); g = hash33(vec3(k, 46.0, one)); j = hash33(vec3(m, 47.0, one));
            if(r.y > 0.90 * was - 0.05) return;
            ORIGIN = mouth(hurtAt(t));
            high = 0.18 + 1.8 * g.z * g.z * g.z;
        }
        shed = i < BOMB - 1 ? 0.62 * x * x : 0.0; own = h.x;
        t -= shed;
        if(t < 0.0) return;
        LATE = max(t + 0.6 * drawn, 0.0) - t; t += LATE;
        v = throwing(high, 0.10 + 0.55 * h.y, -0.5 * PI + 0.84 * TAU * (h.x - 0.5)); gas = 0.08;          // (hardly any goes down behind the mountain, where nobody sees it)
        if(i < BOMB - 1){
            size = i == 0 ? 0.0078 + 0.0042 * g.x : 0.0030 * (1.0 - 0.45 * x);
            hop = vec4(0.05 + 0.34 * j.x * j.x, 0.34 * j.y * j.y * vec2(cos(TAU * j.z), sin(TAU * j.z)), i == 0 ? 0.9 * g.y : 0.5 * j.x);
            hot = 1.12 * exp(-t / 14.0) * exp(-1.5 * shed); lasts = i == 0 ? 2.6 + 2.0 * g.x : 0.5 + 1.6 * j.x * j.x; power = i == 0 ? 1.25 : 1.0 - 0.8 * x; fresh = i == 0 ? 0.92 : 0.95 - 0.35 * x;
        } else { way_ = 4; size = 0.030 + 0.02 * g.y; }
    } else {                                                         // embers: what is so light that the hot air takes it up with the ash. They flicker, cool and are gone
        int k = id - FOUNTAIN - BEATS - BLAST - BOMBS;
        vec3 h = hash33(vec3(k, 81, 7)), r = hash33(vec3(k, 82, 7));
        float span = 7.0 + 6.0 * h.z, one = floor(u_time / span + h.x), birth = (one - h.x) * span;
        t = u_time - birth;
        if(birth < 0.05) return;
        float hurt = hurtAt(t);
        ORIGIN = mouth(hurt);
        if(lakes(hurt) > 0.0){                                       // (from all over the open lake)
            vec3 pool = poolOf(hurt);
            vec2 at = pool.xy + pool.z * 0.85 * sqrt(r.x) * vec2(cos(TAU * r.y), sin(TAU * r.y));
            ORIGIN = mix(ORIGIN, vec3(at.x, stands(at, hurt), -at.y / OVAL.y), lakes(hurt));
        }
        ends = smoothstep(span, 0.6 * span, t);
        t = max(t + 1.6 * drawn, 0.0);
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
        P += (ORIGIN - vec3(0.0, TOP - 0.16, 0.0)) * exp(-t / 2.5);
        core = smoothstep(0.05, 0.35, length(P - ORIGIN));
    }
    if(way_ != 2 && way_ != 6 && !thrown(v, gas, t, hop, way_ == 3, P, rests)) return;
    if(way_ == 4){
        if(rests <= 0.0) return;
        hot = 0.66 * exp(-rests / 2.0); power = 0.42 * smoothstep(0.0, 0.05, rests) * exp(-rests / 0.6); rests = 0.0;
    }
    if(foot > 0.0) core = 0.14 + 0.86 * smoothstep(0.0, foot, length(P - ORIGIN));          // (in the thick of it one hides the other; but it is seen down to its foot)
    if(way_ != 3 && P.y < 0.02) return;
    // it goes into the ash and is lost in it little by little: one shines out from deeper than another. (By its skin alone the spray would end along an edge, like a thing cut off)
    float deep_ = way_ == 0 || way_ == 5 ? 1.0 * own * smoothstep(0.30, 0.90, P.y - cone(length(P.xz * OVAL))) * smoothstep(0.15, 0.60, load(max(P.y - TOP, 0.0))) * (IS > 0.0 ? smoothstep(0.8, 2.5, SINCE) : 1.0) : 0.0;          // (not while whole slabs fly: those hide what is behind them)
    if(rests > 0.0){                                                 // where it strikes it breaks open, and is bright once more: every large one, and some of the small, so that the cone is dotted with them
        if(fresh < 0.0){ fresh = 0.80 * max(smoothstep(0.0035, 0.0080, size), own < 0.14 ? 0.90 : 0.0); power = 0.95; }
        hot = max(hot, fresh) * exp(-rests / (2.4 * lasts));
    }
    hot = clamp(hot, 0.0, 1.12);
    P += vec3(AT.x, 0.0, AT.z);
    vec3 d = P - EYEAT;
    if(d.z < 0.5) return;
    if(way_ != 3 && way_ != 6) light = molten(hot) * (2.6 * hot * hot * hot * hot + 0.015 * smoothstep(0.12, 0.40, hot)) * core * power * ends * SINKS * (0.72 + 0.28 * NOW);
    if(way_ == 3 && u_drops.x > 0.5) light *= veiled(d);
    wf_depth = length(d) - (way_ == 3 ? 0.10 : way_ == 4 ? 0.22 : 0.03) - deep_;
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
    for(int k = 0; k < 8; k++){ Bolt l = bolt(k); float on = (l.kind > 1.5 ? 0.65 : 0.40) * min(l.on, 1.4); if(on > s.z) s = vec3(mix(l.a, l.b, l.kind > 1.5 ? 0.65 : 0.35).xy, on); }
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
    vec3 under = molten(0.64) * (0.15 * mix(CALM, HEAT * FAR_, 0.30) * exp(-fire / 0.26) + 0.034 * CALM * exp(-fire / 0.75)) + moonlight() * (0.055 * exp(-over / 0.20) + 0.014 * exp(-over / 0.80)) + blue * 0.009;
    under += spark_() * flash.z * 0.13 * exp(-length(at - seen(VENT() + vec3(flash.xy, 0.0))) / 0.30);
    c = mix(c, c * 0.40 + under, 0.80 * cloud * (1.0 - 0.75 * body));
    // the drop's blast runs out through the air at the speed of sound, and thin cloud whitens for a moment where it goes
    float gone = dropAge(), wave = gone > 0.0 && gone < 7.0 ? fire * 12.3 / FOC - 0.62 * gone - 0.30 * (1.0 - exp(-gone / 0.4)) : 9.0;
    c += (moonlight() * 0.5 + molten(0.60) * 0.5) * (0.75 * bell(wave / 0.085) + 0.40 * exp(-max(-wave, 0.0) / 0.40) * step(wave, 0.0)) * exp(-gone / 1.2) * (0.006 + 0.190 * cloud) * smoothstep(-0.02, 0.10, at.y - seen(VENT()).y + 0.25);
    // the air over the fire glows
    c += molten(0.60) * (0.055 * mix(CALM, HEAT * FAR_, 0.45) * exp(-fire / 0.20) + 0.010 * CALM * exp(-fire / 0.70)) + spark_() * flash.z * 0.024 * exp(-fire / 0.35);
    // land far off, range behind range
    float hx = at.x * 1.1 + 5.0 * u_seed, far1 = 0.030 + 0.150 * sq(fbm(vec2(hx * 1.5, 3.0))) * smoothstep(-0.2, 1.1, at.x), far2 = 0.010 + 0.075 * sq(fbm(vec2(hx * 2.9, 9.0))) * smoothstep(0.1, 1.2, at.x);
    c = mix(c, blue * 0.020 + milk * 0.30 * exp(-abs(v.x) / 0.5), 0.75 * smoothstep(far1 + 0.003 + soft, far1 - 0.003 - soft, at.y));
    return mix(c, blue * 0.011 + milk * 0.10 * exp(-abs(v.x) / 0.4), 0.88 * smoothstep(far2 + 0.002 + soft, far2 - 0.002 - soft, at.y));
}

// ------------------------------------------------------------------------------------------------ the ash, and the lava that burns in it
const mat3 TILT = mat3(0.00, 0.80, 0.60, -0.80, 0.36, -0.48, -0.60, -0.48, 0.64);
// A pixel's own place in 0..1, another one each frame. By it the four looks at a pixel are spread a quarter apart (+ within() / (0.5 * u_dt)). Not by ign(): that moves with the jitter, so each look would stand on
// another pattern and what is shared out evenly among them would not be even; and any pattern shows as a hatch on bright smoke, where this is only grain.
float even(){ return hash31(vec3(gl_FragCoord.xy, mod(round(u_time / u_dt), 977.0))); }
const float REACH = 0.62;                                            // nothing of a billow is farther out than that past its rim (in its radius)
const int MANY = 40;
float ROUGH = 1.0;                                                   // how much longer the walk's steps are than they need be: in the mirror of the sea
float ASHAT;                                                         // how far off the ash is that hides what is behind it
int HELD, HELDBY[MANY]; vec4 SPAN[MANY];                             // the billows that a ray goes through: which, from where to where, how old, how many heads there are on it
float FOOT_;                                                         // units to a pixel, a unit away
// What ash() found where it looked last. How far it is to the next billow on the way; how long a step may be there, no billow's edge being stepped over; of the billow that there is the most of at that place: how far inside it one is (0 at its
// surface, with all its heads), how large it is, how old (0 young, 1 old), how much of its ash it still has, over how much of its radius its edge goes, how many heads there are on it; the place in it, seen from its middle and in its own space,
// and how it is turned; how near the surface of the next one is, 1 where they meet
float NEXT_, STEP_, HERE, BROAD, AGED, FULL, RAMP, MANY_, MEETS;
vec3 AR, AU; mat3 TURN;
ivec2 billow(int who){ return ivec2(who & 511, 2); }
// It rolls outward as it climbs: its own space against ours.
mat3 rolled(vec4 b){
    float c = cos(b.y), n = sin(b.y), k = 1.0 - c, x = -sin(b.z), z = cos(b.z);
    return TILT * mat3(c + x * x * k, z * n, x * z * k, -z * n, c, x * n, x * z * k, -x * n, c + z * z * k);
}
// Its heads: large ones, smaller ones on those, and so on, four sizes in one look at the cube. They are round, with narrow creases between them; none is a hole. The older it is, the less there is of the small ones.
float heads(vec4 m, float aged){ return mix(0.74, 0.60, aged) * (max(m.g, 0.24) - 0.56) + mix(0.34, 0.24, aged) * (max(m.b, 0.20) - 0.52) + 0.36 * (m.a - 0.5); }
// The billows along a ray, from the youngest to the oldest, over those that are not needed any more. t and end draw in to where they are.
void gather(vec3 o, vec3 rd, inout float t, inout float end){
    float first = 1e4, last = -1e4, n = floor(CLOCK / BORN);
    HELD = 0;
    for(int j = 0; j < 96 + NIL; j++){
        float age = CLOCK - n * BORN;
        if(age > 54.0 || n < 0.0) break;                             // (what is older has none left)
        vec4 a = texelFetch(u_sim, billow(int(n)), 0);
        if(a.w > 0.03){
            vec3 to = a.xyz - o;
            float by = dot(to, rd), off = dot(to, to) - by * by, r = a.w * (1.0 + REACH);
            if(off < r * r && HELD < MANY){
                float h = sqrt(r * r - off);
                int rank = 0, m = int(n);
                while(rank < 4 && (m & 1) == 0){ m >>= 1; rank++; }
                vec4 k = vec4(max(by - h, t), min(by + h, end), age, 0.25 + 0.050 * float(rank));          // (those that will grow large have more heads from the first)
                if(k.y > k.x){ HELDBY[HELD] = int(n) & 511; SPAN[HELD] = k; HELD++; first = min(first, k.x); last = max(last, k.y); }
            }
        }
        float s = exp2(floor(max(merges(min(a.y, ROOF), age) - 0.95, 0.0)));
        n = (ceil(n / s) - 1.0) * s;
    }
    t = first; end = last;
}
// How thick the ash is at q, t along the ray: how much of the light is lost in a unit of way. Each billow is a ball no more than the mountain is a cone: its heads stand out by a third of its radius. Within it is thick from
// close under its surface, so that the heads are seen and not a blur; its edge frays into wisps, and with the years (seconds) it takes in air, grows soft and thin.
float ash(vec3 q, float t, float torn){
    float clear_ = 1.0, sum = 0.0, all = 0.0, best = -1.0, first = -9.0, second = -9.0;
    vec4 B = vec4(0.0);
    NEXT_ = STEP_ = 9.0; HERE = -9.0; BROAD = 1.0; AGED = FULL = MEETS = 0.0; RAMP = 1.0; MANY_ = 0.25;
    for(int k = 0; k < HELD; k++){
        vec4 z = SPAN[k];
        if(t < z.x) NEXT_ = min(NEXT_, z.x - t);
        if(t < z.x || t > z.y) continue;
        int i = HELDBY[k];
        vec4 a = texelFetch(u_sim, billow(i), 0), b = texelFetch(u_sim1, billow(i), 0);
        float has = pow(b.w, 0.80) * 1.012 - 0.012;
        if(has <= 0.0) continue;
        vec3 r = (q - a.xyz) / a.w;
        float aged = smoothstep(4.0, 34.0, z.z), soft = smoothstep(3.0, 21.0, z.z), x = 1.0 - length(r);
        mat3 turn = rolled(b);
        vec3 u = turn * r + vec3(0.045, 0.0, 0.030) * z.z + fract(float(i) * vec3(0.3719, 0.6180, 0.2371)) * 19.0;
        float fine_ = 128.0 / a.w * FOOT_ * t;                       // (nothing finer than a pixel: it would be grain)
        vec4 m = textureLod(u_billow, u * z.w, max(1.4 * aged, log2(fine_ * z.w)));
        // (as it takes in air it does not fade as a whole: its creases open, it is torn, and what is left of it are threads)
        float f = x + heads(m, aged) + torn * smoothstep(5.0, 24.0, z.z) - (1.0 - has) * (0.15 + 2.6 * max(0.62 - 0.35 * m.a - 0.40 * m.g - 0.25 * m.b, 0.0)), ramp = mix(0.24, 1.05, soft) * pow(min(0.40 / a.w, 1.0), 0.40), thick = 14.0 / (0.04 + pow(a.w, 0.85));
        // near its surface: finer heads on those where it has grown large, and wisps that hang about it
        float c = sat(f / ramp);
        if(f > -0.42 && f < ramp + 0.2 && ROUGH < 1.5){
            float f2 = 3.3 * z.w;
            vec4 e = textureLod(u_billow, u * f2 + 0.22 * soft * (m.gab - 0.5) + 0.31, max(log2(fine_ * f2), 1.6 * soft));
            f += (0.13 * (e.g - 0.52) + 0.07 * (e.b - 0.5)) * mix(1.0, 0.70, aged);
            float wisp = sat((f + 0.42) / 0.42);
            float thread = 0.6 * e.a + 0.4 * e.r;
            c = sat(f / ramp) * mix(1.0, 0.12 + 1.20 * smoothstep(0.34, 0.64, thread), soft) + mix(0.13, 0.34, soft) * wisp * wisp * (0.35 + 0.65 * smoothstep(0.36, 0.70, thread));
        }
        c = pow(has, 0.75) * c * c * (3.0 - 2.0 * min(c, 1.0));
        c = min(c, 1.0); clear_ *= 1.0 - c; sum += c * thick; all += c;
        STEP_ = min(STEP_, a.w * max(mix(0.36, 0.27, soft) * ramp, -0.5 * f));
        float deep = mix(-1.0, f, smoothstep(0.10, 0.45, has)) * a.w, w = c * thick + 1e-4 * exp(2.0 * f);
        if(deep > first){ second = first; first = deep; } else second = max(second, deep);
        if(w > best){ best = w; HERE = f; BROAD = a.w; AGED = aged; FULL = has; RAMP = ramp; MANY_ = z.w; AR = r; AU = u; B = b; }
    }
    if(best > 0.0) TURN = rolled(B);
    MEETS = smoothstep(-0.30, 0.04, second / BROAD);
    return all > 0.0 ? sum / all * (1.0 - clear_) : 0.0;
}
// What is left of a light that comes along l, where ash() looked last: it has come through the billow there, which is looked at in three places on its way. Ash throws light on and on: in a crease it is dim, not black.
float soaks(vec3 l){
    vec3 v = TURN * l;
    float sum = 0.0, was = 0.0;
    for(int k = 0; k < 3; k++){
        float s = (k == 0 ? 0.075 : k == 1 ? 0.22 : 0.60) * mix(0.25 / MANY_, 1.0, 0.5 * float(k)), f = 1.0 - length(AR + l * s) + heads(textureLod(u_billow, (AU + v * s) * MANY_, 1.4 * AGED + 0.6 * float(k)), AGED);
        sum += (s - was) * sat(f / RAMP + 0.10); was = s;
    }
    sum *= 9.0 * FULL;
    float through = mix(0.20, 0.48, AGED);
    return ((1.0 - through) * exp(-sum) + through * exp(-0.22 * sum)) * (1.0 - 0.60 * MEETS) * mix(1.0, 0.62, AGED);
}
// The lava that is thrown too thick to be single clots. How much of it is at q, and how hot.
// Out of a hole (one) it wells up as a fountain, tears into rags and falls apart as it goes. Out of the open lake it comes in bursts, one from each dome of a kick: all of a burst left at once, each part of it
// at its own speed, and flies by its weight from then on. So a place in it is told by the speed that has carried it there, its rags are drawn in that measure, and it opens out, tears and thins as it flies: by
// the next beat the lake is seen through what is left.
float lava(vec3 q, out float hot){
    float lake = lakes(HURT), much = 0.0;
    vec3 q0 = q - ORG + vec3(0.0, TOP - 0.16, 0.0);                  // (from its mouth)
    float y = q0.y + 0.16, H = (0.05 + 0.56 * FOUNT) * (0.75 + 0.50 * LOWS) * (1.0 - lake);
    hot = 0.0;
    if(lake < 1.0 && y > 0.0 && y < H * 1.2){
        float r = length(q0.xz), k = y / H, wide = 0.045 + 0.26 * FOUNT * k * (1.35 - 0.60 * k);
        if(r < 1.6 * wide){
            float t = 0.17 * u_time, s = 0.22 + 0.9 * wide;
            vec4 a = textureLod(u_billow, vec3(q0.x / s, 1.3 * y - 1.3 * t, q0.z / s) * 0.80, 0.0), b = textureLod(u_billow, vec3(q0.x / s, 1.7 * y - 1.9 * t, q0.z / s) * 2.6 + 0.3, 0.0), c = textureLod(u_billow, vec3(q0.x / s, 1.9 * y - 2.3 * t, q0.z / s) * 7.0 + 0.7, 0.0);
            float d = a.g * 0.62 + b.g * 0.50 + 0.34 * c.g - 0.60 - 0.50 * sq(r / wide) - 0.62 * smoothstep(0.10, 0.95, k);
            hot = 0.85 - 0.44 * k - 0.34 * sq(r / wide) + 0.45 * (b.g - 0.5) + 0.25 * (c.g - 0.5);
            much = sat(4.5 * d);
        }
    }
    if(lake <= 0.0) return much;
    float sum = much * hot, all = much;
    vec2 v = vec2(q.x, -OVAL.y * q.z);
    for(int n = 0; n < DOMES + NIL; n++){
        vec4 f = FLING_[n];
        if(f.x <= 0.0 || f.x > 1.25) continue;
        vec2 e = v - DOME_[n].xy;
        float wide = 0.80 * DOME_[n].z + 0.40 * f.z * f.y, s2 = dot(e, e) / sq(wide);
        if(s2 > 1.2) continue;
        float up = q.y + TOP - FROM_[n], rise = (up + 0.5 * WEIGHT * f.x * f.x) / f.y, k = rise / f.z;          // (the speed that brings a part of it here by now, against the fastest)
        if(k < 0.0 || k > 1.25) continue;
        vec3 u = vec3(e / wide * 0.62, 0.62 * k) * (0.45 + 0.55 * f.z) + fract(f.w * vec3(0.317, 0.713, 0.529));          // (drawn out the way it flies)
        vec4 a = textureLod(u_billow, u * 0.62, 0.0), b = textureLod(u_billow, u * 1.55 + 0.3, 0.0);
        float old = f.x / 0.85, d = a.g * 0.80 + b.g * 0.50 - 0.47 - 0.30 * s2 - 0.42 * smoothstep(0.35, 1.15, k + 0.4 * s2) - 0.46 * smoothstep(0.10, 0.95, old), m = sat(4.0 * d) * lake;
        if(m <= 0.0) continue;
        sum += m * ((0.36 + 1.00 * m) * exp(-0.85 * f.x) - 0.10 * k + 0.50 * (b.g - 0.50)); all += m;          // (thin edges are cooler than what is thick)
    }
    if(all <= 0.0) return 0.0;
    hot = max(sum / all, 0.12);
    return min(all, 1.0);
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
// A stone may stand in this way: stone is how far off (-1: none), whole: it covers all of the pixel, its: its colour, which comes out as it is seen through what lies before it, and seen: how much of it that is.
// Ash is as good as solid after a few hundredths of a unit; a stone dims into it over the tenth or two in which the eye sees something fly into a cloud, not at a line.
vec3 smoke(vec3 o, vec3 rd, float far_, vec3 col, float px, float stone, bool whole, inout vec3 its, inout float seen){
    if(rd.z < 0.05) return col;
    o -= VENT();
    vec3 a = o - rd * o.z / rd.z;                                    // where it goes by the crater's own plane
    if(a.y < -3.8 || a.x > 6.5 || a.x < -14.0) return col;
    float t = max((-4.6 - o.z) / rd.z, 0.0), end = min((7.5 - o.z) / rd.z, far_);
    if(rd.y > 0.0){ t = max(t, (-0.72 - LOW - o.y) / rd.y); end = min(end, (ROOF + 2.6 - o.y) / rd.y); } else if(o.y < -0.72 - LOW) t = 1e3;          // (none of it is below the crater)
    if(end <= t) return col;
    // (each of the looks at a pixel begins its steps in the ash at another place, a quarter of a step apart: four of them together see as much as one with steps a quarter as long, and no edge of a step shows as a ring)
    float T = 1.0, S = 1.0, look = within() / (0.5 * u_dt), jit = fract(even() + look);
    vec3 sum = vec3(0.0), own_ = vec3(0.0), fire = grey(molten(0.80), 0.10), glow_ = grey(molten(0.62), 0.20), moon = grey(moonlight(), 0.25), air_ = grey(night(), 0.30), rim = normalize(vec3(0.80, 0.46, -0.38));
    float hot = HEAT * NOW, tall = 0.05 + 0.55 * FOUNT, hides = 0.05 + 0.22 * fract(jit + 0.41);          // (thin ash dims what flies behind it: one look at the pixel sees it, another does not)
    Bolt l[4];                                                       // those that shine now, four at the most
    int lit = 0;
    for(int k = 0; k < 8; k++){ Bolt b = bolt(k); if(b.on > 0.012 && lit < 4) l[lit++] = b; }
    float lake_ = lakes(HURT), one_ = 1.0 - lake_;                   // how wide and how high the fountain's body is at the most (lava()): over the open lake there are the bursts, each where it is
    vec2 body = vec2(1.6 * (0.045 + 0.20 * FOUNT) * step(0.001, one_), 1.2 * (0.05 + 0.56 * FOUNT) * (0.75 + 0.50 * LOWS) * one_ - 0.16) + (one_ > 0.0 ? 0.01 : -9.0), burst_ = lake_ > 0.0 ? burstsOn(o, rd) : vec2(1e9, -1e9);
    vec2 e0 = vec2(t, end);
    FOOT_ = px;
    gather(o, rd, t, end);
    {                                                                // (the fountain's body may stand before the ash, or alone)
        vec2 m = o.xz - ORG.xz; float A = dot(rd.xz, rd.xz), b = dot(m, rd.xz) / A, h = b * b - (dot(m, m) - body.x * body.x) / A;
        if(h > 0.0){ h = sqrt(h); float y = o.y - rd.y * b + LOW; if(y < body.y + 0.1 && y > -0.4){ t = min(t, max(-b - h, e0.x)); end = max(end, min(-b + h, e0.y)); } }
    }
    if(burst_.y > burst_.x){ t = min(t, max(burst_.x, e0.x)); end = max(end, min(burst_.y, e0.y)); }          // (and so may the bursts of the lake)
    vec4 air2 = textureLod(u_billow, (o + rd * (1.0 - o.z) / rd.z + vec3(0.035, -0.012, 0.0) * CLOCK) * 0.16, 1.0);
    float torn = 1.1 * (air2.a - 0.5) + 0.6 * (air2.r - 0.42), until = -1.0;          // what is old is torn by the air it hangs in: no long smooth edges
    float t0 = t, d0 = 0.0, v0 = 0.0;                                // the place looked at last, and how thick the ash and the lava were there
    vec3 light0 = vec3(0.0), burn0 = vec3(0.0);
    for(int i = 0; i < 130 && t0 < end; i++){
        if(whole && t0 >= stone && stone > 0.0) break;               // (nothing of what is behind it shows)
        t = min(t, end);
        vec3 q = o + rd * t, light = vec3(0.0), burn = vec3(0.0);
        float d = ash(q, t, torn), burns, v = 0.0, by = min(max(length(q.xz - ORG.xz) - body.x, q.y + LOW - body.y), t < burst_.x ? burst_.x - t : t < burst_.y ? -1.0 : 9.0), fine_ = ROUGH * clamp(STEP_, 0.010, 0.30);
        if(0.5 * (d0 + d) * (t - t0) > 0.55 && t - t0 > 1.5 * fine_ && t > until){ until = t; t = t0 + fine_ * (0.15 + 0.85 * jit); continue; }          // it has stepped right into a cloud: back, and slowly
        float dt = STEP_ < 8.0 ? (d > 1e-3 ? clamp(0.50 / d, 0.5 * fine_, fine_) * (d0 > 1e-3 ? 0.70 + 0.60 * fract(jit + 0.618 * float(i)) : 0.10 + 0.90 * jit) : fine_) : NEXT_ + 2e-3;          // (steps fitted to the ash would bring all four looks at a pixel to the same places, and those show as fine lines: so each keeps its own)
        if(t < until) dt = min(dt, fine_);
        if(t0 == t) dt *= 0.15 + 0.85 * jit;
        dt = min(dt, by > 0.0 ? 0.9 * by + 0.045 * mix(0.40, 1.60, jit) : 0.045);            // (nor over the fountain's body)
        if(by < 0.0){ v = lava(q, burns); burn = molten(burns) * (0.03 + 0.38 * burns * burns + 3.2 * lake_ * sq(smoothstep(0.55, 1.05, burns))); }
        float ds = t - t0, before = ds > 0.0 ? sat((stone - t0) / ds) : 0.0;          // the stretch since then, and how much of it lies before the stone
        if(v0 + v > 0.01 && ds > 0.0){                               // burning lava: it shines, and hides what is behind it
            float k = 1.0 - exp(-0.5 * (v0 + v) * 15.0 * ds), k1 = k * before;
            vec3 b = (v0 * burn0 + v * burn) / (v0 + v);
            sum += T * k * b; own_ += S * k1 * b;
            T *= 1.0 - 0.85 * k; S *= 1.0 - 0.85 * k1;
        }
        if(d > 1e-3 && (T > 0.14 || d0 <= 0.0 || before > 0.0)){     // (what is nearly hidden has the light of what is before it)
            // The fire under it, the moon beside it, what comes down from the sky, and lightning in it. The fire's own light goes no higher than the lower third: there the heads burn from below. Over that only the moon
            // tells one head from the next
            vec3 to = vec3(ORG.x, clamp(q.y - 0.25, -LOW, tall - LOW), ORG.z) - q, c = spine(q.y), from = normalize(vec3(mix(c.x, ORG.x, 0.5), min(q.y - 0.55, tall - LOW), ORG.z + 0.42) - q);          // (from: where its light comes from as the heads have it, from under them; the fountain itself stands before the smoke and would light them flat)
            float away = length(to), side = dot(normalize(vec3(q.x - c.x, 0.25 * wide(q.y), q.z - c.z)), rim), up = max(q.y + LOW - tall, 0.0), hid = exp(-2.2 * max(HERE, 0.0)) * (1.0 - 0.45 * MEETS);
            to /= away;
            float through = 0.75 + 0.75 * pow(sat(0.5 + 0.5 * dot(to, rd)), 5.0);          // (smoke before the fire glows with it)
            // (each light is only worked out where there is any of it)
            float burns_ = (0.480 / (0.13 + away * away) + 0.160 * exp(-away / 0.7)) * exp(-1.15 * up), moons = smoothstep(-0.50, 0.75, side);
            if(burns_ > 0.012) light = mix(glow_, fire, exp(-away / 0.42)) * mix(CALM, hot, exp(-away / 0.60)) * (0.02 + 0.13 * hid + 1.20 * soaks(from)) * through * burns_ * smoothstep(0.012, 0.030, burns_);
            light += moon * ((moons > 0.0 ? 0.270 * moons * soaks(normalize(vec3(0.82, 0.54, -0.16))) : 0.0) + 0.008 * hid);
            light += air_ * (0.012 + 0.030 * sat(0.5 + 0.5 * AR.y)) * hid;
            for(int k = 0; k < lit; k++){                            // its light, all along its way. Deep in the cloud it is all there is to see of it
                vec3 A = l[k].a, D = l[k].b - A;
                float x = sat(dot(q - A, D) / dot(D, D));
                vec3 at = A + D * x;
                if(l[k].kind < 0.5) at = mix(at, spine(at.y), 0.60);
                float b = distance(q, at);
                vec3 way = (at - q) / max(b, 1e-3);
                light += spark_() * l[k].on * (l[k].kind < 0.5 ? 1.5 : 1.0) * (0.050 / (0.022 + b * b) * exp(-2.0 * b) + 0.095 * exp(-0.80 * b)) * (0.10 + 1.10 * soaks(way));
            }
        } else if(d > 1e-3) light = light0;
        if(d0 + d > 1e-3 && ds > 0.0){
            float m = 0.5 * (d0 + d) * min(ds, d0 > 0.0 ? ds : 0.10), k = 1.0 - exp(-m), k1 = 1.0 - exp(-0.60 * m * before);          // (a stone in it is seen a little longer than is right: it goes in, it does not go out)
            vec3 b = (d0 * light0 + d * light) / (d0 + d);
            sum += T * k * b; own_ += S * k1 * b;
            T *= 1.0 - k; S *= 1.0 - k1;
            if(T < hides && ASHAT > 9e3) ASHAT = t;
            if(T < 0.025 && (before <= 0.0 || S < 0.03)) break;
        }
        t0 = t; d0 = d; v0 = v; light0 = light; burn0 = burn;
        t += dt;
    }
    if(T > 0.02 || S > 0.02 && stone > 0.0){                         // and the veil
        float t0 = max((-2.0 - o.z) / rd.z, 0.0), t1 = min((3.4 - o.z) / rd.z, min(far_, ASHAT)), T1 = 1.0, S1 = 1.0, st = (t1 - t0) / 17.0;
        if(rd.y > 0.0){ t0 = max(t0, (-0.12 - o.y) / rd.y); t1 = min(t1, (4.6 - o.y) / rd.y); st = (t1 - t0) / 17.0; }
        vec3 s1 = vec3(0.0), o1 = vec3(0.0);
        if(t1 > t0) for(int i = 0; i < 17; i++){
            vec3 q = o + rd * (t0 + (float(i) + jit) * st);
            float much, d = steam(q, much), away = length(q - vec3(ORG.x, 0.3 * tall - LOW, ORG.z));
            if(d < 0.004) continue;
            float k = 1.0 - exp(-d * 1.5 * st * (0.7 + 1.2 * much)), k1 = k * sat((stone - t0) / st - float(i) - jit + 0.5);
            vec3 light = glow_ * mix(CALM, hot, exp(-away / 0.60)) * (0.045 / (0.06 + away * away) + 0.016 / (0.3 + away)) + moon * 0.050 + air_ * 0.020;
            s1 += T1 * k * light; o1 += S1 * k1 * light;
            T1 *= 1.0 - k; S1 *= 1.0 - k1;
        }
        sum += T * s1; T *= T1;
        own_ += S * o1; S *= S1;
    }
    its = its * S + own_; seen *= S;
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
    vec4 a = textureLod(u_billow, u, 1.0);
    vec3 e = q + 1.5 * (vec3(a.a, a.r + 0.08, a.g + 0.06) - 0.5);      // (none is a ball: it is drawn out and torn)
    vec4 b = textureLod(u_billow, u * 2.7 + 0.22 * a.gar + 0.31, 1.0);
    float n = 0.60 * a.a + 0.40 * b.a, d = max(0.62 - 0.80 * dot(e, e) + 2.6 * (n - 0.50), 0.0);
    return d * d / (d + 0.30) * 1.45 * in_ * in_ * (3.0 - 2.0 * in_);          // (it thins out over all of its outer half, and nowhere does one see where it ends)
}
vec3 puffs(vec3 o, vec3 rd, float far_, vec3 col, int from, int to, float stone, inout vec3 its, inout float seen){          // (a stone: as in smoke())
    float all = 0.0, before = 0.0, jit = fract(even() + within() / (0.5 * u_dt)), at = 0.0;
    vec3 sum = vec3(0.0), own = vec3(0.0), moon = grey(moonlight(), 0.30), blue = grey(night(), 0.35), rim = normalize(vec3(0.80, 0.46, -0.38));
    for(int i = from; i < to + NIL; i++){
        vec4 c = texelFetch(u_sim, ivec2(i, PUFFS), 0);
        if(c.w <= 0.0) continue;
        vec3 to = c.xyz + vec3(AT.x, 0.0, AT.z) - o;
        float by = dot(to, rd), about = max(2.4 * c.w, 0.32) + 0.03;
        if(dot(to, to) - by * by > sq(about) || by - about > far_) continue;          // (nowhere near: most of them)
        vec4 k = texelFetch(u_sim, ivec2(i, PUFFS + 1), 0);
        if(k.x < 0.004) continue;
        vec4 v = texelFetch(u_sim1, ivec2(i, PUFFS), 0);
        // it is drawn out the way it goes, and dust lies flat on the slope: looked at in a measure in which it is round
        vec3 m = c.xyz + v.xyz * u_ahead + vec3(AT.x, 0.0, AT.z), a0 = (o - m) / c.w, a1 = rd / c.w;
        float fast = length(v.xyz), long_ = k.w > 1.5 ? 1.0 : k.w > 0.5 ? 1.9 : i >= JETTED ? 1.0 + min(1.1 * fast, 1.6) : max(1.0 + min(0.9 * fast, 1.3), mix(1.0, 0.30 / c.w, smoothstep(0.05, 0.30, fast)));          // (what flies is a trail: so long that the puffs of a row run into one another)
        vec3 axis = k.w > 0.5 ? normalize(vec3(v.x, 0.0, v.z) + 1e-4) : v.xyz / max(fast, 1e-3);
        a0 -= axis * dot(a0, axis) * (1.0 - 1.0 / long_); a1 -= axis * dot(a1, axis) * (1.0 - 1.0 / long_);
        if(k.w > 0.5 && k.w < 1.5){ a0.y *= 1.5; a1.y *= 1.5; }
        float aa = dot(a1, a1), x = -dot(a0, a1) / aa, h = x * x - (dot(a0, a0) - 1.0) / aa;
        if(h <= 0.0) continue;
        h = sqrt(h);
        float t0 = max(x - h, 0.05), t1 = min(x + h, far_);
        if(t1 <= t0) continue;
        vec2 roll = texelFetch(u_sim1, ivec2(i, PUFFS + 1), 0).xy;
        float ds = (t1 - t0) / 5.0, tau = 0.0, shade = 0.0, fore = 0.0;
        for(int j = 0; j < 5; j++){
            vec3 q = a0 + a1 * (t0 + (float(j) + jit) * ds);
            float d = thin(q, k.y, roll);
            tau += d;
            fore += d * sat((stone - t0) / ds - float(j) - jit + 0.5);
            shade += d * (0.5 + 0.5 * dot(q, rim) + 0.9 * (0.5 - d));            // (its thin side and the side toward the moon are the light ones)
        }
        if(tau < 1e-4) continue;
        shade = clamp(shade / tau, 0.0, 1.2);
        float bursts = k.w < 0.5 && i < JETTED ? 1.0 : 0.0, tip = bursts * float(i % 5) / 4.0, dense = ds / c.w * 1.55 * k.x * mix(1.0, mix(1.45, 1.25, tip) * (1.0 - 0.72 * tip * smoothstep(0.15, 1.20, u_time - v.w)), bursts);          // (what comes out of the breaking rock: five to a finger, the first hang at the crack and hide the rock as it comes apart)
        fore *= dense;
        tau *= dense;
        // the fire shines into it and through it; what has just come out of the rock still burns inside
        vec3 q = o + rd * min(x, far_) , f = vec3(AT.x, 0.10 + 0.5 * FOUNT, AT.z) + ORG - q, light = moon * (k.w > 1.5 ? 0.040 + 0.190 * shade : k.w > 0.5 ? 0.014 + 0.066 * shade : 0.012 + 0.062 * shade) + blue * 0.012;
        float a = dot(f, f);
        light += grey(molten(0.60), 0.22 * bursts) * mix(CALM, HEAT * NOW, 0.5) * (0.055 / (0.10 + a) + 0.018 * exp(-0.55 * sqrt(a))) * (0.55 + 0.45 * shade);
        float burns = k.z * mix(1.0, 0.12, sqrt(tip));               // (its far end is dark from the first moment)
        light += molten(0.30 + 0.50 * burns) * burns * (0.16 + 0.55 * burns);
        light += spark_() * FLASH.z * 0.10 * exp(-0.35 * a) * (0.4 + 0.6 * shade);
        all += tau; sum += tau * light; at += tau * x;
        before += fore; own += fore * light;
    }
    if(all < 1e-4) return col;
    if(before > 1e-5){ float through = exp(-before); its = mix(own / before, its, through); seen *= through; }
    float hide = 1.0 - exp(-all);
    if(hide > 0.72 + 0.23 * fract(jit + 0.41)) ASHAT = min(ASHAT, at / all);          // (thin smoke dims what flies behind it: one look at the pixel sees it, another does not)
    return mix(col, sum / all, hide);
}

// ---- STEAM: what rises where lava goes into the sea, laid over col, which is far_ away (a stone: as in puffs()). mirrored: this is its picture in the water
// Each puff that stands in the way is looked through by itself, from its front to its back, in a measure in which it is a ball of 1: so a small one is seen as finely as a large one. Its heads stand out of it as those of the ash do,
// and with the years it grows soft, opens at its creases and is threads at last. Those in front count more than those behind, by how far apart they are and not by who is first: when two pass each other nothing changes at once.
// At their foot a low bank lies along all the water that lava goes into: it boils up out of the very line where they meet.
float headed(vec4 m){ return 0.70 * (max(m.g, 0.24) - 0.56) + 0.32 * (max(m.b, 0.20) - 0.52) + 0.40 * (m.a - 0.5); }
vec3 steams(vec3 o, vec3 rd, float far_, vec3 col, bool mirrored, float stone, inout vec3 its, inout float seen){
    vec4 box = texelFetch(u_sim, ivec2(BOX_AT, PLUME_AT + 1), 0);
    if(box.z <= box.x || rd.z < 0.05) return col;
    vec2 to = rd.xy / rd.z;
    if(mirrored){ vec3 q = o + rd * (texelFetch(u_sim1, ivec2(BOX_AT, PLUME_AT + 1), 0).x + AT.z - o.z) / rd.z - EYEAT; to = q.xy / q.z; }
    vec2 g = (to - box.xy) / (box.zw - box.xy);
    if(any(lessThan(g, vec2(0.0))) || any(greaterThanEqual(g, vec2(1.0)))) return col;
    ivec2 tile = ivec2(g * vec2(TILES_X, TILES_Y));
    int n_ = tile.y * TILES_X + tile.x;
    vec4 in0 = texelFetch(u_sim, ivec2(TILE_AT + n_ % TILED, PLUME_AT + n_ / TILED), 0), in1 = texelFetch(u_sim1, ivec2(TILE_AT + n_ % TILED, PLUME_AT + n_ / TILED), 0);
    vec3 rim = normalize(vec3(0.80, 0.46, -0.38)), moon = grey(moonlight(), 0.35), blue = grey(night(), 0.40), near_ = grey(molten(0.80), 0.03), wide_ = grey(molten(0.60), 0.10);
    vec3 fire = grey(molten(0.60), 0.25) * CALM * 0.010 + spark_() * FLASH.z * 0.030, sum = vec3(0.0), own = vec3(0.0);
    float jit = fract(even() + within() / (0.5 * u_dt)), all = 0.0, weights = 0.0, before = 0.0, owns = 0.0, at = 0.0;
    int LOOKS_ = mirrored ? 2 : 5;
    {
        float t = (AT.z + texelFetch(u_sim1, ivec2(BOX_AT, PLUME_AT + 1), 0).x - o.z) / rd.z, row = (float(SEA_AT) + 0.5) * u_sim_size.w;
        for(int j = 0; j < 2 + NIL; j++) t = (AT.z + textureLod(u_sim, vec2((o.x + rd.x * t - AT.x - FLOW_LOW.x) / FLOW_CELL * u_sim_size.z, row), 0.0).x - 0.014 - o.z) / rd.z;
        vec3 q = o + rd * t;
        float y = q.y, there = 1.0 - exp(-textureLod(u_sim1, vec2((q.x - AT.x - FLOW_LOW.x) / FLOW_CELL * u_sim_size.z, row), 0.0).x / 0.0020), high = 0.016 + 0.080 * there;
        if(there > 0.02 && y > -0.012 && y < 2.2 * high && t < far_ + 0.06){
            vec3 u = vec3(3.1 * q.x + 0.010 * u_time, 2.7 * y - 0.30 * u_time, 0.055 * u_time);
            vec4 m0 = textureLod(u_billow, u, mirrored ? 1.0 : 0.0), m1 = textureLod(u_billow, vec3(0.9 * q.x + 0.004 * u_time, 0.9 * y - 0.060 * u_time, 0.3 + 0.03 * u_time), 0.0);
            float f = 0.50 - y / high + 1.5 * headed(m0) + 3.2 * (m1.g - 0.50), tau = ((0.35 + 1.05 * there) * smoothstep(0.0, 1.1, f) + 0.50 * exp(-max(y, 0.0) / (0.55 * high)) * smoothstep(0.30, 0.95, m0.r + 0.5 * m0.g)) * smoothstep(0.02, 0.15, there) * smoothstep(-0.012, 0.004, y), side = mirrored ? 0.5 : exp(-2.2 * max(f + 1.1 * (headed(textureLod(u_billow, u + 0.055 * vec3(0.80, 0.46, -0.38), 0.0)) - headed(m0)), 0.0));
            if(tau > 1e-3){
                vec3 shine = moon * (0.030 + 0.40 * side) + blue * 0.010 + mix(wide_, near_, exp(-y / 0.05)) * (0.25 + 0.75 * there) * (1.05 * exp(-y / 0.050) + 0.30 * exp(-y / 0.16)) * (0.35 + 1.05 * exp(-1.5 * max(f, 0.0))) + fire;
                float hides = 1.0 - exp(-tau), w_ = hides * exp(-t / 0.10 + 45.0);
                sum += w_ * shine; weights += w_; all += tau; at += tau * t;
                if(stone > t){ before += tau; own += w_ * shine; owns += w_; }
            }
        }
    }
    for(int w = 0; w < 8 + NIL; w++){
        uint m = uint(w < 4 ? in0[w] : in1[w - 4]);
        for(int n = 0; n < 24 && m != 0u; n++){
            uint low = m & (~m + 1u); m ^= low;
            int i = 24 * w + int(log2(float(low)) + 0.5);
            vec4 c = texelFetch(u_sim, ivec2(i, PLUME_AT), 0), v = texelFetch(u_sim1, ivec2(i, PLUME_AT), 0);
            vec3 mid = c.xyz + v.xyz * u_ahead + vec3(AT.x, 0.0, AT.z) - o;
            float by = dot(mid, rd), h = sq(1.55 * c.w) - dot(mid, mid) + by * by;
            if(h <= 0.0 || (mirrored && i >= RISEN + COUGHS)) continue;          // (those out in the bay stand elsewhere in the mirror than the list says)
            float fast = length(v.xyz), long_ = 1.0 + min(3.0 * fast, 0.55);
            vec3 way = v.xyz / max(fast, 1e-4), a0 = -mid / c.w, a1 = rd / c.w;
            a0 -= way * dot(a0, way) * (1.0 - 1.0 / long_); a1 -= way * dot(a1, way) * (1.0 - 1.0 / long_);
            float aa = dot(a1, a1), x_ = -dot(a0, a1) / aa;
            h = x_ * x_ - (dot(a0, a0) - 1.0) / aa;
            if(h <= 0.0) continue;
            h = sqrt(h);
            float t0 = max(x_ - h, 0.05), t1 = min(x_ + h, far_);
            if(t1 <= t0) continue;
            vec4 k = texelFetch(u_sim, ivec2(i, PLUME_AT + 1), 0), l = texelFetch(u_sim1, ivec2(i, PLUME_AT + 1), 0);
            if(k.x < 0.003) continue;
            float age = u_time - v.w, old = smoothstep(0.8, 6.5, age), ramp = mix(0.34, 1.05, old), dense = 5.2 * k.x / (0.05 + pow(c.w, 0.85)), ds = (t1 - t0) / float(LOOKS_), cy = cos(l.y), sy = sin(l.y);
            vec3 ax = vec3(cos(l.x), 0.0, -sin(l.x)), whose_ = fract(k.y * vec3(0.3719, 0.6180, 0.2371)), light = vec3(0.0);
            float thin_ = 1.0, tau = 0.0, fore = 0.0, deep = 0.0, own_ = fract(jit + 0.61803 * float(i));
            for(int j = 0; j < LOOKS_; j++){
                float t = t0 + (float(j) + own_) * ds;
                vec3 q = a0 + a1 * t;
                float r = length(q);
                vec3 u = TILT * (q * cy + cross(ax, q) * sy + ax * dot(ax, q) * (1.0 - cy)) * 0.34 + whose_ + vec3(0.0, 0.0, 0.013 * age);
                vec4 m0 = textureLod(u_billow, u, mirrored ? 1.5 : 0.8 * old);
                r = max(length(q + 0.75 * (m0.arg - vec3(0.50, 0.42, 0.44))), 0.80 * r);          // (none is a ball)
                float f = 0.66 - r + 1.10 * headed(m0) - 0.55 * old * max(0.60 - 0.45 * m0.a - 0.45 * m0.g, 0.0), x = sat(f / ramp), d = x * x * (3.0 - 2.0 * x) * smoothstep(1.0, 0.75, length(q)) * mix(1.0, 0.20 + 1.15 * smoothstep(0.32, 0.66, 0.6 * m0.a + 0.4 * m0.r), old);
                if(d < 0.003) continue;
                float y = max(o.y + rd.y * t, 0.0), much = d * dense * ds, moons, lava_;
                if(mirrored) moons = lava_ = 0.55;
                else {
                    vec3 r_ = TILT * (rim * cy + cross(ax, rim) * sy + ax * dot(ax, rim) * (1.0 - cy));
                    float f1 = 0.66 - r - 0.26 * dot(q, rim) / max(length(q), 0.3) + 1.10 * headed(textureLod(u_billow, u + r_ * 0.26 * 0.34, 0.8 * old));
                    moons = exp(-2.6 * max(f1, 0.0) / mix(0.34, 0.70, old)) * smoothstep(-1.0, 0.45, dot(q, rim));
                    lava_ = exp(-1.5 * max(f, 0.0) / mix(0.34, 0.70, old)) * (0.55 - 0.45 * q.y);
                }
                float glow = k.z * (1.00 * exp(-y / 0.050) + 0.62 * exp(-y / 0.15) + 0.080 * exp(-y / 0.50));
                vec3 shine = moon * (0.030 + 0.440 * moons * k.w) + blue * 0.010 + mix(wide_, near_, exp(-y / 0.10)) * glow * (0.30 + 1.10 * lava_) + fire * (0.4 + 0.6 * moons);
                float a = 1.0 - exp(-much);
                light += thin_ * a * shine; deep += thin_ * a * t; thin_ *= 1.0 - a;
                tau += much; fore += much * sat((stone - t0) / ds - float(j) - own_ + 0.5);
            }
            if(tau < 1e-4) continue;
            float hides = 1.0 - thin_;
            light /= max(hides, 1e-4); deep /= max(hides, 1e-4);
            float w_ = hides * exp(-deep / 0.10 + 45.0);
            sum += w_ * light; weights += w_; all += tau; at += tau * deep;
            if(fore > 0.0){ before += fore; fore *= w_ / tau; own += fore * light; owns += fore; }
        }
    }
    if(all < 1e-4) return col;
    if(before > 1e-5){ float through = exp(-before); its = mix(own / owns, its, through); seen *= through; }
    float hide = 1.0 - exp(-all);
    if(hide > 0.72 + 0.23 * fract(jit + 0.41)) ASHAT = min(ASHAT, at / all);
    return mix(col, sum / weights, hide);
}
// ---- STEAM end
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
        t = under > 0.0 ? 0.5 * (t + under) : t + max(CUT > 0.0 || (MELT > 0.0 && q.y > -2.7) || (IS > 0.0 && EDGE < 9.0) ? min(0.40 * h, EDGE < 0.12 && p.y > 4.6 ? 0.022 : 0.055) : (MELT > 0.0 ? 0.40 : 0.45) * h, IS > 0.0 && EDGE < 9.0 ? 0.0012 * t : 0.0022 * t);          // (broken walls can be thin)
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
        float fire_ = 0.0;
        vec2 g_;
        if(IS > 0.0 && onFlow(q.xz, g_)){
            float up = max(q.y - textureLod(u_sim, flowAt(g_, 0), 0.0).x, 0.0);
            if(up < 0.80){
                for(int j = 0; j < 4 + NIL; j++) fire_ += 0.25 * textureLod(u_sim1, flowAt(clamp(g_ + (5.0 + 24.0 * up) * (vec2(j % 2, j / 2) * 2.0 - 1.0), vec2(1.0), FLOW_CELLS - 1.0), 1), 0.0).y;
                fire_ *= exp(-up / 0.24) * mix(0.10, 1.0, smoothstep(1.75, 1.15, q.y));
                d *= 1.0 - 0.7 * smoothstep(0.06, 0.36, fire_);
            }
        }
        vec3 l = silver * (0.45 + 0.55 * smoothstep(0.75, 0.30, f.g)) + night() * 0.006;
        l += ember * CALM * (0.090 * smoothstep(1.0, 3.0, q.y) + 0.018 + 0.10 * STANDS * smoothstep(0.8, 3.0, q.y)) * exp(-0.22 * r);
        l += spark_() * flash.z * 0.10 * exp(-0.30 * r) + rich(molten(0.46)) * fire_ * 0.5;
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
// From where a stone fell in a wave runs out, a ring that is long at its front and shorter behind, and comes to the shore before us. Behind it the foam spreads, tears and goes. The slope it gives the water at W;
// foam: how white it is there; lifts: how high it stands.
vec2 rings(vec2 W, out float foam, out float lifts){
    vec2 g = vec2(0.0);
    foam = lifts = 0.0;
    int many = int(texelFetch(u_sim, ivec2(15, 0), 0).y + 0.5);
    for(int n = 0; n < many + NIL; n++){
        vec4 s = texelFetch(u_sim, ivec2(WETS + n, SPLASH), 0);
        float rho = texelFetch(u_sim1, ivec2(WETS + n, SPLASH), 0).y, t = u_time - s.z, x = 0.05 + 0.26 * t;
        vec2 to = W - s.xy - AT.xz;
        float r = length(to), big = s.w / 0.55, last = 1.5 + 22.0 * sqrt(s.w);
        x -= r;
        if(t <= 0.0 || x < -0.20) continue;
        float long_ = (0.34 + 0.016 * t) * sqrt(big), a = 0.040 * big * sqrt(0.12 / (0.12 + r)) * exp(-t / 11.0) * smoothstep(-0.14, 0.10, x) * exp(-max(x, 0.0) / (1.2 * long_ + 0.05 * t)) * smoothstep(last, 0.7 * last, t), phase = TAU * x / long_ * (1.0 + 0.5 * max(x, 0.0) / long_);
        lifts += a * sin(phase);
        g -= to / max(r, 1e-3) * a * cos(phase) * TAU / long_ * (1.0 + max(x, 0.0) / long_);
        // the foam: a flash of it as the stone strikes; then all that the water churns up, and a ring where the spray comes down
        float up = sqrt(2.0 * s.w / WEIGHT), down = 0.5 * t / up, foot = 1.10 * rho + 0.045 * s.w, wide = foot + big * (0.32 * (1.0 - exp(-t / (0.55 * up))) + 0.018 * t), ring = foot + 0.24 * WEIGHT * up * t;
        foam += 5.0 * exp(-t / 0.10) * smoothstep(foot + 1.9 * sqrt(big) * t, 0.3 * foot, r) + min(1.4 * big, 1.0) * smoothstep(wide, 0.45 * wide, r) * smoothstep(0.0, 0.10, t) * exp(-sq(t / (2.7 * up)))
              + 0.8 * bell((r - ring) / (0.09 * big + 0.01)) * smoothstep(0.10, 0.45, down) * smoothstep(1.35, 0.9, down);
    }
    return g;
}
// ---- SURF: the light of what goes into the sea, and of what burns there, on the water, and how that boils before it. X: the place of the shore the pixel lies under (as in P), below: how far under it in the picture, py: where in the picture, W: where on the
// water, off: how far that is from the shore; g, run: how the water stands there
vec3 scorched(float X, float below, float py, vec2 W, float off, vec2 g, vec2 run, inout float foam){
    vec2 all = texelFetch(u_sim1, ivec2(MOUTHS, SURF_AT), 0).xy;
    if(X < all.x - 0.55 || X > all.y + 0.55) return vec3(0.0);
    float x_ = X + 0.14 * g.x + 0.22 * run.x + (0.0040 + 0.090 * below) * (tnoise(vec3(2.3 * X, py * 74.0, 0.9 * u_time)) + 0.5 * tnoise(vec3(2.3 * X + 7.0, py * 210.0, 1.6 * u_time)) - 0.75), wide_ = 0.030 + 0.120 * below, sum = 0.0;
    vec3 s = vec3(0.0);
    for(int k = -3; k <= 3; k++){ float w = bell(float(k) / 1.9); s += w * glowAt(x_ + 0.6 * wide_ * float(k)); sum += w; }
    s /= sum;
    // (the waves break it: where one leans toward the fire it is bright, where it leans away it is gone)
    float leans = max(below + 0.60 * g.y, 0.0), sp = tnoise(vec3(W * vec2(23.0, 60.0) + vec2(0.0, 0.5 * u_time), 0.45 * u_time)) * tnoise(vec3(W * vec2(61.0, 170.0) - vec2(0.0, 1.1 * u_time), 0.8 * u_time + 5.0));
    float glints = (0.16 + 1.9 * smoothstep(0.20, 0.52, sp)) * clamp(1.0 + 5.0 * run.y, 0.12, 2.4);
    vec3 c = (rich(molten(0.58)) * 0.17 * s.x * exp(-leans / (0.026 + 0.085 * sat(s.x))) + molten(0.60) * 0.15 * s.y * exp(-leans / 0.040) + molten(0.68) * 0.26 * s.z * exp(-leans / 0.060)) * glints;
    if(off < 1.6){                                                   // right before it the water glows and boils, and the foam drifts off
        float m = glowAt(X).x, churn = tnoise(vec3(W.x * 15.0, off * 13.0 - 0.45 * u_time, 0.8 * u_time)), goes = tnoise(vec3(W.x * 5.0 + 0.06 * u_time, off * 7.0 - 0.10 * u_time, 0.10 * u_time));
        foam += m * (0.62 * smoothstep(0.36, 0.66, tnoise(vec3(W.x * 27.0, off * 6.0, 0.5 * u_time))) * exp(-off / (0.03 + 0.55 * churn * churn * churn)) + 0.80 * smoothstep(0.50, 0.74, goes) * exp(-off / 0.50));
        c += rich(molten(0.44 + 0.16 * churn)) * m * (0.22 * exp(-off / 0.10) + 0.05 * exp(-off / 0.40)) * (0.15 + 1.5 * churn * churn);
    }
    return c;
}
// And where it breaks off into the water, as one sees it over the shore's line (y: how high there): the crust is torn open, fire runs down between the pieces, and the water that gets at it boils up white along its foot, now here, now there
vec3 brink(float X, float y, vec3 col){
    if(y < -0.003 || y > 0.075) return col;
    vec3 s = glowAt(X);
    float m = sat(1.25 * s.x);
    if(m < 0.02) return col;
    // (where the crust is open it wells out and slides down into the water, in tongues of all sizes, hot where it has just broken and red at their sides; they come and go slowly)
    float n = 0.55 * tnoise(vec3(X * 23.0, 0.08 * u_time, 3.0)) + 0.45 * tnoise(vec3(X * 71.0, 0.16 * u_time, 8.0)), open_ = smoothstep(0.50 - 0.18 * m, 0.86 - 0.20 * m, n), high = (0.010 + 0.040 * tnoise(vec3(X * 9.0, 0.05 * u_time, 12.0))) * open_ * sqrt(m) * (0.82 + 0.36 * tnoise(vec3(X * 105.0, 0.3 * u_time, 2.0)));
    float slant = X + 0.5 * y * (tnoise(vec3(X * 6.0, 1.0, 4.0)) - 0.5), runs = 0.6 * tnoise(vec3(slant * 95.0, (y + 0.040 * u_time) * 38.0, 5.0)) + 0.4 * tnoise(vec3(slant * 230.0, (y + 0.040 * u_time) * 70.0, 9.0)), fire = smoothstep(high, 0.35 * high, y + 0.35 * high * (runs - 0.5)) * smoothstep(0.0012, 0.0050, high);
    float heat = 0.32 + 0.30 * runs + 0.24 * open_ * fire;
    col = mix(col * (1.0 - 0.35 * m * smoothstep(0.024, 0.008, y)), rich(molten(heat)) * (0.08 + 2.5 * heat * heat * (0.30 + 1.2 * runs)), 0.95 * fire);
    // (and the water boils up along it: a low white fringe, high where it has just got at the fire, lit by that)
    float a = 0.55 * tnoise(vec3(X * 13.0, 0.8 * u_time, 1.0)) + 0.45 * tnoise(vec3(X * 41.0, 1.7 * u_time, 5.0)), torn = 0.6 * tnoise(vec3(X * 120.0, y * 170.0 - 1.4 * u_time, 1.2 * u_time)) + 0.4 * tnoise(vec3(X * 260.0, y * 380.0 - 2.6 * u_time, 2.0 * u_time));
    float top = m * (0.0010 + 0.110 * a * a * a) + 0.022 * s.z, white = smoothstep(top, 0.05 * top, y + 0.35 * top * (torn - 0.5)) * (0.25 + 0.95 * torn) * smoothstep(0.02, 0.20, m);
    return mix(col, (grey(moonlight(), 0.55) * 0.13 + rich(molten(0.56)) * (0.10 + 0.22 * m) * exp(-y / 0.016) + rich(molten(0.62)) * 0.20 * s.z) * (0.55 + 0.9 * torn), 0.80 * white);
}
// ---- SURF end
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
    setup(); stirs(p);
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
        float foam, lifts;
        vec2 run = rings(W.xz, foam, lifts);
        W.xz += d.xz / min(d.y, -0.03) * clamp(lifts, -0.02, 0.02);          // (the wave lifts it: one sees a place that is nearer)
        vec2 g = ripples(W.xz, tw) + run;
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
            if(h.z < 0.70 * town(at_)) add += (u_drops.x > 0.5 ? lampOn(int(i) + (k == 0 ? 63 : 126 + 147)) : 1.0) * lamplight(h.y) * (0.010 + 0.026 * h.x * h.x + 0.170 * loud) * bell(w / (0.010 + 0.075 * below)) * exp(-below / (0.009 + 0.012 * h.x + 0.135 * loud)) * (0.15 + 1.6 * tnoise(vec3(X * 40.0, p.y * 260.0, 1.2 * u_time))) * clamp(1.0 + 5.0 * run.y, 0.12, 2.4);
        }
        if(u_drops.x > 0.5) for(int k = 0; k < BURNS + NIL; k++){       // the fires near the town stand in it as the lamps do, broader, and flicker
            vec4 a, b;
            float flickers, burns = burning(k, a, b, flickers), far_ = a.z + AT.z - o.z, x_ = o.x + d.x * far_ / d.z - a.x - AT.x;
            if(burns < 0.01 || abs(x_) > 0.30) continue;
            float deep = below + FOC * (o.y / (coast(X) - o.z) - (o.y + a.y) / far_), wide_ = 0.012 + 0.045 * smoothstep(1.0, 26.0, u_time - a.w) * b.w;
            x_ += 0.10 * g.x + 0.22 * run.x + (0.0030 + 0.080 * below) * (tnoise(vec3(7.3 * float(k), p.y * 74.0, 0.9 * u_time)) + 0.5 * tnoise(vec3(7.3 * float(k), p.y * 210.0, 1.6 * u_time)) - 0.75);
            add += molten(0.60) * burns * flickers * 0.17 * bell(x_ / (wide_ + 0.06 * below)) * smoothstep(-0.012, 0.004, deep) * exp(-max(deep, 0.0) / (0.030 + 0.050 * burns)) * (0.10 + 0.9 * tnoise(vec3(X * 61.0, p.y * 230.0, 1.2 * u_time + float(k))) + 0.9 * tnoise(vec3(X * 143.0 + 5.0, p.y * 520.0, 1.9 * u_time))) * clamp(1.0 + 5.0 * run.y, 0.12, 2.4);
        }
        if(u_drops.x > 0.5) add += scorched(X - AT.x, below, p.y, W.xz, coast(W.x) - W.z, g, run, foam);
        // the fire's own way over it: a broad path of sparks toward us
        float az = at.x - seen(VENT()).x + 0.30 * run.x, out_ = HZ - p.y, sp = tnoise(vec3(W.xz * vec2(16.0, 60.0) + vec2(0.0, 0.5 * u_time), 0.45 * u_time)) * tnoise(vec3(W.xz * vec2(43.0, 170.0) - vec2(0.0, 1.1 * u_time), 0.8 * u_time + 5.0));
        sp += 0.80 * run.y;
        sp *= mix(1.0, 0.30 + 1.5 * tnoise(vec3(W.xz * vec2(110.0, 520.0) + vec2(0.0, 1.6 * u_time), 1.1 * u_time)), 0.85 * smoothstep(3.2, 0.9, tw));      // (near us it is broken finer)
        // It is as wide here as the song was loud when it left the far shore: loudness comes toward us over the water. And along its middle, as in every light on water, runs a
        // line that wavers. It wavers as the sound wave does
        float s_ = sat((out_ - 0.030) / 0.42), was = loudAt(1.7 * s_), broad = (0.045 + 0.40 * out_) * (0.35 + 1.55 * smoothstep(0.10, 0.80, was)), both = (0.035 + 0.30 * out_) * (0.55 + 0.45 * u_energy);
        vec2 line_ = abs(vec2(az) - waveOn(s_) * both + vec2(0.012, -0.012) * out_);                // (two strands: the left channel and the right)
        add += molten(0.56) * mix(CALM, HEAT * FAR_, 0.30) * (0.35 + 0.65 * FOUNT) * exp(-sq(az / broad)) * smoothstep(0.03, 0.30, out_) * (0.016 + 0.85 * smoothstep(0.30, 0.62, sp));
        add += (molten(0.74) * 0.8 + 0.10) * (0.30 + 0.70 * HEAT) * mix(SLOW_NOW, FAR_, 0.55) * (0.36 * (bell(line_.x / (0.0030 + 0.017 * out_)) + bell(line_.y / (0.0030 + 0.017 * out_))) + 0.06 * (bell(line_.x / (0.012 + 0.075 * out_)) + bell(line_.y / (0.012 + 0.075 * out_)))) * smoothstep(0.034, 0.075, out_) * (0.30 + 1.0 * smoothstep(0.18, 0.60, sp));
        if(foam > 0.004){                                            // (it tears more and more: holes first, then threads)
            float much = min(foam, 1.0), n_ = 0.5 * tnoise(vec3(W.xz * vec2(26.0, 44.0), 0.5 * u_time)) + 0.5 * tnoise(vec3(W.xz * vec2(80.0, 130.0), 0.8 * u_time));
            add += (grey(moonlight(), 0.55) * 0.17 + night() * 0.02 + molten(0.55) * CALM * 0.035) * max(foam, much) * smoothstep(0.78 - 0.66 * much, 0.98 - 0.62 * much, n_);
        }
        o = W + vec3(0.0, 0.002, 0.0);
        d = normalize(r);
        soft = 0.003 + 0.0010 * tw;
    }
    t = land(o, d);
    if(!sea && t > 0.0) first = t;
    float way = t > 0.0 ? t : 1e3;
    col = t > 0.0 ? rock(o + d * t, d, t + (sea ? first : 0.0), px) : sky(d, soft);
    if(!sea && u_drops.x > 0.5 && abs(d.y) < 0.09){ float brim = (coast(o.x + d.x * (coast(0.0) - o.z) / d.z) - o.z) / d.z, shoreX = o.x + d.x * brim; if(brim < t + 0.15 || t < 0.0) col = brink(shoreX - AT.x, o.y + d.y * brim, col); }
    ASHAT = 1e4;
    // The stones, those before the sea too. A pixel is theirs by as much as they cover of it (over), and what is theirs goes its own way through the smoke, only as far as they stand: what is behind them, ash or
    // sky, never comes over them. So none goes out for being small, or for flying past a cloud. They are laid over all the rest at the end
    vec4 s = vec4(0.0), m = vec4(0.0);                               // (m: one in the mirror of the sea)
    float z = -1.0, over = 0.0, seen = 1.0, zm = -1.0, seen_m = 1.0;
    {
        s = texelFetch(u_solid, ivec2(gl_FragCoord.xy), 0);
        if(s.a > 0.004){                                             // (where a near one ends before a far one the mean of both depths is neither's: the near one's)
            vec4 k = texelFetch(u_solid_z, ivec2(gl_FragCoord.xy), 0) / s.a;
            z = 12.0 + k.z - sqrt(max(k.y - 1.004 * k.z * k.z - 0.0004, 0.0));
            s = vec4(s.rgb / s.a, min(s.a, 1.0));
            if(z < (sea ? first : way + 0.02)) over = s.a;
        }
    }
    if(sea && d.z > 0.1){                                // in the sea they stand as in a mirror: where the ray goes up there is one, seen from here too
        vec3 far_ = o + d * (AT.z - 0.6 - o.z) / d.z - EYEAT;
        vec2 q = (vec2(far_.x * FLIP, far_.y) * FOC / far_.z + vec2(0.0, HZ)) * vec2(u_res.y / u_res.x, 1.0) * 0.5 + 0.5;
        if(all(greaterThan(q, vec2(0.0))) && all(lessThan(q, vec2(1.0)))){
            m = textureLod(u_solid, q, 1.0);
            if(m.a > 0.004){ zm = textureLod(u_solid_z, q, 1.0).x / m.a; m = zm < way + 0.02 && zm > 7.0 ? vec4(m.rgb / m.a, min(m.a, 1.0)) : vec4(0.0); zm = max(zm - first, 0.1); }
        }
    }
    bool here = !sea && over > 0.0, there = sea && m.a > 0.004;
    if(sea) ROUGH = 1.8;
    if(sea) col = smoke(o, d, way, col, px, there ? zm : -1.0, false, m.rgb, seen_m); else col = smoke(o, d, way, col, px, here ? z : -1.0, over > 0.995, s.rgb, seen);
    col = vapour(o, d, way, col, soft);
    if(here) s.rgb = vapour(o, d, z, s.rgb, soft);
    if(there) col = mix(col, vapour(o, d, zm, m.rgb, soft), m.a);
    bool dusty = u_drops.x > 0.5;
    vec4 near_ = texelFetch(u_sim, ivec2(12, 0), 0), wet = texelFetch(u_sim, ivec2(13, 0), 0);          // where in the picture there is dust, and steam
    if(sea){
        vec3 up = o + d * (AT.z - 2.5 - o.z) / max(d.z, 0.1) - EYEAT;          // (about where the mirrored ray comes to the mountain)
        if(dusty && all(greaterThan(up.xy / up.z, near_.xy - 0.12)) && all(lessThan(up.xy / up.z, near_.zw + 0.12))) col = puffs(o, d, way, col, 0, BURST + RAISED, -1.0, m.rgb, seen_m);
        for(int n = 0; n < FAR_ONES + NIL; n++){                     // one that comes down near us: its picture in the water comes up to meet it
            int g = int(floor(told(0, 256 + n).x + 0.5));
            if(g < 0) continue;
            vec4 A = texelFetch(u_sim, ivec2(g & 511, ROCKS + (g >> 9)), 0);
            if(A.w < 1.5 || A.w > 4.9 || A.y > 2.6) continue;
            vec3 e = A.xyz + texelFetch(u_sim1, ivec2(g & 511, ROCKS + (g >> 9)), 0).xyz * u_ahead + vec3(AT.x, 0.0, AT.z) - EYEAT;
            vec2 from = (at - vec2(0.0, HZ)) - vec2(e.x, -e.y - 2.0 * EYEAT.y) * FOC / e.z, there = e.xy * FOC / e.z + vec2(from.x, -from.y) + 0.10 * vec2(waves.x, waves.y);
            if(length(from) > 0.26 * FOC / e.z) continue;
            vec2 q = vec2(there.x * FLIP * u_res.y / u_res.x, there.y + HZ) * 0.5 + 0.5;
            m = textureLod(u_solid, q, 1.0);
            zm = m.a > 0.004 ? textureLod(u_solid_z, q, 1.0).x / m.a : 0.0;
            if(abs(zm - length(e)) < 0.35) col = mix(col, m.rgb / max(m.a, 1e-3), min(m.a, 1.0));
        }
        if(wet.x < wet.z && at.x > wet.x * FOC - 0.10 && at.x < wet.z * FOC + 0.10 && HZ - at.y < (wet.w + 0.20) * FOC) col = puffs(o, d, way, col, BURST + RAISED, BURST + RAISED + int(texelFetch(u_sim, ivec2(15, 0), 0).z + 0.5), -1.0, m.rgb, seen_m);          // (the thick of a splash stands in the water below it as well)
        if(dusty) col = steams(o, d, way, col, true, -1.0, m.rgb, seen_m);
        col = col * gain + add;
        o = EYEAT; d = straight; way = first; ASHAT = 1e4;
    }
    if(dusty){                                                       // the soft smoke itself
        vec2 to = d.xy / d.z;
        if(all(greaterThan(to, near_.xy)) && all(lessThan(to, near_.zw))) col = puffs(o, d, way, col, 0, BURST + RAISED, over > 0.0 ? z : -1.0, s.rgb, seen);
        if(all(greaterThan(to, wet.xy)) && all(lessThan(to, wet.zw))) col = puffs(o, d, way, col, BURST + RAISED, BURST + RAISED + int(texelFetch(u_sim, ivec2(15, 0), 0).z + 0.5), over > 0.0 ? z : -1.0, s.rgb, seen);
    }
    if(dusty) col = steams(o, d, way, col, false, over > 0.0 ? z : -1.0, s.rgb, seen);
    col = mix(col, s.rgb, over);
    if(over * seen > fract(even() + within() / (0.5 * u_dt))) first = min(first, z);          // (what flies behind a stone is hidden by as much of the pixel as is the stone's: each look at the pixel asks for another share)
    col = mix(col, night() * 0.0010 + spark_() * flash.z * 0.004, tree);
    wf_depth = min(first, ASHAT);                                    // (what flies behind thick ash is not seen, and lightning goes in and out of it)
    return vec4(max(col, 0.0), 0.0);
}
#endif
#endif
