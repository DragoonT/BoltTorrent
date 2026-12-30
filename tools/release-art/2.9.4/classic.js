// story
"use strict";
// Classic, the window itself. What it was is one plate; what it is now lies on a darker ground in two sheets. One line of the old General tab, "Done … 65.0%", is what the film turns on: the long strip of pieces folds up to the
// left, its small figure grows into the large one, and in the room it leaves the graph of the speed stands up. The View menu does it, one press there and one press back.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 the new window; the speed breathes, the newest column with it                                                     still, one reads
//  1.75 View is pressed, its menu unfolds · 2.75 Classic as before: the sheets close into one plate, the graph sinks, the large figure goes back to the end of its strip, dashes and bars come (3.6)      still
//  5.25 View · 6.00 Classic as before, with its tick now: the plate comes apart (the move of this film): sheets 6.05, strip and figure 6.1 … 6.7, columns 6.3 … 7.1, dashes and full bar go row by row    7.2 still, the poster
// 10.50 the beginning
{
  const D = 10.5, H = 960, Z_ = 2.4, WX = 34, WY = 17, W2 = (FW - 2 * WX) / Z_, H2 = (H - 2 * WY) / Z_, V1 = 1.75, OLD = 2.75, V2 = 5.25, NEW = 6;
  const N_ = { ground: "#0b0b0d", bg: "#17171a", line: "#29292d", sel: "#2b2b30", t2: "#a9a9b1", t3: "#8b8b93", blue: "#5a97ff", green: LEMON, track: "#303035" }, O_ = { ground: "#111113", bg: "#111113", line: "#232326", sel: "#1f2633", t2: "#a1a1aa", t3: "#85858c", blue: "#2563eb", green: "#3ecf8e", track: "#2a2a2e" }, TX_ = "#f2f2f3";
  // 1 is the new window, 0 the old one. a: seconds after the press for the old, b: for the new
  const go = (t, a, b, f = 1.8, z = .88) => t < OLD + a ? 1 : t < NEW + b ? 1 - spring(t - OLD - a, 1.9, 1) : spring(t - NEW - b, f, z), run = (t, a, b, d = .3) => t < OLD + a ? 1 : t < NEW + b ? 1 - smooth((t - OLD - a) / d) : smooth((t - NEW - b) / d);
  const T1 = 76, HEAD_ = 28, RH_ = 34, T2 = T1 + HEAD_ + 3 * RH_, GAPY = 8, STRIP = 37, P1 = T2 + GAPY, F = { fam: "Inter", w: 500, track: 0 }, t_ = (g, s, x, y, z, c, o = {}) => txt(g, s, x, y, z, c, { ...F, ...o });
  const SPEED = [["5.9 MB/s"], [1, "6.1 MB/s"], [4.25, "5.8 MB/s"], [7.75, "6.2 MB/s"], [9.25, "5.9 MB/s"]], VAL = [[0, .92], [1, .97], [4.25, .88], [7.75, 1], [9.25, .92]];
  const PAST = [.52, .58, .5, .62, .66, .6, .72, .68, .74, .7, .8, .76, .7, .82, .88, .84, .78, .86, .9, .86, .94], NB = PAST.length + 1;
  const COL = { name: 40, bar: 178, bw: 58, pc: 286, st: 298, down: 478, up: 558 };
  const ROWS_ = [["Open Movies 4K", "film", "#ec4899", .65, "65.0%", "Downloading", DOWN, "blue", SPEED, "174 KB/s"], ["Nature sounds", "music", "#f59e0b", .41, "41.0%", "Paused", "circle-pause", "", "", ""], ["Sintel 4K", "film", "#ec4899", 1, "100%", "Seeding", UPL, "green", "", "817 KB/s"]];
  // pieces that are here, as shares of the strip: 65 % of it
  const GAPS = [.21, .27, .36, .44, .475, .55, .585, .63, .66, .7, .725, .77, .8, .84, .865, .9, .925, .955, .98], WID = [.008, .01, .02, .012, .02, .02, .02, .014, .022, .012, .03, .012, .026, .012, .024, .012, .02, .014, .02];
  const dash = (g, x, y, k) => { if (k > .02) rr(g, x - 11 * k, y - .7, 11 * k, 1.4, .7, O_.t3); };
  // a figure and its unit: the unit is paler in the new window
  const pair = (g, v, t, x, y, c, k, o = {}) => cell(g, v, t, x, y, 13, c, { al: "right", w: k > .5 ? 600 : 500, ...o });
  function rows(g, t, e) {
    ROWS_.forEach(([n, ic, tint, f, pc, st, si, sc, down, up], i) => OWN[i](() => {
      const y = T1 + HEAD_ + i * RH_, m = y + RH_ / 2, k = run(t, .06 + .05 * i, .16 + .07 * i, .3), in_ = 8 * e, stands = st === "Paused", whole = f === 1;
      if (!i) { rr(g, in_ + 4 * e, y + 1 * e, W2 - 2 * in_ - 8 * e, RH_ - 2 * e, 7 * e, mix(O_.sel, N_.sel, k)); rr(g, in_ + 4 * e, y + 8 * e, 3, RH_ - 16 * e, 1.5 * e, mix(O_.blue, LEMON, k)); }
      const x = 5 * e; if (k < 1) turned(g, 21 + x, m, 0, 1 - k, 1 - k, () => rr(g, -10, -10, 20, 20, 5, mix(O_.bg, tint, .2))); icon(g, ic, 21 + x, m, 13.5, mix(tint, N_.t2, k));
      t_(g, n, COL.name + x, m + 4.6, 13.2, mix(TX_, N_.t2, stands ? k : 0), { w: k > .5 ? 600 : 500 });
      const w = COL.bw * (whole ? 1 - k : 1); if (w > .5) { rr(g, COL.bar, m - 2.5, w, 5, 2.5, mix(O_.track, N_.track, k)); rr(g, COL.bar, m - 2.5, w * f, 5, 2.5, whole ? "#36875f" : stands ? "#8f8f97" : mix(O_.blue, N_.blue, k)); }
      t_(g, pc, COL.pc, m + 4.6, 13, whole ? mix(TX_, N_.t3, k) : TX_, { al: "right" });
      icon(g, si, COL.st + 8, m, 15, sc ? mix(O_[sc], N_[sc], k) : N_.t3, { lw: 2 }); t_(g, st, COL.st + 20, m + 4.6, 13, i ? mix(TX_, N_.t2, k) : TX_);
      if (down) pair(g, down, t, COL.down - x, m + 4.6, mix(TX_, N_.blue, k), k); else dash(g, COL.down - x, m, 1 - k); if (up) pair(g, up, t, COL.up - x, m + 4.6, mix(TX_, LEMON, k), k); else dash(g, COL.up - x, m, 1 - k);
      if (i < 2) { g.fillStyle = mix(O_.line, N_.line, k); g.fillRect(18 * e, y + RH_ - .5, W2 - 36 * e, 1); } }));
  }
  function head(g, e, k) { [["Name", 12 + 7 * e], ["Progress", COL.bar], ["Status", COL.st], ["Down", COL.down - 5 * e, 1], ["Up", COL.up - 5 * e, 1]].forEach(([s, x, r]) => t_(g, s, x, T1 + 18.5, 12, mix(O_.t3, N_.t3, k), { al: r ? "right" : "left" })); g.fillStyle = mix(O_.line, N_.line, k); g.fillRect(0, T1 + HEAD_ - .5, W2, 1); }
  // ---- the General tab: Y is where its contents begin
  function general(g, t, e, k) {
    const Y = P1 + STRIP - 4 * (1 - e), c = go(t, .1, .1, 1.7, .86), L_ = lerp(12, 20, e), blue = mix(O_.blue, N_.blue, k), R_ = W2 - 12;
    // the strip of pieces: over the whole width with its word before it, or under the large figure
    const sx = lerp(84, L_, c), sw = lerp(R_ - 52 - 84, 206, c), sy = lerp(Y + 15, Y + 97, c), sh = lerp(13, 11, c); clip(g, sx, sy, sw, sh, 0, () => { g.fillStyle = blue; g.fillRect(sx, sy, sw, sh); GAPS.forEach((a, i) => { g.fillStyle = mix("#26262b", "#2c2c31", k); g.fillRect(sx + sw * a, sy, sw * WID[i] * 1.05, sh); }); });
    // what only the old one says
    const old = run(t, .36, -.02, .24), off = (i, x, y, w, fn) => { const a = clamp(old * 1.6 - i * .1); if (a >= 1) return; if (a <= 0) return fn(); clip(g, x, y - 13, w * (1 - a), 18, 0, fn); };
    off(0, 12, Y + 26, 66, () => t_(g, "Done", 12, Y + 26, 13, O_.t2));
    [["Time left", "1 h 4 min", "Seeds", "4 of 38"], ["Downloaded", "41.6 GB of 64.0 GB", "Peers", "22 of 61"], ["Uploaded", "1.2 GB", "Ratio", "0.03"]].forEach(([a, b, d, v], i) => OWN[i](() => { const y = Y + 55 + 23 * i; off(i + 1, 12, y, 240, () => { t_(g, a, 12, y, 13, O_.t2); t_(g, b, 100, y, 13, TX_); }); off(i + 2, 300, y, 240, () => { t_(g, d, 300, y, 13, O_.t2); t_(g, v, 372, y, 13, TX_); }); }));
    // the figure: 65.0% at the end of the strip, or 65.0 and its sign over it
    const z = lerp(13, 43, c), nx = lerp(R_ - 41, L_ - 2, c < .12 ? 0 : (c - .12) / .88), ny = lerp(Y + 26, sy - lerp(7, 12, c), smooth(clamp(c / .28))), nw = wide(g, "65.0", z, 600, "InterDisplay", -.012); txt(g, "65.0", nx, ny, z, TX_, { w: 600 }); txt(g, "%", nx + nw + 3 * c + .5, ny, lerp(13, 18, c), mix(TX_, N_.t3, c), { w: 500 });
    // what only the summary says
    const fresh = (b, x, y, w, h, fn) => { const a = t < OLD ? 1 : t < NEW ? 1 - smooth((t - OLD) / .11) : run(t, 0, b, .26); if (a >= 1) return fn(); if (a > .01) clip(g, x, y, w, h, 0, () => { g.save(); g.translate(0, h * (1 - a)); fn(); g.restore(); }); };
    fresh(.42, L_, Y + 8, 200, 18, () => t_(g, "Open Movies 4K", L_, Y + 22, 14, TX_, { w: 600 })); fresh(.47, L_, Y + 28, 200, 18, () => { icon(g, DOWN, L_ + 7, Y + 37, 14, N_.blue); t_(g, "Downloading, 1 h 4 min left", L_ + 20, Y + 41.6, 13, N_.t2); }); fresh(.52, L_ + 120, Y + 70, 90, 18, () => t_(g, "of 64.0 GB", L_ + 206, Y + 84, 13, N_.t2, { al: "right" }));
    const GX = 254, GW = 168, p = GW / NB, base = Y + 108; fresh(.42, GX, Y + 8, GW, 18, () => { t_(g, "Speed", GX, Y + 22, 14, TX_, { w: 600 }); icon(g, "arrow-down", GX + GW - 66, Y + 17.4, 13, N_.blue, { lw: 2.4 }); cell(g, SPEED, t, GX + GW, Y + 22, 13, N_.blue, { al: "right", w: 600 }); });
    for (let i = 0; i < NB; i++) { const last = i === NB - 1, up = t < OLD ? 1 : t < NEW + .3 ? 1 - smooth((t - OLD - .003 * (NB - i)) / .14) : spring(t - NEW - .26 - .016 * i, 2, .76), h = 74 * (last ? chase(VAL.map(([a, v]) => [a, v, 1.6, .9]), t) : PAST[i]) * up; if (h > .4) rr(g, GX + i * p, base - h, p - 1.8, h, 1.8, last ? N_.blue : mix(N_.bg, N_.blue, .3 + .42 * i / NB)); }
    [["Peers", "22 of 61"], ["Seeds", "4 of 38"], ["Ratio", "0.03"], ["Uploaded", "1.2 GB"]].forEach(([a, v], i) => OWN[i](() => fresh(.5 + .05 * i, 444, Y + 8 + 25 * i, 112, 20, () => { t_(g, a, 446, Y + 22 + 25.5 * i, 13, N_.t3); t_(g, v, W2 - 20, Y + 22 + 25.5 * i, 13, TX_, { al: "right" }); })));
  }
  const ITEMS = [["Statistics", 0], ["Switch theme", 0], ["Look: Tablo", 0], ["Look: Classic", 1], ["Classic as before", 2]], MX = 196, MY = 34, MW = 206, IH = 32;
  function menu(g, t) { for (const [T, P_, was] of [[V1, OLD, 0], [V2, NEW, 1]]) { if (t < T || t > P_ + .4) continue; const k = spring(t - T - .03, 2.6, .92) * (1 - smooth((t - P_ - .06) / .16)), h = (12 + IH * ITEMS.length) * k; if (h < 2) continue;
    shade(g, MX, MY, MW, h, 11, "0,0,0", .6, 12, 5, Z_); clip(g, MX, MY, MW, h, 11, () => { g.fillStyle = "#1f1f23"; g.fillRect(MX, MY, MW, 220); ITEMS.forEach(([s, c], i) => { const y = MY + 6 + IH * i, hot = i === 4 ? io(t, P_ - .32, P_ - .2) : 0, q = i === 4 ? press(t, P_) : 0; turned(g, MX + MW / 2, y + IH / 2, 0, 1 - .05 * q, 1 - .05 * q, () => { if (hot > .01) rr(g, -MW / 2 + 5, -IH / 2, MW - 10, IH, 7, mix("#1f1f23", "#3a3a41", hot)); t_(g, s, -MW / 2 + 38, 5, 14, TX_, { w: i === 4 ? 600 : 500 }); if (c === 1 || c === 2 && was) icon(g, "check", -MW / 2 + 22, 0, 15, TX_, { lw: 2.4 }); }); }); }); rr(g, MX + .5, MY + .5, MW - 1, h - 1, 10.5, null, { line: "#3a3a40", lw: 1 }); } }
  const U = (x, y) => [WX + x * Z_, WY + y * Z_], ITEM = U(MX + 128, MY + 6 + IH * 4.5), HAND = [[-1, ...U(420, 420)], [V1 - .04, ...U(219, 24), .85, .12], [OLD - .04, ...ITEM, .6, -.14], [3.9, ...U(505, 325), .9, .1], [V2 - .04, ...U(219, 24), .8, .12], [NEW - .04, ...ITEM, .5, -.14], [7.3, ...U(420, 420), 1, .1]];
  film({ title: "The new look of Classic in BoltTorrent. The table and the details lie on a darker ground as two sheets, and General shows a large 65.0 percent beside a graph of the speed. View, Classic as before is pressed, and the window is one plate again, with dashes and a full bar in its rows. The same press brings the new look back.",
    w: FW, h: H, dur: D, calm: 8.6, rest: true, tol: .3, mtol: .7, ptol: 3.2, draw(g, t) { ground(g, H, () => {
      inZ(g, WX, WY, Z_, () => { shade(g, 0, 0, W2, H2, 14, "40,43,0", .42, 12, 5, Z_); const e = go(t, .1, .03), k = run(t, .04, .06, .32), q = 8 * e; clip(g, 0, 0, W2, H2, 14, () => {
        g.fillStyle = mix(O_.ground, N_.ground, k); g.fillRect(0, 0, W2, H2);
        // title and toolbar
        rr(g, 11, 8, 21, 21, 5.5, LEMON); g.save(); g.translate(21.5, 12); g.scale(12, 12); g.fillStyle = INK; g.fill(BRAND.sign); g.restore(); t_(g, "BoltTorrent", 40, 23.4, 13.4, TX_, { w: 600 });
        for (const [T, P_] of [[V1, OLD], [V2, NEW]]) { const a = io(t, T - .2, T - .06) * (1 - io(t, P_ + .06, P_ + .2)); if (a > .01) rr(g, 196, 7, 47, 24, 7, mix(mix(O_.ground, N_.ground, k), "#2c2c31", a)); } { const p = presses([V1, V2], t); turned(g, 219.5, 19, 0, 1 - .1 * p, 1 - .1 * p, () => t_(g, "View", 0, 4.6, 13.4, TX_, { al: "center" })); } [["File", 134], ["Edit", 169], ["Tools", 247], ["Help", 293]].forEach(([s, x]) => t_(g, s, x, 23.4, 13.4, N_.t2)); [["minus", W2 - 78, 14], ["square", W2 - 48, 11], ["close", W2 - 20, 14]].forEach(([s, x, z]) => icon(g, s, x, 19, z, N_.t2, { lw: 1.9 }));
        rr(g, 9, 40, 74, 29, 8, mix(TX_, LEMON, k)); icon(g, "plus", 27, 54.5, 14, INK, { lw: 2.4 }); t_(g, "Add", 40, 59.2, 13.4, INK, { w: 600 }); [["link", 108], ["telescope", 139], ["rss", 170], ["fill/play", 210], ["fill/pause", 241], ["trash", 272]].forEach(([s, x]) => icon(g, s, x, 54.5, 15, N_.t2, { lw: 2 })); rr(g, 374, 40, W2 - 374 - 9, 29, 8, mix("#17171a", "#17171a", k), { line: "#303035", lw: 1 }); icon(g, "search", 390, 54.5, 14, N_.t2); t_(g, "Filter torrents", 404, 59.2, 13, N_.t3);
        // the two sheets, or the plate
        const r = 10 * clamp(e), b1 = T2 + 0, y2 = lerp(T2, P1, e), x = q; clip(g, x, T1, W2 - 2 * x, b1 - T1, r, () => { g.fillStyle = mix(O_.bg, N_.bg, k); g.fillRect(0, T1, W2, 200); head(g, e, k); rows(g, t, e); });
        clip(g, x, y2, W2 - 2 * x, H2 - q - y2, r, () => { g.fillStyle = mix(O_.bg, N_.bg, k); g.fillRect(0, y2, W2, 300); const y = y2 + STRIP / 2, s = x + 5; rr(g, s, y - 13, 84, 26, 7, "#2a2a2f"); icon(g, "fill/info", s + 16, y, 15, TX_); t_(g, "General", s + 28, y + 4.6, 13, TX_); [["notebook", 0], ["server", 1], ["users", 2], ["cloud", 3], ["files", 4], ["gauge", 5]].forEach(([n, i]) => icon(g, n, s + 106 + 30 * i, y, 15, N_.t2)); { const gx = W2 - x - 48, on = t < OLD ? 1 : t < NEW ? 1 - smooth((t - OLD) / .14) : run(t, 0, .3, .26), dy = 30 * (1 - on); if (on > .004) clip(g, gx - 14, y - 14, 58, 28, 0, () => { rr(g, gx - 13, y - 13 + dy, 26, 26, 7, "#2a2a2f"); icon(g, "layout-dashboard", gx, y + dy, 15, TX_); icon(g, "list", gx + 29, y + dy, 15, N_.t2); }); } g.fillStyle = mix(O_.line, N_.line, k); g.fillRect(0, y2 + STRIP - .5, W2, 1); general(g, t, e, k); });
        const l = 1 - clamp(e * 5); if (l > .01) { g.fillStyle = O_.line; for (const y of [T1, T2]) g.fillRect(0, y - l / 2, W2, l); } if (e > .05) { const c = mix(O_.bg, N_.line, clamp(e)); rr(g, x + .5, T1 + .5, W2 - 2 * x - 1, b1 - T1 - 1, Math.max(0, r - .5), null, { line: c, lw: 1 }); rr(g, x + .5, y2 + .5, W2 - 2 * x - 1, H2 - q - y2 - 1, Math.max(0, r - .5), null, { line: c, lw: 1 }); }
        menu(g, t);
      }); rr(g, .5, .5, W2 - 1, H2 - 1, 13.5, null, { line: C.edge, lw: 1 }); });
      ptr(g, t, HAND, { s: 2.4, press: [V1, OLD, V2, NEW] });
    }); } });
}
