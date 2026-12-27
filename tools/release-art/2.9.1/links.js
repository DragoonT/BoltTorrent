// story
// A link stays where you pressed it. The magnet button of the page itself opens into the small add window and folds back into the button; the lemon disc in it is the window's Download all the while. BoltTorrent's main window
// is somewhere else each time, and never moves by itself. The browser is carried from one monitor to the other: what it covered is seen, what stood there is covered.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 two monitors: the page on the left one, BoltTorrent on the right one, at work
//  0.50 FLAC, a magnet link, is pressed: the button opens into the small window, on this monitor (1.0)                          still
//  2.25 Download: the window folds back into the button (2.75), the main window over there takes a row (2.5)
//  3.25 the browser is taken by its bar and carried to the other monitor, over the main window (4.15)
//  4.75 MP3, the other link: the small window comes here now, the main one stays behind the page                               still
//  6.25 closed: the page is there as it was
//  7.00 the browser is carried back (7.95) · 8.75 the main window is minimised into its icon (9.1)
//  9.75 MP3 again: nothing but the small window                                                                      still
// 11.25 closed · 12.00 the icon is pressed, the main window comes back to its place (12.5), the hand to the button      13.5
{
  const D = 13.5, H = 960, SX = [46, 746], SW = 648, SY = 102, SH = 672, BAR = 70, P1 = .5, X1 = 2.25, ROW = 2.5, G1 = 3.25, L1 = 4.15, P2 = 4.75, X2 = 6.25, G2 = 7, L2 = 7.95, MIN = 8.75, P3 = 9.75, X3 = 11.25, OPEN = 12;
  const WALL = "#c6d20c", DARK_ = "#17181a", BW = 572, BH = 500, B0 = [84, 184], B1 = [806, 188], PILL = { x: [28, 238], y: 398, w: 194, h: 74 }, KIND = ["FLAC", "MP3"], WHAT = [0, 1, 1], SMW = 440, SMH = 350, MX = 766, MY = 122, MW = 560, MH = 472, MZ = 1.78, ICON = [SX[1] + SW / 2 + 72, 739];
  const mid = i => [SX[i] + SW / 2 - SMW / 2, SY + (SH - BAR) / 2 - SMH / 2], on = [0, 1, 0], RUN = [[P1, X1], [P2, X2], [P3, X3]], FOLD = .72;
  const pillAt = (i, k) => { const [x, y] = i ? B1 : B0; return { l: x + PILL.x[k], r: x + PILL.x[k] + PILL.w, y: y + PILL.y, b: y + PILL.y + PILL.h }; }, dl = [SMW - 24 - 224, SMH - 24 - 64, 224, 64];
  // ---- the hand; what it holds goes with it
  const btn = (i, k) => [pillAt(i, k).r - 26, pillAt(i, k).b - 22], shut = i => [mid(i)[0] + SMW - 37, mid(i)[1] + 45], bar_ = i => [(i ? B1 : B0)[0] + 420, (i ? B1 : B0)[1] + 34];
  const HAND = [[0, ...btn(0, 0)], [2.05, mid(0)[0] + dl[0] + 150, mid(0)[1] + dl[1] + 42, .7, -.12], [3.1, ...bar_(0), .62, .12], [L1, ...bar_(1), .85, 0], [4.62, ...btn(1, 1), .42, .1], [6.08, ...shut(1), .6, -.12], [6.88, ...bar_(1), .5, .1], [L2, ...bar_(0), .88, 0], [8.62, MX + MW - 138, MY + 42, .62, -.1], [9.6, ...btn(0, 1), .75, .1], [11.1, ...shut(0), .6, -.12], [11.88, ICON[0] + 6, ICON[1] + 10, .66, -.1], [13.05, ...btn(0, 0), .86, .08]];
  const carried = t => { if (t <= G1 || t >= L2) return B0; if (t >= L1 && t <= G2) return B1; const [x, y] = path2(HAND, t), h = t < G2 ? bar_(0) : bar_(1), o = t < G2 ? B0 : B1; return [o[0] + x - h[0], o[1] + y - h[1]]; };
  const held = t => Math.max(io(t, G1 - .05, G1 + .1) * (1 - io(t, L1, L1 + .2)), io(t, G2 - .05, G2 + .1) * (1 - io(t, L2, L2 + .2)));
  const as_one = (g, fn) => g.carry ? g.carry(fn) : fn();
  // ---- the page
  const POLES = Math.PI * .75;   // on its side: upright and small it looks like a smile
  const disc = (g, k = 1) => { rr(g, -25 * k, -25 * k, 50 * k, 50 * k, 25 * k, LEMON); turned(g, 0, 0, POLES, 1, 1, () => icon(g, "magnet", 0, 0, 30 * k, INK, { lw: 2.3 })); };
  function page(g, t) {
    const [x, y] = carried(t), up = held(t), c1 = "#1b1c1e", c2 = "#66645d", B = "#fbfaf6"; g.save(); g.translate(x, y); as_one(g, () => { g.save(); g.shadowColor = `rgba(20,22,0,${lerp(.3, .42, up)})`; g.shadowBlur = lerp(20, 34, up); g.shadowOffsetY = lerp(8, 20, up); rr(g, 0, 0, BW, BH, 24, B); g.restore();
    clip(g, 0, 0, BW, BH, 24, () => {
      g.fillStyle = "#e6e4db"; g.fillRect(0, 0, BW, 66); icon(g, "chevron-left", 34, 33, 32, "#5d5b54", { lw: 2.1 }); icon(g, "refresh-cw", 76, 33, 26, "#5d5b54", { lw: 2.1 }); rr(g, 106, 12, 354, 42, 21, B); say(g, "birdsong.example", 126, 41.5, 26, "#4b4a45"); icon(g, "minus", 494, 33, 26, "#5d5b54", { lw: 2.1 }); icon(g, "close", 540, 33, 27, "#5d5b54", { lw: 2.1 });
      clip(g, 28, 90, BW - 56, 186, 18, () => { g.save(); g.translate(28, -118); g.scale((BW - 56) / 100, (BW - 56) / 100); ART.meadow(g, 99); g.restore(); });
      txt(g, "Forest birds", 27, 332, 48, c1, { w: 700 }); say(g, "186 songs, two magnet links", 29, 372, 30, c2, { w: 400 });
      const n = RUN.findIndex(([p, q]) => t >= p && t < q + FOLD); KIND.forEach((s_, k) => OWN[k](() => { const X = PILL.x[k], T = RUN.map(q => q[0]).filter((_, i) => WHAT[i] === k); rr(g, X + 1.5, PILL.y + 1.5, PILL.w - 3, PILL.h - 3, PILL.h / 2, "#edebe2", { line: "#d5d2c5", lw: 3 });
        if (n >= 0 && WHAT[n] === k) return; const p = presses(T, t), hv = Math.max(...T.map(T0 => io(t, T0 - .3, T0 - .14) * (1 - io(t, T0, T0 + .1)))); turned(g, X + PILL.w / 2, PILL.y + PILL.h / 2, 0, 1 - .06 * p, 1 - .06 * p, () => { rr(g, -PILL.w / 2, -PILL.h / 2, PILL.w, PILL.h, PILL.h / 2, mix(DARK_, "#36373c", hv)); say(g, s_, -PILL.w / 2 + 28, 12, 34, "#ffffff", { w: 600 }); g.save(); g.translate(PILL.w / 2 - 37, 0); disc(g); g.restore(); }); }));
    }); }); g.restore();
  }
  // ---- the small window: the button of the page, opened
  function small(g, t) {
    const n = RUN.findIndex(([p, q]) => t >= p && t < q + FOLD); if (n < 0) return; const [P0, X0] = RUN[n], i = on[n], A = pillAt(i, WHAT[n]), [wx, wy] = mid(i), way = (d, f = 2, z = .8) => t < X0 ? spring(t - P0 - d, f, z) : 1 - spring(t - X0 - .06 - .05 + d, 2.5, .92), at_ = (a, b, k) => lerp(a, b, k);
    const l = at_(A.l, wx, way(.03)), r = at_(A.r, wx + SMW, way(.045, 1.95)), y = at_(A.y, wy, way(0, 2.05)), b = at_(A.b, wy + SMH, way(.05, 2, .74)), k = clamp((r - l - PILL.w) / (SMW - PILL.w)), shut_ = i => t < X0 ? out(t, P0 + .16 + i * .05, P0 + .5 + i * .05) : 1 - into(t, X0 + .01 + (4 - i) * .01, X0 + .13 + (4 - i) * .01);
    g.save(); g.shadowColor = `rgba(20,22,0,${.5 * k})`; g.shadowBlur = 34; g.shadowOffsetY = 18; rr(g, l, y, r - l, b - y, lerp(PILL.h / 2, 26, k), mix(DARK_, C.win, k)); g.restore();
    clip(g, l, y, r - l, b - y, lerp(PILL.h / 2, 26, k), () => {
      // each line comes out of its own edge
      const line_ = (i, y0, h, fn, side) => { const q = shut_(i); if (q <= .004) return; clip(g, l, y + y0, r - l, h, 0, () => { g.save(); g.translate(side ? r - SMW : l, y + (t < X0 ? h : -h) * (1 - q)); fn(); g.restore(); }); };
      line_(0, 10, 60, () => { rr(g, 24, 21, 40, 40, 10, LEMON); g.save(); g.translate(44, 29); g.scale(23, 23); g.fillStyle = INK; g.fill(BRAND.sign); g.restore(); }); line_(0, 10, 60, () => { icon(g, "minus", SMW - 140, 41, 29, C.t2, { lw: 1.9 }); icon(g, "square", SMW - 90, 41, 23, C.t2, { lw: 1.9 }); const p = presses([X2, X3], t) * (n ? 1 : 0); turned(g, SMW - 40, 41, 0, 1 - .16 * p, 1 - .16 * p, () => { icon(g, "close", 0, 0, 30, n && t > X0 - .3 ? C.text : C.t2, { lw: 1.9 }); }); }, 1);
      line_(1, 74, 56, () => txt(g, "Forest birds " + KIND[WHAT[n]], 23, 118, 44, C.text, { w: 600 }));
      line_(2, 126, 38, () => say(g, n ? "186 files, 870 MB" : "186 files, 2.6 GB", 24, 154, 29, C.t2, { w: 400 }));
      line_(3, 172, 78, () => { rr(g, 24, 173, SMW - 48, 74, 16, null, { line: C.line2, lw: 2 }); icon(g, "folder", 58, 210, 34, C.t2); say(g, "D:\\Downloads", 90, 221, 31, C.text, { w: 600 }); });
      line_(4, SMH - 88, 66, () => { rr(g, dl[0] - 14 - 134, dl[1], 134, 64, 16, C.ghost); say(g, "Cancel", dl[0] - 14 - 67, dl[1] + 42.5, 30, C.text, { w: 600, al: "center" }); }, 1);
      // the word of the button goes up behind the edge and comes back
      const w0 = t < X0 ? 1 - into(t, P0 + .02, P0 + .13) : out(t, X0 + .36, X0 + .6); if (w0 > .004) clip(g, A.l, A.y + 14, 150, PILL.h - 28, 0, () => say(g, KIND[WHAT[n]], A.l + 28, A.y + PILL.h / 2 + 12 - 46 * (1 - w0), 34, "#ffffff", { w: 600 }));
      // the lemon in it: the disc with the magnet, and Download
      const L = (a, b, d, z = .78) => lerp(a, b, way(d, 2.05, z)), br = r - L(12, 24, .04, .9), bl = br - L(50, dl[2], .05), bb = b - L(12, 24, .04, .9), bt = bb - L(50, dl[3], .04, .9), q = clamp((br - bl - 50) / 150), p = n ? 0 : presses([X1], t), hv = n ? 0 : io(t, X1 - .3, X1 - .14);
      turned(g, (bl + br) / 2, (bt + bb) / 2, 0, 1 - .07 * p, 1 - .07 * p, () => { const w = br - bl, h = bb - bt; rr(g, -w / 2, -h / 2, w, h, lerp(25, 16, q), mix(LEMON, "#f5ff7d", hv * .7)); if (q < .5) turned(g, 0, 0, POLES, 1 - 2 * q, 1 - 2 * q, () => icon(g, "magnet", 0, 0, 30, INK, { lw: 2.3 })); if (q > .35) clip(g, -w / 2, -h / 2, w, h, 16, () => { const d = 60 * (1 - smooth((q - .35) / .6)); icon(g, "inbox", -78, d, 32, C.ink, { lw: 2.1 }); say(g, "Download", -53, 10.5 + d, 30, C.ink, { w: 600 }); }); });
    });
  }
  // ---- the main window: a list that goes on, wherever it is
  const RWP = MW / MZ, SLIM = { w: RWP, pic: 38, day: 0, dx: 0, sum: 0, sx: 0, more: 0, nx: 62, name: 142, wx: RWP - 104, way: 92, by: 41.5, now: 84, ax: RWP - 105, slim: 1 };
  const cam = t => t < 10.5 ? .364 + .0095 * t : .364 - .0095 * (D - t), birds = t => Math.max(0, .0047 * (t - ROW - .5)), step = (fn, dt) => { const l = [[fn(0)]]; let was = l[0][0]; for (let T = dt; T < D; T += dt) { const s = fn(T); if (s !== was) l.push([T, was = s]); } return l; }, CP = step(t => pct(cam(t)), .1), CE = step(t => eta(3.2 * (1 - cam(t)), 31.2), .5), BP = step(t => pct(birds(t)), .1);
  const LIST = [{ n: "Caminandes 4K", kind: "MKV", down: 1, num: CP, goal: CE, now: [["↓ 31.2 MB/s"], [1.75, "↓ 31.6 MB/s"], [8.25, "↓ 31.2 MB/s"]] }, { n: "Sintel 4K", kind: "MKV", num: "0.7×", goal: "limit 2×", f: .353, now: [["↑ 817 KB/s"], [1.25, "↑ 842 KB/s"], [8.25, "↑ 817 KB/s"]] }, { n: "Godot demos", kind: "ZIP", num: "0.08×", goal: "limit 2×", f: .04, now: "↑ 294 KB/s" }], NEW = { n: "Forest birds FLAC", kind: "FLAC", down: 1, num: BP, goal: "3 min left", now: [["↓ 0.4 MB/s"], [ROW + .55, "↓ 12.4 MB/s"]] };
  function main_(g, t) {
    const go = t < 11 ? Math.pow(seg(t, MIN + .06, MIN + .4), 1.7) : 1 - spring(t - OPEN - .05, 1.9, .86); if (go >= .999) return; const s = lerp(1, .07, go), cx = lerp(MX + MW / 2, ICON[0], Math.pow(clamp(go), 1.25)), cy = lerp(MY + MH / 2, ICON[1], go);
    turned(g, cx, cy, 0, s, s, () => { g.translate(-MW / 2, -MH / 2); as_one(g, () => { g.save(); g.shadowColor = "rgba(20,22,0,.36)"; g.shadowBlur = 24; g.shadowOffsetY = 10; rr(g, 0, 0, MW, MH, 24, C.win); g.restore(); clip(g, 0, 0, MW, MH, 24, () => {
      brandName(g, 26, 19, 200); const p = presses([MIN], t); turned(g, MW - 144, 33, 0, 1 - .16 * p, 1 - .16 * p, () => icon(g, "minus", 0, 0, 30, t > MIN - .3 && t < MIN + .5 ? C.text : C.t2, { lw: 1.9 })); icon(g, "square", MW - 90, 33, 24, C.t2, { lw: 1.9 }); icon(g, "close", MW - 38, 33, 31, C.t2, { lw: 1.9 });
      clip(g, 0, 68, MW, MH - 68, 0, () => { g.fillStyle = C.card; g.fillRect(0, 68, MW, MH - 68); g.save(); g.translate(0, 68); g.scale(MZ, MZ); const back = t < 11, k = back ? spring(t - ROW, 2, .8) : 0; if (k > 0) { g.save(); g.translate(0, TRH * (k - 1)); tableRow(g, RWP, { t, plan: SLIM, f: birds(t), ...NEW }); g.restore(); } LIST.forEach((o, i) => OWN[i](() => { g.save(); g.translate(0, TRH * (i + (back ? spring(t - ROW - .012 * (i + 1), 2, .8) : 0))); tableRow(g, RWP, { t, plan: SLIM, ...(i ? {} : { f: cam(t) }), ...o }); g.restore(); })); g.restore(); });
    }); rr(g, 1, 1, MW - 2, MH - 2, 23, null, { line: C.edge, lw: 2 }); }); });
  }
  // ---- a monitor's bar
  function bar(g, t, i) {
    const x = SX[i], c = x + SW / 2, y = SY + SH - BAR, hop = i ? [MIN + .4].reduce((a, T) => t < T ? a : a - 17 * Math.exp(-6 * (t - T)) * Math.abs(Math.sin(11 * (t - T))), 0) : 0, p = i ? presses([OPEN], t) : 0; g.fillStyle = DARK_; g.fillRect(x, y, SW, BAR); icon(g, "search", c - 72, y + 34, 34, "#9a9ba2", { lw: 1.9 }); icon(g, "globe", c, y + 34, 36, "#ffffff", { lw: 1.9 });
    turned(g, c + 72, y + 33 + hop, 0, 1 - .12 * p, 1 - .12 * p, () => { rr(g, -22, -22, 44, 44, 11, LEMON); g.save(); g.translate(0, -13.5); g.scale(25, 25); g.fillStyle = INK; g.fill(BRAND.sign); g.restore(); }); say(g, "16:20", x + SW - 28, y + 44, 29, "#d5d6db", { al: "right" });
    const here = carried(t)[0] > 420 ? 1 : 0, w1 = lerp(8, 30, here === i ? 1 : 0), open_ = i ? (t < 11 ? 1 - io(t, MIN + .1, MIN + .4) : io(t, OPEN + .05, OPEN + .3)) : 0, w2 = lerp(8, 30, open_); rr(g, c - w1 / 2, y + 61, w1, 5, 2.5, here === i ? LEMON : "#6d6e75"); rr(g, c + 72 - w2 / 2, y + 61, w2, 5, 2.5, "#9a9ba2");
  }
  film({ title: "Two monitors. A magnet link is pressed on a web page, and only a small window opens over the page: Forest birds, Download. The torrent joins the list on the other monitor. The browser is carried to the other monitor, over BoltTorrent's main window, and the small window comes there. The main window is minimised, and the link still opens nothing but the small one.", w: FW, h: H, dur: D, calm: 1.6, tol: .5, mtol: .5, ptol: 3.2, rest: true, draw(g, t) { ground(g, H, () => {
    for (const x of SX) { g.fillStyle = WALL; g.fillRect(x, SY, SW, SH); } g.fillStyle = "#b9c50a"; g.beginPath(); g.arc(560, 1040, 640, 0, TAU); g.fill(); g.fillStyle = "#acb808"; g.beginPath(); g.arc(1190, 1120, 560, 0, TAU); g.fill(); main_(g, t); page(g, t); bar(g, t, 0); bar(g, t, 1);
    // what is round the two screens lies over them: a window that is carried across goes behind it
    g.beginPath(); g.rect(0, 0, FW, H); for (const x of SX) g.roundRect(x, SY, SW, SH, 22); g.fillStyle = LEMON; g.fill("evenodd");
    for (const x of SX) { const c = x + SW / 2; rr(g, c - 62, 790, 124, 76, 0, "#26272b"); rr(g, c - 160, 858, 320, 22, 11, INK); g.beginPath(); g.roundRect(x - 18, SY - 18, SW + 36, SH + 36, 40); g.roundRect(x, SY, SW, SH, 22); g.fillStyle = INK; g.fill("evenodd"); }
    small(g, t); ptr(g, t, HAND, { s: 2.3, press: [P1, X1, [G1, L1], P2, X2, [G2, L2], MIN, P3, X3, OPEN] });
  }); } });
}
