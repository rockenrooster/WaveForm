# Third-party notices

WaveForm itself is released under the MIT License (`LICENSE`, beside this file). The licence texts named below are in
`licenses\`, beside this file too.

## FFmpeg

| Component | Version | Licence | Where |
|-----------|---------|---------|-------|
| FFmpeg (gyan.dev "essentials" build) | 8.0.1 | GPL-3.0-or-later (this build includes GPL libraries such as x264) | `runtime\ffmpeg\` (`LICENSE.txt`, `README.txt` there) |

WaveForm's engine runs `ffmpeg.exe` and `ffprobe.exe` as separate programs; they are not linked into WaveForm.
They are the unmodified binaries of gyan.dev's FFmpeg 8.0.1 essentials build (`build.ps1` pins it by version and SHA-256),
from its GitHub release: <https://github.com/GyanD/codexffmpeg/releases/tag/8.0.1>. The FFmpeg source for that version is at
<https://ffmpeg.org/releases/ffmpeg-8.0.1.tar.xz>; `runtime\ffmpeg\README.txt` lists the libraries built into it
and where their sources are. You may replace these two programs with any other FFmpeg build.

## In the programs: other projects' code, carried over into Rust

WaveForm's engine was written in Python first. Where its pictures and numbers come from another project's code, that code was
carried over into WaveForm's own, so that they stay the same:

| Project | What of it | Where | Licence |
|---------|------------|-------|---------|
| FreeType 2.14.3 | how letters are drawn | `engine\image\src\raster.rs`, `engine\vendor\skrifa` | FreeType License: `licenses\FreeType.txt` |
| Pillow 13.0.0 | resizing, blurring and blending pictures | `engine\image\src\pil.rs`, `font.rs` | MIT-CMU: `licenses\Pillow.txt` |
| pocketfft | the Fourier transform | `engine\core\src\fft.rs` | BSD-3-Clause: `licenses\pocketfft.txt` |
| NumPy 2.5.5, OpenBLAS | sums, dot products, percentiles, the exponential function, random numbers | `engine\core\src\np.rs`, `rng.rs`, `ziggurat.rs` | BSD-3-Clause, PCG64 and Julia's ziggurat MIT: `licenses\NumPy.txt` |
| Python 3.14 | comparing texts (`difflib`), random numbers | `engine\core\src\difflib.rs`, `random.rs` | PSF License: `licenses\Python.txt` |
| faster-whisper 1.2.1 | listening with the Whisper model | `speech\src\listen.rs`, `mel.rs`, `tokens.rs` | MIT: `licenses\faster-whisper.txt` |
| CTranslate2 4.9.2 | its headers | `speech\ctranslate2` | MIT: `licenses\CTranslate2.txt` |

Portions of this software are copyright © 2025 The FreeType Project (<https://freetype.org>). All rights reserved.

## In the programs: Rust crates

`WaveForm.exe`, `waveform-engine.exe` and `waveform-speech.exe` are built from Rust crates under the MIT, Apache-2.0,
BSD-3-Clause, Zlib, Unicode-3.0 and Unlicense licences: egui, eframe, egui_extras, image and rfd in the app; glow, skrifa,
png, image, rayon, serde_json, toml, flate2, regex and windows-sys in the engine; and what those need. `cargo about` or
`cargo license` in `ui\`, `engine\` and `speech\` lists every crate with its licence.

Microsoft's C++ runtime (`msvcp140.dll`, `vcruntime140.dll`, `vcruntime140_1.dll`) comes with `waveform-speech.exe`,
unchanged, as the Visual Studio licence terms allow.

## The speech model (downloaded on request)

Not in the installer. When asked to (Settings, Lyrics), WaveForm downloads these to
`%LOCALAPPDATA%\WaveForm\speech`, each file pinned by version and SHA-256 (`engine\cli\src\speech.rs`), to time lyrics:

| Component | Version | Licence |
|-----------|---------|---------|
| Whisper large-v3 turbo, converted for CTranslate2 (mobiuslabsgmbh/faster-whisper-large-v3-turbo) | commit 0a363e9 | MIT (OpenAI's Whisper weights) |
| CTranslate2 (`ctranslate2.dll` and `libiomp5md.dll` of its package for Python) | 4.9.2 | MIT (bundles Intel oneAPI libraries under their own licences) |
