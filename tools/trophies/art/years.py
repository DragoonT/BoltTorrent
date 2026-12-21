"""Two years, three years, ten torrents saved, a hundred nights."""
from art import trophy
from art.beasts import drop, part
from art.nature import BUOY_RED, BUOY_WHITE, Few, Sparse, buoy, clump, cloud, limb, wood
from acting import *  # noqa: F403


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
    inside.fill(door, Few(lambda f: mix("#3a1a10", "#ffcf4d", lit[2](f)), 0.03))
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
    fr.fill(pane, Few(lambda f: mix("#31508c", "#ffd451", lit[0](f)), 0.03))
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
    fr.fill(ell(256, 144, 14), Few(lambda f: mix("#31508c", "#fff0a0", lit[1](f)), 0.03))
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


HONEY = ("#8f3c08", "#e07d18", "#ffb52c", "#fff08a")


@trophy("veteran_3", fit=(0.95, (256, 236)))
def golden_tree(t):
    """In its third year it does not need the ground any more. The crystal that holds the island up flickers and
    goes out: everything drops, everything loose flies up, until the light catches it again."""
    out, caught, home = 23, 45, 104
    c0 = (256, 256)
    idle = (lambda f: 5 * math.sin(TAU * f / END))
    fall = keyed((0, 0), (8, 3), (out - 4, -12), (out, -11, "in"), (caught, 44, "out"), (caught + 12, -15), (caught + 26, 15), (caught + 40, -11), (caught + 54, 6), (caught + 68, -3), (caught + 82, 0), (END, 0))
    size = keyed((0, 1), (out - 4, 1.015), (out, 1.015, "io"), (caught - 3, 0.80), (caught, 0.79, "out"), (caught + 13, 1.03), (caught + 27, 0.985), (caught + 41, 1.008), (caught + 55, 1), (END, 1))
    tilt = keyed((0, 0), (out - 4, -3), (out + 3, -2, "in"), (caught - 1, 13, "out"), (caught + 14, -11), (caught + 30, 7.5), (caught + 46, -5), (caught + 62, 2.5), (caught + 80, 0), (END, 0))
    press = keyed((0, 0), (out - 4, 0.02), (out + 3, 0, "in"), (caught - 4, -0.08, "in"), (caught + 4, 0.09), (caught + 14, -0.05), (caught + 26, 0.03), (caught + 40, 0), (END, 0))
    power = keyed((0, 0.85), (6, 0.85), (9, 0.35), (12, 0.8), (15, 0.25), (19, 0.6), (out, 0.0), (caught - 2, 0, "out"), (caught + 3, 1.6), (caught + 16, 1.0), (caught + 28, 1.25), (caught + 46, 0.85), (END, 0.85))
    down = (lambda f: fall(f) + idle(f))

    def late(f, n):
        """How far below (above 0) its place a thing is that follows the island n frames later."""
        g = max(0, f - n)
        return down(g) - down(f)

    rich = keyed((0, 0.8), (out, 0.7), (caught - 4, 0.25), (caught + 6, 0.9), (home + 6, 0.7), (home + 20, 1.25), (home + 40, 0.8), (END, 0.8))
    back = t.layer("halo", pivot=(256, 160), d=B(lambda f: (0, down(f)), 3), s=B(lambda f: (72 + 30 * rich(f),) * 2, 3), o=Few(lambda f: min(100, 80 * rich(f)), 2))
    glow(back, (256, 160), 235, "#ffc93a", 0.5)

    rock, grass, bark = enamel("#7f74a0"), enamel("#5fbf45"), enamel("#9a5f30")

    # Crumbs of the rock: they lag behind the fall, and are swept round the island when it is caught.
    round_ = keyed((0, 0), (caught, 0, "in"), (caught + 22, 120, "lin"), (caught + 44, 270, "out"), (caught + 78, 360), (END, 360))

    def crumbs(front):
        for i, (a0, rx, r) in enumerate(((24, 186, 19), (158, 182, 16), (207, 170, 11), (322, 176, 13))):
            ang = (lambda f, a0=a0, i=i: math.radians(a0 + round_(max(0, f - 2 * i))))
            near = [math.sin(ang(f)) > 0 for f in range(END)]
            cuts = [0, *[f for f in range(1, END) if near[f] != near[f - 1]], END]
            for a, b in zip(cuts, cuts[1:]):
                if near[a] != front or b - a < 2:
                    continue

                def at(f, ang=ang, rx=rx, i=i):
                    g = max(0, f - 5 - 2 * i)
                    k = size(g)
                    return 256 + rx * k * math.cos(ang(f)), 256 + k * (170 + 36 * math.sin(ang(f)) - (14 if i > 1 else 0)) + 1.25 * down(g) + 4 * math.sin(TAU * f / END + i)
                g = t.layer("crumb", pivot=(0, 0), ip=a, op=b, d=B(at, 3, a, b), r=B(lambda f, i=i: (14 * math.sin(TAU * f / END + i) + (round_(max(0, f - 2 * i)) if i % 2 else -round_(max(0, f - 2 * i)))), 5, a, b),
                            s=B(lambda f, ang=ang: (100 * size(f) * (1 + 0.16 * math.sin(ang(f))),) * 2, 4, a, b))
                p = poly((-r, -r * 0.5), (-r * 0.2, -r), (r, -r * 0.4), (r * 0.6, r * 0.8), (-r * 0.5, r * 0.75), r=3)
                g.stroke(p, rock.dark, 13)
                g.fill(p, lin((-r, -r), (r, r), *rock.fill))
                g.fill(poly((-r * 0.8, -r * 0.42), (-r * 0.15, -r * 0.85), (r * 0.8, -r * 0.35), (r * 0.05, -r * 0.02)), "#ffffff", o=34)
    crumbs(False)

    isle = pose(t, "isle", None, c0, d=lambda f: (0, down(f)), r=tilt, k=size, squash=press)

    # The crystals under the island.
    aura = t.layer("aura", isle, pivot=(256, 428), s=Few(lambda f: (62 + 42 * power(f),) * 2, 1), o=Few(lambda f: min(100, 90 * power(f)), 2))
    glow(aura, (256, 428), 96, "#38dcff", 0.95)
    gem = t.layer("crystals", isle)
    live = (lambda dead, lit_: Few(lambda f: mix(dead, lit_, clamp(power(f))), 0.03))
    for x, y, w, h, a in ((206, 424, 17, 52, 24), (308, 422, 18, 50, -26), (174, 412, 12, 34, 38), (342, 410, 12, 34, -40), (256, 430, 24, 74, 0)):
        q = [poly(*pts, r=1.5).rot(a, (x, y)) for pts in (((x - w, y), (x + w, y), (x + w * 1.05, y + h * 0.55), (x, y + h), (x - w * 1.05, y + h * 0.55)),
                                                         ((x - w, y), (x - w * 0.3, y), (x - w * 0.25, y + h * 0.62), (x, y + h), (x - w * 1.05, y + h * 0.55)),
                                                         ((x + w * 0.45, y), (x + w, y), (x + w * 1.05, y + h * 0.55), (x, y + h), (x + w * 0.4, y + h * 0.62)))]
        gem.stroke(q[0], live("#2b3350", "#0d5f9e"), 14)
        gem.fill(q[0], live("#66718f", "#36cdfb"))
        gem.fill(q[1], live("#8f9ab5", "#d4fbff"))
        gem.fill(q[2], live("#4a5473", "#1591dd"))

    rk = t.layer("rock", isle)
    cone = poly((74, 350), (438, 350), (420, 388), (374, 398), (352, 428), (312, 432), (292, 458), (256, 444), (224, 460), (202, 434), (164, 430), (138, 400), (96, 390), r=5)
    part(rk, cone, rock, w=7, edge=6)
    rk.fill([poly((96, 356), (176, 356), (150, 396), (112, 386)), poly((196, 356), (264, 356), (236, 410), (206, 424)), poly((300, 356), (352, 356), (330, 420), (316, 398))], "#ffffff", o=22)
    rk.fill([poly((176, 356), (196, 356), (206, 424), (166, 424), (150, 396)), poly((264, 356), (300, 356), (316, 398), (290, 444), (258, 438), (236, 410)), poly((352, 356), (430, 356), (414, 382), (370, 392), (346, 422), (330, 420))], "#2a1a5a", o=26)
    rk.fill(cone, lin((256, 398), (256, 462), (0, "#38dcff", 0), (1, "#38dcff", 0.75)), o=Few(lambda f: min(100, 70 * power(f)), 3))

    # The spring runs over the edge. In the fall the water stays where it was and stands over the island.
    whip = keyed((0, 0), (out - 2, 0), (out + 4, -10, "in"), (caught - 5, -166), (caught + 1, -150, "in"), (caught + 13, 44), (caught + 26, -34), (caught + 39, 20), (caught + 53, -11), (caught + 68, 4), (caught + 82, 0), (END, 0))
    root, links = (384, 344), 6

    def flow(f):
        """The middle line of the water: each part does what the one above it did some frames ago."""
        x, y, pts = *root, [root]
        for i in range(1, links + 1):
            a = math.radians(whip(clamp(f - 2.2 * i, 0, END)) + (-14 if i == 1 else 0))
            step = 21 * (1 + 0.25 * during(f, out + 6, caught + 2, 8))
            x, y = x - step * math.sin(a), y + step * math.cos(a)
            pts.append((x, y))
        return pts

    mid = Sparse(lambda f: spline(*flow(f), closed=False), 1.4, most=40)
    tip = Few(lambda f: flow(f)[-1], 4)
    w = t.layer("water", isle)
    w.stroke(mid, Grad(1, root, tip, [(0, "#1766bd", 1), (0.5, "#1766bd", 0.95), (0.86, "#1766bd", 0.0), (1, "#1766bd", 0.0)]), 47, cap=1)
    w.stroke(mid, Grad(1, root, tip, [(0, "#c9f4ff", 1), (0.3, "#4fb6fb", 1), (0.62, "#7fd4ff", 0.95), (0.94, "#d8f6ff", 0.0), (1, "#d8f6ff", 0.0)]), 34, cap=1)
    for off, ww in ((-10, 4), (0, 6), (9, 3)):
        w.group(d=(off, 0)).stroke(mid, Grad(1, root, tip, [(0, "#ffffff", 0.95), (0.55, "#ffffff", 0.8), (0.85, "#ffffff", 0.0), (1, "#ffffff", 0.0)]), ww)
    for i, (t0, x) in enumerate(((0, 378), (6, 391), (132, 384), (139, 377), (146, 392), (153, 383))):
        # Streaks that run down it while it hangs quietly.
        g = t.layer("stream", isle, pivot=(0, 0), ip=t0, op=t0 + 26, d=K((t0, (x, 356), "in"), (t0 + 26, (x + 2, 446))), o=K((t0, 0, "out"), (t0 + 6, 100, "in"), (t0 + 26, 0)))
        g.stroke(poly((0, 0), (0, 18), closed=False), "#2f9df0" if i % 2 else "#ffffff", 5)
    for i in range(12):
        # What is left of it is spray.
        t0 = (i * 15) % 158
        x, y = flow(t0)[-1]
        s = -1 if out < t0 < caught else 1
        mote(t, [(x - 7 + 5 * (i % 4), y - 26 * s), (x - 9 + 6 * (i % 4), y + 4 * s), (x - 12 + 8 * (i % 4), y + 30 * s)], t0, t0 + 22, 5 + i % 3, ("#e9fbff", "#8fdcff")[i % 2], parent=isle)

    gr = t.layer("grass", isle)
    turf = spline((58, 348, 0), (96, 322), (176, 310), (256, 306), (336, 310), (416, 322), (454, 348, 0), (424, 372), (396, 356), (364, 378), (326, 360), (288, 384), (248, 362),
                  (208, 382), (170, 360), (132, 376), (98, 358))
    part(gr, turf, grass, w=7, edge=7, ang=80, skirt=16)
    gr.stroke(spline((84, 338), (130, 322), (190, 316), closed=False), "#e9ffb0", 5, o=75)
    gr.stroke(ell(362, 334, 42, 10), "#1766bd", 7)
    gr.fill(ell(362, 334, 42, 10), lin((330, 326), (400, 344), "#8fe6ff", "#2ea8f5"))
    gr.stroke(arc(362, 334, 31, 5.5, 190, 300), "#ffffff", 3.6, o=90)
    for i, (x, y, r) in enumerate(((108, 340, 9), (138, 334, 7), (424, 342, 8), (300, 334, 7))):
        d = gr.group(pivot=(x, y + 6), r=B(lambda f, i=i: 1.8 * tilt(max(0, f - 4 - i)), 4))
        d.fill(star(x, y, r, r * 0.5, 5, round_out=4), ("#ffffff", "#ffd1ea")[i % 2])
        d.fill(ell(x, y, r * 0.34), "#ffb400")

    tree = pose(t, "tree", isle, (256, 336), lean=lambda f: 0.0075 * (tilt(f) - tilt(max(0, f - 6))) + 0.012 * math.sin(TAU * f / END), squash=lambda f: 0.04 * settle(f, caught + 2, 1, 16, 0.09) * calm(f) - 0.05 * during(f, out + 4, caught, 9))
    # The crown gives its leaves away in the fall, and swells when they are back.
    full = keyed((0, 1), (out + 4, 1), (caught + 4, 0.84), (caught + 16, 0.80), (home, 0.80), (home + 14, 1.09, "out"), (home + 26, 0.97), (home + 36, 1), (END, 1))

    def heap(name, cx, cy, rx, ry, seed, dl=0.0, n=9, lag=3):
        l = t.layer(name, tree, pivot=(cx, cy), d=B(lambda f: (3 * math.sin(TAU * f / END + seed) * calm(f) - 0.9 * (tilt(f) - tilt(max(0, f - lag))), clamp(0.95 * late(f, lag), -30, 16)), 2),
                    r=B(lambda f: 1.6 * math.sin(TAU * f / END + seed * 2) * calm(f) - 0.5 * (tilt(f) - tilt(max(0, f - lag))), 3),
                    s=B(lambda f: (100 * full(max(0, f - lag)) * (1 + 0.004 * clamp(late(f, lag), -30, 7)), 100 * full(max(0, f - lag)) * (1 - 0.004 * clamp(late(f, lag), -30, 7))), 2))
        clump(l, cx, cy, rx, ry, seed, n, [tone(c, dl) for c in HONEY])
    heap("gold back l", 138, 196, 74, 58, 3, -0.05, lag=5)
    heap("gold back r", 376, 194, 76, 58, 7, -0.05, lag=5)
    tr = t.layer("trunk", tree)
    trunk = spline((168, 350, 0), (208, 328), (218, 288), (216, 246), (232, 210), (256, 200), (280, 210), (296, 246), (294, 288), (304, 328), (346, 350, 0), (300, 344), (256, 356), (212, 344))
    boughs = [limb((230, 262, 17), (198, 220, 12), (156, 190, 8), (112, 178, 3.5)), limb((282, 262, 17), (316, 218, 12), (358, 188, 8), (402, 176, 3.5)),
              limb((240, 226, 17), (214, 166, 11), (180, 112, 7), (166, 76, 3)), limb((272, 226, 17), (300, 166, 11), (332, 112, 7), (344, 74, 3)), limb((256, 220, 16), (252, 150, 10), (258, 96, 6), (256, 56, 3))]
    wood(tr, [*boughs, trunk], bark, (180, 200), (344, 352))
    tr.stroke(spline((228, 336), (232, 300), closed=False), bark.dark, 5.5, o=60)
    tr.stroke(spline((288, 340), (284, 316), closed=False), bark.dark, 5.5, o=60)
    three = text("3", FONT, 60, 256, 288, 0)
    tr.stroke(three, bark.dark, 14)
    tr.fill(three, lin((238, 266), (276, 312), *GOLD.fill[1:6]))

    def lantern(x, y, late_, length):
        """A small lamp on a string: it flies up in the fall and swings itself to rest."""
        s = 1 if x < 256 else -1
        swing = keyed((0, 0), (out, -s * 4, "in"), (caught - 7 + late_, s * 138), (caught + late_, s * 112, "in"), (caught + 11 + late_, -s * 52), (caught + 23 + late_, s * 36), (caught + 36 + late_, -s * 22), (caught + 50 + late_, s * 12),
                      (caught + 64 + late_, -s * 5), (caught + 80, 0), (END, 0))
        l = t.layer("lantern", tree, pivot=(x, y), r=B(lambda f: swing(f) + 4 * math.sin(TAU * 2 * f / END + x) * calm(f) * (1 - during(f, out - 8, caught + 80, 12)), 2))
        l.stroke(poly((x, y), (x, y + length), closed=False), "#3a1d10", 5)
        glow(l, (x, y + length + 20), 56, "#ffe27a", 0.85, opacity=B(lambda f: 78 + 22 * math.sin(TAU * 3 * f / END + x), 6))
        b = rrect(x - 14, y + length + 4, 28, 34, 10)
        l.stroke(b, GOLD.dark, 12)
        l.fill(b, rad((x - 3, y + length + 18), 26, (0, "#ffffff"), (0.4, "#fff3b0"), (1, "#ffb52e")))
        for yy in (y + length + 2, y + length + 40):
            l.stroke(poly((x - 9, yy), (x + 9, yy), closed=False), GOLD.dark, 11)
            l.stroke(poly((x - 9, yy), (x + 9, yy), closed=False), GOLD.fill[1], 4)
    for a in ((116, 214, 0, 18), (188, 206, 2, 14), (326, 204, 3, 15), (398, 212, 1, 19)):
        lantern(*a)
    heap("gold top", 256, 96, 88, 62, 12, 0.0, lag=2)
    heap("gold l", 168, 138, 84, 62, 21, -0.012, lag=3)
    heap("gold r", 346, 134, 86, 64, 25, -0.02, lag=4)
    heap("gold m", 256, 166, 74, 50, 31, 0.012, lag=3)
    crumbs(True)

    rnd = random.Random(12)
    for i in range(26):
        # The leaves: up out of the crown, thrown wide by the jerk, round it in the air, and home.
        a0, wide, t0 = TAU * i / 26 + rnd.uniform(-0.1, 0.1), rnd.uniform(0.74, 1.08), out + 3 + round(12 * rnd.random())
        t1 = home + round(16 * rnd.random())
        high, near_ = rnd.uniform(0.6, 2.0), rnd.uniform(0.25, 0.75)
        far = keyed((0, near_ * 0.8), (t0, near_ * 0.8), (caught - 2, near_, "out"), (caught + 16, wide), (t1 - 26, wide * 0.97, "in"), (t1, 0.22), (END, 0.22))
        turn = keyed((0, 0), (caught, 0, "lin"), (t1 - 26, 0.7, "in"), (t1, 2.5), (END, 2.5))
        lift = keyed((0, 0), (t0, 0, "in"), (caught - 1, -46 * high, "out"), (caught + 18, 12), (t1 - 20, 4), (t1, 0), (END, 0))

        def at(f, a0=a0, far=far, turn=turn, lift=lift, i=i):
            a = a0 + turn(f)
            return 256 + 208 * far(f) * math.cos(a) + 5 * math.sin(f * 0.16 + i), 158 + 126 * far(f) * math.sin(a) + lift(f) + 0.35 * down(f) + 5 * math.sin(f * 0.13 + 2 * i)
        l = t.layer("leaf", pivot=(0, 0), ip=t0, op=t1, d=B(at, 4, t0, t1), r=B(lambda f, i=i, turn=turn: 47 * i + (1 if i % 2 else -1) * 3.1 * (f - t0) + 60 * turn(f), 6, t0, t1),
                    s=B(lambda f, t0=t0, t1=t1: (100 * smooth((f - t0) / 6) * (1 - smooth((f - t1 + 8) / 8)),) * 2, 3, t0, t1))
        q = leaf(0, 13, 0, 28, 17)
        l.stroke(q, HONEY[0], 7.5)
        l.fill(q, ("#ffd84f", "#ff9d2e", "#fff3a6")[i % 3])
    burst(t, None, (256, 462), 10, caught - 1, lambda g, i: g.fill(ell(0, 0, 5 + i % 3 * 1.5), ("#e8ffff", "#6fe6ff")[i % 2]), power=135, up=0.5, spread_=230, dur=34, fall=0.1, lead=-90, seed=9, stagger=0.3, turn=0)
    spark(t, 168, 92, 0, 40, parent=tree, tint="#fff0a0", dur=24)
    spark(t, 256, 452, caught + 4, 50, parent=isle, dur=30)
    spark(t, 176, 96, home + 16, 46, parent=tree, tint="#fff0a0", dur=34)
    spark(t, 338, 92, home + 24, 42, parent=tree, tint="#fff0a0", dur=34)
    spark(t, 256, 60, home + 32, 38, parent=tree, tint="#fff0a0", dur=34)


