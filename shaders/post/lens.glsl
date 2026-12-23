#version 330 core
// What a look with a lens has done to its light when all of a frame's sub-samples are in (engine/gpu/src/lens.rs): one pass each, chosen by the
// #define the engine writes under the first line.
//   LENS_SWEEP   fills what lies between two sub-samples of something quick, along its own way
//   LENS_SPLIT   half the size: what is behind the focus and what is before it, apart, each times how much it is out of focus
//   LENS_REACH   how far the blur of anything before the focus reaches into a tile
//   LENS_GATHER  the two blurs
//   LENS_JOIN    sharp, the far blur over it, the near blur over both
//   LENS_COPY    a picture as it is
// Points are not in this light: each was drawn as the disc a lens makes of it (shaders.rs, POINT_FRAGMENT), and they are added last.
uniform sampler2D u_light;             // the look's light, whole size
uniform sampler2D u_guide;             // r how far behind the focus, g how far before it (radius, p units), ba how fast it moves (p units a second)
uniform sampler2D u_far, u_near;       // LENS_SPLIT's, then LENS_GATHER's
uniform sampler2D u_apart;             // LENS_SPLIT's third: the two radii in its own pixels
uniform sampler2D u_reach;
uniform vec2  u_size;                  // of what is drawn into, pixels
uniform float u_step;                  // seconds between two sub-samples
#define TILE 8                         // half-size pixels

#ifdef LENS_SWEEP
out vec4 o;
void main(){
    ivec2 at = ivec2(gl_FragCoord.xy);
    vec4 c = texelFetch(u_light, at, 0);
    vec2 v = texelFetch(u_guide, at, 0).ba * (0.5 * u_size.y * u_step);          // pixels from one sub-sample to the next
    float l = length(v);
    o = c;
    if(l < 0.6) return;
    int n = int(clamp(ceil(1.3 * l), 3.0, 28.0));
    v *= min(1.0, 64.0 / l);
    vec4 s = vec4(0.0);
    float t = 0.0;
    for(int k = 0; k < n; k++){
        vec2 uv = (vec2(at) + 0.5 + v * ((float(k) + 0.5) / float(n) - 0.5)) / u_size;
        float w = smoothstep(0.30, 0.75, dot(textureLod(u_guide, uv, 0.0).ba * (0.5 * u_size.y * u_step), v) / dot(v, v));    // what stands beside it is not drawn along
        s += w * textureLod(u_light, uv, 0.0);
        t += w;
    }
    if(t > 0.0) o = s / t;
}
#endif

#ifdef LENS_SPLIT
layout(location = 0) out vec4 o_far;
layout(location = 1) out vec4 o_near;
layout(location = 2) out vec2 o_apart;
void main(){
    ivec2 at = 2 * ivec2(gl_FragCoord.xy), most = textureSize(u_light, 0) - 1;
    o_far = o_near = vec4(0.0);
    vec2 r = vec2(0.0), t = vec2(1e-5);
    for(int k = 0; k < 4; k++){
        ivec2 q = min(at + ivec2(k & 1, k >> 1), most);
        vec3 c = texelFetch(u_light, q, 0).rgb;
        vec2 g = texelFetch(u_guide, q, 0).rg * (0.5 * u_size.y), w = smoothstep(vec2(0.2), vec2(1.0), g);
        o_far += 0.25 * w.x * vec4(c, 1.0);
        o_near += 0.25 * w.y * vec4(c, 1.0);
        r += g * w;
        t += w;
    }
    o_apart = r / t;
}
#endif

#ifdef LENS_REACH
uniform int u_wide;                    // 0: the most in a tile; else the most that reaches it from this many tiles round
out float o;
void main(){
    ivec2 at = ivec2(gl_FragCoord.xy);
    o = 0.0;
    if(u_wide == 0){
        ivec2 most = textureSize(u_apart, 0) - 1;
        for(int y = 0; y < TILE; y++) for(int x = 0; x < TILE; x++) o = max(o, texelFetch(u_apart, min(at * TILE + ivec2(x, y), most), 0).g);
        return;
    }
    ivec2 most = textureSize(u_reach, 0) - 1;
    for(int y = -u_wide; y <= u_wide; y++) for(int x = -u_wide; x <= u_wide; x++){
        float r = texelFetch(u_reach, clamp(at + ivec2(x, y), ivec2(0), most), 0).r;
        if(r > (length(vec2(x, y)) - 1.5) * float(TILE)) o = max(o, r);
    }
}
#endif

#ifdef LENS_GATHER
layout(location = 0) out vec4 o_far;
layout(location = 1) out vec4 o_near;
vec2 spiral(float k, float n){ float a = 2.39996323 * k; return sqrt((k + 0.5) / n) * vec2(cos(a), sin(a)); }
float taps(float r){ return floor(clamp(8.0 + 1.1 * r * r, 24.0, 148.0)); }
void main(){
    vec2 at = gl_FragCoord.xy, uv = at / u_size;
    // behind the focus: what lies within this place's own blur and is as far out of focus as it is from here
    float r = textureLod(u_apart, uv, 0.0).r;
    vec4 s = texelFetch(u_far, ivec2(at), 0);
    if(r > 0.4){
        float n = taps(r), lod = max(0.0, log2(r * sqrt(3.14159265 / n) * 0.8));
        for(float k = 0.0; k < n; k++){
            vec2 d = r * spiral(k, n), q = (at + d) / u_size;
            s += textureLod(u_far, q, lod) * clamp(textureLod(u_apart, q, lod).r - length(d) + 1.0, 0.0, 1.0);
        }
    }
    o_far = s.a > 1e-4 ? vec4(s.rgb / s.a, 1.0) : vec4(0.0);
    // before it: everything near whose blur reaches here, as thin as it is spread
    r = textureLod(u_reach, uv, 0.0).r;
    s = vec4(0.0);
    if(r > 0.5){
        float n = taps(r), lod = max(0.0, log2(r * sqrt(3.14159265 / n) * 0.8));
        for(float k = 0.0; k < n; k++){
            vec2 d = r * spiral(k, n), q = (at + d) / u_size;
            float own = max(textureLod(u_apart, q, lod).g, 0.7);
            s += textureLod(u_near, q, lod) * (clamp(own - length(d) + 1.0, 0.0, 1.0) * min(r * r / (own * own), n) / n);
        }
    }
    o_near = s / max(1.0, s.a);
}
#endif

#ifdef LENS_COPY
out vec4 o;
void main(){ o = texelFetch(u_light, ivec2(gl_FragCoord.xy), 0); }
#endif

#ifdef LENS_JOIN
out vec4 o;
void main(){
    ivec2 at = ivec2(gl_FragCoord.xy);
    vec2 uv = gl_FragCoord.xy / u_size;
    vec4 c = texelFetch(u_light, at, 0), f = textureLod(u_far, uv, 0.0), n = textureLod(u_near, uv, 0.0);
    float r = texelFetch(u_guide, at, 0).r * 0.5 * u_size.y;
    c.rgb = mix(c.rgb, f.rgb / max(f.a, 1e-4), smoothstep(0.02, 0.3, f.a) * smoothstep(0.7, 2.6, r));
    n *= min(1.0, 2.0 * n.a) / max(n.a, 1e-4);                                   // half of it covers its own edge: inside that nothing sharp is left to show through
    o = vec4(c.rgb * (1.0 - n.a) + n.rgb, c.a);
}
#endif
