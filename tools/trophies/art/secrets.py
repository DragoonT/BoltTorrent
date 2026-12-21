"""The secret ones, and the covered trophy that stands for a secret not found yet. A bird burns and comes
back, a seed plays the hero, a flower goes to sleep, a bolt gets away from its ring, a globe is turned over,
and something under a cloth cannot sit still."""
from acting import *  # noqa: F403
from art import trophy


@trophy("phoenix", fit=(0.90, (256, 264)))
def phoenix(t):
    """It folds its wings round itself, burns down to an egg, and bursts out of it."""
    burn, out = 52, 90              # the bird is gone in the fire; the shell flies apart
    nest = (256, 432)               # where it all goes in and comes out
    fold = keyed((0, 0), (6, 0), (18, -0.17), (35, 1), (out - 1, 1, "out"), (out + 12, -0.27), (out + 27, 0.30), (out + 43, -0.10),
                 (out + 58, 0.04), (out + 72, 0), (END, 0))
    size = keyed((0, 1), (33, 1.0, "in"), (burn, 0.38), (out - 1, 0.38, "out"), (out + 12, 1.03), (out + 28, 0.97), (out + 44, 1), (END, 1))
    rise = keyed((0, 0), (6, 0), (18, -7), (35, -12), (burn, -2), (out - 1, 6, "out"), (out + 14, 2), (out + 30, 14), (out + 46, -5), (out + 62, 1), (out + 74, 0), (END, 0))
    whip = (lambda f: 34 * settle(f, out + 7, 1, 32, 0.034) * smooth((f - out) / 7) * (1 - smooth((f - 142) / 26)) + 9 * math.sin(TAU * 2 * f / END) * smooth(f / 16) * (1 - smooth((f - 150) / 18)))
    warm = keyed((0, 0.75), (20, 0.9), (44, 1.35), (66, 0.7), (out - 2, 1.0, "out"), (out + 8, 1.55), (out + 40, 0.9), (164, 0.75), (END, 0.75))
    halo(t, (256, 262), 250, "#ff8a1e", 0.5, warm)

    # What the fire leaves: a heap of ash, blown away when the shell goes.
    ash = t.layer("ash", pivot=(256, 474), ip=burn - 6, op=out + 8,
                  s=K((burn - 6, (10, 10), "out"), (burn + 10, (100, 100)), (out - 6, (100, 100)), (out - 1, (106, 90), "out"), (out + 8, (128, 4))))
    heap = spline((146, 474, 0), (170, 452), (204, 446), (232, 432), (278, 430), (308, 444), (344, 450), (368, 474, 0), (300, 483), (212, 483))
    ash.stroke(heap, "#3c2832", 15)
    body(ash, heap, enamel("#77606c"), w=6, edge=5)
    for i, (x, y) in enumerate(((176, 466), (202, 458), (312, 458), (338, 466), (258, 474))):
        ash.fill(ell(x, y, 7, 4), "#ffb52e", o=B(lambda f, i=i: 60 + 40 * math.sin(f * 0.33 + 2 * i), 4))

    def fire(name, ip, op, sx, sy, w, h, seed):
        g = t.layer(name, pivot=(256, 482), ip=ip, op=op, s=B(lambda f: (100 * sx(f), 100 * sy(f)), 2, ip, op))
        flame(g, 256, 484, w, h, seed=seed, step=3, cycles=9, halo=False)
    die = (lambda f, a, b: 1 - smooth((f - a) / (b - a)) ** 0.8)
    fire("fire behind", 30, burn + 26, lambda f: (0.1 + 0.9 * smooth((f - 30) / 14)) * die(f, burn, burn + 27), lambda f: (0.1 + 0.9 * smooth((f - 30) / 16)) * die(f, burn, burn + 27), 300, 424, 0.3)

    # The shell goes to pieces where it stood; every piece keeps its curve.
    for i in range(9):
        a = math.radians(-90 + 40 * i + 9 * math.sin(i * 2.7))
        k, u, v = 1.25 - 0.12 * (i % 4), math.cos(a), math.sin(a)
        far, life = 150 + 26 * (i % 3), 44 + 5 * (i % 3)
        l = t.layer("shell", pivot=(0, 0), ip=out - 1, op=out - 1 + life,
                    d=B(lambda f, u=u, v=v, far=far, life=life: (256 + u * (52 + far * (1 - (1 - (f - out + 1) / life) ** 2.6)), 376 + v * (64 + far * (0.32 if v > 0 else 0.9) * (1 - (1 - (f - out + 1) / life) ** 2.6)) + 26 * ((f - out + 1) / life) ** 2), 3, out - 1, out - 1 + life),
                    r=B(lambda f, a=a, i=i, life=life: math.degrees(a) + 90 + (-1) ** i * 260 * (f - out + 1) / life, 4, out - 1, out - 1 + life),
                    s=B(lambda f, k=k, life=life: (100 * k * (1 - smooth(((f - out + 1) / life - 0.62) / 0.38)),) * 2, 3, out - 1, out - 1 + life))
        p = Path([(-25, 4, -25, 4, -17, -14), (24, 2, 15, -15, 24, 2), (12, 14) * 3, (3, 8) * 3, (-8, 20) * 3])
        l.stroke(p, "#7a0f08", 12)
        l.fill(p, lin((0, -14), (0, 18), "#ffb52e", "#f2551c", "#b3170c"))
        l.stroke(poly((-24, 5), (-8, 19), (3, 8), (12, 13), (23, 3), closed=False), "#ffe9a0", 3)
    root = t.null("bird", pivot=nest, d=B(lambda f: (0, rise(f)), 2), s=B(lambda f: (100 * size(f) * (not burn <= f < out),) * 2, 1))

    # The tail: long plumes that close when the wings do and whip when they open.
    for i, (a, l_, w, c0, c1) in enumerate(((-38, 158, 46, "#ff5a1c", "#ffb52e"), (38, 158, 46, "#ff5a1c", "#ffb52e"), (-19, 182, 50, "#ff7a1e", "#ffd23f"),
                                            (19, 182, 50, "#ff7a1e", "#ffd23f"), (0, 196, 54, "#ff9a2a", "#fff0a0"))):
        def plume(f, a=a, l_=l_, w=w, i=i):
            late = max(0.0, f - 2 - i)
            close = clamp(fold(late), -0.3, 1)
            bend = whip(late) * (1 + 0.1 * i) * (1 if a >= 0 else 0.8) + a * 0.8 * (1 - 0.85 * close)
            p = Path([(0, 0, -w * 0.42, l_ * 0.16, w * 0.42, l_ * 0.16), (w * 0.46 + bend * 0.5, l_ * 0.5, w * 0.6 + bend * 0.25, l_ * 0.30, w * 0.34 + bend * 0.8, l_ * 0.74),
                      (bend * 1.5, l_, bend * 1.2 + w * 0.1, l_ * 0.92, bend * 1.2 - w * 0.1, l_ * 0.92), (-w * 0.46 + bend * 0.5, l_ * 0.5, -w * 0.34 + bend * 0.8, l_ * 0.74, -w * 0.6 + bend * 0.25, l_ * 0.30)])
            return p.rot(-a * (1 - 0.8 * close), (0, 0)).move(256, 306)
        g = t.layer("tail", root, pivot=(256, 318))
        m = Morph(plume, 4)
        g.stroke(m, "#a11d08", 15)
        g.fill(m, lin((256, 306), (256, 306 + l_), "#d8290f", c0, c1))
        g.stroke(m.inset(6), lin((236, 310), (276, 306 + l_), (0, "#fff0a0", 0.1), (1, "#fff6c4", 0.95)), 4)
        eye_ = B(lambda f, p=plume: ((p(f).pts[2][0] * 0.72 + p(f).pts[0][0] * 0.28) - 256, (p(f).pts[2][1] * 0.72 + p(f).pts[0][1] * 0.28) - 306), 4)
        d = g.group(pivot=(256, 306), d=eye_)
        d.fill(ell(256, 306, 12, 15), "#a11d08")
        d.fill(ell(256, 306, 7, 9.5), "#8be4ff" if i == 4 else "#fff6c4")

    red = enamel("#f2451c")
    torso = spline((256, 148), (296, 186), (306, 246), (284, 312), (256, 346), (228, 312), (206, 246), (216, 186))
    chest = spline((256, 196), (284, 224), (280, 276), (256, 312), (232, 276), (228, 224))
    b = t.layer("body", root)
    b.stroke(torso, "#8f1606", 16)
    b.fill(torso, lin((206, 150), (306, 340), "#ff8a3c", "#f2451c", "#c4200c"))
    b.fill(chest, lin((256, 196), (256, 312), "#fff3a8", "#ffd23f", "#ff9a2a"))
    for r in range(4):
        for k in (-1, 0, 1):
            x, y = 256 + k * 19 + (9 if r % 2 else 0) - (4 if r % 2 else 0), 226 + r * 21
            b.stroke(Path([(x - 9, y) * 3, (x, y + 10, x - 8, y + 9, x + 8, y + 9), (x + 9, y) * 3], False), "#d8620c", 4, o=80)
    b.stroke(torso, "#8f1606", 7)

    def wing(s):
        """Three rows of feathers on one shoulder, over the body: open they fan out, shut they lie down
        across the breast."""
        sh = (256 + s * 40, 210)
        w = t.null("shoulder", root, pivot=sh, d=B(lambda f: (-s * 16 * clamp(fold(f), 0, 1), 6 * clamp(fold(f), 0, 1)), 3))
        rows = ((7, 226, 53, 18, 118, ("#7d1348", "#ff2048", "#ff7917")), (6, 162, 51, 22, 114, ("#ba1042", "#ff6910", "#ffc324")), (4, 102, 48, 30, 108, ("#f54112", "#ffd639", "#ffffbd")))
        for r, (n, l_, wd, a0, a1, cols) in enumerate(rows):
            for j in range(n):
                k = j / (n - 1)
                a, shut = lerp(a1, a0, k), lerp(195, 174, k) - 2 * r
                ln = l_ * (1 - 0.46 * (1 - k) ** 1.2) * (1 - 0.14 * max(0, k - 0.75) * 4)

                def ang(f, a=a, shut=shut, k=k, r=r):
                    v = fold(max(0.0, f - 3 * k - 1.2 * r))
                    return s * ((shut - a) * v if v > 0 else (a - 60) * 0.5 * v + 105 * v)
                fe = t.layer("feather", w, pivot=sh, r=B(ang, 4))
                p = Path([(0, 0, -wd * 0.22, -ln * 0.1, wd * 0.22, -ln * 0.1), (wd * 0.5, -ln * 0.62, wd * 0.5, -ln * 0.3, wd * 0.5, -ln * 0.84), (-wd * 0.10, -ln, wd * 0.24, -ln * 0.98, -wd * 0.26, -ln * 0.93),
                          (-wd * 0.44, -ln * 0.56, -wd * 0.48, -ln * 0.78, -wd * 0.42, -ln * 0.3)]).rot(a, (0, 0))
                p = (p if s > 0 else p.map(lambda x, y: (-x, y))).move(*sh)
                e = p.pts[2][:2]
                fe.stroke(p, "#a11d08", 13)
                fe.fill(p, lin(sh, e, *cols))
                fe.stroke(poly((lerp(sh[0], e[0], 0.35), lerp(sh[1], e[1], 0.35)), (lerp(sh[0], e[0], 0.9), lerp(sh[1], e[1], 0.9)), closed=False), "#fff3b8", 3.6, o=65)
    wing(-1)
    wing(1)
    # A ruff round the neck, over the shoulders the wings grow from.
    ruff = t.layer("ruff", root, pivot=(256, 160))
    for a, l_, wd in ((68, 74, 34), (-68, 74, 34), (46, 86, 40), (-46, 86, 40), (23, 82, 40), (-23, 82, 40), (0, 74, 42)):
        g = ruff.group(pivot=(256, 160), r=B(lambda f, a=a: a * (-0.22 * clamp(fold(max(0.0, f - 3)), -1, 1)) + 0.12 * whip(max(0.0, f - 4)), 4))
        p = leaf(256, 160, 180 + a, l_, wd)
        g.stroke(p, "#a11d08", 12)
        g.fill(p, lin((256, 160), p.pts[1][:2], "#d8290f", "#ff7a1e", "#ffd23f"))
        g.stroke(p.inset(4), lin((256, 170), p.pts[1][:2], (0, "#fff6c4", 0), (1, "#fff6c4", 0.9)), 3)
    jewel(ruff, 256, 250, 22, "#fb1844", GOLD, 1.24)
    ruff.fill(spark_path(29, 0.20).move(256, 250), "#fffeb5", o=B(lambda f: 34 + 60 * during(f, out, 150, 20), 4))

    bow = keyed((0, 0), (6, 0), (18, -7), (35, 26), (out - 1, 26, "out"), (out + 12, -8), (out + 30, 7), (out + 48, -2), (out + 64, 0), (END, 0))
    # The eyes shut as it gives itself up, and are wide open when it is back.
    lids = keyed((0, 1), (20, 1), (29, 0.07), (out + 3, 0.07), (out + 10, 1.12), (out + 30, 1), (150, 1), (153, 0.07), (156, 0.07), (161, 1), (END, 1))
    nod = t.null("nod", root, pivot=(256, 176), d=B(lambda f: (0, bow(f)), 2))
    c = t.layer("crest", nod)
    for i, (a, l_) in enumerate(((-36, 70), (-12, 88), (12, 92), (36, 76))):
        g = c.group(pivot=(258, 104), r=B(lambda f, i=i, a=a: -0.8 * a * clamp(fold(max(0.0, f - 4)), -0.6, 1) + 0.45 * whip(max(0.0, f - 3 - i)), 3))
        p = Path([(0, 0, -10, -l_ * 0.2, 10, -l_ * 0.2), (0, -l_, 13, -l_ * 0.7, -13, -l_ * 0.7)]).rot(a, (0, 0)).move(258, 104)
        g.stroke(p, "#a11d08", 12)
        g.fill(p, lin((258, 104), p.pts[1][:2], "#ff5a1c", "#ffb52e", "#fff0a0"))
    h = t.layer("head", nod)
    hd = spline((197, 102, 0), (231, 110), (256, 98), (281, 110), (315, 102, 0),
                (301, 142), (285, 167), (256, 184), (227, 167), (211, 142))
    h.stroke(hd, "#8f1606", 16)
    body(h, hd, red, w=6, edge=6)
    beak = Path([(256, 142, 246, 142, 266, 142), (270, 158, 272, 150, 268, 168), (256, 184, 260, 178, 252, 178), (242, 158, 244, 168, 240, 150)])
    h.stroke(beak, GOLD.dark, 13)
    body(h, beak, GOLD, w=5, edge=3)
    for s in (-1, 1):
        brow = spline((257, 143, 0), (269, 119), (295, 119), (316, 110, 0), (299, 139), (275, 151))
        h.fill(brow if s > 0 else brow.mirror(), "#ffda63")
        g = h.group(pivot=(256 + s * 23, 134), s=B(lambda f: (100, 100 * lids(f)), 2))
        g.fill(ell(256 + s * 23, 132, 12.5, 14.5), "#4a0c06")
        g.fill(ell(256 + s * 23, 132, 9, 11), "#ffe26b")
        g.fill(ell(256 + s * 21, 133, 5, 8), "#2a0604")
        g.fill(ell(256 + s * 23 - 3, 127, 3.4), "#ffffff")
        h.stroke(poly((256 + s * 38, 110), (256 + s * 14, 118), closed=False), "#8f1606", 7)

    # The egg: an ember with a life in it. It rocks harder and harder, and the light breaks through.
    shake = (lambda f: 8 * math.sin((f - 62) * 0.68) * smooth((f - 62) / 24))
    egg = t.layer("egg", pivot=(256, 462), ip=burn, op=out, r=B(shake, 1, burn, out),
                  s=B(lambda f: (100 * (1 + 0.12 * smooth((f - 76) / 14)), 100 * (1 + 0.06 * smooth((f - 76) / 14))), 2, burn, out))
    shell = Path([(256, 280, 220, 280, 292, 280), (332, 388, 328, 334, 336, 440), (256, 466, 308, 466, 204, 466), (180, 388, 176, 440, 184, 334)])
    glow(egg, (256, 384), 156, "#ffb52e", 0.8)
    egg.stroke(shell, "#7a0f08", 17)
    egg.fill(shell, rad((262, 408), 136, "#ffe26b", "#ff9a24", "#ee4416", "#a81510"))
    # Its shell is laid in scales, like the breast of the bird.
    for r in range(4):
        for k in range(-2, 3 if r % 2 else 4):
            x, y = 256 + k * 34 + (17 if r % 2 else -17), 334 + r * 28
            if abs(x - 256) < 66 - 9 * abs(r - 1.6):
                egg.stroke(Path([(x - 14, y) * 3, (x, y + 15, x - 12, y + 14, x + 12, y + 14), (x + 14, y) * 3], False), "#b3200f", 4.5, o=55)
    crack = ((((212, 356), (232, 338), (244, 362), (266, 336), (280, 366), (300, 346), (318, 372)), 62, 78), (((244, 362), (234, 390), (256, 408), (242, 436)), 68, 82),
             (((280, 366), (290, 396), (274, 412), (296, 434)), 72, 86), (((266, 336), (254, 314), (270, 294)), 74, 86), (((212, 356), (196, 384), (208, 404)), 78, 88))
    for colour, w, late in (("#7a0f08", 13, 0), ("#ffe26b", 7.5, 1), ("#ffffe6", 3.5, 2)):
        for q, a, e in crack:
            egg.stroke(poly(*q, closed=False), colour, w, trim=(0, K((a + late, 0, "lin"), (e, 100))), o=K((a + late, 0, "hold"), (a + late + 1, 100)))
    egg.fill(ell(214, 334, 10, 22, 24), "#ffffff", o=85)
    egg.stroke(shell.inset(7), lin((196, 290), (322, 462), (0, "#fff6c4", 0.95), (0.55, "#ffd23f", 0.2), (1, "#ffd23f", 0.7)), 5)
    egg.stroke(shell, "#8f1606", 7)
    fire("fire", 32, burn + 21, lambda f: (0.12 + 0.88 * smooth((f - 32) / 17)) * die(f, burn, burn + 22), lambda f: (0.1 + 0.9 * smooth((f - 32) / 18)) * die(f, burn, burn + 22), 282, 400, 0.1)
    dust(t, None, 256, 472, out, 1.5, colour="#c9b3b8", dur=36)

    burst(t, None, (256, 366), 14, out, lambda g, i: (glow(g, (0, 0), 22, "#ffb52e", 0.7), g.fill(ell(0, 0, 7 - i % 3), ("#fff3b8", "#ffd23f", "#ff9a2a")[i % 3])),
          power=226, up=0.7, spread_=330, dur=62, seed=11, stagger=0.4, fall=-0.12)
    for i in range(9):
        t0 = (32, 38, 44, 54, 62, 70, 112, 124, 134)[i]
        x = 256 + 70 * math.sin(i * 2.4)
        mote(t, [(x + 16 * math.sin(k * 5 + i), 400 - 250 * k) for k in (0, 0.3, 0.6, 1)], t0, min(t0 + 46, END - 2), 6 + i % 3, ("#ffd23f", "#ff8a1e", "#fff3b8")[i % 3])
    spark(t, 108, 140, 0, 38, dur=20)
    spark(t, 404, 176, out + 26, 46)
    spark(t, 256, 246, 136, 42, dur=42)


