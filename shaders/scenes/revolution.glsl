/* meta
{"title": "Revolution", "family": "space", "roles": ["pick"], "energy": 2, "mood": [0.55, 0.55],
 "demo_palette": "ember", "affinity": ["revolution", "record", "vinyl"],
 "cover": "world", "wrap": 0.40, "wrapped": true, "disc": [0.0, 0.0, 0.40], "rings": ["none"], "particles": 620000,
 "lens": ["depth", "focus", "streaks", "sweep"],
 "clock": [0.5, 0.35, 1.0], "hit_soft": 0.25, "ring_soft": 0.6, "lead_in": 1.25,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.0, "rim": 0.0, "pulse": 0.35},
 "post": {"bloom": 0.70, "threshold": 0.80, "vignette": 0.38, "ca": 0.16, "grain": 0.40, "punch": 0.25, "punch_impact": 0.50, "flash": 0.08}}
*/
// Revolution. A showcase in one take: a needle as big as a tower ploughs a country of black mountains, and the mountains are the
// grooves of a record. The badge lies flat in the middle of it and fills it (the owner: "the badge should stay flat in the center of the
// record, filling up the whole center with the wave form spectrum data showing as the border"), and stays upright for whoever looks.
//
// By jaserand-1985 (from their fork of WaveForm): the land, the arm, the diamond, the light. The camera, the label and its crown, the
// platter's edge and the air are ours.
//
// What the song does here:
//   the whole song   is cut into the record before its first note, from the rim to the label. A ridge is as high as the song is
//                    loud there, with the lowest notes along its crest and the highest at its foot, the left channel on one
//                    flank and the right on the other. The record turns 6 to 14 times, a little faster where the song is loud
//   what was played  glows, white hot at the needle and cooling, in the colours of the cover, which is printed right across the
//                    record: the song paints it
//   the notes        lie over the land as points of light, each where it was played. When a pitch sounds again, all the places
//                    where it ever was light up with it. The sound runs out from the middle over the ridges, and from the rim on
//                    as rays; the needle's nose and the dots round the platter show it as it is
//   the border       of the badge is the sound now: its wave as two lines, left and right, and round them a crown of light, a bar for
//                    each pitch, the lowest at the badge's foot. It leans outwards, so it is seen from above and from the land alike
//   the kicks        make the light at the needle's point flare, and the bass heaves the land
//   the camera       has a shot for every part of the song, each a slow move of its own, and shows none twice before all have been
//                    seen: the needle comes down; the flight behind it; down between the ridges in a build; up on the drop,
//                    until the mountains are grooves; round it; over the badge to the needle; the needle coming on; along the arm;
//                    over the rim; a long lens through the crown; the whole record leaning in the dark (core/flight.rs plans it).
//                    It has a real lens: what each shot is about is sharp, and what is much nearer or farther is not, a little of it at the needle
//   the beginning    is the needle coming down: it touches the land on the song's first sound (the owner: "music should only start when needle
//                    touches"). A song that sounds at once has as much picture before it as that takes (meta "lead_in")
//   a drop           sets the camera off, and a wave runs through the record from the label to the rim
//   the end          lifts the needle and brings the record to rest, seen whole, with the picture on it complete and upright
//   the seed         says which stars there are
//
// The land is a height (height), met by walking the ray (march). The arm and the cartridge are distances (arm), met the same way
// (meet). The diamond is its thirty-three facets, outside (pierce, face) and inside (facet, diamond). Notes, sparks and dust are
// particles; the engine hides them behind the land and the arm (meta "lens").

float FOC = 1.5;                       // the lens, in half pictures' heights
// The record. The badge's radius is LABEL, its border goes from there to where the grooves end.
const float LABEL = 1.10, CROWN = 1.225, INNER = 1.46, OUTER = 2.90, RIM = 3.0, PLATTER = 3.17;
const float LOWER = -0.045, EDGE = 0.17; // the platter's height, under the record, and how thick it is
const float ASLEEP = 0.58;             // how high the land stands that has not been played yet
const float PIVOT = 4.05, ARM = 4.4;   // where the arm is mounted, how long it is
const float LROWS = 8192.0, LCOLS = 32.0;

float sq(float x){ return x * x; }
float bell(float x){ return exp(-x * x); }
float within(){ return u_time - u_dt * round(u_time / u_dt); }          // this sub-frame, in seconds from its frame

// ------------------------------------------------------------------------------------------------ the pose
// Worked out once a pixel (setup) and used everywhere.
float T, TURNS, PIT, TALL, PHN, RN;    // turns played, turns in all, a ridge's width and height, the needle's bearing and radius
float RISE, HIGH, HEAVE, SHR, SHA, HUNG, OFF, MEAN, OVER;
vec3 CAM, FWD, RGT, UPW, TURNING;      // the camera, and how it turns: round which axis, radians a second
vec3 MOON; float FOCUS;                // the light over the middle of the record; how far ahead is in focus
vec2 AHEAD, ASIDE;                     // the badge lies for the camera: which way over the ground is up on it, and right
vec3 TIP, NX, NZ, POST;                // the needle's point, outwards and towards the arm there, the arm's mount
vec3 KA, KB, KC;                       // the arm's tube: its two ends and the corner it bends round
vec3 LO[3], HI[3];                     // the boxes its three parts lie in: head, tube, mount
vec4 PRINT;                            // from a place on the record to the cover printed on it
float SOFT = 0.0004;                   // how round a crest is: never finer than the picture can hold
float SILK = 0.0;                      // how far places of the strip melt into one: from low down the land is silk, its finest detail would only tear its edges

// The song at one place of the strip: smooth along it, so the mountains have no corners.
vec4 cut(float f, float u, float rows, float lod){
    float y = u / TURNS * rows - 0.5, i = floor(y), t = y - i, s = 1.0 - t;
    float w0 = s * s * s / 6.0, w1 = (4.0 - 6.0 * t * t + 3.0 * t * t * t) / 6.0, w3 = t * t * t / 6.0, g = w0 + w1;
    float x = (sat(f) * (LCOLS - 1.0) + 0.5) / LCOLS;
    return g * textureLod(u_land, vec2(x, (i - 0.5 + w1 / g) / rows), lod) + (1.0 - g) * textureLod(u_land, vec2(x, (i + 1.5 + w3 / (1.0 - g)) / rows), lod);
}
vec4 cut(float f, float u){ return cut(f, u, LROWS, 0.0); }
vec4 smoothed(float f, float u){                                        // the same for the shape of the land. Two fixed levels: one that slides would rib it
    vec4 c = SILK > 0.0 ? cut(f, u, LROWS / 4.0, 2.0) : vec4(0.0);
    return SILK < 1.0 ? mix(cut(f, u), c, SILK) : c;
}
// A ridge across: x from -0.5 to 0.5, its crest at 0. The lowest notes are the crest, the highest the foot; the left channel is one
// flank, the right one the other.
float relief(float x, vec4 c){
    float f = abs(2.0 * x), env = 1.02 - sqrt(f * f + SOFT), lev = mix(c.b, c.g, smoothstep(-0.25, 0.25, x));
    return max(env, 0.0) * (0.20 + 0.62 * lev * lev + 0.55 * c.r * c.r * (0.35 + 0.65 * env));
}
// Where a place on the record is in the song: x across its ridge, y which turn from the one under the needle (0 and less is played),
// z when in the song (turns), w turns since the needle was there.
vec4 place(vec2 q, float r){
    float a = fract((atan(q.y, q.x) - PHN) / TAU), z = (OUTER - r) / PIT - 0.5 - T + a, k = floor(z + 0.5);
    return vec4(z - k, k, T - a + k, a - k);
}
// The needle ploughs: the land wakes at its point first and then down both flanks, so what it raises spreads like a ship's wake.
float wake(vec4 s){ return s.y < 0.5 ? s.w * u_spin.w - 0.11 * abs(2.0 * s.x) : -1.0; }       // seconds since it got here
float raised(vec4 s){ return mix(ASLEEP, 1.0, smoothstep(0.0, 0.17, wake(s))); }
float onland(float u){ return smoothstep(0.0, 0.05, u) * smoothstep(TURNS, TURNS - 0.05, u); }
float ACROSS = 9.0;                                                     // where across its ridge the place is that was last asked for. 9: there is no ridge
float height(vec2 q){
    float r = length(q);
    ACROSS = 9.0;
    if(r > RIM) return r < PLATTER ? LOWER : -9.0;
    float h = 0.018 * bell((r - 2.952) / 0.024);
    if(r < OUTER && r > INNER){
        vec4 s = place(q, r);
        if(s.z > 0.0 && s.z < TURNS){
            ACROSS = s.x;
            h += TALL * HEAVE * onland(s.z) * raised(s) * relief(s.x, smoothed(abs(2.0 * s.x), s.z));
        }
    }
    return h + TALL * 1.3 * SHA * bell((r - SHR) / 0.17) * smoothstep(RIM, 2.8, r);
}

float bearing(float r){ return acos(clamp((r * r + PIVOT * PIVOT - ARM * ARM) / (2.0 * r * PIVOT), -1.0, 1.0)); }
vec3 round_(float a){ return vec3(cos(a), 0.0, sin(a)); }
vec3 local(vec3 p){ p -= NX * RN; return vec3(dot(p, NX), p.y, dot(p, NZ)); }     // in the needle's own measure: x outwards, y up, z towards the arm

// How far the lens is open: wide from far off, a third of that close to the needle (the owner: "don't go too crazy with DOF at the needle close up").
float open_wide(){ return 0.0045 * FOC * FOC * FOC * mix(0.30, 1.0, smoothstep(1.2, 3.2, FOCUS)); }

