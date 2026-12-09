/* meta
{"title": "Mandala", "family": "abstract", "roles": ["main", "drop"], "energy": 2, "mood": [0.52, 0.65], "demo_palette": "gold",
 "affinity": ["bloom"],
 "disc": [0.0, 0.0, 0.22], "rings": ["none"],
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.5, "shock": 0.0, "rim": 0.6},
 "post": {"bloom": 0.85, "threshold": 0.8}}
*/
// mandala -- a flower that is the equalizer, the album cover at its heart. Real petals, filled and
// overlapping, in three whorls: many small ones close to the heart (the highs), a middle set (the
// mids), a few broad ones outside (the bass). Every petal listens to one band and stretches out
// and lights up when it sounds, so the flower's outline is the spectrum, drawn in petals.
//
// It grows with the song. Quiet music leaves a small daisy: only the inner whorl, half open. As
// the energy rises the middle whorl slides out from under it and turns into place, then the big
// outer one; the drop is full bloom.
//
// What a hit does here is done by the flower, not by a ring and rays of light laid over it (the owner:
// "kick ring should be more flower focused effects instead of light streaks and the ring"):
//   a kick   the petals flutter: they stretch a little and their edges catch the light, the small inner ones most.
//   a drop   the flower pops open a tenth past full bloom and settles; light runs up every petal from its claw to
//            its tip, along the midrib, the veins and the edge; and the flower throws off a corolla of light:
//            a whorl of petal outlines that opens from the heart and grows out past the frame, a second one
//            behind it turned half a petal. That corolla is this world's drop ring (the ring layer draws none).
// The song's clock is a firefly that circles the flower once, clockwise from the top, glowing and dimming.
// u_seed picks the species: how many petals, how slender, which way they curl.

#define PX (2.0 / u_res.y)

// A band's level: fast (up at once, down over a quarter second) for small petals, and slower
// (the last sixth of a second averaged) for big ones, which should swell and not twitch.
float level(float f, float slow){
    float a = specAt(f, 0.0), b = specAt(f, 0.014), c = specAt(f, 0.030), d = specAt(f, 0.050);
    return mix(max(max(a, 0.78 * b), max(0.56 * c, 0.34 * d)), 0.30 * a + 0.28 * b + 0.24 * c + 0.18 * d, slow);
}

// One petal in its own frame: q.x along its axis from the base, q.y across. len: its length, w: its
// half width where it is widest (about 60 % out): a narrow claw, a full blade, a pointed tip.
// Returns the distance to its edge (negative inside). t: how far out, 0..1. v: how far across, -1..1.
float petal(vec2 q, float len, float w, out float t, out float v){
    t = q.x / len; v = 0.0;
    if (t <= 0.0) return length(q);
    if (t >= 1.0) return length(q - vec2(len, 0.0));
    float u = pow(t, 1.45), h = w * sin(PI * u), hp = w * cos(PI * u) * PI * 1.45 * pow(t, 0.45) / len;
    v = q.y / max(h, 1e-4);
    float d = (abs(q.y) - h) / sqrt(1.0 + hp * hp);
    // outside and near the tip the nearest point is the tip itself: without this the distance
    // jumps where t passes 1, and every shadow and glow shows a straight line across the tip
    return d > 0.0 ? mix(d, length(q - vec2(len, 0.0)), smoothstep(0.80, 1.0, t)) : d;
}

