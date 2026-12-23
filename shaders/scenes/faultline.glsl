/* meta
{"title": "Faultline", "family": "abstract", "roles": ["pick"], "energy": 3, "mood": [0.8, 0.4], "demo_palette": "static",
 "cover": "world", "disc": [0.0, 0.0, 0.3], "rings": ["none"], "particles": 201344,
 "ring_fx": {"shade": 0, "rays": 0, "dust": 0, "shock": 0, "rim": 0, "pulse": 0},
 "post": {"bloom": 0.72, "threshold": 0.85, "vignette": 0.42, "ca": 0.22, "punch": 0.5, "flash": 0.1}}
*/
// Faultline. A pane of dark glass with a crack straight across it, and the song is what presses through.
//
//   The seam: its two lips are the live waveform, the left channel the upper one, the right the lower one turned over,
//   so a swing of the wave opens it on both sides. Between them is the light.
//   The notes: spikes stand out of both lips, bass in the middle, hats at both ends. Each has a band of its own, is as
//   tall as that band is loud on this very frame, and is down again in a seventh of a second. A note that starts
//   throws sparks at its own place.
//   A kick: a front leaves the middle and runs along the seam to both ends in a third of a second. It opens the lips,
//   lifts the spikes as it passes, and splits the glass: cracks fork off it, glow and die.
//   A snare (or a clap, a stab) goes through the pane everywhere at once: the whole seam flares and cracks shoot off it.
//   A build-up: the seam is squeezed to a taut hair that hums, the spikes are pulled in, the dark closes on it.
//   A drop: the pane is ripped open on that frame. The two halves stand apart, thick, torn edges to the light, and the
//   cover is far behind them, burning, moving slowly against the edges. The edges are still the waveform, and threads of
//   the seam's energy hold them together: one for each band, joined while its note sounds, torn when it dies. When it is
//   over the gap draws shut from the ends.
//   The clock: one loose splinter of glass, turning, that crosses above the seam once, left to right.
//
// The full-screen stage draws the glass, the seam and the spikes; the points (WF_VERTEX) draw the cracks and the sparks.

#define PX (2.0 / u_res.y)
float sq(float x){ return x * x; }
float bell(float x){ return exp(-x * x); }
float asp(){ return u_res.x / u_res.y; }
float salt(){ return floor(u_seed * 997.0); }

// ---- the music. The last kick and the last snare: the age is the frame's, the same for every sub-sample; a lip that moved between
// them would be drawn as four lines side by side.
#define KICK  u_struck[0]
#define SNARE u_struck[1]
float kickAge(){ return max(KICK.y, 0.0); }
float snareAge(){ return max(SNARE.y, 0.0); }
float snareForce(){ return SNARE.z * (0.30 + 0.40 * SNARE.w + 0.40 * u_big); }
float snap(){ return 0.62 * snareForce() * smoothstep(0.10, 0.55, snareForce()) * exp(-snareAge() / 0.110); }
float kickForce(){ float k = KICK.z * (0.42 + 0.38 * KICK.w + 0.35 * u_big); return k * (0.45 + 0.55 * smoothstep(0.15, 0.75, k)); }

float bandOf(float x){ return 0.045 + 0.80 * pow(min(abs(x) / asp(), 1.1), 0.92); }        // bass in the middle, hats at both ends
// A band's level now, against what is round it and against what it was itself a moment ago: in a loud mix every band is
// up, and only these two still tell one from another. So a loud one stands clear and its quiet neighbours lie low.
// It starts up on its frame, is there two frames later and takes a third of a second to go (the owner, of the first draft: "a little too
// responsive").
float noteOf(float f){
    float now = max(max(max(0.66 * specSoft(f, 0.0, 1.2), 0.86 * specSoft(f, 0.0045, 1.2)), 0.96 * specSoft(f, 0.0100, 1.3)), max(0.80 * specSoft(f, 0.030, 1.8), 0.62 * specSoft(f, 0.052, 2.2)));
    float round_ = 0.25 * (specSoft(f - 0.05, 0.0, 2.6) + specSoft(f + 0.05, 0.0, 2.6) + specSoft(f - 0.11, 0.0, 3.0) + specSoft(f + 0.11, 0.0, 3.0)), was = specSoft(f, 0.10, 3.5);
    return pow(sat((0.56 * now + 1.7 * (now - round_) + 0.35 * (now - was) - 0.20) / 0.70), 1.75);
}
float glowOf(float x){ return sq(specSoft(bandOf(x), 0.06, 5.0)); }                       // broad light: half a second, thirty bands

// The front of the kicks at x. The newest one is exact; those before it that are still under way are read from the low
// end's history, where each of them still stands as a rise.
const float RUN = 4.0;
float lowAt(float age){ return 0.5 * (specSoft(0.06, age / 4.267, 0.0) + specSoft(0.12, age / 4.267, 0.0)); }
float frontAt(float x){
    float z = 0.22 + kickAge() * RUN - abs(x);
    float now = kickForce() * smoothstep(-0.09, 0.03, z) * exp(-max(z, 0.0) / 0.36) * (1.0 + 0.25 * exp(-kickAge() / 0.05));
    float a = max(abs(x) - 0.22, 0.0) / RUN;
    float old = a > KICK.y + 0.07 ? 0.55 * smoothstep(0.07, 0.36, lowAt(a) - lowAt(a + 0.06)) * (0.35 + 0.65 * u_energy) : 0.0;
    return max(now, old);
}

