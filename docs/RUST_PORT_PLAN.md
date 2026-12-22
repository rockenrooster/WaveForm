# WaveForm: plan for the Rust engine

**Carried out by 2026-12-22, and merged into `main` that day on the owner's word ("Merge, no release yet"): the engine is Rust,
and nothing of Python is left.** Released in 0.2.0.0 the same day. This file is now the record of how it was done and what each
phase measured (section 11).

Written 2026-12-19 for the agents who port the engine, after the owner was shown what it would cost: "Ok ffmpeg and
glsl is fine, but lets try to rustify everything else. new branch. write the plan".

The work happens on the branch `rust-engine`, in its own worktree beside the project folder (`..\WaveForm-rust`).
Other sessions commit to `main` in the project folder all day, so this work never switches that folder's branch.
Start sessions for this work in the worktree. Read `CLAUDE.md` and `HANDOFF.md` first: their rules hold here. This
file covers the port only. Agents' memory notes are kept per folder, so notes made in the project folder do not show
up in the worktree: what this work needs from them is written here.

## 1. What changes, what stays

| Stays as it is | Why |
|---|---|
| `shaders\` (GLSL, 11,156 lines): not one character changes | They are the looks the owner approved. The Rust engine puts them together, compiles them and feeds them exactly as `stviz/gl.py` does. |
| ffmpeg and ffprobe, as child processes with the same arguments | The same decoding and the same videos: `stviz/encode.py`'s argument lists are copied as they are. |
| The app's screens, and the JSON-lines contract it speaks (`docs/UI_PLAN.md` section 3) | The app starts another program and talks to it the same way. |
| The owner's files: `config.toml`, `user.json`, `looks.json`, `state.json`, `palettes.json`, the `*.look.json` sidecars, `lyrics\` | Same names, keys and meaning. Every file an earlier version wrote still loads. |

| Goes | Becomes |
|---|---|
| `stviz\` (8,861 lines of Python on numpy, Pillow and moderngl) | Rust crates in `engine\` and one program, `waveform-engine.exe` |
| `tests\acceptance.py`, `tests\api_test.py` (1,740 lines) | Rust tests: `cargo test`, the GPU ones run on this machine, as now |
| `tools\*.py` (1,491 lines) | `waveform-engine dev <tool>` (decision 4 says which) |
| The bundled Python (85 MB unpacked), `requirements.txt`, `.venv` | nothing |
| faster-whisper and its Python packages, downloaded on request | `waveform-speech.exe` (2 MB), in the installer; the library it runs on and the model stay downloads on request, and what a copy already has stays in use (decision 1) |
| `Make Videos.bat` → `python -m stviz` | `Make Videos.bat` → `waveform-engine make`, with the same questions |

What the owner gets, measured on 2026-12-19 with the GPU to itself:

- No Python in the installer. ffmpeg (190 MB unpacked) stays, and is most of what is left.
- The engine starts at once. Python and the engine's imports take about 0.5 s in every engine process (the app keeps
  spare processes warm to hide it); a Rust program starts in milliseconds. Making the GL context and compiling the
  shaders (about 0.3 s for five scenes) is the driver's work and stays.
- One language and one build. The app and the engine can share code: the app's `colors.rs` repeats `cover.py`'s
  colour arithmetic by hand today; it will call the engine's own.
- Renders take as long as now. Python's own work is 0.7 to 0.9 ms a frame (`Engine.frame` at 64x36, where the GPU has
  almost nothing to do) plus 0.25 to 0.5 ms for the flash check. The GPU takes 9.2 ms a frame for Glasswing
  (`default_v4`), 12.0 ms for Voltage and 32.6 ms for Nebula at 2560x1440 with 4 samples, and x264 encodes about 50
  frames a second at 1440p (`PLAN.md`). Section 8 names the one change that could make renders on the graphics card's
  encoder about a tenth faster.
- A song's first analysis: 0.7 s for the 56 s synthetic song in Python today. It must not get slower.

Not part of this work: new looks, any change to what a video shows, new features, any change to what the drop finder
decides, any change to the app's screens beyond the words that name the engine. What Rust makes possible comes after
the switch, each on the owner's word (section 8).

## 2. Rules for this work

- `CLAUDE.md` holds whole. The rules this work can trip over: the songs folder is read-only and its `.py` and `.md`
  files are not opened; nothing renders unless the owner asks (stills, frames at test sizes, the tests and their
  synthetic songs are fine); videos, sidecars and `looks.json` are never deleted; while a render runs, no shader is
  edited.
- Commit only your own paths, never `git add -A`. Merge `main` into `rust-engine` at least once a day (section 6). No
  rebase and no force-push of the branch: a history rewrite needs the owner's yes.
- Until the switch, the Python engine on this branch is the reference. It is not changed here, except for
  `tools\parity\` (the dump script, which goes at the switch). Run it with the worktree's own `.venv`
  (`py -3.14 -m venv .venv`, then `pip install -r requirements.txt`), from PowerShell, as `CLAUDE.md` says.
- Reference data made from the owner's songs (`.cache\parity\`) never goes into git: the repository is public. Only
  synthetic data (the synthetic songs, generated pictures) is committed, as test fixtures.
- The worktree reads the owner's settings (drop lists, colours) only from the files `CLAUDE.md`'s drop-score command
  reads, and only reads them. It never writes into the project folder or into an installed copy.
- Each phase ends with its gate measured and written into section 11, then a commit and a push of the branch. The
  owner hears one line per phase.
- The switch (phase 7) is merged into `main` and released only on the owner's word: it changes every installed copy.

## 3. How it is built

```
engine\                        a Cargo workspace of its own
  Cargo.toml, Cargo.lock
  rust-toolchain.toml          ui's channel
  .cargo\config.toml           the static C runtime, as ui's
  core\     waveform-core      no GPU and no processes: the analysis, frame math, settings, looks, colours, lyrics
  image\    waveform-image     pictures on the CPU: Pillow's operations, fonts, covers, title card, lyric pictures
  gpu\      waveform-gpu       OpenGL: the context, the frame, post, particles, the lyrics' pass, readback
  media\    waveform-media     ffmpeg and ffprobe as child processes
  cli\      waveform-engine    the program: api, preview, make, dev
  fixtures\                    synthetic reference data for the tests; nothing of the owner's
speech\    waveform-speech    Whisper (decision 1), a project of its own: it links Microsoft's C++ runtime as a DLL, as the
                               library it drives does, where the engine and the app link theirs in
