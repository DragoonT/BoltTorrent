"""Intake: the first download, 10 and 100 of them, 100 GB and 1 TB taken in."""
from art import trophy
from acting import *  # noqa: F403

BLUE = enamel("#2f8cff")
CARD = enamel("#6551db")


def arrow_down(cx, cy, k=1.0, r=10):
    p = [(-30, -92), (30, -92), (30, -8), (72, -8), (0, 78), (-72, -8), (-30, -8)]
    return poly(*[(cx + x * k, cy + y * k) for x, y in p], r=r * k)


def cube(g, cx, cy, s, mat, edge=3, w=9):
    """A small block of data seen from a corner."""
    h = s * 0.56
    top = poly((cx, cy - s), (cx + s, cy - s + h), (cx, cy - s + 2 * h), (cx - s, cy - s + h), r=2)
    left = poly((cx - s, cy - s + h), (cx, cy - s + 2 * h), (cx, cy + s * 0.94 + h * 0.2), (cx - s, cy + s * 0.94 - h * 0.8), r=2)
    right = left.mirror(cx)
    g.stroke([top, left, right], mat.dark, w * 2 - 2)
    g.fill(left, lin((cx - s, cy), (cx, cy + s), mat.fill[0], mat.fill[1]))
    g.fill(right, lin((cx, cy), (cx + s, cy + s), mat.fill[-1], mix(mat.fill[-1], mat.dark, 0.35)))
    g.fill(top, lin((cx - s, cy - s), (cx + s, cy), mat.hi, mat.fill[0]))
    g.stroke(poly((cx - s, cy - s + h), (cx, cy - s + 2 * h), (cx + s, cy - s + h), closed=False), mat.hi, edge, o=85)
    g.stroke(poly((cx, cy - s + 2 * h), (cx, cy + s * 0.9), closed=False), mat.hi, edge, o=60)


def firm(*pts, closed=True):
    """`poly` for something that moves: a corner (x, y, cut) always gives two vertices, even while it is
    pressed flat, so that a Morph keeps its count."""
    out, n = [], len(pts)
    for i, p in enumerate(pts):
        x, y = p[:2]
        if len(p) < 3:
            out.append((x, y) * 3)
            continue
        ends = []
        for q in (pts[(i - 1) % n], pts[(i + 1) % n]):
            l = math.dist((x, y), q[:2]) or 1.0
            k = min(p[2], l * 0.5) / l
            ends.append((x + (q[0] - x) * k, y + (q[1] - y) * k))
        (ax, ay), (bx, by) = ends
        out.append((ax, ay, ax, ay, lerp(ax, x, 0.55), lerp(ay, y, 0.55)))
        out.append((bx, by, lerp(bx, x, 0.55), lerp(by, y, 0.55), bx, by))
    return Path(out, closed)


def toss(t, parent, items, t0, draw, floor=430, stagger=0.7):
    """Things thrown up out of an opening that fall back under their own weight and are gone before they land.
    items: (x, y, how far aside it goes, how high, size, turn) each; the frames follow from the height."""
    for i, (x, y, dx, high, k, turn) in enumerate(items):
        b = t0 + round(stagger * ((i * 3) % len(items)))
        up = 4.0 * math.sqrt(high) * 0.40                   # to the top of the arc
        life = min(round(up * (1 + math.sqrt((high + floor - y) / high))), END - b)

        def at(f, x=x, y=y, dx=dx, high=high, b=b, up=up, life=life):
            q = (f - b) / up
            return x + dx * (f - b) / life, y - high * (1 - (1 - q) ** 2)
        l = t.layer("bit", parent, pivot=(0, 0), ip=b, op=b + life, d=B(at, 3, b, b + life),
                    r=K((b, 0, "lin"), (b + life, turn)),
                    s=K((b, (30 * k, 30 * k), "out"), (b + 7, (100 * k, 100 * k), "hold"), (b + life - 13, (100 * k, 100 * k), "in"), (b + life, (0, 0))))
        draw(l, i)


