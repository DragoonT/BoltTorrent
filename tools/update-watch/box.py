"""A BoltTorrent installed in a folder of its own, with a list of torrents that really send, for `watch.py` and `show.py`.
Its registry and shortcuts are the sandbox's, all it hears and says stays on 127.0.0.1."""
import functools
import http.server
import json
import os
import shutil
import subprocess
import threading
import time
import winreg

import desk
import world

# Whose notifications these are, and the tasks of its button in the taskbar (the file's name is Windows' own hash of the
# program's id). A start writes both for the whole user, and they are the installed BoltTorrent's: `put_back` them as they were.
SENDER = r"Software\Classes\AppUserModelId\dev.bolttorrent.app"
TASKS = os.path.join(os.environ["APPDATA"], r"Microsoft\Windows\Recent\CustomDestinations\e49f2a36f0450d8c.customDestinations-ms")


def shared():
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, SENDER) as key:
            icon = winreg.QueryValueEx(key, "IconUri")[0]
    except OSError:
        icon = None
    try:
        with open(TASKS, "rb") as f:
            return icon, f.read()
    except OSError:
        return icon, None


def put_back(icon, tasks):
    if icon:
        with winreg.CreateKey(winreg.HKEY_CURRENT_USER, SENDER) as key:
            winreg.SetValueEx(key, "IconUri", 0, winreg.REG_SZ, icon)
    if tasks:
        with open(TASKS, "wb") as f:
            f.write(tasks)


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


class Box:
    """`work`: the folder tools\\update-test.ps1 worked in, from\\ and site\\; `out`: made anew; `on`: told of what happens;
    `torrents`: (name, bytes); `window`: more for window.json; `news`: the newer version is there to be found."""

    def __init__(self, work, out, on, torrents, window, news=True):
        self.out = os.path.abspath(out)
        if os.path.isdir(self.out) and os.listdir(self.out) and not os.path.isdir(os.path.join(self.out, "box")):
            raise SystemExit(f"{self.out} is not a folder of this script")
        shutil.rmtree(self.out, ignore_errors=True)
        root, self.data, files = (os.path.join(self.out, n) for n in ("box", "data", "files"))
        for folder in (files, os.path.join(self.data, "torrents")):
            os.makedirs(folder)
        self.on = on
        self.launches = os.path.join(root, "launches.txt")
        self.app = os.path.join(root, "Programs", "BoltTorrent", "bolttorrent.exe")
        self.config = os.path.join(self.out, "config.toml")

        # ---- a list of torrents that are whole, and somebody who takes them ----
        w = world.World(on)
        self.seeds, now = [], int(time.time())
        for i, (name, size) in enumerate(torrents):
            ih, raw, pieces, plen = world.make_torrent(files, name, size, f"http://127.0.0.1:{w.ports['tracker']}/announce")
            w.sizes[ih] = size, pieces, plen
            torrent = os.path.join(self.data, "torrents", ih + ".torrent")
            with open(torrent, "wb") as f:
                f.write(raw)
            self.seeds.append(dict(info_hash=ih, name=name, total_bytes=size, folder=files, torrent_file=torrent,
                                   added_unix=now - 90000 * (i + 1), uploaded_total=size * (i + 2), paused=False, kind="intake",
                                   finished_unix=now - 80000 * (i + 1), downloaded_total=size, queue_pos=i))
        # Through a proxy it opens no port, so the firewall asks nobody.
        self.keep("seeds.json", {"seeds": self.seeds, "settings": {
            "intake_proxy": f"socks5h://127.0.0.1:{w.ports['socks']}", "intake_dht": False, "intake_utp": False,
            "intake_lsd": False, "intake_upnp": False}})
        self.keep("window.json", {"lang": "en", "theme": "dark", "look": "tablo", "api_enabled": False, "tray": True, "last_tab": "intake",
                                  "last_torrent": self.seeds[min(2, len(self.seeds) - 1)]["info_hash"],
                                  "layout": {"tabs": {"one_list": True}}, **window})
        with open(self.config, "w", encoding="utf8") as f:
            f.write(f"interface = \"bolttorrent-update-test\"\ndata_dir = {json.dumps(self.data, ensure_ascii=False)}\n")

        # ---- GitHub, and the program ----
        site = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=os.path.join(work, "site")))
        threading.Thread(target=site.serve_forever, daemon=True).start()
        self.env = dict(os.environ, BOLTTORRENT_UPDATE_BASE=f"http://127.0.0.1:{site.server_address[1] if news else 9}")
        subprocess.run([os.path.join(work, "from", "bolttorrent-setup.exe"), "--install", "--quiet", "--root", root],
                       creationflags=0x08000000, check=True)
        self.says = open(os.path.join(self.out, "says.txt"), "ab", buffering=0)
        self.over = threading.Event()

    def keep(self, name, what):
        with open(os.path.join(self.data, name), "w", encoding="utf8") as f:
            json.dump(what, f)

    def ready(self):
        """The newer version is downloaded."""
        return os.path.exists(os.path.join(self.data, "updates", "bolttorrent-update.json"))

    def run(self, desktop, args=""):
        return desk.start(self.app, f'--config "{self.config}" {args}', desktop, self.env, self.says)

    def launch(self, desktop):
        """The sandbox only writes down what it would start: from now on that is started here, at once."""

        def look():
            done = 0
            while not self.over.is_set():
                try:
                    with open(self.launches, encoding="utf-8-sig") as f:
                        lines = f.read().splitlines()
                except OSError:
                    lines = []
                for line in lines[done:]:
                    exe, _, args = line.partition("\t")
                    self.on("mark", what="the new one is started")
                    desk.start(exe, args, desktop, self.env, self.says)
                done = max(done, len(lines))
                time.sleep(0.003)

        threading.Thread(target=look, daemon=True).start()

    def mine(self):
        """What runs of the sandbox: {pid: path}."""
        inside = self.out.lower() + os.sep
        return {pid: path for pid, (path, _) in desk.processes({}).items() if path.lower().startswith(inside)}
