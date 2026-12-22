"""The last steps of the ladders: 100 TB given, 1000 downloads, 10 TB taken."""
from art import trophy
from art.beasts import drop, part
from art.intake import PITCH_M, Horseshoe, brick, cube, flat_shadow, rocking, toss
from space import *  # noqa: F403


@trophy("up_100t", acts=True)
def galaxy(t):
    """Beyond the balloon, the rocket and the planet: a star lights up in the dark, a whole galaxy unwinds out of it and
    lies down, and goes on turning slowly."""
    c, R, wound = (256, 256), 234, 0.84
    # Four arms alike, so a quarter of a turn closes the loop.
    spin_ = add(come(t, (0, 500, "go"), (124, 0), (END, 0)), lambda f: -90 * (f - (END if t.enters else 0)) / END)
    turns = come(t, (0, 1.9), (24, 1.9, "out"), (84, 0.78), (106, 0.86), (124, wound), (END, wound))
    grow = come(t, (0, 0.0), (20, 0.0, "out"), (70, 1.04), (90, 0.985), (108, 1), (END, 1))
    lay = add(come(t, (0, 0.88), (40, 0.86), (88, 0.47), (110, 0.55), (128, 0.53), (END, 0.53)), t.live(sway(0.035)))
    roll = add(come(t, (0, -10), (40, -10), (88, -26), (112, -21), (130, -22), (END, -22)), t.live(sway(2.5, 1, 0.2)))
    keys = [*range(18, 90, 4), *range(90, 126, 7), 126] if t.enters else 60
    slow = 3 if t.enters else swing()
    hold = 0.75        # the arms wind round this part of their length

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
                a = tuple(2 * u - v for u, v in zip(p, b))
            if k > 0.998:
                b = tuple(2 * u - v for u, v in zip(p, a))
            dx, dy = (b[0] - a[0]) / 0.004, (b[1] - a[1]) / 0.004
            u, v = (ks[i - 1] - k) / 3 if i else 0, (ks[i + 1] - k) / 3 if i < len(ks) - 1 else 0
            out.append((*p, p[0] + dx * u, p[1] + dy * u, p[0] + dx * v, p[1] + dy * v))
        return Path(out, False)

    def bent(fn):
        return Morph(fn, keys) if t.enters else fn(0)

    def arm(w, n=6, **kw):
        ks = [i / n for i in range(n + 1)]
        return bent(lambda f: join(run(ks, turns(f), side=1, w=w, **kw), run(ks[::-1], turns(f), side=-1, w=w, **kw)))
    wide = arm(27)
    ridge = bent(lambda f: run([0.16 + 0.70 * i / 4 for i in range(5)], turns(f), side=0.28, w=27))

    # ---- the sky behind
    lit_up = come(t, (0, 0.0, "out"), (16, 0.42), (26, 0.36), (70, 1.05), (92, 1), (END, 1))
    far = t.layer("halo", pivot=c, s=B(lambda f: (100 * lit_up(f) + 3 * t.live(sway(1))(f),) * 2, slow))
    glow(far, c, 250, "#8a5bff", 0.5)
    if not t.enters:
        tail = t.layer("comet", ip=70, op=122, pivot=(0, 0), d=K((70, (430, 40), "soft"), (122, (200, 152))), s=K((70, (0, 0), "out"), (86, (90, 90)), (122, (0, 0))))
        tail.fill(poly((0, -6), (86, -43), (2, 6)), lin((0, 0), (86, -43), (0, "#d2faff", 1), (1, "#64abff", 0)))
        tail.fill(spark_path(21), "#ffffff")
    tilt = t.null("tilt", pivot=c, r=B(roll, slow), d=B(lambda f: (0, t.live(sway(-5))(f)), slow))

    # ---- three worlds, thrown out of the middle to their places
    out_ = come(t, (0, 0.0), (52, 0.0, "out"), (86, 1.06), (104, 0.98), (120, 1), (END, 1))
    late_ = come(t, (0, -150), (52, -150, "out"), (118, 0), (END, 0))

    def worlds(name, front):
        for i, (r, q, m, a0) in enumerate(((212, 22, GOLD, 12), (224, 17, enamel("#34c77b"), 163), (196, 15, enamel("#ff5a6b"), 118))):
            def at(f, r=r, a0=a0, i=i):
                a = a0 + late_(f) + t.live(sway(5, 1, i / 3))(f)
                return c[0] + r * out_(f) * cos(a), c[1] + r * out_(f) * (lay(f) - 0.02) * sin(a) - 6, sin(a)
            here = B(lambda f, at=at: 100 if (at(f)[2] > 0) == front else 0, 1)
            if not any(here.fn(f) for f in range(END + 1)):
                continue
            l = t.layer(name, tilt, pivot=(0, 0), d=B(lambda f, at=at: at(f)[:2], slow), o=here, s=B(lambda f, at=at: (100 * clamp(out_(f) * 1.5 - 0.3, 0, 1.1) * (1 + 0.16 * at(f)[2]),) * 2, slow))
            p = ell(0, 0, q)
            shade_ = rad((-q * 0.35, -q * 0.4), q * 1.7, (0, "#ffffff"), (0.35, m.fill[0]), (1, m.lo))
            l.paint(p, (m.dark, 100, 13), shade_)
            if i == 0:
                l.paint(ell(0, 0, q * 1.7, q * 0.5, 8), (GOLD.dark, 100, 9), ("#ffe68c", 100, 4))
                l.fill(join(arc(0, 0, q - 2, q - 2, 188, 368, 4)), shade_)
    worlds("world back", False)

    # ---- the disc
    flat = t.null("flat", tilt, pivot=c, s=B(lambda f: (100, 100 * lay(f)), slow))
    size, turn = B(lambda f: (100 * grow(f),) * 2, 3) if t.enters else (100, 100), B(spin_, 3) if t.enters else K((0, 0, "lin"), (END, -90))
    mist = t.layer("mist", flat, pivot=c, s=size)
    mist.fill(ell(*c, 226), rad(c, 226, (0, "#ff9ee6", 0.9), (0.35, "#a05cff", 0.72), (0.7, "#4b3fd0", 0.5), (1, "#2d2a9c", 0)))
    under, top = (t.layer(n, flat, pivot=c, r=turn, s=size, **kw) for n, kw in (("thick", {"d": B(lambda f: (0, 24 * grow(f)), 4) if t.enters else (0, 24)}), ("arms", {})))
    for j in range(4):
        under.group(pivot=c, r=90 * j).paint(wide, ("#160f45", 100, 14), "#33259a")
    for j in range(4):
        g = top.group(pivot=c, r=90 * j)
        g.paint(wide, ("#1d1457", 100, 14), rad(c, R, (0, "#fff6d8"), (0.18, "#ffc4ea"), (0.36, "#f08be8"), (0.55, "#a678ff"), (0.76, "#5f7bff"), (1, "#3fd8ff")))
        g.stroke(ridge, "#ffffff", 6, o=48)
        # Stars that ride on the arms and lie on the disc with them.
        for i in range(8):
            k, off, q = 0.24 + 0.72 * ((i * 0.618) % 1), 0.7 * math.cos(i * 2.3), 3.4 + (i * 7) % 4 * 0.9
            place = (lambda f, k=k, off=off: tuple(round(v, 1) for v in spiral(k, turns(f), off, 27)))
            h = g.group(d=B(place, keys) if t.enters else place(0))
            h.fill(ell(0, 0, q, q * 1.15) if i % 4 else spark_path(q * 3.1, 0.26), ("#ffffff", "#fff3a0", "#c9f5ff")[i % 3])

    # ---- the core
    beat = add(come(t, (0, 0.0, "out"), (14, 0.62), (24, 0.5, "out"), (40, 1.16), (58, 0.94), (74, 1), (END, 1)), t.live(sway(0.03, 2)))
    core = t.layer("core", tilt, pivot=c, s=B(lambda f: (100 * beat(f),) * 2, slow if t.enters else swing(2)))
    glow(core, c, 132, "#ff9ad0", 0.75)
    glow(core, c, 100, "#ffe08a", 1.0)
    ball = ell(*c, 50, 43)
    core.paint(ball, ("#d25a26", 100, 13), rad((c[0], c[1] - 4), 54, (0, "#ffffff"), (0.38, "#fffbe2"), (0.66, "#ffe58a"), (0.86, "#ffc04a"), (1, "#ff9140")))
    core.stroke(ell(*c, 45, 38), lin((222, 222), (284, 286), (0, "#ffffff", 0.95), (0.45, "#ffffff", 0.1), (1, "#ffffff", 0)), 5)
    worlds("world front", True)
    if t.enters:
        spark(t, 256, 256, 0, 84, tint="#ffe9b0", dur=26)
        for x, y, t0, s in ((104, 122, 84, 40), (424, 372, 104, 36)):
            spark(t, x, y, t0, s, tint="#c9b4ff", dur=36)
    else:
        for x, y, t0, s in ((104, 122, 6, 38), (424, 372, 128, 38), (120, 396, 52, 32)):
            spark(t, x, y, t0, s, tint="#c9b4ff", dur=44)


