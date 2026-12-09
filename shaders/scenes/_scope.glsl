/* meta
{"title": "Scope", "family": "spectrum", "roles": ["main", "drop"], "energy": 2, "feedback": true, "demo_palette": "toxic",
 "affinity": ["static", "subharmonic", "unanswered", "echo", "pulse", "fragments"],
 "post": {"bloom": 1.1, "threshold": 0.6}}
*/
// scope -- two-channel oscilloscope with phosphor persistence (feedback scene).
// Left channel on top, right below. Each frame the previous picture is zoomed toward the centre,
// so old traces recede like the ceiling and floor of a corridor, banded by the colour each kick
// stepped to. In a drop the channels fold into one Lissajous figure (ratio from u_seed) that the
// live waveform shakes, and the trails fly outward instead.
//
// Old and new light are combined with max(), not added: a trace that sits still (silence) would
// otherwise pile up to white.

// KILL is taken off the fed-back picture every frame. Anything dimmer than it (background and
// graticule, 0.008 together) therefore never smears into the trails. 0.6 / s, floored so it
// still covers the graticule above 70 fps.
#define KILL max(0.6 * u_dt, 0.0085)

float sq(float x){ return x * x; }
float segd(vec2 p, vec2 a, vec2 b){                                 // sdSeg that survives a == b
    vec2 pa = p - a, ba = b - a;
    return length(pa - ba * sat(dot(pa, ba) / max(dot(ba, ba), 1e-9)));
}
// Waveform low-passed to about 1 kHz. The raw signal is hair, and it changes completely from
// frame to frame, so its trail would be a tangle.
// wlp: 25 adjacent taps, triangular. For the traces, which are evaluated per pixel column and so
//      need a clean filter: any treble that leaks through breaks the line into dots.
// wsm: 5 sparse taps over the same span. Leaks some treble, fine for the X-Y figure's vertices.
vec2 wlp(float x){
    vec2 a = vec2(0.0);
    for (int i = -12; i <= 12; i++) a += wave(x + float(i) / 1024.0) * (13.0 - abs(float(i)));
    return a / 169.0;
}
vec2 wsm(float x){
    const float s = 6.0 / 1024.0;
    return 0.30 * wave(x) + 0.23 * (wave(x - s) + wave(x + s)) + 0.12 * (wave(x - 2.0 * s) + wave(x + 2.0 * s));
}
// cyclic colour from the three luminous palette stops only (the "low" stop is too dark for a trace)
vec3 hue3(float t){
    t = fract(t) * 3.0;
    int i = int(t);
    return mix(u_pal[2 + i], u_pal[2 + (i + 1) % 3], smoothstep(0.0, 1.0, t - float(i)));
}

