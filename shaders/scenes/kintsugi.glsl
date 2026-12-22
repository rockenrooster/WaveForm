/* meta
{"title": "Kintsugi", "family": "channel", "roles": ["main"], "energy": 2, "mood": [0.82, 0.50], "demo_palette": "static",
 "disc_art": "emblem", "disc_meter": true, "disc": [0.0, 0.0, 0.30], "rings": ["none"], "solid": "kintsugi", "particles": 708608,
 "hit_soft": 0.3, "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.0, "rim": 0.0, "pulse": 1.0},
 "post": {"bloom": 0.70, "threshold": 0.95, "vignette": 0.45, "ca": 0.35, "grain": 0.55, "punch": 0.25, "flash": 0.06}}
*/
// Kintsugi: the Japanese art of mending broken pottery with gold, so that the break becomes the finest thing about it.
//
// The song's cover is a sheet of black lacquer with the badge set in it, and the music breaks it. Cracks run out from the
// badge as the song goes on, each filled with gold as it runs. In a groove the plates between them stand ajar: every kick
// goes out through the sheet as a wave that lifts and tilts them, and light gets out between. A build-up presses on the sheet
// from behind until it bulges, and hammers on it with its snares. The drop blows it apart. The pieces drift round the badge
// like a slow wheel, still tied to each other by threads of gold, and are broken finer the longer it goes on. Out there light
// is quick and matter is heavy: a kick runs out through them as a ring of light, and they only rise and sink in its swell.
// When it is over the wheel has come full round, and they settle home one after another from the badge outward, molten gold
// running in behind them. A sheet that has been through more has more gold in it: at the end of the song it is whole again
// and covered in it. The badge is the one thing that never breaks.
//
// What the notes do: round the badge stands a ring of 96 slivers of the same lacquer, each a band's own (bass at the top, the
// same left and right), pushed out by a beam of light as far as its band is loud. Behind them the plates hear the same
// spectrum a moment later the farther out they are, and every seam carries its direction's notes outward as a glow.
//
// The song's clock is the badge's setting, a thin ring that is gilded once round, from the top, by the end of the song.
//
// How it is made: the pieces are solids (meta "solid", gl.Solid, docs/SCENES.md 1d). stviz/kintsugi.py breaks the sheet, once
// a seed, and works out what the song does to it, once a song (u_state). In this file: how a piece lies at any moment
// (poseOf: laid out so that no two can ever meet), what lacquer, gold and the broken sides look like (the WF_SOLID_FRAGMENT stage), the light behind and the lens
// (scene), and the gold too fine to be solid: threads, sparks, dust (the WF_VERTEX stage).
#define REST 0.30
#define EYE 3.6
#define COLLAR 0.362
#define MEND 1.7                                                           // units a second: how fast the mending runs out from the badge (kintsugi.py)

float sq(float x){ return x * x; }
float bell(float x){ return exp(-x * x); }
float unitK(){ return u_disc0 / REST; }

// ------------------------------------------------------------------------------------------- what the song has done
// (kintsugi.timeline. Cracks and short cracks run so far; plates ajar, blown apart; seconds since the last mending, how many
// there have been; the pressure of a build-up; how far the burst has turned; how lit the heart is, a kick on top; the slow
// swell of the music; shards let go, and how many plates broken up; the camera; how far out a drop has thrown the pieces,
// seconds since the first set off home, how long each takes.)
#define CRACKS  u_state[0].x
#define FINE    u_state[0].y
#define GAP     u_state[0].z
#define BURST   u_state[0].w
#define HEALED  u_state[1].x
#define GILT    u_state[1].y
#define PRESS   u_state[1].z
#define TURN    u_state[1].w
#define HEART   (u_state[2].x * (1.0 + 0.85 * u_kick * (0.25 + 0.75 * u_big)))
#define SWELL   u_state[2].y
#define APART   u_state[2].z
#define CRUMBS  u_state[2].w
#define YAW     u_state[3].x
#define PITCH   u_state[3].y
#define NEAR    u_state[3].z
#define THROWN  u_state[8].x
#define HOME    u_state[8].y
#define PACE    u_state[8].z
#define KICKS 8
vec2 kickAt(int i){ vec4 k = u_state[4 + i / 2]; return (i & 1) == 0 ? k.xy : k.zw; }

float band(vec2 q){ return abs(atan(q.x, q.y)) / PI; }                     // 0 at the top (bass) .. 1 at the bottom, the same left and right
// What stone hears of a band: the last twentieth of a second, a little blurred.
float heard(float f, float lag, float lod){
    f *= 0.80;
    float a = specSoft(f, lag / 4.267, lod), b = specSoft(f, (lag + 0.030) / 4.267, lod), c = specSoft(f, (lag + 0.060) / 4.267, lod);
    return pow(sat(0.5 * a + 0.3 * b + 0.2 * c), 1.35);
}
// The kicks on their way out through the sheet: how hard the wave is lifting at r.
float waves(float r){
    float w = 0.0;
    for(int i = 0; i < KICKS; ++i){
        vec2 k = kickAt(i);
        float t = k.x - max(r - 0.33, 0.0) / 2.9;
        if(t <= 0.0 || t > 0.9) continue;
        float x = t / 0.074;
        w += k.y * x * exp(1.0 - x);
    }
    return w;
}
// The same kicks as pieces adrift feel them: a swell that takes its time to lift them, and longer to let them down.
float swell(float r, float rise){                                           // rise: seconds to its crest
    float w = 0.0;
    for(int i = 0; i < KICKS; ++i){
        vec2 k = kickAt(i);
        float x = (k.x - max(r - 0.33, 0.0) / 2.9) / rise;
        if(x > 0.0 && x < 9.0) w += k.y * x * x * exp(2.0 - 2.0 * x);
    }
    return 1.6 * tanh(w / 1.6);
}
float swells(float r){ return swell(r, 0.17); }
// The light of a kick on its way out through them: a crisp ring, and a glow it leaves behind.
float flare(float r){
    float w = 0.0;
    for(int i = 0; i < KICKS; ++i){
        vec2 k = kickAt(i);
        float t = k.x - max(r - 0.33, 0.0) / 2.6, x = t / 0.042;
        if(t > 0.0 && t < 1.4) w += k.y * (x * exp(1.0 - x) + 0.35 * (1.0 - exp(-x)) * exp(-t / 0.22));
    }
    return min(w, 1.5);
}
// And of the notes: two thirds of a second of a band, so that they rock with the music and never twitch.
float rocked(float f, float lag){
    float s = 0.0;
    for(int i = 0; i < 6; ++i) s += (i == 0 || i == 5 ? 0.09 : i == 1 || i == 4 ? 0.18 : 0.23) * specSoft(f * 0.80, (lag + 0.02 + 0.08 * float(i)) / 4.267, 4.0);
    return pow(sat(s), 1.35);
}

// ---------------------------------------------------------------------------------------------------------- colours
vec3 tone(vec3 c){ return c / max(max(c.r, max(c.g, c.b)), 1e-3); }        // a colour at full strength
// The song's own gold: yellow gold, paler (champagne) beside a cool cover, redder beside a warm one; never green.
vec3 metal(){
    vec3 t = tone(mix(C_HI, C_MID, 0.5));
    vec3 g = mix(vec3(1.00, 0.70, 0.27), vec3(1.00, 0.77, 0.47), 0.75 * sat(1.2 * (t.b - t.r)));
    return mix(g, vec3(1.00, 0.61, 0.21), 0.65 * sat(t.r - t.b));
}
// Light out of the heart: deep in the song's colour where it is weak, white only where it is hottest.
vec3 ember(float x){
    vec3 deep = pow(tone(C_MID), vec3(1.55)), hi = tone(mix(C_MID, C_HI, 0.55)), hot = mix(tone(C_HOT), vec3(1.0, 0.95, 0.88), 0.4);
    return (x < 0.6 ? mix(deep, hi, smoothstep(0.05, 0.6, x)) : mix(hi, hot, smoothstep(0.6, 1.8, x))) * x;
}
float ember_at(float d2){ return 0.125 / (0.085 + d2); }                   // how much of the heart's light arrives from this far (squared)

