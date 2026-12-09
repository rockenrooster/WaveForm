/* meta
{"title": "Kifs", "family": "geometry", "roles": ["main", "drop"], "energy": 3, "demo_palette": "royal",
 "affinity": ["infinite", "fragments", "aetheria", "unwavering", "shadow", "inside"],
 "post": {"bloom": 0.9, "threshold": 0.8}}
*/
// kifs -- flight through an endless fractal lattice (kaleidoscopic IFS).
// Level 0 is a frame of square beams with wide windows: the nave you fly down is always clear.
// Each further level folds, rotates and scales space and drills finer channels through the
// beams, which turns them into tracery. A row of lights hangs down the nave and replays the
// bass (a kick is a wave of light running ahead of you); more lights sit in the side junctions,
// each on its own band. u_seed picks the scale, the window sizes and the fold: straight (Menger
// like) or 45 degrees (diamond tracery). Any value is safe: carving only ever removes material.

const float CELL = 4.0;
const float FAR = 40.0;
const float FOG = 0.085;

float gW0, gW1, gS, gZ0;     // half-window of the frame, of the finer channels, scale per level, camera z
mat2  gR1, gR2;              // fold rotations
vec3  gOff;

float map(vec3 p){
    float d = -1e5, sc = 1.0, w = gW0;
    for (int i = 0; i < 3; i++){
        vec3 q = abs(mod(p + 2.0, 4.0) - 2.0);                                   // fold into one octant of one cell
        float ch = min(max(q.x, q.y), min(max(q.y, q.z), max(q.x, q.z))) - w;    // < 0 inside a channel
        d = max(d, -ch / sc);
        p = p * gS + gOff; sc *= gS; w = gW1;
        p.xy = gR1 * p.xy; p.yz = gR2 * p.yz;
    }
    return d;
}

// distance to the corner lines of the channels of levels 0 and 1: where the neon trim goes
vec2 edges(vec3 p){
    vec3 q = abs(mod(p + 2.0, 4.0) - 2.0);
    float e0 = min(length(q.xy - gW0), min(length(q.yz - gW0), length(q.xz - gW0)));
    p = p * gS + gOff;
    p.xy = gR1 * p.xy; p.yz = gR2 * p.yz;
    q = abs(mod(p + 2.0, 4.0) - 2.0);
    return vec2(e0, min(length(q.xy - gW1), min(length(q.yz - gW1), length(q.xz - gW1))) / gS);
}

// rgb * intensity (a = intensity) of the light at lattice point c
vec4 light(vec3 c){
    vec3 id = floor(c / CELL + 0.5);
    float quiet = 1.0 - 0.6 * u_build;
    if (abs(id.x) + abs(id.y) < 0.5){
        // nave lights: bass history by distance; each one fades out before the camera reaches it
        float dz = c.z - gZ0;
        // a steady floor under the bass: these lights fill the nave, so their swing is the frame's swing
        float I = (0.8 + 1.3 * pow(specAt(0.09, sat(dz / 36.0)), 1.6) + 2.0 * u_impact) * smoothstep(1.5, 5.0, dz);
        return vec4(mix(palc(0.13 * id.z + u_seed), C_HOT, 0.5 * u_drop) * I * quiet, I * quiet);
    }
    vec3 h = hash33(id + 17.0 + floor(u_seed * 1000.0));
    float thr = 0.85 - 0.45 * u_energy - 0.25 * u_drop;          // louder section = more lights switched on
    float I = smoothstep(thr - 0.06, thr + 0.06, h.x) * (0.25 + 2.2 * pow(spec(0.04 + 0.7 * h.y), 1.5)) * quiet;
    return vec4(palc(h.z + 0.02 * u_kick_acc) * I, I);
}

// light scattered toward the eye by fog around a point light, integrated exactly over
// [t0, t1] of the ray: no banding however long the march step is
float scatter(vec3 ro, vec3 rd, float t0, float t1, vec3 c){
    const float A = 6.0, B = 0.10;
    vec3 oc = c - ro;
    float tc = dot(oc, rd), k = sqrt(A * max(dot(oc, oc) - tc * tc, 0.0) + B), sa = sqrt(A);
    return (atan(sa * (t1 - tc) / k) - atan(sa * (t0 - tc) / k)) / (sa * k);
}

