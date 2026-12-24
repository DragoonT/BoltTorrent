// Search without a browser. Nobody points here, somebody types. On Enter the word runs along the field and drops out of it, and it is the tab of its search; then the sites answer one after the other, and what
// they have falls out from under the head of the table, each to its place by the number of seeds: the rows that are there make room first.
//  0.5 the old search goes · 1.15 the word is typed · 2.0 Enter · 2.6 LinuxTracker, 3 · 3.5 Jackett, 2 between them · 4.3 Open Films, 1 · 5 still
import { $, $$ } from '../../util';
import type { Scene } from '../acts';
import { give, into, io, lerp, smooth, spring, tap, thud, type Steps } from '../time';

const CLEAR = .5, TYPE = 1.15, ENTER = 2.02, LAND = ENTER + .44, ANSWERS = [2.62, 3.5, 4.3], BY = [0, 1, 1, 0, 0, 2], TURN = [0, 0, 1, 1, 2, 0];
export const search: Scene = ({ app, hand, k }) => {
  const box = $('.rf-box', app), field = $('span', box), word = field.textContent!, tab = $('.rf-tab.on', app), body = $('.db', app), rows = $$('.rf-table > div:not(.hd)', app), H = rows.map((r) => r.getBoundingClientRect().height / k), Y = H.map((_, i) => H.slice(0, i).reduce((a, b) => a + b, 0));
  const at = BY.map((site, i) => ANSWERS[site] + TURN[i] * .075), all = H.reduce((a, b) => a + b, 0), place = (e: Element) => { const a = e.getBoundingClientRect(), b = body.getBoundingClientRect(); return [(a.left - b.left) / k, (a.top - b.top) / k]; };
  const text = document.createRange(); text.selectNodeContents(field); const from = [(text.getBoundingClientRect().left - body.getBoundingClientRect().left) / k, (text.getBoundingClientRect().top - body.getBoundingClientRect().top) / k], [tx, ty] = place(tab), to = [tx + 9.6, ty + 4.4];
  hand.text(field, ''); const typed = hand.make(field, 'sc-typed'), copy = hand.make(body, 'sc-word', word), under = hand.make(tab, 'sc-under'), asks = hand.make($('.rf-tabs', app), 'sc-asks'), count = $('small', tab), cross = $('.rf-only', tab), counts: Steps = [count.textContent!, [CLEAR + .3, '0'], [at[4] + .05, '3'], [at[2] + .05, '5'], [at[5] + .05, '6']];
  hand.style(tab, 'position', 'relative'); hand.style(tab, 'box-shadow', 'none'); hand.style($('.rf-tabs', app), 'position', 'relative');
  rows.forEach((r, i) => { hand.style(r, 'position', 'relative'); hand.style(r, 'z-index', String(9 - i)); hand.style(r, 'background', 'var(--surface)'); });
  const key = (i: number) => TYPE + i * .1 + [0, .03, -.01, .02, .05, .01][i % 6];
  return { long: 7.6, draw(t) {
    const n = t < CLEAR ? word.length : t < TYPE - .1 ? Math.max(0, word.length - Math.floor((t - CLEAR) / .035)) : [...word].filter((_, i) => t >= key(i)).length, now = word.slice(0, n); if (typed.textContent !== now) typed.textContent = now;
    hand.style(typed, 'border-color', t > ENTER + .6 || (Math.floor(t * 2) % 2 && !(t > TYPE - .15 && t < ENTER)) ? 'transparent' : 'currentColor');
    hand.style(box, 'border-color', t > CLEAR && t < ENTER + .5 ? 'var(--text)' : 'var(--text-3)'); hand.put(box, { s: 1 - .012 * tap(t, ENTER) });
    // the word goes along the field first and then down, so it crosses nothing, and gets the size of a tab on the way
    const f = smooth((t - ENTER) / (LAND - ENTER)), flies = t > ENTER && t < LAND; hand.style(copy, 'visibility', flies ? 'visible' : 'hidden');
    if (flies) hand.put(copy, { x: lerp(from[0], to[0], 1 - (1 - f) ** 2.4), y: lerp(from[1], to[1], f ** 2.6), s: lerp(1, 14.5 / 15.5, f) });
    const gone = into(t, CLEAR, CLEAR + .2), here = t >= LAND, line = here ? spring(t - LAND, 2, .8) : 1 - gone;
    hand.put(tab, { y: here ? thud(t, LAND, 0, 2) : -9 * gone, clip: here ? 'none' : `inset(${(gone * 100).toFixed(1)}% -4px -2px -4px)` }); hand.put(under, { sx: Math.max(0, line) });
    const pop = here ? spring(t - LAND - .06, 2.6, .66) : 1; hand.put(count, { s: pop }); hand.put(cross, { s: here ? spring(t - LAND - .14, 2.6, .66) : 1 }); hand.odo(count, counts, t);
    // while a site is still to answer
    const waits = io(t, LAND, LAND + .1) * (1 - io(t, ANSWERS[2], ANSWERS[2] + .2)); hand.put(asks, { x: ((t * 620) % 1250) - 190, o: waits });
    const room = (j: number) => (t < CLEAR + .6 ? 1 : give(t, at[j] - .07, 0, 2, .86));
    rows.forEach((r, i) => {
      const slot = H.reduce((a, h, j) => (j < i ? a + h * room(j) : a), 0); let y = slot;
      if (t < CLEAR + .7) y = Y[i] + (all + 260) * into(t, CLEAR + (5 - i) * .03, CLEAR + .32 + (5 - i) * .03); else y = lerp(-H[i] - 1, slot, spring(t - at[i], 1.7, .86)) + at.reduce((a, T, j) => (j < i && T > at[i] ? a + thud(t, T + .22, i - j, 1.6) : a), 0);
      hand.style(r, 'visibility', t > CLEAR + .7 && t < at[i] ? 'hidden' : 'visible'); hand.put(r, { y: y - Y[i], clip: y < 0 ? `inset(${(-y).toFixed(1)}px 0 0)` : 'none' });
    });
  } };
};
