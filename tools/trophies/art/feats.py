"""Feats for the secret awards: a winged shoe, a cuckoo clock, three sevens, a pair of scales, a cake.

Each of them plays the thing it is given for, once a loop: the shoe runs, the clock strikes, the reels stop.
"""
from space import *  # noqa: F403
from art import trophy
from art.beasts import blinks, eye, part
from art.intake import cube


@trophy("sprint", fit=(0.94, (420, 440)), acts=True)
def winged_shoe(t):
    """Here and gone within a minute: it dashes in, skids to a stop on its heel, slaps down, opens its wings and hovers."""
    stop, slap, lift = 20, 44, 60
    yaw = add(come(t, (0, -4), (stop, -8), (slap, -40), (slap + 26, -16), (slap + 48, -27), (END, -26)), t.live(sway(12)))
    pitch = come(t, (0, 6), (slap, 8), (lift + 24, 15), (END, 13))
    keys = Glide([3, *range(8, 86, 7), 94, 106, 122, 142, 162], yaw, 56) if t.enters else swing()
    size = come(t, (0, 0.0), (3, 0.0, "out"), (stop - 4, 0.9), (slap, 1), (END, 1))
    way = come(t, (0, -190), (3, -190, "out"), (stop, 34), (slap, 6), (slap + 16, 0), (END, 0))
    lean = come(t, (0, 9), (8, 9, "io"), (stop, -23), (stop + 14, -20, "in"), (slap, 2), (slap + 7, -3), (slap + 16, 0), (lift + 6, 0, "io"), (lift + 22, -7), (lift + 42, -3), (END, -4))
    rock = t.live(sway(2.0, 1, 0.22))
    hover = add(come(t, (0, 0), (lift, 0, "out"), (lift + 8, 5, "io"), (lift + 26, -46), (lift + 46, -26), (lift + 66, -32), (END, -31)), t.live(sway(8, 1, 0.0)))
    press = come(t, (0, 0), (slap - 2, -0.02, "out"), (slap + 4, 0.10), (slap + 13, -0.04), (lift, 0.0), (lift + 8, 0.07), (lift + 18, -0.05), (lift + 34, 0), (END, 0))
    O = (278, 372)
    g = ground(t, 266, 474, 176, o=42)
    g.tr["s"] = B(lambda f: (100 * size(f) * (1 + hover(f) / 190), 14 * (1 + hover(f) / 190)), 6)
    g.tr["d"] = B(lambda f: (0.9 * way(f), 0), 3) if t.enters else (0, 0)
    if t.enters:
        # What is left of its speed: three streaks and the dust under the heel.
        for i, (y, a, b, w) in enumerate(((268, 34, 250, 12), (338, 10, 210, 16), (404, 44, 230, 10))):
            l = t.layer("streak", ip=2 + i, op=stop + 16, o=B(lambda f, i=i: 70 * during(f, 2 + i, stop + 14, 6), 2))
            l.stroke(poly((a, y), (b, y), closed=False), lin((a, y), (b, y), (0, "#ffffff", 0), (1, "#ffe9c4", 1)), w, trim=(B(lambda f: 100 * smooth((f - stop + 6) / 18), 2), B(lambda f, i=i: 100 * smooth((f - 2 - i) / 9), 2)))
        for i, (f, x) in enumerate(((stop - 2, 150), (stop + 5, 142), (stop + 12, 132))):
            dust(t, None, x, 466, f, 1.6 - 0.2 * i, side=-1, dur=30)
        dust(t, None, 404, 466, slap, 0.95, side=1, dur=26)
        for s_ in (-1, 1):
            dust(t, None, 266 + 90 * s_, 468, lift + 12, 0.9, side=s_, dur=28)
    root = pose(t, "shoe", None, (252, 452), d=lambda f: (way(f), hover(f)), r=add(lean, rock), squash=press, k=size, step=3)

    def view(f):
        return View(yaw(f), pitch(f), c=(262, 372))

    def at(f, x, y, z):
        return view(f).at(x - O[0], y - O[1], z)

    # The upper is as thick as a foot: slices of its side, the outer ones smaller all round but for the sole.
    def slice_(path, z, d):
        kx, ky = 1 - d / 190, 1 - d / 165
        return Morph(lambda f: path.map(lambda x, y, v=view(f): v.at(292 + (x - 292) * kx - O[0], 412 + (y - 412) * ky - O[1], z)), keys)
    W, thick = 45, ((-45, 20), (-27, 6), (0, 0), (27, 6), (45, 20))
    red = enamel("#ea3440")
    white = Mat(["#39445c", "#66748f", "#39445c"], ["#ffffff", "#eef3f9", "#c3cedd"], "#ffffff", "#7a88a3")
    side_ = (lambda p: slice_(p, W, 20))

    # ---- the wings: a fan of feathers in a plane that swings out from the shoe
    opening = come(t, (0, 0.0), (lift - 6, 0.0, "io"), (lift + 12, 1.12), (lift + 26, 0.96), (lift + 40, 1), (END, 1))
    beat = add(come(t, (0, 0), (lift + 6, 0, "io"), (lift + 16, 30), (lift + 27, -22), (lift + 39, 17), (lift + 52, -9), (lift + 68, 3), (lift + 86, 0), (END, 0)), t.live(sway(12, 2, 0.0)))
    wk = late(Glide([*range(lift - 6, lift + 54, 6), lift + 58, lift + 72, 148, 164], lambda f: beat(f) + 70 * (opening(f) - 1), lift + 30), lift - 6) if t.enters else swing(2)

    def wing(name, near, shade):
        l = t.layer(name, root)
        z0, out = (W - 2, 1) if near else (-W + 2, -1)
        rows = ((6, 206, 50, -98, -14), (5, 146, 43, -92, -10), (3, 92, 40, -82, -8))
        for r, (n, long, wide, a0, a1) in enumerate(rows if near else rows[:1]):
            for j in range(n):
                k = j / (n - 1)
                ln = long * (0.52 + 0.48 * k ** 0.8)
                p = Path([(0, 0, -wide * 0.2, -ln * 0.1, wide * 0.2, -ln * 0.1), (wide * 0.48, -ln * 0.6, wide * 0.5, -ln * 0.3, wide * 0.48, -ln * 0.84), (0, -ln, wide * 0.24, -ln, -wide * 0.24, -ln),
                          (-wide * 0.46, -ln * 0.56, -wide * 0.46, -ln * 0.8, -wide * 0.46, -ln * 0.3)])

                def now(f, p=p, k=k, r=r, a0=a0, a1=a1):
                    o = opening(f)
                    a = lerp(lerp(a0 - 12, a1 - 58, k), lerp(a0, a1, k), o) - 0.10 * beat(f) * (1 - k)
                    # The outer feathers follow late.
                    q = 24 * o + beat(f) * (0.75 + 0.35 * k) - 0.35 * r
                    grow, v = 0.62 + 0.38 * o, view(f)
                    c, s, cq, sq = cos(a) * grow, sin(a) * grow, cos(q), sin(q)

                    def to(x, y):
                        x, y = x * c - y * s, x * s + y * c
                        return v.at(174 + x - O[0], 306 + y * cq - O[1], z0 + out * (6 * (2 - r) * 0 + 4 * r - y * sq))
                    return p.map(to)
                m = Morph(now, wk)
                e = m.at(END).pts[2][:2] if hasattr(m, "at") else (100, 120)
                b0 = m.at(END).pts[0][:2]
                cols = [mix(c, GOLD.dark, shade) for c in (("#e8a22e", "#ffd45e", "#fff3a8"), ("#f3b63c", "#ffe68c", "#fffbd0"), ("#ffd45e", "#fff3b0", "#ffffff"))[r]]
                l.paint(m, (GOLD.dark, 100, 12), lin(b0, e, *cols), ("#ffffff", 40 * (1 - shade), 2.4))
        return l
    wing("far wing", False, 0.24)

    # ---- the sole: a real footprint with height; its near edge runs from one end of what is seen to the other
    print_ = []
    for i in range(180):
        a = 2 * i
        c, s = cos(a), sin(a)
        x = 289 + 187 * math.copysign(abs(c) ** 0.8, c)
        print_.append((x, (50 + 9 * smooth((x - 250) / 130) - 4 * smooth((x - 430) / 50)) * math.copysign(abs(s) ** 0.8, s)))

    def edge(f, y, near=True, grow=0.0, n=8):
        """Points of the print's edge at height y, from the left end of what is seen to its right end."""
        pts = [at(f, x + grow * (1 if x > 291 else -1), y - 15 * smooth((x - 392) / 96), z) for x, z in print_]
        lo, hi = min(range(180), key=lambda i: pts[i][0]), max(range(180), key=lambda i: pts[i][0])
        way_ = (hi - lo) % 180
        if near != (pts[(lo + way_ // 2) % 180][1] > (pts[lo][1] + pts[hi][1]) / 2):
            way_ -= 180
        return [pts[round(lo + way_ * i / n) % 180] for i in range(n + 1)]

    def block(y0, y1):
        def now(f):
            top, low = edge(f, y0, False), edge(f, y1, True)[::-1]
            a, b = spline(*top, closed=False), spline(*low, closed=False)
            return join(a, b)
        return Morph(now, keys)
    sole = t.layer("sole", root)
    whole = block(400, 450)
    sole.stroke(whole, white.dark, 15)
    sole.fill(whole, lin((262, 392), (262, 462), "#ffffff", "#eef3f9", "#a9b7cc"))

    # ---- the upper
    up = spline((116, 262, 0), (150, 250), (196, 250), (236, 244), (262, 236, 0), (290, 260), (332, 298), (392, 320), (446, 342), (470, 380), (468, 412, 0), (116, 412, 0), (106, 340), k=0.5)
    cap = spline((404, 412, 0), (392, 372), (408, 326, 0), (446, 342), (470, 380), (468, 412, 0), k=0.5)
    heel = spline((116, 262, 0), (146, 250, 0), (164, 330), (150, 412, 0), (116, 412, 0), (106, 340), k=0.5)
    l = t.layer("upper", root)
    slices = [slice_(up, z, d) for z, d in thick]
    l.stroke(slices, red.dark, 15)
    for i, p in enumerate(slices):
        cols = ("#b81526", "#8d0718", "#6e0412") if i < 2 else ("#ff7a78", "#d92238", "#a31226") if i == 2 else ("#ff9490", "#ea3440", "#b3142a") if i == 3 else ("#ff6f6e", "#f03c48", "#c4162c")
        l.fill(p, lin((180, 240), (330, 430), *cols))
    # The cap over the toes bulges out: its outline is that of all its slices together.
    dots = [(x, y, z, d) for z, d in ((-45, 22), (-34, 10), (-18, 3), (0, 0), (18, 3), (34, 10), (45, 22)) for x, y in cap.flat(4)]

    def bulge(f):
        v = view(f)
        pts = [v.at(292 + (x - 292) * (1 - d / 190) - O[0], 412 + (y - 412) * (1 - d / 165) - O[1], z) for x, y, z, d in dots]
        return spline(*[max(pts, key=lambda p: p[0] * cos(24 * i + 5) + p[1] * sin(24 * i + 5)) for i in range(15)], k=0.42)
    toe = Morph(bulge, keys)
    l.paint(toe, (red.dark, 100, 13), rad((392, 340), 104, "#ffffff", "#f6f9fd", "#cfd9e8", "#8f9db6"))
    l.fill([slice_(heel, z, d) for z, d in thick[3:]], lin((100, 260), (164, 410), "#d92238", "#a31226", "#7d0616"))
    l.stroke(side_(spline((146, 252), (164, 330), (150, 410), closed=False)), red.dark, 6)
    l.stroke(side_(spline((174, 262), (220, 262), (262, 252), closed=False)), "#ffb5b0", 5, o=80)
    for i in range(2):
        l.stroke(side_(spline((282 + i * 36, 398), (326 + i * 30, 384), (366 + i * 24, 350), closed=False)), "#ffd4a1" if i else "#fff4db", 7)
    bolt = side_(poly((248, 300), (196, 362), (234, 362), (214, 406), (292, 338), (250, 338), (274, 300), r=3))
    l.paint(bolt, (GOLD.dark, 100, 13), lin((200, 300), (290, 404), *GOLD.fill[1:6]))
    # The sole's near edge comes up over the leather all the way round.
    band = Morph(lambda f: join(spline(*edge(f, 402), closed=False), spline(*edge(f, 450)[::-1], closed=False)), keys)
    l.stroke(Morph(lambda f: spline(*edge(f, 402), closed=False), keys), white.dark, 11)
    l.fill(band, lin((262, 392), (262, 462), "#ffffff", "#f3f6fb", "#a9b7cc"))
    l.stroke(Morph(lambda f: spline(*edge(f, 427), closed=False), keys), red.fill[1], 9)
    l.stroke(Morph(lambda f: spline(*edge(f, 444), closed=False), keys), "#7a88a3", 4, o=70)
    # The opening, the tongue that stands in it, the laces across the instep.
    mouth = Morph(lambda f: ell(0, 0, 1, 1).map(lambda x, y: at(f, 190 + 56 * x, 250 - 5 * x, 27 * y)), keys)
    l.paint(mouth, (red.dark, 100, 13), lin((136, 244), (254, 262), "#5a0812", "#8d0718", "#b81526"))
    tongue = spline((226, 254, 0), (242, 206), (276, 196), (294, 236), (288, 266, 0))
    for z in (-20, 0, 20):
        l.stroke(slice_(tongue, z, 0), red.dark, 13)
    for z, col in ((-20, "#b81526"), (0, "#d92238"), (20, "#f4515a")):
        l.fill(slice_(tongue, z, 0), lin((232, 196), (290, 262), mix(col, "#ffffff", 0.25), col, mix(col, "#5a0812", 0.3)))
    for i in range(4):
        x, y = 284 + i * 29, 256 + i * 20 - 2 * (i == 3)
        lace = Morph(lambda f, x=x, y=y: spline(at(f, x - 17, y + 30, 38), at(f, x - 5, y + 8, 27), at(f, x + 6, y - 1, 0), at(f, x + 12, y + 6, -24), closed=False), keys)
        l.paint(lace, (white.dark, 100, 18), (lin((262 + 26 * i, 0), (310 + 26 * i, 0), "#dfe7f1", "#ffffff"), 100, 9))

    # The bow: loops and ends that are always a little late.
    drag = add(come(t, (0, 40), (8, 52), (stop + 4, -46), (slap, 24), (slap + 12, -18), (lift + 14, 30), (lift + 30, -14), (lift + 50, 6), (lift + 70, 0), (END, 0)), t.live(sway(6, 1, 0.45)))
    knot = (264, 238)
    bow = t.layer("bow", root, pivot=knot, d=B(lambda f: tuple(a - b for a, b in zip(at(f, 268, 238, 14), knot)), keys))
    for i, (a, ln) in enumerate(((-134, 52), (124, 48))):
        end_ = bow.group(pivot=knot, r=B(lambda f, i=i: drag(f) * (1 + 0.2 * i), 4))
        q = spline(knot, (knot[0] + ln * 0.5 * sin(a) + 5, knot[1] - ln * 0.5 * cos(a) - 6), (knot[0] + ln * sin(a), knot[1] - ln * cos(a)), closed=False)
        end_.stroke(q, white.dark, 17)
        end_.stroke(q, "#ffffff", 8)
    for i, a in enumerate((-64, 58)):
        loop = bow.group(pivot=knot, r=B(lambda f, i=i: (0.55 + 0.1 * i) * drag(f), 4))
        q = leaf(knot[0], knot[1], a, 52, 29)
        loop.stroke(q, white.dark, 19)
        loop.stroke(q, lin((knot[0] - 40, knot[1] - 30), (knot[0] + 40, knot[1]), "#ffffff", "#dfe7f1"), 9.5)
    bow.fill(ell(*knot, 13, 12), white.dark)
    bow.fill(ell(*knot, 8.5, 7.5), "#ffffff")
    wing("near wing", True, 0.0)
    if t.enters:
        spark(t, 430, 336, lift + 40, 42, parent=root, dur=40)
    else:
        spark(t, 430, 336, 20, 38, parent=root, dur=40)
        spark(t, 92, 176, 104, 34, parent=root, dur=40)


def extrude(pts, z0, z1):
    """The faces of a flat convex shape made thick: its front first."""
    a, b = [(x, y, z1) for x, y in pts], [(x, y, z0) for x, y in pts]
    n = len(pts)
    c = (sum(p[0] for p in pts) / n, sum(p[1] for p in pts) / n, (z0 + z1) / 2)
    return outward([a, b, *[[a[i], a[(i + 1) % n], b[(i + 1) % n], b[i]] for i in range(n)]], c)


@trophy("midnight", fit=(0.985, (256, 262)), acts=True)
def cuckoo(t):
    """The clock swings in on its nail, the hands run up to twelve, the doors open and the bird comes out on its perch."""
    wood, roof, leafy, blue = enamel("#a8632e"), Mat(["#4a1f0b"] * 2, ["#5a2a10", "#7c3f1b", "#a45a29"], "#d08a50", "#4a1f0b"), enamel("#4cae44"), enamel("#3f8cf0")
    noon, out, call = 58, 70, (86, 104)
    yaw = add(come(t, (0, 74, "out"), (26, -34), (46, -6), (64, -19), (84, -14), (END, -14)), t.live(sway(11)))
    pitch = come(t, (0, 2), (30, 13), (56, 9), (END, 9))
    keys = Glide([*range(0, 42, 6), 41, 46, 52, 58, 64, 72, 84, 98, 116, 138, 160], yaw, 40) if t.enters else swing()
    size = come(t, (0, 0.0, "out"), (18, 0.96), (30, 1.0), (END, 1))
    rock = add(come(t, (0, 11), (14, 9, "io"), (32, -7), (52, 4), (72, -2), (92, 0.8), (112, 0), (END, 0)), t.live(sway(1.1, 2, 0.1)))
    jolt = come(t, (0, 0), (out, 0, "out"), (out + 6, -0.022), (out + 14, 0.018), (out + 24, -0.006), (out + 34, 0), (END, 0))
    O = (256, 206)

    def view(f):
        return View(yaw(f), pitch(f), c=(256, 212))

    def at(f, x, y, z):
        return view(f).at(x - O[0], y - O[1], z)

    def flat(path, z, shown=None):
        """A drawing in an upright plane of the clock, z in front of its middle."""
        now = (lambda f: path.map(lambda x, y, v=view(f): v.at(x - O[0], y - O[1], z)))
        return Morph(frozen(now, shown) if shown else now, keys)

    def solid_(g, faces, mat, **kw):
        moved = [[(x - O[0], y - O[1], z) for x, y, z in f] for f in faces]
        return solid3(g, moved, view, mat, step=keys, **kw)
    root = pose(t, "house", None, (256, 26), r=rock, squash=jolt, k=size)
    D = 50                                             # half as deep as the house is

    # ---- what hangs below: two cones on chains, the pendulum
    beat = add(come(t, (0, -26), (20, 24, "io"), (42, -20, "io"), (64, 17, "io"), (92, -10, "io"), (122, 5, "io"), (150, 0), (END, 0)), t.live(sway(15, 2, 0.0)))
    for s in (-1, 1):
        x = 256 + s * 92
        fall = add(come(t, (0, -40), (30, -40, "out"), (52, 7 + 5 * s), (70, -3), (90, 0), (END, 0)), t.live(sway(5, 1, 0.25 * (1 - s))))
        g = t.layer("weight", root, pivot=(0, 0), d=B(lambda f, x=x, fall=fall: tuple(a + b for a, b in zip(at(f, x, 318, 6), (0, fall(f)))), keys if not t.enters else 4),
                    r=B(lambda f, s=s: -1.6 * rock(max(f - 4, 0)) if t.enters else 0.0, 4) if t.enters else B(sway(2.4, 1, 0.3 + 0.2 * s), swing()))
        for y in range(-24, 50, 13):
            g.stroke(ell(0, y, 4, 7), GOLD.dark, 7)
            g.stroke(ell(0, y, 4, 7), GOLD.fill[1], 2.6)
        part(g, spline((0, 46, 0), (22, 60), (20, 96), (0, 124, 0), (-20, 96), (-22, 60)), wood, w=5, edge=4)
        for r in range(3):
            g.stroke(Path([(-18 + r * 3, 65 + r * 16) * 3, (0, 79 + r * 16, -8, 79 + r * 16, 8, 79 + r * 16), (18 - r * 3, 65 + r * 16) * 3], False), wood.dark, 5, o=80)
    p_ = t.layer("pendulum", root, pivot=(0, 0), d=B(lambda f: at(f, 256, 300, 14), keys), r=B(beat, 3 if t.enters else swing(2)))
    rod = poly((0, 0), (0, 104), closed=False)
    p_.stroke(rod, GOLD.dark, 18)
    p_.stroke(rod, lin((-6, 0), (6, 0), *GOLD.fill[:6]), 7)
    part(p_, leaf(0, 146, 0, 62, 44), GOLD, w=6, edge=5)
    for q in (3, 0):
        p_.stroke(ell(q, 116, 27), GOLD.dark, 15)
    p_.fill(ell(3, 116, 27), GOLD.lo)
    body(p_, ell(0, 116, 27), GOLD, w=6, edge=4)

    # ---- the house: its sides, its front with the gable
    h = t.layer("walls", root)
    front = [(115, 334), (124, 158), (256, 46), (388, 158), (397, 334)]
    out_line = Morph(lambda f: hull([[(x - O[0], y - O[1], z) for x, y in front] for z in (-D, D)], view(f), 18), keys)
    h.stroke(out_line, wood.dark, 15)
    for s in (-1, 1):
        show = (lambda f, s=s: s * yaw(f) < 0)
        if not any(show(f) for f in range(END + 1)):
            continue
        a, b = (front[3], front[4]) if s > 0 else (front[1], front[0])
        q = Morph(frozen(lambda f, a=a, b=b: poly(at(f, *a, D), at(f, *a, -D), at(f, *b, -D), at(f, *b, D)), show), keys)
        w = h.group(o=B(lambda f, show=show: 100 if show(f) else 0, 1) if t.enters else 100)
        w.paint(q, lin((256 + s * 120, 160), (256 + s * 150, 320), *(("#7b431c", "#5b2f12", "#40200b") if s > 0 else ("#b87539", "#8f5425", "#6b3a16"))))
        for y in (210, 262):
            w.stroke(Morph(frozen(lambda f, a=a, y=y, s=s: poly(at(f, 256 + s * (132 + 8 * (y - 158) / 164), y, D), at(f, 256 + s * (132 + 8 * (y - 158) / 164), y, -D), closed=False), show), keys), "#2f1606", 4, o=60)
    face = flat(poly(*front, r=3), D)
    h.paint(face, lin((140, 70), (380, 320), "#dc9a58", "#b8713a", "#8f5023"), ("#f3bd80", 85, 3.4))
    for x in (160, 196, 316, 352):
        h.stroke(flat(poly((x, 166), (x + (x - 256) * 0.05, 312), closed=False), D), wood.dark, 4.5, o=50)
    for s in (-1, 1):
        x = 256 + s * 103
        h.stroke(flat(spline((x, 288), (x - s * 9, 256), (x, 220), closed=False), D), "#65402a", 6)
        for j in range(3):
            h.fill(flat(leaf(x - s * 4, 280 - 18 * j, 44 * (-1) ** j, 24, 12), D + 2), "#a7c753")
        h.stroke(flat(star(x, 210, 21, 11, 6, round_out=4), D + 3), wood.dark, 7, o=60)
        h.fill(flat(star(x, 210, 21, 11, 6, round_out=4), D + 6), "#fff4cd")
        h.fill(flat(ell(x, 210, 9), D + 8), "#ff493c")
    # The doorway: a dark room behind the front.
    arch = join(arc(256, 126, 38, 38, 180, 360, 5), poly((294, 170), (218, 170), closed=False))
    gate = flat(arch, D)
    h.paint(gate, (roof.dark, 100, 13), "#160903")
    room = t.layer("room", root).clip(gate)
    room.fill(flat(arch.move(0, 4), -D + 20), lin((220, 90), (290, 170), "#2a1208", "#4a2812", "#7a4420"))

    # ---- the dial: a thick gold plate, the hours, the hands above it
    dial = t.layer("dial", root)
    c = (256, 249)
    for z in (D + 2, D + 9, D + 16):
        dial.stroke(flat(ell(*c, 66), z), GOLD.dark, 15)
    dial.fill([flat(ell(*c, 66), z) for z in (D + 2, D + 9)], lin((186, 200), (326, 300), GOLD.lo, "#8f4706"))
    rim = flat(ell(*c, 66), D + 16)
    dial.paint(rim, lin((190, 190), (322, 306), *GOLD.fill), (GOLD.hi, 90, 3.5))
    dial.paint(flat(ell(*c, 52), D + 14), lin((210, 200), (300, 300), "#fffdf4", "#fbeccb", "#e6c893"), (GOLD.dark, 100, 5))
    marks = [[], []]
    for i in range(12):
        big = i % 3 == 0
        marks[big].append(flat(poly((c[0] + (35 if big else 41) * sin(30 * i), c[1] - (35 if big else 41) * cos(30 * i)), (c[0] + 45 * sin(30 * i), c[1] - 45 * cos(30 * i)), closed=False), D + 14))
    dial.stroke(marks[0], "#5a2c10", 4)
    dial.stroke(marks[1], "#5a2c10", 7)
    minute = come(t, (0, -330), (14, -330, "io"), (noon - 8, 4), (noon, 0), (END, 0))
    hour = come(t, (0, -27.5), (14, -27.5, "io"), (noon - 8, 0.4), (noon, 0), (END, 0))
    hk = Glide([*keys, *range(14, noon, 4)], yaw, 40) if t.enters else keys
    for turn_, long, w, z in ((hour, 28, 9, D + 18), (minute, 44, 6.5, D + 23)):
        hand = [poly((c[0] - 1.6, c[1] + 9), (c[0] + 1.6, c[1] + 9), (c[0] + 2.4, c[1] - long + 6), (c[0] + w, c[1] - long + 7), (c[0], c[1] - long - 10), (c[0] - w, c[1] - long + 7), (c[0] - 2.4, c[1] - long + 6))]

        def now(f, p=hand[0], turn_=turn_, z=z):
            return p.rot(turn_(f), c).map(lambda x, y, v=view(f): v.at(x - O[0], y - O[1], z))
        m = Morph(now, hk)
        dial.paint(m, ("#2a1208", 100, 4), "#4a2210")
    dial.fill(flat(ell(*c, 8), D + 24), "#2a1208")
    dial.fill(flat(ell(c[0] - 2, c[1] - 2, 3), D + 25), GOLD.hi)

    # ---- the sill and the two slopes of the roof, thick boards that stand out
    s_ = t.layer("sill", root)
    solid_(s_, box(92, 326, -D - 10, 420, 350, D + 14), roof, edge=3.5, gain=1.2, level=0.52)
    rf = t.layer("roof", root)
    for s in (-1, 1):
        def side(x):
            return 256 + s * (x - 256)
        slab = [(side(256), 20), (side(434), 166), (side(411), 194), (side(256), 67)]
        solid_(rf, extrude(slab, -D - 14, D + 30), roof, edge=3.5, gain=1.2, level=0.52)
        for k in (0.24, 0.46, 0.68, 0.88):
            x, y = 256 + s * 166 * k, 42 + 137 * k
            rf.stroke(flat(poly((x + s * 9, y - 18), (x - s * 9, y + 14), closed=False), D + 30), roof.dark, 4.5, o=65)
        top = (lambda f, s=s: view(f).turn(s * 146, -178, 0)[2] > 0)
        for k in (0.33, 0.66):
            x, y = 256 + s * 178 * k, 20 + 146 * k
            rf.stroke(Morph(frozen(lambda f, x=x, y=y: poly(at(f, x, y, D + 30), at(f, x, y, -D - 14), closed=False), top), keys), roof.dark, 4, o=B(lambda f, top=top: 55 if top(f) else 0, 1))
    # Holly on the ridge.
    shake = come(t, (0, 0), (8, 12), (30, -14), (48, 9), (out + 6, -8), (out + 16, 7), (out + 28, -3), (out + 42, 0), (END, 0))
    top_ = (lambda f: at(f, 256, 46, D + 38))
    gr = t.layer("holly", root, d=B(lambda f: tuple(a - b for a, b in zip(top_(f), (256, 46))), keys))
    for s in (-1, 1):
        for j, (a, x, y) in enumerate(((s * 64, 256 + s * 22, 48), (s * 108, 256 + s * 20, 62))):
            lf = gr.group(pivot=(x, y), r=B(add(lambda f, j=j, s=s: shake(f) * (0.8 + 0.4 * j), t.live(sway(2.6, 1, 0.2 * j + 0.1 * s))), 4))
            q = leaf(x, y, a, 62, 37)
            part(lf, q, leafy, w=5, edge=4, skirt=13)
            m0, m1 = q.pts[0][:2], q.pts[1][:2]
            lf.stroke(poly((lerp(m0[0], m1[0], 0.15), lerp(m0[1], m1[1], 0.15)), (lerp(m0[0], m1[0], 0.8), lerp(m0[1], m1[1], 0.8)), closed=False), leafy.dark, 4, o=70)
    for x, y in ((245, 40), (268, 42), (256, 58)):
        part(gr, ell(x, y, 12), enamel("#e8313d"), w=4, edge=0.1, hi=0, lo=0, skirt=11)
        gr.fill(ell(x - 4, y - 4, 3.4), "#ffffff", o=85)

    # ---- the doors, on hinges
    swing_ = come(t, (0, 0), (out - 6, 0, "out"), (out + 6, 138), (out + 16, 106), (out + 26, 122), (out + 38, 116), (END, 116))
    dk = Glide([*keys, *range(out - 6, out + 28, 4)], yaw, 40) if t.enters else keys
    for s in (-1, 1):
        d_ = t.layer("door", root)
        half = join(arc(256, 126, 38, 38, 270, 360, 3), poly((294, 170), (256, 170), closed=False))
        half = half if s > 0 else half.mirror(256)

        def now(f, half=half, s=s):
            q = swing_(f)
            return half.map(lambda x, y, v=view(f): v.at(s * (38 - (38 - s * (x - 256)) * cos(q)), y - O[1], D + 2 + (38 - s * (x - 256)) * sin(q)))
        m = Morph(now, dk)
        d_.paint(m, (roof.dark, 100, 12), "#8f4d26", ("#d99a66", 80, 3))

    # ---- the bird on its perch
    ahead = come(t, (0, 0.0), (out + 2, 0.0, "out"), (out + 14, 1.16), (out + 24, 0.93), (out + 34, 1), (END, 1))
    ready = B(lambda f: 100 if f >= out else 0, 1) if t.enters else 100
    Z = (lambda f: -20 + (D + 58) * ahead(f))
    pk = late(Glide([*keys, *range(out, out + 36, 5)], yaw, 40), out) if t.enters else keys
    perch = t.layer("perch", root, o=ready)
    plank = Morph(lambda f: poly(at(f, 240, 172, D), at(f, 272, 172, D), at(f, 272, 172, max(Z(f) + 24, D + 1)), at(f, 240, 172, max(Z(f) + 24, D + 1))), pk)
    edge = Morph(lambda f: poly(at(f, 240, 172, max(Z(f) + 24, D + 1)), at(f, 272, 172, max(Z(f) + 24, D + 1)), at(f, 272, 181, max(Z(f) + 24, D + 1)), at(f, 240, 181, max(Z(f) + 24, D + 1))), pk)
    perch.stroke([plank, edge], roof.dark, 11)
    perch.fill(plank, "#c98a4e")
    perch.fill(edge, "#8f4d26")
    cry = (lambda f: max((during(f, a, a + 12, 4) for a in call))) if t.enters else (lambda f: during(f, 112, 124, 4))
    glance = add(come(t, (0, 0), (120, 0), (128, 20), (140, 20), (150, 0), (END, 0)), t.live(keyed((0, 0), (28, 0), (38, -30), (62, -30), (74, 26), (98, 26), (108, 0), (END, 0))))
    bob = add(come(t, (0, 0), (END, 0)), t.live(sway(0.03, 3)))
    hop = (lambda f: -5 * cry(f))
    bird = pose(t, "cuckoo", root, (256, 180), d=lambda f: (at(f, 256, 172, Z(f))[0] - 256, at(f, 256, 172, Z(f))[1] - 176 + hop(f)), squash=lambda f: bob(f) - 0.05 * cry(f) + (0.10 * settle(f, out + 14, 1, 14, 0.12) * smooth((f - out - 10) / 4) if t.enters else 0),
                r=lambda f: 0.12 * glance(f) - 0.7 * rock(f), k=lambda f: 0.80 + 0.13 * ahead(f), step=3)
    b = t.layer("bird", bird, o=ready)
    b.tr["pivot"] = (0, 0)
    head = (lambda f: glance(f) + 0.7 * yaw(f))
    turn_k = 3 if t.enters else Glide([*swing(), 28, 38, 62, 74, 98, 108], yaw)
    for a in (-30, 30, 0):
        part(b, leaf(256, 102, a, 27, 12), blue, w=3, edge=0.1, hi=0, lo=0, skirt=11)
    flap = (lambda f: 34 * cry(f) * (0.8 + 0.4 * math.sin(f * 0.9)) + (26 * during(f, out + 2, out + 22, 6) if t.enters else 0))
    for s in (-1, 1):
        w_ = b.group(pivot=(256 + s * 36, 134), r=B(lambda f, s=s: s * (-6 - flap(f)), 3))
        part(w_, spline((256 + s * 32, 122), (256 + s * 62, 136), (256 + s * 68, 162, 0), (256 + s * 40, 162)), blue, w=5, edge=4, skirt=12)
    bd = spline((256, 92), (292, 106), (300, 140), (284, 170), (256, 180), (228, 170), (212, 140), (220, 106))
    part(b, bd, blue, w=6, edge=6)
    turned = (lambda k: B(lambda f: (k * sin(head(f)), 0), turn_k))
    b.group(d=turned(20)).fill(spline((256, 136), (280, 144), (275, 167), (256, 173), (237, 167), (232, 144)), "#fff3d6")
    eyes = b.group(d=turned(30))
    for s in (-1, 1):
        eye(eyes, 256 + s * 18, 121, 9.5, blinks(*((out + 44, 158) if t.enters else (18, 86, 150))))
    amber = enamel("#ffa21f")
    mouth = b.group(d=turned(40))
    jaw = mouth.group(pivot=(256, 136), d=B(lambda f: (0, 13 * cry(f)), 2), s=B(lambda f: (100, 100 + 20 * cry(f)), 2))
    part(jaw, poly((247, 138), (265, 138), (256, 150), r=2), amber, w=4, edge=0.1, hi=0, lo=0, skirt=10)
    throat = mouth.group(pivot=(256, 137), s=B(lambda f: (100 * min(1, 3 * cry(f)), 100 * cry(f)), 2))
    throat.stroke(ell(256, 145, 9, 11), "#7a1020", 7)
    throat.fill(ell(256, 145, 9, 11), "#ff5a6a")
    beak = mouth.group(pivot=(256, 130), d=B(lambda f: (0, -2.5 * cry(f)), 2))
    part(beak, poly((243, 131), (269, 131), (256, 149), r=2.5), amber, w=4, edge=0.1, hi=0, lo=0, skirt=11)

    def note(g):
        p = [ell(-7, 14, 11, 8, -20), poly((2, 13), (2, -19), (17, -14), (17, -6), (6, -10), (6, 13), r=1)]
        g.stroke(p, "#5a2c08", 12)
        g.fill(p, "#ffe08a")
    for pts, t0 in ((((176, 150), (128, 124), (92, 96), (66, 58)), call[0] + 4), (((336, 148), (386, 122), (420, 92), (450, 56)), call[1] + 4)) if t.enters else ((((336, 148), (386, 122), (420, 92), (450, 56)), 116),):
        mote(t, list(pts), t0, t0 + 50, parent=root, shape=note)
    if t.enters:
        spark(t, 212, 208, noon - 4, 42, parent=root, dur=36)
    else:
        spark(t, 212, 208, 46, 36, parent=root, dur=40)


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