@trophy("rescuer_10", fit=(0.9, (252, 250)))
def helicopter(t):
    """The life-ring had to learn to fly. A hard turn, and the smallest passenger is out of the door; the ring
    swings round under it, catches it, and it is wound up and home."""
    red, steel = enamel("#ee3340"), SILVER
    white = Mat(red.line, ["#ffffff", "#f2f5fb", "#cfd8e8"], "#ffffff", "#8592b3")
    turn, drop_, catch, wind, hop, sit = 22, 35, 71, 102, 130, 143
    piv = (250, 200)
    idle = (lambda f: calm(f, 14) * (1 - during(f, turn - 10, sit + 14, 14)))
    dx = keyed((0, 0), (turn - 10, 0), (turn, 14, "in"), (turn + 15, -20, "out"), (turn + 25, -18, "in"), (turn + 41, 19, "out"), (turn + 54, 15), (turn + 74, -10), (turn + 94, 6), (sit, 0), (END, 0))
    dy = keyed((0, 0), (turn - 10, 0), (turn, -9, "in"), (turn + 15, 14, "out"), (turn + 27, 2), (turn + 41, -10), (catch - 2, -10, "out"), (catch + 7, 14), (catch + 20, -8), (catch + 36, 3), (hop, -4), (sit, 0, "out"), (sit + 5, 7), (sit + 14, -3), (sit + 24, 0), (END, 0))
    bank = keyed((0, -3), (turn - 10, -3), (turn, 8, "in"), (turn + 14, -23, "out"), (turn + 24, -18, "in"), (turn + 40, 20, "out"), (turn + 54, 11), (turn + 72, -9), (turn + 90, 3), (sit, -4), (sit + 16, -2), (END - 4, -3), (END, -3))
    near = keyed((0, 1), (turn, 1.01), (turn + 16, 0.94), (turn + 40, 0.97), (turn + 60, 1), (END, 1))

    def fly_(f):
        return dx(f) + 5 * math.sin(TAU * f / END) * idle(f), dy(f) + 7 * math.sin(TAU * 2 * f / END) * idle(f)

    def world(f, x, y):
        """Where a point of the helicopter is on the canvas."""
        a, k, (mx, my) = math.radians(bank(f)), near(f), fly_(f)
        u, v = (x - piv[0]) * k, (y - piv[1]) * k
        return piv[0] + mx + u * math.cos(a) - v * math.sin(a), piv[1] + my + u * math.sin(a) + v * math.cos(a)

    # The ring swings wide after every turn, a beat late, and dips when it is given something to carry.
    swing = keyed((0, 0), (turn - 8, 0), (turn + 3, 12, "in"), (turn + 19, -62, "out"), (turn + 24, -58, "in"), (catch - 9, 56, "out"), (catch - 6, 54, "in"), (catch + 12, -50), (catch + 29, 34), (catch + 44, -15), (hop, 3), (sit, 0), (sit + 12, 9), (sit + 24, -5), (END - 2, 0), (END, 0))
    length = keyed((0, 160), (turn + 6, 160), (turn + 20, 166), (catch, 158, "out"), (catch + 6, 180), (catch + 14, 154), (catch + 23, 164), (wind, 160), (hop - 2, 60), (sit - 2, 60, "in"), (sit + 11, 170, "out"), (sit + 18, 152), (sit + 26, 162), (END - 4, 160), (END, 160))
    sway_ = (lambda f: swing(f) + 5 * math.sin(TAU * 2 * f / END - 0.5) * idle(f))
    hook = (232, 270)

    def ring_at(f):
        (x, y), a, q = world(f, *hook), math.radians(sway_(f)), length(f)
        return x - q * math.sin(a), y + q * math.cos(a)

    def line(f):
        (x, y), a, q = world(f, *hook), math.radians(sway_(f)), length(f)
        b = a + 0.45 * math.radians(sway_(f) - sway_(max(0, f - 4)))
        z = (x - (q - 58) * math.sin(a), y + (q - 58) * math.cos(a))
        return spline((x, y), ((x + z[0]) / 2 - 10 * math.sin(b - a) * 2, (y + z[1]) / 2 + 4 * math.sin(a)), z, closed=False)
    rope = t.layer("rope")
    m = Sparse(line, 0.8)
    rope.stroke(m, "#5a3a18", 14)
    rope.stroke(m, "#f3d9a4", 6)
    ring_ = t.null("ring", pivot=(0, 0), d=Few(ring_at, 0.7), r=Few(sway_, 0.5))
    R, r = 46, 15.5
    buoy(t, "buoy", ring_, (0, 0), R, r)
    eye_ = t.layer("hook", ring_)
    eye_.stroke(ell(0, -66, 9), GOLD.dark, 15)
    eye_.stroke(ell(0, -66, 9), GOLD.fill[1], 6)

    fly = t.null("fly", pivot=piv, d=B(fly_, 2), r=B(bank, 2), s=B(lambda f: (100 * near(f),) * 2, 3))
    tl = t.layer("boom", fly)
    part(tl, poly((432, 156), (450, 84, 10), (486, 78, 10), (478, 160), r=4), red, w=6, edge=5)
    part(tl, spline((290, 164, 0), (380, 158), (462, 136, 0), (472, 162, 0), (388, 210), (296, 252, 0), k=0.4), red, w=7, edge=6)
    ten = text("10", FONT, 34, 374, 186, 0)
    tl.fill([p.rot(-7, (374, 186)) for p in ten], "#ffffff")
    part(tl, spline((410, 158, 0), (446, 150), (470, 152, 0), (466, 168), (420, 172, 0), k=0.3), white, w=4, edge=3, skirt=11)
    rot2 = t.layer("tail rotor", fly, pivot=(464, 108), r=K((0, 0, "lin"), (END, 360 * 9)))
    rot2.fill(ell(464, 108, 38), "#dfe8f7", o=24)
    rot2.stroke(ell(464, 108, 38), "#e4faff", 3, o=45)
    for a in (0, 90):
        p = rrect(428, 102, 72, 12, 6).rot(a, (464, 108))
        rot2.stroke(p, steel.dark, 8)
        rot2.fill(p, "#e6edf5")
    hub2 = t.layer("tail hub", fly)
    part(hub2, ell(464, 108, 9), GOLD, w=4, edge=0.1, hi=0, lo=0, skirt=10)
    sk = t.layer("skids", fly)
    for x0, x1 in ((166, 150), (270, 284)):
        sk.stroke(poly((x0, 258), (x1, 302), closed=False), steel.dark, 19)
        sk.stroke(poly((x0, 258), (x1, 302), closed=False), steel.fill[1], 7)
    skid = spline((78, 284), (98, 303), (146, 306), (328, 306), closed=False)
    sk.stroke(skid, steel.dark, 25)
    sk.stroke(skid, lin((0, 296), (0, 314), *steel.fill[:6]), 11)

    b = t.layer("body", fly)
    hull = spline((206, 116), (288, 126), (334, 170), (332, 226), (282, 268), (200, 278), (120, 268), (76, 224), (92, 164), (142, 126))
    part(b, hull, red, w=8, edge=9)
    low = t.layer("belly", fly)
    low.clip(hull.inset(4))
    low.fill(spline((40, 236), (150, 240), (260, 236), (360, 214), (360, 310, 0), (40, 310, 0)), lin((0, 220), (0, 282), *white.fill))
    low.stroke(spline((40, 236), (150, 240), (260, 236), (360, 214), closed=False), GOLD.fill[1], 8)
    b2 = t.layer("windows", fly)
    win = spline((86, 208), (100, 164), (146, 136), (192, 130), (196, 206), (150, 222), (96, 222))
    b2.stroke(win, red.dark, 14)
    b2.fill(win, lin((90, 134), (196, 224), "#e4fbff", "#7fd0ff", "#1f6fd8"))
    b2.fill(spline((104, 206), (114, 172), (146, 150), (164, 146), (136, 172), (124, 212)), "#ffffff", o=72)
    b2.fill(spline((150, 214), (158, 176), (178, 144), (186, 142), (172, 180), (166, 214)), "#ffffff", o=30)
    door = rrect(214, 136, 74, 86, 18)
    b2.stroke(door, red.dark, 15)
    b2.fill(door, lin((214, 136), (288, 222), "#4a2140", "#2a1230"))
    b2.fill(door, rad((251, 214), 70, (0, "#ffcf6b", 0.75), (1, "#ff9a3c", 0)))
    b2.stroke(hull, lin((90, 130), (326, 270), *red.line), 8)

    # The passenger: a seed with a sprout on its head.
    seat, ride = (251, 186), 1.06
    scared = keyed((0, 0), (turn + 2, 0), (drop_ - 2, 1), (catch - 2, 1), (catch + 6, 0), (END, 0))
    joy = keyed((0, 0), (catch + 2, 0), (catch + 10, 1), (hop - 6, 1), (sit + 8, 0.6), (sit + 24, 0), (END, 0))
    lids = keyed((0, 1), (8, 1), (11, 0.08), (15, 1), (sit + 18, 1), (sit + 21, 0.08), (sit + 25, 1), (END, 1))

    def seedling(l, ip, op):
        skin, green = enamel("#ffbf2e"), enamel("#5cd048")
        l.stroke(poly((0, -22), (0, -40), closed=False), green.dark, 11)
        for s in (-1, 1):
            lf = l.group(pivot=(0, -38), r=B(lambda f, s=s: s * (10 * math.sin(f * 0.5) * (scared(f) + 0.35 * joy(f)) - 34 * scared(f)), 3, ip, op))
            p = leaf(0, -38, s * 62, 26, 13)
            lf.stroke(p, green.dark, 9)
            lf.fill(p, green.fill[1 if s > 0 else 0])
        l.stroke(poly((0, -22), (0, -40), closed=False), green.fill[1], 4)
        for s in (-1, 1):
            arm = l.group(pivot=(s * 18, 2), r=B(lambda f, s=s: -s * (118 * max(scared(f), joy(f)) + 24 * math.sin(f * 0.62 + s) * (scared(f) + 0.7 * joy(f))), 2, ip, op))
            q = spline((s * 18, 2), (s * 28, 12), (s * 31, 21), closed=False)
            arm.stroke(q, skin.dark, 14)
            arm.stroke(q, skin.fill[1], 6)
        shape = Path([(0, -30, -9, -28, 9, -28), (24, 6, 24, -16, 24, 22), (0, 27, 13, 27, -13, 27), (-24, 6, -24, 22, -24, -16)])
        l.stroke(shape, skin.dark, 13)
        body(l, shape, skin, w=4, edge=4)
        for s in (-1, 1):
            e = l.group(pivot=(s * 9, 0), s=B(lambda f: (100 + 22 * scared(f), (100 + 34 * scared(f)) * lids(f)), 2, ip, op))
            e.fill(ell(s * 9, 0, 5.6, 6.6), "#3a1420")
            e.fill(ell(s * 9 - 1.8, -2.6, 2.3), "#ffffff")
        l.fill([ell(-16, 9, 4.2, 2.8), ell(16, 9, 4.2, 2.8)], "#ff7a4a", o=75)
        mouth = l.group(pivot=(0, 9), s=B(lambda f: (100 - 8 * scared(f), 60 + 75 * scared(f) + 40 * joy(f)), 3, ip, op))
        mouth.fill(Path([(-6, 9, -6, 9, -4, 8), (6, 9, 4, 8, 6, 9), (0, 17, 5, 17, -5, 17)]), "#8a1f2a")

    def seated(f):
        """In the doorway: it sways against the turns, and is up on its toes just before it goes."""
        out = keyed((0, 0), (turn, 0, "in"), (drop_, -20), (sit - 1, -20, "out"), (sit + 6, 5), (sit + 13, 0), (END, 0))
        return seat[0] - 0.35 * (bank(f) + 3) + 2 * math.sin(TAU * f / END), seat[1] + 12 + out(f)
    for ip, op in ((0, drop_), (sit, END)):
        l = t.layer("passenger", fly, ip=ip, op=op).clip(door)
        g = l.group(d=B(seated, 2, ip, op), r=B(lambda f: -0.9 * (bank(f) + 3) + 4 * math.sin(TAU * f / END), 2, ip, op), s=(ride * 100,) * 2)
        seedling(g, ip, op)
    sill = t.layer("sill", fly)
    part(sill, rrect(208, 214, 86, 13, 6), GOLD, w=4, edge=3, ang=80, skirt=12)
    cross = poly((178, 238), (190, 238), (190, 248), (200, 248), (200, 260), (190, 260), (190, 270), (178, 270), (178, 260), (168, 260), (168, 248), (178, 248), r=2)
    sill.fill(cross, "#e0222f")
    winch = t.layer("winch", fly)
    part(winch, ell(232, 280, 14, 11), enamel("#ffb52e"), w=4, edge=0.1, hi=0, lo=0, skirt=12)

    mast = t.layer("mast", fly)
    part(mast, poly((176, 102), (240, 102), (260, 132), (156, 132), r=8), steel, w=6, edge=4)
    mast.stroke(poly((209, 62), (209, 102), closed=False), steel.dark, 26)
    mast.stroke(poly((209, 62), (209, 102), closed=False), lin((200, 0), (218, 0), *steel.fill[:6]), 12)
    # Four tapered blades in the tilted plane of the rotor: turned inside that plane they keep their width even
    # when we look along one. The plane leans into the turn ahead of the body.
    bl = t.layer("rotor", fly, pivot=(209, 62), r=B(lambda f: 0.35 * (bank(min(END, f + 3)) - bank(f)) * calm(f), 3))
    plane = bl.group(pivot=(209, 62), s=(100, 13))
    disc = ell(209, 62, 186)
    plane.fill(disc, rad((209, 62), 186, (0, "#8fbbe8", 0.10), (0.7, "#8fbbe8", 0.26), (1, "#a9cff3", 0.42)))
    plane.stroke(disc, "#7fa6d6", 9, o=80)
    plane.stroke(disc, "#e4faff", 4, o=70)
    hub = plane.group(pivot=(209, 62), r=K((0, 0, "lin"), (END, 360 * 7)))
    for i in range(4):
        blade = hub.group(pivot=(209, 62), r=i * 90)
        for a0, o in ((-26, 30), (-48, 17)):
            blade.fill(join(arc(209, 62, 178, 178, a0, -2), arc(209, 62, 46, 46, -2, a0)), "#a9d2f8", o=o + 6)
        wing = poly((207, 47), (380, 37), (388, 85), (207, 74), r=7)
        # The dark edge is a larger blade behind it: a stroke in a flattened group is drawn differently by the players.
        blade.fill(poly((200, 30), (391, 19), (403, 103), (200, 91), r=9), "#55739f")
        blade.fill(wing, "#eef8ff")
        blade.fill(poly((346, 38), (372, 37), (378, 85), (350, 83)), "#ff9536")
    part(bl, ell(209, 60, 18, 13), GOLD, w=5, edge=3, skirt=13)
    beacon = t.layer("beacon", fly)
    glow(beacon, (468, 72), 34, "#ff5a4a", 1.0, opacity=B(lambda f: 100 * smooth(math.sin(TAU * 4 * f / END) * 2.4), 3))
    part(beacon, ell(468, 74, 8), enamel("#ff5a4a"), w=3, edge=0.1, hi=0, lo=0, skirt=10)
    for a, e in ((2, 32), (sit + 6, sit + 34)):
        shine(b2, hull, hull.bbox(), a, e, 0.4)

    # Out of the door, down past the skids, into the ring, and up again.
    x0, y0 = world(drop_, seated(drop_)[0], seated(drop_)[1])
    x1, y1 = ring_at(catch)
    x2, y2 = ring_at(hop)
    x3, y3 = world(sit, *seated(sit))

    def path(f):
        if f < catch:
            q = (f - drop_) / (catch - drop_)
            return lerp(x0, x1, q) + 50 * math.sin(math.pi * q) ** 1.2, y0 + (y1 - 14 - y0 + 74) * q * q - 74 * q
        if f < hop:
            x, y = ring_at(f)
            a, k = math.radians(sway_(f)), 14 - 9 * settle(f, catch + 3, 1, 15, 0.12) * smooth((f - catch) / 5)
            return x + k * math.sin(a), y - k * math.cos(a)
        q = (f - hop) / (sit - hop)
        return lerp(x2, x3, q) + 16 * math.sin(math.pi * q), lerp(y2 - 14, y3, q) - 34 * math.sin(math.pi * q)
    roll = keyed((0, 0), (drop_, 14, "lin"), (catch - 14, 250, "lin"), (catch, 360), (hop, 360), (sit, 360), (END, 360))
    free = t.layer("passenger", pivot=(0, 0), ip=drop_, op=sit, d=B(path, 2, drop_, sit),
                   r=B(lambda f: roll(f) + (sway_(f) if catch <= f < hop else 0) + (0 if f < hop else 14 * math.sin(math.pi * (f - hop) / (sit - hop))), 2, drop_, sit),
                   s=B(lambda f: (100 * ride * (1 + 0.14 * settle(f, catch, 1, 13, 0.11) - 0.10 * during(f, drop_ + 3, catch, 8)), 100 * ride * (1 - 0.16 * settle(f, catch, 1, 13, 0.11) + 0.10 * during(f, drop_ + 3, catch, 8))), 2, drop_, sit))
    seedling(free, drop_, sit)
    lap = t.layer("buoy front", ring_, ip=catch - 1, op=hop + 1)
    lap.stroke(arc(0, 0, R, R, 18, 162, 3), "#7a0f1c", 2 * r + 15, cap=1)
    for a0, a1, (low_, mid_) in ((18, 68, BUOY_RED), (112, 162, BUOY_RED), (68, 112, BUOY_WHITE)):
        lap.stroke(arc(0, 0, R, R, a0, a1, 1), low_, 2 * r, cap=1)
        lap.stroke(arc(0, 0, R, R, a0, a1, 1), mid_, 1.66 * r, cap=1)
    lap.stroke(arc(0, 0, R, R, 81, 99, 1), "#0e3f91", 2 * r + 4, cap=1)
    lap.stroke(arc(0, 0, R, R, 84, 96, 1), "#3c97f7", 2 * r + 4, cap=1)
    lap.stroke(arc(0, 0, R, R, 18, 162, 3), lin((-40, -40), (46, 46), (0.4, "#2a1048", 0), (1, "#2a1048", 0.42)), 2 * r, cap=1)

    burst(t, None, ring_at(catch), 8, catch, stars(12), power=125, up=0.6, spread_=300, dur=36, fall=0.5, seed=14, stagger=0.4)
    spark(t, 126, 160, 0, 40, parent=fly, dur=28)
    spark(t, 306, 150, sit + 4, 40, parent=fly, dur=30)
    spark(t, 0, -44, sit + 14, 34, parent=ring_, dur=22)


