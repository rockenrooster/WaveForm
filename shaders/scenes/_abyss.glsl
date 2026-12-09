/* meta
{"title": "Abyss", "family": "nature", "roles": ["main"], "energy": 1, "mood": [0.15, 0.15], "demo_palette": "deepsea",
 "affinity": ["deep", "undertow", "abyss"],
 "disc": [0.0, 0.30, 0.26], "rings": ["wave", "dots", "scope"],
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.4},
 "post": {"bloom": 1.0, "threshold": 0.75}}
*/
// abyss -- under water, looking up. The album disc is the sun seen through the surface, inside
// the bright window of sky that the surface shows from below. Shafts of light fan down from it
// into the deep, one per band, bass straight down: the louder the band, the farther its shaft
// reaches. Jellyfish pulse on the kick, a manta glides through, snow drifts in the light.

#define PX (2.0 / u_res.y)

// light net on the underside of the surface
float caustic(vec2 q, float t){
    vec2 w = q + 0.35 * vec2(vnoise(q * 1.7 + t), vnoise(q * 1.7 + 9.0 - t));
    float n = abs(2.0 * vnoise(w * 3.1 + 0.6 * t) - 1.0);
    return pow(1.0 - n, 6.0);
}

// one jellyfish: translucent bell that contracts on the kick, ribs inside it, trailing tentacles
vec3 jelly(vec2 p, vec2 c, float s, float phase){
    float k = u_kick, sway = sin(0.7 * u_time + phase);
    vec2 q = (p - c) / s;
    q.x += 0.06 * sway * q.y;
    vec2 b = q / vec2(1.0 - 0.20 * k, 0.72 + 0.10 * k);                 // the bell squeezes in and stretches up
    float r = length(b), dome = smoothstep(1.0, 0.94, r) * step(-0.10, b.y);
    float edge = smoothstep(0.80, 1.0, r) * dome, ribs = pow(abs(cos(7.0 * atan(b.x, b.y + 0.4))), 12.0) * dome;
    vec3 col = C_MID * dome * (0.10 + 0.25 * edge + 0.10 * ribs) + C_HI * dome * edge * edge * 0.35;
    col += C_HI * exp(-18.0 * dot(b - vec2(0.0, 0.25), b - vec2(0.0, 0.25))) * 0.25;   // the glow at its heart
    for (int i = 0; i < 5; i++){                                         // tentacles
        float fi = float(i) - 2.0, x0 = 0.32 * fi * (1.0 - 0.2 * k);
        float len = 2.6 + 0.6 * hash11(fi + 9.0 + phase), ty = -q.y - 0.08;
        if (ty < 0.0 || ty > len) continue;
        float wx = x0 + 0.10 * sin(3.2 * ty - 1.6 * u_time + fi + phase) * ty + 0.05 * sin(7.0 * ty + 2.3 * u_time + 2.0 * fi);
        col += mix(C_MID, C_HI, 0.4) * exp(-pow((q.x - wx) / 0.035, 2.0)) * (1.0 - ty / len) * 0.30;
    }
    return col * (0.55 + 0.5 * u_energy + 1.2 * k + 0.8 * u_drop);
}

// a manta in silhouette: 1 inside it
float manta(vec2 p, vec2 c, float s, float flap){
    vec2 q = (p - c) / s;
    q.y -= flap * abs(q.x) * (0.35 - 0.25 * abs(q.x));                   // the wings beat
    float wing = abs(q.x) * 0.42 + abs(q.y) * (q.y > 0.0 ? 1.6 : 2.4) - 0.42 * (1.0 - 0.75 * smoothstep(0.0, 1.0, abs(q.x)));
    float tail = max(abs(q.y) - 0.012, max(q.x - 0.0, -q.x - 1.9));      // a thin tail trailing behind
    tail = max(abs(q.y + 0.0) - 0.010, abs(q.x + 1.1) - 0.75);
    return smoothstep(0.01, -0.01, min(wing, tail));
}

