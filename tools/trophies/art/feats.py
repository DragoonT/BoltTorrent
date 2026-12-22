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


def iced(s, y, r, n, deep, lo, hi):
    """The icing on a round cake: its far edge, and the near one that runs down the side in `n` drops all the
    way round, which go with the cake as it turns. deep(i): how far down the i-th place is (odd: a drop);
    lo, hi: between which angles it turns."""
    gap = 180 / n
    places = range(math.floor((-90 - hi) / gap), math.ceil((90 - lo) / gap) + 1)

    def low(az):
        i = math.floor(az / gap)
        return lerp(deep(i), deep(i + 1), smooth(az / gap - i))

    def now(f):
        yaw = s.yaw(f)
        near = []
        for i in reversed(places):
            a = clamp(i * gap + yaw, -90, 90)
            near.append((s.cx + r * sin(a), y + r * cos(a) * sin(PITCH) + low(a - yaw)))
        return join(arc(s.cx, y, r, r * sin(PITCH), 180, 360, 6), spline(*near, closed=False, k=0.62))
    return s.morph(now)


@trophy("anniversary", fit=(1.0, (256, 494)), acts=True)
def cake(t):
    """A year old: the tiers drop one on another, the cherries after them, and the candles are lit, the star the last."""
    pink = enamel("#ff7fae")
    cream_ = Mat(["#a8744a", "#c99867", "#a8744a"], ["#fffdf6", "#ffeed2", "#f0cfa0"], "#ffffff", "#d9a96a")
    choco = Mat(["#5a2614", "#8a4a2c", "#5a2614"], ["#b8683c", "#96502c", "#6e341c"], "#e8a470", "#4a1c0e")
    # Each tier: top, foot, radius, sponge, icing, how many drops run down all round, how long the longest is.
    tiers = [(350, 436, 176, cream_, pink, 17, 30), (270, 350, 127, choco, cream_, 13, 28), (198, 270, 84, cream_, pink, 10, 24)]
    born, down, lit = (2, 17, 32), (21, 36, 51), (76, 84, 96)
    calm_ = t.live(sway(13))
    yaws = [add(come(t, (0, w), (b, w, "go"), (d + 14, 0), (END, 0)), calm_) for w, b, d in zip((-70, 70, -80), born, down)]
    up = [come(t, (0, h), (b, h), (b + 7, h * 1.06, "in"), (d, 0), (END, 0)) for h, b, d in zip((104, 104, 92), born, down)]
    grown = [come(t, (0, 0.0), (b, 0.0, "out"), (b + 12, 1), (END, 1)) for b in born]

    def press(j, f):
        """How flat a tier is: as it lands, and as the next one comes down on it."""
        if not t.enters:
            return 0.0
        v = 0.0
        for k in range(j, 3):
            v += (0.075, 0.04, 0.025)[k - j] * settle(f, down[k], 1, 17, 0.12) * smooth((f - down[k]) / 3)
        return v + 0.02 * settle(f, lit[2], 1, 17, 0.12) * smooth((f - lit[2]) / 3)

    def foot(j, f):
        """How far the foot of a tier is above its place."""
        return 0.0 if j < 0 else up[j](f) + (rise(j - 1, f) if f >= down[j] else 0.0)

    def rise(j, f):
        return 0.0 if j < 0 else foot(j, f) + (tiers[j][1] - tiers[j][0]) * (1 / (1 + press(j, f)) - 1)
    shadow_of(t, 474, 226)
    root = t.null("party", pivot=(256, 490))
    size = come(t, (0, 0.0, "out"), (13, 1.05), (20, 1), (END, 1))
    plate = t.layer("plate", root, pivot=(256, 452), s=B(lambda f: (100 * size(f), 100 * size(f) * (1 - 0.5 * press(0, f))), 2))
    plinth(plate, 256, 444, 420, 9, SILVER, k=sin(PITCH), r=-22)
    plate.stroke(ell(256, 444, 191, 38), SILVER.fill[0], 4, o=70)
    if t.enters:
        burst(t, root, (256, 170), 7, lit[2] + 1, confetti(w=22, h=14), power=205, up=0.75, spread_=200, dur=52, seed=7, stagger=0.4, flip=True)

    solids, layers, nulls = [], [], []

    def tier(j):
        y0, y1, r, mat, ice_m, drops_, long_ = tiers[j]
        null = pose(t, "tier", root, pivot=(256, y1), d=lambda f: (0, -foot(j, f)), k=grown[j], squash=lambda f: press(j, f),
                    r=(lambda f: (1.6, -1.8, 2.2)[j] * settle(f, down[j], 1, 26, 0.09) * smooth((f - down[j]) / 4)) if t.enters else None)
        s = Turned(yaws[j], step=late(grid(t, yaws[j]), born[j], down[j] + 14, 4) if t.enters else swing())
        solids.append(s)
        nulls.append(null)
        l = t.layer("cake", null, ip=born[j] if t.enters else 0)
        layers.append(l)
        ry, other = r * sin(PITCH), choco if mat is cream_ else cream_
        if j:
            # What it stands on is in its shade.
            l.fill(ell(256, y1 + 3, r + 13, ry + 7), tiers[j - 1][4].dark, o=B(lambda f: 40 * clamp(1 - foot(j, f) / 12), 2))
        if not j:
            pearls(l, s, False)
        side = lathe(256, [(r, y0, 0), (r, y1, 0)], sin(PITCH))
        l.paint(side, (mat.dark, 100, 16), lin((256 - r, 0), (256 + r, 0), mix(mat.fill[0], mat.lo, 0.45), mat.fill[0], mat.hi, mat.fill[0], mat.fill[1], mat.fill[2], mix(mat.fill[2], mat.lo, 0.55)))
        band = arc(256, (y0 + y1) / 2 + 13, r, ry, 2, 178, 8)
        l.paint(band, (other.dark, 85, 16), (lin((256 - r, 0), (256 + r, 0), other.fill[1], other.hi, other.fill[0], other.fill[1], other.fill[2]), 100, 8.5))
        turns = [yaws[j](f) for f in range(END + 1)]
        ice = iced(s, y0, r * 1.01, drops_, lambda i: long_ * (1 + 0.36 * math.sin(i * 2.1 + j)) if i % 2 else 9, min(turns), max(turns))
        l.paint(ice, (ice_m.dark, 100, 14), lin((256 - r, y0 - ry), (256 + r, y0 + 40), *ice_m.fill))
        l.fill(ell(256, y0, r * 0.93, ry * 0.86), lin((256 - r, y0 - ry), (256 + r, y0 + ry), ice_m.hi, ice_m.fill[0], ice_m.fill[1]), o=75)
        l.stroke(arc(256, y0, r * 0.94, ry * 0.9, 150, 250, 4), "#ffffff", 5, o=85)
        # Hundreds and thousands on the ledge.
        for i in range((17, 13, 0)[j]):
            az, R = 360 * i / (17, 13)[j] + 7 * math.sin(i * 3.7), (tiers[j + 1][2] + r) / 2 + 5 + 9 * math.sin(i * 2.3)

            def at(f, az=az, R=R):
                x, y, _ = s.at(f, R, y0, az)
                return x, y
            if all(cos(az + v) < -0.15 for v in (turns[-1] - 13, turns[-1] + 13)):
                continue        # behind the next tier
            l.group(d=B(at, s.step)).stroke(poly((-5, -2), (5, 2), closed=False).rot(i * 50, (0, 0)), ("#2f8cff", "#ffb000", "#34c77b", "#ff4d63", "#ffffff")[i % 5], 6.5)
        return l

    def pearls(l, s, near):
        for az in sorted((360 * (i + 0.5) / 22 for i in range(22)), key=cos):
            shows = B(lambda f, az=az: 100 if (cos(az + s.yaw(f)) > 0) == near else 0, 1)
            if not any(shows.fn(f) for f in range(END + 1)) or (not near and all(cos(az + s.yaw(f)) < -0.35 for f in range(60, END + 1))):
                continue
            g = l.group(d=B(lambda f, az=az: s.at(f, 176 + 12, 436 - 9, az)[:2], s.step), o=shows)
            q = ell(0, 0, 14, 13)
            g.stroke(q, pink.dark, 11)
            g.fill(q, rad((-4, -4), 19, (0, "#ffffff"), (0.4, "#ffc1da"), (1, "#f2689c")))
    bottom = tier(0)
    pearls(bottom, solids[0], True)
    tier(1)
    tier(2)

    # The candles stand on the top tier and go wherever it goes.
    s = solids[2]

    def alight(i):
        a = lit[i]
        return come(t, (0, 0.0), (a, 0.0, "out"), (a + 7, 1.42 if i < 2 else 1.6), (a + 16, 0.88), (a + 25, 1.05), (a + 34, 1), (END, 1))
    for i, (x, z, h) in enumerate(((-49, -8, 50), (49, -8, 50), (0, 24, 0))):
        y1 = 198 + z * sin(PITCH)
        off = (lambda f, x=x, y1=y1, z=z: (s.xyz(f, x, 198, z)[0] - 256 - x, s.xyz(f, x, 198, z)[1] - y1))
        l = t.layer("candle", nulls[2], d=B(off, s.step), ip=born[2] if t.enters else 0)
        X = 256 + x
        l.fill(ell(X + 3, y1 + 2, 17, 5), pink.dark, o=45)
        if i < 2:
            c0, c1 = (("#49b4ff", "#1f6fd8"), ("#7ddb5a", "#2f9e3f"))[i]
            wick = y1 - h
            l.stroke(poly((X, wick), (X, wick - 9), closed=False), "#3a1d10", 6)
            p = lathe(X, [(11, wick, 0), (11, y1, 0)], 0.22)
            l.paint(p, (tone(c1, -0.2), 100, 14), lin((X - 11, 0), (X + 11, 0), c0, "#ffffff", c0, c1))
            for q in (15, 33):
                l.stroke(spline((X - 10, wick + q + 6), (X, wick + q + 3), (X + 10, wick + q - 5), closed=False), "#ffffff", 5, o=90)
            l.fill(ell(X, wick, 9, 2.2), "#ffffff", o=70)
            wide, tall = 30, 52
        else:
            # A star, not the number one: the day comes round every year.
            stick = lathe(X, [(7, y1 - 34, 0), (7, y1, 0)], 0.22)
            wick = y1 - 82
            l.paint(stick, ("#a8560a", 100, 14), lin((X - 7, 0), (X + 7, 0), "#ffe27a", "#ffffff", "#ffb52e"))
            l.stroke(poly((X, wick + 6), (X, wick - 9), closed=False), "#3a1d10", 7)
            mat = Mat(["#a8560a", "#d9851a", "#a8560a"], ["#fff7c2", "#ffd23f", "#ffa91f", "#f08a1c"], "#ffffff", "#b8620c", ["#f0a020", "#c86a10"])
            view = (lambda f: View(s.yaw(f), PITCH, c=(X, y1 - 49)))
            one = star(0, 0, 36, 19, 5, round_out=7, round_in=3)
            lay = slab3(l, one, 13, view, mat, w=15, step=s.step)
            l.paint(lay(one)[0], lin((X - 24, y1 - 80), (X + 24, y1 - 20), *mat.fill), ("#fff3b0", 80, 2.4))
            l.stroke(lay(poly((-20, -5), (-7, -8), (-2, -20), closed=False)), "#ffffff", 5, o=90)
            wide, tall = 36, 62
        up_ = alight(i)
        fl = t.layer("flame", nulls[2], pivot=(X, wick - 3), d=B(off, s.step), ip=lit[i] if t.enters else 0,
                     s=B(lambda f, a=up_: (100 * max(a(f), 0) ** 0.6, 100 * max(a(f), 0)), 2))
        flame(fl, X, wick - 2, wide, tall, seed=0.2 + i * 0.31, line=6, cycles=2, step=[lit[i], *range(lit[i] + 5, END, 7)] if t.enters else 7)
        if t.enters:
            spark(t, X, wick - 18, lit[i] - 2, 44 if i > 1 else 36, 24, parent=nulls[2])

    # A cherry on either side of the lowest ledge, always before the tier behind it.
    s = solids[0]
    for side, land in ((-1, 60), (1, 67)):
        az = 66 * side
        fall = come(t, (0, -150), (land - 16, -150, "in"), (land, 0, "out"), (land + 7, -17, "in"), (land + 14, 0), (END, 0))
        big = come(t, (0, 0.0), (land - 16, 0.0, "out"), (land - 5, 1), (END, 1))
        flat = (lambda f, land=land: 0.12 * settle(f, land, 1, 12, 0.16) * smooth((f - land) / 2) if t.enters else 0.0)
        berry = t.layer("cherry", nulls[0], pivot=(0, 18), d=B(lambda f, az=az, fall=fall: (s.at(f, 151, 331, az)[0], s.at(f, 151, 331, az)[1] + fall(f)), s.step if not t.enters else 2),
                        s=B(lambda f, big=big, flat=flat: (100 * big(f) * (1 + flat(f)), 100 * big(f) / (1 + flat(f))), 2), ip=land - 16 if t.enters else 0)
        berry.fill(ell(3, 22, 25, 8), pink.dark, o=B(lambda f, fall=fall: 45 * clamp(1 + fall(f) / 12), 2))
        nod = (lambda f, land=land, side=side: 14 * settle(f, land, 1, 26, 0.07) * smooth((f - land) / 4) if t.enters else 0.0)
        stem = berry.group(pivot=(0, -16), r=B(add(nod, t.live(sway(2.5, 2, 0.1 * side))), 3))
        stalk = spline((0, -12), (4 * side, -36), (15 * side, -52), closed=False)
        stem.stroke(stalk, "#2f5a1c", 11)
        stem.stroke(stalk, "#6cab35", 5)
        lf = stem.group(pivot=(4 * side, -36), s=B(lambda f, az=az: (100 * sin(az + s.yaw(f)) / sin(az), 100), s.step))
        blade = leaf(6, -38, 62, 42, 19)
        part(lf, blade if side > 0 else blade.mirror(0), enamel("#6dbf32"), w=4, edge=2, skirt=11)
        part(berry, ell(0, 0, 24, 23), enamel("#ec1949"), w=5, edge=4, skirt=12)
        berry.fill(ell(-8, -9, 7, 4, -26), "#fff0cf")
    if t.enters:
        spark(t, 150, 366, 118, 34, parent=nulls[0], dur=36)
    else:
        spark(t, 112, 320, 26, 34, parent=nulls[0], dur=40)
        spark(t, 270, 140, 82, 32, parent=nulls[2], dur=40)
        spark(t, 398, 446, 132, 34, parent=root, dur=40)
