/* meta
{"title": "Sync test", "family": "abstract", "roles": [], "energy": 1, "demo_palette": "mono"}
*/
// _sync -- test scene, never picked (leading underscore). The frame is white in proportion to
// u_kick, which lets tests/acceptance.py check audio/video sync on the encoded file.
vec4 scene(vec2 p, vec2 uv){ return vec4(vec3(u_kick), 1.0); }
