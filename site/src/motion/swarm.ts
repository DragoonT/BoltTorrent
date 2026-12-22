// The signature: 333 strips on one canvas, the same ones on the whole page. Every element with [data-form] is a place where they
// lock into a shape; between two places they stream sideways, thin while they travel, and stop dead.
//
//   data-form="bolt"          the shape (src/lib/forms.ts); the element's box is where it stands
//   data-from, data-to        optional: which part of the nearest [data-track]'s pinned way the change takes (0..1)
//   data-mine                 on the shape: pieces the visitor skipped are drawn faint
//
// The canvas lies between the grounds of the sections and their content, so text always stays above the strips.
import { gsap } from 'gsap';
import { isTouch, onPage, prefersReducedMotion, scrollState } from '../engine';
import { ASPECT, N, form, held, random, type FormName, type Strip } from '../lib/forms';
import { own, owned } from './pagemap';

const LEMON = '#E4F21A', INK = '#0A0A0B', CHALK = '#F4F4F5';
const WORDS = 'h1, h2, h3, p, figcaption, .btn, .hero__word'; // what the exchanged pieces keep clear of
const TEXT = 'h1, h2, h3, p, figcaption, label, .btn, .part li'; // what a flying piece never crosses
const SPREAD = 0.85; // how far apart the first and the last piece leave

type Stop = { el: HTMLElement; name: FormName; steps: boolean; strips: Strip[]; start: number; end: number; words: HTMLElement[] };
type Words = { sec: HTMLElement; all: { el: HTMLElement; lines: [x: number, y: number, w: number, h: number][] }[] };
type Ground = { top: number; bottom: number; ink: boolean };
type Box = { x: number; y: number; w: number; h: number };

const clamp = (v: number, a = 0, b = 1) => (v < a ? a : v > b ? b : v);
const smooth = (a: number, b: number, v: number) => { const t = clamp((v - a) / (b - a)); return t * t * (3 - 2 * t); };
/** Leaves fast, brakes hard: a piece that arrives stops, it does not settle. */
const travel = (t: number) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);

// Each piece has a character of its own that it keeps on every page.
const rnd = random(333);
const rank = Float32Array.from({ length: N }, () => rnd());
const amp = Float32Array.from({ length: N }, () => 0.45 + rnd() * 0.9);
const dir = Int8Array.from({ length: N }, (_, i) => (Math.floor(i / 9) % 2 ? 1 : -1));
const pace = Float32Array.from({ length: N }, () => 0.75 + rnd() * 0.5);

const heldAir = held();

/** What the page tells the swarm: the switch of the VPN, the pictures of the window. */
export const swarm = {
  vpn: true,
  /** The visitor stopped what moves by itself. Scrolling still moves the pieces. */
  still: false,
  /** The window's picture now, and the one it changes from. */
  shot: null as HTMLImageElement | null,
  from: null as HTMLImageElement | null,
  swapAt: -1,
  show(img: HTMLImageElement) {
    if (img === this.shot) return;
    this.from = this.shot;
    this.shot = img;
    this.swapAt = this.from ? performance.now() : -1;
  },
};

/** Whether a page of the site was already opened in this visit. */
const seen = () => {
  try { const was = sessionStorage.getItem('bolt:seen'); sessionStorage.setItem('bolt:seen', '1'); return !!was; } catch { return false; }
};

