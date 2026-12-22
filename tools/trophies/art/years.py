"""Two years, three years, ten torrents saved, a hundred nights."""
from art import trophy
from art.beasts import drop, part
from art.nature import BUOY_RED, BUOY_WHITE, Few, Sparse, beside, buoy, clump, cloud, deep, limb, riding, wood
from space import *  # noqa: F403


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


@trophy("veteran_2", fit=(0.965, (256, 498)), acts=True)
def tree_house(t):
    """In its second year the oak gets a tenant. The house is put up before our eyes: floor, walls, the roof dropped on
    top, the ladder let down, sign and swing; then the light goes on and somebody looks out."""
    grass, bark, plank, roof = enamel("#58b947"), enamel("#8a5a34"), enamel("#d2924e"), enamel("#d8453a")
    up, floor, walls, land, lets, light = 8, 27, 35, 55, 60, 82
    yaw = add(come(t, (0, -34), (up, -34, "out"), (50, 6), (72, 0), (END, 0)), t.live(sway(15)))
    s = Turned(yaw, cx=256, foot=432, step=grid(t, yaw, 40))
    far, step = sin(PITCH), s.step

    # ---- the hill ----
    swell_ = come(t, (0, 0.0, "out"), (13, 1.05), (21, 0.98), (31, 1), (END, 1))
    shadow_of(t, 486, 184).tr["s"] = B(lambda f: (100 * swell_(f), 14 * swell_(f)), 3)
    hill = t.layer("hill", pivot=(256, 484), s=B(lambda f: (100 * (0.3 + 0.7 * swell_(f)) if swell_(f) > 0.01 else 0, 100 * swell_(f)), 2 if t.enters else 9))
    h = spline((48, 476, 0), (94, 432), (176, 406), (256, 398), (336, 406), (418, 432), (464, 476, 0), (256, 492))
    hill.stroke(h, grass.dark, 16)
    hill.fill(h, lin((160, 400), (330, 490), "#7fdc58", "#58b947", "#2e9a3c"))
    hill.stroke(spline((84, 450), (118, 428), (182, 413), (256, 406), (330, 413), closed=False), lin((92, 440), (330, 409), (0, "#ffffff", 0.2), (0.3, "#ffffff", 0.75), (1, "#ffffff", 0)), 5)
    for x, y, z in ((98, 458, 44), (150, 436, 18), (206, 466, 84), (330, 470, 84), (372, 438, 18), (418, 458, 44)):
        riding(hill, s, x, y, z).stroke(svg(f"M{x - 9} {y} L{x - 5} {y - 15} L{x} {y} L{x + 5} {y - 18} L{x + 10} {y}")[0], grass.dark, 5, o=75)
    for x, y, r, z in ((128, 462, 9, 60), (394, 464, 9, 62), (296, 476, 7, 100)):
        d = riding(hill, s, x, y, z)
        d.fill(star(x, y, r * 1.5, r * 0.75, 6, round_out=5), "#ffffff")
        d.fill(ell(x, y, r * 0.5), "#ffb400")

    # ---- the tree ----
    tall = come(t, (0, 0.0), (up, 0.0, "out"), (up + 16, 1.05), (up + 25, 0.98), (up + 34, 1), (END, 1))
    thin = come(t, (0, -0.3), (up, -0.3, "out"), (up + 18, 0.03), (up + 27, 0), (land, 0, "out"), (land + 4, 0.05), (land + 11, -0.012), (land + 19, 0.008), (land + 28, 0), (END, 0))
    lean = add(come(t, (0, 0), (up, 0.0), (22, -0.05), (34, 0.03), (48, -0.012), (land, 0), (land + 8, 0.018), (land + 20, -0.012), (land + 33, 0), (END, 0)), t.live(sway(0.012, 1, -0.1)))
    whole = [0, *range(up, 100, 2), *range(100, END, 9), END] if t.enters else 9
    tree = pose(t, "tree", None, (256, 432), lean=lean, squash=thin, k=tall, step=whole)

    def heap(name, cx, cy, rx, ry, z, seed, born, dl=0.0, n=9):
        """A ball of leaves at the depth z. It swells out of its bough, and rustles when the roof comes down."""
        size = come(t, (0, 0.0), (born, 0.0, "out"), (born + 10, 1.09), (born + 18, 0.97), (born + 26, 1), (land + 2, 1), (land + 8, 1.05), (land + 17, 0.98), (land + 27, 1), (END, 1))
        at = deep(s, z).at
        rx_, ry_ = (t.live(sway(a, 1, p), (90, 172)) for a, p in ((2.6, seed * 0.13), (2.2, seed * 0.17 + 0.2)))

        def place(f):
            p = at(f, cx, cy)
            return p[0] - cx + rx_(f), p[1] - cy + ry_(f)
        fr = [born, *range(born + 2, born + 28, 3), *range(land, land + 30, 4), *range(land + 38, END, 9), END] if t.enters else 9
        l = t.layer(name, tree, pivot=(cx, cy), ip=born if t.enters else 0, d=B(place, fr), s=B(lambda f: (100 * max(size(f), 0),) * 2, fr), r=B(t.live(sway(1.4, 1, seed * 0.21)), 9))
        clump(l, cx, cy, rx, ry, seed, n, [tone(c, dl) for c in PINE], yaw=yaw, step=step)
    heap("leaves back l", 146, 210, 80, 68, -44, 3, 10, -0.05)
    heap("leaves back r", 362, 208, 80, 68, -48, 7, 11, -0.05)
    heap("leaves l", 162, 136, 90, 72, -10, 21, 12, -0.012)
    heap("leaves r", 348, 134, 88, 72, -16, 25, 14, -0.02)

    tr = t.layer("trunk", tree)
    trunk = spline((176, 436, 0), (208, 410), (220, 366), (222, 300), (230, 230), (256, 210), (282, 230), (290, 300), (292, 366), (304, 410), (336, 436, 0), (292, 426), (256, 440), (220, 426))
    trunk = deep(s, lambda x, y: 26 * clamp((y - 370) / 60) * clamp(abs(x - 256) / 60))(trunk)
    boughs = [(limb((240, 372, 17), (206, 322, 13), (168, 286, 10), (116, 258, 5)), (240, 372), 40), (limb((272, 372, 17), (306, 322, 13), (346, 286, 10), (398, 254, 5)), (272, 372), 44)]
    arms = [deep(s, lambda x, y, r=r, z=z: z * clamp(math.hypot(x - r[0], y - r[1]) / 150))(p) for p, r, z in boughs]
    tr.stroke([*arms, trunk], bark.dark, 16)
    hi, mid, lo = bark.fill
    for p in (*arms, trunk):
        tr.fill(p, lin((190, 250), (350, 440), mix(hi, bark.hi, 0.35), hi, mid, lo, mix(lo, bark.dark, 0.3)))
    girth = 36
    tr.stroke(spline((206, 418), (225, 374), (229, 318), closed=False), bark.hi, 4, o=70)
    tr.stroke([deep(s, 30)(q) for q in (spline((188, 310), (160, 290), (124, 268), closed=False), spline((320, 316), (346, 296), (384, 272), closed=False))], bark.hi, 4, o=60)
    tr.stroke([s.wrap(q, girth) for q in (spline((282, 402), (278, 366), (280, 330), closed=False), spline((236, 414), (243, 388), closed=False), spline((262, 424), (266, 410), closed=False))], bark.dark, 5.5, o=65)

    # ---- the house: a true box under a true roof ----
    front_z, eave_z, back_z, deck_z = 48, 66, -62, 76

    def corner(x, y, z, z0):
        """A corner drawn at (x, y) on the plane z0, moved back to z."""
        return lambda f: s.xyz(f, x - 256, y - z0 * far, z)

    def quad(*corners):
        return s.morph(lambda f: Path([(*c(f),) * 3 for c in corners]))

    def seam(a, b):
        return s.morph(lambda f: Path([(*a(f),) * 3, (*b(f),) * 3], False))
    wide = come(t, (0, 0.0), (floor, 0.0, "out"), (floor + 9, 1.07), (floor + 16, 0.98), (floor + 23, 1), (END, 1))
    thud = come(t, (0, 0), (land, 0, "out"), (land + 4, 9), (land + 11, -4), (land + 19, 1.6), (land + 28, 0), (END, 0))
    deck = t.null("deck", tree, pivot=(256, 290), d=B(lambda f: (0, thud(f)), whole), s=B(lambda f: (100 * wide(f), 100 * smooth((f - floor) / 5) if t.enters else 100), whole))

    dk = t.layer("deck", deck)
    x0, x1, y0, y1 = 136, 376, 276, 299
    face = deep(s, deck_z)(rrect(x0, y0, x1 - x0, y1 - y0, 6))
    for x, shade in ((x0, bark.fill[1]), (x1, bark.fill[2])):
        side = quad(corner(x, y0, deck_z, deck_z), corner(x, y0, back_z, deck_z), corner(x, y1, back_z, deck_z), corner(x, y1, deck_z, deck_z))
        dk.paint(side, (bark.dark, 100, 14), shade)
    top_ = quad(corner(x0, y0, deck_z, deck_z), corner(x0, y0, back_z, deck_z), corner(x1, y0, back_z, deck_z), corner(x1, y0, deck_z, deck_z))
    dk.paint(top_, (bark.dark, 100, 14), mix(bark.fill[0], "#e8b06c", 0.5))
    dk.paint(face, (bark.dark, 100, 14), lin((140, 276), (370, 300), *bark.fill), (bark.hi, 40, 3))
    dk.stroke([deep(s, deck_z)(poly((x, y0 + 5), (x, y1 - 4), closed=False)) for x in (176, 216, 256, 296, 336)], bark.dark, 4, o=60)

    raised = come(t, (0, 0.0), (walls, 0.0, "out"), (walls + 11, 1.10), (land - 2, 0.97), (land, 1.0, "out"), (land + 4, 0.90), (land + 11, 1.02), (land + 19, 0.99), (land + 28, 1), (END, 1))
    hs = t.layer("house", deck, pivot=(256, 272), ip=walls if t.enters else 0, s=B(lambda f: (100 * (1 + 0.35 * (1 - raised(f)) * (raised(f) > 0.5)), 100 * raised(f)), [walls, *range(walls + 2, 100, 2), END] if t.enters else 9))
    F = deep(s, front_z)
    low = 273
    if t.enters:
        # As long as it has no roof we look into it.
        hs.paint(quad(*[corner(256 + sx * 82, 162, z, front_z) for sx, z in ((-1, front_z), (-1, back_z + 14), (1, back_z + 14), (1, front_z))]), (plank.dark, 100, 14), lin((180, 140), (330, 164), "#7a4526", "#40200f"))
    for sx, light_ in ((-1, 0.18), (1, -0.42)):
        x_top, x_low = 256 + sx * 82, 256 + sx * 76
        side = quad(corner(x_top, 162, front_z, front_z), corner(x_top, 162, back_z + 14, front_z), corner(x_low, low, back_z + 14, front_z), corner(x_low, low, front_z, front_z))
        c = mix(plank.fill[1], plank.hi, light_) if light_ > 0 else mix(plank.fill[1], plank.dark, -light_)
        hs.paint(side, (plank.dark, 100, 14), c)
        hs.stroke([seam(corner(256 + sx * lerp(82, 76, k), lerp(162, low, k), front_z, front_z), corner(256 + sx * lerp(82, 76, k), lerp(162, low, k), back_z + 14, front_z)) for k in (0.25, 0.45, 0.65, 0.85)], plank.dark, 4, o=55)
    wall = F(poly((174, 162), (338, 162), (332, low), (180, low), r=4))
    hs.paint(wall, (plank.dark, 100, 14), lin((180, 170), (330, 270), *plank.fill), (plank.hi, 60, 3))
    hs.stroke([F(poly((179, y), (334, y), closed=False)) for y in (188, 209, 230, 251)], plank.dark, 4.5, o=55)
    hs.fill(wall, lin((256, 156), (256, 214), (0, "#4a1430", 0.55), (1, "#4a1430", 0)))
    door = join(arc(290, 220, 27, 29, 180, 360, 5), poly((317, low - 1), (263, low - 1), closed=False))
    hs.paint(F(door), (plank.dark, 100, 14), lin((264, 194), (316, 282), "#d07c42", "#a45428", "#743416"))
    hs.stroke([F(poly((281, 196), (281, 270), closed=False)), F(poly((299, 196), (299, 270), closed=False))], "#4d1f0c", 4, o=70)
    hs.stroke(F(arc(290, 220, 22, 24, 190, 280, 3)), "#f0a868", 3, o=70)
    hs.fill(F(ell(273, 242, 5)), GOLD.fill[1])

    # The window, and who lives behind it.
    on = come(t, (0, 0.0), (light, 0.0, "hold"), (light + 2, 1.0), (light + 5, 0.3), (light + 9, 1), (END, 1)) if t.enters else (lambda f: 1.0)
    warm = add(come(t, (0, 0.0), (light, 0.0, "hold"), (light + 3, 1.0), (light + 6, 0.4), (light + 16, 1), (END, 1)), t.live(sway(0.12, 1, 0.2)))
    pane = rrect(189, 194, 54, 54, 9)
    wk = [light - 1, *range(light, light + 18, 2), 110, 128, 146, 163, END] if t.enters else 9
    hs.fill(F(pane), B(lambda f: mix("#2b437c", "#ffcb4a", on(f)), wk) if t.enters else "#ffcb4a")
    hs.fill(F(pane), rad((216, 240), 36, (0, "#ffffff", 0.9), (1, "#ffe27a", 0)), o=B(lambda f: 90 * clamp(warm(f)), wk))
    halo_ = t.layer("glow", deck, pivot=(0, 0), ip=light if t.enters else 0, d=B(lambda f: F.at(f, 216, 224), step), o=B(lambda f: 80 * clamp(warm(f)), wk))
    glow(halo_, (0, 0), 92, "#ffd45c", 0.55)
    room = t.layer("tenant", deck, pivot=(256, 272), ip=light + 4 if t.enters else 0).clip(F(pane))
    look0 = light + 8
    peeps = come(t, (0, 48), (look0, 48, "out"), (look0 + 10, -5), (look0 + 17, 2), (look0 + 24, 0), (END, 0))
    side_ = add(come(t, (0, 0), (look0 + 8, 0), (look0 + 15, -1), (look0 + 24, -1), (look0 + 32, 0.7), (look0 + 44, 0), (END, 0)), t.live(sway(1, 1, 0.12), (130, 176)))
    fur, cap_ = enamel("#e07f35"), enamel("#3f7be8")
    fr = [light + 4, *range(look0, look0 + 48, 3), *range(look0 + 54, END, 9), END] if t.enters else 9
    deepin = deep(s, 26)
    g = room.group(pivot=(290, 240), s=(80, 80), d=B(lambda f: (deepin.at(f, 216, 240)[0] - 290 + 2.5 * side_(f), peeps(f) - 14 + 1.0 * math.sin(TAU * 2 * f / END)), fr), r=B(lambda f: 5 * side_(f), fr))
    for sx in (-1, 1):
        ear = Path([(290 + sx * 8, 226, 290 + sx * 8, 226, 290 + sx * 10, 214), (290 + sx * 21, 202) * 3, (290 + sx * 24, 232, 290 + sx * 26, 218, 290 + sx * 24, 232)])
        g.paint(ear, (fur.dark, 100, 10), fur.fill[1])
    head = spline((290, 215), (312, 223), (319, 242), (310, 260), (290, 266), (270, 260), (261, 242), (268, 223))
    g.paint(head, (fur.dark, 100, 11), lin((270, 218), (310, 262), *fur.fill))
    face = g.group(d=B(lambda f: (6 * side_(f) + 0.12 * yaw(f), 0), fr))
    face.fill([ell(281, 253, 11, 9), ell(299, 253, 11, 9)], "#ffe6c4")
    lids_ = (look0 + 28,) if t.enters else (44, 118, 131)

    def shut(f):
        return max(smooth((f - a) / 3) * (1 - smooth((f - a - 4) / 4)) for a in lids_)
    winks = sorted({0, END, *[a + k for a in lids_ for k in (0, 2, 3, 5, 7, 8)]})
    for sx in (-1, 1):
        e = face.group(pivot=(290 + sx * 12, 240), s=B(lambda f: (100, 100 - 90 * shut(f)), winks))
        e.fill(ell(290 + sx * 12, 240, 8.2, 9.4), "#2a1420")
        e.fill(ell(290 + sx * 12 - 2.6, 236, 3.2), "#ffffff")
    face.fill(ell(290, 249, 4.4, 3.2), "#7a2a24")
    cap = spline((266, 226, 0), (276, 206), (300, 196), (326, 206), (334, 226, 0), (318, 216), (312, 226, 0), (290, 219))
    tip = g.group(pivot=(300, 206), r=B(lambda f: -14 * side_(max(0, f - 3)), fr))
    tip.paint(cap, (cap_.dark, 100, 10), lin((270, 200), (330, 230), *cap_.fill))
    g.stroke(spline((267, 225), (290, 217), (313, 225), closed=False), cap_.dark, 15)
    g.stroke(spline((267, 225), (290, 217), (313, 225), closed=False), "#ffffff", 7)
    tip.paint(ell(333, 228, 6), (cap_.dark, 100, 8), "#ffffff")

    fs = t.layer("window", deck, pivot=(256, 272), ip=walls if t.enters else 0, s=hs.tr["s"])
    fs.stroke(F(pane), plank.dark, 16)
    fs.stroke(F(pane), plank.fill[0], 5)
    sill = F(rrect(180, 249, 72, 13, 5))
    fs.paint(sill, (roof.dark, 100, 12), lin((184, 246), (248, 260), *roof.fill), (roof.hi, 60, 3))
    for i, x in enumerate((194, 209, 224, 239)):
        # Something is in flower on the sill.
        c = riding(fs, s, x, 246, front_z + 6)
        c.fill(ell(x, 247, 7.5, 5), "#1c8069")
        c.fill(ell(x, 245, 4.4), ("#ffffff", "#ffd23f")[i % 2])

    # ---- the roof comes down on it ----
    ks = come(t, (0, 0.0), (land - 17, 0.0, "lin"), (land - 14, 0.35, "in"), (land, 1), (END, 1))
    high = come(t, (0, -76), (land - 17, -76, "lin"), (land - 14, -78, "in"), (land, 0, "out"), (land + 4, 10), (land + 11, -4), (land + 19, 1), (land + 28, 0), (END, 0))
    tip_ = come(t, (0, 14), (land - 14, 14), (land, -3, "out"), (land + 6, 2.5), (land + 14, -1), (land + 22, 0), (END, 0))
    rf = t.layer("roof", deck, pivot=(256, 130), ip=land - 17 if t.enters else 0, d=B(lambda f: (0, high(f)), whole), r=B(tip_, whole), s=B(lambda f: (100 * ks(f),) * 2, whole))
    gable = F(poly((256, 80), (350, 166), (162, 166), r=4))
    rf.paint(gable, (plank.dark, 100, 13), lin((170, 100), (340, 170), *plank.fill))
    rf.fill(gable, lin((256, 88), (256, 146), (0, "#4a1430", 0.5), (1, "#4a1430", 0)))
    rf.paint(F(ell(256, 138, 14)), (plank.dark, 100, 11), B(lambda f: mix("#2b437c", "#ffe07a", on(f)), wk) if t.enters else "#ffe07a")
    rf.stroke([F(poly((256, 125), (256, 151), closed=False)), F(poly((243, 138), (269, 138), closed=False))], plank.dark, 4)
    ridge, eaves = (256, 60), 168
    for sx in (-1, 1):
        # Its two slopes run back from the front edge; courses of tiles on them.
        ex = 256 + sx * 126
        slope = quad(corner(*ridge, eave_z, eave_z), corner(*ridge, back_z, eave_z), corner(ex, eaves, back_z, eave_z), corner(ex, eaves, eave_z, eave_z))
        rf.paint(slope, (roof.dark, 100, 14), roof.fill[0] if sx < 0 else roof.fill[1])
        for i in range(1, 5):
            k = i / 5
            a, b = corner(256 + sx * 126 * k, lerp(60, eaves, k), eave_z, eave_z), corner(256 + sx * 126 * k, lerp(60, eaves, k), back_z, eave_z)
            rf.stroke(seam(a, b), roof.dark, 4.5, o=55)
        rf.stroke(seam(corner(256 + sx * 6, 66, 6, eave_z), corner(256 + sx * 120, eaves - 5, 6, eave_z)), roof.dark, 4, o=40)
    R = deep(s, eave_z)
    slabs = poly((256, 60), (382, 168), (366, 194), (256, 102), (146, 194), (130, 168), r=6)
    rf.paint(R(slabs), (roof.dark, 100, 15), lin((150, 90), (370, 190), *roof.fill), (roof.hi, 70, 4))
    for sx in (-1, 1):
        for k in (0.2, 0.4, 0.6, 0.8):
            x, y = 256 + sx * lerp(0, 118, k), lerp(81, 181, k)
            rf.stroke(R(poly((x + sx * 9, y - 12), (x - sx * 6, y + 11), closed=False)), roof.dark, 4.5, o=60)
        rf.stroke(R(poly((256 + sx * 16, 78), (256 + sx * 104, 154), closed=False)), "#ffd0c0", 4, o=70) if sx < 0 else None
    hops = come(t, (0, 0), (land, 0, "out"), (land + 7, -16, "in"), (land + 14, 0, "out"), (land + 18, -5, "in"), (land + 22, 0), (END, 0))
    ball = riding(rf, s, 256, 38, 6).group(d=B(lambda f: (0, hops(f)), whole))
    ball.stroke(ell(256, 38, 12), GOLD.dark, 14)
    body(ball, ell(256, 38, 12), GOLD, w=4, edge=0.1, hi=0, lo=0)

    # ---- what hangs from the floor ----
    lw = t.layer("rails", deck, ip=floor + 8 if t.enters else 0)
    stand = come(t, (0, 0.0), (floor + 8, 0.0, "out"), (floor + 17, 112), (floor + 25, 100), (END, 100))
    for a, b in ((144, 170), (342, 368)):
        g = lw.group(pivot=(256, 278), s=B(lambda f: (100, stand(f)), whole))
        P = deep(s, deck_z - 4)
        rail = [P(poly((a, 246), (a, 277), closed=False)), P(poly((b, 246), (b, 277), closed=False)), P(poly((a - 4, 246), (b + 4, 246), closed=False))]
        g.stroke(rail, plank.dark, 15)
        g.stroke(rail, plank.fill[0], 5.5)

    def hang(name, x, y, z, t0, first, late_, amp):
        """It is let down on its ropes, brakes and swings itself out; afterwards it stirs, each in its own time."""
        out_ = come(t, (0, 0.0), (t0, 0.0, "in"), (t0 + 9, 1.10, "out"), (t0 + 14, 0.95), (t0 + 19, 1), (END, 1))
        turn = add(come(t, (0, first), (t0 + 6, first), (t0 + 17, -0.72 * first), (t0 + 29, 0.45 * first), (t0 + 42, -0.22 * first), (t0 + 56, 0.07 * first), (t0 + 70, 0), (END, 0)), t.live(sway(amp, 1, late_), (138, 176)))
        k = [t0, *range(t0 + 2, t0 + 22, 2), *range(t0 + 25, t0 + 72, 4), *range(t0 + 80, END, 9), END] if t.enters else 9
        at = deep(s, z).at
        return t.layer(name, deck, pivot=(x, y), ip=t0 if t.enters else 0, d=B(lambda f: tuple(p - q for p, q in zip(at(f, x, y), (x, y))), k), r=B(turn, k), s=B(lambda f: (100 * cos(yaw(f)), 100 * out_(f)), k))
    cord, rope = "#5a3410", "#f0d09a"
    ld = hang("ladder", 256, 292, deck_z, lets, 7, -0.06, 1.5)
    ropes = [spline((x, 292), (x - 2, 340), (x + 1, 398), closed=False) for x in (238, 274)]
    ld.stroke(ropes, cord, 12)
    for i in range(5):
        rung = poly((234, 314 + i * 20), (278, 314 + i * 20), closed=False)
        ld.stroke(rung, plank.dark, 16)
        ld.stroke(rung, plank.fill[0], 6.5)
    ld.stroke(ropes, rope, 4.5)
    sn = hang("sign", 158, 292, deck_z - 8, lets + 5, 26, -0.1, 3.5)
    for x in (142, 174):
        sn.stroke(poly((x, 290), (x, 326), closed=False), cord, 9)
        sn.stroke(poly((x, 290), (x, 326), closed=False), rope, 3.4)
    part(sn, rrect(126, 322, 64, 54, 9), plank, w=5, edge=4, ang=60)
    two = text("2", FONT, 50, 158, 349, 0)
    sn.stroke(two, plank.dark, 11)
    sn.fill(two, lin((142, 330), (174, 370), *GOLD.fill[1:6]))
    heap("leaves low l", 106, 252, 52, 44, 44, 31, 18, 0.012, 7)
    heap("leaves low r", 402, 250, 52, 44, 40, 35, 20, 0.0, 7)
    sg = hang("swing", 354, 292, deck_z - 8, lets + 10, -34, -0.16, 5)
    for x in (338, 370):
        sg.stroke(poly((x, 290), (x, 378), closed=False), cord, 11)
        sg.stroke(poly((x, 290), (x, 378), closed=False), rope, 4.5)
    part(sg, rrect(324, 374, 60, 15, 6), roof, w=5, edge=3, ang=80, skirt=14)

    if t.enters:
        # The roof shakes a few leaves out of the crown.
        for i, (x, y, dx, dy) in enumerate(((112, 150, -40, 150), (150, 90, -76, 120), (390, 130, 52, 150), (356, 84, 84, 130), (420, 220, 26, 190), (88, 230, -30, 190))):
            blown(t, "leaf", x, y, land + 1 + 2 * (i % 3), 40 + 4 * (i % 3), (x + dx, y + dy), ("#5fcf98", "#a4f0ac", "#2fa57c")[i % 3], PINE[0], 1.0, i)
        spark(t, 150, 100, 126, 36, dur=44)
    else:
        spark(t, 148, 104, 22, 36, dur=44)
        spark(t, 256, 36, 104, 34, dur=44)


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