void setup(){
    float w = within();
    OVER = smoothstep(u_dur - 14.0, u_dur - 4.5, u_time);               // the end: the whole cover shines once more
    T = u_spin.x + u_spin.y * w;
    TURNS = u_spin.z;
    PIT = (OUTER - INNER) / TURNS;
    TALL = min(1.0 * PIT, 0.150);

    CAM = u_eye[0].xyz + u_eye[1].xyz * w;
    FOC = u_eye[0].w + u_eye[1].w * w;
    FWD = normalize(u_eye[2].xyz + u_eye[3].xyz * w);
    RGT = normalize(cross(FWD, u_eye[4].xyz + u_eye[5].xyz * w));
    UPW = cross(RGT, FWD);
    TURNING = cross(FWD, u_eye[3].xyz) + FWD * dot(cross(UPW, u_eye[5].xyz), FWD);
    RISE = sat(u_eye[2].w + u_eye[3].w * w);
    HIGH = smoothstep(0.15, 0.85, RISE);
    FOCUS = u_eye[4].w + u_eye[5].w * w;
    MOON = vec3(0.0, 0.34, 0.0);
    AHEAD = normalize(FWD.xz - UPW.xz * FWD.y);
    ASIDE = vec2(-AHEAD.y, AHEAD.x);

    HEAVE = 1.0 + 0.22 * u_bass;
    MEAN = art_mean();
    float since = u_drop_age + w;
    SHR = 0.85 + 1.75 * since;
    SHA = exp(-1.1 * since) * smoothstep(0.0, 0.08, since);
    // The arm swings in on its mount, so the needle's bearing drifts as the song goes on.
    RN = OUTER - PIT * (T + 0.5);
    PHN = bearing(RN);
    NX = round_(PHN);
    NZ = vec3(NX.z, 0.0, -NX.x);                                        // the land comes from there
    HUNG = max(0.0, 1.3 * TALL - 0.17);                                 // higher over higher land
    float down = sat((u_begins - u_time) / 1.15);                        // the needle comes down, there on the song's first sound, and is lifted at the end
    OFF = 0.27 * down * (0.35 + 0.65 * down) + 0.45 * smoothstep(u_dur - 3.4, u_dur - 0.4, u_time);
    POST = vec3(PIVOT, 0.62 + HUNG, 0.0);
    TIP = NX * RN;
    SILK = 1.0 - smoothstep(0.05, 0.60, RISE);
    TIP.y = height(TIP.xz);
    KA = vec3(0.0, 0.475 + HUNG + OFF, 0.93);
    KB = vec3(0.0, 0.52 + HUNG + 0.8 * OFF, 1.95);
    KC = local(POST);
    vec3 load = 0.73 * normalize(KC - KB);
    LO[0] = vec3(-0.175, min(TIP.y + 0.10, 0.24 + HUNG) + OFF, -0.015); HI[0] = vec3(0.295, 0.54 + HUNG + OFF, 1.015);
    LO[1] = min(KA, min(KB, KC)) - 0.036; HI[1] = max(KA, max(KB, KC)) + 0.036;
    LO[2] = vec3(KC.xz + min(vec2(-0.41), load.xz - 0.17), -5.0).xzy; HI[2] = vec3(KC.xz + max(vec2(0.41), load.xz + 0.17), KC.y + 0.30).xzy;

    // The cover is printed on the whole record and turns with it, so that it stands upright when the song is over.
    float still = TAU * (TURNS - T);
    vec2 e = u_eye[6].xy, r2 = vec2(-e.y, e.x);
    mat2 m = mat2(cos(still), sin(still), -sin(still), cos(still));
    PRINT = vec4(r2 * m, e * m) * 0.5 / RIM;
}

// ------------------------------------------------------------------------------------------------ colour
vec3 dye(vec3 c){ return c / max(0.03, 0.80 * max(c.r, max(c.g, c.b)) + 0.50 * luma(c)); }
vec3 vivid(vec3 c, float k){ return max(mix(vec3(luma(c)), c, k), 0.0); }
vec3 ink(float f){                                                      // a pitch's colour
    vec3 low = dye(vivid(mix(C_LOW, C_MID, 0.18), 1.15)), a = dye(vivid(C_MID, 1.7)), b = dye(vivid(C_HI, 1.9));
    vec3 c = mix(mix(low, a, smoothstep(0.02, 0.30, f)), b, smoothstep(0.30, 0.72, f));
    return mix(c, dye(C_HOT), 0.5 * smoothstep(0.75, 1.0, f));
}
vec3 moonlight(){ return dye(vivid(mix(pow(textureLod(u_art, vec2(0.5), 20.0).rgb, vec3(2.2)), C_HI, 1.0 - 0.45 * u_has_art), 1.35) + 0.01); }
vec3 hot(){ return mix(dye(C_HOT), vec3(1.0), 0.35); }
vec3 glow(float far){ return mix(hot(), dye(vivid(C_MID, 1.5)), sat(0.15 + 2.6 * far)); }       // the needle's light: white at its point, deeper in colour the farther it falls
// The light in the grooves is the cover, as big as the record: bright where it is bright, in its own colours and those of the look
// nearest to them. What has been played shows its part of it, so the song paints it and at the end it is whole.
vec3 paint(vec2 q, float f){
    vec3 own = ink(f);
    if(u_has_art < 0.5) return own;
    vec2 at = 0.5 + vec2(dot(q, PRINT.xy), dot(q, PRINT.zw));
    vec3 a = pow(textureLod(u_art, vec2(at.x, 1.0 - at.y), log2(float(textureSize(u_art, 0).x) / 560.0)).rgb, vec3(2.2));
    float l = luma(a) / max(MEAN, 0.02);
    vec3 n = normalize(a + 0.002), sum = vec3(0.0);
    float all = 1e-4;
    for(int i = 1; i < 5; i++){
        float k = pow(max(dot(n, normalize(u_pal[i] + 0.002)), 0.0), 26.0) + 1e-3;
        sum += k * dye(u_pal[i]);
        all += k;
    }
    vec3 c = mix(mix(sum / all, dye(vivid(a + 0.003, 1.45)), 0.68), own, 0.16);
    return c * (0.22 + 1.45 * l / (1.0 + 0.70 * l));
}

