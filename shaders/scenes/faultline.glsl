/* meta
{"title": "Faultline", "family": "abstract", "roles": ["pick"], "energy": 3, "mood": [0.7, 0.4], "demo_palette": "static",
 "cover": "world", "disc": [0.0, 0.0, 0.3], "rings": ["none"],
 "sim": {"size": [480, 192], "rate": 240},
 "ring_fx": {"shade": 0, "rays": 0, "dust": 0, "shock": 0, "rim": 0, "pulse": 0},
 "post": {"bloom": 0.75, "threshold": 0.8, "vignette": 0.45, "ca": 0.12, "grain": 0.45, "punch": 0.3, "punch_impact": 0.5, "flash": 0.08}}
*/
// Faultline. A seam in a pane of dark glass, and something thick and glowing that the song presses out of it. (Made anew after the owner's "I kind of
// like Faultline, but it is so big and busy, also needs a bit more viscosity": the needles, the lightning and the shattered pane are gone, the seam
// ends well inside the frame, and the light is a real thick liquid, a simulation: sim.glsl's syrup().)
//   the waveform  is the white wire in the middle of the seam. It goes through the melt too: it follows the sound within three frames, and flows.
//   the notes     press the melt out over the glass, above the seam and under it, bass in the middle, highs toward both ends. A loud one is out within
//                 three frames, leans into its neighbours and is drawn back into the seam like honey.
//   a kick        swells the middle and brightens the melt.
//   a build-up    draws it all back in: a thin taut hair that hums.
//   a drop        pulls the seam open. The melt stretches across the gap, thins and tears; behind it is the cover. For as long as it lasts each
//                 note is a finger that reaches in from both lips, and a loud one meets its other half and holds the two together. Then it closes.
//   the clock     a hot place in the seam that goes from its left end to its right once in the song.
// The seed bends the seam and sets where the notes stand.
//
// The simulation holds, a cell: x how thick the melt lies, y how fast it rises, z how hot it is, w how far the seam is open (the same number
// in every cell). Its lowest row keeps how loud each place is.
const vec2 SPAN = vec2(3.6, 1.44);                                   // what the grid covers, p units, the frame's middle in its own
const float END = 1.42;                                              // the seam's ends
const int ACROSS = 13;                                               // places along it, the same again under it
const float SEEN = 0.24;                                             // thinner than this the melt is not seen

float sq(float x){ return x * x; }
float bell(float x){ return exp(-x * x); }
float seam(float x){ return 0.075 * (2.0 * tnoise(vec3(0.95 * x + 3.0, 9.0 * u_seed, 0.5)) - 1.0) + 0.022 * (2.0 * tnoise(vec3(3.1 * x, 9.0 * u_seed, 4.5)) - 1.0); }
float taper(float x){ return smoothstep(END, 0.55 * END, abs(x)); }
float opened(float x, float g){ return g * pow(max(1.0 - sq(x / (0.93 * END)), 0.0), 0.75); }       // half the gap there
// Place k: x where along the seam, y its pitch. Highs at both ends, and the two ends are not the same pitch.
vec2 place(int k, bool under){
    float n = float(k) - 0.5 * float(ACROSS - 1), h = hash21(vec2(float(k), under ? 5.0 : 2.0) + floor(97.0 * u_seed));
    return vec2((n + 0.44 * (h - 0.5)) * 2.0 * 0.90 * END / float(ACROSS), 0.055 + 0.80 * pow(abs(n) / (0.5 * float(ACROSS - 1)), 0.85) + (n > 0.0 ? 0.035 : 0.0) + (under ? 0.018 : 0.0));
}

