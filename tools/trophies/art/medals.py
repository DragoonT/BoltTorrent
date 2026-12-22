"""The four medals of the copies given: round plates with thickness on a folded silk ribbon. Ten comes down its
ribbon like a yo-yo, a hundred is a coin caught by its ribbon that grows a laurel, a thousand swings in and
opens its rays round the clock, ten thousand flies in on its own wings.

A plate that turns about the upright axis stays a flat picture that is only narrower, so a part that lies `z` in front
of the middle of the plate is a group with a scale and an offset (`Medal.at`): the drawing itself is written once."""
from space import *  # noqa: F403
from art import trophy

HOOK = (256, 40)        # where the ribbon is held; the medal swings about it
TINT = {BRONZE: "#ce4c20", SILVER: "#5254da", GOLD: "#d51b4e", PLAT: "#234ccc"}


def held(p, deg):
    k, s = cos(deg), sin(deg)
    x, y = p[0] - HOOK[0], p[1] - HOOK[1]
    return HOOK[0] + x * k - y * s, HOOK[1] + x * s + y * k


class Medal:
    """Draw it in this order: `ribbon`, what stands behind the plate, `plate`, `enamel`, what lies on it, `sign`.

    roll    how far the whole thing swings aside, degrees      pull    how far the plate is under its place, px
    yaw     its turn about the upright axis                    tie     how far the ribbon swings, if not as far as the plate
    size    of the plate about the loop it hangs by, 1 as drawn
    shift   where it is besides that (dx, dy), while it is not on its ribbon yet; `tilt` how far it leans there"""

    def __init__(self, t, mat, cy, R, roll, yaw, pull=None, size=None, shift=None, tilt=None, tie=None, depth=34, busy=60, step=None):
        zero = (lambda f: 0.0)
        self.t, self.mat, self.c, self.R, self.half = t, mat, (256, cy), R, depth / 2
        self.roll, self.yaw, self.pull, self.size = roll, yaw, pull or zero, size or (lambda f: 1.0)
        shift, tilt = shift or (lambda f: (0.0, 0.0)), tilt or zero
        self.step = step or (Glide([*range(0, busy, 3), busy, busy + 8, busy + 18, busy + 30, busy + 46, busy + 64, 163], yaw, busy) if t.enters else swing())
        self.slow = [*range(0, busy + 30, 3), *range(busy + 34, END, 9), END] if t.enters else 9

        self.tie = tie or roll
        loop = (256, cy - R - 22)

        def at(f):
            x, y = held((256, loop[1] + self.pull(f)), self.tie(f))
            return x - 256 + shift(f)[0], y - loop[1] + shift(f)[1]
        # The plate hangs on the ribbon: it swings a little further and a little later.
        self.hang = t.null("hang", None, pivot=loop, d=B(at, self.slow), r=B(lambda f: 1.3 * roll(max(0, f - 3) if t.enters else f - 3) + tilt(f), self.slow),
                           s=B(lambda f: (100 * self.size(f),) * 2, self.slow))

    # -- the plate in depth
    def seen(self, f, z=0.0):
        """How wide a flat part is seen, and how far aside, when it lies z before the middle. Both faces are alike,
        so the one toward the eye always reads the right way round."""
        a = cos(self.yaw(f))
        return max(abs(a), 0.02), z * sin(self.yaw(f)) * (1 if a >= 0 else -1)

    def at(self, g, z=0.0, least=0.02):
        """A group for what lies z in front of the middle of the plate."""
        return g.group(pivot=self.c, d=B(lambda f: (round(self.seen(f, z)[1], 1), 0), self.step), s=B(lambda f: (round(100 * max(self.seen(f)[0], least), 1), 100), self.step))

    def cut(self, path, z):
        """A path that lies there, with lines drawn on it that keep their width."""
        def now(f):
            k, d = self.seen(f, z)
            return path.map(lambda x, y: (256 + (x - 256) * k + d, y))
        return Morph(now, self.step)

    def light(self, k=1.0):
        """Where the light lies on the metal: it runs over the plate as that turns."""
        c, r = self.c, self.R

        def end(side):
            return B(lambda f: (c[0] + side * r * 0.62 + r * 1.1 * k * sin(2.4 * self.yaw(f)), c[1] + side * r * 0.5), self.step)
        return lin(end(-1), end(1), (0, "#ffffff", 0), (0.36, "#ffffff", 0), (0.44, "#ffffff", 0.5), (0.52, "#ffffff", 0.5), (0.6, "#ffffff", 0.08), (1, "#ffffff", 0))

    # -- its parts
    def ribbon(self, rib, stripe, end=None, bar=None):
        """The folded silk: a bar on top, and two bands that run down to the clasp. end(f): how far the clasp is
        under its place (as `pull`, if it is not said); bar(f): how wide the silk is spread, 0 to 1."""
        t, mat, roll, cy = self.t, self.mat, self.tie, self.c[1] - self.R - 33
        tied = end is None
        end = end or self.pull
        band = t.layer("silk", None, pivot=(256, 40), s=B(lambda f: (100 * bar(f), 100 * min(1, 0.5 + bar(f) / 2) if bar(f) > 0 else 0), 3) if bar else (100, 100))
        bridge = rrect(131, 32, 250, 50, 17)
        band.stroke(bridge, rib.dark, 15)
        band.fill(bridge, lin((139, 36), (378, 36), rib.lo, rib.fill[0], rib.fill[1], rib.lo))
        band.stroke(arc(256, 49, 98, 9, 18, 162), rib.hi, 5, o=53)

        def back(f, n):
            return roll(max(0, f - n) if t.enters else f - n)
        for side in (1, -1):
            def line(f, u, side=side):
                low = cy + end(f)
                x = 256 + side * lerp(53, 119, u)
                # The clasp turns after the plate, half as far, and the silk with it.
                q = clamp(self.yaw(f), -40, 40) * 0.5 if tied else 0.0
                toe = 256 + side * lerp(-30, 34, u) * cos(q)
                # Silk with nothing pulling at it bellies out to the sides.
                slack = side * max(0.0, -end(f)) * 0.42 if tied else 0.0
                near = clamp((low - 32) / 80)
                return [(x, 32), (x + side * 19 * near + slack * 0.5, lerp(34, 62, near)),
                        held((toe + side * 43 * near + slack, low - 28 * near), back(f, 4)), held((toe, low), roll(f))]

            def panel(lo, hi, line=line):
                def at(f):
                    a, b = line(f, lo), line(f, hi)
                    return spline(a[0], b[0], b[1], b[2], (*b[3], 0), (*a[3], 0), a[2], a[1], k=0.27)
                return Morph(at, self.slow)
            p = panel(0, 1)
            band.paint(p, (rib.dark, 100, 15), lin((256 + side * 114, 28), (256, cy), rib.fill[0], rib.fill[1], rib.lo, rib.fill[1], rib.dark))
            for left, right, shade in stripe:
                band.fill(panel(left, right), shade)
            band.paint(p, lin((256, 22), (256, 150), (0, rib.hi, 0.15), (0.23, rib.hi, 0.36), (0.24, rib.hi, 0.03), (0.68, rib.dark, 0.06), (1, rib.dark, 0.56)), (rib.dark, 100, 6))
        self.clasp = t.layer("clasp", None, pivot=(256, cy), d=B(lambda f: tuple(a - b for a, b in zip(held((256, cy + end(f)), roll(f)), (256, cy))), self.slow),
                             r=B(roll, self.slow), s=B(lambda f: (100 * (bar(f) if bar else 1) * (cos(clamp(self.yaw(f), -40, 40) * 0.5) if tied else 1), 100 * (bar(f) if bar else 1)), self.slow))
        body(self.clasp, rrect(210, cy - 15, 92, 26, 10), mat, ang=12, w=6, edge=4)

    def eye(self):
        """The loop on top of the plate, that the clasp goes through."""
        mat, y = self.mat, self.c[1] - self.R
        e = self.at(self.t.layer("eye", self.hang), 0, 0.3)
        hook = rrect(256 - 35, y - 34, 70, 50, 14)
        e.stroke(hook, mat.dark, 23)
        e.stroke(hook, lin((221, y - 34), (291, y + 16), *mat.fill), 9)
        e.stroke(hook.move(-1, -1.5), mat.hi, 2.4, o=80)

    def slab(self, g, path, half, mat, n=5, w=15, z=0.0):
        """A flat shape with thickness: its outline, its edge, and the group of its face."""
        x0, y0, x1, y1 = path.bbox()
        zs = [z + lerp(-half, half, i / (n - 1)) for i in range(n)]
        for q in (zs[0], zs[n // 2], zs[-1]):
            g.stroke(self.cut(path, q), mat.dark, w)
        # Seen from the side it is a bar.
        m = 0.97 * (y1 - y0) / 2
        g.fill(Morph(lambda f: rrect(256 - half * abs(sin(self.yaw(f))) + self.seen(f, z)[1], (y0 + y1) / 2 - m, 2 * half * abs(sin(self.yaw(f))) + 0.1, 2 * m, 0), self.step),
               lin((0, y0), (0, y1), *mat.side))
        for q in zs[:-1]:
            self.at(g, q).fill(path, lin(*diag((x0, y0, x1, y1), 80), *mat.side))
        return self.at(g, z + half)

    def plate(self, path, glints=()):
        mat, g = self.mat, self.t.layer("medal", self.hang)
        self.g = g
        f = self.face = self.slab(g, path, self.half, mat)
        body(f, path, mat, w=5, edge=6)
        f.fill(path, self.light())
        for a, b in glints:
            shine(f, path, path.bbox(), a, b, 0.55)
        return f

    def enamel(self, r, turn=45, studs=(), seal=True, pops=None):
        """The sunk field in the middle, with rays that go slowly round in it. `studs` are the small signs on it, `pops`
        the frames they jump out at."""
        t, mat, c, tint = self.t, self.mat, self.c, TINT[self.mat]
        f = self.face
        inner = ell(*c, r)
        f.fill(inner, lin(*diag(inner.bbox(), 238), *[mix(x, mat.lo, 0.5) for x in mat.fill]))
        f.stroke(inner, lin(*diag(inner.bbox(), 58), mat.line[0], mat.line[1], mat.line[2]), 7)
        f.stroke(ell(*c, r + 6), lin(*diag(inner.bbox(), 238), (0, mat.hi, 0.95), (0.5, mat.hi, 0.1)), 4)
        # It lies deeper than the rim: the wall of the rim shows now on this side, now on that.
        d, rr = self.at(self.g, self.half - 15), r - 8
        d.fill(ell(*c, rr), rad((c[0], c[1] + 40), rr * 1.46, tone(tint, 0.18), tint, tone(tint, -0.22, 1, 18)))
        rays = [poly(c, (c[0] - rr * 0.095, c[1] - rr + 1), (c[0] + rr * 0.095, c[1] - rr + 1)).rot(i * 22.5, c) for i in range(16)]
        d.group(pivot=c, r=K((0, 0, "lin"), (END, turn))).fill(rays, rad(c, rr, (0.18, mat.hi, 0), (0.81, mat.hi, 0.29), (1, mat.hi, 0.08)))
        d.fill(ell(*c, rr), rad(c, rr, (0, mat.lo, 0), (0.78, mat.lo, 0.0), (1, mix(mat.dark, "#000000", 0.4), 0.6)))
        d.stroke(arc(*c, rr - 1, rr - 1, 38, 142), mat.hi, 3.5, o=76)
        for side in (-1, 1):
            d.stroke(arc(*c, rr - 17, rr - 17, 90 + side * 13, 90 + side * 44), mat.hi, 4, o=75)
        u = self.at(self.g, self.half - 6)
        for i, p in enumerate(studs):
            x0, y0, x1, y1 = p.bbox()
            q = u
            if pops:
                q = u.group(pivot=((x0 + x1) / 2, (y0 + y1) / 2), s=K((0, (0, 0)), (pops[i], (0, 0), "out"), (pops[i] + 8, (170, 170)), (pops[i] + 18, (92, 92)), (pops[i] + 28, (100, 100)), (END, (100, 100))))
            q.stroke(p, mix(tint, "#000000", 0.45), 6, o=60)
            q.fill(p, lin((256, y0), (256, y1), mat.hi, mat.fill[1], mat.fill[0]))
        if seal:
            jewel(u, 256, c[1] + rr - 17, 7, tint, mat)
        return u

    def glass(self, r):
        """A domed glass over the field."""
        c = self.c
        dome = join(arc(*c, r - 1, r - 1, 202, 338), spline((256 + r * 0.9, c[1] - r * 0.38), (256, c[1] - r * 0.17), (256 - r * 0.9, c[1] - r * 0.38), closed=False))
        self.at(self.g, self.half).fill(dome, lin((256, c[1] - r), (256, c[1]), (0, "#ffffff", 0.06), (1, "#ffffff", 0.35)))

    def sign(self, paths, size=None):
        """The number stands proud of the field: it has sides, and it slides over what lies behind it."""
        mat, h = self.mat, self.half
        dark = mix(mat.dark, "#000000", 0.16)
        g = self.g if size is None else self.g.group(pivot=self.c, s=size)
        for z in (h - 9, h - 3):
            self.at(g, z).stroke(paths, dark, 13)
        self.at(g, h).fill(paths, lin(*diag(paths[0].bbox(), 80), *mat.side[:3]))
        top = self.at(g, h + 5)
        relief(top, paths, mat, lift=False)
        return top


def rolls(t, amp=2.4):
    """The calm swing of the whole medal."""
    return t.live(sway(amp))


def ribbon(t, root, mat, stripe, y_of, clasp, cy, sway, yaw):
    # Front and reverse are separate pieces of one folded ribbon. Leave a margin
    # above the fold at all times, even on the white background of a locked card.
    band = t.layer("silk", root)
    bridge = rrect(131, 32, 250, 50, 17)
    band.stroke(bridge, mat.dark, 15)
    band.fill(bridge, lin((139, 36), (378, 36), mat.lo, mat.fill[0], mat.fill[1], mat.lo))
    band.stroke(arc(256, 49, 98, 9, 18, 162), mat.hi, 5, o=53)
    for side in (1, -1):
        # Interpolate the two seams to keep the embroidery on the moving silk.
        def line(f, u, side=side):
            end = cy + y_of(f)
            x = 256 + side * lerp(53, 119, u)
            toe = 256 + side * lerp(-30, 34, u)
            # Silk with nothing pulling at it bellies out to the sides.
            slack = side * max(0.0, -y_of(f)) * 0.42
            return [(x, 32), (x + side*19 + slack * 0.5, 62),
                    held((toe + side*43 + slack, end - 28), sway(f)), held((toe, end), sway(f))]

        def panel(lo, hi, line=line):
            def at(f):
                a, b = line(f, lo), line(f, hi)
                return spline(a[0], b[0], b[1], b[2], (*b[3], 0), (*a[3], 0), a[2], a[1], k=0.27)
            return Morph(at, 4)
        p = panel(0, 1)
        start = (256 + side*114, 28)
        band.stroke(p, mat.dark, 15)
        band.fill(p, lin(start, (256, cy), mat.fill[0], mat.fill[1], mat.lo, mat.fill[1], mat.dark))
        for left, right, shade in stripe:
            band.fill(panel(left, right), shade)
        band.fill(p, lin((256, 22), (256, 150), (0, mat.hi, 0.15), (0.23, mat.hi, 0.36),
                         (0.24, mat.hi, 0.03), (0.68, mat.dark, 0.06), (1, mat.dark, 0.56)))
        band.stroke(p, mat.dark, 6)
    clasp_ = t.layer("clasp", root, pivot=(256, cy), d=B(lambda f: tuple(a - b for a, b in zip(held((256, cy + y_of(f)), sway(f)), (256, cy))), 3),
                     r=B(sway, 3))
    body(clasp_, rrect(210, cy - 15, 92, 26, 10), clasp, ang=12, w=6, edge=4)


def medal(t, mat, path, text_paths, rib, stripe, sway, bounce, yaw, pop=None, depth=38, ring_r=None, under=None, cy=318, R=142,
          cross=None, light=((10, 59), (89, 143))):
    """sway: degrees the whole thing hangs aside; bounce: how far the disc is pulled down; yaw: its turn."""
    c = (256, cy)
    root = t.null("root", pivot=(256, 0))
    ribbon(t, root, rib, stripe, bounce, mat, cy - R - 33, sway, yaw)

    def at(f):
        x, y = held((256, cy + bounce(f)), sway(f))
        return x - 256, y - cy
    size = pop or (lambda f: 1.0)
    # The disc trails the ribbon it hangs on, and is thrown a little further.
    hang = t.null("hang", root, pivot=c, d=B(at, 3), r=B(lambda f: 1.25 * sway(max(0, f - 2)), 3), s=B(lambda f: (100 * size(f),) * 2, 3))
    eye = t.layer("eye", hang)
    e = eye.group(pivot=(256, cy - R - 12), s=B(lambda f: (100 * max(abs(math.cos(math.radians(yaw(f)))), 0.3), 100), 3))
    hook = rrect(256 - 35, cy - R - 34, 70, 50, 14)
    e.stroke(hook, mat.dark, 23)
    e.stroke(hook, lin((221, cy - R - 34), (291, cy - R + 16), *mat.fill), 9)
    e.stroke(hook.move(-1, -1.5), mat.hi, 2.4, o=80)
    l = t.layer("medal", hang)
    if under:
        under(l, yaw)
    f = slab(l, c, path, depth, yaw, mat, step=2)
    body(f, path, mat, w=5, edge=6)
    if ring_r:
        inner = ell(*c, ring_r)
        deep = [mix(x, mat.lo, 0.46) for x in mat.fill]
        f.fill(inner, lin(*diag(inner.bbox(), 238), *deep))
        f.fill(inner, rad((256, cy), ring_r, (0, mat.lo, 0), (0.7, mat.lo, 0.06), (1, mat.lo, 0.5)))
        f.stroke(inner, lin(*diag(inner.bbox(), 58), mat.line[0], mat.line[1], mat.line[2]), 7)
        f.stroke(ell(*c, ring_r + 6), lin(*diag(inner.bbox(), 238), (0, mat.hi, 0.95), (0.5, mat.hi, 0.1)), 4)
        # A sunburst of enamel under the lettering moves behind the number.
        tint = {BRONZE: "#ce4c20", SILVER: "#5254da", GOLD: "#d51b4e", PLAT: "#234ccc"}[mat]
        rr = ring_r - 7
        f.fill(ell(*c, rr), rad((256, cy + 40), rr * 1.46, tone(tint, 0.18), tint, tone(tint, -0.22, 1, 18)))
        rays = [poly(c, (256 - rr * 0.095, cy - rr + 1), (256 + rr * 0.095, cy - rr + 1)).rot(i * 22.5, c)
                for i in range(16)]
        f.group(pivot=c, r=K((0, 0, "lin"), (END, 45))).fill(rays, rad(c, rr, (0.18, mat.hi, 0), (0.81, mat.hi, 0.29), (1, mat.hi, 0.08)))
        f.stroke(arc(*c, rr - 1, rr - 1, 38, 142), mat.hi, 3.5, o=76)
        if mat is not PLAT:
            y = cy - (75 if mat is BRONZE else 60)
            if mat is BRONZE:
                studs = [poly((256, y - 14), (268, y), (256, y + 14), (244, y))]
            else:
                studs = [star(256 + j * 31, y + abs(j) * 9, 17 - 6 * abs(j), 8 - 3 * abs(j), round_out=2)
                         for j in (-1, 0, 1)]
            f.fill(studs, lin((256, y - 13), (256, y + 18), mat.hi, mat.fill[1], mat.fill[0]))
            for side in (-1, 1):
                f.stroke(arc(*c, rr - 17, rr - 17, 90 + side * 13, 90 + side * 44), mat.hi, 4, o=75)
            jewel(f, 256, cy + rr - 17, 7, tint, mat)
    if cross:
        cross(f, c)
    if ring_r and cross:
        # A raised centre under glass on the two gem-set medals.
        dome = join(arc(*c, rr - 1, rr - 1, 202, 338),
                    spline((256 + rr*0.9, cy - rr*0.38), (256, cy - rr*0.17),
                           (256 - rr*0.9, cy - rr*0.38), closed=False))
        f.fill(dome, lin((256, cy - rr), (256, cy), (0, "#ffffff", 0.06), (1, "#ffffff", 0.35)))
    # The lettering stands proud of the disc, so it slides a little as the disc turns.
    letters = f.group(d=B(lambda q: (6 * math.sin(math.radians(yaw(q))) * (1 if math.cos(math.radians(yaw(q))) >= 0 else -1), 0), 2))
    relief(letters, text_paths, mat)
    for a, b in light:
        shine(f, path, path.bbox(), a, b, 0.58)
    return hang


@trophy("copies_10", fit=(1.04, (256, 14)), acts=True)
def copies_10(t):
    """It comes down its ribbon like a yo-yo, spinning, bounces at the end of it, and ten pearls light up round its rim."""
    down = 38
    yaw = add(come(t, (0, 560, "io"), (down + 8, 22), (down + 26, -10), (down + 44, 4), (down + 60, 0), (END, 0)), t.live(sway(15)))
    pull = come(t, (0, -66), (12, -66, "in"), (down, 20, "out"), (down + 13, -20), (down + 27, 10), (down + 41, -4), (down + 54, 0), (END, 0))
    size = come(t, (0, 0.0), (6, 0.0, "out"), (15, 0.34), (down + 2, 1), (END, 1))
    roll = add(come(t, (0, 0), (down - 4, 0), (down + 14, 6.5), (down + 36, -4.5), (down + 58, 2.2), (down + 78, 0), (END, 0)), rolls(t))
    m = Medal(t, BRONZE, 318, 142, roll, yaw, pull, size, busy=down + 10)
    m.ribbon(enamel("#2f7fd6"), [(0.36, 0.64, "#ffd9a8")], bar=come(t, (0, 0.0, "out"), (12, 1.05), (20, 1), (END, 1)) if t.enters else None)
    m.eye()
    c = m.c
    m.plate(ell(*c, 142), glints=() if t.enters else ((30, 100),))
    y = c[1] - 75
    m.enamel(108, studs=[poly((256, y - 14), (268, y), (256, y + 14), (244, y))])
    # Ten pearls, one for each.
    rim = m.at(m.g, m.half + 2)
    for i in range(10):
        a = 36 * i + 18
        x, y = c[0] + 125 * sin(a), c[1] - 125 * cos(a)
        on_ = down + 22 + 4 * i
        rim.fill(ell(x, y, 10), BRONZE.dark)
        if t.enters:
            rim.fill(ell(x, y, 6.8), "#a24a1e")
        p = rim.group(pivot=(x, y), s=K((0, (0, 0)), (on_, (0, 0), "out"), (on_ + 7, (150, 150)), (on_ + 18, (100, 100)), (END, (100, 100))) if t.enters else (100, 100))
        p.fill(ell(x, y, 6.8), rad((x - 2, y - 2.4), 9, "#ffffff", "#fff0d8", "#f2b98a"))
        if t.enters:
            glow(rim, (x, y), 26, "#ffd9a0", 1, opacity=K((0, 0), (on_, 0, "out"), (on_ + 7, 90), (on_ + 26, 0), (END, 0)))
    m.sign(text("10", FONT, 136, 254, 318, -6))
    if t.enters:
        spark(t, 158, 214, 118, 40, parent=m.hang, dur=42)
    else:
        spark(t, 158, 214, 60, 40, parent=m.hang, dur=44)
        spark(t, 356, 404, 126, 34, parent=m.hang, dur=42)


@trophy("copies_100", fit=(0.99, (256, 10)), acts=True)
def copies_100(t):
    """A coin is tossed up out of the depth, its ribbon drops and catches it, and a laurel grows round it, leaf by
    leaf from the foot up; last the three stars."""
    catch, grow = 40, 56
    c, R = (256, 322), 128
    yaw = add(come(t, (0, -760, "out"), (catch, -40, "soft"), (catch + 16, 17), (catch + 34, -8), (catch + 52, 3), (catch + 66, 0), (END, 0)), t.live(sway(15)))
    pull = come(t, (0, -84), (catch - 13, -84, "in"), (catch, -6, "lin"), (catch + 5, 21, "out"), (catch + 18, -17), (catch + 32, 8), (catch + 46, -3), (catch + 58, 0), (END, 0))
    # Where its loop flies until the clasp has it.
    fly = come(t, (0, 250, "out"), (22, -84, "in"), (catch, -6), (END, 0))
    aside = come(t, (0, -120, "lin"), (catch, 0), (END, 0))
    size = come(t, (0, 0.0, "out"), (5, 0.2, "lin"), (22, 0.62), (catch + 2, 1), (END, 1))
    roll = add(come(t, (0, 0), (catch, 0, "out"), (catch + 13, -7), (catch + 34, 4.6), (catch + 56, -2.2), (catch + 76, 0), (END, 0)), rolls(t, 2.2))
    m = Medal(t, SILVER, c[1], R, roll, yaw, pull, size, shift=(lambda f: (aside(f), fly(f) - pull(f)) if t.enters and f < catch else (0.0, 0.0)),
              tilt=come(t, (0, -34, "lin"), (catch, 0), (END, 0)), busy=catch + 8)
    m.ribbon(enamel("#7a52e8"), [(0.16, 0.30, "#e9e2ff"), (0.70, 0.84, "#e9e2ff")],
             bar=come(t, (0, 0.0), (15, 0.0, "out"), (26, 1.05), (34, 1), (END, 1)) if t.enters else None)
    m.eye()

    wreath = m.at(t.layer("laurel", m.hang, ip=grow - 2 if t.enters else 0), -14)
    n = 9
    for side in (-1, 1):
        # The tip of a leaf lies over the foot of the next one, so they are drawn from the top down.
        for i in reversed(range(n + 1)):
            k = i / (n - 1)
            a = lerp(96, 222, min(k, 1)) + (4 if i == n else 0)
            s = lerp(1.0, 0.78, min(k, 1))
            foot = (c[0] + 140 * cos(a), c[1] + 140 * sin(a))
            pair = [leaf(*foot, a + 190, 45, 20)] if i == n else [leaf(*foot, a + 180 + q, 56 * s, 27 * s) for q in (-28, 34)]
            if side > 0:
                pair, foot = [p.mirror(c[0]).reverse() for p in pair], (2 * c[0] - foot[0], foot[1])
            at, stir = grow + 4 * i, (lambda f, i=i, side=side: side * 1.5 * math.sin(TAU * (2 * f / END - 0.07 * i)))
            g = wreath.group(pivot=foot, s=K((0, (0, 0)), (at, (0, 0), "out"), (at + 9, (116, 116)), (at + 20, (96, 96)), (at + 30, (100, 100)), (END, (100, 100))) if t.enters else (100, 100),
                             r=K((0, side * 46), (at, side * 46, "out"), (at + 11, side * -7), (at + 24, 0), (END, stir(END))) if t.enters else B(stir, 9))
            g.stroke(pair, SILVER.dark, 12)
            for p in pair:
                g.paint(p, (SILVER.dark, 100, 4), lin(*diag(p.bbox(), 50), *SILVER.fill[:6]))
                g.stroke(p.inset(3.2), lin(*diag(p.bbox(), 50), (0, SILVER.hi, 0.9), (0.6, SILVER.hi, 0)), 2.4)
            # New leaves are bright; later the light climbs the branches once in a round.
            if t.enters:
                g.fill(pair, "#ffffff", o=K((0, 100), (at + 6, 100), (at + 22, 0), (END, 0)))
            else:
                on_ = 20 + 5 * i
                g.fill(pair, "#ffffff", o=K((0, 0), (on_, 0), (on_ + 12, 62), (on_ + 30, 0), (END, 0)))

    m.plate(ell(*c, R))
    y = c[1] - 58
    m.enamel(96, studs=[star(c[0] + dx, y + abs(dx) * 0.26, r, r * 0.46, 5, round_out=1.5) for dx, r in ((-30, 8), (0, 14), (30, 8))],
             pops=[grow + 44, grow + 54, grow + 49] if t.enters else None)
    m.sign(text("100", FONT, 92, 254, 322, -5))
    if t.enters:
        spark(t, 166, 232, 126, 42, parent=m.hang, dur=44)
    else:
        spark(t, 166, 232, 104, 42, parent=m.hang, dur=44)


@trophy("copies_1000", fit=(0.95, (256, 0)), acts=True)
def copies_1000(t):
    """It swings in on its ribbon out of the depth, a plain gold star; then its twelve rays shoot out round the clock,
    and each lights a gem."""
    c = (256, 322)
    first, every = 54, 4                    # the first ray, and one more every so many frames
    last = first + 12 * every
    roll = add(come(t, (0, 52), (4, 52, "io"), (20, -36), (37, 15.5), (54, -9), (72, 4.5), (90, -2), (108, 0), (END, 0)), rolls(t, 2.2))
    yaw = add(come(t, (0, -70), (4, -70, "io"), (22, 42), (40, -30), (58, 20), (78, -12), (last, 8), (last + 20, -3), (last + 36, 0), (END, 0)), t.live(sway(15)))
    size = come(t, (0, 0.0), (7, 0.0, "out"), (13, 0.2, "io"), (42, 1.03), (54, 1), (last, 1, "out"), (last + 6, 1.05), (last + 20, 0.985), (last + 32, 1), (END, 1))
    pull = come(t, (0, -92), (6, -92, "io"), (38, 12), (52, -6), (66, 2), (80, 0), (END, 0))
    # While the ribbon is still short it hardly leans: the star swings in the clasp.
    m = Medal(t, GOLD, c[1], 142, roll, yaw, pull, size, tie=lambda f: roll(f) * lerp(0.12, 1, smooth((pull(f) + 78) / 78)), busy=60)
    m.ribbon(enamel("#e0222f"), [(0.38, 0.45, "#ffdf7a"), (0.55, 0.62, "#ffdf7a")], bar=come(t, (0, 0.0, "out"), (11, 1.05), (19, 1), (END, 1)) if t.enters else None)
    m.eye()
    glory = come(t, (0, 0.0), (first, 0.1), (last - 4, 0.45, "out"), (last + 6, 1), (last + 40, 0.5), (END, 0.5))
    glow(t.layer("glory", m.hang, pivot=c, o=B(lambda f: 100 * glory(f), 3)), c, 236, "#ffb52e", 0.55)

    # The rays stand behind the star.
    fan = t.layer("rays", m.hang, ip=first - 2 if t.enters else 0)
    back, front = m.at(fan, -20), m.at(fan, -11)
    for i in range(12):
        a = -75 + 30 * i
        at = first + every * i
        tip, foot = (c[0] + 193 * cos(a), c[1] + 193 * sin(a)), 118
        lo, hi = ((c[0] + foot * cos(a + q), c[1] + foot * sin(a + q)) for q in (-16, 16))
        ray, half = poly((*lo, 0), (*tip, 6), (*hi, 0)), poly((c[0] + foot * cos(a), c[1] + foot * sin(a)), tip, hi)
        breath = (lambda f, i=i: 1.8 * math.sin(TAU * (2 * f / END - i / 6)))
        grows = dict(pivot=c, s=K((0, (55, 55)), (at, (55, 55), "out"), (at + 7, (107, 107)), (at + 17, (97, 97)), (at + 27, (100, 100)), (END, (100 + breath(END),) * 2)) if t.enters else B(lambda f, breath=breath: (100 + breath(f),) * 2, 9),
                     o=K((0, 0), (at, 0), (at + 1, 100), (END, 100)) if t.enters else 100)
        back.group(**grows).paint(ray, (GOLD.dark, 100, 15), GOLD.side[1])
        g = front.group(**grows)
        g.paint(ray, (GOLD.dark, 100, 13), rad(c, 188, (0.62, "#d97f14"), (0.8, "#ffcf52"), (1, "#fff3a8")))
        g.fill(half, "#c9650e", o=26)
        g.stroke(poly((c[0] + 134 * cos(a), c[1] + 134 * sin(a)), (c[0] + 172 * cos(a), c[1] + 172 * sin(a)), closed=False), "#fffbd8", 3, o=85, cap=1)
        if t.enters:
            g.fill(ray, "#ffffff", o=K((0, 100), (at + 4, 100), (at + 18, 0), (END, 0)))

    m.plate(star(*c, 162, 128, 12, round_out=12, round_in=10))
    y = c[1] - 60
    m.enamel(102, studs=[star(c[0] + dx, y + abs(dx) * 0.26, r, r * 0.46, 5, round_out=1.5) for dx, r in ((-30, 8), (0, 14), (30, 8))])
    rim = m.at(m.g, m.half + 2)
    for i in range(12):
        a = 30 * i - 60
        x, y = c[0] + 120 * cos(a), c[1] + 120 * sin(a)
        at = first + every * i + 5
        red = i % 2
        rim.fill(ell(x, y, 10.5), GOLD.dark)
        if t.enters:
            rim.fill(ell(x, y, 7), "#8e4a08")
        q = rim.group(pivot=(x, y), s=K((0, (0, 0)), (at, (0, 0), "out"), (at + 7, (150, 150)), (at + 17, (100, 100)), (END, (100, 100))) if t.enters else (100, 100))
        q.fill(ell(x, y, 7.2), rad((x - 2, y - 2.4), 10, "#ffffff", "#ff5a68" if red else "#f4fbff", "#a80f2a" if red else "#a9c4e6"))
    m.sign(text("1000", FONT, 70, 254, 322, -4))
    if t.enters:
        spark(t, 148, 218, last + 16, 44, parent=m.hang, dur=44)
    else:
        spark(t, 148, 218, 36, 42, parent=m.hang, dur=44)
        spark(t, 372, 414, 118, 34, parent=m.hang, dur=42)


def wing(l, side, foot, flap, mat, rows):
    """A wing of feathers as groups of one layer; `flap(frame)` opens it. The far feathers come after."""
    for r, (n, l_, wd, a0, a1) in enumerate(rows):
        for j in range(n):
            k = j / (n - 1)
            w = l.group(pivot=foot, r=B(lambda f, k=k: side * flap(max(0.0, f - 5 * (1 - k))) * (0.55 + 0.45 * (1 - k)), 3))
            ln = l_ * (0.52 + 0.48 * k ** 0.8)
            p = Path([(0, 0, -wd * 0.2, -ln * 0.1, wd * 0.2, -ln * 0.1), (wd * 0.48, -ln * 0.6, wd * 0.5, -ln * 0.3, wd * 0.48, -ln * 0.84), (0, -ln, wd * 0.24, -ln, -wd * 0.24, -ln),
                      (-wd * 0.46, -ln * 0.56, -wd * 0.46, -ln * 0.8, -wd * 0.46, -ln * 0.3)]).rot(lerp(a0, a1, k), (0, 0))
            p = (p if side > 0 else p.map(lambda x, y: (-x, y)).reverse()).move(*foot)
            e = p.pts[2][:2] if side > 0 else p.pts[1][:2]
            w.stroke(p, mat.dark, 11)
            w.fill(p, lin(foot, e, mat.fill[(r * 2) % 5], mat.fill[1], "#ffffff"))
            w.stroke(poly((lerp(foot[0], e[0], 0.4), lerp(foot[1], e[1], 0.4)), (lerp(foot[0], e[0], 0.88), lerp(foot[1], e[1], 0.88)), closed=False), mat.line[1], 3, o=55)


@trophy("copies_10000", fit=(0.95, (256, 0)))
def copies_10000(t):
    """Too great to hang: three beats of the wings carry it up, it hovers, and drops back with a spin."""
    c = (256, 326)
    points = star(*c, 136, 118, 16, round_out=8, round_in=6)
    drop = 104
    # Above zero the wings are down. Each beat pushes the medal one step higher.
    flap = keyed((0, 0), (14, -24), (26, 34), (38, -22), (50, 34), (62, -22), (74, 30), (88, -30), (drop, -34), (drop + 10, 26), (drop + 26, -10),
                 (drop + 42, 6), (drop + 58, 0), (END, 0))
    bounce = keyed((0, 0), (14, 13), (28, -17), (38, -12), (52, -38), (62, -33), (77, -58), (90, -62, "in"), (drop + 2, 27, "out"),
                   (drop + 17, -15), (drop + 32, 8), (drop + 48, -2), (drop + 60, 0), (END, 0))
    turn = keyed((0, 0), (76, 0), (86, -16, "io"), (drop + 24, 372), (drop + 42, 356), (drop + 58, 360), (END, 360))
    sway = (lambda f: 2.4 * math.sin(TAU * f / 48) * during(f, 6, 96, 14) + 2.5 * settle(f, drop + 2, 1, 30, 0.05) * smooth((f - drop - 2) / 5) * (1 - smooth((f - 152) / 24)))

    def behind(l, yaw):
        # The wings stay open to the eye while the disc turns between them.
        rows = ((6, 250, 48, 108, 34), (5, 196, 42, 102, 36))
        for s in (-1, 1):
            wing(l, s, (256 + s * 30, 350), flap, PLAT, rows)
        rays = star(*c, 164, 116, 16, rot=-78.75, round_out=4)
        f = slab(l, c, rays, 12, yaw, GOLD, n=3)
        f.fill(rays, rad(c, 164, (0.62, "#d97f14"), (0.84, "#ffcf52"), (1, "#fff3a8")))

    def gems(f, c):
        for i in range(16):
            a = TAU * (i + 0.5) / 16 - math.pi / 2
            x, y = c[0] + 113 * math.cos(a), c[1] + 113 * math.sin(a)
            col = "#49b4ff" if i % 2 else "#ffffff"
            f.fill(ell(x, y, 8.6), PLAT.dark)
            f.fill(ell(x, y, 5.8), rad((x - 2, y - 2), 8, (0, "#ffffff"), (0.45, col), (1, mix(col, "#1c2f9c", 0.35))))
        f.fill(ell(c[0], c[1] - 62, 17), PLAT.dark)
        st = star(c[0], c[1] - 62, 13, 5.6, 5, round_out=1.5)
        f.fill(st, "#ffe26b")
        lw = laurel_small(c)
        f.stroke(lw, PLAT.dark, 9)
        for p in lw:
            f.fill(p, lin(*diag(p.bbox(), 50), *GOLD.fill[:5]))
    hang = medal(t, PLAT, points, text("10000", FONT, 55, 254, 326, -3), enamel("#2b46d8"), [(0.14, 0.26, "#ffdf7a"), (0.44, 0.56, "#ffffff"), (0.74, 0.86, "#ffdf7a")],
                 sway, bounce, turn, ring_r=98, under=behind, cy=326, R=132, cross=gems, light=((4, 44), (136, 176)))

    def feather(g, i):
        p = spline((0, -17, 0), (6, -4), (3, 12), (0, 17, 0), (-4, 10), (-6, -4))
        g.stroke(p, PLAT.dark, 7)
        g.fill(p, lin((0, -17), (0, 17), "#ffffff", PLAT.fill[0]))
    # Two or three feathers come loose and rock down.
    for i, (x, y, t0, s) in enumerate(((92, 300, 30, 1), (424, 290, 54, -1), (120, 330, 80, -1))):
        life = 84
        l = t.layer("feather", pivot=(0, 0), ip=t0, op=t0 + life, d=B(lambda f, x=x, y=y, t0=t0, s=s: (x + s * 26 * math.sin((f - t0) / 9), y + 150 * ((f - t0) / life) ** 1.2), 4, t0, t0 + life),
                    r=B(lambda f, t0=t0, s=s: 55 * s * math.cos((f - t0) / 9), 4, t0, t0 + life),
                    s=K((t0, (0, 0), "out"), (t0 + 10, (110, 110)), (t0 + life - 14, (100, 100), "in"), (t0 + life, (0, 0))))
        feather(l, i)
    spark(t, 150, 226, 0, 40, parent=hang, dur=24)
    spark(t, 372, 262, 132, 40, parent=hang, dur=44)
    spark(t, 330, 432, 112, 34, parent=hang)


def laurel_small(c):
    """Two short sprigs under the number."""
    out = []
    for s in (-1, 1):
        for i, a in enumerate((100, 118, 136)):
            q = math.radians(a)
            x, y = c[0] + 70 * math.cos(q), c[1] + 70 * math.sin(q)
            p = leaf(x, y, a + 180 + 24, 25, 12)
            out.append(p if s < 0 else p.mirror(c[0]))
    return out
