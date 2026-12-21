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


@trophy("balance", fit=(0.93, (256, 490)))
def scales(t):
    """A blue cube leaps over to the green pan: down goes one, up flies the other, and it is thrown back where it belongs."""
    c, L = (256, 118), 158
    hit, back, home = 40, 66, 96                                       # it lands on the green ones, is thrown off, is on its own pan again
    swing_ = keyed((0, 0), (8, 0), (14, 4.5), (18, 5, "in"), (28, -6), (hit - 2, -8, "in"), (hit + 6, -25, "out"), (hit + 12, -22), (back, 11, "in"),
                   (back + 8, 13, "out"), (home - 14, 3), (home - 2, -3), (home, -2, "in"), (home + 6, 15, "out"), (home + 7, 15.2, "lin"), (END, 0))

    def tip(f):
        """The angle of the beam; the blue pan is down when it is above nought."""
        if f <= home + 6:
            return swing_(f)
        u = f - home - 6
        return 15 * math.exp(-0.040 * u) * math.cos(TAU * u / 32) * calm(f, 22)

    def end(s, f):
        a = math.radians(tip(f))
        return c[0] + s * L * math.cos(a) - 14 * math.sin(a), c[1] + s * L * math.sin(a) + 14 * math.cos(a)

    def hang(s, f):
        """The pans hang plumb and only trail behind a little."""
        return -s * 0.24 * (tip(max(f - 2, 0)) - tip(max(f - 8, 0))) + 1.0 * math.sin(TAU * f / END * 2 + s)

    def at(s, f, x, y):
        p, a = end(s, f), math.radians(hang(s, f))
        return p[0] + x * math.cos(a) - y * math.sin(a), p[1] + x * math.sin(a) + y * math.cos(a)
    level = (lambda f: during(f, 142, 172, 9))
    shadow_of(t, 484, 118)
    halo(t, (256, 118), 150, "#ffd23f", 0.6, lambda f: 0.02 + 0.98 * level(f))
    root = pose(t, "scales", pivot=(256, 474), lean=lambda f: math.radians(0.14 * tip(f)) * 1.0, squash=lambda f: (ring(f, hit, 0.08, 12, 0.14) + ring(f, home, 0.06, 12, 0.14)) * calm(f, 16))
    st = t.layer("stand", root)
    plinth(st, 256, 448, 200, 26, enamel("#3a2c4a"), r=8)
    plinth(st, 256, 432, 158, 18, GOLD, r=6)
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

    green, blue = enamel("#34c77b"), enamel("#2f8cff")
    pans = {}
    for s in (-1, 1):
        pan = pans[s] = t.null("pan", root, pivot=(0, 0), d=B(lambda f, s=s: end(s, f), 2), r=B(lambda f, s=s: hang(s, f), 2))
        chains = t.layer("chains", pan)
        for x in (-74, 74, 0):
            p = poly((0, 4), (x, 196 if x else 206), closed=False)
            chains.stroke(p, GOLD.dark, 11)
            chains.stroke(p, lin((0, 0), (x or 10, 200), "#fff3a0", "#e3a03a", "#f9d672"), 4.5)
        chains.stroke(ell(0, -2, 10), GOLD.dark, 13)
        chains.stroke(ell(0, -2, 10), GOLD.fill[1], 6)
        dish = ell(0, 200, 86, 18)
        chains.stroke(dish, GOLD.dark, 15)
        chains.fill(dish, lin((-86, 190), (86, 212), "#8a4606", "#c27618", "#e3a03a"))
    beam = t.layer("beam", root, pivot=c, r=B(tip, 2))
    for s in (-1, 1):
        bm = spline((256, 98, 0), (256 + s * 70, 92), (256 + s * 126, 112), (256 + s * 158, 124, 0), (256 + s * 150, 138, 0), (256 + s * 112, 134), (256 + s * 66, 122), (256, 136, 0))
        part(beam, bm, GOLD, w=6, edge=5, ang=80)
        part(beam, ell(256 + s * 158, 128, 13), GOLD, w=5, edge=3)
    hub = t.layer("hub", root)
    crest = spline((256, 26, 0), (272, 52), (268, 80, 0), (244, 80, 0), (240, 52))
    part(hub, crest, GOLD, w=5, edge=4)
    ptr = t.layer("pointer", root, pivot=c, r=B(tip, 2))
    ptr.stroke(poly((256, 146), (256, 200), closed=False), "#7a0f1c", 16)
    ptr.stroke(poly((256, 146), (256, 200), closed=False), "#ff5a5f", 7)
    boss = t.layer("boss", root)
    part(boss, ell(256, 116, 33), GOLD, w=6, edge=5)
    part(boss, ell(256, 116, 17), enamel("#e0222f"), w=4, edge=3, skirt=10)
    boss.fill(ell(256, 116, 15), "#fff6c4", o=B(lambda f: 100 * level(f), 3))
    boss.fill(ell(250, 109, 5), "#ffffff", o=95)

    def chip(g, i):
        m, k = (blue, green)[i % 2], 7 + i % 3
        g.stroke(rrect(-k, -k, 2 * k, 2 * k, 3), m.dark, 7)
        g.fill(rrect(-k, -k, 2 * k, 2 * k, 3), m.fill[0])
    burst(t, root, at(-1, hit, 0, 80), 8, hit, chip, power=170, spread_=230, dur=36, seed=4, stagger=0.4)
    burst(t, root, at(1, home, 0, 118), 7, home, chip, power=118, spread_=170, lead=-108, dur=36, seed=9, stagger=0.4)

    # Each cube knows where it lies and when it flies: from, till, the place it comes down on, how high, how many turns.
    low, top, stack = ((-33, 163), (33, 163)), (0, 109), (3, 50)
    cubes = [(-1, low[0], green, [(back, back + 14, (-1, *low[0]), 22, 0)]), (-1, low[1], green, [(back, back + 16, (-1, *low[1]), 26, 0)]),
             (1, low[0], blue, [(hit + 6, back + 2, (1, *low[0]), 150, -1)]), (1, low[1], blue, [(hit + 6, back + 6, (1, *low[1]), 196, 1)]),
             (-1, top, green, [(back, back + 20, (-1, *top), 46, 0)]), (1, top, blue, [(16, hit, (-1, *stack), 190, -1), (back, home, (1, *top), 180, 1)])]
    for i, (side, spot, m, flights) in enumerate(cubes):
        def where(f, side=side, spot=spot, flights=flights):
            place, turn = (side, *spot), 0
            for a, b_, then, high, turns in flights:
                if f < a:
                    break
                if f < b_:
                    k = (f - a) / (b_ - a)
                    p, q = at(place[0], a, *place[1:]), at(then[0], b_, *then[1:])
                    spin_ = turn + lerp(hang(place[0], a), 360 * turns + hang(then[0], b_), k)
                    return lerp(p[0], q[0], k) - (56 * k * (1 - k) if place[0] == then[0] == 1 else 0), lerp(p[1], q[1], k) - 4 * high * k * (1 - k), spin_
                place, turn = then, turn + 360 * turns
            x, y = at(place[0], f, *place[1:])
            return x, y, turn + hang(place[0], f)

        def press(f, flights=flights, i=i):
            # It ducks before it leaps and is squashed as it lands, or as something lands on it.
            v = 0.20 * during(f, 9, 16, 5) if i == 5 else 0
            for a, b_, *_ in flights:
                v += 0.26 * settle(f, b_, 1, 11, 0.2) * smooth((f - b_) / 3) * (f >= b_) - 0.10 * during(f, a, a + 8, 4)
            for k in ((hit, home - 200)[i > 3], ) if i in (0, 1, 4) else (home,) if i in (2, 3) else ():
                v += 0.17 * settle(f, k, 1, 11, 0.2) * smooth((f - k) / 3) * (f >= k)
            return v * calm(f, 14)

        def near(f, flights=flights, i=i):
            return 1 + (0.26 * sum(math.sin(math.pi * clamp((f - a) / (b_ - a))) for a, b_, *_ in flights) if i == 5 else 0)
        g = t.layer("cube", root, pivot=(0, 34), d=B(lambda f, w=where: w(f)[:2], 2), r=B(lambda f, w=where: w(f)[2], 2),
                    s=B(lambda f, p=press, n=near: (100 * n(f) * (1 + 0.7 * p(f)), 100 * n(f) * (1 - p(f))), 2))
        cube(g, 0, 0, 34, m, w=7)
        if i > 3:
            # What it stands for: given on one side, taken on the other.
            a_ = poly((-10, 18), (-10, 0), (-21, 0), (0, -23), (21, 0), (10, 0), (10, 18), r=3)
            a_ = a_ if side < 0 else a_.map(lambda x, y: (x, -y)).reverse()
            g.stroke(a_, m.dark, 12)
            g.fill(a_, "#ffffff")

    for s in (-1, 1):
        l = t.layer("bowl", pans[s])
        bowl = join(arc(0, 200, 86, 18, 0, 180, 6), spline((-86, 200, 0), (-58, 232), (0, 244), (58, 232), (86, 200, 0), closed=False))
        l.stroke(bowl, GOLD.dark, 15)
        l.fill(bowl, lin((-86, 200), (86, 214), *round_bands(GOLD)))
        l.stroke(arc(0, 200, 80, 15, 14, 166, 6), GOLD.hi, 4, o=95)
        spark(t, 54 * s, 212, 146 if s < 0 else 152, 40, parent=pans[s])
    shine(st, col, (200, 120, 312, 430), 140, 172, 0.8)
    spark(t, 256, 60, 144, 50, parent=root)


