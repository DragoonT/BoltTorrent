// story
// One path, "Sent in all": a balloon, a rocket, a planet, a galaxy. The pointer goes along it and each plays its own move (the program's own files, tools/films/trophy.py). Meanwhile the line of the path
// runs on to the third mark, pours into it, and what it brought goes up into the planet as its colour. Beats (seconds of the film; cause -> answer -> settle):
//  0.00 two of four are earned, 5.5 TB, the line is half way to the third, and so is the colour of the planet                                              still
//  1.00 the pointer is on the balloon: it bounces on its cloud (1.75, 2.35) · 2.25 on the rocket: it loops the loop (2.5 to 3.75)
//  3.00 the line runs on, 5.5 to 10 TB; on top the award that comes nearer passes the two before it (3.4, 3.7)
//  4.25 the line is at the mark, its tail runs after it into the mark (4.60), the mark turns to gold and the colour climbs to the top of the planet (the move of this film): 3 of 4; on top all move up one place
//  5.00 the pointer is on the planet: it twirls its ring like a hoop                                                                                           6.6 still but for the ring
//  7.50 on the galaxy, still far off and in the shade: it swallows its own arms (8.4) and gives them back; the pointer goes back over the whole path without a stop, planet 8.0, rocket 8.25, balloon 8.6,
//       and all four play at once, each its own move (the program lets a play come to its end when the pointer has gone)                                      9.1 poster
// 10.95 the line lets go of the mark, the colour sinks: the beginning. 12 s, because a play is a loop of 3 s for the SVG: one that begins 3, 6 or 9 s later is the same drawing
{
  const D = 12, H = 960, X0 = 40, Y0 = 36, WW_ = 1360, WH_ = 888, PAD = 28, BALL = 1, ROCK = 2.25, RUN = 3, HIT = 4.25, POUR = 4.6, PLAN = 5, GAL = 7.5, ROCK2 = 8.25, BALL2 = 8.6, BACK = 10.95, GR = C.card.slice(1), SH_ = "~" + GR;
  // the path
  const TX_ = X0 + PAD, TW_ = WW_ - 2 * PAD, TY_ = 318, TH_ = 578, CELL = TW_ / 4, S = 318, SY = TY_ + 78, LY_ = SY + S + 26, cx = i => TX_ + CELL * (i + .5), DOT = 12, GAP_ = 14, METAL = ["#d99a66", "#c9ced6", "#f2c44f", "#b9d3f2"];
  const NAMES = [["A hundred gigabytes", "17 Jan 2026"], ["Terabyte", "7 Jul 2026"], ["Ten terabytes"], ["A hundred terabytes"]];
  // how far it is: terabytes sent, 5.5 to 10
  const prog = t => smooth(Math.pow(seg(t, RUN, HIT), .92)) * (1 - io(t, BACK + .1, BACK + .62)), V_ = t => 5.5 + 4.5 * prog(t), when = v => { let t = RUN; while (V_(t) < v && t < HIT) t += 1 / 240; return t; };
  const tail = t => smooth(Math.pow(seg(t, HIT - .03, POUR), 1.15)) * (1 - io(t, BACK, BACK + .5)), got = t => spring(t - HIT - .1, 1.5, .86) * (1 - io(t, BACK + .05, BACK + .6)), mine = t => t > HIT && t < BACK + .06;
  const T1 = when(6.3), T2 = when(7.7), OUT = HIT + .3;
  // figures and words, all from the same terabytes
  const STAND = [["5.5 TB"], [when(6.5) - .1, "6.5 TB"], [when(7.5) - .1, "7.5 TB"], [when(8.5) - .1, "8.5 TB"], [when(9.5) - .06, "9.5 TB"], [HIT, "10 TB "], [BACK + .1, "5.5 TB"]], LEFT = [["4.5 TB to go"], [when(6.5) - .1, "3.5 TB to go"], [when(7.5) - .1, "2.5 TB to go"], [when(8.5) - .1, "1.5 TB to go"], [when(9.5) - .06, "512 GB to go"], [HIT + .06, "25 Dec 2026"], [BACK + .1, "4.5 TB to go"]];
  // the hand; which step it is over follows from it, and the plays begin when it gets there
  const HAND = [[-.2, 60, 1080], [BALL, cx(0) + 74, SY + 226, .75, -.12], [ROCK, cx(1) + 82, SY + 226, .62, -.1], [PLAN, cx(2) + 84, SY + 214, .5, -.16], [GAL, cx(3) + 62, SY + 220, .7, -.1], [8.95, cx(0) + 40, SY + 236, 1.2, .03], [9.75, 40, 1090, .7, -.12]], over = q => { const [x, y] = path2(HAND, q); return y > SY - 8 && y < TY_ + TH_ - 8 && x > TX_ ? clamp(Math.floor((x - TX_) / CELL), 0, 3) : -1; };
  const EV = [[]]; for (let f = 0; f < D * 60; f++) { const o = over(f / 60); if (o !== EV[EV.length - 1][1]) EV.push([f / 60, o]); } const lights = [0, 1, 2, 3].map(i => { const l = [[-9, 0]]; for (const [T, o] of EV.slice(1)) if (+(o === i) !== l[l.length - 1][1]) l.push([T, +(o === i), 4.6, 1]); return t => chase(l, t); });
  const tro = (g, ref, x, y, s) => { g.save(); g.translate(x, y); g.scale(s / 100, s / 100); g.drawImage({ href: "trophy:" + ref }, 0, 0, 100, 100); g.restore(); };
  // in its colours as high as it has come, the rest in the shade
  const rising = (g, key, x, y, s, k) => { const h = s * (.08 + .84 * k); if (k < .995) clip(g, x, y - 2, s, s - h + 2, 0, () => tro(g, key + SH_, x, y, s)); clip(g, x, y + s - h - (k < .995 ? 0 : s * .1), s, h + s * .1 + 2, 0, () => tro(g, key, x, y, s)); };
  const level = t => lerp(Math.min(.8, V_(t) / 10), 1, clamp(got(t)));
  film({ title: "The pointer passes along a path of four trophies: a balloon bounces on a cloud, a rocket loops the loop, a planet twirls its ring, a galaxy swallows its own arms. The line of the path runs on to the third mark, and the planet gets its colour. On top stand the nearest awards.", w: FW, h: H, dur: D, calm: 9.1, rest: true, tol: .3, draw(g, t) { ground(g, H, () => {
    shade(g, X0, Y0, WW_, WH_, 34, "40,43,0", .42, 12, 5, 2.6); rr(g, X0, Y0, WW_, WH_, 34, C.win); rr(g, X0 + 1, Y0 + 1, WW_ - 2, WH_ - 2, 33, null, { line: C.edge, lw: 2 });
    nearest(g, t); path(g, t);
    ptr(g, t, HAND, { s: 2.9, show: q => q > .1 && q < 9.8 });
  }); } });
  // ---- the path of one thing
  function path(g, t) {
    rr(g, TX_, TY_, TW_, TH_, 30, C.card); rr(g, TX_ + 1, TY_ + 1, TW_ - 2, TH_ - 2, 29, null, { line: C.line, lw: 2 });
    say(g, "Sent in all", TX_ + 32, TY_ + 58, 38, C.text, { w: 600 }); fig(g, STAND, t, TX_ + 32 + wd(g, "Sent in all", 38, 600) + 20, TY_ + 58, 38, C.t2); fig(g, [["2 of 4"], [HIT + .12, "3 of 4"], [BACK + .1, "2 of 4"]], t, TX_ + TW_ - 32, TY_ + 58, 36, C.t2, { al: "right" });
    // under the pointer a step is in light
    lights.forEach((l, i) => { const k = clamp(l(t)); if (k > .01) rr(g, cx(i) - CELL / 2 + 6, SY - 8, CELL - 12, TY_ + TH_ - SY - 2, 24, mix(C.card, "#303137", k)); });
    // the line: what is behind is grey, what is walked now is lemon
    const d = DOT + GAP_, line = (a, b, c) => { if (b - a > .6) rr(g, a, LY_ - 3.5, b - a, 7, 3.5, c); }, A = cx(1) + d, B = cx(2) - d, head = lerp(A, B, (V_(t) - 1) / 9), q = tail(t);
    line(cx(0) + d, cx(1) - d, C.t3); line(cx(2) + d, cx(3) - d, C.line2); line(A, B, C.line2); const from = lerp(A, B + 6, q); if (q > 0) line(A, Math.min(B, from), C.t3); if (q < .995) line(from, Math.max(from, head), LEMON);
    // the marks: a ring until it is reached, then its metal. The third one swells with what pours into it
    const mark = (i, full, z, c) => turned(g, cx(i), LY_, 0, z, z, () => { rr(g, -DOT, -DOT, 2 * DOT, 2 * DOT, DOT, full ? c : i === 2 ? C.t2 : mix(C.card, C.t3, .5)); if (!full) rr(g, -DOT + 4, -DOT + 4, 2 * DOT - 8, 2 * DOT - 8, DOT - 4, C.card); }), beat = T => { const w = t - T; return w < -.05 || w > .8 ? 0 : w < 0 ? smooth(w / .05 + 1) : Math.exp(-6.5 * w) * Math.cos(15 * w); };
    mark(0, 1, 1, METAL[0]); mark(1, 1, 1, METAL[1]); mark(3, 0, 1); mark(2, 0, 1); { const k = spring(t - HIT + .03, 3, .62) * (1 - io(t, BACK, BACK + .16)); if (k > .01) { const z = clamp(k, 0, 1.2) * (1 + .5 * beat(POUR - .02)); turned(g, cx(2), LY_, 0, z, z, () => rr(g, -DOT, -DOT, 2 * DOT, 2 * DOT, DOT, mix(LEMON, METAL[2], io(t, POUR - .05, POUR + .3)))); } }
    // the trophies: a play begins with the picture it stands on and ends in it
    const plays = (key, T, i, T2_, same) => tro(g, t >= T && t < T + 3 ? `${key}_play@${T}` : t >= T2_ && t < T2_ + 3 ? `${key}_play@${same ? T : T2_}` : key, cx(i) - S / 2, SY, S);
    plays("up_100g", BALL, 0, BALL2); plays("up_1t", ROCK, 1, ROCK2, 1);
    if (t >= PLAN && t < PLAN + 6) tro(g, "up_10t_play@" + PLAN, cx(2) - S / 2, SY, S); else { const z = 1 + .075 * beat(POUR + .02); turned(g, cx(2), SY + S / 2, 0, z, z, () => rising(g, "up_10t", -S / 2, -S / 2, S, level(t))); }
    if (t >= GAL && t < GAL + 3) tro(g, `up_100t_play${SH_}@${GAL}`, cx(3) - S / 2, SY, S); else tro(g, "up_100t" + SH_, cx(3) - S / 2, SY, S);
    NAMES.forEach(([n, day], i) => { say(g, n, cx(i), LY_ + 58, 31, i < 3 ? C.text : C.t3, { al: "center" }); if (day) say(g, day, cx(i), LY_ + 101, 31, C.t3, { al: "center", w: 400 }); }); fig(g, LEFT, t, cx(2), LY_ + 101, 31, s => /go/.test(s) ? C.text : C.t3, { al: "center", w: 400 });
  }
  // ---- on top: the nearest awards. Cards in three places; who comes nearer passes the others, who is earned goes, and all move up
  function nearest(g, t) {
    const Y = 118, CH_ = 178, G_ = 20, CW_ = (TW_ - 2 * G_) / 3, xs = p => TX_ + p * (CW_ + G_), mv = (T, i = 0) => spring(t - T - i * .06, 1.7, .84), on = t < BACK; say(g, "Nearest", TX_ + 4, 94, 38, C.text, { w: 600 });
    const frame = x => { rr(g, x, Y, CW_, CH_, 28, C.card); rr(g, x + 1, Y + 1, CW_ - 2, CH_ - 2, 27, null, { line: C.line, lw: 2 }); };
    const words = (x, y, key, n, k, foot) => { rising(g, key, x + 20, Y + y + 22, 134, Math.min(.8, k)); say(g, n, x + 172, Y + y + 66, 34, C.text, { w: 600 }); meterBar(g, x + 172, Y + y + 92, CW_ - 200, k, LEMON, 9, C.track); fig(g, foot, t, x + 172, Y + y + 136, 32, C.t2, { w: 400 }); };
    const card_ = (p, lift, fn) => { const x = xs(p); if (lift > .02) { g.save(); g.shadowColor = `rgba(0,0,0,${.45 * lift})`; g.shadowBlur = 34; g.shadowOffsetY = 12; rr(g, x, Y, CW_, CH_, 28, C.card); g.restore(); } frame(x); fn(x); };
    clip(g, TX_ - 2, Y - 40, TW_ + 4, CH_ + 80, 0, () => {
      const up = on ? mv(OUT) : 0;
      if (t > OUT - .02 && t < BACK + .5) card_(on ? 3 - mv(OUT, 3) : 2, 0, x => clip(g, x, Y, CW_, CH_, 28, () => words(x, -CH_ * io(t, BACK, BACK + .42), "down_1t", "Full pantry", .53, [["478 GB to go"]])));
      card_(1 + mv(T1) * (on ? 1 : 0) - (on ? mv(OUT, 2) : 0), 0, x => words(x, 0, "night_owl", "Night owl", 19 / 30, [["11 nights to go"]]));
      card_((on ? mv(T2) - mv(OUT, 1) : 0), 0, x => words(x, 0, "streak_30", "Marathon", 23 / 30, [["7 days to go"]]));
      if (on ? up < .999 : true) { const p = on ? 2 - mv(T1) - mv(T2) - 1.06 * mv(OUT) : 2, lift = on ? io(t, T1 - .12, T1 + .05) * (1 - io(t, T2 + .3, T2 + .55)) : 0; if (on) card_(p, lift, x => words(x, 0, "up_10t", "Ten terabytes", V_(t) / 10, LEFT)); else { if (t >= BACK + .5) frame(xs(2)); clip(g, xs(2), Y, CW_, CH_, 28, () => words(xs(2), CH_ * (1 - io(t, BACK, BACK + .42)), "up_10t", "Ten terabytes", V_(t) / 10, LEFT)); } }
    });
  }
}
