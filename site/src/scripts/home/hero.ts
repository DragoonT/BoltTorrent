// The first screen. The bolt strikes (styles/home/hero.css), the marker runs through its word, the window lives, a second in each second, and if nobody touches it our pointer shows once that it answers: it stops one download, the next in line starts,
// and it adds a new one (where the button for that is below the screen, it goes through the filters of the list). It comes as soon as enough of the window can be seen. When the visitor's own pointer comes, ours goes.
import { get } from '../../app/lazy';
import { wake as live } from '../../app/live';
import { shards } from '../strike';
import { $, clamp, mover, narrow, still, unit, wake } from '../util';
import { beat } from './beat';
import { along, Pointer, type Way } from './pointer';

/** What a hand on the window looks like. A wheel is none: it only goes by. Nor is a mouse that lies still while something moves under it, or that somebody has nudged */
const HAND = ['pointermove', 'pointerdown', 'focusin'] as const, NUDGE = 14;
const hands = (stage: HTMLElement, fn: () => void) => {
  let way = 0; const on = (e: Event) => { if (!e.isTrusted) return; if (e.type === 'pointermove') { const { movementX: x, movementY: y } = e as PointerEvent; way += Math.hypot(x, y); if (way < NUDGE) return; } fn(); };
  HAND.forEach((n) => stage.addEventListener(n, on, { passive: true })); return () => HAND.forEach((n) => stage.removeEventListener(n, on));
};
export async function hero(root: HTMLElement) {
  const html = document.documentElement, stage = $('.stage', root), opens = html.classList.contains('opens') && !still.matches, began = performance.now(), opened = () => html.classList.remove('opens');
  // what the opening has not put in its place by now is there at once
  if (opens) { setTimeout(opened, 3300); stage.addEventListener('pointerdown', opened, { capture: true, once: true }); stage.addEventListener('focusin', opened, { once: true }); } else opened();
  const fall = opens ? $('.hero-bolt', root).getAnimations()[0] : undefined, hit = fall ? Math.max(0, 620 - Number(fall.currentTime ?? 0)) : 0; setTimeout(() => $('#hit').classList.add('lit'), opens ? hit : 350);
  if (fall) setTimeout(() => { const r = stage.getBoundingClientRect(), k = unit() * 16; if (r.top > innerHeight) return; shards(r.left + r.width / 2, r.top + 4, { n: 11, far: 9 * k, size: 1.5 * k, wide: 178 }); shards(r.left + r.width / 2, r.top + 4, { n: 6, far: 5 * k, size: 1.1 * k, wide: 120 }); }, hit);
  const [second] = await live(root, { alive: !still.matches }); if (!second) return;
  beat(stage, second, opens ? Math.max(0, 1900 - (performance.now() - began)) : 0);
  if (!opens || narrow.matches) return;
  void get('gate').catch(() => {}); comes(stage, began + 3100);
}

/** How much of the window can be seen, of as much of it as fits on the screen under the head of the page */
const HEAD = 56, seen = (stage: HTMLElement) => { const r = stage.getBoundingClientRect(); return (Math.min(r.bottom, innerHeight) - Math.max(r.top, HEAD)) / Math.min(r.height, innerHeight - HEAD); };
/** Our pointer comes once: when the opening is over, most of the window stands on the screen and the page has come to rest there. Not to somebody who has it in hand already, or has gone past it */
function comes(stage: HTMLElement, from: number) {
  let timer = 0; const done = () => { clearTimeout(timer); off(); removeEventListener('scroll', soon); removeEventListener('resize', soon); document.removeEventListener('visibilitychange', soon); }, off = hands(stage, done);
  const look = () => { if (document.hidden) return; const r = stage.getBoundingClientRect(); if (r.top + r.height * .5 < HEAD) return done(); if (seen(stage) < .6) return; done(); guide(stage); };
  function soon() { clearTimeout(timer); timer = window.setTimeout(look, Math.max(180, from - performance.now())); }
  addEventListener('scroll', soon, { passive: true }); addEventListener('resize', soon); document.addEventListener('visibilitychange', soon); soon();
}

