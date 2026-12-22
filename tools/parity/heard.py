r"""What the Python analysis works out of one song, step by step, as named arrays (docs/RUST_PORT_PLAN.md 4.3): every
intermediate of listen() that the Rust port reproduces, then drop_part() and project() at 60 and 30 fps. On the
rust-engine branch only; it goes at the switch.

  python tools\parity\heard.py <song file or "synthetic"> <out folder>     # writes <out>\index.json and its .bin files
  python tools\parity\heard.py --compare <python folder> <rust folder>      # each array against the other's

The trace calls stviz's own helpers in _listened's order and checks its end against analyze.listen itself, so it cannot
drift from the engine. An array keeps its dtype: the Rust port must make it in the same precision.
"""
from __future__ import annotations

import json
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from stviz import analyze as A  # noqa: E402


class Out:
    """Named arrays, written as raw little-endian files with their dtype and shape in index.json."""

    def __init__(self, folder: Path):
        self.folder, self.index = Path(folder), {}
        self.folder.mkdir(parents=True, exist_ok=True)
        for old in self.folder.glob("*.bin"):
            old.unlink()

    def put(self, name: str, value) -> None:
        if isinstance(value, (bool, int, float, str, list, dict, tuple)) or value is None:
            self.index[name] = {"value": value}
            return
        a = np.ascontiguousarray(value)
        if a.dtype == np.float16:
            a = a.astype(np.float32)
        fn = name.replace("/", "_") + ".bin"
        a.tofile(self.folder / fn)
        self.index[name] = {"dtype": a.dtype.str, "shape": list(a.shape), "file": fn}

    def close(self) -> None:
        (self.folder / "index.json").write_text(json.dumps(self.index, indent=1), encoding="utf-8")