vec4 scene(vec2 p, vec2 uv){
    float sd = floor(u_seed * 1000.0);
    gS = mix(2.5, 3.0, hash11(sd + 1.0));
    gW0 = mix(1.15, 1.35, hash11(sd + 2.0)) + 0.25 * u_drop - 0.25 * u_build;   // the build closes in, the drop opens up
    gW1 = mix(0.42, 0.56, hash11(sd + 3.0));
    // the fold breathes: every kick nudges the phase of a slow, bounded swing
    float br = sin(0.13 * u_kick_acc + 0.05 * u_flow);
    gR1 = rot((hash11(sd + 4.0) < 0.5 ? 0.0 : 0.25 * PI) + 0.08 * br + 0.35 * u_drop);
    gR2 = rot(0.05 * cos(0.11 * u_kick_acc + 0.037 * u_flow) + 0.15 * u_drop);
    gOff = -2.0 * gS + 2.0 * floor(2.0 * vec3(hash11(sd + 6.0), hash11(sd + 7.0), hash11(sd + 8.0)));   // keeps the drilling centred on the beams

    gZ0 = 2.2 * u_flow + 0.35 * u_kick_acc;
    vec3 ro = vec3(0.30 * sin(0.21 * gZ0), 0.25 * cos(0.17 * gZ0), gZ0);
    vec3 ta = ro + vec3(0.6 * sin(0.11 * gZ0), 0.5 * sin(0.13 * gZ0 + 1.0), 3.0);
    vec3 rd = ray(p, ro, ta, 0.07 * gZ0, mix(1.0, 0.8, u_drop));

    vec3 fogc = C_BG * 0.4;
    vec3 gl = vec3(0.0);
    float t = 0.05 + 0.3 * ign(gl_FragCoord.xy);
    bool hit = false;
    for (int i = 0; i < 90; i++){
        vec3 pos = ro + rd * t;
        float d = map(pos);
        if (d < 0.0012 * t){ hit = true; break; }
        float stp = min(d, 1.0);
        vec3 c = floor((pos + 0.5 * stp * rd) / CELL + 0.5) * CELL;              // light nearest this step
        vec4 L = light(c);
        if (L.a > 0.0) gl += L.rgb * scatter(ro, rd, t, t + stp, c) * exp(-FOG * t);
        t += stp;
        if (t > FAR) break;
    }

    vec3 col = fogc;
    if (hit){
        vec3 pos = ro + rd * t;
        vec2 k = vec2(1.0, -1.0) * (0.0015 * t + 0.0008);
        vec3 n = normalize(k.xyy * map(pos + k.xyy) + k.yyx * map(pos + k.yyx)
                         + k.yxy * map(pos + k.yxy) + k.xxx * map(pos + k.xxx));
        float ao = sat(map(pos + n * 0.10) / 0.10) * sat(0.35 + 0.65 * map(pos + n * 0.5) / 0.5);

        // the eight lights around this point
        vec3 base = floor(pos / CELL) * CELL, lit = vec3(0.0), spc = vec3(0.0);
        for (int j = 0; j < 8; j++){
            vec3 c = base + CELL * vec3(float(j & 1), float((j >> 1) & 1), float((j >> 2) & 1));
            vec4 L = light(c);
            if (L.a <= 0.0) continue;
            vec3 lv = c - pos;
            float r2 = dot(lv, lv), att = 1.0 / (1.0 + 0.30 * r2);
            lv *= inversesqrt(r2);
            lit += L.rgb * att * (0.2 + 0.8 * max(dot(n, lv), 0.0));
            spc += L.rgb * att * pow(max(dot(n, normalize(lv - rd)), 0.0), 64.0);
        }
        float fr = pow(1.0 - sat(dot(n, -rd)), 4.0);
        col = ((vec3(0.035) + C_LOW * 0.22) * lit + spc * 0.6 + C_LOW * 0.12 * fr) * ao;

        // neon trim along the channel edges; the finer level fades out with distance (it would shimmer)
        vec2 ed = edges(pos);
        float g0 = glow(ed.x, 0.012) * 1.6, g1 = glow(ed.y, 0.006) * 1.0 * smoothstep(22.0, 8.0, t);
        vec3 trim = mix(C_MID * g0 + C_HI * g1, C_HI * g0 + C_HOT * g1, 0.8 * u_drop);   // the drop shifts every trim one stop hotter
        col += trim * (0.6 + 0.8 * u_level) * (1.0 + 0.6 * u_kick) * (1.0 - 0.6 * u_build);

        col = mix(fogc, col, exp(-FOG * t));
    }
    col += gl * 0.30;

    return vec4(col, 1.0);
}
