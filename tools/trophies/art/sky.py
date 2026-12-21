"""Uploaded in all: 100 GB, 1 TB, 10 TB. Higher each time: a balloon that sags and is lit anew, a rocket that
rolls about its own axis, a planet whose ring is knocked out of its plane by a passing moon."""
from acting import *  # noqa: F403
from art import trophy
from art.air import Beat, Flex, blinks, bolts, eyes, mouth_of, trail


def cloud(t, x, y, k, d=None, squash=None, colour="#dfe9f7", parent=None, o=100, grow=None):
    """A small cloud; d(f) is where it has drifted to, squash(f) how far it is sat upon, grow(f) how much nearer it is."""
    squash, grow = squash or (lambda f: 0.0), grow or (lambda f: 1.0)
    l = t.layer("cloud", parent, pivot=(x, y + 18), d=B(d or (lambda f: (0.0, 0.0)), 4), o=o,
                s=B(lambda f: (100 * k * grow(f) * (1 + squash(f)), 100 * k * grow(f) / (1 + squash(f))), 3))
    p = spline((x - 62, y + 18, 0), (x - 70, y - 2), (x - 46, y - 18), (x - 28, y - 40), (x + 6, y - 44), (x + 28, y - 22),
               (x + 56, y - 22), (x + 70, y + 2), (x + 60, y + 18, 0))
    l.stroke(p, tone(colour, -0.32, 2.4), 9 / k)
    l.fill(p, lin((x, y - 44), (x, y + 18), "#ffffff", colour, tone(colour, -0.1, 1.6)))
    l.stroke(spline((x - 34, y - 12), (x - 18, y - 30), (x + 4, y - 33), closed=False), "#ffffff", 5, o=95)
    l.stroke(spline((x - 48, y + 9), (x - 8, y + 5), (x + 44, y + 9), closed=False), tone(colour, -0.1, 1.8), 4, o=70)
    return l


# ---- 100 GB ------------------------------------------------------------------------------------------

