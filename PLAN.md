# StaticTrapeze Visualizer: implementation plan

> `docs/ART_DIRECTION.md` supersedes this file wherever they differ (one scene per song, the disc system, 18 world scenes, picker).

Hand-off document for the implementation agent. Read this file, then `docs/SCENES.md`.

## 1. Goal

Double-click `Make Videos.bat`, pick songs (one, several, all), get one YouTube-ready
2560x1440 60 fps video per song. Each video gets one main visual for the whole song and,
when the song has drops, a second visual that takes over at each drop. Scene, palette and
seed are random per song, drawn so that consecutive songs never look alike.

Songs live in `%USERPROFILE%\Videos\StaticTrapeze Youtube` (38 `.mp4` files: AAC audio plus
a static square cover). **That folder is read-only for this project.** Another agent works
there. Never write, rename or delete anything in it, and do not read its `.py` / `.md` files.

## 2. Where the project stands

The hard and risky parts are finished and verified on this machine (Windows 11, Ryzen 9
5950X, Radeon RX 9070 XT, Python 3.14 venv in `.venv`, ffmpeg 8.0.1 on PATH).

| piece | file | status |
|---|---|---|
| Audio analysis | `stviz/analyze.py` | Done. Self-test passes. Checked against 9 real songs. |
| GPU engine | `stviz/gl.py` | Done. `Engine.frame()` is the whole per-frame API. |
| Shader library and post chain | `shaders/lib/common.glsl`, `shaders/post/*.glsl` | Done. |
| 20 scenes | `shaders/scenes/*.glsl` | Done. Each reviewed on stills, in all 16 palettes, and measured over a whole song (section 8). |
| 16 palettes | `palettes.json` | Done. Every scene works in every palette (`previews/matrix_*.png`). |
| Encoder | `stviz/encode.py` | Done. Output verified with ffprobe. |
| Look-dev and QA tool, reference render loop | `stviz/preview.py` | Done. `clip()` is the pipeline in miniature; `qa` is the art gate. |
| Badge | `assets/badge.png` (WaveForm's; one's own in Settings) | Done. The channel's emblem is no longer in the repository. |
| Settings, launcher, deps | `config.toml`, `Make Videos.bat`, `requirements.txt` | Done. |
| Acceptance tests | `tests/acceptance.py` | All 7 sections pass: `ALL PASSED`. |
| Look picker | `stviz/looks.py` | Done (section 6.1). |
| Title card | `stviz/overlay.py` | Done (section 6.2). |
| Per-song pipeline | `stviz/pipeline.py` | Done (section 6.3). |
| Menu / CLI | `stviz/__main__.py` | Done (section 6.4). |

**Implementation is complete.** The reference modules that proved the tests passable were
moved into `stviz/` and `reference/` was removed. One change outside section 6: `encode.py`
starts ffmpeg in its own process group, so Ctrl+C reaches only Python, which then kills
ffmpeg and deletes the partial file (otherwise ffmpeg could die first and the batch would
treat the interrupt as an ordinary encoder error and carry on).

## 3. Architecture

```
song.mp4 ──ffmpeg──▶ PCM ──analyze──▶ Features (one row per video frame)
                                         │  spectrum[128], waveform, bass/mid/high, kick/hit impulses,
                                         │  energy, flow, drop sections, build ramp, impact
                                         ▼
looks.choose() ──▶ Look{main, drop, palette, seed}
                                         ▼
for every frame i:                                                     stviz/gl.py
   Engine.frame(features, i, main, drop, mix[i], pal, seed, fade, overlay)
        scene shader(s)  ── 4 jittered sub-frames, additive ──▶ HDR float16
        bloom pyramid (6 levels)  ──▶ composite: lens, ACES tone map, grade, grain,
        title overlay, dither  ──▶ RGB8, top row first
                                         ▼
                              ffmpeg stdin (rawvideo) + original audio (stream copy)
                                         ▼
                                output/<song>.mp4   +   <song>.look.json
```

One analysis frame is one video frame, so there is nothing to resample and audio and video
cannot drift. Rendering is offline, which buys three things a live visualizer cannot have:
4x supersampling with motion blur, analysis that looks ahead (the picture tightens *before* a
drop), and zero latency on hits.

