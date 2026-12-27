// story
"use strict";
// The limit is a line across the picture, and what comes is water: as wide as the picture is 17 MB in a second, and 1 MB is one seventeenth of it. In 2.9.1 the line is only drawn: all of it falls through at once, 17 MB in one
// second. In 2.9.2 the line has a body. The same water stands on it, one seventeenth goes through, a straight thread into the window, and what the others send gets as thin as that thread.
// Counted: AMOUNT is what came in each of the 12 seconds, the speed is the average of the last five, as in the program: 4.2, 4.0, 3.8, 3.6, 3.4 | 0.2, 0.4, 0.6, 0.8, 1.0, 1.0, 1.0. The water is 1440 wide, the thread 1440 / 17 = 84.7.
// Beats (seconds of the film; the file begins at 10.25; cause -> answer -> settle):
//  0.00 2.9.1: the line loses its body, and the water that stood on it falls, as wide as the picture (the move of this film)    0.40 17 MB in one second, 1.02 4.2 MB/s at a limit of 1
//  1.65 it is gone: lemon, the line, the figure                                                                             still, one reads
//  4.62 2.9.2: the line gets its body and a gap of one seventeenth; the water comes again (4.72) and hits it (5.00): it gives and holds
//  5.05 one thread goes down into the window; above, the surface comes to rest, the others send only a thread too (6.0)
//  6.02 … 10.02 0.2, 0.4, 0.6, 0.8, 1.0 MB/s, and there it stands                                                         10.9 the poster        12.0
{
  const D = 12, H = 960, LY = 372, PT = 96, OLD = 0, NEW = 4.62, COME = 4.72, HIT = 5, ONE = FW / 17, GX = 1130, IX = 560, G_ = 830, BLUE = "#6cb2ff", DEEP = "#4c97ec", PALE = "#9accff";
  const AMOUNT = [17, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1], AVG = AMOUNT.map((_, k) => [0, 1, 2, 3, 4].reduce((m, d) => m + AMOUNT[(k - d + D) % D], 0) / 5), SEEN = AVG.map(v => v.toFixed(1)), FIRST = .02;
  // second k is over at k + 1: its figure stands from then on
  const list = f => [[f(D - 2)], [FIRST, f(D - 1)], ...AVG.slice(0, D - 1).map((_, k) => [k + 1 + FIRST, f(k)])];
  const body = t => t < OLD + .2 ? 1 - io(t, 0, .1) : t < NEW ? 0 : clamp(spring(t - NEW, 2.6, .7), 0, 1.15), give_ = t => t < HIT ? 0 : 22 * Math.exp(-5.5 * (t - HIT)) * Math.sin(19 * (t - HIT));
  // ---- edges of the water: a strip with waves, wider than the picture, drawn once and only moved. a: how high they are
  const wave = (seed, n, a) => { const p = [], w = FW * 2 / n; for (let i = 0; i <= n; i++) p.push([i * w, a * (hash(seed + i % (n / 2)) - .5)]); return p; };
  const strip = (g, l, c, depth) => { g.beginPath(); g.moveTo(l[0][0], l[0][1]); for (let i = 1; i < l.length; i++) { const [x0, y0] = l[i - 1], [x1, y1] = l[i], m = (x0 + x1) / 2; g.bezierCurveTo(m, y0, m, y1, x1, y1); } g.lineTo(FW * 2, depth); g.lineTo(0, depth); g.closePath(); g.fillStyle = c; g.fill(); };
  const TOPA = wave(3, 12, 46), TOPB = wave(41, 10, 58), FRONT = wave(17, 20, 190), FRONTB = wave(71, 16, 230);
  const surface = (g, y, a, t) => { const run = v => -((t * v) % FW + FW) % FW; g.save(); g.translate(run(FW / 6), y - 16 * a); g.scale(1, a); strip(g, TOPB, DEEP, 70 / a); g.restore(); g.save(); g.translate(run(-FW / 4), y); g.scale(1, a); strip(g, TOPA, BLUE, 70 / a); g.restore(); };
  const front = (g, y, k = 1) => { if (k < .02) return; g.save(); g.translate(-300, y - 60 + 26 * k); g.scale(1, -k); strip(g, FRONTB, DEEP, 240); g.restore(); g.save(); g.translate(-90, y - 60 - 30 * k); g.scale(1, -k); strip(g, FRONT, BLUE, 200); g.restore(); };
  // marks that run down in the thread, so one sees it flow
  const flow = (g, x, y0, y1, t, v) => { for (let i = 0; i < 4; i++) { const gap = 210, y = y0 - 90 + ((t * v + i * gap * .5) % (gap * 2)) , X = x + [.2, .62, .42, .8][i] * ONE; rr(g, X, y, 7, 74, 3.5, i % 2 ? PALE : DEEP); } };
  const thread = (g, x, y0, y1, t, v) => { if (y1 <= y0) return; clip(g, x, y0, ONE, y1 - y0, 0, () => { g.fillStyle = BLUE; g.fillRect(x, y0, ONE, y1 - y0); flow(g, x, y0, y1, t, v); }); };
  function water(g, t) {
    const dy = give_(t), floor = LY + dy;
    if (t < 1.9) {   // 2.9.1: all of it falls. Its lower edge is quicker than the upper one
      const lo = LY + G_ * 1.15 * t * t, hi = PT + 700 * t * t; if (hi > H + 80) return; if (t < .8) thread(g, GX, LY - 10, 600, t, 700); thread(g, IX, -20 + 1400 * t * t, hi + 20, t, 700);
      const k = io(t, 0, .34); front(g, lo + 60, k); g.fillStyle = BLUE; g.fillRect(0, hi + 40, FW, Math.max(0, lo - 130 * k - hi - 40)); surface(g, hi, .35 + 1.3 * io(t, 0, .5), t); return;
    }
    if (t < COME) return; const fall = into(t, COME, HIT), lvl = lerp(-120, PT, spring(t - HIT - .28, 1.05, .62)), amp = .35 + 1.7 * Math.exp(-1.25 * Math.max(0, t - HIT - .3));
    if (t > HIT + .04) thread(g, GX, LY - 30, Math.min(600, LY + 1500 * Math.pow(t - HIT - .04, 1.6)), t, 700); if (t > HIT + .5) thread(g, IX, -20, lvl + 30, t, 700);
    clip(g, 0, 0, FW, floor, 0, () => { if (t < HIT) { front(g, lerp(-200, floor + 160, fall)); g.fillStyle = BLUE; g.fillRect(0, -20, FW, Math.max(0, lerp(-200, floor + 160, fall) - 170)); } else { surface(g, lvl, amp, t); g.fillStyle = BLUE; g.fillRect(0, lvl + 40, FW, Math.max(0, floor - lvl - 40)); } });
  }
  // the last drops hang under the line and let go
  const DROPS = [[1.75, 780, 1], [2.5, 1236, .8], [3.3, 930, .9]], drops = (g, t) => DROPS.forEach(([T, x, z]) => { const q = t - T; if (q < -.45 || q > .9) return; const k = io(q, -.45, 0), y = LY + 14 * k + (q > 0 ? 1100 * q * q : 0), r = 13 * z * k; if (r < .5 || y > 640) return; g.beginPath(); g.ellipse(x, y, r, r * 1.25, 0, 0, TAU); g.fillStyle = BLUE; g.fill(); });
  function line_(g, t) {
    const k = body(t), h = lerp(7, 26, k), y = LY + give_(t), gap = ONE * clamp(k); rr(g, -40, y - h / 2, GX + 40 - (gap ? 0 : -1), h, 0, INK); rr(g, GX + gap - (gap ? 0 : 1), y - h / 2, FW - GX, h, 0, INK);
    turned(g, 60, y, 0, 1, 1, () => { rr(g, 0, -40, 372, 80, 20, INK); icon(g, "fill/gauge", 46, 0, 46, C.amber); say(g, "limit 1 MB/s", 82, 15.5, 44, C.amber, { w: 600 }); });
  }
  // ---- the window: its title, the speed and the seconds
  const Z_ = 3, WX = 60, WY = 548, WP = 1320 / Z_, HP = 366 / Z_, BASE = HP - 13, K_ = 14.4, OWN12 = Array.from({ length: D }, () => null);
  function window_(g, t) {
    inZ(g, WX, WY, Z_, () => { shade(g, 0, 0, WP, HP, 15, "40,43,0", .42, 12, 5, Z_); rr(g, 0, 0, WP, HP, 15, C.card); clip(g, 0, 0, WP, HP, 15, () => {
      g.fillStyle = C.win; g.fillRect(0, 0, WP, 38); g.fillStyle = C.line; g.fillRect(0, 37.5, WP, 1); brandName(g, 16, 11.5, 104); fig(g, [["2.9.2"], [.02, "2.9.1"], [NEW, "2.9.2"]], t, 129, 24, 14, C.t2, { w: 600 });
      rr(g, WP - 188, 6, 92, 26, 7, mix(C.win, C.amber, .16)); icon(g, "fill/gauge", WP - 174, 19, 15, C.amber); say(g, "↓ 1 MB/s", WP - 162, 23.6, 13, C.amber, { w: 600 }); [["minus", 72, 14], ["square", 46, 11.5], ["close", 20, 14.5]].forEach(([s, x, z]) => icon(g, s, WP - x, 19, z, C.t2, { lw: 1.9 }));
      say(g, "Download", 16, 55.5, 13, C.text, { w: 600 }); odo(g, list(k => SEEN[k]), t, 15, BASE, 50, C.text, { track: -.012, d: .32, lag: .03 }); say(g, "MB/s", 96, BASE, 15, C.t2);
      const X = 168, p = (WP - 16 - X) / D; for (let k = 0; k < D; k++) { const T = k + 1 + FIRST, q = k === D - 1 && t < 1 ? t - FIRST + 0 : t - T, was = AVG[k], up = k === D - 1 ? 1 : t < T ? 0 : spring(t - T, 2.4, .8), old = 1 - io(t, .05 + .02 * k, .35 + .02 * k), v = K_ * was * (k === D - 1 ? (t < FIRST ? 1 : 1 - io(t, .3, .6)) : Math.max(up, 0)), h = t < 1 && k < D - 1 ? K_ * was * old : v, lim = Math.min(h, K_), x = X + k * p; rr(g, x, BASE - 66, p - 5, 66, 2.5, "#2a2b30"); if (h > .3) rr(g, x, BASE - h, p - 5, h, 2.5, was > 1.001 ? C.amber : C.down); if (was > 1.001 && h > K_) rr(g, x, BASE - lim, p - 5, lim, 2.5, C.down); }
      g.fillStyle = C.text; g.fillRect(X - 4, BASE - K_ - .7, WP - 12 - X + 4, 1.4);
    }); rr(g, .5, .5, WP - 1, HP - 1, 14.5, null, { line: C.line2, lw: 1 }); });
  }
  film({ title: "A download limit of 1 MB/s is a line across the picture, and what comes is water. In 2.9.1 the water falls through the line, as wide as the picture: 17 MB in one second, and the speed says 4.2 MB/s. In 2.9.2 the same water stands on the line, one thread of it goes through, and the speed holds at 1.0 MB/s.",
    w: FW, h: H, dur: D, from: 10.25, calm: 10.9, rest: true, tol: .4, mtol: .6, draw(g, t) { ground(g, H, () => {
      water(g, t); drops(g, t); line_(g, t);
      inZ(g, 60, 496, 4, () => fig(g, [["1 MB in one second"], [.4, "17 MB in one second"], [NEW - .1, ""], [6.02, "1 MB in one second"]], t, 0, 0, 15.5, INK, { fam: "InterDisplay", w: 600, track: -.02, d: .3 }));
      inZ(g, 60, 296, 4, () => fig(g, [["The rest waits"], [.02, ""], [7, "The rest waits"]], t, 0, 0, 15.5, INK, { fam: "InterDisplay", w: 600, track: -.02 }));
      window_(g, t);
    }); } });
}
