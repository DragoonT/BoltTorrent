// The Classic look: menus, a toolbar, filters, a table and tabs with the details below (views/classic, details/pane.rs).
import { wordmark } from '../data/letters';
import { caption, cx, dice, each, help, ic, key, pieceMap, pieces, when } from './kit';
import { speed, stateIcon, torrents, type Torrent } from './demo';

const kinds: Record<Torrent['kind'], [string, string]> = { disc: ['disc', '#3b82f6'], archive: ['archive', '#8b5cf6'], film: ['film', '#ec4899'], music: ['music', '#f59e0b'], code: ['code', '#0891b2'] };
const words: Record<Torrent['state'], string> = { down: 'Downloading', queued: 'Queued', paused: 'Paused', up: 'Seeding', done: 'Limit reached' };
export const kindIcon = (k: Torrent['kind']) => `<span class="c-kind" style="--c:${kinds[k][1]}">${ic(kinds[k][0], 12)}</span>`;
const inf = '∞', no = '<em>—</em>';

/** Classic's title bar with its menus */
export const classicTitle = () => `<div class="c-title"><svg class="c-logo" viewBox="0 0 100 100" aria-hidden="true"><rect width="100" height="100" rx="22" fill="#e4f21a"/><path fill="#0a0a0b" transform="translate(20.4 14) scale(.715) translate(-256.95 0)" d="${wordmark.bolt}"/></svg><b>BoltTorrent</b><span class="menus">${each(['File', 'Edit', 'Torrent', 'View', 'Tools', 'Help'], (m) => `<span>${m}</span>`)}</span><span class="a-space"></span>${caption()}</div>`;
const tool = (icon: string, word = '', cls = '') => `<span ${cx('c-tool', cls, word && 'c-word')}>${ic(icon)}${word}</span>`, sep = '<i class="c-sep"></i>';
export const classicTools = (live = false) => `<div class="c-tools"><span class="c-add">${ic('plus')}Add torrent</span>${sep}${tool('link', 'Link', 'box')}${tool('telescope')}${tool('rss')}${sep}${live ? `<button type="button" class="c-tool c-word off" data-act="start" disabled>${ic('play')}Start</button><button type="button" class="c-tool c-word" data-act="stop">${ic('pause')}Pause</button>` : tool('play', 'Start', 'off') + tool('pause', 'Pause')}${tool('trash', 'Remove')}${sep}${tool('circle-chevron-up', '', 'off')}${tool('circle-chevron-down')}${tool('folder-open')}${sep}${tool('feather')}<span class="a-space"></span>
<span class="c-find">${ic('search')}${live ? '<input type="text" placeholder="Filter torrents" aria-label="Filter torrents" autocomplete="off" spellcheck="false" />' : '<span>Filter torrents</span>'}${key('Ctrl+F')}<i>${ic('list-filter')}</i></span>${tool('table-2')}<span class="c-limits">${ic('arrow-down', 12)}<b>${inf}</b>${ic('arrow-up', 12)}<b>${inf}</b></span>${tool('settings')}</div>`;

