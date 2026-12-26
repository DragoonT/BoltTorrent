"""An update to look at, on the screen: a BoltTorrent of its own with a newer version waiting, so that "Update" in its title can be
pressed. On Windows `--work` is the folder tools\\update-test.ps1 worked in, on a Mac target/update-test of the sources, where
tools\\mac-update-test.ps1 worked:

    py -3.12 show.py --work <folder> [--out <folder>] [--lang ru] [--theme light] [--look classic]

Close its window, and nothing of it is left. The installed BoltTorrent is not touched."""
import argparse
import os
import shutil
import subprocess
import sys
import tempfile
import time

import world

NAMES = ("Arch Linux 2026.12.01.iso", "Blender Open Movies 4K.mkv", "Debian 13.2 DVD.iso", "Freesound nature sounds.flac",
         "OpenStreetMap Europe extract.zip", "Ubuntu 26.04 Desktop.iso", "Moby-Dick audiobook.flac", "MIT Calculus lectures.mkv")
TORRENTS = [(n, (12 + 5 * i) * 1_000_000) for i, n in enumerate(NAMES)]
# Closed, it quits: it is only to look at.
WINDOW = dict(tray=False)


def until_gone(runs):
    """Between the old one and the new one something of it always runs, but for a moment."""
    gone = 0
    while gone < 10:
        time.sleep(0.5)
        gone = 0 if runs() else gone + 1


def on_windows(o, window):
    import box

    theirs = box.shared()
    b = box.Box(o.work, o.out, lambda kind, **more: None, TORRENTS, window)
    try:
        b.launch(None)
        b.run(None, "--shown")
        until_gone(b.mine)
    finally:
        b.over.set()
        box.put_back(*theirs)
        b.says.close()
        shutil.rmtree(b.out, ignore_errors=True)


NAME, IDENT = "BoltTorrent Update Test", "dev.bolttorrent.updatetest"


class Mac:
    """The app of the test: «BoltTorrent Update Test», with an identifier of its own. Nothing of it is left afterwards."""

    def __init__(self, work, out, torrents, window):
        self.work, self.out = work, os.path.abspath(out)
        self.app = os.path.expanduser(f"~/Applications/{NAME}.app")
        self.exe = os.path.join(self.app, "Contents/MacOS/bolttorrent")
        if os.path.exists(self.app):
            raise SystemExit(f"{self.app} is there already")
        self.data, self.config, _ = world.home(self.out, lambda kind, **more: None, torrents, window)

    def __enter__(self):
        os.makedirs(os.path.dirname(self.app), exist_ok=True)
        subprocess.run(["ditto", os.path.join(self.work, "from", f"{NAME}.app"), self.app], check=True)
        return self

    def open(self, *args):
        # As from the Dock: macOS starts it.
        subprocess.run(["open", self.app, "--env", f"BOLTTORRENT_UPDATE_BASE={world.site(os.path.join(self.work, 'site'))}",
                        "--args", "--config", self.config, "--shown", *args], check=True)

    def runs(self):
        return self.app + "/" in subprocess.run(["ps", "-axo", "comm="], capture_output=True, text=True).stdout

    def __exit__(self, *_):
        register = ("/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister")
        quiet = dict(stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        until_gone(self.runs)
        # Nothing of it stays registered, wherever macOS has met it.
        known, path = {self.app}, ""
        for line in subprocess.run([register, "-dump"], capture_output=True, text=True, errors="replace").stdout.splitlines():
            if line.startswith("path:"):
                path = line[5:].strip().rsplit(" (0x", 1)[0]
            elif "identifier:" in line and IDENT in line:
                known.add(path)
        for p in known:
            subprocess.run([register, "-u", p], **quiet)
        subprocess.run(["defaults", "delete", IDENT], **quiet)
        shutil.rmtree(self.app, ignore_errors=True)
        shutil.rmtree(self.out, ignore_errors=True)


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--work", required=True, help="from and site of a run of the update's test")
    a.add_argument("--out", default=os.path.join(tempfile.gettempdir(), "bolttorrent-show"), help="made anew each time")
    a.add_argument("--lang", choices=("en", "ru"), default="en")
    a.add_argument("--theme", choices=("dark", "light"), default="dark")
    a.add_argument("--look", choices=("tablo", "classic"), default="tablo")
    o = a.parse_args()
    window = dict(WINDOW, lang=o.lang, theme=o.theme, look=o.look)
    if sys.platform != "darwin":
        return on_windows(o, window)
    with Mac(o.work, o.out, TORRENTS, window) as mac:
        mac.open()
        # Its window is closed by whoever looks at it (`__exit__` waits for that).


if __name__ == "__main__":
    main()
