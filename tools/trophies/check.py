"""One look at a trophy while it is being drawn: its film as a picture, and everything a machine can tell.

    py -3.12 check.py whale ant               the numbers; exits with 1 if a gate is missed
    py -3.12 check.py --out DIR whale ant     and DIR\\whale.png, DIR\\ant.png (sheet.py --film)
    py -3.12 check.py                         every trophy

The gates are the ones of STYLE.md: nothing cut off by the canvas, no holes, jumps or flashes, a loop that
closes, a file Telegram would take, a silhouette that really acts, a thing that fills its canvas.
"""
import os
import sys
from concurrent.futures import ProcessPoolExecutor

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import art  # noqa: E402
import build  # noqa: E402
import edges  # noqa: E402
import measure  # noqa: E402
import sheet  # noqa: E402

STORY, FILL, MOVE = 0.30, 0.82, 1.6


def one(key, out=None):
    t = art.build(key)
    data = t.data()
    bad = [b.split(": ", 1)[1] for b in build.check(key, t.lottie(), len(t.tgs()))]
    bad += edges.inspect(data)
    last, first, next_ = (np.asarray(sheet.on(f, sheet.DARK), np.float32) for f in sheet.frames(data, (179, 0, 1), 192))
    seam, step = np.abs(last - first).mean(), np.abs(next_ - first).mean()
    if seam > step * 1.3 + 0.5:
        bad.append(f"the loop does not close: {seam:.2f} against {step:.2f}")
    n = measure.look(data, t.poster)
    for name, least in (("story", STORY), ("fill", FILL), ("move", MOVE)):
        if n[name] < least:
            bad.append(f"{name} {n[name]:.2f} is under {least}")
    # What the window's own player has to draw at once, at the busiest frame.
    busy = max(sum(count(l["shapes"]) for l in t.lottie()["layers"] if l["ty"] == 4 and l["ip"] <= f < l["op"]) for f in range(0, 180, 6))
    if out:
        sheet.film(os.path.join(out, key + ".png"), key)
    return key, len(t.tgs()), busy, n, bad


def count(items):
    return sum(count(i["it"]) if i["ty"] == "gr" else i["ty"] in ("fl", "gf", "st", "gs") for i in items)


def main(args):
    out = None
    if args[:1] == ["--out"]:
        out, args = args[1], args[2:]
        os.makedirs(out, exist_ok=True)
    keys, wrong = args or art.ALL, 0
    with ProcessPoolExecutor(min(len(keys), max(2, (os.cpu_count() or 4) - 2))) as pool:
        for key, size, busy, n, bad in pool.map(one, keys, [out] * len(keys)):
            wrong += bool(bad)
            print(f"{key:15} {size / 1024:4.0f} KB {busy:4} paints  " + "  ".join(f"{k} {v:4.2f}" for k, v in n.items()))
            for b in bad:
                print("                  !!", b)
    print(f"{len(keys) - wrong} of {len(keys)} pass")
    sys.exit(bool(wrong))


if __name__ == "__main__":
    main(sys.argv[1:])
