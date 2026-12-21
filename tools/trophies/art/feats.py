"""Feats for the secret awards: a winged shoe, a cuckoo clock, three sevens, a pair of scales, a cake.

Each of them plays the thing it is given for, once a loop: the shoe runs, the clock strikes, the reels stop.
"""
from acting import *  # noqa: F403
from art import trophy
from art.beasts import blinks, eye, part
from art.intake import cube


@trophy("sprint", fit=(0.88, (356, 440)))
def winged_shoe(t):
    """Here and gone within a minute: it stamps, runs three strides on the spot, heel to toe, and skids to a stop."""
    floor, hinge = 462, (345, 440)
    # One stride of twenty frames, from the flat foot on: (frame, forward, up, turn, how far the toes are bent).
    stride = ((0, 24, 0, 0, 0), (4, -10, 0, 17, 19), (7, -44, 4, 46, 38), (10, -62, 34, 64, 6), (13, -34, 60, 38, -10), (16, 34, 52, -12, -8), (18, 54, 20, -28, 5))
    run = 28
    path_, high_, turn_, bend_ = [(0, 0), (6, 0), (14, 13), (20, 4), (26, 6)], [(0, 0), (8, 0), (13, 40, "out"), (15, 42, "in"), (19, 0), (26, 0)], [(0, 0), (7, 0), (14, -19), (19, 0), (26, 0)], [(0, 0), (8, 0), (14, 9), (19, 0), (26, 0)]
    for n in range(3):
        for f, x, up, r, b_ in stride if n else stride[1:]:
            T = run + 20 * n + f
            back = -50 * smooth((T - 28) / 24)
            for keys, v in ((path_, x + back), (high_, up), (turn_, r), (bend_, b_)):
                keys.append((T, v))
    stop = run + 60
    path_ += [(stop, 4, "out"), (stop + 24, 52), (stop + 38, 8), (stop + 52, 0), (END, 0)]
    high_ += [(stop, 0), (END, 0)]
    turn_ += [(stop, -24), (stop + 7, -34), (stop + 15, -22), (stop + 22, -26, "in"), (stop + 29, 0), (stop + 34, -5), (stop + 40, 0), (END, 0)]
    bend_ += [(stop, 0), (stop + 10, 7), (stop + 24, 4), (stop + 29, -4), (stop + 36, 3), (stop + 42, 0), (END, 0)]
    way, high, toe_up = keyed(*path_), keyed(*high_), keyed(*bend_)
    turn_at = keyed(*turn_)
    shiver = (lambda f: 2.2 * math.sin(f * 0.72) * during(f, stop + 2, stop + 24, 6))
    turn = (lambda f: turn_at(f) + shiver(f))
    small = (lambda f: 1 - 0.19 * during(f, 20, stop + 46, 20))
    press = (lambda f: 0.10 * settle(f, 20, 1, 15, 0.13) * (f > 19) * (1 - smooth((f - 40) / 6)) + sum(0.07 * during(f, T - 2, T + 7, 4) for T in (run + 20, run + 40))
             + 0.09 * settle(f, stop + 29, 1, 15, 0.12) * (f > stop + 28) * calm(f, 12))

    def bent(x, y, f):
        """The toes give at the hinge, softly."""
        a = math.radians(toe_up(f)) * smooth((x - 292) / 118)
        dx, dy = x - hinge[0], y - hinge[1]
        return hinge[0] + dx * math.cos(a) + dy * math.sin(a), hinge[1] - dx * math.sin(a) + dy * math.cos(a)

    def soft(path):
        return Morph(lambda f: path.map(lambda x, y: bent(x, y, f)), 2)
    pivot = (270, 440)
    treads = ((98, 428), (116, 448), (200, 451), (300, 452), (380, 450), (430, 449), (462, 446), (484, 420))

    def deep(f):
        """How far the lowest point of the sole lies under the pivot: the foot always stands on the floor."""
        r, k, q = math.radians(turn(f)), small(f), press(f)
        return max((x - pivot[0]) * k * (1 + q) * math.sin(r) + (y - pivot[1]) * k * (1 - q) * math.cos(r) for x, y in (bent(*p, f) for p in treads))

    def size(f):
        return 100 * small(f) * (1 + press(f)), 100 * small(f) * (1 - press(f))

    def place(f):
        return way(f) + (1 - small(f)) * 70, floor - deep(f) - high(f) - pivot[1]
    g = ground(t, 280, floor + 4, 190, o=40)
    g.tr["d"] = B(lambda f: (way(f) * 0.9 + (1 - small(f)) * 40, 0), 3)
    g.tr["s"] = B(lambda f: (100 * small(f) * (1 - high(f) / 260), 14 * (1 - high(f) / 260)), 3)
    dust(t, None, 412, floor, 19, 1.0, side=1, dur=28)
    dust(t, None, 126, floor, 19, 1.2, side=-1, dur=28)
    for n in range(3):
        dust(t, None, 372 - 26 * n, floor, run + 5 + 20 * n, 1.7, side=-1, dur=32)
    for i, (f, x) in enumerate(((stop + 1, 176), (stop + 7, 206), (stop + 13, 222), (stop + 19, 226))):
        dust(t, None, x, floor, f, 1.7 - 0.2 * i, side=-1, dur=32)
    dust(t, None, 418, floor, stop + 28, 0.95, side=1, dur=28)
    root = t.null("shoe", pivot=pivot, d=B(place, 1), r=B(turn, 1), s=B(size, 2))

    # The wing beats with every stride and always streams back, however the heel is turned.
    def beats(f):
        return 24 * math.sin(TAU * (f - run - 3) / 20) * during(f, 18, stop + 18, 14) \
            + 40 * smooth((f - stop) / 7) * (1 - smooth((f - stop - 24) / 26)) + 13 * math.sin((f - stop - 24) * 0.21) * during(f, stop + 24, 176, 22)

    def wing(name, shade, dx, late, rows):
        flap = (lambda f: beats(max(f - late, 0)) + 5 * math.sin(TAU * 2 * f / END) * (1 - during(f, 6, 160, 20)) - 0.55 * turn(f) - 4)
        w = t.null(name, root, pivot=(176 + dx, 282), r=B(flap, 2))
        for r, (n, l_, wd, a0, a1) in enumerate(rows):
            for j in range(n):
                k = j / (n - 1)
                a = lerp(a0, a1, k)
                ln = l_ * (0.5 + 0.5 * k ** 0.8)      # the upper ones are the long ones

                def trail(f, k=k, r=r):
                    g_ = max(f - 2 - 2 * r, 0)
                    return clamp(-1.1 * (flap(f) - flap(max(g_ - 2, 0))) * (0.35 + 0.55 * (1 - k)), -30, 30) * calm(f, 16) + (1 - k) * 0.14 * flap(f)
                fe = t.layer("feather", w, pivot=(176 + dx, 282), r=B(trail, 3))
                p = Path([(0, 0, -wd * 0.2, -ln * 0.1, wd * 0.2, -ln * 0.1), (wd * 0.48, -ln * 0.6, wd * 0.5, -ln * 0.3, wd * 0.48, -ln * 0.84), (0, -ln, wd * 0.24, -ln, -wd * 0.24, -ln),
                          (-wd * 0.46, -ln * 0.56, -wd * 0.46, -ln * 0.8, -wd * 0.46, -ln * 0.3)]).rot(a, (0, 0)).move(176 + dx, 282)
                e = p.pts[2][:2]
                cols = [mix(c, GOLD.dark, shade) for c in (("#e8a22e", "#ffd45e", "#fff3a8"), ("#f3b63c", "#ffe68c", "#fffbd0"), ("#ffd45e", "#fff3b0", "#ffffff"))[r]]
                fe.stroke(p, GOLD.dark, 12)
                fe.fill(p, lin((176 + dx, 282), e, *cols))
                fe.stroke(poly((lerp(176 + dx, e[0], 0.4), lerp(282, e[1], 0.4)), (lerp(176 + dx, e[0], 0.88), lerp(282, e[1], 0.88)), closed=False), "#ffffff", 3, o=60 * (1 - shade))
    long_, middle, short = (7, 226, 44, -106, -18), (5, 156, 40, -98, -14), (4, 98, 36, -90, -8)
    wing("far wing", 0.35, 24, 1, (long_,))

    red = enamel("#ea3440")
    sole = Mat(["#39445c", "#66748f", "#39445c"], ["#ffffff", "#eef3f9", "#c3cedd"], "#ffffff", "#7a88a3")
    l = t.layer("shoe", root)
    up = spline((122, 268, 0), (150, 252), (196, 250), (236, 244), (262, 232, 0), (290, 258), (332, 296), (392, 318), (446, 340), (470, 380), (466, 412, 0), (120, 412, 0), (108, 340), k=0.5)
    part(l, soft(up), red, w=7, edge=8)
    toe = t.layer("toe", root)
    toe.clip(soft(up))
    cap = spline((400, 430, 0), (386, 372), (412, 330), (480, 330, 0), (490, 430, 0))
    toe.fill(soft(cap), lin((390, 330), (470, 420), *sole.fill))
    toe.stroke(soft(cap), red.dark, 6)
    heel = spline((90, 250, 0), (150, 250, 0), (164, 330), (150, 420, 0), (90, 420, 0))
    toe.fill(heel, lin((100, 260), (164, 410), "#ff8a86", "#c4142a", "#8d0718"))
    toe.stroke(spline((150, 250), (164, 330), (150, 420), closed=False), red.dark, 6)
    # Where it bends the leather folds.
    fold = B(lambda f: 90 * clamp((toe_up(f) - 6) / 20), 3)
    for x, y0, y1 in ((352, 312, 356), (374, 322, 372)):
        toe.stroke(soft(spline((x - 6, y0), (x + 5, (y0 + y1) / 2), (x, y1), closed=False)), red.dark, 7, o=fold)
    l2 = t.layer("laces", root)
    tongue = l2.group(pivot=(262, 262), r=B(lambda f: clamp(-0.45 * (turn(f) - turn(max(f - 5, 0))), -20, 20) * calm(f), 3))
    part(tongue, spline((224, 250, 0), (246, 206), (282, 200), (292, 240), (286, 262, 0)), red, w=6, edge=5)
    collar_ = ell(194, 254, 62, 15, -4)
    l2.stroke(collar_, red.dark, 13)
    l2.fill(collar_, lin((136, 244), (254, 262), "#5a0812", "#8d0718", "#b81526"))
    for i in range(4):
        x, y = 270 + i * 30, 262 + i * 19
        p = poly((x - 20, y + 26), (x + 24, y - 8), closed=False)
        p = soft(p) if i > 1 else p
        l2.stroke(p, sole.dark, 18)
        l2.stroke(p, lin((x - 20, y), (x + 20, y), "#ffffff", "#dfe7f1"), 9)
    for i in range(2):
        stripe = soft(spline((260 + i * 39, 397), (304 + i * 34, 385), (349 + i * 30, 353), closed=False))
        l2.stroke(stripe, "#a52049", 15)
        l2.stroke(stripe, "#ffd4a1" if i else "#fff4db", 8)
    bolt = poly((250, 312), (206, 366), (240, 366), (222, 404), (292, 344), (254, 344), (274, 312), r=3)
    l2.stroke(bolt, GOLD.dark, 13)
    l2.fill(bolt, lin((210, 312), (290, 404), *GOLD.fill[1:6]))

    # The bow: two loops and two ends that are always a little late.
    def drag(f, late):
        a, b_ = max(f - late, 0), max(f - late - 5, 0)
        return clamp(-1.5 * (turn(a) - turn(b_)) - 0.55 * (place(a)[0] - place(b_)[0]) - 0.30 * (place(a)[1] - place(b_)[1]), -62, 62) * calm(f, 16) + 3 * math.sin(TAU * 2 * f / END + late)
    knot = (258, 262)
    bow = t.layer("bow", root)
    for i, (a, ln) in enumerate(((-128, 56), (118, 52))):
        end_ = bow.group(pivot=knot, r=B(lambda f, i=i: drag(f, 3 + 2 * i), 3))
        q = spline(knot, (knot[0] + ln * 0.5 * math.sin(math.radians(a)) + 5, knot[1] - ln * 0.5 * math.cos(math.radians(a)) - 6), (knot[0] + ln * math.sin(math.radians(a)), knot[1] - ln * math.cos(math.radians(a))), closed=False)
        end_.stroke(q, sole.dark, 17)
        end_.stroke(q, "#ffffff", 8)
    for i, a in enumerate((-64, 58)):
        loop = bow.group(pivot=knot, r=B(lambda f, i=i: 0.7 * drag(f, 1 + 2 * i), 3))
        q = leaf(knot[0], knot[1], a, 54, 30)
        loop.stroke(q, sole.dark, 19)
        loop.stroke(q, lin((knot[0] - 40, knot[1] - 30), (knot[0] + 40, knot[1]), "#ffffff", "#dfe7f1"), 9.5)
    bow.fill(ell(*knot, 13, 12), sole.dark)
    bow.fill(ell(*knot, 8.5, 7.5), "#ffffff")

    s_ = t.layer("sole", root)
    base = spline((106, 404, 0), (200, 408), (300, 409), (390, 406), (476, 396, 0), (484, 420), (462, 446, 0), (380, 451), (300, 452), (200, 451), (116, 448, 0), (98, 428), k=0.4)
    part(s_, soft(base), sole, w=6, edge=5, ang=86)
    s_.stroke(soft(spline((114, 434), (200, 438), (290, 440), (380, 437), (468, 430), closed=False)), red.fill[1], 8)
    for a, b_ in ((2, 26), (134, 170)):
        shine(l2, up, up.bbox(), a, b_, 0.55)
    wing("near wing", 0.0, 0, 0, (long_, middle, short))
    spark(t, 424, 352, 128, 42, parent=root, dur=34)
    spark(t, 110, 168, 142, 34, parent=root, dur=34)


