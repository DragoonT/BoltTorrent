"""The beasts of the secret awards: a whale, an ant, a squirrel in its wheel, a black cat, a frog."""
from acting import *  # noqa: F403
from acting import _shear
from art import trophy
from art.intake import cube  # noqa: F401


def part(g, path, mat, w=6, edge=5, skirt=15, **kw):
    """A solid part with its dark skirt."""
    g.stroke(path, mat.dark, skirt)
    body(g, path, mat, w=w, edge=edge, **kw)
    return path


def blinks(*at):
    """The scale of an eye that shuts for a moment at these frames."""
    def shut(f):
        return max(smooth((f - a) / 3) * (1 - smooth((f - a - 5) / 4)) for a in at)
    return B(lambda f: (100, 100 - 93 * shut(f)), 2)


def eye(g, x, y, r, blink=(100, 100), look=(0, 0), iris=None, ring_="#1d1426", slit=1.0):
    """A bright eye: dark with two glints, or with a coloured iris and a pupil `slit` wide."""
    e = g.group(pivot=(x, y), s=blink)
    e.fill(ell(x, y, r * 1.18, r * 1.22), ring_)
    if iris:
        e.fill(ell(x, y, r, r * 1.04), rad((x - r * 0.2, y - r * 0.3), r * 1.5, (0, tone(iris, 0.16, 0.7)), (0.5, iris), (1, tone(iris, -0.16))))
    if not iris:
        e.fill(ell(x, y, r, r*1.03), rad((x, y + r*0.67), r*1.5, "#715386", "#271735", "#130d28"))
        e.stroke(arc(x, y, r*0.86, r*0.83, 64, 130), "#ffd4eb", r*0.095, o=70)
    q = e.group(pivot=(x, y), d=look)
    if iris:
        q.fill(ell(x, y, r * 0.52 * slit, r * 0.72), "#14101c")
    q.fill(ell(x - r * 0.32, y - r * 0.36, r * 0.34), "#ffffff")
    q.fill(ell(x + r * 0.34, y + r * 0.38, r * 0.17), "#ffffff", o=80)
    return e


def sway(amp, n=1, ph=0.0):
    return lambda f: amp * math.sin(TAU * (n * f / END + ph))


# ---- acting with a face and a soft body ------------------------------------------------------------------

class Pace:
    """A `step` for B, Morph and pose that is fine where things are fast: Pace((0, 6), (50, 2), (110, 4))."""

    def __init__(self, *parts):
        self.parts = parts

    def __radd__(self, t):
        step = next(s for a, s in reversed(self.parts) if t >= a)
        return min([t + step, *[a for a, _ in self.parts if a > t]])


def once(fn):
    """A function of the frame that is worked out once for each frame."""
    seen = {}

    def at(f):
        if f not in seen:
            seen[f] = fn(f)
        return seen[f]
    return at


def posed(g, pivot, d=None, r=None, lean=None, squash=None, k=None, step=2):
    """`pose` of acting.py for a group inside a layer: the layer stands still, so its mask does too."""
    zero = (lambda f: 0.0)
    d, r, squash, k = d or (lambda f: (0.0, 0.0)), r or zero, squash or zero, k or (lambda f: 1.0)

    def size(f):
        q = squash(f)
        return 100 * k(f) * (1 + q), 100 * k(f) / (1 + q)
    if lean is None:
        return g.group(pivot, B(d, step), B(r, step), B(size, step))
    outer = g.group(pivot, B(d, step), B(lambda f: r(f) + _shear(-lean(f))[0], step),
                    B(lambda f: (100 * _shear(-lean(f))[1], 100 / _shear(-lean(f))[1]), step))
    return outer.group(pivot, (0, 0), B(lambda f: _shear(-lean(f))[2], step), B(size, step))


def lids(wide, step=2):
    """The scale of an eye from how open it is: 0 shut, 1 open, 1.2 staring."""
    return B(lambda f: (100 * lerp(1, wide(f), 0.4) if wide(f) > 1 else 100, 100 * clamp(wide(f), 0.07, 1.6)), step)


def gaze(g, x, y, r, colour, wide, look=(0, 0), glad=None, squeeze=None, side=1, step=2, **kw):
    """An eye that acts. wide(f): 0 shut, 1 open, 1.3 staring; while glad(f) it is a happy arch, while
    squeeze(f) it is screwed up (side: which way the corner points). Returns the group of the open eye."""
    no = (lambda f: False)
    glad, squeeze = glad or no, squeeze or no

    def state(f):
        return 1 if glad(f) else 2 if squeeze(f) else 3 if wide(f) < 0.24 else 0

    def when(n):
        return B(lambda f: 100 if state(f) == n else 0, 1)
    open_ = g.group(o=when(0))
    eye(open_, x, y, r, lids(wide, step), look, **kw)
    g.group(o=when(1)).stroke(arc(x, y + r * 0.42, r * 0.92, r * 0.95, 200, 340, 4), colour, r * 0.46)
    if squeeze is not no:
        g.group(o=when(2)).stroke(poly((x - side * r * 0.75, y - r * 0.72), (x + side * r * 0.62, y), (x - side * r * 0.75, y + r * 0.66), closed=False), colour, r * 0.44)
    g.group(o=when(3)).stroke(arc(x, y - r * 0.2, r * 0.98, r * 0.62, 22, 158, 4), colour, r * 0.40)
    return open_


def lid(g, x, y, r, drop, colour, line, tilt=0.0, step=2):
    """An upper eyelid over a round eye: drop(f) 0 is up, 1 is shut."""
    def at(f):
        a = 90 - 180 * clamp(drop(f), 0.001, 0.999)
        p = arc(x, y, r, r, 180 + a, 360 - a, 4)
        return Path(p.pts, True).rot(tilt, (x, y))

    def edge(f):
        p = at(f).pts
        return Path([(*p[-1][:2], *p[-1][:2], *p[-1][:2]), (*p[0][:2], *p[0][:2], *p[0][:2])], False)
    h = g.group(o=B(lambda f: 100 if drop(f) > 0.03 else 0, 1))
    h.fill(Morph(at, step), colour)
    h.stroke(Morph(edge, step), line, r * 0.26)


def cut(path, m):
    """The same outline with every segment cut into m: more vertices to move."""
    out, n = [], len(path.pts)
    count = n if path.closed else n - 1
    for i in range(count):
        p, q = path.pts[i], path.pts[(i + 1) % n]
        c = [p[:2], p[4:6], q[2:4], q[:2]]
        for j in range(m):
            k = 1 / (m - j)
            ab, bc, cd = ([lerp(u[d], v[d], k) for d in (0, 1)] for u, v in zip(c, c[1:]))
            abc, bcd = ([lerp(u[d], v[d], k) for d in (0, 1)] for u, v in ((ab, bc), (bc, cd)))
            mid = [lerp(abc[d], bcd[d], k) for d in (0, 1)]
            if out:
                last = out[-1]
                out[-1] = (*last[:4], *ab)
            else:
                out.append((*c[0], *c[0], *ab))
            out.append((*mid, *abc, *mid))
            c = [mid, bcd, cd, c[3]]
    if path.closed:
        last = out.pop()
        out[0] = (*out[0][:2], *last[2:4], *out[0][4:6])
    return Path(out, path.closed)


def bristle(path, amp, m=3, seed=1):
    """The outline with its hair on end: every other vertex goes out by about `amp`. At 0 it is the outline."""
    p = cut(path, m).pts
    rnd = random.Random(seed)
    n, side = len(p), 1 if path.area() >= 0 else -1
    out = []
    for i, q in enumerate(p):
        a, b = p[(i - 1) % n], p[(i + 1) % n]
        tx, ty = b[0] - a[0], b[1] - a[1]
        l = math.hypot(tx, ty) or 1
        far = amp * (rnd.uniform(0.7, 1.15) if i % 2 else -0.12)
        x, y = q[0] + ty / l * far * side, q[1] - tx / l * far * side
        soft = 1 - 0.7 * clamp(amp / 9)
        out.append((x, y, x + (q[2] - q[0]) * soft, y + (q[3] - q[1]) * soft, x + (q[4] - q[0]) * soft, y + (q[5] - q[1]) * soft))
    return Path(out, True)


