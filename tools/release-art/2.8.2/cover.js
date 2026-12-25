// story
// The cover, "BoltTorrent 2.8.2: every torrent has a face". A torrent comes in from the left as it was in the old list, a sign and nothing else. It stops, the sign goes on by its own weight into the corner,
// and behind it stands the picture of what is in it. Further along the line it is whole and gives back; one waits, one rests.
// Beats: one torrent every 1.5 s (B); it stops at .30, the sign is in its corner at .62, a push goes down the line; still until the next. 8 torrents, 12 s, no seam.
{
  const B = 1.5, N = 8, D = B * N, H = 500, S = 170, P = 230, X = 60, Y = 262, R = 53, K = S / 32;
  const KINDS = [["film"], ["disc"], ["music", "clock"], ["code"], ["book-open"], ["archive"], ["image", "circle-pause"], ["file-text"]];
  const step = q => spring(q, 1.55, .86), ring = q => q <= 0 ? 0 : Math.exp(-7 * q) * Math.sin(17 * q);
  film({ title: "BoltTorrent 2.8.2: every torrent has a face. Dark tiles move along on lemon. Each comes in with nothing but the sign of its state; it stops, the sign slides on into the corner, and the picture of what is in the torrent stands there: a film, a disc, music, a book.", w: FW, h: H, dur: D, calm: 1.3, tol: .3, rest: true, mtol: .5, draw(g, t) { ground(g, H, () => {
    brandName(g, 60, 47, 262, INK, INK); txt(g, "2.8.2", FW - 60, 81, 47, INK, { w: 600, al: "right", track: -.02 });
    txt(g, "Every torrent has a face", 53, 208, 113, INK, { w: 600, track: -.034 });
    const n = Math.floor(t / B + 1e-6);
    for (let j = n - 7; j <= n; j++) {
      const T = j * B, q = t - T; let x = X - P; for (let m = j; m <= n; m++) x += P * step(t - m * B); if (x > FW + 40) continue;
      const [kind, stands] = KINDS[((j % N) + N) % N], place = n - j, push = 7 * ring(t - n * B - .16 - place * .035) * (place ? 1 : 0), go = spring(q - .2, 1.5, .74), up = spring(q - .27, 1.9, .72), on = stands ? 0 : 1;
      g.save(); g.translate(x + push, Y);
      // the shadow is flat, as everything here
      rr(g, 6, 11, S, S, R, "#b5c10f"); rr(g, 0, 0, S, S, R, "#1f2023");
      if (up > .01) clip(g, 0, 0, S, S, R, () => turned(g, S / 2, S / 2, 0, lerp(.3, 1, up), lerp(.3, 1, up), () => icon(g, kind, 0, 0, 92, on ? LEMON : "#c3c4c9", { a: clamp(up * 2) })));
      // the sign: in the middle first, in its corner when the tile has stopped. Out of its middle opens the ring it lies on, and inside the ring it is of ink
      const cx = lerp(S / 2, 29 * K - 3, go), cy = lerp(S / 2, 29 * K - 3, go), z = lerp(1.08, 1, go), W0 = 82 * z, open = 50 * smooth(seg(q, .3, .52)), l = c => stands ? [[T, stands, c]] : [[T, DOWN, c], [T + 3 * B + .42, UPL, c]];
      if (open < 49) sign(g, l(LEMON), t, cx, cy, W0);
      if (open > .5) clip(g, cx - open, cy - open, 2 * open, 2 * open, open, () => { g.fillStyle = LEMON; g.fillRect(cx - open, cy - open, 2 * open, 2 * open); sign(g, l(INK), t, cx, cy, W0); });
      g.restore();
    }
  }); } });
}