```

| Python | Rust |
|---|---|
| `analyze.py` | `core::analysis`: decode (through `media`), listen, the drum hits, beats, the drop finder with its rule switches, `drop_part`, `project`, events, frame math, `synth_song`, the selftest |
| `badge.py`, `mood.py`, `voltage.py` | `core::badge`, `core::mood`, `core::voltage` |
| `preview.py`'s cache | `core::cache`: what was heard, and each drop part, on disk (its own format and folder, `.cache\analysis-rs\`) |
| `config.py`, `looks.py` | `core::config`, `core::looks` |
| `gl.py` without its GL calls | `core::motion` (hit table, kick push, `hits_at`, wind-up, clocks, `hit_gain`, `song_gain`, `song_soft`, disc radius) and `core::scenes` (meta, manifest, roles, palettes, `check_scenes`) |
| `lyrics.py` (reading LRC), `timing.py` (matching, writing LRC) | `core::lyrics`, `core::timing` |
| `cover.py`, `text.py`, `overlay.py`, `lyrics.py`'s pictures | `image::{pil, cover, text, title, lyric}` |
| `gl.py`'s GL, `lyrics.py`'s `bind` | `gpu::{context, engine, post, lyrics}` |
| `encode.py`, every ffmpeg and ffprobe call | `media` |
| `pipeline.py`, `__main__.py`, `api.py`, `preview.py`'s commands | `cli::{pipeline, make, api, preview}` |
| `timing.py`'s listening (faster-whisper) | `speech`, driven by `cli::speech` (with the model's download) |
| `tools\*.py` | `cli::dev` |

The program:

```
waveform-engine api <command>      what `python -m stviz.api <command>` does: the same requests, lines and exit codes
waveform-engine preview <command>  what `python -m stviz.preview` does: every command and option
waveform-engine make [options]     the runner (`python -m stviz`): the same questions and the same flags
waveform-engine dev <tool>         checks, selftest, timing-selfcheck, drop-score, drop-rules, drop-reel, encoder-check,
                                   all-visuals, app-icon, synth-song, time-lyrics, dump (the analysis as arrays, for a study)