// One whorl of n petals around the heart, painted over col. Each petal overlaps the next one
// round, like the blades of an iris, and throws a soft shadow on whatever lies under it.
//   rot : the whorl's turn             rb  : where the petals start (under the heart's edge)
//   L, w: petal length and half width  curl: how far the tips bend sideways
//   f0, f1: the slice of the spectrum, f0 at the top of the flower, f1 at the bottom, same both sides
//   slow: 0 quick petals .. 1 swelling ones           open: 0 closed .. 1 open
//   cA, cB: colour at the base and at the tip          flut: how much this whorl flutters on a kick, 0..1
void whorl(inout vec3 col, vec2 P, float n, float rot, float rb, float L, float w, float curl,
           float f0, float f1, float slow, float open, vec3 cA, vec3 cB, float flut){
    float kk = u_kick * u_big * flut, R0 = u_disc.z;
    if (open <= 0.002) return;
    if (length(P) > rb + 1.45 * L * open + 0.08) return;
    float s = TAU / n, k0 = floor((atan(P.x, P.y) - rot) / s);
    for (int j = -1; j <= 1; j++){
        float phi = (k0 + float(j) + 0.5) * s + rot;
        float a = level(mix(f0, f1, abs(mod(phi + PI, TAU) - PI) / PI), slow);
        float len = min(L * open * (0.52 + 0.90 * a) * (1.0 + 0.045 * kk + 0.10 * u_impact), 0.955 - rb);   // never past the frame's edge
        float wid = w * (0.40 + 0.60 * open) * (0.92 + 0.22 * a);
        vec2 ax = vec2(sin(phi), cos(phi));
        vec2 q = vec2(dot(P, ax) - rb, P.x * ax.y - P.y * ax.x);
        q.y += curl * q.x * q.x / max(len, 1e-3);
        float t, v, d = petal(q, len, wid, t, v);
        col *= 1.0 - 0.55 * open * exp(-max(d, 0.0) / 0.030) * smoothstep(0.0, 0.10, t);     // its shadow
        if (d < PX){
            // lit from behind, like a petal held to the light: a deep body, light gathering toward
            // the edge, a hot base where the heart shines through, colour deepening to the tip
            float edge = smoothstep(-0.085, 0.0, d);
            float run = hit_rings((rb - R0 + max(q.x, 0.0)) / 0.80);                          // the drop's light, running up this petal: straight across it, not a circle through the flower
            float lit = 1.0 + 0.45 * run + 0.22 * kk;
            vec3 c = mix(cA, cB, smoothstep(0.0, 0.80, t));
            c *= (0.42 + 0.50 * edge * edge + 0.70 * pow(1.0 - t, 2.2))
               * (0.78 + 0.22 * v)                                                           // cupped: one side catches more
               * (1.0 + 0.10 * cos(11.0 * v) * smoothstep(0.12, 0.55, t))                    // faint veins
               * (0.62 + 1.25 * a) * lit;
            c += C_HOT * 0.55 * pow(1.0 - t, 5.0) * (0.5 + a);                               // the heart shines through the claw
            c += cA * 0.30 * exp(-v * v / 0.004) * (1.0 - t) * (0.4 + a);                    // the midrib
            c += mix(cA, C_HOT, 0.6) * smoothstep(-0.008, -0.001, d) * (0.20 + 1.35 * a) * (lit + 0.9 * kk);   // the edge catches the light, and flickers on a kick
            c += mix(cA, C_HOT, 0.75) * run * (0.85 * exp(-v * v / 0.012) + 0.55 * edge * edge * edge       // and the drop's light is in the petal's own lines:
                                              + 0.30 * (0.5 + 0.5 * cos(11.0 * v)) * smoothstep(0.12, 0.55, t));   // midrib, rim and veins
            col = mix(col, c, smoothstep(PX, -PX, d) * 0.96);
        }
        col += cA * glow(max(d, 0.0), 0.016) * 0.14 * a * a * open;                         // a loud petal shines past its edge
    }
}

// Fine filaments standing on the circle r0, one per band (bass on top, mirrored): the flower's
// stamens. n: filaments per half turn. Returns line coverage in x and the glow of the tips in y.
vec2 stamens(vec2 P, float r0, float n, float maxLen){
    float r = length(P), f = abs(atan(P.x, P.y)) / PI, cell = f * n, fi = (floor(cell) + 0.5) / n;
    float amp = pow(spec(0.30 + fi * 0.55), 1.2), len = 0.012 + maxLen * amp;
    float dx = abs(fract(cell) - 0.5) * PI * r / n;
    float ln = smoothstep(0.0013 + PX, 0.0, dx) * smoothstep(PX, -PX, max(r0 - r, r - r0 - len));
    return vec2(ln * (0.5 + amp), glow(length(vec2(dx, r - r0 - len)), 0.0034) * smoothstep(0.03, 0.10, amp));
}

