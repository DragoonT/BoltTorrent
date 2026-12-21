"""Cups for the five ratio tiers. Each does what its number says: x2 becomes two, x5 spins like a top,
x10 throws its gold about, x50 grows its crystals anew, x100 breaks out of its own wings.

The handles, the crest and the lettering turn with the bowl; what leaves the cup comes out from behind
its near lip."""
from acting import *  # noqa: F403
from art import trophy

ICE = Mat(["#1c4f9c", "#3f86d8", "#1c4f9c"], ["#e9fbff", "#8fdcff", "#3f9cf0"], "#ffffff", "#1f5fb8",
          ramp=["#1b56b8", "#2f8cec", "#4fb0ff", "#8fdcff", "#d8f7ff", "#ffffff"])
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


@trophy("ratio_5", fit=(1.03, (256, 498)))
def ratio_5(t):
    """Fivefold: wound up, let go, it spins like a top, reels as it slows and stands."""
    turn = keyed((0, 0), (4, 0), (24, -46, "go"), (124, 1086), (146, 1078), (160, 1080), (END, 1080))
    # The slower it turns, the wider it reels, until it catches itself.
    reel = keyed((0, 0), (40, 0), (70, 0.3), (110, 1), (128, 0.7), (152, 0.14), (168, 0), (END, 0))
    y, q = leap(10, 12, 22, wind=14, land=0.1, stretch=0.05)

    def lean(f):
        return 0.10 * math.sin(TAU * (f - 34) / 27) * reel(f) - 0.13 * during(f, 6, 28, 9)
    shadow_of(t, 484, 132, height=y)
    root = pose(t, "top", None, (CX, 476), lean=lean, squash=lambda f: q(f) + 0.05 * reel(f),
                d=lambda f: (-10 * math.sin(TAU * (f - 34) / 27) * reel(f), y(f)),
                r=lambda f: 2.8 * math.sin(TAU * (f - 38) / 27) * reel(f))

    def ribs(g, sh):
        flutes(g, [(60, 300), (94, 264), (111, 226)], 14, turn, SILVER.dark, 60, 4, step=2)
        g.stroke(arc(CX, 128, 119, 24, 4, 176, 6), SILVER.dark, 4, o=60)
        g.stroke(arc(CX, 133, 119, 24, 4, 176, 6), SILVER.hi, 3, o=80)
        # A star on its back, so the far side has something to say as it goes past.
        back = on_front(g, CX, 196, 84, turn, 2, a0=180)
        s = star(CX, 196, 46, 21, 5, round_out=5)
        back.stroke(s, SILVER.dark, 13)
        back.fill(s, lin((210, 150), (300, 242), *enamel("#3553ed").fill))
    r = cup(t, SILVER, "X5", 78,
            [(120, 92, 0), (116, 178), (96, 252), (24, 308, 0)],
            [(20, 296, 0), (30, 318), (17, 340), (60, 388, 0)],
            [(112, 118), (150, 78), (186, 112), (160, 178), (150, 222), (104, 238)], turn, 196, 104, "#4b5a78", w=15,
            base="#20407c", extra=ribs, parent=root, step=2, light=((132, 170),))
    burst(t, root, (CX, 116), 10, 38, stars(13, SILVER), power=160, spread_=330, dur=58, seed=9, stagger=3.6, fall=0.5)
    spark(t, 150, 104, 0, 36, parent=r, dur=26)
    spark(t, 352, 96, 128, 40, parent=r)
    spark(t, 210, 262, 138, 32, parent=r, dur=40)


