/* meta
{"title": "Clouds", "family": "nature", "roles": ["main"], "energy": 2, "mood": [0.40, 0.90], "demo_palette": "sunset",
 "affinity": ["cloud", "clouds", "sky"],
 "disc": [0.0, 0.20, 0.27], "wrap": 0.35, "rings": ["spikes", "bars", "wave"],
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.4},
 "post": {"bloom": 0.75, "threshold": 0.9}}
*/
// clouds -- flying above a cloud sea at sunrise, and the sun is the album disc. The music is the
// shape of the blanket of cloud below: it swells where a band sounds. Across is pitch (bass in the
// middle), ahead of the camera is time: what sounds now lifts the cloud nearby, and the swell
// rolls away to the horizon over four seconds. The sun does the rest: every swell is lit on the
// side that faces it and throws its shadow behind, a path of light runs down the blanket under
// the sun, and the sun's rays carry on across the cloud as streaks.
// (Round 3 tried the music as light inside the blanket first; the owner: "no ... I meant like a
// wavy blanket using the waveform data", and "more lighting effects from the sun that show up on
// the clouds and blanket".)
// Far ahead, where the deck thins out, stands a bank of cumulus on the horizon. It is scenery: it
// boils slowly on its own and does not follow the music (round 2 made towers there an equalizer;
// the owner: "I didn't mean to have actual waveform drawn as clouds"). It is the same stuff as the
// deck and is marched as a volume too, so it has real lumps, overlaps and light: the sun is behind
// it, its bodies are dusk-dark and every thin edge burns, and it cuts the sun's rays into a fan.
//
// Volumetric: fbm density under a height field of "cloud tops" (towers far off, a clear lane
// around the camera so we never fly into fog). Three density samples toward the sun do the
// lighting: ridges that see the sun glow, everything behind them stays in dusk shadow. That
// contrast, not the cloud shape, is the picture.

const float HZ = -0.08;     // the horizon's height on screen
const float FOC = 1.3;
float g_tw;          // how tall the towers stand this frame
float g_wav;         // how tall the music's swell stands in the blanket this frame
vec3  SUN;           // direction to the sun, set in scene()
vec3  CAM;           // camera position
float TOP;           // cloud-top offset from the music

// ---- the cloud bank on the horizon ------------------------------------------------------------
// A slab 52 to 76 units ahead of the camera, in coordinates that travel with it: a horizon keeps
// its distance. Its top is a height field of two or three big masses with towers on them, low in
// front of the sun, and under that top the same eroded fbm as the deck. (Rounds 2 and 3 drew it
// on the screen as three rows of round puffs, evenly spaced and mirrored left and right, with a
// felt of noise over them: "the horizontal cloud across the middle needs to look more natural".)
const float BZ0 = 52.0, BZ1 = 76.0;

// A dome: 0 below a, 1 above b, with a steep foot and a round top. Cumulus is heaps of these. (A
// straight slope up to a point reads as a mountain, a flat top with sheer sides as an ice shelf.)
float dome(float x, float a, float b){ return sqrt(sat((x - a) / (b - a))); }

// height of the bank's top at a place: b.x sideways from the camera, b.y ahead of it
float bankTop(vec2 b){
    vec2 n = b + vec2(300.0, 170.0) * u_seed;
    float tm = 0.004 * u_flow;                                                   // it grows and sinks over minutes
    float mass = tnoise(vec3(n * 0.030, 2.0 + tm));                              // the big masses: two or three across the view
    float tur = tnoise(vec3(n * 0.085, 9.0 + 1.7 * tm));                         // the towers on them
    float sub = tnoise(vec3(n * 0.21, 5.0 + 2.5 * tm));                          // turrets on the towers, and the low bank in between
    float away = smoothstep(0.26, 0.60, abs(b.x / b.y * FOC));                   // in front of the sun the bank is low and its towers few: the sun has to be seen
    float h = (0.30 + 0.70 * smoothstep(0.28, 0.72, mass))
            * (0.08 + 0.74 * dome(tur - 0.30 * (1.0 - away), 0.38, 0.80) + 0.36 * dome(sub, 0.46, 0.84)) * (0.35 + 0.65 * away);
    h *= smoothstep(BZ0, BZ0 + 8.0, b.y) * smoothstep(BZ1, BZ1 - 8.0, b.y);      // the slab's ends are low ground, not cut faces
    return 0.4 + 1.4 * sub + 13.5 * g_tw * h;
}