export const statusFilters: [string, string, string, string, (t: Torrent) => boolean][] = [
  ['all', 'All', 'layers', '', () => true], ['active', 'Active', 'arrow-up-down', 'blue', (t) => t.down + t.up > 0], ['down', 'Downloading', 'circle-arrow-down', 'blue', (t) => t.state === 'down'], ['up', 'Seeding', 'circle-arrow-up', 'green', (t) => t.state === 'up'],
  ['done', 'Completed', 'circle-check', 'green', (t) => t.part === 1], ['stopped', 'Stopped', 'circle-pause', 'grey', (t) => t.state === 'paused' || t.state === 'done'], ['queued', 'Queued', 'clock', 'grey', (t) => t.state === 'queued'],
];
export const catFilters: [string, string, string, (t: Torrent) => boolean][] = [['linux', 'Linux', '#3b82f6', (t) => t.cat === 'Linux'], ['video', 'Video', '#8b5cf6', (t) => t.cat === 'Video'], ['none', 'No category', '', (t) => !t.cat]];
const count = (f: (t: Torrent) => boolean) => torrents.filter(f).length;
const wave = (seed: string, base: number, to: number, spikes = false) => { const r = dice(seed); return Array.from({ length: 146 }, (_, i) => { const p = i / 145; return `${i ? 'L' : 'M'}${(p * 233.6).toFixed(1)} ${(48 - (base + (to - base) * Math.min(1, Math.max(0, (p - .25) * 2)) + (r() - .5) * 3 + (spikes && (i === 80 || i === 95) ? 14 : 0))).toFixed(1)}`; }).join(''); };
export const classicSide = (live = false) => {
  const tag = live ? 'button type="button"' : 'span', end = live ? 'button' : 'span';
  const item = (id: string, mark: string, label: string, n: number, on = false) => `<${tag} ${cx('it', on && 'on')} data-filter="${id}"${when(live, ` aria-pressed="${on}"`)}>${mark}<span>${label}</span><small>${n}</small></${end}>`;
  const head = (t: string, plus = false) => `<span class="c-cap">${ic('chevron-down', 12)}<span>${t}</span>${when(plus, `<i>${ic('plus', 12)}</i>`)}</span>`, down = wave('down', 15, 33), up = wave('up', 7, 5, true);
  return `<div class="c-side">${head('STATUS')}${each(statusFilters, ([id, t, icon, tone, f], i) => item(id, `<i class="${tone}">${ic(icon, 16, !i)}</i>`, t, count(f), !i))}${head('CATEGORIES', true)}${each(catFilters, ([id, t, c, f]) => item(id, c ? `<i class="sq" style="background:${c}"></i>` : `<i class="grey">${ic('circle-dashed')}</i>`, t, count(f)))}${head('TRACKERS')}${each(['eu.org', 'opentrackr.org', 'stealth.si'], (t) => item(`t-${t}`, `<i class="grey">${ic('globe')}</i>`, t, 8))}
<span class="a-space"></span><span class="c-pace"><span><span class="c-d">${ic('arrow-down', 12)}</span><span data-sum="down">7.5 MB/s</span><span class="a-space"></span><span class="c-u">${ic('arrow-up', 12)}</span><span data-sum="up">1.3 MB/s</span></span><svg viewBox="0 0 233.6 48" preserveAspectRatio="none" aria-hidden="true"><path class="fd" d="${down}V48H0z"/><path class="fu" d="${up}V48H0z"/><path class="ld" d="${down}"/><path class="lu" d="${up}"/></svg></span></div>`;
};

const heads: [string, string][] = [['#', 'no'], ['Name', 'nm'], ['Size', 'sz'], ['Progress', 'pr'], ['Status', 'c-st'], ['Seeds', 'c-se'], ['Peers', 'pe'], ['Down', 'dn'], ['Up', 'up'], ['ETA', 'et'], ['Ratio', 'ra']];
const tone = (t: Torrent) => (t.state === 'down' ? 'blue' : t.part === 1 ? 'green' : 'grey');
export const classicRow = (t: Torrent, i: number, on = false, live = false) => {
  const [icon, solid] = stateIcon[t.state], pct = t.part * 100, busy = t.swarm[0] > 0;
  return `<${live ? 'button type="button"' : 'div'} ${cx('c-row', on && 'on', `is-${t.state}`)} data-id="${t.id}"${when(live, ` aria-pressed="${on}"`)}><span class="no">${i + 1}</span><span class="nm">${kindIcon(t.kind)}<span>${t.name}</span></span><span class="sz">${t.size}</span><span ${cx('pr', tone(t), `s-${t.state}`)}><i style="width:${pct}%"></i><b ${cx(pct > 55 && t.state !== 'done' && 'c-over')}>${t.pct}</b></span><span class="c-st"><i class="${tone(t)}">${ic(icon, 16, solid)}</i>${words[t.state]}</span>
<span class="c-se">${busy ? `0 (${t.swarm[0]})` : no}</span><span class="pe">${t.conn === '—' ? no : t.conn}</span><span class="dn">${t.down ? speed(t.down) : no}</span><span class="up">${t.up ? speed(t.up) : no}</span><span class="et">${t.left === '—' ? no : t.left === inf ? `<em>${inf}</em>` : t.left}</span><span class="ra">${t.ratio.toFixed(2)}</span></${live ? 'button' : 'div'}>`;
};
export const classicTable = (live = false, on = 'arch') => `<div class="c-table"><div class="c-head">${each(heads, ([t, c], i) => `<span class="${c}">${t}${when(!i, ic('chevron-up', 12))}</span>`)}</div>${each(torrents, (t, i) => classicRow(t, i, t.id === on, live))}</div>`;