@trophy("first_download", fit=(0.97, (256, 486)))
def first_download(t):
    """The box swallows the arrow, cannot stomach it, and spits it out again with a mouthful of cubes."""
    L, C, R, K_ = (88, 262), (256, 326), (424, 262), (256, 198)
    L2, C2, R2 = (104, 402), (256, 474), (408, 402)
    hit, clap, out = 35, 43, 84         # the arrow is in; the flaps are shut; it bursts open

    # ---- the body: it gapes, gulps, bulges, shakes, bursts
    gulp = keyed((0, 0), (6, 0), (24, 0.055), (hit, -0.02, "out"), (hit + 5, 0.15), (clap + 7, -0.07), (clap + 15, 0.05), (62, -0.02), (74, 0.03), (out - 4, 0.17, "out"),
                 (out + 5, -0.14), (out + 19, 0.09), (out + 31, -0.04), (out + 43, 0.02), (out + 54, 0), (END, 0))
    jump = keyed((0, 0), (out - 2, 0, "out"), (out + 9, -15, "in"), (out + 18, 0), (END, 0))
    left = keyed((0, 0), (clap + 6, 0, "out"), (clap + 13, 44), (clap + 21, 0), (69, 0, "out"), (74, 26), (out - 3, 30), (out + 3, 0), (END, 0))
    right = keyed((0, 0), (clap + 17, 0, "out"), (clap + 24, 46), (clap + 32, 0), (71, 0, "out"), (77, 28), (out - 3, 30), (out + 3, 0), (END, 0))
    shake = (lambda f: math.sin(f * 0.72) * smooth((f - 62) / 14) * (1 if f < out else 0))
    lean = (lambda f: -0.0030 * left(f) + 0.0030 * right(f) + 0.035 * shake(f) + 0.045 * settle(f, out + 18, 1, 26, 0.06) * calm(f))
    shadow_of(t, 468, 170, height=jump, wide=gulp)
    for s in (-1, 1):
        dust(t, None, 256 + s * 112, 440, out + 18, 0.9, side=s, dur=24)
    box = pose(t, "box", None, (256, 472), d=lambda f: (0, jump(f)), lean=lean, squash=gulp)

    # ---- four flaps, each on its own edge of the rim: 0 lies shut, 90 stands up, 180 lies open
    press = (lambda f: 4 + 5 * shake(f) + 9 * max(0.0, math.sin((f - clap) * 0.42)) * during(f, clap + 3, out + 4, 6))

    def angle(open_, late):
        def at(f):
            s = f - late
            gape = 12 * during(s, 8, 30, 9)
            rest = open_ + gape * (1 if open_ > 150 else -1) + 2.5 * math.sin(TAU * f / END) * calm(f)
            shut = keyed((0, 0), (hit - 3, 0, "in"), (clap - 1, 1), (out - 1, 1, "out"), (out + 5, -0.17), (out + 14, 0.08), (out + 25, -0.06), (out + 36, 0.035), (out + 47, 0), (END, 0))(s)
            return lerp(rest, press(s), shut)
        return at
    turn = {"back left": angle(121, 0), "front right": angle(176, 0), "back right": angle(121, 2), "front left": angle(176, 2)}
    where = {"back left": (L, K_, (84, 32)), "back right": (K_, R, (-84, 32)), "front left": (L, C, (84, -32)), "front right": (C, R, (-84, -32))}
    paint = {"back left": (("#a583ff", "#7a55ee", "#5a3cc8"), 0.16), "back right": (("#8a68f0", "#5f3fd0", "#43299f"), 0.10),
             "front left": (("#cbb4ff", "#9168ff", "#6a42dd"), 0.0), "front right": (("#a283f8", "#6f4be0", "#4f31ba"), 0.0)}

    def flap(g, name, over):
        """One flap. Its outer side shows while it is shut, its inner one once it has turned past the eye.
        The far flaps stand behind the arrow when open and lie over it when shut: `over` says which copy this is."""
        a, b, half = where[name]
        far = name.startswith("back")

        def at(f):
            q = math.radians(turn[name](f))
            dx, dy = half[0] * math.cos(q), half[1] * math.cos(q) - 104 * math.sin(q)
            s = 0.05 + 0.035 * (1 - math.cos(q))
            p, u = (a[0] + dx + (b[0] - a[0]) * s, a[1] + dy + (b[1] - a[1]) * s), (b[0] + dx - (b[0] - a[0]) * s, b[1] + dy - (b[1] - a[1]) * s)
            return firm(a, b, (*u, 15), (*p, 15))
        m = Morph(at, 2)
        flip = 30 if far else 151
        show = B(lambda f: 100 if (not far or (turn[name](f) < 74) == over) else 0, 1)
        h = g.group(o=show)
        cols, sh = paint[name]
        x0, y0, x1, y1 = min(a[0], b[0]) - 70, min(a[1], b[1]) - 90, max(a[0], b[0]) + 40, max(a[1], b[1]) + 30
        h.stroke(m, CARD.dark, 15)
        h.fill(m, lin((x0, y0), (x1, y1), *[mix(c, CARD.dark, sh) for c in cols]))
        lid_ = ("#d9c8ff", "#a582ff", "#7a50ea") if name == "front left" else ("#c0a4ff", "#8b63f5", "#6a42d8")
        h.fill(m, lin((88, 210), (424, 320), *lid_), o=B(lambda f: 100 if turn[name](f) < flip else 0, 1))
        h.stroke(m.inset(7), lin((x0, y0), (x1, y1), (0, "#fff0d2", 0.95), (1, "#fff0d2", 0.12)), 4,
                 o=B(lambda f: 90 * smooth(abs(turn[name](f) - flip) / 26 - 0.4), 2))

    back = t.layer("back", box)
    flap(back, "back left", False)
    flap(back, "back right", False)
    hole = poly(L, K_, R, C)
    back.stroke(hole, CARD.dark, 15)
    back.fill(hole, lin((256, 204), (256, 326), "#150a49", "#43348b", "#3494db"))
    glow(back, (256, 262), 165, "#6fe0ff", 0.75, opacity=B(lambda f: 40 * (1 - during(f, hit, out - 2, 9)) + 60 * during(f, out - 4, out + 44, 10), 4))

    # ---- what flies out comes from behind the near walls
    mats = [enamel(c) for c in ("#ffb825", "#29dfea", "#ff5785", "#5fd64a")]
    toss(t, box, ((226, 285, -150, 214, 1.08, -300), (286, 285, 152, 202, 1.0, 260), (240, 280, -84, 238, 0.9, 200), (272, 280, 88, 230, 1.04, -220),
                  (214, 280, -186, 148, 0.86, 240), (298, 280, 188, 156, 0.88, -260), (258, 285, 30, 186, 0.8, 300)),
         out, lambda g, i: cube(g, 0, 0, 26, mats[(0, 1, 2, 3, 1, 2, 0)[i]], w=6), floor=400)
    burst(t, box, (256, 270), 10, out + 1, confetti(("#ffd23f", "#8ff0ff", "#ff7fa5", "#ffffff"), 14, 10), power=270, up=0.5, spread_=110, dur=54, fall=0.8, seed=11, stagger=0.4, flip=True)

    # ---- the arrow
    high = keyed((0, 0), (6, 0), (22, -20, "in"), (hit, 236), (out - 1, 236, "out"), (out + 14, -30), (out + 28, -20), (out + 48, 9), (out + 66, -4), (out + 82, 0), (END, 0))
    thin = keyed((0, 0), (6, 0), (20, 0.09), (29, -0.13), (hit, -0.16, "hold"), (out, -0.24), (out + 7, -0.2), (out + 17, 0.09), (out + 29, -0.05), (out + 44, 0.03), (out + 58, 0), (END, 0))
    deep = keyed((0, 1), (25, 1), (hit, 0.78, "hold"), (out - 1, 0.62, "out"), (out + 10, 1), (END, 1))
    yaw = keyed((0, 0), (6, 0), (22, 24), (hit, 0, "hold"), (out, -80, "go"), (out + 50, 374), (out + 68, 356), (out + 84, 360), (END, 360))
    arrow = t.layer("arrow", pivot=(256, 140), d=B(lambda f: (0, high(f)), 2), s=B(lambda f: (100 * deep(f) * (1 + thin(f)), 100 * deep(f) / (1 + thin(f))), 2),
                    r=B(lambda f: 5 * math.sin((f - out - 10) / 9) * during(f, out + 10, out + 70, 16), 3), o=B(lambda f: 0 if hit + 6 <= f < out else 100, 1))
    a = arrow_down(256, 140)
    glass = enamel("#0dc5ed")
    face = slab(arrow, (256, 140), a, 34, yaw, glass, w=15, n=5, step=2)
    body(face, a, glass, w=5, edge=7, fill=["#dcffff", "#55edff", "#009fe6", "#3055e9"])
    face.fill(poly((197, 138), (260, 138), (256, 202)), "#ffffff", o=32)
    face.stroke(poly((240, 64), (240, 130), closed=False), "#ffffff", 8, o=85)
    shine(face, a, a.bbox(), 138, 172, 0.8)

    # ---- the two near walls, which bulge with what is inside
    front = t.layer("front", box)

    def wall(p, p2, push, side):
        def at(f):
            b = side * push(f) * 1.33
            low = push(f) * 0.32
            return Path([(*p, p[0] + b, p[1] + 46, *p), (*C, *C, *C), (*C2, *C2, C2[0] + side * 50, C2[1] - 24 + low), (*p2, p2[0] - side * 50, p2[1] + 24 + low, p2[0] + b, p2[1] - 40)])
        return Morph(at, 2)
    walls = wall(L, L2, left, -1), wall(R, R2, right, 1)
    front.stroke(walls, CARD.dark, 15)
    front.fill(walls[0], lin(L, C2, "#c8afff", "#8965ff", "#6137ce"))
    front.fill(walls[1], lin(C, R2, "#7950d2", "#4d30a9", "#26196a"))
    for side, push, x in ((-1, left, 172), (1, right, 340)):
        # The skin shines where it is stretched.
        front.fill(walls[side > 0], rad(B(lambda f, x=x, s=side, push=push: (x + s * (22 + push(f)), 356), 3), 92, (0, "#ffffff", 0.75), (0.45, "#e8d8ff", 0.3), (1, "#e8d8ff", 0)),
                   o=B(lambda f, push=push: 100 * clamp(push(f) / 34), 2))
    front.stroke(poly((256, 336), (256, 464), closed=False), "#ffdcaa", 4, o=60)

    # Each face has its own seal, projected in the plane of the wall and pushed out with it.
    for side, push in ((-1, left), (1, right)):
        c = (256 + side * 82, 403)

        def mark(path, side=side, c=c):
            return path.map(lambda x, y: (c[0] + x, c[1] + y - side * x * 0.43))
        g = front.group(pivot=c, d=B(lambda f, s=side, push=push: (s * 0.62 * push(f), 0), 2), s=B(lambda f, push=push: (100 + 0.5 * push(f),) * 2, 2))
        badge = mark(ell(0, 0, 30))
        g.stroke(badge.move(1, 3), "#210f58", 16, o=73)
        g.stroke(badge, GOLD.dark, 12)
        g.stroke(badge, "#ffe69c", 6)
        g.fill(badge, rad((c[0], c[1] - 20), 52, "#a385ff", "#562dd5", "#391585"))
        g.fill(mark(arrow_down(0, 1, 0.27, 8) if side > 0 else star(0, 0, 25, 12.5, round_out=4)), "#fff5b4")

    # ---- the flaps that lie over it all
    lids = t.layer("lids", box)
    # Light presses out between them before they give way.
    leak = lids.group(o=B(lambda f: 100 * smooth((f - 60) / 18) * (1 if f < out + 2 else 0), 2))
    glow(leak, (256, 262), 190, "#8ff0ff", 0.55)
    for name in ("back left", "front right", "back right", "front left"):
        flap(lids, name, True)
    seam = lids.group(o=B(lambda f: 100 * smooth((f - 60) / 18) * (1 if f < out else 0), 2))
    seam.stroke(poly((178, 226), (334, 286), closed=False), "#8ff0ff", 12, o=55)
    seam.stroke(poly((178, 226), (334, 286), closed=False), "#ffffff", 5)
    spark(t, 226, 84, 0, 36, dur=24)
    spark(t, 214, 60, 128, 38, dur=44)
    spark(t, 398, 268, 146, 32, dur=34)


def _rail(a, b):
    """A straight side with handles of its own, so that it can bend."""
    return Path([(*a, *a, lerp(a[0], b[0], 1 / 3), lerp(a[1], b[1], 1 / 3)), (*b, lerp(a[0], b[0], 2 / 3), lerp(a[1], b[1], 2 / 3), *b)], False)


def horseshoe(cx, cy, r, w, leg):
    """The outline of a U of width w open at the top: its arms, then the bend."""
    o, i, y = r + w / 2, r - w / 2, cy - leg
    return join(_rail((cx - i, y), (cx - i, cy)), arc(cx, cy, i, i, 180, 0, 3), _rail((cx + i, cy), (cx + i, y)),
                _rail((cx + o, y), (cx + o, cy)), arc(cx, cy, o, o, 0, 180, 3), _rail((cx - o, cy), (cx - o, y)))