// -------------------------------------------------------------------------------------------------- how a piece lies
struct Pose { vec3 at; vec3 X, Y, Z; };                                    // where its middle is, and its own three axes

mat3 about(vec3 a, float w){
    float c = cos(w), s = sin(w), k = 1.0 - c;
    return mat3(c + a.x * a.x * k, a.y * a.x * k + a.z * s, a.z * a.x * k - a.y * s,
                a.x * a.y * k - a.z * s, c + a.y * a.y * k, a.z * a.y * k + a.x * s,
                a.x * a.z * k + a.y * s, a.y * a.z * k - a.x * s, c + a.z * a.z * k);
}
// Four unrelated numbers, 0..1, out of one.
vec4 four(float r){ return fract(r * vec4(1.0, 57.31, 131.7, 311.9) + vec4(0.0, 0.17, 0.53, 0.71)); }
// How far out a drop has thrown the plate R from the badge, 0 at home. All are thrown at once; they come home one after
// another from the badge outward, each without a start or a stop to be seen (its speed is 0 at both ends, and grows and goes smoothly).
float burstAt(float R){
    float x = sat((HOME - max(R - COLLAR, 0.0) / MEND) / PACE);
    return THROWN * (1.0 - x * x * x * (10.0 + x * (6.0 * x - 15.0)));
}
// How far a plate comes to pieces in a burst: most hold together at first, and every kick of the drop breaks a few more; the
// small ones by the badge never do. b: burstAt.
float looseness(vec4 h, float R, float b){
    float at = 0.72 - 0.52 * CRUMBS;
    return mix(0.07, 1.0, smoothstep(at, at + 0.16, h.w)) * smoothstep(0.42, 0.80, R) * APART * b / max(THROWN, 1e-3);
}

float bulge(float r){ return PRESS * 0.26 * exp(-r * r / 1.1); }            // the sheet, pressed from behind before a drop

// A note's own level, for its sliver and the beam that pushes it out: as quick as the Default looks' bars.
float noteOf(float f){
    float lv = pow(specSoft(f * 0.80, 0.0, 1.0), 1.25), back = pow(specSoft(f * 0.80, 0.012, 1.6), 1.25);
    return mix(lv, back, 0.3);
}
// How far out that is. A sliver rises clear of the sheet first, and then slides out over it.
#define RISEN 0.038
float reach(float lv){ return lv * (0.225 + 0.075 * sat(BURST)); }
float pushedOut(float lv, float r){ return max(reach(lv) - 0.006, 0.0) + 0.010 * waves(r) * smoothstep(0.006, 0.02, reach(lv)); }

// What the music does to a plate R from the badge: x the note's share, y the kick's; how much of it a sheet this open lets happen.
float nearness(float R){ return 1.0 / (1.0 + pow(R / 0.95, 2.4)); }
vec2 heave(float f, float R){ return vec2(heard(f, max(R - COLLAR, 0.0) / 1.7, 3.0), waves(R)) * nearness(R); }
float giving(){ return 0.10 + 0.90 * GAP + 0.55 * PRESS; }                  // a mended sheet only trembles; one under pressure rattles
// The wave lifts them one after another; aside a kick moves them all together, softly, the sheet opening like an iris round the
// badge. (A plate that slid out before the next one did would cut into it: none may go farther than its neighbours, but for the
// room between. And a whole sheet that moves at once must not do it in a frame.)
float liftOf(vec2 hv){ return dot(hv, vec2(0.140, 0.215)); }
float opened(float R){ return 0.016 * swell(COLLAR, 0.16) * giving() * (1.0 - 0.28 * GAP * clamp(R - COLLAR, 0.0, 1.3)); }
// How high the sliver of the note f, r from the badge, stands: clear of the sheet as soon as its note is heard, and riding
// on what rises under it, the highest of the plates that it may lie on, slid out.
float standing(float f, float lv, float r){
    float up = 0.0;
    for(int i = 0; i < 3; ++i){
        float R = 0.45 + 0.13 * float(i);
        vec2 hv = heave(f, R);
        up = max(up, liftOf(hv) + 0.012 + 0.03 * hv.y);
    }
    up = mix(up * giving(), 0.05 * swells(0.42), smoothstep(0.0, 0.35, BURST));
    return RISEN * smoothstep(0.0, 0.006, reach(lv)) + 0.028 * smoothstep(0.0, 0.05, pushedOut(lv, r)) + 0.05 * lv + 0.03 * BURST + bulge(r) + up;
}