@trophy("super_seed", fit=(0.97, (256, 484)))
def super_seed(t):
    """The hero's landing: up fist first, once round in the air, down on one knee and one fist, and a smile."""
    up, land = 27, 78               # it leaves the ground; it is back
    foot = (256, 400)
    # The flight: a loop of its own size, further off and so smaller, and back into the camera.
    turn = keyed((0, 0), (up + 6, 0, "lin"), (up + 38, 360), (END, 360))
    air = (lambda f: smooth((f - up) / 9) * (1 - smooth((f - land + 13) / 13)))
    size = keyed((0, 1), (up, 1, "out"), (up + 13, 0.67), (up + 34, 0.64, "in"), (land, 1), (END, 1))

    def way(f):
        """Where the middle of the hero is."""
        a = math.radians(turn(f))
        loop = (256 - 74 * math.cos(a), 236 - 66 * math.sin(a))
        k = air(f)
        over = -34 * math.sin(math.pi * clamp((f - up - 36) / (land - up - 36))) if up + 36 < f < land else 0
        jolt = 9 * settle(f, land, 1, 9, 0.16) * (f > land)
        return (loop[0] - 256) * k, (loop[1] - 290) * k + over + jolt
    hero = t.null("hero", pivot=(256, 290), d=B(way, 2), r=B(turn, 2), s=B(lambda f: (100 * size(f),) * 2, 2))

    sink = keyed((0, 0), (9, 0), (up - 4, 44, "out"), (up + 6, -10), (up + 14, 0), (land - 3, -6, "in"), (land + 4, 56), (land + 12, 40), (land + 19, 46), (land + 26, 44),
                 (land + 42, -9), (land + 54, 3), (land + 66, 0), (END, 0))
    tilt = keyed((0, 0), (9, 0), (up - 4, 0), (up + 4, 0), (land - 6, 4), (land + 4, -15), (land + 14, -11), (land + 26, -12), (land + 42, 3), (land + 56, -1), (land + 68, 0), (END, 0))
    flat = keyed((0, 0), (9, 0), (up - 4, 0.15, "out"), (up + 4, -0.11), (up + 18, -0.03), (land - 3, -0.09), (land + 4, 0.17), (land + 13, 0.02), (land + 21, 0.08), (land + 28, 0.05),
                 (land + 40, -0.05), (land + 52, 0.02), (land + 64, 0), (END, 0))
    breath = (lambda f: 0.012 * math.sin(TAU * 2 * f / END))

    def on(p, f):
        """A point of the seed where the seed is now."""
        q, a = flat(f) + breath(f), math.radians(tilt(f))
        x, y = (p[0] - foot[0]) * (1 + q), (p[1] - foot[1]) / (1 + q)
        return foot[0] + x * math.cos(a) - y * math.sin(a), foot[1] + sink(f) + x * math.sin(a) + y * math.cos(a)

    def limb(name, parent, a, b, l0, l1, out_, mat, w=33, step=2):
        """An arm or a leg from a(f) to b(f); its joint gives way to the side `out_` when it is not stretched."""
        def at(f):
            p, q = a(f), b(f)
            gap = max(math.dist(p, q), 1.0)
            bend = math.sqrt(max(((l0 + l1) / 2) ** 2 - (gap / 2) ** 2, 0.0))
            nx, ny = (q[1] - p[1]) / gap, -(q[0] - p[0]) / gap
            s = out_(f) if callable(out_) else out_
            m = ((p[0] + q[0]) / 2 + nx * bend * s, (p[1] + q[1]) / 2 + ny * bend * s)
            return spline(p, m, q, closed=False)
        l = t.layer(name, parent)
        m = Morph(at, step)
        l.stroke(m, mat.dark, w)
        l.stroke(m, lin((130, 290), (392, 420), *mat.fill), w - 15)
        return l
    red, blue, green = enamel("#ec2f3d"), enamel("#2f6cf0"), enamel("#4cc33f")
    shell = Mat(["#6a3a10", "#9a5e1e", "#6a3a10"], ["#ffdf9a", "#f3b552", "#cf7f26"], "#fff8dc", "#a85a12")

    shadow_of(t, 478, 128, height=lambda f: 1.5 * min(way(f)[1], 0) - 120 * air(f), wide=lambda f: 0.25 * during(f, land, land + 40, 6))
    dust(t, None, 256, 474, land, 1.9, dur=38)
    burst(t, None, (256, 470), 9, land, lambda g, i: (g.stroke(p := poly((-7, -3), (1, -8), (8, 0), (2, 7), (-6, 5), r=1.5), "#5a3c20", 6), g.fill(p, ("#c99a5c", "#a87a42")[i % 2])),
          power=150, up=0.6, spread_=150, dur=34, seed=6, stagger=0.2, fall=0.5)

    # The cape: it hangs, streams behind the flight, stands over the head in the fall and comes down last.
    hang = keyed((0, 432), (9, 432), (up - 3, 452, "out"), (up + 8, 520), (up + 30, 500), (land - 9, 300), (land - 1, 116), (land + 5, 96), (land + 22, 452), (land + 34, 424), (land + 48, 438), (land + 62, 432), (END, 432))
    wide = keyed((0, 158), (9, 158), (up - 3, 176, "out"), (up + 8, 92), (up + 30, 104), (land - 6, 150), (land + 5, 170), (land + 22, 196), (land + 38, 150), (land + 54, 160), (END, 158))
    side = keyed((0, 0), (up, 0), (up + 14, 26), (up + 32, 34), (land - 2, 0), (land + 12, 26), (land + 28, -20), (land + 46, 10), (land + 62, 0), (END, 0))
    flap = (lambda f: 1 + 0.5 * air(f) + 0.7 * during(f, land - 8, land + 24, 8))

    def hem(f, k, inside=0.0):
        a, y = wide(f), hang(f)
        way_ = clamp((y - 250) / 120, -1, 1)
        return (256 + side(f) + (2 * k - 1) * a + 9 * flap(f) * math.sin(TAU * 2 * f / END + k * 4),
                y + (14 * flap(f) * math.sin(TAU * 3 * f / END + k * 7.5) - 30 * math.sin(math.pi * k) - inside) * way_)

    def cape(f):
        a, b = on((190, 236), f), on((322, 236), f)
        pts = [hem(f, i / 6) for i in range(7)]
        bulge = 16 + 10 * flap(f)
        lm, rm = (lerp(a[0], pts[0][0], 0.55) - bulge, lerp(a[1], pts[0][1], 0.5)), (lerp(b[0], pts[-1][0], 0.55) + bulge, lerp(b[1], pts[-1][1], 0.5))
        return join(spline(a, lm, pts[0], closed=False), spline(*pts, closed=False), spline(pts[-1], rm, b, closed=False))
    cp = t.layer("cape", hero)
    m = Morph(cape, 3)
    cp.stroke(m, red.dark, 16)
    cp.fill(m, lin((120, 170), (400, 450), "#ff6a68", "#ec2f3d", "#c01228", "#8a0a1c"))
    for k in (0.12, 0.32, 0.68, 0.88):
        def fold(f, k=k):
            a, h = on((lerp(200, 312, k), 250), f), hem(f, k, 14)
            return spline(a, (lerp(a[0], h[0], 0.6) + (k - 0.5) * 30, lerp(a[1], h[1], 0.5)), h, closed=False)
        cp.stroke(Morph(fold, 3), red.dark, 6, o=55)
        cp.stroke(Morph(lambda f, g=fold: g(f).move(8, 0), 3), "#ff9a94", 4, o=45)

    # Legs with boots. In the landing one foot stands and the other knee is on the ground.
    kneel = (lambda f: smooth((f - land + 3) / 6) * (1 - smooth((f - land - 27) / 15)))
    for s in (-1, 1):
        def sole(f, s=s):
            k, a, tuck = kneel(f), air(f), math.sin(math.pi * clamp((f - land + 16) / 17))
            x, y = 256 + s * 48, 452.0
            x, y = lerp(x, 256 + s * 21, a), lerp(y, 474 - 6 * s, a) - 34 * tuck * a
            return (lerp(x, 206, k), y) if s < 0 else (lerp(x, 372, k), lerp(y, 446, k))
        leg = limb("leg", hero, lambda f, s=s: on((256 + s * 36, 380), f), sole, 42, 42, lambda f, s=s: s * (1 if s < 0 else lerp(1, -1, kneel(f))), shell, 36)
        boot = t.layer("boot", hero, pivot=(0, 0), d=B(sole, 2), r=B(lambda f, s=s: (s * 12 * air(f)) + (64 * kneel(f) if s > 0 else -4 * kneel(f)), 2))
        p = spline((-17, -14, 0), (17, -14, 0), (18 + (8 if s > 0 else 0), 2), (20 + (10 if s > 0 else 0), 16), (0, 20), (-20 - (10 if s < 0 else 0), 16), (-18 - (8 if s < 0 else 0), 2))
        boot.stroke(p, red.dark, 15)
        body(boot, p, red, w=5, edge=5)
        cuff = rrect(-22, -24, 44, 15, 7)
        boot.stroke(cuff, red.dark, 13)
        boot.fill(cuff, lin((-20, 0), (20, 0), "#ffffff", "#ffe9c8", "#e8b878"))

    root = t.null("seed", hero, pivot=foot, d=B(lambda f: (0, sink(f)), 2), r=B(tilt, 2),
                  s=B(lambda f: (100 * (1 + flat(f) + breath(f)), 100 / (1 + flat(f) + breath(f))), 2))
    l = t.layer("body", root)
    sd = Path([(256, 74, 240, 104, 272, 104), (358, 262, 354, 168, 360, 346), (256, 408, 322, 408, 190, 408), (154, 262, 152, 346, 158, 168)])
    l.stroke(sd, shell.dark, 16)
    body(l, sd, shell, w=7, edge=8)
    sk = t.layer("stripes", root)
    sk.clip(sd)
    for x1 in (198, 314, 150, 362):
        p = spline((256, 80), (x1, 244), (lerp(256, x1, 0.5), 414), closed=False)
        sk.stroke(p, "#7a4312", 11, o=75)
        sk.stroke(p.move(7, 0), "#fff0c4", 4, o=60)
    sk.fill(sd, rad((214, 170), 240, (0, "#ffffff", 0.45), (0.4, "#ffffff", 0), (1, "#5a2404", 0.5)))

    face = t.layer("face", root)
    mask = spline((156, 206), (202, 190), (256, 203), (310, 190), (356, 206), (351, 248), (312, 266), (269, 247), (256, 243), (243, 247), (200, 266), (161, 248))
    late = (lambda f: way(max(f - 4, 0))[1] - way(f)[1])
    knot = face.group(pivot=(352, 224), r=B(lambda f: 10 * math.sin(TAU * 4 * f / END) + clamp(0.9 * late(f), -42, 42) + 34 * air(f), 3))
    ties = spline((350, 214, 0), (398, 192), (420, 205), (392, 222), (426, 240), (400, 250), (352, 238, 0))
    knot.stroke(ties, blue.dark, 13)
    body(knot, ties, blue, w=5, edge=4)
    face.stroke(mask, blue.dark, 15)
    body(face, mask, blue, w=6, edge=6)
    face.fill(poly((239, 204), (256, 218), (273, 204), (256, 232), r=3), "#ffe148")
    lx = keyed((0, 0), (up - 2, 0), (up + 8, 3), (land - 10, 0), (land + 26, 0), (land + 36, 5), (land + 50, 5), (land + 62, 0), (END, 0))
    ly = keyed((0, 0), (5, 0), (13, -8), (up + 30, -8), (land - 8, 7), (land + 22, 5), (land + 34, -4), (land + 50, 0), (END, 0))
    lid = keyed((0, 1), (land - 2, 1), (land + 1, 0.08), (land + 16, 0.08), (land + 24, 1), (land + 52, 1), (land + 55, 0.08), (land + 58, 0.08), (land + 63, 1), (END, 1))
    for s in (-1, 1):
        x = 256 + s * 46
        g = face.group(pivot=(x, 230), s=B(lambda f: (100, 100 * lid(f)), 2))
        g.fill(ell(x, 228, 26, 24), blue.dark)
        g.fill(ell(x, 228, 21, 19.5), "#ffffff")
        q = g.group(pivot=(x, 228), d=B(lambda f: (lx(f), ly(f)), 3))
        q.fill(ell(x + 1, 229, 10.5, 12), "#1d1426")
        q.fill(ell(x - 3, 224, 4.4), "#ffffff")
    wide_ = keyed((0, 1), (up - 8, 0.8), (up + 2, 1.16), (land - 8, 1.16), (land + 2, 0.72), (land + 26, 0.8), (land + 40, 1.14), (land + 56, 1), (END, 1))
    mouth_ = face.group(pivot=(256, 292), s=B(lambda f: (100 * (0.6 + 0.4 * wide_(f)), 100 * wide_(f)), 3))
    grin = Path([(217, 283) * 3, (256, 295, 236, 294, 276, 294), (295, 283) * 3, (256, 327, 290, 327, 222, 327)])
    mouth_.stroke(grin, "#6a2a08", 9)
    mouth_.fill(grin, "#ffffff")
    mouth_.stroke(spline((226, 300), (256, 309), (286, 300), closed=False), "#b9cbe0", 2.6)
    for s in (-1, 1):
        face.fill(ell(256 + s * 62, 284, 15, 9, -s * 10), "#ff7d4a", o=50)

    knot_ = t.layer("collar", root)
    col = spline((176, 334), (214, 352), (256, 358), (298, 352), (336, 334), (332, 357), (296, 377), (256, 382), (216, 377), (180, 357))
    knot_.stroke(col, red.dark, 15)
    body(knot_, col, red, w=6, edge=5, ang=80)
    badge = poly((256, 330, 6), (292, 354, 8), (280, 396, 10), (256, 410, 8), (232, 396, 10), (220, 354, 8))
    knot_.stroke(badge, GOLD.dark, 14)
    body(knot_, badge, GOLD, w=5, edge=4)
    knot_.fill(poly((256, 345), (276, 369), (264, 369), (264, 393), (248, 393), (248, 369), (236, 369), r=2), red.dark)
    shine(knot_, badge, badge.bbox(), 4, 28, 0.9)

    tuft = t.layer("sprout", root, pivot=(256, 90), r=B(lambda f: 6 * math.sin(TAU * 2 * f / END + 1) * calm(f) + 10 * settle(f, land + 3, 1, 20, 0.05) * smooth((f - land - 3) / 5) * calm(f, 20), 3))
    tuft.stroke(poly((256, 90), (256, 52), closed=False), green.dark, 19)
    tuft.stroke(poly((256, 90), (256, 52), closed=False), green.fill[0], 8)
    for a in (58, -58):
        # The two leaves are laid back by the wind and spring up again.
        blow = keyed((0, 0), (9, 0), (up - 3, -16, "out"), (up + 8, 62), (up + 32, 54), (land - 4, -38), (land + 6, 46), (land + 18, -14), (land + 32, 8), (land + 46, 0), (END, 0))
        g = tuft.group(pivot=(256, 56), r=B(lambda f, a=a: math.copysign(blow(f), a), 3))
        q = leaf(256, 56, a, 62, 34)
        g.stroke(q, green.dark, 14)
        body(g, q, green, w=5, edge=4)

    # Arms: hands on the hips, one fist ahead in the flight, one on the ground in the landing.
    ahead = (lambda f: smooth((f - up + 3) / 7) * (1 - smooth((f - land + 14) / 10)))
    for s in (-1, 1):
        def hand(f, s=s):
            crouch, k, a = during(f, 9, up + 4, 9), kneel(f), ahead(f)
            x, y = on((256 + s * 112, 344), f)
            x, y = lerp(x, 256 + s * 158, crouch), lerp(y, 414, crouch)
            tx, ty = (334, 34) if s > 0 else (134, 372)
            x, y = lerp(x, tx, a), lerp(y, ty, a)
            fall = during(f, land - 14, land, 6)
            x, y = lerp(x, 256 + s * 176, fall), lerp(y, 176, fall)
            tx, ty = (420, 226 + 8 * math.sin(f * 0.3)) if s > 0 else (112, 455)
            return lerp(x, tx, k), lerp(y, ty, k)
        limb("arm", hero, lambda f, s=s: on((256 + s * 94, 284), f), hand, 58, 58, lambda f, s=s: s * (1 - 0.0 * f), shell)
        fist = t.layer("fist", hero, pivot=(0, 0), d=B(hand, 2), s=B(lambda f, s=s: (100 * (1 + (0.35 * ahead(f) if s > 0 else 0.16 * kneel(f))),) * 2, 3))
        g = ell(0, 0, 24, 22)
        fist.stroke(g, red.dark, 15)
        body(fist, g, red, w=5, edge=5)
        for q in (-8, 1, 10):
            fist.stroke(poly((q, -14), (q + 1, -4), closed=False), red.dark, 3.4, o=70)
    spark(t, 196, 140, 0, 36, parent=root, dur=24)
    spark(t, 284, 300, land + 46, 46, parent=root, dur=40)
    spark(t, 196, 140, 144, 34, parent=root, dur=34)


