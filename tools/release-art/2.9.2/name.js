// story
// The bolt is the T of our name. In the list of somebody else's program one peer says "rqbit 9.1.0". Its row is opened, the bolt comes down on it and knocks the old name to both sides, and out of the bolt slide the letters
// of the new one. Then the bolt falls on through, and a plain T is left where it hung: a name in a list, like all the others.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 a stranger's list of seven peers, one of them is rqbit 9.1.0                                                       still
//  0.75 the row is pressed and opens, its neighbours give way, the name is large (1.3)                                     still
//  2.00 the bolt strikes (the move of this film): ink runs out from it, the old name flies apart, the new one comes out    2.75 still, 3.1 poster
//  4.50 the bolt falls on through the row, takes the ink along and leaves the T
//  5.25 pressed again: the row closes (5.8), BoltTorrent among the others                                                  still
//  7.50 the peer goes, six are left · 8.25 another one comes, with the old name: the beginning                             9.5
{
  const D = 9.5, H = 960, OPEN = .75, HIT = 2, FALL = 4.5, SHUT = 5.25, GONE = 7.5, COME = 8.25, X0 = 40, Y0 = 36, CW = 1360, CH = 888, TOP = 86, HD = 54, RH_ = 106, ME = 3, BIG = 530, XA = 84, XC = 500, XR = 1352, FS = 38, LS = 138;
  const PAPER_ = "#f7f6f0", LINE_ = "#dfddd3", GREY = "#75736a", NIGHT_ = "#141518", NEW = "BoltTorrent/2.9.2", OLD = "rqbit 9.1.0", fnt = { fam: "InterDisplay", track: -.01 };
  const jolt = (t, T, a, f = 26, z = 9) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T));
  const PEERS = [["198.51.100.23", "Otter 4.0.6", [["1.8 MB/s"], [1.6, "1.9 MB/s"], [6.3, "1.8 MB/s"]]], ["192.0.2.81", "Kestrel 5.0.3", "1.2 MB/s"], ["203.0.113.40", "Pebble 2.1.1", [["940 KB/s"], [3.4, "918 KB/s"], [8.9, "940 KB/s"]]], ["198.51.100.7", "", "861 KB/s"], ["192.0.2.154", "Otter 4.0.6", "704 KB/s"], ["203.0.113.9", "Juniper 3.6.0", [["522 KB/s"], [6.6, "530 KB/s"], [9.1, "522 KB/s"]]], ["192.0.2.33", "Kestrel 5.0.3", "310 KB/s"]];
  // how far the row is open; how much of a row it is at all
  const open = t => spring(t - OPEN - .03, 1.9, .8) * (1 - spring(t - SHUT - .03, 2, .9)), there = t => 1 - smooth(seg(t, GONE, GONE + .4)) + spring(t - COME, 2.1, .85) * (t > COME ? 1 : 0);
  const Y = Y0 + TOP + HD, mid_ = Y + (ME + .5) * RH_, hOf = t => lerp(RH_, BIG, open(t)) * there(t), rowY = (t, i) => { const h = hOf(t), k = open(t); if (i < ME) return Y + i * RH_ - (BIG - RH_) / 2 * spring(t - OPEN - .03 - .03 * (ME - 1 - i), 1.9, .8) * (1 - spring(t - SHUT - .03 - .03 * (ME - 1 - i), 2, .9)) + jolt(t, HIT, -9 / (ME - i)); return Y + ME * RH_ - (BIG - RH_) / 2 * k + h + (i - ME - 1) * RH_ + jolt(t, HIT, 9 / (i - ME)); };
  function peer(g, t, i, y) { const [a, c, s] = PEERS[i]; if (y > Y0 + CH || y < Y - RH_) return; g.fillStyle = LINE_; g.fillRect(XA, y + RH_ - 2, XR - XA, 2); say(g, a, XA, y + 66, FS, GREY, { w: 400 }); say(g, c, XC, y + 66, FS, INK); cell(g, s, t, XR, y + 66, FS, INK, { al: "right" }); }
  // ---- the name. z: how large; the T has a place of its own, as wide as the bolt while it hangs there
  const tall = LS * .727, SG = 122, fallY = t => 620 * Math.pow(seg(t, FALL, FALL + .42), 1.9);
  const restX = g => { const w = s => wide(g, s, LS, 700, fnt.fam, fnt.track), a = w("Bolt"); return X0 + CW / 2 - (a + SG + 16 + w("orrent/2.9.2")) / 2 + a + (SG + 16) / 2; }, boltX = (g, t) => lerp(X0 + CW / 2, restX(g), t < HIT ? 0 : spring(t - HIT - .04, 1.8, .85));
  // the upper edge of the ink: that of the row, and from the moment the bolt falls its own
  const edge = (t, y) => t <= FALL ? y : lerp(y, mid_ - tall / 2 + fallY(t) - 6, smooth(seg(t, FALL, FALL + .16)));
  function word(g, t, ink) {
    const k = open(t), z = lerp(FS / LS, 1, k), a = wide(g, "Bolt", LS, 700, fnt.fam, fnt.track), T_ = wide(g, "T", LS, 700, fnt.fam, fnt.track), b = wide(g, "orrent/2.9.2", LS, 700, fnt.fam, fnt.track), gap = (SG + 16 - T_) * (1 - spring(t - FALL - .1, 2, .8)), W_ = a + T_ + gap + b, x = lerp(XC, X0 + CW / 2 - W_ / 2, k), y = lerp(66 - RH_ / 2, tall / 2, k), out_ = spring(t - HIT - .15, 1.7, .84), tx = a + (T_ + gap) / 2, bx = (boltX(g, t) - x) / z;
    g.save(); g.translate(x, mid_ + y); g.scale(z, z);
    if (out_ < .999 && t < 4) { clip(g, -200, -400, 200 + bx, 800, 0, () => txt(g, "Bolt", lerp(bx, 0, out_), 0, LS, ink, { w: 700, ...fnt })); clip(g, bx, -400, 1700, 800, 0, () => txt(g, "orrent/2.9.2", lerp(bx - b, a + T_ + gap, out_), 0, LS, ink, { w: 700, ...fnt })); }
    else { txt(g, "Bolt", 0, 0, LS, ink, { w: 700, ...fnt }); txt(g, "orrent/2.9.2", a + T_ + gap, 0, LS, ink, { w: 700, ...fnt }); }
    if (t > FALL) { const f = fallY(t); clip(g, a - 30, -tall - 40, T_ + gap + 60, Math.max(0, f - 6 + 40), 0, () => txt(g, "T", tx - T_ / 2, 0, LS, ink, { w: 700, ...fnt })); }
    g.restore(); return [x + tx * z, mid_ + y - tall * z];
  }
  function old(g, t) { const k = t > COME ? 0 : open(t), z = lerp(FS / LS, 1, k), w = wide(g, OLD, LS, 700, fnt.fam, fnt.track), w1 = wide(g, "rqbit ", LS, 700, fnt.fam, fnt.track), q = Math.max(0, t < 5 ? t - HIT : 0), fly = 2100 * q + 900 * q * q, x = lerp(XC, X0 + CW / 2 - w / 2, k), y = mid_ + lerp(66 - RH_ / 2, tall / 2, k); if (fly > 1300) return;
    g.save(); g.translate(x, y); g.scale(z, z); turned(g, -fly, 0, -.5 * q, 1, 1, () => txt(g, "rqbit", 0, 0, LS, t > HIT && t < 5 ? "#fff" : INK, { w: 700, ...fnt })); turned(g, w1 + fly, 0, .5 * q, 1, 1, () => txt(g, "9.1.0", 0, 0, LS, t > HIT && t < 5 ? "#fff" : INK, { w: 700, ...fnt })); g.restore(); }
  const bolt = (g, x, y, s) => { g.save(); g.translate(x, y); g.scale(s, s); g.translate(0, .13); g.fillStyle = LEMON; g.fill(BRAND.sign); g.restore(); };
  film({ title: "The list of peers in somebody else's program. One peer calls itself rqbit 9.1.0. A lemon bolt comes down on its row, knocks the old name apart and becomes the T of a new one: BoltTorrent/2.9.2. The bolt falls on, a plain T stays, and the row closes among the others.",
    w: FW, h: H, dur: D, calm: 3.1, rest: true, tol: .3, mtol: .4, draw(g, t) { ground(g, H, () => {
      shade(g, X0, Y0, CW, CH, 26, "40,43,0", .4, 12, 5, 2.4); rr(g, X0, Y0, CW, CH, 26, PAPER_);
      clip(g, X0, Y0, CW, CH, 26, () => {
        const top = rowY(t, ME - 1) + RH_, h = hOf(t), k = open(t); [0, 1, 2].forEach(i => OWN[i](() => peer(g, t, i, rowY(t, i)))); [4, 5, 6].forEach(i => OWN[i](() => peer(g, t, i, rowY(t, i))));
        const y = mid_ - h / 2 + (there(t) < 1 ? (h - RH_) / 2 : 0); if (h > 1) clip(g, X0, y, CW, h, 0, () => { g.fillStyle = PAPER_; g.fillRect(X0, y, CW, h); const [a, , s] = PEERS[ME], aside = smooth(k * 1.6);
          g.save(); if (aside < 1) { say(g, a, XA - 460 * aside, mid_ - RH_ / 2 + 66, FS, GREY, { w: 400 }); say(g, s, XR + 300 * aside, mid_ - RH_ / 2 + 66, FS, INK, { al: "right" }); }
          if (t < HIT || t > COME - .01) old(g, t);
          // the ink runs out from the bolt to both sides, and goes down with it
          const run = t >= HIT ? CW * .56 * out(t, HIT, HIT + .3) : 0, f = t > FALL ? fallY(t) : 0; if (t >= HIT && f < 520) { const cx = X0 + CW / 2, from = edge(t, y); clip(g, cx - run - 90, Math.max(y, from), 2 * run + 180, h, 0, () => { g.fillStyle = NIGHT_; g.fillRect(X0, y, CW, h); old(g, t); word(g, t, "#ffffff"); }); }
          if (t > FALL && t < COME) { const e = edge(t, y); if (f < 520) clip(g, X0, y, CW, Math.max(0, e - y), 0, () => word(g, t, INK)); else word(g, t, INK); }
          g.fillStyle = LINE_; if (k < .5) g.fillRect(XA, y + h - 2, XR - XA, 2); g.restore(); });
        // its head lies over the rows that give way
        g.fillStyle = PAPER_; g.fillRect(X0, Y0, CW, TOP + HD); g.fillStyle = "#e9e7dd"; g.fillRect(X0, Y0, CW, TOP); say(g, "Peers", XA, Y0 + 57, 38, INK, { w: 600 }); fig(g, [["7 connected"], [GONE + .1, "6 connected"], [COME + .1, "7 connected"]], t, XA + 122, Y0 + 57, 34, GREY); icon(g, "close", XR - 12, Y0 + 43, 32, GREY, { lw: 2 }); for (const [s, x, al] of [["Address", XA, "left"], ["Client", XC, "left"], ["Down", XR, "right"]]) say(g, s, x, Y0 + TOP + 38, 28, GREY, { al }); g.fillStyle = LINE_; g.fillRect(X0, Y0 + TOP + HD - 2, CW, 2);
      });
      // the bolt: from over the picture down into the word
      if (t > HIT - .2 && t < FALL + .45) { const n = seg(t, HIT - .2, HIT), land = spring(t - HIT, 2.2, .6), ty = mid_ - tall / 2, s = lerp(330, SG, t < HIT ? 0 : land), x = boltX(g, t), y = t < HIT ? lerp(-460, mid_ - 190, n * n) : lerp(mid_ - 190, ty, land) + (t > FALL ? fallY(t) : 0) - 12 * io(t, FALL - .14, FALL) * (t < FALL ? 1 : 0); clip(g, X0, t < HIT + .6 ? -20 : mid_ - BIG / 2, CW, t < HIT + .6 ? mid_ + BIG / 2 + 20 : BIG, 0, () => bolt(g, x, y, s)); }
      ptr(g, t, [[-1, 1010, mid_ + 18], [1.7, 1130, mid_ + 180, .7, .1], [SHUT - .12, 1100, mid_ + 150, .6, -.1], [6.3, 1010, mid_ + 18, .8, .1]], { s: 2.4, press: [OPEN, SHUT] });
    }); } });
}
