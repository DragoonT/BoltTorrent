// story
// Your browser, your look. The same BoltTorrent in a browser on a computer and on a phone. A theme is poured over the page from the sheet that was pressed, and the phone stays as it is; on the phone the text grows, and the
// computer stays as it is. Beats (seconds of the film; cause -> answer -> settle):
//  0.00 both in Graphite, both at 100 %                                                                                        still
//  1.00 "Sand" is pressed on the computer: its colours run out of the little sheet over the whole page (the move of this film)    2.8 still
//  3.60 "130 %" is pressed on the phone: the plate steps there, the rows grow, the near one first                                  5.6 still
//  6.60 "As in BoltTorrent": Graphite runs over the page from the button
//  8.10 "100 %" on the phone, the rows go back                                                                                    9.6
{
  const D = 9.6, H = 960, P1 = 1, P2 = 3.6, P3 = 6.6, P4 = 8.1, BX = 40, BY = 40, BW_ = 888, BH = 880, TOP_ = 62, PX = 960, PY = 40, PW = 440, PH_ = 880, IN = 14;
  // the colours of the page's themes, from assets/themes.css; the pill of Tablo is lemon by night, ink by day
  const GRAPH = { bg: "#1b1c1f", sheet: "#26272b", card: "#222327", line: "#34353a", t: "#ececee", t2: "#a6a7ae", track: "#35363c", acc: LEMON, ink: "#151600", raise: "#36373d", on: "#50515a" }, SAND = { bg: "#ece3d4", sheet: "#faf6ef", card: "#f5efe5", line: "#ddd2bf", t: "#2a2118", t2: "#5f5244", track: "#ddd2bf", acc: "#2a2118", ink: "#fffaf3", raise: "#ebe2d3", on: "#d9cdb9" };
  const THEMES = [["Night", "#0a0a0b", "#131315", "#f2f2f3", "#828289", LEMON], ["Graphite", "#1b1c1f", "#26272b", "#ececee", "#909198", LEMON], ["Midnight", "#090d17", "#131a29", "#e8edf7", "#7b859b", LEMON], ["Contrast", "#000000", "#0d0d0d", "#ffffff", "#b0b0b8", LEMON], ["Paper", "#eeede8", "#fbfaf7", "#141414", "#6c6a64", "#141414"], ["Sand", "#ece3d4", "#faf6ef", "#2a2118", "#6f6256", "#2a2118"], ["Chalk", "#eef0f3", "#fdfdfe", "#161a22", "#656c7a", "#161a22"]];
  const LIST = [["Arch Linux", "861 MB of 1.3 GB", .645, "↓ 5.1 MB/s", DOWN], ["Sintel 4K", "3.1 GB of 8.8 GB", .355, "↓ 1.8 MB/s", DOWN], ["Big Buck Bunny", "sent 1.7 GB", 1, "↑ 639 KB/s", UPL], ["Tears of Steel", "sent 4.2 GB", 1, "↑ 240 KB/s", UPL], ["Kdenlive", "447 MB of 6.2 GB", .07, "↓ 1.0 MB/s", DOWN], ["Freesound", "378 MB of 922 MB", .41, "↓ 0.4 MB/s", DOWN]];
  const PAGE = BH - TOP_, SHEET = 432, SY = BY + BH - SHEET, TWI = 194.5, TH = 150, tileAt = i => [BX + 34 + (i % 4) * (TWI + 14), SY + (i < 4 ? 86 : 86 + TH + 16)];
  // ---- the page on the computer, in one set of colours. sel: which sheet is chosen, by night and by day
  function page(g, c, night, t) {
    g.fillStyle = c.bg; g.fillRect(BX, BY + TOP_, BW_, PAGE); brandName(g, BX + 34, BY + TOP_ + 27, 214, c.t, night ? LEMON : c.t); rr(g, BX + BW_ - 34 - 132, BY + TOP_ + 20, 132, 54, 27, c.acc); icon(g, "plus", BX + BW_ - 34 - 104, BY + TOP_ + 47, 27, c.ink, { lw: 2.5 }); say(g, "Add", BX + BW_ - 34 - 82, BY + TOP_ + 58, 31, c.ink, { w: 600 });
    const y0 = BY + TOP_ + 92, h = SY - y0 + 40; clip(g, BX + 20, y0, BW_ - 40, h, 24, () => { g.fillStyle = c.card; g.fillRect(BX + 20, y0, BW_ - 40, h); LIST.slice(0, 3).forEach((r, i) => rowOf(g, r, BX + 20, y0 + i * 98, BW_ - 40, 1, c, 98)); });
    // the settings of the page: its themes
    g.save(); g.beginPath(); g.roundRect(BX, SY, BW_, SHEET + 40, [30, 30, 0, 0]); g.fillStyle = c.sheet; g.fill(); g.restore(); g.fillStyle = c.line; g.fillRect(BX + 30, SY, BW_ - 60, 2);
    say(g, "Theme", BX + 34, SY + 54, 36, c.t, { w: 600 }); const own = t > P1 && t < P3; say(g, "for this browser only", BX + 162, SY + 54, 30, c.t2); 
    THEMES.forEach(([n, bg, sh, tx, t3, k], i) => { const [x, y] = tileAt(i), on = i === 1 || i === (own ? 5 : 6), p = i === 5 ? presses([P1], t) : 0; turned(g, x + TWI / 2, y + TH / 2, 0, 1 - .05 * p, 1 - .05 * p, () => { g.translate(-TWI / 2, -TH / 2); rr(g, 0, 0, TWI, TH, 18, c.raise); clip(g, 0, 0, TWI, TH, 18, () => { g.fillStyle = bg; g.fillRect(0, 0, TWI, 94); rr(g, 14, 15, 112, 64, 9, sh, { line: mix(sh, t3, .35), lw: 1.5 }); rr(g, 26, 28, 68, 6, 3, tx); rr(g, 26, 42, 44, 6, 3, t3); rr(g, 26, 60, 54, 6, 3, k); rr(g, 138, 18, 36, 21, 10.5, k); });
      say(g, n, 14, 134, 28, on ? c.t : c.t2, { w: 600 }); if (on) { tickMark(g, TWI - 26, 124, 27, 1, c.t, 2.4); rr(g, 1.5, 1.5, TWI - 3, TH - 3, 17, null, { line: c.t, lw: 4 }); } }); });
  }
  // a row of the list, w wide; k is the size of the text
  function rowOf(g, [n, sub, f, r, s], x, y, w, k, c, h, phone) {
    icon(g, s, x + 38, y + (phone ? 34 * k : h / 2), 36 * (phone ? k : 1), c.t); const tx = x + 38 + 34 * (phone ? k : 1); say(g, n, tx, y + (phone ? 45 : 43) * k, 31 * k, c.t, { w: 600 });
    if (phone) { say(g, r, tx, y + 82 * k, 27 * k, c.t2); rr(g, tx, y + 97 * k, x + w - 24 - tx, 7 * k, 4, c.track); rr(g, tx, y + 97 * k, (x + w - 24 - tx) * f, 7 * k, 4, c.t); }
    else { say(g, sub, tx, y + 77, 27, c.t2); rr(g, x + 420, y + h / 2 - 4, 206, 9, 4.5, c.track); rr(g, x + 420, y + h / 2 - 4, 206 * f, 9, 4.5, c.t); say(g, r, x + w - 28, y + h / 2 + 10, 29, c.t, { al: "right", w: 600 }); }
    g.fillStyle = c.line; g.fillRect(x, y + h - 1, w, 2);
  }
  // the way of a theme over the page: a circle from the place that was pressed
  const wave = (t, T) => 1180 * out(t, T + .02, T + 1.05), from1 = [tileAt(5)[0] + TWI / 2, tileAt(5)[1] + 60], BACKB = [BX + BW_ - 34 - 170, SY + 44], from3 = BACKB;
  const over = (g, [x, y], r, fn) => { g.save(); g.beginPath(); g.roundRect(x - r, y - r, 2 * r, 2 * r, r); g.clip(); fn(); g.restore(); };
  const back = (g, c, t) => { const k = spring(t - P1 - .55, 2.2, .8) * (1 - spring(t - P3 - .5, 2.4, .95)); if (k > .02) turned(g, ...BACKB, 0, k, k, () => pill(g, 0, 0, 336, 62, "As in BoltTorrent", { p: presses([P3], t), c: mix(c.raise, c.on, io(t, P3 - .4, P3 - .2)), ink: c.t, size: 31 })); };
  // ---- the phone
  const PCT = ["90", "100", "110", "120", "130"], SW = (PW - 2 * IN - 40) / 5, segAt = i => PX + IN + 20 + SW * i, SGY = PY + PH_ - 128, big = (t, lag) => 1 + .3 * spring(t - P2 - .05 - lag, 1.8, .74) - .3 * spring(t - P4 - .05 - lag, 1.9, .82);
  function phone(g, t) {
    const c = GRAPH; rr(g, PX, PY, PW, PH_, 66, "#0b0c0d"); clip(g, PX + IN, PY + IN, PW - 2 * IN, PH_ - 2 * IN, 53, () => {
      g.fillStyle = c.bg; g.fillRect(PX, PY, PW, PH_); brandName(g, PX + IN + 24, PY + 50, 186, c.t, LEMON); icon(g, "settings", PX + PW - IN - 42, PY + 65, 34, c.t2, { lw: 1.9 }); let y = PY + 108; clip(g, PX + IN + 12, y, PW - 2 * IN - 24, 640, 24, () => { g.fillStyle = c.card; g.fillRect(PX, y, PW, 700); for (let i = 0; i < 6; i++) { const k = big(t, .05 * Math.max(0, 4 - i)); rowOf(g, LIST[i], PX + IN + 12, y, PW - 2 * IN - 24, k, c, 124 * k, true); y += 124 * k; } });
      const sy = PY + PH_ - IN - 214; g.beginPath(); g.roundRect(PX, sy, PW, 300, [34, 34, 0, 0]); g.fillStyle = c.sheet; g.fill(); g.fillStyle = c.line; g.fillRect(PX + 40, sy, PW - 80, 2); rr(g, PX + PW / 2 - 30, sy + 14, 60, 6, 3, "#4b4c53"); say(g, "Text size", PX + IN + 24, sy + 66, 34, c.t, { w: 600 }); say(g, "%", PX + PW - IN - 24, sy + 66, 30, c.t2, { al: "right" });
      rr(g, PX + IN + 14, SGY - 34, PW - 2 * IN - 28, 72, 20, c.raise); const at = lerp(1, 4, spring(t - P2 - .02, 2.1, .84) * (1 - spring(t - P4 - .02, 2.1, .84))); rr(g, segAt(at), SGY - 27, SW, 58, 15, c.on); PCT.forEach((s, i) => nums(g, s, segAt(i) + SW / 2, SGY + 13, 31, Math.abs(at - i) < .5 ? c.t : c.t2, { al: "center", w: 600 }));
    });
  }
  film({ title: "BoltTorrent's page is open in a browser on a computer and on a phone. The theme “Sand” is pressed, and its colours run over the page on the computer while the phone stays dark. On the phone the text is set to 130 %, and the rows grow.", w: FW, h: H, dur: D, calm: 5.4, rest: true, mtol: .5, draw(g, t) { ground(g, H, () => {
    clip(g, BX, BY, BW_, BH, 34, () => { g.fillStyle = "#0f1012"; g.fillRect(BX, BY, BW_, TOP_ + 2); [0, 1, 2].forEach(i => { g.beginPath(); g.arc(BX + 40 + i * 32, BY + 31, 9, 0, TAU); g.fillStyle = "#3a3b42"; g.fill(); }); rr(g, BX + 200, BY + 12, 488, 38, 19, "#26272b"); say(g, "homeserver:8080", BX + 444, BY + 40, 26, C.t2, { al: "center" });
      const sand = t > P1 && t < P3 + 1.1, r1 = wave(t, P1), r3 = wave(t, P3); clip(g, BX, BY + TOP_, BW_, PAGE, 0, () => {
        if (!sand || r1 < 1175) { page(g, GRAPH, true, t); } if (sand) over(g, from1, Math.max(1, r1), () => { page(g, SAND, false, t); back(g, SAND, t); }); if (t > P3 && t < P3 + 1.1) over(g, from3, Math.max(1, r3), () => { page(g, GRAPH, true, t); back(g, GRAPH, t); }); });
    });
    phone(g, t); const u = t > D - .9 ? t - D : t;
    ptr(g, u, [[-.9, 760, 1010], [P1 - .3, from1[0] + 24, from1[1] + 36, .95, .12], [P2 - .3, segAt(4) + SW / 2 + 8, SGY + 16, .95, -.12], [P3 - .3, BACKB[0] + 40, BACKB[1] + 14, 1, .12], [P4 - .25, segAt(1) + SW / 2 + 8, SGY + 16, .85, -.12], [D - .92, 1000, 1030, .5, .1]], { s: 2.6, press: [P1, P2, P3, P4] });
  }); } });
}
