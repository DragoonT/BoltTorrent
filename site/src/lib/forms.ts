// The 333 pieces and every shape they lock into. Pure geometry: the canvas (src/motion/swarm.ts) and the stills drawn on
// the server (src/components/Still.astro) read the same strips.
//
// A strip is a parallelogram in its anchor's box, 0..1 both ways: x, y the top left corner at the middle of its slant,
// w, h its size, l and r how far the left and the right end lean over the strip's height (fractions of the box's width).
export const N = 333; // 3 x 3 x 37

export type Strip = { x: number; y: number; w: number; h: number; l: number; r: number; row: number; group: number };
export type FormName = 'bolt' | 'peers' | 'window' | 'lanes' | 'sprout' | 'tree' | 'grove' | 'forest' | 'taiga' | 'bar' | 'arrow' | 'lost' | 'lock' | 'lens' | 'chart' | 'panes';

/** The boxes' own proportions, width by height. The scenery and the lanes take the shape of their stage instead. */
export const ASPECT: Record<FormName, number> = {
  bolt: 76 / 96, peers: 1, window: 1684 / 1055, lanes: 2.4, sprout: 2.4, tree: 2.4, grove: 2.4, forest: 2.4, taiga: 2.4,
  bar: 24, arrow: 0.8, lost: 1.9, lock: 1, lens: 1, chart: 1.3, panes: 1.3,
};

export function random(seed: number) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Cuts a length into n parts of uneven size. */
function parts(n: number, rnd: () => number, uneven = 0.75) {
  const w = Array.from({ length: n }, () => 1 - uneven / 2 + rnd() * uneven);
  const sum = w.reduce((a, b) => a + b, 0);
  return w.map((v) => v / sum);
}

type Span = { a: number; b: number; l?: number; r?: number };
/** Fills the spans of one row with n strips, the wider span taking more of them. */
function fill(spans: Span[], n: number, y: number, h: number, row: number, rnd: () => number, group = 0): Strip[] {
  // more spans than strips: the narrowest are left out
  if (spans.length > n) spans = [...spans].sort((p, q) => q.b - q.a - (p.b - p.a)).slice(0, n).sort((p, q) => p.a - q.a);
  const total = spans.reduce((s, p) => s + (p.b - p.a), 0);
  let left = n;
  const out: Strip[] = [];
  spans.forEach((s, k) => {
    const rest = spans.length - 1 - k;
    const want = rest ? Math.round(((s.b - s.a) / total) * n) : left;
    const m = Math.max(1, Math.min(want, left - rest));
    left -= m;
    let x = s.a;
    const l = s.l ?? 0, r = s.r ?? 0;
    parts(m, rnd).forEach((p, i, all) => {
      const w = p * (s.b - s.a);
      const at = (v: number) => l + (r - l) * ((v - s.a) / Math.max(1e-6, s.b - s.a));
      out.push({ x, y, w, h, l: i ? at(x) : l, r: i === all.length - 1 ? r : at(x + w), row, group });
      x += w;
    });
  });
  return out;
}

// ---------------------------------------------------------------- the mark (tools/brand/bolt.py, a field of 100)

function bolt(): Strip[] {
  const rnd = random(12);
  const X = (v: number) => (v - 12) / 76;
  const Y = (v: number) => (v - 2) / 96;
  const out: Strip[] = [];
  const lean = -0.3; // the shank steps left as it falls
  for (let i = 0; i < 8; i++) {
    const p = 19.5 / 8, y = 2 + i * p, mid = y + p * 0.4;
    const cut = Math.max(0, 8.5 - (mid - 2));
    const k = cut > 0 ? (p * 0.8) / 76 : 0;
    out.push(...fill([{ a: X(12 + cut), b: X(88 - cut), l: -k, r: k }], 9, Y(y), (p * 0.8) / 96, i, rnd));
  }
  for (let i = 0; i < 29; i++) {
    const p = 69 / 29, y = 29 + i * p, h = p * 0.8, mid = y + h / 2;
    const a = 35.5 + lean * (mid - 29) + (mid > 67.5 ? 15 : 0);
    const tip = (98 - mid) / (98 - 54.5);
    const b = mid < 54.5 ? 72 + lean * (mid - 29) : 29.8 + (79.35 - 29.8) * tip;
    const kl = (lean * h) / 76, kr = mid < 54.5 ? kl : (-((79.35 - 29.8) / (98 - 54.5)) * h) / 76;
    out.push(...fill([{ a: X(a), b: X(Math.max(b, a + 0.4)), l: kl, r: kr }], 9, Y(y), h / 96, 8 + i, rnd));
  }
  return out;
}

