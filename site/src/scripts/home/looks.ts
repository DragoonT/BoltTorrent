// The window in its two looks, light and dark. The torrents are the same ones: when the look changes, the list goes from its old place to its new one, line by line the same torrent, and Tablo is drawn down over Classic behind it, or up again.
// Light and dark open in a circle from the button that was pressed. Each of the two is a way with two ends that can be gone in both directions: whoever presses again before it has arrived turns it round where it is. The one that is seen lives.
import { fill } from '../../app/lazy';
import { $, $$, clamp, mover, narrow, onScreen, still, wake } from '../util';
import { beat } from './beat';
import { lerp } from './time';

type Look = 'classic' | 'tablo';
type Side = 'light' | 'dark';
/** From what stands to what is wanted: draw puts everything where it is at the moment t, land takes away what was needed for it. there: it has arrived, and has not been turned round */
interface Way { long: number; draw(t: number): void; land(there: boolean): void }
/** On a phone the window is cut off and its buttons are too small for a finger, so there it is a picture and does not answer */
export const asPicture = (root: HTMLElement) => { const set = () => $$('.app', root).forEach((a) => { a.inert = narrow.matches; }); narrow.addEventListener('change', set); set(); };

/** Where each torrent stands in a window, in its own pixels: its line, and the middle of its name. Under a dialog they stay where they are */
interface Line { e: HTMLElement; x: number; y: number; w: number; h: number; nx: number; ny: number }
const lines = (app: HTMLElement) => {
  const a = app.getBoundingClientRect(), k = a.width / app.offsetWidth, list = $('.c-table, .a-list', app).getBoundingClientRect();
  return new Map($('.a-layer', app) ? [] : $$('[data-id]', app).flatMap((e): [string, Line][] => { const r = e.getBoundingClientRect(), n = $('.nm > span:last-child, .nm > b', e).getBoundingClientRect(); return r.bottom > list.bottom + 1 ? [] : [[e.dataset.id!, { e, x: (r.left - a.left) / k, y: (r.top - a.top) / k, w: r.width / k, h: r.height / k, nx: (n.left - a.left) / k, ny: (n.top - a.top + n.height / 2) / k }]]; }));
};
/** What stands behind it: the ground of its row, or of the list */
const ground = (e: HTMLElement | null): string => { const c = e && getComputedStyle(e).backgroundColor; return !c || /, 0\)$/.test(c) ? (e ? ground(e.parentElement) : 'none') : c; };
/** From a to b, evenly, and soon enough on its way that a press is answered at once */
const even = (t: number, a: number, b: number) => { const k = clamp((t - a) / (b - a)); return k * k * (3 - 2 * k); };
const px = (v: number) => `${v.toFixed(2)}px`;

/** Classic at 0, Tablo at LOOK. Each torrent is one slip with two faces, its row in the one and in the other, name upon name. The slips lie exactly over the rows before anything under them changes, and at the end again; on the way the new face is
 *  written over the old one from the left, and the edge of Tablo comes down behind them, so there is always either a program or a torrent to be seen */
const LOOK = .58, CORNER = 15;
function fold(box: HTMLElement, classic: HTMLElement, tablo: HTMLElement) {
  const from = lines($('.app', classic)), to = lines($('.app', tablo)), ids = [...from.keys()].filter((id) => to.has(id));
  const pane = (win: HTMLElement) => { const p = document.createElement('div'), app = $('.app', win).cloneNode(false) as HTMLElement; p.className = 'win on fly'; p.setAttribute('aria-hidden', 'true'); p.inert = true; app.classList.remove('live', 'alive'); p.append(app); box.append(p); const list = document.createElement('div'); list.className = $('.c-table, .a-list', win).className; app.append(list); return list; };
  const face = (on: HTMLElement, l: Line) => { const e = l.e.cloneNode(true) as HTMLElement; e.style.cssText = `position:absolute;left:${l.x}px;top:${l.y}px;width:${l.w}px;height:${l.h}px;--ground:${ground(l.e)}`; on.append(e); return e; };
  const panes = [pane(classic), pane(tablo)], slips = ids.map((id) => { const a = from.get(id)!, b = to.get(id)!; return { a, b, was: face(panes[0], a), now: face(panes[1], b) }; });
  slips.forEach((s) => { s.a.e.style.visibility = s.b.e.style.visibility = 'hidden'; });
  return {
    draw(t: number) {
      tablo.style.clipPath = `inset(0 0 ${((1 - even(t, 0, LOOK - .03)) * 100).toFixed(2)}%)`;
      // all of them go as one, so there is no gap between two through which one could see what lies below
      const k = even(t, .03, LOOK - .03);
      slips.forEach(({ a, b, was, now }, i) => {
        const said = even(t, .06 + i * .012, .4 + i * .012), dx = b.nx - a.nx, dy = b.ny - a.ny, x = lerp(a.x, b.x, k), y = lerp(a.y, b.y, k), w = lerp(a.w, b.w, k), h = lerp(a.h, b.h, k);
        const show = (e: HTMLElement, l: Line, mx: number, my: number, part: number) => {
          const X = l.x + mx, Y = l.y + my, right = Math.min(x + w, X + l.w * part), r = i ? 0 : CORNER * k;
          e.style.transform = `translate(${px(mx)}, ${px(my)})`; e.style.clipPath = part ? `inset(${px(y - Y)} ${px(X + l.w - right)} ${px(Y + l.h - y - h)} ${px(Math.max(0, x - X))}${r ? ` round ${px(r)} ${px(r)} 0 0` : ''})` : 'inset(0 100% 0 0)';
        };
        show(was, a, dx * k, dy * k, 1); show(now, b, dx * (k - 1), dy * (k - 1), said);
      });
    },
    land() { panes.forEach((p) => p.closest('.fly')!.remove()); slips.forEach((s) => { s.a.e.style.removeProperty('visibility'); s.b.e.style.removeProperty('visibility'); }); tablo.style.removeProperty('clip-path'); },
  };
}