const float WIRE = 32.0;                                            // the lowest row's cells from here on are the wire: y where it is, z how fast it goes
#ifdef WF_SIM
float level(float f){
    float now = max(specSoft(f, 0.0, 1.0), 0.94 * specSoft(f, 0.0075, 1.4)), about = specSoft(f, 0.03, 4.0);
    return pow(sat((now - 0.12) / 0.84 + 0.80 * (now - about)), 1.6);
}
// The sound wave at u (0..1, 43 ms from side to side), both channels, without its hiss: every sample of it under one smooth bell.
float swing(float u){
    float at = u * 1024.0 - 0.5, i = floor(at), s = 0.0;
    for(float k = -9.0; k <= 10.0; k++){
        float d = (at - i - k) * PI / 10.5;
        s += dot(texelFetch(u_wave, ivec2(clamp(i + k, 0.0, 1023.0), 0), 0).rg, vec2(0.5)) * (0.5 + 0.5 * cos(d)) * step(abs(d), PI);
    }
    return s / 10.5;
}
void tick(ivec2 c, out vec4 a, out vec4 b){
    b = vec4(0.0);
    vec4 was = cell(c);
    // the gap: on the drop's first frame it gives, then the melt lets it go wider and wider more slowly; it closes in two seconds
    float g = was.w, aim = 0.355 * max(smoothstep(0.35, 0.9, u_drop), smoothstep(0.1, 0.6, u_impact));
    g += (aim - g) * u_tick_dt * (aim > g ? 5.2 : 1.5);
    if(aim > 0.3 && g < 0.03) g = 0.03;
    if(c.y < 3){                                                     // (two rows of nothing between the levels and the melt)
        a = vec4(0.0, 0.0, 0.0, g);
        if(c.y == 0 && c.x >= int(WIRE)){
            float to = 1.8 * swing((float(c.x) - WIRE) / (u_sim_size.x - WIRE - 1.0));
            float round_ = cell(ivec2(max(c.x - 1, int(WIRE)), 0)).y + cell(ivec2(c.x + 1, 0)).y - 2.0 * was.y;          // it is stiff: no fine ripple stays on it
            a.z = (to - was.y) / 0.045 + 75.0 * round_;
            a.y = was.y + u_tick_dt * a.z;
            return;
        }
        if(c.y > 0 || c.x >= 2 * ACROSS) return;
        vec2 at = place(c.x % ACROSS, c.x >= ACROSS);
        wf_ear = ear(at.x);
        float l = level(at.y) * (0.50 + 0.50 * smoothstep(0.05, 0.55, u_energy));
        if(abs(at.x) < 0.24) l = max(l, 0.8 * u_kick * (0.3 + 0.7 * u_big));
        a.x = max(l * (1.0 - 0.9 * u_build), was.x * exp(-u_tick_dt / 0.30));
        return;
    }
    vec2 q = ((vec2(c) + 0.5) * u_sim_size.zw - 0.5) * SPAN;
    float dy = q.y - seam(q.x), ay = abs(dy), end = taper(q.x), o = opened(q.x, g), out_ = ay - o;     // out_: over the glass > 0, in the gap < 0
    bool under = dy < 0.0;
    float open_ = smoothstep(0.02, 0.12, o), want = 0.38 * bell(out_ / mix(0.017 + 0.010 * u_energy, 0.021, open_)) * (0.30 + 0.70 * end) * step(abs(q.x), END);     // the bead on the lip
    float hot = 0.45 * want * (0.5 + 0.5 * u_energy);
    int here = int(round((q.x / (0.90 * END) + 1.0) * 0.5 * float(ACROSS) - 0.5));
    for(int k = max(here - 1, 0); k <= min(here + 1, ACROSS - 1); k++){
        vec2 at = place(k, under);
        float dx = q.x - at.x, l = cell(ivec2(under ? k + ACROSS : k, 0)).x * end, mid = 1.0 - abs(at.x) / END;
        // out over the glass: as far as it is loud, and little while the seam is open
        float wide = 0.062 + 0.050 * mid, far_ = 0.020 + (0.10 + 0.11 * mid) * l * (1.0 - 0.72 * open_);
        float lobe = (0.26 + 0.72 * l) * smoothstep(0.06, 0.28, l) * exp(-pow(abs(dx) / wide, 2.4)) * exp(-pow(max(out_, 0.0) / far_, 2.6)) * step(-0.02, out_) * (1.0 - 0.45 * open_);
        want = max(want, lobe);
        hot = max(hot, lobe * l);
        // into the gap: a finger, wide where it leaves the lip. Before the cover they stay short; beside it a loud one meets its other half
        if(out_ < 0.0 && o > 0.02){
            float v = -out_ / o, side = smoothstep(0.38, 0.62, abs(at.x)) * float(k % 2 == 0);
            float reach = max(mix(0.20 * smoothstep(0.2, 0.9, l), 1.15 * smoothstep(0.16, 0.66, l), side), 1.2 * exp(-sq(max(u_drop_age + u_late, 0.0) / 0.55)) * mix(0.30, 1.0, side));
            float finger = 0.80 * bell(dx / (0.0135 + 0.034 * sq(sq(1.0 - v)) + 0.007 * l)) * (1.0 - smoothstep(reach - 0.24, reach + 0.03, v)) * smoothstep(0.03, 0.12, reach);
            want = max(want, finger);
            hot = max(hot, finger * (0.35 + 0.65 * l));
        }
    }
    if(out_ < 0.0){                                                  // the skin that is left between the lips as they part: thin where it will tear
        float skin = exp(-sq(max(u_drop_age + u_late, 0.0) / 0.20)) * (0.42 + 0.30 * tnoise(vec3(q.x * 7.0, q.y * 2.2, 3.0 + 50.0 * u_seed)) + 0.16 * tnoise(vec3(q.x * 21.0, q.y * 3.0, 8.0)));
        want = max(want, skin);
        hot = max(hot, 0.9 * skin);
    }
    float push = 620.0 * max(want - was.x, 0.0);
    push += 14.0 * sq(u_build) * sin(47.0 * u_time + 31.0 * q.x) * bell(dy / 0.03) * end;           // the taut hair hums
    vec2 h = syrup(c, 26.0, 66.0, out_ < 0.0 ? 6.4 : 3.0, 23.0, push);
    float spread = cell(c + ivec2(1, 0)).z + cell(c - ivec2(1, 0)).z + cell(c + ivec2(0, 1)).z + cell(c - ivec2(0, 1)).z - 4.0 * was.z;
    float heat = was.z + u_tick_dt * (55.0 * spread + 14.0 * max(hot - was.z, 0.0) - 1.2 * was.z);
    a = vec4(h, heat, g);
}
#else

