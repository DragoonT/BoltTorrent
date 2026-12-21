"""The last steps of the ladders: 100 TB given, 1000 downloads, 10 TB taken."""
from art import trophy
from art.beasts import blinks, part, sway
from art.intake import Magnet, Stand, cube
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