class Magnet:
    """A horseshoe magnet whose arms give: `bend(f)` is how far each pole is pulled aside, px (below 0: together).
    It hangs on `parent`; `at` says where a point of it is at a frame, `pole` where the end of an arm is and how it leans."""

    def __init__(self, t, mat, tip, parent, label, bend=None, pull=None, r=112, w=84, leg=190, cy=312, step=3, dress=None, light=((2, 34), (134, 172)), plaque="#096069", size=46):
        self.r, self.w, self.leg, self.cy, self.bend, self.step = r, w, leg, cy, bend or (lambda f: 0.0), step
        self.top = cy - leg - 46
        l = self.layer = t.layer("magnet", parent)
        u0 = horseshoe(CX, cy, r, w, leg)
        u = Morph(lambda f: u0.map(lambda x, y: self.at(f, x, y)), step)
        # Its thickness shows below and to the right.
        side = u.move(9, 13)
        l.stroke(side, mat.dark, 15)
        l.stroke(u.move(4.5, 6.5), mat.dark, 15)
        l.fill(side, mix(mat.lo, mat.dark, 0.5))
        l.stroke(u, mat.dark, 15)
        body(l, u, mat, w=5, edge=7, ang=62)
        l.stroke(arc(CX, cy, r + 8, r + 8, 24, 80, 3), mat.hi, 8, o=38)
        l.stroke(arc(CX, cy, r - 6, r - 6, 112, 176, 3), mat.hi, 8, o=55)
        if dress:
            dress(self, l)
        for s in (-1, 1):
            x, y = CX + s * r, cy - leg
            g = l.group(pivot=(x, y), d=B(lambda f, s=s: tuple(a - b for a, b in zip(self.pole(f, s)[:2], (CX + s * r, cy - leg))), step), r=B(lambda f, s=s: self.pole(f, s)[2], step))
            p = poly((x - w / 2, y - 46), (x + w / 2, y - 46), (x + w / 2, y + 22), (x - w / 2, y + 22), r=9)
            g.stroke(p.move(9, 11), tip.dark, 13)
            g.fill(p.move(6, 8), tip.dark)
            g.stroke(p, tip.dark, 15)
            body(g, p, tip, ang=52, w=5, edge=5)
            sign = [poly((x - 17, y - 12), (x + 17, y - 12), closed=False)] + ([poly((x, y - 29), (x, y + 5), closed=False)] if s < 0 else [])
            g.stroke(sign, tip.dark, 17)
            g.stroke(sign, "#ffffff", 9)
            if pull:
                g.fill(p, tone(tip.fill[0], 0.08), o=B(lambda f: 42 * pull(f), 3))
                g.stroke(poly((x - w / 2 + 12, y - 40), (x + w / 2 - 12, y - 40), closed=False), "#ffffff", 7, o=B(lambda f: 100 * pull(f), 3))
                glow(g, (x, y - 40), 70, tone(tip.fill[0], 0.12), 0.8, opacity=B(lambda f: 100 * pull(f), 3))
        for a, b in light:
            shine(l, u, u.bbox(), a, b, 0.58)
        # The number sits on the bend, which never gives.
        y, half = cy + r - 2, 38 + 14 * len(label)
        badge = rrect(CX - half, y - 33, 2 * half, 66, 28)
        l.stroke(badge.move(2, 5), mat.dark, 14, o=60)
        l.stroke(badge, mat.dark, 15)
        body(l, badge, mat, w=5, edge=4)
        l.fill(badge.inset(8), lin((CX, y - 26), (CX, y + 26), tone(plaque, -0.06), plaque, tone(plaque, 0.09)))
        relief(l, text(label, FONT, size, CX, y, -1), mat, w=3, lift=False)

    def at(self, f, x, y):
        """Where a point of the resting magnet is now: the higher, the further it gives."""
        k = clamp((self.cy + self.r * 0.4 - y) / (self.leg + self.r * 0.4), 0, 1.4) ** 1.7
        b = self.bend(f) * k
        return x + (b if x > CX else -b), y + abs(b) * 0.24 * k

    def pole(self, f, s):
        """(x, y, degrees) of the arm's end, where its cap sits."""
        x, y = CX + s * self.r, self.cy - self.leg
        a, b = self.at(f, x, y + 30), self.at(f, x, y - 30)
        return *self.at(f, x, y), math.degrees(math.atan2(b[0] - a[0], a[1] - b[1]))

    def band(self, g, s, y):
        """A group that rides on an arm: draw in it round (CX + s * r, y)."""
        x = CX + s * self.r

        def turn(f):
            a, b = self.at(f, x, y + 20), self.at(f, x, y - 20)
            return math.degrees(math.atan2(b[0] - a[0], a[1] - b[1]))
        return x, g.group(pivot=(x, y), d=B(lambda f: tuple(a - b for a, b in zip(self.at(f, x, y), (x, y))), self.step), r=B(turn, self.step))

    def on_pole(self, f, s, up, aside=0.0):
        """A point `up` px over the end of an arm."""
        x, y, a = self.pole(f, s)
        a = math.radians(a)
        return x + (46 + up) * math.sin(a) + aside * math.cos(a), y - (46 + up) * math.cos(a) + aside * math.sin(a)


class Stand:
    """What a magnet stands on: it rocks on its round foot, gives under a blow and slides. `world` tells where one of its
    points is on the canvas, for the things that come to it and leave it."""

    def __init__(self, t, tilt, squash, slide=None, up=None, cy=312, floor=482, lean=None):
        self.tilt, self.squash, self.slide, self.up, self.cy, self.floor = tilt, squash, slide or (lambda f: 0.0), up or (lambda f: 0.0), cy, floor
        self.foot = pose(t, "foot", None, (CX, floor), d=lambda f: (0, self.up(f)), squash=squash)
        self.root = t.null("root", self.foot, pivot=(CX, cy), d=B(lambda f: (self.slide(f), 0), 2), r=B(tilt, 2))

    def world(self, f, p):
        a, q = math.radians(self.tilt(f)), self.squash(f)
        x, y = p[0] - CX, p[1] - self.cy
        x, y = CX + self.slide(f) + x * math.cos(a) - y * math.sin(a), self.cy + x * math.sin(a) + y * math.cos(a)
        return CX + (x - CX) * (1 + q), self.floor + (y - self.floor) / (1 + q) + self.up(f)


def flying(t, name, parent, mat, s, ip, op, path, turn, size=None, step=2, w=8):
    """A cube on its way from frame ip to op: where it is, how it is turned, how large."""
    l = t.layer(name, parent, pivot=(0, 0), ip=ip, op=op, d=B(path, step, ip, op), r=B(turn, step, ip, op), s=B(lambda f: (100 * size(f),) * 2, step, ip, op) if size else (100, 100))
    cube(l, 0, 0, s, mat, w=w)
    return l


def sparks_at(t, parent, p, t0, colour, n=7, power=70, seed=1):
    """Small lights knocked out where two hard things meet."""
    burst(t, parent, p, n, t0, lambda g, i: g.fill(spark_path(17 if i % 2 else 12, 0.2), ("#ffffff", colour)[i % 2]), power=power, up=0.6, spread_=340, dur=22, fall=0.1, seed=seed, stagger=0.1)


