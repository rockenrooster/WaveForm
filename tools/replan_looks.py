r"""Re-plan every song's look from the measures tools/plan_looks.py saved in the sidecars, without
analysing the songs again (after changing scene moods in shaders/scenes or the yardstick in
stviz/mood.py). Writes the looks into the sidecars, for `python -m stviz --all --keep-look`.
Pins ([look.pin]) and title pairing come from config.toml; the ring comes from each scene's own
"rings" list.

    python tools\replan_looks.py
"""
import json
import random
import sys
import tomllib
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
from stviz import looks  # noqa: E402
from stviz.mood import place  # noqa: E402

from stviz.config import load as _load_cfg  # noqa: E402
cfg = _load_cfg()                                                # config.toml, then user.json; "~" expanded
state, rng, rows = {}, random.Random(2026), []
for side in sorted((ROOT / cfg["output_dir"]).glob("*.look.json")):
    d = json.loads(side.read_text(encoding="utf-8"))
    title = side.name.removesuffix(".look.json")
    mood = place(d["measures"])
    look = looks.choose(title, bool(d.get("drops")), cfg, state, rng, mood=mood)
    d.update(main=look.main, drop=None, circle=look.circle, palette="cover", seed=look.seed, mood=look.mood)
    side.write_text(json.dumps(d), encoding="utf-8")
    rows.append((title, mood, look.main, look.circle.removeprefix("circle_")))
    print(f"{title:28s} energy {mood[0]:.2f}  bright {mood[1]:.2f}   {look.main:10s} + {rows[-1][3]}")
looks.save_state(ROOT / "state.json", state)
print("scenes ", Counter(r[2] for r in rows).most_common())
print("circles", Counter(r[3] for r in rows).most_common())
