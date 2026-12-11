/* meta
{"title": "Crystal", "family": "spectrum", "roles": ["pick"], "energy": 2, "mood": [0.55, 0.60], "demo_palette": "ice",
 "disc": [0.0, 0.0, 0.235], "rings": ["none"], "hit_soft": 0.5,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.35, "rim": 0.0},
 "post": {"bloom": 0.80, "threshold": 0.85, "vignette": 0.70}}
*/
// crystal -- the owner's mockup 5 (2026-12-10): a crown of crystals. The cover is the table of a brilliant-cut gem:
// round it two rows of the cut's facets (stars, kites and girdle facets), each a flat face that is white when it
// faces one of three lights that go slowly round, near black when it faces the room, and shows the stone's fire (a
// prism's colour) when it is half turned to a light, as a stone does when it is turned.
// Round the gem the spectrum as a ring of split light: fine strokes across a thin rainbow circle, and at sixteen
// points a burst of needles of light, as long as their band is loud (bass at the top, mirrored down both sides),
// each on a beam of split light from the stone. Then a bright ring with a crown of clear crystals standing on it,
// a jewel at each foot: six-sided prisms with pointed tips, sixteen tall ones with shorter ones stepping down beside
// them, each as tall as its band. Glints flare on the tall ones' tips.
// Colour: a prism's rainbow (that is what glass does to light), drawn part of the way toward the cover's colours.
// The song's clock: a jewel on the ring burning brighter, going once round.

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

vec3 even(vec3 c){ return c * (0.55 / max(mix(luma(c), 0.45 * max(c.r, max(c.g, c.b)), 0.6), 0.04)); }   // as bright to the eye, blue or gold
// A prism's colour at t (cyclic), drawn part of the way toward the cover's colours.
vec3 prism(float t){
    vec3 rb = sat(abs(fract(t + vec3(0.0, 2.0 / 3.0, 1.0 / 3.0)) * 6.0 - 3.0) - 1.0);
    return mix(even(rb * rb), even(palc(t * 2.0 + 0.2)), 0.30);
}
vec3 clear(){ return mix(vec3(1.0), even(C_HI) / 0.55, 0.16); }          // clear glass: white, a breath of the cover in it

const float RW = 0.495;           // the ring of split light
const float RR = 0.645;           // the ring the crystals stand on
const float NB = 16.0;            // bursts, and tall crystals

// One row of a brilliant's facets between the radii ra and rb: n star facets on the inner edge, n kites, 2 n girdle
// facets on the outer edge. Returns the light of the facet under the pixel; `edge` gets the distance to the nearest
// facet edge. Three lights go round the stone; a facet shines in a light's colour when it leans toward it.
vec3 facets(float r, float th, float ra, float rb, float n, float off, float seed, out float edge){
    float w = TAU / n, s = th / w - off;
    float sec = floor(s), u = s - sec, v = abs(2.0 * u - 1.0);          // v: 0 on the sector's middle, 1 on its sides
    float t = (r - ra) / (rb - ra);
    const float tm = 0.42;
    float arc = 0.5 * w * r, ir = 1.0 / (rb - ra);
    float f1 = t - tm * (1.0 - v);                                       // < 0: the star facet
    float f2 = t - tm - (1.0 - tm) * v;                                  // > 0: a girdle facet
    float d1 = abs(f1) / length(vec2(ir, tm / arc)), d2 = abs(f2) / length(vec2(ir, (1.0 - tm) / arc));
    float d3 = t > tm ? v * arc : length(vec2(v * arc, (tm - t) / ir));
    edge = min(min(d1, d2), d3);
    float amid = (sec + 0.5 + off) * w, lean, kind, id, grad;
    if (f1 < 0.0)      { kind = 0.0; id = sec;                 lean = amid + PI;                          grad = t / tm; }
    else if (f2 > 0.0) { kind = 1.0; id = sec + 0.5 * step(0.5, u); lean = amid + (u < 0.5 ? -0.75 : 0.75); grad = (t - tm) / (1.0 - tm); }
    else               { kind = 2.0; id = floor(s + 0.5);      lean = (id + off) * w;                    grad = 1.0 - v; }
    vec3 h = hash33(vec3(id * 2.0, kind + 7.0 * seed, floor(u_seed * 61.0)));
    lean += (h.x - 0.5) * 1.7;                                           // no two facets are cut quite alike
    float lit = 0.0;
    for (int l = 0; l < 3; l++){
        float fl = float(l);
        float la = TAU * fl / 3.0 + (0.16 + 0.05 * fl) * u_flow * (l == 1 ? -1.0 : 1.0) + TAU * u_seed;
        lit += pow(sat(0.5 + 0.5 * cos(lean - la)), 5.0 + 7.0 * h.y);
    }
    lit = min(lit, 1.2);
    // A cut stone is black and white before it is coloured: a facet that faces a light is white, one that faces the
    // dark room near black. Its fire (the split light) is the colour of a facet half turned to a light, and it slides
    // across the face. (A colour of its own on every facet read as a mosaic of tinted glass, not a stone.)
    float l = pow(min(lit, 1.0), 1.3);
    vec3 film = prism(h.z + 0.30 * sat(grad) + 0.25 * lean / TAU + 0.04 * u_flow);
    float fire = 4.0 * l * (1.0 - l);
    vec3 c = (clear() * (0.030 + 0.86 * l * l) + film * (0.035 + 0.42 * fire)) * (0.45 + 0.90 * sat(grad));
    return c * (0.60 + 0.65 * h.y);
}

