/* meta
{"title": "Ferris", "family": "city", "roles": ["main"], "energy": 2, "mood": [0.66, 0.75], "demo_palette": "sunset",
 "affinity": ["wheel", "fair", "carnival"],
 "disc": [0.0, 0.12, 0.22], "rings": ["none", "dots"],
 "ring_fx": {"shade": 0.3, "rays": 0.0, "dust": 0.0, "shock": 0.3, "reach": 0.5, "pulse": 0.5},
 "post": {"bloom": 1.0, "threshold": 0.75}}
*/
// ferris -- a fairground at night, and the wheel is the equalizer. The album disc is its hub.
// Every spoke carries a strip of lights: as a spoke passes an angle it lights up as far as that
// angle's band is loud (bass at twelve o'clock, mirrored), so the pattern stands still while the
// wheel turns through it. Rim lights chase a step per kick, gondola windows glow with their
// band, strings of bulbs twinkle with the highs, and a lagoon mirrors it all. The drop brings
// fireworks behind the wheel.

#define PX (2.0 / u_res.y)
const float W = 0.74;                 // wheel radius
const float GY = -0.70;               // the ground
const float NSP = 28.0;               // spokes

float held(float f){ return max(spec(f), max(0.72 * specAt(f, 0.018), 0.45 * specAt(f, 0.045))); }
float sdRBox(vec2 p, vec2 b, float r){ vec2 q = abs(p) - b + r; return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r; }

// fireworks: three slots, each a shell that opens, droops and fades. Only during a drop.
vec3 fireworks(vec2 p){
    vec3 acc = vec3(0.0);
    for (int k = 0; k < 3; k++){
        float T = u_time / 1.5 + 0.37 * float(k), ph = fract(T);
        vec3 h = hash23(vec2(floor(T), 11.0 * float(k) + 2.0));
        vec2 c = vec2(mix(-1.35, 1.35, h.x), mix(0.35, 0.85, h.y)), v = p - c;
        float open = 1.0 - pow(1.0 - ph, 3.0), rad = (0.22 + 0.16 * h.z) * open;
        v.y += 0.10 * ph * ph;                                              // the sparks droop
        float r = length(v), a = atan(v.y, v.x), n = 22.0;
        float ray = pow(abs(cos(0.5 * n * a + TAU * h.z)), 30.0);
        float shell = exp(-pow((r - rad) / (0.012 + 0.02 * ph), 2.0)) + 0.5 * smoothstep(rad, 0.2 * rad, r) * exp(-6.0 * ph);
        acc += mix(palc(h.z), C_HOT, 0.4) * ray * shell * (1.0 - ph) * (1.0 - ph) * 3.2;
        acc += C_HOT * glow(r, 0.01) * exp(-14.0 * ph) * 1.5;                // the flash at its heart
    }
    return acc;
}

