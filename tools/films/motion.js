// The second set of parts: our own pointer, numbers whose digits turn one by one, a hand that reaches like a hand.
"use strict";
// ---- the pointer: one whole slanted form with large radii after the owner's own MyCursor, a soft body of thick lemon with a white back, in fake 3D. It is alive -----------------
// One half of it, upright: the tip at 0,0, its length runs down y. Ends of the curves and their handles in turn: the round tip, the long side, the foot, the notch.
const PTR = { half: [[0, 0], [2, .05], [2.75, 2.1], [6.1, 13.4], [10.2, 24.2], [11.7, 28.6], [8.5, 29.4], [7, 29.8], [5.5, 28.8], [2.1, 26.1], [0, 26.1]], long: 29, slant: -30 * Math.PI / 180, deep: 5, rest: .2,
  top: ["#ffffff", "#d3d7bd"], under: ["#d8e619", "#a3ae0f"], side: ["#8d970a", "#c9d712", "#f1fa62"], line: INK, wire: 1.15 };
// the place of a hand: [[arrive, x, y, seconds of travel, bow], …]: quick to start, long to settle, on an arc
const reach = x => { x = clamp(x); return smooth(1 - Math.pow(1 - x, 1.5)); };
function path2(steps, t) { let [, x, y] = steps[0]; for (let i = 1; i < steps.length; i++) { const [T, nx, ny, d = .75, bow = .1] = steps[i], k = reach((t - T + d) / d); if (k <= 0) break; const dx = nx - x, dy = ny - y, b = Math.sin(Math.PI * k) * bow; x += dx * k - dy * b; y += dy * k + dx * b; } return [x, y]; }
const presses = (list, t) => list.reduce((m, T) => Array.isArray(T) ? Math.max(m, io(t, T[0] - .09, T[0]) * (1 - io(t, T[1], T[1] + .22))) : Math.max(m, io(t, T - .09, T) * (1 - io(t, T + .07, T + .3))), 0);
// One pose. a: turned by (0 is the usual slant); bend: how far the tail is turned further than the nose; r, twist: rolled round its length, the tail that much further; fold: the wings, up; long, wide: stretched;
// thick: 1 usual; h: its height over the window
function ptrPose(g, s, { a = 0, bend = 0, r = 0, twist = 0, fold = PTR.rest, long = 1, wide = 1, thick = 1, h = 1, c = PTR } = {}) {
  const D = c.deep * thick, A = c.slant + a, N = 10, spine = [[0, 0, A]]; for (let i = 1; i <= N; i++) { const q = (i - .5) / N, f = A + bend * Math.pow(q, 1.25), [x, y] = spine[i - 1], l = c.long * long / N; spine.push([x - Math.sin(f) * l, y + Math.cos(f) * l, A + bend * Math.pow(i / N, 1.25)]); }
  // a point of the body: folded, rolled, laid along the bent spine; what is higher stands higher on the screen, so its thickness is seen from below
  const P = (x, y, z) => { const q = clamp(y / c.long, 0, 1.08), f = Math.min(N - 1, Math.floor(q * N)), e = q * N - f, [x0, y0, a0] = spine[f], [x1, y1, a1] = spine[f + 1], rise = smooth(y / 13), cx = Math.cos(fold * rise), X = Math.abs(x) * cx * wide * Math.sign(x), Z = Math.abs(x) * Math.sin(fold * rise) + z, R = r + twist * q, u = X * Math.cos(R) + Z * Math.sin(R), w = Z * Math.cos(R) - X * Math.sin(R), an = lerp(a0, a1, e); return [lerp(x0, x1, e) + u * Math.cos(an) - w * .2, lerp(y0, y1, e) + u * Math.sin(an) - w * .95]; };
  const run = (m, z) => c.half.map(([x, y]) => P(x * m, y, z * (.42 + .58 * smooth(y / 15)))), F = [run(-1, 0), run(1, 0)], B = [run(-1, -D), run(1, -D)], curve = (l, first = "M") => { if (first === "M") g.moveTo(...l[0]); else g.lineTo(...l[0]); for (let i = 1; i < l.length; i += 2) g.quadraticCurveTo(...l[i], ...l[i + 1]); }, back = l => l.slice().reverse();
  const area = l => { let v = 0; for (let i = 0; i < l.length; i++) { const [p, q] = l[i], [m, n] = l[(i + 1) % l.length]; v += p * n - m * q; } return v; }, seen = area([...F[1], ...back(F[0])]) > 0;   // do we see its white back or its belly
  const wing = (l, col) => { g.beginPath(); curve(l); g.closePath(); g.fillStyle = col; g.fill(); }, whole = l => { curve(l[1]); curve(back(l[0]), "L"); g.closePath(); };
  // light from the upper left: a side is as bright as it looks that way
  const lit = (p, q, m) => { const nx = (q[1] - p[1]) * m, ny = -(q[0] - p[0]) * m, l = Math.hypot(nx, ny) || 1; return clamp(.5 - .5 * (nx * .72 + ny * .69) / l); }, tone = k => k < .5 ? mix(c.side[0], c.side[1], k * 2) : mix(c.side[1], c.side[2], k * 2 - 1);
  const wall = (i, from, to, col) => { g.beginPath(); curve(F[i].slice(from, to + 1)); curve(back(B[i].slice(from, to + 1)), "L"); g.closePath(); g.fillStyle = col; g.fill(); };
  g.save(); g.scale(s, s); g.lineJoin = g.lineCap = "round";
  g.save(); g.globalAlpha *= .3; g.translate(1.5 + 3.2 * h, D * .9 + 1.6 + 5.2 * h); g.fillStyle = "#000"; g.beginPath(); whole(F); g.fill(); g.restore();
  g.strokeStyle = c.line; g.lineWidth = 2 * c.wire; g.beginPath(); whole(F); whole(B); for (const [i, n] of [[1, 0], [1, 2], [0, 2], [1, 4], [0, 4], [1, 6], [0, 6]]) { g.moveTo(...F[i][n]); g.lineTo(...B[i][n]); } g.stroke();
  const plate = (l, two, flip) => [0, 1].forEach(i => { const tilt = (i ? -1 : 1) * fold + (r + twist * .6), k = clamp(.5 + .5 * Math.sin((i ? -1 : 1) * -.55 - (flip ? -tilt : tilt) * .9 + .25)); wing(l[i], mix(two[1], two[0], clamp(k * 1.5 - .12))); });
  if (!seen) plate(F, c.top, false); else plate(B, c.under, true);
const face = (i, f, t_) => { const m = (i ? 1 : -1) * (seen ? 1 : -1); return tone(f ? .16 + .42 * lit(F[i][4], F[i][8], m) : .2 + .8 * lit(F[i][2], F[i][4], m)); };
  // each side in pieces that do not turn back on themselves: a strip that does would cancel itself out where it lies double
  const L = face(0, 0, 4), M = face(1, 0, 4), V = face(0, 4, 10), W_ = face(1, 4, 10); wall(0, 0, 2, L); wall(1, 0, 2, M); wall(0, 2, 4, L); wall(1, 2, 4, M); wall(0, 4, 6, V); wall(1, 4, 6, W_); wall(0, 6, 10, V); wall(1, 6, 10, W_);
  if (seen) plate(F, c.top, false); else plate(B, c.under, true);
  g.restore();
}
// a click: it lifts a little, strikes, is pressed flat and springs back
const strike = (t, T) => t < T - .2 ? 0 : t < T ? -.55 * io(t, T - .2, T - .07) + 1.55 * io(t, T - .07, T) : 1 - spring(t - T - .05, 4.2, .34);
// steps as in path2; o.press: moments of a click, or [from, to] for what is held; o.spin: moments when it turns once round itself, content (0.75 s); o.s: size (1 fits the program's pixels); o.at: a function of time instead of steps
function ptr(g, t, steps, o = {}) {
  const pos = o.at || (q => path2(steps, q)), [x, y] = pos(t), s = o.s || 1; if (o.show && !o.show(t)) return [x, y];
  // it remembers its last half second. The nose turns to where it goes and the tail comes after it, so the body bends; a turn rolls it onto its edge, twisting; speed folds its wings and makes it long; when it stops
  // everything swings out, the wings open a little too far and close again
  const nose = -Math.PI / 2 + PTR.slant, sense = T0 => { let a = 0, roll = 0, fast = 0, sum = 0, [u, v] = pos(T0); for (let i = 1; i <= 30; i++) { const [p, q] = pos(T0 - i / 60), dx = (u - p) * 60 / s, dy = (v - q) * 60 / s, w = clamp((Math.hypot(dx, dy) - 25) / 480), tau = (i - .5) / 60, K = Math.exp(-9 * tau) * (Math.cos(15 * tau) + .6 * Math.sin(15 * tau)); [u, v] = [p, q]; sum += K; if (w > 0) { let d = Math.atan2(dy, dx) - nose; d = Math.atan2(Math.sin(d), Math.cos(d)); d = 1.2 * Math.tanh(d / 1.4); a += K * w * d; roll += K * w * Math.sin(d) * 1.1; fast += K * w; } } return [a / sum * .82, roll / sum, fast / sum]; };
  const [a, roll, fast] = sense(t), [a2, roll2] = sense(t - .085); let P = 0; for (const T of o.press || []) if (Array.isArray(T)) { const k = strike(t, T[0]); P += t < T[0] ? k : t < T[1] ? .5 + (k - .5) * Math.exp(-14 * (t - T[0])) : .5 * (1 - spring(t - T[1], 3.4, .3)); } else P += strike(t, T);
  const turn1 = q => (o.spin || []).reduce((m, T) => m + (q >= T && q < T + .8 ? TAU * smooth((q - T) / .8) : q >= T + .8 ? TAU : 0), 0), s1 = turn1(t), s2 = turn1(t - .03), up = Math.max(0, -P), dn = Math.max(0, P), hop = Math.sin(Math.PI * clamp(((s1 % TAU) || 0) / TAU));
  g.save(); g.translate(x, y); const pose = () => ptrPose(g, s, { a: a + .1 * P, bend: clamp((a2 - a) * 1.25, -1, 1) + .1 * P, r: clamp(roll, -1.15, 1.15) + s1 % TAU, twist: clamp((roll2 - roll) * 1.1, -.9, .9) + (s2 - s1), fold: PTR.rest + .85 * fast + .5 * up - .42 * dn + .25 * hop, long: 1 + .14 * Math.max(0, fast) - .1 * up - .15 * dn, wide: 1 + .1 * dn + .06 * hop, thick: clamp(1 + .1 * up - .72 * dn, .2, 1.3), h: clamp(1 + .9 * up - .95 * dn + .9 * hop, .02, 2) }); g.carry ? g.carry(pose, "ptr") : pose(); g.restore(); return [x, y];
}
// ---- numbers -----------------------------------------------------------------------------------------------------------------
// [["7.9"], [2, "12.4"], …]: from 2 s on it is 12.4. Only the digits that differ turn, the last one first; up when it grows, down when it falls.
// o: w, fam, track, al ("left" | "right"), d (seconds of a turn), lag (between digits), colour c may be a function of the string
function odo(g, list, t, x, y, size, c, o = {}) {
  const w = o.w || 600, fam = o.fam || "InterDisplay", track = o.track ?? -.012, d = o.d || .42, lag = o.lag ?? .045; font(g, size, w, fam, track); const D0 = g.measureText("0").width * 1.02, cw = ch => ch === " " ? 0 : DIG.test(ch) ? D0 : g.measureText(ch).width;
  let i = 0; while (i + 1 < list.length && t >= list[i + 1][0]) i++; const now = String(i ? list[i][1] : list[0][0]), was = i ? String(i > 1 ? list[i - 1][1] : list[0][0]) : now, T = i ? list[i][0] : -9;
  const cut = s => { const m = s.match(/^(\D*)([\d.,:]*)(.*)$/), j = m[2].search(/[.,:]/); return { pre: m[1], a: j < 0 ? m[2] : m[2].slice(0, j), b: j < 0 ? "" : m[2].slice(j), post: m[3] }; }, A = cut(was), B = cut(now), L = Math.max(A.a.length, B.a.length), R = Math.max(A.b.length, B.b.length), pa = A.a.padStart(L) + A.b.padEnd(R), pb = B.a.padStart(L) + B.b.padEnd(R), n = L + R, up = parseFloat((B.a + B.b).replace(/[:,]/g, ".")) >= parseFloat((A.a + A.b).replace(/[:,]/g, ".")) ? 1 : -1, h = size * 1.12;
  const ks = Array.from({ length: n }, (_, j) => pa[j] === pb[j] ? 1 : smooth(clamp((t - T - (n - 1 - j) * lag) / d))), ws = ks.map((k, j) => lerp(cw(pa[j]), cw(pb[j]), k)), pre = B.pre ? g.measureText(B.pre).width : 0, post = B.post ? g.measureText(B.post).width : 0, W_ = pre + ws.reduce((a, b) => a + b, 0) + post; let cx = o.al === "right" ? x - W_ : o.al === "center" ? x - W_ / 2 : x;
  const col = typeof c === "function" ? c(now) : c, busy = ks.some(k => k < 1), put = (s, px, py) => { const f = 1 - .85 * Math.abs(py - y) / h; g.save(); g.globalAlpha *= clamp(f); g.textAlign = "center"; g.fillStyle = col; g.fillText(s, px, py); g.restore(); };   // paler towards the edge, so no digit is seen cut in half
  if (B.pre) { g.textAlign = "left"; g.fillStyle = col; g.fillText(B.pre, cx, y); cx += pre; } g.save(); if (busy) { g.beginPath(); g.rect(cx - size, y - size * .86, W_ + 2 * size, size * 1.02); g.clip(); }
  for (let j = 0; j < n; j++) { const k = ks[j], m = cx + ws[j] / 2; if (k < 1 && pa[j] !== " ") put(pa[j], m, y - up * h * k); if (k > 0 && pb[j] !== " ") put(pb[j], m, y + up * h * (1 - k)); cx += ws[j]; } g.restore(); if (B.post) { font(g, size, w, fam, track); g.textAlign = "left"; g.fillStyle = col; g.fillText(B.post, cx, y); } return W_;
}
