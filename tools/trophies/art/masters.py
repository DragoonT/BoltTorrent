"""Skills: a feed, a search indexer, a torrent of one's own, the schedule, categories and tags.

The letter box eats post until it burps, the magnifying glass finds what it looked for and loses its hat,
the scroll slams shut to be written anew, the alarm clock hops mad, the tags ride a merry-go-round."""
from functools import cache

from space import *  # noqa: F403
from art import trophy


# ---- soft things ---------------------------------------------------------------------------------------

def cut(p, n=2):
    """The same path with each of its curves cut into n, so that a warp can bend its straight sides."""
    pts, out, m = p.pts, [], len(p.pts)
    segs = m if p.closed else m - 1
    coming = {}
    for i in range(segs):
        a, b = pts[i], pts[(i + 1) % m]
        p0, p1, p2, p3 = a[:2], a[4:6], b[2:4], b[:2]
        if math.dist(p0, p1) < 0.01 and math.dist(p2, p3) < 0.01:
            p1, p2 = (lerp(p0[0], p3[0], 1 / 3), lerp(p0[1], p3[1], 1 / 3)), (lerp(p0[0], p3[0], 2 / 3), lerp(p0[1], p3[1], 2 / 3))
        for j in range(n + 1):
            k, u = j / n, 1 - j / n
            at = tuple(u ** 3 * p0[d] + 3 * u * u * k * p1[d] + 3 * u * k * k * p2[d] + k ** 3 * p3[d] for d in (0, 1))
            go = tuple((u * u * (p1[d] - p0[d]) + 2 * u * k * (p2[d] - p1[d]) + k * k * (p3[d] - p2[d])) / n for d in (0, 1))
            if j:
                coming[(i * n + j) % (segs * n) if p.closed else i * n + j] = (at[0] - go[0], at[1] - go[1])
            if j < n or (not p.closed and i == segs - 1):
                out.append([*at, *at, at[0] + go[0], at[1] + go[1]] if j < n else [*at, *at, *at])
    for i, h in coming.items():
        out[i][2:4] = h
    return Path([tuple(v) for v in out], p.closed)


def soft(p, warp, step=3, n=2):
    """A path of a body that swells and bends: warp(f, x, y) says where each of its points has gone."""
    q = cut(p, n) if n > 1 else p
    return Morph(lambda f: q.map(lambda x, y: warp(f, x, y)), step)


INK = "#43557e"


def envelope(g, w, h, paper="#ffffff", seal="#ff4a55"):
    """A letter round (0, 0), its flap to the eye."""
    b = rrect(-w / 2, -h / 2, w, h, 6)
    g.stroke(b, INK, 13)
    g.fill(b, lin((-w / 2, -h / 2), (w / 2, h / 2), paper, tone(paper, -0.05), tone(paper, -0.16)))
    for s in (-1, 1):
        g.stroke(poly((s * (w / 2 - 5), h / 2 - 5), (s * w * 0.1, 0), closed=False), INK, 3.6, o=45)
    flap = poly((-w / 2 + 4, -h / 2 + 3), (w / 2 - 4, -h / 2 + 3), (0, h * 0.16, 6))
    g.fill(flap, lin((0, -h / 2), (0, h * 0.16), "#ffffff", tone(paper, -0.03)))
    g.stroke(poly((-w / 2 + 4, -h / 2 + 4), (0, h * 0.14), (w / 2 - 4, -h / 2 + 4), closed=False, r=4), INK, 5)
    g.fill(ell(0, h * 0.09, h * 0.19), mix(seal, "#400010", 0.45))
    g.fill(ell(0, h * 0.08, h * 0.135), rad((-h * 0.04, h * 0.03), h * 0.2, (0, "#ffd0cc"), (0.45, seal), (1, tone(seal, -0.12))))


