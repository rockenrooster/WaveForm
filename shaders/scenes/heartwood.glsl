/* meta
{"title": "Heartwood", "family": "nature", "roles": ["pick"], "energy": 2, "mood": [0.48, 0.52],
 "demo_palette": "royal", "affinity": ["tree"],
 "disc": [0.0, -0.20, 0.28], "rings": ["none"], "solid": "heartwood", "particles": 22724,
 "lens": ["depth", "focus", "streaks"], "sim": {"size": [320, 320], "rate": 240},
 "clock": [0.30, 0.45, 1.0], "hit_soft": 0.3, "ring_soft": 0.6, "soft_rise": 0.16,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.0, "rim": 0.0, "pulse": 0.8},
 "post": {"bloom": 0.66, "threshold": 0.70, "vignette": 0.42, "ca": 0.16, "grain": 0.45, "punch": 0.30, "punch_impact": 0.45, "flash": 0.07}}
*/
// Heartwood: a song grows a tree. The cover is its seed, a lantern afloat on a black lake at night, held in the tree's roots.
//
// The idea and what the notes do in it are jaserand-1985's (from their fork of WaveForm); the wood, the blossoms and the water are ours.
//
//   pitch        height in the crown: low notes run in the low boughs, the highs in the crown's top; the bass in the roots
//   notes        light in the cracks of the bark: it leaves the seed when a note is played and runs out along the wood of its own pitch, and
//                the boughs lift with it
//   the wave     goes out from the seed over the water as rings, the left channel to the left, the right one to the right
//   kicks        the seed's glow, and it dips in the water: a swell runs out over the lake and shakes all that is mirrored in it. The lake is real
//                water (sim.glsl): its rings meet, go through each other and come back from the seed; dew falls into it from the boughs
//   memory       every blossom is a note that was played: it opens then, at that pitch and as large as it was loud, and lights up again
//                whenever its pitch sounds. So each song grows its own tree, and no other song's
//   the song     how big the tree is, a loud minute more than a quiet one; one small light climbs from the seed to the crown's top, there at
//                the last note
//   a build      blossoms close, the wood goes dark and its light runs home into the seed
//   a drop       that light climbs back through the tree at once and out between the boughs, the blossoms open wide, and petals fly
//   quiet        petals come down, lie on the water and drift
//   the end      the whole song goes by once more, blossom by blossom as it was played
//
// The tree is grown once a seed and what the song does to it worked out once a song (core/heartwood.rs; meta "solid", docs/SCENES.md 1d).
// Here: how it stands and moves at any moment (living), bark and petals (the WF_SOLID_FRAGMENT stage), the night, the lake and what is
// mirrored in it (scene), and the lights too small to be things: sap, the blossoms' hearts, fireflies (the WF_VERTEX stage), which the wood
// hides by itself and a lens makes discs of near us (meta "lens").

float sq(float x){ return x * x; }
float bell(float x){ return exp(-x * x); }

// How far the tree has grown, how big it stands, how far out its wood reaches, how thick; where the water meets it; the picture's scale; how
// far it has turned; the wind's clock and how it blows (heartwood.rs timeline).
#define GROWN  u_state[0].x
#define SIZE   u_state[0].y
#define REACH  u_state[0].z
#define GIRTH  u_state[0].w
#define WATER  u_state[1].w
#define ZOOM   u_state[2].x
#define TURNED u_state[2].y
#define WIND   u_state[2].z
#define BLOWS  u_state[2].w

const float EYE = 5.0, HIGH = 0.24;                       // the eye: how far off, how high over the water
const float SEED = 0.215, FLOATS = 0.165, NEAR = 0.16;    // the cover: its radius, how high it floats, how near it is (heartwood.rs)
const float PIVOT = 0.33;                                 // what is above this grows with the song
const vec2 STEM = vec2(0.0, -0.085);                      // the tree turns round this (x, z)
const float SAP = 0.95;                                   // seconds a note takes from the seed to a twig's end

// ------------------------------------------------------------------------------------------------ colour
vec3 dye(vec3 c){ return c / max(0.03, 0.80 * max(c.r, max(c.g, c.b)) + 0.50 * luma(c)); }
vec3 turned(vec3 c, float a){
    vec3 n = vec3(0.57735027);
    return max(vec3(0.0), c * cos(a) + cross(n, c) * sin(a) + n * dot(n, c) * (1.0 - cos(a)));
}
// A colour's neighbour, for a cover that has only one: a warm one's is copper, never pink; a cool one's lies a little round the circle.
vec3 kin(vec3 c, float a){ return mix(turned(c, a), coppered(c, 0.9 * abs(a)), sat(3.0 * (c.r - c.b) / max(max(c.r, max(c.g, c.b)), 1e-3))); }
// The colour of a pitch: low notes, the voice, the highs.
vec3 ink(float f){
    vec3 a = dye(C_MID), b = dye(C_HI);
    float apart = smoothstep(0.15, 0.60, length(a - b));
    vec3 low = dye(mix(kin(a, -0.42), kin(a, -0.12), apart)), high = dye(mix(mix(kin(b, 0.30), dye(C_HOT), 0.35), b, apart));
    vec3 c = mix(mix(low, a, smoothstep(0.05, 0.42, f)), high, smoothstep(0.42, 0.88, f));
    return mix(c, c * c * 1.15, 0.45);
}
vec3 warm(){ return mix(dye(C_HOT), ink(0.30), 0.35); }                        // the seed's own light
vec3 moon(){ return mix(dye(mix(C_HI, C_MID, 0.4)), vec3(1.0), 0.45); }

// ------------------------------------------------------------------------------------------------ time
float opening(){ return u_drop * (1.0 - 0.5 * sq(u_impact)); }
// The end: as the song fades it goes by once more, blossom by blossom in the order they were played (0..1 through the song, below 0 before).
float replay(){ return (u_time - (u_dur - 8.4)) / 4.6; }
float beating(){ return 0.34 + 0.40 * u_bass + 0.75 * u_kick * u_big + 0.75 * u_build * u_build + 0.9 * u_impact; }