@trophy("downloads_10", fit=(0.96, (256, 486)))
def downloads_10(t):
    """It shakes off its load, opens its arms for more, and staggers as three new cubes slam onto it."""
    slams = (67, 78, 89)
    tilt = keyed((0, 6), (7, 6), (17, -13), (25, 19), (33, -19), (42, 8), (51, -4), (slams[0], -2, "out"), (slams[0] + 6, 15), (slams[1], 12, "out"), (slams[1] + 7, -17), (slams[2], -13, "out"),
                 (slams[2] + 9, 16), (112, -13), (125, 13), (138, 0), (150, 9), (162, 4.5), (172, 6), (END, 6))
    squash = keyed((0, 0), (7, 0), (15, 0.05), (24, -0.04), (34, 0.03), (44, 0), (56, 0.07), (slams[0] - 2, -0.02, "out"), (slams[0] + 4, 0.09), (slams[1] - 1, 0.01, "out"), (slams[1] + 4, 0.11),
                   (slams[2] - 1, 0.02, "out"), (slams[2] + 4, 0.15), (slams[2] + 15, -0.03), (slams[2] + 27, 0.02), (slams[2] + 38, 0), (END, 0))
    bend = keyed((0, 0), (8, 0), (20, 7), (30, -7), (40, 3), (56, 26), (slams[0], 6, "out"), (slams[0] + 4, 18), (slams[1], 0, "out"), (slams[1] + 4, 20), (slams[2], 0, "out"), (slams[2] + 5, 14), (slams[2] + 15, -8),
                 (slams[2] + 25, 6), (slams[2] + 36, 0), (END, 0))
    pull = (lambda f: during(f, 44, 98, 14) * (0.75 + 0.25 * math.sin(f * 0.45)))
    g = ground(t, y=484, r=128)
    g.tr["d"] = B(lambda f: (-1.5 * tilt(f) + 9, 0), 4)
    st = Stand(t, tilt, squash, slide=lambda f: -1.5 * (tilt(f) - 6), cy=322)

    def dress(m, l):
        for s in (-1, 1):
            for y in (m.cy - 40, m.cy - 8):
                x, g = m.band(l, s, y)
                jewel(g, x, y, 9, "#0eeeeb", BRONZE)
    m = Magnet(t, BRONZE, enamel("#12b8bd"), st.root, "10", bend, pull, r=106, w=80, leg=98, cy=322, dress=dress)
    # The cubes: which arm, which floor of the pile, colour; when each is lost and when its follower lands.
    S = 37
    late = (lambda f, k: k * 1.5 * (tilt(max(0, f - 5)) - tilt(f)))

    def seat(f, s, level):
        return m.on_pole(f, s, 1.05 * S + 4 + level * 1.98 * S, late(f, 0.5 + level))

    def rest_turn(f, s, level):
        return m.pole(f, s)[2] + (0, -5)[level] + late(f, 0.25 * level)
    for i, (s, level, colour, lost, way, start) in enumerate(((1, 0, "#ff4f66", 26, (5.0, -3.4), (262, 58)), (-1, 0, "#2f8cff", 33, (-5.2, -3.6), (62, 88)), (1, 1, "#ffb52e", 24, (4.2, -3.0), (440, 60)))):
        mat, land = enamel(colour), slams[i]
        p0, r0 = st.world(lost, seat(lost, s, level)), rest_turn(lost, s, level) + tilt(lost)
        p1, r1 = st.world(land, seat(land, s, level)), rest_turn(land, s, level) + tilt(land)
        gone, comes = lost + 21, land - 23

        def off(f, p0=p0, way=way, lost=lost):
            q = f - lost
            return p0[0] + way[0] * q, p0[1] + way[1] * q + 0.30 * q * q

        def on(f, p1=p1, start=start, comes=comes, land=land):
            q = (f - comes) / (land - comes)
            e = q ** 2.6
            return lerp(start[0], p1[0], e) - 16 * math.sin(math.pi * q) * s, lerp(start[1], p1[1], e ** 1.15) - 12 * math.sin(math.pi * q)
        flying(t, "cube", st.root, mat, S, 0, lost, lambda f, s=s, k=level: seat(f, s, k), lambda f, s=s, k=level: rest_turn(f, s, k), step=3)
        flying(t, "cube lost", None, mat, S, lost, gone, off, lambda f, r0=r0, w=way, lost=lost: r0 + 9 * (f - lost) * (1 if w[0] > 0 else -1), lambda f, gone=gone: smooth((gone - f) / 12), 3)
        flying(t, "cube new", None, mat, S, comes, land, on, lambda f, r1=r1, land=land, s=s: r1 + s * 11 * (land - f), lambda f, comes=comes: smooth((f - comes) / 9))
        flying(t, "cube", st.root, mat, S, land, END, lambda f, s=s, k=level: seat(f, s, k), lambda f, s=s, k=level: rest_turn(f, s, k), step=3)
        hit = m.on_pole(land, s, level * 2 * S)
        sparks_at(t, st.root, hit, land, "#8ffcff", seed=i + 2)
    spark(t, 206, 336, 0, 34, dur=24, parent=st.root)
    spark(t, 372, 62, 136, 38, parent=None, dur=38)
    spark(t, 146, 250, 150, 34, parent=st.root, dur=30)


@trophy("downloads_100", fit=(0.96, (256, 486)))
def downloads_100(t):
    """Three cubes hover over it. Current climbs its coils till they glow, an arc leaps between the poles, the cubes are
    whirled round in the field and flung out; it kicks back, and catches them again one by one."""
    go, out, backs = 42, 92, (116, 127, 138)
    steel, copper = enamel("#2f62f0"), ("#7a2f0a", "#f7a160", "#ffd9b0", "#e07b34", "#a04a14")
    live = (lambda f: smooth((f - go) / 10) * (1 - smooth((f - out) / 6)))
    hum = (lambda f: live(f) * math.sin(f * 1.05))
    tilt = keyed((0, -6), (8, -6), (24, -1), (go, 0, "out"), (go + 6, 5), (go + 14, -3), (66, 2), (80, -3), (out, 1, "out"), (out + 8, -13), (out + 19, 9), (backs[0], -2, "out"), (backs[0] + 6, -10),
                 (backs[1], -5, "out"), (backs[1] + 6, 3), (backs[2], -3, "out"), (backs[2] + 6, -10), (154, -3), (166, -7), (175, -6), (END, -6))
    squash = keyed((0, 0), (8, 0), (go - 6, 0.06), (go, -0.05), (go + 9, 0.02), (out - 12, -0.04), (out, -0.06, "out"), (out + 6, 0.17), (out + 17, -0.05), (backs[0], 0.01, "out"), (backs[0] + 4, 0.06),
                   (backs[1], -0.01, "out"), (backs[1] + 4, 0.06), (backs[2], -0.01, "out"), (backs[2] + 4, 0.07), (152, -0.02), (162, 0), (END, 0))
    give = keyed((0, 0), (8, 0), (go - 8, -9), (go, -12, "out"), (go + 6, 9), (go + 16, -4), (out - 10, -10), (out, -13, "out"), (out + 7, 30), (out + 18, -9), (backs[0], 3, "out"), (backs[0] + 5, 11),
                 (backs[1], 0, "out"), (backs[1] + 5, 11), (backs[2], 0, "out"), (backs[2] + 5, 12), (152, -4), (163, 0), (END, 0))
    shadow_of(t, 484, 128)
    st = Stand(t, lambda f: tilt(f) + 0.7 * hum(f), squash, slide=lambda f: -1.2 * (tilt(f) + 6), cy=318)

    def dress(m, l):
        """Copper wound round the arms; the current lights the turns from the bend up, faster and faster."""
        for s in (-1, 1):
            for i in range(5):
                y = m.cy + 26 - 24 * i
                x, g = m.band(l, s, y)
                p = rrect(x - 49, y - 10.5, 98, 21, 10).rot(-4 * s, (x, y))
                g.stroke(p, copper[0], 9)
                g.fill(p, lin((x - 49, y), (x + 49, y), *copper[1:]))
                g.stroke(poly((x - 34, y - 3 + 2 * s), (x + 8, y - 3 - s), closed=False), "#fff1de", 3.6, o=90)

                def lights(f, i=i):
                    runs = sum(math.sin(math.pi * clamp((f - a - i * q) / (3 * q + 5))) for a, q in ((9, 4.5), (22, 3), (32, 2)))
                    return 100 * min(1.0, runs + live(f) * (0.62 + 0.38 * math.sin(f * 0.8 - i * 1.2)))
                g.fill(p, lin((x - 49, y), (x + 49, y), "#ffe27a", "#ffffff", "#fff3b8", "#ffc23d"), o=B(lights, 2))

    # ---- the wheel of cubes over the poles: it drifts, winds up, and lets go
    hub, drift, power = (CX, 98), 0.7, 0.0205

    def turn(f):
        return drift * f + power / 2.5 * max(0, f - 14) ** 2.5
    wide = keyed((0, 47), (20, 47), (go, 43), (60, 48), (out, 52), (out + 10, 52), (END, 52))
    bob = (lambda f: 4 * math.sin(TAU * 2 * f / END))
    items = (("#ff9d2e", (74, 214), 1.12), ("#2fc98a", (440, 176), 1.12), ("#ff5a8a", (250, 262), 1.75))
    S = 29
    first = 210
    plan = []

    def slot(f, i, home=False):
        a = math.radians(first + 120 * i + (drift * (f - END) if home else turn(f)))
        r = 47 if home else wide(f)
        return hub[0] + r * math.cos(a), hub[1] + r * math.sin(a) + bob(f)
    for i, (_, aim, _k) in enumerate(items):
        # It lets each cube go when that one flies toward its own side.
        def miss(f):
            (x0, y0), (x1, y1) = slot(f, i), slot(f + 0.5, i)
            return abs((math.atan2(y1 - y0, x1 - x0) - math.atan2(aim[1] - y0, aim[0] - x0) + math.pi) % TAU - math.pi)
        plan.append(min(range(out - 7, out + 8), key=miss))

    # Light in the middle of the field.
    field = t.layer("field", st.root, pivot=hub, s=B(lambda f: (100 * (0.35 + 0.65 * live(f)) + 4 * hum(f),) * 2, 2), o=B(lambda f: 100 * smooth((f - 26) / 18) * (1 - smooth((f - out) / 12)), 3))
    glow(field, hub, 130, "#59b4ff", 0.8)
    m = Magnet(t, SILVER, steel, st.root, "100", give, lambda f: max(live(f), 0.8 * during(f, 20, go + 4, 14)), r=108, w=82, leg=122, cy=318, dress=dress, plaque="#263d96", light=((112, 140), (146, 176)))

    # ---- the cubes
    for i, (colour, aim, k) in enumerate(items):
        off, on = plan[i], backs[i]

        def path(f, i=i, aim=aim, off=off, on=on):
            if f <= off:
                return slot(f, i)
            if f >= on:
                return slot(f, i, True)
            p0, p1 = slot(off, i), slot(on, i, True)
            q = 1 - (1 - clamp((f - off) / 17)) ** 2.6
            e = clamp((f - on + 15) / 15) ** 2.4
            x, y = lerp(p0[0], aim[0], q), lerp(p0[1], aim[1], q) + 0.5 * max(0, f - off - 12)
            return lerp(x, p1[0], e), lerp(y, p1[1], e)

        def own(f, i=i, off=off, on=on):
            """Its own turning: with the wheel, then tumbling, then it comes round to where it began."""
            w0 = turn(off) - turn(0)
            if f <= off:
                return turn(f) - turn(0)
            full = 360 * (math.floor(w0 / 360) + 1)
            return lerp(w0, full, 1 - (1 - clamp((f - off) / (on + 8 - off))) ** 1.8)

        def size(f, k=k, off=off, on=on):
            z = smooth((f - off) / 15) * (1 - clamp((f - on + 15) / 15) ** 2)
            return lerp(1, k, z) + 0.16 * settle(f, on, 1, 12, 0.16) * calm(f)
        l = t.layer("cube", st.root, pivot=(0, 0), d=B(path, 2), r=B(own, 2), s=B(lambda f, size=size: (100 * size(f),) * 2, 2))
        cube(l, 0, 0, S, enamel(colour), w=8)
        sparks_at(t, st.root, slot(on, i, True), on, "#8be9ff", n=6, power=66, seed=i + 5)

    # ---- the arc: it leaps, writhes and dies when the cubes are gone
    rnd = random.Random(7)
    a = go
    while a < out:
        b = min(a + rnd.choice((4, 5, 6)), out)
        l = t.layer("arc", st.root, ip=a, op=b)
        (x0, y0), (x1, y1) = m.on_pole(a, -1, -4, 22), m.on_pole(a, 1, -4, -22)
        n = 7
        high = rnd.uniform(-20, 16)
        pts = [(lerp(x0, x1, j / n) + (0 if j in (0, n) else rnd.uniform(-8, 8)), lerp(y0, y1, j / n) - high * math.sin(math.pi * j / n) + (0 if j in (0, n) else rnd.uniform(9, 26) * (1 if j % 2 else -1))) for j in range(n + 1)]
        z = poly(*pts, closed=False)
        k = rnd.choice((2, 3, 4, 5))
        way = 1 if k % 2 else -1
        fork = poly(pts[k], (pts[k][0] + rnd.uniform(-14, 14), pts[k][1] + 24 * way), (pts[k][0] + rnd.uniform(-30, 30), pts[k][1] + 44 * way), closed=False)
        l.stroke(fork, "#1f4fe0", 15)
        l.stroke(z, "#1f4fe0", 21)
        l.stroke(fork, "#a8e8ff", 7)
        l.stroke(z, "#7fdcff", 13)
        l.stroke(z, "#ffffff", 7)
        for x, y in (pts[0], pts[-1]):
            glow(l, (x, y), 34, "#c9f4ff", 0.9)
        a = b
    burst(t, st.root, hub, 8, out, lambda g, i: g.fill(spark_path(26 if i % 2 else 17, 0.2), ("#ffffff", "#8be9ff")[i % 2]), power=92, up=0.7, spread_=350, dur=24, fall=0.3, seed=4, stagger=0.15)
    spark(t, 152, 372, 2, 38, dur=30, parent=st.root)
    spark(t, 366, 332, 150, 34, dur=30, parent=st.root)


