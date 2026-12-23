// story
"use strict";
// BoltTorrent without its window: it closes into its own progress bar, and the bar is the light of a small box on a shelf at home. Two screens open out of the box, and what is pressed on the phone happens
// on the computer and on the box in the same moment. The picture begins with the box and its screens (u = 4.75). Beats (seconds of the round u; cause -> answer -> settle):
//  0.00 the window comes up, under it a line for a command · 0.50 docker compose up -d is typed                                      1.40 still
//  1.75 Enter · 1.80 the move of this film: the window closes into its own bar (2.30), the plate of the command stretches into a shelf, what stands there comes up
//  2.36 the bar drops, 2.62 it lands and the box springs open round it; the books and the plant feel it                                3.00 still
//  3.25 two slips come out of the box, each with the same bar, and open: the page in a browser (3.85), the page on a phone (3.95)      4.50 still
//  5.45 the phone is taken up, 5.75 Start is pressed: at the same moment the second download runs on the phone, in the browser and as the second light of the box
//  8.50 the first one is whole everywhere, 8.75 its light runs over and floods the picture: lemon, and the next round comes up out of it
{
  const D = 9.25, H = 960, S = 2.5, L_ = lerp, ENTER = 1.75, SHUT = 1.8, DROP = 2.36, LAND = 2.62, OUT = 3.25, START = 5.75, WHOLE = 8.5, FLOOD = 8.75, OLIVE = ["#c5d10f", "#98a30f", "#6c7410"];
  const soft = (g, x, y, w, h, r, a, blur, dy, n = 8) => { if (a < .01 || w < 1 || h < 1) return; for (let i = 0; i < n; i++) { const e = (i + .5) / n, s = blur * (1 - 2 * e); g.save(); g.globalAlpha *= a * Math.exp(-Math.pow((e - .5) * 3.2, 2)) * 1.62 / n; rr(g, x - s, y - s + dy, w + 2 * s, h + 2 * s, Math.max(2, r + s), "#1e2100"); g.restore(); } };
  const hide = (g, x, y, w, h, fn) => { if (w <= .3 || h <= .3) return; g.save(); g.beginPath(); g.rect(x, y, w, h); g.clip(); fn(); g.restore(); };
  // how far the two downloads are
  const fa = t => clamp(L_(.06, 1, (t - .1) / (WHOLE - .1))), fb = t => t < START + .04 ? .22 : .22 + .13 * (t - START - .04), pct = f => `${(100 * Math.floor(f * 1000 + 1e-6) / 1000).toFixed(1)} %`;
  // the page asks the server twice a second, both figures step together; when their digits have turned (0.25 s) they say what the bars show
  const every = (fn, say_, a, b) => { const l = [[say_(fn(a))]]; for (let T = a + .5; T <= b + 1e-6; T += .5) l.push([T, say_(fn(T + .25))]); return l; }, SHARE = [every(fa, pct, 3.5, WHOLE), every(fb, pct, 3.5, 9)], GB = every(fa, f => `${(1.3 * f).toFixed(1)} GB of 1.3 GB`, .25, 1.3);
  // ---- the window at the start: a title bar and three downloads, all as in the program
  const WW = 424, WH_ = 43 + 3 * RH + 12, WX = (FW - WW * S) / 2, WY = 88, CAP = [400, 392, 640, 56, 28], CMD = "docker compose up -d", PLATE = [400, 742, 640, 100, 26], SHELF = [-20, 880, 1480, 22, 0];
  const BOX = [396, 742, 648, 128, 26], SLOT = [672, 788, 340, 17], SLOT2 = [672, 826, 340, 17];
  const wx = t => smooth(seg(t, SHUT + .16, SHUT + .52)), wy = t => smooth(seg(t, SHUT + .05, SHUT + .46)), LIST = [["Arch Linux", DOWN], ["Sintel 4K", UPL], ["Freesound", UPL]];
  function window_(g, t) {
    if (t > DROP + .3) return; const up = spring(t, 1.75, .8), dy = (1 - up) * 860, gather = .012 * Math.sin(Math.PI * seg(t, ENTER, SHUT + .1)), a = wx(t), b = wy(t), fall = 398 * Math.pow(seg(t, DROP, LAND), 2.1);
    const F = [WX, WY + dy, WW * S, WH_ * S, 32], q = v => F[v] + (CAP[v] - F[v]) * (v === 1 || v === 3 ? b : a), R = [q(0) - F[2] * gather / 2, q(1) - F[3] * gather / 2 + fall, q(2) + F[2] * gather, q(3) + F[3] * gather, L_(F[4], CAP[4], b)];
    if (t < LAND) { soft(g, ...R, .4, 28, 13, 17); rr(g, ...R, C.win); }
    // what is in it goes with the bar, and the edges close round it
    const m = smooth(seg(t, SHUT + .04, SHUT + .46)), go_ = m * (CAP[1] + 28 - WY - S * (43 + 26)); if (b < 1) clip(g, ...R, () => inZ(g, WX, WY + dy + go_, S, () => { brandName(g, 14, 14.5, 108); [["minus", WW - 88, 14], ["square", WW - 56, 11.5], ["close", WW - 22, 14.5]].forEach(([s, x, z]) => icon(g, s, x, 21.5, z, C.t2, { lw: 1.9 }));
      const w = WW - 24, k = smooth(seg(t, SHUT - .02, SHUT + .16)); clip(g, 12, 43, w, 3 * RH, 14, () => LIST.forEach(([n, ic], i) => { g.save(); g.translate(12, 43 + i * RH); g.fillStyle = i ? C.card : C.hov; g.fillRect(0, 0, w, RH); if (i) { g.fillStyle = C.line; g.fillRect(0, -.5, w, 1); } const go = i ? 0 : k; if (!i) rr(g, 0, 12 + 14 * k, 3, 28 * (1 - k), 1.5, LEMON);
        hide(g, 0, 0, 176 * (1 - go), RH, () => { icon(g, ic, 23, 26, 18, i ? C.fill : LEMON); say(g, n, TX, 22, 13.5, C.text, { w: 600 }); i ? say(g, i > 1 ? "sent 210 MB of 922 MB" : "sent 3.1 GB of 8.8 GB", TX, 40.6, 12, C.t2, { w: 400 }) : fig(g, GB, t, TX, 40.6, 12, C.t2, { w: 400, d: .22 }); });
        hide(g, 316 + 84 * go, 0, 84 * (1 - go), RH, () => { i ? nums(g, i > 1 ? "↑ 88 KB/s" : "↑ 639 KB/s", w - 13, 30.4, 12.6, C.text, { al: "right" }) : nums(g, "↓ 8.4 MB/s", w - 13, 30.4, 12.6, C.text, { al: "right" }); }); if (i) meterBar(g, 184, 26, 128, i > 1 ? .23 : .355, C.fill, 7, C.line2); g.restore(); })); }));
    // the bar: out of its row, along the closed window, and down into the box
    if (t < LAND) { const B0 = [WX + S * 196, WY + dy + S * (43 + 26 - 3.5), 128 * S, 7 * S], B1 = [CAP[0] + 26, CAP[1] + 18 + fall, CAP[2] - 52, 20], B = B0.map((v, i) => L_(v, B1[i], m)); bar(g, B, fa(t)); }
    rr(g, R[0] + 1, R[1] + 1, R[2] - 2, R[3] - 2, R[4] - 1, null, { line: C.edge, lw: t < LAND ? 2.5 : 0 });
  }
  const bar = (g, [x, y, w, h], f, c = LEMON, tr = "#3b3c43") => { rr(g, x, y, w, h, h / 2, tr); if (f > .002) clip(g, x, y, w, h, h / 2, () => { g.fillStyle = c; g.fillRect(x, y, w * f, h); }); };
  // ---- the plate of the command, later the shelf
  function plate(g, t) {
    const up = spring(t - .1, 1.75, .82), dy = (1 - up) * 420, k = spring(t - SHUT - .03, 1.75, .92), kx = spring(t - SHUT - .08, 1.8, .95), p = press(t, ENTER), R = [L_(PLATE[0], SHELF[0], kx), L_(PLATE[1], SHELF[1], k) + dy, L_(PLATE[2], SHELF[2], kx), L_(PLATE[3], SHELF[3], k), L_(PLATE[4], 0, clamp(kx))], z = 1 - .035 * p;
    const n = Math.min(CMD.length, Math.max(0, Math.floor((t - .5) / .046) + 1)); turned(g, 720, R[1] + R[3] / 2, 0, z, z, () => { g.translate(-720, -R[1] - R[3] / 2); if (t < SHUT + 1) soft(g, ...R, .34, 20, 9, 11); rr(g, ...R, C.win);
      if (t < SHUT + .3) clip(g, ...R, () => { const by = PLATE[1] + dy + 63, x0 = 494; txt(g, "$", 440, by, 40, LEMON, { fam: "Inter", w: 600, track: 0 }); const w = n ? wide(g, CMD.slice(0, n), 40, 500, "Inter", -.004) : 0; hide(g, x0 - 4, by - 50, w + 5, 70, () => txt(g, CMD, x0, by, 40, C.text, { fam: "Inter", w: 500, track: -.004 })); if (t < ENTER + .02) rr(g, x0 + w + 6, by - 36, 5, 46, 2.5, LEMON); }); });
  }
  // ---- what stands on the shelf: a few books and a plant. They come up from behind it, and feel the box land
  const rise = (t, lag) => spring(t - SHUT - .37 - lag, 2.1, .74), jolt = (t, lag, amp) => amp * Math.exp(-7 * Math.max(0, t - LAND - lag)) * Math.sin(24 * Math.max(0, t - LAND - lag)) * (t > LAND + lag ? 1 : 0);
  function things(g, t) {
    if (t < SHUT + .3) return; hide(g, 0, 560, FW, SHELF[1] - 560 + 1, () => {
      [[104, 30, 128, OLIVE[2]], [138, 42, 146, C.win], [184, 26, 116, OLIVE[1]], [214, 34, 136, PAPER]].forEach(([x, w, h, c], i) => { const y = SHELF[1] - h * rise(t, .03 * i) - Math.max(0, jolt(t, .02 + .015 * i, 17)); rr(g, x, y, w, h + 20, 5, c); rr(g, x + w * .28, y + 18, w * .44, 5, 2.5, i === 3 ? OLIVE[1] : i === 1 ? LEMON : INK); });
      { const y = SHELF[1] + 112 * (1 - rise(t, .12)), a = -.24 + .2 * (1 - rise(t, .12)) - jolt(t, .06, .035); g.save(); g.translate(292, y); g.rotate(a); rr(g, -8, -122, 28, 126, 5, OLIVE[0]); rr(g, 0, -104, 12, 5, 2.5, INK); g.restore(); }
      { const up = rise(t, .06), y = SHELF[1] + 210 * (1 - up) - Math.max(0, jolt(t, .03, 14)), breathe = .02 * Math.sin(TAU * t / D * 3); [[-.98, 66, 0], [.98, 68, 0], [-.52, 90, 1], [.54, 86, 1], [0, 104, 2]].forEach(([a, l, c], i) => { g.save(); g.translate(1226, y - 60); g.rotate(a + breathe * (1 + i * .3) + jolt(t, .05 + .02 * i, .1) * (a > 0 ? 1 : -1)); g.beginPath(); g.moveTo(0, 6); g.quadraticCurveTo(-l * .27, -l * .5, 0, -l); g.quadraticCurveTo(l * .27, -l * .5, 0, 6); g.closePath(); g.fillStyle = ["#6c7410", "#4d530f", "#2c3009"][c]; g.fill(); g.restore(); }); g.beginPath(); g.moveTo(1184, y - 66); g.lineTo(1268, y - 66); g.lineTo(1258, y + 4); g.lineTo(1194, y + 4); g.closePath(); g.fillStyle = PAPER; g.fill(); rr(g, 1178, y - 74, 96, 17, 5, "#dcdcd2"); }
    });
  }
  // ---- the box
  function box(g, t) {
    if (t < LAND - .02) return; const k = spring(t - LAND + .02, 2.3, .66), sq = jolt(t, 0, 5), C0 = [CAP[0], 0, CAP[2], CAP[3]], y0 = CAP[1] + 398, R = [L_(C0[0], BOX[0], k), L_(y0, BOX[1], k) + sq, L_(C0[2], BOX[2], k), L_(CAP[3], BOX[3], k) - sq, L_(28, BOX[4], clamp(k))], m = spring(t - LAND, 2, .85), f = fa(t);
    [470, 930].forEach(x => rr(g, x, BOX[1] + BOX[3] - 14 - 10 * (1 - clamp(k)), 40, 24, 5, "#0d0e0f")); soft(g, ...R, .3, 16, 6, 10); rr(g, ...R, C.card); rr(g, R[0] + 1, R[1] + 1, R[2] - 2, R[3] - 2, R[4] - 1, null, { line: "#3d3e45", lw: 2.5 });
    const n = out(t, LAND + .16, LAND + .5); if (n > .01) hide(g, 424, BOX[1] + 30, 216 * n, 70, () => brandName(g, 430 - 40 * (1 - n), BOX[1] + 50, 200));
    const give_ = 1 + .05 * Math.sin(Math.PI * seg(t, OUT - .06, OUT + .16)), S1 = [L_(CAP[0] + 26, SLOT[0], m), L_(y0 + 18, SLOT[1], m) + sq, L_(CAP[2] - 52, SLOT[2], m), L_(20, SLOT[3], m)]; turned(g, 0, S1[1] + S1[3] / 2, 0, 1, give_, () => { g.translate(0, -S1[1] - S1[3] / 2); bar(g, S1, f, LEMON, "#0f1012"); });
    const s2 = spring(t - LAND - .16, 2.2, .8); if (s2 > .02) { const lit = t < START ? 0 : fb(t) * spring(t - START, 2.6, .62), pop = 1 + .5 * Math.sin(Math.PI * seg(t, START, START + .22)); turned(g, SLOT2[0] + SLOT2[2] / 2, SLOT2[1] + SLOT2[3] / 2, 0, s2, s2 * pop, () => bar(g, [-SLOT2[2] / 2, -SLOT2[3] / 2, SLOT2[2], SLOT2[3]], lit, LEMON, "#0f1012")); }
  }
  // ---- the page of the server, in its own sizes and colours, by day
  const V = { bg: "#f6f7f8", panel: "#ffffff", line: "#e1e4e8", text: "#1d2329", t2: "#5b6570", acc: "#1f6f5c", bar: "#2f8f74", sel: "#e9f2ff", red: "#b4372f" }, T_ = (g, s, x, y, z, c, o = {}) => txt(g, s, x, y, z, c, { fam: "Inter", w: 400, track: -.004, ...o });
  const btn = (g, x, y, w, s, o = {}) => { const z = o.z || 1, p = o.p || 0, k = z * (1 - .12 * p); turned(g, x + w * z / 2, y + 15.5 * z, 0, k, k, () => { rr(g, -w / 2, -15.5, w, 31, 6, o.on ? V.acc : mix(V.panel, V.text, p), { line: o.on ? V.acc : mix(V.line, V.text, p), lw: 1 }); T_(g, s, 0, 5, 14, o.on ? "#ffffff" : o.c || (p > .5 ? "#ffffff" : V.text), { al: "center" }); }); };
  const LINES = [["Arch Linux", fa], ["Fedora 43", fb], ["Sintel 4K", () => 1], ["Freesound", () => 1], ["Kdenlive", () => 1]], WORD = [[["Downloading"], [WHOLE, "Seeding"]], [["Stopped"], [START, "Downloading"]], "Seeding", "Seeding", "Seeding"];
  // c: where the bar begins, how long it is, where the share and the state stand (0: no such column)
  function page(g, t, w, h, c) {
    g.fillStyle = V.bg; g.fillRect(0, 0, w, h); g.fillStyle = V.panel; g.fillRect(0, 0, w, c.top + 30); g.fillStyle = V.line; g.fillRect(0, c.top - 1, w, 1); g.fillRect(0, c.top + 29, w, 1); c.bar(g);
    T_(g, "Name", 8, c.top + 19.5, 12, V.t2, { w: 600 }); T_(g, "Progress", c.b, c.top + 19.5, 12, V.t2, { w: 600 }); if (c.s) T_(g, "State", c.s, c.top + 19.5, 12, V.t2, { w: 600 });
    LINES.forEach(([n, f], i) => { const y = c.top + 30 + 30 * i; if (i === 1) { const q = 1 - .012 * press(t, START + .03); turned(g, w / 2, y + 15, 0, 1, q, () => { g.fillStyle = V.sel; g.fillRect(-w / 2, -15, w, 30); }); } g.fillStyle = V.line; g.fillRect(0, y + 29, w, 1); T_(g, n, 8, y + 20, 14, V.text); const pop = i === 1 ? 4 * Math.sin(Math.PI * seg(t, START, START + .24)) : 0; if (i || c.own(t)) bar(g, [c.b, y + 11 - pop / 2, c.l, 8 + pop], f(t), V.bar, V.line); if (c.p) fig(g, SHARE[i] || "100.0 %", t, c.p, y + 20, 14, V.text, { w: 400, d: .21, lag: .02 }); if (c.s) fig(g, WORD[i], t, c.s, y + 19.5, 12, V.t2, { w: 400 }); });
    g.fillStyle = V.panel; g.fillRect(0, h - c.foot, w, c.foot); g.fillStyle = V.line; g.fillRect(0, h - c.foot, w, 1); fig(g, [["↓ 8.4 MB/s"], [START + .1, "↓ 14.2 MB/s"], [WHOLE + .1, "↓ 5.8 MB/s"]], t, 12, h - c.foot + 17, 12, V.t2, { w: 400 }); if (c.s) { T_(g, "↑ 639.0 KB/s", 98, h - c.foot + 17, 12, V.t2); T_(g, "Connected", 190, h - c.foot + 17, 12, V.t2); T_(g, "5 shown", w - 12, h - c.foot + 17, 12, V.t2, { al: "right" }); }
  }
  // a screen comes out of the box as a slip with the bar on it and opens round it. R: its place; i: which one; b: where the bar stands in the end
  const SLIP = [330, 48], BR = [50, 48, 900, 634, 24], PH_ = [1046, 34, 332, 650, 54], KB = 2.2, KP = 1.72, BO = [BR[0], BR[1] + 58], PO = [PH_[0] + 12, PH_[1] + 12];
  const CB = { top: 47, foot: 26, b: 146, l: 110, p: 262, s: 330, own: t => t > OUT + 1.1, bar: g => { T_(g, "BoltTorrent", 12, 28, 14, V.text, { w: 600 }); btn(g, 110, 8, 48, "Add", { on: 1 }); btn(g, 166, 8, 54, "Start"); btn(g, 228, 8, 53, "Stop"); btn(g, 289, 8, 74, "Remove", { c: V.red }); } };
  const PT = 129, CP = t => ({ top: PT, foot: 38, b: 88, l: 84, p: 0, s: 0, own: q => q > OUT + 1.22, bar: g => { T_(g, "14:05", 20, 24, 12, V.text, { w: 600 }); T_(g, "BoltTorrent", 12, 60, 14, V.text, { w: 600 }); btn(g, 110, 40, 48, "Add", { on: 1 }); btn(g, 12, 79, 56, "Start", { z: 1.33, p: presses([[START, START + .17]], t) }); btn(g, 95, 79, 53, "Stop", { z: 1.33 }); } });
  function screen(g, t, R, i, draw, B1, frame) {
    const T0 = OUT + .1 * i; if (t < T0) return; const fly = spring(t - T0, 1.7, .86), a = spring(t - T0 - .26, 1.85, .84), b = spring(t - T0 - .32, 1.75, .84), cx = L_(720 + (i ? 120 : -120), R[0] + R[2] / 2, fly), cy = L_(BOX[1] + 40, B1[1] + B1[3] / 2, fly), Q = [L_(cx - SLIP[0] / 2, R[0], a), L_(cy - SLIP[1] / 2, R[1], b), L_(SLIP[0], R[2], a), L_(SLIP[1], R[3], b), L_(24, R[4], clamp(b))];
    frame(g, Q, clamp(b)); const m = clamp(spring(t - T0 - .14, 2.2, .9)), bh = L_(18, B1[3], m), B = [cx + L_(-145, B1[0] - R[0] - R[2] / 2, m), cy - bh / 2, L_(290, B1[2], m), bh]; if (t > T0 + .27) draw(g, Q, clamp(b), cx - R[0] - R[2] / 2, B[1] + B[3] / 2 - B1[1] - B1[3] / 2); if (t < T0 + 1.12) bar(g, B, fa(t), V.bar, V.line);
  }
  const layer = (g, fn) => { g.save(); g.beginPath(); g.rect(-9, -9, FW + 18, H + 18); g.clip(); fn(); g.restore(); };   // always there: the recorder keeps what is in it together
  function screens(g, t) {
    layer(g, () => t > OUT - .1 && screen(g, t, BR, 0, (g, Q, _, ox, oy) => { const [x, y, w, h, r] = Q; clip(g, x, y, w, h, r, () => { g.save(); g.translate(ox, oy); g.save(); g.translate(...BO); g.scale(KB, KB); page(g, t, BR[2] / KB, (BR[3] - 58) / KB, CB); g.restore(); g.fillStyle = "#dfe2e6"; g.fillRect(BR[0], BR[1], BR[2], 58); rr(g, BR[0] + 14, BR[1] + 10, 420, 38, 19, "#ffffff"); icon(g, "server", BR[0] + 38, BR[1] + 29, 21, V.t2, { lw: 2.2 }); T_(g, "192.168.1.20:8080", BR[0] + 60, BR[1] + 37.5, 23, V.t2); g.restore(); }); },
      [BO[0] + KB * CB.b, BO[1] + KB * (CB.top + 41), KB * CB.l, KB * 8], (g, Q) => { soft(g, ...Q, .36, 28, 13, 17); rr(g, ...Q, "#ffffff"); }));
    const held = spring(t - START + .32, 2, .8) - spring(t - START - .5, 1.7, .9), p = presses([START], t), lift = 12 * held - 5 * p; g.save(); g.translate(0, -lift);
    layer(g, () => t > OUT - .1 && screen(g, t, PH_, 1, (g, Q, b, ox, oy) => { const e = 12 * b; clip(g, Q[0] + e, Q[1] + e, Q[2] - 2 * e, Q[3] - 2 * e, Math.max(4, Q[4] - e), () => { g.fillStyle = V.bg; g.fillRect(PH_[0] - 60, PH_[1], PH_[2] + 120, PH_[3]); g.save(); g.translate(ox, oy); g.save(); g.translate(...PO); g.scale(KP, KP); page(g, t, (PH_[2] - 24) / KP, (PH_[3] - 24) / KP, CP(t)); g.restore(); rr(g, PH_[0] + PH_[2] / 2 - 10, PH_[1] + 27, 20, 20, 10, "#0d0e0f"); rr(g, PH_[0] + PH_[2] / 2 - 56, PH_[1] + PH_[3] - 26, 112, 6, 3, V.text); g.restore(); }); },
      [PO[0] + KP * 88, PO[1] + KP * (PT + 41), KP * 84, KP * 8], (g, Q, b) => { soft(g, ...Q, .36 + .06 * held, 28, 13 + 6 * held, 17); rr(g, ...Q, b > .02 ? "#0d0e0f" : "#ffffff"); })); g.restore();
  }
  film({ title: "BoltTorrent on a home server. “docker compose up -d” is typed, the window closes into its own progress bar, and the bar becomes the light of a small box on a shelf. Out of the box open its page in a browser and on a phone. Start is pressed on the phone, and in the same moment the download runs in the browser and as a second light on the box.",
    w: FW, h: H, dur: D, from: 4.75, calm: 5.3, tol: .34, rest: true, mtol: .6, draw(g, t) { ground(g, H, () => {
      things(g, t); screens(g, t); plate(g, t); box(g, t); window_(g, t);
      // the light runs over
      const k = Math.pow(seg(t, FLOOD, FLOOD + .44), 2.3); if (t > FLOOD) { const e = [L_(SLOT[0], -40, k), L_(SLOT[1], -40, k), L_(SLOT[2], FW + 80, k), L_(SLOT[3], H + 80, k)]; rr(g, ...e, L_(8, 60, k), LEMON); }
    }); } });
}
