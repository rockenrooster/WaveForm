# History

What was done to WaveForm, newest first: the owner's words, what was changed for them, how it was measured, and what was
tried and did not work. Search it for the look or the part you are about to touch; there is no need to read it through.
What is true now is in `HANDOFF.md`. New work gets a section at the top of this file.

Until 2026-12-21 all of this was `HANDOFF.md` itself, which every session read whole. The sections are as they were
written, so "this section", "newest" and "now" are of their own day. The owner's own folders are left out by name: the
repository is public.

## First Light, and a song written down for other programs (2026-12-26; released in 0.3.0.4)

The owner: "i want you to review this guys raveform fork" (jaserand-1985's, branch `rust-engine`, `5a7231e`), "i've been liking his visuals". Of its four new looks (Phoenix
Rising, Shieldwall, Inscribed, First Light): "just First Light i think. but what about his UE5.9 and bevy integrations?", then "start it. score sounds good too".

**What the fork has of the two**: nothing of Bevy (a test made with it led to First Light), and of Unreal two ends of a file exchange: `score` writes a song down, the look Footage shows
the finished video. `score` came over (`core\src\score.rs`, `docs/SCORE.md`), in the fork's own format; Footage did not (1,247 lines, and it leans on the fork's stories).

**First Light** (`first_light.glsl`, `core\src\first_light.rs`, `models.rs`, `tape.rs`, `gpu\src\field.rs`). The planet, the rings, the ice, the sunrise on the drop and the moon are
jaserand-1985's. Ours:

- *The camera.* In the fork the planet stood in the middle, as large every time, and hardly moved for 11 s of a drop. Now every part of a song is dealt a shot, as Revolution's flight is, and the
  eye glides from one to the next all the time: at most 9 degrees a second. The last drop goes up until the planet and all of its rings are in the picture.
- *The badge* is on the planet's face, on the half over the rings (under them on the other one), and its bars play. A song without a badge has its cover there; the fork had neither.
- *The notes* on the rings and the belts are twice as strong as they were.

Measured: flash 0.5 at most and over 0 on Break The Sky, 0 and 0 on Overcharge; jump 5.0 and 3.5; drop/x 1.75 and 1.74. 14 ms a frame at 1440p with 4 samples in a drop, 27 low in
the ice, 43 for the moment that the eye goes through the rings (Saturn 11.6, Volcano 104). `dev response` on Skyward: notes 0.24, kicks 1.18 (Revolution 0.07 and 1.11, Volcano 0.29 and 1.12: where the camera flies, its own motion hides the rest).

Rocks close to the eye were rows of copies when the camera climbed. A frame takes up to four times the sub-samples now where one goes by more than 5 pixels a sub-sample, and loose rocks that
the eye would climb past in a rush are not laid at all (`no_loose_ice_rushes_past`).

Found on the way: `u_shade` is common.glsl's (the solids' shadow), so the look's is `u_dusk`. The fork names ffmpeg's AAC coder (`-aac_coder twoloop`), because 9.1's own choice can loop
forever on the first sound after a second of silence, which a look with a `lead_in` has. The bundled 8.0.1 takes twoloop by itself. Not tried here with 9.1, and not changed.

## Volcano: lava half as fast, all the way down into the sea, and steam where they meet; Volcano is approved (2026-12-24, afternoon; released in 0.3.0.3)

The owner, who had called the tenth draft "Done" that noon: "ok i've watch the Volcano visual a few times and I have some notes: Sslow down the lava flows about 50%. Lava never makes it to the shorlines, its should make it there and go into the water and make steam where ever it touches it. Use your subagents to fix it
again, draft and release. Everything else is perfect!" The skeleton (the longer grid, the rows, empty places for the parts, a first set of rules by which lava came to the sea at all) was mine; then one subagent had the lava, one the steam, one the water's edge, each in a copy of its own. The three went together with
`git merge-file` without a single clash, because all of them ask one row what goes into the sea (`shores()`) and none asks another. The ending, the lamps behind the steam and the measuring were mine again.

**Why it never got there.** The grid on which it runs ended at 4.14 units before the mountain's middle, and the sea begins at 6.3 to 7.4. With a longer grid the old lava touched the water at 172 s of Velvet Eclipse, cold and dark; at half the speed it would have frozen on the way. And even so nothing of it was to be seen near the shore: `height()` laid the lava on the
mountain first and lowered the ground to the beach after that. Now the ground is finished first. The grid is 512 x 532 cells and reaches a little way into the sea, where what comes is taken out.

**Half as fast** means every clock of it (`docs/SCENES.md`, 1f): its skin (`RIDES`, 0.31 units a second at the most, it was 0.62), the mass that had burst down the slope at 0.45 after a drop (`MOST_`, 0.24), its cooling, its crust, the surge of a kick, the falls. `dev volcano-check --lava` (new, `engine\gpu\src\flows.rs`) reads the grid back:

| Velvet Eclipse, seed 0.37 | tenth draft | now |
|---|---|---|
| the skin, units a second: the middle; the fastest tenth | 0.28; 0.47 | 0.11; 0.24 |
| shifts in the picture at 146 s, 1080p: the middle; the fastest tenth | 4; 8 pixels in 12 frames | 3; 8 in 24 |
| at 94 s | 1; 7 in 12 | 2; 7 in 24 |
| the first lava is in the sea | never | 40 s after the first main drop, at 93 s |
| places where it goes in | | 2 from 100 s, 4 at 142, 6 at 154 to 166, 5 at the end |

On Velvet Eclipse with the seeds 0.1, 0.37, 0.62 and 0.9 (on both sides of the picture) and on Overcharge, Break The Sky and One More Day the first lava is in the sea 38 to 41 s after the song's first main drop.

**What brings it there.** Thick lava keeps its heat, thin lava does not; on gentle ground it runs easier (`eases()`); and in its own ground, not in the drawn one, lie the shallow beds of older flows, which wander, part and meet (`beds()`). Without those it spread over the even lower slope into one dark sheet, 1.3 units wide, with a net of
thin cracks and round tongues at its front. Now they are rivers a tenth to a quarter of a unit wide. The mist before the slope is lit by them from below and thins where they are hot. The upper mountain is measured to be what it was: its glow within 8 % of the tenth draft, its light within 2 %, the lake against the basses the same to the
second digit (`volcano_beat.py`: swing 7.0 and 8.0, 0 frames late).

**The steam** (`plumes()`, `steams()`) is 189 puffs. 133 rise out of up to seven vents, more of them the more lava goes in, each vent for twelve seconds; at each kick one hears eight more go up in the same vents; 24 are for burning stones that fall into the bay, a small column each. A puff is written once, rises fast and ever slower, leans with the wind, takes the small ones beside it in,
opens and tears. It has heads as the ash has, softer ones; the lava lights it from below, the moon from the side, and the others stand in the moon's way. Along all the water that lava goes into lies a low bank. The simulation also writes which puffs stand before each tile of the picture, so a pixel asks a few and not all.
Making the old mist of a splash stronger instead was tried first: it became a grey veil over the mountain.

**The water's edge** (`surfs()`, `shorePoint()`, `scorched()`, `brink()`): a broken red light toward us under each mouth; open fire and white water along the line; a small blast of rags, drops and spray at each kick one hears, 0.28 units high at the most, and weaker ones between. A lamp that the lava comes to is out for good, on land and in the water, and its house burns
for some seconds; here and there a tree beside the lava does. Lamps behind steam are dimmed by it (`veiled()`): they count as nearer than they are, so that the ground does not hide them, and shone through it like things that hang before it.

**The ending.** At half the speed the slope also cooled half as fast, and at 170 s, where the tenth draft lies dark with a glow in its cracks, it blazed. When the fire goes down it cools nine times as fast now, below a little less: the mountain crusts over as it did, and only the last streams still run into the sea.

| | flash | over | jump | drop/x |
|---|---|---|---|---|
| Velvet Eclipse in volcano colours, in its own; Overcharge; Break The Sky | 0, 0, 0, 0 | 0 | 2.7, 2.9, 1.9, 2.7 | 1.25, 1.38, 1.29, 1.32 |

A frame at 2560x1440 with 4 samples at 63, 100, 143 and 160 s: 125, 142, 164, 131 ms; the tenth draft 127, 133, 156, 121 on the same card the same hour. The first start takes the card's compiler a tenth longer. A kept state of the simulation is 23 MB instead of 15; all of them together may take 512 MB now (`every()` in `sim.rs`), so a song of six minutes
keeps one each 17 s and not each 8. `dev volcano-check`: no stone, no lump of lava goes out, none of the new sparks is cut in the air. New test: `volcano_s_lava_runs_into_the_sea` (both sides the mountain can stand on: at the sea 25 to 56 s after the drop, the fastest tenth at 0.17 to 0.29 units a second, no steam before, some within five seconds, and only where lava goes in).

**What went wrong on the way.** A check of the first start said 67 s against 45: noise, because the two were timed one after the other. Timed at the same moment they are 38 and 35. And jobs started from inside jobs (`Start-ThreadJob` in PowerShell, whose limit is one for all) waited for each other for ever.

The eleventh draft (Velvet Eclipse, High, the tenth's volcano colours): 21.4 minutes to render, 532 MB, flash 0. The owner, of it: "ok looks great".

## Volcano: lava runs out of the lake, explosions throw molten rock, stones burn; real volcano colours; Volcano is approved (2026-12-24, day; released in 0.3.0.2)

The owner, of the ninth draft: "amazing. Last nitpicks: it seems that there should be actual Lava in the explosions and falling rocks too, brimstone i think its called. there's lots of magma exposed and it doesn't really ever flow
out at all, its just "meercatting". so add some realistic lava flows that come from the magma where i fits. use your 3 subagents again. after that I think it may be done, looks amazing." While it was in work: "and when you are done, make
the render real volcano colors for this draft". Of the tenth draft, asked whether Volcano is done: "Done". One subagent had the lava that runs, one what the explosions throw, one the stones; the colours, the joining and the measuring were mine. All three worked in copies of one skeleton that already had the rows, the kinds of points
and the hand-over between them (`splats()`), so their files went together with `git merge-file` and hardly a clash.

**The lava that runs** is simulated, not drawn. Until now the open lake was a swelling that rose and fell on a sloping floor, and the eight floods below it were lines in the gullies that began a gap beneath its edge: that is what looked like something that only puts its head out. Now a thick liquid runs on a grid of 512 x 304 cells over the front of the mountain (`flows()`, rows 331 to 938; 0.015 units a cell, a pixel and a half), 240 times a second from
the song's first moment, over the very ridges that are drawn. What goes from one cell to the next goes by the slope and by the thickness cubed, less what the lava holds by its own stiffness, and it grows stiffer as it cools: channels, dark banks, lobes, falls, islands and blunt fronts come of that by themselves. The lake is the source. It has a rim of its own making, low in
a few places and melted through in three, left, right and toward us; when a drop takes the ground, the lava on it goes with it, and the new floor lies molten and pours out. Its skin is carried along (`skins()`: two sets of coordinates, each taken up anew every 2.6 s and softly blended), so dark rafts ride down the middle of a channel, stretch and tear; the older the skin the closer its crust. What has cooled is rock, dark, with ropes
and plates that the moon and the fire light, and a red seam here and there. A kick one hears sends a surge over the lip: whiter, faster than the rest, gone in a second. From about 158 s of Velvet Eclipse the supply dies down and it crusts over.
The first version looked poured and then frozen: the mass creeps, as it should, and the skin went with it. The skin goes faster than the mass now (`rides()`), which is also how it is in truth: the bottom sticks. Measured with `previews\drafts\tools\volcano_moves.py` (the shift that fits a block of glowing lava best from one frame to the twelfth after it, 1080p), after the last drop:

| | at first | now |
|---|---|---|
| half of the glowing blocks go at least | 0 pixels | 4 pixels, that is 20 a second |
| the fastest tenth | 2 | 10 |
| at rest | 54 % | 14 to 19 % |

**What the explosions throw.** An explosion was black stones and fine sparks, with nothing between. Now lava itself flies: 451, 461 and 635 lumps at the three main drops of Velvet Eclipse, most out of the cracks between the leaves as those open, some from under the pressure, and six to twelve rags at each heard kick off the lake's domes. They are solids (`clots()`, `clotCorner()`, `clotFace()`), 336 tubes beside the stones,
because only a solid has a skin, a lit and a far side, and is hidden rightly by smoke and rock. Each begins as a short rope whose every part flies by its own weight from its own speed, so it grows longer by itself; it gathers into lumps, the necks between them thin out and tear, the ends draw in, and each lump turns over by itself while a dark skin with hot seams grows on it. On the slope it bursts into a flat ragged cake that the running lava takes over
(`splats()`: 64 cells through which clots and stones tell the grid what they left there). What did not work, one after another: flat orange faces with straight threads (petals and thorns); long threads that lived on (dumbbells); one even bend (a snake); smooth large blobs (plastic, then ladybirds, when their skin came in round spots). What made it lava: ragged outlines, folds along the way it was drawn out, bright yellow beside deep red instead of one orange, sizes from 6 to 45 pixels with few large ones, and no thread longer than six times its lump.

**The stones burn.** Nearly every stone was black with a pale rim. How hot one is follows from how deep it lay, how near the pressure and a chance of its block (`warmth()`, `heatOf()`), so whole groups come out glowing, about a third, and others stay black between them: without those nothing has a shape. Crust lies on a hot one in round plates with bright cracks between them, one side burnt out
and the other still open; a pebble is black within ten seconds, a great stone glows for most of a minute. No stone may have a flat bright face over more than a dozen pixels: that is a lamp, not a rock (the first ones were). The 72 largest and hottest of each break trail fire, sparks, drops and torn smoke; the simulation keeps where each of them was over the last two seconds, so what has come off a stone left it where it was then. Where a hot one strikes hard,
192 at a time burst into embers that hop, roll and lie glowing, the dust is lit, and a little lava stays there. The great ones fall into the bay burning, and the spray is lit from inside for half a second.

**Real volcano colours.** Five colours of the song's own (`#060708 #26303a #ff3a08 #ff8f1c #ffe0a0`) were not enough: the moon is the cover, its light had the cover's colour, and so the violet of this cover lay on the rock and the ash all the same. The engine now tells every look how strange a song's colours are to its cover (`u_strange`; `colors::Vivid`): how much of what is
vivid in the cover has about the hue of the two bright colours. Over the owner's 43 songs that is 0.42 or more for the colours made from a cover, and 0 for fire on this one. The moonlight is the cover's as before, to the bit, or the palette's. In a pale palette the running lava looked like milk: the cover's bright colours are pale, and lava is bright. `rich()` takes the white out of it there and keeps the hue; orange is as it is.
Dust of rock is darker (pale it lay on the lower slopes in discs), and the steam before a drop is grey, not pink.

**Measured.** `dev volcano-check` asks the lumps of lava too now, and a test holds it (`volcano_loses_no_lava`): over the three main drops and one of One More Day no stone and none of 2,031 lumps goes out in the air, jumps or changes its size at once. The fire over the crater against the basses (`volcano_beat.py`, 8 s each; 0 frames late in all of them):

| | seventh draft | eighth | ninth | now |
|---|---|---|---|---|
| after the last drop: swing; with the bass | 5.1; 0.62 | 3.7; 0.70 | 8.6; 0.65 | 7.7; 0.66 |
| in the middle part | 5.0; 0.38 | 4.0; 0.46 | 6.9; 0.41 | 6.5; 0.42 |

| | flash | over | jump | drop/x |
|---|---|---|---|---|
| Velvet Eclipse in volcano colours, in its own; Overcharge; Break The Sky | 0, 0, 0, 0 | 0 | 2.6, 2.8, 1.9, 2.6 | 1.24, 1.37, 1.30, 1.33 |

A frame at 2560x1440 with 4 samples at 63, 89, 133, 143 and 165 s: 123, 135, 130, 153, 111 ms; the ninth draft 116, 135, 127, 151, 110 on the same card the same hour. What was drawn for the old floods paid for the new lava. The first start on a machine takes the card's compiler 20 s instead of 15. A kept state of the simulation is 15.4 MB instead of 5.4, up to 48 a song.

**What went wrong on the way.** The question whether the colours are the cover's stood in a cell of the simulation at first. Its states are kept whatever the colours are, so on a paused picture the old moonlight stayed: just where one changes a song's colours. A test that gives one and the same frame other colours found it. And a measuring loop in PowerShell over `$s` had overwritten `$S`, its folder
(names there know no capitals): it measured nothing and ended with exit code 0. Read what a check says, not only how it ends.

## Volcano: the open lava keeps the beat, lightning has a cloud to come from, embers set fires in the town (2026-12-24, night; released in 0.3.0.1)

The owner, of the eighth draft: "excellent. only complaints are the big stray rock at 0:56 that comes out of nowhere long after the 1st explosion" ("still going up at 0:57 and back down at 1:03"). "also the exposed magma near
the middle and end used to go with the beat better, what happened, i liked that it rose and fell with the beat on time. other minor nitpicks: Smoke looks so much better now, but still needs some polish to look ultra realistic,
water splashes for the big rocks can be bigger/have more weight." While it was in work: "the fountain towards the end looks silly with the big open magma pool, mights have to rework that"; "don't forget the lightning. Needs to go
more with the beat and come from realistic places, not just spawning from thin air in the middle of a frame, like we shouldn't be able to see the spawn point or the origination of the lightning it should be either off screen or
obscured by cloud or smoke"; "the raining embers can start small fires near the town lights". They asked for the three subagents again: one had the lava and the fountain, one the smoke, one the splashes and the check; rocks,
lightning and fires were mine.

**The stray rock** was one of the stones that fly as far as the bay. They were cut "out of the leaves and the near wall", and the wall only comes down a second or two after the blast: so one of them shot up by itself, with nothing under
it that threw it. They come out of the leaves only now, and leave within three tenths of a second (`some_stones_fly_as_far_as_the_sea` holds it; a small first break may have two instead of three). Then the check was taught to look for all that
goes up late (`volcano-check ... --why late`: 0.3 units up, more than 0.7 s after the drop), and found more: a wall that leans over its outer edge lifts its inner one, and at the parting that was thrown up to half a unit into the air. The
wall leans a third as far now and slides more (`lifted()`), and no block of it leaves upward.

| Velvet Eclipse, stones that go up late | eighth draft's rules | now |
|---|---|---|
| 52 to 60 s | 11, and the stray one | 0 |
| 131 to 139 s | 108 | 0 |

**What a beat is.** `u_beats[k].y`, a kick's weight, is 0.73 to 1.0 in this song even for hits that one hardly hears; `.w`, how much of its light there is, tells them apart (of 131 to 163 s: 14 heard, 28 not). All that must land on the
beat asks `.w` first: lightning, the lake, its rags.

**Lightning.** It struck at four in five of the beats, heard or not, and nearly every second time once more up to a fifth of a second late; and it ran along the near side of the ash from a bright, hard end in the middle of the picture. Where it
runs is settled in the simulation now, once, on the beat (`storms()`, row 39 from `BOLT_AT` on): each beat that is heard has its bolt, all of it there on the beat's own frame, and one or two weaker strokes along the same way after
it; a weak beat is light deep in the ash and no more. Most come from over the picture's edge, down through the ash to the slope or the rim, and only when the ash has come up that far ("it comes from clear sky", the owner of an earlier draft); before that they begin in
the middle of the ash and come out of it little by little over half their way (by the sixth power: they are so bright that a hundredth still shines). Flash 0, over 0, jump 2.8 over the whole song.

**Fires.** Sixteen places near the town (`fires()`, row 39 from `FIRE_AT` on): the last main drop's embers set eight alight, the one before five, the one before that three. Each has its ember, which leaves the crater in the first seconds after the drop
and falls there by its weight, eight seconds later; sparks where it strikes; then tongues of flame in seven places side by side that creep along the ground, light, smoke that leans with the wind, and a reflection made as the lamps' is. They burn for
half a minute to a minute, so in a quiet ending the town still burns. Sixty more embers come down on the shore and go out.

**The open lava.** Its own light and level had not changed since the seventh draft. What had is the fire over it: sparks fly by their weight and stay up for two to four seconds now, so those of one kick were still there at the next, the body over the vent was burnt white all the time,
and nobody could see the lake rise or a burst leave. And one narrow jet stood in the middle of the open pool. There is no jet any more once the pool is open (`lakes()`: from the first break to the second one turns into the other): at each kick that is heard four domes swell side by side out of the
lake, up to 25 pixels high, their skin tears, they burst after 0.045 s, the lake falls back within a third of a second, and a ring runs to the rim (`stirs()`, `heave()`). The bass, cubed, holds the whole level up while a note sounds and lets it sink in the gaps, and the glow in the cracks follows. The
ground, the glow, the thick rags and the sparks all read the same place, width and force from the kick's time, number and weight, so they cannot disagree. Three of four of the fountain's clots wait for the next heard kick (0.6 s at the most) and leave with it; the rest are a low ragged curtain along the lake. In the
quiet ending: a dark skin with glowing cracks. What did not work: domes at the lake's back edge hid the burst; one spray from one dome looked like a hedgehog; faint white sparks read as grey, so they are cooler and stronger.

Measured right over the crater, against the basses (`previews\drafts\tools\volcano_beat.py`, 8 s of Velvet Eclipse each):

| | seventh draft | eighth | now |
|---|---|---|---|
| after the last drop: swing of the light within 1.5 s, of 255 | 5.1 | 3.7 | 8.6 |
| how well it goes with the bass, frames late | 0.62, 0 | 0.70, 0 | 0.65, 0 |
| burnt white, between the beats and on them | 2.3, 11.0 % | 8.6, 16.4 % | 0.4, 6.7 % |
| in the middle part: swing; with the bass | 5.0; 0.38 | 4.0; 0.46 | 6.9; 0.41 |

**The splashes** were a small firework of dots, 60 to 90 pixels high. The water is torn to spray now, as it is when something as large as a house comes down in it: eleven to eighteen blunt fingers of large, faint, soft drops, each with a way and a speed of its own, that melt into one white mass; a few sharp drops at their heads and in the rain
that falls back; up to nine thick puffs that ride up and come down with them; then a stem out of the middle, higher than the fingers, that falls into itself; foam, mist, and a long wave that bends every light on the water. A great stone's is 230 to 270 pixels high at 1440p and takes over two seconds: large things are slow, and that is the weight. Each great stone has a
cell of its own, the others share 23. Solid water was tried first, walked through and then solved as walls: it looked like ice crystals and cost a third of the frame's time.

**The smoke** was soft all through, which looks out of focus. It has heads of four sizes again, also where billows overlap (there the detail had faded), creases that the light does not reach, and an edge that is as soft as it was asked for: 22, 36, 38 and 49 pixels at 60, 68, 90 and 140 s (the
eighth draft 26, 52, 75 and 143; the first try of this one 10 to 34, and that was too hard once more). The fire lights the heads from below and no higher than the lower third; over that there is only the moon. Old ash frays into threads. A thin column stays on the crater as long as the volcano breathes. What did not work: light from the fountain itself, which stands before the
smoke; thinning old billows evenly (pale patches with cut edges); steps fitted to the ash without an offset for each look (lines like fingerprints); noise finer than a pixel (grain).

| look | flash | over | jump | drop/x |
|---|---|---|---|---|
| Volcano (Velvet Eclipse, Overcharge, Break The Sky) | 0, 0, 0 | 0 | 2.8, 2.0, 2.7 | 1.36, 1.28, 1.31 |

A frame at 2560x1440 with 4 samples, at 63, 89, 100, 133, 143 and 165 s of Velvet Eclipse: 119, 139, 137, 133, 154, 113 ms; the eighth draft 115, 147, 156, 159, 169, 117 on the same evening. `dev volcano-check` over all three drops and one of One More Day: no stone goes out, changes its size or goes up late, none falls into the
sea without a splash (but for two small slow ones of the last drop, whose cells were taken), and 0.0 % of a spray's light is cut.

**What went wrong on the way.** `tick()` clears its second field before row 37, and what comes after has to read it again: the bolts lost where they end after one tick and the fires never burnt, and stills on the beat's own frame looked right all the same. Look at a second of it, not at the frame it begins on.

## Volcano: what is thrown flies as a stone does, nothing goes out in the air, and the smoke is soft (2026-12-23, late; released in 0.3.0.1)

The owner, of the seventh draft: "the rocks and rock physics are glitchy and horrible during explosions/drops, with disappearing rocks, reappearing rocks, etc. fountain sprays also get cut off for some reason (but not all
the time). particles and rocks seem to have too much air resistance or drag once velocity wears off. i'm trying to make this look like a realistic volcano erupting and exploding during drops", and while it was in work: "make
sure the smoke looks good too. last renders the smoke wasn't soft enough". They asked for three subagents: one built the measuring, one did the sprays, one the smoke and what it hides; the rocks were mine.

**First, numbers.** `waveform-engine dev volcano-check <song> [--from s] [--to s]` (`engine\gpu\src\flights.rs`) reads every stone and every spark back from the card, frame by frame: does one go out in the air, change its size or its way within a frame, how does it
fall. Two tests hold it: `volcano_loses_no_stone`, `volcano_cuts_no_spray`. Velvet Eclipse, 52 to 66 s, 79 to 93 and 131 to 146, a main drop in each:

| | seventh draft | now |
|---|---|---|
| stones that go out in the air | 27, 64, 280 | 0, 0, 0 |
| stones that change their size within a frame | 198, 532, 2780 | 0, 0, 0 |
| what a stone falls by, units a second a second | 0.103 | 0.400 |
| what the sprays fall by | 0.000 (blast), 0.04 to 0.06 (kicks), 0.03 to 0.11 (fountain) | 0.38 to 0.41, all of them |
| of its top speed over the ground, lost 0.3 s later | 74, 70, 76 % | 13, 15, 7 % |
| of the time nearly at rest off the ground (under 15 pixels a second; what comes to rest on the slope is in it) | 16, 36, 33 % | 11, 28, 24 % |

**The rocks**
- *They vanished in one frame.* A block became its pieces when these had long begun to shrink (`worn()` counted from when the plate parted): at 54.10 s a slab of 90 pixels turned into chips. Pieces leave their block one by one now, whole, and only then
  crumble, their corners first, large ones more than small.
- *They stopped in the air.* A plate went at 1 unit a second; at the parting the block kept a tenth of that, and eight times its speed was added to its place for a sixth of a second. So it leapt and then hung. Now everything goes on as fast as its place in what
  it came off went, and the gas pushes a moment longer, the farther a thing is from the pressure the harder. That last part is what makes it an explosion: a leaf that only turns stays a leaf in the air, and stood there like a castle.
- *Each kind fell in its own way*: 0.067 for the fountain, 0.10 for stones, 0.36 and 0.63 for sparks, and those were braked besides. One weight for all (`WEIGHT`), and speeds are said as heights, so it is one number to turn. In films of eruptions what falls gains some
  0.03 of the picture's height a second a second; the stones had 0.007, now 0.029.
- *They all had one size.* Nine in ten between 0.040 and 0.075 units, and the first drop only 264 of them. `shatter()` breaks a body into a few parts, some of those again, and so on; each break has its own share of 8,192. The leaves are 0.14 to 0.19 thick now, not as deep as the
  hole. Great stones have finer triangles: near us one was a little house.
- *They rolled under the ground and came up again*: the simulation knew a smoother slope than the one that is drawn. It asks for the drawn one, and measures square to it.
- *Late rock never fell* where the next main drop came within 27 s (One More Day): it is all down before that now (`whenOf`).
- New: the largest draw a trail of dust along their arc (`puffed()`), hot ones throw sparks where they strike, and what lay on rock that goes is thrown up with it. Only a handful comes near us: when all did, the sky was a field of asteroids.

**The sprays** (cut "not all the time")
- *A clot of the fountain had 10 to 15 s to itself, and in a drop its flight lasted 11 to 24*: up to half of them were dealt anew in mid-air, in calm parts none. Its time follows from how high it goes now.
- *A snare's cell was its number modulo eight, and that number is its tick in the song*: now and then a new one took the cell of one still in the air. Kicks had twelve places, whatever the tempo. Row 39 has a cell for each until its last clot is down, and a list of the free ones.
- *A drop wiped out what the one before still had flying.* The last two have their own.
- *No foot*: the light of a finger was turned down for its first half unit, so it hung over the crater.
- They bounce, roll and glow where they land; in a drop hundreds of bombs rain on the cone. That rain is what a real eruption looks like at night.

