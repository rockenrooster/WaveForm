// sim.glsl -- for a look with a simulation (meta "sim", docs/SCENES.md section 1f), after common.glsl in every program of it.
//
// A grid of cells, each with one or two vec4 of the look's own meaning, goes forward tick by tick from the song's first moment. The look
// writes the tick of one cell, under #ifdef WF_SIM:
//
//     void tick(ivec2 c, out vec4 a, out vec4 b)
//
//   c: the cell. cell(c), cell1(c): what a cell held a tick ago, both fields; past the grid's edge, the edge. Everything is 0 before the
//   first tick (u_tick 0). The music is the frame's the tick belongs to (all of common.glsl's uniforms and spec()), u_time the tick's own
//   moment, u_late how far that is from the frame's (0 or less): a hit is u_hits[k].x + u_late old.
//
// scene() and particle() read it with held() and swell(). Every frame's state is the same however it was come to: a still is the video's.

uniform sampler2D u_sim, u_sim1;       // the two fields
uniform vec4  u_sim_size;              // cells across, cells up, one over each
uniform float u_ahead;                 // seconds from the state's moment to this sub-sample's: what moves goes on by it

vec4 cell(ivec2 c){ return texelFetch(u_sim, clamp(c, ivec2(0), ivec2(u_sim_size.xy) - 1), 0); }
vec4 cell1(ivec2 c){ return texelFetch(u_sim1, clamp(c, ivec2(0), ivec2(u_sim_size.xy) - 1), 0); }
vec4 held(vec2 at){ return textureLod(u_sim, at, 0.0); }                         // at: 0..1 over the grid
vec4 held1(vec2 at){ return textureLod(u_sim1, at, 0.0); }

// A liquid's surface at a place (0..1 over the grid), without a trace of its cells: x how high it stands, yz its slope over the grid's width and
// height (per 1 of `at`), w how fast it rises. For a state that holds height and speed in x and y, as water() and syrup() do.
vec4 swell(vec2 at){
    vec2 g = at * u_sim_size.xy - 0.5, i = floor(g), f = g - i, e = 1.0 - f;
    vec2 w0 = e * e * e / 6.0, w1 = 2.0 / 3.0 - 0.5 * f * f * (2.0 - f), w2 = 2.0 / 3.0 - 0.5 * e * e * (2.0 - e), w3 = f * f * f / 6.0;    // a cubic B-spline ...
    vec2 d0 = -0.5 * e * e, d1 = 0.5 * f * (3.0 * f - 4.0), d3 = 0.5 * f * f, d2 = -(d0 + d1 + d3);                                          // ... and its slope
    vec4 wx = vec4(w0.x, w1.x, w2.x, w3.x), dx = vec4(d0.x, d1.x, d2.x, d3.x), wy = vec4(w0.y, w1.y, w2.y, w3.y), dy = vec4(d0.y, d1.y, d2.y, d3.y);
    vec4 s = vec4(0.0);
    for(int y = 0; y < 4; y++){
        vec3 row = vec3(0.0);
        for(int x = 0; x < 4; x++){
            vec2 c = cell(ivec2(i) + ivec2(x - 1, y - 1)).xy;
            float h = c.x + c.y * u_ahead;
            row += vec3(h * wx[x], h * dx[x], c.y * wx[x]);
        }
        s += vec4(row.x * wy[y], row.y * wy[y], row.x * dy[y], row.z * wy[y]);
    }
    return vec4(s.x, s.yz * u_sim_size.xy, s.w);
}

#ifdef WF_SIM
uniform float u_tick;                  // the tick's number
uniform float u_tick_dt;               // how long it is, seconds
uniform float u_late;

