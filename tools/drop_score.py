r"""How well the drop finder does on its own: every song analysed WITHOUT its list in config.toml
[drops], and what it finds set against that list (the owner's, by ear). Run it after any change to
analyze._drops_from, _beat_grid, _drums or _find_drops.

    python tools\drop_score.py                 # every song that has a list
    python tools\drop_score.py "Song,Song"     # only these

A main drop counts as found when a drop starts within 0.1 s of it. 2026-12-08, against the list the
owner confirmed on the third check: 75 of 78 main drops found, 74 of them with the ring, and two
rings where the list has no main drop (both in Weightless).
"""
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
from stviz.analyze import analyze                                 # noqa: E402

from stviz.config import load as _load_cfg  # noqa: E402
cfg = _load_cfg()                                                # config.toml, then user.json; "~" expanded
want = {s.strip().lower() for s in sys.argv[1].split(",")} if len(sys.argv) > 1 else None
n_main = n_found = n_ring = n_extra = 0
for path in sorted(Path(cfg["songs_dir"]).iterdir()):
    pins = cfg.get("drops", {}).get(path.stem)
    if not pins or (want and path.stem.lower() not in want):
        continue
    truth = [(float(str(x).lower().replace("soft", "").strip()), "soft" not in str(x).lower()) for x in pins]
    f = analyze(str(path), trim=cfg["timing"]["trim_silence"])
    notes = []
    for t, main in truth:
        hit = next((a for a, _ in f.drops if abs(a - t) <= 0.1), None)
        ring = hit is not None and any(abs(r - hit) < 0.02 for r in f.rings)
        if main:
            n_main, n_found, n_ring = n_main + 1, n_found + (hit is not None), n_ring + ring
            if hit is None:
                notes.append(f"missed {t:.2f}")
            elif not ring:
                notes.append(f"{t:.2f} found without its ring")
        elif ring:
            notes.append(f"ring on the soft drop {t:.2f}")
    for r in f.rings:
        if not any(abs(r - t) <= 0.1 for t, _ in truth):
            notes.append(f"ring at {r:.2f}, not in the list")
    n_extra += sum(1 for r in f.rings if not any(abs(r - t) <= 0.1 and main for t, main in truth))
    print(f"{'  ' if not notes else '!!'} {path.stem:28s} {'; '.join(notes)}", flush=True)
print(f"{n_found} of {n_main} main drops found, {n_ring} with the ring; {n_extra} rings where the list has no main drop")
