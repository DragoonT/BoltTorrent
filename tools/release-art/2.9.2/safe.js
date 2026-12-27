// story
// The edge that used to cut now asks. Somebody's own film lies on the disk, 16 MB, eight pictures long, and a torrent has a file of the same name, half as long. In 2.9.1 a check ran up to where the torrent's file ends
// and cut there: four pictures fall. In 2.9.2 the same press sends the same edge to the same place; there it stops, comes down into the window and opens into the question. The film stays whole.
// (engine/rest_tests/complete.rs, a_new_download_asks_before_it_cuts_somebody_elses_file: the check itself ends in the question, nobody has to press Resume.)
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 the film, whole; under it the length the torrent says; in the window the torrent, never started                         still
//  0.75 2.9.1: Check files. The edge runs along the film, 1.50 it cuts: the second half falls, 16.0 MB are 8.0                  2.4 still
//  3.25 2.9.2: a whole film again, it pushes the cut one out
//  4.50 Check files: the edge runs, 5.25 it stops at the same place, 5.60 it falls into the window, 5.95 it opens into the question (the move of this film)   7.4 poster, still
//  8.60 the question closes, the beginning                                                                                         9.75
{
  const D = 9.75, H = 960, C1 = .75, CUT = 1.5, NEXT = 3.25, C2 = 4.5, GO = 5.6, ASK = 5.95, SHUT = 8.6, X0 = 40, CW = 1360, TY_ = 124, TH_ = 286, P = CW / 8, MID = X0 + CW / 2, CY_ = 520, CH_ = 404, S = 2.6, RU = TRH * S, FY = CY_ + RU, FH = CH_ - RU, OLIVE = "#596004", FILMC = "#141518", RED = "#b8291f";
  const jolt = (t, T, a, f = 26, z = 9) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T)), one_ = (g, fn) => g.carry ? g.carry(fn) : fn(), PICS = ["harbour", "road", "meadow", "lakes", "dunes", "town", "night", "sail"];
  const tri = (g, c, ...p) => { g.beginPath(); p.forEach(([x, y], i) => i ? g.lineTo(x, y) : g.moveTo(x, y)); g.closePath(); g.fillStyle = c; g.fill(); };
  const sail = g => { rr(g, 0, 0, 100, 100, 0, "#f6b3bd"); rr(g, 0, 34, 100, 66, 0, "#fbd0c0"); g.beginPath(); g.arc(30, 30, 10, 0, TAU); g.fillStyle = "#fff3cf"; g.fill(); rr(g, 0, 62, 100, 38, 0, "#3d6fb0"); rr(g, 0, 82, 100, 18, 0, "#2d5590"); tri(g, "#ffffff", [51, 20], [51, 64], [24, 64]); tri(g, "#e2503f", [55, 30], [55, 64], [76, 64]); tri(g, "#2b3143", [20, 68], [82, 68], [71, 81], [32, 81]); };
  // ---- the film: eight pictures, two megabytes each
  function film_(g, a, b) { clip(g, a * P, 0, (b - a) * P, TH_, 0, () => { rr(g, 0, 0, CW, TH_, 22, FILMC); g.save(); g.setLineDash([20, 22.5]); g.lineWidth = 16; g.strokeStyle = LEMON; for (const y of [22, TH_ - 22]) { g.beginPath(); g.moveTo(11, y); g.lineTo(CW, y); g.stroke(); } g.restore(); for (let i = a; i < b; i++) OWN[i](() => clip(g, i * P + 7, 44, P - 14, TH_ - 88, 8, () => { g.save(); g.translate(i * P + 7 - 21, 44); g.scale(1.98, 1.98); i === 7 ? sail(g) : ART[PICS[i]](g, 99); g.restore(); })); }); }
  const slide = t => (CW + 90) * smooth(seg(t, NEXT, NEXT + .62));
  function disk(g, t) {
    const s = slide(t), shake = jolt(t, CUT, 7);
    if (t < NEXT + .62) { g.save(); g.translate(X0 - s, TY_ + shake); one_(g, () => film_(g, 0, 4)); g.restore(); if (t < CUT) { g.save(); g.translate(X0, TY_); one_(g, () => film_(g, 4, 8)); g.restore(); } else { const q = t - CUT, y = 1500 * q * q - 60 * q; if (y < 700) clip(g, 0, 0, FW, CY_ + 120, 0, () => { g.save(); g.translate(MID, TY_ + y); g.rotate(.24 * q + .3 * q * q); g.translate(-CW / 2, 0); one_(g, () => film_(g, 4, 8)); g.restore(); }); } }
    if (t > NEXT) { g.save(); g.translate(X0 + CW + 90 - s, TY_); one_(g, () => film_(g, 0, 8)); g.restore(); }
  }
  // ---- the edge: lemon with an ink rim, or it would be lost on the ground
  const run = (t, T) => X0 + (MID - X0) * smooth(seg(t, T + .1, T + .75)), bar = (g, x, y, w, h) => { rr(g, x - w / 2 - 5, y - 5, w + 10, h + 10, 9, INK); rr(g, x - w / 2, y, w, h, 5, LEMON); };
  function edge(g, t) {
    if (t > C1 && t < CUT + .4) { const a = spring(t - C1 - .04, 2.6, .8), b = into(t, CUT + .2, CUT + .4), up = 46 * io(t, CUT - .16, CUT - .05) * (1 - seg(t, CUT - .05, CUT)), h = (TH_ + 28) * a * (1 - b); if (h > 4) bar(g, run(t, C1), TY_ - 14 + (TH_ + 28) * b - up, 12, h); }
    if (t > C2 && t < ASK + .02) { const a = spring(t - C2 - .04, 2.6, .8), q = seg(t, GO, ASK), lift = -16 * io(t, GO - .14, GO) * (1 - q), y = TY_ - 14 + (FY + 14 - TY_ + 14) * Math.pow(q, 2.2) + lift, h = lerp(TH_ + 28, FH - 28, smooth(q)) * a; if (h > 4) bar(g, run(t, C2), y, 12, h); }
  }
  // ---- the length the torrent says
  function rule_(g, t) { const n = jolt(t, CUT, 5) + jolt(t, C2 + .75, 4); g.save(); g.translate(0, n); rr(g, X0, 432, CW / 2, 10, 5, INK); rr(g, X0, 422, 10, 30, 5, INK); rr(g, MID - 10, 422, 10, 30, 5, INK); say(g, "in the torrent: 8.0 MB", X0, 490, 36, INK, { w: 600 }); g.restore(); }
  // ---- the window: the torrent's row, under it what can be done, or the question
  const plan = { w: CW / S, pic: 38, nx: 66, name: 130, wx: 225, way: 112, day: 0, dx: 0, sum: 0, sx: 0, now: 100, ax: CW / S - 52 - 100, apart: 0 };
  const btn = (g, x, y, w, s, ic, p, o = {}) => turned(g, x + w / 2, y + 35, 0, 1 - .06 * p, 1 - .06 * p, () => { rr(g, -w / 2, -35, w, 70, 20, o.c || mix("#33343a", "#4b4c54", o.hot || 0)); const tw = wd(g, s, 32, 600) + 46; icon(g, ic, -tw / 2 + 16, 0, 33, o.ink || C.text, { lw: 2 }); say(g, s, -tw / 2 + 46, 11.5, 32, o.ink || C.text, { w: 600 }); });
  const hot = (t, T) => io(t, T - .22, T - .1) * (1 - io(t, T + .2, T + .4));
  function win_(g, t) {
    const n = jolt(t, ASK, 6), k = t < SHUT ? spring(t - ASK, 1.7, .84) : 1 - smooth(seg(t, SHUT, SHUT + .36)); g.save(); g.translate(0, n); shade(g, X0, CY_, CW, CH_, 34, "40,43,0", .4, 12, 5, 2.4); rr(g, X0, CY_, CW, CH_, 34, C.card);
    clip(g, X0, CY_, CW, CH_, 34, () => {
      g.save(); g.translate(X0, CY_); g.scale(S, S); tableRow(g, CW / S, { t, plan, n: "holiday.mkv", kind: "MKV", size: "8.0 MB", down: 1, off: 1, num: "0%", f: 0, now: [["Paused"], [C1 + .05, "Checking"], [C1 + .85, "Paused"], [C2 + .05, "Checking"], [ASK + .05, "Not all files"], [SHUT + .1, "Paused"]] }); g.restore();
      const by_ = FY + (FH - 70) / 2; if (k < .995) { btn(g, X0 + 172, by_, 288, "Check files", "file-check", Math.max(press(t, C1), press(t, C2)), { hot: Math.max(hot(t, C1), hot(t, C2)) }); btn(g, X0 + 478, by_, 236, "Resume", "fill/play", 0); }
      if (k > .004) { const w = (CW - 28) * Math.min(1, k), x = MID - w / 2; clip(g, x, FY + 6, w, FH - 20, 24, () => { g.fillStyle = mix(C.card, LEMON, .15); g.fillRect(X0, FY, CW, FH); const L = X0 + 44; say(g, "Found 1 of 1 file: 1 does not match. The rest is not downloaded until", L, FY + 62, 36, C.text); say(g, "you say so: it would be written over files that do not match.", L, FY + 108, 36, C.text); btn(g, L, FY + 138, 430, "Download the rest here", "download", 0, { c: LEMON, ink: C.ink }); btn(g, L + 446, FY + 138, 384, "Use existing folder…", "folder-open", 0); }); if (k < .97 && k > .02) for (const e of [x, x + w]) rr(g, e - 6, FY + 6, 12, FH - 20, 5, LEMON); }
    }); g.restore();
  }
  const HB = FY + FH / 2 + 14, HC_ = [X0 + 420, HB];
  film({ title: "A film of your own, 16 MB, eight pictures long, lies where a torrent has a file of the same name with 8 MB. In version 2.9.1 a check cuts it there, and four pictures fall. In 2.9.2 the same check stops there, leaves the film whole and asks before anything is written over it.",
    w: FW, h: H, dur: D, calm: 7.4, rest: true, tol: .3, mtol: .4, draw(g, t) { ground(g, H, () => {
      say(g, "holiday.mkv", X0, 88, 46, INK, { w: 700, track: -.012 }); const wn = wd(g, "holiday.mkv", 46, 700, "Inter", -.012); inZ(g, X0 + wn + 22, 88, 2, () => fig(g, [["16.0 MB"], [CUT + .12, "8.0 MB"], [NEXT + .3, "16.0 MB"]], t, 0, 0, 23, () => t > CUT + .3 && t < NEXT + .5 ? RED : INK, { w: 600 })); inZ(g, X0 + CW, 86, 2, () => fig(g, [["BoltTorrent 2.9.1"], [NEXT + .05, "BoltTorrent 2.9.2"], [SHUT + .15, "BoltTorrent 2.9.1"]], t, 0, 0, 20, OLIVE, { al: "right", w: 600 }));
      disk(g, t); rule_(g, t); if (t < GO + .08) edge(g, t); win_(g, t); if (t >= GO + .08) edge(g, t);
      ptr(g, t, [[-1, ...HC_], [2.6, X0 + 900, HB + 20, .8, .03], [C2 - .12, ...HC_, .7, -.1], [6.6, 1300, HB + 2, .85, -.03], [D - .15, ...HC_, .9, -.08]], { s: 2.4, press: [C1, C2] });
    }); } });
}
