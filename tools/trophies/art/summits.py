"""The last steps of the ladders: 100 TB given, 1000 downloads, 10 TB taken."""
from art import trophy
from art.beasts import drop, part
from art.intake import Magnet, Stand, cube, toss
from acting import *  # noqa: F403

@trophy("up_100t")
def galaxy(t):
    """Beyond the balloon, the rocket and the planet: a whole galaxy. It winds itself up, falls into its own core, and the
    core flashes and throws it open again in one wide turn, stars and worlds and all."""
    c, R, sunk, flash = (256, 256), 234, 58, 67
    turns = keyed((0, 0.84), (8, 0.84), (sunk, 2.0), (flash, 2.0, "out"), (flash + 32, 0.60), (flash + 58, 0.92), (flash + 82, 0.83), (170, 0.84), (END, 0.84))
    grow = keyed((0, 1), (8, 1), (20, 1.03, "in"), (sunk, 0.05), (flash - 1, 0.05, "out"), (flash + 22, 1.05), (flash + 42, 0.97), (flash + 62, 1.01), (flash + 82, 1), (END, 1))
    lay = keyed((0, 0.53), (12, 0.53), (44, 0.60), (flash, 0.50, "out"), (flash + 18, 0.70), (flash + 42, 0.46), (flash + 66, 0.55), (flash + 88, 0.53), (END, 0.53))
    roll = keyed((0, 0), (12, 0), (42, 7), (flash, -4, "out"), (flash + 20, -15), (flash + 46, 7), (flash + 70, -2), (flash + 92, 0), (END, 0))
    # Everything goes round the same way: slowly, then with a rush. Two turns in all.
    rush, drift, total, gone = keyed((0, 0), (6, 0), (sunk, 1), (flash + 6, 0.95, "go"), (146, 0), (END, 0)), -0.5, 0.0, []
    for f in range(END + 1):
        gone.append(total)
        total += rush(f + 0.5)
    fast = (-720 - drift * END) / gone[-1]

    def going(f):
        i = min(int(f), END - 1)
        return drift * f + fast * lerp(gone[i], gone[i + 1], f - i)
    hold = 0.75        # the arms wind round this part of their length

    def spin_(f):
        return going(f) + 360 * hold * (turns(f) - 0.84)

    def spiral(k, tw, side=0.0, w=0.0, r0=26, r1=R, a0=0.0):
        """A point of an arm: k along it (0 in the middle), `side` across it (-1 to 1)."""
        h = w * (0.35 + 0.65 * smooth(k / 0.45)) * max(1 - smooth((k - 0.5) / 0.5), 0) ** 0.7
        r, a = max(r0 + (r1 - r0) * max(k, 0) ** 0.9 + side * h, 3), a0 + TAU * tw * (k - hold)
        return c[0] + r * math.cos(a), c[1] + r * math.sin(a)

    def run(ks, tw, **kw):
        """The curve through those points with its true handles, so that few points are enough."""
        out = []
        for i, k in enumerate(ks):
            p, a, b = spiral(k, tw, **kw), spiral(k - 0.002, tw, **kw), spiral(k + 0.002, tw, **kw)
            if k < 0.002:
                a, b = p, tuple(2 * v - u for u, v in zip(p, b))
                a = tuple(2 * u - v for u, v in zip(p, b))
            if k > 0.998:
                b = tuple(2 * u - v for u, v in zip(p, a))
            dx, dy = (b[0] - a[0]) / 0.004, (b[1] - a[1]) / 0.004
            u, v = (ks[i - 1] - k) / 3 if i else 0, (ks[i + 1] - k) / 3 if i < len(ks) - 1 else 0
            out.append((*p, p[0] + dx * u, p[1] + dy * u, p[0] + dx * v, p[1] + dy * v))
        return Path(out, False)

    def arm(w, n=6, **kw):
        ks = [i / n for i in range(n + 1)]
        return Morph(lambda f: join(run(ks, turns(f), side=1, w=w, **kw), run(ks[::-1], turns(f), side=-1, w=w, **kw)), 4)
    wide, thin = arm(36), arm(12, 5, r0=40, r1=204, a0=1.55)
    ridge = Morph(lambda f: run([0.16 + 0.70 * i / 4 for i in range(5)], turns(f), side=0.28, w=36), 4)

    # ---- the sky behind
    far = t.layer("halo", pivot=c, s=B(lambda f: (100 * (0.72 + 0.28 * grow(f)) + 3 * math.sin(TAU * 2 * f / END),) * 2, 4))
    glow(far, c, 250, "#8a5bff", 0.5)
    for start, x, y in ((122, 430, 40),):
        tail = t.layer("comet", ip=start, op=start + 46, pivot=(0, 0), d=K((start, (x, y), "soft"), (start + 46, (x - 250, y + 122))),
                       s=K((start, (0, 0), "out"), (start + 14, (100, 100)), (start + 46, (0, 0))))
        tail.fill(poly((0, -6), (86, -43), (2, 6)), lin((0, 0), (86, -43), (0, "#d2faff", 1), (1, "#64abff", 0)))
        tail.fill(spark_path(21), "#ffffff")
        glow(tail, (0, 0), 30, "#8acfff")
    tilt = t.null("tilt", pivot=c, r=B(lambda f: -22 + 2.5 * math.sin(TAU * f / END) + roll(f), 3), d=B(lambda f: (0, -5 * math.sin(TAU * f / END)), 6))

    # ---- three worlds, drawn in with the rest and thrown wide again
    orbit = keyed((0, 1), (10, 1), (24, 1.02, "in"), (sunk, 0.08), (flash, 0.08, "out"), (flash + 20, 1.05), (flash + 40, 0.97), (flash + 60, 1), (END, 1))

    def worlds(name, front):
        for i, (r, q, m, n) in enumerate(((206, 21, GOLD, 1), (226, 16, enamel("#34c77b"), 1), (158, 12, enamel("#ff5a6b"), 2))):
            def ang(f, i=i, n=n):
                return math.radians((22 - 137 * i + going(f) * n / 2) % 360)
            l = t.layer(name, tilt, pivot=(0, 0), d=B(lambda f, ang=ang, r=r: (c[0] + r * orbit(f) * math.cos(ang(f)), c[1] + r * orbit(f) * 0.50 * math.sin(ang(f))), 3),
                        o=B(lambda f, ang=ang: 100 if (math.sin(ang(f)) > 0 and orbit(f) > 0.45) == front else 0, 1), s=B(lambda f, ang=ang: (100 * (0.40 + 0.60 * min(1, orbit(f))) + 20 * math.sin(ang(f)),) * 2, 5))
            p = ell(0, 0, q)
            l.stroke(p, m.dark, 13)
            l.fill(p, rad((-q * 0.35, -q * 0.4), q * 1.7, (0, "#ffffff"), (0.35, m.fill[0]), (1, m.lo)))
            if i == 0:
                l.stroke(ell(0, 0, q * 1.7, q * 0.5, -18), GOLD.dark, 9)
                l.stroke(ell(0, 0, q * 1.7, q * 0.5, -18), "#ffe68c", 4)
                l.fill(join(arc(0, 0, q - 2, q - 2, 162, 342, 4)), rad((-q * 0.35, -q * 0.4), q * 1.7, (0, "#ffffff"), (0.35, m.fill[0]), (1, m.lo)))
    worlds("world back", False)

    # ---- the disc
    flat = t.null("flat", tilt, pivot=c, s=B(lambda f: (100, 100 * lay(f)), 3))
    size, turn = B(lambda f: (100 * grow(f),) * 2, 2), B(spin_, 2)
    mist = t.layer("mist", flat, pivot=c, s=size)
    mist.fill(ell(*c, 226), rad(c, 226, (0, "#ff9ee6", 0.85), (0.35, "#a05cff", 0.62), (0.7, "#4b3fd0", 0.40), (1, "#2d2a9c", 0)))
    # One arm is the other turned by half a circle: the same numbers, so the file holds them once.
    small, under, top, light_ = (t.layer(n, flat, pivot=c, r=turn, s=size, **kw) for n, kw in
                                 (("thin", {}), ("thick", {"d": B(lambda f: (0, 20 * grow(f)), 4)}), ("arms", {}), ("ridge", {})))
    for j in (0, 1):
        g = small.group(pivot=c, r=180 * j)
        g.stroke(thin, "#3d1470", 12)
        g.fill(thin, rad(c, 210, (0, "#ffe9ff"), (0.45, "#ff8fd0"), (1, "#a04cf0")))
        g = under.group(pivot=c, r=180 * j)
        g.stroke(wide, "#160f45", 14)
        g.fill(wide, "#33259a")
        g = top.group(pivot=c, r=180 * j)
        g.stroke(wide, "#1d1457", 14)
        g.fill(wide, rad(c, R, (0, "#fffbe0"), (0.20, "#ffd6ee"), (0.42, "#cf8bff"), (0.70, "#6f6bff"), (1, "#3fd0ff")))
        light_.group(pivot=c, r=180 * j).stroke(ridge, "#ffffff", 8, o=50)

    # ---- stars that ride on the arms, always round
    other = t.null("other half", tilt, pivot=c, r=180)
    for i in range(16):
        k, off, q = 0.20 + 0.76 * ((i * 0.618) % 1), 0.75 * math.cos(i * 2.3), 3.0 + (i * 7) % 4 * 0.9

        def at(f, k=k, off=off):
            x, y = spiral(k, turns(f), off, 36)
            x, y, a = (x - c[0]) * grow(f), (y - c[1]) * grow(f), math.radians(spin_(f))
            return round(c[0] + x * math.cos(a) - y * math.sin(a), 1), round(c[1] + (x * math.sin(a) + y * math.cos(a)) * lay(f), 1)
        for half in (tilt, other):
            s = t.layer("star", half, pivot=(0, 0), d=B(at, 4))
            s.fill(ell(0, 0, q) if i % 4 else spark_path(q * 2.9, 0.26), ("#ffffff", "#fff3a0", "#c9f5ff")[i % 3])

    # ---- the core
    beat = keyed((0, 1), (10, 1), (38, 0.88), (sunk, 1.22), (flash - 1, 1.75, "out"), (flash + 8, 0.78), (flash + 20, 1.18), (flash + 34, 0.94), (flash + 48, 1), (END, 1))
    shake = (lambda f: 0.05 * during(f, 40, flash, 14) * math.sin(f * 1.6) * (f < flash))
    core = t.layer("core", tilt, pivot=c, s=B(lambda f: (100 * (beat(f) + shake(f)) + 2.5 * math.sin(TAU * 3 * f / END),) * 2, 2))
    glow(core, c, 132, "#ff9ad0", 0.75)
    glow(core, c, 100, "#ffe08a", 1.0)
    ball = ell(*c, 50, 42)
    core.stroke(ball, "#d25a26", 13)
    core.fill(ball, rad(c, 52, (0, "#ffffff"), (0.38, "#fffbe2"), (0.66, "#ffe58a"), (0.86, "#ffc04a"), (1, "#ff9140")))
    core.stroke(ell(*c, 45, 37), lin((222, 222), (284, 286), (0, "#ffffff", 0.95), (0.45, "#ffffff", 0.1), (1, "#ffffff", 0)), 5)
    light = t.layer("flash", tilt, pivot=c, s=B(lambda f: (100 * lerp(0.5, 1.0, smooth((f - sunk) / (flash - sunk))),) * 2, 3),
                    o=B(lambda f: 100 * smooth((f - sunk + 6) / (flash - sunk + 6)) * (1 - smooth((f - flash) / 12)), 2))
    glow(light, c, 225, "#fff1c9", 0.95)

    def bit(g, i):
        if i % 3 == 0:
            stars(19)(g, i)
        else:
            g.fill(spark_path((26, 20)[i % 2], 0.24), ("#ffffff", "#ffd9f2", "#bff3ff", "#fff3a0")[i % 4])
    burst(t, tilt, c, 16, flash, bit, power=232, up=0.62, spread_=360, dur=48, fall=0.0, seed=5, stagger=0.2)
    worlds("world front", True)
    for x, y, t0, s in ((104, 122, 4, 40), (424, 372, 134, 42), (128, 398, 116, 34), (396, 112, 150, 30)):
        spark(t, x, y, t0, s, tint="#c9b4ff", dur=30)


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
    """It sleeps on everything that was ever downloaded. Something tickles its nose: one eye opens, the head goes up and
    back, and it sneezes fire with its wings flung open; it looks away, ashamed, and curls up again."""
    green, belly, web = enamel("#17bd93"), enamel("#ffd36b"), enamel("#f0803c")
    boom = 53
    asleep = (lambda f: 1 - during(f, 8, 160, 16))
    breath = (lambda f: math.sin(TAU * 2 * f / END) * (0.35 + 0.65 * asleep(f)))
    jolt = (lambda f: settle(f, boom + 4, 1, 20, 0.07) * calm(f))
    thud = (lambda f: settle(f, 147, 1, 14, 0.13) * calm(f))

    # ---- how it all moves
    hx = keyed((0, 238), (12, 238), (31, 286), (37, 282), (50, 330, "in"), (56, 296), (63, 306), (78, 300), (100, 300), (116, 288), (140, 244), (149, 236), (157, 238), (END, 238))
    hy = keyed((0, 338), (12, 338), (31, 266), (37, 274), (50, 222, "in"), (56, 280), (63, 262), (76, 254), (100, 256), (116, 272), (138, 330, "in"), (147, 342, "out"), (154, 335), (163, 338), (END, 338))
    hr = keyed((0, 0), (12, 0), (31, 15), (37, 9), (50, 31, "in"), (56, -14), (63, -3), (72, 3), (100, 0), (116, -8), (138, -3), (149, 1), (158, 0), (END, 0))
    jaw = keyed((0, 0), (22, 0), (31, 10), (37, 5), (49, 27, "in"), (boom, 5, "out"), (boom + 4, 40), (74, 32), (82, 7), (90, 0), (END, 0))
    fan = keyed((0, 0), (24, 0), (32, 0.20), (38, 0.13), (50, 0.38, "in"), (boom, 0.30, "out"), (boom + 6, 1.10), (boom + 14, 0.93), (boom + 24, 1.0), (92, 0.92), (112, 0.52), (138, 0.10), (150, -0.03), (160, 0), (END, 0))
    peep = keyed((0, 0), (9, 0), (17, 0.52), (25, 0.55), (31, 0.85), (36, 0), (63, 0, "out"), (68, 1.16), (82, 1.12), (85, 0.08), (89, 1.1), (103, 1.0), (111, 0.66), (126, 0.58), (139, 0), (END, 0))
    tight = (lambda f: 36 <= f < 63)
    shame = (lambda f: during(f, 94, 142, 14))
    shove = (lambda f: 13 * during(f, 38, 54, 10) * (f < boom + 1) + 15 * jolt(f))

    ground(t, y=480, r=200)
    halo(t, (256, 320), 200, "#ffc93a", 0.45, lambda f: 1 + 0.04 * math.sin(TAU * 2 * f / END) + 0.18 * during(f, boom, 84, 10))
    back = t.null("back", pivot=(300, 420), d=B(lambda f: (shove(f), 0), 2), r=B(lambda f: 0.22 * shove(f), 2),
                  s=B(lambda f: (100 + 1.0 * breath(f) - 3 * during(f, 26, boom, 12) + 5 * jolt(f), 100 + 2.6 * breath(f) + 6 * during(f, 26, boom, 12) - 7 * jolt(f) - 2 * thud(f)), 3))

    # ---- wings: a shoulder, a wrist and three fingers with the skin hung between them
    def wing(name, S, A, k, arms, tips, late, mat, bone):
        """arms, tips: (folded, open) as (degrees, length) of the upper arm and of the three fingers."""
        def rig(f):
            o = fan(max(0, f - late))

            def ray(p, a, l):
                q = math.radians(lerp(a[0], a[1], o))
                return p[0] + k * lerp(*l, o) * math.cos(q), p[1] + k * lerp(*l, o) * math.sin(q)
            W = ray(S, *zip(*arms))
            return W, [ray(W, *zip(*p)) for p in tips]

        def skin(f):
            W, F = rig(f)
            ends, dip = [*F, A], lerp(0.06, 0.20, clamp(fan(max(0, f - late))))
            out = [(*S, 0), (*W, 0), (*F[0], 0)]
            for a, b in zip(ends, ends[1:]):
                m = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
                out += [(lerp(m[0], W[0], dip), lerp(m[1], W[1], dip)), (*b, 0)]
            return spline(*out)
        l = t.layer(name, back)
        m = Morph(skin, 4)
        l.stroke(m, mat.dark, 16)
        l.fill(m, lin(B(lambda f: rig(f)[0], 4), B(lambda f: rig(f)[1][1], 4), mat.fill[0], mat.fill[1], mat.fill[2]))
        bones = [Morph(lambda f: poly(S, rig(f)[0], rig(f)[1][0], closed=False), 4)]
        bones += [Morph(lambda f, i=i: poly(rig(f)[0], rig(f)[1][i], closed=False), 4) for i in (1, 2)]
        l.stroke(bones, green.dark, 20)
        l.stroke(bones, bone, 9)
        return l
    dim = Mat([green.dark] * 3, [tone(c, -0.08) for c in web.fill], web.hi, web.lo)
    dim.dark = tone(web.dark, -0.04)
    wing("far wing", (290, 290), (330, 300), 1.0, ((-100, 14), (-110, 96)), (((-126, 10), (-122, 132)), ((-150, 10), (-154, 138)), ((-176, 10), (-186, 112))), 1, dim, tone(green.fill[1], -0.02))

    # ---- the body
    b = t.layer("body", back)

    def spike(g, x, y, a, k=1.0):
        p = Path([(-19, 12) * 3, (5, -34, -9, -16, 8, -14), (20, 12) * 3]).scale(k, None, (0, 0)).rot(a, (0, 0)).move(x, y)
        g.stroke(p, web.dark, 14)
        g.fill(p, lin((x - 12, y - 24), (x + 14, y + 10), *web.fill))
    for x, y, a in ((248, 262, -34), (286, 243, -12), (408, 278, 48), (434, 326, 68)):
        spike(b, x, y, a)
    hump = spline((184, 424, 0), (194, 340), (236, 268), (310, 238), (390, 264), (438, 338), (436, 424, 0))
    part(b, hump, green, w=8, edge=9)
    for x, y, r in ((276, 286, 12), (404, 322, 12), (374, 356, 9), (412, 368, 8)):
        b.fill(ell(x, y, r, r * 0.8), "#0c8f74", o=70)

    # ---- the neck, seen when the head goes up
    def head_at(f):
        return hx(f) + 0.6 * shove(f), hy(f) - 2.0 * breath(f) + 5 * jolt(f)

    def neck(f):
        """It comes out of the gold, bulges forward and bends back to the head."""
        x, y = head_at(f)
        a, up = math.radians(hr(f)), clamp((338 - y) / 110)
        c1, c2 = (246 - 26 * up, 398 - 86 * up), (x + 34 * math.cos(a) - 52 * up * math.sin(a), y + 34 * math.sin(a) + 52 * up * math.cos(a))
        return Path([(250, 420, 250, 420, *c1), (x + 4, y, *c2, x + 4, y)], False)
    n = t.layer("neck")
    m = Morph(neck, 3)
    n.stroke(m, green.dark, 108)
    n.stroke(m, lin((190, 300), (300, 400), *belly.fill), 92)

    def rung(f, u):
        p, q = neck(f).pts
        pts = (p[:2], p[4:], q[2:4], q[:2])
        w = ((1 - u) ** 3, 3 * u * (1 - u) ** 2, 3 * u * u * (1 - u), u ** 3)
        v = (-3 * (1 - u) ** 2, 3 * (1 - u) * (1 - 3 * u), 3 * u * (2 - 3 * u), 3 * u * u)
        (x, y), (dx, dy) = (tuple(sum(a * p_[d] for a, p_ in zip(k, pts)) for d in (0, 1)) for k in (w, v))
        return (x, y), math.degrees(math.atan2(dx, -dy))
    for i in range(5):
        g = n.group(d=B(lambda f, i=i: rung(f, 0.16 + 0.17 * i)[0], 3), r=B(lambda f, i=i: rung(f, 0.16 + 0.17 * i)[1], 3))
        g.stroke(spline((-42, -5), (-22, 3), (6, 2), closed=False), belly.dark, 5, o=75)
    n.stroke(m.move(19, 2), green.dark, 74)
    n.stroke(m.move(21, 2), lin((250, 240), (370, 330), *green.fill), 62)
    wing("near wing", (326, 276), (398, 326), 1.0, ((-58, 58), (-74, 90)), (((1, 124), (-54, 138)), ((26, 120), (-22, 138)), ((52, 98), (12, 116))), 0, web, green.fill[0])

    # ---- the hoard, and what the sneeze does to it
    def hops(f, i):
        def one(t0, h, d):
            k = (f - t0) / d
            return -h * 4 * k * (1 - k) if 0 < k < 1 else 0.0
        return one(boom + 3 + 2 * i, 24 - 3 * i, 15) + one(boom + 18 + 2 * i, 8, 10) + one(147 + i, 9, 11)
    h = t.layer("hoard")
    heap = spline((26, 474, 0), (58, 432), (112, 402), (170, 390), (230, 384), (300, 372), (372, 362), (428, 388), (464, 428), (488, 474, 0), (256, 486))
    h.stroke(heap, GOLD.dark, 16)
    h.fill(heap, lin((60, 370), (440, 480), *GOLD.fill))
    heaps = [h.group(d=B(lambda f, i=i: ((i - 1.5) * 1.2 * -hops(f, i) * 0.25, hops(f, i)), 3)) for i in range(4)]
    for i in range(21):
        u = (i * 0.618) % 1
        x = 62 + 390 * u
        y = lerp(396 + 88 * abs(u - 0.56) ** 1.6 * 1.9, 464, ((i * 0.37) % 1) ** 0.9)
        a = (-16, 12, -4, 20, 4)[i % 5]
        c, g = ell(x, y, 23, 13, a), heaps[i % 4]
        g.stroke(c, GOLD.dark, 8)
        g.fill(c, lin((x - 18, y - 10), (x + 18, y + 10), *GOLD.fill[:6]))
        g.stroke(ell(x, y, 13.5, 7, a), GOLD.line[1], 2.6)
    for i, (x, y, s, c_, r) in enumerate(((364, 376, 27, "#2f8cff", 10), (418, 404, 25, "#ff4d63", -14), (250, 440, 26, "#9a6bff", 16), (74, 442, 23, "#ff8ad0", -10))):
        cube(h.group(pivot=(x, y), r=B(lambda f, r=r, i=i: r + (i - 1.4) * 0.9 * hops(f, i), 2), d=B(lambda f, i=i: (0, 1.3 * hops(f, i)), 2)), x, y, s, enamel(c_), w=8)
    cr = h.group(pivot=(360, 440), r=B(lambda f: 12 - 0.9 * hops(f, 1), 2), d=B(lambda f: (0, 1.2 * hops(f, 2)), 2))
    crown = poly((324, 452), (318, 410), (340, 428), (360, 402), (380, 428), (402, 410), (396, 452), r=4)
    part(cr, crown, SILVER, w=5, edge=4, skirt=13)
    for x, col in ((340, "#ff3550"), (360, "#2fa8ff"), (380, "#ff3550")):
        cr.fill(ell(x, 440, 5), col)

    # ---- the tail lies round the front; the sneeze straightens it like a poker
    curl, stiff = ((426, 356), (478, 384), (470, 432), (404, 453), (332, 448), (292, 424)), ((424, 358), (452, 388), (468, 352), (460, 300), (466, 252), (458, 208))
    snap = keyed((0, 0), (30, 0), (50, 0.12), (boom, 0.08, "out"), (boom + 8, 1.10), (boom + 17, 0.93), (boom + 27, 1), (98, 0.97), (128, 0.10), (138, -0.06), (148, 0), (END, 0))

    def tail(f):
        q, w = snap(f), 7 * math.sin(TAU * 2 * f / END + 0.6) * asleep(f) + 6 * during(f, 66, 120) * math.sin(f * 0.22)
        pts = [(lerp(a[0], b_[0], q), lerp(a[1], b_[1], q)) for a, b_ in zip(curl, stiff)]
        (x4, y4), (x5, y5) = pts[4:]
        k = clamp(q)
        return spline(*pts[:4], (x4 + w * 0.4 * k, y4 + w * 0.4 * (1 - k)), (x5 + w * k, y5 + w * (1 - k)), closed=False)
    tl = t.layer("tail")
    m = Morph(tail, 3)
    tl.stroke(m, green.dark, 42)
    tl.stroke(m, lin((300, 350), (470, 450), *green.fill), 26)
    tl.stroke(m.move(-4, -5), green.hi, 4.5, o=70)

    def tip_turn(f):
        p = tail(f).pts
        return math.degrees(math.atan2(p[5][1] - p[4][1], p[5][0] - p[4][0])) + 180
    tg = tl.group(d=B(lambda f: tail(f).pts[-1][:2], 3), r=B(tip_turn, 3))
    spade = Path([(12, 13) * 3, (-34, 0, -10, 24, -10, -24), (12, -13) * 3])
    tg.stroke(spade, web.dark, 14)
    tg.fill(spade, lin((-20, -14), (10, 14), *web.fill))

    # ---- the front paw holds on to the gold
    paw = t.layer("paw", d=B(lambda f: (0.5 * shove(f), 0.9 * hops(f, 0)), 2))
    part(paw, spline((258, 400), (252, 362), (284, 334), (326, 346), (338, 380), (328, 406)), green, w=6, edge=6)
    for x in (254, 284, 314):
        part(paw, spline((x - 17, 400), (x - 11, 374), (x + 11, 374), (x + 19, 400), (x + 2, 411)), green, w=5, edge=4, skirt=13)
        claw = Path([(x - 7, 402) * 3, (x - 3, 424, x - 9, 415, x + 4, 417), (x + 10, 402) * 3])
        paw.stroke(claw, belly.dark, 10)
        paw.fill(claw, belly.fill[0])

    # ---- the head
    J, G = (236, 330), (228, 350)
    hd = t.null("head", pivot=J, d=B(lambda f: tuple(a - b_ for a, b_ in zip(head_at(f), J)), 2), r=B(lambda f: hr(f) + 1.5 * breath(f) - 4 * jolt(f) + 1.2 * during(f, 40, 52, 6) * math.sin(f * 1.4), 2),
                s=B(lambda f: (92 + 2.5 * thud(f) + 3 * jolt(f), 92 - 4 * thud(f) - 3 * jolt(f)), 3))
    lag = (lambda f: clamp(1.7 * (hr(max(0, f - 3)) - hr(f)) + 0.35 * (hy(f) - hy(max(0, f - 3))), -26, 26))
    fins = t.layer("fins", hd)
    for k, (x, y, a) in enumerate(((246, 300, 66), (250, 332, 92), (238, 362, 118))):
        p = leaf(x, y, a, 58 - 6 * k, 32)
        g = fins.group(pivot=(x, y), r=B(lambda f, k=k: (0.8 + 0.25 * k) * lag(f) + 14 * shame(f), 3))
        g.stroke(p, web.dark, 14)
        g.fill(p, lin((x, y - 14), (x + 40, y + 14), *web.fill))
    ho = t.layer("horns", hd)
    for x0, y0, a in ((226, 262, 34), (194, 250, 18)):
        horn = Path([(x0 - 15, y0) * 3, (x0 + 10, y0 - 78, x0 - 14, y0 - 46, x0 + 8, y0 - 44), (x0 + 17, y0 + 4) * 3]).rot(a, (x0, y0))
        part(ho, horn, belly, w=5, edge=4, skirt=14)
    l = t.layer("head", hd)

    def hung(f, x, y):
        """A point of the lower jaw, which hangs from its hinge."""
        a = math.radians(-jaw(f))
        x, y = x - G[0], y - G[1]
        return G[0] + x * math.cos(a) - y * math.sin(a), G[1] + x * math.sin(a) + y * math.cos(a)
    throat = Morph(lambda f: poly((238, 336), (78, 348), hung(f, 86, 366), hung(f, 160, 384), hung(f, 236, 366)), 2)
    l.stroke(throat, green.dark, 12)
    l.fill(throat, lin((90, 360), (220, 360), "#c22546", "#8a1236", "#4e0a26"))
    low = l.group(pivot=G, r=B(lambda f: -jaw(f), 2))
    tongue = spline((104, 354), (136, 340), (186, 346), (212, 356), (160, 372), (116, 368))
    low.stroke(tongue, "#8a1236", 8)
    low.fill(tongue, lin((110, 344), (190, 372), "#ff9fb0", "#ff6f8a"))
    part(low, spline((80, 360), (118, 394), (186, 402), (238, 380), (246, 350), (200, 366), (120, 366)), belly, w=6, edge=5)
    skull = spline((54, 338), (66, 306), (106, 298), (136, 284), (160, 256), (204, 246), (246, 270), (260, 318), (240, 358), (188, 370), (120, 368), (72, 364))
    part(l, skull, green, w=8, edge=8)
    l.stroke(spline((66, 354), (120, 362), (180, 360), (216, 340), closed=False), green.dark, 7)
    for x, y in ((104, 372), (134, 375)):
        l.fill(poly((x - 8, y - 10), (x + 8, y - 10), (x, y + 9), r=1.5), "#ffffff")
        l.stroke(poly((x - 8, y - 10), (x, y + 9), (x + 8, y - 10), closed=False), green.dark, 3)
    flare = (lambda f: 0.75 * during(f, 12, 54, 10) + 0.35 * during(f, 12, 50, 10) * math.sin(f * 0.62))
    nose = l.group(pivot=(80, 318), s=B(lambda f: (100 * (1 + 0.7 * flare(f)), 100 * (1 + flare(f))), 2))
    nose.fill(ell(80, 318, 8.5, 6.5, -24), green.dark)
    l.stroke(arc(80, 314, 15, 12, 195, 330, 3), green.hi, 4, o=70)
    blush = l.group(pivot=(204, 340), s=B(lambda f: (74 + 52 * shame(f),) * 2, 4))
    blush.fill(ell(204, 340, 19, 11), "#ffa07e")
    for x, y, r in ((226, 278, 7), (240, 302, 6), (216, 300, 5)):
        l.fill(ell(x, y, r, r * 0.8), "#0c8f74", o=70)

    # ---- the eye: shut in sleep, peering, screwed up, round with fright, and looking away
    l.group(o=B(lambda f: 100 if peep(f) < 0.12 and not tight(f) else 0, 1)).stroke(arc(168, 298, 23, 14, 8, 172, 4), green.dark, 8)
    l.group(o=B(lambda f: 100 if tight(f) else 0, 1)).stroke(poly((188, 288), (150, 303), (188, 319), closed=False), green.dark, 9)
    op = l.group(pivot=(168, 306), s=B(lambda f: (100, 100 * max(peep(f), 0.05)), 2), o=B(lambda f: 100 if peep(f) >= 0.12 and not tight(f) else 0, 1))
    op.fill(ell(168, 303, 28, 27), green.dark)
    op.fill(ell(168, 303, 22, 21), rad((162, 296), 32, (0, "#fffbd0"), (0.5, "#ffd02e"), (1, "#f0860c")))
    look = keyed((0, -6), (31, -8), (64, -2), (92, 0), (102, 9), (112, 9), (118, 5), (124, 10), (END, 10))
    iris = op.group(d=B(lambda f: (look(f), 2 if f < 40 else -2 - 2 * shame(f)), 2))
    iris.fill(ell(168, 304, 7.5, 15.5), "#14101c")
    iris.fill(ell(163, 296, 5.5), "#ffffff")
    iris.fill(ell(173, 312, 2.8), "#ffffff", o=85)
    brow = l.group(pivot=(166, 280), d=B(lambda f: (0, -9 * clamp(peep(f)) - 5 * during(f, 34, 66, 4)), 3), r=B(lambda f: 14 * shame(f), 4))
    brow.stroke(spline((134, 284), (164, 268), (196, 274), closed=False), green.dark, 9)
    tear = t.layer("sweat", hd, pivot=(0, 0), ip=96, op=138, d=K((96, (222, 252), "soft"), (116, (228, 266), "in"), (138, (234, 312))), s=K((96, (0, 0), "pop"), (106, (120, 120)), (128, (120, 120)), (138, (0, 0))))
    drop(tear, 1.0, enamel("#59c2ff"))

    # ---- the sneeze itself
    def mouth(f):
        x, y = head_at(f)
        a = math.radians(hr(f) - 0.3 * jaw(f))
        return x - 128 * math.cos(a) - 34 * math.sin(a), y - 128 * math.sin(a) + 34 * math.cos(a)
    size = keyed((boom, 0.12, "out"), (boom + 6, 1.10), (boom + 11, 0.95), (boom + 16, 1.04), (boom + 22, 0.9, "in"), (boom + 33, 0.0), (END, 0))
    tongues = ((156, 122), (181, 138), (207, 150), (236, 138))

    def blaze(k, ph):
        def at(f):
            x0, y0 = mouth(f)
            up = 46 * smooth((f - boom - 16) / 17)
            x0, y0, g = x0 - 0.5 * up, y0 - up, size(f) * k

            def ray(a, r):
                a = math.radians(a + 5 * math.sin(f * 0.55 + a + ph))
                r *= g * (1 + 0.10 * math.sin(f * 0.8 + 2.1 * a + ph))
                return x0 + r * math.cos(a), y0 + r * math.sin(a)
            pts = [(x0 + 10 * g, y0 + 14 * g), ray(126, 60)]
            for i, (a, r) in enumerate(tongues):
                pts.append((*ray(a, r), 0))
                pts.append(ray((a + tongues[i + 1][0]) / 2, 98) if i < 3 else ray(262, 70))
            return spline(*pts, (x0 + 14 * g, y0 - 14 * g))
        return Morph(at, 3, boom, boom + 33)

    def ember(g, i):
        """A lick of flame that has come off."""
        k = (1.0, 0.72, 0.85)[i % 3]
        p = Path([(2, -21, 2, -21, 2, -21), (10, 3, 12, -7, 9, 12), (0, 13, 6, 14, -7, 14), (-10, 3, -10, 11, -10, -6)]).scale(k, None, (0, 0))
        g.stroke(p, "#c93814", 8)
        g.fill(p, lin((0, -16), (0, 12), "#ff8a1e", "#ffe04a"))
    burst(t, None, (118, 262), 7, boom + 19, ember, power=104, up=0.5, spread_=140, dur=40, fall=-0.35, seed=3, stagger=1.2, lead=212, turn=60)
    fire = t.layer("fire", ip=boom, op=boom + 33)
    shine_ = fire.group(d=B(lambda f: (mouth(f)[0] - 58 * size(f), mouth(f)[1] - 18 * size(f)), 3, boom, boom + 33), s=B(lambda f: (100 * min(1, size(f)),) * 2, 3, boom, boom + 33))
    glow(shine_, (0, 0), 122, "#ff8a1e", 0.8)
    outer = blaze(1.0, 0)
    fire.stroke(outer, "#c93814", 16)
    fire.fill(outer, lin((30, 160), (130, 340), "#ff4a26", "#ff7b1a"))
    fire.fill(blaze(0.78, 0.7), "#ffa51e")
    fire.fill(blaze(0.55, 1.4), "#ffdc4a")
    fire.fill(blaze(0.32, 2.1), "#fffbe0")
    toss(t, None, ((150, 392, -56, 60, 1.0, 300), (206, 386, 30, 92, 1.0, -260), (330, 372, 66, 74, 1.0, 340), (400, 380, 50, 100, 0.95, -300), (100, 410, -40, 44, 0.9, 260)), boom + 3, lambda g, i: coins(17)(g, i), floor=440)
    spark(t, 118, 414, 4, 38, dur=30)
    spark(t, 414, 392, 150, 38, dur=30)
    spark(t, 206, 440, 138, 44, dur=38)
