// story
// Search plugins, all at once. Five files are held like a hand of cards and dealt into the window: each sheet stretches into a row and runs into its switch, which goes on; the one that is no good says so and stops nobody.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 a hand of five .py files under the small window "Where to search"                                                        still
//  0.70 it is carried up, the window says what it will do (1.2) · 1.60 let go
//  1.70 dealt, one every 0.16 s (the move of this film): the window grows, a sheet lands as a white band, the band runs into the knob of its switch, the switch goes on. The fourth ends in a warning, and the list makes room   3.3 still
//  7.00 the window is closed, it falls out of the picture; 7.60 the next one comes down, a new hand comes up                       9.0
{
  const D = 9, H = 960, WX = 40, WY = 40, WW = 1360, GX = 84, GW = 1272, HEAD_ = 108, RH_ = 106, G0 = 186, BAN = 122, LET = 1.6, DEAL = 1.68, STEP = .16, FLY = .4, SHUT = 7, NEW = 7.55, SW_ = 196, SH_ = 250;
  // in the order they are dealt, the top one first
  const FILES_ = [["openfilms.py", "Open Films", "openfilms.example · version 1.4", 0], ["linuxtracker.py", "LinuxTracker", "linuxtracker.org · version 2.1", 1], ["publicdomain.py", "Public Domain Torrents", "www.publicdomaintorrents.info · version 1.02", 2], ["oldindex.py", "", "", -1], ["freemusic.py", "Free Music", "freemusic.example · version 1.0", 3]];
  const T0 = i => DEAL + STEP * i, L0 = i => T0(i) + FLY, ban = t => spring(t - T0(3) - .1, 2, .84), rowTop = (t, i) => G0 + (BAN + 18) * ban(t) + HEAD_ + RH_ * i, hall = t => G0 + HEAD_ + 30 - WY + (4 * RH_ - 4) * spring(t - LET - .06, 1.7, .82) + (BAN + 18) * ban(t);
  // the hand: where the pointer is, and with it the fan
  const old = [[-1, 720, 822], [1.45, 742, 560, .85, .1], [3.0, 1240, 880, .95, -.12], [SHUT - .3, 1348, 116, .9, .1], [SHUT + .75, 1540, 420, .6, .1]], next = [[NEW, 720, 1330], [D - .35, 720, 822, 1.0, 0]], hand_ = t => t < NEW ? path2(old, t) : path2(next, t);
  const fan = (t, i) => { const [x, y] = hand_(t < NEW ? Math.min(t, LET) : t), o = t < NEW ? 1 - .32 * io(t, .65, 1.2) : 1, a = (2 - i) * .17 * o, R = 560; return { x: x + Math.sin(a) * R, y: y - 150 - Math.cos(a) * R + R, a, w: SW_, h: SH_ }; };
  function sheet(g, i, p, w, h, r, k) { const [n] = FILES_[i]; g.save(); g.translate(p.x, p.y); g.rotate(p.a); if (k < .5) rr(g, -w / 2 + 5, -h / 2 + 9, w, h, r, "rgba(40,43,0,.28)"); rr(g, -w / 2, -h / 2, w, h, r, "#f7f7f2", { line: "#c9cabb", lw: 2 }); clip(g, -w / 2, -h / 2, w, h, r, () => { if (k > .97) return; const z = 1 - .2 * k; g.translate(-w / 2, -h / 2); g.scale(z, z); say(g, n, 18, 44, 24, INK, { w: 600 }); [[.62, 0], [.8, 22], [.5, 22], [.72, 44], [.4, 22], [.56, 0]].forEach(([l, dx], j) => rr(g, 18 + dx, 74 + j * 27, (SW_ - 60) * l, 9, 4.5, j === 0 || j === 5 ? "#98a30f" : "#b9bab0")); }); g.restore(); }
  const switch_ = (g, x, y, k) => { rr(g, x, y - 23, 82, 46, 23, mix("#45464d", LEMON, k)); g.beginPath(); g.arc(x + 23 + 36 * clamp(k, -.05, 1.05), y, 17, 0, TAU); g.fillStyle = mix("#f7f7f2", "#151600", clamp(k * 1.4 - .3)); g.fill(); };
  function windowOf(g, t, h) {
    rr(g, WX, WY, WW, h, 34, CARD);
    clip(g, WX, WY, WW, h, 34, () => {
      say(g, "Where to search", GX, 116, 48, C.text, { w: 600, track: -.02 }); say(g, "Everything switched on is asked at the same time.", GX, 160, 31, C.t2); icon(g, "close", 1340, 102, 34, C.t2, { lw: 1.9 });
      const b = ban(t); if (b > .02) clip(g, GX, G0, GW, BAN * Math.min(1, b), 20, () => { g.fillStyle = "#3a3122"; g.fillRect(GX, G0, GW, BAN); icon(g, "triangle-alert", GX + 48, G0 + 61, 42, "#ffb224", { lw: 2 }); say(g, "1 plugin was not added", GX + 92, G0 + 53, 34, C.text, { w: 600 }); say(g, "oldindex.py: It doesn't load as a search plugin", GX + 92, G0 + 95, 30, "#c9b993"); });
      const gy = rowTop(t, 0) - HEAD_, gh = h + WY - 30 - gy; rr(g, GX, gy, GW, gh, 22, null, { line: C.line, lw: 2 }); say(g, "Sites", GX + 28, gy + 48, 36, C.text, { w: 600 }); say(g, "A plugin teaches Search one more site.", GX + 28, gy + 86, 30, C.t2);
      rr(g, GX + GW - 24 - 312, gy + 20, 312, 68, 18, "#34353b"); const busy = t > DEAL && t < L0(4) + .1; if (!busy) { icon(g, "plus", GX + GW - 24 - 252, gy + 54, 30, C.text, { lw: 2.4 }); say(g, "Add a site", GX + GW - 24 - 222, gy + 65, 32, C.text, { w: 600 }); } else fig(g, FILES_.map((_, i) => i ? [T0(i), `Adding ${i + 1} of 5…`] : [`Adding 1 of 5…`]), t, GX + GW - 24 - 156 - wd(g, "Adding 1 of 5…", 32, 600) / 2, gy + 65, 32, C.t2, { w: 600, d: .12, lag: 0 });
      clip(g, GX, gy, GW, gh, 22, () => FILES_.forEach(([, n, s, r], i) => { if (r < 0 || t < L0(i) - .03 || t > NEW) return; const y = rowTop(t, r), m = y + RH_ / 2; g.fillStyle = C.line; g.fillRect(GX, y, GW, 2); switch_(g, GX + 28, m, spring(t - L0(i) - .46, 2.4, .72)); say(g, n, GX + 138, m - 6, 36, C.text, { w: 600 }); say(g, s, GX + 138, m + 34, 29, C.t2); icon(g, "ellipsis", GX + GW - 52, m, 34, C.t2, { lw: 2.4 }); }));
      // what the program says while files are held over it
      const o = spring(t - 1, 2.6, .74) * (1 - io(t, LET, LET + .14)); if (o > .02) { g.save(); g.globalAlpha *= .72 * clamp(o); g.fillStyle = "#0a0a0b"; g.fillRect(WX, WY, WW, h); g.restore(); turned(g, 720, WY + 126, 0, .7 + .3 * o, .7 + .3 * o, () => { g.save(); g.globalAlpha *= clamp(o * 1.6); rr(g, -330, -58, 660, 116, 28, "#26272b", { line: LEMON, lw: 5 }); icon(g, "plus", -268, 0, 42, LEMON, { lw: 2.6 }); say(g, "Add these search plugins", -226, 14, 40, C.text, { w: 600 }); g.restore(); }); }
    });
  }
  film({ title: "A hand of five plugin files is carried onto the window “Where to search” and let go. The sheets are dealt into rows, and each runs into its switch, which goes on. One file is no plugin: it is named in a warning, and the other four are added.", w: FW, h: H, dur: D, calm: 4.5, rest: true, mtol: .5, draw(g, t) { ground(g, H, () => {
    if (t < NEW) { const f = into(t, SHUT + .04, SHUT + .5); if (f < 1) { g.save(); g.translate(0, 1000 * f); windowOf(g, t, hall(t)); g.restore(); } } else { g.save(); g.translate(0, -420 * (1 - spring(t - NEW, 1.7, .84))); windowOf(g, 0, hall(0)); g.restore(); }
    // the sheets: in the hand, on their way, and as the band that runs into the switch
    for (let i = 4; i >= 0; i--) { const r = FILES_[i][3]; if (t >= NEW || t < T0(i)) { sheet(g, i, fan(t, i), SW_, SH_, 18, 0); continue; } const q = seg(t, T0(i), L0(i)), k = smooth(q), b = io(t, L0(i) + .1, L0(i) + .44); if (b >= 1) continue;
      const ty = r < 0 ? G0 : rowTop(t, r), th = r < 0 ? BAN : RH_, p = fan(LET, i), kx = r < 0 ? GX + 48 : GX + 28 + 23, w1 = lerp(GW, 34, b), h1 = lerp(th, 34, b * b * b), x1 = lerp(GX + GW / 2, kx, b), y1 = ty + th / 2 + (r < 0 ? 2 * b : 0), arc = Math.sin(Math.PI * q) * 40; if (q < 1) sheet(g, i, { x: lerp(p.x, x1, k), y: lerp(p.y, y1, k) - arc, a: p.a * (1 - k) }, lerp(SW_, w1, Math.pow(k, 1.6)), lerp(SH_, h1, k), 18, k); else rr(g, x1 - w1 / 2, y1 - h1 / 2, w1, h1, lerp(18, 17, b), "#f7f7f2"); }
    ptr(g, t, [], { at: hand_, s: 2.8, press: [[t < 5 ? -.2 : D + 2, LET], SHUT].filter(v => !Array.isArray(v) || t < 5) });
  }); } });
}