float fanOut(){ return 0.11 + 0.20 * fract(u_seed * 3.7); }                    // the song's own: how far the spikes lean out, how many there are
float cells(){ return 40.0 + floor(14.0 * fract(u_seed * 7.3)); }
float taut(){ return sq(smoothstep(0.0, 0.9, u_build)); }
// How far open the pane is at x. It tears from the middle out within a few frames, and shuts from the ends in.
float ripped(float x){
    float o = max(u_drop, u_impact), t = abs(x) / asp();
    return smoothstep(0.0, 1.0, sat(o * 1.55 - 0.55 * t)) * (1.0 + 0.22 * sq(u_impact) - 0.10 * u_drop * (1.0 - u_level));
}

// ---- the seam
float tooth(float x, float n){                                               // a line of straight pieces, -1..1
    x = x * n + 37.0; float i = floor(x);
    return mix(hash21(vec2(i, n + salt())), hash21(vec2(i + 1.0, n + salt())), x - i) * 2.0 - 1.0;
}
// where a splinter of the pane has broken out, or stands on: steep on one side, long on the other
float chip(float x){
    float g = x * 3.4 + 60.0, i = floor(g), u = g - i;
    vec3 h = hash23(vec2(i, 300.0 + salt()));
    float at = 0.15 + 0.7 * h.x, tri = u < at ? u / at : (1.0 - u) / (1.0 - at);
    return (h.y < 0.5 ? -0.075 : 0.060) * (0.3 + 0.7 * h.z) * tri + 0.010 * tooth(x, 71.0);
}
float seam(float x){                                                         // where the crack runs
    return 0.030 * tooth(x, 1.7) + 0.011 * tooth(x, 6.0) + 0.018 * (u_seed - 0.5) * x;
}
vec2 waveAt(float x){
    float u = 0.5 + 0.49 * x / asp();
    vec2 w = 0.125 * textureLod(u_wave, vec2(u, 0.5), 0.0).rg;               // without its hiss
    for (int i = 1; i <= 7; i++){
        float o = 0.0021 * float(i);
        w += (0.125 - 0.0156 * float(i)) * (textureLod(u_wave, vec2(u - o, 0.5), 0.0).rg + textureLod(u_wave, vec2(u + o, 0.5), 0.0).rg);
    }
    return w;
}
// The torn edge without the music: x the upper one's height over the crack's middle, y the lower one's.
vec2 edge(float x, float rip){
    vec2 torn = vec2(tooth(x, 13.0) + 0.5 * tooth(x, 41.0), tooth(x + 9.0, 14.0) + 0.5 * tooth(x + 9.0, 37.0));
    return rip * (0.365 + 0.030 * torn + vec2(chip(x), chip(x + 5.0)));
}
// How much is starting to sound right now, over all bands, about 0..1.
float STIR = 0.0;
float stirred(){
    float a = 0.0;
    for (int i = 0; i < 8; i++){
        float f = 0.07 + 0.105 * float(i);
        a += max(specSoft(f, 0.0, 1.6) - specSoft(f, 0.0125, 1.6), 0.0);
    }
    return sat(a * 1.6);
}
// How far the two lips stand from the middle of the crack: x up, y down.
vec2 lips(float x, float rip, float front){
    float t = taut();
    vec2 w = waveAt(x) * (0.56 + 0.22 * STIR) * mix(0.135, mix(0.165, 0.080, smoothstep(0.25, 1.0, abs(x) / asp())), rip) * (1.0 + mix(1.2, 1.2, rip) * front + mix(0.5, 0.2, rip) * snap()) * (1.0 - 0.93 * t);
    // (what starts to sound drives it wider, so it thrashes on a note and rests between them; a kick more, as its front goes by)
    vec2 most = mix(vec2(mix(0.26, 0.15, rip)), vec2(0.24), step(vec2(0.0), w));   // as far as it goes: in a drop the lips never shut
    w = most * tanh(w / most);
    w += t * 0.0040 * sin(x * vec2(61.0, 67.0) + u_time * vec2(97.0, -89.0)) * cos(x * 2.1);   // the hum of the taut line
    vec2 torn = vec2(tooth(x, 13.0) + 0.5 * tooth(x, 41.0), tooth(x + 9.0, 14.0) + 0.5 * tooth(x + 9.0, 37.0));
    float g = 0.0026 * (1.0 - 0.8 * t) + (0.016 * u_level * (1.0 - rip) + 0.135 * front + 0.045 * snap() * (0.6 + 0.8 * abs(tooth(x, 3.0)))) * (1.0 - t);
    vec2 h = g + w + torn * ((0.0022 + 0.30 * abs(w)) * (1.0 - t) * (1.0 - rip) + 0.008 * front) + edge(x, rip);
    float k = 0.0045 * (1.0 - 0.75 * t) + 0.02 * rip;                        // they never pass through each other
    return 0.5 * (h + sqrt(h * h + k * k)) + 0.0010 * (1.0 - 0.6 * t);
}

// ---- colours: the song's
vec3 dye(vec3 c){ return c / max(0.035, 0.80 * max(c.r, max(c.g, c.b)) + 0.45 * luma(c)); }
vec3 deep(vec3 c){ c = dye(c); return dye(mix(c, c * c, 0.60)); }
vec3 inkBody(){ return deep(C_MID); }
vec3 inkFar(){ return deep(mix(C_LOW, C_MID, 0.35)); }
vec3 inkHi(){ return deep(C_HI); }
vec3 inkHot(){ return mix(deep(mix(C_HOT, C_MID, 0.25)), vec3(1.0), 0.16); }

