"""Cups for the five ratio tiers. Each does what its number says: x2 becomes two, x5 spins like a top,
x10 throws its gold about, x50 grows its crystals anew, x100 breaks out of its own wings.

The handles, the crest and the lettering turn with the bowl; what leaves the cup comes out from behind
its near lip."""
from acting import *  # noqa: F403
from art import trophy

ACCENT = {"X2": "#17bdc3", "X5": "#3553ed", "X10": "#f82450", "X50": "#7245fa", "X100": "#0f99ff"}


def handle(g, pts, mat, yaw, w=17, step=4, flap=None):
    """Two tubes mirrored about the axis; they come and go with the turn. flap(f): degrees they lift,
    a little late after the bowl."""
    for side in (1, -1):
        k = spline(*[(CX + side * p[0], *p[1:]) for p in pts], closed=False)
        h = g.group(pivot=(CX, 256), s=B(lambda t: (100 * math.cos(math.radians(yaw(t))), 100), step))
        if flap:
            h = h.group(pivot=(CX + side * pts[-1][0], pts[-1][1]), r=B(lambda f, s=side: -s * flap(f), step))
        b = k.bbox()
        h.stroke(k, mat.dark, w + 15)
        h.stroke(k, lin((b[0], b[1]), (b[2], b[3]), *mat.fill[:6]), w)
        h.stroke(k.move(-w * 0.2, -w * 0.2), lin((b[0], b[1]), (b[0], b[3]), (0, mat.hi, 1), (0.75, mat.hi, 0.1)), w * 0.24)
        h.stroke(k.move(w * 0.26, w * 0.26), lin((b[0], b[1]), (b[0], b[3]), (0, mat.lo, 0.3), (1, mat.lo, 0.7)), w * 0.2)


def foot(g, y, mat, w, base, h=44):
    plinth(g, CX, y + 22, w + 34, h, base, r=8)
    body(g, rrect(CX - 38, y + 42, 76, 21, 6), mat, w=5, edge=2.5)
    plinth(g, CX, y, w, 14, mat, r=6)


def cup(t, mat, label, size, prof, stem, handles, yaw, label_y, label_r, inside, w=17, base="#3a2c4a", extra=None,
        parent=None, ip=0, op=END, step=4, flap=None, sides=None, light=((24, 70), (112, 163))):
    """The layer of a cup that hangs on `parent`. sides(layer): what stands behind the bowl."""
    root = t.layer("cup", parent, pivot=(CX, 476), ip=ip, op=op)
    foot(root, stem[-1][1], mat, stem[-1][0] * 2 + 16, enamel(base))
    st = turnedsolid(root, stem, mat, up=0, down=0.1)
    b = st.bbox()
    root.fill(st, lin((0, b[1]), (0, b[3]), (0, mat.lo, 0.8), (0.4, mat.lo, 0), (1, mat.lo, 0.1)))
    accent = ACCENT[label]
    # The two collars sit over the stem. The stone mounts on the front, below the bowl.
    for y, rad_ in ((325, 29), (353, 26)):
        plinth(root, CX, y, rad_ * 2, 8, mat, k=0.16, r=2)
    jewel(root, CX, 339, 13, accent, mat, 1.13)
    if sides:
        sides(root)
    if handles:
        handle(root, handles, mat, yaw, w, step, flap)
    sh = turnedsolid(root, prof, mat)
    # The upper and lower portions of the same reflection must move together.
    if label in ("X50", "X100"):
        left, top, right, bottom = sh.bbox()
        core = "#181384" if label == "X50" else "#164bdd"
        root.fill(sh, lin((left, 142), (right, 171), (0, core, 0.6), (0.25, core, 0.07),
                          (0.65, core, 0.58), (0.78, core, 0.85), (0.85, core, 0.17), (1, core, 0.82)))
        root.fill(sh, lin((256, top), (256, bottom), (0, "#d5ffff", 0.9), (0.44, "#66eaff", 0.0),
                          (0.83, "#9ba0ff", 0.24), (1, "#e4faff", 0.95)))
    if extra:
        extra(root, sh)
    # Enamel escutcheons carry the multiplier. Vary their cut with the rank.
    y = label_y
    a, b = {"X2": (74, 51), "X5": (79, 51), "X10": (92, 48), "X50": (94, 47), "X100": (103, 45)}[label]
    # Use the distance to the chord, not the radius of the bowl. A wide plaque would
    # otherwise float off the rim on the outside of a turn.
    reach = math.sqrt(label_r**2 - a**2)
    face = on_front(root, CX, label_y, reach, yaw, step)
    if label == "X2":
        plate = ell(CX, y, a, b)
    elif label in ("X5", "X50"):
        plate = poly((CX-a, y), (CX-a*0.72, y-b), (CX+a*0.72, y-b), (CX+a, y),
                     (CX+a*0.72, y+b), (CX-a*0.72, y+b), r=15)
    else:
        plate = poly((CX-a, y-b), (CX, y-b+5), (CX+a, y-b), (CX+a-13, y+b-12),
                     (CX, y+b+19), (CX-a+13, y+b-12), r=14)
    face.stroke(plate.move(0, 4), mat.dark, 16, o=58)
    face.stroke(plate, lin(*diag(plate.bbox()), mat.hi, mat.fill[1], mat.lo, mat.hi), 11)
    face.fill(plate, lin((CX, y-b), (CX, y+b), (0, tone(accent, -0.12)), (0.46, accent),
                         (0.47, tone(accent, -0.09)), (1, tone(accent, -0.25, 1, 14))))
    relief(face, text(label, FONT, size, CX, y, -4), mat, w=5)
    for q0, q1 in light:
        shine(root, sh, sh.bbox(), q0, q1, 0.6)
    mouth(root, prof[0][1], prof[0][0], mat, inside=inside)
    return root


