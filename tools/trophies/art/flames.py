"""Days in a row: 7, 30, 100, 365. One fire, carried higher: a candle the wind cannot put out, a torch
that is tossed and caught, a bowl whose fire jumps out and back in, a sun with its year running round it."""
from acting import *  # noqa: F403
from art import trophy


def blaze(g, cx, y, w, h, tall, wide, lean, foot=None, fire=FIRE, seed=0.0, step=3, line=8, cycles=3):
    """A flame that acts: `tall` and `wide` scale it, `lean` throws its tip aside (px), `foot` moves it."""
    dark, outer, inner, core = fire
    foot = foot or (lambda f: (0.0, 0.0))

    def tongue(kw, kh, up, ds, kl, lick):
        def at(f):
            dx, dy = foot(f)
            return flame_path(cx + dx, y + dy - h * tall(f) * up, w * wide(f) * kw, h * tall(f) * kh, f, seed + ds, lean(f) * kl, lick, cycles)
        return Morph(at, step)
    m = tongue(1, 1, 0, 0, 1, 1)
    g.stroke(m, dark, line * 2 - 1)

    def ends(k):
        return B(lambda f: (cx + foot(f)[0], y + foot(f)[1] - h * tall(f) * k), step)
    g.fill(m, lin(ends(1), ends(0), *outer))
    g.stroke(m.inset(line * 0.6), lin(ends(1), ends(0), (0, inner[1], 0.9), (0.6, inner[0], 0.2), (1, inner[0], 0)), 4)
    g.fill(tongue(0.62, 0.60, 0.045, 0.17, 0.6, 1.2), lin(ends(0.62), ends(0), *inner))
    g.fill(tongue(0.32, 0.30, 0.07, 0.4, 0.3, 1.3), core)


def embers(t, parent, cx, y, n, spread_, rise, colours=("#ffd23f", "#ff8a1e", "#fff3b8"), lean=0.0, r=6):
    for i in range(n):
        t0 = round(i * (END - 60) / max(n - 1, 1))
        x = cx + spread_ * math.sin(i * 2.4)
        pts = [(x + lean * k * 60 + 14 * math.sin(k * 5 + i), y - rise * k * (0.8 + 0.3 * math.sin(i * 1.3))) for k in (0, 0.25, 0.5, 0.75, 1)]
        mote(t, pts, t0, t0 + 56, r * (0.7 + 0.3 * (i % 3)), colours[i % len(colours)], parent)