@trophy("down_100g")
def barrel(t):
    """Full to the brim, it tips over and rolls round on its rim like a coin coming to rest; one gem falls out and jumps back in."""
    YB, RB, CP, SP = 444, 128, math.cos(math.radians(14.5)), math.sin(math.radians(14.5))
    over, home = 42, 124                    # it stands on its left edge; the lost gem is back
    prof = [(134, 298), (158, 226), (166, 152), (156, 74), (RB, 0)]     # (radius, height), from the brim down

    # ---- how its axis stands: sideways, and to the eye; the wobble goes round faster as it sinks
    first = keyed((0, 0), (6, 0), (20, 0.17), (38, -0.60), (over, -0.56), (END, -0.56))
    much = keyed((0, 0.56), (over, 0.56), (62, 0.44), (95, 0.28), (116, 0.17), (134, 0.055), (148, 0), (END, 0))

    def axis(f):
        """(turn on the picture, how long the axis looks, how round the brim looks, how far it is tipped)"""
        if f < over:
            ax, az = first(f), 0.0
        else:
            a = math.radians(180 - 820 * min((f - over) / 96, 1.2) ** 1.5)
            ax, az = much(f) * math.cos(a), much(f) * math.sin(a)
            az *= 0.92 if az > 0 else 0.42
        n = math.sqrt(ax * ax + az * az + 1)
        x, up, k = ax / n, (CP - az * SP) / n, (SP + az * CP) / n
        return math.degrees(math.atan2(x, up)), math.hypot(x, up) / CP, k, math.hypot(ax, az) / n
    far = {f: axis(f) for f in range(-12, END + 1)}
    tip = (lambda f: far[max(-12, min(END, round(f)))])
    lift = (lambda f: -RB * tip(f)[3] * CP)
    # Its middle stays where it is, so the foot swings out as the head goes over.
    slide = (lambda f: -96 * math.sin(math.radians(tip(f)[0])))
    yaw = keyed((0, 0), (22, 0), (over, -24, "io"), (90, 170), (136, 352), (150, 360), (END, 360))

    def at(f, h):
        return YB - h * tip(f)[1]

    thump = keyed((0, 0), (6, 0), (18, 0.03), (32, -0.03), (over, 0.035), (56, 0), (home, 0, "out"), (home + 5, 0.075), (home + 14, -0.03), (home + 24, 0.012), (home + 34, 0), (END, 0))
    g = ground(t, y=456, r=172, o=42)
    g.tr["d"] = B(lambda f: (slide(f) + 190 * math.sin(math.radians(tip(f)[0])), 0), 4)
    g.tr["s"] = B(lambda f: (100 - 70 * tip(f)[3], 16 - 9 * tip(f)[3]), 4)
    root = pose(t, "root", None, (CX, 474), squash=thump)
    tilt = t.null("tilt", root, pivot=(CX, YB), d=B(lambda f: (slide(f), lift(f)), 2), r=B(lambda f: tip(f)[0], 2))

    wood = Mat(["#6b3410", "#8a4c1c", "#5a2a0c"], ["#f3c084", "#cf8a48", "#99571f"], "#ffe6bd", "#5a2a0c")
    ring_ = (lambda f, h, r, a0, a1, n=3: arc(CX, at(f, h), r, r * tip(f)[2], a0, a1, n))
    step = 3

    # ---- the mouth and what lies in it
    back = t.layer("mouth", tilt)
    e = Morph(lambda f: ell(CX, at(f, 298), 134, 134 * tip(f)[2]), step)
    back.stroke(e, wood.dark, 15)
    back.fill(e, lin((130, 120), (380, 190), "#2c1405", "#4b270c", "#7a4a1e"))
    mats = {"blue": BLUE, "green": enamel("#34c77b"), "gold": enamel("#ffb52e"), "red": enamel("#ff4f66"), "violet": enamel("#9a6bff"), "cyan": enamel("#25c9e6")}

    def seat(f, u, v, w, i=0):
        """Where a gem lies: across the brim, to the eye, above it. Each is late after the barrel, and hops."""
        late = tip(f - 5)
        rock = 26 * math.sin(math.radians(late[0] - tip(f)[0]) * 3)
        jolt = abs(math.sin((f - over) * 0.17 + i * 1.7)) * 42 * tip(f)[3] * smooth((f - 34) / 14) + 20 * abs(math.sin((f - home) * 0.16)) * math.exp(-0.07 * (f - home)) * (f > home) * (0.6 + 0.2 * (i % 3)) * calm(f)
        return CX + u + rock, at(f, 298) + v * tip(f)[2] - w * tip(f)[1] - jolt

    def stock(name, u, v, w, s, r, i):
        x0, y0 = seat(0, u, v, w, i)
        l = t.layer("stock", tilt, pivot=(x0, y0), d=B(lambda f: tuple(a - b for a, b in zip(seat(f, u, v, w, i), (x0, y0))), 3),
                    r=B(lambda f: r + 70 * math.radians(tip(f - 5)[0] - tip(f)[0]) * (1 if i % 2 else -1) * 0.8, 4))
        cube(l, x0, y0, s, mats[name], w=8)
    # Three more lie deeper: they show when it leans to the eye.
    for name, c in (("under gold", "#c97a12"), ("under blue", "#2160bd"), ("under violet", "#6a40c0")):
        mats[name] = enamel(c)
    for i, a in enumerate((("under violet", 6, -84, -14, 32, 6), ("under gold", -4, 2, -20, 36, -8), ("cyan", -84, -30, -4, 32, -16), ("red", 84, -34, -4, 32, 16),
                           ("green", 50, -62, 14, 36, 12), ("blue", -50, -58, 16, 37, -10), ("under blue", 0, 74, -20, 34, 10))):
        stock(*a, i)

    # The top one leaves over the left edge, bounces on the floor, thinks it over and jumps home.
    leave, floor, spring = 33, 60, 97
    top = (4, -14, 46)
    x0, y0 = seat(0, *top, 5)

    def world(f, p):
        a = math.radians(tip(f)[0])
        x, y = p[0] - CX, p[1] - YB
        return CX + slide(f) + x * math.cos(a) - y * math.sin(a), YB + lift(f) + x * math.sin(a) + y * math.cos(a)
    spot = (64, 448)
    a_, b_ = world(leave, seat(leave, *top, 5)), world(home, seat(home, *top, 5))

    def arcs(p, q, f0, f1, high):
        """Thrown from p at f0 so that it is at q at f1, `high` above p at the top."""
        up = math.sqrt(high) / (math.sqrt(high) + math.sqrt(high + q[1] - p[1])) * (f1 - f0)
        return lambda f: (lerp(p[0], q[0], (f - f0) / (f1 - f0)), p[1] - high * (1 - ((f - f0) / up - 1) ** 2))
    away, back_ = arcs(a_, spot, leave, floor, 16), arcs(spot, b_, spring, home, spot[1] - 52)

    def fly(f):
        if f <= floor:
            return away(f)
        if f < spring:
            q, r = (f - floor) / 13, (f - floor - 13) / 8
            return spot[0], spot[1] - (4 * 34 * q * (1 - q) if q < 1 else 4 * 8 * r * (1 - r) if r < 1 else 0)
        return back_(f)
    roll = keyed((0, 0), (leave, tip(leave)[0], "in"), (floor, -340), (floor + 20, -360), (spring, -360, "lin"), (home, 0), (END, 0))
    flat = keyed((0, 0), (leave + 4, 0), (floor - 4, -0.12), (floor + 1, 0.2), (floor + 7, -0.06), (floor + 14, 0.12), (floor + 22, 0), (spring - 12, 0), (spring - 3, 0.3, "out"), (spring + 5, -0.2), (home - 4, -0.05), (home, 0), (END, 0))
    out0, out1 = leave + 6, home - 9        # between these it is before the barrel, not in it

    def loose(name, ip, op, parent, path, turn):
        l = t.layer(name, parent, pivot=(0, 0), ip=ip, op=op, d=B(path, 2, ip, op), r=B(turn, 2, ip, op),
                    s=B(lambda f: (100 * (1 + flat(f)), 100 / (1 + flat(f))), 2, ip, op))
        cube(l, 0, 0, 39, mats["gold"], w=8)
    loose("top gem", 0, leave, tilt, lambda f: seat(f, *top, 5), lambda f: 4)
    loose("top gem", leave, out0, root, fly, lambda f: 4 + roll(f))
    loose("top gem", out1, home, root, fly, lambda f: 4 + roll(f))
    loose("top gem", home, END, tilt, lambda f: seat(f, *top, 5), lambda f: 4)
    for i, a in enumerate((("violet", -48, 34, 8, 34, 12), ("red", 44, 38, 8, 35, -12))):
        stock(*a, 6 + i)

    # ---- its side
    side = t.layer("barrel", tilt)

    def shell(f):
        right = spline(*[(CX + r, at(f, h), *(() if 0 < i < 4 else (0,))) for i, (r, h) in enumerate(prof)], closed=False)
        return join(right, ring_(f, 0, RB, 0, 180), right.mirror(CX), ring_(f, 298, 134, 180, 0))
    shape = Morph(shell, step)
    side.stroke(shape, wood.dark, 15)
    side.fill(shape, lin((92, 300), (420, 316), "#8b4c1a", "#d08f4c", "#f2bf82", "#dc9b58", "#b8733a", "#8d4f20", "#6b3611"))
    N = 9
    for i in range(N):
        def stave(f, a0=360 * (i + 0.5) / N):
            a = math.radians(a0 + yaw(f))
            return spline(*[(CX + r * math.sin(a), at(f, h) + r * tip(f)[2] * math.cos(a)) for r, h in prof[::2]], closed=False)
        show = B(lambda f, a0=360 * (i + 0.5) / N: 80 * clamp(math.cos(math.radians(a0 + yaw(f))) * 5), 2)
        side.stroke(Morph(stave, 4), "#6b3611", 5, o=show)
    side.fill(shape, lin((CX, 150), (CX, 476), (0, "#fff0d0", 0.25), (0.4, "#000000", 0), (1, "#3a1604", 0.6)))

    def ride(a0, h, r):
        """A group on the round of the side."""
        a = (lambda f: math.radians(a0 + yaw(f)))
        y = at(0, h) + r * SP
        return y, side.group(pivot=(CX, y), d=B(lambda f: (r * math.sin(a(f)), at(f, h) + r * tip(f)[2] * math.cos(a(f)) - y), 3),
                             s=B(lambda f: (100 * max(math.cos(a(f)), 0.02), 100 * min(1.0, tip(f)[1])), 3), o=B(lambda f: 100 if math.cos(a(f)) > 0.04 else 0, 1))
    # The mark of the house, painted on: an arrow down between two sprigs. There is one on its back too.
    for a0 in (0, 180):
        for s in (-1, 0, 1):
            y, h = ride(a0 + 23 * s, 150, 164)
            sign = [leaf(CX + s * (n * 9 - 14), y + 26 - n * 25, s * (66 - n * 12), 33, 14) for n in range(3)] if s else arrow_down(CX, y - 4, 0.56, 7)
            h.stroke(sign, "#6b3410", 11)
            h.fill(sign, lin((CX, y - 56), (CX, y + 44), "#fffdf0", "#ffe9bf", "#f3c480"))
    for h0, h1, r0, r1 in ((262, 226, 150, 160), (76, 40, 158, 146)):
        def hoop(f, h0=h0, h1=h1, r0=r0, r1=r1):
            return join(ring_(f, h0, r0, 0, 180), ring_(f, h1, r1, 180, 0))
        m = Morph(hoop, step)
        side.stroke(m, BRONZE.dark, 13)
        side.fill(m, lin((96, 0), (416, 30), *round_bands(BRONZE)))
        side.stroke(Morph(lambda f, h0=h0, r0=r0: ring_(f, h0 - 7, r0, 16, 164), step), BRONZE.hi, 3.6, o=85)
        for i in range(6):
            y, h = ride(60 * i + 30, (h0 + h1) / 2, (r0 + r1) / 2)
            h.fill(ell(CX, y, 7), BRONZE.dark)
            h.fill(ell(CX - 1, y - 1.5, 4), BRONZE.hi)
    rim = Morph(lambda f: ring_(f, 298, 134, 0, 180, 4), step)
    side.stroke(rim, wood.dark, 23)
    side.stroke(rim, lin((122, 190), (390, 196), "#b87335", "#f6cd92", "#ffe6bb", "#dc9b58", "#8d4f20"), 10)
    for a, b in ((2, 26), (138, 172)):
        shine(side, shape, (90, 150, 422, 480), a, b, 0.45)
    dust(t, None, 188, 454, 36, 0.8, side=-1, dur=24)
    loose("top gem", out0, out1, root, fly, lambda f: 4 + roll(f))
    spark(t, 262, 74, 0, 40, dur=26, parent=root)
    spark(t, 150, 246, 140, 32, parent=root, dur=38)
    spark(t, 330, 122, 148, 38, parent=root, dur=32)


