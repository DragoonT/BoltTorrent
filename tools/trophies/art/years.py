"""Two years, three years, ten torrents saved, a hundred nights."""
from art import trophy
from art.beasts import drop, part, sea, sway
from art.nature import Few, Sparse, buoy, clump, cloud, limb, okmix, tuft, tween, wood
from acting import *  # noqa: F403


def lantern(t, parent, x, y, k=1.0, ph=0.0, length=26):
    """A small lamp that swings on its string and glows."""
    l = t.layer("lantern", parent, pivot=(x, y), r=B(lambda f: 9 * math.sin(TAU * (2 * f / END + ph)), 5), s=(100 * k, 100 * k))
    l.stroke(poly((x, y), (x, y + length), closed=False), "#3a1d10", 5)
    glow(l, (x, y + length + 20), 54, "#ffd66b", 0.8, opacity=B(lambda f: 78 + 22 * math.sin(TAU * (3 * f / END + ph)), 5))
    b = rrect(x - 13, y + length + 4, 26, 32, 9)
    l.stroke(b, GOLD.dark, 12)
    l.fill(b, rad((x - 3, y + length + 16), 24, (0, "#ffffff"), (0.4, "#fff0a0"), (1, "#ffb52e")))
    for yy in (y + length + 2, y + length + 38):
        l.stroke(poly((x - 9, yy), (x + 9, yy), closed=False), GOLD.dark, 10)
        l.stroke(poly((x - 9, yy), (x + 9, yy), closed=False), GOLD.fill[1], 3.6)
    return l


PINE = ("#0b4f4a", "#1c8069", "#3cb588", "#a4f0ac")


def blown(t, name, x, y, t0, life, to, colour, dark, k=1.0, seed=0, parent=None):
    """A leaf torn off by the wind: it turns over on its way to the point `to`, and is gone there."""
    def at(f):
        q = (f - t0) / life
        return lerp(x, to[0], q ** 0.8) + 14 * math.sin(q * 7 + seed), lerp(y, to[1], q ** 1.5) + 11 * math.sin(q * 8 + seed * 2)
    l = t.layer(name, parent, pivot=(0, 0), ip=t0, op=t0 + life, d=B(at, 4, t0, t0 + life), r=B(lambda f: 50 * seed + 380 * (f - t0) / life * (1 if seed % 2 else -1), 6, t0, t0 + life),
                s=B(lambda f: (100 * k * smooth((f - t0) / 5) * (1 - smooth((f - t0 - life + 9) / 9)),) * 2, 3, t0, t0 + life))
    q = leaf(0, 13, 0, 27, 16)
    l.stroke(q, dark, 7)
    l.fill(q, colour)
    return l


