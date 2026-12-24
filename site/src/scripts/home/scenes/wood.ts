// The wood of "What you give away grows" (grows.ts): white hills under the sky of the card, and on them a tree for every copy, ten thousand at the most. It is painted on three canvases: the hills far away,
// which stand still most of the time, those behind, and the one in front, so that something can hide between them. A tree is a small picture that is made once for its size; when it is drawn it only grows and leans, so all of them can sway at once.
import { clamp } from '../../util';
import { lerp, smooth, spring } from '../time';

type P2 = [x: number, y: number];
/** The picture is laid out for a card of this size and grows with it */
export const WIDE = 1216, HIGH = 560;
const TAU = Math.PI * 2, INK = '#131215', DEEP = '#4a4f0a';
/** A stream of numbers from 0 to 1, always the same one */
const dice = (seed: number) => () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
/** A smooth line through points, asked by x */
const through = (ps: P2[]) => {
  const n = ps.length, m = ps.map((_, i) => { const a = ps[Math.max(0, i - 1)], b = ps[Math.min(n - 1, i + 1)]; return (b[1] - a[1]) / (b[0] - a[0]); });
  return (x: number) => { let i = 0; while (i < n - 2 && x > ps[i + 1][0]) i++; const [x0, y0] = ps[i], [x1, y1] = ps[i + 1], h = x1 - x0, t = clamp((x - x0) / h, -.5, 1.5), a = t * t, b = a * t; return (2 * b - 3 * a + 1) * y0 + (b - 2 * a + t) * h * m[i] + (3 * a - 2 * b) * y1 + (b - a) * h * m[i + 1]; };
};

/* ---- the land ---- */
interface Hill { crest(x: number): number; /** how far down its face trees stand, and how high they are at the crest and there */ deep: number; high: P2; span: P2; many: number; haze: number; white: number; leafy: number }
const HILLS: Hill[] = [
  { crest: through([[0, 372], [180, 352], [380, 306], [500, 250], [610, 219], [760, 226], [900, 200], [1040, 178], [WIDE, 192]]), deep: 36, high: [9, 14], span: [300, WIDE], many: 5200, haze: .56, white: .3, leafy: .1 },
  { crest: through([[0, 392], [240, 366], [430, 320], [530, 284], [640, 267], [760, 250], [920, 236], [1100, 246], [WIDE, 234]]), deep: 46, high: [16, 25], span: [330, WIDE], many: 2900, haze: .34, white: .5, leafy: .12 },
  { crest: through([[380, 356], [520, 336], [680, 312], [820, 282], [980, 268], [1120, 282], [WIDE, 272]]), deep: 64, high: [28, 44], span: [380, WIDE], many: 1380, haze: .15, white: .75, leafy: .14 },
  { crest: through([[520, 452], [640, 424], [760, 384], [880, 346], [1000, 328], [1120, 332], [WIDE, 342]]), deep: 74, high: [54, 92], span: [604, WIDE], many: 503, haze: .03, white: .9, leafy: .3 },
  { crest: through([[0, 334], [150, 337], [300, 357], [430, 400], [540, 442], [640, 462], [760, 462], [900, 440], [1050, 410], [WIDE, 384]]), deep: 130, high: [104, 196], span: [836, WIDE], many: 0, haze: 0, white: 1, leafy: .25 },
], NEAR = HILLS.length - 1;
/** So many hills lie so far away that their picture is kept and painted anew only while something happens on them. On the first STIFF ones nothing leans, on the others only what the pointer goes through */
export const FAR = 3, STIFF = 2;
/** After so many seconds a tree has stopped growing */
const settled = (hill: number) => (hill < STIFF ? .9 : 1.8);
/** Where the first one stands */
export const HOME: P2 = [600, 480];
/** Those in front are large, and the first nine copies go to all sides: each of these has its place. x, y, how high, kind, tone, hill, and its number if it is one of the nine */
const PLACED: [number, number, number, number, number, number, number?][] = [
  [856, 562, 212, 0, 0, 4, 3], [916, 553, 204, 0, 1, 4, 6], [1044, 528, 180, 0, 0, 4, 9], [1104, 506, 166, 0, 3, 4], [1172, 552, 186, 0, 0, 4], [996, 580, 150, 6, 1, 4], [1236, 566, 200, 0, 0, 4], [1212, 502, 150, 0, 1, 4],
  [980, 487, 140, 0, 0, 4], [1150, 474, 136, 1, 0, 4], [882, 468, 128, 4, 1, 4], [948, 462, 132, 0, 0, 4], [1010, 452, 128, 2, 1, 4], [1076, 440, 126, 0, 0, 4], [1132, 436, 128, 5, 0, 4], [1196, 430, 132, 0, 1, 4],
  [690, 446, 88, 0, 0, 3, 2], [752, 428, 84, 4, 1, 3, 5], [812, 402, 78, 0, 1, 3, 8], [478, 384, 44, 0, 0, 2, 4], [538, 352, 38, 4, 1, 2, 7], [640, 344, 40, 1, 0, 2, 10],
];

