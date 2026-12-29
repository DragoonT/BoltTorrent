// story
"use strict";
// The window lets go, and what is downloaded stays where it is. The ticks go out down the list, the window draws back to the left, and the bars it had are left on the lemon, on the disk: as long as they were, to the pixel.
// Two ticks later two of them go on from the very edge they stood at: what was here is ink, what comes now is blue.
// It runs in real time: 72 MB/s, 14.4 for each of five files, then 36 for each of two. The sums are counted from FILES.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 five files come in                                                                                                 all five bars grow
//  1.00 the head tick is pressed, the ticks go out one after another, the window draws back from its bars (the move of this film); it still downloads, for nothing is applied yet
//  2.50 Apply: "No files chosen"; the five stop with a thud and stay                                                       3.5 still, the poster
//  4.25 the second file is ticked, 4.75 the fourth, 5.50 Apply: these two go on, blue after the ink, the other three do not move
//  7.92 both are here                                                                                                      still
//  8.50 all of it goes up, and a torrent with five files that come in is next: the beginning                                9.75
{
  const D = 9.75, H = 960, OFF = 1, AP1 = 2.5, T2 = 4.25, T4 = 4.75, AP2 = 5.5, OUT = 8.5, MBS = 72, X0 = 40, Y0 = 36, CW = 1360, NW = 800, HB = 250, RH_ = 132, BX_ = 884, BW_ = 472, TH_ = 84, SHELL = "#c5d214", NEWC = "#2468d8", F = { fam: "Inter", w: 500, track: 0 };
  const FILES = [["01 Flour.mkv", 148, 68.1], ["02 Dough.mkv", 132, 44.9], ["03 Oven.mkv", 160, 92.8], ["04 Crust.mkv", 140, 53.2], ["05 Crumbs.mkv", 156, 46.8]], N = 5, two = i => i === 1 || i === 3, TI = [0, T2, 0, T4, 0];
  const have = (i, t) => { const [, size, kept] = FILES[i]; return t < AP1 ? kept - MBS / 5 * (AP1 - t) : two(i) && t > AP2 ? Math.min(size, kept + MBS / 2 * (t - AP2)) : kept; }, DONE = AP2 + (FILES[1][1] - FILES[1][2]) / (MBS / 2), all = t => FILES.reduce((a, _, i) => a + have(i, t), 0), mb = v => (v < 99.95 ? v.toFixed(1) : Math.round(v)) + " MB";
  const t_ = (g, s, x, y, z, c, o = {}) => txt(g, s, x, y, z, c, { ...F, ...o }), jolt = (t, T, a, f = 26, z = 9) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T));
  // a list of what is said, from the parts where it changes
  const run = (fn, ...spans) => { const l = []; for (const [a, b, dt] of spans) for (let T = a; T < b - .05; T += dt) { const s = fn(T); if (!l.length) l.push([s]); else if (s !== l.at(-1).at(-1)) l.push([T, s]); } return l; };
  const SUM = [...run(t => mb(all(t)), [0, AP1 - .3, .5]), [AP1, mb(all(AP1))], ...run(t => mb(all(t)), [AP2 + .5, DONE - .3, .5]).map((e, k) => k ? e : [AP2 + .5, e[0]]), [DONE, mb(all(DONE))]];
  const HAS = FILES.map((_, i) => { const l = [...run(t => mb(have(i, t)), [0, AP1 - .3, 1]), [AP1, mb(FILES[i][2])]]; return two(i) ? [...l, ...run(t => mb(have(i, t)), [AP2 + .6, DONE - .3, 1]).map((e, k) => k ? e : [AP2 + .6, e[0]]), [DONE, mb(FILES[i][1])]] : l; });
  const go = i => OFF + .06 + .07 * i, pcOf = (i, t) => Math.floor(100 * have(i, t) / FILES[i][1] + 1e-6) + "%", PC = FILES.map((_, i) => { const l = [...run(t => pcOf(i, t), [0, OFF, .5]), [go(i), "skipped"]]; return two(i) ? [...l, [TI[i], pcOf(i, AP1)], ...run(t => pcOf(i, t), [AP2 + .4, DONE - .3, .5]).map((e, k) => k ? e : [AP2 + .4, e[0]]), [DONE, ""]] : l; });
  const box = (g, x, y, on, part, z) => { rr(g, x - 18 * z, y - 18 * z, 36 * z, 36 * z, 9, on > .5 || part ? C.acc : null, { line: on > .5 || part ? C.acc : "#8b8c92", lw: 3 }); if (part) rr(g, x - 9, y - 2, 18, 4, 2, C.onacc); else if (on > .5) { g.save(); g.translate(x, y); g.scale(2.2 * z, 2.2 * z); g.strokeStyle = C.onacc; g.lineWidth = 1.7; g.lineCap = g.lineJoin = "round"; g.beginPath(); g.moveTo(-3.8, .2); g.lineTo(-1.1, 3); g.lineTo(4, -2.8); g.stroke(); g.restore(); } };
  const pop = (t, T) => t < T ? 1 : 1 + jolt(t, T, .22, 22, 11);
  const button_ = (g, r, y, s, w, p, bg, ink) => turned(g, r - w / 2, y, 0, 1 - .07 * p, 1 - .07 * p, () => { rr(g, -w / 2, -34, w, 68, 14, bg); t_(g, s, 0, 12, 34, ink, { al: "center", w: 600 }); });
  // ---- one torrent at the time t
  function scene(g, t) {
    const nar = spring(t - OFF - .2, 1.5, .9), w = lerp(CW, NW, nar), foot = spring(t - OFF - .3, 1.8, .88) - spring(t - AP1 - .1, 1.8, 1) + spring(t - T2 - .12, 1.8, .88) - spring(t - AP2 - .1, 1.8, 1);
    // the disk under the window: the files as far as they are here
    for (let i = 0; i < N; i++) OWN[i](() => {
      const [, size, kept] = FILES[i], y = HB + RH_ * (i + .5), th = lerp(14, TH_, spring(t - OFF - .24 - .05 * i, 1.7, .8)) + jolt(t, AP1 + .03 * i, 9) + (two(i) ? jolt(t, DONE, 9) : 0), f = have(i, t) / size, k = kept / size, live = t < AP1, r = Math.min(14, th / 2);
      rr(g, BX_, y - th / 2, BW_, th, r, SHELL); clip(g, BX_, y - th / 2, BW_, th, r, () => { if (two(i) && t > AP2) { g.fillStyle = mix(NEWC, INK, io(t, DONE + .05, DONE + .3)); g.fillRect(BX_, y - 60, BW_ * f, 120); } g.fillStyle = INK; g.fillRect(BX_, y - 60, BW_ * Math.min(f, k), 120); if (live) { g.fillStyle = NEWC; g.fillRect(BX_ + BW_ * f - 9, y - 60, 9, 120); } });
      if (nar > .5) { const a = io(t, OFF + .5, OFF + .65); g.save(); g.globalAlpha *= a; const put = c => cell(g, HAS[i], t, BX_ + BW_ - 22, y + 13, 36, c, { w: 600, al: "right" }); put(INK); clip(g, BX_, y - 60, BW_ * f, 120, 0, () => put("#ffffff")); g.restore(); }
    });
    if (nar > .5) { icon(g, "hard-drive", BX_ + 24, Y0 + 66, 54, INK); cell(g, SUM, t, BX_ + 66, Y0 + 85, 56, INK, { w: 600 }); t_(g, "on the disk", BX_ + 66, Y0 + 142, 38, INK); }
    // the window
    const hh = 888; shade(g, X0, Y0, w, hh, 36, "40,43,0", .42, 12, 5, 2.6); clip(g, X0, Y0, w, hh, 36, () => {
      g.fillStyle = C.card; g.fillRect(X0, Y0, CW, 900); t_(g, "Bread at home", 84, Y0 + 66, 46, C.text, { fam: "InterDisplay", w: 600 });
      const on = t < AP1 + .08 || t > AP2 + .1, ST = [["Downloading"], [AP1 + .08, "No files chosen"], [AP2 + .1, "Downloading"], [DONE + .1, "Seeding"]], AS = [["↓ 72.0 MB/s"], [AP1 + .08, "choose them on the Files tab"], [AP2 + .1, "↓ 72.0 MB/s"], [DONE + .1, ""]], sw = s => wide(g, s, 32, 600, "Inter", 0), W2 = sw("No files chosen"), W1 = sw("Downloading"), q = io(t, AP1 + .1, AP1 + .35) - io(t, AP2 + .34, AP2 + .6);
      g.beginPath(); g.arc(95, Y0 + 108, 9, 0, TAU); g.fillStyle = on ? C.acc : "#6a6b70"; g.fill(); turn(g, ST, t, 118, Y0 + 119, 32, C.text, { w: 600, track: 0 }); turn(g, AS, t, 118 + lerp(W1, W2, q) + 18, Y0 + 119, 31, C.t2, { w: 400, track: 0 });
      g.fillStyle = C.line; g.fillRect(X0, Y0 + 144, CW, 2);
      const p0 = presses([OFF], t), part = t >= T2; box(g, 102, HB - 34, t < OFF ? 1 : 0, part, (1 - .16 * p0) * pop(t, OFF + .04)); t_(g, "5 files", 138, HB - 22, 32, C.t2);
      for (let i = 0; i < N; i++) OWN[i](() => { const y = HB + RH_ * i, tk = t < go(i) || two(i) && t >= TI[i] ? 1 : 0, lit = 1 - io(t, go(i), go(i) + .2) + (two(i) ? io(t, TI[i], TI[i] + .2) : 0), p = two(i) ? presses([TI[i]], t) : 0, z = (1 - .16 * p) * (two(i) && t > TI[i] ? pop(t, TI[i] + .04) : pop(t, go(i)));
        box(g, 102, y + 48, tk, 0, z); t_(g, FILES[i][0], 138, y + 62, 42, mix(C.t3, C.text, lit), { w: 500 }); t_(g, FILES[i][1] + " MB", 138, y + 102, 30, C.t3, { w: 400 }); cell(g, PC[i], t, 800, y + 78, 36, s => s === "skipped" ? C.t3 : C.text, { al: "right" });
        if (two(i) && t > DONE + .12) { const k = spring(t - DONE - .12, 2.4, .7); turned(g, 782, y + 66, 0, k, k, () => icon(g, "check", 0, 0, 40, C.t2, { lw: 2.6 })); }
        if (i < N - 1) { g.fillStyle = C.line; g.fillRect(138, y + RH_ - 1, CW, 2); }
        if (t < go(i) + .02 || w > BX_ - X0) { const f = have(i, t) / FILES[i][1]; rr(g, BX_, y + RH_ / 2 - 7, BW_, 14, 7, C.track); rr(g, BX_, y + RH_ / 2 - 7, BW_ * f, 14, 7, C.text); } });
      // the line that asks
      if (foot > .01) { const y = Y0 + 888 - 148 * foot; g.fillStyle = C.card; g.fillRect(X0, y, CW, 200); g.fillStyle = C.line; g.fillRect(X0, y, CW, 2); const none = t < T2 - .2; if (none) { t_(g, "Nothing ticked: the torrent", 84, y + 50, 29, C.t2, { w: 400 }); t_(g, "will stop, and its files", 84, y + 88, 29, C.t2, { w: 400 }); t_(g, "stay on the disk", 84, y + 126, 29, C.t2, { w: 400 }); } else { cell(g, [["1 file selected,"], [T4, "2 files selected,"]], t, 84, y + 66, 32, C.t2, { w: 400 }); cell(g, [["132 MB"], [T4, "272 MB"]], t, 84, y + 108, 32, C.t2, { w: 400 }); } button_(g, 654, y + 76, "Discard", 158, 0, C.up, C.text); button_(g, 806, y + 76, "Apply", 134, presses([AP1, AP2], t), C.acc, C.onacc); }
    });
  }
  film({ title: "The Files tab of a torrent in BoltTorrent. The tick over the files is pressed and all five go out; the window draws back, and what is downloaded of each file stays on the disk. After Apply the torrent says No files chosen, and nothing moves. Two files are ticked again, and these two go on from the very place they stood at, while the other three stay as they are.",
    w: FW, h: H, dur: D, calm: 3.6, rest: true, tol: .35, mtol: .5, draw(g, t) { ground(g, H, () => {
      const up = 1000 * into(t, OUT, OUT + .45), from = 1000 * (1 - spring(t - OUT - .22, 1.6, .9)); if (t < OUT + .46) { g.save(); g.translate(0, -up); scene(g, t); g.restore(); }
      if (t > OUT + .2) { g.save(); g.translate(0, from); scene(g, Math.max(-.35, t - D)); g.restore(); }
      ptr(g, t, [[-1, 560, 580], [OFF - .03, 106, HB - 28, .6, .1], [AP1 - .1, 752, Y0 + 826, .9, -.1], [3.3, 560, 580, .7, .1], [T2 - .06, 106, HB + RH_ + 54, .75, .1], [T4 - .06, 106, HB + 3 * RH_ + 54, .4, .1], [AP2 - .1, 752, Y0 + 826, .6, -.1], [6.5, 560, 580, .9, .1]], { s: 2.4, press: [OFF, T2, T4, AP1, AP2] });
    }); } });
}
