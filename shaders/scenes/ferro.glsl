/* meta
{"title": "Ferrofluid", "family": "spectrum", "roles": ["test"], "energy": 3, "mood": [0.65, 0.40], "demo_palette": "royal",
 "disc": [0.0, 0.0, 0.21], "rings": ["none"], "hit_soft": 0.3,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.35, "rim": 0.0},
 "post": {"bloom": 0.60, "threshold": 0.95, "vignette": 0.70}}
*/
// ferro -- the owner's mockup 4 (2026-12-10): ferrofluid on a speaker. The cover is the speaker's cone, in two rolls
// of chrome. Round it dark liquid metal stands up in spikes, as ferrofluid does over a magnet: sixteen long
// needles with wide flaring roots, three rows of shorter ones between and over their roots, and a row of round
// teeth at their feet where the liquid has run together into one lip; each spike as long as its band of the
// spectrum (bass at the top, mirrored down both sides). The metal is a mirror in a dark studio: dark where it
// faces you, a white line down one flank of every spike from a ring of softbox overhead (brightest up and to the
// left), steel grey from the walls, the cover's colours from two lamps low at the sides. Round the crown a thin
// glowing ring with a dotted line inside it, and droplets of the metal drifting round it. The song's clock: one
// droplet, brighter, going once round the ring.
//
// How it is drawn, for whoever changes it: each spike is half a round cone lying in the picture, so its normal is
// known exactly; the layers are laid back to front (the last one drawn is seen), and the mirror is studio(reflect).
// A first version blended all the bodies into one height field: every join then bent the mirror, and it read as
// crumpled foil. Round bodies with clean edges, and one blended lip at their roots, read as liquid.

#define PX (2.0 / u_res.y)
float sqr(float x){ return x * x; }   // pow(x, 2.0) is undefined for x < 0 on some GPUs

const float NC = 25.0;
float ctl(float j){
    j = abs(j);
    j = j > NC - 1.0 ? 2.0 * (NC - 1.0) - j : j;
    return specSoft(0.08 + 0.66 * j / (NC - 1.0), 0.0, 1.4);
}
float lvl(float f){
    float u = f * (NC - 1.0), i = floor(u), t = u - i, t2 = t * t, t3 = t2 * t;
    float s = ((1.0 - 3.0 * t + 3.0 * t2 - t3) * ctl(i - 1.0) + (3.0 * t3 - 6.0 * t2 + 4.0) * ctl(i)
             + (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) * ctl(i + 1.0) + t3 * ctl(i + 2.0)) / 6.0;
    return pow(sat((s - 0.18) / 0.82), 1.3);
}

vec3 hueRot(vec3 c, float a){
    const vec3 k = vec3(0.57735);
    float ca = cos(a), sa = sin(a);
    return c * ca + cross(k, c) * sa + k * dot(k, c) * (1.0 - ca);
}
vec3 even(vec3 c){ return c * (0.5 / max(mix(luma(c), 0.45 * max(c.r, max(c.g, c.b)), 0.6), 0.04)); }
// The two coloured lights of the studio: the cover's colour turned a little either way round the hue circle (the
// mockup's violet and cyan when the cover is blue); a warm colour turns toward rose, never toward green.
vec3 lamp(float s){
    vec3 c = even(mix(C_MID, C_HI, 0.25));
    float warm = sat(1.5 * (c.r - c.b) / max(c.r + c.g + c.b, 1e-3));
    return even(max(hueRot(c, s * (1.0 - 0.6 * warm) - 0.35 * warm), 0.0));
}

float wrapa(float a){ return atan(sin(a), cos(a)); }