// ------------------------------------------------------------------------------------------------ the sky
float starlayer(vec2 p, vec2 v, float scale, float share){              // few are bright, most are faint; v: how far it moves meanwhile
    p *= scale; v *= scale;
    vec2 i = floor(p + 0.5 * v);
    vec3 h = hash23(i);
    if(h.z > share) return 0.0;
    vec2 o = i + 0.2 + 0.6 * h.xy - p;
    float b = min(0.050 / (h.z / share + 0.012), 3.0), r = 0.0011 * scale * (0.75 + 0.45 * min(b, 1.6)), l = length(o - v * sat(dot(o, v) / max(dot(v, v), 1e-9)));
    return b * (0.75 + 0.25 * sin(u_time * (0.7 + 2.5 * h.x) + TAU * h.y)) * exp(-l * l / (r * r)) * r / (r + 0.56 * length(v));
}
float starfield(vec3 d){
    vec3 a = abs(d), e = d + cross(TURNING, d) * 0.5 * u_dt * u_weight;      // where the pixel looks a moment later
    vec2 q, v; float side;
    if(a.x > a.y && a.x > a.z){ q = d.yz / a.x; v = e.yz / abs(e.x); side = d.x > 0.0 ? 1.0 : 2.0; }
    else if(a.y > a.z){ q = d.xz / a.y; v = e.xz / abs(e.y); side = d.y > 0.0 ? 3.0 : 4.0; }
    else { q = d.xy / a.z; v = e.xy / abs(e.z); side = d.z > 0.0 ? 5.0 : 6.0; }
    v = 1.5 * (v - q);
    q = 1.5 * q + 7.3 * side + 19.0 * u_seed;
    return starlayer(q, v, 17.0, 0.42) + 0.55 * starlayer(q + 3.7, v, 46.0, 0.55);
}
vec3 sky(vec3 d){
    vec3 axis = normalize(vec3(0.55, 0.62, -0.35));
    float band = bell(dot(d, axis) / 0.30), dust = fbm3(d * 3.1 + 11.0 * u_seed), veil = fbm3(d * 7.3 + 5.0);
    vec3 c = 0.25 * C_BG + dye(C_LOW) * 0.007 + dye(mix(C_LOW, C_MID, 0.5)) * 0.032 * exp(-5.0 * abs(d.y));
    // Clouds in the colours the cover has there.
    vec3 a = pow(textureLod(u_art, 0.5 + 0.46 * vec2(dot(d, vec3(0.80, 0.0, 0.60)), 0.75 * d.y + 0.25 * d.z), log2(float(textureSize(u_art, 0).x) / 14.0)).rgb, vec3(2.2));
    vec3 cloud = mix(mix(dye(C_LOW), dye(C_MID), dust), dye(vivid(a, 1.7) + 0.002) * min(luma(a) / max(MEAN, 0.02), 1.6), 0.60 * u_has_art);
    c += cloud * mix(0.30, 1.0, band) * sq(dust) * (0.05 + 0.16 * veil) * (0.8 + 0.5 * u_mid);
    return c + mix(vec3(1.0), dye(C_HI), 0.35) * starfield(d) * (0.55 + 0.7 * band) * (1.0 - 0.6 * band * smoothstep(0.52, 0.70, veil));
}
// The crown round the badge: a bar for every pitch, the lowest at the badge's foot and the highest at its head, the left channel's on the left. They
// stand on the glass and lean outwards. What a ray sees of them before `far`: light only, one looks through it.
const float LEANS = 1.45, TALLBAR = 0.165, BARS = 104.0, CELLS = 11.0;
vec3 crown(vec3 o, vec3 d, float far, float pix){
    float c0 = CROWN + LEANS * o.y, c1 = LEANS * d.y, a = dot(d.xz, d.xz) - c1 * c1, b = dot(o.xz, d.xz) - c0 * c1, k = b * b - a * (dot(o.xz, o.xz) - c0 * c0);
    if(k <= 0.0 || abs(a) < 1e-6) return vec3(0.0);
    k = sqrt(k);
    vec3 sum = vec3(0.0);
    for(int i = 0; i < 2; i++){
        float t = (-b + (i == 0 ? -k : k)) / a, y = o.y + d.y * t;
        if(t < 0.02 || t > far || y < 0.0 || y > TALLBAR || c0 + c1 * t < 0.0) continue;
        vec2 q = o.xz + d.xz * t;
        float an = atan(dot(q, ASIDE), -dot(q, AHEAD)) / TAU * BARS, bar = floor(an) + 0.5, f = abs(bar) / (0.5 * BARS), foot = pix * t;
        wf_ear = clamp(2.0 * sin(bar / BARS * TAU), -1.0, 1.0);
        float s = specSoft(mix(0.035, 0.93, f), 0.0, 1.0), was = specSoft(mix(0.035, 0.93, f), 0.05, 2.0), level = 0.05 + 1.05 * pow(sat((s - 0.10) / 0.86 + 0.35 * (s - was)), 1.35);
        vec3 n = normalize(vec3(q.x, -LEANS * (c0 + c1 * t), q.y) / (c0 + c1 * t));                                 // across the cone
        float slant = max(abs(dot(d, n)), 0.12), row = y / TALLBAR * CELLS, wide = TAU * (c0 + c1 * t) / BARS;
        float px = foot / wide / slant, py = foot * CELLS / (TALLBAR * sqrt(1.0 + LEANS * LEANS)) / slant;         // a pixel, in bars and in cells
        float across = smoothstep(0.34 + px, 0.34 - px, abs(an - bar)), cell = mix(0.62, smoothstep(0.36 + py, 0.36 - py, abs(fract(row) - 0.5)), smoothstep(0.9, 0.3, py));
        across = mix(across, 0.68, smoothstep(0.3, 0.9, px));
        float lit = smoothstep(floor(row), floor(row) + 0.9, level * CELLS), h = (floor(row) + 0.5) / CELLS;
        sum += mix(ink(0.08 + 0.80 * f), hot(), 0.15 + 0.55 * h * h) * across * cell * (0.035 + 1.55 * lit * (0.45 + 0.75 * h)) * smoothstep(0.02, 0.25, t);
    }
    wf_ear = 0.0;
    return sum * (0.80 + 0.45 * u_energy + 0.25 * u_kick * u_big);
}
// The light that stands over the middle of the record.
float dawn(vec3 d, float reach){
    vec3 w = vec3(0.0, 0.05, 0.0) - CAM;
    float b = dot(w, d), c = sqrt(max(dot(w, w) - b * b, 0.0) + 0.05);
    return (atan((reach - b) / c) + atan(b / c)) / c;
}
// From high up the whole record is the eclipse, and this its light: rays from its rim in its own plane, coloured by the picture on
// it, each as long as its pitch is loud. The sound runs outwards along them.
vec3 rays(vec2 q, float r){
    float x = r - PLATTER;
    if(x < 0.0 || x > 9.0) return vec3(0.0);
    vec2 d = q / r;
    float an = abs(fract((atan(q.y, q.x) - PHN) / TAU + 0.5) * 2.0 - 1.0), f = mix(0.06, 0.86, an);
    float y = 0.10 * u_flow, a = tnoise(vec3(d * 3.3, y + 3.0 * u_seed)), b = tnoise(vec3(d * 11.0, 9.0 - 1.3 * y)), c = tnoise(vec3(d * 37.0, 2.0 * y));
    float s = specSoft(f, min(0.30 * x * (0.62 + 0.80 * a), 2.0) / 4.267, 4.4);                                 // broad sheaves of them each at a pace of their own, and softly: a note's end is no edge
    float ray = sq(0.22 + a) * (0.30 + b) * (0.35 + 1.2 * c) * (0.08 + 1.9 * s * s) * exp(-x * mix(2.4, 0.62, s));
    return (mix(paint(d * 2.8, f), ink(f), 0.40) * ray * 1.5 + moonlight() * 0.30 * exp(-9.0 * x) * (0.25 + s)) * (0.10 + 0.90 * u_drop + 0.25 * OVER) * (1.0 + 0.20 * u_kick * u_big);
}

