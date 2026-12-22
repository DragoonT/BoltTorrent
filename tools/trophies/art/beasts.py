"""The beasts of the secret awards: a whale, an ant, a squirrel in its wheel, a black cat, a frog."""
from space import *  # noqa: F403
from acting import _shear
from art import trophy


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


def upright(yaw, c, z=0.0, step=9):
    """Two transforms, one inside the other (for `group` or `null`), that lay what is drawn flat about the point c
    on an upright plane turning with the rest, z in front of the axis: the place and the slope that `View` and
    `Turned.xyz` give, but no path is written anew. For a plane that never turns quite edge-on."""
    def slope(f):
        return _shear(-math.tan(math.radians(yaw(f))) * sin(PITCH))
    outer = dict(pivot=c, d=B(lambda f: (z * sin(yaw(f)), z * cos(yaw(f)) * sin(PITCH)), step), r=B(lambda f: -slope(f)[2], step),
                 s=B(lambda f: (100 * slope(f)[1], 100 / slope(f)[1]), step))
    return outer, dict(pivot=c, r=B(lambda f: -slope(f)[0], step), s=B(lambda f: (100 * cos(yaw(f)), 100), step))


def on_plane(g, yaw, c, z=0.0, step=9):
    """A group on such a plane."""
    a, b = upright(yaw, c, z, step)
    return g.group(**a).group(**b)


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

def sea(t, name, y, amp, n, ph, mat, deep=70, x0=46, x1=466, parent=None, foam=True, swell_=None, step=5, m=10, cycles=2):
    """A band of water whose crest runs, `cycles` waves a loop; it closes the loop. swell_(f, x): how far the water stands up at x."""
    l = t.layer(name, parent)

    def crest(f, dx=0, dy=0):
        def at(i):
            x, still = lerp(x0 + dx, x1 - dx, i / m), max(0.0, math.sin(math.pi * i / m)) ** 0.4
            up = swell_(f, x) * still if swell_ else 0.0
            return x, y + dy - up + amp * math.sin(TAU * (n * i / m - cycles * f / END) + ph) * still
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


@trophy("whale", acts=True)
def whale(t):
    """The sea wells up, humps, and the whale breaches: shows its belly, hangs, comes down on the water and blows for joy."""
    blue, water_ = enamel("#2f78e0"), enamel("#49b4ff")
    A = (250, 300)                    # the middle of the whale; everything of it turns about this point
    up, hit, blow = 25, 74, 94
    pace = Pace((0, 6), (up - 3, 3), (82, 4), (118, 7)) if t.enters else 9
    slow = Pace((0, 12), (up - 3, 4), (82, 6), (118, 10)) if t.enters else 12
    X = come(t, (0, 288), (up - 3, 288, "out"), (50, 222, "lin"), (hit, 222), (102, 240), (END, 240))
    Y = add(come(t, (0, 640), (up - 3, 640, "out"), (50, 198, "in"), (hit, 338, "out"), (hit + 9, 368), (hit + 26, 316), (hit + 44, 338), (hit + 62, 328), (END, 330)), t.live(sway(-8, 1, 0.08)))
    turn = add(come(t, (0, 84), (up - 3, 84), (40, 78), (54, 54, "in"), (hit, -5), (hit + 14, 6), (hit + 32, -3), (hit + 50, 0), (END, 0)), t.live(sway(3.2)))
    bend = add(come(t, (0, -0.42), (up, -0.42), (44, 0.24), (58, 0.46), (hit, -0.2, "out"), (hit + 10, 0.34), (hit + 28, -0.12), (hit + 46, 0), (END, 0)), t.live(sway(0.07, 1, 0.86)))
    roll = add(come(t, (0, 0), (up + 4, 0), (48, 0.8), (58, 0.8), (hit - 2, 0.06), (hit + 8, 0), (END, 0)), t.live(lambda f: 0.05 * (1 - math.cos(TAU * f / END))))
    # The flukes come after the back that drives them, and slap the water on the way down.
    beat = add(come(t, (0, -26), (up + 8, -26), (52, 4), (hit - 4, -26), (hit + 14, 20), (hit + 32, -9), (hit + 50, 4), (hit + 64, 0), (END, 0)), t.live(sway(8, 1, 0.7)))

    fold = t.live(sway(8, 1, 0.7))
    dome = come(t, (0, 0), (10, 0), (up - 1, 54, "out"), (up + 8, -20), (up + 28, 8), (hit - 2, 4, "out"), (hit + 6, -36), (hit + 18, 16), (hit + 32, -8), (hit + 48, 0), (END, 0))
    sides = come(t, (0, 0), (hit, 0, "out"), (hit + 9, 26), (hit + 24, -8), (hit + 40, 4), (hit + 56, 0), (END, 0))

    def humps(f, x):
        def g(x0, w):
            return math.exp(-((x - x0) / w) ** 2)
        return dome(f) * g(lerp(286, 236, swell(f, up + 10, hit)), 84) + sides(f) * (g(88, 60) + g(396, 60))

    def tear(l, _n):
        drop(l, 0.86)
    # The water comes out of one spot and spreads.
    wells = keyed((0, 0.0, "out"), (14, 1), (END, 1))
    pool = t.null("water", pivot=(272, 440), s=B(lambda f: (100 * wells(f), 100 * wells(f) ** 1.5 * (1 + 0.16 * (settle(f, 9, 1, 20, 0.11) if f > 9 else 0))), 2) if t.enters else (100, 100))
    waves = pace if t.enters else 9
    sea(t, "sea back", 396, 7, 2, 0.7, enamel("#1c6fc4"), deep=44, x0=30, x1=482, foam=False, parent=pool, swell_=(lambda f, x: 1.15 * humps(f, x)) if t.enters else None, step=waves, m=8, cycles=1)
    deep_ = ("#e4f6ff", "#8fd3ff", "#2f8fe0")
    if t.enters:
        crown(t, "crown back", 240, 398, hit - 1, 40, 176, 262, 6, seed=4, wide=0.2, low=0.3, tint=deep_)
        crown(t, "burst back", 292, 398, up - 3, 34, 128, 130, 5, seed=11, tint=deep_)
        # Water runs off it while it hangs, and flies wide when it falls; behind it, so that nothing crosses the face.
        burst(t, None, (268, 372), 7, up + 1, tear, power=230, spread_=130, dur=36, fall=0.9, seed=2, stagger=1.2, turn=0, grow=1.1)
        for side in (-1, 1):
            burst(t, None, (240 + side * 150, 396), 5, hit + 1, tear, power=230, up=0.6, spread_=40, dur=38, fall=0.9, seed=8 + side, stagger=0.7, turn=0, grow=1.2, lead=-90 + side * 1)

    # What is under water is not seen below the bowl of the sea.
    bowl = Path([(-60, -200) * 3, (572, -200) * 3, (572, 404) * 3, (492, 404, 492, 404, 486, 460), (256, 484, 360, 484, 152, 484), (20, 404, 26, 460, 20, 404), (-60, 404) * 3])

    def flat(f):
        if not t.enters:
            return 0.0
        return 0.12 * settle(f, hit + 5, 1, 24, 0.07) * calm(f) * (1 if f > hit + 5 else smooth((f - hit) / 5)) - 0.09 * during(f, up - 2, 48, 10)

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

    def near_(f, p):
        """Whole pixels do for what flies past, not for what floats."""
        return whole(p) if t.enters and f < 118 else p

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
        return near_(f, join(back, spline(h[0][:2], *p, h[9][:2], closed=False)).map(bent(bend(f))))
    l = t.layer("whale", ip=up - 4 if t.enters else 0).clip(bowl)
    g = posed(l, A, d=lambda f: (X(f) - A[0], Y(f) - A[1]), r=turn, k=lambda f: 0.92 - (0.02 * during(f, up, hit + 20, 20) if t.enters else 0), step=pace, squash=flat)
    hull = Morph(once(lambda f: near_(f, HULL.map(bent(bend(f))))), pace)
    fin_ = spline((236, 322), (286, 320), (318, 366), (326, 420, 0), (268, 402), (236, 356))
    if t.enters:
        # The far fin shows only when the belly does.
        far = g.group(o=B(lambda f: 100 if roll(f) > 0.12 else 0, 1)).group(**rides(196, 380)).group(
            pivot=(196, 380), r=B(lambda f: 34 + 24 * math.sin(f * 0.30), pace), s=B(lambda f: (100, 100 * clamp(roll(f) * 1.5, 0.05)), pace))
        part(far, fin_.move(-66, 44), enamel("#2464c4"), w=6, edge=5)
    tail_ = g.group(**rides(436, 204)).group(pivot=(440, 200), r=B(beat, pace), s=B(lambda f: (100, 100 - fold(f)), pace))
    flukes = Path([(441, 212, 424, 204, 458, 204), (500, 106, 496, 168, 500, 84), (442, 144, 462, 92, 428, 96), (366, 122, 384, 88, 372, 176)])
    part(tail_, flukes, blue, w=6, edge=6, skirt=17)
    tail_.stroke(spline((441, 158), (438, 178), (441, 194), closed=False), blue.dark, 6, o=70)
    for q in (spline((384, 128), (404, 150), (424, 176), closed=False), spline((488, 118), (472, 146), (456, 176), closed=False)):
        tail_.stroke(q, "#bfe2ff", 5, o=60)
    g.stroke(hull, blue.dark, 17)
    g.fill(hull, lin((120, 160), (330, 400), "#7cc0ff", "#3f8cf0", "#2a6cd6", "#1c4fae"))
    # Light on its back goes over the top as it turns its belly to us.
    slide = g.group(d=B(lambda f: (-8 * roll(f), -64 * roll(f)), pace), o=B(lambda f: 100 * (1 - clamp(roll(f) * 3 - 0.3)), pace), pivot=(200, 170), s=B(lambda f: (100, 100 - 60 * roll(f)), pace))
    slide.fill(Morph(lambda f: near_(f, spline((72, 254), (140, 180), (222, 175), (295, 208), (212, 203), (137, 219)).map(bent(bend(f)))), slow), lin((95, 190), (272, 228), (0, "#b3ffff", 0.88), (1, "#68d3ff", 0.03)))
    for dx, dy, r in ((116, 244, 11), (140, 230, 6), (103, 273, 5)):
        slide.fill(ell(dx, dy, r, r*0.55, -34), "#defdff", o=82)
    for x, y, r in ((300, 226, 9), (330, 250, 6), (270, 204, 6), (362, 262, 5)):
        slide.fill(ell(x, y, r, r * 0.8), "#9ad4ff", o=80)
    g.stroke(Morph(once(lambda f: near_(f, hull.at(f).inset(8))), pace), lin((90, 150), (330, 330), (0, "#e6f6ff", 1), (0.5, "#e6f6ff", 0.2), (1, "#e6f6ff", 0)), 7)
    g.fill(Morph(belly, pace), lin((200, 200), (220, 410), "#ffffff", "#e6f4ff", "#9cc4ee"))
    for low in (0.26, 0.5, 0.74):
        g.stroke(Morph(lambda f, low=low: near_(f, spline((lerp(60, 70, low), lerp(310, 348, low)), *line(roll(f), low)[1:4], closed=False).map(bent(bend(f)))), slow), "#6b9fd6", 5, o=70)
    g.stroke(Morph(lambda f: near_(f, spline((52, 304), *line(roll(f)), (384, 340), closed=False).map(bent(bend(f)))), pace), blue.dark, 7)
    g.stroke(hull, lin((60, 160), (440, 400), *blue.line), 8)
    # The face goes up and round with the roll.
    face = g.group(**rides(180, 290)).group(pivot=(180, 280), d=B(lambda f: (-10 * roll(f), -106 * roll(f)), pace), s=B(lambda f: (100, 100 - 34 * roll(f)), pace))
    face.stroke(spline((128, 329), (158, 322), (180, 300), closed=False), blue.dark, 7)
    if t.enters:
        wide = keyed((0, 0.1), (up - 3, 0.1), (up + 3, 1.05), (56, 1.05), (62, 1.35), (hit - 3, 1.35), (hit + 2, 0.07), (hit + 10, 0.07), (hit + 16, 1.0), (END, 1))
        glad = (lambda f: 36 <= f < 58 or blow + 3 <= f < blow + 28)
        look = (lambda f: (0, -3 * during(f, blow - 8, blow + 34)))
    else:
        wide = (lambda f: 1 - 0.93 * during(f, 76, 87, 4))
        glad = None
        look = (lambda f: (-4 * during(f, 24, 70, 8), -2.5 * during(f, 24, 70, 8)))
    gaze(face, 190, 280, 18, blue.dark, wide, B(look, 3), glad)
    face.stroke(arc(190, 252, 20, 9, 200, 330, 3), blue.dark, 6)
    face.fill(ell(146, 300, 15, 8), "#ff9fb8", o=75)
    rows = add(come(t, (0, 0), (up + 4, 0), (up + 16, -50), (hit - 6, -50), (hit + 4, -30), (hit + 15, 24), (hit + 28, -12), (hit + 42, 5), (hit + 56, 0), (END, 0)), t.live(sway(11, 1, 0.3)),
               (lambda f: 16 * math.sin(f * 0.3) * during(f, 34, hit)) if t.enters else (lambda f: 0))
    near = g.group(**rides(256, 330)).group(pivot=(256, 330), d=B(lambda f: (0, -92 * roll(f)), pace), r=B(lambda f: -8 + rows(f), pace))
    part(near, fin_, blue, w=6, edge=5)
    # The fountain: after the leap it blows for joy, and then it goes on softly.
    tall = come(t, (0, 0.0), (blow, 0.0, "out"), (blow + 9, 1.78), (blow + 22, 0.86), (blow + 34, 1.12), (blow + 45, 1), (END, 1))
    lives = t.live(lambda f: math.sin(TAU * 2 * f / END))
    jet = g.group(**rides(206, 160)).group(pivot=(206, 164), s=B(lambda f: (100 * clamp(0.35 + 0.65 * tall(f), 0, 1.1) * (1 - 0.035 * lives(f)), 100 * tall(f) * (1 + 0.07 * lives(f))), 3 if t.enters else 8),
                                           o=B(lambda f: 100 if tall(f) > 0.03 else 0, 1) if t.enters else 100)
    if not t.enters:
        # A few drops fall off its ends on to the back.
        for n, (side, a) in enumerate(((-1, 14), (1, 52), (-1, 96), (1, 134))):
            q = jet.group(d=B(lambda f, a=a, side=side: (206 + side * (66 + 5 * clamp((f - a) / 30)), 112 + 58 * clamp((f - a) / 30) ** 2), 5, a, a + 30),
                          s=B(lambda f, a=a: (100 * smooth((f - a) / 7) * (1 - smooth((f - a - 25) / 5)),) * 2, 3, a, a + 30), o=B(lambda f, a=a: 100 if a < f < a + 30 else 0, 1))
            drop(q, 0.62)
    for s in (-1, 1):
        p = Path([(206 - s * 7, 162, 206 - s * 7, 162, 206 - s * 6, 112), (206 + s * 40, 60, 206 + s * 8, 62, 206 + s * 72, 58), (206 + s * 84, 104, 206 + s * 86, 80, 206 + s * 84, 122),
                  (206 + s * 62, 100, 206 + s * 66, 120, 206 + s * 62, 86), (206 + s * 40, 88, 206 + s * 52, 82, 206 + s * 20, 92), (206 + s * 9, 162, 206 + s * 11, 120, 206 + s * 9, 162)])
        jet.stroke(p, water_.dark, 14)
        jet.fill(p, lin((206, 50), (206, 162), "#ffffff", "#bfeaff", "#5cc0ff"))
        jet.stroke(spline((206 + s * 5, 150), (206 + s * 14, 98), (206 + s * 42, 73), (206 + s * 68, 86), closed=False), "#ffffff", 4, o=80)
    if t.enters:
        burst(t, None, (204, 74), 5, blow + 5, tear, power=92, spread_=210, dur=40, fall=1.5, seed=6, stagger=0.8, turn=0)
        crown(t, "crown", 240, 420, hit, 36, 180, 206, 7, seed=7, wide=0.16, low=0.14)
        crown(t, "burst", 288, 418, up - 2, 32, 108, 92, 5, seed=3)
    front = sea(t, "sea", 414, 9, 2, 0.0, enamel("#2f9be8"), deep=54, x0=14, x1=498, parent=pool, swell_=humps if t.enters else None, step=waves, cycles=1)
    # Light in the water: strokes that slide along under the crest.
    for i, (x, y, w) in enumerate(((104, 452, 26), (212, 470, 34), (330, 456, 24), (408, 462, 18))):
        front.group(d=B(lambda f, i=i: (10 * math.sin(TAU * (f / END + i * 0.23)), 3 * math.sin(TAU * (f / END + 0.25 + i * 0.23))), 15)).stroke(
            spline((x - w, y + 1), (x, y - 5), (x + w, y + 1), closed=False), "#bfeaff", 6, o=62)
    if t.enters:
        spark(t, 330, 226, 128, 36, dur=30)
    else:
        spark(t, 116, 246, 40, 36, dur=30)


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