// ---------------------------------------------------------------- nine peers, each with a part of the file

function peers(): Strip[] {
  const rnd = random(7);
  const out: Strip[] = [];
  const size = 0.29, step = (1 - size) / 2;
  for (let p = 0; p < 9; p++) {
    const ox = (p % 3) * step, oy = Math.floor(p / 3) * step;
    for (let r = 0; r < 9; r++) {
      const n = r === 2 ? 5 : 4;
      const slots = parts(n * 2 + 1, rnd, 1.7);
      let x = r % 2 ? 0 : -slots[0];
      const scale = size;
      slots.forEach((w, i) => {
        if (i % 2) out.push({ x: ox + Math.max(0, x) * scale, y: oy + (r / 9) * size, w: w * scale, h: (size / 9) * 0.72, l: 0, r: 0, row: r + Math.floor(p / 3) * 9, group: p });
        x += w;
      });
    }
  }
  return out;
}

// ---------------------------------------------------------------- the window, 37 rows of 9

function window_(): Strip[] {
  return Array.from({ length: N }, (_, i) => {
    const row = Math.floor(i / 9);
    return { x: (i % 9) / 9, y: row / 37, w: 1 / 9, h: 1 / 37, l: 0, r: 0, row, group: 0 };
  });
}

// ---------------------------------------------------------------- two networks: 167 pieces of the regular one, 166 of Air

/** The upper band and the lower band of the stage, in fractions of its height. */
export const BANDS = [{ y: 0, h: 0.36 }, { y: 0.64, h: 0.36 }];
function lanes(): Strip[] {
  const rnd = random(31);
  const out: Strip[] = [];
  BANDS.forEach((band, g) => {
    const total = g ? 166 : 167;
    for (let r = 0; r < 9; r++) {
      const n = Math.floor(total / 9) + (r < total % 9 ? 1 : 0);
      const slots = parts(n * 2, rnd, 1.6);
      let x = 0;
      for (let i = 0; i < n; i++) {
        out.push({ x: x * 1.2 - 0.1, y: band.y + (r / 9) * band.h, w: slots[i * 2] * 1.2, h: (band.h / 9) * 0.62, l: 0, r: 0, row: r, group: g });
        x += slots[i * 2] + slots[i * 2 + 1];
      }
    }
  });
  return out;
}
/** Air's pieces when the VPN is gone: one closed block at the left, nothing on its way out. */
export function held(): Strip[] {
  const rnd = random(5);
  const out: Strip[] = [];
  for (let r = 0; r < 9; r++) {
    const n = Math.floor(166 / 9) + (r < 166 % 9 ? 1 : 0);
    out.push(...fill([{ a: 0, b: 0.2 }], n, BANDS[1].y + (r / 9) * BANDS[1].h, (BANDS[1].h / 9) * 0.62, r, rnd, 1));
  }
  return out;
}

// ---------------------------------------------------------------- what a torrent grows into

type Shape = (y: number) => Span[]; // spans at height y (0 the top, 1 the ground), in units of the plant's own height

