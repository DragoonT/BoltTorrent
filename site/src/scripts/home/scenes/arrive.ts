// Bring everything. The torrents of the other program come over into the table, one after the other, and whatever counts them counts along: once, when the window is seen for the first time.
//  .3 the first one comes, each next one a tenth of a second later · 1.3 the last one is there
import { catFilters, statusFilters } from '../../../app/classic';
import { torrents } from '../../../app/demo';
import { $, $$ } from '../../util';
import type { Scene } from '../acts';
import { out, spring, thud } from '../time';

const FIRST = .3, EACH = .115;
export const arrive: Scene = ({ app, hand }) => {
  const rows = $$('.c-row', app), W = rows[0].offsetWidth, side = $('.c-side', app), pane = $('.c-pane', app), here = rows.map((_, i) => FIRST + i * EACH + .2), bars = rows.map((r) => $('.pr > i > i', r)), all = $('.c-status b', app);
  const counts = [...statusFilters.map(([id, , , , is]) => [id, is] as const), ...catFilters.map(([id, , , is]) => [id, is] as const)].map(([id, is]) => [$(`[data-filter="${id}"] small`, app), is] as const), trackers = $$('[data-filter^="t-"] small', app), whole = all.textContent!;
  hand.style($('.c-body', app), 'overflow', 'hidden'); bars.forEach((b) => { hand.style(b, 'transition', 'none'); hand.style(b, 'transform-origin', '0 50%'); });
  return { long: 3, draw(t) {
    hand.put(side, { x: -side.offsetWidth * (1 - out(t, 0, .7)) }); hand.put(pane, { y: pane.offsetHeight * (1 - out(t, .45, 1.15)) });
    rows.forEach((r, i) => { const T = FIRST + i * EACH; hand.put(r, { x: W * (1 - spring(t - T, 1.25, .86)) }); hand.put(bars[i], { sx: Math.max(0, spring(t - T - .28, 1.3, .9)) }); });
    const n = here.filter((T) => t >= T).length, came = torrents.slice(0, n);
    counts.forEach(([e, is]) => { hand.text(e, String(came.filter(is).length)); hand.put(e, { y: here.reduce((a, T, i) => a + (is(torrents[i]) ? thud(t, T, 0, -1.6) : 0), 0) }); }); trackers.forEach((e) => hand.text(e, String(n))); hand.text(all, n === 8 ? whole : String(n));
  } };
};
arrive.once = arrive.calm = true; arrive.opens = .4;
