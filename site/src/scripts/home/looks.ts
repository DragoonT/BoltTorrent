// The window in its two looks, light and dark. The one that is chosen is laid over the last one from the top.
import { fill } from '../../app/lazy';
import { $, $$, narrow, onScreen, still } from '../util';

type Side = 'light' | 'dark';
/** On a phone the window is cut off and its buttons are too small for a finger, so there it is a picture and does not answer */
export const asPicture = (root: HTMLElement) => { const set = () => $$('.app', root).forEach((a) => { a.inert = narrow.matches; }); narrow.addEventListener('change', set); set(); };

export function looks(root: HTMLElement) {
  const box = $('.both', root), wins = $$('.win', box), sheet = (): Side => (document.documentElement.dataset.theme === 'night' ? 'dark' : 'light');
  const chosen = (name: string) => $<HTMLInputElement>(`input[name=${name}]:checked`, root).value;
  let turn = 0;
  async function show() {
    const me = ++turn, next = wins.find((w) => w.dataset.view === chosen('look'))!, old = wins.find((w) => w.classList.contains('on'))!, side = chosen('side') as Side, empty = next.hasAttribute('data-lazy');
    if (empty) next.dataset.side = side;
    await fill(next).catch(() => {}); const app = $('.app', next); if (!app || me !== turn) return;
    app.inert = narrow.matches; if (next === old && (empty || app.dataset.side === side)) return;
    // light and dark are the same window, so a copy of it stays below for a moment
    const below = next === old ? (old.cloneNode(true) as HTMLElement) : old;
    const land = () => { if (below !== old) below.remove(); if (me === turn) wins.forEach((w) => { w.classList.toggle('on', w === next); w.classList.remove('over'); w.inert = w !== next; }); };
    if (below !== old) { below.setAttribute('aria-hidden', 'true'); below.inert = true; next.before(below); }
    app.dataset.side = side; next.classList.add('on', 'over');
    if (!still.matches) await next.animate({ clipPath: ['inset(0 0 100% 0)', 'inset(0)'] }, { duration: 260, easing: 'cubic-bezier(.3,0,.1,1)' }).finished.catch(() => {});
    land();
  }
  const follow = () => { $<HTMLInputElement>(`input[name=side][value=${sheet()}]`, root).checked = true; if (!wins[0].hasAttribute('data-lazy')) void show(); };
  $$('fieldset', root).forEach((f) => f.addEventListener('change', () => void show()));
  addEventListener('side', follow); follow(); asPicture(box);
  const near = onScreen(box, (on) => { if (on) { near.disconnect(); void show(); } }, '80% 0px');
}
