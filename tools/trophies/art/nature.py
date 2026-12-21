"""What grows and what is saved: the first copy, the old-timer, the rescuer, the last seed. A sprout dives
into its pot and shoots up again, an oak lives through a year, a lifebuoy turns over in the air, a bud
opens under a lifted glass."""
from acting import *  # noqa: F403
from art import trophy

LEAF = enamel("#41c942")


# ---- shapes that go from one drawing to the next -------------------------------------------------------

def few(rows, tol, most):
    """The frames that are enough: straight lines between them stay within `tol` of every row."""
    keep, i, n = [0], 0, len(rows)
    while i < n - 1:
        best = i + 1
        for j in range(i + 2, min(n, i + most + 1)):
            a, b, w = rows[i], rows[j], j - i
            if all(abs(u + (v - u) * (m - i) / w - x) <= tol for m in range(i + 1, j) for u, v, x in zip(a, b, rows[m])):
                best = j
            else:
                break
        keep.append(best)
        i = best
    return keep


class Sparse(Morph):
    """A Morph that keeps only the frames it needs: `tol` is how far, in pixels, a point may be from its place.
    A shape that rests costs nothing, one that flies gets a key for every two frames."""

    def __init__(self, fn, tol=0.9, t0=0, t1=END, most=15):
        super().__init__(fn, 1, t0, t1)
        self.tol, self.most, self.seen, self.kept = tol, most, {}, None

    def at(self, t):
        if t not in self.seen:
            self.seen[t] = self.fn(t)
        return self.seen[t]

    def frames(self):
        if self.kept is None:
            rows = [[v for p in self.at(t).pts for v in p] for t in range(self.t0, self.t1 + 1)]
            self.kept = [self.t0 + i for i in few(rows, self.tol, self.most)]
        return self.kept

    def _with(self, f):
        return Sparse(lambda t: f(self.at(t)), self.tol, self.t0, self.t1, self.most)


class Few(B):
    """A value with only the keys it needs, as `Sparse` for paths."""

    def __init__(self, fn, tol=0.3, t0=0, t1=END, most=20):
        super().__init__(fn, 1, t0, t1)
        self.tol, self.most = tol, most

    def map(self, f):
        return Few(lambda t: f(self.fn(t)), self.tol, self.t0, self.t1, self.most)

    def frames(self):
        rows = [v if isinstance(v, (tuple, list)) else (v,) for v in map(self.fn, range(self.t0, self.t1 + 1))]
        return [self.t0 + i for i in few(rows, self.tol, self.most)]


def between(a, b, k):
    """The path on the way from a to b; both have the same number of vertices."""
    return Path([tuple(lerp(u, v, k) for u, v in zip(p, q)) for p, q in zip(a.pts, b.pts)], a.closed)


def tween(*keys):
    """A path for every frame through (frame, path[, ease]) drawings, as `keyed` does for numbers."""
    way = keyed(*[(k[0], i, k[2] if len(k) > 2 else "io") for i, k in enumerate(keys)])

    def at(f):
        v = clamp(way(f), 0, len(keys) - 1)
        i = min(int(v), len(keys) - 2)
        return between(keys[i][1], keys[i + 1][1], v - i)
    return at


def okmix(a, b, k):
    """Between two colours without going through mud."""
    from kit import _from_oklab, _oklab
    (L0, a0, b0), (L1, a1, b1) = _oklab(a), _oklab(b)
    c0, c1 = math.hypot(a0, b0), math.hypot(a1, b1)
    h0, h1 = math.atan2(b0, a0), math.atan2(b1, a1)
    if min(c0, c1) < 0.035:         # white and grey have no hue of their own
        return _from_oklab(lerp(L0, L1, k), lerp(a0, a1, k), lerp(b0, b1, k))
    turn = (h1 - h0 + math.pi) % TAU - math.pi
    h, c = h0 + turn * k, lerp(c0, c1, k)
    return _from_oklab(lerp(L0, L1, k), c * math.cos(h), c * math.sin(h))


def big_leaf(g, x, y, l, w, ang, mat=LEAF, curl=0.0, line=8, light=None):
    """A leaf from its foot, with its vein; `ang` 0 points up. `light`: where the light comes from in the
    leaf's own drawing, when its layer turns it."""
    p = Path([(0, 0, -w * 0.25, -l * 0.08, w * 0.25, -l * 0.08), (w * 0.52, -l * 0.48, w * 0.56, -l * 0.22, w * 0.48, -l * 0.78),
              (curl * w, -l, w * 0.16 + curl * w, -l * 0.94, -w * 0.16 + curl * w, -l * 0.94),
              (-w * 0.52, -l * 0.48, -w * 0.48, -l * 0.78, -w * 0.56, -l * 0.22)]).rot(ang, (0, 0)).move(x, y)
    vein = spline((0, -l * 0.04), (curl * w * 0.2, -l * 0.45), (curl * w * 0.8, -l * 0.86), closed=False).rot(ang, (0, 0)).move(x, y)
    light = ang * 0.4 + 60 if light is None else light
    g.stroke(p, mat.dark, line * 2 - 1)
    body(g, p, mat, w=line - 2, edge=5, ang=light)
    if l > 90:
        # A broad highlight along one fold of the leaf, its side veins and a bead of dew.
        side = 1 if math.cos(math.radians(light)) < 0 else -1
        fold = join(vein, Path([p.pts[2], p.pts[3], p.pts[0]] if side < 0 else [p.pts[2], (*p.pts[1][:2], *p.pts[1][4:6], *p.pts[1][2:4]), p.pts[0]], False))
        g.fill(fold, lin(*diag(p.bbox(), light), (0, "#ffff92", 0.55), (1, "#b3ff4b", 0.04)))
        ribs = []
        for k in (0.26, 0.44, 0.62):
            for s in (-1, 1):
                a, b = (curl * w * k * 0.5, -l * k), (s * w * 0.36 * (1.12 - k * 0.7), -l * (k + 0.15))
                ribs.append(Path([(*a, *a, lerp(a[0], b[0], 0.5), a[1] - l * 0.03), (*b, *b, *b)], False).rot(ang, (0, 0)).move(x, y))
        g.stroke(ribs, mat.dark, 3.4, o=34)
        px, py = p.pts[1][:2]
        dx, dy = lerp(x, px, 0.54), lerp(y, py, 0.54)
        q = w * 0.098
        g.fill(ell(dx, dy + 1, q, q * 0.92), rad((dx, dy - q * 0.6), q * 1.6, "#d8ffff", "#3cae8c", "#dbff84"))
        g.fill(ell(dx - q * 0.27, dy - q * 0.35, q * 0.38, q * 0.25, -25), "#ffffff")
    g.stroke(vein, mat.dark, 5, o=70)
    g.stroke(vein.move(2, 2), mat.hi, 2.6, o=55)
    return p


