// Tablo's list as a table (list/table.rs): groups with their sums, the last day as small bars, a line of totals.
import { cx, each, ic, meter, when } from '../kit';
import { speed, stateIcon, torrents, type Torrent } from '../demo';
import { demo, frame, hero, listHead } from '../tablo';

/** The half an hour on a tile as wide as the window: 116 columns */
const halfHour = [.15, .15, .15, .17, .17, .19, .19, .17, .17, .17, .17, .15, .13, .13, .11, .13, .27, .61, .63, .61, .59, .57, .61, .65, .59, .53, .42, .4, .42, .4, .4, .36, .4, .44, .42, .46, .53, .61, .69, .69, .72, .72, .72, .65, .65, .63, .67, .72, .67, .63, .76, .8, .88, .91, .84, .69, .69, .61, .57, .57, .53, .53, .57, .57, .67, .8, .82, .86, .84, .88, 1, .86, .88, .84, .82, .8, .67, .61, .59, .72, .72, .86, .8, .8, .82, .78, .72, .63, .55, .53, .53, .59, .61, .63, .69, .69, .74, .78, .8, .84, .8, .76, .67, .59, .55, .53, .55, .57, .63, .72, .82, .84, .88, .95, .93, .88];

/** What only the table tells of a torrent: its words, what it sent, when it was added, and the 24 hours in fifteenths of a pixel row */
interface More { words?: string; quiet?: boolean; sent: string; added: string; day?: number[] }
const more: Record<string, More> = {
  arch: { sent: '42.8 MB', added: '09:13', day: [6, 7, 9, 6, 6, 6, 11, 8, 15, 19, 13, 12, 7, 4, 7, 0, 0, 0, 0, 0, 4, 5, 6, 4] },
  osm: { sent: '44.0 MB', added: '09:13', day: [7, 6, 5, 8, 5, 8, 7, 15, 19, 9, 15, 16, 12, 7, 5, 0, 0, 0, 0, 0, 3, 3, 6, 4] },
  kdenlive: { sent: '22.2 MB', added: '09:13', day: [8, 11, 5, 11, 9, 11, 17, 15, 19, 17, 15, 11, 14, 11, 7, 0, 0, 0, 0, 0, 5, 5, 7, 6] },
  fedora: { words: 'queued #1', quiet: true, sent: '', added: '09:13' },
  godot: { sent: '140 MB', added: '09:13', day: [7, 6, 7, 10, 9, 7, 16, 11, 19, 18, 17, 12, 13, 12, 7, 0, 0, 0, 0, 0, 4, 5, 8, 5] },
  sintel: { sent: '3.1 GB', added: 'Sun', day: [5, 6, 5, 10, 6, 13, 13, 18, 11, 17, 19, 12, 11, 10, 5, 0, 0, 0, 0, 0, 3, 6, 5, 5] },
  freesound: { words: 'paused', quiet: true, sent: '18.9 MB', added: 'yesterday', day: [6, 11, 7, 4, 6, 9, 9, 10, 19, 13, 17, 16, 10, 7, 3, 0, 0, 0, 0, 0, 2, 5, 3, 6] },
  bunny: { words: 'limit reached', quiet: true, sent: '1.7 GB', added: 'Fri', day: [10, 8, 8, 8, 7, 12, 8, 14, 19, 10, 16, 9, 7, 9, 6, 0, 0, 0, 0, 0, 4, 6, 4, 8] },
};
/** A figure and its unit, which all begin on one line */
const qty = (t: string) => { const [n, unit] = t.split(' '); return t && `${n}<small>${unit}</small>`; };
const cell = (c: string, t = '') => `<span class="${c}">${t}</span>`;
const spark = (day: number[]) => `<svg viewBox="0 0 96 15" width="96" height="15" aria-hidden="true">${each(day, (v, i) => { const h = v ? v * .8 : .8; return `<rect ${v ? '' : 'class="no" '}x="${i * 4}" y="${(15 - h).toFixed(1)}" width="2.4" height="${h.toFixed(1)}"/>`; })}</svg>`;
const heads: [string, string][] = [['Name', 'nm'], ['Category', 'ca'], ['State', 'wo'], ['Done · copies', 'pr'], ['Down', 'dn'], ['Up', 'ul'], ['24 hours', 'da'], ['Peers', 'pe'], ['Size', 'sz'], ['Sent', 'sn'], ['Added', 'ad']];