def trace(pcm: np.ndarray, out: Out) -> A.Heard:
    """_listened's steps with every intermediate kept (stviz/analyze.py listen and _listened, in order)."""
    fps, hop, mono = A.RATE, A.HOP, pcm.mean(1)
    n = int(np.ceil(len(mono) / hop))
    out.put("mono", mono)
    out.put("n", n)
    with ThreadPoolExecutor(max_workers=3) as pool:
        beat_job = pool.submit(A._hits, mono)
        short_job = pool.submit(A._stft, mono, 2048, hop, n)
        lp_job = pool.submit(np.convolve, mono, np.ones(96, np.float32) / 96, "same")
        perc_f, lowrise_f, pdb_f = A._fine_curves(mono)
        out.put("fine/perc", perc_f)
        out.put("fine/lowrise", lowrise_f)
        out.put("fine/punch", pdb_f)
        NF = 4096
        pw = A._stft(mono, NF, hop, n) ** 2
        out.put("pw", pw)
        freqs = np.fft.rfftfreq(NF, 1 / A.SR)
        W, centers = A._band_matrix(NF)
        bands, tilt = pw @ W.T, 3.0 * np.log2(centers / 1000.0)
        db = 10 * np.log10(bands + 1e-12) + tilt
        out.put("db", db)
        ref_g = np.percentile(db, 98)
        spec = A._picture(db, ref_g)
        apart = A._bass_apart(bands, centers, A._low_spectrum(mono, n))
        out.put("apart", apart)
        k = apart.shape[1]
        lows = spec[:, :k + 1].astype(np.float32)
        spec[:, :k + 1] = A._picture(np.concatenate([apart + tilt[:k], db[:, k:k + 2]], 1), ref_g)[:, :k + 1]
        out.put("spec_full", spec)

        def level(lo, hi, rng):
            d = 10 * np.log10(pw[:, (freqs >= lo) & (freqs < hi)].mean(1) + 1e-12)
            return np.clip((d - np.percentile(d, 98) + rng) / rng, 0, 1).astype(np.float32), d
        bass_raw, _ = level(30, 150, 24)
        mid_raw, _ = level(250, 2000, 30)
        high_raw, _ = level(4000, 16000, 30)
        level_raw, level_db = level(30, 16000, 36)
        for k, v in (("bass_raw", bass_raw), ("mid_raw", mid_raw), ("high_raw", high_raw), ("level_raw", level_raw), ("level_db", level_db)):
            out.put(k, v)
        NS = 2048
        ms = short_job.result()
        out.put("ms", ms)
        fs = np.fft.rfftfreq(NS, 1 / A.SR)
        scale = np.percentile(ms, 99.9) + 1e-9
        out.put("scale", np.asarray(scale))
        _, _, ko = A._onsets(ms, fs, 30, 150, fps, scale)
        hp, ha, ho = A._onsets(ms, fs, 2000, 10000, fps, scale)
        for k, v in (("ko", ko), ("hp", hp), ("ha", ha), ("ho", ho)):
            out.put(k, v)
        hits = A._drums(ms, fs, fps, scale)
        out.put("drums", hits)
        beat = beat_job.result()
        out.put("beat", beat)
        perc = A._gauss(ko + ho, 0.5 * fps)
        out.put("perc_gauss", perc)
        perc = np.clip(perc / (np.percentile(perc, 95) + 1e-9), 0, 1.3)
        out.put("perc", perc)
        e_raw = 0.35 * level_raw + 0.30 * bass_raw + 0.35 * perc
        out.put("e_raw", e_raw)
        e_fast, e_slow = A._gauss(e_raw, 0.1 * fps), A._gauss(e_raw, 1.0 * fps)
        out.put("e_fast_gauss", e_fast)
        out.put("e_slow_gauss", e_slow)
        lo, hi = np.percentile(e_slow, [10, 98])
        e_fast, e_slow = [np.clip((x - lo) / max(hi - lo, 1e-6), 0, 1) for x in (e_fast, e_slow)]
        out.put("e_fast", e_fast)
        out.put("e_slow", e_slow)
        loud = np.flatnonzero(level_db > np.percentile(level_db, 98) - 50)
        n_out = min(n, int(loud[-1] + 2.0 * fps)) if len(loud) else n
        out.put("n_out", n_out)
        secs = [(a, min(b, n_out)) for a, b in A._find_drops(e_fast, e_slow, fps, n) if a < n_out - 4 * fps]
        out.put("secs", [[int(a), int(b)] for a, b in secs])
        s = {
            "bass": A._env(bass_raw, fps, 0.010, 0.20), "mid": A._env(mid_raw, fps, 0.020, 0.25),
            "high": A._env(high_raw, fps, 0.010, 0.18), "level": A._env(level_raw, fps, 0.020, 0.30), "energy": e_slow,
            "flow": np.cumsum((0.4 + 1.2 * A._gauss(e_fast, 0.25 * fps)) / fps).astype(np.float32),
            "loud": A._loudness(pw, freqs, fps),
        }
        for k, v in s.items():
            out.put("s_full/" + k, v)
        s = {k: np.ascontiguousarray(v[:n_out], np.float32) for k, v in s.items()}
        onsets = np.stack([hp, ha], 1).astype(np.float32).reshape(-1, 2)
        lp = lp_job.result()
        out.put("lp", lp)
        curves = A._drop_curves(pw, freqs)
        for k, v in zip(("pl", "bs", "sub", "air"), curves):
            out.put("curve/" + k, v)
        pad = 4096
        h = A.Heard(n=n, n_out=n_out, spec=spec[:n_out].astype(np.float32), lows=np.ascontiguousarray(lows[:n_out]), s=s,
                    hits=np.ascontiguousarray(beat[A.frames_at(beat[:, 0], A.FINE, A.RATE) < n_out]),
                    onsets=onsets[onsets[:, 0] < n_out], secs=secs, drums=hits, curves=curves,
                    _pcm=np.pad(pcm, ((pad, pad + hop), (0, 0))), _lp=np.pad(lp, (pad, pad + hop)),
                    _peak=float(np.percentile(np.abs(pcm), 99.9) * 1.1 + 1e-9))
    put_heard(out, h)
    ref_h = A.listen(pcm)                                          # the trace is the engine's own: checked
    for k in ("n", "n_out", "secs"):
        assert getattr(ref_h, k) == getattr(h, k), k
    for k in ("spec", "lows", "hits", "onsets", "drums", "_lp"):
        assert np.array_equal(getattr(ref_h, k), getattr(h, k)), k
    assert all(np.array_equal(ref_h.s[k], h.s[k]) for k in h.s) and ref_h._peak == h._peak
    assert all(np.array_equal(a, b) for a, b in zip(ref_h.curves, h.curves))
    return h


def put_heard(out: Out, h: A.Heard) -> None:
    out.put("heard/n", h.n)
    out.put("heard/n_out", h.n_out)
    out.put("heard/spec", h.spec)
    out.put("heard/lows", h.lows)
    for k, v in h.s.items():
        out.put("heard/s/" + k, v)
    out.put("heard/hits", h.hits)
    out.put("heard/onsets", h.onsets)
    out.put("heard/secs", [[int(a), int(b)] for a, b in h.secs])
    out.put("heard/drums", h.drums)
    out.put("heard/peak", h._peak)


