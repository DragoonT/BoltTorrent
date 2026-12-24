// story
// Limits follow the category. Four torrents seed towards four stops of their own; one button, and the stops slide into one line, the category's. From then on whoever moves the line moves all four.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 four bars, four stops: 1.0, 3.0, 0.8 and 2.0                                                                             still
//  1.00 "Let them follow the category" is pressed: the stops slide to 1.5 and lock into one line (the move of this film), the button's row says what was done           2.7 still
//  3.60 "Own" is pressed: the field comes out with 1.5 · 4.20 it becomes 2.5: the line walks, and the four go with it                                            5.4 still
//  6.60 "As in Settings" again: back to 1.5
//  8.10 "Undo": the line lets go, each stop goes to its own place                                                                                            10.0
{
  const D = 10, H = 960, GO = 1, OWN = 3.6, SET = 4.25, BACK = 6.6, UNDO = 8.1, AX = 566, PER = 252, TOPH = 372, LY = 40 + TOPH + 20, LH = 880 - TOPH - 20, RH_ = 114, RY = LY + 22;
  const ROWS_ = [["Sintel 4K", .62, 1], ["Tears of Steel", 1.24, 3], ["Cosmos Laundromat", .34, .8], ["Big Buck Bunny", .95, 2]], xOf = v => AX + v * PER;
  const line_ = t => chase([[-9, 1.5], [SET + .05, 2.5, 1.7, .8], [BACK + .05, 1.5, 1.7, .8]], t), stop_ = (t, i) => { const o = ROWS_[i][2], k = spring(t - GO - .08 - .05 * i, 1.8, .72) * (1 - spring(t - UNDO - .06 - .05 * i, 1.9, .74)); return lerp(o, line_(t - .02 * i), k); };
  const held = t => clamp(spring(t - GO - .5, 2.2, .95) * (1 - io(t, UNDO, UNDO + .16)));
  const SEG = [["As in Settings: 1.5×", 372], ["No limit", 184], ["Own", 126]], SX = 500, SY = 196, SH = 72;
  const segX = i => SX + 6 + SEG.slice(0, i).reduce((a, s) => a + s[1], 0);
  film({ title: "Four torrents have share limits of their own, each at another place. “Let them follow the category” is pressed, and the four stops slide into one line. The category's limit is changed, and the line moves with all four. “Undo” gives each its own back.", w: FW, h: H, dur: D, calm: 2.9, rest: true, draw(g, t) { ground(g, H, () => {
    // ---- the category's options
    rr(g, 40, 40, 1360, TOPH, 34, CARD); clip(g, 40, 40, 1360, TOPH, 34, () => {
      icon(g, "tag", 106, 104, 42, LEMON, { lw: 2 }); say(g, "Video", 146, 118, 42, C.text, { w: 600 }); say(g, "Options of the category", 1356, 116, 32, C.t2, { al: "right" });
      say(g, "Ratio limit", 84, SY + 48, 36, C.text, { w: 600 }); const own = spring(t - OWN - .04, 2.1, .84) * (1 - spring(t - BACK - .04, 2.1, .9)), kx = lerp(segX(0), segX(2), own), kw = lerp(SEG[0][1], SEG[2][1], clamp(own));
      rr(g, SX, SY, 12 + 682, SH, 20, "#2b2c31"); rr(g, kx, SY + 6, kw, SH - 12, 15, "#4a4b53"); SEG.forEach(([s, w], i) => { const on = Math.abs(own * 2 - i) < .5; say(g, s, segX(i) + w / 2, SY + 47, 32, on ? C.text : C.t2, { w: 600, al: "center" }); });
      const box = clamp(own), typed = t > SET - .3 && t < SET + .7; if (box > .02) clip(g, SX + 706, SY - 4, 170 * box, SH + 8, 20, () => { rr(g, SX + 708, SY + 1, 150, SH - 2, 20, TRAY_, { line: typed ? LEMON : EDGE_, lw: 3 }); fig(g, [["1.5"], [SET, "2.5"], [BACK + .6, "1.5"]], t, SX + 734, SY + 49, 36, C.text, { w: 600 }); if (typed && Math.floor((t - SET + .3) / .25) % 2 === 0) { g.fillStyle = LEMON; g.fillRect(SX + 800, SY + 18, 3, SH - 36); } });
      // the row of those that do not follow, and what is said when they do
      g.fillStyle = C.line; g.fillRect(40, SY + SH + 26, 1360, 2); const yy = 326, done = spring(t - GO - .12, 2, .92) * (1 - spring(t - UNDO - .12, 2, .92)), hh = 118; clip(g, 40, SY + SH + 28, 1360, hh, 0, () => {
        const y0 = yy + 32 - hh * done; say(g, "4 torrents have limits of their own", 84, y0 + 12, 34, C.text, { w: 600 }); pill(g, 1094, y0, 524, 74, "Let them follow the category", { p: presses([GO], t), c: mix("#3a3b42", "#4b4c54", io(t, GO - .4, GO - .2) * (1 - io(t, GO + .4, GO + .5))), size: 33 });
        const y1 = y0 + hh; g.beginPath(); g.arc(106, y1, 22, 0, TAU); g.fillStyle = LEMON; g.fill(); tickMark(g, 106, y1, 30, io(t, GO + .35, GO + .6), C.ink, 2.4); say(g, "4 torrents follow their category now", 146, y1 + 12, 34, C.text, { w: 600 }); pill(g, 1284, y1, 144, 74, "Undo", { p: presses([UNDO], t), c: mix("#3a3b42", "#4b4c54", io(t, UNDO - .4, UNDO - .2) * (1 - io(t, UNDO + .4, UNDO + .5))), size: 33 }); });
    });
    // ---- its torrents: how far each has seeded, and where it stops
    rr(g, 40, LY, 1360, LH, 34, CARD); const HB = held(t), lx = xOf(line_(t));
    ROWS_.forEach(([n, f, o], i) => { const y = RY + i * RH_ + RH_ / 2, s = stop_(t, i), x = xOf(s), v = s.toFixed(1) + "×"; if (i) { g.fillStyle = C.line; g.fillRect(84, y - RH_ / 2 - 1, AX - 84 - 36, 2); }
      say(g, n, 84, y - 2, 36, C.text, { w: 600 }); nums(g, `ratio ${f.toFixed(2)}`, 84, y + 38, 30, C.t2); rr(g, AX, y - 9, 1340 - AX, 18, 9, "#2f3036"); rr(g, AX, y - 9, f * PER, 18, 9, C.fill);
      rr(g, x - 9, y - 30, 18, 60, 9, CARD); });
    if (HB > .01) rr(g, lx - 3, LY + 24, 6, (LH - 48) * HB, 3, LEMON);
    ROWS_.forEach((_, i) => rr(g, xOf(stop_(t, i)) - 5, RY + i * RH_ + RH_ / 2 - 26, 10, 52, 5, LEMON));
    ROWS_.forEach(([, , o], i) => { const y = RY + i * RH_ + RH_ / 2, s = stop_(t, i), x = xOf(s), a = 1 - io(t, GO + .1, GO + .3) * (1 - io(t, UNDO + .25, UNDO + .5)); if (a > .02) { g.save(); g.globalAlpha *= a; nums(g, o.toFixed(1) + "×", x, y - 38, 30, LEMON, { al: "center", w: 600 }); g.restore(); } });
    ptr(g, t > D - .9 ? t - D : t, [[-.9, 1500, 800], [GO - .3, 1240, 380, .95, .12], [OWN - .3, SX + 640, SY + 56, .75, .1], [BACK - .3, SX + 210, SY + 56, .8, -.1], [UNDO - .3, 1300, 378, .8, .1], [D - .95, 1500, 800, .75, -.1]], { s: 2.6, press: [GO, OWN, BACK, UNDO] });
  }); } });
}