let first = async () => {};
/** Classic is drawn here, so that it lives; its opening waits for that (scenes/arrive.ts) */
export const drawn = () => first();
export function looks(root: HTMLElement, touched: () => void) {
  const box = $('.both', root), wins = $$('.win', box), win = (look: Look) => wins.find((w) => w.dataset.view === look)!, app = (look: Look) => $('.app', win(look)), sheet = (): Side => (document.documentElement.dataset.theme === 'night' ? 'dark' : 'light'), seconds = new Map<HTMLElement, () => void>();
  const chosen = (name: string) => $<HTMLInputElement>(`input[name=${name}]:checked`, root), want = { get look() { return chosen('look').value as Look; }, get side() { return chosen('side').value as Side; } };
  /** What stands there, or stood there when the way began */
  const is = { look: 'classic' as Look, side: sheet() };
  let way: Way | undefined, what: 'look' | 'side' = 'look', goal = '', t = 0, speed = 1, turn = 0;
  const draw = async (look: Look) => { const w = win(look); if (!w.hasAttribute('data-lazy')) return; w.dataset.side = is.side; const second = await fill(w, true).catch(() => undefined), a = app(look); if (second) seconds.set(w, second); if (a) a.inert = narrow.matches; };
  /** Only what is seen answers, and on the way nothing does */
  const stand = () => wins.forEach((w) => { const on = w.dataset.view === is.look; w.classList.toggle('on', on); w.classList.remove('over'); w.inert = !on; });

  function change(to: Look): Way {
    const c = win('classic'), b = win('tablo'); app(to).dataset.side = is.side; wins.forEach((w) => { w.classList.add('on'); w.inert = true; }); b.classList.add('over'); const f = fold(box, c, b), up = to === 'classic';
    return { long: LOOK, draw: (t) => f.draw(up ? LOOK - t : t), land(there) { f.land(); if (there) is.look = to; stand(); } };
  }
  /** Light and dark are the same window, so a copy of it stays below for a moment */
  function light(to: Side): Way {
    const w = win(is.look), below = w.cloneNode(true) as HTMLElement, set = (s: Side) => { app(is.look).dataset.side = s; }; below.setAttribute('aria-hidden', 'true'); below.inert = true; w.before(below); set(to); w.classList.add('over');
    const b = $('span', chosen('side').parentElement!).getBoundingClientRect(), a = box.getBoundingClientRect(), x = b.left + b.width / 2 - a.left, y = b.top + b.height / 2 - a.top, near = Math.max(0, -y), far = Math.hypot(Math.max(x, a.width - x), a.height - y);
    return { long: .52, draw(t) { w.style.clipPath = `circle(${px(lerp(near, far, even(t, 0, .52)))} at ${px(x)} ${px(y)})`; }, land(there) { below.remove(); w.style.removeProperty('clip-path'); if (there) is.side = to; else set(is.side); stand(); } };
  }
  const land = (there: boolean) => { const w = way; way = undefined; w?.land(there); };
  /** Goes on to what the switches say. A way that leads elsewhere is turned round, and the other switch waits until it has been gone */
  async function go() {
    if (way) return wake(); const me = ++turn; if (win(want.look).hasAttribute('data-lazy')) { await draw(want.look); if (me !== turn || way) return; } if (!app(want.look)) return;
    if (want.look !== is.look) { what = 'look'; goal = want.look; way = change(want.look); } else if (want.side !== is.side) { what = 'side'; goal = want.side; way = light(want.side); } else return;
    t = 0; speed = 1; way.draw(0); if (still.matches) { land(true); return void go(); } wake();
  }
  mover((dt) => {
    if (!way) return false; const dir = want[what] === goal ? 1 : -1; speed += (dir - speed) * (1 - Math.exp(-dt * 30)); t = clamp(t + speed * dt, 0, way.long);
    if (t >= way.long && dir > 0) land(true); else if (t <= 0 && dir < 0) land(false); else { way.draw(t); return true; }
    void go(); return !!way;
  });

  /** The sheet turns over as a whole, and the window with it, whatever it is doing */
  const follow = () => {
    $<HTMLInputElement>(`input[name=side][value=${sheet()}]`, root).checked = true; if (way && what === 'side') land(true);
    is.side = sheet(); wins.forEach((w) => { w.dataset.side = is.side; }); $$('.win > .app', box).forEach((a) => { a.dataset.side = is.side; });
  };
  $$('fieldset', root).forEach((f) => { f.addEventListener('change', () => { touched(); void go(); }); for (const n of ['pointerenter', 'focusin']) f.addEventListener(n, () => { if (!win('classic').hasAttribute('data-lazy')) void draw('tablo'); }, { once: true }); });
  // whoever wants to use the window while the program before it still stands there gets it at once
  box.addEventListener('click', () => { if ($('.sc-was', box) && !narrow.matches) touched(); }); box.addEventListener('focusin', () => { if ($('.sc-was', box)) touched(); });
  let one: Promise<void> | undefined; first = () => (one ??= draw('classic')); addEventListener('side', follow); follow(); asPicture(box);
  const near = onScreen(box, (on) => { if (on) { near.disconnect(); void first(); } }, '100% 0px');
  // while something is on its way it holds its breath
  if (!still.matches) beat(box, () => { if (!way && !$('.sc-was', box)) seconds.get(win(is.look))?.(); });
}
