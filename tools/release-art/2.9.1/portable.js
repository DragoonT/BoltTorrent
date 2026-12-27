// story
// The list rides on the stick. BoltTorrent is closed on the dark laptop: every row rolls up into its picture, the pictures drop through the port into the folder bolttorrent-data, and the window goes back into bolttorrent.exe beside it.
// The stick goes over to the white laptop with the pictures standing in it, and there they leap out and are the same list. Beats (seconds of the film; cause -> answer -> settle):
//  0.00 the window is open on the dark laptop, the stick is in it, its folder is empty                                                       still
//  1.00 the cross of the window is pressed: row after row rolls up and drops into the folder (the move of this film), then the window itself
//  2.25 the stick is pulled out, 2.45 goes over, 3.65 is in the port of the white one                                                        2.95 poster: between the two
//  4.40 4.62 bolttorrent.exe is pressed twice: the window comes out of it, the pictures leap out of the folder and draw their rows out        5.6 still, one compares
//  6.75 closed again, 7.85 the stick goes home, 9.10 9.32 opened: the beginning                                                              10.75
{
  const D = 10.75, H = 960, S = 2.35, CA = 365, CB = 1075, WX = -293, WY = 68, WW = 586, TH = 52, RU = TRH * S, WH = TH + 3 * RU, TILE = 38 * S, RWP = WW / S, ST = 40, BASE = 560, BB = 596, BODY = 284, BW2 = 260, DROP = 72;
  const CLOSE = [1, 6.75], OPEN = [4.62, 9.32], PULL = [2.25, 7.85], ROWS = [
    { n: "Europe map", kind: "ZIP", down: 1, num: "64%", goal: "8 min left", f: .64, now: "↓ 5.1 MB/s" },
    { n: "Meadow", kind: "MKV", pic: "meadow", num: "1.3×", goal: "2×", f: .65, now: "↑ 817 KB/s" },
    { n: "Night drive", kind: "FLAC", pic: "night", num: "3.2×", goal: "5×", f: .55, now: "↑ 412 KB/s" }];
  const plan = { w: RWP, pic: 38, nx: 62, name: 84, way: 70, wx: RWP - 12 - 70, by: 41.5, day: 0, dx: 0, sum: 0, sx: 0, now: 84, ax: RWP - 21 - 84, more: 0, slim: 1, apart: 0 };
  // ---- how far a thing is on its way from the window (0) into the stick (1). i: 0 1 2 the rows, 3 the window itself
  const LEN = .62, outAt = i => i < 3 ? .04 + .13 * (2 - i) : .5, inAt = i => i < 3 ? .3 + .12 * i : .02;
  const way = (t, i) => { for (const k of [0, 1]) { if (t < CLOSE[k]) return k ? 1 - seg(t, OPEN[0] + inAt(i), OPEN[0] + inAt(i) + LEN) : 0; if (t < OPEN[k]) return seg(t, CLOSE[k] + outAt(i), CLOSE[k] + outAt(i) + LEN); } return 1 - seg(t, OPEN[1] + inAt(i), OPEN[1] + inAt(i) + LEN); };
  const sideAt = t => t < 3 || t > 8.4 ? CA : CB, jolt = (t, T, a, f = 26, z = 10) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T));
  // ---- the stick: out of the port, across, into the other one
  const trip = t => { let x = CA, y = 0; PULL.forEach((T, k) => { const d = k ? -.1 : 0; x += (k ? -1 : 1) * (CB - CA) * io(t, T + .2, T + 1.2 + d); y += DROP * (smooth(seg(t, T, T + .3)) - ei(seg(t, T + 1.12 + d, T + 1.38 + d))); }); return [x, y]; };
  const IN = PULL.map((T, k) => T + 1.38 - .1 * k), slotX = i => -122 + i * 122 - TILE / 2, EX = -BW2 + 26, EY = 206, ES = 52;
  // ---- the ground of the two computers
  const PAPERS = [g => { g.fillStyle = "#ff9d7c"; g.fillRect(-320, 0, 640, 520); g.beginPath(); g.arc(150, 330, 190, 0, TAU); g.fillStyle = "#ffc79a"; g.fill(); g.beginPath(); g.moveTo(-320, 380); g.quadraticCurveTo(-120, 300, 40, 420); g.quadraticCurveTo(180, 500, 320, 400); g.lineTo(320, 560); g.lineTo(-320, 560); g.closePath(); g.fillStyle = "#d9573f"; g.fill(); },
    g => { g.fillStyle = "#9bd0ff"; g.fillRect(-320, 0, 640, 520); g.beginPath(); g.moveTo(-320, 330); g.lineTo(-170, 150); g.lineTo(-40, 300); g.lineTo(110, 90); g.lineTo(320, 340); g.lineTo(320, 560); g.lineTo(-320, 560); g.closePath(); g.fillStyle = "#5b9be6"; g.fill(); g.beginPath(); g.moveTo(-320, 440); g.lineTo(-60, 330); g.lineTo(320, 470); g.lineTo(320, 560); g.lineTo(-320, 560); g.closePath(); g.fillStyle = "#2f66bd"; g.fill(); }];
  const BODYC = [["#141518", "#2a2b30", "#3b3c43"], ["#ffffff", "#ecebe4", "#c9c7bc"]];
  function laptop(g, k, fn) { const [bez, slab, lip] = BODYC[k]; shade(g, -325, ST, 650, BASE - ST + 6, 30, "40,43,0", .34, 12, 5, 2.4); rr(g, -325, ST, 650, BASE - ST + 14, 30, bez); clip(g, -309, ST + 16, 618, BASE - ST - 26, 16, () => { g.save(); g.translate(0, ST + 10); PAPERS[k](g); g.restore(); fn(); }); }
  function slab(g, k) { const [, s, lip] = BODYC[k]; rr(g, -345, BASE, 690, BB - BASE, 15, s); rr(g, -345, BASE, 690, 9, 4.5, lip); rr(g, -76, BB - 12, 152, 12, 4, "#0a0a0b"); }
  // ---- the way of a picture: along the row, down through the port, to its place in the folder. Ends with [x, y] of its corner, from the middle of the laptop
  function pathOf(p, i, x0, y0, x1, y1) { const m = .7, q = clamp((p - .22) / (m - .22)), w = i < 3 ? TILE : ES; if (p < m) return [lerp(x0, -w / 2, smooth(q * 1.15)), lerp(y0, BASE + 6, Math.pow(q, 2.1))]; const r = 1 - Math.pow(1 - (p - m) / (1 - m), 2.2); return [lerp(-w / 2, x1, smooth(r)), lerp(BASE + 6, y1, r)]; }
  const rowOf = i => [WX + 15 * S, WY + TH + i * RU + 8.5 * S], homeOf = i => i < 3 ? [slotX(i), BB + 34] : [EX, BB + EY];
  const landIn = (t, i) => [0, 1].reduce((a, k) => a + jolt(t, CLOSE[k] + outAt(i) + LEN - .03, 7, 30, 11), 0), landOut = (t, i) => [0, 1].reduce((a, k) => a + jolt(t, OPEN[k] + inAt(i) + LEN * .78, -7, 28, 10), 0);
  const tile = (g, i) => { g.scale(S, S); sheet(g, 38, { ...ROWS[i], down: ROWS[i].down || 0, covers: 1, pic: ROWS[i].pic ? artOf(ROWS[i].pic) : null }); };
  const appIcon = (g, s) => { rr(g, 0, 0, s, s, s * .24, LEMON); g.save(); g.translate(s / 2, s * .5); g.scale(s * .56, s * .56); g.translate(0, -.52); g.fillStyle = INK; g.fill(BRAND.sign); g.restore(); };
  // ---- the window: a card that gets as low as its rows leave it, then as small as its icon
  function window_(g, t) {
    const pw = way(t, 3); if (pw >= .7) return; const rolled = i => smooth(seg(way(t, i), .02, .34)), w3 = smooth(seg(pw, .02, .3)); let low = 0; for (let i = 0; i < 3; i++) low += 1 - smooth(seg(way(t, i), .2, .5)); const h = TH + RU * low, [ix, iy] = pathOf(pw, 3, -ES / 2, WY, 0, 0), x = lerp(WX, ix, w3), w = lerp(WW, ES, w3), y = pw > .22 ? iy : WY;
    if (w3 < .98) shade(g, x, y, w, h, 26, "0,0,0", .4 * (1 - w3), 9, 4, 2.4); rr(g, x, y, w, h, lerp(26, 13, w3), mix(C.card, LEMON, seg(w3, .75, 1)));
    clip(g, x, y, w, h, lerp(26, 13, w3), () => {
      if (w3 < .75) { g.fillStyle = C.win; g.fillRect(x, y, w, TH); }
      if (w3 < .9) { g.save(); g.translate(lerp(WX, x, 1), y); brandName(g, 20, 14, 178 * 1); g.restore(); g.fillStyle = C.line; g.fillRect(x, y + TH - 2, w, 2); const pr = Math.max(...CLOSE.map(T => press(t, T))); turned(g, x + w - 30, y + 26, 0, 1 - .14 * pr, 1 - .14 * pr, () => { const hot = Math.max(...CLOSE.map(T => io(t, T - .2, T - .08) * (1 - io(t, T + .3, T + .4)))); rr(g, -21, -19, 42, 38, 10, mix(C.win, "#e5484d", hot)); icon(g, "close", 0, 0, 26, mix(C.t2, "#ffffff", hot), { lw: 2 }); }); }
      for (let i = 0; i < 3; i++) OWN[i](() => { const r = rolled(i); if (r > .995) return; const yy = WY + TH + i * RU; clip(g, WX, yy, 15 * S + TILE * .5 + (WW - 15 * S - TILE * .5) * (1 - r), RU, 0, () => { g.save(); g.translate(WX - 40 * r, yy); g.scale(S, S); const go = () => tableRow(g, RWP, { ...ROWS[i], pic: null, t: 0, plan, bare: 1, last: i === 2 }); g.carry ? g.carry(go) : go(); g.restore(); }); }); });
    if (w3 > .75) { g.save(); g.globalAlpha *= seg(w3, .75, .95); g.translate(x + (w - ES) / 2, y); appIcon(g, ES); g.restore(); }
  }
  // a picture on its way; low: only what is inside the stick is drawn, else only what is above the slab
  const flying = (g, t, low) => (low ? [2, 1, 0] : [0, 1, 2]).forEach(i => OWN[i](() => { const p = way(t, i); if (low ? p < .7 : p >= .72) return; const [x0, y0] = rowOf(i), [x1, y1] = homeOf(i), [x, y] = pathOf(p, i, x0, y0, x1, y1); g.save(); g.translate(x + (low ? sway(t, i) : 0), y + (low ? landIn(t, i) : 0) + (p < .02 ? landOut(t, i) * .5 : 0)); const go = () => tile(g, i); g.carry ? g.carry(go) : go(); g.restore(); }));
  const sway = (t, i) => { const v = T => (trip(T + .02)[0] - trip(T - .02)[0]) / .04, a = (v(t - .02 - .03 * i) - v(t - .12 - .03 * i)); return clamp(-a * .012, -13, 13); };
  function stick(g, t) {
    const X = -BW2, hot = io(t, OPEN[0] - .5, OPEN[0] - .36) * (1 - io(t, OPEN[0] + .1, OPEN[0] + .3)) + io(t, OPEN[1] - .5, OPEN[1] - .36) * (1 - io(t, OPEN[1] + .1, OPEN[1] + .3)), pr = Math.max(...OPEN.map(T => Math.max(press(t, T), press(t, T - .22))));
    shade(g, X, BB, 2 * BW2, BODY, 46, "40,43,0", .36, 11, 5, 2.4); rr(g, X, BB, 2 * BW2, BODY, 46, "#222327");
    // the folder: its back, what stands in it, its front with the name
    rr(g, X + 24, BB + 22, 150, 60, 18, "#a3af0c"); rr(g, X + 24, BB + 44, 2 * BW2 - 48, 132, 18, "#a3af0c"); clip(g, X, BB, 2 * BW2, BODY, 46, () => flying(g, t, true)); rr(g, X + 24, BB + 100, 2 * BW2 - 48, 84, 18, LEMON); say(g, "bolttorrent-data", 0, BB + 155, 40, INK, { al: "center", w: 700, track: -.015 });
    // beside it: the program and what was downloaded
    turned(g, X + 24 + 137, BB + EY + 26, 0, 1 - .06 * pr, 1 - .06 * pr, () => { g.translate(-X - 24 - 137, -BB - EY - 26); if (hot > .01) rr(g, X + 16, BB + EY - 6, 282, 64, 18, mix("#222327", "#3d3e45", hot)); const b = jolt(t, CLOSE[0] + .5 + LEN - .03, .1, 26, 9) + jolt(t, CLOSE[1] + .5 + LEN - .03, .1, 26, 9); turned(g, EX + ES / 2, BB + EY + ES / 2, 0, 1 + b, 1 + b, () => { g.translate(-ES / 2, -ES / 2); appIcon(g, ES); }); say(g, "bolttorrent.exe", X + 90, BB + EY + 36, 28, C.text, { w: 600 }); });
    icon(g, "fill/folder", X + 340, BB + EY + 26, 36, C.t2); say(g, "Downloads", X + 364, BB + EY + 36, 25, C.text, { w: 600 });
  }
  const plug = g => { rr(g, -66, BB - 60, 132, 72, 8, "#d5d7de"); rr(g, -40, BB - 40, 26, 22, 4, "#6a6c75"); rr(g, 14, BB - 40, 26, 22, 4, "#6a6c75"); };
  const XA = [CA + WX + WW - 30, WY + 26], XB = [CB + WX + WW - 30, WY + 26], EA = [CA - 120, BB + EY + 34], EB = [CB - 120, BB + EY + 34];
  film({ title: "Two laptops and one USB stick. BoltTorrent is closed on the dark laptop, and the pictures of its three torrents drop into the folder bolttorrent-data on the stick. The stick goes over to the white laptop, bolttorrent.exe is opened there, and the same three torrents are in the list.",
    w: FW, h: H, dur: D, calm: 2.95, rest: true, tol: .3, mtol: .4, draw(g, t) { ground(g, H, () => {
      const side = sideAt(t), [sx, sy] = trip(t), hit = k => jolt(t, IN[k ? 0 : 1], -6, 30, 11);
      const both = fn => [CA, CB].forEach((c, k) => OWN[k](() => { g.save(); g.translate(c, hit(k)); fn(k, c); g.restore(); }));
      both((k, c) => laptop(g, k, () => { if (side === c) { window_(g, t); } }));
      both((k, c) => { if (side === c) clip(g, -309, ST + 16, 618, BASE - ST, 0, () => flying(g, t, false)); });
      clip(g, 0, BASE + 10, FW, H, 0, () => { g.save(); g.translate(sx, sy); plug(g); g.restore(); }); both(k => slab(g, k)); g.save(); g.translate(sx, sy + (sy < 1 ? hit(side === CB ? 1 : 0) : 0)); stick(g, t); g.restore();
      ptr(g, t, [[-1, ...XA], [4.3, ...EB, 1.3, .12], [6.7, ...XB, .8, .1], [9, ...EA, 1.2, -.1], [D - .05, ...XA, .8, -.1]], { s: 2.5, press: [CLOSE[0], OPEN[0] - .22, OPEN[0], CLOSE[1], OPEN[1] - .22, OPEN[1]] });
    }); } });
}
