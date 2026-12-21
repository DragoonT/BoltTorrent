"""The last steps of the ladders: 100 TB given, 1000 downloads, 10 TB taken."""
from art import trophy
from art.beasts import blinks, part, sway
from art.intake import Magnet, Stand, cube
from acting import *  # noqa: F403

@trophy("up_100t")
def galaxy(t):
    """Beyond the balloon, the rocket and the planet: a whole galaxy, turning."""
    c = (256, 256)
    far = t.layer("halo", pivot=c, s=B(lambda f: (100 + sway(4, 2)(f),) * 2, 6))
    glow(far, c, 254, "#8a5bff", 0.5)
    tilt = t.null("tilt", pivot=c, r=B(lambda f: -22 + 3 * math.sin(TAU * f / END), 6), d=B(lambda f: (0, -6 * math.sin(TAU * f / END)), 6))
    # Two distant shooting stars cross the space above and below the rotating disc.
    for start, x, y in ((4, 366, 37), (78, 427, 328)):
        tail = t.layer("comet", ip=start, op=start + 50, pivot=(0, 0),
                       d=K((start, (x, y), "soft"), (start + 50, (x - 254, y + 128))),
                       s=K((start, (0, 0), "out"), (start + 14, (100, 100)), (start + 50, (0, 0))))
        tail.fill(poly((0, -6), (86, -43), (2, 6)), lin((0, 0), (86, -43), (0, "#d2faff", 1), (1, "#64abff", 0)))
        tail.fill(spark_path(21), "#ffffff")
        glow(tail, (0, 0), 30, "#8acfff")
    flat = t.null("flat", tilt, pivot=c, s=(100, 53))
    night = Mat(["#160f45", "#2d2180", "#160f45"], ["#fff0ff", "#b98cff", "#4a5be8"], "#ffffff", "#1c1560")

    def arm(a0, turns, r0, r1, w, n=15):
        """A band wound out of the middle, thickest half way."""
        left, right = [], []
        for i in range(n + 1):
            k = i / n
            a = a0 + TAU * turns * k
            r = r0 + (r1 - r0) * k ** 0.9
            h = w * (0.30 + 0.70 * math.sin(math.pi * min(k * 0.9 + 0.08, 1.0))) * (1 - 0.75 * max(0, k - 0.75) * 4)
            left.append((c[0] + (r + h) * math.cos(a), c[1] + (r + h) * math.sin(a)))
            right.append((c[0] + max(r - h, 4) * math.cos(a), c[1] + max(r - h, 4) * math.sin(a)))
        # The tips are corners. A smooth tangent across the two edges of the
        # spiral flips back over the last segment when it is seen foreshortened.
        return spline((*left[0], 0), *left[1:-1], (*left[-1], 0), (*right[-1], 0),
                      *reversed(right[1:-1]), (*right[0], 0), k=0.43)
    spin_ = K((0, 0, "lin"), (END, 180))
    wide, thin = [arm(math.pi * j, 0.92, 30, 224, 31) for j in (0, 1)], [arm(math.pi * j + 1.45, 0.72, 40, 196, 13) for j in (0, 1)]
    for k in (12, 6):
        d_ = t.layer("thick", flat, pivot=c, r=spin_, d=(0, k * 2))
        d_.stroke(wide, night.dark, 12)
        d_.fill(wide, "#2d2180")
    dk = t.layer("arms", flat, pivot=c, r=spin_)
    dk.stroke(thin, night.dark, 10)
    dk.fill(thin, rad(c, 220, (0, "#ffe9ff"), (0.4, "#ff8fd0"), (1, "#7a3fe0")))
    dk.stroke(wide, night.dark, 12)
    dk.fill(wide, rad(c, 236, (0, "#fffbe0"), (0.22, "#ffd0f0"), (0.45, "#c58bff"), (0.72, "#6a6bff"), (1, "#35c4ff")))
    for j in (0, 1):
        ridge = arm(math.pi * j + 0.06, 0.84, 44, 210, 7)
        dk.fill(ridge, "#ffffff", o=55)
    for i in range(34):
        # Stars sown along the arms, the same on both.
        k = 0.12 + 0.86 * ((i * 0.618) % 1)
        a = TAU * 0.92 * k + 0.16 * math.sin(i * 3.1)
        r = 30 + 194 * k ** 0.9 + 13 * math.cos(i * 2.3)
        q = 2.6 + (i * 7) % 4
        for j in (0, 1):
            dk.fill(ell(c[0] + r * math.cos(a + math.pi * j), c[1] + r * math.sin(a + math.pi * j), q, q * 1.5), ("#ffffff", "#fff3a0", "#bff3ff")[i % 3], o=95)
    core = t.layer("core", tilt, pivot=c, s=B(lambda f: (100 + sway(4, 3)(f),) * 2, 5))
    glow(core, c, 122, "#ffe08a", 0.95)
    ball = ell(*c, 56, 45)
    core.stroke(ball, "#8a4a08", 14)
    core.fill(ball, rad((240, 240), 74, (0, "#ffffff"), (0.35, "#fff6b8"), (0.7, "#ffcf52"), (1, "#f0971c")))
    core.fill(ell(236, 236, 18, 10, -20), "#ffffff", o=90)

    def worlds(name, front):
        """Three small worlds keep their own orbit."""
        for i, (r, q, m, n) in enumerate(((214, 17, GOLD, 1), (236, 13, enamel("#34c77b"), 1), (168, 10, enamel("#ff5a6b"), 2))):
            def ang(f, i=i, n=n):
                return math.radians((130 * i + 20 + 360 * n * f / END) % 360)
            l = t.layer(name, tilt, pivot=(0, 0), d=B(lambda f, ang=ang, r=r: (c[0] + r * math.cos(ang(f)), c[1] + r * 0.46 * math.sin(ang(f))), 3),
                        o=B(lambda f, ang=ang: 100 if (math.sin(ang(f)) > 0) == front else 0, 1), s=B(lambda f, ang=ang: (100 + 22 * math.sin(ang(f)),) * 2, 4))
            p = ell(0, 0, q)
            l.stroke(p, m.dark, 12)
            l.fill(p, rad((-q * 0.35, -q * 0.4), q * 1.7, (0, "#ffffff"), (0.35, m.fill[0]), (1, m.lo)))
            if i == 0:
                l.stroke(ell(0, 0, q * 1.7, q * 0.5, -18), GOLD.dark, 8)
                l.stroke(ell(0, 0, q * 1.7, q * 0.5, -18), "#ffe68c", 3.4)
    worlds("world front", True)
    worlds("world back", False)
    # Keep the far halves behind the spiral regardless of the scenery layers.
    for _ in range(3):
        t.layers.insert(t.layers.index(flat), t.layers.pop())
    for x, y, t0, s in ((96, 118, 4, 40), (410, 108, 40, 34), (430, 372, 84, 42), (126, 402, 112, 34), (250, 238, 134, 50), (330, 60, 70, 26)):
        spark(t, x, y, t0, s, tint="#c9b4ff")