float pitch(float y){ return 0.07 + 0.83 * pow(smoothstep(0.0, 1.0, (y - 0.52) / 0.76), 0.85); }       // of a height in the crown (heartwood.rs)
float sap(float f, float along){                                               // the notes on their way out: what the seed played then
    float age = SAP * along, now = specAt(f, age / 4.267), was = specAt(f, (age + 0.07) / 4.267);
    return 0.16 * sq(now * now) + 1.15 * sat(now - was);
}
float climbing(float along){ return bell((along - u_drop_age / 0.85) / 0.13) * exp(-0.8 * u_drop_age) * step(u_drop_age, 6.0); }      // a drop's own light
float homeward(float along, float dice){                                       // before a drop the light runs home
    float x = fract(1.5 * along + 0.85 * u_time + dice);
    return 0.65 * sqrt(u_build) * u_build * sq(sq(sq(x))) * smoothstep(1.0, 0.93, x);
}

// ------------------------------------------------------------------------------------------------ the water
const vec2 POND = vec2(4.8, 4.8), AMID = vec2(0.0, 0.8);  // what the simulation covers of the lake (x, z), and its middle
#ifdef WF_SIM
void tick(ivec2 c, out vec4 a, out vec4 b){
    b = vec4(0.0);
    vec2 u = (vec2(c) + 0.5) * u_sim_size.zw - 0.5, w = u * POND + AMID, d = w - vec2(0.0, NEAR);
    float r = length(d), push = 0.0, age = u_drop_age + u_late;
    if(r < SEED * 0.80){ a = vec4(0.0); return; }
    float rim = bell((r - SEED * 0.98) / 0.045);
    for(int k = 0; k < 3; k++){                           // a kick: the seed dips, and what it pushes aside runs out
        float t = u_beats[k].x + u_late;
        if(t >= 0.0 && t < 0.13) push += 7.5 * u_beats[k].y * (0.25 + 0.75 * u_big) * rim * sin(TAU * t / 0.13);
    }
    if(age >= 0.0 && age < 0.20) push += 20.0 * rim * sin(TAU * age / 0.20);
    wf_ear = d.x < 0.0 ? -1.0 : 1.0;                      // the bass moves it too, the left channel's on the left
    push += 2.2 * rim * (specSoft(0.09, 0.0, 1.0) - specSoft(0.09, 0.035, 1.5)) * smoothstep(0.02, 0.10, abs(d.x));
    for(int k = 0; k < 5; k++){                           // dew from the boughs, a drop now and then, each place in its own time
        float every = 2.3 + 0.9 * float(k), t = u_time + 1.7 * float(k), n = floor(t / every);
        vec3 h = hash33(vec3(k, n, 71.0));
        vec2 to = w - vec2(0.0, NEAR) - (0.38 + 0.75 * h.y) * vec2(cos(TAU * h.x), sin(TAU * h.x));
        t -= n * every;
        if(h.z < 0.55 && t < 0.035) push -= 85.0 * bell(length(to) / 0.024);
    }
    push += 3.0 * sq(u_build) * sin(TAU * 8.0 * u_time) * sin(19.0 * w.x + 2.0 * sin(5.0 * w.y)) * sin(21.0 * w.y + 1.7 * sin(4.0 * w.x));     // before a drop it trembles
    vec2 e = abs(u), h = water(c, 58.0, 26.0, 0.50 + 9.0 * smoothstep(0.40, 0.5, max(e.x, e.y)), push);
    a = vec4(h, 0.0, 0.0);
}
#endif

// ------------------------------------------------------------------------------------------------ how it stands
// Where a place of the tree is now: it grows out of the seed's upper rim, its boughs lift with their own notes, the wind goes through it, and
// it turns, slowly.
vec3 living(vec3 p, float f, float along){
    float s = mix(1.0, SIZE, smoothstep(0.02, PIVOT, p.y)), k = along * along * SIZE;
    vec3 q = vec3((p.xz - STEM) * s, p.y > PIVOT ? PIVOT + (p.y - PIVOT) * SIZE : p.y).xzy;
    float lift = specSoft(f, (0.02 + 0.5 * SAP * along) / 4.267, 3.2);
    q.y += k * (0.085 * (lift - 0.35) - 0.040 * u_build + 0.030 * opening());
    vec3 slow = vec3(sin(0.9 * WIND + 1.7 * p.y + 1.1 * p.z), 0.4 * sin(1.3 * WIND + 2.3 * p.x), sin(0.8 * WIND + 1.9 * p.x + 2.0));
    vec3 quick = vec3(sin(3.1 * WIND + 5.0 * p.z + 3.0 * p.y), sin(3.7 * WIND + 6.0 * p.x), sin(2.9 * WIND + 5.0 * p.y));
    q += k * BLOWS * (0.036 * slow + 0.0075 * quick) * (1.0 - 0.7 * u_build);
    q.xz = rot(TURNED) * q.xz + STEM;
    return q;
}
vec3 round_(vec3 n){ return vec3(rot(TURNED) * n.xz, n.y).xzy; }               // the same turn for a direction
// Its place in the picture. W: how far off it is, 1 at the tree.
vec2 lens(vec3 p, out float W){
    W = (EYE - p.z) / EYE;
    return vec2(u_disc.x, WATER + ZOOM * HIGH) + ZOOM * vec2(p.x, p.y - HIGH) / W;
}
float shore(){ return WATER + ZOOM * HIGH; }                                   // the far shore: the horizon

// The lamp the shadows are seen from: the moon, high on the left before the tree.
#define LAMP vec3(-0.4209, 0.7817, 0.4610)
vec4 lampClip(vec3 w){
    vec3 l = LAMP, x = normalize(cross(vec3(0.0, 1.0, 0.0), l)), y = cross(l, x);
    w -= vec3(0.0, 0.68, 0.0);
    return vec4(dot(w, x) / 1.80, dot(w, y) / 1.45, -dot(w, l) / 2.6, 1.0);
}

#ifdef WF_SOLID_VERTEX
in vec4 a_0, a_1, a_2, a_3, a_4;
out vec3 v_w, v_n;
out vec4 v_u;                                              // wood: round it, along it (world), its share of the way, how far short of the growing tip. A petal: along it, across it
flat out vec4 v_id;                                        // kind (0 wood, 1 a blossom, 2 a petal on the air, 3 root), pitch, furrows round it, dice
out float v_lit;                                           // a petal's own light