@trophy("ant", fit=(1.05, (258, 482)), acts=True)
def ant(t):
    """It hops out of its hill, sees the block coming, is pressed to the ground by it, and heaves it up."""
    red, earth = enamel("#e2562f"), enamel("#a8663a")
    out, land, catch = 12, 34, 61
    push = catch + 25
    zero = (lambda f: 0.0)
    shake = (lambda f: math.sin(f * 0.78) * during(f, catch + 6, push + 2, 6)) if t.enters else zero
    breath = t.live(sway(4))
    sink = add(come(t, (0, 0), (land, 0, "out"), (land + 7, 24), (land + 16, -5), (catch - 3, -7), (catch, -7, "out"), (catch + 9, 39), (catch + 14, 36), (push, 41, "out"),
                    (push + 9, -16), (push + 20, 6), (push + 32, -2), (push + 44, 0), (END, 0)), breath)
    aim = come(t, (0, 0), (land + 4, 0), (land + 18, 10), (catch, 0), (END, 0))
    tip = add(come(t, (0, -16), (out + 6, -16), (land, 5, "out"), (land + 10, -3), (catch, -5, "out"), (catch + 9, 6), (push, 7, "out"), (push + 10, -7), (push + 24, 2), (push + 38, 0), (END, 0)), t.live(sway(0.9, 1, 0.8)))
    pace = Pace((0, 3), (catch - 2, 2), (push + 24, 4), (push + 48, 9)) if t.enters else 9
    root_d = (lambda f: (aim(f), sink(f) + 1.8 * shake(f)))
    airy = (lambda f: during(f, out, land, 8)) if t.enters else zero

    # ---- the hill it comes from
    shadow_of(t, 470, 190, height=(lambda f: -190 * (1 - smooth(f / land))) if t.enters else None)
    if t.enters:
        rise = keyed((0, 0.0, "out"), (11, 1.08), (17, 1), (land - 8, 1, "in"), (land + 8, 0), (END, 0))
        size = B(lambda f: (100 * (0.7 + 0.3 * min(rise(f), 1.0)) + 5 * settle(f, out, 1, 9, 0.2), 100 * rise(f)), 2)
        slope = spline((120, 470, 0), (170, 446), (204, 400, 0), (308, 400, 0), (342, 446), (392, 470, 0), (256, 480), closed=True)
        l = t.layer("hill", pivot=(256, 472), s=size, op=land + 8)
        part(l, slope, earth, w=6, edge=6)
        for x, y, r in ((186, 452, 7), (236, 462, 5), (330, 456, 7), (296, 440, 5), (212, 432, 4)):
            l.fill(ell(x, y, r, r * 0.62), earth.dark, o=60)
        l.paint(ell(256, 400, 52, 13), (earth.dark, 100, 15), (earth.fill[0], 100, 5), "#3a1a10")
    # It grows as it comes towards us, and lands in front of its hill.
    hop = t.null("hop", pivot=(250, 462), d=B(lambda f: (come(t, (0, 6), (out, 6), (land, 0), (END, 0))(f), come(t, (0, 4), (out - 2, 4, "out"), (out + 11, -150, "in"), (land, 0), (END, 0))(f)), 2),
                 s=B(lambda f: (100 * come(t, (0, 0.18), (out, 0.18, "lin"), (land - 2, 0.96), (land, 1), (END, 1))(f),) * 2, 2)) if t.enters else None
    first = out - 3 if t.enters else 0

    # ---- the block: far away, falling, caught, heaved up
    high = add(come(t, (0, -112), (land + 2, -112, "in"), (catch, 0, "out"), (catch + 9, 47), (catch + 14, 44), (push, 50, "out"), (push + 9, -18), (push + 20, 7), (push + 32, -2), (push + 44, 0), (END, 0)), breath)
    far = come(t, (0, 0.0), (land + 1, 0.0, "out"), (land + 9, 0.34, "in"), (catch, 1), (END, 1))
    block = (lambda f: (252 + come(t, (0, 84), (land + 2, 84), (catch, 0), (END, 0))(f) + 1.4 * shake(f + 2), 182 + high(f)))
    whirl = come(t, (0, -330), (land, -330, "lin"), (catch - 5, -24, "out"), (catch + 3, 0), (END, 0))
    face_ = t.live(sway(13))
    look_ = (lambda f: (45 + whirl(f) / 4 + face_(f), 32 - whirl(f)))
    rock = add((lambda f: 2.4 * shake(f) + 6 * settle(f, push + 6, 1, 24, 0.075) * calm(f) * smooth((f - push - 6) / 5)) if t.enters else zero, t.live(sway(1.2, 1, 0.8)))
    if t.enters:
        burst(t, None, (252, 262), 10, push + 3, stars(14), power=220, up=0.8, spread_=330, dur=40, fall=0.3, seed=4, stagger=0.2)
        dust(t, None, 236, 468, land, 1.5, dur=22, colour="#d8ab7c")
        dust(t, None, 236, 468, catch + 4, 1.3, dur=20, colour="#d8ab7c")
    root = t.null("ant", hop, pivot=(250, 392), d=B(root_d, pace), r=B(tip, pace))

    def held(x, y, f):
        """Where a point of the body is on the canvas."""
        a = math.radians(tip(f))
        dx, dy = root_d(f)
        return 250 + (x - 250) * math.cos(a) - (y - 392) * math.sin(a) + dx, 392 + (x - 250) * math.sin(a) + (y - 392) * math.cos(a) + dy

    def legs(name, back):
        l = t.layer(name, hop, ip=first)
        for i, (x, foot, side) in enumerate(((208, 142, 1), (238, 226 if back else 246, 1 if back else -1), (268, 350, -1))):
            foot += 16 if back else 0

            def at(f, x=x, foot=foot, side=side, i=i):
                hip = held(x, 388, f)
                up = airy(f)
                end = (lerp(foot, hip[0] + (foot - hip[0]) * 0.8, up), 460 - (5 if back else 0) - 12 * up)
                k = bend_leg(hip, end, 46, 66, side)
                return Path([(*hip, *hip, *hip), (*k, *k, *k), end * 3], False)
            m = Morph(once(at), pace)
            l.stroke(m, red.dark, 24)
            l.stroke(m, mix(red.fill[2], red.dark, 0.35) if back else red.fill[1], 11)
            if not back:
                l.stroke(m.move(-2, -2), red.hi, 3, o=60)
    grip = come(t, (0, 0.0), (catch - 9, 0.0), (catch - 1, 1), (END, 1))

    def arm(g, shoulder, corner, free, side, back):
        def at(f):
            s, b = held(*shoulder, f), block(f)
            q = grip(f)
            wave_ = 7 * math.sin(f * 0.3 + side) * (1 - q)
            hold = View(45 + face_(f), 32, rock(f), k=77, c=(0, 0)).at(*corner)       # a point of the block's lower edge
            hand = (lerp(s[0] + free[0] + wave_, b[0] + hold[0], q), lerp(s[1] + free[1] + wave_, b[1] + hold[1], q))
            k = bend_leg(s, hand, 66, 62, side)
            return spline(s, k, hand, closed=False)
        m = Morph(once(at), pace)
        g.stroke(m, red.dark, 24)
        g.stroke(m, mix(red.fill[2], red.dark, 0.3) if back else red.fill[1], 11)
        if not back:
            g.stroke(m.move(-2, -1), red.hi, 3, o=60)
    legs("legs back", True)
    arm(t.layer("arm back", hop, ip=first), (264, 366), (0.36, 1, 1), (20, -112), 1, True)
    bx = t.layer("block", pivot=(0, 0), d=B(block, pace), r=B(rock, pace), s=B(lambda f: (100 * far(f),) * 2, 2) if t.enters else (100, 100), ip=land + 1 if t.enters else 0)
    glow(bx, (0, 0), 180, "#49b4ff", 0.3)
    crate(bx, look_, 77, step=Pace((0, 2), (catch + 4, 9)) if t.enters else swing())
    # ---- the body: the belly trails behind the rest of it
    l = t.layer("body", root, ip=first)
    lag = (lambda f: 0.34 * (sink(max(0, f - 5)) - sink(f)) * calm(f)) if t.enters else zero
    puff = t.live(sway(2.2, 1, 0.3))
    belly = l.group(pivot=(204, 376), r=B(lambda f: -lag(f) + puff(f) * 0.9, pace), s=B(lambda f: (100 + 0.10 * lag(f) + puff(f) * 0.5, 100 - 0.10 * lag(f) + puff(f)), pace))
    part(belly, ell(140, 372, 74, 54, -12), red, w=6, edge=7)
    for a in (-0.42, 0.0, 0.42):
        belly.stroke(spline((140 + a * 108, 372 - 47 * math.sqrt(1 - a * a) - a * 18), (152 + a * 112, 372 - a * 22), (140 + a * 108, 372 + 47 * math.sqrt(1 - a * a) - a * 18), closed=False), red.dark, 5, o=65)
    belly.fill(ell(112, 342, 24, 11, -24), "#ffffff", o=60)
    part(l, ell(238, 374, 42, 32), red, w=6, edge=5)
    legs("legs", False)
    nod = add(come(t, (0, 0), (out + 6, -14), (land, 6, "out"), (land + 11, -30), (catch - 6, -24), (catch, -14, "out"), (catch + 9, 3), (push, 5, "out"), (push + 10, -16), (push + 26, -7), (push + 44, 0), (END, 0)), t.live(sway(3, 1, 0.55)))
    head = t.null("head", root, pivot=(296, 372), r=B(lambda f: nod(f) + 1.5 * shake(f + 3), pace), d=B(lambda f: (0, -0.22 * max(0.0, sink(f))), pace))
    an = t.layer("antennae", head, ip=first)
    # The antennae are whipped about by whatever the head does.
    whip = (lambda f: (nod(max(0, f - 6)) - nod(f)) * 1.2 * calm(f)) if t.enters else zero
    feelers = [t.live(sway(8, 1, 0.1)), t.live(sway(8, 2, 0.45))]
    for i, (x1, y1, x2, y2) in enumerate(((386, 262, 436, 250), (412, 284, 462, 288))):
        def feel(f, i=i, x1=x1, y1=y1, x2=x2, y2=y2):
            w = feelers[i](f) + whip(max(0, f - 2 * i))
            sad = 24 * during(f, catch + 1, push + 6, 9) if t.enters else 0.0
            return spline((360, 330), (x1 + sad * 0.2, y1 + w * 0.5 + sad * 0.6), (x2 - sad * 0.3, y2 + w * 1.3 + sad * 1.7), closed=False)
        beat = Pace((0, 3), (push + 40, 9)) if t.enters else 9
        m = Morph(once(feel), beat)
        an.stroke(m, red.dark, 18)
        an.stroke(m, red.fill[1], 7)
        g = an.group(d=B(lambda f, m=m: m.at(f).pts[-1][:2], beat))
        g.fill(ell(0, 0, 13), red.dark)
        g.fill(ell(0, 0, 8), red.fill[0])
    h = t.layer("face", head, ip=first)
    part(h, spline((300, 338), (344, 304), (396, 316), (416, 364), (394, 406), (342, 414), (302, 390)), red, w=6, edge=7)
    # The features go over the ball of the head as it turns a little to us and away.
    turn = t.live(sway(5, 1, 0.75))
    f_ = h.group(d=B(lambda f: (turn(f), -0.2 * turn(f)), pace))
    if t.enters:
        wide = keyed((0, 1.1), (land + 4, 1), (land + 10, 1.3), (catch, 1.35), (push + 9, 1.1), (push + 30, 1), (END, 1))
        look = keyed((0, 0), (land + 2, 0), (land + 10, -4.5), (catch - 2, -3), (catch + 12, 0), (END, 0))
    else:
        wide = (lambda f: 1 - 0.93 * during(f, 58, 69, 4))
        look = (lambda f: -3.4 * during(f, 84, 138, 8))
    gaze(f_, 364, 350, 22, red.dark, wide, B(lambda f: (look(f), 1.1 * look(f)), 3), glad=(lambda f: push + 12 <= f < push + 50) if t.enters else None,
         squeeze=(lambda f: catch + 3 <= f < push + 4) if t.enters else None, side=1)
    # The mouth: open as it looks up, teeth set in the strain, and a proud smile.
    set_ = (lambda f: t.enters and catch + 2 <= f < push + 5)
    wow = (lambda f: t.enters and land + 6 <= f < catch + 2)
    f_.group(o=B(lambda f: 0 if set_(f) or wow(f) else 100, 1) if t.enters else 100).stroke(spline((362, 386), (383, 393), (401, 378), closed=False), red.dark, 6.5)
    if t.enters:
        grit = f_.group(o=B(lambda f: 100 if set_(f) else 0, 1))
        grit.fill(rrect(364, 379, 38, 17, 7), "#ffffff")
        for x in (376, 389):
            grit.stroke(poly((x, 381), (x, 394), closed=False), red.dark, 3.5)
        grit.stroke(rrect(364, 379, 38, 17, 7), red.dark, 5.5)
        oh = f_.group(o=B(lambda f: 100 if wow(f) else 0, 1))
        oh.paint(ell(380, 387, 10, 12), (red.dark, 100, 10), "#5a1420")
    f_.fill(ell(336, 386, 13, 8), "#ffb09a", o=75)
    arm(t.layer("arm", hop, ip=first), (226, 366), (-1, 1, -0.4), (-54, -100), -1, False)
    if t.enters:
        # The front of the hill's mouth: it comes out from behind it.
        l = t.layer("lip", pivot=(256, 472), s=size, op=out + 7)
        l.fill(join(Path([(204, 400) * 3], False), arc(256, 400, 52, 13, 180, 0, 6), Path([(308, 400) * 3, (330, 432) * 3, (182, 432) * 3], False)), lin((120, 0), (392, 0), *earth.fill))
        l.stroke(arc(256, 400, 52, 13, 180, 0, 6), earth.dark, 15)
        l.stroke(arc(256, 400, 52, 13, 180, 0, 6), earth.fill[0], 5)
        for i, t0 in enumerate((catch + 4, catch + 11, catch + 18)):
            s = -1 if i % 2 else 1
            mote(t, [(372 + s * 10, 318), (372 + s * 34, 290), (372 + s * 56, 300), (372 + s * 68, 334)], t0, t0 + 24, shape=lambda g: drop(g, 0.85))
        spark(t, 322, 128, push + 22, 44, dur=40)
    else:
        spark(t, 180, 118, 20, 38, dur=36)
        spark(t, 326, 132, 112, 40, dur=38)


