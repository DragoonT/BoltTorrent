// story
"use strict";
// The question is the bin. Three downloads that nobody will finish are removed; the tick for their files stands there already, and at the press the question itself folds into a bin: its head is the lid. What had come of each
// download, a sheet as full as it got, leaps out of its row and falls in; the lid shuts, and the bin gets as small as the note that says it. Beats (seconds of the film; cause -> answer -> settle):
//  0.00 the list, three unfinished downloads are picked                                                                       still
//  0.75 Del is pressed: the question comes, 1.00 the tick for the files is there already, it only stirs                                          2.2 still, one reads
//  3.00 Move to the Recycle Bin: the question becomes the bin (the move of this film), its lid flies open (3.45)
//  3.50 3.75 4.00 a sheet out of each row, over the rim and down (4.05 4.30 4.55); the bin feels each, the rows close up       4.12 the poster
//  4.75 the lid falls shut      5.10 the bin gets small and is the note "Removed, files in the Recycle Bin: 3"                 6.0 still
//  7.40 the note goes, 7.70 the list runs on to where three others stand picked: the beginning                                 8.5
{
  const D = 9, H = 960, N5 = 5 * TRH, Y0 = 34, KEYY = 872, DEL = .75, TICK = 1.02, PRESS = 3, OPEN = 3.42, OUT = [3.5, 3.75, 4], FLY = .56, SHUT = 4.75, SMALL = 5.12, AWAY = 7.4, RUN = 7.7, MX = RW / 2, one_ = (g, fn) => g.carry ? g.carry(fn) : fn();
  const jolt = (t, T, a, f = 24, z = 9) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T));
  const LIST = [{ n: "Arch Linux", kind: "ISO", size: "1.3 GB", tags: ["Linux"], down: 1, num: "64%", goal: "1 min left", f: .645, now: "↓ 5.1 MB/s" },
    { n: "Europe map", kind: "ZIP", size: "3.9 GB", tags: ["Maps"], down: 1, off: 1, num: "22%", f: .22, now: "Paused", got: "879 MB" }, { n: "Editing lessons", kind: "MKV", size: "6.2 GB", tags: ["Video"], down: 1, off: 1, num: "7%", f: .07, now: "Paused", got: "444 MB" }, { n: "Nature sounds", kind: "FLAC", size: "922 MB", tags: ["Music"], down: 1, off: 1, num: "41%", f: .41, now: "Paused", got: "378 MB" },
    { n: "Harbour at dawn", art: "harbour", size: "4.4 GB", tags: ["Video"], num: "4.8×", goal: "5×", f: .96, now: "↑ 2.2 MB/s" }, { n: "Night drive", art: "night", size: "412 MB", tags: ["Music"], num: "3.5×", goal: "5×", f: .7, now: "↑ 640 KB/s" }, { n: "Alpine lakes", art: "lakes", size: "2.1 GB", tags: ["Photos"], num: "1.3×", goal: "2×", f: .645, now: "↑ 412 KB/s" }, { n: "Red dunes", art: "dunes", size: "1.9 GB", tags: ["Video"], num: "0.6×", goal: "1×", f: .6, now: "↑ 1.1 MB/s" }];
  const gone = (t, i) => i >= 1 && i <= 3 ? spring(t - OUT[i - 1] - .3, 2, .9) : 0;
  function rows(g, t, shift) { let y = shift; LIST.forEach((o, i) => OWN[i](() => { const k = gone(t, i), h = TRH * (1 - k), y1 = y; y += h; if (h < .4 || y1 > N5 || y1 < -TRH) return; clip(g, 0, y1, RW, h, 0, () => at(g, y1, () => one_(g, () => line(g, RW, { show: 1, ...o, t: 0, last: 1, sel: o.got ? 1 : 0, bare: i > 0 && i < 4 && t > OUT[i - 1] && t < RUN ? 1 : 0 })))); g.fillStyle = C.line; g.fillRect(0, y - .5, RW, 1); })); }
  // ---- the question's card and the bin are one outline: four corners, each on its way
  const QW = 372, QH = 262, QX = MX - QW / 2, QY = 7, TOP = 138, BOT = 296, poly = (g, p, r) => { g.beginPath(); p.forEach((c, i) => { const a = p[(i + 3) % 4], b = p[(i + 1) % 4], u = Math.hypot(a[0] - c[0], a[1] - c[1]) || 1, v = Math.hypot(b[0] - c[0], b[1] - c[1]) || 1, q = Math.min(r, u / 2, v / 2), s = [c[0] + (a[0] - c[0]) * q / u, c[1] + (a[1] - c[1]) * q / u], e = [c[0] + (b[0] - c[0]) * q / v, c[1] + (b[1] - c[1]) * q / v]; i ? g.lineTo(...s) : g.moveTo(...s); g.quadraticCurveTo(...c, ...e); }); g.closePath(); };
  const fold = t => spring(t - PRESS - .15, 1.9, .8), LIT = "#e4e5df", LIT2 = "#c9cac3", LIT3 = "#a9aaa3";
  // how the bin stands: it gives way when a sheet lands and gets small in the end
  const dip = t => OUT.reduce((m, T, i) => m + jolt(t, T + FLY - .04, [.05, .035, .045][i]), 0) + jolt(t, SHUT + .14, .035), small = t => ei(seg(t, SMALL, SMALL + .34));
  const inBin = (g, t, fn) => { const d = dip(t), s = 1 - .84 * small(t); g.save(); g.translate(lerp(MX, 78, small(t)), lerp(BOT, 252, small(t))); g.scale(s * (1 + .6 * d), s * (1 - d)); g.translate(-MX, -BOT); fn(); g.restore(); };
  function question(g, t) {
    const k = spring(t - DEL - .06, 2.3, .82), z = .9 + .1 * k, f = clamp(fold(t), 0, 1.1); if (k <= .002) return; const words = 1 - io(t, PRESS + .05, PRESS + .17);
    const L = (a, b) => lerp(a, b, f), P = [[L(QX, MX - 92), L(QY + 40, TOP)], [L(QX + QW, MX + 92), L(QY + 40, TOP)], [L(QX + QW, MX + 72), L(QY + QH, BOT)], [L(QX, MX - 72), L(QY + QH, BOT)]];
    const show = fn => { if (t > PRESS + .5) return fn(); g.save(); g.globalAlpha *= clamp(k * 3); g.translate(MX, QY + QH / 2); g.scale(z, z); g.translate(-MX, -QY - QH / 2); fn(); g.restore(); };
    const paper = mix(C.card, LIT, io(t, PRESS + .17, PRESS + .38)), head = mix(C.card, LIT2, io(t, PRESS + .17, PRESS + .38));
    if (t < SMALL + .34) show(() => inBin(g, t, () => {
      const isBin = t > PRESS + .16; if (!isBin) shade(g, QX, QY, QW, QH, 15, "0,0,0", .5, 16, 7);
      if (isBin) { poly(g, [[P[0][0] + 5, P[0][1] - 13 * f], [P[1][0] - 5, P[1][1] - 13 * f], [P[1][0] - 3, P[1][1] + 12], [P[0][0] + 3, P[0][1] + 12]], 7); g.fillStyle = "#777872"; g.fill(); }
      if (t > OUT[0] - .01 && t < OUT[2] + FLY + .02) sheets(g, t, 1);
      poly(g, P, L(15, 15)); g.fillStyle = paper; g.fill();
      if (f > .3) { const a = clamp((f - .3) / .6); [-46, 0, 46].forEach(x => { const u = x * .8; g.beginPath(); g.moveTo(MX + x - 6, TOP + 28); g.lineTo(MX + x + 6, TOP + 28); g.lineTo(MX + u + 5, TOP + 28 + 112 * a); g.lineTo(MX + u - 5, TOP + 28 + 112 * a); g.closePath(); g.fillStyle = LIT2; g.fill(); }); }
      // the lid: the head of the card. It flies open round its right end and falls shut
      const open = spring(t - OPEN + .1, 2.3, .55) - ei(seg(t, SHUT, SHUT + .16)), lw = L(QW, 208), lh = L(55, 20), ly = L(QY, TOP - 24), ang = .44 * clamp(open, 0, 1.15) + (t > SHUT + .16 ? -Math.abs(jolt(t, SHUT + .16, .09, 20, 9)) : 0); g.save(); g.translate(MX + lw / 2 - 10 + 124 * clamp(open, 0, 1.1), ly + lh - 14 * open); g.rotate(Math.max(0, ang)); if (f > .5) rr(g, -lw / 2 - 16, -lh - 10 * f, 52, 18, 7, LIT3); rr(g, -lw + 10, -lh, lw, lh, L(15, 8), head); g.restore();
      if (!isBin) { rr(g, QX, QY, QW, QH, 15, C.card); rr(g, QX + .5, QY + .5, QW - 1, QH - 1, 14.5, null, { line: C.line2, lw: 1 }); }
    }));
    if (words > .01 && t < PRESS + .25) show(() => clip(g, QX, QY + (1 - words) * QH / 2, QW, QH * words, 15, () => {
      const x = QX + 20; say(g, "Delete 3 torrents with the files?", x, QY + 34, 18.5, C.text, { w: 600 }); icon(g, "close", QX + QW - 24, QY + 28, 15, C.t2); rr(g, x, QY + 52, QW - 40, 90, 8, C.win, { line: C.line, lw: 1 });
      [1, 2, 3].forEach(i => { const y = QY + 74.5 + 27 * (i - 1); say(g, LIST[i].n, x + 12, y, 13.4, C.text); say(g, LIST[i].got, x + QW - 52, y, 13.2, C.t3, { al: "right", w: 400 }); });
      say(g, "The files go to the Recycle Bin.", x, QY + 166, 13.4, C.t2, { w: 400 }); checkBox(g, x + 9, QY + 188, 1, 1.15 + .22 * Math.sin(Math.PI * seg(t, TICK, TICK + .3))); say(g, "Delete the files too, 1.7 GB", x + 27, QY + 193, 14, C.text, { w: 600 });
      g.fillStyle = C.line; g.fillRect(QX, QY + 210, QW, 1); const p = press(t, PRESS), bw = 186, r = QX + QW - 16, y = QY + 236; turned(g, r - bw / 2, y, 0, 1 - .05 * p, 1 - .05 * p, () => { rr(g, -bw / 2, -17, bw, 34, 9, mix(C.card, C.red, .15 + .09 * io(t, PRESS - .2, PRESS - .06))); say(g, "Move to the Recycle Bin", 0, 4.7, 13.4, C.red, { al: "center", w: 600 }); }); rr(g, r - bw - 82, y - 17, 74, 34, 9, C.up); say(g, "Cancel", r - bw - 45, y + 4.7, 13.4, C.text, { al: "center", w: 600 });
    }));
  }
  // ---- what had come of a download: a sheet, as full as it got. in_: 1 those already over the rim (behind the front of the bin), 0 those on their way up
  function sheets(g, t, in_) { [1, 2, 3].forEach(i => OWN[i](() => { const T = OUT[i - 1], q = (t - T) / FLY; if (q <= 0 || q >= 1 || (q > .55 ? 1 : 0) !== in_) return; const o = LIST[i], y0 = rowAt(T, i) + TRH / 2, x0 = 34, x1 = MX + [-26, 24, -4][i - 1], up = 48, x = lerp(x0, x1, smooth(Math.min(1, q * 1.35))), y = q < .5 ? lerp(y0, up, eo(q / .5)) : lerp(up, TOP + 96, Math.pow((q - .5) / .5, 2)), s = lerp(38, 92, smooth(q / .45)), a = [-.5, .42, -.34][i - 1] * Math.sin(Math.PI * Math.min(1, q)) + [.14, -.12, .08][i - 1] * q;
    turned(g, x, y, a, s / 92, s / 92, () => one_(g, () => { rr(g, -46, -46, 92, 92, 22, "#28405c"); clip(g, -46, -46, 92, 92, 22, () => { g.fillStyle = C.down; g.fillRect(-46, 46 - 92 * o.f, 92, 92 * o.f); }); rr(g, -45, -45, 90, 90, 21, null, { line: C.down, lw: 2.5 }); txt(g, o.kind, 0, 9, 25, "#e8f2ff", { al: "center", w: 600, ...INT }); })); })); }
  const rowAt = (t, i) => { let y = 0; for (let j = 0; j < i; j++) y += TRH * (1 - gone(t, j)); return y; };
  function note(g, t) { const k = spring(t - SMALL - .28, 2.3, .74) - into(t, AWAY, AWAY + .25); if (k < .01) return; const w = lerp(40, 306, clamp(k, 0, 1.06)), y = 246, x = 56; g.save(); g.translate(0, 40 * into(t, AWAY, AWAY + .25)); shade(g, x, y - 20, w, 40, 13, "0,0,0", .5, 9, 4); rr(g, x, y - 20, w, 40, 13, C.up); rr(g, x + .5, y - 19.5, w - 1, 39, 12.5, null, { line: C.line2, lw: 1 }); clip(g, x, y - 20, w, 40, 13, () => { icon(g, "circle-check", x + 22, y, 18, C.acc); say(g, "Removed, files in the Recycle Bin: 3", x + 40, y + 4.8, 13.6, C.text); }); g.restore(); }
  const U = (x, y) => [LX + x * Z, Y0 + y * Z], HAND = [[-1, ...U(366, 296)], [PRESS - .04, ...U(QX + QW - 92, QY + 246), .8, .12], [4.1, ...U(366, 296), .8, -.1]];
  film({ title: "Three unfinished downloads are picked in the list of BoltTorrent, and Del is pressed. The question has the tick at Delete the files too, 1.7 GB, already. Move to the Recycle Bin is pressed, and the question itself becomes a bin: a sheet leaps out of each row, as full as its download was, and falls in. The lid shuts, and a note says: Removed, files in the Recycle Bin: 3.",
    w: FW, h: H, dur: D, calm: 4.12, rest: true, tol: .3, mtol: .6, ptol: 2.4, draw(g, t) { ground(g, H, () => {
      const kp = io(t, DEL - .09, DEL) * (1 - io(t, DEL + .08, DEL + .3)); inZ(g, FW / 2, KEYY, 2.6, () => key(g, 0, 0, 74, "Del", kp));
      inZ(g, LX, Y0, Z, () => { shade(g, 0, 0, RW, N5, 15, "40,43,0", .42, 12, 5); clip(g, 0, 0, RW, N5, 15, () => { g.fillStyle = C.card; g.fillRect(0, 0, RW, N5); const run = smooth(seg(t, RUN, RUN + .8)); if (run < 1) rows(g, t, -N5 * run); if (run > 0) rows2(g, N5 * (1 - run));
        const d = .5 * (io(t, DEL + .04, DEL + .3) - io(t, PRESS + .1, PRESS + .5)); if (d > 0) { g.fillStyle = `rgba(8,9,11,${d.toFixed(3)})`; g.fillRect(0, 0, RW, N5); } }); rr(g, .5, .5, RW - 1, N5 - 1, 14.5, null, { line: C.line, lw: 1 });
        if (t > OUT[0] && t < OUT[2] + FLY) sheets(g, t, 0); question(g, t); note(g, t); });
      ptr(g, t, HAND, { s: 2.6, press: [PRESS] });
    }); } });
  function rows2(g, y0) { LIST.slice(0, 5).forEach((o, i) => OWN[i](() => { const y = y0 + i * TRH; if (y > N5) return; at(g, y, () => one_(g, () => line(g, RW, { show: 1, ...o, t: 0, last: 1, sel: o.got ? 1 : 0 }))); g.fillStyle = C.line; g.fillRect(0, y + TRH - .5, RW, 1); })); }
}
