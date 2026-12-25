// fold
"use strict";
// Two boxes become one. The VPN file leaves the second container for the config folder of BoltTorrent, and the box it was in has nothing left to do: it goes into the first one like a drawer.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 2.8.1: the torrents' pieces go from bolttorrent through a VPN client to the outside                                                   still
//  1.50 the sign turns to 2.8.2 and the file is lifted out, 2.00 it lies in config (felt) · 1.80 the empty box slides into the first one, which grows by it (the move of this film)
//  2.35 the line for compose.yaml · until the VPN answers not one piece leaves, 3.25 it answers: they go, and the log says so                  4.0 still
//  7.25 the sign turns back: the drawer opens, the file goes home                                                                             9.0
{
  const D = 9, TURN = 1.5, SHUT = 1.8, LINE_ = 2.35, STOP = 1.62, UP_ = 3.25, HOME = 7.25, Y0 = 30, BW1 = PHONE ? U : 236, BH1 = 92, BW2 = PHONE ? U : 306, BH2 = 126, VW = PHONE ? U : 176, VH = PHONE ? 54 : BH1, SLOT = PHONE ? [U - 16 - 93, 27] : [16, 63], H = PHONE ? 224 : 162;
  const VX = PHONE ? 0 : 306, VY = PHONE ? Y0 + BH1 + 34 : Y0, AX = 252, AY = Y0 + BH1 / 2, STEP = 25, V = STEP * 72 / D, CW = 93, CH = 27;   // the lane: down at AX on a phone, to the right at AY else
  const k1 = (t, T, back, f, z) => spring(t - T, f, z) - spring(t - back, f, z), gone = t => k1(t, SHUT, HOME + .12, 1.75, .86), grown = t => k1(t, SHUT + .14, HOME + .06, 1.9, .74), sent = t => t < 5 ? smooth(Math.pow(seg(t, TURN + .04, TURN + .5), .85)) : 1 - smooth(Math.pow(seg(t, HOME + .3, HOME + .78), .85));
  const box = (g, x, y, w, h, a) => { lifted(g, x, y, w, h, 14, C.card, a, { b: 14, dy: 4 }); rr(g, x + .5, y + .5, w - 1, h - 1, 13.5, null, { line: NIGHT ? C.line2 : C.line2, lw: 1 }); };
  // the pieces: one dashed line; an edge that runs with them, in a gap between two, says where the last or the first of them is
  const gap = (t, x) => { const q = V * t; return x - ((((x - q) % STEP) + STEP) % STEP); }, from_ = PHONE ? Y0 + BH1 - 20 : BW1 - 20, out2 = PHONE ? Y0 + BH2 : BW2;
  function lane(g, t) {
    const end = PHONE ? H + 20 : U + 20, tail = gap(STOP, from_ + 26) + V * (t - STOP), head = gap(UP_, out2 - 4) + V * (t - UP_), part = (a0, a1) => { a1 = Math.min(a1, end); if (a1 - a0 < .5) return;
    g.save(); g.beginPath(); PHONE ? g.rect(AX - 6, a0, 12, a1 - a0) : g.rect(a0, AY - 6, a1 - a0, 12); g.clip(); g.lineCap = "butt"; g.lineWidth = 6; g.strokeStyle = C.acc; g.setLineDash([13, STEP - 13]); g.lineDashOffset = -(V * t + 6); g.beginPath(); PHONE ? (g.moveTo(AX, 0), g.lineTo(AX, end)) : (g.moveTo(0, AY), g.lineTo(end, AY)); g.stroke(); g.restore(); };
    if (t < STOP || t > 6.5) part(from_, end); else { part(tail, end); if (t > UP_) part(from_, head); }
  }
  const chip = (g, x, y, z, up) => turned(g, x + CW / 2, y, 0, z, z, () => { if (up > .02) lifted(g, -CW / 2, -CH / 2, CW, CH, 8, C.acc, up, { b: 10, dy: 5 }); rr(g, -CW / 2, -CH / 2, CW, CH, 8, C.acc); icon(g, "file-lock", -CW / 2 + 15, 0, 14, C.onacc, { lw: 2 }); say(g, "vpn.conf", -CW / 2 + 26, 4.6, 13, C.onacc, { w: 600 }); });
  inner({ title: "In 2.8.1 a home server needs two containers: bolttorrent and a VPN client, and every piece goes through both. In 2.8.2 the file vpn.conf moves into the config folder of BoltTorrent, and the second box slides into the first and is gone. No piece leaves until the VPN answers, then all of them go through it.", dur: D, calm: 5.4, h: H, draw(g, t) {
    const v = gone(t), b = grown(t), s = sent(t), land = thud(t, TURN + .47, 0, 1.6) + thud(t, SHUT + .34, 0, 2.2), w = lerp(BW1, BW2, b), h = lerp(BH1, BH2, b), q = clamp(v);
    fig(g, [["2.8.1"], [TURN, "2.8.2"], [HOME, "2.8.1"]], t, 1, 15, 14, C.pageText, { w: 600, d: .3 }); fig(g, [["two containers"], [TURN + .04, "one container"], [HOME + .04, "two containers"]], t, 45, 15, 13, C.pageGrey);
    lane(g, t);
    // the second box: a drawer under the first
    if (q < .995) { const x = VX - (PHONE ? 0 : (VX + VW - BW1 + 14) * v), y = VY - (PHONE ? (VY + VH - Y0 - BH1 + 14) * v : 0); g.save(); if (PHONE) { g.beginPath(); g.rect(-30, Y0 + BH1 / 2, U + 60, H); g.clip(); } else { g.beginPath(); g.rect(BW1 / 2, 0, U, H + 20); g.clip(); } box(g, x, y, VW, VH, .35 * (1 - q)); icon(g, "shield-check", x + 24, y + 27, 17, C.t2, { lw: 2 }); say(g, "VPN client", x + 41, y + 31.8, 14, C.text, { w: 600 }); rr(g, x + SLOT[0] + .5, y + SLOT[1] - 13, CW - 1, CH - 1, 7.5, null, { line: C.line2, lw: 1 }); g.restore(); }
    // BoltTorrent's own box, and in it the folder
    g.save(); g.translate(PHONE ? 0 : -land * .8, PHONE ? -land * .8 : 0); box(g, 0, Y0, w, h, .5); mark(g, 25, Y0 + 27, 18); say(g, "bolttorrent", 41, Y0 + 31.8, 14, C.text, { w: 600 });
    const on = t < UP_ - .02 && t > STOP ? 0 : 1, lit = t < 2.5 ? 1 - io(t, STOP, STOP + .12) : io(t, UP_, UP_ + .14), px = w - 20, pop = 1 + .7 * Math.sin(Math.PI * seg(t, UP_, UP_ + .3)); turned(g, px, Y0 + 27, 0, pop, pop, () => rr(g, -4, -4, 8, 8, 4, mix(NIGHT ? C.amber : "#c98a1b", NIGHT ? LEMON : "#141414", lit)));
    icon(g, s > .75 ? "folder-open" : "folder", 25, Y0 + 63 + land, 17, C.t2, { lw: 2 }); say(g, "config", 41, Y0 + 67.6 + land, 13.4, C.t2);
    const m = out(t, LINE_, LINE_ + .4) * (1 - into(t, HOME, HOME + .16)); if (m > .01) clip(g, 14, Y0 + 90, (BW2 - 20) * m, 26, 0, () => { say(g, "BOLTTORRENT_VPN:", 16, Y0 + 107, PHONE ? 12.6 : 12.8, C.text, { w: 600 }); say(g, "/config/vpn.conf", 16 + wd(g, "BOLTTORRENT_VPN: ", PHONE ? 12.6 : 12.8, 600), Y0 + 107, PHONE ? 12.6 : 12.8, C.t2); }); g.restore();
    // the file on its way: up out of one box, down into the other
    const hx = VX + SLOT[0], hy = VY + SLOT[1], tx = 92, ty = Y0 + 63, arc = Math.sin(Math.PI * s), z = 1 + .1 * arc; chip(g, lerp(hx, tx, s) + (PHONE ? 14 * arc : 0) - (PHONE ? 0 : land * .8 * (s > .99 ? 1 : 0)), lerp(hy, ty, s) - (PHONE ? 0 : 9 * arc) + (s > .99 ? land : 0), z, arc);
    // what the server writes into its log
    const say_ = (i, T, str) => { const a = out(t, T, T + .3) * (1 - into(t, HOME, HOME + .14)); if (a > .02) { const x = PHONE ? 2 : BW2 + 22, y = PHONE ? Y0 + BH2 + 34 + 21 * i : AY + 34 + 21 * i; g.save(); g.globalAlpha *= a; say(g, str, x, y + 7 * (1 - a), PHONE ? 12.6 : 13.2, i ? C.pageGrey : C.pageText); g.restore(); } }; say_(0, UP_ + .06, "VPN: the torrents go through vpn"); say_(1, UP_ + .34, "VPN: others see 198.51.100.7");
  } });
  Object.assign(FILM, { tol: .25, rest: true });
}
