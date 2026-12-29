// story
"use strict";
// A paused episode plays at one press. The thin bar of its row drops out of the list and is the map of its pieces, as high as the picture; it fills from the left. Four columns of forty-eight are here when they part from the map and
// open to the right as the player's window: the beginning of the file is the beginning of the film, and all the rest of the map is still empty.
// It runs in real time: 1.2 GB at 74 MB/s is 6 % a second, 307 pieces of 4 MB, and the clock of the player counts the seconds.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 five torrents, all of them paused                                                                                  still
//  1.00 the pointer is on "Play in your player" of the first, 1.50 pressed: it downloads, the rows give way, its bar becomes the map (2.1)
//  2.00 the columns come in from the left, 3.40 four are here: they close up, part from the map and open as the player (the move of this film)      4.0 it plays
//  4.0 … 8.00 the boat sails, the map under it fills on                                                                     6.4 the poster
//  8.25 the player is closed: it falls back into what is here of the map, 8.70 the map folds into the bar of its row, the rows come back
//  9.40 the list is scrolled on: five paused torrents, the beginning                                                        10.50
{
  const D = 10.5, H = 960, S = 2.8, X0 = 40, Y0 = 36, CW = 1360, YB = 924, HU = THH * S, RU = TRH * S, PLAY = 1.5, F0 = 1.95, OPEN = 3.4, CLOSE = 8.25, FOLD = 8.7, SCR = 9.4, BLUE = C.down, F = { fam: "Inter", w: 500, track: 0 };
  const GB = 1.2, MBS = 74, PCS = 307, N = 48, RATE = MBS / (GB * 1024), have = t => clamp((t - F0) * RATE), plan = { w: CW / S, pic: 38, nx: 66, name: 146, wx: 222, way: 104, day: 0, dx: 0, sum: 0, sx: 0, now: 90, ax: CW / S - 52 - 90, apart: 0 };
  const LIVE = { num: follow(t => pct(have(t)), F0, SCR, .5), goal: [[""], ...follow(t => eta(GB * (1 - have(t)), MBS), F0, SCR, 1).map((e, i) => i ? e : [PLAY + .3, e[0]])], now: [["Paused"], [PLAY + .2, "↓ 74.0 MB/s"]] };
  const ROWS = [{ n: "Paper Boats S02E09", kind: "MKV", size: "1.2 GB", tags: ["Video"] }, { n: "Night Ferry", kind: "MP4", size: "2.1 GB", tags: ["Video"] }, { n: "Forest birds", kind: "FLAC", size: "1.4 GB", tags: ["Music"] }, { n: "Slow trains", kind: "MKV", size: "3.8 GB", tags: ["Video"] }, { n: "Old town walks", kind: "MKV", size: "1.9 GB", tags: ["Video"] }].map(r => ({ ...r, down: 1, off: 1, num: "0%", f: 0, now: "Paused" }));
  const MX = 84, MW = 1272, MT = 322, MB_ = 846, LT = 790, P_ = MW / N, GAP_ = 4, PL = { x: 40, y: 30, w: 1360, h: 712 }, t_ = (g, s, x, y, z, c, o = {}) => txt(g, s, x, y, z, c, { ...F, ...o });
  const BTN = [X0 + (CW / S - 91) * S, Y0 + HU + RU / 2], hov = t => io(t, .82, .98) * (1 - io(t, PLAY + .28, PLAY + .46));
  const open_ = t => t < CLOSE ? spring(t - OPEN, 1.3, .9) : 1 - spring(t - CLOSE - .02, 2.5, 1), out_ = t => spring(t - PLAY - .1, 1.5, .88) - spring(t - FOLD, 2.3, 1), scroll = t => 5 * RU * io(t, SCR, SCR + .85);
  // the first row's own things: its three buttons, the middle one is pressed
  const over = (t, g, bg) => { const v = hov(t); if (v < .004) return; const w = CW / S, y = TRH / 2, x0 = plan.ax - 12, x1 = w - 43; g.fillStyle = bg; g.fillRect(x0, 0, x1 - x0, TRH - 1); const p = presses([PLAY], t); ["fill/play", "clapperboard", "folder-open"].forEach((s, i) => { const x = x1 - 16 - 32 * (2 - i) + 6 * (1 - v); if (i === 1) { const k = 1 - .16 * p; turned(g, x, y, 0, k, k, () => { rr(g, -15, -15, 30, 30, 9, mix(bg, C.text, .13 * v)); icon(g, s, 0, 0, 17, C.text, { a: v }); }); } else icon(g, s, x, y, 16, C.text, { a: v }); }); };
  const rowAt = (g, i, y, o) => { if (y > YB || y < Y0 + HU - RU) return; g.save(); g.translate(X0, y); g.scale(S, S); tableRow(g, CW / S, { ...ROWS[i], plan, last: i === 4, ...o }); g.restore(); };
  // ---- the map: forty-eight columns, from the bar of the row to the height of the picture, and to a band under the player
  function map(g, t) {
    const a = out_(t); if (t < PLAY + .08 || a < .012 || t > SCR) return; const bx = X0 + plan.wx * S, by = Y0 + HU + 35.5 * S, bw = plan.way * S, bh = 4 * S, f = have(t);
    for (let i = 0; i < N; i++) {
      const k = t < FOLD ? spring(t - PLAY - .12 - .0035 * i, 1.55, .84) : a, low = spring(t - OPEN - .02 - .006 * i, 1.7, .86), q = clamp(k), top = lerp(by, lerp(MT, LT, low), k), bot = lerp(by + bh, MB_, k), mrg = t < CLOSE ? (i < 4 ? io(t, OPEN - .2, OPEN) * (1 - io(t, OPEN + .3, OPEN + .5)) : 0) : (i + 1) / N <= f ? io(t, CLOSE + .2, CLOSE + .36) * (1 - io(t, FOLD, FOLD + .16)) : 0, x = lerp(bx + bw * i / N, MX + P_ * i, k), w = lerp(bw / N, P_, k) - GAP_ * q * (1 - mrg), r = 6 * q * (1 - mrg);
      rr(g, x, top, w, bot - top, r, C.track); const T = F0 + i / N / RATE, up = spring(t - T, 2.3, .74), hh = (bot - top) * Math.min(up, 1.0), hot = 1 - io(t, T + .12, T + .6); if (t > T) rr(g, x, bot - hh, w, hh, r, mix(BLUE, "#e3f0ff", .75 * hot));
    }
    const s = t < FOLD ? io(t, PLAY + .55, PLAY + .8) : 1 - io(t, FOLD, FOLD + .15); if (s > .02) { g.save(); g.globalAlpha *= s; cell(g, COUNT, t, MX, 902, 36, C.text, { w: 600 }); g.restore(); g.save(); g.globalAlpha *= s; cell(g, "↓ 74.0 MB/s", t, MX + MW, 902, 36, C.downText, { al: "right" }); g.restore(); }
  }
  const said_ = t => `${Math.floor(PCS * have(t) + 1e-6)} of ${PCS} pieces`, COUNT = [...follow(said_, F0, OPEN - .2, .45), ...follow(said_, OPEN + .6, SCR, 1).map((e, i) => i ? e : [OPEN + .6, e[0]])];
  // ---- what is played: a paper boat at sea, in the sizes of the picture
  const wave = (g, c, y, p, a, dx) => { g.save(); g.translate(dx % (2 * p) - 2 * p, y); g.beginPath(); g.moveTo(0, 0); for (let i = 0; i < 1900 / p + 4; i++) g.quadraticCurveTo(p * (i + .5), i % 2 ? a : -a, p * (i + 1), 0); g.lineTo(p * Math.ceil(1900 / p + 4), 420); g.lineTo(0, 420); g.closePath(); g.fillStyle = c; g.fill(); g.restore(); };
  const poly = (g, c, ...p) => { g.beginPath(); p.forEach(([x, y], i) => i ? g.lineTo(x, y) : g.moveTo(x, y)); g.closePath(); g.fillStyle = c; g.fill(); };
  function picture(g, t) {
    const s = t - OPEN, TOP = 88; g.fillStyle = "#ff8a72"; g.fillRect(40, TOP, 1360, 590); g.fillStyle = "#ffa983"; g.fillRect(40, 236, 1360, 440); g.fillStyle = "#ffcb9d"; g.fillRect(40, 346, 1360, 330);
    g.beginPath(); g.arc(1040, 372 + 3 * s, 112, 0, TAU); g.fillStyle = "#fff3cf"; g.fill();
    g.save(); g.translate(-9 * s, 0); poly(g, "#d9705f", [-20, 470], [120, 392], [210, 424], [330, 352], [470, 440], [560, 418], [700, 470]); poly(g, "#d9705f", [1230, 470], [1370, 404], [1500, 446], [1620, 470]); g.restore();
    g.fillStyle = "#2d7a8c"; g.fillRect(40, 456, 1360, 230); [[210, 474, .9], [150, 494, 1.3], [96, 514, 1.7]].forEach(([w, y, v], i) => { const k = 1 + .16 * Math.sin(v * 2 * s + i); turned(g, 1040, y, 0, k, 1, () => rr(g, -w / 2, -4, w, 8, 4, "#ffd9a8")); });
    wave(g, "#266a7a", 540, 150, 26, -38 * s);
    turned(g, 330 + 58 * s, 556 + 9 * Math.sin(2.1 * s), .075 * Math.sin(2.1 * s + .9), 1.32, 1.32, () => { poly(g, "#fdf6ea", [-62, 4], [0, -112], [0, 4]); poly(g, "#e3d3c2", [0, -112], [62, 4], [0, 4]); poly(g, "#ffffff", [-142, -34], [0, -10], [0, 62], [-88, 62]); poly(g, "#efe2d2", [142, -34], [0, -10], [0, 62], [88, 62]); });
    wave(g, "#1d5663", 612, 190, 30, -82 * s); wave(g, "#14414b", 656, 240, 26, -140 * s);
  }
  // ---- the player: nobody's brand. It opens out of the columns that are here
  function player(g, t) {
    if (t < OPEN || t > FOLD) return; const k = open_(t), f = have(t), c = t > CLOSE, A = c ? [MX, LT, P_ * Math.floor(N * f), MB_ - LT] : [MX, MT, P_ * 4, MB_ - MT], sx = c ? k : spring(t - OPEN - .02, 1.4, .9), sy = k, x = lerp(A[0], PL.x, sx), w = lerp(A[2], PL.w, sx), y = lerp(A[1], PL.y, sy), h = Math.max(20, lerp(A[1] + A[3], PL.y + PL.h, sy) - y), r = lerp(6, 34, clamp(k)), b = c ? y + h * (1 - smooth(seg(t, CLOSE, CLOSE + .22))) : y + h * smooth(seg(t, OPEN + .06, OPEN + .52));
    shade(g, x, y, w, h, r, "24,27,0", .5 * clamp(k), 14, 6, 2.6); clip(g, x, y, w, h, r, () => {
      g.fillStyle = "#101113"; g.fillRect(PL.x - 20, PL.y - 20, PL.w + 40, 860); clip(g, 40, 88, 1360, 584, 0, () => picture(g, t));
      g.fillStyle = "#101113"; g.fillRect(40, 30 - 20, 1360, 78); t_(g, "Paper Boats S02E09.mkv", 84, 71, 34, "#ececee"); icon(g, "minus", 1236, 59, 32, "#a6a7ae", { lw: 1.9 }); icon(g, "square", 1294, 59, 26, "#a6a7ae", { lw: 1.9 }); { const p = presses([CLOSE], t), q = 1 - .16 * p, hv = io(t, CLOSE - .3, CLOSE - .15); turned(g, 1352, 59, 0, q, q, () => { rr(g, -25, -23, 50, 46, 12, mix("#101113", "#ffffff", .16 * hv)); icon(g, "close", 0, 0, 34, mix("#a6a7ae", "#ffffff", hv), { lw: 1.9 }); }); }
      icon(g, "fill/pause", 100, 707, 40, "#ececee"); const sec = Math.floor(clamp(t - OPEN - .5, 0, 20)); num(g, `0:0${sec}`, 146, 719, 34, "#ececee", F); rr(g, 244, 703, 988, 8, 4, "#3a3b41"); const px = 244 + 988 * clamp(t - OPEN - .5, 0, 20) / 1450; rr(g, 244, 703, px - 244 + 4, 8, 4, "#ececee"); g.beginPath(); g.arc(px + 6, 707, 13, 0, TAU); g.fillStyle = "#ececee"; g.fill(); num(g, "24:10", 1356, 719, 34, "#a6a7ae", { ...F, al: "right" });
      if (b < y + h - .5) { g.fillStyle = BLUE; g.fillRect(20, b, 1400, 900); }
    });
  }
  film({ title: "Five paused torrents in the list of BoltTorrent. Play in your player is pressed on the first one, Paper Boats S02E09: it downloads, and its thin bar becomes a map of its pieces as high as the picture. The map fills from the left, and as soon as the first columns are there they open into the window of a player: a paper boat sails at sea, while the rest of the map is still empty.",
    w: FW, h: H, dur: D, calm: 6.4, rest: true, tol: .35, mtol: .5, draw(g, t) { ground(g, H, () => {
      const gone = t < CLOSE ? spring(t - OPEN - .27, 1.55, 1) : 1 - spring(t - CLOSE - .02, 1.7, 1), top = lerp(Y0, 764, gone), base = Y0 + HU, sc = scroll(t);
      shade(g, X0, top, CW, YB - top, 36, "40,43,0", .42, 12, 5, 2.6); clip(g, X0, top, CW, YB - top, 36, () => {
        g.fillStyle = C.card; g.fillRect(X0, Y0, CW, YB - Y0);
        clip(g, X0, base, CW, YB - base, 0, () => {
          for (let i = 1; i < 5; i++) OWN[i](() => { const d = t < FOLD ? 640 * spring(t - PLAY - .05 - .025 * (4 - i), 1.5, .95) : 640 * (1 - spring(t - FOLD - .04 - .03 * i, 1.7, .9)); rowAt(g, i, base + i * RU + d - sc, { t }); });
          rowAt(g, 0, base - sc, { t, ...LIVE, f: have(t), off: [[1], [PLAY + .1, 0]], hover: .24 * hov(t) + .0, over: (q, p, bg) => over(t, q, bg) });
          if (sc > 0) for (let i = 0; i < 5; i++) OWN[i](() => rowAt(g, i, base + (5 + i) * RU - sc, { t: 0 }));
        });
        map(g, t);
        g.save(); g.translate(X0, Y0); g.scale(S, S); tableHead(g, CW / S, { t, plan, holds: "both" }); g.restore();
      });
      { const a = io(t, .98, 1.12) * (1 - io(t, PLAY + .12, PLAY + .26)), s = "Play in your player", w = wide(g, s, 36, 500, "Inter", 0) + 48; if (a > .2) { g.save(); turned(g, BTN[0] - 20, BTN[1] - 91 - 34 * a, 0, a, a, () => { rr(g, -w / 2, -34, w, 68, 16, "#ececee"); t_(g, s, 0, 12.5, 36, "#151517", { al: "center" }); }); g.restore(); } }
      player(g, t);
      ptr(g, t, [[-1, 1250, 700], [.98, BTN[0] + 6, BTN[1] + 8, .8, .1], [2.9, 1540, 560, 1.1, -.12], [CLOSE - .12, 1354, 64, .9, .12], [SCR + .75, 1250, 700, 1.1, -.1]], { s: 2.4, press: [PLAY, CLOSE] });
    }); } });
}
