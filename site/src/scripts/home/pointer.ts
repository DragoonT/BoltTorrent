// Our own pointer, the one of the films in the README (tools/films/motion.js): a soft white body with lemon sides. Its nose turns to where it goes and the tail comes after it, speed
// folds its wings, a click is the whole of it getting smaller. It is drawn on a small canvas that travels over a card.
import { clamp } from '../util';
import { io, lerp, smooth, spring } from './time';

type P2 = [number, number];
/** [when it arrives, x, y, how long it travels, how much its way bends] */
export type Way = [at: number, x: number, y: number, travel?: number, bow?: number][];

const TAU = Math.PI * 2, INK = '#0a0a0b', FACE: P2[] = [[0, 0], [2, .05], [2.75, 2.1], [6.1, 13.4], [10.2, 24.2], [11.7, 28.6], [8.5, 29.4], [7, 29.8], [5.5, 28.8], [2.1, 26.1], [0, 26.1]];
const LONG = 29, SLANT = (-30 * Math.PI) / 180, DEEP = 5, REST = .2, TOP = ['#ffffff', '#d3d7bd'], UNDER = ['#fbfcf0', '#c6cbae'], SIDE = ['#8d970a', '#c9d712', '#f1fa62'], WIRE = 1.35;
const rgb = (h: string) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)), mix = (a: string, b: string, k: number) => { const p = rgb(a), q = rgb(b); return `rgb(${p.map((v, i) => Math.round(lerp(v, q[i], clamp(k)))).join()})`; };
/** Quick to start and long to settle, as a hand is */
const reach = (x: number) => smooth(1 - (1 - clamp(x)) ** 1.5);
export function along(way: Way, t: number): P2 {
  let [, x, y] = way[0];
  for (let i = 1; i < way.length; i++) { const [T, nx, ny, d = .75, bow = .1] = way[i], k = reach((t - T + d) / d); if (k <= 0) break; const dx = nx - x, dy = ny - y, b = Math.sin(Math.PI * k) * bow; x += dx * k - dy * b; y += dy * k + dx * b; }
  return [x, y];
}
const strike = (t: number, T: number) => (t < T - .08 ? 0 : t < T ? io(t, T - .08, T) : t < T + .05 ? 1 : 1 - spring(t - T - .05, 3.6, .42));