@trophy("midnight", fit=(1.06, (256, 256)))
def cuckoo(t):
    """Three minutes to twelve: the cuckoo ducks in, the hand ticks up to the hour, and out it comes at you on its
    spring, twice; the doors slam, the hand is knocked right round and is where it was."""
    wood, roof, leafy, blue = enamel("#a8632e"), enamel("#7a3f1e"), enamel("#4cae44"), enamel("#3f8cf0")
    one, two, slam = 36, 73, 109
    out1 = keyed((0, 0), (one, 0, "out"), (one + 8, 1.13), (one + 14, 0.94), (one + 19, 1.03), (one + 23, 1, "in"), (one + 29, 0), (END, 0))
    out2 = keyed((0, 0), (two, 0, "out"), (two + 8, 1.12), (two + 14, 0.94), (two + 20, 1.03), (two + 25, 0.99), (two + 28, 1.02, "in"), (slam - 1, 0), (END, 0))
    far = (lambda f: max(out1(f) + out2(f), 0))
    peep = keyed((0, 1), (7, 1), (10, 1.10, "in"), (16, 0), (136, 0, "out"), (147, 1.09), (154, 0.97), (161, 1), (END, 1))     # how far it looks out at rest
    doors = keyed((0, 1), (11, 1, "in"), (18, 0), (21, 0.10), (24, 0), (one, 0, "out"), (one + 5, 1.16), (one + 11, 0.94), (one + 17, 1), (slam - 5, 1, "in"),
                  (slam, 0), (slam + 4, 0.16), (slam + 8, 0), (slam + 11, 0.05), (slam + 14, 0), (127, 0), (138, 1.08), (145, 1), (END, 1))
    minute = keyed((0, -18), (19, -18, "out"), (22, -10.5), (25, -12, "out"), (28, -4.5), (31, -6, "out"), (34, 1.5), (37, 0), (slam, 0, "out"), (140, 351), (149, 339.5), (157, 342), (END, 342))

    def kick(f, amps, period, decay):
        return sum(ring(f, a, v, period, decay) for a, v in zip((18, one, two, slam), amps)) * calm(f, 16)
    rock = (lambda f: kick(f, (0.8, 6.5, -7.5, 5), 34, 0.052) + 0.9 * math.sin(TAU * 3 * f / END + 2.6))
    root = pose(t, "house", pivot=(256, 14), d=lambda f: (0, 28 + kick(f, (3, -9, -10, 6), 17, 0.10) - 5 * during(f, 26, one + 2, 8)), r=rock,
                squash=lambda f: kick(f, (0.02, -0.05, -0.05, 0.07), 17, 0.09) + (0.045 * during(f, 26, one, 8) + 0.006 * math.sin(f * 0.72) * during(f, 24, one, 6)),
                k=lambda f: 1 - 0.10 * smooth(far(f)), step=1)
    late = (lambda f, n: rock(max(f - n, 0)) if f > 14 else rock(f))

    # What hangs below: the pendulum and two cones on their chains.
    for s, ph in ((-1, 0.0), (1, 0.5)):
        x = 256 + s * 90
        g = t.layer("weight", root, pivot=(x, 322), d=B(lambda f, ph=ph, s=s: (0, 6 * math.sin(TAU * (f / END + ph)) + kick(f - 2 if s > 0 else f, (3, -16, 16, 2), 21, 0.075)), 2),
                    r=B(lambda f, s=s: -2.1 * (late(f, 4 + s) - 0.9 * math.sin(TAU * 3 * f / END + 2.6)) * calm(f, 14), 2))
        for y in range(294, 372, 13):
            g.stroke(ell(x, y, 4, 7), GOLD.dark, 7)
            g.stroke(ell(x, y, 4, 7), GOLD.fill[1], 2.6)
        cone = spline((x, 366, 0), (x + 21, 380), (x + 19, 414), (x, 442, 0), (x - 19, 414), (x - 21, 380))
        part(g, cone, wood, w=5, edge=4)
        for r in range(3):
            g.stroke(Path([(x - 18 + r * 3, 384 + r * 16) * 3, (x, 398 + r * 16, x - 8, 398 + r * 16, x + 8, 398 + r * 16), (x + 18 - r * 3, 384 + r * 16) * 3], False), wood.dark, 5, o=80)
    p_ = t.layer("pendulum", root, pivot=(256, 290), r=B(lambda f: 17 * math.sin(TAU * 3 * f / END) + kick(f, (2, -16, 18, -14), 30, 0.05), 2))
    p_.stroke(poly((256, 290), (256, 400), closed=False), GOLD.dark, 18)
    p_.stroke(poly((256, 290), (256, 400), closed=False), lin((250, 0), (262, 0), *GOLD.fill[:6]), 7)
    part(p_, leaf(256, 440, 0, 62, 44), GOLD, w=6, edge=5)
    part(p_, ell(256, 412, 27), GOLD, w=6, edge=4)

    h = t.layer("walls", root)
    wall = poly((122, 154), (390, 154), (402, 322, 12), (110, 322, 12), r=6)
    part(h, wall, wood, w=7, edge=7)
    for x in (158, 194, 318, 354):
        h.stroke(poly((x, 166), (x + (x - 256) * 0.05, 312), closed=False), wood.dark, 4.5, o=55)
    gable = poly((256, 44), (404, 170), (108, 170), r=5)
    h.stroke(gable, wood.dark, 15)
    h.fill(gable, lin((130, 60), (380, 170), *wood.fill))
    hole = join(arc(256, 128, 37, 37, 180, 360, 5), poly((293, 166), (219, 166), closed=False))
    h.stroke(hole, roof.dark, 13)
    h.fill(hole, lin((220, 90), (290, 170), "#1c0c05", "#3a1c0c", "#6a3818"))
    for side in (-1, 1):
        x = 256 + side * 101
        h.stroke(spline((x, 284), (x - side * 9, 252), (x, 216), closed=False), "#65402a", 6)
        for j in range(3):
            h.fill(leaf(x - side * 4, 276 - 18 * j, 44 * (-1) ** j, 24, 12), "#a7c753")
        h.fill(star(x, 206, 21, 11, 6, round_out=4), "#fff4cd")
        h.fill(ell(x, 206, 9), "#ff493c")
    # The dial.
    face = t.layer("dial", root)
    c = (256, 246)
    part(face, ell(*c, 70), GOLD, w=6, edge=4)
    face.fill(ell(*c, 56), lin((210, 200), (300, 300), "#fffdf4", "#fbeccb", "#e6c893"))
    face.stroke(ell(*c, 56), GOLD.dark, 4)
    for i in range(12):
        a = TAU * i / 12
        big = i % 3 == 0
        face.stroke(poly((c[0] + (40 if big else 45) * math.sin(a), c[1] - (40 if big else 45) * math.cos(a)), (c[0] + 49 * math.sin(a), c[1] - 49 * math.cos(a)), closed=False), "#5a2c10", 7 if big else 4)
    for l_, w, at in ((27, 9, lambda f: -1.5 + (minute(f) + 18) / 12 * (1 - smooth((f - slam) / 40)) + kick(f, (0, 3, 3, 9), 16, 0.09)), (43, 6.5, lambda f: minute(f) + kick(f, (0, 4, 4, 0), 14, 0.1))):
        g = face.group(pivot=c, r=B(at, 2))
        g.stroke(poly(c, (c[0], c[1] - l_), closed=False), "#2a1208", w)
        g.fill(poly((c[0] - w, c[1] - l_ + 6), (c[0], c[1] - l_ - 10), (c[0] + w, c[1] - l_ + 6), r=1), "#2a1208")
    face.fill(ell(*c, 8), "#2a1208")
    face.fill(ell(c[0] - 2, c[1] - 2, 3), GOLD.hi)
    for s in (-1, 1):
        d_ = t.layer("door", root, pivot=(256 + s * 37, 128), s=B(lambda f: (100 * lerp(1, -0.72, clamp(doors(f), -0.1, 1.2)), 100), 1))
        half = join(arc(256, 128, 37, 37, 270, 360, 3), poly((293, 166), (256, 166), closed=False))
        half = half if s > 0 else half.mirror(256)
        part(d_, half, roof, w=5, edge=4, skirt=12)

    # The roof over all of it, with leaves.
    rf = t.layer("roof", root)
    ridge = poly((256, 22), (430, 166), (408, 193), (256, 68), (104, 193), (82, 166), r=7)
    part(rf, ridge, roof, w=7, edge=6)
    for s in (-1, 1):
        for k in (0.3, 0.55, 0.8):
            x, y = 256 + s * 160 * k, 48 + 132 * k
            rf.stroke(poly((x - s * 8, y - 16), (x - s * 18, y + 14), closed=False), roof.dark, 5, o=70)
        for j, (a, x, y) in enumerate(((s * 64, 256 + s * 24, 48), (s * 108, 256 + s * 22, 62))):
            lf = rf.group(pivot=(x, y), r=B(lambda f, j=j, s=s: kick(f - 1 - j, (3, 15 * s, -15 * s, 20), 19, 0.075) - 0.9 * (rock(f) - late(f, 5)) * calm(f, 14) + 2 * math.sin(TAU * 2 * f / END + j + s), 3))
            q = leaf(x, y, a, 60, 36)
            part(lf, q, leafy, w=5, edge=4, skirt=13)
            m0, m1 = q.pts[0][:2], q.pts[1][:2]
            lf.stroke(poly((lerp(m0[0], m1[0], 0.15), lerp(m0[1], m1[1], 0.15)), (lerp(m0[0], m1[0], 0.8), lerp(m0[1], m1[1], 0.8)), closed=False), leafy.dark, 4, o=70)
    part(rf, ell(256, 46, 17), enamel("#e8313d"), w=5, edge=4, skirt=13)
    sill = rrect(92, 312, 328, 28, 9)
    part(rf, sill, roof, w=6, edge=5, ang=80)

    # The bird: at home in its doorway, or at the end of its spring, right in front of you.
    door = (256, 142)

    def spot(f):
        """(x, y, size) of the bird."""
        a, b_, p = out1(f), out2(f), peep(f)
        far1, far2 = (196, 336), (302, 326)
        x = door[0] + (far1[0] - door[0]) * a + (far2[0] - door[0]) * b_
        y = door[1] + (far1[1] - door[1]) * a + (far2[1] - door[1]) * b_ - 46 * math.sin(math.pi * clamp(a + b_)) + 10 * (1 - p) * (1 - clamp(a + b_)) - 1
        return x, y, 0.34 + 0.56 * p + 1.30 * max(a, 0) ** 1.15 + 1.44 * max(b_, 0) ** 1.15
    # The spring winds out of the door and grows towards the eye.
    seen = B(lambda f: 100 if far(f) > 0.02 else 0, 1)
    coil = t.layer("spring", root, o=seen, ip=one - 1, op=slam + 1)

    def spiral(f):
        x1, y1, _ = spot(f)
        x0, y0 = door[0], door[1] + 6
        d_ = max(math.dist((x0, y0), (x1, y1)), 1)
        ux, uy, n = (x1 - x0) / d_, (y1 - y0) / d_, 15
        pts = []
        for i in range(n + 1):
            k = (i / n) ** 1.25
            w = (-1) ** i * lerp(9, 30, k) * (i not in (0, n)) * clamp(d_ / 60)
            bow = 16 * math.sin(math.pi * k) * math.sin(f * 0.5)
            pts.append((lerp(x0, x1, k) - uy * (w + bow), lerp(y0, y1, k) + ux * (w + bow)))
        return spline(*pts, closed=False)
    m = Morph(spiral, 2, one - 1, slam + 1)
    coil.stroke(m, SILVER.dark, 17)
    coil.stroke(m, lin((180, 140), (330, 330), *SILVER.fill), 8.5)
    def note(g):
        p = [ell(-7, 14, 11, 8, -20), poly((2, 13), (2, -19), (17, -14), (17, -6), (6, -10), (6, 13), r=1)]
        g.stroke(p, "#5a2c08", 12)
        g.fill(p, "#ffe08a")
    for pts, t0 in ((((118, 226), (74, 176), (82, 128), (52, 74)), one + 6), (((76, 262), (50, 208), (58, 160), (46, 118)), one + 15),
                    (((394, 222), (438, 172), (430, 124), (452, 74)), two + 6), (((436, 258), (462, 204), (452, 156), (464, 112)), two + 17)):
        mote(t, list(pts), t0, t0 + 44, parent=root, shape=note)
    gone = keyed((0, 1), (16, 1, "hold"), (17, 0, "hold"), (one, 1, "hold"), (slam - 2, 0, "hold"), (136, 1, "hold"), (END, 1))
    cry = (lambda f: max(during(f, a, b_, 4) for a, b_ in ((one + 4, one + 13), (one + 14, one + 24), (two + 4, two + 14), (two + 15, two + 28))))
    bird = t.null("cuckoo", root, pivot=(256, 142), d=B(lambda f: (spot(f)[0] - 256, spot(f)[1] - 142), 1),
                  s=B(lambda f: (100 * spot(f)[2] * (1 + 0.10 * cry(f) * (far(f) > 0.5)) * (gone(f) > 0.5), 100 * spot(f)[2] * (1 - 0.05 * cry(f) * (far(f) > 0.5)) * (gone(f) > 0.5)), 1),
                  r=B(lambda f: 11 * math.sin((f - one) * 0.42) * clamp(far(f)) + 4 * math.sin(TAU * 2 * f / END) * (1 - during(f, 8, 170, 10)) + 9 * math.sin((f - 140) * 0.2) * during(f, 140, 174, 12), 2))
    b = t.layer("bird", bird)
    wings = (lambda f: clamp(far(f)))
    tf = b.group(pivot=(256, 98), r=B(lambda f: 9 * math.sin(f * 0.6) * wings(f) + 3 * math.sin(TAU * 3 * f / END + 1), 3))
    for a in (-30, 30, 0):
        part(tf, leaf(256, 102, a, 27, 12), blue, w=3, edge=0.1, hi=0, lo=0, skirt=11)
    for s in (-1, 1):
        w_ = b.group(pivot=(256 + s * 36, 134), r=B(lambda f, s=s: s * ((-46 - 34 * math.sin(f * 0.7)) * wings(f) - 6 - 5 * math.sin(TAU * 3 * f / END)), 2))
        part(w_, spline((256 + s * 32, 122), (256 + s * 62, 136), (256 + s * 68, 162, 0), (256 + s * 40, 162)), blue, w=5, edge=4, skirt=12)
    bd = spline((256, 92), (292, 106), (300, 140), (284, 170), (256, 180), (228, 170), (212, 140), (220, 106))
    part(b, bd, blue, w=6, edge=6)
    b.fill(spline((256, 136), (280, 144), (275, 167), (256, 173), (237, 167), (232, 144)), "#fff3d6")
    for s in (-1, 1):
        eye(b, 256 + s * 18, 121, 9.5, blinks(160), look=B(lambda f: (2.6 * (during(f, 143, 150, 4) - during(f, 151, 157, 4)), 0), 2))
    amber = enamel("#ffa21f")
    jaw = b.group(pivot=(256, 136), d=B(lambda f: (0, 13 * cry(f)), 2), s=B(lambda f: (100, 100 + 20 * cry(f)), 2))
    part(jaw, poly((247, 138), (265, 138), (256, 150), r=2), amber, w=4, edge=0.1, hi=0, lo=0, skirt=10)
    throat = b.group(pivot=(256, 137), s=B(lambda f: (100 * min(1, 3 * cry(f)), 100 * cry(f)), 2))
    throat.stroke(ell(256, 145, 9, 11), "#7a1020", 7)
    throat.fill(ell(256, 145, 9, 11), "#ff5a6a")
    beak = b.group(pivot=(256, 130), d=B(lambda f: (0, -2.5 * cry(f)), 2))
    part(beak, poly((243, 131), (269, 131), (256, 149), r=2.5), amber, w=4, edge=0.1, hi=0, lo=0, skirt=11)

    spark(t, 202, 214, 4, 38, parent=root, dur=30)
    spark(t, 330, 118, 150, 34, parent=root, dur=28)