@trophy("feeds", fit=(1.0, (262, 490)))
def feeds(t):
    """The post keeps coming and the box eats it all, until it burps a letter out as a paper bird."""
    eats, shut, burp = (36, 46, 56, 66), 76, 103
    orange, wood, green = enamel("#ff8a1e"), enamel("#9a6236"), enamel("#4cae44")

    @cache
    def fat(f):
        full = sum(0.33 * smooth((f - a) / 6) for a in eats) * (1 - smooth((f - burp) / 4))
        gulp = sum(settle(f, a + 3, 0.12, 14, 0.16) for a in eats) + 0.05 * math.sin(f * 0.72) * during(f, shut + 6, burp, 8)
        return -0.30 * during(f, 10, 38, 13) + full + gulp - 0.34 * during(f, burp, burp + 13, 5) + settle(f, burp + 14, 0.18, 20, 0.07) * (1 - smooth((f - 134) / 14))

    def warp(f, x, y):
        """The tin is round and full: its middle swells, and each letter runs through it as a lump."""
        u, v, k = (x - 292) / 172, (y - 244) / 94, fat(f)
        lump = 0.0
        for a in eats:
            if a < f < a + 26:
                q = (f - a) / 26
                lump += 14 * math.sin(math.pi * q) * math.exp(-((x - lerp(120, 440, q)) / 78) ** 2)
        return x + u * 21 * k * (1 - 0.55 * v * v), y + v * ((25 if v > 0 else 34) * k * (1 - 0.5 * u * u) + lump)

    lean = cache(lambda f: 0.09 * during(f, 9, 33, 12) + sum(settle(f, a, 0.05, 20, 0.12) * smooth((f - a) / 3) for a in eats)
            - 0.07 * during(f, burp - 11, burp + 1, 7) + 0.17 * settle(f, burp + 4, 1, 30, 0.052) * smooth((f - burp) / 5) * calm(f, 16))
    squash = cache(lambda f: -0.03 * during(f, 10, 34, 12) + 0.03 * fat(f) + settle(f, shut, 0.05, 16, 0.12))
    ground(t, 262, 488, 118)
    root = pose(t, "body", None, (262, 486), lean=lean, squash=squash)

    # The post stands in grass; the blades behind it first.
    def blades(name, rows):
        for i, (x, a, l_) in enumerate(rows):
            g = t.layer(name, None, pivot=(x, 488), r=B(lambda f, a=a, i=i: a + 60 * lean(max(0, f - 2 - i % 3)) + 3 * math.sin(TAU * f / END + i), 3))
            p = leaf(x, 488, 0, l_, 13 + l_ * 0.1)
            g.stroke(p, green.dark, 12)
            g.fill(p, lin((x, 488 - l_), (x, 488), "#a5e85c", "#4cae44", "#247a34"))
    blades("grass", ((206, -30, 44), (238, -10, 60), (296, 14, 58), (326, 34, 42)))
    post = t.layer("post", root)
    p = poly((232, 322), (290, 322), (290, 486), (232, 486), r=6)
    post.stroke(p, wood.dark, 15)
    body(post, p, wood, ang=8, w=6, edge=5)
    for x, dx in ((248, 3), (270, -3)):
        post.stroke(spline((x, 372), (x + dx, 415), (x - dx, 474), closed=False), wood.dark, 4, o=55)
    post.fill(poly((232, 340), (290, 340), (290, 366), (232, 358)), wood.dark, o=45)
    blades("grass front", ((222, -20, 34), (256, 3, 32), (302, 24, 36)))

    box = t.null("box", root, pivot=(260, 338), d=(0, 22), r=B(lambda f: 26 * (lean(max(0, f - 3)) - lean(f)) + 1.2 * math.sin(TAU * f / END), 3))
    l = t.layer("tin", box)
    q = Path([(146, 150, 146, 150, 260, 150), (382, 150, 300, 150, 424, 150), (454, 222, 454, 182, 454, 222), (454, 338) * 3, (146, 338) * 3])
    side_ = soft(q, warp)
    l.stroke(side_, orange.dark, 16)
    l.fill(side_, lin((300, 150), (300, 338), "#ffd08a", "#ffa23c", "#ff8a1e", "#ec690e", "#bd4a06"))
    l.stroke(soft(Path([(226, 336) * 3, (440, 336) * 3], False), lambda f, x, y: (warp(f, x, y)[0], warp(f, x, y)[1] - 14), 4), "#8f3404", 6, o=42)
    l.stroke(soft(Path([(168, 170, 168, 170, 260, 170), (376, 170, 320, 170, 412, 170), (436, 214, 434, 186, 436, 214)], False), warp, 4), "#fff0d2", 8, o=88)
    # Air mail stripe on the rolled edge.
    l.fill(soft(rrect(163, 182, 238, 22, 6), warp, 4, n=1), "#fff3dc")
    for i in range(8):
        x = 168 + 28 * i
        l.fill(soft(poly((x, 201), (x + 10, 185), (x + 24, 185), (x + 14, 201)), warp, 4, n=1), "#e83246" if i % 2 else "#2265c1")
    l.stroke(side_, orange.dark, 7)
    # The sign of a feed: with every letter its waves light up one after another.
    sx, sy = 282, 312
    sign = l.group(pivot=(sx + 30, sy - 30), s=B(lambda f: (100 * (1 + 0.13 * fat(f)),) * 2, 3))
    for i, r in enumerate((0, 34, 63)):
        def beat(f, i=i):
            return max(during(f, a + 3 + 4 * i, a + 13 + 4 * i, 4) for a in (*eats, burp + 6, burp + 26))
        part = sign.group(pivot=(sx, sy), s=B(lambda f, beat=beat: (100 + 9 * beat(f),) * 2, 3))
        tint = B(lambda f, beat=beat: mix("#fff6e2", "#ffe95c", beat(f)), 3)
        if not r:
            part.fill(ell(sx, sy, 17), orange.dark)
            part.fill(ell(sx, sy, 11.5), tint)
        else:
            a = arc(sx - 4, sy + 4, r, r, 270, 360, 4)
            part.stroke(a, orange.dark, 25)
            part.stroke(a, tint, 14.5)

    # The flag lies down while the box is hungry and jumps up when it is full.
    flag_r = keyed((0, 0), (9, 0), (24, -86, "out"), (32, -79), (40, -82), (shut + 2, -82, "out"), (shut + 9, 9), (shut + 18, -9), (shut + 27, 5),
                   (shut + 36, -2), (burp, 0), (burp + 8, -13), (burp + 18, 8), (burp + 30, -4), (burp + 44, 0), (END, 0))
    fl = t.layer("flag", box, pivot=(388, 246), d=B(lambda f: (6 * max(0, fat(f)), 0), 3), r=B(flag_r, 2))
    red = enamel("#f2323f")
    pole = poly((388, 246), (388, 80), closed=False)
    fl.stroke(pole, red.dark, 24)
    fl.stroke(pole, "#f2323f", 11)
    fl.stroke(pole.move(-2.5, 0), "#ff9a92", 4)
    q = rrect(386, 50, 66, 52, 6)
    fl.stroke(q, red.dark, 15)
    body(fl, q, red, w=5, edge=5, inset=6)
    fl.fill(ell(388, 246, 17), red.dark)
    fl.fill(ell(387, 245, 10), rad((384, 241), 14, "#ffffff", "#ffb0a8", "#f2323f"))

    front = t.layer("mouth", box)

    def arch(x, w, y0, y1):
        k = w / 2
        return Path([(x - k, y1) * 3, (x - k, y0 + k, x - k, y0 + k, x - k, y0 + k * 0.45), (x, y0, x - k * 0.55, y0, x + k * 0.55, y0),
                     (x + k, y0 + k, x + k, y0 + k * 0.45, x + k, y0 + k), (x + k, y1) * 3])
    rim = soft(arch(146, 134, 150, 338), warp, n=1)
    front.stroke(rim, orange.dark, 16)
    front.fill(rim, lin((80, 150), (212, 338), "#ffd9a0", "#ffa23c", "#e8700f"))
    hole = soft(arch(146, 100, 168, 326), warp, n=1)
    front.fill(hole, lin((146, 168), (146, 326), "#2c0d02", "#5e2407"))
    front.stroke(hole, orange.dark, 6)
    front.stroke(rim, orange.dark, 7)

    inside = t.layer("letters", box).clip(soft(arch(146, 95, 171, 323), warp, n=1))
    papers = ("#ffffff", "#bfe3ff", "#ffe7b8", "#ffffff")

    def way(i):
        """Where the i-th letter is, q from 0 to 1: over the box and round into the mouth from the left."""
        a, b, c, d = ((316, 74), (250, 70), (330, 88), (232, 66))[i], ((180, 26), (110, 30), (170, 26), (120, 26))[i], ((42, 66), (22, 100), (30, 74), (26, 90))[i], (134, 226)

        def at(q):
            u = 1 - q
            return tuple(u ** 3 * a[k] + 3 * u * u * q * b[k] + 3 * u * q * q * c[k] + q ** 3 * d[k] for k in (0, 1))
        return at
    # Behind the pile the swallowed ones slide on into the dark.
    for i, a in enumerate(eats):
        g = inside.group(d=B(lambda f, a=a: (134 + 74 * smooth((f - a) / 9), 226 + 40 * smooth((f - a) / 9)), 2), r=B(lambda f, a=a: 8 + 30 * smooth((f - a) / 9), 2),
                         s=B(lambda f, a=a: (70 - 14 * smooth((f - a) / 9),) * 2, 2), o=B(lambda f, a=a: 100 if a <= f < a + 10 else 0, 1))
        envelope(g, 88, 58, papers[i])
    for i, (x, y, r, c, up) in enumerate(((150, 292, 12, "#ffe7b8", 74), (140, 296, -14, "#ffffff", 46), (152, 292, -9, "#bfe3ff", 22), (139, 306, 8, "#ffffff", 8))):
        level = (lambda f, up=up, i=i: -up * smooth((f - eats[i] - 2) / 7) * (1 - smooth((f - burp) / 7))
                 - 7 * sum(max(0.0, settle(f, a + 2, 1, 16, 0.14)) for a in eats) - 12 * max(0.0, settle(f, burp + 9, 1, 22, 0.1)))
        g = inside.group(d=B(lambda f, x=x, y=y, level=level: (x, y + 9 * during(f, 12, 34, 10) + level(f)), 2),
                         r=B(lambda f, r=r, i=i: r + (6 if i % 2 else -6) * settle(f, burp + 8, 1, 22, 0.08) * calm(f), 3))
        envelope(g, 98, 63, c)

    # The door hangs open (1), and shuts over the mouth (-1).
    h = keyed((0, 1), (9, 1), (22, 1.24), (30, 1.12), (shut - 9, 1.18, "in"), (shut, -1, "hold"), (burp, -1, "out"), (burp + 5, 1.42), (burp + 14, 0.72),
              (burp + 23, 1.2), (burp + 32, 0.9), (burp + 42, 1.05), (burp + 52, 1), (END, 1))
    knock = cache(lambda f: h(f) + (sum(0.13 * settle(f, a, 1, 13, 0.16) for a in eats) if f < shut - 9 else 0.0))
    hung = Path([(85, 336) * 3, (77, 388, 78, 360, 77, 416), (146, 420, 104, 422, 188, 422), (215, 388, 215, 416, 214, 360), (207, 336) * 3])
    shutp = arch(146, 116, 160, 336)

    def door(f):
        k = knock(f)
        base = 338 + warp(f, 146, 338)[1] - 338
        if k >= 0:
            return hung.map(lambda x, y: (warp(f, x, 338)[0], base + (y - 338) * k))
        puff = 1 + 0.04 * max(0.0, fat(f))
        return shutp.map(lambda x, y: warp(f, 146 + (x - 146) * puff, 338 + (y - 338) * -k))
    for name, seen, mat, box_ in (("door in", lambda f: knock(f) >= 0, Mat(orange.line, ["#e8700f", "#ff9a30", "#ffbe6a"], "#ffe2b4", "#a23c04"), (78, 336, 214, 420)),
                                  ("door", lambda f: knock(f) < 0, orange, (80, 150, 212, 340))):
        d = t.layer(name, box, o=B(lambda f, seen=seen: 100 if seen(f) else 0, 1))
        # While its other side shows, this one lies flat on the hinge.
        flat = [q.map(lambda x, y: (x, 338 + (y - 338) * 0.02)) for q in (hung, shutp)][mat is orange]
        dm = Morph(lambda f, seen=seen, flat=flat: door(f) if seen(f) else flat, 2)
        d.stroke(dm, orange.dark, 15)
        body(d, dm, mat, w=6, edge=5, ang=76, box=box_, lo=0)
        if mat is orange:
            d.stroke(Morph(lambda f: arc(146 + 0, warp(f, 146, 214)[1], 42, 42, 196, 262, 3), 3), "#fff0d2", 8, o=80)
            k = d.group(pivot=(146, 250), s=B(lambda f: (100 * (1 + 0.1 * fat(f)),) * 2, 3))
            k.fill(ell(146, 254, 17), orange.dark)
            k.fill(ell(146, 252, 11), rad((142, 247), 15, *GOLD.fill[3:6]))
        else:
            d.group(d=B(lambda f: (0, 60 * knock(f) - 60 + warp(f, 146, 338)[1] - 338), 2)).fill(ell(146, 398, 8), orange.dark)

    # They come in over the box one after another.
    for i, a in enumerate(eats):
        at, t0 = way(i), a - 25

        def q(f, t0=t0):
            return ((f - t0) / 25) ** 1.25
        g = t.layer("letter", box, pivot=(0, 0), ip=t0, op=a, d=B(lambda f, at=at, q=q: at(q(f)), 2, t0, a),
                    r=B(lambda f, q=q, i=i: lerp((-44, -30, -40, -34)[i], 8, smooth(q(f))) + 9 * math.sin(f * 0.5 + i) * (1 - q(f)), 2, t0, a),
                    s=B(lambda f, q=q: (70 * smooth(q(f) / 0.16) + 30 * math.sin(math.pi * clamp(q(f))),) * 2, 2, t0, a))
        envelope(g, 88, 58, papers[i])

    burst(t, box, (112, 226), 9, burp + 1, confetti(("#e83246", "#ffffff", "#2f7be0"), 19, 11), power=118, up=0.6, spread_=150, dur=40, seed=2, stagger=0.3, lead=-150, flip=True, fall=0.8)
    bird(t, box, burp, 62)
    shine(l, side_, (146, 150, 454, 338), 128, 164, 0.6)
    spark(t, 226, 176, 0, 38, parent=box, dur=26)
    spark(t, 432, 292, 118, 34, parent=box)
    spark(t, 100, 190, 142, 34, parent=box, dur=36)