@trophy("ratio_10", fit=(1.0, (256, 498)))
def ratio_10(t):
    """Tenfold: it fills, it shakes, it cannot hold it, and gold goes everywhere."""
    boom = 58
    shake = (lambda f: smooth((f - 12) / 26) * (1 if f < boom else 0))
    y, q2 = leap(12, 122, 14, wind=8, land=0.1, stretch=0.03)

    def squash(f):
        fill = keyed((0, 0), (10, 0), (38, 0.05), (boom - 5, -0.035, "in"), (boom + 5, 0.17), (boom + 22, 0.03), (boom + 34, 0.07), (boom + 50, 0), (END, 0))
        return fill(f) + q2(f)
    lean = (lambda f: 0.05 * math.sin(f * 0.72) * shake(f) + 0.05 * settle(f, boom + 4, 1, 26, 0.05) * calm(f))
    yaw = (lambda f: 26 * math.sin(TAU * f / END) * calm(f) + 4 * math.sin(f * 0.72 + 1) * shake(f))
    shadow_of(t, 484, 132, height=y, wide=squash)
    root = pose(t, "body", None, (CX, 476), d=lambda f: (0, y(f)), lean=lean, squash=squash)
    fire_ = (lambda f: 1 + 0.35 * shake(f) + 0.75 * during(f, boom - 2, boom + 40, 12))
    halo(t, (CX, 118), 120, "#ffc93a", 0.42, fire_, root)

    def jewels(g, sh):
        flutes(g, [(50, 306), (88, 278), (110, 244)], 16, yaw, GOLD.dark, 70, 4.5)
        for i in range(12):
            a = 30 * i
            # The stones lie on the round of the bowl: the middle of the row hangs lower.
            j = on_front(g, CX, 124, 126, yaw, a0=a).group(
                d=B(lambda f, a=a: (0, 24 * math.cos(math.radians(a + yaw(f)))), 4))
            col = ("#ff3550", "#2fa8ff")[i % 2]
            j.fill(ell(CX, 124, 14), GOLD.dark)
            j.fill(ell(CX, 124, 10), rad((CX - 3, 120), 14, (0, "#ffffff"), (0.35, tone(col, 0.1)), (1, tone(col, -0.2))))
    r = cup(t, GOLD, "X10", 66,
            [(130, 98, 0), (124, 190), (98, 262), (24, 312, 0)],
            [(20, 300, 0), (33, 322), (18, 344), (64, 388, 0)],
            [(122, 128), (158, 74), (200, 100), (184, 160), (150, 190), (162, 226), (112, 246)], yaw, 210, 112, "#8a4606", w=16,
            base="#7a1230", extra=jewels, parent=root, flap=lambda f: 5 * math.sin(f * 0.72 + 2) * shake(f) + 10 * settle(f, boom + 3, 1, 24, 0.06),
            light=((66, 108), (134, 172)))
    # Gold rises to the brim while it shakes and sinks again when the best of it has gone.
    heap = t.layer("heap", r)
    heap.mask = join(arc(CX, 99, 116, 20, 0, 180, 6), Path([(140, 20) * 3, (372, 20) * 3], False))
    up = heap.group(d=B(lambda f: (0, 46 * (1 - smooth((f - 8) / 34)) + 46 * smooth((f - boom - 4) / 20)), 3), pivot=(CX, 100))
    for x, yy, k in ((186, 112, 20), (222, 104, 22), (262, 100, 24), (302, 106, 21), (330, 114, 18), (206, 118, 21), (244, 116, 23), (286, 118, 22)):
        c = ell(x, yy, k, k * 0.62, (x - CX) * 0.12)
        up.stroke(c, GOLD.dark, 9)
        up.fill(c, lin((x - k, yy - 10), (x + k, yy + 10), *GOLD.fill))
        up.stroke(ell(x, yy, k * 0.6, k * 0.36, (x - CX) * 0.12), GOLD.line[1], 3)
    burst(t, root, (CX, 104), 20, boom, coins(18), power=196, up=0.45, spread_=196, dur=64, fall=1.2, seed=5, stagger=0.8, flip=True, turn=120)
    burst(t, root, (CX, 104), 8, boom + 2, stars(11), power=180, spread_=230, dur=44, seed=12, stagger=0.4, fall=0.5)
    lip(t, r, GOLD, 98, 130)
    # The last one was late: straight up, and home into the cup.
    b0, b1 = boom + 8, 128
    l = t.layer("last coin", root, pivot=(0, 0), ip=b0, op=b1, d=B(lambda f: (CX - 6, 108 - 72 * 4 * ((f - b0) / (b1 - b0)) * (1 - (f - b0) / (b1 - b0))), 3, b0, b1),
                s=B(lambda f: (100 * max(abs(math.cos(f * 0.2)), 0.12), 100), 2, b0, b1))
    coins(19)(l, 0)
    lip(t, r, GOLD, 98, 130)
    spark(t, 146, 120, 0, 40, parent=r, dur=30)
    spark(t, 372, 88, 72, 44, parent=r)
    spark(t, 322, 270, 132, 44, parent=r)
    spark(t, 196, 300, 96, 32, parent=r)