// A petal of a flower that faces n, at angle `at` round it, `open_` wide: x along it, y across.
void unfold(vec2 q, float at, float open_, vec3 n, out vec3 d, out vec3 face){
    vec3 a = normalize(cross(n, vec3(0.13, 0.31, 0.94))), b = cross(n, a), r = cos(at) * a + sin(at) * b, s = cross(n, r);
    float k = mix(0.30, 1.38, open_), th = k * (0.74 + 0.40 * q.x);
    d = q.x * (r * sin(th) + n * cos(th)) + s * q.y + n * 0.65 * q.y * q.y;
    vec3 dx = r * sin(th) + n * cos(th) + q.x * 0.40 * k * (r * cos(th) - n * sin(th)), dy = s + n * 1.3 * q.y;
    face = normalize(cross(dy, dx));
}
void main(){
    float kind = a_1.w, f = a_2.w;
    vec3 P = vec3(0.0), N = vec3(0.0, 1.0, 0.0);
    bool gone = false;
    v_u = vec4(0.0); v_lit = 0.0; v_id = vec4(kind, f, 0.0, a_3.z);
    if(kind < 0.5 || kind > 2.5){
        bool root = kind > 2.5;
        float along = a_3.x, short_ = (root ? mix(0.50, 1.06, pow(GROWN, 0.6)) : REACH) - along;
        float r = a_0.w * GIRTH * pow(smoothstep(0.0, 0.16, short_), 0.7);
        P = root ? a_0.xyz : living(a_0.xyz, f, along);
        N = root ? a_1.xyz : round_(a_1.xyz);
        if(root && P.y < 0.0) P.xz += 0.020 * min(-P.y, 0.6) * vec2(sin(0.6 * WIND + 5.0 * P.y + P.x), cos(0.5 * WIND + 4.0 * P.x));
        // (wood that has not grown yet has no width; nothing of it may be sent out of the picture, or the triangles between would be drawn there)
        // Old wood is furrowed deeper, and it stands on its roots as on a foot.
        float thick = a_4.x;
        r *= 1.0 + smoothstep(0.020, 0.060, a_0.w) * 0.16 * sin(TAU * 5.0 * a_3.z + 9.0 * a_3.y);
        if(!root) r *= 1.0 + 0.55 * exp(-max(a_0.y - 0.20, 0.0) / 0.10) * smoothstep(0.03, 0.06, a_0.w);
        P += N * r;
        v_u = vec4(a_3.z, a_3.y, along, short_);
        v_id = vec4(kind, f, clamp(floor(thick * 190.0), 3.0, 17.0), fract(a_3.w * 0.618));
    } else if(kind < 1.5){
        float along = a_3.x, born = a_3.y, open0 = smoothstep(0.0, 0.007, GROWN - born);
        gone = open0 <= 0.0;
        float note = textureLod(u_memory, vec2(f, born), 0.0).r, worth = smoothstep(0.10, 0.85, note), lag = 0.02 + 0.10 * a_3.z;
        float live = specSoft(f, lag / 4.267, 1.0), hit = sat(live - specSoft(f, (lag + 0.07) / 4.267, 1.0));
        float open_ = sat(0.34 + 0.30 * u_energy + 0.45 * opening() + 0.30 * live - 0.85 * u_build);
        float size = (0.0100 + 0.0135 * worth) * (0.72 + 0.56 * a_3.w) * open0 * mix(0.74, 1.0, SIZE) * (0.86 + 0.14 * open_ + 0.12 * opening());
        vec3 n = round_(a_2.xyz) + 0.16 * BLOWS * vec3(sin(3.1 * WIND + 40.0 * a_3.z), 0.0, cos(2.7 * WIND + 50.0 * a_3.w)), d;
        unfold(a_1.xy, a_1.z + TAU * a_3.z, open_, normalize(n), d, N);
        P = living(a_0.xyz, f, along) + size * d;
        float then = bell((born - GROWN) / 0.006), again = bell((born - replay()) / 0.040) * step(20.0, u_dur);
        vec3 in_ = (a_0.xyz - vec3(0.0, 0.72, 0.0)) / vec3(1.10, 0.52, 0.85);
        v_u = vec4(a_1.xy, along, smoothstep(0.25, 1.05, length(in_) + 0.25 * in_.y));                       // how open to the sky it hangs
        v_lit = (0.16 * live * live * live + 1.05 * hit) * (0.35 + 0.65 * worth) + 0.75 * climbing(along) + 0.55 * then + 1.2 * again + (0.04 + 0.16 * worth * (0.4 + 0.6 * live)) * opening();
        v_lit *= 1.0 - 0.6 * u_build;
    } else {
        // One that has let go: it tumbles down, lies on the water and drifts; in a drop many are thrown out and whirled round the tree first.
        float id = a_0.w, storm = step(0.5, id), life = 11.0 + 6.0 * a_3.z, t = u_time / life + a_3.w, turn = storm > 0.5 ? 0.0 : floor(t);
        vec3 h = hash33(vec3(id * 9973.0, turn, 72.0));
        float age = storm > 0.5 ? u_drop_age - 0.35 * h.x : (t - turn) * life, last = storm > 0.5 ? 10.0 : life;
        float amount = storm > 0.5 ? step(0.0, age) * step(u_drop_age, 11.0) : smoothstep(0.0, 0.05, 0.10 + 0.26 * u_energy + 0.20 * u_drop - h.x);
        amount *= smoothstep(0.0, 0.5, age) * smoothstep(last, last - 2.0, age);
        gone = amount <= 0.0 || a_3.x > REACH || a_3.y > GROWN;
        vec3 from = living(a_0.xyz, f, a_3.x), away = normalize(from - vec3(0.0, 0.45, 0.0) + 1e-4);
        P = from + storm * away * (1.0 - exp(-1.9 * age)) * (0.22 + 0.60 * h.z);
        P.xz = rot(storm * -1.1 * (1.0 - exp(-0.55 * age)) * (0.5 + h.y)) * P.xz;
        P += vec3(0.055 * age + 0.045 * sin(1.35 * age + TAU * h.x), 0.0, 0.05 * cos(1.1 * age + TAU * h.y)) * (0.4 + 0.5 * BLOWS);
        float sinks = (0.075 + 0.045 * h.y) * max(age - 0.6 * storm, 0.0), y = P.y - sinks, afloat = smoothstep(0.035, -0.02, y);
        P.y = max(y, 0.004);
        vec3 n = normalize(mix(vec3(sin(2.3 * age + TAU * h.x), 0.75 * sin(1.3 * age + TAU * h.z), cos(1.9 * age + TAU * h.y)), vec3(0.06, 1.0, 0.10), afloat)), d;
        unfold(a_1.xy, TAU * a_1.z + 0.35 * age * (1.0 - afloat), 0.80 + 0.2 * afloat, n, d, N);
        P += 0.0185 * (0.75 + 0.5 * h.z) * amount * d;
        v_u = vec4(a_1.xy, a_3.x, 0.8);
        v_lit = 0.10 * storm * exp(-0.9 * max(age, 0.0)) + 0.05 * specSoft(f, 0.02, 1.0);
    }
#ifdef WF_SHADE
    gl_Position = gone ? vec4(2.0, 2.0, 2.0, 1.0) : lampClip(P);
#else
    v_w = P;
    v_n = N;
    float W;
    vec2 xy = lens(P, W);
    gl_Position = gone ? vec4(2.0, 2.0, 2.0, 1.0) : vec4((xy * u_res.y - 2.0 * u_jitter) / u_res * W, 1.10526 * W - 0.210526, W);
#endif
}
#endif

