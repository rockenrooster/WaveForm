/* meta
{"title": "Saturn", "family": "space", "roles": ["main"], "energy": 2, "mood": [0.45, 0.30], "demo_palette": "gold",
 "affinity": ["saturn", "ring", "rings"],
 "disc": [0.0, 0.02, 0.29], "rings": ["none"],
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.0, "rim": 0.0, "pulse": 0.5},
 "post": {"bloom": 0.9, "threshold": 0.8}}
*/
// saturn -- a ringed planet, and the planet is the album disc. The rings vibrate with the sound:
// every ringlet listens to one band (bass inside), kicks travel outward through them as waves
// of light, and the rings' edges are strings lifted out of the plane by the live waveform. The
// far arc goes behind the planet, the near arc passes in front of its lower part and hides it.
// A drum hit's ring runs out through the rings themselves, in their plane: one band of light per
// hard hit, from the planet to the outer edge. (The ring layer's round ring is off here: a circle
// on the screen cut across the tilted rings.)

#define PX (2.0 / u_res.y)
const float ASP = 0.50;                          // sine of our elevation above the ring plane
const float ROLL = 0.16;                         // the whole system leans a little

// Saturn's own structure at x = radius / planet radius: dim inner ring, bright main ring, the
// wide gap, outer ring with a narrow gap, one thin ringlet beyond.
float ringDensity(float x){
    float d = smoothstep(1.35, 1.42, x) * (1.0 - smoothstep(3.42, 3.46, x));
    d *= mix(0.35, 1.0, smoothstep(1.70, 1.78, x));
    d *= 1.0 - 0.92 * smoothstep(2.55, 2.60, x) * (1.0 - smoothstep(2.72, 2.77, x));
    d *= 1.0 - 0.70 * smoothstep(3.17, 3.19, x) * (1.0 - smoothstep(3.22, 3.24, x));
    return d + 0.5 * smoothstep(3.55, 3.57, x) * (1.0 - smoothstep(3.60, 3.62, x));
}

