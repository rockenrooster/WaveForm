/* meta
{"title": "Opal", "family": "spectrum", "roles": ["test"], "energy": 2, "mood": [0.45, 0.55], "demo_palette": "vapor",
 "disc": [0.0, 0.0, 0.36], "rings": ["none"], "hit_soft": 0.5,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.40, "rim": 0.0},
 "post": {"bloom": 0.85, "threshold": 0.80, "vignette": 0.70}}
*/
// opal -- the owner's mockup 1 (2026-12-10): a pearl orb in a crown of glass. The cover sits in the orb: a shell of
// pearl round it, a soft sheen and a spiral of light over it. Round the orb two beaded chains wind about each
// other. Then the crown: 192 rods of frosted glass laid across a circle of sparkling beads, like a waveform drawn
// round a circle: thin and pointed toward the orb, wider and round-ended outward, gathered into twelve fans (sixteen
// for some songs), each rod as long as its band of the spectrum makes it (bass at the top, mirrored down both
// sides). Three ribbons of fine strands orbit through the crown trailing dust, and glints come and go round it.
// Colour: the cover's own as mother-of-pearl: a pale family round the cover's hue, never one flat colour.
// The song's clock: one bright bead going once round the circle of beads.

#define PX (2.0 / u_res.y)
float sqr(float x){ return x * x; }   // pow(x, 2.0) is undefined for x < 0 on some GPUs

// The spectrum at f (0 bass .. 1 treble), now, as a smooth curve: NC broad bands joined by a cubic B-spline (as in
// default_v3), mirrored past both ends, read above a floor so the leading bands stand out. Neighbouring rods then
// differ a little, never in steps.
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
    return pow(sat((s - 0.18) / 0.82), 1.4);
}

// A colour turned round the grey axis by a (radians): its hue moves, its greyness stays.
vec3 hueRot(vec3 c, float a){
    const vec3 k = vec3(0.57735);
    float ca = cos(a), sa = sin(a);
    return c * ca + cross(k, c) * sa + k * dot(k, c) * (1.0 - ca);
}
// Mother-of-pearl at t (cyclic): the cover's three colours in turn, each turned a little round the hue circle (so a
// one-colour cover still shimmers through its neighbouring hues), all at one brightness, then paled by w toward white.
vec3 even(vec3 c){ return c * (0.5 / max(mix(luma(c), 0.45 * max(c.r, max(c.g, c.b)), 0.6), 0.04)); }   // as bright to the eye, blue or gold
vec3 pearl(float t, float w){
    float u = fract(t) * 3.0;
    int i = int(u);
    vec3 a = i == 0 ? C_LOW : (i == 1 ? C_MID : C_HI), b = i == 0 ? C_MID : (i == 1 ? C_HI : C_LOW);
    vec3 c = mix(even(a), even(b), smoothstep(0.0, 1.0, u - float(i)));
    float warm = sat(1.5 * (c.r - c.b) / max(c.r + c.g + c.b, 1e-3));          // a warm colour turns toward rose, hardly toward green
    c = even(max(hueRot(c, 0.85 * (sin(TAU * t + 0.9) * (1.0 - 0.5 * warm) - 0.35 * warm)), 0.0));
    return mix(c, vec3(0.5), w) * 2.0;
}

mat2 rotm(float a){ float c = cos(a), s = sin(a); return mat2(c, -s, s, c); }

const float RC = 0.62;            // the circle of beads the rods lie across
const float NT = 192.0;           // rods
#define NF (u_seed < 0.72 ? 12.0 : 16.0)   // fans: twelve as in the mockup, sixteen for some songs

