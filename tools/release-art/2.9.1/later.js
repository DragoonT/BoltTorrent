// story
"use strict";
// A torrent without a file weighs nothing. The add dialog, a whole window with four files in it, is emptied and folds up flat into one row of the list: "0 B, No files chosen". What stands beside it downloads and finishes, it
// alone stays as it is. The same row opens again into its files, one gets its tick, and the row has a weight and goes. Beats (seconds of the film; cause -> answer -> settle):
//  0.00 the add dialog, all four files ticked                                                                                                     still, one reads
//  1.00 "Start now" is unticked: Download turns into Add paused       1.75 None: the four ticks go one after the other, "No files, to be chosen later"
//  2.75 Add paused: the window folds from above and below into one row, the list comes in with its edges (the move of this film)                  3.50 still
//  4.00 a minute and a half go by: Arch Linux gets its last third and is a seed, the map goes on; the row between them stays at 0 B                6.0 still, the poster
//  6.50 the row is pressed and opens into its Files tab: the same move the other way      7.75 a tick at the third      8.50 Apply      9.25 Resume: it goes
// 10.00 closed: a row as any other now, blue, 1.9 GB; another minute and a half goes by, and it moves with the rest                          11.7 still
// 12.00 Add: the button grows into the empty dialog, then its lines come, the beginning                                                                                      12.8
{
  const D = 13, H = 960, HC = 323, Y0 = (H - HC * Z) / 2, NOW_ = 1, NONE_ = 1.75, ADD = 2.75, RUN = 4, RAN = 5.8, OPEN = 6.5, TICK = 7.75, APPLY = 8.5, GO = 9.25, SHUT = 10, AGAIN = 12, BAR = 48, SLOT = BAR + 2 * TRH;
  const FILES = [["01 — First cut.mkv", "1.4 GB"], ["02 — Sound.mkv", "1.1 GB"], ["03 — Colour.mkv", "1.9 GB"], ["04 — Titles.mkv", "1.8 GB"]], TITLE = "Editing lessons", BLUE = C.down, R0 = RW - 18, one_ = (g, fn) => g.carry ? g.carry(fn) : fn();
  // ---- the two edges of what is open: 0 and HC, or the row's own. The lower one goes first
  const edge = (t, a, b, late) => chase([[0, a], [ADD + .05 + late, b, 1.3, .84], [OPEN + .05 + late, a, 1.35, .98], [SHUT + .05 + late, b, 1.35, .86]], t), top = t => edge(t, 0, SLOT, .06), foot = t => edge(t, HC, SLOT + TRH, 0), shut = t => clamp(top(t) / SLOT);
  // ---- what the others do meanwhile: 94 seconds in 1.8
  const LATE_ = [10.85, 11.7], lapse = t => 94 * io(t, RUN, RAN) + 90 * io(t, ...LATE_), ARCH = 1.3 * 1024, MAP = 3.9 * 1024, at_ = (t0, mb0, all, v) => mb0 + lapse(t0) * v, arch = t => at_(t, .64 * ARCH, ARCH, .36 * ARCH / 94), map = t => at_(t, .22 * MAP, MAP, 8.1), FULL = RAN - .12;
  const till = (l, T, more) => [...l.filter((e, i) => !i || e[0] < T), ...more];
  const LIST = [
    { n: "Arch Linux", kind: "ISO", size: "1.3 GB", tags: ["Linux"], down: [[1], [FULL, 0]], num: till(follow(t => pct(arch(t) / ARCH), RUN, RAN, .3), FULL, [[FULL, "0.00×"]]), goal: till(follow(t => eta((ARCH - arch(t)) / 1024, .36 * ARCH / 94), RUN, RAN - .3, .3), FULL, [[FULL, "1×"]]), f: t => t < FULL ? arch(t) / ARCH : .004 + .0012 * (t - FULL), now: [["↓ 5.1 MB/s"], [FULL, "↑ 1.2 MB/s"]] },
    { n: "Europe map", kind: "ZIP", size: "3.9 GB", tags: ["Maps"], down: 1, num: follow(t => pct(map(t) / MAP), RUN, LATE_[1], .3), goal: follow(t => eta((MAP - map(t)) / 1024, 8.1), RUN, LATE_[1], .3), f: t => map(t) / MAP, now: "↓ 8.1 MB/s" },
    { n: "Harbour at dawn", art: "harbour", size: "4.4 GB", tags: ["Video"], num: "4.8×", goal: "5×", f: .96, now: "↑ 2.2 MB/s" },
    { n: "Night drive", art: "night", kind: "FLAC", size: "412 MB", tags: ["Music"], num: "3.5×", goal: "5×", f: .7, now: "↑ 640 KB/s" }];
  const other = (g, t, i, y) => OWN[i](() => { if (y > HC || y < -TRH) return; const o = LIST[i]; at(g, y, () => { one_(g, () => line(g, RW, { show: 1, ...o, f: typeof o.f === "function" ? o.f(t) : o.f, t, last: 1 })); rule(g, TRH); }); });
  // ---- the one this is about, as far as it is a row: everything but its name and size
  const got = t => 6.4 * (Math.max(0, t - GO - .3) + 90 * io(t, ...LATE_)) / (1.9 * 1024), SELF = { kind: "MKV", down: 1, off: [[1], [GO + .1, 0]], num: follow(t => pct(got(t)), SHUT + .85, LATE_[1], .2), goal: [[""], [GO + .1, "5 min left"], [LATE_[0] + .4, "4 min left"], [LATE_[1] - .1, "3 min left"]], now: [["No files chosen"], [APPLY + .1, "Paused"], [GO + .1, "↓ 6.4 MB/s"]] };
  const SUB = [["4 files, 6.2 GB"], [ADD + .22, "0 B"], [OPEN + .2, "No files chosen · choose them on the Files tab"], [APPLY + .1, "Paused"], [GO + .1, "Downloading"], [SHUT + .16, "1.9 GB"]];
  function name(g, t, k, sub, dot) { txt(g, TITLE, lerp(18, NX, k), lerp(34, 23.6, k), lerp(19, 14, k), mix(C.text, C.t2, k * (1 - io(t, GO, GO + .3))), { w: 600, ...INT }); cell(g, sub, t, lerp(18 + 13 * dot, NX, k), lerp(55, 42.5, k), 12.5, mix(C.t2, C.t3, k), { w: 400 }); if (dot > .02) { g.beginPath(); g.arc(22, lerp(55, 42.5, k) - 4.3, 4 * dot, 0, TAU); g.fillStyle = mix(C.t3, C.acc, io(t, GO + .05, GO + .25)); g.fill(); } }
  // the foot of what is open goes under the next row while it closes: how far, for a height h
  const sink = h => 56 * smooth((.72 - (h - TRH) / (HC - TRH)) / .5);
  const words = (g, s, x, y, c, o = {}) => say(g, s, x, y, 13, c, o), box_ = (g, x, y, k, p = 0) => checkBox(g, x, y, k, 1.08 * (1 - .14 * p));
  // a button whose word changes: from the right edge r
  function key_(g, r, y, w, l, t, o) { const k = 1 - .06 * (o.p || 0); turned(g, r - w / 2, y, 0, k, k, () => { rr(g, -w / 2, -16, w, 32, o.r ?? 9, o.c); const x = -w / 2 + 14; if (o.icon) icon(g, o.icon, x + 8, 0, 16, o.ink); cell(g, l, t, x + (o.icon ? 25 : 0), 4.7, 13, o.ink, { w: 600 }); }); }
  // ---- the add dialog under its title; b is where its lower edge is
  function dialog(g, t, b) {
    b += sink(b);
    const st = 1 - io(t, NOW_, NOW_ + .16), w1 = lerp(119, 133, io(t, NOW_ + .02, NOW_ + .3)); clip(g, 0, 62, RW, Math.max(0, b - 55 - 62), 0, () => {
      box_(g, 27, 81, st, press(t, NOW_)); words(g, "Start now", 43, 85.6, C.text); box_(g, 143, 81, 0); words(g, "First in queue", 159, 85.6, C.t2); box_(g, 281, 81, 0); words(g, "Skip hash check", 297, 85.6, C.t2);
      say(g, "Files", 18, 115.6, 13.5, C.text, { w: 600 }); words(g, "All", R0 - 82, 115.6, C.t2, { w: 600 }); { const q = press(t, NONE_), hot = io(t, NONE_ - .16, NONE_ - .04) * (1 - io(t, NONE_ + .4, NONE_ + .6)); turned(g, R0 - 25, 111, 0, 1 - .08 * q, 1 - .08 * q, () => { if (hot > .01) rr(g, -25, -14, 50, 28, 8, mix(C.card, C.up, hot)); words(g, "None", 0, 4.6, mix(C.t2, C.text, hot), { al: "center", w: 600 }); }); }
      rr(g, 18, 128, R0 - 18, 136, 10, null, { line: C.line, lw: 1 }); FILES.forEach(([n, s], i) => OWN[i](() => { const y = 128 + 34 * i + 17, k = 1 - io(t, NONE_ + .03 + .06 * i, NONE_ + .17 + .06 * i); box_(g, 37, y, k); say(g, n, 55, y + 4.8, 13.5, mix(C.t3, C.text, k)); say(g, s, R0 - 12, y + 4.6, 12.5, C.t3, { al: "right", w: 400 }); if (i) { g.fillStyle = C.line; g.fillRect(19, y - 17.5, R0 - 20, 1); } }));
    });
    clip(g, 0, Math.max(62, b - 55), RW, 55, 0, () => { g.fillStyle = C.line; g.fillRect(0, b - 54, RW, 1); const y = b - 27; cell(g, [[""], [NONE_ + .16, "No files, to be chosen later"]], t, 18, y + 4.6, 12.5, C.t2, { w: 400 }); key_(g, R0, y, w1, [["Download"], [NOW_ + .04, "Add paused"]], t, { icon: "inbox", c: C.acc, ink: C.onacc, p: press(t, ADD) }); key_(g, R0 - w1 - 8, y, 72, "Cancel", t, { c: C.up, ink: C.text }); });
  }
  // ---- the details of the row, its Files tab
  function files(g, t, b) {
    b += sink(b);
    const ap = spring(t - TICK - .1, 2.1, .95) - spring(t - APPLY - .08, 2.2, .95); clip(g, 0, 64, RW, Math.max(0, b - 55 - 64), 0, () => {
      let x = 18; for (const [s, on] of [["General"], ["Files", 1], ["Log"], ["Peers"], ["Trackers"], ["Options"]]) { words(g, s, x, 85, on ? C.text : C.t2, { w: on ? 600 : 500 }); const w = wd(g, s, 13, on ? 600 : 500); if (on) { say(g, "4", x + w + 5, 85, 12, C.t3); rr(g, x, 95, w + 13, 2, 1, C.acc); x += 13; } x += w + 17; } g.fillStyle = C.line; g.fillRect(0, 97, RW, 1);
      FILES.forEach(([n, s], i) => OWN[i](() => { const y = 98 + 42.5 * i + 21, me = i === 2, k = me ? io(t, TICK, TICK + .16) : 0; if (me && k) { g.fillStyle = mix(C.card, C.up, .55 * k * (1 - io(t, APPLY + .3, APPLY + .6))); g.fillRect(0, y - 21, RW, 42.5); } box_(g, 27, y, k, me ? press(t, TICK) : 0); say(g, n, 45, y + 4.8, 13.5, mix(C.t2, C.text, k)); say(g, s, R0 - 86, y + 4.6, 12.5, C.t3, { al: "right", w: 400 }); if (me) cell(g, [["skipped"], [TICK + .06, "0%"]], t, R0, y + 4.6, 12.5, mix(C.t3, C.t2, k), { al: "right", w: 400 }); else say(g, "skipped", R0, y + 4.6, 12.5, C.t3, { al: "right", w: 400 }); if (me) { const q = io(t, TICK + .1, TICK + .35); if (q > .01) { rr(g, R0 - 72, y - 1.5, 38 * q, 4, 2, C.track); const f = 38 * clamp(got(t)); if (f > .3) rr(g, R0 - 72, y - 1.5, Math.max(4, f), 4, 2, BLUE); } } g.fillStyle = C.line; g.fillRect(0, y + 21, RW, 1); }));
    });
    clip(g, 0, Math.max(64, b - 54), RW, 54, 0, () => {
      const y = b - 27, run = io(t, GO + .02, GO + .24), p = press(t, GO); rr(g, 18, y - 19, 38, 38, 19, C.up); icon(g, "folder-open", 37, y, 15, C.t2); rr(g, 63, y - 19, 38, 38, 19, C.up); icon(g, "file-check", 82, y, 15, C.t2);
      turned(g, (108 + R0) / 2, y, 0, 1 - .035 * p, 1 - .06 * p, () => { const w = R0 - 108; rr(g, -w / 2, -19, w, 38, 19, mix(mix(C.card, LEMON, .22), C.ghost, run)); rr(g, -w / 2 + 4, -15, 30, 30, 15, mix(LEMON, "#ececee", run)); sign(g, [[0, "fill/play", C.ink], [GO + .02, "fill/pause", "#151517"]], t, -w / 2 + 19, 0, 14); cell(g, [["Resume"], [GO + .05, "Pause"]], t, -w / 2 + 46, 4.7, 13, C.text, { w: 600 }); cell(g, [[""], [GO + .1, "↓ 6.4 MB/s"]], t, w / 2 - 16, 4.6, 12.5, C.t2, { al: "right" }); });
      if (ap > .004) at(g, 54 * (1 - ap), () => { g.fillStyle = C.card; g.fillRect(0, b - 54, RW, 60); g.fillStyle = C.line; g.fillRect(0, b - 54, RW, 1); say(g, "1 file selected, 1.9 GB", 18, y + 4.6, 12.5, C.t2, { w: 400 }); key_(g, R0, y, 66, "Apply", t, { c: C.acc, ink: C.onacc, p: press(t, APPLY) }); key_(g, R0 - 74, y, 80, "Discard", t, { c: C.up, ink: C.text }); });
    });
  }
  // ---- the card: the list, and in it what is open
  function card(g, t) {
    const a = top(t), b = foot(t), k = shut(t), h = b - a, dlg = t < 4; at(g, a - SLOT, () => { if (a < 1) return; g.fillStyle = C.win; g.fillRect(0, 0, RW, BAR); one_(g, () => tools(g, 12, 11, RW - 24, { all: "5", active: t < GO + .1 ? "4" : "5" })); rule(g, BAR); }); if (a > 1) [0, 1].forEach(i => other(g, t, i, a - SLOT + BAR + TRH * i)); if (b < HC - 1) [2, 3].forEach(i => other(g, t, i, b + TRH * (i - 2)));
    const lit = mix(C.card, C.text, .07 * smooth(k)); clip(g, 0, a, RW, h, 0, () => at(g, a, () => { g.fillStyle = lit; g.fillRect(0, 0, RW, h); const row = clamp((k - .55) / .45); if (row > .01) { const x = lerp(RW, 214, smooth(row)); clip(g, x, 0, RW - x, TRH, 0, () => tableRow(g, RW, { ...SELF, plan: { ...GEO, w: RW }, t, f: got(t), last: 1, bare: 1, bg: lit })); const z = smooth(row); g.save(); g.translate(34, TRH / 2); g.scale(z, z); g.translate(-19, -19); one_(g, () => { sheet(g, 38, { kind: "MKV", down: 1, off: 1 - io(t, GO + .1, GO + .4) }); }); g.restore(); }
      if (h > TRH + 8) (dlg ? dialog : files)(g, t, h); const x = 1 - clamp(k * 3), q = press(t, SHUT); if (x > .01) turned(g, RW - 25, 28, 0, x * (1 - .2 * q), x * (1 - .2 * q), () => icon(g, "close", 0, 0, 16, C.t2)); one_(g, () => name(g, t, k, SUB, dlg ? 0 : clamp(1 - 2.4 * k))); rule(g, h); })); if (a > 1) at(g, a, () => rule(g, 0));
  }
  const U = (x, y) => [LX + x * Z, Y0 + y * Z], HAND = [[-1, ...U(300, 200)], [NOW_ - .04, ...U(29, 85), .75, .12], [NONE_ - .04, ...U(R0 - 22, 115), .6, -.1], [ADD - .04, ...U(R0 - 60, 301), .7, -.12], [3.75, ...U(178, 298), .75, .1], [OPEN - .04, ...U(150, SLOT + 36), .8, .1], [TICK - .04, ...U(29, 98 + 85 + 25), .8, -.12], [APPLY - .04, ...U(R0 - 30, 301), .65, -.1], [GO - .04, ...U(300, 301), .5, -.12], [SHUT - .04, ...U(RW - 23, 32), .65, .12], [10.9, ...U(178, 298), .75, -.1], [AGAIN - .04, ...U(RW - 40, 30), .7, .1], [D - .02, ...U(300, 200), .85, .1]];
  film({ title: "The add dialog of BoltTorrent with four files, 6.2 GB. Start now is unticked, None takes the ticks off, and Add paused folds the dialog into one row of the list: 0 B, No files chosen. The torrents beside it download and finish, it waits. The row opens into its Files tab, the third file gets a tick, Apply and Resume are pressed, and it downloads 1.9 GB.",
    w: FW, h: H, dur: D, calm: 6.1, rest: true, tol: .3, mtol: .7, ptol: 3.2, draw(g, t) { ground(g, H, () => {
      inZ(g, LX, Y0, Z, () => { shade(g, 0, 0, RW, HC, 15, "40,43,0", .42, 12, 5); clip(g, 0, 0, RW, HC, 15, () => { g.fillStyle = C.card; g.fillRect(0, 0, RW, HC); card(g, t);
        // Add grows into the next dialog, which is the first one
        if (t > AGAIN) { const k = spring(t - AGAIN - .06, 2, 1), p = press(t, AGAIN), x = lerp(RW - 79 + 2 * p, 0, k), y = lerp(10 + p, 0, k), w = lerp(67 - 4 * p, RW, k), h = lerp(28 - 2 * p, HC, k); if (k > .001) clip(g, x, y, w, h, lerp(14, 15, k), () => { g.fillStyle = mix(C.acc, C.card, io(k, .02, .3)); g.fillRect(0, 0, RW, HC); const come = io(t, AGAIN + .4, AGAIN + .76); if (come > 0) clip(g, 0, 0, RW, HC * come, 0, () => { dialog(g, 0, HC); icon(g, "close", RW - 25, 28, 16, C.t2); name(g, 0, 0, SUB, 0); }); }); if (k > .001 && k < .995) rr(g, x + .5, y + .5, w - 1, h - 1, lerp(14, 15, k), null, { line: mix(C.acc, C.line2, io(k, .02, .3)), lw: 1 }); }
      }); rr(g, .5, .5, RW - 1, HC - 1, 14.5, null, { line: C.line, lw: 1 }); });
      ptr(g, t, HAND, { s: 2.6, press: [NOW_, NONE_, ADD, OPEN, TICK, APPLY, GO, SHUT, AGAIN] });
    }); } });
}