interface Pose { a: number; bend: number; r: number; twist: number; fold: number; long: number; wide: number; h: number }
/** The body itself: always the same thirteen shapes, so nothing in it can blink */
function body(g: CanvasRenderingContext2D, { a, bend, r, twist, fold, long, wide, h }: Pose) {
  const edge = Math.abs(Math.sin(r + twist * .5)) ** 3, D = DEEP * (1 + 1.15 * edge), A = SLANT + a, N = 10, spine: [number, number, number][] = [[0, 0, A]];
  for (let i = 1; i <= N; i++) { const q = (i - .5) / N, f = A + bend * q ** 1.25, [x, y] = spine[i - 1], l = (LONG * long) / N; spine.push([x - Math.sin(f) * l, y + Math.cos(f) * l, A + bend * (i / N) ** 1.25]); }
  const at = (x: number, y: number, z: number): P2 => {
    const q = clamp(y / LONG, 0, 1.08), f = Math.min(N - 1, Math.floor(q * N)), e = q * N - f, [x0, y0, a0] = spine[f], [x1, y1, a1] = spine[f + 1], rise = smooth(y / 13), X = Math.abs(x) * Math.cos(fold * rise) * wide * Math.sign(x), Z = Math.abs(x) * Math.sin(fold * rise) + z, R = r + twist * q;
    const u = X * Math.cos(R) + Z * Math.sin(R), w = Z * Math.cos(R) - X * Math.sin(R), an = lerp(a0, a1, e); return [lerp(x0, x1, e) + u * Math.cos(an) - w * .2, lerp(y0, y1, e) + u * Math.sin(an) - w * .95];
  };
  type Wing = P2[] & { ridge: P2 };
  const thin = (y: number) => .42 + .58 * smooth(y / 15), wing = (m: number, z: number): Wing => { const l = FACE.map(([x, y]) => at(x * m, y, z * thin(y))) as Wing, R = at(0, 13, z * thin(13)), n = l.length - 1; l.ridge = [2 * R[0] - .5 * (l[0][0] + l[n][0]), 2 * R[1] - .5 * (l[0][1] + l[n][1])]; return l; };
  const F = [wing(-1, D * .5 * edge), wing(1, D * .5 * edge)], B = [wing(-1, -D * (1 - .5 * edge)), wing(1, -D * (1 - .5 * edge))];
  const curve = (l: P2[], on = false) => { if (on) g.lineTo(...l[0]); else g.moveTo(...l[0]); for (let i = 1; i < l.length; i += 2) g.quadraticCurveTo(...l[i], ...l[i + 1]); }, back = (l: P2[]) => l.slice().reverse(), half = (l: Wing) => { curve(l); g.quadraticCurveTo(...l.ridge, ...l[0]); g.closePath(); };
  const area = (l: P2[]) => l.reduce((v, [p, q], i) => { const [m, n] = l[(i + 1) % l.length]; return v + p * n - m * q; }, 0), seen = [0, 1].map((i) => area([...F[i], F[i].ridge]) * (i ? 1 : -1) > 0);
  const lit = (p: P2, q: P2, m: number) => { const nx = (q[1] - p[1]) * m, ny = -(q[0] - p[0]) * m, l = Math.hypot(nx, ny) || 1; return clamp(.5 - (.5 * (nx * .72 + ny * .69)) / l); }, tone = (k: number) => (k < .5 ? mix(SIDE[0], SIDE[1], k * 2) : mix(SIDE[1], SIDE[2], k * 2 - 1));
  g.lineJoin = g.lineCap = 'round';
  const sx = 1.5 + 3.2 * h, sy = DEEP * .9 + 1.6 + 5.2 * h, off = (l: P2[]) => l.map(([x, y]): P2 => [x + sx, y + sy]);
  g.save(); g.globalAlpha *= .3; g.fillStyle = '#000'; g.beginPath(); curve(off(F[1])); curve(back(off(F[0])), true); g.closePath(); g.fill(); g.restore();
  g.strokeStyle = INK; g.lineWidth = 2 * WIRE; g.fillStyle = SIDE[1]; g.beginPath(); half(F[0]); half(F[1]); half(B[0]); half(B[1]);
  for (const [i, n] of [[1, 0], [1, 2], [0, 2], [1, 4], [0, 4], [1, 6], [0, 6], [1, 10]]) { g.moveTo(...F[i][n]); g.lineTo(...B[i][n]); } g.stroke(); g.fill();
  const face = (i: number, f: number) => { const m = (i ? 1 : -1) * (seen[i] ? 1 : -1); return tone(f ? .16 + .42 * lit(F[i][4], F[i][8], m) : .2 + .8 * lit(F[i][2], F[i][4], m)); }, tones = [face(0, 0), face(1, 0), face(0, 1), face(1, 1)];
  [[0, 0, 2], [1, 0, 2], [0, 2, 4], [1, 2, 4], [0, 4, 6], [1, 4, 6], [0, 6, 10], [1, 6, 10]].forEach(([i, f, n], k) => {
    const p = F[i].slice(f, n + 1), q = B[i].slice(f, n + 1), away = area([...p, ...back(q)]) * (i ? -1 : 1) < 0; g.beginPath(); curve(p); curve(back(away ? p : q), true); g.closePath(); g.fillStyle = tones[(k >> 2) * 2 + i]; g.fill();
  });
  [0, 1].forEach((i) => { const two = seen[i] ? TOP : UNDER, tilt = (i ? -1 : 1) * fold + (r + twist * .6), k = clamp(.5 + .5 * Math.sin((i ? -1 : 1) * -.55 - (seen[i] ? tilt : -tilt) * .9 + .25)); g.beginPath(); half((seen[i] ? F : B)[i]); g.fillStyle = mix(two[1], two[0], clamp(k * 1.5 - .12)); g.fill(); });
}