def tube(points, width, n=12, k=0.5, ends=(0.6, 0.6)):
    """The outline of a soft pipe along a curve through `points`. width(u): its half width at u, 0 to 1.
    `ends`: how round it is at the start and at the end, in half widths."""
    line = spline(*points, closed=False, k=k).flat(16)
    run = [0.0]
    for a, b in zip(line, line[1:]):
        run.append(run[-1] + math.dist(a, b))
    whole = run[-1] or 1.0

    def at(u):
        s = clamp(u) * whole
        i = next((j for j in range(1, len(run)) if run[j] >= s), len(run) - 1)
        q = (s - run[i - 1]) / ((run[i] - run[i - 1]) or 1)
        a, b = line[i - 1], line[i]
        c, d = line[max(i - 3, 0)], line[min(i + 2, len(line) - 1)]
        l = math.hypot(d[0] - c[0], d[1] - c[1]) or 1
        return lerp(a[0], b[0], q), lerp(a[1], b[1], q), (d[0] - c[0]) / l, (d[1] - c[1]) / l
    right, left = [], []
    for i in range(n + 1):
        u = i / n
        x, y, tx, ty = at(u)
        w = width(u)
        right.append((x - ty * w, y + tx * w))
        left.append((x + ty * w, y - tx * w))
    x, y, tx, ty = at(1.0)
    tip = (x + tx * width(1.0) * ends[1], y + ty * width(1.0) * ends[1])
    x, y, tx, ty = at(0.0)
    root = (x - tx * width(0.0) * ends[0], y - ty * width(0.0) * ends[0])
    return spline(root, *right, tip, *reversed(left))


def whole(path):
    """The path on whole pixels: half the bytes for a shape that changes fast."""
    return Path([tuple(round(v) for v in p) for p in path.pts], path.closed)


# ---- water -----------------------------------------------------------------------------------------------

def sea(t, name, y, amp, n, ph, mat, deep=70, x0=46, x1=466, parent=None, foam=True, swell_=None, step=5, m=10):
    """A band of water whose crest runs; it closes the loop. swell_(f, x): how far the water stands up at x."""
    l = t.layer(name, parent)

    def crest(f, dx=0, dy=0):
        def at(i):
            x, still = lerp(x0 + dx, x1 - dx, i / m), max(0.0, math.sin(math.pi * i / m)) ** 0.4
            up = swell_(f, x) * still if swell_ else 0.0
            return x, y + dy - up + amp * math.sin(TAU * (n * i / m - 2 * f / END) + ph) * still
        return spline(*[at(i) for i in range(m + 1)], closed=False)

    def at(f):
        mid = (x0 + x1) / 2
        return join(crest(f), Path([(x1, y, x1, y, x1 - 6, y + deep), (mid, y + deep + 22, mid + 104, y + deep + 22, mid - 104, y + deep + 22),
                                    (x0, y, x0 + 6, y + deep, x0, y)], False))
    w = Morph(once(at), step)
    l.stroke(w, mat.dark, 15)
    l.fill(w, lin((256, y - amp), (256, y + deep + 16), *mat.fill))
    if foam:
        l.stroke(Morph(lambda f: crest(f, 14, 11), step), "#ffffff", 7, o=85)
    return l


def drop(g, k=1.0, mat=None):
    mat = mat or enamel("#2f9be8")
    p = Path([(0, -13, 0, -13, 0, -13), (8, 4, 8, -3, 8, 10), (0, 12, 5, 12, -5, 12), (-8, 4, -8, 10, -8, -3)]).scale(k, None, (0, 0))
    g.stroke(p, mat.dark, 9)
    g.fill(p, lin((-8, -12), (8, 12), "#e9faff", "#7fd0ff", "#2f9be8"))


