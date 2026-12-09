#version 330 core
// Bloom upsample: 3x3 tent of the smaller level, alpha-blended into the larger one
// (dst = mix(dst, up, u_r)). Lerping keeps the result normalised whatever the level count.
uniform sampler2D u_tex;
uniform vec2  u_texel;       // 1 / source size
uniform vec2  u_inv_dst;     // 1 / destination size
uniform float u_r;
out vec4 o;

void main(){
    vec2 uv = gl_FragCoord.xy * u_inv_dst, t = u_texel;
    vec3 c = texture(u_tex, uv).rgb * 4.0;
    c += (texture(u_tex, uv + vec2(t.x, 0)).rgb + texture(u_tex, uv - vec2(t.x, 0)).rgb
        + texture(u_tex, uv + vec2(0, t.y)).rgb + texture(u_tex, uv - vec2(0, t.y)).rgb) * 2.0;
    c += texture(u_tex, uv + t).rgb + texture(u_tex, uv - t).rgb
       + texture(u_tex, uv + vec2(t.x, -t.y)).rgb + texture(u_tex, uv + vec2(-t.x, t.y)).rgb;
    o = vec4(c / 16.0, u_r);
}