// cloud density in the bank at q (x sideways from the camera, y height, z ahead). The surface is the
// height field, its outline bulging in and out as it climbs (a cloud has shoulders and overhangs, a
// hill has not), pushed out by billows: noise folded at its middle, which gives round crowns with
// creases between them, the way cumulus heaps up.
float densBank(vec3 q, int oct){
    if (q.y < -3.0 || q.y > 22.0) return 0.0;
    vec3 wq = q * 0.085 + vec3(0.0, 0.006 * u_flow, 0.0);
    vec2 bulge = vec2(tnoise(wq), tnoise(wq + vec3(31.7, 9.2, 5.3))) - 0.5;
    float f = (bankTop(q.xz + 5.0 * bulge) - q.y) / 3.0;                         // depth under the top, in billows
    if (f < -1.6) return 0.0;
    vec3 w = q * 0.16 + vec3(0.0, 0.010 * u_flow, 0.0);                          // slow billowing
    float a = 0.5, s = 0.0, n = 0.0;
    for (int i = 0; i < oct; i++){ s += a * abs(2.0 * tnoise(w) - 1.0); n += a; w = w * 2.1 + vec3(17.1, 3.7, 9.3); a *= 0.55; }
    float bil = s / n - 0.36;
    bil *= bil > 0.0 ? 2.6 : 0.8;                                                // crowns push out; creases only fold in a little (deep ones were pits)
    return sat((f + bil) * 3.6) * smoothstep(BZ0, BZ0 + 2.0, q.z) * smoothstep(BZ1, BZ1 - 2.0, q.z);   // solid inside, cauliflower at the surface
}

// rough height of the bank's outline above the horizon at screen x: what cuts the sun's rays
float bankProfile(float x){
    float z = 0.5 * (BZ0 + BZ1);
    return (bankTop(vec2(x * z / FOC, z)) - CAM.y) * FOC / z;
}

// The music as swell in the blanket, 0..1 at a point of the deck: six broad bands across (bass
// under the sun, blended into each other, fanning out with distance so they span the frame at
// every depth), and their history ahead of the camera, so a note lifts the cloud near us and its
// swell rolls away. None right under the lens, and it is gone before the far end of the march.
float swell(vec2 xz){
    float d = xz.y - CAM.z;
    if (d < 2.0) return 0.0;
    float f = sat(abs(xz.x - CAM.x) / (1.15 * d + 0.8)) * 5.0, i = min(floor(f), 4.0);
    // Slow and smooth ("the waveform clouds should be slower and smoother"): the 4.27 s of history
    // are laid over 17 units, so a swell rolls away at 4 units a second (at 6 it still hurried, at
    // 10 the blanket twitched), and each band is read averaged over a third of a second and a
    // tenth of the spectrum (specSoft), so the blanket heaves with the phrase, not with every note.
    float age = sat((d - 3.0) / 17.0), w = smoothstep(0.0, 1.0, f - i);
    float s = mix(specSoft(0.05 + 0.14 * i, age, 4.0), specSoft(0.19 + 0.14 * i, age, 4.0), w);
    return pow(s, 1.25) * smoothstep(2.0, 7.5, d) * smoothstep(21.0, 12.0, d);
}

