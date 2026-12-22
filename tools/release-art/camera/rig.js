// Time, the hand that holds the camera, and the shutter. A film is an object:
//
//   film({ name, dur, make(), draw(t), place(t), cam, focus, ap, lights(t), … })
//
// say:      [[from, to, "words", "you" | "bolt"]]: what is asked (white) and what the program answers (lemon)
// place(t): the layers from the back to the front, {sheet, o: [x, y, z], u, v | tilt, a, k: [glow, edge, shadow, dimmed to],
//           floor, scale}
// cam(t):   [x, y, z, how many units fit across there, yaw, pitch, roll, angle of the lens]; focus(t): [x, y, z]; ap(t): the aperture
// over(g, t, w, h): what is drawn flat over the finished picture
// The film is a ring: t and t + dur are the same moment. Its first frame is the still people see before it plays.
"use strict";

const FPS = 24, SHUTTER = .5, TAU = Math.PI * 2;
let lens, FILM = null;
const film = f => { FILM = f; };

// A path through keys [t, …values] that never overshoots a key, then smoothed the way a heavy camera smooths a hand.
// o: ring: the length after which it repeats; step: what a round adds to the values; log: indices that go by ratio; sm: seconds
function path(keys, o = {}) {
  const N = keys[0].length - 1, D = o.ring, step = o.step || Array(N).fill(0), log = new Set(o.log || []);
  const f = (v, i) => log.has(i) ? Math.log(v) : v;
  let K = keys.map(k => [k[0], ...k.slice(1).map(f)]);
  if (D) { const base = K; K = []; for (const n of [-2, -1, 0, 1, 2]) for (const k of base) K.push([k[0] + n * D, ...k.slice(1).map((v, i) => v + n * step[i])]); }
  K = K.filter((k, i) => !i || k[0] - K[i - 1][0] > 1e-6);
  const M = K.map((k, n) => k.slice(1).map((v, i) => {
    if (!n || n === K.length - 1) return 0;
    const h0 = k[0] - K[n - 1][0], h1 = K[n + 1][0] - k[0], d0 = (v - K[n - 1][i + 1]) / h0, d1 = (K[n + 1][i + 1] - v) / h1;
    return d0 * d1 <= 0 ? 0 : 3 * (h0 + h1) / ((2 * h1 + h0) / d0 + (h1 + 2 * h0) / d1);
  }));
  const raw = t => {
    if (t <= K[0][0]) return K[0].slice(1); if (t >= K.at(-1)[0]) return K.at(-1).slice(1);
    let n = 0; while (t > K[n + 1][0]) n++;
    const h = K[n + 1][0] - K[n][0], u = (t - K[n][0]) / h, u2 = u * u, u3 = u2 * u;
    return M[n].map((m, i) => (2 * u3 - 3 * u2 + 1) * K[n][i + 1] + (u3 - 2 * u2 + u) * h * m + (3 * u2 - 2 * u3) * K[n + 1][i + 1] + (u3 - u2) * h * M[n + 1][i]);
  };
  const sm = o.sm ?? .14;
  return t => {
    const s = Array(N).fill(0); let w = 0;
    if (sm <= 0) raw(t).forEach((v, i) => s[i] = v), w = 1;
    else for (let j = -5; j <= 5; j++) { const q = Math.exp(-.5 * (j * .45) ** 2); raw(t + j * .45 * sm).forEach((v, i) => s[i] += v * q); w += q; }
    return s.map((v, i) => log.has(i) ? Math.exp(v / w) : v / w);
  };
}
const at = (f, t) => typeof f === "function" ? f(t) : f;

// Breath and weight, hardly a tremor; it closes with the ring.
const sway = (t, k, D) => { const w = n => Math.sin(TAU * Math.max(1, Math.round(n * D)) * t / D + k * (1.7 + n * 3.1)); return .55 * w(.21) + .30 * w(.39) + .11 * w(.8) + .03 * w(1.8); };