def crown(t, name, x, y, t0, dur, w, h, n=6, parent=None, seed=1, wide=0.45, low=0.55, tint=("#ffffff", "#bfeaff", "#4fb4f6")):
    """Water thrown up round a hole: fingers that shoot out, hang and fall. low: how high the middle ones go."""
    rnd = random.Random(seed)
    tips = [(rnd.uniform(0.62, 1.0), rnd.uniform(0.0, 0.14)) for _ in range(n)]
    rise = keyed((0, 0, "out"), (0.36, 1), (0.5, 0.94, "in"), (1, 0))

    def at(f):
        q = clamp((f - t0) / dur)
        half = w * (1 - wide + wide * (1 - (1 - q) ** 2))
        pts = [(x - half * 0.94, y + 16)]
        for j in range(2 * n + 1):
            u = lerp(-1, 1, j / (2 * n))
            top = low + (1 - low) * abs(u) ** 1.6
            if j % 2:
                k, late = tips[j // 2]
                a = rise(clamp(q * 1.06 - late * 0.3)) * h * k * top
                pts.append((x + half * u * 1.12 * (0.84 + 0.28 * q), y - a))
            else:
                a = rise(q) * h * 0.36 * top
                pts.append((x + half * u * 0.96, y - a + 8 * (1 - rise(q))))
        pts.append((x + half * 0.94, y + 16))
        return spline(*pts)
    l = t.layer(name, parent, ip=t0, op=t0 + dur)
    p = Morph(once(at), 3, t0, t0 + dur)
    l.stroke(p, "#1a63b8", 14)
    l.fill(p, lin((x, y - h), (x, y + 10), *tint))
    l.stroke(p, "#ffffff", 3, o=70)
    return l


@trophy("whale")
def whale(t):
    """It dives, the sea humps over it, and it breaches: turns its belly to us, hangs, and comes down on the water."""
    blue, water_ = enamel("#2f78e0"), enamel("#49b4ff")
    A = (250, 300)                    # the middle of the whale; everything of it turns about this point
    up, hit = 57, 106
    blow = 126
    pace = Pace((0, 6), (24, 4), (54, 3), (114, 4), (150, 6))
    slow = Pace((0, 10), (24, 6), (54, 4), (114, 6), (150, 10))
    X = keyed((0, 240), (14, 242), (40, 218), (50, 218), (up - 3, 288, "out"), (82, 222, "lin"), (hit, 222), (134, 240), (END, 240))
    Y = keyed((0, 330), (13, 316, "soft"), (28, 372, "lin"), (37, 440, "soft"), (43, 452, "in"), (52, 720), (up - 3, 640, "out"),
              (82, 198, "in"), (hit, 338, "out"), (hit + 9, 368), (hit + 26, 316), (hit + 44, 338), (hit + 60, 328), (END, 330))
    turn = keyed((0, 0), (13, 5, "soft"), (37, -56), (50, -62), (up - 3, 84), (72, 78), (86, 54, "in"), (hit, -5), (hit + 14, 6), (hit + 32, -3), (hit + 50, 0), (END, 0))
    bend = keyed((0, 0), (13, 0.12), (32, -0.5), (44, 0.1), (up, -0.42), (76, 0.24), (90, 0.46), (hit, -0.2, "out"), (hit + 10, 0.34), (hit + 28, -0.12), (hit + 46, 0), (END, 0))
    roll = keyed((0, 0), (up + 4, 0), (80, 0.8), (90, 0.8), (hit - 2, 0.06), (hit + 8, 0), (END, 0))
    # The flukes come after the back that drives them, and slap the water on the way down.
    flick = keyed((0, 0), (16, 10), (32, 8), (38, -30, "in"), (46, 44), (54, 10), (up + 8, -26), (84, 4), (hit - 4, -26), (hit + 14, 20), (hit + 32, -9), (hit + 50, 4), (hit + 64, 0), (END, 0))
    beat = (lambda f: flick(f) + 7 * math.sin(TAU * 2 * f / END))

    dome = keyed((0, 0), (40, 0), (up - 1, 54, "out"), (up + 8, -20), (up + 28, 8), (hit - 2, 4, "out"), (hit + 6, -36), (hit + 18, 16), (hit + 32, -8), (hit + 48, 0), (END, 0))
    sides = keyed((0, 0), (hit, 0, "out"), (hit + 9, 26), (hit + 24, -8), (hit + 40, 4), (hit + 56, 0), (END, 0))
    slap = keyed((0, 0), (42, 0, "out"), (47, -14), (56, 0), (END, 0))

    def humps(f, x):
        def g(x0, w):
            return math.exp(-((x - x0) / w) ** 2)
        return dome(f) * g(lerp(286, 236, swell(f, up + 10, hit)), 84) + sides(f) * (g(88, 60) + g(396, 60)) + slap(f) * g(280, 60)
    sea(t, "sea back", 396, 10, 2, 0.7, enamel("#1c6fc4"), deep=44, x0=30, x1=482, foam=False, swell_=lambda f, x: 1.15 * humps(f, x), step=pace, m=8)
    deep_ = ("#e4f6ff", "#8fd3ff", "#2f8fe0")
    crown(t, "crown back", 240, 398, hit - 1, 40, 176, 262, 6, seed=4, wide=0.2, low=0.3, tint=deep_)
    crown(t, "slap back", 262, 398, 43, 26, 92, 92, 5, seed=9, tint=deep_)
    crown(t, "burst back", 292, 398, up - 3, 34, 128, 130, 5, seed=11, tint=deep_)

    # What is under water is not seen below the bowl of the sea.
    bowl = Path([(-60, -200) * 3, (572, -200) * 3, (572, 404) * 3, (492, 404, 492, 404, 486, 460), (256, 484, 360, 484, 152, 484), (20, 404, 26, 460, 20, 404), (-60, 404) * 3])

    def place(layer):
        return posed(layer, A, d=lambda f: (X(f) - A[0], Y(f) - A[1]), r=turn, k=lambda f: 0.92 - 0.02 * during(f, up, hit + 20, 20), step=pace,
                     squash=lambda f: 0.12 * settle(f, hit + 5, 1, 24, 0.07) * calm(f) * (1 if f > hit + 5 else smooth((f - hit) / 5)) - 0.05 * during(f, 4, 22) - 0.09 * during(f, up - 2, 80, 10))

    def bent(c):
        """The body's own bend: positive lifts the nose and the tail."""
        c = c if abs(c) > 1e-3 else 1e-3
        R = 200 / c
        return lambda x, y: (A[0] + (R - 300 + y) * math.sin((x - A[0]) / R), 300 - R + (R - 300 + y) * math.cos((x - A[0]) / R))

    def rides(x, y):
        """Where a thing drawn at (x, y) goes when the body bends: its offset and its turn."""
        def off(f):
            p = bent(bend(f))(x, y)
            return p[0] - x, p[1] - y
        return dict(pivot=(x, y), d=B(off, pace), r=B(lambda f: -math.degrees((x - A[0]) * bend(f) / 200), pace))
    HULL = spline((50, 300), (66, 222), (136, 166), (232, 156), (320, 186), (384, 212), (428, 186, 0), (454, 198, 0), (430, 262), (386, 340), (300, 400), (176, 404), (82, 366))
    side_ = ((96, 325), (150, 330), (212, 324), (284, 326), (342, 337))
    over = ((92, 212), (146, 184), (232, 176), (326, 208), (398, 270))

    def line(u, low=0.0):
        """The edge of the belly from the chin to the root of the tail; `low` goes on down to the keel."""
        keel = ((92, 370), (150, 396), (216, 404), (290, 398), (352, 366))
        return [(lerp(lerp(a[0], b[0], u), c[0], low), lerp(lerp(a[1], b[1], u), c[1], low)) for a, b, c in zip(side_, over, keel)]

    def belly(f):
        h, p = HULL.pts, line(roll(f))
        back = Path([h[9], h[10], h[11], h[12], h[0]], False)
        return whole(join(back, spline(h[0][:2], *p, h[9][:2], closed=False)).map(bent(bend(f))))
    l = t.layer("whale").clip(bowl)
    g = place(l)
    hull = Morph(once(lambda f: whole(HULL.map(bent(bend(f))))), pace)
    # The far fin shows only when the belly does.
    fin_ = spline((236, 322), (286, 320), (318, 366), (326, 420, 0), (268, 402), (236, 356))
    far = g.group(o=B(lambda f: 100 if roll(f) > 0.12 else 0, 1)).group(**rides(196, 380)).group(
        pivot=(196, 380), r=B(lambda f: 34 + 24 * math.sin(f * 0.30), pace), s=B(lambda f: (100, 100 * clamp(roll(f) * 1.5, 0.05)), pace))
    part(far, fin_.move(-66, 44), enamel("#2464c4"), w=6, edge=5)
    tail_ = g.group(**rides(436, 204)).group(pivot=(440, 200), r=B(beat, pace))
    flukes = Path([(441, 212, 424, 204, 458, 204), (500, 106, 496, 168, 500, 84), (442, 144, 462, 92, 428, 96), (366, 122, 384, 88, 372, 176)])
    part(tail_, flukes, blue, w=6, edge=6, skirt=17)
    tail_.stroke(spline((441, 158), (438, 178), (441, 194), closed=False), blue.dark, 6, o=70)
    for q in (spline((384, 128), (404, 150), (424, 176), closed=False), spline((488, 118), (472, 146), (456, 176), closed=False)):
        tail_.stroke(q, "#bfe2ff", 5, o=60)
    g.stroke(hull, blue.dark, 17)
    g.fill(hull, lin((120, 160), (330, 400), "#7cc0ff", "#3f8cf0", "#2a6cd6", "#1c4fae"))
    # Light on its back goes over the top as it turns its belly to us.
    slide = g.group(d=B(lambda f: (-8 * roll(f), -64 * roll(f)), pace), o=B(lambda f: 100 * (1 - clamp(roll(f) * 2.2)), pace), pivot=(200, 170), s=B(lambda f: (100, 100 - 60 * roll(f)), pace))
    slide.fill(Morph(lambda f: whole(spline((72, 254), (140, 180), (222, 175), (295, 208), (212, 203), (137, 219)).map(bent(bend(f)))), slow), lin((95, 190), (272, 228), (0, "#b3ffff", 0.88), (1, "#68d3ff", 0.03)))
    for dx, dy, r in ((116, 244, 11), (140, 230, 6), (103, 273, 5)):
        slide.fill(ell(dx, dy, r, r*0.55, -34), "#defdff", o=82)
    for x, y, r in ((300, 226, 9), (330, 250, 6), (270, 204, 6), (362, 262, 5)):
        slide.fill(ell(x, y, r, r * 0.8), "#9ad4ff", o=80)
    g.stroke(Morph(once(lambda f: whole(hull.at(f).inset(8))), pace), lin((90, 150), (330, 330), (0, "#e6f6ff", 1), (0.5, "#e6f6ff", 0.2), (1, "#e6f6ff", 0)), 7)
    g.fill(Morph(belly, pace), lin((200, 200), (220, 410), "#ffffff", "#e6f4ff", "#9cc4ee"))
    for low in (0.26, 0.5, 0.74):
        g.stroke(Morph(lambda f, low=low: whole(spline((lerp(60, 70, low), lerp(310, 348, low)), *line(roll(f), low)[1:4], closed=False).map(bent(bend(f)))), slow), "#6b9fd6", 5, o=70)
    g.stroke(Morph(lambda f: whole(spline((52, 304), *line(roll(f)), (384, 340), closed=False).map(bent(bend(f)))), pace), blue.dark, 7)
    g.stroke(hull, lin((60, 160), (440, 400), *blue.line), 8)
    # The face goes up and round with the roll.
    face = g.group(**rides(180, 290)).group(pivot=(180, 280), d=B(lambda f: (-10 * roll(f), -106 * roll(f)), pace), s=B(lambda f: (100, 100 - 34 * roll(f)), pace))
    face.stroke(spline((128, 329), (158, 322), (180, 300), closed=False), blue.dark, 7)
    wide = keyed((0, 1), (6, 1), (12, 1.22), (24, 1.05), (30, 0.1), (up - 3, 0.1), (up + 3, 1.05), (88, 1.05), (94, 1.35), (hit - 3, 1.35), (hit + 2, 0.07), (hit + 10, 0.07), (hit + 16, 1.0), (END, 1))
    blink = (lambda f: 1 - 0.93 * during(f, 160, 171, 4))
    glad = (lambda f: 68 <= f < 90 or blow + 3 <= f < blow + 26)
    look = keyed((0, 0), (8, -5), (28, -4), (up, 0), (END, 0))
    gaze(face, 190, 280, 18, blue.dark, lambda f: wide(f) * blink(f), B(lambda f: (look(f), 0.8 * abs(look(f)) - 3 * during(f, blow - 8, blow + 30)), 3), glad)
    face.stroke(arc(190, 252, 20, 9, 200, 330, 3), blue.dark, 6)
    face.fill(ell(146, 300, 15, 8), "#ff9fb8", o=75)
    near = g.group(**rides(256, 330)).group(pivot=(256, 330), d=B(lambda f: (0, -92 * roll(f)), pace),
                                            r=B(lambda f: -8 + 13 * math.sin(TAU * 2 * f / END) * (1 - during(f, 20, 130)) + 26 * during(f, 26, 52) - 50 * during(f, up + 4, hit, 12) + 16 * math.sin(f * 0.3) * during(f, 66, hit) - 30 * settle(f, hit + 4, 1, 22, 0.07) * calm(f), pace))
    part(near, fin_, blue, w=6, edge=5)
    # The fountain sinks as it breathes in; after the leap it blows for joy.
    tall = keyed((0, 1), (4, 1.06), (15, 0.0), (blow, 0.0, "out"), (blow + 9, 1.78), (blow + 22, 0.86), (blow + 34, 1.12), (blow + 45, 1), (END, 1))
    jet = g.group(**rides(206, 160)).group(pivot=(206, 164), s=B(lambda f: (100 * clamp(0.35 + 0.65 * tall(f), 0, 1.1), 100 * tall(f) * (1 + 0.05 * math.sin(TAU * 4 * f / END))), 3), o=B(lambda f: 100 if tall(f) > 0.03 else 0, 1))
    for s in (-1, 1):
        p = Path([(206 - s * 7, 162, 206 - s * 7, 162, 206 - s * 6, 112), (206 + s * 40, 60, 206 + s * 8, 62, 206 + s * 72, 58), (206 + s * 84, 104, 206 + s * 86, 80, 206 + s * 84, 122),
                  (206 + s * 62, 100, 206 + s * 66, 120, 206 + s * 62, 86), (206 + s * 40, 88, 206 + s * 52, 82, 206 + s * 20, 92), (206 + s * 9, 162, 206 + s * 11, 120, 206 + s * 9, 162)])
        jet.stroke(p, water_.dark, 14)
        jet.fill(p, lin((206, 50), (206, 162), "#ffffff", "#bfeaff", "#5cc0ff"))
    ball = drops(9.5, "#8fd8ff")
    burst(t, None, (204, 74), 5, blow + 5, ball, power=92, spread_=210, dur=40, fall=1.5, seed=6, stagger=0.8, turn=0)
    # Water runs off it while it hangs, and flies wide when it falls.
    burst(t, None, (268, 372), 7, up + 1, ball, power=200, spread_=150, dur=46, fall=1.1, seed=2, stagger=1.2, turn=0, grow=1.1)
    for side in (-1, 1):
        burst(t, None, (240 + side * 140, 404), 5, hit + 1, ball, power=250, up=0.6, spread_=62, dur=42, fall=0.9, seed=8 + side, stagger=0.7, turn=0, grow=1.25, lead=-90 + side * 4)
    crown(t, "crown", 240, 420, hit, 38, 180, 232, 7, seed=7, wide=0.16, low=0.2)
    crown(t, "burst", 288, 418, up - 2, 32, 108, 92, 5, seed=3)
    crown(t, "slap", 262, 416, 44, 22, 80, 48, 4, seed=5)
    sea(t, "sea", 414, 12, 2, 0.0, enamel("#2f9be8"), deep=54, x0=14, x1=498, swell_=humps, step=pace)
    fo = t.layer("foam")
    for i, (x, y, r) in enumerate(((112, 444, 8), (196, 466, 6), (310, 450, 9), (406, 458, 6))):
        fo.group(pivot=(x, y), d=B(lambda f, i=i: (9 * math.sin(TAU * (f / END + i * 0.2)), 4 * math.sin(TAU * (2 * f / END + i * 0.3))), 9)).stroke(ell(x, y, r), "#e8f7ff", 4, o=85)
    spark(t, 116, 246, 0, 40, dur=26)
    spark(t, 330, 226, 148, 36, dur=30)


def crate(g, view, e, step=2):
    """A block of data round (0, 0) that can turn any way. view(f): its yaw and pitch; e: half its edge."""
    blue = enamel("#2f8cff")
    # Each face by its middle and its two edges, right and down as it is read from outside.
    faces = [((0, -1, 0), (1, 0, 0), (0, 0, 1)), ((0, 1, 0), (1, 0, 0), (0, 0, -1)), ((0, 0, 1), (1, 0, 0), (0, 1, 0)),
             ((0, 0, -1), (-1, 0, 0), (0, 1, 0)), ((1, 0, 0), (0, 0, -1), (0, 1, 0)), ((-1, 0, 0), (0, 0, 1), (0, 1, 0))]

    @once
    def seen(f):
        return View(*view(f), c=(0, 0), k=e)

    def spot(f, face, a, b, up=0.0):
        m, u, v = face
        return seen(f).at(*[m[i] * (1 + up) + u[i] * a + v[i] * b for i in range(3)])

    def shows(face):
        return lambda f: seen(f).turn(*face[0])[2] > 0.015
    arrow = [(0, -0.62), (0.62, -0.02), (0.29, -0.02), (0.29, 0.56), (-0.29, 0.56), (-0.29, -0.02), (-0.62, -0.02)]
    back, front = g.group(), g.group()
    for i, face in enumerate(faces):
        on_ = B(lambda f, s=shows(face): 100 if s(f) else 0, 1)
        q = Morph(once(lambda f, face=face: poly(*[spot(f, face, a, b) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))])), step)
        back.group(o=on_).stroke(q, blue.dark, 18)
        h = front.group(o=on_)

        def light(f, face=face):
            return lit(seen(f).turn(*face[0]))
        ends = [B(lambda f, face=face, a=a: spot(f, face, a, a), step) for a in (-1, 1)]
        h.fill(q, lin(*ends, "#8fd8ff", "#4aa4ff", "#2a78f4"))
        h.fill(q, "#0a25b8", o=B(lambda f, light=light: 100 * clamp((0.84 - light(f)) * 1.4, 0, 0.7), 3))
        h.fill(q, "#ffffff", o=B(lambda f, light=light: 100 * clamp((light(f) - 0.86) * 3.2, 0, 0.34), 3))
        h.stroke(Morph(lambda f, face=face: poly(*[spot(f, face, a, b) for a, b in ((-0.93, -0.93), (0.93, -0.93), (0.93, 0.93), (-0.93, 0.93))]), step), "#d5f2ff", 4, o=62)
        if i > 1:
            sign = Morph(once(lambda f, face=face: poly(*[spot(f, face, a, b) for a, b in arrow])), step)
            h.stroke(sign, "#143f9e", 9, o=55)
            h.fill(sign, "#ffffff")
            h.stroke(sign, "#ffffff", 3)
        else:
            for n in (0.05, 0.14, 0.23):
                pad = Morph(once(lambda f, face=face, n=n: poly(*[spot(f, face, a, b, n) for a, b in ((-0.62, -0.62), (0.62, -0.62), (0.62, 0.62), (-0.62, 0.62))])), step)
                h.stroke(pad, "#1f5fd0", 7)
                h.fill(pad, "#59dcff" if n < 0.2 else "#8ff0ff")
            h.stroke(Morph(lambda f, face=face: spline(*[spot(f, face, 0.30 * math.cos(TAU * j / 8), 0.30 * math.sin(TAU * j / 8), 0.23) for j in range(8)]), step), "#ffffff", 7)