@trophy("veteran_2", fit=(0.945, (170, 494)))
def tree_house(t):
    """In its second year the oak has a tenant. A gust bends the tree to the ground, the house goes along and
    hops, and somebody opens the door to see what that was."""
    gust, free, land, look, shut = 25, 61, 86, 92, 137
    grass, bark, plank, roof = enamel("#58b947"), enamel("#8a5a34"), enamel("#d2924e"), enamel("#d8453a")
    base, tall = 432, 400

    bend_ = keyed((0, 0), (10, -3), (gust - 2, -14, "in"), (gust + 12, 58, "out"), (gust + 20, 52), (free, 57, "in"), (free + 12, -36, "out"), (land + 2, 16), (land + 15, -9), (land + 27, 4.5), (land + 40, -2), (land + 54, 0), (END, 0))

    def curve(f):
        """How far the tree is bent, in degrees at its top."""
        return bend_(f) + 2.4 * math.sin(f * 0.95) * during(f, gust + 6, free, 8) + 1.6 * math.sin(TAU * 2 * f / END) * calm(f, 16) * (1 - during(f, gust - 8, land + 30, 12))

    def bent(f, x, y):
        """Where a point of the upright tree is while it is bent, and how far it is turned there."""
        a, s, u = math.radians(curve(f)), base - y, x - 256
        k = a / tall
        if s <= 0 or abs(a) < 1e-4:
            return x, y, 0.0
        return 256 + (1 - math.cos(k * s)) / k + u * math.cos(k * s), base - math.sin(k * s) / k + u * math.sin(k * s), math.degrees(k * s)

    def on(path, tol=1.0):
        """A path of the tree that bends with it."""
        return Sparse(lambda f: path.map(lambda x, y: bent(f, x, y)[:2]), tol)

    shadow_of(t, 486, 184)
    hill = t.layer("hill")
    h = spline((48, 476, 0), (94, 432), (176, 406), (256, 398), (336, 406), (418, 432), (464, 476, 0), (256, 492))
    part(hill, h, grass, w=7, edge=7, ang=80, skirt=16)
    for i, (x, y) in enumerate(((98, 456), (156, 432), (196, 450), (372, 434), (412, 456))):
        g = hill.group(pivot=(x, y), r=Few(lambda f, i=i: 1.1 * curve(max(0, f - i)), 2))
        g.stroke(svg(f"M{x - 9} {y} L{x - 5} {y - 15} L{x} {y} L{x + 5} {y - 18} L{x + 10} {y}"), grass.dark, 5, o=75)

    def heap(name, cx, cy, rx, ry, seed, dl=0.0, n=9, lag=3):
        """A clump of the crown: it comes after the bough, and the wind combs it long."""
        def late(f):
            return max(0, f - lag)
        l = t.layer(name, pivot=(cx, cy), d=B(lambda f: tuple(a - b for a, b in zip(bent(late(f), cx, cy)[:2], (cx, cy))), 2),
                    r=B(lambda f: 0.85 * bent(late(f), cx, cy)[2] + 1.6 * math.sin(TAU * f / END + seed * 2) * calm(f) + 3.5 * math.sin(f * 1.05 + seed) * during(f, gust + 4, free + 4, 8), 2),
                    s=B(lambda f: (100 + 0.32 * abs(curve(late(f))) + 5 * settle(f, land + lag, 1, 14, 0.09) * calm(f), 100 - 0.30 * abs(curve(late(f))) - 5 * settle(f, land + lag, 1, 14, 0.09) * calm(f)), 2))
        clump(l, cx, cy, rx, ry, seed, n, [tone(c, dl) for c in PINE])
    heap("leaves back l", 146, 214, 78, 66, 3, -0.05, lag=5)
    heap("leaves back r", 360, 212, 78, 66, 7, -0.05, lag=5)
    heap("leaves l", 164, 140, 88, 70, 21, -0.012, lag=4)
    heap("leaves r", 344, 138, 84, 70, 25, -0.02, lag=4)

    tr = t.layer("trunk")
    trunk = spline((176, 436, 0), (208, 410), (220, 366), (222, 300), (230, 230), (256, 210), (282, 230), (290, 300), (292, 366), (304, 410), (336, 436, 0), (292, 426), (256, 440), (220, 426))
    boughs = [limb((240, 372, 17), (206, 322, 13), (168, 286, 10), (116, 258, 5)), limb((272, 372, 17), (306, 322, 13), (346, 286, 10), (398, 254, 5))]
    a, b = (190, 250), (350, 440)
    paths = [on(p) for p in (*boughs, trunk)]
    tr.stroke(paths, bark.dark, 16)
    hi, mid, lo = bark.fill
    for p in paths:
        tr.fill(p, lin(a, b, mix(hi, bark.hi, 0.35), hi, mid, lo, mix(lo, bark.dark, 0.3)))
    tr.stroke([on(q) for q in (spline((208, 416), (226, 372), (230, 318), closed=False), spline((190, 312), (160, 290), (124, 268), closed=False), spline((318, 318), (346, 296), (384, 272), closed=False))], bark.hi, 4, o=70)
    tr.stroke([on(q) for q in (spline((282, 400), (278, 366), (280, 330), closed=False), spline((236, 412), (244, 386), closed=False))], bark.dark, 5.5, o=65)

    # The floor of the house sits in the fork; everything of the house hangs on it.
    deck_at = (256, 288)
    deck = t.null("deck", pivot=deck_at, d=B(lambda f: tuple(p - q for p, q in zip(bent(f, *deck_at)[:2], deck_at)), 1), r=B(lambda f: 1.15 * bent(f, *deck_at)[2], 1))

    # Under it: a rope ladder, a swing and the sign with the year. They hang from the floor and keep to the vertical.
    def hang(name, x, y, world, step=2):
        return t.layer(name, deck, pivot=(x, y), r=B(lambda f: world(f) - 1.15 * bent(f, *deck_at)[2], step))
    ladder = keyed((0, 0), (12, 2), (gust, 5, "in"), (gust + 12, -46), (gust + 20, -34), (gust + 28, -44), (free - 2, -36, "in"), (free + 13, 34), (land + 6, -20), (land + 21, 11), (land + 36, -5), (land + 52, 0), (END, 0))
    ld = hang("ladder", 256, 290, lambda f: ladder(f))
    ropes = [spline((x, 290), (x - 2, 340), (x + 1, 396), closed=False) for x in (238, 274)]
    ld.stroke(ropes, "#5a3410", 12)
    for i in range(5):
        y = 312 + i * 20
        rung = poly((234, y), (278, y), closed=False)
        ld.stroke(rung, plank.dark, 16)
        ld.stroke(rung, plank.fill[0], 6.5)
    ld.stroke(ropes, "#f0d09a", 4.5)
    sign = keyed((0, 0), (9, -4), (gust, 8, "in"), (gust + 14, -64), (gust + 22, -46), (gust + 30, -60), (free - 1, -50, "in"), (free + 13, 40), (land + 6, -27), (land + 21, 16), (land + 36, -8), (land + 52, 0), (END, 0))
    sn = hang("sign", 158, 292, sign)
    for x in (142, 174):
        sn.stroke(poly((x, 290), (x, 326), closed=False), "#5a3410", 9)
        sn.stroke(poly((x, 290), (x, 326), closed=False), "#f0d09a", 3.4)
    part(sn, rrect(128, 322, 60, 50, 9), plank, w=5, edge=4, ang=60)
    two = text("2", FONT, 46, 158, 347, 0)
    sn.stroke(two, plank.dark, 11)
    sn.fill(two, lin((144, 330), (172, 366), *GOLD.fill[1:6]))

    # The house: it slides up its floor in the gust, is thrown off it when the tree whips back, and drops.
    hop = keyed((0, 0), (free + 3, 0, "out"), (free + 13, -34), (free + 15, -34, "in"), (land, 0, "out"), (land + 5, -9, "in"), (land + 10, 0), (END, 0))
    roll = keyed((0, 0), (gust, 0, "in"), (gust + 13, 5), (free, 4), (free + 12, 15), (land, -5), (land + 8, 3), (land + 18, -1), (land + 26, 0), (END, 0))
    slide = keyed((0, 0), (gust, 0, "in"), (gust + 14, 8), (free, 7), (free + 13, -8), (land, 0), (END, 0))
    slam = shut + 8
    house = pose(t, "house", deck, (256, 280), d=lambda f: (slide(f), hop(f)), r=roll,
                 squash=lambda f: 0.10 * settle(f, land, 1, 15, 0.12) * calm(f) - 0.06 * during(f, free + 2, land, 7) + 0.025 * settle(f, slam, 1, 11, 0.16) * calm(f), step=1)

    lit = [keyed((0, 0), (at, 0), (at + 4, 1), (at + 7, 0.35), (at + 10, 1), (off, 1), (off + 6, 0), (END, 0)) for at, off in ((gust + 12, 156), (gust + 21, 150), (land - 16, slam + 2))]
    glows = t.layer("glow", house, o=Few(lambda f: 100 * lit[0](f), 4))
    glow(glows, (256, 220), 172, "#ffd45c", 0.62)
    hs = t.layer("house", house)
    wall = poly((174, 168), (338, 168), (332, 280), (180, 280), r=5)
    part(hs, wall, plank, w=7, edge=6)
    for y in (192, 214, 236, 258):
        hs.stroke(poly((180, y), (333, y), closed=False), plank.dark, 4.5, o=55)
    hs.fill(wall, lin((256, 160), (256, 216), (0, "#4a1430", 0.55), (1, "#4a1430", 0)))
    # The doorway, and the light that falls out of it.
    door = join(arc(290, 226, 27, 29, 180, 360, 5), poly((317, 279), (263, 279), closed=False))
    inside = t.layer("inside", house)
    inside.stroke(door, plank.dark, 14)
    inside.fill(door, Few(lambda f: mix("#3a1a10", "#ffcf4d", lit[2](f)), 6))
    inside.fill(door, rad((290, 262), 70, (0, "#ffffff", 0.75), (0.5, "#fff0a0", 0.3), (1, "#ff9a1f", 0)), o=Few(lambda f: 100 * lit[2](f), 4))

    # The tenant: a squirrel in a nightcap. It comes up in the doorway, leans out, looks both ways and is gone.
    up = keyed((0, 66), (look, 66, "out"), (look + 9, -6), (look + 15, 0), (shut - 6, 0, "in"), (shut + 1, 66), (END, 66))
    out_ = keyed((0, 0), (look + 8, 0), (look + 18, 1), (look + 22, 0.92), (shut - 10, 1, "in"), (shut - 4, 0), (END, 0))
    side = keyed((0, 0), (look + 8, 0), (look + 17, -1), (look + 26, -1), (look + 32, 1), (look + 40, 1), (shut - 4, 0), (END, 0))
    wide = keyed((0, 1), (look + 27, 1), (look + 29, 0.1), (look + 32, 1), (shut - 9, 1), (shut - 6, 1.2), (END, 1.2))
    fur, cap_ = enamel("#e07f35"), enamel("#3f7be8")

    def squirrel(l, ip, op):
        g = l.group(pivot=(290, 262), d=B(lambda f: (-10 * out_(f) + 13 * side(f) * out_(f), up(f) - 3 * out_(f)), 2, ip, op), r=B(lambda f: 11 * side(f) * out_(f), 2, ip, op),
                    s=B(lambda f: (100 + 26 * out_(f),) * 2, 2, ip, op))
        for sx in (-1, 1):
            ear = Path([(290 + sx * 8, 226, 290 + sx * 8, 226, 290 + sx * 10, 214), (290 + sx * 21, 202) * 3, (290 + sx * 24, 232, 290 + sx * 26, 218, 290 + sx * 24, 232)])
            g.stroke(ear, fur.dark, 11)
            g.fill(ear, fur.fill[1])
        head = spline((290, 217), (311, 224), (317, 242), (308, 258), (290, 263), (272, 258), (263, 242), (269, 224))
        g.stroke(head, fur.dark, 12)
        g.fill(head, lin((270, 218), (310, 262), *fur.fill))
        face = g.group(d=B(lambda f: (5 * side(f), 0), 2, ip, op))
        face.fill([ell(281, 250, 11, 9), ell(299, 250, 11, 9)], "#ffe6c4")
        for sx in (-1, 1):
            e = face.group(pivot=(290 + sx * 11, 237), s=B(lambda f: (100, 100 * wide(f)), 2, ip, op))
            e.fill(ell(290 + sx * 11, 237, 7.6, 8.6), "#2a1420")
            e.fill(ell(290 + sx * 11 - 2.4, 233.6, 3), "#ffffff")
        face.fill(ell(290, 245, 4.4, 3.2), "#7a2a24")
        face.fill(rrect(286, 252, 8, 8, 2), "#ffffff")
        face.stroke(poly((290, 252), (290, 260), closed=False), "#c98f6a", 1.6)
        cap = spline((268, 226, 0), (278, 206), (300, 196), (326, 206), (332, 226, 0), (318, 216), (312, 226, 0), (290, 219))
        tip = g.group(pivot=(300, 206), r=B(lambda f: -14 * settle(f, look + 6, 1, 18, 0.07) - 16 * side(f), 2, ip, op))
        tip.stroke(cap, cap_.dark, 11)
        tip.fill(cap, lin((270, 200), (330, 230), *cap_.fill))
        g.stroke(spline((268, 225), (290, 217), (312, 225), closed=False), cap_.dark, 16)
        g.stroke(spline((268, 225), (290, 217), (312, 225), closed=False), "#ffffff", 7.5)
        tip.stroke(ell(332, 228, 6), cap_.dark, 9)
        tip.fill(ell(332, 228, 6), "#ffffff")
    for ip, op in ((look, look + 9), (shut - 5, shut + 2)):
        who = t.layer("who", house, ip=ip, op=op)
        who.clip(door)
        squirrel(who, ip, op)

    fr = t.layer("frame", house)
    # The door leaf turns out on its hinges; it is thrown open by the landing and pulled to at the end.
    swing_ = keyed((0, 1), (land - 1, 1, "out"), (land + 7, -0.72), (land + 14, -0.46), (land + 22, -0.58), (shut - 1, -0.52, "in"), (slam, 1), (END, 1))
    leaf_ = fr.group(pivot=(317, 250), s=B(lambda f: (100 * (swing_(f) if abs(swing_(f)) > 0.06 else 0.06), 100), 1))
    leaf_.stroke(door, plank.dark, 14)
    leaf_.fill(door, lin((264, 200), (316, 288), "#c8743c", "#9a4d24", "#6e3014"))
    leaf_.stroke([poly((281, 202), (281, 276), closed=False), poly((299, 202), (299, 276), closed=False)], "#4d1f0c", 4, o=70)
    leaf_.fill(ell(273, 246, 5), GOLD.fill[1])
    pane = rrect(192, 206, 48, 46, 8)
    fr.stroke(pane, plank.dark, 16)
    fr.fill(pane, Few(lambda f: mix("#31508c", "#ffd451", lit[0](f)), 6))
    fr.fill(pane, rad((214, 232), 36, (0, "#ffffff", 0.9), (1, "#ffe27a", 0)), o=Few(lambda f: 100 * lit[0](f), 4))
    fr.fill(poly((196, 226), (214, 208), (226, 208), (196, 240)), "#ffffff", o=26)
    fr.stroke([poly((216, 208), (216, 250), closed=False), poly((194, 229), (238, 229), closed=False)], plank.dark, 6)
    box = rrect(184, 252, 64, 13, 5)
    part(fr, box, roof, w=4, edge=3, ang=80, skirt=12)
    gable = poly((256, 84), (352, 170), (160, 170), r=4)
    fr.stroke(gable, plank.dark, 13)
    fr.fill(gable, lin((170, 100), (340, 170), *plank.fill))
    fr.fill(gable, lin((256, 92), (256, 150), (0, "#4a1430", 0.5), (1, "#4a1430", 0)))
    fr.stroke(ell(256, 144, 14), plank.dark, 11)
    fr.fill(ell(256, 144, 14), Few(lambda f: mix("#31508c", "#fff0a0", lit[1](f)), 6))
    fr.stroke([poly((256, 131), (256, 157), closed=False), poly((243, 144), (269, 144), closed=False)], plank.dark, 4)
    # The roof lifts at its edges in the wind and claps down again.
    top = t.layer("roof", house, pivot=(256, 120), d=B(lambda f: (0, -5 * during(f, gust + 6, free, 8) * (0.6 + 0.4 * math.sin(f * 1.3)) - 9 * during(f, free + 4, land + 2, 6)), 2),
                  r=B(lambda f: 2.2 * math.sin(f * 1.1) * during(f, gust + 6, free, 8), 2))
    slabs = poly((256, 62), (382, 168), (366, 194), (256, 104), (146, 194), (130, 168), r=6)
    part(top, slabs, roof, w=7, edge=6)
    for sx in (-1, 1):
        for k in (0.2, 0.4, 0.6, 0.8):
            x, y = 256 + sx * lerp(0, 118, k), lerp(83, 181, k)
            top.stroke(poly((x + sx * 9, y - 12), (x - sx * 6, y + 11), closed=False), roof.dark, 4.5, o=60)
    part(top, ell(256, 62, 10), GOLD, w=4, edge=0.1, hi=0, lo=0, skirt=12)

    for ip, op in ((look + 9, shut - 5),):
        squirrel(t.layer("who", house, ip=ip, op=op), ip, op)

    dk = t.layer("deck", deck)
    part(dk, rrect(136, 278, 240, 22, 8), bark, w=6, edge=5, ang=80)
    dk.stroke([poly((x, 283), (x, 296), closed=False) for x in (176, 216, 256, 296, 336)], bark.dark, 4, o=60)
    for x0, x1 in ((144, 170), (342, 368)):
        rail = [poly((x0, 250), (x0, 280), closed=False), poly((x1, 250), (x1, 280), closed=False), poly((x0 - 4, 250), (x1 + 4, 250), closed=False)]
        dk.stroke(rail, plank.dark, 15)
        dk.stroke(rail, plank.fill[0], 5.5)
    heap("leaves low l", 110, 258, 50, 42, 31, 0.012, 7, 6)
    heap("leaves low r", 398, 256, 50, 42, 35, 0.0, 7, 6)

    swing = keyed((0, 0), (9, 5), (gust, 12, "in"), (gust + 13, -99), (gust + 21, -74), (gust + 29, -93), (free - 1, -78, "in"), (free + 14, 52), (land + 8, -40), (land + 24, 25), (land + 40, -13), (land + 55, 6), (END - 2, 0), (END, 0))
    sg = hang("swing", 354, 292, swing)
    for x in (338, 370):
        sg.stroke(poly((x, 290), (x, 378), closed=False), "#5a3410", 11)
        sg.stroke(poly((x, 290), (x, 378), closed=False), "#f0d09a", 4.5)
    part(sg, rrect(324, 374, 60, 15, 6), roof, w=5, edge=3, ang=80, skirt=14)

    rnd = random.Random(8)
    greens = ("#5fcf98", "#a4f0ac", "#2fa57c")
    for i in range(20):
        # Torn off by the gust; the first go early, from the side the wind comes from.
        x, y = 80 + 19 * i, 90 + 150 * rnd.random()
        t0 = round(gust + 3 + 1.1 * i)
        blown(t, "leaf", x, y, t0, 24 + i % 4 * 3, (min(478, x + 150 + 70 * rnd.random()), min(440, y + 60 + 150 * rnd.random())), greens[i % 3], PINE[0], 1.0, i)
    for i in range(9):
        # And shaken out of the crown when it whips back.
        x, y = 120 + 32 * i, 110 + (i * 53) % 90
        blown(t, "leaf", x - 30, y, free + 12 + i, 44 + i % 3 * 5, (x - 60 + 30 * rnd.random(), 400 + 50 * rnd.random()), greens[i % 3], PINE[0], 0.95, i + 3)
    spark(t, 214, 208, gust + 14, 40, parent=house, dur=26)
    spark(t, 150, 108, 2, 36, dur=26)
    spark(t, 344, 96, slam + 4, 42, dur=30)
    spark(t, 256, 60, slam - 2, 36, dur=30, parent=house)


