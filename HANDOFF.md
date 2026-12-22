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

- `ui\`: the app (Rust, eframe/egui). It starts the engine as child processes, `python -m stviz.api <command>`, JSON
  lines both ways. `docs/UI_PLAN.md` section 3 is the contract: a change there is a change to `stviz/api.py`.
- `stviz\`: the engine (Python, numpy, moderngl). `shaders\`: the looks (GLSL).
- `Make Videos.bat`, `python -m stviz`: the older runner in a console, the same engine.

## Now (2026-12-21)

- **Kintsugi is approved, its release on hold.** The owner, 2026-12-21: "looks good enough for release / but not yet". Its
  commits are on `main`, not pushed: do not push `main` or run `release.ps1` here until they say so. Something else that
  must go out first is released from a worktree of `origin/main` with only that change (the review of 2026-12-21 is on the
  branch `review-fixes` for that, and in `main` too). When they say go: `docs/HISTORY.md`, "Kintsugi", and then take this
  note out.
- `ui\VERSION` is the version last released or about to be; `CHANGELOG.md` says what each brought.
- **Looks.** Default: Emblem, v2, v3. Worlds ("Fits each song" picks from them): Aurora, Blob, Bokeh, Clouds, Cubes,
  Eclipse, Gridrun, Mandala, Nebula, Ocean, Orbit, Saturn, Skyline. Under Pick only, until the owner moves them:
  Glasswing (`default_v4`), Cymatics, Voltage, Magnetar, Mandala II, Aurora II, Gargantua (`periapsis`), Eclipse II,
  Astrolux, Kintsugi. In testing, not in the app: the eight circle looks (role `test`). Legacy: Ridgeline.
- **The engine is being ported to Rust** on the branch `rust-engine` (its own worktree beside this folder; the plan is
  `docs/RUST_PORT_PLAN.md` there). It must do exactly what `stviz\` does, so a change to `stviz\` here is a change to
  port there: say in the commit message what changed in the engine.
- **Nothing of the owner's ships as a default.** `config.toml` here holds the channel's own: the drop lists by ear (also
  the drop finder's answer key), two pinned looks, the artist name, the songs folder. `build.ps1`
  (`Get-InstalledConfig`) takes them out of an installed copy's, and the build fails if any is left.

## Open

- The drop finder still misses or adds a few drops on the owner's songs: the list is in `docs/HISTORY.md`, "Audio
  timing". Soft drops on songs it was not tuned on are not validated.
- A title card shows empty boxes for letters its font lacks (Japanese, Korean, Chinese, emoji). The lyrics have
  fallback fonts (`stviz/text.py`). The owner, 2026-12-21: not now.
- Magnetar and Mandala II turn a gold cover's light pink as Glasswing did, Astrolux turns all of it rose, Cymatics a little
  of it plum; the other looks keep it gold (all 25 seen on one gold cover, 2026-12-21). Only Glasswing was asked for and
  changed; acceptance "5n" is the check to copy.
- Encoding on NVIDIA and Intel cards is unmeasured: `python tools\encoder_check.py <song>` measures any card.
- A change to `stviz/voltage.py` alone does not redraw the app's stills (their key has the shader's date): touch the shader.
- For the owner, once, when it fits: does lettering painted on a cover, which shows in the Default looks, bother them?
  Which Default is the default?

## How it fits together

- **A look** is one file, `shaders/scenes/<id>.glsl`, its settings as JSON in a leading `/* meta {...} */`
  (`docs/SCENES.md`). Roles: `main` (picked for songs by mood), `drop`, `circle` (the ring styles, `circle_*.glsl`),
  `optin` (Default's versions), `pick` (by hand only), `test`, `legacy`. A name starting with `_` is hidden. Ids never
  change: videos' sidecars name them.
- **Analysis** (`stviz/analyze.py`), once a song at 60 ticks a second for every quality: `listen` (levels, the spectrum,
  the drum hits; kept in `.cache\analysis\v<version>`), `drop_part` (the drops: the finder's, or the list by ear), `project`
  (both on a video's frames). The spectrum's bass bands are shared out by a longer window for the picture
  (`_bass_apart`); the finder reads them as it always did (`Heard.plain`). A change to what it computes: `CLAUDE.md`, Tools.
- **Engine** (`stviz/gl.py`): the ring layer, the world (which may mirror the ring), bloom, the grade, the cover or badge
  in the disc, the lyrics, the title. A look can also have solid geometry (`gl.Solid`, `docs/SCENES.md` 1d). `HOUSE` holds the reactions every look gets; `[react]` multiplies them. `u_big`
  says how big a moment is, and every kick reaction is times it.
- **Drops**: a main drop gets the one ring, a soft one only the flash. A list by ear (`user.json`, the app's Drops sheet)
  wins over the finder.
- **Which look a song gets** (`stviz/looks.py`): by its mood, or the one asked for. A look has a seed (which variation of it)
  and a ring. The app gives each song a variation of its own, shows it, and renders that very one; Shuffle picks
  another (`views/looks.rs` `variation`, `looks.ring_for`). Kept beside each video (`.look.json`) and in `looks.json`.
- **Settings**: `config.toml` (by hand) <- `user.json` (the app, through `stviz.api`) <- a job's own.
- **Flashing**: every render is measured (`preview.flash_rate`), and `preview qa` measures a look before one.
- **Releases**: `release.ps1`, then GitHub Actions; see `CLAUDE.md`.

## Commands

From PowerShell, in this folder:

```powershell
$env:PYTHONPATH = (Get-Location).Path
.\.venv\Scripts\python.exe tests\acceptance.py                      # the engine; add part numbers to run only those
.\.venv\Scripts\python.exe tests\api_test.py                        # the engine as the app drives it
cd ui; cargo test; cd ..                                            # the app; -- --ignored renders two short synthetic songs
.\.venv\Scripts\python.exe -m stviz.analyze --selftest
.\.venv\Scripts\python.exe tools\drop_score.py --songs <folder> --songs <folder> --labels <frozen.json> --compare <last.json>
.\.venv\Scripts\python.exe -m stviz.preview still ocean --song <song file> --at drop --out x.png
.\.venv\Scripts\python.exe -m stviz.preview strip mandala --song <song file> --at 52.6 --step 0.12 --n 8 --out x.png
.\.venv\Scripts\python.exe -m stviz.preview qa --scenes cubes,eclipse --song <song file> --where 3
.\.venv\Scripts\python.exe -m stviz --songs "Sea of Glass" --quality draft --keep-look       # a render: only when asked
```

- `preview qa`'s numbers in the history are flash, over, dark, fog, jump, drop/x. Limits: flash 3, over 0; a jump over 15
  needs a look.
- The app's window as a picture: `WAVEFORM_SCREENSHOT=file.png`, with `WAVEFORM_SHEET`, `WAVEFORM_LOOK` and others
  (`ui\src\main.rs`). For a run with songs, copy the engine to a scratch folder with a `user.json` of its own.
- `previews\` (git-ignored) holds the study files of each look; `docs/HISTORY.md` says which.
- The owner's folders (songs, review copies): `private\FOLDERS.md` in the main project folder, git-ignored. Their names
  do not go into anything committed.