def diamond(g, c, k, yaw, step=6, w=15):
    """A cut stone turning on its tip; the loop closes when it turns by eighths."""
    def ring_(r, y, off=0.0):
        return [(r * math.cos(math.radians(45 * i + off)), y, r * math.sin(math.radians(45 * i + off))) for i in range(8)]
    table, belt, tip = ring_(0.56, -0.46), ring_(1.0, -0.08, 22.5), (0.0, 0.98, 0.0)
    faces = [list(reversed(table))]
    for i in range(8):
        j = (i + 1) % 8
        faces += [[table[i], table[j], belt[i]], [table[j], belt[j], belt[i]], [belt[i], belt[j], tip]]

    def outward(f):
        n = normal(*f[:3])
        m = [sum(p[a] for p in f) / len(f) for a in range(3)]
        return f if sum(a * b for a, b in zip(n, m)) > 0 else list(reversed(f))
    solid(g, [outward(f) for f in faces], lambda f: View(yaw(f), 20, c=c, k=k), ICE, w=w, edge=2.4, step=step, gain=1.15, edge_o=85)


@trophy("ratio_50", fit=(0.89, (256, 498)))
def ratio_50(t):
    """Fiftyfold: the diamond dives in, the old crystals draw back, and new ones shoot out with it."""
    dive, out = 34, 66
    y, q2 = leap(10, 126, 14, wind=8, land=0.08, stretch=0.03)
    push = keyed((0, 0), (14, 0), (dive, 0.03), (dive + 9, 0.17), (out - 8, 0.13), (out - 2, 0.21, "out"), (out + 7, 0.0), (out + 22, 0.08), (out + 38, -0.02), (out + 50, 0), (END, 0))
    squash = (lambda f: push(f) + q2(f))
    lean = (lambda f: 0.045 * math.sin(f * 0.72) * during(f, dive + 6, out, 8) + 0.05 * settle(f, out + 6, 1, 24, 0.055) * calm(f))
    yaw = (lambda f: 24 * math.sin(TAU * f / END) * calm(f))
    shadow_of(t, 484, 132, height=y, wide=squash)
    root = pose(t, "body", None, (CX, 476), d=lambda f: (0, y(f)), squash=squash, lean=lean, step=3)
    light = t.null("light", root, d=B(lambda f: (0, 62 * during(f, dive, out + 4, 10)), 3))
    halo(t, (CX, 40), 130, "#8fdcff", 0.5, lambda f: 1 + 0.35 * during(f, out, out + 34, 10), light)

    def fans(g):
        # Two fans of cut crystal, each with a cyan plane and a violet reflection.
        for side in (-1, 1):
            fan = g.group(pivot=(CX, 255), s=B(lambda f: (100*math.cos(math.radians(yaw(f)*0.82)), 100), 4))
            for i, (x, yy) in enumerate(((156, 35), (231, 66), (216, 165))):
                socket = (CX + side*(40 + 10*i), 262 + 2*i)
                b = out + 3 * i
                grow = keyed((0, 1), (18 + 4 * i, 1, "in"), (dive + 8 + 3 * i, 0.3), (b, 0.26, "out"), (b + 9, 1.07), (b + 20, 0.93), (b + 32, 1.02), (b + 42, 1), (END, 1))
                one = fan.group(pivot=socket, s=B(lambda f, grow=grow: (100 * (0.55 + 0.45 * grow(f)), 100 * grow(f)), 3),
                                r=B(lambda f, s=side, b=b: s * 5 * settle(f, b + 6, 1, 18, 0.08), 3))
                tip = (CX + side*x, yy)
                mid = (CX + side*(x-13), yy + 56)
                left = (mid[0]-side*36, mid[1]+4)
                right = (mid[0]+side*32, mid[1]+14)
                stone = poly(socket, left, tip, right, r=4)
                one.stroke(stone, "#3735a0", 12)
                one.fill(stone, lin(tip, socket, "#a6ffff", "#16cdff", "#4e42ea", "#241665"))
                one.fill(poly(socket, mid, right), lin(tip, socket, "#edfaff", "#8982ff", "#301093"))
                one.fill(poly(tip, mid, left), "#ffffff", o=82)
                one.stroke(poly(tip, mid, socket, closed=False), "#d8fcff", 4)
                one.stroke(stone, "#b0e8ff", 3)
                wink(one, stone, b + 2, 15, 75)

    def ribs(g, sh):
        flutes(g, [(52, 304), (90, 270), (112, 236)], 16, yaw, PLAT.dark, 62, 4.5)
        for i in range(12):
            a = 30 * i
            j = on_front(g, CX, 122, 124, yaw, a0=a).group(d=B(lambda f, a=a: (0, 24 * math.cos(math.radians(a + yaw(f)))), 4))
            p = poly((CX, 108), (CX + 11, 122), (CX, 136), (CX - 11, 122), r=2)
            j.stroke(p, PLAT.dark, 9)
            j.fill(p, lin((CX - 10, 110), (CX + 10, 136), "#ffffff", ("#8fe0ff", "#c9b4ff")[i % 2], ("#2f8cf0", "#7a52e8")[i % 2]))
        # The stone lights the bowl from inside while it is in there.
        g.fill(sh, rad((CX, 190), 170, (0, "#ffffff", 0.95), (0.5, "#8ff0ff", 0.6), (1, "#8ff0ff", 0)), o=B(lambda f: 85 * during(f, dive + 4, out + 6, 9), 3))
    r = cup(t, PLAT, "X50", 64, [(128, 98, 0), (123, 188), (98, 260), (24, 310, 0)], [(20, 298, 0), (32, 320), (18, 342), (62, 388, 0)],
            None, yaw, 206, 110, "#26348f", w=15, base="#2b2470", extra=ribs, parent=root, sides=fans, light=((0, 30), (92, 134)))
    # It hangs over the rim, dives, and flies back out turning.
    high = keyed((0, 0), (8, 0), (20, -5, "in"), (dive + 6, 150), (out - 2, 150, "out"), (out + 24, 4), (out + 44, 5), (out + 62, 0), (END, 0))
    st = t.null("stone", r, pivot=(CX, 30), d=B(lambda f: (0, high(f)), 2), s=B(lambda f: (100 - 8 * during(f, 26, 42, 6),) * 2, 3))
    way = keyed((0, 0), (20, 6), (out, 45, "out"), (out + 66, 45 * 9), (END, 45 * 9))
    # A long clip above the near lip: below it the stone is inside the cup.
    g = t.layer("diamond", st)
    g.mask = Morph(lambda f: join(arc(CX, 98 - high(f), 117, 20, 0, 180, 6), Path([(100, -90 - high(f)) * 3, (412, -90 - high(f)) * 3], False)), 2)
    diamond(g, (CX, 18), 56, way, step=5)
    burst(t, root, (CX, 84), 10, out, lambda q, i: (q.stroke(p := poly((0, -13), (8, 0), (0, 13), (-8, 0)), "#2f56c8", 7), q.fill(p, ("#ffffff", "#9ff0ff", "#c9b4ff")[i % 3])),
          power=136, spread_=200, dur=48, seed=3, stagger=0.5, fall=0.9)
    lip(t, r, PLAT, 98, 128)
    spark(t, CX - 26, 4, 0, 40, parent=st, tint="#8fdcff", dur=24)
    spark(t, CX + 30, 6, out + 22, 50, parent=st, tint="#8fdcff")
    spark(t, 150, 124, 104, 38, parent=r)
    spark(t, 330, 270, 136, 42, parent=r)


