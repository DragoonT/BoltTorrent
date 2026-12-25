// story
// A week with one giant day. Its column stands to the ceiling and the others are crumbs at its foot. It gets creases, folds down like a concertina, and into the room it leaves all the days grow.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 155 GB on Saturday, 2 to 9 on the other days: nothing to read                                                                                        still
//  0.72 the column draws itself together and gets creases · 0.85 it falls into its folds (the move of this film), the number of the scale rides on it · 1.30 down: the crumbs hop
//  1.36 all grow, the giant first, one after another to the right: it stands at the ceiling again, cut over 10.1 GB, and the days are to be read; the star, the cup   2.4 still
//  3.30 the pointer comes to Tuesday and walks to the giant (4.9): the card with the numbers glides with it, "The best day so far"                               5.0 still
//  6.50 on Sunday the button goes down, and it pulls to Tuesday (7.6): 5.4, 9.0, 18.0 GB in 3 days                                                               7.9 poster
//  9.75 the sum is let go (Esc) · 10.10 the column springs open again and presses the others flat: the beginning
{
  const CARD_ = C.card, D = 11.5, H = 960, FOLD = .85, LAND = 1.3, RISE = 1.36, SWEEP = 3.3, DOWN_ = 6.5, UP_ = 7.8, ESC = 9.75, UN = 10.1;
  const DAYS = [["Sat, 19 Dec", 155], ["Sun, 20 Dec", 5.4], ["Mon, 21 Dec", 3.6], ["Tue, 22 Dec", 9], ["Wed, 23 Dec", 2.4], ["Thu, 24 Dec", 3.8], ["Fri, 25 Dec", 4.4]], ALL = DAYS.reduce((a, d) => a + d[1], 0), CUP = 3, N = 7;
  // the chart, as the program lays it out (views/stats/scale.rs): up to the knee one scale for all, what is past it in a short piece over a slanted gap
  const XL = 246, XR = 1368, TOP = 200, BOT = 778, SLOT = (XR - XL) / N, BAR = 102, HH = BOT - TOP, KNEE = 9 * 1.12, PAST = 82, K0 = HH / 155, K1 = (HH - PAST) / KNEE, mid = i => XL + SLOT * (i + .5);
  const FZ = [1.6, .85, 0, 2.4], fold = t => t < UN - .2 ? Math.pow(seg(t, FOLD, LAND), 2.1) : 1 + .065 * io(t, UN - .12, UN) * (1 - io(t, UN, UN + .06)) - spring(t - UN, FZ[0], FZ[1]), zoom = (t, i) => t < UN - .2 ? spring(t - RISE - i * .05, 1.45, .74) : 1 - spring(t - UN - FZ[2] - i * .022, FZ[3], .95), K = (t, i) => lerp(K0, K1, zoom(t, i));
  const crease = t => io(t, .66, .84) * (1 - io(t, RISE + .1, RISE + .55)) + io(t, UN - .1, UN + .02) * (1 - io(t, UN + .3, UN + .62)), base = t => KNEE * K(t, 0), cap = t => lerp(HH - KNEE * K0, PAST, fold(t)) + 8 * io(t, .7, .8) * (1 - io(t, .82, .92)), topY = t => BOT - base(t) - cap(t);
  const hop = (t, i) => { const q = t - LAND - .02 - i * .02; return q <= 0 ? 0 : 15 * Math.exp(-7 * q) * Math.abs(Math.sin(12.5 * q)) * (1 - io(q, .4, .5)); };
  // ---- the hand, and what follows from it: which days are in light, and what the card says
  const HAND = [[SWEEP - .9, 700, 1080], [SWEEP, mid(3) - 14, 640, .8, .1], [4.9, mid(0) + 10, 646, 1.4, .05], [6.32, mid(1) - 26, 668, .62, -.12], [7.6, mid(3) + 26, 660, 1.05, -.03], [9.2, 760, 1090, .85, .1]], at_ = q => path2(HAND, q), day = x => clamp(Math.floor((x - XL) / SLOT), 0, N - 1);
  const EV = []; for (let f = Math.round((SWEEP - .12) * 60); f <= ESC * 60; f++) { const t = f / 60, d = day(at_(t)[0]), e = t < DOWN_ ? [d, d] : t < UP_ ? [day(at_(DOWN_)[0]), d] : EV[EV.length - 1].slice(1), l = EV[EV.length - 1]; if (!l || l[1] !== e[0] || l[2] !== e[1]) EV.push([t, e[0], e[1]]); }
  const T0 = EV[0][0], on = t => io(t, T0, T0 + .16) * (1 - io(t, ESC, ESC + .2)), run_ = (pick, f = 3.4, z = .92) => { const l = [[-9, pick(EV[0])]]; for (const e of EV.slice(1)) { const v = pick(e); if (v !== l[l.length - 1][1]) l.push([e[0], v, f, z]); } return t => chase(l, t); };
  const light = DAYS.map((_, i) => run_(e => +(i >= e[1] && i <= e[2]), 5, 1)), edgeA = run_(e => e[1]), edgeB = run_(e => e[2]), cardX = run_(e => e[2], 3, .95);
  const sum = e => DAYS.slice(e[1], e[2] + 1).reduce((a, d) => a + d[1], 0), size = v => v >= 100 ? ` ${v.toFixed(0)} GB` : `${v.toFixed(1)} GB`, words = fn => EV.map((e, i) => i ? [e[0], fn(e)] : [fn(e)]).filter((e, i, l) => !i || e[1] !== (i > 1 ? l[i - 1][1] : l[0][0]));
  const many = e => e[2] > e[1], SAYS = { name: words(e => many(e) ? `${19 + e[1]}–${19 + e[2]} Dec` : DAYS[e[1]][0]), n: words(e => many(e) ? `${e[2] - e[1] + 1} days` : ""), sent: words(e => size(sum(e))), part: words(e => `${Math.round(sum(e) / ALL * 100)}%`), day: words(e => size(sum(e) / (e[2] - e[1] + 1))) };
  // a day that joins the sum answers with a small hop of its head
  const joined = DAYS.map((_, i) => { const e = EV.find(e => e[0] >= DOWN_ - .01 && e[1] <= i && e[2] >= i); return i === 1 ? DOWN_ + .02 : e ? e[0] : 1e9; }), joins = (t, i) => { const q = t - joined[i]; return q <= 0 || q > .7 ? 0 : 17 * Math.exp(-7.5 * q) * Math.sin(17 * q); };
  const isMany = run_(e => +many(e), 3.2, .95), star = run_(e => +(e[1] === 0), 3.2, .95), cup = run_(e => +(e[1] <= CUP && e[2] >= CUP), 3.2, .95);
  film({ title: "Statistics, a week. One day of 155 GB stands to the ceiling and presses the others flat. Its column folds down like a concertina, and the other days grow to where they can be read. The pointer walks from day to day, and a card with the numbers goes with it. Then it pulls along three days, and they are added up: 18.0 GB.", w: FW, h: H, dur: D, calm: 8.2, rest: true, tol: .3, draw(g, t) { ground(g, H, () => {
    shade(g, 40, 40, 1360, 880, 34, "40,43,0", .42, 12, 5, 2.6); rr(g, 40, 40, 1360, 880, 34, CARD_); rr(g, 41, 41, 1358, 878, 33, null, { line: C.edge, lw: 2 });
    say(g, "Sent by day", 84, 122, 42, C.text, { w: 600 }); { const k = out(t, RISE + .25, RISE + .7) * (1 - into(t, UN - .05, UN + .2)), x = 84 + wd(g, "Sent by day", 42, 600) + 24; if (k > .01) clip(g, x - 4, 80, 340, 60, 0, () => say(g, "the tallest are cut", x - 330 * (1 - k), 122, 35, C.t2)); } say(g, "19–25 Dec 2026", 1356, 122, 35, C.t2, { al: "right" });
    chart(g, t); if (on(t) > .01) card_(g, t);
    ptr(g, t, HAND, { s: 2.9, press: [[DOWN_, UP_]], show: q => q > SWEEP - .85 && q < 9.25 });
  }); } });
  function chart(g, t) {
    const rule_ = (y, a = 0, b = 1, c = C.line) => { if (b > a) { g.fillStyle = c; g.fillRect(lerp(XL, XR, a), y - 1, (XR - XL) * (b - a), 2); } }, lit = on(t), half = 1 - io(t, FOLD - .12, FOLD + .06) + io(t, UN + .42, UN + .72);
    rule_(TOP); rule_((TOP + BOT) / 2, 0, half);
    // the light under the days that are pointed at
    if (lit > .01) { const a = XL + edgeA(t) * SLOT + 3, b = XL + (edgeB(t) + 1) * SLOT - 3; rr(g, a, TOP, b - a, HH, 9, mix(CARD_, C.up, .72 * lit)); }
    const tone = (c, i) => mix(CARD_, c, 1 - .42 * lit * (1 - clamp(light[i](t))));
    for (let i = 1; i < N; i++) { const h = Math.max(4, DAYS[i][1] * K(t, i) + joins(t, i)), x = mid(i) - BAR / 2, y = BOT - h - hop(t, i); g.beginPath(); g.roundRect(x, y, BAR, h, [8, 8, 0, 0]); g.fillStyle = tone(LEMON, i); g.fill(); }
    giant(g, t, tone);
    rule_(BOT, 0, 1, C.line2);
    // the scale at the left: the top rides on the giant, the knee stands where the cut is
    const label = (s, y, c = C.t2, o = {}) => say(g, s, XL - 18, y + 11, 32, c, { al: "right", ...o }); label("0", BOT); label("155 GB", topY(t)); if (half > .02) clip(g, 60, (TOP + BOT) / 2 - 22, XL - 74, 44, 0, () => label("77.5 GB", (TOP + BOT) / 2 + 44 * (1 - half)));
    { const k = io(t, RISE + .06, RISE + .24) * (1 - io(t, UN - .04, UN + .1)); if (k > .01) label("10.1 GB", BOT - base(t), C.t2, { a: k }); }
    // what happened on the days
    const pop = (T, U) => spring(t - T, 2.6, .6) * (1 - io(t, U, U + .18)), s1 = pop(RISE + .42, UN - .05), s2 = pop(RISE + .6, UN + .02); if (s1 > .02) turned(g, mid(0), BOT + 34, 0, s1, s1, () => icon(g, "fill/star", 0, 0, 38, LEMON)); if (s2 > .02) turned(g, mid(CUP), BOT + 34, 0, s2, s2, () => icon(g, "fill/trophy", 0, 0, 34, mix(C.t2, C.text, clamp(light[CUP](t)) * lit)));
    for (let i = 0; i < N; i += 2) say(g, DAYS[i][0], mid(i), BOT + 100, 32, mix(C.t2, C.text, clamp(light[i](t)) * lit), { al: "center" });
  }
  function giant(g, t, tone) {
    const x0 = mid(0) - BAR / 2, x1 = x0 + BAR, yb = BOT - base(t), hc = cap(t), c = crease(t), n = 9, sl = Math.min(hc / n * .42, 17) * c, e = 11 * c * clamp(1.25 - hc / HH), L = tone(LEMON, 0), S_ = mix(L, tone("#8f990c", 0), .85 * c); g.fillStyle = L; g.fillRect(x0, yb - 1, BAR, BOT - yb + 1);
    const P = j => { const s = j === 0 || j === n ? 0 : j % 2 ? 1 : -1, y = yb - hc * j / n; return [x0 - e * s, y + sl * s, x1 + e * s, y - sl * s]; };
    { const Q = Array.from({ length: n + 1 }, (_, j) => P(j)), [tx, ty, ux, uy] = Q[n], r = 8; g.beginPath(); g.moveTo(x0, yb + 1); for (let j = 1; j < n; j++) g.lineTo(Q[j][0], Q[j][1]); g.lineTo(tx, ty + r); g.quadraticCurveTo(tx, ty, tx + r, ty); g.lineTo(ux - r, uy); g.quadraticCurveTo(ux, uy, ux, uy + r); for (let j = n - 1; j > 0; j--) g.lineTo(Q[j][2], Q[j][3]); g.lineTo(x1, yb + 1); g.closePath(); g.fillStyle = L; g.fill();
      if (c > .01) for (let j = 1; j < n; j += 2) { const [ax, ay, bx, by] = Q[j], [cx, cy, dx, dy] = Q[j + 1]; g.beginPath(); g.moveTo(ax, ay); g.lineTo(cx, cy); g.lineTo(dx, dy); g.lineTo(bx, by); g.closePath(); g.fillStyle = S_; g.fill(); } }
    // the cut: what stays of the folds
    const w = io(t, RISE, RISE + .3) * (1 - io(t, UN - .06, UN + .08)), y = yb - 17; if (w > .01) { const lit = on(t) * clamp(light[0](t)); g.beginPath(); g.moveTo(x0 - 3, y + 9 - 5.5 * w); g.lineTo(x1 + 3, y - 9 - 5.5 * w); g.lineTo(x1 + 3, y - 9 + 5.5 * w); g.lineTo(x0 - 3, y + 9 + 5.5 * w); g.closePath(); g.fillStyle = mix(CARD_, C.up, .72 * lit); g.fill(); }
  }
  function card_(g, t) {
    const k = on(t), W_ = 484, x = mid(0) + cardX(t) * SLOT + BAR / 2 + 16 - 16 * (1 - k), y = TOP + 10, m = clamp(isMany(t)), ev = clamp(Math.max(star(t), cup(t))), R = 50, h = 216 + R * m + 68 * ev, F = { d: .2, lag: .015 };
    g.save(); g.globalAlpha *= k; g.save(); g.shadowColor = "rgba(0,0,0,.5)"; g.shadowBlur = 44; g.shadowOffsetY = 16; rr(g, x, y, W_, h, 20, "#2a2b30"); g.restore(); rr(g, x + 1, y + 1, W_ - 2, h - 2, 19, null, { line: C.line2, lw: 2 });
    clip(g, x, y, W_, h, 20, () => { const l = x + 26, r = x + W_ - 26, row = (yy, s, v, ink = C.t2) => { say(g, s, l + 27, yy, 33, ink); fig(g, v, t, r, yy, 35, C.text, { al: "right", w: 600, ...F }); }, line_ = yy => { g.fillStyle = C.line2; g.fillRect(l, yy, W_ - 52, 2); };
      fig(g, SAYS.name, t, l, y + 54, 37, C.text, { w: 600, ...F }); fig(g, SAYS.n, t, r, y + 54, 33, C.t2, { al: "right", ...F }); rr(g, l, y + 86, 16, 16, 4, LEMON); row(y + 106, "Sent", SAYS.sent); line_(y + 130); row(y + 180, "Of the whole period", SAYS.part);
      if (m > .02) clip(g, x, y + 196, W_, R * m + 2, 0, () => row(y + 180 + R, "An average day", SAYS.day));
      if (ev > .02) { const yy = y + 204 + R * m; line_(yy); const s = clamp(star(t)), c = clamp(cup(t)); clip(g, x, yy + 4, W_, 66, 0, () => { if (s > .02) { icon(g, "fill/star", l + 10, yy + 38 + 66 * (1 - s), 30, LEMON); say(g, "The best day so far", l + 36, yy + 49 + 66 * (1 - s), 33, C.text); } if (c > .02) { icon(g, "fill/trophy", l + 10, yy + 38 + 66 * (1 - c), 28, C.t2); say(g, "Night owl", l + 36, yy + 49 + 66 * (1 - c), 33, C.text); } }); }
    }); g.restore();
  }
}
