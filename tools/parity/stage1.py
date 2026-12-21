r"""Phase 1's third item (docs/RUST_PORT_PLAN.md section 5): the analysis' first stage on every song, the Rust engine's
against numpy's: the decode (identical), both STFTs, the band matrix and the band levels. Then whether the Rust STFTs
change anything listen() and the drop finder decide: Python's own analysis is run twice, once as it is and once handed
the Rust STFTs in place of its own, and every decision is compared (the drum hits, the onsets, the loud sections, the
drop finder's drum hits, the trim, the drops it finds).

  python tools\parity\stage1.py --songs "D:\Music\Music\Static Trapeze" --songs "D:\Music\Music\Sky Unfurled"
                                [--only "Song,Song"] [--keep]

The songs are only read. A song's arrays go to .cache\parity\stage1\<song> and are deleted after it (--keep keeps them);
the report is .cache\parity\stage1\report.json. Nothing of a song goes into git.
"""
from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
import time
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from stviz import analyze as A  # noqa: E402

EXE = ROOT / "engine" / "target" / "release" / "waveform-engine.exe"
EXTS = {".flac", ".mp3", ".wav", ".m4a", ".mp4", ".ogg", ".opus", ".aac", ".mkv", ".mov"}
OUT = ROOT / ".cache" / "parity" / "stage1"


def checksum(pcm: np.ndarray) -> tuple[int, int]:
    """The wrapping sum and the xor of the stereo frames read as 64-bit words, as the Rust tool works them out."""
    w = np.frombuffer(np.ascontiguousarray(pcm).tobytes(), np.uint64)
    return int(w.sum(dtype=np.uint64)), int(np.bitwise_xor.reduce(w)) if len(w) else 0


def numpy_stage(mono: np.ndarray, n: int):
    """_listened's first lines, as they are there."""
    long = A._stft(mono, 4096, A.HOP, n)
    pw = long ** 2
    freqs = np.fft.rfftfreq(4096, 1 / A.SR)
    W, centers = A._band_matrix(4096)
    db = 10 * np.log10(pw @ W.T + 1e-12) + 3.0 * np.log2(centers / 1000.0)

    def level(lo, hi, rng):
        d = 10 * np.log10(pw[:, (freqs >= lo) & (freqs < hi)].mean(1) + 1e-12)
        return np.clip((d - np.percentile(d, 98) + rng) / rng, 0, 1).astype(np.float32), d
    levels = [level(30, 150, 24), level(250, 2000, 30), level(4000, 16000, 30), level(30, 16000, 36)]
    short = A._stft(mono, 2048, A.HOP, n)
    return long, short, W, db, levels


def spec_diff(rust: np.ndarray, py: np.ndarray) -> dict:
    """How far an |STFT| is from numpy's: the largest difference against the song's largest value, and the relative
    difference of every value above a millionth of it (the 99.99th percentile and the worst)."""
    d = np.abs(rust.astype(np.float64) - py.astype(np.float64))
    top = float(py.max()) or 1.0
    big = py > 1e-6 * top
    rel = d[big] / py[big]
    return {"max_of_top": float(d.max() / top), "rel_p9999": float(np.percentile(rel, 99.99)) if rel.size else 0.0,
            "rel_max": float(rel.max()) if rel.size else 0.0, "identical": float((d == 0).mean())}


