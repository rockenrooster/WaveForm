# Working with the owner

Notes kept by the art director who built this project (an AI agent, closed down on 2026-12-08), carried over for
whoever works on it next. Quotation marks are the owner's own words; everything marked "my reading" or "my lesson"
is the agent's interpretation and may be wrong. Newer notes supersede older ones: read to the end. The owner's
notes on the visuals themselves, word for word and by date, are in `docs/ART_DIRECTION.md` section 1.

Where this file speaks of "I", that is the previous agent. Its division of labour (it designed, an Opus agent
implemented and rendered) ended with it: the owner now works with one main agent. What still holds is how the
owner works, what they like, and the rules they gave.

## The last state of the agreement (2026-12-08, late evening), in short

- The owner follows from their phone and sends short notes, often several in a row. Fold each one in; do not ask
  back what a note already answers. "I just have a hard time verbalizing what I want, but I know when I see it."
- They review **whole videos** on the phone from their review folder. "No just do full renders from now on."
  "No more sends." No clips, no reels, nothing sent: render, move the file there, say so in a line of text.
- They start and stop rendering themselves, in words. "Stop all generation" (2026-12-08) is in force until they
  ask for a render.
- When they ask for one change to something they like, change that one thing and keep the rest.
- They hear at once when a drop or a kick is off. The agent cannot hear: timing is theirs to judge, by ear, and
  their verdicts are the ground truth (`config.toml [drops]`).
- Anything they run themselves asks step by step with Enter for the usual answer; parameters are for automation.
- Keep replies short.

## The notes, oldest first

On the StaticTrapeze visualizer (this project) the user said on
2026-12-07: "I as the owner of this project give you FULL creative design on this project,
your opinion supercedes my other Opus agent that implemented the code and its handoff."
They also said to hand implementation and re-rendering to Opus subagents, review the generated
output when all are done, and be token efficient while waiting for them.

**Why:** the user wants one art director (me) with taste in charge, and cheaper agents doing the
implementation. An earlier note in this project said "no subagents"; this newer instruction
replaces it for implementation and rendering work.

Correction the same day, when I planned to give scene shaders to six Opus agents: "WHAT ARE YOU
DOING! you do all creative and design work. Opus only implements code and regenerates mp4s. No
other subagents".

**How to apply:**
- I do all creative and design work myself, and that includes writing and tuning every scene
  shader and judging every image. Never delegate visuals.
- One Opus agent (Agent tool, `model: "opus"`) may implement plumbing code (engine, picker,
  tools, tests) and run the mp4 re-render. No other subagents. Do not poll it; wait for the
  completion notice.
- The user is often on their phone and sends short notes per scene mid-task: fold them in
  without asking back. Send images and clips under 30 MB with SendUserFile.
- Taste, from their ratings: they like concrete places or objects where the waveform is visible
  as geometry (equalizer city, flower, eclipse, synthwave grid, spiky ball, ridgelines, skyline
  bars, a spectrum ring around the album art). They dislike abstract or ambient visuals (fluid,
  fractal, tunnel, plain oscilloscope, horizontal ribbons). They want scenes to start simple in
  quiet parts and grow with the song, one scene per song, the album cover placed in a circle,
  colours taken from the cover, and obvious title-to-scene pairings only as an opt-in.
  (The summary of the taste is my reading of their ratings, not their words.)
