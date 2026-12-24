// The window in its two looks, light and dark. The torrents are the same ones: when the look changes, each name flies from its old place to its new one while the window around it is changed from the top.
// Light and dark open in a circle from the button that was pressed.
import { fill } from '../../app/lazy';
import { $, $$, narrow, onScreen, snap, still } from '../util';

type Side = 'light' | 'dark';
/** On a phone the window is cut off and its buttons are too small for a finger, so there it is a picture and does not answer */
export const asPicture = (root: HTMLElement) => { const set = () => $$('.app', root).forEach((a) => { a.inert = narrow.matches; }); narrow.addEventListener('change', set); set(); };

/** Where the name of each torrent stands, in the window's own pixels */
const names = (win: HTMLElement) => {
  const app = $('.app', win), a = app.getBoundingClientRect(), k = a.width / app.offsetWidth, list = $('.c-table, .a-list', app).getBoundingClientRect();
  return new Map($$('[data-id]', app).flatMap((r) => { const e = $('.c-row .nm > span:last-child, .a-row .nm > b', r), b = e.getBoundingClientRect(); return b.bottom > list.bottom ? [] : [[r.dataset.id!, { e, x: (b.left - a.left) / k, y: (b.top - a.top + b.height / 2) / k, size: parseFloat(getComputedStyle(e).fontSize) }] as const]; }));
};
/** What stands behind it: the ground of its row, or of the list */
const ground = (e: HTMLElement | null): string => { const c = e && getComputedStyle(e).backgroundColor; return !c || /, 0\)$/.test(c) ? (e ? ground(e.parentElement) : 'none') : c; };
/** The names on their way, on a pane of their own above both windows, each on the ground it will stand on. Answers with when they have landed */
function fly(old: HTMLElement, next: HTMLElement) {
  const from = names(old), to = names(next), pane = document.createElement('div'), app = document.createElement('div'); pane.className = 'win on fly'; pane.setAttribute('aria-hidden', 'true'); app.className = $('.app', next).className.replace('live', ''); app.dataset.side = $('.app', next).dataset.side; pane.append(app); next.parentElement!.append(pane);
  const all = [...to].flatMap(([id, b], i) => {
    const a = from.get(id); if (!a) return []; const e = document.createElement('b'); e.textContent = b.e.textContent; const s = getComputedStyle(b.e); e.style.font = s.font; e.style.fontFeatureSettings = s.fontFeatureSettings; e.style.background = ground(b.e); app.append(e); a.e.style.visibility = b.e.style.visibility = 'hidden';
    const at = (p: { x: number; y: number }, k: number) => `translate(${p.x.toFixed(1)}px, ${p.y.toFixed(1)}px) translateY(-50%) scale(${k.toFixed(3)})`, way = e.animate({ transform: [at(a, a.size / b.size), at(b, 1)] }, { duration: 520, delay: i * 22, easing: 'cubic-bezier(.5,0,.1,1)', fill: 'both' });
    return [way.finished.catch(() => {}).then(() => { a.e.style.removeProperty('visibility'); b.e.style.removeProperty('visibility'); e.remove(); })];
  });
  return Promise.all(all).then(() => pane.remove());
}

export function looks(root: HTMLElement, touched: () => void) {
  const box = $('.both', root), wins = $$('.win', box), sheet = (): Side => (document.documentElement.dataset.theme === 'night' ? 'dark' : 'light');
  const chosen = (name: string) => $<HTMLInputElement>(`input[name=${name}]:checked`, root);
  let turn = 0;
  async function show() {
    const me = ++turn, next = wins.find((w) => w.dataset.view === chosen('look').value)!, old = wins.find((w) => w.classList.contains('on'))!, side = chosen('side').value as Side, empty = next.hasAttribute('data-lazy');
    if (empty) next.dataset.side = side;
    await fill(next).catch(() => {}); const app = $('.app', next); if (!app || me !== turn) return;
    app.inert = narrow.matches; if (next === old && (empty || app.dataset.side === side)) return;
    // light and dark are the same window, so a copy of it stays below for a moment
    const below = next === old ? (old.cloneNode(true) as HTMLElement) : old; $$('.fly', box).forEach((f) => f.remove());
    const land = () => { if (below !== old) below.remove(); if (me === turn) wins.forEach((w) => { w.classList.toggle('on', w === next); w.classList.remove('over'); w.inert = w !== next; }); };
    if (below !== old) { below.setAttribute('aria-hidden', 'true'); below.inert = true; next.before(below); }
    app.dataset.side = side; next.classList.add('on', 'over');
    if (still.matches) return land();
    if (next !== old) { const there = fly(old, next); await next.animate({ clipPath: ['inset(0 0 100% 0)', 'inset(0)'] }, { duration: 460, easing: snap }).finished.catch(() => {}); land(); return there; }
    const b = $('span', chosen('side').parentElement!).getBoundingClientRect(), a = box.getBoundingClientRect(), x = b.left + b.width / 2 - a.left, y = b.top + b.height / 2 - a.top, far = Math.hypot(Math.max(x, a.width - x), a.height - y);
    await next.animate({ clipPath: [`circle(${Math.max(0, -y).toFixed(0)}px at ${x.toFixed(0)}px ${y.toFixed(0)}px)`, `circle(${far.toFixed(0)}px at ${x.toFixed(0)}px ${y.toFixed(0)}px)`] }, { duration: 560, easing: 'cubic-bezier(.45,0,.2,1)' }).finished.catch(() => {});
    land();
  }
  const follow = () => { $<HTMLInputElement>(`input[name=side][value=${sheet()}]`, root).checked = true; if (!wins[0].hasAttribute('data-lazy')) void show(); };
  $$('fieldset', root).forEach((f) => f.addEventListener('change', () => { touched(); void show(); }));
  addEventListener('side', follow); follow(); asPicture(box);
  const near = onScreen(box, (on) => { if (on) { near.disconnect(); void show(); } }, '80% 0px');
}
