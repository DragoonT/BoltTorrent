// story
"use strict";
// "Paused" as large as the picture. The add dialog loses its four ticks, and its button is another one: Add paused. It is pressed, and the window itself says what it did: it parts in the middle into the two bars of a pause sign,
// stands so, and closes again as the list, where the torrent waits. Its Files tab opens, one file gets a tick, and it goes.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 the add dialog, four files ticked, "start now", Download                                                        still, one reads
//  1.25 None: the ticks go one after another, Download turns into Add paused (1.35 … 1.75)                              still
//  2.75 Add paused: the lines leave (2.95), the window parts into two bars (the move of this film, 2.9 … 3.4)           still
//  4.00 the bars close and are the list, its lines come from above (4.4 … 4.9): "No files chosen", the others go on     still, the poster
//  5.75 the row is pressed, its details come from the right · 6.75 a tick at the third file · 7.50 Apply · 8.25 Resume: it goes, blue in the row too
//  9.75 the details are closed · 10.50 Add: the button grows into the next dialog, the beginning                        11.50
{
  const D = 11.5, H = 960, HC = 314, HL = 268, NONE_ = 1.25, ADD = 2.75, SHUT = 4, OPEN = 5.75, TICK = 6.75, APPLY = 7.5, GO = 8.25, CLOSE = 9.75, AGAIN = 10.5, BAR = 48, R0 = RW - 18, PX = 190, PW = RW - PX, NAME_ = "Harvest festival";
  const FILES = [["01 — Parade.mkv", "1.4 GB"], ["02 — Fair.mkv", "1.1 GB"], ["03 — Concert.mkv", "1.9 GB"], ["04 — Fireworks.mkv", "1.8 GB"]], words = (g, s, x, y, c, o = {}) => say(g, s, x, y, 13.5, c, o), box_ = (g, x, y, k, p = 0) => checkBox(g, x, y, k, 1.12 * (1 - .14 * p));
  const got = t => 31.2 * Math.max(0, t - GO - .25) / (1.9 * 1024), arch = t => .64 + 5.1 * t / (1.3 * 1024), one_ = (g, fn) => g.carry ? g.carry(fn) : fn();
  const LIST = [{ n: "Arch Linux", kind: "ISO", size: "1.3 GB", tags: ["Linux"], down: 1, num: follow(t => pct(arch(t)), 4, 10.4, .4), goal: "1 min left", now: "↓ 5.1 MB/s" },
    { n: NAME_, kind: "MKV", size: [["0 B"], [APPLY + .1, "1.9 GB"]], down: 1, off: [[1], [GO + .1, 0]], num: follow(t => pct(got(t)), GO, 10.4, .3), goal: [[""], [GO + .1, "1 min left"]], now: [["No files chosen"], [APPLY + .1, "Paused"], [GO + .1, "↓ 31.2 MB/s"]] },
    { n: "Night drive", art: "night", kind: "FLAC", size: "412 MB", tags: ["Music"], show: 1, num: "3.5×", goal: "5×", f: .7, now: "↑ 640 KB/s" }, { n: "High lakes", art: "lakes", kind: "MKV", size: "4.4 GB", tags: ["Video"], show: 1, num: "4.8×", goal: "5×", f: .96, now: "↑ 2.2 MB/s" }];
  function key_(g, r, y, w, l, t, o) { const k = (1 - .07 * (o.p || 0)) * (o.z || 1); turned(g, r - w / 2, y, 0, k, k, () => { rr(g, -w / 2, -17, w, 34, 9, o.c); if (o.icon) icon(g, o.icon, -w / 2 + 22, 0, 16, o.ink); cell(g, l, t, -w / 2 + (o.icon ? 37 : 14), 4.9, 13.5, o.ink, { w: 600 }); }); }
  function dialog(g, t) {
    txt(g, NAME_, 18, 36, 20, C.text, { w: 600 }); say(g, "4 files, 6.2 GB", 18, 57, 13, C.t2, { w: 400 }); icon(g, "close", RW - 25, 29, 16, C.t2);
    icon(g, "chevron-right", 23, 82, 13, C.t2, { lw: 2.2 }); words(g, "More options", 36, 86.6, C.text, { w: 600 }); say(g, "start now · seed to 2.0×", 129, 86.6, 13, C.t2, { w: 400 });
    words(g, "Files", 18, 117, C.text, { w: 600 }); words(g, "All", R0 - 82, 117, C.t2, { w: 600 }); { const q = press(t, NONE_), hot = io(t, NONE_ - .16, NONE_ - .04) * (1 - io(t, NONE_ + .4, NONE_ + .6)); turned(g, R0 - 24, 112.2, 0, 1 - .1 * q, 1 - .1 * q, () => { if (hot > .01) rr(g, -26, -14, 52, 28, 8, mix(C.card, C.up, hot)); words(g, "None", 0, 4.8, mix(C.t2, C.text, hot), { al: "center", w: 600 }); }); }
    rr(g, 18, 130, R0 - 18, 124, 10, null, { line: C.line, lw: 1 }); FILES.forEach(([n, s], i) => OWN[i](() => { const y = 130 + 31 * i + 15.5, T = NONE_ + .04 + .07 * i, k = 1 - io(t, T, T + .15); box_(g, 37, y, k); words(g, n, 56, y + 4.8, mix(C.t3, C.text, k)); say(g, s, R0 - 12, y + 4.6, 13, C.t3, { al: "right", w: 400 }); if (i) { g.fillStyle = C.line; g.fillRect(19, y - 16, R0 - 20, 1); } }));
    g.fillStyle = C.line; g.fillRect(0, 263, RW, 1); cell(g, [[""], [NONE_ + .4, "No files, to be chosen later"]], t, 18, 293.6, 13, C.t2, { w: 400 }); const T = NONE_ + .3, w = lerp(124, 139, spring(t - T, 2.2, .7)), z = 1 + .09 * Math.exp(-7 * Math.max(0, t - T)) * Math.sin(16 * Math.max(0, t - T));
    key_(g, R0, 289, w, [["Download"], [T, "Add paused"]], t, { icon: "inbox", c: C.acc, ink: C.onacc, p: press(t, ADD), z }); key_(g, R0 - w - 8, 289, 72, "Cancel", t, { c: C.up, ink: C.text });
  }
  // the details of the row, from the right
  function details(g, t) {
    g.fillStyle = C.win; g.fillRect(0, 0, PW + 40, HL); g.fillStyle = C.line2; g.fillRect(0, 0, 1, HL); txt(g, NAME_, 16, 30, 17, C.text, { w: 600 }); cell(g, [["No files chosen"], [APPLY + .1, "Paused"], [GO + .1, "Downloading · 31.2 MB/s"]], t, 16, 49, 13, C.t2, { w: 400 }); const q = press(t, CLOSE); turned(g, PW - 24, 25, 0, 1 - .2 * q, 1 - .2 * q, () => icon(g, "close", 0, 0, 16, C.t2));
    let x = 16; for (const [s, on] of [["Overview"], ["Files", 1], ["Peers"], ["Trackers"]]) { const w = wd(g, s, 13, on ? 600 : 500); say(g, s, x, 74, 13, on ? C.text : C.t2, { w: on ? 600 : 500 }); if (on) rr(g, x, 82, w, 2, 1, C.acc); x += w + 16; } g.fillStyle = C.line; g.fillRect(1, 84, PW, 1);
    FILES.forEach(([n, s], i) => OWN[i](() => { const y = 85 + 32 * i + 16, me = i === 2, k = me ? io(t, TICK, TICK + .16) : 0, run = me ? io(t, GO + .1, GO + .35) : 0; if (k > 0) { g.fillStyle = mix(C.win, C.up, .6 * k); g.fillRect(1, y - 16, PW, 32); } box_(g, 25, y, k, me ? press(t, TICK) : 0); words(g, n, 43, y + 4.8, mix(C.t2, C.text, k)); if (me) cell(g, [[s], [GO + .1, "0%"], ...follow(a => pct(got(a)), GO + .1, 9.9, .3).slice(1)], t, PW - 16, y + 4.6, 13, mix(C.t3, C.text, run), { al: "right", w: run > .5 ? 600 : 400 }); else say(g, s, PW - 16, y + 4.6, 13, C.t3, { al: "right", w: 400 }); if (run > .01) { rr(g, 1, y + 13, PW * run, 3, 0, C.track); g.fillStyle = C.down; g.fillRect(1, y + 13, PW * got(t), 3); } g.fillStyle = C.line; g.fillRect(1, y + 16, PW, 1); }));
    const y = 241, run = io(t, GO + .02, GO + .24), p = press(t, GO), ap = spring(t - TICK - .1, 2.1, .95) - spring(t - APPLY - .08, 2.2, .95), w = PW - 32;
    turned(g, PW / 2, y, 0, 1 - .04 * p, 1 - .08 * p, () => { rr(g, -w / 2, -18, w, 36, 18, mix(mix(C.card, LEMON, .24), C.ghost, run)); rr(g, -w / 2 + 4, -14, 28, 28, 14, mix(LEMON, "#ececee", run)); sign(g, [[0, "fill/play", C.ink], [GO + .02, "fill/pause", "#151517"]], t, -w / 2 + 18, 0, 14); cell(g, [["Resume"], [GO + .05, "Pause"]], t, -w / 2 + 44, 4.8, 13.5, C.text, { w: 600 }); });
    if (ap > .004) at(g, 55 * (1 - ap), () => { g.fillStyle = C.card; g.fillRect(1, 214, PW + 40, 70); g.fillStyle = C.line; g.fillRect(1, 214, PW + 40, 1); say(g, "1 file, 1.9 GB", 16, y + 4.6, 13, C.t2, { w: 400 }); key_(g, PW - 16, y, 66, "Apply", t, { c: C.acc, ink: C.onacc, p: press(t, APPLY) }); });
  }
  function list_(g, t) {
    const come = i => 1 - out(t, MET - .02 + .05 * i, MET + .36 + .05 * i), c0 = come(0); at(g, -60 * c0, () => { g.fillStyle = C.win; g.fillRect(0, 0, RW, BAR); one_(g, () => tools(g, 12, 11, RW - 24, { all: "4", active: t < GO + .1 ? "3" : "4" })); rule(g, BAR); });
    clip(g, 0, BAR, RW, HL, 0, () => { for (let i = 3; i >= 0; i--) OWN[i](() => { const o = LIST[i], me = i === 1, k = come(i + 1), f = i ? me ? got(t) : o.f : arch(t); if (k > .995) return; at(g, BAR + TRH * i - (TRH * (i + 1) + 10) * k, () => { line(g, RW, { ...o, f, t, last: 1, bg: me ? mix(C.card, C.text, .07) : C.card }); rule(g, TRH); }); }); });
    const d = spring(t - OPEN - .06, 1.9, .95) - smooth((t - CLOSE - .05) / .42); if (d > .003 && t < CLOSE + .47) { g.save(); g.translate(RW - PW * d, 0); details(g, t); g.restore(); }
  }
  // the window: one plate, two bars, one plate. [left, right] of a half, top, bottom, in units of the frame
  const MET = SHUT + .4, part = t => t < SHUT ? spring(t - ADD - .16, 1.7, .8) : 1 - smooth((t - SHUT) / .4), Y_ = h => (H - h * Z) / 2, high = t => lerp(lerp(HC, HL, io(t, ADD + .3, SHUT)), HC, spring(t - AGAIN - .06, 2, 1));
  const U = (x, y, h = HC) => [LX + x * Z, Y_(h) + y * Z], L = (x, y) => U(x, y, HL), HAND = [[-1, ...U(300, 330)], [NONE_ - .04, ...U(R0 - 20, 118), .85, .12], [ADD - .04, ...U(R0 - 44, 294), .9, -.12], [3.75, ...U(RW - 40, 312), .7, .1], [OPEN - .04, ...L(150, BAR + TRH + 34), .68, .12], [TICK - .04, ...L(PX + 27, 85 + 64 + 20), .7, -.12], [APPLY - .04, ...L(RW - 46, 247), .6, -.12], [GO - .04, ...L(PX + 170, 247), .5, .12], [CLOSE - .04, ...L(RW - 22, 30), .8, .12], [AGAIN - .04, ...L(RW - 40, 30), .45, .1], [D - .02, ...U(300, 330), .8, .12]];
  film({ title: "The add dialog of BoltTorrent with four files. None is pressed: the ticks go, and the button turns from Download into Add paused. It is pressed, and the window parts into the two bars of a pause sign, then closes as the list, where the torrent waits: No files chosen. On its Files tab one file gets a tick, Apply and Resume are pressed, and it downloads.",
    w: FW, h: H, dur: D, calm: 5, rest: true, tol: .3, mtol: .7, ptol: 3.2, draw(g, t) { ground(g, H, () => {
      const p = part(t), h = high(t) * Z, y0 = (H - h) / 2, split = t > ADD + .165 && t < MET, c = C.card;
      if (split) { const q = Math.max(0, p), gap = 100 * q, bw = lerp(LW / 2, 270, q), bh = lerp(h, 700, q), r = lerp(15 * Z, 46, clamp(q)); [-1, 1].forEach((m, i) => OWN[i](() => { const x = m < 0 ? FW / 2 - gap - bw : FW / 2 + gap; shade(g, x, H / 2 - bh / 2, bw, bh, r, "40,43,0", .42, 12, 5); rr(g, x, H / 2 - bh / 2, bw, bh, r, c); if (q < .12) g.fillStyle = c, g.fillRect(m < 0 ? x + bw / 2 : x, H / 2 - bh / 2, bw / 2, bh); })); }
      else inZ(g, LX, y0, Z, () => shade(g, 0, 0, RW, h / Z, 15, "40,43,0", .42, 12, 5));
      // what stands in it: the dialog leaves behind an edge that comes up, the list comes when the halves have met
      const leave = t < ADD ? 1 : 1 - smooth((t - ADD - .02) / .16); inZ(g, LX, y0, Z, () => {
        if (!split) rr(g, 0, 0, RW, h / Z, 15, c);
        if (t < ADD + .2) clip(g, 0, 0, RW, HC * leave, 15 * Math.min(1, leave * 4), () => dialog(g, t));
        if (t >= MET) clip(g, 0, 0, RW, h / Z, 15, () => { list_(g, t);
          if (t > AGAIN) { const k = spring(t - AGAIN - .06, 2, 1), q = press(t, AGAIN), hh = h / Z, x = lerp(RW - 79 + 2 * q, 0, k), y = lerp(10 + q, 0, k), w = lerp(67 - 4 * q, RW, k), b = lerp(28 - 2 * q, hh, k); if (k > .001) clip(g, x, y, w, b, lerp(14, 15, k), () => { g.fillStyle = mix(C.acc, c, io(k, .02, .3)); g.fillRect(0, 0, RW, HC + 2); const come = io(t, AGAIN + .4, AGAIN + .76); if (come > 0) clip(g, 0, 0, RW, HC * come, 0, () => dialog(g, 0)); }); if (k > .001 && k < .995) rr(g, x + .5, y + .5, w - 1, b - 1, lerp(14, 15, k), null, { line: mix(C.acc, C.line2, io(k, .02, .3)), lw: 1 }); } });
        if (!split) rr(g, .5, .5, RW - 1, h / Z - 1, 14.5, null, { line: C.line2, lw: 1 }); });
      ptr(g, t, HAND, { s: 2.6, press: [NONE_, ADD, OPEN, TICK, APPLY, GO, CLOSE, AGAIN] });
    }); } });
}