- Round 3 feedback, 2026-12-08, in their words:
  - "Remove vinyl stage and Ferris. Those are bad", then "Eww I don't like abyss either". All four
    were worlds I had invented in round 2. My reading (not their words): literal props and
    creatures drawn flat (a turntable, a stage with a crowd, a fairground wheel, jellyfish) read
    as clip art. Prefer landscapes, space and luminous objects.
  - "Every style having a circle style visualization for the art seems a little much or out of
    place. Maybe on the ones where it feels out of place it can be a part of the faint
    background." Do not repeat one device in every scene.
  - But the album art must stay readable: "Less blurring on the bokeh so we can actually read the
    album art."
  - Bokeh: they preferred free-floating bubbles to my equalizer columns; "it doesn't actually have
    to show as a waveform", the bubbles "getting brighter and such" is enough.
  - Orbit: "shouldn't the album art be the big planet instead of having a moon and planet
    touching?" One round body per scene; the cover is that body.
  - "Orbit dots doesn't go well together", "I still think mandala needs a rework".
  - They want "a clever way of tracking the elapsed time of a song (0-100%) in the visuals", like
    a sparkle travelling round the eclipse: a marker that belongs to the world, not a bar. My
    first set reused one sparkle everywhere; they answered: "very high quality subtle and
    beautiful/visually pleasing" and "not all the same style". One bespoke marker per world.
  - Orbit, second note: "Previous design of orbit was better, I just wanted to have the one world
    (the one that's so big you only see part of it) with the album art being the surface of the
    world." I had over-read the first note and rebuilt the composition. When they ask for one
    change to a scene they like, change that one thing and keep the rest.
  - Nebula: "you can't see much of the art work and not enough visuals (waveform data) with the
    music." Art must be clearly visible AND the music must be plainly visible in every scene.
  - Kick reactions: the camera punch was "too much in quiet parts/quiet songs and not enough in
    big drops"; kick rings "look good in drops, but anything not a drop is too much", and should
    be "more soft and less visible". Scale every kick effect by how big the moment is.
  - Clouds: "I didn't mean to have actual waveform drawn as clouds. I meant showing the waveform
    data in the main lower blanket of clouds (where the lightning was)." When their wording is
    ambiguous about where the waveform should live, show a quick still of my reading first.
  - Ocean: waves sliced off at the horizon line were "very distracting"; a plain disc needs glow.
    The waveform should "dissipate in the distance without hard clipping".
  - Clouds, corrected again: not light inside the blanket either: "a wavy blanket using the
    waveform data", plus "more lighting effects from the circle sun" on the clouds. They want the
    waveform as SHAPE (geometry that moves), lit by the scene's light, not as glow.
  - Spiky ball: "couldn't you draw the artwork as the blob, instead of a sticker on the blob?"
    I first wrapped the cover over the whole ball and its spikes; corrected at once: "surface
    artwork should be confined to the sticker area". What they wanted: the artwork in the same
    place and size as before, but as part of the object's surface (curved, glossy, no window or
    frame), with the rest of the object unchanged. (My reading:) "draw the art as X" means
    integrate it into X's material, not spread it over all of X; keep the art a readable picture.
  - Eclipse: wanted a soft black border between artwork and corona for contrast; drum rings
    must fire on every hard kick in a drop and be fainter everywhere else.
  - Nebula after rework: "looks good but seems repetitive, needs more visual spectacle": a scene
    needs events and variety across the song, not one good picture held for three minutes.
  - Orbit atmosphere: they want it thin and realistic ("exaggerated waveform atmosphere" was
    wrong), a shallow waveform on average that still shows clearly in drops.
  - The covers are small (560 to 1024 px video frames) and look "really blurry when blown up";
    they asked for upscaling. Worth asking once whether original cover files exist.
  - Rings on drum hits (2026-12-08, several notes): exactly ONE ring per hard hit; equal hits
    must get equal rings ("not all kicks are weighted equal", "bias towards one kick right at
    the drop"); hard kicks and the drop are bright, "normal kicks more faint and transparent so
    they are not distracting and repetitive", least of all where the ring is not the main visual
    (ocean). Rings must be soft bands, never drawn lines.
  - Final ring rule (2026-12-08, later the same day, supersedes "faint rings"): "Bright kick
    rings should be the only option for hard kicks and drops. The normal and softer kicks can
    manifest as just background brightness changes ... so kick rings aren't distracting." So a
    ring is bright or absent; ordinary hits only breathe the glow. Also at most one ring on
    screen at a time (my reading of "multiple rings in hard kicks instead of one ring").
  - Last word on rings (2026-12-08, evening): "only one big kick ring per drop (however many the
    songs have, usually 1-3 drops) and make sure it plays on an actual kick on the drop". No
    other rings at all. They hear at once when the ring/flash is not on the true drop ("waaay
    too early", "slightly early", "you picked the low bass rumble before the actual drop").
    Where the song merely gets loud is not the drop; the drop is the kick after the build-up's
    breath. I cannot hear the songs: use `waveform-engine dev drop-reel` (a few seconds round every drop)
    for them to check by ear, and `config.toml [drops]` for corrections.
  - Main drops and soft drops (2026-12-08, their verdicts on every drop of all 38 songs): only a
    MAIN drop/chorus gets the ring. "This drop doesn't need a ring (this isn't the main
    drop/chorus)", "no ring since this is a soft drop", "a pre drop (soft drop), main drop is
    around 2:17". A soft drop (pre-drop, the drop back after a short break) only flashes. Which
    is which is their call by ear; ask with the drop check, do not guess rings in silently.
  - Drop timing tolerance, from those verdicts: they call 0.13 s late "too late" and 0.2 s early
    "a tad early"; 0.09 s early was "perfect". Late is worse than early.
  - They asked for, and now have: the song's time as a running clock in tenths on every drop-check
    clip, and a sheet to fill in (`previews/review/drop_check.md`, written by
    `waveform-engine dev drop-reel`) "so I don't have to do all this typing manually". Give them prefilled
    forms rather than asking for prose. The clock truncates like a player's (1:05.9 = 65.90-66.00).
  - "Please fix the detector once and for all": after three rounds of drop fixes they wanted the
    cause found, not another patch. (My lesson:) when they hand me a full verdict list, use ALL
    of it as ground truth and measure the fix against it before showing anything.
  - After the third drop check (2026-12-08): "new detector did pretty dang good", then "and you
    are fixing the detector right, not manual changes?" They want rules that find the drops for
    any song; a per-song list of corrections alone would not satisfy them. Their confirmed list
    stays in `config.toml [drops]` as the answer key (`waveform-engine dev drop-score` scores the detector
    against it) and say so plainly when reporting.
  - The "default" look (2026-12-08): "a good default visualization that has the channel emblem
    with the circle bars and the faint background can be the cover art. Also opt in", "the best
    layout you can come up with, but I'm mostly worried about colour variations since we will be
    using the default channel emblem and cover art". And: "I want to be able to choose from
    'random', a specific visual, and 'default', in single and multi file batches." Built as the
    `emblem` scene and `--look`. They chose cover colours, and wanted the backdrop cover much
    less blurry, 0.95x size, with a very soft border / more vignette.
  - "The script should just be a simple runner with user selected options once the script is
    run, I don't like using parameters, keep the parameters for automation ... it will
    eventually be a user facing app with a UI but not yet." So: anything the owner runs asks
    step by step with Enter defaults; parameters only for automation; keep choices in one
    structure a UI can fill later.
  - "Once you think you got it, hand off generation to a haiku subagent", corrected minutes later
    to "sorry make that a Opus subagent" (2026-12-08): the long batch render and its
    verification go to one Opus-model subagent once I judge the look right; I keep the design.
    Later that day, when the drop check failed, they had it stopped: "stop generation and fix
    please ... no more subagents at this moment." Until they say otherwise, render myself.
  - Eclipse (2026-12-08): the corona should be "higher quality" and as big as the music is
    actually loud, "normalized around the actual volume or average volume", about half height
    when quiet. They notice when a visual's size doesn't match what they hear.
  - Physical plausibility matters to them: Saturn's near rings must pass in front of the globe
    ("shouldn't happen if it was an actual planet"); the clouds' horizon band had to "look more
    natural" (rows of round puffs read as fake; a real volumetric bank was accepted as the
    direction); ocean water needed "a more natural water look ... maybe higher resolution"
    (fine ripples and glints, not smooth satin folds). Smooth, regular, mirrored or plastic
    surfaces get flagged.
  - Skyline: "shift it down ... only 1/5 of the reflection": they dislike frame area spent on
    dim, low-information regions.
  - "Songs without any kick drums or punchy bass can have smoother rings ... use your own
    designing skills to create the perfect visualizations for each style" and "visuals should
    match mood/energy": calm songs get slow, soft, gliding reactions; intense songs crisp ones.
  - Clouds' wavy blanket: "slower and smoother".
  - Ocean "clipping" was reported three times before I found the real cause (crests as tall as
    the eye line up on the horizon). (My lesson:) when the user repeats a note, the cause is
    still there: look at a full-size crop of exactly the spot they name before changing numbers.
  - The user, 2026-12-08: "these are minor tweaks, I just have a hard time verbalizing what I
    want, but I know when I see it." So send a short clip early and often; they react fast.
- 2026-12-08, evening, superseding the "send clips early" notes below: "no just do full renders
  from now on" (when I cut a reel into parts to send) and "no more sends". So: render complete,
  full-quality videos into the project folder and tell them where they are in text; do not
  SendUserFile, do not make reels or short clips for review unless they ask again.
- They follow the session live from their phone and react within minutes to pictures I open
  or send, one short note at a time. So render test stills early, send a sheet before any long
  render, and hold the multi-hour batch until the notes stop coming: every note in round 3
  changed what had to be rendered.
