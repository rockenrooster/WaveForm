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

    c += (rnd(gl_FragCoord.xy, 1.0) + rnd(gl_FragCoord.xy, 2.0) - 1.0) / 255.0;   // TPDF dither: no banding
    o = vec4(c, 1.0);
}