// A piece's place now. c: its middle on the whole sheet, pc: its plate's; rnd, prnd: a number of its own, one of its plate's;
// size: how big it is.
//
// No two pieces ever go through each other, because seen from the front none ever lies over another: a burst moves every
// middle straight out from the badge, the farther the farther out it already is; within a plate the shards move out from its
// middle by a smaller share of the same; and the whole then turns as one. (Two pieces side by side with a straight line
// between them stay on their own sides of it.) So how high each stands and how it leans is free, as long as the lean stays small
// beside the room it has. tools/kintsugi_check.py measures it.
Pose poseOf(vec2 c, vec2 pc, float rnd, float prnd, float size, float kind){
    vec4 h = four(prnd), g = four(rnd);
    float R = max(length(pc), 1e-3), r = max(length(c), 1e-3);
    vec2 dir = pc / R;
    mat3 M;
    vec3 at;
    if(kind > 0.5){                                                        // a sliver round the badge: one note's own piece
        dir = c / r;
        wf_ear = ear(u_disc.x + c.x * unitK());                            // it hears the channel of its side
        float f = band(c), lv = noteOf(f), out_ = pushedOut(lv, r);
        wf_ear = 0.0;                                                      // the plates under it hear both
        at = vec3(c + dir * out_, standing(f, lv, r));
        M = about(vec3(-dir.y, dir.x, 0.0), -0.10 * smoothstep(0.0, 0.08, out_));
        return Pose(at, M[0], M[1], M[2]);
    }
    float f = band(pc), b = burstAt(R), k = min(b, 1.0), adrift = smoothstep(0.0, 0.35, b);
    vec3 t = vec3(-dir.y, dir.x, 0.0);
    // the plate in the sheet: it answers every note and kick at once
    vec2 hv = heave(f, R) * giving() * (1.0 - adrift);
    float push = 0.020 * GAP * R + opened(R) * (1.0 - adrift), lift = liftOf(hv) + 0.016 * GAP * (h.x - 0.5), tilt = dot(hv, vec2(0.20, 0.29));
    // the plate adrift: it rises and sinks
    if(b > 0.0){
        vec2 sea = vec2(rocked(f, max(R - COLLAR, 0.0) / 1.7), swells(R)) * nearness(0.8 * R) * adrift * k;
        lift += dot(sea, vec2(0.090, 0.085));
        tilt += dot(sea, vec2(0.075, 0.055));
    }
    vec3 wob = normalize(vec3(h.y - 0.5, h.z - 0.5, 0.15 * (h.w - 0.5)) + 1e-4);
    M = about(t, tilt) * about(wob, (0.010 + 0.045 * GAP) * (h.x - 0.3));
    vec3 pat = vec3(pc + dir * push, lift);
    // pressed from behind before a drop: the sheet bulges
    pat.z += bulge(R);
    M = about(t, bulge(R) * 2.0 * R / 1.1) * M;
    if(b > 0.0){
        // the burst: blown open round the badge, clear of the notes' ring, some of it at us and past us, more of it away into the
        // dark (the farther out it was, the likelier: there it is still in the picture), all of it turned to face the heart
        pat.xy += dir * b * (0.22 + 0.30 * R);
        float far = max(R - 0.42, 0.0), toUs = mix(0.62, 0.16, smoothstep(0.5, 1.3, R));
        // (one that comes home from our side sinks to the sheet's level first and then slides in, under the notes)
        pat.z += b * (h.x < toUs ? b * (1.30 * pow(far, 1.15) * (0.35 + 1.0 * h.x / toUs) + (h.y > 0.80 ? 0.70 * smoothstep(0.0, 0.5, far) : 0.0))
                                 : -far * (0.7 + 2.3 * (h.x - toUs) / (1.0 - toUs)) * (0.8 + 0.4 * h.z)) - 0.06 * b;
        float sway = 0.09 * sin(0.45 * u_flow + TAU * h.x) + 0.05 * sin(0.9 * u_flow + TAU * h.y);
        vec3 ax = normalize(vec3(h.x - 0.5, h.w - 0.5, 0.0) + 1e-4);
        M = about(t, -0.36 * smoothstep(0.35, 1.3, R) * k) * about(ax, k * (0.44 * (h.z - 0.45) + sway)) * M;
    }
    // its shards, let go only by a drop
    float loose = looseness(h, R, b);
    at = pat + M * vec3((c - pc) * (1.0 + 0.27 * loose), loose * (g.y - 0.5) * 0.36);
    if(loose > 0.0){
        vec3 ax2 = normalize(vec3(g.z - 0.5, g.w - 0.5, 0.0) + 1e-4);
        float room = min(3.2 * size / (0.026 + 0.125 * min(size, 0.34)) * 0.16, 1.0);      // a small one is as thick as it is wide: it can lean less
        M = M * about(ax2, loose * room * (0.50 * (g.y - 0.5) + 0.12 * sin(0.7 * u_flow + TAU * g.z)));
    }
    if(b > 0.0){                                                           // and the whole wheel turns
        float cw = cos(TURN), sw = sin(TURN);
        at.xy = mat2(cw, -sw, sw, cw) * at.xy;
        M = mat3(cw, -sw, 0.0, sw, cw, 0.0, 0.0, 0.0, 1.0) * M;
    }
    return Pose(at, M[0], M[1], M[2]);
}

// How far a crack has come here (0 not yet .. 1): long ones run out from the badge with the music, short ones come with every mending.
float birthOf(vec2 q){ return length(q) * 0.36 + 0.20 * tnoise(vec3(q * 1.7, 4.0)); }
float ranLong(vec2 q){ return smoothstep(0.0, 0.05, CRACKS - birthOf(q)); }
float ranShort(vec2 q){                                                     // ... in patches, more of them with every break, clear of the badge
    float patch_ = tnoise(vec3(q * 1.9 + 11.0, 2.5)) * 0.8 + 0.2 * tnoise(vec3(q * 5.0, 6.5));
    return smoothstep(0.0, 0.10, patch_ - 0.86 + 0.52 * FINE) * smoothstep(0.42, 0.62, length(q)) * step(0.001, FINE);
}

// ----------------------------------------------------------------------------------------------------- camera and lamp
vec3 swung(vec3 w){                                                        // the world as the camera has it: the badge stays put
    float a = YAW, b = PITCH;
    w = vec3(cos(a) * w.x + sin(a) * w.z, w.y, -sin(a) * w.x + cos(a) * w.z);
    w = vec3(w.x, cos(b) * w.y - sin(b) * w.z, sin(b) * w.y + cos(b) * w.z);
    return w;
}
float eyeAt(){ return EYE * (1.0 - NEAR); }
#define LAMP normalize(vec3(-0.46, 0.74, 0.98))
vec4 lampClip(vec3 w){
    vec3 l = LAMP, x = normalize(cross(vec3(0.0, 1.0, 0.0), l)), y = cross(l, x);
    return vec4(dot(w, x) / 2.9, dot(w, y) / 2.2, -dot(w, l) / 4.2, 1.0);
}

vec2 onCover(vec2 q){                                                      // a place on the sheet as a place on the cover, which goes on mirrored past its edges
    vec2 u = q / (2.0 * 0.97 * vec2(u_res.x / u_res.y, 1.0)) + 0.5;
    return 1.0 - abs(1.0 - mod(u, 2.0));
}
// The room everything glossy mirrors, by the slope of the mirrored ray: a dark studio, a tall window of six panes high on
// the left, a strip of light on the right, a low glow in front. rough: how blurred the surface shows it.
float pane(vec2 s, vec2 at, vec2 half_, float soft){
    vec2 d = abs(s - at) - half_;
    return smoothstep(soft, -soft, d.x) * smoothstep(soft, -soft, d.y);
}
vec3 room(vec3 d, float rough){
    vec2 s = d.xy / max(d.z, 0.10);
    vec3 warm = mix(vec3(1.0, 0.93, 0.84), tone(C_HI), 0.62), cool = tone(mix(C_MID, C_HI, 0.35));
    vec2 w = rot(0.30) * (s - vec2(-0.62, 0.50));                          // the window, in its own frame
    vec2 g = abs(fract(w / vec2(0.30, 0.27) + vec2(0.5, 0.0)) - 0.5) * vec2(0.30, 0.27);
    float bars = mix(smoothstep(0.004, 0.022, 0.15 - g.x) * smoothstep(0.004, 0.022, 0.135 - g.y), 0.82, smoothstep(0.05, 0.4, rough));
    float win = pane(w, vec2(0.0), vec2(0.45, 0.27), 0.05 + 0.5 * rough) * bars * max(0.55 + 1.7 * w.y + 0.5 * w.x, 0.08);
    vec3 c = warm * 2.9 * win;
    c += cool * 2.4 * pane(s, vec2(0.95, 0.05), vec2(0.06, 0.80), 0.06 + 0.5 * rough);
    c += cool * 0.40 * pane(s, vec2(0.15, -0.98), vec2(1.1, 0.20), 0.30 + 0.4 * rough);
    c += warm * (0.012 + 0.05 * rough) * (0.6 + 0.4 * d.y);
    return c * smoothstep(-0.2, 0.25, d.z);
}

