// The first days of the program go by. The chart stands there finished; "now" runs back over it to the first hour, and then forward again from the left: the requests begin at their hour and run along with it, and each version that it reaches drops into its place and takes the ones it brought.
// The visitor can take it by hand and go to any hour; let go, it returns to the end.
//  0 to .6 back · .85 to 1.9 the days before anybody asked for anything · to 4.4 the others, slower · 4.7 it is gone, and everything stands
import { lang } from '../../i18n/t';
import { $, $$, clamp, Glide, mover, still, wake } from '../util';
import type { Scene } from './acts';
import { smooth } from './time';

const BACK = .6, BEGIN = .85, LONG = 3.5, EARLY = .5; // the first half of the days goes by in a third of the time
/** How far "now" is: one speed, then another, and no jerk between them */
const way = (k: number) => { const a = EARLY / .3, b = (1 - EARLY) / .7, q = .06, s = clamp((k - .3 + q) / (2 * q)); return k <= 0 ? 0 : k < .3 - q ? a * k : k > .3 + q ? EARLY + b * (k - .3) : a * (.3 - q) + 2 * q * (a * s + ((b - a) * s * s) / 2); };
export function pace(root: HTMLElement, taken: () => void): Scene {
  const from = +root.dataset.from!, to = +root.dataset.to!, chart = $('.pace-chart', root), inside = $('.pace-in', chart), line = $('.pace-now', chart), when = $('[data-when]', chart), v = $('[data-v]', chart), what = $('[data-what]', chart), many = $('[data-many]', chart);
  const asks = $$('.pace-asks li', chart).map((e) => ({ e, a: +e.dataset.a!, b: +e.dataset.b!, k: -1 })), versions = $$('.pace-versions li', chart).map((e) => ({ e, at: +e.dataset.at!, v: $('b', e).textContent!, t: $('span', e).textContent!, n: $('i', e)?.textContent ?? '', on: true })), END = to + (to - from) * .01;
  const date = new Intl.DateTimeFormat(lang === 'en' ? 'en-GB' : document.documentElement.lang, { month: 'long', day: 'numeric', timeZone: 'UTC' });
  let said = versions.length - 1, day = when.textContent!, quick = false;
  /** New words come up from behind the edge of the old ones */
  const say = (e: HTMLElement, s: string, wait = 0) => { if (e.textContent === s) return; e.textContent = s; if (!still.matches && !quick) e.animate({ transform: ['translateY(70%)', 'none'], clipPath: ['inset(0 0 100%)', 'inset(-10% 0 -20%)'] }, { duration: 340, delay: wait, easing: 'cubic-bezier(.16,1,.3,1)', fill: 'backwards' }); };
  function show(now: number, seen = true) {
    for (const r of asks) { const k = clamp((now - r.a) / (r.b - r.a)); if (k === r.k) continue; r.k = k; r.e.style.setProperty('--k', k.toFixed(4)); r.e.classList.toggle('yet', now < r.a); r.e.classList.toggle('goes', k < 1); }
    versions.forEach((x) => { const on = now >= x.at; if (on !== x.on) { x.on = on; x.e.classList.toggle('yet', !on); } });
    const i = versions.reduce((n, x, j) => (now >= x.at ? j : n), -1); if (i !== said) { said = i; say(v, i < 0 ? '\u00a0' : versions[i].v); say(what, i < 0 ? '\u00a0' : versions[i].t, 50); const n = versions[i]?.n; many.parentElement!.classList.toggle('none', !n); if (n) many.textContent = n; }
    const d = date.format(clamp(now, from, versions[versions.length - 1].at)); if (d !== day) when.textContent = day = d;
    line.style.visibility = seen ? 'visible' : 'hidden'; line.style.transform = `translateX(${(((now - from) / (to - from)) * inside.clientWidth).toFixed(1)}px)`;
  }
  const rest = () => show(END, false);

  /* By hand */
  const hand = new Glide(1, 16); let mine = false, over = false;
  const place = (e: PointerEvent) => { const r = inside.getBoundingClientRect(); if (!mine) { mine = true; taken(); hand.jump(1); } over = true; chart.classList.add('held'); hand.to = clamp((e.clientX - r.left) / r.width, .003, 1); if (still.matches) { hand.jump(hand.to); show(from + hand.v * (to - from)); } else wake(); };
  const leave = () => { if (!over) return; over = false; chart.classList.remove('held'); hand.to = (END - from) / (to - from); if (still.matches) rest(); else wake(); };
  mover((dt) => { if (!mine) return false; const goes = hand.step(dt); if (!goes && !over) { rest(); return false; } show(from + hand.v * (to - from)); return goes; });
  chart.addEventListener('pointermove', (e) => { if (e.pointerType === 'mouse' ? e.movementX || e.movementY || over : e.buttons) place(e); }); chart.addEventListener('pointerdown', (e) => { place(e); if (e.pointerType !== 'mouse') chart.setPointerCapture(e.pointerId); });
  chart.addEventListener('pointerleave', leave); chart.addEventListener('pointerup', (e) => { if (e.pointerType !== 'mouse') leave(); }); chart.addEventListener('pointercancel', leave);

  const scene: Scene = () => ({ long: BEGIN + LONG + .3, until: BEGIN + LONG, end() { if (!mine) rest(); }, draw(t) { const k = (t - BEGIN) / LONG, back = 1 - smooth(t / BACK); quick = back > 0; show(back > 0 ? from + (to - from) * back : k < 0 ? from - 1 : from + (to - from) * Math.min(1.02, way(k)), k < 1.02); } });
  return scene;
}
