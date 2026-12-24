// The scenes in the parts of the first page. Each part has one of its own. The first time it plays as soon as half of it is seen, whatever else is playing, a moment after its neighbour. After that those on the screen take turns, one at a time
// with a rest in between, and the one under the pointer goes first. A scene begins and ends with the window as it is drawn, so it can stop there for good. A part that the visitor has taken into his own hands plays no more.
import { fill } from '../../app/lazy';
import { lang } from '../../i18n/t';
import { $, mover, still, wake } from '../util';
import { Pointer, type Way } from './pointer';
import { Hand } from './time';

/** One time through a scene: how many seconds it takes, and where everything is at the moment t */
export interface Round { long: number; draw(t: number): void; end?(): void }
export interface Stage {
  card: HTMLElement; app: HTMLElement; hand: Hand;
  /** How large a pixel of the window is on the card */
  k: number;
  /** A place on a part of the window, its middle unless said, in pixels of the card */
  at(e: Element, fx?: number, fy?: number): [x: number, y: number];
  /** A place outside, from where the pointer comes and to where it goes: 0 to 1 of the card */
  far(fx: number, fy: number): [x: number, y: number];
  point(t: number, way: Way, press: number[]): void;
  /** A text of the program as this window says it */
  say(text: string): string;
  /** How often it has been played */
  times: number;
}
/** It is asked again before every round, so it may measure. ready: what it has to wait for; opens: its first round begins with something that is not there yet, so it takes that away before the card is seen (what is left must not look broken), and
 *  begins when this part of the card is on the screen; once: it is an opening and does not come again; stays: it ends in another state than it began with, and that one stands until the next round */
export interface Scene { (s: Stage): Round; ready?: () => Promise<void>; opens?: number; once?: boolean; stays?: boolean }

let words: ((s: string) => string | undefined) | undefined;
async function stage(card: HTMLElement, scene: Scene): Promise<Stage> {
  await scene.ready?.(); if (lang === 'ru') words ??= (await import('../../app/russian')).say; const win = $('.win', card); if (win) await fill(win);
  const app = win ? $('.app', win) : card, pointer = new Pointer(card), size = () => card.getBoundingClientRect();
  return {
    card, app, times: 0, hand: new Hand(), get k() { return app.getBoundingClientRect().width / app.offsetWidth; }, say: (s) => words?.(s) ?? s,
    at(e, fx = .5, fy = .5) { const a = size(), b = e.getBoundingClientRect(); return [b.left - a.left + b.width * fx, b.top - a.top + b.height * fy]; },
    far(fx, fy) { const a = size(); return [a.width * fx, a.height * fy]; },
    point: (t, way, press) => pointer.draw(t, way, { s: card.offsetWidth < 480 ? 1 : 1.25, press, to: way[way.length - 1][0] }),
  };
}

