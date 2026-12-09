r"""Plan the look of every song with the mood picker and write it into its sidecar (with the raw
mood measures), so a batch renders exactly this list with `python -m stviz --all --keep-look`.
Analyses every song at 60 fps (about 2 minutes). Pins ([look.pin]) and title pairing come from
config.toml; the ring comes from each scene's own "rings" list. To re-plan without analysing
again, use tools/replan_looks.py.

    python tools\plan_looks.py
"""
import json, random, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
from stviz import cover, looks  # noqa: E402
from stviz.analyze import analyze  # noqa: E402
from stviz.mood import measure, place  # noqa: E402
from stviz.config import load as _load_cfg  # noqa: E402
cfg = _load_cfg()                                                # config.toml, then user.json; "~" expanded
songs = sorted(p for p in Path(cfg["songs_dir"]).iterdir() if p.suffix.lower() == ".mp4")
state, rng, rows = {}, random.Random(2026), []
for song in songs:
    f = analyze(str(song), 60, trim=True)
    art = cover.load(str(song))
    m = measure(f, art)
    mood = place(m)
    look = looks.choose(song.stem, bool(f.drops), cfg, state, rng, mood=mood)
    side = ROOT / "output" / f"{song.stem}.look.json"
    old = json.loads(side.read_text(encoding="utf-8")) if side.exists() else {}
    old.update(main=look.main, drop=None, circle=look.circle, palette="cover", colors=cover.palette(art), seed=look.seed,
               mood=look.mood, measures={k: round(v, 4) for k, v in m.items()},
               drops=[list(d) for d in f.drops], duration=f.duration)
    side.write_text(json.dumps(old), encoding="utf-8")
    rows.append((song.stem, mood, look.main, look.circle.removeprefix("circle_")))
    print(f"{song.stem:28s} energy {mood[0]:.2f}  bright {mood[1]:.2f}   {look.main:10s} + {rows[-1][3]}", flush=True)
looks.save_state(ROOT / "state.json", state)
from collections import Counter
print("scenes", Counter(r[2] for r in rows).most_common())
print("circles", Counter(r[3] for r in rows).most_common())
mains = [k for k, v in looks.gl.manifest().items() if "main" in v["roles"]]
unused = [k for k in mains if k not in {r[2] for r in rows}]
twice = [(a[0], b[0]) for a, b in zip(rows, rows[1:]) if a[2] == b[2]]
print("unused scenes:", unused or "none", "| most uses:", Counter(r[2] for r in rows).most_common(1)[0][1],
      "| same scene back to back:", twice or "none")
