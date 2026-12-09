"""The engine's JSON interface (stviz/api.py), driven the way the desktop app drives it: as a child process, JSON
over pipes. Renders one 26 s synthetic song at draft quality into a temp folder. It runs on a copy of the engine in a
temp folder, so this folder's user.json and looks.json are never touched, whatever the app does meanwhile.

    python tests\api_test.py
"""
import json, os, shutil, subprocess, sys, tempfile, wave
from pathlib import Path
import numpy as np
SRC = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(SRC))
from stviz import analyze as A                                    # noqa: E402
_copy = tempfile.TemporaryDirectory()
ROOT = Path(_copy.name) / "engine"
for name in ("stviz", "shaders", "assets"):
    shutil.copytree(SRC / name, ROOT / name, ignore=shutil.ignore_patterns("__pycache__"))
for name in ("config.toml", "palettes.json"):
    shutil.copy2(SRC / name, ROOT / name)
PY = sys.executable
env = dict(os.environ, PYTHONPATH=str(ROOT))
def call(cmd, req=None):
    r = subprocess.run([PY, "-m", "stviz.api", cmd], input=None if req is None else json.dumps(req).encode(), capture_output=True, cwd=str(ROOT), env=env)
    lines = [json.loads(l) for l in r.stdout.decode("utf-8").splitlines() if l.strip()]
    return r.returncode, lines, r.stderr.decode("utf-8", "replace")
code, out, err = call("info")
i = out[0]
print("info: exit", code, "| api", i["api"], "| songs", len(i["songs"]), "| done", sum(s["done"] for s in i["songs"]), "| visuals", [(v["id"], v["kind"]) for v in i["visuals"]][:6], "...",
      "| quality", i["quality"], "| settings", i["settings"], "| problems", i["problems"])
assert code == 0 and len(out) == 1 and i["songs"] and not i["problems"], err
assert all(s["seconds"] > 0 for s in i["songs"]) and set(i["estimate"]) == set(i["qualities"]), i["estimate"]
code, out, err = call("render", {"songs": ["No Such Song"]})
print("bad job: exit", code, out)
assert code == 2 and out[0]["event"] == "error"
code, out, err = call("settings", {"react": {"camera": 9}})
print("bad setting: exit", code, out)
assert code == 2
with tempfile.TemporaryDirectory() as d:
    d = Path(d); (d / "songs").mkdir()
    pcm = (np.clip(A.synth_song()[: 48000 * 26], -1, 1) * 32767).astype("<i2")
    with wave.open(str(d / "songs" / "Api Test.wav"), "wb") as w:
        w.setnchannels(2); w.setsampwidth(2); w.setframerate(48000); w.writeframes(pcm.tobytes())
    job = {"songs": "all", "look": "default_v3", "quality": "draft",
           "settings": {"songs_dir": str(d / "songs"), "output_dir": str(d / "out"), "timing": {"drops": False}, "react": {"camera": 0.5}}}
    code, out, err = call("render", job)
    kinds = [e.get("event") for e in out]
    print("render: exit", code, "| events", [k for n, k in enumerate(kinds) if k != "progress" or n < 4], "| progress events", kinds.count("progress"))
    print("  plan:", out[0]); print("  look:", next(e for e in out if e.get("event") == "look"))
    print("  done:", next((e for e in out if e.get("event") == "done"), None)); print("  end:", out[-1])
    assert code == 0 and kinds[0] == "plan" and kinds[-1] == "end" and "done" in kinds and out[-1]["rendered"] == 1, err[-800:]
    assert next(e for e in out if e.get("event") == "look")["drops"] == [], "drops were found with drop finding off"
    assert (d / "out" / "Api Test.mp4").stat().st_size > 20000
    code, out, err = call("still", {"song": str(d / "songs" / "Api Test.wav"), "look": "default_v2", "at": 21, "width": 480, "height": 270, "out": str(d / "pic" / "v2.png")})
    print("still: exit", code, out)
    assert code == 0 and Path(out[0]["path"]).stat().st_size > 5000, err[-800:]
    items = [{"look": "emblem", "at": "calm", "out": str(d / "pic" / "a.jpg")}, {"look": "no_such_visual", "at": "drop", "out": str(d / "pic" / "b.jpg")},
             {"look": "default_v3", "at": "drop", "out": str(d / "pic" / "c.jpg")}]
    code, out, err = call("still", {"song": str(d / "songs" / "Api Test.wav"), "width": 320, "height": 180, "items": items})
    print("stills: exit", code, [(o["look"], o["at"], bool(o["path"])) for o in out])
    assert code == 0 and len(out) == 3 and out[0]["path"] and out[1]["path"] is None and out[2]["path"], err[-800:]
    # Songs added from anywhere (dropped on the app) are listed beside the songs folder's and only read; one in the
    # videos folder is left out (its video would be written over it); a songs folder that does not exist is then no
    # problem. In the copy's user.json, put back afterwards.
    shutil.copy2(d / "songs" / "Api Test.wav", d / "Elsewhere Song.wav")
    shutil.copy2(d / "songs" / "Api Test.wav", d / "out" / "In Videos.wav")
    code, out, err = call("settings", {"songs_dir": str(d / "no such folder"), "output_dir": str(d / "out"),
                                       "added_songs": [str(d / "Elsewhere Song.wav"), str(d / "out" / "In Videos.wav"), str(d / "gone.wav")]})
    assert code == 0, (out, err[-800:])
    code, out, err = call("info")
    added = [(s["title"], s["added"]) for s in out[0]["songs"]]
    print("added songs:", added, "| problems", out[0]["problems"])
    assert code == 0 and added == [("Elsewhere Song", True)] and not out[0]["problems"], (added, out[0]["problems"], err[-800:])
    code, out, _ = call("settings", {"added_songs": "not a list"})
    assert code == 2, out
    # Cleared in the app: no folder and no songs is an empty list, not a problem.
    code, out, err = call("settings", {"songs_dir": "", "added_songs": [], "output_dir": str(d / "out")})
    assert code == 0, (out, err[-800:])
    code, out, err = call("info")
    print("cleared:", out[0]["songs_dir"], len(out[0]["songs"]), out[0]["problems"])
    assert code == 0 and out[0]["songs_dir"] == "" and out[0]["songs"] == [] and not out[0]["problems"], (out, err[-800:])
    call("settings", {})