const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = a => { const l = Math.hypot(...a); return a.map(x => x / l); };
const RAD = Math.PI / 180;
// Axes of a sheet turned round x (tilt), then y (turn), then z (spin), in degrees. Not turned at all it lies in the window's plane.
function axes(tilt = 0, turn = 0, spin = 0) {
  const [a, b, c] = [tilt * RAD, turn * RAD, spin * RAD];
  const f = ([x, y, z]) => { [x, y] = [x * Math.cos(c) - y * Math.sin(c), x * Math.sin(c) + y * Math.cos(c)]; [y, z] = [y * Math.cos(a) - z * Math.sin(a), y * Math.sin(a) + z * Math.cos(a)]; [x, z] = [x * Math.cos(b) + z * Math.sin(b), -x * Math.sin(b) + z * Math.cos(b)]; return [x, y, z]; };
  return { u: f([1, 0, 0]), v: f([0, 1, 0]) };
}
function camera(s, t) {
  const g = at(s.cam, t), D = s.dur, wide = g[3], sw = at(s.sway, t) ?? 1, h = wide * .0026 * sw, fov = (g[7] || 34) * RAD;
  const p = [g[0] + sway(t, 1, D) * h, g[1] + sway(t, 2.3, D) * h, g[2]];
  const ya = (g[4] + sway(t, 4, D) * .34 * sw) * RAD, pi = (g[5] + sway(t, 5.2, D) * .26 * sw) * RAD, ro = (g[6] + sway(t, 6.6, D) * .18 * sw) * RAD;
  const away = [Math.sin(ya) * Math.cos(pi), Math.sin(pi), Math.cos(ya) * Math.cos(pi)], dist = wide / 2 / Math.tan(fov / 2);
  const c = p.map((v, i) => v + away[i] * dist), fwd = away.map(v => -v);
  const right = [Math.cos(ya), 0, -Math.sin(ya)], down = cross(right, fwd);
  const r = right.map((v, i) => v * Math.cos(ro) + down[i] * Math.sin(ro)), d = down.map((v, i) => v * Math.cos(ro) - right[i] * Math.sin(ro));
  const [fx, fy] = at(s.flat, t) || [0, 0], F = at(s.focus, t);
  return { c, fov, r: [...r, ...d, ...fwd], q: F.slice(0, 3), n: unit([away[0] * (1 - fx), away[1] * (1 - fy), away[2]]) };
}

function layersAt(s, a, b, m) {
  const p0 = s.place(a), p1 = s.place(b);
  // a layer may come or go within the slice: then it stands where it is in the middle of it
  const same = (p, l) => p.find(x => x.sheet === l.sheet) || l;
  return m.map(l => {
    const sh = l.sheet, c = l.scale || 1, ax = l.u ? l : axes(l.tilt || 0, l.turn || 0, l.spin || 0);
    return { name: sh.name, o0: same(p0, l).o, o1: same(p1, l).o, u: ax.u, v: ax.v, s: [sh.w * c, sh.h * c, (l.r ?? sh.r) * c, l.a ?? 1], k: l.k || [1.3, 0, 0, 1],
      m: [l.thick || 0, l.mirror || 0, l.spill || 0, l.floor ? 1 : 0], side: rgb(l.side || "#7a8210").map(v => (v / 255) ** 2.2), dens: sh.dens / c, lets: l.lets };
  });
}
const light = (p, c, i, r = 3, o = {}) => ({ p, c: rgb(c).map(v => (v / 255) ** 2.2), i, r, ...o });

