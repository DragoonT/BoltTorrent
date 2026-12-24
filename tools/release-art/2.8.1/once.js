// story
// Checked once. A torrent is a wall of pieces, and the checked ones make a tick. The window goes up like a blind and the tick stays behind on the ground: the window comes back down over it, and not one piece is read again.
// One edge does it all: over it a checked piece is lemon on the dark window, under it ink on the lemon ground. Beats (seconds of the film; cause -> answer -> settle):
//  0.00 a wall of 91 pieces, 15 of them checked, the tick lacks its end
//  0.50 1.00 1.50 a peer asks for a piece that nobody has read yet: it fills from the disk, turns over to send, and comes back with its tick                    2.9 still
//  3.60 "Update and restart" is pressed, the blind goes up (4.20): what is left is the tick                                                                 4.8 still
//  5.20 the new window comes down over it (5.80), 18 of 91 as before
//  6.50 peers ask for all of them, one after another along the tick: each turns over and is sent at once                                                         9.0 still
// 10.10 the last three let go of what is in them, the next torrent                                                                                       11.0
{
  const D = 11, H = 960, CX = 40, CY = 40, CW = 1360, CH = 880, COLS = 13, ROWS = 7, GAP_ = 10, GX = 84, GY = 246, TW = (1272 - GAP_ * 12) / 13, TH = 81;
  const TICK = [[2, 3], [3, 3], [3, 4], [4, 4], [4, 5], [5, 5], [5, 6], [6, 5], [6, 4], [7, 4], [7, 3], [8, 3], [8, 2], [9, 2], [9, 1], [10, 1], [10, 0], [11, 0]], ASK = { 15: .5, 16: 1, 17: 1.5 }, READ = .56, GO = 3.6, UP = GO + .1, DOWN_ = 5.2, WAVE = 6.5, EN = 10.1;
  const at_ = ([c, r]) => [GX + c * (TW + GAP_) + TW / 2, GY + r * (TH + GAP_) + TH / 2], has = new Set(TICK.map(([c, r]) => c + r * COLS));
  const blind = t => t < DOWN_ ? 1 - Math.pow(seg(t, UP, UP + .52), 2.3) : spring(t - DOWN_, 1.55, .8);
  // a piece: how full, how much of its tick is drawn, how far it is turned over
  const full_ = (t, i) => ASK[i] === undefined ? 1 : io(t, ASK[i], ASK[i] + READ) * (1 - io(t, EN + .06 * (i - 15), EN + .4 + .06 * (i - 15))), sent = i => ASK[i] === undefined ? [WAVE + i * .085] : [ASK[i] + READ + .04, WAVE + i * .085];
  const turnOf = (t, i) => sent(i).reduce((a, T) => a + Math.PI * (smooth(seg(t, T, T + .26)) + smooth(seg(t, T + .5, T + .76))), 0);
  function piece(g, t, i, c, ink) {
    const [x, y] = at_(TICK[i]), f = full_(t, i), a = turnOf(t, i), co = Math.cos(a), sx = Math.max(.02, Math.abs(co)), lift = 1 + .07 * Math.abs(Math.sin(a)); if (f < .004) return; const first = ASK[i], half_ = first !== undefined && t < first + READ + .04 + .3;
    turned(g, x, y, 0, sx * lift, lift, () => { f > .995 ? rr(g, -TW / 2, -TH / 2, TW, TH, 15, c) : clip(g, -TW / 2, -TH / 2, TW, TH, 15, () => { g.fillStyle = c; g.fillRect(-TW / 2, TH / 2 - TH * f, TW, TH * f); }); if (co < 0) icon(g, "arrow-up", 0, 0, 46, ink, { lw: 2.6 }); else if (!half_ && f > .995) tickMark(g, 0, 0, 56, 1, ink, 2.1); });
  }
  film({ title: "A wall of the pieces of a torrent. The checked ones are lemon and make a tick. The window closes for an update, and the tick stays; the new window opens over it, and every piece is sent at once, without being read again.", w: FW, h: H, dur: D, calm: 3, rest: true, draw(g, t) { ground(g, H, () => {
    const k = blind(t), h = CH * k; if (t > UP && t < DOWN_ + 1.2) TICK.forEach((_, i) => piece(g, t, i, INK, LEMON));
    if (h > 2) { rr(g, CX, CY, CW, h, 34, CARD); clip(g, CX, CY, CW, h, 34, () => {
      brandName(g, 84, 72, 246); winButtons(g, 1340, 91); const p = presses([GO], t), news = t < DOWN_ ? 1 : spring(t - EN - .3, 2.2, .72);
      if (news > .02) turned(g, 988, 91, 0, news, news, () => pill(g, 0, 0, 372, 66, "Update and restart", { p, c: LEMON, ink: C.ink, r: 33 })); g.fillStyle = C.line; g.fillRect(CX, 142, CW, 2);
      icon(g, UPL, 104, 194, 42, LEMON); say(g, "Blender Open Movies", 140, 207, 38, C.text, { w: 600 }); say(g, "of 91 pieces checked", 1356, 207, 34, C.t2, { al: "right" }); fig(g, [["15"], [ASK[15] + .8, "16"], [ASK[16] + .8, "17"], [ASK[17] + .8, "18"], [EN + .1, "15"]], t, 1356 - wd(g, "of 91 pieces checked ", 34), 207, 34, C.text, { al: "right", w: 600 });
      for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) { const i = c + r * COLS, [x, y] = at_([c, r]); rr(g, x - TW / 2 + 1, y - TH / 2 + 1, TW - 2, TH - 2, 14, has.has(i) ? "#16171a" : "#222327", { line: "#303137", lw: 2 }); }
      TICK.forEach((_, i) => piece(g, t, i, LEMON, INK));
    }); }
    ptr(g, t, [[-1, 1500, 700], [GO - .25, 1010, 100, .95, .1], [DOWN_ + .9, 1500, 640, .8, -.1]], { s: 2.6, press: [GO], show: q => q > GO - 1.25 && q < DOWN_ + 1 });
  }); } });
}
