// The scenes in the parts of the first page. Each part has one of its own, and one has the word at a time: the next begins when the one before has said what it has to say, or is out of sight. It plays once, and then it stands: nobody
// reads a picture that begins again. It plays again for whoever comes back to it. A scene begins and ends with something that can stand for good. A part that the visitor has taken into his own hands plays no more.
import { fill } from '../../app/lazy';
import { lang } from '../../i18n/t';
import { $, mover, still, wake } from '../util';
import { Pointer, type Way } from './pointer';
import { Hand } from './time';

/** One time through a scene: how many seconds it takes, and where everything is at the moment t. until: when it has said what it has to say and its pointer is gone, so the next may begin; three fifths of the way if it does not know better */
export interface Round { long: number; until?: number; draw(t: number): void; end?(): void }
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
export interface Scene { (s: Stage): Round; ready?: () => Promise<void>; until?: number; opens?: number; once?: boolean; stays?: boolean }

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

/** What of a part has to be seen for its round, what is enough for the others to wait for it, and the breath between two */
const HALF = .5, SEEN = .35, BREATH = .2;
interface Act { card: HTMLElement; scene: Scene; stage?: Stage; round?: Round; t: number; some: boolean; part: number; over: boolean; /** it was seen, and then it was off the screen */ again: boolean; waits?: boolean; held?: boolean; asked?: boolean; gone?: boolean }
export function acts(list: [card: HTMLElement, scene: Scene][]) {
  const all: Act[] = list.map(([card, scene]) => ({ card, scene, t: 0, some: false, part: 0, over: false, again: false })); let held = false;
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
  const start = (a: Act) => { if (a.held) { a.stage!.hand.back(); a.held = false; } a.round = a.scene(a.stage!); a.t = 0; a.waits = a.again = false; a.round.draw(0); };
  const stop = (a: Act) => { const r = a.round!; a.stage!.point(9, [[0, 0, 0], [1, 0, 0]], []); if (a.scene.stays && a.t >= r.long) { r.draw(r.long); a.held = true; } else { r.end?.(); a.stage!.hand.back(); } a.round = undefined; };
  const middle = (a: Act) => { const r = a.card.getBoundingClientRect(); return Math.abs(r.top + r.height / 2 - innerHeight / 2) + r.left * .02; };
  /** Those that want to play and can be seen, the one under the pointer first, then the one nearest to the middle */
  const wants = () => all.filter((a) => a.stage && !a.gone && (a.waits ? a.part > a.scene.opens! : !a.round && a.part > HALF && (a.again || !a.stage.times))).sort((a, b) => Number(b.over) - Number(a.over) || middle(a) - middle(b));
  const speaks = (a: Act) => !!a.round && !a.waits && a.part > SEEN && a.t < (a.round.until ?? a.scene.until ?? a.round.long * .6) + BREATH;
  mover((dt) => {
    if (held) return false;
    for (const a of all) if (a.round && !a.waits) { a.t += dt; const over = a.t >= a.round.long; if (a.some && !over) { a.round.draw(a.t); continue; } a.stage!.times++; stop(a); a.gone ||= a.scene.once; }
    const [a] = all.some(speaks) ? [] : wants(); if (a?.waits) a.waits = false; else if (a) start(a);
    return all.some((x) => x.round && !x.waits) || wants().length > 0;
  });
  /** A part that the visitor has taken into his own hands */
  const leave = (card: HTMLElement) => { const a = all.find((x) => x.card === card)!; if (a.gone) return; a.gone = true; a.waits = false; if (a.round) stop(a); if (a.held) { a.stage!.hand.back(); a.held = false; } };
  if (still.matches) return leave;
  const look = new IntersectionObserver((r) => { for (const e of r) { const a = all.find((x) => x.card === e.target)!; a.some = e.isIntersecting; a.part = e.intersectionRect.height / Math.min(e.boundingClientRect.height, innerHeight - 64); if (!a.some) { a.again = !!a.stage?.times || (!!a.round && !a.waits); if (a.held) { a.stage!.hand.back(); a.held = false; } } } wake(); }, { threshold: Array.from({ length: 21 }, (_, i) => i / 20) });
  const near = new IntersectionObserver((r) => { for (const e of r) if (e.isIntersecting) { near.unobserve(e.target); void ready(all.find((x) => x.card === e.target)!); } }, { rootMargin: '90% 0px' });
  for (const a of all) {
    look.observe(a.card); near.observe(a.card);
    a.card.addEventListener('pointerenter', (e) => { a.over = e.pointerType === 'mouse'; }); a.card.addEventListener('pointerleave', () => { a.over = false; });
  }
  // for a look at one moment: acts.hold('do-why', 2.5), and acts.go() lets them play again
  Object.assign(window, { acts: {
    async hold(id: string, t: number) { const a = all.find((x) => x.card.id === id)!; held = true; await ready(a); while (!a.stage) await new Promise((r) => setTimeout(r, 50)); if (!a.round) start(a); a.waits = false; a.round!.draw(t); return a.round!.long; },
    times(id: string, n: number) { all.find((x) => x.card.id === id)!.stage!.times = n; },
    go() { held = false; all.forEach((a) => { if (a.round) stop(a); }); wake(); }, all,
  } });
  return leave;
}