const line = (t: Torrent, on: boolean) => {
  const m = more[t.id], [icon, solid] = stateIcon[t.state], whole = t.part === 1, still = t.state === 'queued' || t.state === 'paused' || t.state === 'done';
  const bar = t.state === 'done' ? '<i class="tb-road"><i></i><i></i><i></i></i>' : meter(whole ? t.ratio : t.part, 5), n = whole ? t.ratio.toFixed(t.ratio < .1 ? 2 : 1) : String(Math.floor(t.part * 100));
  return `<div ${cx('tb-row', on && 'tb-on', still && 'still')}><span class="nm">${ic(icon, 16, solid)}<b>${t.name}</b>${when(on, `<span class="tb-tools">${ic('pause')}${ic('folder-open')}${ic('ellipsis')}</span>`)}</span>${cell('ca', t.cat && `<i class="${t.cat.toLowerCase()}"></i>${t.cat}`)}<span ${cx('wo', m.quiet && 'quiet')}>${m.words ?? when(t.state === 'down', `${t.left} left`)}</span>
<span class="pr"><span class="bar">${bar}</span><b ${cx(!t.part && 'none')}>${n}</b><small>${whole ? '×' : '%'}</small></span>${cell('dn', t.down ? qty(speed(t.down)) : '')}${cell('ul', t.up ? qty(speed(t.up)) : '')}${cell('da', m.day && spark(m.day))}${cell('pe', t.peers ? String(t.peers) : '')}${cell('sz', qty(t.size))}${cell('sn', qty(m.sent))}${cell('ad', m.added)}</div>`;
};
type Sum = [down: string, up: string, peers: string, size: string, sent: string];
const sums = ([dn, up, pe, sz, se]: Sum) => `<span class="ca"></span><span class="wo"></span><span class="pr"></span>${cell('dn', qty(dn))}${cell('ul', qty(up))}${cell('da')}${cell('pe', pe)}${cell('sz', qty(sz))}${cell('sn', qty(se))}${cell('ad')}`;
const groups: [string, Torrent['state'][], Sum][] = [['Downloading', ['down', 'queued'], ['7.5 MB/s', '232 KB/s', '37', '13.8 GB', '109 MB']], ['Seeding', ['up'], ['', '1.1 MB/s', '5', '6.1 GB', '3.3 GB']], ['Stopped', ['paused', 'done'], ['', '', '', '1.8 GB', '1.7 GB']]];

export const table = () => frame(`${hero(demo, { v: halfHour, w: 742.4, marks: [611, 685] })}${listHead(false, 'table')}<div class="tb-card"><div class="tb-head">${each(heads, ([t, c]) => `<span ${cx(c, c === 'wo' && 'tb-on')}>${t}${when(c === 'wo', ic('chevron-up', 12))}</span>`)}${ic('columns-3')}</div>
${each(groups, ([name, states, sum]) => { const of = torrents.filter((t) => states.includes(t.state)); return `<div class="tb-group"><span class="nm"><i>${ic('chevron-down', 12)}</i><b>${name}</b><small>${of.length}</small></span>${sums(sum)}</div>${each(of, (t) => line(t, t.id === 'arch'))}`; })}
<div class="tb-foot"><span class="nm">Total</span>${sums(['7.5 MB/s', '1.3 MB/s', '42', '21.7 GB', '5.1 GB'])}</div></div>`, '');
