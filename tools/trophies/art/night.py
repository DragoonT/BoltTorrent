"""Night: one night shift (a mug that keeps you up), thirty nights (an owl)."""
from functools import cache

from acting import *  # noqa: F403
from art import trophy


def crescent(cx, cy, R, bite=0.62, rot=0.0):
    """A moon's crescent, open to the right."""
    a = 52
    x, y = cx + R * math.cos(math.radians(a)), R * math.sin(math.radians(a))
    r2 = R * 0.80
    d = math.sqrt(max(r2 * r2 - y * y, 0))
    c2 = x + d * 0.35
    b = math.degrees(math.atan2(y, x - c2))
    r2 = math.hypot(x - c2, y)
    p = join(arc(cx, cy, R, R, a, 360 - a, 8), arc(c2, cy, r2, r2, 360 - b, b, 6))
    return p.rot(rot, (cx, cy)) if rot else p


LEAFY = enamel("#4cae44")


COFFEE = "#4a210b"


COFFEE = "#4a210b"


COFFEE = "#4a210b"


COFFEE = "#4a210b"


@trophy("night_shift", fit=(0.98, (256, 490)))
def night_shift(t):
    """The moon nods off on the rim of the cup, topples into the coffee and shoots up again wide awake."""
    R, PERCH, WATER = 101, (170, 157), 284
    plunge, pop, out, home = 48, 72, 117, 135
    mx = keyed((0, 170), (10, 170), (20, 190), (24, 158, "out"), (29, 166, "in"), (plunge, 252), (60, 256), (out - 5, 256), (out, 262), (home, 170), (END, 170))
    my = keyed((0, 157), (30, 157), (36, 143, "in"), (plunge + 3, 440), (pop - 3, 470, "out"), (pop + 10, 170, "in"), (pop + 21, 226), (pop + 30, 198), (out - 7, 210), (out, 238, "out"),
               (out + 10, 161, "in"), (home, 157), (END, 157))
    turn = keyed((0, -12), (10, -12), (20, 4), (24, -24, "out"), (29, -16, "in"), (plunge + 3, 128, "hold"), (60, -12), (pop + 11, 7), (pop + 22, -8), (pop + 33, 5), (out, 3), (out + 9, -26),
                 (home, -10), (home + 7, -20), (home + 15, -8), (home + 24, -13), (home + 32, -12), (END, -12))
    flat = keyed((0, 0), (12, 0.04), (22, -0.03), (30, 0.07), (38, -0.07), (plunge, -0.15), (60, 0), (pop - 2, -0.16), (pop + 11, 0.02), (pop + 21, 0.13), (pop + 30, -0.05), (out - 7, 0.03), (out, 0.17),
                 (out + 6, -0.09), (home - 4, -0.05), (home + 3, 0.19), (home + 10, -0.08), (home + 18, 0.04), (home + 26, 0), (END, 0))
    nap = (lambda f: 0.022 * math.sin(TAU * 2 * f / END) * (1 - during(f, 8, home + 38, 8)))

    @cache
    def at(f):
        """Where the moon is, how flat it is, how it is turned."""
        q = flat(f) + nap(f)
        return mx(f), my(f) + R * (1 - 1 / (1 + q)), 1 + q, turn(f)

    def seen(f, x, y):
        """From the moon's own places to the cup's."""
        x0, y0, q, a = at(f)
        k, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        return x0 + (x * k - y * s) * q, y0 + (x * s + y * k) / q

    def own(f, x, y):
        x0, y0, q, a = at(f)
        k, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        u, v = (x - x0) / q, (y - y0) * q
        return u * k + v * s, -u * s + v * k

    # The cup rocks from one side of its foot to the other.
    rock = cache(lambda f: 7.5 * settle(f, plunge + 7, 1, 24, 0.06) * smooth((f - plunge) / 6) * (1 - smooth((f - pop + 8) / 10)) + 1.1 * math.sin(f * 0.72) * during(f, 59, pop + 2, 6)
                 + 5 * settle(f, pop + 9, 1, 26, 0.07) * smooth((f - pop) / 6) * (1 - smooth((f - out + 10) / 10))
                 - 6 * settle(f, home + 3, 1, 22, 0.075) * smooth((f - home + 2) / 5) * calm(f, 16) - 2.4 * during(f, 12, 28, 8))

    def tip(f):
        a = math.radians(rock(f))
        p = 46 if a > 0 else -46
        return p * (1 - math.cos(a)), -46 * abs(math.sin(a))
    dent = cache(lambda f: settle(f, plunge + 2, 0.11, 18, 0.10) * smooth((f - plunge + 2) / 4) * (1 - smooth((f - pop + 10) / 8)) + keyed((0, 0), (pop - 12, 0), (pop - 2, 0.09, "out"), (pop + 5, -0.08), (pop + 14, 0.03), (pop + 24, 0), (END, 0))(f)
                 + settle(f, home + 2, 0.07, 18, 0.11) * smooth((f - home) / 3) * calm(f, 12))
    ground(t, y=484, r=166)

    # Stars, thrown a little when it splashes.
    for i, (x, y, s, dx, dy) in enumerate(((398, 72, 25, 20, -14), (456, 158, 18, 22, 4), (318, 40, 14, 6, -10))):
        g = t.layer("star", pivot=(x, y), s=B(lambda f, i=i: (90 + 12 * math.sin(TAU * (2 * f / END + i / 3)) + 34 * settle(f, plunge + 7 + 2 * i, 1, 20, 0.09) * smooth((f - plunge - 2 * i) / 5) * calm(f),) * 2, 3),
                    r=B(lambda f, i=i: 10 * math.sin(TAU * (f / END + i / 3)) + 30 * settle(f, plunge + 9 + 2 * i, 1, 26, 0.06) * smooth((f - plunge) / 7) * calm(f), 3),
                    d=B(lambda f, i=i, dx=dx, dy=dy: tuple(v * (settle(f, plunge + 8 + 2 * i, 0.8, 24, 0.07) * smooth((f - plunge - 2 * i) / 6) + 0.5 * during(f, pop + 4, pop + 20, 6)) * calm(f) for v in (dx, dy)), 3))
        p = star(x, y, s, s * 0.48, 5, round_out=s * 0.16, round_in=1)
        g.stroke(p, "#9a6410", 12)
        g.fill(p, lin((x - s, y - s), (x + s, y + s), "#fffbe0", "#ffdf74", "#f3b63c"))

    l = t.layer("saucer", pivot=(256, 470), s=B(lambda f: (100 + 30 * max(0, dent(f)), 100 - 30 * dent(f)), 3))
    sau = ell(256, 452, 168, 27)
    l.stroke(sau.move(0, 8), BRONZE.dark, 16)
    l.stroke(sau, BRONZE.dark, 16)
    l.fill(sau.move(0, 8), BRONZE.lo)
    l.fill(sau, lin((90, 430), (420, 474), *BRONZE.fill))
    l.stroke(arc(256, 452, 158, 21, 12, 168, 6), BRONZE.hi, 4, o=90)
    l.fill(ell(256, 449, 108, 16), BRONZE.dark, o=60)

    root = pose(t, "cup", None, (256, 458), d=tip, r=rock, squash=dent)
    light = t.layer("moonlight", root, pivot=(0, 0), d=B(lambda f: (at(f)[0], min(at(f)[1], 270)), 3), o=B(lambda f: 100 * smooth((330 - at(f)[1]) / 80), 3))
    glow(light, (0, 0), 168, "#ffd66b", 0.36)
    l = t.layer("cup back", root)
    hand = spline((366, 310), (424, 300), (446, 348), (414, 400), (356, 408), closed=False)
    l.stroke(hand, BRONZE.dark, 41)
    l.stroke(hand, lin((360, 300), (446, 408), *BRONZE.fill), 24)
    l.stroke(hand.move(-2, -5), BRONZE.hi, 4.5, o=85)
    rim, cof = ell(256, 276, 126, 37), ell(256, 282, 111, 28)
    l.stroke(rim, BRONZE.dark, 15)
    l.fill(rim, lin((130, 260), (382, 296), *BRONZE.fill[::-1]))
    l.fill(cof, lin((150, 256), (360, 306), "#2a1006", "#642f12", "#9a5526"))
    l.stroke(cof, BRONZE.dark, 4)
    pool = t.layer("coffee", root).clip(cof)
    pool.stroke(arc(256, 284, 88, 19, 200, 300, 4), "#c98350", 5, o=80)
    for a, x in ((plunge, 254), (plunge + 8, 254), (pop, 256), (pop + 21, 256), (out, 262)):
        pool.stroke(Morph(lambda f, a=a, x=x: ell(x, 284, 26 + 104 * clamp((f - a) / 24) ** 0.7, 6 + 24 * clamp((f - a) / 24) ** 0.7), 3, a, a + 24), "#e2a56c", 5, o=B(lambda f, a=a: 90 * during(f, a - 1, a + 24, 6) if a <= f else 0, 3))
    for i, (x, y, r, a) in enumerate(((226, 284, 9, 55), (286, 278, 12, 59), (250, 292, 14, 63), (300, 292, 8, 66), (214, 290, 10, 67))):
        b = pool.group(pivot=(x, y), s=K((0, (0, 0), "hold"), (a, (0, 0), "out"), (a + 5, (108, 90)), (a + 7, (100, 84), "hold"), (a + 8, (0, 0)), (END, (0, 0))))
        b.fill(ell(x, y, r), "#c98350")
        b.stroke(ell(x, y, r), "#f3c795", 3.4)
        b.fill(ell(x - r * 0.35, y - r * 0.35, r * 0.28), "#ffffff")

    # Thin steam, blown away by the splash.
    for i, (x, h, ph, w) in enumerate(((286, 184, 0.0, 17), (344, 140, 0.45, 13))):
        def wisp(f, x=x, h=h, ph=ph, w=w):
            mid = [(x + (5 + 24 * k) * math.sin(TAU * (0.95 * k - 2 * f / END + ph)), 278 - h * k, w * math.sin(math.pi * k ** 0.8) ** 0.8 + 0.5) for k in (0, 0.18, 0.38, 0.58, 0.8, 1)]
            return spline(*[(a - c, b) for a, b, c in mid], *[(a + c, b) for a, b, c in mid[::-1]])
        s = t.layer("steam", root, o=B(lambda f: 100 - 100 * during(f, 38, home + 16, 12), 4))
        mo = Morph(wisp, 5)
        s.fill(mo, lin((x, 278), (x, 278 - h), (0, "#dfe8ff", 0.05), (0.22, "#f3f6ff", 0.78), (0.6, "#f3f6ff", 0.52), (1, "#eef3ff", 0)))

    # A crown of coffee round the place where it went in: its far side, then its near one.
    tall = keyed((0, 0), (plunge - 2, 0, "out"), (plunge + 6, 1), (plunge + 9, 0.95, "in"), (plunge + 20, 0), (END, 0))
    wide = keyed((0, 0.6), (plunge - 2, 0.6, "out"), (plunge + 20, 1.05), (END, 1.05))

    def crown(y, w, n, high, ph, bow):
        def path(f):
            pts = [(256 - w * wide(f), y)]
            for i in range(2 * n - 1):
                k = 2 * (i + 1) / (2 * n) - 1
                tooth = i % 2 == 0
                rise = high * (0.84 + 0.22 * math.sin(ph + 2.3 * i)) * (1 - 0.25 * k * k) if tooth else high * 0.34
                x = 256 + w * wide(f) * k * (1 + (0.34 if tooth else 0.12) * tall(f))
                base = y + bow * (1 - k * k)
                if tooth:
                    s = 7 + 3 * tall(f)
                    pts += [(x - s, base - rise * tall(f) + s), (x, base - rise * tall(f) - s * 0.4), (x + s, base - rise * tall(f) + s)]
                else:
                    pts.append((x, base - rise * tall(f)))
            return spline(*pts, (256 + w * wide(f), y), (256 + w * 0.55 * wide(f), y + bow + 8), (256 - w * 0.55 * wide(f), y + bow + 8))
        return Morph(path, 2, plunge - 2, plunge + 20)
    far = crown(276, 92, 4, 118, 0.6, -8)
    g = t.layer("splash far", root, ip=plunge - 1, op=plunge + 20)
    g.stroke(far, COFFEE, 15)
    g.fill(far, lin((256, 150), (256, 286), "#b87440", "#8a4c22", "#5b2c12"))

    # Drops: thrown wide by the plunge, and to both sides when it shoots up.
    brown = drops(9, "#e8b27a", "#7a3c16")
    burst(t, root, (256, 262), 10, plunge - 1, brown, power=246, up=0.42, spread_=132, dur=40, seed=21, stagger=0.7, fall=0.9, turn=0)
    for s in (-1, 1):
        burst(t, root, (256 + s * 50, 272), 4, pop - 1, brown, power=165, up=0.62, spread_=44, lead=-90 + s * 36, dur=34, seed=8 + s, stagger=0.4, fall=0.9, turn=0)
        burst(t, root, (256 + s * 40, 272), 2, out + 1, brown, power=120, up=0.7, spread_=30, lead=-90 + s * 34, dur=30, seed=14 + s, stagger=1, fall=0.9, turn=0)

    moon = t.null("moon", root, pivot=(0, 0), d=B(lambda f: at(f)[:2], 1), s=B(lambda f: (100 * at(f)[2], 100 / at(f)[2]), 1))
    m = t.layer("moon", moon, pivot=(0, 0), r=B(lambda f: at(f)[3], 1))

    def dry(f):
        """All that is over the coffee."""
        x = at(f)[0]
        edge = [(700, -500), (700, WATER), (x + 92, WATER), (x + 60, WATER + 13), (x, WATER + 18), (x - 60, WATER + 13), (x - 92, WATER), (-300, WATER), (-300, -500)]
        return poly(*[own(f, *p) for p in edge])
    m.clip(Morph(dry, 1, 28, home))
    c = (22, 0)
    shape = crescent(*c, R)
    gold = Mat(["#9a6410", "#c98f28", "#9a6410"], ["#fff4b8", "#ffdf74", "#f3b63c"], "#fffce6", "#c4811a")
    m.stroke(shape, gold.dark, 16)
    body(m, shape, gold, w=7, edge=7)
    for x, y, r in ((-14, -68, 9), (-34, 62, 11), (24, 82, 6)):
        m.fill(ell(x, y, r), "#e0a338", o=70)
        m.stroke(arc(x, y, r - 2, r - 2, 20, 160, 3), "#fffbe0", 3, o=85)
    # Its face: asleep; then not at all.
    ink = "#5a3208"
    awake = keyed((0, 0), (20, 0), (23, 0.42), (28, 0), (36, 0), (41, 1.2), (47, 1), (pop, 1.24), (pop + 12, 1), (96, 1), (98, 0), (101, 1.08), (106, 1), (home, 1.12), (home + 6, 1), (home + 16, 0.6), (home + 22, 0.7), (home + 34, 0), (END, 0))
    look = K((0, (0, 0)), (pop + 12, (0, 0), "go"), (pop + 16, (6, 1)), (pop + 26, (6, 1), "go"), (pop + 32, (-6, 0)), (out - 6, (-6, 0)), (out, (-5, -4)), (home, (4, 4)), (home + 12, (3, 5)), (END, (0, 0)))
    nod = B(lambda f: (2 * math.sin(TAU * 2 * f / END), 0), 6)
    face = m.group(d=nod)
    for i, x in enumerate((-55, -13)):
        face.stroke(arc(x, -14, 13, 11, 14, 166, 4), ink, 7, o=B(lambda f: 100 if awake(f) < 0.16 else 0, 1))
        e = face.group(pivot=(x, -10), s=B(lambda f: (100 * min(1.12, 0.8 + 0.2 * awake(f)), 100 * max(0.1, awake(f))), 1), o=B(lambda f: 100 if awake(f) >= 0.16 else 0, 1))
        e.stroke(ell(x, -10, 18.5, 20), ink, 7)
        e.fill(ell(x, -10, 18.5, 20), lin((x, -30), (x, 10), "#ffffff", "#ffffff", "#dfe6f6"))
        pu = e.group(pivot=(x, -9), d=look, s=K((0, (100, 100)), (36, (64, 64)), (pop, (64, 64)), (pop + 14, (108, 108)), (home, (100, 100)), (END, (100, 100))))
        pu.fill(ell(x, -9, 9.5, 10.5), "#2c1503")
        pu.fill(ell(x - 3.4, -13, 3.8), "#ffffff")
        face.fill(ell(x + (-7 if i == 0 else 5), 17, 9, 5.5), "#ff8a5c", o=62)
    mouth_ = keyed((0, 0), (36, 0), (41, 1), (plunge, 1), (pop - 2, 1.25), (pop + 14, 1), (home, 1.1), (home + 14, 0.7), (home + 28, 0), (END, 0))
    face.stroke(arc(-34, 14, 8, 6, 20, 160, 3), ink, 5.5, o=B(lambda f: 100 if mouth_(f) < 0.2 else 0, 1))
    g = face.group(pivot=(-34, 17), s=B(lambda f: (100 * max(0.1, mouth_(f)),) * 2, 2), o=B(lambda f: 100 if mouth_(f) >= 0.2 else 0, 1))
    grin = Path([(-47, 14, -48, 20, -40, 15), (-21, 14, -28, 15, -20, 20), (-34, 34, -24, 34, -44, 34)])
    g.stroke(grin, ink, 7)
    g.fill(grin, "#7a1f12")
    g.fill(ell(-34, 29, 7, 4), "#ff7d6b")

    # The foam it comes up with, till the landing throws it off.
    def foam(g):
        puffs = [ell(-30, 6, 17, 15), ell(31, 8, 16, 14), ell(-10, -9, 20, 18), ell(16, -6, 18, 16), ell(0, 9, 34, 13)]
        g.stroke(puffs, "#a9743f", 14)
        for p in puffs:
            x0, y0, x1, y1 = p.bbox()
            g.fill(p, lin((x0, y0), (x1 - 6, y1), "#ffffff", "#fff6e6", "#f0d5b0"))
        g.fill(ell(-14, -15, 7, 4.5, -24), "#ffffff")
    off = home + 2
    top_ = (4, -R + 1)
    cap = m.group(pivot=(0, 0), d=top_, r=B(lambda f: -9 - 0.5 * (turn(max(0, f - 3)) - turn(f)), 2), s=B(lambda f: (100 + 22 * flat(max(0, f - 2)),) * 2, 3), o=K((0, 0, "hold"), (60, 100, "hold"), (off, 0, "hold"), (END, 0)))
    foam(cap)

    near = crown(286, 100, 5, 84, 2.0, 16)
    g = t.layer("splash near", root, ip=plunge - 1, op=plunge + 20)
    g.stroke(near, COFFEE, 15)
    g.fill(near, lin((256, 200), (256, 312), "#f3c48e", "#c98046", "#8a4c22"))
    g.stroke(near.inset(8), "#ffe2bd", 3, o=60)
    # The ring where it floats.
    collar = t.layer("ring", root, pivot=(0, 0), d=B(lambda f: (at(f)[0], WATER), 2), o=B(lambda f: 100 * during(f, pop - 1, out + 6, 4), 2))

    def round_it(f):
        x0, y0, q, _ = at(f)
        half = q * math.sqrt(max(30 ** 2, R * R - min(R, (WATER - y0) * q) ** 2)) + 6
        return arc(0, 0, half, 19, 0, 180, 4)
    ring_ = Morph(round_it, 2, pop - 2, out + 6)
    collar.stroke(ring_, "#8a4c22", 13)
    collar.stroke(ring_, "#f3c48e", 6)

    fo = t.layer("foam", root, pivot=(0, 0), d=B(lambda f: (keyed((off, seen(off, *top_)[0]), (off + 24, 262))(f), keyed((off, seen(off, *top_)[1], "out"), (off + 7, 50, "in"), (off + 24, 296))(f)), 2, off, off + 24), ip=off, op=off + 24,
                 r=B(lambda f: -20 + 6 * (f - off), 3, off, off + 24), s=K((off, (100, 100)), (off + 17, (88, 88)), (off + 24, (40, 40))))
    foam(fo)
    front = t.layer("cup", root)
    cup_ = join(arc(256, 276, 126, 37, 180, 0, 6), spline((382, 276, 0), (376, 370), (334, 438), (296, 452, 0), closed=False), arc(256, 452, 40, 8, 0, 180, 4),
                spline((216, 452, 0), (178, 438), (136, 370), (130, 276, 0), closed=False))
    front.stroke(join(arc(256, 276, 126, 37, 90, 0, 3), spline((382, 276, 0), (376, 370), (334, 438), (296, 452, 0), closed=False), arc(256, 452, 40, 8, 0, 180, 4),
                      spline((216, 452, 0), (178, 438), (136, 370), (130, 276, 0), closed=False), arc(256, 276, 126, 37, 180, 90, 3), closed=False), BRONZE.dark, 16)
    front.fill(cup_, lin((130, 276), (382, 300), *round_bands(BRONZE)))
    front.fill(cup_, lin((256, 286), (256, 456), (0, BRONZE.hi, 0.2), (0.4, BRONZE.lo, 0), (1, BRONZE.dark, 0.6)))
    glaze = join(arc(256, 299, 119, 34, 180, 0), spline((375, 299), (356, 380), (326, 418), (256, 435), (186, 418), (156, 380), (137, 299), closed=False))
    front.fill(glaze, lin((136, 310), (366, 370), "#262a7f", "#536ecb", "#34328e", "#21195f", "#4840a6"))
    for i, (x, y) in enumerate(((178, 352), (199, 392), (309, 396), (335, 340), (322, 372))):
        front.fill(spark_path(9 + i % 2 * 4).move(x, y), "#fff1c1", o=B(wave(28, 2, i / 5, 72), 5))
    em = crescent(250, 384, 36, rot=-24)
    front.stroke(em.move(2, 4), BRONZE.lo, 12, o=50)
    front.stroke(em, BRONZE.dark, 12)
    front.fill(em, lin((214, 348), (286, 420), "#fffbe0", "#ffdf74", "#f3b63c"))
    st = star(283, 370, 14, 6.5, 5, round_out=2)
    front.stroke(st, BRONZE.dark, 9)
    front.fill(st, "#fff0a8")
    lip = join(arc(256, 276, 126, 37, -16, 196, 6), arc(256, 282, 111, 28, 196, -16, 6))
    front.stroke(arc(256, 276, 126, 37, 0, 180, 6), BRONZE.dark, 15)
    front.fill(lip, lin((130, 260), (382, 296), *BRONZE.fill[::-1]))
    front.stroke(arc(256, 282, 111, 28, -16, 196, 6), BRONZE.dark, 4)
    front.stroke(arc(256, 278, 119, 33, 14, 166, 6), BRONZE.hi, 4.4, o=95)
    shine(front, cup_, cup_.bbox(), 14, 44, 0.7)
    shine(front, cup_, cup_.bbox(), 142, 176, 0.7)
    spark(t, 352, 420, 88, 36, parent=root)
    spark(t, 132, 92, 146, 34, dur=32)