@trophy("jackpot", fit=(0.96, (256, 488)))
def slot_machine(t):
    """All in: the heap of coins goes in at the top, the lever comes down, the reels stop one by one on 7-7-7,
    and the machine leaps for joy and pays the whole heap back."""
    red = enamel("#d8263a")
    start, stops = 48, (76, 90, 112)
    pull = keyed((0, 0), (36, 0), (41, -0.08), (50, 1.05), (56, 1, "in"), (61, -0.12), (67, 0.06), (73, 0), (END, 0))
    rise, crouch = leap(56, t0=113, air=25, crouch=0.24, stretch=0.13, land=0.20, wind=10)
    down = 113 + 10 + 25
    fed = (lambda f: sum(ring(f, 22 + 3.2 * i, 1, 9, 0.2) for i in range(7)))                      # each coin it swallows is felt
    hit = (lambda f: sum(settle(f, s, a, 13, 0.16) * smooth((f - s) / 2) * (f >= s) for s, a in zip(stops, (0.05, 0.06, 0.04))))
    wait = (lambda f: during(f, 93, 112, 10))                                                        # the last reel: it holds its breath
    squash = (lambda f: 0.13 * during(f, 40, 57, 9) - 0.07 * during(f, 57, 67, 5) + 0.012 * fed(f) + hit(f) - 0.045 * wait(f) + crouch(f) * calm(f, 16))
    lean = (lambda f: 0.07 * during(f, 40, 58, 9) - 0.07 * during(f, 57, 70, 6) + 0.045 * hit(f) / 0.05 * (1 if f < 90 else -1)
            + 0.012 * math.sin(f * 0.72) * wait(f) + 0.14 * math.sin((f - 122) * TAU / 25) * during(f, 120, down + 2, 6))
    small = (lambda f: 1 - 0.13 * during(f, 106, 164, 16))
    win = (lambda f: during(f, 114, 176, 8))
    halo(t, (244, 270), 262, "#ffd23f", 0.55, lambda f: 0.02 + win(f) * (0.9 + 0.12 * math.sin(f * 0.5)))

    # Where the coins lie: three rows, the lowest first.
    rows = ([(112 + 42 * i, 479) for i in range(7)], [(150 + 43 * i, 465) for i in range(5)], [(196 + 44 * i, 451) for i in range(3)])
    lie = [(x + 5 * math.sin(3 * i + r), y + 1.5 * math.cos(5 * i + r)) for r, row in enumerate(rows) for i, (x, y) in enumerate(row)]
    n = len(lie)
    off = {i: 4 + 1.35 * j for j, i in enumerate(reversed(range(n)))}
    on = {i: 142 + 2.1 * i for i in range(n)}

    def coin_face(g, i):
        c = ell(0, 0, 20)
        g.stroke(c, GOLD.dark, 11)
        g.fill(c, lin((-16, -16), (16, 16), *GOLD.fill[:6]))
        g.stroke(ell(0, 0, 12), GOLD.line[1], 3)

    for i, (x, y) in enumerate(lie):
        s = -1 if x < 240 else 1
        t0, dur = off[i], 21
        p1, p2 = (x + s * (150 if s < 0 else 120), 330), (250 + s * 270, -92 + 10 * (i % 3))

        def go(f, x=x, y=y, t0=t0, p1=p1, p2=p2):
            k = clamp((f - t0) / dur)
            k = 0.35 * k + 0.65 * smooth(k)
            a, b_, c_, d_ = (1 - k) ** 3, 3 * k * (1 - k) ** 2, 3 * k * k * (1 - k), k ** 3
            return a * x + b_ * p1[0] + c_ * p2[0] + d_ * 238, a * y + b_ * p1[1] + c_ * p2[1] + d_ * 78
        l = t.layer("stake", pivot=(0, 0), ip=math.floor(t0), op=math.ceil(t0 + dur), d=B(go, 1, math.floor(t0), math.ceil(t0 + dur)), r=30 * i,
                    s=B(lambda f, i=i: (100 * max(abs(math.cos(f * 0.42 + i)), 0.22), 100), 1, math.floor(t0), math.ceil(t0 + dur)))
        coin_face(l, i)
    shadow_of(t, 484, 178, height=lambda f: 1.5 * rise(f), wide=squash)
    dust(t, None, 128, 480, down, 1.1, side=-1)
    dust(t, None, 358, 480, down, 1.1, side=1)
    root = pose(t, "machine", pivot=(238, 478), d=lambda f: (1.5 * math.sin(f * 0.72) * during(f, 50, 62, 5) + 10 * during(f, 108, 162, 14) - 26 * during(f, 37, 60, 9), rise(f)), squash=squash, lean=lean, k=small)

    arm = t.layer("handle", root)

    def knob(f):
        k = pull(f)
        return 442 + 4 * math.sin(math.pi * clamp(k)), lerp(150, 348, k)
    arm.stroke(poly((396, 268), (440, 268), closed=False), SILVER.dark, 47)
    arm.stroke(poly((396, 268), (440, 268), closed=False), lin((0, 250), (0, 286), *SILVER.fill), 31)
    rod = Morph(lambda f: poly((442, 268), knob(f), closed=False), 1)
    arm.stroke(rod, SILVER.dark, 27)
    arm.stroke(rod, lin((434, 0), (450, 0), *SILVER.fill[:6]), 13)
    kb = arm.group(d=B(knob, 1), s=B(lambda f: (100 * (1 + 0.08 * math.sin(math.pi * clamp(pull(f)))),) * 2, 2))
    part(kb, ell(0, 0, 30), red, w=6, edge=5)
    kb.fill(ell(-9, -11, 9, 6, -30), "#ffffff", o=90)
    b = t.layer("case", root)
    case = join(Path([(78, 470) * 3], False), spline((78, 200), (84, 130), (128, 84), (238, 70), (348, 84), (392, 130), (398, 200), closed=False), Path([(398, 470) * 3], False))
    part(b, case, red, w=8, edge=8)
    trim = join(Path([(98, 300) * 3], False), spline((98, 206), (104, 146), (140, 106), (238, 94), (336, 106), (372, 146), (378, 206), closed=False), Path([(378, 300) * 3], False), closed=False)
    b.stroke(trim, GOLD.dark, 23)
    b.stroke(trim, lin((98, 100), (378, 300), *GOLD.fill), 12)
    lamps = t.layer("lamps", root)
    pts = trim.flat(9)
    for i in range(13):
        x, y = pts[round((i + 0.5) * (len(pts) - 1) / 13)]

        def lit(f, i=i):
            # They blink by turns; while the reels run and when it wins the light chases round.
            run = 0.5 + 0.5 * math.cos(TAU * (i / 13 * 3 - f / 18))
            return clamp(lerp(0.5 + 0.5 * math.sin(TAU * (3 * f / END + 0.25 + i * 0.5)), run ** 2 * 1.3, during(f, start, 176, 10)))
        if not i:
            lamps.fill([ell(*pts[round((j + 0.5) * (len(pts) - 1) / 13)], 10) for j in range(13)], GOLD.dark)
        lamps.fill(ell(x, y, 7), B(lambda f, lit=lit: mix("#a8640a", "#fffde0", lit(f)), 3))
    for j in (-1, 0, 1):
        x = 238 + j * 58
        beat = (lambda f, j=j: settle(f, stops[j + 1], 0.6, 16, 0.12) * smooth((f - stops[j + 1]) / 2) * (f >= stops[j + 1]) + 0.16 * math.sin(f * 0.55 + j * 2) * win(f))
        gem = lamps.group(pivot=(x, 133), s=B(lambda f, beat=beat: (92 * (1 + beat(f)),) * 2, 2), r=B(lambda f, j=j: 360 * smooth((f - stops[j + 1]) / 34), 3))
        p = star(x, 133, 22, 12, round_out=3)
        gem.stroke(p, "#9e203e", 8)
        gem.fill(p, lin((x, 112), (x, 151), "#ffffd6", "#ffbf05", "#ff8728"))
    # The sign on top hops at every coin, and beats when it wins.
    sg = t.layer("sign", root, pivot=(238, 100), d=B(lambda f: (0, -5 * fed(f)), 2), r=B(lambda f: 5 * math.sin(f * 0.5) * win(f), 2),
                 s=B(lambda f: (100 * (1 + 0.10 * win(f) * (0.6 + 0.4 * math.sin(f * 0.5 + 1))),) * 2, 2))
    part(sg, rrect(142, 40, 192, 66, 25), GOLD, w=7, edge=6)
    sg.fill(text("JACKPOT", FONT, 33, 237, 73, -1, 0.92), "#7a1020")

    glass = rrect(108, 168, 260, 132, 18)
    b.stroke(glass, GOLD.dark, 27)
    b.stroke(glass, lin((108, 168), (368, 300), *GOLD.fill), 15)
    b.fill(glass, "#1d1426")
    STEP = 118.0

    def seven(g, x, y):
        p = text("7", FONT, 108, x + 38, y, 0)
        g.stroke([q.move(3, 4) for q in p], "#3a0610", 13, o=60)
        g.stroke(p, "#7a0f1c", 13)
        g.fill(p, lin((x, y - 40), (x + 70, y + 40), "#ff8a86", "#f0303c", "#b0142a"))

    def cherry(g, x, y):
        g.stroke(spline((x + 24, y + 14), (x + 34, y - 18), (x + 54, y - 34), closed=False), "#2f7d2a", 6)
        g.stroke(spline((x + 52, y + 18), (x + 54, y - 10), (x + 54, y - 34), closed=False), "#2f7d2a", 6)
        for a, b_ in ((24, 22), (53, 26)):
            part(g, ell(x + a, y + b_, 15), red, w=4, edge=0.1, hi=0, lo=0, skirt=10)
            g.fill(ell(x + a - 5, y + b_ - 6, 4), "#ffffff", o=85)

    def coin(g, x, y):
        part(g, ell(x + 39, y, 31), GOLD, w=5, edge=0.1, hi=0, lo=0, skirt=11)
        g.fill(star(x + 39, y, 18, 8, 5, round_out=2), GOLD.dark)

    def block(g, x, y):
        cube(g, x + 39, y + 3, 28, enamel("#2f8cff"), w=7)
    for i, stop in enumerate(stops):
        x = 116 + i * 83
        cell = rrect(x, 172, 78, 124, 8)
        b0 = start + 2 * i
        # The strip is seen as it starts and as it stops; in between there is only a blur, and there it moves on.
        go = keyed((0, 0), (b0, 0), (b0 + 3, -0.10, "in"), (b0 + 13, 1.0, "hold"), (stop - 13, 2.0, "out" if i < 2 else "lin"),
                   *(((stop, 4.10), (stop + 5, 3.96), (stop + 10, 4)) if i < 2 else ((stop - 7, 2.86, "out"), (stop - 2, 3.62, "in"), (stop + 1, 4.10), (stop + 6, 3.96), (stop + 11, 4))), (END, 4))
        r_ = t.layer("reel", root)
        r_.clip(cell)
        r_.fill(cell, lin((0, 172), (0, 296), "#9aa7bd", "#ffffff", "#ffffff", "#9aa7bd"))
        r_.fill(cell, "#ffdc4a", o=B(lambda f, stop=stop: 95 * clamp(settle(f, stop, 1, 60, 0.12)) * smooth((f - stop) / 2) * (f >= stop) + 40 * win(f) * (0.5 + 0.5 * math.sin(f * 0.5)), 2))
        strip = r_.group(d=B(lambda f, go=go: (0, go(f) * STEP), 1))
        for j, draw in enumerate((seven, cherry, (coin, block, coin)[i], (block, coin, cherry)[i], seven)):
            draw(strip, x, 234 - STEP * j)
        smear = r_.group(o=B(lambda f, b0=b0, stop=stop: 100 * smooth((f - b0 - 8) / 5) * (1 - smooth((f - stop + 13) / 6)), 1))
        smear.fill(cell, lin((x, 0), (x + 78, 0), "#f1f4fa", "#ffd9d4", "#f58a86", "#f0545c", "#ffb45e", "#ffe7b0", "#f1f4fa"))
        bands = smear.group(d=B(lambda f, b0=b0: (0, 17 * max(f - b0, 0)), 1))
        span = 17 * (stop - b0) + 124
        bands.fill([rrect(x + 4, 292 - 62 * q - 30, 70, 30, 12) for q in range(int(span / 62) + 1)], "#ffffff", o=34)
        bands.fill([rrect(x + 16, 262 - 124 * q - 30, 44, 26, 12) for q in range(int(span / 124) + 1)], "#d81f36", o=30)
        r_.fill(cell, lin((0, 172), (0, 296), (0, "#1d1426", 0.6), (0.24, "#1d1426", 0), (0.76, "#1d1426", 0), (1, "#1d1426", 0.6)))
        edge = t.layer("reel edge", root)
        edge.stroke(cell, "#1d1426", 7)
    over = t.layer("over", root)
    over.fill(poly((118, 172), (190, 172), (140, 296), (112, 296)), "#ffffff", o=16)
    tray = t.layer("tray", root)
    slot = rrect(128, 344, 220, 66, 18)
    part(tray, slot, GOLD, w=6, edge=5)
    tray.fill(rrect(144, 358, 188, 40, 12), lin((0, 358), (0, 398), "#1d0a0e", "#4a1420"))
    for xs, y in (((206, 270), 381), ((178, 238, 298), 390)):
        qs = [ell(x, y, 24, 9) for x in xs]
        tray.stroke(qs, GOLD.dark, 9)
        tray.fill(qs, lin((160, 376), (316, 396), *GOLD.fill))
    part(tray, rrect(152, 312, 72, 17, 8), SILVER, w=5, edge=3, ang=80)
    part(tray, ell(300, 320, 14, 10), enamel("#ffb52e"), w=5, edge=3)
    part(tray, rrect(62, 440, 352, 38, 12), GOLD, w=7, edge=6, ang=80)
    for a, e in ((8, 40), (148, 176)):
        shine(over, case, case.bbox(), a, e, 0.35)

    # The heap, coin by coin: each is gone when it is staked and there again when it has been paid.
    heap = t.layer("coins")
    for i, (x, y) in enumerate(lie):
        a, z = off[i], on[i]
        g = heap.group(pivot=(x, y), s=B(lambda f, a=a, z=z: (0, 0) if a <= f < z else (100 * (1 + 0.10 * settle(f, z, 1, 10, 0.25) * (f >= z) * calm(f, 6)), 100 * (1 - 0.3 * settle(f, z, 1, 10, 0.25) * (f >= z) * calm(f, 6))), 1),
                       d=B(lambda f, i=i: (0, -7 * abs(math.sin((f - down) * 0.36)) * math.exp(-0.13 * (f - down)) * (f > down) + 1.2 * fed(f) * (f < 40)), 2))
        q = ell(x, y, 25, 10)
        g.stroke([q, q.move(0, 6)], GOLD.dark, 9)
        g.fill([q.move(0, 6), q.move(0, 3)], lin((x - 25, 0), (x + 25, 0), *GOLD.side))
        g.fill(q, lin((x - 22, y - 8), (x + 22, y + 8), *GOLD.fill[:6]))
        g.stroke(ell(x, y, 15.5, 5.6), GOLD.line[1], 2.6)
    for i, (x, y) in enumerate(lie):
        z, dur = on[i], 22
        t0 = z - dur
        x0 = 238 + (x - 238) * 0.45

        def fall(f, x=x, y=y, t0=t0, x0=x0, i=i):
            k = clamp((f - t0) / dur)
            y0 = 378 + rise(t0) * small(t0)
            return lerp(x0, x, k ** 0.9), lerp(y0, y, k) - (58 + 16 * (i % 4)) * 4 * k * (1 - k)
        l = t.layer("pay", pivot=(0, 0), ip=math.floor(t0), op=math.ceil(z), d=B(fall, 1, math.floor(t0), math.ceil(z)), r=B(lambda f, i=i: 14 * math.sin(f * 0.3 + i), 3, math.floor(t0), math.ceil(z)),
                    s=B(lambda f, i=i, t0=t0: (lambda k: (100 * k, 100 * k * max(abs(math.cos((f - t0) * 0.40 + 0.5)), 0.24)))(lerp(0.55, 1.12, smooth((f - t0) / 12))), 1, math.floor(t0), math.ceil(z)))
        coin_face(l, i)
    spark(t, 148, 196, 0, 36, parent=root, dur=28)
    for x, y, t0 in ((156, 214, 114), (240, 206, 118), (322, 222, 122)):
        spark(t, x, y, t0, 48, 40, parent=root)
    spark(t, 330, 60, 146, 36, parent=root, dur=32)