// ------------------------------------------------------------------------------------------------ the needle and its arm
float brick(vec3 p, vec3 b, float r){ vec3 q = abs(p) - b + r; return length(max(q, 0.0)) + min(max(q.x, max(q.y, q.z)), 0.0) - r; }
float rod(vec3 p, vec3 a, vec3 b, float r){ vec3 pa = p - a, ba = b - a; return length(pa - ba * sat(dot(pa, ba) / dot(ba, ba))) - r; }
float drum(float r, float h, float R, float H){ vec2 d = vec2(r - R, abs(h) - H); return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0); }
// The stone, cut like a brilliant and drawn out to a point: sixteen facets round the point, sixteen round the crown, a flat top. Two of
// them, one below and one above: how each stands (xyz) and how far from the middle (w).
const float GEM = 1.12;
void facets(int i, out vec4 u, out vec4 o){
    float a = float(i) * PI / 8.0 - 0.2, odd = float(i & 1);
    vec2 c = vec2(cos(a), sin(a)), l = mix(vec2(0.9659, -0.2588), vec2(0.9391, -0.3437), odd), h = mix(vec2(0.5736, 0.8192), vec2(0.4226, 0.9063), odd);
    u = vec4(l.x * c.x, l.y, l.x * c.y, 0.0109 * (1.0 - odd));
    o = vec4(h.x * c.x, h.y, h.x * c.y, mix(0.1142, 0.1158, odd));
}
// Where a ray meets it from outside: how far that is, nothing if it does not.
float pierce(vec3 q, vec3 v){
    vec3 p = (q - vec3(0.0, TIP.y + OFF, 0.0)) / GEM, w = p - vec3(0.0, 0.062, 0.0);
    float b = dot(w, v), in_ = v.y < 0.0 ? (0.119 - p.y) / v.y : 0.0, out_ = v.y > 0.0 ? (0.119 - p.y) / v.y : 1e3;
    if(b * b < dot(w, w) - 0.0064 || (v.y >= 0.0 && p.y > 0.119)) return -1.0;
    for(int i = 0; i < 32; i++){
        vec4 u, o;
        facets(i / 2, u, o);
        if((i & 1) == 1) u = o;
        float k = dot(u.xyz, v), t = (u.w - dot(u.xyz, p)) / (abs(k) > 1e-6 ? k : 1e-6);
        if(k < 0.0) in_ = max(in_, t); else out_ = min(out_, t);
    }
    return in_ < out_ ? in_ * GEM : -1.0;
}
// How the facet stands that a place on its outside belongs to. Along the edges runs a narrow polished one, which catches the light.
vec3 face(vec3 p){
    vec4 n = vec4(0.0, 1.0, 0.0, 0.119), m = n, u, o;
    float most = p.y - n.w, next = -1.0;
    for(int i = 0; i < 32; i++){
        facets(i / 2, u, o);
        if((i & 1) == 1) u = o;
        float a = dot(u.xyz, p) - u.w;
        if(a > most){ next = most; m = n; most = a; n = u; }
        else if(a > next){ next = a; m = u; }
    }
    return most - next < 0.0009 ? normalize(n.xyz + m.xyz) : n.xyz;
}
// From a place inside it: how far to the facet a ray meets, and how that one stands.
float facet(vec3 p, vec3 v, out vec3 n){
    float far = v.y > 0.0 ? (0.119 - p.y) / v.y : 1e3;
    vec4 u, o;
    n = vec3(0.0, 1.0, 0.0);
    for(int i = 0; i < 16; i++){
        facets(i, u, o);
        float k = dot(u.xyz, v), t = (u.w - dot(u.xyz, p)) / k;
        if(k > 1e-5 && t < far){ far = t; n = u.xyz; }
        k = dot(o.xyz, v); t = (o.w - dot(o.xyz, p)) / k;
        if(k > 1e-5 && t < far){ far = t; n = o.xyz; }
    }
    return max(far, 0.0);
}
// The headshell seen from above, its front corners cut: the distance to its edge, less than nothing inside. y along it, 0 its middle.
float outline(vec2 s){
    return max(max(abs(s.x) - 0.165 + 0.035 * smoothstep(0.20, 0.42, s.y), abs(s.y) - 0.42), 0.7071 * (abs(s.x) - s.y - 0.515));
}
// Rows of holes in its nose, smaller row by row.
float holes(vec2 s){
    vec2 g = vec2(s.x, s.y + 0.372), i = vec2(0.0, clamp(floor(g.y / 0.031 + 0.5), 0.0, 4.0));
    float off = 0.5 * mod(i.y, 2.0), most = min(3.0 - off, 2.0 + 0.5 * i.y);
    i.x = clamp(floor(g.x / 0.036 - off + 0.5) + off, -most, most);
    return (0.0128 - 0.0021 * i.y) - length(g - i * vec2(0.036, 0.031));
}
vec3 along(float t){ return mix(mix(KA, KB, t), mix(KB, KC, t), t); }
float tube(vec3 q){
    vec3 d = KC - KA;
    float t = sat(dot(q - KA, d) / dot(d, d));
    for(int i = 0; i < 2; i++){
        vec3 b = along(t) - q, v = 2.0 * mix(KB - KA, KC - KB, t), g = 2.0 * (KC - 2.0 * KB + KA);
        t = sat(t - dot(b, v) / max(dot(v, v) + dot(b, g), 1e-3));
    }
    return length(q - along(t));
}
// Its parts. Distance, and what is there: 1 dark metal, 2 the cartridge, 4 bright metal. (3 is the diamond, see pierce.)
vec2 head(vec3 q){
    vec3 b = q - vec3(0.0, HUNG + OFF, 0.0);
    vec3 root = vec3(0.0, 0.275 + HUNG + OFF, 0.31), end = vec3(0.0, TIP.y + OFF + 0.116 * GEM, 0.012);
    float lever = rod(q, end, root, mix(0.0085, 0.0125, sat((q.z - 0.012) / 0.30)));
    lever = min(lever, rod(q, end - vec3(0.0, 0.006, 0.0), end + vec3(0.0, 0.004, 0.004), 0.0165));           // the collar that holds the stone
    lever = min(lever, rod(q, root - vec3(0.0, 0.010, 0.030), root, 0.024));                                  // and the one it swings in
    vec2 best = vec2(lever, 4.0);
    vec3 c = b - vec3(0.0, 0.345, 0.45);
    float body = brick(c, vec3(0.140, 0.088, 0.25), 0.007), across = abs(c.x);
    body = max(body, 0.981 * (across - 0.119 - 0.20 * c.y));                                                  // narrower below
    body = max(body, 0.7071 * (across - c.z - 0.347));                                                        // its front corners cut
    body = max(body, dot(c - vec3(0.0, -0.088, -0.12), vec3(0.0, -0.7507, -0.6607)));                         // its nose cut away over the needle
    body = max(body, -brick(c - vec3(0.0, 0.05, 0.02), vec3(0.150, 0.005, 0.20), 0.002));                     // a groove along its flanks
    for(int i = 0; i < 3; i++) body = max(body, -brick(vec3(across - 0.128, c.y + 0.030 + 0.016 * float(i), c.z - 0.06), vec3(0.030, 0.0035, 0.12), 0.001));   // and fins
    if(body < best.x) best = vec2(body, 2.0);
    vec3 s = b - vec3(0.0, 0.468, 0.50);
    vec2 w = vec2(max(outline(s.xz), s.z < -0.20 ? holes(s.xz) : -1.0) + 0.005, abs(s.y) - 0.011);
    float shell = min(max(w.x, w.y), 0.0) + length(max(w, 0.0)) - 0.005;
    shell = max(shell, -brick(vec3(abs(s.x) - 0.085, s.y, s.z - 0.02), vec3(0.014, 0.05, 0.13), 0.013));        // two slots for the screws
    vec3 g = vec3(b.x - 0.150, b.y - 0.468 - 2.2 * sq(max(b.x - 0.160, 0.0)), b.z - 0.21 + 0.25 * max(b.x - 0.150, 0.0));      // the lift for a finger
    shell = min(shell, 0.8 * brick(g - vec3(0.065, 0.0, 0.0), vec3(0.070, 0.006, 0.013 - 0.03 * max(g.x - 0.04, 0.0)), 0.005));
    if(shell < best.x) best = vec2(shell, 1.0);
    float bolt = drum(length(vec2(abs(s.x) - 0.085, s.z + 0.02)), s.y - 0.024, 0.030, 0.012);
    bolt = max(bolt, -brick(vec3(abs(s.x) - 0.085, s.y - 0.038, s.z + 0.02), vec3(0.030, 0.006, 0.005), 0.001));
    float ring = drum(length(b.xy - vec2(0.0, 0.475)), b.z - 0.95, 0.056, 0.055);
    ring = min(ring, drum(length(b.xy - vec2(0.0, 0.475)), b.z - 0.86, 0.040, 0.05));
    bolt = min(bolt, ring);
    return bolt < best.x ? vec2(bolt, 4.0) : best;
}
vec2 mount(vec3 q){
    vec3 m = q - KC, v = normalize(KC - KB), n = normalize(vec3(v.x, 0.0, v.z));
    float r = length(m.xz);
    float stem = drum(r, m.y + 3.15, 0.20, 3.00);                                                               // it goes down past the record into the dark
    stem = min(stem, drum(r, m.y + 0.52, 0.40, 0.05));                                                          // the board it stands on
    stem = min(stem, max(abs(r - 0.255) - 0.022, abs(m.y) - 0.070));                                           // the ring it swings in
    float ax = dot(m, v), off = length(m - v * ax);
    float load = drum(off, ax - 0.56, 0.165, 0.17);
    load = max(load, -(max(abs(ax - 0.47) - 0.010, 0.150 - off)));
    load = min(load, drum(off, ax - 0.30, 0.034, 0.34));
    load = min(load, max(length(vec2(dot(m, n), m.y)) - 0.030, abs(dot(m, vec3(-n.z, 0.0, n.x))) - 0.29));
    return load < stem ? vec2(load, 4.0) : vec2(stem, 1.0);
}
vec2 part(int k, vec3 q){
    if(k == 0) return head(q);
    if(k == 1) return vec2(tube(q) - 0.034, 4.0);
    return mount(q);
}
vec2 arm(vec3 q){
    vec2 best = part(1, q), h = q.z < 1.6 ? head(q) : best;
    if(h.x < best.x) best = h;
    if(q.z > 2.6 || distance(q, KC) < 1.73) h = mount(q);
    return h.x < best.x ? h : best;
}
bool span(vec3 o, vec3 d, vec3 lo, vec3 hi, out float t0, out float t1){       // the part of a ray that lies in a box
    vec3 i = 1.0 / d, a = (lo - o) * i, b = (hi - o) * i, n = min(a, b), f = max(a, b);
    t0 = max(max(n.x, n.y), max(n.z, 0.0)); t1 = min(f.x, min(f.y, f.z));
    return t1 > t0;
}
vec3 turned(vec3 d){ return vec3(dot(d, NX), d.y, dot(d, NZ)); }
// How far along a ray the arm is, and what of it. y 0: nothing.
vec2 meet(vec3 o, vec3 d, float most, int steps){
    vec3 a = local(o), b = turned(d);
    float t0, t1, gem = pierce(a, b);
    vec2 best = gem > 0.0 && gem < most ? vec2(gem, 3.0) : vec2(most, 0.0);
    for(int k = 0; k < 3; k++){                                          // most looks pass by all three
        if(!span(a, b, LO[k], HI[k], t0, t1)) continue;
        for(int i = 0; i < steps && t0 < min(t1, best.x); i++){
            vec2 h = part(k, a + b * t0);
            if(h.x < 0.0006 * t0 + 0.0003){ best = vec2(t0, h.y); break; }
            t0 += h.x * 0.92;
        }
    }
    return best;
}
// How much of a lamp's light gets past the arm.
float shaded(vec3 o, vec3 d){
    vec3 a = local(o), b = turned(d);
    float t0, t1, s = 1.0;
    for(int k = 0; k < 3; k++){
        if(!span(a, b, LO[k] - 0.10, HI[k] + 0.10, t0, t1)) continue;    // as far round it as its shadow is soft
        t0 = max(t0, 0.03);
        for(int i = 0; i < 16 && t0 < t1 && s > 0.01; i++){
            float h = part(k, a + b * t0).x;
            s = min(s, 0.5 + 7.0 * h / t0);
            t0 += clamp(h, 0.03, 0.6);
        }
    }
    return smoothstep(0.0, 1.0, s);
}
vec3 facing(vec3 q, float wide){
    vec2 e = vec2(1.0, -1.0) * max(0.0012, wide);
    vec3 n = normalize(e.xyy * arm(q + e.xyy).x + e.yyx * arm(q + e.yyx).x + e.yxy * arm(q + e.yxy).x + e.xxx * arm(q + e.xxx).x);
    return n.x * NX + n.y * vec3(0.0, 1.0, 0.0) + n.z * NZ;
}

// ------------------------------------------------------------------------------------------------ light
float touching(){ return smoothstep(0.014, 0.0, OFF); }
float struck(){ return u_time < u_begins ? 0.0 : exp(-(u_time - u_begins) / 0.40); }          // it has just touched
// The hollows of the arm, where parts meet: less light gets there. 1 open.
float open_(vec3 q, vec3 n){
    float s = 0.0;
    for(int i = 1; i <= 4; i++){ float h = 0.016 * float(i); s += (h - arm(q + n * h).x) / h * (1.15 - 0.2 * float(i)); }
    return exp(-0.95 * max(s, 0.0));
}
float burning(){ return touching() * (0.16 + 0.62 * sq(u_level) + 0.30 * u_kick * u_big + 0.15 * u_drop + 0.55 * struck()); }    // the light where the needle meets the land
// Two far lamps for the shine of the record when it is seen from above. They stand still while it turns.
vec3 lamp(int i){ float a = PHN + (i == 0 ? 2.05 : 0.55) + 0.10 * sin(0.07 * u_clock); return normalize(vec3(cos(a), i == 0 ? 0.70 : 0.85, sin(a))); }
// The shine of a groove: bright where the half way between light and eye stands across it.
float groove(vec3 t, vec3 l, vec3 v, float tight){ float h = dot(t, normalize(l + v)); return pow(max(1.0 - h * h, 0.0), tight); }