const tabs: [string, string, string][] = [['General', 'info', ''], ['Log', 'notebook', ''], ['Trackers', 'server', '3'], ['Peers', 'users', 'peers'], ['HTTP sources', 'cloud', '2'], ['Files', 'files', ''], ['Speed', 'gauge', ''], ['Options', 'settings-2', '']];
const hash: Record<string, string> = { arch: '25e6438e…3a09', osm: '9b04c1d7…e25f', kdenlive: '71fa3b90…08bc', fedora: 'c81d52aa…774e', freesound: '3e9f60b2…1cd8', godot: 'd4470e1b…95a3', sintel: '6a9759bf…5d58', bunny: 'dd8255ec…a45c' };
export const classicPane = (t: Torrent) => {
  const facts: [string, string, boolean?][][] = [
    [['Time left', t.left], ['Downloaded', t.part === 1 ? t.size : `${t.have} of ${t.size}`], ['Seeds', t.swarm[0] ? `0 of ${t.swarm[0]}` : '—', true], ['Pieces', `${t.pieces} × ${t.pieceSize} (${t.id === 'arch' ? 219 : Math.round(t.pieces * t.part)})`, true], ['Hash', hash[t.id]]],
    [['Connections', `${t.peers} (of 128)`], ['Uploaded', t.id === 'arch' ? '42.8 MB' : t.ratio ? `${(parseFloat(t.size) * t.ratio * (t.size.endsWith('GB') ? 1000 : 1)).toFixed(0)} MB` : '0 B'], ['Peers', t.swarm[1] ? `${t.peers} of ${t.swarm[1]}` : '—', true], ['Folder', `D:\\Downloads\\${t.name.split(' — ')[0]}`], ['Tracker', 'tracker.opentrackr.org · OK']],
    [['Seeding time', t.part === 1 ? '2 h 40 min' : '—'], ['Ratio', `${t.ratio.toFixed(2)} → goal 2.00`, true], ['Speed', `↓ ${t.down ? speed(t.down) : '0'} · ↑ ${t.up ? speed(t.up) : '0'}`], ['Added', 'today at 09:13'], ['Next announce', t.state === 'paused' || t.state === 'done' ? '—' : 'in 13 min']],
  ];
  return `<div class="c-pane" data-of="${t.id}"><div class="c-strip">${each(tabs, ([n, icon, c], i) => `<span ${cx(!i && 'on')}>${ic(icon, 16, !i)}${n}${when(c, `<small>${c === 'peers' ? t.peers : c}</small>`)}</span>`)}<span class="a-space"></span><em>${t.name}</em><i>${ic('panel-right')}</i><i>${ic('external-link')}</i><i>${ic('chevron-down')}</i></div>
<div class="c-facts"><div class="bar"><span>Done</span><span class="done">${pieceMap(pieces(t.id, 220, t.part), 885, 1, 14, 0)}</span><b>${t.pct}</b></div><div class="bar"><span>Availability ${help()}</span><span ${cx('avail', t.avail === '0' && 'none')}></span><b>${t.avail}</b></div>
<div class="three">${each(facts, (col) => `<div>${each(col, ([a, b, q]) => `<span><span>${a}${when(q, ` ${help()}`)}</span><b>${b}</b></span>`)}</div>`)}</div><i class="a-scroll" style="top:0;height:142px"></i></div></div>`;
};
export const classicStatus = () => `<div class="c-status"><span>Torrents: <b>8</b> · 21.7 GB</span><i></i><span><i class="ok"></i>Connected · port <b>6881</b></span><i></i><span>DHT: <b>312</b> nodes</span><i></i><span>${ic('arrow-down', 12)}<b data-sum="down">7.5 MB/s</b> (9.8 GB)</span><span>${ic('arrow-up', 12)}<b data-sum="up">1.3 MB/s</b> (6.2 GB)</span><span class="a-space"></span><span>Free on D: <b>412 GB</b></span></div>`;
export const classicFrame = (body: string) => `${classicTitle()}${body}${classicStatus()}`;
export const classic = (live = false) => classicFrame(`${classicTools(live)}<div class="c-body">${classicSide(live)}<div class="c-main">${classicTable(live)}${classicPane(torrents[0])}</div></div>`);
