"""One BoltTorrent takes the place of another, in the desktop this runs in (`linux.sh` starts it). The old one is asked to make
way as an update asks it, the new one is the same program again."""
import argparse, ctypes, glob, json, mmap, os, re, shutil, subprocess, sys, threading, time
from pathlib import Path

SIGNS = "make-way let-go taken-over look looked no-look name named no-name hidden placed".split()  # winint/src/handover/linux.rs
HERE = Path(os.environ["T"])
JS = """var l = typeof workspace.stackingOrder !== "undefined" ? workspace.stackingOrder : workspace.clientList();
var a = typeof workspace.activeWindow !== "undefined" ? workspace.activeWindow : workspace.activeClient;
console.info("BTWIN " + l.map(function (w) { var g = w.frameGeometry; return w.caption + " " + g.x + "," + g.y + " " + g.width + "x" + g.height + (w === a ? " keys" : ""); }).join(" | "));"""


def said(*words):
    return subprocess.run(words, capture_output=True, text=True, timeout=20).stdout


def in_shell(js):
    return said("gdbus", "call", "--session", "--dest", "org.gnome.Shell", "--object-path", "/org/gnome/Shell",
                "--method", "org.gnome.Shell.Eval", js)


def windows(on):
    """What the desktop has, one after the other: name, place, size, whether it has the keys."""
    if on == "gnome":
        got = in_shell("global.get_window_actors().map(a=>a.meta_window).map(w=>{let r=w.get_frame_rect();return `${w.title} "
                       "${r.x},${r.y} ${r.width}x${r.height}${w.has_focus()?' keys':''}`}).join(' | ')")
        return got.strip().removeprefix("(true, '\"").removesuffix("\"')")
    if on == "kde":
        script = HERE / "windows.js"
        script.write_text(JS)
        gdbus = ["gdbus", "call", "--session", "--dest", "org.kde.KWin", "--object-path"]
        got = said(*gdbus, "/Scripting", "--method", "org.kde.kwin.Scripting.loadScript", str(script), f"x{time.time()}")
        n = re.search(r"\d+", got)[0]
        for path in (f"/Scripting/Script{n}", f"/{n}"):
            said(*gdbus, path, "--method", "org.kde.kwin.Script.run")
        time.sleep(0.2)
        return ([line.split("BTWIN ")[1].strip() for line in open(HERE / "shell.log", errors="replace") if "BTWIN" in line] or [""])[-1]
    if on in ("tile", "server"):
        got = subprocess.run("swaymsg -t get_tree", shell=True, capture_output=True, text=True).stdout
        found = []

        def walk(node):
            if node.get("pid") and node.get("app_id"):
                r = node["rect"]
                found.append(f"{node['name']} {r['x']},{r['y']} {r['width']}x{r['height']}{' keys' if node['focused'] else ''}")
            for n in node.get("nodes", []) + node.get("floating_nodes", []):
                walk(n)
        walk(json.loads(got))
        return " | ".join(found)
    if on == "x11":
        ids = re.findall(r"0x[0-9a-f]+", said("xprop", "-root", "_NET_CLIENT_LIST"))
        active = said("xprop", "-root", "_NET_ACTIVE_WINDOW")
        rows = []
        for i in ids:
            v = dict(re.findall(r"(Absolute upper-left X|Absolute upper-left Y|Width|Height): +(-?\d+)", said("xwininfo", "-id", i)))
            name = re.search(r'"(.*)"', said("xprop", "-id", i, "_NET_WM_NAME"))
            rows.append(f"{name[1] if name else '?'} {','.join(list(v.values())[:2])} {'x'.join(list(v.values())[2:])}{' keys' if i in active else ''}")
        return " | ".join(rows)
    # labwc tells no places: they are measured in the pictures.
    return said("wlrctl", "toplevel", "list").strip().replace("\n", " | ")


