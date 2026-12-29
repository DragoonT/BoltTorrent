// story
// The cover, "BoltTorrent 2.9.3: every file in its place". Twelve files of a season and twelve places. With 2.9.2 they lie as they came: turned, in a wrong order, two on one place and none on the next. With 2.9.3 the first one
// is put right, and all the others follow it, each to the place that has its number.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 2.9.3: all twelve stand in line, the still of the cover                                         until 2.0
//  2.00 the corner turns back to 2.9.2: the files lose their places, from the last to the first (2.9)    still until 4.75
//  4.75 2.9.3: the first file rises, turns upright and lands on its place (5.2), a moment alone
//  5.25 the rest after it, one by one, each landing felt by its neighbour (6.6)                          still until 9.0
{
  const D = 9, H = 480, N = 12, OLD = 2, NEW = 4.75, REST = 5.25, X = 60, FWD = 96, P_ = (1320 - FWD) / (N - 1), FH = 166, TOP = 270, SLOT = "#cbd80f", CUT = 28, SZ = 158;
  // where each one lies with 2.9.2: in places to the side, units down, radians
  const LIE = [[2.05, 12, -.42], [.45, 8, .3], [2.3, 18, .52], [-1.5, 10, -.28], [1.35, 12, .36], [-1.9, 16, -.5], [1.75, 8, -.34], [-1.2, 18, .46], [1.95, 10, .3], [-2.55, 8, .4], [.75, 16, -.46], [-1.6, 10, -.3]];
  const T_ = i => i ? REST + .085 * (i - 1) : NEW + .06;
  // 0 in its place, 1 lying about
  const out_ = (i, t) => t < NEW ? spring(t - OLD - .05 - .035 * (N - 1 - i), 1.35, .82) : 1 - spring(t - T_(i), 1.75, .74);
  const jolt = (t, T, a) => t < T ? 0 : a * Math.exp(-11 * (t - T)) * Math.sin(27 * (t - T));
  const sheet_ = g => { const w = FWD / 2, h = FH / 2, r = 12; g.beginPath(); g.moveTo(-w + r, -h); g.lineTo(w - CUT, -h); g.lineTo(w, -h + CUT); g.lineTo(w, h - r); g.quadraticCurveTo(w, h, w - r, h); g.lineTo(-w + r, h); g.quadraticCurveTo(-w, h, -w, h - r); g.lineTo(-w, -h + r); g.quadraticCurveTo(-w, -h, -w + r, -h); g.closePath(); };
  const mid = i => X + FWD / 2 + i * P_;
  function file_(g, i, t) {
    const k = out_(i, t), [dx, dy, a] = LIE[i], q = seg(t, T_(i), T_(i) + .42), lift = t > NEW ? 8 * Math.sin(Math.PI * q) : 0;
    g.save(); g.translate(mid(i) + dx * P_ * k + (i ? jolt(t, T_(i - 1) + .27, 5) * (t > NEW ? 1 : 0) : 0), TOP + FH / 2 + dy * k - lift + (t > NEW ? jolt(t, T_(i) + .3, 7) : 0)); g.rotate(a * k);
    sheet_(g); g.strokeStyle = LEMON; g.lineWidth = 7; g.lineJoin = "round"; g.stroke(); g.fillStyle = INK; g.fill();
    // the fold of its corner
    g.beginPath(); g.moveTo(FWD / 2 - CUT, -FH / 2); g.lineTo(FWD / 2 - CUT, -FH / 2 + CUT); g.lineTo(FWD / 2, -FH / 2 + CUT); g.closePath(); g.fillStyle = "#55575e"; g.fill();
    txt(g, "E" + String(i + 1).padStart(2, "0"), 0, FH / 2 - 22, 38, LEMON, { w: 600, track: -.02, al: "center" }); g.restore();
  }
  film({ title: "BoltTorrent 2.9.3: every file in its place. Twelve files, E01 to E12, lie turned and in a wrong order. The first one is put on its place, and the others follow one after another until all of them stand in line.", w: FW, h: H, dur: D, calm: .8, tol: .3, mtol: .5, rest: true, draw(g, t) { ground(g, H, () => {
    for (let i = 0; i < N; i++) { g.save(); g.translate(mid(i), TOP + FH / 2); sheet_(g); g.fillStyle = SLOT; g.fill(); g.restore(); }
    // the earlier number lies on top, so one sees the first of them go
    for (let i = N - 1; i >= 0; i--) file_(g, i, t);
    txt(g, "every file in its place", 52, 212, SZ, INK, { w: 600, track: -.035 });
    brandName(g, 60, 42, 262, INK, INK); odo(g, [["2.9.3"], [OLD, "2.9.2"], [NEW, "2.9.3"]], t, FW - 60, 76, 47, INK, { al: "right", track: -.02, d: .34 });
  }); } });
}