@trophy("veteran_3", fit=(0.95, (256, 250)))
def golden_tree(t):
    """In its third year it does not need the ground any more."""
    back = t.layer("halo", pivot=(256, 190), s=B(lambda f: (100 + sway(5, 2)(f),) * 2, 6))
    glow(back, (256, 190), 250, "#ffc93a", 0.45)
    isle = t.null("isle", pivot=(256, 300), d=B(lambda f: (0, 10 * math.sin(TAU * f / END)), 5), r=B(lambda f: 1.2 * math.sin(TAU * f / END + 1.2), 6))
    rock, grass, bark = enamel("#7d7396"), enamel("#58b947"), enamel("#9a5f30")
    for x, y, r, ph in ((96, 424, 15, 0.1), (424, 424, 18, 0.5), (150, 470, 10, 0.75)):
        # Crumbs of the rock that hang beside it.
        g = t.layer("crumb", pivot=(x, y), d=B(lambda f, ph=ph: (0, 13 * math.sin(TAU * (f / END + ph))), 5), r=B(lambda f, ph=ph: 12 * math.sin(TAU * (f / END + ph + 0.2)), 6))
        part(g, poly((x - r, y - r * 0.5), (x - r * 0.2, y - r), (x + r, y - r * 0.4), (x + r * 0.5, y + r * 0.8), (x - r * 0.5, y + r * 0.7), r=3), rock, w=4, edge=3, skirt=12)
    rk = t.layer("rock", isle)
    cone = poly((78, 356), (434, 356), (404, 398, 10), (352, 412, 8), (330, 452, 10), (284, 462, 8), (256, 500, 8), (232, 462, 8), (186, 446, 10), (160, 406, 8), (106, 396, 10))
    part(rk, cone, rock, w=7, edge=7)
    for q, o in ((poly((150, 372), (196, 372), (184, 430)), 27), (poly((300, 372), (356, 372), (322, 438)), 21), (poly((226, 380), (270, 380), (252, 470)), 18)):
        rk.fill(q, "#ffffff", o=o)
    for q in (poly((204, 372), (192, 410), (206, 438), closed=False), poly((292, 376), (300, 420), (282, 452), closed=False)):
        rk.stroke(q, rock.dark, 6, o=70)
    gr = t.layer("grass", isle)
    top = spline((62, 350, 0), (100, 322), (180, 308), (256, 304), (332, 308), (412, 322), (450, 350, 0), (420, 372), (392, 358), (360, 378), (322, 362), (284, 382), (246, 364),
                 (206, 380), (168, 362), (130, 376), (96, 362))
    part(gr, top, grass, w=7, edge=7, ang=80, skirt=16)
    # A pool at the lip of the waterfall.
    gr.fill(ell(341, 343, 49, 11), "#2ec7ff")
    gr.stroke(arc(341, 343, 36, 7, 180, 328), "#b2ffff", 5)
    # A spring that runs over the edge.
    w = t.layer("water", isle)
    fall = spline((352, 336), (388, 334), (408, 352), (412, 404), (414, 470, 0), (370, 470, 0), (372, 404), (368, 356))
    down = ((0, 336), (0, 468))
    w.stroke(fall, lin(*down, (0, "#1c6fc4", 1), (0.55, "#1c6fc4", 1), (0.9, "#1c6fc4", 0.0), (1, "#1c6fc4", 0.0)), 13)
    w.fill(fall, lin(*down, (0, "#e9fbff", 1), (0.35, "#6cc6ff", 1), (0.6, "#8fdcff", 0.9), (0.92, "#d8f6ff", 0.0), (1, "#d8f6ff", 0.0)))
    for dx in (-9, 3, 14):
        w.stroke(spline((372 + dx * 0.6, 346), (388 + dx, 372), (391 + dx, 430), closed=False), lin(*down, (0, "#ffffff", 0.9), (0.5, "#ffffff", 0.7), (0.8, "#ffffff", 0.0), (1, "#ffffff", 0.0)), 4)
    for i in range(6):
        # Where it ends in the air it is only spray.
        t0 = (i * 29) % 138
        mote(t, [(386 + 5 * (i % 4), 420), (378 + 9 * (i % 4), 446), (372 + 13 * (i % 4), 466)], t0, t0 + 38, 5 + i % 3, ("#e9fbff", "#8fdcff")[i % 2], parent=isle)
    for i in range(4):
        t0 = i * 45
        g = t.layer("stream", isle, pivot=(0, 0), ip=t0, op=min(END, t0 + 45), d=K((t0, (378 + 6 * (i % 3), 350), "in"), (t0 + 45, (384 + 5 * (i % 3), 436))),
                    o=K((t0, 0, "out"), (t0 + 10, 95, "in"), (t0 + 45, 0)))
        g.stroke(poly((0, 0), (1, 22), closed=False), "#ffffff", 5)
    tree = t.null("tree", isle, pivot=(256, 340), r=B(sway(1.3, 1, 0.1), 6))
    tuft(t, tree, "gold back l", 130, 176, 74, "#e08a1c", 0.5)
    tuft(t, tree, "gold back r", 384, 178, 76, "#d97f14", 1.6)
    tuft(t, tree, "gold back m", 256, 84, 78, "#e8981f", 2.8)
    tr = t.layer("trunk", tree)
    trunk = spline((166, 356, 0), (206, 330), (214, 280), (190, 222), (150, 186, 0), (172, 172, 0), (224, 206), (250, 216), (262, 168, 0), (284, 168, 0), (288, 216), (322, 198),
                   (350, 172, 0), (370, 188, 0), (318, 246), (302, 286), (308, 330), (350, 356, 0), (300, 346), (256, 364), (212, 346))
    part(tr, trunk, bark, w=7, edge=6, ang=15, skirt=16)
    three = text("3", FONT, 58, 257, 290, 0)
    tr.stroke(three, bark.dark, 13)
    tr.fill(three, lin((240, 270), (276, 312), *GOLD.fill[1:6]))
    tuft(t, tree, "gold l", 160, 122, 78, "#ffb52e", 3.7, 1.2)
    tuft(t, tree, "gold r", 356, 124, 80, "#f9a825", 4.9, 1.2)
    tuft(t, tree, "gold m", 256, 148, 74, "#ffcf45", 6.1, 1.3)
    for x, y, k, ph in ((118, 206, 0.9, 0.0), (206, 196, 0.8, 0.35), (312, 200, 0.85, 0.6), (404, 208, 0.9, 0.85)):
        lantern(t, tree, x, y, k, ph, 20)
    for i in range(10):
        t0 = (i * 37) % 112
        x = 110 + (i * 83) % 292
        pts = [(x + 22 * math.sin(k * 5 + i), 170 + (i * 29) % 60 + 170 * k) for k in (0, 0.25, 0.5, 0.75, 1)]

        def gold_leaf(g, i=i):
            q = g.group(r=B(lambda f, i=i: 70 * math.sin(f * 0.09 + i), 6))
            p = leaf(0, 11, 0, 24, 14)
            q.stroke(p, "#8a4405", 8)
            q.fill(p, ("#ffd84f", "#ff9d2e", "#fff0a0")[i % 3])
        mote(t, pts, t0, t0 + 66, parent=isle, shape=gold_leaf)
    spark(t, 170, 92, 4, 44, parent=tree, tint="#fff0a0")
    spark(t, 340, 96, 60, 40, parent=tree, tint="#fff0a0")
    spark(t, 256, 150, 112, 46, parent=tree, tint="#fff0a0")
    spark(t, 100, 336, 138, 34, parent=isle)


