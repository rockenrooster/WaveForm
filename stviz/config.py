"""The settings every entry point runs with: config.toml, then user.json, then what the caller overrides.

config.toml is written by hand and keeps its comments. user.json (project folder, optional) is written by
programs: the desktop app saves the owner's choices there, in the same shape as config.toml (only the keys it
changes). overrides is one run's own choices (a job from the app). Later sources win; tables merge key by key,
lists and plain values are replaced whole.
"""
from __future__ import annotations

import json
import os
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Keys added after config.toml was first written, with the value that changes nothing.
DEFAULTS = {
    "timing": {"drops": True},                                   # false: no drop finding at all (no rings, flashes, builds)
    "react": {"camera": 1.0, "kick_light": 1.0, "flash": 1.0},   # multipliers on the house reactions (gl.HOUSE)
    "look": {"default": "emblem", "emblem_colors": "cover"},
}


def merge(base: dict, over: dict) -> dict:
    """over laid on base, in place: tables key by key, everything else replaced."""
    for k, v in over.items():
        if isinstance(v, dict) and isinstance(base.get(k), dict):
            merge(base[k], v)
        else:
            base[k] = v
    return base


def load(overrides: dict | None = None, root: Path | None = None) -> dict:
    """The settings as a dict. Raises OSError / tomllib.TOMLDecodeError / ValueError (a broken user.json)."""
    root = Path(root or ROOT)
    cfg = merge({k: dict(v) for k, v in DEFAULTS.items()}, tomllib.loads((root / "config.toml").read_text(encoding="utf-8")))
    user = root / "user.json"
    if user.is_file():
        merge(cfg, json.loads(user.read_text(encoding="utf-8")))
    if overrides:
        merge(cfg, overrides)
    for k in ("songs_dir", "output_dir"):                       # "~/Videos/..." works on any machine
        if isinstance(cfg.get(k), str):
            cfg[k] = os.path.normpath(os.path.expanduser(cfg[k]))
    return cfg
