"""One-off: verify every video in output/ and build a contact sheet of the batch for the phone."""
import io, json, pathlib, subprocess, sys
from PIL import Image, ImageDraw, ImageFont

sys.stdout.reconfigure(encoding="utf-8", errors="replace")
out, songs, sheet_path = map(pathlib.Path, sys.argv[1:4])
EXTS = (".flac", ".m4a", ".mp3", ".mp4", ".wav")
WANT = dict(codec_name="h264", width=2560, height=1440, r_frame_rate="60/1", pix_fmt="yuv420p",
            color_range="tv", color_space="bt709", color_transfer="bt709", color_primaries="bt709")


def top_atoms(p):
    order = []
    with open(p, "rb") as f:
        while len(order) < 64:
            h = f.read(8)
            if len(h) < 8:
                break
            size, hdr = int.from_bytes(h[:4], "big"), 8
            if size == 1:
                size, hdr = int.from_bytes(f.read(8), "big"), 16
            order.append(h[4:].decode("latin1"))
            if size == 0:
                break
            f.seek(size - hdr, 1)
    return order


def probe(v):
    r = subprocess.run(["ffprobe", "-v", "error", "-show_entries",
                        "stream=codec_type,codec_name,width,height,r_frame_rate,pix_fmt,color_range,"
                        "color_space,color_transfer,color_primaries,duration", "-of", "json", str(v)],
                       capture_output=True, text=True, check=True)
    return json.loads(r.stdout)["streams"]


def grab(v, t, w, h):
    r = subprocess.run(["ffmpeg", "-v", "error", "-ss", f"{t:.2f}", "-i", str(v), "-frames:v", "1",
                        "-vf", f"scale={w}:{h}:flags=lanczos", "-f", "image2pipe", "-c:v", "png", "-"],
                       capture_output=True, check=True)
    return Image.open(io.BytesIO(r.stdout)).convert("RGB")


song_stems = {p.stem for p in songs.iterdir() if p.suffix.lower() in EXTS}
vids = sorted(p for p in out.glob("*.mp4") if not p.stem.endswith(".part"))
problems, tiles, total, secs = [], [], 0, 0.0
for v in vids:
    streams = probe(v)
    vs = [s for s in streams if s["codec_type"] == "video"]
    au = [s for s in streams if s["codec_type"] == "audio"]
    bad = []
    if len(vs) != 1 or len(au) != 1:
        bad.append(f"{len(vs)} video / {len(au)} audio streams")
    else:
        bad += [f"{k}={vs[0].get(k)}" for k, w in WANT.items() if vs[0].get(k) != w]
        if au[0]["codec_name"] != "aac":
            bad.append("audio " + au[0]["codec_name"])
        dv, da = float(vs[0]["duration"]), float(au[0]["duration"])
        if abs(dv - da) > 0.1:
            bad.append(f"video {dv:.2f} s vs audio {da:.2f} s")
        secs += dv
    atoms = top_atoms(v)
    if "moov" not in atoms or "mdat" not in atoms or atoms.index("moov") > atoms.index("mdat"):
        bad.append(f"not faststart: {atoms}")
    side = v.with_suffix(".look.json")
    look = json.loads(side.read_text(encoding="utf-8")) if side.exists() else None
    if look is None:
        bad.append("no .look.json")
    else:                                          # the sidecar must describe this render: scene, ring, colours, flash
        miss = [k for k in ("main", "circle", "colors", "seed", "flash", "flash_over_s") if look.get(k) in (None, [], "")]
        if miss or look.get("quality") != "high":
            bad.append(f"sidecar: missing {miss}, quality {look.get('quality')}")
    total += v.stat().st_size
    if bad:
        problems.append((v.name, bad))
    tiles.append((v, look))

print(f"songs {len(song_stems)}, videos {len(vids)}, missing {sorted(song_stems - {v.stem for v in vids})}, "
      f"extra {sorted({v.stem for v in vids} - song_stems)}")
print(f"part files {[p.name for p in out.glob('*.part*')]}, _errors.log exists: {(out / '_errors.log').exists()}")
print(f"total {total / 2**30:.1f} GiB, {secs / 60:.0f} min of video")
print("problems:", problems or "none")
flagged = sorted(((lk["flash_over_s"], v.stem, lk["main"], lk.get("circle"), lk["palette"], lk["flash"])
                  for v, lk in tiles if lk and lk.get("flash_over_s", 0) > 0), reverse=True)
for f in flagged:
    print(f"flash {f[5]}/s for {f[0]:.1f} s  {f[1]}  ({f[2]} + {f[3]}, {f[4]})")

# Contact sheet: each song's main scene; when it has a drop scene, that one as an inset.
COLS, TW, TH, LH, GAP, PAD, HEAD = 4, 480, 270, 58, 10, 18, 76
rows = -(-len(tiles) // COLS)
sheet = Image.new("RGB", (2 * PAD + COLS * TW + (COLS - 1) * GAP,
                          HEAD + rows * (TH + LH) + (rows - 1) * GAP + PAD), (10, 10, 14))
d = ImageDraw.Draw(sheet)


def font(px):
    try:
        return ImageFont.truetype("C:/Windows/Fonts/bahnschrift.ttf", px)
    except OSError:
        return ImageFont.load_default(px)


big, small = font(23), font(17)
d.text((PAD, 22), f"StaticTrapeze: {len(tiles)} videos, 2560x1440 60 fps", font=font(32), fill=(235, 235, 240))
for n, (v, lk) in enumerate(tiles):
    x, y = PAD + (n % COLS) * (TW + GAP), HEAD + (n // COLS) * (TH + LH + GAP)
    dur, drops = lk["duration"], lk["drops"]
    peak = max(drops, key=lambda s: s[1] - s[0])[0] + 4 if drops else 0.45 * dur
    if lk["drop"]:
        edges = [12.0] + [t for s in drops for t in s] + [dur - 6]
        a, b = max(((edges[i], edges[i + 1]) for i in range(0, len(edges), 2)), key=lambda g: g[1] - g[0])
        sheet.paste(grab(v, (a + b) / 2, TW, TH), (x, y))
        iw, ih = TW // 3, TH // 3
        d.rectangle((x + TW - iw - 10, y + TH - ih - 10, x + TW - 8, y + TH - 8), fill=(230, 230, 235))
        sheet.paste(grab(v, peak, iw, ih), (x + TW - iw - 9, y + TH - ih - 9))
    else:
        sheet.paste(grab(v, peak, TW, TH), (x, y))
    d.text((x, y + TH + 6), v.stem, font=big, fill=(240, 240, 245))
    ring = (lk.get("circle") or "-").removeprefix("circle_")
    look = f"{lk['main']} + {lk['drop']} on drops" if lk["drop"] else f"{lk['main']} + {ring}"
    d.text((x, y + TH + 34), f"{look}  ·  {lk['palette']}", font=small, fill=(150, 150, 160))
    if lk.get("flash_over_s", 0) > 0:
        d.text((x + TW, y + TH + 34), f"flash {lk['flash']:g}/s", font=small, fill=(255, 176, 40), anchor="ra")
sheet.save(sheet_path, quality=86, optimize=True)
print(f"sheet {sheet_path} {sheet.size} {sheet_path.stat().st_size / 2**20:.1f} MiB")