@trophy("downloads_1000", fit=(0.96, (256, 486)))
def great_magnet(t):
    """A ruby hangs between golden poles with a ring of cubes round it. The ring runs faster and faster, is swallowed by
    the stone, and bursts out of it again so hard that it swings like a hoop."""
    shut, out = 66, 77
    red = enamel("#e0222f")
    c = (CX, 158)
    tilt = keyed((0, 0), (10, 0), (30, -3), (46, 3), (58, -2), (shut, 0), (out, 0, "out"), (out + 7, 9), (out + 18, -8), (out + 30, 5), (out + 42, -3), (out + 54, 1), (out + 66, 0), (END, 0))
    squash = keyed((0, 0), (12, 0), (40, 0.03), (shut - 8, -0.05), (shut, 0.03), (out - 1, 0.13, "out"), (out + 6, -0.11), (out + 17, 0.09), (out + 28, -0.04), (out + 40, 0.02), (out + 52, 0), (END, 0))
    give = keyed((0, 0), (12, 0), (44, -8), (shut - 2, -20), (shut + 4, -25), (out, -26, "out"), (out + 7, 34), (out + 18, -11), (out + 29, 9), (out + 40, -4), (out + 52, 0), (END, 0))
    tense = (lambda f: during(f, 40, out, 16) * (1 if f < out else 0))
    shadow_of(t, 486, 140)
    st = Stand(t, lambda f: tilt(f) + 0.9 * tense(f) * math.sin(f * 1.1), squash, cy=320)

    # ---- how the ring runs: slow, faster and faster, and slow again. All its turns together are two.
    drift, n = 0.9, 6
    rush = keyed((0, 0), (8, 0), (shut, 1), (out + 6, 0.92, "go"), (150, 0), (END, 0))
    total, way = 0.0, []
    for f in range(END + 1):
        way.append(total)
        total += rush(f + 0.5)
    speed = (720 - drift * END) / way[-1]

    def turn(f):
        i = min(int(f), END - 1)
        return drift * f + speed * lerp(way[i], way[i + 1], f - i)
    size = keyed((0, 1), (8, 1), (24, 1.05), (54, 0.86, "in"), (shut, 0.04), (out, 0.04, "out"), (out + 9, 1.05), (out + 20, 0.94), (out + 31, 1.03), (out + 42, 1), (END, 1))
    roll = keyed((0, 0), (14, 0), (36, -4), (shut, 0), (out, 0, "out"), (out + 9, 13), (out + 22, -11), (out + 36, 8), (out + 50, -5), (out + 64, 2), (out + 76, 0), (END, 0))
    flat = keyed((0, 46), (14, 46), (shut, 52), (out, 60, "out"), (out + 9, 30), (out + 22, 62), (out + 36, 38), (out + 50, 50), (out + 64, 46), (END, 46))

    def place(f, i):
        a = math.radians(turn(f) + 360 / n * i + 15)
        x, y, q = 201 * size(f) * math.cos(a), flat(f) * size(f) * math.sin(a), math.radians(roll(f))
        return c[0] + x * math.cos(q) - y * math.sin(q), c[1] + x * math.sin(q) + y * math.cos(q), math.sin(a)
    mats = [enamel(("#2f8cff", "#2fc98a")[i % 2]) for i in range(n)]

    seats = [t.null("seat", st.root, pivot=(0, 0), d=B(lambda f, i=i: place(f, i)[:2], 2),
                    s=B(lambda f, i=i: (100 * (0.93 + 0.20 * place(f, i)[2]) * (0.45 + 0.55 * min(1, size(f))),) * 2, 3),
                    r=B(lambda f, i=i: 10 * math.sin(TAU * 2 * f / END + i * 1.7) + roll(f), 6)) for i in range(n)]

    def ring_of(name, front):
        for i, m in enumerate(mats):
            show = B(lambda f, i=i: 100 if (place(f, i)[2] > 0) == front and not shut <= f < out else 0, 1)
            cube(t.layer(name, seats[i], pivot=(0, 0), o=show), 0, 0, 29, m, w=8)
    halo(t, c, 218, "#ffd24a", 0.55, lambda f: 0.72 + 0.05 * math.sin(TAU * 2 * f / END) - 0.25 * tense(f) + 0.45 * during(f, out, out + 34, 14) * (f >= out), st.root)
    ring_of("ring back", False)

    # ---- the ruby: a turning stone of twelve faces
    ruby = Mat(["#7a0633"] * 3, ["#ff8f92", "#f0123f", "#8e0036"], "#ffd9cf", "#5c0028", None, ["#6d0030", "#a80034", "#dd1040", "#f7304c", "#ff6a68", "#ffc2b4"])
    beat = keyed((0, 1), (10, 1), (46, 0.94), (shut - 6, 0.88, "out"), (shut + 1, 1.36), (shut + 5, 1.2), (out - 1, 1.42, "out"), (out + 6, 0.86), (out + 16, 1.13), (out + 27, 0.96), (out + 38, 1), (END, 1))
    stone = t.layer("ruby", st.root, pivot=c, s=B(lambda f: (100 * (beat(f) + 0.05 * tense(f) * math.sin(f * 1.7)),) * 2, 2), d=B(lambda f: (0, 5 * math.sin(TAU * 2 * f / END)), 4))
    glow(stone, c, 104, "#ff4d63", 0.8)
    belt = [(47 * math.cos(TAU * i / 6), -10, 47 * math.sin(TAU * i / 6)) for i in range(6)]
    faces = []
    for i in range(6):
        a, b = belt[i], belt[(i + 1) % 6]
        table = [(p[0] * 0.55, -44, p[2] * 0.55) for p in (a, b)]
        faces += [[a, b, table[1], table[0]], [b, a, (0, 60, 0)]]
    faces.append([(p[0] * 0.55, -44, p[2] * 0.55) for p in reversed(belt)])
    for f_ in faces:
        q = normal(*f_[:3])
        mid = [sum(p[k] for p in f_) / len(f_) - (0, 4, 0)[k] for k in range(3)]
        if sum(a * b for a, b in zip(q, mid)) < 0:
            f_.reverse()
    solid(stone, faces, lambda f: View(-0.5 * turn(f), -16, c=c, k=1.0), ruby, w=15, edge=3.2, step=4, edge_o=75, gain=1.2)
    lit_ = t.layer("flash", st.root, pivot=c, s=B(lambda f: (100 * beat(f),) * 2, 2), o=B(lambda f: 100 * smooth((f - shut + 8) / 16) * (f < out) + 100 * (f >= out) * (1 - smooth((f - out) / 9)), 1))
    glow(lit_, c, 124, "#ffc355", 0.85)
    glow(lit_, c, 46, "#fff6d8", 0.8)

    # ---- the magnet, its poles held together by the pull and thrown apart by the burst
    def dress(m, l):
        for s in (-1, 1):
            for y in (m.cy - 70, m.cy - 34):
                x, g = m.band(l, s, y)
                p = rrect(x - 47, y - 11, 94, 22, 9)
                g.stroke(p, GOLD.dark, 10)
                g.fill(p, lin((x - 47, y), (x + 47, y), "#b81526", "#ff6a68", "#e0222f", "#7a0f1c"))
                g.stroke(poly((x - 34, y - 4), (x + 4, y - 4), closed=False), "#ffd0c8", 3.6, o=85)
    Magnet(t, GOLD, red, st.root, "1000", give, lambda f: tense(f), r=116, w=84, leg=126, cy=320, dress=dress, plaque="#a81c37", light=((4, 34), (140, 174)))
    ring_of("ring front", True)

    # ---- what the burst throws out besides
    burst(t, st.root, c, 11, out, lambda g, i: (stars(15) if i % 3 else coins(12))(g, i), power=205, up=0.4, spread_=300, dur=46, fall=0.55, seed=6, stagger=0.2)
    for i in range(5):
        a = math.radians(72 * i + 20)
        x, y = c[0] + 128 * math.cos(a), c[1] + 88 * math.sin(a)
        mote(t, [(x, y), (lerp(x, c[0], 0.35), lerp(y, c[1], 0.35) - 12), c], 34 + 5 * i, 58 + 3 * i, 7, ("#ffe27a", "#ffffff")[i % 2], parent=st.root)
    spark(t, 158, 384, 4, 40, dur=30, parent=st.root)
    spark(t, 352, 362, 138, 42, dur=40, parent=st.root)
    spark(t, 276, 122, 150, 34, dur=28, parent=st.root)


