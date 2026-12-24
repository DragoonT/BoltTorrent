// The sentence that is read at the speed of the download. The marker starts when the sentence is wholly on the screen and runs evenly, as a line of 100 Mbit/s does, and what has come in so far is counted beside the figures; the tick
// takes the place of that count. Every line gets a marker of its own for as long as it runs, and only the edges of these move: the words are not painted anew.
import { num } from '../../i18n/t';
import { $, $$, clamp, mover, still, wake } from '../util';
import type { Scene } from './acts';

export function said(line: HTMLElement, taken: () => void): Scene {
  const root = line.parentElement!, own = $$('.said-n', root).find((e) => getComputedStyle(e).display !== 'none') ?? $('.said-n', root), words = $('span', line), count = $('.said-now', own), long = +own.dataset.long!, mb = +own.dataset.mb!, [, before, after] = /^(\D*)[\d.,]+(\D*)$/.exec($('b', own).textContent!)!;
  let marks: { e: HTMLElement; edge: HTMLElement; under: HTMLElement; from: number; wide: number }[] = [], all = 1, now = 0;
  const clear = () => { marks.forEach((m) => m.e.remove()); marks = []; };
  /** A marker for each line as the browser has broken them */
  function lay() {
    clear(); const box = line.getBoundingClientRect(), rows = [...words.getClientRects()].map((r) => ({ r, y: r.top + r.height / 2, s: '' })), range = document.createRange(), walk = document.createTreeWalker(words, NodeFilter.SHOW_TEXT); all = 0;
    while (walk.nextNode()) { const n = walk.currentNode as Text; for (let i = 0; i < n.length; i++) { range.setStart(n, i); range.setEnd(n, i + 1); const c = range.getBoundingClientRect(), y = c.top + c.height / 2; if (c.height) rows.reduce((a, b) => (Math.abs(b.y - y) < Math.abs(a.y - y) ? b : a)).s += n.data[i]; } }
    for (const { r, s } of rows) {
      const e = document.createElement('i'), edge = document.createElement('div'), under = document.createElement('span'); e.className = 'said-mark'; e.dataset.live = ''; e.setAttribute('aria-hidden', 'true'); e.translate = false; under.textContent = s.trimEnd();
      Object.assign(e.style, { left: `${r.left - box.left}px`, top: `${r.top - box.top}px`, width: `${r.width}px`, height: `${r.height}px`, lineHeight: `${r.height}px` }); edge.append(under); e.append(edge); line.append(e); marks.push({ e, edge, under, from: all, wide: r.width }); all += r.width;
    }
  }
  /** t seconds after the start; at the end the sentence is marked for good and the markers are not needed any more */
  function draw(t: number) {
    now = t; const k = clamp(t / long), over = k >= 1; if (over) clear(); else if (!marks.length) lay();
    for (const { edge, under, from, wide } of marks) { const x = clamp(k * all - from, -2, wide) - wide; edge.style.transform = `translateX(${x.toFixed(2)}px)`; under.style.transform = `translateX(${(-x).toFixed(2)}px)`; }
    count.textContent = over || t <= 0 ? '' : before + num(Math.round(mb * k)) + after; root.classList.toggle('done', over);
  }
  if (still.matches) draw(long);
  let again = long; mover((dt) => { if (again >= long) return false; draw(again = Math.min(long, again + dt)); return again < long; });
  $('button', root).addEventListener('click', () => { taken(); draw(again = 0); wake(); }); new ResizeObserver(() => { if (marks.length) { lay(); draw(now); } }).observe(line);
  const scene: Scene = () => ({ long, until: long, draw, end: () => { if (again >= long) draw(long); } });
  scene.opens = .96; scene.once = true; return scene;
}
