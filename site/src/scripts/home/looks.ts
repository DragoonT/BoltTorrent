// The window in its two looks, light and dark. The torrents are the same ones: when the look changes, each line of the list goes from its old place to its new one, folded to a strip in the table and open in the list,
// while the window around them is changed from the top. Light and dark open in a circle from the button that was pressed. The one that is seen lives.
import { fill } from '../../app/lazy';
import { $, $$, narrow, onScreen, snap, still } from '../util';
import { beat } from './beat';

type Side = 'light' | 'dark';
/** On a phone the window is cut off and its buttons are too small for a finger, so there it is a picture and does not answer */
export const asPicture = (root: HTMLElement) => { const set = () => $$('.app', root).forEach((a) => { a.inert = narrow.matches; }); narrow.addEventListener('change', set); set(); };

/** Where each torrent stands in a window, in its own pixels: its line, and the middle of its name */
const lines = (win: HTMLElement) => {
  const app = $('.app', win), a = app.getBoundingClientRect(), k = a.width / app.offsetWidth, list = $('.c-table, .a-list', app).getBoundingClientRect();
  return new Map($$('[data-id]', app).flatMap((e) => { const r = e.getBoundingClientRect(), n = $('.nm > span:last-child, .nm > b', e).getBoundingClientRect(); return r.bottom > list.bottom + 1 ? [] : [[e.dataset.id!, { e, x: (r.left - a.left) / k, y: (r.top - a.top) / k, w: r.width / k, h: r.height / k, nx: (n.left - a.left) / k, ny: (n.top - a.top + n.height / 2) / k }] as const]; }));
};
/** What stands behind it: the ground of its row, or of the list */
const ground = (e: HTMLElement | null): string => { const c = e && getComputedStyle(e).backgroundColor; return !c || /, 0\)$/.test(c) ? (e ? ground(e.parentElement) : 'none') : c; };
const STRIP = 25, WIPE = 120, WAY = 460;
/** The lines on their way, on a pane of their own above both windows. Where the room between them grows, the last one goes first, so none has to pass another, and they leave almost together: what comes from the top
 * finds the place empty. Answers with when they have landed */
function fly(old: HTMLElement, next: HTMLElement) {
  const opens = next.dataset.view === 'tablo', list = lines(opens ? next : old), table = lines(opens ? old : next), from = $('.app', opens ? next : old), pane = document.createElement('div'), app = document.createElement('div');
  pane.className = 'win on fly'; pane.setAttribute('aria-hidden', 'true'); app.className = from.className.replace(/\blive\b|\balive\b/g, ''); app.dataset.side = $('.app', next).dataset.side; pane.append(app); next.parentElement!.append(pane);
  const both = [...list].filter(([id]) => table.has(id)), hide = [...list.values(), ...table.values()].map((r) => r.e); hide.forEach((e) => { e.style.visibility = 'hidden'; });
  const all = both.map(([id, a], i) => {
    const c = table.get(id)!, e = a.e.cloneNode(true) as HTMLElement, dx = c.nx - a.nx, dy = c.ny - a.ny, top = Math.max(0, a.ny - a.y - STRIP / 2), px = (v: number) => `${Math.max(0, v).toFixed(1)}px`;
    e.style.cssText = `position:absolute;left:${a.x}px;top:${a.y}px;width:${a.w}px;height:${a.h}px;background:${ground(a.e)}`; app.append(e);
    // in the table it is as high as its name, and ends where the table begins on the left
    const left = c.x - a.x - dx, low = px(a.h - top - STRIP), strip = `inset(${px(top)} 0px ${low} ${px(left)})`, gone = `inset(${px(top)} ${opens ? px(a.w - Math.max(0, left)) : '0px'} ${low} ${opens ? px(left) : '100%'})`, there = `translate(${dx.toFixed(1)}px, ${dy.toFixed(1)}px)`;
    const way: Keyframe[] = [{ transform: there, clipPath: gone, easing: 'ease-out' }, { transform: there, clipPath: strip, easing: 'cubic-bezier(.5,0,.1,1)', offset: WIPE / (WIPE + WAY) }, { transform: 'none', clipPath: 'inset(0px 0px 0px 0px)' }];
    if (!opens) { way.reverse(); way[1].offset = WAY / (WIPE + WAY); way[0].easing = 'cubic-bezier(.5,0,.1,1)'; way[1].easing = 'ease-in'; way[2].easing = undefined; }
    const wait = opens ? (both.length - 1 - i) * 7 : i * 17, run = e.animate(way, { duration: WIPE + WAY, delay: wait, fill: 'both' });
    if (!opens) setTimeout(() => c.e.style.removeProperty('visibility'), wait + WAY); // the line of the table is under the strip that is wiped off
    return run.finished.catch(() => {}).then(() => { if (opens) a.e.style.removeProperty('visibility'); e.remove(); });
  });
  return Promise.all(all).then(() => { hide.forEach((e) => e.style.removeProperty('visibility')); pane.remove(); });
}