// The studio the metal mirrors, for a reflected direction v (z toward the viewer): a dark room; overhead a ring of
// softbox, brightest up and to the left, so every spike carries a white line down one flank and a faint one down the
// other; a thin strip light; the two coloured lamps low at the sides, broad and soft; a dim floor.
vec3 studio(vec3 v, vec3 la, vec3 lb){
    float e = v.z, az = abs(v.x) + abs(v.y) > 1e-6 ? atan(v.x, v.y) : 0.0;   // straight back at you: atan(0, 0) is undefined                                   // e: 1 straight back at you, 0 sideways, -1 behind. az: from where, 0 = the top
    // the room is dark, so the metal is: black chrome with white lines and the lamps' colours (pale walls made it grey)
    vec3 c = vec3(0.006, 0.007, 0.011) + vec3(0.034, 0.037, 0.050) * exp(-sqr((e - 0.50) / 0.30));                   // the room's walls: dark steel
    float up = pow(sat(0.5 + 0.5 * cos(az + 0.85)), 3.0);
    c += mix(vec3(0.028, 0.031, 0.040), mix(la, lb, 0.5 + 0.5 * sin(az - 0.3)) * 0.07, 0.5) * smoothstep(0.82, 0.97, e) * (0.5 + 1.5 * up);   // the ceiling, dimly
    c += vec3(1.0, 0.98, 0.96) * exp(-sqr((e - 0.70) / 0.075)) * (0.012 + 0.45 * up);   // the softbox: broad and soft
    c += vec3(1.0, 0.98, 0.96) * exp(-sqr((e - 0.72) / 0.017)) * (0.04 + 3.0 * up);                                   // its hot middle
    c += vec3(0.92, 0.96, 1.0) * 0.9 * smoothstep(1.4, 0.5, abs(wrapa(az - 2.3))) * exp(-sqr((e - 0.40) / 0.024));     // a thin strip light opposite
    float low = exp(-sqr((e - 0.02) / 0.22));
    c += la * 0.80 * low * sqr(sat(0.5 - 0.5 * sin(az - 0.3)));
    c += lb * 0.72 * low * sqr(sat(0.5 + 0.5 * sin(az - 0.3)));
    c += mix(la, lb, 0.5) * 0.05 * smoothstep(-0.3, -0.9, e);                                                               // the floor
    return c;
}

// One layer of spikes laid over what is there: N of them round the disc, rooted at r0, w0 wide at the root. Lb: their
// length at rest, Lg: how much their band adds, pw: their taper (above 1 hollow flanks and a needle's point, below 1
// a round tooth). cut: every 4th and 2nd stands taller (the long layer only). The highest of the layer's own is seen.
void spikes(vec2 d, float th, float N, float r0, float Lb, float Lg, float w0, float pw, float off, float cut, float lift,
            inout float cov, inout vec3 nrm){
    float st = TAU / N, kc = floor((th - off) / st + 0.5), best = 0.0;
    for (int j = -1; j <= 1; j++){
        float kk = kc + float(j);
        vec3 hs = hash33(vec3(kk, N, floor(u_seed * 40.0)));
        float a = (kk + 0.34 * (hs.x - 0.5) * (1.0 - cut)) * st + off;
        float f = abs(wrapa(a)) / PI;
        float km = mod(kk, 4.0);
        float shape = mix(1.0, km < 0.5 ? 1.0 : (abs(km - 2.0) < 0.5 ? 0.86 : 0.66), cut);
        float L = (Lb * shape * (0.82 + 0.36 * hs.y) + Lg * (0.55 + 0.45 * shape) * lvl(f)) * lift;
        vec2 ex = vec2(cos(a), -sin(a)), ey = vec2(sin(a), cos(a));        // across the spike and out along it, in the picture
        float x = dot(d, ex), y = dot(d, ey) - r0;
        float t = y / max(L, 1e-3);
        if (t <= -0.5 || t >= 1.0) continue;
        float tt = max(t, 0.0);
        x -= (hs.z - 0.5) * 0.14 * tt * tt * L;                             // a liquid spike leans a little
        float w = w0 * pow(1.0 - tt, pw) + 0.0016 * (1.0 - tt);
        float hh = w * w - x * x;
        if (hh <= 0.0) continue;
        float sq = sqrt(hh);
        if (sq <= best) continue;
        best = sq;
        float wp = -(w0 * pw * pow(1.0 - tt, pw - 1.0) + 0.0016) / max(L, 1e-3) * step(0.0, t);
        vec3 nl = normalize(vec3(x, -w * wp, sq + 0.003));
        nrm = vec3(nl.x * ex + nl.y * ey, nl.z);
        cov = max(cov, sat((w - abs(x)) / (1.2 * PX)) * sat(w / (0.9 * PX)));     // a needle's point fades out, it does not break into dots
    }
}

