// Bring everything. At first the old program stands there, grey, with the same eight torrents. A line goes over it, and what it has passed is the new one: the list stays where it is, only the program around it changes.
// Once, when the window is seen for the first time.
//  .55 the line sets out · 1.75 it is over · a bar fills when the line has gone by
import { $, $$ } from '../../util';
import type { Scene } from '../acts';
import { io, spring } from '../time';

const FROM = .55, TO = 1.75;
/** The old program is nobody's portrait: a title, grey blocks for its buttons and filters, and the names in their places */
const blocks = (x: number, y: number, w: number[], h: number, gap: number, down = false) => w.map((v, i) => { const at = down ? [x, y + i * (h + gap)] : [x + w.slice(0, i).reduce((a, b) => a + b + gap, 0), y]; return `<i style="left:${at[0]}px;top:${at[1]}px;width:${v}px;height:${h}px"></i>`; }).join('');
export const arrive: Scene = ({ app, hand, k }) => {
  const a = app.getBoundingClientRect(), W = app.offsetWidth, rows = $$('.c-row', app), bars = rows.map((r) => $('.pr > i > i', r)), at = (e: Element) => { const r = e.getBoundingClientRect(); return { x: (r.left - a.left) / k, y: (r.top - a.top) / k, w: r.width / k, h: r.height / k }; };
  const name = rows.map((r) => at($('.nm > span:last-child', r))), row = rows.map(at), bar = bars.map((b) => at(b.parentElement!)), pane = at($('.c-pane', app)), side = at($('.c-side', app)).w;
  const was = hand.make(app, 'sc-was', `<b translate="no">qBittorrent</b>${blocks(20, 49, [30, 32, 34, 42, 30], 8, 18)}${blocks(20, 72, Array(10).fill(22), 22, 14)}${blocks(20, 118, [74, 96, 112, 84, 104, 70, 92, 88], 10, 20, true)}${blocks(20, 384, [66, 90, 102, 78], 10, 20, true)}
<u style="left:0;top:104px;width:100%;height:1px"></u><u style="left:${side}px;top:104px;width:1px;height:100%"></u><u style="left:${side}px;top:${pane.y}px;width:100%;height:1px"></u>${blocks(side + 20, pane.y + 14, [64, 72, 58, 80, 66], 12, 26)}${blocks(side + 20, pane.y + 56, [300, 260, 330, 280, 240], 9, 22, true)}${blocks(side + 520, pane.y + 56, [260, 300, 230, 270, 250], 9, 22, true)}
${rows.map((r, i) => `<span translate="no" style="left:${name[i].x}px;top:${row[i].y}px;line-height:${row[i].h}px">${$('.nm > span:last-child', r).innerHTML}</span><em style="left:${bar[i].x}px;top:${row[i].y + 9}px"><i style="width:${bars[i].style.width}"></i></em>${blocks(bar[i].x + 160, row[i].y + row[i].h / 2 - 4, [70, 34, 30, 56, 48], 8, 46)}`).join('')}`);
  const line = hand.make(app, 'sc-line-now'); bars.forEach((b) => { hand.style(b, 'transition', 'none'); hand.style(b, 'transform-origin', '0 50%'); });
  return { long: 2.7, draw(t) {
    const x = io(t, FROM, TO) * (W + 8) - 4; hand.style(was, 'clip-path', `inset(0 0 0 ${Math.max(0, x).toFixed(1)}px)`); hand.put(line, { x }); hand.style(line, 'visibility', x > -3 && x < W + 3 ? 'visible' : 'hidden');
    // the moment the line stands over the bars, each a little later than the one above
    const T = FROM + (TO - FROM) * .47; bars.forEach((b, i) => hand.put(b, { sx: Math.max(0, spring(t - T - i * .035, 1.5, .8)) }));
  } };
};
arrive.once = true; arrive.opens = .42;