@trophy("all_day", acts=True)
def squirrel(t):
    """The wheel drops into its stand at full spin: the squirrel runs too fast, trips, and is carried once about."""
    c, R, D = (256, 226), 184, 40
    deck = R - 15                     # where its feet are, from the middle of the wheel
    land, trip = 24, 48
    slow_ = 90 / END                  # degrees a frame at a walk: a quarter of a turn in a loop, three strides
    speed = come(t, (0, 7), (land, 6), (trip - 4, 8.8), (trip + 4, 8.4), (84, 7.4), (116, 1.6), (134, slow_), (END, slow_))

    def runs(rate):
        """How far a thing has gone that goes at rate(f) a frame; it is at 0 where the two acts meet."""
        if not t.enters:
            return lambda f: rate(0) * f
        far = [0.0]
        for q in range(END):
            far.append(far[-1] + (rate(q) + rate(q + 1)) / 2)

        def at(f):
            f = clamp(f, 0, END)
            i = min(int(f), END - 1)
            return lerp(far[i], far[i + 1], f - i) - far[-1]
        return at
    hot = (lambda f: clamp((speed(f) - slow_) / 7.6))
    way, pace_ = runs(speed), runs(lambda f: speed(f) / lerp(30, 78, hot(f)))
    stride = (lambda f, ph=0.0: TAU * (pace_(f) + ph))
    if t.enters:
        climb = keyed((0, 0), (land, 0), (trip - 8, -16), (trip, -8), (END, -8))
        back_ = next(f for f in range(trip, END) if climb(trip) + way(f) - way(trip) >= 352)
        regain = keyed((back_, climb(trip) + way(back_) - way(trip), "lin"), (back_ + 6, 379, "out"), (back_ + 12, 384), (back_ + 28, 355), (back_ + 42, 361), (back_ + 54, 360), (END, 360))

        def carried(f):
            return climb(f) if f <= trip else climb(trip) + way(f) - way(trip) if f < back_ else regain(f)
        flat = (lambda f: smooth((f - trip + 2) / 8) * (1 - smooth((f - back_ + 4) / 9)))
        jolt = (lambda f: 1.4 * settle(f, land, 1, 15, 0.09) + settle(f, trip + 6, 1, 13, 0.07) + settle(f, back_ + 4, 1, 15, 0.09))
        pace = Pace((0, 3), (land, 2), (back_ + 14, 3), (back_ + 40, 5))
    else:
        back_ = 0
        carried = sway(1.6, 1, 0.6)
        flat = jolt = (lambda f: 0.0)
        pace = 5
    live_carry = t.live(sway(1.6, 1, 0.6))
    walk = (lambda f: carried(f) + live_carry(f)) if t.enters else carried
    run_ = (lambda f: 1 - flat(f))
    yaw = add(come(t, (0, -38), (land, -9), (land + 22, -15), (END, -14)), t.live(sway(8)))
    step = grid(t, yaw, 40) if t.enters else swing()
    s = Turned(yaw, cx=c[0], step=step)

    shadow_of(t, 486, 176, height=(lambda f: -190 * (1 - smooth(f / 14))) if t.enters else None)
    whole_ = pose(t, "whole", None, (256, 484), lean=lambda f: 0.030 * jolt(max(0, f - 1)) * calm(f) + 0.009 * math.sin(f * 0.9) * hot(f) * run_(f) * during(f, land, 150), step=2) if t.enters else None

    # ---- the stand: a block of bronze and four legs, up out of the floor before the wheel comes
    st = t.layer("stand", whole_, pivot=(256, 486), s=B(lambda f: (100 * keyed((0, 0.3, "out"), (10, 1.04), (16, 1), (END, 1))(f), 100 * keyed((0, 0.0, "out"), (12, 1), (land, 1, "out"), (land + 4, 0.86), (land + 12, 1.03), (land + 20, 1), (END, 1))(f)), 2) if t.enters else (100, 100))
    e, pv = 26, (256, 470)
    solid3(st, box(-138, -10, -e - 26, 138, 10, e + 26), s.view(pv[1]), BRONZE, w=15, edge=3, step=step, gain=1.3, level=0.17, gloss_=0.35)
    for z in (-D + 4, D - 10):
        for sd in (-1, 1):
            leg = Morph(lambda f, sd=sd, z=z: spline(s.xyz(f, sd * 66, 396, z), s.xyz(f, sd * 88, 432, z), s.xyz(f, sd * 108, 462, z), closed=False), step)
            st.stroke(leg, BRONZE.dark, 32)
            st.stroke(leg, lin((136, 240), (376, 474), *(BRONZE.side if z < 0 else BRONZE.fill)), 18)
            if z > 0:
                st.stroke(leg.move(-4, -2), BRONZE.hi, 3.6, o=70)

    # ---- the wheel is a drum: a back with spokes, treads across, and the near ring. It falls into the stand.
    size_ = come(t, (0, 0.0, "out"), (land - 8, 0.80, "in"), (land, 1), (END, 1))
    drum = t.null("drum", whole_, pivot=c, d=B(lambda f: (0, come(t, (0, -40, "out"), (10, -58, "in"), (land, 4), (land + 6, -5), (land + 13, 0), (END, 0))(f)), 2), s=B(lambda f: (100 * size_(f),) * 2, 2)) if t.enters else None
    turns = B(way, 3 if t.enters else 30)
    ring_ = ell(*c, R)

    def spokes(r0, r1, n, a0=0.0):
        return [poly((c[0] + r0 * cos(360 * i / n + a0), c[1] + r0 * sin(360 * i / n + a0)), (c[0] + r1 * cos(360 * i / n + a0), c[1] + r1 * sin(360 * i / n + a0)), closed=False) for i in range(n)]
    zs = [lerp(-D, D, q / 14) for q in range(15)]
    boards = spokes(R - 7, R + 7, 24, 7.5)
    l = t.layer("back", drum)
    for z in zs[::3]:
        on_plane(l, yaw, c, z, step).stroke(ring_, BRONZE.dark, 34)
    g = on_plane(l, yaw, c, -D, step)
    g.fill(ell(*c, R - 6), rad(c, R, (0, "#4a3a6a"), (0.8, "#2a2144"), (1, "#1a142c")), o=62)
    w = g.group(pivot=c, r=turns)
    w.stroke(spokes(26, R - 8, 12), BRONZE.dark, 9, o=80)
    w.stroke(spokes(26, R - 8, 12), "#d58c57", 3.6, o=75)
    back_turn = B(lambda f: -way(f), 3 if t.enters else 30)
    for i in range(4):
        # A stone at every quarter; the light on it stays where it is.
        q = (c[0] + (R - 38) * cos(90 * i), c[1] + (R - 38) * sin(90 * i))
        jewel(w.group(pivot=q, r=back_turn), *q, 12, "#21c4ea", BRONZE)
    # The hands of the clock on the back: the long one goes round once in the loop, faster while it runs.
    minute = runs(lambda f: 360 / END + 1.1 * (speed(f) - slow_))
    for long, wd, r in ((66, 15, -34), (104, 11, B(lambda f: 4 + minute(f), 3 if t.enters else 30))):
        h = on_plane(l, yaw, c, -D + 8, step).group(pivot=c, r=r)
        q = poly((c[0], c[1] + 16), (c[0], c[1] - long), closed=False)
        h.stroke(q, GOLD.dark, wd + 9)
        h.stroke(q, lin((c[0] - 4, c[1] - long), (c[0] + 4, c[1]), "#fffbd1", "#ffd23f", "#f09a12"), wd)
    jewel(on_plane(l, yaw, c, -D + 12, step), *c, 15, "#ff4d62", BRONZE)

    def tread(l, z):
        q = on_plane(l, yaw, c, z, step)
        q.stroke(ring_, lin((70, 50), (440, 420), "#a5582c", "#7d3a1a", "#a5582c", "#6b2f15"), 20)
        q.group(pivot=c, r=turns).stroke(boards, "#c9814c", 6)
    for z in zs[:7]:
        tread(l, z)

    # ---- the squirrel: `walk` takes it round with the wheel, `run` bounds on the spot
    fur, cream = enamel("#e2701f"), "#ffe9cc"
    # One still layer with the opening of the wheel for its mask: whatever swings out of it is behind the rim.
    size, low = 0.86, c[1] + deck
    sq = t.layer("squirrel", drum, ip=2 if t.enters else 0).clip(ell(*c, R - 4))
    root = sq.group(pivot=c, r=B(walk, 2 if t.enters else 10)).group(pivot=(256, low), s=(100 * size, 100 * size))
    wide_deck = deck / size
    P = (256, low)

    def floor(x):
        return low - wide_deck + math.sqrt(wide_deck ** 2 - (x - c[0]) ** 2)
    hop_ = (lambda f: -34 * math.sin(math.pi * clamp((f - back_ + 3) / 15)) if t.enters and back_ - 3 < f < back_ + 12 else 0.0)

    @once
    def body_(f):
        """(dx, dy, degrees, squash) of the body."""
        a, h = stride(f), 0.36 + 0.64 * hot(f)
        slip = during(f, trip - 5, trip + 8, 5) if t.enters else 0.0
        bump = 0.13 * settle(f, back_ + 12, 1, 18, 0.1) * calm(f) if t.enters else 0.0
        return (run_(f) * 3 * h * math.sin(a), run_(f) * (-11 * h * (0.5 + 0.5 * math.cos(2 * a + 0.5)) - 3) + 9 * flat(f) + hop_(f),
                run_(f) * (-3 + 6 * h * math.sin(a + 0.5)) + 9 * slip - 2 * flat(f), 0.055 * h * math.cos(a) * run_(f) + 0.17 * flat(f) + bump)

    def on(f, x, y):
        dx, dy, r, q = body_(f)
        x, y = (x - P[0]) * (1 + q), (y - P[1]) / (1 + q)
        k, s_ = math.cos(math.radians(r)), math.sin(math.radians(r))
        return P[0] + x * k - y * s_ + dx, P[1] + x * s_ + y * k + dy
    behind = root.group()
    run = posed(root, P, d=lambda f: body_(f)[:2], r=lambda f: body_(f)[2], squash=lambda f: body_(f)[3], step=pace)
    before = root.group()

    def legs(l, pairs, back):
        for x, y, ph, reach, off, splay, side, w in pairs:
            def foot(f, ph=ph, reach=reach, off=off, splay=splay, x=x):
                a = stride(f, ph)
                fx = lerp(x + off + reach * (0.62 + 0.38 * hot(f)) * math.cos(a), splay, flat(f))
                up = (14 + 12 * hot(f)) * max(0.0, -math.sin(a)) * run_(f) - 0.8 * hop_(f)
                return fx, floor(fx) - 9 - up

            def at(f, x=x, y=y, side=side, foot=foot):
                h, e = on(f, x, y), foot(f)
                k = bend_leg(h, e, 34, 38, side)
                return (whole if t.enters and f < back_ + 30 else lambda p: p)(spline(h, k, e, closed=False, k=0.38))
            m = Morph(once(at), pace)
            tint = mix(fur.fill[2], fur.dark, 0.35) if back else fur.fill[1]
            l.stroke(m, fur.dark, w + 14)
            l.stroke(m, tint, w)
            paw = l.group(d=B(lambda f, foot=foot: foot(f), pace), r=B(lambda f, ph=ph, foot=foot: -math.degrees(math.asin(clamp((foot(f)[0] - c[0]) / wide_deck, -0.95, 0.95))) + 26 * max(0.0, -math.sin(stride(f, ph))) * run_(f), pace))
            q = rrect(-13, -9, 33, 17, 8.5)
            paw.stroke(q, fur.dark, 13)
            paw.fill(q, mix(cream, fur.dark, 0.4) if back else cream)
    legs(behind, ((226, 338, 0.62, 44, 2, 142, -1, 19), (312, 332, 0.12, 42, 10, 366, 1, 16)), True)
    # The tail trails: every bound goes down it like a wave.
    breeze = t.live(sway(5, 1, 0.4))
    if t.enters:
        bush = (lambda f: 8 * math.sin(stride(f) - 1.4) * (0.4 + 0.6 * hot(f)) * run_(f) + 24 * during(f, trip, trip + 20, 9) + 13 * math.sin(f * 0.22) * flat(f) - 16 * settle(f, back_ + 6, 1, 26, 0.07) * calm(f) + breeze(f))
    else:
        bush = (lambda f: 3.2 * math.sin(stride(f) - 1.4) + breeze(f))
    g = run.group(pivot=(200, 338), r=B(bush, pace))

    def plume(f):
        w = bush(max(0.0, f - 5) if t.enters else f - 5) * 0.9

        def curl(x, y):
            """The tip comes later than the root."""
            k = clamp((338 - y) / 200) ** 1.4 * math.radians(w)
            dx, dy = x - 196, y - 250
            return x + dx * (math.cos(k) - 1) - dy * math.sin(k), y + dx * math.sin(k) + dy * (math.cos(k) - 1)
        return spline((206, 350), (150, 344), (102, 290), (92, 214), (126, 150), (184, 136), (222, 170), (212, 214), (178, 218), (170, 244), (186, 288), (216, 318)).map(curl)
    part(g, Morph(once(plume), Pace((0, 4), (110, 6)) if t.enters else 9), fur, w=7, edge=8)
    for p in (spline((176, 326), (134, 268), (134, 206), closed=False), spline((150, 318), (116, 262), (118, 222), closed=False)):
        g.stroke(p, "#ffc48a", 8, o=65)
    b = run.group()
    part(b, spline((190, 330), (214, 288), (268, 272), (322, 286), (340, 322), (312, 358), (252, 372), (206, 362)), fur, w=7, edge=7)
    b.fill(spline((232, 352), (274, 336), (322, 324), (326, 344), (290, 362), (250, 368)), cream, o=95)
    glance = t.live(sway(3.5, 1, 0.1))
    if t.enters:
        nod = (lambda f: run_(f) * (5 * math.sin(stride(f) + 2.1) * (0.4 + 0.6 * hot(f)) + 5 * hot(f)) - 27 * flat(f) + 6 * math.sin(f * 0.24) * flat(f) + 11 * math.sin((f - back_) * 0.62) * during(f, back_ + 12, back_ + 34, 7) + glance(f))
        fold = (lambda f: -20 * hot(f) * run_(f) - 26 * flat(f) + 18 * settle(f, back_ + 8, 1, 16, 0.08) * calm(f))
    else:
        nod = (lambda f: 2 * math.sin(stride(f) + 2.1) + glance(f))
        fold = (lambda f: -15 * during(f, 66, 76, 4) - 9 * during(f, 80, 88, 3.5))
    h = run.group(pivot=(318, 290), r=B(nod, pace))
    for i, (x, y, a) in enumerate(((300, 214, -16), (340, 206, 8))):
        ear = Path([(x - 17, y + 24) * 3, (x, y - 34, x - 14, y - 14, x + 12, y - 14), (x + 17, y + 24) * 3]).rot(a, (x, y + 20))
        e = h.group(pivot=(x, y + 22), r=B(lambda f, i=i: fold(max(0, f - 2)) * (1 if t.enters or i else 0.4), 3))
        e.stroke(poly((x, y - 30), (x + 1, y - 46), closed=False).rot(a, (x, y + 20)), fur.dark, 9)
        part(e, ear, fur, w=5, edge=4)
    part(h, spline((280, 262), (294, 220), (338, 208), (376, 228), (394, 258), (412, 278), (392, 300), (346, 310), (300, 300)), fur, w=7, edge=7)
    # What is on the head goes over it as it looks a little to us and away.
    seen_ = t.live(sway(4.5, 1, 0.8))
    f_ = h.group(d=B(lambda f: (seen_(f), 0.15 * seen_(f)), 10))
    f_.fill(spline((352, 276), (384, 262), (406, 278), (390, 296), (354, 302), (336, 290)), cream)
    h.fill(ell(408, 272, 11, 9), "#3a1408")
    h.fill(ell(405, 269, 3.4), "#ffffff", o=85)
    if t.enters:
        dizzy = (lambda f: trip + 5 <= f < back_ + 20)
        seeing = f_.group(o=B(lambda f: 0 if dizzy(f) else 100, 1))
        wide = keyed((0, 1.1), (land + 8, 1), (trip - 6, 1.12), (trip, 1.45), (back_ + 24, 1.0), (back_ + 30, 1), (back_ + 33, 0.05), (back_ + 36, 0.05), (back_ + 40, 1), (END, 1))
        gaze(seeing, 350, 250, 17, fur.dark, wide, B(lambda f: (2.5 * hot(f), 2 * hot(f) * (f < back_)), 4))
        swirl = f_.group(o=B(lambda f: 100 if dizzy(f) else 0, 1))
        swirl.fill(ell(350, 250, 22, 23), "#1d1426")
        swirl.fill(ell(350, 250, 17.5, 18.5), "#ffffff")
        swirl.group(pivot=(350, 250), r=B(lambda f: 11 * (f - trip), 3)).stroke(
            spline(*[(350 + (1 + 14 * i / 14) * math.cos(TAU * 2.1 * i / 14), 250 + (1 + 14 * i / 14) * math.sin(TAU * 2.1 * i / 14)) for i in range(15)], closed=False), "#1d1426", 4.6)
    else:
        gaze(f_, 350, 250, 17, fur.dark, lambda f: 1 - 0.93 * max(during(f, 40, 51, 4), during(f, 138, 149, 4)), B(lambda f: (-3 * during(f, 84, 130, 8), -2 * during(f, 84, 130, 8)), 4))
    f_.fill(ell(326, 282, 13, 8), "#ff9d78", o=75)
    pant = (lambda f: t.enters and land <= f < back_ + 34)
    f_.group(o=B(lambda f: 0 if pant(f) else 100, 1) if t.enters else 100).stroke(spline((374, 290), (385, 294), (395, 288), closed=False), fur.dark, 5)
    if t.enters:
        puff = f_.group(pivot=(384, 290), o=B(lambda f: 100 if pant(f) else 0, 1), s=B(lambda f: (100, 88 + 22 * math.sin(f * 0.42)), 3))
        tongue = puff.group(pivot=(388, 300), r=B(lambda f: 20 * math.sin(f * 0.3) * flat(f) - 14 * flat(f), 3), o=B(lambda f: 100 if dizzy(f) else 0, 1))
        tongue.stroke(spline((380, 298), (394, 298), (397, 318), (386, 324), (379, 314)), "#8a1f3d", 6)
        tongue.fill(spline((380, 298), (394, 298), (397, 318), (386, 324), (379, 314)), "#ff7d9b")
        puff.fill(spline((369, 287, 0), (384, 291), (398, 284, 0), (394, 303), (378, 304)), "#5a1420")
        puff.stroke(spline((369, 287, 0), (384, 291), (398, 284, 0), (394, 303), (378, 304)), fur.dark, 4.5)
    legs(before, ((226, 342, 0.5, 44, -6, 160, -1, 21), (316, 338, 0.0, 42, 14, 346, 1, 17)), False)
    # The haunch lies over the leg it drives.
    haunch = before.group(d=B(lambda f: on(f, 224, 334), pace), r=B(lambda f: body_(f)[2] - 32 + 10 * math.cos(stride(f, 0.5)) * run_(f), pace))
    part(haunch, ell(0, 0, 40, 30), fur, w=5, edge=5, skirt=13, fill=[fur.fill[0], mix(fur.fill[0], fur.fill[1], 0.6), fur.fill[1]])

    # ---- the near half of the treads and the near ring, over whatever is inside
    l = t.layer("ring", drum)
    for z in zs[7:14]:
        tread(l, z)
    q = on_plane(l, yaw, c, D, step)
    for w, paint in ((33, BRONZE.dark), (20, lin((70, 50), (440, 420), *BRONZE.fill))):
        q.stroke(ring_, paint, w)
    q.stroke(ell(*c, R + 5), lin((70, 50), (330, 330), (0, BRONZE.hi, 1), (0.6, BRONZE.hi, 0.1), (1, BRONZE.hi, 0)), 4)
    q.group(pivot=c, r=turns).stroke(spokes(R - 7, R + 7, 12), BRONZE.dark, 6, o=80)
    if t.enters:
        # Little stars go round its head until it comes to.
        a0, z0 = back_ - 2, back_ + 32
        for i in range(3):
            a = (lambda f, i=i: f * 0.21 + TAU * i / 3)
            l = t.layer("dizzy", whole_, pivot=(0, 0), ip=a0, op=z0, d=B(lambda f, a=a: (326 + 60 * math.cos(a(f)), 192 + 15 * math.sin(a(f))), 3, a0, z0),
                        s=B(lambda f, a=a: (100 * (0.85 + 0.25 * math.sin(a(f))) * smooth((f - a0) / 7) * (1 - smooth((f - z0 + 9) / 9)),) * 2, 3, a0, z0), r=B(lambda f: 4 * f, 6, a0, z0))
            stars(14)(l, 2)
        for i, t0 in enumerate((land + 4, land + 11)):
            mote(t, [(322 - 6 * i, 190), (282 - 8 * i, 160), (246 - 10 * i, 156), (214 - 12 * i, 180)], t0, t0 + 22, parent=whole_, shape=lambda g: drop(g, 1.0))
        spark(t, 398, 110, 142, 38, dur=34)
    else:
        spark(t, 122, 104, 24, 38, dur=36)
        spark(t, 398, 110, 112, 36, dur=36)