@trophy("rescuer_10", fit=(0.88, (252, 256)))
def helicopter(t):
    """The life-ring had to learn to fly."""
    red, steel = enamel("#ee3340"), SILVER
    white = Mat(red.line, ["#ffffff", "#f2f5fb", "#cfd8e8"], "#ffffff", "#8592b3")
    for x, y, w_, t0 in ((40, 120, 90, 10), (400, 330, 80, 60), (60, 300, 70, 110)):
        g = t.layer("wind", pivot=(0, 0), ip=t0, op=t0 + 50, d=K((t0, (60, 0), "soft"), (t0 + 50, (-60, 0))), o=K((t0, 0, "out"), (t0 + 14, 75, "in"), (t0 + 50, 0)))
        g.stroke(poly((x, y), (x + w_, y), closed=False), "#cfe0f5", 7)
    fly = t.null("fly", pivot=(256, 200), d=B(lambda f: (8 * math.sin(TAU * f / END), 9 * math.sin(TAU * 2 * f / END + 0.8)), 4), r=B(lambda f: -4 + 3.2 * math.sin(TAU * f / END + 0.9), 5))
    # The rope, and the ring on it, a little behind in every swing.
    rp = t.null("rope", fly, pivot=(236, 268), r=B(lambda f: 9 * math.sin(TAU * f / END - 0.6), 4))
    r_ = t.layer("rope", rp)
    r_.stroke(poly((236, 262), (236, 372), closed=False), "#5a3a18", 14)
    r_.stroke(poly((236, 262), (236, 372), closed=False), "#f3d9a4", 5.5)
    c = (236, 424)
    ring_ = [ell(*c, 58), ell(*c, 28).reverse()]
    r_.stroke(ring_, "#7a0f1c", 15)
    r_.fill(ring_, lin((190, 380), (280, 470), "#ffffff", "#f2f5fb", "#cfd8e8"))
    for i in range(4):
        a0, a1 = 45 + 90 * i - 24, 45 + 90 * i + 24
        r_.fill(join(arc(*c, 58, 58, a0, a1, 3), arc(*c, 28, 28, a1, a0, 3)), lin((190, 380), (280, 470), *red.fill))
    r_.fill(ring_, rad(c, 58, (0.48, "#3a0a18", 0.5), (0.62, "#3a0a18", 0.05), (0.76, "#ffffff", 0.3), (0.88, "#3a0a18", 0.0), (1, "#3a0a18", 0.45)))
    r_.stroke(arc(*c, 47, 47, 190, 286, 5), "#ffffff", 6, o=85)
    r_.stroke(ring_, "#7a0f1c", 6)
    part(r_, ell(236, 366, 12), GOLD, w=4, edge=0.1, hi=0, lo=0, skirt=12)
    tl = t.layer("boom", fly)
    part(tl, poly((436, 152), (452, 84, 10), (486, 78, 10), (478, 156), r=4), red, w=6, edge=5)
    part(tl, spline((296, 168, 0), (380, 160), (462, 138, 0), (470, 160, 0), (388, 204), (300, 246, 0), k=0.4), red, w=7, edge=6)
    tl.fill(text("10", FONT, 26, 388, 180, -1), "#ffffff")
    rot2 = t.layer("tail rotor", fly, pivot=(464, 112), r=K((0, 0, "lin"), (END, 360 * 9)))
    rot2.fill(ell(464, 112, 36), "#dfe8f7", o=26)
    for a in (0, 90):
        p = rrect(430, 106, 68, 12, 6).rot(a, (464, 112))
        rot2.stroke(p, steel.dark, 8)
        rot2.fill(p, "#e6edf5")
    part(tl, ell(464, 112, 9), GOLD, w=4, edge=0.1, hi=0, lo=0, skirt=10)
    sk = t.layer("skids", fly)
    for x0, x1 in ((176, 160), (272, 284)):
        sk.stroke(poly((x0, 262), (x1, 300), closed=False), steel.dark, 19)
        sk.stroke(poly((x0, 262), (x1, 300), closed=False), steel.fill[1], 7)
    skid = spline((86, 284), (106, 302), (150, 304), (324, 304), closed=False)
    sk.stroke(skid, steel.dark, 25)
    sk.stroke(skid, lin((0, 294), (0, 312), *steel.fill[:6]), 11)
    b = t.layer("body", fly)
    hull = spline((206, 124), (282, 132), (326, 170), (326, 222), (280, 266), (200, 276), (124, 264), (84, 222), (98, 166), (144, 132))
    part(b, hull, red, w=8, edge=9)
    low = t.layer("belly", fly)
    low.clip(hull.inset(4))
    low.fill(poly((60, 226), (350, 214), (350, 300), (60, 300)), lin((0, 214), (0, 280), *white.fill))
    low.stroke(poly((60, 226), (350, 214), closed=False), GOLD.fill[1], 8)
    b2 = t.layer("windows", fly)
    win = spline((92, 206), (106, 164), (150, 140), (196, 136), (200, 210), (150, 222), (100, 222))
    side = rrect(220, 146, 56, 58, 14)
    for q in (win, side):
        b2.stroke(q, red.dark, 14)
        b2.fill(q, lin((q.bbox()[0], 140), (q.bbox()[2], 220), "#d8f6ff", "#6cc6ff", "#1f6fd8"))
    b2.stroke(spline((116, 198), (126, 168), (156, 152), closed=False), "#ffffff", 9, o=85)
    b2.stroke(poly((234, 190), (258, 158), closed=False), "#ffffff", 7, o=75)
    cross = poly((272, 220), (284, 220), (284, 232), (296, 232), (296, 244), (284, 244), (284, 256), (272, 256), (272, 244), (260, 244), (260, 232), (272, 232), r=2)
    b2.fill(cross, "#e0222f")
    b2.stroke(hull, lin((90, 130), (326, 270), *red.line), 8)
    lamp = t.layer("lamp", fly)
    beam = lamp.group(pivot=(206, 280), r=B(wave(19, 1, 0.08, 26), 4))
    beam.fill(poly((196, 279), (216, 279), (283, 456), (129, 456)),
              lin((206, 280), (206, 455), (0, "#fff8b5", 0.76), (1, "#ffe586", 0)))
    glow(lamp, (206, 284), 40, "#ffd23f", 0.9, opacity=B(lambda f: 100 * smooth(math.sin(TAU * 5 * f / END) * 2), 3))
    part(lamp, ell(206, 280, 11, 9), enamel("#ffb52e"), w=4, edge=0.1, hi=0, lo=0, skirt=11)
    mast = t.layer("mast", fly)
    part(mast, poly((180, 108), (238, 108), (256, 136), (162, 136), r=8), steel, w=6, edge=4)
    mast.stroke(poly((209, 66), (209, 108), closed=False), steel.dark, 26)
    mast.stroke(poly((209, 66), (209, 108), closed=False), lin((200, 0), (218, 0), *steel.fill[:6]), 12)
    # Project four tapered blades in the tilted rotor plane. Rotating a group
    # inside that plane preserves their width even when looking down a blade.
    bl = t.layer("rotor", fly)
    plane = bl.group(pivot=(209, 66), s=(100, 13))
    plane.fill(ell(209, 66, 204), "#d2edff", o=20)
    plane.stroke(ell(209, 66, 204), "#e4faff", 4, o=46)
    hub = plane.group(pivot=(209, 66), r=K((0, 0, "lin"), (END, 360 * 7)))
    for i in range(4):
        blade = hub.group(pivot=(209, 66), r=i*90)
        blade.fill(join(arc(209, 66, 192, 192, -49, -3), arc(209, 66, 50, 50, -3, -49)),
                   "#cae7ff", o=35)
        blade.fill(poly((207, 52), (399, 40), (407, 88), (207, 77), r=7), "#eaf6ff")
        blade.fill(poly((362, 42), (389, 41), (394, 87), (366, 85)), "#ff9536")
    part(bl, ell(209, 64, 18, 13), GOLD, w=5, edge=3, skirt=13)
    for a, e in ((20, 60), (116, 154)):
        shine(b2, hull, hull.bbox(), a, e, 0.45)
    spark(t, 134, 160, 6, 42, parent=fly)
    spark(t, 300, 156, 76, 36, parent=fly)
    spark(t, 204, 388, 128, 40, parent=rp)