export function setupSwarm() {
  onPage(() => {
    const canvas = document.getElementById('swarm') as HTMLCanvasElement | null;
    const found = [...document.querySelectorAll<HTMLElement>('[data-form]')];
    if (!canvas) return;
    const ctx = canvas.getContext('2d')!;
    if (prefersReducedMotion() || !found.length) { ctx.clearRect(0, 0, canvas.width, canvas.height); return; }

    const touch = isTouch();
    swarm.vpn = true;
    let vw = 1, vh = 1, dpr = 1, g = 0, idle = 0, spawn = 0;
    let stops: Stop[] = [];
    let grounds: Ground[] = [];
    let words: Words[] = [];
    const born = performance.now(), entrance = seen() ? 1000 : 1700; // the first screen assembles at length once a visit
    const out = new Float32Array(N).fill(-1); // when a piece left on an exchange, in seconds
    const far = new Float32Array(N); // how far it goes, and to which side
    const push = new Float32Array(N); // the wind of the pointer
    const pointer = { x: -1e4, y: -1e4, v: 0 };
    const clock = { regular: 0, air: 0, gate: 1 };

    const measure = () => {
      vw = innerWidth;
      vh = canvas.clientHeight || innerHeight;
      dpr = Math.min(touch ? 1.5 : 2, devicePixelRatio || 1);
      const w = Math.round(vw * dpr), h = Math.round(vh * dpr);
      if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
      const y0 = scrollY;
      const last = document.documentElement.scrollHeight - innerHeight;
      stops = found.filter((el) => el.offsetWidth > 0).map((el) => {
        const name = el.dataset.form as FormName;
        const r = el.getBoundingClientRect();
        const aspect = r.width / Math.max(1, r.height);
        const own = Math.abs(aspect / ASPECT[name] - 1) < 0.12;
        const track = el.closest<HTMLElement>('[data-track]');
        let start: number, end: number;
        if (track) {
          const t = track.getBoundingClientRect();
          const top = t.top + y0, way = Math.max(1, t.height - innerHeight);
          if (el.dataset.from) { start = top + way * +el.dataset.from; end = top + way * +(el.dataset.to ?? 1); }
          else { start = top - innerHeight * 0.85; end = top - innerHeight * 0.08; }
        } else {
          const top = r.top + y0;
          start = top - innerHeight * 0.98;
          end = top + Math.min(r.height, innerHeight) * 0.5 - innerHeight * 0.52;
        }
        end = Math.min(end, last - 2);
        return { el, name, steps: !!el.dataset.from, strips: form(name, own ? undefined : aspect), start: Math.min(start, end - 40), end, words: [...(el.closest('.sec')?.querySelectorAll<HTMLElement>(WORDS) ?? [])] };
      });
      grounds = [...document.querySelectorAll<HTMLElement>('[data-ground]')].map((el) => {
        const r = el.getBoundingClientRect();
        return { top: r.top + y0, bottom: r.bottom + y0, ink: el.dataset.ground === 'ink' };
      });
    };

    // Where the lines of the texts lie, each against its own element: a pinned section moves them, the lines stay in it.
    const read = () => {
      words = [...document.querySelectorAll<HTMLElement>('#main .sec')].map((sec) => ({
        sec,
        all: [...sec.querySelectorAll<HTMLElement>(TEXT)].filter((el) => el.offsetWidth > 1).map((el) => {
          const box = el.getBoundingClientRect();
          const range = document.createRange();
          range.selectNodeContents(el);
          const rects = el.classList.contains('btn') ? [box] : [...range.getClientRects()].filter((r) => r.width > 1);
          return { el, lines: rects.map((r) => [r.left - box.left, r.top - box.top, r.width, r.height] as [number, number, number, number]) };
        }),
      }));
    };
    /** Takes the flying pieces off the words: whoever reads while the page moves reads clean lines. */
    const clear = () => {
      for (const { sec, all } of words) {
        const s = sec.getBoundingClientRect();
        if (s.bottom < 0 || s.top > vh) continue;
        for (const { el, lines } of all) {
          const r = el.getBoundingClientRect();
          if (r.bottom < 0 || r.top > vh) continue;
          for (const [x, y, w, h] of lines) ctx.clearRect(r.left + x - 10, r.top + y - 1, w + 20, h + 2);
        }
      }
    };

    const goal = () => {
      const y = scrollY;
      let sum = 0;
      for (let i = 1; i < stops.length; i++) sum += clamp((y - stops[i].start) / (stops[i].end - stops[i].start));
      return sum;
    };

    const onInk = (docY: number) => {
      for (const s of grounds) if (docY >= s.top && docY < s.bottom) return s.ink;
      return false;
    };

    const place = (s: Strip, i: number, box: Box, name: FormName, o: Float64Array) => {
      let x = s.x, w = s.w;
      if (name === 'lanes') {
        const run = s.group ? clock.air : clock.regular;
        const way = (s.group ? 1 : s.row % 2 ? 1 : -1) * (0.02 + ((s.row * 7) % 5) * 0.007);
        x = ((((s.x + 0.1 + run * way) % 1.2) + 1.2) % 1.2) - 0.1;
        if (s.group && clock.gate < 1) {
          // the gate shuts: Air's pieces go back and lock, nobody is on the way out
          const hold = heldAir[i - 167];
          const k = travel(clamp((1 - clock.gate) * 1.6 - rank[i] * 0.6));
          x += (hold.x - x) * k;
          w += (hold.w - w) * k;
        }
        if (box.w < 700) { x = 0.5 + (x - 0.5) * 2; w *= 2; if (s.group && clock.gate < 1) x += (1 - clock.gate) * 0.5; } // a phone sees half of the way, at the same grain
      } else if (name === 'bar') {
        // at rest a check runs along the pieces that are here, one after the other
        const at = Math.abs(i - ((clock.regular * 90) % (owned() + 50)));
        const k = own[i] ? (at < 9 && !swarm.still ? 1 - 0.42 * (1 - at / 9) : 1) : 0.22;
        o[3] = s.h * k;
        o[0] = box.x + x * box.w; o[1] = box.y + (1 - k) * box.h; o[2] = Math.max(1, w * box.w); o[3] *= box.h; o[4] = 0; o[5] = 0;
        return;
      }
      o[0] = box.x + x * box.w;
      o[1] = box.y + s.y * box.h;
      o[2] = w * box.w;
      o[3] = s.h * box.h;
      o[4] = (s.l * box.w) / 2;
      o[5] = (s.r * box.w) / 2;
      if (name === 'lanes') { // the way ends at the edge of its box
        const a = Math.max(o[0], box.x), b = Math.min(o[0] + o[2], box.x + box.w);
        o[0] = a; o[2] = Math.max(0, b - a);
      }
    };

    const A = new Float64Array(6), B = new Float64Array(6);
    const boxOf = (s: Stop): Box => { const r = s.el.getBoundingClientRect(); return { x: r.left, y: r.top, w: r.width, h: r.height }; };
    const ready = (img: HTMLImageElement | null): img is HTMLImageElement => !!img && img.complete && img.naturalWidth > 0;

    /** One cell of the window: its slice of the picture, or two slices that push each other out while the picture changes. */
    const cell = (i: number, x: number, y: number, w: number, h: number, alpha: number, swap: number) => {
      const img = swarm.shot;
      if (!ready(img)) return;
      const c = i % 9, r = Math.floor(i / 9);
      const slice = (src: HTMLImageElement, a: number, b: number, at: number) => {
        if (b - a < 0.002) return;
        const sw = src.naturalWidth / 9, sh = src.naturalHeight / 37;
        ctx.drawImage(src, (c + a) * sw, r * sh, (b - a) * sw, sh, at, y, (b - a) * w + 0.5, h + 0.5);
      };
      ctx.globalAlpha = alpha;
      if (swap >= 1 || !ready(swarm.from)) slice(img, 0, 1, x);
      else {
        const e = travel(clamp(swap * (1 + 0.7) - rank[i] * 0.7));
        if (dir[i] > 0) { slice(img, 1 - e, 1, x); slice(swarm.from, 0, 1 - e, x + e * w); }
        else { slice(swarm.from, e, 1, x); slice(img, 0, e, x + (1 - e) * w); }
      }
      ctx.globalAlpha = 1;
    };

    /** How far a piece may slide out (its sign is the side) without running under words. 0: it stays. */
    const room = (stop: Stop, i: number, box: Box, wish: number) => {
      place(stop.strips[i], i, box, stop.name, A);
      const x0 = A[0], x1 = A[0] + A[2], y0 = A[1] - 6, y1 = A[1] + A[3] + 6;
      let left = wish, right = wish;
      for (const el of stop.words) {
        const r = el.getBoundingClientRect();
        if (r.bottom < y0 || r.top > y1 || r.width === 0) continue;
        if (r.left > x1) right = Math.min(right, r.left - x1 - 14);
        else if (r.right < x0) left = Math.min(left, x0 - r.right - 14);
        else return 0;
      }
      const d = dir[i] > 0 ? (right > 14 ? right : -left) : (left > 14 ? -left : right);
      return Math.abs(d) > 14 ? d : 0;
    };

    const heap: Record<string, number[]> = { [INK]: [], [CHALK]: [], [LEMON]: [], faint: [] };
    const cells: number[] = [];

    const tick = (_t: number, ms: number) => {
      if (!stops.length) return;
      const dt = Math.min(0.05, ms / 1000), now = performance.now(), y0 = scrollY;

      // Where the scroll wants the swarm. When the visitor stops halfway, the pieces finish the way to the nearer shape.
      let want = goal();
      idle = Math.abs(scrollState().velocity) > 0.4 ? 0 : idle + dt;
      if (idle > 0.16) want = stops[Math.min(stops.length - 1, Math.floor(want) + 1)].steps ? Math.floor(want + 0.02) : Math.round(want); // a tree is a tree up to its last copy
      if (Math.abs(want - g) > 1.6) g = want - Math.sign(want - g) * 1.2; // a long jump: no need to pass through every shape
      g += (want - g) * (1 - Math.exp(-dt * 6.5));
      if (Math.abs(want - g) < 0.0015) g = want;
      const a = Math.min(stops.length - 1, Math.floor(g)), b = Math.min(stops.length - 1, a + 1), f = g - a;

      const intro = clamp((now - born) / entrance);
      const run = swarm.still ? 0 : dt;
      clock.regular += run;
      clock.gate += ((swarm.vpn ? 1 : 0) - clock.gate) * (1 - Math.exp(-dt * (swarm.vpn ? 2.6 : 9)));
      if (Math.abs((swarm.vpn ? 1 : 0) - clock.gate) < 0.004) clock.gate = swarm.vpn ? 1 : 0;
      clock.air += run * clock.gate;

      const SA = stops[a], SB = stops[b];
      const boxA = boxOf(SA), boxB = f > 0 ? boxOf(SB) : boxA;

      // The window at rest is the real picture, sharp and selectable; the canvas steps aside.
      const swap = swarm.swapAt < 0 ? 1 : clamp((now - swarm.swapAt) / 900);
      const live = f === 0 && SA.name === 'window' && swap >= 1 && intro >= 1 && ready(swarm.shot);
      for (const s of stops) {
        if (s.name === 'window') s.el.classList.toggle('is-live', live && s === SA);
        else s.el.classList.toggle('is-held', f === 0 && s === SA);
      }

      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, vw, vh);
      pointer.v *= Math.exp(-dt * 8);
      if (live) return;
      if (f === 0 && (boxA.y > vh + 60 || boxA.y + boxA.h < -60)) return;

      // At rest a few pieces are always being exchanged, as in any swarm.
      const t = now / 1000;
      const calm = !swarm.still && idle > 0.16 && f === 0 && intro >= 1 && SA.name !== 'lanes' && SA.name !== 'window' && SA.name !== 'bar';
      spawn += calm ? dt : 0;
      while (spawn > 0.1) {
        spawn -= 0.1;
        const i = Math.floor(Math.random() * N);
        if (out[i] >= 0) continue;
        const d = room(SA, i, boxA, (0.05 + Math.random() * 0.2) * Math.min(vw, 1100));
        if (d) { out[i] = t; far[i] = d; }
      }

      for (const k in heap) heap[k].length = 0;
      cells.length = 0;
      for (let i = 0; i < N; i++) {
        const sa = SA.strips[i];
        place(sa, i, boxA, SA.name, A);
        let x = A[0], y = A[1], w = A[2], h = A[3], l = A[4], r = A[5];
        let e = 0, move = 0;
        if (f > 0) {
          place(SB.strips[i], i, boxB, SB.name, B);
          e = travel(clamp(f * (1 + SPREAD) - rank[i] * SPREAD));
          move = Math.sin(Math.PI * e);
          x += (B[0] - x) * e + dir[i] * move * vw * 0.34 * amp[i];
          y += (B[1] - y) * e;
          w += (B[2] - w) * e + move * vw * 0.05 * amp[i];
          h = Math.max(1.5, (h + (B[3] - h) * e) * (1 - 0.8 * move));
          l += (B[4] - l) * e; r += (B[5] - r) * e;
        }
        if (intro < 1) {
          const k = 1 - Math.pow(1 - clamp(intro * 1.7 - rank[i] * 0.7), 4);
          x += (dir[i] > 0 ? 1 : -1) * (1 - k) * vw * (0.7 + amp[i] * 0.5);
          w *= 1 + (1 - k) * 2.2;
          h = Math.max(1.5, h * (1 - 0.7 * (1 - k)));
          move = Math.max(move, 1 - k);
        }
        if (out[i] >= 0) {
          const q = (t - out[i]) / (2.3 * pace[i]);
          if (q >= 1) out[i] = -1;
          else {
            const d = q < 0.34 ? 1 - Math.pow(1 - q / 0.34, 3) : q < 0.6 ? 1 : 1 - travel((q - 0.6) / 0.4);
            const busy = q < 0.34 ? 1 - q / 0.34 : q < 0.6 ? 0 : Math.sin(Math.PI * ((q - 0.6) / 0.4));
            x += far[i] * d * (1 - move);
            y += h * 0.25 * busy * (1 - move); h *= 1 - 0.5 * busy * (1 - move);
          }
        }
        if (!touch) {
          if (Math.abs(pointer.v) > 0.5) {
            const dx = x + w / 2 - pointer.x, dy = (y + h / 2 - pointer.y) * 1.6;
            const near = 1 - Math.sqrt(dx * dx + dy * dy) / 170;
            if (near > 0) push[i] = clamp(push[i] + pointer.v * near * 0.22, -150, 150);
          }
          push[i] *= Math.exp(-dt * 5);
          if (SA.name !== 'window' || f > 0) x += push[i];
        }
        if (w <= 0 || y > vh + 4 || y + h < -4 || x > vw + 4 || x + w < -4) continue;

        const docY = y + h / 2 + y0;
        const dark = onInk(docY);
        const air = dark && (f < 0.5 ? SA : SB).name === 'lanes' && i >= 167;
        const lemon = dark && (SA.name === 'arrow' || SB.name === 'arrow');
        const faint = f === 0 && !own[i] && SA.el.hasAttribute('data-mine');
        heap[dark ? (air || lemon ? LEMON : CHALK) : faint ? 'faint' : INK].push(x, y, w + 0.4, h, l, r);
        if (SA.name === 'window') cells.push(i, x, y, w, h, 1 - smooth(0, 0.3, e), swap);
        else if (SB.name === 'window' && f > 0) cells.push(i, x, y, w, h, smooth(0.7, 1, e), 1);
      }
      // all strips of a colour are one path: a phone draws four of them, not 333
      for (const k in heap) {
        const o = heap[k];
        if (!o.length) continue;
        ctx.beginPath();
        for (let j = 0; j < o.length; j += 6) {
          const x = o[j], y = o[j + 1], w = o[j + 2], h = o[j + 3], l = o[j + 4], r = o[j + 5];
          if (l === 0 && r === 0) { ctx.rect(x, y, w, h); continue; }
          ctx.moveTo(x - l, y); ctx.lineTo(x + w - r, y); ctx.lineTo(x + w + r, y + h); ctx.lineTo(x + l, y + h);
          ctx.closePath();
        }
        ctx.globalAlpha = k === 'faint' ? 0.12 : 1;
        ctx.fillStyle = k === 'faint' ? INK : k;
        ctx.fill();
      }
      ctx.globalAlpha = 1;
      for (let j = 0; j < cells.length; j += 7) cell(cells[j], cells[j + 1], cells[j + 2], cells[j + 3], cells[j + 4], cells[j + 5], cells[j + 6]);
      if (f > 0 || intro < 1) clear();
    };

    const move = (e: PointerEvent) => {
      const dx = e.clientX - pointer.x;
      if (pointer.x > -9999) pointer.v = clamp(pointer.v * 0.6 + dx * 0.4, -60, 60);
      pointer.x = e.clientX; pointer.y = e.clientY;
    };

    measure();
    read();
    g = Math.round(goal());
    let late = 0;
    const again = () => { measure(); clearTimeout(late); late = window.setTimeout(read, 200); };
    const watch = new ResizeObserver(again);
    watch.observe(document.body);
    addEventListener('resize', measure);
    document.fonts?.ready.then(again);
    if (!touch) addEventListener('pointermove', move, { passive: true });
    gsap.ticker.add(tick);
    return () => {
      clearTimeout(late);
      watch.disconnect();
      removeEventListener('resize', measure);
      removeEventListener('pointermove', move);
      gsap.ticker.remove(tick);
      stops.forEach((s) => s.el.classList.remove('is-live'));
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      swarm.shot = swarm.from = null;
      swarm.swapAt = -1;
    };
  });
}
