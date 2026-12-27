# Scenes: authoring guide

A scene is one file, `shaders/scenes/<id>.glsl`. Drop a file in that folder and it exists:
the preview tool, the picker and the renderer all discover it by scanning the folder.
Files whose name starts with `_` are never picked (retired or test scenes; `_disctest` and `_sync`
are used by the engine's tests, `engine\gpu\tests\scenes.rs` and `engine\cli\src\pipeline.rs`). Ring styles are `circle_*.glsl` (role `"circle"`).

## 1. Contract

```glsl
/* meta
{"title": "Ocean", "family": "nature", "roles": ["main"], "energy": 1, "mood": [0.10, 0.30],
 "demo_palette": "deepsea", "affinity": ["sea", "ocean"], "post": {"bloom": 0.9},
 "disc": [0.0, 0.20, 0.27], "rings": ["wave", "spikes"], "ring_fx": {"shade": 0.0, "dust": 0.0}}
*/
vec4 scene(vec2 p, vec2 uv) { ... return vec4(linear_hdr_rgb, disc_visibility); }   // see 1b
```

`shaders/lib/common.glsl` is prepended to every scene. Read it once: it declares every uniform
and helper (`pal`, `palc`, `spec`, `specAt`, `wave`, `fbm`, `fbm3`, `tnoise`, `curl`, `stars`,
`ray`, `glow`, `ign`, hashes, a few SDFs). A scene never declares uniforms of its own.

| meta key | meaning |
|---|---|
| `title` | Display name. |
| `family` | `spectrum`, `space`, `nature`, `geometry`, `fluid`, `abstract`. The picker avoids pairing main and drop scenes of the same family. |
| `roles` | `["main"]`, `["drop"]` or both. Drop scenes must read as *more* than a main scene. A new world starts as `["pick"]`: it is in the app's Pick gallery and can be asked for by name, but "Fits each song" never chooses it until the owner says it may and it becomes `["main"]`. Others: `test` (in testing: not in the app at all, not even Pick, and not rendered; `waveform-engine preview` still draws it), `optin` (Default's versions: Emblem, Default v2, Default v3; a look of the badge's own that is not one of them, such as Glasswing or Cymatics, is `pick`), `legacy` (retired, shown last), `circle` (ring styles). |
| `energy` | 1 calm, 2 medium, 3 intense. A drop scene is never calmer than its main scene. |
| `feedback` | `true` if the scene reads `u_prev`. It is then rendered with 1 sub-sample and keeps state. |
| `demo_palette` | Palette the contact sheet uses for this scene. |
| `affinity` | Lower-case words, the obvious ones only. With `title_pairing` on (off by default), a song whose title has one at a word start gets this scene. |
| `mood` | `[energy, brightness]`, 0..1: where the picker places the scene (`docs/ART_DIRECTION.md` section 6). |
| `disc`, `rings`, `ring_fx` | The album cover's disc and the ring around it: section 1b. |
| `disc_light` | A channel scene can light its badge by writing RGB gain behind it (Glasswing, `default_v4`; Cymatics, the water's light on the badge's rim; section 1b). Off by default. |
| `disc_meter` | A channel scene can play the badge's own equalizer (section 1b, "Lighting a badge"), and nothing else of the light: Emblem, Default v2 and v3, Eclipse II, Kintsugi. A scene that prints the badge itself (`badge_print`, Saturn) needs it too: without it the bars stand still as they are printed. Off by default. |
| `clock` | `[a, b, c]`: the look runs a clock of its own, `u_clock` (`gl.clock`). Its pace against real time is `a + b` x the musical clock's pace while the song is not in a drop (the musical clock, `u_flow`, runs 0.4 in a calm passage and 1.6 in the hardest), and `c` inside a drop, easing from one to the other as the drop comes and goes. For things that should drift while the music is calm and race in a drop. Used by `magnetar` for the rotating field and by `default_v4` (`[0.094, 0.201, 1.0]`: its wings move a fifth as fast in a calm passage as in a drop; the owner: "the slow wing flow in calm parts like v1 does"). Not for something that travels on through the change of pace: `cymatics` had one, and when a drop ended every wave on its way slowed down where it was (the owner: "I see the rough waves literally slow down instead of dissipating normally"); its water runs on real time. Without it `u_clock` is `u_flow`. |
| `ring_hold` | Seconds the newest main drop's row stays in `u_hits` (`gl.hits_at`), after the others, for a world whose drop sends out something that travels further than a ring lives (2.25 s). Only `cymatics` (6.5: its wave train runs on until the last of it has left the frame; the owner: "ripples should continue until they are off screen especially during drops"). Without it the row goes with its ring, as always. |
| `soft_rise` | Seconds over which a soft drop (a drop with no ring) comes in: the world's drop light (`u_drop`, `u_impact`, `u_big`) and the engine's flash, bloom, colour fringe and drop zoom swell in over that long, and a build-up lets go over it, where a drop lands in one frame (`gl.Engine.frame`). Main drops are untouched. Only `nebula` (0.175): the owner, of its soft drop's flash, "should be more soft/gradual", "only for nebula"; from drafts, 0.35 "too soft" (no flash left at all) "and a tiny bit more brightness", 0.1 "too quick". The fade is a main drop's, timed from the drop's start, so a longer rise also means a lower, shorter peak. |
| `solid` | The look has solid things: the name of what makes them, a module of `engine\core\src` (section 1d): `kintsugi`, `heartwood`. |
| `post` | Overrides for `gl.POST`: `bloom`, `threshold`, `exposure`, `vignette`, `ca`, `grain`, `sat`, `contrast`, `punch` (the house zoom-in on each kick, times this; `0` in a world whose camera flies, such as `cubes`, where it reads as the camera jolting forward on the beat; a drop's zoom stays unless `punch_impact` is `0` too, as in `singularity`, where any whole-scene zoom reads as camera shake), `flash` (the white flash on a drop, times this; `voltage` 0.30: its own strikes are the flash, and the full one turned the dark behind them grey). |

What a scene does **not** do: tone mapping, gamma, bloom, vignette, grain, chromatic aberration,
fades, the drop flash, the kick zoom-punch, the title. The engine adds those to every scene
(`gl.HOUSE`), which is why the scenes feel like one family.

## 1b. Disc, ring and visibility

Every world is built around the album cover in a disc (`docs/ART_DIRECTION.md` section 3). The
engine draws the ring layer (`circle_<style>.glsl`) and the cover; the world places them and
may stand in front of them.

```json
"disc": [0.0, 0.20, 0.27],
"rings": ["wave", "spikes"],
"ring_fx": {"shade": 0.0, "rays": 0.6, "dust": 0.0, "shock": 0.5, "rim": 1.0, "reach": 1.0, "pulse": 1.0}
```

| meta key | meaning | default |
|---|---|---|
| `disc` | centre x, y and resting radius, `p` units (y up, frame height 2) | `[0, 0, 0.36]` |
| `rings` | ring styles this world accepts, first = the preview default. `"none"`: disc, rim and shared effects only | all five: bars, wave, dots, scope, spikes |
| `ring_fx` | `shade` dark halo behind the ring, `rays` light from behind the disc, `dust` outward motes, `shock` kick and drop rings, `rim` lit edge lines, `reach` ring length, `pulse` how much the disc swells | shade 0.6, the rest 1 |

A typo in these keys stops the render with the scene's name (`gl.disc_spec`).

Uniforms and helpers (in `common.glsl`, for the world and the ring layer alike):

- `u_disc.xy` centre, `u_disc.z` radius this frame (already swollen by bass and kick, times
  `pulse`), `u_disc0` resting radius. Put anything that hugs the disc on `u_disc.z`, so it moves
  with the cover.
- `disc_sd(p)`: signed distance to the disc edge, negative inside.
- `disc_art(p)`: the cover as it sits in the disc, linear rgb, darker toward the rim. Feed it a
  mirrored or rippled `p` for reflections, and mask it yourself (`disc_sd(q) < 0`). Safe in branches.
- `coppered(c, a)`: a warm colour turned up to `a` radians towards copper, stopping short of red. A look must not add pink
  or blue to a gold cover (the owner, 2026-12-21). Where a look opens a cool cover's hue up into its neighbours, a warm one
  gets `coppered(C_MID, 0.2)` for the deep light and `C_HI`, its own second colour, beside it. `warm_covers_keep_their_colours`
  (`engine\gpu\tests\scenes.rs`) draws every look in the app on a gold cover (not Voltage: its violet sparks are approved);
  add one that turns hues to its `TURN`.
- `u_fx`, `u_fx2`: the lerped `ring_fx`, read by the ring layer only.
- `u_voice`, `u_syllable`, `u_lean`, `u_notes[5]`: the voice or lead, where a syllable of it begins, the side the sound is on, the notes that
  sound (`analysis\lead.rs`). Every look has the engine's own answer to them without asking: the notes stand out in `spec()`, the glow
  breathes with the voice. Use these for more than that. A look that follows them by itself (Voltage) gets none of the engine's.
- `wf_ear`, `ear(x)`: in stereo (`[react] stereo`, off unless chosen) `spec()`, `specAt()` and `specSoft()` give what plays on the pixel's
  own side of the disc. Nothing to do in most looks. Say `wf_ear = ear(x)` with one `x` for a thing that is one piece across many
  pixels (a petal: `mandala_ii`), and in the point and solid stages, which hear both sides until they are told where they are
  (`magnetar`'s spray, `kintsugi`'s slivers), or the two stages draw one thing in two sizes. Read the spectrum's texture with
  `specTex(at, lod)`, never `texture(u_spec, ..)`: its second channel is the side.

The world's alpha is **disc visibility**: `return vec4(rgb, vis)`. 1 = cover and ring show,
0 = this pixel of the world is in front of them (a ridge, a tower, a cloud, Saturn's ring), in
between blends (a glass highlight). The engine applies it to the ring layer (bloom and composite)
and to the cover. Keep at least 88 % of the cover visible at all times; the engine's tests
check it on the synthetic drop. Do not draw the cover yourself, and do not draw over the disc
expecting it to show: inside the disc the ring layer is opaque and the cover sits on top.

**Lighting a badge.** A channel scene with `"disc_light": true` can use the pixels hidden behind the
opaque disc as a light map. When `u_badge_light` is nonzero, return three numbers there and alpha 1, at
least two pixels inside the edge. Red is a gain on the badge as it is printed (1 leaves it as drawn, 0
hides it). Green and blue add light in the badge's two ink colours, its left side's and its right side's
(`cover._meter_colors` reads them from the badge in the song's colours). The compositor applies all three
to the badge alone, after the grade, and fades them out at the rim. Mode 1 is the radial lighting of
Glasswing (`default_v4`), for any badge. Mode 2 is for a badge with an equalizer printed above and below
its wordmark (`cover._stacked_bars`; the StaticTrapeze badge): `meter` in `default_v4.glsl` hides the
printed bars under a dark plate and draws them again as 27 columns of LEDs that the music plays. Each
column reads one band and has one level across its whole width, and is as tall as that band is loud, up
to 18 rows or to the badge's own ring. The rails, the pitch and the plate's outline are that badge's (the
`M_` constants). `engine\gpu\tests\scenes.rs` measures the fill on a dark badge: every column lit from the
bottom up, and no light outside the lit LEDs but their small glow. With an album cover, no badge or no
ring layer the mode is 0. Draw the usual dark disc there.
Mode 2 is played only for a song whose own colours have it played (`user.json [colors]` "equalizer", the Colors
sheet's "Play its equalizer"; off unless chosen, since the layout is one badge's), and then in every Default look: `meter`, its `M_` constants and
helpers are in `lib/common.glsl`. Glasswing passes its own radial light as the gain; a scene with `"disc_meter": true`
(Emblem, Default v2, v3) returns `vec4(meter(d / R, 1.0), 1.0)` under the disc when `u_badge_light` is 2 and draws as
before otherwise. With the switch off Glasswing is mode 1 for every badge. `engine\gpu\tests\scenes.rs` checks the switch
and measures the fill in all four.

**Laying the badge on something of the look's own.** The disc is flat and lies over the picture. A look in which the badge has to be
part of a thing (Saturn: the planet's own face) reads the disc's picture itself: `badge_print(q, px)` gives it at `q`, in the badge's own
space (its radius is 1), as linear light and coverage, with its equalizer playing when the song has it play; `px` is a pixel's size
there. Work `q` out by angles on a globe, as Saturn's `sealed()` does, and not by what the pixel is off the middle, or it is a sticker. Then
light it as the thing is lit, let the thing's own detail run on where it is dark, and dim what it lies on a little round its letters. The meta says
`"disc_art": "emblem"` (it gets the badge), `"disc_meter": true` (its bars play) and `"cover": "world"`, and the scene returns alpha 0
everywhere, so that no second badge is laid over it. Its `disc` is where the badge is and how large it is at its middle: the picture of the badge is made for
that size, so a badge that bulges needs a larger one than its outline, or its letters are soft. A song that has its cover in the middle has it there instead.

**A badge on the look's own object, when a song wants it** (meta `"wrap"`; Appearance, "Lay it on the object"; `[colors]` "wrap"). A look with
an object of its own can have the song's badge laid on that instead of in its disc. `"wrap": 0.42` says that it can, and how large (p units) the badge is
there at its middle, which is what its picture is made for. All the code for it stands under `#ifdef WF_WRAP`: the engine compiles the look a second time for
such a song, so without it the look stays the same to the bit (`the_looks_that_lay_the_badge_on_their_object` holds a look to that). There the look
draws the badge and returns alpha 0 over the object. For a ball, `badge_ball(q, px, mid, lat, lon)` (`common.glsl`) gives the surface, the badge on it as
a map lies on a globe, and how much print is near; `badge_laid(ball, body, day, own)` puts it on the body. `u_art` stays the cover; with
`"wrap_ground": true` it is the badge (Orbit: the ground is the badge). `"wrapped": true` beside it: always, with no switch (Revolution's
label). `"wrapped": "own"`: when there is a badge of the user's own (Settings' or one the song picks), and the look without `WF_WRAP` when there is none (Faultline: the badge in the gap, or
the cover). Where the badge is not laid at `u_disc`, say how large a pixel is in its space in `wf_meter_px`, or its LEDs are drawn as coarse as there.
Straight, unless the thing it lies on leans (the owner: "the looks that are not off kilter should be not off kilter").

Look-dev, in PowerShell, in this folder (`waveform-engine` below is `.\engine\target\release\waveform-engine.exe`;
`.\build.ps1 -ExeOnly` builds it, once: a changed scene needs no build). Every command shows world + ring +
cover, colours from the song's cover:

```powershell
waveform-engine preview still  myscene --at calm|groove|drop|<seconds> [--song "Sea of Glass"]
waveform-engine preview still  myscene --res 960x540 --out previews/wip/myscene_1.jpg
waveform-engine preview strip  myscene --at 53 --step 0.033 --n 8
waveform-engine preview review myscene [--song S] [--others "A,B,C"]   # previews/review/myscene.jpg
waveform-engine preview covers myscene                                 # previews/review/myscene_covers.jpg
waveform-engine preview qa --scenes myscene [--song "Sea of Glass"] [--where 3]
```

Options on every command: `--ring <style|none|auto>` (auto: the first of `rings`),
`--palette cover|demo|<name>`, `--no-disc` (the world alone), `--badge <picture>` (this one in the middle; `cover`: the song's
cover), `--bars` (its printed equalizer plays), `--res WxH`, `--seed`, `--song`,
`--out` (`.jpg` = JPEG). Song analysis is cached in `.cache/`, so the second still of a song
takes about a second. Default output names contain the scene id, so parallel runs do not collide.
`shaders/scenes/_disctest.glsl` is a minimal working example of all of the above.

## 1c. Optional light particles

For a field of moving points with many overlaps, the GPU can draw each point once. Set
`"particles"` to the number of vertices (up to 2,000,000) and provide both stages in the same scene file.
With this option the engine compiles the common library and your scene twice. Keep fragment-only
operations such as derivatives in the fragment branch.

```glsl
// With "particles": 512 in the scene metadata
#ifdef WF_VERTEX
void particle(int id, out vec2 p, out float radius, out vec3 light){
    float a = TAU * float(id) / 512.0 + 0.35 * u_clock;
    p = u_disc.xy + vec2(cos(a), sin(a)) * (u_disc.z + 0.17);
    radius = 0.003;
    light = C_MID * (0.2 + specSoft(abs(sin(a)), 0.0, 2.0));
}
#else
vec4 scene(vec2 p, vec2 uv){ return vec4(C_BG, 1.0); }
#endif
```

- The zero-based ID is stable across frames and seeks. Both stages see the same uniforms for each
  sub-sample. Use `textureLod` for an explicit texture footprint in the vertex stage.
- Supply the center and Gaussian radius in scene units. The intensity falls to 1/e at that radius.
  The renderer applies jitter, filters small points for the pixel grid and caps the radius at 14 pixels.
  A radius of zero skips the point. For a broad glow, let bloom or the scene background carry it.
- The pass adds linear RGB before bloom and leaves visibility unchanged. It has no depth buffer.
  Account for perspective, foreground occlusion and the badge's light map in your scene. A point
  whose center leaves the screen is clipped, so soften large, bright points near the edge.
- With `"lens"` (section 1e) none of that is your work: points hide behind things, are drawn as the way they fly, are discs
  out of focus, may be large and are not clipped at the edge. Use it for a new look.

**Magnetar** (`magnetar.glsl`) uses this for six twisted sheets of luminous dust. Dense samples on
selected curves form continuous filaments. The spectrum at the badge releases sparks, while older
notes travel around the sheets. Its clock slows in quiet passages. The expanding shell uses the
main drop's real age so it travels independently of the field. Choose it through **Look → Pick**.

**Gargantua** (`periapsis.glsl`: "Periapsis" until it was finished, its id stays; **Look → Pick**) draws the black
hole and inlet in one fragment pass. `lens()` follows a bent ray through two crossings of the disk. `foreground()`
lays 21 gas currents over those images. Keep the near side wide enough to reach both edges, even in the quiet pose.
Each current shades the light behind it and catches light on its exposed fibres. Fixed radii keep the detail in place
across shutter samples. The camera and rotation use only the integrated clock.

`note()` reads 60 Hz history in seconds. Light travels out across the disk and spirals in along the shadow
in `infall()`. Broader pitch history lifts the front gradually. Bass attacks travel across it and disturb
the reflection. Only a main drop sends a compression wave through the lens and over the water. The flight
marks song progress. The cover supplies light behind the stars and follows Size and Brightness.

A glow added over the whole picture also lands on the hole's shadow and turns it grey. The pulse at the
approaching limb (`strike`, on every kick and at a drop) keeps 0.22 of its light inside the shadow (`veil`),
so the hole stays the darkest part of the frame when a drop lands. Check it in frames 0.05 s apart through a
drop.

A hairline inside the ring carries the waveform (the owner's choice, from a second version they rejected). A local
variable named like a function of `common.glsl` hides it inside that function: `lens()` has its own `wave` (the drop's
front), so the line reads `wave()` through `hum()`, outside `lens()`. `dev checks` does not compile a scene;
the engine's GPU tests do (all of them). A change asked for in percent is set by what the picture shows: the gas's gain
in drops (`shine()`) is 1.38 on its light so that drop frames show 1.24 to 1.29 times the light (the tone curve takes
the rest), and the hairline's wave is 0.0127 so that it is 0.75 of the second version's in pixels (this hole is drawn
larger).

**Eclipse II** (`eclipse_ii.glsl`, **Look → Pick**) draws its streamers, loops and sparks with it. They are worked out
round the badge's centre at its resting size and placed at the end (`placed()`), so lyrics can lift and shrink the whole
figure. The bead of sunlight burns over the badge's edge by taking its light from the disc's visibility there.

**Astrolux** (`astrolux.glsl`, **Look → Pick**) draws its ribbons, blade sparks, globe lattice, drop shockwave and dust
with it: 733,184 points in five pools. The fragment and vertex stages share one camera and the rings' rotations
(`camBasis`, `armillaryM1..3`, `proj3D`), so the points sit on the rings the fragment stage draws.

**Voltage** (`voltage.glsl`) draws lines with it: samples along crooked paths. What that took:

- Everything that changes shape does so from frame to frame, never between the sub-samples of one frame (`frameTime`):
  motion inside a frame is drawn as copies side by side.
- `route` hands back how stretched the path is at each sample, so a line is as bright in its bends as on its straights,
  and `lineFlux` widens a sample that stands far from the next one: without it thin lines fall into dots.
- A wide glow follows the same path as the core. On a simpler path it stands beside it as a second, blurred line.

**A look that needs a memory.** A shader sees one frame. What Voltage's arcs do over time (strike, hold, let go, cool) is
worked out a song ahead in `engine\core\src\voltage.rs` and handed over as `u_discharge`, one block of vec4s a frame; the
engine (`engine\gpu\src\engine.rs`) builds it once a song for a scene that reads it. It works on the analysis' 60 Hz ticks, so every frame rate shows the same events and a
seek needs no run-up. `voltage::ROWS` and the array's size in `common.glsl` must agree (a test checks it).

What a look can know of the song without anything of its own, each worked out only for the looks that read it:

| uniform | what |
|---|---|
| `u_struck[2]` | the last kick and the last snare, clap or stab: its number, its age in seconds, how hard it was, the volume it landed in. For what starts on a hit and lives on; for more than the last one, `u_beats` |
| `u_drop_age` | seconds since the last drop began, a soft one too; 99 before the first |
| `u_drops` | the main drops alone: x how many there have been, y seconds since the last began (99: none yet), z how many the whole song has, w seconds until the next (99: none any more). For what a drop changes for good, and for what must be right at the last one (Volcano's summit) |
| `u_memory`, `u_grown` | the song so far, by pitch, written down by growth and not by seconds (`growth.rs`; Heartwood's blossoms light up where they were played) |
| `u_strange` | how strange the song's colours are to its cover: 0 they are made from it, 1 it has nothing of them (a violet cover given the colours of fire). A look that takes light from the cover mixes toward the palette by it, or the cover's hue stays on everything (`moonlight()` in Volcano) |
| `u_beats[12]` | the last kicks, newest first: seconds since each, how heavy it is, its number in the song (hash with it), how much of its light there is (`motion::beats_at`). For what a kick sets going and that takes its time: Volcano's rocks, Heartwood's swell. **What must feel on the beat asks the last one (`.w`)**: `.y` is 0.7 and more even for hits that the bass drowns, and what answers those looks off the beat, however exact it is (Volcano's lightning and lake) |
| `u_billow` | not of the song: a cube of billows, round heads and sharp creases, for smoke, ash and rock (`core\billow.rs`) |
| `u_land`, `u_spin` | the whole song as one strip, what is still to come too (`record.rs`; Revolution's record) |
| `u_eye[7]` | a camera flown by a plan of the whole song (`flight.rs`) |

**A camera with a plan.** `flight.rs` flies Revolution's: fifteen shots, each a place and a slow move of its own, and a kind of shot for every
part of the song (its opening, quiet stretches, builds, the moment a drop lands, a drop that goes on, the end). The seed deals them; of 48 deals it
flies the one with the fewest shots that look like the one before, that come twice or that go on for long. What makes it calm: at most 25
degrees a second (the way from one shot to the next takes as long as it is far), every move eases in and out, one that sets out before the last is over goes on from
where that is, and nothing ever stops dead (`held`). `waveform-engine dev flight [--seed 0.37] <songs>` prints every song's shots, the fastest turn and the
biggest jolt. Its tests hold every shot to having the badge or the needle in it, and say which of the two is in focus (`Pose::focus`, `u_eye[4].w`).
**The cover moves with the camera** in a look whose solid things say where it is (`place`, 1d): its disc is there on every frame, so `u_disc`, the ring
layer and the sprite follow.

## 1d. Optional solid things

A full-screen pass and points of light cannot draw an object that hides another one. With `"solid": "<name>"` a look
has triangles with a depth of their own (`engine\gpu\src\solid.rs`), drawn before the scene's pass in every sub-sample.
**Kintsugi** (`kintsugi.glsl`, `engine\core\src\kintsugi.rs`) uses it for 820 shards of lacquer, **Heartwood** (`heartwood.glsl`,
`heartwood.rs`) for a tree of some hundred thousand triangles: bark, 5,200 blossoms and the roots that hold the cover, **Volcano** (`volcano.glsl`, `volcano.rs`) for up to 8,192 stones that a mountain breaks into. A shape with that much detail belongs
here and not in a ray march: the first Heartwood was marched, and took an AMD card's compiler five minutes.

What makes them is a module of `engine\core\src`, listed by name in `MAKERS` (`solid.rs` there). It has:

- `geometry(seed)`: the vertices, twenty `f32` each, three a triangle, any order; the shader reads them as
  `in vec4 a_0 .. a_4`. And a table of vec4s, `u_table`, for whatever else the shaders must look up. Made once a render.
- `timeline(f, kick_weights)`: a `State` for every frame, sixteen rows of four: what the look remembers of the song,
  `u_state[16]` in every stage. A shader sees one frame; a thing that breaks and mends needs this. Work it out on the
  analysis' 60 Hz ticks, so every frame rate shows the same and a seek needs no run-up.
- `AGES`: which of those numbers count seconds. Inside a frame each sub-sample gets the state of its own moment: an age
  runs on, everything else moves on as it was moving (never toward something that only happens on the next frame). That is
  the motion blur.
- `MORE`, (row, column): where a frame says how many times the usual sub-samples it takes (1 to 6). Four copies of an
  edge side by side are a blur only while they lie close: ask for more in the few frames where things are quickest.
- `place`, if the look moves the cover in the picture: its middle and radius, from the frame's `State` (Heartwood's camera draws back as the
  tree grows).
- Numbers the shader has too (sizes of the table, where things stand) are checked against it by a test beside them
  (`the_shader_has_the_same_measures`): one that is changed on one side only draws something quietly wrong.

The scene's file holds the shaders beside `scene()`, whole, with their own `main()`:

| defined | stage | gives |
|---|---|---|
| `WF_SOLID_VERTEX` | vertex | `gl_Position`; shift it by `-2 * u_jitter / u_res` as the scene's pixels are |
| `WF_SOLID_FRAGMENT` | fragment | output 0: linear light, alpha 1; output 1: yours, alpha 1 (Kintsugi: the distance from the eye) |
| `WF_SOLID_VERTEX` and `WF_SHADE` | vertex | `gl_Position` from the look's lamp, for its shadows (`u_shade`, once a frame) |

- Edges are anti-aliased (4 or 8 looks a pixel) and resolved into `u_solid` and `u_solid_z`, mipmapped. What a pixel's looks
  did not hit counts as 0, so both are weighted by the coverage in `u_solid.a`: divide `u_solid_z` by it.
- **At an edge a pixel is shaded at its middle, which can lie outside the triangle.** A distance that is never negative comes
  out negative there, and an `exp(-d / 0.005)` of it is a white pixel that bloom turns into a flare. Clamp what you
  interpolate.
- `scene()` puts them in the picture: `texelFetch(u_solid, ivec2(gl_FragCoord.xy), 0)` over what is behind. Particles have both
  textures too, so a grain can go behind a solid.
- Two neighbours that share a curved edge with vertices of their own leave a hair of a gap. Let them overlap by a pixel
  while they are meant to be one. `engine\gpu\tests\kintsugi.rs` looks for gaps in the whole sheet.
- **Solids must not go through each other** (the owner, of Kintsugi's first draft: "lots of z fighting in the shards"). Random
  places, turns and leans for hundreds of pieces always do somewhere, and stills at half size do not show it. Give the motion
  a rule that keeps them apart whatever the numbers are: Kintsugi moves every middle straight out from one point, the farther
  the farther out it is, and turns the whole as one, so no piece ever lies over another seen from the front, and depth is free.
  Then measure it: `waveform-engine dev kintsugi-check` reads the pieces' places back from the vertex stage itself.
- **A fine bright edge that moves more than about 8 px a frame shows as separate lines**, which looks like z fighting too:
  ask for more sub-samples (`MORE`) by how quick things really are, or slow them down.
- **Heavy things have no jolts**: speed that starts or stops within a frame reads as an error, however well it sits on the
  beat. Let light carry the beat, and let the pieces follow with a swell (a rise of 0.15 s or more). What comes to rest needs
  no speed, and no change of speed, at its end (`glide` in `kintsugi.rs`).
- Judge finished video by numbers as well: the share of the picture that goes one way and straight back within a frame
  (flicker), and the biggest step in how much of it changes (a jolt). Kintsugi's return went from 14 % and 21 to 3 % and 2.
- Hold a shadow look-up against the surface's own slope (`shaded` in `kintsugi.glsl`), not one fixed bias: a leaning piece
  shades itself otherwise.

- **Solids and a simulation go together.** The solid stages can read `u_sim`, the simulation can read `u_table`, and `u_ahead` is how far their sub-sample is from that state (move by `speed * u_ahead`, or fast things
  have no blur). Volcano's module cuts its rock once a render, exactly: convex bodies halved by planes, each piece's faces its neighbours' own. A corner is not a place but where in the rock it lies (how far from the new
  ground up to the old, 0 to 1), and the vertex stage asks the look's own ground where that is; the pieces fill whatever hole the shader makes. Every fact both sides need (cells, plates, when each goes, a picture of
  the cracks) stands in the table, worked out in one place. A piece that is not there goes to `vec4(2, 2, 2, 1)`.
- **Something breaks well when it is whole first.** Volcano's summit used to go to pieces on the drop's frame, and that read as a mountain that dissolves ("too jarring", the owner). Now plates of it lift with its own skin on
  them, shaded by the very function that shades the mountain (`rock()`, told where the skin lies now and how it is turned: `MOVED`), part after a tenth of a second or three, and break up later still. For it to look closed
  the pieces must be cut exactly: a ball of faces pushed out to the planes between neighbours leaves gaps at every corner, and a fire behind them makes a net of light of it.
- Two triangles that share a side must halve it alike, or the skin gapes: `refine()` halves a side by that side's own length alone. Bend and roughen corners by where they are, so that both neighbours do the same.
- In a reflection the solids are not there by themselves. Far things in water: look `u_solid` up where the mirrored ray goes in the picture. One that comes down near by: turn its own part of the picture over, about its
  mirrored middle, and the two meet where it touches the water (`scene()` in Volcano, both).

## 1e. Optional: a lens

`"lens": ["depth", "focus", "streaks", "sweep"]`, any of them (`engine\gpu\src\lens.rs`, `shaders\post\lens.glsl`; the card that shows them all is
`_lens.glsl`). A look without it is drawn by the program it always was. With it `scene()` says more of its pixel than its light, and `particle()` of its
point, by setting these globals (`common.glsl`) before it returns; what is left alone is as if it were not there:

| | word | what it is |
|---|---|---|
| `wf_depth` | depth | how far off it is, in any measure as long as `scene()` and `particle()` use the same one. A point farther than what `scene()` shows is hidden, pixel by pixel, so half a glow can stand out from behind an edge |
| `wf_soft` | depth | over how much of that measure it fades (0: about 1 % of its distance). A little more for sparks that lie on a slope |
| `wf_blur` | focus | how far out of focus: the radius of its blur in p units, at most 0.12, less than 0 in front of the focus. `defocus(distance, focus, strength)` is a lens' own |
| `wf_sweep` | sweep | how fast what the pixel shows goes over the picture, p units a second. What lies between two sub-samples is filled in along it. For a surface that runs along itself: a record, a road, water |

- **"streaks"** needs nothing said. The engine asks `particle()` twice, for the moments the sub-sample's share of the shutter opens and closes, and draws the
  way between them with the light the point has. In `particle()` `u_time`, `u_flow` and `u_clock` are those moments; ages the engine hands out once a frame
  (`u_beats`, `u_drop_age`) are not, so add `u_time - u_dt * round(u_time / u_dt)` to them. For a longer way than the shutter's, as a photograph
  by night has it, add `0.045 * wf_shift / u_step` seconds to a point's age (Volcano).
- Out of focus a point is a disc with the light it had, a little brighter at its edge. A few near ones say how deep a picture is; many are dirt on the glass.
- The blur of surfaces is a gather at half size, behind and before the focus apart: what is sharp does not bleed into what is blurred behind it, and what
  is near and blurred covers what is behind it softly. About 2 ms at 1440p.
- Alpha (disc visibility) goes through the lens as it is. The ring layer and the badge's disc have no lens: a look whose picture is deep should be
  `"cover": "world"` or keep the disc's surroundings in focus.
- Say `wf_blur` by one distance for things and points alike, and keep it small: Revolution's macro shots have 0.02, Heartwood 0.006.

## 1f. Optional: a simulation

`"sim": {"size": [384, 200], "rate": 240, "fields": 1}` gives a look a grid of cells that goes forward tick by tick, `rate` ticks a second, from the song's first moment
(`engine\gpu\src\sim.rs`; the library is `shaders\lib\sim.glsl`; cards: `_pond.glsl`, `_cloth.glsl`). A cell holds one or two vec4. The look writes the tick of one cell:

```glsl
#ifdef WF_SIM
void tick(ivec2 c, out vec4 a, out vec4 b){        // cell(c), cell1(c): what a cell held a tick ago. All 0 before the first tick
    float push = u_beats[0].x + u_late < 0.1 ? 8.0 * u_beats[0].y * exp(-dot(vec2(c) - 100.0, vec2(c) - 100.0) / 20.0) : 0.0;
    a = vec4(water(c, 46.0, 20.0, 0.4, push), 0.0, 0.0);
    b = vec4(0.0);
}
#else
vec4 scene(vec2 p, vec2 uv){ vec4 s = swell(uv); ... }                   // x how high, yz its slope over the grid, w how fast it rises
#endif
```

- `water()`: waves that run, cross and come back, the short ones ahead of the long. `syrup()`: something thick; what pushes lifts round hills at once, and they lean into
  each other and sink as honey does. `cloth()`: a point a cell, held by its threads (two fields, 960 ticks a second for a hundred cells).
- **Push toward a height, not with a force**: `push = 600.0 * max(want - was.x, 0.0)`. It is there within three frames and never higher than asked, and
  then the liquid has it (Pressure).
- The music is the frame's the tick belongs to. `u_late` is how far the tick is from the frame (0 or less): a hit is `u_beats[k].x + u_late` old.
- A state is kept whatever the colours are: a song's may be changed while one looks at a still. So nothing that follows from the palette or the cover belongs in a cell.
- **It is a look's memory too.** What a frame cannot know (how much of an eruption still stands, how far a pool is spread) can live in a cell of its own,
  read with `texelFetch(u_sim, ivec2(0), 0)`. Keep two rows of nothing between such cells and a liquid, or it leaks in.
- The state at a frame depends on the song up to it and on nothing else: a still is the video's frame (`a_still_is_the_videos_frame`). A still far into a
  song has to run there first, a second or two; states are kept every 8 s for whoever goes back and forth, fewer when they would take more than 512 MB of the card.
- A liquid that must not reach the grid's edge: make it calmer there (`0.4 + 9.0 * smoothstep(0.42, 0.5, ...)`), or its waves come back.
- **A line can go through it as well.** The sound wave as it is, is a new line on every frame, and it twitches. A row of cells of its own (`a.y` where it is, `a.z` how fast it goes)
  that follows `u_wave` with a time of 0.045 s and leans on its neighbours is there within three frames and flows (`thread()` in Pressure).
- **It makes any answer smooth.** Faultline's veils, lips and gap are rows of cells that follow the sound: up with 46 a second, down with 10.5 (a critically damped spring,
  whose stiffness depends on whether it rises or falls). Of all that moved in its drops 0.39 went straight back in the next frame before, 0.23 now, and there is half as much of it.
- **Something can be carried along.** Volcano's rivers are rows in which heat moves on from cell to cell at the pace of the lava and cools: a minute of notes on a mountain, where the
  spectrum's own history ends after 4.27 s.
- **A thick liquid can run over a landscape** (`flows()` in Volcano: 512 x 532 cells, two halves). Each cell has the ground, how thick the lava is and how hot; what goes over to the next goes by the slope and the thickness cubed, less what the liquid holds by its own stiffness; both cells work out the same number, limited by what the giver has, so nothing is lost and nothing blows up. Take the ground
  from the very function that draws it, in turns (a sixteenth of the cells a tick), or it runs beside its gullies. **Its skin must go faster than its mass**, by a curve that leaves what stands standing, or it looks frozen: carry two sets of coordinates along (`skins()`), take each up anew every 2 to 3 s, blend them softly, and draw the pattern from them.
  Several rows can share things through a few cells: what lands on the slope is written once (`splats()`), and the grid reads a list of the fresh ones, not all of them.
  **To slow it, slow every clock it has**: how fast its skin goes (`RIDES`), how fast it cools, how soon a crust grows and tears, how long its two pictures are carried (`ANEW`), the falls' pattern. Only then is a still of it the same picture as before. One clock left alone shows: slower lava with the old
  crust was black, and at the end of the song it still blazed when it should have been cold. **To let it come far, keep its middle hot** (thick lava cools slowly, thin quickly) and let it run easier where the ground grows gentle, or it freezes halfway. **To keep it in streams there, give its own ground
  shallow beds that the picture does not have** (`beds()`): on an even slope it spreads into one wide dark sheet. `dev volcano-check --lava 4 --map <folder>` says how fast it goes and how far it has come, and draws it from above.
- **What a thing does where it arrives is a row along that edge.** `shores()` (Volcano) keeps for each column how much lava goes into the sea there now, how hot, since when. The steam, the glow in the water, the blasts and the burning houses all ask that row and nothing else, so three people could make them at the
  same time, and they agree wherever the lava comes in, on every seed.
- **Many soft puffs, cheaply**: let the simulation also write, for each tile of the part of the picture they take up, which of them stand before it (a bit a puff, 24 to a number: `plumes()`, `TILE_AT`). A pixel then asks 5 to 20 of 189. Volcano's steam costs 2 to 6 ms of a frame of 130.
- **What flies must not know the present.** Particles whose launch depends on the song read it from a row that keeps it (Volcano's `slot()`: a cell each thirtieth of a second, written once),
  not from `specSoft(f, age)`: the history slides under them and they tremble. And what belongs to a beat is numbered by the beat's own number (`u_beats[k].z`), never by `k`: at the next beat it
  has another `k`, and everything in the air jumps (the owner saw it: "it looks like they teleport a bit").
- **Smoke that rolls is a row of billows.** A pattern of noise that slides up a cone looks like one, and noise carried along by a flow is drawn out like hair where the flow is faster beside it.
  Volcano's ash is 512 balls, a cell each (`a`: where and how large, `b`: how far it has rolled, how thick it is): one is born each quarter of a second, climbs, grows, turns about itself. As the
  column widens fewer are needed (`merges()`): some stop growing and are taken in by the larger ones. (Shrunk away instead, they made the whole cloud step back at its beginning.) With age
  its ash grows thin: by what lies in it a cloud stays opaque long after it is thin, so let the thickness fall by orders, not by a fade.
- **Smoke looks real by its heads and their light, and soft by its edge** (the owner, three times: "the smoke wasn't soft enough"; when it was: "still needs some polish to look ultra realistic"). Soft all through is only out of focus. In Volcano's `ash()` a billow is a ball whose heads
  stand out by a third of its radius, four sizes of them in one look at the noise cube, round, with narrow creases between, also where billows overlap. It is thick from close under that surface, so one sees heads and no blur; and its rim goes over a quarter to all of its radius, the older the wider
  (`ramp`), and with age it frays into threads instead of fading evenly. Each light is followed through the billow in three places (`soaks()`), so creases are dark; the fire lights the heads from below, not from the fountain that stands before them, which lights them flat; higher up there is
  only the moon. The outline against the sky is 22 to 49 pixels wide. A ray first lists the billows that it meets (`gather()`), which pays for all of it. Nothing finer than a pixel (take the cube's level by how large a pixel is there), or it is grain; and each of the looks at a pixel keeps its own
  steps (`even()`; not `ign()`, which moves with the jitter), or fine lines show like a fingerprint.
- **Water that something as large as a house strikes is spray, not a surface.** Volcano's splashes were solid water once, first walked through, then solved as walls: ice crystals, and a third of the frame's time. Now eleven to eighteen blunt fingers of large, faint, soft drops that melt into one mass, each with its
  own way and speed; a few fine sharp drops at their heads and in the rain that falls; thick puffs that ride up and fall back with it; then a stem out of the middle. What gives it weight is that its height alone says how long it takes.
- **What stands in smoke is put in last.** One walk keeps what the smoke is as far as the thing and as far as the end; then the two are mixed by how much of the pixel the thing covers. With one depth a pixel, all that covers less than half of it is lost in the smoke behind it: small stones went out before the
  ash and came back before the sky (`smoke()`, `puffs()`, the end of `scene()` in Volcano).
- **A walk that steps as far as the nearest thing is away must know them all.** One that did not ask for the oldest billows near the crater stepped over them: half a cloud gone from one frame to the
  next, rings cut out of it. Keep a slow, exhaustive way beside the quick one while you work on it, and compare the two pictures.
- **A thing that happens is a cell that is written once.** Volcano's snares, kicks and drops each have a cell (when, how hard, its number) until the last of what they threw is down, and a cell beside them keeps which is free next, so a spray outlives whatever is struck after it (by the number modulo eight it did not: a hit's number is its tick in the song); Faultline's strikes are a row
  (`c.y == 3`): a note begins, the age goes to 0, the number up by one, and the bolt finds a new way by that number.
- **What flies: work the whole way out.** `flown()`: a moment of gas behind it, then its weight and nothing else; `thrown()` finds when it meets the ground that is drawn (seven looks at the height), lets it spring up twice, roll and cool, and all of that follows from its launch alone. Drag makes sparks hang in the
  air: use it for smoke and embers. Give a point its place in the row for as long as its flight can last, by how high it goes, or it is dealt anew in mid-air.
- **A rock is three cells**: where it is, how fast; how it lies (a quaternion), how it turns; where it last struck and how hard (`rocks()` in Volcano). It meets the ground by three looks at its height; the push out of it is
  limited per tick, or it hops. What breaks up later goes with its plate or its block until then: every piece reckons that way itself, and as all reckon the same they need not ask each other. While all of it is known
  beforehand (a plate thrown open) let it be a formula of the time (`lifted()`), exact at every sub-sample.
- **What comes off keeps the speed it had.** At each parting (a plate's block, a block's piece) the new thing starts where it was, turned as it was, at `v + cross(w, r)`. Volcano's first stones were given a new, small speed there and a push on their place instead, and that
  read as air that stops them dead. Look for it in numbers: a speed that changes within a frame and no ground near. Let sizes begin at what was drawn before, too: a piece that is already worn down when its block comes apart is a slab that vanishes (90 pixels in one frame).
- **Something liquid can be a solid too.** Volcano's lava lumps are closed tubes: a middle line whose every place flies by its own weight from its own speed, a radius that holds the volume, necks that pinch off, ends that draw in (`clotCorner()`). A test asks every lump on every frame whether it is still there (`volcano_loses_no_lava`).
- **Rubble has all sizes.** Cut a body into equal parts and it looks like a cloud of chips. Break it into a few, some of those again, and so on (`shatter()` in `volcano.rs`): few large ones and very many small.
- **Ask for the ground that is drawn.** A simulation that knows a smoother ground than the picture lets stones roll under the ridges and out again.
- **What strikes tells, and who wants to know looks.** A cell cannot write into another. So each stone notes its last blow, and each puff of dust watches a few dozen stones of its own and rises where one of them has just struck
  hard or ploughs along (`puffed()`); a splash does the same with those that went into the sea. To hit a mark at a moment (a stone into the bay) work the throw out backward from there, and give the speed while it is still pushed.
- **A cell that returns early must hand back both its fields.** `b = vec4(0.0)` stood above the branch that kept the map of the ground, and thirty-one seconds after every break, when nothing changed any more, the broken rim took another
  shape within one frame. Two drafts had it.
- **To see where thousands of things are, plot them.** A copy of the look whose `scene()` draws the simulation from above and from the side, a colour for each kind, showed in one picture why the shore looked like a beach of boulders: the
  heavy ones all rolled down to it.
- **Thin smoke is not dense smoke with less of it.** Ash is billows, and the one that stands out farthest hides the rest. Dust and steam are puffs without an edge (`puffs()`): each looked through in five places along the ray, drawn
  out the way it goes, torn by noise that also moves its middle (else it is a ball), and where many overlap their thicknesses add up and their light is averaged by thickness. No order to sort, so nothing pops. Keep where they
  are in the picture as a rectangle in a cell and leave the rest of it alone; the rectangle must hold them drawn out, or the smoke ends at a straight line.
- **What is asked for a hundred times a pixel belongs on a map.** Which rock is broken, and how low, was worked out at every step of every ray: twenty hashes each. Kept in 256 by 231 cells it is two look-ups, and the
  simulation, the rays and the sparks all have the same ground. Where a thing begins or ends in such a map, keep its value times how much of it is there and divide on reading: a plain mix leaves a blade as thin as a hair.
- **Short loops are written out by the card's compiler**, with everything they call: `for(k < 3)` round the ground's height is three mountains, and Volcano took 105 s. A bound that it cannot know keeps them loops:
  `#define NIL min(int(u_res.x), 0)`, `for(int k = 0; k < 3 + NIL; k++)`. 14 s, and the same picture.
- One call of each heavy function in `scene()`, and of the ground's height in `particle()` (Volcano: one loop asks for it). A mirror that calls the room twice, and a room that calls the wall twice, are eight walls to the compiler: Pressure
  took it over a minute, and three seconds once the ray simply went on from the mirror.

## 1g. Optional: a look that begins before its song

`"lead_in": 1.25` asks for that many seconds of picture until the song's first sound (`u_begins`, seconds: the first sample a hundredth as loud as the loudest). A song that is
silent for so long has it already; for any other the video begins as much earlier: `u_time` is under 0 there, nothing sounds, `u_spin` and `u_eye` go on backward as they were at the
beginning, the sound of the file is put off by as much, and the fade from black is 0.35 s at most (`pipeline.rs`; `"lead_in"` in the sidecar). Only a video has it: a still, a clip and the app's own preview begin
with the song. `preview still <look> --at -0.6` and `strip --at -0.8` show it. Revolution's needle comes down in it and touches at `u_begins`; `_start.glsl` is its test card.

## 1h. Optional: a field of models, a veil, maps, the song on a tape

For thousands of things that hide each other, more than `"solid"` (1d) can move one by one. **First Light** (`first_light.glsl`, `engine\core\src\first_light.rs`)
flies through the ice of a planet's rings with it: 13,000 rocks. After jaserand-1985's renderer (`engine\gpu\src\field.rs`).

| Key | What it does |
|---|---|
| `"field": "ice"` | The look has a camera and copies of models round it. `core\src\models.rs` makes their shapes and says which copies are seen, each only as fine as its size in the picture asks; `first_light.rs` flies the eye and lays the ice. Not together with `solid`, `lens`, `sim` or `feedback`. |
| `"veil": true` | It has something thin before and between the models as well: the rings. |
| `"maps": [[4096, 2048], ...]` | Up to four pictures that the look draws once, when it is loaded: what is too much work for every frame. The sizes are for 1080 rows and more, half of that under 1080, a quarter under 400. Each point has two numbers, 0 to 1. |

The scene file is compiled once more for each, with one name defined:

| Defined | What the file gives | |
|---|---|---|
| `WF_MODEL` | `vec3 model(vec3 at, vec3 normal, vec3 on, float size)` | The light of a point on a model: where it is from the eye, which way it faces, where on the model it is (within 1 of its middle), how large the copy is |
| `WF_VEIL` | `float veil(vec2 p, inout vec3 light, inout vec3 through)` | How far ahead the thin thing is (0: not here), its own light, how much of each colour goes through it |
| `WF_MAP` n | `vec2 map(vec2 uv)` | Map n, which the other stages read as `u_map0` to `u_map3`. It is drawn twice as fine and halved, and goes on past its right edge from its left one |

- `scene()` is not even run where a model is. Particles are drawn at infinity: a model hides them, the veil lies over them.
- The camera: `u_cam`, `u_cam_right`, `u_cam_up`, `u_cam_ahead`, `u_cam_focal`. The ray through `p` goes along `u_cam_focal * u_cam_ahead + p.x * u_cam_right + p.y * u_cam_up`.
- `u_tape` with `u_tape_pace` (declare them yourself) is the whole song (`core\src\tape.rs`), so a look can show what was heard at any moment: how hard the
  drums hit against those within a few seconds, the bass, how loud it is, the number of the last hit. `heard()` in First Light reads it.
- A copy that is small against its way from one sub-sample to the next would be a trail of dots: it is left out. Where all of them rush by, as when the eye goes
  through the rings, or one flies by close to the eye, a frame takes up to four times the sub-samples.
- **The flight is dealt**: `ICE`, `DAY` and `UNDER` are shots (how high, how far off, which side of the picture the planet is on, how long the lens is, how the horizon
  leans). The seed shuffles them, none comes twice before all of its kind were seen, and the eye glides all the time. The moon, the song's clock, holds the view: `held` lets it turn
  only so far that the moon stays in the picture. `no_view_comes_twice` and `the_moon_is_always_in_the_picture` try twelve seeds on songs of all kinds.

## 2. Art direction (the rules that make it look expensive)

1. **Dark stage, bright hero.** Background stays below ~0.05 linear; one clear subject carries
   the light. If more than a third of the frame is bright the bloom turns it to fog and YouTube
   turns it to mush. Emissive lines and cores: 1.5 to 4.0. Lit surfaces: 0.2 to 1.0.
2. **Every colour comes from the palette**: `pal(t)`, `palc(t)`, `C_BG C_LOW C_MID C_HI C_HOT`.
   White is allowed only for hot cores and stars. That is what makes every scene work with every cover's colours.
3. **Nothing jitters.** Drive size and brightness with the smooth envelopes (`u_bass`, `u_mid`,
   `u_high`, `u_level`), accents with the impulses (`u_kick`, `u_hit`), travel with `u_flow`, or with the look's own
   `u_clock` (meta `clock`). Something that travels and keeps the sound it set out with reads the spectrum's history
   at `clock_age(back)`: the seconds since `u_clock` stood `back` behind, right however its pace has changed since
   (`specSoft(f, clock_age(back) / 4.267, lod)`; the engine hands the clock's last 4.27 s over as `u_clock_ago`).
   Never multiply `u_time` by an audio value: the motion would jump backwards. A camera that flies forward on kicks
   uses `u_kick_push` (the badge's swell added up: real kicks only, each as heavy as it is, a quarter in a calm part),
   not `u_kick_acc`: a step on every bass onset reads as the camera jolting in a calm part (the owner, of Nebula and
   Cubes). Cubes takes no step at all, and no house zoom on a kick
   (`post.punch` 0).
4. **The frame may not flash.** These songs have a low onset 4 to 6 times a second. Anything
   that covers more than a quarter of the picture and follows `u_kick`, `u_bass` or the live
   spectrum is therefore a strobe: unpleasant, a photosensitivity risk, and expensive to encode.
   `preview qa` measures it with the broadcast guideline (column `flash`, limit 3 per second;
   `over%` must be 0) on the hardest-hitting of the 38 songs (`stress_song` in `config.toml`:
   up to 5 strong kicks a second in its drum rolls). What tripped it while the catalog was
   built, and the fix each time:
   - Wide things lit by a pulsing thing (fog glow, wall reflections): light them from a steady
     level and let only the thin source snap (`tunnel`: `react`).
   - **The dark edges of the picture stand still.** Far below that guideline, a sky that is lit by the fire with every kick
     still looks like a vignette that opens and shuts (the owner, of Volcano: "it can be distracting"). Its corners swung by
     24 % within half a second; 3 % is calm. Light that reaches over much of the picture follows its source over a second or
     two (a cell of the simulation, or `u_energy`), only what is near the source follows the kick. Meta `"kick_light"` keeps
     the engine's own glow down as well.
   - A subject that fills the frame riding a fast envelope (`aurora` on `u_mid`): take most of
     its level from the slow `u_energy` and let the fast envelope only lean on it.
   - A kick accent placed on the brightest, widest part of the subject (`aurora` hems,
     `ridgeline` front lines): start it next to that part, or keep its gain near 1.
   - Bright objects passing the lens several times a second (tunnel ribs, rooftops): fade them
     out before they reach the lens, or slow the flight.
   - Geometry that redraws itself in one frame (equalizer towers): average the last 0.13 s of
     history so it moves instead of cutting (`cubes`: four `specAt` taps).
   - An event that can land anywhere (`clouds`: sheet lightning in a noise cell) will one day
     land under the camera and paint half the frame white for one frame. One such frame is a
     single flash, so `flash` lets it through; the `jump` column does not. Keep such events
     far away and small.
   Free: a pulse on a thin line or a small object, and a pulse that *travels* (older = further
   away, via `specAt(f, age)`), because only a narrow band of the frame changes at a time.
5. **The music's structure must be visible.**
   - `u_energy` (slow): how busy and bright the scene is. Calm and loud passages must look different.
   - `u_build` (0 to 1 before a drop): tension. Pull in, tighten, dim, hold your breath.
   - `u_impact` (one-shot at the drop): release. A burst, a shockwave, a flare.
   - `u_drop` (1 during the drop): a visibly bigger mode, not just "brighter".
6. **Depth.** At least three layers: far background (haze, stars), subject, near foreground
   (dust, flares). Fog distant things toward `C_BG`.
7. **`u_seed` changes structure**, not only phase: counts, symmetry, style A or B. Two songs on
   the same scene and palette should still look like siblings, not twins.
8. **Composition is guaranteed, not found.** Subject centred or on the lower third, for the
   whole song and for every seed. A camera that wanders through a noise field will sooner or
   later look at nothing (`qa` column `dark%`) or sit inside a wall of fog. Build the subject
   around the camera path instead (`nebula`: a corridor kept clear, gas that never thins to
   nothing). Keep the bottom-left corner (x < 35 %, y < 18 %) calm: the title sits there for
   the first seconds.
9. **Smooth beats sharp.** Thin 1 px detail and fine noise do not survive YouTube. Prefer bold
   shapes, soft gradients, glow. Edges: `smoothstep` over `px = 2.0 / u_res.y`.

## 3. Technical rules

- GLSL 330 core, AMD drivers are strict: no implicit vector truncation, declare before use,
  every code path returns.
- No NaN: guard `normalize(0)`, `log(0)`, `pow(negative, x)`, division by zero, `atan(0, 0)`.
- Raymarchers: dither the start with `ign(gl_FragCoord.xy)`, use `tnoise`/`fbm3` (texture)
  inside loops, not the hash noise.
- Feedback scenes: state = what you return. Scale every decay and injection by `u_dt`.
  Sample `u_prev` with `uv`.
- The cover behind a look follows the song's own Size and Brightness (the Appearance sheet, `cover.framing`): a
  channel look (`"disc_art": "emblem"`) gets it in `u_art`, its backdrop, so map the frame onto `u_art` 0..1 as the
  Default looks do; a world that spreads the cover across the frame uses `cover_stage` or reads `u_cover_fit` (0 fill
  .. 1 the whole cover). Either way meta `"backdrop"` is worked out, and the app's sheet lists the look. Read the cover
  with `art_soft` and cap it with `art_cap`: they carry the song's brightness (`u_cover_light`, 1 in every look
  without a cover behind).
- Budget: at most 60 ms per frame at 2560x1440 with 4 sub-samples, ring and cover included
  (`preview bench`). On the RX 9070 XT with the GPU to itself (round 2): most scenes 8 to 16 ms,
  ocean 22, aurora and clouds 30, blob 38, nebula 47.

## 4. Workflow

```powershell
waveform-engine preview sheet --scenes myscene --tag wip_     # calm / groove / drop
waveform-engine preview still myscene --at 53.2 --palette ember --seed 0.8
waveform-engine preview bench --scenes myscene --at 63      # ms a frame, at a drop unless told
waveform-engine preview clip myscene --start 40 --dur 20       # watch it move
waveform-engine preview strip myscene --step 12 --seed 0.8     # 16 moments across the song
waveform-engine preview strip myscene --at 63.2 --step 0.033   # consecutive frames
waveform-engine preview matrix myscene                         # all 16 named palettes
waveform-engine preview qa --scenes myscene --where 3          # the numbers, and when it flashes
waveform-engine dev response myscene emblem --song "Skyward"   # does it follow the music, and does it twitch
```

`dev response` reads two numbers off the frames round a drop: how much of the picture's change goes with the sound's (`notes`), and how
much more it changes on a kick than before it (`kicks`). On the owner's own scale (Skyward, 34 to 50 s) the looks they accepted have
0.38 to 0.56 and 1.5 to 2.0 (Emblem, Default v3, Voltage), "a little too responsive" was 0.55 to 0.64 with 1.7 to 2.1, and "non responsive" 0.17 and
1.05. A look whose camera flies reads low whatever it does: the camera is most of what changes.

A scene is done when:

- it compiles, and `review` (calm, groove, drop, other songs) and `covers` look clearly different and good;
- `strip --step 12` shows a good frame at every one of the 16 moments, on three seeds;
- `matrix` shows no palette it cannot carry;
- `qa` gives `dark%` 0, `fog%` under 2, `flash` 3 or less with `over%` 0, `jump` under 15 and
  `drop/x` above 1.2. It measures with the hardest song by default; `--song "Sea of Glass"`
  is the gentlest, worth a second run for `dark%` and `drop/x`;
- it is inside the budget.

Stills lie about motion. The three defects that reached review in finished-looking scenes
(a nebula that was empty a fifth of the time, a tunnel that strobed for a quarter of the song,
clouds that went white for single frames) were invisible on the contact sheet and obvious in
`strip` and `qa`. When `qa --where 3` names a moment, look at it:
`strip <id> --song "Break The Sky" --at <t> --step 0.033 --fps 30`.

## 4b. Into the app, and out to installed copies

Nothing in the app needs changing for a new scene. The engine's `info` lists every visual it finds
(`scenes::manifest`), so the scene shows up in the app's gallery as soon as the file is in
`shaders\scenes\`. The app makes the gallery pictures through the engine, and its cache key includes
the shader file's time, so editing a scene redraws its picture.

1. Write `shaders\scenes\<id>.glsl` with `"roles": ["pick"]`. While you work, name it `_<id>.glsl` if a
   render is running (see `CLAUDE.md`), and rename it when the render is done.
2. Check it: section 4's list, plus `waveform-engine dev checks` must print `[]`. CI runs the same
   check on every push, and the engine's GPU tests (`cd engine; cargo test --release -- --include-ignored`)
   compile and draw every scene.
3. Run `.\build.ps1 -ExeOnly` and look at it in `WaveForm.exe` (Look, Pick). The owner judges it there,
   or in a whole video they ask for.
4. When the owner asks for a release, `.\release.ps1 -AllowNew shaders\scenes\<id>.glsl` ships it (`-AllowNew`
   names the new files that may be published; any other new file stops the release). It compiles every scene on
   this machine first (the engine's GPU tests). Installed copies get it from
   Settings → Updates, and the installer replaces `shaders\` whole, so a removed or renamed scene
   disappears too. Videos already made keep their look: a song's `*.look.json` names its scene, so
   never rename or delete a scene that a sidecar uses. Retire it as `legacy` instead.
5. When the owner approves it for automatic choice, change its role to `"main"` and give it a `mood`
   (`docs/ART_DIRECTION.md` section 6), clear of the others': `waveform-engine dev moods <songs folder>` says how often each look is
   chosen, and `every_look_gets_songs` (`engine\core\tests\looks.rs`) fails when one hardly ever is.

## 5. Catalog (18)

The 18 world scenes, what each shows, its disc, rings and moods: `docs/ART_DIRECTION.md`
section 5 (and the mood map in section 6). That file is the brief they were written against.
The scenes as they were before this round are in `previews/old/scenes_before_round2`; the
retired ones stay in `shaders/scenes/` as `_*.glsl` and are never picked.

New circle looks (2026-12-10; role `pick` in 0.1.0.32 to 0.1.0.36, then `test` again: the owner, 2026-12-11, "they
should still be in testing as they still look pretty bad"), one for each of eight mockups the owner sent, reworked the same day by the
art director against the mockups: `opal` (a pearl orb in a crown of frosted-glass rods laid across a circle of beads, in
twelve fans), `galaxy_bloom` (one unbroken waveform wrapped round a circle, swelling into twelve diamond bursts, round
two hoops of glass), `screenprint` (a record printed in flat inks, the cover as its label), `ferro` (dark liquid chrome
standing in spikes round a speaker), `crystal` (a brilliant-cut gem, needles of split light, a crown of six-sided
crystals), `waveflower` (two twisting ribbons, each a sheet of separate threads), `holosphere` (a wireframe globe with
bursts of needles) and `neon_vinyl` (a record with neon spectrum bars, a clock arc and a dial). Each draws its own ring
(`"rings": ["none"]`) and keeps the cover in its disc; each file's header says how it reads its mockup.

Their colours come from the cover, but not flat: with `palc` alone a one-colour cover (most of the catalogue) gave a
one-colour picture, and the mockups are all several colours. Each file has one small function (`pearl`, `neon`, `hue`,
`sweep`, `lamp`) that takes the cover's three colours in turn, brings them to one brightness and turns each a little
round the hue circle, so the look is a family round the cover's hue: a blue cover gives aqua, blue, violet and rose; a
warm one turns toward rose and hardly toward green (green beside a gold cover looked wrong). The owner does not want rose
beside gold either (2026-12-21): before one of these leaves `test`, give it `coppered` and `C_HI`. `crystal` mixes in a
prism's rainbow (that is what glass does to light), and `screenprint` prints three inks from the cover beside two
fixed warm ones (a red and a mustard) and a cream, as a print carries an accent. A new look after a multi-colour
mockup can copy one of these functions; `u_seed` also changes a count in each (fans, petals, lobes, bursts, facets).

**Every visual shows the cover beyond its disc** (the owner, 2026-12-11: "every visual needs the cover art in some
way"). The eight looks above first stood on plain dark navy, as their mockups did; beside the Default looks, whose
whole frame is the cover, soft and dim, they read as unfinished. Each now adds `cover_stage(p, level, soft, r0, r1)`
(`shaders/lib/common.glsl`) to its stage: the cover across the frame's width as the Defaults show it, held dim
(`level` about 0.013 for a figure of fine lines; the Defaults' is 0.022), softer than theirs (`soft` 1.7), much softer
still and darker near the figure (from `r0` to `r1` round the disc: an edge in the cover, such as an eclipse's moon,
never draws a hard circle round the figure), pulled a quarter toward the look's colours, a little brighter in a drop.
A look in which a photograph would be wrong weaves the cover in its own way instead: `screenprint` prints it on the
paper as a coarse halftone in its own colours, an ink like the rest.

Check a new look at many seeds, not only the default one. The final review (2026-12-11) found `opal` drawing black
wedges from the cover to the frame's edge at seeds above 0.72: with sixteen fans instead of twelve, a fan's position
came out a rounding past 1, and `pow(1.0 - x, 1.75)` of a number just below zero is a NaN, in every pixel at that
angle. A seed sweep that counts pure black pixels (nothing in these looks is pure black) finds such a thing in a
minute. Write `x * x` for a square: `pow(x, 2.0)` of a negative x is undefined, and only some GPUs forgive it.