@trophy("down_10t", fit=(0.96, (256, 470)))
def dragon(t):
    """It sleeps on everything that was ever downloaded, with one eye open."""
    ground(t, y=480, r=200)
    green, belly = enamel("#17bd93"), enamel("#ffd36b")
    breath = (lambda f: math.sin(TAU * 2 * f / END))
    peek = (lambda f: smooth((f - 74) / 8) * (1 - smooth((f - 128) / 8)))
    halo = t.layer("halo", pivot=(256, 340), s=B(lambda f: (100 + sway(4, 2)(f),) * 2, 6))
    glow(halo, (256, 320), 200, "#ffc93a", 0.45)
    back = t.null("back", pivot=(300, 400), s=B(lambda f: (100 + 1.0 * breath(f), 100 + 2.6 * breath(f)), 4))
    w = t.layer("wing", back, pivot=(318, 230), r=B(lambda f: 5 * breath(f) + ring(f, 76, 17, 43, 0.052) * smooth((180 - f)/28), 3))
    web = enamel("#f0803c")
    sail = spline((300, 250, 0), (296, 150), (322, 60, 0), (372, 96), (430, 96, 0), (428, 160), (468, 196, 0), (430, 236), (440, 290, 0), (370, 280))
    part(w, sail, web, w=6, edge=6)
    for e in ((322, 60), (430, 96), (468, 196)):
        bone = spline((312, 246), (lerp(312, e[0], 0.55) - 10, lerp(246, e[1], 0.55) - 4), e, closed=False)
        w.stroke(bone, green.dark, 19)
        w.stroke(bone, green.fill[0], 8)
    b = t.layer("body", back)
    hump = spline((128, 420, 0), (150, 300), (214, 226), (304, 206), (390, 246), (432, 330), (424, 420, 0))
    for i in range(6):
        k = i / 5
        x, y = lerp(196, 420, k), 236 - 46 * math.sin(math.pi * (0.16 + 0.72 * k)) + 44 * max(0, k - 0.6) * 2.4 + 8
        sp = Path([(x - 19, y + 18) * 3, (x + 6, y - 30, x - 8, y - 14, x + 8, y - 10), (x + 21, y + 18) * 3]).rot(lerp(-34, 52, k), (x, y + 10))
        part(b, sp, web, w=5, edge=3, skirt=13)
    part(b, hump, green, w=8, edge=9)
    for x, y, r in ((250, 262, 13), (290, 244, 9), (340, 266, 12), (376, 300, 9), (300, 290, 8), (222, 300, 9)):
        b.fill(ell(x, y, r, r * 0.8), "#1f8a4c", o=70)
        b.stroke(arc(x, y, r, r * 0.8, 200, 320, 3), "#a9f7c4", 3, o=60)
    # The hoard.
    h = t.layer("hoard")
    heap = spline((26, 474, 0), (58, 430), (112, 398), (170, 384), (230, 378), (300, 366), (372, 356), (428, 384), (464, 426), (488, 474, 0), (256, 486))
    h.stroke(heap, GOLD.dark, 16)
    h.fill(heap, lin((60, 370), (440, 480), *GOLD.fill))
    for i in range(30):
        u = (i * 0.618) % 1
        x = 60 + 392 * u
        top_ = 378 + 92 * abs(u - 0.56) ** 1.6 * 1.9
        y = lerp(top_ + 14, 466, ((i * 0.37) % 1) ** 0.9)
        a = (-16, 12, -4, 20, 4)[i % 5]
        c = ell(x, y, 21, 12, a)
        h.stroke(c, GOLD.dark, 8)
        h.fill(c, lin((x - 18, y - 10), (x + 18, y + 10), *GOLD.fill[:6]))
        h.stroke(ell(x, y, 12.5, 6.6, a), GOLD.line[1], 2.6)
    for x, y, s, c_, r in ((324, 366, 27, "#2f8cff", 10), (404, 396, 25, "#ff4d63", -14), (262, 440, 26, "#9a6bff", 16), (444, 446, 22, "#35c9e0", 8), (70, 444, 21, "#ff8ad0", -10)):
        cube(h.group(pivot=(x, y), r=r), x, y, s, enamel(c_), w=8)
    cr = h.group(pivot=(366, 440), r=12)
    crown = poly((330, 452), (324, 410), (346, 428), (366, 402), (386, 428), (408, 410), (402, 452), r=4)
    part(cr, crown, SILVER, w=5, edge=4, skirt=13)
    for x, col in ((346, "#ff3550"), (366, "#2fa8ff"), (386, "#ff3550")):
        cr.fill(ell(x, 440, 5), col)
    # The head lies on its gold; the tail comes round and twitches.
    tl = t.layer("tail")

    def tail(f):
        q = 7 * math.sin(TAU * 2 * f / END + 0.6) + 10 * peek(f) * math.sin(TAU * 4 * f / END)
        return spline((424, 352), (478, 380), (470, 430), (404, 452), (330, 446 + q * 0.4), (292, 420 + q), closed=False)
    m = Morph(tail, 3)
    tl.stroke(m, green.dark, 41)
    tl.stroke(m, lin((300, 350), (470, 450), *green.fill), 25)
    tl.stroke(m.move(-3, -6), green.hi, 4.5, o=70)
    tg = tl.group(d=B(lambda f: tail(f).pts[-1][:2], 3), r=B(lambda f: -38 + 1.3 * (tail(f).pts[-1][1] - 420), 3))
    part(tg, Path([(8, 12) * 3, (-34, 0, -10, 22, -10, -22), (8, -12) * 3]), web, w=5, edge=4, skirt=14)
    hd = t.null("head", pivot=(214, 372), r=B(lambda f: 1.6 * breath(f) - 3.4 * peek(f), 3), d=B(lambda f: (0, -2.4 * breath(f) - 4 * peek(f)), 3))
    ho = t.layer("horns", hd)
    for x0, y0, a in ((226, 262, 34), (194, 250, 18)):
        horn = Path([(x0 - 15, y0) * 3, (x0 + 10, y0 - 78, x0 - 14, y0 - 46, x0 + 8, y0 - 44), (x0 + 17, y0 + 4) * 3]).rot(a, (x0, y0))
        part(ho, horn, belly, w=5, edge=4, skirt=14)
    for k, (x, y, a) in enumerate(((246, 300, 66), (250, 332, 92), (238, 362, 118))):
        part(ho, leaf(x, y, a, 56 - 6 * k, 30), web, w=5, edge=4, skirt=14)
    l = t.layer("head", hd)
    jaw = spline((82, 360), (120, 394), (186, 402), (238, 380), (246, 340), (200, 340), (120, 348))
    part(l, jaw, belly, w=6, edge=5)
    skull = spline((54, 338), (66, 306), (106, 298), (136, 284), (160, 256), (204, 246), (246, 270), (260, 318), (240, 358), (188, 370), (120, 368), (72, 364))
    part(l, skull, green, w=8, edge=8)
    l.stroke(spline((66, 354), (120, 362), (180, 360), (216, 340), closed=False), green.dark, 7)
    for x, y in ((104, 372), (134, 375)):
        l.fill(poly((x - 7, y - 10), (x + 7, y - 10), (x, y + 7), r=1.5), "#ffffff")
        l.stroke(poly((x - 7, y - 10), (x, y + 7), (x + 7, y - 10), closed=False), green.dark, 3)
    l.fill(ell(80, 316, 8, 6, -24), green.dark)
    l.stroke(arc(80, 316, 13, 10, 190, 330, 3), green.hi, 4, o=70)
    l.fill(ell(206, 342, 17, 10), "#ff9d78", o=65)
    for x, y, r in ((222, 276, 7), (236, 300, 6), (214, 298, 5)):
        l.fill(ell(x, y, r, r * 0.8), "#1f8a4c", o=70)
    brow = l.group(pivot=(166, 290), d=B(lambda f: (0, -7 * peek(f)), 3))
    lid = l.group(o=B(lambda f: 100 * (1 - clamp(peek(f) * 8 - 0.4)), 2))
    lid.stroke(arc(168, 300, 22, 13, 8, 172, 4), green.dark, 8)
    op = l.group(pivot=(168, 304), s=B(lambda f: (100, 100 * max(peek(f), 0.02)), 2), o=B(lambda f: 100 * clamp(peek(f) * 8 - 0.2), 2))
    op.fill(ell(168, 304, 25, 23), green.dark)
    op.fill(ell(168, 304, 20, 18), rad((162, 298), 28, (0, "#fffbd0"), (0.5, "#ffd02e"), (1, "#f0860c")))
    op.fill(ell(166, 304, 5.4, 15), "#14101c")
    op.fill(ell(160, 296, 5), "#ffffff")
    brow.stroke(spline((136, 284), (164, 270), (196, 276), closed=False), green.dark, 9)
    paw = t.layer("paw", hd)
    for i, x in enumerate((252, 284, 316)):
        part(paw, spline((x - 17, 392), (x - 10, 364), (x + 12, 364), (x + 20, 392), (x + 2, 404)), green, w=5, edge=4, skirt=13)
        part(paw, Path([(x - 6, 396) * 3, (x - 2, 416, x - 8, 408, x + 4, 410), (x + 10, 396) * 3]), belly, w=3, edge=0.1, hi=0, lo=0, skirt=9)
    # Smoke from its nose, in time with its breath.
    for i in range(4):
        t0 = 5 + i * 37
        sm = t.layer("smoke", pivot=(0, 0), ip=t0, op=min(END, t0 + 60), d=K((t0, (70, 304), "out"), (t0 + 60, (44 + 8 * (i % 2), 204))), s=K((t0, (22, 22), "out"), (t0 + 60, (120, 120))),
                     o=K((t0, 0, "out"), (t0 + 10, 78, "in"), (t0 + 60, 0)), r=K((t0, 0), (t0 + 60, 70)))
        for x, y, r in ((-9, 4, 13), (10, 6, 11), (2, -9, 14)):
            sm.fill(ell(x, y, r), rad((x - 3, y - 4), r * 1.2, (0, "#ffffff", 0.95), (0.6, "#dfe6f4", 0.8), (1, "#b9c4dc", 0.35)))
    spark(t, 330, 344, 4, 44)
    spark(t, 118, 408, 44, 36)
    spark(t, 418, 378, 86, 40)
    spark(t, 206, 440, 124, 46)
