/* meta
{"title": "Pressure", "family": "abstract", "roles": ["pick"], "energy": 3, "mood": [0.8, 0.4], "demo_palette": "static",
 "cover": "world", "disc": [0, 0, 0.3], "rings": ["none"],
 "ring_fx": {"shade": 0, "rays": 0, "dust": 0, "shock": 0, "rim": 0, "pulse": 0},
 "post": {"bloom": 0.7, "threshold": 0.9, "punch": 0.4, "flash": 0.05, "ca": 0.12}}
*/
// Pressure. A sheet of liquid metal on black glass, right across the frame, seen nearly edge-on in a dark studio,
// with sound pressing on it from below. The metal is a true mirror: near black, with razor lines where it catches the
// studio's strip lights, and the cover, which hangs as a lit panel behind the eye and dim on the far wall.
//   the waveform  is the sheet's front edge, 43 ms of it from side to side (waveAt).
//   the notes     stand up behind it in rows of peaks, bass in the middle and wide, highs at both sides and fine. A peak is
//                 its band's level now (levelAt); the rows behind have it a little later, so a note runs back over the sheet.
//   a hit         (HIT, THUD: read from the sound, see hear()) makes every light and peak jump on its frame, heaves up the
//                 middle, and sends a ridge out to both sides that glows as it goes. Beads fly off the crests.
//   a build-up    pulls the sheet flat, thin and taut, with a fine standing tremble in it.
//   a drop        turns the short peaks into rows of tall needles, up at once, for as long as it lasts.
//   the clock     one small hot bead on the glass in front of the edge, from the left at the start to the right at the end.
// The seed places the peaks and sets how many there are across.
//
// How it is drawn: one height field (height), met by each ray row by row (trace), with the normal from its slope and the
// mirrored ray traced once more against the metal. What a pixel cannot hold (the edge of a far needle) shows its mean.
const float D = 4.2, E = 0.56, Y0 = -0.36;       // the eye: distance from the front edge, height over the glass; where the glass's edge line sits
const float Z0 = 0.42, DZ = 0.34;                // first row of peaks behind the edge, and the rows' spacing
const float ZEND = 2.9;
const float COLA = 2.4, COLB = 0.92;             // columns: wide in the middle, narrow at the sides
float sq(float x){ return x * x; }
float cube(float x){ return x * x * x; }
float gauss(float x){ return exp(-x * x); }

float HIT, THUD, N, AMP, THICK, WAVE, KICK, HMAX, WIDE;             // set once a pixel in setup()

float colOf(float x){ x *= WIDE; return x * (COLA + COLB * abs(x)); }
float xOf(float s){ return 1.0 / WIDE * sign(s) * (sqrt(COLA * COLA + 4.0 * COLB * abs(s)) - COLA) / (2.0 * COLB); }
float bandAt(float x, float z){ return 0.045 + 0.86 * pow(sat(abs(x) * D / (D + z) / 1.78), 0.92); }

// The low end s seconds ago, smooth along s (cubic B-spline over the history's rows, two at a time).
float lowAt(float s){
    float r = s * 30.0 + 0.5, i = floor(r - 0.5), f = r - 0.5 - i;
    float a = textureLod(u_spec, vec2(0.13, (i - 0.5) / 128.0), 1.0).r;
    float b = textureLod(u_spec, vec2(0.13, (i + 0.5) / 128.0), 1.0).r;
    float c = textureLod(u_spec, vec2(0.13, (i + 1.5) / 128.0), 1.0).r;
    float d = textureLod(u_spec, vec2(0.13, (i + 2.5) / 128.0), 1.0).r;
    float g = 1.0 - f;
    return (g * g * g * a + (3.0 * f * f * f - 6.0 * f * f + 4.0) * b + (3.0 * g * g * g - 6.0 * g * g + 4.0) * c + f * f * f * d) / 6.0;
}
// The ridge a kick sends out from the middle: where the low end jumped, that long ago. It is a crest, never a table: the
// harder the jump the higher, with no ceiling to flatten it.
const float RUN = 6.2;
float crest(float jump){ jump = max(jump - 0.03, 0.0); return 2.4 * jump * sqrt(jump); }
float ridgeAt(float r){ float s = r / RUN; return crest(lowAt(s) - lowAt(s + 0.045)) * exp(-0.40 * r); }
float ridgeOf(float r){                          // the same for a whole peak: two looks at the history will do
    float s = r / RUN;
    return crest(specSoft(0.13, s / 4.267, 1.0) - specSoft(0.13, (s + 0.045) / 4.267, 1.0)) * exp(-0.40 * r);
}

