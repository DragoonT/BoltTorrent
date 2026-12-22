"""Days in a row: 7, 30, 100, 365. One fire, carried higher: a candle the wind cannot put out, a torch
that is tossed and caught, a bowl whose fire jumps out and back in, a sun with its year running round it."""
from space import *  # noqa: F403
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


SPARKS = ("#ffd23f", "#ff8a1e", "#fff3b8")
WAX = Mat(["#8a5a34", "#b98655", "#8a5a34"], ["#fffaf0", "#fbe8cb", "#e8c193"], "#ffffff", "#c08a52")


@trophy("streak_7", fit=(0.97, (256, 494)), acts=True)
def candle(t):
    """A saucer is set down, a candle rises out of it, a spark comes flying to the wick, and the seven stars on
    the wax light up from the flame down, a day after a day."""
    lit = 58
    yaw = add(come(t, (0, -190, "go"), (44, 8), (66, 0), (END, 0)), t.live(sway(16)))
    step = Glide([*range(0, 45, 5), 54, 66, 78, 92, 110, 128, 146, 163], yaw, 44) if t.enters else swing()
    s = Turned(yaw, foot=470, step=step)
    # It comes down from high up and far away, and rings out like a plate.
    high = come(t, (0, -150), (4, -150, "in"), (23, 0), (END, 0))
    size = come(t, (0, 0.0, "out"), (20, 0.96), (28, 1), (END, 1))
    flat = come(t, (0, 0), (18, -0.03), (23, -0.03, "out"), (28, 0.07), (38, -0.025), (48, 0), (lit, 0), (lit + 6, 0.02), (lit + 18, -0.012), (lit + 30, 0), (END, 0))
    rock = (lambda f: 3.2 * settle(f, 24, 1, 20, 0.075) * smooth((f - 23) / 4) if t.enters else 0.0)
    shadow_of(t, 474, 150, height=lambda f: high(f) - 120 * (1 - size(f)))
    root = pose(t, "body", None, (256, 470), d=lambda f: (0, high(f)), k=size, squash=flat, r=rock)
    burn = come(t, (0, 0.0), (lit, 0.0, "go"), (lit + 14, 1.1), (lit + 26, 0.94), (lit + 40, 1.03), (lit + 54, 1), (END, 1))

    def grip(behind, front):
        """The ring to carry it by, a tube in the plane of the axis."""
        loop = ell(178, 414, 43, 37, 12)
        for g, near in ((behind, False), (front, True)):
            show = B(lambda f, near=near: 100 if (cos(yaw(f) + 74) > 0) == near else 0, 1)
            if not any(show.fn(f) for f in range(END + 1)):
                continue
            k = s.morph(frozen(lambda f: loop.map(lambda x, y: s.at(f, x, y, 74)[:2]), lambda f, show=show: show.fn(f) > 0))
            h = g.group(o=show)
            h.paint(k, (BRONZE.dark, 100, 34), (lin((390, 370), (470, 452), *BRONZE.fill), 100, 19))
            h.stroke(k.move(-3, -4), lin((0, 376), (0, 452), (0, BRONZE.hi, 1), (0.6, BRONZE.hi, 0.1)), 4.4)
            h.stroke(k.move(4, 5), lin((0, 376), (0, 452), (0, BRONZE.lo, 0.1), (1, BRONZE.lo, 0.7)), 4)

    back = t.layer("holder", root)
    near_grip = Group()
    grip(back, near_grip)
    bowl_ = [(140, 412, 0), (124, 440), (80, 462, 0)]
    s.metal(back, [(74, 456, 0), (82, 468, 0)], BRONZE, up=0, down=0.4, strips=False)
    s.metal(back, bowl_, BRONZE, up=0.2, down=0.5, deep=True)
    r = radius(bowl_)
    s.bowl(back, 412, 140, BRONZE, "#7a3714", 15)
    for az in range(0, 360, 60):
        jewel(s.spot(back, r(456) + 2, 456, az), CX, 456, 14 if az % 180 == 0 else 8, "#e53443", BRONZE)
    glow(back.group(pivot=(CX, 408), s=B(lambda f: (100 * burn(f), 32 * burn(f)), 6)), (CX, 408), 150, "#ffb347", 0.75)
    back.items += near_grip.items

    def pods(front):
        """Star anise lying in the saucer round the candle."""
        g = t.layer("anise", root)
        for i, az in enumerate((-66, -32, 34, 68, 146, 214)):
            show = B(lambda f, az=az: 100 if (cos(az + yaw(f)) > 0) == front else 0, 1)
            if not any(show.fn(f) for f in range(END + 1)):
                continue
            h = g.group(d=B(lambda f, az=az: s.at(f, 96, 408, az)[:2], step), s=(100, 64), o=show)
            k = 25 if i % 2 else 20
            body(h, star(0, 0, k, k * 0.46, 6, rot=17 * i, round_out=4), enamel("#a94629"), w=6, edge=2)
            h.fill(ell(0, 0, k * 0.3), "#ffb64f")
    pods(False)
    sock = t.layer("socket", root)
    s.metal(sock, [(60, 388, 0), (66, 418, 0)], BRONZE, up=0.1, down=0.5, strips=False)
    sock.paint(s.ring(60, 388), (BRONZE.dark, 100, 13), "#4c1f0b")

    # The candle stands in the socket, and it comes up out of it.
    rise = come(t, (0, 230), (20, 230, "soft"), (44, -8), (53, 3), (61, 0), (END, 0))
    wax = t.layer("candle", root)
    if t.enters:
        wax.mask = join(arc(CX, 389, 60, 12, 0, 180, 6), Path([(100, -80) * 3, (412, -80) * 3], False))
    c = wax.group(d=B(lambda f: (0, rise(f)), 3), o=K((0, 0, "hold"), (20, 100, "hold"), (END, 100)) if t.enters else 100)
    R = 51

    def brim(az):
        """How far the melted edge stands above its mean height, round the candle."""
        return 7 * cos(2 * az + 30) + 5 * cos(3 * az - 70) + 2 * cos(5 * az)

    def edge(f, a, b, n, k=1.0):
        return spline(*[(CX + R * k * sin(v), 197 - brim(v - yaw(f)) + R * k * cos(v) * sin(PITCH)) for v in (lerp(a, b, i / n) for i in range(n + 1))], closed=False)
    far = s.morph(lambda f: edge(f, -90, 270, 12))
    c.paint(far, (WAX.dark, 100, 15), lin((CX - R, 190), (CX + R, 200), "#f6d6a4", "#fff0cf", "#e6bd86"))
    c.fill(ell(CX, 203, 40, 8), rad((CX, 203), 42, "#fff6c8", "#ffd97e", "#f0b45c"))
    c.stroke(spline((256, 203), (258, 180), (254, 157), closed=False), "#3a1d10", 9)
    side = s.morph(lambda f: join(edge(f, -90, 90, 8), Path([(CX + R + 1, 392) * 3], False), arc(CX, 392, R + 1, 10, 0, 180, 4)))
    c.paint(side, (WAX.dark, 100, 15), lin((CX - R, 200), (CX + R, 210), "#e9c79b", "#fff8ea", "#fffdf8", "#fbe4c2", "#e2b582"),
            lin((CX, 190), (CX, 398), (0, "#ffc25a", 0.7), (0.35, "#ffc25a", 0), (0.7, "#a8622a", 0), (1, "#a8622a", 0.45)))
    # The band with a star for every day of the week.
    band = c.group(o=s.facing(24, 30))
    band.paint(s.wrap(rrect(CX - 16, 224, 32, 152, 14), R, 24), (mix(WAX.dark, "#7a2408", 0.4), 100, 7), lin((CX + 4, 0), (CX + 38, 0), "#d3673c", "#f89037", "#b45129"))
    for i in range(7):
        y, on_ = 238 + i * 20.5, lit + 10 + 6 * i
        q = s.spot(c, R + 1, y, 24)
        if t.enters:
            glow(q, (CX, y), 24, "#ff9a2e", 1, opacity=K((0, 0), (on_, 0, "out"), (on_ + 8, 100), (on_ + 32, 0), (END, 0)))
            tint = B(lambda f, a=on_: mix("#a34a26", "#fff3a8", smooth((f - a) / 6)), [on_, on_ + 2, on_ + 4, on_ + 6])
            q.group(pivot=(CX, y), s=K((0, (72, 72)), (on_, (72, 72), "out"), (on_ + 7, (165, 165)), (on_ + 22, (100, 100)), (END, (100, 100)))).fill(spark_path(10.5, 0.46).move(CX, y), tint)
        else:
            a = 14 + 22 * i
            glow(q, (CX, y), 20, "#ffb347", 1, opacity=K((0, 0), (a, 0, "soft"), (a + 14, 75, "soft"), (a + 32, 0), (END, 0)))
            q.fill(spark_path(10.5, 0.46).move(CX, y), "#fff3a8")
    # What has run down: one long drip that is still on its way, and two that have set.
    for az, x, w, y0, y1, runs in ((-34, 0, 13, 196, 292, True), (76, 0, 11, 194, 262, False), (-78, 0, 10, 198, 250, False), (150, 0, 13, 196, 280, False)):
        if not any(s.facing(az, 14).fn(f) for f in range(END + 1)):
            continue
        run = come(t, (0, 0.34), (lit + 8, 0.34), (lit + 62, 1), (END, 1)) if runs else (lambda f: 1.0)

        def drip(f, w=w, y0=y0, y1=y1, az=az, run=run):
            low = lerp(y0 + 30, y1, run(f))
            top = y0 - brim(az)
            p = Path([(CX - w * 1.5, top, CX - w * 0.6, top - 6, CX - w * 0.9, top + 12), (CX - w * 0.72, low - w, CX - w * 0.72, low - w - 16, CX - w * 0.72, low - w * 0.2),
                      (CX, low, CX - w * 0.5, low, CX + w * 0.5, low), (CX + w * 0.72, low - w, CX + w * 0.72, low - w * 0.2, CX + w * 0.72, low - w - 16),
                      (CX + w * 1.5, top, CX + w * 0.9, top + 12, CX + w * 0.6, top - 6)])

            def to(x, y):
                a = clamp(az + yaw(f) + math.degrees((x - CX) / R), -96, 96)
                return CX + (R + 2) * sin(a), y + R * cos(a) * sin(PITCH)
            return p.map(to)
        m = Morph(drip, Glide([*step, *range(lit + 8, lit + 66, 9)], yaw, 44) if t.enters and runs else step)
        h = c.group(o=s.facing(az, 14))
        h.paint(m, ("#c98a4c", 100, 9), lin((CX, y0 - 10), (CX, y1), "#ffd98a", "#fff0c7", "#fff6de"))
        h.stroke(s.wrap(poly((CX - 2, y0 + 16), (CX - 2, y0 + 30), closed=False), R + 2, az), "#ffffff", 5, o=90)
    c.stroke(poly((219, 236), (219, 366), closed=False), "#ffffff", 7, o=60)
    s.lip(sock, 388, 60, BRONZE, 9)
    lip_ = t.layer("socket lip", root)
    s.lip(lip_, 388, 63, BRONZE, 9)
    pods(True)

    # The fire: a spark that finds the wick, and what comes of it.
    breath = t.live(lambda f: 0.035 * math.sin(TAU * 2 * f / END))
    halo(t, (256, 112), 150, "#ff9a2a", 0.5, lambda f: burn(f) * (1 + breath(f)), root)
    fire = t.layer("flame", root, ip=lit if t.enters else 0)
    blow = add(come(t, (0, 0), (lit, 16), (lit + 12, -13), (lit + 26, 8), (lit + 42, 0), (END, 0)), t.live(sway(7, 2, 0.1)))
    wide = come(t, (0, 0.4), (lit, 0.4, "go"), (lit + 12, 1.14), (lit + 24, 0.93), (lit + 40, 1), (END, 1))
    blaze(fire, 256, 168, 78, 142, lambda f: max(burn(f) * (1 + breath(f)), 0.08), wide, blow, seed=0.1, cycles=2, step=[lit, *range(lit + 3, lit + 45, 4), *range(lit + 52, END, 9), END] if t.enters else 9)
    if t.enters:
        a = lit - 30
        path = spline((92, 300), (70, 190), (130, 92), (212, 96), (256, 150), closed=False).flat(8)
        way = (lambda f: path[min(round(smooth((f - a) / 30) * (len(path) - 1)), len(path) - 1)])
        fly = t.layer("spark in", None, pivot=(0, 0), ip=a, op=lit + 2, d=B(way, 2, a, lit + 2), s=K((a, (0, 0), "out"), (a + 10, (100, 100)), (lit, (130, 130)), (lit + 2, (100, 100))),
                      r=K((a, 0, "lin"), (lit + 2, 220)))
        glow(fly, (0, 0), 34, "#ff9a2e", 0.9)
        fly.fill(spark_path(20, 0.3), "#fff3b8")
        for i in range(5):
            b = a + 6 + 4 * i
            x, y = way(b)
            mote(t, [(x, y), (x + 3, y + 10), (x + 2, y + 26)], b, b + 22, 5, SPARKS[i % 3])
        burst(t, root, (256, 130), 6, lit + 1, lambda g, i: g.fill(ell(0, 0, 5 + i % 3), SPARKS[i % 3]), power=110, spread_=210, dur=34, fall=0.15, stagger=0.6, seed=7, turn=0)
        spark(t, 146, 404, 122, 32, parent=root, dur=40)
    else:
        spark(t, 146, 404, 40, 32, parent=root, dur=40)
        spark(t, 424, 392, 128, 34, parent=root, dur=40)


