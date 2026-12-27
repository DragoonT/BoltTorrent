// story
// Every address has its place. Three addresses are pasted into one box; Ban is pressed, they leap out, and each falls into its own place between its neighbours. Beside the list, on the lemon, stand the ranges the peers come from,
// and they stretch by a row. Then the list becomes the file: a sheet of paper runs down over the rows, every address stays where it is and the rest of its line is printed after it.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 five banned peers in the order of their addresses, three ranges beside them                                                          still
//  0.50 a press on the box, 0.75 Ctrl+V: three addresses at once
//  1.50 Ban is pressed: they leap out and land at 2.25, 2.50, 2.75, the rows give way, the ranges stretch (the move of this film)            4.0 poster
//  4.50 Copy all: lemon runs down the list, address by address
//  5.50 Save to a file…: the sheet runs down, the lines are printed                                                                         6.6 still
//  7.00 the sheet is taken off and is the file banned-peers.dat                                                                             7.8 still
//  8.50 Undo: the three go, the ranges close up, the keys are back: the beginning                                                            10.25
{
  const D = 10.25, H = 960, X0 = 520, CW = 880, Y0 = 36, HEAD = 112, RH2 = 73, BOX = 112, PAD = 30, BOXP = .5, PASTE = .75, BAN = 1.5, LAND = [2.25, 2.5, 2.75], COPY = 4.5, SAVE = 5.5, LIFT = 7, UNDO = 8.5, OLIVE = "#596004", SHEET = "#fbfaf3", GREY = "#6f6e66";
  const LIST = [["192.0.2.7", 0], ["192.0.2.19", 0, 1], ["192.0.2.40-192.0.2.77", 0], ["198.51.100.12", 1], ["198.51.100.47", 1, 2], ["198.51.100.94", 1], ["203.0.113.9", 2], ["203.0.113.200", 2, 0]], NEWS = ["203.0.113.200", "192.0.2.19", "198.51.100.47"], AT = NEWS.map(s => LIST.findIndex(r => r[0] === s));   // the third figure: which of the pasted ones it is
  const jolt = (t, T, a, f = 26, z = 10) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T)), ip = (g, s, x, y, z, c, o = {}) => txt(g, s, x, y, z, c, { fam: "Inter", w: 600, track: .012, ...o });
  // ---- how much room a row has: the old ones always 1; the new ones open before they are landed on and close again after Undo
  const room = (t, i) => { const n = LIST[i][2]; return n === undefined ? 1 : clamp(spring(t - LAND[n] + .3, 2, .84), 0, 1.04) * (1 - smooth(seg(t, UNDO + .06 + .07 * n, UNDO + .42 + .07 * n))); };
  const topOf = (t, i) => { let y = Y0 + HEAD; for (let j = 0; j < i; j++) y += RH2 * room(t, j); return y; }, boxY = t => topOf(t, 8);
  const push = (t, i) => LAND.reduce((a, T, n) => { const d = i - AT[n]; return a + (d ? Math.sign(d) * jolt(t, T, 9 / Math.abs(d), 28, 11) : jolt(t, T, 5, 28, 11)); }, 0);
  // ---- the box: what is pasted into it stands there until Ban
  const FX2 = X0 + PAD, FW2 = 652, BX = X0 + CW - PAD - 156, TS = 29, startX = (g, n) => { let x = FX2 + 20; for (let j = 0; j < n; j++) { x += widthOf(g, NEWS[j], TS) + 24; } return x; }, widthOf = (g, s, z, w = 500) => wide(g, s, z, w, "Inter", .012);
  const btn = (g, x, y, w, h, s, ic, p, hot) => turned(g, x + w / 2, y + h / 2, 0, 1 - .06 * p, 1 - .06 * p, () => { rr(g, -w / 2, -h / 2, w, h, 16, mix("#2c2d33", "#44454d", hot), { line: "#45464c", lw: 2 }); const tw = wd(g, s, 29, 600) + 40; icon(g, ic, -tw / 2 + 14, 0, 30, C.text); say(g, s, -tw / 2 + 40, 10.4, 29, C.text, { w: 600 }); });
  const hot = (t, a, b) => io(t, a - .22, a - .1) * (1 - io(t, b, b + .16));
  function box(g, t) {
    const y = boxY(t) + LAND.reduce((a, T) => a + jolt(t, T, 5, 28, 11), 0), on = hot(t, BOXP, BAN + .1), fy = y + (BOX - 62) / 2; g.fillStyle = C.line; g.fillRect(X0, y - 1, CW, 2);
    rr(g, FX2, fy, FW2, 62, 16, "#2c2d33", { line: mix("#4a4b52", LEMON, on), lw: 2.5 });
    const has = t >= PASTE && t < BAN + .4; if (t < PASTE || t > UNDO - 1 || t > BAN + .4) { const a = t < PASTE ? 1 : io(t, BAN + .4, BAN + .6); say(g, "1.2.3.4, 10.0.0.0/8 or 1.2.3.4-1.2.3.200", FX2 + 20, fy + 41, 29, C.t3, { a }); }
    if (has) clip(g, FX2 + 4, fy + 4, FW2 - 8, 54, 12, () => { const k = out(t, PASTE, PASTE + .18); NEWS.forEach((s, n) => t < BAN + .05 + .13 * n && OWN[n](() => ip(g, s, startX(g, n), fy + 41 + 50 * (1 - k), TS, C.text, { w: 500 }))); });
    if (t > BOXP && t < BAN && ((t - BOXP) % .5 < .3)) { g.fillStyle = LEMON; g.fillRect(t < PASTE ? FX2 + 17 : startX(g, 3) - 9, fy + 14, 3, 34); }
    btn(g, BX, fy - 1, 156, 64, "Ban", "ban", press(t, BAN), hot(t, BAN, BAN + .5));
  }
  // ---- the three in the air: out of the box, up, and down into their places
  function flight(g, t, n) {
    const T1 = LAND[n], T0 = BAN + .05 + .13 * n, i = AT[n]; if (t < T0 || t > T1 + .02) return; const k = seg(t, T0, T1), s = NEWS[n], e = smooth(Math.pow(k, .9)), z = 1 + .55 * Math.sin(Math.PI * Math.pow(k, 1.1)), w0 = widthOf(g, s, TS), x0 = startX(g, n) + w0 / 2, y0 = boxY(BAN) + BOX / 2, w1 = widthOf(g, s, 34, 600), x1 = X0 + PAD + w1 / 2, y1 = topOf(t, i) + RH2 / 2, x = lerp(x0, x1, e) + [-40, 120, 330][n] * Math.sin(Math.PI * k), y = lerp(y0, y1, e) + [34, -70, 0][n] * Math.sin(Math.PI * k), q = lerp(TS, 34, e) / 34;
    const go = () => { const w = w1 + 44; shade(g, -w / 2, -29, w, 58, 18, "0,0,0", .5, 9, 5, 2); rr(g, -w / 2, -29, w, 58, 18, LEMON); ip(g, s, -w1 / 2, 12, 34, INK); }; turned(g, x, y, 0, z * q, z * q, () => g.carry ? g.carry(go) : go());
  }
  // ---- a row of the list; lit: the lemon a landing leaves, which runs back to the left
  function rowOf(g, t, i) {
    const [s, , n] = LIST[i], k = room(t, i); if (k < .01) return; const y = topOf(t, i) + push(t, i) * (k > .9 ? 1 : 0), landed = n === undefined || t >= LAND[n]; clip(g, X0, topOf(t, i), CW, RH2 * k + 1, 0, () => {
      g.fillStyle = C.line; g.fillRect(X0 + PAD, y, CW - 2 * PAD, 2); const c0 = COPY + .06 + .055 * i, c = seg(t, c0, c0 + .2) < 1 ? smooth(seg(t, c0, c0 + .2)) : 1, w = widthOf(g, s, 34, 600), a = n === undefined ? 0 : t >= LAND[n] ? 1 - smooth(seg(t, LAND[n] + .1, LAND[n] + .5)) : 0, off = smooth(seg(t, COPY + .75 + .03 * i, COPY + .95 + .03 * i));
      if (landed) { ip(g, s, X0 + PAD, y + 49, 34, C.text); icon(g, "close", X0 + CW - PAD - 14, y + 37, 28, C.t2, { lw: 2 }); }
      const put = (x, w_) => { if (w_ > 1) clip(g, x, y + 8, w_, RH2 - 15, 16, () => { g.fillStyle = LEMON; g.fillRect(x, y, w_, RH2); ip(g, s, X0 + PAD, y + 49, 34, INK); }); }; if (a > 0 && landed) put(X0 + PAD - 22, (w + 44 + (CW - w - 44 - 2 * PAD + 30) * io(t, LAND[n], LAND[n] + .1) * 0) * a); if (t > COPY && t < COPY + 1.3) put(X0 + PAD - 22 + (w + 44) * off, (w + 44) * (c - off)); });
  }
  // ---- the ranges beside the list, on the lemon
  const NETS = ["192.0.2", "198.51.100", "203.0.113"], FIRST = [0, 3, 6], LAST = [2, 5, 7];
  function range(g, t, r) { const a = topOf(t, FIRST[r]) + 9 + push(t, FIRST[r]) * .5, b = topOf(t, LAST[r]) + RH2 * room(t, LAST[r]) - 7 + push(t, LAST[r]) * .5, m = (a + b) / 2, pop = jolt(t, LAND[[1, 2, 0][r]], .05, 22, 8); rr(g, 484, a, 12, b - a, 6, INK); turned(g, 460, m, 0, 1 + pop, 1 + pop, () => txt(g, NETS[r] + ".x", 0, 21, 58, INK, { al: "right", w: 600, fam: "Inter", track: -.005 })); }
  // ---- the sheet of paper that the list becomes, and the file
  const full = s => { const [a, b] = s.includes("-") ? s.split("-") : [s, s]; return ` - ${b} , 000 , Banned in BoltTorrent`; }, SX = X0 + 8, SW = CW - 16, SY = Y0 + HEAD, SH = 8 * RH2, FS = 27.5, IX = 44, IY = 790, IW = 98, IH = 124;
  function sheetOf(g, t) {
    if (t < SAVE + .06) return; const run = smooth(seg(t, SAVE + .06, SAVE + .8)), k = smooth(seg(t, LIFT, LIFT + .75)), up = Math.sin(Math.PI * clamp(k)), gone = into(t, UNDO + .1, UNDO + .35); if (gone >= 1) return; const x = lerp(SX, IX, k), y = lerp(SY, IY, smooth(Math.pow(k, 1.15))) - 30 * up + jolt(t, LIFT + .74, 7), w = lerp(SW, IW, k), h = lerp(SH, IH, k), z = w / SW, r = lerp(4, 14, k), e = (h * run);
    g.save(); if (gone > 0) { g.translate(IX + IW / 2, IY + IH); g.scale(1 - gone, 1 - gone); g.translate(-IX - IW / 2, -IY - IH); }
    if (run >= 1) shade(g, x, y, w, h, r, "30,33,0", .4 * io(t, LIFT, LIFT + .15), 9, 5, 2.4); clip(g, x, y, w, e, r, () => { g.fillStyle = SHEET; g.fillRect(x, y, w, h);
      const lines = () => LIST.forEach(([s], i) => OWN[i](() => { const yy = (i + .5) * RH2, a = s.split("-")[0], T = SAVE + .06 + .74 * (.22 + .085 * i), p = smooth(seg(t, T, T + .32)); const wa = widthOf(g, a, FS, 600); ip(g, a, 22, yy + 10, FS, INK); if (p > 0) clip(g, 22 + wa, yy - 30, (SW - wa - 24) * p, 60, 0, () => ip(g, full(s), 22 + wa, yy + 10, FS, GREY, { w: 500 })); }));
      if (k < 1) { g.save(); g.translate(x, y); g.scale(z, h / SH); if (k > 0) g.globalAlpha *= 1 - seg(k, .6, .72); if (k < .72) lines(); g.restore(); } if (k > .5) for (let i = 0; i < 5; i++) rr(g, x + w * .17, y + h * (.2 + .135 * i), w * [.66, .5, .6, .66, .4][i] * smooth(seg(k, .72 + .03 * i, .86 + .03 * i)), 6, 3, "#8a897f"); });
    if (run < 1) rr(g, SX - 8, y + e - 5, SW + 16, 10, 5, LEMON); g.restore();
    const nm = out(t, LIFT + .7, LIFT + 1); if (nm > 0) clip(g, IX + IW + 18, IY, 340, IH, 0, () => { say(g, "banned-peers.dat", IX + IW + 22, IY + 58 + 130 * (1 - nm) + 130 * gone, 36, INK, { w: 600, track: -.015 }); say(g, "an ipfilter.dat, 8 lines", IX + IW + 22, IY + 98 + 130 * (1 - nm) + 130 * gone, 28, OLIVE, { w: 500 }); });
  }
  function keys(g, t) { const go = t < 5 ? into(t, PASTE + .45, PASTE + .7) : 1 - spring(t - UNDO - .5, 2, .84); if (go > .995) return; const p = io(t, PASTE - .1, PASTE) * (1 - io(t, PASTE + .12, PASTE + .3)); g.save(); g.translate(0, 220 * go); cap(g, 44, 160, "Ctrl", io(t, PASTE - .22, PASTE - .12) * (1 - io(t, PASTE + .14, PASTE + .32))); cap(g, 222, 110, "V", p); g.restore(); }
  function saved(g, t) { const k = spring(t - 2.95, 2, .84) * (1 - into(t, UNDO + .12, UNDO + .34)); if (k < .01) return; g.save(); g.translate(X0 + CW / 2, 0); const y = 861 + 130 * (1 - k); shade(g, -330, y, 660, 74, 37, "40,43,0", .4, 9, 4, 2.2); rr(g, -330, y, 660, 74, 37, "#2a2b30"); icon(g, "circle-check", -290, y + 37, 34, C.t2); say(g, "Saved: Ban an address or a range", -262, y + 47, 29, C.text); const p = press(t, UNDO); turned(g, 262, y + 37, 0, 1 - .06 * p, 1 - .06 * p, () => { rr(g, -58, -28, 116, 56, 28, mix("#3a3b42", "#54555e", hot(t, UNDO, UNDO + .1))); say(g, "Undo", 0, 10, 29, C.text, { al: "center", w: 600 }); }); g.restore(); }
  const cap = (g, x, w, s, p) => { const dy = 4 * p; rr(g, x, 818, w, 96, 22, "#0a0a0b"); rr(g, x, 808 + 2.6 * dy, w, 96, 22, mix("#3b3c43", "#26272b", p)); say(g, s, x + w / 2, 868 + 2.6 * dy, 38, mix(C.text, LEMON, p), { al: "center", w: 600 }); };
  const CX = X0 + CW - PAD - 276 - 12 - 194, HY = Y0 + 24;
  film({ title: "Banned peers in the settings of BoltTorrent, in the order of their addresses, with the three ranges they come from beside them. Three addresses are pasted into one box, and each lands at its own place in the list. Then the list is copied, and saved to a file: every address becomes a line of banned-peers.dat.",
    w: FW, h: H, dur: D, calm: 4, rest: true, tol: .3, mtol: .4, draw(g, t) { ground(g, H, () => {
      const h = boxY(t) + BOX - Y0; keys(g, t); saved(g, t); shade(g, X0, Y0, CW, h, 34, "40,43,0", .4, 12, 5, 2.4); rr(g, X0, Y0, CW, h, 34, C.card);
      clip(g, X0, Y0, CW, h, 34, () => { say(g, "Banned peers", X0 + PAD, Y0 + 52, 37, C.text, { w: 600 }); fig(g, [["Addresses and ranges: 5"], [LAND[0], "Addresses and ranges: 6"], [LAND[1], "Addresses and ranges: 7"], [LAND[2], "Addresses and ranges: 8"], [UNDO + .1, "Addresses and ranges: 5"]], t, X0 + PAD, Y0 + 88, 26, C.t2, {}); btn(g, CX, HY, 194, 64, "Copy all", "copy", press(t, COPY), hot(t, COPY, COPY + .4)); btn(g, CX + 206, HY, 276, 64, "Save to a file…", "file", press(t, SAVE), hot(t, SAVE, SAVE + .5));
        for (let i = 0; i < 8; i++) OWN[i](() => rowOf(g, t, i)); box(g, t); });
      rr(g, X0 + 1, Y0 + 1, CW - 2, h - 2, 33, null, { line: C.line, lw: 2 }); for (let r = 0; r < 3; r++) OWN[r](() => range(g, t, r)); sheetOf(g, t); [2, 1, 0].forEach(n => OWN[n](() => flight(g, t, n)));
      const by_ = boxY(BAN) + BOX / 2; ptr(g, t, [[-1, 820, by_ + 8], [BAN - .1, BX + 96, by_ + 10, .55, -.1], [COPY - .15, CX + 130, HY + 46, 1.1, .1], [SAVE - .15, CX + 400, HY + 46, .6, -.12], [UNDO - .15, X0 + CW / 2 + 270, 888, 1, .1], [D - .1, 820, by_ + 8, 1, .1]], { s: 2.25, press: [BOXP, BAN, COPY, SAVE, UNDO] });
    }); } });
}
