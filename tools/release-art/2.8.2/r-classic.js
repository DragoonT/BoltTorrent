// fold
// A line of the page, written by rows.py: change it there.
rowFilm({ title: "Columns to drag in Classic: the first column is pulled wider until the name in it is whole, and the others make room", dur: 24, from: 0, calm: 2, draw(g, t) { const R = o => prow(g, t, o);
  const GO = 8, BACK = 20.5, k = spring(t - GO, 1.3, .84) - spring(t - BACK, 1.7, .95), y = PHONE ? RC + 9.4 : RC, H = PHONE ? 13 : 27, gap = PHONE ? 2 : 4, a = lerp(RB * .3, RB * .62, k), rest = RB - a - gap, n = 3, th = PHONE ? 2 : 3.4, st = H / n;
  R({ n: "Columns to drag in Classic", nS: "Columns to drag", sub: "As wide as the longest name", sign: [[0, "columns-3", C.t2], [GO, "columns-3", C.acc], [BACK, "columns-3", C.t2]], right: [["85.203…"], [GO + .35, PHONE ? "whole name" : "the whole name"], [BACK, "85.203…"]], rc: s => s[0] === "8" ? C.t2 : C.text });
  clip(g, RBX, y - H / 2, a, H, 2, () => { for (let i = 0; i < n; i++) rr(g, RBX, y - H / 2 + st * (i + .5) - th / 2, RB * [.6, .44, .54][i], th, th / 2, C.fill); });
  // the others: the last one goes when there is no room for it
  const W3 = [.4, .33, .27]; let x = RBX + a + gap; const full = (RB * .7 - gap); W3.forEach((f, j) => { const w = full * f - gap, vis = clamp((RBX + RB + .5 - x - w) / (PHONE ? 1.2 : 6) + 1); if (x + w <= RBX + RB + 1 || vis > 0) { g.save(); g.globalAlpha *= vis; for (let i = 0; i < n; i++) rr(g, x, y - H / 2 + st * (i + .5) - th / 2, w * [.9, .6, .75][(i + j) % 3], th, th / 2, C.t3); g.restore(); } x += w + gap; });
  const held = io(t, GO - .3, GO - .1) * (1 - io(t, GO + 1, GO + 1.4)) + io(t, BACK - .3, BACK - .1) * (1 - io(t, BACK + .8, BACK + 1.1)); rr(g, RBX + a + gap / 2 - .9 - .4 * held, y - H / 2 - 1, 1.8 + .8 * held, H + 2, 1, mix(C.track, C.acc, held));
} });
