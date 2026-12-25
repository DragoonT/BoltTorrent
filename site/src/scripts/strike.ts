// The bolt of the name is what this site moves with. Where something is pointed at, pressed or put in its place, it strikes: a flash with the edge of a lightning, a jolt, and a few shards that fly off.
import { $$, still } from './util';

const NS = 'http://www.w3.org/2000/svg';
/** Shards that fly from a place of the screen, in its pixels. to: the direction they leave in, in degrees (0 right, -90 up); wide: how far they spread; far: how far they get */
export function shards(x: number, y: number, { n = 6, to = -90, wide = 130, far = 46, size = 13, fill = '#e4f21a', line = '#131215' } = {}) {
  if (still.matches) return;
  const svg = document.createElementNS(NS, 'svg'); svg.setAttribute('class', 'shards'); svg.setAttribute('aria-hidden', 'true'); svg.style.left = `${x + scrollX}px`; svg.style.top = `${y + scrollY}px`; const all: Promise<unknown>[] = [];
  for (let i = 0; i < n; i++) {
    const a = to - wide / 2 + (wide * (i + .5)) / n + ((i * 37) % 11) - 5, r = far * (.62 + ((i * 53) % 40) / 100), s = size * (.7 + ((i * 29) % 50) / 100), p = document.createElementNS(NS, 'path');
    p.setAttribute('d', `M0 ${-.26 * s}L${s} 0L0 ${.26 * s}L${-.3 * s} 0z`); p.setAttribute('fill', fill); p.setAttribute('stroke', line); p.setAttribute('stroke-width', '1.5'); p.setAttribute('stroke-linejoin', 'round'); svg.append(p);
    all.push(p.animate([{ transform: `rotate(${a}deg) translateX(4px) scale(1)` }, { transform: `rotate(${a}deg) translateX(${r}px) scale(1, .7)`, offset: .55 }, { transform: `rotate(${a}deg) translateX(${r * 1.18}px) scale(0)` }], { duration: 300 + (i % 3) * 45, easing: 'cubic-bezier(.1,.75,.3,1)', fill: 'both' }).finished);
  }
  document.body.append(svg); void Promise.allSettled(all).then(() => svg.remove());
}

/** A button is struck where the pointer comes in (styles/strike.css): --x is the place, --w how far the flash has to run from there */
export function strikes(root: ParentNode = document) {
  $$('.btn', root).forEach((b) => b.addEventListener('pointerenter', (e) => {
    if (e.pointerType !== 'mouse') return; const r = b.getBoundingClientRect(), x = Math.min(r.width - 14, Math.max(14, e.clientX - r.left));
    b.style.setProperty('--x', `${x}px`); b.style.setProperty('--w', `${Math.max(x, r.width - x) + 28}px`);
    if (b.matches('.solid, .files .btn')) { shards(r.left + x, r.top + 2, { n: 4, far: 26, size: 9, wide: 120 }); shards(r.left + x, r.bottom - 2, { n: 3, far: 20, size: 8, to: 90, wide: 100 }); }
  }));
}

/** The bolt has gone into the name: its letters are thrown aside and come back, the near ones first, and the whole of it shakes. at: how long until it hits */
export function impact(sign: SVGSVGElement, at = 0, all: Animation[] = []) {
  if (still.matches) return all; const bolt = sign.querySelector<SVGPathElement>('.pull path')!;
  $$<SVGPathElement>('.letter', sign as unknown as ParentNode).forEach((l, i) => {
    const near = Math.abs(i - 3.5), way = i < 4 ? -1 : 1, push = Math.max(1.5, 17 - near * 3.1), up = push * (i % 2 ? .75 : .45), put = (k: number, h: number, r: number) => `translate(${(way * push * k).toFixed(1)}px, ${(-up * h).toFixed(1)}px) rotate(${(way * push * r).toFixed(2)}deg)`;
    all.push(l.animate([{ transform: 'none', easing: 'cubic-bezier(.05,.8,.3,1)' }, { transform: put(1, 1, .55), offset: .2, easing: 'cubic-bezier(.5,0,.8,.6)' }, { transform: put(-.12, 0, -.1), offset: .5, easing: 'ease-out' }, { transform: put(.05, .16, .05), offset: .7, easing: 'ease-in-out' }, { transform: 'none' }], { duration: 620, delay: at + near * 20, composite: 'add' }));
  });
  all.push(sign.animate([{ translate: '0 0' }, { translate: '0 9px' }, { translate: '0 -4px' }, { translate: '0 2px' }, { translate: '0 0' }], { duration: 300, delay: at, easing: 'ease-out' }));
  // it glows as a lightning does: on, off, on
  all.push(bolt.animate([{ fill: '#fff' }, { fill: '#fff', offset: .18 }, { fill: '#8d970a', offset: .2 }, { fill: '#8d970a', offset: .38 }, { fill: '#fff', offset: .4 }, { fill: '#e4f21a' }], { duration: 380, delay: at }));
  setTimeout(() => { const r = sign.getBoundingClientRect(), k = r.width / 735.93, x = r.left + 298 * k; if (r.bottom < 0 || r.top > innerHeight) return; shards(x, r.top + 8 * k, { n: 9, far: 105 * k, size: 20 * k, wide: 165 }); shards(x - 12 * k, r.top + 94 * k, { n: 4, far: 70 * k, size: 15 * k, wide: 150 }); }, at);
  return all;
}
