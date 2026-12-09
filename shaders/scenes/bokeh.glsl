/* meta
{"title": "Bokeh", "family": "city", "roles": ["main"], "energy": 1, "mood": [0.28, 0.70], "demo_palette": "sunset",
 "affinity": ["light", "lights"],
 "cover": "world", "disc": [0.0, 0.02, 0.33], "rings": ["none"],
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.0, "rim": 0.0},
 "post": {"bloom": 1.1, "threshold": 0.7, "vignette": 0.5}}
*/
// bokeh -- bubbles of light: a night full of lights through a lens that is far out of focus, and
// the album cover behind them, filling the frame's height (no disc, no ring). The cover stays
// sharp enough to read, a touch softer when the song is loud; the bubbles float in front of it
// and each takes its colour from the spot of the cover it floats over.
//
// The music is in the bubbles themselves, not in bars or lines. Size is pitch: the few huge near
// bubbles are the bass, the middle ones the mids, the swarm of small far ones the highs. A bubble
// sleeps dim until its own band sounds, then it swells and lights up and fades over a quarter
// second, and its rim flashes hot at the moment it is struck. Every kick also runs outward
// through the whole field as a ring of light (the bass reaches a bubble later the farther from
// the middle it floats). Loud passages wake more bubbles; the build pulls focus until they are
// nearly points, and the drop throws it back out.

#define PX (2.0 / u_res.y)
float g_focus;                                   // how far out of focus the lights are this frame (scales every radius)
float g_lit;                                     // cover exposure for the bubbles (art_gain)

vec2 coverUV(vec2 p){ return p / 2.3 + 0.5; }    // the cover spans a little more than the frame's height, centred

// A band's level with a memory: up at once, down over about a quarter second. That makes a note a
// pulse of light instead of a flicker. age: how long ago, as a share of the 4.27 s history.
float held(float f, float age){
    return max(max(specAt(f, age), 0.76 * specAt(f, age + 0.014)), max(0.54 * specAt(f, age + 0.032), 0.32 * specAt(f, age + 0.055)));
}

// One depth of bubbles: a jittered grid, 3x3 neighbour search so a bubble may overlap cells.
//   L     : layer id                      drift : this depth's travel (parallax)
//   cells : cells per unit of p           rad   : typical radius, p units (stays under one cell)
//   soft  : edge softness, share of the radius                dens : share of cells that hold a bubble
//   band  : half height of the belt the bubbles gather in (large = everywhere)
//   f0, f1: the slice of the spectrum this depth listens to
vec3 bubbles(vec2 p, float L, vec2 drift, float cells, float rad, float soft, float dens, float band, float f0, float f1){
    vec2 g = (p + drift) * cells, id0 = floor(g);
    vec3 acc = vec3(0.0);
    for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++){
        vec2 id = id0 + vec2(float(i), float(j));
        vec3 h = hash23(id + 37.0 * L + floor(u_seed * 1000.0)), k = hash23(id + 37.0 * L + 511.0);
        // it floats: a slow wander of its own on top of the depth's drift
        vec2 wob = 0.11 * vec2(sin(u_time * (0.10 + 0.20 * k.y) + TAU * k.z), cos(u_time * (0.08 + 0.17 * k.z) + TAU * k.y));
        vec2 c = (id + 0.14 + 0.72 * h.xy + wob) / cells - drift;
        float by = (c.y + 0.03) / band;
        float dn = dens * mix(0.40, 1.0, exp(-by * by));                         // a loose belt across the middle, thinner above and below
        float vis = 1.0 - smoothstep(dn - 0.10, dn, h.z);                        // it fades in and out as the passage gets louder: no popping
        if (vis <= 0.0) continue;
        float r0 = rad * (0.55 + 0.75 * k.x) * g_focus, d = length(p - c);
        if (d > 1.36 * r0) continue;                                             // further than it can ever swell

        float f = mix(f0, f1, k.y), far = length(c);
        float a = held(f, 0.0);                                                  // its own band
        float on = max(spec(f) - specAt(f, 0.020), 0.0);                         // struck this instant
        float beat = held(0.07, 0.010 + 0.034 * far);                            // the kick, arriving later the farther out it floats
        beat *= beat * (0.30 + 0.70 * u_big);                                    // a ring only as strong as the moment is big
        float r = r0 * (1.0 + 0.22 * a + 0.10 * beat), x = d / r;
        if (x >= 1.0) continue;
        float aa = max(soft, 1.5 * PX / r);
        float m = 1.0 - smoothstep(1.0 - aa, 1.0, x);
        vec2 c2 = c - c / max(far, 1e-3) * r * 0.6 * smoothstep(0.8, 2.0, far);  // cat's eye: the lens barrel clips the discs toward the corners
        m *= 1.0 - smoothstep(1.0 - aa, 1.0, length(p - c2) / r);
        float rim = smoothstep(0.60, 0.97, x);
        float prof = 0.52 + 0.48 * rim + 0.07 * smoothstep(0.08, 0.0, abs(x - 0.55));   // dim core, brighter rim, a faint onion ring

        // the colour is the cover's at this spot, at a set brightness; brighter where the cover is
        vec3 ac = art_soft(coverUV(c), 3.6);
        float al = luma(ac), lit = sat(al * g_lit);
        vec3 tint = mix(palc(0.15 + 0.7 * k.z), ac / max(al, 0.03) * 0.42, 0.75 * u_has_art);
        tint = mix(tint, C_HOT, 0.55 * step(0.80, h.x));                         // a few warm whites
        float I = (0.055 + 1.30 * pow(a, 1.5) + 0.38 * beat) * (0.55 + 0.75 * k.z) * mix(1.0, 0.50 + 1.0 * lit, u_has_art);
        acc += (tint * prof * I + mix(tint, C_HOT, 0.7) * rim * on * 1.6) * m * vis;
        acc += C_HOT * step(0.72, k.z) * u_hit * glow(d, 0.004 + 0.02 * r) * 0.45 * vis;   // a hit puts a glint in a few of them
    }
    return acc;
}