def bend_leg(hip, foot, l1, l2, side):
    """The knee between a hip and a foot for bones of these lengths; side: which way it points."""
    dx, dy = foot[0] - hip[0], foot[1] - hip[1]
    d = clamp(math.hypot(dx, dy), abs(l1 - l2) + 1, l1 + l2 - 0.5)
    a = (l1 * l1 - l2 * l2 + d * d) / (2 * d)
    h = math.sqrt(max(l1 * l1 - a * a, 0))
    ux, uy = dx / (math.hypot(dx, dy) or 1), dy / (math.hypot(dx, dy) or 1)
    return hip[0] + ux * a - uy * h * side, hip[1] + uy * a + ux * h * side


@trophy("ant", fit=(1.0, (256, 480)))
def ant(t):
    """The load presses it to the ground; it heaves the block up, watches it turn over, and catches it."""
    red = enamel("#e2562f")
    go, catch = 45, 92
    shake = (lambda f: math.sin(f * 0.72) * during(f, 14, go, 8))
    sink = keyed((0, 0), (6, 0), (26, 28), (go - 5, 35), (go - 3, 37, "out"), (go + 5, -17), (go + 16, 4), (go + 26, 0), (catch - 8, -5), (catch, -7, "out"),
                 (catch + 9, 43), (catch + 26, -13), (catch + 38, 5), (catch + 50, -2), (catch + 62, 0), (END, 0))
    aim = keyed((0, 0), (go, 0), (go + 14, -9), (go + 32, 12), (catch, 3), (catch + 20, 0), (END, 0))
    tip = keyed((0, 0), (10, 0), (28, 5), (go - 3, 6, "out"), (go + 6, -9), (go + 24, -2), (catch, -5, "out"), (catch + 9, 6), (catch + 28, -4), (catch + 46, 0), (END, 0))
    root_d = (lambda f: (aim(f), sink(f) + 1.8 * shake(f)))

    # ---- the block: held, thrown, turning over, caught
    drop_ = keyed((0, 0), (6, 0), (27, 42), (go - 5, 50), (go - 3, 53, "out"), (go + 3, -8), (END, 0))
    after = keyed((catch, 0, "out"), (catch + 9, 55), (catch + 26, -14), (catch + 39, 6), (catch + 52, -2), (catch + 64, 0), (END, 0))

    def high(f):
        if f <= go + 3:
            return drop_(f)
        if f >= catch:
            return after(f)
        q = (f - go - 3) / (catch - go - 3)
        return lerp(-8, 0, q) - 74 * 4 * q * (1 - q)
    air = (lambda f: clamp((f - go) / (catch - go)))
    far = (lambda f: 1 - 0.27 * math.sin(math.pi * air(f)) ** 1.2)
    block = (lambda f: (252 + aim(f) * (0.4 if go < f < catch else 1) + 1.4 * shake(f + 2), 182 + high(f)))
    whirl = keyed((0, 0), (go, 0, "lin"), (go + 5, 22, "lin"), (catch - 4, 338, "out"), (catch + 3, 360), (END, 360))
    rock = (lambda f: 2.6 * shake(f) + 6 * settle(f, catch + 3, 1, 22, 0.075) * calm(f) * smooth((f - catch - 3) / 5) - 4 * during(f, 8, go + 4, 12))
    pace = Pace((0, 4), (12, 2), (62, 3), (88, 2), (108, 3), (136, 4))

    ground(t, y=470, r=190, o=40)
    burst(t, None, (252, 262), 10, catch + 3, stars(14), power=220, up=0.8, spread_=330, dur=40, fall=0.3, seed=4, stagger=0.2)
    dust(t, None, 236, 468, catch + 4, 1.5, dur=34)
    root = t.null("ant", pivot=(250, 392), d=B(root_d, pace), r=B(tip, pace))

    def held(x, y, f):
        """Where a point of the body is on the canvas."""
        a = math.radians(tip(f))
        dx, dy = root_d(f)
        return 250 + (x - 250) * math.cos(a) - (y - 392) * math.sin(a) + dx, 392 + (x - 250) * math.sin(a) + (y - 392) * math.cos(a) + dy

    def legs(name, back):
        l = t.layer(name)
        for i, (x, foot, side) in enumerate(((208, 142, 1), (238, 226 if back else 246, 1 if back else -1), (268, 350, -1))):
            foot += 16 if back else 0

            def at(f, x=x, foot=foot, side=side):
                hip = held(x, 388, f)
                k = bend_leg(hip, (foot, 460), 46, 66, side)
                return Path([(*hip, *hip, *hip), (*k, *k, *k), (foot, 460) * 3], False)
            m = Morph(once(at), pace)
            l.stroke(m, red.dark, 24)
            l.stroke(m, mix(red.fill[2], red.dark, 0.35) if back else red.fill[1], 11)
            if not back:
                l.stroke(m.move(-2, -2), red.hi, 3, o=60)
    grip = (lambda f: smooth((f - catch + 5) / 5) if f > go + 10 else 1 - smooth((f - go - 1) / 5))

    def arm(g, shoulder, hold, free, side, back):
        def at(f):
            s, b = held(*shoulder, f), block(f)
            q = grip(f)
            wave_ = 7 * math.sin(f * 0.3 + side) * (1 - q)
            hand = (lerp(s[0] + free[0] + wave_, b[0] + hold[0], q), lerp(s[1] + free[1] + wave_, b[1] + hold[1], q))
            k = bend_leg(s, hand, 66, 62, side)
            return spline(s, k, hand, closed=False)
        m = Morph(once(at), pace)
        g.stroke(m, red.dark, 24)
        g.stroke(m, mix(red.fill[2], red.dark, 0.3) if back else red.fill[1], 11)
        if not back:
            g.stroke(m.move(-2, -1), red.hi, 3, o=60)
    legs("legs back", True)
    arm(t.layer("arm back"), (264, 366), (74, 82), (20, -112), 1, True)
    bx = t.layer("block", pivot=(0, 0), d=B(block, pace), r=B(rock, pace), s=B(lambda f: (100 * far(f),) * 2, 3))
    glow(bx, (0, 0), 190, "#49b4ff", 0.42)
    crate(bx, lambda f: (45 + whirl(f) / 4, 34 - whirl(f)), 77)
    # ---- the body: the belly trails behind the rest of it
    l = t.layer("body", root)
    lag = (lambda f: 0.34 * (sink(max(0, f - 5)) - sink(f)) * calm(f))
    belly = l.group(pivot=(204, 376), r=B(lambda f: -7 * during(f, 12, go + 2, 12) - lag(f) + 2.5 * math.sin(TAU * 2 * f / END), 3),
                    s=B(lambda f: (100 + 0.10 * lag(f), 100 - 0.10 * lag(f)), 3))
    part(belly, ell(140, 372, 74, 54, -12), red, w=6, edge=7)
    for a in (-0.42, 0.0, 0.42):
        belly.stroke(spline((140 + a * 108, 372 - 47 * math.sqrt(1 - a * a) - a * 18), (152 + a * 112, 372 - a * 22), (140 + a * 108, 372 + 47 * math.sqrt(1 - a * a) - a * 18), closed=False), red.dark, 5, o=65)
    belly.fill(ell(112, 342, 24, 11, -24), "#ffffff", o=60)
    part(l, ell(238, 374, 42, 32), red, w=6, edge=5)
    legs("legs", False)
    nod = keyed((0, 0), (8, 0), (24, 7), (go - 3, 9, "out"), (go + 6, -24), (go + 24, -30), (catch - 8, -20), (catch, -14, "out"), (catch + 9, 11), (catch + 27, -13), (catch + 44, -8), (164, -7), (END, 0))
    head = t.null("head", root, pivot=(296, 372), r=B(lambda f: nod(f) + 1.5 * shake(f + 3), pace), d=B(lambda f: (0, -0.22 * max(0.0, sink(f))), pace))
    an = t.layer("antennae", head)
    # The antennae are whipped about by whatever the head does.
    whip = (lambda f: (nod(max(0, f - 6)) - nod(f)) * 1.2 * calm(f))
    for i, (x1, y1, x2, y2) in enumerate(((386, 262, 436, 250), (412, 284, 462, 288))):
        def feel(f, i=i, x1=x1, y1=y1, x2=x2, y2=y2):
            w = 8 * math.sin(TAU * (3 * f / END + i * 0.3)) + whip(max(0, f - 2 * i))
            sad = 26 * during(f, 12, go, 12) + 12 * during(f, catch + 2, catch + 20, 9)
            return spline((360, 330), (x1 + sad * 0.2, y1 + w * 0.5 + sad * 0.6), (x2 - sad * 0.3, y2 + w * 1.3 + sad * 1.7), closed=False)
        m = Morph(once(feel), 3)
        an.stroke(m, red.dark, 18)
        an.stroke(m, red.fill[1], 7)
        g = an.group(d=B(lambda f, m=m: m.at(f).pts[-1][:2], 3))
        g.fill(ell(0, 0, 13), red.dark)
        g.fill(ell(0, 0, 8), red.fill[0])
    h = t.layer("face", head)
    part(h, spline((300, 338), (344, 304), (396, 316), (416, 364), (394, 406), (342, 414), (302, 390)), red, w=6, edge=7)
    wide = keyed((0, 1), (go + 2, 1), (go + 8, 1.28), (catch - 8, 1.3), (catch, 1.35), (catch + 16, 1), (166, 1), (169, 0.05), (173, 0.05), (176, 1), (END, 1))
    look = keyed((0, 0), (6, 0), (14, -1), (go, -1), (go + 8, -4.5), (catch - 4, -4), (catch + 14, 0), (END, 0))
    gaze(h, 364, 350, 22, red.dark, wide, B(lambda f: (look(f), 1.3 * look(f)), 3), glad=lambda f: catch + 34 <= f < 160,
         squeeze=lambda f: 19 <= f < go + 2 or catch + 2 <= f < catch + 17, side=1)
    # The mouth: a small smile, teeth set in the strain, open with wonder, a grin at the end.
    set_ = (lambda f: 18 <= f < go + 1 or catch + 2 <= f < catch + 18)
    wow = (lambda f: go + 5 <= f < catch + 2)
    h.group(o=B(lambda f: 0 if set_(f) or wow(f) else 100, 1)).stroke(spline((366, 388), (384, 393), (400, 380), closed=False), red.dark, 6.5)
    grit = h.group(o=B(lambda f: 100 if set_(f) else 0, 1))
    grit.fill(rrect(364, 379, 38, 17, 7), "#ffffff")
    for x in (376, 389):
        grit.stroke(poly((x, 381), (x, 394), closed=False), red.dark, 3.5)
    grit.stroke(rrect(364, 379, 38, 17, 7), red.dark, 5.5)
    oh = h.group(pivot=(386, 388), o=B(lambda f: 100 if wow(f) else 0, 1), s=B(lambda f: (100, 100 + 10 * math.sin(f * 0.3)), 3))
    oh.fill(ell(386, 388, 10, 12), "#5a1420")
    oh.stroke(ell(386, 388, 10, 12), red.dark, 5)
    h.fill(ell(336, 386, 13, 8), "#ffb09a", o=75)
    arm(t.layer("arm"), (226, 366), (-76, 82), (-54, -100), -1, False)
    for i, t0 in enumerate((13, 19, 25, catch + 6, catch + 12)):
        s = -1 if i % 2 else 1
        mote(t, [(372 + s * 10, 318), (372 + s * 34, 290), (372 + s * 56, 300), (372 + s * 68, 334)], t0, t0 + 26, shape=lambda g: drop(g, 0.85))
    spark(t, 180, 118, 0, 40, dur=26)
    spark(t, 322, 128, 132, 44, dur=44)
    spark(t, 184, 220, 146, 34, dur=34)