# The drop timeline, on a real song (read only); saving drops goes to the copy's user.json.
USER = ROOT / "user.json"
if True:
    title = i["songs"][0]["title"]
    code, out, err = call("timeline", {"song": title, "points": 400})
    tl = out[0]
    print("timeline:", code, tl["title"], tl["seconds"], len(tl["level"]), "hits", len(tl["hits"]), "found", tl["found"], "pinned", tl["pinned"], tl["source"])
    assert code == 0 and len(tl["level"]) == 400 and tl["hits"] and max(tl["level"]) == 1.0, err[-800:]
    code, out, err = call("drops", {"song": title, "drops": [30.5, "60 soft"]})
    print("drops:", code, out)
    assert code == 0 and out[0]["pinned"] == [30.5, "60.00 soft"] and out[0]["source"] == "app", err[-800:]
    code, out, _ = call("settings", {"react": {"camera": 0.9}})
    assert json.loads(USER.read_text(encoding="utf-8"))["drops"][title] == [30.5, "60.00 soft"], "settings dropped the drops"
    code, out, _ = call("drops", {"song": title, "drops": [99999]})
    assert code == 2 and "outside" in out[0]["message"], out
    code, out, _ = call("drops", {"song": title, "drops": None})
    assert code == 0 and out[0]["source"] != "app", out
    with tempfile.TemporaryDirectory() as d:
        code, out, err = call("audio", {"song": title, "start": 20, "seconds": 3, "out": str(Path(d) / "a.wav")})
        print("audio:", code, out)
        assert code == 0 and Path(out[0]["path"]).stat().st_size > 500000, err[-800:]
    # A chosen value stays chosen; moved back to config.toml's, it is let go; a quality that no longer exists is let go.
    call("settings", {"video": {"quality": "draft"}})
    assert json.loads(USER.read_text(encoding="utf-8")).get("video") == {"quality": "draft"}
    call("settings", {"video": {"quality": i["quality"]}})
    assert "video" not in json.loads(USER.read_text(encoding="utf-8")), "moving back to the default did not un-pin"
    code, out, _ = call("settings", {"video": {"quality": "gone_in_an_update"}})
    assert code == 0 and "video" not in json.loads(USER.read_text(encoding="utf-8")), out
shutil.rmtree(_copy.name, ignore_errors=True)
print("API OK")