vec4 scene(vec2 p, vec2 uv){
    // rack focus: the build pulls every bubble toward a point, the impact throws focus back out
    g_focus = (1.0 - 0.60 * u_build) * (1.0 + 0.05 * u_kick * (0.3 + 0.7 * u_big) + 0.30 * u_impact) * (1.0 + 0.10 * (1.0 - u_energy));
    g_lit = art_gain(0.30);
    float e = smoothstep(0.08, 0.7, u_energy), D = u_drop, fl = u_flow;
    float gain = mix(1.0, 1.0 / (g_focus * g_focus), 0.30);                      // pulled toward points, the same light is brighter

    // night air: dark, a little light hanging across the middle
    vec3 col = C_BG * (0.10 + 0.10 * exp(-3.0 * abs(p.y + 0.03))) + C_LOW * 0.05 * exp(-5.0 * abs(p.y + 0.03)) * (0.4 + e);
    // the cover behind everything: readable, a touch softer and dimmer when it is loud
    float pale = smoothstep(0.14, 0.34, art_mean());                             // a pale cover is held down a little
    col += art_cap(art_soft(coverUV(p), -0.6 + 0.9 * e + 0.3 * D) * art_gain(0.085), 0.26 - 0.06 * pale)
         * (1.0 - 0.35 * e + 0.25 * u_level) * smoothstep(1.10, 0.45, abs(p.x));

    vec3 l = vec3(0.0);
    //              layer  drift                          cells  radius  soft  density                       belt   band
    l += bubbles(p, 0.0, vec2(0.006, -0.004) * fl + 3.1,   5.0,  0.024, 0.40, 0.50 + 0.25 * e + 0.15 * D,   0.42, 0.46, 0.80) * 1.25;   // far: a swarm of small ones, the highs
    l += bubbles(p, 1.0, vec2(-0.011, -0.007) * fl + 7.7,  2.7,  0.066, 0.16, 0.52 + 0.22 * e + 0.15 * D,   0.50, 0.24, 0.52) * 0.62;   // the mids
    l += bubbles(p, 2.0, vec2(0.017, -0.011) * fl + 1.9,   1.55, 0.130, 0.14, 0.50 + 0.20 * e + 0.15 * D,   0.70, 0.10, 0.28) * 0.36;   // low mids
    l += bubbles(p, 3.0, vec2(-0.026, -0.016) * fl + 5.3,  0.90, 0.250, 0.30, 0.46 + 0.14 * e + 0.20 * D,   9.0,  0.03, 0.11) * 0.15;   // near: few, huge, soft, the bass
    l += bubbles(p, 4.0, vec2(0.15, -0.02) * fl + 9.1,     0.60, 0.420, 0.45, 0.50,                         9.0,  0.03, 0.09) * 0.09 * D;   // the drop: huge soft ones sweep past
    col += l * gain * (0.85 + 0.30 * e);
    // the song's clock: one real soap bubble among the lights, in focus, drifts once across the
    // frame, left to right: a thin wall with colours running round it and a window reflected in it
    {
        vec2 bq = p - vec2(mix(-1.68, 1.68, progress()), -0.70 + 0.05 * sin(0.37 * u_time) + 0.02 * sin(0.9 * u_time + 1.3));
        float br = 0.036 * (1.0 + 0.03 * sin(1.3 * u_time)), x = length(bq) / br;
        if (x < 1.3){
            float wall = exp(-pow((x - 0.94) / 0.045, 2.0)) * smoothstep(1.05, 0.99, x);
            vec3 film = mix(mix(C_MID, C_HI, 0.5), C_HOT, 0.5 + 0.5 * sin(3.0 * atan(bq.y, bq.x) + 5.0 * x + 0.4 * u_time));
            vec2 hl = bq / br - vec2(-0.40, 0.44);
            col += film * wall * 0.85 + film * 0.045 * smoothstep(1.0, 0.9, x)
                 + C_HOT * exp(-dot(hl * vec2(1.0, 1.9), hl * vec2(1.0, 1.9)) / 0.020) * 0.75;
        }
    }
    return vec4(col, 0.0);                           // no disc in this world: the cover is the backdrop and the colour of the lights
}
