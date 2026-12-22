// "And the next ones?" One button is pressed; then the camera lies along the feed, and new episodes come in and load by themselves.
"use strict";
{
  const D = 6.6, W = 560, H = 66, PRESS = 1.36, NEW = [2.0, 2.8, 3.6];
  const ROWS = [["Open Movie S01E07", "1.3 GB"], ["Open Movie S01E06", "1.2 GB"], ["Open Movie S01E05", "1.3 GB"], ["Open Movie S01E04", "1.3 GB"], ["Night Tide (1961)", "1.9 GB"], ["Linux Mint 22.1", "2.9 GB"], ["Nosferatu, restored", "922 MB"], ["Debian 12.9", "3.9 GB"], ["Metropolis, 1927", "4.4 GB"]];
  let feed, ask, ptr; const fresh = [];
  const come = (i, t) => { const T = NEW[2 - i]; return t > 5.6 ? 0 : spring(t - T, 1.35, .84); };      // i: 0 is the newest
  const pushed = t => come(0, t) + come(1, t) + come(2, t);
  const draw = (s, i, y, t, o = {}) => {
    const [n, z] = ROWS[i], mine = i < 3, T = mine ? NEW[2 - i] + .25 : -9, k = mine ? clamp((t - T) / 1.25) : 1, done = mine ? inout(t, T + 1.2, T + 1.45) : i === 3 ? 1 : 0;
    if (mine) s.dot(16, y + H / 2, 4.5, P.lime, 1 - done);
    s.text(n, 32, y + 30, { size: 19, weight: 600, track: -.15, color: mix(P.white, P.text2, i > 2 ? .5 : 0) }); s.text("Open Movie series", 32, y + 51, { size: 14.5, color: P.text2 });
    if (mine && done < 1) { s.with(() => { s.text(`Downloading · ${Math.round(k * 100)}%`, W - 24, y + 31, { size: 16, weight: 600, align: "r", color: P.lime }); s.bar(W - 174, y + 43, 150, 6, k, P.lime, .7, t); }, 1 - done); }
    if (done > 0) { s.text("Downloaded", W - 52, y + 39, { size: 16, weight: 600, align: "r", color: P.text2, a: done }); s.icon("check", W - 44, y + 23, 20, mix(P.text2, P.lime, mine ? .9 : 0), done); }
    if (i > 3) s.text(z, W - 24, y + 39, { size: 16, align: "r", color: P.text2 });
    if (!o.bare) s.hline(0, y + H - 1, W, P.line);
  };
  film({
    name: "episodes", dur: D,
    say: [[6.0, 7.75, "And the next ones?", "you"], [2.3, 4.5, "By themselves.", "bolt"]],
    make() { feed = new Sheet("feed", W, H * 9, 4.5, { r: 14 }); ask = new Sheet("ask", 470, 230, 5, { r: 16 }); ptr = new Sheet("ptr", 16, 24, 16); drawPointer(ptr); for (let i = 0; i < 3; i++) fresh.push(new Sheet("n" + i, W, H, 5)); },
    draw(t) {
      const s = feed.begin(P.bg2), q = pushed(t); for (let i = 3; i < 9; i++) draw(s, i, H * (i - 3 + q), t);
      fresh.forEach((f, i) => { f.begin("#1c1c20"); draw(f, i, 0, t); });
      const a = ask.begin(P.card), pr = click(t, PRESS);
      a.text("Series", 24, 36, { size: 15, color: P.text2 }); a.rect(24, 46, 422, 46, P.white, 11, .05); a.frame(24, 46, 422, 46, P.line2, 11); a.text("Open Movie", 40, 75.5, { size: 19, weight: 500 });
      a.text("From this one, S01E04", 24, 127, { size: 17, weight: 500 }); a.rect(228, 106, 78, 32, P.lime, 9, .2); a.icon("check", 238, 114, 16, P.lime); a.text("1080p", 258, 127.5, { size: 15, weight: 600, color: P.lime });
      a.hline(0, 153, 470, P.line2); button(a, 218, 168, 232, 46, "Download new episodes", { bg: mix(P.lamp, "#ffffff", pr * .4), color: P.ink, press: pr * 2, size: 18, r: 11 });
    },
    place(t) {
      const off = t < 5 ? inout(t, PRESS + .14, PRESS + .8) : 1 - spring(t - 5.35, 1.25, .9), L = [{ sheet: feed, o: [0, 0, 0], floor: 1 }], [px, py] = hand([[-.3, 560, 330], [1.1, 470, 252], [2.2, 480, 262]], t > 5.8 ? t - D : t);
      fresh.map((f, i) => i).reverse().forEach(i => { const k = come(i, t), h = 1 - k, y = H * [come(1, t) * 0, come(0, t), come(0, t) + come(1, t)][i]; if (k > .001) L.push({ sheet: f3(i), o: [-60 * h, y - 130 * h, .8 + 120 * h], tilt: 46 * h, a: smooth(clamp(k * 2.2)), k: [1.3, .05 * Math.min(1, h * 5), .6 * Math.min(1, h * 5), 1] }); });
      if (off < 1) L.push({ sheet: ask, o: [60, 40 + 150 * off, 60 + 60 * off], tilt: 46 * off, a: 1 - smooth(seg(off, .3, 1)), k: [.75, .07, .7, 1] });
      L.push({ sheet: ptr, scale: 1.5, o: [px, py, 76 - 5 * click(t, PRESS)], a: (t > 5.8 ? inout(t, 6.0, 6.3) : 1) * (1 - inout(t, 1.75, 2.0)), k: [.4, 0, .5, 1] });
      return L;
    },
    cam: path([[0, 352, 218, 60, 430, 22, 24, 2.2, 36], [1.3, 368, 216, 60, 388, 16, 20, 1.6, 36], [2.2, 418, 70, 0, 352, 38, 27, 3.4, 36], [3.2, 410, 72, 0, 366, 32, 25, 2.8, 36], [4.4, 330, 98, 0, 470, 13, 26, 1.2, 38], [5.0, 310, 130, 0, 470, 8, 30, .7, 38], [6.0, 342, 222, 60, 446, 25, 26, 2.5, 36]], { ring: D, log: [3], sm: .17 }),
    focus: path([[0, 380, 222, 60], [1.5, 380, 222, 60], [2.3, 440, 40, 0], [4.8, 400, 60, 0], [5.5, 380, 160, 60], [5.9, 380, 222, 60]], { ring: D, sm: .08 }),
    ap: 23, flat: [.6, .3], exposure: 3.2, glass: 1.5,
  });
  const f3 = i => fresh[i];
}