// The live waveform, 43 ms from edge to edge: a cubic B-spline through means of 9 samples, 11 samples apart, so that the
// metal it shapes has no crease for a reflection to break on. g_far is the same with only its longer waves (spans of 43
// samples): what is left of it a little way back in the sheet. Their numbers are kept while a ray stays between them.
// What is slower than a swing and a half across the frame is nearly all taken out (slow, in setup): it would lift the
// whole edge off the glass.
const float WG = 93.0, WF = 24.0;                // spans across
int g_wkey = -99999, g_fkey = -99999;
vec4 g_w, g_far, slow;
float mean(float u, float wide){
    float s = 0.0;
    for(int i = 0; i < 5; i++){ vec2 w = wave(u + (float(i) - 2.0) * wide); s += w.x + w.y; }
    return 0.1 * s;
}
void unslow(){
    slow = vec4(0.0);
    for(int i = 0; i < 40; i++){
        float u = (float(i) + 0.5) / 40.0;
        vec2 w = wave(u);
        slow += (w.x + w.y) * vec4(0.5, cos(PI * u), cos(TAU * u), cos(3.0 * PI * u));
    }
    slow *= vec4(1.0, 0.92, 0.80, 0.55) / 40.0;
}
vec4 spline(float f){ float g = 1.0 - f; return vec4(g * g * g, 3.0 * f * f * f - 6.0 * f * f + 4.0, 3.0 * g * g * g - 6.0 * g * g + 4.0, f * f * f) / 6.0; }
float waveAt(float x, float back){               // back: 0 at the edge, 1 where only the long waves are left
    float u = 0.5 + x / 3.62, s = 0.0;
    if(back < 1.0){
        float r = u * WG, i = floor(r);
        if(int(i) != g_wkey){ g_wkey = int(i); for(int k = 0; k < 4; k++) g_w[k] = mean((i - 1.0 + float(k)) / WG, 2.0 / 1024.0); }
        s = dot(g_w, spline(r - i)) * (1.0 - back);
    }
    if(back > 0.0){
        float r = u * WF, i = floor(r);
        if(int(i) != g_fkey){ g_fkey = int(i); for(int k = 0; k < 4; k++) g_far[k] = mean((i - 1.0 + float(k)) / WF, 8.0 / 1024.0); }
        s += dot(g_far, spline(r - i)) * back;
    }
    s -= dot(slow, vec4(1.0, cos(PI * u), cos(TAU * u), cos(3.0 * PI * u)));
    return s * smoothstep(-0.01, 0.03, u) * smoothstep(1.01, 0.97, u);
}

// A band's own level, on its frame. It is set against its neighbours of the last quarter second, so that what is loud
// stands up out of what is not, and a loud part is never one level mass.
// It starts up on its frame, is there two frames later and sinks back as metal would, over a third of a second (the owner, of the first
// draft: "a little too responsive").
float levelAt(float f, float age){
    float a = max(max(0.62 * specSoft(f, age, 1.2), 0.92 * specSoft(f, age + 0.0070, 1.4)), 0.74 * specSoft(f, age + 0.036, 2.1));
    float m = specSoft(f, age, 4.0);
    return pow(sat((a - 0.12) / 0.86 + 0.95 * (a - m)), 2.05);
}