#ifdef WF_SOLID_FRAGMENT
in vec3 v_w, v_n;
in vec4 v_u;
flat in vec4 v_id;
in float v_lit;
layout(location = 0) out vec4 o_light;
layout(location = 1) out vec4 o_more;                      // how far off it is (1 at the tree), its height over the water, whether it is a petal

float shaded(vec3 w, vec3 n){                              // how much of the moon gets here
    vec3 l = lampClip(w + 0.010 * n).xyz * 0.5 + 0.5;
    if(max(abs(l.x - 0.5), abs(l.y - 0.5)) > 0.49) return 1.0;
    float a = ign(gl_FragCoord.xy) * TAU, s = 0.0;
    for(int i = 0; i < 8; ++i){
        float r = 0.0042 * sqrt((float(i) + 0.5) / 8.0), t = a + 2.39996 * float(i);
        s += texture(u_shade, vec3(l.xy + r * vec2(cos(t), sin(t)), l.z - 0.0022));
    }
    return s / 8.0;
}
void main(){
    vec3 P = v_w, V = normalize(vec3(0.0, HIGH, EYE) - P), N = normalize(v_n), toSeed = vec3(0.0, FLOATS, NEAR + 0.05) - P;
    float kind = v_id.x, f = v_id.y, far2 = dot(toSeed, toSeed), W = (EYE - P.z) / EYE, sh = shaded(P, N);
    toSeed /= sqrt(far2);
    float seed = beating() / (1.0 + 7.5 * far2);
    vec3 col, colour = ink(f);
    float back = 0.5 + 0.8 * u_energy + 0.5 * opening();                       // the lit mist behind the tree
    if(kind < 0.5 || kind > 2.5){
        // ---- bark: long plates with cracks between them, that run into each other and break across, and the light is in the cracks
        vec2 round2 = vec2(cos(TAU * v_u.x), sin(TAU * v_u.x));
        float dice = 9.0 * v_id.w, slow = tnoise(vec3(round2 * 0.42, 3.3 * v_u.y + dice)), fine = tnoise(vec3(round2 * 1.7, 15.0 * v_u.y + dice)), dust = tnoise(vec3(round2 * 5.0, 52.0 * v_u.y));
        float s = v_u.x * v_id.z + 2.2 * (slow - 0.5) + 0.50 * (fine - 0.5), wide = fwidth(s), t = (9.0 + 9.0 * hash11(floor(s) + 91.0)) * v_u.y + 5.0 * hash11(floor(s) + 40.0 * v_id.w) + 2.6 * fine;
        float e = 2.0 * abs(fract(s) - 0.5), e2 = 2.0 * abs(fract(t) - 0.5), near = smoothstep(0.42, 0.14, wide);
        float crack = max(smoothstep(0.58 + 0.25 * (slow - 0.5), 1.0, e), 0.55 * smoothstep(0.84, 1.0, e2) * smoothstep(0.15, 0.60, e) * smoothstep(0.45, 0.60, dust));
        crack = mix(0.30, crack, near);
        float high = (1.0 - crack) * (0.75 + 0.35 * fine) + 0.16 * dust * near;
        // the relief, from how the height changes from pixel to pixel
        vec3 px = dFdx(P), py = dFdy(P), r1 = cross(py, N), r2 = cross(N, px);
        float det = dot(px, r1);
        vec3 n = normalize(abs(det) * N - 0.0085 * near * sign(det) * (dFdx(high) * r1 + dFdy(high) * r2) + 1e-12 * N);
        vec3 skin = mix(vec3(0.9), dye(mix(C_LOW, C_MID, 0.3)), 0.62) * 0.066 * (0.55 + 0.75 * fine) * (1.0 - 0.75 * crack);
        float rim = pow(1.0 - sat(dot(n, V)), 3.0);
        col = skin * (moon() * (1.10 * sat(dot(n, LAMP)) * sh + 0.10 + 0.08 * n.y) + warm() * (kind > 2.5 ? 2.1 : 6.0) * seed * sat(0.82 * dot(n, toSeed) + 0.18));
        col += mix(ink(0.45), moon(), 0.4) * 0.085 * rim * back * (1.0 - 0.6 * crack);
        // the light in it: a glow that never goes out, the notes on their way, a drop's, a build's
        float along = v_u.z, notes = sap(f, along);
        float lit = (0.055 + 0.050 * u_energy) + (1.15 + 0.55 * u_energy + 0.7 * opening()) * notes + 1.5 * climbing(along);
        lit *= 1.0 - 0.80 * u_build * smoothstep(0.1, 0.7, along);
        lit += 1.4 * homeward(along, v_id.w);
        float cut = mix(0.62, 3.1 * crack * crack * crack + 0.05, near) * (kind > 2.5 ? 0.75 : 1.0);
        col += colour * lit * cut * (1.0 + 0.4 * smoothstep(0.0, 1.0, along));
        col += mix(colour, vec3(1.0), 0.3) * 0.35 * bell(v_u.w / 0.035) * (0.4 + u_level);                                    // where it grows
        if(P.y < 0.0){                                                          // the roots under water burn in the dark of it
            float deep = exp(P.y / 0.55);
            col = mix(ink(0.10), ink(0.02), 0.5) * (0.05 + 0.10 * u_bass + 1.8 * sap(0.08, along) + 1.2 * climbing(along)) * deep * (0.35 + 0.65 * sat(dot(n, V)));
        }
    } else {
        // ---- a petal: thin, so what falls on its other side shines through
        if(dot(N, V) < 0.0) N = -N;
        float x = v_u.x, y = v_u.y, vein = 2.0 * abs(fract(11.0 * y / (0.35 + x)) - 0.5), fw = fwidth(11.0 * y / (0.35 + x));
        vec3 pale = mix(dye(C_HOT), vec3(1.0), 0.40), skin = mix(colour, pale, 0.46 + 0.28 * v_id.w + 0.12 * x);
        skin = mix(skin, colour * 0.8, 0.65 * smoothstep(0.50, 0.05, x)) * (1.0 - 0.16 * smoothstep(0.55, 1.0, vein) * smoothstep(0.9, 0.3, fw));
        float m = dot(N, LAMP), s = dot(N, toSeed);
        float over = (0.75 * sat(0.75 * m + 0.25) + 0.42 * sat(-m)) * sh, under = 0.8 * sat(s) + 0.55 * sat(-s) + 0.10;
        float free = mix(0.22, 1.0, v_u.w);
        col = skin * (moon() * (0.33 * over + 0.028) * free + warm() * 1.35 * seed * under * mix(0.6, 1.0, free) + mix(ink(0.45), moon(), 0.5) * 0.030 * back * free);
        col += mix(skin, mix(colour, pale, 0.5), 0.55) * v_lit * (0.50 + 0.55 * x);
    }
    o_light = vec4(clamp(col, 0.0, 12.0), 1.0);
    o_more = vec4(W, P.y, kind > 0.5 && kind < 2.5 ? 1.0 : 0.0, 1.0);
}
#endif

