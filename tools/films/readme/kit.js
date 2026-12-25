// The final page: one torrent travels down it. What all its story pictures share: the fall, the row, the list, the keys (from direction D, the round is 12 s now).
// Every picture: film({ dur: P, from: FROM, … }), a frame of FW units, round corners by ground(g, H).
// gap (PLAN): seconds from the moment the row has left this picture (its upper edge is at the picture's lower edge) to the tick (its lower edge is at the next picture's upper edge).
//   D = the distance between the two pictures on the page in units of the frame: gap = (D - RZ) / V. A row of the list between them, d units under the upper picture, sees it at passing(t, d, gap).
// In a picture: `const G = PLAN.queue`, then goT(from, H, G), going(t, from, H, G), airOut(t, from, H, G).
// Texts of a row: `says` and `under` (right end), `pc` (the percent) and the words of `facts` take a string or [["↓ 0.3 MB/s"], [2, "↓ 4.8 MB/s"], [6, "—"]]: figures turn digit by digit, "1st" too, words change in .3 s one after the other.
"use strict";
const PH = false;   // the build script turns it on for the drawings for phones
const P = 12, FROM = 1.2, { FW, LX, LW, Z } = PH ? { FW: 760, LX: 20, LW: 720, Z: 2.3 } : { FW: 1440, LX: 61.3, LW: 1317.4, Z: 2.8 }, RW = LW / Z, RZ = RH * Z, V = 1500, GAP = .1;
const NAME = "Caminandes S01E01", SIZE = 1.9, FAST = "↓ 31.2 MB/s";
// sizes and times as the program writes them (format.rs), from gigabytes and from megabytes a second: "1.5 GB", "603 MB", "48 s", "27 min", "1 h 34 min"
const by = v => v >= 1 ? v.toFixed(1) + " GB" : (m => (m < 99.95 ? m.toFixed(1) : Math.round(m)) + " MB")(v * 1024), eta = (gb, mb) => { const s = gb * 1024 / mb, m = Math.floor(s / 60); return (s < 60 ? Math.floor(s) + " s" : m < 60 ? m + " min" : `${Math.floor(m / 60)} h ${m % 60} min`) + " left"; }, ratio = r => (r > 0 && r < .095 ? r.toFixed(2) : r.toFixed(1)) + "×", pct = f => Math.floor(100 * f + 1e-4) + "%";
// the facts under a name: of a download, of a seed on its way to the first full copy
const coming = (left, peers) => [["arrow-down-to-line", left], ["users", String(peers)]], giving = left => [["shoot", left]], LEFT_ = (f, size = SIZE) => by(size * (1 - f)) + " left", COPY_ = f => by(SIZE * (1 - f)) + " to a full copy";
// ---- the fall. At the tick (t = 0) the row's lower edge touches the picture's upper edge; GAP before it the row has left the picture above. One speed V at every
// edge; a short way takes a little less time than a long one, so it starts and lands softer
const fallT = d => .5 + d * .00055, landT = to => fallT(to + RZ), landing = (t, to) => { const d = to + RZ, T = fallT(d); return to - d * Math.pow(1 - clamp(t / T), V * T / d); }, goT = (from, H, gap = GAP) => P - gap - fallT(H - from), going = (t, from, H, gap = GAP) => { const d = H - from, T = fallT(d); return from + d * Math.pow(clamp((t - P + gap + T) / T), V * T / d); };
const airIn = (t, to) => 1 - io(t, landT(to) * .5, landT(to) * 1.02), airOut = (t, from, H, gap = GAP, lead = .22) => io(t, goT(from, H, gap) - lead, goT(from, H, gap) + .16);
// the same row on a strip of the page between two pictures, d units under the upper one: its upper edge there (it is seen from -RZ to the strip's height)
const passing = (t, d, gap = GAP) => { const q = ((t - (P - gap - RZ / V)) % P + P) % P; return V * (q > P / 2 ? q - P : q) - RZ - d; };
// ---- what is touched answers. give: rows make room, the near one first (i = 0, 1, 2 …), 0 to 1. thud: something landed at T: a push of the neighbours in the program's pixels, i rows away
const give = (t, T, i = 0, f = 2.1, z = .84) => spring(t - T - i * .034, f, z), thud = (t, T, i = 0, amp = 2.4) => { const q = t - T - i * .03; return q <= 0 ? 0 : amp / (1 + i * .8) * Math.exp(-11 * q) * Math.sin(27 * q) * 1.5; };
const lemon = (g, H) => { g.fillStyle = LEMON; g.fillRect(0, 0, FW, H); };
// the lemon ground with the round corners of the hero; everything of the picture is drawn inside fn, so what falls out is cut by the same edge
const ground = (g, H, fn) => clip(g, 0, 0, FW, H, PH ? 18 : 28, () => { lemon(g, H); fn(); });
const inZ = (g, x, y, z, fn) => { g.save(); g.translate(x, y); g.scale(z, z); fn(); g.restore(); };
const shade = (g, x, y, w, h, r, c, a, blur, dy, z = Z) => { g.save(); if (a > .01) { g.shadowColor = `rgba(${c},${a})`; g.shadowBlur = blur * z; g.shadowOffsetY = dy * z; } rr(g, x, y, w, h, r, "#1e1f22"); g.restore(); };
// ---- a text of the interface that changes: figures turn by digits, an ordinal turns its digit and its two letters, words change one after the other, never over each other
const ORD = /^(\d+)(st|nd|rd|th)(.*)$/;
function fig(g, l, t, x, y, size, c, o = {}) {
  const L = Array.isArray(l) ? l : [[l]], col = typeof c === "function" ? c : () => c, O = { w: 500, fam: "Inter", track: -.004, d: .32, lag: .03, ...o }; let i = 0; while (i + 1 < L.length && t >= L[i + 1][0]) i++; const now = i ? L[i][1] : L[0][0], was = i ? (i > 1 ? L[i - 1][1] : L[0][0]) : now, T = i ? L[i][0] : -9, q = t - T, put = (s, py, a = 1) => { if (!s || a < .02) return; g.save(); g.globalAlpha *= a; odo(g, [[s]], 0, x, py, size, col(s), O); g.restore(); };
  if (was === now || q > .62) return put(now, y); const A = was.match(ORD), B = now.match(ORD), cut = s => { const m = s.match(/^(\D*)([\d.,:]+)(.*)$/); return m ? m[1] + "#" + m[3] : ""; }, h = size * 1.05;
  if (A && B && A[3] === B[3]) { const k = smooth(q / O.d), tail = B[3], wt = wide(g, tail, size, O.w, O.fam, O.track), wa = wide(g, A[2], size, O.w, O.fam, O.track), wb = wide(g, B[2], size, O.w, O.fam, O.track), r = O.al === "right" ? x : x + wide(g, A[1], size, O.w, O.fam, O.track) + lerp(wa, wb, k) + wt, up = +B[1] >= +A[1] ? 1 : -1; txt(g, tail, r, y, size, col(now), { ...O, al: "right" }); const mx = r - wt - lerp(wa, wb, k); g.save(); g.beginPath(); g.rect(mx - 3 * size, y - size * .86, 5 * size, size * 1.06); g.clip(); for (const [s, d] of [[A[2], -up * h * k], [B[2], up * h * (1 - k)]]) txt(g, s, mx, y + d, size, col(now), { ...O, al: "left", a: 1 - .9 * Math.abs(d) / h }); g.restore(); return odo(g, [[A[1]], [T, B[1]]], t, mx, y, size, col(now), { ...O, al: "right" }); }
  if (cut(was) && cut(was) === cut(now)) return odo(g, [[was], [T, now]], t, x, y, size, col(now), O);
  const a = into(q, 0, .1), b = out(q, .1, .29); g.save(); g.beginPath(); g.rect(O.al === "right" ? x - 420 : O.al === "center" ? x - 212 : x - 4, y - size * .92, 424, size * 1.2); g.clip(); if (a < 1) put(was, y - h * a, 1 - a); if (b > 0) put(now, y + h * (1 - b), b); g.restore();
}
const rollTo = fig;   // for a picture that has a fig of its own
// a string that follows a value, as a list for fig: looked at every dt seconds from a to b; four digits of megabytes have no room
const follow = (fn, a, b, dt = .45) => { const l = [[fn(a)]]; let was = l[0][0]; for (let T = a + dt; T < b + dt; T += dt) { const s = fn(Math.min(T, b)); if (s !== was && !/^1\d{3} MB/.test(s)) l.push([T, was = s]); } return l; };
// ---- one row, w wide in the program's pixels, as the list has it since 2.8.2. In a list as narrow as this one there is room for the face, the name over the first facts, the road with its columns, the percent
// over the size, and what goes on now over how long it takes; "15 GB this week" and the mark at the end of the road have none. On a phone the face, the name, the facts, the speed and the road under it.
// A list `geo` says where the parts stand: fx the face, nx the words, bx and bw the road, p from one column to the next, r1 and r2 the right edges of the figures, some: the columns and the percent are there
const BW = PH ? 84 : 80, BY = 37, NX = PH ? 56 : 62, GEO = PH ? { fx: 12, nx: NX, bx: RW - 12 - BW, bw: BW, p: 0, r1: 0, r2: RW - 12, some: 0 } : { fx: 14, nx: NX, bx: RW - 14 - 102 - 68 - BW, bw: BW, p: BW / 15, r1: RW - 14 - 102, r2: RW - 14, some: 1 }, BX = GEO.bx;
const mixGeo = (a, b, k) => Object.fromEntries(Object.keys(a).map(q => [q, lerp(a[q], b[q], k)])), GREY = mix(C.card, C.text, .42);
// the recorder knows a thing by the place in the code it is drawn from. Rows drawn in a loop have one place, and when one of them leaves the list another would take its pictures over: OWN[i](() => …) gives each its own
const OWN = [f => f(), f => f(), f => f(), f => f(), f => f(), f => f(), f => f(), f => f()];
// a text of a row: what never changes is one piece, what changes turns
const said = (g, l, t, x, y, size, c, o = {}) => { l = Array.isArray(l) ? l : [[l]]; if (l.length > 1) return fig(g, l, t, x, y, size, c, o); const s = l[0][0]; if (s) txt(g, s, x, y, size, typeof c === "function" ? c(s) : c, { w: 500, fam: "Inter", track: -.004, ...o }); };
const LV = v => Array.isArray(v) ? v : [[v]], stepOf = (l, t) => { let i = 0; while (i + 1 < l.length && t >= l[i + 1][0]) i++; return i; }, saidAt = (l, i) => i ? l[i][1] : l[0][0];
// a level that is asked for new values: 1 or [[1], [2, 0], …]
const lev = (l, t, d = .26) => LV(l).reduce((v, e, i) => i ? lerp(v, e[1], io(t, e[0], e[0] + d)) : e[0], 0);
const digits = (g, s, size, w = 400) => { font(g, size, w, "Inter", -.004); const n = (s.match(/[0-9]/g) || []).length; return g.measureText(s.replace(/[0-9]/g, "")).width + n * g.measureText("0").width * 1.02; };
// the line under the name: [item, …], or [[items], [T, items], …]: the old set goes up behind an edge, then the new one comes. An item is words, or [icon, words, dots, 1: they are lit]; its words may be a list of times.
// less: [0, 1, …] how far each of them has given way in a list that gets narrower; o.dots: how large the dots are
function told(g, l, t, x, y, c = C.t2, { less = [], dots = 1 } = {}) {
  const S = Array.isArray(l[0]) && Array.isArray(l[0][0]) ? l : [[l]], i = stepOf(S, t), q = i ? t - S[i][0] : 9, h = 13, set = (I, dy, a) => { if (a < .02) return; g.save(); g.globalAlpha *= a; g.translate(0, dy); let px = x; I.forEach((it, m) => {
    const [ic, s, n = 0, lit = 0] = typeof it === "string" ? [null, it] : it, W = LV(s), j = stepOf(W, t), k = j ? io(t, W[j][0], W[j][0] + .3) : 1, now = saidAt(W, j), wo = W.length < 2 ? wd(g, now, 12, 400, "Inter", -.004) : k < 1 ? lerp(digits(g, saidAt(W, j - 1), 12), digits(g, now, 12), k) : digits(g, now, 12), gone = ic && less[m] || 0, all = (ic ? 17 : 0) + wo + (n ? (5 + n * 8) * dots : 0);
    const put = () => { if (ic) icon(g, ic, px + 6, y - 4.2, 12, C.t3); const at_ = px + (ic ? 17 : 0); said(g, W, t, at_, y, 12, c, { w: 400 }); if (n && dots > .05) { const z = 2.5 * dots, x0 = at_ + wo + 10.5; g.beginPath(); for (let d = 0; d < n; d++) { g.moveTo(x0 + d * 8 * dots + z, y - 4.2); g.arc(x0 + d * 8 * dots, y - 4.2, z, 0, TAU); } g.fillStyle = lit ? C.text : C.t3; g.fill(); } };
    if (gone < .99) OWN[m](() => gone < .01 ? put() : clip(g, px - 1, y - 11.6, (all + 2) * (1 - gone), 15.4, 0, put)); px += (all + 14) * (1 - gone); }); g.restore(); };
  if (q >= .3) return set(saidAt(S, i), 0, 1); const a = into(q, 0, .1), b = out(q, .1, .29); clip(g, x - 3, y - 11.6, 300, 15.4, 0, () => { set(saidAt(S, i - 1), -h * a, 1 - a); set(saidAt(S, i), h * (1 - b), b); });
}
// the last half hour as columns on the road: [[when it was born, how high], …], the newest at the right end x. A new one pushes the others to the left; it is of the accent while data moves (live)
function blades(g, x, l, p, t, live = 1, up = 1, hop) {
  l.forEach(([T, v], i) => { if (t < T) return; let d = 0; for (let j = i + 1; j < l.length; j++) d += spring(t - l[j][0], 2.4, .95); const h = 19 * v * up * spring(t - T, 2.2, .82), next = i + 1 < l.length ? io(t, l[i + 1][0], l[i + 1][0] + .2) : 0, bx = x - (1 + d) * p; if (h > .2) rr(g, bx, BY - 5 - h - (hop ? hop(bx) : 0), p - 1.6, h, 1.2, mix(GREY, LEMON, live * (1 - next))); });
}
// columns that do not change are one outline and the newest one; a road that gets shorter only squeezes them. x: the right end
const meadow = (g, x, p, list, live) => { const Q = 8, n = list.length - 1, at_ = i => g.roundRect((i - n - 1) * Q, BY - 5 - 19 * list[i], Q - 2.2, 19 * list[i], 1.2); g.save(); g.translate(x, 0); g.scale(p / Q, 1); if (n) { g.beginPath(); for (let i = 0; i < n; i++) at_(i); g.fillStyle = GREY; g.fill(); } g.beginPath(); at_(n); g.fillStyle = live ? LEMON : GREY; g.fill(); g.restore(); };
// what the row says at every handover: the picture above leaves with it, the picture of this name begins with it. Spread it into traveller: { t, ...HANDS.watch }
const B0 = [[-9, .62], [-9, .86], [-9, 1]], B1 = [...B0, [-9, .17], [-9, 1]], HANDS = { queue: { f: .22, pc: "22%", facts: coming("1.5 GB left", 21), says: FAST, under: "48 s left", sg: [[0, DOWN, LEMON]], grass: B0 }, watch: { f: .69, pc: "69%", facts: coming("603 MB left", 21), says: FAST, under: "19 s left", sg: [[0, DOWN, LEMON]], grass: B1 }, looks: { f: 1, pc: "100%", facts: ["downloaded"], says: "↑ 4.2 MB/s", sg: [[0, UPL, LEMON]], grass: [[-9, 1]] } };
// n the name, kind what is in it, on (1 or a list): it moves data, sg its signs, f how full the road is, of what the percent is of, grass: its columns (heights, or births as in blades), day: a seed's, next: the mark of what it grows into, sink: how far the columns have gone into the road
function line(g, w, o) {
  const t = o.t, G_ = o.geo || GEO, on = lev(o.on ?? 1, t), bg = o.bg || C.card, some = G_.some, under = !!o.under, W = under ? LV(o.under) : 0; rr(g, 0, 0, w, RH, o.round || 0, bg);
  if (o.mark > 0) { const m = o.mark; g.beginPath(); g.roundRect(0, 26 - 14 * m, 3, 28 * m, 1.5); g.fillStyle = C.acc; g.fill(); }
  face(g, G_.fx, 10, t, { kind: o.kind || "film", k: on, signs: o.sg, bg }); say(g, o.n, G_.nx, 22, 13.5, C.text, { w: 600 }); if (o.tag) tag(g, o.tag, G_.nx + wd(g, o.n, 13.5, 600) + 8, 17.6); if (o.facts) told(g, o.facts, t, G_.nx, 40.4, C.t2, o);
  if (o.f !== undefined) meterBar(g, G_.bx, BY, G_.bw, o.f, o.fc || mix(C.dim, C.fill, on), 6, o.tr || C.track); if (some > .5) { if (o.grass) typeof o.grass[0] === "number" ? meadow(g, G_.bx + G_.bw, G_.p, o.grass, on > .5) : blades(g, G_.bx + G_.bw, o.grass, G_.p, t, on, 1 - (o.sink || 0), o.hop); if (o.day) meadow(g, G_.bx + G_.bw, G_.bw / o.day.length, o.day, on > .5); if (o.next) icon(g, o.next, G_.bx + G_.bw + 15, BY, 16, C.t3); }
  if (some > .02 && o.pc) { const put = () => { said(g, o.pc, t, G_.r1, 22.4, 14, mix(C.t2, C.text, on), { al: "right", w: 600 }); say(g, "of " + (o.of || SIZE + " GB"), G_.r1, 40.2, 11.5, C.t3, { al: "right", w: 400 }); }; put(); }
  const low = PH ? 0 : 1 - (under ? lev(W.map((e, i) => i ? [e[0], e[1] ? 1 : 0] : [e[0] ? 1 : 0]), t, .3) : 0); if (o.says) said(g, o.says, t, G_.r2, 22.2 + 8.2 * low, 12.5, s => /[↓↑]/.test(s) ? C.text : DIG.test(s) ? C.t2 : C.t3, { al: "right" }); if (under && !PH) said(g, W, t, G_.r2, 40.2, 11.5, C.t3, { al: "right", w: 400 });
}
// the traveller: always at the same place across, always the same size; up: how far it is lifted off the list; bed: [y, h] of the list it lies in.
// In a hand: dx (units), tilt (radians) and pivot [x, y] (units, where it hangs), squash (0…1: flat for a moment when it lands), dark: the shadow falls on a list
function traveller(g, y, up, o) {
  const s = 1 + .012 * up, air = up > .012, body = () => { g.translate(-RW / 2, -RH / 2); if (air) shade(g, 0, 0, RW, RH, 13, o.dark ? "0,0,0" : "40,43,0", .5 * up, 15, 6); line(g, RW, { mark: 1, fc: LEMON, bg: mix(C.hov, C.up, up), round: air ? 13 : 0, n: NAME, ...o }); if (o.over) o.over(g); if (air) rr(g, .5, .5, RW - 1, RH - 1, 12.5, null, { line: `rgba(255,255,255,${.13 * up})`, lw: 1 }); else if (o.rule) rule(g, RH); };
  const q = o.squash || 0, [px, py] = o.pivot || [LX + LW / 2, y + RZ / 2], go = () => { g.save(); g.translate(px + (o.dx || 0), py); g.rotate(o.tilt || 0); g.scale(s * (1 + .006 * q), s * (1 - .06 * q)); g.translate(LX + LW / 2 - px, y + RZ / 2 - py); g.scale(Z, Z); body(); g.restore(); }; if (air || !o.bed) go(); else clip(g, LX, o.bed[0], LW, o.bed[1], 15 * Z, go);
}
// the list as a card of its own on the lemon; fn draws in the program's pixels
function list(g, y, h, fn) { inZ(g, LX, y, Z, () => { shade(g, 0, 0, RW, h, 15, "40,43,0", .42, 12, 5); clip(g, 0, 0, RW, h, 15, () => { g.fillStyle = C.list; g.fillRect(0, 0, RW, h); fn(); }); rr(g, .5, .5, RW - 1, h - 1, 14.5, null, { line: C.line, lw: 1 }); }); }
const rule = (g, y, w = RW) => { g.fillStyle = C.line; g.fillRect(0, y - .5, w, 1); };
const at = (g, y, fn) => { g.save(); g.translate(0, y); fn(); g.restore(); };
const [W1, W2_] = NAME.split(" ");
// where the unit stands behind a figure that rolls to another one: it makes room before a longer one comes, and closes up after a shorter one has come
const behind = (g, l, t, s) => { const w = v => wide(g, v, s, 600, "InterDisplay", -.012); let k = w(l[0][0]), was = k; for (let i = 1; i < l.length; i++) { const n = w(l[i][1]), T = l[i][0] + (n > was ? -.08 : .16); k += (n - was) * io(t, T, T + .3); was = n; } return k; };
// ---- keys of the keyboard, in units of the program's pixels, x is the middle
function key(g, x, y, w, s, p, o = {}) { const dy = 3.5 * p, ink = mix(C.text, C.ink, p); rr(g, x - w / 2, y - 17, w, 40, 10, mix("#141517", "#8e970f", p)); rr(g, x - w / 2, y - 21 + dy, w, 40, 10, mix("#484951", LEMON, p)); if (o.draw) o.draw(y + dy, ink); else say(g, s, x, y + 4.4 + dy, 15.5, ink, { al: "center", w: 600 }); }
