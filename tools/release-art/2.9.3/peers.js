// story
"use strict";
// What is typed goes to the column it is about. A letter alone is a flag: a lemon band is drawn down the Flags column, stays behind every D, and the rows without one close like the slats of a blind. A country does the same in its own
// column. Three of twenty-three are left, and Ctrl+A is about those three only. Esc opens the blind again.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 the peers in the order of their addresses, the box is empty                                                                  still
//  0.75 the box is pressed, 1.25 "D": the band runs down the flags (1.35 … 1.8), 1.85 it parts into the D's, the rows without one close (the move of this film)    still
//  3.50 "nl": the band runs down the countries, 4.05 only three rows are left, and the window is as low as they are                  5.0 still
//  5.50 Ctrl+A: the three are picked; 6.25 the menu, for those three                                                                 the poster 6.8
//  7.50 Copy the addresses (3); the note                                                                                             8.3 still
//  9.00 Esc: the slats open again, all twenty-three in their order: the beginning                                                    10.25
{
  const D = 10.25, H = 960, S = 2.55, X0 = 40, Y0 = 36, CW = 1360, CH = 888, W_ = CW / S, F = { fam: "Inter", w: 400, track: 0 }, BOX = .75, KD = 1.25, KN = [3.5, 3.62], ALLK = 5.5, MENU = 6.25, COPY = 7.5, ESC = 9, HEAD = 48, TH = 29, RH_ = 30, TOP = HEAD + TH;
  // from the left: the lock, country, address, client, flags, down (bigger windows have more columns)
  const X = { lock: 22, cc: 38, addr: 90, client: 234, flags: 361, down: W_ - 16 }, FP = 17;
  // address, country, client, flags, what comes from it. In the order of the addresses
  const P0 = [["192.0.2.14:51413", "SE", "Transmission 4.0.6", "D ? E H", "324 KB/s"], ["192.0.2.37:6881", "NL", "qBittorrent 5.0.3", "D U E", "307 KB/s"], ["192.0.2.60:49160", "FR", "Deluge 2.1.1", "d ? X"], ["192.0.2.118:6889", "NL", "libtorrent 2.0.10", "K u H"], ["192.0.2.201:21473", "DE", "qBittorrent 5.1.2", "D ? E", "281 KB/s"], ["198.51.100.8:6881", "GB", "µTorrent 3.6.0", "? H"], ["198.51.100.23:51413", "NL", "Transmission 4.0.6", "D ? E X", "273 KB/s"], ["198.51.100.40:8999", "ES", "qBittorrent 5.0.3", "d U I"], ["198.51.100.77:6881", "FR", "Deluge 2.1.1", "D ? H", "269 KB/s"], ["198.51.100.91:50000", "PL", "qBittorrent 5.1.2", "D U E", "202 KB/s"], ["198.51.100.130:6881", "NL", "µTorrent 3.6.0", "d ? P"], ["198.51.100.164:6882", "DE", "libtorrent 2.0.10", "D ? E", "245 KB/s"], ["198.51.100.212:6881", "SE", "Transmission 4.0.6", "K ?"], ["203.0.113.5:51413", "NL", "qBittorrent 5.1.2", "D U E H", "261 KB/s"], ["203.0.113.19:6881", "FI", "Deluge 2.1.1", "D ? X", "192 KB/s"], ["203.0.113.42:6881", "CZ", "qBittorrent 5.0.3", "d ? E"], ["203.0.113.58:6889", "GB", "libtorrent 2.0.10", "D ? H", "188 KB/s"], ["203.0.113.90:6881", "FR", "µTorrent 3.6.0", "u K"], ["203.0.113.111:6881", "DE", "qBittorrent 5.1.2", "D ? E", "176 KB/s"], ["203.0.113.140:6881", "AT", "Transmission 4.0.6", "? I"], ["203.0.113.177:6881", "NO", "Deluge 2.1.1", "d ? H"], ["203.0.113.203:6881", "SE", "qBittorrent 5.0.3", "D ? P", "154 KB/s"], ["203.0.113.240:6881", "NL", "qBittorrent 5.1.2", "d U E"]];
  const N = P0.length, isD = r => r[3].split(" ").includes("D"), isN = r => r[1] === "NL", GO1 = 1.85, GO2 = 4.05, t_ = (g, s, x, y, z, c, o = {}) => txt(g, s, x, y, z, c, { ...F, ...o });
  // which one of the rows that are in sight: a wave from the top
  const rankD = P0.map((r, i) => P0.slice(0, i).filter(q => !isD(q)).length), rankN = P0.map((r, i) => P0.slice(0, i).filter(isD).length), rankE = P0.map((r, i) => i);
  const tall = (t, i) => { const r = P0[i], keep = isD(r) && isN(r); if (keep) return 1; const T = isD(r) ? GO2 + .025 * rankN[i] : GO1 + .025 * rankD[i]; return t < ESC ? 1 - spring(t - T, 2, 1) : spring(t - ESC - .1 - .022 * rankE[i], 1.9, .9); };
  // the window: as high as its rows, no higher than the picture
  const ys = t => { let y = 0; const l = P0.map((_, i) => { const h = Math.max(0, tall(t, i)) * RH_, a = [y, h]; y += h; return a; }); return [l, y]; };
  // a band down a column, from the headings; then what it leaves behind
  const band = (t, T, go) => ({ k: smooth(seg(t, T, go - .02)), part: spring(t - go, 2.2, .86) });
  const box_ = { x: 176, y: 9, w: 216, h: 30 };
  function row_(g, t, i, y, h, k1, k2) {
    const r = P0[i], d = isD(r), n = isN(r), keep = d && n, pick = keep ? io(t, ALLK + .02 + .05 * [1, 6, 13].indexOf(i), ALLK + .2 + .05 * [1, 6, 13].indexOf(i)) * (1 - io(t, ESC + .02, ESC + .2)) : 0, m = RH_ / 2, q = h / RH_, bg = mix(C.card, C.acc, .13 * pick);
    g.save(); g.translate(0, y); g.scale(1, q); {
      if (pick > .01) { g.fillStyle = bg; g.fillRect(0, 0, W_, RH_); }
      const b = m + 4.6; if (r[3].includes("E")) icon(g, "lock-keyhole", X.lock, m, 12, C.acc);
      // the flag and the country on their lemon
      const wF = lerp(28, 17, k1.part), hF = lerp(RH_, 21, k1.part), wC = lerp(33, 27, k2.part), hC = lerp(RH_, 21, k2.part), offs = 1 - io(t, ESC, ESC + .16), bandY = TOP + (CH / S - TOP) * k1.k, bandY2 = TOP + (CH / S - TOP) * k2.k, onF = clamp((bandY - y) / Math.max(1, h)) * (d ? 1 : 1 - clamp(k1.part * 3)), onC = clamp((bandY2 - y) / Math.max(1, h)) * (n ? 1 : 1 - clamp(k2.part * 3));
      if (onF > .01 && offs > .01) rr(g, X.flags + 4 - wF / 2, m - hF / 2, wF, hF * onF * offs, 6 * clamp(k1.part), LEMON); if (onC > .01 && offs > .01) rr(g, X.cc + 9.5 - wC / 2, m - hC / 2, wC, hC * onC * offs, 6 * clamp(k2.part), LEMON);
      t_(g, r[1], X.cc + 9.5, b, 13, mix(C.text, INK, onC > .5 ? offs : 0), { al: "center", w: onC > .5 && n ? 600 : 500 }); t_(g, r[0], X.addr, b, 13, C.text); t_(g, r[2], X.client, b, 13, C.text); r[3].split(" ").forEach((f, j) => t_(g, f, X.flags + 4 + FP * j, b, 13, j ? C.t2 : mix(C.t2, INK, onF > .5 ? offs : 0), { al: "center", w: j ? 400 : 600 }));
      t_(g, r[4] || "—", X.down, b, 13, r[4] ? C.text : C.t3, { al: "right" }); g.fillStyle = C.line; g.fillRect(0, RH_ - .5, W_, .5);
    } g.restore();
  }
  const cap = (g, x, w, s, p) => { const dy = 3.5 * p; rr(g, x - w / 2, -17, w, 40, 10, mix("#141517", "#a9aaa4", p)); rr(g, x - w / 2, -21 + dy, w, 40, 10, mix("#484951", "#ffffff", p)); say(g, s, x, 4.4 + dy, 15.5, p > .5 ? INK : C.text, { al: "center", w: 600 }); };
  const keyIn = (t, a, b) => spring(t - a, 2, .8) * (1 - into(t, b, b + .22));
  film({ title: "The Peers tab of BoltTorrent with twenty-three peers and a box over them. D is typed: a lemon band runs down the Flags column, stays behind every D, and the rows without it close. Then nl: the same in the Country column, and three rows are left. Ctrl+A picks these three only, and the menu copies three addresses. Esc brings all of them back.",
    w: FW, h: H, dur: D, calm: 6.95, rest: true, tol: .3, mtol: .5, draw(g, t) { ground(g, H, () => {
      const [l, sum] = ys(t), ch = Math.min(CH, (TOP + sum) * S + 10), k1 = band(t, KD + .1, GO1), k2 = band(t, KN[1] + .08, GO2), f = io(t, BOX, BOX + .12) * (1 - io(t, ESC + .3, ESC + .5));
      // the keys stand on the lemon, where the window has given room
      { const a = keyIn(t, 4.75, 5.95), b = keyIn(t, 8.35, 9.2); if (a > .002) { const y = 1040 - 300 * a, p = presses([[ALLK - .12, ALLK + .16]], t), q = presses([ALLK], t); inZ(g, 220, y, 4.2, () => { cap(g, 0, 66, "Ctrl", p); cap(g, 62, 44, "A", q); }); } if (b > .002) { const p = presses([ESC], t); inZ(g, 220, 1040 - 300 * b, 4.2, () => cap(g, 0, 66, "Esc", p)); } }
      shade(g, X0, Y0, CW, ch, 36, "40,43,0", .42, 12, 5, 2.6); clip(g, X0, Y0, CW, ch, 36, () => { g.save(); g.translate(X0, Y0); g.scale(S, S); g.fillStyle = C.card; g.fillRect(0, 0, W_, CH / S);
        clip(g, 0, TOP, W_, CH / S - TOP, 0, () => { for (let i = 0; i < N; i++) if (l[i][0] + TOP < CH / S && l[i][1] > .9) row_(g, t, i, TOP + l[i][0], l[i][1], k1, k2); });
        // the line over the table, and the headings
        t_(g, "23 connected, 29 known", 16, 28.6, 12.5, C.t3); { const p = presses([BOX], t), z = 1 - .02 * p; turned(g, box_.x + box_.w / 2, box_.y + 15, 0, z, z, () => { rr(g, -box_.w / 2, -15, box_.w, 30, 7, C.up, { line: mix(C.line2, C.acc, f), lw: 1.2 }); }); const typed = t < KD || t > ESC + .02 ? "" : t < KN[0] ? "D" : t < KN[1] ? "D n" : "D nl", x = box_.x + 11, w = typed ? wide(g, typed, 15, 500, "Inter", 0) : 0; if (typed) t_(g, typed, x, 29.4, 15, C.text, { w: 500 }); else t_(g, "Find a peer", x, 28.8, 13, C.t3); if (f > .5) rr(g, x + w + 1, 16, 1.4, 16, .7, C.text); }
        t_(g, "Show all", W_ - 16, 28.6, 12.5, C.lime, { al: "right" }); g.fillStyle = mix(C.card, C.text, .018); g.fillRect(0, HEAD, W_, TH); g.fillStyle = C.line; g.fillRect(0, HEAD, W_, .6); g.fillRect(0, TOP - .6, W_, .6);
        const hot = (a, b) => io(t, a, a + .15) * (1 - io(t, b, b + .2)); [["Country", X.cc - 10, hot(KN[1] + .05, ESC)], ["Address", X.addr + (0), 1], ["Client", X.client, 0], ["Flags", X.flags - 1, hot(KD + .05, ESC)]].forEach(([s, x, on]) => t_(g, s, x, HEAD + 19, 12, mix(C.t3, C.text, on), { w: 500 })); t_(g, "Down", X.down, HEAD + 19, 12, C.t3, { al: "right", w: 500 }); g.restore(); });
      // the menu of the three, and the note
      const [mx, my] = [700, 448]; { const a = spring(t - MENU, 2.6, .82) * (1 - into(t, COPY + .16, COPY + .3)), hv = io(t, 6.95, 7.15), p = presses([COPY], t); if (a > .01) turned(g, mx, my, 0, lerp(.86, 1, a), lerp(.86, 1, a), () => { g.save(); g.globalAlpha *= clamp(a * 1.5); shade(g, 0, 0, 620, 212, 28, "24,27,0", .5, 12, 5, 2.6); rr(g, 0, 0, 620, 212, 28, C.up, { line: C.line2, lw: 2 }); turned(g, 310, 60, 0, 1 - .03 * p, 1 - .03 * p, () => { rr(g, -298, -46, 596, 92, 18, mix(C.up, C.text, .1 * hv)); t_(g, "Copy the addresses (3)", -268, 14, 42, C.text, { w: 500 }); }); t_(g, "Ban the selected peers (3)", 42, 166, 42, C.text, { w: 500 }); g.restore(); }); }
      { const a = spring(t - COPY - .25, 1.9, .8) * (1 - into(t, ESC + .02, ESC + .26)); if (a > .002) { const y = 1030 - 200 * a; rr(g, 760, y - 52, 600, 104, 28, C.card, { line: C.line2, lw: 2 }); icon(g, "copy-check", 822, y, 50, LEMON); t_(g, "Copied 3 addresses", 870, y + 14.5, 42, C.text, { w: 500 }); } }
      ptr(g, t, [[-1, 1136, 770], [BOX - .02, X0 + (box_.x + 120) * S, Y0 + 30 * S, .5, .1], [2.6, 1136, 770, .95, -.1], [MENU - .04, mx - 4, my - 6, .75, .12], [COPY - .1, mx + 562, my + 40, .7, -.1], [ESC + .5, 1136, 770, .95, .1]], { s: 2.4, press: [BOX, MENU, COPY] });
    }); } });
}