vec4 scene(vec2 p, vec2 uv){
    float px = 2.0 / u_res.y, asp = u_res.x / u_res.y;

    // fed-back picture: shrink toward the centre when calm, expand and spin in a drop, then fade.
    // Read through a small blur: phosphor glow, not a stack of sharp copies.
    float zoom = mix(0.9 + 0.5 * u_energy + 0.8 * u_build, -(0.9 + 0.9 * u_kick), u_drop);   // per second, > 0 shrinks
    vec2 sp = rot(0.5 * u_drop * u_dt) * p * (1.0 + zoom * u_dt);
    vec2 suv = sp / vec2(2.0 * asp, 2.0) + 0.5;
    vec2 o = vec2(0.5 / asp, 0.5) * 0.0035 * sqrt(60.0 * u_dt);     // in p units, so every resolution and fps blurs alike
    vec3 old = 0.4 * texture(u_prev, suv).rgb
             + 0.15 * (texture(u_prev, suv + o).rgb + texture(u_prev, suv - o).rgb
                     + texture(u_prev, suv + vec2(o.x, -o.y)).rgb + texture(u_prev, suv + vec2(-o.x, o.y)).rgb);
    if (abs(sp.x) > asp || abs(sp.y) > 1.0) old = vec3(0.0);        // nothing comes in from outside the frame
    old = max(old - KILL, 0.0) * exp(-u_dt * mix(0.5, 2.6, u_drop));
    old *= min(1.0, 0.6 / max(max(old.r, max(old.g, old.b)), 1e-4)); // trails never outshine the live trace

    float lw = max(0.0022, 0.8 * px);
    float hue = 0.13 * u_kick_acc;                                  // every kick steps the colour along the palette
    vec3 fresh = vec3(0.0);

    // calm: one trace per channel, mirrored about the centre line
    if (u_drop < 0.999){
        float amp = 0.50 * (1.0 + 0.25 * u_kick);
        float y0 = 0.42 * (1.0 - 0.7 * u_build) * (1.0 - u_drop);   // the channels close in while a drop builds
        float x = 0.2 + 0.6 * uv.x, e = 3.0 / 1024.0;               // 26 ms across the screen
        vec2 wa = wlp(x - e) * amp, wb = wlp(x + e) * amp, w0 = wlp(x) * amp;
        // distance to the curve = distance to the two chords around this column (a plain
        // |dy| / sqrt(1 + slope^2) breaks steep flanks into dots)
        float dx = e / 0.6 * 2.0 * asp;
        vec2 q = vec2(0.0, p.y);
        float tL = pow(glow(min(segd(q, vec2(-dx, y0 + wa.r), vec2(0.0, y0 + w0.r)),
                                segd(q, vec2(0.0, y0 + w0.r), vec2(dx, y0 + wb.r))), lw), 1.5);
        float tR = pow(glow(min(segd(q, vec2(-dx, -y0 - wa.g), vec2(0.0, -y0 - w0.g)),
                                segd(q, vec2(0.0, -y0 - w0.g), vec2(dx, -y0 - wb.g))), lw), 1.5);
        fresh += (hue3(hue) * tL + hue3(hue + 0.33) * tR) * 2.4 * (1.0 - u_drop);
        fresh += vec3(0.5) * (sq(sq(tL)) + sq(sq(tR))) * (1.0 - u_drop);            // white-hot core
    }

    // drop: Lissajous figure. The phase drift turns it over like a knot in 3D, the live waveform
    // rides on its radius (tapered to zero at the seam so the loop stays closed).
    if (u_drop > 0.001 && dot(p, p) < 1.7){
        const int NS = 128;
        float sel = hash11(u_seed * 977.0 + 11.0);
        vec2 ab = sel < 0.25 ? vec2(1.0, 2.0) : sel < 0.5 ? vec2(2.0, 3.0) : sel < 0.75 ? vec2(3.0, 4.0) : vec2(3.0, 5.0);
        mat2 R = rot(0.12 * u_flow + 0.25 * u_kick_acc);
        float ph = 0.35 * u_flow, sc = 0.60 * (1.0 + 0.12 * u_kick + 0.10 * u_bass), dX = 1e3, tb = 0.0;
        vec2 a = vec2(0.0);
        for (int j = 0; j <= NS; j++){
            float t = float(j) / float(NS), th = TAU * t;
            float w = dot(wsm(0.2 + 0.6 * t), vec2(0.5)) * sin(PI * t);
            vec2 b = R * vec2(sin(ab.x * th + ph), sin(ab.y * th)) * sc * (1.0 + 0.9 * w);
            if (j > 0){
                float d = segd(p, a, b);
                if (d < dX){ dX = d; tb = t; }
            }
            a = b;
        }
        float tX = pow(glow(dX, lw), 1.5);
        fresh += (hue3(hue + 0.33 * tb) * tX * 2.4 + vec3(0.5) * sq(sq(tX))) * u_drop;
    }
    fresh *= 1.0 + 0.8 * u_kick;
    fresh += C_HOT * pow(glow(length(p) - 1.7 * (1.0 - u_impact), 0.006), 1.5) * u_impact * 3.0;   // impact ring

    vec3 c = max(old, fresh);

    // graticule and background: display only, together they stay below KILL
    vec2 g = abs(fract(p / 0.25 + 0.5) - 0.5) * 0.25;               // distance to the nearest grid line
    vec2 tk = abs(fract(p / 0.05 + 0.5) - 0.5) * 0.05;              // ... and to the nearest tick
    float grat = 0.5 * smoothstep(1.5 * px, 0.5 * px, min(g.x, g.y))
               + smoothstep(1.5 * px, 0.5 * px, min(abs(p.x), abs(p.y)))
               + smoothstep(1.5 * px, 0.5 * px, tk.x) * step(abs(p.y), 0.012)
               + smoothstep(1.5 * px, 0.5 * px, tk.y) * step(abs(p.x), 0.012);
    float cmax = max(C_LOW.r, max(C_LOW.g, C_LOW.b)) + 1e-3, bmax = max(C_BG.r, max(C_BG.g, C_BG.b)) + 1e-3;
    c += C_LOW / cmax * 0.006 * min(grat, 1.0) + C_BG / bmax * 0.002;

    return vec4(c, 1.0);
}
