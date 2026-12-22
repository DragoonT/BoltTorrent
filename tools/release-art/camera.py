"""The films of a release that are shot with a camera (tools/release-art/camera, docs/RELEASING.md).

    py -3.12 tools/release-art/camera.py 2.7.0 --out docs/media/releases/2.7.0            # every film of that version
    py -3.12 tools/release-art/camera.py 2.7.0 --out <dir> --only queue,undo --mp4         # with an MP4 at 1440 beside it
    py -3.12 tools/release-art/camera.py sheet 2.7.0/queue --out <dir> [--n 16]            # moments on one sheet, to look at
    py -3.12 tools/release-art/camera.py still 2.7.0/queue --at 0,1.5 --out <dir>          # single pictures
    py -3.12 tools/release-art/camera.py small <dir with webp> --out <file.png>            # the first and the middle frame at 400 and 200 px

A version's films are tools/release-art/<version>/<name>.shot.js; each becomes <name>.webp, cover.shot.js becomes cover.png. Edge draws them without a window on
the graphics card. Needs Python 3.12 with playwright, Pillow and numpy, and ffmpeg on PATH.
"""
import argparse
import http.server
import json
import math
import queue
import re
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
KIT = HERE / "camera"
ROOT = HERE.parents[1]
ASSETS = ROOT / "crates/bolttorrent_desktop/assets"
FPS = 24
QUIET = 0x08000000 | 0x4000          # no window, below-normal priority
W, H = 720, 480                      # of the WebP
sys.path.insert(0, str(ROOT / "tools/brand"))
import bolt  # noqa: E402


def icons():
    out = {}
    for f in (ASSETS / "icons").rglob("*.svg"):
        out[("fill/" if f.parent.name == "fill" else "") + f.stem] = f.read_text("utf-8")
    return json.dumps(out).encode()


def brand():
    d = lambda n: " ".join(re.findall(r'\bd="([^"]+)"', (ASSETS / "brand" / n).read_text("utf-8")))
    return json.dumps(dict(name=d("name.svg"), sign=d("name-sign.svg"), bolt=[bolt.flat(s, 4) for s in bolt.sign_small()])).encode()


