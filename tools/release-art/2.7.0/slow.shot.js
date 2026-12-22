// "Why so slow?" One take: from the speed in the list, over the gap, to the line that knows why, and back at full speed.
"use strict";
{
  const D = 7, W = 500, GO = 3.62, X = 560, PW = 400, HERO = 1;
  const ROWS = [["Cosmos Laundromat", "2.0 of 5.2 GB · 9 peers", .38, 0], ["Kdenlive lessons", "", .43, 1], ["Open course 18.06", "0.8 of 6.2 GB · 4 peers", .12, 0], ["Nature sounds", "378 of 922 MB · 3 peers", .41, 0], ["OpenStreetMap", "1.2 of 28.9 GB · 9 peers", .06, 0], ["Project Gutenberg", "3.5 of 11.0 GB · 4 peers", .32, 0]];
  const BACK = 6.5;                                              // out of focus: the speed falls again and nobody sees it
  const run = t => t >= BACK ? 0 : inout(t, GO + .12, GO + 1.35), fast = t => lerp(.4, 31.2, Math.pow(run(t), 1.6));
  let list, side, tip, ptr;
  film({
    name: "slow", dur: D,
    say: [[6.74, 8.35, "Why so slow?", "you"], [2.0, 3.55, "Because of this.", "bolt"], [4.7, 6.35, "Better.", "you"]],
    make() { list = new Sheet("list", W, ROW * ROWS.length, 5, { r: 14 }); side = new Sheet("side", PW, 470, 5, { r: 14 }); tip = new Sheet("tip", PW - 36, 104, 6, { r: 11 }); ptr = new Sheet("ptr", 16, 24, 16); drawPointer(ptr); },
    draw(t) {
      const s = list.begin(P.bg2), v = fast(t), k = .43 + (t > GO && t < BACK ? .035 * Math.max(0, t - GO - .4) : 0);
      ROWS.forEach(([n, l, q], i) => {
        const h = i === HERO;
        row(s, { icon: "fill/circle-arrow-down", sign: P.white, name: n, line: h ? `${(6.2 * k).toFixed(1)} of 6.2 GB · 21 peers` : l, k: h ? k : q, live: h ? run(t) : 0 }, ROW * i, { w: W, t, sel: h ? 1 : 0, bar: [W - 226, 96] });
        const y = ROW * i + ROW / 2 + 5.4, val = h ? v : lerp([.2, 0, .1, .1, .1, .1][i], [6.4, 0, 3.1, 1.8, 2.6, 4.2][i], run(t));
        s.text("MB/s", W - 18, y, { size: 15, weight: 600, align: "r" });
        s.roll(val, W - 60, y, { size: 15, weight: 600, align: "r", dec: 1 }); s.text("↓", W - (val >= 10 ? 104 : 94), y, { size: 15, weight: 600, align: "r" });
      });
      s.rect(0, ROW * HERO + 8, 3.5, ROW - 16, P.lime, 1.7);
      const p = side.begin(P.bg2), q = 196;
      p.text("Kdenlive lessons", 20, 40, { size: 22, weight: 600, fam: "InterDisplay" }); p.dot(26, 63, 4.5, P.lime); p.text("Downloading", 38, 68, { size: 14.5, weight: 600 });
      p.text("Download", 20, q + 88, { size: 15, weight: 600 }); p.text("30 min", PW - 20, q + 88, { size: 13, align: "r", color: P.text2 });
      for (let i = 0; i < 26; i++) { const last = i - 20, a = i < 21 ? .045 + .02 * hash(i) : .05 + .92 * smooth(clamp(run(t) * 3.4 - last * .38)) * (.86 + .14 * hash(i * 3)); p.rect(20 + i * 13.9, q + 104 + 116 * (1 - a), 11, 116 * a, i > 20 && run(t) > .05 ? P.lime : "#8a8a92", 2); }
      p.hline(20, q + 221, PW - 40, P.line2);
      const c = tip.begin("#222228"), pr = click(t, GO), hov = inout(t, 3.1, 3.3);
      c.icon("gauge", 16, 16, 21, P.text); c.text("Quiet mode is on: 1 MB/s", 48, 25, { size: 15.5, weight: 500 }); c.text("for all downloads together.", 48, 45, { size: 15.5, weight: 500 });
      button(c, 48, 58, 104, 33, "Full speed", { bg: mix("#3a3a42", P.lime, Math.max(hov * .0, pr)), color: mix(P.white, P.ink, pr), press: pr * 1.4, size: 14.5 });
    },
    place(t) {
      const off = t >= BACK ? 0 : inout(t, GO + .16, GO + .7), pa = inout(t, 2.35, 2.6) * (1 - inout(t, 4.0, 4.25));
      const [px, py] = hand([[2.35, X + 300, 250], [3.25, X + 122, 170], [4.3, X + 126, 174]], t);
      return [{ sheet: list, o: [0, 0, 0], floor: 1 }, { sheet: side, o: [X, 0, 0], floor: 1 },
        { sheet: tip, o: [X + 18, 90 - 14 * off, 13 + 34 * off], tilt: -24 * off, a: 1 - smooth(seg(off, .25, 1)), k: [1.3, .05, .7, 1] },
        { sheet: ptr, scale: 1.35, o: [px, py, 24 - 6 * click(t, GO)], a: pa, k: [.4, 0, .5, 1] }];
    },
    cam: path([[0, 408, 120, 0, 240, -36, 21, -3.2, 30], [.95, 414, 117, 0, 226, -32, 20, -2.8, 30], [1.6, 560, 122, 8, 276, 4, 22, 1.4, 34], [2.25, X + 176, 160, 13, 318, 25, 15, 2.2, 32], [3.55, X + 172, 164, 13, 290, 15, 11, 1.2, 32], [4.2, X + 262, 392, 0, 290, 26, 40, 2.6, 38], [4.8, X + 256, 388, 0, 300, 16, 42, 1.4, 38], [5.5, 416, 124, 0, 262, -34, 23, -3.0, 32], [6.2, 408, 122, 0, 248, -37, 22, -3.4, 30]], { ring: D, log: [3], sm: .15 }),
    focus: path([[0, 440, 90, 0], [1.05, 440, 90, 0], [1.7, X + 60, 120, 13], [3.7, X + 110, 145, 13], [4.2, X + 330, 380, 0], [4.8, X + 330, 370, 0], [5.45, 440, 90, 0], [6.1, 440, 90, 0], [6.5, 400, 88, 150], [6.74, 440, 90, 0]], { ring: D, sm: .07 }),
    ap: path([[0, 25], [1.2, 25], [2.2, 19], [3.6, 19], [4.3, 22], [5.4, 25]], { ring: D }), flat: [.45, .2], exposure: 3.3, glass: 1.5,
    lights: t => [light([X + 26, 63, 1], P.lime, 1.6, 4.5, { of: "side", floor: .05 })],
  });
}