float density(vec3 q, int oct){
    // cloud-top altitude: a rolling deck (hills and valleys everywhere, so there is always a
    // ridge to catch the light) plus the occasional tower
    // Clear lane: nothing tall near the camera. The relief itself grows with distance; a ceiling
    // over full-height relief planes the tall clouds off into flat shelves with hard edges.
    float dc = length(q.xz - CAM.xz);
    float top = -1.1 + 1.5 * (0.75 + 0.25 * smoothstep(1.5, 8.0, dc)) * tnoise(vec3(q.xz * 0.17, 9.0))
              + 1.2 * smoothstep(3.0, 14.0, dc) * smoothstep(0.50, 0.92, tnoise(vec3(q.xz * 0.055, 3.0))) + TOP
              + g_wav * swell(q.xz);                                             // the music: the blanket is wavy with it
    if (q.y > top) return 0.0;
    float erode = 0.60 * smoothstep(top - 1.0, top, q.y);                        // solid below, cauliflower at the top
    q = q * 0.30 + vec3(0.0, 0.02 * u_flow, 0.0);                                // slow billowing
    float a = 0.5, s = 0.0, n = 0.0;
    for (int i = 0; i < oct; i++){ s += a * tnoise(q); n += a; q = q * 2.03 + vec3(17.1, 3.7, 9.3); a *= 0.5; }
    return sat((s / n - 0.42 - erode) * 6.0);                                    // steep: crisp billows, no lit haze in between
}

// direct = seen by the camera. The haze colour that distance fades to (direct = false) leaves out
// the tight sun glow: it only depends on the ray's heading, so it would paint a vertical pillar.
vec3 sky(vec3 d, float sunP, bool direct){
    float h = sat(d.y);
    vec3 c = mix(C_MID * 0.06 + C_LOW * 0.08, C_LOW * 0.10, smoothstep(0.0, 0.20, h));   // thin warm band on the horizon
    c = mix(c, C_BG * 0.15, smoothstep(0.10, 0.60, h));                                   // deep overhead
    c = mix(c, C_BG * 0.07 + C_LOW * 0.015, smoothstep(0.0, -0.22, d.y));                 // below the deck: the dark abyss
    float m = max(dot(d, SUN), 0.0);
    c += (C_HOT * pow(m, 16.0) * 0.12 + C_HI * pow(m, 4.0) * 0.07) * sunP;
    if (direct){
        c += C_HOT * pow(m, 60.0) * 0.25 * sunP;
        vec2 sq = d.xy / (1.0 + d.z) * 3.0;
        c += vec3(stars(sq, 8.0) + stars(sq + 5.0, 17.0)) * smoothstep(0.22, 0.6, h) * 0.8;
    }
    return c;
}