/** The spans of a drawing given by "is this point inside", looked at across one row. */
const scan = (inside: (x: number, y: number) => boolean, from: number, to: number): Shape => (y) => {
  const spans: Span[] = [];
  const steps = 240, d = (to - from) / steps;
  let open: Span | null = null;
  for (let i = 0; i <= steps; i++) {
    const x = from + i * d;
    if (inside(x, y)) { if (open) open.b = x + d; else spans.push((open = { a: x, b: x + d })); } else open = null;
  }
  return spans.length ? spans : [{ a: -d, b: d }];
};

/**
 * A plant of `rows` rows standing on the ground. `pitch` is the height of a row in the box: plants side by side share it, so the
 * rows of two crowns that overlap fall on each other.
 */
function plant(shape: Shape, cx: number, rows: number, pitch: number, aspect: number, per: number, rnd: () => number): Strip[] {
  const out: Strip[] = [];
  const height = rows * pitch;
  for (let i = 0; i < rows; i++) {
    const spans = shape((i + 0.4) / rows).map((s) => ({ a: cx + (s.a * height) / aspect, b: cx + (s.b * height) / aspect }));
    out.push(...fill(spans, per, 1 - (rows - i) * pitch, pitch * 0.78, 60 - rows + i, rnd));
  }
  return out;
}

const sproutShape = scan((x, up) => {
  const y = 0.2 + up * 0.8;
  const bend = 0.05 * Math.sin((y - 0.4) * 2.6);
  if (y > 0.5 && Math.abs(x - bend) < 0.022 + Math.max(0, y - 0.9) * 0.14) return true;
  // a leaf: from where it leaves the stem, along its own axis, widest a little before the middle
  const leaf = (ox: number, oy: number, angle: number, len: number, wide: number) => {
    const dx = x - ox, dy = oy - y;
    const u = (dx * Math.cos(angle) + dy * Math.sin(angle)) / len;
    const v = (-dx * Math.sin(angle) + dy * Math.cos(angle)) * (Math.cos(angle) > 0 ? 1 : -1);
    return u > 0 && u < 1 && Math.abs(v - 0.035 * Math.sin(Math.PI * u)) < wide * Math.sin(Math.PI * Math.pow(u, 0.75));
  };
  return leaf(0.005, 0.56, 0.62, 0.62, 0.15) || leaf(0.02, 0.68, 2.6, 0.52, 0.13);
}, -0.6, 0.7);

type Circle = [x: number, y: number, r: number];
const crown = (circles: Circle[], trunk: number, from: number) => scan((x, y) =>
  circles.some(([cx, cy, r]) => (x - cx) ** 2 + (y - cy) ** 2 < r * r) || (y > from && Math.abs(x) < trunk * (0.8 + Math.max(0, y - 0.9) * 8)), -0.6, 0.6);
const broad = crown([[0, 0.25, 0.25], [-0.2, 0.33, 0.2], [0.21, 0.32, 0.19], [-0.27, 0.47, 0.16], [0.28, 0.46, 0.155], [-0.1, 0.52, 0.18], [0.11, 0.53, 0.17]], 0.05, 0.6);
const round = crown([[0, 0.26, 0.26], [-0.08, 0.42, 0.235], [0.09, 0.41, 0.225]], 0.042, 0.6);

/** A conifer of n tiers, each wider than the one above. */
const conifer = (tiers: number, wide: number, foot = 0.9): Shape => (y) => {
  if (y > foot) return [{ a: -0.035, b: 0.035 }];
  const t = (y / foot) * tiers, k = Math.floor(t);
  const half = wide * ((k * 0.55 + (t - k) * 1.05 + 0.1) / (tiers * 0.55 + 0.6));
  return [{ a: -half, b: half }];
};