float march(vec3 o, vec3 d){
    float top = TALL * (1.40 * HEAVE + 1.3 * SHA) + 0.004;
    float t = o.y > top ? (d.y < 0.0 ? (o.y - top) / -d.y : -1.0) : 0.004;
    if(t < 0.0) return -1.0;
    float a = dot(d.xz, d.xz), b = dot(o.xz, d.xz), c = dot(o.xz, o.xz) - PLATTER * PLATTER, k = b * b - a * c;
    if(k <= 0.0) return -1.0;
    k = sqrt(k);
    float in_ = (-b - k) / a;
    if(in_ > t){                                                        // from outside: over the rim, or against the platter's edge, or under it
        float y = o.y + d.y * in_;
        if(y < LOWER) return y > LOWER - EDGE ? in_ : -1.0;
        t = in_;
    }
    float end = (-b + k) / a;
    if(d.y > 0.0) end = min(end, (top - o.y) / d.y);
    float was = t, gap = 0.0, g = 0.0, wide = 1.7 / (FOC * 0.5 * u_res.y * PIT);
    for(int i = 0; i < 420; i++){                                       // (most rays take thirty; one that skims every ridge on its way to the label, hundreds)
        if(t > end) return -1.0;
        SOFT = 0.0004 + sq(wide * t);
        vec3 q = o + d * t;
        g = q.y - height(q.xz);
        if(g < 0.0005 * t) break;
        was = t; gap = g;
        float on = mix(0.35, 0.8, smoothstep(0.6, 1.6, t)) * g, r2 = dot(q.xz, q.xz), away = dot(q.xz, d.xz);
        if(ACROSS < 1.0){                                                // never past a crest without a look at it, or the thin ones would be torn
            float v = (q.x * d.z - q.z * d.x) / (r2 * TAU) - away / (sqrt(r2) * PIT);                            // how fast it crosses the ridges
            on = min(on, ((v > 0.0 ? step(0.0, ACROSS) : -step(ACROSS, 0.0)) - ACROSS) / (abs(v) > 1e-4 ? v : 1e-4));
        } else if(r2 < INNER * INNER) on = min(on, (sqrt(away * away - a * (r2 - INNER * INNER)) - away) / a);   // to the far shore of the lake
        t += clamp(on, 0.0010 * t, max(0.016, 0.30 * (q.y - TALL * HEAVE)));                                    // in among the ridges only short ones: a long one is through a thin crest, and the land has pinholes
    }
    if(g >= 0.0 || gap <= 0.0) return t;
    for(int j = 0; j < 4; j++){                                                                                 // it is between the last two places
        float m = mix(was, t, clamp(gap / (gap - g), 0.1, 0.9)), gm = o.y + d.y * m - height(o.xz + d.xz * m);
        if(gm < 0.0){ t = m; g = gm; } else { was = m; gap = gm; }
    }
    return mix(was, t, gap / (gap - g));
}

// The lamps' streaks across a record: white where they are brightest, the colours of the look where the light is split.
vec3 shine(vec3 P, vec3 n, vec3 V, vec3 er, vec3 et, float wob, float r){
    vec3 c = vec3(0.0), t = normalize(et + er * wob), key = moonlight();
    for(int i = 0; i < 2; i++){
        vec3 L = lamp(i), H = normalize(L + V);
        float x = dot(t, H), g = exp(-sq(x) * (i == 0 ? 210.0 : 120.0)) + 0.045 * exp(-sq(x) * 16.0);
        float turn = 0.25 + 0.75 * pow(sat(dot(n, H)), 7.0);
        c += g * turn * mix(key, dye(vivid(palc(1.6 * dot(H, er) + 0.30 * r + 1.2 * x + (i == 0 ? 0.0 : 0.45)), 1.6)), 0.30 + 0.60 * sat(6.0 * abs(x))) * (i == 0 ? 1.0 : 0.55);
    }
    return c;
}