@trophy("ratio_100", fit=(0.86, (256, 498)))
def ratio_100(t):
    """A hundredfold: the wings close round it, the fire goes down, and then it breaks out."""
    out = 64
    y, q2 = leap(17, out - 9, 30, wind=9, land=0.11, crouch=0.12, stretch=0.05)
    squash = (lambda f: 0.09 * during(f, 16, out - 4, 18) + q2(f))
    lean = (lambda f: 0.04 * math.sin(f * 0.72) * during(f, 34, out, 12) + 0.045 * settle(f, out + 32, 1, 24, 0.06) * calm(f))
    yaw = (lambda f: 22 * math.sin(TAU * f / END) * calm(f))
    shadow_of(t, 484, 132, height=y, wide=squash)
    root = pose(t, "body", None, (CX, 476), d=lambda f: (0, y(f)), squash=squash, lean=lean)
    roar = keyed((0, 1), (12, 1), (46, 0.34), (out - 4, 0.28, "out"), (out + 9, 1.0), (out + 26, 0.88), (out + 42, 1.05), (out + 56, 1), (END, 1))
    halo(t, (CX, 66), 160, "#4fa8ff", 0.55, lambda f: 0.35 + 0.65 * roar(f), root)
    # How far the wings are shut: 1 is folded over the bowl.
    shut = keyed((0, 0), (10, -0.12), (44, 1), (out - 6, 1.05, "out"), (out + 7, -0.16), (out + 20, 0.34), (out + 34, -0.02), (out + 50, 0), (END, 0))

    def wings(g, front):
        for side in (-1, 1):
            hinge = (CX + 122 * side, 215)
            for i in range(3):
                fan = g.group(pivot=hinge, r=B(lambda f, s=side, i=i: -s * (74 - 13 * i) * shut(max(0.0, f - 1.5 * i)), 3),
                              s=B(lambda f: (100 - 16 * clamp(shut(f)), 100 - 12 * clamp(shut(f))), 3),
                              o=B(lambda f: 100 if (shut(f) > 0.5) == front else 0, 1))
                p = spline((377, 228), (391, 142 + i * 27), (494 - i * 16, 5 + i * 66, 0),
                           (464 - i * 11, 100 + i * 57), (398, 169 + i * 33))
                p = p if side > 0 else p.mirror()
                body(fan, p, GOLD, w=8, ang=75)
                edge = spline((382, 215), (427, 150 + 28*i), (481 - i*16, 38 + i*66), closed=False)
                fan.stroke(edge if side > 0 else edge.mirror(), "#fffaca", 5, o=86)

    def dress(g, sh):
        flutes(g, [(54, 306), (94, 270), (116, 236)], 18, yaw, PLAT.dark, 58, 4.5)
        # A belt of gold with rubies, and gold at the foot of the bowl.
        for yy, r, w in ((118, 133, 17), (278, 84, 13)):
            b = arc(CX, yy, r, r * 0.2, 2, 178, 8)
            g.stroke(b, GOLD.dark, w + 9)
            g.stroke(b, lin((CX - r, 0), (CX + r, 0), *round_bands(GOLD)), w)
        for i in range(12):
            a = 30 * i
            j = on_front(g, CX, 118, 132, yaw, a0=a).group(d=B(lambda f, a=a: (0, 26 * math.cos(math.radians(a + yaw(f)))), 4))
            col = ("#ff3550", "#34c77b")[i % 2]
            j.fill(ell(CX, 118, 11.5), GOLD.dark)
            j.fill(ell(CX, 118, 8), rad((CX - 3, 115), 12, (0, "#ffffff"), (0.35, tone(col, 0.1)), (1, tone(col, -0.2))))

    whirl = keyed((0, 0), (out - 6, 24, "out"), (out + 70, 24 + 136), (END, 160))
    reach = keyed((0, 1), (12, 1), (46, 0.5), (out - 4, 0.42, "out"), (out + 10, 1.13), (out + 30, 0.97), (out + 46, 1), (END, 1))

    def ring_of_stars(name, front, parent):
        """A ring of stars round the cup: one half passes behind it."""
        for i in range(9):
            def ang(f, i=i):
                return math.radians((40 * i + whirl(f)) % 360)
            l = t.layer(name, parent, pivot=(0, 0), d=B(lambda f, ang=ang: (CX + 226 * reach(f) * math.cos(ang(f)), 262 + 48 * reach(f) * math.sin(ang(f))), 5),
                        s=B(lambda f, ang=ang: ((78 + 26 * math.sin(ang(f))) * (0.5 + 0.5 * reach(f)),) * 2, 6), o=B(lambda f, ang=ang: 100 if (math.sin(ang(f)) > 0) == front else 0, 1),
                        r=K((0, 0), (END, 72)))
            p = star(0, 0, 25, 11, 5, round_out=3, round_in=1)
            l.stroke(p, GOLD.dark, 12)
            l.fill(p, lin((-20, -20), (20, 20), *GOLD.fill[1:6]))
    burst(t, root, (CX, 200), 14, out - 1, lambda g, i: (stars(14) if i % 2 else drops(9, "#8be4ff", "#2f56d8"))(g, i), power=250, up=0.75, spread_=350, dur=46, seed=8, stagger=0.3, fall=0.2)
    ring_of_stars("star back", False, root)
    r = cup(t, PLAT, "X100", 56, [(136, 92, 0), (130, 188), (102, 264), (24, 314, 0)], [(20, 302, 0), (34, 324), (19, 346), (70, 388, 0)],
            None, yaw, 204, 116, "#141d66", w=17, base="#3a0f4a", extra=dress, parent=root, sides=lambda g: wings(g, False), light=((0, 26), (100, 146)))
    fire = t.layer("fire", r, pivot=(CX, 104), s=B(lambda f: (100 * (0.55 + 0.45 * roar(f)), 100 * roar(f)), 2))
    flame(fire, CX - 48, 92, 64, 82, BLUE_FIRE, seed=0.5, lean=-10, cycles=4, halo=False)
    flame(fire, CX + 48, 92, 64, 86, BLUE_FIRE, seed=0.8, lean=10, cycles=4, halo=False)
    flame(fire, CX, 100, 104, 134, BLUE_FIRE, seed=0.15, cycles=3, halo=False)
    lip(t, r, PLAT, 92, 136)
    wings(t.layer("wings shut", r), True)
    ring_of_stars("star front", True, root)
    for i in range(4):
        t0 = 92 + (i * 16)
        x = CX - 60 + (i * 41) % 120
        mote(t, [(x, 40), (x + 10 * math.sin(i), 10), (x - 8, -20)], t0, min(t0 + 40, END), 5 + i % 3, ("#8be4ff", "#ffffff", "#4fa8ff")[i % 3], parent=r)
    spark(t, 142, 116, 0, 40, parent=r, dur=26)
    spark(t, 366, 92, out + 14, 46, parent=r)
    spark(t, 318, 280, 132, 42, parent=r)