vec4 scene(vec2 p, vec2 uv){
    vec2 c = u_disc.xy, d = rot(ROLL) * (p - c);
    float R = u_disc0, sd = length(p - c) - u_disc.z;
    float e = smoothstep(0.08, 0.7, u_energy);
    vec2 pl = vec2(d.x, d.y / ASP);                                  // this pixel's place in the ring plane
    float rho = length(pl), x = 1.35 + (rho / R - 1.35) / 1.18, phi = atan(pl.y, pl.x);   // x: ring radius in Saturn's own proportions. phi: +90 degrees is the far side
    bool nearSide = pl.y < 0.0;

    // space
    vec3 col = C_BG * 0.10;
    vec2 sq = p * rot(0.003 * u_flow);
    float band = fbm(sq * rot(0.5) * vec2(0.6, 2.4) + 7.0 * u_seed);
    col += pal(0.25 + 0.3 * band) * 0.05 * smoothstep(0.45, 0.8, band);                     // a faint river of dust behind the stars
    col += vec3(stars(sq + 4.0, 7.0) + stars(sq * rot(0.7) + 11.0, 15.0)) * 0.8;

    // the planet's light: a bright limb on the lit side (upper left), a soft halo
    vec2 v = (p - c) / u_disc.z;
    float litSide = pow(sat(dot(normalize(v + 1e-5), normalize(vec2(-0.72, 0.70)))), 1.5);
    float out_ = max(sd, 0.0);
    col += C_HI * exp(-out_ / 0.016) * (0.25 + 0.9 * litSide) * (0.7 + 0.5 * e) + C_LOW * exp(-out_ / 0.22) * 0.10;

    // the rings
    float fw = max(fwidth(x), 1e-4), fo = max(fwidth(rho), 1e-4);
    float fine = mix(0.70, 0.35 + 0.90 * vnoise(vec2(x * 64.0, 3.0 + 9.0 * u_seed)), sat(1.0 - 22.0 * fw))
               * mix(0.85, 0.65 + 0.40 * vnoise(vec2(x * 230.0, 7.0)), sat(1.0 - 80.0 * fw));
    float dens = ringDensity(x) * fine;
    float fq = sat((x - 1.35) / 2.1);
    float lv = pow(spec(0.03 + 0.72 * fq), 1.3);                    // each ringlet listens to its band, bass inside
    float trav = pow(specAt(0.07, fq * 0.55), 1.6);                 // every kick travels outward through the rings
    vec3 rc = mix(mix(C_LOW * 1.2, C_MID, smoothstep(1.6, 2.2, x)), C_HI, 0.6 * smoothstep(2.2, 3.4, x));
    float hitL = hit_rings(fq);                                     // the drum hits: one band of light each, running out through the rings
    vec3 ring = (rc * (0.11 + 0.95 * lv * (0.3 + 0.7 * e) + 0.60 * trav * (0.25 + 0.75 * u_big)) * (1.0 + 0.30 * u_kick * (0.4 + 0.6 * u_big))   // every hit: the rings brighten a little
                 + mix(C_HI, C_HOT, 0.5) * 1.5 * hitL)
              * dens * (0.78 + 0.22 * cos(phi - 2.4));
    // the planet's shadow lies across the far arc, away from the light
    vec2 Ld = normalize(vec2(0.75, 0.66));
    float sh = smoothstep(1.02 * R, 0.88 * R, abs(pl.x * Ld.y - pl.y * Ld.x)) * smoothstep(0.0, 0.3 * R, dot(pl, Ld));
    ring *= 1.0 - 0.92 * sh;

    // the edges of the rings are strings: the live waveform lifts them out of the plane
    float win = 0.5 - 0.5 * cos(phi - 0.5 * PI);                    // no lift at the far centre, where the trace would not close
    vec2 wv = wave(fract((phi - 0.5 * PI) / TAU)) * win * R * (0.05 + 0.16 * u_level + 0.14 * u_drop) * (1.0 - 0.5 * u_build);
    float xa = 1.35 + (length(vec2(d.x, (d.y - 0.87 * wv.x) / ASP)) / R - 1.35) / 1.18, xb = 1.35 + (length(vec2(d.x, (d.y - 0.87 * wv.y) / ASP)) / R - 1.35) / 1.18;
    float fa = max(fwidth(xa), 1e-4);
    float strings = smoothstep(2.2, 0.6, abs(xa - 3.44) / fa) + 0.8 * smoothstep(2.2, 0.6, abs(xb - 2.57) / fa)
                  + 0.8 * smoothstep(2.2, 0.6, abs(xa - 2.75) / fa) + 0.7 * smoothstep(2.2, 0.6, abs(xb - 1.42) / fa);
    vec3 str = mix(C_HI, C_HOT, 0.5) * strings * (0.35 + 0.8 * u_level + 0.6 * u_drop) * (1.0 - 0.9 * sh);

    float ra = sat(dens * 0.75 + strings * 0.6);                    // how much the rings cover what is behind them
    float vis = 1.0;
    if (sd < 0.0){
        // On the planet. The far arc is behind it and hidden. The near arc is in front of it, as it
        // is for a real ringed planet, and hides what it crosses: the main ring nearly all of it,
        // the thin inner ring only where its ringlets are dense (the planet shows through it, as
        // Saturn shows through its inner ring), a gap nothing, and the strings on the rings' edges
        // are bright lines across the globe. (It used to be a faint veil, 55 % at most, and the
        // strings all but vanished on the globe: "the album art globe overlaps the inner rings and
        // obscures it when that shouldn't happen if it was an actual planet". Fully opaque, the dim
        // inner ring was a dark smudge over the bottom eighth of the cover.)
        if (nearSide){ col = ring + str; vis = 1.0 - sat(0.96 * smoothstep(0.24, 0.68, dens) + 1.2 * strings); } else { col = vec3(0.0); }
        // the planet is a ball: its far limb, away from the light, falls into shadow
        float night = smoothstep(0.25, 1.0, dot(v, normalize(vec2(0.72, -0.70)))) * smoothstep(0.45, 1.0, length(v));
        vis *= 1.0 - 0.20 * night;                                   // a little less than it was: the near arc now hides part of the cover too
    } else {
        col = col * (1.0 - 0.8 * ra) + ring + str;
    }

    // three small moons, each pulsing with a band
    for (int i = 0; i < 3; i++){
        float fi = float(i), an = 0.022 * (1.6 - 0.35 * fi) * u_flow + 2.1 * fi + TAU * u_seed;
        vec2 mp = c + rot(-ROLL) * (R * (4.6 + 0.5 * fi) * vec2(cos(an), ASP * sin(an)));
        float mr = 0.011 + 0.006 * hash11(fi + 3.0), md = length(p - mp);
        if (sd < 0.0 && sin(an) > 0.0) continue;                    // behind the planet
        float ml = sat(0.55 + 0.6 * dot((p - mp) / mr, normalize(vec2(-0.72, 0.70))));
        float amp = spec(0.1 + 0.3 * fi);
        vec3 mc = C_HI * ml * (0.7 + 0.8 * amp) * smoothstep(mr + PX, mr - PX, md) + C_MID * glow(md, 2.5 * mr) * 0.25 * amp;
        if (sd < 0.0){ col += mc; vis *= 1.0 - smoothstep(mr + PX, mr - PX, md); } else col += mc;
    }
    // the song's clock: a fourth moon, nearer than the others, goes once round the planet just
    // outside the rings: from the far left along the near side and back round behind. A hairline
    // shows the way it has come, fresh behind the moon and fading further back.
    {
        float ro = 4.40 * R, pr = progress(), an = PI + TAU * pr;
        float behind = TAU * pr - mod(phi - PI, TAU);                                // how far back along the orbit this place is
        float orb = smoothstep(1.6, 0.4, abs(rho - ro) / fo) * step(0.0, behind) * (0.045 + 0.20 * exp(-behind / 0.9));
        col += mix(C_MID, C_HI, 0.6) * orb;
        vec2 mp = c + rot(-ROLL) * (ro * vec2(cos(an), ASP * sin(an)));
        float mr = 0.0135, md = length(p - mp);
        vec2 mn = (p - mp) / mr;
        float ml = sat(0.20 + 0.95 * dot(vec3(mn, sqrt(max(1.0 - dot(mn, mn), 0.0))), normalize(vec3(-0.62, 0.60, 0.50))));   // a ball in the same sunlight as the planet
        col = mix(col, C_BG * 0.05 + mix(C_HI, C_HOT, 0.45) * ml * 1.25, smoothstep(mr + PX, mr - PX, md));
        col += C_HI * glow(max(md - mr, 0.0), 0.012) * 0.10;
    }
    return vec4(col, vis);
}
