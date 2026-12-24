// How little memory it takes. The tile of the program stands there large; then it gets as small as it is, and what it lay on comes out from under it: the squares of a laptop's memory, one for a hundred torrents.
// White ones are what this very page takes. Whoever comes back to it sees a thousand torrents fly out of the switch into it, and it is two squares and a half.
//  .1 the tile · .75 to 1.55 it shrinks into its square · the others come out from under it and around it · 2.1 the squares of this page · 3 all is there    after that: .95 "1,000" is pressed · to 2.9 they fly in · 4.85 "100" · 6 as before
import { num } from '../../i18n/t';
import { $, $$, clamp, mover, narrow, still, wake } from '../util';
import type { Scene } from './acts';
import type { Way } from './pointer';
import { lerp, smooth, spring, tap, thud } from './time';

// where the tile has its square, and where those of the page begin
const COLS = 30, ROWS = 14, AT = [4, 6], PAGE = () => (narrow.matches ? [4, 10] : [15, 9]), EMPTY = '#27272b', LEMON = '#e4f21a', INK = '#0a0a0b', WHITE = '#f2f2f0', GAP = .16;
const HEAD = 'M265.4.85a2.9 2.9 0 0 1 2-.85h61.9a2.9 2.9 0 0 1 2.1.85l7.5 7.56a2.9 2.9 0 0 1 .9 2.05v8.72a2.07 2.07 0 0 1-2.1 2.07H259a2.07 2.07 0 0 1-2-2.07v-8.72a2.9 2.9 0 0 1 .8-2.05zM282.2 30.7a1.85 1.85 0 0 1 1.7-1.3h35.9a1.85 1.85 0 0 1 1.8 2.4l-7.2 24a1.1 1.1 0 0 0 1.1 1.4h9.9a1.85 1.85 0 0 1 1.3 3.2l-46 40.4a1.67 1.67 0 0 1-2.7-1.7l7.9-26.3a1.1 1.1 0 0 0-1.1-1.4h-12.3a1.85 1.85 0 0 1-1.8-2.4z';
/** A number between 0 and 1 for each torrent, always the same one */
const dice = (i: number) => { const x = Math.sin(i * 127.1 + 11.7) * 43758.5453; return x - Math.floor(x); };