def bird(t, parent, t0, life):
    """The letter that came out with wings on: out to the left, round, and away over the box."""
    t1 = t0 + life
    pts = [(132, 232), (114, 172), (130, 104), (184, 74), (244, 84), (304, 78), (346, 46), (366, 24)]

    def at(f):
        q = clamp((f - t0) / life) ** 0.84 * (len(pts) - 1)
        i = min(int(q), len(pts) - 2)
        a, b, c, d = pts[max(i - 1, 0)], pts[i], pts[i + 1], pts[min(i + 2, len(pts) - 1)]
        k = q - i
        return tuple(0.5 * (2 * b[j] + (c[j] - a[j]) * k + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * k * k + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * k ** 3) for j in (0, 1))
    beat = (lambda f: math.cos((f - t0) * 0.5))
    l = t.layer("winged letter", parent, pivot=(0, 0), ip=t0, op=t1, d=B(lambda f: (at(f)[0], at(f)[1] + 5 * beat(f - 3)), 2, t0, t1),
                r=B(lambda f: keyed((t0, -46), (t0 + 14, -20), (t0 + 28, 14), (t0 + 44, 8), (t1, -10))(f), 3, t0, t1),
                s=B(lambda f: (92 * smooth((f - t0) / 8 + 0.3) * (1 - 0.88 * smooth((f - t1 + 22) / 22)),) * 2, 2, t0, t1))
    for s in (-1, 1):
        w = l.group(pivot=(s * 34, 2), r=B(lambda f, s=s: s * (-12 + 38 * beat(f)), 2, t0, t1))
        p = spline((s * 26, 8, 0), (s * 40, -26), (s * 66, -48), (s * 94, -52, 0), (s * 90, -30), (s * 80, -24, 0), (s * 80, -10), (s * 66, -4, 0), (s * 62, 8), (s * 44, 15))
        w.stroke(p, INK, 12)
        w.fill(p, lin((s * 30, 14), (s * 90, -50), "#a9c3e6", "#eaf3ff", "#ffffff"))
        w.stroke(spline((s * 42, -4), (s * 56, -20), (s * 74, -26), closed=False), INK, 3.4, o=50)
    envelope(l, 78, 54)


@trophy("seeker", fit=(0.96, (262, 474)))
def seeker(t):
    """It creeps along with a narrowed eye, left, right, and there it is: the eye goes wide, the hat goes off."""
    c, R = (226, 258), 132
    found, lands, shakes = 66, 97, 113
    look = keyed((0, 0), (9, 0), (17, -27), (38, -29), (47, 29), (62, 30), (found, 22), (found + 8, 0), (lands, 0), (lands + 9, 7), (shakes, 7), (shakes + 10, 0),
                 (152, 0), (160, -9), (170, -9), (178, 0), (END, 0))
    lookv = keyed((0, 0), (9, 0), (20, 9), (38, 7), (47, 9), (found, 6), (found + 6, -3), (lands, -6), (lands + 8, -19), (shakes, -19), (shakes + 10, 0), (END, 0))
    lids = keyed((0, 0.86), (8, 0.86), (15, 0.40), (24, 0.46), (40, 0.36), (48, 0.46), (found - 3, 0.36, "out"), (found + 5, 1.2), (lands - 1, 1.08, "in"), (lands + 3, 0.12),
                 (lands + 10, 0.60), (shakes + 1, 0.55), (shakes + 5, 0.015), (shakes + 22, 0.015), (shakes + 28, 0.95), (148, 0.86), (156, 0.86), (160, 0.06), (166, 0.92), (174, 0.86), (END, 0.86))
    big = keyed((0, 1), (10, 1), (18, 0.94), (found - 2, 0.94, "out"), (found + 8, 1.27), (found + 17, 1.13), (found + 26, 1.2), (lands, 1.15), (lands + 8, 1.0), (END, 1))
    wag = cache(lambda f: math.sin((f - shakes) * 0.54) * during(f, shakes, shakes + 27, 9))
    lean = cache(lambda f: keyed((0, 0), (9, 0), (15, 0.05), (32, -0.20), (43, -0.18), (59, 0.21), (found - 1, 0.19, "out"), (found + 9, -0.07), (found + 20, 0.03),
                                 (lands, 0), (END, 0))(f) + 0.105 * wag(f))
    jolt = keyed((0, 0), (9, 0), (20, 0.07), (32, 0.05), (45, 0.08), (found - 4, 0.06), (found + 7, 0.21), (found + 17, 0.135), (lands - 3, 0.165), (lands + 7, -0.05), (lands + 16, 0.03), (lands + 23, 0),
                 (shakes + 26, 0.03), (shakes + 36, 0), (END, 0))
    slide = keyed((0, 0), (12, 0), (34, -4), (43, -3), (60, 12), (found, 12), (found + 14, 0), (END, 0))
    root = pose(t, "body", None, (330, 474), d=lambda f: (slide(f), 0), lean=lean, squash=cache(jolt))
    # The lens is a head on the neck of its handle: it comes a little late and nods further.
    neck = (c[0] + R * 0.72, c[1] + R * 0.72)
    nod = (lambda f: 34 * (lean(f) - lean(max(0, f - 4))) + 13 * lean(max(0, f - 2)) + 1.4 * math.sin(TAU * f / END))
    head = t.null("head", root, pivot=neck, r=B(nod, 2))
    halo(t, c, 190, "#8fd4ff", 0.5, lambda f: 0.75 + 0.35 * during(f, found, found + 38, 9), head)
    burst(t, head, c, 13, found, stars(19, GOLD), power=214, up=0.85, spread_=250, dur=46, seed=11, stagger=0.25, fall=0.3)

    wood = enamel("#b5452c")
    h = t.layer("handle", root, pivot=c, r=-45)
    hx, hy = c[0], c[1] + R
    grip = poly((hx - 26, hy + 52), (hx + 26, hy + 52), (hx + 32, hy + 160, 24), (hx - 32, hy + 160, 24), r=8)
    neck_ = rrect(hx - 18, hy - 4, 36, 62, 5)
    for q, m in ((neck_, GOLD), (grip, wood)):
        h.stroke(q, m.dark, 16)
        body(h, q, m, ang=12, w=6, edge=6)
    for yy in (hy + 62, hy + 138):
        b = rrect(hx - 31, yy, 62, 14, 6)
        h.stroke(b, GOLD.dark, 12)
        h.fill(b, lin((hx - 31, 0), (hx + 31, 0), *round_bands(GOLD)))
    h.stroke(poly((hx - 13, hy + 92), (hx - 14, hy + 128), closed=False), "#ffd9c8", 7, o=80)

    g = t.layer("glass", head)
    e = ell(*c, R - 16)
    g.fill(e, rad((c[0] - 30, c[1] - 40), R * 1.5, (0, "#f4fdff"), (0.5, "#bfe9ff"), (1, "#5cb2ee")))

    # The eye behind the glass. The nearer it looks, the larger the lens makes it.
    def almond(f, up, low, wide=98):
        k = big(f)

        def at(x, y):
            return c[0] + x * k, c[1] + y * k
        return Path([(*at(-wide, 4), *at(-wide + 10, 4 + 20 * low), *at(-wide + 26, 4 - 60 * up)), (*at(wide, 4), *at(wide - 26, 4 - 60 * up), *at(wide - 10, 4 + 20 * low)),
                     (*at(0, 4 + 56 * low), *at(48, 4 + 56 * low), *at(-48, 4 + 56 * low))])
    low = (lambda f: 0.03 + 0.97 * lids(f))
    m = Morph(lambda f: almond(f, lids(f) * 1.02, low(f)), 2)
    skin = Morph(lambda f: almond(f, max(1.0, lids(f)) * 1.24, max(1.0, low(f)) * 1.16, 104), 3)
    eye_ = t.layer("eye", head).clip(e)
    eye_.fill(skin, lin((c[0], c[1] - 70), (c[0], c[1] + 70), "#5aa9e2", "#8ccdf4", "#74bdec"))
    eye_.stroke(skin, "#2f74b4", 5, o=75)
    eye_.stroke(m, "#17304f", 17)
    eye_.fill(m, lin((c[0], c[1] - 60), (c[0], c[1] + 60), "#cbd9ea", "#ffffff", "#ffffff"))
    iris = t.layer("iris", head).clip(m)
    ig = iris.group(pivot=c, d=B(lambda f: (look(f) * big(f), lookv(f) * big(f)), 2), s=B(lambda f: (100 * big(f) ** 1.25,) * 2, 2))
    ig.fill(ell(*c, 47), "#0f3b2a")
    ig.fill(ell(*c, 42), rad((c[0], c[1] + 12), 49, (0, "#c8ff9e"), (0.5, "#4fc45c"), (1, "#16703f")))
    ig.stroke([poly((c[0] + 25 * math.cos(a), c[1] + 25 * math.sin(a)), (c[0] + 36 * math.cos(a), c[1] + 36 * math.sin(a)), closed=False)
               for a in (TAU * i / 12 for i in range(12))], "#0f5a34", 3.6, o=55)
    pup = ig.group(pivot=c, s=B(lambda f: (100 * (1 - 0.2 * during(f, 14, found, 8) + 0.24 * during(f, found, lands + 4, 8)),) * 2, 3))
    pup.fill(ell(*c, 22), "#0a1a18")
    # What it found shines in the pupil.
    pup.group(pivot=c, r=B(lambda f: 3 * (f - found), 3, 0, END), s=B(lambda f: (100 * during(f, found, lands + 2, 9),) * 2, 3)).fill(spark_path(23, 0.26).move(*c), "#ffe36b")
    ig.fill(ell(c[0] - 14, c[1] - 16, 12), "#ffffff")
    ig.fill(ell(c[0] + 14, c[1] + 14, 5.5), "#ffffff", o=80)

    top = t.layer("rim", head)
    top.fill(ell(*c, R - 16), rad(c, R - 16, (0.72, "#0e4a86", 0), (1, "#0e4a86", 0.6)))
    top.stroke(arc(*c, R - 34, R - 34, 196, 250, 5), "#ffffff", 13, o=90)
    top.stroke(arc(*c, R - 34, R - 34, 262, 272, 3), "#ffffff", 13, o=90)
    top.stroke(arc(*c, R - 32, R - 32, 24, 66, 4), "#ffffff", 7, o=55)
    for a, b in ((found, found + 32), (140, 174)):
        shine(top, e, e.bbox(), a, b, 0.6)
    r_ = ell(*c, R)
    top.stroke(r_, GOLD.dark, 42)
    top.stroke(r_, lin((c[0] - R, c[1] - R), (c[0] + R, c[1] + R), *GOLD.fill, "#b5640f"), 26)
    top.stroke(ell(*c, R + 8), lin((c[0] - R, c[1] - R), (c[0] + R, c[1] + R), (0, GOLD.hi, 1), (0.5, GOLD.hi, 0.1)), 4.5)
    top.stroke(ell(*c, R - 9), lin((c[0] + R, c[1] + R), (c[0] - R, c[1] - R), (0, GOLD.hi, 0.9), (0.5, GOLD.hi, 0)), 4)

    # The hat: thrown off, down again the wrong way, shaken straight.
    fly = (lambda f: 4 * clamp((f - found - 1) / (lands - found - 1)) * (1 - clamp((f - found - 1) / (lands - found - 1))))
    askew = keyed((0, -13), (9, -13), (14, -9), (32, -17), (44, -16), (59, -8), (found + 1, -8, "out"), (found + 16, -40), (lands, 19), (lands + 6, 26), (shakes, 24), (shakes + 7, 15),
                  (shakes + 12, 17), (shakes + 17, 2), (shakes + 23, 3), (shakes + 29, -15), (shakes + 38, -12), (shakes + 46, -13), (END, -13))
    over = keyed((0, 0), (found + 8, 0), (lands, 20), (shakes + 6, 20), (shakes + 28, 0), (END, 0))
    sit = keyed((0, 0), (lands, 0, "out"), (lands + 4, 15), (lands + 11, 9), (shakes, 12), (shakes + 28, 0), (END, 0))
    hc, hy = c[0] - 4, 136
    hat = t.layer("hat", head, pivot=(hc, hy), d=B(lambda f: (over(f), sit(f) - 74 * fly(f) - 3 * abs(wag(f))), 2), r=B(lambda f: askew(f) - 7 * wag(f), 2),
                  s=B(lambda f: (100 - 7 * fly(f), 100 + 3 * fly(f) - 9 * settle(f, lands, 1, 14, 0.15)), 2))
    felt = enamel("#8a6238")
    crown_ = spline((hc - 78, hy, 0), (hc - 74, hy - 50), (hc - 52, hy - 94), (hc - 22, hy - 100), (hc, hy - 86), (hc + 24, hy - 100), (hc + 54, hy - 92), (hc + 74, hy - 48), (hc + 78, hy, 0))
    brim = spline((hc - 140, hy - 4), (hc - 100, hy - 16), (hc, hy - 6), (hc + 100, hy - 16), (hc + 140, hy - 4), (hc + 96, hy + 20), (hc, hy + 30), (hc - 96, hy + 20))
    for q in (crown_, brim):
        hat.stroke(q, felt.dark, 16)
    body(hat, crown_, felt, w=7, edge=6)
    bandp = spline((hc - 79, hy - 30, 0), (hc, hy - 18), (hc + 79, hy - 30, 0), (hc + 80, hy, 0), (hc, hy + 8), (hc - 80, hy, 0))
    hat.fill(bandp, lin((hc - 80, hy - 28), (hc + 80, hy + 2), "#5a1420", "#c22a3c", "#8a1a2a", "#5a1420"))
    hat.stroke(bandp, felt.dark, 5)
    plume = hat.group(pivot=(hc + 38, hy - 16), r=B(lambda f: 4 * math.sin(TAU * 2 * f / END) + 0.8 * (askew(max(0, f - 5)) - askew(f)) + 16 * wag(f - 3) + 9 * math.sin(f * 0.6) * fly(f), 3))
    p = leaf(hc + 38, hy - 16, 42, 99, 36)
    body(plume, p, enamel("#23c5bc"), w=7, edge=3)
    plume.stroke(poly((hc + 38, hy - 16), (hc + 92, hy - 76), closed=False), "#187788", 4)
    jewel(hat, hc + 38, hy - 19, 11, "#ee3450")
    body(hat, brim, felt, w=7, edge=6, ang=80)
    spark(t, 130, 186, 0, 42, parent=head, dur=26)
    spark(t, 332, 332, found + 16, 44, parent=head)
    spark(t, 342, 168, 142, 38, parent=head, dur=36)


