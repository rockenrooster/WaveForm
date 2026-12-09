/* meta
{"title": "Stage", "family": "city", "roles": ["main", "drop"], "energy": 3, "mood": [0.92, 0.50], "demo_palette": "vapor",
 "affinity": ["stage", "festival"],
 "disc": [0.0, 0.16, 0.28], "rings": ["bars", "dots", "spikes", "wave"],
 "ring_fx": {"shade": 0.4, "rays": 0.4, "dust": 0.0, "shock": 0.5},
 "post": {"bloom": 1.0, "threshold": 0.75}}
*/
// stage -- a festival main stage at night, the album disc its round screen. The lights are the
// spectrum: a row of beams from the stage floor and one from the roof, each beam one band (bass
// in the middle), reaching as far as its band is loud. The fan of beams strikes a new pose every
// fourth kick. A crowd in silhouette bobs to the kick; the drop brings plumes and confetti.

#define PX (2.0 / u_res.y)
const float FLOOR = -0.42, ROOF = 0.66;

float held(float f){ return max(spec(f), max(0.72 * specAt(f, 0.018), 0.45 * specAt(f, 0.045))); }

// the angle from vertical that beam u (-1..1 across the row) takes in pose k
float pose(float k, float u, float i){
    float h = hash11(k * 7.0 + 3.0);
    if (h < 0.25) return 0.95 * u;                                   // a fan
    if (h < 0.50) return -0.70 * u;                                  // crossed
    if (h < 0.75) return 0.50 * (mod(i, 2.0) * 2.0 - 1.0);           // every other one left and right
    return 0.30 * u + 0.25 * sin(3.0 * u + k);                       // a slow wave
}

// a beam of light in haze from lamp o along dir: a thin cone, brightest at the lamp
float beam(vec2 p, vec2 o, vec2 dir, float len){
    vec2 v = p - o;
    float s = dot(v, dir);
    if (s < 0.0) return 0.0;
    float perp = v.x * dir.y - v.y * dir.x, w = 0.008 + 0.030 * s;
    return exp(-perp * perp / (w * w)) * (0.008 / w) * smoothstep(len, 0.35 * len, s);
}

// one row of the crowd: heads and shoulders, some hands in the air, each on their own phase of the kick
float crowd(vec2 p, float y0, float sc, float row){
    float cw = 2.6 * sc, id = floor(p.x / cw + 0.5);
    float m = 0.0;
    for (int k = -1; k <= 1; k++){
        float i2 = id + float(k);
        vec3 h = hash23(vec2(i2 + 100.0 * row, 3.0 + floor(u_seed * 50.0)));
        float bob = sc * (0.35 * u_kick * (0.4 + 0.6 * h.x) + 0.12 * sin(2.0 * u_time + TAU * h.y));
        vec2 c = vec2((i2 + 0.3 * (h.x - 0.5)) * cw, y0 + sc * 1.2 * (h.y - 0.5) + bob);
        vec2 q = p - c;
        float head = length(q) - sc, body = max(abs(q.x) - 1.35 * sc, q.y + 0.8 * sc) ;
        body = min(body, length(vec2(q.x, q.y + 1.9 * sc)) - 1.55 * sc);                 // shoulders
        float d = min(head, max(body, q.y + 0.6 * sc));
        if (h.z > 0.45){                                                                  // a hand in the air
            float side = h.z > 0.72 ? 1.0 : -1.0, lift = (2.6 + 1.2 * h.x + 0.6 * u_kick) * sc;
            vec2 hand = vec2(side * (1.2 + 0.5 * h.y) * sc, lift);
            d = min(d, sdSeg(q, vec2(side * 1.1 * sc, -0.9 * sc), hand) - 0.26 * sc);
            d = min(d, length(q - hand) - 0.36 * sc);
        }
        m = max(m, smoothstep(PX, -PX, d));
    }
    return max(m, smoothstep(PX, -PX, p.y - (y0 - 1.4 * sc)));                            // everything below is crowd
}