#ifdef WF_SOLID_VERTEX
in vec4 a_0, a_1, a_2, a_3, a_4;
out vec3 v_w, v_n;
out vec2 v_q, v_ran;
out vec3 v_in;                                                             // from a long crack, from a short one, near a corner
out float v_beat;                                                          // the kicks' wave, here
flat out float v_burst;                                                    // how far out its plate has been thrown
flat out vec4 v_id;                                                        // how wide its dome is, kind, face, the middle's distance from the nearest edge
flat out float v_loose;                                                    // how far its plate has come to pieces
flat out vec3 v_X, v_Y;
flat out vec2 v_c;                                                         // the middle the glaze is domed about: the plate's, or a loose shard's own
void main(){
    Pose P = poseOf(a_2.xy, a_2.zw, a_3.x, a_3.y, a_3.z, a_4.w);
    float burst = a_4.w > 0.5 ? BURST : burstAt(length(a_2.zw)), loose = looseness(four(a_3.y), length(a_2.zw), burst);
    vec2 ran = vec2(ranLong(a_0.xy), max(ranShort(a_0.xy), smoothstep(0.02, 0.20, loose)));
    if(a_4.w > 0.5) ran = vec2(1.0);
    float cut = a_4.y < 0.5 ? 0.0 : a_4.y < 1.5 ? ran.x : ran.y;           // an edge that has not broken yet is no edge
    float z = a_0.z;
    vec3 n = a_1.xyz;
    if(a_1.w < 0.5){ z *= cut; n = normalize(mix(vec3(0.0, 0.0, 1.0), n, cut)); }
    // Two neighbours follow one curve with points of their own, so there is a hair of a gap between them: while the sheet is
    // closed each reaches a pixel's width over the other.
    float over = 0.0013 * (0.35 + length(a_0.xy)) * (1.0 - sat(12.0 * (GAP + burst)));
    vec2 q = a_0.xy + (length(a_1.xy) > 0.7 ? normalize(a_1.xy) * over : vec2(0.0));
    vec3 l = vec3(q - a_2.xy, z);
    vec3 w = swung(P.at + P.X * l.x + P.Y * l.y + P.Z * l.z);
#ifdef WF_SHADE
    gl_Position = lampClip(w);
#else
    v_w = w;
    v_n = swung(P.X * n.x + P.Y * n.y + P.Z * n.z);
    v_q = a_0.xy;
    v_ran = ran;
    v_in = vec3(a_0.w, a_4.x, a_4.z);
    v_beat = mix(waves(length(a_0.xy)) * (0.30 + 0.70 * GAP), flare(length(a_0.xy)), smoothstep(0.0, 0.5, burst));
    v_burst = burst;
    // The glaze is domed as one over a plate that holds together, over each shard of one that does not (by its own size in a
    // whole plate, every shard bent what it mirrors its own way, and the window in it was torn along cracks that were not there).
    float alone = a_4.w > 0.5 ? 1.0 : smoothstep(0.1, 0.5, loose);
    v_id = vec4(mix(0.18 * length(a_2.zw), a_3.z, alone), a_4.w, a_1.w, a_3.w);
    v_loose = loose;
    v_c = mix(a_2.zw, a_2.xy, alone);
    v_X = swung(P.X);
    v_Y = swung(P.Y);
    float W = (eyeAt() - w.z) / eyeAt();
    vec2 xy = w.xy * unitK() + u_disc.xy * W;
    gl_Position = vec4((xy * u_res.y - 2.0 * u_jitter * W) / u_res, 1.10526 * W - 0.210526, W);
#endif
}
#endif

#ifdef WF_SOLID_FRAGMENT
in vec3 v_w, v_n;
in vec2 v_q, v_ran;
in vec3 v_in;
in float v_beat;
flat in float v_burst;
flat in vec4 v_id;
flat in float v_loose;
flat in vec3 v_X, v_Y;
flat in vec2 v_c;
layout(location = 0) out vec4 o_light;
layout(location = 1) out vec4 o_more;

// How much of the lamp's light gets here. n: the way the surface faces. Each look round about is held against the surface's
// own slope there, so that it never shades itself.
float shaded(vec3 w, vec3 n){
    vec3 l = lampClip(w).xyz * 0.5 + 0.5;
    if(max(abs(l.x - 0.5), abs(l.y - 0.5)) > 0.49) return 1.0;
    vec4 m = lampClip(n);                                                  // n in the lamp's own frame, each part over that frame's size
    float up = max(dot(n, LAMP), 0.12);
    vec2 slope = vec2(m.x * 2.9 * 2.9, m.y * 2.2 * 2.2) / (4.2 * up);
    float a = ign(gl_FragCoord.xy) * TAU, s = 0.0;
    for(int i = 0; i < 10; ++i){
        float r = 0.0060 * sqrt((float(i) + 0.5) / 10.0), t = a + 2.39996 * float(i);
        vec2 o = r * vec2(cos(t), sin(t));
        s += texture(u_shade, vec3(l.xy + o, l.z + dot(slope, o) - 0.0010));
    }
    return s / 10.0;
}
// Toward the crack the distance `d` counts from, along the sheet.
vec2 toward(float d){
    vec2 qx = dFdx(v_q), qy = dFdy(v_q);
    float k = qx.x * qy.y - qx.y * qy.x, dx = dFdx(d), dy = dFdy(d);
    vec2 g = abs(k) > 1e-14 ? vec2(dx * qy.y - dy * qx.y, dy * qx.x - dx * qy.x) / k : vec2(0.0);
    return -g / max(length(g), 1e-4);
}
// Polished gold: it has no colour of its own but what it mirrors, deep and brown where that is dark, pale where it is
// bright. The studio's light ceiling falls off fast, so every turn of the surface shows; the heart is a light it mirrors too.
vec3 goldLit(vec3 n, vec3 V, vec3 M, vec3 toHeart, float arrives, float sh, float rough){
    vec3 r = reflect(-V, n);
    float up = dot(r, normalize(vec3(-0.40, 0.66, 0.50)));
    float sky = 0.018 + 0.95 * pow(sat(0.5 + 0.5 * up), 5.0) * mix(0.35, 1.0, sh) + 0.07 * pow(sat(0.5 + 0.5 * dot(r, vec3(0.75, -0.55, 0.36))), 6.0);
    vec3 c = vec3(sky) + room(r, rough) * 0.9 * mix(0.35, 1.0, sh);
    float h = pow(sat(dot(r, toHeart)), 7.0) * 2.6 + 0.10 + 0.25 * max(dot(n, toHeart), 0.0);
    vec3 e = ember(arrives * h);
    c += mix(vec3(luma(e)), e, 0.40);
    float l = luma(c);
    c *= min(1.0, 1.9 / max(l, 1e-3));
    return c * mix(pow(M, vec3(1.9)), M, smoothstep(0.02, 0.60, l)) + 0.10 * max(min(l, 1.9) - 0.9, 0.0);
}

