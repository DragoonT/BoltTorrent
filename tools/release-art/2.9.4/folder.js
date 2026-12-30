// story
"use strict";
// A line of the Files tab and the file on the disk are one thing. "Show in folder" is pressed in the menu of one file, and the folder opens out of that very line: its small sign grows into the picture of the file, its name goes under
// it, and there it is, the one that is selected among its neighbours. Closed, the folder draws back into the line. Then "Check files" over the list: every file is read, one after the other.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 the Files tab, nine files, all of them here                                                       still
//  0.75 the menu of the third file     1.75 "Show in folder" is pressed: the folder opens out of its line (the move of this film)      2.5 still, one reads
//  4.50 the cross: the folder draws back into the line
//  6.00 "Check files" is pressed: the bars empty and fill again, file after file, until 9.0                still, and it is the beginning     10.5
{
  const D = 10.5, H = 960, MENU = .75, SHOW = 1.75, SHUT = 4.5, CHECK = 6, X0 = 40, Y0 = 36, CW = 1360, CH = 888, LY = 150, RH_ = 86, S = 2, F = { fam: "Inter", w: 500, track: 0 }, PAPER_ = "#f6f5f0", BLUE = "#2468d8", GREY = "#66645e";
  const FILES = [["01 — part 1.mkv", "736 MB", "harbour"], ["02 — part 2.mkv", "649 MB", "night"], ["03 — part 3.mkv", "504 MB", "lakes"], ["04 — part 4.mkv", "810 MB", "town"], ["05 — part 5.mkv", "908 MB", "dunes"], ["06 — part 6.mkv", "553 MB", "road"], ["07 — part 7.mkv", "550 MB", "meadow"], ["08 — part 8.mkv", "1.6 GB", "planes"], ["readme.txt", "2.3 KB", null]], BYTES = [736, 649, 504, 810, 908, 553, 550, 1638, 40], SUM = BYTES.reduce((a, b) => a + b, 0);
  const t_ = (g, s, x, y, z, c, o = {}) => txt(g, s, x, y, z, c, { ...F, ...o });
  // the reading of file i: from … to; a large one takes longer
  const R0 = CHECK + .3, R1 = 9, FROM_ = BYTES.map((_, i) => R0 + (R1 - R0) * BYTES.slice(0, i).reduce((a, b) => a + b, 0) / SUM), TO_ = BYTES.map((b, i) => FROM_[i] + (R1 - R0) * b / SUM), done = (i, t) => t < CHECK + .1 ? 1 : t < FROM_[i] ? 0 : seg(t, FROM_[i], TO_[i]);
  const rowY = i => LY + RH_ * i, tile = i => [X0 + 12 + 336 * (i % 4), 132 + 330 * Math.floor(i / 4)], TW = 328, PW = 276, PH_ = 196;
  const picture = (g, i, x, y, w, h, r) => { const a = FILES[i][2]; clip(g, x, y, w, h, r, () => { if (a === "planes") rr(g, x - 1, y - 1, w + 2, h + 2, 0, "#4a35b8"); g.save(); g.translate(x, y - (w - h) * .55); g.scale(w / 100, w / 100); ART[a](g, 99); g.restore(); }); };
  const sheetIcon = (g, x, y) => { rr(g, x, y, 150, PH_, 12, "#ffffff", { line: "#cfcdc4", lw: 3 }); for (let i = 0; i < 5; i++) rr(g, x + 24, y + 40 + i * 26, i === 4 ? 60 : 102, 8, 4, "#c4c2b8"); };
  function line_(g, i, t) {
    const y = rowY(i), a = done(i, t), was = t > CHECK + .1 && t < TO_[i], gone = clamp((t - CHECK - .05) / .25), f = t > CHECK && t < FROM_[i] ? 1 - eo(gone) : a, on = t >= FROM_[i] && t < TO_[i] ? 1 : 0;
    checkAt(g, 102, y + 43); icon(g, i === 8 ? "file-text" : "film", 162, y + 43, 40, C.t2); t_(g, FILES[i][0], 200, y + 57, 40, C.text);
    rr(g, 740, y + 37, 290, 12, 6, mix(C.card, C.text, .13)); if (f > .004) clip(g, 740, y + 37, 290, 12, 6, () => { g.fillStyle = was && t > FROM_[i] - .02 ? C.amber : C.acc; g.fillRect(740, y + 37, 290 * f, 12); });
    if (on) t_(g, Math.floor(100 * done(i, FROM_[i] + (Math.floor((t - FROM_[i]) / .1 + 1e-6) + .5) * .1)) + "%", 1190, y + 57, 38, C.amber, { al: "right" }); else cell(g, t < FROM_[i] ? [["100%"], [CHECK + .1, "waiting"]] : [["100%"]], t, 1190, y + 57, 38, s => s === "waiting" ? C.t3 : C.text, { al: "right" }); t_(g, FILES[i][1], 1362, y + 56, 36, C.t2, { al: "right", w: 400 });
    if (i < 8) { g.fillStyle = C.line; g.fillRect(80, y + RH_ - 1, CW - 80, 2); }
  }
  const checkAt = (g, x, y) => { g.save(); g.translate(x, y); g.scale(2.3, 2.3); checkBox(g, 0, 0, 1); g.restore(); };
  function tab(g, t) {
    shade(g, X0, Y0, CW, CH, 36, "40,43,0", .42, 12, 5, 2.6); clip(g, X0, Y0, CW, CH, 36, () => {
      g.fillStyle = C.card; g.fillRect(X0, Y0, CW, CH); checkAt(g, 102, 94); t_(g, "9 files", 144, 108, 40, C.t2);
      const p = presses([CHECK], t), busy = io(t, CHECK + .1, CHECK + .25) - io(t, R1, R1 + .2), hot = io(t, CHECK - .25, CHECK - .1) - io(t, CHECK + .1, CHECK + .3), ink = mix(C.text, C.t3, .8 * busy);
      turned(g, 847, 94, 0, 1 - .06 * p, 1 - .06 * p, () => { rr(g, -155, -38, 310, 76, 18, mix(C.card, C.text, .07 + .08 * hot)); icon(g, "file-check", -112, 0, 42, ink); t_(g, "Check files", -78, 13, 38, ink, { w: 600 }); });
      icon(g, "pencil", 1062, 94, 38, C.t2); t_(g, "Rename files…", 1096, 107, 38, C.t2, { w: 600 }); g.fillStyle = C.line; g.fillRect(X0, LY - 2, CW, 2);
      const lit = io(t, MENU - .2, MENU) - io(t, SHUT + .75, SHUT + 1.1); if (lit > 0) { g.fillStyle = mix(C.card, C.text, .08 * lit); g.fillRect(X0, rowY(2), CW, RH_ - 1); }
      for (let i = 0; i < 9; i++) i < 8 ? OWN[i](() => line_(g, i, t)) : line_(g, i, t);
    }); rr(g, X0 + 1, Y0 + 1, CW - 2, CH - 2, 35, null, { line: C.edge, lw: 2 });
  }
  // the menu of a file, as the program has it
  const MX = 430, MY = 372, MW = 520, IT = ["Rename", "Show in folder", "Copy path", "Check file", "Delete from disk…"], IH = 76, itemY = i => 14 + IH * i + (i > 3 ? 18 : 0), MH = itemY(5) + 12;
  function menu(g, t) {
    if (t < MENU || t > SHOW + .3) return; const k = spring(t - MENU, 2.8, .86), q = 1 - into(t, SHOW + .05, SHOW + .16), h = MH * clamp(k) * q; if (h < 4) return;
    shade(g, MX, MY, MW, h, 22, "0,0,0", .5, 14, 6, 2.4); clip(g, MX, MY, MW, h, 22, () => { g.fillStyle = C.up; g.fillRect(MX, MY, MW, MH); const hot = io(t, SHOW - .4, SHOW - .25), p = presses([SHOW], t); turned(g, MX + MW / 2, MY + itemY(1) + IH / 2, 0, 1 - .05 * p, 1 - .05 * p, () => { if (hot > 0) rr(g, -MW / 2 + 12, -IH / 2 + 2, MW - 24, IH - 4, 14, mix(C.up, C.text, .13 * hot)); t_(g, IT[1], -MW / 2 + 44, 14, 40, C.text); });
      IT.forEach((s, i) => { if (i !== 1) t_(g, s, MX + 44, MY + itemY(i) + IH / 2 + 14, 40, i > 3 ? C.red : C.text); }); g.fillStyle = C.line2; g.fillRect(MX + 30, MY + itemY(4) - 10, MW - 60, 2); });
    rr(g, MX + 1, MY + 1, MW - 2, Math.max(0, h - 2), 21, null, { line: C.line2, lw: 2 });
  }
  // the folder. k: 0 it is the line, 1 it is open
  const OPEN = SHOW + .16, open_ = (t, late = 0) => t < SHUT ? spring(t - OPEN - late, 1.55, .86) : 1 - smooth(seg(t, SHUT + .1 + late * .5, SHUT + .62));
  function folder(g, t) {
    if (t < OPEN || t > SHUT + .62) return; const k = open_(t), q = clamp(k), y0 = rowY(2), top = lerp(y0, Y0, k), bot = lerp(y0 + RH_ - 1, Y0 + CH, k), r = lerp(4, 36, q), z = .02 * clamp((k - 1) * 10);
    shade(g, X0, top, CW, bot - top, r, "0,0,0", .45 * q, 12, 5, 2.6); clip(g, X0, top, CW, bot - top, r, () => {
      g.fillStyle = PAPER_; g.fillRect(X0, 0, CW, H); const hy = top - Y0; g.save(); g.translate(0, hy); icon(g, "fill/folder", 102, 84, 52, "#e0a92e"); t_(g, "Kdenlive — editing lessons", 146, 99, 42, "#1b1b1a", { w: 600 });
      const p = presses([SHUT], t), hot = io(t, SHUT - .3, SHUT - .15); turned(g, 1340, 84, 0, 1 - .1 * p, 1 - .1 * p, () => { rr(g, -34, -32, 68, 64, 14, mix(PAPER_, "#1b1b1a", .1 * hot)); icon(g, "x", 0, 0, 42, "#3b3a37", { lw: 2.2 }); }); g.fillStyle = "#e2e0d8"; g.fillRect(X0, 126, CW, 2); g.restore();
      clip(g, X0, top + 94, CW, 900, 0, () => { for (let i = 0; i < 9; i++) if (i !== 2) (i < 8 ? OWN[i] : f => f())(() => { const [x, y] = tile(i), far = Math.hypot(i % 4 - 2, Math.floor(i / 4)), e = t < SHUT ? spring(t - OPEN - .06 - .045 * far, 1.9, .8) : 1, dy = (i < 4 ? hy * .4 : 0) + 120 * (1 - e) * (i < 4 ? .6 : 1); g.save(); g.translate(0, dy); if (FILES[i][2]) picture(g, i, x + 26, y + 18, PW, PH_, 14); else sheetIcon(g, x + 89, y + 18); t_(g, FILES[i][0], x + TW / 2, y + 266, 34, "#1b1b1a", { al: "center" }); g.restore(); }); });
    }); rr(g, X0 + 1, top + 1, CW - 2, bot - top - 2, Math.max(1, r - 1), null, { line: mix(PAPER_, "#1b1b1a", .18), lw: 2 });
  }
  // the file itself: the line's sign and name go to their places in the folder, and back
  function file_(g, t) {
    // the selection runs along the line before the folder opens, and back off it when it is closed
    const run = t < OPEN ? out(t, SHOW + .03, OPEN) : 1 - smooth(seg(t, SHUT + .64, SHUT + .9)); if (t < SHOW + .03 || run <= .001) return; if (run < 1) clip(g, X0, rowY(2) - 1, CW * run, RH_ + 2, 0, () => body(g, t)); else body(g, t);
  }
  function body(g, t) { const k = open_(t, .03), q = clamp(k), [tx, ty] = tile(2), y0 = rowY(2), a = smooth(clamp(q * 1.15));
    // the picture goes up over the name first, then the name goes under it
    const w = lerp(40, PW, k), h = lerp(30, PH_, k), x = lerp(142, tx + 26, k), y = lerp(y0 + 58, ty + 18 + PH_, smooth(clamp(k / .13)) * (k > 1 ? k : 1)) - h;
    const px = lerp(X0, tx, k), py = Math.min(lerp(y0, ty, k), y - 18 * q), pw = lerp(CW, TW, k), ph = lerp(y0 + RH_ - 1, ty + 304, k) - py; shade(g, px, py, pw, ph, lerp(2, 22, q), "0,0,0", .4 * Math.sin(Math.PI * q), 12, 6, 2.4); rr(g, px, py, pw, ph, lerp(2, 22, q), "#cfe0fb"); rr(g, px + 2, py + 2, pw - 4, ph - 4, lerp(2, 20, q), null, { line: BLUE, lw: 4 });
    picture(g, 2, x, y, w, h, lerp(5, 14, q));
    const z = lerp(40, 34, q), nw = wide(g, FILES[2][0], 40, 500, "Inter", 0); g.save(); g.translate(Math.max(px + 24 + nw * z / 80, lerp(200 + nw / 2, tx + TW / 2, k > 1 ? k : smooth(clamp((k - .16) / .84)))), lerp(y0 + 57, ty + 266, k)); g.scale(z / 40, z / 40); t_(g, FILES[2][0], 0, 0, 40, "#123a80", { al: "center", w: 500 }); g.restore();
  }
  film({ title: "The Files tab of a torrent in BoltTorrent, nine files. In the menu of the third one Show in folder is pressed, and the folder opens out of its line: its sign grows into the picture of the file, selected among the others. The folder is closed and draws back into the line. Then Check files is pressed over the list, and every file is read, one after the other.",
    w: FW, h: H, dur: D, calm: 3.4, rest: true, tol: .35, mtol: .5, draw(g, t) { ground(g, H, () => {
      tab(g, t); folder(g, t); file_(g, t); menu(g, t);
      ptr(g, t, [[-1, 640, 700], [MENU - .08, 428, 372, .65, .1], [SHOW - .1, 730, 506, .55, -.1], [2.9, 1010, 872, .9, .1], [SHUT - .1, 1346, 92, .8, .1], [CHECK - .1, 930, 104, .8, .12], [8.2, 640, 700, 1, .1]], { s: 2.4, press: [MENU, SHOW, SHUT, CHECK] });
    }); } });
}