### Module contracts

```python
# stviz/analyze.py  (done)
analyze(path, fps=60, trim=True) -> Features
Features: fps, n (frames), duration (s), spec [n,128], s {name: [n]}, drops [(start_s, end_s)]
          .scalars(i) -> dict      .spec_slab(i) -> uint8 [256,128]      .wave(i) -> float32 [1024,2]
drop_mix(features, share=0.35) -> [n] float32      # 0 = main scene on screen, 1 = drop scene
synth_song() -> PCM                                 # deterministic test song, no files needed

# stviz/gl.py  (done)
manifest() -> {scene_id: meta}          palettes() -> {name: [5,3] float32 linear rgb}
Engine(width, height, samples=4)
  .load(scene_id) -> Scene              # Scene.feedback (bool), Scene.reset()
  .set_art(pil_image)                   # centre image for scenes with an art slot
  .set_overlay(pil_rgba_premultiplied)  # title card, frame sized
  .frame(f, i, a, b=None, mix=0.0, *, pal, seed, fade=1.0, overlay=0.0) -> bytes   # w*h*3, RGB
  .close()

# stviz/encode.py  (done)
open_encoder(out, w, h, fps, audio, duration, start=0.0, crf=16, preset="medium") -> Popen

# stviz/preview.py  (done; the three functions the pipeline borrows)
thumb(frame_bytes, w, h) -> uint8 [90, 160, 3]      luminance_cells(thumb) -> float32 [144]
flash_rate(lum [n, 144], fps) -> [n]                # wide flashes in the second starting at each frame
_art(song_path, cover=False) -> PIL image           # emblem, or the song's first video frame
```

Per-frame feature names (`analyze.SCALARS`), each 0..1 unless noted, each also a shader uniform `u_<name>`:

| name | meaning |
|---|---|
| `bass` `mid` `high` | smooth band envelopes (30-150 Hz, 250-2000 Hz, 4-16 kHz) |
| `level` | overall loudness, fast |
| `energy` | section intensity, slow (~1 s): loudness + bass + how hard the drums hit |
| `kick` `hit` | impulses that peak on the exact frame of a low / high onset, then decay |
| `kick_acc` `hit_acc` | onset counters that ease upward (unbounded, monotonic) |
| `flow` | integral of 0.4..1.6 x speed: "musical time" for travel (unbounded, monotonic) |
| `drop` | 1 inside a drop section |
| `build` | ramps 0 to 1 over up to 8 s before a drop, snaps to 0 on impact |
| `impact` | 1 on the first frame of a drop, 0.5 s decay |

## 4. Decisions already made (do not relitigate)

1. **GPU fragment shaders through moderngl, rendered offline.** Measured at 2560x1440 with 4
   sub-samples: see the table in section 8. A 3-minute song renders in 2 to 10 minutes.
2. **A scene is one `.glsl` file with its metadata in a leading comment.** No registry.
3. **Scenes output linear HDR; one shared post chain finishes every scene.** Bloom, tone map,
   lens, grain and the "house" reactions (kick zoom-punch, impact flash, build-up dimming)
   live in `gl.py` / `composite.glsl`. That is why 20 scenes read as one channel.
4. **Analysis is numpy only and is not cached.** It takes about 3 s per song. A cache would
   save nothing and add invalidation bugs.
5. **No tempo or beat grid.** These songs have a low-band onset on most 8th notes and
   inter-onset intervals do not settle on one period; a grid would be wrong half the time.
   Onset impulses and eased onset counters give tight sync without one.
6. **A "drop" is the top tier of intensity segments, not "the loud part".** These songs are
   loud about 65 % of the time. `_find_drops` segments the song at intensity steps and keeps
   segments within 0.15 of the most intense one. `drop_mix` then shows the drop scene only for
   the opening of each drop (at most `drop_scene_share` of the song) so the main scene stays
   the main scene. Verified by eye on analysis pictures of 9 songs (`previews/analysis/`).