class Set:
    """One film before the camera: a server of its own and an Edge without a window."""

    def __init__(self, scene):
        self.scene, self.got = Path(scene), queue.Queue()

    def __enter__(self):
        me = self

        class Site(http.server.BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def log_message(self, *a):
                pass

            def reply(self, body, kind, code=200):
                self.send_response(code)
                self.send_header("Content-Type", kind)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def do_GET(self):
                p = self.path.split("?")[0]
                if p == "/icons.json":
                    return self.reply(icons(), "application/json")
                if p == "/brand.json":
                    return self.reply(brand(), "application/json")
                f = ASSETS / "fonts" / Path(p).name if p.startswith("/fonts/") else me.scene if p == "/scene.js" else \
                    ROOT / "docs/media" / p[7:] if p.startswith("/media/") and ".." not in p else KIT / (Path(p).name or "film.html")
                if not f.is_file():
                    return self.reply(b"", "text/plain", 404)
                self.reply(f.read_bytes(), {".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".png": "image/png", ".webp": "image/webp"}.get(f.suffix, "font/ttf"))

            def do_POST(self):
                me.got.put(self.rfile.read(int(self.headers["Content-Length"])))
                self.reply(b"ok", "text/plain")

        from playwright.sync_api import sync_playwright
        self.srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Site)
        threading.Thread(target=self.srv.serve_forever, daemon=True).start()
        self.pw = sync_playwright().start()
        self.edge = self.pw.chromium.launch(channel="msedge", headless=True, args=["--use-angle=d3d11", "--ignore-gpu-blocklist", "--force_high_performance_gpu"])
        self.page = self.edge.new_page()
        self.page.set_default_timeout(0)
        self.page.on("console", lambda m: print("page:", m.text) if m.type in ("error", "warning") and "favicon" not in m.text and "404" not in m.text else None)
        self.page.on("pageerror", lambda e: print("page error:", e))
        self.page.goto(f"http://127.0.0.1:{self.srv.server_port}/film.html")
        self.dur = self.page.evaluate("ready()")["dur"]
        return self

    def __exit__(self, *a):
        self.edge.close()
        self.pw.stop()
        self.srv.shutdown()

    def raw(self, t, w, h, rays, slices):
        self.page.evaluate("([t,w,h,q])=>send(t,w,h,q)", [t, w, h, dict(rays=rays, slices=slices)])
        return self.got.get()

    def shoot(self, t, w, h, rays, slices):
        return Image.frombuffer("RGBA", (w, h), self.raw(t, w, h, rays, slices), "raw", "RGBA", 0, 1).convert("RGB")


def pack(frames, out, quality):
    """Frames as a WebP that plays round. Every frame is whole (kmax=1): with differences only, the shadows of a film whose
    camera moves gather squares after the first second, and it weighs no less."""
    ms = [round((i + 1) * 1000 / FPS) - round(i * 1000 / FPS) for i in range(len(frames))]
    frames[0].save(out, save_all=True, append_images=frames[1:], duration=ms, loop=0, quality=quality, method=4, kmin=0, kmax=1)


def film(scene, out, a):
    name, began = scene.name[:-len(".shot.js")], time.time()
    if name == "cover":                 # one picture, wide and low
        with Set(scene) as s:
            s.shoot(0, 2400, 800, 128, 4).resize((1600, 533), Image.LANCZOS).save(out / "cover.png", optimize=True)
        return print(f"cover: {(out / 'cover.png').stat().st_size / 1e6:.2f} MB", flush=True)
    w = 1440 if a.mp4 else 1080
    h = w * 2 // 3
    frames = {}

    def some(k):                        # every a.jobs-th frame: the drawing of the window waits for the processor, not for the card
        with Set(scene) as s:
            n = round(s.dur * FPS)
            for i in range(k, n, a.jobs):
                frames[i] = s.shoot(i / FPS, w, h, a.rays or 80, a.slices or 5)
        return n

    with ThreadPoolExecutor(a.jobs) as pool:
        n = max(pool.map(some, range(a.jobs)))
    if a.mp4:
        subprocess.run(["ffmpeg", "-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{w}x{h}", "-r", str(FPS), "-i", "-", "-vf", "scale=out_color_matrix=bt709:out_range=tv",
                        "-c:v", "libx264", "-preset", "slow", "-crf", "18", "-pix_fmt", "yuv420p", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709",
                        "-movflags", "+faststart", str(out / f"{name}.mp4")], input=b"".join(frames[i].tobytes() for i in range(n)), check=True, creationflags=QUIET)
    if a.frames:
        for i in range(n):
            frames[i].resize((W, H), Image.LANCZOS).save(a.frames / f"{name}-{i:03d}.png", compress_level=1)
    pack([frames[i].resize((W, H), Image.LANCZOS) for i in range(n)], out / f"{name}.webp", a.quality)
    print(f"{name}: {n / FPS:.1f} s, {(out / f'{name}.webp').stat().st_size / 1e6:.2f} MB, made in {time.time() - began:.0f} s", flush=True)


def tiles(ims, cols, labels=None):
    w, h = ims[0].size
    sheet = Image.new("RGB", (cols * w, math.ceil(len(ims) / cols) * h))
    for i, im in enumerate(ims):
        if labels:
            ImageDraw.Draw(im).text((6, 4), labels[i], fill=(255, 120, 120))
        sheet.paste(im, (i % cols * w, i // cols * h))
    return sheet


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("what", help="a version, or: sheet, still, small")
    ap.add_argument("film", nargs="?")
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--only", default="")
    ap.add_argument("--at", default="")
    ap.add_argument("--n", type=int, default=16)
    ap.add_argument("--cols", type=int, default=4)
    ap.add_argument("--rays", type=int, default=0)
    ap.add_argument("--slices", type=int, default=0)
    ap.add_argument("--quality", type=int, default=36, help="of the webp")
    ap.add_argument("--jobs", type=int, default=4, help="browsers at once")
    ap.add_argument("--frames", type=Path, help="a folder for the single frames too")
    ap.add_argument("--mp4", action="store_true")
    a = ap.parse_args()
    if a.what == "small":
        ims = []
        for f in sorted(Path(a.film).glob("*.webp")):
            im = Image.open(f)
            if getattr(im, "n_frames", 1) < 2:
                continue
            for i in (0, im.n_frames // 3, im.n_frames * 2 // 3):
                im.seek(i)
                one = Image.new("RGB", (610, 267), "white")
                one.paste(im.convert("RGB").resize((400, 267), Image.LANCZOS), (0, 0))
                one.paste(im.convert("RGB").resize((200, 133), Image.LANCZOS), (405, 0))
                ims.append(one)
        return tiles(ims, 3).save(a.out)
    if a.what in ("sheet", "still"):
        scene = HERE / f"{a.film}.shot.js"
        a.out.mkdir(parents=True, exist_ok=True)
        name = scene.name[:-len(".shot.js")]
        with Set(scene) as s:
            times = [float(x) for x in a.at.split(",") if x]
            if a.what == "still":
                for t in times or [0.]:
                    s.shoot(t, *((1500, 500) if name == "cover" else (1440, 960)), a.rays or 96, a.slices or 4).save(a.out / f"{name}-{t:05.2f}.png")
            else:
                times = times or [i * s.dur / a.n for i in range(a.n)]
                ims = [s.shoot(t, 720, 480, a.rays or 40, a.slices or 2).resize((480, 320), Image.LANCZOS) for t in times]
                tiles(ims, a.cols, [f"{t:.2f}" for t in times]).save(a.out / f"{name}-sheet.png")
        return None
    only = [x for x in a.only.split(",") if x]
    scenes = [f for f in sorted((HERE / a.what).glob("*.shot.js")) if not only or f.name[:-len(".shot.js")] in only]
    a.out.mkdir(parents=True, exist_ok=True)
    for f in sorted(scenes, key=lambda f: "/media/releases/" in f.read_text("utf-8")):      # one with pictures of the others in it comes last
        film(f, a.out, a)


if __name__ == "__main__":
    main()