@trophy("balance", fit=(0.87, (256, 490)))
def scales(t):
    """One pan dips, the other answers, and they meet."""
    ground(t, y=486, r=130)
    tip = (lambda f: 15 * math.exp(-0.022 * max(f - 22, 0)) * math.sin(TAU * max(f - 14, 0) / 44) * smooth((f - 12) / 10) * clamp((END - f) / 26))
    c, L = (256, 118), 158
    st = t.layer("stand")
    plinth(st, 256, 448, 190, 26, enamel("#3a2c4a"), r=8)
    plinth(st, 256, 432, 150, 18, GOLD, r=6)
    col = lathe(256, [(16, 128, 0), (13, 190), (19, 250), (13, 300), (17, 372), (34, 416), (46, 430, 0)], 0.16)
    st.stroke(col, GOLD.dark, 15)
    st.fill(col, lin((210, 0), (302, 0), *round_bands(GOLD)))
    st.fill(col, lin((256, 120), (256, 430), (0, GOLD.hi, 0.2), (0.4, GOLD.lo, 0), (1, GOLD.lo, 0.5)))
    for y, r in ((236, 24), (264, 24), (388, 30)):
        q = rrect(256 - r, y - 7, 2 * r, 14, 7)
        st.stroke(q, GOLD.dark, 11)
        st.fill(q, lin((256 - r, 0), (256 + r, 0), *round_bands(GOLD)))

    # Two tendrils grow from the stem and curl back towards the pan chains.
    for side in (-1, 1):
        curl = svg("M251 227 C200 205 171 239 186 267 C204 292 228 253 205 253")[0]
        if side > 0:
            curl = curl.mirror()
        st.stroke(curl, GOLD.dark, 21)
        st.stroke(curl, lin((0, 210), (0, 279), *GOLD.fill), 11)
    def end(s, f):
        a = math.radians(tip(f))
        return c[0] + s * L * math.cos(a) - 0 * s, c[1] + s * L * math.sin(a) + 14 * math.cos(a)
    green, blue = enamel("#34c77b"), enamel("#2f8cff")
    for s, m in ((-1, green), (1, blue)):
        pan = t.null("pan", pivot=(0, 0), d=B(lambda f, s=s: end(s, f), 2), r=B(lambda f, s=s: -0.35 * (tip(f) - tip(max(f - 5, 0))) * 3 + 1.2 * math.sin(TAU * f / END + s), 3))
        back = t.layer("chains back", pan)
        for x in (-74, 74, 0):
            p = poly((0, 4), (x, 196 if x else 206), closed=False)
            back.stroke(p, GOLD.dark, 11)
            back.stroke(p, lin((0, 0), (x or 10, 200), "#fff3a0", "#e3a03a", "#f9d672"), 4.5)
        back.stroke(ell(0, -2, 10), GOLD.dark, 13)
        back.stroke(ell(0, -2, 10), GOLD.fill[1], 6)
        load = t.layer("load", pan)
        dish = ell(0, 200, 86, 18)
        load.stroke(dish, GOLD.dark, 15)
        load.fill(dish, lin((-86, 190), (86, 212), "#8a4606", "#c27618", "#e3a03a"))
        for x, y, k in ((-30, 168, 30), (32, 168, 30), (0, 126, 30)):
            cube(load, x, y, k, m, w=7)
        # What is on it: given on one side, taken on the other.
        arrow_ = poly((-13, 17), (-13, -3), (-26, -3), (0, -30), (26, -3), (13, -3), (13, 17), r=3)
        arrow_ = arrow_ if s < 0 else arrow_.map(lambda x, y: (x, -y - 12)).reverse()
        tag = load.group(d=(0, 152))
        tag.stroke(arrow_, m.dark, 14)
        tag.fill(arrow_, "#ffffff")
        bowl = join(arc(0, 200, 86, 18, 0, 180, 6), spline((-86, 200, 0), (-58, 232), (0, 244), (58, 232), (86, 200, 0), closed=False))
        load.stroke(bowl, GOLD.dark, 15)
        load.fill(bowl, lin((-86, 200), (86, 214), *round_bands(GOLD)))
        load.stroke(arc(0, 200, 80, 15, 14, 166, 6), GOLD.hi, 4, o=95)
        spark(t, 46 * s, 214, 30 if s < 0 else 100, 34, parent=pan)
    beam = t.layer("beam", pivot=c, r=B(tip, 2))
    for s in (-1, 1):
        bm = spline((256, 98, 0), (256 + s * 70, 92), (256 + s * 126, 112), (256 + s * 158, 124, 0), (256 + s * 150, 138, 0), (256 + s * 112, 134), (256 + s * 66, 122), (256, 136, 0))
        part(beam, bm, GOLD, w=6, edge=5, ang=80)
        part(beam, ell(256 + s * 158, 128, 13), GOLD, w=5, edge=3)
    hub = t.layer("hub")
    part(hub, ell(256, 116, 33), GOLD, w=6, edge=5)
    part(hub, ell(256, 116, 17), enamel("#e0222f"), w=4, edge=3, skirt=10)
    hub.fill(ell(250, 109, 5), "#ffffff", o=95)
    crest = spline((256, 26, 0), (272, 52), (268, 80, 0), (244, 80, 0), (240, 52))
    part(hub, crest, GOLD, w=5, edge=4)
    ptr = t.layer("pointer", pivot=c, r=B(lambda f: -tip(f) * 1.0, 2))
    ptr.stroke(poly((256, 146), (256, 196), closed=False), "#7a0f1c", 14)
    ptr.stroke(poly((256, 146), (256, 196), closed=False), "#ff5a5f", 5)
    for a, e in ((24, 60), (118, 156)):
        shine(st, col, (200, 120, 312, 430), a, e, 0.8)
    spark(t, 246, 100, 4, 42)
    spark(t, 256, 60, 132, 46)