/** What a part needs to be seen for its first round, the time between two that begin one after the other, and the rest between two rounds */
const HALF = .5, NEXT = .3, REST = 2.4;
interface Act { card: HTMLElement; scene: Scene; stage?: Stage; round?: Round; t: number; some: boolean; part: number; over: boolean; asks: boolean; waits?: boolean; held?: boolean; ended: number; asked?: boolean; gone?: boolean }
export function acts(list: [card: HTMLElement, scene: Scene][]) {
  const all: Act[] = list.map(([card, scene]) => ({ card, scene, t: 0, some: false, part: 0, over: false, asks: false, ended: -9 })); let clock = 0, began = -9, held = false;
  const ready = async (a: Act) => {
    if (a.asked) return; a.asked = true; const bare = !$('.app', a.card);
    try {
      a.stage = await stage(a.card, a.scene);
      // whoever has seen the window whole does not see it empty after that
      if (a.scene.opens && (bare || !a.some) && !held && !a.gone) { start(a); a.waits = true; } else if (a.scene.opens) { a.stage.times = 1; a.gone ||= a.scene.once; }
      wake();
    } catch { a.asked = false; }
  };
  /** Everything is in its place for the first moment before the browser paints it */
  const start = (a: Act) => { if (a.held) { a.stage!.hand.back(); a.held = false; } a.round = a.scene(a.stage!); a.t = 0; a.waits = a.asks = false; began = clock; a.round.draw(0); };
  const stop = (a: Act) => { const r = a.round!; a.stage!.point(9, [[0, 0, 0], [1, 0, 0]], []); if (a.scene.stays && a.t >= r.long) { r.draw(r.long); a.held = true; } else { r.end?.(); a.stage!.hand.back(); } a.round = undefined; a.ended = clock; };
  const middle = (a: Act) => { const r = a.card.getBoundingClientRect(); return Math.abs(r.top + r.height / 2 - innerHeight / 2) + r.left * .02; };
  const next = () => {
    // a part that stands ready for its opening waits for nobody
    const open = all.find((a) => a.waits && a.part > a.scene.opens! && !a.gone); if (open) return open;
    const free = all.filter((a) => a.stage && !a.gone && (!a.round || a.waits) && a.part > HALF); if (!free.length) return;
    const hot = free.find((a) => a.over && a.asks); if (hot) return hot;
    if (clock - began > NEXT) { const fresh = free.filter((a) => !a.stage!.times && !a.scene.opens).sort((a, b) => middle(a) - middle(b))[0]; if (fresh) return fresh; }
    if (all.some((a) => a.round && !a.waits)) return;
    return free.filter((a) => a.stage!.times && clock - Math.max(a.ended, began) > REST).sort((a, b) => a.ended - b.ended)[0];
  };
  mover((dt) => {
    if (held) return false; clock += dt;
    for (const a of all) if (a.round && !a.waits) { a.t += dt; const over = a.t >= a.round.long; if (a.some && !over) { a.round.draw(a.t); continue; } a.stage!.times++; stop(a); a.gone ||= a.scene.once; }
    const a = next(); if (a?.waits) { a.waits = false; began = clock; } else if (a) start(a);
    return all.some((x) => x.some && x.stage && !x.gone);
  });
  /** A part that the visitor has taken into his own hands */
  const leave = (card: HTMLElement) => { const a = all.find((x) => x.card === card)!; if (a.gone) return; a.gone = true; a.waits = false; if (a.round) stop(a); if (a.held) { a.stage!.hand.back(); a.held = false; } };
  if (still.matches) return leave;
  const look = new IntersectionObserver((r) => { for (const e of r) { const a = all.find((x) => x.card === e.target)!; a.some = e.isIntersecting; a.part = e.intersectionRect.height / Math.min(e.boundingClientRect.height, innerHeight - 64); if (!a.some && a.held) { a.stage!.hand.back(); a.held = false; } } wake(); }, { threshold: Array.from({ length: 21 }, (_, i) => i / 20) });
  const near = new IntersectionObserver((r) => { for (const e of r) if (e.isIntersecting) { near.unobserve(e.target); void ready(all.find((x) => x.card === e.target)!); } }, { rootMargin: '90% 0px' });
  for (const a of all) {
    look.observe(a.card); near.observe(a.card);
    a.card.addEventListener('pointerenter', (e) => { if (e.pointerType === 'mouse') { a.over = a.asks = true; wake(); } }); a.card.addEventListener('pointerleave', () => { a.over = a.asks = false; });
  }
  // for a look at one moment: acts.hold('do-pick', 2.5), and acts.go() lets them play again
  Object.assign(window, { acts: {
    async hold(id: string, t: number) { const a = all.find((x) => x.card.id === id)!; held = true; await ready(a); while (!a.stage) await new Promise((r) => setTimeout(r, 50)); if (!a.round) start(a); a.waits = false; a.round!.draw(t); return a.round!.long; },
    times(id: string, n: number) { all.find((x) => x.card.id === id)!.stage!.times = n; },
    go() { held = false; all.forEach((a) => { if (a.round) stop(a); }); wake(); }, all,
  } });
  return leave;
}
