// "Oops." The note that offers it back, then up to the list, where the row slides into its old place. And the hand slips again.
"use strict";
{
  const D = 6.4, W = 500, AT = 2, PRESS = 1.72, GONE = 4.72, TX = 236, TY = 262, TW = 384;
  const ROWS = [["Cosmos Laundromat", "2.0 of 5.2 GB · 14 peers", .38, "↓ 4.3 MB/s"], ["Open course 18.06", "0.8 of 6.2 GB · 9 peers", .12, "↓ 2.7 MB/s"], ["Tears of Steel", "4.7 of 6.6 GB · 21 peers", .71, "↓ 9.8 MB/s"], ["Nature sounds", "378 of 922 MB", .41, "paused"], ["Sintel 4K", "sent 3.1 of 8.8 GB", .35, "↑ 802 KB/s"], ["Fedora 43 Live", "sent 0.4 of 4.8 GB", .08, "↑ 270 KB/s"], ["Big Buck Bunny", "limit reached", 1, "—"]];
  let list, one, note, ptr;
  const here = t => t < GONE ? spring(t - 2.02, 1.55, .92) : 1 - inout(t, GONE + .16, GONE + .5), slide = t => t < GONE ? 1 - spring(t - 2.12, 1.35, .86) : 0;
  const up = t => t < 3 ? 1 - inout(t, PRESS + .1, PRESS + .5) : spring(t - 5.06, 1.7, .84);
  film({
    name: "undo", dur: D,
    say: [[5.95, 7.7, "Oops.", "you"], [2.75, 4.35, "Phew.", "you"]],
    make() { list = new Sheet("list", W, ROW * 7, 5, { r: 14 }); one = new Sheet("one", W, ROW, 6); note = new Sheet("note", TW, 62, 7, { r: 15 }); ptr = new Sheet("ptr", 16, 24, 16); drawPointer(ptr); },
    draw(t) {
      const s = list.begin(P.bg2), k = here(t); let y = 0;
      const line = (r, sh, yy, o) => { const up = r[3][0] === "↑", still = r[3] === "paused" || r[3] === "—"; row(sh, { icon: still ? (r[3] === "—" ? "circle-check" : "circle-pause") : up ? "fill/circle-arrow-up" : "fill/circle-arrow-down", sign: still ? P.text3 : P.white, name: r[0], line: r[1], k: r[2], bar: still ? "#8c8c94" : P.text, live: r[3][0] === "↓" ? .8 : 0, right: r[3], rightColor: still ? P.text2 : P.text }, yy, { w: W, bar: [W - 232, 96], t: t / D * 5, ...o }); };
      ROWS.forEach((r, i) => { if (i === AT) { s.rect(0, y, W, ROW * k, P.bg); y += ROW * k; } else { line(r, s, y); y += ROW; } });
      const c = one.begin("#1f1f24"), sel = inout(t, 4.1, 4.3); line(ROWS[AT], c, 0, { sel: .4 + sel * 1.4, bare: 1 }); c.rect(0, 8, 3.5, ROW - 16, P.lime, 1.7, Math.max(Math.exp(-Math.max(0, t - 2.9) * .9) * (t > 2 && t < 5 ? 1 : 0), sel));
      const n = note.begin("#232328"), pr = click(t, PRESS), hov = inout(t, 1.35, 1.55) * (t < 3 ? 1 : 0);
      n.icon("info", 17, 20, 22, P.text2); n.text("Removed: Tears of Steel", 51, 37.2, { size: 17, weight: 500 }); button(n, TW - 122, 12, 108, 38, "Bring back", { bg: mix("#3a3a42", "#50505a", hov + pr), press: pr * 1.6, size: 16, r: 19 });
    },
    place(t) {
      const u = up(t), g = here(t), sl = slide(t), [px, py] = hand([[.55, TX + 372, TY + 92], [1.5, TX + TW - 60, TY + 34], [2.3, TX + TW - 56, TY + 38], [3.3, 330, 222], [4.15, 262, 158], [5.0, 262, 160], [6.4, TX + 400, TY + 100]], t);
      const gone = t > GONE ? inout(t, GONE, GONE + .34) : 0;
      return [{ sheet: list, o: [0, 0, 0], floor: 1 },
        { sheet: one, o: [150 * sl + 40 * gone, ROW * AT - ROW * (1 - Math.min(1, g)) * .5, .8 + 26 * sl + 16 * gone], turn: -16 * sl, r: 10 * Math.min(1, sl * 3), a: t < GONE ? smooth(seg(t, 2.1, 2.4)) : 1 - gone, k: [1.3, .04 * Math.min(1, sl * 4), .7 * Math.min(1, sl * 4), 1] },
        { sheet: note, o: [TX, TY + 70 * (1 - u), 46 - 20 * (1 - u)], tilt: 34 * (1 - u), a: smooth(clamp(u * 1.5 - .2)), k: [1.3, .07, .75, 1] },
        { sheet: ptr, scale: 1.4, o: [px, py, 58 - 5 * click(t, PRESS) - 44 * inout(t, 2.2, 3.2) + 44 * inout(t, 5, 5.8)], a: inout(t, .5, .8) * (1 - inout(t, 5.0, 5.2)), k: [.4, 0, .5, 1] }];
    },
    cam: path([[0, TX + 208, TY + 42, 46, 404, 27, 24, 2.6, 34], [1.6, TX + 218, TY + 40, 46, 372, 21, 20, 2.0, 34], [2.35, 330, 214, 22, 372, -4, 30, -.6, 36], [3.1, 190, 158, 0, 300, -31, 25, -3.0, 32], [4.5, 182, 156, 0, 272, -24, 21, -2.2, 32], [5.25, 300, 226, 20, 352, 6, 30, .6, 36], [6.1, TX + 204, TY + 44, 46, 416, 29, 25, 2.8, 34]], { ring: D, log: [3], sm: .16 }),
    focus: path([[0, TX + 170, TY + 32, 46], [1.75, TX + 190, TY + 32, 46], [2.5, 210, 150, 6], [3.0, 130, 146, 1], [4.75, 130, 146, 1], [5.5, TX + 170, TY + 32, 46]], { ring: D, sm: .08 }),
    ap: 23, flat: [.62, .3], exposure: 3.3, glass: 1.5,
    lights: t => ROWS.map((r, i) => light([27, ROW * (i + (i > AT ? here(t) - 1 : 0) + .5), 1], "#f2f2ff", i === AT || i === 3 || i === 6 ? 0 : .5, 9, { of: "list" })),
  });
}