7. **libx264, CRF 16, preset medium, closed GOP fps/2, yuv420p, BT.709 limited.** About
   53 fps on this CPU and 20-25 Mbit/s for typical scenes. Colour tags are set with a
   `setparams` filter: on ffmpeg 7+ the `-color_trc` / `-color_primaries` output options alone
   leave the stream tagged "unknown" (verified). AMF hardware encoders were measured at ~85 fps
   and rejected: x264 is not the bottleneck often enough to justify a second code path.
8. **Audio is stream-copied** when the source is AAC (all 38 songs): no second lossy pass.
9. **Trailing silence is trimmed.** The old pipeline padded songs to 3:01 so square videos
   would not be classified as Shorts. 16:9 videos are never Shorts, so the pad (about 7 s of
   silence on many songs) is cut: the video ends 2 s after the last audible sound.
10. **The emblem is the default centre image.** The cover art has the song title painted in a
    corner and a circular crop cuts it in half. `center_image = "cover"` stays available.
11. **Variety comes from a shuffle bag, not from pure chance.** No main scene repeats until
    all have been used; same for palettes. Song titles nudge the choice (`affinity`), so
    "Sea of Glass" tends to get water and "Aurora Pulse" tends to get the aurora.
12. **Three dependencies: moderngl, numpy, pillow.** Plus ffmpeg and ffprobe on PATH.
13. **Flashing is measured, not judged by eye.** `preview qa` renders a whole song per scene
    and applies the broadcast photosensitivity guideline (ITU-R BT.1702 / Ofcom / WCAG 2.3.1):
    at most 3 flashes per second over more than a quarter of the picture. These songs have a
    low-band onset 4 to 6 times a second, so a scene whose whole frame follows the kick is a
    strobe. Every scene passes (section 8) and has to keep passing. A pulse on a thin line or a
    small object is free, and so is a pulse that travels across the frame.
    It is measured on "Break The Sky", the song with the most strong kicks per second of the
    38 (`stress_song` in `config.toml`). "Sea of Glass", the look-dev song, is the gentlest of
    them: two scenes that passed on it failed on the hard one (`aurora`, `ridgeline`) and three
    more sat exactly on the limit. The same check then runs on every rendered video (section
    6.3, step 6), because no test song covers every combination. The house bloom pump was
    lowered from 0.20 to 0.14 for the same reason.
14. **No scene x palette compatibility table.** All 320 combinations were rendered and looked
    at; none needed excluding. The picker draws the palette independently of the scene.
15. **Scenes guarantee their own composition.** A scene may not depend on where a noise field
    happens to put things (the first nebula flew through empty space for 20 % of a song).
    `preview qa` catches it as `dark%`.

## 5. Rules for the implementation agent

- Work only inside this folder. The songs folder is read-only (section 1).
- Do not edit shaders, `analyze.py`, `gl.py`, `encode.py` or `palettes.json` to "improve" them.
  If something there is actually broken, fix the smallest thing, then re-run
  `python tests/acceptance.py` and `python -m stviz.preview sheet` and compare the sheets with
  `previews/catalog_*.png`. After any shader edit also run
  `python -m stviz.preview qa --scenes <id>` and compare with the table in section 8:
  `over%` and `dark%` must stay 0.
- No new dependencies, no GUI framework, no threads, no async, no caches, no plugin system.
- Run everything from the project root with the venv interpreter:
  `.\.venv\Scripts\python.exe -m stviz ...`
- Pass file paths to subprocess as list items, never through a shell: titles contain `&`,
  parentheses and spaces ("Shadow & Light", "Unseen (Halloween Edition)").
- Done means `python tests/acceptance.py` prints `ALL PASSED` and the manual checks in
  section 7 are ticked.

## 6. Remaining work

### 6.1 `stviz/looks.py`: choose a look (about 70 lines)

```python
@dataclass
class Look:
    main: str            # scene id
    drop: str | None     # scene id or None
    palette: str
    seed: float          # 0..1, 4 decimals

def choose(title: str, has_drops: bool, cfg: dict, state: dict, rng: random.Random) -> Look
def load_state(path) -> dict          # {} when the file is missing or unreadable
def save_state(path, state) -> None
```

