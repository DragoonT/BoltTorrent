// The same wish in two places, on one scale. It stands there as it is today: years of theirs, and of ours a hair. The scale opens until the hair is a bar with a tick at its end, and by then the dark lines have no end any more: they
// leave the screen, and only their first week can be seen. And it closes again. A press on a dark line does the same by hand.
//  0 to 1.2 the scale opens · 2 to 3.5 it closes
import { t } from '../../i18n/t';
import { $, $$, clamp, mover, still, unit, wake } from '../util';
import type { Scene } from './acts';
import { lerp, smooth } from './time';

const OPEN = 1.2, HOLD = .8, CLOSE = 1.5, DAY = 864e5;
export function wishes(root: HTMLElement, taken: () => void): Scene {
  const rows = $$('.wish', root).map((e) => ({
    e, ours: $('.wish-ours i', e), tick: $('.wish-ours svg', e), told: $('.wish-ours p', e), theirs: $<HTMLButtonElement>('.wish-theirs', e), bar: $('.wish-bar', e), days: $('.wish-days', e), day: $('.wish-day', e), end: $('.wish-end', e),
    years: $$('.wish-year', e).map((y) => ({ e: y, at: +y.dataset.at! })), long: +e.dataset.long!, all: Math.floor((Date.now() - +e.dataset.since!) / DAY) + 1, said: '',
  })), most = Math.max(...rows.map((r) => r.all));
  // z: 0 a day is 9rem, 1 the longest line is there as a whole
  let wide = 0, name = 0, day = 1, whole = 1, z = 1;
  const measure = () => { day = 9 * 16 * unit(); wide = rows[0].theirs.clientWidth; name = $('.wish-who', rows[0].e).offsetWidth; whole = (rows[0].e.clientWidth * +getComputedStyle(root).getPropertyValue('--span')) / most; };
  function draw() {
    const d = day * (whole / day) ** z, soft = 16 * unit();
    for (const r of rows) {
      const full = r.long * day, mark = Math.max(4, r.long * d), head = r.all * d, leaves = head > wide - .5;
      r.ours.style.clipPath = `inset(0 ${(full - mark).toFixed(1)}px 0 0 round ${Math.min(soft, mark / 2).toFixed(1)}px)`; r.told.style.transform = `translateX(${(mark - full).toFixed(1)}px)`; r.tick.style.opacity = String(clamp((mark / full) * 3 - 2)); r.tick.style.transform = `translateX(${(mark - full).toFixed(1)}px)`;
      r.bar.style.clipPath = leaves ? `inset(0 round ${soft}px 0 0 ${soft}px)` : `inset(0 ${(wide - head).toFixed(1)}px 0 0 round ${soft}px)`; r.end.style.transform = `translateX(${Math.min(head, wide * 2).toFixed(1)}px)`;
      r.days.style.backgroundSize = `${d.toFixed(2)}px 100%`; r.days.style.opacity = String(clamp((d - 3) / 9));
      for (const y of r.years) { const at = y.at * d, seen = at > name && at < Math.min(head, wide) - 4; y.e.style.visibility = seen ? 'visible' : 'hidden'; if (seen) y.e.style.transform = `translateX(${at.toFixed(1)}px)`; }
      // where it leaves the screen it says how far that is
      r.day.style.visibility = leaves ? 'visible' : 'hidden'; const said = leaves ? t('day {n} of {all}', { n: Math.max(1, Math.min(r.all, Math.floor(wide / d))), all: r.all }) : r.said; if (said !== r.said) r.day.textContent = r.said = said;
    }
  }
  let mine = false, from = 1, to = 1, q = 1;
  mover((dt) => { if (!mine || q >= 1) return false; q = still.matches ? 1 : Math.min(1, q + dt / (to ? CLOSE : OPEN)); z = lerp(from, to, smooth(q)); draw(); return q < 1; });
  const press = () => { if (!mine) { mine = true; taken(); to = Math.round(z); } from = z; to = 1 - to; q = 0; root.classList.toggle('near', !to); for (const r of rows) r.theirs.setAttribute('aria-pressed', String(!to)); wake(); };
  for (const r of rows) { r.theirs.disabled = false; r.theirs.addEventListener('click', press); }
  root.classList.add('runs'); measure(); new ResizeObserver(() => { measure(); draw(); }).observe(root); draw();

  const scene: Scene = () => ({ long: OPEN + HOLD + CLOSE, until: OPEN + HOLD + CLOSE * .7, end() { if (!mine) { z = 1; draw(); } }, draw(s) { z = 1 - smooth(s / OPEN) + smooth((s - OPEN - HOLD) / CLOSE); draw(); } });
  scene.once = true; return scene;
}
