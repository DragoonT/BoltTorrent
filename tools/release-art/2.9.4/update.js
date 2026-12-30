// story
"use strict";
// A torrent is only the case; the episodes in it are yours. Eight of them stand in their case like a set on a shelf. The tracker has a new .torrent, and on "Update" the old case is drawn away from behind them. For a moment they stand
// there alone, and not one of them has moved. The new case comes up behind them with nine places, and only the ninth is empty: it fills.
// Counted: 860 MB are here, 412 MB are new, 1.2 GB together, so it goes on at 67 %; 137 MB/s, three seconds.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 the set of eight in its case                                                                              still
//  0.75 "⋯" is pressed, 1.50 "Update the torrent…": the item opens into the dialog                                2.25 still, one reads
//  4.25 "Update" is pressed: the dialog goes down, the old case goes up, the eight stand alone (the move of this film)      4.85 still
//  5.10 the new case comes up behind them, one place wider, 5.75 the ninth begins to come                          7.7 the poster
//  8.75 it is here, its neighbours feel it                                                                         still
// 10.25 the shelf moves on to the next set: the beginning                                                          11.25
{
  const D = 11.25, H = 960, DOTS = .75, ITEM = 1.5, UP = 4.25, IN = 5.1, GET = 5.75, DONE = 8.75, NEXT = 10.25, PX = 145, SW = 124, SX = 76, SY = 262, SH_ = 626, CY = 36, CH = 888, X0 = 40, F = { fam: "Inter", w: 500, track: 0 }, BLUE = "#6cb2ff";
  const t_ = (g, s, x, y, z, c, o = {}) => txt(g, s, x, y, z, c, { ...F, ...o }), jolt = (t, T, a, f = 26, z = 9) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T));
  const SET = [["Casting off", "#e2503f", "#fff3e6"], ["Harbour lights", "#ffb35c", "#5a2c00"], ["The long swell", "#1f6f80", "#e4f6f4"], ["Two bells", "#f6ead0", "#33302a"], ["A letter home", "#5b4c9c", "#efeaff"], ["Fog signal", "#8fc7d3", "#12353d"], ["Shallow water", "#2f8f5b", "#eafbea"], ["Morning, other side", "#ff8f86", "#4b1210"], ["New episode", "#2468d8", "#ffffff"]];
  const right = n => SX + n * PX - (PX - SW) + 36, share_ = t => clamp((t - GET) / (DONE - GET)), PCT = follow(t => pct((860 + 412 * share_(t)) / 1272), GET, DONE, .25);
  // ---- one episode as a spine: its number, its name along it. Its lower edge stands on the floor of the case
  function face_(g, i, x, y) {
    const [name, c, ink] = SET[i]; g.fillStyle = c; g.fillRect(x, y, SW, SH_); g.fillStyle = mix(c, ink, .22); g.fillRect(x, y + 150, SW, 5); g.fillRect(x, y + SH_ - 44, SW, 5);
    t_(g, String(i + 1), x + SW / 2, y + 112, 96, ink, { al: "center", w: 700, fam: "InterDisplay" }); g.save(); g.translate(x + SW / 2 + 15, y + SH_ - 68); g.rotate(-Math.PI / 2); t_(g, name, 0, 0, 42, ink, { w: 600 }); g.restore();
  }
  const spine = (g, i, x, dy) => { shade(g, x, SY + dy, SW, SH_, 12, "0,0,0", .4, 7, 3, 2.4); clip(g, x, SY + dy, SW, SH_, 12, () => face_(g, i, x, SY + dy)); };
  // ---- the case with n places; everything of it moves by dy
  function case_(g, t, n, dy) {
    const w = right(n) - X0; if (dy <= -960 || dy >= 960) return; g.save(); g.translate(0, dy); shade(g, X0, CY, w, CH, 36, "40,43,0", .42, 12, 5, 2.6); rr(g, X0, CY, w, CH, 36, C.card); rr(g, X0 + 1, CY + 1, w - 2, CH - 2, 35, null, { line: C.edge, lw: 2 });
    for (let i = 0; i < n; i++) rr(g, SX + i * PX - 4, SY - 4, SW + 8, SH_ + 8, 15, "#141517"); t_(g, "Harbour sounds", SX + 4, 122, 62, C.text, { fam: "InterDisplay", w: 600, track: -.012 });
    g.beginPath(); g.arc(SX + 14, 191, 10, 0, TAU); g.fillStyle = C.acc; g.fill();
    if (n === 8) { t_(g, "Seeding", SX + 38, 205, 40, C.text, { w: 600 }); t_(g, "8 files, 860 MB", SX + 38 + wide(g, "Seeding", 40, 600, "Inter", 0) + 22, 205, 40, C.t2, { w: 400 }); const p = presses([DOTS], t), hot = io(t, DOTS - .2, DOTS - .05) * (1 - io(t, ITEM + .1, ITEM + .3)); turned(g, 1172, 118, 0, 1 - .08 * p, 1 - .08 * p, () => { rr(g, -44, -40, 88, 80, 40, mix(C.card, C.text, .08 + .1 * hot)); icon(g, "fill/ellipsis", 0, 0, 50, C.text); }); }
    else { fig(g, [["Downloading"], [DONE + .05, "Seeding"]], t, SX + 38, 205, 40, C.text, { ...F, w: 600 }); fig(g, [["↓ 137 MB/s"], [DONE + .05, ""]], t, SX + 38 + wide(g, "Downloading", 40, 600, "Inter", 0) + 22, 205, 40, C.t2, { ...F, w: 400 }); fig(g, [[""], [DONE + .3, "9 files, 1.2 GB"]], t, SX + 38 + wide(g, "Seeding", 40, 600, "Inter", 0) + 22, 205, 40, C.t2, { ...F, w: 400 }); fig(g, PCT, t, right(9) - 38, 188, 128, C.text, { fam: "InterDisplay", w: 600, track: -.02, al: "right", d: .22, lag: .02 }); }
    g.restore();
  }
  // the ninth: its place, and it as far as it is here
  function ninth(g, t, dy) {
    const x = SX + 8 * PX, k = share_(t); g.save(); g.translate(0, dy); t_(g, "9", x + SW / 2, SY + 112, 96, "#4a4b52", { al: "center", w: 700, fam: "InterDisplay" }); g.restore(); if (k <= 0) return;
    const top = SY + SH_ * (1 - k), up = jolt(t, DONE, -13, 22, 8); if (k >= 1) return spine(g, 8, x, up); clip(g, x, top, SW, SH_ - (top - SY), 12, () => { face_(g, 8, x, SY); g.fillStyle = BLUE; g.fillRect(x, top, SW, 10); });
  }
  // ---- the item of the menu and the dialog it opens into
  const IX = 640, IY = 176, IW = 560, IH = 92, DX = 200, DY_ = 226, DW = 1040, DH = 570;
  function dialog(g, t) {
    if (t < DOTS + .02 || t > UP + .6) return; const a = spring(t - DOTS - .03, 2.8, .86), k = spring(t - ITEM - .1, 1.9, .86), q = clamp(k), away = 860 * ei(seg(t, UP + .1, UP + .48)), p = presses([ITEM], t), x = lerp(IX, DX, k), y = lerp(IY, DY_, k), w = lerp(IW, DW, k), h = lerp(IH * clamp(a), DH, k), bg = mix(C.up, C.card, q); if (h < 6) return;
    g.save(); g.translate(0, away); shade(g, x, y, w, h, lerp(20, 34, q), "0,0,0", .6, 18, 8, 2.6); rr(g, x, y, w, h, lerp(20, 34, q), bg); rr(g, x + 1, y + 1, w - 2, h - 2, lerp(19, 33, q), null, { line: C.line2, lw: 2 });
    clip(g, x, y, w, h, lerp(20, 34, q), () => {
      const hot = io(t, ITEM - .3, ITEM - .15) * (1 - clamp(q * 5)), z = lerp(42, 58, q), tx = lerp(x + 36, x + 50, q), ty = lerp(y + 60, y + 92, q); if (hot > .02) turned(g, x + w / 2, y + h / 2, 0, 1 - .04 * p, 1 - .04 * p, () => rr(g, -w / 2 + 10, -h / 2 + 10, w - 20, h - 20, 13, mix(bg, C.text, .13 * hot)));
      // the words of the item are the title of the dialog; only its three dots stay behind
      g.save(); g.translate(tx, ty); g.scale(z / 58, z / 58); t_(g, "Update the torrent", 0, 0, 58, C.text, { w: 600 }); if (q < .25) t_(g, "…", wide(g, "Update the torrent", 58, 600, "Inter", 0), 0, 58, C.text, { w: 600, a: 1 - q * 4 }); g.restore();
      [["check", "8 files stay, 860 MB"], ["plus", "1 new file, 412 MB"], ["file-check", "Nothing has to be read again"]].forEach(([ic, s], i) => OWN[i](() => { const e = out(t, ITEM + .42 + .07 * i, ITEM + .74 + .07 * i); if (e <= 0) return; const Y = DY_ + 184 + i * 82 + 60 * (1 - e); g.save(); g.globalAlpha *= e; icon(g, ic, DX + 72, Y - 16, 46, i === 1 ? BLUE : C.t2, { lw: 2.2 }); t_(g, s, DX + 120, Y, 46, C.text); g.restore(); }));
      const b = out(t, ITEM + .6, ITEM + .9); if (b > 0) { const Y = DY_ + 486 + 90 * (1 - b), P_ = presses([UP], t); g.fillStyle = C.line; g.fillRect(DX, Y - 70, DW, 2); rr(g, DX + 516, Y - 42, 204, 84, 18, C.up); t_(g, "Cancel", DX + 618, Y + 14, 40, C.text, { al: "center", w: 600 }); turned(g, DX + 868, Y, 0, 1 - .07 * P_, 1 - .07 * P_, () => { rr(g, -126, -42, 252, 84, 18, C.acc); icon(g, "refresh-cw", -78, 0, 42, C.onacc, { lw: 2.2 }); t_(g, "Update", -42, 14, 40, C.onacc, { w: 600 }); }); }
    }); g.restore();
  }
  function scene(g, t) {
    const old = t < UP + .18 ? 14 * io(t, UP + .08, UP + .18) : 14 - 990 * ei(seg(t, UP + .18, UP + .6)), neu = 960 * (1 - spring(t - IN, 1.45, .8));
    if (t < UP + .6) case_(g, t, 8, old); if (t > IN) { case_(g, t, 9, neu); ninth(g, t, neu); }
    for (let i = 0; i < 8; i++) OWN[i](() => spine(g, i, SX + i * PX, t > DONE ? jolt(t, DONE + .035 * (8 - i), -9 * Math.pow(.62, 7 - i), 22, 8) : 0));
  }
  film({ title: "Eight episodes stand in the case of the torrent Harbour sounds. Update the torrent is chosen, and the dialog says: 8 files stay, 1 new file, nothing has to be read again. On Update the old case goes away and the eight stay where they are; a new one with nine places comes up behind them, and only the ninth episode is downloaded.",
    w: FW, h: H, dur: D, calm: 7.73, rest: true, tol: .35, mtol: .5, draw(g, t) { ground(g, H, () => {
      const k = smooth(seg(t, NEXT, NEXT + .8)); if (k < 1) { g.save(); g.translate(-1460 * k, 0); scene(g, Math.min(t, NEXT + .01)); g.restore(); } if (k > 0) { g.save(); g.translate(1460 * (1 - k), 0); scene(g, 0); g.restore(); }
      dialog(g, t);
      ptr(g, t, [[-1, 1340, 760], [DOTS - .1, 1180, 126, .62, .1], [ITEM - .1, 1010, 232, .5, -.1], [2.7, 1330, 860, .9, -.1], [UP - .1, 1130, 728, .8, .1], [4.85, 1344, 600, .45, .1], [6, 930, 128, .75, .25], [D - .1, 1340, 760, 1, -.1]], { s: 2.4, press: [DOTS, ITEM, UP] });
    }); } });
}