def lip(t, parent, mat, y, r):
    """The near half of the rim once more, over what comes out of the cup."""
    k = r * 0.2
    front = t.layer("lip", parent, pivot=(CX, 476))
    front.stroke(arc(CX, y, r - 6, k - 2, 0, 180, 6), lin((CX - r, 0), (CX + r, 0), *mat.fill[::-1]), 13)
    front.stroke(arc(CX, y, r - 6, k - 2, 25, 165, 4), mat.hi, 3.6, o=95)
    front.stroke(arc(CX, y, r + 3.5, k + 3.5, 0, 180, 6), mat.dark, 7.5)
    front.stroke(arc(CX, y, r - 13, k - 6, 8, 172, 6), mat.line[1], 3.4)
    return front


TURN = 136       # the frame at which the two cups of ratio_2 are one again


@trophy("ratio_2", fit=(1.08, (256, 498)))
def ratio_2(t):
    """Twice over: it jumps up as one cup, comes down as two, and they think better of it."""
    y0, q0 = leap(74, 8, 40, wind=13, land=0.13, stretch=0.05)
    y1, q1 = leap(64, 96, 34, wind=12, land=0.15, stretch=0.08)
    apart = (lambda f: smooth((f - 24) / 32) * (1 - smooth((f - 109) / 26)))
    small = (lambda f: smooth((f - 20) / 17) * (1 - smooth((f - 124) / 22)))

    def one(name, side, ip, op):
        lean = (lambda f: side * (0.18 * during(f, 24, 58, 12) - 0.07 * settle(f, 61, 1.0, 24, 0.05) * during(f, 61, 106, 4)
                                  - 0.30 * during(f, 108, 135, 9)))
        body_ = pose(t, name, None, (CX, 476), d=lambda f: (side * 112 * apart(f), y0(f) + y1(f)), lean=lean,
                     squash=lambda f: q0(f) + q1(f) + (0.04 * math.sin(f * 0.35) * during(f, 74, 98)), k=lambda f: 1 - 0.43 * small(f))
        yaw = (lambda f: 26 * side * apart(f) + 9 * math.sin(TAU * f / END) * calm(f))
        cup(t, BRONZE, "X2", 78,
            [(112, 112, 0), (110, 190), (82, 268), (26, 312, 0)],
            [(22, 300, 0), (17, 330), (24, 356), (58, 388, 0)],
            [(104, 138), (160, 132), (170, 190), (120, 248), (78, 262)], yaw, 200, 96, "#5a240a", w=18,
            parent=body_, ip=ip, op=op, step=3, flap=lambda f: 11 * settle(f, 61, 1, 20) + 13 * settle(f, 144, 1, 20) * (1 - smooth((f - 164) / 14)),
            light=((64, 98),) if op == TURN else ((0, 23),) if not ip else ((146, 178),))
        return body_
    for side in (-1, 1):
        g = ground(t, y=484, r=132)
        g.tr["d"] = B(lambda f, s=side: (s * 114 * apart(f), 0), 3)
        g.tr["s"] = B(lambda f: (100 * (1 - 0.43 * small(f)) * clamp(1 + (y0(f) + y1(f)) / 200, 0.4), 14 * (1 - 0.3 * apart(f))), 3)
        g.tr["o"] = B(lambda f: 55 + 25 * apart(f), 4)
    dust(t, None, 144, 474, 61, 0.7)
    dust(t, None, 368, 474, 61, 0.7)
    dust(t, None, CX, 474, 142, 1.5)
    burst(t, None, (CX, 220), 12, 131, stars(14, GOLD), power=186, up=0.8, spread_=360, dur=42, fall=0.12, seed=4, stagger=0.15)
    # The cup and its double are the same picture where they change places, so nobody sees it.
    one("left", -1, 24, TURN)
    one("right", 1, 24, TURN)
    whole = one("one", 0, 0, 24)
    after = one("one again", 0, TURN, END)
    spark(t, 168, 128, 0, 38, parent=whole, dur=22)
    spark(t, 104, 262, 74, 34)
    spark(t, 330, 258, 88, 30)
    spark(t, 340, 250, 152, 34, parent=after, dur=27)