@trophy("all_day")
def squirrel(t):
    """Round and round, every hour of the day."""
    c, R = (256, 232), 186
    ground(t, y=488, r=150)
    st = t.layer("stand")
    for s in (-1, 1):
        leg = spline((256 + s * 70, 404), (256 + s * 92, 440), (256 + s * 118, 474), closed=False)
        st.stroke(leg, BRONZE.dark, 35)
        st.stroke(leg, lin((256 - 120, 240), (256 + 120, 474), *BRONZE.fill), 20)
        st.stroke(leg.move(-4, -2), BRONZE.hi, 4, o=70)
    foot = rrect(112, 462, 288, 26, 13)
    part(st, foot, BRONZE, w=6, edge=4, ang=20)
    wheel = t.layer("wheel", pivot=c, r=K((0, 0, "lin"), (END, -360)))
    wheel.fill(ell(*c, R - 12), rad(c, R, (0, "#4a3a6a", 0.35), (0.8, "#2a2144", 0.55), (1, "#1a142c", 0.75)))
    for i in range(12):
        # Twelve rungs, like the hours on a dial.
        a = TAU * i / 12
        p = poly((c[0] + 40 * math.cos(a), c[1] + 40 * math.sin(a)), (c[0] + (R - 10) * math.cos(a), c[1] + (R - 10) * math.sin(a)), closed=False)
        wheel.stroke(p, BRONZE.dark, 9, o=75)
        wheel.stroke(p, "#d58c57", 3.6, o=70)
        # A bright peg travels with every other spoke.
        if i % 2 == 0:
            jewel(wheel, c[0] + (R-37)*math.cos(a), c[1] + (R-37)*math.sin(a), 10, "#21c4ea", BRONZE)
    for i in range(24):
        a = TAU * (i + 0.5) / 24
        wheel.fill(ell(c[0] + R * math.cos(a), c[1] + R * math.sin(a), 5), "#ffe6c8")
    root = t.null("run", pivot=(256, 400), d=B(lambda f: (3 * math.sin(TAU * 3 * f / END), -9 * abs(math.sin(TAU * 8 * f / END)) + 2), 2),
                  r=B(lambda f: -4 + 3.5 * math.sin(TAU * 8 * f / END + 0.6), 2))
    fur, cream = enamel("#e2701f"), "#ffe9cc"

    def legs(name, pairs, back):
        l = t.layer(name, root)
        for j, (x, y, ph, reach) in enumerate(pairs):
            def at(f, x=x, y=y, ph=ph, reach=reach):
                a = TAU * (8 * f / END + ph)
                return spline((x, y), (x + reach * 0.45 * math.cos(a) - 8, y + 30), (x + reach * math.cos(a), y + 56 - 20 * max(0.0, math.sin(a))), closed=False)
            m = Morph(at, 1 if False else 2)
            l.stroke(m, fur.dark, 33)
            l.stroke(m, mix(fur.fill[2], fur.dark, 0.35) if back else fur.fill[1], 18)
    legs("legs back", ((222, 338, 0.15, 40), (306, 330, 0.62, 40)), True)
    tl = t.null("tail", root, pivot=(196, 334), r=B(lambda f: 7 * math.sin(TAU * 8 * f / END - 1.0) - 2, 2))
    g = t.layer("tail", tl)
    tail = spline((206, 350), (150, 344), (102, 290), (92, 214), (126, 150), (184, 136), (222, 170), (212, 214), (178, 218), (170, 244), (186, 288), (216, 318))
    part(g, tail, fur, w=7, edge=8)
    for p in (spline((176, 326), (134, 268), (134, 200), (168, 166), closed=False), spline((150, 318), (116, 262), (116, 206), closed=False)):
        g.stroke(p, "#ffc48a", 8, o=65)
    b = t.layer("body", root)
    bd = spline((190, 330), (214, 288), (268, 272), (322, 286), (340, 322), (312, 358), (252, 372), (206, 362))
    part(b, bd, fur, w=7, edge=7)
    b.fill(spline((232, 352), (274, 336), (322, 324), (326, 344), (290, 362), (250, 368)), cream, o=95)
    hd = t.null("head", root, pivot=(318, 284), r=B(lambda f: 3.5 * math.sin(TAU * 8 * f / END + 1.6), 2))
    h = t.layer("head", hd)
    for x, y, a in ((300, 214, -16), (340, 206, 8)):
        ear = Path([(x - 17, y + 24) * 3, (x, y - 34, x - 14, y - 14, x + 12, y - 14), (x + 17, y + 24) * 3]).rot(a, (x, y + 20))
        part(h, ear, fur, w=5, edge=4)
        h.stroke(poly((x, y - 30), (x + 1, y - 46), closed=False).rot(a, (x, y + 20)), fur.dark, 9)
    face = spline((280, 262), (294, 220), (338, 208), (376, 228), (394, 258), (412, 278), (392, 300), (346, 310), (300, 300))
    part(h, face, fur, w=7, edge=7)
    h.fill(spline((352, 276), (384, 262), (408, 278), (390, 296), (354, 302), (336, 290)), cream)
    h.fill(ell(408, 272, 11, 9), "#3a1408")
    h.fill(ell(405, 269, 3.4), "#ffffff", o=85)
    eye(h, 350, 250, 16, blinks(84))
    h.fill(ell(326, 282, 13, 8), "#ff9d78", o=75)
    h.stroke(spline((376, 290), (386, 293), (394, 288), closed=False), fur.dark, 5)
    legs("legs", ((240, 350, 0.0, 44), (318, 338, 0.5, 44)), False)
    # The near rim of the wheel, and drops of sweat.
    rim = t.layer("rim")
    for w, paint in ((34, BRONZE.dark), (20, lin((70, 50), (440, 420), *BRONZE.fill))):
        rim.stroke(ell(*c, R), paint, w)
    rim.stroke(ell(*c, R - 3), lin((70, 50), (330, 330), (0, BRONZE.hi, 1), (0.6, BRONZE.hi, 0.1), (1, BRONZE.hi, 0)), 4)
    marks = t.layer("marks", pivot=c, r=K((0, 0, "lin"), (END, -360)))
    for i in range(12):
        a = TAU * i / 12
        marks.stroke(poly((c[0] + (R - 7) * math.cos(a), c[1] + (R - 7) * math.sin(a)), (c[0] + (R + 7) * math.cos(a), c[1] + (R + 7) * math.sin(a)), closed=False), BRONZE.dark, 6, o=80)
    for i in range(5):
        t0 = 8 + i * 33
        mote(t, [(300 - 8 * i, 206), (262 - 10 * i, 176), (228 - 12 * i, 182), (204 - 12 * i, 214)], t0, t0 + 30, shape=lambda g: drop(g, 0.9))
    spark(t, 122, 108, 6, 42)
    spark(t, 410, 130, 72, 38)
    spark(t, 396, 342, 130, 40)