export interface Tree { x: number; y: number; h: number; kind: number; tone: number; hill: number; /** its number among the copies; 1 is the first one itself */ n: number; /** when it stands up, and when it goes */ from: number; till: number; lean: number; v: number }
const seedling = (x: number, y: number, h: number, kind: number, tone: number, hill: number, n = 0): Tree => ({ x, y, h, kind, tone, hill, n, from: Infinity, till: Infinity, lean: 0, v: 0 });
/** All of them in the order in which they come: from the first one outwards over the hills */
function plant(): Tree[] {
  const r = dice(11), all: Tree[] = [];
  HILLS.forEach((hill, j) => {
    // a sequence that fills a field evenly at any length
    for (let i = 0; i < hill.many; i++) {
      const gap = .7 / Math.sqrt(hill.many), u = (1.37 + i * .7548776662 + (r() - .5) * gap) % 1, v = (1.21 + i * .569840291 + (r() - .5) * gap) % 1, x = lerp(...hill.span, u), leafy = r() < hill.leafy, q = r(), p = r();
      all.push(seedling(x, hill.crest(x) + 2 + v * hill.deep, lerp(...hill.high, v) * (.8 + r() * .42), leafy ? 4 + Math.floor(q * 3) : [0, 0, 0, 1, 1, 2][Math.floor(q * 6)], p < .62 ? 0 : p < .86 ? 1 : p < .93 ? 2 : 3, j));
    }
  });
  const nine: Tree[] = []; PLACED.forEach((p) => { const t = seedling(...p); if (t.n) nine[t.n - 2] = t; else all.push(t); });
  // how far it is over the ground, and not over the picture: what is small is far. Some run ahead, so the wood has no hard edge
  const far = (t: Tree) => { const k = lerp(...HILLS[t.hill].high, .5) / 150; return Math.hypot((t.x - HOME[0]) / k, (1 / k - 1) * 150) * (.4 + 1.25 * r() ** 1.4); }, way = new Map(all.map((t) => [t, far(t)]));
  all.sort((a, b) => way.get(a)! - way.get(b)!); all.length = 9990; return [...nine, ...all].map((t, i) => Object.assign(t, { n: i + 2 }));
}