// The crown, at polar (r, th): the rod under the pixel and its two neighbours. Returns light.
vec3 crown(float r, float th, float R, float open){
    vec3 acc = vec3(0.0);
    float step_ = TAU / NT, kc = floor(th / step_ + 0.5);
    float live = (1.0 - 0.22 * u_build) * (1.0 + 0.07 * u_drop);
    for (int j = -1; j <= 1; j++){
        float k = kc + float(j), a = k * step_;
        float f = min(abs(k) / (0.5 * NT), 1.0);                       // 0 at the top .. 1 at the bottom, both sides
        float s = a / (TAU / NF), x = abs(s - floor(s + 0.5)) * 2.0;    // 0 at a fan's middle .. 1 between two fans
        float fan = pow(max(1.0 - x, 0.0), 1.75);                      // x can pass 1 by a rounding: never a NaN
        float rnd = hash11(k * 7.31 + floor(u_seed * 50.0));
        float lv = lvl(f);
        float size = fan * (0.30 + 0.42 * open + 0.36 * lv) + 0.05 * u_bass * fan + 0.04 * u_kick * u_big * fan;
        float Lo = (0.026 + 0.010 * rnd + 0.262 * size + 0.022 * lv) * live;         // outward from the beads
        float Li = min((0.020 + 0.008 * rnd + 0.205 * size + 0.012 * lv) * live, RC - R - 0.022);   // inward: never into the orb
        float x_ = r * sin(th - a), y = r * cos(th - a) - RC;
        float hw = 0.0049 * mix(1.0, r / RC, 0.70);                     // thin toward the orb, wider outward
        // a round end outward, a point inward
        float yo = min(y, Lo - hw);
        float dd = length(vec2(x_, y - yo));                            // distance from the rod's axis (its round outer end)
        float taper = smoothstep(-Li, -Li + 0.045, y);                  // the inner end draws to a point
        float w = hw * (0.25 + 0.75 * taper);
        float inside = smoothstep(w + PX, w - PX, dd) * smoothstep(-Li - PX, -Li + PX, y);
        float e = sat(dd / w);
        float t = sat((y + Li) / max(Lo + Li, 1e-3));                   // 0 at the inner point .. 1 at the outer end
        // frosted glass seen side on: a milky body, bright walls, a thread of light down its middle
        float glass = 0.20 + 0.62 * e * e * e + 0.16 * exp(-x_ * x_ / (0.06 * w * w));
        vec3 c = pearl(a / TAU * 1.0 + 0.10 * t + u_seed, 0.50 + 0.10 * t);
        float nearBeads = exp(-y * y / 0.0030);                         // the rods glow where the beads cross them
        acc += c * inside * glass * (0.30 + 0.30 * lv + 0.18 * nearBeads + 0.16 * u_kick * u_big + 0.26 * u_drop) * (0.70 + 0.30 * t);
        // the round end catches the light
        vec2 tip = vec2(x_, y - (Lo - 1.1 * hw));
        acc += mix(c, vec3(1.0), 0.6) * exp(-dot(tip, tip) / (0.9 * hw * hw)) * (0.10 + 0.30 * fan) * (0.5 + 0.9 * lv + 1.2 * u_impact);
    }
    return acc;
}

// A ribbon orbiting the orb: an ellipse turned by psi, three fine strands side by side that brighten and fade along
// their way, dust trailing off the outer one.
vec3 orbit(vec2 d, float rx, float ry, float psi, float hue, float lift){
    vec2 q = rotm(psi) * d;
    vec2 s = q / vec2(rx, ry);
    float e = length(s);
    vec2 ge = vec2(s.x / rx, s.y / ry) / max(e, 1e-4);
    float sd = (e - 1.0) / max(length(ge), 1e-3);                     // signed: + outside the ellipse
    float ph = atan(s.y, s.x);
    float along = 0.12 + 0.88 * pow(0.5 + 0.5 * sin(ph + 1.7 * hue * TAU + 0.10 * u_flow), 1.8);
    float gap = 0.0085 * (0.6 + 0.4 * sin(2.0 * ph + 4.0 * hue));     // the strands draw together and apart
    float line = exp(-sd * sd / 0.0000030) + 0.55 * exp(-sqr(sd - gap) / 0.0000022) + 0.40 * exp(-sqr(sd + gap) / 0.0000022)
               + 0.10 * exp(-abs(sd) / 0.014);
    // dust: grains of light on the outer side of the ribbon
    vec2 g = vec2(ph * 110.0, sd * 300.0);
    vec2 id = floor(g);
    vec3 hh = hash23(id + 17.0 * floor(hue * 100.0));
    float grain = step(0.80, hh.z) * exp(-dot(g - id - hh.xy, g - id - hh.xy) * 14.0) * exp(-max(sd, 0.0) / 0.030) * step(0.0, sd);
    return pearl(hue + 0.35 * ph / TAU, 0.45) * (line * along * 0.62 + 0.9 * grain * (0.3 + 0.7 * along)) * lift;
}