#ifdef WF_VERTEX
// ================================================================================================ the points
const int CRACKS = 56, KICKS = 32, CRACK_N = 1024, SPARKS = 24000, TAIL = 6;

vec3 lineFlux(vec3 c, float ds, inout float r){ r = max(r, 0.62 * ds); return c * (0.56419 * ds / r); }

// The way from (0,0) to (1,0), broken near its middle again and again.
vec3 route(float x, float key, float rough){
    vec2 lo = vec2(0.0), hi = vec2(1.0, 0.0);
    float cell = 1.0, share = 1.0;
    for (int j = 0; j < 7; ++j){
        vec2 r = hash22(vec2(key, cell));
        float k = 2.0 * r.y - 1.0, pivot = 0.34 + 0.32 * r.x;
        vec2 mid = mix(lo, hi, pivot) + vec2(-(hi - lo).y, (hi - lo).x) * rough * k * (0.4 + 0.6 * k * k);
        if (x < pivot){ hi = mid; x /= pivot; cell *= 2.0; share *= pivot; }
        else { lo = mid; x = (x - pivot) / (1.0 - pivot); cell = cell * 2.0 + 1.0; share *= 1.0 - pivot; }
    }
    return vec3(mix(lo, hi, x), length(hi - lo) / share);
}

void crack(int id, inout vec2 p, inout float radius, inout vec3 light){
    int k = id / CRACK_N, m = id % CRACK_N;
    bool ofKick = k < KICKS;
    float count = ofKick ? float(KICKS) : float(CRACKS - KICKS), nth = float(ofKick ? k : k - KICKS);
    float key = mod(ofKick ? KICK.x : SNARE.x, 4096.0) * 64.0 + float(k), age = ofKick ? kickAge() : snareAge();
    float force = ofKick ? kickForce() : snareForce();
    vec3 h = hash23(vec2(key, 3.0)), g = hash23(vec2(key, 4.0));
    float x0 = (nth + h.x) / count * 2.0 - 1.0;
    x0 *= asp() * 0.98;
    float s = k % 2 == 0 ? 1.0 : -1.0;
    float t = age - (ofKick ? max(abs(x0) - 0.22, 0.0) / RUN : 0.0);         // since the front went by
    if (t < 0.0 || t > 0.8 || force < 0.26 || g.x > 0.10 + 0.85 * force) return;
    float rip = ripped(x0);
    vec2 l = lips(x0, rip, 0.0);
    vec2 root = vec2(x0, seam(x0) + s * (s > 0.0 ? l.x : l.y));
    float L = (0.12 + 0.50 * h.y * h.y + 0.12 * h.z) * (0.55 + 0.60 * force);
    float lean = (sign(x0) * 0.42 + 1.1 * (h.z - 0.5));
    vec2 way = L * normalize(vec2(lean, s));
    float u, stem = 1.0, ds, amp;
    if (m < 512){ u = (float(m) + 0.5) / 512.0; amp = 1.0; }
    else {                                                                   // four twigs
        int b = (m - 512) / 128;
        vec3 q = hash23(vec2(key, 10.0 + float(b)));
        float at = 0.15 + 0.65 * (float(b) + q.x) / 4.0;
        vec3 r = route(at, key, 0.34);
        root += way * r.x + vec2(-way.y, way.x) * r.y;
        way = rot((b % 2 == 0 ? 1.0 : -1.0) * (0.35 + 0.6 * q.y)) * way * (1.0 - at) * (0.45 + 0.45 * q.z);
        key += 1000.0 + float(b);
        u = (float((m - 512) % 128) + 0.5) / 128.0;
        stem = at; amp = 0.55 * (1.0 - 0.5 * at);
        ds = 1.0;
    }
    vec3 r = route(u, key, 0.34);
    p = root + way * r.x + vec2(-way.y, way.x) * r.y;
    float n = m < 512 ? 512.0 : 128.0;
    ds = length(way) * r.z / n;
    float far = m < 512 ? u : stem + u * 0.4;
    float grown = smoothstep(0.0, 0.10, t * 12.0 + 0.30 - far * 0.55);
    float glow = 0.72 * exp(-t / 0.120) * (1.0 + 0.8 * bell((t * 12.0 + 0.10 - far * 0.55) / 0.25)) + 0.16 * exp(-t / 0.32);
    amp *= pow(1.0 - u, 0.7) * grown * glow * force;
    radius = 0.0011 + 0.0011 * (1.0 - far);
    light = lineFlux(mix(inkBody(), inkHot(), 0.35 + 0.6 * exp(-t / 0.06)) * 5.5 * amp, ds, radius);
}

