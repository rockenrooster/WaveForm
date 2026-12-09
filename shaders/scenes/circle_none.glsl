/* meta
{"title": "Circle: none", "family": "circle", "roles": ["circle"], "energy": 1, "demo_palette": "static"}
*/
// circle_none -- no spectrum ring: the disc, its rim and the shared effects (rays, dust, shock
// rings, shade), each as much as the world's ring_fx asks for. For worlds whose own geometry
// carries the music around the cover (eclipse, mandala, blob, vinyl, saturn), and for every song
// when config.toml [look] circle = false.

vec4 scene(vec2 p, vec2 uv){
    return circle_finish(vec3(0.0), 0.0, p - u_disc.xy, u_disc.z);
}
