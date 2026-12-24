// Two lines for each wish, from the moment somebody wrote it down, and a day is as long on both. They run at one speed: ours stops where the wish came true, the other one leaves the screen. Then the scale gets
// smaller, until the longest line is there from its beginning to today: the years come together, and what was a bar of ours is a hair. So it stays. A press on a dark line goes the way back, and again.
//  0 the first line, .22 the next · .5 ours is there · 4.6 the others leave the screen · 6 to 8.2 the scale
import { t } from '../../i18n/t';
import { $, $$, clamp, mover, onScreen, still, unit, wake } from '../util';
import { lerp, smooth } from './time';

/** Seconds for a day, the seconds between two rows, how long the lines run beyond the edge, and how long the scale takes */
const EACH = .5, NEXT = .22, BEYOND = 1.3, ZOOM = 2.2, DAY = 864e5;
export function wishes(root: HTMLElement) {
  if (still.matches) return;
  const rows = $$('.wish', root).map((e, i) => ({
    e, ours: $('.wish-ours i', e), tick: $('.wish-ours svg', e), told: $('.wish-ours p', e), theirs: $<HTMLButtonElement>('.wish-theirs', e), bar: $('.wish-bar', e), days: $('.wish-days', e), day: $('.wish-day', e), end: $('.wish-end', e),
    years: $$('.wish-year', e).map((y) => ({ e: y, at: +y.dataset.at! })), long: +e.dataset.long!, all: Math.floor((Date.now() - +e.dataset.since!) / DAY) + 1, x: -(i * NEXT) / EACH, said: '',
  })), most = Math.max(...rows.map((r) => r.all));
  // z: 0 a day is 9rem, 1 the longest line is there as a whole
  let on = false, goes = false, wide = 0, name = 0, day = 1, whole = 1, z = 0, from = 0, to = 0, q = ZOOM, beyond = 0, mine = false;
  const measure = () => { day = 9 * 16 * unit(); wide = rows[0].theirs.clientWidth; name = $('.wish-who', rows[0].e).offsetWidth; whole = (rows[0].e.clientWidth * +getComputedStyle(root).getPropertyValue('--span')) / most; };
  function draw() {
    const d = day * (whole / day) ** z, near = 1 - smooth(z * 2.5), far = smooth(z * 1.4), soft = 16 * unit();
    for (const r of rows) {
      const { x } = r, gone = Math.max(0, x - wide / day) * near, full = r.long * day, had = clamp(x / r.long) * r.long * d, mark = x > 0 ? Math.max(4, had) : 0, head = Math.max(0, (lerp(x, r.all, far) - gone) * d);
      r.e.classList.toggle('done', x >= r.long); r.ours.style.clipPath = `inset(0 ${(full - mark).toFixed(1)}px 0 0 round ${Math.min(soft, mark / 2).toFixed(1)}px)`; r.told.style.transform = `translateX(${(Math.min(full, mark) - full).toFixed(1)}px)`; r.tick.style.opacity = String(clamp((d * r.long) / full * 3 - 2)); r.tick.style.transform = `translateX(${(mark - full).toFixed(1)}px)`;
      r.bar.style.clipPath = head < wide - .5 ? `inset(0 ${(wide - head).toFixed(1)}px 0 0 round ${Math.min(soft, head / 2).toFixed(1)}px)` : `inset(0 round ${soft}px 0 0 ${soft}px)`; r.end.style.transform = `translateX(${head.toFixed(1)}px)`; r.end.style.opacity = String(clamp(z * 5 - 1));
      r.days.style.backgroundSize = `${d.toFixed(2)}px 100%`; r.days.style.backgroundPositionX = `${(-(gone % 1) * d).toFixed(1)}px`; r.days.style.opacity = String(clamp((d - 3) / 9));
      for (const y of r.years) { const at = (y.at - gone) * d, seen = at > name && at < Math.min(head, wide) - 4; y.e.style.visibility = seen ? 'visible' : 'hidden'; if (seen) y.e.style.transform = `translateX(${at.toFixed(1)}px)`; }
      r.day.style.opacity = String(1 - clamp(z * 9)); const n = clamp(Math.ceil(x), 1, r.all), said = t('day {n} of {all}', { n, all: r.all }); if (said !== r.said) r.day.textContent = r.said = said;
    }
    root.classList.toggle('whole', to === 1); for (const r of rows) r.theirs.setAttribute('aria-pressed', String(to === 1));
  }
  mover((dt) => {
    if (!on || !goes) return false;
    if (z < 1) for (const r of rows) r.x = Math.min(r.all, r.x + dt / EACH);
    if (!mine && !to && rows.every((r) => r.x * day > wide) && (beyond += dt) > BEYOND) { to = 1; from = 0; q = 0; }
    if (q < ZOOM) { q = Math.min(ZOOM, q + dt); z = lerp(from, to, smooth(q / ZOOM)); }
    draw(); return z < 1 || q < ZOOM;
  });
  for (const r of rows) { r.theirs.disabled = false; r.theirs.addEventListener('click', () => { mine = true; goes = true; from = z; to = to ? 0 : 1; q = 0; for (const x of rows) x.x = Math.max(x.x, x.long); wake(); }); }
  measure(); root.classList.add('runs'); new ResizeObserver(() => { measure(); draw(); }).observe(root);
  // whoever sees it when the page opens finds it as it is in the end
  if (root.getBoundingClientRect().top < innerHeight) { z = to = 1; goes = true; for (const r of rows) r.x = wide / day; }
  draw(); onScreen(root, (v) => { on = v; wake(); }); const first = new IntersectionObserver((r) => { if (!r[r.length - 1].isIntersecting) return; first.disconnect(); goes = true; wake(); }, { rootMargin: '0px 0px -30% 0px' }); first.observe(root);
}