// A spark is born again and again, each time on its own moment. It shows only if a note began at its place just then,
// or a kick's front went by, so what flies up is what was struck.
void spark(int id, inout vec2 p, inout float radius, inout vec3 light){
    int k = id / TAIL;
    float tail = float(id % TAIL);
    vec3 a = hash23(vec2(float(k), 71.0 + salt()));
    float T = 0.75 + 0.5 * a.x, n = floor(u_time / T + a.y), age = (u_time / T + a.y - n) * T;
    vec3 h = hash23(vec2(float(k), n)), g = hash23(vec2(float(k) + 0.5 * float(SPARKS), n + 7.0));
    float x0 = (h.x * 2.0 - 1.0) * asp();
    float ago = age / 4.267, f = bandOf(x0);
    float rise = specSoft(f, ago, 0.0) - specSoft(f, ago + 0.0105, 0.6);
    float struck = smoothstep(0.10, 0.42, rise) * specSoft(f, ago, 0.0);
    float b = age + max(abs(x0) - 0.22, 0.0) / RUN;
    struck = max(struck, 1.2 * smoothstep(0.12, 0.40, lowAt(b) - lowAt(b + 0.035)) * (0.25 + 0.75 * u_energy));
    if (struck < 0.03) return;
    float life = 0.16 + 0.60 * g.x * g.x, q = age / life;
    if (q >= 1.0) return;
    float s = k % 2 == 0 ? 1.0 : -1.0;
    float back = max(age - 0.0036 * tail, 0.0);
    float v = (0.7 + 2.6 * g.y * g.y) * (0.55 + 0.75 * struck);
    float go = v * (1.0 - exp(-back * 4.2)) / 4.2;                            // the air slows it
    float rip = ripped(x0);
    vec2 l = lips(x0, rip, 0.0);
    vec2 dir = normalize(vec2(sign(x0) * 0.35 + 1.3 * (g.z - 0.5), s));
    p = vec2(x0, seam(x0) + s * (rip * (0.30 + 0.12 * h.z) + 0.01)) + dir * go + vec2(0.02 * sin(9.0 * age + 40.0 * h.y), 0.0) * q;
    radius = (0.0010 + 0.0013 * h.z * h.z) * (1.0 - 0.5 * q) * (1.0 - 0.10 * tail);
    light = mix(inkHot(), inkBody(), sat(q * 1.5)) * struck * (1.0 - q) * (1.0 - q) * 1.9 * (1.0 - 0.13 * tail) * (1.0 - 0.8 * taut());
}

void particle(int id, out vec2 p, out float radius, out vec3 light){
    STIR = stirred();
    p = vec2(9.0); radius = 0.0; light = vec3(0.0);
    if (id < CRACKS * CRACK_N) crack(id, p, radius, light);
    else spark(id - CRACKS * CRACK_N, p, radius, light);
}

#else
// ================================================================================================ the picture

// The broken pane: cells with straight edges. x: distance to the nearest edge, yz: the piece's number, w: the edge's own
// number, 0..1.
vec4 shards(vec2 q, out vec2 way){
    vec2 n = floor(q), f = q - n, mg = vec2(0.0), mr = vec2(0.0);
    float best = 9.0;
    for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++){
        vec2 g = vec2(i, j), r = g + hash22(n + g + salt()) - f;
        float d = dot(r, r);
        if (d < best){ best = d; mr = r; mg = g; }
    }
    float e = 9.0; vec2 other = vec2(0.0); way = vec2(0.0, 1.0);
    for (int j = -2; j <= 2; j++) for (int i = -2; i <= 2; i++){
        vec2 g = mg + vec2(i, j), r = g + hash22(n + g + salt()) - f;
        vec2 dr = r - mr;
        float l = dot(dr, dr);
        if (l > 1e-5){ float d = dot(0.5 * (mr + r), dr / sqrt(l)); if (d < e){ e = d; other = g; way = dr / sqrt(l); } }
    }
    return vec4(e, n + mg, hash21(2.0 * n + mg + other + 500.0));
}

// The cover's place in the frame (its own Size as in the other looks).
vec2 onCover(vec2 p){
    vec2 c = p / 0.98;
    return c / (2.0 * mix(asp(), 1.0, u_cover_fit)) + 0.5;
}

// ---- the spikes
// Cells along the seam: wide in the middle, where the bass is, fine at both ends.
float cellOf(float x, float n){ float t = abs(x) / asp(); return sign(x) * n * (0.55 * t + 0.45 * t * t); }
float placeOf(float c, float n){ return sign(c) * asp() * (sqrt(0.3025 + 1.8 * abs(c) / n) - 0.55) / 0.9; }

