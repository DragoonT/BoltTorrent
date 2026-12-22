// "No space left?" Along the full bar of the disk to the few megabytes at its end, down to what is biggest, and the bar runs back.
"use strict";
{
  const D = 6.8, W = 560, H = 62, Y0 = 138, TICK = [2.3, 2.78], DEL = 4.32, FULL = 5.72, YF = Y0 + H * 5;
  const T = [["Blender films, all in 4K", "ratio 2.60 · last upload 3 days ago", 62.1], ["Silent films of the 1920s", "ratio 1.90 · last upload 26 days ago", 48.3], ["Live recordings, 2025", "ratio 0.40 · last upload 12 days ago", 31.0], ["Nature sounds", "ratio 2.00 · last upload 48 days ago", 22.4], ["OpenStreetMap", "ratio 0.20 · uploading now", 18.7], ["Caminandes, sources", "ratio 3.10 · last upload yesterday", 14.9], ["Public domain comics", "nothing uploaded yet", 9.6]];
  let box, foot, ptr;
  const tick = (i, t) => i < 2 && t < FULL ? outs(t, TICK[i] - .02, TICK[i] + .2) : 0, gone = t => t < FULL ? inout(t, DEL + .2, DEL + .75) : 1 - inout(t, FULL, FULL + .75);
  const free = t => t < FULL ? .3 + 110.4 * inout(t, DEL + .3, DEL + 1.05) : .3 + 110.4 * (1 - inout(t, FULL, D - .22));      // what is free is soon taken again
  const sum = t => 62.1 * inout(t, TICK[0], TICK[0] + .4) + 48.3 * inout(t, TICK[1], TICK[1] + .4);
  film({
    name: "space", dur: D,
    say: [[6.15, 7.95, "No space left?", "you"], [1.5, 2.95, "Biggest first.", "bolt"], [4.75, 5.9, "Plenty.", "you"]],
    make() { box = new Sheet("box", W, YF + 10, 5, { r: 18 }); foot = new Sheet("foot", W, 88, 6, { r: 16 }); ptr = new Sheet("ptr", 16, 24, 16); drawPointer(ptr); },
    draw(t) {
      const s = box.begin(P.card), f = free(t), g = gone(t), ok = inout(f, 5, 14);
      s.icon("hard-drive", 22, 27, 24, P.text); s.text("D:", 58, 46, { size: 21, weight: 600 }); const bw = 268;
      s.rect(96, 33, bw, 12, P.miss, 6); s.rect(96, 33, bw * (1 - f / 932 * 3.2), 12, mix(P.amber, P.text, ok), 6);
      const uw = s.text(f >= 1 ? "GB free" : "MB free", W - 24, 45, { size: 18, weight: 600, align: "r" }); s.roll(f >= 1 ? f : 317, W - 30 - uw, 45, { size: 18, weight: 600, align: "r" });
      s.icon("triangle-alert", 24, 70, 20, P.amber, 1 - inout(f, 6, 12)); s.text("Downloads on D: are 7.5 GB short", 58, 86, { size: 17.5, weight: 500, color: P.amber, a: 1 - inout(f, 6, 12) });
      s.text("Biggest first", 24, 124, { size: 16, weight: 600 }); s.text(g > .5 ? "9 torrents · 114 GB" : "11 torrents · 224 GB", W - 24, 124, { size: 15, align: "r", color: P.text2 }); s.hline(0, Y0 - 1, W, P.line2);
      let y = Y0;
      T.forEach(([n, l, z], i) => {
        const k = tick(i, t), hgt = H * (i < 2 ? 1 - g : 1), a = i < 2 ? 1 - smooth(clamp(g * 1.8)) : 1; if (hgt < .5) return;
        s.clip(0, y, W, hgt, () => { s.with(() => { s.rect(0, y, W, H, P.lime, 0, .07 * k); s.tick(24, y + 20, 22, k); s.text(n, 62, y + 28, { size: 19, weight: 600, track: -.15 }); s.text(l, 62, y + 49, { size: 14.5, color: P.text2 }); s.text(`${z.toFixed(1)} GB`, W - 24, y + 38, { size: 19, weight: 600, align: "r", a: inout(t, 1.0, 1.5) * (1 - inout(t, 5.9, 6.2)) }); }, a); s.hline(0, y + hgt - 1, W, P.line); });
        y += hgt;
      });
      const b = foot.begin("#202025"), v = t < FULL ? sum(t) * (1 - g) : 0, pr = click(t, DEL), any = v > .5;
      b.hline(0, 0, W, P.line2);
      if (any) { b.text("Frees", 24, 42, { size: 24, weight: 600, fam: "InterDisplay" }); const w = b.roll(v, 94, 42, { size: 24, weight: 600, fam: "InterDisplay", dec: 1, color: P.lime }); b.text("GB", 100 + w, 42, { size: 24, weight: 600, fam: "InterDisplay", color: P.lime }); b.text(v > 7.5 ? "Enough for the downloads" : "", 24, 67, { size: 15.5, color: P.text2 }); }
      else { b.text("Nothing is ticked", 24, 42, { size: 21, weight: 600 }); b.text("Tick what you no longer need", 24, 67, { size: 15.5, color: P.text2 }); }
      button(b, W - 148, 20, 124, 48, "Delete…", { bg: mix("#8f2b27", "#d8443c", clamp(v / 40) * .75 + pr * .4), color: mix("#d9a8a5", P.white, clamp(v / 40)), icon: "trash", press: pr * 2, size: 18, r: 11 });
    },
    place(t) {
      const [px, py] = hand([[1.4, 260, 330], [2.2, 38, Y0 + 32], [2.42, 38, Y0 + 32], [2.72, 40, Y0 + H + 32], [2.95, 44, Y0 + H + 34], [4.1, W - 78, YF + 50], [5.0, W - 70, YF + 56]], t);
      return [{ sheet: box, o: [0, 0, 0], floor: 1 }, { sheet: foot, o: [0, YF, 6], k: [.9, .03, .5, 1] }, { sheet: ptr, scale: 1.5, o: [px, py, 18 - 5 * Math.max(click(t, TICK[0]), click(t, TICK[1]), click(t, DEL))], a: inout(t, 1.4, 1.7) * (1 - inout(t, 4.75, 5.0)), k: [.4, 0, .5, 1] }];
    },
    cam: path([[0, 372, 88, 0, 402, -29, 24, -3.0, 36], [1.0, 384, 84, 0, 372, -24, 22, -2.4, 36], [2.0, 158, 186, 0, 356, 26, 25, 2.6, 34], [2.9, 176, 200, 0, 366, 20, 23, 2.0, 34], [3.6, 306, YF + 14, 6, 508, 14, 21, 1.4, 38], [4.35, 316, YF + 16, 6, 470, 9, 19, .8, 38], [5.05, 360, 92, 0, 410, -26, 26, -2.8, 36], [5.8, 366, 88, 0, 384, -30, 24, -3.2, 36]], { ring: D, log: [3], sm: .17 }),
    focus: path([[0, 430, 40, 0], [1.1, 440, 40, 0], [1.9, 120, 176, 0], [3.0, 130, 200, 0], [3.6, 240, YF + 44, 6], [4.4, 250, YF + 44, 6], [5.0, 430, 40, 0]], { ring: D, sm: .08 }),
    ap: 23, flat: [.6, .4], exposure: 3.2, glass: 1.5,
  });
}
