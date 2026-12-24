// Pick only the files you want. Three files lose their ticks and the sum falls with each; Download fills like a glass, and under every file that is still ticked its line runs out of the tick.
//  1.2 1.7 2.2 the ticks · 3.35 Download · 3.45 the first line runs, each next one a little later · 6.5 it is all here · 8.1 the ticks come back
import { ic } from '../../../app/kit';
import { $, $$ } from '../../util';
import type { Scene } from '../acts';
import type { Way } from '../pointer';
import { hover, into, io, lerp, out, spring, tap, thud, type Steps } from '../time';

const OFF = [1.2, 1.7, 2.2], GO = 3.35, EACH = .5, FULL = GO + .1 + 5 * EACH + .35, BACK = FULL + 1.6;
export const pick: Scene = ({ app, hand, at, far, point, say }) => {
  const rows = $$('.gt-files > div:not(.dir)', app), left = rows.slice(0, 5), gone = rows.slice(5, 8), sum = $('.df .sum', app), go = $('.df .a-dbtn.main', app), sums: Steps = [sum.textContent!];
  [['7', '6.4'], ['6', '5.7'], ['5', '4.3']].forEach(([n, gb], i) => sums.push([OFF[i], say(`${n} of 9 files, ${gb} GB`)])); sums.push([BACK + .1, sum.textContent!]);
  rows.forEach((r) => hand.style(r, 'position', 'relative'));
  const lines = left.map((r) => hand.make(r, 'sc-line')), dark = hand.make(go, 'sc-over', `<span>${go.innerHTML}</span>`), done = $('span', dark); hand.style(go, 'position', 'relative'); hand.style(go, 'overflow', 'hidden'); const lit = app.dataset.side === 'dark' || (document.documentElement.dataset.theme === 'night' && app.dataset.side !== 'light');
  const [bx, by] = at(go, .62, .62), way: Way = [[.15, ...far(1.02, 1.08)], ...gone.map((r, i): Way[number] => [OFF[i] - (i ? .1 : .16), ...at($('.a-tick', r), .55, .6), i ? .34 : .85, i ? .16 : -.16]), [GO - .16, bx, by, .7, .14], [GO + 1.5, ...far(1.05, 1.1), .9, -.2]];
  const label = done.innerHTML, whole = `${ic('check')}${say('Downloaded')}`;
  return { long: BACK + 1.1, draw(t) {
    gone.forEach((r, i) => {
      const tick = $('.a-tick', r), k = io(t, OFF[i], OFF[i] + .13) - spring(t - BACK - i * .09, 2.4, .62), [, name, size] = [0, $('.a-check > span:last-child', r), $('small', r)]; if (k < .999 && t < OFF[i]) return;
      hand.style(tick, 'background', 'none'); hand.style(tick, 'box-shadow', `inset 0 0 0 ${lerp(8.4, 1.6, k).toFixed(2)}px color-mix(in srgb, var(--text-3) ${Math.round(Math.min(1, Math.max(0, k)) * 100)}%, var(--k))`);
      hand.put($('.i', tick), { s: Math.max(0, 1 - k) }); hand.put(tick, { s: 1 - .14 * tap(t, OFF[i]) + (t > BACK ? thud(t, BACK + i * .09, 0, .07) : 0) });
      hand.style(name, 'opacity', String(lerp(1, .5, Math.min(1, Math.max(0, k))))); hand.style(size, 'opacity', String(lerp(1, .5, Math.min(1, Math.max(0, k)))));
    });
    hand.odo(sum, sums, t);
    // each line runs out of its tick, and its tail comes after it: the file is here
    left.forEach((r, i) => { const T = GO + .1 + i * EACH, a = out(t, T, T + EACH + .16), b = into(t, T + EACH, T + EACH + .42); hand.put(lines[i], { clip: `inset(0 ${((1 - a) * 100).toFixed(2)}% 0 ${(b * 100).toFixed(2)}% round 2px)` }); hand.put($('.a-tick', r), { s: 1 + thud(t, T + EACH + .1, 0, .16) }); hand.put($('.a-check > span:last-child', r), { x: thud(t, T, 0, 1.2) }); });
    const p = Math.min(1, Math.max(0, (t - GO - .1) / (FULL - GO - .1))), off = io(t, BACK - .1, BACK + .3), full = t > FULL + .04;
    // in a dark window the button is lemon already, so it is emptied before it fills
    if (lit) { const e = Math.round(100 * io(t, GO - .02, GO + .12) * (1 - off)); hand.style(go, 'background', `color-mix(in srgb, var(--raise-3) ${e}%, var(--k))`); hand.style(go, 'color', `color-mix(in srgb, var(--k) ${e}%, var(--k-ink))`); }
    hand.put(dark, { clip: `inset(0 ${((1 - (p * .35 + io(p, 0, 1) * .65)) * 100).toFixed(2)}% 0 ${(off * 100).toFixed(2)}%)` });
    if (dark.dataset.full !== String(full)) { dark.dataset.full = String(full); done.innerHTML = full ? whole : label; }
    hand.put(done, { s: 1 + thud(t, FULL + .04, 0, .1) }); hand.put(go, { s: 1 - .07 * tap(t, GO) + .02 * hover(t, GO) + thud(t, FULL, 0, .03) });
    point(t, way, [...OFF, GO]);
  } };
};