@trophy("night_100", fit=(0.97, (256, 490)))
def lighthouse(t):
    """A hundred nights the light did not go out."""
    sky = t.layer("sky")
    glow(sky, (256, 230), 250, "#6f8cff", 0.35)
    sky.fill(ell(256, 236, 206), rad((256, 130), 320, (0, "#4a5fb8"), (0.55, "#2a3a80"), (1, "#1a2454")))
    sky.stroke(ell(256, 236, 202), "#8aa0e0", 5, o=50)
    for i, (x, y, r) in enumerate(((110, 180, 5), (160, 96, 6), (376, 110, 5), (420, 220, 5), (330, 64, 4), (92, 268, 4), (412, 300, 4))):
        g = sky.group(pivot=(x, y), s=B(lambda f, i=i: (70 + 50 * math.sin(TAU * (2 * f / END + i * 0.3)),) * 2, 6))
        g.fill(spark_path(r * 3).move(x, y), "#e9f0ff")
    aurora(t, 236, 199, "#39ffe3")
    lamp = (256, 118)
    turn = (lambda f: TAU * (f / END + 0.06))

    def beam(name, j, front):
        """One of two beams: long to the side, short and wide when it looks at us. The layer
        shortens it, so its light always fades out at its very end."""
        def a(f):
            return turn(f) + math.pi * j

        def shape(f, k=1.0):
            x, z = math.cos(a(f)), math.sin(a(f))
            far, half = 232, (30 + 30 * abs(x) + 26 * max(z, 0)) * k
            y = lamp[1] + 26 * max(z, 0)
            return poly((lamp[0], lamp[1] - 9 * k), (lamp[0] + far, y - half), (lamp[0] + far, y + half), (lamp[0], lamp[1] + 9 * k))
        def short(f):
            x = math.cos(a(f))
            return 100 * math.copysign(max(abs(x), 0.03), x), 100

        l = t.layer(name, pivot=lamp, s=B(short, 2), o=B(lambda f: 100 if (math.sin(a(f)) > 0) == front else 0, 1))
        o = B(lambda f: 62 + 30 * max(math.sin(a(f)), 0), 4)
        l.fill(Morph(shape, 2), rad(lamp, 232, (0, "#fff6c0", 0.95), (0.35, "#ffe26b", 0.62), (0.7, "#ffd23f", 0.26), (0.98, "#ffd23f", 0.0), (1, "#ffd23f", 0.0)), o=o)
        l.fill(Morph(lambda f: shape(f, 0.5), 2), rad(lamp, 232, (0, "#ffffff", 0.95), (0.45, "#fff3b0", 0.5), (0.95, "#fff3b0", 0.0), (1, "#fff3b0", 0.0)), o=o)
    beam("beam back", 0, False)
    beam("beam back", 1, False)
    sea(t, "sea back", 408, 8, 3, 0.6, enamel("#2554b0"), deep=40, x0=52, x1=460, foam=False)
    rock = enamel("#6f6a88")
    rk = t.layer("rock")
    part(rk, spline((136, 474, 0), (150, 426, 0), (186, 400, 0), (220, 388, 0), (292, 388, 0), (330, 404, 0), (364, 432, 0), (380, 474, 0), k=0.3), rock, w=7, edge=6)
    for q in (poly((190, 404), (204, 434), (190, 460), closed=False), poly((316, 402), (304, 430), (322, 456), closed=False)):
        rk.stroke(q, rock.dark, 6, o=70)
    red = enamel("#e8313d")
    tw = t.layer("tower")
    tower = poly((214, 172), (298, 172), (320, 396, 10), (192, 396, 10))
    tw.stroke(tower, red.dark, 16)
    tw.fill(tower, lin((196, 0), (316, 0), "#cfc0b8", "#ffffff", "#ffffff", "#f0e4da", "#cdb8ac", "#a8938a"))
    bands = t.layer("bands")
    bands.clip(tower)
    for y in (204, 284, 364):
        bands.fill(join(arc(256, y, 80, 12, 180, 0, 6), arc(256, y + 40, 80, 12, 0, 180, 6)), lin((196, 0), (316, 0), "#b81526", "#ff6a68", "#f0323e", "#e0222f", "#a30d1e", "#7a0f1c"))
    bands.fill(tower, lin((0, 172), (0, 396), (0, "#1d1426", 0.35), (0.14, "#1d1426", 0.0), (0.8, "#1d1426", 0.0), (1, "#1d1426", 0.3)))
    e = t.layer("tower edge")
    e.stroke(tower, red.dark, 7)
    for x, y in ((262, 262), (250, 344)):
        q = join(arc(x, y, 10, 11, 180, 360, 4), poly((x + 10, y + 18), (x - 10, y + 18), closed=False))
        e.stroke(q, red.dark, 9)
        e.fill(q, B(lambda f, y=y: mix("#ffc93a", "#fff6c0", 0.5 + 0.5 * math.sin(TAU * 2 * f / END + y)), 6))
    g = t.layer("gallery")
    part(g, poly((196, 160), (316, 160), (304, 182), (208, 182), r=5), GOLD, w=6, edge=5, ang=80)
    for x in (204, 230, 256, 282, 308):
        g.stroke(poly((x, 138), (x, 162), closed=False), GOLD.dark, 10)
        g.stroke(poly((x, 138), (x, 162), closed=False), GOLD.fill[1], 3.6)
    room = rrect(224, 88, 64, 72, 6)
    g.stroke(room, GOLD.dark, 14)
    g.fill(room, rad(lamp, 54, (0, "#ffffff"), (0.4, "#fff3a0"), (1, "#ffb52e")))
    for x in (240, 272):
        g.stroke(poly((x, 90), (x, 158), closed=False), GOLD.dark, 5)
    g.stroke(poly((200, 138), (312, 138), closed=False), GOLD.dark, 15)
    g.stroke(poly((200, 138), (312, 138), closed=False), lin((200, 0), (312, 0), *GOLD.fill), 6.5)
    part(g, spline((212, 92, 0), (222, 58), (256, 42), (290, 58), (300, 92, 0)), red, w=6, edge=5)
    g.stroke(poly((256, 42), (256, 18), closed=False), GOLD.dark, 13)
    part(g, ell(256, 16, 9), GOLD, w=4, edge=0.1, hi=0, lo=0, skirt=11)
    flash = (lambda f: abs(math.sin(turn(f))) ** 5)
    fl = t.layer("flash", pivot=lamp, s=B(lambda f: (62 + 64 * flash(f),) * 2, 3), o=B(lambda f: 60 + 40 * flash(f), 4))
    glow(fl, lamp, 104, "#fff0a0", 1.0)
    fl.fill(ell(*lamp, 17), "#ffffff")
    beam("beam front", 0, True)
    beam("beam front", 1, True)
    sea(t, "sea", 430, 11, 2, 0.0, enamel("#2f7fe0"), deep=44, x0=36, x1=476)
    for x, t0, h in ((150, 18, 50), (362, 40, 56), (138, 108, 46), (376, 128, 52)):
        s = -1 if x < 256 else 1
        mote(t, [(x + s * 24 * k, 428 - h * 4 * k * (1 - k) + 8 * k) for k in (0, 0.25, 0.5, 0.75, 1)], t0, t0 + 36, shape=lambda g: drop(g, 0.8))
    spark(t, 232, 226, 8, 36)
    spark(t, 290, 320, 80, 34)
