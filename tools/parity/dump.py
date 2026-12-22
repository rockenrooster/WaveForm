"""The parity harness' Python half (docs/RUST_PORT_PLAN.md 4.3): what the Python engine works out, written where the
Rust engine's `dev compare` reads it. On the rust-engine branch only; it goes at the switch. It hooks into stviz from
outside and changes nothing in it.

  gpu   One frame of each look, as the graphics card was handed it: every texture write, uniform (its bytes), texture
        and framebuffer binding, blend switch and draw, in order (the GL trace), the textures as they stood before the
        frame, the programs' sources, and the frame read back. The Rust GPU stage replays the trace
        (waveform-engine dev gpu-replay) and must give the same frame.

  python tools\\parity\\dump.py gpu [--looks default_v4,nebula,magnetar,_smoke] [--res 1280x720] [--samples 4]
                                  [--at drop] [--out .cache\\parity\\synthetic\\python\\gpu]

  rng   numpy's random numbers as the engine draws them (SeedSequence, PCG64, integers, uniform, the noise
        texture's bytes) -> engine\fixtures\rng.json, a fixture the Rust tests read.

  np    numpy's sums, means and percentiles of reproducible arrays (default_rng(n).random(n), as float64 and float32)
        -> engine\fixtures\np.json.

  fft   numpy's rfft, irfft and |z| (float32 and float64) of reproducible arrays, as hashes -> engine\fixtures\fft.json.

The song is the synthetic one (analyze.synth_song) with a synthetic cover, so what this writes may be committed as a
test fixture. Never the owner's songs into git.
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from types import SimpleNamespace

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

import _moderngl  # noqa: E402
import moderngl  # noqa: E402

from stviz import analyze as A  # noqa: E402
from stviz import gl, preview  # noqa: E402

FLAGS = {moderngl.BLEND: "BLEND", moderngl.DEPTH_TEST: "DEPTH_TEST", moderngl.CULL_FACE: "CULL_FACE",
         moderngl.RASTERIZER_DISCARD: "RASTERIZER_DISCARD", moderngl.PROGRAM_POINT_SIZE: "PROGRAM_POINT_SIZE"}
MODES = {moderngl.TRIANGLES: "TRIANGLES", moderngl.POINTS: "POINTS"}


def synth_cover(n: int = 512) -> Image.Image:
    """The synthetic song's cover: colour and structure everywhere, the same on every machine (8-bit from float64)."""
    y, x = np.mgrid[0:n, 0:n] / (n - 1)
    r = 0.5 + 0.5 * np.sin(6.0 * x + 1.0)
    g = 0.5 + 0.5 * np.sin(5.0 * y + 2.0 * x)
    b = 0.5 + 0.5 * np.cos(9.0 * np.hypot(x - 0.5, y - 0.5))
    return Image.fromarray((np.stack([r, g, b], -1) * 255 + 0.5).astype(np.uint8), "RGB")


def synth_song(fps: int):
    f = A.analyze_pcm(A.synth_song(), fps)
    return preview.Song("synthetic.wav", f, synth_cover())


class Trace:
    """The GL calls moderngl makes for the engine while `on`, by object name. Installed once, before any context."""

    def __init__(self):
        self.on, self.events, self.names, self.programs, self.blobs, self.out = False, [], {}, {}, {}, None
        self.state = {}                                   # {program glo: {uniform: its bytes, hex}}: the last value set, on or not

    def name(self, obj) -> str:
        return self.names.get(id(obj), f"?{type(obj).__name__}@{id(obj):x}")

    def blob(self, tag: str, data) -> str:
        fn = f"{len(self.blobs):04d}_{tag}.bin"
        self.blobs[fn] = bytes(data)
        return fn

    def install(self) -> None:
        t = self
        program, uwrite = moderngl.Context.program, _moderngl.Uniform.write

        def ctx_program(ctx, *args, **kw):
            p = program(ctx, *args, **kw)
            t.programs[p.glo] = {"vertex": kw.get("vertex_shader", args[0] if args else None),
                                 "fragment": kw.get("fragment_shader", args[1] if len(args) > 1 else None), "name": None}
            return p
        moderngl.Context.program = ctx_program

        def uniform_write(u, data):
            t.state.setdefault(u.program_obj, {})[u.name] = bytes(data).hex()
            if t.on:
                t.events.append(["uniform", t.programs.get(u.program_obj, {}).get("name") or f"?{u.program_obj}", u.name,
                                 bytes(data).hex()])
            return uwrite(u, data)
        _moderngl.Uniform.write = uniform_write

        for cls in (moderngl.Texture, moderngl.Texture3D):
            use, write, mips = cls.use, cls.write, cls.build_mipmaps

            def tex_use(tex, location=0, _use=use):
                if t.on:
                    t.events.append(["tex", t.name(tex), location])
                return _use(tex, location)

            def tex_write(tex, data, *a, _write=write, **kw):
                if t.on:
                    t.events.append(["write", t.name(tex), t.blob("write_" + t.name(tex).replace("/", "_"), data)])
                return _write(tex, data, *a, **kw)

            def tex_mips(tex, *a, _mips=mips, **kw):
                if t.on:
                    t.events.append(["mipmaps", t.name(tex)])
                return _mips(tex, *a, **kw)
            cls.use, cls.write, cls.build_mipmaps = tex_use, tex_write, tex_mips

        fuse, fclear, fread = moderngl.Framebuffer.use, moderngl.Framebuffer.clear, moderngl.Framebuffer.read

        def fbo_use(fbo):
            if t.on:
                t.events.append(["fbo", t.name(fbo)])
            return fuse(fbo)

        def fbo_clear(fbo, red=0.0, green=0.0, blue=0.0, alpha=0.0, *a, **kw):
            if t.on:
                t.events.append(["clear", t.name(fbo), [red, green, blue, alpha]])
            return fclear(fbo, red, green, blue, alpha, *a, **kw)

        def fbo_read(fbo, *a, **kw):
            data = fread(fbo, *a, **kw)
            if t.on:
                comps = kw.get("components", a[1] if len(a) > 1 else 3)
                t.events.append(["read", t.name(fbo), comps, t.blob("read_" + t.name(fbo), data)])
            return data
        moderngl.Framebuffer.use, moderngl.Framebuffer.clear, moderngl.Framebuffer.read = fbo_use, fbo_clear, fbo_read

        render = moderngl.VertexArray.render

        def vao_render(vao, mode=None, vertices=-1, first=0, instances=-1):
            if t.on:
                t.events.append(["draw", t.name(vao), MODES.get(mode, str(mode)), first, vertices])
            return render(vao, mode, vertices, first, instances)
        moderngl.VertexArray.render = vao_render

        enable, disable, bf = moderngl.Context.enable, moderngl.Context.disable, moderngl.Context.blend_func

        def flags(v):
            return [n for k, n in FLAGS.items() if v & k]

        def ctx_enable(ctx, f):
            if t.on:
                t.events.append(["enable", *flags(f)])
            return enable(ctx, f)

        def ctx_disable(ctx, f):
            if t.on:
                t.events.append(["disable", *flags(f)])
            return disable(ctx, f)

        def blend_set(ctx, value):
            if t.on:
                t.events.append(["blend", *[int(v) for v in value]])
            bf.fset(ctx, value)
        moderngl.Context.enable, moderngl.Context.disable = ctx_enable, ctx_disable
        moderngl.Context.blend_func = property(bf.fget, blend_set)

        flush = gl._flush

        def traced_flush():
            if t.on:
                t.events.append(["flush"])
            flush()
        gl._flush = traced_flush