`state` is `{"scenes": [...], "palettes": [...]}`: the ids still in each shuffle bag.
`choose` mutates it; the caller saves it to `state.json` in the project root after each song.

1. Candidates for main: scenes from `gl.manifest()` whose `roles` contain `"main"`, filtered by
   `cfg["look"]["scenes"]` when that list is not empty.
2. Bag = `state["scenes"]` intersected with the candidates. Empty: refill with all candidates.
3. Weight of a scene = 4.0 if any of its `affinity` words matches the title, else 1.0. A word
   matches when it appears in `title.lower()` **at the start of a word**:
   `re.search(r"\b" + re.escape(word), title.lower())`. So "aether" matches "Aetheria" and
   "break" matches "Gravity Breaks", but "low" does not match "Unseen (Halloween Edition)"
   (a plain substring test sends the Halloween song into orbit). Pick with `rng.choices`,
   remove it from the bag.
4. Palette: same bag logic on `state["palettes"]` over `gl.palettes()` keys (filtered by
   `cfg["look"]["palettes"]`), uniform weights.
5. Drop scene: only if `has_drops and rng.random() < cfg["look"]["drop_scene_chance"]`.
   Candidates: `"drop"` in `roles`, `id != main`, `energy >= main.energy`,
   `family != main.family`, and inside the scene whitelist if one is set. None left: `drop = None`.
   Affinity weights apply here too. The drop scene does not consume the bag.
   Today that leaves 5 to 10 candidates for 17 of the main scenes and none for `blob`, `kifs`
   and `tunnel` (energy 3, all in the geometry family). That is intended: those three carry a
   drop on their own. Do not loosen the rule to give them a partner.
6. `seed = round(rng.random(), 4)`.

### 6.2 `stviz/overlay.py`: title card (about 50 lines)

```python
def title_card(w: int, h: int, title: str, artist: str, font_path: str = "") -> PIL.Image.Image
def title_alpha(t: float, duration: float, mode: str) -> float
```

- RGBA, exactly `(w, h)`, **premultiplied alpha**, transparent except the bottom-left block.
- Layout, all relative to the frame so 720p and 1440p match: left margin 4.5 % of width, block
  bottom at 91 % of height. Title: white, size 4.4 % of height. Under it a 2 px-at-1440p rule,
  width 7 % of frame width, white at 60 %. Under that the artist in upper case, size 1.9 % of
  height, letter-spaced by 0.25 em, white at 70 %. Soft shadow behind everything: the text
  mask blurred by 0.6 % of height, black at 55 %, so it stays readable over bright scenes.
- Scrim, under the shadow: a soft black wash over the corner. Most scenes keep that corner
  dark, but `ink` and `ridgeline` put light there (title-zone brightness 76 and 93 of 255 in
  section 8) and no shadow saves white text on that. `alpha = 0.42 * sx * sy` with
  `sx = 1 - smoothstep(0.10 w, 0.62 w, x)` and `sy = smoothstep(0.74 h, 0.96 h, y)` (y down):
  full strength bottom-left, exactly 0 from 62 % of the width and above 74 % of the height.
  Its colour is black, so in premultiplied form it is alpha only.
- Compose the three layers (scrim, shadow, text) with "over" in premultiplied space
  (`out = top + bottom * (1 - top.a)`); numpy on float arrays is the easy way.
- Font: `font_path` if set, else `C:\Windows\Fonts\bahnschrift.ttf`, else
  `ImageFont.load_default(size)`. Shrink the title size until it fits in 60 % of the width.
- `title_alpha`: `"off"` is 0. `"intro"`: 0 until 1.0 s, smoothstep up to 1 at 2.2 s, hold,
  smoothstep down from 8.0 s to 0 at 9.5 s. `"always"`: same rise, then 1 (the global fade-out
  takes it down at the end).

### 6.3 `stviz/pipeline.py`: one song, start to finish (about 90 lines)

```python
def prepare(song: Path, cfg: dict) -> Features
def render_song(song: Path, out: Path, cfg: dict, f: Features, look: Look, progress=None) -> dict
```