// The drop's ring as a flower has it: a corolla of light. For every hit that carries a ring (one per drop), a
// whorl of n petal outlines opens from the heart and travels out past the flower, each petal growing as it
// goes, and a second whorl follows a moment later, turned half a petal. Light only: thin rims, a breath of fill.
vec3 corolla(vec2 P, float n, float rot, float R){
    vec3 acc = vec3(0.0);
    float s = TAU / n, r = length(P);
    for (int i = 0; i < HITS; i++){
        vec4 h = u_hits[i];
        float a0 = h.x / mix(1.05, 2.1, h.z);                                 // a crisp hit's corolla is gone in a second, a soft one's takes two
        if (h.y <= 0.0 || a0 >= 1.15) continue;
        for (int L = 0; L < 2; L++){
            float a = a0 - 0.13 * float(L);
            if (a <= 0.0 || a >= 1.0) continue;
            float e = 1.0 - (1.0 - a) * (1.0 - a);                            // fast out of the heart, slowing
            float rb = 0.85 * R + 0.95 * e, len = 0.16 + 0.62 * e;
            if (r < rb - 0.05 || r > rb + len + 0.06) continue;
            float wid = 1.08 * (rb + 0.6 * len) * sin(0.5 * s);               // as wide as their place in the whorl: rims touching
            float ro = rot + (float(L) + 0.35 * e) * 0.5 * s, k0 = floor((atan(P.x, P.y) - ro) / s), best = 1e3, tt = 0.0;
            for (int j = -1; j <= 1; j++){
                float phi = (k0 + float(j) + 0.5) * s + ro, t, v;
                vec2 ax = vec2(sin(phi), cos(phi));
                float d = petal(vec2(dot(P, ax) - rb, P.x * ax.y - P.y * ax.x), len, wid, t, v);
                if (abs(d) < abs(best)){ best = d; tt = t; }
            }
            float fade = h.y * pow(1.0 - a, 1.4) * smoothstep(0.0, 0.07, a) * mix(1.0, 0.7, h.z) * (L == 0 ? 1.0 : 0.6);
            float wr = (0.0035 + 0.010 * a) * mix(1.0, 2.2, h.z);              // the rim softens as it goes, and is soft from the start in a calm song
            acc += (mix(C_HI, C_HOT, 0.55) * exp(-best * best / (wr * wr)) * 1.25
                  + mix(C_MID, C_HI, 0.5) * smoothstep(0.0, -0.10, best) * 0.10 * smoothstep(0.0, 0.5, tt)) * fade;
        }
    }
    return acc;
}

