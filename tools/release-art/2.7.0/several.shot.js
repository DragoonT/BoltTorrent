// "One by one?" The torrents hang before the lens and land in one window, one after another; one button takes them all.
"use strict";
{
  const D = 6.6, W = 460, H = 62, N = 6, X = 18, Y0 = 84, PRESS = 4.0;
  const T = [["Tears of Steel 2160p", "16.5 GB"], ["Caminandes, all episodes", "9.4 GB"], ["Cosmos Laundromat", "22.0 GB"], ["Fedora 43 Live", "7.1 GB"], ["Sintel 4K", "14.9 GB"], ["Big Buck Bunny 60fps", "8.7 GB"]], SUM = [0, 16.5, 25.9, 47.9, 55, 69.9, 78.6];
  let box, foot, ptr; const cards = [];
  // when each lands and leaves; the first two are on their places as the film begins
  const LAND = [-.84, -.36, 1.35, 1.62, 1.86, 2.08], off = i => PRESS + .2 + i * .085;
  const down = (i, t) => { const u = t > 5 ? t - D : t; return u < LAND[i] - .75 ? 0 : seg(u, LAND[i] - .75, LAND[i]); };
  const count = t => { let n = 0; for (let i = 0; i < N; i++) n += t > PRESS + .2 && t < 5.1 ? 1 - inout(t, off(i), off(i) + .2) : inout(t > 5 ? t - D : t, LAND[i] - .1, LAND[i] + .12); return n; };
  const total = t => { const c = clamp(count(t), 0, N), i = Math.floor(c); return lerp(SUM[i], SUM[Math.min(N, i + 1)], c - i); };
  film({
    name: "several", dur: D,
    say: [[5.9, 7.75, "One by one?", "you"], [2.35, 4.0, "All at once.", "bolt"]],
    make() {
      box = new Sheet("box", W, Y0 + N * (H + 6) + 82, 5, { r: 18 }); foot = new Sheet("foot", W, 74, 6); ptr = new Sheet("ptr", 16, 24, 16); drawPointer(ptr);
      T.forEach(([n, z], i) => { const c = new Sheet("c" + i, W - 2 * X, H, 5, { r: 12 }), s = c.begin("#222227"); s.tick(16, 21, 20, 1); s.text(n, 52, 38, { size: 18, weight: 600, track: -.15 }); s.text(z, W - 2 * X - 18, 38, { size: 16, align: "r", color: P.text2 }); cards.push(c); });
    },
    draw(t) {
      const s = box.begin(P.card), n = Math.round(count(t));
      s.text(n === 1 ? "1 torrent" : `${n} torrents`, 24, 42, { size: 26, weight: 600, fam: "InterDisplay" }); s.text(`${total(t).toFixed(1)} GB`, 24, 65, { size: 15, color: P.text2 }); s.icon("x", W - 42, 24, 20, P.text2);
      for (let i = 0; i < N; i++) s.frame(X, Y0 + i * (H + 6), W - 2 * X, H, P.line2, 12, .55);
      const f = foot.begin(P.card), pr = click(t, PRESS); f.hline(0, 0, W, P.line2);
      f.text(`${n} of ${N}, ${total(t).toFixed(1)} GB`, 24, 43, { size: 15, color: P.text2 }); button(f, W - 176, 16, 156, 44, `Download ${n}`, { bg: mix(P.lamp, "#ffffff", pr * .4), color: P.ink, icon: "inbox", press: pr * 2, size: 17, r: 11 });
    },
    place(t) {
      const L = [{ sheet: box, o: [0, 0, 0], floor: 1 }, { sheet: foot, o: [0, Y0 + N * (H + 6) + 8, .5], k: [.5, 0, 0, 1] }], [px, py] = hand([[2.5, 420, 560], [3.6, W - 88, Y0 + N * (H + 6) + 52], [5.0, W - 80, Y0 + N * (H + 6) + 60]], t);
      T.map((_, i) => i).reverse().forEach(i => {
        const k = down(i, t), e = spring(k * 1.15, 1.05, .80), g = t > PRESS && t < 5.1 ? inout(t, off(i), off(i) + .42) : 0, y = Y0 + i * (H + 6), h = 1 - e, drift = Math.sin(TAU * t / D * 2 + i * 1.9);
        if (t > 5.0 && k <= 0 && i > 1 && t < 5.4) return;
        const wait = i > 1 && k <= 0 ? smooth(seg(t > 5 ? t - D : t, -1.2, -.4)) : 1;
        L.push({ sheet: cards[i], o: [X + h * [40, 60, 130, 150, -30, 40][i] + (h > .02 ? drift * 5 : 0) - 330 * g, y + h * [40, 30, -120, -40, -300, -250][i] + 30 * g, 1 + h * [170, 170, 120, 235, 190, 300][i] + 60 * g], turn: -26 * h + 30 * g, tilt: -22 * h, spin: h * (i % 2 ? 6 : -7) + drift * h, a: (1 - smooth(seg(g, .35, 1))) * wait * (i < 2 ? smooth(clamp(k * 4)) : 1), k: [1.3, .06 * (1 - .8 * Math.min(1, h)), .7, 1] });
      });
      L.splice(2, N + 1, ...L.slice(2).sort((a, b) => a.o[2] - b.o[2]));        // what hangs nearer to the lens is drawn over the rest
      L.push({ sheet: ptr, scale: 1.5, o: [px, py, 14 - 5 * click(t, PRESS)], a: inout(t, 2.5, 2.8) * (1 - inout(t, 4.3, 4.6)), k: [.4, 0, .5, 1] });
      return L;
    },
    cam: path([[0, 214, 136, 12, 400, -27, 26, -3.0, 34], [1.1, 222, 146, 12, 392, -21, 24, -2.2, 34], [2.3, 244, 262, 6, 470, 8, 18, .8, 38], [3.2, 300, Y0 + N * (H + 6) - 22, 0, 352, 27, 21, 2.6, 34], [4.1, 306, Y0 + N * (H + 6) - 14, 0, 320, 22, 17, 2.2, 34], [4.9, 250, 260, 0, 470, 2, 22, 0, 38], [5.9, 210, 140, 12, 412, -29, 28, -3.2, 34]], { ring: D, log: [3], sm: .17 }),
    focus: path([[0, 150, 146, 2], [1.2, 150, 150, 2], [2.2, 210, 300, 4], [3.0, 330, Y0 + N * (H + 6) + 30, 1], [4.2, 330, Y0 + N * (H + 6) + 30, 1], [5.0, 200, 230, 1], [5.8, 150, 146, 2]], { ring: D, sm: .08 }),
    ap: 23, flat: [.62, .45], exposure: 3.2, glass: 1.5,
  });
}
