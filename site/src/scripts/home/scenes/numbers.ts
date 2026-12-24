// Know your numbers. A month becomes a year: the lifted place in the row of periods slides over, thirty columns sink into the line and twelve grow out of it, a wave from the left, and the four
// figures turn. Then the same way back. The first time the month itself grows, and the awards come up onto their shelf.
//  1.2 "12 months" is pressed · 1.3 to 2.2 the wave · 5.2 "30 days" is pressed · 5.3 to 6.2 back
import { get } from '../../../app/lazy';
import { $, $$ } from '../../util';
import type { Scene } from '../acts';
import type { Way } from '../pointer';
import { hover, io, lerp, smooth, spring, tap, type Steps } from '../time';

let year: HTMLElement | undefined;
const parts = (path: Element, hand: Parameters<Scene>[0]['hand']) => {
  const svg = path.parentElement!, cls = path.getAttribute('class')!; hand.style(path as SVGElement, 'display', 'none');
  return path.getAttribute('d')!.split(/(?=M)/).map((d) => { const p = document.createElementNS('http://www.w3.org/2000/svg', 'path'); p.setAttribute('class', cls); p.setAttribute('d', d); hand.add(svg, p); return { p, x: parseFloat(d.slice(1)) / 1530 }; });
};
export const numbers: Scene = ({ app, hand, at, far, point, times }) => {
  const opening = !times, start = opening ? 1.9 : 0, YEAR = start + 1.2, MONTH = YEAR + 4, chart = $('.sts-chart', app), far12 = year!.querySelector('.sts-chart')!.cloneNode(true) as HTMLElement, seg = $$('.sts-seg:first-child > span', app), on = seg[2], next = seg[3];
  const month = [parts($('.sent', chart), hand), parts($('.got', chart), hand)], names = $$('.x, .y', chart); hand.add(chart.parentElement!, far12); hand.style(far12, 'pointer-events', 'none');
  const twelve = [parts($('.sent', far12), hand), parts($('.got', far12), hand)], theirs = $$('.x, .y', far12); $$(':scope > i', far12).forEach((e) => hand.style(e, 'visibility', 'hidden'));
  const zeroOf = (c: HTMLElement) => ($$('.y', c)[1].offsetTop + 7) * 1.25, zero = [zeroOf(chart), zeroOf(far12)];
  const cards = $$('.sts-figures .sts-card', app), others = [...year!.querySelectorAll('.sts-figures .sts-card')], figures = cards.flatMap((c, i) => ['.n b', '.n span', '.f'].map((q, j) => { const e = $(q, c), was = e.textContent!, now = others[i].querySelector(q)!.textContent!; return { e, was, now, html: e.innerHTML, theirs: others[i].querySelector(q)!.innerHTML, at: i * .07 + j * .03, figure: j === 0 }; }));
  const by = $('.sts-traffic .sts-head b', app), was = by.textContent!, now = year!.querySelector('.sts-traffic .sts-head b')!.textContent!, dates = $('.dates', app), from = dates.textContent!, dated = year!.querySelector('.dates')!.textContent!, thumb = hand.make($('.sts-seg', app), 'sc-thumb'), a = on.offsetLeft, b = next.offsetLeft, wa = on.offsetWidth, wb = next.offsetWidth; hand.style($('.sts-seg', app), 'position', 'relative'); hand.cls(on, 'sts-on', false); [on, next].forEach((e) => { hand.style(e, 'position', 'relative'); hand.style(e, 'z-index', '1'); });
  const cups = opening ? [$('.sts-shelf .big', app), ...$$('.sts-shelf .cups > div', app)] : [], way: Way = [[YEAR - 1.05, ...far(1.02, 1.1)], [YEAR - .16, ...at(next, .62, .74), .9, -.16], [YEAR + 1.4, ...far(.94, .62), .9, -.2], [MONTH - .16, ...at(on, .62, .74), .9, .18], [MONTH + 1.3, ...far(1.03, 1.1), .95, -.2]];
  return { long: MONTH + 1.9, draw(t) {
    const k = io(t, YEAR, YEAR + .26) - io(t, MONTH, MONTH + .26); hand.style(thumb, 'width', `${lerp(wa, wb, k).toFixed(1)}px`); hand.put(thumb, { x: lerp(a, b, k) }); hand.style(on, 'color', k < .5 ? 'var(--text)' : 'var(--text-2)'); hand.style(next, 'color', k < .5 ? 'var(--text-2)' : 'var(--text)');
    hand.put(on, { s: 1 - .06 * tap(t, MONTH) }); hand.put(next, { s: 1 - .06 * tap(t, YEAR) + .02 * hover(t, YEAR) });
    // each column stands on the line and grows from it, the left ones first
    const grow = (set: { p: SVGElement; x: number }[][], z: number, h: (x: number) => number) => set.forEach((s) => s.forEach(({ p, x }) => { hand.style(p, 'transform', `translateY(${z}px) scaleY(${Math.max(0, h(x)).toFixed(4)}) translateY(${-z}px)`); }));
    grow(month, zero[0], (x) => (opening && t < YEAR ? spring(t - .15 - x * .8, 1.5, .72) : 1) * (1 - smooth((t - YEAR - .06 - x * .42) / .3)) + spring(t - MONTH - .34 - x * .5, 1.6, .74)); grow(twelve, zero[1], (x) => spring(t - YEAR - .34 - x * .5, 1.6, .74) * (1 - smooth((t - MONTH - .06 - x * .42) / .3)));
    const half = (from: number, back: number) => Math.max(0, 1 - io(t, from, from + .2)) + io(t, back + .4, back + .62); names.forEach((e) => hand.style(e, 'opacity', String(Math.min(1, half(YEAR + .05, MONTH))))); theirs.forEach((e) => hand.style(e, 'opacity', String(Math.min(1, io(t, YEAR + .4, YEAR + .62) * (1 - io(t, MONTH + .05, MONTH + .25))))));
    figures.forEach(({ e, was, now, html, theirs: rich, at: d, figure }) => {
      const list: Steps = opening && figure ? ['0', [.35 + d * 1.6, was], [YEAR + .1 + d, now], [MONTH + .1 + d, was]] : [was, [YEAR + .1 + d, now], [MONTH + .1 + d, was]]; const last = [...list].reverse().find((s, i, l) => (Array.isArray(s) ? t >= s[0] : i === l.length - 1))!, T = Array.isArray(last) ? last[0] : -9, still = t - T > .7;
      // at rest a line has its own colours again
      if (still && !figure) { const h = Array.isArray(last) && last[1] === now ? rich : html; if (e.dataset.at !== String(T)) { hand.text(e, ''); e.innerHTML = h; e.dataset.at = String(T); } } else { delete e.dataset.at; hand.odo(e, list, t); }
    });
    hand.odo(dates, [from, [YEAR + .12, dated], [MONTH + .12, from]], t); hand.odo(by, [was, [YEAR + .2, now], [MONTH + .2, was]], t);
    cups.forEach((e, i) => { const T = .5 + i * .12, c = spring(t - T, 1.9, .62); hand.style(e, 'visibility', t > T ? 'visible' : 'hidden'); hand.put(e, { y: 46 * (1 - c), s: lerp(.55, 1, c) }); });
    point(t, way, [YEAR, MONTH]);
  } };
};
// the year stands on a page of its own, in the language of this one; and the first time there is nothing on the chart yet
numbers.ready = async () => { year ??= await get('year'); };
numbers.opens = true;