class Signs:
    """The page of memory a BoltTorrent has its signs in."""

    def __init__(self, pid):
        self.pid = pid
        with open(f"/dev/shm/bolttorrent-{pid}", "r+b") as f:
            self.map = mmap.mmap(f.fileno(), 0)
        self.word = ctypes.c_uint32.from_buffer(self.map, 8)

    def ask(self):
        self.word.value |= 1
        ctypes.CDLL(None).syscall({"x86_64": 202, "aarch64": 98}[os.uname().machine], ctypes.byref(self.word), 1, 2**31 - 1, 0, 0, 0)

    def watch(self, rows, ends):
        was = 0
        while not ends.is_set():
            now = self.word.value
            for i, name in enumerate(SIGNS):
                if (now & ~was) >> i & 1:
                    rows.append((time.time(), name))
            was = now
            time.sleep(0.001)


def film(on, folder, ends):
    if on in ("gnome", "kde"):
        from gi.repository import Gio, GLib
        bus = Gio.bus_get_sync(Gio.BusType.SESSION)
    while not ends.is_set():
        to = folder / f"{time.time():.3f}.ppm"
        if on == "gnome":
            bus.call_sync("org.gnome.Shell.Screenshot", "/org/gnome/Shell/Screenshot", "org.gnome.Shell.Screenshot", "Screenshot",
                          GLib.Variant("(bbs)", (False, False, str(to.with_suffix(".png")))), None, 0, 5000, None)
        elif on == "kde":
            r, w = os.pipe()
            got = bytearray()

            def read():
                while part := os.read(r, 1 << 20):
                    got.extend(part)
            reader = threading.Thread(target=read)
            reader.start()
            fds = Gio.UnixFDList.new()
            n = fds.append(w)
            os.close(w)
            answer, _ = bus.call_with_unix_fd_list_sync(
                "org.kde.KWin.ScreenShot2", "/org/kde/KWin/ScreenShot2", "org.kde.KWin.ScreenShot2", "CaptureWorkspace",
                GLib.Variant("(a{sv}h)", ({"native-resolution": GLib.Variant("b", True)}, n)), None, 0, 5000, fds, None)
            m, fds = answer.unpack()[0], None
            reader.join()
            os.close(r)
            rgb = bytearray(m["width"] * m["height"] * 3)
            rgb[0::3], rgb[1::3], rgb[2::3] = got[2::4], got[1::4], got[0::4]
            to.write_bytes(b"P6 %d %d 255\n" % (m["width"], m["height"]) + rgb)
        elif on == "x11":
            subprocess.run(["import", "-window", "root", "-depth", "8", str(to)], capture_output=True)
        else:
            subprocess.run(["grim", "-t", "ppm", str(to)], capture_output=True)