def decisions(pcm: np.ndarray, rust_long: np.ndarray, rust_short: np.ndarray) -> dict:
    """listen() and the finder's own drops (no list), with numpy's STFTs and with the Rust ones."""
    real = A._stft
    m = len(pcm)

    def handed(x, n_fft, hop, n):
        if hop == A.HOP and len(x) == m and n_fft in (4096, 2048):
            return (rust_long if n_fft == 4096 else rust_short).copy()
        return real(x, n_fft, hop, n)
    h_py = A.listen(pcm)
    A._stft = handed
    try:
        h_rs = A.listen(pcm)
    finally:
        A._stft = real
    def rows(a, b):
        """The same events on the same ticks (column 0); how far apart their values are (the other columns)."""
        a, b = np.asarray(a, np.float64), np.asarray(b, np.float64)
        if a.shape != b.shape or not np.array_equal(a[:, 0], b[:, 0]):
            return False, None
        return True, float(np.abs(a[:, 1:] - b[:, 1:]).max()) if a.size and a.shape[1] > 1 else 0.0
    (hits_same, hits_worst), (on_same, on_worst), (dr_same, dr_worst) = (rows(h_py.hits, h_rs.hits), rows(h_py.onsets, h_rs.onsets),
                                                                         rows(h_py.drums, h_rs.drums))
    same = {"n_out": h_py.n_out == h_rs.n_out, "hits": hits_same, "onsets": on_same, "secs": h_py.secs == h_rs.secs, "drums": dr_same}
    worst = {"spec": float(np.abs(h_py.spec.astype(np.float64) - h_rs.spec).max()) if h_py.spec.shape == h_rs.spec.shape else None,
             "hit_values": hits_worst, "onset_strengths": on_worst, "drum_values": dr_worst}
    for k in h_py.s:
        a, b = h_py.s[k], h_rs.s[k]
        worst[k] = float(np.abs(a.astype(np.float64) - b).max()) if a.shape == b.shape else None
    for k, (a, b) in zip(("pl", "bs", "sub", "air"), zip(h_py.curves, h_rs.curves)):
        worst["curve_" + k] = float(np.abs(np.asarray(a, np.float64) - b).max())
    p_py, p_rs = A.drop_part(h_py), A.drop_part(h_rs)
    same["drops"] = p_py["drops"] == p_rs["drops"] and p_py["rings"] == p_rs["rings"] and p_py.get("exact") == p_rs.get("exact")
    return {"same": same, "worst": worst, "drops_py": p_py["drops"], "drops_rs": p_rs["drops"]}


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--songs", action="append", required=True, help="a folder of songs (more than one: give it again)")
    ap.add_argument("--only", help="these titles only, comma separated")
    ap.add_argument("--keep", action="store_true", help="keep each song's arrays")
    a = ap.parse_args()
    if not EXE.is_file():
        sys.exit(f"{EXE} is missing: cargo build --release in engine\\")
    only = {s.strip() for s in a.only.split(",")} if a.only else None
    songs = sorted({p for d in a.songs for p in Path(d).iterdir() if p.suffix.lower() in EXTS and (only is None or p.stem in only)},
                   key=lambda p: p.stem.lower())
    if not songs:
        sys.exit("no songs found")
    OUT.mkdir(parents=True, exist_ok=True)
    report, worst = [], {}
    for song in songs:
        t0 = time.perf_counter()
        d = OUT / song.stem
        subprocess.run([str(EXE), "dev", "stage1", str(song), str(d)], check=True)
        ix = json.loads((d / "index.json").read_text(encoding="utf-8"))
        pcm = A.decode(str(song))
        mono = pcm.mean(1)
        n = int(np.ceil(len(mono) / A.HOP))
        r = {"song": song.stem, "seconds": round(len(mono) / A.SR, 1), "rust_seconds": ix["seconds"]}
        r["decode_identical"] = (ix["samples"], int(ix["sum"]), int(ix["xor"])) == (len(pcm), *checksum(pcm)) and ix["n"] == n
        long, short, W, db, levels = numpy_stage(mono, n)
        bins_l, bins_s = long.shape[1], short.shape[1]
        r_long = np.fromfile(d / "long.f32", np.float32).reshape(n, bins_l)
        r_short = np.fromfile(d / "short.f32", np.float32).reshape(n, bins_s)
        r_w = np.fromfile(d / "W.f32", np.float32).reshape(W.shape)
        r_db = np.fromfile(d / "db.f64", np.float64).reshape(db.shape)
        r_lv = np.fromfile(d / "levels.f32", np.float32).reshape(8, n)
        r["long"], r["short"] = spec_diff(r_long, long), spec_diff(r_short, short)
        r["W_identical"] = bool(np.array_equal(r_w, W))
        r["db_max_abs"] = float(np.abs(r_db - db).max())
        r["level_db_max_abs"] = [float(np.abs(r_lv[4 + k].astype(np.float64) - levels[k][1]).max()) for k in range(4)]
        r["level_raw_max_abs"] = [float(np.abs(r_lv[k].astype(np.float64) - levels[k][0]).max()) for k in range(4)]
        r["decisions"] = decisions(pcm, r_long, r_short)
        r["python_seconds"] = round(time.perf_counter() - t0, 1)
        report.append(r)
        same = r["decisions"]["same"]
        bad = [k for k, v in same.items() if not v]
        print(f"{song.stem[:30]:<30} decode {'=' if r['decode_identical'] else 'DIFFERS'}  W {'=' if r['W_identical'] else 'differs'}  "
              f"long rel p99.99 {r['long']['rel_p9999']:.1e} (worst {r['long']['max_of_top']:.1e} of top)  "
              f"short {r['short']['rel_p9999']:.1e}  db {r['db_max_abs']:.1e} dB  "
              f"decisions {'all the same' if not bad else 'DIFFER: ' + ', '.join(bad)}", flush=True)
        for k, v in r["decisions"]["worst"].items():
            if v is not None:
                worst[k] = max(worst.get(k, 0.0), v)
        if not a.keep:
            shutil.rmtree(d, ignore_errors=True)
    summary = {
        "songs": len(report),
        "decode_identical": sum(r["decode_identical"] for r in report),
        "W_identical": sum(r["W_identical"] for r in report),
        "long_rel_p9999_worst": max(r["long"]["rel_p9999"] for r in report),
        "long_max_of_top_worst": max(r["long"]["max_of_top"] for r in report),
        "short_rel_p9999_worst": max(r["short"]["rel_p9999"] for r in report),
        "db_max_abs_worst": max(r["db_max_abs"] for r in report),
        "level_db_max_abs_worst": max(max(r["level_db_max_abs"]) for r in report),
        "decisions_all_same": sum(all(r["decisions"]["same"].values()) for r in report),
        "decisions_differ": {r["song"]: [k for k, v in r["decisions"]["same"].items() if not v] for r in report
                             if not all(r["decisions"]["same"].values())},
        "worst_curve_difference_with_rust_stfts": worst,
    }
    (OUT / "report.json").write_text(json.dumps({"summary": summary, "songs": report}, indent=1), encoding="utf-8")
    print(json.dumps(summary, indent=1))


if __name__ == "__main__":
    main()
