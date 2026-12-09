# StaticTrapeze Visualizer

Turns each song into a 2560x1440 60 fps music-visualizer video for YouTube.

- Each song gets one of 13 scenes ("worlds"), picked to fit the song: calm or intense from the
  music, dark or bright from the album cover and the sound. Scenes used for the last few songs
  step aside, so back-to-back uploads differ.
- Every world is built around the song's album cover in a disc: the sun over the sea, the moon
  over the city, the face of the eclipse, the label of the record. Most worlds add a spectrum
  ring around it in one of 5 styles (bars, wave, dots, scope, spikes).
- The colours come from the cover.
## The app: WaveForm

**Install:** download `WaveForm-Setup.exe` from the latest release
(<https://github.com/rockenrooster/WaveForm/releases/latest>) and run it. It installs for your user only (no administrator
rights) into `%LOCALAPPDATA%\Programs\WaveForm`, with everything it needs: the engine, its own Python and its own ffmpeg.
Nothing else has to be installed. It checks for updates itself: when one is out, a banner offers Install now (it is
downloaded only then, its signature and hash are checked, WaveForm closes, installs it and opens again), and your
settings, looks, drops and videos stay.

One window: pick songs on the left, a look in the middle (Fits each song, Default, or Pick one), press Render on the
right and watch it; the quality and the videos folder are there too. Add to the queue keeps each song with the
look and settings chosen for it, so you can set up the next song while one is made. Drop songs or a folder on the
window to add them to the list: they are only read where they are. **Settings** (top right) holds the rest (how
strongly the picture reacts, the default look, fades, folders); changes are saved at once. Videos go to `Videos\WaveForm` until you pick
another folder there (a development copy uses `output\` in this folder). **Drops** (top right) shows one song on a
timeline: place its main drops (the ring and the flash) and soft drops (the flash only) by hand, listen round each one,
or switch drops off for that song; they are used from the next render on.

From this folder (a development copy): `.\build.ps1 -ExeOnly` builds `WaveForm.exe` here, beside the engine, and it uses
`.venv`. `.\build.ps1` also builds the installer; `.\release.ps1` publishes a release (see `CLAUDE.md`).

## Use

1. Double-click **`Make Videos.bat`**. The first run sets up Python packages (one minute).
2. Type which songs: `3`, `1,4,7-9`, `a` (all) or `n` (only songs without a video yet).
   If some already have a video you are asked once: skip them, re-render with a new look, or
   re-render keeping their look.
3. Videos land in `output/`, named like the song, next to a `.look.json` that records which
   scene, ring, colours and seed were used. A 3-minute song takes about 4 to 7 minutes at `high`.
   The PC is kept awake during a batch; Ctrl+C stops cleanly.

Settings are in `config.toml`:

- Songs folder, quality and title.
- `circle`: the spectrum ring on or off (the cover is always shown).
- `title_pairing`: off by default. On, a title word picks its scene ("Sea ..." gets the ocean).
- `[look.pin]`: always this scene for this song (Aurora Pulse = cubes).
- `palette_source`: colours from the cover, or the 16 palettes in `palettes.json` in rotation.
- `drop_scene_chance`: 0 means one scene per song. Above 0, a second scene takes over at drops.

- `[timing] drops = false` (or `--no-drops`): no drop finding at all. No ring, no flash, no build-up; kicks
  still show.
- `[react]`: how strongly the picture answers the music, as multipliers: `camera` (the zoom on kicks and
  drops), `kick_light` (how much brighter a kick makes the picture), `flash` (the flash when a drop lands).

Settings are read in this order, later ones winning: `config.toml`, then `user.json` (written by the desktop
app), then what one run asks for.

Re-rendering with "keep their look" keeps the scene and seed, and applies the current settings to
everything else.
For a quick look check set `quality = "draft"` (720p30, about 30 seconds per song).

From a terminal, without the menu:

```powershell
.\.venv\Scripts\python.exe -m stviz --new                       # every song without a video
.\.venv\Scripts\python.exe -m stviz --songs "Sea of Glass,Unseen" --quality draft
.\.venv\Scripts\python.exe -m stviz --songs "Unseen" --force    # re-render with a new look
.\.venv\Scripts\python.exe -m stviz --songs "Unseen" --look default     # the channel look: emblem, bars, the cover behind
.\.venv\Scripts\python.exe -m stviz --all --look ocean                  # one visual for every song
```

Double-clicking `Make Videos.bat` (or `python -m stviz` with nothing after it) asks four things, one at a
time, with Enter for the usual answer: which songs, which look, what to do with songs that already have a
video, and the quality. Then it shows what it will do and waits for Enter. The parameters above are for
automation only.

**Which look a song gets** (the runner's second question; `--look` from a terminal), for one song or many:

- `random`: each song gets the visual that fits it. This is what happens when you choose nothing.
- `default` (`d`): the channel's own look. The StaticTrapeze emblem in the middle, the spectrum as bars round
  it, the song's cover as a soft backdrop. `config.toml [look] emblem_colors` decides whether the emblem
  takes each cover's colours (`cover`, the default) or keeps its own cyan and violet (`emblem`).
- `default_v2` (`d2`): the same with the ring of fine spikes instead of the bars.
- `default_v3` (`d3`): the classic round visualizer: a smooth filled outline with layers of colour behind it,
  a field of dots streaming out, the cover far out of focus behind.
- a visual by name (`ocean`, `eclipse`, `blob`, ...): that one for every song picked. `ridgeline` is a legacy
  visual: kept, never picked by the program, there when you name it.

With `default` or a name, songs that already have a video are made again with that look.

## For a program: the engine as JSON

`python -m stviz.api info | render | still | covers | settings` is the same engine with JSON in and JSON lines
out: the songs and visuals, a render with live progress, single pictures, the settings. It is what the desktop
app drives. `stviz/api.py` documents it; `docs/UI_PLAN.md` is the plan for the app; `tests\api_test.py` tests it.

## Look at the scenes now

Open **`previews/review/plan_1.jpg`** to **`plan_3.jpg`**: every song in the look planned for it
(scene, ring, cover, colours). `previews/review/<scene>.jpg` shows one scene at calm, groove and
drop and on other songs. Everything else in `previews/` (circle_preview, showreel, sheets) is from
before round 2 and stale.

To drop a scene, rename its file in `shaders/scenes/` so the name starts with `_`.

```powershell
$env:PYTHONPATH = (Get-Location).Path
.\.venv\Scripts\python.exe tools\plan_sheet.py                            # previews/review/plan_*.jpg
.\.venv\Scripts\python.exe -m stviz.preview review ocean                  # one scene, 6 moments and songs
.\.venv\Scripts\python.exe -m stviz.preview still ocean --at drop --song "Unseen"
.\.venv\Scripts\python.exe -m stviz.preview clip ocean --start 30 --dur 20    # 1440p60 clip with audio
```
## Files

| path | what |
|---|---|
| `docs/ART_DIRECTION.md` | The art brief: the disc system, the scenes, every note of the owner's. Wins where other docs differ. |
| `HANDOFF.md` | Current state, what is next, the looks, commands. Start here. |
| `docs/UI_PLAN.md` | The plan for the desktop app (Rust), with its design and the engine contract. |
| `ui/` | The desktop app (Rust, eframe/egui): `src/main.rs` the window, `engine.rs` the engine as a child process, `views/` the parts, `update/` signed updates. |
| `build.ps1`, `release.ps1`, `installer/`, `.github/workflows/` | Build, installer (Inno Setup), releases. |
| `docs/WORKING_WITH_THE_OWNER.md` | How the owner works and what they like, in their words. |
| `PLAN.md` | Original implementation plan and architecture. |
| `docs/SCENES.md` | How to write a scene: contract, disc and ring, rules, workflow. |
| `shaders/scenes/*.glsl` | The 18 scenes and the ring styles (`circle_*`, including `circle_none`), one file each. Metadata is in the header comment: `mood`, `disc`, `rings`, `ring_fx`, `affinity`. Files starting with `_` are retired and never picked. |
| `shaders/lib/common.glsl`, `shaders/post/` | Shared shader library, bloom and final grade. |
| `palettes.json` | 16 colour palettes. Add one by adding a line. |
| `stviz/` | Python: menu (`__main__`), per-song render (`pipeline`), look picker (`looks`), song mood for fitting scenes to songs (`mood`), title card (`overlay`), album cover sprite and cover colours (`cover`), audio analysis, GPU engine, encoder, preview tool. |
| `tools/` | `plan_looks.py` and `replan_looks.py` plan every song's look into its sidecar. `verify_batch.py` checks every video and builds a contact sheet. `plan_sheet.py` shows every song in its planned look; `circle_sheet.py` is the older one-scene-per-tile preview. |
| `tests/acceptance.py` | What "finished" means, as runnable checks. Prints `ALL PASSED`. |
| `tests/api_test.py` | The JSON interface, driven as the app drives it. Prints `API OK`. |
| `user.json` | The app's settings, when there are any. Written through `stviz.api settings` only. |
| `looks.json` | Every rendered song's look, a second copy of the sidecars in `output/`. |
| `state.json` | The shuffle bags (scenes and palettes not used yet). Delete it to start the rotation over. |
| `output/` | Finished videos, their `.look.json`, and `_errors.log` if a song failed. |
| `previews/` | Showreel, contact sheets, palette sheets, test clips. |