def put_part_and_features(out: Out, h: A.Heard, drops_at=None) -> None:
    part = A.drop_part(h, drops_at)
    out.put("part", json.loads(json.dumps(part)))
    for fps in (60, 30):
        f = A.project(h, part, fps)
        out.put(f"f{fps}/n", f.n)
        for k, v in f.s.items():
            out.put(f"f{fps}/s/{k}", v)
        out.put(f"f{fps}/events", [[int(a), int(b), bool(m)] for a, b, m in f.events])
        out.put(f"f{fps}/hits", f.hits)
        out.put(f"f{fps}/hit_ticks", f.hit_ticks)
        from stviz import badge, gl
        tab = gl.hit_table(f)
        out.put(f"f{fps}/table", tab)
        tab2 = gl.hit_table(f, 0.7, 0.3, 0.75)
        out.put(f"f{fps}/table_soft", tab2)
        out.put(f"f{fps}/kick_push", gl.kick_push(tab2, f, 0.7))
        mo, wts = badge.motion(f, tab)
        out.put(f"f{fps}/badge_motion", mo)
        out.put(f"f{fps}/badge_weights", wts)
        if fps == 60:                                              # Voltage's u_discharge, on its own ticks
            from stviz import voltage
            out.put("f60/discharge", voltage.timeline(f, wts))
        out.put(f"f{fps}/clock", gl.clock(f))
        out.put(f"f{fps}/clock_paced", gl.clock(f, (0.16, 0.34, 0.92)))
        at = np.arange(0, f.n, 5)
        ka = [gl.hits_at(tab2, int(i), fps, 4.8) for i in at]
        out.put(f"f{fps}/hits_at_kick", np.array([k for k, _, _ in ka], np.float64))
        out.put(f"f{fps}/hits_at_zoom", np.array([z for _, _, z in ka], np.float64))
        out.put(f"f{fps}/hits_at_rows", np.stack([r for _, r, _ in ka]))
        out.put(f"f{fps}/dip", np.array([gl.dip_at(tab, int(i), fps, wts) for i in at], np.float64))
        b = f.beats
        out.put(f"f{fps}/beats", {"grid": None if b.grid is None else [float(v) for v in b.grid], "start": float(b.start),
                                  "pieces": None if b.pieces is None else [None if p is None else [float(v) for v in p] for p in b.pieces]})


def compare(py: Path, rs: Path) -> int:
    """Each array of the Python folder against the Rust one's: identical, or how far apart. Exit 1 if any differs."""
    a = json.loads((py / "index.json").read_text(encoding="utf-8"))
    b = json.loads((rs / "index.json").read_text(encoding="utf-8"))
    bad = 0
    for name, ea in a.items():
        eb = b.get(name)
        if eb is None:
            print(f"  {name:<24} missing in the Rust dump")
            continue
        if "value" in ea or "value" in eb:
            same = ea.get("value") == eb.get("value")
            print(f"  {name:<24} {'=' if same else 'DIFFERS: ' + json.dumps(ea.get('value'))[:80] + ' / ' + json.dumps(eb.get('value'))[:80]}")
            bad += not same
            continue
        x = np.fromfile(py / ea["file"], ea["dtype"]).reshape(ea["shape"])
        y = np.fromfile(rs / eb["file"], eb["dtype"]).reshape(eb["shape"])
        if ea["dtype"] != eb["dtype"] or x.shape != y.shape:
            print(f"  {name:<24} DIFFERS: {ea['dtype']} {list(x.shape)} / {eb['dtype']} {list(y.shape)}")
            bad += 1
            continue
        if np.array_equal(x, y, equal_nan=True):
            print(f"  {name:<24} identical")
            continue
        d = np.abs(x.astype(np.float64) - y.astype(np.float64))
        first = np.unravel_index(int(np.argmax(d > 0)), d.shape)
        print(f"  {name:<24} max diff {float(np.nanmax(d)):.3g}, {int((d > 0).sum())} of {d.size} differ, first at {tuple(int(v) for v in first)}"
              f" ({x[first]!r} / {y[first]!r})")
        bad += 1
    for name in b:
        if name not in a:
            print(f"  {name:<24} only in the Rust dump")
    return 1 if bad else 0


def main() -> None:
    if len(sys.argv) == 4 and sys.argv[1] == "--compare":
        sys.exit(compare(Path(sys.argv[2]), Path(sys.argv[3])))
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    song, folder = sys.argv[1], Path(sys.argv[2])
    pcm = A.synth_song() if song == "synthetic" else A.decode(song)
    out = Out(folder)
    h = trace(pcm, out)
    put_part_and_features(out, h)
    out.close()
    print(f"{folder}: {len(out.index)} arrays")


if __name__ == "__main__":
    main()