#if !defined(WF_SOLID_VERTEX) && !defined(WF_SOLID_FRAGMENT) && !defined(WF_VERTEX) && !defined(WF_SIM)
// ------------------------------------------------------------------------------------------------ the night
// The sky takes the cover's own light, far out of focus, brightest over the water behind the crown. A song's own fit and brightness of the
// cover hold here too. Without a cover the look's colours stand in for it.
vec3 dusk(vec2 p, float h){
    float asp = u_res.x / u_res.y, side = mix(asp, 1.0, u_cover_fit) * 1.06, open_ = sat(0.25 + 0.75 * u_energy + 0.30 * u_drop);
    vec2 c = p - 0.012 * vec2(sin(0.031 * u_time + 4.0 * u_seed), cos(0.023 * u_time + 9.0 * u_seed));
    // (so far out of focus that nothing in it keeps a shape: at 5.6 an eclipse's moon stood behind the trunk as a dark square)
    vec3 art = art_cap(art_soft(c / (2.0 * side) + 0.5, 7.1) * art_gain(0.018), 0.055);
    vec3 col = mix(mix(dye(C_MID), dye(C_HI), smoothstep(-0.9, 0.9, p.x + 0.6 * p.y)) * 0.018, art, u_has_art);
    col = mix(vec3(luma(col)), col, 0.86);
    col *= 0.095 / (0.095 + max(col.r, max(col.g, col.b)));
    vec2 e = vec2(p.x, p.y - 0.10) / vec2(1.75, 0.90);
    float m = exp(-1.2 * sq(dot(e, e))) * mix(1.0, smoothstep(side * 1.15, side * 0.45, abs(p.x)), u_cover_fit);
    return col * m * (0.50 + 0.50 * open_) * (1.0 - 0.35 * u_build) * (1.0 - 0.18 * u_drop) * mix(1.0, 1.25, exp(-h / 0.30));
}
// Everything beyond the lake, at p; h: how high over the far shore. soft: in the water's mirror, without its finest things.
vec3 night(vec2 p, float h, float soft){
    float e = u_energy, open_ = opening(), px = 2.0 / u_res.y;
    vec3 deep = mix(dye(C_LOW), dye(C_MID), 0.35);
    vec3 col = C_BG * 0.10 + deep * (0.008 + 0.026 * exp(-h / 0.30)) * (0.6 + 0.5 * e) + dusk(p, h);
    // thin cloud, lit from under
    float cloud = fbm(vec2(1.1 * p.x + 0.010 * u_clock, 3.0 * p.y - 0.006 * u_clock) + 9.0 * u_seed), wisps = fbm(vec2(2.6 * p.x - 0.014 * u_clock + 3.0 * cloud, 7.0 * p.y) + 4.0);
    col *= 0.55 + 0.95 * cloud * (0.55 + 0.9 * wisps);
    if(soft < 0.5) col += vec3(0.85, 0.92, 1.0) * (stars(p + vec2(0.0021 * u_time, 0.0), 9.0) + 0.6 * stars(p + 4.0 + vec2(0.0013 * u_time, 0.0), 17.0)) * 0.24 * smoothstep(0.10, 0.7, h) * (1.0 - 0.7 * cloud);
    // the air the crown stands in: lit mist, so that the boughs stand dark before it
    vec2 c = (p - vec2(0.0, WATER + ZOOM * (PIVOT + 0.58 * SIZE))) / (ZOOM * SIZE * vec2(1.25, 0.60));
    float halo = exp(-1.15 * dot(c, c));
    col += mix(ink(0.40), mix(ink(0.75), moon(), 0.3), sat(0.5 + 0.6 * c.y)) * halo * (0.026 + 0.036 * e + 0.030 * open_) * (1.0 - 0.55 * u_build) * (0.65 + 0.7 * wisps);
    // the far shore: hills, and woods on them, each farther one paler
    if(h < 0.24){
        float x = p.x / ZOOM + 11.0 * u_seed;
        for(int i = 0; i < 3; ++i){
            float k = float(i), top = (0.150 - 0.052 * k) * (0.30 + fbm(vec2((1.1 + 0.8 * k) * x + 7.0 * k, 3.0 + 5.0 * k))) - 0.030;
            float trees = (0.020 - 0.003 * k) * (0.4 + 0.6 * vnoise(vec2((70.0 + 40.0 * k) * x, 2.0 + k))) * (0.3 + vnoise(vec2(9.0 * x, 8.0 + k)));
            float in_ = smoothstep(px * (1.0 + 3.0 * soft), -px * (1.0 + 3.0 * soft), h - ZOOM * (top + trees));
            vec3 air = mix(deep, ink(0.45), 0.4) * (0.030 - 0.010 * k) * (0.6 + 0.6 * e + 0.5 * open_) * mix(0.35, 1.0, exp(-h / 0.05));
            col = mix(col, col * (0.34 - 0.08 * k) + air, in_);
        }
    }
    float mist = exp(-h / 0.050);
    return col + mix(deep, ink(0.35), 0.4) * mist * (0.35 + 0.9 * fbm(vec2(2.0 * p.x - 0.020 * u_clock, 9.0 * h + 2.0))) * (0.022 + 0.026 * e + 0.012 * open_);
}

