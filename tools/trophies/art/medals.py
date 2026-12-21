"""The four medals of the copies given. A folded silk ribbon carries the weight of the moving disc: ten
swings and spins, a hundred is tossed and its laurels light up, a thousand draws in its rays and bursts,
ten thousand beats its wings and lifts itself."""
from acting import *  # noqa: F403
from art import trophy

HOOK = (256, 40)        # where the ribbon is held; the medal swings about it


def held(p, deg):
    k, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    x, y = p[0] - HOOK[0], p[1] - HOOK[1]
    return HOOK[0] + x * k - y * s, HOOK[1] + x * s + y * k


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


@trophy("copies_10", fit=(1.04, (256, 14)))
def copies_10(t):
    """Drawn aside and let go: a wide swing on its ribbon, turning once about itself."""
    c = (256, 318)
    sway = keyed((0, 0), (18, 11), (46, -16.5), (74, 11), (101, -6), (127, 2.8), (152, -0.9), (172, 0), (END, 0))
    turn = keyed((0, 0), (20, 26), (92, -372, "io"), (112, -353), (134, -363), (156, -360), (END, -360))
    bounce = (lambda f: 11 * abs(math.sin(math.radians(sway(f) * 5))) * calm(f))
    hang = medal(t, BRONZE, ell(*c, 142), text("10", FONT, 136, 254, 318, -6), enamel("#2f7fd6"),
                 [(0.36, 0.64, "#ffd9a8")], sway, bounce, turn, ring_r=108, light=((96, 140),))
    spark(t, 158, 214, 0, 36, parent=hang, dur=22)
    spark(t, 158, 214, 110, 44, parent=hang)
    spark(t, 352, 400, 134, 34, parent=hang, dur=42)


@trophy("copies_100", fit=(0.99, (256, 10)))
def copies_100(t):
    """Tossed up like a coin, twice round; it drops into its ribbon and the laurels light up leaf by leaf."""
    c = (256, 322)
    land = 74
    bounce = keyed((0, 0), (20, 15), (46, -62, "in"), (land, 17, "out"), (land + 15, -15), (land + 30, 8), (land + 45, -3), (land + 58, 0), (END, 0))
    turn = keyed((0, 0), (20, -20, "go"), (land + 6, 734), (land + 26, 714), (land + 46, 722), (land + 62, 720), (END, 720))
    sway = (lambda f: 3.2 * settle(f, land, 1, 34, 0.045) * smooth((f - land) / 6) * (1 - smooth((f - 150) / 26)))
    spread_ = keyed((0, 1), (20, 0.95), (46, 0.84, "in"), (land, 0.86, "out"), (land + 9, 1.09), (land + 24, 0.98), (land + 38, 1), (END, 1))

    def wreath(l, yaw):
        branches = l.group(pivot=c, s=B(lambda f: (100 * spread_(f) * max(0.06, abs(math.cos(math.radians(yaw(f))))), 100 * spread_(f)), 2))
        leaves = laurel(branches, c, 140, SILVER, n=9, l=56, wd=27)
        half = len(leaves) // 2
        for side in (leaves[:half], leaves[half:]):
            wink(branches, side, land + 4, 26, 92, every=2.4)
    burst(t, None, (256, 300), 12, land - 2, stars(14, SILVER), power=200, up=0.8, spread_=350, dur=44, seed=3, stagger=0.2, fall=0.25)
    hang = medal(t, SILVER, ell(*c, 124), text("100", FONT, 92, 254, 322, -5), enamel("#7a52e8"),
                 [(0.16, 0.30, "#e9e2ff"), (0.70, 0.84, "#e9e2ff")], sway, bounce, turn, ring_r=96, under=wreath, cy=322, R=128, light=((land + 24, land + 72),))
    spark(t, 120, 300, 128, 36, parent=hang)
    spark(t, 340, 232, 0, 42, parent=hang, dur=24)
    spark(t, 340, 232, 112, 44, parent=hang)


