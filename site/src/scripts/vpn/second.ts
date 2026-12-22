// Eight seconds of an adapter that goes and comes back. A cursor to drag, four moments to step through, or let it run.
import { LONG, lanes, moments } from '../../data/vpn';
import { $, $$, onScreen, still } from '../util';

export function second(root: HTMLElement) {
  const range = $<HTMLInputElement>('input[type=range]', root), chart = $('.se-chart', root), says = $$('.se-say', root), list = $$('.se-moments li', root), play = $<HTMLButtonElement>('.se-play', root);
  let id = 0;
  function show(s: number) {
    chart.style.setProperty('--at', String(s / LONG)); range.value = String(s);
    lanes.forEach((l, k) => { const t = l.say(s); if (says[k].textContent !== t) says[k].textContent = t; });
    let at = -1; moments.forEach((m, k) => { if (s >= m.at - 1e-6) at = k; });
    list.forEach((e, k) => { e.classList.toggle('at', k === at); $('button', e).setAttribute('aria-pressed', String(k === at)); });
    range.setAttribute('aria-valuetext', `${s.toFixed(1)} seconds. ${lanes.map((l) => `${l.t}: ${l.say(s)}`).join('. ')}`);
  }
  const stop = () => { cancelAnimationFrame(id); id = 0; play.textContent = 'let it run'; };
  range.addEventListener('input', () => { stop(); show(+range.value); });
  $$('.se-moments button', root).forEach((b, k) => b.addEventListener('click', () => {
    stop(); const from = +range.value, to = moments[k].at, t0 = performance.now(), ms = still.matches ? 0 : 280;
    const step = (t: number) => { const u = ms ? Math.min(1, Math.max(0, t - t0) / ms) : 1; show(u < 1 ? from + (to - from) * (1 - (1 - u) ** 3) : to); id = u < 1 ? requestAnimationFrame(step) : 0; };
    id = requestAnimationFrame(step);
  }));
  play.addEventListener('click', () => {
    if (id) return stop();
    let s = 0, last = performance.now(); play.textContent = 'stop it';
    const step = (t: number) => { s += Math.min(0.05, Math.max(0, t - last) / 1000); last = t; show(Math.min(LONG, still.matches ? Math.floor(s * 2) / 2 : s)); if (s < LONG) id = requestAnimationFrame(step); else stop(); };
    id = requestAnimationFrame(step);
  });
  onScreen(chart, (v) => { if (!v && id) stop(); });
  show(+range.value);
}