// q: x, and the height over the middle of the seam on this side. n: cells on each half. tall, wide: how tall and how thick.
// fine: how much of them ends in threads. soft: out of focus. Returns x the hot light, y the body's, z the threads'.
vec3 spikes(vec2 q, float side, float n, float tall, float wide, float fine, float soft, float base){
    vec3 sum = vec3(0.0);
    float sn = snap(), fan = fanOut(), xr = q.x / (1.0 + fan * q.y);
    float c0 = floor(cellOf(xr, n));
    for (int i = -3; i <= 3; i++){
        float c = c0 + float(i) + 0.5;
        vec3 h = hash23(vec2(c + 500.0, n * 3.0 + side + 2.0 + salt()));
        float x = placeOf(c + 0.7 * (h.x - 0.5), n);
        float cw = abs(placeOf(abs(c) + 0.5, n) - placeOf(abs(c) - 0.5, n));
        float lean = fan * x + 0.22 * (h.z - 0.5);
        if (abs(q.x - x - lean * q.y) > 2.0 * cw + 0.012 + 3.0 * soft) continue;   // too far to one side to show here
        float lv = noteOf(bandOf(x));
        float fr = frontAt(x) + 0.25 * sn;
        float H = tall * (lv * (0.72 + 0.28 * h.y) * (1.0 + 0.50 * fr) + 0.34 * fr * (0.3 + h.z) + 0.016) + base;
        if (q.y > H) continue;
        float t = sat((q.y - base) / max(H - base, 1e-3));
        float xc = x + lean * q.y + 0.012 * t * t * sin(u_time * (1.0 + h.y) + 40.0 * h.x);
        float w = wide * cw * (0.60 + 0.40 * h.y) * (0.24 + 0.45 * lv + 0.60 * lv * lv * lv) * pow(1.0 - t, 1.7) + 0.0007;
        float d = abs(q.x - xc), r = sqrt(w * w + sq(0.6 * PX) + sq(soft));
        float body = (w / r) * bell(d / r) * mix(1.0, 0.14 + 0.86 * smoothstep(0.02, 0.36, q.y - base), sat(base * 4.0));
        float power = 0.22 + 0.90 * lv + 0.15 * fr;
        float run = 0.55 + 0.9 * tnoise(vec3(c * 3.7, q.y * 7.0 - u_time * 5.5, side * 5.0));
        sum.x += body * bell(d / (0.42 * r)) * exp(-2.6 * t) * power * run;
        sum.y += body * (0.25 + 0.75 * exp(-1.8 * t)) * power * run + 0.02 * glow(d, 0.35 * cw) * smoothstep(2.0, 1.0, d / cw) * (1.0 - t) * power;
        if (fine > 0.0){                                                     // the upper half comes apart in threads
            float open = smoothstep(0.18, 1.0, t) * cw * 1.25;
            for (int k = 0; k < 3; k++){
                float o = (float(k) - 1.0 + 0.7 * (hash11(c * 7.0 + float(k) + side) - 0.5)) * open;
                float end = 0.62 + 0.38 * hash11(c * 13.0 + float(k) + 3.0 * side);
                float dd = abs(q.x - xc - o - 0.16 * open * (abs(fract(q.y * 6.0 + c * 0.37 + 0.31 * float(k)) * 2.0 - 1.0) - 0.5));
                float tw = 0.0011;
                float rr = sqrt(tw * tw + sq(0.55 * PX));
                sum.z += fine * tw / rr * bell(dd / rr) * smoothstep(0.10, 0.30, t) * smoothstep(end, end - 0.35, t) * power * run;
            }
        }
    }
    return sum;
}

// A pale or grey cover is light here, not fog: it takes the song's inks, the more the less colour it has.
float paleness(vec3 c){
    float top = max(c.r, max(c.g, c.b));
    return 1.0 - smoothstep(0.15, 0.55, (top - min(c.r, min(c.g, c.b))) / max(top, 1e-3));
}
vec3 inked(vec3 c, vec3 tone, vec3 hot){
    float l = luma(c);
    return mix(c, l * mix(tone / max(luma(tone), 0.30) * 0.8, hot, sq(sat(l * 1.4))), 0.22 + 0.76 * paleness(c));
}
// What lies behind the pane: the cover itself, far off, in a light that burns. It is sharp at the middle and softer to the sides; the eye
// sways a little, so it moves against the edges, and in the course of a drop it comes slowly nearer. Its bright parts burn and throw their
// light forward in long smears away from the middle. lampOn: what of it falls on the torn faces here.
vec3 beyond(vec2 p, vec3 tone, vec3 hot, out vec3 lampOn){
    vec2 eye = vec2(0.095 * sin(0.13 * u_time + TAU * u_seed), 0.050 * sin(0.093 * u_time + 2.0));
    float gain = art_gain(0.17), nearer = 1.0 + 0.16 * (1.0 - exp(-u_drop_age / 9.0)) * u_drop, side = abs(p.x) / asp();
    // The gap is a wide slit: as much of the cover's height as it can show, from its middle.
    vec2 at = onCover((p * vec2(1.0, 1.22) + eye) / nearer);
    vec3 c = art_cap(art_soft(at, 0.9 + 2.2 * side * side) * gain, 0.85);
    float grey = paleness(art_soft(at, 4.0) * gain);
    c = mix(c, inked(c, tone, hot), 0.35 + 0.65 * grey);
    float flame = tnoise(vec3(p * vec2(5.0, 9.0) - vec2(0.0, 0.5 * u_time), 0.6 * u_time)), l = luma(c);
    c *= (0.42 + 1.35 * l) * (0.86 + 0.28 * flame);
    vec3 smear = vec3(0.0);
    for (int i = 1; i <= 5; i++){
        vec2 q = p * (1.0 - 0.13 * float(i));
        vec3 b = art_soft(onCover((q + eye) / nearer), 4.6) * gain;
        smear += b * smoothstep(0.16, 0.45, luma(b)) * (1.0 - 0.15 * float(i));
    }
    smear = inked(art_cap(smear * 0.30, 0.30), tone, hot) * mix(1.0, 0.45, grey);
    lampOn = art_cap(art_soft(onCover((vec2(p.x, 0.25 * p.y) + eye) / nearer), 4.8) * gain * 1.3, 0.55);
    lampOn = inked(lampOn, tone, hot);
    // haze between it and us, thin, drifting, lit by it
    float haze = fbm(vec2(1.6 * p.x + 0.05 * u_flow, 4.0 * p.y - 0.03 * u_flow) + 7.0 * u_seed);
    return c + smear * (0.45 + 0.35 * flame) + lampOn * 0.16 * haze * haze;
}