@trophy("streak_7", fit=(0.97, (256, 494)))
def candle(t):
    """A gust bends the candle and lays its flame flat, down to a last ember; it holds, and flares up again."""
    gust = (lambda f: during(f, 14, 72, 16))
    back = 66
    ground(t, y=470, r=160)
    wax = Mat(["#8a5a34", "#b98655", "#8a5a34"], ["#fffaf0", "#fbe8cb", "#e8c193"], "#ffffff", "#c08a52")
    # It goes over on the edge of its saucer, shaking, and rocks back when the wind drops.
    tip = keyed((0, 0), (16, 2.5), (40, -9), (52, -7), (back, -10, "in"), (back + 11, 5), (back + 24, -2.6), (back + 38, 1.2), (back + 52, 0), (END, 0))
    whole = t.null("saucer edge", pivot=(196, 474), r=B(lambda f: min(tip(f), 0) + 0.7 * math.sin(f * 0.7) * gust(f), 3))
    root = t.null("root", whole, pivot=(316, 474), r=B(lambda f: max(tip(f), 0), 3))
    soft = pose(t, "wax", root, (256, 400), step=3,
                lean=lambda f: -0.13 * during(f, 18, back + 6, 14) + 0.03 * (gust(f) * math.sin(f * 0.7 + 1)) + 0.11 * settle(f, back + 9, 1, 26, 0.05) * smooth((f - back - 4) / 7) * calm(f) + 0.05 * during(f, 2, 18, 8),
                squash=lambda f: 0.06 * during(f, 20, back, 14) - 0.09 * settle(f, back + 10, 1, 30, 0.06) * smooth((f - back) / 10) * calm(f))
    h = t.layer("holder back", root)
    ringc = spline((346, 420), (398, 372), (452, 382), (458, 428), (412, 448), (366, 440), closed=False)
    h.stroke(ringc, BRONZE.dark, 35)
    h.stroke(ringc, lin((346, 370), (458, 448), *BRONZE.fill), 19)
    h.stroke(ringc.move(-2, -4), BRONZE.hi, 4, o=80)
    dish = join(arc(256, 408, 140, 34, 180, 0, 6).reverse().reverse(), spline((396, 408, 0), (372, 444), (330, 462, 0), closed=False),
                arc(256, 462, 74, 14, 0, 180, 6), spline((182, 462, 0), (140, 444), (116, 408, 0), closed=False))
    h.stroke(dish, BRONZE.dark, 16)
    h.fill(dish, lin((116, 400), (396, 430), *round_bands(BRONZE)))
    rim = ell(256, 408, 140, 34)
    h.fill(rim, lin((130, 380), (390, 440), *BRONZE.fill[::-1]))
    h.stroke(rim, BRONZE.dark, 6)
    h.fill(ell(256, 412, 116, 25), lin((140, 390), (372, 436), "#6b2f12", "#94501f", "#c98350"))
    h.stroke(arc(256, 408, 131, 29, 12, 168, 6), BRONZE.hi, 5, o=90)
    glow(h, (256, 400), 130, "#ffb347", 0.4)
    cup = join(arc(256, 384, 62, 15, 180, 0, 6).reverse().reverse(), arc(256, 412, 56, 14, 0, 180, 6))
    h.stroke(cup, BRONZE.dark, 15)
    h.fill(cup, lin((194, 380), (318, 400), *round_bands(BRONZE)))
    c = t.layer("candle", soft)
    b = join(Path([(206, 196) * 3], False), spline((206, 196), (230, 178), (262, 190), (290, 172), (308, 192), closed=False),
             Path([(308, 384) * 3], False), arc(257, 384, 51, 12, 0, 180, 4))
    c.stroke(b, wax.dark, 15)
    c.fill(b, lin((206, 200), (308, 210), "#e9c79b", "#fff8ea", "#fffdf8", "#fbe4c2", "#e2b582"))
    c.fill(b, lin((256, 176), (256, 396), (0, "#ffc25a", 0.75), (0.35, "#ffc25a", 0), (0.7, "#a8622a", 0), (1, "#a8622a", 0.45)))
    melt = c.group(pivot=(238, 191), s=K((0, (100, 84)), (back + 20, (100, 84)), (back + 62, (100, 124)), (END, (100, 84))))
    p = spline((212, 195), (236, 183), (263, 193), (283, 181), (298, 187), (281, 219),
               (262, 210), (250, 235), (245, 286), (229, 282), (226, 225))
    melt.stroke(p, "#d18a42", 7)
    melt.fill(p, lin((240, 182), (241, 278), "#ffd572", "#fff0c7", "#ffe7a4"))
    melt.stroke(spline((239, 230), (236, 256), (237, 273), closed=False), "#ffffff", 6)
    # Seven points of light travel down a band of translucent wax.
    c.fill(rrect(265, 222, 34, 153, 14), lin((267, 222), (293, 222), "#cc6140", "#f89037", "#b45129"))
    for i in range(7):
        y = 236 + i * 21
        # The wind takes them from the top down; the fire gives them back one by one, from the foot up.
        off, on_ = 26 + 4 * i, back + 18 + 6 * (6 - i)
        lit_ = B(lambda f, a=off, b=on_: mix("#fff3a8", "#a34a26", smooth((f - a) / 7) * (1 - smooth((f - b) / 6))), 3)
        glow(c, (282, y), 24, "#ff9a2e", 1, opacity=K((0, 0), (on_, 0, "out"), (on_ + 8, 100), (on_ + 34, 0)))
        star7 = c.group(pivot=(282, y), s=K((on_, (100, 100), "out"), (on_ + 7, (175, 175)), (on_ + 22, (100, 100))))
        star7.fill(spark_path(10, 0.46).move(282, y), lit_)
    for p in (spline((206, 200), (206, 262), (213, 276), (222, 262), (224, 214), closed=False),):
        c.stroke(p, wax.dark, 5, o=45)
    drip = spline((292, 186, 0), (312, 190), (322, 214), (320, 262), (311, 274), (302, 262), (300, 216))
    c.stroke(drip, wax.dark, 13)
    c.fill(drip, lin((296, 180), (322, 270), "#ffffff", "#fdebcf", "#e8c193"))
    c.stroke(poly((310, 206), (311, 246), closed=False), "#ffffff", 5, o=85)
    c.stroke(poly((219, 214), (219, 350), closed=False), "#ffffff", 8, o=70)
    c.stroke(b, lin((206, 180), (308, 390), *wax.line), 7)
    c.stroke(spline((256, 190), (258, 172), (254, 156), closed=False), "#3a1d10", 9)
    # A small ruby on the saucer and two clusters of star anise.
    for s in (-1, 1):
        for i in range(2):
            x, y = 256 + s*(86 - 29*i), 395 + i*23
            pod = star(x, y, 23-i*5, 11-i*3, 6, rot=-73+s*13, round_out=4)
            body(h, pod, enamel("#a94629"), w=5, edge=2)
            h.fill(ell(x, y, 7-i), "#ffb64f")
    jewel(c, 256, 455, 16, "#e53443", BRONZE)
    tall = keyed((0, 1), (15, 1.05), (32, 0.62), (46, 0.5), (56, 0.27), (back + 3, 0.2, "out"), (back + 19, 1.03), (back + 32, 0.90), (back + 46, 1.02), (back + 60, 1), (END, 1))
    wide = keyed((0, 1), (32, 0.86), (56, 0.46), (back + 3, 0.4, "out"), (back + 16, 1.32), (back + 30, 0.94), (back + 46, 1.03), (back + 60, 1), (END, 1))
    blow = keyed((0, 0), (14, 22), (30, -104), (40, -84), (50, -96), (60, -34), (back + 4, -12), (back + 14, 26), (back + 28, -14), (back + 42, 7), (back + 56, 0), (END, 0))
    fire_at = t.null("light", soft, d=B(lambda f: (blow(f) * 0.45, 42 * (1 - tall(f))), 3))
    halo(t, (256, 118), 150, "#ff9a2a", 0.5, lambda f: 0.22 + 0.78 * tall(f), fire_at)
    f = t.layer("flame", soft)
    blaze(f, 256, 168, 78, 142, tall, wide, lambda f: blow(f) + 9 * math.sin(f * 0.68) * gust(f), seed=0.1)
    # What the wind carries: sparks off the wick and two leaves from outside.
    burst(t, soft, (240, 130), 9, 24, lambda g, i: g.fill(ell(0, 0, 4.5 + i % 3), ("#ffd23f", "#ff8a1e", "#fff3b8")[i % 3]), power=128, up=0.6, lead=186, spread_=44, dur=30, fall=0.1, stagger=3.4, seed=2, turn=0)
    for i, (y, t0, k, tint) in enumerate(((236, 16, 1.0, "#e9862a"), (330, 30, 0.8, "#8cc04a"))):
        flight = 40
        lf = t.layer("leaf", pivot=(0, 0), ip=t0, op=t0 + flight, s=K((t0, (0, 0), "out"), (t0 + 8, (100 * k, 100 * k)), (t0 + flight - 9, (100 * k, 100 * k), "in"), (t0 + flight, (0, 0))),
                     d=B(lambda f, y=y, t0=t0: (478 - 440 * smooth((f - t0) / flight), y - 90 * math.sin((f - t0) / 13)), 3, t0, t0 + flight),
                     r=B(lambda f, t0=t0: 40 - 11 * (f - t0), 3, t0, t0 + flight))
        p = leaf(0, 22, 0, 44, 22)
        lf.stroke(p, tone(tint, -0.28), 9)
        lf.fill(p, lin((-10, -20), (10, 22), tone(tint, 0.12), tint, tone(tint, -0.12)))
        lf.stroke(poly((0, 18), (0, -12), closed=False), tone(tint, -0.2), 2.6)
    burst(t, soft, (256, 120), 9, back + 6, lambda g, i: g.fill(ell(0, 0, 5 + i % 3), ("#ffd23f", "#ff8a1e", "#fff3b8")[i % 3]), power=120, spread_=230, dur=40, fall=0.1, stagger=0.8, seed=7, turn=0)
    spark(t, 146, 396, 0, 32, parent=root, dur=26)
    spark(t, 420, 388, 132, 36, parent=root)


