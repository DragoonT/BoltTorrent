"""More beasts of the secret awards: a pelican, a snail, a faithful dog, a wolf under the moon."""
from acting import *  # noqa: F403
from art import trophy
from art.beasts import Pace, bend_leg, blinks, eye, gaze, lid, once, part, posed, sea, sway, tube, whole  # noqa: F401
from art.intake import cube  # noqa: F401


def fishy(g, colour, k=1.0):
    """A small round fish about (0, 0), looking to the right."""
    m = enamel(colour)
    tail = spline((-14, 0), (-33, -16, 0), (-27, 0), (-33, 16, 0)).scale(k, c=(0, 0))
    trunk = spline((26, 1), (10, -16), (-10, -12), (-20, 0), (-10, 12), (10, 16)).scale(k, c=(0, 0))
    g.stroke([tail, trunk], m.dark, 9 * k)
    g.fill(tail, m.fill[2])
    g.fill(trunk, lin((0, -16 * k), (0, 16 * k), *m.fill))
    g.fill(spline((-6, -9), (4, -11), (12, -9), (3, -7)).scale(k, c=(0, 0)), "#ffffff", o=70)
    g.fill(ell(13 * k, -3 * k, 6.4 * k), "#ffffff")
    g.fill(ell(14.6 * k, -2.6 * k, 3.4 * k), "#14101c")