@trophy("up_100g", fit=(0.985, (256, 256)))
def balloon(t):
    """Out of breath: it sags like a tired bag and sits down on a cloud; the burner roars, it fills past its
    size and is off again, the basket swinging after it."""
    top, neck, down, fire_at = 32, 328, 50, 62
    prof = ((0, top), (84, 53), (138, 112), (145, 184), (100, 266), (38, neck))
    # 1 is full, 0 is a rag. The top follows the rest a little late.
    air = keyed((0, 1), (6, 1), (down - 6, 0.08, "io"), (down + 3, 0.27), (fire_at - 1, 0.02, "io"), (fire_at + 21, 1.26), (fire_at + 33, 0.90), (fire_at + 45, 1.10), (fire_at + 58, 0.96),
                (fire_at + 71, 1.02), (fire_at + 84, 1), (END, 1))
    flop = keyed((0, 0), (12, 0), (down + 4, 1.0), (fire_at + 2, 0.92, "io"), (fire_at + 20, -0.16), (fire_at + 38, 0.07), (fire_at + 56, 0), (END, 0))
    y = keyed((0, 0), (8, -2), (down - 8, 42, "out"), (down, 36), (down + 8, 40), (fire_at + 6, 39), (fire_at + 30, -13), (fire_at + 52, 5), (fire_at + 74, -3), (fire_at + 98, 0), (END, 0))
    x = keyed((0, 0), (10, 0), (down, 26), (fire_at + 8, 24), (fire_at + 36, -12), (fire_at + 66, 5), (fire_at + 92, 0), (END, 0))
    yaw = (lambda f: 60 * f / END)

    def skin(f):
        """Where a point of the full envelope is now. Its middle line bends over to the left as the air goes
        out, and the cloth stands across that line."""
        s, over, b = clamp(1 - air(f)), max(0.0, air(f) - 1), flop(f)
        long, bend = (neck - top) * (1 - 0.37 * s + 0.16 * over), (lambda u: 1.86 * b * max(u, 0.0) ** 1.75)
        line = [(0.0, 0.0)]
        for i in range(24):
            a = bend((i + 0.5) / 24)
            line.append((line[-1][0] - math.sin(a) * long / 24, line[-1][1] - math.cos(a) * long / 24))

        def at(px, py):
            h = (neck - py) / (neck - top)
            u = clamp(h)
            w = 1 - s * (0.42 * u + 0.10 * math.sin(math.pi * u)) + over * 0.55 * math.sin(math.pi * u) ** 0.7 + 0.035 * s * math.sin(13 * u + 0.09 * f)
            i, a = min(int(u * 24), 23), bend(u)
            q = u * 24 - i
            mx, my, off, past = lerp(line[i][0], line[i + 1][0], q), lerp(line[i][1], line[i + 1][1], q), (px - 256) * w, (h - u) * long
            if off < 0 < b:                  # the cloth on the inside of the fold is drawn in, or it stands out as a spike
                off *= 1 - 0.36 * b * math.sin(math.pi * u ** 0.8)
            return 256 + mx + off * math.cos(a) - past * math.sin(a), neck + my - off * math.sin(a) - past * math.cos(a)
        return at
    spans = ((0, 9), (9, 6), (fire_at - 2, 3), (fire_at + 46, 5), (fire_at + 84, 12))
    burn = keyed((0, 1), (6, 1), (20, 0.35), (down, 0.25), (down + 3, 0.7), (down + 6, 0.25), (fire_at - 3, 0.3, "out"), (fire_at + 3, 2.5), (fire_at + 20, 2.7), (fire_at + 34, 0.9),
                 (fire_at + 46, 1), (END, 1))
    float_ = t.null("float", pivot=(256, 250), d=B(lambda f: (x(f) + 3 * math.sin(TAU * f / END), y(f)), 2),
                    r=B(lambda f: 0.10 * x(f) + 1.5 * math.sin(TAU * f / END), 4))
    cloud(t, 82, 226, 0.78, lambda f: (12 * math.sin(TAU * f / END), -0.9 * y(f)))
    # It hangs on its ropes and swings, but not while it sits.
    loose = trail(lambda f: x(f) + 6 * flop(f), 0.026, 0.075, 1.0, 30)
    swing = (lambda f: loose(f) * (1 - 0.85 * during(f, down - 10, fire_at + 12, 8)))
    basket = t.layer("basket", float_, pivot=(256, neck), r=B(lambda f: 2.2 * swing(f), 2))
    wicker = enamel("#a9672f")
    ropes = [poly((x0, neck - 4), (x1, 396), closed=False) for x0, x1 in ((222, 222), (290, 290), (243, 246), (269, 266))]
    basket.stroke(ropes, "#5b2a0c", 8)
    basket.stroke(ropes, "#e2a76c", 3)
    # The burner: a small flame at rest, a roar that goes up into the neck.
    jet = basket.group(pivot=(256, 384), s=B(lambda f: (100 * burn(f) ** 0.45, 100 * burn(f)), 2))
    flame(jet, 256, 384, 32, 48, seed=0.2, line=5, halo=False, step=4)
    glow(basket, (256, 362), 96, "#ff9a2e", 0.7, opacity=B(lambda f: 100 * clamp(0.25 * burn(f) - 0.1), 3))
    body(basket, rrect(236, 378, 40, 14, 5), SILVER, w=6, edge=2.5)
    box = poly((208, 392), (304, 392), (296, 456), (216, 456), r=13)
    body(basket, box, wicker, w=8)
    basket.stroke([poly((215, yy), (297, yy), closed=False) for yy in (416, 437)], wicker.dark, 4, o=65)
    basket.stroke([poly((xx, 404), (xx * 0.9 + 25.6, 449), closed=False) for xx in (234, 256, 278)], wicker.dark, 4, o=65)
    basket.stroke([poly((217, yy), (295, yy), closed=False) for yy in (419.5, 440.5)], wicker.hi, 2.4, o=45)
    body(basket, rrect(200, 384, 112, 19, 9), BRONZE, w=8, edge=3)
    # Two sandbags swing on their own.
    for side in (-1, 1):
        px = 256 + side * 47
        bag = basket.group(pivot=(px, 402), r=B(lambda f, s=side: -1.6 * swing(max(0, f - 5)) - s * 5, 3))
        bag.stroke(poly((px, 400), (px, 418), closed=False), "#5b2a0c", 5)
        sack = spline((px, 414), (px + 13, 428), (px + 11, 445), (px, 449), (px - 11, 445), (px - 13, 428))
        body(bag, sack, enamel("#d9a45a"), w=6, edge=3)

    env = t.layer("envelope", float_)

    def meridian(a):
        s = math.sin(math.radians(a))
        return [(256 + r * s, yy + (16 * math.cos(math.radians(a)) if i == len(prof) - 1 else 0)) for i, (r, yy) in enumerate(prof)]

    def side_of(a):
        # From the pole down, leaving it level: the crown of the bag is round, not pointed.
        p = spline(*meridian(a), closed=False).pts
        return [(*p[0][:4], 256 + 44 * math.sin(math.radians(a)), top), *p[1:]]

    def shape(a0, a1):
        left, right = side_of(a0), Path(side_of(a1), False).reverse().pts
        return Path([(*left[0][:2], *right[-1][2:4], *left[0][4:]), *left[1:], *right[:-1]])
    whole = shape(-90, 90)
    full = Flex(lambda f: whole.map(skin(f)), *spans)
    env.stroke(full, "#5a1f0a", 17)
    cream, red = "#fff3c9", "#fc4635"
    env.fill(full, lin((110, 80), (402, 260), tone(cream, 0.03), cream, tone(cream, -0.13, 1.1, -8)))
    for i in range(6):
        def mid(f, i=i):
            return (60 * i + 15 + yaw(f) + 180) % 360 - 180

        def gore(f, mid=mid):
            return shape(clamp(mid(f) - 15, -90, 90), clamp(mid(f) + 15, -90, 90)).map(skin(f))
        if not any(abs(mid(f)) < 105 for f in range(0, END + 1, 4)):
            continue
        m, shown = Flex(gore, *spans), B(lambda f, mid=mid: 100 if abs(mid(f)) < 105 else 0, 1)
        env.fill(m, lin((110, 80), (402, 260), tone(red, 0.06), red, tone(red, -0.13, 1.1, -8)), o=shown)
        env.stroke(m, "#8a3a12", 3, o=B(lambda f, mid=mid: 55 if abs(mid(f)) < 105 else 0, 1))
    apron = spline((112, 176, 0), (180, 206), (256, 214), (332, 206), (400, 176, 0), (380, 222), (315, 230, 0), (256, 258), (197, 230, 0), (132, 222))
    frill = Flex(lambda f: apron.map(skin(f)), *spans)
    teal = enamel("#108ab2")
    env.fill(frill, lin((112, 176), (400, 240), *teal.fill))
    env.stroke(frill, teal.dark, 6)
    hem = Flex(lambda f: spline((116, 181), (180, 211), (256, 219), (332, 211), (396, 181), closed=False).map(skin(f)), *spans)
    env.stroke(hem, "#ffd465", 7)
    for px, py in ((197, 223), (315, 223), (256, 243)):
        gem = env.group(d=Beat(lambda f, px=px, py=py: tuple(a - b for a, b in zip(skin(f)(px, py), (px, py))), *spans))
        jewel(gem, px, py, 10, "#ff6539")
    # Creases where the cloth hangs loose, the fire seen through it, light and shade on top.
    for pts in (((206, 78), (186, 150), (214, 226)), ((262, 56), (286, 132), (262, 206)), ((322, 104), (346, 176), (318, 262)), ((236, 250), (222, 290), (240, 322))):
        env.stroke(Flex(lambda f, pts=pts: spline(*pts, closed=False).map(skin(f)), *spans), "#5a1406", 6, o=B(lambda f: 46 * clamp(1.15 * (1 - air(f))), 4))
    env.fill(full, rad((256, neck), 250, (0, "#fff6b0", 0.95), (0.35, "#ffb52e", 0.62), (1, "#ff7a1e", 0)), o=B(lambda f: 100 * clamp((burn(f) - 1) / 1.5), 3))
    env.fill(full, lin((120, 60), (400, 300), (0, "#ffffff", 0.42), (0.35, "#ffffff", 0), (0.55, "#7a2408", 0), (1, "#5a1406", 0.6)))
    shine_ = env.group(pivot=(196, 110), d=Beat(lambda f: tuple(a - b for a, b in zip(skin(f)(196, 110), (196, 110))), *spans),
                       s=B(lambda f: (100 - 45 * clamp(1 - air(f)),) * 2, 4), r=B(lambda f: -50 * flop(f), 4), o=B(lambda f: 100 - 55 * clamp(1 - air(f)), 4))
    shine_.fill(ell(196, 110, 30, 46, 28), rad((196, 110), 46, (0, "#ffffff", 0.95), (0.5, "#ffffff", 0.5), (1, "#ffffff", 0)))
    env.stroke(full, lin((110, 40), (400, 330), "#8f3812", "#6a240b", "#4c1606"), 8)
    skirt = join(arc(256, neck, 38, 14, 180, 0, 4), arc(256, neck + 22, 30, 11, 0, 180, 4))
    body(env, skirt, BRONZE, ang=0, w=8, edge=3)
    # The other cloud comes for a seat: the basket sinks into it, and kicks it to shreds as it leaves.
    def shred(g, i):
        k = 1.1 - 0.17 * (i % 3)
        p = [ell(-9 * k, 3 * k, 9 * k), ell(1 * k, -4 * k, 12 * k), ell(12 * k, 3 * k, 8 * k)]
        g.stroke(p, "#7f9acb", 7)
        g.fill(p, lin((0, -14 * k), (0, 11 * k), "#ffffff", "#d6e2f4"))
    sat = (lambda f: 0.16 * during(f, down - 10, fire_at + 14, 7) + 0.13 * settle(f, down - 8, 1, 14, 0.12) * smooth((f - down + 10) / 3)
           + 0.13 * settle(f, fire_at + 14, -1, 20, 0.08) * smooth((f - fire_at - 13) / 4) * calm(f))
    seat = keyed((0, 0), (6, 0), (down - 10, -146), (fire_at + 14, -146), (fire_at + 64, 14), (fire_at + 96, 0), (END, 0))
    bench = cloud(t, 414, 438, 1.0, lambda f: (seat(f) + 18 * during(f, 10, fire_at + 40, 30), 42 * during(f, 10, fire_at + 40, 30)), sat, grow=lambda f: 1 + 0.2 * during(f, 12, fire_at + 40, 26))
    burst(t, bench, (414, 424), 8, fire_at + 13, shred, power=104, up=0.72, spread_=200, dur=46, seed=8, stagger=0.7, fall=0.35)
    spark(t, 168, 84, 0, 40, parent=float_, dur=24)
    spark(t, 352, 236, fire_at + 40, 40, parent=float_)
    spark(t, 172, 120, 134, 38, parent=float_, dur=40)


