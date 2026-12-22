// The cover of 2.7: the search box of the program, and what one can do there from now on.
"use strict";
{
  const W = 900, R = ["Night of the Living Dead", "Metropolis, 1927", "Nosferatu, restored", "Night Tide (1961)"];
  let box;
  film({
    name: "cover", dur: 8, sway: 0,
    make() {
      box = new Sheet("box", W, 470, 4.5, { r: 20 }); const s = box.begin(P.card);
      s.rect(24, 28, W - 210, 74, P.white, 14, .05); s.frame(24, 28, W - 210, 74, mix(P.line2, P.text2, .8), 14, 1, 1.8); s.icon("search", 46, 51, 28, P.text2);
      const w = s.text("Ask away", 92, 79, { size: 40, weight: 600, fam: "InterDisplay", track: -.4 }); s.rect(92 + w + 5, 46, 3.4, 39, P.lime, 1.7);
      button(s, W - 168, 28, 144, 74, "Search", { bg: P.lamp, color: P.ink, size: 26, r: 14 }); s.hline(0, 128, W, P.line2);
      R.forEach((n, i) => { const y = 129 + i * 84; s.text(n, 32, y + 40, { size: 25, weight: 600 }); s.text("Internet Archive", 32, y + 66, { size: 18, color: P.text2 }); s.icon("download", W - 66, y + 27, 30, P.text2); s.hline(0, y + 83, W, P.line); });
    },
    place: () => [{ sheet: box, o: [0, 0, 0], floor: 1, k: [1.0, 0, 0, 1] }],
    cam: () => [330, 82, 0, 660, 27, 27, 2.6, 34], focus: () => [190, 66, 0], ap: 34, flat: [.42, .2], exposure: 3.2, glass: 1.6,
    over(g, t, w, h) {
      // the name of the program and the number, where the films have their words
      const k = h / 500 * .33, num = `700 ${h / 500 * 47}px InterDisplay`; g.font = num; const nw = g.measureText("2.7").width, all = 754 * k + 16 * h / 500 + nw, x = w - all - h * .09, y = h * .855;
      const dark = g.createLinearGradient(0, h * .5, 0, h); dark.addColorStop(0, "rgba(5,5,6,0)"); dark.addColorStop(1, "rgba(5,5,6,.72)"); g.fillStyle = dark; g.fillRect(0, h * .5, w, h * .5);
      g.save(); g.translate(x, y - 100 * k); g.scale(k, k); g.fillStyle = "#fff"; g.fill(BRAND.name); g.fillStyle = P.lime; g.fill(BRAND.sign); g.restore();
      g.fillStyle = P.lime; g.textAlign = "left"; g.textBaseline = "alphabetic"; g.fillText("2.7", x + 754 * k + 16 * h / 500, y);
    },
  });
}