@trophy("big_catch", fit=(0.97, (252, 492)))
def pelican(t):
    """It throws its head back and swallows the whole catch, and the whole catch comes back up."""
    white = Mat(["#4a5a80", "#7486b0", "#4a5a80"], ["#ffffff", "#eef3fb", "#b9c8e2"], "#ffffff", "#7488b4")
    beak, wood = enamel("#ffa21f"), enamel("#9a6238")
    raised, gulp, down, burp, caught = 32, 62, 92, 117, 151
    sea(t, "water behind", 450, 4, 3, 0.8, enamel("#2378c9"), deep=20, x0=66, x1=366, foam=False, step=9, m=8)
    post = t.layer("post")
    for x, y0 in ((178, 446), (254, 448)):
        p = rrect(x - 27, y0 - 30, 54, 64, 8)
        part(post, p, wood, w=6, edge=5, ang=10)
        part(post, ell(x, y0 - 30, 31, 10), wood, w=5, edge=0.1, hi=0, lo=0)
        for j in range(2):
            wrap = arc(x, y0 - 6 + j * 11, 29, 8, 0, 180)
            post.stroke(wrap, "#693211", 14)
            post.stroke(wrap, "#ecbd67", 7)
    sea(t, "water", 459, 4, 3, 0.0, enamel("#2f9be8"), deep=13, x0=58, x1=374, step=9, m=8)

    # ---- how it moves
    rumble = (lambda f: math.sin(f * 1.25) * during(f, down + 10, burp, 8))
    squat = keyed((0, 0), (8, 0), (19, 14), (raised, 24), (gulp - 4, 25), (gulp + 5, 6), (down - 8, 0), (down + 2, 14, "out"), (down + 12, 6), (burp - 3, 20), (burp + 4, 0, "out"), (burp + 12, 16), (caught - 6, 8), (caught + 3, 15), (caught + 14, -1), (170, 0), (END, 0))
    squash = keyed((0, 0), (8, 0), (20, 0.07), (raised, -0.03), (gulp, 0.0), (gulp + 6, -0.07), (down - 4, -0.03), (down + 3, 0.09), (down + 12, 0.02), (burp - 3, 0.12), (burp + 3, -0.09), (burp + 11, 0.05), (burp + 20, 0), (caught, -0.02), (caught + 5, 0.08), (caught + 14, -0.03), (171, 0), (END, 0))
    lean = keyed((0, 0), (8, 0), (20, 0.03), (raised, -0.10), (gulp - 2, -0.12), (gulp + 10, -0.02), (down, 0), (burp - 3, 0.02), (burp + 4, -0.12), (burp + 16, -0.03), (caught - 2, 0.10), (caught + 10, 0.05), (170, 0), (END, 0))
    turn = keyed((0, 0), (8, 0), (20, 13), (raised - 2, -44), (raised + 5, -51), (gulp - 4, -50), (gulp + 5, -36), (down - 10, -14), (down + 2, 3), (burp - 4, 9), (burp + 3, -22, "out"), (burp + 13, 2), (caught - 6, -14), (caught + 3, 9), (caught + 12, -4), (170, 0), (END, 0))
    head_x = keyed((0, 0), (8, 0), (20, -6), (raised, -10), (gulp, -12), (gulp + 14, 0), (burp - 4, -14), (burp + 3, -12), (caught - 10, -4), (caught, 8), (caught + 12, 3), (170, 0), (END, 0))
    head_y = keyed((0, 0), (8, 0), (20, 26), (raised, 42), (gulp - 3, 44), (gulp + 8, 14), (down - 10, 2), (down + 3, 14), (down + 12, 6), (burp - 4, 26), (burp + 3, 38, "out"), (burp + 14, 28), (caught - 8, 12), (caught + 3, 26), (caught + 13, -2), (170, 0), (END, 0))
    open_ = keyed((0, 0), (12, 2), (raised - 6, 12), (raised + 2, 5), (gulp - 8, 9), (gulp, 0), (burp - 2, 0, "out"), (burp + 2, 17), (burp + 8, 12), (caught - 14, 12), (caught - 4, 30), (caught, 26, "in"), (caught + 3, 0), (END, 0))
    load = keyed((0, 90), (10, 90), (20, 104), (raised, 112), (gulp - 18, 134), (gulp - 6, 142), (gulp + 6, 40), (gulp + 11, 9), (burp - 1, 8, "out"), (burp + 5, 122), (burp + 11, 78), (burp + 18, 100), (burp + 26, 88), (caught, 90, "out"), (caught + 4, 118), (caught + 10, 80), (caught + 17, 95), (172, 90), (END, 90))
    fuss = (lambda f: during(f, raised - 6, gulp + 4, 8) + 0.6 * during(f, burp, burp + 22, 5) + 0.18)
    # Where the lump is on its way down the neck (1: the throat, 0: the belly), and back up.
    lump = keyed((0, 1.4), (gulp - 1, 1.4, "out"), (gulp + 9, 0.86, "lin"), (gulp + 19, 0.52, "in"), (down, -0.3, "lin"), (burp - 9, -0.3, "in"), (burp + 1, 1.4), (END, 1.4))
    fed = (lambda f: smooth((f - down + 8) / 9) * (1 - smooth((f - burp + 9) / 7)))

    root = pose(t, "bird", None, (212, 420), lean=lean, squash=squash, step=2)
    lg = t.layer("legs", root)
    for x in (172, 246):
        leg = Morph(lambda f, x=x: spline(*[(x - 2, 366 + squat(f)), bend_leg((x - 2, 366 + squat(f)), (x + 2, 414), 27, 27, -1), (x + 2, 414)], closed=False, k=0.2), 3)
        lg.stroke(leg, beak.dark, 25)
        lg.stroke(leg, beak.fill[1], 11)
        part(lg, spline((x - 26, 419, 0), (x + 2, 403), (x + 34, 413), (x + 40, 421, 0)), beak, w=5, edge=3)
    H0 = (258, 122)

    @once
    def head_at(f):
        return H0[0] + head_x(f), H0[1] + head_y(f) + 0.4 * squat(f) + 1.5 * rumble(f)

    def on_head(f, x, y):
        a = math.radians(turn(f))
        h = head_at(f)
        return h[0] + x * math.cos(a) - y * math.sin(a), h[1] + x * math.sin(a) + y * math.cos(a)

    # ---- body, neck
    b = t.layer("body", root, d=B(lambda f: (1.5 * rumble(f), squat(f)), 2))
    wag = b.group(pivot=(112, 326), r=B(lambda f: 5 * math.sin(TAU * 3 * f / END) * calm(f) - 22 * during(f, burp, burp + 14, 5), 3))
    part(wag, spline((112, 300), (50, 290, 0), (66, 319), (44, 336, 0), (74, 350), (118, 354)), white, w=6, edge=5)

    def trunk(f):
        m = fed(f) + 0.12 * rumble(f) * fed(f)
        return whole(spline((92, 292), (150, 242), (214, 230), (268 + 6 * m, 242), (298 + 26 * m, 294), (278 + 46 * m, 352 + 8 * m), (208 + 16 * m, 384 + 12 * m), (130 - 4 * m, 371 + 7 * m), (86 - 4 * m, 334)))
    slow = Pace((0, 30), (down - 10, 2), (burp + 2, 30))
    bd = Morph(once(trunk), slow)
    b.stroke(bd, white.dark, 15)
    b.fill(bd, lin((130, 240), (260, 390), *white.fill))
    b.stroke(bd.inset(8), lin((130, 240), (260, 390), (0, "#ffffff", 0.95), (0.6, "#ffffff", 0)), 6)
    b.stroke(bd, white.line[1], 6)

    def spine(f):
        h, q = on_head(f, -12, 14), squat(f)
        low, mid = (240, 312 + q), (292 - 0.2 * head_x(f), 254 + 0.8 * q)
        return low, mid, (lerp(mid[0], h[0], 0.55) - 14, lerp(mid[1], h[1], 0.55)), h

    def neck(f):
        at, big = lump(f), 36 + 4 * math.sin(f * 0.9)
        return whole(tube(spine(f), lambda u: lerp(31, 22, u) + big * math.exp(-((u - at) / 0.19) ** 2), 6, ends=(0.4, 0.4)))
    n = t.layer("neck", root)
    nk = Morph(once(neck), Pace((0, 9), (8, 4), (gulp - 4, 2), (down + 4, 4), (burp - 10, 2), (burp + 14, 4), (168, 6)))
    n.stroke(nk, white.dark, 15)
    n.fill(nk, lin((130, 240), (260, 390), *white.fill))
    n.stroke(nk, white.line[1], 6)

    def seam(f):
        """The neck runs into the breast without a line."""
        q, m = squat(f), fed(f)
        return whole(ell(247 + 6 * m, 316 + q, 41 + 5 * m, 46))
    n.fill(Morph(seam, 4), lin((130, 240), (260, 390), *white.fill))

    # ---- the pouch hangs from the jaw as its weight wants, whichever way the beak points
    us = (0.07, 0.24, 0.42, 0.60, 0.78, 0.92)
    hang = (0.42, 0.86, 1.0, 0.92, 0.62, 0.26)

    @once
    def sack(f):
        """(J, T, dir): the two ends of the jaw and the way the pouch hangs."""
        a = math.radians(turn(f))
        j, e = on_head(f, 14, 22), on_head(f, 184, 24)
        dx, dy = -math.sin(a) * 0.70, math.cos(a) * 0.70 + 0.30
        l = math.hypot(dx, dy)
        return j, e, (dx / l, dy / l), -math.sin(a)

    def under(f, u, v):
        j, e, d, up = sack(f)
        i = next((i for i in range(1, len(us)) if us[i] >= u), len(us) - 1)
        p = lerp(hang[i - 1], hang[i], clamp((u - us[i - 1]) / (us[i] - us[i - 1])))
        far = load(f) * p * (1 + 0.8 * up * (0.45 - u)) * v
        return lerp(j[0], e[0], u) + d[0] * far, lerp(j[1], e[1], u) + d[1] * far

    def pouch(f):
        j, e, d, _ = sack(f)
        out = [(*j, 0)]
        for i, u in enumerate(us):
            p = under(f, u, 1)
            kick = 14 * fuss(f) * max(0.0, math.sin(TAU * (12 + i % 3) * f / END + i * 2.3)) * clamp(load(f) / 70)
            out.append((p[0] + d[0] * kick, p[1] + d[1] * kick))
        return whole(spline(*out, (*e, 0)))
    m = Morph(once(pouch), Pace((0, 4), (raised - 8, 2), (gulp + 12, 6), (burp - 2, 2), (burp + 20, 4), (caught - 1, 2), (caught + 16, 4)))
    sk = t.layer("pouch", root)
    sk.stroke(m, beak.dark, 16)
    sk.fill(m, lin((290, 140), (360, 270), "#ffd98a", "#ffb347", "#e8741f"))
    inside = t.layer("catch", root).clip(m)
    for i, (u, v, r, c) in enumerate(((0.20, 0.38, 24, "#9a6bff"), (0.62, 0.30, -10, "#34c77b"), (0.80, 0.62, -30, "#ffd23f"), (0.27, 0.76, -16, "#ff4d63"), (0.55, 0.72, 14, "#2f8cff"))):
        g = inside.group(d=B(lambda f, u=u, v=v: under(f, u, v), 2),
                         r=B(lambda f, r=r, i=i: 0.8 * turn(f) + r + 24 * fuss(f) * math.sin(TAU * (9 + i % 4) * f / END + i * 1.9), 3))
        fishy(g, c, 1.12)
    over = t.layer("pouch skin", root)
    over.fill(m, lin((290, 140), (360, 270), "#ffd27a", "#ff9d2e", "#e2671c"), o=22)
    over.stroke(m, beak.dark, 7)
    over.stroke(Morph(lambda f: spline(under(f, 0.13, 0.62), under(f, 0.26, 0.84), under(f, 0.42, 0.88), closed=False), 3), "#fff6d8", 7, o=80)

    route = ((336, 108), (372, 40), (404, 134))

    def flying(f):
        q = clamp((f - burp - 2) / (caught - burp - 2))
        a, b, c = route
        k = 2 * q - 1
        return lerp(a[0], c[0], q) + 14 * math.sin(math.pi * q), b[1] + (a[1] - b[1]) * k * k if k < 0 else b[1] + (c[1] - b[1]) * k * k

    # ---- the one that got out
    pop = t.layer("fish", pivot=(0, 0), ip=burp + 2, op=caught + 1, d=B(flying, 2, burp + 2, caught + 1),
                  r=B(lambda f: -70 + 430 * smooth((f - burp - 2) / (caught - burp)), 2, burp + 2, caught + 1),
                  s=B(lambda f: (100 * min(1, 0.4 + (f - burp - 2) / 7),) * 2, 2, burp + 2, burp + 12))
    fishy(pop, "#35c9e0", 1.05)

    # ---- the head
    hd = t.null("head", root, pivot=(0, 0), d=B(head_at, 2), r=B(turn, 2))
    crest = t.layer("crest", hd, pivot=(-26, -24), r=B(lambda f: 1.1 * (turn(max(0, f - 4)) - turn(f)) + 6 * math.sin(TAU * 2 * f / END) * calm(f), 2))
    for a, l_ in ((-96, 40), (-122, 58), (-150, 52)):
        part(crest, leaf(-22, -24, a, l_, 15), white, w=4, edge=3, skirt=12)
    over2 = t.layer("jaw", hd)
    over2.stroke(spline((12, 24), (100, 27), (184, 26), closed=False), beak.dark, 17)
    over2.stroke(spline((12, 24), (100, 27), (184, 26), closed=False), beak.fill[1], 7)
    h = t.layer("face", hd)
    part(h, spline((-42, -4), (-24, -38), (14, -42), (42, -20), (40, 16), (6, 34), (-30, 26)), white, w=6, edge=6)
    up = h.group(pivot=(26, 14), r=B(lambda f: -open_(f), 2))
    bk = spline((22, -16, 0), (84, -9), (168, 3), (206, 9), (215, 22), (202, 42), (190, 25), (110, 21), (20, 22, 0))
    part(up, bk, beak, w=6, edge=5, ang=80)
    up.stroke(spline((44, -4), (104, 2), (174, 13), closed=False), "#fff0b8", 5, o=75)
    up.fill(ell(62, 4, 7, 3), beak.dark)
    h.fill(ell(10, -6, 27, 25), lin((-8, -28), (28, 18), "#ffe6a8", "#ffc24a"))
    h.fill(ell(-14, 18, 13, 8), "#ff9d9d", o=75)

    def look(f):
        x, y = 5 * during(f, 10, raised, 6), 4 * during(f, 10, raised, 6)
        y += 6 * during(f, gulp + 10, down + 2, 6) + 5 * during(f, down + 9, burp, 6)
        w = during(f, burp + 4, caught + 4, 4)
        p, e = flying(f), on_head(f, 10, -8)
        a = math.radians(-turn(f))
        dx, dy = p[0] - e[0], p[1] - e[1]
        l = math.hypot(dx, dy) or 1
        dx, dy = (dx * math.cos(a) - dy * math.sin(a)) / l * 6, (dx * math.sin(a) + dy * math.cos(a)) / l * 6
        return lerp(x, dx, w), lerp(y, dy, w)
    wide = (lambda f: 1 + 0.18 * during(f, raised - 6, gulp, 8) + 0.30 * during(f, gulp + 9, down + 2, 6) + 0.34 * during(f, down + 10, burp, 5) + 0.24 * during(f, burp + 5, caught + 3, 5)
            - 0.96 * during(f, 3, 11, 4))
    gaze(h, 10, -7, 17, "#4a2a10", wide, B(look, 2), glad=lambda f: down + 1 <= f < down + 10 or caught + 4 <= f < 170, squeeze=lambda f: gulp - 5 <= f < gulp + 9 or burp - 3 <= f < burp + 5, side=-1)

    # ---- the scarf, the wing
    tie = t.null("tie", root, pivot=(0, 0), d=B(lambda f: tuple(lerp(spine(f)[2][i], spine(f)[1][i], 0.62) for i in (0, 1)), 2))
    silk = enamel("#f33250")
    tails = t.layer("scarf", tie, pivot=(-22, 4), r=B(lambda f: 7 * math.sin(TAU * 3 * f / END) * calm(f) - 70 * (head_y(f) - head_y(max(0, f - 6))) / 40 - 90 * (squash(f) - squash(max(0, f - 5))), 2))
    part(tails, spline((-14, -6), (-66, -14), (-116, -26, 0), (-94, 2), (-122, 20, 0), (-68, 18), (-20, 10)), silk, w=5)
    knot = t.layer("knot", tie, s=B(lambda f: (100 + 62 * math.exp(-((0.42 - lump(f)) / 0.15) ** 2), 100), 2), pivot=(0, 0))
    part(knot, spline((-30, -8), (4, 2), (36, -8), (38, 12), (4, 22), (-30, 12)), silk, w=5)
    part(t.layer("bow", tie), ell(-27, 4, 16), silk, w=4, edge=3)
    beat = (lambda f: 64 * abs(math.sin((f - burp) * 0.21)) * during(f, burp, burp + 30, 6))
    wg = t.layer("wing", root, pivot=(222, 278), d=B(lambda f: (1.5 * rumble(f), squat(f)), 2),
                 r=B(lambda f: 2 * math.sin(TAU * 2 * f / END) * calm(f) + 16 * during(f, raised - 6, gulp + 8, 10) + 7 * math.sin(f * 0.5) * during(f, down, down + 12, 4) + beat(f) + 14 * settle(f, caught + 2, 1, 18, 0.1) * calm(f), 2))
    wing = spline((234, 262), (240, 302), (206, 342), (142, 354), (66, 334, 0), (102, 321), (60, 303, 0), (106, 293), (72, 271, 0), (142, 264))
    part(wg, wing, white, w=6, edge=6)
    for y in (288, 312):
        wg.stroke(spline((130, y + 4), (168, y + 10), (202, y - 2), closed=False), "#7486b0", 5, o=70)

    burst(t, None, (344, 96), 9, burp + 1, drops(10), power=112, up=0.6, spread_=120, dur=26, fall=1.5, seed=4, stagger=0.3, turn=0, lead=-50)
    burst(t, None, (404, 128), 8, caught + 1, drops(9), power=84, up=0.6, spread_=170, dur=20, fall=1.7, seed=8, stagger=0.3, turn=0)
    spark(t, 150, 262, 2, 38, parent=root, dur=30)
    spark(t, 420, 150, 158, 0.1 + 34, dur=22)


