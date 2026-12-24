// A film that plays while it still comes in: the pieces in front of the head come first, wherever the visitor puts it. Nothing moves until then.
import { film } from '../../data/home';
import { num, t } from '../../i18n/t';
import { $, $$, mover, still, wake } from '../util';

const RATE = 10, EACH = .2; // seconds of the film in one second, and seconds for one piece
const clock = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, '0')}`;

export function play(root: HTMLElement) {
  const cells = $$('.play-pieces i', root), head = $('.play-head', root), bar = $('.play-bar i', root), input = $<HTMLInputElement>('input', root), button = $<HTMLButtonElement>('button', root);
  const had = $('[data-have]', root), fast = $('[data-speed]', root), now = $('[data-time]', root), speed = fast.textContent, count = cells.length;
  let have = film.have.map(Boolean), time = film.time, plays = false, comes = false, wait = 0;
  const cell = () => Math.min(count - 1, Math.floor((time / film.long) * count));

  function draw() {
    const at = cell(), n = have.filter(Boolean).length, whole = n === count, next = whole || !comes ? -1 : wanted();
    cells.forEach((c, i) => { c.classList.toggle('have', have[i]); c.classList.toggle('on', i < at || time >= film.long); c.classList.toggle('next', i === next); });
    head.style.left = `${(time / film.long) * 100}%`; bar.style.width = `${(n / count) * 100}%`;
    had.textContent = t('{n} GB', { n: num((n / count) * film.size, 1) }); fast.textContent = whole ? '—' : speed; now.textContent = clock(time);
    root.classList.toggle('whole', whole); root.classList.toggle('plays', plays); button.setAttribute('aria-label', plays ? t('Pause') : t('Play'));
    input.value = String(Math.round(time)); input.setAttribute('aria-valuetext', `${clock(time)} / ${clock(film.long)}`);
  }
  /** The first piece that is missing from the head on, or else the first of all */
  const wanted = () => { const i = have.indexOf(false, cell()); return i < 0 ? have.indexOf(false) : i; };
  mover((dt) => {
    if (comes) { wait -= dt; if (wait <= 0) { const i = wanted(); if (i < 0) comes = false; else { have[i] = true; wait = EACH; } } }
    // the film waits for a piece that is not here yet
    if (plays && have[cell()]) { time = Math.min(film.long, time + dt * RATE); if (time >= film.long) plays = false; }
    draw();
    return plays || comes;
  });
  button.addEventListener('click', () => {
    if (!plays && time >= film.long) { time = 0; have = film.have.map(Boolean); }
    plays = !plays; comes ||= have.includes(false);
    if (still.matches && plays) { have.fill(true); time = film.long; plays = comes = false; }
    draw(); wake();
  });
  input.addEventListener('input', () => { time = +input.value; comes = have.includes(false); if (still.matches) { have[cell()] = true; comes = false; } draw(); wake(); });
}
