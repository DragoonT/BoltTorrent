// story
// The cover, "BoltTorrent 2.9.4: a new Classic". The cover itself is the window. With 2.9.3 it is one grey plate from edge to edge, ruled into parts. With 2.9.4 the rules open, the dark ground comes to light between them, and the
// parts lie on it as sheets of their own: one lemon, one blue, and the table, whose rows let go of what said nothing.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 2.9.4: three sheets on the dark ground, the still of the cover                                                  until 2.0
//  2.00 the corner turns back to 2.9.3: the colours draw back into the seam, the graph sinks, the seams close (2.9)     still until 4.5
//  4.50 2.9.4: the seams open (4.55), lemon and blue run out of the crossing (4.6 … 5.3), the graph comes up after the blue, the dashes and the full bar go (5.2)      still until 9.0
{
  const D = 9, H = 480, OLD = 2, NEW = 4.5, M = 16, SX = 1008, SY = 308, R = 30, GROUND = "#08080a", FLAT = "#1b1b1f", TABLE = "#212126", BLUE = "#5a97ff", RULE = "#3a3a41", G1 = "#d9d9de", G2 = "#85858d", SZ = 166;
  // 1: sheets, 0: one plate. a, b: seconds after the turn to the old and to the new
  const go = (t, a, b, f = 1.7, z = .86) => t < OLD ? 1 : t < NEW ? 1 - spring(t - OLD - a, 2, 1) : spring(t - NEW - b, f, z);
  const run = (t, a, b, d) => t < OLD ? 1 : t < NEW ? 1 - smooth((t - OLD - a) / (d * .8)) : smooth((t - NEW - b) / d);
  const BARS = [.42, .5, .46, .6, .56, .68, .64, .76, .72, .86, .8, .92, 1], NB = BARS.length, BX = 1052, BW = 336, P_ = BW / NB;
  film({ title: "BoltTorrent 2.9.4: a new Classic. In 2.9.3 the window is one grey plate, ruled into parts. In 2.9.4 the rules open into a dark ground, and the parts lie on it as sheets: one lemon with the words, one blue with a graph of the speed, and the table.", w: FW, h: H, dur: D, calm: .8, tol: .3, mtol: .5, rest: true, draw(g, t) { clip(g, 0, 0, FW, H, 28, () => {
    g.fillStyle = GROUND; g.fillRect(0, 0, FW, H); const e = go(t, .3, .05), s = go(t, .34, .02), r = R * clamp(e), m = M * e, q = M / 2 * s, k = clamp(e);
    // the ground is seen only where the plate has opened
    const A = [m, m, SX - q - m, SY - q - m], B_ = [SX + q, m, FW - m - SX - q, SY - q - m], C_ = [m, SY + q, FW - 2 * m, H - m - SY - q];
    const la = run(t, 0, .1, .62), lb = run(t, .02, .1, .42), words = c => { brandName(g, 52, 50, 262, c, c); txt(g, "a new Classic", 45, 242, SZ, c, { w: 600, track: -.045 }); };
    clip(g, ...A, r, () => { g.fillStyle = FLAT; g.fillRect(0, 0, SX, SY); words(G1); if (la > 0) clip(g, SX - SX * la, 0, SX * la, SY, 0, () => { g.fillStyle = LEMON; g.fillRect(0, 0, SX, SY); words(INK); }); });
    clip(g, ...B_, r, () => { g.fillStyle = FLAT; g.fillRect(SX, 0, 500, SY); if (lb > 0) { g.fillStyle = BLUE; g.fillRect(SX, 0, (FW - SX) * lb, SY); }
      BARS.forEach((v, i) => { const up = t < OLD ? 1 : t < NEW ? 1 - smooth((t - OLD - .012 * (NB - i)) / .4) : spring(t - NEW - .2 - .03 * i, 2, .74), on = clamp((lb * (FW - SX) - (BX - SX) - i * P_) / P_), h = lerp(5, 156 * v, up); rr(g, BX + i * P_, 272 - h, P_ - 7, h, 5, mix(G2, i === NB - 1 ? LEMON : INK, on)); });
      const ver = c => odo(g, [["2.9.4"], [OLD, "2.9.3"], [NEW, "2.9.4"]], t, FW - 52, 84, 47, c, { al: "right", track: -.02, d: .34 }), bw = (FW - SX) * lb; if (lb < 1) clip(g, SX + bw, 0, FW, SY, 0, () => ver(G1)); if (lb > 0) clip(g, SX, 0, bw, SY, 0, () => ver(INK)); });
    clip(g, ...C_, r, () => { g.fillStyle = mix(FLAT, TABLE, k); g.fillRect(0, SY - 20, FW, 220); const c = i => run(t, .04 * i, .3 + .07 * i, .3);
      [["Open Movies 4K", DOWN, BLUE, "65%", .65, "5.9 MB/s", "174 KB/s"], ["Sintel 4K", UPL, LEMON, "100%", 1, "", "817 KB/s"]].forEach(([n, ic, col, pc, f, d, u], i) => OWN[i](() => { const y = 353 + 72 * i, a = c(i), F = { fam: "Inter", w: 500, track: -.01 }, whole = f === 1;
        icon(g, ic, 74, y, 40, mix(G2, col, a)); txt(g, n, 112, y + 14, 38, mix(G1, "#f2f2f3", a), { ...F, w: 600 });
        const w = whole ? 230 * (1 - a) : 230; if (w > 1) { rr(g, 580, y - 6, w, 12, 6, RULE); rr(g, 580, y - 6, w * f, 12, 6, whole ? G2 : mix(G2, BLUE, a)); }
        txt(g, pc, 950, y + 14, 38, whole ? G2 : mix(G1, "#f2f2f3", a), { ...F, al: "right" });
        if (d) txt(g, d, 1170, y + 14, 38, mix(G1, BLUE, a), { ...F, w: 600, al: "right" }); else if (a < .98) rr(g, 1170 - 34 * (1 - a), y - 2, 34 * (1 - a), 4, 2, G2);
        txt(g, u, 1392, y + 14, 38, mix(G1, LEMON, a), { ...F, w: 600, al: "right" }); if (!i) { g.fillStyle = RULE; g.fillRect(lerp(0, 52, k), 388, FW - 2 * lerp(0, 52, k), 2); } })); });
    // the rules of the plate, which become the seams
    if (s < .3) { g.fillStyle = mix(RULE, GROUND, s * 8); g.fillRect(0, SY - 1, FW, 2); g.fillRect(SX - 1, 0, 2, SY); }
  }); } });
}