@trophy("anniversary", fit=(0.95, (256, 488)))
def cake(t):
    """It is glad you came on this day."""
    ground(t, y=482, r=180)
    d, s = hop(22, 16, 34, 6)
    pink, cream_, choco = enamel("#ff7fae"), Mat(["#a8744a", "#c99867", "#a8744a"], ["#fffdf6", "#ffeed2", "#f0cfa0"], "#ffffff", "#d9a96a"), enamel("#8a4a2c")
    plate = t.layer("plate")
    plinth(plate, 256, 452, 400, 16, SILVER, k=0.14, r=-10)
    root = t.null("cake", pivot=(256, 452), d=d, s=s)

    def tier(y0, y1, r, mat, k, drip_mat, phase):
        """A round of cake with icing that runs down its side."""
        l = t.layer("tier", root)
        ry = r * k
        side = join(arc(256, y0, r, ry, 180, 0, 6), arc(256, y1, r, ry, 0, 180, 6))
        l.stroke(side, mat.dark, 16)
        l.fill(side, lin((256 - r, 0), (256 + r, 0), mix(mat.fill[0], mat.lo, 0.35), mat.fill[0], mat.hi, mat.fill[0], mat.fill[1], mat.fill[2], mix(mat.fill[2], mat.lo, 0.4)))
        l.stroke(arc(256, (y0 + y1) / 2 + 8, r, ry, 4, 176, 8), choco.dark, 15, o=70)
        l.stroke(arc(256, (y0 + y1) / 2 + 8, r, ry, 4, 176, 8), choco.fill[0], 8)
        n = 9
        pts = []
        for i in range(n * 2 + 1):
            a = math.pi * i / (n * 2)
            low = (34 + 13 * math.sin(i * 2.1 + phase)) if i % 2 else 10
            pts.append((256 + r * 1.01 * math.cos(a), y0 + ry * math.sin(a) + low * (0.55 + 0.45 * math.sin(a))))
        ice = join(arc(256, y0, r * 1.01, ry, 180, 360, 6), spline(*pts, closed=False, k=0.62))
        l.stroke(ice, drip_mat.dark, 13)
        l.fill(ice, lin((256 - r, y0 - ry), (256 + r, y0 + 40), *drip_mat.fill))
        l.fill(ell(256, y0, r * 0.93, ry * 0.86), lin((256 - r, y0 - ry), (256 + r, y0 + ry), drip_mat.hi, drip_mat.fill[0], drip_mat.fill[1]), o=70)
        l.stroke(arc(256, y0, r * 0.94, ry * 0.9, 150, 250, 4), "#ffffff", 5, o=85)
        l.stroke(side, mat.dark, 5, o=60)
        return l
    tier(336, 430, 166, cream_, 0.17, pink, 0.4)
    dots = t.layer("dots", root)
    for i in range(8):
        a = math.radians(18 + 144 * i / 7)
        x, y = 256 + 166 * math.cos(a), 430 + 166 * 0.17 * math.sin(a) - 4
        q = ell(x, y, 13, 12)
        dots.stroke(q, pink.dark, 11)
        dots.fill(q, rad((x - 4, y - 4), 18, (0, "#ffffff"), (0.4, "#ffc1da"), (1, "#f2689c")))
    top = tier(236, 322, 106, cream_, 0.18, pink, 1.7)
    sprinkles = t.layer("sprinkles", root)
    for i in range(18):
        a = i * 2.4
        big = i % 3 != 0
        r, y0 = (150, 336) if big else (84, 236)
        x, y = 256 + r * math.cos(a) * 0.95, y0 + r * 0.16 * math.sin(a)
        if big and abs(x - 256) < 112 and y < 352:
            y = 356 + (i % 3) * 5
            x = 256 + (x - 256) * 1.2
        q = poly((-5, -2), (5, 2), closed=False).rot(i * 50, (0, 0)).move(x, y)
        sprinkles.stroke(q, ("#2f8cff", "#ffd23f", "#34c77b", "#ffffff")[i % 4], 6)
    # Cherries on the lower tier recoil with a delay as the cake lands.
    for s in (-1, 1):
        x = 256 + s*137
        berry = t.layer("cherry", root, pivot=(x, 344), r=B(lambda f, s=s: s*ring(f, 45, 28, 36, 0.055), 3))
        berry.stroke(spline((x, 316), (x + 5*s, 292), (x + 18*s, 276), closed=False), "#4e8527", 6)
        body(berry, leaf(x + s*7, 292, s*79, 40, 18), enamel("#6dbf32"), w=4, edge=2)
        part(berry, ell(x, 322, 22, 21), enamel("#ec1949"), w=5, edge=4, skirt=12)
        berry.fill(ell(x-7, 314, 7, 4, -26), "#fff0cf")
    # Three candles, each with its own flame.
    for i, (x, h, c0, c1) in enumerate(((196, 74, "#49b4ff", "#1f6fd8"), (316, 74, "#7ddb5a", "#2f9e3f"), (256, 92, "#ffd23f", "#f0971c"))):
        l = t.layer("candle", root)
        y1 = 236 if x == 256 else 232
        p = rrect(x - 11, y1 - h, 22, h, 6)
        l.stroke(p, tone(c1, -0.2), 14)
        l.fill(p, lin((x - 11, 0), (x + 11, 0), c0, "#ffffff", c0, c1))
        for j in range(4):
            y = y1 - h + 8 + j * 19
            if y < y1 - 8:
                l.stroke(poly((x - 10, y + 9), (x + 10, y), closed=False), "#ffffff", 5, o=90)
        l.stroke(poly((x, y1 - h), (x, y1 - h - 10), closed=False), "#3a1d10", 6)
        fl = t.layer("flame", root, pivot=(x, y1 - h - 6))
        flame(fl, x, y1 - h - 5, 32, 58, seed=0.2 + i * 0.31, line=6, cycles=4)
    for i in range(22):
        # Confetti, let off as it lands.
        a = math.radians(-165 + 150 * ((i * 7) % 22) / 21)
        far = 150 + 22 * (i % 5)
        t0 = 46 + i % 8
        pts = [(256 + far * 1.25 * math.cos(a) * k, 250 + far * 1.5 * math.sin(a) * k * (1.25 - 0.55 * k) + 150 * k * k) for k in (0, 0.2, 0.4, 0.6, 0.8, 1)]

        def bit(g, i=i):
            c_ = ("#ff4d63", "#49b4ff", "#ffd23f", "#7ddb5a", "#b184ff", "#ffffff")[i % 6]
            q = g.group(r=B(lambda f, i=i: i * 67 + (1, -1)[i % 2] * 3.4 * f, 6), s=B(lambda f, i=i: (100, 30 + 70 * abs(math.sin(f * 0.17 + i))), 4))
            q.fill(rrect(-12, -8, 24, 16, 3), c_)
        mote(t, pts, t0, t0 + 96 + i % 4 * 8, shape=bit)
    for a, e in ((6, 40), (134, 172)):
        shine(top, join(arc(256, 236, 106, 19, 180, 0, 6), arc(256, 322, 106, 19, 0, 180, 6)), (150, 220, 362, 340), a, e, 0.5)
    spark(t, 190, 290, 4, 40, parent=root)
    spark(t, 356, 372, 96, 38, parent=root)
    spark(t, 122, 356, 132, 40, parent=root)
