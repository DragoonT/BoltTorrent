// story
"use strict";
// The same pieces, measured over half a second and over five. Pieces of 4 MB come in bursts and always will; the speed is what stands in the frame, divided by how long the frame is. In 2.9.0 the frame is half a second: three
// pieces, one, none, and the figure jumps. In 2.9.1 its edge is drawn out to five seconds (the move of this film), a dozen pieces stand in it whatever the bursts do, and the figure holds.
// All figures are counted from PIECES: 4 MB each, 30 of them in the 12 seconds of the film. Every second the program looks: SHORT(k) = pieces of the last .5 s * 4 / .5, LONG(k) = pieces of the last 5 s * 4 / 5.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 2.9.0: the pieces fall in at "now" and go left; each second the figure is what the frame holds: 16.0, 0, 24.0, 8.0, 0, 16.0. The peak beside it says 10.2, less than the speed
//  5.40 the frame is drawn out to the left over all that has come, the pieces light up as its edge passes        6.00 10.4 MB/s, the peak 10.4
//  7.0 … 11.0 9.6, 9.6, 10.4, 10.4, 10.4: the columns stand in a row beside the jumping ones                       9.6 the poster
// 11.45 the frame closes to half a second again: 2.9.0, the beginning
{
  const D = 12, FIRST = .02, H = 960, MB = 4, SHORT_ = .5, LONG_ = 5, OUT = 5.4, IN = 11.4, VX = 236, NOWX = 1330, FLOOR = 800, P_ = 62, STEP_ = 67, BLUE = C.down;
  const PIECES = [[.1, 1], [1.15, 1], [1.7, 3], [2.1, 2], [2.75, 1], [3.3, 1], [4.3, 1], [4.7, 2], [5.2, 1], [5.7, 1], [6.8, 3], [7.3, 2], [7.75, 1], [8.3, 1], [8.75, 1], [9.15, 1], [9.75, 2], [10.15, 2], [11.1, 1], [11.75, 2]];
  const count = (a, b) => PIECES.reduce((m, [T, n]) => m + [T - D, T, T + D].filter(q => q > a && q <= b).length * n, 0), old = k => k < 6, held = k => count(k - (old(k) ? SHORT_ : LONG_), k), speed_ = k => held(k) * MB / (old(k) ? SHORT_ : LONG_);
  // the peaks: 2.9.0 took the top of the line of its graph, five-second averages averaged once more; 2.9.1 takes the fastest five seconds, the speed now included
  const SEC = Array.from({ length: D }, (_, k) => MB * count(k, k + 1)), soft = l => l.map((_, i) => [-2, -1, 0, 1, 2].reduce((m, d) => m + l[(i + d + D) % D], 0) / 5), ONCE = soft(SEC), TWICE = soft(ONCE), PEAK0 = Math.max(...TWICE), PEAK1 = Math.max(...ONCE, ...TWICE, ...[6, 7, 8, 9, 10, 11].map(speed_));
  const K = Array.from({ length: D }, (_, k) => k), list = f => [[f(D - 1)], ...K.map(k => [k + FIRST, f(k)])], says = k => speed_(k) ? speed_(k).toFixed(1) : "0";
  const wide_ = t => lerp(SHORT_, LONG_, clamp(spring(t - OUT, 1.15, .86) - spring(t - IN, 1.7, 1), 0, 1.05)), new_ = t => io(t, OUT + .1, OUT + .4) - io(t, IN + .1, IN + .4);
  const say3 = (g, l, t, x, y, s, c, o = {}) => inZ(g, x, y, 3, () => fig(g, l, t, 0, 0, s / 3, c, { fam: "Inter", w: 500, track: -.006, ...o }));
  // the big figure: as many digits as before turn one by one, a longer or a shorter one goes and comes whole, so no digit runs over its neighbour
  function figure_(g, t, x, y) {
    const S = 216, O = { w: 600, track: -.02, d: .3, lag: .03 }, k = t < FIRST ? D - 1 : Math.floor(t - FIRST), now = says(k), was = says((k + D - 1) % D), T = t < FIRST ? -9 : k + FIRST, q = t - T; if (q > .6 || now === was) return odo(g, [[now]], 0, x, y, S, C.text, O); if (now.length === was.length) return odo(g, [[was], [T, now]], t, x, y, S, C.text, O);
    const h = S * .95, a = into(q, 0, .13), b = out(q, .13, .36), put = (s, dy) => odo(g, [[s]], 0, x, y + dy, S, C.text, O), up = +now > +was ? 1 : -1; g.save(); g.beginPath(); g.rect(x - 10, y - S * .82, 560, S * .92); g.clip(); if (a < 1) put(was, -up * h * a); if (b > 0) put(now, up * h * (1 - b)); g.restore();
  }
  // ---- the figure every second: twelve columns, one after the other
  function columns_(g, t) {
    const X = 742, W_ = 1360 - X, B = 404, TOP = 214, p = W_ / D; K.forEach(k => OWN12[k](() => { const go = spring(t - k - .02, 2.6, .78) - spring(t - IN + .05 - .012 * k, 2.6, 1), lit = io(t, k, k + .1) - io(t, IN + .25, IN + .45), h = Math.max(6, TOP * speed_(k) / 24 * go); rr(g, X + k * p + 5, B - h, p - 10, h, 7, mix(C.track, old(k) ? "#85868d" : BLUE, lit)); }));
  }
  const OWN12 = [f => f(), f => f(), f => f(), f => f(), f => f(), f => f(), f => f(), f => f(), f => f(), f => f(), f => f(), f => f()];
  // ---- the pieces and the frame over them
  function pieces(g, t) {
    const L = NOWX - VX * wide_(t); PIECES.forEach(([T, n], i) => { const age = ((t - T) % D + D) % D, x = NOWX - VX * age - P_ / 2; if (x < 40 - P_) return; const inn = clamp((x + P_ / 2 - L) / 14 + .5), hop = t > OUT && t < OUT + .9 ? 26 * Math.sin(Math.PI * clamp((x + P_ / 2 - L) / 300)) * (1 - io(t, OUT + .45, OUT + .9)) : 0; for (let j = 0; j < n; j++) { const fall = 1 - spring(age - .03 * j, 2.5, .72), y = FLOOR - P_ - j * STEP_ - 300 * fall - hop; g.save(); rr(g, x, y, P_, P_, 13, mix("#45474e", BLUE, inn)); txt(g, "4", x + P_ / 2, y + 43, 34, mix("#8f9098", "#10233a", inn), { al: "center", w: 600, fam: "Inter" }); g.restore(); } });
  }
  function frame_(g, t) { const w = VX * wide_(t), beat = Math.exp(-7 * (t - Math.floor(t))), L = NOWX - w; g.save(); g.globalAlpha *= .075; rr(g, L, 520, w, FLOOR + 18 - 520, 22, LEMON); g.restore(); rr(g, L, 520, w, FLOOR + 18 - 520, 22, null, { line: LEMON, lw: 6 + 5 * beat }); }
  const wNum = (g, s) => { font(g, 216, 600, "InterDisplay", -.02); const d = g.measureText("0").width * 1.02; return [...s].reduce((m, ch) => m + (DIG.test(ch) ? d : g.measureText(ch).width), 0); };
  const behind2 = (g, t) => { let v = wNum(g, says(11)); for (let k = 0; k < 12; k++) { const a = wNum(g, says((k + 11) % 12)), b = wNum(g, says(k)); v += (b - a) * io(t, k + (b > a ? -.06 : .14), k + (b > a ? .16 : .4)); } return v; };
  film({ title: "The same pieces of 4 MB measured twice. In 2.9.0 a frame of half a second goes over them, and the speed jumps: 16, 0, 24, 8, 0. In 2.9.1 the frame is drawn out to five seconds, a dozen pieces stand in it, and the speed holds at 9.6 to 10.4 MB/s; the peak beside it is 10.4.",
    w: FW, h: H, dur: D, from: .5, calm: 9.6, rest: true, tol: .3, mtol: .5, draw(g, t) { ground(g, H, () => {
      shade(g, 40, 34, 1360, 892, 38, "40,43,0", .42, 12, 5, 2.6); rr(g, 40, 34, 1360, 892, 38, C.card); const n = new_(t);
      icon(g, "arrow-down", 98, 98, 38, BLUE); txt(g, "Download", 128, 111, 38, C.t2, { fam: "Inter", w: 500 });
      say3(g, [["2.9.0"], [OUT + .1, "2.9.1"], [IN + .1, "2.9.0"]], t, 1360, 111, 38, s => s === "2.9.1" ? C.text : C.t3, { al: "right", w: 600 });
      figure_(g, t, 76, 322); 
      say3(g, list(k => speed_(k) ? "MB/s" : "B/s"), t, 96 + behind2(g, t), 322, 46, C.t2);
      say3(g, [["peak " + PEAK0.toFixed(1) + " MB/s"], [6.02, "peak " + PEAK1.toFixed(1) + " MB/s"], [IN + .3, "peak " + PEAK0.toFixed(1) + " MB/s"]], t, 82, 404, 40, C.t2);
      columns_(g, t); clip(g, 42, 440, 1356, 484, 36, () => { g.fillStyle = C.win; g.fillRect(40, 440, 1360, 486); g.fillStyle = C.line; g.fillRect(40, 440, 1360, 2); clip(g, 40, 442, NOWX - 40 + 60, 470, 0, () => pieces(g, t)); frame_(g, t); });
      const word = k => `${held(k) * MB} MB in ${old(k) ? "0.5 s" : "5 s"}`; const L_ = list(word), i6 = L_.findIndex(e => e[0] === 6 + FIRST); L_.splice(i6, 0, [OUT + .04, ""]); L_[0] = [""]; L_.push([IN + .04, ""]); say3(g, L_, t, NOWX, 884, 42, LEMON, { al: "right", w: 600 }); txt(g, "Pieces of 4 MB", 82, 884, 38, C.t3, { fam: "Inter", w: 500 });
    }); } });
}
