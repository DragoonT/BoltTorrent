// The Tablo look with a torrent's details beside the list (title_bar.rs, hero.rs, list/row.rs, details/panel.rs).
import { columns, cx, dice, dot, each, help, ic, meter, pieceMap, pieces, select, statusBar, tag, titleBar, when } from './kit';
import { halfHour, speed, stateIcon, torrents, type Torrent } from './demo';

export const readout = (n: string, unit: string, big = false) => `<span ${cx('a-readout', big && 'big')}><b>${n}</b><span ${cx(/^[%×]$/.test(unit) && 'a-sign')}>${unit}</span></span>`;
const tile = (name: string, head: string, sub: string, body: string) => `<div class="a-tile" data-tile="${name}"><span class="t">${head}</span>${when(sub, `<span class="s">${sub}</span>`)}${body}</div>`;

/** What the big tiles say; the live window works it out again when something stops */
export interface Sums { down: string; unit: string; up: string; upUnit: string; seeding: number; peers: number; waiting: number; active: number; last: number; left: number }
export const demo: Sums = { down: '7.5', unit: 'MB/s', up: '1.3', upUnit: 'MB/s', seeding: 2, peers: 42, waiting: 1, active: 3, last: 1, left: 27 };
/** `chart`: what the wide tile draws, `w` px wide, and where its two ticks stand */
export const hero = (s = demo, chart = { v: halfHour, w: 344, marks: [283, 317] }) => `<div class="a-hero"><div class="a-tile speed" data-tile="speed"><span class="row"><span class="t">Download</span><span class="a-space"></span><span class="span">30 min ${ic('chevron-down', 12)}</span><span class="s">peak 8.5 MB/s</span></span>
<span class="row now">${readout(s.down, s.unit, true)}${dot()}</span><span class="chart">${columns([...chart.v.slice(0, -1), s.last], chart.w, 38)}<i style="left:${chart.marks[0]}px">${ic('check', 12)}</i><i class="old" style="left:${chart.marks[1]}px">${ic('check', 12)}</i></span></div>
${tile('upload', 'Upload', `${s.seeding} seeding`, readout(s.up, s.upUnit) + `<span class="a-foot">peers <b>${s.peers}</b></span>`)}
${tile('queue', 'Queue', `3 at once · ${s.waiting} waiting`, readout(s.active ? String(s.left) : '—', s.active ? 'min left' : '') + `<span class="blocks">${each([0, 1, 2, 3, 4], (i) => `<i ${cx(i >= s.active && (i < s.active + s.waiting ? 'half' : 'off'))}></i>`)}</span><span class="a-foot">when done <b>Nothing <small>▾</small></b></span>`)}
${tile('today', 'Today', 'received since midnight', readout('18.7', 'GB') + `<span class="days">${columns([0, .1, .05, .06, .09, .04, .11, .06, .05, .05, .07, .04, .08, .06, .05, .12, .08, .05, .06, .04, .05, .07, .05, 1], 134, 24, { gap: 1.4 })}</span>`)}</div>`;

const share = (t: Torrent) => (t.ratio >= 1 ? 1 : t.ratio);
export const row = (t: Torrent, on = false, live = false) => {
  const [icon, solid] = stateIcon[t.state], fast = t.state === 'down' ? t.down : t.up, seeding = t.state === 'up';
  return `<${live ? 'button type="button"' : 'div'} ${cx('a-row', on && 'on', `is-${t.state}`)} data-id="${t.id}"${when(live, ` aria-pressed="${on}"`)}><span class="a-st">${ic(icon, 16, solid)}</span><span class="n"><span class="nm"><b>${t.name}</b>${when(t.cat, tag(t.cat ?? ''))}</span><span class="l">${t.line}</span></span>
${seeding ? `<span class="copies">${ic('shoot')}${meter(share(t), 5)}<small>1×</small></span>` : `<span class="strip">${t.state === 'down' && t.part < 1 ? pieceMap(pieces(t.id, 96, t.part), 190, 1, 6) : meter(t.part)}</span>`}
<span class="p">${t.state === 'up' || t.state === 'done' ? `${t.ratio.toFixed(t.ratio < .1 ? 2 : 1)}×` : `${Math.floor(t.part * 100)}%`}</span><span ${cx('v', !fast && 'off')}>${fast ? `${t.state === 'down' ? '↓' : '↑'} ${speed(fast)}` : t.state === 'paused' ? 'paused' : '—'}</span></${live ? 'button' : 'div'}>`;
};

export const filters: [string, string, (t: Torrent) => boolean][] = [['all', 'All', () => true], ['active', 'Active', (t) => t.state === 'down'], ['waiting', 'Waiting', (t) => t.state === 'queued' || t.state === 'paused'], ['completed', 'Completed', (t) => t.part === 1]];
export const listHead = (live = false, view: 'rows' | 'table' = 'rows') => {
  const chip = live ? 'button type="button"' : 'span', end = live ? 'button' : 'span';
  return `<div class="a-listhead"><span class="h">Torrents</span><span class="chips">${each(filters, ([id, label, is], i) => `<${chip} ${cx('a-chip', !i && 'on')} data-filter="${id}"${when(live, ` aria-pressed="${!i}"`)}>${label} <small>${torrents.filter(is).length}</small></${end}>`)}</span><span class="a-space"></span>
<span class="a-search">${ic('search')}${live ? '<input type="text" placeholder="Find in the list" aria-label="Find in the list" autocomplete="off" spellcheck="false" />' : '<span>Find in the list</span>'}<span class="k">Ctrl+F</span></span><span class="a-add">${ic('plus')}Add</span></div>
<div class="a-listbar"><span class="i-sort">${ic('list-filter')}</span>${select('By state', 151)}<span class="gap"></span>${select('All categories', 131)}<span class="a-space"></span><span class="a-quiet">${ic('telescope')}Find torrents</span><span class="a-quiet">${ic('rss')}RSS</span>${when(view === 'table', `<span class="a-quiet">${ic('panel-right')}Summary and queue</span>`)}
<span class="a-seg"><span ${cx(view === 'rows' && 'on')}>${ic('rows', 16, view === 'rows')}Rows</span><span ${cx(view === 'table' && 'on')}>${ic('table-2', 16, view === 'table')}Table</span></span></div>`;
};

