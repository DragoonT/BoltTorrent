// story
// The cover, "BoltTorrent 2.8.1: right where it left off". The window is a book: it closes, and the bookmark at the end of the light hangs out of it; it opens at the same place, and the light goes on.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 open, the light walks with its bookmark, the still of the cover           until 1.6
//  1.60 it closes down onto its lower edge (2.05), the bookmark swings            2.6 still
//  3.10 it opens, the light goes on from there                                    3.7 on
//  6.00 the download is whole, its light runs out to the right; the bookmark goes back to the beginning, where the next one starts     10.0
{
  const D = 10, H = 480, SHUT = 1.6, OPEN_ = 3.1, WHOLE = 6, X = 60, W_ = 1320, Y1 = 408, HH = 240, THIN = 30, BX = X + 52, BW2 = W_ - 104, V_ = .5 / 3.9, SZ = 110, F = { w: 600, track: -.026 };
  const run = t => t < SHUT ? .5 + V_ * t : t < OPEN_ + .3 ? .5 + V_ * SHUT : t < WHOLE ? lerp(.5 + V_ * SHUT, 1, seg(t, OPEN_ + .3, WHOLE - .05)) : V_ * (t - WHOLE - .1), high = t => t < OPEN_ ? lerp(HH, THIN, t < SHUT ? 0 : Math.pow(seg(t, SHUT, SHUT + .42), 2.2)) : lerp(THIN, HH, spring(t - OPEN_, 1.6, .74));
  const ring = (t, T, a, f, d) => t < T ? 0 : a * Math.exp(-d * (t - T)) * Math.sin(f * (t - T));
  const soft = (g, x, y, w, h, r, a, blur, dy, n = 14) => { for (let i = 0; i < n; i++) { const e = (i + .5) / n, s = blur * (1 - 2 * e); g.save(); g.globalAlpha *= a * Math.exp(-Math.pow((e - .5) * 3.2, 2)) * 1.62 / n; rr(g, x - s, y - s + dy, w + 2 * s, h + 2 * s, Math.max(2, r + s), "#1e2100"); g.restore(); } };
  film({ title: "BoltTorrent 2.8.1: right where it left off. A dark window with a lemon light closes like a book, and its bookmark hangs out below. It opens again at the same place, and the light goes on.", w: FW, h: H, dur: D, calm: .8, tol: .3, rest: true, mtol: .6, draw(g, t) { ground(g, H, () => {
    brandName(g, 60, 47, 262, INK, INK); txt(g, "2.8.1", FW - 60, 81, 47, INK, { w: 600, al: "right", track: -.02 });
    const jolt = ring(t, SHUT + .42, 6, 26, 8), h = high(t), y = Y1 - h + jolt, b = clamp(run(t)), a = t > WHOLE - .02 && t < WHOLE + .6 ? smooth(seg(t, WHOLE, WHOLE + .42)) : 1, home = t > WHOLE && t < WHOLE + 1.2 ? 1 - spring(t - WHOLE - .12, 1.5, .82) : 0, bx = BX + BW2 * (t < WHOLE ? b : lerp(clamp(run(t)), 1, home));
    // the bookmark: it hangs from the light, swings when the window claps and when it is pulled along
    const sway = ring(t, SHUT + .42, .2, 11, 2.6) + ring(t, OPEN_, -.12, 10, 2.8) + (t > WHOLE ? -.42 * Math.exp(-2.6 * Math.max(0, t - WHOLE - .12)) * Math.sin(6.5 * Math.max(0, t - WHOLE - .12)) : 0) + .012 * Math.sin(TAU * t / D * 3), tail = (c, dx, dy) => { g.save(); g.translate(bx + dx, Y1 - 12 + jolt + dy); g.rotate(sway); g.beginPath(); g.moveTo(-21, 0); g.lineTo(21, 0); g.lineTo(21, 70); g.lineTo(0, 53); g.lineTo(-21, 70); g.closePath(); g.fillStyle = c; g.fill(); g.restore(); };
    soft(g, X, y, W_, h, 34, .34, 18, 8); tail("rgba(70,75,0,.35)", 4, 7); tail(PAPER, 0, 0);
    rr(g, X, y, W_, h, 34, C.card); clip(g, X, y, W_, h, 34, () => {
      txt(g, "Right where it", BX - 4, Y1 - HH + 122, SZ, C.text, F); txt(g, "left off", BX - 4 + wide(g, "Right where it ", SZ, F.w, "InterDisplay", F.track), Y1 - HH + 122, SZ, LEMON, F);
      const ly = Y1 - HH + 176; rr(g, BX, ly, BW2, 17, 8.5, "#0f1012"); clip(g, BX, ly, BW2, 17, 8.5, () => { g.fillStyle = LEMON; g.fillRect(BX, ly, BW2 * (t < WHOLE ? b : b), 17); if (a < 1) g.fillRect(BX + BW2 * a, ly, BW2 * (1 - a), 17); });
    });
    rr(g, X + 1.2, y + 1.2, W_ - 2.4, h - 2.4, 33, null, { line: C.edge, lw: 2.8 });
    // the ribbon inside the window, from the end of the light down over the edge; the closed book lies on it
    const top = Math.max(Y1 - HH + 170, y + 44 * (1 - smooth((h - THIN) / 70))); if (top < Y1 - 1) clip(g, X, top, W_, Y1 + jolt + 2 - top, 0, () => { g.fillStyle = PAPER; g.fillRect(bx - 21, Y1 - HH + 170, 42, HH); });
  }); } });
}