vec2 sq2(vec2 v){ return v * v; }
vec2 sat2(vec2 v){ return clamp(v, 0.0, 1.0); }
// The land where a ray meets it.
vec3 land(vec3 P, vec3 d, float t){
    vec2 q = P.xz;
    float r = length(q);
    vec3 V = -d, er = vec3(q.x, 0.0, q.y) / max(r, 1e-3), et = vec3(-er.z, 0.0, er.x);
    float foot = t / (FOC * 0.5 * u_res.y);                             // a pixel's size there
    vec3 key = moonlight(), toMoon = MOON - P;
    float dm = length(toMoon);
    toMoon /= dm;
    vec3 toTip = TIP + vec3(0.0, 0.03, 0.0) - P;
    float dt = length(toTip);
    toTip /= dt;

    if(P.y < LOWER - 0.0004 && r > PLATTER - 0.0012 * max(t, 1.0)){      // the platter's side (its top, a hair low by rounding, is none): turned metal with two rows of lights let into it
        float an = atan(q.y, q.x) - PHN, n = 264.0, col = floor(an / TAU * n), x = (fract(an / TAU * n) - 0.5) * TAU * r / n;
        float down = (LOWER - P.y) / EDGE, row = floor(down * 2.0), y = (fract(down * 2.0) - 0.5) * 0.5 * EDGE, wide = foot / max(dot(V, er), 0.05);
        float f = abs(fract((col + 0.5) / n + 0.5) * 2.0 - 1.0), s = specSoft(mix(0.04, 0.90, f), 0.0, 1.5);
        float lamp_ = smoothstep(0.021 + foot, 0.021 - foot, abs(y)) * smoothstep(0.0150 + wide, 0.0150 - wide, abs(x));
        lamp_ = mix(lamp_, 0.22, smoothstep(0.010, 0.034, wide));
        float lathe = 0.8 + 0.2 * cos(TAU * 34.0 * down) * smoothstep(0.35, 0.12, 34.0 * foot / EDGE);
        vec3 H = normalize(V + lamp(0));
        vec3 c = key * (0.050 * pow(sat(dot(er, H)), 9.0) + 0.020 * pow(1.0 - sat(dot(er, V)), 3.0) + 0.030 * sat(dot(er, toMoon))) * lathe;
        c += dye(mix(C_LOW, C_MID, 0.4)) * 0.012 * lathe;
        return c * (1.0 - 0.7 * lamp_) + mix(ink(f), ink(0.35 + 0.3 * row), 0.4) * lamp_ * (0.03 + 1.1 * smoothstep(0.20 + 0.28 * row, 0.40 + 0.28 * row, s)) + key * 0.10 * bell(down / 0.05);
    }
    if(r > RIM){                                                        // the platter's top: a strobe's dots, and the sound on them now
        float an = atan(q.y, q.x) - PHN, n = 132.0, col = floor(an / TAU * n), x = (fract(an / TAU * n) - 0.5) * TAU * r / n;
        float row = floor((r - 3.030) / 0.044), y = (r - 3.030) - (row + 0.5) * 0.044;
        float f = abs(fract((col + 0.5) / n + 0.5) * 2.0 - 1.0), s = specSoft(mix(0.04, 0.90, f), 0.0, 1.5);
        float dot_ = smoothstep(0.0145 + foot, 0.0145 - foot, length(vec2(x, y))) * step(0.0, row) * step(row, 2.0);
        dot_ = mix(dot_, 0.08, smoothstep(0.02, 0.07, foot / max(-d.y, 0.01)));                                 // from far away and edge on, one faint line
        float lit = smoothstep(0.18 + 0.24 * row, 0.34 + 0.24 * row, s);
        return vec3(0.004) + 0.16 * shine(P, vec3(0.0, 1.0, 0.0), V, er, et, 0.0, r) * (1.0 - dot_) + mix(ink(f), ink(0.35 + 0.30 * row), 0.4) * dot_ * (0.045 + 1.25 * lit);
    }

    vec4 s = place(q, r);
    bool cutland = r < OUTER && r > INNER && s.z > 0.0 && s.z < TURNS;
    float e = max(0.0012, 0.7 * foot), h = height(q);
    vec3 n = normalize(vec3(h - height(q + vec2(e, 0.0)), e, h - height(q + vec2(0.0, e))));
    vec3 sheer = n;                                                     // the slope to the pixel. For the light it is taken on both sides and wider, so a crest is round and holds a clean rim
    e = clamp(0.80 * foot / max(-dot(n, d), 0.04), 0.05 * PIT, 0.12 * PIT);
    n = normalize(vec3(height(q - vec2(e, 0.0)) - height(q + vec2(e, 0.0)), 2.0 * e, height(q - vec2(0.0, e)) - height(q + vec2(0.0, e))));
    vec4 c = cutland ? cut(abs(2.0 * s.x), s.z) : vec4(0.0);
    float on = cutland ? onland(s.z) : 0.0, f = abs(2.0 * s.x), age = max(wake(s), 0.0), played = cutland ? smoothstep(0.0, 0.05, wake(s)) : 0.0;
    // Lines along the groove, as fine as the picture can hold: finer ones the nearer it is.
    float fine = 0.5, k = dot(er, d) / min(dot(d, sheer), -0.02);
    foot *= length(vec2(dot(er, RGT) - k * dot(RGT, sheer), dot(er, UPW) - k * dot(UPW, sheer)));                        // how much of the groove's width a pixel covers on this slope
    if(cutland){
        float a = 0.5 + 0.5 * cos(TAU * 7.0 * s.x), b = 0.5 + 0.5 * cos(TAU * 23.0 * s.x), g = 0.5 + 0.5 * cos(TAU * 71.0 * s.x), w = foot / PIT;
        fine = mix(0.5, a, smoothstep(0.30, 0.10, 7.0 * w));
        fine = mix(fine, fine * (0.35 + 1.30 * b), smoothstep(0.30, 0.12, 23.0 * w));
        fine = mix(fine, fine * (0.55 + 0.90 * g), smoothstep(0.30, 0.12, 71.0 * w));
    } else if(r < OUTER) fine = mix(0.5, 0.5 + 0.5 * cos(TAU * (r - 1.0) * 60.0), smoothstep(0.30, 0.10, foot * 60.0));

    float valley = cutland ? sat(h / (TALL * 0.55)) : 1.0, ao = mix(0.22, 1.0, valley);
    float fres = pow(1.0 - clamp(dot(n, V), 0.14, 1.0), 5.0);           // not to the last: where a slope lies along the look it would break into dots
    vec3 col = vec3(0.0);
    // The path the light from the middle lays over the ridges, as the moon does over water.
    float path = groove(et, toMoon, V, 60.0) * sat(0.35 + dot(n, toMoon)) * ao;
    float lamp1 = (0.55 + 0.55 * u_level + 0.5 * u_kick * u_big) / (0.45 + 0.30 * dm * dm);                       // it falls off: the ridges nearest the middle stand in it
    col += key * path * (0.10 + 0.55 * fres) * mix(1.5, 0.12, HIGH) * (0.6 + 0.8 * fine) * lamp1;
    col += key * 0.045 * sat(dot(n, toMoon)) * ao * (1.0 - 0.6 * HIGH) * lamp1;
    // The needle's light on the land about it.
    float fall = burning() / (sq(dt) + 0.0035);
    col += glow(dt) * fall * (0.0028 * sat(0.15 + dot(n, toTip)) * (0.35 + 1.3 * fine) + 0.0050 * groove(et, toTip, V, 24.0) * sat(0.2 + dot(n, toTip)) * (0.25 + 1.4 * fine));
    // The record's own shine.
    float wob = cutland ? (c.r - 0.45) * 0.30 * sin(TAU * 1.5 * s.x + 1.0) : 0.0, dim = HIGH > 0.0 ? shaded(P + vec3(0.0, 0.01, 0.0), lamp(0)) : 1.0;
    col += shine(P, n, V, er, et, wob, r) * mix(0.02, 0.62, HIGH) * (0.25 + 1.2 * fine) * ao * dim * (cutland ? 1.0 : 0.25);
    col += key * HIGH * 0.010 * sat(dot(n, lamp(0))) * ao * dim;

    if(cutland){
        // What was played glows where it was loud, white hot under the needle and cooling as it turns away. When a pitch sounds
        // again, every place on the record where it was ever played lights up with it.
        vec3 dyed = paint(q, f);
        float loud = c.r * c.r * c.r, was = specSoft(f, 0.10 / 4.267, 1.8), is = specSoft(f, 0.0, 1.2), now = 0.35 * sq(is) + 1.1 * max(is - was, 0.0);
        float fresh = exp(-age / 0.16), warm = exp(-age / 1.3), old = exp(-age / 9.0);
        float body = loud * mix(0.10 + 2.6 * fine * fine, 0.25 + 1.25 * fine, HIGH);
        body = mix(body, (0.30 + 0.70 * loud) * (0.45 + 0.9 * fine), 0.8 * OVER);
        float lit = played * (0.9 * fresh + 0.55 * warm + 0.24 * old + 0.18 + 0.16 * u_drop + 0.62 * OVER + (0.30 + 0.75 * u_drop) * now * (0.5 + 0.9 * c.a));
        float crest = bell(s.x / 0.020) * played * (0.7 * fresh + 0.30 * warm + 0.05 * old) * (0.2 + c.r);
        vec3 shines = mix(dyed, hot(), 0.7 * fresh) * lit * body + mix(hot(), dyed, 0.35) * crest;
        col += on * mix(1.0, dim, 0.5) * shines / (1.0 + mix(0.75, 0.20, HIGH) * luma(shines));                 // it keeps its colour where it is brightest
        col += on * (1.0 - played) * dyed * (loud * fine * (0.014 + 0.04 * now) + 0.050 * (1.0 - HIGH) * pow(1.0 - sat(dot(n, V)), 2.5) * ao * (0.4 + fine));   // the song to come, a trace
        // The sound runs out from the cover over the ridges, the lowest under the needle and the highest opposite.
        float an = abs(s.w - floor(s.w) - 0.5) * 2.0, late = (r - 1.0) / 1.15, g = mix(0.85, 0.05, an);
        float wave = specSoft(g, late / 4.267, 2.0);
        // (seen so flat that a pixel cannot tell where across its ridge it is: the mean of it, or it is grain)
        float sure = smoothstep(0.30, 0.06, (0.0012 * t + foot) * abs(dot(er, d)) / (max(-d.y, 0.012) * PIT));
        col += on * mix(ink(g), key, 0.2) * wave * wave * wave * mix(0.30, bell((f - 0.1) / 0.32) * (0.3 + fine), sure) * exp(-0.55 * late) * (0.10 + 0.22 * u_drop) * mix(1.4, 1.0, HIGH);
    } else if(r < INNER){
        // The badge, and in the smooth ring round it the sound itself as two lines, left and right.
        vec2 lies = vec2(dot(q, ASIDE), dot(q, AHEAD));
        float slope = 1.0 / max(-d.y, 0.06), lying = foot * mix(1.0, slope, 0.45), th = atan(lies.x, -lies.y), w = 0.0030 + 0.6 * lying, thin = min(1.0, 0.0062 / w);        // edge on a line gets fainter, not thicker
        float swing = 0.052 * smoothstep(0.016, 0.004, lying);                                                    // and calm, where a pixel covers more than its waves
        vec2 live = vec2(1.0), was = vec2(0.0);
        if(r > LABEL) for(int i = -3; i <= 3; i++){                                                               // the nearest of the pieces it is made of
            float step_ = max(0.005, 1.3 * foot / r), at = float(i) * step_;
            vec2 is = vec2(1.143, 1.178) + swing * wave(0.02 + 0.96 * abs(fract((th + at) / TAU) * 2.0 - 1.0)) - r;
            if(i > -3){
                float a0 = (at - step_) * r, a1 = step_ * r;
                vec2 k = sat2(-(a0 * a1 + was * (is - was)) / (a1 * a1 + sq2(is - was))), y = was + (is - was) * k;
                live = min(live, sqrt(sq2(a0 + a1 * k) + sq2(y)));
            }
            was = is;
        }
        vec3 R = reflect(d, vec3(0.0, 1.0, 0.0));
        float mirror = 0.045 + 0.80 * pow(1.0 - sat(-d.y), 5.0), edge = smoothstep(LABEL + 0.5 * foot, LABEL - 0.5 * foot, r);
        col *= 0.35;
        vec3 seen = sky(R) + crown(P + R * 0.002, R, 9.0, foot / max(t, 1e-3)) * 0.55;
        if(r > LABEL){
            col += (mix(dye(C_HI), hot(), 0.3) * (1.1 * bell(live.x / w) + 0.08 * bell(live.x / 0.020)) + mix(dye(C_MID), dye(C_HI), 0.3) * (0.8 * bell(live.y / w) + 0.07 * bell(live.y / 0.020))) * (0.3 + 0.9 * u_level) * thin;
            col += seen * (mirror + 0.10) + key * 0.10 * bell((r - LABEL - 0.012) / (0.004 + 0.5 * foot)) * thin;
        }
        if(edge > 0.0){                                                 // printed, under a coat of clear lacquer, and lit from below as a sign is
            float px = foot * mix(1.0, slope, 0.35) / LABEL;
            wf_meter_px = px;
            vec4 b = badge_print(lies / LABEL, px);
            if(u_sprite_k <= 0.0) b = vec4(pow(textureLod(u_art, 0.5 + 0.5 * vec2(lies.x, -lies.y) / LABEL, max(0.0, log2(0.5 * px * float(textureSize(u_art, 0).x)))).rgb, vec3(2.2)), 1.0);
            vec3 print_ = b.rgb * (0.80 + 0.30 * u_energy + 0.20 * u_kick * u_big + 0.35 * OVER) + dye(mix(C_BG, C_LOW, 0.5)) * 0.006;
            print_ += 0.10 * shine(P, vec3(0.0, 1.0, 0.0), V, er, et, 0.0, r) * (0.3 + 0.7 * HIGH) + seen * mirror * 0.75;
            col = mix(col, print_, edge);
        }
    }
    // The drop itself: a wave that lifts the land and sets light to it as it goes by.
    float x = r - SHR;
    return col + SHA * (hot() * 1.5 * bell(x / 0.022) + mix(paint(q, 0.3), key, 0.35) * (x < 0.0 ? exp(5.0 * x) : bell(x / 0.05)) * (0.12 + 1.5 * fine * valley)) * step(SHR, 4.0);
}

