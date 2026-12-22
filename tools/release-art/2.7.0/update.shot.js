// "What's new?" The button in the title bar opens the window of the news. The first picture in that window is this very film:
// the camera goes into it, and it begins again.
"use strict";
{
  const D = 6.6, PRESS = 1.2, W = 640, NX = 470, NY = 96, PAD = 26, CW = W - 2 * PAD, CH = CW / 3, PW = (CW - 16) / 2, PH = PW * 2 / 3, GY = 104 + CH + 22, Z = 40;
  const PIC = { x: NX + PAD, y: NY + GY, z: Z }, IN = 6.42;     // where that picture lies, and when it fills the frame
  const NAMES = [["update", "The news of a version"], ["slow", "Why it is slow"], ["undo", "Bring back"], ["several", "Several at once"]];
  let bar, news, foot, ptr, me = null, cover; const shots = {};
  const image = src => new Promise(ok => { const i = new Image(); i.onload = () => ok(i); i.onerror = () => ok(null); i.src = src; });
  const paint = () => {
    const s = news.begin(P.card), g = s.g;
    s.text("BoltTorrent 2.7.0", PAD, 48, { size: 27, weight: 600, fam: "InterDisplay" }); s.text("Ask away · you have 2.6.0", PAD, 76, { size: 16, color: P.text2 }); s.icon("x", W - 46, 28, 22, P.text2);
    const pic = (im, x, y, w, h) => { s.rect(x, y, w, h, "#0c0c0e", 11); if (im) { g.save(); g.beginPath(); g.roundRect(x, y, w, h, 11); g.clip(); g.imageSmoothingQuality = "high"; g.filter = "brightness(.62)"; g.drawImage(im, x, y, w, h); g.restore(); } s.frame(x, y, w, h, P.white, 11, .10); };
    pic(cover, PAD, 104, CW, CH);
    NAMES.forEach(([n, name], i) => { const x = PAD + (i % 2) * (PW + 16), y = GY + Math.floor(i / 2) * (PH + 62); pic(n === "update" ? me : shots[n], x, y, PW, PH); s.text(name, x + 2, y + PH + 28, { size: 18, weight: 600 }); });
  };
  film({
    name: "update", dur: D,
    say: [[-.19, 1.0, "What's new?", "you"], [2.0, 3.7, "See for yourself.", "bolt"]],
    async load() { cover = await image("/media/releases/2.7.0/cover.png"); for (const [n] of NAMES) if (n !== "update") shots[n] = await image(`/media/releases/2.7.0/${n}.webp`); },
    make() {
      bar = new Sheet("bar", 1200, 760, 3.4); news = new Sheet("news", W, 740, 6, { r: 18 }); foot = new Sheet("foot", W, 78, 5, { r: 16 }); ptr = new Sheet("ptr", 16, 24, 16); drawPointer(ptr);
      const f = foot.begin("#202025"); f.hline(0, 0, W, P.line2); f.text("Later", W - 262, 47, { size: 18, weight: 600, align: "r", color: P.text2 }); button(f, W - 236, 16, 210, 46, "Update and restart", { bg: P.lamp, color: P.ink, size: 18, r: 11 });
      paint(); frame(0, 1080, 720, { rays: 64, slices: 4 });
      me = document.createElement("canvas"); me.width = 1080; me.height = 720; me.getContext("2d").drawImage(paper, 0, 0); paint();
    },
    draw(t) {
      const s = bar.begin(P.bg), pr = click(t, PRESS), hov = inout(t, .9, 1.05);
      s.rect(0, 0, 1200, 58, "#121215"); s.hline(0, 57, 1200, P.line2);
      s.with(() => { const g = s.g; g.translate(24, 19); g.scale(.19, .19); g.fillStyle = css(P.text); g.fill(BRAND.name); g.fillStyle = css(P.lime); g.fill(BRAND.sign); });
      s.icon("command", 420, 18, 21, P.text2); s.text("Commands", 450, 35, { size: 17, color: P.text2 }); s.frame(540, 15, 62, 27, P.line2, 7); s.text("Ctrl+P", 571, 34, { size: 14.5, align: "c", color: P.text2 });
      button(s, 704, 9, 116, 40, "Update", { bg: mix(P.lamp, "#ffffff", hov * .1 + pr * .4), color: P.ink, icon: "refresh-cw", press: pr * 2, size: 18, r: 10 });
      s.dot(848, 29, 5, P.lime); s.text("Connected", 862, 35, { size: 17, weight: 500 }); ["satellite-dish", "gauge", "settings"].forEach((n, i) => s.icon(n, 966 + i * 46, 18, 21, P.text2));
      [["Download", "7.5", 30, 430], ["Upload", "1.3", 474, 250], ["Queue", "1:16", 738, 250]].forEach(([n, v, x, w]) => { s.rect(x, 82, w, 180, P.bg2, 16); s.frame(x, 82, w, 180, P.line2, 16); if (n !== "Queue") s.text(n, x + 20, 116, { size: 18, weight: 600 }); if (n === "Download") s.text(v, x + 18, 178, { size: 56, weight: 600, fam: "InterDisplay" }); });
      s.rect(30, 290, 958, 460, P.bg2, 16); for (let i = 0; i < 6; i++) row(s, { icon: "fill/circle-arrow-down", name: ["Arch Linux 2026.12.01", "OpenStreetMap", "Kdenlive lessons", "Fedora 43 Live", "Nature sounds", "Sintel 4K"][i], line: "", k: [.64, .22, .07, 0, .41, 1][i], right: ["↓ 4.4 MB/s", "↓ 1.8 MB/s", "↓ 1.3 MB/s", "1st in line", "paused", "↑ 802 KB/s"][i] }, 296 + i * 74, { x: 30, w: 958, h: 74, size: 20, bar: [560, 160] });
    },
    place(t) {
      const u = spring(t - PRESS - .12, 1.35, .88), a = smooth(seg(t, PRESS + .1, PRESS + .4)), dim = lerp(1, .32, a), [px, py] = hand([[-.2, 860, 118], [1.0, 776, 36], [1.6, 780, 40]], t), at = [NX + 40 * (1 - u), NY - 60 * (1 - u)], turn = 14 * (1 - u), sc = .9 + .1 * u;
      const L = [{ sheet: bar, o: [0, 0, 0], floor: 1, k: [1.0, 0, 0, dim] }];
      if (a > 0) L.push({ sheet: news, scale: sc, o: [at[0], at[1], Z - 26 * (1 - u)], tilt: turn, a, k: [.95, .06, .7, 1] }, { sheet: foot, scale: sc, o: [at[0], at[1] + (740 - 78) * sc, Z + 6 - 26 * (1 - u)], tilt: turn, a, k: [.6, .03, .5, 1] });
      L.push({ sheet: ptr, scale: 1.5, o: [px, py, 10 - 5 * click(t, PRESS)], a: 1 - inout(t, 1.35, 1.6), k: [.4, 0, .5, 1] });
      return L;
    },
    cam: path([[.1, 776, 46, 0, 330, -27, 24, -2.8, 32], [1.15, 772, 42, 0, 292, -20, 20, -2.0, 32], [2.1, NX + 330, NY + 176, Z, 640, 17, 17, 1.8, 36], [3.1, NX + 316, NY + 190, Z, 590, 11, 13, 1.2, 36], [4.2, NX + 236, NY + 356, Z, 520, -9, 10, -.9, 34], [5.2, PIC.x + PW / 2 + 12, PIC.y + PH / 2 + 8, Z, 380, -4, 4, -.3, 32], [IN - .1, PIC.x + PW / 2, PIC.y + PH / 2, Z, PW, 0, 0, 0, 32]], { log: [3], sm: .15 }),
    sway: t => inout(t, .1, .9) * (1 - inout(t, 4.6, 5.8)),
    focus: path([[0, 770, 30, 0], [1.25, 770, 30, 0], [2.0, NX + 300, NY + 180, Z], [3.4, NX + 260, NY + 200, Z], [4.3, PIC.x + PW / 2, PIC.y + PH / 2, Z]], { sm: .08 }),
    ap: path([[0, 23], [1.3, 23], [2.2, 30], [4.2, 26], [5.6, 6]]), flat: [.6, .4], exposure: 3.2, glass: 1.4,
    // the picture fills the frame: what the lens made of it gives way to the picture itself
    over(g, t, w, h) {
      const k = inout(t, 5.2, 6.1); if (!me || k <= 0) return;
      const c = at(FILM.cam, t), u = w / c[3], x = w / 2 + (PIC.x - c[0]) * u, y = h / 2 + (PIC.y - c[1]) * u;
      g.globalAlpha = k; g.beginPath(); g.roundRect(x, y, PW * u, PH * u, 11 * u * (1 - inout(t, 5.9, IN))); g.clip(); g.imageSmoothingQuality = "high"; g.drawImage(me, x, y, PW * u, PH * u);
    },
  });
}
