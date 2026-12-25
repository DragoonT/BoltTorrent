// fold
// A line of the page, written by rows.py: change it there.
rowFilm({ title: "A server with a VPN of its own: two containers slide together into one", dur: 24, from: 0, calm: 2, draw(g, t) { const R = o => prow(g, t, o);
  const GO = 9, BACK = 20.5, k = spring(t - GO, 1.35, .82) - spring(t - BACK, 1.7, .95), q = clamp(k), y = PHONE ? RC + 9 : RC, H = PHONE ? 14 : 29, w = PHONE ? 23 : 66, sep = lerp(RB - 2 * w, -w, k), x1 = RBX + lerp(0, (RB - w) / 2, k), x2 = x1 + w + sep, r = PHONE ? 3.5 : 7, s = PHONE ? 8 : 15;
  R({ n: "A server with a VPN of its own", nS: "A server with its VPN", sub: "One file, no second container", sign: [[0, "server", C.t2], [GO + .2, "server", C.acc], [BACK, "server", C.t2]], right: [["2 containers"], [GO + .1, "1 container"], [BACK, "2 containers"]], rc: s => s[0] === "1" ? C.text : C.t2 });
  if (sep > 1) { const m = Math.max(1, Math.floor(sep / (PHONE ? 3 : 5))); for (let i = 0; i < m; i++) rr(g, x1 + w + sep * (i + .5) / m - .9, y - .9, 1.8, 1.8, .9, C.t3); }
  const box = (x, c, l) => { rr(g, x, y - H / 2, w, H, r, c, { line: l, lw: 1.2 }); }; box(x1, C.track, C.line2); icon(g, "shield-check", x1 + w / 2 - (PHONE ? 5.5 : 14) * q * (PHONE ? 1 : 1), y, s, mix(C.t2, C.acc, q)); if (q < .999) { clip(g, x2, y - H / 2 - 1, w + 1, H + 2, r, () => {}); }
  g.save(); g.globalAlpha *= 1; if (q < .97) box(x2, mix(C.track, C.track, q), C.line2); g.restore(); if (q >= .97) box(x1, C.track, C.acc); if (q >= .5) icon(g, "shield-check", x1 + w / 2 - (PHONE ? 5.5 : 14) * q, y, s, mix(C.t2, C.acc, q)); icon(g, "arrow-up-down", x2 + w / 2 + (PHONE ? 5.5 : 14) * q, y, s, mix(C.t2, C.text, q), { lw: 2.2 });
} });