// What stands about the arm, for its metal to mirror.
vec3 around(vec3 P, vec3 R, vec3 toMoon){
    vec3 key = moonlight();
    float m = sat(dot(R, toMoon)), a = sat(dot(R, lamp(0))), b = sat(dot(R, lamp(1)));
    vec3 c = 0.4 * C_BG + dye(mix(C_LOW, C_MID, 0.45)) * (0.06 + 0.06 * u_mid) * exp(-5.0 * abs(R.y));
    c += key * (1.7 * pow(m, 40.0) + 0.22 * pow(m, 6.0));
    c += HIGH * key * (2.4 * smoothstep(0.86, 0.92, a) + 0.16 * pow(a, 7.0) + 1.3 * smoothstep(0.90, 0.94, b) + 0.10 * pow(b, 7.0));
    // Over the record hangs a ring of light, for what lies flat.
    c += HIGH * mix(key, dye(vivid(C_MID, 1.5)), sat(2.0 - 2.1 * R.y)) * (0.62 * bell((R.y - 0.905 - 0.02 * sin(3.0 * atan(R.z, R.x) + 0.1 * u_clock)) / 0.028) + 0.10 * smoothstep(0.55, 0.95, R.y));
    if(R.y < 0.0){                                                      // the glowing land under it
        vec3 G = P + R * (max(P.y - 0.06, 0.0) / max(-R.y, 0.03));
        float r = length(G.xz), late = fract((atan(G.z, G.x) - PHN) / TAU) * u_spin.w, off = distance(G, TIP);
        float trail = exp(-late / 0.9) * bell((r - RN) / (0.55 * PIT)), was = smoothstep(-0.6 * PIT, 0.6 * PIT, r - RN);
        c += (glow(off) * burning() * 0.012 / (off * off + 0.014) + paint(G.xz, 0.2) * (0.9 * trail + (0.03 + 0.10 * u_level) * was)) * smoothstep(0.0, -0.25, R.y) * step(INNER, r) * step(r, OUTER);
    }
    return c;
}
// The diamond. A ray goes in, is thrown about between its facets and comes out where it may, each colour on a way of its own. What it
// sees out there: the sky, the land, the light at its own point, and the pitches, each a small lamp that is as bright as it is loud.
vec3 diamond(vec3 P, vec3 q, vec3 d, vec3 toMoon){
    vec3 at = (q - vec3(0.0, TIP.y + OFF, 0.0)) / GEM, v0 = turned(d), n0 = face(at), col = vec3(0.0), dir[12], tint[12];
    n0 = normalize(n0 - v0 * max(dot(n0, v0) + 0.04, 0.0));                                                     // one that is seen edge on still faces us
    vec3 n = n0.x * NX + n0.y * vec3(0.0, 1.0, 0.0) + n0.z * NZ;
    for(int i = 0; i < 12; i++){
        float h = float(i), f = mix(0.04, 0.88, h / 11.0), a = 2.4 * h + 0.06 * u_flow, y = fract(0.618 * h + 0.2) * 1.7 - 0.6;
        dir[i] = vec3(sqrt(1.0 - y * y) * vec2(cos(a), sin(a)), y).xzy;
        tint[i] = mix(ink(f), vec3(1.0), 0.25) * 2.6 * sq(specSoft(f, 0.0, 1.4));
    }
    float fres = 0.17 + 0.83 * pow(1.0 - sat(-dot(n0, v0)), 5.0), lit = burning();
    for(int c = 0; c < 3; c++){
        float ior = 2.33 + 0.075 * float(c), left = 1.0 - fres;
        vec3 v = refract(v0, n0, 1.0 / ior), p = at + v * 1e-4;
        for(int b = 0; b < 6; b++){
            vec3 m, w = vec3(0.0, 0.006, 0.0) - p;
            float far = facet(p, v, m), near = clamp(dot(w, v), 0.0, far);
            vec3 miss = w - v * near;
            col[c] += left * lit * hot()[c] * (0.000035 / (dot(miss, miss) + 0.000022));                      // its own light, seen through the stone
            p += v * far;
            vec3 o = refract(v, -m, ior);
            if(dot(o, o) > 0.0){
                float back = 0.17 + 0.83 * pow(1.0 - sat(dot(o, m)), 5.0);
                vec3 out_ = o.x * NX + o.y * vec3(0.0, 1.0, 0.0) + o.z * NZ, seen = 1.6 * around(P, out_, toMoon);
                for(int i = 0; i < 12; i++) seen += tint[i] * smoothstep(0.90, 0.955, dot(o, dir[i]));
                col[c] += left * (1.0 - back) * seen[c];
                left *= back;
                if(left < 0.05) break;
            }
            v = reflect(v, m);
        }
    }
    vec3 r = reflect(d, n), glint = around(P, r, toMoon), l = turned(r);
    for(int i = 0; i < 12; i++) glint += tint[i] * smoothstep(0.90, 0.955, dot(l, dir[i]));
    col += glint * fres;
    return col / (1.0 + 0.20 * luma(col));
}
vec3 metal(vec3 P, vec3 d, float what){
    float pix = distance(P, CAM) / (FOC * 0.5 * u_res.y);
    vec3 q = local(P), toMoon = normalize(MOON - P);
    if(what > 2.5 && what < 3.5) return diamond(P, q, d, toMoon);
    vec3 n = facing(q, 0.45 * pix), V = -d, key = moonlight(), b = q - vec3(0.0, HUNG + OFF, 0.0), toTip = TIP + vec3(0.0, 0.03 + OFF, 0.0) - P;
    float dt = length(toTip);
    toTip /= dt;
    if(what < 1.5 || what > 3.5) n = normalize(n + 0.010 * (tnoise(vec3(q.x * 260.0, q.y * 260.0, q.z * 7.0)) - 0.5));   // brushed along the arm

    vec3 R = reflect(d, n), env = around(P, R, toMoon);
    float fres = pow(1.0 - sat(dot(n, V)), 5.0), near = burning() / (sq(dt) + 0.012), free = open_(q, turned(n));
    float bright = what > 3.5 ? 0.80 : what > 1.5 ? 0.07 : 0.34, rough = what > 3.5 ? 0.02 : what > 1.5 ? 0.014 : 0.035;
    vec3 col = env * mix(bright, 1.0, fres) * (what < 1.5 ? mix(vec3(1.0), dye(vivid(C_LOW, 1.2)), 0.45) : vec3(1.0));
    col += glow(dt) * near * (rough * 0.60 * sat(dot(n, toTip)) + 0.010 * bright * pow(sat(dot(R, toTip)), 10.0));
    col += key * rough * (0.9 * sat(dot(n, toMoon)) + HIGH * (0.50 * sat(dot(n, lamp(0))) + 0.20 * sat(dot(n, lamp(1)))));
    col *= free;
    if(what > 1.5 && what < 2.5){                                       // the cartridge: a lit seam, and a meter along its flanks
        float seam = bell((b.y - 0.395) / 0.004) * step(abs(b.z - 0.45), 0.20);
        col += dye(C_HI) * seam * (0.25 + 1.3 * u_level);
        float led = floor((b.z - 0.27) / 0.036), y = abs(fract((b.z - 0.27) / 0.036) - 0.5);
        float cell = step(0.0, led) * step(led, 9.0) * smoothstep(0.40, 0.32, y) * smoothstep(0.010, 0.007, abs(b.y - 0.345)) * step(0.12, abs(b.x));
        col += mix(dye(C_MID), dye(C_HOT), led / 9.0) * cell * (0.04 + 1.3 * smoothstep(led / 10.0, led / 10.0 + 0.08, u_level));
        // On its nose, what it hears: the pitches side by side, the lowest on the left.
        vec3 c = b - vec3(0.0, 0.345, 0.45);
        float v = dot(c - vec3(0.0, -0.088, -0.12), vec3(0.0, 0.6607, -0.7507)), on = step(0.985, dot(turned(n), vec3(0.0, -0.7507, -0.6607)));
        float X = (c.x + 0.096) / 0.01067, Y = (v - 0.030) / 0.0105, i = floor(X), j = floor(Y);
        float tile = on * step(0.0, i) * step(i, 17.0) * step(0.0, j) * step(j, 9.0) * smoothstep(0.42, 0.34, abs(fract(X) - 0.5)) * smoothstep(0.40, 0.30, abs(fract(Y) - 0.5));
        float hears = specSoft(mix(0.04, 0.90, (i + 0.5) / 18.0), 0.0, 1.2);
        float pane = on * smoothstep(0.1035, 0.1015, abs(c.x)) * smoothstep(0.021, 0.023, v) * smoothstep(0.145, 0.143, v);
        col = mix(col, env * (0.05 + 0.95 * fres), pane);                                                       // black glass
        col += mix(ink(0.12), hot(), sq((j + 1.0) / 10.0)) * tile * (0.012 + 1.15 * smoothstep(j / 10.0, j / 10.0 + 0.10, hears));
        // Over that, the left and the right channel, each from the middle outwards.
        vec4 sides = cut(0.25, T);
        float front = step(turned(n).z, -0.95), k = abs(c.x) / 0.0062, cell2 = floor(k), y2 = smoothstep(0.0050, 0.0036, abs(c.y - 0.057)) * smoothstep(0.42, 0.34, abs(fract(k) - 0.5));
        col += front * y2 * step(0.5, cell2) * step(cell2, 15.0) * mix(dye(vivid(C_MID, 1.4)), hot(), sq(cell2 / 16.0)) * (0.012 + 0.95 * smoothstep(cell2 / 16.0, cell2 / 16.0 + 0.06, (c.x < 0.0 ? sides.g : sides.b) * (0.55 + 0.6 * u_level)));
    }
    if(what < 1.5 && b.z < 1.2){                                        // a line let into the headshell, all the way round
        vec3 s = b - vec3(0.0, 0.468, 0.50);
        float edge = -outline(s.xz), wide = max(0.0014, 0.6 * pix), top = step(0.6, abs(n.y)) * step(abs(s.y), 0.017 + pix);
        col = mix(col, vec3(0.0), 0.7 * bell((edge - 0.017) / (2.2 * wide)) * top);
        col += dye(vivid(C_MID, 1.4)) * bell((edge - 0.017) / wide) * (0.22 + 0.9 * u_level) * top;
    }
    return col;
}