@trophy("copies_1000", fit=(0.95, (256, 0)))
def copies_1000(t):
    """The sun gathers itself: the rays go in, the disc trembles, and it all bursts out again."""
    c = (256, 322)
    out = 56
    points = star(*c, 162, 128, 12, round_out=12, round_in=10)
    tremble = (lambda f: math.sin(f * 0.72) * smooth((f - 26) / 20) * (1 if f < out else 0))
    bounce = keyed((0, 0), (30, 9), (out - 4, 15, "out"), (out + 8, -30), (out + 26, 17), (out + 42, -8), (out + 58, 3), (out + 72, 0), (END, 0))
    pop = keyed((0, 1), (12, 1), (out - 6, 0.87, "out"), (out + 6, 1.05), (out + 20, 0.975), (out + 34, 1.01), (out + 48, 1), (END, 1))
    ray = keyed((0, 1), (10, 1.02), (40, 0.74), (out - 2, 0.70, "out"), (out + 8, 1.1), (out + 22, 0.95), (out + 36, 1.03), (out + 50, 1), (END, 1))
    twist = keyed((0, 0), (12, 0), (out - 4, -30, "out"), (out + 44, 60), (END, 60))
    turn = keyed((0, 0), (out - 4, 0, "go"), (out + 62, 370), (out + 82, 357), (out + 100, 360), (END, 360))
    sway = (lambda f: 1.7 * tremble(f) + 3 * settle(f, out + 6, 1, 36, 0.045) * smooth((f - out - 6) / 6) * (1 - smooth((f - 146) / 28)))

    def rays(l, yaw):
        r = star(*c, 186, 124, 12, rot=-75, round_out=5)
        turned_ = l.group(pivot=c, s=B(lambda f: (100 * max(abs(math.cos(math.radians(yaw(f)))), 0.05), 100), 2))
        g = turned_.group(pivot=c, r=B(twist, 3), s=B(lambda f: (100 * ray(f),) * 2, 2))
        g.stroke(r, GOLD.dark, 15)
        g.fill(r, rad(c, 186, (0.62, "#d97f14"), (0.8, "#ffcf52"), (1, "#fff3a8")))
        for i in range(12):
            a = math.radians(-75 + 30 * i)
            g.stroke(poly((c[0] + 130 * math.cos(a), c[1] + 130 * math.sin(a)),
                          (c[0] + 170 * math.cos(a), c[1] + 170 * math.sin(a)), closed=False), "#fffbd8", 3, o=80)

    def gems(f, c):
        for i in range(12):
            a = TAU * (i + 0.5) / 12 - math.pi / 2
            x, y = c[0] + 120 * math.cos(a), c[1] + 120 * math.sin(a)
            col = "#ff3b4e" if i % 2 else "#f4fbff"
            f.fill(ell(x, y, 9.5), GOLD.dark)
            f.fill(ell(x, y, 6.6), rad((x - 2, y - 2), 9, (0, "#ffffff"), (0.45, col), (1, mix(col, "#701020", 0.35))))
            t0 = 116 + 2 * i
            f.group(pivot=(x, y), s=K((t0, (20, 20), "out"), (t0 + 9, (100, 100), "in"), (t0 + 24, (20, 20)))).fill(
                spark_path(24, 0.13).move(x, y), "#ffffff", o=K((t0, 0, "out"), (t0 + 6, 100), (t0 + 14, 100, "in"), (t0 + 24, 0)))
    halo(t, c, 236, "#ffb52e", 0.5, lambda f: 0.6 + 0.35 * during(f, out, out + 60, 12), None)
    burst(t, None, c, 15, out - 1, stars(15, GOLD), power=188, up=0.86, spread_=355, dur=48, seed=6, stagger=0.2, fall=0.2)
    hang = medal(t, GOLD, points, text("1000", FONT, 70, 254, 322, -4), enamel("#e0222f"),
                 [(0.38, 0.45, "#ffdf7a"), (0.55, 0.62, "#ffdf7a")], sway, bounce, turn, pop, ring_r=102, under=rays, cy=322, R=142, cross=gems,
                 light=((8, 46),))
    spark(t, 148, 218, 0, 42, parent=hang, dur=26)
    spark(t, 372, 252, 148, 34, parent=hang, dur=30)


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