// Four-pointed glints round the crown, each living a few seconds.
vec3 glints(vec2 d, float R){
    vec3 acc = vec3(0.0);
    for (int i = 0; i < 12; i++){
        float fi = float(i), ph = u_time / 6.0 + hash11(fi * 3.7);
        vec3 h = hash33(vec3(fi, floor(ph), floor(u_seed * 97.0)));
        float ang = TAU * h.x, rr = 0.50 + 0.50 * h.y;
        vec2 v = d - rr * vec2(sin(ang), cos(ang));
        float life = sin(PI * fract(ph));
        float star = exp(-dot(v, v) / 0.000010) + 0.30 * exp(-abs(v.x) / 0.0014) * exp(-abs(v.y) / 0.020)
                   + 0.30 * exp(-abs(v.y) / 0.0014) * exp(-abs(v.x) / 0.020);
        acc += pearl(h.z, 0.55) * star * life * life * (0.4 + 1.0 * h.z);
    }
    return acc;
}

vec4 scene(vec2 p, vec2 uv){
    vec2 d = p - u_disc.xy;
    float r = length(d), R = u_disc.z;
    float th = atan(d.x, d.y);                                           // 0 at the top, clockwise
    float open = sat(0.20 + 0.80 * u_energy + 0.30 * u_drop);

    // ---- the stage: deep navy, a haze of the pearl's colours where the crown is, a few faint stars
    vec3 col = C_BG * 0.30 + mix(C_LOW, C_MID, 0.4) * 0.010 + vec3(0.005, 0.007, 0.020);
    col += cover_stage(p, 0.013, 1.7, R * 1.1, 1.05);                  // the cover behind it all, soft and dim, as the Defaults show it
    col += pearl(0.60 + u_seed, 0.50) * exp(-r * r / 0.55) * (0.010 + 0.007 * u_energy + 0.012 * u_drop);
    col += pearl(th / TAU + u_seed, 0.35) * exp(-sqr((r - 0.56) / 0.17)) * (0.008 + 0.009 * u_energy + 0.012 * u_drop);
    col += stars(p + 0.002 * u_flow, 14.0) * 0.08;

    // ---- the orbits (behind the crown and in front of it alike: they are light), then the crown
    float ol = (0.35 + 0.40 * open + 0.25 * u_drop) * (1.0 + 0.15 * u_mid);
    col += orbit(d, 0.930, 0.520, 0.45 + 0.010 * u_flow + TAU * u_seed, 0.08, ol);
    col += orbit(d, 0.880, 0.585, 1.55 - 0.012 * u_flow + TAU * u_seed, 0.42, ol * 0.9);
    col += orbit(d, 0.950, 0.470, 2.60 + 0.008 * u_flow + TAU * u_seed, 0.74, ol * 0.8);
    col += crown(r, th, R, open);

    // ---- the circle of sparkling beads the rods lie across
    {
        float ns = 288.0, cs = floor(th / TAU * ns + 0.5);
        vec2 sv = vec2(r * sin(th - cs * TAU / ns), r * cos(th - cs * TAU / ns) - RC);
        float tw = 0.55 + 0.45 * sin(u_time * 2.0 + cs * 1.7);
        vec3 c = pearl(cs / ns + 0.3 + u_seed, 0.60);
        col += c * (smoothstep(0.0030, 0.0010, length(sv)) * tw * (0.8 + 0.8 * u_high) + exp(-sqr((r - RC) / 0.0016)) * 0.20
             + exp(-abs(r - RC) / 0.012) * (0.05 + 0.05 * u_drop));
    }

    // ---- two beaded chains winding about each other between the orb and the crown
    for (int i = 0; i < 2; i++){
        float fi = float(i);
        float rm = 0.5 * (R + 0.022 + RC - 0.035);                                           // midway from the orb to the beads
        float amp = 0.036 * (0.80 + 0.35 * u_bass);
        float ph = NF * th + PI * fi + 0.20 * u_flow;
        float rw = rm + amp * sin(ph);
        float dw = (r - rw) / sqrt(1.0 + sqr(NF * amp * cos(ph) / max(r, 0.1)));      // distance from the chain's line
        float nb = 420.0, cb = floor(th / TAU * nb + 0.5), ab = cb * TAU / nb;
        float rb = rm + amp * sin(NF * ab + PI * fi + 0.20 * u_flow);
        vec2 bv = vec2(r * sin(th - ab), r * cos(th - ab) - rb);
        vec3 c = pearl(th / TAU + 0.5 * fi + u_seed, 0.60);
        col += c * (smoothstep(0.0027, 0.0011, length(bv)) * 1.0 + exp(-dw * dw / 0.0000022) * 0.16
             + exp(-sqr(dw - 0.010) / 0.0000016) * 0.10) * (0.50 + 0.50 * u_mid + 0.25 * u_drop);
    }

    // ---- the song's clock: a bright bead on the circle of beads
    float pa = progress() * TAU;
    pa = pa > PI ? pa - TAU : pa;
    vec2 cv = d - RC * vec2(sin(pa), cos(pa));
    col += mix(C_HOT, vec3(1.0), 0.5) * (exp(-dot(cv, cv) / 0.000024) * 2.6 + exp(-length(cv) / 0.014) * 0.30);

    col += glints(d, R) * (0.5 + 0.5 * open);

    // ---- the orb: a shell of pearl round the cover, its halo, and a sheen over the cover (which shows through)
    float out_ = r - R;
    if (out_ > 0.0) {
        float shell = smoothstep(0.024, 0.0, out_);                                        // the shell's thickness, seen edge on
        vec3 ir = pearl(th / TAU * 2.0 + 0.012 * u_time + u_seed, 0.60);
        col += ir * (shell * shell * (0.34 + 0.12 * u_bass) + exp(-out_ / 0.030) * (0.05 + 0.06 * u_bass + 0.04 * u_drop));
        col += mix(ir, vec3(1.0), 0.35) * (smoothstep(0.0040, 0.0, abs(out_ - 0.0235)) * 0.40               // the shell's outer edge
             + smoothstep(0.004, 0.0, abs(out_ - 0.002)) * (0.75 + 0.6 * u_kick * u_big));                // and the orb's own
        // where the shell catches the light: upper left, and its echo lower right
        float hl = pow(sat(cos(th + 0.80)), 6.0) + 0.6 * pow(sat(cos(th - 2.35)), 8.0);
        col += vec3(1.0) * shell * hl * 0.55;
    }
    float vis = 1.0;
    if (r < R) {
        float q = r / R;
        float swirl = sqr(0.5 + 0.5 * sin(2.0 * th + 6.5 * log(max(q, 0.02)) - 0.22 * u_flow));   // a slow spiral in the glass
        vec2 sp = d / R - vec2(-0.40, 0.44);
        float spec_ = exp(-dot(sp, sp) / 0.045);
        float edge = smoothstep(0.70, 1.0, q);
        float sheen = 0.055 * swirl * (0.3 + 0.7 * q) + 0.16 * spec_ + 0.115 * edge * edge;
        col = pearl(th / TAU + 0.3 * q + 0.03 * u_time + u_seed, 0.50) * (0.9 + 0.5 * swirl) + vec3(1.0) * spec_ * 1.2;
        vis = 1.0 - min(sheen, 0.110);
    }
    return vec4(col, vis);
}