// Four peaks round a point, kept while a ray stays among them.
ivec2 g_key = ivec2(-99999);
vec4 g_a[4];                                     // column, row, height, level
void peaks(int j, int m){
    g_key = ivec2(j, m);
    for(int k = 0; k < 4; k++){
        int row = j + k / 2;
        float odd = float(row & 1), c = floor((float(m) * 0.5) - 0.5 * odd + 0.01) + float(k & 1) + 0.5 * odd;
        vec3 h = hash33(vec3(c * 2.0, row, floor(u_seed * 97.0)));
        float z = Z0 + float(row) * DZ, x = xOf(c), xs = abs(x);
        float lv = 0.0, hi = 0.0;
        if(row >= 0 && z < ZEND){
            float age = (z - Z0) * 0.13 / 4.267, f = bandAt(x, z);
            lv = levelAt(f, age);
            float back = mix(exp(-1.05 * (z - Z0)), exp(-0.30 * (z - Z0)), N) * exp(-1.1 * (z - Z0) * smoothstep(0.7, 1.7, xs));
            hi = AMP * lv * back * (0.86 + 0.28 * h.z);
            hi += (0.34 + 0.12 * N) * ridgeOf(length(vec2(x, 1.3 * (z - Z0)))) * AMP * mix(exp(-z), 1.0, N);
            hi += KICK * gauss(x / 0.42) * gauss((z - Z0) / 0.7);
            hi += 0.42 * N * sq(u_impact) * (0.1 + 1.5 * h.x) * exp(-0.6 * (z - Z0));                // the drop: up at once, all along
            hi = 1.25 * (1.0 - exp(-hi / 1.25));
        }
        g_a[k] = vec4(c + 0.16 * (h.x - 0.5), float(row), hi, lv);
    }
}
float shape(float r2, float tall){               // a short one is slim too: a blunt hill shows a light as a ring, a slim one as a streak
    float r = sqrt(r2) / (0.92 * mix(0.62, 1.0, max(N, sat(tall / 0.75))));
    if(r >= 1.0) return 0.0;
    float dome = cube(1.0 - r * r);
    float e = 0.05, t = 1.0 - (sqrt(r * r + e * e) - e) / (sqrt(1.0 + e * e) - e);
    return mix(dome, t * t * t, 0.88 + 0.12 * N);
}

float g_heat, g_lit;                             // at the last height(): how hot the metal is there; how much light its band gives it
float height(float x, float z){
    g_heat = 0.0; g_lit = mix(1.35, 0.34, smoothstep(0.10, 0.22, z));     // the edge is lit, the sheet behind it lies dark
    if(z <= 0.0) return 0.0;
    float e = z < 0.13 ? sqrt(max(1.0 - sq(1.0 - z / 0.13), 0.0)) : 1.0;
    float h = THICK;
    if(z < 0.48){
        float f = 1.0 - smoothstep(0.08, 0.47, z);                   // the edge's height runs out into the sheet
        float rg = ridgeAt(sqrt(x * x + 0.02)), v = WAVE * waveAt(x, smoothstep(0.06, 0.24, z));
        v /= sqrt(1.0 + sq(v / (v > 0.0 ? 0.42 : 0.20)));           // soft limits: no shoulders over, and it never leaves the glass
        h += v * f + 0.34 * AMP * rg * gauss(max(z - 0.10, 0.0) / 0.16);
        g_heat = 0.75 * rg * gauss((z - 0.09) / 0.045) * (0.3 + 0.7 * u_big);
    }
    h *= e;
    float s = colOf(x), zr = (z - Z0) / DZ;
    ivec2 key = ivec2(int(floor(zr)), int(floor(2.0 * s)));
    if(key != g_key) peaks(key.x, key.y);
    for(int k = 0; k < 4; k++){
        float w = shape(sq(g_a[k].x - s) + sq(g_a[k].y - zr), g_a[k].z);
        h += g_a[k].z * w;
        g_lit = mix(g_lit, 0.35 + 1.9 * g_a[k].w, sat(3.0 * w));
        g_heat = max(g_heat, cube(w) * cube(w) * g_a[k].w);
    }
    return h;
}
vec3 normalAt(float x, float z, float e){
    float a = height(x + e, z), b = height(x - e, z), c = height(x, z + e), d = height(x, max(z - e, 0.0));
    return normalize(vec3(b - a, 2.0 * e, (d - c) * 2.0 * e / (e + z - max(z - e, 0.0))));
}

