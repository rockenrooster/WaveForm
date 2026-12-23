/* meta
{"title": "Orbit", "family": "space", "roles": ["main"], "energy": 1, "mood": [0.32, 0.42], "demo_palette": "royal",
 "affinity": ["orbit", "world"],
 "cover": "world", "disc": [0.0, 0.30, 0.26], "wrap": 1.30, "wrap_ground": true, "rings": ["none"],
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.0, "rim": 0.0},
 "post": {"bloom": 1.0, "threshold": 0.8}}
*/
// orbit -- one world, so big that only part of it fits in the frame, seen from low orbit at
// sunrise, and the album cover is its surface: the picture lies on the globe and runs away to
// the horizon in true perspective. The world turns under us, so over the song we fly up the whole
// cover. There is no disc and no second body: the sun is only a flare where it clears the limb.
//
// The atmosphere sings, and it is thin, as air is from orbit: two hair lines of air glow ride on
// the spectrum above the limb (bass beside the sun), shallow while the song is quiet, lifting
// clear in a drop; the air under them breathes with it; fine rays stand in it with the highs.
// In the cover's shadows there are city lights, each twinkling with a band.
//
// The song's clock is a satellite that crosses the sky once, left to right, high over the limb.
//
// All analytic, no marching: the planet is a disc treated as a sphere (the normal comes from the
// position on the disc). The atmosphere is a few exponentials of the distance to the limb.

const float R = 3.2;                       // planet radius, p units
const vec2  C = vec2(0.0, -3.22);          // its centre: the limb peaks at y = -0.02
const float AC = 1.70;                     // the cover wraps this much of the globe, radians, both ways
const float PSI0 = 0.767;                  // how far round the globe the bottom of the frame looks
const float RS = 3.82;                     // the satellite's height, from the planet's centre

// City lights on the sphere: possible lights sit in lat/lon cells and survive only along the
// filaments of a ridged noise (coasts, valleys, roads). Each flickers on its own band.
// Two cell grids at different angles and sizes, each sparse: one grid alone reads as an LED matrix.
vec3 cities(vec3 n){
    float land = smoothstep(0.36, 0.56, tnoise(n * 2.2 + 7.0 + 30.0 * u_seed));           // regions with any settlement
    float web = 1.0 - abs(2.0 * fbm3(n * 4.5 + 11.0 * u_seed) - 1.0);                      // 1 on the filaments
    float dens = smoothstep(0.72, 0.96, web) * land;
    vec2 ll = vec2(asin(clamp(n.x, -1.0, 1.0)), atan(n.y, n.z));
    vec3 acc = vec3(0.0);
    for (int k = 0; k < 2; k++){
        vec2 g = (k == 0 ? ll * 85.0 : rot(0.6) * ll * 61.0 + 40.0);
        vec2 id = floor(g), f = g - id;
        vec3 h = hash23(id + 100.0 * float(k));
        float d = length(f - (0.2 + 0.6 * h.xy));
        float big = h.x * h.x;                                                             // a few bright towns, many faint ones
        float flick = 0.4 + 2.5 * spec(0.05 + 0.8 * h.x) + 2.0 * u_hit * step(0.8, h.y); // each light listens to one band
        acc += mix(C_HOT, C_HI, h.y * h.y) * exp(-d * d / (0.012 + 0.03 * big)) * step(h.z, 0.38 * dens) * flick * (0.5 + 1.5 * big);
    }
    return acc + C_HI * 0.06 * dens;                                                       // faint glow of the web itself
}