// ------------------------------------------------------------------------------------------------ the lake
float smoothWave(float at, bool right){                                        // the sound wave at `at` of its 43 ms, without its hiss
    float s = 0.0;
    for(int i = -5; i <= 5; ++i){ vec2 w = wave(clamp(at + 0.0045 * float(i), 0.0, 1.0)); s += (right ? w.g : w.r) * (6.0 - abs(float(i))); }
    return s / 36.0;
}
// How the water stands at w (x, z), `fine`: how much of it a pixel holds along z. A kick's swell runs out from the seed, the sound wave
// itself rides on it as rings, and there is always a little wind.
float rings(float r, bool right){ return smoothWave(0.5 + 0.40 * (r - SEED) / 1.1, right) * smoothstep(0.0, 0.10, r - SEED) * exp(-2.6 * max(r - SEED, 0.0)) * (0.35 + 0.65 * sat(u_loud)); }
vec2 slopes(vec2 w, float fine, out float crest){
    vec2 d = w - vec2(0.0, NEAR), dir = d / max(length(d), 1e-3);
    float r = length(d), e = 0.012 + 0.5 * fine;
    bool right = d.x > 0.0;
    float small = (rings(r + e, right) - rings(r - e, right)) / (2.0 * e);
    vec4 deep = swell((w - AMID) / POND + 0.5);           // the water itself (sim.glsl)
    crest = 7.0 * max(deep.x, 0.0) + 0.6 * abs(rings(r, right));
    vec2 s = clamp(0.55 * deep.yz / POND, -0.16, 0.16) * smoothstep(0.16, 0.03, fine) + dir * 0.017 * small * smoothstep(0.10, 0.02, fine);
    float t = 0.22 * u_clock, blow = 0.35 + 0.65 * BLOWS;
    vec3 a = vec3(w * vec2(2.1, 3.4) + t, 0.4 * t), b = vec3(w * vec2(6.0, 10.0) - 1.7 * t, 1.1 * t);
    s += blow * 0.020 * (vec2(tnoise(a), tnoise(a + 5.3)) - 0.5) * smoothstep(0.5, 0.1, 1.2 * fine);
    s += blow * 0.030 * (vec2(tnoise(b), tnoise(b + 3.7)) - 0.5) * smoothstep(0.5, 0.08, 3.5 * fine);
    return s;
}
// What stands over the water at a place of the picture, turned over in it. off: where the ripples throw it.
vec4 mirrored(vec2 p, vec2 off, float lod){
    float W = 1.0;
    vec2 q = p;
    for(int i = 0; i < 2; ++i){                                                // what is nearer meets the water lower in the picture
        q = vec2(p.x, 2.0 * (shore() - ZOOM * HIGH / W) - p.y) + off;
        vec4 z = textureLod(u_solid_z, q * vec2(u_res.y / u_res.x, 1.0) * 0.5 + 0.5, lod + 1.0);
        if(z.a > 0.05 && z.y / z.a > 0.0) W = clamp(z.x / z.a, 0.75, 1.25);
    }
    vec2 uv = q * vec2(u_res.y / u_res.x, 1.0) * 0.5 + 0.5;
    if(uv.y > 1.0 || uv.y < 0.0) return vec4(0.0);
    vec4 z = textureLod(u_solid_z, uv, lod);
    return textureLod(u_solid, uv, lod) * smoothstep(-0.01, 0.01, z.a > 0.01 ? z.y / z.a : 0.0) * smoothstep(1.0, 0.94, uv.y);
}
vec3 lake(vec2 p){
    float under = max(shore() - p.y, 0.002), k = under / (ZOOM * HIGH), z = EYE - EYE / k, px = 2.0 / u_res.y;
    vec2 w = vec2(p.x / (ZOOM * k), z);
    float fine = px * EYE / (k * k * ZOOM * HIGH), crest;                       // how much of z a pixel holds
    vec2 s = slopes(w, fine, crest);
    vec3 view = normalize(vec3(-w.x, HIGH, EYE - z));
    float mirror = mix(0.05, 1.0, pow(1.0 - sat(view.y - 1.5 * s.y), 5.0));
    vec2 off = vec2(-2.2 * s.x, 5.0 * s.y) * ZOOM / max(1.0, 0.8 * k);
    // the sky in it, then the tree, then the seed
    float h = under + off.y;
    vec3 seen = night(vec2(p.x + off.x, shore() + h), max(h, 0.0), 1.0);
    vec4 tree = mirrored(p, off, 1.2 + 0.8 * smoothstep(0.2, 1.4, k));
    seen = seen * (1.0 - tree.a) + tree.rgb;
    vec2 q = vec2(p.x, 2.0 * (shore() - ZOOM * HIGH * EYE / (EYE - NEAR)) - p.y) + off - u_disc.xy;
    float r = length(q), R = u_disc.z, soft = 0.012 + 3.0 * px;
    seen = mix(seen, disc_art(u_disc.xy + q * min(1.0, 0.98 * R / max(r, 1e-3))) * 1.15, smoothstep(R + soft, R - soft, r));
    seen += warm() * beating() * (0.55 * exp(-max(r - R, 0.0) / 0.035) * smoothstep(R - soft, R + soft, r) + 0.10 * exp(-max(r - R, 0.0) / 0.20));
    // the seed's light lies on every ripple that leans the right way
    vec3 n = normalize(vec3(-s.x, 1.0, -s.y)), at = vec3(w.x, 0.0, z), toSeed = normalize(vec3(0.0, FLOATS, NEAR) - at), ray_ = reflect(-view, n);
    float away = length(w - vec2(0.0, NEAR));
    seen += warm() * beating() * 1.6 * pow(sat(dot(ray_, toSeed)), 90.0) / (1.0 + 5.0 * away * away);
    seen += mix(ink(0.12), warm(), 0.35) * crest * (0.35 + 0.9 * u_level) * exp(-1.3 * away) * 0.55;
    // through it: the dark, the seed's glow in it, the roots
    vec2 uv = (p + 0.35 * off) * vec2(u_res.y / u_res.x, 1.0) * 0.5 + 0.5;
    vec4 rz = textureLod(u_solid_z, uv, 0.6), root = textureLod(u_solid, uv, 0.6) * smoothstep(0.004, -0.004, rz.a > 0.01 ? rz.y / rz.a : 0.0);
    float below = length((p - u_disc.xy) * vec2(0.75, 1.0)) / ZOOM;
    vec3 through = C_BG * 0.05 + mix(dye(C_LOW), ink(0.08), 0.5) * (0.010 + (0.030 + 0.075 * u_bass) * exp(-2.4 * max(below - SEED, 0.0)));
    through = through * (1.0 - 0.8 * root.a) + root.rgb * (0.8 + 0.5 * u_bass);
    vec3 col = mix(through, seen, mirror);
    // mist drifts over it, thickest at the far shore
    float veil = exp(-under / 0.075) * (0.45 + 0.9 * fbm(vec2(1.7 * w.x + 0.03 * u_clock, 0.6 * z)));
    return mix(col, mix(dye(C_LOW), ink(0.35), 0.45) * (0.028 + 0.030 * u_energy + 0.012 * opening()), 0.75 * sat(veil));
}