@trophy("patience", fit=(1.0, (256, 478)))
def snail(t):
    """A nose from the finish at last, the pole knocks it back: into the shell, round like a top, and out again, slowly."""
    ground(t, y=476, r=200, o=40)
    skin, shell = enamel("#f2b25e"), enamel("#9a5bd8")
    touch, knock, land, still = 34, 40, 62, 108
    gone = (lambda f: knock + 8 <= f < still + 2)           # all of it is in the shell
    trail = t.layer("trail")
    trail.stroke(spline((34, 468), (130, 472), (240, 469), closed=False), lin((34, 0), (240, 0), (0, "#bfe9ff", 0), (0.5, "#bfe9ff", 0.7), (1, "#ffffff", 0.9)), 9)

    # ---- the flag it has been going to for a month; the pole gives, and flips back
    twang = keyed((0, 0), (touch, 0, "out"), (knock - 1, 3.4, "in"), (knock + 2, -5), (knock + 7, 3), (knock + 12, -3), (knock + 18, 2), (knock + 25, -1), (knock + 34, 0), (END, 0))
    flap = (lambda f: 1 + 1.3 * during(f, touch, knock + 40, 12))
    fl = t.layer("flag", pivot=(456, 474), r=B(twang, 2))
    fl.stroke(poly((456, 74), (456, 472), closed=False), SILVER.dark, 21)
    fl.stroke(poly((456, 74), (456, 472), closed=False), lin((449, 0), (463, 0), *SILVER.fill[:6]), 9)
    part(fl, ell(456, 66, 12), GOLD, w=4, edge=0.1, hi=0, lo=0)

    def cell(u0, u1, v0, v1):
        def at(f):
            def q(u, v):
                k = flap(f) * u
                return (449 - 122 * u + 5 * k * v * math.sin(TAU * 3 * f / END + 1), 88 + 98 * v + 8 * k * math.sin(TAU * (3 * f / END + u * 0.9)))
            us = [lerp(u0, u1, i / 2) for i in range(3)]
            return whole(join(spline(*[q(u, v0) for u in us], closed=False), spline(*[q(u, v1) for u in reversed(us)], closed=False)))
        return Morph(at, 5)
    cloth = cell(0, 1, 0, 1)
    fl.stroke(cloth, "#1d2236", 15)
    fl.fill(cloth, "#ffffff")
    for i in range(4):
        for j in range(3):
            if (i + j) % 2 == 0:
                fl.fill(cell(i / 4, (i + 1) / 4, j / 3, (j + 1) / 3), "#262c45")
    fl.fill(cloth, lin((449, 90), (330, 190), (0, "#ffffff", 0.3), (0.5, "#1d2236", 0), (1, "#1d2236", 0.35)))

    # ---- the body: 0 all in the shell, 1 at rest, 2 stretched to the pole
    far = keyed((0, 1), (8, 1), (17, 0.86), (touch, 1.94), (knock - 1, 2.04), (knock + 1, 1.75, "in"), (knock + 8, 0), (132, 0), (144, 0.62), (155, 1.13), (166, 0.97), (174, 1), (END, 1))
    ripple = (lambda f: math.sin(TAU * 2 * f / END))

    def between(f, hid, rest, out):
        e = far(f)
        a, b, k = (hid, rest, e) if e < 1 else (rest, out, e - 1)
        return tuple(lerp(u, v, k) for u, v in zip(a, b))

    @once
    def head_at(f):
        x, y = between(f, (212, 392), (358, 340), (402, 330))
        return x + 3 * ripple(f) * min(1, far(f)), y + 26 * math.sin(math.pi * clamp(far(f))) * (1 if f > still else 0)

    def foot(f):
        tail, front, low, high = between(f, (150, 212, 428, 14), (50, 338, 467, 40), (74, 356, 467, 34))
        l, low = front - tail, lerp(428, 467, clamp(far(f) * 2.4))
        return whole(spline((tail, low, 0), (tail + 0.2 * l, low - 0.55 * high), (tail + 0.45 * l, low - high), (tail + 0.7 * l, low - high), (tail + 0.93 * l, low - 0.72 * high),
                            (front, low - 0.25 * high), (front - 10, low, 0), (tail + 0.5 * l, low)))

    def neck(f):
        h, e = head_at(f), clamp(far(f))
        a, b = between(f, (190, 420), (232, 440), (238, 444)), between(f, (200, 414), (306, 428), (322, 420))
        return whole(tube((a, b, (lerp(b[0], h[0], 0.62) + 4 * e, lerp(b[1], h[1], 0.5)), h), lambda u: lerp(20, 34, min(1, u * 2.2)) * lerp(0.5, 1, e), 5, ends=(0.3, 0.6)))
    pace = Pace((0, 6), (8, 3), (knock - 1, 1), (knock + 9, 40), (131, 2), (160, 4))
    b = t.layer("body", o=B(lambda f: 0 if gone(f) else 100, 1))
    head = Morph(lambda f: whole(ell(*head_at(f), 47, 43)), pace)
    shapes = [Morph(once(foot), pace), Morph(once(neck), pace), head]
    slot = t.layer("stalks", o=B(lambda f: 0 if gone(f) else 100, 1))

    # ---- the eyes on their stalks, each with a will of its own
    peep = (keyed((0, 0), (still + 3, 0), (still + 11, 1), (END, 1)), keyed((0, 0), (still + 14, 0), (still + 21, 1), (END, 1)))
    stare = (lambda f: 0.32 * during(f, knock - 1, knock + 12, 3) + 0.12 * during(f, touch - 12, knock, 8))
    rest = ((-22, -112), (38, -116))
    ahead = ((-4, -100), (30, -112))

    def eye_at(i):
        def at(f):
            e, h = far(f), head_at(max(0.0, f - 2) if 3 < f < still else f)
            if f > still and e < 1:
                h = (358, 340)                             # the eyes go first, the head comes after them
            k = clamp(e - 1)
            on = tuple(h[j] + lerp(rest[i][j], ahead[i][j], k) for j in (0, 1))
            on = (on[0] + 5 * math.sin(TAU * (2 * f / END + i * 0.35)) - (5 * math.sin(TAU * i * 0.35)), on[1])
            if f <= knock + 1:
                return on
            hid = (226, 372)
            if f < still:
                return tuple(lerp(hid[j], on[j], clamp(e / 1.7) ** 1.4) for j in (0, 1))
            out = ((338, 318), (346, 398))[i]
            p, s = peep[i](f), smooth(e / 0.95)
            return tuple(lerp(lerp(hid[j], out[j], p), on[j], s) for j in (0, 1))
        return once(at)
    quick = Pace((0, 6), (8, 3), (knock - 1, 1), (knock + 10, 40), (still + 2, 2), (160, 4))
    for i in (0, 1):
        spot = eye_at(i)

        def stalk(f, i=i, spot=spot):
            h, e, s = head_at(f), spot(f), clamp(far(f))
            foot_ = (h[0] + (-20, 18)[i] * s, h[1] - 24 * s)
            bend = (-12, 9)[i] * s
            return whole(spline(foot_, (lerp(foot_[0], e[0], 0.5) + bend, lerp(foot_[1], e[1], 0.55)), e, closed=False))
        q = Morph(once(stalk), quick)
        slot.stroke(q, skin.dark, 29)
        slot.stroke(q, lin((310, 320), (380, 210), *skin.fill), 14)
        g = slot.group(d=B(spot, quick))
        ball = g.group(s=B(lambda f: (100 * (1 + stare(f)),) * 2, 2))
        ball.stroke(ell(0, 0, 25), "#8a4f1a", 12)
        ball.fill(ell(0, 0, 25), rad((-7, -9), 38, "#ffffff", "#ffffff", "#ccd6ea"))

        def look(f, i=i):
            x, y = 6, 2
            w = during(f, still + 8, 132, 5)
            x, y = lerp(x, 9 * math.sin((f - still - 8) * 0.30), w), lerp(y, 1, w)
            k = during(f, 12, knock, 8)
            return lerp(x, 10, k), lerp(y, 3, k)
        pup = ball.group(d=B(look, 3), s=B(lambda f: (100 * (1 - 0.45 * during(f, knock - 1, knock + 14, 3) + 0.10 * during(f, 14, knock - 1, 6)),) * 2, 2))
        pup.fill(ell(0, 0, 13, 14.5), "#1d1426")
        pup.fill(ell(-4, -6, 5), "#ffffff")
        pup.fill(ell(4, 6, 2.2), "#ffffff", o=80)
        # Sleepy and patient, one lid after the other.
        lid(ball, 0, 0, 26, lambda f, i=i: 0.24 * (1 - during(f, 6, 156, 12)) + 0.70 * max(during(f, 2 + 3 * i, 11 + 3 * i, 4) if f < 20 else 0, during(f, 158 + 4 * i, 170 + 4 * i, 5), during(f, still + 25, still + 32, 3)),
            skin.fill[1], "#8a4f1a", tilt=(-9, 9)[i])
    for p in shapes:
        b.stroke(p, skin.dark, 17)
    for p in shapes:
        b.fill(p, lin((120, 290), (340, 470), *skin.fill))
    b.stroke(Morph(lambda f: whole(arc(*head_at(f), 37, 33, 190, 280, 3)), pace), skin.hi, 6, o=80)
    face = t.layer("face", pivot=(0, 0), d=B(head_at, pace), s=B(lambda f: (100 * clamp(far(f), 0.3, 1),) * 2, pace))
    face.stroke(spline((2, 12), (17, 23), (33, 10), closed=False), skin.dark, 7, o=B(lambda f: 0 if touch + 2 <= f < still + 2 else 100, 1))
    oh = face.group(o=B(lambda f: 100 if touch + 2 <= f < knock + 8 else 0, 1))
    oh.stroke(ell(20, 16, 7, 9), skin.dark, 6)
    oh.fill(ell(20, 16, 7, 9), "#6a2a1a")
    face.fill(ell(-14, 10, 13, 8), "#ff8f6a", o=B(lambda f: 0 if gone(f) else 75, 1))

    # ---- the shell
    c = (178, 300)
    way = keyed((0, 0), (knock + 4, 0, "out"), (land, -8), (84, 6), (99, -3), (still, 0), (END, 0))
    sink = (lambda f: 30 * (1 - smooth(far(f) * 1.5)))
    hop_ = keyed((0, 0), (knock + 7, 0, "out"), (knock + 14, -78, "in"), (land, 0, "out"), (land + 5, -14, "in"), (land + 9, 0), (END, 0))
    spun = keyed((0, 0), (knock + 8, 0, "lin"), (land + 14, 560, "out"), (still, 1080), (END, 1080))
    amp = keyed((0, 0), (land, 0), (land + 10, 3), (86, 5), (99, 10), (still, 5), (still + 9, 0), (END, 0))
    tilt = (lambda f: 2.2 * math.sin(TAU * 2 * f / END) * calm(f) * (1 - during(f, knock, 160, 10)) + amp(f) * math.sin((f - land) * 0.46) - 6 * during(f, knock + 2, land, 6)
            - 7 * during(f, 20, knock + 2, 10) + 3.4 * math.sin((f - 132) * 0.5) * during(f, 132, 158, 6) + 2.5 * settle(f, still + 11, 1, 9, 0.2) * (1 if f < 132 else 0))
    sh = pose(t, "shell", None, (178, 432), d=lambda f: (way(f) + 5 * during(f, 20, knock + 2, 10), sink(f) + hop_(f)), r=tilt,
              squash=lambda f: 0.13 * settle(f, land, 1, 15, 0.13) * (1 if f < 100 else 0) + 0.04 * settle(f, 157, 1, 12, 0.16) * calm(f) - 0.05 * during(f, knock + 4, land, 5), step=2)
    sl = t.layer("shell", sh)
    disc = spline((178, 168), (268, 194), (310, 286), (286, 384), (204, 430), (110, 412), (54, 334), (62, 238), (112, 184))
    turning = Pace((0, 40), (knock + 7, 1), (land + 24, 2), (still + 1, 40))
    cos, sin = (lambda f: math.cos(math.radians(spun(f)))), (lambda f: math.sin(math.radians(spun(f))))
    rim = Morph(once(lambda f: whole(disc.scale(math.hypot(cos(f), 0.70 * sin(f)), 1, c))), turning)
    sl.stroke(rim, shell.dark, 17)
    sl.fill(rim, lin((80, 180), (270, 420), *shell.fill))
    # The keel of the shell, seen when it stands edge on.
    keel = sl.group(o=B(lambda f: 100 * smooth((abs(sin(f)) - 0.2) / 0.3), turning))
    for r_, o_, w_ in ((122, 0, 15), (112, 34, 7), (112, -34, 7)):
        line = Morph(lambda f, r_=r_, o_=o_: whole(ell(c[0] + o_ * sin(f), c[1], max(4, r_ * abs(cos(f))), r_)), turning)
        keel.stroke(line, "#ffb52e" if o_ == 0 else shell.dark, w_, o=100 if o_ == 0 else 55)
    side = sl.group(pivot=c, d=B(lambda f: (62 * sin(f) * (1 if cos(f) >= 0 else -1), 0), turning), s=B(lambda f: (100 * (max(0.05, abs(cos(f))) * (1 if cos(f) >= 0 else -1)), 100), turning),
                    o=B(lambda f: 100 if abs(cos(f)) > 0.12 else 0, 1))

    def coil(r0, r1, turns, a0):
        n = 26
        return spline(*[(c[0] + lerp(r0, r1, i / n) * math.cos(a0 + TAU * turns * i / n) * 1.02, c[1] + lerp(r0, r1, i / n) * math.sin(a0 + TAU * turns * i / n)) for i in range(n + 1)], closed=False)
    track = coil(104, 14, 2.1, 0.75)
    side.stroke(track, lin((68, 214), (226, 383), "#95ebff", "#ca77ff", "#5729bf"), 39)
    side.stroke(track, shell.dark, 17)
    side.stroke(track, lin((70, 190), (290, 410), "#ffd66b", "#ffb52e", "#e07a1c"), 8)
    side.stroke(track, "#fffbd9", 7, trim=(K((118, 0), (172, 100)), K((110, 0), (162, 100))))
    jewel(side, *c, 16, "#6bddfa")
    for i in range(9):
        a, r = 0.2 + i * 0.72, 112 - i * 1.5
        side.fill(ell(c[0] + r * math.cos(a), c[1] + r * math.sin(a) * 0.98, 7), "#e6c9ff", o=75)
    sl.fill(ell(130, 222, 46, 24, -34), rad((130, 222), 46, (0, "#ffffff", 0.75), (1, "#ffffff", 0)))
    sl.stroke(rim, shell.dark, 7)

    dust(t, None, 178, 470, land, 1.1)
    for x0, t0, s in ((150, 76, -1), (206, 90, 1)):
        dust(t, None, x0, 472, t0, 0.62, s, dur=22)
    burst(t, None, (420, 306), 6, knock, stars(15), power=130, up=0.35, spread_=230, dur=24, fall=0.9, seed=11, stagger=0.5, lead=-120)
    spark(t, 110, 226, 6, 40, dur=30)
    spark(t, 456, 66, 146, 40, dur=32)


