#version 330 core
// Final pass: scene (A/B mix) + ring layer + bloom -> lens -> tone map -> grade -> grain -> cover -> title -> 8 bit.
// Written upside down on purpose: glReadPixels returns the bottom row first, ffmpeg wants the top.
uniform sampler2D u_a, u_b, u_bloom, u_overlay, u_cover, u_r;   // u_r: ring layer, premultiplied
uniform vec3  u_disc;        // disc centre (p units) and radius this frame (gl.disc_radius)
uniform float u_cover_k;     // cover sprite: disc diameter / sprite side (one transparent pixel all round)
uniform vec2  u_vis_use;     // per scene: 1 = its alpha is disc visibility, 0 = ignore it (feedback state)
uniform float u_cover_haze;  // share of the bloom screened over the cover
uniform vec2  u_res;
uniform float u_mix;
uniform float u_bloom_k, u_exposure, u_vignette, u_ca, u_grain, u_sat, u_contrast;
uniform float u_fade;        // 0 = black .. 1
uniform float u_flash;       // drop impact flash
uniform float u_punch;       // zoom-in on kicks, fraction of the frame
uniform float u_overlay_a;   // title / emblem overlay opacity
uniform float u_frame;

// Lyrics (stviz/lyrics.py, Track.bind): up to three line pictures at once. Each is drawn at twice its screen size,
// mipmapped: R the letters, G a tight blur of them (the dark edge that keeps them readable), B a wide blur (glow).
uniform float u_lyr_on;
uniform sampler2D u_l0, u_l1, u_l2;
uniform vec4 u_lb0, u_lb1, u_lb2;       // centre x, y (pixels from the top left) and half size on screen at scale 1
uniform vec4 u_lk0, u_lk1, u_lk2;       // scale x, y, opacity, fill (texture u sung so far)
uniform vec4 u_lm0, u_lm1, u_lm2;       // mode, letters' left (u), ink width (px), words (rise) or hairline offset (px)
uniform vec4 u_lw0[32], u_lw1[32];      // rise: each word's x0, x1 (u), how far it has risen 0..1, its glow 0..1
uniform vec3 u_lyr_accent;              // the sung colour (display space)
uniform float u_lyr_glow;               // how much the sung part glows (more on a kick, most when a drop lands)
uniform float u_lyr_scrim;              // cinema: a soft dark band at the bottom
uniform vec2  u_lyr_band;               // that band's top and bottom, pixels
out vec4 o;

uint  hashu(uint x){ x ^= x >> 16; x *= 0x7feb352dU; x ^= x >> 15; x *= 0x846ca68bU; x ^= x >> 16; return x; }
float rnd(vec2 px, float k){ return float(hashu(uint(px.x) ^ hashu(uint(px.y) ^ hashu(uint(u_frame + k * 7919.0)))) >> 8) / 16777216.0; }

float V(vec4 A, vec4 B){        // disc visibility: the world's alpha
    return clamp(mix(mix(1.0, A.a, u_vis_use.x), mix(1.0, B.a, u_vis_use.y), u_mix), 0.0, 1.0);
}

vec3 S(vec2 uv){
    vec4 A = texture(u_a, uv), B = texture(u_b, uv);
    vec4 r = texture(u_r, uv) * V(A, B);
    return mix(A.rgb, B.rgb, u_mix) * (1.0 - r.a) + r.rgb;
}

vec3 tonemap(vec3 c){
    float s = c.r + c.g + c.b;
    c += 0.008 * s * s;                 // crosstalk: very bright saturated light burns to white (hot cores)
    return clamp((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14), 0.0, 1.0);   // ACES fit (Narkowicz)
}

// Rise: the word nearest to texture u (it decides where its letters are and how far they have risen), and the glow
// of all words at u, each through a soft window round its own span (so a glow never ends in a hard edge).
vec4 rise_word(int slot, float x, float n, out float near, out float glow){
    near = 1e9;
    glow = 0.0;
    vec4 best = vec4(0.0, 0.0, 1.0, 0.0);
    for (int i = 0; i < 32; i++){
        if (float(i) >= n) break;
        vec4 w = slot == 0 ? u_lw0[i] : u_lw1[i];
        float dist = max(w.x - x, x - w.y);                // < 0 inside the word
        if (dist < near){ near = dist; best = w; }
        glow += w.w * smoothstep(w.x - 0.035, w.x + 0.01, x) * smoothstep(w.y + 0.035, w.y - 0.01, x);
    }
    return best;
}

