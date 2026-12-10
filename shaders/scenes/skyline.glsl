/* meta
{"title": "Skyline", "family": "spectrum", "roles": ["main"], "energy": 2, "mood": [0.72, 0.80], "demo_palette": "sunset",
 "affinity": ["skyline"],
 "disc": [0.0, -0.22, 0.31], "rings": ["dots", "spikes"], "ring_soft": 0.75,
 "ring_fx": {"shade": 0.0, "rays": 0.5, "dust": 0.0, "shock": 0.4}}
*/
// skyline -- mirrored equalizer standing on a glossy black floor. The sun rises in the gap
// between its two halves, and the sun is the album disc.
// The floor is the bottom 22.5 % of the frame: the owner first asked for a quarter instead of a fifth ("change
// reflected portion to 1/4 instead of 1/5 of screen"), then for the middle of the two ("split the difference? in the
// middle of 1/5 and 1/4 would be best"). The sun moved down with the horizon, so it still rises from it (meta
// "disc" y). In it stand the mirror images of the bars, of the sun and
// of the ring round the sun, in whatever style the look has (ring_light: "also missing circle waveform spikes in
// reflection"), rippled, softer and dimmer with depth.
// The drop's ring is slow and broad here, on the sun and on the water ("ring_soft": "apply same kick ring tweaks
// as cloud").
// u_seed picks the bar count, the sun height and the bar style: solid, LED segments (like the
// emblem) or thin lines.

const float HZ = -0.55;     // horizon: the line the bars stand on. The water below it is 22.5 % of the frame
const float XE = 1.70;      // bars reach this far left and right
float g_gap, g_bar;         // half width of the gap the sun stands in; 1 where the last bars() call drew a bar

float sq(float x){ return x * x; }

// Paint the bar field over `col` at q (a point above the floor). soft = edge softness in p units.
vec3 bars(vec3 col, vec2 q, float nb, int style, float soft){
    float w = (XE - g_gap) / nb, ax = abs(q.x) - g_gap;        // the bars start beside the sun
    float k = clamp(floor(ax / w), 0.0, nb - 1.0);
    float f = 0.07 + 0.78 * (k + 0.5) / nb, df = 0.32 / nb; // bass in the centre, air at the edges; the
    float hmax = (0.82 + 0.32 * u_drop) * (1.0 - 0.3 * u_build);   // empty bottom and top of the spectrum are skipped
    float lvl = 0.25 * spec(f - df) + 0.5 * spec(f) + 0.25 * spec(f + df);   // 3 taps: no lone one-bar spikes
    float h = 0.012 + pow(lvl, 1.3) * hmax;
    float bw = 0.5 * w * (style == 2 ? 0.2 : 0.64);
    vec2 c = vec2(ax - (k + 0.5) * w, q.y - HZ);           // bar-local: x from the bar axis, y from the floor
    float inside = step(0.0, ax) * step(ax, XE - g_gap);

    float d, seg = 1.0;
    if (style == 1){                                       // LED meter: square, whole segments only
        const float SH = 0.024;
        h = (floor(h / SH) + 1.0) * SH;
        d = max(max(abs(c.x) - bw, c.y - h), -c.y);
        seg = smoothstep(0.38 + soft / SH, 0.38 - soft / SH, abs(fract(c.y / SH) - 0.5));
    } else {                                               // rounded top, flat base
        d = max(length(vec2(c.x, max(c.y - max(h - bw, 0.0), 0.0))) - bw, -c.y);
    }
    float t = sat(c.y / max(h, 1e-3));
    // colour by absolute height, so only tall bars reach the hot end of the palette
    vec3 bc = pal(0.30 + 0.70 * sat(c.y / 0.98)) * (0.5 + 1.7 * t * t);
    g_bar = smoothstep(soft, -soft, d) * inside;
    col = mix(col, bc, g_bar * seg);

    // light leaking upward from each bar top
    col += pal(0.30 + 0.70 * sat(h / 0.98)) * 0.07 * exp(-12.0 * max(c.y - h, 0.0))
         * smoothstep(2.0 * bw, 0.0, abs(c.x)) * step(h, c.y) * inside;

    // peak-hold caps: the highest recent level, falling under gravity
    float pk = 0.0;
    for (int j = 0; j < 6; j++){
        float a = float(j) * 0.024, ts = a * 4.27;         // ages 0 .. 0.5 s
        pk = max(pk, pow(specAt(f, a), 1.3) * hmax - 0.74 * ts * ts);
    }
    float dc = max(abs(c.x) - bw, abs(c.y - (max(pk, h - 0.012) + 0.030)) - 0.0045);
    float sharp = sat(4.0 / u_res.y / soft);               // caps fade out of the blurred reflection (they smear into grey blocks)
    return mix(col, C_HOT * 1.8, smoothstep(soft, -soft, dc) * inside * sharp);
}

