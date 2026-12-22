"""The lyric timing of both engines (docs/RUST_PORT_PLAN.md, phase 6): faster-whisper in Python against waveform-speech.exe, on the
model already downloaded.

    python tools/parity/speech.py --exe speech/target/release/waveform-speech.exe --songs <songs folder> [--songs ...]
           [--hear 3] [--only "Title,Title"] [--skip "Title,Title"] [--threads 4]

First, quick: the tokens of every written line in the songs' tags and of made-up ones, and the spectrogram of two songs. Then
(--hear N, minutes a song on every core) N songs heard and their lines placed by both, and the LRC each makes of it. The written
lyrics are the songs' own: nothing of them is printed or kept.

A passage Whisper cannot make sense of is sampled at random (a temperature above 0). Both get the same seed (waveform-speech.exe
always has it, Python here only), so those are compared too.
"""
import argparse, functools, json, os, random, subprocess, sys, tempfile, time
from pathlib import Path
import numpy as np

SRC = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(SRC))
from stviz import timing as T                                     # noqa: E402
print = functools.partial(print, flush=True)
LIBRARY = SRC / ".venv" / "Lib" / "site-packages" / "ctranslate2"


class Rust:
    """waveform-speech.exe as the engine drives it."""

    def __init__(self, exe: Path, song: Path, language, threads=4):
        self.p = subprocess.Popen([str(exe), str(LIBRARY), str(T.model_dir())], stdin=subprocess.PIPE, stdout=subprocess.PIPE, encoding="utf-8")
        self.seconds = self.ask({"do": "open", "song": str(song), "language": language, "threads": threads})["seconds"]

    def ask(self, req: dict) -> dict:
        self.p.stdin.write(json.dumps(req) + "\n")
        self.p.stdin.flush()
        while True:
            got = json.loads(self.p.stdout.readline())
            if "error" in got:
                raise RuntimeError(got["error"])
            if "frac" not in got:
                return got

    def close(self):
        self.p.stdin.close()
        self.p.wait()


def tokens(exe: Path, lines: list) -> int:
    import tokenizers
    from faster_whisper.tokenizer import Tokenizer
    from faster_whisper.transcribe import get_suppressed_tokens
    tok = Tokenizer(tokenizers.Tokenizer.from_file(str(T.model_dir() / "tokenizer.json")), True, task="transcribe", language="en")
    r = subprocess.run([str(exe), "tokens", str(T.model_dir())], input="".join(json.dumps(l) + "\n" for l in lines), capture_output=True, encoding="utf-8", check=True)
    got = [json.loads(l) for l in r.stdout.splitlines()]
    bad = got[0]["suppressed"] != list(get_suppressed_tokens(tok, [-1]))
    wrong = []
    for line, g in zip(lines, got[1:]):
        ids = tok.encode(line)
        words, parts = tok.split_to_word_tokens(ids)
        if g != {"ids": ids, "text": tok.decode(ids), "words": [[w, p] for w, p in zip(words, parts)]}:
            wrong.append(line)
    print(f"tokens: {len(lines) - len(wrong)} of {len(lines)} lines the same; the suppressed tokens {'DIFFER' if bad else 'the same'}")
    for line in wrong[:5]:
        print("   ", ascii(line)[:120] if len(line) < 60 else "(a long line)")
    return bad + len(wrong)


def spectrogram(exe: Path, song: Path) -> int:
    from faster_whisper.feature_extractor import FeatureExtractor
    want = FeatureExtractor(feature_size=128)(T._decode16k(song))
    rust = Rust(exe, song, "en")
    with tempfile.TemporaryDirectory() as d:
        shape = rust.ask({"do": "mel", "out": str(Path(d) / "mel.f32")})
        got = np.fromfile(Path(d) / "mel.f32", np.float32).reshape(shape["bands"], shape["frames"])
    rust.close()
    if got.shape != want.shape:
        print(f"{song.stem}: spectrogram {got.shape}, not {want.shape}")
        return 1
    off = np.abs(got.astype(np.float64) - want)
    print(f"{song.stem}: spectrogram {got.shape}, {100 * (got == want).mean():.3f} % the same to the bit, at most {off.max():.1e} apart")
    return int(off.max() > 1e-5)