@trophy("hush", fit=(0.98, (256, 486)))
def lotus(t):
    """The lotus goes to sleep petal by petal, sinks a little, and wakes with a light inside; a dragonfly
    flies round it all the while and settles again."""
    water, green = enamel("#2aa7c9"), enamel("#3fae5a")
    low = keyed((0, 0), (40, 0), (82, 26), (96, 26), (134, -7), (156, 2), (172, 0), (END, 0))       # how deep it sits
    shut = keyed((0, 0), (12, 0), (72, 1), (98, 1), (150, 0), (END, 0))                               # all of it, for the light and the water
    light = keyed((0, 0.35), (30, 0.25), (72, 0.1), (100, 1.0), (134, 1.1), (166, 0.35), (END, 0.35))
    sway = (lambda f: math.sin(TAU * f / END))

    pond = t.layer("pond")
    e = ell(256, 400, 226, 78)
    pond.stroke(e.move(0, 10), water.dark, 16)
    pond.stroke(e, water.dark, 16)
    pond.fill(e.move(0, 10), mix(water.dark, water.fill[2], 0.4))
    pond.fill(e, rad((256, 380), 230, (0, "#b8f6ff"), (0.35, "#58d2ea"), (0.8, "#1f93bd"), (1, "#166f9c")))
    pond.stroke(ell(256, 399, 214, 70), "#d9fbff", 4, o=70)
    pond.fill(ell(256, 396, 170, 50), rad((256, 392), 170, (0, "#fff3a0", 0.9), (0.5, "#ffd2e8", 0.4), (1, "#ffd2e8", 0)), o=B(lambda f: 80 * clamp(light(f) - 0.3), 4))
    rp = t.layer("ripples")
    rp.clip(ell(256, 400, 220, 73))
    for a, dur in ((-20, 80), (58, 84), (78, 84), (104, 74)):
        # Rings on the water: as it sinks and as it comes up again.
        def size(f, a=a, dur=dur):
            return clamp((f - a) / dur) if a >= 0 else clamp((f + 40) / 100)
        g = rp.group(pivot=(256, 404), s=B(lambda f, z=size: ((26 + 92 * z(f)),) * 2, 4), o=B(lambda f, a=a, z=size: 85 * (1 - z(f)) * (1 if a < 0 else smooth((f - a) / 6)) * (smooth((f - 150) / 30) if a < 0 and f > 100 else 1), 4))
        g.stroke(ell(256, 404, 190, 62), "#ffffff", 7)
    pads = t.layer("pads")
    for i, (cx, cy, rx, ry, a0) in enumerate(((122, 414, 78, 25, 24), (396, 424, 70, 22, 196))):
        g = pads.group(pivot=(cx, cy), d=B(lambda f, i=i: (2.5 * sway(f) + (-1, 1)[i] * 9 * during(f, 70, 130, 30), 4 * math.sin((f - 66 - 8 * i) * 0.2) * during(f, 66, 140, 16)), 4),
                       r=B(lambda f, i=i: 3 * math.sin((f - 70 - 8 * i) * 0.2) * during(f, 66, 140, 16), 4))
        p = join(arc(cx, cy, rx, ry, a0, a0 + 318, 8), Path([(cx, cy) * 3], False))
        g.stroke(p.move(0, 5), green.dark, 13)
        g.stroke(p, green.dark, 13)
        g.fill(p, lin((cx - rx, cy - ry), (cx + rx, cy + ry), "#8fe58a", "#3fae5a", "#237d46"))
        for j in range(6):
            q = math.radians(a0 + 30 + 52 * j)
            g.stroke(poly((cx, cy), (cx + rx * 0.78 * math.cos(q), cy + ry * 0.78 * math.sin(q)), closed=False), "#d2ffc8", 3, o=55)

    halo(t, (256, 262), 226, "#ff9ad8", 0.5, lambda f: 0.45 + 0.6 * light(f))

    # The dragonfly's way: up from the top petal, twice round the flower, before it and behind it, and home.
    home = (258, 124)

    def angle(f):
        return math.radians(720 * clamp((f - 27) / 98))

    def way(f):
        a, k = angle(f), smooth((f - 8) / 19) * (1 - smooth((f - 125) / 28))
        x, y = 256 + 162 * math.cos(a), 250 + 74 * math.sin(a) + 5 * math.sin(f * 0.21)
        over = -46 * math.sin(math.pi * clamp((f - 8) / 19)) - 60 * math.sin(math.pi * clamp((f - 125) / 28))
        rest = 8 * settle(f, 153, 1, 13, 0.14) * (1 - smooth((f - 166) / 10)) if f > 152 else 0
        return lerp(home[0], x, k), lerp(home[1], y, k) + over * 0.9 + rest

    def heading(f):
        a, k = angle(f), smooth((f - 8) / 16) * (1 - smooth((f - 128) / 24))
        return lerp(9, -66 * math.sin(a), k) + 30 * math.sin(math.pi * clamp((f - 8) / 17)) - 38 * math.sin(math.pi * clamp((f - 126) / 26))

    def depth(f):
        return 1 + 0.17 * math.sin(angle(f)) * during(f, 20, 132, 10)
    flying = (lambda f: during(f, 7, 155, 8))

    def dragonfly(name, front):
        behind = (lambda f: 27 < f < 125 and math.sin(angle(f)) < -0.001)
        fly = t.null(name, pivot=(0, 0), d=B(way, 2), r=B(heading, 2), s=B(lambda f: (112 * depth(f),) * 2, 3))
        shown = B(lambda f: 100 if behind(f) != front else 0, 1)
        w = t.layer(name + " wings", fly, o=shown)
        for s in (-1, 1):
            for a, l_ in ((68, 76), (108, 64)):
                beat = (lambda f, a=a: 0.78 + 0.22 * math.sin(f * 0.7 + a) if flying(f) > 0.5 else 0.97 + 0.03 * math.sin(f * 0.7 + a) * flying(f))
                g = w.group(pivot=(0, -8), s=B(lambda f, b=beat: (100, 100 * b(f)), 2), r=B(lambda f, s=s, a=a: s * (10 * math.sin(f * 0.7 + a) * flying(f) + (8 * (1 - flying(f)) if a < 90 else 0)), 2))
                p = leaf(0, -8, s * a, l_, 25)
                g.stroke(p, "#1f6f86", 9, o=90)
                g.fill(p, lin((-40, -40), (40, 20), "#ffffff", "#bff3ff", "#7fd6ee"), o=88)
                q0, q1 = p.pts[0][:2], p.pts[1][:2]
                g.stroke(poly((lerp(q0[0], q1[0], 0.2), lerp(q0[1], q1[1], 0.2)), (lerp(q0[0], q1[0], 0.82), lerp(q0[1], q1[1], 0.82)), closed=False), "#3f9fc0", 2.6, o=70)
        b_ = t.layer(name + " body", fly, o=shown)
        # The tail trails: it swings out of every bend.
        curl = (lambda f: -0.5 * (heading(min(f + 3, END)) - heading(max(f - 3, 0))))
        tail = Morph(lambda f: spline((0, 0), (curl(f) * 0.35, 32), (curl(f), 64), closed=False), 3)
        b_.stroke(tail, "#124a66", 19)
        b_.stroke(tail, lin((0, 0), (0, 64), "#4fe0d0", "#2a9ad8"), 10)
        for y in (18, 33, 48):
            b_.group(pivot=(0, y), d=B(lambda f, y=y: (curl(f) * (y / 64) ** 1.5, 0), 3)).stroke(poly((-5, y), (5, y), closed=False), "#124a66", 3.6)
        for q, c_ in ((ell(0, -8, 12, 15), "#35c9c0"), (ell(0, -30, 14, 12), "#4fe0d0")):
            b_.stroke(q, "#124a66", 11)
            b_.fill(q, lin((-10, -30), (10, 6), "#d2fff6", c_, "#1d8f9a"))
        for s in (-1, 1):
            b_.fill(ell(s * 8, -33, 6.4, 7.4), "#1d1426")
            b_.fill(ell(s * 8 - 1.8, -36, 2.4), "#ffffff")
    dragonfly("fly behind", False)

    # The flower, all of it on one layer, cut off by the water it sits in.
    fl = t.layer("flower")
    fl.mask = Morph(lambda f: (lambda y: join(arc(256, y, 226, 34, 0, 180, 6), poly((30, -20), (482, -20), closed=False)))(lerp(462, 382, smooth(shut(f) * 1.6 - 0.6))), 3)
    root = fl.group(pivot=(256, 396), d=B(lambda f: (0, low(f)), 3), r=B(lambda f: 1.6 * sway(f) + 1.5 * math.sin(f * 0.16) * during(f, 74, 130, 16), 4))

    back, mid, near = enamel("#e0489f"), enamel("#f26ab6"), enamel("#ff8fcb")
    rows = [(a, 252, 92, back, "#ffc6e8", 0.21) for a in (-50, 50, -26, 26, 0)] + [(a, 196, 88, mid, "#ffd9f0", 0.30) for a in (-74, 74, -42, 42, -14, 14)] \
        + [(a, 138, 84, near, "#fff0fa", 0.31) for a in (-92, 92, -62, 62, -32, 32, 0)]
    # Shut, the outer petals are the shorter ones, so that the bud has a point. The widest go first when it shuts, the innermost first when it opens.
    turns = {p: i for i, p in enumerate(sorted(range(len(rows)), key=lambda i: (-abs(rows[i][0]), rows[i][0])))}

    def petal(i):
        a, l_, w, mat, tipc, keep = rows[i]
        n = turns[i]
        b0, b1 = 10 + 2.5 * n, 92 + 2.3 * (len(rows) - n)
        go = keyed((0, 0), (b0, 0), (b0 + 26, 1.03), (b0 + 34, 1), (b1, 1), (b1 + 30, -0.07), (b1 + 42, 0), (END, 0))
        nudge = (lambda f: 5 * settle(f, 153, 1, 14, 0.13) * (1 - smooth((f - 166) / 10)) if f >= 153 else 0.0) if i == 4 else (lambda f: 0.0)
        g = root.group(pivot=(256, 396), r=B(lambda f: a * lerp(1, keep, go(f)) * (1 + 0.012 * math.sin(TAU * 2 * f / END)) + nudge(f), 3),
                       s=B(lambda f: (100 * (1 + 0.06 * go(f)), 100 * (1 - 0.23 * abs(a) / {252: 50, 196: 74, 138: 92}[l_] * go(f))), 3))
        y = 396
        p = Path([(256, y, 256 - w * 0.5, y - l_ * 0.10, 256 + w * 0.5, y - l_ * 0.10), (256 + w * 0.5, y - l_ * 0.52, 256 + w * 0.58, y - l_ * 0.32, 256 + w * 0.40, y - l_ * 0.76),
                  (256, y - l_, 256 + w * 0.10, y - l_ * 0.92, 256 - w * 0.10, y - l_ * 0.92), (256 - w * 0.5, y - l_ * 0.52, 256 - w * 0.40, y - l_ * 0.76, 256 - w * 0.58, y - l_ * 0.32)])
        g.stroke(p, mat.dark, 14)
        g.fill(p, lin((256, y - l_), (256, y), tipc, mat.fill[0], mat.fill[1], mat.fill[2]))
        g.fill(Path([p.pts[0], p.pts[1], p.pts[2]]), lin((256, y - l_), (256, y), (0, "#fd55a1", 0.08), (1, "#9436c5", 0.50)))
        # What burns inside comes through the petals from below.
        g.fill(p, lin((256, y), (256, y - l_ * 0.8), (0, "#fff6b0", 0.95), (0.5, "#ffd98a", 0.55), (1, "#ffd98a", 0)), o=B(lambda f: 78 * clamp(light(f) - 0.35), 4))
        g.stroke(p.inset(6), lin((256 - w / 2, y - l_), (256 + w / 2, y), (0, "#ffffff", 0.95), (0.6, "#ffffff", 0.15), (1, "#ffffff", 0)), 4.5)
        for dx in (-0.16, 0.16):
            g.stroke(spline((256 + w * dx * 0.5, y - l_ * 0.2), (256 + w * dx, y - l_ * 0.5), (256 + w * dx * 0.5, y - l_ * 0.8), closed=False), mat.dark, 3, o=35)
    for i in range(5):
        petal(i)
    core = root.group(pivot=(256, 340), s=B(lambda f: (100 * (1 - 0.5 * shut(f)) * (0.92 + 0.12 * light(f)),) * 2, 4))
    glow(core, (256, 296), 110, "#fff0a0", 0.95, opacity=B(lambda f: 100 * clamp(0.3 + 0.7 * light(f)), 4))
    for i in range(9):
        a = math.radians(-160 + 140 * i / 8)
        x, y = 256 + 44 * math.cos(a), 320 + 50 * math.sin(a)
        core.stroke(poly((256, 336), (x, y), closed=False), "#e09a1c", 5)
        core.fill(ell(x, y, 7), "#9a5a08")
        core.fill(ell(x, y, 4.6), "#ffe26b")
    for i in range(5, len(rows)):
        petal(i)
    for i, (x, y, r) in enumerate(((250, 304, 12), (260, 325, 6))):
        g = root.group(pivot=(x, y), d=B(lambda f, i=i: (0, 5 * math.sin(TAU * (f / END + 0.1 * i))), 6))
        g.fill(ell(x, y, r), rad((x, y - r * 0.4), r * 1.35, "#fffeff", "#e483ce", "#a84f9c"))
        g.fill(ell(x - r * 0.33, y - r * 0.33, r * 0.32), "#ffffff")
    # The light in the shut flower, like a lantern's.
    lamp = t.layer("lamp", pivot=(256, 330), d=B(lambda f: (0, low(f)), 4), s=B(lambda f: (100 * (0.8 + 0.3 * light(f)),) * 2, 4))
    glow(lamp, (256, 330), 132, "#fff3a8", 0.85, opacity=B(lambda f: 56 * during(f, 78, 136, 26), 4))
    ring_ = t.layer("waterline", pivot=(256, 416), s=B(lambda f: (100 * (1 + 0.25 * (1 - shut(f)) + 0.02 * math.sin(f * 0.2)),) * 2, 3), o=B(lambda f: 90 * smooth(shut(f) * 3 - 2), 3))
    ring_.stroke(arc(256, 409, 74, 13, -8, 188, 6), "#eaffff", 6)
    dragonfly("fly", True)
    for i in range(8):
        t0 = 98 + 5 * i
        x = 256 + 64 * math.sin(i * 2.4)
        mote(t, [(256 + (x - 256) * 0.5, 300), (x, 236), (x + 12 * math.sin(i), 170), (x - 8, 110)], t0, min(t0 + 50, END - 2), 5 + i % 3, ("#fff3a8", "#ffffff", "#ffc6e8")[i % 3])
    spark(t, 150, 196, 0, 36, dur=30)
    spark(t, 330, 214, 146, 38, dur=33)
    spark(t, 108, 388, 110, 32)


