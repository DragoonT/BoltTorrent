// story
"use strict";
// Above, the files of a torrent with their ticks; under each of them its place in the folder on the disk. Only the middle one is ticked, and until 2.9.2 the folder had its neighbours too, nearly empty: a piece reaches over the
// border of two files. With 2.9.3 the empty shells fold up against the episode, only the two slivers are left, and these slip out of the folder into a small hidden one beside it.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 2.9.2: one tick, three files                                                                                            still
//  1.25 2.9.3: the shells fold to their slivers (1.9), these drop out of the folder (2.0 … 2.7) into .bolttorrent-parts (the move of this film)   still, 3.6 the poster
//  4.75 the first episode is ticked too: its sliver goes home and the whole picture unrolls from it; 5.25 the third              6.0 nobody needs the hidden folder: it goes    still
//  7.25 the same torrent anew with 2.9.2: nothing ticked, an empty folder
//  8.25 the middle one is ticked: it comes, and out of its two borders come its neighbours: the beginning                        10.0
{
  const D = 10, H = 960, NEW = 1.25, TA = 4.75, TB = 5.25, GO = 7.25, TK = 8.25, X0 = 40, CW = 1360, SY = 34, SH_ = 112, BY_ = 238, BH_ = 520, PAD = 34, GAP_ = 18, CWD = (CW - 2 * PAD - 2 * GAP_) / 3, CY_ = BY_ + 32, CH_ = 456, PH_ = 344, SL = 46, OLIVE = "#596004", F = { fam: "Inter", w: 600, track: -.008 }, MX = 720;
  const cx_ = i => X0 + PAD + i * (CWD + GAP_), t_ = (g, s, x, y, z, c, o = {}) => txt(g, s, x, y, z, c, { ...F, ...o }), jolt = (t, T, a, f = 24, z = 10) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T));
  const EP = [{ n: "E01.mkv", size: "144 MB", part: "2.6 MB", art: "meadow" }, { n: "E02.mkv", size: "150 MB", art: "harbour" }, { n: "E03.mkv", size: "156 MB", part: "1.9 MB", art: "road" }], SIDE = [1, 0, -1];
  // ---- the way of a sliver: out of the folder, and home again. Its middle, its width and height
  const OFF = [NEW + .75, 0, NEW + .87], FALL = .55, HOME = [TA + .06, 0, TB + .06], RISE = .46, at0 = i => [i ? cx_(2) + SL / 2 : cx_(0) + CWD - SL / 2, CY_ + PH_ / 2], at1 = i => [MX + (i ? 74 : -74), 846];
  function sliverAt(i, t) {
    const [x0, y0] = at0(i), [x1, y1] = at1(i); if (t < HOME[i]) { const q = seg(t, OFF[i], OFF[i] + FALL), up = -20 * Math.sin(Math.PI * clamp(q / .42)) * (1 - clamp(q / .42) * .3), y = lerp(y0, y1, Math.pow(clamp((q - .16) / .84), 2.1)) + up, k = smooth(q); return { x: lerp(x0, x1, smooth(clamp((q - .42) / .58))), y: y + jolt(t, OFF[i] + FALL, 9), w: lerp(SL, 62, k), h: lerp(PH_, 112, smooth(clamp(q * 1.15))), a: SIDE[i] * .16 * Math.sin(Math.PI * q), q }; }
    const q = seg(t, HOME[i], HOME[i] + RISE), k = smooth(q); return { x: lerp(x1, x0, smooth(clamp(q * 1.7))), y: lerp(y1, y0, eo(q)), w: lerp(62, SL, k), h: lerp(112, PH_, k), a: SIDE[i] * -.14 * Math.sin(Math.PI * q), q: 1 - q };
  }
  // a slice of the picture, w by h round 0,0: the edge that lies at the border of the two files
  const slice = (g, i, s) => turned(g, s.x, s.y, s.a, s.w / SL, s.h / PH_, () => clip(g, -SL / 2, -PH_ / 2, SL, PH_, 8, () => { g.save(); g.translate(i ? -SL / 2 : SL / 2 - CWD, -PH_ / 2); g.scale(CWD / 100, CWD / 100); ART[EP[i].art](g, 99); g.restore(); }));
  // ---- a file in the folder. w: how wide it is, from the border with the middle one; p: how much of the picture is there, from the same border
  function file_(g, i, w, p, o = {}) {
    if (w < 1) return; const x = cx_(i), R = o.r ?? 20, l = i === 0 ? x + CWD - w : i === 1 ? x + (CWD - w) / 2 : x, h = o.h ?? CH_, e = EP[i];
    rr(g, l, CY_, w, h, R, mix(C.card, C.text, .075)); clip(g, l, CY_, w, h, R, () => {
      const pl = i === 0 ? x + CWD - p : i === 1 ? x + (CWD - p) / 2 : x; if (p < CWD - 1 && !o.whole) t_(g, "nearly empty", x + CWD / 2 - SIDE[i] * SL / 2, CY_ + PH_ / 2 + 12, 34, C.t3, { al: "center", w: 500 });
      clip(g, pl, CY_, p, PH_, 0, () => { g.save(); g.translate(x, CY_); g.scale(CWD / 100, CWD / 100); ART[e.art](g, 99); g.restore(); });
      t_(g, e.n, x + 24, CY_ + PH_ + 48, 38, C.text); t_(g, o.whole ? e.size : `${e.part} of ${e.size}`, x + 24, CY_ + PH_ + 91, 32, C.t2, { w: 500 });
    }); rr(g, l + 1, CY_ + 1, w - 2, h - 2, R - 1, null, { line: mix(C.card, C.text, .16), lw: 2 });
  }
  // ---- the ticks above, all three of one torrent
  function ticks(g, on) { EP.forEach((e, i) => OWN[i](() => { const x = cx_(i), y = SY + SH_ / 2, k = on(i); checkBox(g, x + 21, y, clamp(k), 2.6 * (1 + .12 * Math.sin(Math.PI * clamp(k)))); t_(g, e.n, x + 62, y + 14, 40, mix(C.t2, C.text, clamp(k))); t_(g, e.size, x + CWD - 34, y + 13, 32, C.t3, { al: "right", w: 500 }); })); }
  // ---- the small folder beside it, pale as hidden ones are
  const small_ = t => clamp(spring(t - NEW - .3, 2.1, .8), 0, 1.06), away = t => ei(seg(t, TB + .62, TB + .9)), SX = MX - 148, SW = 296, STOP = 812;
  const holder = (g, t, fn) => { const y = -190 * (1 - small_(t)) + jolt(t, OFF[0] + FALL, 7) + jolt(t, OFF[2] + FALL, 7), k = 1 - away(t); g.save(); g.translate(MX, 930 + y); g.scale(k, k); g.translate(-MX, -930); fn(); g.restore(); };
  function small(g, t) {
    if (t < NEW + .28 || t > TB + .9) return;
    holder(g, t, () => { rr(g, SX, STOP - 14, 112, 40, 10, "#9ba40f"); rr(g, SX, STOP, SW, 112, 14, "#9ba40f"); });
    for (const i of [0, 2]) OWN[i](() => { const s = sliverAt(i, t); if (t >= OFF[i] && t < HOME[i] + RISE && s.y > 800) slice(g, i, s); });
    holder(g, t, () => rr(g, SX - 6, STOP + 50, SW + 12, 68, 14, "#b9c412"));
  }
  const loose = (g, t) => { for (const i of [0, 2]) OWN[i](() => { const s = sliverAt(i, t); if (t >= OFF[i] && t < HOME[i] + RISE && s.y <= 800) slice(g, i, s); }); };
  function label(g, t) { const a = out(t, OFF[0] + .3, OFF[0] + .75), b = into(t, TB + .2, TB + .45); if (a <= 0 || b >= 1) return; const x = SX + SW + 34; clip(g, x - 4, 808, 560, 54, 0, () => t_(g, ".bolttorrent-parts", x, 850 + 60 * (1 - a) - 60 * b, 42, INK)); clip(g, x - 4, 866, 560, 48, 0, () => { g.save(); g.translate(0, 56 * (1 - a) - 56 * b); t_(g, "hidden,", x, 902, 34, OLIVE); fig(g, [["4.5 MB"], [TA + .1, "1.9 MB"]], t, x + 130, 902, 34, OLIVE, { w: 600 }); g.restore(); }); }
  // what the folder has, against what was ticked
  function sums(g, t) { const put = (s, k) => { if (k > .01) clip(g, X0, 812, CW, 70, 0, () => t_(g, s, MX, 862 + 74 * (1 - k), 46, INK, { al: "center" })); }; put("1 ticked, 3 files in the folder", t < NEW + 1 ? 1 - into(t, NEW, NEW + .26) : out(t, TK + .7, TK + 1.1)); put("3 ticked, 3 files in the folder", out(t, TB + 1, TB + 1.4) - into(t, GO, GO + .26)); }
  const slide = t => (CW + 60) * smooth(seg(t, GO, GO + .66)), U = i => [cx_(i) + 26, SY + SH_ / 2 + 8];
  film({ title: "Three episodes of a torrent stand over a folder on the disk, and only E02 is ticked. In BoltTorrent 2.9.2 the folder has E01 and E03 too, nearly empty. In 2.9.3 they fold up to two slivers, which slip out of the folder into a small hidden one beside it, .bolttorrent-parts. When the other two are ticked as well, their slivers go back and grow into whole files, and the hidden folder is gone.",
    w: FW, h: H, dur: D, calm: 3.7, rest: true, tol: .3, mtol: .45, draw(g, t) { ground(g, H, () => {
      const s = slide(t), first = t < GO + .66;
      // the ticks
      shade(g, X0, SY, CW, SH_, 30, "40,43,0", .4, 10, 4, 2.4); rr(g, X0, SY, CW, SH_, 30, C.card);
      clip(g, X0, SY, CW, SH_, 30, () => { if (first) { g.save(); g.translate(-s, 0); ticks(g, i => i === 1 ? 1 : io(t, (i ? TB : TA) - .02, (i ? TB : TA) + .16)); g.restore(); } if (t > GO) { g.save(); g.translate(CW + 60 - s, 0); ticks(g, i => i === 1 ? io(t, TK - .02, TK + .16) : 0); g.restore(); } });
      fig(g, [["BoltTorrent 2.9.2"], [NEW, "BoltTorrent 2.9.3"], [GO + .1, "BoltTorrent 2.9.2"]], t, X0 + CW - 4, 216, 40, INK, { al: "right", w: 600 });
      small(g, t);
      // the folder: a tab and a body
      rr(g, X0, 176, 418, 120, 26, C.up); icon(g, "folder-open", X0 + 50, 208, 40, C.t2); t_(g, "The long coast", X0 + 86, 221, 38, C.text);
      shade(g, X0, BY_, CW, BH_, 30, "40,43,0", .4, 12, 5, 2.4); rr(g, X0, BY_, CW, BH_, 30, C.card); loose(g, t);
      clip(g, X0, BY_, CW, BH_, 30, () => {
        if (first) { g.save(); g.translate(-s, 0);
          for (const i of [0, 2]) OWN[i](() => { const T = i ? TB : TA; if (t < OFF[i]) { const k = clamp(spring(t - NEW - .12 - .04 * i, 1.75, .95)); file_(g, i, lerp(CWD, SL, k), SL, { h: lerp(CH_, PH_, k), r: lerp(20, 8, k) }); } else if (t > HOME[i] + RISE) { const k = spring(t - HOME[i] - RISE, 1.8, .86), w = lerp(SL, CWD, k); file_(g, i, Math.min(w, CWD + 6), Math.min(w, CWD), { h: lerp(PH_, CH_, clamp(k)), r: lerp(8, 20, clamp(k)), whole: 1 }); } });
          const sq = jolt(t, NEW + .42, .02) + jolt(t, HOME[0] + RISE, .012) + jolt(t, HOME[2] + RISE, .012); turned(g, cx_(1) + CWD / 2, CY_ + CH_ / 2, 0, 1 - sq, 1 + sq * .6, () => { g.translate(-cx_(1) - CWD / 2, -CY_ - CH_ / 2); file_(g, 1, CWD, CWD, { whole: 1 }); }); g.restore(); }
        if (t > GO) { g.save(); g.translate(CW + 60 - s, 0); for (const i of [0, 2]) OWN[i + 1](() => { const k = spring(t - TK - .42 - .03 * i, 1.8, .84); if (k > .01) file_(g, i, Math.min(CWD + 6, CWD * k), Math.min(SL, CWD * k), {}); }); const k = spring(t - TK - .1, 1.9, .82); if (k > .01) OWN[4](() => file_(g, 1, CWD * k, Math.min(CWD * k, CWD), { whole: 1 })); g.restore(); }
      });
      label(g, t); sums(g, t);
      ptr(g, t, [[-1, 640, 174], [TA - .1, ...U(0), .85, .08], [TB - .06, ...U(2), .42, .03], [6.4, 900, 174, .7, .08], [TK - .12, ...U(1), .7, .06], [9.4, 640, 174, .6, -.1]], { s: 2.4, press: [TA, TB, TK] });
    }); } });
}