@trophy("down_1t", fit=(0.94, (246, 480)))
def chest(t):
    """The lid slams; something knocks from inside, light comes through the crack, and it is thrown open in a shower of gold."""
    W_, D_, H_, UP_ = 158, 100, 154, 98                  # half as wide, half as deep, how high, how high the lid is vaulted
    V = View(-25, 17, c=(246, 262), k=1.03, far=1700)
    wood = Mat(["#5b2415", "#7a3420", "#4a1a10"], ["#d98a58", "#b05f37", "#7d3b21"], "#ffd9ad", "#4a1a10")
    slam, out = 33, 75          # multiples of 3, like the steps of the lid

    # ---- the lid: 0 is shut, 112 stands open. Knocks lift it a little, each one harder.
    knocks = ((45, 7), (54, 9.5), (63, 12.5))
    swing = keyed((0, 112), (6, 112), (20, 124, "in"), (slam, 0, "out"), (slam + 4, 9, "in"), (slam + 8, 0), (out, 0, "out"), (out + 9, 141), (out + 21, 101), (out + 33, 117), (out + 45, 110), (out + 57, 112), (END, 112))

    def theta(f):
        return swing(f) + sum(a * math.sin(math.pi * clamp((f - b) / 9)) for b, a in knocks)
    boil = (lambda f: smooth((f - 40) / 26) * (1 if f < out else 0))
    squash = keyed((0, 0), (8, 0), (20, -0.035), (slam, -0.01, "out"), (slam + 4, 0.11), (slam + 12, -0.04), (slam + 19, 0), (out - 9, 0.02), (out - 1, 0.14, "out"), (out + 7, -0.08), (out + 20, 0.10), (out + 32, -0.04),
                   (out + 44, 0.015), (out + 54, 0), (END, 0))
    up = keyed((0, 0), (out, 0, "out"), (out + 9, -13, "in"), (out + 19, 0), (END, 0))
    hits = (lambda f: sum(math.sin(math.pi * clamp((f - b) / 9)) * (-6 if i % 2 else 6) for i, (b, _) in enumerate(knocks)))
    lean = (lambda f: 0.012 * hits(f) + 0.018 * math.sin(f * 0.72) * boil(f) + 0.035 * settle(f, out + 19, 1, 26, 0.06) * calm(f) - 0.05 * during(f, 10, slam + 2, 9))
    shadow_of(t, 454, 200, cx=246, height=up, wide=squash)
    for s in (-1, 1):
        dust(t, None, 246 + s * 128, 448, slam + 1, 0.85, side=s, dur=22)
        dust(t, None, 246 + s * 128, 448, out + 19, 0.85, side=s, dur=24)
    root = pose(t, "root", None, (246, 470), d=lambda f: (0, up(f) - 0.7 * abs(hits(f))), lean=lean, squash=squash)
    halo(t, (258, 204), 214, "#ffd24a", 0.62, lambda f: clamp(theta(f) / 112) + 0.35 * during(f, out + 2, out + 40, 10), root)

    # ---- the lid in space
    LW = W_ + 5

    def prof(s):
        """Round the lid, from its front edge (0) over the top to the hinge (1): (z, y) and which way it faces."""
        if s < 0.14:
            return (D_ + 3, -24 * s / 0.14), (1.0, 0.0)
        if s > 0.86:
            return (-D_, -24 * (1 - s) / 0.14), (-1.0, 0.0)
        q = math.pi * (s - 0.14) / 0.72
        return ((D_ + 1.5) * math.cos(q) + 1.5, -24 - (UP_ - 24) * math.sin(q)), (math.cos(q) / D_, -math.sin(q) / (UP_ - 24))

    def turned_(z, y, a):
        c, s = math.cos(a), math.sin(a)
        return z * c + y * s, -z * s + y * c

    def on(f, x, s, k=1.0):
        """A point of the lid at frame f; k < 1: that much nearer to its axis."""
        (z, y), _ = prof(s)
        z, y = turned_(z * k + D_, y * k, math.radians(theta(f)))
        return V.at(x, y, z - D_)

    def seen(f, s):
        (nz, ny) = turned_(*prof(s)[1], math.radians(theta(f)))
        return V.turn(0, ny, nz)[2] > 0

    def edge_(f):
        """How far round the outside is seen."""
        if not seen(f, 0):
            return 0.0
        lo, hi = 0.0, 1.0
        for _ in range(12):
            m = (lo + hi) / 2
            lo, hi = (m, hi) if seen(f, m) else (lo, m)
        return lo

    def skin(x0, x1, s0=0.0, s1=1.0, n=5):
        def at(f):
            e = edge_(f)
            ss = [lerp(min(s0, e), min(s1, e), i / (n - 1)) for i in range(n)]
            a, b = [on(f, x0, s) for s in ss], [on(f, x1, s) for s in reversed(ss)]
            return spline((*a[0], 0), *a[1:-1], (*a[-1], 0), (*b[0], 0), *b[1:-1], (*b[-1], 0))
        return Morph(at, 3)
    outside = B(lambda f: 100 if seen(f, 0) else 0, 1)
    inside = B(lambda f: 100 if theta(f) > 17 else 0, 1)
    shut_box = (52, 120, 430, 330)

    behind = t.layer("hold", root)
    rim = [V.at(*p) for p in ((-W_, 0, D_), (W_, 0, D_), (W_, 0, -D_), (-W_, 0, -D_))]
    behind.stroke(poly(*rim), SILVER.dark, 17)
    behind.fill(poly(*rim), lin((150, 220), (330, 320), "#2a0d08", "#5a1f12", "#a8541a"))
    # The light in the crack, between the walls and the lid's edge.
    crack = Morph(lambda f: poly(rim[0], on(f, -LW, 0), on(f, LW, 0), rim[2], rim[1]), 2)
    behind.fill(crack, lin((60, 280), (430, 280), "#fff6c0", "#ffe36a", "#ffc02e"), o=B(lambda f: 100 if f > slam and theta(f) < 24 else 0, 1))

    lid = t.layer("lid", root)
    cap_pts = [0, 0.14, 0.26, 0.38, 0.5, 0.62, 0.74, 0.86, 1]

    def cap(x, k=1.0):
        return Morph(lambda f: spline(*[(*on(f, x, s, k), *((0,) if s in (0, 1) else ())) for s in cap_pts], k=0.46), 3)
    shell, far_end = skin(-LW, LW, n=6), cap(LW)
    mouth_ = Morph(lambda f: poly(on(f, -LW, 0), on(f, LW, 0), on(f, LW, 1), on(f, -LW, 1)), 3)
    lid.group(o=outside).stroke(shell, SILVER.dark, 17)
    lid.stroke([far_end, mouth_], SILVER.dark, 17)
    o = lid.group(o=outside)
    o.fill(shell, lin(B(lambda f: on(f, 0, edge_(f)), 3), B(lambda f: on(f, 0, 0), 3), "#b9683c", "#efad78", "#d68750", "#ad5c34", "#8a4527"))
    for s in (0.27, 0.40, 0.53):
        o.stroke(Morph(lambda f, s=s: poly(on(f, -LW, min(s, edge_(f))), on(f, LW, min(s, edge_(f))), closed=False), 3), wood.dark, 5, o=B(lambda f, s=s: 85 * smooth((edge_(f) - s) / 0.05), 3))
    for x0, x1 in ((-LW, -LW + 34), (LW - 34, LW)):
        band = skin(x0, x1, 0.0, 1.0)
        o.stroke(band, SILVER.dark, 9)
        o.fill(band, lin(B(lambda f, x=x0: on(f, x, edge_(f)), 3), B(lambda f, x=x1: on(f, x, 0), 3), "#c9d8ee", "#ffffff", "#dfeafa", "#9fb3d4", "#7f93b8"))
    skirt = skin(-LW, LW, 0.0, 0.14, 2)
    o.stroke(skirt, SILVER.dark, 9)
    o.fill(skirt, lin((60, 250), (380, 330), *SILVER.fill[:6]))
    o.stroke(Morph(lambda f: poly(on(f, -LW + 6, min(0.115, edge_(f))), on(f, LW - 6, min(0.115, edge_(f))), closed=False), 3), "#ffffff", 3, o=80)
    for x in (-LW + 17, -70, 70, LW - 17):
        rv = o.group(d=B(lambda f, x=x: on(f, x, 0.07), 3))
        rv.fill(ell(0, 0, 6.5), SILVER.dark)
        rv.fill(ell(-1.2, -1.5, 3.8), "#ffffff")
    # Its near end, wood in a rim of metal.
    mid = B(lambda f: tuple(a - b for a, b in zip(on(f, LW, 0.5, 0.5), (-34, -44))), 3)
    lid.fill(far_end, lin(mid, mid.map(lambda p: (p[0] - 68, p[1] - 88)), "#4c1d11", "#7b3c22", "#a35a35"))
    hoop = Morph(lambda f: spline(*[on(f, LW, s, 0.92) for s in cap_pts], closed=False, k=0.46), 3)
    lid.stroke(hoop, SILVER.dark, 21)
    lid.stroke(hoop, lin((390, 140), (470, 260), "#e8f0fb", "#a9bbd8", "#c9d6ea", "#7487ab"), 13)

    # What the open lid shows: red velvet, and the far end of the vault.
    velvet = t.layer("velvet", root, o=inside).clip(mouth_)
    velvet.fill(mouth_, lin(B(lambda f: on(f, 0, 0), 3), B(lambda f: on(f, 0, 1), 3), "#a81736", "#7c0c28", "#c4442f"))
    velvet.fill(cap(-LW), "#d8324a", o=60)
    for s in (0.32, 0.5, 0.68):
        velvet.stroke(Morph(lambda f, s=s: poly(on(f, -LW, s), on(f, LW, s), closed=False), 3), "#5c0820", 5, o=55)
    frame = t.layer("frame", root, o=inside)
    frame.stroke(mouth_, SILVER.dark, 23)
    frame.stroke(mouth_, lin((160, 40), (460, 240), *SILVER.fill[:6]), 13)
    frame.stroke(mouth_, "#ffffff", 2.6, o=70)

    # ---- the hoard: it sinks under the falling lid and swells when it is let out
    full = (lambda f: clamp(math.sin(math.radians(clamp(theta(f), 0, 100))) * 1.05) ** 0.8 * (1 + 0.13 * during(f, out + 4, out + 30, 9) + 0.04 * settle(f, out + 26, 1, 20, 0.07) * calm(f)))
    pile = t.layer("pile", root, pivot=(246, 300), s=B(lambda f: (100, 100 * max(full(f), 0.05)), 2), o=inside)
    heap = spline((66, 300, 0), (96, 252), (148, 222), (200, 206), (252, 200), (306, 206), (356, 226), (404, 246), (430, 268, 0), (366, 330, 0))
    pile.stroke(heap, GOLD.dark, 13)
    pile.fill(heap, lin((120, 190), (380, 320), *GOLD.fill))
    for i, (x, y) in enumerate(((118, 254), (160, 234), (212, 220), (330, 226), (376, 246), (406, 262), (136, 272), (188, 256), (240, 246), (292, 250), (344, 262), (386, 282), (100, 278), (222, 278), (276, 282), (330, 296))):
        a = (-14, 12, -6, 18)[i % 4]
        c = ell(x, y, 21, 12.5, a)
        pile.stroke(c, GOLD.dark, 7)
        pile.fill(c, lin((x - 18, y - 10), (x + 18, y + 10), *GOLD.fill[:6]))
        pile.stroke(ell(x, y, 12.5, 6.8, a), GOLD.line[1], 2.4)
    gems = (("#2f8cff", 172, 212, 30, -14), ("#ff4d63", 318, 208, 31, 12), ("#34c77b", 246, 184, 35, 3), ("#9a6bff", 380, 238, 25, 18), ("#25c9e6", 114, 246, 24, -18))
    for c, x, y, s, r in gems:
        cube(pile.group(pivot=(x, y), r=r), x, y, s, enamel(c), w=8)

    # ---- what flies: gold and gems, up out of it and back in or down behind
    mats = [enamel(c) for c, *_ in gems]

    def treasure(g, i):
        if i % 3 == 1:
            cube(g, 0, 0, 25, mats[(i // 3) % 5], w=7)
        else:
            coins(19)(g, i)
    toss(t, root, ((200, 250, -140, 176, 1.0, 380), (230, 240, -64, 192, 1.05, -260), (262, 240, 24, 186, 1.0, 420), (292, 250, 96, 190, 1.0, -340), (318, 250, 128, 150, 1.05, 280),
                   (180, 250, -108, 120, 0.95, -400), (246, 240, 60, 128, 0.9, 300), (210, 250, -30, 148, 1.0, -300), (300, 250, 40, 104, 1.0, 260), (340, 260, 92, 104, 0.95, -300)),
         out + 1, treasure, floor=300, stagger=0.8)

    # ---- the box
    def wall(x, y, z):
        k = 1 - 0.07 * y / H_
        return V.at(x * k, y, z * k)

    def face(x0, y0, x1, y1):
        return poly(wall(x0, y0, D_), wall(x1, y0, D_), wall(x1, y1, D_), wall(x0, y1, D_), r=2)

    def end(z0, y0, z1, y1):
        return poly(wall(W_, y0, z0), wall(W_, y0, z1), wall(W_, y1, z1), wall(W_, y1, z0), r=2)
    front = t.layer("chest", root)
    a, b = face(-W_, 0, W_, H_), end(D_, 0, -D_, H_)
    front.stroke([a, b], SILVER.dark, 17)
    front.fill(a, lin((60, 280), (330, 470), "#dd9160", "#b96a40", "#8a4427"))
    front.fill(b, lin((350, 320), (430, 420), "#7d3f26", "#5b2817", "#431a0f"))
    for y in (62, 96):
        front.stroke(poly(wall(-W_, y, D_), wall(W_, y, D_), closed=False), "#6b2d1a", 5, o=85)
        front.stroke(poly(wall(W_, y, D_), wall(W_, y, -D_), closed=False), "#3a140b", 5, o=85)
    steel, shade = SILVER, Mat(SILVER.line, ["#a9bad6", "#dfe9f7", "#8ea1c2", "#c2d0e6", "#7487ab"], "#f2f7ff", SILVER.lo)

    def plate(p, mat):
        front.stroke(p, SILVER.dark, 13)
        body(front, p, mat, w=4, edge=4, ang=30)
    for z0, z1 in ((D_, D_ - 34), (-D_ + 34, -D_)):
        plate(end(z0, 20, z1, H_ - 8), shade)
    for x0, x1 in ((-W_, -W_ + 34), (W_ - 34, W_)):
        plate(face(x0, 20, x1, H_ - 8), steel)
    plate(end(D_, H_ - 30, -D_, H_), shade)
    plate(face(-W_, H_ - 30, W_, H_), steel)
    plate(end(D_ + 5, -2, -D_, 28), shade)
    plate(face(-W_ - 5, -2, W_ + 5, 28), steel)
    for x, y in ((-W_ + 17, 14), (W_ - 17, 14), (-W_ + 17, 58), (W_ - 17, 58), (-W_ + 17, 98), (W_ - 17, 98), (-W_ + 17, H_ - 15), (W_ - 17, H_ - 15), (-80, H_ - 15), (80, H_ - 15), (-80, 14), (80, 14)):
        x, y = wall(x, y, D_)
        front.fill(ell(x, y, 6.5), SILVER.dark)
        front.fill(ell(x - 1.2, y - 1.6, 3.8), "#ffffff")
    for x in (-82, 82):
        x, y = wall(x, 78, D_)
        jewel(front, x, y, 17, "#23e5cf")
    # The lock hangs from the rim; its tongue goes up with the lid.
    lx, ly = V.at(0, 24, D_ + 4)
    lock = poly((lx - 34, ly - 32), (lx + 34, ly - 21), (lx + 34, ly + 34), (lx, ly + 58), (lx - 34, ly + 26), r=10)
    front.stroke(lock, GOLD.dark, 15)
    body(front, lock, GOLD, w=5, edge=5)
    hole = [ell(lx, ly + 2, 10), poly((lx - 5, ly + 4), (lx + 5, ly + 4), (lx + 8, ly + 30), (lx - 8, ly + 28), r=2)]
    front.fill(hole, GOLD.dark)
    front.fill(hole, "#fff6c0", o=B(lambda f: 100 * boil(f), 3))
    tongue = front.group(d=B(lambda f: tuple(p - q for p, q in zip(on(f, 0, 0), on(slam + 8, 0, 0))), 3), o=B(lambda f: 100 if slam <= f <= out else 0, 1))
    tx, ty = on(slam + 8, 0, 0)
    tg = poly((tx - 19, ty - 27), (tx + 19, ty - 21), (tx + 17, ty + 22), (tx, ty + 32), (tx - 17, ty + 17), r=7)
    tongue.stroke(tg, GOLD.dark, 13)
    body(tongue, tg, GOLD, w=4, edge=4)
    for p, q in ((0, 30), (128, 166)):
        shine(front, a, a.bbox(), p, q, 0.5)

    # The light that gets out before the lid does.
    leak = t.layer("leak", root, o=B(lambda f: 100 * clamp(theta(f) / 7) * (1 if slam + 8 < f < out + 4 else 0), 2))
    for x in (-110, 0, 110):
        x, y = V.at(x, -4, D_)
        glow(leak, (x, y), 74, "#ffe27a", 0.62)
    for b, _ in knocks:
        for i, x in enumerate((-126, -30, 72, 140)):
            x, y = V.at(x, -6, D_)
            mote(t, [(x, y), (x - 16 + 11 * i, y - 34), (x - 26 + 17 * i, y - 40)], b + 2 + i % 2, b + 18 + i % 3, 6, ("#ffe27a", "#ffffff")[i % 2], parent=root)
    toss(t, root, ((120, 268, -72, 118, 0.95, -300), (300, 300, 74, 96, 0.95, 320), (214, 280, -52, 62, 0.85, 260)), out + 3, lambda g, i: coins(19)(g, i), floor=440)
    spark(t, 262, 152, 0, 44, parent=root, dur=28)
    spark(t, 330, 188, 126, 38, parent=root, dur=40)
    spark(t, 158, 196, 140, 40, parent=root, dur=38)