@trophy("lightspeed", fit=(0.98, (256, 256)))
def bolt(t):
    """The bolt winds itself up and is gone: from corner to corner through its own ring, thin as a wire,
    and back with a snap, while the ring is left spinning like a hoop."""
    c, R = (256, 256), 222
    go, home = 40, 77
    # The ring's speed: it winds up with the bolt, is driven on by every pass and runs down.
    pace = [smooth((f - 8) / 34) * (1 - smooth((f - 74) / 68)) for f in range(END + 1)]
    turned_ = [0.0]
    for v in pace[1:]:
        turned_.append(turned_[-1] + v)
    whirl = (lambda f: (lambda i: lerp(turned_[i], turned_[min(i + 1, END)], f - i))(min(int(f), END)) / turned_[-1])
    lean0 = 19.5
    tilt = (lambda f: math.radians(lean0 + 720 * whirl(f) + 11 * math.sin((f - 122) * 0.15) * during(f, 122, 174, 16)))
    roll = (lambda f: -24 + 15 * math.sin((f - 30) * 0.105) * during(f, 20, 158, 26) + 1.5 * math.sin(TAU * f / END))

    warm = keyed((0, 0.9), (10, 0.85), (go - 3, 1.25, "out"), (go + 4, 0.8), (home - 1, 0.75, "out"), (home + 5, 1.35), (home + 40, 0.95), (END, 0.9))
    halo(t, c, 246, "#4f7bff", 0.62, warm)
    hoop = t.null("ring", pivot=c, r=B(roll, 3), s=B(lambda f: (100 - 7 * during(f, 14, go + 2, 16) + 4 * settle(f, home + 2, 1, 20, 0.07) * (f > home + 2),) * 2, 3))
    blue = enamel("#3f6bff")

    # Every other frame will do, but for those where the ring goes over its edge.
    over = [f for f in range(END) if (math.sin(tilt(f)) > 0) != (math.sin(tilt(f + 1)) > 0)]
    beats = sorted({*range(0, END + 1, 2), *over, *[f + 1 for f in over]})

    class Turning(Morph):
        def frames(self):
            return beats

    def half(name, front):
        """The half of the ring this side of the bolt, or beyond it: which one that is changes as it turns."""
        for low in (1, -1):
            g = t.layer(name, hoop, o=B(lambda f, low=low: 100 if (math.cos(tilt(f)) * low >= 0) == front else 0, 1))

            def at(f, more=0.0, dy=0.0, low=low):
                flat = math.sin(tilt(f))
                return arc(c[0], c[1] + dy, R, low * R * math.copysign(max(abs(flat), 0.09), flat), -more, 180 + more, 4)
            # The near half has square ends and lies over the round ones of the far half: no seam at any tilt.
            g.stroke(Turning(at), blue.dark, 37, cap=1 if front else 2)
            g.stroke(Turning(lambda f, at=at: at(f, 1.2)), lin((34, 220), (478, 300), "#7fe3ff", "#3f6bff", "#b98cff", "#ffffff", "#5ba8ff", "#3f49d8", "#8fe9ff"), 21, cap=1 if front else 2)
            g.stroke(Turning(lambda f, at=at: at(f, 0, -5)), "#ffffff", 5, o=85, cap=1)

    def runner(name, front):
        """Two sparks that chase each other round the ring."""
        for j in range(2):
            def at(f, j=j):
                a = math.radians(360 * 2 * f / END + 180 * j + 720 * whirl(f))
                return c[0] + R * math.cos(a), c[1] + R * math.sin(a) * math.sin(tilt(f)), math.sin(a) * math.cos(tilt(f))
            g = t.layer(name, hoop, pivot=(0, 0), d=B(lambda f, at=at: at(f)[:2], 2), o=B(lambda f, at=at: 100 if (at(f)[2] >= 0) == front else 0, 1))
            glow(g, (0, 0), 46, "#a9f0ff", 0.95)
            g.fill(ell(0, 0, 12.5), "#ffffff")
    half("ring back", False)
    runner("run back", False)

    # The way of the dash: the head goes from point to point, the tail comes after, and the bolt is what is between.
    stops = [(go, c), (go + 6, (404, 108)), (go + 15, (108, 404)), (go + 22, (110, 112)), (go + 31, (396, 394)), (home, c)]

    def head(f):
        if f <= stops[0][0] or f >= stops[-1][0]:
            return c
        for (a, p), (b, q) in zip(stops, stops[1:]):
            if f <= b:
                k = clamp((f - a) / (b - a))
                k = k * k * k * (k * (6 * k - 15) + 10) if a != go else k ** 1.6 * (2 - k ** 1.6)
                return lerp(p[0], q[0], k), lerp(p[1], q[1], k)

    lag = 3.2

    def streak(f):
        """(middle, along, across): where the bolt is and how far it is drawn out."""
        h, q = head(f), head(f - lag)
        far = math.dist(h, q)
        small = keyed((0, 1), (go - 2, 1), (go + 4, 0.56), (home - 2, 0.54, "out"), (home + 5, 1), (END, 1))(f)
        return ((h[0] + q[0]) / 2, (h[1] + q[1]) / 2), small + far / 500, small / (1 + far / 150)
    heading = keyed((0, 0), (go - 6, 0), (go, 24.5), (go + 14, 24.5), (go + 17, -20.5), (go + 20, -20.5), (go + 23, -65.5), (home - 1, -65.5, "out"),
                    (home + 9, 16), (home + 20, -9), (home + 32, 5), (home + 46, -2), (home + 60, 0), (END, 0))
    gather = keyed((0, 0), (8, 0), (go - 3, 1, "in"), (go + 2, 0), (END, 0))
    shake = (lambda f: math.sin(f * 0.72) * smooth((f - 10) / 24) * (f < go))
    snap = (lambda f: 0.20 * settle(f, home + 2, 1, 19, 0.075) * smooth((f - home - 1) / 4) if f > home else 0.0)

    def size(f):
        _, along, across = streak(f)
        g, s = gather(f), snap(f)
        return 100 * across * (1 - 0.05 * g) * (1 - 0.6 * s), 100 * along * (1 - 0.30 * g) * (1 + s)
    place = t.null("dash", pivot=c, d=B(lambda f: (streak(f)[0][0] - 256 + 4 * shake(f), streak(f)[0][1] - 256 - 3 * shake(f) + 14 * gather(f) - 5 * math.sin(TAU * f / END) * calm(f)), 1),
                   r=B(lambda f: 20.5 + heading(f) + 2.4 * shake(f), 1))
    # Its own axis stands upright here, so that it is drawn out along its length.
    along = t.null("stretch", place, pivot=c, s=B(size, 1))
    hit = t.null("bolt", along, pivot=c, r=-12.5)
    l = t.layer("bolt", hit, pivot=c, s=(96, 96))
    z = poly((300, 22), (132, 282), (238, 282), (196, 490), (384, 204), (276, 204), r=12)
    yaw = keyed((0, 0), (go - 4, -22), (go + 2, 0), (home, 0), (home + 14, 34), (home + 34, -22), (home + 54, 12), (home + 74, -3), (home + 90, 0), (END, 0))
    f_ = slab(l, c, z, 46, yaw, GOLD, w=17, n=6, step=3)
    body(f_, z, GOLD, w=6, edge=8, fill=["#fffbd0", "#ffe45c", "#ffc927", "#fff3a0", "#ffb81e", "#f79411"])
    f_.fill(poly((288, 68), (259, 237), (212, 264), (170, 265)), "#fffdb4")
    f_.fill(poly((258, 240), (352, 224), (220, 447)), lin((265, 233), (272, 406), "#ff8616", "#f25119"))
    f_.stroke(poly((284, 87), (259, 237), (223, 420), closed=False), "#ffffed", 5, o=88)
    # Cut like a stone: a ridge runs down it.
    for tri, col, o in ((poly((288, 58), (146, 276), (206, 250)), "#ffffff", 45), (poly((278, 210), (364, 212), (286, 244)), "#ffffff", 50), (poly((240, 288), (212, 440), (272, 300)), "#ffffff", 30),
                        (poly((366, 218), (216, 448), (286, 262)), "#d8620c", 40)):
        f_.fill(tri.scale(0.92, None, (sum(p[0] for p in tri.pts) / 3, sum(p[1] for p in tri.pts) / 3)), col, o=o)
    # White hot while it is wound up and while it flies.
    f_.fill(z, "#ffffff", o=B(lambda f: 78 * smooth((f - 16) / 24) * (1 - smooth((f - home) / 12)), 2))
    for a, b in ((home + 16, home + 48), (146, 178)):
        shine(f_, z, z.bbox(), a, b, 0.85)
    half("ring front", True)
    runner("run front", True)

    def fleck(g, i):
        col = ("#ffffff", "#8fe9ff", "#ffe26b")[i % 3]
        glow(g, (0, 0), 20, col, 0.6)
        g.fill(poly((0, -11), (4.5, 0), (0, 11), (-4.5, 0)), col)
    for n, (f0, p) in enumerate(stops[1:-1]):
        # Where it turns on its heel sparks fly on, out of the corner.
        burst(t, None, (lerp(p[0], 256, 0.1), lerp(p[1], 256, 0.1)), 6, f0 - 1, fleck, power=74, spread_=210, dur=32, seed=3 + n, stagger=0.2, fall=0.25,
              lead=math.degrees(math.atan2(256 - p[1], 256 - p[0])))
    burst(t, None, c, 14, home, fleck, power=212, up=0.78, spread_=352, dur=44, seed=17, stagger=0.2, fall=0.1)
    spark(t, 262, 120, 0, 44, parent=hit, dur=26)
    spark(t, 262, 120, home + 26, 46, parent=hit)
    spark(t, 232, 400, 138, 40, parent=hit, dur=40)


