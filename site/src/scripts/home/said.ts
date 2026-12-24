// The sentence that is read at the speed of the download. The marker starts when the sentence is wholly on the screen and runs evenly, as a line of 100 Mbit/s does (styles/home/said.css); the megabytes run with it.
import { num } from '../../i18n/t';
import { $, $$, mover, still, wake } from '../util';

export function said(root: HTMLElement) {
  const own = $$('.said-n', root).find((e) => getComputedStyle(e).display !== 'none') ?? $('.said-n', root), figure = $('b', own), whole = figure.textContent!, [, before, after] = /^(\D*)[\d.,]+(\D*)$/.exec(whole)!, long = +own.dataset.long!, mb = +own.dataset.mb!;
  if (still.matches) return void root.classList.add('done'); root.style.setProperty('--long', `${long}s`);
  let t = -1; const draw = () => { const k = Math.max(0, t / long); figure.textContent = k >= 1 ? whole : before + num(Math.round(mb * k)) + after; root.classList.toggle('done', k >= 1); };
  const go = () => { t = 0; root.classList.remove('runs'); void root.offsetWidth; root.classList.add('runs'); draw(); wake(); };
  mover((dt) => { if (t < 0 || t >= long) return false; t = Math.min(long, t + dt); draw(); return t < long; });
  $('button', root).addEventListener('click', go);
  // it waits until all of it can be read
  const seen = new IntersectionObserver((r) => { if (!r[r.length - 1].isIntersecting) return; seen.disconnect(); setTimeout(go, 400); }, { threshold: .98, rootMargin: '0px 0px -8% 0px' }); seen.observe($('.said-line', root)); draw();
}
