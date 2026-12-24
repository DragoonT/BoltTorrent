// The sentence that is read at the speed of the download. The marker starts when the sentence is wholly on the screen and runs evenly, as a line of 100 Mbit/s does; the megabytes run with it.
// Every line gets a marker of its own for as long as it runs, and only the edges of these move: the words are not painted anew.
import { num } from '../../i18n/t';
import { $, $$, mover, still, wake } from '../util';

export function said(root: HTMLElement) {
  const own = $$('.said-n', root).find((e) => getComputedStyle(e).display !== 'none') ?? $('.said-n', root), figure = $('b', own), whole = figure.textContent!, [, before, after] = /^(\D*)[\d.,]+(\D*)$/.exec(whole)!, long = +own.dataset.long!, mb = +own.dataset.mb!;
  if (still.matches) return void root.classList.add('done');
  const line = $('.said-line', root), words = $('span', line); let marks: Animation[] = [], t = 0;
  const draw = () => { const k = t / long; figure.textContent = k >= 1 ? whole : before + num(Math.round(mb * k)) + after; root.classList.toggle('done', k >= 1); };
  const clear = () => { marks = []; $$('.said-mark', line).forEach((e) => e.remove()); };
  /** A marker for each line as the browser has broken them, t seconds after the start */
  function lay() {
    clear(); const box = line.getBoundingClientRect(), rows = [...words.getClientRects()].map((r) => ({ r, y: r.top + r.height / 2, s: '' })), range = document.createRange(), walk = document.createTreeWalker(words, NodeFilter.SHOW_TEXT);
    while (walk.nextNode()) { const n = walk.currentNode as Text; for (let i = 0; i < n.length; i++) { range.setStart(n, i); range.setEnd(n, i + 1); const c = range.getBoundingClientRect(), y = c.top + c.height / 2; if (c.height) rows.reduce((a, b) => (Math.abs(b.y - y) < Math.abs(a.y - y) ? b : a)).s += n.data[i]; } }
    const all = rows.reduce((a, { r }) => a + r.width, 0); let gone = 0;
    for (const { r, s } of rows) {
      const e = document.createElement('i'), edge = document.createElement('div'), under = document.createElement('span'); e.className = 'said-mark'; e.dataset.live = ''; e.setAttribute('aria-hidden', 'true'); e.translate = false; under.textContent = s.trimEnd();
      Object.assign(e.style, { left: `${r.left - box.left}px`, top: `${r.top - box.top}px`, width: `${r.width}px`, height: `${r.height}px`, lineHeight: `${r.height}px` }); edge.append(under); e.append(edge); line.append(e);
      const time = { delay: (gone / all) * long * 1000, duration: (r.width / all) * long * 1000, fill: 'both' as const }; gone += r.width; marks.push(edge.animate({ transform: ['translateX(calc(-100% - 2px))', 'none'] }, time), under.animate({ transform: ['translateX(calc(100% + 2px))', 'none'] }, time));
    }
    for (const m of marks) m.currentTime = t * 1000;
  }
  const go = () => { t = 0; draw(); lay(); wake(); };
  mover(() => { if (!marks.length) return false; t = Math.min(long, Number(marks[marks.length - 1].currentTime) / 1000); draw(); if (t < long) return true; clear(); return false; });
  $('button', root).addEventListener('click', go); new ResizeObserver(() => { if (marks.length) lay(); }).observe(line);
  // it waits until all of it can be read
  const seen = new IntersectionObserver((r) => { if (!r[r.length - 1].isIntersecting) return; seen.disconnect(); setTimeout(go, 400); }, { threshold: .98, rootMargin: '0px 0px -8% 0px' }); seen.observe(line); draw();
}