@trophy("new_year", fit=(0.96, (256, 250)))
def globe(t):
    c, R = (256, 220), 170
    tip = keyed((0, 0), (21, -8, "soft"), (47, 10, "soft"), (71, -6, "soft"), (94, 3), (116, -1), (138, 0), (END, 0))
    ground(t, y=486, r=150)
    root = t.null("globe", pivot=(256, 474), r=B(tip, 2))
    back = t.layer("glass back", root)
    ball = ell(*c, R)
    back.stroke(ball, "#1f4f8a", 16)
    back.fill(ball, rad((230, 170), 240, (0, "#4a78c9"), (0.5, "#27488f"), (1, "#152a5e")))
    glow(back, (256, 250), 150, "#ffe08a", 0.3)
    sc = t.layer("scene", root)
    sc.clip(ell(*c, R - 4))
    for cx, cy, rx, ry, col in ((140, 372, 130, 66, "#b9cdf0"), (370, 376, 140, 70, "#cbdcf6"), (256, 392, 220, 70, "#ffffff")):
        sc.fill(ell(cx, cy, rx, ry), lin((cx, cy - ry), (cx, cy + ry * 0.4), "#ffffff", col, tone(col, -0.1)))
    # A warm cabin behind the tree in the snow globe.
    cabin = sc.group(pivot=(151, 312), r=-5)
    body(cabin, rrect(110, 255, 88, 63, 9), enamel("#a86249"), w=7, edge=3)
    roof = poly((99, 261), (153, 213), (209, 261), closed=False)
    cabin.stroke(roof, "#51447d", 31)
    cabin.stroke(roof, "#fffaff", 19)
    cabin.stroke(roof.move(0, 6), "#b3e8ff", 6)
    for x in (132, 164):
        glow(cabin, (x, 286), 42, "#ffc831", 0.8, opacity=B(wave(26, 2, 0, 72), 5))
        cabin.fill(rrect(x-9, 273, 18, 24, 4), "#fff9b8")
    sc.fill(ell(164, 330, 76, 22), "#edfaff")
    tree = t.null("tree", root, pivot=(256, 344), d=(22, -22), s=(84, 100), r=B(lambda f: -0.55 * tip(max(f - 5, 0)) + 1.2 * math.sin(TAU * f / END), 3))
    tr = t.layer("fir", tree)
    tr.stroke(poly((256, 318), (256, 350), closed=False), "#4a2410", 36)
    tr.stroke(poly((256, 318), (256, 350), closed=False), "#9a5a30", 20)
    green = enamel("#2fa655")
    for y, w, h in ((332, 108, 92), (276, 88, 84), (222, 66, 78)):
        p = Path([(256, y - h, 244, y - h * 0.7, 268, y - h * 0.7), (256 + w, y - 4, 256 + w * 0.5, y - h * 0.26, 256 + w + 2, y + 8), (256 + w * 0.5, y + 8, 256 + w * 0.76, y + 12, 256 + w * 0.36, y - 2),
                  (256, y + 8, 256 + w * 0.22, y + 14, 256 - w * 0.22, y + 14), (256 - w * 0.5, y + 8, 256 - w * 0.36, y - 2, 256 - w * 0.76, y + 12), (256 - w, y - 4, 256 - w - 2, y + 8, 256 - w * 0.5, y - h * 0.26)])
        tr.stroke(p, green.dark, 15)
        body(tr, p, green, w=6, edge=5, ang=64)
        for dx in (-0.62, 0.05, 0.66):
            q = arc(256 + w * dx, y - 6 - (1 - abs(dx)) * 12, 18, 8, 200, 340, 3)
            tr.stroke(q, "#ffffff", 8, o=92)
    cols = ("#ff4d5e", "#ffd23f", "#4fb6ff", "#ff8ad0", "#ffffff")
    for i, (x, y) in enumerate(((210, 312), (256, 322), (304, 310), (228, 262), (284, 264), (244, 212), (270, 208), (180, 326), (332, 324))):
        g = t.layer("light", tree, pivot=(x, y))
        col = cols[i % 5]
        glow(g, (x, y), 26, col, 0.95, opacity=B(lambda f, i=i: 50 + 50 * math.sin(TAU * (3 * f / END + i * 0.37)), 5))
        g.fill(ell(x, y, 11), green.dark)
        g.fill(ell(x, y, 8), B(lambda f, col=col, i=i: mix(tone(col, -0.16), tone(col, 0.06), 0.5 + 0.5 * math.sin(TAU * (3 * f / END + i * 0.37))), 5))
        g.fill(ell(x - 2.4, y - 2.8, 2.6), "#ffffff", o=95)
    top = t.layer("star", tree, pivot=(256, 140), r=B(lambda f: 10 * math.sin(TAU * f / END), 6), s=B(lambda f: (100 + 8 * math.sin(TAU * 3 * f / END),) * 2, 5))
    glow(top, (256, 140), 66, "#ffe26b", 0.9)
    s = star(256, 140, 29, 13, 5, round_out=3)
    top.stroke(s, GOLD.dark, 13)
    top.fill(s, lin((230, 112), (282, 168), *GOLD.fill[1:6]))
    snow = t.layer("snow", root)
    snow.clip(ell(*c, R - 6))
    for i in range(26):
        x = 100 + (i * 73) % 312
        v = 1 if i % 3 else 2
        y0 = (i * 97) % 360
        r = 3.4 + (i * 7) % 4

        def at(f, x=x, v=v, y0=y0, i=i):
            y = 40 + (y0 + 360 * v * f / END) % 360
            # Shaken snow flies about more than it falls.
            return x - 256 + 14 * math.sin(TAU * (2 * f / END) + i) + 1.4 * tip(max(f - 4, 0)) * math.sin(i), y - 220

        def seen(f, v=v, y0=y0):
            k = ((y0 + 360 * v * f / END) % 360) / 360
            return 100 * clamp(min(k, 1 - k) * 14)
        g = snow.group(pivot=(256, 220), d=B(at, 3), o=B(seen, 3))
        g.fill(ell(256, 220, r), "#ffffff")
    gl = t.layer("glass", root)
    gl.fill(ball, rad(c, R, (0.62, "#bfe6ff", 0), (0.9, "#bfe6ff", 0.22), (1, "#e9f8ff", 0.5)))
    gl.stroke(ball, lin((120, 60), (390, 380), "#f2fbff", "#8fd0f5", "#4a90cf", "#cdeeff"), 8)
    gl.stroke(arc(*c, R - 24, R - 24, 192, 244, 5), "#ffffff", 15, o=85)
    gl.stroke(arc(*c, R - 24, R - 24, 254, 264, 3), "#ffffff", 15, o=85)
    gl.stroke(arc(*c, R - 20, R - 20, 12, 50, 4), "#ffffff", 7, o=50)
    for a, b in ((10, 48), (112, 156)):
        shine(gl, ball, ball.bbox(), a, b, 0.4)
    base = t.layer("base", root)
    red = enamel("#d8263a")
    foot_ = join(arc(256, 372, 124, 24, 180, 0, 6), spline((380, 372, 0), (396, 420), (412, 452, 0), closed=False), arc(256, 452, 156, 26, 0, 180, 8), spline((100, 452, 0), (116, 420), (132, 372, 0), closed=False))
    base.stroke(foot_, red.dark, 16)
    base.fill(foot_, lin((100, 380), (412, 400), "#a80f24", "#f0485a", "#ff8f94", "#e0303f", "#b01226", "#7f0819"))
    for y, r0, r1 in ((372, 126, 128), (446, 155, 158)):
        h = join(arc(256, y, r0 + 3, 25, 0, 180, 8), arc(256, y + 17, r1 + 3, 25, 180, 0, 8))
        base.stroke(h, GOLD.dark, 12)
        base.fill(h, lin((96, y), (416, y), *round_bands(GOLD)))
        base.stroke(arc(256, y + 5, r0, 24.5, 14, 166, 8), GOLD.hi, 3.4, o=90)
    plate = rrect(196, 412, 120, 42, 12)
    base.stroke(plate, GOLD.dark, 14)
    body(base, plate, GOLD, w=5, edge=4)
    base.fill(text("01.01", FONT, 30, 255, 434, -1), GOLD.dark)
    spark(t, 148, 120, 30, 40, parent=root)
    spark(t, 372, 408, 84, 34, parent=root)
    spark(t, 352, 110, 128, 40, parent=root)