// Every hard hit, told from the sound itself, since u_kick is all but nothing for most of them: a rise of the whole
// spectrum within three frames (HIT), or of the low end alone (THUD). Full on its frame, all but gone in a sixth of a second.
void hear(){
    float T[15], L[15];
    for(int k = 0; k < 15; k++){
        float a = float(k) / 255.0, s = 0.0;
        for(int i = 0; i < 6; i++) s += specAt((float(i) + 0.5) / 6.0, a);
        T[k] = s / 6.0;
        L[k] = 0.5 * (specAt(0.10, a) + specAt(0.15, a));
    }
    HIT = THUD = 0.0;
    for(int k = 0; k < 12; k++){
        float w = exp(-float(k) / 5.5);
        HIT = max(HIT, w * smoothstep(0.045, 0.17, T[k] - T[k + 3]));
        THUD = max(THUD, w * smoothstep(0.13, 0.42, L[k] - L[k + 3]));
    }
    HIT = max(HIT, u_kick);
    THUD = max(THUD, u_kick);
}
void setup(){
    hear();
    unslow();
    N = max(u_drop, smoothstep(0.0, 0.6, u_impact)); WIDE = mix(0.88, 1.16, u_seed);
    float loud = 0.45 + 0.55 * smoothstep(0.1, 0.9, u_energy);
    AMP = mix(1.4 * loud, 1.55 + 0.35 * sq(u_impact), N) * (1.0 - 0.80 * u_build);
    THICK = 0.20 - 0.05 * u_build;
    WAVE = mix(0.62, 0.27 + 0.05 * N, smoothstep(0.15, 0.60, u_energy)) * (0.62 + 0.42 * HIT) * (1.0 - 0.6 * u_build);
    AMP *= 1.0 + 0.24 * HIT;
    KICK = THUD * (0.15 + 0.30 * u_big) * (1.0 - 0.7 * u_build);
    HMAX = 1.45 * min(AMP + KICK, 1.0) + THICK + 0.24;
}

// ---- the studio
vec3 even(vec3 c){ return c / max(0.04, 0.75 * max(c.r, max(c.g, c.b)) + 0.4 * luma(c)); }
float bar(float u, float w, float b){ return (1.0 - smoothstep(max(w - b, 0.0), w + b, abs(u))) * w / (w + 0.5 * b); }

vec3 backWall(vec2 w, float lod){                // the cover on the far wall, as wide as the frame there
    vec2 q = 0.5 + vec2(w.x, w.y - 1.1) / 10.3;
    vec3 c = art_cap(art_soft(q, lod) * art_gain(0.022), 0.09);
    vec2 e = abs(q - 0.5);
    return c * smoothstep(0.52, 0.30, e.x) * smoothstep(0.1, 3.3, w.y) * 1.15 * (0.45 + 0.35 * u_energy + 0.6 * u_drop) * (1.0 - 0.3 * u_build);
}
vec3 studio(vec3 P, vec3 r, float b){
    float beat = mix(1.00, 0.62, smoothstep(0.15, 0.60, u_energy)) + 2.6 * HIT * (0.35 + 0.65 * u_big);          // the lights jump with a kick: thin lines, not the room
    vec3 key = mix(even(C_HOT), vec3(1.0), 0.45) * beat, la = even(C_MID) * beat, lb = even(C_HI) * beat;
    vec3 c = C_BG * 0.05;
    vec3 inv = 1.0 / (abs(r) + 1e-5) ;
    float tx = (7.0 - P.x * sign(r.x)) * inv.x, ty = r.y > 0.0 ? (5.0 - P.y) * inv.y : 1e5;
    float tz = (8.0 - P.z * sign(r.z)) * inv.z, t = min(tx, min(ty, tz));
    vec3 H = P + r * t;
    float w = b * t + 0.02;
    float gain = 1.0;
    if(r.y < 0.0 && P.y * inv.y < t){            // down onto the glass, which gives the room back, dimmer
        P += r * (P.y * inv.y); r.y = -r.y; gain = 0.45;
        ty = (5.0 - P.y) * inv.y; tx = (7.0 - P.x * sign(r.x)) * inv.x; tz = (8.0 - P.z * sign(r.z)) * inv.z;
        t = min(tx, min(ty, tz)); H = P + r * t;
    }
    if(t == ty){
        float len = 1.0 - smoothstep(5.0, 6.4, abs(H.x)), glide = 0.55 * sin(0.093 * u_time + 1.0) + 0.22 * sin(0.21 * u_time);     // the lights go slowly to and fro over it
        c += key * 6.0 * bar(H.z + 5.6 + glide, 0.10, w) * len;
        c += la * 2.2 * bar(H.z + 2.2 - 0.7 * glide, 0.35, w) * len * (0.35 + 0.65 * smoothstep(-0.5, 0.5, sin(H.x * 2.1 + 1.0 + 0.07 * u_time)));
        c += lb * 3.0 * bar(H.z - 1.6 + 0.8 * glide, 0.08, w) * len;
        c += key * 1.2 * bar(H.z - 5.0, 0.30, w) * len;
    } else if(t == tz){
        if(r.z > 0.0){
            c += backWall(H.xy, 1.6 + log2(1.0 + 60.0 * w)) * 2.6;
            c += key * 3.0 * bar(H.y - 3.9, 0.06, w) * (1.0 - smoothstep(3.5, 5.0, abs(H.x)));
        } else {
            vec2 q = 0.5 + vec2(H.x, H.y - 2.3) / vec2(13.0, 5.2);
            vec2 e = smoothstep(vec2(0.0), vec2(0.06), q) * smoothstep(vec2(1.0), vec2(0.94), q);
            c += art_cap(art_soft(q, 1.0 + log2(1.0 + 60.0 * w)) * art_gain(0.08), 0.5) * e.x * e.y;
        }
    } else {
        vec3 tint = r.x > 0.0 ? lb : la;
        float up = smoothstep(0.2, 0.9, H.y) * (1.0 - smoothstep(3.9, 4.8, H.y));
        c += tint * 3.2 * bar(H.z + 3.0, 0.22, w) * up;
        c += mix(tint, key, 0.6) * 3.5 * bar(H.z - 2.0, 0.07, w) * up;
    }
    return c * gain;
}