@trophy("author", fit=(0.985, (152, 486)))
def author(t):
    """It slams shut to a roll, springs open blank, and the pen dances the whole of it anew; the seal comes down."""
    paper = Mat(["#7a4a1c", "#a5702f", "#7a4a1c"], ["#fffaea", "#fdeabf", "#f0cf8f"], "#ffffff", "#c99a56")
    slam, up_, stamp = 30, 44, 134
    X, TOP, FOOT = 236, 76, 444
    length = keyed((0, 1), (8, 1), (20, 1.045, "in"), (slam, 0.135, "out"), (slam + 5, 0.175), (slam + 10, 0.135), (up_, 0.12, "out"), (up_ + 9, 1.075), (up_ + 17, 0.95),
                   (up_ + 26, 1.03), (up_ + 35, 0.99), (up_ + 44, 1), (stamp, 1), (stamp + 5, 0.955), (stamp + 13, 1.02), (stamp + 22, 0.995), (stamp + 30, 1), (END, 1))
    head = cache(lambda f: FOOT - (FOOT - TOP) * length(f))
    ring_shut = (lambda f: settle(f, slam, 0.17, 15, 0.13) if f < up_ + 4 else 0.0)
    squash = (lambda f: -0.02 * during(f, 9, 25, 9) + ring_shut(f) + 0.05 * during(f, up_ - 7, up_ + 3, 5) + 0.075 * settle(f, stamp, 1, 18, 0.1) * calm(f))
    tilt = keyed((0, 0), (8, 0), (20, 0.035), (slam, -0.02), (slam + 8, 0), (up_, 0), (up_ + 9, -0.10), (up_ + 19, 0.09), (up_ + 29, -0.05), (up_ + 40, 0), (END, 0))
    # A title, three lines, and the name.
    lines = [poly((130, 142), (258, 142), closed=False), poly((130, 190), (332, 190), closed=False), poly((130, 228), (326, 228), closed=False),
             poly((130, 266), (250, 266), closed=False),
             spline((136, 372), (154, 322), (168, 346), (158, 382), (184, 350), (204, 340), (200, 372), (226, 346), (246, 340), (244, 370), (266, 352), (290, 360), closed=False)]
    times = [(58, 66), (71, 78), (83, 90), (94, 99), (105, 122)]
    stroke = (lambda f: sum(0.05 * smooth((f - a) / (b - a)) * (1 - smooth((f - b) / 4)) for a, b in times[:4]))
    lean = cache(lambda f: tilt(f) - 0.02 + stroke(f) - 0.10 * settle(f, stamp + 3, 1, 26, 0.075) * smooth((f - stamp) / 4) * calm(f, 14))
    bow = cache(lambda f: 26 * settle(f, up_ + 8, 1, 21, 0.08) * smooth((f - up_ - 3) / 5) - 25 * settle(f, stamp + 2, 1, 20, 0.085) * smooth((f - stamp) / 3) * calm(f, 14))
    g = ground(t, X, 484, 180)
    g.tr["o"] = B(lambda f: 100, 6)
    dust(t, None, X - 90, 476, slam, 1.25, -1)
    dust(t, None, X + 90, 476, slam, 1.25, 1)
    root = pose(t, "body", None, (X, 482), lean=lean, squash=cache(squash), d=lambda f: (16 * during(f, up_ + 1, up_ + 17, 7) + 7 * during(f, stamp - 2, stamp + 18, 7), -16 * during(f, up_ + 1, up_ + 13, 6) - 26 * math.sin(math.pi * clamp((f - slam - 2) / 10))))

    def side(f, y):
        """How far the middle of the sheet has bellied out at the height y."""
        return bow(f) * math.sin(math.pi * clamp((y - head(f)) / max(FOOT - head(f), 60)))

    def edge(f):
        y0, m = head(f), (head(f) + FOOT) / 2
        thin = 7 * (length(f) - 1) / 0.07 if length(f) > 1 else 0
        x0, x1, b = 96 + thin, 376 - thin, bow(f) * 1.0
        q = (FOOT - y0) * 0.25
        return Path([(x0, y0) * 3, (x1, y0) * 3, (x1 - 5 + b, m, x1 - 5 + b, m - q, x1 - 5 + b, m + q), (x1, FOOT) * 3, (x0, FOOT) * 3,
                     (x0 + 5 + b, m, x0 + 5 + b, m + q, x0 + 5 + b, m - q)])
    sheet = Morph(edge, 2)
    l = t.layer("paper", root)
    l.stroke(sheet, paper.dark, 16)
    l.fill(sheet, lin((96, 76), (376, 444), *paper.fill))
    l.stroke(sheet.inset(14), "#dfb06a", 4.5, o=85)
    l.stroke(sheet.inset(24), "#b67a32", 2.4, o=60)
    for x in (120, 352):
        l.fill(spark_path(17, 0.37).move(x, 404), "#d19435")
        l.group(d=B(lambda f: (0, head(f) - TOP), 2)).fill(spark_path(17, 0.37).move(x, 116), "#d19435")
    # The sheet darkens where it goes round its rolls.
    l.fill(sheet, Grad(1, B(lambda f: (X, head(f) + 14), 2), B(lambda f: (X, head(f) + 62), 2), [(0, "#8a4f17", 0.62), (0.4, "#8a4f17", 0.22), (1, "#8a4f17", 0)]))
    l.fill(sheet, lin((X, FOOT - 50), (X, FOOT - 16), (0, "#8a4f17", 0), (1, "#8a4f17", 0.32)))

    below = Morph(lambda f: poly((40, head(f)), (440, head(f)), (440, 500), (40, 500)), 2)
    ink = t.layer("ink", root).clip(below)
    for i, (q, (a, b)) in enumerate(zip(lines, times)):
        w, col = ((17, "#3b5bd9"), (10, "#8c7657"), (10, "#8c7657"), (10, "#8c7657"), (9, "#1f2f8a"))[i]
        y = q.pts[0][1] if i < 4 else 356
        ink.group(d=B(lambda f, y=y: (side(f, y), 0), 2)).stroke(q, col, w, trim=(0, K((0, 100, "hold"), (slam + 4, 0, "hold"), (a, 0, "lin"), (b, 100, "hold"), (END, 100))))

    def roll(name, y, at, size):
        """One of the two rolls, a gold knob on each end of its rod."""
        r = t.layer(name, root, pivot=(X, y), d=B(at, 2), s=B(size, 2))
        for s in (-1, 1):
            q = ell(X + s * 176, y, 15, 13)
            r.stroke(q, GOLD.dark, 14)
            r.fill(q, rad((X + s * 176 - 3, y - 5), 18, *GOLD.fill[3:6]))
        b = rrect(X - 168, y - 23, 336, 46, 22)
        r.stroke(b, paper.dark, 16)
        r.fill(b, lin((0, y - 23), (0, y + 23), "#fffdf4", "#ffefc9", "#ebc684", "#b98139"))
        r.stroke(poly((X - 146, y - 11), (X + 118, y - 11), closed=False), "#ffffff", 5.5, o=95)
        for s in (-1, 1):
            q = ell(X + s * 160, y, 11, 23)
            r.stroke(q, paper.dark, 12)
            r.fill(q, lin((0, y - 22), (0, y + 22), "#fbe3b0", "#c08d4a"))
            r.stroke(ell(X + s * 160, y, 4, 10), paper.dark, 4)
    roll("foot roll", FOOT, lambda f: (0, 0), lambda f: (100, 100))
    # The more of the sheet is wound up, the thicker the roll.
    thick = (lambda f: 100 + 62 * clamp(1 - length(f)))
    roll("head roll", TOP, lambda f: (0, head(f) - TOP), lambda f: (100, thick(f)))

    # The pen: its tip runs along what it writes, by the length of the line, as the player trims it.
    flat = [q.flat(20) for q in lines]
    HALF = 118
    rest, turned_ = (316, 344), 33

    def middle(tip, deg, k):
        a = math.radians(deg)
        return tip[0] + HALF * k * math.sin(a), tip[1] - HALF * k * math.cos(a)

    @cache
    def writes(f):
        """The place of the tip while it writes and hurries on to the next line."""
        for i, (a, b) in enumerate(times):
            q = flat[i]
            if f <= a:
                if not i:
                    return q[0]
                a0 = times[i - 1][1]
                u, v, k = flat[i - 1][-1], q[0], smooth((f - a0) / (a - a0))
                return lerp(u[0], v[0], k), lerp(u[1], v[1], k) - 26 * math.sin(math.pi * k)
            if f <= b:
                seg = [0.0]
                for u, v in zip(q, q[1:]):
                    seg.append(seg[-1] + math.dist(u, v))
                want = seg[-1] * (f - a) / (b - a)
                j = next((n for n in range(1, len(seg)) if seg[n] >= want), len(seg) - 1)
                k = (want - seg[j - 1]) / ((seg[j] - seg[j - 1]) or 1)
                return lerp(q[j - 1][0], q[j][0], k), lerp(q[j - 1][1], q[j][1], k)
        return flat[-1][-1]
    size = keyed((0, 1), (8, 1), (22, 0.92), (54, 0.82), (104, 0.84), (124, 0.95), (134, 1), (END, 1))
    aim = keyed((0, 33), (8, 33), (20, 8), (slam, 12, "io"), (57, 60 - 360), (66, 57 - 360), (78, 38 - 360), (83, 50 - 360), (90, 36 - 360), (94, 46 - 360), (99, 40 - 360),
                (105, 44 - 360), (122, 27 - 360), (127, 24 - 360, "out"), (stamp + 1, 36 - 360, "out"), (stamp + 7, 45 - 360), (stamp + 17, 25 - 360), (stamp + 27, 36 - 360), (stamp + 35, 33 - 360), (END, 33 - 360))
    m0, m1 = middle(rest, 33, 1), middle(lines[0].pts[0][:2], 60, 0.82)
    mx = keyed((0, m0[0]), (8, m0[0]), (20, 336), (slam, 330), (44, 282), (57, m1[0]), (END, m1[0]))
    my = keyed((0, m0[1]), (8, m0[1]), (20, 206), (slam, 226, "out"), (slam + 9, 166), (45, 178), (57, m1[1]), (END, m1[1]))

    @cache
    def pen_at(f):
        k, a = size(f), math.radians(aim(f))
        if f < 57:
            return mx(f) - HALF * k * math.sin(a), my(f) + HALF * k * math.cos(a)
        x, y = writes(f)
        x += side(f, y)
        # Its work done, it draws back, and the blow of the seal throws it up.
        w = smooth((f - 122) / 9)
        hop = 40 * math.sin(math.pi * clamp((f - stamp) / 19)) + 8 * math.sin(math.pi * clamp((f - stamp - 19) / 11))
        return lerp(x, rest[0], w), lerp(y, rest[1], w) - hop
    near = (lambda f: 1 - during(f, 6, 57, 12) * 0.75)
    sh = t.layer("pen shadow", root, pivot=(0, 0), d=B(lambda f: (pen_at(f)[0] + 14, pen_at(f)[1] + 10), 1), r=B(aim, 2), s=B(lambda f: (100 * size(f),) * 2, 3),
                 o=B(lambda f: 26 * near(f) * smooth((length(f) - 0.7) / 0.2), 3)).clip(poly((-90, -190), (90, -190), (90, 20), (-90, 20)))
    sh.fill(poly((0, 0), (15, -42), (17, -200), (-17, -200), (-15, -42), r=6), "#4a2a08")
    pen = t.layer("pen", root, pivot=(0, 0), d=B(pen_at, 1), r=B(lambda f: aim(f) + 3.2 * math.sin(f * 0.6) * during(f, 58, 122, 6), 1), s=B(lambda f: (100 * size(f),) * 2, 3))
    navy = enamel("#2b4fd0")
    nib = spline((0, 0, 0), (14, -30), (17, -58, 0), (-17, -58, 0), (-14, -30))
    grip_ = poly((-19, -56), (19, -56), (23, -98), (-23, -98), r=4)
    barrel = poly((-25, -96), (25, -96), (26, -238, 22), (-26, -238, 22), r=3)
    for q, m in ((nib, GOLD), (grip_, navy), (barrel, navy)):
        pen.stroke(q, m.dark, 15)
    body(pen, nib, GOLD, w=5, edge=4, ang=20)
    pen.stroke(poly((0, -4), (0, -36), closed=False), GOLD.dark, 3.4)
    pen.fill(ell(0, -38, 4.4), GOLD.dark)
    body(pen, grip_, navy, w=5, edge=5, ang=10)
    body(pen, barrel, navy, w=6, edge=6, ang=8)
    jewel(pen, 0, -214, 10, "#1cdeff")
    for y, h in ((-106, 13), (-192, 11)):
        b = rrect(-28, y, 56, h, 4)
        pen.stroke(b, GOLD.dark, 10)
        pen.fill(b, lin((-28, 0), (28, 0), *round_bands(GOLD)))
    clip_ = poly((15, -226), (26, -226), (26, -134), (17, -126), r=4)
    pen.stroke(clip_, GOLD.dark, 9)
    pen.fill(clip_, lin((15, 0), (28, 0), *GOLD.fill[:4]))
    pen.stroke(poly((-13, -120), (-13, -180), closed=False), "#cfe0ff", 7, o=85)
    shine(pen, barrel, barrel.bbox(), 30, 56, 0.8)
    shine(pen, barrel, barrel.bbox(), 142, 172, 0.8)

    # The seal: it stays on the sheet till the roll goes over it, and comes down again as a stamp.
    wax, (sx, sy) = enamel("#e0263a"), (326, 402)

    def seal(name, ip, op, d, s, r, tails):
        q = t.layer(name, root, pivot=(sx, sy), ip=ip, op=op, d=d, s=s, r=r)
        blob = spline(*[(sx + (41 + 4 * math.sin(i * 2.3)) * math.cos(TAU * i / 11), sy + (41 + 4 * math.sin(i * 2.3)) * math.sin(TAU * i / 11)) for i in range(11)])
        for e in (-1, 1):
            u = q.group(pivot=(sx, sy), r=B(lambda f, e=e: e * tails(f), 2, ip, op))
            tail = poly((sx, sy), (sx + e * 33, sy), (sx + e * 52, sy + 72), (sx + e * 31, sy + 61), (sx + e * 16, sy + 76))
            u.stroke(tail, wax.dark, 13)
            u.fill(tail, lin((sx, sy), (sx, sy + 74), "#8a0a34", "#f82448"))
        q.stroke(blob, wax.dark, 15)
        body(q, blob, wax, w=5, edge=5)
        q.stroke(ell(sx, sy, 26), wax.dark, 5, o=70)
        arrow = poly((sx, sy - 20), (sx + 18, sy), (sx + 7, sy), (sx + 7, sy + 17), (sx - 7, sy + 17), (sx - 7, sy), (sx - 18, sy), r=2)
        q.fill(arrow, "#ffe1dc")
        return q
    seal("seal", 0, slam, (0, 0), (100, 100), -8, lambda f: 0).clip(Morph(lambda f: poly((sx - 90, head(f)), (sx + 90, head(f)), (sx + 90, 500), (sx - 90, 500)), 2, 0, slam))
    b0 = stamp - 22
    drop = keyed((b0, 0), (b0 + 11, 0.03), (stamp, 1), (END, 1))
    fall = keyed((b0, 0), (b0 + 11, -0.04, "in"), (stamp, 1), (END, 1))
    mark = t.layer("seal shadow", root, pivot=(sx, sy + 6), ip=b0 + 6, op=stamp + 1, s=B(lambda f: (150 - 45 * fall(f),) * 2, 2, b0 + 6, stamp + 1), o=B(lambda f: 36 * smooth((f - b0 - 6) / 8), 2, b0 + 6, stamp + 1))
    mark.fill(ell(sx, sy + 6, 46, 42), rad((sx, sy + 6), 46, (0, "#4a2008", 1), (0.6, "#4a2008", 0.8), (1, "#4a2008", 0)))
    burst(t, root, (sx, sy), 11, stamp, drops(10, "#ff4a5e", "#8a0a34"), power=104, up=0.7, spread_=290, dur=28, seed=4, stagger=0.2, fall=0.3)
    grow = keyed((b0, 0, "pop"), (b0 + 10, 1.42), (stamp - 4, 1.5, "in"), (stamp, 0.88, "out"), (stamp + 5, 1.14), (stamp + 12, 0.96), (stamp + 20, 1.02), (stamp + 28, 1), (END, 1))
    seal("stamp", b0, END, B(lambda f: (lerp(-104, 0, drop(f)), lerp(-300, 0, fall(f))), 2, b0, END), B(lambda f: (100 * grow(f),) * 2, 1, b0, END),
         B(lambda f: keyed((b0, -60), (stamp - 5, 10), (stamp, -8), (END, -8))(f), 2, b0, END),
         keyed((b0, 0), (b0 + 9, 0), (stamp - 5, -34, "in"), (stamp, -30, "out"), (stamp + 6, 22), (stamp + 14, -7), (stamp + 22, 3), (stamp + 30, 0), (END, 0)))
    spark(t, 366, 366, stamp + 3, 46, parent=root, dur=36)
    spark(t, 112, 146, 0, 36, parent=root, dur=24)
    spark(t, 118, 330, 146, 34, parent=root, dur=34)