/* ---- how a tree looks ---- */
interface Tone { lit: string; dim: string; line: string }
const FIR = [[[.13, .62, .27], [.36, .84, .215], [.6, 1, .15]], [[.13, .72, .25], [.46, 1, .185]], [[.1, .5, .2], [.28, .68, .175], [.47, .85, .145], [.67, 1, .11]]];
/** One that stands on 0, 0 and is h high; w: how thick its outline is */
function tree(g: CanvasRenderingContext2D, kind: number, h: number, c: Tone, w: number) {
  g.lineJoin = g.lineCap = 'round'; g.strokeStyle = c.line; g.beginPath(); g.moveTo(0, 0); g.lineTo(0, -h * (kind < 4 ? .2 : .5)); g.lineWidth = Math.max(w * 1.4, h * .032); g.stroke(); g.lineWidth = w;
  if (kind < 4) {
    // tiers with a fold down the middle: one side in the light, one in the shade
    for (const [b, t, r] of FIR[kind]) { const y = -h * b, x = h * r, d = x * .34, f = x * .14, top = -h * t; for (const [px, py, fill] of [[-x, y, c.lit], [x, y - d * .1, c.dim]] as const) { g.beginPath(); g.moveTo(0, top); g.lineTo(px, py); g.lineTo(f, y + d); g.closePath(); g.fillStyle = fill; g.fill(); if (w) g.stroke(); } }
    return;
  }
  const rx = h * [.3, .19, .235][kind - 4], ry = h * [.3, .4, .34][kind - 4], cy = ry - h, crown = new Path2D();
  if (kind === 6) { crown.moveTo(0, cy - ry); crown.bezierCurveTo(rx * .9, cy - ry * .45, rx * 1.25, cy + ry * .55, 0, cy + ry); crown.bezierCurveTo(-rx * 1.25, cy + ry * .55, -rx * .9, cy - ry * .45, 0, cy - ry); } else crown.ellipse(0, cy, rx, ry, 0, 0, TAU);
  g.fillStyle = c.dim; g.fill(crown); g.save(); g.clip(crown); g.beginPath(); g.ellipse(-rx * .42, cy - ry * .3, rx * 1.12, ry * 1.06, 0, 0, TAU); g.fillStyle = c.lit; g.fill(); g.restore();
  if (h > 34) { g.lineWidth = Math.max(w * 1.1, h * .02); g.beginPath(); g.moveTo(0, cy + ry); g.lineTo(0, cy - ry * .05); g.moveTo(0, cy + ry * .5); g.lineTo(rx * .42, cy + ry * .1); g.stroke(); g.lineWidth = w; }
  if (w) g.stroke(crown);
}
const outline = (h: number) => (h < 15 ? 0 : h < 34 ? .6 : h < 70 ? 1.05 : 1.45);

/** A pointed leaf from 0, 0 to the right, one half of it in the light */
function leaf(g: CanvasRenderingContext2D, long: number, up: string, low: string, line: string, w: number) {
  const W = long * .28, half = (d: number) => { g.beginPath(); g.moveTo(0, 0); g.bezierCurveTo(long * .22, d * W * 1.25, long * .66, d * W * 1.05, long, 0); };
  half(-1); g.closePath(); g.fillStyle = up; g.fill(); half(1); g.closePath(); g.fillStyle = low; g.fill();
  g.strokeStyle = line; g.lineWidth = w; half(-1); g.stroke(); half(1); g.stroke(); if (long > 20) { g.beginPath(); g.moveTo(0, 0); g.lineTo(long * .74, 0); g.lineWidth = w * .8; g.stroke(); }
}