@trophy("hidden", fit=(0.96, (256, 490)))
def covered(t):
    """A trophy under a cloth: something stirs there."""
    ground(t, y=484, r=160)
    stir = (lambda f: ring(f, 40, 1, 22, 0.05) + ring(f, 104, -0.8, 22, 0.05) * clamp((END - f) / 20))
    base = t.layer("base")
    plinth(base, 256, 436, 250, 34, enamel("#3a3350"), r=12)
    plinth(base, 256, 424, 214, 16, GOLD, r=5)
    vio = enamel("#7a3fe0")
    root = t.null("cloth", pivot=(256, 430), r=B(lambda f: 4 * stir(f), 2), s=B(lambda f: (100 - 4 * stir(f)**2 + 0.8 * math.sin(TAU * 2 * f / END), 100 + 5 * stir(f)**2 - 0.8 * math.sin(TAU * 2 * f / END)), 3))
    hem = [(112, 436), (148, 452), (184, 440), (220, 458), (256, 446), (292, 458), (328, 440), (364, 452), (400, 436)]

    def drape(f):
        # Move the sides and hem in one contour. Joining them after the sway
        # merged their corner vertices only on some frames.
        h = [(x + 5 * math.sin(TAU * (2 * f / END) + i * 1.1),
              y + 5 * math.sin(TAU * (2 * f / END) + i * 1.7)) for i, (x, y) in enumerate(hem)]
        s = stir(f)
        fabric = spline((256, 56), (318, 62), (352, 106), (400, 152), (404, 214), (372, 292),
                        (382, 366), (*h[-1], 0), *reversed(h[1:-1]), (*h[0], 0),
                        (130, 366), (140, 292), (108, 214), (112, 152), (160, 106), (194, 62))
        return fabric.map(lambda x, y: (x + 10 * s * clamp(1 - y / 420), y))
    m = Morph(drape, 3)
    l = t.layer("drape", root)
    l.stroke(m, vio.dark, 16)
    l.fill(m, lin((110, 60), (400, 440), "#b184ff", "#8f55f0", "#7a3fe0", "#5a24b8", "#431694"))
    folds = t.layer("folds", root)
    folds.clip(m)
    folds.fill(m, rad((267, 248), 183, (0, "#321073", 0.81), (0.63, "#3e158a", 0.67), (1, "#4e34bb", 0)))
    for i, (x, y, r) in enumerate(((196, 146, 19), (315, 120, 26), (150, 302, 15), (335, 330, 20),
                                  (190, 379, 17), (275, 390, 11), (362, 215, 15), (250, 90, 14))):
        stitch = folds.group(pivot=(x, y), r=B(wave(9, 2, i/8), 5), o=B(wave(22, 2, i/8, 70), 5))
        stitch.fill(spark_path(r, 0.31).move(x, y), "#ffde81" if i % 2 else "#cfbbff")
    for i, (x0, x1, x2, o) in enumerate(((166, 148, 148, 60), (212, 196, 184, 50), (250, 232, 220, 36), (286, 300, 292, 50), (330, 342, 328, 60), (366, 384, 364, 60))):
        def fold(f, x0=x0, x1=x1, x2=x2, i=i):
            return spline((x0, 120 + 30 * abs(i - 2.5)), (x1, 290), (x2 + 5 * math.sin(TAU * 2 * f / END + i), 462), closed=False)
        folds.stroke(Morph(fold, 6), "#3a1088", 15, o=o)
        folds.stroke(Morph(lambda f, g=fold: g(f).move(-13, 0), 6), "#d3b8ff", 7, o=o * 0.8)
    folds.fill(ell(196, 108, 64, 34, -34), rad((196, 108), 64, (0, "#ffffff", 0.55), (1, "#ffffff", 0)))
    folds.stroke(Morph(lambda f: spline(*[(x + 5 * math.sin(TAU * (2 * f / END) + i * 1.1), y - 6 + 5 * math.sin(TAU * (2 * f / END) + i * 1.7)) for i, (x, y) in enumerate(hem)], closed=False), 3), GOLD.dark, 26)
    folds.stroke(Morph(lambda f: spline(*[(x + 5 * math.sin(TAU * (2 * f / END) + i * 1.1), y - 6 + 5 * math.sin(TAU * (2 * f / END) + i * 1.7)) for i, (x, y) in enumerate(hem)], closed=False), 3), lin((110, 430), (400, 450), *GOLD.fill), 13)
    e = t.layer("edge", root)
    e.stroke(m, lin((110, 60), (400, 440), "#4a1aa0", "#36107a", "#280a5e"), 8)
    q = t.layer("question", root, pivot=(256, 250), s=B(lambda f: (94 + 3 * math.sin(TAU * 2 * f / END),) * 2, 6))
    # A faceted clasp catches the light as something stirs beneath the cloth.
    seal = poly((256, 129), (357, 196), (357, 304), (256, 371), (155, 304), (155, 196), r=26)
    q.stroke(seal.move(0, 7), "#280f64", 19)
    body(q, seal, GOLD, w=6, edge=4)
    face = seal.inset(14)
    q.fill(face, rad((287, 315), 185, "#6e43ec", "#4826c2", "#231973"))
    q.stroke(face, "#6835b8", 5)
    q.fill(poly((177, 205), (254, 153), (336, 205), (296, 201), (213, 244), (177, 249), r=10), "#ac91ff", o=42)
    g = text("?", FONT, 154, 256, 252)
    q.stroke([p.move(4, 7) for p in g], "#2a0a66", 20, o=60)
    q.stroke(g, GOLD.dark, 18)
    q.fill(g, lin((200, 170), (320, 330), *GOLD.fill))
    q.stroke(g, lin((200, 170), (320, 330), (0, GOLD.hi, 1), (0.5, GOLD.hi, 0.6), (1, GOLD.hi, 0.1)), 3.4)
    for i, (x, y, t0) in enumerate(((120, 120, 44), (398, 110, 50), (96, 300, 108), (420, 292, 114), (256, 30, 48), (150, 60, 112))):
        spark(t, x, y, t0, 26 + i % 3 * 6, 44, 90, (0, -8), "#ffe9a8")
    for a, b in ((8, 36), (134, 172)):
        shine(e, m, m.bbox(), a, b, 0.35)
