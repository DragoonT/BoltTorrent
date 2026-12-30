// story
"use strict";
// What BoltTorrent knows of a drive is the drive's own imprint. A drive as large as half the picture stands in the window, its pieces on it. It is pulled out in the middle of the download, and in the window every piece it had is left
// as its outline, with the figure they make. The same drive comes back and fits into its imprint, piece by piece; it is read, and only what never was there is downloaded.
// Counted: 120 pieces, 1.3 GB, so 11.1 MB each; 12 of them come in a second, 133 MB/s. 60 are here at 0.00, 78 when the drive goes: 65 %.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 it downloads
//  1.50 the drive is pulled out to the right, its imprint stays (the move of this film)     1.75 Error, the figure stands      still, one reads
//  3.75 the drive comes back, 4.25 it hits its imprint
//  5.25 "Check again" is pressed: an edge runs over the drive and reads it, until 6.75; what is read is blue again
//  6.75 the 42 that lacked come, 10.25 all of them are here                                                                  still
// 11.25 this one goes up, the next one comes after it: the beginning                                                         12.25
{
  const D = 12.25, H = 960, OFF = 1.5, ERR = 1.75, BACK = 3.75, HIT = 4.25, GO = 5.25, READ = 5.375, READY = 6.75, FULL = 10.25, NEXT = 11.25, X0 = 40, Y0 = 36, CW = 1360, CH = 888, BY_ = 470, BH_ = 408, NX_ = 20, NY_ = 6, PX = 55, CELL = 47, GX = 88, GY = BY_ + 41, N0 = 60, N1 = 78, ALL = 120, RATE = 12, GB = 1.3;
  const NEWC = "#2468d8", PALE = "#a9bfe0", BODY = "#f1f0ea", NONE_ = "#dcdbd3", F = { fam: "Inter", w: 500, track: 0 }, t_ = (g, s, x, y, z, c, o = {}) => txt(g, s, x, y, z, c, { ...F, ...o }), jolt = (t, T, a, f = 26, z = 9) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T));
  // the order in which the pieces come: as in a swarm, here and there
  const ORDER = Array.from({ length: ALL }, (_, i) => i).sort((a, b) => hash(a * 3 + 7) - hash(b * 3 + 7)), at_ = i => [GX + (i % NX_) * PX, GY + Math.floor(i / NX_) * PX];
  const have = t => t < OFF ? N0 + Math.floor(RATE * Math.max(0, t) + 1e-6) : t < READY ? N1 : Math.min(ALL, N1 + Math.floor(RATE * (t - READY) + 1e-6)), born = k => k < N0 ? -9 : k < N1 ? (k - N0 + 1) / RATE : READY + (k - N1 + 1) / RATE;
  const cells = (g, from, to, c, grow = 0) => { g.beginPath(); for (let k = from; k < to; k++) { const [x, y] = at_(ORDER[k]); g.roundRect(x - grow, y - grow, CELL + 2 * grow, CELL + 2 * grow, 10); } g.fillStyle = c; g.fill(); };
  const PCT = [...follow(t => pct(have(t) / ALL), 0, OFF, .25), ...follow(t => pct(have(t) / ALL), READY + .25, FULL, .25).map((e, i) => i ? e : [READY + .25, e[0]])];
  const MB_ = [...follow(t => by(GB * have(t) / ALL), 0, OFF, .5), ...follow(t => by(GB * have(t) / ALL), READY + .5, FULL, .5).map((e, i) => i ? e : [READY + .5, e[0]])];
  const LEFTS = [...follow(t => eta(GB * (1 - have(t) / ALL), 133), 0, OFF, .5), [ERR, ""], ...follow(t => eta(GB * (1 - have(t) / ALL), 133), READY + .1, FULL - 1.1, .5).map((e, i) => i ? e : [READY + .1, e[0]]), [FULL - .95, ""]];
  const STATE = [["Downloading"], [ERR, "Error"], [READ, "Checking"], [READY, "Downloading"], [FULL + .05, "Seeding"]], SAYS = [["↓ 133 MB/s"], [ERR, ""], [READY, "↓ 133 MB/s"], [FULL + .05, ""]];
  const sweep = t => smooth(seg(t, READ, READY - .06));
  // where the drive is: 0 in its place. It gives a little to the left before it goes, and it bumps when it is back
  const drift = t => t < OFF - .09 ? 0 : t < BACK ? -10 * io(t, OFF - .09, OFF) * (1 - io(t, OFF, OFF + .1)) + 1480 * ei(seg(t, OFF, OFF + .5)) : t < HIT ? 1480 * (1 - Math.pow(seg(t, BACK, HIT), .62)) : jolt(t, HIT, -13, 30, 10);
  function drive(g, t) {
    const dx = drift(t); if (dx > 1440) return; g.save(); g.translate(dx, 0); const x = 62, w = 1316;
    shade(g, x, BY_, w, BH_, 30, "0,0,0", .55, 12, 5, 2.4); rr(g, x, BY_, w, BH_, 30, BODY); rr(g, x + 1.5, BY_ + 1.5, w - 3, BH_ - 3, 28.5, null, { line: "#ffffff", lw: 3 });
    g.beginPath(); for (let i = 0; i < ALL; i++) { const [a, b] = at_(i); g.roundRect(a, b, CELL, CELL, 10); } g.fillStyle = NONE_; g.fill();
    const s = sweep(t), sx = GX - 14 + (NX_ * PX + 20) * s, old = t > OFF + .55 && t < READY;
    if (old) { cells(g, 0, N1, PALE); if (s > 0) clip(g, GX - 14, BY_, sx - GX + 14, BH_, 0, () => cells(g, 0, N1, NEWC)); if (t > READ && t < READY) rr(g, sx - 6, BY_ + 18, 12, BH_ - 36, 6, INK); }
    else { cells(g, 0, t < 9 ? t < OFF + 1 ? N0 : N1 : N1, NEWC); for (let k = t < OFF + 1 ? N0 : N1; k < ALL; k++) { const q = t - born(k); if (q <= 0 || (t < OFF + 1 && k >= N1)) continue; const [a, b] = at_(ORDER[k]), z = lerp(.3, 1, spring(q, 3, .62)); turned(g, a + CELL / 2, b + CELL / 2, 0, z, z, () => rr(g, -CELL / 2, -CELL / 2, CELL, CELL, 10, NEWC)); } }
    const ex = GX + NX_ * PX + 14; g.fillStyle = "#d3d2ca"; g.fillRect(ex, BY_ + 34, 3, BH_ - 68); t_(g, "E:", ex + 28, BY_ + 96, 62, INK, { fam: "InterDisplay", w: 700 }); for (let i = 0; i < 5; i++) rr(g, ex + 30, BY_ + 258 + i * 22, 80, 10, 5, "#c9c8bf"); const on = t < OFF + .2 || t > HIT; rr(g, ex + 30, BY_ + 130, 36, 14, 7, on ? NEWC : "#b9b8b0"); g.restore();
  }
  // what is left in the window when the drive is gone
  function imprint(g, t) {
    rr(g, 62, BY_, 1316, BH_, 30, "#131416"); if (t < OFF - .1 || t > READY) return; g.beginPath(); for (let i = 0; i < ALL; i++) { const [a, b] = at_(i); g.roundRect(a, b, CELL, CELL, 10); } g.fillStyle = "#1c1d20"; g.fill();
    cells(g, 0, N1, "#4a2f31"); g.beginPath(); for (let k = 0; k < N1; k++) { const [x, y] = at_(ORDER[k]); g.roundRect(x + 1.5, y + 1.5, CELL - 3, CELL - 3, 8.5); } g.strokeStyle = C.red; g.lineWidth = 3; g.stroke();
  }
  function head(g, t) {
    t_(g, "Arch Linux 2026.12.01", 92, 118, 54, C.text, { fam: "InterDisplay", w: 600, track: -.012 });
    const bad = t > ERR && t < READ, col = bad ? C.red : C.acc; g.beginPath(); g.arc(103, 169, 10, 0, TAU); g.fillStyle = col; g.fill(); fig(g, STATE, t, 126, 182, 38, s => s === "Error" ? C.red : C.text, { ...F, w: 600 });
    fig(g, SAYS, t, 126 + wide(g, "Downloading", 38, 600, "Inter", 0) + 18, 182, 38, C.t2, { ...F, w: 400 });
    fig(g, PCT.map(e => e.map(v => typeof v === "string" ? v.slice(0, -1) : v)), t, 88, 370, 176, bad ? C.text : C.text, { fam: "InterDisplay", w: 600, track: -.02, d: .22, lag: .02 }); const l = PCT.map(e => e.map(v => typeof v === "string" ? v.slice(0, -1) : v)); font(g, 176, 600, "InterDisplay", -.02); const d0 = g.measureText("0").width * 1.02, k3 = io(t, FULL - .12, FULL + .2) * (t < NEXT + 1 ? 1 : 0); t_(g, "%", 88 + d0 * (2 + k3) + 8, 370, 84, C.t2, { fam: "InterDisplay", w: 600 });
    // on the right: how much there is, or what is wrong and the way out
    const x = 548, e = clamp(spring(t - ERR - .05, 2.2, .85)) * (1 - smooth(seg(t, READ, READ + .28)));
    if (e < .99) { fig(g, MB_, t, x, 306, 50, C.text, { ...F, w: 600 }); t_(g, "of 1.3 GB", x, 366, 40, C.t2, { w: 400 }); fig(g, LEFTS, t, x + 290, 306, 50, C.text, { ...F, w: 600 }); }
    if (e > .01) { const y = 218, h = 196, top = y + (h + 30) * (1 - e); clip(g, x - 18, y, 848, h, 0, () => { rr(g, x - 18, top, 848, h, 26, mix(C.card, C.red, .15)); g.save(); g.translate(0, top - y);
      t_(g, "Could not open E:\\.", x + 16, y + 78, 42, C.red, { w: 500 }); t_(g, "Is its drive connected?", x + 16, y + 134, 42, C.red, { w: 500 });
      const p = presses([GO], t), z = 1 - .06 * p; turned(g, x + 656, y + 98, 0, z, z, () => { rr(g, -156, -44, 312, 88, 44, C.acc); icon(g, "file-check", -122, 0, 40, C.onacc, { lw: 2.2 }); t_(g, "Check again", -92, 13, 36, C.onacc, { w: 600 }); }); g.restore(); }); }
  }
  function scene(g, t) { clip(g, X0 + 2, Y0 + 2, CW - 4, 424, 34, () => head(g, t)); }
  film({ title: "A drive stands in the window of BoltTorrent, and pieces come in on it, 65 %. It is pulled out: the window says Could not open E:, is its drive connected, and the outline of every piece stays, with the 65 %. The drive comes back, fits into the outlines, is checked, and only the pieces that lacked are downloaded.",
    w: FW, h: H, dur: D, calm: 4.02, rest: true, tol: .35, mtol: .5, draw(g, t) { ground(g, H, () => {
      shade(g, X0, Y0, CW, CH, 36, "40,43,0", .42, 12, 5, 2.6); rr(g, X0, Y0, CW, CH, 36, C.card); rr(g, X0 + 1, Y0 + 1, CW - 2, CH - 2, 35, null, { line: C.edge, lw: 2 });
      const k = smooth(seg(t, NEXT, NEXT + .7)), show = (q, dy) => { g.save(); g.translate(0, dy); head(g, q); imprint(g, q); drive(g, q); g.restore(); };
      if (t < NEXT) show(t, 0); else clip(g, X0, Y0, CW, CH, 36, () => { if (k < 1) show(NEXT - .01, -900 * k); if (k > 0) show(0, 900 * (1 - k)); });
      ptr(g, t, [[-1, 1296, 130], [GO - .1, 1290, 346, .8, -.12], [6.9, 1296, 130, 1, -.1]], { s: 2.4, press: [GO] });
    }); } });
}
