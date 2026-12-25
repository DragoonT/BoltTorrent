// story
"use strict";
// The file is the tunnel. A .conf is pushed into the window, and out of the window shoots a tunnel, dark as the window itself: the torrents' pieces run inside it, lemon, and everything else of the computer
// runs past it as before, ink on the ground. When the tunnel breaks, the window's end springs back shut with every piece in it, and where the torrents went there is nothing at all.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 five programs of one computer, all of them go straight; a hand brings wg-sweden.conf                                                             the first frame says it
//  1.25 let go: the file goes into the window, the window gives · 1.40 "Connecting to wg-sweden…", nothing has changed yet for the pieces
//  2.25 the move of this film: the tunnel shoots out to the edge of the picture (2.65), what it runs over turns from ink to lemon; the neighbours feel it pass     3.0 still
//  5.50 it breaks: the far end is gone, the near end springs back and is shut, the pieces are pressed together in it (6.1). The others run on                      6.3 still
//  8.00 the far end comes back, the near one reaches for it, 8.25 they meet; the pieces go on by themselves, the first one first                                    9.5 still
// 10.75 the hand comes with the file of the next round, the tunnel draws back before it                                                                          12.0
{
  const D = 12, H = 960, LET = 1.25, SAY = 1.4, GO = 2.25, BREAK = 5.5, BACK = 8, MEET = 8.25, NEXT = 11, NIGHT_ = "#0d0e0f", RIM_ = "#34353b";
  const WX = 40, WY = 220, WW = 840, WH_ = 520, EDGE_ = WX + WW, OUT = 1560, TY = 370, TH = 330, XB = 1160, STUB = 1020, LANES = [427, 535, 643], GX = 540, WALL = 15, RIM = 24;
  const jolt = (t, T, a, f = 26, z = 9) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T)), softmax = (a, b, k = .07) => { const z = k * (b - a); return a + (z > 30 ? z : Math.log(1 + Math.exp(z))) / k; }, softmin = (a, b, k = .07) => -softmax(-a, -b, k);
  // ---- where the dark ends: of the window's own part, and where the far part begins
  const end = t => t < GO ? EDGE_ - 12 * io(t, GO - .2, GO - .02) : t < BREAK ? lerp(EDGE_ - 12, OUT, Math.pow(seg(t, GO, GO + .4), 1.25)) : t < BACK ? XB + (STUB - XB) * spring(t - BREAK, 2.3, .42) : t < MEET ? lerp(STUB, XB, ei(seg(t, BACK + .02, MEET))) : t < NEXT ? OUT : lerp(OUT, EDGE_, spring(t - NEXT, 1.5, .78));
  const far = t => t < BREAK || t > MEET ? 0 : t < 7 ? 520 * out(t, BREAK, BREAK + .5) : 420 * (1 - Math.pow(seg(t, BACK - .3, MEET), 1.6)), split = t => t >= BREAK && t < MEET;
  // ---- the pieces: a lane is one dashed line; while the tunnel is broken and until the jam is gone they are pieces of their own
  const STEP = 104, PW = 58, PH_ = 30, V = 420, PHASE = [10, 66, 38], off = (i, t) => PHASE[i] + V * (t < 6.8 ? t : t - D), OWN = [BREAK, 9.62], NP = 17;
  // the piece k of a lane, the foremost is 0: how it ran before, where it lies in the jam, how it runs after
  const FIRST = LANES.map((_, i) => { let x = off(i, BREAK) % STEP; while (x + STEP + PW < XB - 6) x += STEP; return x; }), lies = (k, t) => (t < BACK ? end(t) : STUB) - RIM - 14 - PW - 67 * k, AFTER = LANES.map((_, i) => { let x = ((off(i, MEET) % STEP) + STEP) % STEP; while (x + STEP <= lies(0, BACK) + 1) x += STEP; return x; });
  const at_ = (i, k, t) => { const jam = softmin(FIRST[i] - STEP * k + V * (t - BREAK), lies(k, t)); return t < MEET - .2 ? jam : softmax(lies(k, BACK), AFTER[i] - STEP * k + V * (t - MEET)); };
  const run = (g, i, t, c, x0 = GX - 60) => { g.save(); g.lineCap = "round"; g.lineWidth = PH_; g.strokeStyle = c; g.setLineDash([PW - PH_, STEP - PW + PH_]); g.lineDashOffset = -(off(i, t) + PH_ / 2 - (x0 % STEP)); g.beginPath(); g.moveTo(x0, LANES[i]); g.lineTo(OUT, LANES[i]); g.stroke(); g.restore(); };
  // ---- the rest of the computer: four programs, each with its own pace; the tunnel's wind moves them for a moment
  const REST = [["Browser", "globe", 83, 5, 40], ["Mail", "mail", 167, 3, 96], ["Music", "music", 793, 4, 20], ["Chat", "message-square", 877, 6, 70]], RS = 74, wind = (t, i) => (i < 2 ? -1 : 1) * (jolt(t, GO + .06 + .03 * (i % 3), i === 1 || i === 2 ? 13 : 7, 20, 7) + jolt(t, MEET, 5, 24, 9) + jolt(t, BREAK, i === 1 || i === 2 ? 6 : 3, 24, 9));
  function others(g, t) {
    REST.forEach(([n, ic, y, turns, ph], i) => { g.save(); g.translate(0, y + wind(t, i)); g.save(); g.lineCap = "round"; g.lineWidth = 14; g.strokeStyle = INK; g.setLineDash([30, RS - 30]); g.lineDashOffset = -(ph + RS * turns * 4.6 * t - RS * (turns * 4.6 * D % 1) * t / D); g.beginPath(); g.moveTo(300, 0); g.lineTo(OUT, 0); g.stroke(); g.restore();
      const w = 288; rr(g, WX, -37, w, 74, 20, PAPER); icon(g, ic, WX + 44, 0, 38, INK, { lw: 2 }); say(g, n, WX + 80, 12, 35, INK, { w: 600 }); g.restore(); });
  }
  // ---- the file
  const SW = 292, SH_ = 306, hold = t => path2([[0, 1190, 556], [LET, EDGE_ + SW / 2 + 26, 535, .85, .05]], t), come = t => path2([[NEXT - .4, 1700, 640], [D - .08, 1190, 556, 1.22, .06]], t), isNext = t => t > NEXT - .4;
  const paper = t => { if (isNext(t)) { const [x, y] = come(t); return [x, y, .09 + .1 * (1 - io(t, NEXT, D - .05)) - .02]; } const [x, y] = hold(Math.min(t, LET)), k = Math.pow(seg(t, LET + .02, LET + .3), 1.7); return [lerp(x, EDGE_ - SW / 2 - 20, k), lerp(y, 535, seg(t, LET, LET + .1)), .07 * (1 - io(t, LET - .42, LET + .02))]; };
  function file(g, t) {
    if (t > LET + .32 && !isNext(t)) return; const [x, y, a] = paper(t), up = isNext(t) ? 1 : 1 - io(t, LET - .02, LET + .12); g.save(); g.translate(x, y); g.rotate(a); rr(g, -SW / 2 + 7 * up, -SH_ / 2 + 14 * up, SW, SH_, 18, "rgba(40,43,0,.3)"); rr(g, -SW / 2, -SH_ / 2, SW, SH_, 18, "#f9f9f5", { line: "#c9cabb", lw: 2 }); g.translate(-SW / 2, -SH_ / 2);
    say(g, "wg-sweden.conf", 22, 50, 29.5, INK, { w: 600 }); rr(g, 22, 70, SW - 44, 2, 1, "#d5d6c8"); say(g, "[Interface]", 22, 108, 26, "#6c7410", { w: 600 }); [[186, 134], [236, 158], [138, 182]].forEach(([w, yy]) => rr(g, 22, yy - 6, w, 11, 5.5, "#c3c4b7")); say(g, "[Peer]", 22, 226, 26, "#6c7410", { w: 600 }); [[222, 252], [160, 276]].forEach(([w, yy]) => rr(g, 22, yy - 6, w, 11, 5.5, "#c3c4b7")); g.restore();
  }
  // fig cuts what turns at 424 units: a long sentence is drawn at half the size, twice as large
  const words = (g, l, t, x, y, s, c, o) => inZ(g, x, y, 2, () => fig(g, l, t, 0, 0, s / 2, c, o));
  // ---- the window: the block "Now" of the page VPN, and three torrents
  const TITLE = [["Torrents go straight"], [SAY, "Connecting to wg-sweden…"], [GO + .06, "Torrents go through wg-sweden"], [BREAK + .06, "The VPN is gone, the torrents wait"], [MEET + .04, "Torrents go through wg-sweden"], [NEXT + .1, "Torrents go straight"]];
  const SUB = [["Peers see your usual address: 203.0.113.24"], [SAY, "Until it answers, everything stays as it was"], [GO + .06, "Peers see 198.51.100.7, not your usual address"], [BREAK + .06, "Nothing has gone around the VPN"], [MEET + .04, "Peers see 198.51.100.7, not your usual address"], [NEXT + .1, "Peers see your usual address: 203.0.113.24"]];
  const HOW = [[0, "globe", C.t2, "#2c2d33"], [SAY, "shield-half", C.t2, "#2c2d33"], [GO + .04, "shield-check", C.ink, LEMON], [BREAK + .03, "shield-x", C.amber, "#4d3d23"], [MEET + .02, "shield-check", C.ink, LEMON], [NEXT + .08, "globe", C.t2, "#2c2d33"]];
  const ROWS = [["Arch Linux", "disc", DOWN, "↓ 5.1 MB/s", "852 MB of 1.3 GB"], ["OpenStreetMap", "archive", DOWN, "↓ 1.8 MB/s", "879 MB of 3.9 GB"], ["Sintel 4K", "film", UPL, "↑ 639 KB/s", "sent 3.1 GB"]];
  const waits = t => io(t, BREAK, BREAK + .16) - io(t, MEET, MEET + .2);
  function windowOf(g, t) {
    const E = end(t), cut = split(t), full = E > OUT - 1, kick = -jolt(t, LET + .2, 13, 17, 8) - jolt(t, GO, 17, 15, 7) + jolt(t, BREAK, 9, 20, 8) - jolt(t, MEET, 9, 20, 8);
    g.save(); g.translate(kick, 0);
    // the shadow, the window, the tunnel out of it, and in both the dark the pieces run in
    const th = TH; shade(g, WX, WY, WW, WH_, 34, "40,43,0", .42, 12, 5, 2.6); if (E > EDGE_ + 8) shade(g, EDGE_ - 80, TY, E - EDGE_ + 80, th, 40, "40,43,0", .42, 12, 5, 2.6); rr(g, WX, WY, WW, WH_, 34, C.win); rr(g, EDGE_ - 90, TY, E - EDGE_ + 90, th, 12, C.win); if (!full) rr(g, E - RIM, TY - 10, RIM, th + 20, 9, RIM_); const wall = cut ? RIM : 0; rr(g, GX, TY + WALL, Math.max(0, E - wall - GX), th - 2 * WALL, cut ? 22 : 2, NIGHT_);
    if (t >= MEET && t < MEET + .3) { const q = 1 - io(t, MEET + .03, MEET + .28), w = 2 * RIM * q; rr(g, XB + 7 - w / 2, TY - 10 * q, w, th + 20 * q, 9, mix(RIM_, LEMON, .85 * io(t, MEET - .02, MEET + .06))); }   // the two rims, one for a moment
    const dim = waits(t), col = mix(LEMON, "#70717a", dim), hid = t < BREAK || t > OWN[1]; g.save(); g.beginPath(); g.roundRect(GX, TY, Math.max(1, E - GX - (cut ? RIM : 0)), th, 0); g.clip(); LANES.forEach((y, i) => { if (hid) run(g, i, t, LEMON); else for (let k = 0; k < NP; k++) { const x = at_(i, k, t); if (x < GX - 70 || x > W + 20) continue; g.save(); g.translate(x, y); rr(g, 0, -PH_ / 2, PW, PH_, PH_ / 2, col); g.restore(); } }); g.restore();
    // what stands in the window
    let h = 0; while (h + 1 < HOW.length && t >= HOW[h + 1][0]) h++; const was = HOW[Math.max(0, h - 1)], now = HOW[h], k = h ? io(t, now[0], now[0] + .16) : 1, pop = h ? 1 + .1 * Math.sin(Math.PI * seg(t, now[0], now[0] + .26)) : 1; turned(g, 118, 298, 0, pop, pop, () => { rr(g, -46, -46, 92, 92, 24, mix(was[3], now[3], k)); sign(g, HOW.map(([T, n, c]) => [T, n, c]), t, 0, 0, 46); });
    words(g, TITLE, t, 190, 293, 43, C.text, { fam: "InterDisplay", w: 600, track: -.012 }); words(g, SUB, t, 190, 338, 29, C.t2, { w: 500, track: -.006 });
    ROWS.forEach(([n, ic, s, a, b], i) => { const y = LANES[i], q = dim, lag = jolt(t, GO + .05 + .03 * i, -7, 15, 7) + jolt(t, BREAK + .05 + .03 * i, 4, 20, 8); g.save(); g.translate(lag, y); rr(g, 72, -49, 488, 98, 20, C.card); g.translate(86, -34); g.scale(68 / 32, 68 / 32); face(g, 0, 0, t, { kind: ic, k: 1 - q, signs: [[0, s, C.acc], [BREAK + .03 * i, "wifi-off", C.t2], [MEET + .05 + .06 * i, s, C.acc]] }); g.restore(); g.save(); g.translate(lag, y); say(g, n, 182, -4, 33, mix(C.text, C.t2, .5 * q), { w: 600 }); fig(g, [[a], [BREAK + .05 + .03 * i, b], [MEET + .12 + .06 * i, a]], t, 182, 32, 28, C.t2, { w: 500 }); g.restore(); });
    g.restore();
    // the far end, with what had got into it
    const F = far(t); if (cut && XB + 14 + F < W + 60) { const x = XB + 14 + F; g.save(); shade(g, x, TY, OUT - XB, TH, 40, "40,43,0", .42, 12, 5, 2.6); rr(g, x, TY, OUT - XB, TH, 12, C.win); rr(g, x, TY - 10, RIM, TH + 20, 9, RIM_); rr(g, x + RIM, TY + WALL, OUT - XB, TH - 2 * WALL, 22, NIGHT_); if (t < 7) clip(g, x + RIM, TY + WALL, OUT - XB, TH - 2 * WALL, 22, () => { g.translate(F, 0); LANES.forEach((y, i) => run(g, i, t, LEMON, XB - 60)); }); g.restore(); }
  }
  film({ title: "Five programs of a computer send what they send. A WireGuard file is dropped on BoltTorrent, and a tunnel shoots out of its window: the torrents run inside it, and the browser, mail, music and chat run past it as before. The tunnel breaks: the torrents stop in it and nothing of them comes out, while the others run on. The tunnel is back, and the torrents go on by themselves.",
    w: FW, h: H, dur: D, calm: 4.4, rest: true, tol: .3, mtol: .5, draw(g, t) { ground(g, H, () => {
      if (t < GO + .5 || t > NEXT - .02) LANES.forEach((_, i) => run(g, i, t, INK, EDGE_ - 40)); others(g, t); if (!isNext(t)) file(g, t); windowOf(g, t); if (isNext(t)) file(g, t);
      ptr(g, t, [], { s: 2.7, at: q => { if (isNext(q)) { const [x, y] = come(q); return [x + 74, y + 92]; } const [x, y] = hold(Math.min(q, LET)), k = reach(seg(q, LET + .12, LET + 1)); return [x + 74 + 640 * k, y + 92 + 210 * k]; }, press: [[-.5, LET]], show: q => q < LET + 1.02 || isNext(q) });
    }); } });
}
