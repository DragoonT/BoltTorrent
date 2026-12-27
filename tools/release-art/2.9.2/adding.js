// story
"use strict";
// The wait moves out. A disk that sleeps needs half a minute, and it is the disk's half minute, not yours: a quarter of a second after the press the dialog closes over its button, the button is a lemon disc, rolls over to the
// disk and is the clock on its platter. In the window the torrent stands in the list and you go on. When the clock is round, the disc comes back and wakes the row. Beats (seconds of the film; cause -> answer -> settle):
//  0.00 the add dialog in the window, beside it a disk that sleeps                                                              still, one reads
//  1.00 Download is pressed: Starting…       1.25 the dialog closes over its button, the list is under it, the torrent in it: Adding…, waiting for the disk
//  1.60 the button rolls over to the disk (the move of this film) and lies down on the platter as its clock (2.20): 30 s in 5.4, the platter wakes and turns, faster and faster
//  3.75 meanwhile another torrent is started in the list; Arch Linux goes from 64 % to 91 %                                     4.6 the poster
//  7.60 thirty seconds: the ring closes into the disc, 7.75 it goes back and lands on the row (8.35), which downloads           9.0 still
// 10.25 Add: the next dialog comes up, the disk goes back to sleep                                                              11.5
{
  const D = 11.5, H = 960, S = 2.5, WX = 36, WW = 852, WP = WW / S, TB = 50, HP = TB + 5 * TRH, WY = (H - HP * S) / 2, PRESS = 1, LET = 1.25, ROLL = 1.6, LAND = 2.2, FULL = 7.6, HOME = 8.35, PLAY = 3.75, AGAIN = 10.25, ME = 2;
  const DX = 926, DW = 478, PX = DX + DW / 2, PY = WY + 262, R = 212, BLUE = C.down, one_ = (g, fn) => g.carry ? g.carry(fn) : fn(), U = (x, y) => [WX + x * S, WY + y * S], sec = t => 30 * clamp((t - LAND) / (FULL - LAND));
  const jolt = (t, T, a, f = 26, z = 10) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T));
  // ---- the list
  const plan = { w: WP, pic: 38, nx: 62, name: 150, way: 84, wx: WP - 14 - 84, by: 41.5, day: 0, dx: 0, sum: 0, sx: 0, now: 90, ax: WP - 21 - 90, more: 0, slim: 1, apart: 0 }, ARCH = 1.3 * 1024, MAP = 3.9 * 1024, arch = t => .64 * ARCH + 12 * sec(t), map = t => .22 * MAP + 8.1 * sec(t), mine = t => 6.4 * Math.max(0, t - HOME);
  const LIST = [
    { n: "Arch Linux", kind: "ISO", down: 1, num: follow(t => pct(arch(t) / ARCH), LAND, FULL, .6), goal: follow(t => eta((ARCH - arch(t)) / 1024, 12), LAND, FULL, .6), f: t => arch(t) / ARCH, now: "↓ 12.0 MB/s" },
    { n: "Europe map", kind: "ZIP", down: 1, num: follow(t => pct(map(t) / MAP), LAND, FULL, .6), goal: "6 min left", f: t => map(t) / MAP, now: "↓ 8.1 MB/s" },
    { n: "Field recordings", kind: "FLAC", down: 1, off: [[1], [HOME, 0]], size: [["3.4 GB"], [HOME, "0%"]], said: [["waiting for the disk"], [HOME, "9 min left"]], f: t => t < HOME ? undefined : mine(t) / 3482, now: [["Adding…"], [HOME, "↓ 6.4 MB/s"]], sel: 1 },
    { n: "Harbour at dawn", pic: "harbour", num: "4.8×", goal: "5×", f: () => .96, now: "↑ 2.2 MB/s" },
    { n: "Night drive", pic: "night", num: "3.5×", goal: "5×", f: () => .7, off: [[1], [PLAY + .04, 0]], now: [["Paused"], [PLAY + .1, "↑ 640 KB/s"]], hover: [[0], [PLAY - .42, 1], [PLAY + .55, 0]] }];
  const push = (t, i) => i === ME ? jolt(t, HOME, 3.2) : jolt(t, HOME + .03 * Math.abs(i - ME), 2 * Math.sign(i - ME));
  function list_(g, t) {
    g.fillStyle = C.win; g.fillRect(0, 0, WP, TB); rr(g, 12, 12, 50, 26, 13, C.pill); say(g, "All", 24, 29.6, 12.8, C.pillInk, { w: 600 }); cell(g, [["4"], [LET + .05, "5"], [AGAIN + .45, "4"]], t, 47, 29.6, 12.4, C.pillN); say(g, "Active", 74, 29.6, 12.8, C.t2); cell(g, [["3"], [PLAY + .1, "4"], [HOME, "5"], [AGAIN + .45, "3"]], t, 119, 29.6, 12.4, C.t3);
    const p = press(t, AGAIN); turned(g, WP - 12 - 36, 25, 0, 1 - .07 * p, 1 - .07 * p, () => { rr(g, -36, -14.5, 72, 29, 14.5, C.acc); icon(g, "plus", -16, 0, 15, C.onacc, { lw: 2.4 }); say(g, "Add", -3, 4.7, 13.4, C.onacc, { w: 600 }); });
    LIST.forEach((o, i) => OWN[i](() => { g.save(); g.translate(0, TB + i * TRH + push(t, i)); one_(g, () => tableRow(g, WP, { ...o, t, plan, f: o.f(t), pic: o.pic ? artOf(o.pic) : null, covers: 1, last: i === 4 })); g.restore(); }));
  }
  // ---- the dialog over the list: it closes over its button, and comes up from below
  const BW = 114, BR = WP - 16, BY = HP - 30, B0 = [BR - BW, BY - 17, BW, 34];
  function dialog(g, t, bare) {
    const w = (x, y, s, z, c, o) => say(g, x, y, s, z, c, o); if (!bare) { g.fillStyle = C.card; g.fillRect(-10, TB - 10, WP + 20, HP); } say(g, "Field recordings", 18, TB + 35, 20, C.text, { w: 600 }); say(g, "12 files, 3.4 GB", 18, TB + 57, 13, C.t2, { w: 400 }); icon(g, "close", WP - 25, TB + 29, 16, C.t2);
    rr(g, 18, TB + 76, WP - 36, 56, 9, null, { line: C.line2, lw: 1 }); icon(g, "folder", 41, TB + 104, 20, C.t2); say(g, "E:\\Archive", 62, TB + 99, 14, C.text, { w: 600 }); say(g, "1.2 TB free, enough", 62, TB + 118, 12.8, C.t2, { w: 400 });
    [["01 — Harbour.flac", "310 MB"], ["02 — Forest.flac", "284 MB"]].forEach(([n, s], i) => { const y = TB + 158 + 32 * i; checkBox(g, 28, y, 1, 1.08); say(g, n, 46, y + 4.8, 13.6, C.text); say(g, s, WP - 20, y + 4.6, 12.8, C.t3, { al: "right", w: 400 }); });
    g.fillStyle = C.line; g.fillRect(0, HP - 59, WP, 1); rr(g, B0[0] - 84, BY - 17, 76, 34, 9, C.up); say(g, "Cancel", B0[0] - 46, BY + 4.7, 13, C.text, { al: "center", w: 600 });
  }
  const button_ = (g, t) => { const p = press(t, PRESS), z = 1 - .07 * p; turned(g, B0[0] + BW / 2, BY, 0, z, z, () => { rr(g, -BW / 2, -17, BW, 34, 9, C.acc); icon(g, "inbox", -BW / 2 + 21, 0, 16, C.onacc); cell(g, [["Download"], [PRESS + .02, "Starting…"]], t, -BW / 2 + 36, 4.7, 13.2, C.onacc, { w: 600 }); }); };
  // ---- the lemon: button, disc, clock, disc, row. In the picture's units: [x, y, w, h, r]
  const C0 = 34 * S / 2 + 4, HUB = 46, BTN = [...U(B0[0], B0[1]), BW * S, 34 * S], ROWC = U(15 + 19, TB + ME * TRH + TRH / 2);
  function disc(g, t) {
    if (t < LET || t > HOME + .3) return; const go = clamp((t - ROLL) / (LAND - ROLL)), back = clamp((t - FULL - .15) / (HOME - FULL - .15)), cx0 = BTN[0] + BTN[2] / 2, cy0 = BTN[1] + BTN[3] / 2;
    if (t < ROLL + .001) { const k = io(t, LET + .1, ROLL), w = lerp(BTN[2], 2 * C0, k), h = lerp(BTN[3], 2 * C0, k); rr(g, cx0 - w / 2, cy0 - h / 2, w, h, lerp(9 * S, C0, k), LEMON); inZ(g, ...U(0, 0), S, () => { const q = 1 - io(t, LET + .02, LET + .16); if (q > .02) clip(g, ...B0, 9, () => { g.save(); g.translate(0, -24 * (1 - q)); icon(g, "inbox", B0[0] + 21, BY, 16, C.onacc); say(g, "Starting…", B0[0] + 36, BY + 4.7, 13.2, C.onacc, { w: 600, track: .005 }); g.restore(); }); }); return; }
    const fly = (k, a, b, up) => { const q = smooth(Math.pow(k, .92)), s = 1 + .16 * Math.sin(Math.PI * k); return [lerp(a[0], b[0], q), lerp(a[1], b[1], q) - up * Math.sin(Math.PI * q), s]; }; if (t < LAND) { const [x, y, s] = fly(go, [cx0, cy0], [PX, PY], 60), r = lerp(C0, HUB, go) * s; rr(g, x - r, y - r, 2 * r, 2 * r, r, LEMON); }
    else if (t >= FULL + .15) { const [x, y, s] = fly(back, [PX, PY], ROWC, 90), r = lerp(HUB, 19 * S, back) * s, k = io(t, HOME - .1, HOME), e = 1 - io(t, HOME, HOME + .22); if (t < HOME) rr(g, x - r, y - r, 2 * r, 2 * r, lerp(r, 10 * S, k), LEMON); else { const z = 19 * S * e; rr(g, ROWC[0] - z, ROWC[1] - z, 2 * z, 2 * z, 10 * S * e, LEMON); } }
  }
  // ---- the disk: a plain drive, its lid off. a: how far the platter has turned
  const wake = t => io(t, LAND, LAND + 3.2) * (1 - io(t, AGAIN, D - .15)), TURN = (() => { const l = [0]; for (let k = 1; k <= D * 120; k++) l.push(l[k - 1] + (.12 + 4.6 * wake(k / 120)) * (wake(k / 120) > 0 ? 1 : 0) / 120); const all = l[l.length - 1], k = Math.round(all / (TAU / 6)) * TAU / 6 / all; return l.map(v => v * k); })(), turnAt = t => TURN[Math.min(TURN.length - 1, Math.round(t * 120))];
  function drive(g, t) {
    const y0 = WY, h = HP * S, hit = jolt(t, LAND, 9, 24, 9) + jolt(t, PRESS + .16, 3); g.save(); g.translate(hit * .3, hit); shade(g, DX, y0, DW, h, 40, "40,43,0", .42, 12, 5, 2.6); rr(g, DX, y0, DW, h, 40, "#d9dad4"); rr(g, DX + 2, y0 + 2, DW - 4, h - 4, 38, null, { line: "#f3f3ee", lw: 4 });
    [[32, 32], [DW - 32, 32], [32, h - 32], [DW - 32, h - 32]].forEach(([x, y]) => { rr(g, DX + x - 11, y0 + y - 11, 22, 22, 11, "#b6b7b0"); rr(g, DX + x - 6, y0 + y - 1.5, 12, 3, 1.5, "#85867f"); });
    const c = (r, col, o) => rr(g, PX - r, PY - r, 2 * r, 2 * r, r, col, o); c(R + 14, "#b9bab3"); c(R, "#f7f7f3"); c(R - 60, "#eeeee9"); c(R - 118, "#f7f7f3");
    // the platter's own marks: six light rays, they show that it turns
    g.save(); g.translate(PX, PY); g.rotate(turnAt(t)); one_(g, () => { g.beginPath(); for (let i = 0; i < 6; i++) { const a = i * TAU / 6, b = a + .2; g.moveTo(Math.cos(a) * 74, Math.sin(a) * 74); g.lineTo(Math.cos(a) * (R - 26), Math.sin(a) * (R - 26)); g.lineTo(Math.cos(b) * (R - 26), Math.sin(b) * (R - 26)); g.lineTo(Math.cos(b) * 74, Math.sin(b) * 74); g.closePath(); } g.fillStyle = "#dcddd6"; g.fill(); }); g.restore();
    // the clock: the disc has run out to the rim and leaves its way behind it
    const on = t >= LAND && t < FULL + .16, open = spring(t - LAND, 2.1, .74) * (1 - io(t, FULL, FULL + .15)), q = sec(t) / 30; if (on) { const r = lerp(HUB / 2, R - 14, open), lw = lerp(HUB, 28, open); g.lineCap = "round"; g.lineWidth = lw; g.strokeStyle = "#1d1e21"; g.beginPath(); g.arc(PX, PY, r, 0, TAU); g.stroke(); const a = t < FULL ? Math.max(q, 1 - io(t, LAND, LAND + .42)) : 1; g.save(); g.strokeStyle = LEMON; g.translate(PX, PY); g.rotate(-Math.PI / 2); g.setLineDash([1500, 1500]); g.lineDashOffset = 1500 - Math.max(1, TAU * r * a); g.beginPath(); g.arc(0, 0, r, 0, TAU); g.stroke(); g.restore(); }
    c(66, "#c4c5be"); c(56, "#e6e6e0"); if (!(t >= LAND - .01 && t < FULL + .16)) c(16, "#a9aaa3");
    if (on) { const k = open; if (k < .5) c(HUB * (1 - k), LEMON); } if (on && open > .3) c(16, "#a9aaa3");
    // the arm: parked beside the platter, over it once the disk is awake
    const arm = -.02 - .5 * (io(t, 5.6, 6.3) - io(t, AGAIN + .2, AGAIN + .7)) + .05 * Math.sin(t * 17) * io(t, 6.4, 6.6) * (1 - io(t, FULL - .2, FULL)); g.save(); g.translate(DX + DW - 66, PY + R + 74); g.rotate(arm); one_(g, () => { g.beginPath(); g.moveTo(-26, 6); g.lineTo(-10, -222); g.lineTo(6, -222); g.lineTo(26, 6); g.closePath(); g.fillStyle = "#7d7e78"; g.fill(); rr(g, -17, -240, 26, 30, 5, "#2b2c30"); }); g.restore(); rr(g, DX + DW - 66 - 38, PY + R + 36, 76, 76, 38, "#8e8f88"); rr(g, DX + DW - 66 - 15, PY + R + 59, 30, 30, 15, "#d9dad4");
    // its label
    const LY = y0 + h - 56; say(g, "Disk E:", DX + 52, LY - 118, 38, "#5b5c56", { w: 600 }); const l = [["asleep"], [LAND + .06, "0 s"]]; for (let s = 2; s <= 30; s += 2) l.push([LAND + (FULL - LAND) * s / 30, s + " s"]); l.push([AGAIN + .5, "asleep"]); inZ(g, DX + 48, LY, 4, () => fig(g, l, t, 0, 0, 25, "#17181a", { fam: "InterDisplay", w: 600, track: -.02, d: .2 })); g.restore();
  }
  const HAND = [[-1, ...U(200, 214)], [PRESS - .04, ...U(BR - 14, BY + 10), .75, .12], [1.8, ...U(196, 214), .7, .1], [PLAY - .06, ...U(WP - 52, TB + 4 * TRH + 24), .85, -.12], [5, ...U(188, 210), .8, .12], [AGAIN - .04, ...U(WP - 40, 34), .8, .12], [D - .02, ...U(200, 214), .9, .1]];
  film({ title: "The add dialog of BoltTorrent beside a hard disk that sleeps. Download is pressed, and a quarter of a second later the dialog closes over its button. The button rolls over to the disk and is a clock on its platter: 30 seconds. In the list the torrent stands as Adding, waiting for the disk, and another one is started meanwhile. When the clock is round, the lemon disc comes back to the row, and it downloads.",
    w: FW, h: H, dur: D, calm: 4.6, rest: true, tol: .3, mtol: .7, ptol: 2.6, draw(g, t) { ground(g, H, () => {
      drive(g, t);
      inZ(g, WX, WY, S, () => { shade(g, 0, 0, WP, HP, 15, "40,43,0", .42, 12, 5, S); clip(g, 0, 0, WP, HP, 15, () => {
        list_(g, t);
        if (t < ROLL) { const k = io(t, LET + .05, ROLL - .02), m = 30, x = lerp(0, B0[0] + BW / 2 - m / 2, k), y = lerp(TB, BY - m / 2, k), w = lerp(WP, m, k), h = lerp(HP - TB, m, k); if (t < LET) dialog(g, 0); else { const e = io(t, LET - .02, LET + .15); rr(g, x, y, w, h, 14 * io(k, 0, .1) - 5 * k, mix(C.card, C.up, io(k, 0, .15))); if (e < .98) clip(g, x, y + (HP - TB - 40) * e, w, HP, 0, () => dialog(g, 0, 1)); rr(g, x + .5, y + .5, w - 1, h - 1, 13 * io(k, 0, .1) - 4 * k, null, { line: mix(C.card, C.line2, io(k, 0, .1)), lw: 1 }); } if (t < LET) button_(g, t); }
        if (t > AGAIN) { const k = spring(t - AGAIN - .08, 1.5, .9), y = (HP - TB + 4) * (1 - k); clip(g, 0, TB, WP, HP - TB, 0, () => { g.save(); g.translate(0, y); one_(g, () => { dialog(g, 0); button_(g, 0); }); g.restore(); }); }
        g.fillStyle = C.line; g.fillRect(0, TB - .5, WP, 1);
      }); rr(g, .5, .5, WP - 1, HP - 1, 14.5, null, { line: C.line2, lw: 1 }); });
      disc(g, t); ptr(g, t, HAND, { s: 2.5, press: [PRESS, PLAY, AGAIN] });
    }); } });
}