def stripes(gone, y0=20, y1=492, n=13, tilt=16):
    """A mask of level bands on one comb: gone(f, i) is how much of the i-th from the bottom has faded, 0 to 1."""
    h = (y1 - y0) / n

    def at(f):
        out = [(-70, y0 - 30)]
        for j in range(n):
            q = 1 - clamp(gone(f, n - 1 - j))
            mid, half = y0 + h * (j + 0.5), h / 2 * q + (1.2 if q > 0.98 else 0.0)
            up, down = (60 if j == 0 and q > 0.98 else 0), (40 if j == n - 1 and q > 0.98 else 0)
            out += [(-40, mid - half - up), (552, mid - half - up - tilt), (552, mid + half - tilt + down), (-40, mid + half + down)]
        out.append((-70, y1 + 20))
        return whole(poly(*out))
    return at


def fluff(g, path, mat, amp, step, w=7, edge=8, skirt=15, seed=1, m=3):
    """A part in fur: while amp(f) is above 0 its hair stands on end."""
    sleek = g.group(o=B(lambda f: 0 if amp(f) > 0.6 else 100, 1))
    part(sleek, path, mat, w=w, edge=edge, skirt=skirt)
    wild = g.group(o=B(lambda f: 100 if amp(f) > 0.6 else 0, 1))
    hair = Morph(once(lambda f: whole(bristle(path, amp(f), m, seed))), step)
    wild.stroke(hair, mat.dark, skirt + 2)
    wild.fill(hair, lin(*diag(path.bbox(), 58), *mat.fill))
    wild.stroke(path.inset(w), lin(*diag(path.bbox(), 58), (0, mat.hi, 0.8), (0.3, mat.hi, 0.6), (0.62, mat.hi, 0)), edge * 0.8)


