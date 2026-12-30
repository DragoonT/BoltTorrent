// story
"use strict";
// The knob of the speed menu is a thing that pushes. The menu's own line, as wide as the picture: the speed runs in it, and the knob stands at its end. While a torrent of a thousand files is being added to a slow disk, the knob is
// drawn to 1 MB/s. In 2.9.3 it goes through the speed as if it were not there, and all that is over the limit stands behind it, amber, until the last file is on the disk. In 2.9.4 it takes the speed along in front of it.
// Counted: the disk makes 1,000 files in 32 seconds; 7.9 MB/s run, 6.9 of them over the limit. The line is the program's: 1, 2, 5, 10, 20 and no limit stand a sixth of it apart.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 2.9.3: no limit, the files begin                                                                   still
//  1.00 the knob is taken, 1.75 it is at 1 MB/s, and the speed stays                                       half a minute goes by in 2.5 seconds
//  4.25 the thousandth file: only now the speed falls to 1.0
//  4.75 2.9.4: the next thousand files begin, the knob goes back
//  6.50 the knob is taken and pushes the speed before it (the move of this film), 7.25 1 MB/s, 1.0 now     8.25 still, the poster
// 10.25 back to no limit: the beginning                                                                    12
{
  const D = 12, H = 960, X0 = 40, Y0 = 36, CW = 1360, CH = 888, TX_ = 92, TW = 1230, RX = 1348, TY = 312, TH_ = 104, KR = 66, F = { fam: "Inter", w: 500, track: 0 }, A0 = 1, A1 = 1.75, FULL = 4.25, NEW = 4.75, B0 = 6.5, B1 = 7.25, C0 = 10.25, C1 = 11, FAST_ = 1.75;
  const t_ = (g, s, x, y, z, c, o = {}) => txt(g, s, x, y, z, c, { ...F, ...o }), jolt = (t, T, a, f = 26, z = 9) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T));
  const STOPS = [0, 1, 2, 5, 10, 20], at_ = v => { let i = 0; while (i < 4 && v > STOPS[i + 1]) i++; return (i + (v - STOPS[i]) / (STOPS[i + 1] - STOPS[i])) / 6; }, speedAt = p => { const i = Math.min(4, Math.floor(p * 6)); return lerp(STOPS[i], STOPS[i + 1], p * 6 - i); }, RUN = at_(7.9), ONE = at_(1);
  const go = (t, a, b) => smooth(seg(t, a, b)), knob = t => { let p = 1; p = lerp(p, ONE, go(t, A0, A1)); p = lerp(p, 1, go(t, NEW + .1, NEW + .85)); p = lerp(p, ONE, go(t, B0, B1)); return lerp(p, 1, go(t, C0, C1)); };
  // how far the speed reaches: in the old one it falls when the files are all there, in the new one the knob has it
  const reach_ = t => t < FULL ? RUN : t < NEW + .1 ? lerp(RUN, ONE, ei(seg(t, FULL, FULL + .22))) + jolt(t, FULL + .22, .006) : t < B0 ? Math.min(RUN, knob(t)) : t < C0 ? Math.min(RUN, knob(t)) + jolt(t, B1 - .06, -.006) : Math.min(RUN, knob(t));
  const secs = t => t < FAST_ ? t : t < FULL ? lerp(FAST_, 32, seg(t, FAST_, FULL)) : t < NEW + .1 ? 32 * (1 - smooth(seg(t, FULL + .35, NEW + .05))) : t < C0 + .1 ? t - NEW - .1 : (C0 - NEW) * (1 - smooth(seg(t, C0 + .1, C0 + .4))), made = t => Math.min(1000, Math.floor(1000 * secs(t) / 32 + 1e-6));
  const step = (fn, ...sp) => { const l = [[fn(sp[0][0])]]; for (const [a, b, dt] of sp) for (let T = a; T <= b + 1e-6; T += dt) { const s = fn(T); if (s !== l.at(-1).at(-1)) l.push([T, s]); } return l; };
  const NOWS = step(t => reach_(t) <= ONE + .008 ? "1.0" : speedAt(clamp(reach_(t))).toFixed(1), [0, FULL - .1, .5], [FULL, FULL + .3, .05], [NEW + .1, NEW + .9, .0667], [B0, B1 + .05, .0667], [C0, C1, .0667]);
  const SAID = step(t => { const p = knob(t), i = Math.round(p * 6); return i > 5 ? "No limit" : STOPS[Math.max(1, i)] + " MB/s"; }, [0, D - .1, .05]), CLOCK = t => { const s = Math.floor(secs(t) + 1e-6); return "0:" + String(s).padStart(2, "0"); };
  // what runs in the line: slower while there is a limit, and pressed together by the knob that pushes it. Two whole rounds in the length of the film
  const ROUND = 1320, FLOW = 2 * ROUND / (D - .8 * 4.1), phase = t => FLOW * (t - .8 * (clamp(t - 4.4, 0, .85) + clamp(t - B1, 0, 3.25))), pressed = t => t < B0 || t > B1 + .8 ? 1 : lerp(clamp(reach_(t)) / RUN, 1, smooth(seg(t, B1 + .05, B1 + .8)));
  function line_(g, t) {
    const k = knob(t), f = clamp(reach_(t)), kx = TX_ + TW * k, fx = TX_ + TW * f, y = TY - TH_ / 2, over = k < f - .004;
    clip(g, TX_, y, TW, TH_, 20, () => {
      g.fillStyle = mix(C.card, C.text, .11); g.fillRect(TX_, y, TW, TH_); const run = (a, b, c, c2) => clip(g, a, y, Math.max(0, b - a), TH_, 0, () => { g.fillStyle = c; g.fillRect(a, y, b - a, TH_); for (let i = 0; i < 12; i++) { const q = pressed(t), x = TX_ + (-60 + ((i * 110 + (i % 3) * 23 + phase(t)) % ROUND)) * q; if (x < b) rr(g, x, y + 16 + (i * 37) % 68, 56 * q, 8, 4, c2); } });
      run(TX_, over ? kx : fx, "#a9abb3", "#cfd0d6"); if (over) run(kx, fx, C.amber, "#ffd999");
      g.fillStyle = C.card; for (let i = 1; i < 6; i++) g.fillRect(TX_ + TW * i / 6 - 3, y, 6, TH_);
    });
    ["1", "2", "5", "10", "20"].forEach((s, i) => t_(g, s, TX_ + TW * (i + 1) / 6, TY + 118, 40, i === 0 && k < .25 ? C.text : C.t3, { al: "center" })); t_(g, "∞", TX_ + TW, TY + 118, 46, k > .97 ? C.text : C.t3, { al: "center" });
    const h = Math.max(...[[A0, A1], [NEW + .1, NEW + .85], [B0, B1], [C0, C1]].map(([a, b]) => io(t, a - .09, a) * (1 - io(t, b + .05, b + .25)))), r = KR * (1 - .09 * h), lim = 1 - go(k, .9, .99); g.save(); g.shadowColor = "rgba(0,0,0,.5)"; g.shadowBlur = 22; g.shadowOffsetY = 8; rr(g, kx - r, TY - r, 2 * r, 2 * r, r, mix("#f4f4f5", C.amber, lim)); g.restore();
  }
  function window_(g, t) {
    shade(g, X0, Y0, CW, CH, 36, "40,43,0", .42, 12, 5, 2.6); clip(g, X0, Y0, CW, CH, 36, () => {
      g.fillStyle = C.card; g.fillRect(X0, Y0, CW, CH); g.fillStyle = C.win; g.fillRect(X0, Y0, CW, 92); g.fillStyle = C.line; g.fillRect(X0, Y0 + 91, CW, 2); brandName(g, 92, 64, 270); fig(g, [["2.9.3"], [NEW - .1, "2.9.4"], [C1 + .1, "2.9.3"]], t, 386, 98, 42, C.text, { ...F, w: 600 });
      icon(g, "arrow-down", 112, 192, 46, C.t2, { lw: 2.2 }); t_(g, "Download", 150, 209, 50, C.text, { w: 600 }); { const s = saysAt(SAID, t)[0]; t_(g, s, RX, 209, 50, s === "No limit" ? C.text : C.amber, { w: 600, al: "right" }); }
      line_(g, t);
      const over = t > A1 && t < FULL + .1, y = 520, x = TX_, w = t_(g, "now", x, y, 46, over ? C.amber : C.t2) || wide(g, "now ", 46, 500, "Inter", 0) + 4; t_(g, saysAt(NOWS, t)[0], x + w, y, 46, over ? C.amber : C.text, { w: 600 }); const nw = wide(g, saysAt(NOWS, t)[0], 46, 600, "Inter", 0); t_(g, "MB/s", x + w + nw + 12, y, 46, over ? C.amber : C.t2);
      { const a = x + w + nw + 12 + wide(g, "MB/s", 46, 500, "Inter", 0), k = out(t, A1 + .05, A1 + .4) * (1 - io(t, FULL, FULL + .24)); if (k > .01) clip(g, a, y - 50, 650 * k, 70, 0, () => t_(g, ", 6.9 MB/s of it over the limit", a, y, 46, C.amber)); }
      // the files on their way to the disk: 50 in a row, 20 rows
      g.fillStyle = C.line; g.fillRect(X0, 562, CW, 2); icon(g, "hard-drive", 114, 614, 46, C.t2); t_(g, "Adding 1,000 files", 152, 630, 44, C.text, { w: 600 }); num(g, CLOCK(t), RX, 630, 44, C.text, { ...F, al: "right", w: 600 });
      const PXX = (RX - TX_ + 5) / 50, PYY = 11.6, y0 = 660, all = c => { g.beginPath(); for (let j = 0; j < 20; j++) for (let i = 0; i < 50; i++) g.rect(TX_ + i * PXX, y0 + j * PYY, PXX - 5, PYY - 4); g.fillStyle = c; g.fill(); }; all(mix(C.card, C.text, .12));
      const n = made(t), rows = Math.floor(n / 50); if (n > 0) { clip(g, TX_, y0, RX - TX_, rows * PYY, 0, () => all(LEMON)); clip(g, TX_, y0 + rows * PYY, (n % 50) * PXX, PYY, 0, () => all(LEMON)); }
    }); rr(g, X0 + 1, Y0 + 1, CW - 2, CH - 2, 35, null, { line: C.edge, lw: 2 });
  }
  const on = t => [TX_ + TW * knob(t) + 14, TY + 18];
  film({ title: "The download limit in BoltTorrent's speed menu, while 1,000 files are being added to a slow disk. In 2.9.3 the knob is drawn to 1 MB/s, and the speed stays at 7.9 MB/s for half a minute, until the last file is there. In 2.9.4 the same knob pushes the speed back before it, and it is 1.0 MB/s at once.",
    w: FW, h: H, dur: D, calm: 8.25, rest: true, tol: .4, mtol: .6, draw(g, t) { ground(g, H, () => {
      window_(g, t); ptr(g, t, null, { s: 2.4, at: on, press: [[A0, A1], [NEW + .1, NEW + .85], [B0, B1], [C0, C1]] });
    }); } });
}
