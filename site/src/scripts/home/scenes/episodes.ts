// New episodes come by themselves. A feed on the left counts one more, the "+1" flies out of it and lies down on the upper edge of the list as a line; the new episode opens out from
// behind it, pushes the others down, and the line is the bar of its download.
//  0.9 and 3.7 an episode comes · it is here 2.3 seconds later · 7.3 the list is scrolled on, and it is as it was
import { ic } from '../../../app/kit';
import { $, $$ } from '../../util';
import type { Scene } from '../acts';
import { give, io, lerp, smooth, spring, thud, type Steps } from '../time';

const COME = [.9, 3.7], ON = 7.3, H = 52.8, NEW = [['Open Movie S01E05 1080p WEB', '1.3 GB', '↓ 18.2 MB/s'], ['Paper Boats S02E07 1080p WEB-DL', '1.6 GB', '↓ 24.6 MB/s']];
export const episodes: Scene = ({ app, hand, k, say }) => {
  const feeds = $$('.rf-feed', app), feed = feeds[5], counted = [0, 3, 4, 5].map((i) => $('small', feeds[i])), items = $('.rf-of > span', app), list = $('.rf-roll', app), rows = $$(':scope > div', list), body = $('.db', app), b = body.getBoundingClientRect(), r = list.getBoundingClientRect(), c = counted[3].getBoundingClientRect();
  const A = [(c.left + c.width / 2 - b.left) / k, (c.top + c.height / 2 - b.top) / k], B = [(r.left - b.left) / k + 13.6, (r.top - b.top) / k];
  const more = (e: Element, name: (n: number) => string): Steps => { const n = parseInt(e.textContent!); return [e.textContent!, [COME[0] + .06, name(n + 1)], [COME[1] + .06, name(n + 2)], [ON + .2, e.textContent!]]; };
  const figures = [...counted.map((e) => [e, more(e, String)] as const), [items, more(items, (n) => say(`${n} items`))] as const];
  const fresh = NEW.map(([name, size, v], i) => {
    const e = rows[0].cloneNode(true) as HTMLElement, T = COME[i]; e.classList.add('sc-new'); $('b', e).textContent = name; e.children[1].textContent = say(size); hand.add(list, e);
    const bar = hand.make(e, 'sc-bar'), sign = hand.make($('.rf-title', e), 'sc-got', ic('check'));
    return { e, bar, sign, T, says: e.children[2] as HTMLElement, steps: [' ', [T + .95, say(v)], [T + 2.3, say('Downloaded')]] as Steps };
  }), pills = NEW.map(() => hand.make(body, 'sc-pill', '<span>+1</span>'));
  const icon = $('.i', feed), here = (i: number, t: number) => give(t, COME[i] + .52, 0, 1.9, .86);
  return { long: ON + 1.3, draw(t) {
    const on = io(t, ON, ON + .75); figures.forEach(([e, steps]) => hand.odo(e, steps, t));
    hand.put(icon, { s: 1 + COME.reduce((a, T) => a + .34 * Math.exp(-6 * Math.max(0, t - T)) * io(t, T - .1, T), 0), r: COME.reduce((a, T) => a + 16 * thud(t, T, 0, .5), 0) });
    hand.style(feed, 'background', `color-mix(in srgb, var(--k) ${(14 * COME.reduce((a, T) => a + io(t, T - .16, T) * (1 - io(t, T + .5, T + 1)), 0)).toFixed(1)}%, transparent)`);
    fresh.forEach(({ e, bar, sign, T, says, steps }, i) => {
      const f = t - T - .08, p = smooth(f / .5), pill = pills[i], flies = f > 0 && f < .52; hand.style(pill, 'visibility', flies ? 'visible' : 'hidden');
      if (flies) { const w = lerp(30, 34, p), h = lerp(20, 3, smooth((p - .45) / .55)); hand.style(pill, 'width', `${w.toFixed(1)}px`); hand.style(pill, 'height', `${h.toFixed(1)}px`); hand.put(pill, { x: lerp(A[0] - 15, B[0], p), y: lerp(A[1] - 10, B[1], p) - 46 * Math.sin(Math.PI * p) * (1 - p * .4), s: spring(f, 3, .6) }); hand.style(pill.firstElementChild as HTMLElement, 'opacity', String(1 - smooth(p * 2.2))); }
      const y = (here(i, t) - 1 + (i ? 0 : here(1, t))) * H - on * 2 * H; hand.style(e, 'visibility', t > T + .5 && y > -H ? 'visible' : 'hidden'); hand.put(e, { y: y + (i ? 0 : thud(t, COME[1] + .75, 0, 1.4)) });
      const run = Math.min(1, Math.max(0, (t - T - .9) / 1.35)), left = 34 / 640, end = io(t, T + 2.28, T + 2.6); bar.style.clipPath = `inset(0 ${(100 * (1 - (left + (1 - left) * (run * .45 + smooth(run) * .55)))).toFixed(2)}% 0 ${(end * 100).toFixed(2)}% round 2px)`;
      hand.odo(says, steps, t); const got = spring(t - T - 2.35, 2.5, .62); hand.put(sign, { s: Math.max(0, got) }); e.classList.toggle('sc-done', t > T + 2.35);
    });
    rows.forEach((e, i) => hand.put(e, { y: (here(0, t) + here(1, t) - 2 * on) * H + COME.reduce((a, T) => a + thud(t, T + .74, i, 1.6), 0) }));
  } };
};
