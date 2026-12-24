// The scenes in the cards of the first page. Each card has one of its own; they take turns: what has not been seen yet comes first, nearest to the middle of the screen, two at a time at
// the most, and after that one alone. By itself a card plays twice and then rests, until the pointer comes over it or it comes back to the screen. A scene begins and ends with the window as
// it is drawn, so it can stop there for good.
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
/** It is asked again before every round, so it may measure. ready: what it has to wait for; opens: its first round begins with something that is not there yet, so it takes that away before the card is seen, and begins when this part of the card is on the screen;
 * calm: there is something to press in the card, so it does not begin under the pointer; once: it is an opening and does not come again */
export interface Scene { (s: Stage): Round; ready?: () => Promise<void>; opens?: number; calm?: boolean; once?: boolean }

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

interface Act { card: HTMLElement; scene: Scene; stage?: Stage; round?: Round; t: number; some: boolean; seen: boolean; part: number; over: boolean; waits?: boolean; ended: number; left: number; asked?: boolean; gone?: boolean }
export function acts(list: [card: HTMLElement, scene: Scene][]) {
  const all: Act[] = list.map(([card, scene]) => ({ card, scene, t: 0, some: false, seen: false, part: 0, over: false, ended: -9, left: scene.once ? 1 : 2 })); let clock = 0, began = -9, held = false;
  const ready = async (a: Act) => {
    if (a.asked) return; a.asked = true; const bare = !$('.app', a.card);
    try {
      a.stage = await stage(a.card, a.scene);
      // whoever has seen the window whole does not see it empty after that
      if (a.scene.opens && (bare || !a.some) && !held) { start(a); a.waits = true; a.round!.draw(0); } else if (a.scene.opens) { a.stage.times = 1; a.gone = a.scene.once; }
      wake();
    } catch { a.asked = false; }
  };
  const start = (a: Act) => { a.stage!.hand.back(); a.round = a.scene(a.stage!); a.t = 0; a.waits = false; began = clock; };
  const stop = (a: Act) => { a.round!.end?.(); a.stage!.hand.back(); a.stage!.point(9, [[0, 0, 0], [1, 0, 0]], []); a.round = undefined; a.ended = clock; };
  const middle = (a: Act) => { const r = a.card.getBoundingClientRect(); return Math.abs(r.top + r.height / 2 - innerHeight / 2) + r.left * .02; };
  const next = () => {
    // a window that stands empty for its opening waits for nobody
    const empty = all.find((a) => a.waits && a.part > a.scene.opens! && !a.gone); if (empty) return empty;
    const busy = all.filter((a) => a.round && !a.waits).length, free = all.filter((a) => a.seen && a.stage && !a.gone && (!a.round || a.waits) && (a.waits || !(a.over && a.scene.calm))), hot = free.find((a) => a.over && clock - a.ended > (a.stage!.times ? .9 : 0)); if (hot) return hot;
    const fresh = free.filter((a) => !a.stage!.times).sort((a, b) => middle(a) - middle(b))[0]; if (fresh) return busy < 2 && clock - began > (busy ? 1.3 : .35) ? fresh : undefined;
    return busy ? undefined : free.filter((a) => a.left > 0 && clock - Math.max(a.ended, began) > 2.2).sort((a, b) => a.ended - b.ended)[0];
  };
  mover((dt) => {
    if (held) return false; clock += dt;
    for (const a of all) if (a.round && !a.waits) { a.t += dt; const over = a.t >= a.round.long; if (a.some && !over) { a.round.draw(a.t); continue; } a.stage!.times++; if (over && !a.over) a.left--; stop(a); a.gone ||= a.scene.once; }
    const a = next(); if (a?.waits) { a.waits = false; began = clock; } else if (a) start(a);
    return all.some((x) => x.some && ((x.round && !x.waits) || (x.stage && !x.gone && (x.left > 0 || x.over))));
  });
  /** A card that the visitor has taken into his own hands plays no scene any more */
  const leave = (card: HTMLElement) => { const a = all.find((x) => x.card === card)!; if (a.gone) return; a.gone = true; a.waits = false; if (a.round) stop(a); };
  if (still.matches) return leave;
  const look = new IntersectionObserver((r) => { for (const e of r) { const a = all.find((x) => x.card === e.target)!; if (a.some && !e.isIntersecting && !a.scene.once) a.left = Math.max(a.left, 1); a.some = e.isIntersecting; a.part = e.intersectionRect.height / Math.min(e.boundingClientRect.height, innerHeight); a.seen = a.part > .62; } wake(); }, { threshold: Array.from({ length: 21 }, (_, i) => i / 20) });
  const near = new IntersectionObserver((r) => { for (const e of r) if (e.isIntersecting) { near.unobserve(e.target); void ready(all.find((x) => x.card === e.target)!); } }, { rootMargin: '70% 0px' });
  for (const a of all) {
    look.observe(a.card); near.observe(a.card);
    a.card.addEventListener('pointerenter', (e) => { if (e.pointerType === 'mouse') { a.over = true; wake(); } }); a.card.addEventListener('pointerleave', () => { a.over = false; });
  }
  // for a look at one moment: acts.hold('do-pick', 2.5), and acts.go() lets them play again
  Object.assign(window, { acts: {
    async hold(id: string, t: number) { const a = all.find((x) => x.card.id === id)!; held = true; await ready(a); while (!a.stage) await new Promise((r) => setTimeout(r, 50)); if (!a.round) start(a); a.waits = false; a.round!.draw(t); return a.round!.long; },
    times(id: string, n: number) { all.find((x) => x.card.id === id)!.stage!.times = n; },
    go() { held = false; all.forEach((a) => { if (a.round) stop(a); }); wake(); }, all,
  } });
  return leave;
}
