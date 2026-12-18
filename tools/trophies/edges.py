"""What touches the edge of the canvas, where it would look cut off.

    py -3.12 edges.py            every trophy whose edge pixels are drawn on in some frame

Prints the strongest alpha (0..255) on each side and the frame it comes in. Left out: the ribbons
of the medals, which hang from the top edge.
"""
import os
import sys

import numpy as np
from rlottie_python import LottieAnimation

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import art  # noqa: E402

SIZE, LIMIT = 256, 24
RIBBONS = {"copies_10", "copies_100", "copies_1000", "copies_10000"}


def worst(data):
    a = LottieAnimation.from_data(data.decode())
    out = {}
    for t in range(180):
        alpha = np.asarray(a.render_pillow_frame(frame_num=t, width=SIZE, height=SIZE).convert("RGBA"))[..., 3]
        for side, line in (("top", alpha[0]), ("bottom", alpha[-1]), ("left", alpha[:, 0]), ("right", alpha[:, -1])):
            v = int(line.max())
            if v > out.get(side, (0, 0))[0]:
                out[side] = (v, t)
    return {s: v for s, v in out.items() if v[0] > LIMIT}


if __name__ == "__main__":
    bad = 0
    for key in art.ALL:
        got = worst(art.build(key).data())
        if key in RIBBONS:
            got.pop("top", None)
        if got:
            bad += 1
            print(f"{key:15}", "  ".join(f"{s} {v} (frame {t})" for s, (v, t) in got.items()))
    print(f"{bad} of {len(art.ALL)} touch an edge")
    sys.exit(bool(bad))
