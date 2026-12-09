/* meta
{"title": "Tunnel", "family": "geometry", "roles": ["main", "drop"], "energy": 3, "demo_palette": "static",
 "affinity": ["break", "unstoppable", "subharmonic", "gravity", "beyond", "deep"],
 "post": {"bloom": 1.0, "threshold": 0.8}}
*/
// tunnel -- flight down a curving neon tunnel. Every rib replays the bass as it was a moment
// ago (further away = older), so each kick is a wave of light racing away from you.
// u_seed picks the cross-section (round / hexagon / octagon / square) and the strip count.

const float RS = 2.6;        // rib spacing
const float RIBS = 22.0;     // ribs that span the 4.27 s of spectrum history
const float RIB_H = 0.16;    // how far a rib stands out from the wall
const float RIB_W = 0.07;    // half its thickness along the tunnel
const float LW = 0.032;      // half-width of the light band on its inner face
const float FAR = 64.0;
const float FOG = 0.05;

float gN, gNS, gTw, gR;      // polygon sides (0 = round), strips, twist per unit, radius

vec2 path(float z){
    return vec2(1.2 * sin(0.050 * z) + 0.45 * sin(0.127 * z + 1.3),
                0.9 * cos(0.041 * z + 0.6) + 0.35 * sin(0.113 * z));
}

// "radius" of q in the cross-section's own metric: gR minus this is the distance to the wall
float sect(vec2 q, float z){
    if (gN < 0.5) return length(q);
    float s = TAU / gN, a = atan(q.y, q.x + 1e-6) + gTw * z;
    a = mod(a + 0.5 * s, s) - 0.5 * s;
    return length(q) * cos(a);
}

float map(vec3 p, out float sh, out float zc){
    sh = sect(p.xy - path(p.z), p.z);
    zc = (fract(p.z / RS + 0.5) - 0.5) * RS;                    // z relative to the nearest rib
    return min(gR - sh, max(gR - RIB_H - sh, abs(zc) - RIB_W));
}

vec3 normal(vec3 p, float e){
    float a, b;
    vec2 k = vec2(e, -e);
    return normalize(k.xyy * map(p + k.xyy, a, b) + k.yyx * map(p + k.yyx, a, b)
                   + k.yxy * map(p + k.yxy, a, b) + k.xxx * map(p + k.xxx, a, b));
}

// colour * brightness of rib k. Ribs ahead replay the spectrum history.
// react: how hard the light follows the bass. 1 for the neon tube itself (a thin line may
// snap), less for what the tube lights up (fog glow, wall reflections): those fill the frame,
// and a frame that pumps on every kick is a strobe (see "flash" in preview qa).
vec3 ribLight(float k, float z0, float react){
    float n = k - z0 / RS, age = sat(n / RIBS);
    float lo = specAt(0.09, age), mi = specAt(0.5, age);
    // ribs cycle through the saturated stops only: the pale accent as a base colour reads as plain white
    vec3 cs[3] = vec3[3](C_MID, C_HI, C_LOW * 1.6 + C_MID * 0.15);
    float ci = fract(0.09 * k + u_seed) * 3.0;
    vec3 c = mix(cs[int(ci)], cs[(int(ci) + 1) % 3], smoothstep(0.0, 1.0, fract(ci)));
    c = mix(c, C_HOT, 0.45 * u_drop * lo * react);
    float steady = 0.55 + 0.45 * u_energy;                         // what the rib gives without any kick
    c = c * mix(steady, 0.22 + 1.9 * pow(lo, 1.6) + 0.5 * mi, react) * (1.0 - 0.5 * u_build)
      + C_HOT * 2.5 * u_impact * exp(-0.12 * max(n, 0.0));
    // a rib fades out over its last two spacings: at full brightness it would sweep the whole
    // frame every time one passes the lens, several times a second
    return c * smoothstep(0.1, 1.6, n);
}

