"""ffmpeg sink: raw RGB frames in, YouTube-ready MP4 out."""
from __future__ import annotations

import subprocess


def audio_codec(path: str) -> str:
    r = subprocess.run(["ffprobe", "-v", "error", "-select_streams", "a:0", "-show_entries", "stream=codec_name",
                        "-of", "csv=p=0", path], capture_output=True, text=True)
    return r.stdout.strip()


def open_encoder(out: str, w: int, h: int, fps: int, audio: str, duration: float, start: float = 0.0,
                 crf: int = 16, preset: str = "medium") -> subprocess.Popen:
    """Popen whose stdin takes w*h*3 bytes per frame (RGB, top row first). Close stdin, then wait().

    - H.264 High, yuv420p, closed GOP of fps/2, 2 B-frames, +faststart: YouTube's upload spec.
    - The scale filter is told BT.709 + limited range explicitly (older ffmpeg converts RGB
      with the BT.601 matrix by default and every colour comes out slightly wrong).
    - setparams tags the frames. On ffmpeg 7+ the -color_primaries / -color_trc output options
      alone leave the stream tagged "unknown" (checked with ffprobe on ffmpeg 8.0.1).
    - AAC audio is stream-copied (no second lossy generation); anything else becomes AAC 384k.
    - duration is always passed: it also trims the silence the old pipeline padded on.
    """
    acodec = ["copy"] if audio_codec(audio) == "aac" else ["aac", "-b:a", "384k"]
    cmd = ["ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
           "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{w}x{h}", "-r", str(fps), "-i", "-",
           "-ss", f"{start:.3f}", "-i", audio,
           "-map", "0:v:0", "-map", "1:a:0",
           "-vf", "scale=out_color_matrix=bt709:out_range=tv:flags=accurate_rnd+full_chroma_int,format=yuv420p,"
                  "setparams=range=tv:colorspace=bt709:color_primaries=bt709:color_trc=bt709",
           "-c:v", "libx264", "-preset", preset, "-crf", str(crf), "-g", str(fps // 2), "-bf", "2",
           "-c:a", *acodec, "-t", f"{duration:.3f}", "-movflags", "+faststart", out]
    # Own process group: Ctrl+C in the console reaches only Python, which then kills ffmpeg and
    # deletes the partial file. Otherwise ffmpeg dies first and the failed write can look like
    # an ordinary encoder error, and the batch would carry on to the next song.
    return subprocess.Popen(cmd, stdin=subprocess.PIPE, creationflags=getattr(subprocess, "CREATE_NEW_PROCESS_GROUP", 0))