vec4 scene(vec2 p, vec2 uv){
    float e = smoothstep(0.08, 0.7, u_energy), t = 0.1 * u_flow;
    vec3 col = C_BG * (0.10 + 0.08 * sat(1.0 - p.y)) + C_LOW * 0.03;                      // night sky
    col += vec3(stars(p + 3.0, 9.0)) * 0.35 * smoothstep(0.2, 0.9, p.y);
    float haze = 0.55 + 0.9 * fbm(vec2(1.6 * p.x + 0.4 * t, 2.2 * p.y - 0.25 * t));       // smoke drifting over the stage
    col += C_LOW * 0.05 * haze * (0.4 + e) * smoothstep(1.0, -0.2, p.y);

    // the beams: ten from the floor reaching up, ten from the roof reaching down
    float ph = u_kick_acc / 4.0, pk = floor(ph), pw = smoothstep(0.0, 0.35, fract(ph));
    float squeeze = (1.0 - 0.75 * u_build) * (1.0 + 0.45 * u_impact);                     // the build closes the fan, the drop throws it open
    vec3 light = vec3(0.0);
    for (int i = 0; i < 10; i++){
        float fi = float(i), u = (fi - 4.5) / 4.5;
        float amp = held(abs(u) * 0.72 + 0.03);
        float len = (0.35 + 1.5 * pow(amp, 0.9)) * (0.6 + 0.4 * e + 0.3 * u_drop), I = 0.10 + 1.2 * pow(amp, 1.2);
        vec3 bc = mix(mod(fi, 2.0) < 0.5 ? C_MID : C_HI, C_HOT, 0.6 * smoothstep(0.6, 1.0, amp));
        float a = mix(pose(pk - 1.0, u, fi), pose(pk, u, fi), pw) * squeeze + 0.04 * sin(0.9 * u_time + fi);
        light += bc * beam(p, vec2(1.10 * u, FLOOR + 0.02), vec2(sin(a), cos(a)), len) * I;
        float b = mix(pose(pk + 10.0, u, fi), pose(pk + 11.0, u, fi), pw) * squeeze * 1.2 - 0.05 * sin(0.7 * u_time + fi);
        light += bc.zxy * 0.0 + bc * beam(p, vec2(1.18 * u, ROOF - 0.02), vec2(sin(b), -cos(b)), 0.8 * len) * I * 0.8;
    }
    col += light * haze * (0.55 + 0.45 * e) * (1.0 - 0.3 * u_build);

    // lasers on the hits: thin lines fanning from the booth
    for (int i = 0; i < 5; i++){
        float fi = float(i), a = (hash11(floor(u_hit_acc) * 5.0 + fi) - 0.5) * 2.4;
        vec2 dir = vec2(sin(a), cos(a)), v = p - vec2(0.0, FLOOR + 0.10);
        float s = dot(v, dir), perp = abs(v.x * dir.y - v.y * dir.x);
        col += mix(C_HI, C_HOT, 0.5) * smoothstep(1.5 * PX, 0.0, perp) * step(0.0, s) * exp(-0.8 * s) * u_hit * 0.9;
    }

    // the stage: roof truss, two towers with level meters, the floor, and the booth with its LED front
    float truss = max(abs(p.y - ROOF) - 0.022, abs(p.x) - 1.42);
    float lattice = step(0.5, fract(p.x * 14.0 + p.y * 14.0)) * step(0.5, fract(p.x * 14.0 - p.y * 14.0));
    float tower = max(abs(abs(p.x) - 1.34) - 0.055, max(p.y - ROOF - 0.03, FLOOR - 0.3 - p.y));
    float ring = abs(length(p - u_disc.xy) - 1.30 * u_disc0) - 0.012;                    // the truss circle the screen hangs in
    float st = min(min(truss, tower), ring);
    col = mix(col, C_BG * 0.05 + C_LOW * 0.03 * lattice, smoothstep(PX, -PX, st));
    // lamps on the truss and the truss circle
    float lampx = abs(fract(p.x * 4.4 + 0.5) - 0.5) / 4.4;
    col += C_HOT * glow(length(vec2(lampx, p.y - ROOF + 0.03)), 0.006) * step(abs(p.x), 1.3) * (0.25 + 0.8 * u_hit);
    float la = atan(p.x - u_disc.x, p.y - u_disc.y), lr = length(p - u_disc.xy) - 1.30 * u_disc0;
    col += mix(C_MID, C_HOT, u_kick) * glow(length(vec2((fract(la / TAU * 24.0) - 0.5) / 24.0 * TAU * 1.3 * u_disc0, lr)), 0.006) * (0.3 + 0.9 * u_kick);
    // level meters up the towers
    if (abs(abs(p.x) - 1.34) < 0.030 && p.y > FLOOR && p.y < ROOF - 0.06){
        float yy = (p.y - FLOOR) / (ROOF - 0.06 - FLOOR), seg = step(0.25, fract(yy * 22.0));
        float lv = p.x < 0.0 ? u_bass : u_mid * 0.6 + u_high * 0.6;
        col += pal(0.45 + 0.5 * yy) * seg * step(yy, 0.05 + 0.9 * lv) * 0.9;
    }
    // stage floor and booth
    col = mix(col, C_BG * 0.04, smoothstep(PX, -PX, p.y - FLOOR) * step(abs(p.x), 1.42));
    float booth = max(abs(p.x) - 0.36, abs(p.y - FLOOR - 0.045) - 0.050);
    col = mix(col, C_BG * 0.06, smoothstep(PX, -PX, booth));
    if (booth < 0.0){                                                                     // its front is an LED equalizer
        float bx = (p.x + 0.36) / 0.72, bi = floor(bx * 36.0), bf = abs(bi / 35.0 * 2.0 - 1.0);
        float amp = pow(spec(bf * 0.74 + 0.03), 1.2), yy = (p.y - FLOOR + 0.005) / 0.095;
        col += pal(0.5 + 0.5 * yy) * step(yy, 0.08 + 0.9 * amp) * step(0.18, fract(bx * 36.0)) * step(0.2, fract(yy * 9.0)) * 1.1;
    }
    // the DJ: head, shoulders, one arm up on the kick
    vec2 dj = p - vec2(0.0, FLOOR + 0.125);
    float dd = min(length(dj) - 0.022, max(abs(dj.x) - 0.040, abs(dj.y + 0.045) - 0.022));
    dd = min(dd, sdSeg(dj, vec2(0.035, -0.035), vec2(0.075, 0.010 + 0.035 * u_kick)) - 0.009);
    col = mix(col, C_BG * 0.03, smoothstep(PX, -PX, dd));

    // the drop: white plumes at the stage front, then confetti
    for (int i = 0; i < 4; i++){
        float px_ = (float(i) - 1.5) * 0.55, hgt = 0.9 * (1.0 - pow(1.0 - u_impact, 3.0)) + 0.4 * u_impact;
        float w = 0.035 + 0.05 * sat((p.y - FLOOR) / 0.9), dx = (p.x - px_ + 0.02 * sin(9.0 * p.y + 5.0 * u_time)) / w;
        col += (C_HOT + 0.3) * exp(-dx * dx) * smoothstep(FLOOR + hgt, FLOOR, p.y) * step(FLOOR, p.y) * u_impact * 1.4
             * (0.5 + 0.7 * fbm(vec2(8.0 * p.x, 5.0 * p.y - 3.0 * u_time)));
    }
    if (u_drop > 0.01){
        for (int L = 0; L < 2; L++){
            float fl = float(L), cs = 0.09 + 0.05 * fl;
            vec2 g = vec2(p.x + 0.03 * sin(3.0 * p.y + u_time + fl), p.y + (0.22 + 0.10 * fl) * u_time) / cs, gi = floor(g);
            vec3 h = hash23(gi + 50.0 * fl);
            if (h.z < 0.30){
                vec2 q = rot(TAU * h.x + (2.0 + 4.0 * h.y) * u_time) * ((g - gi - 0.5) * cs - (h.xy - 0.5) * 0.5 * cs);
                float flip = abs(cos((3.0 + 5.0 * h.x) * u_time + TAU * h.y));
                col += palc(h.y) * smoothstep(PX, -PX, max(abs(q.x) - 0.011, abs(q.y) - 0.005 * flip - 0.001)) * 0.8 * u_drop;
            }
        }
    }

    // the crowd, three rows deep, the front row lit from behind by the stage
    float c3 = crowd(p, -0.62, 0.020, 3.0), c2 = crowd(p, -0.76, 0.030, 2.0), c1 = crowd(p, -0.93, 0.045, 1.0);
    vec3 glowc = (C_MID * 0.10 + C_LOW * 0.08) * (0.5 + e + 0.8 * u_kick);
    col = mix(col, C_BG * 0.050 + glowc * 0.22, c3);
    col = mix(col, C_BG * 0.035 + glowc * 0.10, c2);
    col = mix(col, C_BG * 0.020 + glowc * 0.03, c1);
    return vec4(col, 1.0);
}