Two steps so the caller can choose the look *after* analysis (the choice depends on whether
the song has drops) without analysing twice. `stviz/preview.py: clip()` already is this loop.
Add to it:

1. `prepare`: `q = cfg["quality"][cfg["video"]["quality"]]`;
   `return analyze(str(song), q["fps"], trim=cfg["timing"]["trim_silence"])`.
2. `eng = Engine(q["width"], q["height"], q["samples"])`. Art: the badge (`assets/badge.png` or one's own), or the
   song's first video frame when `center_image == "cover"` (see `preview._art`). If
   `cfg["title"]["show"] != "off"`: `eng.set_overlay(title_card(...))` with `song.stem` as title.
3. `a = eng.load(look.main)`, `b = eng.load(look.drop) if look.drop else None`,
   `mix = drop_mix(f, cfg["look"]["drop_scene_share"]) if b else zeros`.
4. Encode to `out.with_suffix(".part.mp4")` with `duration=f.duration`, crf and preset from cfg.
5. Per frame `i`, `t = i / fps`:
   - `fade = smoothstep(0, fade_in, t) * smoothstep(0, fade_out, f.duration - t)`
     (a fade length of 0 means no fade: guard the division)
   - `frame = eng.frame(f, i, a, b, mix[i], pal=pal, seed=look.seed, fade=fade,
     overlay=title_alpha(t, f.duration, mode))`, then `enc.stdin.write(frame)`
   - `lum[i] = luminance_cells(thumb(frame, w, h))` (both from `stviz.preview`; `lum` is
     `np.empty((f.n, 144), np.float32)`). About 0.3 ms per frame.
   - `progress(i + 1, f.n)` if given
6. `enc.stdin.close()`; non-zero `enc.wait()` raises. Then the flash check on what was actually
   rendered: `fl = flash_rate(lum, f.fps)`; `flash = fl.max()` is the worst second,
   `flash_over_s = (fl > 3).sum() / f.fps` the seconds above the limit (decision 13). The scenes
   were tuned on two songs, one seed and one palette each; this covers every other combination
   without anyone having to watch for it.
7. `os.replace(part, out)` and write `out.with_suffix(".look.json")`:
   `{"main": "halo", "drop": "smoke", "palette": "static", "seed": 0.5, "drops": [[48.0, 96.0]],
   "duration": 176.4, "quality": "high", "flash": 2.0, "flash_over_s": 0.0}`.
8. `finally`: kill ffmpeg if still running, delete the `.part` file if it exists, `eng.close()`.
   A `BrokenPipeError` on write means ffmpeg died: raise a clear error instead.
9. Return `{"frames": f.n, "seconds": elapsed, "fps": f.n / elapsed, "drops": len(f.drops),
   "flash": flash, "flash_over_s": flash_over_s}`.

### 6.4 `stviz/__main__.py`: menu and CLI (about 110 lines)

```
python -m stviz                         interactive menu (what the .bat runs)
python -m stviz --all | --new | --songs "Sea of Glass,Unseen"
                [--quality draft|standard|high] [--force] [--keep-look]
```

```python
def parse_selection(text: str, n: int) -> list[int]    # "1,4,7-9" -> [0,3,6,7,8] (sorted, unique,
                                                       # 0-based); "a" -> all; ValueError otherwise
```

The module must be importable without starting the menu (`if __name__ == "__main__": main()`):
the tests import `parse_selection` from it.

Menu:

```
StaticTrapeze Visualizer
Songs:   %USERPROFILE%\Videos\StaticTrapeze Youtube   (38 found, 3 already rendered)
Quality: high (2560x1440, 60 fps)      Output: ...\StaticTrapeze Visualizer\output

   1  A Little While
   2  A World Awakening                 [done]
  ...
Pick songs: numbers and ranges (3   or   1,4,7-9)    a = all    n = new only    q = quit
>
```

- Songs: files in `songs_dir` with extension `.mp4 .m4a .flac .mp3 .wav`, sorted
  case-insensitively. "done" means `output_dir/<stem>.mp4` exists.
- If the selection contains finished songs ask once:
  `s = skip them (default)   r = re-render with a new look   k = re-render, keep their look`.
  "keep" reads `<stem>.look.json`. `--force` is `r`, `--keep-look` is `k`.
- Per song: `f = prepare(song, cfg)`, then
  `look = choose(song.stem, bool(f.drops), cfg, state, rng)` (or the saved look), print it,
  `render_song(song, out, cfg, f, look, progress)`, `save_state(...)`.
  `rng = random.Random()` (unseeded: every run differs).
- Progress, one line rewritten with `\r`:
  ```
  [2/5] Sea of Glass
        look: ocean -> tunnel on drops | palette deepsea | seed 0.4821
        ████████████░░░░░░░░  61%   47 fps   ETA 1:12
        done in 4:03 -> output\Sea of Glass.mp4 (412 MB)
  ```
- If `stats["flash_over_s"] > 0`, add one line under "done" and count the song as "check" in
  the summary: `flashing: up to 4.0 per second for 1.2 s (limit 3). Re-render with a new look
  (pick the song again, then r) if you want it calmer.` Do not re-render automatically.
- First line of `main()`: `sys.stdout.reconfigure(encoding="utf-8", errors="replace")`. The
  bar uses block characters; on a redirected or legacy-codepage console they raise
  `UnicodeEncodeError` otherwise and the batch dies on its first progress line.
- Before the menu, check and explain in plain words instead of a traceback: `ffmpeg` and
  `ffprobe` on PATH (`shutil.which`), `songs_dir` exists and holds at least one song, the
  quality name exists in `[quality.*]`, and a GL context can be created
  (`Engine(64, 36, 1).close()`; a failure here usually means a remote-desktop session or a
  missing GPU driver). Also print the free space on the output drive next to an estimate of
  what the selection needs (3 to 4.5 MB per second of music at `high`; estimate with 4.5:
  the sample of "Break The Sky" with `scope` and `tunnel` is 787 MB for 176 s).
- A failed song prints its error, is logged to `output/_errors.log`, and the batch continues.
  Ctrl+C stops cleanly (no `.part` files left behind).
- Keep the PC awake during a batch:
  `ctypes.windll.kernel32.SetThreadExecutionState(0x80000001)`, and `0x80000000` when done.
- End with a summary (rendered, skipped, failed, total time).

## 7. Acceptance

Automated: `.\.venv\Scripts\python.exe tests\acceptance.py` must print `ALL PASSED`.

| # | check |
|---|---|
| 1 | analysis self-test: kick timing within 1 frame, drop found, silence trimmed |
| 2 | every scene compiles and renders a finite, non-black frame |
| 3 | looks: 20 picks give 20 different main scenes; pairing rule holds; affinity works; deterministic |
| 4 | title card: right size, opaque only in the bottom-left block, alpha curve correct |
| 5 | `parse_selection` |
| 6 | pipeline smoke test: synthetic song, 320x180: codec, size, fps, colour tags, audio, duration, sidecar, no `.part` left |
| 7 | A/V sync: flashes of the `_sync` scene land within 1 frame of the clicks in the audio |

Manual:

- [ ] **User:** watch `previews/showreel.mp4` (all 20 scenes, 9 s each, 1440p60): the look is approved.
- [x] `Make Videos.bat` starts the menu; picking two songs at `draft` put two videos in `output/`
      (30 s per song). Checked by the implementation agent with typed input piped in.
- [x] One song at `high` through the finished tool: `output/Aurora Pulse.mp4`, `ink` with
      `cubes` on drops, palette `gold`. 2560x1440, 60 fps, 10,741 frames, H.264 High, BT.709
      tags, AAC stream-copied, 35.6 Mbit/s, 765 MB, rendered in 2:56, flash 2.0 (limit 3).
- [ ] **User:** upload `output/Aurora Pulse.mp4` unlisted and confirm YouTube offers 1440p60.
- [x] `[done]` songs are skipped on the next run (menu prompt and `--songs` both checked).
      A full `a` batch (38 songs, about 2 to 4 hours) was not run.
- [x] Two consecutive songs get different scenes and palettes (shuffle bag, checked twice).

## 8. Measured on this machine

### Scenes over a whole song

`python -m stviz.preview qa`: every scene rendered for all of "Break The Sky" (176 s, the
hardest-hitting song) at 640x360, 30 fps, in its demo palette, seed 0.37. This table is the
baseline: after a shader edit, re-run that scene and compare.

| scene | palette | luma | p5 | p95 | dark% | fog% | flash | over% | red | jump | drop/x | title |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| aurora | aurora | 42.6 | 19.6 | 77.0 | 0.0 | 0.0 | 2.0 | 0.0 | 0.0 | 14.1 | 2.31 | 24.7 |
| blob | vapor | 15.2 | 10.5 | 20.5 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 4.5 | 1.43 | 4.8 |
| bokeh | sunset | 19.3 | 8.1 | 30.7 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 3.8 | 2.03 | 3.0 |
| clouds | sunset | 47.0 | 33.4 | 60.6 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 2.7 | 1.34 | 17.7 |
| cubes | vapor | 58.2 | 27.5 | 84.5 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 9.6 | 1.55 | 40.0 |
| eclipse | ember | 33.4 | 15.0 | 54.2 | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 | 5.6 | 2.75 | 4.8 |
| gridrun | sunset | 54.4 | 39.0 | 68.9 | 0.0 | 0.0 | 1.0 | 0.0 | 0.5 | 2.8 | 1.42 | 29.2 |
| halo | static | 49.8 | 32.8 | 64.6 | 0.0 | 0.0 | 1.5 | 0.0 | 0.0 | 3.9 | 1.47 | 18.1 |
| ink | royal | 59.0 | 36.3 | 85.1 | 0.0 | 0.0 | 1.5 | 0.0 | 0.0 | 3.6 | 1.32 | 76.3 |
| kifs | royal | 41.7 | 15.5 | 69.9 | 0.0 | 0.0 | 2.5 | 0.0 | 0.0 | 13.4 | 2.36 | 17.7 |
| mandala | gold | 54.1 | 35.2 | 65.5 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 8.2 | 1.26 | 13.2 |
| nebula | nebula | 27.3 | 12.1 | 49.6 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 6.2 | 1.78 | 3.8 |
| ocean | deepsea | 55.3 | 37.6 | 76.1 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 8.4 | 1.59 | 11.6 |
| orbit | royal | 47.1 | 23.5 | 67.0 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 4.3 | 2.01 | 9.2 |
| ribbons | rose | 46.1 | 22.1 | 67.9 | 0.0 | 0.1 | 3.0 | 0.0 | 0.0 | 12.0 | 1.62 | 2.5 |
| ridgeline | ice | 79.1 | 63.6 | 92.9 | 0.0 | 0.1 | 1.0 | 0.0 | 0.0 | 11.1 | 1.26 | 92.8 |
| scope | toxic | 64.8 | 38.7 | 94.4 | 0.0 | 0.0 | 1.5 | 0.0 | 0.0 | 10.3 | 1.70 | 5.1 |
| skyline | sunset | 37.4 | 21.3 | 52.6 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 7.1 | 1.69 | 2.3 |
| smoke | vapor | 80.3 | 35.7 | 111.6 | 0.5 | 0.1 | 1.0 | 0.0 | 0.0 | 3.0 | 1.24 | 57.1 |
| tunnel | static | 32.9 | 13.5 | 52.5 | 0.0 | 0.0 | 1.5 | 0.0 | 0.0 | 4.2 | 2.02 | 13.3 |

- `luma`, `p5`, `p95`: picture brightness (0 to 255) while the song is audible. `dark%`: frames
  that are nearly black. `fog%`: frames where over a third of the picture is near white.
- `flash`: worst second, flashes over a quarter of the picture; the limit is 3. `over%`: share
  of the song above the limit. `red`: the same for saturated red. `jump`: biggest one-frame
  change of the whole picture's luminance (cd/m2 on a 200 cd/m2 screen), outside drop impacts.
- `drop/x`: brightness inside drops divided by outside. `title`: brightness of the title corner.
- Limits: `dark%` 0, `fog%` under 2, `flash` 3 or less, `over%` 0, `jump` under 15, `drop/x` above 1.2.
- `smoke` shows 0.5 % dark because a fluid simulation starts empty: about one second under the fade-in.
- `ribbons` touches 3.0 for one second (139 s, a fast kick passage). Inside the limit, without margin.
- `ink`, `ridgeline`, `smoke` and `cubes` put light in the title corner: the scrim in 6.2 is for them.

What the measurements found before the fixes: `nebula` at `dark%` 19 and `drop/x` 0.95 and
`tunnel` at `flash` 5.0 with `over%` 26 (both even on the gentle song), `aurora` and
`ridgeline` at `flash` 4.0 on this one, and `clouds` with single frames where half the
picture went white.

### Frame cost

Scene cost at 2560x1440, 4 sub-samples, including post and readback
(`python -m stviz.preview bench`), in ms per frame. "Shared" is the final shaders measured
while another job was using the same GPU; "idle" is from a run with the GPU to itself, given
where the shader has not changed since. Sharing costs 1.3x to 1.8x. Budget: 60.

| scene | shared | idle | | scene | shared | idle |
|---|---|---|---|---|---|---|
| aurora | 21.7 | 19.6 | | mandala | 7.1 | 4.4 |
| blob | 19.8 | 17.2 | | nebula | 44.6 | (reworked) |
| bokeh | 19.3 | 14.7 | | ocean | 23.3 | 12.7 |
| clouds | 18.1 | 11.4 | | orbit | 6.5 | 4.2 |
| cubes | 8.6 | (reworked) | | ribbons | 24.1 | 13.1 |
| eclipse | 11.0 | 6.5 | | ridgeline | 10.6 | 6.3 |
| gridrun | 8.9 | 5.2 | | scope | 9.6 | 5.5 |
| halo | 13.1 | 7.4 | | skyline | 8.5 | 5.3 |
| ink | 10.3 | 6.5 | | smoke | 8.7 | 5.0 |
| kifs | 18.2 | 10.7 | | tunnel | 10.1 | (reworked) |

`nebula` is the only scene the GPU, not the encoder, limits: about 25 to 35 fps, so a
3-minute song takes 5 to 7 minutes. Every other scene renders faster than x264 encodes
(about 50 fps), so a song takes about as long as 1.2x its own length.

End to end with the final shaders, GPU shared, 1440p60 with audio:

- `preview reel` (10,980 frames, all 20 scenes): 35 to 45 fps over two runs.
- A whole song through `stviz/pipeline.py` (then still in `reference/`) with a look from `stviz/looks.py`, title
  card, fades and the flash check ("Break The Sky": `scope`, `tunnel` on drops, palette
  `static`): 10,586 frames in 252 s = 42 fps, 787 MB (37 Mbit/s), `flash` 1.5, ffprobe as in
  acceptance test 6. It is `previews/sample - Break The Sky.mp4`.

Known wrinkle, not fixed: drop detection sits on thresholds, so a borderline section can
differ between a 30 fps and a 60 fps analysis of the same song ("Break The Sky": three drops
at 30 fps, two at 60). A `draft` render can therefore place the drop scene differently from
the `high` render. Harmless for uploads, which are always analysed at 60.

Encoders at 2560x1440 60 fps on a rendered halo clip (GPU and CPU shared with other work at the time):

| encoder | speed | bitrate |
|---|---|---|
| libx264 medium CRF 16 (chosen) | 53 fps | 23.6 Mbit/s |
| libx264 fast CRF 16 | 59 fps | 25.9 Mbit/s |
| libx264 slow CRF 16 | 42 fps | 22.4 Mbit/s |
| h264_amf CQP 18 | 82 fps | 25.7 Mbit/s |
| hevc_amf CQP 20 | 85 fps | 16.1 Mbit/s |

End to end (`preview clip halo`, 600 frames 1440p60 with audio): 56.6 fps.
Analysis: about 3 s per song.

## 9. Later, not now

- Thumbnail export: one `Engine.frame()` at a drop frame plus the title card is a 1280x720 PNG.
- Palette from the cover art.
- `hevc_amf` as a fast-encode option.
- More scenes: see "Workflow" in `docs/SCENES.md`. A new file in `shaders/scenes/` is all it takes.