@trophy("friday_13")
def black_cat(t):
    ground(t, y=484, r=170)
    back = t.layer("halo", pivot=(256, 250), s=B(lambda f: (100 + sway(4, 2)(f),) * 2, 6))
    glow(back, (256, 236), 236, "#9a6bff", 0.5)
    # A lucky cat on an unlucky night. Two little bats beat their wings behind it.
    for side in (-1, 1):
        bat = t.layer("bat", pivot=(0, 0), d=B(lambda f, s=side: (256+s*(170+8*math.sin(TAU*f/END)),
                      118+30*s + 27*math.sin(TAU*2*f/END+s)), 4), r=side*20)
        for s in (-1, 1):
            wing = bat.group(r=B(wave(24*s, 6, 0.17*side), 3))
            path = svg("M0 0 Q15 -20 40 -16 Q31 -3 39 9 Q28 5 20 17 Q10 10 0 16 Z")[0]
            wing.fill(path.scale(s, 1, (0, 0)), "#9d72ed")
        bat.fill(ell(0, 6, 10, 14), "#613ca6")
        for s in (-1, 1):
            bat.fill(ell(s*4, 3, 2.4), "#ffd579")
    brick = enamel("#9f4b51")
    w = t.layer("wall")
    wall = rrect(76, 372, 360, 108, 12)
    w.stroke(wall, brick.dark, 16)
    w.fill(wall, "#7a3a22")
    for r in range(3):
        for k in range(-1, 5):
            x0, x1 = 84 + k * 78 + (39 if r % 2 else 0), 84 + k * 78 + 70 + (39 if r % 2 else 0)
            x0, x1 = max(x0, 84), min(x1, 428)
            if x1 - x0 > 12:
                y = 380 + r * 33
                q = rrect(x0, y, x1 - x0, 27, 6)
                c_ = tone("#c9663a", (-0.03, 0.02, 0.05, -0.05)[(r * 3 + k) % 4])
                w.fill(q, lin((x0, y), (x0 + 20, y + 30), tone(c_, 0.09), c_, tone(c_, -0.09)))
                w.stroke(poly((x0 + 8, y + 5), (x1 - 8, y + 5), closed=False), "#ffc9a0", 3, o=55)
    w.stroke(wall, brick.dark, 7)
    cap = rrect(62, 354, 388, 26, 10)
    part(w, cap, enamel("#8d8a9c"), w=6, edge=4, ang=80)
    fur = Mat(["#120d1c", "#2a2140", "#120d1c"], ["#6a5f8c", "#453c63", "#2c2545"], "#b9aee6", "#0f0a18")

    def tail(f):
        s = math.sin(TAU * 2 * f / END)
        s2 = math.sin(TAU * 2 * f / END - 0.9)
        return spline((330, 346), (392, 342), (412, 386), (398 + 16 * s, 436), (430 + 34 * s2, 466), closed=False)
    m = Morph(tail, 3)
    tail_l = t.layer("tail")
    tail_l.stroke(m, fur.dark, 41)
    tail_l.stroke(m, lin((330, 330), (440, 470), "#6a5f8c", "#453c63", "#2c2545"), 26)
    tail_l.stroke(m.move(-5, -4), "#b9aee6", 5, o=60)
    breath = sway(1, 2)
    root = t.null("cat", pivot=(256, 356), s=B(lambda f: (100 - 1.2 * breath(f), 100 + 1.4 * breath(f)), 5))
    b = t.layer("body", root)
    bd = spline((256, 176), (316, 206), (348, 280), (352, 338), (330, 358, 0), (182, 358, 0), (160, 338), (164, 280), (196, 206))
    part(b, bd, fur, w=7, edge=8)
    b.fill(spline((256, 214), (284, 240), (282, 300), (256, 330), (230, 300), (228, 240)), "#7d72a3", o=45)
    for s in (-1, 1):
        # The haunches, and two paws in front.
        part(b, spline((256 + s * 66, 284), (256 + s * 98, 308), (256 + s * 96, 348), (256 + s * 70, 358), (256 + s * 42, 352), (256 + s * 46, 312)), fur, w=6, edge=6)
    for s in (-1, 1):
        part(b, rrect(256 + s * 23 - 20, 262, 40, 100, 20), fur, w=6, edge=5)
        for dx in (-7, 7):
            b.stroke(poly((256 + s * 23 + dx, 346), (256 + s * 23 + dx, 356), closed=False), fur.dark, 4.5)
    tilt = keyed((0, 0), (30, 0), (52, -9), (96, -9), (118, 5), (140, 0), (END, 0))
    hd = t.null("head", root, pivot=(256, 214), r=B(tilt, 3))
    ears = t.layer("ears", hd)
    for s in (-1, 1):
        tw = B(lambda f, s=s: s * (10 * ring(f, 66 if s < 0 else 148, 1, 10, 0.12)) * clamp((END - f) / 10), 2)
        g = ears.group(pivot=(256 + s * 62, 110), r=tw)
        e = Path([(256 + s * 92, 128) * 3, (256 + s * 90, 34, 256 + s * 98, 70, 256 + s * 70, 44), (256 + s * 24, 88) * 3])
        part(g, e, fur, w=6, edge=6)
        g.fill(Path([(256 + s * 80, 108) * 3, (256 + s * 82, 56, 256 + s * 86, 76, 256 + s * 68, 64), (256 + s * 42, 92) * 3]), lin((256, 50), (256, 110), "#ff9fc4", "#b0567f"))
    h = t.layer("head", hd)
    face = spline((256, 76), (322, 88), (360, 136), (350, 192), (306, 228), (256, 236), (206, 228), (162, 192), (152, 136), (190, 88))
    part(h, face, fur, w=7, edge=8)
    h.fill(spark_path(16, 0.35).move(256, 96), "#ffce78")
    look = B(lambda f: (keyed((0, 0), (40, 0), (54, -6), (96, -6), (116, 6), (142, 6), (158, 0), (END, 0))(f), 0), 3)
    for s in (-1, 1):
        eye(h, 256 + s * 45, 148, 28, blinks(26, 104, 168), look, iris="#ffd02e", ring_="#0f0a18", slit=0.5)
        for k in (-1, 0, 1):
            h.stroke(spline((256 + s * 62, 196 + k * 4), (256 + s * 100, 194 + k * 12), (256 + s * 132, 196 + k * 22), closed=False), "#e9e2ff", 3.6, o=80)
    h.fill(spline((256, 178), (290, 186), (288, 210), (256, 220), (224, 210), (222, 186)), "#8b80b4", o=55)
    h.fill(Path([(246, 180, 246, 176, 250, 188), (256, 192, 252, 191, 260, 191), (266, 180, 262, 188, 266, 176)]), "#ff9fc4")
    for s in (-1, 1):
        h.stroke(spline((256, 193), (256 + s * 8, 206), (256 + s * 22, 204), closed=False), "#120d1c", 5.5)
    col = t.layer("collar", root)
    band = join(arc(256, 216, 74, 26, 160, 20, 6), arc(256, 232, 74, 26, 20, 160, 6))
    part(col, band, enamel("#e0222f"), w=5, edge=3, ang=20)
    tag = t.layer("tag", root, pivot=(256, 250), r=B(lambda f: 13 * math.sin(TAU * 2 * f / END + 0.5), 3))
    c = (256, 284)
    part(tag, ell(*c, 33), GOLD, w=6, edge=4)
    tag.fill(text("13", FONT, 36, 255, 284, -2), GOLD.dark)
    tag.stroke(ell(256, 250, 8), GOLD.dark, 8)
    tag.stroke(ell(256, 250, 8), GOLD.fill[1], 3)
    spark(t, 196, 100, 10, 36, parent=hd, tint="#c9b4ff")
    spark(t, 282, 268, 78, 36, parent=root)
    spark(t, 404, 130, 126, 36, tint="#c9b4ff")


