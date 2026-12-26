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

a = argparse.ArgumentParser()
a.add_argument("--work", required=True, help="from and site of a run of the update's test")
a.add_argument("--out", default=os.path.join(tempfile.gettempdir(), "bolttorrent-show"), help="made anew each time")
a.add_argument("--lang", choices=("en", "ru"), default="en")
a.add_argument("--theme", choices=("dark", "light"), default="dark")
a.add_argument("--look", choices=("tablo", "classic"), default="tablo")
o = a.parse_args()

NAMES = ("Arch Linux 2026.12.01.iso", "Blender Open Movies 4K.mkv", "Debian 13.2 DVD.iso", "Freesound nature sounds.flac",
         "OpenStreetMap Europe extract.zip", "Ubuntu 26.04 Desktop.iso", "Moby-Dick audiobook.flac", "MIT Calculus lectures.mkv")
TORRENTS = [(n, (12 + 5 * i) * 1_000_000) for i, n in enumerate(NAMES)]
# Closed, it quits: it is only to look at.
WINDOW = dict(lang=o.lang, theme=o.theme, look=o.look, tray=False)


def until_gone(runs):
    """Between the old one and the new one something of it always runs, but for a moment."""
    gone = 0
    while gone < 10:
        time.sleep(0.5)
        gone = 0 if runs() else gone + 1


def on_windows():
    import box

    theirs = box.shared()
    b = box.Box(o.work, o.out, lambda kind, **more: None, TORRENTS, WINDOW)
    try:
        b.launch(None)
        b.run(None, "--shown")
        until_gone(b.mine)
    finally:
        b.over.set()
        box.put_back(*theirs)
        b.says.close()
        shutil.rmtree(b.out, ignore_errors=True)


def on_a_mac():
    """The app of the test: «BoltTorrent Update Test», with an identifier of its own and no icon in the Dock."""
    name, ident = "BoltTorrent Update Test.app", "dev.bolttorrent.updatetest"
    app = os.path.expanduser(f"~/Applications/{name}")
    if os.path.exists(app):
        raise SystemExit(f"{app} is there already")
    register = ("/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister")
    quiet = dict(stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    _, config, _ = world.home(os.path.abspath(o.out), lambda kind, **more: None, TORRENTS, WINDOW)
    try:
        os.makedirs(os.path.dirname(app), exist_ok=True)
        subprocess.run(["ditto", os.path.join(o.work, "from", name), app], check=True)
        # As from the Dock: macOS starts it.
        subprocess.run(["open", app, "--env", f"BOLTTORRENT_UPDATE_BASE={world.site(os.path.join(o.work, 'site'))}",
                        "--args", "--config", config, "--shown"], check=True)
        until_gone(lambda: app + "/" in subprocess.run(["ps", "-axo", "comm="], capture_output=True, text=True).stdout)
    finally:
        # Nothing of it stays registered, wherever macOS has met it.
        known, path = {app}, ""
        for line in subprocess.run([register, "-dump"], capture_output=True, text=True, errors="replace").stdout.splitlines():
            if line.startswith("path:"):
                path = line[5:].strip().rsplit(" (0x", 1)[0]
            elif "identifier:" in line and ident in line:
                known.add(path)
        for p in known:
            subprocess.run([register, "-u", p], **quiet)
        subprocess.run(["defaults", "delete", ident], **quiet)
        shutil.rmtree(app, ignore_errors=True)
        shutil.rmtree(o.out, ignore_errors=True)


on_a_mac() if sys.platform == "darwin" else on_windows()