@trophy("streak_30", fit=(0.96, (256, 268)), acts=True)
def torch(t):
    """A torch comes whirling out of the distance with an ember in its bowl; it is caught, and the swing has fanned
    the ember into a blaze."""
    TILT, caught = 20, 44
    turn = add(come(t, (0, -440, "go"), (caught, 17), (caught + 14, -8), (caught + 28, 3.5), (caught + 44, 0), (END, 0)), t.live(sway(2.6, 1, 0.12)))
    yaw = add(come(t, (0, -14), (caught, 14), (caught + 26, 0), (END, 0)), t.live(sway(15)))
    size = come(t, (0, 0.0, "out"), (10, 0.34, "soft"), (caught, 0.97), (caught + 12, 1), (END, 1))
    x = come(t, (0, -120), (6, -118), (caught - 4, 12), (caught + 14, -4), (caught + 30, 0), (END, 0))
    y = add(come(t, (0, 60, "out"), (22, -34), (caught + 2, 16), (caught + 18, -6), (caught + 34, 0), (END, 0)), t.live(sway(5)))
    step = Glide([*range(0, caught + 1, 6), 52, 62, 74, 90, 108, 126, 144, 162], yaw, caught) if t.enters else swing()
    s = Turned(yaw, foot=474, step=step)
    root = pose(t, "torch", None, (256, 262), d=lambda f: (x(f), y(f)), r=lambda f: TILT + turn(f), k=size, step=2 if t.enters else 9)
    drag = (lambda f: clamp(-(turn(min(f + 1, END)) - turn(max(f - 3, 0))) * 2.2, -66, 66))
    burn = come(t, (0, 0.5), (caught - 8, 0.56), (caught + 2, 0.6, "go"), (caught + 18, 1.09), (caught + 32, 0.94), (caught + 48, 1), (END, 1))
    breath = t.live(lambda f: 0.03 * math.sin(TAU * 2 * f / END))
    prof = [(78, 200, 0), (74, 226), (50, 252), (34, 266, 0)]
    r = radius(prof)

    if t.enters:
        # What it sheds on the way stays where it was shed.
        for i in range(9):
            b = 8 + i * 4
            a = math.radians(TILT + turn(b))
            x0, y0 = 256 + x(b) + 120 * size(b) * math.sin(a), 262 + y(b) - 120 * size(b) * math.cos(a)
            k = 0.5 + 0.5 * ((i * 7) % 5) / 4
            mote(t, [(x0, y0), (x0 + 6 * math.sin(i), y0 + 8), (x0 + 9 * math.sin(i), y0 + 30 + 14 * k)], b, b + 32, 4 + 5 * k, ("#ffd23f", "#ff8a1e", "#ff5a1e")[i % 3])
    if t.enters:
        burst(t, root, (238, 130), 7, caught + 6, lambda g, i: g.fill(ell(0, 0, 5 + i % 3), SPARKS[i % 3]), power=140, spread_=160, dur=38, fall=0.1, stagger=0.8, seed=4, turn=0)
    warm = t.layer("halo", root, pivot=(250, 205), s=B(lambda f: (100 * burn(f) * (1 + breath(f)),) * 2, 4))
    glow(warm, (226, 124), 150, "#ff9a2a", 0.45)
    l = t.layer("handle", root)
    grip = [(29, 262, 0), (27, 330), (20, 420), (15, 466, 0)]
    s.metal(l, grip, SILVER, up=0.05, down=0.35)
    g_at = radius(grip)
    for i in range(6):
        # A silk cord of three strands: as the torch turns, its windings climb.
        def cord(q, i=i, dy=0.0):
            pts = []
            for j in range(5):
                v = lerp(-90, 90, j / 4)
                yy = 310 + 24 * i - 24 * (v - yaw(q)) / 180
                pts.append((CX + (g_at(yy) + 0.5) * sin(v), yy + g_at(yy) * (cos(v) - 1) * sin(PITCH) + 6 + dy))
            return spline(*pts, closed=False)
        l.stroke(s.morph(cord), "#1f3f9e", 15)
        l.stroke(s.morph(cord), "#3f6be0", 8.5)
        l.stroke(s.morph(lambda q, c=cord: c(q, dy=-2.4)), "#a9c8ff", 2.6, o=90)
    knob = ell(256, 474, 23, 19)
    l.paint(knob, (SILVER.dark, 100, 15), rad((248, 466), 40, "#ffffff", SILVER.fill[4], SILVER.fill[5], SILVER.lo))
    for yy, rr in ((270, 33),):
        s.metal(l, [(rr, yy, 0), (rr + 2, yy + 11, 0)], GOLD, up=0, down=0.2, strips=False)
        l.paint(s.ring(rr, yy), GOLD.fill[1], (GOLD.line[1], 100, 4))
    f = t.layer("bowl", root)
    sh = s.metal(f, prof, SILVER, up=0.1, down=0.5, deep=True)
    f.fill(sh, lin((CX, 200), (CX, 280), (0, "#ffb347", 0.4), (0.4, "#ffffff", 0), (1, "#27324c", 0.4)))
    s.bowl(f, 200, 78, SILVER, "#a8480c", 12)
    f.fill(s.morph(lambda q: ell(CX, 205, 54, 9)), rad((CX, 206), 56, "#fff0a0", "#ff9a1e", ("#e23a12")))
    fire = t.layer("flame", root)
    beats = [*range(0, 78, 4), *range(80, END, 9), END] if t.enters else 9
    tall = (lambda q: burn(q) * (1 + breath(q)))
    girth = (lambda q: 0.72 + 0.28 * burn(q))

    def stands(rr, az):
        return lambda q: (rr * sin(az + yaw(q)), rr * cos(az + yaw(q)) * sin(PITCH))
    blaze(fire, 256, 212, 86, 132, tall, girth, lambda q: 16 - 0.7 * turn(q) * (q > caught) + 0.8 * drag(q), stands(44, 112), seed=0.5, cycles=2, step=beats)
    blaze(fire, 256, 212, 135, 178, tall, girth, lambda q: -34 - 0.9 * turn(q) * (q > caught) + drag(q), stands(17, -62), seed=0.3, cycles=2, step=beats)

    b = t.layer("wings", root)
    s.lip(b, 200, 78, SILVER, 12)
    # A wing on either side of the bowl, a little to the front, so that one of them is always nearer.
    for side in (-1, 1):
        for i in range(3):
            feather = leaf(36, 252 - i * 11, 54 + i * 11, 124 - 25 * i, 32 - 2 * i)

            def laid(p, side=side):
                return s.morph(lambda q: p.map(lambda u, v: s.at(q, u, v - 0.1 * u, 74 * side)[:2]))
            x0, y0, x1, y1 = laid(feather).bbox()
            e = [(x0, y1), (x1, y0)] if side > 0 else [(x1, y1), (x0, y0)]
            b.paint(laid(feather), (SILVER.dark, 100, 14), lin(*e, SILVER.fill[5], SILVER.fill[2], "#ffffff", SILVER.fill[4], SILVER.fill[0]), ("#ffffff", 70, 2.4))
            root_, tip = feather.pts[0][:2], feather.pts[1][:2]
            rib = poly((lerp(root_[0], tip[0], 0.3), lerp(root_[1], tip[1], 0.3)), (lerp(root_[0], tip[0], 0.84), lerp(root_[1], tip[1], 0.84)), closed=False)
            b.stroke(laid(rib), SILVER.line[1], 3.4, o=80)
    q = s.spot(b, r(246) + 3, 246, 0)
    jewel(q, CX, 246, 27, "#1764df", SILVER)
    st = star(CX, 245, 21, 10, 5, round_out=2)
    q.paint(st, (GOLD.dark, 100, 9), lin((CX - 16, 229), (CX + 16, 261), *GOLD.fill[:6]))
    if t.enters:
        q.fill(st, "#ffffff", o=K((0, 0), (caught + 8, 0, "out"), (caught + 15, 90), (caught + 36, 0), (END, 0)))
        spark(t, 160, 232, 112, 34, parent=root, dur=40)
    else:
        spark(t, 160, 232, 24, 34, parent=root, dur=40)
        spark(t, 270, 226, 110, 36, parent=root, dur=40)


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
