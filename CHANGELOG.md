# Changelog

## 0.1.0.6

- A new app icon: a disc with a thin rim and a ring of bars that swell four times, drawn for each size so the small icons stay sharp.

## 0.1.0.5

- WaveForm has its own icon (a waveform cut through a disc) instead of the channel's emblem.
- Fixed: Ctrl+F (and Esc in the search box) froze the window; Remove on the last drop closed the app.
- Saving: opening a song's drops no longer holds up saves; a slider moved just after another no longer jumps back; settings you chose stay chosen when a later default happens to match them; settings, looks and pictures are written whole even when another part of the app is reading them.
- Render: the end line and Open folder stay above the list of finished songs; "Ended with an error" when it was not stopped, with Open log; Stop needs a real second click; Stop and close removes the half-made video; pictures stop for the render; the window title shows the progress and the taskbar flashes when it ends.
- Drops: Ctrl+Z undoes the last change; Listen plays the drop asked for, and a replaced song's clips are made again; an empty list in config.toml means no drops here too; moving drops updates the drop pictures.
- Looks: new looks are marked (new) and stay out of "Fits each song" until approved; pictures follow the colour, ring and drops settings after they are saved; long titles are cut with their full name on hover.
- The problem screen shows why a chosen folder was refused, and offers Reset the settings, Choose the videos folder and Open log; Reset in Settings asks first; a second WaveForm brings the first forward even while it renders; the window fits small screens on start.
- Releases: built and signed on separate machines, checked against the key the app trusts, after the engine and scene checks; release.ps1 stops on new files (use -AllowNew) and on commits with a private email.

## 0.1.0.4

- Videos go to your Videos folder (`Videos\WaveForm`) instead of the app's own folder; Settings → Folders changes it.
- New looks that arrive in later updates show in Pick first; "Fits each song" uses them once they are approved.
- Safer saving: settings and drops are written one at a time, in order, and pending changes are saved before WaveForm closes, renders or installs an update. Only settings you changed are kept, so later defaults still reach you.
- The videos folder can no longer be the songs folder (a video named like its song would replace it). A damaged looks.json stops a render instead of being overwritten; a damaged user.json can be reset from the problem screen and is kept as user.damaged.json.
- Render: Stop deletes the half-made video; a render that started while an update downloaded is not killed; Render waits until the last one has fully ended; the summary warns when the drive is too small.
- Drops: an empty list now means "no drops" for that song; Listen and the song arrows no longer play or load the wrong song; a note says when Find drops is off.
- Pictures: they follow the colour and ring settings and the song's drops, leave memory when another song is shown, pause while rendering, and a missing cover no longer keeps the window busy.
- Smaller fixes: songs made earlier get Play and Show in folder (right-click); long titles end in an ellipsis; the list scrolls smoothly; the window fits smaller screens; Esc closes lists first; panics on very short songs are gone.
- Releases are signed in their own step, so the signing key never meets the build tools.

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
