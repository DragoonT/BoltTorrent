// story
"use strict";
// The slider is a blade over the speed graph. The knob is dragged down the user's own speeds, and what lies over the limit turns amber at once on the slider and on every column of the graph; let go, and all
// of it is cut off and falls behind the menu. One press on "No limit" lets the speed grow again. Beats (seconds of the film; cause -> answer -> settle):
//  0.00 the downloads run at 8.2 MB/s, no limit, the hand goes to the knob
//  1.00 taken · 1.25 20 · 1.50 10 · 1.75 5: now it costs something, amber · 2.00 2 · 2.25 1 MB/s, too much · 2.75 back to 2 MB/s                      2.9 still: 6.2 of 8.2 are amber
//  3.25 let go, the move of this film: the amber is cut off all along the graph and falls behind the menu (3.75), the speed turns to 2.0; "No limit" stands there to go back      4.0 still
//  6.25 "No limit" is pressed: the knob runs to its end, the columns grow again, 8.2 by 7.1                                                            9.0 the graph is full again, still
// 10.00
{
  const D = 10, H = 960, PXX = 40, PY0 = 26, PW_ = 1360, PHH = 908, Z_ = 3.7, MW = 342, MX = (FW - MW * Z_) / 2, MY = 450, TAKE = 1, LET = 3.25, UNDO = 6.25;
  const CL = 440, CR = 1318, PITCH = 48.8, RATE = 6, VX = PITCH * RATE, BASE = MY + 6, MB = 43.5, N = D * RATE, BARW = 38, NOW = 8.2, LIM = 2;
  // ---- the scale of the slider: the notches lie at equal distances, "no limit" is the last one
  const STEPS_ = [0, 1, 2, 5, 10, 20], place = mb => { for (let i = 1; i < 6; i++) if (mb <= STEPS_[i]) return (i - 1 + (mb - STEPS_[i - 1]) / (STEPS_[i] - STEPS_[i - 1])) / 6; return 1; }, speedAt = p => { const q = p * 6, i = Math.min(4, Math.floor(q)); return q >= 5 ? 20 + (q - 5) * 80 : lerp(STEPS_[i], STEPS_[i + 1], q - i); };
  const TICKS = [[1.25, 5], [1.5, 4], [1.75, 3], [2, 2], [2.25, 1], [2.75, 2]], knob = t => clamp(chase([[0, 1], ...TICKS.map(([T, n]) => [T, n / 6, 4.2, .82]), [UNDO, 1, 1.9, .8]], t), 0, 1.004), limit = t => speedAt(Math.min(1, knob(t)));
  // ---- how fast it is when a column is born
  const wave = i => .34 * Math.sin(i * .9) + .3 * Math.sin(i * 2.3 + 1) - .12, born = j => { const i = ((j % N) + N) % N, T = i / RATE, q = i - 38; if (T >= LET && T < UNDO + .08) return LIM - .1 * hash(i); if (T >= UNDO + .08 && q < 5) return [2.9, 4.8, 6.4, 7.5, 8][Math.max(0, q)]; return NOW + wave(i * TAU / N * 9); }, V_ = Array.from({ length: N + 21 }, (_, k) => born(k - 20));
  const X = (j, t) => CR + j * PITCH - VX * t, tops = [...V_.keys()].filter(k => X(k - 20, LET) > CL - PITCH && X(k - 20, LET) < CR), early = [...V_.keys()].filter(k => X(k - 20, 1.6) > CL - PITCH && X(k - 20, LET) < CR);
  const column = (g, x, h, c, y = BASE) => rr(g, x, y - h, BARW, h + 6, 5, c);
  function graph(g, t) {
    clip(g, CL, PY0, CR - CL, MY + 60 - PY0, 0, () => {
      const top = 62, hh = BASE - top; g.save(); g.lineWidth = hh; g.strokeStyle = "#26272b"; g.setLineDash([BARW, PITCH - BARW]); g.lineDashOffset = VX * t; g.beginPath(); g.moveTo(CR - 20 * PITCH, top + hh / 2); g.lineTo(CR + PITCH, top + hh / 2); g.stroke(); g.restore();
      const cut = t >= LET; V_.forEach((v, k) => { const j = k - 20, was = j / RATE < LET; column(g, X(j, t), MB * (cut && was ? Math.min(v, LIM) : v), C.bar); });
      // under the hand: whatever is over the limit
      const y = BASE - MB * limit(t); if (t > TAKE && !cut && limit(t) < 8.9) { g.save(); g.beginPath(); g.rect(CL, PY0, CR - CL, y - PY0); g.clip(); early.forEach(k => column(g, X(k - 20, t), MB * V_[k], C.amber)); g.restore(); }
    });
    // cut off: the newest first
    if (t >= LET && t < LET + 1) tops.forEach(k => { const j = k - 20, x = X(j, t), q = t - LET - .011 * (CR - X(j, LET)) / PITCH, h = MB * (V_[k] - LIM), fall = q <= 0 ? 0 : -210 * q + 2500 * q * q, y = BASE - MB * LIM - h + fall; if (y > MY + 20 || x < CL - 60) return; g.save(); g.translate(x + BARW / 2, y + h / 2); g.rotate(q <= 0 ? 0 : (hash(k * 3.1) - .5) * 1.5 * q); rr(g, -BARW / 2, -h / 2, BARW, h, 5, C.amber); g.restore(); });
  }
  // ---- the menu, in the program's pixels
  const LINE_ = 312, SX = 14, R3 = "#404147", R3P = mix("#26272c", R3, .5), nameOf = n => n === 6 ? "No limit" : STEPS_[n] + " MB/s", LIMITS = [["No limit"], ...TICKS.map(([T, n]) => [T + .02, nameOf(n)]), [UNDO + .05, "No limit"]];
  const slow = { d: .16, lag: .02 }, LIVE = [["8.2"], [LET + .1, "4.1"], [LET + .42, "2.0"], [UNDO + .2, "4.8"], [UNDO + .5, "7.4"], [UNDO + .82, "8.2"]], liveAt = t => t < LET ? NOW : t < UNDO ? chase([[0, NOW], [LET, LIM, 2.2, 1]], t) : chase([[0, LIM], [UNDO + .1, NOW, 1.1, 1]], t);
  function track(g, a, z, c, y) { for (let i = 0; i < 6; i++) { const l = Math.max(a, i / 6), r = Math.min(z, (i + 1) / 6); if (r - l < .002) continue; const x0 = SX + LINE_ * l + (l === i / 6 && i ? 1 : 0), x1 = SX + LINE_ * r - (r === (i + 1) / 6 && i < 5 ? 1 : 0); rr(g, x0, y - 3, x1 - x0, 6, 1.5, c); } }
  function menu(g, t) {
    const k = knob(t), live = place(liveAt(t)), took = io(t, 1.76, 1.9) - io(t, LET, LET + .14), free = t < TICKS[0][0] || t >= UNDO, h = 122, down = presses([[TAKE, LET]], t), jump = 1.6 * jolt_(t, LET + .3);
    inZ(g, MX, MY + jump * Z_, Z_, () => {
      shade(g, 0, 0, MW, h, 9, "0,0,0", .55, 16, 5, Z_); rr(g, 0, 0, MW, h, 9, "#26272c"); rr(g, .5, .5, MW - 1, h - 1, 8.5, null, { line: C.line2, lw: 1 });
      icon(g, "arrow-down", SX + 8, 25, 16, C.t2, { lw: 2 }); say(g, "Download", SX + 26, 29.8, 13.5, C.text); fig(g, LIMITS, t, SX + LINE_, 29.8, 13.5, s => s === "No limit" ? C.text : C.amber, { al: "right", w: 600, ...slow });
      const y = 56; track(g, 0, k, R3, y); track(g, k, 1, R3P, y); track(g, 0, Math.min(live, k), "#b9bac0", y); if (live > k + .002) track(g, k, live, C.amber, y);
      const r = 10 + 1.2 * down, x = SX + LINE_ * k, face_ = mix(C.text, C.amber, free ? 1 - io(t, UNDO, UNDO + .14) - (t < UNDO ? 1 : 0) : io(t, TICKS[0][0], TICKS[0][0] + .1)); rr(g, x - r, y - r, 2 * r, 2 * r, r, "#26272c"); rr(g, x - r + 2.6, y - r + 2.6, 2 * r - 5.2, 2 * r - 5.2, r - 2.6, face_);
      let at = 6; for (const [T, n] of [...TICKS, [UNDO, 6]]) if (t >= T) at = n; for (let i = 1; i <= 6; i++) { const s = i === 6 ? "∞" : STEPS_[i] + " MB/s"; say(g, s, i === 6 ? SX + LINE_ : SX + LINE_ * i / 6, 80.5, i === 6 ? 13.5 : 11.2, at === i ? C.text : C.t3, { al: i === 6 ? "right" : "center", w: at === i ? 600 : 500 }); }
      // what is said under it: how fast it is now, and what of that the limit would take
      const by = 106, c = mix(C.t2, C.amber, took), n1 = wd(g, "now ", 12.2), n2 = LIVE.map(l => l); say(g, "now", SX, by, 12.2, c); odo(g, n2, t, SX + n1 + .4, by, 12.2, c, { w: 500, fam: "Inter", track: -.004, d: .22 }); const x1 = SX + n1 + wd(g, "8.2 ", 12.2) + 1; say(g, "MB/s", x1, by, 12.2, c);
      const m = t < LET ? out(t, 1.78, 1.98) : 1 - io(t, LET, LET + .16); if (m > .01) { const x2 = x1 + wd(g, "MB/s", 12.2); g.save(); g.beginPath(); g.rect(x2, by - 13, 230 * m, 18); g.clip(); say(g, ", ", x2, by, 12.2, C.amber); const x3 = x2 + wd(g, ", ", 12.2) + 1; odo(g, [["3.2"], [2.02, "6.2"], [2.27, "7.2"], [2.77, "6.2"]], t, x3, by, 12.2, C.amber, { w: 500, fam: "Inter", track: -.004, d: .16, lag: .02 }); say(g, "MB/s of it over the limit", x3 + wd(g, "6.2 ", 12.2) + 1, by, 12.2, C.amber); g.restore(); }
      const b = spring(t - LET - .12, 2.4, .8) * (1 - io(t, UNDO + .06, UNDO + .2)), p = presses([UNDO], t); if (b > .02) turned(g, SX + LINE_ - 32, by - 4.4, 0, b * (1 - .07 * p), b * (1 - .07 * p), () => { const near = io(t, UNDO - .5, UNDO - .3); rr(g, -40, -11.5, 80, 23, 6, mix("#26272c", "#3a3b42", near)); icon(g, "undo-2", -24, 0, 12.5, mix(C.t2, C.text, near), { lw: 2 }); say(g, "No limit", -13, 4.4, 12.2, mix(C.t2, C.text, near)); });
    });
  }
  const jolt_ = (t, T) => t < T ? 0 : Math.exp(-9 * (t - T)) * Math.sin(26 * (t - T));
  const KY = MY + 56 * Z_, HOME = [1246, MY + 105 * Z_], kx = p => MX + Z_ * (SX + LINE_ * p), lead = t => chase([[0, 1], ...TICKS.map(([T, n]) => [T - .1, n / 6, 1.9, .95])], t);
  const hand_ = t => { if (t < TAKE) return path2([[0, ...HOME], [TAKE - .12, kx(1) + 9, KY - 6 + 5 * Math.sin((TAKE) * 2.4), .62, -.12]], t); if (t < LET + .12) { return [kx(lead(t)) + 9, KY - 6 + 5 * Math.sin(t * 2.4)]; } const s = [kx(lead(LET + .12)) + 9, KY - 6 + 5 * Math.sin((LET + .12) * 2.4)]; return path2([[0, ...s], [LET + 1.1, s[0] + 150, KY + 116, .8, -.1], [UNDO - .3, ...HOME, .95, -.03]], t); };
  film({ title: "The speed menu of BoltTorrent over the speed graph. The download runs at 8.2 MB/s. The knob of the slider is dragged from no limit down to 2 MB/s, and what lies over the limit turns amber on the slider and on the graph. Let go, the amber is cut off and falls, and the speed is 2.0 MB/s. One press on No limit, and the speed grows again.",
    w: FW, h: H, dur: D, calm: 3.1, rest: true, tol: .3, mtol: .5, draw(g, t) { ground(g, H, () => {
      shade(g, PXX, PY0, PW_, PHH, 34, "40,43,0", .42, 12, 5, 2.6); rr(g, PXX, PY0, PW_, PHH, 34, C.win); graph(g, t);
      say(g, "Download", 88, 100, 42, C.text, { w: 600 }); odo(g, LIVE, t, 82, 262, 168, C.text, { w: 600, d: .3 }); say(g, "MB/s", 90, 330, 46, C.t2); menu(g, t);
      ptr(g, t, [], { s: 2.7, at: hand_, press: [[TAKE, LET], UNDO] });
    }); } });
}