vec4 scene(vec2 p, vec2 uv){
    float t = u_flow;
    SUN = normalize(vec3(u_disc.x, u_disc.y - HZ, FOC));                          // the album disc is the sun
    g_tw = 0.80 + 0.20 * smoothstep(0.1, 0.75, u_energy);                         // a little taller when the song is loud, no more
    TOP = 0.15 * u_energy + 0.04 * u_bass + 0.20 * u_build - 0.3 * u_drop;        // build: clouds close in. drop: they fall away
    float sunP = (0.75 + 0.3 * u_energy + 0.22 * u_bass + 0.5 * u_drop + 0.5 * u_impact) * (1.0 - 0.5 * u_build);   // the sun breathes with the bass, and the clouds show it

    CAM = vec3(40.0 * u_seed + 0.4 * sin(0.07 * t), 1.25 + 0.06 * sin(0.21 * t), 1.5 * t);
    vec3 rd = normalize(vec3(p.x, p.y - HZ, FOC));                                // shifted lens, no tilt: horizon and sun stay put

    g_wav = (0.55 + 0.75 * smoothstep(0.1, 0.8, u_energy) + 0.35 * u_drop) * (1.0 - 0.4 * u_build);
    vec3 col = sky(rd, sunP, true);
    float T = 1.0, vis = 1.0;
    vec3 hzc = sky(normalize(vec3(rd.x, 0.02, rd.z)), sunP, false);                // the haze distance fades to
    vec2 sv = p - u_disc.xy;
    float sdist = length(sv);

    // the sun's rays, cut by the bank: where it stands tall its shadow fans across the sky, where
    // it is low the light streams through
    vec2 dn = sv / max(sdist, 1e-3);
    float shade = 0.0;
    for (int i = 1; i <= 6; i++){
        vec2 m = u_disc.xy + sv * (float(i) / 7.0);
        shade = max(shade, smoothstep(0.02, -0.03, m.y - HZ - max(bankProfile(m.x), 0.02)));
    }
    float shafts = fbm(dn * 2.2 + 0.04 * t + 7.0 * u_seed) * fbm(dn * 5.0 - 0.06 * t);
    col += C_HOT * (shafts * shafts * 2.4 + 0.10) * (1.0 - 0.92 * shade) * exp(-2.2 * max(sdist - u_disc.z, 0.0))
         * (0.30 + 0.4 * u_energy + 0.7 * u_drop + 0.6 * u_impact) * (1.0 - 0.5 * u_build);
    col += C_HI * 0.16 * exp(-3.0 * max(sdist - u_disc.z, 0.0)) * sunP;                        // the sky warms around the sun

    // the song's clock: far above, an aircraft crosses the sky once and draws its trail behind it.
    // The trail is the song so far: thin and fresh at the head, wider and fainter where it is old.
    {
        float xs = mix(-1.72, 1.72, progress()), age = (xs - p.x) / 3.44;     // age: how much of the song ago it was drawn here
        if (age > 0.0 && p.x > -1.76){
            float w = 0.0014 + 0.014 * age;
            float yc = 0.800 + 0.075 * (1.0 - p.x * p.x / 2.96)                  // a shallow arc across the top of the frame
                     + (vnoise(vec2(p.x * 6.0, 3.0)) - 0.5) * 0.024 * sat(age * 5.0);   // the wind pulls the old trail about
            float dy = abs(p.y - yc) - 0.0032 * exp(-age / 0.010);               // two engines: two lines that soon become one
            col += mix(C_HI, C_HOT, 0.6) * exp(-dy * dy / (w * w)) * 0.24 / (1.0 + 9.0 * age) * smoothstep(0.0, 0.006, xs - p.x);
        }
        vec2 ad = p - vec2(xs + 0.003, 0.800 + 0.075 * (1.0 - xs * xs / 2.96));
        col += C_HOT * exp(-dot(ad, ad) / 1.0e-5) * 0.85;                        // the aircraft itself: a glint, no more
    }

#ifdef WF_WRAP
    // A song can have its badge laid round what hangs there: a world then, low over the clouds, in the light of its own ring, banded,
    // paler toward its foot where the haze is. The bank and the deck go before it as they do before the disc.
    if (sdist < u_disc.z + 0.01){
        float px = 2.0 / u_res.y, over = 0.17 + 0.03 * sin(0.10 * u_time + TAU * u_seed), hit = u_kick * u_big;
        vec2 q = sv / u_disc.z;
        Ball b = badge_ball(q * min(1.0, 0.9999 / max(length(q), 1e-4)), px / u_disc.z, over, over, 0.05 * sin(0.079 * u_time + 3.0 * u_seed));
        float warp = fbm3(b.s * vec3(2.2, 6.0, 2.2) + vec3(0.02 * t, 0.0, 5.0 * u_seed));
        float band = 0.5 + 0.5 * sin(15.0 * asin(clamp(b.s.y, -1.0, 1.0)) + 3.2 * warp + 6.0 * u_seed);
        float day = pow(sat(0.52 + 0.60 * dot(b.n, normalize(vec3(-0.55, 0.62, 0.35)))), 1.6), edge = 1.0 - b.n.z;
        vec3 body = mix(mix(C_LOW, C_MID, 0.45) * 0.20, mix(C_MID, C_HI, 0.45) * 0.42, band * (0.45 + 0.75 * warp)) * (0.10 + 1.05 * day) * (0.75 + 0.25 * sunP);
        body += mix(C_HI, C_HOT, 0.45) * (0.16 * pow(edge, 2.0) + 0.55 * pow(edge, 6.0)) * sunP;
        vec3 ball = badge_laid(b, body, mix(C_HI, vec3(1.0), 0.5) * 0.50 * day, 0.66 + 0.14 * sunP + 0.35 * hit);
        ball = mix(ball, hzc, 0.42 * smoothstep(0.25, -1.0, sv.y / u_disc.z));   // the haze it stands in
        col = mix(col, ball, smoothstep(px, -px, sdist - u_disc.z));
    }
#endif

    // The start offset of both marches. Each sub-frame starts at a different depth; the four starts
    // are spread over one step (u_jitter.x is a van der Corput number), so their average is a march
    // about four times as fine. What is left is a little grain that changes every frame: the
    // pixel's own offset is white noise re-drawn per frame. (An offset fixed on the screen, or four
    // unrelated starts, left a dot screen on every lit ridge.)
    float st = fract(hash31(vec3(gl_FragCoord.xy, floor(u_time / u_dt + 0.5))) + u_jitter.x + 0.5);
    float yh = p.y - HZ;
    float silver = pow(sat(dot(rd, SUN)), 5.0);                                   // looking toward the sun: edges light up

    // The bank on the horizon, behind the deck we fly over: marched like the deck. The sun is behind
    // it, so what faces us is in dusk and the light comes round the edges and through thin places.
    // The light is soft on purpose: a hard bright face on a steep side reads as rock or snow.
    if (rd.y > -0.07 && rd.y < 0.30){
        float near = 1.0 / (1.0 + 2.5 * sdist * sdist);                           // nearer the sun, more of its light comes through
        vec3 dusk = C_BG * 0.5 + C_LOW * 0.34;
        dusk = mix(dusk, vec3(luma(dusk)), 0.35);                                 // cloud is white stuff in coloured light
        vec3 bdir = vec3(rd.x / rd.z, rd.y / rd.z, 1.0), b0 = vec3(0.0, CAM.y, 0.0);
        float dz = (BZ1 - BZ0) / 14.0, z = BZ0 + dz * st, bT = 1.0;
        vec3 bAcc = vec3(0.0);
        int fine = 0;
        bool met = false;
        for (int i = 0; i < 30; i++){
            if (z > BZ1) break;
            vec3 q = b0 + bdir * z;
            float ds = fine > 0 ? 0.25 * dz : dz;
            float d = densBank(q, 5);
            // the first cloud on the ray is the picture: go back and enter it in quarter steps
            if (d > 0.003 && !met){ met = true; fine = 8; z -= 0.75 * dz; continue; }
            if (fine > 0) fine--;
            if (d > 0.003){
                // how much cloud lies between here and the sun
                float od = densBank(q + SUN * 1.2, 3) * 0.9 + densBank(q + SUN * 3.6, 2) * 1.5 + densBank(q + SUN * 8.5, 2) * 2.2;
                float sunT = exp(-0.8 * od);
                float open = exp(-1.3 * densBank(q + vec3(0.0, 1.8, 0.0), 2));    // how much sky this point sees: crowns against creases
                float hgt = sat((q.y + 0.5) / 12.0);
                vec3 c = dusk * (0.42 + 0.50 * hgt) * (0.45 + 0.95 * open)         // the sky lights the crowns
                       + mix(C_HI, C_HOT, sunT) * sunT * (0.10 + 0.90 * sunT) * (0.22 + 1.1 * silver + 0.35 * near) * sunP
                       * (0.25 + 0.75 * smoothstep(0.05, 0.6, d));
                c = mix(c, hzc * 1.15, 0.30 + 0.25 * sat((z - BZ0) / (BZ1 - BZ0)));   // the further, the paler
                float a = 1.0 - exp(-1.3 * d * ds);
                bAcc += bT * c * a;
                bT *= 1.0 - a;
                if (bT < 0.03) break;
            }
            z += ds;
        }
        col = col * bT + bAcc;
        vis *= bT;
    }
    if (rd.y < 0.45){
        vec3 hz = hzc * 0.6;                                                      // what distance fades to
        float az = atan(rd.x, rd.z);
        float pathL = exp(-az * az / 0.085);                                      // the path of light down the blanket, under the sun
        float beams = 0.70 + 2.6 * shafts;                                        // the sun's rays carry on across the cloud as streaks
        float tt = (rd.y < 0.0 ? min((CAM.y - 0.9) / -rd.y, 1.4) : 1.4);
        tt += (0.10 + 0.058 * tt) * st;
        vec3 acc = vec3(0.0);
        int fine = 0;
        bool met = false;
        for (int i = 0; i < 60; i++){
            vec3 q = CAM + rd * tt;
            float ds = 0.10 + 0.058 * tt;                                         // longer steps further out: the march reaches 57 units
            if (tt > 57.0 || q.y < -2.8 || q.y > 6.5) break;
            // The deck thins out toward the horizon and is gone before the march ends. A march that
            // simply stops gives the cloud sea a far edge: a flat shelf with a hard face.
            float d = density(q, 5) * (1.0 - smoothstep(26.0, 55.0, tt));
            // The first cloud on the ray is where the picture is: a thin sunlit skin over dusk. Go back
            // and enter it in quarter steps, or the skin is hit or missed by chance and the deck is grainy.
            if (d > 0.003 && !met){ met = true; fine = 8; tt -= 0.75 * ds; continue; }
            if (fine > 0){ ds *= 0.25; fine--; }
            if (d > 0.003){
                // how much cloud lies between here and the sun: three samples, further and coarser each time
                float od = density(q + SUN * 0.35, 3) * 0.7 + density(q + SUN * 1.1, 2) * 1.2 + density(q + SUN * 2.6, 2) * 2.0;
                float sunT = exp(-3.5 * od);                                      // 1 on ridges that see the sun, 0 behind them
                float open = exp(-2.5 * density(q + vec3(0.0, 0.45, 0.0), 2));    // how much sky this point sees: crowns vs crevices
                float hgt = sat((q.y + 1.2) / 2.6);
                vec3 c = C_BG * 0.06 + (C_LOW * (0.02 + 0.16 * (0.4 + 0.6 * hgt)) + C_MID * 0.03) * open   // dusk light from above shapes the shadow side
                       + mix(C_HI, C_HOT, sunT) * sunT * sunT * (0.30 + 2.6 * silver + 1.25 * pathL) * beams * sunP
                       * (0.25 + 0.75 * smoothstep(0.05, 0.6, d));                // wisps scatter little: no glowing haze
                c = mix(hz, c, exp(-0.022 * tt));
                float a = 1.0 - exp(-2.2 * d * ds);
                acc += T * c * a;
                T *= 1.0 - a;
                if (T < 0.03) break;
            }
            tt += ds;
        }
        col = col * T + acc;
    }
    col = mix(col, hzc * 0.85, 0.5 * exp(-abs(yh) / 0.05));                       // the horizon is haze: the bank's foot and the far deck meet in it
    col += mix(C_HI, C_HOT, 0.4) * exp(-p.x * p.x / 0.30) * exp(-abs(yh) / 0.075) * 0.20 * sunP;   // and under the sun the haze burns

#ifdef WF_WRAP
    vis *= smoothstep(0.0, 0.004, sdist - u_disc.z);                              // it is in the picture already: no disc is laid over it
#endif
    return vec4(col, vis * T * smoothstep(-0.035, 0.0, yh));                      // bank and deck are in front of the sun; its ring sets behind the horizon
}
