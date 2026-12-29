// story
"use strict";
// One name is corrected by hand, and the season takes it over. In every row a slab comes from the left with an empty place at its end: it covers the old beginning, picks up the number on its way, "1 2 3" is each file's own,
// and pushes the title before it to where it belongs. Six ragged names stand in columns. Undo draws the slabs back, the last row first, and every number is left where it was.
// Beats (seconds of the film; cause -> answer -> settle):
//  0.00 the window, "episode 1 - 2024-03-01 - First fire", the rest of the season below, as ragged                    still
//  0.75 the beginning of the name is chosen (1.25), and written anew (1.50 … 2.95)
//  3.00 the last figure is there: the name lights up, and one row after the other gets its slab (the move of this film)      3.9 all of them, 4.5 still, the poster
//  5.75 Rename 7 files: the window closes into the folder, the example is a file among the others; the note (6.25)      still
//  8.00 Undo: the slabs go back, from the last row to the first (8.7)
//  9.25 Rename files…: the first file opens into the example again: the beginning                                       10.5
{
  const D = 10.5, H = 960, SEL = .75, SELD = 1.25, TYPE = 1.5, KNOW = 3, REN = 5.75, UNDO = 8, OPEN = 9.25, X0 = 40, Y0 = 36, CW = 1360, CH = 888, NX = X0 + 104, XR = X0 + CW - 44, FS = 37, F = { fam: "Inter", w: 500, track: 0 }, CARD = C.card, FOOT = Y0 + 790;
  const SHOW = "Keeper of the North Spit", NEW = SHOW + " - S01E0", EPS = [[1, "2024-03-01", "First fire", ".mkv", "144 MB"], [2, "2024-03-08", "A guest from the mainland", ".mkv", "150 MB"], [3, "2024-03-15", "Fog for three days", ".mkv", "156 MB"], [3, "2024-03-15", "Fog for three days", ".ru.srt", "41.0 KB"], [4, "2024-03-22", "Somebody else's boat", ".mkv", "162 MB"], [5, "2024-03-29", "Salt and kerosene", ".mkv", "168 MB"], [6, "2024-04-05", "Letters in a bottle", ".mkv", "143 MB"]], SUB = 3;
  const w_ = (g, s, z = FS) => wide(g, s, z, F.w, F.fam, F.track), t_ = (g, s, x, y, c, z = FS, o = {}) => txt(g, s, x, y, z, c, { ...F, ...o }), jolt = (t, T, a, f = 24, z = 10) => t < T ? 0 : a * Math.exp(-z * (t - T)) * Math.sin(f * (t - T));
  // 1 the window, 0 the folder; the rows go one after the other
  const win_ = (t, i = 0) => t < OPEN - .5 ? 1 - spring(t - REN - .06 - .03 * i, 1.9, .86) : spring(t - OPEN - .06 - .03 * i, 1.9, .86);
  const rowW = i => i === 0 ? 0 : Y0 + 384 + (i - 1) * 70 - (i > SUB ? 18 : 0), rowF = i => Y0 + 120 + i * 100 - (i > SUB ? 30 : 0), hW = i => i === SUB ? 52 : 70, hF = i => i === SUB ? 70 : 100;
  // when the slab comes to row i, and when it goes back
  const T1 = i => KNOW + .12 + .085 * i, T2 = i => UNDO + .06 + .07 * (6 - i), slab = (i, t) => { const a = i ? spring(t - T1(i), 1.75, .8) : t >= KNOW ? 1 : 0; return t < UNDO ? a : a * (1 - smooth(seg(t, T2(i), T2(i) + .34))); };
  // ---- a name. e: how far the slab is; lemon lies from L to R
  function name_(g, i, x, y, t, z, dim) {
    const [n, day, title, ext] = EPS[i], q = z / FS, W1 = s => w_(g, s, z), dw = W1(String(n)), a0 = W1("episode "), F0 = W1(`episode ${n} - ${day}`), F1 = W1(NEW) + dw, e = slab(i, t), E = F1 * e, S = W1(SHOW + " - ") - 5 * q, col = dim ? C.t2 : C.text, h = 50 * q, top = y - z * .36 - h / 2;
    const R = E + 6 * q * clamp(e * 6), lit = KNOW + 1.02 + .035 * i, L0 = lerp(-12 * q, S, spring(t - lit, 2.5, .95)), L = Math.min(R, t < REN ? L0 : lerp(S, R, smooth(seg(t, REN, REN + .26)))), R_ = i ? R : -12 * q + (R + 12 * q) * out(t, KNOW, KNOW + .2), on = e > .002 && t > KNOW - .01 && R_ - L > .8 && t < UNDO;
    if (e < .999) { clip(g, x + R, y - z, 1300, z * 1.4, 0, () => { t_(g, "episode ", x, y, col, z); t_(g, ` - ${day}`, x + a0 + dw, y, col, z); }); }
    if (e > .002) { const put = c => t_(g, NEW, x + E - dw, y, c, z, { al: "right" }), white = on ? L : R; if (white > -10) clip(g, x - 14, y - z, white + 14, z * 1.4, 0, () => put(col)); if (on && !i && R_ < R - 1) clip(g, x + R_, y - z, R - R_, z * 1.4, 0, () => put(col)); if (on) { rr(g, x + L, top, R_ - L, h, 9 * q, LEMON); clip(g, x + L, top, R_ - L, h, 9 * q, () => put(C.ink)); } }
    if (t > UNDO && e > .01 && e < .99) rr(g, x + E + 1, top + 4 * q, 6 * q, h - 8 * q, 3 * q, LEMON);
    const dx = Math.max(a0, E - dw); t_(g, String(n), x + dx, y, on && L < E - dw && E - dw >= a0 - 1 && R_ > E - 2 ? C.ink : col, z); const tx = Math.max(F0, E); t_(g, ` - ${title}`, x + tx, y, col, z); t_(g, ext, x + tx + W1(` - ${title}`), y, dim ? C.t3 : C.t3, z);
  }
  // ---- the box of the example
  const KEYS = (() => { const s = NEW + "1", l = []; let T = 0; for (let i = 0; i < s.length; i++) { T += s[i] === " " ? 1.5 : i > 26 ? 1.25 : 1; l.push(T); } return l.map(v => TYPE + v / T * (KNOW - .05 - TYPE)); })();
  const typed = (g, t) => { const s = NEW + "1", F0 = w_(g, "episode 1 - 2024-03-01"); let v = F0; for (let i = 0; i < s.length; i++) { if (t < KEYS[i] - .045) break; v = lerp(v, w_(g, s.slice(0, i + 1)), io(t, KEYS[i] - .045, KEYS[i])); } return v; };
  const mark = (g, x, y, a, b, word, k, o = {}) => { if (k < .02) return; const m = (a + b) / 2; g.save(); g.globalAlpha *= clamp(k); rr(g, x + a - (o.l ?? 5), y - 40, b - a + (o.l ?? 5) + (o.r ?? 5), 54, 9, mix(C.box, C.text, .11)); t_(g, word, x + (o.at ?? m), y + 47, C.t3, 26, { al: "center" }); g.restore(); };
  function boxed(g, t, y, k, at) {
    const x = NX, F0 = w_(g, "episode 1 - 2024-03-01"), title = b => { const a = b + w_(g, " - "); mark(g, x, y, a, a + w_(g, "First fire"), "title", k, { at: a + w_(g, "First fire") / 2 }); };
    const old = (t < TYPE || t > UNDO + .3) ? 1 : 0, sel = t > SEL && t < TYPE + .06 ? clamp((t < SELD ? at[0] - 6 - x : F0), 0, F0) : 0;
    if (old) { const q = t > OPEN - .5 ? clamp(k * 1.5 - .5) : 1; mark(g, x, y, 0, w_(g, "episode 1"), "episode", k * q); mark(g, x, y, w_(g, "episode 1 - "), F0, "date", k * q); }
    if (t >= TYPE - .05 && t < KNOW) { const v = typed(g, t); title(v); if (t < TYPE + .06) rr(g, x, y - 36, v, 48, 4, mix(C.box, LEMON, .35)); else clip(g, x - 4, y - FS, v + 4, FS * 1.5, 0, () => t_(g, NEW + "1", x, y, C.text)); t_(g, " - First fire", x + v, y, C.text); t_(g, ".mkv", x + v + w_(g, " - First fire"), y, C.t3); rr(g, x + v, y - 34, 3, 44, 1.5, C.text); return; }
    if (t >= KNOW && t < UNDO) { const a = spring(t - KNOW - .02, 2.4, .8) * k, s = w_(g, SHOW + " - "), m = w_(g, SHOW + " - S01"), F1 = w_(g, NEW + "1"); mark(g, x, y, 0, w_(g, SHOW), "show", a); mark(g, x, y, s, m, "season", a, { r: 0, at: m - 58 }); mark(g, x, y, m, F1, "episode", a, { l: 0, at: m + 54 }); title(F1); }
    else if (k > .02) title(Math.max(F0, w_(g, NEW + "1") * slab(0, t)));
    if (sel) rr(g, x, y - 36, sel, 48, 4, mix(C.box, LEMON, .35)); name_(g, 0, x, y, t, FS);
  }
  // words that change behind an edge, as long as they like
  const swap = (g, l, t, x, y, z, c) => { let i = 0; while (i + 1 < l.length && t >= l[i + 1][0]) i++; const now = i ? l[i][1] : l[0][0], was = i ? (i > 1 ? l[i - 1][1] : l[0][0]) : now, q = i ? t - l[i][0] : 9; if (q > .34 || now === was) return t_(g, now, x, y, c, z); const a = into(q, 0, .12), b = out(q, .1, .34), h = z * 1.2; clip(g, x - 4, y - z, 1000, z * 1.35, 0, () => { if (a < 1) t_(g, was, x, y - h * a, c, z); if (b > 0) t_(g, now, x, y + h * (1 - b), c, z); }); };
  const plate = (g, r, y, h, s, p, bg, ink, W_) => { const w = W_ ?? w_(g, s, 31) + 52; turned(g, r - w / 2, y, 0, 1 - .06 * p, 1 - .06 * p, () => { rr(g, -w / 2, -h / 2, w, h, 14, bg); txt(g, s, 0, 11, 31, ink, { ...F, w: 600, al: "center" }); }); return w; };
  const RB = [XR - 150, Y0 + 839], UB = [X0 + CW / 2 + 292, Y0 + 839], FB = [XR - 130, Y0 + 62];
  film({ title: "The window Rename files. The beginning of one name is written anew: Keeper of the North Spit - S01E01 - First fire. A lemon slab runs through the other names one after another, takes each number along and pushes the title to its place. Seven files are renamed, and Undo brings the old names back.",
    w: FW, h: H, dur: D, calm: 4.7, rest: true, tol: .3, mtol: .45, draw(g, t) { ground(g, H, () => {
      const steps = [[-1, FB[0] + 124, FB[1] + 6], [SEL - .02, NX + 2, Y0 + 246, .62, -.08], [SELD, NX + 6 + w_(g, "episode 1 - 2024-03-01"), Y0 + 246, .48, .02], [2.15, 1240, Y0 + 306, .8, -.1], [REN - .12, RB[0] + 40, RB[1] + 18, .75, .1], [UNDO - .12, UB[0] + 22, UB[1] + 14, .8, .12], [OPEN - .1, FB[0] + 124, FB[1] + 6, .8, .1]], at = path2(steps, t);
      shade(g, X0, Y0, CW, CH, 34, "40,43,0", .42, 12, 5, 2.6); rr(g, X0, Y0, CW, CH, 34, CARD);
      clip(g, X0, Y0, CW, CH, 34, () => {
        const k = win_(t), kc = clamp(k), soft = clamp(k * 2 - 1);
        // the files under the example
        for (let i = 1; i < 7; i++) OWN[i](() => { const q = win_(t, i), y = lerp(rowF(i), rowW(i), q), h = lerp(hF(i), hW(i), q), sub = i === SUB, z = sub ? 30 : FS, dy = jolt(t, T1(i) + .16, 5) + (t > REN ? 0 : 0), base = y + h / 2 + (sub ? 10.5 : 13) - lerp(sub ? 0 : 17, 0, clamp(q)) + dy; if (!(sub && q > .5)) { g.fillStyle = mix(CARD, C.line, .9); g.fillRect(lerp(NX, X0, clamp(q)), y - 1, CW, 2); }
          if (!sub) turned(g, X0 + 62, base - 13, 0, 2.2, 2.2, () => checkBox(g, 0, 0, 1)); name_(g, i, NX, base, t, z, sub); const a = clamp(1 - q * 2.2); if (a > .02 && !sub) { g.save(); g.globalAlpha *= a; t_(g, EPS[i][4], NX, base + 39, C.t3, 28); g.restore(); } });
        // the example: a box in the window, the first file in the folder
        { const y = lerp(rowF(0), Y0 + 190, k), h = lerp(hF(0), 126, k) , b = jolt(t, KNOW, 7), base = lerp(rowF(0) + 46, Y0 + 242, k) + b, l = lerp(X0, NX - 28, k), r = lerp(X0 + CW, XR + 8, k); rr(g, l, y + b, r - l, h - 2, 20 * kc, mix(CARD, C.box, kc), { line: mix(CARD, t > SEL - .3 && t < REN + .2 ? C.t3 : C.line2, kc), lw: 2 }); if (k < .9) turned(g, X0 + 62, base - 13, 0, 2.2 * clamp(1 - k * 1.6), 2.2 * clamp(1 - k * 1.6), () => checkBox(g, 0, 0, 1)); boxed(g, t, base, soft, at); const a = clamp(1 - k * 2.2); if (a > .02) { g.save(); g.globalAlpha *= a; t_(g, EPS[0][4], NX, base + 39, C.t3, 28); g.restore(); } }
        if (soft > .02) { g.save(); g.globalAlpha *= soft; t_(g, "As it should be", NX, Y0 + 168, C.t2, 28); t_(g, "Old name", XR, Y0 + 168, C.t2, 28, { al: "right" }); icon(g, "undo-2", XR - w_(g, "Old name", 28) - 26, Y0 + 158, 32, C.t2); g.restore(); const late = clamp(k * 6 - 5); if (late > .02) { g.save(); g.globalAlpha *= late; t_(g, "Correct this name, and the others change the same way.", NX, Y0 + 356, C.t2, 28); g.restore(); } }
        // the head: the window's goes up, the folder's comes from below
        clip(g, X0, Y0, CW, 126, 0, () => { const u = -130 * (1 - k), v = 130 * k; if (k > .01) { t_(g, "Rename files", X0 + 44, Y0 + 68 + u, C.text, 46, { fam: "InterDisplay", w: 600 }); t_(g, SHOW + " · videos: 6, subtitles and sound tracks: 1", X0 + 44, Y0 + 112 + u, C.t2, 29); icon(g, "close", XR - 16, Y0 + 54 + u, 36, C.t2, { lw: 1.9 }); }
          if (k < .99) { turned(g, X0 + 62, Y0 + 62 + v, 0, 2.2, 2.2, () => checkBox(g, 0, 0, 1)); icon(g, "folder-open", NX + 20, Y0 + 62 + v, 42, C.t2); t_(g, "Season 1", NX + 58, Y0 + 75 + v, C.text, 40, { w: 600 }); const p = presses([OPEN], t); turned(g, FB[0], Y0 + 62 + v, 0, 1 - .06 * p, 1 - .06 * p, () => { rr(g, -150, -34, 296, 68, 14, C.up); icon(g, "pencil", -116, 0, 32, C.text); t_(g, "Rename files…", -90, 11, C.text, 31, { w: 600 }); }); } });
        // the foot
        clip(g, X0, FOOT, CW, 100, 0, () => { const v = 110 * (1 - k); if (k > .01) { g.fillStyle = CARD; g.fillRect(X0, FOOT + v, CW, 100); g.fillStyle = C.line; g.fillRect(X0, FOOT + v, CW, 2); swap(g, [["Nothing to change: the names are like this already"], [KNOW + .5, "The files stay in their folders"], [UNDO, "Nothing to change: the names are like this already"]], t, X0 + 44, Y0 + 850 + v, 28, C.t2);
            const on = t > UNDO ? 0 : spring(t - KNOW - .5, 2.2, .82), w0 = w_(g, "Rename", 31) + 60, w1 = w_(g, "Rename 7 files", 31) + 70, bw = lerp(w0, w1, on), p = presses([REN], t), c = clamp(on); turned(g, XR - bw / 2, Y0 + 839 + v, 0, 1 - .06 * p, 1 - .06 * p, () => { rr(g, -bw / 2, -33, bw, 66, 14, mix(C.up, LEMON, c)); const ink = mix(C.t3, C.ink, c), full = w_(g, "Rename 7 files", 31); clip(g, -bw / 2, -33, bw, 66, 14, () => { txt(g, "Rename", lerp(-w_(g, "Rename", 31) / 2, -full / 2, on), 11, 31, ink, { ...F, w: 600 }); if (on > .02) txt(g, "7 files", full / 2 + 120 * (1 - on), 11, 31, ink, { ...F, w: 600, al: "right" }); }); }); plate(g, XR - bw - 16, Y0 + 839 + v, 66, "Cancel", 0, C.up, C.text); } });
        // the note
        { const a = spring(t - REN - .5, 1.9, .8) * (1 - into(t, UNDO + .55, UNDO + .85)); if (t > REN + .4 && a > .002) { const y = Y0 + 839 + 120 * (1 - a), x = X0 + CW / 2; turned(g, x, y, 0, 1, 1, () => { rr(g, -420, -39, 840, 78, 22, C.up, { line: C.line2, lw: 2 }); icon(g, "fill/circle-check", -376, 0, 40, LEMON); t_(g, "Renamed: 7 files", -340, 11, C.text, 32); const p = presses([UNDO], t); turned(g, 292, 0, 0, 1 - .07 * p, 1 - .07 * p, () => { rr(g, -62, -27, 124, 54, 27, C.line2); txt(g, "Undo", 0, 11, 30, C.text, { ...F, w: 600, al: "center" }); }); icon(g, "close", 386, 0, 28, C.t2, { lw: 1.9 }); }); } }
      });
      ptr(g, t, steps, { s: 2.4, press: [[SEL, SELD], REN, UNDO, OPEN] });
    }); } });
}
