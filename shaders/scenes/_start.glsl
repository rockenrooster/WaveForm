/* meta
{"title": "Start test", "family": "abstract", "roles": [], "energy": 1, "demo_palette": "mono", "lead_in": 1.0}
*/
// _start -- test scene, never picked (leading underscore). Black until the song's first sound, white from there on: a second of it at the least comes before that
// sound (meta "lead_in"), so that the pipeline's test can check that picture and sound of the encoded file begin together.
vec4 scene(vec2 p, vec2 uv){ return vec4(vec3(step(u_begins, u_time)), 1.0); }