// ---- tracing. A ray runs back over the sheet, near level; it is looked at row by row, on each row's own crest line,
// so an outline is exact, and the crossing is then closed in on.
const float FR[5] = float[5](0.0, 0.16, 0.40, 0.64, 0.86);
const float LP[8] = float[8](0.002, 0.012, 0.03, 0.055, 0.085, 0.12, 0.18, 0.26);
float trace(vec3 o, vec3 d){                     // d.z = 1: returns the z it meets the metal at, or -1
    float zp = 0.0;
    int n = 8 + 5 * int((ZEND - Z0) / DZ);
    for(int i = 0; i < n; i++){
        float z = i < 8 ? LP[i] : Z0 + DZ * (float((i - 8) / 5) + FR[(i - 8) % 5]);
        float y = o.y + d.y * (z - o.z);
        if(y > HMAX){
            if(d.y >= 0.0) return -1.0;
            zp = z; continue;
        }
        if(y < height(o.x + d.x * (z - o.z), z)){
            float a = zp, b = z;
            for(int k = 0; k < 7; k++){
                float m = 0.5 * (a + b);
                if(o.y + d.y * (m - o.z) < height(o.x + d.x * (m - o.z), m)) b = m; else a = m;
            }
            return b;
        }
        zp = z;
    }
    return -1.0;
}

vec3 heatOf(float h){ return mix(even(C_MID), even(C_HOT), smoothstep(0.55, 1.0, h)) * h; }

// What the metal at P shows in direction r: the metal itself where that is in the way, else the room.
vec3 mirrored(vec3 P, vec3 n, vec3 r, float b, vec3 mean, float coarse){
    vec3 o = P + n * 0.004;
    float t = 0.012, clear_ = 1.0;                                   // clear_: how far the ray keeps off the metal, for a soft edge
    vec3 near = vec3(0.0);                                           // coarse: a pixel holds too many places of the metal it would show: their mean
    if(r.y < 0.9) for(int i = 0; i < 18; i++){
        vec3 q = o + r * t;
        if(q.y > HMAX || q.z < 0.0 || q.z > ZEND) break;
        float gap = q.y - height(q.x, q.z);
        if(gap < 0.0){
            float hot = g_heat;
            vec3 n2 = normalAt(q.x, q.z, 0.006);
            vec3 r2 = reflect(r, n2);
            if(r2.y < 0.0) r2.y = -0.3 * r2.y;
            near = mix(studio(q, normalize(r2), 0.10 + 2.0 * b) * 0.55 + heatOf(hot) * 0.5, mean, coarse);
            clear_ = 0.0;
            break;
        }
        clear_ = min(clear_, 6.0 * gap / (t + 0.02));
        t += max(0.45 * gap, 0.014);
    }
    return near + (clear_ > 0.0 ? studio(P, r, b) * smoothstep(0.0, 1.0, clear_) : vec3(0.0));
}

