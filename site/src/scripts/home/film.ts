// The film in the first card: a day over a lake in the mountains, flat like everything here. It is a function of one number, how far the film is, so whoever moves the head moves the sun.
import { clamp } from '../util';
import { lerp, smooth } from './time';

type RGB = [number, number, number];
const rgb = (h: string) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)) as RGB, mix = (a: RGB, b: RGB, k: number) => a.map((v, i) => lerp(v, b[i], k)) as RGB, css = (c: RGB, a = 1) => `rgba(${c.map(Math.round).join()},${a})`;
/* The light of a day: when it is, the sky, what the sun lights, what it does not, the water, the shore in front */
const DAY = ([
  [0, '#24262b', '#4a4a42', '#1c1d21', '#1b1c20', '#101012'], [.12, '#4d524c', '#a3a17a', '#33362f', '#3c403a', '#161714'], [.34, '#93a296', '#eef0dc', '#66746a', '#768679', '#20241f'], [.56, '#a3b0a0', '#f6f6e6', '#6f7c70', '#84927f', '#22261f'],
  [.8, '#a8825a', '#f3cf92', '#5c4438', '#80603f', '#1f1814'], [.93, '#6b4338', '#c97f50', '#33242a', '#472d2b', '#151012'], [1, '#1d1d23', '#2f2d35', '#18181c', '#17171b', '#0e0e10'],
] as [number, ...string[]][]).map(([at, ...c]) => ({ at, c: c.map(rgb) }));
const LEMON = rgb('#e4f21a'), MOON = rgb('#f0f0e2'), NIGHT = DAY[DAY.length - 1].c, light = (k: number) => { let i = 1; while (i < DAY.length - 1 && k > DAY[i].at) i++; const a = DAY[i - 1], b = DAY[i], q = clamp((k - a.at) / (b.at - a.at)); return a.c.map((c, j) => mix(c, b.c[j], q)); };
/* The mountains, the far ones first: where the top is, how high it is, how wide its feet are to the left and to the right. At both ends the lake is open: there the sun comes up and goes down */
const PEAKS = [[.03, .045, .1, .12], [.96, .05, .13, .1], [.65, .3, .15, .15], [.3, .33, .16, .15], [.79, .35, .15, .12], [.485, .25, .13, .12], [.19, .17, .12, .13]];
const PINES = [[.012, .5], [.045, .66], [.083, .46], [.118, .3], [.15, .2], [.885, .24], [.915, .4], [.952, .6], [.99, .5]];

/** Draws the moment k of the film, 0 to 1, and answers where the sun stands, or the moon when it is up. low: how far the sun has gone down behind the mountains, 1 is night; moon: how far the moon is up;
 * small: how far the sun is pressed in; t moves the water and the clouds; pad: what stands empty at both ends of the line below, so that the sun keeps over its head */
