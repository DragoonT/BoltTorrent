// "This one first." The camera is tied to the row in the hand: the row stays in the picture, the whole list runs under it.
"use strict";
{
  const W = 500, D = 6.4, LIFT = .75, DROP = 3.35, BACK = 5.72, FROM = 6;
  const OTHER = [["Cosmos Laundromat", "2.0 of 5.2 GB", .38], ["Open course 18.06", "0.8 of 6.2 GB", .12], ["OpenStreetMap", "1.2 of 28.9 GB", .04], ["Sintel 4K", "4.4 GB, not started yet", 0], ["Fedora 43 Live", "2.4 GB, not started yet", 0], ["Nature sounds", "378 of 922 MB", .41], ["Project Gutenberg", "3.5 of 11.0 GB", .32], ["Kdenlive lessons", "446 MB of 6.2 GB", .07], ["Debian 12.9", "3.9 GB, not started yet", 0], ["Metropolis, 1927", "4.4 GB, not started yet", 0]];
  const nth = n => ["1st", "2nd", "3rd", "4th", "5th", "6th", "7th", "8th", "9th"][n - 1] + " in line", RUN = ["↓ 4.3 MB/s", "↓ 2.7 MB/s"], yOf = i => ROW * (i + .5);
  let list, one, ptr;
  const first = t => t >= DROP && t < BACK;                     // it lies in its new place
  const lift = t => t >= BACK ? 0 : inout(t, LIFT, LIFT + .3) * (1 - spring(t - DROP, 2.2, .95));
  const cy = path([[0, yOf(FROM)], [LIFT + .2, yOf(FROM)], [1.75, yOf(4.7)], [2.5, yOf(1.9)], [DROP - .12, yOf(0) - 5], [DROP, yOf(0) - 5], [DROP + .12, yOf(0)], [BACK, yOf(0)], [BACK + .01, yOf(FROM)], [D, yOf(FROM)]], { sm: 0 });
  film({
    name: "queue", dur: D,
    say: [[5.95, 7.35, "This one first.", "you"], [3.6, 5.3, "First it is.", "bolt"]],
    make() { list = new Sheet("list", W, ROW * 11, 4.5, { r: 14 }); one = new Sheet("one", W, ROW, 6, { r: 11 }); ptr = new Sheet("ptr", 16, 24, 16); drawPointer(ptr); },
    draw(t) {
      const s = list.begin(P.bg2), w = first(t), land = Math.round(clamp((cy(t)[0] - ROW / 2) / ROW, 0, 9)), slip = spring(t - DROP, 2.2, .88), got = w ? clamp((t - DROP - .3) * .035) : 0;
      const put = ([n, l, k], i, y) => { const run = i < 2; row(s, { icon: run ? "fill/circle-arrow-down" : "clock", sign: run ? P.white : P.text3, name: n, line: l, k, bar: run ? P.text : "#8c8c94", live: run ? .7 : 0, right: run ? RUN[w ? 1 : i] : nth(i - 1), rightColor: run ? P.text : P.text2 }, y, { w: W, t }); };
      OTHER.forEach((o, i) => { if (w) put(o, i + 1, ROW * (i < FROM ? i + slip : i + 1)); else put(o, i < FROM ? i : i + 1, ROW * (i < FROM ? i : i + 1)); });
      if (!w && lift(t) > .02) s.rect(0, ROW * FROM, W, ROW, P.bg);
      if (!w && t > LIFT + .3 && t < DROP) { const y = ROW * land; s.rect(8, y - 1.7, W - 16, 3.4, P.lime, 1.7); s.dot(9, y, 5, P.lime); }
      const c = one.begin(mix("#1d1d21", "#2a2a31", lift(t)));
      const on = w ? inout(t, DROP + .12, DROP + .4) : 0;
      row(c, { icon: on > .5 ? "fill/circle-arrow-down" : "clock", sign: on > .5 ? P.white : P.text3, name: "Tears of Steel", line: on > .5 ? `${(6.6 * got).toFixed(1)} of 6.6 GB · 21 peers` : "6.6 GB, not started yet", k: got, live: on, right: on > .5 ? "" : nth(FROM - 1), rightColor: P.text2 }, 0, { w: W, t, bare: 1 });
      if (on > .5) { const v = 18.4 * outs(t, DROP + .25, DROP + 1.3); c.text("MB/s", W - 18, ROW / 2 + 5.4, { size: 15, weight: 600, align: "r" }); c.roll(v, W - 60, ROW / 2 + 5.4, { size: 15, weight: 600, align: "r", dec: 1 }); c.text("↓", W - 104, ROW / 2 + 5.4, { size: 15, weight: 600, align: "r" }); }
      c.rect(0, 9, 3.5, ROW - 18, P.lime, 1.7, Math.max(lift(t), w ? 1 - inout(t, 4.6, 5.4) : 0));
    },
    place(t) {
      const l = lift(t), y = cy(t)[0] - ROW / 2, hold = Math.min(1, l * 2);
      return [{ sheet: list, o: [0, 0, 0], floor: 1 }, { sheet: one, o: [0, y - l * 3, .6 + 34 * l], tilt: -7 * l, spin: -1.2 * l, r: 11 * hold, k: [1.3, .08 * hold, .85 * hold, 1] },
        { sheet: ptr, scale: 1.5, o: [300 + (t > DROP + .3 && t < BACK ? 60 * inout(t, DROP + .3, 4.4) : 0), y + 34 + (t > BACK ? 60 * (1 - inout(t, BACK, 6.3)) : 30 * inout(t, DROP + .3, 4.4)), 9 + 34 * l + 9 * (1 - hold)], a: t > BACK ? inout(t, 5.9, 6.2) : 1 - inout(t, DROP + .35, DROP + .8), k: [.4, 0, .5, 1] }];
    },
    cam: path([[0, 256, yOf(FROM) + 14, 0, 412, -26, 24, -2.6, 36], [.8, 256, yOf(FROM) + 12, 4, 398, -23, 23, -2.3, 36], [1.75, 262, yOf(4.7) + 4, 30, 400, -5, 34, -.5, 40], [2.5, 258, yOf(1.9) + 2, 32, 410, 14, 38, 1.4, 40], [3.35, 262, yOf(0) + 12, 20, 420, 25, 30, 2.6, 38], [4.0, 280, yOf(0) + 26, 0, 424, 21, 25, 2.1, 36], [5.0, 298, yOf(0) + 26, 0, 388, 13, 22, 1.2, 36], [5.7, 316, yOf(3.6), 0, 420, -14, 34, -1.4, 38]], { ring: D, log: [3], sm: .15 }),
    focus: path([[0, 280, yOf(FROM), 0], [.8, 280, yOf(FROM), 6], [1.75, 330, yOf(4.7), 34], [2.5, 270, yOf(1.9), 34], [3.3, 200, yOf(0), 24], [3.8, 220, yOf(0), 0], [5.1, 260, yOf(0), 0], [5.55, 300, yOf(2), 170], [5.95, 280, yOf(FROM), 40], [6.2, 280, yOf(FROM), 0]], { ring: D, sm: .08 }),
    ap: 22, flat: [.6, .3], exposure: 3.3, glass: 1.5,
  });
}