@trophy("streak_30", fit=(0.96, (256, 268)))
def torch(t):
    """Tossed end over end and caught again, the fire streaming after it."""
    up, down = 30, 84
    turn = keyed((0, 0), (22, 21), (up, 12, "lin"), (down, -346), (down + 10, -378), (down + 24, -351), (down + 38, -364), (down + 52, -360), (END, -360))
    hang = (lambda f: clamp((f - up) / (down - up)))
    high = (lambda f: 34 * during(f, 8, up + 6, 10) - 4 * 26 * hang(f) * (1 - hang(f)) + 13 * settle(f, down + 4, 1, 28, 0.06) * smooth((f - down) / 6) * calm(f))
    root = t.null("root", pivot=(256, 262), r=B(lambda f: 20 + turn(f) + 2 * math.sin(TAU * f / 60) * calm(f, 24), 2), d=B(lambda f: (-10 * during(f, 8, up + 8, 12), high(f)), 2),
                  s=B(lambda f: (100 - 9 * during(f, up - 6, down + 6, 14),) * 2, 3))
    speed = (lambda f: turn(min(f + 2, END)) - turn(max(f - 2, 0)))        # degrees in four frames
    drag = (lambda f: clamp(-speed(max(f - 1, 0)) * 3.1, -90, 90))
    tall = keyed((0, 1), (20, 0.84), (up + 8, 0.9), (down - 8, 0.8), (down + 6, 0.70, "out"), (down + 20, 0.97), (down + 34, 0.92), (down + 48, 1.02), (down + 60, 1), (END, 1))
    one = (lambda f: 1 + 0.10 * during(f, down + 8, down + 30, 8))

    def off(f):
        """Where the fire is on the canvas at frame f: the sparks it sheds stay there."""
        a = math.radians(20 + turn(f))
        return 256 + 150 * math.sin(a), 262 + high(f) - 150 * math.cos(a)
    for i in range(14):
        t0 = up + 2 + i * 4
        x, y = off(t0)
        k = 0.5 + 0.5 * ((i * 7) % 5) / 4
        mote(t, [(x, y), (x + (256 - x) * 0.10 + 8 * math.sin(i), y + 10), (x + (256 - x) * 0.16, y + 34 + 14 * k)], t0, t0 + 34, 5 + 5 * k, ("#ffd23f", "#ff8a1e", "#ff5a1e")[i % 3])
    f = t.layer("flame", root)
    e = ell(256, 196, 78, 17)
    f.stroke(e, SILVER.dark, 16)
    f.fill(e, lin((178, 190), (334, 204), "#5a1c06", "#c4570f", "#ffb13a", "#8a3208"))
    blaze(f, 292, 203, 86, 126, tall, one, lambda f: 20 + 0.8 * drag(f), seed=0.5)
    blaze(f, 241, 209, 135, 174, tall, one, lambda f: -34 + drag(f), seed=0.3, cycles=4)
    l = t.layer("torch", root)
    body_ = lathe(256, [(30, 258, 0), (27, 330), (20, 420), (14, 468, 0)], 0.3, top=False)
    l.stroke(body_, SILVER.dark, 16)
    l.fill(body_, lin((226, 250), (286, 262), *round_bands(SILVER)))
    for i in range(6):
        y = 312 + i * 22
        w = 27 - i * 2.2
        l.stroke(spline((256 - w, y + 8), (256, y + 4), (256 + w, y - 10), closed=False), "#2f55c4", 12)
        l.stroke(spline((256 - w, y + 5), (256, y + 1), (256 + w, y - 13), closed=False), "#86b4ff", 3.4, o=90)
    l.stroke(body_, lin((226, 250), (286, 470), *SILVER.line), 8)
    knob = ell(256, 474, 21, 15)
    l.stroke(knob, SILVER.dark, 15)
    body(l, knob, SILVER, w=5, edge=3)
    bowl_ = join(arc(256, 196, 78, 17, 180, 0, 6), spline((334, 196, 0), (330, 222), (308, 250), (290, 268, 0), closed=False),
                 arc(256, 268, 34, 7, 0, 180, 4), spline((222, 268, 0), (204, 250), (182, 222), (178, 196, 0), closed=False))
    l.stroke(bowl_, SILVER.dark, 16)
    l.fill(bowl_, lin((178, 190), (334, 210), *round_bands(SILVER)))
    l.fill(bowl_, lin((256, 190), (256, 276), (0, "#ffb347", 0.35), (0.5, "#ffffff", 0), (1, "#27324c", 0.5)))
    mouth_ = arc(256, 196, 78, 17, 0, 180, 6)
    l.stroke(mouth_, SILVER.dark, 23)
    l.stroke(mouth_, lin((178, 196), (334, 200), *SILVER.fill), 10)
    l.stroke(mouth_.move(0, -2), "#ffffff", 3, o=90)
    for s in (-1, 1):
        for i in range(3):
            feather = leaf(256 + s*42, 244-i*10, s*(55+i*10), 98-18*i, 25)
            body(l, feather, SILVER, w=6, edge=4)
    jewel(l, 256, 239, 27, "#1764df", SILVER)
    star_ = star(256, 238, 21, 10, 5, round_out=2)
    l.stroke(star_, GOLD.dark, 9)
    l.fill(star_, lin((240, 222), (272, 254), *GOLD.fill[:6]))
    shine(l, body_, body_.bbox(), 104, 146, 0.8)
    burst(t, root, (256, 150), 9, down + 8, lambda g, i: g.fill(ell(0, 0, 5 + i % 3), ("#ffd23f", "#ff8a1e", "#fff3b8")[i % 3]), power=130, spread_=170, dur=40, fall=0.1, stagger=0.7, seed=4, turn=0)
    spark(t, 196, 216, 0, 34, parent=root, dur=24)
    spark(t, 300, 226, 122, 40, parent=root)