vec4 scene(vec2 p, vec2 uv){
    float h1 = hash11(u_seed * 977.0 + 11.0), h2 = hash11(u_seed * 977.0 + 23.0), h3 = hash11(u_seed * 977.0 + 37.0);
    gN = h1 < 0.40 ? 0.0 : (h1 < 0.70 ? 6.0 : (h1 < 0.88 ? 8.0 : 4.0));
    gNS = gN < 0.5 ? 4.0 + 2.0 * floor(3.0 * h2) : gN;
    gTw = gN < 0.5 ? 0.0 : (h3 - 0.5) * 0.10;
    gR = 1.35 * (1.0 - 0.16 * u_build) * (1.0 + 0.03 * u_bass);      // the build squeezes the tunnel

    float z0 = 4.2 * u_flow + 0.6 * u_kick_acc;                      // every kick is a small lurch forward
    vec3 ro = vec3(path(z0), z0), ta = vec3(path(z0 + 4.0), z0 + 4.0);
    float roll = 0.3 * sin(0.031 * z0) + 0.35 * u_drop * sin(0.9 * u_time);
    vec3 rd = ray(p, ro, ta, roll, mix(1.05, 0.78, u_drop));        // the drop opens the lens: hyperspeed

    // fog is black up close and a soft glow far away: there is light at the end of the tunnel
    vec3 fogN = C_BG * 0.3;
    vec3 fogF = C_BG * 0.5 + C_LOW * 0.30 * (0.5 + 0.5 * u_energy) + C_MID * 0.12 * u_drop;

    vec3 gl = vec3(0.0);
    float t = 0.03 + 0.25 * ign(gl_FragCoord.xy), sh = 0.0, zc = 0.0;
    bool hit = false;
    for (int i = 0; i < 80; i++){
        vec3 pos = ro + rd * t;
        float d = map(pos, sh, zc);
        if (d < 0.0012 * t + 0.0004){ hit = true; break; }
        // light scattered in the fog around the nearest rib's light band
        float dl = length(vec2(max(abs(zc) - LW, 0.0), sh - (gR - RIB_H)));
        float stp = max(0.85 * d, 0.03);
        gl += ribLight(floor(pos.z / RS + 0.5), z0, 0.3) * stp * exp(-FOG * t) / (1.0 + 110.0 * dl * dl);
        t += stp;
        if (t > FAR) break;
    }

    vec3 col = fogF;
    if (hit){
        vec3 pos = ro + rd * t;
        vec3 n = normal(pos, 0.002 + 0.001 * t);
        vec2 q = pos.xy - path(pos.z);
        float ang = atan(q.y, q.x + 1e-6) + gTw * pos.z, len = length(q);

        // Walls are almost black and glossy. Each rib further down the tunnel leaves a streak of
        // reflected light running back toward the eye, like street lights on a wet road.
        float kf = floor(pos.z / RS);
        vec3 refl = vec3(0.0);
        for (int j = 0; j < 6; j++){                                             // long streaks: the wall is lit evenly, it does not blink as ribs go by
            float dzk = (kf + float(j)) * RS - pos.z;
            refl += ribLight(kf + float(j), z0, 0.3) * (dzk > 0.0 ? exp(-0.45 * dzk) : exp(3.0 * dzk)) * 0.75;
        }
        vec2 pan = vec2(ang / TAU * gNS * 2.0, pos.z / (0.5 * RS));              // panel coordinates
        float gloss = 0.35 + 0.65 * hash21(floor(pan) + 7.0);
        float brushed = 0.65 + 0.35 * vnoise(vec2(ang * 14.0, pos.z * 0.6));
        vec2 pe = min(fract(pan), 1.0 - fract(pan)) * vec2(TAU / (2.0 * gNS) * len, 0.5 * RS);
        float seam = smoothstep(0.0, 0.015, min(pe.x, pe.y));                    // thin dark joints
        float fr = pow(1.0 - sat(dot(n, -rd)), 3.0);
        col = C_BG * 0.12 + refl * (0.10 + 0.9 * fr) * gloss * brushed * (0.4 + 0.6 * seam);

        // light strips along the wall, dashed between ribs; the drop fuses them into streaks
        // and lights a second set between them
        float sn = ang / TAU * gNS;
        float sa = (fract(sn + 0.5) - 0.5) * (TAU / gNS) * len, sb = (fract(sn) - 0.5) * (TAU / gNS) * len;
        float dash = mix(smoothstep(0.0, 0.08, 0.30 - abs(fract(pos.z / RS) - 0.5)), 1.0, u_drop);
        float onWall = step(gR - 0.05, sh);
        vec3 sc = mix(C_HI, C_HOT, 0.6 * u_hit) * (0.8 + 0.9 * u_high + 1.2 * u_drop) * (1.0 - 0.5 * u_build);
        col += sc * onWall * dash * (smoothstep(0.028, 0.012, abs(sa)) + 0.10 * gloss * exp(-14.0 * abs(sa)))
             + sc * onWall * u_drop * (smoothstep(0.020, 0.008, abs(sb)) + 0.10 * gloss * exp(-14.0 * abs(sb)));

        // the light band on the rib's inner face: the hero
        float band = smoothstep(LW + 0.010, LW, abs(zc)) * smoothstep(0.03, 0.005, abs(sh - (gR - RIB_H)));
        vec3 e = ribLight(floor(pos.z / RS + 0.5), z0, 1.0);
        float core = smoothstep(0.7 * LW, 0.0, abs(zc));                         // neon tube: coloured glass, white-hot core
        col = mix(col, e * (1.8 + 1.2 * core) + vec3(0.6 * core) * luma(e), band);

        col = mix(mix(fogN, fogF, smoothstep(6.0, 50.0, t)), col, exp(-FOG * t));
    }
    col += gl * 0.30;

    return vec4(col, 1.0);
}