const BOX = 120; // the canvas, in units of the body: enough for every turn of it
export class Pointer {
  private c = document.createElement('canvas'); private g = this.c.getContext('2d')!; private size = 0; private shown = false;
  constructor(host: Element) { this.c.className = 'ptr'; this.c.setAttribute('aria-hidden', 'true'); host.append(this.c); }
  /** The moment t of its way, in pixels of the card. s: its size, press: when it clicks, from and to: when it is there at all */
  draw(t: number, way: Way, { s = 1.2, press = [] as number[], from = way[0][0], to = Infinity } = {}) {
    if (t <= from || t >= to) return this.hide();
    const ratio = Math.min(2.5, devicePixelRatio || 1), size = Math.round(BOX * s * ratio); if (size !== this.size) { this.size = this.c.width = this.c.height = size; this.c.style.width = this.c.style.height = `${BOX * s}px`; }
    const pos = (q: number) => along(way, q), [x, y] = pos(t), nose = -Math.PI / 2 + SLANT;
    // it remembers its last half second: that bends, rolls and folds it, and swings out when it stops
    const turn = (dx: number, dy: number) => { let d = Math.atan2(dy, dx) - nose; d = Math.atan2(Math.sin(d), Math.cos(d)); return 1.25 * Math.tanh(d / 1.35); }, speed = (q: number): P2 => { const [a, b] = pos(q), [u, v] = pos(q - 1 / 60); return [((a - u) * 60) / s, ((b - v) * 60) / s]; };
    const sense = (q: number) => { let a = 0, roll = 0, fast = 0, sum = 0; for (let i = 0; i < 34; i++) { const [dx, dy] = speed(q - i / 60), w = clamp((Math.hypot(dx, dy) - 25) / 460), tau = (i + .5) / 60, K = Math.exp(-7.6 * tau) * (Math.cos(15.5 * tau) + .49 * Math.sin(15.5 * tau)); sum += K; if (w > 0) { const d = turn(dx, dy); a += K * w * d; roll += K * w * Math.sin(d) * 1.15; fast += K * w; } } return [(a / sum) * .9, roll / sum, fast / sum]; };
    const [a, roll, fast] = sense(t), [a2, roll2] = sense(t - .09), go = clamp(fast, -.3, 1), near = (q: number) => { const [dx, dy] = speed(q); return [clamp((Math.hypot(dx, dy) - 25) / 300), dx, dy]; };
    const [soon, dx, dy] = near(t + .2), [now] = near(t), wait = soon * (1 - now) * smooth(1 - Math.abs(fast) * 2.5), lean = wait > 0 ? -.3 * wait * turn(dx, dy) : 0;
    let P = 0, busy = 0; for (const T of press) { P += strike(t, T); busy = Math.max(busy, io(t, T - .5, T - .2) * (1 - io(t, T + .35, T + .8))); }
    const idle = smooth(1 - clamp(Math.abs(fast) * 5)) * (1 - busy) * (1 - wait), b1 = Math.sin((TAU * t) / 2.6) * idle, b2 = Math.sin((TAU * t) / 2.6 - 1.1) * idle, z = (1 - .3 * P) * (1 + .018 * b2) * s * ratio;
    const { g } = this; g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, size, size); g.translate(size / 2, size / 2); g.rotate(.075 * b1); g.scale(z, z);
    body(g, { a: a + lean, bend: clamp((a2 - a) * 1.3, -1, 1) - lean * .5, r: clamp(roll, -1.02, 1.02), twist: clamp((roll2 - roll) * .9, -.6, .6), fold: REST + .7 * go + .3 * wait, long: 1 + .24 * go - .13 * wait, wide: 1 - .12 * go + .1 * wait, h: clamp(1 - .45 * P + .25 * wait, .1, 2.2) });
    this.c.style.transform = `translate(${(x - (BOX * s) / 2).toFixed(2)}px, ${(y - (BOX * s) / 2).toFixed(2)}px)`; if (!this.shown) { this.shown = true; this.c.style.visibility = 'visible'; }
  }
  hide() { if (this.shown) { this.shown = false; this.c.style.visibility = 'hidden'; } }
}