**What hides them.** A pixel that a stone covers by less than half was treated as if the stone were not there: the ash behind it was laid over it. Small stones and every edge went out before the ash and came back before the sky. One walk through the smoke keeps what it is
as far as the stone and as far as the end (`smoke()`), and the two are mixed by how much of the pixel is stone. Broken rock glows as long as it flies.

**The smoke** was a cauliflower: every billow was solid within a few pixels of its rim, whatever its size, and the one that stood out farthest hid the rest. None has a skin now (`ash()`): each thins out from its middle to well past its
rim, those that overlap are one mass, the fire's light soaks in (`soaks()`), and toward the rim it is drawn out into wisps. The outline against the sky, from a tenth to nine tenths of its step: 13 pixels before and 26 now at 60 s, 18 and 54 at 68 s, 22 and 76 at 90 s, 48 and 151 at
140 s. Its size, its rolling and its pace are as they were. Dust is as soft, and there is more of it where rock shatters.

**What went wrong on the way.** A limit on how fast stones may fly sideways gave all pieces of a block the same speed: they flew in a column. The same limit braked the great stones, and they fell on the beach instead of into the bay; the picture of all stones from above
showed it. The dither's pattern moves with the sub-sample's jitter (`ign()` in `common.glsl`), so four looks that were spread evenly were not even, and thin smoke laid a grid over the sparks: `even()`. And a test clip of two seconds shows in a minute what stills do not.

| look | flash | over | jump | drop/x | corners swing within half a second, 60 to 70 s, 131 to 143 (95th percentile) |
|---|---|---|---|---|---|
| Volcano | 0, 0 | 0 | 1.3, 1.0 | 1.31, 1.35 | 3.3 % (6.2), 2.5 % (6.0, a drop among them) |

(Flash, over, jump and drop/x: Overcharge, Break The Sky.) Time at 2560x1440 with 4 samples, at 63, 100, 133, 135, 143 and 165 s of Velvet Eclipse: 110, 147, 158, 172, 170, 124 ms; the seventh 100, 147, 174, 189, 179, 155. (Time a look only when nothing else has the card: with other work
on it the last of these read 268.) The notes, 4 to 20 s, 34 to 50, 56 to 68, 158 to 172: 0.61, 0.61, 0.47, 0.40, one or two frames late, as before.

## Volcano bursts from inside, its stones land, its smoke is soft (2026-12-23, night; released in 0.3.0.1)

The owner, of the sixth draft: "smoke still too hard, needs to be softer, it causes the rock explosions to not look realistic. Initial rock explosion frames are too jarring and don't look natural. needs to look like
a pressure from inside explosion. Object permanence: rocks from explosions should impact ground and splash in water, it adds to the realism and attention to detail. rock/particle physics can be 10% faster." And a second
reviewer's notes, "that I agree with": dust a third thinner, in the gullies, and new clouds where stones strike; the mountain must struggle before it bursts (gas, a held breath, one crack, connected slabs that lift, then part);
a stone that was followed across the moon and shrank to nothing above the sea; a little more lava to see; a few heavy boulders among the small stones; the golden streaks in the sea a little less straight; and a calmer ending.
"What I'd preserve": lightning, kicks, the broken ground, the camera, the music in the water.

**The burst.** The sixth sent every cell of the rock off by itself, thirty-six pieces at once, each a ball of faces pushed out to its neighbours: with gaps at every corner, and the fire behind them, a whole flank turned to white dots within twelve frames.
- *The rock is cut exactly now* (`volcano.rs`): cells, blocks, pieces, convex bodies halved by planes, some 4,300 for the three breaks. Until they part they are closed, and they have the mountain's own skin, shaded by the
  mountain's own code (`rock()`), rivers and cracks and all: on the frame of the drop nothing changes but the crack.
- *Plates.* The cells of a break are gathered into leaves round the place of the pressure, with the first crack between two of them, straight down the slope toward us, and a wall about them. The leaves are thrown open over their outer edge, those at the first
  crack on the very frame, the others 30 to 140 ms later (`lifted()`), and part from the inside outward after a tenth of a second to four tenths. The wall has lost its hold: it leans over by its own weight and comes down within three seconds, the last of it within half a minute.
- *Before it.* Six seconds ahead the cracks begin to glow, as before; the flank swells (`dome()`), in the last two gas hisses out in fourteen places, and for the last quarter of a second nothing leaves the crater, kicks included, the fire sinks, and the light gathers in the first crack.
- *After it* the fire comes out of the cracks first (a sheet out of the first, then the others as they gape), and ash with it in fingers. The crater's own blast follows it.
- All that was thrown goes a tenth faster along the same way (`QUICK`: the clock of the flight, not its speed at the start); launches, the build-up and the ash keep the song's clock.

**Where it goes.** The sixth shrank a stone below a height and took it away. Now all of them fall to the slope, bounce, roll and lie there to the end of the song, sink into the lake, or go into the sea. Three, four and six great stones, one break after the other, are sent into the bay before us
(`goal()`): while the gas still pushes them they get the one speed that ends there, 10 to 14 seconds later. Where one goes in: a crown of spray in thirteen fingers, a column out of its middle, mist, steam, foam, and rings
(`rings()`) that lean the water and with it everything it mirrors: the fire's streak, the town's lights, the stone's own picture coming up to meet it.

**Smoke.** Dust was 96 billows drawn as ash is. It is thinner stuff now (`puffs()`): 150 puffs out of the breaking rock, drawn out the way they shoot, 168 that rise where a stone strikes or ploughs along and run down the gullies, 24 over the sea.
The ash keeps its size and its dark inside; its heads are softer, its edge ends in rags, and what is old is torn by the air it hangs in.

**The rest.** The lake is a tenth wider and brighter in its cracks, its rivers never go quite dark. When the last drop's part is over and the song is quiet the fire goes down to a quarter within two seconds (cell 14 of the memory). A light's streak in the water wavers.

**What went wrong on the way.** The first throw filled the sky with boulders, all the way to us, and made the mountain a model; then all the heavy ones rolled down to the shore and lay there like a beach. A picture of all stones from above and from the side showed both at once.
Splashes looked like garden fountains until most of each was mist, and two great stones that shared a cell went in with one splash between them: each has its own now. Puffs that were balls of noise stayed balls, and dust that was given a new place
while a seventh of it could still be seen went out within a frame. **And two old faults came to light:** thirty-one seconds after each break the broken rim jumped into another shape (a branch of the simulation
that had nothing to do handed back an empty second field), and the snares' sprays had not been drawn since the fifth draft (their numbers fell into the lightning's branch).

| look | flash | over | jump | drop/x | corners swing within half a second, 20 to 50 s, 60 to 72, 135 to 157 (95th percentile) |
|---|---|---|---|---|---|
| Volcano | 0, 0 | 0 | 0.9, 0.7 | 1.28, 1.29 | 1.5 % (4.6), 3.4 % (5.8), 1.7 % (3.3) |

(Flash, over, jump and drop/x: Overcharge, Break The Sky.) Time at 2560x1440 with 4 samples, at 63, 100, 135, 143 and 165 s of Velvet Eclipse: 133, 143, 196, 186, 131 ms; the sixth 146, 177, 254, not measured, 207
(most of it won by asking the ash for its own billows only, and by turning a puff down before its second look-up). The notes, 4 to 20 s, 34 to 50, 56 to 68, 158 to 172: 0.61, 0.61, 0.48, 0.40, one or two frames late (the sixth 0.61, 0.61, 0.45, 0.45).

## Volcano blows its top at every main drop; its kicks leave the picture's edges alone (2026-12-23, evening; released in 0.3.0.1)

The owner, "also new idea to add": "I want the volcano to physically "blow its top" on each main drop, permanently losing rock material and exposing progressively more molten lava throughout the song", with stages
(first a piece of the near wall and a small opening with a new river, then a larger, lopsided part with rockslides, at last a wide breach with a turbulent lake), cumulative terrain, "solid, three-dimensional fragments
corresponding to the actual material removed", fissures before the drop, "the initial rupture on the exact impact frame", neighbours 30 to 120 ms later, the collapse over seconds, "keep the destruction visible before
dense ash obscures it", and "for someone to compare the opening and closing frames and immediately recognize that the music permanently changed the landscape". And of the fifth draft: "also make sure the vingetting
doesn't change a whole lot throughout the beats and kicks it can be distracting like it was in v5".

**The breaks**
- `u_drops` is new for it (engine): the main drops alone, how many so far and in all, and how long until the next. However many a song has, the last one does the most; a soft drop only erupts.
- Up there the rock is in cells (`site()`), each with a strength in each of three breaks (`strength()`); a cell goes when the damage has come up to it (`gone()`), on the impact frame the first, half of them within a
  sixth of a second, the rest over three, those at the rim up to half a minute later. What is gone is a map in the simulation (`breaking()`, 256 by 231 places): `height()` reads it, and so everything
  agrees with the broken ground by itself: rays, shadows, reflections, sparks that fall, rolling rocks, rivers.
- *The rocks* are solids (`volcano.rs`, engine): 186 cells, 36 pieces each, 6,696 in all. Their faces are where a piece was joined to the next, so together they are exactly what is missing. They leave in slabs, break up in the air or where
  they strike, fall, bounce, turn, roll, come to rest or sink into the lava; that is all in the simulation (`rocks()`).
- *The lake* (`magma()`) follows the damage down; plates of crust drift on it, the basses lift it, a kick tears it, the melody lights its cracks. It runs out in floods, each in one of the mountain's own gullies
  (`flood()`): the first below the lowest place of the first break, whatever the seed. The rivers of the side that stays come out of its flank, no higher than the lake stands.
- *The slide*: 48, 72 and 96 billows of dust, drawn as ash is, run down the slope and are gone after 10 to 14 s. The new ash waits a second and a half, so the break is seen first.

**What went wrong on the way.** The look took 105 s to compile (6 before): the card's compiler writes every short loop out, and each copy held the whole mountain. A bound it cannot know (`NIL`) made it 14. The first floods
curled like rope; in the gullies they look like what they are. Thirty-six pieces a cell instead of fourteen: large boulders made the mountain small. Dust that lay thin for half a minute hid everything, because
some twenty layers of it lay behind each other. A hair-thin blade stood on every edge of the map, and rays stepped over thin walls. Rocks rolled into the town. And the first cell went a few milliseconds after
the drop, so on the next frame: the test (`volcano_breaks_at_the_drop_and_a_seek_finds_its_rocks_where_they_are`) found that; each break counts from its own weakest cell now (`LEAST`).

**The edges.** Not the engine's vignette, which stands still on a kick: the fire lit the whole sky, the haze, the high ash and the sea with every kick. In the drop at 60 s the corners swung by 24 % within half a second (the 95th
percentile: 38 %), now by 3 % (4 %), at the same brightness. All light that reaches over much of the picture follows the fire over a second or two (`CALM`, `SLOW_NOW`); a kick lights what is near the crater.

| look | flash | over | jump | drop/x | notes, frames late: 4 to 20 s, 34 to 50, 56 to 68, 158 to 172 |
|---|---|---|---|---|---|
| Volcano | 0, 0 | 0 | 0.9, 0.7 | 1.26, 1.27 | 0.61, 2; 0.61, 2; 0.45, 1; 0.45, 1 |
| (the fifth) | 0, 0 | 0 | 1.3, 1.4 | 1.27, 1.28 | 0.62, 2; 0.63, 2; 0.43, 1; 0.38, 2 |

Time at 2560x1440 with 4 samples, at 40, 63, 100, 135 and 165 s of Velvet Eclipse, other work on the PC: 69, 146, 177, 254, 207 ms; the fifth 70, 123, 135, 183, 145 (the ash is most of it in both, and why it costs more
over the broken crater is not found: not the walls, the map, the solids' pass or how deep it begins). `preview bench` takes a moment of the song now (`--at`).

## Volcano's smoke, kicks, bolts and music, Faultline's lightning; Pressure is approved, and Faultline with what is made here (2026-12-23, after the fourth drafts; released in 0.3.0.1)

The owner: "Volcano: Smoke looks unnatural. don't don't see any particles anymore on kicks like the old one had (v2) i liked those, we just need to adapt it to v4's more realistic theme. initial smoke seems to
billow and then retract very unnatural. later smoke doesn't dissipate naturally, just abruptly disappears. Lightning flashes are more visible than the actual bolts, tune down the big flashes and tune up the
bolts. Overall we need to add more musical waveform data expression. But as far as looks, it looks pretty good just a little more tweaks. **Pressure is good now.** Faultline: the "lightning bolts" linger too long,
they need to only flash for 1-2 frames and then have an after image fade or ionization trail. see voltage. other than that its pretty good. Light shafts can be a bit more responsive now." While that was in
work they passed on a second reviewer's notes ("do with that what you will"), which agreed and named the frames.

**Volcano**
- *It stepped back*: billows that were not needed any more shrank away, the first ones too, which were the cloud's top: from 2 to 5 s after the drop it stood still. They stop growing now and are taken in.
- *It vanished*: at 111.33 and 164.38 s parts of it were gone from one frame to the next, at 131.75 rings were cut out of it. Near the crater the walk through the ash left out the old billows, so its steps
  were too long. It asks for all now, and matches an exhaustive walk at four such moments but for its grain. A detector for changes that last (the share of the sky that changes within one frame and stays so) says
  12 % at 111.33 s of the fourth draft and 0.5 % now.
- *It went out*: old ash was as opaque as new, then its thickness went under what can be seen within two seconds. It swells, softens, thins by orders and tears into wisps for a minute now, and the wind
  carries it to the left. The column is narrow below and wide above.
- *Kicks*: 6500 clots each as before, but they left at 0.4 units a second and drowned in the fountain. They leave at up to 4 now and the air stops them; 26 large pieces with trails, the ground lit where they fall.
- *Lightning*: its light on the ash is a quarter, on sky and slopes two fifths, the bolt twice as bright; none below an energy of about 0.3; it begins as high as there is ash.
- *The song*: rows 37 and 38 of the simulation hold the two channels' sound wave (the streak on the sea) and 160 pitches (the town's reflections); the seventeen rivers we see are ordered by pitch, each
  note's light runs down its river at 1.55 units a second; the last eight snares; the bass is the fountain's pressure, the highest notes the embers; the drops are counted, and each of three kinds.

**Faultline**: a bolt grew for a fifth of a second and stood for half a one. It is white for two frames and leaves a trail (`crack()`); the threads across the gap strike when a note begins (`across_()`, row 3 of
the simulation). Veils: up with 46 a second instead of 27, down with 10.5 instead of 7.5. This is its fifth draft, and it is approved: asked on 2026-12-24 whether it is done, the owner said "Ok yes I just forgot".

| look | flash | over | jump | drop/x | ms | notes, frames late |
|---|---|---|---|---|---|---|
| Volcano | 0, 0 | 0 | 1.3, 1.4 | 1.27, 1.28 | 62 | 0.43, 1 (0.34); 0.63, 2 (0.34) |
| Faultline | 0.5, 0.5 | 0 | 5.7, 8.3 | 1.73, 1.68 | 15 | 0.52, 3 (0.46); 0.50, 3 (0.38) |

(As below; notes at 56 to 68 s and at 34 to 50 s, in brackets the fourth draft.)

## After the third drafts: Volcano's ash, lightning and physics, Pressure twice as high, veils for Faultline's needles; Revolution is approved (2026-12-23, later that day; released in 0.3.0.1)

The owner, of the drafts called 3: "Revolutions is 100% ready, good job". "Pressure looks almost perfect so far. just needs about 2x more range/height to express itself during drops and loud portions
and kicks." "Faultline looks good! but i can tell the harsh spikes are tuned for high responsiveness and don't look as natural when slowed down, may have to rework them." And "volcano doesn't need to
start front and center. I liked how v2 started and moved ever so slowly. lightning does not look natural at all, it doesn't come from clouds at all, it comes from clear sky instead. Needs more
realism and attention to detail in the particles, physics, smoke (seems too fast), embers, etc. theme of v2 was alright, just needed all the tweaks that v3 brought, mostly scale and realism. i need
your best effort".

**Volcano**: the ground, the sea and the scale of the third version, the beginning, the slow drift and the cover's colours of the second. New:

- *The ash* was a pattern of noise sliding up a cone, its front 2.6 km high after 2.6 s. It is 512 billows in the simulation now (`docs/SCENES.md`, 1f): it climbs 600 m in two seconds, 1200 in five, 1800 in ten,
  rolls, swallows its own, leans with the wind, spreads out 2.5 km over the crater and is still there when the next drop comes. On the way: noise carried along by the flow for nine seconds, let go and
  taken up anew (drawn out like hair, the fast ash beside the slow); only the two nearest billows looked at (balls, straight edges and points where three meet); a column as wide as a chimney
  (it hid behind the fountain).
- *Lightning* was a drawing on the sky from above the ash, which was too thin and dark there to be seen. It is points in space now, a channel with 14 branches and 28 twigs, two to a heavy beat at most. It
  begins only where the billows are thick, and the ash hides what of it is behind. Its light falls on every billow by how far the channel is.
- *What flies* fell seventy times as fast as at that size it would: three times now (0.055 units a second a second, 1.15 before), with the air's drag by its size and the wind, worked out in closed form. Sizes follow a
  power law, and all shine by their heat alone; before, large ones were brighter as well, so a few hundred equal dots were all one saw. A clot falls on the ground's real height, hops, rolls, goes out.
- Small things at full size: house lights are points over their own reflections (they were slanted dashes), pines have hanging branches (they were pagodas), stars are a pixel or two, gullies wander
  (they ran like the grain of wood), rivers come out at the lip or lower on the slope, a drop sends a pressure wave through thin cloud.

**Pressure**: 2.35 times as high in a drop and in loud parts (`more`), a kick always, a calm part as before. With the peaks the whole bar rose and mirrored the lamp as a white slab: the height
goes with a power of the push now, and the lamp is a line with the song's colours about it. **Faultline**: `veil()` in place of `spikes()`; the notes' row of cells got a second reading, the same
as broad hills, for the veils to stand as high as.

| look | flash | over | jump | drop/x | ms | notes, frames late |
|---|---|---|---|---|---|---|
| Volcano | 0, 0 | 0 | 3.4, 2.6 | 1.31, 1.31 | 53 | 0.34, 1 (0.42, 1); 34 to 50 s: 0.34 (0.21) |
| Pressure | 0, 0 | 0 | 1.2, 1.9 | 1.39, 1.45 | 16 | 0.61, 3 (0.46, 1) |
| Faultline | 0.5, 0.5 | 0 | 3.4, 5.7 | 1.76, 1.70 | 14 | 0.46, 3 (0.45, 3) |

(Overcharge, Break The Sky; RX 9070 XT at 1440p with 4 samples; notes on Velvet Eclipse, 56 to 68 s, in brackets the look before.)

A trap: a look that took 50 s to compile once took 5 the next time. The backup was at work on the drive that holds the graphics driver's cache. Measure twice before looking for the reason in the look.

## Four looks after their second drafts: Faultline as it was, Pressure lying down, Revolution's needle first, a real volcano (2026-12-23; released in 0.3.0.1)

The owner, of the High drafts of that morning: "for volcano: badge can be more like the moon in the distant sky, less visible because of atmospheric fog, etc. volcano looks ok, but need to have a
lot more detail, look more epic and cinematic, slower lava flows, overall good work so far. Revolution: music should only start when needle touches, so it may need to be quicker at the
start. don't go too crazy with DOF at the needle close up. Good work. faultline: eww no bubblyness, that's not what i meant, i think i was try to explain a smoother response, go back. I did
like one of your screenshots though watching you work (attached). Pressure is good, but lean into the horizontal rather than circle". The picture was the first Faultline at 20, 62, 95 and
130 s with their badge in the gap. Then: "drafts".

**Faultline** is the look of 7a59ee8 again. Everything in it that hears the song goes through a simulation of four rows of cells now (docs/SCENES.md, 1f): the lips are two heavy strings that
the wave pulls at, a needle is up in a tenth of a second and gone in half a one, only the loudest of its neighbourhood stands tall, a kick's front slows down on its way out, lightning grows and
dies away in half a second, a third as many threads cross the gap. In five seconds of a drop 7.26 levels moved from frame to frame before and 3.90 do now, and of that 0.39 and 0.23 went
straight back; calm part 4.36 and 2.36, 0.35 and 0.19. In the gap stands the user's own badge (`"wrapped": "own"`), whole, sharp and lit, its bars shorter than on the badge so that they fit
beside the name; without one the cover, as before. A noise lookup became one cell, so it is faster too: 22 ms a frame before, 17 now.

**Pressure**: the pool is a bar 6 long and 1.2 deep, twenty-three places in a row under it, bass in the middle. A build-up draws it into a rod. The eye goes sideways and the picture is shifted
back (a view camera), so the bar stays level. The long lamp first drew a white outline round every hill; it stands over each hill now and is seen only from under it. The bar was black
between the glints until the ceiling got the cover's own light, large and soft.

**Revolution**: the needle came down in 2.6 s while the music played. It comes down in 1.15 s and touches on the song's first sound now. Half of the owner's songs sound within 0.1 s, so a
video may begin before its song (meta `"lead_in"`, docs/SCENES.md 1g): Velvet Eclipse, whose first sound is at 0.4 s, gets 0.8 s of picture first. `a_look_may_begin_before_its_song`
holds picture and sound of the file together. The usual fade from black hid the needle on its way down, so a video that begins before its song fades in within 0.35 s. The lens is a third
as far open close to the needle.

**Volcano** was made twice that day. The first (`c2b3c50`): a larger mountain with snow, clouds, rocks before it, lava that creeps, the moon pale in haze. The owner, of its draft: "not seeing any
lighting strikes, i just noticed, like the original, also the kicks affecting the particles is a little jarring, since it looks like they teleport a bit. the volcano also somehow looks small
still, like the scale is way off. Needs more lava in the explosions, needs to look more cinematic and epic and realistic like a real volcano. Change the color theme to match a real volcano's
colors just for this run. I know you can do better you just need to try harder". So it is a new picture: 3400 m of mountain 7 km off, across a sea, between pines, over a town. What was wrong:

- *It teleported.* The sparks of a kick were numbered by the kick's place in `u_beats`. At the next kick each has another place, so every spark in the air was dealt a new flight. And the
  fountain read how loud it had been at a spark's launch from the spectrum's history, whose rows slide by a frame each frame. Now a row of the simulation keeps what the song did at each
  sixtieth of a second for eight seconds, written once, and a flight has nothing of the present in it.
- *It was small*: see `docs/ART_DIRECTION.md`. The simulated bay is gone with its waves, and the mirror images of the sparks; the fire's path on the sea is drawn.
- *Lightning* was 0.07 s long and inside the ash. It is a bolt of four sizes of jag with six branches, strikes up to three times in a third of a second, and lights ash, slopes and sky.

Tried and left: rocks of round billows (lumps), a cloud belt of one thickness (a ring round the mountain), ash with little erosion (round puffs), a fountain whose sheaves lean out (wings), a
coast that capped the height (a table mountain), clots as bright as single sparks (a white egg over the crater), a glow as wide as the sky (a red night).

| look | flash | over | jump | drop/x | ms | notes, frames late |
|---|---|---|---|---|---|---|
| Faultline | 0.5, 0.5 | 0 | 2.9, 4.2 | 2.07, 1.92 | 17 | 0.42, 3 |
| Pressure | 0.5, 0.5 | 0 | 1.7, 1.8 | 1.48, 1.52 | 13 | 0.50, 3 |
| Volcano | 0, 0 | 0 | 2.4, 2.0 | 1.48, 1.44 | 45 | 0.21, 2 |
| Revolution | 1.5, 1.0 | 0 | 9.0, 13.5 | 1.36, 1.53 | 12 to 19 | 0.25, 1 |

(Overcharge, Break The Sky; RX 9070 XT at 1440p with 4 samples; notes on Velvet Eclipse, 34 to 50 s.)

## A lens and real water for the engine, five looks made with them, and the badge on seven looks' own objects (2026-12-22, the night; released in 0.3.0.1)

The owner, after High drafts of the new looks on Velvet Eclipse and the list of what the engine could not do: "can you add these?" (depth of field inside a look, points
of light that hide behind objects by themselves, smoother motion blur on very fast motion, real water or cloth simulation). "styles/looks that have an object like Saturn
should have the badge laid on the object like saturn as a new option in appearance. Gargantua, both Eclipses, Blob, Clouds (if is changes the look enough), Ocean (if is
changes the look enough), Orbit (just verify that new logic would work better or not)". "revolution, the badge should stay flat in the center of the record, filling up the whole
center with the wave form spectrum data showing as the border and should start a tad farther back to show the full needle". "pull over the volcano look, I want you to FULLY
remaster it like we did with Saturn. "generalize" it too (replace bird with volcano explosion)". "Both faultline and pressure need to be reworked. I kind of like Faultline, but it is
so big and busy, also needs a bit more viscosity", "Pressure too". And: "once you are done with all that, commit and build, but wait for my OK for push/release".

**The engine** (`docs/SCENES.md`, 1e and 1f; `lens.rs`, `sim.rs`, `shaders\post\lens.glsl`, `shaders\lib\sim.glsl`). A look asks for it in its meta; one that does not is drawn by the
text it always was. All 39 looks there were, drawn by the engine and the shaders of before and by these: the same to the bit.

- *A lens*: `scene()` and `particle()` say how far off and how far out of focus they are. Points behind what the scene shows are hidden pixel by pixel; out of focus they are discs with the
  light they had (28,011 before, 27,990 after); surfaces are blurred by a gather at half size, behind and before the focus apart.
- *Streaks*: a point is asked where it is as the sub-sample's share of the shutter opens and as it closes, and the way between is drawn by its exact integral. With one
  sub-sample it is 2.7 times nearer to what 48 show than a dot is. First tried as an even band with round ends: for a disc that flies less than its own width that is farther
  from the truth than no streak.
- *A simulation*: a grid of cells, tick by tick from the song's start, so a still is the video's frame to the bit, however it was come to. Frame 10,200 of a song takes a second and a half.
  Water with the short ripples ahead of the long, thick liquids, cloth in small steps. No look uses the cloth yet.
- `u_beats`, the last twelve kicks, and `u_billow`, a cube of billows for smoke and rock.

**The badge on a look's own object** (`"wrap"`, Appearance, "Lay it on the object"): round the dark sphere of Gargantua, the moon of both Eclipses, Blob, the globe behind Clouds, Ocean's moon.
Clouds and Ocean change enough to be worth it. Orbit: laid flat on its world by the new way it was worse than what was there; the owner chose the old picture with the badge as the ground
("this is the orbit one i liked"), so that is what the switch gives, to the bit, and with the equalizer on its bars play there. "the looks that are not off kilter should be not off kilter": the badge is
straight in all of them; in Gargantua it follows the disk's own tilt and its middle is the sphere's.

- The code for it was behind an `if` first, and that alone moved Blob by 1.4 levels on average with the switch off. It is a program of its own now (`#ifdef WF_WRAP`).
- A test found Orbit's bars missing: the badge's inks were only sent to looks that read its picture.

**Revolution**. The badge is the record's label, 1.10 in radius where the grooves begin at 1.46, upright for the camera, its border the wave's two lines and a crown of 104 bars that leans outwards. The
cover no longer hangs over the record. Every shot has the badge or the needle in the picture once the camera is there, and says which is in focus; the first one shows the needle and the whole head it
hangs from (`it_begins_with_the_whole_needle`). A shot over the badge took the place of the one over the lake.

**Faultline and Pressure** are new pictures. Pressure: a pool of thick metal; nineteen places under it push as hard as their pitch is loud. Faultline: a seam with melt in it, 13 places above and
under it; the drop opens it, and what the simulation does between the lips (a film that thins, tears and leaves strands) is not drawn by anyone. Notes and how late (Velvet Eclipse, 34 to 50 s; Default v4
0.59 and 1 frame): Faultline 0.53 and 3, Pressure 0.50 and 3. Pressure's first version sank half in 0.2 s and still looked thin; it takes a second now.
- The white wire was the sound wave as it is, a new one on every frame, and in the first High drafts it twitched in two calm pictures: of all that moved in a drop, 0.45 and 0.37 went
  one way and straight back in the next frame (Saturn 0.15). It is drawn through the simulation now, a row of cells that follow the wave within three frames and are stiff against each
  other, and the film grain is half as strong: 0.36 and 0.24, a third less movement in all, and the looks answer the notes better than with the raw wave (it was 0.47 and 0.44).
