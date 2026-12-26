"""A BoltTorrent installed in a folder of its own, with a list of torrents that really send, for `watch.py` and `show.py`.
Its registry and shortcuts are the sandbox's, all it hears and says stays on 127.0.0.1."""
import os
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


class Box:
    """`work`: the folder tools\\update-test.ps1 worked in, from\\ and site\\; `out`: made anew; `on`: told of what happens;
    `torrents`: (name, bytes); `window`: more for window.json; `news`: the newer version is there to be found."""

    def __init__(self, work, out, on, torrents, window, news=True):
        self.out, self.on = os.path.abspath(out), on
        self.data, self.config, self.seeds = world.home(self.out, on, torrents, window)
        root = os.path.join(self.out, "box")
        self.launches = os.path.join(root, "launches.txt")
        self.app = os.path.join(root, "Programs", "BoltTorrent", "bolttorrent.exe")

        # ---- GitHub, and the program ----
        self.env = dict(os.environ, BOLTTORRENT_UPDATE_BASE=world.site(os.path.join(work, "site")) if news else "http://127.0.0.1:9")
        subprocess.run([os.path.join(work, "from", "bolttorrent-setup.exe"), "--install", "--quiet", "--root", root],
                       creationflags=0x08000000, check=True)
        self.says = open(os.path.join(self.out, "says.txt"), "ab", buffering=0)
        self.over = threading.Event()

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