@trophy("leap_day", fit=(0.94, (256, 490)))
def frog(t):
    """It waits four years and jumps."""
    ground(t, y=484, r=150)
    up, land = 44, 92
    d, s = None, None

    def y(f):
        if f <= up or f >= land:
            return 0.0
        k = (f - up) / (land - up)
        return -50 * 4 * k * (1 - k)
    press = (lambda f: ring(f, land, 1, 26, 0.07) * clamp((END - f) / 30) + 0.5 * smooth((f - 22) / 16) * (1 - smooth((f - up + 3) / 5)))
    cal = t.null("calendar", pivot=(256, 478), s=B(lambda f: (100 + 4 * press(f), 100 - 5 * press(f)), 2))
    red, paper = enamel("#e8313d"), Mat(["#5a6480", "#7f8aa8", "#5a6480"], ["#ffffff", "#f4f6fb", "#d3dae8"], "#ffffff", "#8592b3")
    c = t.layer("pages", cal)
    for k in (2, 1):
        q = rrect(120 + 6 * k, 290 + 8 * k, 272 - 12 * k, 186, 18)
        c.stroke(q, paper.dark, 14)
        c.fill(q, "#c3cbdc")
    page = rrect(114, 276, 284, 196, 20)
    part(c, page, paper, w=6, edge=5)
    head = join(Path([(114, 330) * 3], False), poly((114, 276, 20), (398, 276, 20), (398, 330), (114, 330)), closed=False)
    top = Path([(114, 332) * 3, (114, 296, 114, 296, 114, 285), (134, 276, 123, 276, 134, 276), (378, 276, 378, 276, 389, 276), (398, 296, 398, 285, 398, 296), (398, 332) * 3])
    c.stroke(top, red.dark, 13)
    c.fill(top, lin((114, 276), (398, 340), *red.fill))
    c.stroke(poly((128, 288), (380, 288), closed=False), "#ffb3b0", 5, o=80)
    for sgn in (-1, 1):
        x = 256 + sgn*113
        for i in range(3):
            c.fill(spark_path(12, 0.34).move(x, 372 + i*30), "#ec3f63" if i == 1 else "#fcb050")
    num_ = text("29", FONT, 124, 254, 402, -6)
    c.stroke(num_, "#7a0f1c", 14)
    c.fill(num_, lin((180, 350), (330, 456), "#ff6a68", "#ec2f3d", "#b0142a"))
    for x in (166, 256, 346):
        r_ = rrect(x - 8, 250, 16, 46, 8)
        c.stroke(r_, SILVER.dark, 13)
        c.fill(r_, lin((x - 8, 0), (x + 8, 0), *SILVER.fill[:6]))
    green = enamel("#54bf3c")
    crouch = (lambda f: smooth((f - 20) / 18) * (1 - smooth((f - up + 2) / 5)))
    air = (lambda f: smooth((f - up) / 8) * (1 - smooth((f - land + 8) / 8)))
    fr = t.null("frog", pivot=(256, 262), d=B(lambda f: (0, y(f) + 4 * press(f)), 2),
                s=B(lambda f: (100 + 9 * crouch(f) - 7 * air(f) + 9 * ring(f, land, 1, 26, 0.07) * clamp((END - f) / 30),
                               100 - 13 * crouch(f) + 10 * air(f) - 11 * ring(f, land, 1, 26, 0.07) * clamp((END - f) / 30)), 2))
    for s in (-1, 1):
        # The hind legs: folded at rest, long in the air.
        lg = t.layer("leg", fr)

        def foot_y(f):
            # Extend at take-off, then fold up. Never push the toes down
            # through the page as the body lifts off the calendar.
            return 254 + min(26 * air(f), max(0, -y(f)) * 0.62)

        def leg(f, s=s):
            a = air(f)
            return spline((256 + s * 70, 214), (256 + s * lerp(146, 118, a), lerp(196, 233, a)), (256 + s * lerp(112, 132, a), foot_y(f) - 5), closed=False)

        def toe(f, s=s):
            a = air(f)
            return (256 + s * lerp(124, 138, a), foot_y(f))
        m = Morph(leg, 2)
        lg.stroke(m, green.dark, 59)
        lg.stroke(m, lin((100, 180), (420, 280), *green.fill), 43)
        g = lg.group(d=B(toe, 2))
        for k in (-1, 0, 1):
            q = ell(s * 14 + k * 17, 2 + abs(k) * 2, 12, 9)
            g.stroke(q, green.dark, 11)
            g.fill(q, "#ffb52e")
    b = t.layer("body", fr)
    for s in (-1, 1):
        part(b, ell(256 + s * 56, 104, 43, 41), green, w=6, edge=6)
    bd = spline((256, 124), (336, 138), (364, 204), (330, 258), (256, 268), (182, 258), (148, 204), (176, 138))
    part(b, bd, green, w=7, edge=8)
    b.fill(spline((256, 176), (318, 190), (324, 236), (256, 260), (188, 236), (194, 190)), lin((256, 176), (256, 260), "#fbffd6", "#d9f5a0", "#a9dc6a"))
    for x, y_, r in ((176, 196, 9), (338, 194, 8), (190, 168, 5), (326, 166, 6)):
        b.fill(ell(x, y_, r, r * 0.8), "#2f8f2c", o=75)
    for s in (-1, 1):
        a_ = spline((256 + s * 52, 206), (256 + s * 62, 240), (256 + s * 54, 262), closed=False)
        b.stroke(a_, green.dark, 33)
        b.stroke(a_, green.fill[1], 19)
        for k in (-1, 0, 1):
            q = ell(256 + s * 54 + k * 13, 266, 9.5, 8)
            b.stroke(q, green.dark, 10)
            b.fill(q, "#ffb52e")
    h = t.layer("face", fr)
    look = B(lambda f: (keyed((0, 0), (14, 0), (26, 0), (60, 0), (110, 0), (124, 5), (146, 5), (160, 0), (END, 0))(f), -5 * crouch(f)), 3)
    for s in (-1, 1):
        x = 256 + s * 56
        h.fill(ell(x, 102, 31, 30), green.dark)
        e = h.group(pivot=(x, 102), s=blinks(10, 134))
        e.fill(ell(x, 102, 27, 26), rad((x - 6, 94), 38, (0, "#fffbe0"), (0.5, "#ffe26b"), (1, "#f0a01c")))
        q = e.group(pivot=(x, 102), d=look)
        q.fill(ell(x, 102, 18, 13), "#14101c")
        q.fill(ell(x - 8, 95, 6.5), "#ffffff")
        q.fill(ell(x + 8, 108, 3), "#ffffff", o=80)
    smile = h.group(pivot=(256, 187), s=B(lambda f: (100, 8 + 100*air(f)), 2))
    smile.fill(spline((208, 180, 0), (256, 188), (304, 180, 0), (276, 214), (236, 214)), "#592841")
    smile.fill(ell(256, 208, 21, 8), "#fd7a95")
    h.stroke(spline((176, 160), (214, 184), (256, 190), (298, 184), (336, 160), closed=False), green.dark, 8)
    for s in (-1, 1):
        h.fill(ell(256 + s * 10, 150, 3.6, 3), green.dark)
        h.fill(ell(256 + s * 84, 170, 16, 9), "#ff9d78", o=70)
    for i in range(10):
        s = -1 if i % 2 else 1
        q = 30 + 14 * (i % 5)
        mote(t, [(256 + s * (60 + q * k * 2.2), 270 - 70 * k + 60 * k * k) for k in (0, 0.3, 0.6, 1)], land - 1, land + 26 + i % 3 * 5, 5 + i % 3 * 2, ("#ffffff", "#ffe26b", "#c9f7a0")[i % 3])
    spark(t, 150, 120, 4, 40)
    spark(t, 372, 296, 108, 40, parent=cal)
    spark(t, 206, 350, 62, 34, parent=cal)