const word: Record<Torrent['state'], string> = { down: 'Downloading', queued: 'Queued', paused: 'Paused', up: 'Seeding', done: 'Limit reached' };
export const detailTabs = (on: string, names = ['Overview', 'Log', 'Peers', 'Trackers', 'Sources', 'Options']) => `<div class="tabs">${each(names, (n) => `<span ${cx(n === on && 'on')}>${n}</span>`)}</div>`;
export const detailHead = (t: Torrent, tabs = detailTabs('Overview')) => {
  const speedLine = t.state === 'down' && t.down ? `· ↓ ${speed(t.down)} · ${t.left} left` : t.state === 'up' && t.up ? `· ↑ ${speed(t.up)}${when(t.ratio < 2, ' · to 2.0×')}` : t.state === 'queued' ? '· 1st in line' : t.state === 'done' ? '· ratio 2.00 of 2.00' : `· ${t.have} of ${t.size}`;
  return `<div class="top"><span class="eyebrow">DETAILS${when(t.cat, ` · ${t.cat?.toUpperCase()}`)}<span class="a-space"></span><i>${ic('external-link')}</i><i>${ic('close')}</i></span><span class="title">${t.name}</span>
<span class="state">${dot(t.state === 'down' || t.state === 'up')}<b>${word[t.state]}</b><span>${speedLine}</span></span>
<span class="sum">${readout(t.part === 1 ? '100' : String(Math.floor(t.part * 100)), '%', true)}<span><b>${t.have}</b>downloaded</span><span><b>${t.size}</b>size</span><span><b>${t.peers}</b>peers</span></span></div>${tabs}`;
};
/** `second`: the button beside the folder; a torrent with something to watch has 'play' there */
export const detailFoot = (t: Torrent, live = false, second = 'file-check') => {
  const stopped = t.state === 'paused' || t.state === 'done', v = t.state === 'down' ? t.down : t.up;
  return `<div class="act"><span class="a-round">${ic('folder-open')}</span><span class="a-round">${ic(second)}</span><${live ? 'button type="button" data-act="pause"' : 'span'} ${cx('a-wide', stopped && 'resume')}><i>${ic(stopped ? 'play' : 'pause', 16, stopped)}</i>${stopped ? 'Resume' : 'Pause'}<small>${v ? `${t.state === 'down' ? '↓' : '↑'} ${speed(v)}` : ''}</small></${live ? 'button' : 'span'}><span class="a-round">${ic('ellipsis')}</span></div>`;
};
export const facts = (rows: [string, string, boolean?][]) => `<div class="a-facts">${each(rows, ([a, b, q]) => `<div><span>${a}${when(q, help())}</span><span>${b}</span></div>`)}</div>`;
const pace = (t: Torrent) => { const r = dice(`pace${t.id}`), on = t.down || t.up; return Array.from({ length: 30 }, (_, i) => (on ? Math.min(1, .35 + .5 * Math.sin(i / 7 + t.pieces) ** 2 + r() * .25) * (i < 4 ? .3 : 1) : 0)); };
export const overview = (t: Torrent) => {
  const have = pieces(t.id, 330, t.part), n = t.id === 'arch' ? 219 : Math.round(t.pieces * t.part);
  return `<div class="body"><span class="a-sec first">Pieces ${help()}</span>${pieceMap(have, 350.4, 5, 8, 5)}<span class="a-cap">${n} of ${t.pieces} pieces</span>
<span class="avail"><span>Availability among peers ${help()}</span><span>${t.avail}</span></span><span ${cx('a-avail', t.avail === '0' && 'none')}></span>
<span class="a-sec">${t.part < 1 ? 'Download' : 'Upload'}</span><span class="pace">${columns(pace(t), 350.4, 84, { gap: 2, last: false })}</span><span class="a-axis"><span>30 min ago</span><span>15</span><span>now</span></span>
<span class="a-cap up">${t.down || t.up ? `${t.part < 1 ? 'Coming in' : 'Going out'} at ${speed(t.down || t.up)} now` : 'Nothing has moved in this half an hour'}</span>
<span class="a-sec">Torrent</span>${facts([['Swarm', t.swarm[0] ? `${t.swarm[0]} seeding · ${t.swarm[1]} downloading` : 'not asked yet', true], ['Tracker', 'tracker.opentrackr.org · replied 17 min ago'], ['Added', 'today at 09:13']])}</div>`;
};
export const details = (t: Torrent, live = false) => `<div class="a-details" data-of="${t.id}">${detailHead(t)}${overview(t)}<i class="a-scroll" style="top:189px;height:231px"></i>${detailFoot(t, live)}</div>`;

/** The frame of every view that keeps Tablo's list on the left: `list` and `side` are what stands in the two columns */
export const frame = (list: string, side: string, bar = titleBar()) => `${bar}<div class="a-body"><div class="a-main">${list}</div>${side}</div>${statusBar()}`;
export const list = (on = 'arch', live = false) => `${hero()}${listHead(live)}<div class="a-list">${each(torrents, (t) => row(t, t.id === on, live))}</div>`;
export const tablo = (live = false) => frame(list('arch', live), details(torrents[0], live), titleBar({ live }));