@trophy("rescuer_10", fit=(0.935, (252, 254)), acts=True)
def helicopter(t):
    """The life-ring had to learn to fly. It comes out of the distance nose first, brakes, and the ring swings on;
    then it hangs in the air, and the smallest passenger waves from the door."""
    red, steel = enamel("#ee3340"), SILVER
    white = Mat(red.line, ["#ffffff", "#f2f5fb", "#cfd8e8"], "#ffffff", "#8592b3")
    here = 56                                          # it has arrived
    yaw = add(come(t, (0, 118, "out"), (here, 44), (here + 22, 22), (here + 44, 32), (END, 32)), t.live(sway(12)))
    pitch = come(t, (0, 2), (30, 6), (here, 20), (here + 26, 12), (END, 13))
    keys = Glide([*range(0, 80, 6), 80, 90, 100, 112, 126, 144, 162], yaw, 44) if t.enters else swing()
    size = come(t, (0, 0.0, "out"), (14, 0.22, "io"), (here, 1.05), (here + 24, 0.985), (here + 44, 1), (END, 1))
    far = come(t, (0, 214), (18, 176, "io"), (here, -20), (here + 24, 8), (here + 46, 0), (END, 0))
    high = add(come(t, (0, -92), (18, -58), (38, 40, "io"), (here + 4, 10), (here + 26, -5), (here + 46, 0), (END, 0)), t.live(sway(6, 1, 0.0)))
    bank = add(come(t, (0, -4), (22, -15), (38, -12, "io"), (here + 2, 10), (here + 24, -5), (here + 44, 2), (here + 62, 0), (END, 0)), t.live(sway(1.7, 1, 0.3)))
    c = (208, 198)
    A, H, D = 122, 86, 92                              # the cabin: half as long, high, deep

    def view(f):
        return View(yaw(f), pitch(f), c=c)

    def at(f, *p):
        return view(f).at(*p)

    def flat(path, z):
        """A drawing in the upright plane of the flight, z in front of it."""
        return Morph(lambda f: path.map(lambda x, y, v=view(f): v.at(x, y, z)), keys)

    def m(fn):
        return Morph(fn, keys)
    fly = t.null("fly", pivot=c, d=B(lambda f: (far(f), high(f)), 3), r=B(bank, 3), s=B(lambda f: (100 * size(f),) * 2, 3))
    cabin = Egg(view, (A, H, D), step=keys)

    # ---- the ring on its rope: it lags behind and swings on
    hook = (c[0], c[1] + H * cos(13) - 2)
    swing_ = add(come(t, (0, 0), (20, -16), (40, -30, "io"), (here + 8, 38), (here + 32, -22), (here + 54, 12), (here + 76, -6), (here + 96, 2), (END, 0)), t.live(sway(4.6, 1, 0.12)))
    line = t.null("line", fly, pivot=hook, r=B(lambda f: swing_(f) - bank(f), 3))
    L, R, r = 142, 45, 15.5
    rope = t.layer("rope", line)
    drawn = poly((hook[0], hook[1]), (hook[0], hook[1] + L - R - 18), closed=False)
    rope.stroke(drawn, "#5a3a18", 14)
    rope.stroke(drawn, "#f3d9a4", 6)
    whirl = add(come(t, (0, -120), (here, 40), (here + 40, -52), (here + 84, -24), (END, -30)), t.live(sway(17, 1, 0.2)))
    rk = Glide([*range(0, 150, 9), 150, 164], whirl, 44) if t.enters else swing()
    o = (hook[0], hook[1] + L)

    def hoop(a0=0, a1=360, dx=0.0, dy=0.0):
        n = 8 if a1 - a0 >= 360 else 1
        return Morph(lambda f: arc(o[0] + dx, o[1] + dy, R * (abs(cos(whirl(f))) + 0.02), R, a0, a1, n), rk)
    buoy_ = t.layer("buoy", line)
    eye_ = ell(o[0], o[1] - R - 20, 9)
    buoy_.stroke(eye_, GOLD.dark, 15)
    buoy_.stroke(eye_, GOLD.fill[1], 6)
    whole = hoop()
    buoy_.paint(whole, ("#7a0f1c", 100, 2 * r + 15), (lin((o[0] - 50, o[1] - 50), (o[0] + 46, o[1] + 50), "#ff7a72", "#ee3340", "#b3122c"), 100, 2 * r))
    for a in (45, 135, 225, 315):
        buoy_.stroke(hoop(a - 19, a + 19), "#1b5fc4", 2 * r + 1, cap=1)
        buoy_.stroke(hoop(a - 14, a + 14), lin((o[0] - 50, o[1] - 50), (o[0] + 50, o[1] + 50), "#ffffff", "#eaf0fb", "#aebcd8"), 2 * r, cap=1)
    buoy_.stroke(hoop(dx=4, dy=6), "#2a1048", r * 0.7, o=20)
    buoy_.stroke(hoop(dx=-3.5, dy=-5), "#ffffff", r * 0.42, o=62)

    # ---- what is behind the cabin: the far skid, the tail
    def skids(z, name):
        l = t.layer(name, fly)
        s = 1 if z > 0 else -1
        legs = [m(lambda f, x=x: poly(at(f, x * 0.8, H - 16, s * 40), at(f, x, 118, z), closed=False)) for x in (-56, 60)]
        l.stroke(legs, steel.dark, 19)
        l.stroke(legs, steel.fill[1], 8)
        rail = m(lambda f: spline(at(f, -140, 95, z), at(f, -118, 114, z), at(f, -74, 119, z), (*at(f, 122, 119, z), 0), closed=False))
        l.paint(rail, (steel.dark, 100, 25), (lin((0, c[1] + 104), (0, c[1] + 130), *steel.fill[:6]), 100, 11))
    skids(-62, "far skid")
    tail = t.layer("tail", fly)
    p0, p1 = (34, -14, 0), (252, -56, 0)

    def wing(s):
        q = m(lambda f: poly(at(f, 216, -52, s * 8), at(f, 252, -58, s * 6), at(f, 256, -56, s * 56), at(f, 230, -50, s * 56), r=5))
        tail.paint(q, (red.dark, 100, 14), "#c9d3e6" if s < 0 else "#ffffff", (red.fill[2], 100, 3))
    wing(-1)
    boom = m(lambda f: tube(at(f, *p0), 42, at(f, *p1), 13))
    tail.paint(boom, (red.dark, 100, 15), lin((c[0] + 90, c[1] - 90), (c[0] + 120, c[1] + 30), "#ff8f86", "#f4414b", "#c01a34", "#8e0f28"))
    tail.stroke(m(lambda f: poly(at(f, 112, -64, 16), at(f, 236, -67, 8), closed=False)), "#ffd0c8", 5, o=75)
    fin = poly((226, -58), (262, -134), (294, -134), (276, -50), r=9)
    lay = slab3(tail, fin, 11, view, red, step=keys, n=3)
    tail.paint(lay(fin)[0], lin((c[0] + 190, c[1] - 130), (c[0] + 240, c[1] - 40), "#ff8f86", "#f4414b", "#b3142f"), ("#ffb8b0", 80, 3))
    wing(1)
    tail.fill([flat(p.rot(-10, (150, -33)), 27) for p in text("10", FONT, 40, 150, -33, 0)], "#ffffff")
    # The small rotor on the near side of the fin.
    q0 = (272, -104)
    tail.fill(flat(ell(*q0, 37), 15), "#dfe8f7", o=40)
    tail.stroke(flat(ell(*q0, 37), 15), "#e4faff", 3, o=55)
    turned = B(lambda f: (100 * abs(cos(yaw(f))) + 1, 100), keys)
    small = tail.group(d=B(lambda f: at(f, *q0, 16), keys), s=turned).group(r=K((0, 0, "lin"), (END, 360 * 9)))
    for a in (0, 90):
        blade = rrect(-34, -6, 68, 12, 6).rot(a, (0, 0))
        small.fill(blade, "#ffffff", o=62)
    knob = tail.group(d=B(lambda f: at(f, *q0, 19), keys))
    part(knob, ell(0, 0, 9), GOLD, w=4, edge=0.1, hi=0, lo=0, skirt=10)
    beacon = tail.group(d=B(lambda f: at(f, 280, -141, 0), keys))
    glow(beacon, (0, 0), 34, "#ff5a4a", 1.0, opacity=B(lambda f: 100 * smooth(math.sin(TAU * 3 * f / END) * 2.4), 4))
    part(beacon, ell(0, 0, 8), enamel("#ff5a4a"), w=3, edge=0.1, hi=0, lo=0, skirt=10)

    # ---- the cabin
    hull_ = cabin.shape()
    b = t.layer("cabin", fly)
    b.paint(hull_, (red.dark, 100, 15), rad((c[0] - 40, c[1] - 52), 190, "#ff9a90", "#f64552", "#d92238", "#8e0f28"))
    skin = t.layer("skin", fly).clip(hull_)
    belly = m(lambda f: Path([*cabin.belt(20, step=keys).fn(f).pts, *poly((c[0] + 190, c[1] + 40), (c[0] + 190, c[1] + 130), (c[0] - 190, c[1] + 130), (c[0] - 190, c[1] + 40)).pts]))
    skin.fill(belly, lin((c[0] - 60, c[1] + 10), (c[0] + 60, c[1] + 90), "#ffffff", "#f2f5fb", "#a9b7d4"))
    skin.stroke(cabin.belt(20), GOLD.fill[1], 8)
    for s in (0.62,):
        skin.stroke(cabin.shape(-7), lin((c[0] - 90, c[1] - 80), (c[0] + 60, c[1] + 40), (0, "#ffffff", 0.75), (0.5, "#ffffff", 0.05), (1, "#ffffff", 0)), 5)
    glass = lin((c[0] - 110, c[1] - 60), (c[0] - 10, c[1] + 20), "#e4fbff", "#7fd0ff", "#1f6fd8")
    for pane, z in ((spline((-86, 8), (-86, -46, 0), (-62, -50), (-36, -40, 0), (-32, 4, 0), (-58, 10)), 1), (spline((-95, 8), (-95, -46, 0), (-118, -50), (-142, -38, 0), (-146, 4, 0), (-120, 10)), 2)):
        w = cabin.lay(pane)
        skin.paint(w, (red.dark, 100, 13), glass)
        if z == 1:
            skin.fill(cabin.lay(spline((-80, 2), (-80, -40), (-68, -44), (-66, -14), (-72, 5))), "#ffffff", o=66)
            skin.fill(cabin.lay(spline((-58, 4), (-55, -42), (-48, -42), (-49, -10), (-51, 5))), "#ffffff", o=32)
    door = cabin.lay(poly((-20, -45), (34, -45), (34, 13), (-20, 13), r=9))
    skin.paint(door, (red.dark, 100, 14), lin((c[0], c[1] - 60), (c[0] + 60, c[1] + 20), "#4a2140", "#2a1230"))
    warm = t.live(sway(8, 2))
    skin.fill(door, rad((c[0] + 56, c[1] + 12), 74, (0, "#ffcf6b", 0.8), (1, "#ff9a3c", 0)))
    cross = poly(*[(x - 62, y + 36) for x, y in ((-4, -10), (4, -10), (4, -4), (12, -4), (12, 4), (4, 4), (4, 10), (-4, 10), (-4, 4), (-12, 4), (-12, -4), (-4, -4))])
    skin.fill(cabin.lay(cross, fine=False), "#e0222f")

    # ---- the passenger: a seed with a sprout on its head
    peep = come(t, (0, 46), (here + 40, 46, "out"), (here + 54, -6), (here + 66, 2), (here + 78, 0), (END, 0))
    wave = (lambda f: during(f, here + 52, here + 104, 9)) if t.enters else (lambda f: during(f, 42, 112, 12))
    lids = (lambda f: 1 - 0.92 * max(during(f, a, a + 7, 3) for a in ((here + 114,) if t.enters else (20, 124, 134))))
    inside = t.layer("passenger", fly).clip(door)
    seat = (lambda f: cabin.at(f, 1, -4, 0.86))
    s = inside.group(d=B(lambda f: (seat(f)[0], seat(f)[1] + peep(f)), 3 if t.enters else keys), r=B(add(lambda f: -0.8 * bank(f) - 6 * wave(f), t.live(sway(3, 1, 0.1))), 4), s=(98, 98))
    seed, green = enamel("#ffbf2e"), enamel("#5cd048")
    s.stroke(poly((0, -22), (0, -40), closed=False), green.dark, 11)
    for i in (-1, 1):
        lf = s.group(pivot=(0, -38), r=B(lambda f, i=i: i * (5 * math.sin(TAU * (2 * f / END + 0.1 * i)) + 7 * wave(f) * math.sin(f * 0.45)), 4))
        p = leaf(0, -38, i * 62, 26, 13)
        lf.stroke(p, green.dark, 9)
        lf.fill(p, green.fill[1 if i > 0 else 0])
    s.stroke(poly((0, -22), (0, -40), closed=False), green.fill[1], 4)
    for i in (-1, 1):
        arm = s.group(pivot=(i * 18, 2), r=B(lambda f, i=i: -i * (0 if i < 0 else 1) * wave(f) * (122 + 20 * math.sin(TAU * f / 15)), 2))
        q = spline((i * 18, 2), (i * 28, 12), (i * 31, 21), closed=False)
        arm.stroke(q, seed.dark, 14)
        arm.stroke(q, seed.fill[1], 6)
    shape = Path([(0, -30, -9, -28, 9, -28), (24, 6, 24, -16, 24, 22), (0, 27, 13, 27, -13, 27), (-24, 6, -24, 22, -24, -16)])
    s.stroke(shape, seed.dark, 13)
    body(s, shape, seed, w=4, edge=4)
    face = s.group(d=B(lambda f: (-0.22 * (yaw(f) - 32) - 2.4, 0), keys))
    for i in (-1, 1):
        e = face.group(pivot=(i * 9, 0), s=B(lambda f: (100, 100 * lids(f)), 2))
        e.fill(ell(i * 9, 0, 5.8, 7), "#3a1420")
        e.fill(ell(i * 9 - 1.8, -2.6, 2.4), "#ffffff")
    face.fill([ell(-16, 9, 4.2, 2.8), ell(16, 9, 4.2, 2.8)], "#ff7a4a", o=75)
    mouth = face.group(pivot=(0, 9), s=B(lambda f: (100, 62 + 44 * wave(f)), 3))
    mouth.fill(Path([(-6, 9, -6, 9, -4, 8), (6, 9, 4, 8, 6, 9), (0, 17, 5, 17, -5, 17)]), "#8a1f2a")
    sill = t.layer("sill", fly)
    edge = cabin.lay(spline((-23, 15), (6, 15), (37, 15), closed=False), 1.03)
    sill.paint(edge, (GOLD.dark, 100, 21), (lin((c[0], c[1] + 6), (c[0], c[1] + 24), *GOLD.fill[:6]), 100, 10))
    winch = t.layer("winch", fly)
    part(winch, ell(hook[0], hook[1] + 4, 15, 11), enamel("#ffb52e"), w=4, edge=0.1, hi=0, lo=0, skirt=12)
    skids(62, "near skid")

    # ---- the mast and the great rotor: a level disc, the same from every side
    mast = t.layer("mast", fly)
    x, y = c[0], c[1] - H * cos(13)
    part(mast, spline((x - 26, y - 14, 0), (x + 26, y - 14, 0), (x + 46, y + 16, 0), (x, y + 25), (x - 46, y + 16, 0), k=0.4), steel, w=6, edge=4)
    mast.stroke(poly((x, y - 50), (x, y - 12), closed=False), steel.dark, 26)
    mast.stroke(poly((x, y - 50), (x, y - 12), closed=False), lin((x - 9, 0), (x + 9, 0), *steel.fill[:6]), 12)
    y -= 52
    lift = add(come(t, (0, 0), (here - 14, -5, "io"), (here + 8, 7), (here + 30, -2), (here + 50, 0), (END, 0)), t.live(sway(0.8, 1, 0.5)))
    bl = t.layer("rotor", fly, pivot=(x, y), r=B(lift, 4))
    level = bl.group(pivot=(x, y), s=(100, 17))
    whole = ell(x, y, 186)
    level.fill(whole, rad((x, y), 186, (0, "#8fbbe8", 0.30), (0.7, "#8fbbe8", 0.42), (1, "#a9cff3", 0.55)))
    level.stroke(whole, "#7fa6d6", 9, o=80)
    level.stroke(whole, "#e4faff", 4, o=70)
    hub = level.group(pivot=(x, y), r=K((0, 0, "lin"), (END, 360 * 7)))
    for i in range(4):
        blade = hub.group(pivot=(x, y), r=i * 90)
        for a0, op in ((-26, 30), (-48, 17)):
            blade.fill(join(arc(x, y, 178, 178, a0, -2), arc(x, y, 46, 46, -2, a0)), "#a9d2f8", o=op)
        # It spins too fast for the eye: the blades are a shimmer in the disc, not four boards.
        blade.fill(poly((x - 2, y - 17), (x + 172, y - 28), (x + 180, y + 26), (x - 2, y + 14), r=7), lin((x, y), (x + 180, y), (0, "#ffffff", 0.75), (1, "#eef8ff", 0.42)))
    level.stroke(ell(x, y, 157), "#ffb457", 11, o=60)
    part(bl, ell(x, y - 2, 18, 13), GOLD, w=5, edge=3, skirt=13)
    if t.enters:
        spark(t, 126, 150, here + 58, 40, parent=fly, dur=36)
    else:
        spark(t, 126, 150, 6, 38, parent=fly, dur=36)
        spark(t, 302, 158, 92, 34, parent=fly, dur=36)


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