vec4 scene(vec2 p, vec2 uv){
    float side = hash11(u_seed * 271.0) < 0.5 ? -1.0 : 1.0;             // seed: which side the moon hangs on
    vec2 v = (p - C) / R;
    float r2 = dot(v, v), dl = (sqrt(r2) - 1.0) * R;                   // dl: signed distance to the limb, p units
    float outside = smoothstep(-0.004, 0.010, dl);
    float pr = progress();

    vec2 sunq = vec2(0.0, C.y + R + 0.012);                            // the sun has just cleared the limb
    float ds = length(p - sunq);
    float ang = atan(v.x, v.y);                                        // angle along the limb from the sun
    float lw = ang / (0.30 - 0.14 * u_build);
    float lit = exp(-lw * lw);                                         // build: the glow tightens around the sunrise

    // where on the globe this pixel lies: psi round the way we fly (0 under us .. PI/2 at the limb
    // ahead), lam sideways. The cover is laid on those two angles, and the turning world carries
    // it toward us: by the end of the song its top edge has come up to the limb.
    float z = sqrt(max(1.0 - r2, 0.0));
    float turn = (AC - (0.5 * PI - PSI0)) * pr;
    vec2 cuv = vec2(0.5 + asin(clamp(v.x, -1.0, 1.0)) / AC, (atan(v.y, z) - PSI0 + turn) / AC);
    float foot = max(length(dFdx(cuv)), length(dFdy(cuv)));           // cover per pixel: it packs together toward the limb

    // space: stars, drowned out near the glare
    vec3 col = C_BG * 0.10;
    vec2 sq = p * rot(0.002 * u_flow);
    col += vec3(stars(sq + 4.0, 7.0) + stars(sq * rot(0.7) + 11.0, 15.0)) * 0.8 * (1.0 - sat(0.9 / (1.0 + 30.0 * ds * ds)));

    // a small moon on one side of the frame, lit from the sunrise (seed: present or not)
    if (hash11(u_seed * 271.0 + 7.0) > 0.4){
        vec2 mc = vec2(-1.20 * side, 0.74);
        vec2 mv = (p - mc) / 0.075;
        float m2 = dot(mv, mv);
        if (m2 < 1.3){
            vec3 mn = vec3(mv, sqrt(max(1.0 - m2, 0.0)));
            float ml = sat(dot(mn, normalize(vec3(sunq - mc, -0.7))));
            vec3 mcol = C_BG * 0.25 + C_HI * 0.9 * ml * (0.6 + 0.6 * fbm(mv * 3.0 + 9.0));
            col = mix(col, mcol, smoothstep(1.0 + 0.03, 1.0 - 0.03, sqrt(m2)));
        }
    }

    // the sun: a blazing point on the limb and its light in the lens. No disc: it is not a body here.
    float pre = 1.0 - 0.6 * u_build;
    col += C_HI * 0.030 / (ds * ds + 0.02) * (0.14 + 0.4 * u_energy + 0.2 * u_kick * u_big + 0.3 * u_drop) * pre * outside;
    col += C_HOT * glow(ds, 0.022) * (1.2 + 0.8 * u_kick * u_big) * pre * outside;

    // atmosphere: thin, the way air looks from orbit (the owner asked for this back: three tall
    // layers that followed the spectrum were "clearly an exaggerated waveform atmosphere"). A hot
    // skin on the surface; the air itself, a shallow layer whose depth breathes with the music
    // along the limb; a wide faint halo; and two detached lines of air glow, hair-thin, that ride
    // on the spectrum, bass beside the sun: nearly level while the song is quiet, lifting clear of
    // the limb in a drop. Fine rays stand in the air like aurora seen edge-on, with the highs.
    float od = max(dl, 0.0);
    float fa = 0.05 + 0.75 * sat(sqrt(ang * ang + 0.0006) / 0.56);     // the fold at the sun is rounded
    float sb = pow((specAt(fa, 0.0) + specAt(max(fa - 0.02, 0.0), 0.006) + specAt(fa + 0.02, 0.012)) / 3.0, 1.2);        // this place's band, now
    float sb2 = pow((specAt(fa, 0.050) + specAt(max(fa - 0.02, 0.0), 0.056) + specAt(fa + 0.02, 0.062)) / 3.0, 1.2);    // and a moment ago: the upper line lags
    float lift = (0.016 + 0.030 * smoothstep(0.1, 0.7, u_energy) + 0.095 * u_drop + 0.03 * u_impact) * (1.0 - 0.4 * u_build);   // how far the lines may rise: shallow, until the drop
    float kp = hit_rings(abs(ang) / 1.15);                             // every drum hit: one pulse runs along the limb from the sun, in a drop; hardly at all elsewhere
    vec3 atm = C_HOT * exp(-od / 0.010) * (lit * 2.0 * (1.0 + u_build) + 2.0 * kp)
             + mix(C_MID, C_HI, 0.35 * lit) * exp(-od / (0.030 * (1.0 + 1.4 * sb))) * (0.22 + 1.1 * lit + 0.5 * sb)
             + C_HI * exp(-od / 0.13) * (0.05 + 0.25 * lit) * pre;
    float h1 = 0.028 + lift * sb, h2 = 0.052 + 1.4 * lift * sb2;
    float a1 = (dl - h1) / 0.0046, a2 = (dl - h2) / 0.0040;
    atm += C_HI * exp(-a1 * a1) * (0.30 + 0.95 * sb) * (0.5 + 0.6 * lit + 0.4 * u_mid)
         + mix(C_MID, C_HOT, 0.35) * exp(-a2 * a2) * (0.15 + 0.70 * sb2) * (0.45 + 0.5 * lit)
         + C_MID * smoothstep(h1, 0.0, od) * 0.10 * sb;                                                   // the air under the lower line fills a little as it lifts
    float rays = pow(tnoise(vec3(ang * 130.0, 3.0, 0.30 * u_time)), 2.5) * (0.4 + 0.6 * tnoise(vec3(ang * 37.0, 9.0, 0.11 * u_time)));
    atm += mix(C_MID, C_HI, 0.5) * rays * smoothstep(0.0, 0.012, od) * exp(-od / (0.030 + 0.9 * lift)) * (0.05 + 0.55 * u_high + 0.35 * u_drop) * (0.4 + 0.6 * sb);
    col += atm * (1.0 + 0.4 * u_kick * u_big) * outside;

    // the song's clock: a satellite crosses the sky once, left to right, high over the limb; a
    // hairline marks where it has been
    {
        float A = asin(1.70 / RS), a = mix(-A, A, pr);
        vec2 w = p - C;
        float wa = atan(w.x, w.y), behind = a - wa;
        col += C_HI * glow(length(w) - RS, 0.0013) * step(-A, wa) * step(0.0, behind) * (0.030 + 0.10 * exp(-behind / 0.10));
        float sr = length(p - (C + RS * vec2(sin(a), cos(a))));
        float glint = pow(0.5 + 0.5 * sin(1.7 * u_time), 48.0);                    // its panels catch the sun now and then
        col += mix(C_HI, C_HOT, 0.6) * (exp(-sr * sr / 1.5e-5) * (0.85 + 2.0 * glint) + glow(sr, 0.011) * (0.05 + 0.22 * glint));
    }

    if (dl < 0.01){
        // the world's surface is the album cover
        vec2 cm = vec2(1.0 - abs(mod(cuv.x, 2.0) - 1.0), 1.0 - abs(mod(cuv.y, 2.0) - 1.0));   // past its edges it carries on, mirrored
#ifdef WF_WRAP
        // the song's badge is the ground (the owner, of that picture: "looks great"), and its bars stand on it, playing when they are to
        vec3 land = art_soft(cm, log2(max(foot * 1024.0, 0.05))) * art_gain(0.13), bars = vec3(0.0);
        if (u_badge_light == 2 && length(2.0 * cm - 1.0) < 1.0){
            wf_meter_px = 2.0 * foot;
            vec3 m = meter(2.0 * cm - 1.0, 1.0);                         // lights of their own: the ground's gain would bleach them. Deep at the foot of a bar, light at its top
            float k = max(m.g + m.b, 1e-4);
            vec3 on = pow((u_ink_left * m.g + u_ink_right * m.b) / k, vec3(2.2));
            land *= pow(max(m.r, 0.0), 2.2);
            bars = max(mix(vec3(luma(on)), on, mix(3.2, 1.25, smoothstep(0.55, 1.15, k))), vec3(0.0)) * pow(k, 2.2) * 1.35;
        }
        land = art_cap(land, 0.95) + bars;
#else
        vec3 land = art_cap(art_soft(cm, log2(max(foot * 1024.0, 0.05))) * art_gain(0.13), 0.95);   // as sharp as the enlarged cover allows here
#endif
        float lam = asin(clamp(v.x, -1.0, 1.0));
        vec3 surf = land * (0.62 + 0.38 * exp(-lam * lam / 0.45)) * (0.88 + 0.16 * u_level);        // the sunrise lights the ground ahead of us most
        // lights in the cover's shadows, carried round with the ground
        float ca = cos(turn), sa = sin(turn);
        vec3 ns = vec3(v.x, v.y * ca + z * sa, z * ca - v.y * sa);
        surf += cities(ns) * smoothstep(0.03, 0.22, z) * (1.0 - u_has_art * smoothstep(0.03, 0.14, luma(land)));
        surf += (C_BG * 0.05 + C_LOW * (0.02 + 0.10 * exp(dl / 0.30)) * fbm3(ns * 6.0 + 5.0 * u_seed)) * (1.0 - u_has_art);   // without a cover: a night side with cloud decks
        // air seen edge-on: the far ground pales into it, and it burns where the sun is
        surf = mix(surf, C_MID * (0.20 + 0.55 * lit), 0.60 * exp(dl / 0.09));
        surf += C_MID * exp(dl / 0.05) * (0.12 + 0.7 * lit) * (1.0 + 0.6 * u_kick * u_big);
        col = mix(col, surf, 1.0 - outside);
    }

    // lens: an anamorphic streak through the sun on the drop
    vec2 e = p - sunq;
    col += C_HI * exp(-abs(e.y) / 0.012) * exp(-abs(e.x) / 0.6) * 0.7 * (0.10 + 0.7 * u_drop + 0.5 * u_impact);
    return vec4(col, 0.0);                                             // no disc in this world: the cover is the ground
}
