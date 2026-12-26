"""An update to look at, on the screen: a BoltTorrent of its own with a newer version waiting, so that "Update" in its title can be
pressed. py -3.12 show.py --work <update-test.ps1's folder> [--out <folder>] [--lang ru] [--theme light] [--look classic]
Quit it (its tray icon, or File > Quit), and nothing of it is left. The installed BoltTorrent is not touched."""
import argparse
import os
import shutil
import tempfile
import time

import box

a = argparse.ArgumentParser()
a.add_argument("--work", required=True, help="the folder tools\\update-test.ps1 worked in: from\\ and site\\")
a.add_argument("--out", default=os.path.join(tempfile.gettempdir(), "bolttorrent-show"), help="made anew each time")
a.add_argument("--lang", choices=("en", "ru"), default="en")
a.add_argument("--theme", choices=("dark", "light"), default="dark")
a.add_argument("--look", choices=("tablo", "classic"), default="tablo")
o = a.parse_args()

NAMES = ("Arch Linux 2026.12.01.iso", "Blender Open Movies 4K.mkv", "Debian 13.2 DVD.iso", "Freesound nature sounds.flac",
         "OpenStreetMap Europe extract.zip", "Ubuntu 26.04 Desktop.iso", "Moby-Dick audiobook.flac", "MIT Calculus lectures.mkv")
theirs = box.shared()
b = box.Box(o.work, o.out, lambda kind, **more: None, [(n, (12 + 5 * i) * 1_000_000) for i, n in enumerate(NAMES)],
            # Closed, it quits: it is only to look at.
            dict(lang=o.lang, theme=o.theme, look=o.look, tray=False))
try:
    b.launch(None)
    b.run(None, "--shown")
    # Between the old one and the new one something of the sandbox always runs, but for a moment.
    gone = 0
    while gone < 10:
        time.sleep(0.5)
        gone = 0 if b.mine() else gone + 1
finally:
    b.over.set()
    box.put_back(*theirs)
    b.says.close()
    shutil.rmtree(b.out, ignore_errors=True)