def heard(exe: Path, song: Path, text: str, threads: int) -> tuple:
    """(what Python hears and makes of it, what Rust does): words, LRC, share heard, seconds taken."""
    out = []
    for name in ("python", "rust"):
        t0 = time.time()
        if name == "python":
            import ctranslate2
            ctranslate2.set_random_seed(0)
            os.cpu_count = lambda: 2 * threads                   # it takes half of them
            ear = T._Ear(song, text)
            seconds, lang = len(ear.audio) / 16000.0, ear.lang
        else:
            ear = Rust(exe, song, "en" if T._english(text) else None, threads)
            ear.hear = lambda say, e=ear: [tuple(w) for w in e.ask({"do": "hear"})["words"]]
            ear.place = lambda line, a, b, e=ear: (lambda w: None if w is None else [tuple(x) for x in w])(e.ask({"do": "place", "text": line, "t0": a, "t1": b})["words"])
            assert abs(ear.seconds - seconds) < 1e-9
        loaded = time.time() - t0
        words = ear.hear(lambda f: None)
        first = time.time() - t0 - loaded
        placed = []

        class Kept:                                              # time_lyrics() with these ears: its own words, its own lines
            def __init__(self, *a): self.audio = np.zeros(round(seconds * 16000), np.int8)
            def hear(self, say): return words
            def place(self, line, a, b):
                got = ear.place(line, a, b)
                placed.append((a, b, got))
                return got
        keep, T._Ear = T._Ear, Kept
        try:
            lrc, share = T.time_lyrics(song, text, title=song.stem)
        finally:
            T._Ear = keep
        out.append((words, placed, lrc, share, (loaded, first, time.time() - t0 - loaded - first)))
        if name == "rust":
            ear.close()
        else:
            del ear
    return lang, out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--exe", required=True); ap.add_argument("--songs", action="append", required=True)
    ap.add_argument("--hear", type=int, default=0); ap.add_argument("--only", default=""); ap.add_argument("--skip", default="")
    ap.add_argument("--threads", type=int, default=4)
    a = ap.parse_args()
    exe = Path(a.exe).resolve()
    # On a busy computer, at a low priority: threads that sleep while they wait for each other (not spin: 8 times as long), and
    # the model kept in memory (a process started in the background's mode has its pages taken away all the time).
    os.environ.setdefault("KMP_BLOCKTIME", "0")
    if sys.platform == "win32":
        import ctypes
        k, normal = ctypes.WinDLL("kernel32"), ctypes.c_uint32(5)
        k.GetCurrentProcess.restype = ctypes.c_void_p
        k.SetProcessInformation.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_void_p, ctypes.c_uint32]
        k.SetProcessInformation(k.GetCurrentProcess(), 0, ctypes.byref(normal), 4)
    songs = [p for d in a.songs for p in sorted(Path(d).iterdir()) if p.suffix.lower() in (".flac", ".mp3", ".m4a", ".mp4", ".wav")]
    texts = {p: T.tag_text(p) for p in songs}
    sung = [p for p in songs if texts[p] and not T.is_lrc(texts[p])]
    print(f"{len(songs)} songs, {len(sung)} with written lyrics in their tags")
    lines = [l for p in sung for l in T.written_lines(texts[p]) + [" " + l for l in T.written_lines(texts[p])]]
    rng = random.Random(3)
    signs = "abcdefghijklmnop'  .,!?-\"()’…éüñß漢字かな한국어🎵♪—\t\n0123456789"
    lines += ["".join(rng.choice(signs) for _ in range(rng.randint(0, 40))) for _ in range(3000)]
    bad = tokens(exe, lines)
    for p in sung[:2]:
        bad += spectrogram(exe, p)
    only, skip = ({t.strip().lower() for t in x.split(",") if t.strip()} for x in (a.only, a.skip))
    chosen = [p for p in sung if p.stem.lower() in only] if only else [p for p in sung if p.stem.lower() not in skip][: a.hear]
    apart, count = [], 0
    for p in chosen:
        lang, (py, rs) = heard(exe, p, texts[p], a.threads)
        same = [w[0] for w in py[0]] == [w[0] for w in rs[0]]
        off = [abs(x[k] - y[k]) for x, y in zip(py[0], rs[0]) for k in (1, 2)] if same else []
        apart += off
        count += 1
        lines_ = sum(x == y for x, y in zip(py[1], rs[1])) if len(py[1]) == len(rs[1]) else -1
        print(f"{p.stem} ({lang}): {len(py[0])} / {len(rs[0])} words heard, {'the same words' if same else 'NOT the same words'}"
              + (f", times up to {1000 * max(off, default=0):.0f} ms apart" if same else "")
              + f"; {lines_} of {len(py[1])} lines placed the same; the LRC {'identical' if py[2] == rs[2] else 'DIFFERS'}; heard {py[3]:.3f} / {rs[3]:.3f}; "
              + "load, hear, place: python " + ", ".join(f"{x:.0f}" for x in py[4]) + " s, rust " + ", ".join(f"{x:.0f}" for x in rs[4]) + " s")
        bad += not same or max(off, default=0) > 0.02 or py[2] != rs[2]
    if apart:
        print(f"{count} songs: {100 * np.mean(np.array(apart) <= 0.02):.2f} % of the times within 20 ms")
    print("the same" if not bad else f"{bad} differences")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
