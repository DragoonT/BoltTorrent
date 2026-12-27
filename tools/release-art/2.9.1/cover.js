// story
// The cover, "BoltTorrent 2.9.1: out of your way". The words are the page you read. With 2.9.0 the whole main window came over them; with 2.9.1 it closes up to the one small window it had to show, and the words are free again.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 2.9.1: the page and the small window beside its words, the still of the cover                      until 1.75
//  1.75 Download: the window folds into the button, and the button is gone (2.4): only the page              still
//  3.75 the corner turns back to 2.9.0, the main window comes up over the page and its words (4.3)           still
//  5.75 2.9.1: it closes from the left, off the words, and is the small window (6.4)                         still until 9.0
{
  const D = 9, H = 480, OK = 1.75, BACK = 3.75, NEW = 5.75, BX = 60, BY = 118, BW = 1320, BH = 322, S = { l: 928, r: 1340, y: 146, b: 414 }, M = { l: 84, r: 1356, y: 140, b: 456 }, Z = 2.2, B = "#fbfaf6", BTN = { l: S.r - 24 - 220, r: S.r - 24, y: S.b - 84, b: S.b - 22 };
  const mainOn = t => t >= BACK && t < NEW + 1.4, W1 = (M.r - M.l) / Z;
  const LIST = [{ n: "Caminandes 4K", kind: "MKV", size: "3.2 GB", tags: ["Video"], down: 1, num: "64%", goal: "37 s left", f: .642, now: "↓ 31.2 MB/s" }, { n: "Sintel 4K", kind: "MKV", size: "4.4 GB", tags: ["Video"], num: "0.7×", goal: "limit 2×", f: .353, now: "↑ 817 KB/s" }];
  film({ title: "BoltTorrent 2.9.1: out of your way. The words stand on a web page. In 2.9.0 the whole window of BoltTorrent came up over them. In 2.9.1 it closes up to one small window beside them, and that one goes too.", w: FW, h: H, dur: D, calm: .8, tol: .3, mtol: .5, rest: true, draw(g, t) { ground(g, H, () => {
    brandName(g, 60, 42, 262, INK, INK); odo(g, [["2.9.1"], [BACK - .1, "2.9.0"], [NEW, "2.9.1"]], t, FW - 60, 76, 47, INK, { al: "right", track: -.02, d: .34 });
    // the page
    g.save(); g.shadowColor = "rgba(40,43,0,.26)"; g.shadowBlur = 20; g.shadowOffsetY = 8; rr(g, BX, BY, BW, BH, 26, B); g.restore(); clip(g, BX, BY, BW, BH, 26, () => { g.fillStyle = "#e6e4db"; g.fillRect(BX, BY, BW, 62); icon(g, "chevron-left", 98, BY + 31, 32, "#5d5b54", { lw: 2.1 }); icon(g, "chevron-right", 142, BY + 31, 32, "#b3b0a5", { lw: 2.1 }); icon(g, "refresh-cw", 188, BY + 31, 27, "#5d5b54", { lw: 2.1 }); rr(g, 220, BY + 11, 900, 40, 20, B); say(g, "birdsong.example", 242, BY + 40, 26, "#4b4a45"); });
    txt(g, "Out of your way", 97, 350, 114, INK, { w: 600, track: -.035 });
    // one window with four edges: the small one, the main one, the small one
    const fold = t >= OK && t < BACK, e = q => { if (q < OK) return S; if (q < BACK) { const k = d => spring(q - OK - .09 - d, 2.5, .95); return { l: lerp(S.l, BTN.l + 3, k(.03)), r: lerp(S.r, BTN.r - 3, k(0)), y: lerp(S.y, BTN.y + 3, k(.02)), b: lerp(S.b, BTN.b - 3, k(0)) }; } if (q < NEW) { const k = spring(q - BACK, 1.75, .86), d = 420 * (1 - k); return { l: M.l, r: M.r, y: M.y + d, b: M.b + d }; } const k = (d, f = 1.7, z = .82) => spring(q - NEW - .04 - d, f, z); return { l: lerp(M.l, S.l, k(.02)), r: lerp(M.r, S.r, k(.05)), y: lerp(M.y, S.y, k(.03)), b: lerp(M.b, S.b, k(.08)) }; };
    const gone = t < OK || t >= BACK ? 1 : 1 - into(t, OK + .44, OK + .62); if (gone > .01) { const E = e(t), w = E.r - E.l, h = E.b - E.y, big = t >= BACK && t < NEW + .5;
      const at_ = i => t < OK ? 1 : t < BACK ? 1 - into(t, OK + .01 + (2 - i) * .012, OK + .12 + (2 - i) * .012) : t < NEW ? 0 : out(t, NEW + .22 + i * .06, NEW + .54 + i * .06), line_ = (i, y0, hh, fn) => { const q = at_(i); if (q > .004) clip(g, E.l, E.y + y0, w, hh, 0, () => { g.save(); g.translate(E.r - (S.r - S.l), E.y + (t < BACK && t >= OK ? -hh : hh) * (1 - q)); fn(S.r - S.l); g.restore(); }); };
      turned(g, (BTN.l + BTN.r) / 2, (BTN.y + BTN.b) / 2, 0, gone, gone, () => { g.translate(-(BTN.l + BTN.r) / 2, -(BTN.y + BTN.b) / 2);
        g.save(); g.shadowColor = "rgba(20,22,0,.46)"; g.shadowBlur = 30; g.shadowOffsetY = 14; rr(g, E.l, E.y, w, h, Math.min(26, h / 2), C.win); g.restore();
        const pad = fold ? 3 : 0; clip(g, E.l - pad, E.y - pad, w + 2 * pad, h + 2 * pad, 26 + pad, () => {
          if (t >= BACK && t < NEW + .7) { const a = t < NEW ? 0 : into(t, NEW, NEW + .3); if (a < 1) { g.save(); g.translate(E.l, E.y); brandName(g, 28, 19 - 60 * a, 206); g.save(); g.translate(0, 68 + 300 * a); g.scale(Z, Z); LIST.forEach((o, i) => { g.save(); g.translate(0, i * TRH); tableRow(g, W1, { t, plan: tablePlan(g, W1, LIST), ...o }); g.restore(); }); g.restore(); g.restore(); } }
          const bk = t < OK ? 1 : t < BACK ? at_(0) : 1; if (bk > .004) clip(g, E.l, E.y + 8, w, 62, 0, () => { const Y = E.y + 38 - 62 * (1 - bk); icon(g, "minus", E.r - 138, Y, 30, C.t2, { lw: 1.9 }); icon(g, "square", E.r - 88, Y, 24, C.t2, { lw: 1.9 }); icon(g, "close", E.r - 38, Y, 31, C.t2, { lw: 1.9 }); });
          line_(0, 12, 56, () => { rr(g, 24, 18, 40, 40, 10, LEMON); g.save(); g.translate(44, 26); g.scale(23, 23); g.fillStyle = INK; g.fill(BRAND.sign); g.restore(); });
          line_(1, 72, 92, () => { txt(g, "Forest birds", 23, 114, 44, C.text, { w: 600 }); say(g, "186 files, 2.6 GB", 24, 150, 29, C.t2, { w: 400 }); });
          line_(2, h - 86, 66, () => { rr(g, 24, h - 84, 130, 62, 16, C.ghost); say(g, "Cancel", 89, h - 43, 30, C.text, { w: 600, al: "center" }); });
          const q = t < BACK ? 1 : t < NEW ? 0 : spring(t - NEW - .3, 2, .78), p = presses([OK], t); if (q > .01) turned(g, fold ? (BTN.l + BTN.r) / 2 : E.r - 134, fold ? (BTN.y + BTN.b) / 2 : E.b - 53, 0, q * (1 - .07 * p), q * (1 - .07 * p), () => { rr(g, -110, -31, 220, 62, lerp(16, 26, t >= OK && t < BACK ? out(t, OK, OK + .4) : 0), LEMON); icon(g, "inbox", -78, 0, 32, C.ink, { lw: 2.1 }); say(g, "Download", -53, 10.5, 30, C.ink, { w: 600 }); });
        });
      }); }
  }); } });
}