vec4 scene(vec2 p, vec2 uv){
    float px = 2.0 / u_res.y;
    float s1 = hash11(u_seed * 977.0), s2 = hash11(u_seed * 977.0 + 3.0), s3 = hash11(u_seed * 977.0 + 7.0);
    float nb = floor(mix(24.0, 40.0, s1));                 // bars per side
    int style = int(s2 * 3.0);                             // 0 solid, 1 LED segments, 2 thin lines
    vec2 sun = u_disc.xy;
    g_gap = u_disc0 + 0.16;

    // Below the horizon we draw the mirror image: rippled, dimmer, fading with depth.
    float depth = max(HZ - p.y, 0.0);
    bool refl = p.y < HZ;
    float e = length((p - vec2(0.0, HZ)) / vec2(1.0, 0.28));        // distance over the floor, foreshortened
    float ring = 0.8 * hit_rings(e / 2.5);       // one ring per drum hit on the water: soft, bright only in a big moment; the drop's ring is its first hit's, bigger
    vec2 q = p;
    if (refl){
        q.y = 2.0 * HZ - p.y;
        q.x += (0.003 * sin(34.0 * depth - 1.5 * u_time) + 0.004 * sin(13.0 * depth + 1.1 * u_time)) * (0.2 + 2.0 * depth)
             + 0.02 * ring * sign(p.x);
    }
    float up = max(q.y - HZ, 0.0);

    // sky: dark, a little lift at the horizon, thin haze bands, sparse stars up top
    vec3 col = C_BG * (0.2 + 0.5 * exp(-3.0 * up));
    float hz = fbm(vec2(0.7 * q.x + 0.02 * u_flow, 9.0 * up + 3.0 * u_seed));
    col += C_LOW * hz * hz * exp(-4.0 * up) * (0.25 + 0.4 * u_energy);
    col += vec3(stars(q + 5.0, 11.0) + stars(q * rot(0.5) + 9.0, 19.0)) * 0.7 * smoothstep(0.2, 0.8, up);

    // the sun: big, soft, behind everything; breathes with the bass
    vec2 sd = q - sun;
    float sl = length(sd), sr = (0.46 + 0.03 * u_bass + 0.12 * u_impact) * (1.0 - 0.25 * u_build);
    col += mix(C_HI, C_HOT, smoothstep(sr, 0.0, sl)) * smoothstep(sr, 0.6 * sr, sl) * (0.10 + 0.12 * u_bass + 0.5 * u_impact);
    col += C_HI * glow(sl, 1.4 * sr) * (0.08 + 0.10 * u_energy);

    // drop: light beams fanning up from behind the bars
    float ba = atan(sd.x, sd.y + 1e-5);                             // 0 = straight up
    float beams = smoothstep(0.45, 0.8, fbm(vec2(5.0 * ba + 4.0 * u_seed + 0.3 * sin(0.2 * u_flow), 0.15 * u_flow)))
                * smoothstep(1.45, 0.3, abs(ba));
    col += mix(C_HI, C_HOT, 0.35) * beams * exp(-1.2 * sl) * (0.9 * u_drop + 0.12 * u_energy);

    if (refl){
        col = mix(col, disc_art(q) * 1.6, smoothstep(0.01, -0.01, disc_sd(q)));            // the disc on the water,
        vec3 rl = ring_light(q);        // and its ring (the spectrum round it, its rim, the drop's ring), dimly: as it was
        col += rl / (1.0 + rl) * 0.4;   // (x 1.5) it was "way too bright" (the owner). Its light is far over white, so it is
                                        // compressed first: a dim copy, like the bars' reflections, not a second bright ring
    }
    col = bars(col, q, nb, style, px * (1.0 + (refl ? 40.0 * depth : 0.0)));

    if (refl){
        col *= 0.44 * exp(-2.3 * depth);
        col += C_HOT * ring * 0.22 * exp(-1.5 * depth);             // kick ripple travelling over the floor
    }
    col += C_MID * glow(p.y - HZ, 0.003) * 0.7 * smoothstep(1.78, 0.5, abs(p.x));   // horizon line
    // the song's clock: a bead of light slides along the waterline, once across the frame; the line
    // it has passed stays warm, and the bead lays a short streak on the water
    float xs = mix(-1.70, 1.70, progress());
    vec2 bd = p - vec2(xs, HZ);
    col += mix(C_HI, C_HOT, 0.5) * glow(bd.y, 0.0022) * 0.50 * smoothstep(0.004, -0.004, bd.x) * smoothstep(-1.76, -1.68, p.x);
    col += C_HOT * exp(-bd.x * bd.x / 1.0e-4 - bd.y * bd.y / 1.3e-5) * 1.1
         + mix(C_HI, C_HOT, 0.5) * exp(-bd.x * bd.x / 3.6e-5) * exp(-max(-bd.y, 0.0) / 0.045) * step(bd.y, 0.0) * 0.26;
    return vec4(col, refl ? 0.0 : 1.0 - g_bar);                 // bars and water stand in front of the sun's ring
}