void main(){
    vec3 vin = max(v_in, 0.0);                                             // (an anti-aliased edge is shaded at its pixel's middle, which may lie past the edge)
    float size = v_id.x, kind = v_id.y, face = v_id.z, inr = v_id.w;
    vec3 X = normalize(v_X), Y = normalize(v_Y), Z = cross(X, Y);
    vec3 V = normalize(vec3(0.0, 0.0, eyeAt()) - v_w), N = normalize(v_n), M = metal();
    vec3 toHeart = vec3(0.0, 0.0, -0.12) - v_w;
    float h2 = dot(toHeart, toHeart);
    toHeart /= sqrt(h2);
    // (a kick lights the whole sheet at once; pieces adrift each when its wave gets there)
    float burst = sat(v_burst), open = sat(GAP + 2.0 * v_burst);
    float arrives = ember_at(h2) * mix(HEART, u_state[2].x * (1.0 + 2.4 * v_beat * exp(-0.40 * length(v_q))), smoothstep(0.0, 0.5, v_burst));
    float sh = shaded(v_w, face < 0.5 ? Z : face < 1.5 ? N : -Z);
    vec3 col;
    if(face < 0.5){
        // ---- how wide the gold is here: long cracks broad and uneven, pooled where they meet, short ones hair-fine
        float w1 = tnoise(vec3(v_q * 23.0, 1.7)), w2 = tnoise(vec3(v_q * 6.0, 9.1));
        float wide1 = (0.0036 + 0.0072 * w1 * w2 + 0.0060 * sq(vin.z) * w2) * (kind > 0.5 ? 0.55 : 1.0) * v_ran.x * (0.85 + 0.15 * min(GILT, 2.0));
        float wide2 = (kind > 0.5 ? 0.0016 : 0.0009 + 0.0016 * w1) * v_ran.y;
        wide1 = min(wide1, 0.45 * inr); wide2 = min(wide2, 0.35 * inr);
        float px1 = max(fwidth(vin.x), 1e-5), px2 = max(fwidth(vin.y), 1e-5);
        float s1 = sat((wide1 - vin.x) / px1 + 0.5) * smoothstep(0.0, 0.0006, wide1);
        float s2 = sat((wide2 - vin.y) / px2 + 0.5) * smoothstep(0.0, 0.0005, wide2);
        float seam = max(s1, s2);
        // ---- lacquer: the cover deep in it, a mirror over it
        vec2 bump = vec2(tnoise(vec3(v_q * 4.0, 2.0)), tnoise(vec3(v_q * 4.0, 7.0))) - 0.5;
        vec2 dome = (v_q - v_c) / max(size, 0.02);
        vec3 n = normalize(N + X * (0.016 * bump.x + (0.020 + 0.16 * burst) * dome.x) + Y * (0.016 * bump.y + (0.020 + 0.16 * burst) * dome.y));
        vec3 r = reflect(-V, n);
        float nv = max(dot(n, V), 0.0), fres = 0.040 + 0.96 * pow(1.0 - nv, 5.0);
        vec2 deep = v_q - 0.035 * vec2(dot(V, X), dot(V, Y));
        vec3 art = art_cap(art_soft(onCover(deep), 0.5) * art_gain(0.044), 0.26);
        float al = luma(art), pale = 1.0 - sat((max(art.r, max(art.g, art.b)) - min(art.r, min(art.g, art.b))) / max(1.6 * al, 1e-3));
        art = mix(art, al * pow(tone(mix(C_MID, C_HI, 0.3)), vec3(1.4)) * 1.5, 0.55 * pale);
        art = max(mix(vec3(luma(art)), art, 1.30), 0.0) * mix(0.55, 1.0, smoothstep(0.0, 0.10, luma(art)));   // fuller, and its darks go down into the black
        float key = max(dot(n, LAMP), 0.0);
        float edge = mix(1.0, 0.40, smoothstep(0.75, 2.1, length(v_q * vec2(0.80, 1.0)))) * mix(mix(0.22, 0.34, burst), 1.0, smoothstep(0.34, 0.86, length(v_q)));
        vec3 lac = art * (0.42 + 0.84 * key * mix(0.25, 1.0, sh)) * edge * (1.0 + 0.55 * burst) + C_BG * 0.06;
        lac += min(room(r, 0.0) * fres, vec3(0.32)) * mix(0.30, 1.0, sh);
        lac += (art * 1.5 + 0.002) * ember(arrives * max(dot(n, toHeart), 0.0) * 2.0);
        lac += ember(arrives * open * 2.2 * pow(sat(dot(r, toHeart)), 9.0)) * (0.06 + 1.2 * min(fres, 0.3));
        // ---- flakes of gold sprinkled into it: each lies its own way and shows when it catches the window
        float fw = fwidth(v_q.x) + fwidth(v_q.y);
        for(int i = 0; i < 2; ++i){
            float sc = i == 0 ? 120.0 : 70.0;
            vec2 fq = (v_q - (0.012 + 0.03 * float(i)) * vec2(dot(V, X), dot(V, Y))) * sc;
            vec3 fh = hash23(floor(fq) + 311.0 * float(i));
            float mist = smoothstep(0.46, 0.80, tnoise(vec3(v_q * 1.9, 20.0 + 9.0 * float(i))));
            if(fh.z > 0.05 + 0.36 * mist) continue;
            float f0 = (0.0008 + 0.0013 * fract(fh.z * 91.7)) * sc, fr = max(f0, 0.50 * fw * sc);
            float fd = length(fract(fq) - 0.2 - 0.6 * fh.xy);
            float on = smoothstep(fr, 0.3 * fr, fd) * sq(f0 / fr);
            vec3 fn = normalize(n + 0.62 * (X * (fract(fh.x * 57.0) - 0.5) + Y * (fract(fh.y * 83.0) - 0.5)));
            lac += on * M * (room(reflect(-V, fn), 0.10) * 0.62 + 0.022) * edge * (1.0 + 1.6 * u_high * step(0.7, fract(fh.x * 13.0)));
        }
        if(kind > 0.5) lac = lac * 0.35 + room(reflect(-V, normalize(N + 0.30 * (X * dome.x + Y * dome.y))), 0.05) * 0.10 + C_BG * 0.10;
        // ---- thin at a broken edge, it lets the light behind it through
        float d = min(vin.x + 0.05 * (1.0 - v_ran.x), vin.y + 0.05 * (1.0 - smoothstep(0.02, 0.20, v_loose)));
        lac += ember(arrives * 1.5) * exp(-d / 0.0050) * open * 0.26 * step(kind, 0.5);
        // ---- gold, standing proud of the sheet
        float wide = s1 > 0.0 ? wide1 : wide2, din = s1 > 0.0 ? vin.x : vin.y;
        vec2 o = toward(din);
        float s = sat(din / max(wide, 1e-4));
        float slope = -0.95 * s / sqrt(max(1.0 - 0.85 * s * s, 0.06));
        vec2 ham = 0.42 * (vec2(tnoise(vec3(v_q * 120.0, 3.0)), tnoise(vec3(v_q * 120.0, 8.0))) - 0.5);
        vec3 gn = normalize(Z + (X * o.x + Y * o.y) * slope + X * ham.x + Y * ham.y);
        vec3 g = goldLit(gn, V, M, toHeart, arrives * open, sh, 0.18);
        // ---- what the music sends along it: every seam carries its direction's notes outward
        float lag = max(length(v_q) - 0.33, 0.0) / 0.62;
        wf_ear = ear(u_disc.x + v_q.x * unitK());
        float note = lag < 4.0 ? pow(specSoft(band(v_q) * 0.80, lag / 4.267, 2.0), 2.6) : 0.0;
        g += M * note * 1.7 * exp(-0.55 * lag) * (0.35 + 0.65 * SWELL) * (1.0 - 0.80 * burst);
        g += M * v_beat * mix(0.85, 1.7, burst) * exp(-0.55 * length(v_q)) * (0.5 + 0.5 * (1.0 - s * s));
        float front = HEALED * MEND - length(v_q);
        float hot = front > 0.0 && HEALED < 20.0 ? exp(-front / 1.7) : 0.0;
        float tip = CRACKS < 0.98 ? bell((CRACKS - birthOf(v_q) - 0.02) / 0.022) : 0.0;
        float core = 1.0 - s * s;
        g *= 1.0 - 0.55 * hot;
        g += (pow(M, vec3(1.25)) * 1.75 * core * core + pow(M, vec3(2.6)) * 1.25) * hot * (0.35 + 0.65 * hot);
        g += mix(M, vec3(1.0), 0.45) * 2.0 * bell(front / 0.045) * (0.35 + 0.65 * core) * step(HEALED, 20.0);
        g += (M + 0.4 * tone(C_HOT)) * 1.0 * tip;
        col = mix(lac, g, seam);
    } else if(face < 1.5){
        // ---- the broken side: gold over the break, which runs in shells from where it was struck
        float deepIn = vin.x;
        float w1 = tnoise(vec3(v_q * 19.0, 1.0)), w2 = tnoise(vec3(v_q * 75.0, 40.0 * deepIn));
        float shell = sin(210.0 * deepIn + 14.0 * w1) * 0.5 + sin(95.0 * deepIn - 22.0 * w1 + 3.0 * w2) * 0.5;
        vec2 rough2 = vec2(w2, tnoise(vec3(v_q * 75.0 + 9.0, 40.0 * deepIn))) - 0.5;
        vec3 n = normalize(N + (0.42 * shell + 0.50 * (w1 - 0.5)) * Z + 0.75 * (X * rough2.x + Y * rough2.y));
        col = goldLit(n, V, M, toHeart, arrives * open, sh, 0.22) * mix(1.0, 0.45, smoothstep(0.0, 0.05, deepIn));
    } else {
        // ---- the back: bare clay in the light of the heart
        float grain = 0.6 + 0.8 * tnoise(vec3(v_q * 40.0, 5.0));
        col = vec3(0.010) * grain + 0.10 * grain * ember(arrives * max(dot(N, toHeart), 0.0) * 1.6) + room(reflect(-V, N), 0.6) * 0.02;
    }
    col = mix(C_BG * 0.10, col, exp(-0.30 * max(-0.25 - v_w.z, 0.0)));       // what flew far away goes down into the dark
    o_light = vec4(clamp(col, 0.0, 6.0), 1.0);
    o_more = vec4(eyeAt() - v_w.z, 0.0, 0.0, 1.0);                        // how far from the eye, for the lens and the grains
}
#endif