@trophy("streak_100", fit=(0.95, (256, 490)))
def brazier(t):
    """The fire jumps out of the bowl, turns over in the air as a ball and dives back in with a splash of flame."""
    out, in_ = 30, 74
    shadow_of(t, 484, 150)
    squash = keyed((0, 0), (12, 0), (out - 4, -0.05, "out"), (out + 5, 0.13), (out + 18, -0.03), (out + 28, 0.0), (in_ - 2, -0.05, "out"), (in_ + 6, 0.17), (in_ + 20, -0.07), (in_ + 34, 0.035), (in_ + 48, -0.01), (in_ + 60, 0), (END, 0))
    whole = pose(t, "whole", None, (256, 480), squash=squash, step=3,
                 lean=lambda f: 0.02 * math.sin(f * 0.7) * during(f, 14, out, 8) + 0.03 * settle(f, in_ + 4, 1, 30, 0.05) * calm(f))
    # The ball: its foot above the coals, its size, how drawn out it is.
    foot = keyed((0, 0), (out - 6, 0, "out"), (out + 14, -96), (out + 26, -100, "in"), (in_, 6), (in_ + 10, 0), (END, 0))
    tall = keyed((0, 1), (16, 0.72), (out - 5, 0.62, "out"), (out + 6, 0.92), (out + 16, 0.60), (out + 30, 0.56), (in_ - 2, 0.72), (in_ + 6, 0.40, "out"), (in_ + 24, 0.98), (in_ + 40, 0.93), (in_ + 56, 1.02), (in_ + 70, 1), (END, 1))
    wide = keyed((0, 1), (16, 1.10), (out - 5, 1.16, "out"), (out + 6, 0.62), (out + 16, 0.74), (out + 30, 0.76), (in_ - 2, 0.6), (in_ + 6, 1.2), (in_ + 24, 0.95), (in_ + 40, 1.03), (in_ + 56, 1), (END, 1))
    lean = (lambda f: 74 * math.sin(TAU * clamp((f - out - 2) / (in_ - out - 8))) * during(f, out, in_, 8))
    flank = keyed((0, 1), (16, 0.8), (out, 0.7, "out"), (out + 10, 0.34), (in_ - 4, 0.42, "out"), (in_ + 10, 1.5), (in_ + 26, 0.86), (in_ + 42, 1.08), (in_ + 58, 1), (END, 1))
    halo(t, (256, 190), 206, "#ff9a2a", 0.55, lambda f: 0.75 + 0.25 * flank(f), whole)
    back = t.layer("legs", whole)
    for side in (-1, 1):
        leg = spline((256 + side * 96, 330), (256 + side * 118, 400), (256 + side * 94, 440), (256 + side * 116, 474), closed=False)
        back.stroke(leg, GOLD.dark, 35)
        back.stroke(leg, lin((140, 330), (372, 474), *GOLD.fill), 19)
        back.stroke(leg.move(-4, -2), GOLD.hi, 4, o=85)
        foot_ = ell(256 + side * 118, 474, 24, 14)
        back.stroke(foot_, GOLD.dark, 14)
        body(back, foot_, GOLD, w=5, edge=3)
    mid = poly((240, 340), (272, 340), (266, 470), (246, 470), r=5)
    back.stroke(mid, GOLD.dark, 14)
    body(back, mid, GOLD, ang=10, w=5, edge=4)
    cross = arc(256, 408, 92, 18, 8, 172, 5)
    back.stroke(cross, GOLD.dark, 23)
    back.stroke(cross, lin((164, 408), (348, 426), *GOLD.fill[:6]), 9)
    inn = t.layer("inside", whole)
    e = ell(256, 250, 158, 38)
    inn.stroke(e, GOLD.dark, 16)
    inn.fill(e, lin((98, 220), (414, 290), "#7a2c06", "#c4570f", "#ffb13a", "#c4570f", "#6a2404"))
    for s in (-1, 1):
        grip = ell(256 + 162*s, 274, 33, 39)
        inn.stroke(grip, GOLD.dark, 25)
        inn.stroke(grip, lin((0, 237), (0, 306), *GOLD.fill), 12)
        jewel(inn, 256 + 188*s, 291, 12, "#ff203c")
    # Coals: what is left in the bowl while the fire is out of it.
    for x, y, r in ((168, 256, 20), (206, 266, 24), (252, 268, 26), (300, 266, 24), (342, 257, 20), (228, 252, 20), (280, 252, 21)):
        inn.fill(ell(x, y, r, r * 0.62), "#5a1406")
        inn.fill(ell(x, y - 2, r * 0.76, r * 0.42), rad((x, y - 4), r, "#fff0a0", "#ff9a1e", "#e23a12"))
    side_ = t.layer("side flames", whole)
    spread_ = (lambda f: 34 * during(f, in_ + 2, in_ + 26, 9))
    blaze(side_, 176, 262, 104, 138, flank, lambda f: 0.7 + 0.3 * flank(f), lambda f: -8 - spread_(f), seed=0.55)
    blaze(side_, 338, 262, 104, 146, flank, lambda f: 0.7 + 0.3 * flank(f), lambda f: 8 + spread_(f), seed=0.15)
    main = t.layer("flame", whole)
    blaze(main, 256, 272, 172, 236, tall, wide, lean, lambda f: (0, foot(f)), seed=0.0)
    drawn = lambda g, i: g.fill(ell(0, 0, 5 + i % 4), ("#ffd23f", "#ff8a1e", "#fff3b8")[i % 3])
    burst(t, whole, (256, 236), 10, out - 2, drawn, power=170, spread_=150, dur=44, fall=0.5, stagger=1.2, seed=3, turn=0)
    burst(t, whole, (256, 230), 18, in_ + 1, drawn, power=235, up=0.6, spread_=170, dur=50, fall=0.75, stagger=0.5, seed=8, turn=0)
    embers(t, whole, 256, 120, 5, 80, 80, r=7)
    l = t.layer("bowl", whole)
    b = join(arc(256, 250, 158, 38, 180, 0, 6).reverse().reverse(), spline((414, 250, 0), (392, 306), (330, 350), (290, 362, 0), closed=False),
             arc(256, 362, 34, 8, 0, 180, 4), spline((222, 362, 0), (182, 350), (120, 306), (98, 250, 0), closed=False))
    l.stroke(b, GOLD.dark, 16)
    l.fill(b, lin((98, 250), (414, 280), *round_bands(GOLD)))
    l.fill(b, lin((256, 260), (256, 366), (0, "#fff3b8", 0.3), (0.4, "#a85204", 0), (1, "#7a3204", 0.65)))
    for i in range(-3, 4):
        x = 256 + i * 40
        yy = 300 + 34 * math.sqrt(max(0, 1 - (i / 4.2) ** 2)) - 14
        g = star(x, yy - 4, 14 - abs(i), 7, 4, round_out=2)
        l.stroke(g, GOLD.dark, 8)
        l.fill(g, "#ff4d3d" if i % 2 else "#fff6cf")
    rimb = join(arc(256, 250, 162, 40, 0, 180, 8), arc(256, 270, 158, 39, 180, 0, 8))
    l.stroke(rimb, GOLD.dark, 14)
    l.fill(rimb, lin((94, 250), (418, 300), *round_bands(GOLD)))
    l.stroke(arc(256, 254, 157, 39, 12, 168, 8), GOLD.hi, 4, o=95)
    shine(l, b, b.bbox(), 122, 164, 0.75)
    plate = rrect(206, 328, 100, 40, 12)
    l.stroke(plate, GOLD.dark, 14)
    body(l, plate, GOLD, w=5, edge=3)
    l.fill(text("100", FONT, 30, 255, 349, 0), GOLD.dark)
    spark(t, 122, 264, 0, 42, parent=whole, dur=28)
    spark(t, 386, 290, 130, 40, parent=whole, dur=44)


