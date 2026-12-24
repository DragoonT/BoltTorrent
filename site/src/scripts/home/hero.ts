// The first screen. The marker runs through its word, the window lives, a second in each second, and if nobody touches it our pointer shows once that it answers: it stops one download, the next in line starts,
// and it adds a new one (where the button for that is below the screen, it goes through the filters of the list). As soon as the visitor's own pointer comes, ours goes.
import { get } from '../../app/lazy';
import { wake as live } from '../../app/live';
import { $, clamp, mover, narrow, onScreen, still, wake } from '../util';
import { along, Pointer, type Way } from './pointer';

const REST = 240; // so many seconds without a hand on it, and the window stands still
/** What a hand on the window looks like. A browser also tells of a mouse that lies still while something moves under it: that is none. */
const HAND = ['pointermove', 'pointerdown', 'wheel', 'focusin'], real = (e: Event) => e.isTrusted && !(e.type === 'pointermove' && !(e as PointerEvent).movementX && !(e as PointerEvent).movementY);
export async function hero(root: HTMLElement) {
  const html = document.documentElement, stage = $('.stage', root), opens = html.classList.contains('opens') && !still.matches, began = performance.now(), opened = () => html.classList.remove('opens');
  // what the opening has not put in its place by now is there at once
  if (opens) { setTimeout(opened, 3300); stage.addEventListener('pointerdown', opened, { capture: true, once: true }); stage.addEventListener('focusin', opened, { once: true }); } else opened();
  setTimeout(() => $('#age').classList.add('lit'), opens ? 830 : 350);
  const [second] = await live(root, { alive: !still.matches }); if (!second) return;
  let on = false, left = REST, timer = 0;
  const set = () => { clearInterval(timer); if (on && !document.hidden) timer = window.setInterval(() => { if (!stage.querySelector(':focus-visible') && left-- > 0) second(); }, 1000); }; // whoever walks it by keys is not talked over
  setTimeout(() => onScreen(stage, (v) => { on = v; set(); }), opens ? Math.max(0, 1900 - (performance.now() - began)) : 0); document.addEventListener('visibilitychange', set); stage.addEventListener('pointerdown', () => { left = REST; });
  if (!opens || narrow.matches) return;
  let had = false; const hand = (e: Event) => { had ||= real(e); }; HAND.forEach((n) => stage.addEventListener(n, hand, { passive: true }));
  setTimeout(() => { HAND.forEach((n) => stage.removeEventListener(n, hand)); if (!had) guide(stage); }, Math.max(0, 3400 - (performance.now() - began)));
}

function guide(stage: HTMLElement) {
  const seen = () => { const r = stage.getBoundingClientRect(), h = Math.min(r.bottom, innerHeight) - Math.max(r.top, 0); return h > Math.min(r.height, innerHeight) * .45; };
  if (document.hidden || !seen()) return;
  const pointer = new Pointer(stage), size = clamp(stage.clientWidth / 1000 * 1.3, 1.1, 2), at = (e: Element, fx: number, fy: number): [number, number] => { const a = stage.getBoundingClientRect(), b = e.getBoundingClientRect(); return [b.left - a.left + b.width * fx, b.top - a.top + b.height * fy]; };
  const row = (id: string) => $(`.a-row[data-id="${id}"]`, stage), out: [number, number] = [stage.clientWidth * 1.04, stage.clientHeight * .82];
  /** When it presses, on what, how long it is on its way there and how the way bends. opens: the next thing to press comes with this press */
  type Step = [T: number, what: () => HTMLElement, fx: number, fy: number, travel: number, bow: number, opens?: boolean];
  const chip = (id: string) => $(`.a-chip[data-filter="${id}"]`, stage), stop = () => $('[data-act="pause"].a-wide', stage), first: Step = [1.35, () => row('kdenlive'), .47, .62, 1.05, -.14];
  const plan: Step[] = stop().getBoundingClientRect().bottom < innerHeight - 10 ? [first, [2.75, stop, .55, .6, .85, .16], [4.3, () => $('.a-add', stage), .5, .7, .9, -.18, true], [5.85, () => $('.a-layer .a-dbtn.main', stage), .5, .7, .95, .2]] : [first, [2.75, () => chip('completed'), .5, .7, .8, .16], [4.2, () => chip('active'), .5, .7, .5, -.2], [5.6, () => chip('all'), .5, .7, .45, -.2], [6.8, () => row('arch'), .43, .62, .75, -.2]], END = plan[plan.length - 1][0] + 1.55;
  if (plan.some((p) => p[6])) void get('gate').catch(() => {});
  const way: Way = [[.1, ...out]], press: number[] = []; let t = 0, step = 0, end = END;
  const leave = () => { if (end !== END) return; const [x, y] = along(way, t); way.length = 0; way.push([t - .01, x, y], [t + .5, ...out, .5, -.1]); step = plan.length; end = t + .5; };
  const add = () => { const p = plan[step]; if (p) { if (!p[1]()) return leave(); way.push([p[0] - .16, ...at(p[1](), p[2], p[3]), p[4], p[5]]); press.push(p[0]); } else way.push([END, ...out, 1.05, -.16]); };
  add();
  const mine = (e: Event) => { if (real(e)) leave(); }; HAND.forEach((n) => stage.addEventListener(n, mine, { passive: true }));
  const off = mover((dt) => {
    t += dt; const p = plan[step];
    if (p && t >= p[0] && press.includes(p[0])) { const e = p[1](); if (!e.classList.contains('a-row')) e.animate({ transform: ['scale(.94)', 'none'] }, { duration: 260, easing: 'ease-out' }); e.click(); step++; if (p[6]) setTimeout(add, 120); else add(); }
    if (t >= end || !stage.isConnected) { pointer.hide(); HAND.forEach((n) => stage.removeEventListener(n, mine)); off(); return false; }
    pointer.draw(t, way, { s: size, press }); return true;
  });
  wake();
}