#if !defined(WF_SOLID_VERTEX) && !defined(WF_SOLID_FRAGMENT) && !defined(WF_VERTEX)
// What is behind the sheet: a heart of light. Where the plates only stand ajar it fills the cracks; blown open, there is
// the dark, and what the heart throws into it.
vec3 hollow(vec2 q){
    float r = length(q), R = u_disc.z / unitK();
    vec2 d = q / max(r, 1e-3);
    float e = max(r - R, 0.0), f = band(q);
    float lv = pow(specSoft(f * 0.80, e * 0.05, 1.5), 1.3);
    float fine = tnoise(vec3(d * 30.0, 0.8 * r - 0.5 * u_flow)) * tnoise(vec3(d * 11.0, 3.0 - 0.2 * u_flow));
    float smoke = fbm3(vec3(q * 1.6 - d * 0.10 * u_flow, 0.05 * u_flow));
    float x = 1.2 * exp(-e / 0.010) + (0.20 + 0.62 * lv) * exp(-e / (0.05 + 0.10 * lv)) * (0.45 + 1.7 * fine);
    x += 0.24 * exp(-e / 0.30) * smoke * (0.15 + 2.8 * fine);
    x *= 0.70;
    x += 0.62 * GAP * (1.0 - sat(1.6 * BURST)) * exp(-e / 0.60) * smoothstep(0.02, 0.10, e);
    return ember(x * HEART) + C_BG * 0.12 + ember(0.030) * smoke * smoke * exp(-e / 0.9);
}

// The solids as a lens sees them: sharp at the badge, soft nearer and farther (a gather over the pixel's surroundings; the
// four sub-samples each take their own points). rgb premultiplied by a, how much is covered; front: by what stands in front of
// the badge; veil: by what stands between us and the heart (one that flew away behind it hides less of its light: haze lies before it).
float close_(float z){ return smoothstep(0.42, 0.80, eyeAt() - z); }         // near enough to be spread over what is behind it
float beyond(float z){ return 0.45 * smoothstep(eyeAt() + 0.12, eyeAt() + 0.80, z); }
float blurOf(float z){ return 0.050 * max(abs(1.0 - (eyeAt() - 0.05) / max(z, 0.2)) - 0.055, 0.0); }
vec4 lens(vec2 uv, out float front, out float veil){
    vec4 c0 = textureLod(u_solid, uv, 0.0);
    float z0 = c0.a > 0.02 ? textureLod(u_solid_z, uv, 0.0).r / c0.a : 9.0;
    front = c0.a * smoothstep(0.35, 0.55, eyeAt() - z0);
    veil = c0.a * (1.0 - beyond(z0));
    if(burstAt(2.0) < 0.01) return c0;
    const int TAPS = 60;
    const float REACH = 0.036, SHARP = 0.0009;
    vec2 px = vec2(u_res.y / u_res.x, 1.0) * 0.5;
    float own = c0.a > 0.02 ? min(blurOf(z0), REACH) : 0.0, wide = own, turn = ign(gl_FragCoord.xy) * TAU, about_ = 0.0, some = 0.0;
    for(int i = 0; i < 12; ++i){                                            // how blurred is what lies round about?
        float t = 2.399963 * float(i) + turn;
        vec2 at = uv + REACH * sqrt((float(i) + 0.5) / 12.0) * vec2(cos(t), sin(t)) * px;
        vec4 c = textureLod(u_solid, at, 3.5);
        if(c.a < 0.03) continue;
        float z = textureLod(u_solid_z, at, 3.5).r / c.a, b = blurOf(z), back = c.a * (1.0 - close_(z));
        wide = max(wide, b);
        about_ += b * back;
        some += back;
    }
    wide = min(wide * 1.15, REACH);
    if(wide * 0.5 * u_res.y < 0.75) return c0;
    float isNear0 = close_(z0) * step(0.02, c0.a);
    // Two layers: what is near is spread over all behind it. In the other every look counts as far as it is blurred itself, an
    // empty one as far as what is about here is: so a soft piece has a soft edge before the dark as well as before another.
    float here = clamp(mix(own, some > 0.0 ? about_ / some : 0.0, c0.a > 0.02 ? isNear0 : 1.0), SHARP, REACH);
    float lod = max(log2(wide * 0.5 * u_res.y * sqrt(PI / float(TAPS))) - 0.2, 0.0);
    float self = (1.0 - isNear0) / (here * here);                           // the pixel itself, when it is not a near one
    vec4 nearSum = vec4(0.0), mid = c0 * self;
    float wMid = self, veiled = veil * self;
    for(int i = 0; i < TAPS; ++i){
        // (closer together towards the middle, and each worth less there: a small blur gets looks enough too)
        float k = (float(i) + 0.5) / float(TAPS), rho = wide * pow(k, 0.75), worth = 1.5 * sqrt(k), t = turn + 2.399963 * float(i);
        vec2 at = uv + rho * vec2(cos(t), sin(t)) * px;
        float l = max(lod + 0.5 * log2(worth), 0.0);
        vec4 c = textureLod(u_solid, at, l);
        bool on = c.a > 0.02;
        float z = on ? textureLod(u_solid_z, at, l).r / c.a : 9.0;
        float b = clamp(blurOf(z), SHARP, REACH), isNear = on ? close_(z) : 0.0;
        nearSum += c * isNear * smoothstep(1.18 * b, 0.82 * b, rho) * sq(wide / b) * worth / float(TAPS);
        float far = !on ? here : c0.a > 0.02 && isNear0 < 0.5 && z > z0 + 0.05 ? min(here, b) : b;      // (what is behind a sharp piece stays behind it)
        far = mix(far, wide, isNear0);                                       // (and behind a near one whatever there is to be seen beside it)
        float m = (1.0 - isNear) * worth * smoothstep(1.18 * far, 0.82 * far, rho) / (far * far);
        mid += c * m;
        veiled += c.a * (1.0 - beyond(z)) * m;
        wMid += m;
    }
    float a = wMid > 0.0 ? sat(nearSum.a) : 1.0;
    mid /= max(wMid, 1e-5);
    veiled /= max(wMid, 1e-5);
    vec3 n = nearSum.rgb / max(nearSum.a, 1e-4) * a;
    front = a;
    veil = a + veiled * (1.0 - a);
    return vec4(n + mid.rgb * (1.0 - a), a + mid.a * (1.0 - a));
}

