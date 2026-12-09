/* meta
{"title": "Ribbons", "family": "spectrum", "roles": ["main"], "energy": 1, "mood": [0.35, 0.70], "demo_palette": "rose",
 "affinity": ["feather", "weightless", "velvet", "little", "unspoken", "while"],
 "post": {"bloom": 1.0, "threshold": 0.8}}
*/
// ribbons -- silk ribbons of light, each a bundle of parallel strands, like a long exposure.
// One spectrum band per ribbon. A ribbon's width follows the sine of a slow twist, so its
// strands pinch together where it turns edge-on and its two faces take different colours.
// u_seed: ribbon count and every ribbon's path.

float sq(float x){ return x * x; }

vec3 ribbon(vec2 p, float x01, int k, float nr, float px){
    float fk = float(k), dk = fk / (nr - 1.0);                     // 0 = back .. 1 = front
    vec3 h = hash23(vec2(fk * 7.0 + 3.0, floor(u_seed * 1000.0)));
    float band = pow(spec((fk + 0.5) / nr * 0.8), 1.2);
    float t = u_flow * mix(0.5, 1.0, dk);                          // back ribbons drift slower: parallax
    float x = p.x * mix(0.8, 1.0, dk);
    float spread = (0.55 + 0.25 * u_drop) * (1.0 - 0.6 * u_build); // gather while a drop builds, fan out when it lands

    // centre line: two slow sines and a little noise
    float c = (h.x - 0.5) * 1.1 * spread
            + 0.16 * sin(0.9 * x + 0.23 * t + TAU * h.y) + 0.09 * sin(2.1 * x - 0.31 * t + TAU * h.z)
            + 0.22 * (fbm(vec2(0.5 * x + 9.0 * fk, 0.06 * t)) - 0.5);
    // during a drop the live waveform rides on it. Only the middle 8 ms of the window, 3 taps:
    // the whole 43 ms across the screen is hair, this is a plucked string.
    float xw = 0.5 + (x01 - 0.5) * 0.18;
    vec2 wv = 0.25 * wave(xw - 0.004) + 0.5 * wave(xw) + 0.25 * wave(xw + 0.004);
    c += (k % 2 == 0 ? wv.r : wv.g) * 0.07 * u_drop * (0.5 + 0.5 * dk);

    // half width: the twist takes it through zero, the band opens it up
    float tw = sin(0.7 * x - 0.17 * t + TAU * h.z + 2.0 * (fbm(vec2(0.3 * x - 4.0 * fk, 0.04 * t + 5.0)) - 0.5));
    float w = (0.040 + 0.085 * band) * mix(0.6, 1.0, dk) * (1.0 + 0.2 * u_drop) * max(abs(tw), 0.05);
    float s = (p.y - c) / w;                                       // -1 .. 1 across the ribbon
    float soft = px * mix(4.0, 1.0, dk);                           // back ribbons are out of focus
    float inside = smoothstep(1.0 + soft / w, 1.0 - soft / w, abs(s));
    if (inside <= 0.0 && abs(s) > 1.5) return vec3(0.0);

    // strands: M parallel light trails, a few bright, most faint
    float M = 9.0 + floor(6.0 * h.y);
    float m = (0.5 * s + 0.5) * M;
    float sb = hash11(floor(m) + 31.0 * fk + 7.0);
    float ds = abs(fract(m) - 0.5) * 2.0 * w / M;                  // distance to the strand, p units
    float strand = smoothstep(0.0012 + soft, max(0.0012 - soft, 0.0), ds) * (0.15 + 0.85 * sb * sb);
    float edge = smoothstep(0.0016 + soft, max(0.0016 - soft, 0.0), (1.0 - abs(s)) * w);

    // two faces, two tones; a sheen runs across the width
    float face = smoothstep(-0.15, 0.15, tw);
    vec3 fc = mix(mix(C_LOW, C_MID, 0.5 * s + 0.5) * 0.6, mix(C_MID, C_HI, 0.5 * s + 0.5), face);
    float body = mix(0.04, 0.22, 0.5 * s + 0.5);
    float glint = sq(sq(1.0 - max(abs(tw), 0.05)));                // light piles up where the ribbon pinches

    // kick: a wave of light runs along the ribbon, alternate ribbons in opposite directions
    float dir = k % 2 == 0 ? 1.0 : -1.0;
    float boost = exp(-sq((p.x - dir * (-2.2 + 4.4 * (1.0 - u_kick))) / 0.30)) * u_kick;

    // Ribbons add up where they cross, so each one stays well under 1: crossings glow, not clip.
    // a ribbon spans the whole frame, so its band may swell it and lift it but not switch it on and off
    float I = mix(0.35, 1.0, dk) * (0.45 + 0.7 * band) * (0.75 + 0.35 * u_energy) * (1.0 + 1.5 * u_impact);
    vec3 col = fc * (body + 0.6 * strand) * inside * (1.0 + 1.5 * glint) * (1.0 + 1.0 * boost);
    col += mix(fc, C_HOT, 0.25 + 0.6 * boost) * edge * (1.1 + 1.2 * boost);
    return col * I;
}

// soft out-of-focus motes drifting through the foreground
float motes(vec2 p, float scale, float t){
    p = p * scale + vec2(0.3 * t, 0.1 * sin(0.2 * t));
    vec2 i = floor(p), f = p - i;
    vec3 h = hash23(i);
    if (h.z < 0.6) return 0.0;
    float d = length(f - (0.25 + 0.5 * h.xy)), r = 0.03 + 0.07 * h.x;
    return exp(-d * d / (r * r)) * (0.5 + 0.5 * sin(u_time * (0.5 + h.y) + TAU * h.x));
}

vec4 scene(vec2 p, vec2 uv){
    float px = 2.0 / u_res.y;
    float nr = floor(mix(5.0, 7.99, hash11(u_seed * 977.0)));
    vec3 col = C_BG * (0.18 + 0.25 * exp(-2.5 * p.y * p.y));       // faint band of light where the ribbons live
    col += vec3(stars(p + vec2(0.01 * u_flow, 0.0) + 4.0, 10.0)) * 0.5;
    for (int k = 0; k < int(nr); k++) col += ribbon(p, uv.x, k, nr, px);
    col += mix(C_HI, C_HOT, 0.5) * (0.12 * motes(p, 3.0, 0.15 * u_flow) + 0.08 * motes(p + 7.0, 6.0, 0.25 * u_flow))
         * (0.6 + 0.8 * u_high);
    return vec4(col, 1.0);
}