export function picture(canvas: HTMLCanvasElement) {
  const g = canvas.getContext('2d')!;
  return (k: number, { low = 0, moon = 0, small = 0, t = k * 150, pad = 0 } = {}): [x: number, y: number] => {
    const w = canvas.clientWidth, h = canvas.clientHeight, r = Math.min(2.5, devicePixelRatio || 1); if (canvas.width !== Math.round(w * r) || canvas.height !== Math.round(h * r)) { canvas.width = Math.round(w * r); canvas.height = Math.round(h * r); }
    const [sky, lit, dark, water, near] = light(k).map((c, i) => mix(c, NIGHT[i], low)), hy = h * .66, R = Math.max(17, h * .085) * (1 - .1 * small), up = Math.sin(Math.PI * (.02 + .96 * k)) ** .6, sx = pad + (w - 2 * pad) * k, sy = hy - R * .2 - up * h * .47 + low * R * 2.6, mx = w * .4, my = lerp(hy + R, h * .27, smooth(moon)), fill = (c: RGB, a = 1) => { g.fillStyle = css(c, a); }, night = Math.max(low, clamp((k - .9) * 10), clamp((.05 - k) * 14));
    g.setTransform(r, 0, 0, r, 0, 0); fill(sky); g.fillRect(0, 0, w, h);
    if (night > 0) for (let i = 0; i < 34; i++) { const x = (i * .6180339 + .13) % 1, y = (i * .7548776 + .31) % 1; fill([240, 240, 225], night * (.35 + .5 * ((i * 7) % 5) / 5) * (1 - y * .5)); g.beginPath(); g.arc(x * w, y * hy * .74, (.8 + ((i * 3) % 4) * .3) * h / 380, 0, 7); g.fill(); }
    // the air around the sun, in rings without a gradient
    [4.6, 3.1, 1.95].forEach((q, i) => { fill(mix(sky, mix(lit, LEMON, .35), [.1, .2, .34][i] * (1 - low))); g.beginPath(); g.arc(sx, sy, R * q, 0, 7); g.fill(); });
    // the clouds go by behind its disc: it is a button
    [[.2, .2, 1], [.62, .13, .8], [.9, .3, 1.2]].forEach(([x, y, s], i) => { const X = (((x + t * .0011 * (1 + i * .4)) % 1.3) - .15) * w, Y = y * h, S = s * h * .05; fill(mix(sky, lit, .42)); g.beginPath(); g.roundRect(X - 2.6 * S, Y, 5.2 * S, S * .8, S * .4); g.roundRect(X - 1.2 * S, Y - S * .62, 3 * S, S * .8, S * .4); g.fill(); });
    fill(LEMON); g.beginPath(); g.arc(sx, sy, R, 0, 7); g.fill();
    if (moon > 0) [[2.1, .05], [1.5, .09]].forEach(([q, a]) => { fill(mix(sky, MOON, a)); g.beginPath(); g.arc(mx, my, R * q, 0, 7); g.fill(); });
    if (moon > 0) { fill(MOON); g.beginPath(); g.arc(mx, my, R, 0, 7); g.fill(); }
    // a mountain is two sides, and the one that looks at the sun is bright
    const shape = (l: number[][]) => { g.beginPath(); l.forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y))); g.closePath(); g.fill(); };
    const range = (f: number, dim: number) => PEAKS.forEach(([x, high, a, b], i) => {
      const X = x * w, A = X - a * w, B = X + b * w, T = hy - f * high * h, mid = X + (b - a) * w * .5 + w * .012, left = clamp(.5 - (sx - X) / w * 1.5, .06, .94), far = .3 * (1 - i / PEAKS.length), tone = (q: number) => mix(mix(mix(dark, lit, q * .92), sky, far), water, dim);
      const fold = [[X, T], [X + w * .012, hy - f * high * h * .72], [X - w * .006, hy - f * high * h * .5], [mid, hy]];
      fill(tone(left)); shape([[A, hy], [X, T], [B, hy]]); fill(tone(1 - left)); shape([...fold, [B, hy]]);
    });
    range(1, 0); fill(water); g.fillRect(0, hy, w, h - hy); g.save(); g.beginPath(); g.rect(0, hy, w, h - hy); g.clip(); range(-.62, .72);
    // the sun on the water, a stripe under a stripe
    for (let i = 0; i < 9; i++) { const y = hy + (h - hy) * (.07 + ((i + .2) / 9) ** 1.25 * .95), q = R * (.42 + i * .11) * (.72 + .28 * Math.sin(t * .23 + i * 1.9)), x = sx + R * .16 * Math.sin(t * .17 + i * 2.4), v = h * (.009 + i * .0011); fill(mix(water, LEMON, (.92 - i * .055) * (1 - low) * (1 - .5 * night))); g.beginPath(); g.roundRect(x - q, y, 2 * q, v, v / 2); g.fill(); }
    g.restore(); fill(near);
    PINES.forEach(([x, high]) => { const X = x * w, H = high * h * .62, B = h * 1.02, W = H * .24; for (let j = 0; j < 4; j++) shape([[X, B - H + j * H * .17], [X - W * (.4 + j * .2), B - H + H * (.36 + j * .2)], [X + W * (.4 + j * .2), B - H + H * (.36 + j * .2)]]); });
    g.beginPath(); g.moveTo(0, h); g.lineTo(0, h * .93); g.quadraticCurveTo(w * .1, h * .93, w * .26, h); g.moveTo(w, h); g.lineTo(w, h * .91); g.quadraticCurveTo(w * .9, h * .92, w * .78, h); g.fill();
    return moon > 0 ? [mx, my] : [sx, sy];
  };
}
