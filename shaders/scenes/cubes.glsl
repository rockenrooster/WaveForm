/* meta
{"title": "Cubes", "family": "geometry", "roles": ["main", "drop"], "energy": 2, "mood": [0.78, 0.30], "demo_palette": "vapor",
 "affinity": ["city"],
 "cover": "world", "disc": [0.0, 0.58, 0.26], "rings": ["none"],
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.0, "rim": 0.0},
 "post": {"bloom": 1.0, "threshold": 0.8, "punch": 0.0}}
*/
// cubes -- equalizer city at night, and the sky over it is the album cover: no disc, no ring. The
// picture hangs in the sky as faint light, out of focus, and runs out sideways into its own
// colours. An endless grid of columns whose heights are the spectrum history: the rows at the
// bottom of the frame are "now", rows further away are older, so the music rolls away from you
// toward the horizon. The bass stands in the middle. The camera flies level, high over the roofs;
// on the drop it comes down and skims them. It never tilts: the horizon and the sky stay put. It does not jolt forward
// on the beat (the owner, 2026-12-11: "specifically the normal kick beat jolts, soft and main drops are totally
// fine"): no step on each kick, and no house zoom on a kick (post punch 0). A drop still lands with its zoom.
// u_seed: how the camera drifts sideways, how many columns one spectrum spans, how fat they are.

const float HZ = 0.12;       // the horizon's height on screen
const float ZN = 6.0;        // rows ahead of the camera where "now" sits
const float ZR = 58.0;       // rows the 4.27 s of history are spread over
const float FAR = 90.0;
const float FOG = 0.030;
float gA, gNX, gHW, gZ0;     // tallest column, columns per spectrum, half-width of a column, camera z

// height of the column standing in `cell`; lvl = its spectrum level, 0..1
float column(vec2 cell, out float lvl){
    lvl = 0.0;
    float a = abs(cell.x + 0.5);                                   // columns out from the centre line: 0.5, 1.5, ...
    float f = abs(mod(a / gNX + 1.0, 2.0) - 1.0);                  // mirror-repeat: the city never ends sideways
    // starts at ~45 Hz: the kick, not the empty sub-bass, stands in the middle
    // four taps = the last 0.13 s of history averaged: a tower rises over eight frames, not in
    // one. A city that redraws itself between two frames on every kick reads as a cut, not as motion.
    float fq = 0.06 + 0.80 * f, age = sat((cell.y + 0.5 - gZ0 - ZN) / ZR);
    lvl = 0.25 * (specAt(fq, age + 0.002) + specAt(fq, age + 0.011) + specAt(fq, age + 0.020) + specAt(fq, age + 0.029));
    // a standing skyline under the music: without it every kick raises the whole city from
    // flat ground in two frames, and from roof height that is the whole picture popping
    float base = (0.08 + 0.30 * hash21(cell + 23.0)) * u_energy;
    return 0.10 + gA * max(pow(lvl, 1.35) * (0.8 + 0.2 * hash21(cell + 9.0)), base);
}

// box-filtered line pattern (lines lw wide on the integers, footprint w): no shimmer far away
float gridLine(float x, float w, float lw){
    w = max(w, 1e-4);
    float a = x + 0.5 * lw - 0.5 * w, b = a + w;
    return ((floor(b) * lw + min(fract(b), lw)) - (floor(a) * lw + min(fract(a), lw))) / w;
}

const float GY = 0.58;       // the middle of the cover in the sky
const float GS = 1.10;       // its side: it fills the sky from the horizon to the top of the frame

// The cover as light in the sky. In the middle the picture itself, soft; around it the same
// picture pulled out to the frame's sides and blurred down to its colours. Nothing has an edge,
// so it never reads as a card: the whole sky is the cover's. The picture's border wanders like
// the edge of a cloud (a cover with a flat bright background must not draw a circle up there),
// and such a pale cover is kept softer and fainter.
vec3 coverSky(vec2 p){
    vec2 q = vec2(p.x, p.y - GY) / GS;
    float pale = smoothstep(0.14, 0.34, art_mean());
    vec3 wash = art_soft(vec2(0.5 + p.x / 3.56, 0.5 + q.y), 6.3);
    float m = smoothstep(0.66, 0.16, length(q) + 0.20 * (fbm(q * 2.3 + 9.0 * u_seed) - 0.5));
    return art_cap(mix(wash * (0.26 - 0.10 * pale), art_soft(q + 0.5, 1.5 + 1.6 * pale), m) * art_gain(0.075), 0.30 - 0.10 * pale);
}