vec4 scene(vec2 p, vec2 uv){
    vec2 S = u_disc.xy, d = p - S;
    float r = length(d), R = u_disc.z, t = 0.08 * u_flow + 30.0 * u_seed;
    float e = smoothstep(0.08, 0.7, u_energy);

    // the water: lighter toward the surface, black toward the deep
    float up = sat(0.5 + 0.5 * p.y);
    vec3 col = C_BG * mix(0.06, 0.30, up) + C_LOW * mix(0.0, 0.16, up * up);

    // the surface from below. Inside the window (a wide arc around the sun) it is bright sky,
    // broken by ripples; beyond it the surface is a dark mirror with a faint net of light.
    float wy = 0.10 - 0.16 * p.x * p.x;                                  // the window's lower edge
    float inWin = smoothstep(-0.30, 0.22, p.y - wy);                     // a soft edge: the surface dims with distance, it is not a wall
    vec2 sq = vec2(d.x, d.y * 1.5);                                      // the surface leans away from us
    float rs = length(sq);
    float rings = sin(TAU * (3.0 * rs - u_kick_acc)) * exp(-1.6 * rs);   // every kick moves the rings out by one
    float net = caustic(sq * 2.2 + 0.02 * rings * sq / max(rs, 1e-3), t);
    vec3 sky = (C_LOW * 0.55 + C_MID * 0.45) * exp(-1.3 * rs) + C_HI * 0.55 * exp(-4.5 * max(rs - R, 0.0));
    sky *= 0.55 + 0.9 * net + 0.25 * rings * (0.4 + 0.6 * e);
    col = mix(col + C_MID * 0.05 * net * smoothstep(-0.5, 0.3, p.y), sky * (0.75 + 0.35 * e + 0.3 * u_drop), inWin);

    // shafts of light fanning down from the sun: one per band, bass straight down
    float psi = atan(d.x, -d.y);                                         // 0 = straight down
    float N = 13.0, cell = abs(psi) / 1.25 * N, id = floor(cell);
    float sh = 0.0;
    for (int k = 0; k < 2; k++){
        float i2 = id + float(k);
        vec3 h = hash23(vec2(i2, 5.0 + floor(u_seed * 100.0)));
        float f = sat((i2 + 0.5) / N) * 0.76 + 0.02;
        float amp = max(spec(f), 0.7 * specAt(f, 0.02));
        float dx = (cell - i2 - 0.5 - 0.3 * (h.x - 0.5)) / (0.14 + 0.20 * h.z);
        float reach = (0.30 + 1.55 * pow(amp, 0.9) * (0.5 + 0.5 * e) + 0.5 * u_drop) * (0.8 + 0.4 * h.y);
        float along = smoothstep(reach, 0.25 * reach, r - R) * smoothstep(0.0, 0.08, r - R);
        float shim = 0.6 + 0.8 * fbm(vec2(3.0 * i2 + 7.0, 3.0 * r - 0.9 * u_time - 0.5 * t));
        sh += exp(-dx * dx) * along * shim * (0.12 + 1.0 * pow(amp, 1.2));
    }
    sh *= smoothstep(1.35, 1.0, abs(psi)) * (1.0 - 0.75 * inWin);        // the fan is wide; the bright window hides it
    col += mix(C_MID, C_HI, 0.5 * exp(-1.5 * r)) * sh * (0.26 + 0.24 * e + 0.25 * u_drop) * (1.0 - 0.4 * u_build);

    // snow drifting in the water, bright where a shaft lights it
    float snow = stars(p * 0.9 + vec2(0.010 * u_flow, 0.018 * u_time), 9.0) + 0.7 * stars(p * 1.6 + vec2(4.0 - 0.006 * u_flow, 0.010 * u_time), 11.0);
    col += C_HI * snow * (0.10 + 0.9 * sh) * (1.0 - inWin);

    // bubbles rising in two columns, more of them when the highs are busy
    for (int k = 0; k < 2; k++){
        float bx = (k == 0 ? -0.78 : 0.92) + 0.03 * sin(2.0 * p.y + u_time + float(k));
        vec2 g = vec2((p.x - bx) / 0.07, (p.y - 0.11 * u_time * (1.0 + 0.3 * float(k))) / 0.11), gi = floor(g);
        vec3 h = hash23(gi + 40.0 * float(k));
        if (abs(gi.x) < 1.5 && h.z < 0.25 + 0.5 * u_high){
            float bd = length((g - gi - 0.2 - 0.6 * h.xy) * vec2(0.07, 0.11)), br = 0.006 + 0.012 * h.x;
            col += C_HI * (smoothstep(0.004, 0.0, abs(bd - br)) * 0.5 + glow(bd, br) * 0.08) * (1.0 - inWin) * smoothstep(-1.0, -0.6, p.y);
        }
    }

    // life: jellyfish at the sides, a manta crossing far off
    float T = u_time / 55.0 + 3.0 * u_seed, ph = fract(T), dirn = mod(floor(T), 2.0) < 0.5 ? 1.0 : -1.0;
    vec2 mc = vec2(dirn * mix(-2.3, 2.3, ph), -0.30 + 0.10 * sin(TAU * ph * 1.5));
    float mm = manta(vec2(dirn * (p.x - mc.x), p.y - mc.y), vec2(0.0), 0.30, sin(2.2 * u_time));
    col = mix(col, C_BG * 0.05 + C_LOW * 0.03, mm * 0.9);
    col += jelly(p, vec2(-1.28 + 0.05 * sin(0.21 * u_time), -0.10 + 0.14 * sin(0.13 * u_time + 1.0)), 0.16, 0.0);
    col += jelly(p, vec2(1.36 + 0.04 * sin(0.17 * u_time + 2.0), -0.42 + 0.12 * sin(0.11 * u_time)), 0.12, 2.0);
    col += jelly(p, vec2(0.92 + 0.05 * sin(0.19 * u_time + 4.0), 0.02 + 0.10 * sin(0.15 * u_time + 3.0)), 0.075, 4.0);

    // the seabed: a dark rise at the very bottom
    float bed = -0.86 + 0.10 * fbm(vec2(1.3 * p.x + 3.0 * u_seed, 0.0)) - 0.04 * abs(p.x);
    col = mix(col, C_BG * 0.035, smoothstep(0.012, -0.012, p.y - bed));
    return vec4(col, 1.0);
}