def without(folder):
    """The pictures in which there is no window: nothing but the desktop's one dark colour round the middle."""
    names, empty = sorted(folder.glob("*.p*")), []
    for f in names:
        if f.suffix == ".png":
            done = subprocess.run(["convert", str(f), "-depth", "8", str(f.with_suffix(".ppm"))], capture_output=True)
            f.unlink()
            if done.returncode:  # the last one, cut short
                continue
            f = f.with_suffix(".ppm")
        data = f.read_bytes()
        head = re.match(rb"P6\s+(\d+)\s+(\d+)\s+255\s", data)
        if not head:
            continue
        w, h, at = int(head[1]), int(head[2]), head.end()
        row = at + h // 2 * w * 3
        spots = [data[row + x * 3: row + x * 3 + 3] for x in range(w // 4, w * 3 // 4, 7)]
        if max(max(s) for s in spots) < 150:
            empty.append(float(f.stem))
    return len(names), empty


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--on")
    a.add_argument("--bin")
    a.add_argument("--out", type=Path)
    a.add_argument("--times", type=int, default=1)
    a.add_argument("--first", default="")
    a.add_argument("--no-film", action="store_true")
    a.add_argument("--shell", type=int)
    a = a.parse_args()
    data = HERE / "swap"
    data.mkdir()
    (data / "config.toml").write_text(f'data_dir = "{data}"\n')
    (data / "window.json").write_text('{"look":"tablo","lang":"en"}')

    def start(name, *more):
        env = {**os.environ, "RUST_LOG": "info"}
        return subprocess.Popen([a.bin, *more, "--config", str(data / "config.toml")], env=env,
                                stdout=open(data / f"{name}.log", "w"), stderr=subprocess.STDOUT)

    def until(seconds, what):
        end = time.time() + seconds
        while not what() and time.time() < end:
            time.sleep(0.02)
        return what()

    old = start("0")
    until(20, lambda: "BoltTorrent" in windows(a.on))
    time.sleep(3)
    if a.on == "gnome":
        in_shell("Main.overview.hide()")
        in_shell(f"global.get_window_actors().map(a=>a.meta_window).forEach(w=>{{{'w.maximize(3)' if a.first == 'maximize' else 'w.move_frame(true,140,180)' if a.first == 'move' else ''}}})")
    elif a.on == "x11" and a.first == "move":
        said("xdotool", "search", "--name", "BoltTorrent", "windowsize", "960", "640", "windowmove", "200", "150")
    time.sleep(1.5)
    first, right = windows(a.on), True
    print("before", first)
    for n in range(1, a.times + 1):
        rows, ends, folder = [], threading.Event(), a.out / str(n)
        signs = Signs(old.pid)
        folder.mkdir(parents=True)
        threads = [threading.Thread(target=signs.watch, args=(rows, ends))]
        if not a.no_film:
            threads.append(threading.Thread(target=film, args=(a.on, folder, ends)))
        for t in threads:
            t.start()
        time.sleep(0.4)
        asked = time.time()
        signs.ask()
        until(20, lambda: signs.word.value & 2)
        new = start(str(n), "--shown")
        gone = until(20, lambda: old.poll() is not None)
        ended = time.time()
        time.sleep(2.4)
        ends.set()
        for t in threads:
            t.join()
        now = windows(a.on)
        pictures, empty = without(folder)
        lives = not a.shell or os.path.exists(f"/proc/{a.shell}")
        off = [abs(int(x) - int(y)) for x, y in zip(re.findall(r"-?\d+", first), re.findall(r"-?\d+", now))]
        # KDE 5 puts a window that belongs to another one pixel off its middle.
        there = re.sub(r"\d+", "", first) == re.sub(r"\d+", "", now) and max(off, default=0) <= (1 if a.on == "kde" else 0)
        ok = there and gone and old.returncode == 0 and new.poll() is None and lives and len(empty) < (4 if a.on in ("tile", "server") else 1)
        right &= ok
        taken = [float(f.stem) for f in folder.glob("*")] or [0]
        apart = (max(taken) - min(taken)) / len(taken)
        print(f"after {n} ", now, "  <-- not right" if not ok else "  (a pixel off)" if any(off) else "")
        print(f"   the old one was asked, and gone {ended - asked:.2f} s later; {pictures} pictures, {apart * 1000:.0f} ms apart, "
              f"{len(empty)} without a window" + ("" if lives else "; THE DESKTOP HAS ENDED"))
        print("   " + ", ".join(f"{name} {(t - asked) * 1000:.0f}" for t, name in rows))
        for line in (data / f"{n}.log").read_text(errors="replace").splitlines():
            if re.search("WARN|ERROR|panick", line):
                print("   " + line[:200])
        if a.times > 1 and ok:
            shutil.rmtree(folder)
        if not lives or not gone:
            break
        old, first = new, now
    subprocess.run([a.bin, "--config", str(data / "config.toml"), "--do", "quit"], capture_output=True)
    until(15, lambda: old.poll() is not None)
    if left := glob.glob(f"/dev/shm/bolttorrent-*{old.pid}"):
        print("left behind", left)
        right = False
    print("all of it is right" if right else "NOT RIGHT")


sys.exit(main())