// Everything above the water at q.
vec3 world(vec2 q){
    float e = smoothstep(0.08, 0.7, u_energy);
    vec2 c = u_disc.xy, d = q - c;
    float r = length(d), th = atan(d.x, d.y);                               // th = 0 at twelve o'clock
    float turn = 0.045 * u_flow + TAU * u_seed;

    // night sky, stars, a warm glow over the fairground
    float up = max(q.y - GY, 0.0);
    vec3 col = C_BG * (0.12 + 0.24 * exp(-2.5 * up)) + (C_LOW * 0.20 + C_MID * 0.05) * exp(-3.0 * up) * (0.5 + e + 0.5 * u_drop);
    col += vec3(stars(q + 2.0, 10.0) + stars(q * rot(0.6) + 7.0, 21.0)) * 0.6 * smoothstep(0.15, 0.7, up);
    col += fireworks(q) * u_drop;

    // the wheel: two rims, zigzag bracing between them, spokes
    vec3 steel = C_BG * 0.35 + C_LOW * 0.34 + C_MID * 0.06;
    float rim = min(abs(r - W), abs(r - W + 0.045));
    float sa = (th + turn) / TAU * NSP, si = floor(sa + 0.5), sf = (sa - si) / NSP * TAU;      // nearest spoke, angle from it
    float sdist = abs(sin(sf)) * r;                                                           // distance to that spoke's line
    float inSp = step(u_disc0 + 0.02, r) * step(r, W - 0.045);
    float zig = abs(fract(sa * 2.0 + 0.5) - 0.5) / 2.0 / NSP * TAU * r;                        // bracing between the rims
    float frame = max(smoothstep(0.0035 + PX, 0.0035 - PX, rim), smoothstep(0.002 + PX, 0.002 - PX, sdist) * inSp);
    frame = max(frame, smoothstep(0.002 + PX, 0.002 - PX, abs(zig - 0.25 * (W - r) / 0.045 * TAU * r / NSP / 2.0 * 2.0)) * step(W - 0.045, r) * step(r, W) * 0.7);
    col = mix(col, steel, frame * 0.9);

    // the lights on the spokes: lit from the hub outward as far as this angle's band is loud
    float sth = (si / NSP * TAU - turn);                                                       // the spoke's own angle on screen
    float band = abs(atan(sin(sth), cos(sth))) / PI;
    float amp = held(band * 0.76 + 0.02);
    float r0 = u_disc0 + 0.045, span = W - 0.07 - r0, lr = (r - r0) / span;
    float cell = lr * 22.0, ci = floor(cell);
    float lit = smoothstep(ci / 22.0 - 0.02, ci / 22.0 + 0.03, 0.06 + 0.94 * amp * (0.45 + 0.55 * e + 0.2 * u_drop));
    float dot_ = smoothstep(0.0095, 0.0045, length(vec2(sdist, (fract(cell) - 0.5) * span / 22.0))) * step(0.0, lr) * step(lr, 1.0);
    col += pal(0.42 + 0.55 * lr) * dot_ * (0.09 + 1.7 * lit);
    col += pal(0.5 + 0.4 * lr) * exp(-sdist * sdist / 0.0006) * lit * 0.10 * step(0.0, lr) * step(lr, 1.0);   // their glow in the night air
    float peak = 0.06 + 0.94 * amp * (0.45 + 0.55 * e + 0.2 * u_drop);
    col += C_HOT * glow(length(vec2(sdist, (lr - peak) * span)), 0.006) * step(0.0, lr) * step(lr, 1.0) * 0.9;

    // rim lights: every fourth one lit, the pattern stepping on with each kick
    float ra = (th + turn) / TAU * 84.0, ri = floor(ra + 0.5);
    float chase = step(mod(ri - floor(u_kick_acc), 4.0), 0.5);
    col += mix(C_HI, C_HOT, chase) * glow(length(vec2((ra - ri) / 84.0 * TAU * r, r - W - 0.012)), 0.0045) * (0.25 + 1.1 * chase * (0.5 + u_kick));

    // gondolas: one under every second spoke, always upright, a warm window in each
    float ga = (th + turn) / TAU * 14.0, gi = floor(ga + 0.5), gth = gi / 14.0 * TAU - turn;
    vec2 gp = q - (c + W * vec2(sin(gth), cos(gth))) + vec2(0.0, 0.062);
    float gd = sdRBox(gp, vec2(0.042, 0.034), 0.016);
    float gamp = held(abs(atan(sin(gth), cos(gth))) / PI * 0.76 + 0.02);
    col = mix(col, steel * 1.3, smoothstep(PX, -PX, gd));
    col = mix(col, steel, smoothstep(0.002 + PX, 0.002 - PX, abs(gp.x)) * step(0.0, gp.y) * step(gp.y, 0.062));   // its hanger
    col += mix(C_HI, C_HOT, 0.5) * smoothstep(PX, -PX, sdRBox(gp + vec2(0.0, -0.006), vec2(0.030, 0.013), 0.005)) * (0.45 + 1.4 * gamp);

    // legs, platform
    float leg = min(sdSeg(q, c, vec2(-0.40, GY)), sdSeg(q, c, vec2(0.40, GY))) - 0.012;
    leg = min(leg, max(abs(q.x) - 0.20, abs(q.y - GY - 0.020) - 0.020));
    col = mix(col, steel * 0.8, smoothstep(PX, -PX, leg) * step(u_disc0, r));

    // the fairground: tents either side, strings of bulbs from pole to pole
    float ax = abs(q.x);
    for (int k = 0; k < 3; k++){
        float fk = float(k), tx = 0.82 + 0.36 * fk, tw = 0.13 + 0.02 * fk, thh = 0.10 + 0.05 * hash11(fk + 7.0 + step(0.0, q.x) * 3.0);
        vec2 tq = vec2(ax - tx, q.y - GY);
        float roof = max(tq.y - 0.07 - thh * (1.0 - abs(tq.x) / tw), -tq.y + 0.07), wall = max(abs(tq.x) - 0.85 * tw, abs(tq.y - 0.035) - 0.035);
        float stripe = step(0.5, fract(tq.x / tw * 3.0));
        col = mix(col, mix(C_LOW * 0.30, C_MID * 0.22, stripe) * (0.6 + 0.5 * e), smoothstep(PX, -PX, roof) * step(abs(tq.x), tw));
        col = mix(col, C_BG * 0.10 + C_HI * 0.10 * step(abs(tq.x), 0.35 * tw) * (0.5 + e), smoothstep(PX, -PX, wall));
    }
    float seg = clamp(floor((ax - 0.46) / 0.42), 0.0, 2.0), x0 = 0.46 + 0.42 * seg, tt = (ax - x0) / 0.42;
    float sy = GY + 0.30 - 0.07 * (1.0 - (2.0 * tt - 1.0) * (2.0 * tt - 1.0)) * step(0.0, tt) * step(tt, 1.0);
    float bi = floor(ax / 0.035 + 0.5);
    float tw_ = step(0.55 - 0.5 * u_high, hash21(vec2(bi + 60.0 * step(0.0, q.x), floor(6.0 * u_time))));
    col += palc(bi * 0.13) * glow(length(vec2(ax - bi * 0.035, q.y - sy)), 0.0055) * step(0.46, ax) * step(ax, 1.72) * (0.35 + 0.9 * tw_);
    col = mix(col, steel * 0.7, smoothstep(0.004 + PX, 0.004 - PX, abs(fract((ax - 0.46) / 0.42 + 0.5) - 0.5) * 0.42) * step(GY, q.y) * step(q.y, GY + 0.31) * step(0.40, ax) * step(ax, 1.76));

    // the ground, a low crowd along it
    float ground = GY + 0.012 * step(0.5, hash11(floor(q.x * 60.0))) * step(0.25, ax) + 0.006;
    col = mix(col, C_BG * 0.04, smoothstep(PX, -PX, q.y - ground));
    return col;
}

vec4 scene(vec2 p, vec2 uv){
    vec3 col;
    float wl = GY - 0.02;
    if (p.y > wl){
        col = world(p);
    } else {
        // the lagoon: the fair upside down, pulled into streaks by the ripples
        float dp = wl - p.y, rip = fbm(vec2(3.0 * p.x + 0.05 * u_time, 60.0 * dp - 0.4 * u_time)) - 0.5;
        vec2 q = vec2(p.x + 0.012 * rip, wl + dp * 2.2 + 0.05 * rip * (0.2 + dp));
        col = world(q) * (0.50 - 0.9 * dp) * (0.7 + 0.8 * (rip + 0.5)) + C_BG * 0.04;
    }
    return vec4(col, 1.0);
}