vec4 scene(vec2 p, vec2 uv){
    vec2 d = p - u_disc.xy;
    float r = length(d), R = u_disc.z;
    float th = atan(d.x, d.y);                                            // 0 at the top, clockwise
    float open = sat(0.20 + 0.80 * u_energy + 0.30 * u_drop);
    float live = (1.0 - 0.22 * u_build) * (1.0 + 0.08 * u_drop);

    // ---- the stage: near black, a few stars, a breath of light behind the stone
    vec3 col = C_BG * 0.18 + vec3(0.003, 0.004, 0.010);
    col += cover_stage(p, 0.013, 1.7, R * 1.1, 1.05);                  // the cover behind it all, soft and dim, as the Defaults show it
    col += prism(th / TAU + 0.3) * exp(-r * r / 0.35) * (0.010 + 0.012 * u_energy + 0.022 * u_drop);
    col += stars(p + 0.002 * u_flow, 16.0) * 0.08;

    float sb = th / (TAU / NB), bk = floor(sb + 0.5), ab = bk * TAU / NB;
    float fb = abs(bk) / (0.5 * NB), lvb = lvl(fb);
    float xs = abs(sb - bk) * 2.0;                                        // 0 on a burst .. 1 half way to the next

    // ---- beams of split light from the stone, one through each burst (steady: from the slow energy, never a pulse)
    {
        float bx = r * sin(th - ab);
        float beam = exp(-bx * bx / (0.00005 + 0.0011 * r * r)) * smoothstep(R * 1.45, R * 2.0, r) * smoothstep(1.02, 0.62, r);
        float strong = mod(bk, 2.0) < 0.5 ? 1.0 : 0.55;
        col += prism(bk / NB + 1.3 * r) * beam * strong * (0.045 + 0.060 * u_energy + 0.070 * u_drop);
    }

    // ---- the ring of split light: a thin rainbow circle, fine strokes across it, and a burst of needles at each of sixteen points
    {
        vec3 ring = prism(th / TAU + 0.15);
        col += ring * (exp(-sqr((r - RW) / 0.0022)) * 0.85 + exp(-abs(r - RW) / 0.012) * 0.10);
        const float NS = 288.0;
        float sc = floor(th / (TAU / NS) + 0.5), as_ = sc * TAU / NS;
        float fs = min(abs(as_) / PI, 1.0);
        float near_ = 1.0 - sat(abs(as_ / (TAU / NB) - bk) * 2.0);
        float h = (0.0045 + 0.004 * open + 0.016 * lvl(fs) + 0.022 * near_ * near_ * (0.4 + 0.6 * lvb))
                * (0.70 + 0.30 * sin(3.1 * sc + 0.7 * u_flow)) * live;
        float x = r * sin(th - as_), y = r * cos(th - as_) - RW;
        float tk = smoothstep(0.0012 + PX, 0.0012 - 0.5 * PX, abs(x)) * smoothstep(h + 0.002, h - 0.002, abs(y));
        col += ring * tk * (0.75 + 0.35 * open + 0.40 * u_drop);
        // the needles: spindles of light, the middle one long, two shorter either side, fanned a little
        float amp = (0.060 + 0.034 * open + 0.092 * lvb + 0.020 * u_bass + 0.020 * u_kick * u_big) * live;
        for (int j = -2; j <= 2; j++){
            float fj = float(j), aj = ab + fj * 0.036;
            float len = amp * (j == 0 ? 1.0 : (abs(fj) < 1.5 ? 0.58 : 0.30));
            float xn = r * sin(th - aj), yn = r * cos(th - aj) - RW;
            float q = yn > 0.0 ? yn / (len * 1.12) : yn / (len * 0.90);    // a little further out than in
            float prof = sat(1.0 - q * q);
            float wn = (j == 0 ? 0.0046 : 0.0032) * prof + 0.0003;
            float core = smoothstep(wn + PX, wn - PX, abs(xn)) * step(abs(q), 1.0);
            float halo = exp(-xn * xn / 0.00006) * prof * prof;
            vec3 c = prism(aj / TAU + 0.15 + 0.22 * q);
            c = max(mix(vec3(luma(c)), c, 1.35), 0.0);
            col += mix(c, clear(), 0.12 * prof) * (core * (0.55 + 0.45 * lvb + 0.35 * u_drop) + halo * (0.07 + 0.08 * lvb + 0.05 * u_drop));
        }
    }

    // ---- the ring the crystals stand on
    col += mix(clear(), prism(th / TAU), 0.35) * (smoothstep(0.0032, 0.0, abs(r - RR)) * 0.85 + exp(-abs(r - RR) / 0.012) * (0.07 + 0.05 * u_drop));

    // ---- the crown of crystals: the one under the pixel and its two neighbours, the shortest drawn first
    {
        const float N = 144.0;
        float kc = floor(th / (TAU / N) + 0.5);
        float Ls[3], hws[3], lvs[3], ks[3], tall[3];
        for (int j = 0; j < 3; j++){
            float kk = kc + float(j) - 1.0, a = kk * TAU / N;
            float fs = min(abs(kk) / (0.5 * N), 1.0);
            float o = abs(mod(kk + 4.0, 9.0) - 4.0);                        // 0: the tall one of its group .. 4: half way to the next
            float grp = floor((kk + 4.0) / 9.0);
            float major = mod(grp, 4.0) < 0.5 ? 1.0 : (mod(grp, 2.0) < 0.5 ? 0.93 : 0.82);
            float prof = o < 0.5 ? major : (o < 1.5 ? 0.42 : (o < 2.5 ? 0.20 : (o < 3.5 ? 0.13 : 0.11)));
            float lv = lvl(fs);
            float L = (0.028 + 0.200 * prof) * (0.48 + 0.52 * open) + 0.010 * hash11(kk + floor(u_seed * 30.0))
                    + (0.012 + 0.050 * prof) * lv + 0.024 * prof * u_kick * u_big;
            Ls[j] = L * live; lvs[j] = lv; ks[j] = kk; tall[j] = o < 0.5 ? major : 0.0;
            hws[j] = 0.0088 + 0.0110 * smoothstep(0.25, 1.0, prof);
        }
        // order: shortest first, so a tall crystal stands in front of its neighbours
        int o0 = 0, o1 = 1, o2 = 2, tmp;
        if (Ls[o0] > Ls[o1]) { tmp = o0; o0 = o1; o1 = tmp; }
        if (Ls[o1] > Ls[o2]) { tmp = o1; o1 = o2; o2 = tmp; }
        if (Ls[o0] > Ls[o1]) { tmp = o0; o0 = o1; o1 = tmp; }
        for (int q = 0; q < 3; q++){
            int j = q == 0 ? o0 : (q == 1 ? o1 : o2);
            float kk = ks[j], a = kk * TAU / N, L = Ls[j], hw = hws[j], lv = lvs[j];
            float x = r * sin(th - a), y = r * cos(th - a) - RR - 0.004;
            float tipL = 1.55 * hw, body = L - tipL;
            float wy = y < body ? hw : hw * sat((L - y) / tipL);          // the width here: the prism, then its point
            float cov = smoothstep(wy + PX, wy - PX, abs(x)) * smoothstep(-PX, PX, y) * step(y, L);
            if (cov > 0.0) {
                float u = x / max(wy, 1e-4);                                 // -1 .. 1 across: three faces of the six
                float inTip = step(body, y);
                float face = u < -0.30 ? mix(0.150, 0.36, inTip) : (u > 0.30 ? mix(0.065, 0.045, inTip) : mix(0.030, 0.13, inTip));
                float lw = 1.3 * PX + 0.0007;
                float outline = smoothstep(lw, 0.0, wy - abs(x));
                float ridge = smoothstep(lw, 0.0, abs(abs(x) - 0.30 * wy)) * 0.55;
                float shoulder = smoothstep(lw, 0.0, abs(y - body)) * 0.50;
                float foot = exp(-y / 0.022), top = smoothstep(0.55, 1.0, y / L);
                float streak = pow(0.5 + 0.5 * sin((y / hw) * 0.85 + u * 2.2 + kk * 1.7), 14.0);   // light bent inside it
                vec3 fire = prism(a / TAU + 1.6 * y / max(L, 0.02) + 0.12 * u);
                float lit = 0.62 + 0.62 * lv + 0.24 * u_drop + 0.22 * u_kick * u_big;
                vec3 c = mix(clear(), fire, 0.78) * face * (0.60 + 1.10 * foot + 0.45 * top) * lit
                       + mix(clear(), fire, 0.42) * (outline * 0.48 + ridge * 0.50 + shoulder * 0.60) * (0.60 + 0.30 * lit)
                       + fire * streak * (0.16 + 0.30 * lv) * (1.0 - inTip);
                col = mix(col, col * 0.45 + c, cov);
            }
            // the jewel at its foot
            vec2 jv = vec2(x, y + 0.004);
            float jr = 0.62 * hw;
            col += mix(clear(), prism(a / TAU + 0.5), 0.35) * (smoothstep(jr + PX, jr - PX, length(jv)) * 0.30
                 + exp(-dot(jv - vec2(-0.3, 0.3) * jr, jv - vec2(-0.3, 0.3) * jr) / (0.10 * jr * jr)) * 0.8
                 + exp(-dot(jv, jv) / (3.0 * jr * jr)) * 0.06) * (0.75 + 0.55 * lv);
            // a glint on the tall ones' tips
            if (tall[j] > 0.5) {
                vec2 tv = d - (RR + 0.004 + L) * vec2(sin(a), cos(a));
                float tw = 0.65 + 0.35 * sin(u_time * 1.7 + kk);
                float dg = abs(tv.x - tv.y) * 0.7071, da = abs(tv.x + tv.y) * 0.7071;
                float fl = exp(-dot(tv, tv) / 0.000014) + 0.30 * exp(-abs(tv.x) / 0.0013) * exp(-abs(tv.y) / 0.028)
                         + 0.30 * exp(-abs(tv.y) / 0.0013) * exp(-abs(tv.x) / 0.028) + 0.22 * exp(-dg / 0.0012) * exp(-da / 0.060);
                col += mix(clear(), prism(a / TAU + 0.3), 0.35) * fl * tall[j] * tw * (0.45 + 1.0 * lv + 1.8 * u_impact);
            }
        }
    }

    // ---- the gem round the cover: two rows of a brilliant's facets
    {
        float r1 = R * 1.255, r2 = R * 1.50;
        float nf = 20.0 + 4.0 * floor(u_seed * 2.99);                          // the cut: twenty, twenty-four or twenty-eight to a row
        if (r > R && r < r2) {
            float edge;
            vec3 c = r < r1 ? facets(r, th, R, r1, nf, 0.0, 1.0, edge) : facets(r, th, r1, r2, nf, 0.5, 2.0, edge);
            c *= 0.72 + 0.36 * u_mid + 0.30 * u_kick * u_big + 0.16 * u_drop;
            c += mix(clear(), prism(th / TAU + 2.0 * r), 0.20) * smoothstep(0.0007 + PX, 0.0002, edge) * 0.40;
            col = c;
        }
        col += clear() * (smoothstep(0.0026, 0.0, abs(r - r1)) * 0.50 + smoothstep(0.0030, 0.0, abs(r - r2)) * 0.80
             + exp(-max(r - r2, 0.0) / 0.016) * step(r2, r) * (0.05 + 0.05 * u_bass));
        col += mix(clear(), prism(0.6), 0.3) * smoothstep(0.0032, 0.0, abs(r - R - 0.002)) * (0.75 + 0.6 * u_kick * u_big);
        // sparks where facets meet: now and then a corner of the stone catches a light and flares
        float kv = floor(th / (TAU / nf) + 0.5), av = kv * TAU / nf;
        for (int i = 0; i < 2; i++){
            float rv = i == 0 ? r1 : r1 + 0.42 * (r2 - r1);
            vec2 sv = d - rv * vec2(sin(av), cos(av));
            vec2 hv = hash22(vec2(kv, float(i) + floor(u_seed * 17.0)));
            float tw = pow(0.5 + 0.5 * sin(u_time * (0.5 + 0.9 * hv.x) + TAU * hv.y), 10.0);
            float fl = exp(-dot(sv, sv) / 0.000010) + 0.35 * exp(-abs(sv.x) / 0.0011) * exp(-abs(sv.y) / 0.016)
                     + 0.35 * exp(-abs(sv.y) / 0.0011) * exp(-abs(sv.x) / 0.016);
            col += mix(clear(), prism(av / TAU + 0.5 * float(i)), 0.25) * fl * tw * (0.8 + 0.8 * u_high + 0.6 * u_drop);
        }
    }

    // ---- the song's clock: a jewel on the ring burning brighter
    float pa = progress() * TAU;
    pa = pa > PI ? pa - TAU : pa;
    vec2 cv = d - RR * vec2(sin(pa), cos(pa));
    col += clear() * (exp(-dot(cv, cv) / 0.00004) * 2.5 + exp(-length(cv) / 0.016) * 0.30);
    return vec4(col, 1.0);
}