// Light that gets out between the plates and goes on through the haze in front of them, away from the heart.
float shafts(vec2 p, vec2 q){
    const int N = 26;
    float j = ign(gl_FragCoord.xy + 17.0), s = 0.0, R = u_disc.z / unitK();
    float r = length(q);
    vec2 asp = vec2(u_res.y / u_res.x, 1.0) * 0.5;
    for(int i = 0; i < N; ++i){
        float t = (float(i) + j) / float(N);                               // 0 here .. 1 at the badge's edge
        vec2 at = mix(p, u_disc.xy + (p - u_disc.xy) * min(R / max(r, 1e-3), 1.0), t);
        float a = textureLod(u_solid, at * asp + 0.5, 2.5).a;
        if(a > 0.02 && BURST > 0.0) a *= 1.0 - 2.2 * beyond(textureLod(u_solid_z, at * asp + 0.5, 2.5).r / a);
        float e = max(length(at - u_disc.xy) / unitK() - R, 0.0);
        s += (1.0 - a) * exp(-e / 0.34) * exp(-2.1 * t * max(r - R, 0.0));
    }
    return s / float(N) * smoothstep(R, R + 0.05, r) * (0.4 + 1.2 * min(r - R, 1.0));
}

// The notes themselves: a beam a sliver, from under the badge's edge to the sliver it holds out there.
vec3 beams(vec2 q){
    float r = length(q), R = u_disc.z / unitK();
    if(r > 0.72 || r < R - 0.01) return vec3(0.0);
    float cell = atan(q.x, q.y) / TAU * 96.0, id = floor(cell + 0.5), f = abs(id) / 48.0;
    float lv = noteOf(f), end = (0.266 + pushedOut(lv, 0.312)) / (1.0 - standing(f, lv, 0.312) / EYE), px = 2.0 / (u_res.y * unitK());
    float wide = 0.40 * TAU * r / 96.0, off = (cell - id) * TAU * r / 96.0, x = off / wide;      // across it, -1 .. 1
    float body = smoothstep(1.0 + px / wide, 1.0 - px / wide, abs(x)) * (0.34 + 0.66 * exp(-3.2 * x * x));
    float on = body * smoothstep(px, -px, r - end) * smoothstep(0.0, 0.035, end - R);
    float a = sat((r - R) / max(end - R, 1e-3));
    float drift = 0.72 + 0.56 * tnoise(vec3(id * 3.7, r * 11.0 - 2.2 * u_time, x * 1.3));        // dust going up in it
    float tip = exp(-(end - r) / 0.016);                                   // where it strikes the sliver
    return ember((0.13 + 0.85 * lv) * mix(1.0, 0.36, sqrt(a)) * drift + 0.75 * tip * lv * (0.4 + 0.6 * exp(-2.0 * x * x))) * on;
}

vec4 scene(vec2 p, vec2 uv){
    vec2 d = p - u_disc.xy;
    float rr = length(d);
    if(u_badge_light == 2 && rr < u_disc.z - 4.0 / u_res.y) return vec4(meter(d / u_disc.z, 1.0), 1.0);
    vec2 q = d / unitK();
    float r = length(q), R = u_disc.z / unitK(), front, veil;
    vec4 s = lens(gl_FragCoord.xy / u_res, front, veil);
    vec3 col = hollow(q) * (1.0 - veil) + s.rgb;
    float open = sat(0.8 * GAP + 1.6 * BURST);
    float sf = shafts(p, q);
    float ray = tnoise(vec3(q / max(r, 1e-3) * 17.0, 0.4 * u_flow)) * tnoise(vec3(q / max(r, 1e-3) * 43.0, 5.0 - 0.6 * u_flow));
    col += ember(sf * sf * 1.45 * HEART * (0.30 + 2.6 * ray)) * open;
    col += beams(q) * (0.55 + 0.45 * HEART) * 0.80;
    // the badge's setting: a thin ring of the song's gold
    float hw = 0.0058, x = (r - R - 0.0050) / hw;
    if(abs(x) < 1.6){
        vec2 dir = q / max(r, 1e-3);
        vec3 n = normalize(vec3(dir * clamp(x, -0.97, 0.97), sqrt(max(1.0 - x * x, 0.06)))), M = metal();
        vec3 V = vec3(0.0, 0.0, 1.0);
        float w = 0.5 + 0.5 * dot(n, LAMP);
        vec3 g = pow(M, vec3(1.45)) * (0.05 + 0.48 * w * w * w) + M * room(reflect(-V, n), 0.20) * 1.2;
        float way = fract(atan(d.x, d.y) / TAU), t = progress();            // 0 at the top, clockwise: gilded as far as the song has come
        float gilt = smoothstep(t + 0.0016, t - 0.0016, way);
        g *= mix(0.16, 1.0, gilt);
        g += M * (0.9 * bell((way - t) / 0.0035) + 0.35 * gilt * exp(-(t - way) * 60.0));
        float cov = smoothstep(1.0 + 2.0 / (u_res.y * hw * unitK()), 1.0 - 2.0 / (u_res.y * hw * unitK()), abs(x));
        col = mix(col, g, cov);
    }
    float vis = 1.0 - front * smoothstep(R + 0.01, R - 0.01, r);
    return vec4(col, vis);
}
#endif

#ifdef WF_VERTEX
// Gold too fine to be a solid: threads that stretch across the cracks and part, sparks off the kicks, dust in the air.
#define THREADS 8448
#define STEPS 64
#define SPARKS 131072
#define DUST 36864
vec4 row(int i, int k){ return texelFetch(u_table, ivec2(k, i), 0); }
vec3 rnd3(int id, int salt){ uint h = hashu(uint(id) * 7919u + uint(salt) * 104729u + uint(u_seed * 8191.0)); uint g = hashu(h); return vec3(u2f(h), u2f(g), u2f(hashu(g))); }
bool hidden(vec2 p, float z){                                              // is there a piece of the sheet in front of it?
    vec2 uv = p * vec2(u_res.y / u_res.x, 1.0) * 0.5 + 0.5;
    vec4 c = textureLod(u_solid, uv, 0.0);
    return c.a > 0.5 && textureLod(u_solid_z, uv, 0.0).r / c.a < eyeAt() - z - 0.012;
}
// A grain of gold at w, as the lens has it. pace: units a second it goes; its copies in a frame are drawn wide enough to meet.
void seen(vec3 w, float size, float pace, vec3 col, out vec2 p, out float radius, out vec3 light){
    float W = (eyeAt() - w.z) / eyeAt();
    p = u_disc.xy + unitK() * w.xy / max(W, 0.05);
    if(W < 0.12 || size <= 0.0){ radius = 0.0; light = vec3(0.0); return; }
    float r0 = size / W * unitK(), c = 0.050 * max(abs(1.0 - 1.0 / W) - 0.04, 0.0) * 0.55;
    radius = sqrt(r0 * r0 + c * c + sq(0.60 * pace * unitK() / W * u_dt * 0.5 * u_weight));
    light = col * (r0 * r0) / (radius * radius);
    // Behind a piece, or behind the badge (whose own equalizer is drawn in the pixels under it): not seen.
    if(hidden(p, w.z) || length(p - u_disc.xy) < u_disc.z + 1.6 * radius) radius = 0.0;
}