// A roll of metal round the centre, laid over what is there: a ring of radius rc, half as wide as hw, rounded.
void roll(vec2 d, float r, float rc, float hw, float flat_, inout float cov, inout vec3 nrm){
    float q = (r - rc) / hw;
    if (abs(q) >= 1.0) return;
    nrm = normalize(vec3(d / max(r, 1e-4) * q, sqrt(1.0 - q * q) * flat_ + 0.02));
    cov = 1.0;
}

vec4 scene(vec2 p, vec2 uv){
    vec2 d = p - u_disc.xy;
    float r = length(d), R = u_disc.z;
    float th = atan(d.x, d.y);                                            // 0 at the top, clockwise
    float open = sat(0.20 + 0.80 * u_energy + 0.30 * u_drop);
    float lift = (0.60 + 0.40 * open) * (1.0 - 0.25 * u_build) * (1.0 + 0.08 * u_drop) * (1.0 + 0.05 * u_kick * u_big);
    vec3 la = lamp(0.85), lb = lamp(-0.60);

    // ---- the stage: a dark room, a breath of the lamps behind the metal
    vec3 col = C_BG * 0.22 + vec3(0.005, 0.007, 0.012);
    col += cover_stage(p, 0.013, 1.7, R * 1.1, 0.95);                  // the cover behind it all, soft and dim, as the Defaults show it
    col += mix(la, lb, 0.5 + 0.5 * sin(th)) * exp(-r * r / 0.55) * (0.012 + 0.010 * u_energy + 0.016 * u_drop);

    // ---- the ring and its dotted line, behind the metal: brighter where the lamps are
    float rg = 0.745;
    {
        vec3 ringc = mix(la, lb, smoothstep(-0.7, 0.7, sin(th - 0.3)));
        float arcs = 0.22 + 0.78 * sqr(0.5 + 0.5 * sin(3.0 * th + 0.7 + 0.05 * u_flow));
        col += ringc * (smoothstep(0.0030, 0.0, abs(r - rg)) * 1.6 * arcs + exp(-abs(r - rg) / 0.014) * 0.20 * arcs * arcs) * (0.70 + 0.35 * u_mid + 0.40 * u_drop);
        float nd = 150.0, cd = floor(th / TAU * nd + 0.5);
        vec2 dv = vec2(r * sin(th - cd * TAU / nd), r * cos(th - cd * TAU / nd) - (rg - 0.024));
        col += mix(ringc, vec3(1.0), 0.5) * smoothstep(0.0024, 0.0010, length(dv)) * 0.55;
    }

    // ---- the metal, laid back to front: the long needles, shorter ones over their roots, a row of round teeth at their
    // feet, and the speaker's two rolls of chrome over the teeth's own roots
    float cov = 0.0;
    vec3 n = vec3(0.0, 0.0, 1.0);
    if (r > R && r < 0.98) {
        spikes(d, th, 16.0, R + 0.105, 0.475, 0.140, 0.104, 2.50, 0.0, 1.0, lift, cov, n);             // sixteen long needles
        spikes(d, th, 24.0, R + 0.105, 0.300, 0.105, 0.090, 2.40, TAU / 97.0, 0.0, lift, cov, n);     // more, a little shorter, leaning as they like
        spikes(d, th, 32.0, R + 0.105, 0.230, 0.095, 0.078, 2.10, TAU / 64.0, 0.0, lift, cov, n);     // shorter ones between
        spikes(d, th, 40.0, R + 0.105, 0.165, 0.090, 0.060, 1.60, TAU / 173.0, 0.0, lift, cov, n);    // and shorter
        spikes(d, th, 24.0, R + 0.100, 0.096, 0.055, 0.050, 0.72, TAU / 48.0, 0.0, lift, cov, n);     // the teeth in front
        // the liquid's lip: where the spikes root they have run together into one roll, still ridged by them
        float lipq = (r - (R + 0.150)) / 0.070;
        if (cov > 0.0 && abs(lipq) < 1.0) {
            vec3 nlip = normalize(vec3(d / max(r, 1e-4) * lipq, sqrt(1.0 - lipq * lipq) + 0.05));
            n = normalize(mix(n, nlip, 0.60 * (1.0 - lipq * lipq)));
        }
        if (r < R + 0.118) { cov = 1.0; n = vec3(0.0, 0.0, 1.0); }                                     // the plate the rolls sit on
        roll(d, r, R + 0.074, 0.040, 1.50, cov, n);
        roll(d, r, R + 0.019, 0.018, 1.00, cov, n);
    }
    if (cov > 0.0) {
        vec3 v = reflect(vec3(0.0, 0.0, -1.0), n);
        float graze = 1.0 - max(n.z, 0.0);
        vec3 metal = studio(v, la, lb) * (0.75 + 0.25 * graze * graze) * vec3(0.92, 0.95, 1.0);
        metal *= 1.0 + 0.25 * u_kick * u_big + 0.35 * u_drop;
        col = mix(col, metal, cov);
    }

    // ---- droplets of the metal drifting round the ring: beads, and some drawn out into two
    for (int i = 0; i < 18; i++){
        float fi = float(i);
        vec3 h = hash33(vec3(fi, 3.0, floor(u_seed * 91.0)));
        float ang = TAU * (fi + 0.7 * h.x) / 18.0 + (0.012 + 0.018 * h.y) * u_flow * (h.z < 0.5 ? 1.0 : -1.0);
        float rr = 0.80 + 0.075 * h.y;
        vec2 tg = vec2(cos(ang), -sin(ang)), nr = vec2(sin(ang), cos(ang));
        vec2 v = d - rr * nr;
        float rad = 0.0062 + 0.0125 * h.z * h.z;
        float two = step(0.62, h.z);                                                // the big ones are two beads joined
        vec2 q = vec2(dot(v, tg), dot(v, nr));
        float sep = two * rad * 1.25;
        float d1 = length(q - vec2(sep, 0.0)) - rad, d2 = length(q + vec2(sep, 0.0)) - rad * 0.72;
        float sd = two > 0.5 ? smin(d1, d2, rad * 1.1) : d1;
        if (sd < 0.0) {
            vec2 cq = (two > 0.5 && d2 < d1) ? q + vec2(sep, 0.0) : q - vec2(sep, 0.0);
            float rr2 = (two > 0.5 && d2 < d1) ? rad * 0.72 : rad;
            vec2 nq = cq / rr2;
            float nz = sqrt(max(1.0 - dot(nq, nq), 0.0));
            vec3 nn = normalize(vec3(nq.x * tg + nq.y * nr, nz + 0.05));
            vec3 m = studio(reflect(vec3(0.0, 0.0, -1.0), nn), la, lb) * vec3(0.92, 0.95, 1.0);
            col = mix(col, m, smoothstep(0.0, -1.5 * PX, sd));
        }
    }

    // ---- the song's clock: one brighter droplet on the ring
    float pa = progress() * TAU;
    pa = pa > PI ? pa - TAU : pa;
    vec2 cv = d - rg * vec2(sin(pa), cos(pa));
    col += mix(mix(la, lb, 0.5), vec3(1.0), 0.6) * (exp(-dot(cv, cv) / 0.00003) * 2.2 + exp(-length(cv) / 0.014) * 0.25);

    // ---- the cone: the cover, under the same softbox (a faint glint, the cover shows through)
    float vis = 1.0;
    if (r < R) {
        vec2 q = d / R;
        float glint = exp(-dot(q - vec2(-0.42, 0.46), q - vec2(-0.42, 0.46)) / 0.05) + 0.5 * smoothstep(0.80, 1.0, length(q)) * sat(-q.x * 0.7 + q.y * 0.7);
        col = vec3(1.0) * 1.2;
        vis = 1.0 - min(0.10 * glint, 0.10);
    }
    col += mix(la, vec3(1.0), 0.5) * smoothstep(0.0030, 0.0, abs(r - R - 0.001)) * (0.35 + 0.4 * u_kick * u_big);
    return vec4(col, vis);
}
