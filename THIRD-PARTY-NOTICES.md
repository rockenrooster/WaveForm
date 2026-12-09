# Third-party notices

WaveForm itself is released under the MIT License (`LICENSE`, beside this file).

The installed app carries its engine's own runtime in `runtime\`, unchanged from the builds named here
(`build.ps1` pins each one by version and SHA-256):

| Component | Version | Licence | Where |
|-----------|---------|---------|-------|
| Python (Windows embeddable package) | 3.14.10 | PSF License | `runtime\python\` (`LICENSE.txt` there) |
| NumPy | 2.5.5 | BSD-3-Clause (bundles OpenBLAS: BSD-3-Clause) | `runtime\python\Lib\site-packages\numpy*` |
| Pillow | 13.0.0 | MIT-CMU (HPND) | `runtime\python\Lib\site-packages\PIL`, `pillow*` |
| ModernGL | 5.13.0 | MIT | `runtime\python\Lib\site-packages\moderngl*` |
| glcontext | 3.2.0 | MIT | `runtime\python\Lib\site-packages\glcontext*` |
| FFmpeg (gyan.dev "essentials" build) | 8.0.1 | GPL-3.0-or-later (this build includes GPL libraries such as x264) | `runtime\ffmpeg\` (`LICENSE.txt`, `README.txt` there) |

The licence text of every Python package is in its `*.dist-info` folder.

## FFmpeg

WaveForm's engine runs `ffmpeg.exe` and `ffprobe.exe` as separate programs; they are not linked into WaveForm.
They are the unmodified binaries of gyan.dev's FFmpeg 8.0.1 essentials build, from its GitHub release:
<https://github.com/GyanD/codexffmpeg/releases/tag/8.0.1>. The FFmpeg source for that version is at
<https://ffmpeg.org/releases/ffmpeg-8.0.1.tar.xz>; `runtime\ffmpeg\README.txt` lists the libraries built into it
and where their sources are. You may replace these two programs with any other FFmpeg build.

## The app (WaveForm.exe)

Built from Rust crates under MIT or Apache-2.0 licences (egui, eframe, egui_extras, image, rfd, serde, serde_json,
windows-sys and their dependencies). `cargo about` or `cargo license` in `ui\` lists every crate with its licence.
