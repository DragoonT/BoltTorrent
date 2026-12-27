// story
// Four links, each with something odd about it. One after another they are read as they were meant, until all four begin with the same words, and then they are four rows of the list.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 four links; what was wrong with each is amber                                                          still
//  1.00 %3F is squeezed into its question mark    1.75 the hash of the other network falls out, the link closes up
//  2.50 the http link is unrolled into the magnet link it leads to    3.25 your own trackers dock onto the one that has none
//  4.00 the four beginnings light up together, line under line                                                 5.0 poster
//  5.75 the links roll up into the pictures of their torrents, the strips close up into the list (the move of this film)   7.0 still
//  9.00 the list goes up, the next four links come from below: the beginning                                   10.25
{
  const D = 9.75, H = 960, X0 = 40, W_ = 1360, SH = 200, GAP = 20, Y0 = 50, S = 3.1, FIX = [1, 1.75, 2.5, 3.25], LIT = 4, ROLL = 5.75, OFF = 8.6, PADX = 44, FS = 41, F = { w: 500, fam: "Inter", track: -.012 }, AMB = C.amber, TY = 75, RU = TRH * S, HU = THH * S;
  const jolt = (t, T, a, f = 26, z = 9) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T)), len = (g, s) => wide(g, s, FS, F.w, F.fam, F.track), HEAD = "magnet:?xt=urn:btih:";
  const WHY = ["%3F instead of a question mark", "a hash of another network", "a link that leads to a magnet link", "no trackers of its own"], TAIL = ["0123…&dn=Forest+birds", "4567…&dn=Night+drive", "89ab…&dn=Old+town", "cdef…&dn=Red+dunes"], ODD = "&xt=urn:ed2k:ba98…", HTTP = "https://indexer.example/dl/42";
  const ROWS = [{ n: "Forest birds", kind: "FLAC", size: "1.4 GB", goal: "4 min left", now: "↓ 5.1 MB/s", num: "0%", f: .004 }, { n: "Night drive", kind: "MP3", size: "412 MB", goal: "3 min left", now: "↓ 2.2 MB/s", num: [["0%"], [8.1, "1%"]], f: .01 }, { n: "Old town", kind: "MKV", size: "1.2 GB", goal: "6 min left", now: "↓ 3.4 MB/s", num: "0%", f: .004 }, { n: "Red dunes", kind: "MKV", size: "1.9 GB", goal: "7 min left", now: "↓ 4.6 MB/s", num: "0%", f: .004 }].map(r => ({ ...r, down: 1 }));
  const roll_ = (t, i) => smooth(seg(t, ROLL + .07 * i, ROLL + .07 * i + .34)), close_ = (t, i) => spring(t - ROLL - .26 - .05 * i, 1.8, .86), draw_ = (t, i) => spring(t - ROLL - .42 - .07 * i, 1.6, .92);
  // the list is narrower here than any of the program's: the day and the total have no room, the names are short
  const plan = { w: W_ / S, pic: 38, nx: 66, name: 100, wx: 180, way: 108, day: 0, dx: 0, sum: 0, sx: 0, now: 90, ax: W_ / S - 52 - 90, apart: 0 };
  // where strip i stands and how high it is
  const from = (t, i) => 1000 * (1 - spring(t - OFF - .14 - .08 * i, 1.7, .84)), box = (t, i) => { const k = t < OFF ? close_(t, i) : 0; return [lerp(Y0 + i * (SH + GAP), TY + HU + i * RU, k) + (t >= OFF ? from(t, i) : 0), lerp(SH, RU, k), k]; };
  const put = (g, s, x, y, c) => txt(g, s, x, y, FS, c, F);
  function link(g, t, i, x, y) {
    const T = FIX[i], q = t < OFF ? t - T : -1, lit = t < OFF ? io(t, LIT + .07 * i, LIT + .07 * i + .3) : 0, hc = mix(C.text, LEMON, lit), tc = mix(C.text, C.t2, lit);
    if (i === 0) { const a = len(g, "magnet:"), b0 = len(g, "%3F"), b1 = len(g, "?"), k = smooth(seg(q, 0, .2)), n = spring(q - .16, 2.4, .75), b = q < 0 ? b0 : lerp(b0, b1, spring(q - .06, 2.2, .8)); put(g, "magnet:", x, y, hc); if (k < 1) turned(g, x + a + b / 2, y - 14, 0, 1 - k, 1 + .25 * k, () => put(g, "%3F", -b0 / 2, 14, AMB)); if (n > 0) turned(g, x + a + b / 2, y - 14, 0, n * (1 + .4 * Math.exp(-5 * Math.max(0, q - .16))), n * (1 + .4 * Math.exp(-5 * Math.max(0, q - .16))), () => put(g, "?", -b1 / 2, 14, mix(LEMON, hc, io(q, .6, .9)))); put(g, "xt=urn:btih:", x + a + b, y, hc); put(g, TAIL[0], x + a + b + len(g, "xt=urn:btih:"), y, tc); return x + a + b + len(g, "xt=urn:btih:" + TAIL[0]); }
    const h = len(g, HEAD);
    if (i === 1) { const [p, r] = ["4567…", "&dn=Night+drive"], a = len(g, p), o = len(g, ODD), w = o * (1 - spring(q - .2, 1.9, 1)); put(g, HEAD, x, y, hc); put(g, p, x + h, y, tc); if (q < .6) { const e = Math.max(0, q); turned(g, x + h + a + o / 2, y - 14 + 1500 * e * e - 90 * e, .55 * e, 1, 1, () => put(g, ODD, -o / 2, 14, AMB)); } put(g, r, x + h + a + (q < 0 ? o : w), y, tc); return x + h + a + len(g, r); }
    const whole = () => { put(g, HEAD, x, y, hc); put(g, TAIL[i], x + h, y, tc); }, w = h + len(g, TAIL[i]);
    if (i === 2) { const e = q < 0 ? 0 : (w + 30) * smooth(seg(q, 0, .5)); if (e < w + 30) clip(g, x + e, y - 60, 1400, 90, 0, () => put(g, HTTP, x, y, AMB)); if (e > 1) clip(g, x - 8, y - 60, e + 8, 90, 0, whole); if (e > 1 && e < w + 29) rr(g, x + e - 4, y - 48, 8, 66, 4, LEMON); return x + w; }
    whole(); if (q > 0) { const k = spring(q, 1.7, .72), cx = lerp(W_ + 60, w + PADX + 22, k), hit = jolt(q, .24, 7); turned(g, X0 + cx + hit, y - 15, 0, 1, 1, () => { rr(g, 0, -29, 324, 58, 29, LEMON); icon(g, "plus", 33, 0, 30, INK, { lw: 2.6 }); say(g, "your own trackers", 56, 10.5, 29, INK, { w: 600 }); }); } return x + w;
  }
  function strip(g, t, i) {
    const [y, h, k] = box(t, i), T = FIX[i], ok = t >= T + .3 && t < OFF, r = t < OFF ? roll_(t, i) : 0, x = X0 + PADX, knock = t < OFF ? jolt(t, T + (i === 3 ? .22 : .1), 5) : 0; if (y > H || y < -SH) return; const rad = 32 * (1 - clamp(k)); g.save(); g.translate(0, knock);
    if (k < .98) shade(g, X0, y, W_, h, rad, "40,43,0", .36 * (1 - clamp(k)), 10, 4, 2.2); rr(g, X0, y, W_, h + (k > .9 ? 1 : 0), rad, C.card);
    if (r < 1) clip(g, X0, y, lerp(W_, 40, r), h, rad, () => { g.save(); g.translate(-120 * r, 0); say(g, WHY[i], x, y + 66, 34, C.t2); const sx = X0 + W_ - PADX; if (i === 3) turn(g, t >= OFF ? [["waits"]] : [["waits"], [T + .3, "added"]], t, sx - 128, y + 66, 34, s => s === "added" ? LEMON : AMB, { w: 600 }); else turn(g, t >= OFF ? [["refused"]] : [["refused"], [T + .3, "added"]], t, sx - 128, y + 66, 34, s => s === "added" ? LEMON : AMB, { w: 600 });
      sign(g, t >= OFF ? [[0, i === 3 ? "clock" : "ban", AMB]] : [[0, i === 3 ? "clock" : "ban", AMB], [T + .28, "circle-check", LEMON]], t, sx - 153, y + 54, 34); link(g, t, i, x, y + 142); g.restore(); });
    if (r > .94 && t < OFF) { const p = spring(t - ROLL - .07 * i - .24, 2.3, .74), d = clamp(draw_(t, i)), my = y + h / 2 - RU / 2, tx = 15 * S; if (d > .01) clip(g, X0 + tx + 19 * S, my, (W_ - tx - 19 * S) * d, RU, 0, () => { g.save(); g.translate(X0 - 70 * (1 - d), my); g.scale(S, S); tableRow(g, W_ / S, { ...ROWS[i], t, plan, bare: 1, last: i === 3 }); g.restore(); }); turned(g, X0 + tx + 19 * S, my + RU / 2, 0, lerp(.35, 1, p) * S, lerp(.35, 1, p) * S, () => { g.translate(-19, -19); sheet(g, 38, ROWS[i]); }); }
    g.restore();
  }
  film({ title: "Four links that used to be refused or to wait: one with %3F instead of its question mark, one with a hash of another network, an http link that leads to a magnet link, and one without trackers. Each is mended in turn until all four begin alike, magnet:?xt=urn:btih:, and then they are four downloads in the list of BoltTorrent.",
    w: FW, h: H, dur: D, calm: 5, rest: true, tol: .3, mtol: .4, draw(g, t) {  ground(g, H, () => {
      const kh = t < OFF + .5 ? spring(t - ROLL - .42, 1.8, .9) : 0, up = 1000 * into(t, OFF, OFF + .42), hh = HU + 4 * RU;
      if (t < OFF) { if (close_(t, 3) > .97) shade(g, X0, TY, W_, hh, 38, "40,43,0", .4, 12, 5, 2.4); const hy = box(t, 0)[0]; if (kh > .01) { const a = HU * Math.min(1, kh); clip(g, X0, hy - a, W_, a + 60, 38, () => { g.save(); g.translate(X0, hy - a); g.fillStyle = C.card; g.fillRect(0, 0, W_, a + 60); g.scale(S, S); tableHead(g, W_ / S, { t, plan, holds: "down", by: "name" }); g.restore(); }); } const body = () => [0, 1, 2, 3].forEach(i => OWN[i](() => strip(g, t, i))); if (close_(t, 3) > .97) clip(g, X0, TY - 40, W_, hh + 40, 38, body); else body(); }
      else { if (up < 990) { g.save(); g.translate(0, -up); const go = () => { shade(g, X0, TY, W_, hh, 38, "40,43,0", .4, 12, 5, 2.4); clip(g, X0, TY, W_, hh, 38, () => { g.save(); g.translate(X0, TY); g.scale(S, S); tableHead(g, W_ / S, { t: 0, plan, holds: "down", by: "name" }); ROWS.forEach((r, i) => OWN[i](() => { g.save(); g.translate(0, THH + i * TRH); tableRow(g, W_ / S, { ...r, t: 9, plan, last: i === 3 }); g.restore(); })); g.restore(); }); }; g.carry ? g.carry(go) : go(); g.restore(); } [0, 1, 2, 3].forEach(i => OWN[i](() => strip(g, t, i))); }
    }); } });
}