- An eclipse's moon stood in Faultline's gap three times, the cover's edge being mirrored as far as its middle. Only what is near the edge is, now.

**Volcano**, after jaserand-1985's: the rivers that are the notes, the lava that sinks before a drop and the drop as the eruption are theirs. New: the bay, the cover as the moon, the mountain's rock, the ash (a volume
of billows lit by the fire, the moon and its own lightning), rocks whose flight is worked out until they land, roll and go out, and the water both stand in. There was no bird in it (that is
Phoenix Rising); nothing in it is about one song. It was beautiful and deaf at first: 0.07 by `dev response`, because nearly all that moved was thrown seconds before. Now each river burns as
far down as its pitch is loud on that frame, the fire's light on the slopes, the ash and the water is the level and the kick of that frame, and the moon's halo is the sound wave: 0.57,
one frame late.

**Heartwood**: the lake is simulated water, dew drips into it, and its fireflies and sap have the lens.

Measured, whole songs, the two hardest (Overcharge, Break The Sky), and what a frame takes at 1440p with 4 samples (RX 9070 XT):

| look | flash | over | jump | drop/x | ms |
|---|---|---|---|---|---|
| Revolution | 1.5, 1.0 | 0 | 9.4, 13.5 | 1.36, 1.52 | 12 to 19 |
| Heartwood | 0, 0.5 | 0 | 1.2, 3.1 | 1.35, 1.33 | 21 |
| Faultline | 0, 0 | 0 | 1.5, 1.7 | 2.26, 2.27 | 5 to 6 |
| Pressure | 0, 0 | 0 | 1.1, 1.4 | 1.49, 1.45 | 13 |
| Volcano | 0, 0 | 0 | 2.9, 3.2 | 1.40, 1.38 | 14 to 21 |

High drafts of the five on Velvet Eclipse were made on 2026-12-23, at the owner's word "Drafts" (seed 0.37, as the first ones). Flashes in the worst second: Revolution 1.5, the other four 0.

## Saturn made anew, and four new looks: Revolution, Heartwood, Faultline, Pressure (2026-12-22; released in 0.3.0.1)

The owner: "can you pull in the new visualizations that are contained in this forked repo here" (jaserand-1985's, branch `rust-engine`, `cce9dca`), "also
Faultline and Pressure are new looks that I would like to integrate, but they were made on the old python engine". Of the seven looks in the
fork: "heartwood and the vinyl track one". "vinyl track one needs tuned camera movements though, moves too fast, i like the cinematic panning
though. heartwood needs more detail and polish", "should look more like a showcase with no repetitive camera angles/motions", "I need your
personal touch on both and the ones to port Faultline and Pressure", "let me know if the engine is preventing you from certain design ideas, I
would like to not be limited". And: "finish up the remaster of saturn please. I would like the badge to look like its a part of the surface of the
planet, curved/spherical while still being able to draw my badge bars".

The four are `pick`, Saturn is `main` as it was. No video was rendered; the owner judges them in the app or in drafts they ask for.

**Revolution** (`revolution.glsl`, `core\record.rs`, `core\flight.rs`). The land, the arm and the diamond are jaserand-1985's. Ours: the camera, the platter's
edge, the air.

- *Too fast*: the record made a turn in 12 s, so a low flight crossed eleven of its own heights a second, and the camera went up to the sky on every drop
  and down after it, the same two views each time. A turn takes 22 s now.
- *A showcase*: the flight is planned over the whole song before its first note. Fifteen shots, a kind for every part of a song; the seed deals them, and of
  48 deals the least repetitive is flown (`plan`). On 52 songs in three variations each: 9 to 16 shots a song, 1 of 1485 looks like the one before it, a
  shot comes twice in 28 of the 156 flights (long songs with many drops; then from the other side), 16 s a shot at the middle.
- *Calm*: at most 23 degrees a second, and no jolts: the biggest change of pace within a tick is 0.011 label radii a second. It was 0.055 before two causes
  were found, with the order of the shots dealt anew: a move whose time was up stopped dead (`x.min(26.0)`; now `held` slows it down), and the camera
  was lifted over the land from one tick to the next where it came in over the rim.
- Tried and dropped: one fixed order of shots (every video opened with the same five), and a greedy choice of each next shot (up to 38 of 460 alike, and the last
  45 seconds of a song from straight above).

**Heartwood** (`heartwood.glsl`, `core\heartwood.rs`). The idea and what the notes do in it are jaserand-1985's; the wood, the blossoms and the water are ours. Theirs
marched a tree of distances: an AMD card's compiler took five minutes over it, and it could not carry more detail. This one is grown on the
processor (space colonisation: the crown is filled with points that want light, and the wood reaches for them) and drawn as solid things: bark with light in its
cracks, 5200 blossoms, each a note that was played, 2600 loose petals, a wreath of roots that holds the cover, their feet under water. It compiles in ten seconds the
first time. The sky is the cover's own light far out of focus: 21 "pixels" across were too many, an eclipse's moon stood behind the trunk as a dark square; 7 are not.

**Faultline and Pressure**: "a little too responsive" (the drafts of 2026-12-21). `tools\response_check.py` is `waveform-engine dev response` now and gives the
same numbers. Notes and kicks (Skyward, 34 to 50 s): Faultline 0.54 and 2.04 before, 0.41 and 1.66 now; Pressure 0.64 and 1.91, now 0.52 and 1.33. Looks the owner
has accepted: 0.38 to 0.56 and 1.5 to 2.0. Attacks take two frames, what rises falls more slowly, weak hits crack nothing. Faultline was right at 3 flashes a second on Break The Sky
and is at 0.5; in a drop its pane opens wider, onto the cover itself, sharp. Pressure got an eye that drifts and studio lights that glide.

**Saturn**. The remaster was begun by GPT (Codex) and left unfinished; the globe, the rings, the ice and the light are its. The badge is ours. It lay in the picture as
a flat print, then as a round plate let into the globe (a porthole), then as a storm in the clouds at two thirds of the globe's width. The owner, on that one:
"For the Saturn one the badge should cover the whole planet sphere and be drawn behind the near planet rings", "only allow a slight border showing". So it
is the planet's face now: 94 % of the disc, laid on by angles, its wordmark along the latitudes, the planet itself wherever it is dark, behind the near
rings (`docs/ART_DIRECTION.md`, 5.4).

- A test caught what the stills hid: the bars on the globe were the badge's printed ones and stood still, because the look did not say `disc_meter`. They play now, the
  same heights and inks as in Emblem at the same moment. `a_look_that_prints_the_badge_plays_its_bars` and
  `saturns_badge_lies_on_the_globe_and_plays` hold it.

**The engine**, for what the looks needed (`docs/SCENES.md`, 1b to 1d): a look can lay the badge on something of its own (`badge_print`), know the whole song
(`u_memory`, `u_land`), be flown by a plan (`u_eye`) with the cover moving in the picture, and read the last kick, the last snare and the time since the drop (`u_struck`, `u_drop_age`).
`preview` has `--badge` and `--bars`.

Measured, whole songs, the two hardest (Overcharge, Break The Sky), and what a frame takes at 1440p with 4 samples (RX 9070 XT):

| look | flash | over | jump | drop/x | ms |
|---|---|---|---|---|---|
| Revolution | 1.5, 1.0 | 0 | 4.8, 10.9 | 1.26, 1.40 | 14 to 19 |
| Heartwood | 0, 0.5 | 0 | 1.3, 3.2 | 1.34, 1.33 | 23 to 28 |
| Faultline | 0.5, 0.5 | 0 | 6.2, 8.7 | 2.21, 2.09 | 22 |
| Pressure | 0, 0 | 0 | 3.3, 2.9 | 1.33, 1.48 | 42 to 44 |
| Saturn, badge and bars | 0, 0 | 0 | 5.0, 7.9 | 1.45, 1.49 | 11 to 16 |

**Left in the fork**: the looks Phoenix, Cathedral, Leviathan, Volcano and Phoenix Rising (Volcano came over the same night, made anew: the section above); its app's Sets, two looks in one
video, the story of a song, and lyrics by whisper.cpp. **What the engine could not do** then: a pass after a look's own (its own depth of field), points of light that hide behind a thing by
themselves, motion blur from more than a few copies of a frame, and anything simulated over time on the card (water, cloth). It can since that night.

## What a review of the whole project turned up (2026-12-22; 0.3.0.0)

The owner: "do a read only investigation of this project and look for any performance optimizations, bug fixes, features that you would
add that are missing, UI/UX improvements", then of 23 things in the answer: "ok fix these please", "and then release if confidence is
high enough". Left out by them: vertical clips, a thumbnail button, a flash check before rendering, lossless sound, more song formats, a
notification when a batch is done, new README pictures.

**Bugs**

- **Drops placed while listening landed late.** The Drops sheet's clock started when it asked Windows to play. It plays through the lyric
  editor's player now (`ui\src\sound.rs`, `player.rs`), whose clock is the samples the sound card has played, and a drop placed with D
  goes 60 ms before the press was seen (`TAP_LEAD_S`), as in the lyric editor. From a point it plays on until it is stopped; the view
  turns the page with it.
- **Renders count red flashes** (`stats::red_cells`, shared with `preview qa`): `flash` is the larger of the two, `flash_red` says it was red.
- **Time left of a mixed queue**: each song at its own quality's and look's speed (`model::Speeds`), learnt from finished renders.
- **`"0:20.5"` in config.toml was a drop at 0:00**: one reader for every place a time is written (`drops::pin_time`); one that cannot be read
  is an error that names the song.
- **Two songs of one file name** are two songs: the second is listed with its folder's name (`user.json` `song_titles`).

**Speed** (this PC, AMD card)

- The ring layer is not drawn for the looks that never show it (`Scene.ringless`), and Nebula steps over its empty corridor (at most 1 of 255
  off).
- **Drawing and encoding at the same time**: the card turns each frame into what the encoder takes (NV12) and hands it over two frames later
  (`waveform_gpu::Handover`); the encoder has a thread of its own. The colours are ffmpeg's own (at most 1 of 255 off, 0.03 on average).
- **Draft encodes with x264's `veryfast`**: a third of the processor time (10 s for 24), VMAF 96.2 for 97.1, files 9 % bigger. `superfast`
  made them much bigger.
- Against 0.2.0.0, 15 s of a song, the better of two each: High with the card's encoder Emblem 16.8 to 12.2 s, Orbit 19.1 to 13.5, Nebula 44.6 to
  27.6 (27 to 38 % less); Draft on the CPU 4.5 to 2.8. High on the CPU: no gain that can be told from the PC's other work (29.6 and 31.8 s
  before, 33.4 and 23.7 after).

**The drop finder, on songs it had not seen.** Three newer songs with a list by ear: 7 of 10 main drops, the other three found a sixteenth early
(0.15 to 0.17 s). `f()` looks a third of a second ahead, so the note of the fill before the drop had the drop's own sub-bass counted as its
own. `Rules::pickups`: an opening whose sub-bass only comes with the next one, within 0.2 s, is a pick-up to it. All 10 now, with any
threshold from 0 to 3 dB, and the 37 songs before are as they were (74 of 76, 3 false rings). `dev drop-trace <song> <from> <to>` shows what
the finder reads at every hard hit.

- **Unsure soft drops are suggestions.** 12 of the 24 it marked were wrong, and all but one of the 24 it was unsure of itself. Those are in
  `found` with `suggested`, dashed in the Drops sheet, and in no picture until they are kept (a click listens round one, a double-click, Enter
  or Keep it puts it in the list). A main drop with one inside goes on to its own end. False drops drawn on the 37 songs: 4, from 15.
- **Bars** (`Rules::bars`): of two close starts, the one a whole number of half bars from the song's sure drops, in a song of one steady tempo.
  It changes nothing on the 40 songs with a list: 48 of the 53 later drops of the steady ones are whole half bars from their first, but none
  of their ties was decided wrongly, and the one that is wrong (Beyond Gravity 1:53) is in a song whose tempo moves, where nothing can be
  counted. It is there for songs to come.
- The drops have a version of their own (`cache::DROPS_V`), so that a change to the rules does not have every song listened to again.

**Mood by one's own library.** The scale was the 38 songs of December 2026, fixed. The owner's own newer songs already lay at its end: kicks 3.5 to
5.2 a second where the 38 have 2.3, a brighter mix; ten of them within 0.02 of the most intense there is. `mood::Scale`: once the songs measured
so far are clearly not like the 38 (four standard errors), the library is its own yardstick, the 38 counting for four songs more, so that the
first songs of a new library are not off the end either. The app gets the scale from `info` and hands it back with every picture and video
it asks for: a picture and its video are made on one scale. `waveform-engine dev moods` shows every song's place and which looks it gets.

**"Fits each song" chooses from all 23.** The ten newest looks were `pick`, and their moods lay in the middle of the map, on top of each other:
simply let in, they would have got 0.7 to 3.5 % of the songs (an even share is 4.3 %). They are `main` now, at places found by a search that kept
each near its character (`dev moods` simulates it on a library; `every_look_gets_songs` on evenly spread moods): 2.6 to 7.0 %.

**The voice and the notes in every look** (`analysis\lead.rs`). What Voltage hears, shared: its arcs come out the same to the bit. House reactions, for all
but Voltage: the notes that sound stand out in the spectrum every look reads (`lead::rows`: each lifts its own bar, the rest gives way 5 %),
and the glow and the light breathe with the voice against its own last seconds (`Lead::breath`: 0 on average, so a look stays as bright
as it was; the pause before a drop dims it). `[react] voice`, a slider in Settings and in a song's Appearance.

