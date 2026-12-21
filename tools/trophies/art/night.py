"""Night: one night shift (a mug that keeps you up), thirty nights (an owl).

The sleepy moon falls into the coffee and comes up wide awake; the owl turns its head right round."""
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


PLUME = Mat(["#34458f", "#5568b8", "#34458f"], ["#ffffff", "#dfe8ff", "#a9bcf2"], "#ffffff", "#5f78c8")
WING = Mat(["#27357c", "#3f55b4", "#27357c"], ["#93aefc", "#5b79e6", "#3a50b8"], "#dbe5ff", "#2c3c94")


@trophy("night_owl", fit=(0.97, (256, 490)))
def night_owl(t):
    """The owl's head goes right round on a body that does not stir; then it ruffles up into a ball, shakes and smooths down."""
    HX, HY, HW, HH = 256, 160, 121, 93
    puffed, smooth_ = 104, 134
    yaw = cache(keyed((0, 0), (10, 0), (23, -27, "go"), (43, 172), (52, 187, "go"), (74, 380), (83, 355), (92, 360), (END, 360)))
    puff = cache(keyed((0, 0), (91, 0), (101, -0.10, "out"), (108, 1.12), (114, 0.94), (120, 1), (smooth_, 0.97, "io"), (150, -0.07), (158, 0.02), (165, 0), (END, 0)))
    shake = (lambda f: math.sin((f - 108) * 0.72) * during(f, 107, smooth_ + 8, 7))
    breath = (lambda f: math.sin(TAU * 2 * f / END) * (1 - during(f, 90, 160, 10)))
    down = cache(keyed((0, 0), (90, 0), (101, 0.17, "out"), (108, -0.07), (115, 0.015), (122, 0), (smooth_ + 2, 0), (148, 0.05), (158, -0.015), (166, 0), (END, 0)))

    halo(t, (256, 232), 236, "#8fa6ff", 0.30, beat=lambda f: 1 + 0.06 * math.sin(TAU * f / END) + 0.10 * during(f, 104, 140, 10))
    for i, (x, y, r) in enumerate(((66, 126, 15), (448, 96, 18), (462, 236, 11), (48, 262, 10))):
        g = t.layer("star", pivot=(x, y), s=B(lambda f, i=i: (82 + 24 * math.sin(TAU * (2 * f / END + i * 0.27)) - 80 * during(f, 103, 146, 7) * (i > 1),) * 2, 4), r=B(lambda f, i=i: 12 * math.sin(TAU * (f / END + i * 0.3)), 6))
        g.fill(spark_path(r * 1.5, 0.3).move(x, y), "#e4ebff")
    ground(t, y=486, r=120, o=22)

    root = pose(t, "owl", None, (256, 436), r=lambda f: 1.9 * shake(f), squash=lambda f: down(f) + 0.012 * breath(f), lean=lambda f: 0.02 * shake(f + 1))
    tail = t.layer("tail", root, pivot=(256, 420), r=B(lambda f: -7 * shake(f - 2), 2), s=B(lambda f: (100 + 45 * max(0, puff(f)), 100), 3))
    for dx in (-24, 24, 0):
        p = poly((256 + dx - 17, 410), (256 + dx + 17, 410), (256 + dx * 1.2 + 16, 488, 15), (256 + dx * 1.2 - 16, 488, 15), r=3)
        tail.stroke(p, WING.dark, 14)
        body(tail, p, WING, w=6, edge=4)

    wood = enamel("#8a5a34")
    dip = (lambda f: 1.6 * during(f, 97, 104, 4) - 1.2 * settle(f, 106, 1, 16, 0.09) * smooth((f - 105) / 3) * calm(f))
    br = t.layer("branch", pivot=(48, 446), r=B(dip, 2))
    b = spline((48, 440), (150, 428), (256, 436), (372, 426), (468, 438), (470, 458), (372, 452), (256, 464), (150, 456), (50, 464))
    tw = spline((390, 432), (430, 402), (448, 394), (452, 408), (424, 438))
    for p in (tw, b):
        br.stroke(p, wood.dark, 16)
        body(br, p, wood, ang=84, w=6, edge=5)
    for i, (x, y, a) in enumerate(((452, 396, 34), (84, 434, -30))):
        g = br.group(pivot=(x, y), r=B(lambda f, i=i: 3 * math.sin(TAU * (f / END + 0.3 * i)) + 13 * settle(f, 106 + 2 * i, 1, 18, 0.07) * smooth((f - 104) / 4) * calm(f), 3))
        q = leaf(x, y, a, 46, 27)
        g.stroke(q, LEAFY.dark, 13)
        body(g, q, LEAFY, w=5, edge=3)

    # The body: smooth, or a ball of feathers. The ball waits, small, behind the belly.
    def ball_of(n, rx, ry, deep=0.80):
        pts = []
        for i in range(2 * n):
            a = TAU * i / (2 * n) - math.pi / 2
            a += 0.10 * math.cos(a)
            q = (1.0 + 0.04 * math.sin(2.4 * i)) if i % 2 else deep
            pts.append((256 + rx * q * math.cos(a), 300 + ry * q * math.sin(a)))
        return spline(*pts, k=0.42)

    def big(f, least=0.30):
        p = max(0.0, puff(f))
        return 100 * lerp(least, 1, p), 100 * lerp(least, 1, p)
    bd = t.layer("body", root)
    m = spline(*[(256 + 98 * math.copysign(abs(math.cos(a)) ** 0.86, math.cos(a)) * (1 - 0.10 * math.sin(a)), 298 + 138 * math.copysign(abs(math.sin(a)) ** 0.9, math.sin(a)))
                 for a in (TAU * i / 12 for i in range(12))])
    bd.stroke(m, PLUME.dark, 17)
    bd.fill(m, lin((256, 130), (256, 450), "#c9d6fb", "#9fb3ee", "#7088d6"))
    back = t.layer("ruff back", root, pivot=(256, 340), s=B(big, 2, 90, 166), r=B(lambda f: 2.5 * shake(f - 1), 2, 104, 146), ip=100, op=152)
    m = ball_of(15, 212, 166, 0.84).move(0, 4)
    back.stroke(m, PLUME.dark, 17)
    back.fill(m, lin((256, 140), (256, 450), "#9fb3ee", "#7088d6", "#4d66bf"))
    bel = spline((256, 236), (312, 256), (326, 336), (298, 408), (256, 424), (214, 408), (186, 336), (200, 256))
    bits = [Path([(x - 13, y - 7) * 3, (x, y + 11, x - 11, y + 9, x + 11, y + 9), (x + 13, y - 7) * 3], False)
            for r, n in enumerate((2, 3, 4, 3, 2)) for x, y in ((256 + 32 * (c - (n - 1) / 2), 284 + 27 * r) for c in range(n))]

    def draw_belly(t0, t1):
        g = t.layer("belly", root, pivot=(256, 330), s=B(lambda f: (100 + 38 * puff(f), 100 + 7 * puff(f)), 2, 90, 166), ip=t0, op=t1)
        if t0:
            # The one before the wings comes out from between them, and goes back there.
            def gap(f):
                w = 45 + 120 * max(0, puff(f))
                return poly((256 - w, 200), (256 + w, 200), (256 + w, 460), (256 - w, 460))
            g.clip(Morph(gap, 1, t0, t1))
        g.stroke(bel, "#7f95dc", 9)
        g.fill(bel, lin((256, 236), (256, 424), "#fffdf6", "#fbeed6", "#e6c79c"))
        g.stroke(bits, "#b98a5a", 6.5)
    draw_belly(0, END)

    # Wings: three long feathers under a short cover, opening like a fan.
    for s in (-1, 1):
        px, py = 256 + s * 83, 222
        for k, (long, rest, fan) in enumerate(((178, -4, 37), (190, 0, 26), (188, 5, 14), (118, 0, 24))):
            def way(f, s=s, rest=rest, fan=fan, k=k):
                p = puff(max(0, f - (1 if k < 3 else 0)))
                return s * (rest - fan * p - (4 - 0.5 * k) * during(f, 106, smooth_ + 6, 6) * math.sin(f * 0.72 + 0.7 * k))
            w = t.layer("wing", root, pivot=(px, py), r=B(way, 2, 90, 168), d=B(lambda f, s=s: (s * 34 * max(0, puff(f)), -4 * max(0, puff(f))), 2, 90, 168))
            fe = spline(*[(px + s * x, py + y) for x, y in ((-20, 2), (8, -16), (34, 14), (40, long * 0.5), (26, long * 0.86), (6, long), (-12, long * 0.84), (-24, long * 0.45))])
            w.stroke(fe, WING.dark, 15)
            body(w, fe, WING, w=6, edge=5, ang=66)
            if k == 3:
                rows = [spline(*[(px + s * x, py + y) for x, y in ((-14, y0), (-2, y0 + 14), (10, y0 + 2), (20, y0 + 13), (32, y0 - 4))], closed=False) for y0 in (30, 60)]
                w.stroke(rows, WING.dark, 5.5, o=75)
                w.stroke([q.move(0, -5) for q in rows], "#c3d2ff", 3, o=80)
            else:
                w.stroke(spline((px + s * 10, py + 40), (px + s * 12, py + long * 0.6), (px + s * 6, py + long - 18), closed=False), WING.dark, 4.5, o=55)
    # In front of the wings it is all chest.
    ruff = (lambda f: 2.2 * shake(f + 1))
    chest = t.layer("ruff", root, pivot=(256, 340), s=B(lambda f: big(f, 0.16), 2, 90, 166), r=B(ruff, 2, 104, 146), ip=102, op=147)
    m = ball_of(11, 158, 140)
    chest.stroke(m, PLUME.dark, 17)
    chest.fill(m, lin((190, 170), (300, 440), "#ffffff", "#e6edff", "#a9bcf2"))
    draw_belly(102, 147)
    for s in (-1, 1):
        f_ = t.layer("claw", root)
        for k in (-1, 1, 0):
            q = ell(256 + s * 42 + k * 16, 440, 10.5, 15)
            f_.stroke(q, GOLD.dark, 13)
            body(f_, q, GOLD, w=4, edge=0.1, hi=0, lo=0)

    def fluff(g, i):
        k = 0.85 + 0.25 * (i % 3) / 2
        q = spline((0, 21, 0), (10, 5), (11, -13), (1, -24), (-9, -14), (-10, 4)).scale(k, c=(0, 0))
        quill = spline((-4 * k, 33 * k), (0, 20 * k), (1, -10 * k), closed=False)
        g.stroke(quill, PLUME.dark, 9)
        g.stroke(q, PLUME.dark, 10)
        g.fill(q, lin((0, -22), (0, 20), "#ffffff", "#e6edff", "#b4c5f5"))
        g.stroke(quill, "#7f95dc", 3.4)
    burst(t, None, (256, 230), 8, 103, fluff, power=218, up=0.86, spread_=236, dur=56, seed=4, stagger=0.6, fall=0.35, turn=170)

    # ---- the head: a ball that turns ---------------------------------------------------------------
    head = pose(t, "head", root, (256, 236), d=lambda f: (0, -9 * during(f, 12, 92, 12) + 90 * down(f) + 30 * max(0, puff(f)) - 2 * breath(f)),
                r=lambda f: -10 * shake(f - 1.5) + 4 * during(f, 12, 26, 8) - 5 * during(f, 70, 88, 9), k=lambda f: 1 + 0.09 * max(0, puff(f)), squash=lambda f: 0.5 * down(f))

    def half(y):
        """How wide the head is, y above or below its middle."""
        return HW * max(0.0, 1 - abs(y / HH) ** 2.5) ** (1 / 2.5)

    def on(f, x, y, back=0):
        """A point of the face, or of the nape, where the turn has taken it; past the edge it waits there."""
        a0 = math.degrees(math.asin(clamp(x / max(1, half(y)), -1, 1)))
        a = (a0 + yaw(f) + back + 180) % 360 - 180
        a = math.radians(clamp(a, -90, 90))
        return HX + half(y) * math.sin(a), HY + y + 9 * (math.cos(a) - math.cos(math.radians(a0)))
    cos = (lambda f, a=0: math.cos(math.radians(yaw(f) + a)))
    sin = (lambda f, a=0: math.sin(math.radians(yaw(f) + a)))
    T0, T1 = 8, 94

    # An ear tuft: one shape, carried round and leaning out from the middle.
    ear, inner = (spline((HX - 25 * k, HY - 54), (HX - 15 * k, HY - 92), (HX, HY - 130 + 26 * (1 - k), 0), (HX + 15 * k, HY - 92), (HX + 25 * k, HY - 54), (HX, HY - 54 + 16 * k)) for k in (1, 0.5))
    front = {s: B(lambda f, s=s: 100 if cos(f, 52 * s) >= 0 else 0, 1) for s in (-1, 1)}
    behind = {s: B(lambda f, s=s: 0 if cos(f, 52 * s) >= 0 else 100, 1) for s in (-1, 1)}

    def tuft(g, s, o):
        return g.group(pivot=(HX, HY - 54), d=B(lambda f: (82 * sin(f, 52 * s), 7 * cos(f, 52 * s)), 2, T0, T1), r=B(lambda f: 17 * sin(f, 52 * s), 2, T0, T1),
                       s=B(lambda f: (100 * (0.62 + 0.38 * abs(cos(f, 52 * s))), 100), 2, T0, T1), o=o)
    h = t.layer("head back", head)
    for s in (-1, 1):
        g = tuft(h, s, behind[s])
        g.stroke(ear, PLUME.dark, 25)
        g.fill(ear, lin((HX, HY - 128), (HX, HY - 34), "#465fc4", "#6680dc", "#7f98ee"))

    def beak(f):
        c, n = cos(f), sin(f)
        x, w_, tip_ = HX + 112 * n, 18 * max(abs(c), 0.62), HX + 141 * n
        y = HY + 6 * (c - 1)
        return Path([(x, y - 2, x - w_ * 0.6, y, x + w_ * 0.6, y), (lerp(x, tip_, 0.5) + w_, y + 23, lerp(x, tip_, 0.3) + w_ * 1.1, y + 10, lerp(x, tip_, 0.7) + w_ * 0.8, y + 38),
                     (tip_, y + 58, tip_ + 4, y + 52, tip_ - 4, y + 52), (lerp(x, tip_, 0.5) - w_, y + 23, lerp(x, tip_, 0.7) - w_ * 0.8, y + 38, lerp(x, tip_, 0.3) - w_ * 1.1, y + 10)])
    bill = Morph(beak, 2, T0, T1)

    def draw_beak(g):
        g.stroke(bill, GOLD.dark, 15)
        g.fill(bill, lin((HX, HY), (HX, HY + 58), "#ffe564", "#ffb010", "#e06d08"))
        g.stroke(bill.inset(5), lin((HX, HY), (HX, HY + 44), (0, "#fffbd0", 0.95), (1, "#fffbd0", 0)), 4)
    draw_beak(h.group(o=B(lambda f: 0 if cos(f) >= 0 else 100, 1)))

    ball = spline(*[(HX + HW * math.copysign(abs(math.cos(a)) ** 0.8, math.cos(a)), HY + HH * math.copysign(abs(math.sin(a)) ** 0.8, math.sin(a))) for a in (TAU * i / 16 for i in range(16))])
    h = t.layer("head", head)
    for s in (-1, 1):
        tuft(h, s, front[s]).stroke(ear, PLUME.dark, 25)
    h.stroke(ball, PLUME.dark, 25)
    h.fill(ball, lin((HX, HY - HH), (HX, HY + HH), (0, "#a9bdf8"), (0.3, "#dbe5ff"), (0.62, "#f4f7ff"), (1, "#9db2ee")))
    for s in (-1, 1):
        g = tuft(h, s, front[s])
        g.fill(ear, lin((HX, HY - 128), (HX, HY - 34), "#5b79e6", "#7f98ee", "#a9bdf8"))
        g.group(o=B(lambda f, s=s: 100 * clamp(3 * cos(f, 52 * s) - 0.6), 3)).fill(inner, "#3c52b2")
    # The nape: rows of feathers, no face.
    nape = h.group(o=B(lambda f: 100 if cos(f, 180) > -0.62 else 0, 1))
    nape.fill(Morph(lambda f: spline(*[on(f, x, y, 180) for x, y in ((0, -70), (54, -62), (92, -22), (90, 24), (52, 66), (0, 80), (-52, 66), (-90, 24), (-92, -22), (-54, -62))]), 2, 24, 72),
              lin((HX, HY - 70), (HX, HY + 80), "#8fa8f2", "#7690e6", "#5b75d2"))
    rows = [Morph(lambda f, y=y, e=e, n=n: spline(*[(*on(f, e * (2 * j / (2 * n) - 1), y + (15 if j % 2 else 0), 180), *(() if j % 2 else (0,))) for j in range(2 * n + 1)], closed=False), 2, 24, 72)
            for y, e, n in ((-44, 54, 3), (-16, 80, 4), (12, 80, 4), (40, 58, 3))]
    nape.stroke(rows, "#34458f", 6, o=B(lambda f: 100 * clamp(3 * cos(f, 180) - 0.2), 2, 24, 72))

    face = t.layer("face", head, o=B(lambda f: 100 if cos(f) > -0.72 else 0, 1)).clip(ball)
    disc = Morph(lambda f: spline(*[on(f, x, y) for x, y in ((0, -38), (46, -60), (92, -40), (104, 12), (64, 62), (0, 66), (-64, 62), (-104, 12), (-92, -40), (-46, -60))]), 2, T0, T1)
    face.stroke(disc, "#6a80cc", 9)
    face.fill(disc, lin((HX - 90, HY - 60), (HX + 90, HY + 66), "#ffffff", "#f3f6ff", "#cdd9f8"))
    h = t.layer("head light", head)
    h.stroke(ball.inset(8), lin((HX - 110, HY - 90), (HX + 90, HY + 80), (0, "#ffffff", 0.95), (0.5, "#ffffff", 0)), 5)

    # Eyes lead: they look where the head will go.
    look = K((0, (0, 0)), (6, (0, 0), "out"), (12, (-10, 1)), (24, (-10, 1), "go"), (32, (10, 0)), (74, (10, 0)), (84, (-7, 0)), (94, (0, 0)), (100, (0, 5)), (138, (0, 0)), (END, (0, 0)))
    squeezed = (lambda f: 103 <= f < 137)
    for i, s in enumerate((-1, 1)):
        blink = 153 + 11 * i
        lid = keyed((0, 1), (11, 1), (15, 0.08), (20, 1.08), (28, 1), (93, 1), (103, 0.3), (136, 0.2, "out"), (142, 1.12), (148, 1), (blink, 1), (blink + 3, 0), (blink + 6, 0), (blink + 11, 1.04), (END, 1))
        a0 = math.degrees(math.asin(52 / half(0))) * s

        def place(f, a0=a0):
            return HX + half(0) * sin(f, a0), HY - 1 + 9 * (cos(f, a0) - cos(0, a0))
        e = t.layer("eye", head, pivot=(0, 0), d=B(place, 2), s=B(lambda f, a0=a0: (100 * max(0.02, cos(f, a0)) / math.cos(math.radians(a0)), 100), 2), o=B(lambda f, a0=a0: 100 if cos(f, a0) > 0.04 else 0, 1))
        open_ = e.group(s=B(lambda f, lid=lid: (100 * min(1.08, 0.94 + 0.06 * lid(f)), 100 * max(0.08, lid(f))), 1), o=B(lambda f, lid=lid: 0 if squeezed(f) or lid(f) < 0.14 else 100, 1))
        open_.fill(ell(0, 0, 47), "#232c5c")
        open_.fill(ell(0, 0, 39.5), rad((-8, -12), 56, (0, "#fff8b0"), (0.45, "#ffd02e"), (1, "#f08a0c")))
        open_.stroke(ell(0, 0, 32), "#d8700a", 3, o=55)
        pu = open_.group(d=look, s=K((0, (100, 100)), (10, (100, 100)), (22, (82, 82)), (74, (82, 82)), (90, (108, 108)), (137, (70, 70)), (150, (112, 112)), (168, (100, 100)), (END, (100, 100))))
        pu.fill(ell(-2 * s, 0, 22.5), "#14121f")
        pu.fill(ell(-12, -12, 10.5), "#ffffff")
        pu.fill(ell(9, 12, 5), "#ffffff", o=85)
        e.group(o=B(lambda f, lid=lid: 100 if lid(f) < 0.14 and not squeezed(f) else 0, 1)).stroke(arc(0, -4, 32, 17, 12, 168, 4), "#232c5c", 11)
        e.group(o=B(lambda f: 100 if squeezed(f) else 0, 1)).stroke(poly((s * 24, -23), (-s * 20, 0), (s * 24, 23), closed=False, r=3), "#232c5c", 12)
    draw_beak(t.layer("beak", head, o=B(lambda f: 100 if cos(f) >= 0 else 0, 1)))

    spark(t, 172, 98, 0, 40, parent=head, dur=26)
    spark(t, 350, 320, 160, 34, parent=root, dur=19)