void particle(int id, out vec2 p, out float radius, out vec3 light){
    vec3 M = metal();
    p = vec2(9.0); radius = 0.0; light = vec3(0.0);
    if(id < THREADS * STEPS){
        // ---- a thread: strung between the two sides of a crack where they once touched
        int k = id / STEPS, rows = textureSize(u_table, 0).y;
        if(k >= rows) return;
        vec4 a0 = row(k, 0), a1 = row(k, 1), a2 = row(k, 2), a3 = row(k, 3), a4 = row(k, 4);
        float s = (float(id - k * STEPS) + 0.5) / float(STEPS);
        vec3 h = rnd3(k, 3);
        if(h.z > (a0.w < 1.5 ? 0.85 : 0.45)) return;
        float ran = a0.w < 1.5 ? ranLong(a0.xy) : max(ranShort(a0.xy), smoothstep(0.02, 0.2, sat(APART * THROWN)));
        if(ran < 0.5) return;
        Pose A = poseOf(a1.xy, a4.xy, a1.z, a3.x, a1.w, 0.0), B = poseOf(a2.xy, a4.zw, a2.z, a3.y, a2.w, 0.0);
        vec2 la = a0.xy - a1.xy, lb = a0.xy - a2.xy;
        vec3 pa = A.at + A.X * la.x + A.Y * la.y - A.Z * 0.010, pb = B.at + B.X * lb.x + B.Y * lb.y - B.Z * 0.010;
        float g = length(pb - pa), most = 0.026 + 0.105 * h.x * h.x;         // it holds this far, then parts
        if(g < 0.0025 || g > most * 2.6) return;
        float parted = smoothstep(most * 0.92, most * 1.04, g);
        float hold = parted > 0.0 ? 0.30 * exp(-2.4 * (g / most - 1.0)) : 1.0;   // the ends draw back to where they hang
        float e = min(s, 1.0 - s) * 2.0;                                    // 0 at an end .. 1 in the middle
        if(parted > 0.5) s = s < 0.5 ? s * hold : 1.0 - (1.0 - s) * hold;
        vec3 w = mix(pa, pb, s);
        vec3 side = vec3(h.xy - 0.5, 0.3 * (h.z - 0.5));
        w += side * g * 0.35 * sin(PI * s) + 0.0025 * vec3(sin(9.0 * s + TAU * h.x + 1.3 * u_time), cos(8.0 * s + TAU * h.y + u_time), 0.0) * sin(PI * s);
        float thick = 0.0016 * (0.5 + 0.9 * h.y) * sqrt(0.030 / (g + 0.020)) * (1.0 + 1.6 * sq(1.0 - e) * (1.0 - parted)) * mix(1.0, 0.8 + 0.8 * e, parted);
        float hd = length(w - vec3(0.0, 0.0, -0.12));
        float glint = pow(0.5 + 0.5 * sin(26.0 * s + TAU * h.z + 3.0 * w.x), 4.0);
        vec3 col = M * (0.10 + 0.55 * glint * (0.4 + 0.6 * SWELL) + 0.55 * ember_at(hd * hd) * HEART);
        float crowd = min(1.0, g * (parted > 0.5 ? hold : 1.0) / float(STEPS) / (thick * 1.77));
        seen(swung(w), thick, 0.0, col * crowd * smoothstep(0.0025, 0.008, g), p, radius, light);
        return;
    }
    id -= THREADS * STEPS;
    if(id < SPARKS){
        // ---- sparks: every kick shakes them out of the cracks it lifts
        int k = id / (SPARKS / KICKS), i = (id - k * (SPARKS / KICKS)) / 2;
        vec2 kick = kickAt(k);
        kick.x += (float(id & 1) - 0.5) * 0.25 * u_dt * u_weight;             // each is drawn twice a sub-sample, half a step apart: a streak, not beads
        vec3 h = rnd3(i, 11 + int(floor((u_time - kick.x) * 8.0 + 0.5))), g = rnd3(i, 57);     // (when it struck: the same all its life)
        vec4 a = row(int(h.x * 4096.0), 0);
        float r = length(a.xy), born = max(r - 0.33, 0.0) / 2.9 + 0.10 * g.z * g.z, t = kick.x - born, life = 0.55 + 1.1 * g.x * g.x;
        float many = 1.6 * kick.y * (0.15 + 0.85 * GAP + BURST) * mix(0.35, 1.0, u_big);
        if(t <= 0.0 || t > life || h.y > many * exp(-0.9 * r) || r > 1.7) return;
        vec2 dir;
        float drag = 0.30, way = drag * (1.0 - exp(-t / drag));
        // off the outer edge of the piece on the crack's inner side, wherever that is now, and away from it
        int j = int(h.x * 4096.0);
        vec4 A = row(j, 1), B = row(j, 2), plates = row(j, 4), of = row(j, 3);
        if(dot(A.xy, A.xy) > dot(B.xy, B.xy)){ A = B; plates = plates.zwxy; of = of.yxzw; }
        float rp = length(plates.xy), open = a.w < 1.5 ? ranLong(a.xy) : max(ranShort(a.xy), smoothstep(0.15, 0.6, looseness(four(of.x), rp, burstAt(rp))));
        if(h.y > many * exp(-0.9 * r) * open) return;                       // a crack that is not there yet has none
        Pose P = poseOf(A.xy, plates.xy, A.z, of.x, A.w, 0.0);
        vec3 w = P.at + P.X * (a.x - A.x) + P.Y * (a.y - A.y) + vec3(0.0, 0.0, 0.02);
        dir = normalize(w.xy + 1e-4);
        vec3 v = vec3(dir * (0.25 + 1.0 * g.y * g.y) + 0.35 * (g.zx - 0.5), 0.25 + 1.5 * h.z * h.z) * (0.6 + 0.7 * kick.y);
        w += v * way + vec3(0.0, -0.10, 0.0) * t * t;
        w.xy += 0.02 * vec2(sin(7.0 * t + TAU * g.x), cos(6.0 * t + TAU * g.y)) * t;
        float u = t / life;
        vec3 col = mix(M + 0.25, M, smoothstep(0.0, 0.2, u)) * (3.4 * exp(-2.6 * u) + 0.4) * (1.0 - u);
        seen(swung(w), 0.0008 + 0.0019 * pow(g.z, 6.0), length(v) * exp(-t / drag), 0.5 * col * (0.45 + 1.3 * g.y * g.y), p, radius, light);
        return;
    }
    id -= SPARKS;
    if(id < DUST){
        // ---- dust in the air before the sheet, always there, never much
        vec3 h = rnd3(id, 71), g = rnd3(id, 73);
        vec3 w = vec3((h.x - 0.5) * 5.4, (h.y - 0.5) * 3.4, -0.5 + 3.3 * h.z);
        float fl = u_flow * 0.05;
        w.xy += vec2(sin(fl * (1.0 + g.x) + TAU * g.y), cos(fl * (0.8 + g.y) + TAU * g.z)) * 0.22;
        w.y += 0.16 * sin(fl * 0.6 + TAU * h.z);
        float r = length(w.xy) + 1e-3;
        w.xy += w.xy / r * (0.05 * waves(r) + 0.30 * BURST * exp(-r));
        float tw = pow(0.5 + 0.5 * sin(u_time * (0.5 + 1.6 * g.z) + TAU * g.x), 6.0);
        float most = 0.09 + 0.18 * u_energy + 0.35 * BURST, on = smoothstep(most + 0.04, most, g.x * g.y);
        vec3 col = M * (0.03 + 1.5 * tw * (0.3 + 0.9 * u_high) + 1.1 * ember_at(dot(w, w) + 0.03) * HEART * sat(GAP + BURST)) * on;
        seen(swung(w), 0.0011 + 0.0016 * g.y * g.y, 0.0, col, p, radius, light);
    }
}
#endif