// How a cell stands against those round it (the same whichever way the grid runs), field 0's x and y.
vec2 bend(ivec2 c){
    vec2 s = cell(c).xy;
    vec2 near = cell(c + ivec2(1, 0)).xy + cell(c - ivec2(1, 0)).xy + cell(c + ivec2(0, 1)).xy + cell(c - ivec2(0, 1)).xy;
    vec2 far_ = cell(c + ivec2(1, 1)).xy + cell(c + ivec2(1, -1)).xy + cell(c + ivec2(-1, 1)).xy + cell(c - ivec2(1, 1)).xy;
    return (4.0 * near + far_ - 20.0 * s) / 6.0;
}
// Water, x its height and y how fast it rises, one tick on. fast: how far a long wave runs in a second, cells. taut: the skin of it, by which the
// shortest ripples run ahead of the long ones as they do round a drop of rain (cells squared a second). calm: how much of its movement is
// gone in a second. push: what lifts it here, cells a second a second. It stays whole while fast * u_tick_dt < 0.6 and taut * u_tick_dt < 0.2.
vec2 water(ivec2 c, float fast, float taut, float calm, float push){
    vec2 s = cell(c).xy, b = bend(c);
    float ring = cell(c + ivec2(2, 0)).x + cell(c - ivec2(2, 0)).x + cell(c + ivec2(0, 2)).x + cell(c - ivec2(0, 2)).x
               - 8.0 * (cell(c + ivec2(1, 0)).x + cell(c - ivec2(1, 0)).x + cell(c + ivec2(0, 1)).x + cell(c - ivec2(0, 1)).x)
               + 2.0 * (cell(c + ivec2(1, 1)).x + cell(c + ivec2(1, -1)).x + cell(c + ivec2(-1, 1)).x + cell(c - ivec2(1, 1)).x) + 20.0 * s.x;
    float v = (s.y + u_tick_dt * (fast * fast * b.x - taut * taut * ring + push)) * exp(-calm * u_tick_dt);
    return vec2(s.x + u_tick_dt * v, v);
}
// Something thick, x its height and y how fast it rises: what pushes lifts it into round hills at once, and they lean into each other and sink as
// honey does. fast: how hard its skin pulls it flat. thick: how much a place drags its neighbours along (cells squared a second; thick * u_tick_dt
// < 0.3). heavy: how fast it comes to rest at no height at all, a second. calm: how much of its movement is lost in a second. push as water()'s.
vec2 syrup(ivec2 c, float fast, float thick, float heavy, float calm, float push){
    vec2 s = cell(c).xy, b = bend(c);
    float v = (s.y + u_tick_dt * (fast * fast * b.x + thick * b.y - heavy * heavy * s.x + push)) * exp(-calm * u_tick_dt);
    return vec2(s.x + u_tick_dt * v, v);
}

// Cloth, a point a cell: field 0 where it is (xyz; w 0: it is held fast), field 1 how it moves. One tick of a point: `force` (weight, wind) carries
// it on, then the threads to the points round it draw it back, one look at each a tick ("Small Steps in Physics Simulation", Macklin and others,
// 2019): the more ticks a second, the less it stretches (960 for a hundred cells). rest: a thread's length between two cells. calm: how much of its
// movement is lost in a second. The look puts the points where they begin at u_tick 0.
vec3 cloth_goes(ivec2 c, vec3 force){ vec4 p = cell(c); return p.w > 0.0 ? p.xyz + u_tick_dt * (cell1(c).xyz + u_tick_dt * force) : p.xyz; }
void cloth(ivec2 c, vec3 force, float rest, float calm, out vec4 a, out vec4 b){
    const ivec2 to[12] = ivec2[12](ivec2(1, 0), ivec2(-1, 0), ivec2(0, 1), ivec2(0, -1), ivec2(1, 1), ivec2(-1, 1), ivec2(1, -1), ivec2(-1, -1),
                                   ivec2(2, 0), ivec2(-2, 0), ivec2(0, 2), ivec2(0, -2));
    a = cell(c);
    b = vec4(0.0);
    if(a.w <= 0.0) return;
    vec3 p = cloth_goes(c, force), back = vec3(0.0);
    float n = 0.0;
    for(int k = 0; k < 12; k++){
        ivec2 q = c + to[k];
        if(any(lessThan(q, ivec2(0))) || any(greaterThanEqual(q, ivec2(u_sim_size.xy)))) continue;
        float tight = k < 4 ? 1.0 : k < 8 ? 0.45 : 0.12;                 // along the threads, across them, and against folding
        vec3 d = p - cloth_goes(q, force);
        float l = max(length(d), 1e-6), over = l - rest * length(vec2(to[k]));
        back -= tight * (cell(q).w > 0.0 ? 0.5 : 1.0) * over / l * d;
        n += tight;
    }
    p += 1.7 * back / max(n, 1.0);
    a.xyz = p;
    b.xyz = (p - cell(c).xyz) / u_tick_dt * exp(-calm * u_tick_dt);
}
#endif