export function room(card: HTMLElement, taken: () => void): Scene {
  const field = $('.room-field', card), figure = $('[data-mb]', card), inputs = $$<HTMLInputElement>('input', card), c = document.createElement('canvas'), g = c.getContext('2d')!, bolt = new Path2D(HEAD), mb = inputs.map((i) => +i.dataset.mb!), counts = inputs.map((i) => +i.value), HOME = counts[1], ONE = mb[1], page = +card.dataset.page! / ONE, label = $('.room-page', field);
  c.setAttribute('aria-hidden', 'true'); card.prepend(c); card.classList.add('drawn');
  let W = 0, H = 0, X = 0, Y = 0, C = 1, from: [number, number][] = [], hot: [number, number] | undefined, glow = 0;
  const measure = () => {
    const r = card.getBoundingClientRect(), f = field.getBoundingClientRect(), k = Math.min(2.5, devicePixelRatio || 1); W = r.width; H = r.height; X = f.left - r.left; Y = f.top - r.top; C = f.width / COLS;
    c.width = Math.round(W * k); c.height = Math.round(H * k); c.style.width = `${W}px`; c.style.height = `${H}px`; g.setTransform(k, 0, 0, k, 0, 0);
    from = inputs.map((i) => { const b = i.nextElementSibling!.getBoundingClientRect(); return [b.left - r.left + b.width / 2, b.top - r.top + b.height / 2]; });
  };
  const square = (x: number, y: number, s: number, r: number) => { g.beginPath(); g.roundRect(x, y, s, s, r); g.fill(); };
  /** The memory that this many torrents take, on the straight lines between what was measured */
  const takes = (n: number) => { const i = Math.max(1, counts.findIndex((x) => n <= x)); return lerp(mb[i - 1], mb[i], (n - counts[i - 1]) / (counts[i] - counts[i - 1])); };

  /** open: the moment of the opening, 9 when it is over; n: how many torrents are in; fly: those on their way, each with how far it has come, and out of which button */
  function paint(open: number, n: number, fly: [i: number, k: number][] = [], button = 2, bump = 0) {
    g.clearRect(0, 0, W, H); const s = C * (1 - GAP), side = ROWS * C, [cx, cy] = AT, [px, py] = PAGE(), k = smooth((open - .75) / .8), grown = spring(open - .1, 1.7, .72);
    // the tile: large at the left, then in its square
    const size = lerp(side * Math.min(1, grown), s, k), tx = lerp(X + (side - size) / 2 * (k ? 0 : 1), X + (cx + GAP) * C, k), ty = lerp(Y + (side - side * Math.min(1, grown)) / 2, Y + (cy + GAP) * C, k);
    const used = takes(n) / ONE, own1 = Math.sqrt(Math.min(1, used));
    for (let q = 0; q < ROWS; q++) for (let p = 0; p < COLS; p++) {
      const x = X + (p + GAP) * C, y = Y + (q + GAP) * C, own = q === cy && p > cx && p < cx + 4 ? clamp(used - (p - cx)) : 0, white = q === py && p >= px && p < px + page ? clamp(page - (p - px)) * smooth((open - 2.1 - (p - px) * .09) / .3) : 0; if (p === cx && q === cy && own1 > .99) continue;
      // under the tile a square comes out when its edge has gone by; the others follow in a ring from it
      let a = 1; if (open < 5) { const under = p < ROWS; if (under && x + s > tx + 1 && x < tx + size - 1 && y + s > ty + 1 && y < ty + size - 1) continue; const d = Math.hypot(p - ROWS / 2, q - ROWS / 2); a = under ? smooth((open - .85) / .4) : spring(open - .95 - (d - 7) * .034, 2.3, .74); if (a <= 0) continue; }
      const z = s * a, o = (s - z) / 2; g.fillStyle = EMPTY;
      if (hot && glow > .01) { const l = glow * Math.max(0, 1 - Math.hypot(x + s / 2 - hot[0], y + s / 2 - hot[1]) / (C * 4.5)); if (l > 0) { const v = Math.round(39 + 52 * l * l); g.fillStyle = `rgb(${v},${v},${v + 4})`; } }
      square(x + o, y + o, z, z * .18);
      for (const [k, c] of [[own, LEMON], [white, WHITE]] as const) if (k > 0) { g.save(); g.beginPath(); g.rect(x, y, s * k, s); g.clip(); g.fillStyle = c; square(x, y, s, s * .18); g.restore(); }
    }
    // those on their way: out of the button, along each other, into the square that is being filled
    if (fly.length) {
      g.fillStyle = LEMON; const [bx, by] = from[button], ex = X + (cx + Math.min(4, used) - .5) * C, ey = Y + (cy + .5) * C, far = Math.hypot(ex - bx, ey - by), dot = Math.max(1.6, C * .1);
      for (const [i, f] of fly) { const e = f * f * (3 - 2 * f), u = dice(i) - .5, v = dice(i + 500) - .5, mx = lerp(bx, ex, .62) + u * far * .16, my = Math.max(by, ey) + far * (.1 + .3 * v), a = (1 - e) * (1 - e), b = 2 * e * (1 - e), q = e * e; g.globalAlpha = Math.min(1, f * 9, (1 - f) * 14); g.fillRect(a * (bx + u * 22) + b * mx + q * ex - dot / 2, a * (by + v * 8) + b * my + q * ey - dot / 2, dot, dot); }
      g.globalAlpha = 1;
    }
    // an empty list is not even one square
    const full = size * lerp(1, own1, k), big = full * (1 + bump), at = [tx + (size - full) / 2, ty + (size - full) / 2]; g.fillStyle = LEMON; square(at[0] - (big - full) / 2, at[1] - (big - full) / 2, big, big * .18);
    g.save(); g.translate(at[0] + full * .204, at[1] + full * .14); g.scale(full * .00715, full * .00715); g.translate(-256.95, 0); g.fillStyle = INK; g.fill(bolt); g.restore();
    const said = num(Math.round(takes(n))); if (figure.textContent !== said) figure.textContent = said;
    const here = smooth((open - 2.25) / .45); label.style.clipPath = here < 1 ? `inset(0 ${((1 - here) * 100).toFixed(1)}% 0 0)` : '';
  }

  /** `n` torrents on their way since q seconds: how many are there, and where the others are */
  const DUE = 1.25, WAY = .78;
  const swarm = (q: number, n: number): [arrived: number, fly: [number, number][]] => { const many = Math.min(n, 1000), due = DUE * Math.sqrt(many / 1000), fly: [number, number][] = []; let there = 0; for (let i = 0; i < many; i++) { const f = (q - (i / many) * due) / WAY; if (f >= 1) there++; else if (f > 0) fly.push([i, f]); } return [n * (there / many), fly]; };
  const lasts = (n: number) => DUE * Math.sqrt(Math.min(n, 1000) / 1000) + WAY + .05;

  /* The visitor's own hand on the switch */
  let mine = false, now = HOME, goal = HOME, had = HOME, q = 9, button = 2;
  const choose = (i: number) => { goal = counts[i]; had = now; q = 0; button = i; wake(); };
  mover((dt) => {
    const lit = hot && !still.matches ? 1 : 0; glow += (lit - glow) * Math.min(1, dt * 14); const warm = Math.abs(lit - glow) > .01 || (lit > 0 && moved); moved = false;
    if (!mine) { if (warm && rest) paint(9, HOME); return warm && rest; }
    const all = Math.abs(goal - had); q += dt; if (!all || q > lasts(all)) { now = goal; paint(9, now); return warm; }
    // those that go out take the same way back
    const [there, fly] = swarm(q, all); if (goal > had) { now = had + there; paint(9, now, fly, button, .1 * Math.exp(-6 * q)); } else { now = had - there; paint(9, now, fly.map(([i, f]) => [i, 1 - f]), Math.max(1, counts.indexOf(had))); }
    return true;
  });
  let moved = false, rest = false;
  inputs.forEach((input, i) => input.addEventListener('change', () => { if (!mine) { mine = true; taken(); measure(); } if (still.matches) { now = goal = counts[i]; paint(9, now); } else choose(i); }));
  field.addEventListener('pointermove', (e) => { if (e.pointerType !== 'mouse') return; const r = card.getBoundingClientRect(); hot = [e.clientX - r.left, e.clientY - r.top]; moved = true; wake(); }); field.addEventListener('pointerleave', () => { hot = undefined; wake(); });
  new ResizeObserver(() => { measure(); if (rest || mine) paint(9, now); }).observe(card);
  if (still.matches) { rest = true; measure(); paint(9, HOME); }

  const scene: Scene = ({ point, far, times }) => {
    if (!times) { rest = false; measure(); return { long: 3, until: 2.6, end() { if (!mine) { rest = true; paint(9, HOME); } }, draw(t) { paint(t, HOME); } }; }
    const IN = .95, OUT = IN + 3.9, [, some, many] = inputs.map((i) => i.nextElementSibling as HTMLElement), more = counts[2] - HOME; rest = false; measure();
    const on = (e: HTMLElement, fx = .6): [number, number] => { const r = card.getBoundingClientRect(), b = e.getBoundingClientRect(); return [b.left - r.left + b.width * fx, b.top - r.top + b.height * .72]; };
    const way: Way = [[IN - 1.15, ...far(.62, 1.12)], [IN - .16, ...on(many), .95, .16], [IN + 1.5, ...far(.4, 1.15), 1, -.2], [OUT - .16, ...on(some), .9, .18], [OUT + 1.35, ...far(.5, 1.12), .95, -.2]];
    const set = (i: number) => { if (!inputs[i].checked) inputs[i].checked = true; };
    return { long: OUT + 2.2, until: OUT + 1.35, end() { if (!mine) { rest = true; set(1); inputs.forEach((i) => (i.nextElementSibling as HTMLElement).style.removeProperty('transform')); paint(9, HOME); } }, draw(t) {
      const a = t - IN, b = t - OUT; set(a > 0 && b < 0 ? 2 : 1);
      many.style.transform = `scale(${1 - .07 * tap(t, IN)})`; some.style.transform = `scale(${1 - .07 * tap(t, OUT)})`;
      if (b > 0) { const [gone, fly] = swarm(b, more); paint(9, counts[2] - gone, fly.map(([i, f]) => [i, 1 - f])); }
      else if (a > 0) { const [there, fly] = swarm(a, more); paint(9, HOME + there, fly, 2, .16 * clamp(fly.length / 60) + thud(t, IN + 2.05, 0, .05)); }
      else paint(9, HOME);
      point(t, narrow.matches ? [[0, 0, 0], [0, 0, 0]] : way, [IN, OUT]);
    } };
  };
  scene.opens = .45; return scene;
}

