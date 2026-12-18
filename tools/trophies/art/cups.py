"""Cups for the five ratio tiers. The handles, crest and lettering turn with the bowl."""
from art import trophy
from parts import *  # noqa: F403

CX = 256


def sway(amp=24):
    """Turns left, right and home."""
    return keyed((0, 0), (14, amp * 0.23), (49, -amp), (106, amp * 0.9), (148, -4), (172, 0), (END, 0))


def handle(g, pts, mat, yaw, w=17, step=4):
    """Two tubes mirrored about the axis; they come and go with the turn."""
    for side in (1, -1):
        k = spline(*[(CX + side * p[0], *p[1:]) for p in pts], closed=False)
        h = g.group(pivot=(CX, 256), s=B(lambda t: (100 * math.cos(math.radians(yaw(t))), 100), step))
        b = k.bbox()
        h.stroke(k, mat.dark, w + 15)
        h.stroke(k, lin((b[0], b[1]), (b[2], b[3]), *mat.fill[:6]), w)
        h.stroke(k.move(-w * 0.2, -w * 0.2), lin((b[0], b[1]), (b[0], b[3]), (0, mat.hi, 1), (0.75, mat.hi, 0.1)), w * 0.24)
        h.stroke(k.move(w * 0.26, w * 0.26), lin((b[0], b[1]), (b[0], b[3]), (0, mat.lo, 0.3), (1, mat.lo, 0.7)), w * 0.2)


def foot(g, y, mat, w, base, h=44):
    plinth(g, CX, y + 22, w + 34, h, base, r=8)
    body(g, rrect(CX - 38, y + 42, 76, 21, 6), mat, w=5, edge=2.5)
    plinth(g, CX, y, w, 14, mat, r=6)


def cup(t, mat, label, size, prof, stem, handles, yaw, label_y, label_r, inside, w=17, base="#3a2c4a", extra=None):
    d, s = hop(20, 12, 30, 5)
    ground(t, y=484, r=132)
    root = t.layer("cup", pivot=(CX, 476), d=d, s=s)
    foot(root, stem[-1][1], mat, stem[-1][0] * 2 + 16, enamel(base))
    st = turnedsolid(root, stem, mat, up=0, down=0.1)
    b = st.bbox()
    root.fill(st, lin((0, b[1]), (0, b[3]), (0, mat.lo, 0.8), (0.4, mat.lo, 0), (1, mat.lo, 0.1)))
    accent = {"X2": "#17bdc3", "X5": "#3553ed", "X10": "#f82450", "X50": "#7245fa", "X100": "#0f99ff"}[label]
    # The two collars sit over the stem. The stone mounts on the front, below the bowl.
    for y, rad_ in ((325, 29), (353, 26)):
        plinth(root, CX, y, rad_ * 2, 8, mat, k=0.16, r=2)
    jewel(root, CX, 339, 13, accent, mat, 1.13)
    if handles:
        handle(root, handles, mat, yaw, w)
    else:
        # Fold out from behind the fire. The two sides recoil as the trophy lands.
        for side in (-1, 1):
            feathers = root.group(pivot=(CX + 122 * side, 215),
                                  r=K((0, 0), (14, -side * 9), (34, 13 * side), (54, -7 * side), (84, 0), (180, 0)))
            for i in range(3):
                p = spline((377, 228), (391, 142 + i * 27), (494 - i * 16, 5 + i * 66, 0),
                           (464 - i * 11, 100 + i * 57), (398, 169 + i * 33))
                if side < 0:
                    p = p.mirror()
                body(feathers, p, GOLD, w=8, ang=75)
    sh = turnedsolid(root, prof, mat)
    if extra:
        extra(root, sh)
    # Enamel escutcheons carry the multiplier. Vary their cut with the rank.
    y = label_y
    a, b = {"X2": (74, 51), "X5": (79, 51), "X10": (92, 48), "X50": (94, 47), "X100": (103, 45)}[label]
    # Use the distance to the chord, not the radius of the bowl. A wide plaque would
    # otherwise float off the rim on the outside of a turn.
    reach = math.sqrt(label_r**2 - a**2)
    face = on_front(root, CX, label_y, reach, yaw)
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
    for a, c in ((24, 62), (118, 158)):
        shine(root, sh, sh.bbox(), a, c, 0.75)
    mouth(root, prof[0][1], prof[0][0], mat, inside=inside)
    return root


