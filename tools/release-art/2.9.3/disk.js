// story
"use strict";
// Two drives, and under them the line at the bottom of the window: whatever goes on above, a deletion, space being reserved, a check, a move, the line says it. A press, and the line itself grows into the list: its sign, its
// figure and its number of those that wait each go to their place in it. When the first one is over, the next one rises out of the queue and is the one that moves.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 a torrent is on its way from D: to E:, three wait: "Moving · 39% · 3 waiting"                                             still
//  1.25 the line is pressed and grows into the list (the move of this film)                                                       1.9 still, 2.9 the poster
//  4.50 the first one is over: the next rises from the queue (5.0), one waits less                                                still
//  6.00 pressed again: the list goes back into the line; the last ones move over (7.7), the disk rests, and the line is gone
//  8.25 Deleting on E:, 9.00 Reserving space on D:, 10.00 Checking, 11.00 Moving: the beginning                                    12.5
{
  const D = 12.5, H = 960, OPEN = 1.25, NEXT = 4.5, SHUT = 6, DEL = 8.25, RES = 9, CHK = 10, MOV = 11, X0 = 40, PW = 668, PY_ = 34, PH_ = 786, BX_ = 30, BIG = [146, 366], SMALL = [596, 152], SW = 190, SY = 846, SH_ = 84, S = 1360 / 436, MIDY = SY + 42, F = { fam: "Inter", w: 500, track: -.004 }, LBOT = 826, LX_ = 40, LW_ = 436, t2 = C.t2;
  const t_ = (g, s, x, y, z, c, o = {}) => txt(g, s, x, y, z, c, { ...F, ...o }), jolt = (t, T, a, f = 24, z = 10) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T));
  const JOB = [{ n: "Blender Open Movies 4K", s: "Blender Open Movies 4K", gb: 60, art: "lakes", from: 0, to: NEXT }, { n: "Sintel 4K", s: "Sintel 4K", gb: 4.4, art: "dunes", from: NEXT + .15, run: 5.1, to: 6.65 }, { n: "Godot 4.5 — demo projects", s: "Godot 4.5", gb: 1.7, art: "planes", from: 6.75, to: 7.15 }, { n: "Big Buck Bunny 60fps", s: "Bunny", gb: .85, art: "town", from: 7.25, to: 7.6 }];
  // how much of torrent i is on E:; it stands while the list opens, moves up or closes, so no figure changes on its way
  const moved = (i, t) => { if (t > RES && t <= MOV) return 0; if (i === 0) return t < OPEN ? .39 + .0144 * t : t < 1.9 ? .408 : t < 3.6 ? lerp(.408, .45, seg(t, 1.9, 3.6)) : t < NEXT ? lerp(.45, 1, ei(seg(t, 3.6, NEXT))) : t < MOV ? 1 : .39 * smooth(seg(t, MOV + .1, D - .35)); if (t > MOV) return 0; return i === 1 ? (t < SHUT ? .55 * seg(t, JOB[1].run, SHUT) : lerp(.55, 1, smooth(seg(t, SHUT + .32, JOB[1].to)))) : smooth(seg(t, JOB[i].from, JOB[i].to)); };
  const nowI = t => t < NEXT + .15 || t > MOV ? 0 : t < 6.72 ? 1 : t < 7.22 ? 2 : 3;
  // ---- the drives
  const slot = i => i === 0 ? [BX_, BIG[0], PW - 2 * BX_, BIG[1]] : [BX_ + (i - 1) * (SW + 19), SMALL[0], SW, SMALL[1]];
  const pic_ = (g, i) => { const [x, y, w, h] = slot(i); g.save(); g.translate(x, y - (w - h) * (i ? .5 : .62)); g.scale(w / 100, w / 100); if (JOB[i].art === "planes") rr(g, -2, -2, 104, 104, 0, "#4a35b8"); ART[JOB[i].art](g, 99); g.restore(); };
  // the part of a torrent from a to b (shares of its width), and its name, whole while a part of it is there: k of it has come up from behind an edge
  function piece(g, i, a, b, edge = 0) { if (b - a < .002) return; const [x, y, w, h] = slot(i); clip(g, x + w * a, y, w * (b - a), h, 0, () => clip(g, x, y, w, h, 18, () => pic_(g, i))); if (edge) rr(g, x + w * edge - 3.5, y - 6, 7, h + 12, 3.5, LEMON); }
  function name_(g, i, k) { if (k < .01) return; const [x, y, w, h] = slot(i), z = i ? 34 : 38; clip(g, x - 4, y + h + 8, w + 8, 54, 0, () => t_(g, JOB[i].s, x + 2, y + h + 44 + 56 * (1 - k), z, C.text, { w: 600 })); }
  function drive(g, t, e) {
    const x = X0 + e * (PW + 24); shade(g, x, PY_, PW, PH_, 42, "40,43,0", .4, 12, 5, 2.4); rr(g, x, PY_, PW, PH_, 42, C.card); clip(g, x, PY_, PW, PH_, 42, () => { g.save(); g.translate(x, 0); icon(g, "hard-drive", BX_ + 26, 92, 50, t2); t_(g, e ? "E:" : "D:", BX_ + 66, 110, 52, C.text, { fam: "InterDisplay", w: 600 });
      const scan = CHK + .08 < t && t < CHK + .95 ? smooth(seg(t, CHK + .08, CHK + .9)) : t < CHK + .5 ? 0 : 1, sx = BX_ - 12 + (PW - 2 * BX_ + 24) * scan;
      for (let i = 0; i < 4; i++) OWN[e * 4 + i](() => {
        const [a, b, w, h] = slot(i), p = moved(i, t); rr(g, a, b, w, h, 18, mix(C.card, C.text, .055));
        const there = p < .998 && p > .002 ? p : 0, J = JOB[i];
        if (!e) { if (t > RES && t < CHK + .95) { const k = smooth(seg(t, RES + .08 + .1 * i, RES + .5 + .1 * i)); clip(g, a, b, w * k, h, 18, () => { g.fillStyle = mix(C.card, C.text, .2); g.fillRect(a, b, w, h); }); }
          if (t < RES || t > CHK + .95) piece(g, i, p, 1); else if (t > CHK) piece(g, i, 0, clamp((sx - a) / w)); name_(g, i, t < RES ? 1 - io(t, J.to - .05, J.to + .2) : out(t, CHK + .3 + .13 * (i || 1), CHK + .6 + .13 * (i || 1))); }
        else if (t < DEL + .75) { const T = DEL + .1 + .11 * (3 - i), k = ei(seg(t, T, T + .24)); if (k > 0 && k < 1) turned(g, a + w / 2, b + h / 2, 0, 1 - k, 1 - k, () => { g.translate(-a - w / 2, -b - h / 2); clip(g, a, b, w, h, 18, () => pic_(g, i)); }); if (k <= 0) piece(g, i, 0, p, there); name_(g, i, (i ? out(t, J.from, J.from + .3) : 1) * (1 - io(t, T, T + .22))); }
        else if (t > MOV) { piece(g, i, 0, p, there); if (!i) name_(g, 0, out(t, MOV + .1, MOV + .45)); }
      });
      if (!e && t > CHK + .02 && t < CHK + .97) { const k = io(t, CHK + .02, CHK + .1) * (1 - io(t, CHK + .88, CHK + .97)); rr(g, sx - 4, 134 + 313 * (1 - k), 8, 626 * k, 4, LEMON); } g.restore(); });
  }
  // ---- the line. Its right end stands still, its words change
  const WORDS = [["Moving"], [8, "Deleting"], [RES, "Reserving space"], [CHK, "Checking"], [MOV, "Moving"]], SIGNS = [[0, "fill/folder-input", C.text], [8, "fill/trash", C.text], [RES, "fill/hard-drive", C.text], [CHK, "fill/scan-search", C.text], [MOV, "fill/folder-input", C.text]], LZ = 38, LY = MIDY + 13, LR = X0 + CWID() - 176;
  function CWID() { return 1360; }
  // looked at on one grid of moments everywhere, so that the line and the list never say two things
  const fol = (fn, a, b) => { const l = [[fn(a)]]; for (let n = Math.ceil(a * 15 + .01); n / 15 <= b; n++) { const s = fn(n / 15); if (s !== (l.length > 1 ? l[l.length - 1][1] : l[0][0]) && !/^1\d{3} MB/.test(s)) l.push([n / 15, s]); } const e = fn(b); if (e !== (l.length > 1 ? l[l.length - 1][1] : l[0][0])) l.push([b, e]); return l; };
  const share_ = t => t < 8 ? moved(nowI(t), t) : t < RES ? smooth(seg(t, DEL + .1, DEL + .68)) : t < CHK ? smooth(seg(t, RES + .08, RES + .85)) : t < MOV ? smooth(seg(t, CHK + .08, CHK + .9)) : moved(0, t), PCT = fol(T => pct(share_(T)), 0, D - .02);
  const WAITS = [["3 waiting"], [NEXT + .15, "2 waiting"], [6.72, "1 waiting"], [7.22, ""], [MOV + .22, "3 waiting"]], w_ = (g, s, z = LZ) => s ? wide(g, s, z, 500, "Inter", -.004) : 0;
  const eased = (g, l, t) => { const [now, was, q] = saysAt(l, t); return lerp(w_(g, was), w_(g, now), smooth(now && was && w_(g, now) > w_(g, was) ? q / .12 : (q - .08) / .24)); };
  const lineAt = (g, t) => { const c = w_(g, "3 waiting") * (1 - io(t, 7.34, 7.56) + io(t, MOV + .02, MOV + .24)), k = c / w_(g, "3 waiting"), d = w_(g, " · "), xw = LR - c, wp = w_(g, "39%") + 5 + w_(g, "0") * [0, 1, 2, 3, 4].reduce((m, j) => { const v = share_(Math.max(0, t - j * .035)); return m + (smooth(seg(v, .9, .99)) - 1 + smooth(seg(v, .05, .1))) / 5; }, 0), xp = xw - wp - d * k, a = eased(g, WORDS, t); return { xw: LR - w_(g, "3 waiting"), xp, wp, d, k, x: xp - d - a, a }; };
  // a figure that turns while it changes slowly, and only changes while it runs
  const quick = (g, l, t, x, y, z, c, al) => { let i = 0; while (i + 1 < l.length && t >= l[i + 1][0]) i++; const slow = i && l[i][0] - (i > 1 ? l[i - 1][0] : -1) > .4, now = i ? l[i][1] : l[0][0]; if (slow && t - l[i][0] < .3) odo(g, [[i > 1 ? l[i - 1][1] : l[0][0]], [l[i][0], now]], t, x, y, z, c, { ...F, al, d: .24, lag: .02 }); else num(g, now, x, y, z, c, { ...F, al }); };
  function strip(g, t) {
    shade(g, X0, SY, 1360, SH_, 28, "40,43,0", .4, 12, 5, 2.4); rr(g, X0, SY, 1360, SH_, 28, C.win); rr(g, X0 + 1, SY + 1, 1358, SH_ - 2, 27, null, { line: C.edge, lw: 2 }); clip(g, X0, SY, 1360, SH_, 28, () => {
      icon(g, "users", X0 + 48, MIDY, 38, C.t3); t_(g, "peers 42", X0 + 78, LY, LZ, C.t3); icon(g, "scroll-text", X0 + 1360 - 122, MIDY, 36, C.t3); t_(g, "Log", X0 + 1360 - 94, LY, LZ, C.t3);
      const off = 110 * (into(t, 7.75, 7.98) - (t > DEL - .1 ? out(t, DEL - .05, DEL + .28) : 0)), L = lineAt(g, t), pr = Math.max(press(t, OPEN), press(t, SHUT)), hot = clamp(io(t, OPEN - .22, OPEN - .08) - io(t, SHUT + .35, SHUT + .6)), m = (L.x - 60 + LR) / 2; if (off > 109) return;
      turned(g, m, MIDY + off, 0, 1 - .05 * pr, 1 - .05 * pr, () => { g.translate(-m, -MIDY); if (hot > .01) rr(g, L.x - 72, MIDY - 33, LR - L.x + 92, 66, 14, mix(C.win, C.text, .12 * hot)); sign(g, SIGNS, t, L.x - 34, MIDY, 40); fig(g, WORDS, t, L.xp - L.d, LY, LZ, C.text, { ...F, al: "right" });
        t_(g, "·", L.xp - L.d + w_(g, " "), LY, LZ, t2); quick(g, PCT, t, L.xp + L.wp - 2, LY, LZ, C.text, "right"); if (L.k > .02) { g.save(); g.globalAlpha *= clamp(L.k * 5 - 4); t_(g, "·", L.xw - L.d + w_(g, " "), LY, LZ, t2); fig(g, WAITS, t, LR, LY, LZ, C.text, { ...F, al: "right" }); g.restore(); } }); });
  }
  // ---- the list, in the program's pixels, its lower left corner at 0,0
  const HI = 254, R0 = -98, say_ = (g, s, x, y, z, c, o = {}) => say(g, s, x, y, z, c, { track: -.002, ...o });
  const of_ = fn => [fol(T => fn(0, T), 0, NEXT), fol(T => fn(1, T), NEXT + .15, SHUT + .5)], DONE = of_((i, T) => moved(i, T) > 0 ? by(JOB[i].gb * moved(i, T)) : "0 B"), LEFTS = of_((i, T) => eta(JOB[i].gb * (1 - moved(i, T)), 140)), P1 = of_((i, T) => pct(moved(i, T)));
  // what a card says under its name, y is the card's upper edge
  function card(g, t, i, y, o = {}) {
    const p = moved(i, t); if (!o.noName) say_(g, JOB[i].n, 43, y + 23.3, 13.5, C.text); if (!o.noPct) quick(g, P1[i], t, LW_ - 16, y + 23.3, 13.5, C.text, "right");
    const base = y + 42.5; say_(g, "D: → E: ·", 43, base, 12.5, t2, { w: 400 }); const a = 43 + wd(g, "D: → E: · ", 12.5, 400, "Inter", -.002); quick4(g, DONE[i], t, a, base); const [d] = saysAt(DONE[i], t), wdn = tnumW(g, d, 12.5, 400); say_(g, `of ${by(JOB[i].gb)} · 140 MB/s`, a + Math.max(wdn + 1.5, wd(g, d, 12.5, 400, "Inter", 0) + 3.4), base, 12.5, t2, { w: 400 });
    const l = saysAt(LEFTS[i], t)[0]; say_(g, l, LW_ - 16, base, 12.5, t2, { w: 400, al: "right" }); say_(g, i ? "Sintel 2160p.mkv" : "Tears of Steel 2160p.mkv", 43, y + 60, 12, C.t3, { w: 400 }); meterBar(g, 43, y + 75, LW_ - 59, p, mix(C.up, C.text, .9), 4, mix(C.up, C.text, .11));
  }
  const quick4 = (g, l, t, x, y) => say_(g, saysAt(l, t)[0], x, y, 12.5, t2, { w: 400, track: 0 });
  // how the list stands: 0 it is the line, 1 it is open; its plate, and where its lower edge would be
  function stand(g, t) {
    const kS = smooth(seg(t, SHUT + .05, SHUT + .42)); if (t < OPEN + .04 || kS >= 1) return null; const k = t < SHUT ? spring(t - OPEN - .05, 1.75, .84) : 1 - kS, q = clamp(k), L = lineAt(g, t), a = spring(t - NEXT - .14, 1.6, .88), h = HI - 30 * a;
    const kx = clamp(spring(t - OPEN - .05, 2.3, .9)) * (t < SHUT ? 1 : 1 - smooth(seg(t, SHUT + .2, SHUT + .42))), px = lerp(L.x - 72, LX_, kx), pw = lerp(LR - L.x + 92, LW_ * S, kx), pb = lerp(MIDY + 33, LBOT, clamp(q * 1.6)), ph = lerp(66, h * S, k), py = pb - ph;
    return { k, q, L, a, h, kx, px, pw, pb, ph, py, whole: q > .985 && t > OPEN + .3 && t < SHUT, zero: py + h * S - 35 * S * (1 - q) };
  }
  function list_(g, t) {
    const at_ = stand(g, t); if (!at_) return; const { q, a, h, px, pw, ph, py, whole, zero } = at_, bg = mix(C.up, C.card, .35);
    shade(g, px, py, pw, ph, lerp(14, 42, q), "0,0,0", .5 * q, 16, 7, 2.6); rr(g, px, py, pw, ph, lerp(14, 42, q), bg);
    clip(g, px, py, pw, ph, lerp(14, 42, q), () => { g.save(); g.translate(px, zero); g.scale(S, S);
      say_(g, "What the disk is doing", 16, -h + 26.5, 14, C.text, { w: 600, track: -.006 }); icon(g, "x", LW_ - 23, -h + 21, 13, C.t3);
      // the one that is over goes up behind the head, the next one comes out of the queue
      const top = -h + 35; clip(g, 0, top, LW_, 90, 0, () => { if (a < .97) { g.save(); g.translate(0, -100 * a); icon(g, "fill/folder-input", 24, top + 19, 16, t2, { a: whole || t > NEXT && t < SHUT ? 1 : 0 }); card(g, t, 0, top, { noPct: !whole }); g.restore(); } });
      const line_ = -128; g.fillStyle = C.line; g.fillRect(0, -129 + 30 * a, LW_, 1); say_(g, "Then to E:", 16, -106.6 + 30 * a, 12, C.t3, { w: 600 }); num(g, a > .5 ? "2" : "3", 16 + wd(g, "Then to E: ", 12, 600, "Inter", -.002) + 4, -106.6 + 30 * a, 12, C.t3, { fam: "Inter", w: 400, track: 0 });
      for (const i of [2, 3]) OWN[i](() => { const y = R0 + 30 * (i - 1); fig(g, [[String(i)], [NEXT + .3 + .06 * (i - 2), String(i - 1)]], t, 24, y + 19.6, 13, C.t3, { ...F, al: "center" }); say_(g, JOB[i].n, 43, y + 19.6, 13, C.text); say_(g, by(JOB[i].gb), LW_ - 16, y + 19.6, 13, C.t3, { al: "right", w: 400 }); });
      { const up = lerp(R0, top, a), lift = Math.sin(Math.PI * clamp(a)), hh = lerp(30, 84, a); if (a <= .001) { say_(g, "1", 24, R0 + 19.6, 13, C.t3, { al: "center" }); say_(g, JOB[1].n, 43, R0 + 19.6, 13, C.text); say_(g, "4.4 GB", LW_ - 16, R0 + 19.6, 13, C.t3, { al: "right", w: 400 }); }
        else { if (lift > .02) rr(g, 6 , up + 1, LW_ - 12, hh - 2, 9, mix(bg, C.text, .1 * lift)); clip(g, 0, up, LW_, hh, 0, () => { const b = clamp(a * 2.2 - .8); card(g, t, 1, up - 3.7 * (1 - clamp(a)), { noPct: t >= SHUT }); icon(g, "fill/folder-input", 24, up + lerp(15, 19, a), 16, t2, { a: whole || t < SHUT ? b : 0 }); }); } }
      g.restore(); });
    rr(g, px + 1, py + 1, pw - 2, ph - 2, lerp(13, 41, q), null, { line: mix(bg, C.line2, q), lw: 2 });
  }
  // the line's sign and its figure go along: they are the list's own first line
  function knows(g, t) { const o = stand(g, t); if (!o || o.whole || t > NEXT && t < SHUT) return; const { L, kx, h, zero, px, pw, q } = o, i = t < NEXT ? 0 : 1, c0 = zero + (-h + 35) * S, near = 1 - clamp(q * 6), kx2 = clamp(kx * 2.6); clip(g, 0, 0, FW, H, 0, () => { icon(g, "fill/folder-input", lerp(L.x - 34, px + 24 * S, kx2), lerp(c0 + 19 * S, MIDY, near), lerp(40, 16 * S, kx), mix(C.text, t2, kx)); t_(g, saysAt(P1[i], t)[0], lerp(L.xp + L.wp - 2, px + pw - 16 * S, kx2), lerp(c0 + 23.3 * S, LY, near), lerp(LZ, 13.5 * S, kx2), C.text, { al: "right" }); }); }
  const HOT = [LR - 425, MIDY + 12], REST = [520, SY + 8];
  film({ title: "Two drives, D: and E:, and under them the line at the bottom of BoltTorrent's window: Moving, 39%, 3 waiting. The line is pressed and grows into a list, What the disk is doing: Blender Open Movies 4K moves from D: to E:, and three torrents wait. When the first is over, the next one rises out of the queue. Later the line says Deleting, Reserving space and Checking, as the drives do it.",
    w: FW, h: H, dur: D, calm: 2.9, rest: true, tol: .3, mtol: .5, draw(g, t) { ground(g, H, () => {
      drive(g, t, 0); drive(g, t, 1); list_(g, t); strip(g, t); knows(g, t);
      ptr(g, t, [[-1, ...REST], [OPEN - .08, ...HOT, .8, .1], [2.4, ...REST, .8, .1], [SHUT - .1, ...HOT, .75, -.1], [7.4, ...REST, .8, .1]], { s: 2.4, press: [OPEN, SHUT] });
    }); } });
}