# ---- 1 TB --------------------------------------------------------------------------------------------

class Slots(Flex):
    """A fin's path in one quarter of the turn: it jumps when the next fin takes the quarter over, so both
    frames round the jump get a key."""

    def __init__(self, fn, yaw, a, b):
        self.fn, self.t0, self.t1 = fn, 0, END
        jumps = [f for f in range(a, b) if yaw(f) // 90 != yaw(f + 1) // 90]
        self.at_ = sorted({0, END, a, b, *range(a, b, 2), *jumps, *(f + 1 for f in jumps)})

    def frames(self):
        return self.at_

    def _with(self, f):
        s = Slots.__new__(Slots)
        s.fn, s.at_, s.t0, s.t1 = (lambda t: f(self.fn(t))), self.at_, 0, END
        return s


def rocket_flame(g, x, y, w, h, step=4):
    def at(f, k=1.0, seed=0.0):
        p = flame_path(0, 0, w * k, h * k, f, seed, 0, 1.0, 5)
        long = 1 + 0.12 * math.sin(TAU * (9 * f / END + seed))
        return p.map(lambda a, b: (x + a, y - b * long))
    m = Morph(lambda f: at(f), step)
    glow(g, (x, y + h * 0.35), h * 0.9, "#ff8a1e", 0.5)
    g.stroke(m, "#b3240a", 15)
    g.fill(m, lin((x, y), (x, y + h), "#ffd23f", "#ff8a1e", "#ff4a16"))
    g.fill(Morph(lambda f: at(f, 0.62, 0.2), step), lin((x, y), (x, y + h * 0.6), "#fff6c4", "#ffd23f"))
    g.fill(Morph(lambda f: at(f, 0.32, 0.5), step), "#ffffff")


@trophy("up_1t")
def rocket(t):
    """A barrel roll: it draws back, the flame leaps out, it turns once about its long axis and shows its
    other side, then throws its nose up and levels out."""
    tilt, go, over = 32, 28, 88
    yaw = keyed((0, 0), (12, 0), (go, -34, "io"), (over, 378), (over + 14, 352), (over + 28, 363), (over + 40, 360), (END, 360))
    y = keyed((0, 0), (8, 0), (go - 2, 24, "out"), (go + 16, -24), (over - 6, -20), (over + 14, 8), (over + 36, -7), (over + 60, 2), (END, 0))
    squash = keyed((0, 0), (8, 0), (go - 4, 0.10, "out"), (go + 8, -0.10), (go + 28, -0.03), (over, -0.02), (over + 12, 0.05), (over + 26, -0.02), (over + 40, 0), (END, 0))
    pitch = keyed((0, 0), (8, 0), (go, 7), (go + 22, -4), (over - 8, 3), (over + 16, -35), (over + 38, 11), (over + 58, -4), (over + 76, 0), (END, 0))
    blast = keyed((0, 1), (8, 1), (go - 4, 0.42, "out"), (go + 6, 1.24), (go + 12, 1.08), (over - 10, 1.10), (over + 10, 0.7), (over + 28, 1.1), (over + 44, 1), (END, 1))
    back = t.null("sky", pivot=(256, 256), r=tilt)
    # Stars it flies past; they fly fast while it does.
    for i, (x, r, t0, dur) in enumerate(((92, 17, 0, 62), (424, 22, 14, 44), (60, 24, 30, 26), (452, 18, 36, 24), (118, 20, 48, 24), (398, 25, 56, 24), (76, 19, 68, 26), (440, 22, 78, 34), (104, 22, 98, 50), (412, 18, 116, 60))):
        half = math.sqrt(232 ** 2 - (x - 256) ** 2) - r
        s = t.layer("star", back, pivot=(0, 0), ip=t0, op=t0 + dur, d=K((t0, (x, 256 - half), "lin"), (t0 + dur, (x, 256 + half))),
                    s=K((t0, (0, 0), "out"), (t0 + dur // 3, (100, 100), "in"), (t0 + dur, (0, 0))), r=K((t0, 0, "lin"), (t0 + dur, 150)))
        glow(s, (0, 0), r * 1.4, "#ffe9a8", 0.6)
        s.fill(spark_path(r, 0.16), ("#ffffff", "#ffe38a", "#bfe6ff")[i % 3])
    hover = (lambda f: 5 * math.sin(TAU * f / END) * calm(f, 20))
    ship = pose(t, "ship", back, (256, 280), d=lambda f: (hover(f), y(f)), r=lambda f: pitch(f) + 2.0 * math.sin(TAU * 2 * f / END), squash=squash)
    # What it kicks off from: puffs thrown back along its way.
    burst(t, ship, (256, 420), 7, go, lambda g, i: (g.stroke(ell(0, 0, 17 - 3 * (i % 3)), "#c9672c", 8), g.fill(ell(0, 0, 17 - 3 * (i % 3)), lin((0, -14), (0, 14), "#fff6dc", "#ffcf8a"))),
          power=96, up=0.5, spread_=110, dur=34, seed=3, stagger=0.6, fall=0.0, lead=90)
    fire = t.layer("fire", ship, pivot=(256, 392), s=B(lambda f: (100 * (0.72 + 0.28 * blast(f)), 100 * blast(f)), 2))
    rocket_flame(fire, 256, 384, 76, 126)
    red = enamel("#e8313d")
    # Four fins a quarter turn apart: seen from the side a blade, seen from the front an edge.
    blade = ((64, 296), (120, 348), (146, 432), (94, 408), (52, 398))
    edge_on = ((0, 304), (13, 366), (0, 430), (-13, 366), (0, 304))

    def fin(side, rising):
        def at(f):
            p = yaw(f) % 90
            a = math.radians(p if rising else 90 - p)
            s, c = math.sin(a), math.cos(a)
            pts = [(256 + side * (b[0] * s + e[0] * c), lerp(b[1], e[1], c * c)) for b, e in zip(blade, edge_on)]
            out = spline((*pts[0], 0), pts[1], (*pts[2], 0), pts[3], (*pts[4], 0), k=0.5)
            return out
        return Slots(at, yaw, 12, over + 42)

    def draw_fin(l, p, side):
        l.stroke(p, red.dark, 15)
        l.fill(p, lin((256, 296), (256 + side * 150, 430), "#ff7d78", "#f0323e", "#b3101f"))
        l.stroke(p, red.dark, 6)
    behind = t.layer("fins behind", ship)
    draw_fin(behind, fin(1, False), 1)       # from the right edge to the back
    draw_fin(behind, fin(-1, True), -1)      # from the back to the left edge
    l = t.layer("rocket", ship)
    noz = poly((214, 376), (298, 376), (309, 407), (203, 407), r=7)
    body(l, noz, enamel("#59657f"), ang=0, w=8, edge=4)
    hull = spline((256, 26, 0), (318, 110), (340, 220), (322, 320), (300, 384, 0), (212, 384, 0), (190, 320), (172, 220), (194, 110))
    l.stroke(hull, SILVER.dark, 15)
    l.fill(hull, lin((170, 200), (342, 222), "#8392ad", "#dfe7f1", "#ffffff", "#e9eff6", "#b6c3d6", "#8b9ab4", "#66748f", "#8897b1"))
    skin = t.layer("paint", ship).clip(hull)
    cap = poly((120, 0), (392, 0), (392, 128), (120, 128))
    skin.fill(cap, lin((190, 60), (322, 74), "#b81526", "#ff5a5f", "#ff8f8c", "#f0323e", "#b3101f", "#8d0718"))
    skin.stroke(arc(256, 118, 90, 22, 0, 180, 4), SILVER.dark, 7)
    skin.stroke(arc(256, 126, 90, 22, 0, 180, 4), "#ffffff", 4, o=70)
    turning = ((0, 12), (12, 3), (over + 42, 12))

    def belly(f, dy=0.0):
        # A wave painted round the hull: it runs along as the hull turns.
        return spline(*[(256 + 94 * math.sin(math.radians(a)), 282 + dy + 24 * math.sin(math.radians(a - yaw(f) + 30)) + 14 * math.cos(math.radians(a))) for a in range(-90, 91, 30)], closed=False)
    wave_ = Flex(lambda f: Path([*belly(f).pts, (350, 400) * 3, (162, 400) * 3]), *turning)
    skin.fill(wave_, lin((172, 290), (342, 310), "#0b4aa0", "#3fa6ff", "#9ae6ff", "#1a6fe0", "#0c3f9e", "#1b2475"))
    skin.stroke(Flex(lambda f: belly(f), *turning), SILVER.dark, 11)
    skin.stroke(Flex(lambda f: belly(f), *turning), "#ffd45e", 5)
    skin.stroke(arc(256, 352, 92, 18, 0, 180, 4), red.dark, 14)
    skin.stroke(arc(256, 352, 92, 18, 0, 180, 4), lin((180, 0), (332, 0), "#ff7a78", "#e8313d", "#9c0d1d"), 8)
    skin.stroke(hull.inset(8), lin((170, 80), (300, 300), (0, "#ffffff", 1), (0.5, "#ffffff", 0.25), (1, "#ffffff", 0)), 6)
    for i in range(6):
        j = on_front(skin, 256, 146, 72, yaw, 3, a0=60 * i + 30)
        j.fill(ell(256, 146, 6), SILVER.dark)
        j.fill(ell(255, 144.5, 3), "#ffffff")
    # On its other side: a hatch with the sign of the house.
    hatch = on_front(skin, 256, 214, 68, yaw, 2, a0=180)
    plate = rrect(210, 166, 92, 96, 24)
    hatch.stroke(plate, SILVER.dark, 13)
    hatch.fill(plate, lin((210, 166), (302, 262), *GOLD.fill[:7]))
    hatch.fill(rrect(219, 175, 74, 78, 17), lin((219, 175), (293, 253), "#2a55c8", "#16318c"))
    sign = hatch.group(pivot=(0, 0), d=(256, 214), s=(178, 178))
    bolts(17, ("#ffe14a",))(sign, 0)
    c = (256, 208)
    port = on_front(skin, *c, 58, yaw, 2).group(pivot=c, s=(128, 128))
    port.fill(ell(*c, 47), SILVER.dark)
    port.fill(ell(*c, 41), lin((222, 172), (292, 244), *GOLD.fill[:7]))
    port.fill(ell(*c, 32), GOLD.dark)
    port.fill(ell(*c, 28), rad((248, 196), 46, (0, "#8fe6ff"), (0.4, "#2f8cf0"), (1, "#102a8c")))
    # Somebody is at the wheel, and looks where it goes.
    port.fill(Path([(233, 224, 233, 224, 238, 214), (279, 224, 274, 214, 268, 236), (256, 236, 264, 236, 244, 236)]), lin((236, 214), (276, 236), "#ffb35a", "#e8622c"))
    pilot = port.group(d=B(lambda f: (0.10 * pitch(f), 0.05 * y(f)), 3))
    pilot.fill(ell(256, 209, 21.5, 19.5), "#7a3a1c")
    pilot.fill(ell(256, 209, 18.5, 16.5), lin((244, 194), (268, 226), "#fff4e2", "#ffcf9e"))
    for s in (-1, 1):
        pilot.fill(ell(256 + s * 12.5, 214, 3.8, 2.6), "#ff8f8f", o=80)
    thrill = (lambda f: during(f, go + 2, over + 30, 8))
    eyes(pilot, (256, 207), 7.2, 3.1, 4.5, lambda f: (0.05 * pitch(f), 0), blinks(14, 146), wide=lambda f: 1 + 0.28 * thrill(f), ink="#2b1230", w=3)
    mouth_of(pilot, 256, 214, 4.6, lambda f: 0.8 * thrill(f), ink="#2b1230", line=2.2, spans=((0, 10), (go, 3), (go + 14, 12), (over + 18, 3), (over + 34, 12)))
    port.stroke(arc(*c, 20.5, 20.5, 190, 258, 3), "#ffffff", 5, o=85)
    for a, b in ((2, 26), (128, 166)):
        shine(skin, hull, hull.bbox(), a, b, 0.7)
    outline(t.layer("line", ship), hull, SILVER, 8, (172, 60, 340, 360))
    near = t.layer("fins", ship)
    draw_fin(near, fin(1, True), 1)          # from the front to the right edge
    draw_fin(near, fin(-1, False), -1)       # from the left edge to the front
    spark(t, 226, 92, 0, 40, parent=ship, dur=24)
    spark(t, 222, 96, over + 34, 44, parent=ship)
    spark(t, 306, 268, 138, 34, parent=ship, dur=36)


# ---- 10 TB -------------------------------------------------------------------------------------------

@trophy("up_10t")
def planet(t):
    """A moon falls past it and is flung round; its pull tips the ring out of its plane, and the ring reels
    like a gyroscope, now edge-on, now wide open, until it has found its level again."""
    c, R, knock = (256, 256), 142, 44
    far_ = t.layer("halo", pivot=c, s=B(lambda f: (wave(4, 1, 0, 100)(f),) * 2, 6))
    glow(far_, c, 246, "#ff9d3e", 0.42)
    reel = (lambda f: smooth((f - knock + 14) / 26) * math.exp(-0.019 * max(0, f - knock - 12)) * (1 - smooth((f - 138) / 38)))
    open_ = (lambda f: 17 + 46 * reel(f) * math.sin(TAU * (f - knock + 2) / 46))
    turn = (lambda f: -17 + 34 * reel(f) * math.sin(TAU * (f - knock - 10) / 46))

    def flat(f):
        # How open the ring is seen, below zero from underneath; never quite a line.
        k = math.sin(math.radians(open_(f)))
        return math.copysign(math.hypot(k, 0.075), k)
    kick = (lambda f: 9 * settle(f, knock + 8, 1, 34, 0.045) * smooth((f - knock) / 9) * calm(f))
    root = t.null("planet", pivot=c, d=B(lambda f: (-0.9 * kick(f), 0.8 * kick(f) - 5 * math.sin(TAU * f / END)), 3), s=(86, 86))
    halo_ = t.null("ring", root, pivot=c, r=B(turn, 2))
    size = B(lambda f: (100, 100 * flat(f)), 2)
    run = keyed((0, 0), (24, 24, "in"), (knock + 8, 120, "go"), (150, 456), (END, 480))

    def half(a0, r1, r2, lap=0):
        return join(arc(*c, r1, r1, a0 - lap, a0 + 180 + lap, 6), arc(*c, r2, r2, a0 + 180 + lap, a0 - lap, 6))

    def ring_half(name, a0):
        # A circle seen at an angle is a circle made flat: one scale tips the whole ring.
        g = t.layer(name, halo_).group(pivot=c, s=size)
        lap = 0 if a0 else 2                 # the front half laps over the back one, or a hair of light shows between them
        g.fill(half(a0, 280, 200, lap), GOLD.dark)
        g.fill(half(a0, 270, 237, lap), lin((0, 100), (512, 420), "#fff2a0", "#f0ae3c", "#ffe68c", "#fff9cf", "#f3b845", "#d98b22", "#ffe17a"))
        g.fill(half(a0, 254, 250), "#a85510", o=75)
        g.fill(half(a0, 230, 210, lap), lin((0, 100), (512, 420), "#bff6ff", "#4fb4e6", "#d8fbff", "#7fd6f5", "#2f86cf", "#a6ecff"))
        g.stroke(arc(*c, 266, 266, a0 + 4, a0 + 176, 8), "#fffbd8", 3.4, o=85)

    def rocks(name, front):
        for i in range(6):
            def ang(f, i=i):
                return math.radians((60 * i + 20 + run(f)) % 360)
            k = 1.2 if i % 2 else 0.95
            l = t.layer(name, halo_, pivot=(0, 0), d=Beat(lambda f, ang=ang: (c[0] + 253 * math.cos(ang(f)), c[1] + 253 * flat(f) * math.sin(ang(f))), (0, 5), (24, 2), (120, 5)),
                        s=B(lambda f, ang=ang, k=k: (100 * k * (1 + 0.24 * math.sin(ang(f))),) * 2, 6), o=B(lambda f, ang=ang: 100 if (math.sin(ang(f)) > 0) == front else 0, 1))
            col = ("#ff245c", "#54dcff")[i % 2]
            g = poly((-11, -4), (-4, -12), (6, -11), (12, -2), (5, 11), (-7, 9))
            l.stroke(g, GOLD.dark, 9)
            l.fill(g, lin((-10, -10), (10, 10), tone(col, 0.18, 0.6), col, tone(col, -0.2)))
            l.fill(poly((-11, -4), (-4, -12), (0, -2)), "#ffffff", o=70)

    # The moon: a true ellipse with the planet in its focus, slow when far and quick when near.
    e_, half_axis = 0.25, 178
    sweep = keyed((0, 0), (knock + 10, 180, "lin"), (END, 360))
    clock = (lambda f: 180 * smooth(0.5 * f / (knock + 14)) * 2 if f < knock + 14 else 180 + 180 * (1 - (1 - (f - knock - 14) / (END - knock - 14)) ** 1.9))

    def moon_at(f):
        m = math.radians(clock(f) + 180)
        a = m
        for _ in range(8):
            a -= (a - e_ * math.sin(a) - m) / (1 - e_ * math.cos(a))
        u, v = -half_axis * (math.cos(a) - e_), -half_axis * math.sqrt(1 - e_ * e_) * math.sin(a)
        return u * 0.74 + v * 0.60, -u * 0.68 + v * 0.62, v * 0.62

    def moon(name, front):
        l = t.layer(name, pivot=(0, 0), d=B(lambda f: (c[0] + moon_at(f)[0], c[1] + moon_at(f)[1]), 2), s=B(lambda f: (100 + 0.24 * moon_at(f)[2],) * 2, 4),
                    o=B(lambda f: 100 if (moon_at(f)[2] > 0) == front else 0, 1), r=K((0, 0), (END, 360)))
        l.fill(ell(0, 0, 33), "#3a3f78")
        l.fill(ell(0, 0, 26), rad((0, 0), 27, (0, "#e9edff"), (0.6, "#b9c2ee"), (1, "#7f8ad0")))
        for px, py, r in ((-9, -9, 6.5), (9, -3, 5), (-2, 11, 7.5), (13, 11, 3.5)):
            l.fill(ell(px, py, r), "#6d78bd")
            l.stroke(arc(px, py, r - 0.6, r - 0.6, 20, 160, 3), "#ffffff", 2.2, o=80)
    # Stardust knocked loose flies out from behind the ball.
    burst(t, None, (256, 256), 12, knock + 2, lambda g, i: (stars(15) if i % 3 == 0 else drops(8, "#8fe6ff", "#2f6fc0") if i % 3 == 1 else drops(7, "#ffd0a0", "#d9602a"))(g, i),
          power=222, up=0.85, spread_=345, dur=50, seed=5, stagger=0.6, fall=0.0)
    moon("moon behind", False)
    ring_half("ring back", 180)
    rocks("rock back", False)
    lean = (lambda f: -17 + 10 * reel(f) * math.sin(TAU * (f - knock - 20) / 46))
    ball = t.layer("ball", root)
    b = ell(*c, R)
    ball.stroke(b, "#7d2c12", 17)
    ball.fill(b, rad((204, 196), 236, (0, "#fff6c4"), (0.3, "#ffd267"), (0.58, "#f59b3a"), (0.82, "#d9602a"), (1, "#8c2a3c")))
    spin_null = t.null("axis", root, pivot=c, r=B(lean, 3))
    skin = t.layer("bands", spin_null).clip(b)
    yaw = keyed((0, 0), (20, 14, "in"), (knock + 10, 90, "go"), (150, 344), (END, 360))

    def belt(y0, h, col, o, amp, m, ph):
        rr = (lambda yy: math.sqrt(max(R * R - (yy - c[1]) ** 2, 0)) + 3)

        def edge_(f, yy, ph_):
            return [(c[0] + rr(yy) * math.sin(math.radians(a)), yy + 17 * math.cos(math.radians(a)) - 8 + amp * math.sin(math.radians(m * (a - yaw(f))) + ph_)) for a in range(-90, 91, 30)]

        def at(f):
            return Path([*spline(*edge_(f, y0, ph), closed=False).pts, *spline(*reversed(edge_(f, y0 + h, ph + 1.1)), closed=False).pts])
        skin.fill(Flex(at, (0, 10), (20, 5), (130, 10)), col, o=o)
    belt(118, 24, "#c94a2c", 80, 2.5, 3, 0.4)
    belt(166, 20, "#fff2c0", 85, 4, 3, 2.0)
    belt(206, 26, "#dd5b33", 78, 5, 2, 0.0)
    belt(262, 13, "#fff0b0", 80, 4, 3, 1.2)
    belt(294, 30, "#1f9fae", 78, 5, 2, 2.6)
    belt(346, 26, "#a83248", 78, 3, 3, 0.8)
    # Storms cross the face; the great one has an eye.
    for a0, yy, r, col, rim in ((-34, 300, 27, "#ff5a3c", "#fff0c0"), (120, 190, 17, "#fff6d0", "#e8763a"), (215, 250, 15, "#ffe08a", "#b8452a")):
        far = math.sqrt(R * R - (yy - c[1]) ** 2)
        lon = (lambda f, a0=a0: math.radians(a0 + yaw(f)))
        s = skin.group(pivot=(c[0], yy), d=B(lambda f, lon=lon, far=far: (far * math.sin(lon(f)), 14 * math.cos(lon(f)) - 6), 3), s=B(lambda f, lon=lon: (max(100 * math.cos(lon(f)), 0), 100), 3),
                       o=B(lambda f, lon=lon: 100 if math.cos(lon(f)) > 0.02 else 0, 1))
        s.fill(ell(c[0], yy, r * 1.62, r * 1.02), rim, o=90)
        s.fill(ell(c[0], yy, r * 1.34, r * 0.78), col)
        s.stroke(arc(c[0], yy, r * 0.9, r * 0.44, 150, 380, 4), mix(col, "#ffffff", 0.55), 3.6, o=90)
        s.fill(ell(c[0], yy, r * 0.42, r * 0.2), mix(col, "#7a1420", 0.55))
    light = t.layer("light", root).clip(b)
    light.fill(b, rad((200, 190), 240, (0, "#ffffff", 0.42), (0.28, "#ffffff", 0), (0.58, "#5a1430", 0), (1, "#3a0a34", 0.8)))
    # The ring throws its shadow on the ball, and wherever the ring goes the shadow goes.
    dim = t.layer("shadow of the ring", halo_).clip(b)
    cast = dim.group(pivot=c, d=B(lambda f: (0, 26 * (1 if flat(f) > 0 else -1) * min(1, abs(flat(f)) * 6)), 2), s=size)
    cast.fill(half(0, 262, 214), "#4a1030", o=34)
    light2 = t.layer("rim", root).clip(b)
    light2.stroke(arc(*c, R - 8, R - 8, -8, 92), "#ff8a5c", 10, o=75)
    light2.stroke(arc(*c, R - 10, R - 10, 180, 274, 5), "#fffce0", 8, o=90)
    light2.fill(ell(198, 178, 26, 15, -38), "#ffffff", o=62)
    t.layer("edge", root).stroke(b, lin((150, 150), (360, 380), "#c9601a", "#a03c1c", "#5e1c2c"), 8)
    ring_half("ring front", 0)
    rocks("rock front", True)
    moon("moon", True)

    spark(t, 196, 168, 0, 44, parent=root, dur=26)
    spark(t, 330, 330, 108, 42, parent=root)
    spark(t, 190, 176, 136, 42, parent=root, dur=38)