vec3 sky(vec3 rd, vec2 p){
    float y = max(rd.y, 0.0);
    vec3 c = C_BG * 0.40 + C_LOW * 0.07 * exp(-6.0 * y) + C_MID * 0.04 * exp(-20.0 * y);
    // it breathes with the loudness and lifts on the drop; it goes down into the horizon haze
    vec3 g = coverSky(p) * (0.80 + 0.35 * u_level + 0.25 * u_drop + 0.6 * u_impact) * smoothstep(-0.03, 0.16, p.y - HZ);
    return c + g + vec3(stars(rd.xz / (1.0 + y) * 4.0, 9.0)) * smoothstep(0.03, 0.3, rd.y) * (1.0 - sat(4.0 * luma(g)));
}

vec4 scene(vec2 p, vec2 uv){
    float sd = floor(u_seed * 1000.0), px = 2.0 / u_res.y;
    gNX = 28.0 + floor(20.0 * hash11(sd + 2.0));
    gHW = mix(0.36, 0.43, hash11(sd + 3.0));
    gA = (2.4 + 0.8 * u_energy + 2.0 * u_drop) * (1.0 - 0.55 * u_build);   // the build flattens the city, the drop raises it
    gZ0 = 4.0 * u_flow;                                            // a steady flight: no step forward on a kick

    // level flight toward the sun, high over the roofs -> the drop: down to skim them, wide lens.
    // The lens is shifted, not tilted: verticals stay vertical and the horizon stays at HZ.
    // hmax keeps the camera above the tallest column.
    float hmax = 0.10 + gA;
    float dv = u_drop, focal = mix(1.5, 0.95, dv);
    float sway = 3.0 * sin(0.05 * u_flow + TAU * hash11(sd + 1.0));       // drifting sideways: the city slides, the sun does not
    vec3 ro = vec3(sway, mix(7.5, hmax + 1.7, dv) + 0.8 * u_build, gZ0);  // clear of the roofs: a tower may not jump into the lens
    vec3 rd = normalize(vec3(p.x, p.y - HZ, focal));

    float sunx = exp(-p.x * p.x / 0.5);                            // how close to the sun's bearing this pixel looks
    vec3 hzc = C_BG * 0.40 + C_LOW * 0.07 + C_MID * (0.04 + 0.10 * sunx) + C_HI * 0.05 * sunx;   // sky at the horizon = fog colour
    vec3 col = sky(rd, p);

    // walk the grid cell by cell (2D DDA): exact, a tall neighbour is never skipped
    vec3 sg = vec3(rd.x < 0.0 ? -1.0 : 1.0, rd.y < 0.0 ? -1.0 : 1.0, rd.z < 0.0 ? -1.0 : 1.0);
    vec3 inv = sg / max(abs(rd), vec3(1e-5));
    float t = 0.0;
    bool go = true;
    if (ro.y > hmax){                                              // above the roofs: skip the empty air
        if (rd.y >= 0.0) go = false; else t = (ro.y - hmax) * -inv.y;
    }
    if (go){
        vec2 pos = ro.xz + rd.xz * t, cell = floor(pos);
        vec2 tNext = t + (cell + max(sg.xz, 0.0) - pos) * inv.xz, tDel = abs(inv.xz);
        float tg = rd.y < 0.0 ? ro.y * -inv.y : 1e9;              // where the ray meets the ground
        int what = 0;                                              // 1 = column, 2 = ground
        vec3 n = vec3(0.0, 1.0, 0.0);
        float H = 0.0, lvl = 0.0;
        for (int i = 0; i < 120; i++){
            H = column(cell, lvl);
            if (H > 0.0){                                          // slab test against this cell's column
                vec3 hs = vec3(gHW, 0.5 * H, gHW);
                vec3 oc = (ro - vec3(cell.x + 0.5, 0.5 * H, cell.y + 0.5)) * inv, kk = abs(inv) * hs;
                vec3 t1 = -oc - kk, t2 = -oc + kk;
                float tn = max(max(t1.x, t1.y), t1.z), tf = min(min(t2.x, t2.y), t2.z);
                if (tn < tf && tf > 0.0){
                    t = max(tn, 0.0); what = 1;
                    n = t1.x > t1.y && t1.x > t1.z ? vec3(-sg.x, 0.0, 0.0)
                      : (t1.y > t1.z ? vec3(0.0, -sg.y, 0.0) : vec3(0.0, 0.0, -sg.z));
                    break;
                }
            }
            float tOut = min(tNext.x, tNext.y);
            if (tg <= tOut){ t = tg; what = 2; break; }
            if (tNext.x < tNext.y){ cell.x += sg.x; tNext.x += tDel.x; } else { cell.y += sg.z; tNext.y += tDel.y; }
            if (tOut > FAR || (rd.y > 0.0 && ro.y + rd.y * tOut > hmax)) break;
        }

        if (what > 0){
            vec3 q = ro + rd * t, sc;
            float wave_ = pow(specAt(0.09, sat((q.z - gZ0 - ZN) / ZR)), 1.6);   // bass history here: the travelling light
            float quiet = 1.0 - 0.6 * u_build;
            if (what == 1){
                vec3 tc = pal(0.28 + 0.55 * sat(H / (0.6 * hmax + 0.5)));       // taller = further up the palette
                tc = mix(tc, C_HOT, 0.6 * smoothstep(0.7, 1.0, lvl));           // only real peaks reach the hot accent
                // a lit floor under the peaks: the whole city going from dark to bright on every kick is a strobe
                float I = (0.24 + 1.35 * pow(lvl, 2.0) + 3.0 * u_impact * exp(-0.04 * t)) * quiet;
                I *= mix(1.0, smoothstep(0.5, 3.0, t), u_drop);     // roof height: what rushes past right under the lens goes dark, or it strobes
                vec2 l = (q.xz - cell - 0.5) / gHW;                // -1..1 across the column
                if (n.y > 0.5){
                    // roof: dim tile with a bright rim. Outlines read as neon, filled squares as fog.
                    sc = tc * I * (0.15 + 1.2 * smoothstep(0.24, 0.08, 1.0 - max(abs(l.x), abs(l.y))));
                    float gl = (q.x - ro.x) / (0.8 + 0.05 * t);    // a path of sunlight over the roofs, straight to the sun
                    sc += mix(C_HI, C_HOT, 0.3) * exp(-gl * gl) * (0.10 + 0.25 * lvl) * quiet * smoothstep(3.0, 12.0, t);
                } else {
                    float u = abs(n.x) > 0.5 ? l.y : l.x, dy = H - q.y;
                    float hot = 1.0 + 1.2 * u_drop;                              // from roof height the walls are the show
                    sc = C_BG * 0.22 + tc * I * 0.22 * hot * exp(-2.5 * dy);     // roof light bleeding down the wall
                    sc += tc * (0.10 + 0.5 * I) * hot * max(smoothstep(0.08, 0.02, 1.0 - abs(u)), smoothstep(0.05, 0.015, dy));   // lit edges
                    // windows, only up close (far away they would just shimmer)
                    vec2 wv = vec2((0.5 * u + 0.5) * 4.0, q.y * 3.0), wf = fract(wv);
                    float wh = hash21(floor(wv) + cell * 7.0 + (abs(n.x) > 0.5 ? 31.0 : 0.0));
                    float win = step(0.86 - 0.3 * u_high, wh) * step(0.25, wf.x) * step(wf.x, 0.75) * step(0.3, wf.y) * step(wf.y, 0.7);
                    sc += mix(C_HI, C_HOT, wh) * win * 0.5 * (0.4 + u_level) * smoothstep(34.0, 14.0, t) * step(0.25, dy);
                    sc += (C_LOW * 0.5 + C_MID * 0.2) * pow(1.0 - abs(dot(n, rd)), 4.0) * 0.25;  // glossy: picks up the horizon
                }
            } else {
                float wp = t * px / focal;
                sc = C_BG * 0.12 + (C_LOW * 0.3 + C_MID * 0.15) * pow(1.0 - sat(-rd.y), 6.0) * 0.3;
                // streets glow faintly between the blocks
                float st = max(gridLine(q.x, wp, 0.10), gridLine(q.z, wp / max(-rd.y, 0.03), 0.10));
                sc += C_LOW * st * (0.10 + 0.9 * wave_) * quiet;
            }
            col = mix(hzc, sc, exp(-FOG * t));
        }
    }
    // the song's clock: a far aircraft crosses over the city once, left to right, low over the horizon
    vec2 ad = p - vec2(mix(-1.70, 1.70, progress()), HZ + 0.055);
    float ar = length(ad), ph = fract(0.8 * u_time);
    float strobe = smoothstep(0.0, 0.02, ph) * smoothstep(0.09, 0.04, ph);                               // a short flash every second and a bit
    col += C_HOT * (exp(-ar * ar / 9.0e-6) * (0.50 + 1.5 * strobe) + glow(ar, 0.010) * (0.025 + 0.18 * strobe))
         + C_MID * exp(-dot(ad + vec2(0.0075, 0.0), ad + vec2(0.0075, 0.0)) / 5.0e-6) * 0.75;            // and a steady wing light behind it
    float hy = (p.y - HZ) / 0.045;                                 // haze on the horizon, brightest under the sun
    col += (C_HI * 0.10 + C_MID * 0.08) * exp(-hy * hy) * sunx * (0.6 + 0.6 * u_level);
    return vec4(col, 0.0);                                         // no disc in this world: the cover is the sky
}