- **Stereo is a switch, off** (the owner, shown it on: "can stereo eb an option off by default?"). On, the left half of the picture follows the left
  channel and the right half the right (`u_spec`'s green channel says which side is louder; `ear()` in `common.glsl`), and the light leans to the
  side a sound is on, over half a second.
- Measured on eight looks over a whole song with the stereo on: flash 1.0 at most, as before; jump, brightness and `drop/x` within a few
  hundredths of what they were. First tries were too faint to see (a lift of 0.42 with the rest giving way 14 % made the pictures smaller).

**Live preview** (`api live`, `engine\cli\src\live.rs`; `ui\src\views\live.rs`): Play on the large picture. The app plays the song and asks for the picture of
where the sound is, one at a time, a little ahead (it learns how much). The engine test holds it to the still of the same moment, byte for byte.

**The app**: Pause (the render waits between two frames: `{"pause": true}` on its stdin); title and artist from the songs' tags, on the title card and
in the video file (`[title] tags`); the queue in any order (drag, Alt and the arrows, a menu); Songs filtered by not made, made, queued, drops to
check; every video of a song in its menu; looks starred or put away (`look.favourites`, `look.hidden`; those put away are not chosen by Fits
each song).

## 0.2.0.0 (2026-12-22)

The owner: "ok port agent is 100% done now. Lets get ready for release", and, asked whether Kintsugi is in it: "Release with
Kintsugi". In it: everything since 0.1.0.74, which is the Rust engine, the review's fixes and Kintsugi. Not in it: the branch
`flat-looks`.

- **One changelog entry.** 0.1.0.75 never went out, and a release shows only its own version's notes, so its notes are part of
  0.2.0.0's. The Rust entry said that videos come out the same: true of the port alone, not beside new bass bars and warm covers.
- **Licences.** `rng.rs` and `ziggurat.rs` are carried over from `numpy.random`, which has notices of its own beside NumPy's
  (Kevin Sheppard's, PCG's, Julia's). They were missing from `licenses\NumPy.txt`.
- **Checked on `main`, as it would go out**: every test `release.ps1` runs, clippy and fmt as CI runs them, and the engine's tests
  in a debug build (CI had not seen Kintsugi: it was not pushed). `dev drop-score` says what `CLAUDE.md` asks for, and nothing changed
  since the last approved run. The installer (56.9 MB) put over a copy of an installed 0.1.0.74: the 35 files that are its
  user's unchanged, the Python parts and their caches gone, 41 of 41 songs with every fact and every setting the same. There, a
  made-up song became a whole video with nothing on the PATH but Windows and the ffmpeg that ships.
- **To try an installer on a copy, never run the real one with `/DIR`**: it would take over the installed copy's uninstall entry and
  shortcuts. Make a variant of `installer\WaveForm.iss` with another AppId, `DefaultDirName` set to the copy, `Uninstallable=no`,
  `CloseApplications=no` and without `[Tasks]`, `[Icons]` and `[Run]`. Start its engine in its own folder: it works on the folder it
  is started in.
- **Two of the app's tests timed out once**, while the drive the project is on hung (another program and the drive's driver; nothing
  of WaveForm's maps files into memory, which is what set it off). Alone and together they pass, in 20 to 80 s.
- **GitHub's build machine.** CI never runs `build.ps1`, so its new steps ran there for the first time with this release. What they
  need was looked up before: the image (windows-2025-vs2026, 2026-12-13) has the C++ runtime 14.52 and Inno Setup 6.7.1.
- **Released by hand.** `release.ps1` stops at files of other agents that git does not know, and everything it does before pushing
  was done: `git push origin main`, `git tag v0.2.0.0`, `git push origin v0.2.0.0`. After GitHub's Release run:
  `cargo test --release -- --ignored live_release` in `ui\` looks at the published installer and its signature as installed copies do.

## The engine is Rust (2026-12-21; released in 0.2.0.0)

The owner, 2026-12-19: "Ok ffmpeg and glsl is fine, but lets try to rustify everything else". `docs/RUST_PORT_PLAN.md` is how,
phase by phase, with what each was measured at against the Python engine: the same drops, hits and beat on every song, the
same frames (a few values off by 1 of 255 where lyrics are drawn), the same videos from the same look, the same words and
times from the speech model. What the Python's docstrings said is beside the Rust code. The sections below were written while
the engine was Python: where one names a Python file, this is where it lives now.

| Then | Now |
|---|---|
| `python -m stviz.api`, `python -m stviz.preview`, `python -m stviz` | `waveform-engine api`, `preview`, `make` (`engine\cli`) |
| `stviz/analyze.py`, `badge.py`, `mood.py`, `voltage.py`, `kintsugi.py`, `config.py`, `looks.py`, `timing.py` | `engine\core\src\` (`analysis\`, and a file by each name) |
| `stviz/gl.py` | the frame's numbers in `engine\core\src\motion.rs`, scenes and palettes in `scenes.rs`; the drawing in `engine\gpu\src\` (`gl.Solid`: `solid.rs` there, and in `core` for what makes them) |
| `stviz/cover.py`, `text.py`, `overlay.py`, `lyrics.py` | `engine\image\src\` (`cover.rs`, `text.rs`, `title.rs`, `lyric.rs`); reading LRC files in `engine\core\src\lyrics.rs` |
| `stviz/preview.py` | its cache in `engine\core\src\cache.rs`; its commands in `engine\cli\src\preview.rs`, `stage.rs`, `stats.rs` |
| `stviz/encode.py`, `pipeline.py` | `engine\media\src\encode.rs`, `engine\cli\src\pipeline.rs` |
| faster-whisper | `speech\` (`waveform-speech.exe`), driven by `engine\cli\src\speech.rs` |
| `tests\acceptance.py`, `tests\api_test.py` | `cargo test --release -- --include-ignored` in `engine\` |
| `tools\<name>.py` | `waveform-engine dev <name>` (`drop-score`, `drop-rules`, `drop-reel`, `all-visuals`, `encoder-check`, `app-icon`, `kintsugi-check`) |

Found on the way:

- **Whisper's input must be the same to the last bit.** With a spectrogram that differed in the last bit here and there
  (OpenBLAS adds the 201 terms of a band as two sums, the even and the odd ones), the same words came out, but a third of them
  a hundredth or two of a second away: the model rounds what it reads to 8 bits. With the same sums, the times are the same.
- **A busy PC and OpenMP.** The library's threads wait for each other by spinning for 0.2 s. At a low priority on a busy PC a
  30 s clip took 239 s; with `KMP_BLOCKTIME=0` (they sleep) 47 s, and 30 s with 4 threads instead of 8. On a PC half busy a
  whole song took 96 and 68 s instead of 133 and 114, and the file was the same every time. The engine starts the listener so
  (`engine\cli\src\speech.rs`).
- **The engine and its listener had never run together** until the last day: the comparison drove the listener by itself, and an
  old stub of it lay beside the engine in the build folder, where the engine looks first. `spoken_words_get_their_times`
  (`engine\cli\tests\engine.rs`) runs the two on a few sentences of Windows' own voice, which also says when it spoke each word.
- **`read_to_end` on a child's pipe** (the 0xC0000409 crash of 0.1.0.11) was about to come back in the engine:
  `media::encode::output` reads with `read`.

## A review of the whole project (2026-12-21; released in 0.2.0.0)

The owner: "time to review this project. What is your opinion on this audio/visual visualizer engine? Any improvements or
bugfixes that you would make?" Of what was proposed: "fix bugs except the language ones", "do an 'in between' on the
Sharper bass bars", "and Previews that match the video", "and fix handoff", "i'll tell the rust port agent later". Then, of
Glasswing: "that look always adds pink and blue to a gold cover", and, shown the other looks that did it: "Fix pinks first".

- **The bass bars** (`analyze._bass_apart`, `LOWS`). One 85 ms window tells apart notes 12 Hz and more from each other, so
  the bands from 30 to 235 Hz, a third of all of them, read 18 numbers between them and moved as one lump. How loud the
  bass is still comes from that window, so a kick comes when it always did; how it is shared out among the bands goes half
  of the way (in dB) to what a window of a third of a second hears (the sound at 1500 Hz, 512 samples). How alike two bars
  four bands apart move, once what they share is taken out: 0.45 to 0.49 before, 0.24 to 0.32 now (averages over groups of
  seven or eight songs), and 0.15 to 0.23 all the way (four songs), which was shown to the owner beside the old one. Tried
  first and dropped: each band's own level from the window that suits it (a long and a short one blended for the lows): the
  bass showed fewer separate shapes, not more (3.1 to 2.6 at best), and moved less.
  The drop finder reads the spectrum it was tuned on (`Heard.plain`). On 52 songs, old against new: drops, hits, onsets,
  sections, curves and every band over 300 Hz are the same to the bit. Analysis version 20.
- **Pictures that are the video.** A picture showed variation 0.37 of a look and its first ring; the video drew its own of
  both. Now `still` and `render` take a `seed`, and the ring follows from the look, the song's mood and the seed
  (`looks.ring_for`; `pick_circle` draws lots and remembers the songs before). In the app every song starts with a variation
  of its own (`views/looks.rs` `first_seed`), Shuffle goes to one at least 0.1 away, Back returns, and a song goes into the
  queue with the one shown (`Queued.seed`). With Fits each song a kept look's pictures have its seed, ring and colours.
- **Warm covers keep their colours** in the five looks that turn a cover's hue into others: Glasswing (`default_v4`),
  Magnetar, Mandala II, Astrolux, Cymatics. Each opened a gold cover up into rose, magenta or purple, most with blue in the
  metal or the reflection. Pink or blue, as a share of the light of the look alone, at its worst of three moments, on a gold
  and on an orange cover: Magnetar 45 and 70 %, Mandala II 69 and 76 %, Astrolux 39 and 65 %, Cymatics 10 and 71 %. Now 0 in
  all five, from red to yellow. How:
  - The colour beside the cover's own is the cover's second one (`C_HI`), as it is. Tried in its place: copper (everything
    one orange, a little salmon where it is bright) and the palest colours (silver rather than gold).
  - The deep light is `coppered` (`common.glsl`): a warm colour turned towards copper, stopping 10 degrees short of red. A
    fixed 13 to 15 degrees, Glasswing's first fix the same day, kept gold gold but took an orange cover to raspberry.
  - The cover's colour is deepened less on a warm cover: an orange squared is a red.
  - On cool covers nothing changed: 25 looks on six of them, at two moments, are the same to the bit. A pink cover stays pink.
  - Voltage keeps its violet sparks: real ones are, and the owner approved them on an orange cover. The looks in testing
    (role `test`) still turn a warm cover to rose.
- **What ships.** Every installed copy had this channel's drop lists, pinned looks, artist name and songs folder: a drop
  list is found by a song's title alone, so another artist's "Cosmic" got this channel's drops. `build.ps1`
  (`Get-InstalledConfig`) leaves them out. Without an artist name a title card has the title alone. A `[look.pin]` written
  into `user.json` by hand now survives a save in the app.
- **Two files of one song** (FLAC and MP3 in one folder) were two rows and two renders, both of the MP3: everything is kept
  by title, and the last file won. One row now, from the better file (`config.one_a_title`).
- **Dropped songs** were refused from a folder whose name starts like the videos folder's ("WaveForm Songs"): the check
  compared text, not folders.
- **Old analyses** stayed 60 days, 50 MB and more a song for each version of the analysis. Each version has its own folder
  now, and the ones before it go at the first run (`preview._prune`); a later version's stay.
- **The Look column** ran out under the Render column in the smallest window: the row with the switches was wider than its
  place. The song's title there takes what the rest leaves. (Its gallery keeps four looks to a row.)
- **This file** was `HANDOFF.md`, 1700 lines that every session read whole.
- Not done: boxes on the title card for letters its font lacks ("except the language ones").


## Kintsugi, Opus 5.6's look (2026-12-21; role `pick`; approved, released in 0.2.0.0)

**The owner on the second draft: "looks good enough for release / but not yet"; on 2026-12-22: "Release with Kintsugi".**

The owner: "a beautiful new music visualizer style option in waveform that shows off all your capabilities and attention to
detail", "general, not track specific", "something we could have never imagined could have been made", and a high quality
draft of a song of my choice. Everything accepted so far is light on black; this one is a solid thing.

- `shaders/scenes/kintsugi.glsl` (its header says what each part does) and `stviz/kintsugi.py`. The cover is a sheet of black
  lacquer with the badge set in it. Cracks run out from the badge through the first part of the song and fill with gold; in a
  groove the plates stand ajar and every kick goes out through them as a wave; a build-up bulges the sheet and hammers on it
  with its snares; a drop blows it into 820 solid shards, toward us and away into the dark, that drift round the badge as one
  slow wheel, tied by threads of gold, and are broken finer kick by kick; then they settle home one after another from the
  badge outward and molten gold runs in behind them. Each mending leaves more gold: finer cracks are gilded after each drop,
  and the song ends on a whole sheet covered in it. The badge never breaks.
- **The owner's notes on the first draft**: "lots of z fighting in the shards", "shards going back to the same place and
  stopping abruptly is jarring", "kick waves during full shard separations are also jarring for the shards / good idea though
  i like it". `tools/kintsugi_check.py` was written to measure each of them, on that draft first, then on every change:
  - *Pieces through each other*: 30 to 90 pairs at any moment of a drop, 99 px deep; none now, in the air, on the draft's song
    (on 36 other sheets: something touching in 10 of 396 moments, at most 8 px deep, far out). A burst used to put every
    plate and shard somewhere of its own; now seen from the front no piece ever lies over another (`poseOf` says why that
    holds), and how high each stands is free. Also: one sheet in four had two first cracks that crossed, with whole plates
    lying in each other; and 1,200 triangles at the sharp tips of pieces were folded over inside their own piece (`_inset`,
    `_hub`). In the groove a plate no longer slides aside into the next one; the wave only lifts and tilts them.
  - *Four to six copies of every gold edge side by side*, which looks like z fighting too: the pieces flew home at 19 to 26 px
    a frame with the usual four sub-samples. They are slower now, and `MORE` follows how quick they really are (copies at
    most about 1.5 px apart).
  - *Two more things that look like z fighting*: the window mirrored in a whole plate was torn into dark triangles along cracks
    that were not there (every hidden shard domed the glaze by its own size), and a blurred piece kept a hard, stepped outline
    before the dark (`lens`).
  - *The return*: all plates used to arrive on one frame at full speed (29 px a frame to none), turning back the way they had
    come. Now each starts and stops without a jolt, the later the farther out, and the wheel goes on forward to a whole turn.
  - *Kicks in a drop*: a plate's pace changed by 35 to 50 px a frame at once; now by 3 at most. **Light is quick, matter is
    heavy**: the kick is a ring of light that runs out over the rims, and the pieces only rise and sink in its swell. The house
    zoom on kicks is down to 0.25 here for the same reason. In the groove, where the sheet is whole, the wave is as strong as it
    was. (Tried there and dropped: the whole sheet opening round the badge on each kick. So much picture moving at once is a
    jolt of its own, eight times draft one's biggest step from frame to frame; what is left of it is a slow breath.)
- The notes: 96 slivers round the badge, each pushed out by a beam of light as far as its band is loud (the Default bars'
  curve). The plates hear the same spectrum later the farther out they are, and the seams carry it outward as a glow.
- The clock is the badge's setting, a thin ring gilded once round from the top.
- The gold follows the song's colors a little (champagne beside a cool cover, redder beside a warm one), the light behind the
  sheet takes them whole. The cover's Size and Brightness apply. The badge's equalizer plays when it is on.
- `u_seed` breaks every sheet its own way (11 to 14 first cracks).
- Engine, new: solid geometry (`gl.Solid`, meta `"solid"`, `docs/SCENES.md` 1d): depth, anti-aliased edges, a shadow map, a
  look's own memory of the song (`u_state`, handed over at each sub-sample's own moment), and more sub-samples in the few
  frames that need them. A look without `"solid"` goes through the same calls as before.
- Measured with `preview qa` (flash, over, dark, fog, jump, drop/x), whole songs: Break The Sky 0.0, 0, 0, 0, 4.5, 1.07;
  Sea of Glass 0.0, 0, 0, 0, 4.1, 1.28; One More Day 0.0, 0, 0, 0, 2.8, 1.16; Velvet Eclipse 0.5, 0, 0, 0, 3.6, 1.26. A pale
  cover's drop is hardly brighter than its sheet: the dark behind the pieces takes the place of a bright picture.
- 19 to 48 ms a frame at 1440p with 4 samples on a card shared with other work (Voltage 37 to 47 at the same moment). The
  sheet takes 1 to 2 s to break, once a render.
- Twelve other looks were drawn with the engine before and after, four moments each: the same to the bit. Acceptance has
  "5k kintsugi": no gap in the whole sheet, the burst on its drop's frame at 60 and 30 fps, the sheet closed again after
  it, nothing left over from the frame drawn before, no piece through another on three sheets, no jolt once thrown.
- What went wrong on the way, so that it is not met again: shard edges lit by an extrapolated distance (white flares, SCENES.md
  1d); gold with a diffuse term looked like cardboard (it has to mirror a room that is dark in most directions); threads
  drawn as evenly bright grains blew out when short; small shards everywhere in a drop read as confetti (plates that hold
  together, and break up over the drop, do not); a drift of glowing dust behind the shards read as static and went.
- Not in the README, the changelog or a release until the owner says so. The texts for both are ready in
  `previews\kintsugi_dev\README.md` (git-ignored), with the tools for another round: `serve.py` and `ask.py` (stills in a
  second or two while tuning), `motion.py` (how much a look moves on kicks), `gap.py`, `check_video.py`, `high.py`.
- Drafts 1 and 2: Velvet Eclipse, High (1440p60, 4 samples), the channel badge with its equalizer playing, seed 0.37.

## Astrolux's blades, the owner's floor and ceiling (2026-12-21; released in 0.1.0.74)

- The owner, on High drafts of One More Day after 0.1.0.73: the floor they meant was while music plays ("make it
  1.2x", "my main concern was only really the pre drop retractions", "silent should be like 0.01"), then "do 1.4", and
  of the ceiling (0.35 then) "make it 0.45"; on the draft of that, "Release them". `renderCrystalCrown`: `CROWN_FOOT`
  0.01 (a silent band's blade; the Default looks' bars stand 0.012), `CROWN_TOP` 0.45 (a blade at full level, in a drop
  and in a calm part alike), `CROWN_GAIN` (top - foot) / 1.4 = 0.314, `CROWN_DROP` 0.4 of that, `CROWN_CALM` 0.40; a
  build still does not squeeze the blades. The early-out follows `CROWN_TOP` (x 1.08, + 0.06). At 1440p a blade at the
  ceiling reaches about the cover's radius past the ring (195 px; 210 in a drop, the camera nearer). A band reads full
  only at about its loudest 2% (`analyze.py`, the spectrum's reference): about 1% of the blades stand at the ceiling.
- Measured on One More Day as in 0.1.0.73's section (0.1.0.72, 0.1.0.73, now): calm parts 0.123, 0.201, 0.145 tall and
  7.3, 11.2, 13.0 a frame; builds 0.121, 0.213, 0.173 and 9.7, 14.8, 18.4; grooves 0.162, 0.223, 0.180 and 10.5, 12.5,
  15.5; drops 0.246, 0.287, 0.266 and 18.4, 18.4, 23.8; the tallest blades (99.9th percentile) 0.458, 0.505, 0.528.
- `preview qa` (flash, over, dark, fog, jump, drop/x): One More Day 0.0, 0, 0, 0, 1.7, 1.53; Break The Sky 0.0, 0, 0,
  0, 1.9, 1.54; Nova Horizon 0.0, 0, 0, 0, 1.5, 1.49 (jump 0.1 more than in 0.1.0.73 on each). The High draft of One
  More Day measured flash 0.0.

## Astrolux's blades, a higher floor (2026-12-21; released in 0.1.0.73)

- The owner, on a draft of One More Day in Astrolux as 0.1.0.72 made it: "the main circle bars are still not expressive
  enough in quiet parts. they are also too muted in parts before drops. the 'floor' needs to be higher".
  `renderCrystalCrown`: the foot is `CROWN_FOOT` 0.09 (it was 0.05); the gain is `CROWN_GAIN` 0.24 x (1 + `CROWN_CALM`
  0.6 x calm) + `CROWN_DROP` 0.10 x release, calm = (1 - smoothstep(0.15, 0.75, u_energy)) x (1 - release); a build no
  longer squeezes the blades (they were x (1 - 0.48 tension): 0.52 of their height as a drop built). The early-out is
  0.54 (the tallest blade, (0.09 + 1.6 x 0.24) x 1.08, and its glint). Only the blades changed: their sparks (pool B)
  and the rings drawing in before a drop are as they were.
- Measured on One More Day from its analysis, the blades as the shader draws them (the median blade's height on screen,
  then its mean change a frame x 1000): calm parts 0.123 to 0.201 and 7.3 to 11.2; the 20 s before each drop 0.148 to
  0.224 and 9.6 to 13.1; builds 0.121 to 0.213; grooves 0.162 to 0.223; drops 0.246 to 0.287, their motion the same
  (18.4). The tallest calm blade (99.9th percentile) 0.508, a drop's 0.505. Tried and left: a lower exponent on the
  level (taller, but it moved less), twice the gain in calm parts (calm peaks over a drop's, 0.59).
- `preview qa` (flash, over, dark, fog, jump, drop/x): One More Day 0.0, 0, 0, 0, 1.6, 1.52; Break The Sky 0.0, 0, 0,
  0, 1.8, 1.53; Nova Horizon 0.0, 0, 0, 0, 1.4, 1.47. Drafts for the owner (One More Day, Draft quality, seed 0.37):
  before this change and after it. Their answer is the section above.

## Desktop smoothness, Astrolux's blades, Match colors (2026-12-20; released in 0.1.0.72)

- **The desktop.** The owner: "when using WaveForm for a while, the Windows desktop will become less and less
  responsive over time" (another user saw it too), "it seems to affect the desktop window manager". No leak was found
  by measurement: DWM's memory, handles and GPU memory and the session's window count stayed flat over six cycles of the
  picture lane's engine (started, 20 looks drawn, killed as the app's Job kills it), three runs of the app, and six
  engines (GL contexts) made and closed in one process as a batch render does (171 to 175 MB of GPU memory left after
  each close, not growing). The cause found: the engine handed the card each frame in one piece, and a card that
  preempts only between primitives (dxdiag "Graphics Preemption: Primitive", hardware scheduling on) let nothing else
  draw until a piece was done. A probe program (a tiny draw and glFinish, over and over) waited up to 49 ms while
  Gargantua rendered at 4K (p95 48 ms; Voltage 22 ms; 0.2 ms with the card idle). The render at below-normal GPU
  priority alone: median 0.4 ms, p95 still 48. The full-screen triangle cut into 8x8 squares alone: no change. What
  works: every full-screen pass is `gl.STRIPS` (4) bands, and a scene's pass and its particles go to the card in 4
  draws, each followed by glFlush
  (`Engine._pass`): worst wait 5.5 ms (Gargantua), 2.9 (Voltage), 2.4 (Astrolux). 104 frames (26 looks, two moments,
  720p and 1080p) hash the same as with the old `gl.py`; frame times are the same within noise (Gargantua at 4K 57 to 62
  ms before, 58 after). The app also starts every engine process at `BELOW_NORMAL_PRIORITY_CLASS` (`engine.rs`; ffmpeg
  inherits it); the window stays at normal priority.
- **Astrolux's blades** (the owner: the main circle bars are "not expressive enough. It has a hard time capturing the
  beats and vocals. It seems to want to follow the energy/loudness of the song instead. I think it should behave more
  like the circle bars on the default visualizations"). `renderCrystalCrown` reads `crownLevel` (`pow(spec(band),
  1.25)`, as `emblem.glsl`'s bars) where it read `specCurve` (21-point spline of a mip-blurred spectrum), and its height
  is `0.05 + (CROWN_GAIN 0.24 + CROWN_DROP 0.10 x release) x level`, no longer times section energy and loudness. The
  sheen and the tip glint take their attack from `crownWas` (where the band stood 60 and 145 ms ago). Only the blades
  changed: the sparks off their tips (pool B) still read the smoothed level. `preview qa` (flash, over, dark, fog,
  jump, drop/x): Break The Sky 0.0, 0, 0, 0, 1.6, 1.54; Nova Horizon 0.0, 0, 0, 0, 1.2, 1.49.
- **Match colors** (the owner: "on some of the visualizations, it doesn't alter the colors of the badge to match the
  themes like the "default" ones do. Can you make that a toggle option (default on)?", then "default off for cover
  art"). Settings, Logo and cover, one row: **Logo** (`[look] badge_recolor`, true) and **Cover** (`cover_recolor`,
  false). `cover.dress`: `the_badge` lays any badge into the look's colours in every look (the cover's hues, a named
  palette's, the song's own; WaveForm's "emblem" colours keep it as drawn); off, its own colours everywhere, the Default
  looks too. `the_cover` gives the cover in the middle and what a world shows of it (`u_art`) `tint()`: a quarter of
  the way to the look's colours when they are the cover's own, three quarters otherwise; its chroma is the blend of the
  two, so a hue across the wheel does not go grey (`_toward(vivid=True)`; the backdrop's arithmetic is unchanged, checked
  to the bit). `preview.pictures` gives a world its colours now; the app's still key has both settings. Tests:
  acceptance 5b, `api_test` (settings), `cargo test` (`match_colors_is_on_for_the_logo_and_off_for_the_cover`; the
  slider test runs in a 1000-point-high window: the camera slider is just under the fold of an 800-point one).

## Astrolux, another agent's look (2026-12-20; role `pick`; the owner: "added a new visual, release it", released in 0.1.0.71)

- `shaders/scenes/astrolux.glsl` (its comments say what each part does): three armillary rings round the cover over a
  mirror pool, crystal blades to the spectrum, braided ribbons carrying the notes (`clock_age`), the waveform on the
  outer ring, a shockwave and a globe lattice on drops, a jewel once round per song. 733,184 particles. The cover is in
  the disc (not a badge look) and behind (`cover_stage`, so Size and Brightness apply). Released as it came: nothing in
  it was changed here.
- Checked before it was committed: stills (calm, groove, drop, the channel's palette), acceptance, API; `preview qa`
  (flash, over, dark, fog, jump, drop/x): Break The Sky 0.0, 0, 0, 0, 2.1, 1.56; Nova Horizon 0.0, 0, 0, 0, 1.0, 1.50.

## Gargantua and Eclipse II (2026-12-19; role `pick`; the owner: "push new look updates", released in 0.1.0.70)

- **Gargantua**, `shaders/scenes/periapsis.glsl` (its comments say what each part does), Codex's black hole, finished by
  another session. The owner: "rename it to Gargantua". Only its name changed: the id stays `periapsis`, which sidecars
  name, as Glasswing's stays `default_v4` (`looks.ALIAS` takes "gargantua"). What the owner asked of it holds for any
  later change: cinematic and slow, so nothing changes size with the music (the camera follows the look's clock alone);
  no spray in front of the disk; the disk reaches both sides of the frame; detail is added, never taken away; the hole
  stays the darkest part of the frame at a drop; the waveform's hairline inside the ring, its wave a quarter lower than
  in the second version; a quarter more shine in drops and loud passages.
- **Eclipse II**, `shaders/scenes/eclipse_ii.glsl`. The owner: it "needs to have the "moon" replaced with the badge/cover
  art". It is a badge look now (`"disc_art": "emblem"`, `"disc_meter": true`): the badge in the disc, the cover behind
  (`cover.backdrop`), or the cover in the disc for a song that picks it. The badge moves with the kicks as in the other
  badge looks (`pulse` was 0). `placed()` scales the figure when lyrics make room. The bead burns over the badge's edge
  through the disc's visibility, as the first Eclipse's does.
- `shaders/post/composite.glsl`: the disc's picture is cut at its own edge. A disc drawn smaller (lyrics) reads the
  mipmaps, whose border is not clear, and left grey marks at its top, bottom and sides; they were in every badge look.
  Measured on 12 looks: only those patches change, up to 22 of 255 with lyrics, 5 at rest.
- Rejected by the owner on 2026-12-19: Periapsis II (a second version) and Chrysalis (a flight through a nebula). Their
  files and notes are in `previews\rejected scenes\` (git-ignored); the long notes on Gargantua's making are in
  `previews\wip\periapsis\NOTES.md` (git-ignored).
- Checked here before they were committed: stills (calm, groove, drop), all 16 palettes, acceptance ALL PASSED, API OK;
  `preview qa` (flash, over, dark, fog, jump, drop/x) on two songs each, at worst: Gargantua 0.5, 0, 0, 0, 3.2, 1.53;
  Eclipse II 0.0, 0, 0, 0, 2.4, 1.66.

## Aurora II, another agent's look (2026-12-17; role `pick`; the owner: "lets include the new aurora style and release", released in 0.1.0.68)

- `shaders/scenes/aurora_ii.glsl` (its comments say what each part does): a world (`"cover": "world"`, no disc,
  `"rings": ["none"]`), the northern lights over a mountain lake at night, a cabin with a lamp and a landing on a wooded
  island, the sky mirrored in the lake. Two curtains: a sheet folded back on itself (`sheet`, its spans solved at the
  turns) and a current wound round a moving eddy (`vortex`). Each ray owns a pitch: its foot shows the attack, higher up
  the sound that left the foot earlier (`RISE_TIME`, read from the full-rate spectrum rows with `shutterOffset`). The
  curtains sink through a build and the impact (`gather`) and rise over the drop (`openSky`); a drop adds a second
  sheet, and the newest drop's row of `u_hits` (`"ring_hold": 4.8`) sends a white wave through the curtains and a swell
  across the lake from the far end of the valley. Kicks light the foot (`drum`), bass travels out across the lake,
  treble attacks launch meteors, a crescent crosses the sky once per song (`moonPosition`). The cover is a faint glow in
  the sky (`art_soft`, `art_cap`, `u_cover_fit`), so Size and Brightness apply.
- Its colors are the song's (0.1.0.69; the owner: "it seems that the aurora II doesn't follow theme colors"): `light()`
  takes `tint(C_MID)` for the base of the curtains (`green`), `tint(C_HI)` for the lip and the air (`blue`),
  `tint(C_HOT)` high up (`red`), and the kick and drop light (`ice`) from those two toward white. The names are the
  Aurora palette's colors, which give the look as first made. In 0.1.0.68 they were fixed and the palette only tinted
  them, so all 16 palettes gave the same green, blue and violet.
- The original `aurora` (a world, role `main`) is unchanged.
- Checked here before it was committed: `check_scenes` clean, stills (calm, groove, drop), `preview qa` on the hardest
  song flash 0.0, over 0, dark 0, fog 0, jump 4.1, drop/x 1.38; acceptance ALL PASSED, API OK. Its study files are in
  `previews\wip\aurora_study\` (git-ignored).

## Mandala II, another agent's look (2026-12-16; role `pick`; the owner: "just updated Mandala", released in 0.1.0.65)

- `shaders/scenes/mandala_ii.glsl` (its header says what each part does): a badge look (`"disc_art": "emblem"`), a
  flower of pleated silk and enamel in three whorls; each petal owns a pitch, its fold opens to that note and the light
  in its veins remembers the attack. Lace in a tilted plane behind the corolla (fourteen loops) carries each note out,
  reaching a loop's far end about a second after the attack. The folds hold closed through a build and the impact
  (`fold`), then open over the drop (`bloom`); a main drop lets a flower of sparks loose, soft drops do not. In the
  second half of a song the folds turn over the other way. Point pass: `"particles": 670720` (AIR + 65536 points
  with fixed identities). The cover behind goes through `art_soft` and `art_cap`, so Size and Brightness apply.
- The original `mandala` (a world, role `main` and `drop`) is unchanged.
- Draft: `Subharmonic Horizon (Mandala II).mp4` (review folder) (High, the equalizer playing, seed 0.2601; flash 0.0).
  Checked here before it was committed: `check_scenes` clean, stills at 20 s, the drop and 130 s, `preview qa`
  Velvet Eclipse flash 0.0, over 0, dark 0, fog 0, jump 1.1; acceptance ALL PASSED, API OK. Its study files are in
  `previews\wip\mandala_study\` (git-ignored).

## Magnetar, Codex's look (2026-12-15, made beside Tension and Voltage; role `pick`; the owner: done)

- `shaders/scenes/magnetar.glsl`: the badge inside a twisted magnetic field. 768 flux lines on six sheets carry
  luminous dust; a note enters a line at its root and travels along it. Round the rim, 180 filaments (one per pitch)
  rise with the spectrum and spray sparks on new notes. A build draws the field in and a drop opens it out; a main drop
  sends a shell of sparks out at its real age (`u_hits`). A light circles the bezel once a song (`progress()`), the
  badge's equalizer plays (`meter`), and `"clock": [0.18, 0.32, 0.87]` slows the field in quiet passages.
- The engine's point pass it brought (`stviz/gl.py`, `docs/SCENES.md` section 1c): a scene with `"particles": N`
  (up to 2,000,000) also has a vertex stage, `particle(id, ...)`, compiled from the same file under `WF_VERTEX`.
  After the full-screen triangle, each sub-sample draws N points: Gaussian splats added before bloom, no depth buffer,
  radius capped at 14 px. Magnetar draws 880,768. `tests\acceptance.py` "5h particles" checks that the points leave
  the badge and its visibility alone, change with the seed and leave no trail across a seek.
- Its drafts were on Hold My Ground. Committed on the owner's word that it is done (2026-12-15).


## Voltage (2026-12-15; I to IV by Opus 5.5, V and the start of VI by Codex, VI finished by Fable 5.2; role `pick`; VI done, released in 0.1.0.62)

The owner on VI: "voltage is done. Almost, make cover art 15% more visible make a release". `cover_back` returns 1.15
times its light; measured in frames (three cached covers, three moments, outside the badge): the cover adds 18 % more
light on average, 16 to 22 % by moment.
Then (2026-12-16): "tune down the background bolts to be 20% less bright and fire 20% less often", and the "tiny edge
fringes" (the cage, `cage()`) "barely noticeable, but still there". `_sky` skips every fifth hit that would light the
sky (never a drop's) and gives every bolt 0.8 of its strength: on the synthetic song 2332 bolts became 1980 (the hits
left let more of their extra bolts through), the strongest 0.98 became 0.79. The cage's sparks have `FRINGE_REACH` 0.55
of their length and `FRINGE_LIGHT` 0.25 of their light.

**Voltage VI.** The owner on V: "Plasma arcs look better, but feel like they aren't realistic enough, like too much like a
kids plasma ball rather than a high voltage tesla coil complete arc", "more detail, better electricity physics/detail",
"the transitions from plasma back to normal", "more sensitive to the beats, grooves, vocals, drops, and music, and less
repetitive in the 'normal' static", "more background bolts too that scales with volume, as in low volume+kicks vs high
volume + kicks and everything in-between", "needs to feel more impactful", "we dont' need to be limited to 3 arcs also,
scale with music's energy", "Use your own intuition". Then: "no release, just want to see a finished voltage".

Codex was cut off by its usage limit with a first VI that compiled and passed `qa`. In consecutive frames at 1:1 its arcs
were still smooth, thick tubes that hardly moved, its voice sparks and branches were drawn four times side by side (they
moved between sub-samples), and the drop's white flash turned the dark grey. What is there now:

- **`stviz/voltage.py`** works the electricity out a song ahead (`timeline`, 1.5 s a song, once): a table of vec4s a frame,
  `u_discharge[43]`: the mix; the last kick and snare; 12 arcs (`_arcs`: when each strikes, how long the music feeds it,
  when it lets go and cools, where it lands; on a hit one arc leads, and successive hits strike opposite sides); 10 bolts in the sky
  (`_sky`: how many, how bright and how long by the volume the hit lands in); 5 notes (`_notes`: tonal peaks tracked from
  onset to release, spread over the rim by the song's own range, one leading). All of it on the analysis' 60 Hz ticks, so a
  Draft and a High strike alike and a seek can land inside a strike. `gl.py` hands it to a scene that declares it.
- **The arcs** (`voltage.glsl`, its header says it all): the coil fires 30 strokes a second, each a thin core that finds its
  own way round the channel's small bends (`route`: midpoint displacement with sharp, rare kinks; the smaller a bend the
  sooner it is thrown again), the four before it still glowing over it. `braid`: a second way for a moment. `tree`: the
  first stroke lights every branch it tried. Letting go: what is left at the badge falls shorter with each stroke (`reachOf`)
  while the gas along the way parts into beads, rises and goes out (`embers`). Standing arcs swell with the lead (`sing`).
- **Who does what**: kick: strikes from the badge, violet because they did not get across (`strikeOf`), and new arcs. Snare:
  the cage's wires spit inward (`cage`). Hats: sparks creep along the rim (`creep`). Notes and voice: a spark each. Build:
  the corona stands up and the cage crackles all round, then it draws in. Static gathers on one side and wanders.
- **Engine**: `post.flash` (default 1) scales the drop's white flash; Voltage has 0.30, its strikes are the flash.
- **Measured** (`previews\voltage_vi\respond.py`, `respond_show.py`: the light outside the badge at each event against the
  0.1 s before it, V's video against VI): kicks in loud parts 1.19 to 1.91 times, in quiet ones 2.08 to 3.38, snares 1.09 to
  1.51, notes outside drops 1.10 to 1.22, in drops 0.99 to 1.08; following the volume within a phrase 0.26 to 0.48. Bolts in
  the sky a kick: 1.2 under volume 0.4 up to 3.8 over 0.9, seven times the light. The owner has not judged any of it by ear.
- Checks: `qa` One More Day flash 1.0, jump 13.8; Break The Sky 1.5, 14.4; Sea of Glass 1.5, 16.6 (one kick at full size out
  of a hold, 70.80 s; looked at: a strike, no strobe); over, dark and fog 0 on all three. 18.9 ms a frame at 1440p with 4
  samples. 783 stress frames (12 seeds, 60 and 30 fps, palettes, badges, lyrics layout), odd sounds at three rates;
  `tests\acceptance.py` ALL PASSED with a new "5j voltage".
- A change to `stviz/voltage.py` alone does not redraw the app's stills (their key has the shader's time): touch the shader.
- Scripts and stills (git-ignored): `previews\voltage_vi\` (`strip.py`: consecutive frames with what drives them, also
  cropped at 1:1; `see.py`, `validation.py`, `edge_cases.py`, `sky_check.py`, `notes_view.py`; the steps as `voltage_vi_*.glsl`,
  Codex's as `voltage_vi_b.*`, V as `voltage_v.glsl`).
- Draft of VI: "Voltage VI" (One More Day, High, the equalizer playing, seed 0.37) in the review folder, next to V: flash 1.5 at
  most, all four drops on their own frame, the sound where the song has it (0 ms at five places). 6 min 40 s to render.

**Voltage V** (Codex): the badge got its wound metal rim and the tiny spark that makes one lap in its track; the distant
lightning crosses the frame; three long arcs (bass, mids, treble) slid over the cage, whose mesh shows only where an arc
lands; the light leans toward the selected colours ("dont forget that color should lean towards the color theme chosen").
The rim, the tracker, the mesh and the colours are still V's. Earlier rounds are described below.

The owner on Tension's draft: "progress tracker is too visible. try a different style", "rainbow effects are a little
much", "the style seems pretty minimal, just a 'simple' ring", "rejected. try something else. this should be a
visual/audio cinematic experience". High draft of One More Day again.

- `shaders/scenes/voltage.glsl` (the header says it all): the badge is charged and the music is its discharge. The
  StaticTrapeze badge already has lightning printed round its rim; this carries that charge out into the frame.
  - Calm: a few long plasma filaments, as in a plasma lamp, wander out from the rim on the musical clock. Each stands
    in its band's direction (bass at the top, mirrored) and reaches as far as the band is loud, so the tips draw the
    spectrum's outline; kicks light them and throw them a little further. Louder passages bring more filaments, quicker,
    with branches (20 at most, the seed sets where they stand and how they wander).
  - Build: the filaments are drawn back into the rim, a white corona gathers there and crackles (short jagged sparks
    re-drawn 14 times a second, small enough not to count as flashes).
  - Drop: lightning to the frame's edges, seven jagged branching channels (one or two great ones), a new set per drop
    (seeded by the drop's start; meta `ring_hold` 60 keeps the drop's row so long drops keep their set). Cores flicker
    on every kick, the wide glow holds (a wide light that flickers is a strobe). Sparks thrown off on the kicks fall as
    they cool; one soft swell of light, the drop's shock, runs out through the air. The plasma steps back in a drop.
  - The air: a dark haze lit where the discharge is, the storm flickering far off in it now and then (dim, slow, more
    often when the music is loud), the cover dim and soft behind it all.
  - Clock: a small ball of lightning drifting once round from the top at 0.93 of the frame's half height: a few
    pixels, dimmer than the filaments (the owner found Tension's ball and its knot of rings too visible).
  - Colours from the cover, cores white-hot: blue covers give blue lightning, gold ones gold; no spectral colours.
- What came first and did not work (stills only, nothing rendered): "Radiance", the badge as a light in a cloud of
  black glass debris in haze, with volumetric shafts, a blast on the drop and the debris falling back. Per-shard
  shadows made a starburst of planks, broad shadows from drifts made muddy brown haze, and the debris read as
  confetti. Its last state is in `previews\radiance_dev\` (git-ignored).
- Checks: `qa` One More Day: flash 0.5, over, dark and fog 0, jump 9.7, drop/x 2.54; Break The Sky: flash 1.0, jump
  3.4, drop/x 1.50. 17.8 ms a frame at 1440p with 4 samples (Cymatics 15.5). `check_scenes()` []. Stills on the covers
  of Deep Territory, Velvet Eclipse, Above the Clouds, Gold to Silver, Break The Sky, Sea of Glass.
- Draft 1: One More Day, High (1440p60, 4 samples), the channel badge with its equalizer playing, seed 0.37. The
  owner: "Looks nothing like electricity at all. i like the idea, but model it after electricity/lightning/tesla coil.
  Attention to detail matters here with how it behaves with the waveform data", "model it after ACTUAL
  electricity/lightning/tesla coil".
- Round 2 (the round-1 list above is what it replaced; the shader's header has round 2): the badge is the top load of a
  singing Tesla coil. What made round 1 read as roots and fire rather than electricity, and what replaced it:
  - Shape: smooth wavy filaments and orange glow. Now every spark is straight pieces with kinks at every scale, the
    angle about the same at each (`kinks`: piecewise-linear noise, amplitude times frequency constant per octave), the
    tortuosity real sparks and lightning have; it forks, each branch leaving at an angle and bending back to follow
    the field, carrying a share of the current, thinning to every tip. White-hot cores, the blue-violet glow of air
    breaking down (physical colours: the cover's are in the backdrop, not in the sparks).
  - Time: filaments that persisted and wiggled. Now a new set of sparks every frame (a coil fires again and again; a
    camera catches one set a frame), so it crackles as footage of a real coil does; only the corona and the air's
    glow are smooth.
  - The music: a spark stands in its band's direction (bass at the top) and is as long as the square root of the
    band's power (a Tesla coil's spark length goes so with power); longer sparks carry more current; highs bring more
    sparks; each frame's sparks are as strong as the waveform in the frame's 43 ms against the moments round it
    (`u_wave`); quiet notes still throw small sparks (the owner on Cymatics' outro: "too still even though there were
    quiet sounds still playing"); silence leaves the corona.
  - Kicks fire a bolt where the music is loudest; in a drop, lightning to the frame's edges, the same channel through
    its return stroke and the strokes after it. The kick's moment comes from `u_kick` itself (age = -0.18 ln u_kick
    for a full kick: constant while it dies away, so the channel holds and a new kick gets a new one). The re-strike
    flicker is in the thin core only; the glow follows `u_kick` smoothly (with the flicker in the glow `qa` gave 3.5
    flashes a second). Five bolts at the drop's first kick. Streamers shrink while a bolt carries the charge.
  - Gone: the plasma tendrils, the drop's shock ring, the sparks thrown off, the far storm flickers, `ring_hold`.
- Checks (round 2): `qa` One More Day: flash 2.0, over, dark and fog 0, jump 12.9, drop/x 1.60; Break The Sky: flash
  2.0, jump 5.9, drop/x 1.51. 14.6 ms a frame at 1440p with 4 samples. Stills on the six covers above: white-violet
  discharge on each, the cover's colours behind it.
- Drafts of round 2: "Voltage II" (One More Day, High, the equalizer playing, seed 0.37), then "Voltage III", the
  same with quiet notes throwing visible sparks (II's first 35 seconds were nearly empty).
- The owner on III: "electricity speed can be lowered slightly", "Kicks should probably have quick 'big' arcs", "on
  average it should be pretty small arcs since beats and kicks and drops have all the 'energy' for this style, but the
  floor/calm parts can be the near same as current", "by nature electricity is 'peaky'", "when an arc is long enough,
  long enough to touch the edges of the screen, it should be more 'plasma like' and slow, like how a real tesla coil
  behaves with a faraday cage", "strikes and plasma arcs should have realistic lighting that affects the badge too, as
  that lighting should be the 'light' source in this style", "we are almost there!"; then "should be more color
  matching. just slightly", "the tracker should be a little 'sparky' around the badge border, not out in the
  background", "the slow dissipating bolts are good, but only for background purposes, not the 'main' arcs and
  bolts". Asked, they chose: a spark lives 1-2 frames, keeps its path and grows outward; a kick's arc goes half to
  three quarters of the way to the edge by how hard it hits, gone in about 0.2 s; arcs reach the edge and turn to
  plasma whenever the music is loud enough (not only in drops); the badge dimmed and lit by the arcs, its equalizer
  still glowing on its own.
- Round 3 (the shader's header has it):
  - Streamers: each of the 14 lives one or two frames (62 % a pair: 72 % of its length, then all of it on the same
    path; its second frame reads the spectrum a frame back, so the shape holds), about 0.7 new sparks a slot a frame
    instead of 1. As long as 0.38-0.44 times the square root of its band's power whatever the volume, plus up to 0.48
    the moment its band rises (`riseAt`: the band now against 0.09 s before): small on average, peaky. Shorter while a
    kick's arc or plasma carries the charge.
  - Kicks: one arc (two in a big moment: `u_big` over 0.4, or a drop) toward where the music was loudest as the kick
    hit, 0.5 + 0.25 x hardness of the way from the rim to the frame's edge (`toEdge`); hardness is the low end's rise
    at the kick's moment, with `u_big`. Gone by 0.24 s of the kick's age as `u_kick` gives it (-0.18 ln u_kick, as in
    round 2): a weaker kick reads as older, so its arc is dimmer and shorter-lived. A calm part's at a quarter
    (`kickW`). Four arcs on a drop's first hit (`u_impact`), gone in 0.3 s.
  - Plasma: `Pz` = smoothstep(0.58, 0.86, max(u_energy, 0.92 u_drop)). Up to three arcs (Pz past 0, 0.40, 0.75), each
    from its own third of the rim to a point on the frame's edge. Short of it, a long streamer reaching (a new one
    every two frames); connected, `plasmaArc`: the strike's jagged path kept, writhing slowly (three drifting waves
    pinned at both ends), bowed upward by its heat, hot knots drifting along it, a thick core and a wide sheath, a hot
    spot where it roots and a splash of short sparks where it lands. A new path when `u_kick_acc` x 0.05 passes a
    whole number: every several seconds of drumming, on a hit (x 0.7 re-routed on nearly every hit of a drop).
  - Far off: a kick sometimes (20-70 % by `u_big`) lights a soft-cored bolt far behind, which fades with `u_kick`
    as round 2's bolts did. The main arcs are the quick ones.
  - Light: `lineLight`, the light of a straight source on a surface h behind it (1 under a long source, (h/d)^2 far
    off, cos-weighted). Every spark, arc and plasma channel is a source. The backdrop (h 0.22, the far bolts 0.10)
    is the cover times 0.30 + 1.3 E, and the air glows with E. The badge (h 0.10) gets the light map's gain 0.50 +
    1.2 E / (1 + 0.45 E): dimmed where nothing fires, its rim brightest where a spark roots; with the equalizer,
    `meter(q, 1)`'s print gain is multiplied by it and its LEDs are left alone.
  - The glows read a spark's sideways offset rather than the slope-corrected distance: that one steps at every kink
    and drew combs in the plasma's wide glow.
  - Colours: the physical white-violet with a little of the cover's palette (cores 10 %, glows 28 %, halo 32 %, the
    light on the backdrop 35 %).
  - Clock: a hot spot just outside the rim crawling once round from the top, four small sparks hugging the rim off it,
    new every two frames. The ball of lightning out in the frame is gone.
- Checks (round 3): `qa` One More Day: flash 1.0, over, dark and fog 0, jump 8.1, drop/x 2.74; Break The Sky: flash
  1.5, jump 8.1, drop/x 2.14. 12.3 ms a frame at 1440p with 4 samples (round 2: 12.6). `check_scenes()` [],
  `tests\acceptance.py` passed. Stills on the six covers above: the arcs light each backdrop in its own colours.
- Draft of round 3: "Voltage IV" (One More Day, High, the equalizer playing, seed 0.37).
- Stills and scripts (git-ignored): `previews\voltage_dev\` (`see.py`, `covers.py`, `high.py`; round 1 as
  `voltage_round1.glsl`, its steps as `voltage_v*.glsl`, round 2 as `voltage_round2.glsl` and its steps as
  `voltage_r2*.glsl`, round 3 as `voltage_round3.glsl`).

## Tension, Opus 5.5's look (2026-12-15, the day's third answer): rejected, removed

Rejected on its first draft (the owner's words are in the Voltage section above). The scene was removed; it is in git
history (09e322d) and `previews\rejected scenes\`. What follows is how it was made.

The owner asked once more for "a beautiful new music visualizer style option ... that shows off all your capabilities
and attention to detail", "general, not track specific", "something we could have never imagined could have been
made", with a High draft of One More Day. A channel look (`"disc_art": "emblem"`), abstract light round the badge like
the two accepted ones, but a phenomenon neither uses: photoelasticity, the colours stressed glass shows between
polarising filters.

- `shaders/scenes/tension.glsl` (the header says it all): the badge is fitted into clear crystal between two polarisers
  on a light box; unstressed crystal is dark, stress turns the light's polarisation and comes through in the
  interference colours of the Michel-Levy chart. Every pixel's retardation is summed over 16 wavelengths through CIE
  colour matching (table made with Wyman's fit), with the lamp's spectrum (white narrowed toward the cover's colours) and
  the crystal's dispersion; rings finer than a pixel are averaged analytically (their cosine term attenuated by the
  retardation's change across the pixel, `fwidth`).
  - Equalizer: a hoop of crystal (a round glass rod) round the badge, bent into the spectrum's outline (15-band
    B-spline, bass at the top, a sixth of a second of history so it heaves and does not twitch). Its stress is beam
    bending, `sigma = E (k - k0) y` from the outline's curvature, plus stretch: stripes along it about a dark line,
    bright where it bends hard, grey glass at rest; a loud passage stretches it into the second order's blues and
    greens. Retardation follows the rod's thickness (colour fades at its outline); it refracts the backdrop and has a
    glint.
  - It rings like a bell: its bending modes n = 2, 3, 4 driven by the bass attacks of the last two seconds (each mode
    the convolution of `thump(age)` with its own decaying sine) and struck hardest by the drop's row.
  - Bezel: a narrow band of fine rings at the rim (exp profile, crisp edge just past the first order so no white glow),
    and Flamant rosettes at 20 pins (compact, so their low-order tails do not haze).
  - Thump: the badge's swell presses harder (new rings at the rim, the hoop stretched). Build: the fit tightens, the
    hoop draws in. Drop: one thin stress wave (a Gaussian packet of about three orders) leaves the badge and runs off
    the frame (meta `ring_hold` 3.5). Polarisers turn slowly: faint isoclinic brushes. Clock: a steel ball at 0.93 of
    the dial with its own knot of rings. The seed sets the rod's gauge and gap.
- What did not work, so it is not tried again: filled stress fields round the badge (Flamant 1/r, Lame, Kirsch) wash
  the frame in first-order white or read as tie-dye bands; many orders average to a cream fill; per-pin rosettes alone
  are a crown of "eyes"; a stress ring per attack is a target of rings (and Cymatics' device). Thin lines on black are
  what look good: the hoop and the one drop wave.
- Checks: `qa` One More Day: flash 1.0, over, dark and fog 0, jump 1.4, drop/x 1.27; Break The Sky: flash 1.0, jump 1.3,
  drop/x 1.24. 19.5 ms a frame at 1440p with 4 samples (Cymatics 17.5). `check_scenes()` []. Stills on the covers of
  Deep Territory, Velvet Eclipse, Above the Clouds, Gold to Silver, Break The Sky, Sea of Glass.
- Draft 1: One More Day, High (1440p60, 4 samples), the channel badge with its equalizer playing, seed 0.37.
- Stills and scripts (git-ignored): `previews\tension_dev\` (`see.py`, `covers.py`, `high.py`, the earlier versions as
  `tension_v*.glsl`).

## Cymatics, Opus 5.5's look (2026-12-15, the day's second answer; accepted, released in 0.1.0.61; role `pick` since)

The owner asked again for "a beautiful new music visualizer style option ... that shows off all your capabilities
and attention to detail", "something we could have never imagined could have been made", with a Standard draft of
Deep Territory. Every look rejected so far depicted a thing, creature or place (Fountain, Dandelion, Sanctum, Pelagia
and the rest); the one accepted, Glasswing, is light round the badge. So this is a channel look (`"disc_art":
"emblem"`) and nothing in it is a picture of anything: it is light.

- `shaders/scenes/cymatics.glsl`: the badge stands in a shallow pool of clear liquid with the cover on its floor; the
  music drives the badge, the badge drives the liquid, and the liquid gathers the lamp's light into caustics on the
  floor. Everything that moves is one surface's slope field (`slopes()`); its Jacobian (finite differences, a pixel
  either way) gives the light, 1 / |det J|, three times with a slightly stronger bend for a fringe each (dispersion,
  in the look's colours). Caustics only move light about, so the frame's average hardly changes: no flashes.
  - Equalizer: a mound round the badge, each direction as high as its band (15 bands joined by a B-spline, Default
    v3's way, bass at the top); its fold is a bright line as far out as the band is loud.
  - Rings: each direction carries its band out from the moment it left (`clock_age`); the bass sends long rings, the
    mids short ones. Soft: no bright ring on every kick outside a drop (the owner's ring rule).
  - Figure: standing N-fold waves (Faraday waves), N = 5..8 from the seed. The second half of the song has N + 2
    (wrapped into 5..8), faded over between 0.55 and 0.65 of the song, so a later drop draws a figure of its own
    (Deep Territory at seed 0.37: 6-fold, then 8-fold).
  - Drop: the drop's ring (`hit_rings`) is one great ring of liquid; the figure crystallises behind it.
  - Clock: a floating drop at 0.93 of the dial, once round from the top; its lens gives a bright point and a ring of
    shadow, and it draws a Kelvin wake (two arms at 19.5 degrees).
  - The cover keeps its own colours under the lamp (only the gathered light carries the look's); a pale cover is
    held lower, or the pool turns to haze.
  - Its own clock (`[0.12, 0.30, 0.80]`): caustics amplify every change in the waves, and at the musical clock's pace
    a drop's lattice boiled. At 0.8 of real time it evolves.
- Checks: `qa` Deep Territory: flash 1.0, over, dark and fog 0, jump 1.0, drop/x 1.33; Break The Sky: flash 1.0,
  jump 1.7, drop/x 1.32; Above the Clouds: flash 1.0, drop/x 1.24. 16.5 ms a frame at 1440p with 4 samples.
  `check_scenes()` []; `tests\acceptance.py` ALL PASSED. Stills at seeds 0.1, 0.37, 0.6 and 0.9 (5- to 8-fold) and on
  the covers of Gold to Silver, Above the Clouds and Velvet Eclipse.
- Not in the terminal runner's menu (it prints the four Defaults by hand); `--look cymatics` and the app find it.
- Draft 1: Deep Territory, Standard, the channel badge, seed 0.37. The owner: "I like the water idea. lean into it.
  make ripples and reflections MUCH more accurate and polished. then do a high quality draft with the badge equalizer
  too".
- Round 2, the water made real (the shader's header says it all):
  - The surface is one height field whose waves obey water's dispersion, w^2 = g k + (tension / density) k^3, on the
    look's clock: six wavelengths (0.40 down to 0.052), each driven by its band, each carrying the sound it set out
    with at its own group speed (`clock_age`), its crests at their own phase speed, the short ones damped by viscosity
    (2 nu k^2), steep crests sharpened (second-order Stokes). A kick's packet spreads into rings within rings.
  - The drop's ring is a ring train from the drop's row in `u_hits`: every wavelength's group leaves the badge at
    once, so it spreads as a stone's rings do in a pond.
  - Reflections, by Fresnel's law for water: a ring lamp low over the water is mirrored as a ring round the badge,
    nearly perfect in a calm passage and bent and broken by the waves, its diffuser a soft sheen; a small lamp high
    overhead glints on the ripples' flanks (not on the dimple's wall, where it made blots by the badge). Fine
    capillary ripples driven by the treble shimmer the reflections only: a mirror image is far more sensitive to
    them than the light on the floor. Four plane waves in the caustics made a honeycomb mesh over the frame.
  - Refraction and caustics use the same slope with the pool's own constants (1.5 deep, n 1.333: 0.375 a slope);
    the light focuses under the crests, so the equalizer is a dimple (the water drawn down round the badge).
  - The cost went down: what the sound drives is read once a pixel (`Sea`), only the waves are evaluated five times.
    11 ms a frame at 1440p with 4 samples.
  - Checks: `qa` Deep Territory: flash 1.0, over, dark and fog 0, jump 2.4, drop/x 1.47; Break The Sky: flash 1.0,
    jump 3.7, drop/x 1.35; covers of Gold to Silver, Above the Clouds, Velvet Eclipse; acceptance ALL PASSED.
- Draft 2: Deep Territory, High (1440p60, 4 samples), the channel badge with its equalizer playing (the song's own
  colours' "equalizer"), seed 0.37. The owner: "ripples should continue until they are off screen especially during
  drops... do another attention to detail pass please".
- Round 3:
  - Why they stopped: the engine handed the drop's row over only while its ring lives (2.25 s), so the slow groups of
    the train vanished mid-screen; a kick's ring keeps its own sound only while it is younger than the spectrum's 4.27
    s, and at the old speeds a groove's rings got about 0.9 out before they blurred into the long average; and the
    lamp lit the edges a third as much as the middle.
  - Engine: scene meta `ring_hold` (seconds, `gl.hits_at(..., hold)`, `Engine.ring_hold`, set by `pipeline` and
    `preview.dress`): the newest main drop's row stays that long, after the others. Every other look leaves it at 0
    and gets exactly what it did (acceptance checks the row's going, its keeping and that nothing is added while the
    ring lives). Cymatics: 6.5 s, its train runs until it has left the frame.
  - The water 1.5 times as fast (G and S times 2.25, viscosity with them) and its clock `[0.15, 0.32, 0.85]`: a ring
    crosses the frame within the sound the engine remembers in a drop (to the corners) and gets 1.2 out in a groove.
    The lamp lights the pool out to its edges (half as bright there as in the middle, was a third).
  - Detail pass at full size: the overhead lamp's glints fade beyond 0.95 (far out only the steepest ripples could
    give one: specks), are softer and dimmer; the treble's shimmer on the reflections is half what it was (it bent
    the mirrored ring into a zigzag like lightning); the train's two shortest wavelengths are weaker (a hard thin arc
    at its front).
  - Checks: `qa` Deep Territory: flash 1.0, over, dark and fog 0, jump 3.4, drop/x 1.46; Break The Sky: flash 1.0,
    jump 3.8, drop/x 1.34. Acceptance ALL PASSED, API OK.
- Draft 3: Deep Territory, High, the equalizer playing, seed 0.37. The owner: "transition to calm is a little too
  fast, let it be more natural, Currently I see the rough waves literally slow down instead of dissipating normally
  (offscreen like it should)", "progress tracker doesn't seem to have any refraction effects", "the badge thumping
  interacting with the water seems to be missing something, i can't tell what it is though", then "do another polish
  pass on the physics and water".
- Round 4:
  - The slowing down was the look's own clock (meta `clock`): when a drop ended its pace fell, and every wave on its
    way slowed where it was. The water runs on real time now (G and S such that a drop moves as it did): a wave keeps
    its speed and leaves the frame. And nothing of the moment's state is laid over waves already out: each carries
    the sound it left with, a kick's ring included; a build makes only what leaves the badge smaller.
  - The figure rings down: it is driven by what the music was over the last 3.4 s, each moment weighed by how much
    of it the water still holds (1.4 s to fall to a third). How big a moment was comes from the spectrum's own history
    (`loudness()`: calm 0.1 to 0.3, a groove 0.45 to 0.6, a drop 0.6 to 0.8 on three songs), since `u_energy` and
    `u_drop` have none. A drop's end now fades in place over two or three seconds while its rings travel off.
  - The thump: a kick strikes every wavelength (`thump()`, the bass's rise, feeds all six), so every kick sends a
    crisp ring; the dimple and the meniscus sit on the badge's edge where it is now, so the water is pushed out with it
    and heaps a crest against it; and the water's light plays on the badge's rim (meta `disc_light`, as Glasswing's
    badge light: a shimmer that runs round with the ripples, as bright as the band there, a flash on every thump;
    with the badge's own equalizer playing it is the meter's gain).
  - The clock's bead is a drop of amber oil, a lens: the floor magnified and upside down through it, the light it
    gathers in a thin crescent on the far side, the overhead lamp's catchlight and an arc of the ring lamp on the near
    side, a Fresnel rim, a meniscus, a ring of shadow on the floor, and its own capillary ripples on every kick (they
    bend the light round it). The drawn Kelvin wake is gone.
  - Checks: `qa` Deep Territory: flash 1.0, over, dark and fog 0, jump 3.7, drop/x 1.44; Break The Sky: flash 1.0,
    jump 3.7, drop/x 1.33. Acceptance ALL PASSED, API OK.
- Draft 4: Deep Territory, High, the equalizer playing, seed 0.37. The owner: "i liked the previous look of the
  progress tracker, just move it under the water so it has refraction", and "once that's fixed i think I can accept
  it".
- Round 5: the tracker is the earlier one again (a small warm light, a ring of shadow round it, two fine arms of light
  behind it at Kelvin's angle), now on the pool's floor: it is drawn where the eye's ray, bent by the surface, meets
  the floor (x + KF g, as the cover), so every wave over it moves, stretches and splits it. The amber bead, its own
  ripples and its lens are gone.
- Then, on draft 4's outro: "it got 'too still' even though there were quiet sounds still playing". There was no
  bass (the long waves' band), and the quiet pads and bells came out of the steep curve as a few pixels of motion.
  Now every wavelength answers the whole sound of its moment too (`loudness()`), anything audible keeps the water at a
  gentle floor of motion (the steeper curve above it, so grooves and drops are as they were), each soft note's attack
  sends a ring on top (`chime()`: the mids' and highs' rise, only where the music is quiet), the slow swell breathes
  with the sound, and the treble shimmers the reflections without needing energy. Measured as the mean change between
  frames 1/30 s apart outside the badge (`previews\cymatics_dev\motion.py`), draft 4 against now: outro 2.3, 2.3, 1.8
  against 4.0, 3.4, 2.4; intro 2.5 against 5.1; groove 6.9 against 8.8; drop 10.4 against 11.6 (draft 3's outro
  was 1.7 to 1.9).
- Draft 5: Deep Territory, High, the equalizer playing, seed 0.37. The owner: "calm parts need to be just a tad
  lighter, not that much, outtro is better" (they confirmed: calmer water, not a brighter picture).
- Round 6: the floor of motion for anything audible 0.45 to 0.30 (it is what moved the intro's pads), each soft note's
  ring 0.9 to 1.25 (it is what moves the outro's bells). Motion: intro 5.1 to 4.3, outro 4.0, 3.4, 2.4 to 3.7, 3.3,
  2.2, groove 8.8 to 8.4, drop 11.6 to 11.5.
- Draft 6: Deep Territory, High, the equalizer playing, seed 0.37. The owner: "looks good release it". Accepted and
  released in 0.1.0.61 as a Default look (role `optin`). The same day the owner: "Glasswing and Cymatics need to be
  groups with the non default styles not default styles": both are role `pick` now, under Pick only, and Fits each
  song never chooses them.
- Stills and scripts (git-ignored): `previews\cymatics_dev\` (`see.py`: stills with a badge, `EQ=1` plays its
  equalizer; `covers.py`; `standard.py`, `high.py`: the drafts; `cymatics_round1.glsl` to `cymatics_round6.glsl`: the earlier drafts' shaders; `motion.py`: how much a look moves).

## Dandelion, Opus 5.5's look (2026-12-15): rejected

A dandelion clock of light round the cover: every seed a band on a spring, seeds let go and fly, a drop's gust
blows half the head away. The owner, on the Standard draft of Deep Territory: "eh bad idea, rejected". Removed the
same day; the scene is in git history (d67bf75).

## Audio timing (2026-12-14, `docs/AUDIO_TIMING_PLAN.md`; released in 0.1.0.60)

- Review corrections (`docs/AUDIO_TIMING_REVIEW.md`; the plan's "Corrections after review"; one commit each). The
  benchmark scores the finder's own times once and each video's own frames, with an integer frame oracle, pins from
  their milliseconds and the approval round trip (`tools\drop_score.py`; `tools\drop_rules.py` switches each finder rule
  off in turn). Every event goes on its frame once from its own integer count (`analyze.frame_at`; `drop_part` keeps
  each start and end exactly in "exact"). Keeping the finder's drops saves the snapshot of their ticks with the list
  (`user.json [found_drops]`, `preview.kept_drops`, the editor's `Mark.kept`): They're right and Use what the finder
  found change nothing in the picture (37 of 37 songs, 60 and 30 fps); an edit makes that drop the owner's and works
  out the one before it again. Kick and badge decisions come from each hit's own 240 Hz tick and the 60 Hz bass: 0
  differences between 60 and 30 fps on 37 songs; at Standard, against before, 209 of 6315 kicks' camera weights
  changed (51 by 0.15 or more: the exact time near the 50 ms beat edge, and Beyond Gravity's and Skyward's stretches
  with no clear beat now counted as on it), and the badge's kicks at 56.80 and 72.65 s on Unseen (Halloween Edition)
  are still there. Scores: source and 60 fps 74 of 76 with the ring, 3 false; Draft 73 of 76 and 4 (Above the Clouds
  140.73 lands 103 ms late on its frame grid); soft 12 of 15 of 24. Soft drops on fresh songs: not validated (needs
  songs marked by ear first); no detector change made (the plan says why). `_CACHE_V` and `ANALYSIS_V` 19.

- One analysis for every output: `analyze.listen` runs at `RATE` (60) whatever the quality; `drop_part` finds the drops
  on it (seconds: an automatic drop at its tick to the millisecond, a pinned one at its own time); `project` puts both
  on a video's frames (`frame_of`: nearest frame, halfway forward; envelopes built on the projected frames; spectrum
  history in seconds; mood measured on 60 fps, `Features.at`). `preview.heard` caches one listening per file and trim,
  `preview.analysis` the drops per list (renders too: `pipeline.prepare` passes the job's own settings; a cache that
  cannot be written only costs the analysis again). Cold 3.8 s, a warm change of quality or list 0.15 s (Deep Territory).
  `_CACHE_V` 19, `ui/src/cache.rs` `ANALYSIS_V` follows it (a test checks).
- Exact placements: the 70 ms hit search in the pinned path is gone; the editor keeps its 120 ms snap (Alt, typing and
  nudges do not snap), saves to the millisecond (`64.05`, `"61.735 soft"`; old lists read and write back unchanged),
  and refuses a drop after `timeline` `last` (the last 2 s, where none is drawn; `api drops` refuses it too).
- Rings: `gl.hit_table` gives each main drop one ring born on its impact's frame, on the hit there or on a ring-only row
  (no camera kick, push or badge pulse; a drum within 50 ms lends its softness and keeps its own time and weight).
- Beat: `analyze.beat_map` (`Beats.on/offset`) is the one beat query of `_drops_from` and `hit_table`, each on its own
  drums. Steady songs keep their grid; Beyond Gravity and Skyward have sections whose hits sit 30-45 ms off the grid
  and get local beats there (their strong hits on the beat: 0.90 -> 0.95 and 0.41 -> 0.59). No drop moved.
- Finder (switches in analyze.py): a moved drop starts where its arrival begins (`ARRIVAL_ONSET`; Nova Horizon
  2:20.08), a bright return after 5 s is main (`NEW_GAP`; Velvet Eclipse 1:19.7), dark returns between drops are soft
  (`SOFT_RETURNS`; Skyward 1:22, Feather Light 1:42, Beyond Gravity 1:26; one false: The Infinite Inside 0:49.3), a
  bass-light chorus that repeats a drop is a drop (`CHORUS_REPEAT`; Weightless 0:41.2), the music back after a break of
  1 s or more inside a drop is soft (`RETURNS_INSIDE`; Unseen (Halloween Edition) 1:09.4, 2:10.3), a pre-drop as bright
  as a drop does not make the next one main (`PRE_DARK`; Weightless 1:24.0 soft), out of near silence straight to the
  plateau is an arrival (`PLATEAU_ARRIVAL`; Before We Fall 1:06.5), a sustained lift inside a drop is soft (`LIFTS`;
  Unseen (Halloween Edition) 1:01.7, 2:01.7, 2:24.9; also four lifts not in the lists, no rings). All but the first
  three rest on one song each and have their own commits. Every automatic drop has a confidence (`doubt`: strong, or
  check with a reason); `api timeline` `found` carries it, the editor shows an amber mark and the reason on the
  finder's own marks only. Check drops are wrong 11 of 32 times, strong ones 3 of 52 (tuning songs).
- Score (`tools\drop_score.py --songs <Static Trapeze> --songs <Sky Unfurled> --settings <installed user.json>
  --labels <frozen.json>`; 37 of 38 songs, A World Awakening missing): 60 and 30 fps alike, 74 of 76 main drops with
  the ring (was 70 at 60 fps, 45 at 30), 3 false rings (7; 31 at 30), soft 12 of 15 of 24 predicted (2 of 15 of 10);
  pinned: 0 drops off their frame (2 at 60, 22 at 30), 0 rings off their impact (14). No correct detection lost at
  either rate; every new ring is on a main mark; the plan's 27 regression checks all pass. The held-out quarter was
  looked at while the rules were made, so it is not a clean test.
- Still wrong: main drops missed at Aetheric Horizon 0:26.9 (a dark start out of near silence) and Beyond Gravity
  1:53.0 (the finder takes the restart at 1:54.2); false rings at Beyond Gravity 1:54.2, Feather Light 2:09.0 and
  Skyward 1:36.1; soft drops missed at Unanswered 1:53.0, Unstoppable 1:23.3 and Where the Sky Breaks 2:13.8; soft
  drops not in the lists at Aetheric Horizon 1:49.7, Break The Sky 1:46.2, Cosmic 1:33.4, Gold to Silver 1:04.8 and
  2:18.4, High Altitude 1:19.7 and 2:24.7, Shadow & Light 2:22.8, Skyward 0:54.5, The Infinite Inside 0:49.3 and
  Weightless 0:54.9 and 1:08.6. Details: `docs/AUDIO_TIMING_PLAN.md`, "Results".- Checks: selftest, acceptance (new: 5c timing, 5d beat, 5e returns, 5f lifts), api_test, cargo test (94), `qa` of every look the app offers
  (17) on Break The Sky, Sea of Glass, Unseen (Halloween Edition) with the owner's list (all inside the limits: worst
  2.0 flashes a second, Cubes; Default v4 and Nebula at most 1.0); the 64.050 s test on Deep Territory in a
  scratch profile (saved, reopened, frame 3843, ring on it); the badge's kicks at 56.80 and 72.65 s on Unseen (Halloween
  Edition) are there at 60 and 30 fps. Screenshot: `previews\drops_confidence.png`.


## Glasswing (`default_v4`; "Default v4" until it was finished) (2026-12-14; GPT 6.3 Astra's look, finished here; released in 0.1.0.60)

The owner asked Codex (GPT 6.3 Astra, Max) for "a 'default v4' music visualizer style option in waveform that shows
off all your capabilities", with a standard-quality draft of Deep Territory to look at each round. Its second session
was cut off in round 3 and the owner asked for it to be finished here ("can you finish the glasswing tweaks?"; the
sessions: in Codex's own history, 2026-12-14).

- The badge's equalizer (mode 2) is a choice per song now (2026-12-14, the owner: "it should be off by default for all
  4 anyways since others will be using this app", and "that special option should be under colors not settings"): the
  song's own colours' "equalizer" (`cover.tuning`), the Colors sheet's "Play its equalizer" beside the badge choice
  (shown for Settings' logo when the engine's info says it has the printed bars, `badge_has_equalizer`, and for a
  picture chosen for the song; never for its cover or WaveForm's badge). `meter` lives in
  `lib/common.glsl`; Emblem, Default v2 and v3 play it too (`disc_meter`); off, Glasswing lights every badge its own way
  (mode 1).
- A badge a song picks in its Colors sheet (WaveForm's or a picture; its tuning's "badge") is in every look since
  2026-12-15 (the owner: "Songs that pick it"): in a world's disc, or where a `"cover": "world"` scene paints the cover
  (`u_art`, `cover.dress`). A song left "As in Settings" keeps its cover in the worlds; the badge's equalizer never
  plays there. The app's still key has `cover.py`'s time, so stills made before a change to it are made again.
- The sheet is "Appearance" since 2026-12-15 (button `Appearance…`; user.json keeps `colors`): it gained "The cover
  behind" (the owner: "most art is square and tops and bottoms get cut off a lot ... stretch to fit like current, and
  crop to fit (black bars on sides), and options in between, with vignetting"). The song's tuning has `fit` (0..1:
  Fill, as the looks were made, to Whole) and `vignette` (0..2 times the look's own; `cover.framing`). Fit is baked
  into the channel looks' backdrop (`cover.backdrop`, edges inside the frame fading over `FEATHER` of its height), so
  the seven looks round a badge need no shader change; `cover_stage` (only the test worlds use it) reads it as
  `u_cover_fit`. The vignette is `pow(vignette, k)` in `post/composite.glsl` (`u_vignette_k`). Scene meta gets
  `"backdrop"` worked out (`gl.scene_meta`), and the sheet says when the look shown has no cover behind it.
- Brightness of the cover behind (2026-12-16, the owner: "can cover art brightness settings be added to 'appearance'
  for styles that support it?"): `brightness` in the song's tuning (0..2, 1 as made; `cover.framing` gives
  `(fit, vignette, brightness)`), slider "Brightness" between Size and Vignette. The engine sets `u_cover_light` only
  for a `"backdrop"` look (1 for every other, so a world's own ghost of the cover never changes); `common.glsl`
  `art_soft` multiplies the cover by it and `art_cap` moves its cap with it (two calls, so at 1 the cap stays the
  caller's constant), so the capped cover scales whole, highlights too. All seven channel looks sample their backdrop
  through `art_soft` and cap it with `art_cap`, so no scene changed. Measured (640x360, synthetic cover): at 1 all
  seven identical to the bit with before; the light round the badge at 0.5 / 1.5 times 1: Emblem 0.80 / 1.23, Default
  v2 0.72 / 1.32, v3 0.61 / 1.46, Glasswing 0.74 / 1.29, Cymatics 0.72 / 1.24, Voltage 0.82 / 1.20 (the arcs are most
  of its light), Magnetar 0.90 / 1.09 (its own log curve on the cover). Acceptance "5i cover fit" checks it.

- `shaders/scenes/default_v4.glsl`, role `pick` (Look, Pick; a Default version until 2026-12-15): fins of curved
  glass round the badge (the live spectrum, bass at the top), two wings of light that carry the last two seconds of
  sound outward and unfold on a drop, and a bead of light round the badge as the song's clock. Round 1 (08d721d), the
  owner: "looks good."
- Round 2, the owner: the badge and its bars "uncanny like a screenshot, but moving"; the wing trails' "physics don't
  flow correctly"; the tracker's lens flare "a little much"; "let's make it look more alive". Codex: the badge is lit
  by the music (meta `"disc_light"`: the scene writes a light map in the pixels behind the disc and `composite.glsl`
  applies it to the badge alone; `docs/SCENES.md` 1b), the fins bend in groups, the wings read the spectrum's history
  through a cubic (a corner at 1:09 went), the flare is a small ember that sheds sparks. Draft:
  `Deep Territory (Default v4 - Glasswing II).mp4` (review folder).
- Round 3, the owner: "I really like the equalizer inside the badge! excellent idea, just needs more tweaks and polish,
  the vertical height of the bars shouldn't be limited by the 'template' height ... thin needles of light on the
  'empty' parts of the bars, get the exact fill right and we are golden". Glasswing II lit the bars printed on the
  StaticTrapeze badge: a bar could not be taller than its print, and the light's bands ran across the printed bars'
  edges (the needles). Now `meter()` hides the print under a dark plate and draws the equalizer itself: 23 columns
  then, 27 since round 4 (bass in the middle), and their reflection; each column reads one band and has one level
  across its whole width; the same scale in every column, up to 18 rows, the outer ones eased down so that no bar
  runs into the badge's own ring;
  an unlit LED is faint dark glass; a lit bar spills a little glow that ends inside the gap beside it; in a small
  picture (the app's 640x360) the rows merge into whole bars. Wings, fins and tracker are as in Glasswing II.
- Measured (`tests\acceptance.py` 5b at 1080p; `previews\glasswing_meter\exact.py <w> <h> <samples>` at any size): on a
  dark badge, where all the light is the meter's, with staircases, every other column and random spectra, every
  column is lit from the bottom up with at most one LED coming on at its top, and nothing is lit outside the lit LEDs
  but their glow (24 of 255 one pixel away, 0 at five; 1080p, 1440p x2 and x4, 4K). The test fails when a column's
  level is made to vary across its width, which is what the needles were.
- Checks: acceptance ALL PASSED, API OK, `qa` on Break The Sky and Deep Territory (0.5 flashes a second), 234 frames at
  13 seeds fully visible, the StaticTrapeze badge in six covers' colours and its own, WaveForm's badge and a cover in
  the disc (both as before), the lyrics layout.
- Draft, round 3: `Deep Territory (Default v4 - Glasswing III).mp4` (review folder) (Standard, 1440p60, the StaticTrapeze
  badge, seed 0.37 as in the first two). The owner: "ok good job."
- Round 4, the owner: "now can we have the slow wing flow in calm parts like v1 does?" and "also add a few more bars
  inside the badge, you are missing some".
  - The wings. The first version ran them on the musical clock (slow while the music is calm); round 2 put them on
    real time, so that shape, light and sound travel together, and with that they moved at a drop's pace all the time
    (in the intro their folds turned over in 2 s; in the first version in 12 s). Now the look has a clock of its own
    (meta `"clock": [0.094, 0.201, 1.0]`, `gl.clock`, `u_clock`): outside a drop it runs at the first version's pace
    (0.17 of real time in a calm passage, up to 0.42 in a loud one), inside a drop at 1, easing over as the drop comes
    (half a second) and goes (about 4 s). Every part of a wing is still a function of the moment it set out, now on
    that clock, and reads the sound of that moment through the clock's own history (`u_clock_ago`, `clock_age` in
    common.glsl), so nothing slides or stretches when the pace changes; sound older than the spectrum's 4.27 s
    settles to those seconds' level. In a drop the wings are as in Glasswing II and III (the same formulas at pace 1).
  - The bars. 27 columns where there were 23 (the print has about 27): two more on each side, short ones, as the
    ring leaves them 9 and 5 rows (`M_COLS`; the rooms are 18 x 9, 16, 14, 12, 9, 5). The easing of the outer columns
    is now `room * (1 - (1 - level)^(rows / room))`: the old one overshot a column with under half the rows (it lit
    6 rows of 5 at middle levels; `exact.py` found it). And the rails' glow is in front of the LEDs, not behind: in
    the reflection's first row a lit LED was darker than an unlit one standing in that glow.
  - Checks: acceptance (5b with 27 columns and every row, new 5g: the clock, its history, and that the wings and
    nothing else move with it), API, `exact.py` at 1080p, 1440p and 4K, four frames 0.15 s apart in calm passages and
    drops against the first and third drafts (`previews\glasswing_wings\motion.py`).
  - Draft: `Deep Territory (Default v4 - Glasswing IV).mp4` (review folder) (Standard, as the others; 0.5 flashes a second;
    `check_output.py` passed; in its intro the wings hold their shape over half a second as the first draft's do,
    where the third draft's turn over: `previews\glasswing_wings\motion_12s_v1_III_IV.jpg`). **Waiting for their
    verdict on it.**
- Left as Codex made them: the reflection answers the bars 70 ms later (in Glasswing II too; the owner did not mention
  it), and the two halves are mirror images.
- Not handled: the plate, the rails and the pitch are the StaticTrapeze badge's own (the shader's `M_` constants;
  `cover._stacked_bars` decides whether a badge gets the meter). Another logo with an equalizer above and below its
  name would get this badge's layout over its own print.
- Stills and checks: `previews\glasswing_meter\` (git-ignored): `gw.py` (the badge at times, with made-up spectra, in
  consecutive frames), `palettes.py`, `exact.py`, `standard.py` (renders the draft), `check_output.py` (checks it
  against the FLAC); `previews\glasswing_wings\`: `motion.py` (frames 0.15 s apart for the eye), `clockcheck.py`,
  `flowrate.py`, `v1.glsl` (the first version). Songs: the owner's song folder.


## Fountain, Opus 5.5's signature look (2026-12-12, not committed)

The owner asked Opus 5.5 (Max) for "a music visualizer style option ... that shows off all your visual 2d/3d/audio
capabilities", "something we could have never imagined", and "good enough to be the default"; a standard-quality
draft of Deep Territory to look at. (Other models' answers to the same brief: `emberorrery`, `singularity`.)

- `shaders/scenes/fountain.glsl`, role `pick`, `"cover": "world"`: a fountain show on a lake at night, the cover
  projected onto a fan-shaped water screen in the middle. The main row of jets either side is the equalizer (bass
  beside the screen); every jet is traced back 3.6 s through the spectrum history as ballistic water (gravity 36 m/s/s),
  so surges race up it and its top falls no faster than gravity. Calm: only the bass jets play; build: jets sink, the
  curtain in front of the screen rises; drop: shooters (connected columns with a head that bursts into a plume),
  searchlights, lamp colours turn. Kicks: lamps and a slight lift of the picture. Clock: a sky lantern. The lake
  reflection is traced, softened by the ripples (`g_bly`), and the picture's reflection is blurred past reading.
- Lamp colours: `lampc` turns the cover's one-hue palette into a family (warm covers toward rose only). `u_seed`
  picks 16, 20 or 24 jets a side and the row's skyline (falling, arch, swell).
- Checks: `qa` on Break The Sky, Deep Territory and Sea of Glass: flash 1.0, over% 0, dark% 0, fog% <= 0.1, jump
  <= 12.7, drop/x 1.8-2.2. 22 ms a frame at 1440p with 4 samples. `check_scenes()` [] and `tests\acceptance.py`
  ALL PASSED. Glows are drawn only from the five nearest jets and never wider than a gap, so no glow has a hard edge.
- Songs for stills: the songs folder is empty here; pass the file, e.g. `--song "<song folder>\Deep
  Territory.flac"`.


## Eight circle looks from the owner's mockups (2026-12-10, released 2026-12-11)

- `opal, galaxy_bloom, screenprint, ferro, crystal, waveflower, holosphere, neon_vinyl` (`shaders/scenes/`), role
  `pick`: built from eight mockups the owner sent, reworked by the art director, then a final review against the bar the
  owner set ("polished at least on the level of default v1 v2"). It fixed opal's black wedges at seeds above 0.72 (a
  NaN, see `docs/SCENES.md`), kept screenprint's outer rings printed in quiet passages (it shrank to a small record),
  made crystal's gem read as a stone (white, near black and fire, not a tinted mosaic) and ferro's metal dark chrome,
  and replaced every `pow(x, 2.0)` with a square. All pass `qa` on Break The Sky and Sea of Glass, a sweep of 11 seeds
  for black pixels, and run in 8 to 18 ms a frame at 2560x1440. Side-by-sides with the mockups: `previews\new circles\`.
- 2026-12-11 (0.1.0.37): back to testing, role `test` (not in the app; `stviz.preview` still draws them). The owner:
  "also remove the (new) visualizations, they should still be in testing as they still look pretty bad". Ids and
  files kept: a video's sidecar may name one. Role `pick` again only when the owner says they are ready.
- 0.1.0.33: the owner, on my offer of the Defaults' soft cover backdrop: "yes do that, every visual needs the cover art
  in some way", "and if the scene needs anything else". All eight have `cover_stage` (common.glsl; screenprint a halftone
  of the cover instead). Five world scenes show the cover only in their disc (clouds, eclipse, mandala, ocean, saturn):
  asked the owner before changing them (eclipse and clouds are favourites).

## A song's own colours, the queue, Cubes (2026-12-11)

- 0.1.0.36: a song can wait in the queue more than once (the owner: "I should be able to queue multiple styles of the
  same song ... we need to have both options"): Update in queue / Add another. A second entry goes with redo "new".
- 0.1.0.37: the eight mockup looks went back to testing (role `test`).
- 0.1.0.38: Colours per song (the owner chose "Both": source and sliders, and each colour by hand; and "You build it
  directly", not the art director). user.json `colors`, `stviz.api colors`, `cover.tuning/tune/look_colors`, used by
  renders (sidecar `own_colors`) and stills; `docs/UI_PLAN.md` section 5 has the sheet. Hue and vividness keep each
  colour's Oklab lightness, so the flash and fog the looks were tested with hold; colours picked by hand may not (the
  sheet says so in amber, and every render measures its flashes).
- 0.1.0.38: Cubes, "specifically the normal kick beat jolts, soft and main drops are totally fine": the camera's step
  forward on each kick (`u_kick_acc` in its z) is gone, and a scene's `post.punch` (new, default 1) scales the house
  zoom on kicks; Cubes has 0. The drop's zoom (`punch_impact`) is unchanged. Its speed on a kick was up to 2.7x its
  median, now 1.3x (the flow's own). `qa` on Break The Sky passes (flash 2, jump 11.9, drop/x 1.49).

- 0.1.0.59: a soft drop the owner added to Unseen (Halloween Edition) at 2:24.9 was "extra flashy": its first frame went
  32 to 66 and back (their render, measured), the ease only starting a frame later. A drop's start is kept in seconds to
  3 decimals; 144.867 is frame 8692 (144.8667 s), so `soft_drop_start` (seconds then) did not count it on its own first
  frame, and that frame had the full flash. Now in frames (`round(a * fps) <= i`); acceptance `test_selection` checks a
  start rounded each way. The drop re-measured: 41 to 56 over 10 frames, no spike.
- 0.1.0.58: Nebula's soft drops come in gradually (the owner: its soft drop's flash "should be more soft/gradual"; on my
  offer of every look's soft drops, "only for nebula"). Measured on Skyward's soft drop (82.33 s): luma 19 to 64 in one
  frame, the engine's flash (`u_flash`, impact^6: exposure x2.5) about 25 of it, the drop light (`u_drop` in 0.06 s,
  Nebula's `u_impact` terms) the rest. Meta `soft_rise` (seconds; `gl.soft_drop_start`, `Engine.frame`): on a soft drop,
  impact and drop ease from their values on the frame before it to their own over that long (big follows), and the
  build lets go over it, so the world's light, the flash, bloom, fringe and drop zoom all swell in. Eased from 0 first:
  a soft drop 1 s after a drop section dipped 10 % (its light still fading) before the swell. Nebula 0.35 first (luma
  rose 19 to 40 over 20 frames, no white peak): the owner, after a draft, "too soft", "and a tiny bit more brightness".
  Then 0.1 (31 to a peak of 52 over 8 frames on Unseen (Halloween Edition) 69.43; it was 63 in one frame): "too
  quick". Released at 0.175, the owner's pick after the draft: 30 to a peak of 47 over 13 frames, then a main drop's
  fade (timed from the drop's start, so a longer rise gives a lower, shorter peak). Main drops untouched. Also: a song whose only video is another one of it ("Unseen (Halloween Edition)
  (Nebula).mp4") counts as made (`config.made`, used by `api._world` and the runner); only a look's name counts in the
  brackets, so a song like "Unseen (Halloween Edition)" is not Unseen made again (acceptance `test_selection`). Drafts
  for the owner before release, whole songs in the review folder: Unseen (Halloween Edition) in Nebula, standard, rendered in
  a scratch engine folder with the app's user.json (their drops: main 48.02 and 108.0, soft 61.73, 69.43, 121.73,
  130.30; the song moved to the owner's other song folder).
- 0.1.0.57: Ends now in the timing editor (the owner, on Unseen: "i have no option to make some lyric sections longer,
  so they still disappear too fast"). The video clears a line 1.5 s after its end when the next is over 4 s away
  (`lyrics.parse_lrc`), and the end came only from the listening (Unseen's "not tonight": end 28.5, gone at 30.04, next
  line 33.07) or from a guess of 0.42 s a word. `E` / Ends now sets the selected line's end at the playhead - 0.06 s
  (`set_end`: at least 0.3 s after its start, not past the next line shown; its mark goes). `hand_lrc` keeps an end
  only with a time for every word, so a line without them gets them spread over it by length (`spread_words`, as
  `lyrics._estimate`). It's right moved to the row over the lines, beside Next, to make room (the bottom row fits at
  the window's minimum, 796 px of editor). Checks: cargo test (`ends_now_keeps_a_line_until_it_has_been_sung`),
  hand_lrc -> parse_lrc on that line (on screen to 33.07, end read back), a screenshot of the editor.
- 0.1.0.56: a ring choice per look (the owner: "an option for different circles for ones that use them, like to be able
  to choose circle_spikes for clouds"). The Look column's pictures drew a world's first ring (`preview._ring`, auto)
  while a render picked one by the song's energy (`looks.pick_circle`): Unstoppable showed clouds with spikes and was
  made with bars. `look.rings` ({visual id: style}; user.json, `config.toml` `rings = {}`) is that look's ring when its
  scene lists it, in renders (`pick_circle`, Pick and Fits each song) and pictures (`api._still_item`); a look not in
  it is Auto, as before. The app's Ring row (`views/looks.rs ring_row`: Pick, a look with more than one ring); the
  picture key carries that look's ring. A render takes its job's `look.rings` whole (`config.merge` is deep, so a
  queued song's snapshot would not clear a ring chosen since). Each world's own list is still enforced (ocean: spikes).
- 0.1.0.56, Aurora (cbc839c): a curtain place lit only the two pillars from floor(c), leaving out the left one while its
  light there was up to about half its brightest: a hard vertical edge on the right of every pillar's glow. Now the three
  nearest. Stills before/after, qa on The Infinite Inside and Gold to Silver (flash 1.0, over/dark/fog 0, luma +1), about
  5 % more time a frame.
- 0.1.0.56, Nebula (3065fff): its drop shockwave ran on u_impact, which soft drops have too (their flash); now on
  u_hits[0], the hit a main drop starts on, same timing: a main drop's frames are unchanged to the byte (Skyward 41.4 s),
  the soft drop (82.33 s) has no ring. qa Skyward: flash 1.0, over/dark 0.
- 0.1.0.55: lyrics while a render runs (the owner: "when a render is running I can't work on other videos like checking
  lyric timings", and a warning mark that stayed on a song whose timing they had checked). Time them now/again and Forget
  my timing are no longer off during a render: both writers keep a timing that changed while they listened
  (`timing.write_if_unchanged`, the render's `prepare` too). The mark with no line to check was `lyrics_unmarked`, a
  timing by listening from before rules 3 (11 songs of the installed copy): checking it changed nothing, so nothing was
  saved, and a render timed it again (`timing.stale`). The editor's They're right (`Editor::keep_as_checked`) saves the
  lines as they are as a timing by hand. Checked in a scratch engine folder: saved as hand, `info` unmarks it, `stale`
  false; a screenshot of the editor; cargo test (`theyre_right_keeps_a_timing_by_listening_that_marks_no_doubts`).
- 0.1.0.54: responsiveness, second round (same request). Same bytes again, checked against 0.1.0.53 side by side
  (every engine command, 26 stills, the analysis on 7 songs x 4-5 drop lists, `enlarge` at 4 sizes x 3 covers). The
  picture lane's `stills` process now stays from song to song (the engine and its compiled scenes kept; another song
  resets only the song's state in `_still_setup`) and a spare one waits ready (`engine.rs`: `spare`, the first started
  with the engine; a busy process is killed on a song change and the spare takes over; `processes` lets Stop end idle
  ones too). Idle, a `stills` process warms itself (`_still_warm`: the engine, then each scene compiled, a request
  first). It reads stdin with `os.read` only when `PeekNamedPipe` says a line has come (`_Lines`): a thread blocked in a
  read of stdin hung the process, as Windows holds every DLL load (numpy's, the GPU driver's) until such a read
  returns. A batch makes the other kind of cover picture than its first picture's on a thread meanwhile
  (`_make_ahead`; a world's enlarged cover, a Default look's backdrop and badge). Per picture: the beat grid is kept per
  hits (`analyze._GRIDS`; hit_table was rebuilt whenever two looks' softness differed, 0.1-0.5 s each) and its scan runs
  on threads; the palette is kept per song (`preview._pal_hex`). Analysis 5.6 -> 2.4 s: `listen` runs the picture's
  hits, the short-window STFT and the oscilloscope low-pass on threads beside the long window; `_stft` chunks on
  threads (strided frames, no index array); `_fine_curves` perc beside the low curves; `_band` builds the long FFT's
  filters only where they are not 0; `_env` follows a 1-D curve in Python floats rounded as numpy stores them
  (`_env_line`). `enlarge`: its blur beside the rank filters, the rest in row bands. Measured (app start to pictures,
  screenshot mode, own LOCALAPPDATA, against 0.1.0.53): Default first 3.4 -> 2.5 s, all 3.8 -> 2.9 s; Pick 6.3 ->
  4.3-5.0 s; a song switch in a warm process 1.9 -> 1.3-1.5 s for 3-4 looks; timeline of a new song 5.4 -> 3.7 s. The
  window's own frame costs 0.5-1.3 ms (measured headless, release). Checks: selftest, `drop_score` 71 of 76, acceptance,
  api_test (the lane's protocol), cargo test, the ignored engine tests (the lane test now covers an idle song switch, a
  busy one through the spare, Stop with idle processes).
- 0.1.0.53: responsiveness (the owner: "work on responsiveness and optimization on this project, anything that isn't a
  full render", "we do not want to introduce any bugs"). Every change gives the same bytes as before, checked against
  HEAD's code side by side (scratch engine folders): `cover.backdrop`/`recolor`/`enlarge` on all 40 covers, the analysis
  on 7 songs x 4-5 drop lists, every engine command's answers and 26 stills. `cover`: the 8-bit decode from a table,
  `_in_gamut` works again only on the colours still off screen, the min/max filters in numpy, backdrop and recolor in
  bands of rows on threads (`_by_rows`), `dress(memo=)` kept per song by `preview.dress` (LRU 16; uploads skipped when
  the engine holds that picture). `analyze_pcm` = `listen` (Heard: all but the drops) + `with_drops`/`drop_part`, and
  `_fine_curves` makes its long FFT once. `preview.features` keeps `heard-<key>.pkl` (the song, once) and
  `drops-<key>.pkl` (each drop list, small); the old whole files are still read; files read are touched, and analyses
  unused for 60 days (and stale .tmp) go (`_prune`): the old layout added 50 MB per drop list, never deleted (1.7 GB in
  the installed copy). A fresh analysis returns the float16 PCM a cached one has: a song's stills no longer depend on
  whether its analysis was just made. `_CACHE_V` stays: nothing computes differently. `api`: `_world` imports nothing
  heavy (audio, drops 0.6 -> 0.2 s), covers and the first `info`'s ffprobes on 6 threads, colors reads the cached cover,
  and `stills`: the app's picture lane keeps one process per song (`engine.rs` StillServer; it ends on another song,
  stop_stills, 90 s with nothing asked, or a failure; config, the song file, its analysis key and the shaders are
  checked each batch). Measured here (the app in screenshot mode, own LOCALAPPDATA): a song's Pick gallery 60 -> 8 s
  (77 -> 21 s with its first analysis), Default 45 -> 4.5 s, a second batch of a song 0.3 s, a batch after a drop
  change 43 -> 3 s, info cold 4.6 -> 2.0 s, covers cold 9.7 -> 2.8 s. Checks: selftest, `drop_score` 71 of 76 (as
  before), acceptance, api_test (now with the lane), cargo test, `the_picture_lane_keeps_its_process_for_the_song`.
- 0.1.0.52: encoding on the graphics card ("let's add this as an option in settings GPU transcoding. I just want to
  make sure that the four quality presets have the same or better quality than the CPU encoding", "make sure it supports
  Nvidia and Intel gpus"). Settings, Encoding: `video.encoder` cpu|gpu. `stviz/encode.py`: GPU_ENCODERS (h264_nvenc,
  h264_amf, h264_qsv, each with a best and a plainer mode), `gpu_encoder()` tries them in that order and takes the first
  whose 1 s test encode decodes right (PSNR > 30: AMD's HEVC/AV1 "high_quality" usage wrote green/empty files on the
  2026-12 driver, silently), `video_args()` (also `tools/encoder_check.py`'s). Every frame one QP (NVENC/QSV I/B
  factors set to 1). config.toml per preset: `gpu_qp` draft 14, standard/high/4k 18; `gpu_size` 3.7/3.2/3.2/3.1 (size
  estimate). Measured (`tools/encoder_check.py`'s method, lossless 8 s references of The Infinite Inside round its
  drop at each preset, Emblem/Nebula/Ocean): the coarsest QP as good as x264 CRF 16 on VMAF mean, VMAF worst 1 %,
  dark-area PSNR and dark-area grain kept (within 0.01). VMAF alone passed QP 20 everywhere; the grain is what binds
  (draft Emblem ties x264 at QP 14). Pipeline: `render_song` wraps `_render`; a GPU encoder that stops or exits badly,
  or a file whose 12 sampled frames' 16x9 luminance differs from the rendered frames' (`_decodes_as_rendered`, > 12
  cd/m2; good files 0.1, a broken one 23+), raises BrokenVideo and the song is made again on the CPU
  (`stats.encoder_note`, the done event, the finished row in amber). The sidecar records `encoder`. AMF will not start
  below ~384 px wide (acceptance 6b renders 640x360); AMD's driver crashed once (0xC0000409) in the measurements, not
  again on the same clip. NVIDIA and Intel are unmeasured (no such card here): same QPs; `python
  tools\encoder_check.py <song>` measures any card. Real renders (the 52 s synthetic
  song, CPU -> GPU): High Default v2 49 -> 43 s, Nebula 139 -> 135 s; 4K Default v2 140 -> 87 s, Nebula 227 -> 162 s;
  sizes 2.8-3.3x. At 1440p the render, not x264, is what takes the time.
- 0.1.0.51: per-song reactions ("'How the picture reacts' settings should also be allowed per song under 'colors'
  button fix spelling lol"). A song's `colors` entry may hold `react` {camera, kick_light, flash} 0..2 (`cover.tuning`;
  not a recolouring: `recolored` ignores it); `cover.reacting(cfg[react], own)` is `Engine.react` in `pipeline` and in
  `preview.dress` (stills, from `a.tuning`). The Colors sheet's left column has the three sliders under the badge choice
  (`colors::REACTIONS` names them for both sheets; `views::percent_slider` draws both, named for accessibility on the
  rail, and reports double-clicks itself: egui's slider senses drags only, so Settings' "double-click for 100 %" never
  worked on the rail until the screen test clicked it). Visible "colour" is "color" everywhere (app, engine messages,
  README, CHANGELOG); code comments keep their spelling. Checked: `mod screen` clicks each slider at a value, Use
  Settings', double-clicks, and the sheet fits 1180x760; UI Automation in the built app set a song's camera to 1.5 and the
  engine saved it to that song only.
- 0.1.0.50: Ocean, "make sure the ocean boat is at least 1px into the water across the whole song": the hull's SDF
  goes on `sunk = 0.0015 + 2.5 px` under its waterline (it rides +-0.0015 on the swell; the edge is 2 px soft), so
  its solid dark reaches 1.5 px under the horizon at the top of its ride (rays meet the water from <= 0.25 px under
  it, at 4K), at any resolution. Measured: no row of sky under the hull in 103 frames across a song at 1440p
  (every quarter of the ride, kick-zoom frames too) nor at the ride's tops at 720p and 4K; the old hull had one at
  every top.
- 0.1.0.49: "i can only mouse select ones to the right of selected" (the Quality row). `views::segmented` made its
  segments' Ids from `ui.scope_id()`, which sibling Uis share in egui 0.38: the Render and Look columns (both
  `App::column`) gave Quality's Draft/Standard/High the Ids of Look's Fits/Default/Pick, drawn later, which took their
  clicks and accessibility names; 4K (a fourth) had no twin. Now the Ids come from the row's own automatic Id; the
  Settings rows too. `main.rs` `mod screen`: the main screen drawn whole without a window (`App::main_columns`,
  file dialogs through `views::dialog(Option<&Frame>)`), egui's own Id-clash warnings ("🔥") must be none in every
  state (Look modes, each sheet, the update banner and What's new), and every Quality and Look-mode segment is found by
  its accessible name and clicked with pointer events. Add new screens' states there.
- 0.1.0.48: Ocean, "the main drop shockwave ... doesn't look like its coming from the badge on the horizon" and "the
  little boat draws behind the circle_spikes": the front's centre FD 26 -> 160 units (starts at the horizon; its far
  side is in the mist), and the boat's pixels return alpha 0 (the world's alpha hides the ring and disc there).
- 0.1.0.47: What's new in the app ("should show a diff between current version and the version to be installed
  inside the app, not pull up github"): the update check reads CHANGELOG.md at the new tag from raw.githubusercontent
  (`update::changelog_url`, `notes_between`: versions > current, <= latest) and `whats_new_window` shows them (egui
  Modal). Unread notes never block the update. Dev aid: WAVEFORM_FAKE_UPDATE + WAVEFORM_FAKE_SINCE + WAVEFORM_SHEET=whatsnew.
  And "we also need a 4k output option": `[quality.4k]` 3840x2160 60 fps, samples 2; label "4K". Tested on a 30 s song:
  H.264 High 5.2, 3840x2160 60 fps; 2.2x High's time in default_v2, 1.8x in nebula (RENDER_X 3.8); 4-7 MB a second.
- 0.1.0.46: Ocean, "move horizon down another 9px", then "9more px": HZ -0.156 (27 px under the original -0.12).
- 0.1.0.45: Ocean, "move the water horizon down a few pixels? move up the circle a few pixels?": HZ -0.12 ->
  -0.132, disc y 0.20 -> 0.212 (0.012 p each, 9 px at 1440p; the moon's direction and reflection follow both).
- 0.1.0.44: "need the taskbar icon to show progress too": `win::Taskbar` (ITaskbarList3 through windows-sys COM,
  vtable by hand; raw-window-handle 0.6 for the HWND, eframe's own), from `App::logic` so it moves while minimized.
  Batch progress ((songs before + this song's share) / songs), red (TBPF_ERROR) after an error or a failed song until
  the window has focus. Dev aid WAVEFORM_FAKE_PROGRESS=0.4|error. Checked on the real taskbar (green 40 %, red).
- 0.1.0.43: the owner: "some kind of warning or alert icon on the drops and lyrics edit buttons to alert for any
  low confidence drops and lyric timings". The finder has no confidence measure (rules and thresholds; its misses do not
  show in the song's other drops), so the Drops mark means "not checked by ear" (`song.drops` none). Lyrics: `info`
  rows carry `lyrics_checks` (doubted lines not left out) and `lyrics_unmarked` (auto, rules < 3). `views::alert_mark`.
  The drop finder scores 71 of 76 on the FLAC files (75 of 78 on the old files; code unchanged): looked into on the
  owner's word, no action. `tools/drop_score.py` still reads config.toml's old songs folder.
- 0.1.0.42: the badge thump (the owner: "you can't see all the beats/kicks, but if there is a pause before a kick, then you
  REALLY see it"; "beat kicks are arguably more important for the zoom kick force feeling. the songs loudest kicks
  should be the biggest for sure, but a sliding scale"). `gl.hit_table` zoom: strength = 0.45 jump + 0.55 loudness of the
  kick's low end (bass peak against the song's loudest kicks); on the beat (`analyze._beat_grid`, within 0.05 s) 0.4 +
  0.6 strength, off it 0.85 strength. amp (the light) keeps the jump alone (owner: "less intense normal kick brightness").
  Measured: a beat kick in a drop swells the badge 2.3-3.0 % (was 1.0-2.3), the loudest 5-7 % as before. Not done:
  catching kicks under a held bass (on-beat hits with a 3-6 dB low rise are as common off the beat: not kicks reliably).
  Then "a tad more noticeability for kicks during loud portions, like have it contract a tiny bit beforehand", "for
  grooves and drops": `gl.dip_at` (hit_table's 8th column `wind`: on the beat, the camera's kick before it at least
  RUN_GAP back), DIP 0.15 of the kick's swell over the 0.07 s before it, gated to energy 0.45-0.65 or a drop; only
  `disc_radius` takes it (not the punch-in nor Nebula's push). The swing grows 9-11 % in drops, 6-9 % in grooves.
  Then "the issue resides in kick detection ... we are missing some kicks" (The Infinite Inside from 1:08): under a
  drop's held bass a kick lifts the 30-150 Hz band 0-5 dB (needs 6). `analyze._hits` now also records each hit's
  90-250 Hz attack (rise over the quietest of the 25 ms before) and decay (fall 0.12-0.22 s after); `gl.hit_table`
  counts a hit on the beat with attack >= 15 dB and decay >= 12 as a kick (kick value 0.4 at 15 dB .. 0.9 at 30).
  _CACHE_V 13. New kicks: 17-28 a song, nearly all in drops, never on the snare's beat. Off-beat punches (1:08.7,
  1:09.9 in The Infinite Inside) look the same and are left out: often bass stabs; the owner can say if they are kicks.
  The vocal/synth entrance at 1:11.3 rates as a heavy kick (27 dB out of a gap); the owner: "which is fine".
- 0.1.0.41: the owner, on 0.1.0.40: "a little better but still needs be mostly biased towards the kicks and beats like
  the badge, so it feels weighty". `gl.kick_push` (`u_kick_push`) replaces `busy_kicks`: the badge's camera impulse
  (hits_at zoom) times 0.25 + 0.75 big, added up. Nebula: z = 0.96 t + 2.5 push (flow 80 % of before); in drops a third
  of the travel is kicks, heavy ones up to about 6x the cruise; calm parts move only on real kicks, a quarter as much.
  qa passes on Break The Sky and Gravity Breaks.
- 0.1.0.40 (superseded): Nebula's kick step counts only busy parts (`gl.busy_kicks` -> `u_kick_busy`: each kick weighted by
  energy 0.35..0.6 and a drop over 0.6, not the drop value's fading tail). Calm parts move at the flow alone (speed
  peak 1.6-2.3x its median, was 9-12x); grooves and drops unchanged. qa passes on Gravity Breaks and Break The Sky.
- 0.1.0.39: Leave out in the lyric timing editor (`[out:]` LRC header), Drops clicks choose where to listen
  (double-click/D/Add drop place a drop), and a song's own middle picture for the Default looks (its colours' `badge`).

## Lyric timing by hand (2026-12-10)

- The owner turned down the first editor ("I do not like their plan") and had the art director (Fable) design it:
  `docs/LYRIC_TIMING_PLAN.md` is the design, built as written. `ui/src/views/lyric_timing.rs` (the editor, a second
  view of the Lyrics sheet), `ui/src/player.rs` (the whole song in memory through waveOut; its clock is the
  device's), `stviz/api.py lyrics` (`timing`, `forget_timing`, `timed: "hand"`, `timed_lines` with `check`),
  `stviz/timing.py` (`hand_lrc`, `doubts()`, RULES 3), `stviz/lyrics.py` (`editor_lines`, `checks_of`).
- Doubt marks: the plan's starting rule (`timing.DOUBT_*`). Not tuned against lines known right or wrong: no song has
  exact timed lyrics. On the 16 library songs (timed again under it, 2026-12-10) it marks 0 to 3 lines on 12 of them,
  5 to 7 on Skyward, Unseen and Weightless, and 11 to 17 on Feather Light (of 50), Break The Sky (of 44) and Before We
  Fall (of 37), the three heard worst (57 to 79 %). Hand timings the owner makes are the first ground truth: compare
  `lyrics/<title>.lrc` (hand) with `<title>.before.lrc` (listening) to tune it.
- Screenshots: `WAVEFORM_SHEET=timing` with `WAVEFORM_TIMING_LINE`, `WAVEFORM_TIMING_AT`, `WAVEFORM_TIMING_TAP`.
- `TAP_LEAD_S` (0.06 s taken off each Enter) is an estimate; only the owner's ear can confirm it.
- Audit, three rounds (2026-12-10, the owner: "the lyrics editor is really buggy", seen on another PC, not theirs):
  releases 0.1.0.28 to 0.1.0.30 (CHANGELOG). The editor is driven in tests: `App::for_test()` (main.rs) and
  `lyric_timing.rs` tests `mod drive` run real frames of the view with keys and clicks (no window, no engine);
  `a_session_with_the_sound_device` (ignored: `cargo test session -- --ignored`) plays silence through waveOut.
  Choices left as the plan has them: Enter sets the selected line (not the one being sung), and Space after a pause
  plays from the selected line, not from where it stopped. If the owner finds either confusing, those are the two to
  change (the art director's call).
- Code review (2026-12-11): `docs/LYRIC_TIMING_REVIEW.md` (written by another session, by reading only; not
  committed). 0.1.0.31 fixes its findings except L11 (a Bluetooth headset's delay is not taken off taps: needs the
  owner's ear, or a calibration), A4 (the development switches stay in the shipped app; they do nothing unless set),
  and two small parts: lines pushed later by a line set (rule 4) can still pass the song's end (L14), and a sound
  error keeps waveOut's own words (L17). The test `esc_in_the_paste_box_leaves_the_box_not_the_sheet` fails without
  its fix: egui takes a text box's focus on Esc before the app's code runs, so `App::keys` reads the frame before
  (`was_typing`).
- Code review, round 2 (2026-12-11): `docs/LYRIC_TIMING_REVIEW_2.md` (another session, by reading; not committed,
  excluded like round 1). Every finding was checked against the code and found real. 0.1.0.34 fixes all but N10 (each
  visit to a song cuts its whole sound again: caching would keep 50 to 350 MB a song on disk for a few seconds saved)
  and B4 (`WAVEFORM_DEV` turns the update check off: a development switch nobody sets). Notable choices: N1, Save with
  new words carries a timing by hand over (`timing.carry_times`: a kept line keeps its times, a corrected one its
  start); N7, Undo back to a timing that was not by hand sends `forget_timing` (`Save::Forget` in the editor); N2,
  `%LOCALAPPDATA%\WaveForm\lyrics-not-saved\<hash>.json` holds a timing whose save failed until one gets through, sent
  again after the first song list of a run (not in a screenshot run).
- Videos made again (2026-12-11, the owner: "instead of overwriting it needs to append the new look to the name if an
  existing already exists"): `__main__._video_name` gives `Song (<look title>).mp4`, then `(<title> 2)`, when
  `Song.mp4` is there; the engine says the name in its `look` event (`out`), and the app removes the right
  `.part.mp4` on a Stop (`model::Current::part`). `done`, the song list's `video` and its look are still those of
  `Song.mp4`. Tested in `tests/api_test.py` (three renders of one song).
- Screenshots need songs: the dev folder's songs folder is empty (they moved to the owner's song folder); a
  scratch engine folder with its own `user.json` pointing there works (copy `stviz`, `config.toml`, `palettes.json`,
  the exe; junctions for `shaders`, `assets`, `.venv`).

## Lyrics and weighted kicks (2026-12-09)

- Lyrics on the Default looks (`stviz/lyrics.py` draws them, `stviz/text.py` sets the type, `shaders/post/composite.glsl`
  composites them). The owner picked three styles from draft videos: karaoke, rise, cinema (halo was dropped);
  then asked for highlight (karaoke without the fill: the whole line lights up) and for cinema in normal case.
  Settings > Lyrics > Make room (look.lyrics_room, on by default): the figure moves up for the lyrics.
- Where they come from: the song file's lyrics tag, or `lyrics/<title>.txt` (pasted in the app); timed lyrics are
  `lyrics/<title>.lrc` (enhanced LRC, word times; `lyrics._words` also reads a time after each word, syllable times,
  `[mm:ss]` in the line and an untimed first word, 0.1.0.66). A line
  wrapped on two rows fills (karaoke) and rises (rise) row by row: `_Pic.split`/`n0`, `u_lm.z`.
  Section labels (`timing._SECTION`) are a line in [ ] that starts with a label word, or the word with only a number,
  a repeat or another label word after it (bare, in ( ) or quotes), or a line that starts with one and ends with a colon.
  Until 0.1.0.67 any line that started with one was dropped ("Break the silence" never reached the timing).
  A timing that lacks written lines shows them untimed in the editor (`api.lyrics`, `timing.times_lines`,
  `carry_times`); a render times such an automatic timing again (`timing._times_written`).
  `stviz/timing.py` times written lyrics by listening: faster-whisper
  (Whisper large-v3 turbo, int8 on the CPU, about 2 minutes a song) hears the words, a global alignment matches them
  to the written ones, and lines it misheard are placed again by forced alignment with the timed words either side.
  The owner: it is only for lyrics that are in the file or given ("its only really meant if the lyrics are already
  included in the file or manually provided"); WaveForm never writes lyrics itself.
- The model and its packages are not in the installer: `timing.fetch` downloads them on request (pinned, SHA-256 checked)
  to `%LOCALAPPDATA%\WaveForm\speech`. A render times a song's lyrics before its frames (`__main__.run`, event
  `lyrics`). The app: the Lyrics sheet (`ui/src/views/lyrics.rs`), Settings > Lyrics, `stviz.api lyrics` and `speech`.
- Unstoppable's lyrics (from the owner's prompt file for the song) were written into its FLAC (the owner's music
  library) and its MP4 in the songs folder as a lyrics tag, with the owner's yes, streams copied, dates kept; the
  untagged originals are in `private\originals` (git-ignored).
- Camera zoom on kicks follows each kick's weight (`gl.hit_table` column `zoom`: the low end's jump against the song's
  heavy kicks); snares, claps and stabs no longer zoom. The owner: "lighter beats shouldn't have the same weight as
  heavier beats on the same song".

Read this section first, then `CLAUDE.md` (the rules), `docs/WORKING_WITH_THE_OWNER.md` (how the owner works and
what they like, in their words) and, for any work on the visuals, `docs/ART_DIRECTION.md` (the brief: it wins over
`PLAN.md`, `docs/SCENES.md` and the history below). The app is planned in `docs/UI_PLAN.md`.

The agent that built all of this was closed down after this session. The owner's words: "once you are done and
everything is fixed I'm going to close you down and start using the Opus as my main agent in the
[this] folder as the new project folder." You are that agent, and this folder is the project.

## The app (2026-12-08)

The owner asked: "implement the UI plan ... a self contained windows application ... public repo, releases, builtin
update handling", and mid-way "make sure we add options like manual drop (hard and soft) placement on a nice timeline".

- `ui\` is the app (Rust, eframe/egui 0.38), built as in `docs/UI_PLAN.md` sections 4 and 5, plus the Drops timeline
  (section 5, "Drops"). The engine gained `timeline`, `drops`, `audio`, batched `still` and song lengths in `info`
  (`stviz/api.py`, `tests/api_test.py`). Drops placed in the app go to `user.json` `drops` and win over config.toml.
- `config.toml` `songs_dir` is now `~/Videos/StaticTrapeze Youtube` (`config.load()` expands `~`), so the repository
  carries no personal path; the tools read settings through `config.load()`.
- Self-contained: `build.ps1` bundles the Windows embeddable Python 3.14.10, numpy, Pillow, moderngl and gyan.dev's
  ffmpeg 8.0.1 (pinned by SHA-256) into `runtime\`; `installer\WaveForm.iss` installs per user. Updates are FastTaskMgr
  Rust's pattern: a signed manifest per release (`keys\update-signing-private.pem`, git-ignored; the GitHub environment
  `release`, open only to `v*` tags, holds the same key as a secret), checked with WinHTTP and Windows' own crypto.
- Videos folder: `build.ps1` sets the installed copy's `output_dir` to `~/Videos/WaveForm` (owner's yes, 2026-12-09);
  this folder's `config.toml` keeps `output`. Settings → Folders → Videos folder changes either (`user.json`).
- Checks: `cd ui; cargo test` (unit tests), `cargo test -- --ignored` (renders, Stop, a failing song, through the app's
  engine link), `tests\api_test.py`, and screenshots taken with `WAVEFORM_SCREENSHOT=file.png` (see `ui\src\main.rs`).
- Not done: nothing was rendered for the owner ("stop all generation" still holds); the owner has not seen the app.

## Where things stand

**The owner has stopped all rendering** ("stop all generation", 2026-12-08 evening) and has not seen any of the
round 4 changes below. Nothing was rendered after them except test stills. **Do not start a render until they ask.**
When they do, they give the command in words ("regen the default for Velvet", "go ahead"); the commands are under
"Rendering for the owner".

Round 4 is the owner's list after watching one song (Velvet Eclipse) in full in every visual. It is in
`docs/ART_DIRECTION.md` section 1 word for word; what was done about each line is in section 7 there. In short:

| The owner asked | Done |
|---|---|
| Camera zoom on normal kicks 35 % less | `gl.HOUSE["punch"]` 0.019 -> 0.0124 |
| Kick brightness 25 % less in every look but the default | `gl.KICK_LIGHT = 0.75` scales `u_kick`, bloom pump and fringe; scene meta `"kick_light"` overrides (the default looks say 1.0). Measured 75 to 77 % of before in all 14 worlds |
| "Detection for normal kicks seems off in places" | It was: a new reading of the drum hits for the picture (`analyze._hits`). Drop finding still uses the old one (`_drums`), so no confirmed drop moved (score unchanged: 75 of 78) |
| ridgeline -> "default_v2", ridgeline kept as legacy | `default_v2.glsl` (the default with the spikes ring); ridgeline has role `legacy`; its three songs now have default_v2 |
| A "very very nice" round visualizer in the classic style, "candidate for a default_v3" | `default_v3.glsl` |
| eclipse, skyline: drop ring softer and slower, like clouds | scene meta `"ring_soft": 0.75` (new), lower `shock` |
| skyline: water a quarter of the frame, the ring's spikes in the reflection | done; worlds can now mirror the ring layer (`u_ring`, `ring_light()`) |
| ocean: circle_spikes with its reflection; the ring over the water like a shockwave | done |
| mandala: flower effects, not streaks and a ring | petals flutter on kicks; a drop opens a corolla of petal outlines |
| aurora: slower, more light detail, no hard edges, far more landscape, cover 15 % fainter | done |
| spiky blob: accurate detailed reflections, livelier in quiet parts, art in the surface, muted spikes through it | done (reflections are traced a second time) |
| A UI plan, Rust, with options like turning off drop detection | `docs/UI_PLAN.md`; the engine side is built and tested: `stviz/api.py`, `stviz/config.py`, `[timing] drops`, `[react]` |

Checks at the end of round 4: `python -m stviz.analyze --selftest`, `tests\acceptance.py` (ALL PASSED),
`tests\api_test.py` (API OK), `tools\drop_score.py` (75 of 78 main drops, as before), and a whole-song flash
measurement of every changed look on Velvet Eclipse (`preview qa`: none over 2.0 flashes a second, the limit is
3; the table is in `docs/ART_DIRECTION.md` section 7.4).

**Videos.** The folder this project was built in, `%USERPROFILE%\Videos\StaticTrapeze Visualizer`, still holds
25 finished videos in `output\` (13 GB). They were made before round 4 and are out of date; they were left there
and are not in this folder. `output\` here holds only the 38 sidecars (`*.look.json`), so every song keeps its
world, ring and seed when it is rendered. The owner's review copies are in their review folder
(`Velvet Eclipse - NN name.mp4`, all 15, and `Unseen (Halloween Edition) - 01..09`), also from before round 4.

## What comes next, in the owner's order of interest

1. **The app** (`docs/UI_PLAN.md`): what they started you for.
2. **When they ask**: the review renders of round 4, then the full batch (below).
3. Open questions they have not answered (ask once, when it fits, not as a list):
   - (Settled by measurement, no answer needed: `cubes` flashed 3.5 times a second on Velvet Eclipse before round
     4, over the limit of 3. After round 4 it measures 2.0, and every other changed look 1.0.)
   - The default look's backdrop is the cover itself, so lettering painted on a cover shows. Does that bother them?
   - Who or what emptied `output\` during a render on 2026-12-08 (videos and sidecars gone, recycle bin empty)?
     The renderer deletes nothing. Every look is also kept in `looks.json` since then.
   - The covers are 560 to 1024 px video frames. Original cover files would sharpen every world that shows them large.
   - default_v2 and default_v3 are candidates: which becomes "default" is theirs to say (`[look] default`).

## Rendering for the owner

They review whole videos on their phone from the review folder. Their words: "no just do full renders from
now on", "no more sends", "Move finished velvet ones to [the review folder] as they finish". So: full songs at
full quality, moved there as each finishes, and a line of text saying what is there. No clips, no reels, no files
sent to them.

```powershell
$env:PYTHONPATH = (Get-Location).Path
# one song in every visual (the review set they use): output\all visuals\<song>\NN name.mp4, about 5 min each
.\.venv\Scripts\python.exe tools\all_visuals.py "Velvet Eclipse"
.\.venv\Scripts\python.exe tools\all_visuals.py "Velvet Eclipse" emblem,ocean      # only these; numbers and seeds stay
# all 38 with their saved looks, about 3 hours
.\.venv\Scripts\python.exe -m stviz --all --keep-look
.\.venv\Scripts\python.exe tools\verify_batch.py output "$env:USERPROFILE\Videos\StaticTrapeze Youtube" previews\output_contact_sheet.jpg
```

A visual keeps its number in `all_visuals.py` (01 default ... 15 skyline, 16 default_v2, 17 default_v3; 13 was
ridgeline), so a new file replaces the old one in the shared folder. Copy as `<song> - NN name.mp4`.

While a render runs: edit no existing shader and add no scene whose name does not start with `_` (the renderer
reads the shaders and every scene's meta again for each song). A render that is stopped leaves a `.part.mp4`.

## Looks (the sidecars, 2026-12-08)

| song | energy | bright | world + ring | video in the old folder |
|---|---|---|---|---|
| A Little While | 0.09 | 0.76 | bokeh + none | yes |
| A World Awakening | 0.52 | 0.19 | eclipse + none | yes |
| Above the Clouds | 0.43 | 0.99 | clouds + bars | yes |
| Aetheria | 0.94 | 0.45 | gridrun + none | yes |
| Aetheric Horizon | 0.99 | 0.46 | blob + none | yes |
| Aurora Pulse | 0.41 | 0.27 | cubes + none | yes |
| Before We Fall | 0.09 | 0.95 | ocean + none | yes |
| Beyond Gravity | 0.83 | 0.37 | default_v2 + spikes | yes |
| Break The Sky | 0.64 | 0.84 | skyline + dots | yes |
| Cosmic | 0.87 | 0.44 | gridrun + bars | yes |
| Deep Territory | 0.43 | 0.28 | saturn + none | yes |
| Feather Light | 0.80 | 0.04 | blob + none | yes |
| First Light | 0.53 | 0.34 | orbit + none | yes |
| Fragments of Forever | 0.08 | 0.09 | bokeh + none | yes |
| Gold to Silver | 0.23 | 0.38 | aurora + none | yes |
| Gravity Breaks | 0.36 | 0.21 | nebula + none | yes |
| High Altitude | 0.47 | 0.32 | saturn + none | yes |
| Horizon Bloom | 0.65 | 0.44 | default_v2 + spikes | yes |
| Low Orbit | 0.01 | 0.07 | ocean + none | yes |
| Nova Horizon | 0.49 | 0.21 | eclipse + none | yes |
| Sea of Glass | 0.08 | 0.71 | bokeh + none | yes |
| Shadow & Light | 0.36 | 0.15 | orbit + none | yes |
| Skyward | 0.85 | 0.48 | gridrun + dots | yes |
| Subharmonic Horizon | 0.22 | 0.99 | clouds + bars | yes |
| The Infinite Inside | 0.22 | 0.50 | aurora + none | yes |
| Tidal Ascent | 0.10 | 0.41 | ocean + none | no |
| Unanswered | 0.59 | 0.98 | mandala + none | no |
| Unbroken | 0.80 | 0.29 | cubes + none | no |
| Undertow | 0.24 | 0.29 | nebula + none | no |
| Unseen (Halloween Edition) | 0.41 | 0.64 | mandala + none | no |
| Unseen | 0.43 | 0.68 | clouds + spikes | no |
| Unspoken | 0.40 | 0.23 | saturn + none | no |
| Unstoppable | 0.96 | 0.97 | gridrun + dots | no |
| Unwavering | 0.51 | 0.64 | mandala + none | no |
| Valkyrie Ascent | 0.15 | 0.39 | aurora + none | no |
| Velvet Eclipse | 0.92 | 0.20 | blob + none | no |
| Weightless | 0.68 | 0.91 | skyline + dots | no |
| Where the Sky Breaks | 0.60 | 0.42 | default_v2 + spikes | no |

A saved ring that a world no longer lists is picked again at render time (ocean now has `spikes`, skyline `dots`
or `spikes`). `tools\replan_looks.py` would re-plan all 38 from the mood map and undo the hand placements.

# History

Everything below is older and partly superseded. The first block is the handoff of round 3 (2026-12-08, afternoon).

## Round 3 handoff (superseded by the section above)

### State then

- **14 world scenes** (`shaders/scenes/*.glsl`): aurora, blob, bokeh, clouds, cubes, eclipse,
  gridrun, mandala, nebula, ocean, orbit, ridgeline, saturn, skyline. Retired scenes are
  `_*.glsl` (never picked): round 3 retired vinyl, stage, ferris and abyss on the owner's word.
- **Round 3 changes** (2026-12-08, all on the owner's notes; `docs/ART_DIRECTION.md` section 1):
  - The cover is no longer a disc with a ring in every world. Disc worlds keep it where it is the
    world's round body. Six worlds carry it in their own picture and have no disc at all (meta
    `"cover": "world"`, alpha 0 everywhere): cubes (the sky), aurora (behind the curtains), bokeh
    (a readable backdrop), nebula (through an opening in the gas), orbit (the surface of the
    world), blob (painted on the front of the ball). Ocean has a plain moon with a glow, no ring.
  - bokeh is free bubbles again (the music is in the bubbles), mandala is a flower of filled
    petals whose lengths are the spectrum, nebula shows the music as light echoes running out
    from the cover (plus shafts, flaring stars, star dust and a shockwave on the drop), clouds
    has a wavy blanket shaped by the spectrum and lit by the sun (the horizon towers are scenery
    now, the swell slow and smooth; the bank on the horizon is a marched volume of cumulus, not
    rows of puffs), ocean looks from above its swell, which shrinks away from the bottom of the
    frame into a calm far sea and a misty horizon, and its water has wind ripples and glints;
    skyline stands on a strip of floor along the bottom of the frame; saturn's near rings pass
    in front of the globe;
    orbit has a thin atmosphere with two hair lines riding on the spectrum, blob has the cover
    painted on the front of the liquid in the old sticker's place (not behind a window, and not
    wrapped over the whole ball: the owner rejected both), eclipse has a black border round the
    artwork.
  - `cover.enlarge` brings every cover to 2560 px with firm edges for `Engine.set_art` (the
    covers are 560 to 1024 px video frames; original files would be better still).
  - **The song's clock**: every world has its own small progress marker, each drawn differently
    (`progress()` in `common.glsl`; `docs/ART_DIRECTION.md` section 4b). No shared marker.
  - **How hard a kick hits** is one number, `u_big` = `gl.hit_gain(energy, drop)` times
    `gl.song_gain(mood)` (`Engine.song`, set by the pipeline and by `preview.dress`). It scales
    the camera punch, bloom pump, lens fringe and disc pulse in the engine and every kick ring or
    flare in the shaders (`docs/ART_DIRECTION.md` section 4c).
  - **Drum hits**: the analysis finds every drum hit, kick or snare (`analyze._drums`,
    `Features.hits`: frame, strength against the song's own hard hits, punch). The engine builds
    `u_kick` from them (`Engine.scalars`, `gl.hit_table`, `gl.hits_at`) and hands the shaders the
    live rings as `u_hits[8]`. There is one big ring per drop, on the kick the drop starts on
    (`hit_rings(x)` in `common.glsl`; the ring layer, mandala, orbit, ridgeline, skyline and
    saturn draw it); every other hit is brightness (a glow round the disc, bloom, each world's
    flares). The analysis' own `kick` (low band only) still feeds the mood measure and the look
    picker, nothing else.
  - **Drops start on their hit** (`analyze._drops_from`, see `docs/ART_DIRECTION.md` 4c): every song has a fixed
    tempo and a drop is the first hard hit ON THE BEAT (`_beat_grid`) where the sub-bass comes in after a breath.
    The energy curve's section edge only says where to look. Drops are main (one big ring: `Features.rings`,
    `gl.ring_drops`) or soft (a pre-drop, a return after a short break, a step up: flash only).
    **All 38 songs are pinned** in `config.toml [drops]` from the owner's verdicts (`73.4` main, `"113.0 soft"`).
    Check with `python tools\drop_reel.py ["Song,Song"]` -> `previews/review/drop_check_N.mp4` (running clock in
    tenths, yellow on the drop's frame) and `previews/review/drop_check.md` (the sheet the owner fills in); correct
    in the config and re-render that song alone (`python -m stviz --songs "Song" --keep-look`).
    `python tools\drop_score.py` analyses every song WITHOUT its list and scores the finder against it (75 of 78
    main drops, 74 with the ring, 2026-12-08): run it after any change to the drop finder, the beat grid or the drum hits.
  - `tools\drop_reel.py` joins its pieces with the concat filter: eight songs are 44.1 kHz, thirty 48 kHz, and the
    concat demuxer played the 44.1 kHz ones 9 % fast (their drops sounded early). Measured after the fix: within
    0.04 s.
  - New per-frame value `loud` (`u_loud`): how loud the music sounds against the song's average, 1 = average
    (`analyze._loudness`). The eclipse's corona follows it.
  - **Calm songs are drawn smooth**: `gl.song_soft(mood)` -> `Engine.soft` -> `u_soft`. Their
    hits swell instead of snapping, their rings are slow and broad, and `spec()` / `specAt()`
    read the spectrum a little averaged. The spectrum history is mipmapped for this
    (`specSoft(band, age, lod)`; clouds and ocean use it for their swell).
  - The preview caches each song's analysis on disk; `preview._CACHE_V` (now 8) must be bumped
    whenever `analyze.py` changes what it computes, or previews show the old analysis.
  - New helpers in `common.glsl`: `art_soft`, `art_level`, `art_gain`, `art_cap`, `art_mean`,
    `progress`, `hit_rings`, `specSoft`; new uniforms `u_big`, `u_soft`, `u_hits`.
  - `tests\acceptance.py` knows both kinds of world and prints ALL PASSED. `preview qa` on
    "Break The Sky": every scene at most 2 flashes per second (limit 3).
- **Looks**: the table below is what the sidecars (`output/*.look.json`) hold. Songs of retired
  scenes were placed by hand. `config.toml [look.pin]` pins Aurora Pulse to cubes and Before We
  Fall to ocean (its cover is two flat pale fields and cannot be a ghost).
- **Videos**: see "Render status" at the end of this section.
- Review material: `previews/review/round3/` (mock sheets and 16 s clips sent to the owner),
  `previews/review/batch_*.jpg` and `all_38_drop.jpg` (from the rendered videos,
  `tools\batch_sheet.py`), phone clips in `previews/clips/` (`tools\phone_clips.py ["Song,Song"]`).
- To re-render songs with their saved look (a full batch takes about 2.7 hours):

  ```powershell
  .\.venv\Scripts\python.exe -m stviz --songs "Unseen,Low Orbit" --keep-look
  .\.venv\Scripts\python.exe -m stviz --all --keep-look
  .\.venv\Scripts\python.exe tools\verify_batch.py output "$env:USERPROFILE\Videos\StaticTrapeze Youtube" previews\output_contact_sheet.jpg
  ```

### How it fitted together

- **One world per song, built around the album cover.** Each world's meta has `mood`
  (energy, brightness), `disc` (centre and radius of the cover in the frame), `rings` (ring styles
  it accepts, `none` = disc and rim only), `ring_fx` (shade, rays, dust, shock, rim, reach,
  pulse), `affinity`, and optionally `"cover": "world"`. Details for authors: `docs/SCENES.md`
  section 1b and `docs/ART_DIRECTION.md` section 3.
- **Engine** (`stviz/gl.py`): the world renders; the ring layer (`circle_<style>.glsl`) renders
  around `u_disc`; the world's alpha is disc visibility and masks ring and cover (bloom pass and
  composite); the cover sprite (`cover.sprite`) is laid in after the grade at `u_disc`, following
  the pulse (`gl.disc_radius`, the only copy of the formula) and the kick zoom, with 0.3 of the
  bloom screened over it. `u_art` holds the cover's centre square, mipmapped: disc worlds reflect
  it with `disc_art`, "cover": "world" scenes paint it with `art_soft`.
  The engine still runs the (invisible) ring pass for "cover": "world" scenes; skipping it would
  save a few percent of render time and is the one open piece of plumbing.
- **Colours** come from the cover (`cover.palette`, `[look] palette_source = "cover"`).
- **Picker** (`stviz/looks.py`, mood from `stviz/mood.py`): nearest scene on the mood map, scenes
  of the last 3 songs at 0.3 weight and of the 3 before at 0.6; ring from the world's list by
  energy, the last two stepping aside. `[look.pin]` pins songs. Title pairing is off
  (`title_pairing = true` or `--pair-titles` turns it on). `circle = false` gives every song
  ring `none`.
- **Keep-look** (`looks.keep`): scene and seed stay; a retired scene, a pin elsewhere, or a ring
  the world no longer lists is picked again.

### Looks then

| song | energy | bright | scene + ring |
|---|---|---|---|
| A Little While | 0.09 | 0.76 | bokeh + none |
| A World Awakening | 0.53 | 0.19 | eclipse + none |
| Above the Clouds | 0.42 | 0.99 | clouds + bars |
| Aetheria | 0.99 | 0.45 | gridrun + none |
| Aetheric Horizon | 0.99 | 0.46 | blob + none |
| Aurora Pulse | 0.41 | 0.27 | cubes + none |
| Before We Fall | 0.10 | 0.95 | ocean + none |
| Beyond Gravity | 0.72 | 0.37 | ridgeline + spikes |
| Break The Sky | 0.64 | 0.84 | skyline + dots |
| Cosmic | 0.87 | 0.44 | gridrun + bars |
| Deep Territory | 0.43 | 0.28 | saturn + none |
| Feather Light | 0.80 | 0.04 | blob + none |
| First Light | 0.53 | 0.34 | orbit + none |
| Fragments of Forever | 0.08 | 0.09 | bokeh + none |
| Gold to Silver | 0.36 | 0.38 | nebula + none |
| Gravity Breaks | 0.36 | 0.21 | orbit + none |
| High Altitude | 0.45 | 0.32 | ridgeline + spikes |
| Horizon Bloom | 0.66 | 0.44 | cubes + none |
| Low Orbit | 0.01 | 0.07 | ocean + none |
| Nova Horizon | 0.59 | 0.21 | eclipse + none |
| Sea of Glass | 0.13 | 0.71 | bokeh + none |
| Shadow & Light | 0.36 | 0.15 | nebula + none |
| Skyward | 0.85 | 0.48 | skyline + none |
| Subharmonic Horizon | 0.23 | 0.99 | clouds + bars |
| The Infinite Inside | 0.22 | 0.50 | aurora + none |
| Tidal Ascent | 0.10 | 0.41 | ocean + none |
| Unanswered | 0.59 | 0.98 | mandala + none |
| Unbroken | 0.80 | 0.29 | cubes + none |
| Undertow | 0.24 | 0.29 | nebula + none |
| Unseen (Halloween Edition) | 0.41 | 0.64 | mandala + none |
| Unseen | 0.43 | 0.68 | clouds + spikes |
| Unspoken | 0.40 | 0.23 | saturn + none |
| Unstoppable | 0.96 | 0.97 | gridrun + dots |
| Unwavering | 0.51 | 0.64 | mandala + none |
| Valkyrie Ascent | 0.15 | 0.39 | aurora + none |
| Velvet Eclipse | 0.92 | 0.20 | blob + none |
| Weightless | 0.68 | 0.91 | skyline + dots |
| Where the Sky Breaks | 0.60 | 0.42 | ridgeline + spikes |

Every scene two or three times, never twice in a row. `tools\replan_looks.py` would re-plan all
38 from the mood map and undo the hand placements: pin what must stay first.

### Commands then

```powershell
$env:PYTHONPATH = (Get-Location).Path
.\.venv\Scripts\python.exe tests\acceptance.py
.\.venv\Scripts\python.exe -m stviz --songs "Sea of Glass" --quality draft --keep-look
.\.venv\Scripts\python.exe -m stviz.preview still bokeh --song "Sea of Glass" --at drop --out x.jpg
.\.venv\Scripts\python.exe -m stviz.preview clip mandala --song "Unanswered" --start 52 --dur 16 --res 1280x720 --crf 23 --out x.mp4
.\.venv\Scripts\python.exe -m stviz.preview qa --song "Break The Sky" --where 3
.\.venv\Scripts\python.exe -m stviz.preview bench
```

### Render status then

**2026-12-08, evening: the full render of all 38 was RESTARTED** (`python -m stviz --all --keep-look`; log
`%TEMP%\stviz_r5\render_all.log`), because the owner updated the cover art of some songs in the songs folder and
asked for gridrun's sun to be smaller. The first run was stopped at song 14.

- Drops: the owner's confirmed list (`config.toml [drops]`, third check's sheet). Detector: 75 of 78 main drops
  unpinned (`python tools\drop_score.py`).
- Looks: every sidecar in `output/` holds the planned look. `output/` lost its files once during a render
  (cause not found); the 31 lost sidecars were rebuilt from the table above (seed made from the title, original
  seeds lost), and A World Awakening, Aetheria, Aetheric Horizon and Beyond Gravity got their earlier looks back
  from `previews/render_batch.log`. Every finished song is also kept in `looks.json`.
- gridrun: the sun is 1.24x the disc (was 1.75x), a striped border round the cover.
- The channel look is `shaders/scenes/emblem.glsl` (renamed, acceptance test 5b added; ALL PASSED before the
  restart). Default colours: the cover's (`[look] emblem_colors = "cover"`); its backdrop is the cover itself,
  slightly soft, at 0.95x with a wide soft border.
- `python -m stviz` with no parameters is now the simple runner (four questions); parameters are for automation.

After it: `tools\verify_batch.py`, the sheets (`tools\batch_sheet.py`), the phone clips (`tools\phone_clips.py`),
and a report to the owner. **While a render runs: touch no existing shader and add no scene without a leading
underscore** (it reads the shaders and every scene's meta again for each song).

When everything above is done, the command for a later full render is still:

```powershell
.\.venv\Scripts\python.exe -m stviz --all --keep-look      # about 3 hours
.\.venv\Scripts\python.exe tools\verify_batch.py output "$env:USERPROFILE\Videos\StaticTrapeze Youtube" previews\output_contact_sheet.jpg
```

Open after the render:
- The covers are 560 to 1024 px video frames. Original cover files, if the owner has them, would sharpen orbit and
  the spiky ball more than `cover.enlarge` can.

---



## Round 2 (2026-12-07/08), in short

Disc system and 18 worlds; all 38 videos rendered once (21.3 GiB) and verified; clouds, ocean and
vinyl were corrected after review and their six songs re-rendered. Round 3 replaced that batch.
## Implementation session (earlier)

- `stviz/looks.py`, `overlay.py`, `pipeline.py` moved in from `reference/` (unchanged logic;
  `looks` now says which config list is wrong when a whitelist leaves nothing to pick, and
  `pipeline` explains a failed overwrite of a video that is open in a player).
  `reference/` removed.
- `stviz/__main__.py` written: menu (two columns for 38 songs), CLI flags, pre-flight checks,
  skip / re-render / keep-look prompt, disk estimate, progress bar, error log, keep-awake,
  Ctrl+C cleanup, summary, flash warning per song.
- `encode.py`: ffmpeg runs in its own process group (Ctrl+C handling, see PLAN.md section 2).
- `tests\acceptance.py`: **ALL PASSED**.
- Verified by running it: menu via `Make Videos.bat`; two songs at `draft` through the menu
  (different scene and palette each, title card, drop scene, fades, BT.709 tags, sidecar);
  skip prompt; keep-look reuses the saved look; typo in `--songs` suggests the right title;
  unknown quality is explained; bad menu input re-prompts; an interrupt mid-render leaves no
  `.part` file and no ffmpeg process. Test renders were deleted afterwards.
- `output/Aurora Pulse.mp4`: one real upload-quality video rendered through the finished tool
  (1440p60, 765 MB, 2:56 to render; details in `PLAN.md` section 7). `state.json` holds the
  shuffle bags after that one pick.

What is left is the user's: watch the showreel and samples, and upload one video unlisted to
confirm YouTube processes it to 1440p60.

## User review, circle layer, one scene per song (latest)

The user watched the batch and rated the scenes (not how well they fit each song, which they
called less important):

| verdict | scenes |
|---|---|
| Good | cubes (buildings), mandala (flower), eclipse, gridrun, blob (spiky ball), ridgeline, skyline, and halo's circle |
| Good idea, needs more audio | orbit (atmosphere), ocean, clouds, aurora |
| Bad | tunnel, kifs, scope, smoke, bokeh, ink |
| No verdict | nebula, ribbons |

Other feedback:

- Pairs (main scene plus drop scene) do not work: they liked both halves of some pairs, but not
  together.
- The album art needs a spot: the floating rectangle card looked out of place.
- The colours should match the art.

What changed:

- **Retired scenes:** the 6 bad scenes were renamed to start with `_`, plus `_halo`, so none of
  them is ever picked. This also removed every scene that tripped the flash check (kifs, tunnel).
- **No pairs:** `drop_scene_chance = 0`. Keep-look re-renders also drop the drop scene while the
  chance is 0.
- **Circle layer:**
  - `shaders/scenes/circle_{bars,wave,dots,scope,spikes}.glsl`, role `"circle"`, are drawn over
    the main scene in HDR.
  - Their rgb is added light, and their alpha hides the background (premultiplied). This happens
    in `down.glsl` (first pass) and `composite.glsl`.
  - What all styles share is in `common.glsl` `circle_*`: rays, rims, kick and impact rings,
    dust, a shade behind the ring, and the opaque disc.
  - `cover.disc` lays the cover's centre square into the disc after the grade.
  - The disc grows with `gl.circle_pulse`, which must match `circle_radius()` in GLSL.
- **Looks:** `Look.circle` comes from its own shuffle bag (`looks.pick_circle`), is recorded in the
  sidecar, and is added on keep-look when missing.
- **Config:** `[look] circle = true`. `cover_card` and `center_image` are gone, and so is the
  rectangle card.
- **orbit:** the airglow line and the glow under it follow the spectrum along the limb.
- **circle_wave:** toned down, because the pale top palette stops washed it out.
- **Tests:** **ALL PASSED**, including new checks for the circle layer and for "no pairs".
- **Preview:** `previews/circle_preview.jpg` shows all 13 scenes with a circle, cover and cover
  colours (sent to the user).
- **Batch:** all 38 songs are being re-rendered with `--all --keep-look`.
  - Songs whose old main scene is still in use keep it. Retired ones get a new pick from a fresh
    bag (`state.json` was reset).
  - Cosmic was set to blob by hand ("spiky ball good").
- **Not done:** ocean, clouds and aurora have no extra waveform of their own. The circle now gives
  them one in the middle of the frame. Revisit if the user still wants more.

## Album cover card and cover colours (superseded by the section above)

User feedback on Aurora Pulse: they did not like the liquid main scene (`ink`), liked the
buildings (`cubes`), and missed the album cover. They also asked for more colour variety, or
colours that match the album art.

- `stviz/cover.py`:
  - `load` gets the song file's first video frame, which is the cover baked in by the old
    pipeline, and cuts off its letterbox bars.
  - `card` draws the cover centred, 36 % of the width or 42 % of the height at most, with rounded
    corners and a soft shadow.
  - `palette` builds 5 colours from the cover. The hues come from the cover. Lightness and chroma
    per stop are the medians of the 16 hand-made palettes, so brightness and flashing behave as
    before.
- `gl.Engine.set_cover` and `composite.glsl`: the card is drawn after the grade and under the
  title, and it zooms with the kick punch.
- `config.toml [look]`:
  - `cover_card = true`.
  - `palette_source = "cover"`, or `"random"` for the old palette bag. Look palette `"cover"` means
    the colours come from the cover, and the sidecar records the hex values under `colors`.
  - Keep-look re-renders switch to the cover colours when `palette_source = "cover"`.
- Tests: new section 4b. **ALL PASSED**.
- `output/Aurora Pulse.mp4` was re-rendered as `cubes` only, with cover colours and seed 0.9734:
  1230 MB, flash 1.5/s, no warning. The other 37 videos are still the old style, with no card and
  named palettes.
- Not checked yet: how the card sits over scenes with a hero in the middle (halo, mandala,
  eclipse, kifs, blob, tunnel). Halo also draws the emblem in its centre slot, under the card.
  Review a contact sheet of all 20 scenes with the card before re-rendering everything.

## Batch run (2026-12-07)

- All 38 songs are rendered at `high` in `output/`: 37 in 2:03:05, plus Aurora Pulse earlier. That is
  20.6 GiB and 111 minutes of video, with no failures.
- Every file was checked:
  - 2560x1440 at 60/1, H.264, yuv420p, with BT.709 tags.
  - AAC audio, and the moov atom placed before the media data (faststart).
  - Video and audio streams the same length.
  - `.look.json` present.
- `previews/output_contact_sheet.jpg` shows one frame per video, with the drop scene as an inset.
- Open findings:
  - **Flashing over the limit in 9 videos** (`flash_over_s` in their `.look.json`).
    - The serious ones all use `kifs`, as main or drop scene: Nova Horizon 7.6 s, A World Awakening 4.2 s,
      Gold to Silver 3.9 s (at 5/s), Tidal Ascent 1.9 s and Skyward 1.8 s.
    - The marginal ones run at 3.5/s for 0.1 to 0.3 s: Beyond Gravity, Shadow & Light, Unanswered and
      Break The Sky. Most of them use `tunnel`.
    - Both scenes passed the scene QA on Break The Sky, so testing a scene on a single song with one
      palette and seed is not enough.
  - **Look-alike pairs.**
    - The scene bag and the palette bag are drawn independently, so the same scene and palette can come
      back together in a later cycle.
    - Before We Fall and Valkyrie Ascent are both gridrun + mandala in vapor. Aetheric Horizon and
      Shadow & Light are both eclipse in sunset.
  - **Proposed fix:**
    1. Calm `kifs` at the source, and `tunnel` a little.
    2. Make the picker skip a scene and palette pair that has already been used.
    3. Re-render the 9 flagged videos, keeping their looks, except Shadow & Light, which gets a new look.
    4. Re-render Valkyrie Ascent with a new look.

---

Earlier session (planning), kept for the record:

## Context

- User runs a NCS-style music channel (StaticTrapeze). Wants beautiful 1440p60 visualizer
  videos, ~20 visual variants, one main scene per song plus an optional drop scene, random
  per song, launched by double-clicking a script and picking songs.
- A separate agent (GLM) works in `%USERPROFILE%\Videos\StaticTrapeze Youtube` on its own
  `music_pipeline.py`. **Do not read its plan/script and never write in that folder.**
  It is only the read-only source of the 38 song `.mp4` files.
- This project lives in `%USERPROFILE%\Videos\StaticTrapeze Visualizer`. It is not its own
  git repository (the user's home folder is one, by accident of layout: do not commit there).
- User preference: **no subagents**. Do the work inline.

## State

| area | status |
|---|---|
| Audio analysis, GPU engine, post chain, encoder | Done and verified. Unchanged this session. |
| 20 scenes | Done. All reviewed on stills, in all 16 palettes, and measured over a whole song. Numbers in `PLAN.md` section 8. |
| Look-dev and QA tool (`stviz/preview.py`) | Done. New this session: `strip`, `matrix`, `qa`, `reel`. |
| Showreel for the user | `previews/showreel.mp4`: all 20 scenes, 9 s each, 1440p60, with audio. |
| Whole-song samples for the user | `previews/sample - *.mp4`: complete songs rendered through the reference pipeline at upload quality, with title card, drop scene and `.look.json`. This is what the finished tool produces. |
| Plan, scene guide, config, launcher, tests | Up to date with everything below. |
| Code still to write | `stviz/looks.py`, `overlay.py`, `pipeline.py`, `__main__.py` (`PLAN.md` section 6). |
| Proof the tests are passable | `reference/`: 6.1 to 6.3 and `parse_selection`, written literally from the plan. `reference\run_acceptance.py` prints `ALL PASSED`. Not wired in. |

Acceptance today (`tests\acceptance.py`): 1 and 2 PASS, 3 to 7 TODO (the modules do not exist).

## What this session changed, and why

1. **Reviewed the 8 unreviewed scenes** (aurora, ocean, clouds, orbit, tunnel, gridrun, kifs,
   cubes). All good on stills. All 20 are inside the frame budget.
2. **Built whole-song QA** because stills hid two real defects:
   - `nebula` flew through empty space for 19 % of a song and was *darker* in drops than
     outside them. Reworked: a corridor kept clear along the flight path, gas that never thins
     to nothing, dust lanes, faint clouds at infinity. Now 0 % empty, drops 2x brighter.
   - `tunnel` flashed the whole frame up to 5 times a second for a quarter of the song (ribs
     sweeping past the lens). Ribs now fade before they reach the lens, wall light is steady,
     rib spacing wider, flight a little slower. Worst second is now 1 flash.
   - `clouds` (lightning on every kick), `cubes` (towers popping up in one frame, roof-skimming
     camera) and `kifs` were over or on the limit; each is fixed at the source.
3. **Flashing is now a measured rule**: at most 3 flashes per second over a quarter of the
   picture (broadcast photosensitivity guideline). `preview qa` reports it. All 20 pass.
   - It is measured on "Break The Sky", the hardest-hitting of the 38 songs. "Sea of Glass",
     the look-dev song, turned out to be the gentlest; `aurora` and `ridgeline` passed on it
     and failed on the hard one. Both fixed, plus small margins on `clouds`, `kifs`, `ribbons`
     and the house bloom pump (`gl.HOUSE["bloom_kick"]` 0.20 to 0.14).
   - `clouds` could paint the whole cloud deck white for a single frame when a lightning cell
     sat under the camera (old look: `previews/strip_clouds_flash.png`). Lightning is now far
     away and small, and `qa` has a `jump` column that catches single-frame pops.
   - The pipeline spec (6.3) now runs the same check on every rendered video and records the
     result in the `.look.json`, since no test song covers every song x scene x palette x seed.
4. **Palette check**: every scene rendered in every palette (`previews/matrix_*.png`). No
   combination needed excluding, so the picker stays simple.
5. **Known nits closed**: mandala crown no longer clips the frame at drops (the piece pulls
   back). Title over bright corners (ink, ridgeline) is handled by a scrim in the title card
   spec instead of per-scene changes. Eclipse and scope on light palettes checked: fine.
6. **Plan fixes found by writing the reference**:
   - Title affinity must match at word starts ("low" was matching "Hal-low-een").
   - The affinity test was a coin flip (expected 50 hits, threshold 40); it now uses a title
     that matches one scene, and a second test covers the word-start rule.
   - Title card spec gained the scrim and was rendered for the first time
     (`previews/title_card.png`): the layout numbers hold up.
   - Menu spec gained console-encoding and pre-flight checks.

## Next steps, in order

1. **User watches `previews/showreel.mp4` and the `previews/sample - *.mp4` videos** and names
   any scene to cut or change. To cut one: rename its file to start with `_`. Nothing else
   needs touching. To keep a scene for drops only, set its `"roles"` to `["drop"]` (a
   candidate: `scope`, whose calm mode is the plainest main scene in the catalog).
2. Implement `PLAN.md` section 6 until `tests\acceptance.py` prints `ALL PASSED`. Fastest
   route: move the three reference modules into `stviz/`, put `parse_selection` into
   `stviz/__main__.py`, and write the rest of 6.4 (menu, progress, batch loop).
3. Manual checks in `PLAN.md` section 7 (draft render, one `high` render uploaded unlisted).

## Left as is, on purpose

- `blob` and `bokeh` are the darkest scenes (mean brightness 15 and 19 of 255): a small hero on
  a black stage. They read as intentional and pass every check. `blob` gained drifting dust
  for depth; anything more would be a taste change, not a fix.
- `ribbons` reaches exactly 3 flashes per second for one second of the hard song. Inside the
  limit, no margin.
- `blob` sometimes goes smooth over part of its surface in a drop (spikes follow the spectrum,
  and a quiet band leaves its patch bare): `previews/strip_blob_drop.png`, t = 58 and 73. It
  reads as the fluid breathing.
- `scope` in calm passages and `smoke` in calm passages are sparse. Their drop modes are strong.
- `cubes` at a drop turns the lower third pale when the bass towers rise. They now rise over
  about eight frames instead of one; it is inside every limit and it is the point of the scene.

## What is in `previews/`

| file | what |
|---|---|
| `showreel.mp4` | All 20 scenes, final shaders. |
| `sample - <song>.mp4` + `.look.json` | Whole songs through the reference pipeline. |
| `catalog_drop.png`, `catalog_calm.png` | Every scene at one moment: the visual baseline. |
| `sheet_0.png` to `sheet_3.png` | Every scene at calm, groove and drop. |
| `matrix_<scene>_drop.png` | Each scene in all 16 palettes. |
| `title_card.png` | The title card of section 6.2 over four scenes. |
| `strip_nebula*.png`, `strip_clouds_flash.png`, `strip_ridgeline_flash.png` | "Before" pictures of the defects fixed this session. |
| `strip_cubes_flash.png`, `strip_kifs_flash.png`, `strip_ribbons_flash.png`, `strip_blob_drop.png` | Consecutive frames at the moments `qa` pointed to. |
| `analysis/` | Analysis pictures of 9 songs (drop detection). |
| `old/` | Work-in-progress pictures from the first session. Stale: scenes have changed since. |

## Known wrinkle

Drop detection sits on thresholds, so a borderline section can differ between a 30 fps and a
60 fps analysis of the same song ("Break The Sky": three drops at 30 fps, two at 60). Uploads
are always analysed at 60 fps, so it only means a `draft` render may place the drop scene
differently. `analyze.py` was left alone.

## Open questions for the user

- Happy with the emblem as the centre image (cover art has burned-in title text)?
- Title card: intro only (default) or for the whole video?
- Keep trimming the ~7 s of padded silence at the end of songs (default yes)?

## Useful commands

```powershell
cd "$env:USERPROFILE\Videos\StaticTrapeze Visualizer"
$env:PYTHONPATH = (Get-Location).Path
.\.venv\Scripts\python.exe tests\acceptance.py
.\.venv\Scripts\python.exe -m stviz --songs "Sea of Glass" --quality draft
.\.venv\Scripts\python.exe -m stviz.preview qa --scenes tunnel,cubes --where 3
.\.venv\Scripts\python.exe -m stviz.preview strip nebula --step 12 --seed 0.81
.\.venv\Scripts\python.exe -m stviz.preview reel
```
