# Changelog

## 0.1.0.3

- Settings: the default look is chosen from three pictures, as the plan draws it.
- Switches are light when on instead of violet; the accent stays on Render, the selected tile and the progress bar.

## 0.1.0.2

- A song whose file ffmpeg cannot read now says so in words instead of showing ffmpeg's command line.
- Settings and Drops are hidden while nothing can render (the problems view has its own way out).
- Every render event but progress is written to `%LOCALAPPDATA%\WaveForm\engine.log`.

## 0.1.0.1

- The song list says so when a search matches no song.
- Builds use the current GitHub Actions; a test checks the live release against the app's updater.

## 0.1.0.0

The first release of WaveForm, the desktop app for the StaticTrapeze visualizer.

- One window: songs on the left (covers, search, selection), the look in the middle (Fits each song, Default, Pick,
  with every visual rendered on the song), Render on the right with live progress, Stop, and the finished videos.
- Settings: find drops on or off, camera, kick brightness and drop flash, the default look and its colours, the ring,
  the title card, quality, fades, folders. Saved at once.
- Drops: a song on a timeline; place main drops (the ring and the flash) and soft drops (the flash only) by hand, listen
  round each one.
- Self-contained: the engine, its own Python 3.14 and ffmpeg 8.0.1 are installed with it, for the current user only.
- Updates itself from GitHub releases; each update is checked against a signed manifest before it installs.