@trophy("first_copy", fit=(1.12, (256, 494)))
def sprout(t):
    """The sprout is sucked down into its pot, the pot swells with it, and it shoots up again and flowers."""
    gulp, out, slap, bloom, fold_ = 36, 62, 78, 92, 142
    clay = enamel("#137f90")
    y, hop_ = leap(15, out - 11, 22, wind=11, land=0.09, crouch=0.10, stretch=0.10)
    # The pot blows up in three breaths, bursts out, and is empty for a moment.
    bulge = keyed((0, 0), (gulp - 6, 0), (gulp + 3, 0.62), (gulp + 8, 0.34), (gulp + 14, 0.95), (gulp + 18, 0.7), (out - 3, 1.45, "out"),
                  (out + 7, -0.42), (out + 18, 0.22), (out + 30, -0.06), (out + 42, 0), (END, 0))
    shudder = (lambda f: math.sin(f * 0.72) * during(f, gulp, out + 2, 9))
    shadow_of(t, 482, 124, height=y)
    dust(t, None, 256, 476, out + 21, 1.6)
    root = pose(t, "root", None, (256, 478), d=lambda f: (0, y(f)), lean=lambda f: 0.035 * shudder(f) + 0.03 * settle(f, out + 24, 1, 22) * calm(f),
                r=lambda f: 1.6 * math.sin(f * 0.72 + 1.2) * during(f, gulp, out + 2, 9),
                squash=lambda f: hop_(f) + 0.07 * settle(f, gulp, 1, 18, 0.12) * during(f, gulp - 4, out - 6, 4))

    back = t.layer("pot back", root)
    e = ell(256, 322, 112, 27)
    back.stroke(e, clay.dark, 16)
    back.fill(e, lin((144, 300), (368, 346), "#6a2c12", "#8d4320", "#b45c30"))
    earth = lin((160, 306), (352, 346), "#5a3420", "#7a4a2c", "#42241a")
    back.fill(ell(256, 326, 96, 20), earth)
    for x, yy, r in ((200, 321, 7), (232, 316, 5), (300, 319, 6), (326, 326, 6)):
        back.fill(ell(x, yy, r, r * 0.6), "#a06a44", o=80)

    # The head of the plant, what the stem carries: how far it is from its resting place, and how large.
    down = keyed((0, 0), (8, 0), (20, -9, "in"), (gulp, 196), (out - 1, 196, "out"), (out + 11, 6), (out + 23, 20), (out + 32, 4), (bloom, 14), (bloom + 11, 5), (bloom + 24, 0),
                 (fold_, 0), (fold_ + 9, 4), (fold_ + 20, 0), (END, 0))
    size = keyed((0, 1), (18, 1.02, "in"), (gulp, 0.5), (out, 0.5, "out"), (out + 14, 1), (END, 1))
    swing = (lambda f: 11 * settle(f, out + 8, 1, 30, 0.05) * calm(f, 24) + 3.4 * math.sin(TAU * f / END) - 6 * during(f, 8, gulp, 9)
             + 7 * math.sin((f - bloom - 12) * 0.13) * during(f, bloom + 12, fold_ + 14, 12))

    def head(f):
        return 256 + swing(f), 176 + down(f)
    tip = t.null("tip", root, pivot=(256, 176), d=B(lambda f: (swing(f), down(f)), 2), r=B(lambda f: 0.7 * swing(f), 2), s=B(lambda f: (100 * size(f),) * 2, 3))

    def stalk(f, dx=0.0):
        x, yy = head(f)
        yy = min(yy, 348)
        return spline((256 + dx, 352), (262 + dx + (x - 256) * 0.1, lerp(352, yy, 0.36)), (250 + dx + (x - 256) * 0.55, lerp(352, yy, 0.72)), (x + dx, yy), closed=False)
    stem = t.layer("stem", root)
    thick = B(lambda f: 17 * clamp(1 + down(f) / 210, 0.72, 1.1), 3)
    stem.stroke(Morph(stalk, 2), LEAF.dark, thick.map(lambda v: v + 14))
    stem.stroke(Morph(stalk, 2), lin((246, 180), (270, 330), *LEAF.fill), thick)
    stem.stroke(Morph(lambda f: stalk(f, -4), 2), LEAF.hi, 4, o=85)

    # Two leaves. Shut, they stand up folded along the vein; they fall open past the mark and slap.
    shut = keyed((0, 0), (8, 0), (15, -0.16, "in"), (gulp - 5, 1), (out + 4, 1), (out + 10, 0.72, "lin"), (slap, -0.6, "out"), (slap + 10, 0.26), (slap + 20, -0.14), (slap + 31, 0.05), (slap + 42, 0),
                 (fold_ - 6, 0), (fold_ + 8, 0.10), (fold_ + 22, 0), (END, 0))
    grown = keyed((0, 1), (12, 1), (gulp - 3, 0.5), (out + 6, 0.5, "in"), (slap, 1.02), (slap + 12, 0.98), (slap + 24, 1), (END, 1))
    for side, l, w, a, late in ((1, 178, 112, 58, 2), (-1, 196, 122, -54, 0)):
        def turn(f, side=side, a=a, late=late):
            return lerp(a, side * 7, shut(max(0.0, f - late))) + 2.6 * math.sin(TAU * (2 * f / END + late * 0.07)) * calm(f)

        def open_(f, late=late):
            return 100 * grown(f) * (1 - 0.52 * clamp(shut(max(0.0, f - late)), -0.2, 1)), 100 * grown(f)
        g = t.layer("leaf", tip, pivot=(0, 0), d=(256, 207), r=B(turn, 2), s=B(open_, 2))
        big_leaf(g, 0, 0, l, w, 0, curl=side * 0.12, light=60 - a)
    # The bud steps back for the flower and is there again when it has folded.
    gone = keyed((0, 1), (bloom - 6, 1, "in"), (bloom + 5, 0), (fold_ + 5, 0, "out"), (fold_ + 16, 1.12), (fold_ + 26, 1), (END, 1))
    bud = t.layer("bud", tip, pivot=(256, 190), s=B(lambda f: (100 * gone(f) * (1 - 0.3 * clamp(shut(f))), 100 * gone(f)), 2),
                  r=B(lambda f: 7 * settle(f, out + 9, 1, 24, 0.06) * calm(f), 3))
    big_leaf(bud, 256, 192, 97, 63, 4, enamel("#9fea38"))

    flower = t.null("flower", tip, pivot=(256, 142), r=B(keyed((0, -50), (bloom - 6, -50, "out"), (bloom + 26, 0), (fold_, 26, "in"), (fold_ + 16, 84), (END, 84)), 3),
                    d=(0, 7))
    burst(t, tip, (256, 150), 11, bloom + 1, lambda g, i: (glow(g, (0, 0), 20, "#ffd23f", 0.6), g.fill(ell(0, 0, 5 + i % 3), "#fff0a0")), power=92, up=0.7, spread_=330, dur=48, fall=0.35, seed=4, stagger=0.3)
    pink = enamel("#fb4a65")
    leaf_ = spline((256, 146), (222, 112), (226, 78), (244, 68), (256, 77), (268, 68), (286, 78), (290, 112))
    for layer_ in (0, 1):
        for i in range(5):
            s0, s1 = bloom - 5 + i * 1.5 + 2 * layer_, fold_ - 2 + i * 1.2
            pop = keyed((s0, 0, "out"), (s0 + 11, 1.05), (s0 + 20, 0.88), (s0 + 29, 0.93), (s1, 0.93, "in"), (s1 + 15, 0))
            p = t.layer("petal", flower, pivot=(256, 142), ip=math.floor(s0), op=math.ceil(s1 + 15), r=i * 72 + 36 * (1 - layer_),
                        s=B(lambda f, pop=pop, k=1.0 - 0.14 * layer_: (100 * k * pop(f) ** 1.4 if pop(f) > 0 else 0, 100 * k * pop(f)), 2, math.floor(s0), math.ceil(s1 + 15)))
            p.stroke(leaf_, pink.dark, 13)
            body(p, leaf_, pink, w=5, edge=4, fill=["#ffd3cb", "#ff7f98", "#e02a5e"] if layer_ else ["#ff9db0", "#f04a72", "#b81a50"], ang=60 - i * 72 - 36 * (1 - layer_))
            p.stroke(spline((256, 128), (254, 108), (256, 92), closed=False), "#c01c52", 4, o=50)
    heart = t.layer("heart", flower, pivot=(256, 142), ip=bloom - 4, op=fold_ + 14,
                    s=B(keyed((bloom - 4, 0, "out"), (bloom + 8, 1.2), (bloom + 17, 0.94), (bloom + 26, 1), (fold_, 1, "in"), (fold_ + 13, 0)), 2, bloom - 4, fold_ + 14).map(lambda v: (100 * v, 100 * v)))
    heart.fill(ell(256, 142, 29), "#a84a08")
    heart.fill(ell(256, 142, 22), rad((248, 133), 30, "#fffbd0", "#ffd23f", "#f28a0c"))
    for i in range(7):
        a = TAU * i / 7
        heart.fill(ell(256 + 13 * math.cos(a), 142 + 13 * math.sin(a), 3), "#c96a08", o=75)

    def clod(g, i):
        k = 5 + 3.2 * (i % 3)
        c = poly((-k, -k * 0.5), (-k * 0.1, -k), (k, -k * 0.35), (k * 0.6, k * 0.8), (-k * 0.6, k * 0.7), r=k * 0.35)
        g.stroke(c, "#2c140c", 6)
        g.fill(c, ("#8d5836", "#6d4028", "#b07c52")[i % 3])
    burst(t, root, (256, 322), 15, out - 1, clod, power=196, up=0.4, spread_=112, dur=48, fall=1.1, seed=7, stagger=0.35)

    # The near half of the soil hides what goes down; it heaves before the sprout comes back.
    heap = keyed((0, 5), (20, 5), (gulp - 4, -6), (gulp + 4, 18), (gulp + 10, 9), (gulp + 16, 30), (gulp + 20, 21), (out - 2, 50, "out"), (out + 9, 7), (out + 22, 5), (END, 5))

    def near(f):
        m = heap(f)
        top = spline((352, 326), (309, 328 - 0.35 * m), (277, 331 - m), (256, 332 - 1.12 * m), (235, 331 - m), (203, 328 - 0.35 * m), (160, 326), closed=False)
        return join(arc(256, 322, 104, 27, 176, 4, 4), top)
    front_soil = t.layer("soil", root)
    front_soil.fill(Morph(near, 2), earth)
    front_soil.stroke(Morph(lambda f: spline((309, 329 - 0.35 * heap(f)), (277, 333 - heap(f)), (256, 334 - 1.12 * heap(f)), (235, 333 - heap(f)), (203, 329 - 0.35 * heap(f)), closed=False), 2), "#b07c52", 4, o=B(lambda f: 70 * clamp((heap(f) - 6) / 14), 2))
    for x, yy, r in ((222, 341, 5), (286, 342, 6)):
        front_soil.fill(ell(x, yy, r, r * 0.6), "#a06a44", o=80)

    # The shell of the seed it came from: every blow from below throws it up.
    toss = (lambda f: -20 * abs(math.sin((f - gulp) * 0.2)) * during(f, gulp, out - 8, 5) - (74 * 4 * (f - out) / 34 * (1 - (f - out) / 34) if out < f < out + 34 else 0)
            - (12 * 4 * (f - out - 34) / 16 * (1 - (f - out - 34) / 16) if out + 34 < f < out + 50 else 0))
    shell = t.layer("seed", root, pivot=(318, 314), d=B(lambda f: (0, toss(f)), 2),
                    r=B(add(lambda f: 14, keyed((0, 0), (out, 0, "lin"), (out + 34, 360, "out"), (out + 50, 360), (END, 360)), lambda f: 9 * settle(f, out + 34, 1, 18, 0.08) * calm(f)), 3))
    nut = enamel("#e8b25a")
    half = spline((286, 318), (300, 292), (326, 288), (350, 304), (352, 322, 0), (318, 328), (288, 326, 0))
    shell.stroke(half, nut.dark, 14)
    body(shell, half, nut, w=5, edge=4)
    shell.stroke(spline((300, 312), (314, 300), (334, 300), closed=False), "#fff6d6", 4, o=80)

    front = t.layer("pot", root)

    def pot_at(f):
        b = 30 * bulge(f)
        return Path([(154, 350, 154 - b, 386, 154, 350), (358, 350, 358, 350, 358 + b, 386), (337 + b * 0.5, 454, 344 + b * 1.05, 428, 334 + b * 0.45, 468), (316 + b * 0.35, 471, 331 + b * 0.4, 471, 316 + b * 0.35, 471),
                     (196 - b * 0.35, 471, 196 - b * 0.35, 471, 181 - b * 0.4, 471), (175 - b * 0.5, 454, 178 - b * 0.45, 468, 168 - b * 1.05, 428)])
    pot = Morph(pot_at, 2)
    front.stroke(pot, clay.dark, 16)
    front.fill(pot, lin((150, 360), (362, 380), "#0e7993", "#25d1cb", "#87fff1", "#1bbeba", "#08718f", "#074473"))
    front.fill(pot, lin((256, 350), (256, 470), (0, "#14255c", 0.7), (0.38, "#14255c", 0), (1, "#14255c", 0.38)))
    front.stroke(Morph(lambda f: pot_at(f).inset(8), 2), lin((160, 380), (230, 440), (0, "#dffffb", 0.9), (1, "#dffffb", 0)), 5)
    rim = join(arc(256, 322, 118, 29, 0, 180, 8), arc(256, 356, 112, 26, 180, 0, 8))
    front.stroke(rim, GOLD.dark, 16)
    front.fill(rim, lin((138, 330), (374, 350), *round_bands(GOLD)))
    front.stroke(arc(256, 327, 112, 28, 14, 166, 8), "#ffe6d0", 5, o=90)
    # An arrow up: it was given, not taken. It swells with the pot and lights up as the sprout goes.
    badge = front.group(pivot=(256, 416), s=B(lambda f: (100 + 17 * bulge(f), 100 + 11 * bulge(f)), 2))
    jewel(badge, 256, 419, 29, "#036995")
    for sx in (-1, 1):
        side = 256 + sx * 60
        badge.fill(poly((side, 398), (side + 9, 414), (side, 430), (side - 9, 414), r=3), "#ffe2a6")
    sign = poly((256, 384), (286, 416), (268, 416), (268, 446), (244, 446), (244, 416), (226, 416), r=5).scale(0.73, c=(256, 416)).move(0, 2)
    badge.stroke(sign, clay.dark, 8, o=80)
    badge.fill(sign, lin((226, 384), (286, 446), "#fff3e4", "#ffe0c2"))
    wink(badge, [ell(256, 419, 27)], out - 2, 30, 85, "#fff6c0")
    shine(front, pot, pot_at(0).bbox(), 112, 152, 0.55)
    spark(t, 132, 196, 0, 38, dur=26)
    spark(t, 378, 176, 100, 42)
    spark(t, 160, 170, 126, 36)
    spark(t, 340, 380, 146, 32, dur=32)