@trophy("timetable", fit=(0.98, (256, 488)))
def timetable(t):
    """The hands race to the hour, it goes off and hops mad from foot to foot, till a hand slaps it quiet."""
    c, R = (256, 288), 140
    FLOOR, FEET = 478, 116
    rings, slap = 58, 128
    STEP = 23               # frames for two hops, one on each foot
    mad = cache(lambda f: during(f, rings, slap + 1, 7))
    beat = (lambda f: math.sin(TAU * (f - rings) / STEP) * mad(f))
    air = (lambda f: math.cos(TAU * (f - rings) / STEP) ** 2 * mad(f))
    buzz = (lambda f: math.sin(f * 0.72) * mad(f))
    # It holds its breath while the hands race, and sags with a sigh when it is over.
    flat = keyed((0, 0), (12, 0), (34, 0.03), (rings - 7, 0.115, "out"), (rings + 3, -0.07), (rings + 12, 0), (slap - 3, 0, "in"), (slap + 2, 0.31), (slap + 9, 0.20), (slap + 14, 0.25),
                 (slap + 22, 0.10, "out"), (slap + 29, -0.055), (slap + 40, 0.035), (slap + 48, 0), (END, 0))
    tremble = (lambda f: math.sin(f * 0.72) * smooth((f - 28) / 28) * (1 if f < rings else 0))

    @cache
    def turn(f):
        return 7.6 * beat(f) + 0.7 * tremble(f)

    def place(f):
        """It stands on the foot it leans to, and hops from one to the other."""
        a = math.radians(turn(f))
        p = FEET if a > 0 else -FEET
        return p * (1 - math.cos(a)) - 9 * beat(f - 2), -FEET * abs(math.sin(a)) - 15 * air(f)
    shadow_of(t, 484, 146, height=lambda f: 4 * place(f)[1], wide=flat)
    for i in range(6):
        a = rings + STEP / 4 + STEP / 2 * i
        if a < slap - 6:
            dust(t, None, 256 + FEET * (1 if i % 2 == 0 else -1), 478, round(a) - 2, 0.62, 1 if i % 2 == 0 else -1, dur=22)
    dust(t, None, 256, 478, slap, 1.5)
    for i, (a, s) in enumerate(((rings + 2, -1), (rings + 12, 1), (rings + 26, -1), (rings + 38, 1))):
        burst(t, None, (256 + s * 128, 118), 5, a, stars(17, GOLD), power=104, up=0.75, spread_=86, lead=-90 + s * 62, dur=38, seed=20 + i, stagger=1.5, fall=0.35)
    root = pose(t, "body", None, (256, FLOOR), d=place, r=turn, squash=cache(lambda f: flat(f) + 0.055 * (1 - math.cos(TAU * 2 * (f - rings) / STEP)) / 2 * mad(f) - 0.03 * air(f)),
                lean=lambda f: 0.018 * tremble(f) + 0.055 * beat(f - 3))
    red = enamel("#f0323e")
    for s in (-1, 1):
        leg = t.layer("leg", root, pivot=(256 + s * 78, 392), r=B(lambda f, s=s: s * (15 * air(f) - 26 * max(0.0, flat(f))) + 4 * tremble(f), 2))
        p = poly((256 + s * 74, 384), (256 + s * FEET, 462), closed=False)
        leg.stroke(p, SILVER.dark, 38)
        leg.stroke(p, lin((150, 400), (362, 470), *SILVER.fill), 22)
        leg.stroke(p.move(-5, 0), "#ffffff", 5, o=75)
        q = ell(256 + s * 118, 466, 24, 13)
        leg.stroke(q, red.dark, 13)
        leg.fill(q, lin((0, 454), (0, 480), "#ff8a86", "#f0323e", "#a80d26"))
    hammer = t.layer("hammer", root, pivot=(256, 146), r=B(lambda f: 31 * buzz(f) + 7 * tremble(f) + settle(f, slap, 14, 12, 0.13) * calm(f), 1))
    hammer.stroke(poly((256, 146), (256, 84), closed=False), SILVER.dark, 20)
    hammer.stroke(poly((256, 146), (256, 84), closed=False), "#d5deea", 8)
    knob = rrect(235, 54, 42, 35, 12)
    hammer.stroke(knob, SILVER.dark, 14)
    body(hammer, knob, SILVER, w=5, edge=3)
    # The bells jump on their stems at every stroke; the slap knocks them down askew.
    for s in (-1, 1):
        axis = s * 34
        jump = (lambda f, s=s: 11 * abs(math.sin(f * 0.36 + 0.8 * s)) * mad(f) + 3 * abs(tremble(f)) - 7 * during(f, slap, slap + 16, 6))
        stem = t.layer("stem", root, pivot=(256 + s * 98, 154), r=axis)
        x = 256 + s * 98
        stem.stroke(poly((x, 100), (x, 184), closed=False), SILVER.dark, 23)
        stem.stroke(poly((x, 100), (x, 184), closed=False), "#c3cfe0", 9)
        bl = t.layer("bell", root, pivot=(x, 154), d=B(lambda f, jump=jump, axis=axis: (jump(f) * math.sin(math.radians(axis)), -jump(f) * math.cos(math.radians(axis))), 2),
                     r=B(lambda f, s=s, axis=axis: axis + 9 * math.sin(f * 0.72 + 1.6 * s) * mad(f) + s * settle(f, slap, 17, 15, 0.1) * calm(f), 1))
        b = Path([(x - 71, 134, x - 71, 134, x - 69, 82), (x, 64, x - 42, 64, x + 42, 64), (x + 71, 134, x + 69, 82, x + 71, 134), (x, 147, x + 42, 147, x - 42, 147)])
        bl.stroke(b, GOLD.dark, 16)
        body(bl, b, GOLD, w=6, edge=7)
        bl.stroke(arc(x, 130, 65, 13, 14, 166, 5), GOLD.hi, 4, o=85)
        tip_ = ell(x, 60, 13)
        bl.stroke(tip_, GOLD.dark, 13)
        bl.fill(tip_, rad((x - 4, 55), 18, *GOLD.fill[3:6]))
    l = t.layer("case", root)
    b = ell(*c, R)
    for k in (1, 0.5):
        l.stroke(b.move(0, 9 * k), red.dark, 16)
    l.fill(b.move(0, 9), "#8c0f20")
    l.stroke(b, red.dark, 16)
    body(l, b, red, w=7, edge=8)
    for angle in range(0, 360, 30):
        a = math.radians(angle)
        jewel(l, c[0] + 124 * math.cos(a), c[1] + 124 * math.sin(a), 6, "#ffc62b")
    face = ell(*c, 106)
    l.stroke(face, red.dark, 18)
    l.stroke(face, lin((150, 180), (362, 390), *SILVER.fill), 8)
    l.fill(face, rad((236, 254), 150, (0, "#ffffff"), (0.65, "#f3f6fb"), (1, "#c9d5e6")))
    big = keyed((0, 0), (8, -14, "in"), (30, 330, "lin"), (46, 900, "out"), (rings, 1082), (rings + 6, 1078), (rings + 12, 1080), (END, 1080))
    # The schedule itself: full speed, half speed, the quiet hours. Each lights up as the hand runs over it.
    for i, (a0, a1, col) in enumerate(((-90, 30, "#34c77b"), (34, 146, "#ffb52e"), (150, 266, "#3b82f6"))):
        zone = arc(*c, 86, 86, a0 + 6, a1 - 6, 6)
        l.stroke(zone, tone(col, -0.16), 19)
        l.stroke(zone, col, 13)
        mid = (a0 + a1) / 2

        def lit_(f, mid=mid):
            near = math.cos(math.radians(big(f) + 52 - 90 - mid))
            return (100 * smooth((near - 0.35) / 0.4) * during(f, 14, rings + 4, 6) + 100 * during(f, rings + 2 + 8 * i, rings + 14 + 8 * i, 5)
                    + 100 * during(f, rings + 34 + 8 * i, rings + 46 + 8 * i, 5))
        l.stroke(zone, mix(col, "#ffffff", 0.72), 9, o=B(lambda f, lit_=lit_: min(100, lit_(f)), 3))
    for i in range(12):
        a = TAU * i / 12
        r0, r1 = (62, 70) if i % 3 else (55, 70)
        l.stroke(poly((c[0] + r0 * math.cos(a), c[1] + r0 * math.sin(a)), (c[0] + r1 * math.cos(a), c[1] + r1 * math.sin(a)), closed=False), "#34405c", 5 if i % 3 else 8)
    hours = t.layer("hour", root, pivot=c, r=B(lambda f: -52 + big(f) / 3 + 4 * buzz(f), 2))
    hours.stroke(poly((c[0], c[1] + 10), (c[0], c[1] - 42), closed=False), "#27314a", 15)
    mins = t.layer("minute", root, pivot=c, r=B(lambda f: 52 + big(f) + 6 * buzz(f + 2), 2))
    mins.stroke(poly((c[0], c[1] + 14), (c[0], c[1] - 70), closed=False), "#27314a", 11)
    mins.stroke(poly((c[0], c[1] - 10), (c[0], c[1] - 66), closed=False), "#7484a6", 3)
    top = t.layer("glass", root)
    top.fill(ell(*c, 13), "#27314a")
    top.fill(ell(*c, 7), "#f0323e")
    pane = join(arc(*c, 98, 98, 172, 306, 5), Path([(c[0] + 58, c[1] - 79, c[0] + 58, c[1] - 79, c[0] + 10, c[1] - 66), (c[0] - 97, c[1] + 14, c[0] - 62, c[1] - 30, c[0] - 97, c[1] + 14)], False))
    top.fill(pane, lin((c[0] - 90, c[1] - 80), (c[0] + 10, c[1] - 20), (0, "#ffffff", 0.55), (1, "#ffffff", 0.08)))
    top.stroke(arc(*c, R - 13, R - 13, 190, 258, 5), "#ffd9d6", 8, o=85)
    shine(top, face, face.bbox(), 136, 172, 0.75)

    # The hand that has had enough of it.
    crown = (lambda f: FLOOR - (FLOOR - 64) / (1 + flat(f)))
    b0, b1 = slap - 17, slap + 34
    hx = keyed((b0, 380), (b0 + 9, 404, "in"), (slap, 262), (slap + 20, 266, "in"), (b1, 402))
    hy = keyed((b0, 120), (b0 + 9, 116, "in"), (slap, 84), (slap + 20, 0, "in"), (b1, -36))
    on = (lambda f: smooth((f - slap + 6) / 6) * (1 - smooth((f - slap - 19) / 10)))
    palm = t.layer("hand", None, pivot=(0, 0), ip=b0, op=b1,
                   d=B(lambda f: (hx(f), lerp(hy(f) if f < slap else 52 + hy(f), crown(f) + 4, on(f))), 1, b0, b1),
                   r=B(keyed((b0, 30), (b0 + 9, 44, "in"), (slap, -8), (slap + 6, -4), (slap + 12, -9), (slap + 20, -5, "in"), (b1, 44)), 1, b0, b1),
                   s=B(lambda f: (100 * keyed((b0, 0, "pop"), (b0 + 9, 1.0), (slap, 1.06), (slap + 20, 1.0, "in"), (b1, 0))(f),) * 2, 2, b0, b1))
    glove, sleeve = enamel("#eef2fb"), enamel("#3b5bd9")
    fingers = [poly((8, -20 + 17 * i), (-62 - (10, 18, 14, 0)[i], -32 + 20 * i), closed=False) for i in range(4)]
    thumb = spline((22, 26), (4, 52), (-22, 60), closed=False)
    back = ell(20, 6, 44, 42)
    dark = "#5b6a94"
    for q in (*fingers, thumb):
        palm.stroke(q, dark, 37 if q is not thumb else 36)
    palm.stroke(back, dark, 15)
    cuff = poly((58, -36), (92, -30), (92, 40), (58, 46), r=8)
    palm.stroke(cuff, sleeve.dark, 15)
    for q in (thumb, *fingers):
        palm.stroke(q, dark, 27)
        palm.stroke(q, lin((-40, -52), (-20, 66), "#ffffff", "#f1f4fc", "#c6d0ea"), 22)
    palm.fill(back, rad((10, -12), 74, (0, "#ffffff"), (0.55, "#f1f4fc"), (1, "#bcc8e6")))
    for y in (-14, 6, 26):
        palm.stroke(poly((2, y), (24, y + 2), closed=False), "#8b9ac2", 5)
    body(palm, cuff, sleeve, w=6, edge=5, ang=90)
    spark(t, 146, 206, 0, 42, parent=root, dur=26)
    spark(t, 366, 372, slap + 24, 38, parent=root, dur=27)