// The seam's own energy still holds the two lips together: threads from the one to the other. Each belongs to a band. It
// holds while its note sounds, tears in the middle as the note dies, and springs back to the lips; the next note, or the
// front of a kick, joins it again.
vec3 across_(float x, float y, vec2 l, vec3 tone, vec3 hot){
    const float N = 27.0;
    float v = sat((y + l.y) / max(l.x + l.y, 1e-3)), pin = 4.0 * v * (1.0 - v), end = abs(2.0 * v - 1.0);
    float c0 = floor(cellOf(x, N)), core = 0.0, halo = 0.0, sn = snap();
    for (int i = -3; i <= 3; i++){
        float c = c0 + float(i) + 0.5;
        vec3 h = hash23(vec2(c + 900.0, 41.0 + salt()));
        float xi = placeOf(c + 0.6 * (h.x - 0.5), N), cw = abs(placeOf(abs(c) + 0.5, N) - placeOf(abs(c) - 0.5, N));
        float lv = noteOf(bandOf(xi)), fr = frontAt(xi) + 0.5 * sn;
        float holds = 1.5 * smoothstep(0.02, 0.55, lv) + 1.9 * fr * h.z;     // 1: it reaches across
        float m = smoothstep(-0.02, 0.10, holds - (1.0 - end));
        if (m <= 0.0) continue;
        float slack = 1.0 + 0.7 * sat(1.0 - holds);
        float xc = xi + 4.4 * cw * (h.y - 0.5) * (v - 0.5)
                 + cw * slack * pin * (1.5 * (tnoise(vec3(v * 2.6, c * 3.1, 1.1 * u_time)) - 0.5) + 0.7 * (tnoise(vec3(v * 11.0, c * 5.3, 4.0 * u_time)) - 0.5));
        float d = abs(x - xc), w = 0.0010 + 0.0020 * sat(lv + fr) * (0.35 + 0.65 * end * end), rr = sqrt(w * w + sq(0.55 * PX));
        float power = (0.20 + 0.95 * lv + 1.3 * fr) * (0.35 + 1.0 * h.z);
        core += m * power * w / rr * bell(d / rr);
        halo += m * power * exp(-d / (0.10 * cw + 0.004));
    }
    return (hot * 1.9 * core + tone * 0.20 * halo) * (0.55 + 0.45 * end);
}

