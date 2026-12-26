"""An update on a Mac, timed: the test's own app updates itself on the screen, and `eyes.swift` writes down each change of what stands
there. Run it on the Mac, in the sources, after tools\\mac-update-test.ps1 -Prepare -Folder Developer/BoltTorrent:

    python3 -X utf8 tools/update-watch/mac.py --work target/update-test --out /tmp/bolttorrent-watch

It is seen on the screen for about twenty seconds and takes the keys: only where nobody works, or who is asked. See README.md."""
import argparse
import json
import os
import subprocess
import sys
import threading
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import show  # noqa: E402

a = argparse.ArgumentParser()
a.add_argument("--work", required=True, help="from and site of a run of the update's test")
a.add_argument("--out", required=True, help="made anew each time")
a.add_argument("--after", type=int, default=7000, help="milliseconds until Update is pressed")
a.add_argument("--torrents", type=int, default=8)
a.add_argument("--behind", action="store_true", help="another program has the keys meanwhile")
o = a.parse_args()

here = os.path.dirname(os.path.abspath(__file__))
eyes = os.path.join(o.work, "eyes")
subprocess.run(["swiftc", "-O", "-suppress-warnings", os.path.join(here, "eyes.swift"), "-o", eyes], check=True)
lines = []


def look(p):
    for line in p.stdout:
        lines.append(json.loads(line))


torrents = [show.TORRENTS[i % 8] if i < 8 else (f"torrent {i}.bin", 400_000) for i in range(o.torrents)]
acts = ["--film", os.path.join(o.out, "film"), "--film-span", "600000-600100", "--act", f"{o.after} update"]
with show.Mac(o.work, o.out, torrents, dict(show.WINDOW)) as mac:
    seen = subprocess.Popen([eyes, show.NAME, str(o.after / 1000 + 12)], stdout=subprocess.PIPE, text=True)
    threading.Thread(target=look, args=(seen,), daemon=True).start()
    mac.open(*acts)
    if not o.behind:
        # Started from a shell it does not always come to the front by itself.
        time.sleep(2)
        subprocess.run(["osascript", "-e", f'tell application "System Events" to set frontmost of (first process whose bundle identifier is "{show.IDENT}") to true'])
    seen.wait()
    subprocess.run([mac.exe, "--config", mac.config, "--do", "quit"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    log = os.path.join(mac.data, "updates", "helper.log")
    print(open(log).read() if os.path.exists(log) else "the helper wrote nothing")

pids = []
for line in lines:
    for w in line.get("windows", []) + line.get("programs", []):
        if w["pid"] not in pids:
            pids.append(w["pid"])
began = lines[0]["t"]
names = {pid: chr(ord("A") + i) for i, pid in enumerate(pids)}
was, bare, first, bare_since = "", 0.0, False, None
for line in lines:
    if "windows" not in line:
        print(f"{line['t'] - began:8.3f}  looked {line['looks']} times")
        continue
    there = [w for w in line["windows"] if w["alpha"] > 0.99]
    first = first or bool(there)
    if first and not there and bare_since is None:
        bare_since = line["t"]
    if there and bare_since is not None:
        bare, bare_since = bare + line["t"] - bare_since, None
    who = lambda pid: names.get(pid, "another")  # noqa: E731
    text = "  ".join(f"{who(w['pid'])}{w['at']}{'' if w['alpha'] == 1 else ' alpha %s' % w['alpha']}{' under %d' % w['under'] if w['under'] else ''}{' above all' if w['above'] else ''}"
                     for w in line["windows"]) or "no window"
    text += f"  | keys {who(line['keys'])}, menus {who(line['menus'])}, in the Dock {''.join(who(p['pid']) for p in line['programs'] if p['dock']) or 'nobody'}"
    if text != was:
        was = text
        print(f"{line['t'] - began:8.3f}  {text}")
print(f"no window for {bare * 1000:.0f} ms between the first one and the last")
