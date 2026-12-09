/* meta
{"title": "Vinyl", "family": "object", "roles": ["main", "drop"], "energy": 2, "mood": [0.50, 0.45], "demo_palette": "gold",
 "affinity": ["vinyl", "record"],
 "disc": [0.0, 0.0, 0.34], "rings": ["none", "scope"],
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.0, "rim": 0.6, "pulse": 0.4},
 "post": {"bloom": 0.9, "threshold": 0.8}}
*/
// vinyl -- a record seen from straight above, close up, and the album cover is its label. The
// music is in the grooves: radius is time (the label's edge is now, the rim four seconds ago),
// angle is frequency (bass at twelve o'clock, mirrored left and right). Where there is sound
// the grooves are pushed outward and light up, so every beat leaves the label as an arc and
// travels to the rim. Black vinyl with the bow-tie sheen of a lamp on the grooves.

#define PX (2.0 / u_res.y)
const float REC = 1.70;                         // the record's radius: only its left and right edges are in frame

float line2(float r, float r0){ return smoothstep(0.0025 + 2.0 / u_res.y, 0.0, abs(r - r0)); }
float chroma(vec3 c){ float mx = max(c.r, max(c.g, c.b)); return (mx - min(c.r, min(c.g, c.b))) / max(mx, 1e-3); }
float sdRBox(vec2 p, vec2 b, float r){ vec2 q = abs(p) - b + r; return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r; }

// the tonearm: headshell riding the groove at three o'clock, its tube leaving the frame top right
float arm(vec2 p, float bob){
    vec2 hp = rot(0.42) * (p - vec2(1.03, 0.035 + bob));
    return min(sdRBox(hp, vec2(0.085, 0.050), 0.012), sdSeg(p, vec2(1.09, 0.07 + bob), vec2(1.98, 0.64)) - 0.021);
}

vec4 scene(vec2 p, vec2 uv){
    vec2 d = p - u_disc.xy;
    float r = length(d), R = u_disc0, th = atan(d.x, d.y);          // th = 0 at twelve o'clock
    float G0 = 1.24 * R, G1 = REC - 0.05;                             // the grooves run from G0 to G1
    float f = abs(th) / PI, age = sat((r - G0) / (G1 - G0)) * 0.93;
    float e = smoothstep(0.08, 0.7, u_energy);
    float depth = (0.35 + 0.65 * e + 0.5 * u_drop) * (1.0 - 0.4 * u_build);

    // the music in the grooves
    // broad around (five wide bands, blended), sharp along: beats leave as arcs, they do not stand as spokes
    float bx = f * 4.0, bi = min(floor(bx), 3.0);
    float v = pow(mix(specAt(0.04 + 0.18 * bi, age), specAt(0.04 + 0.18 * (bi + 1.0), age), smoothstep(0.0, 1.0, bx - bi)), 1.8);
    float pulse = pow(specAt(0.07, age), 1.7);                        // every kick: a full ring leaving the label

    // the lamp on the grooves: two opposite wedges, thinner ones beside them, turning slowly
    float t0 = 0.9 + 0.035 * u_flow + 0.5 * sin(0.013 * u_flow + TAU * u_seed);
    float c1 = abs(cos(th - t0)), c2 = abs(cos(th - t0 - 0.55)), c3 = abs(cos(th - t0 + 1.9));
    float sheen = pow(c1, 26.0) + 0.30 * pow(c2, 70.0) + 0.18 * pow(c3, 50.0);
    // Colour is what makes a lit record glow. A pale cover has little, and at the same brightness its
    // record greys out like bare metal, so its lamp is dimmer and the vinyl stays black.
    float lamp = mix(0.42, 1.0, smoothstep(0.30, 0.80, chroma(mix(C_MID, C_HI, 0.5))));
    vec3 sheenC = mix(mix(C_MID, C_HI, pow(c1, 8.0)), C_HOT, 0.6 * pow(c1, 90.0)) * lamp;   // colour at the wedge's edge, paler in its core

    // grooves: fine lines, pushed outward where there is sound. Five gaps between the tracks.
    float pitch = 0.0078, gr = r - 0.018 * v * depth - 0.006 * pulse * depth;
    float lines = 0.5 + 0.5 * cos(TAU * gr / pitch);
    float fine = sat(pitch / (2.5 * PX) - 0.5);                       // too fine for this resolution: fade to their average
    float micro = mix(0.5, lines, fine);
    float gap = 0.0;
    for (int k = 0; k < 5; k++){
        float rk = G0 + (G1 - G0) * (float(k) + 0.6 + 0.5 * hash11(u_seed * 613.0 + float(k))) / 5.6;
        gap = max(gap, smoothstep(0.011, 0.004, abs(gr - rk)));
    }
    micro = mix(micro, 0.9, gap);

    float groove = step(G0, r) * step(r, G1);
    vec3 col = C_BG * 0.10 + C_LOW * 0.025;                           // black vinyl
    col += sheenC * sheen * (0.25 + 0.75 * micro) * (0.17 + 0.17 * e + 0.18 * u_drop) * (0.7 + 1.8 * v * depth);
    col += C_LOW * 0.05 * micro * groove;                             // the room in the grooves
    // sound: arcs of light in the grooves, brightest inside the sheen
    col += pal(0.45 + 0.45 * f) * lamp * v * depth * (0.20 + 0.80 * micro) * (0.16 + 1.1 * sheen) * groove;
    col += mix(C_MID, C_HI, 0.5) * lamp * pulse * depth * (0.3 + 0.7 * micro) * (0.07 + 0.5 * sheen) * groove;

    // dead wax between label and grooves: smooth, with the locked groove; and the raised rim
    if (r < G0){
        col = C_BG * 0.12 + sheenC * sheen * 0.30 + C_LOW * 0.03;
        col += C_HI * line2(r, 1.13 * R) * 0.25;
    }
    col += C_HI * smoothstep(0.006, 0.0, abs(r - (REC - 0.018))) * (0.10 + 0.5 * sheen);
    // beyond the record: the mat, and the record's shadow on it
    if (r > REC){
        col = C_BG * 0.07 + C_LOW * 0.02 * fbm(p * 40.0);
        col *= 0.45 + 0.55 * smoothstep(0.0, 0.05, r - REC);
    }

    // the tonearm, its shadow on the record, and the spark where the stylus rides
    float bob = 0.004 * (pulse - 0.3) * depth + 0.002 * sin(1.7 * u_time);
    float ad = arm(p, bob);
    col *= 1.0 - 0.5 * smoothstep(0.06, 0.0, arm(p + vec2(0.030, 0.035), bob));
    vec3 metal = C_BG * 0.22 + C_LOW * 0.10 + C_HI * 0.10 * smoothstep(0.0, 1.0, uv.y);
    col = mix(col, metal, smoothstep(PX, -PX, ad));
    col += C_HI * glow(ad, 0.0025) * 0.22;
    vec2 tip = vec2(0.955, -0.005 + bob);
    col += mix(C_HI, C_HOT, 0.6) * glow(length(p - tip), 0.008) * (0.35 + 1.2 * u_hit + 0.8 * u_kick + 0.8 * u_drop);
    return vec4(col, 1.0);
}