const sprout = (aspect: number) => plant(sproutShape, 0.47, 37, Math.min(0.8, aspect * 0.9) / 37, aspect, 9, random(3));
const tree = (aspect: number) => plant(broad, 0.5, 37, Math.min(1, aspect * 1.1) / 37, aspect, 9, random(4));
function grove(aspect: number): Strip[] {
  const rnd = random(8);
  const pitch = Math.min(1, aspect * 0.9) / 44;
  const spread = Math.min(0.4, (0.56 * 44 * pitch) / aspect);
  return [[0.5 - spread, 33], [0.5, 44], [0.5 + spread * 0.92, 34]].flatMap(([cx, rows]) => plant(round, cx, rows, pitch, aspect, 3, rnd));
}
function forest(aspect: number): Strip[] {
  const rnd = random(21);
  const pitch = Math.min(1, aspect * 0.85) / 46;
  const wide = Math.min(1, 3 / aspect) * 0.9;
  return [33, 41, 31, 43, 29, 46, 34, 44, 32].flatMap((rows, i) =>
    plant(conifer(4, 0.2 + rnd() * 0.04), 0.5 + ((i - 4) / 9) * wide + (rnd() - 0.5) * 0.015, rows, pitch, aspect, 1, rnd));
}
function taiga(aspect: number): Strip[] {
  const rnd = random(17);
  // 27 trees whose heights add up to 333 rows: two ridges and some disorder
  const rows = Array.from({ length: 27 }, (_, i) => Math.round(12.3 + 3 * Math.sin(i * 0.62 + 0.2) + (i % 2 ? 2.4 : -2.4) + (rnd() - 0.5) * 2));
  for (let k = 0, sum = 0; (sum = rows.reduce((a, b) => a + b, 0)) !== N; k++) rows[(k * 7) % 27] += sum > N ? -1 : 1;
  const pitch = Math.min(1, 0.45 + aspect * 0.25) / 19;
  const wide = Math.min(0.17, 0.09 + aspect * 0.02);
  return rows.flatMap((n, i) => plant(conifer(1, wide, 1), (i + 0.5) / 27 + (rnd() - 0.5) * 0.012, n, pitch, aspect, 1, rnd));
}

// ---------------------------------------------------------------- the rest

function bar(): Strip[] {
  return Array.from({ length: N }, (_, i) => ({ x: i / N, y: 0, w: 0.72 / N, h: 1, l: 0, r: 0, row: 0, group: 0 }));
}

/** An arrow onto a tray: the download page. */
function arrow(): Strip[] {
  const rnd = random(9);
  const out: Strip[] = [];
  for (let i = 0; i < 37; i++) {
    const p = 1 / 40.5;
    const y = i < 31 ? i * p : (i + 3.5) * p;
    const h = p * 0.8;
    let s: Span;
    if (i < 15) s = { a: 0.36, b: 0.64 };
    else if (i < 31) { const t = (i - 15 + 0.4) / 16; const half = 0.46 * (1 - t); const k = (0.46 / 16) * 0.8; s = { a: 0.5 - half, b: 0.5 + half, l: k, r: -k }; }
    else s = { a: 0, b: 1 };
    out.push(...fill([s], 9, y, h, i, rnd));
  }
  return out;
}

/** 404, the page that is not in the torrent. */
function lost(): Strip[] {
  const rnd = random(44);
  const out: Strip[] = [];
  const d = 0.3, gap = 0.05, s = 0.092;
  for (let i = 0; i < 37; i++) {
    const t = (i + 0.4) / 37;
    const four = (x: number): Span[] => {
      if (t < 0.62) {
        if (t > 0.5) return [{ a: x, b: x + d }];
        return [{ a: x, b: x + s }, { a: x + d - s - 0.02, b: x + d - 0.02 }];
      }
      return t < 0.72 ? [{ a: x, b: x + d }] : [{ a: x + d - s - 0.02, b: x + d - 0.02 }];
    };
    const zero: Span[] = t < 0.17 || t > 0.83 ? [{ a: d + gap, b: 2 * d + gap }] : [{ a: d + gap, b: d + gap + s }, { a: 2 * d + gap - s, b: 2 * d + gap }];
    out.push(...fill([...four(0), ...zero, ...four(2 * (d + gap))], 9, i / 37, 0.8 / 37, i, rnd));
  }
  return out;
}