@trophy("streak_365", fit=(1.0, (256, 486)))
def year(t):
    """The fire has become a sun; a push sets the rings whirling like a gyroscope, and the year runs round it."""
    c = (256, 218)
    R, Q = 160, 196         # the meridian that stands upright, the orbit that lies slanted
    # Both rings turn about a line that lies in the picture, so their near and far halves are always the same two.
    yaw = keyed((0, 18), (16, 2, "go"), (128, 390), (150, 374), (170, 378), (END, 378))
    pitch = keyed((0, 18), (12, 18), (28, 32, "go"), (136, -356), (156, -337), (172, -342), (END, -342))
    lean = (lambda f: -18 + 34 * math.sin(TAU * swell(f, 20, 140)) * during(f, 20, 140, 16))
    beat = keyed((0, 1), (14, 1), (32, 0.80, "out"), (48, 1.13), (64, 0.96), (82, 1.05), (104, 0.99), (126, 1), (END, 1))
    day = (lambda f: 128 + 360 * f / END + 360 * swell(f, 20, 124))
    shadow_of(t, 486, 124)
    whole = pose(t, "whole", None, (256, 470), step=3, lean=lambda f: 0.022 * math.sin(f * 0.5) * during(f, 26, 116, 20) - 0.03 * during(f, 6, 26, 9))

    def only(fn, near, front, step=3):
        """fn while that half is on this side; it stands still (and costs nothing) while it is hidden."""
        return lambda f: fn(f) if any(near(q) == front for q in (f - step, f, f + step)) else fn(0)

    def meridian(name, front):
        g = t.layer(name, whole)
        for half in (0, 1):
            # half 0 is the right one; it comes to the front when the ring turns its right side to us.
            def way(f, half=half):
                x = R * math.cos(math.radians(yaw(f))) * (1 if half == 0 else -1)
                return arc(*c, x, R, -90, 90, 4)

            def near(f, half=half):
                return (math.sin(math.radians(yaw(f))) < 0) == (half == 0)
            h = g.group(o=B(lambda f, near=near: 100 if near(f) == front else 0, 1))
            p = Morph(only(way, near, front), 3)
            h.stroke(p, PLAT.dark, 31)
            h.stroke(p, lin((100, 60), (412, 380), *PLAT.fill), 16)
            h.group(d=(-1, -2)).stroke(p, lin((100, 60), (380, 360), (0, "#ffffff", 1), (0.7, "#ffffff", 0.15)), 4)

    def orbit_at(a, f):
        return c[0] + Q * math.cos(a), c[1] + Q * math.sin(math.radians(pitch(f))) * math.sin(a)

    def orbit(name, front):
        g = t.layer(name, tilt)
        for half in (0, 1):
            def way(f, half=half):
                return arc(*c, Q, Q * math.sin(math.radians(pitch(f))), 180 * half, 180 * half + 180, 4)

            def near(f, half=half):
                return (math.cos(math.radians(pitch(f))) > 0) == (half == 0)
            h = g.group(o=B(lambda f, near=near: 100 if near(f) == front else 0, 1))
            p = Morph(only(way, near, front), 3)
            h.stroke(p, PLAT.dark, 30)
            h.stroke(p, lin((60, 120), (452, 320), *PLAT.fill), 15)
            h.group(d=(-1, -4)).stroke(p, PLAT.hi, 3.6, o=85)
            for i in range(5):
                a = math.radians(36 * i + 18 + 180 * half)
                bead = h.group(d=B(only(lambda f, a=a: orbit_at(a, f), near, front, 4), 4))
                bead.fill(ell(0, 0, 9.5), PLAT.dark)
                bead.fill(ell(0, 0, 5.8), "#8be4ff")

    def earth(name, front):
        def ang(f):
            return math.radians(day(f))

        def near(f):
            return math.sin(ang(f)) * math.cos(math.radians(pitch(f)))
        g = t.layer(name, tilt, pivot=(0, 0), d=B(lambda f: orbit_at(ang(f), f), 2), s=B(lambda f: (100 * (1.06 + 0.24 * near(f)),) * 2, 3),
                    r=B(lambda f: -lean(f), 4), o=B(lambda f: 100 if (near(f) >= 0) == front else 0, 1))
        e = ell(0, 0, 31)
        g.stroke(e, "#12307a", 15)
        g.fill(e, rad((-10, -12), 50, (0, "#c4f1ff"), (0.35, "#43b1ff"), (1, "#1546b8")))
        for p in (spline((-24, -8), (-12, -22), (2, -16), (-4, -4), (-12, 4)), spline((6, 2), (20, -4), (22, 10), (10, 20), (4, 12)), spline((-14, 14), (-4, 12), (-2, 22), (-10, 22))):
            g.fill(p, "#4fd07a")
        g.stroke(arc(0, 0, 24, 24, 190, 262, 3), "#ffffff", 5, o=90)
    halo(t, c, 215, "#4fa8ff", 0.6, lambda f: beat(f) ** 2, whole)
    tilt = t.null("tilt", whole, pivot=c, r=B(lean, 3))
    orbit("orbit far", False)
    earth("earth far", False)
    base = t.layer("stand", whole)
    plinth(base, 256, 446, 168, 22, PLAT, r=12)
    st = lathe(256, [(13, 380, 0), (24, 398), (12, 418), (44, 446, 0)], 0.2)
    base.stroke(st, PLAT.dark, 16)
    base.fill(st, lin((212, 400), (300, 410), *round_bands(PLAT)))
    meridian("meridian far", False)
    burst(t, whole, c, 11, 40, stars(13, PLAT), power=225, up=0.8, spread_=350, dur=46, seed=5, stagger=0.6, fall=0.0)
    # Seven long tongues: a seventh of a turn looks the same again, so the loop closes.
    whirl = keyed((0, 0), (24, 6, "go"), (150, 360 / 7 * 4), (END, 360 / 7 * 4))
    sun = t.layer("sun", whole, pivot=c, r=B(whirl, 3), s=B(lambda f: (100 * beat(f),) * 2, 3))

    def corona(f, k=1.0, ph=0.0, n=14):
        """Tongues of fire round the sun, a long one and a short one in turn, leaning as it turns."""
        pts = []
        flare = 1 + 0.9 * (beat(max(f - 3, 0)) - 1)
        for i in range(n * 2):
            a = TAU * i / (n * 2)
            far = (118 if i % 4 == 0 else 100) * flare
            r = (far + 7 * math.sin(TAU * 3 * f / END + i * 2.1 + ph) if i % 2 == 0 else 76) * k
            a += 0.10 + 0.14 * during(f, 26, 120, 24) if i % 2 == 0 else 0
            pts.append((c[0] + r * math.cos(a), c[1] + r * math.sin(a), 5 if i % 2 == 0 else 9))
        return poly(*pts)
    m = Morph(corona, 6)
    sun.stroke(m, BLUE_FIRE[0], 16)
    sun.fill(m, rad(c, 112, (0.45, "#8be4ff"), (0.75, "#4f9dff"), (1, "#3f63ff")))
    sun.fill(Morph(lambda f: corona(f, 0.83, 1.4), 9), rad(c, 92, (0.5, "#ffffff"), (1, "#a6ecff")), o=70)
    for i in range(7):
        a = i * TAU / 7
        jewel(sun, 256+92*math.cos(a+0.1), 218+92*math.sin(a+0.1), 8, "#61e5ff", PLAT)
    heart = t.layer("heart", whole, pivot=c, s=B(lambda f: (100 * (1 + 1.15 * (beat(f) - 1)),) * 2, 3))
    k = ell(*c, 62)
    heart.stroke(k, "#3f7bff", 8, o=70)
    heart.fill(k, rad((240, 198), 86, (0, "#ffffff"), (0.45, "#dcf8ff"), (1, "#7fcfff")))
    heart.fill(text("365", FONT, 50, 255, 219, -2), "#2034b5")
    meridian("meridian near", True)
    pins = t.layer("pins", whole)
    for y in (56, 380):
        cap = ell(256, y, 16)
        pins.stroke(cap, PLAT.dark, 14)
        body(pins, cap, PLAT, w=5, edge=3)
    orbit("orbit near", True)
    earth("earth near", True)
    spark(t, 148, 106, 0, 42, parent=whole, dur=26)
    spark(t, 382, 138, 136, 40, parent=whole, dur=44)
    spark(t, 196, 440, 118, 34, parent=whole)