// One line picture over c (display space). px: this pixel, from the top left.
vec3 lyric(vec3 c, vec2 px, sampler2D tex, vec4 box, vec4 look, vec4 mode, int slot){
    float m = mode.x;
    vec2 local = (px - box.xy) / look.xy;
    vec2 uv = local / (2.0 * box.zw) + 0.5;
    vec2 gx = dFdx(uv), gy = dFdy(uv);             // in uniform control flow: the mip level for the sampling below
    if (m < 0.5 || look.z <= 0.0 || any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) return c;

    float a = look.z * u_fade;
    // a soft window inside the picture: blurs never show its edges
    float inside = smoothstep(0.0, 0.08, uv.x) * smoothstep(1.0, 0.92, uv.x) * smoothstep(0.0, 0.22, uv.y) * smoothstep(1.0, 0.78, uv.y);
    vec3 rest = vec3(0.66);                        // not sung yet: a quieter white
    vec3 sung = mix(vec3(1.0), u_lyr_accent, 0.32);
    float lit = 0.0, glow = 0.0, edge = 0.55;
    if (m < 1.5){                                  // karaoke: brightens and takes colour as it is sung
        float feather = 0.004 + 0.75 * (abs(gx.x) + abs(gy.x));
        lit = smoothstep(look.w + feather, look.w - feather, uv.x);
        glow = 0.55 * smoothstep(look.w + 0.05, look.w - 0.10, uv.x);
    } else if (m < 2.5){                           // the next line: quiet
        rest = vec3(0.80);
        edge = 0.45;
    } else if (m < 3.5){                           // rise: word by word
        float near, g;
        vec4 w = rise_word(slot, uv.x, mode.w, near, g);
        if (near > 0.06) return c;
        uv.y -= (1.0 - w.z) * 0.14;                // still rising from below
        a *= w.z;
        lit = w.w;
        glow = 0.8 * g;
        rest = vec3(0.95);                         // a word once sung settles to white
    } else {                                       // cinema: quiet capitals, and a hairline that draws itself
        rest = vec3(0.94);
        edge = 0.40;
    }
    vec4 s = textureGrad(tex, uv, gx, gy);
    vec3 ink = mix(rest, sung, lit);
    c *= 1.0 - edge * s.g * a;                                                 // a dark edge: readable on any cover
    c += u_lyr_accent * s.b * glow * u_lyr_glow * inside * look.z * u_fade;   // the sung part glows
    c = mix(c, ink, clamp(s.r, 0.0, 1.0) * a);
    if (m > 3.5){                                  // cinema's hairline
        float y = local.y - mode.w;                                            // pixels under the hairline's centre
        float x = (local.x / box.z * 0.5 + 0.5) - mode.y;                      // texture u from the letters' left
        float len = mode.z / (2.0 * box.z);                                    // the letters' width in u
        float t = clamp(x / max(len, 1e-4), -1.0, 2.0);
        float th = max(0.0007 * u_res.y, 0.75);
        float line = smoothstep(th + 0.75, th - 0.75, abs(y)) * step(0.0, t) * step(t, look.w);
        float head = exp(-abs(t - look.w) * 40.0) * smoothstep(3.0 * th, 0.0, abs(y)) * step(0.0, t);
        c = mix(c, vec3(0.94), line * 0.85 * a);
        c += u_lyr_accent * head * 0.9 * a * step(0.002, look.w) * step(look.w, 0.998);
    }
    return c;
}

void main(){
    vec2 fuv = gl_FragCoord.xy / u_res;           // fuv.y = 0 is the TOP row of the video
    vec2 d = vec2(fuv.x, 1.0 - fuv.y) - 0.5;
    vec2 uv = 0.5 + d * (1.0 - u_punch);
    vec2 ca = d * u_ca * dot(d, d);               // radial chromatic aberration, nothing in the centre
    vec3 c = vec3(S(uv + ca).r, S(uv).g, S(uv - ca).b);
    vec3 bloom = texture(u_bloom, uv).rgb * u_bloom_k;
    c += bloom;
    c = c * u_exposure * (1.0 + 1.5 * u_flash) + 0.08 * u_flash;

    float vg = smoothstep(1.15, 0.25, length(d * vec2(u_res.x / u_res.y, 1.0)));
    c *= mix(1.0, vg, u_vignette);

    c = pow(tonemap(c), vec3(1.0 / 2.2));
    c = mix(vec3(dot(c, vec3(0.2126, 0.7152, 0.0722))), c, u_sat);
    c = (c - 0.5) * u_contrast + 0.5;
    c += (rnd(gl_FragCoord.xy, 0.0) - 0.5) * u_grain;                       // film grain
    c *= u_fade;

    // album cover at the disc, in the scene's own coordinates, so it rides the kick zoom and the pulse
    vec2 p = (uv - 0.5) * vec2(2.0 * u_res.x / u_res.y, 2.0);
    vec2 q = (p - u_disc.xy) / max(u_disc.z, 1e-4);
    vec4 cv = texture(u_cover, 0.5 + vec2(0.5, -0.5) * q * u_cover_k) * step(dot(q, q), 1.1);
    cv *= V(texture(u_a, uv), texture(u_b, uv)) * u_fade;
    vec3 hz = pow(tonemap(bloom * u_exposure), vec3(1.0 / 2.2)) * u_cover_haze;
    c = c * (1.0 - cv.a) + cv.rgb + hz * max(cv.a - cv.rgb, 0.0);          // screen blend of the haze, premultiplied
    vec4 ov = texture(u_overlay, fuv) * u_overlay_a * u_fade;               // premultiplied alpha
    c = c * (1.0 - ov.a) + ov.rgb;

    if (u_lyr_on > 0.5){                                                     // lyrics, over everything, after the grade
        vec2 px = gl_FragCoord.xy;                                           // the video is drawn upside down: y from the top
        if (u_lyr_scrim > 0.0)
            c *= 1.0 - 0.30 * u_lyr_scrim * u_fade * smoothstep(u_lyr_band.x, u_lyr_band.y, px.y);
        c = lyric(c, px, u_l0, u_lb0, u_lk0, u_lm0, 0);
        c = lyric(c, px, u_l1, u_lb1, u_lk1, u_lm1, 1);
        c = lyric(c, px, u_l2, u_lb2, u_lk2, u_lm2, 2);
    }

    c += (rnd(gl_FragCoord.xy, 1.0) + rnd(gl_FragCoord.xy, 2.0) - 1.0) / 255.0;   // TPDF dither: no banding
    o = vec4(c, 1.0);
}