@trophy("faithful", fit=(0.97, (256, 490)))
def dog(t):
    """So glad that all of it wags: it leaps for the heart that comes down, snaps it, and sits down with a bump."""
    fur = enamel("#e58a35")
    cream = Mat(["#8a4a1c", "#b3702f", "#8a4a1c"], ["#fffaf0", "#ffeccd", "#eec795"], "#ffffff", "#c98f52")
    crouch, up, snap, land, gulp = 36, 46, 58, 72, 96
    squash = keyed((0, 0), (crouch - 4, 0), (up - 3, 0.20), (up, 0.16, "out"), (up + 4, -0.13), (snap, 0.0), (land - 4, -0.10), (land, 0.04, "out"), (land + 4, 0.30), (land + 11, -0.10), (land + 18, 0.06), (land + 25, -0.02), (gulp, 0), (END, 0))
    fly = (lambda f: clamp((f - up) / (land - up)))
    high = (lambda f: 4 * fly(f) * (1 - fly(f)))
    air = keyed((0, 0), (up - 1, 0, "out"), (up + 6, 1), (land - 5, 1, "in"), (land + 1, 0), (END, 0))
    plop = keyed((0, 0), (land - 1, 0, "out"), (land + 4, 1), (128, 1), (146, 0), (END, 0))

    # ---- the wag: the tail, then all that hangs on it
    glad = (lambda f: 0.32 + 0.68 * during(f, 8, crouch + 2, 14))
    mad = (lambda f: during(f, gulp - 2, 168, 14))
    beat = (lambda f, ph=0.0: math.sin(TAU * (12 * f / END + ph)) * glad(f) * (1 - mad(f)) * (1 - 0.7 * during(f, up, gulp, 5)) + 1.15 * math.sin(TAU * (18 * f / END + ph)) * mad(f))
    much = (lambda f: during(f, 10, crouch + 4, 14) + 0.95 * mad(f) + 0.10)
    lean = (lambda f: 0.085 * beat(f, -0.08) * much(f))
    pant = (lambda f: math.sin(TAU * 15 * f / END))

    rug = enamel("#3b6fd8")
    ground(t, y=488, r=170)
    r_ = t.layer("rug", pivot=(256, 470), s=B(lambda f: (100 + 4 * settle(f, land + 1, 1, 14, 0.13) * calm(f), 100 - 12 * settle(f, land + 1, 1, 14, 0.13) * calm(f)), 2))
    for s in (-1, 1):
        for j in range(5):
            y = 448 + j * 8
            x = 256 + s * (182 - 1.0 * abs(j - 2) ** 2 * 3)
            r_.stroke(poly((x - s * 10, y), (x + s * 9, y + 1), closed=False), "#bcd4ff", 6)
    part(r_, ell(256, 462, 180, 26), rug, w=6, edge=0.1, hi=0, lo=0)
    r_.stroke(ell(256, 460, 152, 18), "#bcd4ff", 5, o=80)

    burst(t, None, (256, 190), 10, snap, hearts(20), power=232, up=0.8, spread_=300, dur=46, fall=0.3, seed=12, stagger=0.3, turn=40)
    root = pose(t, "dog", None, (256, 462), d=lambda f: (5 * beat(f, 0.17) * much(f), -84 * high(f)), lean=lean, squash=squash, k=lambda f: 1 - 0.15 * smooth(high(f) * 1.3), step=2)
    tl = t.layer("tail", root, pivot=(338, 408), r=B(lambda f: 30 * beat(f) * (0.7 + 0.5 * much(f)) - 34 * air(f) + 6, 2))

    def tail_at(f):
        w = 26 * beat(f, -0.12) * (0.6 + 0.5 * much(f))
        return whole(spline((318, 414), (372, 396), (404 + 0.4 * w, 350), (396 + w, 296), (360 + w, 282), (342 + 0.8 * w, 312), (358 + 0.4 * w, 336), (350, 366), (318, 388)))
    part_tail = Morph(once(tail_at), 3)
    tl.stroke(part_tail, fur.dark, 15)
    tl.fill(part_tail, lin((350, 280), (390, 410), "#fff0d2", "#ffd9a0", fur.fill[1], fur.fill[2]))
    tl.stroke(part_tail, fur.dark, 6)

    b = t.layer("body", root)
    for s in (-1, 1):
        # The hind paws: under it at rest, hanging in the air, out to the sides when it plumps down.
        g = b.group(d=B(lambda f, s=s: (256 + s * (96 + 22 * plop(f) - 26 * air(f)), 450 + 34 * air(f) - 2 * plop(f)), 2), r=B(lambda f, s=s: s * (-16 * plop(f) + 24 * air(f)), 2))
        part(g, spline((-30, 8), (-24, -14), (0, -20), (24, -14), (30, 8), (0, 13)), cream, w=5, edge=4)
        for dx in (-9, 9):
            g.stroke(poly((dx, -4), (dx, 7), closed=False), cream.dark, 4.5)
    bd = spline((256, 226), (318, 254), (344, 330), (356, 410), (330, 452), (182, 452), (156, 410), (168, 330), (194, 254))
    part(b, bd, fur, w=7, edge=8)
    for s in (-1, 1):
        g = b.group(pivot=(256 + s * 70, 390), r=B(lambda f, s=s: s * (-13 * plop(f) + 14 * air(f)), 3))
        part(g, spline((256 + s * 62, 362), (256 + s * 104, 382), (256 + s * 108, 432), (256 + s * 84, 452), (256 + s * 44, 448), (256 + s * 44, 398)), fur, w=6, edge=6)
    chest = spline((256, 240), (304, 270), (306, 336), (284, 396), (256, 412), (228, 396), (206, 336), (208, 270))
    b.fill(chest, lin((256, 240), (256, 410), *cream.fill))
    for y in (326, 352):
        b.stroke(spline((234, y), (244, y + 14), (256, y + 4), (268, y + 14), (278, y), closed=False), "#d9a366", 5, o=70)
    for s in (-1, 1):
        # The front legs patter while it waits, fold up in the leap, and prop it when it sits down.
        def foot(f, s=s):
            tap = 13 * max(0.0, s * math.sin(TAU * 12 * f / END)) * during(f, 12, crouch, 8)
            rest, tuck = (256 + s * (35 + 26 * plop(f)), 442 - tap), (256 + s * 50, 376)
            return tuple(lerp(u, v, air(f)) for u, v in zip(rest, tuck))

        def limb(f, s=s, foot=foot):
            p = foot(f)
            return whole(spline((256 + s * 35, 344), (256 + s * (35 + 20 * air(f) + 12 * plop(f)), lerp(396, 392, air(f))), p, closed=False))
        m = Morph(once(limb), 2)
        b.stroke(m, fur.dark, 62)
        b.stroke(m, lin((220, 330), (300, 450), *fur.fill), 46)
        g = b.group(d=B(foot, 2), r=B(lambda f, s=s: s * (-18 * plop(f) + 30 * air(f)), 2))
        part(g, spline((-31, 10), (-28, -12), (0, -22), (28, -12), (31, 10), (0, 17)), cream, w=6, edge=4)
        for dx in (-9, 9):
            g.stroke(poly((dx, -2), (dx, 11), closed=False), cream.dark, 5)
    col = t.layer("collar", root)
    band = join(arc(256, 250, 84, 24, 162, 18, 6), arc(256, 270, 84, 24, 18, 162, 6))
    part(col, band, enamel("#e0222f"), w=5, edge=3, ang=20)
    tag = t.layer("tag", root, pivot=(256, 288), r=B(lambda f: 20 * beat(max(0, f - 3) if f > 3 else f, -0.2) * (0.5 + much(f)) + 40 * settle(f, land + 2, 1, 13, 0.1) * calm(f), 2),
                  d=B(lambda f: (0, -16 * during(f, land - 12, land + 3, 5)), 2))
    heart = Path([(256, 350, 240, 336, 272, 336), (290, 306, 290, 322, 290, 290), (256, 304, 262, 288, 250, 288), (222, 306, 222, 290, 222, 322)])
    part(tag, heart, GOLD, w=5, edge=4)
    tag.fill(heart.scale(0.65, c=(256, 319)), lin((242, 306), (254, 332), "#ff799a", "#e41636"))
    tag.fill(ell(245, 308, 6, 4, -26), "#ffffff", o=82)
    tag.stroke(ell(256, 290, 7), GOLD.dark, 8)
    tag.stroke(ell(256, 290, 7), GOLD.fill[1], 3)

    # ---- the heart it wants: it swings down like a leaf, then over its head
    drift_x = keyed((0, 444), (4, 444), (14, 412), (24, 438), (33, 396), (42, 284), (47, 266), (END, 266))
    drift_y = keyed((0, 76), (4, 76), (14, 118), (24, 140), (33, 92), (42, 58), (47, 62), (END, 62))

    def gift(f):
        k = clamp((f - up) / (snap - up)) ** 1.6
        return lerp(drift_x(f), 256, k), lerp(drift_y(f), 196, k)

    # ---- the head, against the sway of the body
    turn = keyed((0, 0), (8, 0), (16, 9), (26, -6), (crouch, 2), (up, 0), (land, 0), (118, 0), (132, 9), (150, 9), (164, 0), (END, 0))
    chew = (lambda f: during(f, land + 5, gulp, 4) * math.sin((f - land) * 0.62))
    hd = t.null("head", root, pivot=(256, 250), r=B(lambda f: turn(f) - 9 * beat(f, -0.16) * much(f), 2),
                d=B(lambda f: (0, -1.8 * pant(f) * (1 - during(f, 8, gulp, 5)) - 9 * during(f, 12, crouch, 10) + 10 * during(f, crouch + 2, up + 2, 5) - 12 * during(f, up + 2, snap + 3, 4)
                              + 16 * settle(f, land + 3, 1, 15, 0.12) * calm(f) + 4 * chew(f) + 9 * during(f, gulp - 5, gulp + 5, 4)), 2))
    ears = t.layer("ears", hd)
    fold = keyed((0, 0), (8, 0), (15, -10), (crouch - 2, -8), (up - 2, 46), (up + 5, 74), (snap, 24), (land - 6, -16), (land + 2, -20, "in"), (land + 8, 104), (land + 16, 62), (land + 24, 84), (land + 34, 40), (gulp + 22, 12), (150, 0), (END, 0))
    for s in (-1, 1):
        def ear(f, s=s, k=1.0, grow=1.0):
            f = max(0.0, f - (1.5 if s < 0 else 0)) if f > 4 else f
            a = math.radians(-65 + fold(f) + 12 * s * beat(f, -0.2) * much(f))
            bx, by, l = 256 + s * 66, 112, 82 * grow
            tx, ty = bx + s * math.cos(a) * l, by + math.sin(a) * l
            px, py = -math.sin(a) * s * 15 * k, math.cos(a) * 15 * k
            mx, my = bx + s * math.cos(a) * l * 0.62, by + math.sin(a) * l * 0.62
            return whole(Path([(bx + s * 38 * k, by + 28 * k) * 3, (tx, ty, mx + px * 1.9, my + py * 1.9, tx - px * 0.5, ty - py * 0.5), (bx - s * 38 * k, by - 22 * k) * 3]))
        m = Morph(once(ear), 2)
        ears.stroke(m, fur.dark, 15)
        ears.fill(m, lin((256 + s * 40, 60), (256 + s * 110, 140), *fur.fill))
        ears.stroke(m, fur.dark, 6)
        ears.fill(Morph(lambda f, ear=ear: ear(f, k=0.52, grow=0.74), 2), "#ffd9c0")
    h = t.layer("head", hd)
    face = spline((256, 70), (324, 84), (366, 138), (364, 198), (320, 246), (256, 262), (192, 246), (148, 198), (146, 138), (188, 84))
    gape = keyed((0, 8), (7, 8), (12, 4), (crouch, 6), (up + 2, 12), (snap - 4, 50), (snap - 1, 46, "in"), (snap + 1, 0), (gulp + 1, 0), (gulp + 8, 34), (140, 30), (164, 8), (END, 8))

    def chin(f):
        g = gape(f)
        return whole(spline((222, 210, 0), (290, 210, 0), (298, 226 + 0.45 * g), (256, 236 + 1.05 * g), (214, 226 + 0.45 * g)))
    jaw = h.group(o=B(lambda f: 100 if gape(f) > 6 else 0, 1))
    m = Morph(once(chin), 2)
    jaw.stroke(m, cream.dark, 24)
    jaw.stroke(m, cream.fill[1], 10)
    part(h, face, fur, w=7, edge=8)
    mask = t.layer("mask", hd)
    mask.clip(face.inset(4))
    mask.fill(spline((256, 168), (296, 154), (340, 176), (376, 190), (360, 250), (256, 276), (152, 250), (136, 190), (172, 176), (216, 154)), lin((256, 150), (256, 260), *cream.fill))
    for s in (-1, 1):
        mask.fill(ell(256 + s * 44, 110, 17, 11, s * -14), cream.fill[0])
    f2 = t.layer("face", hd)

    def look(f, x):
        g = gift(f)
        px, py = 256, 462 - (462 - 152) * (1 - 0.15 * high(f)) / (1 + squash(f)) - 84 * high(f)
        dx, dy = g[0] - px, g[1] - py
        l = math.hypot(dx, dy) or 1
        w = during(f, 6, snap + 1, 4)
        return 7 * dx / l * w, (7.5 * dy / l - 1) * w
    wide = (lambda f: 1 + 0.20 * during(f, 7, snap, 5) + 0.14 * during(f, crouch, snap, 5) - 0.95 * during(f, 166, 174, 4))
    for s in (-1, 1):
        x = 256 + s * 48
        gaze(f2, x, 152, 21, "#4a2208", wide, B(lambda f, x=x: look(f, x), 2), glad=lambda f: land + 9 <= f < 156, squeeze=lambda f: snap <= f < snap + 5 or land <= f < land + 9, side=-s)
        f2.fill(ell(256 + s * 88, 200, 18, 11), "#ff9d78", o=70)
        # The brows lift while it hopes.
        f2.group(d=B(lambda f: (0, -9 * during(f, 8, up, 6) + 5 * during(f, crouch, snap, 5)), 3)).stroke(arc(256 + s * 46, 122, 16, 9, 205 + s * 12, 335 + s * 12, 3), fur.dark, 6)
    # The mouth under the nose, the tongue out of it.
    cheeks = f2.group(pivot=(256, 214), s=B(lambda f: (100 * (0.7 + 0.3 * during(f, snap, gulp, 4)) + 7 * chew(f), 100 * (0.7 + 0.3 * during(f, snap, gulp, 4)) - 7 * chew(f)), 2), o=B(lambda f: 100 if snap <= f < gulp else 0, 1))
    for s in (-1, 1):
        q = ell(256 + s * 44, 218, 38, 30)
        cheeks.stroke(q, cream.dark, 8)
        cheeks.fill(q, rad((256 + s * 38, 208), 44, *cream.fill))
    cheeks.fill(ell(256, 216, 44, 24), cream.fill[1])
    inside = f2.group(o=B(lambda f: 100 if gape(f) > 6 else 0, 1))
    mouth_ = Morph(once(lambda f: whole(spline((224, 211, 0), (256, 219), (288, 211, 0), (286, 222 + 0.5 * gape(f)), (256, 228 + 0.95 * gape(f)), (226, 222 + 0.5 * gape(f))))), 2)
    inside.fill(mouth_, lin((256, 210), (256, 270), "#5a1626", "#9c2f47"))
    lick = keyed((0, 1), (7, 1), (11, 0), (gulp + 3, 0, "out"), (gulp + 11, 1.32), (140, 1.2), (164, 1), (END, 1))
    tongue = f2.group(pivot=(256, 218), s=B(lambda f: (100 * min(1, 0.4 + lick(f)), 100 * lick(f) * (0.93 + 0.10 * pant(f))), 2), r=B(lambda f: -16 * beat(max(0, f - 3) if f > 3 else f, -0.25) * much(f), 2), o=B(lambda f: 100 if lick(f) > 0.08 else 0, 1))
    tg = spline((236, 216, 0), (276, 216, 0), (279, 248), (256, 268), (233, 248))
    part(tongue, tg, enamel("#ff6f8f"), w=5, edge=4, skirt=13)
    tongue.stroke(poly((256, 224), (256, 248), closed=False), "#b0345a", 4, o=75)
    lip = f2.group(d=B(lambda f: (2.5 * chew(f), 3 * chew(f)), 2))
    lip.stroke(Path([(212, 206, 212, 206, 216, 222), (256, 210, 244, 226, 268, 226), (300, 206, 296, 222, 300, 206)], False), cream.dark, 8)
    f2.fill(spline((256, 170), (286, 177), (280, 196), (256, 207), (232, 196), (226, 177)), "#2a1512")
    f2.fill(ell(246, 181, 10, 5), "#ffffff", o=75)

    treat = t.layer("gift", pivot=(0, 0), ip=4, op=snap + 1, d=B(gift, 2, 4, snap + 1), r=B(lambda f: 20 * math.sin((f - 4) * 0.21) * (1 - smooth((f - up) / 8)), 3, 4, snap + 1),
                    s=B(lambda f: (100 * smooth((f - 3) / 9) * (1 + 0.06 * math.sin(f * 0.5)) * (1 - 0.55 * smooth((f - snap + 4) / 5)),) * 2, 2, 4, snap + 1))
    glow(treat, (0, 0), 70, "#ff6f8f", 0.55)
    big = Path([(0, 32, -14, 18, 14, 18), (36, -10, 36, 8, 36, -30), (0, -14, 6, -34, -6, -34), (-36, -10, -36, -30, -36, 8)])
    part(treat, big, enamel("#ff3d63"), w=5, edge=5, skirt=14)
    treat.fill(ell(-16, -14, 9, 6, -34), "#ffffff", o=90)

    for s in (-1, 1):
        dust(t, None, 256 + s * 128, 478, land + 1, 1.15, s)
    for i, (x, t0) in enumerate(((396, 100), (112, 108), (414, 122), (92, 130))):
        mote(t, [(x, 214), (x + 12, 172), (x - 8, 130), (x + 6, 86)], t0, t0 + 46, shape=lambda g: hearts(19)(g, 1))
    spark(t, 290, 322, 2, 34, parent=root, dur=28)