vec3 even(vec3 c){ return c / max(0.04, 0.75 * max(c.r, max(c.g, c.b)) + 0.4 * luma(c)); }

// The wire at u (0..1 along it): x how far it swings, y how steep it is there (per 1 of u). It is the sound wave drawn through the same thick stuff: each place of
// it follows the wave within three frames and never jumps, so it flows (the wave itself, a new one every frame, twitched).
vec2 thread(float u){
    float n = u_sim_size.x - WIRE, g = clamp(u, 0.0, 1.0) * (n - 1.0), i = floor(g), f = g - i, e = 1.0 - f;
    vec4 w = vec4(e * e * e / 6.0, 2.0 / 3.0 - 0.5 * f * f * (2.0 - f), 2.0 / 3.0 - 0.5 * e * e * (2.0 - e), f * f * f / 6.0), d = vec4(-0.5 * e * e, 0.5 * f * (3.0 * f - 4.0), 0.0, 0.5 * f * f);
    d.z = -(d.x + d.y + d.w);
    vec2 s = vec2(0.0);
    for(int k = 0; k < 4; k++){
        vec4 c = cell(ivec2(int(clamp(WIRE + i + float(k) - 1.0, WIRE, u_sim_size.x - 1.0)), 0));
        s += (c.y + c.z * u_ahead) * vec2(w[k], d[k] * (n - 1.0));
    }
    return s;
}
// What is behind the glass: the cover, its middle in the gap's, and round it its own light.
vec3 behind(vec2 p){
    vec2 q = (p - vec2(0.02 * sin(0.11 * u_time), 0.01 * sin(0.083 * u_time + 1.0))) / 0.86, past = max(abs(q) - 0.5, 0.0);
    // past its edges it goes on mirrored, far out of focus at once (a badge's name reaches its edge: its letters must not be read backwards) and darker the
    // farther it is: one deep room, the cover in its middle
    float off = length(past);
    // (only what is near its edge: farther in, the moon of an eclipse stood beside the cover a second and a third time)
    vec2 m = 0.5 + 0.965 * vec2(abs(q.x) > 0.5 ? sign(q.x) * max(1.0 - abs(q.x), 0.42) : q.x, abs(q.y) > 0.5 ? sign(q.y) * max(1.0 - abs(q.y), 0.42) : q.y);
    vec3 c = art_cap(art_soft(clamp(m, 0.0, 1.0), 0.4 + 5.6 * smoothstep(0.0, 0.022, off)) * art_gain(0.16), 1.1);
    return c * exp(-3.0 * off) * mix(1.0, 0.62, smoothstep(0.0, 0.022, off)) * (0.85 + 0.35 * u_energy + 0.35 * u_kick * u_big);
}