export function looks(root: HTMLElement, touched: () => void) {
  const box = $('.both', root), wins = $$('.win', box), sheet = (): Side => (document.documentElement.dataset.theme === 'night' ? 'dark' : 'light'), seconds = new Map<HTMLElement, () => void>();
  const chosen = (name: string) => $<HTMLInputElement>(`input[name=${name}]:checked`, root);
  let turn = 0;
  async function show() {
    const me = ++turn, next = wins.find((w) => w.dataset.view === chosen('look').value)!, old = wins.find((w) => w.classList.contains('on'))!, side = chosen('side').value as Side, empty = next.hasAttribute('data-lazy');
    if (empty) next.dataset.side = side;
    const second = await fill(next, true).catch(() => undefined), app = $('.app', next); if (second) seconds.set(next, second); if (!app || me !== turn) return;
    app.inert = narrow.matches; if (next === old && (empty || app.dataset.side === side)) return;
    // light and dark are the same window, so a copy of it stays below for a moment
    const below = next === old ? (old.cloneNode(true) as HTMLElement) : old; $$('.fly', box).forEach((f) => f.remove());
    const land = () => { if (below !== old) below.remove(); if (me === turn) wins.forEach((w) => { w.classList.toggle('on', w === next); w.classList.remove('over'); w.inert = w !== next; }); };
    if (below !== old) { below.setAttribute('aria-hidden', 'true'); below.inert = true; next.before(below); }
    app.dataset.side = side; next.classList.add('on', 'over');
    if (still.matches) return land();
    if (next !== old) { const there = fly(old, next); await next.animate({ clipPath: ['inset(0 0 100% 0)', 'inset(0)'] }, { duration: 430, delay: next.dataset.view === 'tablo' ? 200 : 100, easing: snap, fill: 'backwards' }).finished.catch(() => {}); land(); return there; }
    const b = $('span', chosen('side').parentElement!).getBoundingClientRect(), a = box.getBoundingClientRect(), x = b.left + b.width / 2 - a.left, y = b.top + b.height / 2 - a.top, far = Math.hypot(Math.max(x, a.width - x), a.height - y);
    await next.animate({ clipPath: [`circle(${Math.max(0, -y).toFixed(0)}px at ${x.toFixed(0)}px ${y.toFixed(0)}px)`, `circle(${far.toFixed(0)}px at ${x.toFixed(0)}px ${y.toFixed(0)}px)`] }, { duration: 560, easing: 'cubic-bezier(.45,0,.2,1)' }).finished.catch(() => {});
    land();
  }
  const follow = () => { $<HTMLInputElement>(`input[name=side][value=${sheet()}]`, root).checked = true; if (!wins[0].hasAttribute('data-lazy')) void show(); };
  $$('fieldset', root).forEach((f) => f.addEventListener('change', () => { touched(); void show(); }));
  addEventListener('side', follow); follow(); asPicture(box);
  const near = onScreen(box, (on) => { if (on) { near.disconnect(); void show(); } }, '80% 0px');
  // while its lines are on their way it holds its breath
  if (!still.matches) beat(box, () => { if (!$('.fly', box) && !$('.sc-was', box)) seconds.get(wins.find((w) => w.classList.contains('on'))!)?.(); });
}