// ---- loose metal: beads thrown off the crests, and the song's clock. o + d * (z - o.z) meets a ball at c: its z, or 1e5.
float ball(vec3 o, vec3 d, vec3 c, float r){
    vec3 q = o + d * (c.z - o.z) - c;
    float a = dot(d, d), b = dot(q, d), k = b * b - a * (dot(q, q) - r * r);
    return k > 0.0 ? c.z + (-b - sqrt(k)) / a : 1e5;
}
// They stand still within a frame: sub-samples of a small quick bead are copies side by side, not a blur.
float frameTime(){ return floor(u_time / u_dt + 0.5) * u_dt; }
const float LIFE = 0.75, SLOTS = 7.0;
// Every column of the first two rows has seven places for a bead, let go in turn. One that is let go as its band jumps, or as a
// kick's ridge goes by, is a bead of metal and flies; the others are nothing. It falls back in and is gone.
void beads(vec3 o, vec3 d, inout float z, inout vec3 n, inout float glows){
    for(int row = 0; row < 2; row++){
        float zc = Z0 + DZ * float(row), odd = 0.5 * float(row), X = o.x + d.x * (zc - o.z), Y = o.y + d.y * (zc - o.z);
        if(Y < 0.0 || Y > 2.2) continue;
        float c0 = floor(colOf(X) - odd + 0.5) + odd;
        for(int k = 0; k < 3; k++) for(float j = 0.0; j < SLOTS; j++){
            float c = c0 + float(k - 1);
            float turn = frameTime() / LIFE + j / SLOTS + hash21(vec2(c * 2.0, row)), a = fract(turn) * LIFE;
            vec3 h = hash33(vec3(c * 2.0, floor(turn), j + 20.0 * float(row)));
            float x0 = xOf(c), x = x0 + (h.x - 0.5) * 0.65 * a, r = 0.009 + 0.021 * h.y * h.y * h.y;
            if(abs(x - X) > 1.5 * r) continue;
            float f = bandAt(x0, zc), lv = specAt(f, a / 4.267), was = specAt(f, (a + 0.06) / 4.267);
            float low = specAt(0.13, (a + abs(x0) / RUN) / 4.267) - specAt(0.13, (a + abs(x0) / RUN + 0.055) / 4.267);
            float on = max(smoothstep(0.10, 0.28, lv - was) * smoothstep(0.40, 0.75, lv), 0.8 * smoothstep(0.15, 0.40, low)) * (0.35 + 0.65 * max(u_big, N));
            on *= 1.0 - u_build;
            r *= smoothstep(0.10, 0.45, on) * (1.0 - smoothstep(0.62, LIFE, a));
            if(r < 0.002) continue;
            float y = THICK + AMP * 0.55 * lv * lv + (1.1 + 2.3 * h.z * on) * a - 4.6 * a * a;
            vec3 C = vec3(x, y, zc + (h.y - 0.5) * 0.2);
            float zz = ball(o, d, C, r);
            if(zz < z){ z = zz; n = (o + d * (zz - o.z) - C) / r; glows = 1.0 - a / LIFE; }
        }
    }
}
vec4 clockBall(){ return vec4(mix(-1.52, 1.52, progress()), 0.028, -0.34, 0.028); }