/* ---- the first one ---- */
const LEAVES = 44, GOLD = 2.399963, ARMS = [[.6, .86, .36, 3.6], [.68, -.84, .3, 3.4], [.84, .62, -.3, 2.8], [.9, -.6, -.36, 2.8]];
interface Dress extends Tone { half: string; deep: string }
/** The first one is a sprout with two leaves, and gets one leaf after the other until it is a tree. grown: 0 to 1, wind: how far leaf i is turned */
function first(g: CanvasRenderingContext2D, grown: number, c: Dress, wind: (i: number) => number) {
  const q = clamp(grown), e = smooth(q), top = lerp(56, 138, e), R = lerp(8, 68, e), cy = -top - R * .34; g.lineJoin = g.lineCap = 'round'; g.strokeStyle = g.fillStyle = c.line;
  // the stem gets thick and carries a few arms
  const w0 = lerp(3.4, 12, e), w1 = lerp(2.8, 4, e), bend = lerp(3, -4, e); g.beginPath(); g.moveTo(-w0 / 2 - e * 3, 0); g.quadraticCurveTo(-w0 * .4 + bend, -top * .5, -w1 / 2, cy); g.lineTo(w1 / 2, cy); g.quadraticCurveTo(w0 * .4 + bend, -top * .5, w0 / 2 + e * 3, 0); g.closePath(); g.fill();
  for (const [from, x, y, w] of ARMS) { const k = smooth((q - .3 - from * .3) / .3); if (k <= 0) continue; g.lineWidth = w; g.beginPath(); g.moveTo(0, -top * from); g.quadraticCurveTo(x * R * .3 * k, lerp(-top * from, cy + y * R, .3 * k), x * R * k, lerp(-top * from, cy + y * R, k)); g.stroke(); }
  const all: [rho: number, x: number, y: number, a: number, long: number, i: number][] = [];
  for (let i = 0; i < LEAVES; i++) {
    const born = lerp(.04, .92, (i - 2) / (LEAVES - 2)), k = i < 2 ? 1 : spring((q - born) * 9, 1, .62); if (k <= 0) break;
    // they stand as the seeds of a sunflower do, and the two of the sprout come down from the stem to their places
    const rho = Math.sqrt((i + .35) / LEAVES), th = i * GOLD - .6, ox = Math.cos(th) * rho, oy = Math.sin(th) * rho, away = Math.atan2(oy - .38, ox), s = i < 2 ? 1 - e : 0;
    all.push([rho, lerp(ox * R * .9, 0, s), lerp(cy + oy * R * .9, [-top, -top * .66][i] ?? 0, s), lerp(away, [-.72, -2.62][i] ?? 0, s) + wind(i), i < 2 ? lerp([60, 46][i], 42, e) : (39 + 8 * ((i * 7) % 5) / 5) * k, i]);
  }
  for (const [rho, x, y, a, long, i] of all.sort((p, o) => o[0] - p[0])) {
    const flip = Math.cos(a) < 0, sun = Math.cos(a + 2.5) > .15, dark = rho > .5 && i % 4 === 1 && !sun, one = dark ? c.deep : c.lit, two = dark ? c.dim : c.half;
    g.save(); g.translate(x, y); g.rotate(a); leaf(g, long, flip ? (sun ? c.lit : two) : one, flip ? one : sun ? c.lit : two, c.line, 1.5); g.restore();
  }
}
/** Where its copies leave from */
export const crown = (grown: number) => HOME[1] - lerp(58, 176, smooth(grown));

/* ---- a copy on its way: the same sprout, small, and its two leaves carry it like a rotor ---- */
export interface Copy { tree: Tree; /** when it leaves; it lands when its tree stands up */ from: number; low: number }
function fly(g: CanvasRenderingContext2D, { tree: { x, y, h, from: land }, from, low }: Copy, t: number, c: Dress) {
  const f = (t - from) / (land - from); if (f <= 0 || f >= 1) return;
  const e = 1 - (1 - f) ** 1.3, x0 = HOME[0], y0 = low, far = Math.hypot(x - x0, y - y0), mx = lerp(x0, x, .4), my = Math.min(y0, y) - 46 - far * .26, a = (1 - e) * (1 - e), b = 2 * e * (1 - e), q = e * e;
  const z = lerp(1, clamp(h / 120, .24, 1.15), e) * smooth(f * 7), turn = Math.cos(t * 23 + x); g.save(); g.translate(a * x0 + b * mx + q * x, a * y0 + b * my + q * (y - 8)); g.rotate(lerp((x - x0) / 420, 0, smooth(f * 1.4))); g.scale(z, z); g.lineJoin = g.lineCap = 'round';
  g.beginPath(); g.moveTo(0, 20); g.quadraticCurveTo(1.5, 8, 0, 0); g.strokeStyle = c.line; g.lineWidth = 2.6; g.stroke();
  for (const side of turn > 0 ? [-1, 1] : [1, -1]) { g.save(); g.scale(side * Math.max(.12, Math.abs(turn)), 1); g.rotate(-.42); leaf(g, 25, c.lit, side * turn > 0 ? c.half : c.lit, c.line, 1.5); g.restore(); } g.restore();
}

