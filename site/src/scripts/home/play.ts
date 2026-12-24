// A film that plays while it still comes in. The button is the sun of the film: it goes over the line of pieces with the head, a day passes behind it, and the pieces that are missing in front of the head
// come first. The visitor can press it, take it by hand, or take the line; until then it plays by itself as the scene of its card.
//  .7 it is pressed · 5.7 evening, the whole film is here, and so it stays · the next time the day runs back first, and what came goes again
import { film } from '../../data/home';
import { num, t } from '../../i18n/t';
import { $, $$, clamp, mover, still, wake } from '../util';
import type { Scene } from './acts';
import { picture } from './film';
import { figure, lerp, smooth, tap } from './time';

const RATE = 23, EACH = .25, PRESS = .7, BACK = 1.1, EVENING = 133; // seconds of the film in one second, seconds for one piece, the moments of the scene, and where in the film it ends
const clock = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;

export function play(root: HTMLElement, taken: () => void): Scene {
  const cells = $$('.play-pieces i', root), head = $('.play-head', root), bar = $('.play-bar i', root), input = $<HTMLInputElement>('input', root), sky = $('.play-film', root), button = $<HTMLButtonElement>('button', sky), paint = picture($<HTMLCanvasElement>('canvas', sky));
  const had = figure($('[data-have]', root)), fast = $('[data-speed]', root), now = $('[data-time]', root), speed = fast.textContent!, count = cells.length, line = $('.play-line', root);
  const first = () => ({ have: film.have.map(Boolean), time: film.time, plays: false, comes: false, wait: 0, low: 0, moon: 0, small: 0, to: -1 });
  let s = first(), mine = false, evening = false, down = false, clocks = 0;
  const cell = () => Math.min(count - 1, Math.floor((s.time / film.long) * count)), over = () => s.time >= film.long && !s.plays;
  /** The first piece that is missing from the head on, or else the first of all */
  const wanted = () => { const i = s.have.indexOf(false, cell()); return i < 0 ? s.have.indexOf(false) : i; };

  function step(dt: number) {
    clocks += dt;
    if (s.comes) { s.wait -= dt; if (s.wait <= 0) { const i = wanted(); if (i < 0) s.comes = false; else { s.have[i] = true; s.wait = EACH; } } }
    // the film waits for a piece that is not here yet, and for its morning
    if (s.plays && s.have[cell()] && s.low < .35) { s.time = Math.min(film.long, s.time + dt * RATE); if (s.time >= film.long) s.plays = false; }
    // where the line was pressed the sun goes to, quicker than the eye
    if (s.to >= 0) { s.time += (s.to - s.time) * (1 - Math.exp(-dt * 17)); if (Math.abs(s.to - s.time) < .15) { s.time = s.to; s.to = -1; } }
    const night = over(); s.moon = clamp(s.moon + (night ? (s.low > .7 ? dt / 1.1 : 0) : -dt / .45)); s.low = clamp(s.low + (night ? dt / .9 : s.moon > .4 ? 0 : -dt / .8));
    if (mine) s.small += ((down ? 1 : 0) - s.small) * Math.min(1, dt * 22);
    return s.plays || s.comes || s.to >= 0 || (night ? s.moon < 1 : s.low > 0 || s.moon > 0) || s.small > .01 || down;
  }
  function draw() {
    const at = cell(), n = s.have.filter(Boolean).length, whole = n === count, next = whole || !s.comes ? -1 : wanted(), k = s.time / film.long, pad = line.offsetLeft;
    cells.forEach((c, i) => { c.classList.toggle('have', s.have[i]); c.classList.toggle('on', i < at || s.time >= film.long); c.classList.toggle('next', i === next); });
    const [x, y] = paint(k, { low: s.low, moon: s.moon, small: s.small, pad }), hidden = s.moon > 0 ? clamp((s.moon - .55) * 4) : 1 - clamp(s.low * 3); button.style.transform = `translate(${x.toFixed(1)}px, ${y.toFixed(1)}px) scale(${(1 - .1 * s.small).toFixed(3)})`; button.style.opacity = hidden.toFixed(2);
    head.style.transform = `translateX(${(k * (line.clientWidth || 1)).toFixed(1)}px)`; bar.style.transform = `scaleX(${n / count})`;
    had(t('{n} GB', { n: num((n / count) * film.size, 1) }), clocks); fast.textContent = whole ? '—' : speed; now.textContent = clock(s.time);
    root.classList.toggle('whole', whole); root.classList.toggle('plays', s.plays); button.setAttribute('aria-label', s.plays ? t('Pause') : t('Play'));
    input.value = String(Math.round(s.time)); input.setAttribute('aria-valuetext', `${clock(s.time)} / ${clock(film.long)}`);
  }
  let rest = 0; mover((dt) => { if (!mine) return false; const on = step(dt); draw(); rest = on ? .6 : rest - dt; return rest > 0; }); // a figure still turns when all has come
  /** From here on it is the visitor who plays */
  const take = () => { if (!mine) { mine = true; taken(); } wake(); };
  const seek = (to: number) => { take(); s.to = clamp(to, 0, film.long - .01); s.comes = s.have.includes(false); if (still.matches) { s.time = s.to; s.to = -1; s.have[cell()] = true; s.comes = false; s.low = s.moon = 0; } draw(); };
  const toggle = () => {
    take(); const again = over(); if (again) { s.time = 0; s.have = first().have; } s.plays = again || !s.plays; s.comes ||= s.have.includes(false);
    if (still.matches && s.plays) { s.have.fill(true); s.time = film.long; s.plays = s.comes = false; s.low = s.moon = 1; }
    draw();
  };
  input.addEventListener('input', () => seek(+input.value));
  // the sun can be taken by hand; if it was not moved, it was a press
  let from = 0, moved = false;
  button.addEventListener('pointerdown', (e) => { if (e.button) return; down = true; moved = false; from = e.clientX; button.setPointerCapture(e.pointerId); take(); });
  button.addEventListener('pointermove', (e) => { if (!down || (!moved && Math.abs(e.clientX - from) < 5) || over()) return; moved = true; const r = line.getBoundingClientRect(); seek(((e.clientX - r.left) / r.width) * film.long); });
  const up = () => { down = false; wake(); }; button.addEventListener('pointerup', up); button.addEventListener('pointercancel', up);
  // a press on the film does the same, as in every player: the sun may be on its way
  sky.addEventListener('click', () => { if (!moved) toggle(); moved = false; });

  new ResizeObserver(() => draw()).observe(sky);
  const scene: Scene = () => {
    const lead = evening ? BACK : 0, press = lead + PRESS, long = press + (EVENING - film.time) / RATE + 1.2; let last = lead; s = first(); evening = false;
    return { long, end() { if (!mine) { s = first(); draw(); clocks += 9; draw(); } }, draw(q) {
      if (q < lead) { const k = smooth(q / lead); s = first(); last = lead; s.time = lerp(EVENING, film.time, k); clocks += 1 / 60; const at = cell(); s.have = s.have.map((h, i) => h || i < at || k < .02); return draw(); }
      if (q < last) { last = lead; s = first(); }
      while (last < q) { const dt = Math.min(1 / 60, q - last), was = last; last += dt; if (was < press && last >= press) s.plays = s.comes = true; s.small = tap(last, press); step(dt); if (s.time >= EVENING) { s.time = EVENING; s.plays = false; } }
      evening = q >= long; draw();
    } };
  };
  scene.stays = true; scene.until = 2.8; return scene;
}