function guide(stage: HTMLElement) {
  const pointer = new Pointer(stage), size = clamp(stage.clientWidth / 1000 * 1.3, 1.1, 2), at = (e: Element, fx: number, fy: number): [number, number] => { const a = stage.getBoundingClientRect(), b = e.getBoundingClientRect(); return [b.left - a.left + b.width * fx, b.top - a.top + b.height * fy]; };
  const row = (id: string) => $(`.a-row[data-id="${id}"]`, stage), out: [number, number] = [stage.clientWidth * 1.04, stage.clientHeight * .82];
  /** When it presses, on what, how long it is on its way there and how the way bends. opens: the next thing to press comes with this press */
  type Step = [T: number, what: () => HTMLElement, fx: number, fy: number, travel: number, bow: number, opens?: boolean];
  const chip = (id: string) => $(`.a-chip[data-filter="${id}"]`, stage), stop = () => $('[data-act="pause"].a-wide', stage), first: Step = [1.35, () => row('kdenlive'), .47, .62, 1.05, -.14];
  const there = (e: Element) => { const r = e.getBoundingClientRect(); return r.bottom < innerHeight - 6 && r.top > HEAD; };
  // the button to pause stands as low as the one to download, so if the one is seen the other will be. It looks again after its first press: somebody may have scrolled on
  const choose = (): Step[] => there(stop()) && there($('.a-add', stage)) ? [first, [2.75, stop, .55, .6, .85, .16], [4.3, () => $('.a-add', stage), .5, .7, .9, -.18, true], [5.85, () => $('.a-layer .a-dbtn.main', stage), .5, .7, .95, .2]] : [first, [2.75, () => chip('completed'), .5, .7, .8, .16], [4.2, () => chip('active'), .5, .7, .5, -.2], [5.6, () => chip('all'), .5, .7, .45, -.2], [6.8, () => row('arch'), .43, .62, .75, -.2]]; let plan = choose(), going = false;
  const last = () => plan[plan.length - 1][0] + 1.55;
  const way: Way = [[.1, ...out]], press: number[] = []; let t = 0, step = 0, end = last();
  const leave = () => { if (going) return; going = true; const [x, y] = along(way, t); way.length = 0; way.push([t - .01, x, y], [t + .5, ...out, .5, -.1]); step = plan.length; end = t + .5; };
  const add = () => { const p = plan[step]; if (p) { const e = p[1](); if (!e || !there(e)) return leave(); way.push([p[0] - .16, ...at(p[1](), p[2], p[3]), p[4], p[5]]); press.push(p[0]); } else way.push([end, ...out, 1.05, -.16]); };
  /** What the press opens may take a moment to come */
  const waits = (n: number) => { setTimeout(() => { if (!plan[step] || plan[step][1]() || n > 8) add(); else waits(n + 1); }, 80); };
  add();
  const free = hands(stage, leave);
  const off = mover((dt) => {
    t += dt; if (seen(stage) < .25) leave(); const p = plan[step];
    // what has been scrolled away meanwhile is not pressed
    if (p && t >= p[0] && press.includes(p[0]) && !(p[1]() && there(p[1]()))) leave(); else if (p && t >= p[0] && press.includes(p[0])) { const e = p[1](); if (!e.classList.contains('a-row')) e.animate({ transform: ['scale(.94)', 'none'] }, { duration: 260, easing: 'ease-out' }); e.click(); if (!step++) { plan = choose(); end = last(); } if (p[6]) waits(0); else add(); }
    if (t >= end || !stage.isConnected) { pointer.hide(); free(); off(); return false; }
    pointer.draw(t, way, { s: size, press }); return true;
  });
  wake();
}