const rgb = (x: string) => { const h = x.length === 4 ? [...x.slice(1)].map((c) => c + c).join('') : x.slice(1); return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16)); };
const mix = (a: string, b: string, k: number) => { const p = rgb(a), q = rgb(b); return `#${p.map((v, i) => Math.round(lerp(v, q[i], k)).toString(16).padStart(2, '0')).join('')}`; };

export class Wood {
  readonly trees = plant();
  /** Device pixels in a unit of the picture, and where its left upper corner lies in them; ratio: device pixels in one of the page */
  k = 1; dx = 0; dy = 0; ratio = 1;
  private far: CanvasRenderingContext2D; private back: CanvasRenderingContext2D; private front: CanvasRenderingContext2D; private tones: Tone[][] = []; private dress!: Dress; private grounds: string[] = []; private lines: string[] = []; private shade = '';
  private kept = new Map<number, { x: number; y: number; w: number; h: number; tall: number }>(); private sheet = document.createElement('canvas'); private pen = { x: 0, y: 0, row: 0 }; private rows: Tree[][] = [];
  /** The pictures that are kept. until: something grows there until that moment, and the stiff ones are painted anew in turn; leans: something leans there now; stale: it is wrong and cannot wait */
  private away = HILLS.slice(0, FAR).map(() => ({ g: document.createElement('canvas').getContext('2d')!, until: 0, leans: false, stale: true })); private turn = 0; private upright = false;

  constructor(private box: HTMLElement, far: HTMLCanvasElement, back: HTMLCanvasElement, front: HTMLCanvasElement) { this.far = far.getContext('2d')!; this.back = back.getContext('2d')!; this.front = front.getContext('2d')!; this.sort(); this.measure(); }
  private sort() { this.rows = HILLS.map((_, j) => this.trees.filter((t) => t.hill === j).sort((a, b) => a.y - b.y)); }
  measure() {
    const r = this.box.getBoundingClientRect(), ratio = (this.ratio = Math.min(2, devicePixelRatio || 1)), css = getComputedStyle(this.box), at = (n: string, or: number) => parseFloat(css.getPropertyValue(n)) || or;
    // on a phone only a part of the picture is shown: --part says how wide it is, --mid what stands in its middle
    const part = at('--part', 0), k = part ? r.width / part : Math.max(r.width / WIDE, r.height / HIGH); this.k = k * ratio;
    for (const { canvas: c } of [this.far, this.back, this.front, ...this.away.map((a) => a.g)]) { c.width = Math.round(r.width * ratio); c.height = Math.round(r.height * ratio); }
    this.dx = part ? (r.width / 2 - at('--mid', HOME[0]) * k) * ratio : 0; this.dy = (r.height - HIGH * k) * ratio; this.box.style.setProperty('--k', `${k}px`); this.box.style.setProperty('--dx', `${this.dx / ratio}px`); this.box.style.setProperty('--dy', `${this.dy / ratio}px`); this.colours();
  }
  colours() {
    const css = getComputedStyle(this.box), v = (n: string) => css.getPropertyValue(n).trim(), night = document.documentElement.dataset.theme === 'night', sky = v('--tint'), white = v(night ? '--card' : '--f-left'), line = night ? '#0b0b0c' : INK, lit = v('--l-left'), half = v('--l-right');
    this.grounds = HILLS.map((h) => mix(sky, white, h.white)); this.lines = HILLS.map((h) => mix(v('--line-2'), sky, h.haze * .7)); this.shade = night ? '#0b0b0c' : v('--line');
    const four: Tone[] = [{ lit, dim: night ? DEEP : INK, line }, { lit, dim: half, line }, { lit: v(night ? '--line-2' : '--f-top'), dim: v(night ? '--line' : '--line-2'), line }, { lit: night ? half : DEEP, dim: night ? '#2c2f0a' : INK, line }];
    this.tones = HILLS.map((h) => four.map((t) => ({ lit: mix(t.lit, sky, h.haze), dim: mix(t.dim, sky, h.haze), line: mix(t.line, sky, h.haze) }))); this.dress = { ...four[0], half, deep: four[3].lit };
    this.kept.clear(); this.sheet.width = 2048; this.sheet.height = 1024; this.pen = { x: 0, y: 0, row: 0 }; this.renew();
  }
  /** The last tree on this hill, or on any, stands up or goes at the moment t */
  until(t: number, hill?: number) { this.away.forEach((a, j) => { if (hill === undefined || j === hill) a.until = Math.max(a.until, t + settled(j)); }); }
  /** Something leans on this hill */
  bends(hill: number) { if (hill < FAR) this.away[hill].leans = true; }
  /** The far hills are other ones from one moment to the next */
  renew() { for (const a of this.away) a.stale = true; }
  /** Makes the pictures that the first n trees need, before they are wanted: a sheet that is drawn on and drawn from at the same time is slow */
  prepare(n: number) { for (const t of this.trees) if (t.n <= n && t.h <= 104) this.picture(t); }
  /** One more, where somebody pressed. It says where it stands, or nothing if that is the sky */
  add(x: number, y: number): Tree | undefined {
    let j = NEAR; while (j >= 0 && y < HILLS[j].crest(x) + 2) j--; if (j < 0) return; const hill = HILLS[j], v = clamp((y - hill.crest(x)) / hill.deep), r = dice(Math.round(x * 31 + y * 17)), q = r(), p = r();
    const t = seedling(x, y, lerp(...hill.high, v) * (.85 + r() * .3), q < .7 ? Math.floor(q * 4.2) : 4 + Math.floor(((q - .7) / .3) * 3), p < .6 ? 0 : 1, j); this.trees.push(t); this.sort(); return t;
  }