vec4 scene(vec2 p, vec2 uv){
    setup();
    float yp = p.y - Y0, px = 2.0 / u_res.y;
    float sway = 0.34 * sin(0.105 * u_time + TAU * u_seed) * smoothstep(0.0, 6.0, u_time);   // the eye drifts from side to side; the front edge stays where it is
    vec3 eye = vec3(sway, E, -D), d = vec3(p.x - sway, yp - E, D) / D;  // d.z = 1
    float below = 0.0, z0 = -D;
    vec3 o = eye;
    vec4 cb = clockBall();
    float zc = ball(eye, d, cb.xyz, cb.w);                           // the clock, on the glass in front of the edge
    if(yp < 0.0 && zc > 1e4){                                                    // under the edge: the glass, and what it mirrors
        float tg = -E / d.y;
        o = eye + d * tg;
        below = 1.0; d.y = -d.y;
    }
    float z = 1e5;
    vec3 n = vec3(0.0, 1.0, 0.0);
    float hot = 0.0, lit = 1.0;
    int what = 0;                                                    // 1 the sheet, 2 a bead, 3 the clock
    if(zc > 1e4){
        z = trace(o, d);
        if(z < 0.0) z = 1e5; else what = 1;
        float was = z;
        beads(o, d, z, n, hot);
        if(z < was) what = 2;
        if(below > 0.5) zc = ball(o, d, cb.xyz, cb.w);
    }
    if(zc < 1e4){ z = zc; what = 3; n = (o + d * (z - o.z) - cb.xyz) / cb.w; }
    vec2 far_ = (o + d * (8.0 - o.z)).xy;
    vec3 bg = C_BG * 0.02 + backWall(far_, 2.9);
    // light low behind the sheet, broken by haze: the peaks stand dark before it
    float low_ = exp(-max(far_.y, 0.0) / 0.95), drift = fbm(vec2(0.42 * far_.x + 0.022 * u_time, 0.9 * far_.y - 0.012 * u_time) + 5.0 * u_seed);
    bg += mix(even(C_MID), even(C_HI), sat(0.5 + 0.13 * far_.x)) * low_ * (0.25 + 1.5 * drift * drift) * (0.020 + 0.030 * u_energy + 0.030 * u_drop) * (1.0 - 0.6 * u_build) * smoothstep(5.8, 1.5, abs(far_.x));
    vec3 col = bg;
    bool hit = what > 0;
    vec3 P = o + d * ((hit ? z : 0.0) - o.z), rd = normalize(d);
    if(what == 1){
        float foot = px * (D + z) / D;
        height(P.x, z); hot = g_heat; lit = g_lit * (1.0 + 1.4 * ridgeAt(length(vec2(P.x, 0.1))) * (0.3 + 0.7 * u_big));
        n = normalAt(P.x, z, max(0.002, 0.8 * foot));
        // a tremble too fine for the shape: hats run over the metal, and a build-up stands in it
        float kx = 64.0, fine = exp(-sq(kx * foot * 0.8)) * (0.010 * u_high + 0.06 * u_build) * (1.0 - smoothstep(0.1, 0.5, hot));
        n.x += fine * sin(kx * P.x) * cos(44.0 * u_time) * cos(9.0 * P.z);
        n = normalize(n);
        if(dot(n, rd) > -0.01) n = normalize(n - rd * (dot(n, rd) + 0.01));
    }
    vec3 r = reflect(rd, n);
    float blurMin = 0.0;
    if(what > 1) blurMin = 0.02;
    float bend = max(length(dFdx(r)), length(dFdy(r))), blur = blurMin + min(0.30 * bend, 0.20);   // how much of the room one pixel holds
    if(hit){
        float cosv = sat(-dot(rd, n)), F = 0.55 + 0.45 * pow(1.0 - cosv, 5.0);
        // where that is a good part of it, as down the edge of a needle, no line in it can be told: its mean is shown
        float all = smoothstep(0.18, 0.75, bend);
        vec3 mean = (0.045 * even(C_MID) + 0.03 * even(C_HI)) * (0.7 + 0.5 * HIT) + (bend > 0.008 ? 0.7 * studio(P, r, 0.40) : vec3(0.0));
        vec3 c = mix(all < 1.0 ? mirrored(P, n, r, blur, 0.6 * mean, smoothstep(0.008, 0.06, bend)) : mean, mean, all) * F * lit * mix(vec3(1.0), even(C_MID), 0.12);
        if(what == 1) c += heatOf(sq(hot)) * (0.9 + 0.5 * N);
        if(what == 2) c = c * 1.6 + even(C_MID) * sq(hot) * (0.15 + 1.6 * sq(sq(cosv)));
        if(what == 3) c += even(C_MID) * (0.03 + 1.3 * sq(sq(sq(cosv))));
        c *= exp(-max(z, 0.0) * (0.34 + 0.9 * smoothstep(0.8, 1.9, abs(P.x))));
        col = mix(bg, c, 1.0 - smoothstep(2.0, 2.8, z));
    }
    if(below > 0.5){
        float dist = -o.z;
        col *= (hit ? 0.42 : 0.12) * exp(-0.35 * max(dist, 0.0) - 0.6 * max(hit ? P.y : 0.6, 0.0));
        col += even(C_MID) * 0.05 * glow(length((o.xz - cb.xz) * vec2(1.0, 0.8)), 0.05);
    }
    return vec4(max(col, 0.0), 0.0);
}
