// story
"use strict";
// One press, and the button itself becomes the new version. Threads of light run into it from the whole window while the files change; then the button bursts open, ring after ring in its own shape, and what stands behind the last
// ring is the same window, a version later. Beats (seconds of the film; cause -> answer -> settle):
//  0.00 the window with Update in its title bar, the speeds run                                                                               still, one reads
//  1.00 Update is pressed: the speeds stand, the window goes dark and leans towards the button, threads of light run into it (1.10 … 2.60), it swells with each
//  2.75 it draws itself together      2.85 the burst (the move of this film): rings from sea to lime to lemon and back go out to the farthest corner, 3.62 the poster
//  4.50 the last ring is gone: "What's new in 2.9.1" where Update was, the same filter, the same torrent; the speeds run again                 5.0 … 7.0 still
//  7.20 weeks later: another version is ready, the button says Update again                                                                    8.0
{
  const D = 8, H = 960, PRESS = 1, FROM_ = 1.1, PULL = 2.72, BURST = 2.86, AGAIN = 7.2, HB = 43 + 42 + 4 * TRH, Y0 = (H - HB * Z) / 2, PR = RW - 88, PY = 21.5, W0 = 82, W1 = 158, CX = PR - W0 / 2, N = 17, END = BURST + 1.75, one_ = (g, fn) => g.carry ? g.carry(fn) : fn();
  // ---- the light: the colours of the program's by night (views/update/light.rs), the outermost ring first
  const NIGHT = [[0, "#0068c4"], [.14, "#00b0b0"], [.29, "#34e260"], [.43, "#b2f400"], [.56, "#f2fa28"], [.7, "#c4f400"], [.85, "#28d668"], [1, "#008cba"]], hue = q => { let i = 0; while (i < 6 && q > NIGHT[i + 1][0]) i++; return mix(NIGHT[i][1], NIGHT[i + 1][1], (q - NIGHT[i][0]) / (NIGHT[i + 1][0] - NIGHT[i][0])); };
  const RINGS = Array.from({ length: N }, (_, i) => hue(.06 + .92 * i / (N - 1))), FAR = 470, out_ = (t, i) => { const q = clamp((t - BURST - .034 * i) / 1.15); return FAR * (.3 * q + .7 * (1 - Math.pow(1 - q, 2))); };
  const charge = t => smooth(seg(t, FROM_, PULL)), dark = t => io(t, FROM_, FROM_ + .5), pull = t => io(t, PULL, BURST), grown = (g, d, c, w = W0) => rr(g, PR - w - d, PY - 14 - d, w + 2 * d, 28 + 2 * d, 9 + d, c);
  // the threads: each runs once from somewhere in the window into the button, faster and faster
  const THREADS = Array.from({ length: 80 }, (_, i) => { const a = (-.04 + 1.08 * ((i * .618034) % 1)) * Math.PI, T = FROM_ + .04 + 1.12 * Math.pow(i / 79, .8), far = 120 + 210 * hash(i + 3); return { a, T, far, d: .42 + .1 * hash(i + 9), l: 18 + 34 * hash(i + 21), c: hue(.12 + .5 * hash(i + 5)), w: 1.5 + 1.3 * hash(i + 31) }; });
  const beat = t => THREADS.reduce((m, h) => { const q = t - h.T - h.d; return m + (q > 0 ? .009 * Math.exp(-9 * q) : 0); }, 0);
  function threads(g, t) { THREADS.forEach(h => { const q = (t - h.T) / h.d; if (q <= 0 || q >= 1.02) return; const L = h.far, s = lerp(0, L + h.l, Math.pow(clamp(q), 1.7)); g.save(); g.lineCap = "round"; g.strokeStyle = h.c; g.lineWidth = h.w; g.setLineDash([h.l, 900]); g.lineDashOffset = h.l - s; g.beginPath(); g.moveTo(CX + Math.cos(h.a) * (L + 30), PY + Math.sin(h.a) * (L + 8)); g.lineTo(CX + Math.cos(h.a) * 30, PY + Math.sin(h.a) * 8); g.stroke(); g.restore(); }); }
  // ---- the window; now_: the new version stands in it. Its speeds stand while the light works
  const V = [["↓ 5.1 MB/s", "↓ 4.9 MB/s", "↓ 5.3 MB/s", "↓ 5.0 MB/s"], ["↓ 8.1 MB/s", "↓ 8.4 MB/s", "↓ 7.9 MB/s", "↓ 8.2 MB/s"], ["↑ 2.2 MB/s", "↑ 2.4 MB/s", "↑ 2.1 MB/s", "↑ 2.3 MB/s"], ["↑ 640 KB/s", "↑ 612 KB/s", "↑ 655 KB/s", "↑ 628 KB/s"]].map(([a, b, c, d], i) => [[a], [.45 + .06 * i, b], [4.6 + .07 * i, c], [5.6 + .07 * i, d], [6.6 + .07 * i, a]]);
  const LIST = [{ n: "Arch Linux", kind: "ISO", size: "1.3 GB", tags: ["Linux"], down: 1, num: "64%", goal: "1 min left", f: .645 }, { n: "Europe map", kind: "ZIP", size: "3.9 GB", tags: ["Maps"], down: 1, num: "41%", goal: "4 min left", f: .41, sel: 1 }, { n: "Harbour at dawn", art: "harbour", size: "4.4 GB", tags: ["Video"], num: "4.8×", goal: "5×", f: .96 }, { n: "Night drive", art: "night", kind: "FLAC", size: "412 MB", tags: ["Music"], num: "3.5×", goal: "5×", f: .7 }];
  function pill_(g, t, now_) {
    const k = now_ ? 1 - spring(t - AGAIN, 2.1, .86) : 0, w = lerp(W0, W1, k), p = press(t, PRESS), z = 1 - .07 * p; turned(g, PR - w / 2, PY, 0, z, z, () => { rr(g, -w / 2, -14, w, 28, 9, mix(C.acc, C.up, clamp(k))); if (k > .02) rr(g, -w / 2 + .5, -13.5, w - 1, 27, 8.5, null, { line: mix(C.acc, C.line2, clamp(k)), lw: 1 });
      const old = !now_ || t > AGAIN + .1, ink = mix(C.onacc, C.text, clamp(k)); clip(g, -w / 2, -14, w, 28, 9, () => { if (old) { const q = now_ ? out(t, AGAIN + .1, AGAIN + .34) : 1; g.save(); g.translate(0, 22 * (1 - q)); icon(g, "refresh-cw", -w / 2 + 18, 0, 14.5, C.onacc, { lw: 2.2 }); say(g, "Update", -w / 2 + 31, 4.6, 12.8, C.onacc, { w: 600 }); g.restore(); } else { const q = into(t, AGAIN, AGAIN + .1); g.save(); g.translate(0, -22 * q); icon(g, "newspaper", -w / 2 + 18, 0, 14.5, C.acc); say(g, "What's new in 2.9.1", -w / 2 + 31, 4.5, 12.4, ink, { w: 600 }); g.restore(); } }); });
  }
  function window_(g, t, now_) {
    g.fillStyle = C.win; g.fillRect(-20, -20, RW + 40, HB + 40); brandName(g, 13, 15.5, 88); rr(g, 111, 7, 92, 29, 11, C.up); icon(g, "arrow-up-down", 126, PY, 13.5, C.acc, { lw: 2.4 }); say(g, "Torrents", 140, 26, 12.8, C.text, { w: 600 }); [["minus", RW - 66, 14], ["square", RW - 42, 11.5], ["close", RW - 18, 14.5]].forEach(([s, x, z]) => icon(g, s, x, PY, z, C.t2, { lw: 1.9 }));
    const y = 64; g.fillStyle = C.line; g.fillRect(0, 42.5, RW, 1); [["All", "8", 13, 50], ["Active", "4", 66, 76], ["Stopped", "2", 146, 84]].forEach(([a, c, x, bw], i) => { if (i === 1) rr(g, x, y - 13, bw, 26, 13, C.pill); say(g, a, x + 12, y + 4.5, 12.6, i === 1 ? C.pillInk : C.t2, { w: i === 1 ? 600 : 500 }); say(g, c, x + bw - 11, y + 4.5, 12.2, i === 1 ? C.pillN : C.t3, { al: "right" }); });
    rr(g, RW - 163, y - 14, 150, 28, 9, C.up); icon(g, "search", RW - 146, y, 14, C.t2); say(g, "Find in the list", RW - 131, y + 4.5, 12.8, C.t3);
    LIST.forEach((o, i) => OWN[i](() => at(g, 85 + i * TRH, () => { line(g, RW, { show: 1, ...o, now: V[i], t, last: 1 }); rule(g, 0); }))); pill_(g, t, now_);
  }
  const about = (g, s, fn) => { g.save(); g.translate(CX, PY); g.scale(s, s); g.translate(-CX, -PY); one_(g, fn); g.restore(); }, U = (x, y) => [LX + x * Z, Y0 + y * Z];
  const HAND = [[-1, ...U(184, 274)], [PRESS - .04, ...U(CX + 10, 31), .72, .12], [2.2, ...U(184, 274), .85, -.12]];
  film({ title: "The window of BoltTorrent with a button Update in its title bar. It is pressed once, the window goes dark and threads of light run into the button. Then the button bursts open in rings from blue through lime to lemon that go out through the whole window, and behind them stands the new version with the same filter and the same torrent; What's new in 2.9.1 stands where the button was.",
    w: FW, h: H, dur: D, calm: 3.62, rest: true, tol: .3, mtol: .6, ptol: 2.4, draw(g, t) { ground(g, H, () => { inZ(g, LX, Y0, Z, () => {
      shade(g, 0, 0, RW, HB, 15, "40,43,0", .42, 12, 5); clip(g, 0, 0, RW, HB, 15, () => {
        const c = charge(t), last = out_(t, N), going = t >= BURST && t < END;
        if (t < END) { about(g, 1 - .022 * c + .07 * io(t, BURST, BURST + .7), () => window_(g, t, 0)); const d = dark(t); if (d > 0) { g.fillStyle = `rgba(8,10,12,${(.5 * d).toFixed(3)})`; g.fillRect(0, 0, RW, HB); } }
        if (t > FROM_ && t < BURST + .2) { const k = c * (1 - pull(t)) , b = beat(t) * 60; [[46, .1, 0], [27, .16, 1], [12, .3, 2]].forEach(([d, a, i]) => OWN[i](() => { const w = d * k + b * (3 - i) * .5; if (w > .2) { g.save(); g.globalAlpha *= a * Math.min(1, 3 * c); grown(g, w, ["#34e260", "#8fee30", "#d8f71a"][i]); g.restore(); } })); threads(g, t); }
        const core = t => { const k = io(t, FROM_, FROM_ + .5), e = io(t, BURST, BURST + .3); turned(g, CX, PY, 0, 1 + .1 * c + beat(t) - .3 * pull(t) + .2 * e, 1 + .16 * c + beat(t) - .36 * pull(t) + .2 * e, () => { g.save(); g.globalAlpha *= k; rr(g, -W0 / 2, -14, W0, 28, 9, mix(mix(LEMON, "#fbfdc4", c), "#f2fa28", e)); g.restore(); }); };
        if (t > FROM_ && t < BURST) core(t);
        if (going) {
          RINGS.forEach((col, i) => { const d = out_(t, i); if (d > 0 && !(i + 1 < N && out_(t, i + 1) >= FAR)) grown(g, d, col); });
          // silk: rays that lie on the rings and turn a little, each set its own way
          clipTo(g, out_(t, 2), () => [0, 1].forEach(s => { g.save(); g.translate(CX, PY); g.rotate((s ? -.1 : .1) * (t - BURST)); g.strokeStyle = s ? "rgba(255,255,230,.26)" : "rgba(0,60,40,.1)"; g.lineWidth = s ? 1.1 : 1.6; g.beginPath(); for (let i = 0; i < 46; i++) { const a = TAU * (i + .8 * hash(i + 50 * s)) / 46, r0 = 30 + 60 * hash(i + 7 + 50 * s); g.moveTo(Math.cos(a) * r0, Math.sin(a) * r0); g.lineTo(Math.cos(a) * 620, Math.sin(a) * 620); } g.stroke(); g.restore(); }));
        }
        if (going && t < BURST + .034 * 9 + .03) core(t);   // the button is the source until the lemon rings are born in it
        if (t >= END) window_(g, t, 1); else if (going && last > 0) clipTo(g, last, () => about(g, .93 + .07 * spring(t - BURST - .5, 1.15, .82), () => window_(g, t, 1)));
      }); rr(g, .5, .5, RW - 1, HB - 1, 14.5, null, { line: C.line2, lw: 1 }); });
      ptr(g, t, HAND, { s: 2.6, press: [PRESS] });
    }); } });
  function clipTo(g, d, fn) { if (d > 0) clip(g, PR - W0 - d, PY - 14 - d, W0 + 2 * d, 28 + 2 * d, 9 + d, fn); }
}