def tuft(t, tree, name, cx, cy, r, col, ph, k=1.0, n=9):
    """A round of leaves with a scalloped edge that breathes."""
    # The tree house grows in blue-green foliage. The high island catches the sunset.
    if t.key == "veteran_2":
        col = tone(col, -0.035, 1, 34)
    elif t.key == "veteran_3":
        col = tone(col, 0, 1.08, -14 if ph < 5 else 0)
    mat = enamel(col)
    sw = (lambda f, k=1.0, p=0.0: k * math.sin(TAU * (f / END + p)))

    def at(f):
        pts = []
        for i in range(n * 2):
            a = TAU * i / (n * 2) + 0.2
            q = r * (1.0 if i % 2 else 0.86) * (1 + 0.02 * math.sin(TAU * 2 * f / END + i * 1.9 + ph))
            pts.append((cx + q * 1.12 * math.cos(a), cy + q * 0.94 * math.sin(a)))
        return spline(*pts, k=0.66)
    l = t.layer(name, tree, pivot=(cx, cy), d=B(lambda f: (sw(f, 5 * k, ph / 9), sw(f, 3 * k, ph / 9 + 0.3)), 6), r=B(lambda f: sw(f, 2.4, ph / 7), 6))
    m = Morph(at, 9)
    l.stroke(m, mat.dark, 16)
    l.fill(m, rad((cx - r * 0.4, cy - r * 0.5), r * 1.9, (0, mat.fill[0]), (0.4, col), (1, mat.lo)))
    # Clusters of new leaves catch the light above the dark canopy.
    for j in range(3):
        x = cx + (j-1)*r*0.48
        y = cy - (0.22 if j != 1 else 0.46)*r
        sprig = l.group(pivot=(x, y), r=B(wave(10, 2, ph + j*0.17), 6))
        for side in (-1, 1):
            sprig.fill(leaf(x, y, side * 50, 0.31*r, 0.16*r), mix(col, mat.hi, 0.78), o=91)
    for dx, dy in ((-0.15, 0.05), (-0.55, 0.2), (0.3, 0.35)):
        x, y, q = cx + dx * r, cy + dy * r, r * 0.17
        l.stroke(arc(x, y, q, q * 0.8, 195, 330, 3), mat.dark, 5, o=42)
    return l


# ---- trees ---------------------------------------------------------------------------------------------

def cloud(cx, cy, rx, ry, n=9, seed=0, puff=0.56, a0=0.0):
    """The outline of a heap of leaves (or of a cloud): round bulges that meet in sharp nicks."""
    rnd = random.Random(seed)
    nicks = []
    for i in range(n):
        a = TAU * (i + rnd.uniform(-0.16, 0.16)) / n + a0
        q = 0.87 + rnd.uniform(-0.035, 0.035)
        nicks.append((cx + rx * q * math.cos(a), cy + ry * q * math.sin(a)))
    out = []
    for i in range(n):
        p, b, z = nicks[i - 1], nicks[i], nicks[(i + 1) % n]

        def bulge(u, v):
            dx, dy = v[0] - u[0], v[1] - u[1]
            return dy * puff, -dx * puff        # outward, for a path that runs clockwise on the screen
        i0, o0 = bulge(p, b), bulge(b, z)
        out.append((*b, b[0] - (b[0] - p[0]) * 0.02 + i0[0], b[1] - (b[1] - p[1]) * 0.02 + i0[1],
                    b[0] + (z[0] - b[0]) * 0.02 + o0[0], b[1] + (z[1] - b[1]) * 0.02 + o0[1]))
    return Path(out)