@trophy("downloads_1000", fit=(1.0, (256, 480)), acts=True)
def great_magnet(t):
    """The golden magnet swings up on its feet, a ruby grows out of the light between its poles, and out of the ruby bursts
    a ring of cubes that goes on round it."""
    up, lit_, out = 26, 40, 68         # it stands; the light comes; the ring bursts out
    red, n = enamel("#e0222f"), 6
    pitch = come(t, (0, 82), (4, 82), (up, 7, "out"), (up + 13, 24), (up + 27, 16), (up + 41, PITCH_M), (END, PITCH_M))
    yaw = add(come(t, (0, -34), (up, -22, "out"), (up + 20, -13), (out, -16), (END, -16)), (lambda f: ring(f, out, -7, 36, 0.05)) if t.enters else (lambda f: 0.0), t.live(sway(12)))
    tilt = add((lambda f: ring(f, out, 3.2, 34, 0.05)) if t.enters else (lambda f: 0.0), t.live(sway(1.2)))
    squash = come(t, (0, 0), (up - 4, -0.03), (up, -0.02, "out"), (up + 5, 0.06), (up + 15, -0.02), (up + 26, 0), (out - 8, 0.02), (out, 0.05, "out"), (out + 7, -0.045), (out + 18, 0.025), (out + 30, 0), (END, 0))
    step = Glide([*range(0, 28, 4), 30, 36, 44, 56, out, 77, 88, 102, 118, 136, 154], yaw, 28) if t.enters else swing()
    m = Horseshoe(yaw, pitch, step, r=112, w=84, leg=118, deep=80, foot=464)
    grow = come(t, (0, 0.0, "out"), (up - 2, 1), (END, 1))
    flat_shadow(t, 484, 140, grow)
    root = rocking(t, m, tilt, squash, t.null("up", pivot=(CX, 480), d=B(lambda f: (0, -92 * max(0, sin(pitch(f)) - sin(24)) * grow(f)), 2), s=B(lambda f: (100 * grow(f),) * 2, 2)) if t.enters else None)

    # ---- what hangs between the poles, and what goes round it
    c = (CX, m.at(END, 0, m.top + 14)[1])
    hub = (CX, c[1] + 19)
    shine_ = add(come(t, (0, 0), (lit_ - 6, 0), (lit_ + 14, 0.9), (out - 2, 1.35, "out"), (out + 30, 0.85), (END, 0.8)), t.live(sway(0.08, 2)))
    halo(t, c, 205, "#ffc24a", 0.6, shine_, root)
    size = come(t, (0, 0.0), (out, 0.0, "out"), (out + 14, 1.03), (out + 27, 0.98), (out + 40, 1), (END, 1))
    # Two places on in a loop, for its colours alternate; it comes to that pace out of a rush.
    turn = add(come(t, (0, -330), (out, -330, "go"), (150, 0), (END, 0)), lambda f: 120 * (f - (END if t.enters else 0)) / END + 15)
    roll = add(come(t, (0, 0), (out, 0, "out"), (out + 10, 7), (out + 25, -6), (out + 40, 3), (out + 56, 0), (END, 0)), t.live(sway(2, 1, 0.25)))
    lay = come(t, (0, 100), (out, 128, "out"), (out + 12, 66), (out + 27, 116), (out + 42, 92), (out + 58, 100), (END, 100))

    def place(f, i):
        a = turn(f) + 360 / n * i
        x, y, q = 193 * size(f) * cos(a), lay(f) * size(f) * sin(a), roll(f)
        return hub[0] + x * cos(q) - y * sin(q), hub[1] + x * sin(q) + y * cos(q), sin(a)
    S, mats = 24, (enamel("#2f8cff"), enamel("#2fc98a"))
    beats = [out, *range(out + 2, 100, 3), *range(100, END, 5)] if t.enters else 5
    small = Glide([out, *[f for f in step if f > out]], yaw, 0) if t.enters else step

    def ring_of(front):
        for i in range(n):
            show = B(lambda f, i=i: 100 if (place(f, i)[2] > 0) == front and f >= (out if t.enters else 0) else 0, 1)
            l = t.layer("ring front" if front else "ring back", root, pivot=(0, 0), ip=out if t.enters else 0, d=B(lambda f, i=i: place(f, i)[:2], beats), o=show,
                        s=B(lambda f, i=i: (100 * (0.98 + 0.13 * place(f, i)[2]) * min(1, 0.3 + 0.7 * size(f)),) * 2, beats), r=(8, -7)[i % 2])
            brick(l, lambda f, i=i: View(yaw(f) + (-22, -36)[i % 2], PITCH_M + 6, c=(0, 0)), (-S, -S, -S, S, S, S), mats[i % 2], small, 1, w=14, gloss_=0.25)
    if t.enters:
        burst(t, root, c, 6, out, stars(17), power=205, up=0.75, spread_=170, dur=44, fall=0.55, seed=6, stagger=0.2)
    ring_of(False)
    l = t.layer("magnet", root)
    m.body(l, GOLD, () if t.enters else ((92, 156),), above=True)
    wire = ("#7a0f1c", "#a81526", "#e0222f", "#ff7f7a", "#ffe3dc")
    for s in (-1, 1):
        for y in (-m.leg + 68, -m.leg + 38):
            m.turn_of(l.group(d=B(lambda f, s=s, y=y: m.at(f, s * m.r, y, 0), m.step)), wire, thick=19, over=2)
        m.cap(l, s, red, 7)
    m.plate(l, GOLD, "1000", "#a81c37", 47, 88)

    # ---- the ruby: a cut stone that turns by one facet in a loop
    ruby = Mat(["#7a0633"] * 3, ["#ff8f92", "#f0123f", "#8e0036"], "#ffd9cf", "#5c0028", None, ["#6d0030", "#a80034", "#dd1040", "#f7304c", "#ff6a68", "#ffc2b4"])
    whirl = add(come(t, (0, -560), (lit_, -560, "go"), (146, 0), (END, 0)), lambda f: 60 * (f - (END if t.enters else 0)) / END + 12)
    beat = come(t, (0, 0.0), (lit_, 0.0, "out"), (lit_ + 15, 0.9), (out - 6, 0.98), (out - 1, 1.26, "out"), (out + 7, 0.88), (out + 18, 1.07), (out + 30, 1), (END, 1))
    float_ = t.live(sway(4))
    belt, table = [[(r * cos(60 * i), y, r * sin(60 * i)) for i in range(6)] for r, y in ((47, -8), (28, -39))]
    faces = [table, *[q for i in range(6) for q in ([belt[i], belt[(i + 1) % 6], table[(i + 1) % 6], table[i]], [belt[i], belt[(i + 1) % 6], (0, 60, 0)])]]
    stone = t.layer("ruby", root, ip=lit_ if t.enters else 0)
    glow(stone.group(pivot=c, d=B(lambda f: (0, float_(f)), 9), s=B(lambda f: (100 * beat(f),) * 2, 3)), c, 100, "#ff4d63", 0.75)
    solid3(stone, outward(faces), lambda f: View(whirl(f), 22, c=(c[0], c[1] + float_(f)), k=beat(f)), ruby, w=15, edge=3, edge_o=80, gain=1.25, level=0.42,
           step=[lit_, *range(lit_ + 3, out + 24, 4), *range(out + 28, END, 11)] if t.enters else 9)
    ring_of(True)

    if t.enters:
        # Sparks run together where the stone will be.
        for i, (x, y) in enumerate(((-78, -84), (74, -92), (-22, 118), (6, -122), (34, 124))):
            mote(t, [(c[0] + x, c[1] + y), (c[0] + 0.55 * x - 0.2 * y, c[1] + 0.55 * y + 0.2 * x), c], lit_ - 12 + 3 * i, lit_ + 8 + 3 * i, 7, ("#ffe27a", "#ffffff")[i % 2], parent=root)
        spark(t, 282, 120, 122, 36, parent=root, dur=40)
    else:
        spark(t, 282, 118, 30, 36, parent=root, dur=40)
        spark(t, 158, 384, 88, 36, parent=root, dur=40)
        spark(t, 372, 176, 136, 32, parent=root, dur=38)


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