def _texinfo(tex) -> dict:
    d = {"size": list(tex.size), "components": tex.components, "dtype": tex.dtype,
         "filter": [int(v) for v in tex.filter], "repeat": [bool(tex.repeat_x), bool(tex.repeat_y)]}
    if isinstance(tex, moderngl.Texture3D):
        d["repeat"].append(bool(tex.repeat_z))
    return d


def gpu(a) -> None:
    trace = Trace()
    trace.install()
    w, h = map(int, a.res.split("x"))
    song = synth_song(a.fps)
    out_root = Path(a.out)
    for look in a.looks.split(","):
        opts = SimpleNamespace(palette="cover", tuning=None, no_disc=False, ring="auto", seed=0.37, samples=a.samples)
        trace.programs.clear()                         # GL names start again in each context: nothing of the last look's
        trace.state.clear()
        eng = gl.Engine(w, h, a.samples)
        world = preview._load(eng, look)
        ring = preview._ring(eng, world, opts)
        preview.dress(eng, song, opts, world)
        i = preview._frame_index(song.f, a.at)
        pal = preview._pal(song, world, opts)
        if world.feedback:
            world.reset()
            for j in range(max(0, i - preview.PREROLL), i):
                eng.frame(song.f, j, world, pal=pal, seed=opts.seed, circle=ring)

        # Names, as the Rust replay knows them
        N = trace.names
        N.clear()
        for k, v in {"spec": eng.spec, "wave": eng.wave, "noise": eng.noise, "art": eng.art, "cover": eng.cover,
                     "overlay": eng.overlay, "out": eng.out, "out_tex": eng.out.color_attachments[0]}.items():
            N.setdefault(id(v), k)
        N[id(eng.black)] = "black"                     # art, cover or overlay may be this very texture
        for k, (t, fbo) in enumerate(eng.mips):
            N[id(t)], N[id(fbo)] = f"mip{k}", f"mip{k}"
        scenes = [s for s in (world, ring) if s is not None]
        for s in scenes:
            for j, (t, fbo) in enumerate(zip(s.tex, s.fbo)):
                N[id(t)], N[id(fbo)] = f"{s.id}/{j}", f"{s.id}/{j}"
            N[id(s.vao)] = s.id
            trace.programs[s.prog.glo]["name"] = s.id
        for k in ("down", "up", "comp"):
            N[id(getattr(eng, "v_" + k))] = k
            trace.programs[getattr(eng, "p_" + k).glo]["name"] = k

        d = out_root / look
        d.mkdir(parents=True, exist_ok=True)
        for old in d.glob("*.bin"):
            old.unlink()
        trace.events, trace.blobs = [], {}
        textures = {}
        seen = set()
        for tex_name, tex in [("spec", eng.spec), ("wave", eng.wave), ("noise", eng.noise), ("black", eng.black),
                              ("art", eng.art), ("cover", eng.cover), ("overlay", eng.overlay), ("out_tex", eng.out.color_attachments[0])] + \
                             [(f"mip{k}", t) for k, (t, _) in enumerate(eng.mips)] + \
                             [(f"{s.id}/{j}", t) for s in scenes for j, t in enumerate(s.tex)]:
            name = N.get(id(tex), tex_name)
            if name in seen:
                continue
            seen.add(name)
            info = _texinfo(tex)
            info["mipmapped"] = tex.filter[0] in (moderngl.LINEAR_MIPMAP_LINEAR, moderngl.NEAREST_MIPMAP_NEAREST,
                                                  moderngl.LINEAR_MIPMAP_NEAREST, moderngl.NEAREST_MIPMAP_LINEAR)
            # The contents before the frame: what was uploaded (cover, art, noise) or simulated (feedback state)
            if name in ("noise", "black", "art", "cover", "overlay") or (world.feedback and name.startswith(world.id + "/")):
                info["file"] = trace.blob("tex_" + name.replace("/", "_"), tex.read())
            textures[name] = info

        # Every uniform as it stands when the frame starts (the samplers' units, set when a program is made; the meter
        # colours set_cover gave), so the replay starts where Python's frame started.
        state = {p["name"]: dict(trace.state.get(glo, {})) for glo, p in trace.programs.items() if p["name"]}
        trace.on = True
        frame = eng.frame(song.f, i, world, pal=pal, seed=opts.seed, circle=ring)
        trace.on = False

        for fn, data in trace.blobs.items():
            (d / fn).write_bytes(data)
        progs = {p["name"]: {"vertex": p["vertex"], "fragment": p["fragment"]} for p in trace.programs.values() if p["name"]}
        index = {"look": look, "ring": ring.id if ring is not None else None, "res": [w, h], "samples": a.samples,
                 "fps": a.fps, "frame": i, "feedback": world.feedback, "particles": world.particles,
                 "textures": textures, "programs": progs, "uniforms": state, "events": trace.events,
                 "frame_rgb": next(e[3] for e in trace.events if e[0] == "read")}
        (d / "index.json").write_text(json.dumps(index, indent=1), encoding="utf-8")
        Image.frombytes("RGB", (w, h), frame).save(d / "python.png")        # top row first, as preview saves it
        n_uniforms = sum(e[0] == "uniform" for e in trace.events)
        print(f"{look}: frame {i}, {len(trace.events)} calls ({n_uniforms} uniforms), {len(trace.blobs)} blobs -> {d}")
        for s in scenes:
            s.prog.release()
        eng.close()