@trophy("night_owl", fit=(0.97, (256, 490)))
def owl(t):
    ground(t, y=484, r=120, o=24)
    moon = t.layer("moon", pivot=(256, 190))
    glow(moon, (256, 200), 240, "#b9ccff", 0.4)
    moon.fill(ell(256, 200, 196), rad((220, 150), 290, (0, "#4a5fa8"), (0.6, "#2f3f7d"), (1, "#222e60")), o=85)
    moon.stroke(ell(256, 200, 192), "#8aa0e0", 5, o=50)
    for i, (x, y, r) in enumerate(((104, 130, 5), (410, 110, 6), (140, 290, 4), (398, 270, 4), (330, 40, 5), (184, 46, 4))):
        g = moon.group(pivot=(x, y), s=B(lambda f, i=i: (70 + 50 * math.sin(TAU * (2 * f / END + i * 0.3)),) * 2, 6))
        g.fill(spark_path(r * 3).move(x, y), "#e9f0ff")
    wood = enamel("#8a5a34")
    aurora(t, 200, 190, "#8faeff")
    br = t.layer("branch")
    b = spline((48, 440), (150, 428), (256, 436), (372, 426), (468, 438), (470, 458), (372, 452), (256, 464), (150, 456), (50, 464))
    tw = spline((390, 432), (424, 396), (440, 388), (444, 402), (420, 436))
    for p in (tw, b):
        br.stroke(p, wood.dark, 16)
        body(br, p, wood, ang=84, w=6, edge=5)
    for x, y, a in ((446, 376, 38), (84, 424, -30)):
        q = leaf(x, y + 10, a, 44, 26)
        br.stroke(q, LEAFY.dark, 13)
        body(br, q, LEAFY, w=5, edge=3)
    breath = (lambda f: math.sin(TAU * 2 * f / END))
    ruff = (lambda f: smooth((f - 100) / 8) * (1 - smooth((f - 136) / 14)))
    root = t.null("owl", pivot=(256, 436), s=B(lambda f: (100 + 1.4 * breath(f) + 4 * ruff(f), 100 - 1.2 * breath(f) - 2 * ruff(f)), 4))
    sil = SILVER
    tail = t.layer("tail", root)
    for dx in (-22, 0, 22):
        p = poly((256 + dx - 15, 424), (256 + dx + 15, 424), (256 + dx * 1.2 + 14, 488, 13), (256 + dx * 1.2 - 14, 488, 13), r=3)
        tail.stroke(p, sil.dark, 13)
        body(tail, p, sil, w=5, edge=4)
    bd = t.layer("body", root)
    shape = spline((256, 120), (342, 152), (376, 262), (362, 372), (304, 432), (208, 432), (150, 372), (136, 262), (170, 152))
    bd.stroke(shape, sil.dark, 16)
    bd.fill(shape, lin((136, 160), (376, 200), *round_bands(sil)))
    bd.fill(shape, lin((256, 200), (256, 440), (0, "#1d2740", 0), (1, "#1d2740", 0.5)))
    bd.stroke(shape, sil.dark, 8)
    belly = t.layer("belly", root)
    bel = spline((256, 244), (318, 262), (330, 336), (300, 408), (256, 424), (212, 408), (182, 336), (194, 262))
    belly.clip(bel)
    belly.fill(bel, lin((256, 240), (256, 424), "#f7faff", "#dfe7f2", "#aab7cc"))
    for r in range(5):
        for c_ in range(-3, 4):
            x = 256 + c_ * 34 + (17 if r % 2 else 0)
            y = 282 + r * 30
            p = Path([(x - 17, y - 8) * 3, (x, y + 19, x - 16, y + 14, x + 16, y + 14), (x + 17, y - 8) * 3], False)
            belly.stroke(p, "#7685a3", 5.5)
            belly.stroke(p.move(0, -5), "#ffffff", 3, o=85)
    bel2 = t.layer("belly edge", root)
    bel2.stroke(bel, "#5c6a86", 5, o=70)
    for s in (-1, 1):
        w = t.layer("wing", root, pivot=(256 + s * 106, 236), r=B(lambda f, s=s: s * (-3 * breath(f) - 34 * ruff(f) * (0.75 + 0.25 * math.sin(TAU * f / 12))), 2))
        base = [(256 + s * 92, 214), (256 + s * 132, 240), (256 + s * 146, 312), (256 + s * 122, 392), (256 + s * 96, 420, 0), (256 + s * 92, 350), (256 + s * 80, 280)]
        p = spline(*base)
        w.stroke(p, sil.dark, 16)
        body(w, p, sil, w=6, edge=6, ang=40)
        for k in range(3):
            q = spline((256 + s * 86, 296 + k * 36), (256 + s * 110, 314 + k * 34), (256 + s * (136 - k * 8), 300 + k * 34), closed=False)
            w.stroke(q, sil.dark, 6, o=75)
            w.stroke(q.move(0, -5), "#ffffff", 3, o=70)
    for s in (-1, 1):
        for k in (-1, 0, 1):
            f_ = t.layer("claw", root) if k == -1 else f_
            q = ell(256 + s * 40 + k * 15, 438, 9.5, 14)
            f_.stroke(q, GOLD.dark, 12)
            body(f_, q, GOLD, w=4, edge=0.1, hi=0, lo=0)
    # The head turns on one side to hear better.
    tilt = keyed((0, 0), (18, 0), (42, -21), (84, -21), (104, 8), (124, 0), (END, 0))
    head = t.null("head", root, pivot=(256, 190), r=B(lambda f: tilt(f), 3), d=B(lambda f: (tilt(f) * 0.5, abs(tilt(f)) * 0.2 - 6 * ruff(f)), 3))
    h = t.layer("head", head)
    hs = spline((132, 64, 0), (190, 92), (256, 100), (322, 92), (380, 64, 0), (376, 132), (374, 196), (330, 254), (256, 270), (182, 254), (138, 196), (136, 132))
    h.stroke(hs, sil.dark, 16)
    h.fill(hs, lin((136, 80), (376, 120), *round_bands(sil)))
    h.stroke(hs.inset(7), lin((136, 70), (330, 250), (0, "#ffffff", 1), (0.6, "#ffffff", 0)), 5)
    for s in (-1, 1):
        ear = spline((256 + s * 112, 82, 0), (256 + s * 76, 98), (256 + s * 58, 108), (256 + s * 94, 118))
        h.fill(ear, "#5c6a86", o=80)
    h.stroke(hs, sil.dark, 8)
    disc = spline((256, 140), (300, 116), (350, 140), (360, 194), (316, 240), (256, 232), (196, 240), (152, 194), (162, 140), (212, 116))
    h.stroke(disc, "#5c6a86", 7)
    h.fill(disc, lin((160, 110), (350, 240), "#ffffff", "#eef3f9", "#c6d1e0"))
    blink = (lambda f: 1 - smooth((f - 60) / 4) * (1 - smooth((f - 66) / 5)) - smooth((f - 150) / 4) * (1 - smooth((f - 156) / 5)))
    for s in (-1, 1):
        x, y = 256 + s * 53, 178
        wide = (lambda f: 1 + 0.10 * ruff(f))
        e = t.layer("eye", head, pivot=(x, y), s=B(lambda f: (100 * wide(f), 100 * wide(f) * max(blink(f), 0.05)), 2))
        e.fill(ell(x, y, 47), "#27314a")
        e.fill(ell(x, y, 40), rad((x - 8, y - 12), 56, (0, "#fff8b0"), (0.45, "#ffd02e"), (1, "#f08a0c")))
        e.stroke(ell(x, y, 33), "#d8700a", 3, o=55)
        e = e.group(d=K((0, (0, 0)), (21, (-6, 2)), (40, (-6, 2)), (54, (5, -4)), (107, (5, -4)), (132, (0, 0))))
        e.fill(ell(x + s * -3, y, 22), "#14121f")
        e.fill(ell(x - 13, y - 14, 10.5), "#ffffff")
        e.fill(ell(x + 9, y + 12, 5), "#ffffff", o=85)
    bk = t.layer("beak", head)
    p = Path([(256, 182, 244, 184, 268, 184), (274, 206, 276, 194, 270, 220), (256, 240, 260, 234, 252, 234), (238, 206, 242, 220, 236, 194)])
    bk.stroke(p, GOLD.dark, 14)
    body(bk, p, GOLD, w=5, edge=4)
    for a, b in ((14, 48), (124, 162)):
        shine(h, hs, hs.bbox(), a, b, 0.6)
    spark(t, 172, 104, 4, 42, parent=head)
    spark(t, 352, 330, 74, 38, parent=root)
    spark(t, 338, 108, 132, 38, parent=head)