  /** The picture of such a tree on the sheet of pictures; it is made when it is asked for the first time */
  private picture(t: Tree) {
    const step = Math.round(Math.log(t.h) / Math.log(1.16)), key = ((t.hill * 8 + t.kind) * 4 + t.tone) * 64 + step; let p = this.kept.get(key); if (p) return p;
    const tall = 1.16 ** step, w = Math.ceil(tall * .66 * this.k) + 4, h = Math.ceil(tall * 1.04 * this.k) + 6, { sheet } = this; if (this.pen.x + w > sheet.width) this.pen = { x: 0, y: this.pen.y + this.pen.row, row: 0 };
    if (this.pen.y + h > sheet.height) { const old = document.createElement('canvas'); old.width = sheet.width; old.height = sheet.height; old.getContext('2d')!.drawImage(sheet, 0, 0); sheet.height *= 2; sheet.getContext('2d')!.drawImage(old, 0, 0); }
    p = { x: this.pen.x, y: this.pen.y, w, h, tall }; const g = sheet.getContext('2d')!; g.setTransform(this.k, 0, 0, this.k, p.x + w / 2, p.y + h - 4); tree(g, t.kind, tall, this.tones[t.hill][t.tone], outline(tall));
    this.pen.x += w; this.pen.row = Math.max(this.pen.row, h); this.kept.set(key, p); return p;
  }
  private stand(g: CanvasRenderingContext2D, one: Tree, t: number, breeze: number) {
    const a = t - one.from, young = a < settled(one.hill); if (a <= 0 || t >= one.till + .3) return; let s = !young ? 1 : spring(a, lerp(2.5, 1.3, one.h / 210), .56); if (t > one.till) s *= 1 - smooth((t - one.till) / .3); if (s <= .01) return;
    // thousands of them, and too small to see them lean: upright they need no transform of their own, and that is most of what a tree costs
    if (one.hill < STIFF || (!breeze && !one.lean && !young && one.h <= 104)) { if (!this.upright) { g.setTransform(1, 0, 0, 1, 0, 0); this.upright = true; } const p = this.picture(one), z = (one.h / p.tall) * s, w = p.w * z; g.drawImage(this.sheet, p.x, p.y, p.w, p.h, one.x * this.k + this.dx - w / 2, one.y * this.k + this.dy + (4 - p.h) * z, w, p.h * z); return; }
    this.upright = false; const lean = one.lean + breeze * (Math.sin(one.x * .008 - t * .9) + .6 * Math.sin(one.x * .023 + one.y * .05 - t * 1.9)) + (a < 1.8 ? .11 * Math.exp(-2.8 * a) * Math.sin(12 * a) : 0), X = one.x * this.k + this.dx, Y = one.y * this.k + this.dy;
    if (one.h > 104) { g.setTransform(this.k * s, 0, -lean * this.k * s, this.k * s, X, Y); tree(g, one.kind, one.h, this.tones[one.hill][one.tone], outline(one.h)); return; }
    const p = this.picture(one), z = (one.h / p.tall) * s; g.setTransform(z, 0, -lean * z, z, X, Y); g.drawImage(this.sheet, p.x, p.y, p.w, p.h, -p.w / 2, 4 - p.h, p.w, p.h);
  }
  private land(g: CanvasRenderingContext2D, j: number) {
    const { k } = this, { crest } = HILLS[j], x0 = -this.dx / k - 4, x1 = (g.canvas.width - this.dx) / k + 8; g.setTransform(k, 0, 0, k, this.dx, this.dy);
    g.beginPath(); for (let x = x0; x <= x1; x += 8) if (x === x0) g.moveTo(x, crest(x)); else g.lineTo(x, crest(x)); g.lineTo(x1, crest(x1)); g.lineWidth = 1.2; g.strokeStyle = this.lines[j]; g.stroke(); g.lineTo(x1, HIGH + 8); g.lineTo(x0, HIGH + 8); g.closePath(); g.fillStyle = this.grounds[j]; g.fill();
  }
  /** The whole picture at the moment t. grown: how far the first one has come, 0 to 1; stir: how much its leaves are shaken; breeze: how much everything sways */
  paint(t: number, { grown = 1, lean = 0, stir = 0, breeze = 0, copies = [] as Copy[] } = {}) {
    const { far, back, front, away, shade } = this, growing = away.filter((a, j) => j < STIFF && a.until > 0), next = growing[this.turn++ % growing.length], wipe = (g: CanvasRenderingContext2D) => { g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, g.canvas.width, g.canvas.height); }; let other = false;
    away.forEach((a, j) => {
      if (!a.stale && !a.leans && a !== next && (j < STIFF || !a.until)) return;
      wipe(a.g); this.land(a.g, j); this.upright = false; for (const one of this.rows[j]) this.stand(a.g, one, t, 0); a.stale = a.leans = false; if (t > a.until) a.until = 0; other = true;
    });
    if (other) { wipe(far); for (const a of away) far.drawImage(a.g.canvas, 0, 0); } wipe(back); wipe(front);
    for (let j = FAR; j < NEAR; j++) { this.land(back, j); for (const one of this.rows[j]) this.stand(back, one, t, breeze); }
    this.land(front, NEAR); front.fillStyle = shade;
    const lies = (x: number, y: number, r: number) => { front.beginPath(); front.ellipse(x + r * .5, y - 1, r, r * .1, 0, 0, TAU); front.fill(); };
    for (const one of this.rows[NEAR]) { const k = smooth((t - one.from) * 3) * (1 - smooth((t - one.till) * 4)); if (k > 0) lies(one.x, one.y, one.h * .3 * k); } lies(HOME[0], HOME[1], lerp(16, 60, smooth(grown)));
    front.save(); front.transform(1, 0, -lean, 1, ...HOME); first(front, grown, this.dress, (i) => breeze * 3.4 * Math.sin(t * 1.5 + i * 1.7) + stir * .5 * Math.sin(t * 21 + i * 2.3)); front.restore();
    for (const one of this.rows[NEAR]) this.stand(front, one, t, breeze); front.setTransform(this.k, 0, 0, this.k, this.dx, this.dy); for (const c of copies) fly(front, c, t, this.dress);
  }
}