@trophy("ratio_2")
def ratio_2(t):
    r = cup(t, BRONZE, "X2", 78,
            [(112, 112, 0), (110, 190), (82, 268), (26, 312, 0)],
            [(22, 300, 0), (17, 330), (24, 356), (58, 388, 0)],
            [(104, 138), (160, 132), (170, 190), (120, 248), (78, 262)], sway(26), 200, 96, "#5a240a", w=18)
    spark(t, 168, 128, 6, 38, parent=r)
    spark(t, 340, 250, 122, 34, parent=r)


@trophy("ratio_5")
def ratio_5(t):
    yaw = sway(30)

    def ribs(g, sh):
        flutes(g, [(60, 300), (94, 264), (111, 226)], 14, yaw, SILVER.dark, 60, 4)
        g.stroke(arc(CX, 128, 119, 24, 4, 176, 6), SILVER.dark, 4, o=60)
        g.stroke(arc(CX, 133, 119, 24, 4, 176, 6), SILVER.hi, 3, o=80)
    r = cup(t, SILVER, "X5", 78,
            [(120, 92, 0), (116, 178), (96, 252), (24, 308, 0)],
            [(20, 296, 0), (30, 318), (17, 340), (60, 388, 0)],
            [(112, 118), (150, 78), (186, 112), (160, 178), (150, 222), (104, 238)], yaw, 196, 104, "#4b5a78", w=15,
            base="#20407c", extra=ribs)
    spark(t, 150, 104, 4, 40, parent=r)
    spark(t, 352, 96, 60, 32, parent=r)
    spark(t, 330, 264, 126, 42, parent=r)


@trophy("ratio_10", fit=(0.92, (256, 500)))
def ratio_10(t):
    yaw = sway(30)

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
    light = t.layer("light", pivot=(CX, 100), s=B(lambda f: (wave(8, 2, 0, 100)(f),) * 2, 6))
    glow(light, (CX, 110), 126, "#ffc93a", 0.6)
    r = cup(t, GOLD, "X10", 66,
            [(130, 98, 0), (124, 190), (98, 262), (24, 312, 0)],
            [(20, 300, 0), (33, 322), (18, 344), (64, 388, 0)],
            [(122, 128), (158, 74), (200, 100), (184, 160), (150, 190), (162, 226), (112, 246)], yaw, 210, 112, "#8a4606", w=16,
            base="#7a1230", extra=jewels)
    # What the cup gives away: coins thrown up out of it.
    for i, (x, h, t0, dur) in enumerate(((212, 92, 40, 54), (262, 112, 52, 58), (306, 88, 46, 52), (238, 78, 78, 50), (288, 98, 88, 54))):
        side = (x - CX) * 0.9
        pts = [(x - side * 0.4 + side * k * 1.5, 112 - h * 4 * k * (1 - k)) for k in [j / 8 for j in range(9)]]
        l = t.layer("coin", r, pivot=(0, 0), ip=t0, op=t0 + dur,
                    d=K(*[(round(t0 + dur * j / 8), p, "lin") for j, p in enumerate(pts)]),
                    s=B(lambda f, i=i: (100 * max(abs(math.cos(f * 0.16 + i)), 0.14), 100), 3, t0, t0 + dur))
        c = ell(0, 0, 17)
        l.stroke(c, GOLD.dark, 8)
        l.fill(c, lin((-14, -14), (14, 14), *GOLD.fill))
        l.stroke(ell(0, 0, 10.5), GOLD.line[1], 3)
    # The near lip again, over the coins.
    front = t.layer("lip", r, pivot=(CX, 476))
    front.clip(join(arc(CX, 99, 117, 20, 180, 0, 6), Path([(390, 99) * 3, (390, 240) * 3, (122, 240) * 3, (122, 99) * 3], False)))
    front.stroke(arc(CX, 98, 124, 23.5, 0, 180, 6), lin((126, 0), (386, 0), *GOLD.fill[::-1]), 13)
    front.stroke(arc(CX, 98, 124, 23.5, 25, 165, 4), GOLD.hi, 3.6, o=95)
    front.stroke(arc(CX, 98, 133.5, 29, 0, 180, 6), GOLD.dark, 7.5)
    spark(t, 146, 120, 4, 44, parent=r)
    spark(t, 372, 88, 64, 36, parent=r)
    spark(t, 322, 270, 128, 46, parent=r)
    spark(t, 196, 300, 96, 30, parent=r)