@trophy("friday_13", fit=(0.955, (256, 488)))
def black_cat(t):
    """It grins and fades from the tail up, till eyes, grin and the 13 hang alone; a bat startles it back, all bristles."""
    fur = Mat(["#120d1c", "#2a2140", "#120d1c"], ["#6a5f8c", "#453c63", "#2c2545"], "#b9aee6", "#0f0a18")
    fade, poof = 25, 100
    pace = Pace((0, 20), (poof - 1, 1), (poof, 3), (poof + 39, 20))
    shown = (lambda f: not fade + 34 <= f < poof + 1)
    gone = (lambda f, i: smooth((f - fade - 2.1 * i) / 11) if f < poof else 0.0 if f >= poof + 2 else 1 - (f - poof + 1) / 3)
    air = (lambda f: smooth((f - fade - 26) / 14) * (1 - smooth((f - poof + 3) / 4)))
    hair = keyed((0, 0), (poof - 1, 0), (poof, 20), (poof + 5, 27), (poof + 17, 22), (poof + 27, 7), (poof + 37, 0), (END, 0))
    fright = (lambda f: 0.0 if f < poof else hair(f) / 27)
    shiver = (lambda f: math.sin(f * 0.72) * fright(f) * smooth((f - poof) / 5))
    jump = keyed((0, 0), (poof - 1, 0), (poof, -4, "out"), (poof + 9, -24), (poof + 13, -23, "in"), (poof + 21, 0), (END, 0))
    squash = keyed((0, 0), (8, 0), (17, 0.035), (28, 0), (poof - 1, 0), (poof, 0.12, "out"), (poof + 6, -0.07), (poof + 18, -0.03), (poof + 24, 0.13), (poof + 34, -0.04), (poof + 46, 0), (END, 0))
    breath = (lambda f: 0.012 * math.sin(TAU * 2 * f / END))

    # ---- the bat that flies through the place where the cat was
    way = keyed((0, 0), (58, 0), (poof - 2, 1, "out"), (poof + 40, 2), (END - 8, 3), (END, 3))
    route = ((92, 96), (436, 262), (66, 236), (92, 96))

    def bat_at(f):
        q = way(f)
        i = min(int(q), 2)
        u, a, b = q - i, route[i], route[i + 1]
        dip = (96, -30, 0)[i] * math.sin(math.pi * u)
        return lerp(a[0], b[0], u) + 8 * math.sin(TAU * f / END), lerp(a[1], b[1], u) + dip + 12 * math.sin(TAU * 2 * f / END + 1) - 12 * math.sin(1)
    ground(t, y=484, r=170)
    back = t.layer("halo", pivot=(256, 250), s=B(lambda f: (100 + 4 * math.sin(TAU * 2 * f / END),) * 2, 6))
    glow(back, (256, 236), 236, "#9a6bff", 0.5)

    def bat(at, size, tilt, beats, ph):
        l = t.layer("bat", pivot=(0, 0), d=B(at, 3), r=B(tilt, 4), s=(100 * size, 100 * size))
        wing = svg("M0 0 Q15 -20 40 -16 Q31 -3 39 9 Q28 5 20 17 Q10 10 0 16 Z")[0]
        for s in (-1, 1):
            g = l.group(r=B(lambda f, s=s: s * (30 * math.sin(TAU * (beats * f / END + ph))), 2))
            p = wing.scale(s, 1, (0, 0))
            g.stroke(p, "#3a2374", 8)
            g.fill(p, lin((0, -20), (0, 16), "#c3a1ff", "#8a5cf0"))
        l.stroke(ell(0, 6, 10, 14), "#3a2374", 8)
        l.fill(ell(0, 6, 10, 14), "#6a45bd")
        for s in (-1, 1):
            l.fill(poly((s * 9, -4), (s * 7, -15), (s * 1, -6)), "#6a45bd")
            l.fill(ell(s * 4, 3, 2.8), "#ffd579")
    # The other one keeps its distance.
    bat(lambda f: (430 + 9 * math.sin(TAU * f / END), 150 + 24 * math.sin(TAU * 2 * f / END + 1) - 24 * math.sin(1) - 46 * during(f, poof, poof + 60, 20)), 0.92, lambda f: 16 + 8 * math.sin(TAU * f / END), 11, 0.2)

    brick = enamel("#9f4b51")
    w = t.layer("wall")
    wall = rrect(76, 372, 360, 108, 12)
    w.stroke(wall, brick.dark, 16)
    w.fill(wall, "#6e2f2a")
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
    part(w, rrect(62, 354, 388, 26, 10), enamel("#8d8a9c"), w=6, edge=4, ang=80)
    bat(bat_at, 1.2, lambda f: 14 * math.sin(TAU * 2 * f / END) - 20 * during(f, 60, poof, 14), 14, 0.0)

    # ---- the puff it comes back in: a cloud bursts open in front and rolls away behind the cat
    def puffs(name, n, r0, r1, wide_, high, born, life, open_, seed, part_=0.0):
        rnd = random.Random(seed)
        cloud = t.layer(name, ip=born, op=born + life)
        skirts, faces = cloud.group(), cloud.group()
        for i in range(n):
            a, k = TAU * i / n + rnd.uniform(-0.12, 0.12), rnd.uniform(0.8, 1.05) if i % 3 else rnd.uniform(0.25, 0.5)
            r = rnd.uniform(r0, r1)

            def at(f, a=a, k=k):
                q = clamp((f - born) / life)
                go = 1 - (1 - q) ** (3.2 if part_ else 2.2)
                go, away = lerp(0.25, 1, go), part_ * clamp((q - 0.4) / 0.6) ** 1.5
                return 256 + math.cos(a) * k * wide_ * (go + away), 226 + math.sin(a) * k * high * (go + 0.45 * away) - 20 * q * q

            def size(f, k=k):
                q = clamp((f - born) / life)
                return (100 * smooth((q + 0.06) / open_) * (1 - smooth((q - 0.34 - 0.2 * k) / 0.42)),) * 2
            place = dict(d=B(at, 2, born, born + life), s=B(size, 2, born, born + life))
            skirts.group(**place).stroke(ell(0, 0, r), "#4a35a0", 15)
            faces.group(**place).fill(ell(0, 0, r), rad((-r * 0.25, -r * 0.45), r * 1.5, "#fbf7ff", "#cdb6ff", "#8f6aee"))
    puffs("puff behind", 15, 50, 66, 150, 168, poof - 2, 34, 0.2, 3)
    burst(t, None, (256, 230), 12, poof + 1, stars(15, Mat(["#5a2f00"] * 3, ["#fff6c8", "#ffe26b", "#ffb52e"], "#ffffff", "#a85204")), power=226, up=0.8, spread_=350, dur=42, fall=0.3, seed=13, stagger=0.3)

    # ---- the cat; everything of it but the eyes, the grin and the medal is behind the comb
    def rigged(layer):
        return posed(layer, (256, 356), d=lambda f: (1.8 * shiver(f), jump(f)), squash=lambda f: squash(f) + breath(f), step=Pace((0, 4), (poof - 2, 2), (poof + 46, 4)))
    tilt = keyed((0, 0), (8, 0), (20, 7), (34, 5), (58, 0), (poof - 26, -5), (poof - 6, 3), (poof, 0), (poof + 44, 0), (150, -7), (166, -6), (END, 0))

    def skull(g):
        return g.group(pivot=(256, 214), r=B(tilt, 3), d=B(lambda f: (7 * math.sin(f * 0.11) * air(f), 10 * air(f) + 5 * math.sin(f * 0.16) * air(f)), 3))
    l = t.layer("cat").clip(Morph(once(stripes(gone)), Pace((0, 6), (fade - 1, 2), (poof - 1, 1), (poof + 3, 6))))
    cat = rigged(l)

    def tail(f):
        s, s2, up = math.sin(TAU * 2 * f / END), math.sin(TAU * 2 * f / END - 0.9), fright(f)
        flick = 26 * during(f, 12, 30, 8)
        a = ((330, 346), (392, 342), (412, 386), (398 + 16 * s + flick, 436), (430 + 34 * s2 + flick, 466))
        b = ((322, 340), (380, 338), (408, 292), (406, 232), (428, 176))        # straight up, like a bottle brush
        return [(lerp(p[0], q[0], up), lerp(p[1], q[1], up)) for p, q in zip(a, b)]
    calm_ = cat.group(o=B(lambda f: 0 if hair(f) > 0.6 else 100, 1))
    rope = Morph(once(lambda f: spline(*tail(f), closed=False)), 5)
    for q, paint, wd in ((rope, fur.dark, 41), (rope, lin((330, 330), (440, 470), "#6a5f8c", "#453c63", "#2c2545"), 26), (rope.move(-5, -4), "#b9aee6", 5)):
        calm_.stroke(q, paint, wd, o=60 if wd == 5 else 100)
    # On end it is as thick as a bottle brush.
    wild = cat.group(o=B(lambda f: 100 if hair(f) > 0.6 else 0, 1))
    brush = Morph(once(lambda f: whole(bristle(tube(tail(f), lambda u: 13 + 12 * fright(f) * math.sin(math.pi * min(1, 0.1 + 0.95 * u)) ** 0.8, 11, ends=(0.6, 1.1)), hair(f) * 0.42, 2, 5))), pace)
    wild.stroke(brush, fur.dark, 16)
    wild.fill(brush, lin((372, 260), (446, 290), "#7a6e9e", "#4d4370", "#2c2545"))
    wild.stroke(Morph(lambda f: spline(*[(x - 11 * fright(f) - 4, y - 3) for x, y in tail(f)[1:]], closed=False), pace), "#b9aee6", 6, o=60)
    bd = spline((256, 176), (316, 206), (348, 280), (352, 338), (330, 358, 0), (182, 358, 0), (160, 338), (164, 280), (196, 206))
    fluff(cat, bd, fur, hair, pace, seed=3)
    cat.fill(spline((256, 214), (284, 240), (282, 300), (256, 330), (230, 300), (228, 240)), "#7d72a3", o=45)
    for s in (-1, 1):
        fluff(cat, spline((256 + s * 66, 284), (256 + s * 98, 308), (256 + s * 96, 348), (256 + s * 70, 358), (256 + s * 42, 352), (256 + s * 46, 312)), fur, lambda f: hair(f) * 0.6, pace, w=6, edge=6, seed=4 + s, m=2)
    for s in (-1, 1):
        part(cat, rrect(256 + s * 23 - 20, 262, 40, 100, 20), fur, w=6, edge=5)
        for dx in (-7, 7):
            cat.stroke(poly((256 + s * 23 + dx, 346), (256 + s * 23 + dx, 356), closed=False), fur.dark, 4.5)
    h = skull(cat)
    for s in (-1, 1):
        # The ears listen on their own, and lie back in fright.
        turn = B(lambda f, s=s: s * (24 * fright(f) + 11 * ring(f, 6 if s > 0 else 142, 1, 11, 0.12) * clamp((END - f) / 10)), 2)
        g = h.group(pivot=(256 + s * 62, 110), r=turn)
        part(g, Path([(256 + s * 92, 128) * 3, (256 + s * 90, 34, 256 + s * 98, 70, 256 + s * 70, 44), (256 + s * 24, 88) * 3]), fur, w=6, edge=6)
        g.fill(Path([(256 + s * 80, 108) * 3, (256 + s * 82, 56, 256 + s * 86, 76, 256 + s * 68, 64), (256 + s * 42, 92) * 3]), lin((256, 50), (256, 110), "#ff9fc4", "#b0567f"))
    fluff(h, spline((256, 76), (322, 88), (360, 136), (350, 192), (306, 228), (256, 236), (206, 228), (162, 192), (152, 136), (190, 88)), fur, lambda f: hair(f) * 0.9, pace, seed=8)
    h.fill(spark_path(16, 0.35).move(256, 96), "#ffce78")
    for s in (-1, 1):
        g = h.group(pivot=(256 + s * 62, 196), r=B(lambda f, s=s: -s * (3 * math.sin(TAU * 3 * f / END) + 15 * fright(f)), 3))
        for k in (-1, 0, 1):
            g.stroke(spline((256 + s * 62, 196 + k * 4), (256 + s * 100, 194 + k * 12), (256 + s * 132, 196 + k * 22), closed=False), "#e9e2ff", 3.6, o=80)
    h.fill(spline((256, 178), (290, 186), (288, 210), (256, 220), (224, 210), (222, 186)), "#8b80b4", o=55)
    band = join(arc(256, 216, 74, 26, 160, 20, 6), arc(256, 232, 74, 26, 20, 160, 6))
    part(cat, band, enamel("#e0222f"), w=5, edge=3, ang=20)

    # ---- what stays in the air
    tag = rigged(t.layer("tag")).group(pivot=(256, 250), r=B(lambda f: 9 * math.sin(TAU * 2 * f / END) + 15 * math.sin(f * 0.17) * air(f) + 26 * settle(f, poof + 2, 1, 20, 0.06) * calm(f), 3),
                                      d=B(lambda f: (0, 6 * air(f) + 4 * math.sin(f * 0.14) * air(f)), 3))
    part(tag, ell(256, 284, 33), GOLD, w=6, edge=4)
    tag.fill(text("13", FONT, 36, 255, 284, -2), GOLD.dark)
    tag.stroke(ell(256, 250, 8), GOLD.dark, 8)
    tag.stroke(ell(256, 250, 8), GOLD.fill[1], 3)
    face = skull(rigged(t.layer("face")))
    follow = (lambda f: during(f, 62, poof, 8))

    def look(f):
        b = bat_at(f)
        sly = keyed((0, 0), (8, 0), (14, -8), (24, -8), (31, 8), (50, 8), (60, 0), (122, 0), (136, 6), (152, 6), (162, 0), (END, 0))
        return sly(f) + follow(f) * clamp((b[0] - 256) / 16, -9, 9), follow(f) * clamp((b[1] - 150) / 16, -6, 7)
    wide = keyed((0, 1), (poof - 16, 1), (poof - 6, 1.12), (poof, 1.34), (poof + 20, 1.22), (poof + 34, 1), (END, 1))
    pupil = keyed((0, 1), (24, 1), (60, 1.5), (poof - 14, 1.6), (poof - 6, 0.45), (poof, 0.38), (poof + 24, 0.5), (poof + 42, 1), (END, 1))
    shut = (lambda f, s: max(during(f, a, b, 4) for a, b in (((72, 84),) if s > 0 else ()) + ((160, 171),)))
    for s in (-1, 1):
        x, y, r = 256 + s * 45, 148, 28
        glow(face.group(o=B(lambda f: 100 * air(f), 3)), (x, y), 58, "#ffd02e", 0.55)
        up = (lambda f, s=s: wide(f) * (1 - shut(f, s)))
        e = face.group(o=B(lambda f, up=up: 100 if up(f) > 0.2 else 0, 1)).group(pivot=(x, y), s=lids(up))
        e.fill(ell(x, y, r * 1.18, r * 1.22), "#0f0a18")
        e.fill(ell(x, y, r, r * 1.04), rad((x - r * 0.2, y - r * 0.3), r * 1.5, (0, "#fff08a"), (0.5, "#ffd02e"), (1, "#e08a10")))
        q = e.group(pivot=(x, y), d=B(look, 2))
        q.group(pivot=(x, y), s=B(lambda f: (100 * pupil(f), 100), 3)).fill(ell(x, y, r * 0.27, r * 0.74), "#14101c")
        q.fill(ell(x - r * 0.32, y - r * 0.36, r * 0.32), "#ffffff")
        q.fill(ell(x + r * 0.34, y + r * 0.38, r * 0.16), "#ffffff", o=80)
        for ghost in (True, False):
            face.group(o=B(lambda f, up=up, ghost=ghost: 100 if up(f) <= 0.2 and (air(f) > 0.3) == ghost else 0, 1)).stroke(
                arc(x, y - 6, 27, 16, 18, 162, 4), "#ffd02e" if ghost else "#120d1c", 8)
        # Half shut while it plots.
        lid(face, x, y, r * 1.2, lambda f, s=s: 0.40 * during(f, 8, fade + 24, 7) + 0.34 * during(f, 128, 158, 8), "#4e4470", "#120d1c", tilt=s * 9)
    # The nose goes with the head, the mouth does not: it spreads into the grin.
    nose = skull(rigged(t.layer("nose", ip=0, op=fade + 30)))
    nose2 = skull(rigged(t.layer("nose", ip=poof + 1, op=END)))
    for g in (nose, nose2):
        g.fill(Path([(246, 180, 246, 176, 250, 188), (256, 192, 252, 191, 260, 191), (266, 180, 262, 188, 266, 176)]), "#ff9fc4")
    grin = keyed((0, 0), (10, 0), (24, 0.9), (44, 1.04), (poof - 10, 1.04), (poof - 3, 0.3), (poof - 1, 0.2), (poof, 0), (END, 0))
    small = face.group(o=B(lambda f: 0 if grin(f) > 0.04 or poof - 2 <= f < poof + 30 else 100, 1))
    for s in (-1, 1):
        small.stroke(spline((256, 193), (256 + s * 8, 206), (256 + s * 22, 204), closed=False), "#120d1c", 5.5)
    oh = face.group(o=B(lambda f: 100 if poof - 2 <= f < poof + 30 else 0, 1), pivot=(256, 204), s=B(lambda f: (100, 100 + 14 * math.sin(f * 0.72)), 2))
    oh.fill(spline((238, 197), (256, 192), (274, 197), (270, 212), (256, 218), (242, 212)), "#4a1030")
    oh.stroke(spline((238, 197), (256, 192), (274, 197), (270, 212), (256, 218), (242, 212)), "#120d1c", 5)

    def smile(f, u, v):
        """A point of the grin: u from corner to corner (-1, 1), v from its upper edge to its lower one."""
        g = grin(f)
        return 256 + u * lerp(20, 60, g), 198 - 12 * g + (1 - u * u) * lerp(4, lerp(14, 40, v), g) + (0.6 + 2.4 * g) * v
    teeth = face.group(o=B(lambda f: 100 if grin(f) > 0.04 else 0, 1), pivot=(256, 200), s=B(lambda f: (100 + 7 * math.sin(f * 0.2) * air(f), 100 + 12 * math.sin(f * 0.2) * air(f)), 4))
    us = [i / 4 - 1 for i in range(9)]
    gap = Pace((0, 10), (10, 2), (26, 5), (44, 20), (poof - 10, 2), (poof, 20))
    jaw = Morph(once(lambda f: join(spline(*[smile(f, u, 0) for u in us], closed=False), spline(*[smile(f, u, 1) for u in reversed(us)], closed=False))), gap)
    teeth.stroke(jaw, "#120d1c", 13)
    teeth.fill(jaw, lin((256, 186), (256, 230), "#ffffff", "#f3ecff", "#c9b8ee"))
    for u in (-0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75):
        teeth.stroke(Morph(lambda f, u=u: spline(smile(f, u, 0.04), smile(f, u * 0.97, 0.96), closed=False), gap), "#4b3a78", 3.4)
    teeth.stroke(Morph(lambda f: spline(*[smile(f, u * 0.95, 0.5) for u in us], closed=False), gap), "#4b3a78", 3.4)

    puffs("puff before", 13, 54, 72, 104, 128, poof - 5, 13, 0.42, 5, 1.3)
    spark(t, 196, 96, 140, 34, tint="#c9b4ff", dur=36)
    spark(t, 280, 270, 0, 34, dur=24)