```

Decisions made here:

- The engine stays a child process of the app. Stop ends it and its ffmpeg through the Job Object, and a crash in the
  graphics driver takes down only the engine. Only the program `engine.rs` starts changes.
- OpenGL through `glow` (the GL crate eframe already uses), on a context made the way moderngl's glcontext makes one on
  Windows: a hidden window, WGL, a core 3.3 or later context (`windows-sys`, which the app already uses). The shader
  text is put together exactly as `gl.py` does it (`common.glsl`, the scene, `_VERT`, `_POINT_VERT`, `_FOOT`, the same
  defines). Uniforms are set by name and skipped when the compiler took them out (`gl._set`); arrays are cut to the
  length the program reports. Textures, formats, filters, blending and the readback are as `gl.py` has them.
- Numbers: plain vectors, no BLAS. The FFT is pocketfft's, ported (`core::fft`). Threads with `rayon`, never more
  than `_workers` allows (half the processors: a render may be running).
- Pictures: the `png` and `image` crates for files; Pillow's own operations are ported (4.4), not approximated.
- Text: fonts read in Rust (`skrifa`: outlines, TrueType hinting, variable-font instances; a copy in `engine\vendor`
  with two of FreeType's rules it lacks), drawn by a port of FreeType's own rasterizer (`image::raster`, from
  `ftgrays.c`), laid out exactly as `text.py` lays it out.
- Files: `serde_json` keeping key order, with Python's layout where Python sets one (`indent=1` for `user.json` and
  `looks.json`); `toml` for `config.toml`. Every write as `config.write_atomic` does it: a temp file, flushed to disk,
  renamed over the old one, retried 20 times 50 ms apart while Windows refuses.
- Failures: a wrong request exits 2 with `{"event":"error","message"}`, as now. A panic or a crash in a driver writes
  where it happened to stderr (what `faulthandler` does today), which the app keeps in `engine.log`.
- Crate versions are checked with `cargo search` when a crate is added. On 2026-12-19: glow 0.18, realfft 3.5,
  rayon 1.12, image 0.25, png 0.18, skrifa 0.50, half 2.7, toml 1.2, serde_json 1.0.

Where it runs from:

- In development: `engine\target\release\waveform-engine.exe`, with the project folder as its working directory. It
  finds `shaders\`, `assets\`, `config.toml` and `palettes.json` there or beside itself, as `stviz` finds `ROOT`.
- From phase 5 the app on this branch starts it, and only it.
- An installed copy: `waveform-engine.exe` and `waveform-speech.exe` beside `WaveForm.exe`, `runtime\ffmpeg\` as now, no
  `runtime\python\` and no `stviz\`.

## 4. The same results

### 4.1 Why not the same bits

numpy's own results already differ from one machine to another: it picks its SIMD code and its OpenBLAS kernels by
processor, sums in its own pairwise order, and its FFT (pocketfft) rounds its own way. A Rust engine cannot reproduce
those bits and does not need to. It must take the same decisions, and its numbers must stay inside the tolerances
below.

### 4.2 Tolerances

| What | Must be |
|---|---|
| Drops: the events (start and end frame, main or soft) at 60 and 30 fps, the rings, the ring rows of the hit table, `found` (ticks, kinds, confidence) and `exact` | identical on every song |
| Drum hits, onsets, loud sections: their number and ticks | identical |
| The drop-score report (source, 60 fps, 30 fps, approval, pinned) | the same numbers and lists: `--compare` across the two engines shows no change |
| Frame math (`frame_of`, `frame_at`, `ms_of`, `last_start`) | identical (integer oracles, as in the selftest) |
| Curves: the scalars (0..1), badge motion, kick push, wind-up, clocks, Voltage's table | within 2e-4; `flow` within 1e-5 of its value |
| Spectrum slab (bytes) | within 1, in at most 0.1 % of the entries |
| Waveform (`wave()`) | within 1e-6, or the zero crossing it holds still on moved by one sample, in at most 0.1 % of the frames |
| Hit strengths, beat offsets, kick weights | within 1e-4, and every decision taken on them identical |
| Mood measures, `song_gain`, `song_soft` | within 1e-6 of their value |
| A song's five colours from its cover, with every palette source | the same hex |
| Pictures on the CPU: the square, the enlarged cover, the sprite, the backdrop, the recoloured badge, the title card, the lyric pictures | each channel within 2 of 255, the mean difference under 0.25 |
| Text | every glyph's position within 1/64 px; coverage within 1/255 on average |
| Frames: every visual at calm, groove and drop on three songs with ring and cover; strips of 16 frames 1/60 s apart over a drop for five looks, a particle look and a feedback scene among them | PSNR 45 dB or more against Python's, and no pixel off by more than 8 of 255 outside the cases explained in section 11 |
| `preview qa` (flash, over, dark, fog, jump, drop/x) | within 0.05 |
| Lyric timing (phase 6) | the same words heard; word times within 20 ms for 99 % of the words; the LRC files otherwise identical |
| JSON files written | the same keys, values and order; numbers may be written differently (`1e-05`, `1e-5`) |

A tolerance here is a first guess. Phase 1 measures how far apart the two engines really are, and a tolerance that
changes is written into section 11 with the reason. A difference outside them is found, explained and fixed, not
waved through. Where a drop or a hit comes out differently because a value sits on a threshold, inside the rounding
noise, numpy's precision is copied at that spot. If that cannot settle it, the owner gets the song, both times and one
line, and decides by ear (they hear 0.1 s).

### 4.3 The harness

- `tools\parity\dump.py` (Python, this branch only) writes what the Python engine works out for a song, or for the
  synthetic songs, into `.cache\parity\<song>\python\`: what was heard, the drop parts, Features at 60 and 30 fps, the
  hit table, kick push, badge motion, clocks, Voltage's table, the mood, the pictures `dress` makes, the palettes, the
  uniforms and textures of chosen frames, and those frames. Raw little-endian arrays and a JSON index. It hooks into
  `stviz` from outside (wrapping `gl._set` and the texture writes) and changes nothing in it.
- `waveform-engine dev dump` writes the same for the Rust engine, into `...\rust\`.
- `waveform-engine dev compare <a> <b>` checks every item against 4.2, prints one line per item, the worst first, and
  exits 1 if any is outside.
- The synthetic songs' reference data is committed in `engine\fixtures\` (made once with `dump.py`), so `cargo test`
  checks Python's numbers on any machine, CI included, without Python.
- A frame is first rendered by the Rust GPU stage from the inputs Python handed the GPU, then from Rust's own
  analysis: a GPU difference and an analysis difference are told apart.

### 4.4 What to copy exactly

numpy:

- Types: which arrays are float32 and which float64, and NumPy 2's promotion (a Python float keeps a float32 array
  float32; a NumPy float64 scalar makes the result float64). `_env_line` shows how much this matters: it already
  copies numpy's rounding step by step.
- Reductions: sums and means along a contiguous axis in numpy's pairwise order (blocks of 8, split above 128
  elements), along other axes in numpy's order. `percentile` (linear), `median`, `rint` and Python's `round` (halves to
  even), `int()` (toward zero), `argmax` and `argmin` (the first), stable sorts where the code asks for them,
  `searchsorted`'s sides, `interp`, `convolve`'s modes, `pad`'s modes, `hanning`, `geomspace` and `linspace` (end
  points set exactly), `rfftfreq`.
- Random numbers: PCG64 seeded through SeedSequence, `integers` (numpy's own method for each integer width, its
  32-bit buffering included) and `uniform` (53-bit doubles), checked against numpy for each seed the engine uses: the
  64x64x64 noise texture (`gl.py`, seed 7, 1 MiB compared byte for byte), mood's 300 windows (seed 0), Voltage's arcs
  (seeds from 734).
- The analysis cache keeps the PCM and its low-passed copy as float16, and the waveform is drawn from that copy, also
  on the first run (`preview.heard`). Rust rounds to float16 the same way (to nearest, ties to even: the `half` crate).
- The FFT (measured in phase 1). `np.fft.rfft` of float32 runs numpy's **float64** loop and rounds to complex64 (its
  loops are listed double first, and the factor 1 is a Python int, so no float32 loop matches exactly); `irfft` of
  complex64 runs the float32 loop, but the engine only inverts complex128 (a spectrum times a float64 filter).
  pocketfft's `rfftp` (numpy 2.5.5 vendors it at 33ae5dc) is ported pass for pass (`core::fft`): numpy's to the bit.
  `|z|` is numpy's AVX2 loop for every value: the larger part times `sqrt(fma(ratio, ratio, 1))`.
- Memory order. A boolean mask on the columns (`x[:, mask]`) gives numpy a Fortran-ordered copy: its row sums and
  means run left to right over the columns, not pairwise. So do the ufuncs taken of such a copy (`_onsets`, `_drums`,
  `_perc_curve`, `_drop_curves`' bands).
- Maths functions. float64 `log10`, `log`, `exp`, `log1p`, `sin`, `cos` and float32 `log10`, `log1p` are the C
  runtime's, which Rust's own calls: identical. float32 `exp`, `log`, `sin` and `cos` are numpy's own SIMD code
  (AVX2 here): ported where a decision rests on one, else within tolerance. A matrix product (`@`) is OpenBLAS's
  (blocked, FMA): not reproduced, worked in double and rounded once, within tolerance.
- `np.convolve` (measured in phase 2): each output is a BLAS dot, OpenBLAS's Haswell kernels on this machine (`ddot`:
  blocks of 16 in four 4-lane FMA accumulators, added as its assembly adds them, the rest one by one without FMA;
  `sdot`: blocks of 32, the rest's float32 products summed in double), but a kernel of up to 11 values runs numpy's own
  loop. `core::np::convolve` does the same: numpy's to the bit. `reduceat`: each segment's first value plus the
  pairwise sum of the rest.
- Memory order follows the source: the product of a sliding window over interleaved stereo stays interleaved, and a
  sum over both its axes runs in that order; `np.concatenate` keeps Fortran order.
- NEP 50, as it bites: a numpy float64 scalar (`np.exp` of a Python float; `np.percentile` with a list or array of q)
  times float32 is float64; a Python float times float32 is float32; a float32 compared with a Python float is
  compared in float32 (`s >= 0.7` is `s >= f32(0.7)`); a Python int minus a float32 stays float32, an int array minus
  a float32 scalar is float64; `10 ** x` of a float32 array is `powf`, and its cumsum float32.

Pillow:

- LANCZOS and BOX resizing as `Resample.c` does them: separable, its kernel support and normalisation, 8-bit rounding
  between the passes, RGBA premultiplied first (as `Image.resize` does).
- GaussianBlur as Pillow does it: three passes of an extended box blur with a fractional radius (`BoxBlur.c`), not a
  true Gaussian.
- `convert` from RGB to L with Pillow's integer weights; RGBA flattened on black with `alpha_composite`; `paste` with
  a mask; `crop` beyond the picture's edge.
- Text as Pillow and FreeType draw it. Without libraqm (the wheels have none that is used here) Pillow lays text out
  itself: each letter's hinted advance is a whole number of pixels, and each letter's bitmap is put on whole pixels (this
  plan said fractional positions: wrong). FreeType draws outlines flagged as overlapping at 4x4 oversampling, works out a
  curve's implied midpoints after moving the outline to its bitmap, cuts (does not round) variation coordinates to 2.14,
  and, for a font that opts out of backward compatibility (Bahnschrift), rounds the x offsets inside a composite letter to
  whole pixels. A named default instance ("Regular") still goes through the variation code. The kerning stays `text.py`'s
  own (the GPOS pair adjustments of the "kern" feature), not full shaping. Shaping can come later (section 8).

## 5. Order of work, and how to know each step is done

Once phase 1 is done, phases 2, 3 and 4 can run side by side in separate sessions: the dumps decouple them (phase 4
renders from Python's dumped analysis until phase 2 is done).

### Phase 0: set-up (half a session)

- The worktree and the branch: made on 2026-12-19 (`..\WaveForm-rust`, `rust-engine` from `37263b6`).
- `engine\` with its crates empty but building; `engine\target\` in `.gitignore`; the worktree's `.venv`.
- CI: a job for `engine\` (`cargo test`, `cargo clippy -- -D warnings`) on pushes to `rust-engine`.
- With the owner's yes, one line in `main`'s `CLAUDE.md`: the engine is being ported on `rust-engine`; changes to
  `stviz\` on main are fine and get a row in this file's ledger (section 6).

*Done when* `cargo test` passes in `engine\`, here and in CI.

### Phase 1: the spike: go on, or stop (1 to 2 sessions)

1. GPU. The WGL context and `glow`. From the uniforms and textures Python handed the GPU for one frame (dumped), the
   same frame of four looks: Glasswing (the badge's light), Nebula (a world), Magnetar (particles) and `_smoke` (the
   only feedback scenes are hidden ones), at 1280x720 with 4 samples, through bloom and the composite; compared with
   Python's frames.
2. Random numbers. numpy's generator, as far as the engine uses it; the noise texture compared byte for byte.
3. The analysis' first stage on every song: the decode (ffmpeg's bytes, identical), both STFTs, the band matrix and
   the band levels. How far they are from numpy's, and how close any of them comes to a threshold of the drop finder.
4. Start-up, and CPU time a frame, against section 1's numbers.

*Done when* the frames are identical or within 50 dB (the same inputs on the same driver), the noise texture is
identical, the STFTs are within 1e-5 of numpy's, and the owner has had one line: go on, or stop. A stop leaves `main`
as it was.

### Phase 2: the analysis (4 to 7 sessions)

`analyze.py`, `badge.py`, `mood.py`, `voltage.py` and the cache. `dev selftest`: the Python selftest's checks, the
frame oracles among them. `dev drop-score` and `dev drop-rules`, with the Python tools' options and the same JSON
report, so `--compare` compares a run of one engine with a run of the other.

*Done when* `dev selftest` passes, and on every song, with the frozen labels and both song folders (`CLAUDE.md`'s
command), the Rust drop-score report is the same as Python's: source and 60 fps 74 of 76 main drops with the ring,
3 false rings or fewer, 12 of 15 soft drops; 30 fps 73 of 76 and 4; projection 0 off the oracle at both rates; pinned
91 marks, 37 of 37 songs clean; approval 37 of 37 the same. Every other analysis row of 4.2 holds on every song at 60
and 30 fps, and a first analysis takes no longer than Python's.

### Phase 3: pictures on the CPU (3 to 4 sessions)

Pillow's operations (4.4). `cover.py`: crop, square, enlarge, sprite, hues and palette, Oklab, recolour, backdrop, the
badge, `dress` and its memo, a song's own colours. `text.py`, `overlay.py`, the CPU half of `lyrics.py`, `config.py`,
`looks.py`, the scenes' meta, the manifest, the palettes, `check_scenes`.

*Done when* 4.2's picture and text rows hold for every song's cover with every palette source and badge choice, for
every song's title card and for the lyric pictures in every style; `dev checks` says what `api.checks()` says; and the
look picker, handed the same random draws, picks the same looks.

### Phase 4: the GPU engine and the preview tool (2 to 4 sessions)

`gl.py` whole: the hit table, kick push, wind-up, clocks, the disc, the house reactions and post settings, particles,
feedback scenes, soft rise, ring hold, the lyrics' final pass. `preview`, with every command and option.

*Done when* every scene file compiles (the `_` ones too) and 4.2's frame rows hold: every visual at calm, groove and
drop on three songs; the strips; `matrix` for three looks; `preview qa` within 0.05 on two songs for five looks; and
`bench` is no slower than Python's.

### Phase 5: the render pipeline, the API and the runner (3 to 4 sessions)

`encode.py`; `pipeline.py` (fades, the title card, lyrics, the flash check, the graphics card's encoder and its fall
back to the CPU, the sidecar); `__main__.py` (`make`); `api.py`: every command, the stills lane's warm-up and its rules
for reading, the estimates.

*Done when*:

- `tests\api_test.py`, ported to a Rust test that drives `waveform-engine.exe` the way the app does, passes;
- the app's `cargo test -- --ignored` passes with `WAVEFORM_ENGINE=rust`;
- the synthetic songs those tests render at draft (their own renders, into a temp folder) give the same `look` events,
  and frames within 4.2, from both engines;
- the app, driven through its real buttons (`main.rs` `mod screen`), works on the Rust engine: the songs and their
  covers, the gallery's stills, Drops, Colors, the lyrics editor, a draft render of a synthetic song, a failing song,
  and Stop (no `waveform-engine.exe` or `ffmpeg.exe` left behind).

Then the owner is asked decision 3.

### Phase 6: lyric timing (2 to 4 sessions)

Decision 1 sets the route: CTranslate2, the library faster-whisper runs on. The plan was to build it through `ct2rs`. The
spike found something better: the library as it is published, `ctranslate2.dll` 4.9.2 out of its package for Python, is the
very file faster-whisper runs here, and it exports its C++ classes. So nothing of it is compiled (no CMake, no Intel
libraries to build with), and the arithmetic cannot differ. `speech\src\bridge.cpp` (built with CTranslate2's own headers)
calls the twelve functions it needs, `speech\ctranslate2.def` names them, and the DLL is loaded from the folder it was
downloaded to. One thing is better than before: a passage Whisper can only guess at is sampled at random, and the seed is now
always the same, so a song timed twice gets the same times.

`waveform-speech.exe <library folder> <model folder>`: ffmpeg's 16 kHz decode as now; faster-whisper's log-mel features; the
part of faster-whisper's `transcribe` that `timing.py` uses (beam 5, word times, no VAD, no conditioning on the text before,
the language detected on 4 segments); its tokenizer (GPT-2's byte pairs, read from the model's `tokenizer.json`);
`find_alignment` and its word merging; `place()`'s alignment of a written line. It answers the engine in JSON lines.
`timing.py`'s own logic (matching, filling, doubts, writing the LRC) lives in `core::timing`.

Shipping: the program is 2 MB, so it goes in the installer, with Microsoft's C++ runtime beside it. The library (a 23 MB
download, two files of it kept) and the model come on request into `%LOCALAPPDATA%\WaveForm\speech`, pinned by SHA-256. A
copy that has them from a Python version downloads nothing: the model files are used as they are, the two DLLs are moved out
of `packages-cp314`, and the rest of that folder (the app downloaded it; it is not the owner's) is deleted.

*Done when* `dev timing-selfcheck` passes (`python -m stviz.timing`'s checks), and on every song with lyrics in its
tags, the words heard and the times placed are within 4.2 of faster-whisper's.

### Phase 7: the switch (1 to 2 sessions)

Prepared whole on the branch, so that the owner's word is all that is left:

- The app. `engine.rs` starts `waveform-engine.exe` and the problems view names it; `cache.rs` keys stills on the engine
  program's own time and size, so no version number is kept in two places; `colors.rs` calls `waveform-core`'s colour
  arithmetic; the ignored tests make their synthetic songs with `dev synth-song`; a report (Save a report) takes the engine's
  crash dumps too. `ui\` stays a project of its own, with `engine\core` as a path dependency: one workspace would change
  nothing for anyone and put both under one lock file.
- Build and release. `build.ps1` builds the three projects and stages `waveform-engine.exe`, `waveform-speech.exe` and
  Microsoft's C++ runtime beside `WaveForm.exe`; the embeddable Python, pip and the Python probe are gone. The staged programs
  are tried with nothing on the PATH but Windows and the bundled ffmpeg, and anything in the app folder that was not put there
  stops the build. `release.ps1` runs every test, the GPU's and the app's real buttons too, in place of `tests\acceptance.py`;
  its check for ignored files covers `shaders`, `assets` and `licenses`. CI and the release workflow have no Python.
- The installer. `[InstallDelete]` takes away `stviz\`, `requirements.txt` and the Python engine's caches (65 MB a song);
  `CloseApplicationsFilter` names the new programs and keeps `python.exe` (an upgrade from a Python version runs while one may
  be open).
- An upgrade of a copy of the installed WaveForm, in a temp folder with its own LOCALAPPDATA: settings, looks, drop lists,
  lyrics and colours all still there and in use, the speech model taken over with nothing to download; the stills are made
  again once.
- The licences: `licenses\` holds the texts of the projects whose code was carried over (FreeType, Pillow, pocketfft, NumPy and
  OpenBLAS, Python, faster-whisper, CTranslate2's headers), and goes into the installer; `THIRD-PARTY-NOTICES.md` says what
  came from where.
- The docs, in the same change: `CLAUDE.md` (Tools), `HANDOFF.md` (the engine's parts and the commands), `docs\HISTORY.md`
  (its top section has a table of what each Python file became), `docs\SCENES.md`, `.claude\agents\art-director.md`, `docs\UI_PLAN.md` section 3, `README.md`. What the
  Python's docstrings explained (what a drop is, what each column of the hit table does and why, in the owner's words) is now
  beside the Rust code.
- Removed, in a commit of its own: `stviz\`, `tests\*.py`, `tools\*.py`, `tools\parity\`, `requirements.txt`, and the parts of
  `dev` that only served the comparison. The commit before it, `b7c8a2f`, still holds both engines and the harness
  (`bf7cf9e` with Kintsugi, on the local branch `rust-kintsugi`). If `main`'s Python engine changes before the merge: check that commit out in a worktree of its own, merge `main` there, port
  the change, check it with the harness, and bring the port here.

*Done when* all of that is checked and the owner says merge. A release follows when they ask for one.

## 6. Keeping up with main

`stviz\` had 27 commits from 2026-12-12 to 2026-12-19, 8 of them in the last five days. Every change to the Python
engine made on `main` after the branch point is ported before the switch.

- Merge `main` into `rust-engine` at least once a day. Conflicts should be rare: the port adds files and leaves
  main's alone.
- Each change on `main` to `stviz\`, `tests\` or `tools\` gets a row below, and a Rust port with its check. A change
  to `shaders\` needs nothing, unless it adds a uniform, a texture or a meta key the engine reads (in `common.glsl`,
  in `"post"`, or a new engine key such as `ring_hold` was): then the Rust engine supplies it.
- The reference is `stviz\` as it is on this branch after the last merge; once it is removed here (phase 7), a merge that
  touches it conflicts, which is the sign that something is left to port.

| main commit | What changed in the engine | Ported in | Checked |
|---|---|---|---|
| `37263b6` (the branch point) | | | |
| `115c833` | `gl.py`: every full-screen pass is `STRIPS` (4) bands (`_GRID` in `_VERT` and `_POINT_VERT`; `FULL` = 24 vertices, particles start at vertex `FULL`). A scene's pass and its particles go to the card in 4 draws, each followed by `glFlush` (`Engine._pass`); bloom and the composite draw their `FULL` vertices in one draw. Frames the same to the bit. The app starts the engine below normal priority (`engine.rs`): nothing for the engine. Phases 1 and 4. | `gpu::engine` (`STRIPS`, a `glFlush` after each of a scene's draws) | phase 4's frames |
| `0aedbab` | Match colors: `[look] badge_recolor` (true) and `cover_recolor` (false) in `config.toml`, `config.DEFAULTS` and `api.SETTINGS`; `cover.dress` takes both (`the_badge`, `the_cover`; None reads Settings, `_settings_recolor`); new `cover.tint` and `_toward(vivid=True)`; `pipeline._render` and `preview.pictures` pass them. Tests: acceptance 5b, `api_test` (settings). Phases 3 and 5. | `image::cover::Dress`, `cli::{pipeline, stage, api}` | `image\tests\covers.rs`, `cli\tests\engine.rs` |
| `e368709`, `bd7d6e7`, `f504227`, `2c24420` | Astrolux, a new scene: no new uniform, texture or meta key. | nothing to port | its uniforms are all in `common.glsl`, unchanged since `37263b6` |
| `6e3dda7` (branch `review-fixes`) | The bass bars: `analyze._low_spectrum`, `_bass_apart`, `_picture`, `Heard.lows` and `plain()` (the finder reads the spectrum as before). A look's variation: `looks.ring_for`, `choose(seed=)`, `api` `render` and `still` take a seed, a still says its ring and seed and draws a kept look's own. `config.one_a_title`; `look.pin` survives a save; a title card without an artist; the cache a folder a version. | `core::analysis::{spectrum, listen}`, `core::{looks, config, cache}`, `cli::{runner, api, stills, stage, checks}`, `image::title` | 57 of 57 songs' analysis (every decision and curve the same; the spectrum's values within 2e-7, the matrix product's), drop-score as before, 640 picks, 215 of 215 answers of the API, pictures among them, the ported tests |
| `93c79a6` (branch `review-fixes`) | Shaders only: `coppered()` in `common.glsl`, used by five looks; no new uniform, texture or meta key. Acceptance 5n draws every look on a gold cover. | `gpu\tests\scenes.rs` (`warm_covers_keep_their_colours`) | the test, and the five looks on two songs: 30 of 30 frames of both engines the same to the bit |
| `0d8b193`, `fd3c335` (Kintsugi; its port waited for its release on the local branch `rust-kintsugi`) | `stviz/kintsugi.py` (the fracture, the song's timeline); `gl.Solid` (meta `"solid"`: triangles with depth, a lamp's shadow map, `u_state` at each sub-sample's own moment, more sub-samples where a frame asks); numpy's `normal` and `permutation`; `tools/kintsugi_check.py`; acceptance 5k. | `core::{kintsugi, solid, ziggurat, rng}`, `gpu::{solid, gl, engine, sheet}`, `dev kintsugi-check` | The draws to the bit (200,000 `normal`). Eight sheets: every vertex within 8e-9; 13 to 53 of about 11,500 threads of gold run from the crack's other side, or from the next crack where three pieces meet: which comes first hangs on the last bit of a sine, which numpy rounds its own way. The timeline of five songs at 60 and 30 fps: the same but the camera's three numbers, 3e-8 apart. Whole frames: 81 dB or better, and with the same sheet and timeline in both engines 19 of 19 to the bit. `kintsugi-check` prints what Python's does. `core\tests\kintsugi.rs`, `gpu\tests\kintsugi.rs`. |

## 7. Risks

| Risk | What is done about it |
|---|---|
| A drop or a hit comes out differently (a value on a threshold) | The harness checks every song at both rates; numpy's precision is copied at that spot; otherwise the owner hears both (4.2). |
| `main` keeps changing the engine | The ledger and the daily merge (section 6); decision 2. |
| Covers, text or lyric pictures look different | Pillow's and FreeType's own rules are ported (4.4) and measured on every song. Only a difference that shows goes to the owner, as stills side by side. |
| The GL context is not moderngl's (version, profile, defaults) | Phase 1 renders the same frames from the same inputs before anything else is ported. |
| The speech helper does not build (CMake, C++, Intel's libraries) or hears differently | Phase 6 starts with its own spike (it found that nothing of CTranslate2 needs building); candle was the fallback (decision 1). |
| Work on looks stalls while the tools change | The commands keep their shape (`preview still <look> --at drop`); the docs change in the same commit as the switch; until then the Python tools work on main as always. Study scripts that import `stviz` (agents' own, in `previews\wip` and the design skills) read `dev dump` instead. |
| The upgrade of installed copies loses something | Phase 7's upgrade test on a copy. The owner's files are read and written as before. |
| A bug Python did not have | The acceptance and API suites are ported whole before the switch and run before every release, as now. |

## 8. After the switch, each only on the owner's word

- Read back each frame while the next one renders (two pixel buffers), and run the flash check beside the encoder:
  renders on the graphics card's encoder could get about a tenth faster.
- Stills made in the app's own process: no lane processes to keep warm.
- The app and the engine sharing the requests and events of `docs/UI_PLAN.md` section 3 as Rust types.
- Full text shaping (harfrust): ligatures, and scripts whose letters join. It would change the lyrics' look a little:
  stills first.
- A look playing live in the app (its window is OpenGL too).
- On a laptop, the separate graphics card preferred (`NvOptimusEnablement`, `AmdPowerXpressRequestHighPerformance`).

## 9. Decisions for the owner

The defaults hold until the owner says otherwise.

1. **Lyric timing.** (a) CTranslate2 (its published library, phase 6): the model files already downloaded and the same
   arithmetic as now, so the same times; C++ inside, as ffmpeg is; a separate download of 23 MB, as the speech
   packages are now. (b) candle: Rust all through; slower on the CPU, a new 1.6 GB model to download (candle cannot
   read CTranslate2's), and the times checked again by ear. whisper.cpp was looked at too: C++ as well, a new model,
   and no ready way to align a written line. **Default (a).**
2. **Pause engine changes on `main` while the port runs?** **Default no:** they are ported as they come, which costs
   time.
3. **A real song at draft by both engines** (a render), compared frame by frame: asked when phase 5 is done. **Yes, the owner,
   2026-12-22** (section 11, "A real song").
4. **Tools.** Ported: `drop_score`, `drop_rules`, `drop_reel`, `encoder_check`, `all_visuals`, `app_icon`. Retired:
   `phone_clips` ("no more sends"), `verify_batch` (a one-off), `batch_sheet`, `plan_sheet` and `circle_sheet` (`preview
   sheet` and `catalog` do their work), `plan_looks` and `replan_looks` (they read `.mp4` songs only, which are FLACs
   now, and would undo the looks placed by hand). **Default as listed.**
5. **Merging and releasing the switch:** on their word. **"Merge, no release yet", then "Release with Kintsugi", 2026-12-22.**

## 10. Commands, before and after

| Today | After the switch |
|---|---|
| `python -m stviz.analyze --selftest` | `waveform-engine dev selftest` |
| `python tests\acceptance.py` | `cargo test --release -- --include-ignored` in `engine\` (the GPU tests run on this machine, not in CI) |
| `python tests\api_test.py` | the same command (`engine\cli\tests\engine.rs` is the API's part) |
| `python tools\drop_score.py --songs A --songs B --labels L --compare C` | `waveform-engine dev drop-score`, with the same options |
| `python -m stviz.api info` | `waveform-engine api info` |
| `python -m stviz.preview still <look> --song <song> --at drop --out x.png` | `waveform-engine preview still <look> --song <song> --at drop --out x.png` |
| `python -m stviz.preview qa --scenes <look> --where 3` | `waveform-engine preview qa --scenes <look> --where 3` |
| `python -c "from stviz import gl; print(gl.check_scenes())"` | `waveform-engine dev checks` |
| `python -m stviz --songs <song> --quality draft --keep-look` | `waveform-engine make --songs <song> --quality draft --keep-look` |

## 11. Effort and status

| Phase | Sessions (estimate) | Status |
|---|---|---|
| 0 Set-up | half | Done 2026-12-21: `engine\` with its six crates, CI (`.github\workflows\engine.yml`), the worktree's `.venv` with the versions `build.ps1` and `timing.py` pin (numpy 2.5.5, Pillow 13.0.0, moderngl 5.13.0, glcontext 3.2.0, faster-whisper 1.2.1). The line in main's `CLAUDE.md` waits for the owner's yes. |
| 1 Spike | 1 to 2 | Done 2026-12-21: go on (below). |
| 2 Analysis | 4 to 7 | Done 2026-12-21 (below). |
| 3 Pictures | 3 to 4 | Done 2026-12-21 (below). |
| 4 GPU and preview | 2 to 4 | Done 2026-12-21 (below). |
| 5 Pipeline, API, runner | 3 to 4 | Done 2026-12-21 (below); decision 3 is the owner's. |
| 6 Lyric timing | 2 to 4 | Done 2026-12-21 (below). |
| 7 Switch | 1 to 2 | Done 2026-12-22 (below): merged on the owner's word; released in 0.2.0.0. |
| All | 16 to 27 | |

The analysis is the long pole: the drop finder's numbers must hold to the last drop. Tolerances changed, differences
explained, and each gate's measurements go here as the phases are done.

### Phase 1 (2026-12-21, the AMD Radeon RX 9070 XT, driver 26.12.1)

- GPU. The frame of Glasswing (`default_v4`), Nebula, Magnetar and `_smoke` at 1280x720 with 4 samples, through
  bloom and the composite, made by `waveform-gpu` from the GL calls Python made for it (`tools\parity\dump.py gpu`:
  every texture write, uniform's bytes, binding, blend switch and draw; `waveform-engine dev gpu-replay`): identical to
  the bit, all four. The context is moderngl's (a core 3.3 context, its defaults set as moderngl sets them), and the
  programs' text as `waveform-gpu::shaders` puts it together is the very text Python compiled.
- Random numbers. SeedSequence, PCG64, `integers` (bytes from buffered 32-bit draws; Lemire for int64) and `uniform`:
  the noise texture's 1 MiB, mood's and Voltage's draws identical (`engine\fixtures\rng.json`).
- numpy's sums, means and percentiles (float32 and float64, 19 lengths up to 1.8 million): identical
  (`fixtures\np.json`). Its FFT (`core::fft`): rfft, irfft and `|z|` in float32 and float64 on 14 lengths up to 2^20:
  identical (`fixtures\fft.json`).
- The first stage on all 49 songs (`tools\parity\stage1.py`):
  the decode identical (ffmpeg's bytes); both STFTs identical; the band matrix identical; the four band levels identical
  (after the Fortran order above); the band-level matrix (`pw @ W.T`, OpenBLAS) within 1.5e-5 dB. Before the FFT was
  exact (realfft's, 2.8e-7 of each song's peak at worst), Python's analysis handed the Rust STFTs took the same
  decisions as with its own on all 49: drum hits, onsets, loud sections, the finder's drum hits, the trim, the drops.
- Start-up: `waveform-engine` starts and exits in 79 ms (PowerShell's own launch included), Python with the engine's
  imports in 667 ms (bare, 60 ms): 0.6 s saved in each engine process.
- CPU a frame at 64x36 (the median of 60, the card otherwise idle): the GL calls alone 1.1 to 2.0 ms (12.0 for
  Magnetar, whose 880k particles keep the card busy even there; the strips' flushes cost most of it); Python's
  `Engine.frame` 1.5 to 2.5 (12.9): its own work 0.4 to 0.9 ms a frame. Renders keep the card's pace, as section 1 says.


### Phase 2 (2026-12-21)

- The analysis (`core::analysis`: listen, the drop finder with every rule, drop_part, project, the picture's beat;
  `core::motion`: the hit table, kick push, hits_at, the wind-up, the clocks; `core::badge`; `core::voltage`) against
  Python's on all 49 songs (`tools\parity\analysis.py`: every intermediate of listen, the drop part, both projections,
  the hit tables, kick push, the badge's motion and weights, the clocks, u_hits and the wind-up): identical, but for
  the band-level matrix (`pw @ W.T`, OpenBLAS's float32 product: 1.5e-5 dB at most; the spectrum picture made of it
  1.8e-7) and hits_at's kick and zoom (numpy's own SIMD float32 exp: 8e-8 at most). All within 4.2.
- Voltage's table (u_discharge): identical on the synthetic song, Velvet Eclipse and Cosmic.
- `dev selftest`: every check of `python -m stviz.analyze --selftest`, and its very line.
- `dev drop-score` with the frozen labels (the main folder's `.cache\timing-review-91b8b76\labels.json`) and both
  song folders: the report identical to `tools\drop_score.py`'s, line for line, and its JSON for all 37 songs. Source
  and 60 fps 74 of 76 main drops with the ring, 3 false rings, 12 of 15 soft drops; 30 fps 73 of 76 and 4 (Above the
  Clouds 140.73); projection 0 off at both rates; pinned 91 marks, 37 of 37 songs clean; approval 37 of 37 the same.
  Python's own run today shows no change since 2026-12-14's `final.json`.
- `dev drop-rules`: its report identical to `tools\drop_rules.py`'s.
- A first analysis (the decode, listen, the finder): 1.4 to 2.4 s in Rust against Python's 2.6 to 3.6 s (Velvet
  Eclipse, Aetheria, Cosmic).
- The cache (`core::cache`, `.cache\analysis-rs\`): a song's listening once per file and trim, its samples kept as
  float16 and handed out so also the first time (as `preview.heard`), a small file per drop list with its kept
  snapshot; drop-score's approval report runs through it.
- Mood (with phase 3's pictures): every measure identical on 49 of 49 songs, all placed the same (`tools\parity\mood.py`).

### Phase 3 (2026-12-21)

- Pillow's operations (`image::pil`): 663 of 663 cases the same bytes (LANCZOS, BOX and BICUBIC resizing, the box blur
  behind GaussianBlur, L, crop, paste, flattening on black). Font metrics 168 of 168. Texts 11,146 of 11,172 the same bytes,
  the rest at most 4 of 255 on a few edge pixels (Bahnschrift SemiBold).
- Covers, palettes with every source, sprites, backdrops, tints, the recoloured badge, the badge's equalizer, title cards and
  lyric pictures in every style on 49 of 49 songs (`tools\parity\covers.py`): everything the same bytes but the "rise"
  lyric pictures at 1080 lines (at most 3 of 255, in 7 to 33 bytes).
- The look picker, handed Python's random numbers: 640 of 640 picks the same, its shuffle bags included. `dev checks` says
  what `api.checks()` says, word for word, on a broken copy too.
- `engine\fixtures` holds made-up inputs and what Python made of them, so CI checks all of this without Python.

### Phase 4 (2026-12-21)

- Whole frames, each engine from the song file on (`tools\parity\frames.py`: every visual at calm, groove and drop on
  Velvet Eclipse, Cosmic and Aetheria at 1280x720 with 4 samples, strips of 16 for six looks, palettes, own colours, rings,
  lyrics): 780 of 816 identical to the bit. The other 36 all show lyrics and differ by 1 of 255 in at most 12 values.
- `preview qa` on Velvet Eclipse and Cosmic for `emblem`, `default_v4`, `nebula`, `magnetar` and `saturn`: every number
  printed is the same.
- Every scene file compiles, the `_` ones too (`gpu\tests\scenes.rs`, with the acceptance test's checks of the disc, the
  cover, the badge's equalizer LED by LED, the particles and Voltage).
- `bench`, both engines taking turns (`tools\parity\bench.py`, the best of 5, the computer busy): at 2560x1440 the same
  (98 to 104 % of Python's time, Magnetar 89 %): the graphics card is the limit. At 1280x720 70 to 98 %.

### Phase 5 (2026-12-21)

- `tools\parity\api.py` asks both engines the same 158 things (three songs, wrong requests among them): 157 answers the same
  in every key and value; the other is the line that names the program.
- `tools\parity\render.py` renders four synthetic songs with both (a drop, a ring, lyrics, own colours): the videos' H.264
  streams, the sound, the events and the sidecars identical.
- The Python suites as Rust tests: `core\tests` (timing, looks), `image\tests\covers.rs`, `gpu\tests\scenes.rs`,
  `cli\tests\engine.rs` (the API, driven as the app drives it) and the pipeline's own. Those that need a graphics card or
  ffmpeg run with `--include-ignored`.
- The app starts the Rust engine on this branch (no `WAVEFORM_ENGINE` switch: `main` still has the Python one to compare
  with). Its ignored tests pass, and a new one (`main.rs`, `mod screen`) walks a copy of the engine through the real buttons:
  the songs, their covers, the gallery, Drops, Appearance, lyrics, a draft render, a song that cannot be read, and Stop, with
  no process left.
- Found on the way: `read_to_end` on a child's pipe (the 0xC0000409 crash of 0.1.0.11) was about to come back in the
  engine: `media::encode::output` reads with `read`. A graphics card that refuses a context is asked twice more. Listing the
  looks asked the disk 265 questions each time: now the folder is read once and kept while it is unchanged.

### Phase 6 (2026-12-21)

- The spike: CTranslate2's own published library does it (section 5, phase 6), so nothing of it is built and the arithmetic
  is faster-whisper's own.
- `tools\parity\speech.py`: the tokens and word pieces of all 5,128 lines tried (every written line in the songs' tags, and
  made-up ones) the same; the spectrogram the same to the bit. All 32 songs with written lyrics heard and their lines timed by
  both engines: 7,009 words, 263 lines, the same words, every time 0 ms apart, every line placed the same, the LRC files
  identical.
- At first a third of the words came out 10 to 20 ms away: 2.4 % of the spectrogram's last bits differed, and Whisper rounds
  what it reads to 8 bits. `speech\src\mel.rs` adds a band's bins as OpenBLAS does, and a test holds it to that.
- Listening is the same library doing the same work, and takes as long in either engine. The Rust engine lets the library's
  threads sleep while they wait (`KMP_BLOCKTIME=0`): on a PC half busy a song took 96 and 68 s instead of 133 and 114, the
  same file each time.
- The shipped listener, started by the engine, makes the very file the Python engine makes of a song.
- The download, tried in an empty folder: 23,391,005 bytes, the two DLLs the same as the package's, a missing model file
  fetched again by itself.

### Phase 7 (prepared 2026-12-21)

- `build.ps1` builds, stages and tries the app folder: the staged programs answer with nothing but Windows and the bundled
  ffmpeg to lean on, an installed copy carries none of this channel's own settings, and an unknown file stops the build. The
  installer is 56.8 MB (0.1.0.74: 74.4 MB), the app folder 213 MB, most of it ffmpeg. Built and tried again without Python in
  the project (2026-12-22), the upgrade below too.
- An upgrade of a copy of the installed 0.1.0.74 in a temp folder with a LOCALAPPDATA of its own: the owner's 34 files
  unchanged, the Python parts and the old caches gone, every answer of the API the same but for the space left on the drive,
  the speech model taken over with nothing to download, the app open with all its songs.
- Start-up, with the computer busy: `api info` 7.1 s with Python, 1.5 s now; one still 9.3 s and 3.7 s.
- `Make Videos.bat` asks its questions and makes a video with the new program.
- A synthetic song of four and a half minutes at draft: memory (520 MB) and handles the same from its first minute to its last.
- After the review's changes (the ledger, `6e3dda7`): `dev drop-score` with the frozen marks says what `CLAUDE.md` asks for:
  74 of 76 main drops with the ring, 3 false rings, 12 of 15 soft drops; 30 fps 73 of 76 and 4; 91 pinned marks clean.

### A real song (decision 3, 2026-12-22)

Break The Sky as the owner's own copy has it (their look, Skyline with spikes; drops by ear, timed lyrics, their badge),
rendered at draft by both engines into a temp folder:

- The same drops, events, sidecar and sound, and 4,784 of the 5,293 frames the same to the bit. The other 509 all show sung
  words: 51.6 dB or better in the finished videos.
- Those 509 drawn again and never compressed: at most 2 of 255 apart, in at most 87 of 2,764,800 values, on the edges of
  single letters (phase 3's text row: skrifa rounds a few of a font's hints another way than FreeType). x264 makes more of so
  little than there is. Without the lyrics all of them are the same to the bit: the world, the ring, the cover, the badge and
  the drops.
- 62 s with Python, 42 s with Rust, the computer otherwise idle.