vec4 scene(vec2 p, vec2 uv){
    STIR = stirred();
    float x = p.x, e = 0.0022;
    float rip = ripped(x), front = frontAt(x), t = taut(), ripMid = ripped(0.0), snap_ = snap();
    float mid = seam(x), y = p.y - mid, s = y >= 0.0 ? 1.0 : -1.0, ay = abs(y);
    vec2 l0 = lips(x, rip, front), l1 = lips(x + e, rip, front);
    front += 0.55 * snap_;
    float h = s > 0.0 ? l0.x : l0.y, h1 = s > 0.0 ? l1.x : l1.y;
    float slope = clamp((h1 - h) / e, -6.0, 6.0);
    float dy = ay - h, d = dy / sqrt(1.0 + slope * slope * exp(-abs(dy) / 0.035));                          // from the lip, out of the gap positive
    float outside = smoothstep(-0.7 * PX, 0.7 * PX, d);
    float off = max(ay - (0.365 * rip + 0.01), 0.0);                          // the same without the wave: what broad light goes by

    vec3 body = inkBody(), hi = inkHi(), hot = inkHot(), far = inkFar();
    float loud = 0.35 + 0.65 * sat(u_loud);
    float side = abs(x) / asp();
    vec3 tone = mix(body, hi, smoothstep(0.15, 0.95, side));                 // the bass in the first colour, the hats in the second
    float seamLight = (0.42 + 0.28 * u_level + 0.26 * sat(u_loud)) * mix(1.0, 0.55, t);
    float near = glowOf(x);

    vec3 col = vec3(0.0);
    // ---- the pane
    if (outside > 0.0){
        float press = 1.0 + 0.10 * t;
        float yy = max(ay - 0.365 * ripMid, 0.0) * press;
        vec2 g = vec2(x * press, s * yy) / (1.0 + 0.75 * yy), w1, w2;       // straight stays straight, and the cracks fan out
        vec4 big = shards(g * vec2(3.1, 2.3) + vec2(0.35 * g.y, 0.5) + 11.0, w1);
                float fineHere = max(exp(-off / 0.17) - 0.03, 0.0);
        vec4 small = vec4(9.0, 0.0, 0.0, 0.0);
        w2 = vec2(0.0, 1.0);
        if (fineHere > 0.0) small = shards(g * vec2(8.5, 5.5) + 40.0, w2);
        vec3 nb = hash33(vec3(big.yz, 5.0)) - 0.5, ns = hash33(vec3(small.yz, 9.0)) - 0.5;
        vec3 nn = nb + ns * fineHere * 0.8;
        // what the seam throws on it: near, and by how a piece is turned
        float reach = exp(-off / (0.20 + 0.10 * rip)) * 0.55 + 0.10 / (1.0 + sq(ay / 0.45));
        float face = 0.30 + 1.6 * sq(sat(0.5 + nn.y * s + 0.6 * nn.x * clamp(-3.0 * x, -1.0, 1.0)));
        vec3 lit = tone * reach * face * (0.030 + 0.16 * near) * seamLight;
        lit += tone * exp(-off / 0.16) * face * front * 0.10;
        vec2 at = p + nn.xy * 0.085;                                         // each piece bends what is behind it its own way
        float open = clamp(0.25 + 0.75 * u_energy + 0.25 * u_drop, 0.0, 1.0);
        // the cover behind the glass: only its light and dark, in the song's own two inks, so no two of its colours mix to mud
        vec3 seen = art_soft(onCover(at), 4.3) * art_gain(0.012);
        float bl = luma(seen);
        bl = bl / (1.0 + bl / 0.020);
        vec3 ink = mix(far, tone, 0.25 + 0.5 * smoothstep(0.002, 0.014, bl));
        vec3 back = bl * mix(ink / max(0.55 * max(ink.r, max(ink.g, ink.b)) + 0.45 * luma(ink), 0.05), seen / max(luma(seen), 1e-4), 0.10) * 1.25;
        back *= (0.45 + 0.55 * open) * (0.55 + 0.9 * (nn.z + 0.5)) * (1.0 - 0.55 * t) * (1.0 - 0.35 * rip) * smoothstep(1.25, 0.45, length(p * vec2(0.52, 0.85)));
        col += C_BG * 0.10 + back + lit;
        // The glass: each piece has a cut rim, two fine lines and a slope between them, bright where it faces the seam, and
        // a slanting sheen. They light up as a kick's shock goes by, outward from the seam as well as along it.
        float shock = frontAt(x + sign(x) * 1.1 * off) + 0.7 * snap_ * exp(-off / 0.5);
        float lamp = (0.020 + exp(-off / 0.34) * (0.10 + 0.55 * near) * seamLight) + 0.85 * shock * exp(-off / 0.60);
        float f1 = sat(0.35 - 0.75 * w1.y * s), f2 = sat(0.35 - 0.75 * w2.y * s);
        float a1 = 0.0028 + 1.2 * PX, a2 = 0.007 + 2.8 * PX;
        float rim = bell(big.x / a1) * (0.30 + 0.70 * big.w) + 0.26 * f1 * bell((big.x - 0.026 - 0.014 * big.w) / a1) + 0.42 * sq(f1) * smoothstep(0.028 + 0.014 * big.w, 0.0, big.x);
        float rim2 = (bell(small.x / a2) * small.w + 0.26 * f2 * bell((small.x - 0.055) / a2) + 0.40 * sq(f2) * smoothstep(0.058, 0.0, small.x)) * fineHere;
        vec2 dir = normalize(nb.xy + vec2(0.31, 0.17));
        float band = fract(dot(g, dir) * 1.9 + big.w + 0.15 * nb.z + 0.012 * u_flow);
        float sheen = (bell((band - 0.42) / 0.055) + 0.55 * bell((band - 0.56) / 0.018)) * smoothstep(0.05, 0.10, big.x) * smoothstep(0.35, 0.9, big.w);
        col += mix(tone, hot, 0.25 * sat(shock)) * (0.85 * rim + 0.50 * rim2 + 0.20 * sheen) * lamp;
    }

    // ---- light through the crack into the air in front of the pane
    {
        float from = 1.1, xs = x * from / (from + ay), z = 0.12 * u_flow;
        float r1 = tnoise(vec3(xs * 8.0 + 20.0, z, 3.0 + s)), r2 = tnoise(vec3(xs * 27.0 + 50.0, z * 1.7, 9.0 + s));
        float shaft = sq(r1) * (0.25 + 1.5 * r2 * r2);
        float amount = (0.10 + 0.30 * u_energy * u_level) * (1.0 - 0.8 * t) + 0.75 * ripped(xs);
        col += mix(tone, hot, 0.25) * shaft * amount * exp(-off * (3.2 - 1.2 * rip)) * (0.05 + 0.60 * glowOf(xs)) * outside;
        col += tone * outside * (0.10 * exp(-max(d, 0.0) / 0.045) * (0.3 + near + front) + 0.012 * exp(-off / 0.22) * (0.3 + 2.0 * near)) * seamLight;
    }

    // ---- the spikes, far to near
    if (outside > 0.0){
        float pull = 1.0 - 0.86 * t, base = 0.22 * rip;
        float sway = 0.016 * sin(0.13 * u_time + TAU * u_seed);
        vec2 q = vec2(x, ay);
        vec3 f = spikes(q + vec2(sway, 0.0), s, 86.0, 0.50 * pull, 0.40, 0.0, 0.0012, base);
        vec3 m = spikes(q, s, cells(), 1.00 * pull * (1.0 + 0.22 * rip), 0.58, 1.0, 0.0, base);
        vec3 n = spikes(q - vec2(2.2 * sway, 0.0), s, 15.0, 1.25 * pull, 0.24, 0.0, 0.0035, base);
        vec3 spike = far * f.y * 0.30 + body * f.x * 0.35;
        spike += tone * m.y * 0.66 + mix(hot, tone, 0.35 * rip) * m.x * 1.55 + mix(tone, hot, 0.25) * m.z * 0.60;
        spike += tone * (n.y * 0.30 + n.x * 0.55) + hot * n.x * n.x * 0.30;
        col += spike * outside * (0.55 + 0.45 * loud) * (0.86 - 0.35 * rip);
    }

    // ---- between the lips
    if (outside < 1.0){
        float wideOpen = smoothstep(0.08, 0.45, rip);
        float in_ = max(-d, 0.0);
        // narrow: the light itself, strands that part and meet as the lips do, white only where they are closest
        float v = y / max(h, 1e-4), run = abs(x) - u_time * 1.3, thread = 0.0, vein = 0.0;
        for (int k = 0; k < 5; k++){
            float fk = float(k);
            float o = 0.86 * (2.0 * tnoise(vec3(run * (3.0 + 1.3 * fk), 9.0 * fk + 3.0, u_time * (0.9 + 0.2 * fk))) - 1.0) * (0.6 + 0.1 * fk) * 1.5;
            float dv = abs(v - o) * h, amp = 0.45 + 0.9 * tnoise(vec3(run * 14.0, 5.0 * fk, u_time * 3.0));
            thread += amp * bell(dv / (0.0016 + 0.5 * PX + 0.05 * h));
            vein += amp * glow(dv, 0.006 + 0.10 * h);
        }
        float power = 0.58 + 0.24 * u_level + 0.18 * sat(u_loud) + 0.42 * front;
        vec3 fire = (tone * (0.10 + 0.20 * vein) + hot * 0.80 * thread) * power;
        fire += (hot * 1.5 + 0.4) * bell(h / 0.006) * power;                 // shut, it is one hot hair
        // wide: what lies beyond. The pane's edge throws its shadow on it, a steady one that does not swing with the wave.
        vec2 E = 0.25 * (edge(x - 0.09, rip) + edge(x - 0.03, rip) + edge(x + 0.03, rip) + edge(x + 0.09, rip));
        float inside = (s > 0.0 ? E.x : E.y) - ay;
        vec3 lampOn;
        float open_ = smoothstep(0.00, 0.25, inside);
        vec3 pic = beyond(p, tone, hot, lampOn) * (0.12 + 0.88 * open_) * mix(0.70 * tone, vec3(1.0), sat(1.6 * open_));   // a shadow in the song's ink: dark yellow is olive
        // the thickness of the pane, seen on the torn edge: broken faces, lit from behind by what burns there
        float iv = h - ay;
        float T = rip * (0.072 + 0.032 * tooth(x + 3.0 * s, 9.0) + 0.014 * tooth(x + 5.0 * s, 31.0));
        float wall = smoothstep(PX, -PX, iv - T), k = sat(iv / max(T, 1e-3));
        vec3 stone = vec3(0.0);
        if (wall > 0.0 && wideOpen > 0.0){
            vec2 wf;
            vec4 br = shards(vec2(x * 16.0 + 9.0 * iv * s, iv * 19.0 + 20.0 * s + 0.6 * tooth(x, 7.0)), wf);
            vec3 bn = hash33(vec3(br.yz, 21.0));
            float turned = sat(0.12 + 0.75 * bn.x + 0.35 * (bn.y - 0.5) * wf.x);
            vec3 own = mix(tone, hot, 0.4 * bn.z) * (0.025 + 0.30 * sq(turned)) * (0.30 + 1.1 * k * k);
            stone = own + lampOn * (0.15 + 1.5 * sq(turned)) * (0.15 + 1.2 * k * k);
            stone *= 0.60 + 0.30 * front;
            stone += mix(tone, hot, 0.5) * 0.20 * bell(br.x / (0.03 + 13.0 * PX)) * (0.2 + 0.8 * k) * bn.y;
        }
        stone += hot * 0.75 * bell((iv - T) / (0.0020 + PX));
        vec3 gap = mix(pic, stone, wall * wideOpen);
        if (wideOpen > 0.0) gap += across_(x, y, l0, tone, hot) * (1.0 - 0.65 * wall);
        col = mix(mix(fire, gap, wideOpen), col, outside);
    }
    // the lips themselves: the waveform, a hot edge with a glow
    float lipW = 0.0020 * (1.0 - 0.6 * t) + 0.0016 * rip + 0.0012 * front;
    float line = bell(d / (lipW + 0.4 * PX));
    col += (mix(hot, tone, 0.45 * rip) * line * (1.5 - 0.85 * rip) + tone * (0.24 - 0.15 * rip) * exp(-abs(d) / (0.012 + 0.010 * front))) * (0.55 + 0.22 * u_level + 0.20 * sat(u_loud) + (0.34 - 0.2 * rip) * front) * mix(1.0, 1.35, t);

    // ---- the clock: a loose splinter, a long four-sided crystal turning about its length. A face flares as it comes round.
    {
        vec2 v = p - vec2((progress() * 2.0 - 1.0) * (asp() - 0.14), 0.855 + 0.008 * sin(0.7 * u_time));
        v = rot(0.42 + 0.16 * sin(0.23 * u_time)) * v;
        const float LONG = 0.062, WIDE = 0.0175;
        float girdle = WIDE * (1.0 - abs(v.y - 0.012) / (v.y > 0.012 ? LONG - 0.012 : LONG + 0.012));
        float in2 = smoothstep(-0.6 * PX, 0.6 * PX, (girdle - abs(v.x)) * 0.95);
        float turn = 0.55 * u_time, a = asin(clamp(v.x / max(girdle, 1e-4), -1.0, 1.0)) + turn;
        float quarter = 0.5 * PI, n = floor(a / quarter), nrm = (n + 0.5) * quarter - turn;     // which face, and which way it looks
        float up = v.y > 0.012 ? 1.0 : 0.0, glint = pow(sat(cos(nrm - 0.35 - 0.35 * up)), 14.0);
        float rib = bell((fract(a / quarter + 0.5) - 0.5) * quarter * girdle / (0.0011 + 0.6 * PX)) + 0.7 * bell((v.y - 0.012) / (0.0010 + 0.6 * PX));
        vec3 face = tone * (0.10 + 0.40 * sat(cos(nrm + 0.9 - 0.5 * up))) + hot * (1.5 * glint + 0.35 * rib);
        col = mix(col, face, 0.94 * in2);
        float all_ = pow(sat(0.5 + 0.5 * cos(4.0 * (turn + 0.35 - 0.25 * PI))), 10.0);
        col += hot * (0.05 + 0.16 * all_) * exp(-length(v) / 0.028);
    }
    return vec4(max(col, 0.0), 0.0);
}
#endif