const SAY = { line: 432 / 480, size: 41 / 480 };
let paper;
const says = (s, t) => (s.say || []).map(([a, b, text, who]) => ({ text, who, k: Math.max(...[-s.dur, 0, s.dur].map(d => Math.min(inout(t, a + d, a + d + .2), 1 - inout(t, b + d - .16, b + d)))) })).filter(x => x.k > .004);
function frame(T, w, h, q) {
  const s = FILM, D = s.dur, t = ((T % D) + D) % D;
  lens.size(w, h); lens.begin();
  const K = q.slices, ex = (s.shutter ?? SHUTTER) / FPS;
  for (let i = 0; i < K; i++) {
    const a = t + ex * (i / K - .5), b = t + ex * ((i + 1) / K - .5), m = (a + b) / 2;
    if (s.draw) s.draw(((m % D) + D) % D);
    const mid = s.place(m), layers = layersAt(s, a, b, mid);
    for (const l of mid) if (l.sheet.fresh) { lens.picture(l.sheet.name, l.sheet.cv); l.sheet.fresh = false; }
    const cam0 = camera(s, a), cam1 = camera(s, b), f = Math.tan(cam1.fov / 2);
    lens.expose({ layers, cam0, cam1, field: [f, f * h / w], ap: at(s.ap, m), glass: s.glass, fog: at(s.fog, m), sky: s.sky, round: s.round ?? 1,
      lights: s.lights ? s.lights(m) : [] }, q.rays, 1 / K, Math.round(t * FPS) * 16 + i);
  }
  const words = says(s, t);
  lens.develop({ exposure: at(s.exposure, t) || 3.1, fade: s.fade ? s.fade(t) : 1, time: t, words: words.reduce((a, x) => a + (1 - a) * x.k, 0), ...(s.look || {}) });
  if (!paper || paper.width !== w || paper.height !== h) { paper = document.createElement("canvas"); paper.width = w; paper.height = h; paper.g = paper.getContext("2d", { willReadFrequently: true, alpha: false }); }
  const g = paper.g, z = h * SAY.size;
  g.globalAlpha = 1; g.drawImage(lens.cv, 0, 0);
  if (s.over) { g.save(); s.over(g, t, w, h); g.restore(); }
  g.textAlign = "center"; g.textBaseline = "alphabetic"; g.textRendering = "geometricPrecision"; g.font = `600 ${z}px InterDisplay`; g.letterSpacing = -.012 * z + "px";
  for (const x of words) { g.globalAlpha = x.k; g.shadowColor = "rgba(0,0,0,.7)"; g.shadowBlur = z * .35; g.fillStyle = x.who === "bolt" ? P.lime : P.white; g.fillText(x.text, w / 2, h * SAY.line); g.shadowBlur = 0; }
  g.globalAlpha = 1;
}

async function ready() {
  const load = (fam, url, d) => { const f = new FontFace(fam, `url("${url}")`, d); document.fonts.add(f); return f.load(); };
  await Promise.all([load("Inter", "/fonts/Inter-Regular.ttf", { weight: "400" }), load("Inter", "/fonts/Inter-Medium.ttf", { weight: "500 550" }), load("Inter", "/fonts/Inter-SemiBold.ttf", { weight: "600" }),
    load("InterDisplay", "/fonts/InterDisplay-Bold.ttf", { weight: "700" }), load("InterDisplay", "/fonts/InterDisplay-SemiBold.ttf", { weight: "600" }), load("InterDisplay", "/fonts/InterDisplay-Medium.ttf", { weight: "500" })]);
  for (const [n, svg] of Object.entries(await (await fetch("/icons.json")).json())) parseIcon(n, svg);
  const b = await (await fetch("/brand.json")).json();
  BRAND.name = new Path2D(b.name); BRAND.sign = new Path2D(b.sign);
  lens = new Lens(document.getElementById("c"));
  lens.iris(b.bolt);
  if (FILM.load) await FILM.load();
  FILM.make();
  return { dur: FILM.dur, name: FILM.name };
}
const BRAND = {};
// One frame to the one who asked, as raw pixels.
async function send(T, w, h, q) {
  frame(T, w, h, q);
  await fetch("/frame", { method: "POST", body: paper.g.getImageData(0, 0, w, h).data });
}
