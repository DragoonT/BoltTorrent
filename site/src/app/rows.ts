// The list since 2.9: a table with headings (views/list/row.rs, plan.rs, face.rs, lately.rs). Before a name stands the kind of the file, under it the size and the labels, and beside it four columns:
// how much is here, or the copies given away, over a thin bar; the last 24 hours; the total; what goes on now. A download is blue, a seed has the accent, and what stands is paler.
import { cx, each, ic, when } from './kit';
import { speed, type Torrent } from './demo';

/* ---- where the columns stand (plan.rs) ---- */
/** The longest name, and the widest words of the last column, in pixels */
export interface Need { name: number; now: number }
export interface Plan { name: number; way: number; day: number; sum: number; now: number; apart: number; pic: number }
const between = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v));
/** The plan of a list `w` wide: first the day goes, then the total, then the bar gets shorter. What is left over is shared */
export function fit(w: number, need: Need): Plan {
  const p: Plan = { name: 0, way: 150, day: 111, sum: 72, now: need.now, apart: 0, pic: 38 }, easy = between(need.name, 170, 300);
  const room = () => w - (15 + (p.pic ? p.pic + 13 : 0)) - (24 + p.apart) - p.way - (p.day ? p.day + 26 + p.apart : 0) - (p.sum ? p.sum + 16 + p.apart : 0) - (18 + p.apart) - (52 + p.now), short = () => easy - room();
  if (short() > 0) p.day = 0; if (short() > 0) p.sum = 0; if (short() > 0) p.way = Math.max(100, p.way - short()); if (short() > 0) p.pic = 30; if (170 - room() > 0) { p.pic = 0; p.apart = -7; }
  let rest = room() - Math.max(need.name, 170) - 24;
  if (rest > 0 && p.day) { const a = Math.min(rest * .4, 100), b = Math.min(rest * .18, 48); p.way = Math.floor(p.way + a); p.day = Math.floor(p.day + b); rest -= a + b; p.apart = Math.floor(between(rest / 5, 0, 220)); }
  p.name = Math.floor(Math.max(0, room())); return p;
}
/** The plan as the style of a list (app.css, .a-tb) */
export const lay = (p: Plan) => `--name:${p.name}px;--way:${p.way}px;--day:${p.day}px;--sum:${p.sum}px;--now:${p.now}px;--apart:${p.apart}px;--pic:${p.pic}px`;

/* ---- a row ---- */
const KIND: Record<string, string> = { arch: 'ISO', osm: 'ZIP', kdenlive: 'MKV', fedora: 'ISO', freesound: 'FLAC', godot: 'ZIP', sintel: 'MKV', bunny: 'MKV' };
/** What each of the last 24 hours moved, 0 to 1 */
const NONE = Array<number>(24).fill(0), DAY: Record<string, number[]> = {
  arch: [...NONE.slice(1), 1], osm: [...NONE.slice(1), 1], kdenlive: [...NONE.slice(1), 1], fedora: NONE, freesound: [...NONE.slice(2), 1, 0],
  godot: [0, .57, .5, .64, .57, 0, 0, 0, 0, 0, 0, 0, .43, .5, .57, .57, .6, .57, .64, .7, .64, .84, .77, .7], sintel: [0, .54, .6, .7, .54, 0, 0, 0, 0, 0, 0, 0, .6, .67, .64, .5, .57, .47, .6, .5, .64, .8, .87, 1], bunny: [0, .5, .54, .6, .6, 0, 0, 0, 0, 0, 0, 0, .43, .57, .5, .5, .64, .6, .54, .6, .8, .87, .77, .94],
};
export const kindOf = (t: Torrent) => KIND[t.id] ?? (t.kind === 'film' ? 'MKV' : 'ISO');
export const day = (v: readonly number[]) => `<span class="d" aria-hidden="true">${each(v, (x) => `<i${x ? ` style="--h:${x}"` : ''}></i>`)}</span>`;
/** A figure and its unit: "866 MB" as 866 and a grey MB */
const amount = (s: string) => { const [n, u = ''] = s.split(' '); return `<b>${n}</b><small>${u}</small>`; };
export const face = (kind: string) => `<span class="a-face" translate="no">${kind}</span>`;
/** The last column: a speed on a tint of its colour, or words */
export const now = (t: Torrent) => { const v = t.state === 'down' ? t.down : t.state === 'up' ? t.up : 0; return v ? `${t.state === 'down' ? '↓' : '↑'} ${speed(v)}` : { down: 'No peers yet', queued: t.place === '1st in line' ? 'Next in line' : t.place ?? '', paused: 'Paused', up: 'Seeding', done: 'Limit reached' }[t.state]; };

export const row = (t: Torrent, on = false, live = false) => {
  const whole = t.part === 1, fast = (t.state === 'down' && t.down > 0) || (t.state === 'up' && t.up > 0), e = live ? 'button' : 'div', copies = t.ratio.toFixed(t.ratio < .1 ? 2 : 1);
  return `<${live ? 'button type="button"' : e} ${cx('a-row', on && 'on', `is-${t.state}`, whole ? 'gives' : 'comes')} data-id="${t.id}"${when(live, ` aria-pressed="${on}"`)}>${face(kindOf(t))}
<span class="n"><b class="nm">${t.name}</b><span class="l"><span>${t.size}</span>${when(t.cat, `<span class="a-cat is-${t.cat}">${t.cat}</span>`)}${when(t.state === 'done', '<span>ratio 2.00 of 2.00</span>')}</span></span>
<span class="w"><span class="wl"><span class="p"><b>${whole ? copies : Math.floor(t.part * 100)}</b><small>${whole ? '×' : '%'}</small></span><span class="g">${whole ? 'limit 2×' : t.state === 'down' && t.left !== '∞' ? `${t.left} left` : ''}</span></span><span class="strip"><i style="width:${((whole ? Math.min(1, t.given) : t.part) * 100).toFixed(2)}%"></i></span></span>
${day(DAY[t.id] ?? DAY.arch)}<span class="s">${t.state === 'queued' && !t.part ? '' : `${ic(whole ? 'arrow-up' : 'arrow-down', 12)}${amount(whole ? t.sent : t.have)}`}</span><span ${cx('v', !fast && 'off')}>${now(t)}</span><span class="m">${ic('ellipsis')}</span></${e}>`;
};
export const heads = () => `<div class="a-th"><span class="n">Name</span><span class="w">Done · copies</span><span class="d">Last 24 hours</span><span class="s">Total</span><span class="v">Activity</span></div>`;
/** The list as a card: its headings, and the rows under them */
export const table = (rows: string, plan?: Plan) => `<div class="a-list a-tb"${plan ? ` style="${lay(plan)}"` : ''}>${heads()}${rows}</div>`;