def fnv1a(data: bytes) -> int:
    h = 0xCBF29CE484222325
    for b in data:
        h = ((h ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


def rng(a) -> None:
    """numpy's draws for the seeds and calls the engine makes (gl.py's noise, mood's windows, voltage's arcs), and a few
    more to cover every path of integers (a 64-bit range, several 32-bit word seeds)."""
    from stviz import voltage
    out = {"raw": [], "integers": [], "uniform": []}
    for seed in (0, 7, 734, 735, 2 ** 40 + 5, 2 ** 64 + 3):
        state = np.random.SeedSequence(seed).generate_state(4, np.uint64)
        raw = np.random.PCG64(seed).random_raw(8)
        out["raw"].append({"seed": str(seed), "state": [str(int(v)) for v in state], "next64": [str(int(v)) for v in raw]})
    noise = np.random.default_rng(7).integers(0, 256, 64 ** 3 * 4, dtype=np.uint8).tobytes()
    out["noise"] = {"head": list(noise[:256]), "fnv1a": str(fnv1a(noise))}
    for seed, lo, hi in ((0, A.SR * 5, 2_639_808), (0, A.SR * 5, A.SR * 5 + 1), (0, 0, 2 ** 40), (7, 5, 17), (3, -9, 10 ** 12)):
        out["integers"].append({"seed": seed, "low": lo, "high": hi,
                                "values": [int(v) for v in np.random.default_rng(seed).integers(lo, hi, 300)]})
    pattern = ((0.32, 0.83), (0.10, 0.24), (0.50, 1.30), (0.07, 0.15), (0.20, 0.55), (-0.035, 0.035), (0.36, 0.56), (0, 1),
               (0.34, 0.62), (0.24, 0.46)) * 3
    for k in range(voltage.ARCS):
        r = np.random.default_rng(734 + k)
        out["uniform"].append({"seed": 734 + k, "draws": [[lo, hi, float(r.uniform(lo, hi))] for lo, hi in pattern]})
    normal = np.random.default_rng(11).normal(0.25, 1.5, 200_000)           # enough for the rare ways through numpy's ziggurat
    out["normal"] = {"seed": 11, "mean": 0.25, "sd": 1.5, "n": len(normal), "head": normal[:20].tolist(), "fnv1a": str(fnv1a(normal.tobytes()))}
    out["permutation"] = [{"seed": 5, "n": n, "fnv1a": str(fnv1a(np.random.default_rng(5).permutation(n).astype("<i8").tobytes()))} for n in (1, 2, 10, 1000, 11522)]
    path = Path(a.out) if a.out else ROOT / "engine" / "fixtures" / "rng.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(out, indent=1), encoding="utf-8")
    print(f"{path}: {len(out['raw'])} seeds, noise fnv1a {out['noise']['fnv1a']}")


def kintsugi(a) -> None:
    """Kintsugi's sheets of three seeds and what the synthetic song does to them: how much there is, and some of it."""
    from stviz import badge, gl, kintsugi as K
    out = {"sheets": [], "songs": []}
    for seed, every in ((0.37, 9973), (0.82, 19997), (0.11, 19997)):
        v, t = K.geometry(seed)
        out["sheets"].append({"seed": seed, "vertices": len(v), "threads": len(t), "every": every, "some": [[round(float(x), 9) for x in r] for r in v[::every]],
                              "places": [[round(float(x), 9) for x in r] for r in t[::len(t) // 200, 0]]})
    for fps, every in ((60, 61), (30, 131)):
        f = synth_song(fps).f
        t = K.timeline(f, badge.motion(f, gl.hit_table(f))[1])
        rows = np.zeros((len(t), 16, 4), np.float32)
        rows[:, :K.ROWS] = t
        out["songs"].append({"fps": fps, "frames": len(t), "every": every, "some": [[float(f"{x:.9g}") for x in r.ravel()[:4 * K.ROWS]] for r in rows[::every]]})
    path = Path(a.out) if a.out else ROOT / "engine" / "fixtures" / "kintsugi.json"
    path.write_text(json.dumps(out, separators=(",", ":")), encoding="utf-8")
    print(f"{path}: {path.stat().st_size} bytes")


def np_fixture(a) -> None:
    """numpy's reductions, the way the engine calls them, on arrays the Rust tests make again from the same seeds."""
    qs = (98, 99.9, 95, 90, 50, 10, 0, 100, 2.5)
    out = []
    for n in (1, 2, 5, 7, 8, 9, 15, 16, 17, 100, 127, 128, 129, 255, 256, 1000, 4097, 100003, 1843201):
        x = np.random.default_rng(n).random(n)
        x32 = x.astype(np.float32)
        out.append({"n": n,
                    "sum32": float(x32.sum()), "sum64": float(x.sum()), "mean32": float(x32.mean()), "mean64": float(x.mean()),
                    "pct32": [float(np.percentile(x32, q)) for q in qs], "pct64": [float(np.percentile(x, q)) for q in qs]})
    # convolve, median, interp, cumsum and pad, on data the Rust tests make again: default_rng(seed).random(n) * 2 - 1
    conv = []
    for seed, n, k, mode, f32 in ((1, 300, 5, "same", False), (2, 300, 12, "same", False), (3, 300, 18, "same", False),
                                  (4, 300, 37, "same", False), (5, 400, 61, "same", False), (6, 500, 181, "same", False),
                                  (7, 300, 61, "valid", False), (8, 300, 37, "full", False), (9, 300, 3, "valid", False),
                                  (10, 500, 96, "same", True), (11, 300, 40, "same", True), (12, 300, 9, "same", True),
                                  (13, 50, 61, "same", False)):
        r = np.random.default_rng(seed)
        x, v = r.random(n) * 2 - 1, r.random(k)
        if f32:
            x, v = x.astype(np.float32), v.astype(np.float32)
        y = np.convolve(x, v, mode)
        conv.append({"seed": seed, "n": n, "k": k, "mode": mode, "f32": f32, "fnv": str(fnv1a(y.tobytes())), "len": len(y)})
    med = []
    for n in (1, 2, 3, 4, 7, 8, 100, 101, 1000, 1001):
        x = np.random.default_rng(100 + n).random(n) * 2 - 1
        med.append({"n": n, "m64": float(np.median(x)), "m32": float(np.median(x.astype(np.float32)))})
    r = np.random.default_rng(77)
    fp = r.random(1000) * 2 - 1
    pos = np.minimum(np.arange(2000) * (60 / 30), 999)
    pos2 = np.minimum(np.arange(500) * (60 / 25), 999)
    extra = {"convolve": conv, "median": med,
             "interp": [str(fnv1a(np.interp(pos, np.arange(1000), fp).tobytes())), str(fnv1a(np.interp(pos2, np.arange(1000), fp).tobytes()))],
             "cumsum": [str(fnv1a(np.cumsum(fp).tobytes())), str(fnv1a(np.cumsum(fp.astype(np.float32)).tobytes()))],
             "pad": [str(fnv1a(np.pad(fp[:10], 4, mode="reflect").tobytes())), str(fnv1a(np.pad(fp[:10], (3, 5), mode="edge").tobytes()))]}
    path = Path(a.out) if a.out else ROOT / "engine" / "fixtures" / "np.json"
    path.write_text(json.dumps({"q": list(qs), "cases": out, **extra}, indent=1), encoding="utf-8")
    print(f"{path}: {len(out)} arrays, {len(conv)} convolutions")


def fft_fixture(a) -> None:
    """numpy's spectra, hashed (FNV-1a of the bytes), of default_rng(n).random(n) as float32 and float64, with their
    magnitudes and the inverse of each. Also checks here that numpy's many-rows path (an STFT's) is its one-row path."""
    out = []
    for n in (2, 4, 8, 16, 32, 64, 128, 512, 1024, 2048, 4096, 8192, 65536, 2 ** 20, 400):
        x = np.random.default_rng(n).random(n)
        x32 = x.astype(np.float32)
        y32, y64 = np.fft.rfft(x32), np.fft.rfft(x)
        assert y32.dtype == np.complex64 and y64.dtype == np.complex128
        out.append({"n": n, "rfft32": str(fnv1a(y32.tobytes())), "rfft64": str(fnv1a(y64.tobytes())),
                    "abs32": str(fnv1a(np.abs(y32).tobytes())), "abs64": str(fnv1a(np.abs(y64).tobytes())),
                    "irfft32": str(fnv1a(np.fft.irfft(y32, n).tobytes())), "irfft64": str(fnv1a(np.fft.irfft(y64, n).tobytes()))})
    rows = np.random.default_rng(5).random((37, 4096)).astype(np.float32)
    many, one = np.fft.rfft(rows, axis=1), np.stack([np.fft.rfft(r) for r in rows])
    assert np.array_equal(many.view(np.uint32), one.view(np.uint32)), "numpy's many-rows rfft is not its one-row rfft"
    z = np.fft.rfft(np.random.default_rng(9).random(4096).astype(np.float32))
    re, im = np.abs(z.real).astype(np.float32), np.abs(z.imag).astype(np.float32)
    big, small = np.maximum(re, im), np.minimum(re, im)
    r = small / big
    fused = (np.sqrt(np.float32(np.float64(r) * np.float64(r) + 1.0)) * big).astype(np.float32)   # fma: one rounding
    plain = (np.sqrt(r * r + np.float32(1.0)) * big).astype(np.float32)
    print("|z| of complex64 is", "the fused formula" if np.array_equal(np.abs(z), fused) else
          "the plain formula" if np.array_equal(np.abs(z), plain) else "neither formula")
    path = Path(a.out) if a.out else ROOT / "engine" / "fixtures" / "fft.json"
    path.write_text(json.dumps({"cases": out}, indent=1), encoding="utf-8")
    print(f"{path}: {len(out)} lengths; many rows = one row")


def colors(a) -> None:
    """core::colors' reference numbers: Oklab both ways, a song's own colours, their messages."""
    from stviz import cover as C, gl
    rng = np.random.default_rng(11)
    names = {"static": gl.palette_hex()["static"], "ember": gl.palette_hex()["ember"]}
    out: dict = {}
    rgb = [[float(v) for v in rng.random(3)] for _ in range(60)] + [[0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [1.0, 0.0, 0.0]]
    lab = [[float(a), float(b), float(c)] for a, b, c in zip(rng.random(60), rng.uniform(-0.3, 0.3, 60), rng.uniform(-0.3, 0.3, 60))]
    out["oklab"] = [[v, C.oklab(v).tolist()] for v in rgb]
    out["oklab_px"] = [[v, r] for v, r in zip(rgb, C.oklab(np.array(rgb)).tolist())]
    out["linear"] = [[v, C.linear(v).tolist()] for v in lab]
    out["linear_px"] = [[v, r] for v, r in zip(lab, C.linear(np.array(lab)).tolist())]
    xs = [float(v) for v in rng.uniform(-10, 10, 40)] + [0.0, float(np.pi), float(-np.pi)]
    out["turn"] = [[x, float(C._turn(x)), float(np.asarray(x) % (2 * np.pi))] for x in xs]
    out["emblem"] = C.emblem_palette()
    real, gl.palette_hex = gl.palette_hex, lambda: names
    try:
        given = [None, {}, {"hue": 30}, {"hue": -127.123456, "vivid": 1.7}, {"vivid": 0.0}, {"vivid": 0.35, "hue": 180}, {"hue": 0, "vivid": 1},
                 {"stops": ["#FF0000", None, None, "#00ff7F", None], "hue": 12}, {"from": "ember", "hue": 5.0005}, {"fit": 0.4, "vignette": 0, "brightness": 1.25},
                 {"react": {"camera": 1, "flash": 0.335, "kick_light": None}}, {"equalizer": True, "badge": "  waveform "}, {"equalizer": False, "badge": "cover", "from": "cover"},
                 {"hue": "1"}, {"hue": 181}, {"vivid": True}, {"fit": None}, {"stops": ["#fff"] * 5}, {"stops": [None] * 5}, {"stops": 3}, {"badge": " "}, {"badge": 4}, {"react": []},
                 {"react": {"zoom": 1}}, {"react": {"flash": 2.5}}, {"react": {}}, {"equalizer": 1}, {"tone": 1, "size": 2}, {"it's": 1}, [], {"from": "gold"}, {"from": 5}]
        rows = []
        for g in given:
            try:
                rows.append([g, C.tuning(g)])
            except ValueError as e:
                rows.append([g, str(e)])
        out["tuning"] = rows
        bases = [names["static"], names["ember"], ["#0a0A0a", "#777777", "#ffffff", "#ff00ff", "#00ff00"]]
        out["tune"] = [[b, g, C.tune(b, C.tuning(g))] for b in bases for g in given[:13]]
    finally:
        gl.palette_hex = real
    hues = [[float(v) for v in (*rng.uniform(-3.1, 3.1, 3), rng.uniform(0.05, 1.0))] for _ in range(30)]
    out["cover_palette"] = [[h, C._stops((h[2], h[2] + 0.5 * C._turn(h[0] - h[2]), h[0], h[1], h[1]), h[3])] for h in hues]
    out["palette_hues"] = [[p, list(C.palette_hues(p))] for p in list(real().values()) + [["#101010", "#202020", "#303030", "#404040", "#505050"]]]
    path = Path(a.out) if a.out else ROOT / "engine" / "fixtures" / "colors.json"
    path.write_text(json.dumps(out, separators=(",", ":")), encoding="utf-8", newline="\n")
    print(f"{path}: {path.stat().st_size} bytes")


def lyrics(a) -> None:
    """core::lyrics' reference answers: made-up LRC texts, as the video's lines and as the timing editor's."""
    from stviz import lyrics as L
    srcs = [
        ("[00:10.00]First line here\n[00:14.00][00:40.00]Said twice\n[00:18.00]<00:18.00>Timed <00:18.50>words <00:19.25>here\n[00:21.00]\n[00:30.00]After a pause\n", 60.0),
        ("\ufeff[ar:Someone]\r\n[offset: -250 ]\r\n[00:01.5]One\r\n[0:03.25]\ttwo  three\u00a0four \r\n\r\nno time here\r\n[00:05:75]colon form\r\n", 12.5),
        ("[offset:+1_000]\n[offset:abc]\n[00:20.00]late\n[00:10.00]early\n[00:10.00]same time\n", None),
        ("[00:05.00]a-b, c's (d) e_f 123\n[00:30.00]\u3042\u308a\u304c\u3068\u3046 \u5149\n[01:00.000]\u00dcber \u00e9t\u00e9!\n", 90.0),
        ("[00:12.00]<00:12.00>Ev<00:12.25>ery <00:12.50>sig<00:12.80>nal <00:13.20>calls <00:14.00>\n[00:20.00]Next", 30.0),
        ("[00:12.00]Every<00:12.50> signal<00:13.20> calls<00:14.00>\n[00:12.50]<00:13.00>back <00:12.00>wards\n", None),
        ("[00:12.00]Every [00:12.50]signal [00:13.20]calls [00:14.00]\n[00:16.00]<00:15.00>before <00:15.50>its line <00:15.75>\n", None),
        ("[check:2 moved,3 unheard, 9 odd,x moved,+1 odd]\n[OUT:1, 4,+2]\n[00:05.00]One two\n[00:08.00]Three four\n[--:--.--]Not yet timed\n[--:--]Nor this\n[00:12.00]Five\n", None),
        ("[out:2]\n[00:05.00]<00:05.00>One <00:05.50>two <00:06.20>\n[00:08.00]Three  four\n[00:12.00]Five\n", 14.0),
        ("[00:05.00]<00:05.00>x<00:05.50><00:05.75>\n[00:07.00]<00:07.10>\n[00:08.00]<00:08.00> <00:08.20>y z\n[00:09.123]w<bad>q [00:9]r\n", 11.0),
        ("[99:59.99]far\n[00:00.00]start\n[00:00.00]\n[0:0]zero\n[00:123]no\n[00:12.1234]no\n[00:12.]no\n[:12.0]no\n[00:12.5>no\n", None),
        ("", 5.0),
    ]
    out = [{"src": s, "duration": d, "lines": [vars(l) for l in L.parse_lrc(s, d)], "editor": L.editor_lines(s)} for s, d in srcs]
    for case in out:
        for l in case["lines"]:                                     # vars() in the order the Rust test writes them
            l.update({k: l.pop(k) for k in ("t0", "t1", "text", "words", "timed_words", "end")})
    path = Path(a.out) if a.out else ROOT / "engine" / "fixtures" / "lyrics.json"
    path.write_text(json.dumps(out, separators=(",", ":")), encoding="utf-8", newline="\n")
    print(f"{path}: {path.stat().st_size} bytes, {sum(len(c['lines']) for c in out)} lines")


def looks(a) -> None:
    """core::looks' reference picks: Python's picker on made-up scenes (engine/fixtures/looks), one seed and one state a run."""
    import random
    from dataclasses import asdict
    from stviz import gl, looks as L
    root = Path(a.out) if a.out else ROOT / "engine" / "fixtures" / "looks"
    (root / "shaders" / "scenes").mkdir(parents=True, exist_ok=True)
    rings = ["bars", "wave", "dots", "none"]
    scenes = {
        "alpha": dict(title="Alpha", family="space", roles=["main"], energy=1, mood=[0.2, 0.3], affinity=["star", "low"]),
        "beta": dict(title="Beta", family="water", roles=["main"], energy=2, mood=[0.5, 0.6], affinity=["sea"], rings=rings[:3]),
        "gamma": dict(title="Gamma", family="space", roles=["main", "drop"], energy=3, mood=[0.8, 0.4], affinity=["fire"], rings=["wave", "none"]),
        "delta": dict(title="Delta", family="new", roles=["pick"], energy=2, rings=["none"]),
        "epsilon": dict(title="Epsilon", family="city", roles=["main"], energy=2, mood=[0.6, 0.9], rings=rings),
        "storm": dict(title="Storm", family="sky", roles=["drop"], energy=3, rings=["none"]),
        "badge": dict(title="Badge", family="channel", roles=["optin"], energy=2, disc_art="emblem", rings=["none"]),
        "old": dict(title="Old", family="line", roles=["legacy"], energy=1, rings=["dots"]),
        **{f"circle_{k}": dict(title=k.title(), family="circle", roles=["circle"], energy=e) for k, e in
           (("none", 1), ("bars", 2), ("wave", 1), ("dots", 1), ("scope", 3), ("spikes", 3))},
    }
    for k, m in scenes.items():
        (root / "shaders" / "scenes" / f"{k}.glsl").write_text(f"/* meta\n{json.dumps({**m, 'demo_palette': 'ember'})}\n*/\n", encoding="utf-8", newline="\n")
    pal = {k: v for k, v in gl.palette_hex().items() if k in ("static", "ember", "ice", "gold", "mono")}
    (root / "palettes.json").write_text(json.dumps(pal, indent=1), encoding="utf-8", newline="\n")
    gl.ROOT, gl.SH = root, root / "shaders"
    man, pals, spec = gl.manifest(), gl.palettes(), {}              # read once: each pick asks for them several times over
    gl.manifest, gl.palettes, once = (lambda: man), (lambda: pals), gl.disc_spec
    gl.disc_spec = lambda meta: spec.get(meta["id"]) or spec.setdefault(meta["id"], once(meta))
    base = dict(scenes=[], palettes=[], palette_source="cover", circle=True, drop_scene_chance=0.0, title_pairing=False, pin={}, rings={},
                default="badge", emblem_colors="cover")
    kinds = [{}, dict(palette_source="palettes"), dict(palette_source="palettes", palettes=["ice", "gold"], emblem_colors="emblem"), dict(drop_scene_chance=0.7),
             dict(title_pairing=True), dict(pin={"Pinned": "beta", "Bad": "nowhere"}), dict(circle=False), dict(rings={"alpha": "spikes", "beta": "none", "epsilon": "dots"}),
             dict(scenes=["alpha", "gamma"], drop_scene_chance=1.0), dict(scenes=["badge"])]
    titles = ["Sea of Glass", "Halloween", "Starlight", "Low Tide", "Firefly", "Pinned", "Unseen", "Bad", "Overseas", "Mid-Low"]
    runs, rnd = [], random.Random(99)
    for n in range(40):
        cfg = {"look": {**base, **kinds[n % len(kinds)]}}
        state, rng, songs = {}, random.Random(n), []
        for _ in range(16):
            title, drops = rnd.choice(titles), rnd.random() < 0.6
            mood = None if n % 4 == 3 else (round(rnd.random(), 3), round(rnd.random(), 3))
            want = rnd.choice(["badge", "delta", "epsilon", "beta"]) if rnd.random() < 0.3 else None
            saved = L.Look(rnd.choice(["alpha", "beta", "gone", "badge", "old"]), rnd.choice([None, "storm", "gone"]), rnd.choice(["cover", "emblem", "gold", "gone"]),
                           round(rnd.random(), 4), rnd.choice([None, "circle_none", "circle_bars", "circle_spikes"]), None) if rnd.random() < 0.3 else None
            ask = round(rnd.random(), 5) if rnd.random() < 0.5 else None       # the variation asked for
            song = dict(title=title, drops=drops, mood=mood, want=None if saved else want, ask=ask, saved=asdict(saved) if saved else None)
            try:
                look = L.keep(saved, title, drops, cfg, state, rng, mood) if saved else L.choose(title, drops, cfg, state, rng, mood, want, seed=ask)
                song["look"] = {k: getattr(look, k) for k in ("main", "drop", "circle", "palette", "seed", "mood")}
            except ValueError as e:
                song["look"] = str(e)
            song["state"] = json.loads(json.dumps(state))
            songs.append(song)
        runs.append(dict(cfg=cfg, seed=n, songs=songs))
    (root / "picks.json").write_text(json.dumps(runs, separators=(",", ":")), encoding="utf-8", newline="\n")
    print(f"{root}: {sum(len(r['songs']) for r in runs)} picks, {(root / 'picks.json').stat().st_size} bytes")


def pictures(a) -> None:
    """waveform-image's reference pictures: what Pillow and stviz/cover.py make of a made-up cover (fixtures/cover.png), hashed,
    and lines of text in Bahnschrift, checked where the font file is the very one."""
    import hashlib
    from PIL import Image, ImageFilter
    from stviz import cover as C, gl, overlay
    folder = Path(a.out) if a.out else ROOT / "engine" / "fixtures"
    art = synth_cover().convert("RGB").resize((300, 300), Image.Resampling.LANCZOS)
    art.save(folder / "cover.png", optimize=True)
    h = lambda im: [im.width, im.height, len(im.getbands()), str(fnv1a(im.tobytes()))]
    R = Image.Resampling
    mark, ice = C.emblem(""), gl.palette_hex()["ice"]
    boxed = Image.new("RGB", (420, 340), (0, 0, 0))
    boxed.paste(art, (60, 20))
    out = {
        "resize": [[f, w, k, h(art.resize((w, k), r))] for f, r in (("lanczos", R.LANCZOS), ("bicubic", R.BICUBIC), ("box", R.BOX)) for w, k in ((512, 512), (128, 128), (97, 611), (300, 33))],
        "blur": [[r, h(art.filter(ImageFilter.GaussianBlur(r)))] for r in (0.62, 1.24, 6.48, 37.44, 400.0)],
        "to_l": h(art.convert("L")), "crop": h(C.crop(boxed)), "hues": list(C.hues(art)), "palette": C.palette(art),
        "enlarge": h(C.enlarge(C.square(art))), "sprite": h(C.sprite(art, 411)), "backdrop": [[f, h(C.backdrop(art, ice, 0.75, fit=f))] for f in (0.0, 0.4, 1.0)],
        "tint": h(C.tint(art, ["#ff2020", "#101010", "#20ff80", "#777799", "#f0f0ff"], 0.75)), "recolor": h(C.recolor(mark, art)), "emblem": h(mark),
        "equalizer": C._stacked_bars(mark), "meter": [[float(v) for v in side] for side in C._meter_colors(mark)],
        "font": hashlib.sha1(Path(r"C:\Windows\Fonts\bahnschrift.ttf").read_bytes()).hexdigest(),
        "title": [[w, k, h(overlay.title_card(w, k, "Velvet AV To Ty\u00f6", "Some One"))] for w, k in ((1920, 1080), (640, 360))],
    }
    (folder / "pictures.json").write_text(json.dumps(out, separators=(",", ":")), encoding="utf-8", newline="\n")
    print(f"{folder}: cover.png {(folder / 'cover.png').stat().st_size} bytes, pictures.json {(folder / 'pictures.json').stat().st_size}")


def timing(a) -> None:
    """core::timing's reference answers: made-up lyrics, a made-up listener."""
    import random
    from stviz import lyrics as L, timing as T
    rnd = random.Random(4)
    vocab = ("above the clouds a sea of white I'm safe as can be unstoppable never look back when night falls we are lights in "
             "your eyes burning brighter every single day hold on to me don't let go caf\u00e9 \u00fcber alles 99 times").split()
    texts = [
        '"Intro"\n[Chorus]\nAbove the clouds, a sea of white (white)\n(Oh-oh, oh-oh)\n\nUp here (up here), I\u2019m safe as I can be\nUnstoppable (Unstop-\npable)\n',
        "[Verse 1: Name]\nChorus x2\n(Verse 2)\nInstrumental break\nIntro - Instrumental\nPre-Chorus 2:\nVerse 1 (live):\n[Drop]\nBridge\nBreak the silence\nDrop it low\nEnd of the road\n(Break it down)\n"
        "Hook, line and sinker\nDrop!\nend\nVERSE II\nverse two again\nSolo \u2013 part 2\n[a b c]\n[a b c d]\n[12:30 am]\nOutro\u00e9\n...\nbe (oh) , now\n\u5149\u306e\u4e2d\u3067\n",
        "  spaced \t out  words \r\nnext\u2028line ( open\nstill ) shut\n",
    ]
    out: dict = {"written": [[x, s, T.written_lines(x, s)] for x in texts for s in (False, True)], "match": [], "carry": [], "time": []}

    def line():
        return " ".join(rnd.choice(vocab) for _ in range(rnd.randint(1, 8))) + rnd.choice(["", "", "!", ","])

    def hear(words, start):
        """The words as a model might hear them: some missed, some misheard, some made up."""
        at, got = start, []
        for w in words:
            at += rnd.uniform(0.05, 0.5) + (rnd.uniform(3, 9) if rnd.random() < 0.05 else 0.0)
            if rnd.random() < 0.18:
                continue
            if rnd.random() < 0.12:
                w = rnd.choice([w[:-1] or w, w + "s", w.replace("a", "e"), rnd.choice(vocab)])
            if rnd.random() < 0.06:
                got.append([rnd.choice(vocab), round(at, 2), round(at + 0.1, 2)])
            got.append([w, round(at, 2), round(at + rnd.uniform(0.1, 0.6), 2)])
        return got
    for n in range(12):
        words = [w for _ in range(rnd.randint(1, 9)) for w in line().split()]
        heard = hear(words, rnd.uniform(0, 20))
        times, hits = T.match(words, [tuple(h) for h in heard])
        length = rnd.uniform(20, 200)
        out["match"].append({"words": words, "heard": heard, "times": [times, hits], "duration": length, "filled": T.fill(words, times, length)})
    for n in range(8):
        lines = [line() for _ in range(rnd.randint(2, 9))]
        ws = [w for l in lines for w in l.split()]
        lrc = T.to_lrc(lines, T.fill(ws, [None] * len(ws), 60.0), "Song", T.HAND, {1: "odd"}) + "[--:--.--]kept without a time\n[00:59.00]the last one\n"
        fresh = []
        for l in lines + ["kept without a time", "the last one"]:
            r = rnd.random()
            fresh += [l] if r < 0.5 else [l + " more"] if r < 0.7 else [line(), l.upper()] if r < 0.85 else []
        out["carry"].append([lrc, fresh, T.carry_times(L.editor_lines(lrc), fresh)])
    real = T._Ear
    for n in range(10):
        text = "\n".join(line() for _ in range(rnd.randint(2, 10)))
        heard, seconds, asked = hear(text.split(), rnd.uniform(0, 20)), 120.0, []

        class Ear:
            audio = range(int(seconds * 16000))
            def __init__(self, path, words): pass
            def hear(self, say): return [tuple(h) for h in heard]
            def place(self, words, t0, t1):
                k = len(words.split())
                got = None if rnd.random() < 0.3 else [[round(t0 + (t1 - t0) * q / k, 3), round(t0 + (t1 - t0) * (q + 0.8) / k, 3)] for q in range(k)]
                asked.append([[words, t0, t1], got])
                return got and [tuple(g) for g in got]
        T._Ear = Ear
        lrc, share = T.time_lyrics(Path("x"), text, 0.0, "Song")
        out["time"].append({"text": text, "heard": heard, "seconds": seconds, "asked": asked, "lrc": lrc, "share": share})
    T._Ear = real
    path = Path(a.out) if a.out else ROOT / "engine" / "fixtures" / "timing.json"
    path.write_text(json.dumps(out, separators=(",", ":")), encoding="utf-8", newline="\n")
    print(f"{path}: {path.stat().st_size} bytes")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("gpu")
    p.add_argument("--looks", default="default_v4,nebula,magnetar,_smoke")
    p.add_argument("--res", default="1280x720")
    p.add_argument("--samples", type=int, default=4)
    p.add_argument("--fps", type=int, default=60)
    p.add_argument("--at", default="drop")
    p.add_argument("--out", default=str(ROOT / ".cache" / "parity" / "synthetic" / "python" / "gpu"))
    p = sub.add_parser("rng")
    p.add_argument("--out")
    p = sub.add_parser("np")
    p.add_argument("--out")
    p = sub.add_parser("colors")
    p.add_argument("--out")
    p = sub.add_parser("lyrics")
    p.add_argument("--out")
    p = sub.add_parser("looks")
    p.add_argument("--out")
    p = sub.add_parser("pictures")
    p.add_argument("--out")
    p = sub.add_parser("timing")
    p.add_argument("--out")
    p = sub.add_parser("fft")
    p.add_argument("--out")
    p = sub.add_parser("kintsugi")
    p.add_argument("--out")
    a = ap.parse_args()
    {"gpu": gpu, "kintsugi": kintsugi, "rng": rng, "np": np_fixture, "fft": fft_fixture, "colors": colors, "lyrics": lyrics, "looks": looks, "pictures": pictures, "timing": timing}[a.cmd](a)


if __name__ == "__main__":
    main()