vec4 scene(vec2 p, vec2 uv){
    float px = 2.0 / u_res.y, h = p.y - shore();
    vec3 col = h > 0.0 ? night(p, h, 0.0) : lake(p);
    col = mix(col, h > 0.0 ? lake(vec2(p.x, shore() - 0.002)) : col, smoothstep(px, 0.0, abs(h)) * 0.5);

    // light between the boughs: from the seed outward, as far as nothing stands in its way
    vec2 to = u_disc.xy + vec2(0.0, 0.7 * u_disc.z) - p;
    float far = length(to), beam = 1.0;
    if(p.y > u_disc.y && far > 0.02){
        float turn = ign(gl_FragCoord.xy);
        for(int i = 0; i < 12; ++i){
            vec2 q = (p + to * (float(i) + turn) / 13.0) * vec2(u_res.y / u_res.x, 1.0) * 0.5 + 0.5;
            beam *= 1.0 - 0.34 * textureLod(u_solid, q, 2.6).a;
        }
        float fan = 0.55 + 0.9 * vnoise(vec2(atan(to.x, -to.y) * 9.0, 0.35 * u_clock)) * vnoise(vec2(atan(to.x, -to.y) * 23.0 + 7.0, 0.5 * u_clock));
        col += mix(warm(), ink(0.5), sat(far)) * beam * fan * exp(-1.9 * far / ZOOM) * (0.030 + 0.045 * u_bass + 0.13 * opening() + 0.30 * sq(u_impact) + 0.05 * u_kick * u_big) * (1.0 - 0.5 * u_build);
    }

    // the tree
    vec4 s = texelFetch(u_solid, ivec2(gl_FragCoord.xy), 0), z = texelFetch(u_solid_z, ivec2(gl_FragCoord.xy), 0);
    float over = z.a > 0.0 ? smoothstep(-0.004, 0.002, z.y / z.a) : 0.0;        // what is under water was seen through it
    col = col * (1.0 - s.a * over) + s.rgb * over;

    // the seed: a rim of light, and its glow on the air
    vec2 q = p - u_disc.xy;
    float r = length(q), R = u_disc.z, away = max(r - R, 0.0) / ZOOM, b = beating();
    float before = s.a * over * smoothstep(0.0, 0.012, (EYE - NEAR) / EYE - (z.a > 0.0 ? z.x / z.a : 9.0));               // what stands before it: the roots that hold it
    col += warm() * (0.40 * exp(-away / 0.014) + 0.070 * exp(-away / 0.070) + 0.028 * exp(-away / 0.26)) * b * mix(1.0, 0.20, before) * smoothstep(-0.02, 0.02, p.y - WATER + 0.10);
    // how far off what stands here is, and how sharp: the tree is in focus, the near water and the far shore are not quite
    float wood = z.a > 0.5 ? z.x / z.a : 1e3, k = h < 0.0 ? ZOOM * HIGH / max(-h, 1e-4) : 1e3;
    wf_depth = over > 0.5 ? min(wood, k) : k;
    wf_blur = s.a * over > 0.5 ? 0.0 : clamp(defocus(min(k, 60.0), 1.0, 0.0065), -0.018, 0.0045);
    return vec4(max(col, 0.0), 1.0 - before);
}
#endif

#ifdef WF_VERTEX
// ------------------------------------------------------------------------------------------------ what is only light
const int WIDE = 64, PATHS = 192, BLOOMS = 5200;           // u_table (heartwood.rs)
const int RUN = PATHS * 48, HEARTS = RUN + 2 * BLOOMS, BUD = HEARTS + 48, GLINTS = BUD + 2400;       // the rest: fireflies

vec4 way(int k, float x){                                  // path k from the seed to its twig's end, x 0..1; w: the share of the way
    float t = sat(x) * float(WIDE - 1);
    int i = min(int(t), WIDE - 2);
    return mix(texelFetch(u_table, ivec2(i, k), 0), texelFetch(u_table, ivec2(i + 1, k), 0), t - float(i));
}
bool hidden(vec2 p, float W){                              // does wood or a petal stand before it?
    vec2 uv = p * vec2(u_res.y / u_res.x, 1.0) * 0.5 + 0.5;
    vec4 z = textureLod(u_solid_z, uv, 0.0);
    return z.a > 0.5 && z.x / z.a < W - 0.006;
}
// How the swell throws what is mirrored at a place of the water, in the picture.
vec2 shaken(vec2 w){
    float t = 0.22 * u_clock;
    vec2 at = (w - AMID) / POND + 0.5, e = vec2(0.0, 1.5 * u_sim_size.w);
    float s = clamp((held(at + e).x - held(at - e).x) / (2.0 * e.y * POND.y), -0.08, 0.08);
    return ZOOM * vec2(0.010 * (tnoise(vec3(w * vec2(2.1, 3.4) + t, 0.4 * t)) - 0.5), 1.1 * s + 0.05 * (tnoise(vec3(w * vec2(6.0, 10.0) - 1.7 * t, 1.1 * t)) - 0.5));
}
bool behindSeed(vec2 p, float W){ return length(p - u_disc.xy) < u_disc.z && W > (EYE - NEAR) / EYE; }