vec4 scene(vec2 p, vec2 uv){
    vec2 at = p / SPAN + 0.5;
    vec4 s = swell(at);
    float g = held(vec2(0.5)).w, heat = held(at).z, px = 2.0 / u_res.y;
    vec2 grad = s.yz / SPAN;
    float z = max(abs(at.x - 0.5), abs(at.y - 0.5)) < 0.48 ? s.x - SEEN : -1.0;
    float dy = p.y - seam(p.x), o = opened(p.x, g), out_ = abs(dy) - o, end = taper(p.x);
    float steep = length(grad) + 1e-3, melt = smoothstep(-0.6, 0.6, z / (steep * px));               // how much of the pixel it covers

    vec3 la = even(C_MID), lb = even(C_HI), tint = mix(la, lb, smoothstep(-0.9, 0.9, p.x + 0.25 * sin(0.07 * u_time)));
    float loud = 0.45 + 0.55 * u_energy, beat = 1.0 + 0.55 * u_kick * u_big;

    // the pane: nearly black, and the seam's light lies on it, soft and near
    float near = exp(-max(out_, 0.0) / (0.07 + 0.09 * u_energy + 0.05 * u_drop)) * end;
    vec3 c = C_BG * 0.02 + tint * near * (0.030 + 0.050 * u_energy + 0.06 * u_drop) * beat * (1.0 - 0.6 * u_build);
    c += tint * 0.010 * exp(-1.4 * dot(p, p)) * loud;
    // the gap, with the lips' shadow on what lies behind
    float in_ = smoothstep(px, -px, out_) * step(0.004, o);
    vec3 deep = behind(p) * (1.0 - 0.75 * exp(-max(-out_, 0.0) / 0.055)) * smoothstep(0.01, 0.16, g);
    c = mix(c, deep, in_);

    if(melt > 0.0){
        // the melt as it stands off the glass: steep at its edge, round on top
        float zz = max(z, 0.0), up = sqrt(zz * (zz + 0.16)), k = zz > 1e-4 ? (zz + 0.08) / max(up, 1e-3) : 6.0;
        vec3 n = normalize(vec3(-grad * min(k, 5.0) * 0.085, 1.0));
        float thick = smoothstep(0.0, 0.62, zz), core = exp(-abs(out_ + 0.004) / (0.030 + 0.045 * thick));
        // its light comes from inside: white by the seam, its colour where it lies thick, deep where it is thin and has cooled
        float stir = tnoise(vec3(p * vec2(3.2, 5.0) - 0.05 * grad + vec2(0.05 * u_time, 0.0), 0.07 * u_time + 3.0)) - 0.5;
        float t = sat(0.08 + 0.42 * thick + 0.50 * sat(heat) + 0.30 * core * end + 0.40 * stir);
        vec3 full = tint / max(max(tint.r, max(tint.g, tint.b)), 1e-3);
        vec3 deep_ = full * full * 0.045, glow_ = full * full * 0.62 + full * 0.10, white = mix(even(C_HOT), vec3(1.0), 0.25) * 1.35;
        vec3 body = mix(deep_, glow_, smoothstep(0.06, 0.70, t));
        body = mix(body, white, 0.85 * sq(smoothstep(0.70, 1.25, t)));
        body *= (0.55 + 0.45 * n.z) * (0.62 + 0.50 * u_energy + 0.15 * u_drop) * beat;
        // and it is wet: one long lamp over it, and the edge catches the room
        vec3 r = reflect(vec3(0.0, 0.0, -1.0), n);
        float lamp = bell((r.y - 0.60) / 0.085) * smoothstep(0.62, 0.10, abs(r.x)), spot = bell(length(r.xy - vec2(-0.30, 0.52)) / 0.055);
        body += mix(full, vec3(1.0), 0.55) * (0.30 * lamp + 0.55 * spot + 0.10 * sq(1.0 - n.z));
        // where the seam is hot now: the song's way
        body += white * 0.9 * bell((p.x - mix(-0.92, 0.92, progress()) * END) / 0.035) * core;
        c = mix(c, body, melt);
    }
    // the wire: the sound itself, in the seam, or on both lips when it is open
    float k = end * (0.030 + 0.085 * u_energy) * (1.0 - 0.55 * u_build);
    vec2 wv = thread(0.5 + 0.5 * p.x / END) * k;
    float w = wv.x, thin = (0.0032 + 0.0012 * u_level) * sqrt(1.0 + sq(wv.y * 0.5 / END));                 // as thick on a steep swing as on a level one
    float line = max(bell((dy - o - w) / thin), bell((dy + o - w) / thin)) * smoothstep(END, END - 0.35, abs(p.x));
    c += mix(tint, vec3(1.0), 0.75) * line * (0.9 + 1.4 * u_level) * mix(1.0, 0.45, smoothstep(0.02, 0.2, o));
    return vec4(max(c, 0.0), 0.0);
}
#endif
