"""Writes r-NAME.js, the lines of the page that open: one small thing each, in a round of 24 s, every line at its own time.  py -3.12 tools/release-art/2.8.2/rows.py"""
from pathlib import Path
HERE = Path(__file__).resolve().parent
R = {
"menus": ("A menu nearly everywhere: the list opens beside its line, and the way into it may cross the other lines", '''
  const GO = 6, BACK = 20, y = PHONE ? RC + 8.8 : RC, z = PHONE ? .5 : 1, w = PHONE ? 22 : 70, h = PHONE ? 13 : 27, x = RBX, n = 3, st = h / n, open = spring(t - GO - .5, 1.7, .8) * (1 - io(t, BACK, BACK + .3)), way = smooth(seg(t, GO + 1.3, GO + 2.1)) * (1 - io(t, BACK - .5, BACK - .1)), lit = io(t, GO, GO + .2) * (1 - io(t, BACK, BACK + .3));
  R({ n: "A menu nearly everywhere", nS: "A menu nearly everywhere", sub: "The right button, and what can be copied is there", subS: "Press the right button", sign: [[0, "list", C.t2], [GO, "list", C.acc], [BACK, "list", C.t2]], right: [["a tile"], [4, "a filter"], [GO + 2, "a day"], [GO + 5, "an award"], [GO + 8, "a setting"], [GO + 11, "a torrent"], [22, "a tile"]], rc: () => C.text });
  rr(g, x, y - h / 2, w, h, 5 * z, C.track); for (let i = 0; i < n; i++) { const yy = y - h / 2 + st * (i + .5); if (i === 0 && lit > .01) { g.save(); g.globalAlpha *= lit; rr(g, x + 2 * z, yy - st / 2 + 1.4 * z, w - 4 * z, st - 1.6 * z, 3 * z, NIGHT ? "#4a4b52" : "#ffffff"); g.restore(); } rr(g, x + 8 * z, yy - 1.4 * z, w * [.44, .3, .52][i], 2.8 * z, 1.4 * z, i || lit < .5 ? C.t2 : C.text); }
  const X = x + w + 4 * z, w2 = (w + 6 * z) * clamp(open, 0, 1.03); if (open > .02) clip(g, X, y - h / 2 - 1, w2, h + 2, 5 * z, () => { g.fillStyle = C.track; g.fillRect(X, y - h / 2, w2, h); for (let i = 0; i < n; i++) { const yy = y - h / 2 + st * (i + .5), on = i === 2 ? io(t, GO + 1.95, GO + 2.15) * (1 - io(t, BACK - .5, BACK - .3)) : 0; if (on > 0) { g.save(); g.globalAlpha *= on; rr(g, X + 2 * z, yy - st / 2 + .4 * z, w + 2 * z, st - 1.8 * z, 3 * z, C.acc); g.restore(); } rr(g, X + 8 * z, yy - 1.4 * z, w * [.6, .4, .55][i], 2.8 * z, 1.4 * z, mix(C.t2, C.onacc, on)); } });
  const px = lerp(x + w * .72, X + w * .82, way), py = lerp(y - st, y + st, way), a = io(t, GO - .5, GO - .2) * (1 - io(t, BACK - .1, BACK + .2)); if (a > .01) { g.save(); g.globalAlpha *= a; g.beginPath(); g.arc(px, py, 3.6 * z, 0, TAU); g.fillStyle = C.text; g.fill(); g.lineWidth = 1.6 * z; g.strokeStyle = C.page; g.stroke(); g.restore(); }'''),
"classic": ("Columns to drag in Classic: the first column is pulled wider until the name in it is whole, and the others make room", '''
  const GO = 8, BACK = 20.5, k = spring(t - GO, 1.3, .84) - spring(t - BACK, 1.7, .95), y = PHONE ? RC + 9.4 : RC, H = PHONE ? 13 : 27, gap = PHONE ? 2 : 4, a = lerp(RB * .3, RB * .62, k), rest = RB - a - gap, n = 3, th = PHONE ? 2 : 3.4, st = H / n;
  R({ n: "Columns to drag in Classic", nS: "Columns to drag", sub: "As wide as the longest name", sign: [[0, "columns-3", C.t2], [GO, "columns-3", C.acc], [BACK, "columns-3", C.t2]], right: [["85.203…"], [GO + .35, PHONE ? "whole name" : "the whole name"], [BACK, "85.203…"]], rc: s => s[0] === "8" ? C.t2 : C.text });
  clip(g, RBX, y - H / 2, a, H, 2, () => { for (let i = 0; i < n; i++) rr(g, RBX, y - H / 2 + st * (i + .5) - th / 2, RB * [.6, .44, .54][i], th, th / 2, C.fill); });
  // the others: the last one goes when there is no room for it
  const W3 = [.4, .33, .27]; let x = RBX + a + gap; const full = (RB * .7 - gap); W3.forEach((f, j) => { const w = full * f - gap, vis = clamp((RBX + RB + .5 - x - w) / (PHONE ? 1.2 : 6) + 1); if (x + w <= RBX + RB + 1 || vis > 0) { g.save(); g.globalAlpha *= vis; for (let i = 0; i < n; i++) rr(g, x, y - H / 2 + st * (i + .5) - th / 2, w * [.9, .6, .75][(i + j) % 3], th, th / 2, C.t3); g.restore(); } x += w + gap; });
  const held = io(t, GO - .3, GO - .1) * (1 - io(t, GO + 1, GO + 1.4)) + io(t, BACK - .3, BACK - .1) * (1 - io(t, BACK + .8, BACK + 1.1)); rr(g, RBX + a + gap / 2 - .9 - .4 * held, y - H / 2 - 1, 1.8 + .8 * held, H + 2, 1, mix(C.track, C.acc, held));'''),
"server": ("A server with a VPN of its own: two containers slide together into one", '''
  const GO = 9, BACK = 20.5, k = spring(t - GO, 1.35, .82) - spring(t - BACK, 1.7, .95), q = clamp(k), y = PHONE ? RC + 9 : RC, H = PHONE ? 14 : 29, w = PHONE ? 23 : 66, sep = lerp(RB - 2 * w, -w, k), x1 = RBX + lerp(0, (RB - w) / 2, k), x2 = x1 + w + sep, r = PHONE ? 3.5 : 7, s = PHONE ? 8 : 15;
  R({ n: "A server with a VPN of its own", nS: "A server with its VPN", sub: "One file, no second container", sign: [[0, "server", C.t2], [GO + .2, "server", C.acc], [BACK, "server", C.t2]], right: [["2 containers"], [GO + .1, "1 container"], [BACK, "2 containers"]], rc: s => s[0] === "1" ? C.text : C.t2 });
  if (sep > 1) { const m = Math.max(1, Math.floor(sep / (PHONE ? 3 : 5))); for (let i = 0; i < m; i++) rr(g, x1 + w + sep * (i + .5) / m - .9, y - .9, 1.8, 1.8, .9, C.t3); }
  const box = (x, c, l) => { rr(g, x, y - H / 2, w, H, r, c, { line: l, lw: 1.2 }); }; box(x1, C.track, C.line2); icon(g, "shield-check", x1 + w / 2 - (PHONE ? 5.5 : 14) * q * (PHONE ? 1 : 1), y, s, mix(C.t2, C.acc, q)); if (q < .999) { clip(g, x2, y - H / 2 - 1, w + 1, H + 2, r, () => {}); }
  g.save(); g.globalAlpha *= 1; if (q < .97) box(x2, mix(C.track, C.track, q), C.line2); g.restore(); if (q >= .97) box(x1, C.track, C.acc); if (q >= .5) icon(g, "shield-check", x1 + w / 2 - (PHONE ? 5.5 : 14) * q, y, s, mix(C.t2, C.acc, q)); icon(g, "arrow-up-down", x2 + w / 2 + (PHONE ? 5.5 : 14) * q, y, s, mix(C.t2, C.text, q), { lw: 2.2 });'''),
}
for n, (title, body) in R.items():
    (HERE / f"r-{n}.js").write_text(f'''// fold
// A line of the page, written by rows.py: change it there.
rowFilm({{ title: "{title}", dur: 24, from: 0, calm: 2, draw(g, t) {{ const R = o => prow(g, t, o);{body}
}} }});
''', "utf-8", newline="\n")