@trophy("night_100", fit=(0.97, (256, 492)))
def lighthouse(t):
    """A hundred nights the light did not go out. A storm wave rears up, breaks over the rock and bends the
    tower; the lamp goes dark for a blink, blazes, and its beam goes right round."""
    swell_, hit, blaze = 16, 53, 64
    deep = enamel("#2467d6")
    lamp = (256, 134)

    lean = keyed((0, 0), (swell_, 0), (swell_ + 18, -0.035), (hit - 1, -0.05, "in"), (hit + 9, 0.235, "out"), (hit + 23, -0.15), (hit + 37, 0.08), (hit + 51, -0.045), (hit + 65, 0.02), (hit + 80, 0), (END, 0))
    press = keyed((0, 0), (swell_ + 10, 0), (hit - 3, -0.035, "in"), (hit + 5, 0.06), (hit + 18, -0.03), (hit + 32, 0.015), (hit + 46, 0), (END, 0))
    power = keyed((0, 0.72), (hit - 16, 0.72), (hit - 13, 0.4), (hit - 9, 0.75), (hit - 5, 0.3), (hit, 0.05), (blaze - 3, 0.05, "out"), (blaze + 2, 1.7), (blaze + 14, 1.3), (blaze + 58, 1.25), (blaze + 78, 0.72), (END, 0.72))
    # Two beams, so half a turn looks like a whole one; this is the whole one. It rests looking aside.
    turn = keyed((0, 0.16), (swell_, 0.10), (hit, 0.16), (blaze - 1, 0.16, "in"), (blaze + 12, 1.2, "lin"), (blaze + 56, 5.6, "out"), (blaze + 80, TAU + 0.16), (END, TAU + 0.16))
    tower_ = pose(t, "tower", None, (256, 410), lean=lean, squash=press)

    def beam(front):
        """The beams on one side of the tower: long when they look aside, short and wide when at us."""
        for j in (0, 1):
            def a(f, j=j):
                return turn(f) + math.pi * j
            side = [(math.sin(a(f)) > 0) == front for f in range(END)]
            cuts = [0, *[f for f in range(1, END) if side[f] != side[f - 1]], END]
            for b, e in zip(cuts, cuts[1:]):
                if not side[b]:
                    continue

                def shape(f, k=1.0, a=a):
                    x, z = math.cos(a(f)), math.sin(a(f))
                    half, y = (26 + 20 * abs(x) + 30 * max(z, 0)) * k, lamp[1] + 24 * z
                    return poly((lamp[0], lamp[1] - 8 * k), (lamp[0] + 206, y - half), (lamp[0] + 206, y + half), (lamp[0], lamp[1] + 8 * k))
                l = t.layer("beam", tower_, pivot=lamp, ip=b, op=e, s=Few(lambda f, a=a: (100 * math.copysign(max(abs(math.cos(a(f))), 0.03), math.cos(a(f))), 100), 0.7, b, e),
                            o=Few(lambda f, a=a: min(100, (62 + 30 * max(math.sin(a(f)), 0)) * min(power(f), 1.25)), 2, b, e))
                l.fill(Sparse(shape, 1, b, e), rad(lamp, 206, (0, "#fff6c0", 1), (0.3, "#ffe26b", 0.72), (0.65, "#ffd23f", 0.32), (0.97, "#ffd23f", 0.0), (1, "#ffd23f", 0.0)))
                l.fill(Sparse(lambda f, shape=shape: shape(f, 0.5), 1, b, e), rad(lamp, 206, (0, "#ffffff", 1), (0.45, "#fff3b0", 0.55), (0.92, "#fff3b0", 0.0), (1, "#fff3b0", 0.0)))
    beam(False)

    # The sea: long waves that run, a slope that tips over when the big one has passed.
    slope = keyed((0, 0), (swell_, 0), (hit - 10, -13), (hit + 8, 17), (hit + 26, -12), (hit + 44, 7), (hit + 62, -3), (hit + 80, 0), (END, 0))
    rough = keyed((0, 1), (swell_, 1), (hit - 6, 1.7), (hit + 30, 1.8), (hit + 80, 1), (END, 1))

    def water(name, x0, x1, y, amp, ph, bottom, mat, foam_):
        def crest(f, d=0.0, dy=0.0):
            pts = []
            for i in range(11):
                k = i / 10
                pts.append((lerp(x0 + d, x1 - d, k), y + dy + amp * rough(f) * math.sin(TAU * (2 * k - 2 * f / END) + ph) * math.sin(math.pi * k) ** 0.4 - slope(f) * (2 * k - 1)))
            return spline(*pts, closed=False)

        def whole(f):
            c = crest(f).pts
            u, v = c[0], c[-1]
            return Path([(u[0], u[1], u[0] - 2, u[1] + 16, u[4], u[5]), *c[1:-1], (v[0], v[1], v[2], v[3], v[0] + 2, v[1] + 16),
                         (x1 - 62, bottom - 10, x1 - 26, bottom - 24, x1 - 110, bottom + 3), (x0 + 62, bottom - 10, x0 + 110, bottom + 3, x0 + 26, bottom - 24)])
        l = t.layer(name)
        m = Sparse(whole, 1.1)
        l.stroke(m, mat.dark, 16)
        l.fill(m, lin((256, y - 14), (256, bottom), *foam_))
        return l, crest
    back, crest = water("sea back", 46, 466, 412, 8, 0.6, 470, deep, ("#4c9bf5", "#1f5cc4", "#143f96"))
    back.stroke(Sparse(lambda f: crest(f, 16, 11), 1.3), "#a9dcff", 5, o=80)

    rock = enamel("#77708f")
    rk = t.layer("rock", pivot=(256, 440), d=Few(lambda f: (3.2 * settle(f, hit, 1, 7, 0.10), 0), 0.4))
    crag = poly((66, 480), (84, 436), (132, 422), (158, 396), (214, 384), (300, 384), (356, 396), (380, 420), (428, 432), (446, 480), r=5)
    part(rk, crag, rock, w=7, edge=6)
    rk.fill([poly((90, 440), (134, 426), (162, 452), (130, 480), (74, 480)), poly((162, 400), (214, 389), (226, 420), (190, 446), (168, 450), (140, 424)), poly((300, 389), (352, 400), (330, 440), (292, 424))], "#ffffff", o=24)
    rk.fill([poly((226, 420), (292, 424), (326, 440), (306, 480), (206, 480), (190, 446)), poly((352, 400), (377, 424), (424, 436), (440, 480), (352, 480), (330, 440))], "#231552", o=26)

    red = enamel("#e8313d")
    tw = t.layer("tower", tower_)
    tower = Path([(208, 182) * 3, (304, 182) * 3, (334, 404, 334, 404, 300, 421), (178, 404, 212, 421, 178, 404)])
    tw.stroke(tower, red.dark, 17)
    tw.fill(tower, lin((184, 0), (328, 0), "#cdbfc4", "#ffffff", "#ffffff", "#efe6e4", "#cbb9b4", "#a08d92"))
    bands = t.layer("bands", tower_)
    bands.clip(tower)
    for y, h in ((214, 44), (318, 46)):
        bands.fill(join(arc(256, y, 90, 12, 180, 0, 6), arc(256, y + h, 90, 12, 0, 180, 6)), lin((184, 0), (328, 0), "#b81526", "#ff6a68", "#f0323e", "#e0222f", "#a30d1e", "#7a0f1c"))
    bands.fill(tower, lin((0, 182), (0, 412), (0, "#1d1426", 0.42), (0.12, "#1d1426", 0.0), (0.8, "#1d1426", 0.0), (1, "#1d1426", 0.34)))
    bands.fill(poly((214, 170), (228, 170), (214, 420), (192, 420)), "#ffffff", o=30)
    e = t.layer("tower edge", tower_)
    e.stroke(tower, red.dark, 7)
    hundred = text("100", FONT, 40, 257, 288, 0)
    e.stroke(hundred, red.dark, 12)
    e.fill(hundred, lin((226, 270), (286, 306), *GOLD.fill[1:6]))
    shut = (lambda f: clamp(power(f) * 1.45))
    for x, y, w, h in ((256, 236, 10, 12), (256, 384, 14, 16)):
        q = join(arc(x, y, w, h, 180, 360, 4), poly((x + w, y + h + 6), (x - w, y + h + 6), closed=False))
        e.stroke(q, red.dark, 11)
        e.fill(q, Few(lambda f: mix("#5a2a3a", "#ffdf70", shut(f)), 0.04))
    e.stroke(poly((236, 412), (276, 412), closed=False), red.dark, 14)
    e.stroke(poly((236, 412), (276, 412), closed=False), "#e9dcd6", 5)

    g = t.layer("gallery", tower_)
    part(g, poly((190, 170), (322, 170), (308, 194), (204, 194), r=5), GOLD, w=6, edge=5, ang=80)
    room = rrect(220, 98, 72, 74, 6)
    g.stroke(room, GOLD.dark, 15)
    g.fill(room, "#7a4a1a")
    g.fill(room, rad(lamp, 58, (0, "#ffffff"), (0.4, "#fff3a0"), (1, "#ffb52e")), o=Few(lambda f: 100 * clamp(0.15 + power(f)), 2))
    for x in (239, 273):
        g.stroke(poly((x, 100), (x, 168), closed=False), GOLD.dark, 5)
    for x in (198, 227, 256, 285, 314):
        g.stroke(poly((x, 146), (x, 172), closed=False), GOLD.dark, 11)
        g.stroke(poly((x, 146), (x, 172), closed=False), GOLD.fill[1], 4)
    g.stroke(poly((194, 146), (318, 146), closed=False), GOLD.dark, 16)
    g.stroke(poly((194, 146), (318, 146), closed=False), lin((194, 0), (318, 0), *GOLD.fill), 7)
    part(g, spline((206, 102, 0), (218, 64), (256, 44), (294, 64), (306, 102, 0)), red, w=6, edge=5)
    g.stroke(spline((224, 84), (234, 66), (252, 58), closed=False), "#ffffff", 7, o=85)
    g.stroke(poly((256, 44), (256, 22), closed=False), GOLD.dark, 14)
    part(g, ell(256, 20, 10), GOLD, w=4, edge=0.1, hi=0, lo=0, skirt=12)

    fl = t.layer("flash", tower_, pivot=lamp, s=Few(lambda f: ((56 + 26 * power(f) + 26 * max(0, abs(math.sin(turn(f))) ** 5) * (power(f) > 0.5) * smooth(power(f))),) * 2, 1), o=Few(lambda f: min(100, 100 * power(f)), 2))
    glow(fl, lamp, 112, "#fff0a0", 1.0)
    fl.fill(ell(*lamp, 18), "#ffffff")
    beam(True)

    # The wave. Eight points go through its poses: up out of the sea, over, down on the rock, away to the right.
    low = [(70, 478, 0), (74, 468), (112, 464), (150, 464), (190, 466, 0), (176, 474), (152, 478), (230, 478, 0)]
    poses = ((swell_ - 4, low, "io"),
             (swell_ + 12, [(40, 466, 0), (32, 430), (54, 368), (98, 338), (146, 356, 0), (136, 374), (138, 420), (236, 476, 0)], "io"),
             (hit - 13, [(38, 466, 0), (24, 390), (34, 268), (82, 166), (166, 146, 0), (138, 184), (112, 300), (232, 476, 0)], "io"),
             (hit - 7, [(38, 466, 0), (30, 386), (48, 258), (118, 148), (232, 168, 0), (180, 190), (136, 304), (240, 476, 0)], "in"),
             (hit, [(46, 466, 0), (58, 416), (88, 318), (170, 222), (322, 300, 0), (256, 292), (206, 364), (300, 476, 0)], "lin"),
             (hit + 7, [(46, 466, 0), (92, 436), (148, 386), (252, 344), (418, 414, 0), (376, 430), (330, 446), (420, 476, 0)], "out"),
             (hit + 22, [(76, 476, 0), (150, 452), (232, 432), (330, 408), (456, 440, 0), (430, 456), (400, 466), (420, 476, 0)], "io"),
             (hit + 40, [(120, 478, 0), (190, 476), (250, 470), (330, 466), (430, 472, 0), (410, 478), (390, 480), (420, 476, 0)], "io"))

    def at(f):
        """The eight points at frame f."""
        for (f0, p, e_), (f1, q, _) in zip(poses, poses[1:]):
            if f <= f1:
                k = keyed((f0, 0, e_), (f1, 1))(f)
                return [(lerp(u[0], v[0], k), lerp(u[1], v[1], k), *u[2:]) for u, v in zip(p, q)]
        return poses[-1][1]
    w0, w1 = poses[0][0], poses[-1][0]
    wv = t.layer("wave", ip=w0, op=w1)
    whole = Sparse(lambda f: spline(*at(f)), 0.9, w0, w1)
    wv.stroke(whole, deep.dark, 17)
    wv.fill(whole, lin((256, 150), (256, 480), "#8fdcff", "#3f9df8", "#2467d6", "#1a4db4"))

    def hollow(f):
        a, b, c, d, e_, h, i, j = at(f)
        return spline(e_, h, i, j, (lerp(j[0], b[0], 0.42), j[1]), (lerp(i[0], b[0], 0.42), lerp(i[1], b[1], 0.4)), (lerp(h[0], c[0], 0.36), lerp(h[1], c[1], 0.36)), (lerp(e_[0], d[0], 0.45), lerp(e_[1], d[1], 0.45) + 6))
    wv.fill(Sparse(hollow, 1.2, w0, w1), "#123c98", o=46)

    def vein(k):
        def line(f):
            a, b, c, d, e_, h, i, j = at(f)
            return spline(*[(lerp(u[0], v[0], k), lerp(u[1], v[1], k)) for u, v in ((a, j), (b, i), (c, h))], (lerp(d[0], e_[0], k * 0.9), lerp(d[1], e_[1], k * 0.9) + 14), closed=False)
        return Sparse(line, 1.3, w0, w1)
    for k, w, o in ((0.24, 6, 70), (0.46, 5, 60), (0.68, 4, 50)):
        wv.stroke(vein(k), "#c9efff", w, o=o)

    def lip(f):
        a, b, c, d, e_, h, i, j = at(f)
        return spline((lerp(b[0], c[0], 0.6) + 6, lerp(b[1], c[1], 0.6)), (c[0] + 7, c[1] + 4), (d[0] + 3, d[1] + 9), (lerp(d[0], e_[0], 0.6), lerp(d[1], e_[1], 0.6) + 2), (e_[0] - 6, e_[1] + 2), closed=False)
    wv.stroke(Sparse(lip, 1, w0, w1), "#ffffff", 15)
    # Foam rides on the crest and is thrown ahead of it.
    for i, (k, r, dy) in enumerate(((0.0, 13, 0), (0.28, 17, -6), (0.55, 20, -7), (0.8, 18, -3), (1.0, 15, 4), (1.12, 9, 12))):
        def top(f, k=k, dy=dy):
            d, e_ = at(f)[3], at(f)[4]
            return lerp(d[0], e_[0], k), lerp(d[1], e_[1], k) - 16 * math.sin(math.pi * clamp(k)) + dy + 3 * math.sin(f * 0.6 + 7 * k)
        g = t.layer("foam", pivot=(0, 0), ip=w0 + 4, op=w1, d=Few(top, 1.2, w0 + 4, w1), r=Few(lambda f, i=i: 4 * (f - w0) + 60 * i, 3, w0 + 4, w1),
                    s=Few(lambda f: (100 * smooth((f - w0 - 6) / 16) * (1 - smooth((f - hit - 16) / 22)),) * 2, 2, w0 + 4, w1))
        p = cloud(0, 0, r, r, 6, i)
        g.stroke(p, "#4f9ae8", 9)
        g.fill(p, "#ffffff")

    # It breaks: white water jumps up on both sides of the tower and falls back.
    for i, (x, y, rx, ry, late_, up_) in enumerate(((150, 398, 50, 44, 0, 64), (356, 404, 54, 46, 5, 74), (206, 412, 44, 38, 2, 40), (306, 416, 44, 38, 4, 46), (256, 430, 54, 34, 1, 22), (404, 440, 34, 28, 8, 40), (104, 442, 32, 26, 2, 34))):
        b = hit - 1 + late_
        jump = keyed((b, 26, "out"), (b + 11, -up_), (b + 17, -up_ * 0.94, "in"), (b + 38, 40))
        size = keyed((b, 0.2, "out"), (b + 8, 1.08), (b + 18, 0.98, "in"), (b + 38, 0.42))
        l = t.layer("white water", pivot=(x, y), ip=b, op=b + 38, d=Few(lambda f, jump=jump: (0, jump(f)), 1, b, b + 38), s=Few(lambda f, size=size: (100 * size(f),) * 2, 1, b, b + 38),
                    r=Few(lambda f, i=i, b=b: (12 if i % 2 else -12) * (f - b) / 38, 1, b, b + 38))
        p = cloud(x, y, rx, ry, 8, 40 + i)
        l.stroke(p, "#3f86dc", 14)
        l.fill(p, lin((x - rx * 0.4, y - ry), (x + rx * 0.3, y + ry), "#ffffff", "#f2faff", "#a9d8fb"))
        l.fill(cloud(x - rx * 0.2, y - ry * 0.25, rx * 0.5, ry * 0.42, 6, 60 + i), "#ffffff")

    def bead(g, i):
        drop(g, 0.85 + 0.2 * (i % 3))
    burst(t, None, (246, 350), 24, hit, bead, power=240, up=0.45, spread_=150, dur=40, fall=0.82, lead=-84, seed=6, stagger=0.35, turn=60)
    burst(t, None, (372, 400), 9, hit + 6, bead, power=130, up=0.5, spread_=80, dur=34, fall=0.95, lead=-72, seed=3, stagger=0.4, turn=60)

    front, crest = water("sea", 26, 486, 450, 10, 0.0, 498, enamel("#2f7fe0"), ("#5cc0ff", "#2a86ee", "#1c60ca", "#154a9e"))
    front.stroke(Sparse(lambda f: crest(f, 15, 12), 1.1), "#ffffff", 8, o=92)
    front.stroke(Sparse(lambda f: Path(crest(f, 30, 28).pts[2:7], False), 1.4), "#a9e2ff", 5, o=60)
    for x, y in ((130, 480), (204, 487), (326, 486), (392, 477)):
        front.stroke(spline((x - 14, y + 2), (x, y - 4), (x + 14, y + 2), closed=False), "#8fd6ff", 4, o=60)
    for i, (x, y, t0) in enumerate(((186, 402, hit + 30), (322, 404, hit + 34), (138, 430, hit + 38), (372, 428, hit + 42), (232, 398, hit + 46))):
        # Water runs off the rock.
        mote(t, [(x, y), (x + (x - 256) * 0.06, y + 16), (x + (x - 256) * 0.12, y + 40)], t0, t0 + 26, shape=lambda g: drop(g, 0.85))
    for x, y, t0, s in ((92, 96, 0, 34), (424, 74, 136, 40), (110, 220, 146, 34), (402, 236, 4, 30)):
        spark(t, x, y, t0, s, dur=30, tint="#cfe0ff")
