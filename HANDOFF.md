# Handoff

What WaveForm is, what is true now and where things are. Read this, then `CLAUDE.md` (the rules) and
`docs/WORKING_WITH_THE_OWNER.md` (how the owner works and what they like).

It is short on purpose: every session reads it whole. The story of every change (the owner's words, the measurements,
what was tried and did not work) is in `docs/HISTORY.md`: search it for the look or the part you are about to touch.
**When you hand over**, add a section at the top of `docs/HISTORY.md`, and change here only what the next session must
know. If this file goes past 150 lines, something in it belongs there.

## What this is

Songs in, 1440p60 videos out: each a "world" (a look) built round the song's album cover and driven by the music, with
everything decided offline from an analysis of the whole song. It was made for the owner's YouTube channel,
StaticTrapeze; since 2026-12-08 it is also WaveForm, a Windows app with an installer, signed updates and a public
repository, and other people use it.

- `ui\`: the app (Rust, eframe/egui). It starts the engine as child processes, `waveform-engine api <command>`, JSON
  lines both ways. `docs/UI_PLAN.md` section 3 is the contract: a change there is a change to `engine\cli\src\api.rs`.
- `engine\`: the engine (Rust; Python until 2026-12-21, `docs/RUST_PORT_PLAN.md`): `core` (the analysis, settings, looks),
  `image` (covers, text), `gpu` (OpenGL), `media` (ffmpeg), `cli` (`waveform-engine.exe`). `shaders\`: the looks (GLSL).
- `speech\`: `waveform-speech.exe`, which listens to a song to time its lyrics.
- `Make Videos.bat`, `waveform-engine make`: the older runner in a console, the same engine.

## Now (2026-12-23)

- **0.3.0.0** (2026-12-22): 23 things the owner chose from a review of the whole project; the list, with what was measured, is in
  `docs/HISTORY.md` ("What a review of the whole project turned up"). 0.2.0.0, the first with the Rust engine, went out the same morning. Neither has run on an NVIDIA
  or Intel card here.
- **On `main` since then, not released**: Saturn made anew, with the badge as the planet's face, and five new looks under Pick: Revolution, Heartwood and
  Volcano (begun by jaserand-1985 in their fork), Faultline and Pressure. The owner has seen drafts of the first four (2026-12-22) and had notes; all five, and an option that
  lays a song's badge on a look's own object, were made after that, the same night, and are **committed here but not pushed: the owner's OK is wanted first, for the push and for the
  release** ("commit and build, but wait for my OK for push/release"). The owner's notes on the High drafts of 2026-12-23 are worked in (Faultline is its first version again, moving
  smoothly, with the badge in the gap; Pressure is a long bar; Revolution's needle touches on the first sound; Volcano was made anew twice more, for scale, lightning and lava). **Revolution ("100% ready") and Pressure ("is good now")
  are approved: do not change them.** Volcano and Faultline went through a fourth round and a fifth (natural smoke, kicks as crowns of lava, bolts over flashes, the song readable in sea, town and rivers;
  lightning of two frames with a trail, veils for needles); High drafts called 5 were made. Then Volcano got the owner's new idea, a summit that breaks apart for good at every main drop (rock as solids, a lake of lava, slides),
  and light that leaves the edges of the picture alone on a kick (draft 6); a seventh: a burst by pressure from inside, stones that land or splash; and of that draft's notes what is here now, **which the owner has not seen in a draft yet**: rocks and sparks that
  fly by their weight and never go out in the air (measured: `dev volcano-check`), and smoke without a skin. The first eight sections of `docs/HISTORY.md` have their words and the numbers.
  `CHANGELOG.md` has it all under 0.3.0.1, the number `release.ps1` takes by itself.
- **The engine can now** (`docs/SCENES.md`, 1e to 1g): begin a video before its song, give a look a lens (points hide behind things by themselves, depth of field, points drawn as their way, fast surfaces
  filled in) and a simulation (water, thick liquids, cloth). Looks that do not ask for it are the same to the bit. No look uses the cloth yet.
- Work goes on in `main`. The branch `rust-engine` is retired (all of it is in `main`), and so are `rust-kintsugi` and `review-fixes`.
  `flat-looks` is ported, not merged: its two looks and its tool (`dev response`) are in `main` for the Rust engine.
- `ui\VERSION` is the version last released or about to be; `CHANGELOG.md` says what each brought. A release shows only its
  own version's entry: 0.1.0.75 never went out, and its notes are in 0.2.0.0's.
- **Looks.** Default: Emblem, v2, v3. "Fits each song" picks from all 23 others (since 2026-12-22 the ten newest too): Aurora, Blob,
  Bokeh, Clouds, Cubes, Eclipse, Gridrun, Mandala, Nebula, Ocean, Orbit, Saturn, Skyline, Glasswing (`default_v4`), Cymatics,
  Voltage, Magnetar, Mandala II, Aurora II, Gargantua (`periapsis`), Eclipse II, Astrolux, Kintsugi. Only by hand (Pick): Revolution,
  Heartwood, Faultline, Pressure, Volcano. In testing, not in the app: the eight circle looks (role `test`). Legacy: Ridgeline.
- **The engine is Rust.** It does what the Python one did, measured against it song by song (`docs/RUST_PORT_PLAN.md`,
  which also says which commit still holds both). Older notes name Python files: `docs/HISTORY.md`, "The engine is
  Rust", has a table of what each became.
- **Nothing of the owner's ships as a default.** `config.toml` here holds the channel's own: the drop lists by ear (also
  the drop finder's answer key), two pinned looks, the artist name, the songs folder. `build.ps1`
  (`Get-InstalledConfig`) takes them out of an installed copy's, and the build fails if any is left.

## Open

- The drop finder still misses or adds a few drops on the owner's songs: the list is in `docs/HISTORY.md`, "Audio
  timing". Soft drops it is not sure of are only suggested (about half of them are right).
- For the owner's eye and ear, none of it judged yet: how much the voice and the notes move the pictures (`[react] voice`), the ten newest
  looks' places on the mood map, the live preview's step with the sound on their machine, Saturn as it is now, the five looks above and the badge on the seven looks' objects.
- A look made of cloth: the engine has it, the theme is the owner's to say first.
- A title card shows empty boxes for letters its font lacks (Japanese, Korean, Chinese, emoji). The lyrics have
  fallback fonts (`engine\image\src\text.rs`). The owner, 2026-12-21: not now.
- Encoding on NVIDIA and Intel cards is unmeasured: `waveform-engine dev encoder-check <song>` measures any card.
- For the owner, once, when it fits: does lettering painted on a cover, which shows in the Default looks, bother them?
  Which Default is the default?

## How it fits together

- **A look** is one file, `shaders/scenes/<id>.glsl`, its settings as JSON in a leading `/* meta {...} */`
  (`docs/SCENES.md`). Roles: `main` (picked for songs by mood), `drop`, `circle` (the ring styles, `circle_*.glsl`),
  `optin` (Default's versions), `pick` (by hand only), `test`, `legacy`. A name starting with `_` is hidden. Ids never
  change: videos' sidecars name them. A look keeps a warm cover's colours, no pink or blue on a gold one: `coppered` in
  `shaders/lib/common.glsl`, and `warm_covers_keep_their_colours` (`engine\gpu\tests\scenes.rs`) draws every look on one.
- **Analysis** (`engine\core\src\analysis`), once a song at 60 ticks a second for every quality: `listen` (levels, the
  spectrum, the drum hits; kept in `.cache\analysis-rs\v<version>`), `drops` (the finder's, or the list by ear; its comments
  say what a drop is), `project` (both on a video's frames). The spectrum's bass bands are shared out by a longer window for
  the picture (`spectrum::bass_apart`); the finder reads them as it always did (`Heard::plain`). A change to what it
  computes: `CLAUDE.md`, Tools.
- **Engine** (`engine\gpu\src\engine.rs`; what the hits do to the picture is in `engine\core\src\motion.rs`): the ring layer, the world (which may mirror the ring), bloom, the grade, the cover or badge
  in the disc, the lyrics, the title. A look can also have solid geometry (`solid.rs` there and in `core`, `docs/SCENES.md` 1d), lay the
  badge on something of its own (`badge_print`, 1b), know the whole song and be flown through it by a plan (1c).
  `HOUSE` holds the reactions every look gets; `[react]` multiplies them. `u_big`
  says how big a moment is, and every kick reaction is times it.
- **Drops**: a main drop gets the one ring, a soft one only the flash. A list by ear (`user.json`, the app's Drops sheet)
  wins over the finder.
- **What carries the tune** (`engine\core\src\analysis\lead.rs`): the voice, the notes and the side a sound is on, for every look
  (`docs/SCENES.md` 1b). `[react] voice` multiplies it; `[react] stereo` is a switch, off (the owner).
- **Which look a song gets** (`engine\core\src\looks.rs`): by its mood on the scale of the user's own library (`mood.rs`), or the one asked for. A look has a seed (which variation of it)
  and a ring. The app gives each song a variation of its own, shows it, and renders that very one; Shuffle picks
  another (`views/looks.rs` `variation`, `looks::Picker::ring_for`). Kept beside each video (`.look.json`) and in `looks.json`.
- **Settings**: `config.toml` (by hand) <- `user.json` (the app, through `waveform-engine api`) <- a job's own.
- **Flashing**: every render is measured (`stats::flash_rate`), and `preview qa` measures a look before one.
- **Releases**: `release.ps1`, then GitHub Actions; see `CLAUDE.md`.

## Commands

From PowerShell, in this folder:

```powershell
.\build.ps1 -ExeOnly                                                # the app, its engine and its listener
cd engine; cargo test --release -- --include-ignored; cd ..         # the engine; a name after -- runs only those tests
cd ui; cargo test; cd ..                                            # the app; -- --ignored drives the real engine with it
$engine = ".\engine\target\release\waveform-engine.exe"
& $engine dev selftest
& $engine dev drop-score --songs <folder> --songs <folder> --labels <frozen.json> --compare <last.json>
& $engine dev moods <folder>                                          # each song's mood, and how often each look is chosen
& $engine dev response <look> --song <song file>                       # does the picture follow the music, or twitch
& $engine dev volcano-check <song file> --from 52 --to 60               # Volcano: does a stone or a spark go out in the air, jump, hang
& $engine preview still ocean --song <song file> --at drop --out x.png
& $engine preview strip mandala --song <song file> --at 52.6 --step 0.12 --n 8 --out x.png
& $engine preview qa --scenes cubes,eclipse --song <song file> --where 3
& $engine make --songs "Sea of Glass" --quality draft --keep-look   # a render: only when asked
```

`& $engine preview` and `& $engine make --help` list every command and option; `& $engine dev` the tools.

- `preview qa`'s numbers in the history are flash, over, dark, fog, jump, drop/x. Limits: flash 3, over 0; a jump over 15
  needs a look.
- The app's window as a picture: `WAVEFORM_SCREENSHOT=file.png`, with `WAVEFORM_SHEET`, `WAVEFORM_LOOK` and others
  (`ui\src\main.rs`). For a run with songs, copy the engine to a scratch folder with a `user.json` of its own.
- `previews\` (git-ignored) holds the study files of each look; `docs/HISTORY.md` says which.
- The owner's folders (songs, review copies): `private\FOLDERS.md` in the main project folder, git-ignored. Their names
  do not go into anything committed.
