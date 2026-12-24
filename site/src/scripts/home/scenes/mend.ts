// See what went wrong, and fix it. The button that helps grows over the whole problem and turns into its answer; that folds up, and the rest moves on. When nothing is left, one large tick stands there.
//  1.3 3.2 5.0 a button is pressed · each problem is gone 1.1 seconds later · 6.35 the tick · 7.7 the three come back from above
import { ic } from '../../../app/kit';
import { $, $$ } from '../../util';
import type { Scene } from '../acts';
import type { Way } from '../pointer';
import { give, hover, into, io, lerp, out, smooth, spring, tap, thud, type Steps } from '../time';

const PRESS = [1.3, 3.2, 5], FOLD = PRESS.map((t) => t + 1.12), FINE = FOLD[2] + .22, BACK = 7.75;
export const mend: Scene = ({ app, hand, at, far, point, say, k }) => {
  const panel = $('.wf-panel', app), items = $$('.wf-fix', panel), buttons = [[0, 0], [1, 0], [2, 1]].map(([i, n]) => $$('.wf-acts > span', items[i])[n]), count = $('.wf-head > span', panel), H = items.map((e) => e.getBoundingClientRect().height / k), Y = H.map((_, i) => H.slice(0, i).reduce((a, h) => a + h, 0));
  const left: Steps = ['3', [FOLD[0] + .04, '2'], [FOLD[1] + .04, '1'], [FOLD[2] + .04, '0'], [BACK + .45, '3']], free = say('111 GB free on D:'), says = [free[0].toUpperCase() + free.slice(1), '', ''], fine = hand.make(panel, 'sc-fine', ic('check', 24)), k0 = k;
  const answers = items.map((e, i) => {
    const a = e.getBoundingClientRect(), b = buttons[i].getBoundingClientRect(), c = (v: number) => v / k0; hand.style(e, 'position', 'relative'); hand.style(e, 'background', 'var(--menu)');
    return { box: hand.make(e, 'sc-answer', `<span>${ic('check', says[i] ? 20 : 32)}${says[i]}</span>`), from: [c(b.top - a.top) - 3, c(a.right - b.right), c(a.bottom - b.bottom) - 3, c(b.left - a.left)], mid: [c(b.left + b.width / 2 - a.left - a.width / 2), c(b.top + b.height / 2 - a.top - a.height / 2)] };
  });
  const up = [0, H[0], H[0] + H[1]], way: Way = [[.2, ...far(1.02, 1.05)], ...buttons.map((b, i): Way[number] => { const [x, y] = at(b, .62, .7); return [PRESS[i] - .17, x, y - up[i] * k0, i ? .8 : .9, [-.16, .2, -.2][i]]; }), [PRESS[2] + 1.5, ...far(1.05, 1.08), .95, -.2]];
  return { long: BACK + 1.35, draw(t) {
    const back = t > BACK; hand.odo(count, left, t);
    items.forEach((e, i) => {
      const { box, from, mid } = answers[i], b = buttons[i], g = back ? 0 : out(t, PRESS[i] + .03, PRESS[i] + .46), side = (n: number) => `${(from[n] * (1 - g)).toFixed(1)}px`;
      hand.put(b, { s: 1 - .07 * tap(t, PRESS[i]) + .03 * hover(t, PRESS[i]) }); hand.style(box, 'visibility', g > 0 ? 'visible' : 'hidden'); if (g > 0) { hand.put(box, { clip: `inset(${[0, 1, 2, 3].map(side).join(' ')} round ${lerp(8, 10, g).toFixed(1)}px)` }); hand.put(box.firstElementChild as HTMLElement, { x: mid[0] * (1 - g), y: mid[1] * (1 - g), s: lerp(.62, 1, spring(t - PRESS[i] - .06, 2, .72)) }); }
      const shut = into(t, FOLD[i], FOLD[i] + .1) * .2 + .8 * smooth((t - FOLD[i]) / .34), moved = H.reduce((a, h, j) => (j < i ? a + h * give(t, FOLD[j] + .05, i - j - 1, 2, .88) : a), 0), T = BACK + .1 + (2 - i) * .13, c = back ? spring(t - T, 1.75, .86) : 0;
      const y = back ? lerp(-Y[i] - H[i], 0, c) : -moved, cut = back ? Math.max(0, -(Y[i] + y)) : 0; hand.style(e, 'visibility', !back && shut >= 1 ? 'hidden' : back && t < T ? 'hidden' : 'visible');
      hand.put(e, { y: y + (back ? thud(t, BACK + .1 + (1 - i) * .13 + .3, 0, i < 2 ? 0 : 1.2) : 0), clip: back ? (cut > 0 ? `inset(${cut.toFixed(1)}px 0 0)` : 'none') : `inset(0 0 ${(shut * 100).toFixed(1)}% 0)` });
    });
    const f = spring(t - FINE, 1.9, .58) * (1 - into(t, BACK - .22, BACK + .02)); hand.style(fine, 'visibility', t > FINE && t < BACK + .05 ? 'visible' : 'hidden'); hand.put(fine, { s: Math.max(0, f), r: -38 * (1 - Math.min(1, spring(t - FINE, 1.5, .8))) }); hand.style(fine, '--draw', String(1 - io(t, FINE + .1, FINE + .5)));
    point(t, way, PRESS);
  } };
};
