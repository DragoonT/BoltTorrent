// story
// The cover, "BoltTorrent 2.9.2: a limit is a limit". Seventeen streams push from the left against one line: 17 MB in a second is what came at a limit of 1 MB/s in 2.9.1. There they shoot over it, over the words and out of the
// picture. In 2.9.2 they stand at it, flush, and one of the seventeen goes on: it is the line under the last words. The words are lemon where a stream lies behind them, ink on the lemon.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 2.9.2: they stand at the line, one goes through; the still of the cover                             until 2.0
//  2.00 the corner turns back to 2.9.1, the streams let go to the left, the line stands alone (2.6)
//  3.00 they come again, ragged, and shoot over the line and the words (3.0 … 3.9)                          still until 4.75
//  4.75 2.9.2: they draw back behind the line (5.4), gather, and run at it; it gives a little and stands (6.0), one goes through (6.0 … 6.7)     still until 9.0
{
  const D = 9, H = 480, N = 17, TOP = 124, P_ = (H - TOP) / N, LX_ = 606, LW_ = 18, ONE = 14, OLD = 2, RUN = 3, NEW = 4.75, HIT = 5.95, S = 200, BASE = 362;
  const r1 = i => hash(i * 3.7 + 1), r2 = i => hash(i * 5.3 + 9), jolt = t => t < HIT ? 0 : 20 * Math.exp(-9 * (t - HIT)) * Math.sin(25 * (t - HIT));
  // where stream i ends
  const end = (i, t) => {
    const wall = LX_ + LW_ - 4, far = FW + 60, away = -30 - 200 * r1(i), one = i === ONE;
    if (t < OLD) return one ? far : wall;
    if (t < RUN) return lerp(one ? far : wall, away, into(t, OLD + .02 + .16 * r2(i), OLD + .46 + .2 * r2(i)));
    if (t < NEW) return lerp(away, 1440 + 40, out(t, RUN + .22 * r1(i), RUN + .62 + .5 * r2(i))) + 30 * io(t, RUN + .6, RUN + 1.2);
    const back = 120 + 240 * r1(i), a = HIT - .02 + .13 * r2(i), hit = one ? HIT : a;
    if (t < hit) return lerp(lerp(far, back, io(t, NEW + .02 + .12 * r2(i), NEW + .6 + .14 * r2(i))), wall, into(t, hit - .42, hit));
    return one ? lerp(wall, far, io(t, HIT + .02, HIT + .72)) : wall - 26 * Math.exp(-10 * (t - hit)) * Math.abs(Math.sin(17 * (t - hit)));
  };
  const words = (g, c) => { txt(g, "A limit", 58, BASE, S, c, { w: 600, track: -.035 }); txt(g, "is a limit", 648, BASE, S, c, { w: 600, track: -.035 }); };
  film({ title: "BoltTorrent 2.9.2: a limit is a limit. Seventeen dark streams run against one line. In 2.9.1 they shoot over it and over the words. In 2.9.2 they stand at the line, and only one of them goes on.", w: FW, h: H, dur: D, calm: .8, tol: .3, mtol: .5, rest: true, draw(g, t) { ground(g, H, () => {
    words(g, INK); const push = jolt(t), under = t > RUN - .1 && t < NEW + .62, line_ = () => { g.fillStyle = "#ffffff"; g.fillRect(LX_ + push, TOP - 14, LW_, ONE * P_ + 14); g.fillRect(LX_ + push, TOP + (ONE + 1) * P_, LW_, 80); };
    if (under) line_();
    const each = fn => { for (let i = 0; i < N; i++) { const e = end(i, t) + (t >= HIT && i !== ONE ? push : 0); if (e >= 1) fn(TOP + i * P_, e + 40); } };
    // at rest the sixteen are one block with one edge: no seams in it and none in the letters
    const all = t < OLD || t > HIT + .75 ? LX_ + LW_ - 4 : t > RUN + 1.25 && t < NEW ? FW + 40 : 0; if (all) { g.fillStyle = INK; g.fillRect(-40, TOP - 1, all + 40, H - TOP + 9); if (all < FW) g.fillRect(all - 9, TOP + ONE * P_ - 1, FW, P_ + 2); clip(g, -40, TOP - 1, all + 40, H - TOP + 9, 0, () => words(g, LEMON)); } else {
    each((y, w) => rr(g, -40, y - 1, w, P_ + 2, P_ / 2 + 1, INK)); each((y, w) => { if (y + P_ > BASE - S * .8 && y < BASE + 6) clip(g, -40, y - 1, w, P_ + 2, P_ / 2 + 1, () => words(g, LEMON)); }); }
    // 2.9.1: they go over the line; 2.9.2: they stand behind it, and it has room for one
    if (!under) line_();
    brandName(g, 60, 42, 262, INK, INK); odo(g, [["2.9.2"], [OLD, "2.9.1"], [NEW, "2.9.2"]], t, FW - 60, 76, 47, INK, { al: "right", track: -.02, d: .34 });
  }); } });
}