class Hung(View):
    """A thing on a string: it twists round its own string, `z` in front of the others, before the whole bunch turns."""

    def __init__(self, twist, fan, z, yaw, pitch, c):
        super().__init__(yaw, pitch, fan, c)
        self.w, self.z = math.radians(twist), z

    def turn(self, x, y, z):
        a, b = math.cos(self.w), math.sin(self.w)
        return super().turn(x * a + z * b, y, -x * b + z * a + self.z)


@trophy("order", fit=(0.95, (256, 250)), acts=True)
def order(t):
    """Three labels on one ring: they swing in as one stack, open like a fan, and the last one gets its tick."""
    HOOK = (256, 100)
    fan_, tick = 36, 66
    # From the back: the red one to the right, the blue one to the left, the gold one before them.
    data = ((-30, "#ff4d5e", "heart", fan_ + 7, -17), (30, "#2f8cff", "star", fan_, -17), (0, "#ffb52e", "check", fan_, 17))
    yaw = add(come(t, (0, -88), (14, -76, "io"), (40, 27), (62, -15), (84, 6), (104, -1), (120, 0), (END, 0)), t.live(sway(15)))
    keys = Glide([*range(0, 84, 6), 84, 94, 104, 118, 138, 160], yaw, 74) if t.enters else swing()
    size = come(t, (0, 0.0, "out"), (16, 1.06), (28, 0.985), (40, 1), (END, 1))
    hang = add(come(t, (0, 26), (12, 20, "io"), (32, -13), (56, 4), (78, -3), (100, 1.4), (120, 0), (END, 0)), t.live(sway(2.2, 1, 0.12)))
    drop_ = come(t, (0, -26), (16, 9), (30, -4), (44, 0), (END, 0))
    root = pose(t, "root", None, (256, 62), d=lambda f: (0, drop_(f)), r=hang, k=size)
    if t.enters:
        burst(t, root, (256, 262), 12, tick + 8, stars(16, GOLD), power=235, up=0.8, spread_=350, dur=42, seed=6, stagger=0.2, fall=0.2)

    p = poly((-34, 62, 10), (34, 62, 10), (74, 114, 14), (74, 344, 22), (-74, 344, 22), (-74, 114, 14))
    cy, thick = 236, 24

    def within(d):
        return poly((-34 + d * 0.45, 62 + d, 9), (34 - d * 0.45, 62 + d, 9), (74 - d, 114 + d * 0.4, 12), (74 - d, 344 - d, 22 - d * 0.5), (-74 + d, 344 - d, 22 - d * 0.5), (-74 + d, 114 + d * 0.4, 12))

    def tag(i, side, colour, sign, t0, z):
        mat = enamel(colour)
        way = 1 if side > 0 else -1
        fan = add(come(t, (0, 0), (t0, 0, "out"), (t0 + 15, side * 1.07), (t0 + 28, side * 0.93), (t0 + 42, side * 1.04), (t0 + 56, side), (END, side)), t.live(sway(1.7 * (way if side else 0), 1, 0.42)))
        twist = add(come(t, (0, 0), (t0, 0, "out"), (t0 + 10, -way * 20 * bool(side)), (t0 + 26, way * 9 * bool(side)), (t0 + 44, 0), (END, 0)), t.live(sway((9, 9, 6)[i], 1, (0.80, 0.70, 0.88)[i])))

        def view(f):
            return Hung(twist(f), fan(f), z, yaw(f), 5, HOOK)
        g = t.layer(sign, root)
        own = late(keys, t0 - 2) if t.enters and side else keys       # until then it is behind the gold one
        lay = slab3(g, p, thick, view, Mat(mat.line, mat.fill, mat.hi, mat.lo, side=[mix(mat.lo, mat.dark, k) for k in (0.0, 0.35, 0.6)]), step=keys, n=3 if t.enters else 4, w=14)

        def lay(q, h=thick / 2):
            return [Morph(lambda f, a=a: a.map(lambda x, y, v=view(f): v.at(x, y, h)), own) for a in (q if isinstance(q, list) else [q])]
        x0, y0, x1, y1 = lay(p)[0].bbox()
        face = lay(p)[0]
        g.paint(face, lin((x0, y0), (x1, y1), *mat.fill), (mat.dark, 55, 3))
        g.stroke(lay(within(8))[0], lin((x0, y0), (x1, y1), (0, mat.hi, 1), (0.5, mat.hi, 0.25), (1, mat.hi, 0.05)), 5)
        g.stroke(lay(within(20))[0], mat.hi, 3.4, o=50)
        notch = {"heart": "#ad1247", "star": "#14379f", "check": "#b0450c"}[sign]
        g.fill(lay([spark_path(12 if j == 1 else 8, 0.48).move(24 * (j - 1), 306) for j in range(3)]), notch)
        if t.enters:
            a = tick + 8 + (0 if sign == "check" else 6)
            shine(g, face, face.bbox(), a + 8, a + 46, 0.55)
        elif sign == "check":
            shine(g, face, face.bbox(), 78, 122, 0.5)
        # The eyelet: a gold ring that stands on the face, dark inside.
        top = thick / 2
        g.stroke(lay(ell(0, 104, 20), top + 1)[0], mat.dark, 15)
        g.fill(lay(ell(0, 104, 14), top)[0], "#15151b")
        g.stroke(lay(ell(0, 104, 19), top + 4)[0], lin((HOOK[0] - 22, HOOK[1] + 82), (HOOK[0] + 22, HOOK[1] + 126), *GOLD.fill[:6]), 8)
        # What it is filed under, raised from the card.
        jump = come(t, (0, 1), (tick + 6, 1, "out"), (tick + 13, 1.2), (tick + 23, 0.95), (tick + 33, 1.02), (tick + 42, 1), (END, 1))
        if sign == "check":
            s = poly((-41, cy + 4), (-11, cy + 34), (45, cy - 32), closed=False)
            trim = (0, B(come(t, (0, 0), (tick - 3, 0, "io"), (tick + 11, 100), (END, 100)), 2)) if t.enters else None
            on = B(lambda f: 100 if f >= tick - 2 else 0, 1) if t.enters else 100
            g.stroke(lay(s, top)[0], mat.dark, 34, o=30)
            h = g.group(o=on)
            for q in (6,) if t.enters else (3, 8):
                h.stroke(lay(s, top + q)[0], mat.dark, 34, trim=trim)
            h.stroke(lay(s, top + 12)[0], "#ffffff", 20, trim=trim)
        else:
            if sign == "star":
                s = star(0, cy + 4, 54, 27, 5, round_out=9, round_in=4)
            else:
                s = Path([(0, cy + 49, -12, cy + 37, 12, cy + 37), (53, cy - 12, 53, cy + 12, 53, cy - 49), (0, cy - 23, 10, cy - 47, -10, cy - 47), (-53, cy - 12, -53, cy - 49, -53, cy + 12)])

            def raised(q):
                base = view

                def now(f):
                    k = jump(f)
                    return s.map(lambda x, y, v=base(f): v.at(x * k, cy + (y - cy) * k, top + q))
                return Morph(now, own)
            for q in (5,) if t.enters else (2, 7):
                g.stroke(raised(q), mat.dark, 13)
            u = raised(12)
            b = u.bbox()
            g.paint(u, lin(b[:2], b[2:], "#ffffff", "#f6f8ff", mix(colour, "#ffffff", 0.66)), (mat.dark, 60, 2.5))
        # The cord goes in at the hole and up to the ring.

        def cord(f):
            v = view(f)
            q = v.at(0, 104, top)
            return spline((HOOK[0], HOOK[1] - 8), (lerp(HOOK[0], q[0], 0.5) - 7, lerp(HOOK[1], q[1], 0.5)), (q[0], q[1] + 2), closed=False)
        c = Morph(cord, keys)
        g.paint(c, ("#6d4a24", 100, 15), ("#f1dcae", 100, 7))
    for i, row in enumerate(data):
        tag(i, *row)

    # ---- the ring: a round bar, turned a little more than the labels
    spin = (lambda f: 24 + 1.25 * yaw(f))

    def hoop(dx=0.0, dy=0.0, a0=0, a1=360):
        return Morph(lambda f: arc(256 + dx, 62 + dy, 40 * (abs(cos(spin(f))) + 0.02), 40, a0, a1, 8 if a1 - a0 >= 360 else 3), keys)
    r_ = t.layer("ring", root)
    whole = hoop()
    r_.paint(whole, (SILVER.dark, 100, 29), (lin((216, 22), (296, 102), *SILVER.fill), 100, 15))
    r_.stroke(hoop(-2.5, -3.5), "#ffffff", 3.8, o=85)
    r_.stroke(hoop(3, 4), SILVER.lo, 3.4, o=40)
    knot = t.layer("knot", root)
    for k in (-9, 9, 0):
        w = poly((256 + k, 88), (256 + k * 0.7, 120), closed=False)
        knot.stroke(w, "#6d4a24", 14)
        knot.stroke(w, "#f1dcae", 6.5)
    if t.enters:
        spark(t, 330, 148, tick + 26, 40, parent=root, dur=40)
    else:
        spark(t, 232, 36, 16, 36, parent=root, dur=40)
        spark(t, 324, 176, 126, 40, parent=root, dur=40)