#ifdef WF_VERTEX
// ------------------------------------------------------------------------------------------------ the notes
const int NOTES = 580000, SPARKS = 24000;
vec3 look(vec3 P){                                                      // where a place is in the picture, and how far away
    vec3 d = P - CAM;
    float z = dot(d, FWD);
    return vec3(vec2(dot(d, RGT), dot(d, UPW)) / max(z, 1e-3) * FOC, z);
}
void particle(int id, out vec2 p, out float radius, out vec3 light){
    setup();
    p = vec2(0.0); radius = 0.0; light = vec3(0.0);
    vec3 h = hash33(vec3(float(id), 7.0, 3.0)), g = hash33(vec3(float(id), 19.0, 5.0));
    float up = smoothstep(0.0, 1.0, RISE), open = open_wide();
    if(id < NOTES){
        // Every loud place on the strip has a note over it. A drop lifts them off the record, the high ones highest.
        float u = TURNS * h.x, f = h.y, x = (h.z < 0.5 ? -0.5 : 0.5) * f;
        vec4 c = cut(f, u);
        float loud = smoothstep(0.30, 0.95, c.r);
        if(loud <= 0.0) return;
        float since = T - u, age = since * u_spin.w, turn = fract(since), r = OUTER - PIT * (u + x + 0.5), a = PHN + TAU * turn;
        vec2 q = r * vec2(cos(a), sin(a));

        float is = specSoft(f, 0.0, 1.2), now = 0.35 * sq(is) + 1.1 * max(is - specSoft(f, 0.10 / 4.267, 1.8), 0.0);
        float lift = TALL * (0.06 + 0.9 * g.x * g.x) * (0.4 + c.r);
        lift += up * sq(g.x) * loud * (0.10 + 0.75 * f) * (0.35 + 0.8 * is + 0.4 * u_bass) * smoothstep(0.0, 0.08, since);
        lift += 0.55 * SHA * bell((r - SHR) / 0.22) * g.y;
        vec3 P = vec3(q.x, height(q) + lift, q.y), s = look(P);
        if(s.z < 0.03) return;
        float played = smoothstep(0.0, 0.004, since);
        float lit = played * (0.45 * exp(-age / 0.5) + 0.30 * exp(-age / 6.0) + 0.09 + 0.08 * u_drop + 0.10 * OVER + 0.8 * now * (0.4 + 1.0 * u_drop)) + (1.0 - played) * 0.02;
        lit *= loud * (0.25 + 1.5 * g.z * g.z);
        p = s.xy;
        radius = (0.0014 + 0.0020 * g.z * g.z) * FOC / s.z;
        light = mix(mix(paint(q, f), ink(f), 0.15), hot(), 0.30 * exp(-age / 0.3) * played) * lit * smoothstep(0.20, 1.10, s.z) * mix(2.4, 1.8, up);
        if(max(abs(p.x) * u_res.y / u_res.x, abs(p.y)) > 1.05) return;
        vec3 l = local(P);                                                                                      // the arm sweeps the air clear
        light *= 1.0 - up * smoothstep(0.24, 0.18, abs(l.x)) * smoothstep(0.02, 0.08, l.z) * smoothstep(1.12, 1.0, l.z);
        wf_depth = s.z; wf_soft = 0.006 + 0.006 * s.z;
        wf_blur = defocus(s.z, FOCUS, open / FOCUS);
    } else if(id < NOTES + SPARKS){
        // What flies off where the needle meets the land.
        // Four points in a row are one spark, hot at its head, so it is a thread and not a dot.
        float j = float(id - NOTES), one = floor(j / 4.0), part = j - 4.0 * one;
        h = hash33(vec3(one, 31.0, 3.0));
        float life = 0.30 + 0.70 * h.x, t = u_time / life + h.y, n = floor(t), a = (t - n) * life - part * 0.0045;
        if(a < 0.0) return;
        vec3 k = hash33(vec3(one, n, 11.0));
        float loud = specSoft(0.10 + 0.6 * k.z, (t - n) * life / 4.267, 2.0);
        vec3 v = (-NZ * (0.30 + 1.1 * k.x) + NX * 0.95 * (k.y - 0.5) + vec3(0.0, 0.40 + 1.0 * k.z * loud, 0.0)) * (0.35 + 0.9 * loud);
        vec3 P = TIP + v * a + vec3(0.0, 0.008 - 1.1 * a * a, 0.0), s = look(P);
        if(s.z < 0.03 || P.y < 0.0) return;
        p = s.xy;
        radius = (0.00034 + 0.00046 * h.z * h.z) * (1.0 - 0.14 * part) * FOC / max(s.z, 0.35);
        light = mix(hot(), dye(vivid(C_HI, 2.2)), sat(2.2 * a / life)) * 1.35 * loud * loud * touching() * sq(1.0 - a / life) * sq(1.0 - part / 4.6) * smoothstep(0.12, 0.45, s.z);
        wf_depth = s.z; wf_soft = 0.01;
        wf_blur = defocus(s.z, FOCUS, open / FOCUS);
    } else {
        // Dust in the air, close by, out of focus the nearer it is, bright where it stands before the light: it says how deep the air is.
        float j = float(id - NOTES - SPARKS);
        vec3 cell = vec3(1.5, 0.55, 1.5), home = (h - 0.5) * cell + 0.05 * vec3(sin(0.21 * u_time + TAU * g.x), sin(0.17 * u_time + TAU * g.y), sin(0.19 * u_time + TAU * g.z));
        float w = T * TAU, ca = cos(w), sa = sin(w);
        vec3 c = vec3(ca * CAM.x + sa * CAM.z, CAM.y, -sa * CAM.x + ca * CAM.z);                               // the dust turns with the land
        vec3 q = c + (fract((home - c) / cell + 0.5) - 0.5) * cell;
        vec3 P = vec3(ca * q.x - sa * q.z, q.y, sa * q.x + ca * q.z), s = look(P);
        float d = length(P - CAM);
        if(P.y < 0.0 || s.z < 0.06 || RISE > 0.6 || h.z > 0.45) return;
        p = s.xy;
        radius = (0.0009 + 0.0011 * g.x) * FOC / max(s.z, 0.25);
        vec3 toMoon = normalize(MOON - CAM);
        light = moonlight() * (0.035 + 0.30 * pow(sat(dot(normalize(P - CAM), toMoon)), 6.0)) * smoothstep(0.08, 0.2, d) * smoothstep(0.75, 0.5, d) * (1.0 - smoothstep(0.1, 0.6, RISE));
        light *= 1.2 * (0.6 + 0.4 * sin(0.9 * u_time + TAU * g.y)) * smoothstep(2.6 * TALL, 1.2 * TALL, P.y);
        wf_depth = s.z; wf_soft = 0.01;
        wf_blur = defocus(s.z, FOCUS, 0.0045 * FOC * FOC * FOC / FOCUS);
    }
}
#else
// How fast what stands at P, going by at v, moves over the picture.
vec2 passes(vec3 P, vec3 v){
    vec3 d = P - CAM, w = v - u_eye[1].xyz - cross(TURNING, d);
    float z = max(dot(d, FWD), 0.05), dz = dot(w, FWD);
    return FOC * (vec2(dot(w, RGT), dot(w, UPW)) - vec2(dot(d, RGT), dot(d, UPW)) * dz / z) / z;
}
vec4 scene(vec2 p, vec2 uv){
    setup();
    vec3 d = normalize(p.x * RGT + p.y * UPW + FOC * FWD);
    float ahead = dot(d, FWD), pix = 1.0 / (FOC * 0.5 * u_res.y);

    float t = march(CAM, d);
    bool onLand = t > 0.0;
    // The label is level: where a ray meets it is known to the last digit, and walked to only so far. Seen flat, that is the difference between print and grain.
    if(onLand && d.y < 0.0 && SHA < 0.004){
        float flat_ = -CAM.y / d.y;
        if(length((CAM + d * flat_).xz) < INNER && abs(flat_ - t) < 0.12 * t) t = flat_;
    }
    vec2 m = meet(CAM, d, onLand ? t : 14.0, 60);
    bool onArm = m.y > 0.5;
    float reach = onArm ? m.x : onLand ? t : 14.0;
    vec3 P = CAM + d * reach, col;

    float sunk = onArm ? 1.0 - exp(min(1.2 * (P.y - LOWER), 0.0)) : 1.0;                                        // how far the arm's post has gone down into the dark

    if(onArm) col = metal(P, d, m.y);
    else if(onLand) col = land(P, d, t);
    if(sunk > 0.0 && !(onLand && !onArm)){
        float g = d.y < 0.0 ? (LOWER - CAM.y) / d.y : 0.0;
        vec2 q = (CAM + d * g).xz;
        col = mix(onArm ? col : vec3(0.0), sky(d), sunk);
        if(g > 0.0 && HIGH > 0.0) col += HIGH * rays(q, length(q));
    }

    // Mist lies in the valleys: the nearer ridges stand dark before the farther ones.
    float deep = 0.75 * TALL, end = min(reach, 3.4), y0 = CAM.y, y1 = max(y0 + d.y * end, 0.0), dy = (y1 - y0) / deep;
    float thick = end * 1.15 * exp(-y0 / deep) * (abs(dy) > 1e-3 ? (1.0 - exp(-dy)) / dy : 1.0);
    if(onLand && !onArm) thick *= mix(1.0, 0.12, smoothstep(INNER + 0.03, INNER - 0.06, length(P.xz)));         // it keeps to the land: over the badge it is clear
    float mist = (1.0 - exp(-thick)) * (1.0 - HIGH);
    float toMoon = max(dot(d, normalize(MOON - CAM)), 0.0);
    vec3 fog = dye(mix(C_LOW, C_MID, 0.45)) * (0.026 + 0.04 * u_mid) + moonlight() * (0.04 * pow(toMoon, 6.0) + 0.10 * pow(toMoon, 40.0)) * (0.7 + 0.5 * u_level);
    col = mix(col, fog, mist);

    // The needle's light in the air, and the light that stands over the badge.
    vec3 w = TIP + vec3(0.0, 0.02, 0.0) - CAM;
    float b = dot(w, d), c = sqrt(max(dot(w, w) - b * b, 0.0) + 2e-5);
    float air = (atan((reach - b) / c) + atan(b / c)) / c;
    col += glow(2.0 * c) * burning() * air * mix(0.0014, 0.0009, HIGH);
    col += moonlight() * dawn(d, reach) * mix(0.0075, 0.003, HIGH) * (0.45 + 0.55 * u_level + 0.45 * u_kick * u_big) * (1.0 - 0.5 * u_build);
    col += crown(CAM, d, reach, pix);

    wf_depth = reach * ahead;
    wf_blur = defocus(wf_depth, FOCUS, open_wide() / FOCUS);
    wf_sweep = passes(P, onLand && !onArm && length(P.xz) > INNER ? vec3(-P.z, 0.0, P.x) * TAU * u_spin.y : vec3(0.0));
    return vec4(col, 0.0);
}
#endif