/** A drawing of 37 rows of 9, given by its spans at each height. */
function rows37(shape: (t: number, row: number) => Span[], seed: number): Strip[] {
  const rnd = random(seed);
  return Array.from({ length: 37 }, (_, i) => fill(shape((i + 0.4) / 37, i), 9, i / 37, 0.8 / 37, i, rnd)).flat();
}
const lockShape = scan((x, y) => {
  if (y > 0.42) return x > 0.08 && x < 0.92 && !(Math.hypot(x - 0.5, y - 0.62) < 0.075 || (Math.abs(x - 0.5) < 0.032 && y > 0.62 && y < 0.82));
  const d = y > 0.29 ? Math.abs(x - 0.5) : Math.hypot(x - 0.5, y - 0.29);
  return d < 0.29 && d > 0.165;
}, 0, 1);
const lensShape = scan((x, y) => {
  const d = Math.hypot(x - 0.39, y - 0.39);
  if (d < 0.39 && d > 0.265) return true;
  const along = (x - 0.39 + (y - 0.39)) / Math.SQRT2, off = (x - y) / Math.SQRT2;
  return along > 0.37 && along < 0.86 && Math.abs(off) < 0.075;
}, 0, 1);
const lock = () => rows37(lockShape, 61);
const lens = () => rows37(lensShape, 62);
function chart(): Strip[] {
  const tall = [0.3, 0.44, 0.38, 1, 0.52, 0.34, 0.6, 0.48, 0.78];
  return rows37((t) => tall.flatMap((v, i) => (1 - t < v ? [{ a: i / 9 + 0.012, b: (i + 1) / 9 - 0.012 }] : [])), 63);
}
/** The program's window: a title bar, a sidebar, rows of a list. */
function panes(): Strip[] {
  const long = [0.94, 0.8, 0.88, 0.7, 0.92, 0.76, 0.84];
  return rows37((_t, i) => (i < 4 ? [{ a: 0, b: 1 }] : i < 6 ? [{ a: 0, b: 0.25 }] : (i - 6) % 5 < 3 ? [{ a: 0, b: 0.25 }, { a: 0.31, b: long[Math.floor((i - 6) / 5)] }] : [{ a: 0, b: 0.25 }]), 64);
}

const make: Record<FormName, (aspect: number) => Strip[]> = { bolt, peers, window: window_, lanes, sprout, tree, grove, forest, taiga, bar, arrow, lost, lock, lens, chart, panes };
const cache = new Map<string, Strip[]>();

/** The strips of a shape for a box of this proportion (rounded, so that a drag of the window's edge does not rebuild it each frame). */
export function form(name: FormName, aspect = ASPECT[name]): Strip[] {
  const key = `${name}:${aspect.toFixed(1)}`;
  let strips = cache.get(key);
  if (!strips) {
    strips = make[name](Math.max(0.3, aspect));
    if (strips.length !== N) throw new Error(`${name} has ${strips.length} pieces, not ${N}`);
    cache.set(key, strips);
  }
  return strips;
}

/** The strips as one SVG path in a box of `width` by `height`. */
export function toPath(strips: Strip[], width: number, height: number, only?: (s: Strip) => boolean) {
  const n = (v: number) => +v.toFixed(2);
  return strips.filter((s) => !only || only(s)).map((s) => {
    const x = s.x * width, w = s.w * width, y = s.y * height, h = s.h * height, l = (s.l * width) / 2, r = (s.r * width) / 2;
    return `M${n(x - l)} ${n(y)}L${n(x + w - r)} ${n(y)}L${n(x + w + r)} ${n(y + h)}L${n(x + l)} ${n(y + h)}Z`;
  }).join('');
}