@trophy("full_moon", fit=(0.96, (256, 490)))
def wolf(t):
    t.poster = 92                     # at the top of its howl
    c, R = (256, 220), 194
    halo = t.layer("halo", pivot=c, s=B(lambda f: (100 + sway(3, 2)(f),) * 2, 6))
    glow(halo, c, 254, "#ffe9a8", 0.6)
    mo = t.layer("moon")
    moon = ell(*c, R)
    stone = Mat(["#8a7430", "#b39a4c", "#8a7430"], ["#fffbe4", "#ffefb0", "#e8c76a"], "#ffffff", "#b08a34")
    mo.stroke(moon, stone.dark, 16)
    mo.fill(moon, rad((200, 160), 300, (0, "#fffef2"), (0.45, "#ffefb4"), (0.85, "#eccb72"), (1, "#d3a94a")))
    for x, y, r in ((150, 150, 30), (330, 120, 22), (120, 250, 18), (352, 210, 34), (220, 90, 15), (290, 300, 24), (180, 320, 20), (400, 284, 14)):
        mo.fill(ell(x, y, r, r * 0.94), "#d9b860", o=55)
        mo.stroke(arc(x, y, r, r * 0.94, 20, 170, 4), "#fffbe0", 4, o=80)
    mo.stroke(moon, lin((120, 80), (400, 380), *stone.line), 7)
    mo.stroke(arc(*c, R - 12, R - 12, 186, 268, 5), "#ffffff", 8, o=85)
    for i, (y, w, dx, ph) in enumerate(((152, 108, 16, 0.0), (300, 170, -30, 0.4))):
        g = t.layer("cloud", pivot=(256, y), d=B(lambda f, dx=dx, ph=ph: (dx * math.sin(TAU * (f / END + ph)) + (120 if dx > 0 else -130), 0), 5))
        p = spline((256-w*0.58, y+5, 0), (256-w*0.31, y-7), (250, y-26), (271, y-15),
                   (256+w*0.3, y-12), (256+w*0.57, y+5, 0), (266, y+13))
        g.fill(p, lin((246, y-28), (258, y+12), "#f1ecff", "#b0c1ec", "#758ac9"))
        g.stroke(poly((256 - w * 0.36, y - 3), (256 + w * 0.2, y - 3), closed=False), "#a9b9ee", 4, o=70)
    rock = Mat(["#141a30", "#2c365a", "#141a30"], ["#6a78a8", "#414d78", "#262f52"], "#b4c4f4", "#10152a")
    cl = t.layer("rock")
    crag = spline((64, 488, 0), (78, 440, 0), (124, 424, 0), (150, 396, 0), (214, 388), (308, 384), (366, 392, 0), (392, 424, 0), (440, 442, 0), (452, 488, 0), k=0.3)
    part(cl, crag, rock, w=7, edge=7, ang=70)
    for q in (poly((150, 398), (176, 430), (160, 466), closed=False), poly((300, 388), (286, 424), (312, 452), closed=False), poly((392, 426), (372, 448), closed=False)):
        cl.stroke(q, rock.dark, 6, o=80)
    # It sits, lifts its muzzle and howls; the chest fills first.
    howl = (lambda f: smooth((f - 22) / 22) * (1 - smooth((f - 122) / 26)))
    call = (lambda f: smooth((f - 44) / 8) * (1 - smooth((f - 116) / 8)))
    shiver = (lambda f: call(f) * math.sin(TAU * f / 6))
    fur = Mat(["#121728", "#2a3350", "#121728"], ["#8b9ac8", "#55628e", "#323c62"], "#dbe5ff", "#151b32")
    root = t.null("wolf", pivot=(250, 396), s=B(lambda f: (100 + 1.5 * howl(f), 100 + 1.5 * howl(f)), 4))
    tl = t.layer("tail", root, pivot=(180, 378), r=B(lambda f: 5 * math.sin(TAU * 2 * f / END), 4))
    part(tl, spline((208, 356), (160, 340), (112, 356), (84, 398, 0), (136, 404), (200, 396)), fur, w=6, edge=6)
    b = t.layer("body", root)
    bd = spline((246, 206), (296, 214), (318, 262), (310, 330), (316, 394, 0), (182, 396, 0), (164, 352), (180, 296), (214, 250))
    part(b, bd, fur, w=7, edge=8)
    haunch = spline((206, 310), (244, 326), (250, 370), (262, 396, 0), (178, 396, 0), (166, 350))
    part(b, haunch, fur, w=6, edge=6)
    b.fill(spline((251, 233), (277, 218), (294, 244), (288, 277), (278, 302, 0),
                  (265, 285), (263, 307, 0), (252, 283), (234, 291, 0)),
           lin((253, 232), (271, 290), "#c3d6fd", "#788dc9"))
    leg = spline((276, 296), (312, 290), (314, 350), (330, 396, 0), (272, 396, 0), (278, 350))
    part(b, leg, fur, w=6, edge=5)
    b.fill(spline((300, 222), (322, 262), (314, 316, 0), (300, 296), (290, 306, 0), (282, 262), (276, 230)), "#c9d6fb", o=85)
    hd = t.null("head", root, pivot=(268, 218), r=B(lambda f: 6 - 46 * howl(f) + 1.4 * shiver(f) + 1.5 * math.sin(TAU * 2 * f / END) * (1 - howl(f)), 2))
    h = t.layer("head", hd)
    far_ear = spline((262, 150, 0), (270, 88, 0), (300, 138, 0), k=0.2)
    part(h, far_ear, fur, w=5, edge=4)
    jaw = h.group(pivot=(312, 196), r=B(lambda f: 15 * call(f) + 1.5 * shiver(f), 2))
    part(jaw, spline((290, 202), (340, 196), (378, 198), (372, 212), (330, 224), (292, 226)), fur, w=5, edge=4)
    skull = spline((226, 196), (238, 152), (282, 134), (322, 148), (352, 170), (394, 176), (400, 190), (380, 202), (326, 208), (296, 236), (250, 252), (218, 236))
    part(h, skull, fur, w=7, edge=7)
    h.fill(spline((330, 182), (392, 182), (378, 198), (326, 204), (290, 232), (262, 240), (292, 206)), "#c9d6fb", o=85)
    part(h, spline((232, 162, 0), (226, 92, 0), (272, 138, 0), k=0.2), fur, w=6, edge=5)
    h.fill(poly((240, 146), (236, 112), (258, 136), r=3), "#c98ab0", o=80)
    h.fill(ell(396, 178, 11, 9), "#0d1120")
    h.fill(ell(392, 174, 3.6), "#ffffff", o=85)
    e = h.group(pivot=(322, 172), s=B(lambda f: (100, 100 - 88 * smooth((f - 30) / 12) * (1 - smooth((f - 126) / 12))), 3))
    e.fill(ell(322, 172, 12, 11), "#0d1120")
    e.fill(ell(322, 171, 8.4), "#ffd23f")
    e.fill(ell(324, 171, 4, 6), "#0d1120")
    for s, y in ((0, 230), (1, 252)):
        h.stroke(spline((214 + s * 12, y), (232 + s * 8, y + 14), (246 + s * 8, y + 8), closed=False), fur.dark, 6, o=75)
    # The howl goes up in rings.
    for i, t0 in enumerate((50, 68, 86, 104)):
        l = t.layer("howl", pivot=(352, 92), ip=t0, op=t0 + 42, d=K((t0, (0, 20), "out"), (t0 + 42, (30, -20))), s=K((t0, (24, 24), "out"), (t0 + 42, (112, 112))), o=K((t0, 0, "out"), (t0 + 8, 95, "in"), (t0 + 42, 0)))
        l.stroke(arc(352, 92, 58, 58, -98, 8, 4), "#5b6fb8", 15, o=85)
        l.stroke(arc(352, 92, 58, 58, -98, 8, 4), "#ffffff", 8)
    spark(t, 122, 120, 8, 40)
    spark(t, 168, 226, 80, 32)
    spark(t, 400, 330, 134, 36)