@trophy("leap_day", fit=(1.0, (256, 492)))
def frog(t):
    """The frog takes a firefly with its tongue and turns a somersault, while the days race by to the 29th; its belly lights up."""
    ground(t, y=486, r=160)
    aim, shot, up, land = 30, 44, 64, 100
    away = (lambda f: clamp((f - up) / (land - up)))
    high = (lambda f: 4 * away(f) * (1 - away(f)))

    # ---- the firefly: it comes from afar, teases, and is taken
    tease = keyed((0, 0), (10, 0.5), (22, 1.45), (34, 2.6), (42, 3), (END, 3))
    route = ((420, 96), (330, 34), (446, 118), (428, 196))

    def fly_at(f):
        hum = (7 * math.sin(TAU * 9 * f / END), 9 * math.sin(TAU * 13 * f / END))
        if f >= 140:
            q = smooth((f - 140) / 39)
            return lerp(96, 420, q) + hum[0] * q, 150 - 54 * q - 78 * math.sin(math.pi * q) + hum[1] * q
        q = tease(f)
        i = min(int(q), 2)
        u, a, b = q - i, route[i], route[i + 1]
        still = 1 - 0.8 * smooth((f - 34) / 8)
        return lerp(a[0], b[0], u) + hum[0] * still, lerp(a[1], b[1], u) + hum[1] * still

    # ---- the calendar, with leaves that go over the rings
    press = (lambda f: 0.55 * during(f, 52, up + 3, 7) + settle(f, land, 1, 20, 0.085) * calm(f))
    dip = (lambda f: 11 * press(f))
    whole_ = t.null("calendar", pivot=(256, 480), s=B(lambda f: (100 + 4 * press(f), 100 - 5.5 * press(f)), 2),
                    r=B(lambda f: 1.6 * math.sin((f - land) * 0.5) * during(f, land, land + 26, 6), 3))
    red, paper = enamel("#e8313d"), Mat(["#5a6480", "#7f8aa8", "#5a6480"], ["#ffffff", "#f4f6fb", "#d3dae8"], "#ffffff", "#8592b3")
    hinge, far = 288, 760
    page = rrect(114, 280, 284, 192, 20)
    band = Path([(114, 332) * 3, (114, 300, 114, 300, 114, 289), (134, 280, 123, 280, 134, 280), (378, 280, 378, 280, 389, 280), (398, 300, 398, 289, 398, 300), (398, 332) * 3])

    def tilted(a):
        c_, s_ = math.cos(a), math.sin(a)

        def at(x, y):
            y = y - hinge
            z = y * s_
            k = far / (far - z)
            return 256 + (x - 256) * k, hinge + (y * c_ + 0.10 * z) * k
        return at
    days = {}
    for n in ("29", "28", "1"):
        got = text(n, FONT, 128, 254, 404, -6)
        days[n] = got if isinstance(got, (list, tuple)) else [got]

    def face_(l, n, at=None, step=2, t0=0, t1=END):
        """A leaf of the calendar; at(f): its angle over the rings, or None for one that lies."""
        def m(p):
            return p if at is None else Morph(lambda f, p=p: p.map(tilted(at(f))), step, t0, t1)
        l.stroke(m(page), paper.dark, 14)
        if n is None:
            # Its back lies in the shade.
            l.fill(m(page), lin((140, 100), (330, 480), "#c9d2ea", "#aab6d6", "#8d9ac0"))
            l.stroke(m(poly((136, 452), (376, 452), closed=False)), "#e6ebf7", 5)
            return
        l.fill(m(page), lin((140, 280), (330, 480), *paper.fill))
        l.fill(m(band), lin((114, 280), (398, 340), *red.fill))
        l.stroke(m(poly((114, 332), (398, 332), closed=False)), red.dark, 5)
        l.stroke(m(poly((132, 292), (380, 292), closed=False)), "#ffb3b0", 5, o=80)
        num_ = [m(p) for p in days[n]]
        special = n == "29"
        l.stroke(num_, "#7a0f1c" if special else "#5a6480", 14)
        l.fill(num_, lin((180, 350), (330, 456), *(("#ff6a68", "#ec2f3d", "#b0142a") if special else ("#a9b4cf", "#8995b6", "#6c789c"))))
        if special:
            for sgn in (-1, 1):
                for i in range(3):
                    l.fill(m(spark_path(12, 0.34).move(256 + sgn * 114, 374 + i * 30)), "#ec3f63" if i == 1 else "#fcb050")
    leaves = [(n, up + 1 + 9 * i) for i, n in enumerate(("29", "28", "1"))]
    dur = 18

    def angle(t0):
        ease = keyed((0, 0, "in"), (0.40, 90, "lin"), (1, 360, "out"))
        return lambda f: math.radians(ease(clamp((f - t0) / dur)))

    def when(t0, deg):
        return next(f for f in range(t0, t0 + dur + 1) if math.degrees(angle(t0)(f)) >= deg)
    for n, t0 in leaves:
        a, b = when(t0, 180), t0 + dur
        face_(t.layer("leaf far", whole_, ip=a, op=b), None, angle(t0), 1, a, b)
    back = t.layer("block", whole_)
    for k in (2, 1):
        q = rrect(120 + 6 * k, 292 + 8 * k, 272 - 12 * k, 188, 18)
        back.stroke(q, paper.dark, 14)
        back.fill(q, "#c3cbdc")
    face_(back, "29")
    for n, t0 in reversed(leaves):
        b = when(t0, 90)
        l = t.layer("leaf", whole_, ip=0 if t0 == leaves[0][1] else leaves[0][1], op=b)
        face_(l, n, angle(t0), 1, max(0, t0 - 1), b)
    for n, t0 in leaves:
        a, b = when(t0, 90), when(t0, 180)
        face_(t.layer("leaf up", whole_, ip=a, op=b), None, angle(t0), 1, a, b)
    rings = t.layer("rings", whole_)
    for x in (166, 256, 346):
        r_ = rrect(x - 8, 254, 16, 48, 8)
        rings.stroke(r_, SILVER.dark, 13)
        rings.fill(r_, lin((x - 8, 0), (x + 8, 0), *SILVER.fill[:6]))

    # ---- the frog. Its feet stand on the calendar; in the air it goes round about its middle
    green = enamel("#54bf3c")
    squash = keyed((0, 0), (12, -0.03), (24, 0.02), (shot - 6, 0.27), (shot - 1, 0.31, "out"), (shot + 3, 0.02), (shot + 8, 0.05), (shot + 12, 0.0), (up - 4, 0.36), (up, 0.30, "out"),
                   (up + 4, -0.14), (up + 11, 0), (land - 5, -0.12), (land, 0.05, "out"), (land + 4, 0.36), (land + 11, -0.08), (land + 18, 0.04), (land + 24, -0.07), (land + 32, 0.05), (land + 42, 0), (END, 0))
    wiggle = (lambda f: math.sin((f - aim) * 0.95) * during(f, aim, shot, 6))
    lean = (lambda f: 0.05 * wiggle(f) + 0.17 * during(f, shot - 1, shot + 9, 4) - 0.10 * during(f, shot + 6, shot + 18, 6) + 0.012 * math.sin(TAU * 2 * f / END))
    round_ = keyed((0, 0), (up + 4, 0, "go"), (land - 5, 352, "out"), (land, 360), (END, 360))
    small = (lambda f: 1 - 0.32 * smooth(high(f) * 1.75))
    lift = (lambda f: -80 * high(f))
    root = t.null("up", pivot=(256, 186), d=B(lambda f: (0, lift(f) + dip(f)), 2), r=B(round_, 2), s=B(lambda f: (100 * small(f),) * 2, 2))
    burst(t, None, (256, 214), 12, land + 2, stars(16), power=236, up=0.8, spread_=230, dur=46, fall=0.5, seed=29, stagger=0.2)
    fr = pose(t, "frog", root, (256, 270), lean=lean, squash=squash, step=2)
    kick = keyed((0, 0), (up - 1, 0, "out"), (up + 5, 1), (up + 11, 0.05), (land - 11, 0.05), (land - 5, 0.9, "in"), (land + 1, 0), (END, 0))
    air = (lambda f: min(kick(f), -lift(f) / 52))          # never through the page it stands on
    pace = Pace((0, 20), (up - 2, 2), (land + 6, 20))
    tuck = (lambda f: smooth(high(f) * 1.5 - 0.3) * (1 - kick(f)))
    for s in (-1, 1):
        # The hind legs: folded at rest and in the turn, long as it leaves and as it comes down.
        lg = t.layer("leg", fr)

        def leg(f, s=s):
            a, b = air(f), tuck(f)
            return spline((256 + s * 66, 218), (256 + s * lerp(lerp(140, 104, a), 102, b), lerp(lerp(200, 258, a), 206, b)), (256 + s * lerp(lerp(108, 92, a), 82, b), lerp(lerp(252, 316, a), 238, b)), closed=False)

        def foot(f, s=s):
            a, b = air(f), tuck(f)
            return 256 + s * lerp(lerp(122, 104, a), 84, b), lerp(lerp(262, 330, a), 252, b)
        m = Morph(leg, pace)
        lg.stroke(m, green.dark, 58)
        lg.stroke(m, lin((100, 180), (420, 280), *green.fill), 42)
        g = lg.group(d=B(foot, pace), r=B(lambda f, s=s: s * 34 * air(f), pace))
        toes = [ell(s * 14 + k * 17, abs(k) * 2, 12, 9) for k in (-1, 0, 1)]
        g.stroke(toes, green.dark, 12)
        for q in toes:
            g.fill(q, "#ffb52e")
    b = t.layer("body", fr)
    for s in (-1, 1):
        part(b, ell(256 + s * 57, 104, 44, 42), green, w=6, edge=6)
    bd = spline((256, 122), (338, 138), (366, 204), (330, 258), (256, 268), (182, 258), (146, 204), (174, 138))
    part(b, bd, green, w=7, edge=8)
    belly = spline((256, 190), (316, 200), (322, 238), (256, 260), (190, 238), (196, 200))
    b.fill(belly, lin((256, 180), (256, 260), "#fbffd6", "#d9f5a0", "#a9dc6a"))
    for x, y_, r in ((172, 200, 9), (342, 198, 8), (188, 156, 6), (326, 152, 7), (256, 134, 6)):
        b.fill(ell(x, y_, r, r * 0.8), "#2f8f2c", o=75)
    # The firefly goes on shining inside: in the cheeks, down the throat, in the belly.
    gulp = land + 14
    lit = (lambda f: smooth((f - gulp - 5) / 5) * (1 - smooth((f - gulp - 30) / 14)) * (0.80 + 0.20 * math.cos((f - gulp - 10) * 0.42)))
    warm = b.group(o=B(lambda f: 100 * lit(f), 2))
    warm.fill(belly, rad((256, 226), 62, "#ffffe6", "#fff27a", "#ffc928"))
    glow(warm, (256, 226), 120, "#ffe95a", 0.75)
    lump = b.group(d=B(lambda f: (0, 44 * smooth((f - gulp) / 8)), 1), o=B(lambda f: 100 * during(f, gulp - 1, gulp + 10, 3), 1))
    lump.fill(ell(256, 186, 24, 18), "#fff27a", o=90)
    glow(lump, (256, 186), 46, "#ffe95a", 0.8)
    for s in (-1, 1):
        # The arms: planted, thrown up in the air.
        def arm(f, s=s):
            a = air(f)
            return spline((256 + s * 58, 208), (256 + s * lerp(66, 116, a), lerp(240, 196, a)), (256 + s * lerp(58, 134, a), lerp(262, 146, a)), closed=False)
        m = Morph(arm, pace)
        b.stroke(m, green.dark, 33)
        b.stroke(m, green.fill[1], 19)
        g = b.group(d=B(lambda f, arm=arm: arm(f).pts[-1][:2], pace), r=B(lambda f, s=s: s * -150 * air(f), pace))
        fingers = [ell(k * 13, 5, 9.5, 8) for k in (-1, 0, 1)]
        g.stroke(fingers, green.dark, 11)
        for q in fingers:
            g.fill(q, "#ffb52e")

    # ---- its face
    h = t.layer("face", fr)
    full = (lambda f: smooth((f - shot - 9) / 3) * (1 - smooth((f - gulp + 2) / 5)))
    keep = (lambda f: 1 - smooth((f - shot - 8) / 5) + smooth((f - 146) / 10))
    nod = keyed((0, 0), (gulp + 8, 0), (gulp + 14, 1), (gulp + 26, 1), (gulp + 33, 0), (END, 0))
    wide = (lambda f, s: 1 + 0.10 * during(f, 6, aim, 8) + 0.20 * during(f, shot - 8, shot + 10, 5) + 0.22 * during(f, gulp + 7, gulp + 24, 5)
            - 0.96 * (during(f, 2, 9, 3) + during(f, 146 + (5 if s > 0 else 0), 155 + (5 if s > 0 else 0), 4)))
    joy = (lambda f: up + 1 <= f < land + 1)
    tight = (lambda f: land + 1 <= f < land + 6 or gulp - 3 <= f < gulp + 7)
    for s in (-1, 1):
        x = 256 + s * 57

        def look(f, x=x):
            p = fly_at(f)
            dx, dy = p[0] - x, p[1] - 104
            l = math.hypot(dx, dy) or 1
            near = keep(f) * 8.5
            return dx / l * near, dy / l * near + 9 * nod(f)
        gaze(h, x, 103, 27, green.dark, lambda f, s=s: wide(f, s), B(look, 2), glad=joy, squeeze=tight, side=-s, iris="#ffd83a", ring_=green.dark, slit=1.22)
        lid(h, x, 103, 32, lambda f: 0.36 * during(f, aim - 2, shot - 3, 8), green.fill[1], green.dark, tilt=s * 7)
        lid(h, x, 103, 32, lambda f: 0.34 * during(f, gulp + 26, 164, 9), green.fill[1], green.dark, tilt=s * -9)
    cheeks = h.group(pivot=(256, 178), s=B(lambda f: (100 * (0.55 + 0.45 * full(f)) * (1 + 0.05 * math.sin(f * 0.7)), 100 * (0.55 + 0.45 * full(f))), 2), o=B(lambda f: 100 if full(f) > 0.1 else 0, 1))
    for s in (-1, 1):
        q = ell(256 + s * 62, 178, 42, 37)
        cheeks.stroke(q, green.dark, 12)
        cheeks.fill(q, rad((256 + s * 56, 172), 48, "#fffcc0", "#d8f06a", "#7fd047"))
    muzzle = cheeks.group()
    muzzle.fill(ell(256, 178, 60, 26), "#b9e85c")
    muzzle.stroke(spline((228, 178), (242, 173), (256, 179), (270, 173), (284, 178), closed=False), green.dark, 8)
    shut_ = h.group(o=B(lambda f: 0 if full(f) > 0.1 or shot - 2 <= f < shot + 12 or gulp + 7 <= f < gulp + 26 else 100, 1))
    shut_.stroke(spline((178, 162), (214, 184), (256, 190), (298, 184), (334, 162), closed=False), green.dark, 8)
    for s in (-1, 1):
        h.fill(ell(256 + s * 10, 150, 3.6, 3), green.dark)
        h.fill(ell(256 + s * 88, 166, 15, 9), "#ff9d78", o=B(lambda f: 70 * (1 - full(f)), 4))
    gape = keyed((0, 0), (shot - 2, 0.2, "out"), (shot + 1, 1), (shot + 8, 0.9), (shot + 12, 0.2), (gulp + 6, 0.2), (gulp + 10, 0.72), (gulp + 22, 0.62), (gulp + 26, 0.2), (END, 0.2))
    jaw = Morph(once(lambda f: spline((lerp(214, 202, gape(f)), 180, 0), (256, 188), (lerp(298, 310, gape(f)), 180, 0), (lerp(282, 290, gape(f)), lerp(190, 214, gape(f))), (256, lerp(193, 226, gape(f))), (lerp(230, 222, gape(f)), lerp(190, 214, gape(f))))),
                Pace((0, 40), (shot - 2, 1), (shot + 12, 40), (gulp + 6, 2), (gulp + 26, 40)))
    gap = h.group(o=B(lambda f: 100 if shot - 2 <= f < shot + 12 or gulp + 7 <= f < gulp + 26 else 0, 1))
    gap.fill(jaw, lin((256, 184), (256, 226), "#4a1630", "#8a2745"))
    tip_ = gap.group(o=B(lambda f: 100 if f > land else 0, 1))
    tip_.fill(ell(256, 212, 24, 9), "#ff7d9b")
    gap.stroke(jaw, green.dark, 8)

    # ---- the tongue, and what is on it
    def mouth_at(f):
        q = squash(f)
        return 256 + lean(f) * (270 - 202) / (1 + q), 270 - (270 - 202) / (1 + q) + dip(f)
    out = keyed((0, 0), (shot, 0, "out"), (shot + 3, 1.05), (shot + 5, 1.0, "in"), (shot + 10, 0), (END, 0))
    goal = fly_at(shot + 2)

    def tip(f):
        m = mouth_at(f)
        return lerp(m[0], goal[0], out(f)), lerp(m[1], goal[1], out(f)) - 34 * math.sin(math.pi * out(f)) * smooth((f - shot - 5) / 3)

    def licked(f):
        m, e = mouth_at(f), tip(f)
        slack = 30 * smooth((f - shot - 5) / 3) * out(f)
        pts = (m, (lerp(m[0], e[0], 0.35), lerp(m[1], e[1], 0.35) + 10 + slack), (lerp(m[0], e[0], 0.7), lerp(m[1], e[1], 0.7) + 6 - slack), e)
        return tube(pts, lambda u: lerp(13, 8, min(1, u * 1.5)) + 7 * smooth((u - 0.74) / 0.22), 12, ends=(0.3, 0.9))
    tg = t.layer("tongue", ip=shot, op=shot + 11)
    lick = Morph(once(licked), 1, shot, shot + 11)
    tg.stroke(lick, "#8a1f3d", 13)
    tg.fill(lick, lin((256, 150), (256, 240), "#ffb3c6", "#ff7d9b", "#e84a72"))

    def bug(ip, op, at, size):
        l = t.layer("firefly", pivot=(0, 0), ip=ip, op=op, d=B(at, 1, ip, op), s=B(lambda f: (100 * size(f),) * 2, 3, ip, op), r=B(lambda f: 9 * math.sin(TAU * 9 * f / END + 1), 4, ip, op))
        light = l.group(o=B(lambda f: 80 + 20 * math.sin(TAU * 12 * f / END), 4))
        glow(light, (0, 12), 62, "#ffe95a", 0.75)
        for s in (-1, 1):
            w = l.group(pivot=(0, -8), r=B(lambda f, s=s: s * (12 + 26 * (0.5 + 0.5 * math.sin(f * 1.7))), 1))
            q = ell(s * 19, -16, 17, 9, s * -24)
            w.stroke(q, "#3d5a86", 8)
            w.fill(q, "#dff3ff")
        l.stroke([ell(0, 10, 12, 16), ell(0, -10, 11, 10)], "#2a1a3a", 9)
        l.fill(ell(0, 10, 12, 16), rad((-2, 8), 18, "#ffffe6", "#fff27a", "#ffb81f"))
        for yy in (4, 13):
            l.stroke(poly((-9, yy), (9, yy), closed=False), "#d98a10", 3)
        l.fill(ell(0, -10, 11, 10), "#5b3a78")
        for s in (-1, 1):
            l.fill(ell(s * 5, -12, 4.4, 5), "#ffffff")
            l.fill(ell(s * 4.4, -11, 2, 2.6), "#1a1024")
            l.stroke(spline((s * 4, -19), (s * 7, -26), (s * 12, -28), closed=False), "#5b3a78", 3.4)
    bug(0, shot + 10, lambda f: fly_at(f) if f < shot + 3 else tip(f), lambda f: 1.0 - 0.45 * smooth((f - shot - 5) / 5))
    bug(141, END, fly_at, lambda f: smooth((f - 140) / 26))

    # ---- what the landing throws up
    for s in (-1, 1):
        dust(t, whole_, 256 + s * 108, 284, land + 1, 0.8, s)
    spark(t, 206, 366, 118, 40, parent=whole_, dur=30)
    spark(t, 318, 430, 126, 34, parent=whole_, dur=30)
    spark(t, 152, 300, 8, 30, parent=whole_, dur=28)
