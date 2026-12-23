/* meta
{"title": "Eclipse", "family": "space", "roles": ["main", "drop"], "energy": 2, "mood": [0.65, 0.15], "demo_palette": "ember",
 "affinity": ["eclipse"],
 "disc": [0.0, 0.04, 0.29], "wrap": 0.42, "rings": ["none"], "ring_soft": 0.75,
 "ring_fx": {"shade": 0.0, "rays": 0.0, "dust": 0.0, "shock": 0.42, "rim": 0.0},
 "post": {"bloom": 0.75, "threshold": 0.9}}
*/
// eclipse -- the album disc is the moon, and this is its corona. Streamers are noise sampled by DIRECTION (d / r), so
// there is no seam anywhere round the disc; their reach follows the spectrum (mirrored, bass
// on top) plus two long equatorial streamers whose axis the seed picks. A diamond-ring bead
// wanders the rim; prominences flare on kicks.
// The drop's ring is a slow, broad swell of light off the limb ("ring_soft", and a third dimmer than it was): the
// owner, "kick ring for this one needs to be softer and slower similar to the clouds one".

vec4 scene(vec2 p, vec2 uv){
    float px = 2.0 / u_res.y;
    vec2 c = u_disc.xy, d = p - c;
    // The moon is a little bigger than the cover on it, and the cover fades out softly before its
    // own edge: a ring of the moon's black stands between the artwork and the corona, so the
    // corona and the bead have black to burn against (the owner: "more of a soft border around the
    // artwork so we can see the black of the eclipse on the edges").
    float r = length(d), R = 1.105 * u_disc.z;
    vec2 dir = d / max(r, 1e-3);
    float h = max(r - R, 0.0);                                    // height above the limb

    vec3 col = C_BG * 0.25;
    col += vec3(stars(p * rot(0.3) + 4.0, 8.0) + stars(p + 9.0, 15.0)) * 0.5;

    // How far the corona reaches. Its size is how loud the music SOUNDS against the song's own average (u_loud: 1 at
    // the average, 0.5 six dB under it): a quiet passage has half the corona of an average one, a loud one a third
    // more. (It used to follow the spectrum, which is normalised band by band, so the corona stood nearly full size
    // in quiet passages: "it just doesn't look right when listening and watching", "a lower height when quiet,
    // maybe reduce 1/2, normalized around the actual volume or average volume".) The spectrum only shapes it round
    // the limb, bass on top; two long equatorial streamers lie on the axis the seed picks.
    float vol = clamp(u_loud, 0.0, 1.8);
    float amp = pow(spec(abs(atan(d.x, d.y + 1e-7)) / PI * 0.8), 1.3);
    float eq = dot(dir, vec2(cos(PI * u_seed), sin(PI * u_seed)));
    eq *= eq;
    float size = (0.12 + 0.88 * vol) * (1.0 - 0.40 * u_build) * (1.0 + 0.15 * u_drop + 0.20 * u_impact);
    float L = (0.05 + 0.12 * amp + 0.12 * eq * eq) * size;       // e-folding height of the glow

    // The corona is drawn as a real one looks: a bright inner ring that falls off steeply, broad plumes that evolve
    // slowly, and in them many fine straight filaments, each with a length of its own, curving a little as they rise.
    // (Before: two layers of soft noise smeared outward, which read as a blurred starburst.)
    float t = 0.05 * u_flow;
    vec2 dc = rot(0.08 * h) * dir;                                // a slight swirl with height
    float plume = fbm(dir * 2.2 + 7.0 * u_seed + 0.4 * vec2(t, -t));
    float f1 = vnoise(dc * 26.0 + 11.0 * u_seed + vec2(0.5 * t, 0.0));
    float f2 = vnoise(dc * 63.0 + 23.0 * u_seed - vec2(0.0, 0.4 * t));
    float f3 = vnoise(dc * 140.0 + 37.0 * u_seed + vec2(0.3 * t));
    float fil = 0.45 * f1 * f1 * f1 + 0.55 * pow(f2, 5.0) * 1.8 + 0.35 * pow(f3, 7.0) * 2.2;
    float reach = L * (0.55 + 1.4 * f1);                          // each filament its own length
    float inner = exp(-h / (0.30 * L + 0.004));
    float streams = inner * (0.25 + 0.75 * plume) + exp(-h / L) * (0.06 + 0.9 * plume * plume) + exp(-h / reach) * fil * (0.5 + 1.1 * plume);
    float bright = (0.28 + 0.40 * min(vol, 1.5)) * (1.0 - 0.35 * u_build);
    // hot only right at the limb, cooling fast: a big white corona would drown the frame
    col += pal(0.90 - 0.7 * sat(h / (1.6 * L + 0.08))) * streams * bright;

    // drop: long, thin, hard rays stream out through the plumes
    float rays = pow(vnoise(dc * 44.0 + 3.0 + vec2(0.3 * t)), 6.0) * 2.4 + pow(f2, 8.0) * 1.5;
    col += C_HI * rays * exp(-h / (1.9 * L)) * 1.1 * u_drop * min(vol, 1.4);

    // chromosphere: a thin burning skin right on the limb, and a faint far halo
    col += mix(C_HI, C_HOT, 0.5) * exp(-h / 0.030) * (0.4 + 0.5 * amp) * (0.45 + 0.55 * min(vol, 1.4));
    col += mix(C_HOT, vec3(1.0), 0.6) * glow(h, 0.005) * (1.4 + 1.5 * u_kick * u_big);
    float hr = (r - 2.4 * R) / 0.22;
    col += C_LOW * exp(-hr * hr) * 0.05;

    // prominences: tongues of fire standing on the limb, leaping on kicks
    for (int k = 0; k < 6; k++){
        vec3 hh = hash23(vec2(float(k) * 7.0 + 1.0, floor(u_seed * 1000.0)));
        float an = TAU * hh.x + 0.02 * u_flow, w = 0.03 + 0.05 * hh.y;             // w: angular half width, radians
        float da = 1.0 - dot(dir, vec2(cos(an), sin(an)));                          // ~ angle^2 / 2
        float kk = u_kick * (0.25 + 0.75 * u_big) * hh.z;                           // they leap as far as the moment is big
        float len = (0.012 + 0.03 * hh.y) * (1.0 + 2.5 * kk + 1.2 * u_drop);
        col += mix(C_HI, C_HOT, 0.5) * exp(-2.0 * da / (w * w) - h / len) * (0.8 + 2.0 * kk);
    }

    // the drop throws a shell of light off the limb

    // the moon: everything above is behind it
    col = mix(C_BG * 0.03, col, smoothstep(0.0, 1.5 * px, r - R));

#ifdef WF_WRAP
    // a song can have its badge laid round the moon itself: a ball then, dark but for the badge, what the sky throws back at it and the
    // corona's light that comes round its edge
    if (r < R + 1.5 * px){
        float over = 0.17 + 0.03 * sin(0.11 * u_time + TAU * u_seed), beat = u_kick * u_big;
        vec2 q = d / R;
        Ball b = badge_ball(q * min(1.0, 0.9999 / max(length(q), 1e-4)), px / R, over, over, 0.05 * sin(0.083 * u_time + 3.0 * u_seed));
        float maria = fbm3(b.s * 2.3 + 3.0 * u_seed), relief = fbm3(b.s * 9.0 + 1.7 * maria + 5.0 * u_seed), edge = 1.0 - b.n.z;
        vec3 round_ = mix(C_HI, C_HOT, 0.4) * (0.35 + 0.65 * amp) * (0.4 + 0.6 * min(vol, 1.4)) * (1.0 + 0.8 * beat + 0.8 * u_impact);
        vec3 moon = mix(C_LOW, C_HI, 0.4) * (0.010 + 0.040 * smoothstep(0.35, 0.75, maria)) * (0.55 + 0.9 * relief) * (0.5 + 0.5 * vol);
        moon += round_ * (0.20 * pow(edge, 2.2) * (0.5 + relief) + 0.55 * pow(edge, 7.0));
        vec3 ball = badge_laid(b, moon, round_ * 0.35 * edge, 0.78 + 0.16 * vol + 0.45 * beat + 0.5 * u_impact);
        col = mix(ball, col, smoothstep(0.0, 1.5 * px, r - R));
    }
#endif

    // diamond ring: one bead of raw sunlight on the rim
    float ba = 0.5 * PI - TAU * progress();                      // it is the song's clock: once round the limb, clockwise from the top
    float bl = length(d - R * vec2(cos(ba), sin(ba))), bpow = 1.0 + 1.2 * u_kick * u_big + 2.5 * u_drop + 4.0 * u_impact;
    float outside = smoothstep(-0.012, 0.004, r - R);            // its glare belongs to the sky, the disc stays black
    col += (vec3(1.0) * glow(bl, 0.011) * 4.2 * (0.3 + 0.7 * outside) + C_HOT * glow(bl, 0.045) * 0.50 * outside) * bpow;   // bright enough to find on the white limb

    // the bead burns a little way over the moon's edge
    // inside the disc the cover fades out toward its edge (the black border); outside it the alpha
    // stays 1, or the ring layer's drum rings would be hidden with it
    float art = r < u_disc.z ? smoothstep(1.0, 0.92, r / u_disc.z) : 1.0;
#ifdef WF_WRAP
    art = step(R + 1.5 * px, r);                                 // the badge is on the moon: nothing is laid over it
#endif
    return vec4(col, (1.0 - 0.85 * sat(glow(bl, 0.014) * 0.45 * bpow)) * art);
}