void particle(int id, out vec2 p, out float radius, out vec3 light){
    float W;
    p = vec2(9.0); radius = 0.0; light = vec3(0.0);
    if(id < RUN){
        // Sap: sparks that run along with the notes, a little off the wood.
        int k = id / 48;
        vec3 h = hash33(vec3(id, 5, 17));
        vec4 end = way(k, 1.0), q = way(k, fract(h.x + u_time / (SAP * end.w)));
        if(q.w > REACH - 0.05 || q.w < 0.18) return;
        float f = pitch(q.y), s = sap(f, q.w) + 0.9 * climbing(q.w);
        vec3 P = living(q.xyz + 0.012 * (hash33(vec3(id, 9, 18)) - 0.5), f, q.w);
        p = lens(P, W);
        wf_depth = W - 0.006; wf_soft = 0.004;
        if(s < 0.02 || behindSeed(p, W)) return;
        radius = ZOOM * (0.0011 + 0.0011 * h.y) / W;
        light = mix(ink(f), vec3(1.0), 0.45) * 1.25 * s * (0.4 + 0.6 * h.z) * (1.0 - 0.7 * u_build);
    } else if(id < HEARTS){
        // The hearts of the blossoms: each lights up with its own note. The second half is the same in the water.
        int b = (id - RUN) % BLOOMS;
        bool water = id - RUN >= BLOOMS;
        vec4 c = texelFetch(u_table, ivec2(2 * b % WIDE, PATHS + 2 * b / WIDE), 0), d = texelFetch(u_table, ivec2(2 * b % WIDE + 1, PATHS + 2 * b / WIDE), 0);
        float born = d.x, f = d.y;
        if(born > GROWN) return;
        float lag = 0.02 + 0.10 * d.z, live = specSoft(f, lag / 4.267, 1.0), hit = sat(live - specSoft(f, (lag + 0.07) / 4.267, 1.0));
        float worth = smoothstep(0.10, 0.85, textureLod(u_memory, vec2(f, born), 0.0).r);
        float lit = (0.030 + 0.10 * live * live * live + 0.95 * hit) * (0.3 + 0.7 * worth) + 0.6 * climbing(c.w) + 0.8 * bell((born - GROWN) / 0.006) + 1.1 * bell((born - replay()) / 0.040) * step(20.0, u_dur);
        vec3 P = living(c.xyz, f, c.w) + round_(vec3(0.0, 0.004, 0.0));
        if(water){
            P.y = -P.y;
            p = lens(P, W);
            p += shaken(vec2(P.x, P.z + 0.6));
            lit *= 0.32;
            if(p.y > WATER || length(p - u_disc.xy) < u_disc.z) return;
        } else {
            p = lens(P, W);
            if(behindSeed(p, W)) return;
        }
        radius = ZOOM * (0.0030 + 0.0020 * worth) / W;
        light = mix(ink(f), mix(dye(C_HOT), vec3(1.0), 0.4), 0.65) * lit * 0.62 * (1.0 - 0.65 * u_build);
        if(hidden(p, W - 0.004)) light *= water ? 0.0 : 0.35;                       // a petal before it glows
    } else if(id < BUD){
        // How far the song is: one light climbs from the seed at the first note to the top of the crown at the last, its trail after it.
        float back = float(id - HEARTS) / 47.0, x = mix(0.20, 0.97, progress()) * min(REACH / way(0, 1.0).w, 1.0);
        vec4 q = way(0, x - 0.10 * back * back);
        p = lens(living(q.xyz, pitch(q.y), q.w), W);
        float glint = 0.80 + 0.20 * sin(2.1 * u_time) * sin(1.3 * u_time + 1.0);
        radius = ZOOM * (back == 0.0 ? 0.0090 : 0.0026 * (1.0 - 0.6 * back)) / W;
        light = mix(dye(C_HOT), vec3(1.0), 0.45) * glint * (back == 0.0 ? 0.65 : 0.55 * sq(1.0 - back));
    } else if(id < GLINTS){
        // Glints: the seed's light on the ripples round it.
        vec3 h = hash33(vec3(id, 3, 23));
        float t = u_time * (0.5 + 0.7 * h.z) + h.x * 9.0, a = TAU * h.x + 0.05 * floor(t), r = SEED * 0.9 + 1.7 * h.y * h.y;
        vec2 w = vec2(0.0, NEAR) + r * vec2(cos(a), sin(a));
        float age = max(r - SEED, 0.0) / 0.62, on = sat(9.0 * held((w - AMID) / POND + 0.5).x);
        p = lens(vec3(w.x, 0.001, w.y), W);
        wf_depth = W - 0.006; wf_soft = 0.004;
        if(length(p - u_disc.xy) < u_disc.z) return;
        radius = ZOOM * 0.0012 / W;
        light = warm() * (0.10 * beating() + 1.6 * on * u_big) * sq(sq(sin(PI * fract(t)))) * exp(-1.5 * r) * smoothstep(-0.35, 0.5, cos(a - 0.5 * PI) + 0.5);
    } else {
        // Fireflies, over the water and in the crown.
        vec3 h = hash33(vec3(id, 9, 81)), g = hash33(vec3(id, 10, 82));
        float t = 0.05 * u_clock;
        vec3 q = vec3((h.x * 2.0 - 1.0) * 1.9, 0.03 + 1.05 * h.y * h.y, (h.z * 2.0 - 1.0) * 1.5);
        q += 0.10 * vec3(sin(t * (5.0 + 7.0 * g.x) + TAU * g.y), 0.6 * sin(t * (4.0 + 6.0 * g.y) + TAU * g.z), cos(t * (5.0 + 5.0 * g.z) + TAU * g.x));
        p = lens(q, W);
        wf_depth = W - 0.006; wf_soft = 0.004;
        wf_blur = defocus(W, 1.0, 0.026);
        if(behindSeed(p, W)) return;
        float blink = sq(sq(sat(0.35 + 0.75 * sin(u_time * (0.5 + 0.8 * g.z) + TAU * g.x))));
        radius = ZOOM * 0.0017 / W;
        light = mix(warm(), dye(C_HOT), 0.4) * blink * (0.05 + 0.16 * u_energy + 0.3 * sq(specSoft(0.55 + 0.4 * g.y, 0.3 * h.x / 4.267, 2.0))) * (1.0 - 0.5 * u_build);
    }
}
#endif