@trophy("anniversary", fit=(1.0, (256, 488)))
def cake(t):
    """A year old: the tiers jump for joy one after another, the thump puts the candles out, and they light again by turns."""
    pink, cream_, choco = enamel("#ff7fae"), Mat(["#a8744a", "#c99867", "#a8744a"], ["#fffdf6", "#ffeed2", "#f0cfa0"], "#ffffff", "#d9a96a"), enamel("#8a4a2c")
    # Each tier: top, foot, radius, sponge, icing; when it leaves the one below, when it is back, how high it goes.
    tiers = [(352, 434, 178, cream_, pink, 0.4), (268, 344, 130, choco, cream_, 2.9), (196, 260, 86, cream_, pink, 1.7)]
    fly = [(27, 49, 46), (24, 59, 116), (21, 68, 190)]
    thump = fly[2][1]

    def press(j, f):
        """How flat a tier is pressed: before the leap, as it lands and as the next one comes down on it."""
        a, b_, _ = fly[j]
        v = 0.21 * during(f, 9, a, 5) - 0.10 * during(f, a, a + 14, 5)
        v += 0.24 * settle(f, b_, 1, 15, 0.13) * smooth((f - b_) / 3) * (f >= b_)
        for k in range(j + 1, 3):
            v += 0.13 * settle(f, fly[k][1], 1, 14, 0.14) * smooth((f - fly[k][1]) / 3) * (f >= fly[k][1])
        return v * calm(f, 20) + 0.012 * math.sin(TAU * f / END * 3 - 0.5 * j)

    def foot(j, f):
        """How far above its place the foot of a tier is."""
        a, b_, high = fly[j]
        if a <= f < b_:
            k = (f - a) / (b_ - a)
            return lerp(crown(j - 1, a), crown(j - 1, b_), k) + 4 * high * k * (1 - k)
        return crown(j - 1, f)

    def crown(j, f):
        return 0.0 if j < 0 else foot(j, f) + (tiers[j][1] - tiers[j][0]) * (1 / (1 + press(j, f)) - 1)

    def sway(j, f):
        return (-1) ** j * (10 + 3 * j) * math.sin(TAU * (f - fly[j][0]) / 64) * during(f, fly[j][0], fly[j][1], 8) \
            + (4 + 7 * j) * settle(f, thump, 1, 30, 0.05) * math.sin(0.9 * smooth((f - thump) / 6)) * (f >= thump) * calm(f, 24)
    small = (lambda f: 1 - 0.17 * during(f, 20, 74, 16))
    shadow_of(t, 484, 190)
    root = pose(t, "party", pivot=(256, 484), k=small)
    plate = t.layer("plate", root, pivot=(256, 470), s=B(lambda f: (100 + 3 * ring(f, 49, 1, 12, 0.12) + 4 * ring(f, thump, 1, 12, 0.12) * calm(f, 16), 100 - 12 * ring(f, 49, 1, 12, 0.12) - 14 * ring(f, thump, 1, 12, 0.12) * calm(f, 16)), 2))
    plinth(plate, 256, 454, 404, 16, SILVER, k=0.14, r=-10)

    burst(t, root, (256, 210), 18, thump, confetti(w=24, h=15), power=235, spread_=250, dur=64, seed=7, stagger=0.5, flip=True)

    def tier(j):
        """A round of cake with icing that runs down its side."""
        y0, y1, r, mat, ice_m, phase = tiers[j]
        null = pose(t, "tier", root, pivot=(256, y1), d=lambda f: (sway(j, f), -foot(j, f)), r=lambda f: 0.35 * sway(j, f), squash=lambda f: press(j, f))
        l = t.layer("cake", null)
        ry = r * 0.17
        side = join(arc(256, y0, r, ry, 180, 0, 6), arc(256, y1, r, ry, 0, 180, 6))
        l.stroke(side, mat.dark, 16)
        l.fill(side, lin((256 - r, 0), (256 + r, 0), mix(mat.fill[0], mat.lo, 0.35), mat.fill[0], mat.hi, mat.fill[0], mat.fill[1], mat.fill[2], mix(mat.fill[2], mat.lo, 0.4)))
        band = arc(256, (y0 + y1) / 2 + 12, r, ry, 4, 176, 8)
        l.stroke(band, (choco if mat is cream_ else cream_).dark, 15, o=70)
        l.stroke(band, choco.fill[0] if mat is cream_ else "#ffd9a8", 8)
        n = (9, 7, 5)[j]
        pts = []
        for i in range(n * 2 + 1):
            a = math.pi * i / (n * 2)
            deep = (32 + 12 * math.sin(i * 2.1 + phase)) if i % 2 else 10
            pts.append((256 + r * 1.01 * math.cos(a), y0 + ry * math.sin(a) + deep * (0.55 + 0.45 * math.sin(a)) * (1, 0.95, 0.85)[j]))
        ice = join(arc(256, y0, r * 1.01, ry, 180, 360, 6), spline(*pts, closed=False, k=0.62))
        l.stroke(ice, ice_m.dark, 13)
        l.fill(ice, lin((256 - r, y0 - ry), (256 + r, y0 + 40), *ice_m.fill))
        l.fill(ell(256, y0, r * 0.93, ry * 0.86), lin((256 - r, y0 - ry), (256 + r, y0 + ry), ice_m.hi, ice_m.fill[0], ice_m.fill[1]), o=70)
        l.stroke(arc(256, y0, r * 0.94, ry * 0.9, 150, 250, 4), "#ffffff", 5, o=85)
        for i in range((9, 8, 0)[j]):
            # Hundreds and thousands on the ledge that is seen.
            a = math.radians(20 + 140 * i / (8, 7)[j])
            q = poly((-5, -2), (5, 2), closed=False).rot(i * 50, (0, 0)).move(256 + r * 0.86 * math.cos(a), y0 + ry * 0.84 * math.sin(a) + 2)
            l.stroke(q, ("#2f8cff", "#ffb000", "#34c77b", "#ff4d63")[i % 4], 6)
        return null, l, side
    first, bottom, _ = tier(0)
    for i in range(9):
        a = math.radians(14 + 152 * i / 8)
        x, y = 256 + 178 * math.cos(a), 434 + 178 * 0.17 * math.sin(a) - 4
        q = ell(x, y, 14, 13)
        bottom.stroke(q, pink.dark, 11)
        bottom.fill(q, rad((x - 4, y - 4), 19, (0, "#ffffff"), (0.4, "#ffc1da"), (1, "#f2689c")))
    tier(1)
    last, top, side = tier(2)

    # The candles stand on the top tier and go wherever it goes.
    relight = (124, 112, 118)

    def alight(i, f):
        if f < thump:
            fall = 1.1 * during(f, 58, thump, 6) - 2.4 * during(f, 23, 58, 8)                                  # blown down going up, drawn out coming down
            return 1 + 0.32 * fall
        if f < thump + 6:
            return 1.3 * (1 - smooth((f - thump) / 5))
        a = relight[i]
        return 0.0 if f < a else keyed((0, 0), (7, 1.42, "out"), (15, 0.86), (23, 1.08), (31, 1))(f - a)
    for i, (x, h, y1) in enumerate(((204, 50, 202), (308, 50, 202), (256, 0, 208))):
        l = t.layer("candle", last)
        if i < 2:
            c0, c1 = (("#49b4ff", "#1f6fd8"), ("#7ddb5a", "#2f9e3f"))[i]
            p = rrect(x - 11, y1 - h, 22, h, 6)
            wick = y1 - h
            l.stroke(poly((x, wick), (x, wick - 10), closed=False), "#3a1d10", 6)
            l.stroke(p, tone(c1, -0.2), 14)
            l.fill(p, lin((x - 11, 0), (x + 11, 0), c0, "#ffffff", c0, c1))
            l.stroke(join(poly((x - 9, y1 - h + 17), (x + 9, y1 - h + 8), closed=False)), "#ffffff", 5, o=90)
            l.stroke(join(poly((x - 9, y1 - h + 36), (x + 9, y1 - h + 27), closed=False)), "#ffffff", 5, o=90)
            size = (30, 52)
        else:
            # A star, not the number one: the day comes round every year.
            one, stick = star(x, y1 - 48, 35, 18.5, 5, round_out=7, round_in=3), rrect(x - 7, y1 - 34, 14, 34, 4)
            wick = y1 - 80
            l.stroke(stick, "#a8560a", 14)
            l.fill(stick, lin((x - 7, 0), (x + 7, 0), "#ffe27a", "#ffffff", "#ffb52e"))
            l.stroke(poly((x, wick + 6), (x, wick - 10), closed=False), "#3a1d10", 7)
            l.stroke(one, "#a8560a", 16)
            l.fill(one, lin((x - 24, y1 - 80), (x + 24, y1 - 20), "#fff7c2", "#ffd23f", "#ffa91f", "#f08a1c"))
            l.stroke(poly((x - 21, y1 - 53), (x - 7, y1 - 56), (x - 2, y1 - 68), closed=False), "#ffffff", 5, o=90)
            size = (36, 62)
        fx, fy = x, wick - 4
        fl = t.layer("flame", last, pivot=(fx, fy), s=B(lambda f, i=i: (lambda v: (100 * min(v, 1 + (1 - v) * 0.5) if v > 1 else 100 * v ** 0.6, 100 * v))(max(alight(i, f), 0)), 2))
        flame(fl, fx, fy + 1, *size, seed=0.2 + i * 0.31, line=6, cycles=4)
        # A curl of smoke goes up from the wick.
        t0 = thump + 5 + 3 * i
        rise = (72, 78, 84)[i]
        s = (-1, 1, 1)[i]
        curl = spline((fx, fy), (fx + 12 * s, fy - rise * 0.28), (fx - 11 * s, fy - rise * 0.58), (fx + 13 * s, fy - rise * 0.86), (fx + 28 * s, fy - rise * 0.72), (fx + 15 * s, fy - rise * 0.62), closed=False)
        sm = t.layer("smoke", last, ip=t0, op=t0 + 44, d=B(lambda f, t0=t0: (0, -0.45 * max(f - t0 - 12, 0)), 3, t0, t0 + 44))
        run = (B(lambda f, t0=t0: 100 * smooth((f - t0 - 16) / 26), 2, t0, t0 + 44), B(lambda f, t0=t0: 100 * smooth((f - t0) / 24), 2, t0, t0 + 44))
        fade = B(lambda f, t0=t0: 78 * (1 - smooth((f - t0 - 22) / 18)), 2, t0, t0 + 44)
        sm.stroke(curl, "#a3adcb", 11, trim=run, o=fade)
        sm.stroke(curl, "#f3f5ff", 4.5, trim=run, o=fade)
        spark(t, fx, fy - 18, relight[i] - 2, 44, 26, parent=last)

    # The two cherries change places over the cake.
    for s, high, a, b_ in ((-1, 226, 25, 74), (1, 96, 29, 62)):
        def spot(f, s=s, high=high, a=a, b_=b_):
            y = 340
            if f < a:
                return 256 + s * 154 + sway(0, f), y - crown(0, f)
            if f < b_:
                k = (f - a) / (b_ - a)
                return 256 + s * 154 * (1 - 2 * k), y - lerp(crown(0, a), crown(0, b_), k) - 4 * high * k * (1 - k)
            u = clamp((f - b_) / 14)
            return 256 - s * 154 + sway(0, f), y - crown(0, f) - 4 * 20 * u * (1 - u)

        def flat(f, a=a, b_=b_):
            return (0.18 * during(f, 11, a, 5) - 0.12 * during(f, a, a + 12, 4) + sum(q * settle(f, b_ + u, 1, 10, 0.2) * smooth((f - b_ - u) / 2) * (f >= b_ + u) for u, q in ((0, 0.22), (14, 0.14)))) * calm(f, 16)
        berry = t.layer("cherry", root, pivot=(0, 20), d=B(spot, 2), r=B(lambda f, s=s, a=a, b_=b_: 360 * s * -clamp((f - a) / (b_ - a)), 2), s=B(lambda f, q=flat: (100 * (1 + q(f)), 100 / (1 + q(f))), 2))
        stem = t.layer("stem", berry, pivot=(0, -16), r=B(lambda f, b_=b_: (26 * settle(f, b_, 1, 26, 0.06) * smooth((f - b_) / 3) * (f >= b_) + 13 * ring(f, 10, 1, 20, 0.08) * (f < b_)) * calm(f, 18) + 3 * math.sin(TAU * f / END * 2), 2))
        stem.stroke(spline((0, -12), (4, -36), (15, -52), closed=False), "#2f5a1c", 11)
        stem.stroke(spline((0, -12), (4, -36), (15, -52), closed=False), "#6cab35", 5)
        body(stem, leaf(6, -38, 62, 42, 19), enamel("#6dbf32"), w=4, edge=2)
        ball = t.layer("ball", berry)
        part(ball, ell(0, 0, 24, 23), enamel("#ec1949"), w=5, edge=4, skirt=12)
        ball.fill(ell(-8, -9, 7, 4, -26), "#fff0cf")
    for a, e in ((4, 22), (142, 174)):
        shine(top, side, side.bbox(), a, e, 0.5)
    spark(t, 118, 392, 136, 40, parent=first)
    spark(t, 356, 380, 148, 38, parent=first)