SUMMER = ("#0f6428", "#2b9440", "#52c044", "#a9ec5c")


def clump(l, cx, cy, rx, ry, seed=0, n=9, paint=SUMMER, line=16):
    """A heap of leaves with light on its upper left and shade below. `paint`: outline, shade, middle, light;
    each a colour or a B of colours."""
    dark, low, mid, high = paint
    whole = cloud(cx, cy, rx, ry, n, seed)
    box = whole.bbox()
    l.stroke(whole, dark, line)
    l.fill(whole, low)
    # The deeper it lies, the less light falls: a cold shade from below, over any colour of leaves.
    l.fill(whole, lin((cx - rx * 0.5, cy - ry), (cx + rx * 0.45, cy + ry), (0, "#1a0f4a", 0), (0.5, "#1a0f4a", 0.02), (1, "#1a0f4a", 0.36)))
    middle = cloud(cx - 0.07 * rx, cy - 0.12 * ry, rx * 0.86, ry * 0.8, n, seed + 1, a0=0.3)
    l.fill(middle, mid)
    light = cloud(cx - 0.20 * rx, cy - 0.33 * ry, rx * 0.60, ry * 0.48, max(6, n - 2), seed + 2, a0=0.1)
    l.fill(light, high)
    l.fill(light, lin((cx - rx * 0.6, cy - ry * 0.8), (cx + rx * 0.2, cy + ry * 0.1), (0, "#ffffff", 0.42), (1, "#ffffff", 0)))
    # Leaves that stick out: light ones at the edge of the light, dark ones in the shade.
    rnd = random.Random(seed + 5)
    lights, darks = [], []
    for i in range(6):
        a = math.radians(-20 + 36 * i + rnd.uniform(-8, 8))
        x, y = cx - 0.12 * rx + 0.60 * rx * math.cos(a), cy - 0.16 * ry + 0.56 * ry * math.sin(a)
        turn = math.degrees(a) + 90 + rnd.uniform(-35, 35)
        (lights if i in (0, 1, 3, 4) else darks).append(leaf(x, y, turn, 0.20 * rx, 0.11 * rx))
    l.fill(lights, high, o=88)
    l.fill([leaf(cx + dx * rx, cy + dy * ry, r, 0.17 * rx, 0.09 * rx) for dx, dy, r in ((-0.44, -0.42, -50), (-0.30, -0.50, 25), (-0.02, -0.30, 60), (-0.36, -0.12, -20))], mid, o=80)
    l.fill([leaf(cx + dx * rx, cy + dy * ry, r, 0.17 * rx, 0.09 * rx) for dx, dy, r in ((0.56, 0.36, 130), (0.18, 0.62, 170), (-0.40, 0.56, 215))], mid, o=55)
    l.stroke(whole.inset(line * 0.42), lin((box[0], box[1]), (cx + rx * 0.2, cy + ry * 0.5), (0, "#ffffff", 0.6), (0.55, "#ffffff", 0.12), (1, "#ffffff", 0)), 3.6)
    return whole


