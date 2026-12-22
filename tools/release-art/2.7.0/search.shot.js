// "Where do I start?" The camera rides on the caret while the words are typed, then sinks into what is found.
"use strict";
{
  const D = 7, W = 560, WORDS = "night of the living dead", ENTER = 2.8, GET = 4.62, CLEAR = 5.75;
  const R = [["Night of the Living Dead", "Internet Archive · 10 Mar 2012", "4.7 GB"], ["Night of the Living Dead, restored", "Internet Archive · 9 Sep 2023", "58.0 GB"], ["Night of the Living Dead, radio play", "Internet Archive · 31 Oct 2019", "61 MB"], ["Living dead: posters and stills", "Internet Archive · 2 Feb 2021", "212 MB"], ["Night Tide (1961)", "Internet Archive · 17 May 2015", "1.9 GB"]];
  const H = 66, Y0 = 104; let box, ptr, at; const rows = [];
  const caretX = t => { const n = at.filter(x => x <= t).length; box.font(21, 500); return 62 + (t > CLEAR + .1 ? 0 : box.wide(WORDS.slice(0, n))); };
  film({
    name: "search", dur: D,
    say: [[6.2, 7.95, "Where do I start?", "you"], [1.3, 3.0, "Just type.", "bolt"]],
    make() { box = new Sheet("box", W, Y0 + H * R.length + 40, 5, { r: 18 }); ptr = new Sheet("ptr", 16, 24, 16); drawPointer(ptr); at = typing(WORDS, 1.1, .05, 7); R.forEach((_, i) => rows.push(new Sheet("r" + i, W, H, 5))); },
    draw(t) {
      const s = box.begin(P.card), wiped = t > CLEAR + .1, mark = t < CLEAR ? 0 : outs(t, CLEAR - .25, CLEAR) * (wiped ? 0 : 1), any = t >= at[0] && !wiped, go = click(t, ENTER);
      s.rect(20, 24, W - 158, 54, P.white, 11, .05); s.frame(20, 24, W - 158, 54, mix(P.line2, P.text2, .75), 11, 1, 1.5); s.icon("search", 34, 41, 20, P.text2);
      if (!any) s.text("What are we looking for?", 66, 58.5, { size: 21, color: P.faint, a: wiped ? outs(t, CLEAR + .1, CLEAR + .4) : 1 });
      else { s.font(21, 500); if (t > CLEAR - .3) s.rect(60, 38, (s.wide(WORDS) + 4) * outs(t, CLEAR - .3, CLEAR), 27, P.lime, 4, .3); if (t < 3) typed(s, WORDS, at, t, 62, 58.5, { size: 21 }); else s.text(WORDS, 62, 58.5, { size: 21 }); }
      const last = Math.max(-9, ...at.filter(x => x <= t)); caret(s, (any || wiped ? caretX(t) : 62) + 1, 38, 26, t, t > 5 ? CLEAR + .1 : last, P.lime, t > 3.1 && t < 5.4 ? 0 : 1);
      button(s, W - 126, 24, 106, 54, "Search", { bg: mix(P.lamp, "#ffffff", go * .4), color: P.ink, press: go * 2, size: 18, r: 11 });
      s.hline(0, Y0 - 1, W, P.line2);
      R.forEach(([n, l, z], i) => {
        const c = rows[i].begin(P.card), got = i === 0 ? inout(t, GET, GET + .25) : 0;
        c.text(n, 24, 30, { size: 18.5, weight: 600, track: -.15, max: 330 }); c.text(l, 24, 51, { size: 14.5, color: P.text2 }); c.text(z, W - 74 - 96 * got, 39, { size: 16.5, weight: 500, align: "r", a: 1 - got });
        c.icon("download", W - 46, 21, 23, mix(P.text2, P.lime, i === 0 ? inout(t, 4.2, 4.4) : 0), 1 - got);
        if (got > 0) c.text(`Downloading · ${Math.max(1, Math.round((t - GET) * 5))}%`, W - 24, 39, { size: 16.5, weight: 600, align: "r", color: P.lime, a: got });
        c.hline(0, H - 1, W, P.line);
      });
    },
    place(t) {
      const L = [{ sheet: box, o: [0, 0, 0], floor: 1 }], [px, py] = hand([[3.4, 500, 330], [4.45, W - 34, Y0 + 36], [5.4, W - 26, Y0 + 44]], t);
      rows.forEach((s, i) => { const T0 = ENTER + .22 + [0, .16, .5, .62, .9][i], u = spring(t - T0, 1.35, .82), o = t > 5 ? inout(t, CLEAR + .05 + i * .03, CLEAR + .35 + i * .03) : 0; if (t > T0 && o < 1) L.push({ sheet: s, o: [0, Y0 + i * H + 120 * (1 - u), .6 + 70 * (1 - u)], tilt: -38 * (1 - u), a: smooth(seg(t, T0, T0 + .3)) * (1 - o), k: [1.3, 0, .4 * (1 - u), 1] }); });
      L.push({ sheet: ptr, scale: 1.5, o: [px, py, 12 - 5 * click(t, GET)], a: inout(t, 3.5, 3.8) * (1 - inout(t, 5.2, 5.5)), k: [.4, 0, .5, 1] });
      return L;
    },
    cam: path([[0, 176, 74, 0, 316, 29, 25, 2.8, 32], [1.0, 170, 72, 0, 288, 26, 23, 2.4, 32], [1.8, 210, 80, 0, 330, 14, 24, 1.2, 34], [2.7, 300, 92, 0, 420, -16, 26, -1.6, 38], [3.5, 300, 196, 0, 440, -22, 32, -2.2, 38], [4.3, 404, 162, 0, 318, -30, 24, -3.0, 32], [5.2, 410, 150, 0, 300, -26, 22, -2.6, 32], [6.1, 200, 84, 0, 350, 22, 28, 2.0, 34]], { ring: D, log: [3], sm: .17 }),
    focus: path([[0, 130, 54, 0], [1.1, 90, 54, 0], [2.5, 270, 54, 0], [3.0, 280, 60, 0], [3.7, 220, 150, 0], [4.3, 440, 140, 0], [5.3, 440, 140, 0], [6.0, 130, 54, 0]], { ring: D, sm: .08 }),
    ap: 23, flat: [.55, .3], exposure: 3.2, glass: 1.5,
  });
}
