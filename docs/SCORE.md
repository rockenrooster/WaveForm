# A song written down for another program

`waveform-engine score "<song>"` writes what WaveForm's looks feel of a song into a JSON file, frame by frame. A scene made in Unreal Engine,
Blender or anything else that reads JSON can then move with the music as the looks do.

    waveform-engine score "My Song"                              a song of the songs folder, by its title
    waveform-engine score "C:\music\my song.flac" --fps 30       any song file
    waveform-engine score "My Song" --out C:\scenes\song.json    where to (otherwise "<title>.score.json" in the current folder)

The app's engine does the same as `api score`: `{"song", "fps", "out"}` (docs/UI_PLAN.md, section 3). `fps` is 24, 25, 30, 50 or 60: give it the one
the other program renders at.

| Key | What it holds |
|---|---|
| `title`, `fps`, `frames`, `seconds` | the song, and the frames its video will have |
| `drums` | `[seconds, how strong, how much of a kick drum it is]` for each hit, the last two 0 to 1 |
| `drops` | `{"start", "end", "main"}` in seconds: the ones the song's videos have, those set by ear in the Drops sheet too |
| `parts` | `{"part", "start", "end"}` from the first frame to the last: `open`, `verse`, `build`, `drop`, `break`, `last` (the last of two drops or more), `end` |
| `curves` | a number for each frame, 0 to about 1: `level`, `bass`, `mid`, `high`, `energy`, `loud`, `kick`, `hit`, `build`, `impact` |

Times count from the song's first frame. `energy` is slow (a section's intensity), `level` is fast. `kick` and `hit` jump to their height on a hit and
fall off. `build` goes from 0 to 1 over the 8 seconds before a drop, and `impact` is 1 as it lands.

The format is jaserand-1985's, from their fork of WaveForm, so a scene made for one reads the other's files. The fork can also lay the finished
video of such a scene into a song's own (its look Footage); WaveForm cannot.