vec4 scene(vec2 p, vec2 uv){
    float sd = u_seed * 977.0;
    float sp = floor(4.0 * hash11(sd + 11.0));                            // species
    vec3 cnt = sp < 0.5 ? vec3(21.0, 13.0, 8.0) : (sp < 1.5 ? vec3(18.0, 12.0, 6.0) : (sp < 2.5 ? vec3(24.0, 16.0, 8.0) : vec3(15.0, 10.0, 5.0)));
    float slim = mix(0.85, 1.12, hash11(sd + 29.0));                      // slender or full petals
    float curl = (hash11(sd + 41.0) < 0.5 ? -1.0 : 1.0) * mix(0.06, 0.20, hash11(sd + 53.0));
    float turn = 0.02 * u_flow;
    vec2 P = p - u_disc.xy;
    float r = length(P), R = u_disc.z, rb = 0.90 * R;

    // bloom: how far the flower has opened. Energy opens it, the build before a drop draws it
    // in a little, the drop throws it wide open.
    float B = sat(0.10 + 0.72 * smoothstep(0.12, 0.80, u_energy) * (1.0 - 0.25 * u_build) + 0.40 * u_drop);
    float oI = mix(0.72, 1.0, smoothstep(0.10, 0.45, B)), oM = smoothstep(0.16, 0.58, B), oO = smoothstep(0.42, 0.88, B);


    // behind the flower: haze, sparse stars, a huge soft ghost of the bloom turning the other way
    vec3 col = C_BG * 0.3 + pal(0.4) * 0.07 * exp(-1.2 * r * r) * (0.4 + B + 0.5 * u_drop);
    col += vec3(stars(p + 2.0, 8.0)) * 0.4;
    {
        float n = cnt.z, s = TAU / n, th = atan(P.x, P.y) + 0.5 * turn, k = floor(th / s), phi = (k + 0.5) * s - 0.5 * turn, t, v;
        vec2 ax = vec2(sin(phi), cos(phi));
        float d = petal(vec2(dot(P, ax) - 0.25, P.x * ax.y - P.y * ax.x), 1.25, 0.30, t, v);
        col += pal(0.45) * glow(max(d, 0.0), 0.05) * (1.0 - smoothstep(-0.10, 0.0, d) * 0.6) * 0.085 * (0.25 + 0.75 * B);
    }
    // light from behind the heart: a soft glow (no rays: what a drop throws out here is the corolla, below)
    float out_ = max(r - R, 0.0);
    col += mix(C_MID, C_HOT, 0.4) * exp(-out_ * out_ / 0.012) * (0.10 + 0.10 * u_kick * u_big + 0.5 * u_impact);

    // the three whorls, outermost first. A closed whorl is short and still turned under the one
    // inside it; as it opens it grows out and turns into place.
    float sO = TAU / cnt.z, sM = TAU / cnt.y;
    whorl(col, P, cnt.z, -0.5 * turn + (1.0 - oO) * 0.8 * sO, rb, 0.72, 0.205 * slim * 8.0 / cnt.z, curl,
          0.03, 0.24, 1.0, oO, pal(0.50), pal(0.30), 0.45);
    whorl(col, P, cnt.y, 0.8 * turn - (1.0 - oM) * 0.8 * sM, rb, 0.48, 0.115 * slim * 13.0 / cnt.y, -0.7 * curl,
          0.22, 0.50, 0.5, oM, pal(0.72), pal(0.46), 0.70);
    whorl(col, P, cnt.x, -1.2 * turn, rb, 0.25, 0.060 * slim * 21.0 / cnt.x, 0.5 * curl,
          0.46, 0.82, 0.0, oI, mix(C_HOT, C_HI, 0.35), pal(0.62), 1.0);
    col += corolla(P, cnt.z, -0.5 * turn, R);                             // the drop's corolla of light, over the petals

    // stamens around the heart: the spectrum once more, drawn fine
    vec2 st = stamens(P, R + 0.004, 2.5 * cnt.x, 0.060 + 0.025 * u_drop);
    col += (C_HOT * st.x * 0.7 + C_HOT * st.y * 1.5) * (1.0 + 0.5 * u_kick * u_big);
    col *= 1.0 - 0.35 * exp(-max(r - R, 0.0) / 0.018);                    // the heart sits in the flower: a little shadow round it

    // the song's clock: a firefly circles the flower once, clockwise from the top, trailing a little light
    {
        float pr = progress(), a0 = TAU * pr;
        float rf = 0.82 + 0.014 * sin(1.7 * u_time) + 0.008 * sin(3.1 * u_time + 1.0);   // it wanders a little
        float back = mod(a0 - atan(P.x, P.y), TAU);                       // how far behind the firefly this place is, round the circle
        float lamp = 0.55 + 0.45 * sin(2.4 * u_time);                     // it glows and dims, as fireflies do
        float fr = length(P - rf * vec2(sin(a0), cos(a0)));
        col += mix(C_HI, C_HOT, 0.5) * glow(r - 0.82, 0.0030) * exp(-back / 0.20) * step(back, 1.4) * 0.26 * smoothstep(0.0, 0.03, pr);
        col += mix(C_HI, C_HOT, 0.7) * (exp(-fr * fr / 3.0e-5) * 1.25 + glow(fr, 0.016) * 0.20) * (0.40 + 0.60 * lamp);
    }
    return vec4(col, 1.0);
}