def limb(*pts):
    """A tapering branch along (x, y, half its width)."""
    left, right = [], []
    for i, (x, y, w) in enumerate(pts):
        a, b = pts[max(0, i - 1)], pts[min(len(pts) - 1, i + 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        k = math.hypot(dx, dy)
        nx, ny = -dy / k, dx / k
        left.append((x + nx * w, y + ny * w))
        right.append((x - nx * w, y - ny * w))
    return spline(*left, *reversed(right), k=0.5)


def wood(g, paths, mat, a, b, line=16):
    """Trunk and branches as one piece: outlined together, then filled together."""
    g.stroke(paths, mat.dark, line)
    hi, mid, lo = mat.fill
    for p in paths:
        g.fill(p, lin(a, b, mix(hi, mat.hi, 0.35), hi, mid, lo, mix(lo, mat.dark, 0.3)))
        g.stroke(p.inset(5.5), lin(a, b, (0, mat.hi, 0.75), (0.42, mat.hi, 0.28), (0.62, mat.hi, 0)), 3.6)


@trophy("veteran", fit=(0.97, (256, 492)))
def oak(t):
    """A whole year in three seconds: it turns gold from one side to the other, the wind strips it, snow lies on
    the bare boughs, it bursts into blossom and is green again."""
    gold, gust, snow, bloom, green = 13, 45, 62, 88, 132
    AUTUMN = ("#93390a", "#dd6a17", "#ffa526", "#ffe169")
    SPRING = ("#a02a68", "#e86aa3", "#ffa6cb", "#ffd6e6")

    def year(slot, late, dl=0.0):
        """The colour of a part through the year; `late`: how many frames after the first leaf it turns."""
        s, a, p = (tone(c[slot], dl) for c in (SUMMER, AUTUMN, SPRING))

        def at(f):
            if f < gust + 28:
                return okmix(s, a, smooth((f - gold - late) / 12))
            return okmix(p, s, smooth((f - green - late) / 12))
        return B(at, 3)

    def grown(late):
        """How large a heap of leaves is: it draws in before it changes, falls off, and bursts out again."""
        g, w, b, s = gold + late, gust + late * 0.8, bloom + late, green + late
        return keyed((0, 1), (g - 5, 1), (g + 3, 0.83), (g + 12, 1.09), (g + 20, 1), (w, 1.02, "in"), (w + 13, 0), (b, 0, "out"), (b + 11, 1.09), (b + 21, 0.96), (b + 29, 1), (s - 3, 1),
                     (s + 4, 0.86), (s + 13, 1.06), (s + 22, 0.99), (s + 28, 1), (END, 1))

    shadow_of(t, 486, 180)
    # The ground goes through the year as well.
    ground_ = (lambda f: "#58b947" if f < gold else okmix("#58b947", "#a9b53c", smooth((f - gold) / 24)) if f < snow else
               okmix("#a9b53c", "#eef6ff", smooth((f - snow + 6) / 12)) if f < bloom - 8 else okmix("#eef6ff", "#7fd64a", smooth((f - bloom + 8) / 14)) if f < green else
               okmix("#7fd64a", "#58b947", smooth((f - green) / 24)))
    edge = (lambda f: okmix("#0f6428", "#4c6a9c", smooth((f - snow + 6) / 12) * (1 - smooth((f - bloom + 8) / 14))))
    hill = t.layer("hill")
    h = spline((56, 474, 0), (98, 428), (178, 402), (256, 394), (334, 402), (414, 428), (456, 474, 0), (256, 492))
    hill.stroke(h, B(edge, 3), 16)
    hill.fill(h, B(ground_, 3))
    hill.fill(h, lin((256, 394), (256, 490), (0, "#ffffff", 0.34), (0.30, "#ffffff", 0.05), (0.31, "#0b3a5c", 0.02), (0.75, "#0b3a5c", 0.22), (1, "#0b3a5c", 0.36)))
    hill.stroke(spline((92, 446), (122, 424), (182, 409), (256, 402), (330, 409), closed=False), lin((92, 440), (330, 409), (0, "#ffffff", 0.2), (0.3, "#ffffff", 0.8), (1, "#ffffff", 0)), 5)
    tufts = [svg(f"M{x - 9} {y} L{x - 4} {y - 14} L{x} {y} L{x + 6} {y - 17} L{x + 10} {y}")[0] for x, y in ((112, 452), (164, 432), (352, 434), (404, 456))]
    hill.stroke(tufts, B(edge, 3), 5, o=70)
    for i, (x, y, size) in enumerate(((144, 456, 15), (196, 464, 10), (350, 458, 14), (308, 470, 9))):
        d = hill.group(pivot=(x, y), s=B(keyed((0, 100), (snow - 12, 100, "in"), (snow, 0), (bloom + 4 + 4 * i, 0, "out"), (bloom + 16 + 4 * i, 128), (bloom + 28 + 4 * i, 100), (END, 100)), 3).map(lambda v: (v, v)))
        d.fill(star(x, y, size, size * 0.5, 6, round_out=5), "#ffffff")
        d.fill(ell(x, y, size * 0.34), "#ffb400")

    # The wind bends it, the frost shakes it, the sap stretches it.
    def lean(f):
        return (-0.05 * during(f, 8, 44, 14) + 0.15 * during(f, gust, gust + 20, 9) - 0.05 * settle(f, gust + 18, 1, 26, 0.06) * smooth((f - gust - 14) / 8) * (1 - smooth((f - 96) / 10))
                + 0.02 * math.sin(f * 0.72) * during(f, snow + 6, bloom, 6) + 0.022 * math.sin((f - bloom) * 0.16) * during(f, bloom, END - 2, 16))
    squash = keyed((0, 0), (8, 0), (22, 0.03), (gust + 6, -0.02), (snow + 6, 0.035), (bloom - 6, 0.075, "out"), (bloom + 12, -0.03), (bloom + 26, 0.02), (bloom + 38, 0), (END, 0))
    tree = pose(t, "tree", None, (256, 428), lean=lean, squash=squash)

    def heap(name, cx, cy, rx, ry, seed, late, dl=0.0, n=9):
        size, lag = grown(late), 2 + late * 0.12
        l = t.layer(name, tree, pivot=(cx, cy), s=B(lambda f: (100 * max(size(f), 0),) * 2, 2),
                    d=B(lambda f: (70 * (lean(max(0, f - lag)) - lean(f)) + 2.5 * math.sin(TAU * f / END + seed), 2 * math.sin(TAU * 2 * f / END + seed)), 4),
                    r=B(lambda f: 40 * (lean(f) - lean(max(0, f - 5))) + 1.6 * math.sin(TAU * f / END + seed * 2), 4))
        clump(l, cx, cy, rx, ry, seed, n, [year(i, late, dl) for i in range(4)])
    heap("leaves back l", 136, 216, 80, 64, 3, 2, -0.045)
    heap("leaves back r", 378, 214, 82, 66, 7, 14, -0.045)

    bark = enamel("#8f5c36")
    tr = t.layer("trunk", tree)
    trunk = spline((180, 430, 0), (212, 402), (222, 350), (216, 286), (228, 236), (258, 226), (290, 238), (302, 286), (298, 350), (308, 402), (340, 430, 0), (296, 422), (258, 436), (220, 422))
    boughs = [limb((236, 306, 21), (206, 252, 14), (160, 218, 10), (112, 206, 4)), limb((178, 230, 8), (162, 196, 7), (138, 172, 3)),
              limb((238, 272, 20), (214, 204, 14), (186, 150, 9), (168, 98, 3.5)), limb((200, 176, 7), (168, 158, 6), (134, 136, 3)),
              limb((260, 268, 20), (264, 184, 14), (254, 116, 9), (262, 52, 3.5)), limb((258, 146, 7), (282, 116, 6), (296, 84, 3)), limb((255, 128, 6), (234, 104, 5), (224, 78, 3)),
              limb((282, 278, 20), (308, 212, 14), (334, 156, 9), (348, 96, 3.5)), limb((322, 180, 7), (352, 162, 6), (382, 136, 3)),
              limb((286, 306, 20), (318, 254, 13), (360, 224, 9), (408, 206, 3.5)), limb((346, 234, 7), (372, 206, 5), (392, 170, 3))]
    wood(tr, [*boughs, trunk], bark, (170, 190), (372, 396))
    for p in (spline((236, 392), (234, 350), (232, 300), closed=False), spline((284, 398), (286, 372), closed=False), spline((284, 306), (286, 282), (296, 256), closed=False), spline((212, 420), (228, 404), closed=False)):
        tr.stroke(p, bark.dark, 5.5, o=65)
    hole = ell(259, 344, 23, 29)
    tr.stroke(hole, bark.dark, 13)
    tr.stroke(hole.move(-1.5, 2.5), lin((240, 316), (280, 374), (0, bark.hi, 0.1), (1, bark.hi, 0.95)), 4)
    tr.fill(hole, lin((250, 316), (268, 374), "#1a0b05", "#4a2a14"))
    # The lodger: an owl that ducks from the wind, sits the frost out and comes up with the blossom.
    up = keyed((0, 0), (gust - 10, 0), (gust - 3, -4, "in"), (gust + 8, 46), (bloom - 2, 46, "out"), (bloom + 9, -5), (bloom + 19, 2), (bloom + 28, 0), (END, 0))
    blink = keyed((0, 1), (18, 1), (21, 0.08), (25, 1), (bloom + 40, 1), (bloom + 43, 0.08), (bloom + 47, 1), (END, 1))
    look = keyed((0, 0), (6, 0), (12, -3), (gust - 14, -3), (bloom + 10, 0), (bloom + 20, 3), (bloom + 36, 3), (bloom + 45, 0), (END, 0))
    den = t.layer("owl", tree).clip(hole)
    owl = den.group(d=B(lambda f: (0, up(f)), 2))
    face = spline((236, 322, 0), (248, 331), (270, 331), (282, 322, 0), (284, 350), (276, 390), (242, 390), (234, 350))
    owl.fill(face, lin((240, 322), (280, 384), "#e9c89a", "#a9794a", "#6a4526"))
    for sx in (-1, 1):
        x = 259 + sx * 9.5
        owl.fill(ell(x, 345, 10.6), "#fff0cf")
        e = owl.group(pivot=(x, 345), s=B(lambda f: (100, 100 * blink(f)), 2))
        e.fill(ell(x, 345, 8), "#ffb81f")
        e.fill(ell(x, 345, 4.8), "#1a0b05", o=100)
        e.group(d=B(lambda f: (look(f) * 0.5, 0), 3)).fill(ell(x - 2, 342.6, 2.1), "#ffffff")
    owl.fill(poly((255, 353), (263, 353), (259, 362), r=1.5), "#f07f1c")

    # Snow comes down on the boughs, and slides off when they stir.
    lies = keyed((0, 0), (snow - 4, 0, "out"), (snow + 10, 1), (bloom - 5, 1, "in"), (bloom + 3, 0), (END, 0))
    caps = t.layer("snow", tree, ip=snow - 4, op=bloom + 4, o=B(lambda f: 100 * clamp(lies(f) * 3), 1, snow - 4, bloom + 4),
                   d=B(lambda f: (0, 26 * (1 - lies(f)) * (1 if f > snow + 12 else -1)), 2, snow - 4, bloom + 4))
    drift = [limb((116, 200, 4), (150, 206, 7), (184, 222, 7), (202, 238, 3)), limb((166, 98, 4), (180, 130, 7), (196, 160, 7), (206, 184, 3)), limb((134, 130, 3.5), (156, 146, 6), (180, 158, 4)),
             limb((256, 50, 4), (250, 84, 7), (248, 116, 7), (254, 146, 3)), limb((298, 80, 3.5), (282, 106, 6), (268, 122, 3.5)), limb((346, 92, 4), (330, 134, 7), (312, 176, 7), (300, 208, 3)),
             limb((384, 130, 3.5), (360, 150, 6), (338, 162, 4)), limb((406, 199, 4), (370, 212, 7), (336, 230, 7), (318, 244, 3)), limb((222, 74, 3), (234, 92, 5), (246, 108, 3)),
             limb((137, 168, 3), (152, 182, 5), (166, 200, 3))]
    caps.stroke(drift, "#5f86c4", 8)
    caps.fill(drift, lin((256, 60), (256, 250), "#ffffff", "#f4faff", "#d6e8ff"))

    for i, (name, *a) in enumerate((("leaves top", 258, 106, 104, 80, 12, 7), ("leaves l", 172, 150, 94, 78, 21, 1), ("leaves r", 344, 146, 96, 80, 25, 12), ("leaves m", 256, 182, 96, 74, 31, 6))):
        heap(name, *a, dl=0.012 * i - 0.018)

    nut, hat = enamel("#e8a03e"), enamel("#8a5228")

    def acorn(g, x, y):
        b = Path([(x - 15, y - 2) * 3, (x, y + 30, x - 16, y + 22, x + 16, y + 22), (x + 15, y - 2) * 3])
        c = Path([(x - 19, y) * 3, (x, y - 17, x - 18, y - 16, x + 18, y - 16), (x + 19, y) * 3])
        g.stroke([b, c], hat.dark, 13)
        g.stroke(poly((x, y - 17), (x + 3, y - 27), closed=False), hat.dark, 7)
        g.fill(b, lin((x - 15, y), (x + 15, y + 22), "#ffe08a", *nut.fill))
        g.stroke(poly((x - 6, y + 5), (x - 4, y + 15), closed=False), "#fffbe6", 4.5, o=95)
        g.fill(c, lin((x - 19, y - 16), (x + 19, y), *hat.fill))
    # The gust shakes them off; one hop in the grass and they are gone. New ones ripen at the end.
    for i, (x, y, foot) in enumerate(((128, 250, 424), (206, 238, 408), (306, 236, 410), (388, 250, 428))):
        t0, dx = gust + 1 + 2 * i, 16 - 5 * i
        fall_ = keyed((0, 0), (t0, 0, "in"), (t0 + 11, foot - y - 14, "out"), (t0 + 16, foot - y - 36, "in"), (t0 + 21, foot - y - 8), (END, foot - y - 8))
        size = keyed((0, 100), (t0 + 13, 100, "in"), (t0 + 22, 0), (152 + 3 * i, 0, "out"), (161 + 3 * i, 118), (169 + 2 * i, 96), (END, 100))
        for a, b in ((0, t0 + 22), (152 + 3 * i, END)):
            l = t.layer("acorn", tree if a else None, pivot=(x, y - 24), ip=a, op=b, s=B(lambda f, size=size: (size(f),) * 2, 2, a, b),
                        d=B(lambda f, fall_=fall_, t0=t0, dx=dx: (dx * smooth((f - t0) / 28) + (200 * lean(f) if f < t0 else 200 * lean(t0)), fall_(f)), 2, a, b) if not a else (0, 0),
                        r=B(lambda f, i=i, t0=t0: (9 * math.sin(TAU * 2 * f / END + i * 1.7) if f < t0 or f > 140 else 9 * math.sin(TAU * 2 * t0 / END + i * 1.7) + 200 * smooth((f - t0) / 28)), 3, a, b))
            acorn(l, x, y)

    def flying(i, x, y, t0, life, to, colours, dark):
        """A leaf torn off: it goes with the wind, turning, and comes down on the hill."""
        def at(f):
            q = (f - t0) / life
            return lerp(x, to[0], q ** 0.8) + 16 * math.sin(q * 7 + i), lerp(y, to[1], q ** 1.7) + 9 * math.sin(q * 9 + i * 2)
        l = t.layer("leaf", pivot=(0, 0), ip=t0, op=t0 + life, d=B(at, 4, t0, t0 + life), r=B(lambda f: 50 * i + 330 * (f - t0) / life * (1 if i % 2 else -1), 6, t0, t0 + life),
                    s=B(lambda f: (100 * smooth((f - t0) / 5) * (1 - smooth((f - t0 - life + 9) / 9)),) * 2, 3, t0, t0 + life))
        q = leaf(0, 13, 0, 27, 16)
        l.stroke(q, dark, 7)
        l.fill(q, colours[i % len(colours)])
    rnd = random.Random(5)
    for i in range(17):
        x, y = 96 + 19 * i, 116 + 120 * rnd.random()
        flying(i, x, y, round(gust + 1 + 0.5 * i), 22 + i % 4 * 2, (min(476, x + 86 + 50 * rnd.random()), 380 + 60 * rnd.random()), ("#ffb52e", "#ff8a1f", "#ffe169"), "#93390a")
    for i in range(9):
        # Petals, when it is in flower.
        x, y = 110 + 38 * i, 130 + (i * 53) % 90
        flying(i, x, y, bloom + 22 + (i * 5) % 16, 46, (x + 30, 400 + (i * 17) % 40), ("#ffd3e4", "#ffffff"), "#d8649a")
    for i in range(13):
        x = 70 + (i * 89) % 372
        t0, y = snow - 4 + (i * 5) % 15, 30 + 190 * rnd.random()
        mote(t, [(x, y), (x + 12, y + 80), (x - 4, y + 170)], t0, t0 + 25, 5 + i % 3, "#ffffff")
    burst(t, None, (256, 210), 8, bloom - 3, lambda g, i: g.fill(ell(0, 0, 7 + i % 3 * 2), "#f4faff"), power=150, up=0.6, spread_=300, dur=26, fall=1.1, seed=3, stagger=0.3)
    spark(t, 150, 108, 0, 34, parent=tree, dur=24)
    spark(t, 330, 92, bloom + 18, 42, parent=tree)
    spark(t, 200, 130, 148, 38, parent=tree, dur=32)


# ---- the lifebuoy --------------------------------------------------------------------------------------

BUOY_RED = ("#b51330", "#ee2c3a")
BUOY_WHITE = ("#b4c2de", "#f3f6fc")


def buoy(t, name, parent, c, R, r, pitch=None, dark="#7a0f1c"):
    """A ring of four red and four white parts, a true solid: `pitch(f)` turns it about its level axis, 0 looks
    at us, 90 is seen from its edge. It is drawn as a thick line along its own middle, so its outline is right
    at every angle, and the half that is nearer covers the other. Returns the layers."""
    pitch = pitch or (lambda f: 0.0)
    wide = R > 90

    def flat(f):
        k = math.cos(math.radians(pitch(f)))
        return k if abs(k) > 0.05 else math.copysign(0.05, k)

    span = [0, END]

    def along(a0, a1, dx=0.0, dy=0.0, up=False):
        n = max(1, round((a1 - a0) / 60))
        return Sparse(lambda f: arc(c[0] + dx, c[1] + dy, R, R * (abs(flat(f)) if up else flat(f)), a0, a1, n), 1.6, *span, 40)

    def whole(dx=0.0, dy=0.0):
        return Sparse(lambda f: ell(c[0] + dx, c[1] + dy, R, R * abs(flat(f))), 1.6, *span, 40)

    def ropes(l):
        # The rope is thin: here it is enough to flatten the drawing.
        g = l.group(pivot=c, s=Few(lambda f: (100, 100 * flat(f)), 1.2, *span))
        lines, twist = [], []
        for i in range(4):
            for out, n, wob in ((lines, 6, 0), (twist, 16, 3.2)):
                pts = []
                for j in range(n + 1):
                    k = j / n
                    a, q = math.radians(90 * i + lerp(4, 86, k)), R + r + (22 if wide else 12) * math.sin(math.pi * k) ** 0.6 - 6 + (wob if j % 2 else -wob)
                    pts.append((c[0] + q * math.cos(a), c[1] + q * math.sin(a)))
                out.append(spline(*pts, closed=False))
        w = r * 0.5
        g.stroke(lines, "#7a4a20", w)
        g.stroke(lines, lin((c[0] - R, c[1] - R), (c[0] + R, c[1] + R), "#fff1cf", "#f0cf92", "#c4935a"), w - 11 if wide else w - 7)
        if wide:
            g.stroke(twist, "#a87440", 3)

    def part_of(l, a0, parts):
        """Some of the ring's parts, as (from, to, paint); their outline first."""
        if a0 is not None:
            l.stroke(along(a0, a0 + 136), dark, 2 * r + 15, cap=1)
        for x0, x1, (low, mid) in parts:
            p = along(x0 - 0.6, x1 + 0.6)
            l.stroke(p, low, 2 * r, cap=1)
            l.stroke(p, mid, 1.66 * r, cap=1)
        for x0, x1, p in parts:
            if p is BUOY_WHITE:
                # A blue band is buckled round each white part, where the rope is made fast.
                m = (x0 + x1) / 2
                l.stroke(along(m - 8.5, m + 8.5), "#0e3f91", 2 * r + 4, cap=1)
                l.stroke(along(m - 5.5, m + 5.5), "#3c97f7", 2 * r + 4, cap=1)
        if a0 is not None:
            l.stroke([along(a - 1.0, a + 1.0) for x0, x1, _ in parts for a in (x0, x1)], dark, 2 * r, cap=1, o=80)

    lower = (22, [(22, 68, BUOY_RED), (68, 112, BUOY_WHITE), (112, 158, BUOY_RED)])
    upper = (202, [(202, 248, BUOY_RED), (248, 292, BUOY_WHITE), (292, 338, BUOY_RED)])
    ends = (None, [(-22, 22, BUOY_WHITE), (158, 202, BUOY_WHITE)])
    # Whichever half is nearer is drawn last. The order matters only while it is well turned.
    near = []
    for f in range(END):
        s = math.sin(math.radians(pitch(f)))
        near.append(s > 0 if abs(s) > 0.6 or not near else near[-1])
    cuts = [0, *[f for f in range(1, END) if near[f] != near[f - 1]], END]
    layers = []
    for a, b in zip(cuts, cuts[1:]):
        l = t.layer(name, parent, pivot=c, ip=a, op=b)
        span[:] = a, b
        ropes(l)
        l.stroke(whole(), dark, 2 * r + 15)
        for p in ((upper, ends, lower) if near[a] else (lower, ends, upper)):
            part_of(l, *p)
        box = (c[0] - R - r, c[1] - R - r, c[0] + R + r, c[1] + R + r)

        def lit_(w, dx, dy, paint, o=100):
            l.stroke(whole(dx * r, dy * r), paint, w * r, o=o)
        lit_(2.0, 0, 0, lin(*diag(box), (0, "#ffffff", 0.24), (0.42, "#ffffff", 0), (0.55, "#2a1048", 0), (1, "#2a1048", 0.45)))
        lit_(1.10, -0.16, -0.24, "#fff0ee", 14)
        lit_(0.62, -0.24, -0.36, "#ffffff", 15)
        l.stroke([along(192, 284, -0.30 * r, -0.44 * r, up=True), along(299, 311, -0.30 * r, -0.44 * r, up=True)], "#ffffff", 0.24 * r, o=94)
        l.stroke(along(28, 100, 0.40 * r, 0.54 * r, up=True), "#ffd0c8", 0.10 * r, o=45)
        layers.append(l)
    return layers


@trophy("rescuer", fit=(1.0, (256, 480)))
def lifebuoy(t):
    """The ring ducks, is flung up, turns right over in the air and slaps flat on the water; then it bobs up."""
    throw, slap = 27, 70
    c, R, r = (256, 226), 124, 43
    pitch = keyed((0, 0), (9, 0), (throw - 2, -36, "in"), (throw + 9, 20, "lin"), (slap, 282, "out"), (slap + 9, 294), (slap + 19, 281), (slap + 31, 288, "in"), (slap + 48, 326, "lin"),
                  (slap + 62, 372, "out"), (slap + 76, 352), (slap + 90, 363), (slap + 104, 360), (END, 360))
    y = keyed((0, 0), (9, 0), (throw - 2, 44, "in"), (throw + 5, 0, "out"), (throw + 20, -62), (slap - 14, -44, "in"), (slap, 142, "out"), (slap + 8, 156), (slap + 18, 138), (slap + 29, 150),
              (slap + 42, 122), (slap + 60, -20, "io"), (slap + 74, 13), (slap + 88, -5), (slap + 102, 0), (END, 0))
    size = keyed((0, 1), (throw, 1), (throw + 16, 0.80), (slap - 8, 0.84), (slap + 4, 1.0), (END, 1))
    tilt = (lambda f: 7 * math.sin(TAU * f / END + 0.4) * 1.0 + keyed((0, 0), (throw - 2, -9, "in"), (throw + 18, 20), (slap, -7), (slap + 14, 6), (slap + 34, -3), (slap + 56, 9), (slap + 74, -7), (slap + 90, 3), (END, 0))(f))
    side = keyed((0, 0), (throw, -12), (throw + 24, 16), (slap, 0), (END, 0))

    def surface(f, x, base, amp, n, ph):
        """The height of the water at x: a running swell, and what the ring does to it."""
        k = (x - 42) / 428
        far = abs(x - 256)
        v = amp * math.sin(TAU * (n * k - 2 * f / END) + ph) * math.sin(math.pi * clamp(k)) ** 0.4
        v += 14 * during(f, 9, throw + 4, 9) * math.exp(-((far - 150) / 60) ** 2) * -1        # it swells round the ducking ring
        v += -34 * during(f, throw - 1, throw + 18, 8) * math.exp(-(far / 80) ** 2)               # and is drawn up after it
        if f >= slap - 1:
            q = f - slap
            v += 30 * smooth(q / 3) * math.exp(-0.085 * q) * math.exp(-(far / 105) ** 2)
            v += -30 * smooth((q - 2) / 6) * math.exp(-0.028 * q) * (1 - smooth((q - 70) / 30)) * math.exp(-((far - 26 - 4.0 * q) / 44) ** 2)
        return base + v

    def water(name, base, amp, n, ph, colours, dark, deep, x0, x1):
        l = t.layer(name)

        def crest(f, dx=0.0, dy=0.0):
            return spline(*[(x, surface(f, x, base, amp, n, ph) + dy) for x in (lerp(x0 + dx, x1 - dx, i / 10) for i in range(11))], closed=False)

        def whole(f):
            mid = (x0 + x1) / 2
            return Path([*crest(f).pts, (x1, base + 8, x1, base + 8, x1 - 6, base + deep), (mid, base + deep + 24, mid + 110, base + deep + 24, mid - 110, base + deep + 24),
                         (x0, base + 8, x0 + 6, base + deep, x0, base + 8)])
        m = Sparse(whole, 1.1)
        l.stroke(m, dark, 16)
        l.fill(m, lin((256, base - 20), (256, base + deep + 20), *colours))
        return l, m, crest
    back, _, crest = water("water back", 372, 13, 2, 0.6, ("#58c0f5", "#1f7fd0", "#155ba8"), "#0c3f86", 56, 48, 464)
    back.stroke(Sparse(lambda f: crest(f, 14, 10), 1.3), "#c8f1ff", 6, o=80)

    def crown(name, x0, x1, base, n, high, seed, lean_):
        """The sheet of water a slap throws up: spikes that rise, lean out and fall."""
        rnd = random.Random(seed)
        ks = [rnd.uniform(0.66, 1.0) for _ in range(n)]
        up = keyed((slap - 1, 0, "out"), (slap + 12, 1), (slap + 34, -0.25), (END, -0.25))

        def at(f):
            # Broad between the spikes, thin at their tips: the crown a drop of milk throws up.
            e = up(f)
            pts = [(x0, base + 26, x0, base + 26, x0 - 8 * e, base)]
            wide = 1 + 0.20 * smooth((f - slap) / 26)
            room = (x1 - x0) / n * wide
            for i in range(n):
                k = (i + 0.5) / n
                x, out = 256 + (lerp(x0, x1, k) - 256) * wide, (k - 0.5) * lean_ * e
                h, low = high * ks[i] * (0.6 + 0.4 * abs(2 * k - 1)) * e, high * 0.24 * e
                tip = (x + out, base - h)
                pts.append((*tip, tip[0] - out * 0.35 - 3, tip[1] + (h - low) * 0.62, tip[0] - out * 0.35 + 3, tip[1] + (h - low) * 0.62))
                if i < n - 1:
                    v = (x + room / 2 + out * 0.3, base - low)
                    pts.append((*v, v[0] - room * 0.34, v[1] + 3, v[0] + room * 0.34, v[1] + 3))
            return Path([*pts, (x1, base + 26, x1 + 8 * e, base, x1, base + 26)])
        l = t.layer(name, ip=slap - 1, op=slap + 34)
        m = Sparse(at, 1.2, slap - 1, slap + 34)
        l.stroke(m, "#1560b4", 14)
        l.fill(m, lin((256, base - high), (256, base + 14), "#ffffff", "#c4f0ff", "#58b9f5"))
        return l
    crown("crown back", 88, 424, 382, 7, 138, 3, 84)

    ring_ = t.null("ring", pivot=c, d=B(lambda f: (side(f), y(f)), 2), r=B(tilt, 2),
                   s=B(lambda f: (100 * size(f) * (1 + 0.10 * settle(f, slap, 1, 16, 0.12)), 100 * size(f) * (1 - 0.12 * settle(f, slap, 1, 16, 0.12))), 2))
    buoy(t, "buoy", ring_, c, R, r, pitch)

    crown("crown", 116, 396, 412, 6, 92, 8, 96)

    front, sea_, crest = water("water", 398, 14, 2, 0.0, ("#8fe4ff", "#37a7f0", "#1c70d2", "#1450a4"), "#0f4796", 66, 38, 474)
    # What is under the water shows through it.
    deep = t.layer("under").clip(Sparse(lambda f: sea_.at(f).map(lambda x, yy: (x, yy + 9 if yy < 440 else yy - 5)), 2.5))
    under = deep.group(pivot=c, d=B(lambda f: (side(f), y(f)), 3), r=B(tilt, 3), s=B(lambda f: (100 * size(f),) * 2, 3))
    under.stroke(Sparse(lambda f: ell(*c, R, R * max(0.05, abs(math.cos(math.radians(pitch(f)))))), 2.5), "#0b3f96", 2 * r - 4, o=30)
    front = t.layer("foam")
    front.stroke(Sparse(lambda f: crest(f, 13, 11), 1.1), "#ffffff", 9)
    front.stroke(Sparse(lambda f: Path(crest(f, 30, 28).pts[2:7], False), 1.3), "#d9f6ff", 5, o=60)
    for i, (x, yy, w) in enumerate(((150, 446, 34), (318, 452, 46), (226, 470, 30), (404, 440, 22))):
        g = front.group(pivot=(x, yy), d=B(lambda f, i=i: (12 * math.sin(TAU * (f / END + i * 0.23)), 3 * math.sin(TAU * (2 * f / END + i * 0.3))), 6))
        g.stroke(spline((x - w / 2, yy + 3), (x, yy - 4), (x + w / 2, yy + 3), closed=False), "#a8ecff", 5, o=62)
    def bead(g, i):
        k = 0.55 + 0.2 * (i % 3)
        p = Path([(0, -13, 0, -13, 0, -13), (8, 4, 8, -3, 8, 10), (0, 12, 5, 12, -5, 12), (-8, 4, -8, 10, -8, -3)]).scale(k, c=(0, 0))
        g.stroke(p, "#1560b4", 8)
        g.fill(p, lin((-8, -12), (8, 12), "#ffffff", "#9be0ff", "#2f9be8"))
    burst(t, None, (256, 392), 9, throw + 2, bead, power=165, up=0.4, spread_=140, dur=38, fall=1.3, seed=4, stagger=0.9, turn=0)
    for s in (-1, 1):
        burst(t, None, (256 + s * 96, 386), 9, slap + 1, bead, power=250, up=0.5, spread_=64, dur=46, fall=1.0, seed=11 + s, stagger=0.5, turn=0, lead=-90 + s * 14)
    # It comes up streaming.
    for i, (x, t0) in enumerate(((150, 126), (330, 129), (214, 134), (384, 138), (276, 142))):
        mote(t, [(x, 268 + 18 * (i % 3)), (x + 1, 300), (x, 372)], t0, t0 + 24, shape=lambda g, i=i: bead(g, i))
    top = t.layer("shine", ring_, pivot=c, ip=140, op=END)
    top.stroke(ell(*c, R), Grad(1, K((140, (60, 60), "soft"), (172, (420, 330), "hold"), (END, (420, 330))), K((140, (150, 130), "soft"), (172, (510, 400), "hold"), (END, (510, 400))),
                                [(0, "#ffffff", 0), (0.35, "#ffffff", 0.25), (0.5, "#ffffff", 0.7), (0.65, "#ffffff", 0.25), (1, "#ffffff", 0)]), 2 * r)
    spark(t, 152, 132, 0, 40, parent=ring_, dur=24)
    spark(t, 152, 132, 146, 44, parent=ring_, dur=33)
    spark(t, 366, 180, 134, 34, parent=ring_)


@trophy("last_seed")
def cloche(t):
    ground(t, y=482, r=160)
    back = t.layer("glow", pivot=(256, 270), s=B(lambda f: (100 + 7 * math.sin(TAU * 2 * f / END),) * 2, 6))
    glow(back, (256, 270), 222, "#7dffb0", 0.42)
    base = t.layer("base")
    plinth(base, 256, 436, 336, 30, enamel("#6a3f7a"), k=0.17, r=10)
    plinth(base, 256, 420, 304, 18, GOLD, k=0.17, r=4)
    g = t.layer("glass back")
    dome = join(Path([(116, 412, 116, 412, 116, 300)], False), Path([(116, 190, 116, 250, 116, 92), (256, 62, 180, 62, 332, 62), (396, 190, 396, 92, 396, 250), (396, 412, 396, 300, 396, 412)], False),
                arc(256, 412, 140, 24, 0, 180, 6))
    g.fill(dome, lin((116, 60), (396, 430), (0, "#c8fff0", 0.34), (0.5, "#4ad6b0", 0.10), (1, "#c8fff0", 0.26)))
    g.stroke(arc(256, 412, 140, 24, 180, 360, 6), "#a6f3e0", 5, o=60)
    soil = enamel("#7a4a2c")
    m = t.layer("mound")
    p = spline((170, 420, 0), (196, 396), (256, 380), (316, 396), (342, 420, 0), (256, 434))
    m.stroke(p, soil.dark, 14)
    body(m, p, soil, ang=80, w=5, edge=5)
    for x, y in ((214, 408), (250, 400), (292, 410), (270, 418)):
        m.fill(ell(x, y, 6, 3.6), "#b07c52", o=85)
    breath = (lambda f: math.sin(TAU * 2 * f / END))
    plant = t.null("plant", pivot=(256, 404), r=B(lambda f: 3.2 * math.sin(TAU * f / END), 6), s=B(lambda f: (100 - 1.2 * breath(f), 100 + 1.6 * breath(f)), 6))
    st = t.layer("stem", plant)
    s = spline((256, 404), (264, 350), (248, 296), (256, 246), closed=False)
    st.stroke(s, LEAF.dark, 26)
    st.stroke(s, lin((246, 246), (268, 400), "#b6ff8a", "#57c84a", "#2f8f3a"), 13)
    for side, y, l_, w, a, ph in ((1, 340, 96, 58, 62, 0.1), (-1, 316, 104, 62, -60, 0.3)):
        lf = t.layer("leaf", plant, pivot=(256, y), r=B(lambda f, side=side, ph=ph: side * 4 * math.sin(TAU * (2 * f / END + ph)), 5))
        big_leaf(lf, 256 + side * 2, y, l_, w, a, curl=side * 0.1)
    # The last seed itself, a drop of light at the tip.
    halo = t.layer("seed light", plant, pivot=(256, 210), s=B(lambda f: (100 + 14 * breath(f),) * 2, 5))
    glow(halo, (256, 206), 108, "#fff3a0", 0.95)
    for side in (-1, 1):
        petals = t.layer("golden husk", plant, pivot=(256, 248), r=B(wave(side * 9, 2, 0.2), 3))
        for j in range(2):
            p = leaf(256, 248, side * (38 + j * 26), 95 - 22 * j, 32 - 6 * j)
            body(petals, p, GOLD, w=6, edge=4)
    sd = t.layer("seed", plant, pivot=(256, 236), r=B(lambda f: 5 * math.sin(TAU * f / END + 1), 6))
    seed = Path([(256, 152, 250, 164, 262, 164), (294, 214, 294, 186, 294, 240), (256, 254, 280, 254, 232, 254), (218, 214, 218, 240, 218, 186)])
    gold = enamel("#ffc531")
    sd.stroke(seed, "#9a5a08", 15)
    body(sd, seed, gold, w=5, edge=6)
    sd.fill(seed, rad((246, 206), 56, (0, "#ffffff", 0.95), (0.5, "#fff6b8", 0.4), (1, "#fff6b8", 0)), o=B(lambda f: 75 + 25 * breath(f), 5))
    sd.stroke(spline((256, 166), (262, 206), (256, 244), closed=False), "#b8720e", 5, o=70)
    for i in range(9):
        t0 = (i * 37) % 112
        x = 180 + (i * 59) % 152
        y = 372 - (i * 31) % 90
        mote(t, [(x, y), (x + 12 * math.sin(i), y - 44), (x - 10 * math.cos(i), y - 90), (x + 8, y - 132)], t0, t0 + 66, 4.5 + i % 3, ("#fff3a0", "#b8ffcf", "#ffffff")[i % 3])
    f = t.layer("glass")
    f.stroke(dome, "#1f7f74", 15, o=70)
    f.stroke(dome, lin((116, 60), (396, 430), "#eafffa", "#8fe9d8", "#5fcdbb", "#d8fff6"), 8)
    f.stroke(Path([(142, 372, 142, 372, 142, 290), (142, 200, 142, 240, 142, 152), (186, 106, 158, 120, 186, 106)], False), "#ffffff", 13, o=75)
    f.stroke(Path([(206, 96, 206, 96, 214, 92), (232, 88, 224, 89, 232, 88)], False), "#ffffff", 12, o=75)
    f.stroke(Path([(372, 390, 372, 390, 372, 320), (372, 250, 372, 280, 372, 250)], False), "#ffffff", 7, o=45)
    for a, b in ((26, 72), (118, 162)):
        shine(f, dome, dome.bbox(), a, b, 0.42)
    knob = ell(256, 46, 19)
    neck = rrect(244, 54, 24, 16, 5)
    for q in (neck, knob):
        f.stroke(q, GOLD.dark, 14)
    body(f, neck, GOLD, w=4, edge=0.1, hi=0, lo=0)
    body(f, knob, GOLD, w=5, edge=4)
    hoop = join(arc(256, 412, 145, 26, 0, 180, 8), arc(256, 424, 145, 26, 180, 0, 8))
    f.stroke(hoop, GOLD.dark, 11)
    f.fill(hoop, lin((112, 412), (400, 440), *round_bands(GOLD)))
    spark(t, 160, 140, 2, 42)
    spark(t, 366, 120, 60, 34)
    spark(t, 352, 426, 122, 40)
