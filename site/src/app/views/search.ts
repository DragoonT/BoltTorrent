// The dialogs that look for torrents (views/search.rs, rss.rs, rss/rule_editor.rs): Search, RSS feeds with its items, and its rules.
import { btn, check, cx, dialog, each, field, ic, over, pick, tick, when } from '../kit';
import { tablo } from '../tablo';

/** A square button that is only an icon */
const only = (icon: string, box = 28, size = 12) => `<i class="rf-only" style="width:${box}px;height:${box}px">${ic(icon, size)}</i>`;
const turning = (size: number) => `<span class="rf-turn">${ic('loader-circle', size)}</span>`;
/** The words of the tabs of both dialogs: a count after the name, then what else stands there */
const tab = (on: boolean, t: string, count = '', more = '') => `<span ${cx('rf-tab', on && 'on')}>${t}${when(count, `<small>${count}</small>`)}${more}</span>`;
const get = btn('Download', { icon: 'download', kind: 'tint', small: true });
const thumb = (top: number, h: number) => `<i class="a-thumb" style="top:${top}px;height:${h}px"></i>`;

const found: [string, string, string, string, string, string, boolean][] = [
  ['ubuntu-24.04.1-desktop-amd64.iso', '6.1 GB', '2140', '37', 'LinuxTracker', '17 Sep', true],
  ['Ubuntu 24.04.1 Desktop amd64', '6.1 GB', '1890', '41', 'Jackett · Internet Archive', '15 Dec', false],
  ['Ubuntu 24.10 Server amd64', '2.7 GB', '640', '12', 'Jackett · LinuxTracker', '8 Dec', false],
  ['ubuntu-24.10-live-server-amd64.iso', '2.7 GB', '512', '9', 'LinuxTracker', '29 Oct', true],
  ['kubuntu-24.04.1-desktop-amd64.iso', '4.2 GB', '188', '4', 'LinuxTracker', '18 Sep', true],
];
const span = (label: string, w: number, unit = '') => `<span class="rf-span"><span>${label}</span>${field('', { ph: 'from', w, h: 30 })}${unit}<span>–</span>${field('', { ph: 'to', w, h: 30 })}${unit}</span>`;
export const search = () => over(tablo(), dialog({
  t: 'Search', sub: 'Through your search plugins and indexers. What you pick goes to the list.', w: 1100, cls: 'rf rf-find',
  body: `<div class="rf-ask"><span class="rf-box">${ic('search', 12)}ubuntu</span>${only('history', 36, 16)}${pick('All categories', 148, 36)}<span class="a-dbtn tall">Stop ${turning(16)}</span><span class="a-dbtn main tall">${ic('search')}Search</span></div>
<div class="rf-tabs">${tab(false, 'big buck bunny', '1', only('x', 18))}${tab(true, 'ubuntu', '', turning(12) + only('x', 18))}</div>
<div class="rf-sift">${ic('funnel', 12)}${field('', { ph: 'Filter results', w: 180, h: 30 })}<span>Search in</span>${pick('Everywhere', 115, 30)}${span('Seeds', 54)}${span('Size', 58, pick('MiB', 57, 30))}</div>
<div class="rf-table"><div class="hd"><span>Title</span><span>Size</span><span class="by">Seeders${ic('chevron-down', 12)}</span><span>Leechers</span><span>Engine</span><span>Date</span><span></span></div>${each(found, ([name, size, seeds, leech, engine, date, page]) => `<div><b>${name}</b><span>${size}</span><span><em>${seeds}</em></span><span>${leech}</span><span class="dim">${engine}</span><span>${date}</span><span class="acts">${when(page, only('external-link'))}${get}</span></div>`)}</div>`,
  foot: `<span class="sum">Searching… 5 results so far</span>${btn('Search plugins…', { icon: 'puzzle', kind: 'ghost' })}${btn('Edit indexers', { icon: 'settings', kind: 'ghost' })}${btn('Close')}`,
}));

/** A line of the tree on the left: a folder has the icon, a feed its tick and its refresh */
const line = (depth: number, name: string, small: string[], feed = false) => `<div ${cx('rf-feed', feed && 'one')} style="padding-left:${10 + depth * 14}px"><span><b>${when(!feed, ic('folder', 12))}${name}</b>${each(small, (s) => `<small>${s}</small>`)}</span>${when(feed, tick() + only('refresh-cw'))}</div>`;
const feeds = `<div class="rf-side"><div class="rf-top"><b>Feeds</b>${only('folder-plus', 30, 16)}${only('refresh-cw', 30, 16)}</div>
<div class="rf-feed all"><span><b>All feeds</b><small>14 items · 8 new</small></span></div>
<div class="rf-tree">${line(0, 'Linux', ['1 feed · 2 new'])}${line(1, 'DistroWatch torrents', ['5 items · 2 new', 'refreshed 10 min ago'], true)}${line(0, 'Films', ['2 feeds · 6 new'])}${line(1, 'Series', ['1 feed · 4 new'])}${line(2, 'Open Movie series', ['6 items · 4 new', 'refreshed 10 min ago'], true)}${thumb(0, 133)}</div>
<div class="rf-add"><b>Add a feed</b><span>Address</span>${field('', { ph: 'https://…/rss', mono: true })}<span>Name, if you want your own</span>${field('')}<div>${btn('Add feed', { icon: 'plus', kind: 'tint', small: true })}</div></div></div>`;

const items: [string, string, string, string, 'new' | 'read' | 'got', string?][] = [
  ['Open Movie S01E04 1080p…', 'Open Movie series', '1.3 GB', 'today at 09:13', 'new'],
  ['Fedora Workstation 43 Live x86_64', 'DistroWatch torrents', '2.4 GB', 'today at 07:13', 'got'],
  ['Night of the Living Dead (1968)', 'Internet Archive films', '1.3 GB', 'today at 05:13', 'new', 'film-0_archive.torrent'],
  ['Open Movie S01E03 1080p x265', 'Open Movie series', '614 MB', 'today at 03:13', 'new'],
  ['Open Movie S01E03 1080p…', 'Open Movie series', '1.2 GB', 'today at 02:13', 'new'],
  ['Debian 12.9 DVD amd64', 'DistroWatch torrents', '3.9 GB', 'yesterday at 23:13', 'new'],
  ['Linux Mint 22.1 Cinnamon', 'DistroWatch torrents', '2.9 GB', 'yesterday at 14:13', 'new'],
  ['Nosferatu (1922), restored', 'Internet Archive films', '922 MB', 'yesterday at 08:13', 'read'],
  ['Fedora Server 43 beta', 'DistroWatch torrents', '2.1 GB', 'yesterday at 04:13', 'read'],
];
const itemList = `<div class="rf-table items"><div class="hd"><span>Title</span><span>Size</span><span>Published</span><span></span></div><div class="rf-roll">${each(items, ([name, feed, size, at, is, link]) => `<div><span ${cx('rf-title', is)}><b>${name}</b><small>${feed}</small>${when(link, `<small>In the article: <u>${link}</u></small>`)}</span><span>${size}</span><span>${at}</span><span class="acts">${is === 'got' ? `<span class="got">${ic('check', 12)}Downloaded</span>${only('external-link')}${only('download')}` : only('external-link') + get}</span></div>`)}${thumb(1, 303)}</div></div>`;

const label = (t: string, control: string, hint = '') => `<div class="rf-f"><span>${t}</span>${control}${when(hint, `<small>${hint}</small>`)}</div>`;
const rule = (on: boolean, t: string, mask: string) => `<div ${cx('rf-rule', on && 'on')}><b>${t}</b><small>${mask}</small></div>`;
const editor = `<div class="rf-rules"><div class="rf-list">${rule(true, 'Fedora releases', 'fedora')}${rule(false, 'Open Movie series, season 1', 'open movie 1080p')}<div>${btn('Add rule', { icon: 'plus', small: true })}</div><span>qBittorrent's rule files</span><div>${btn('Import…', { icon: 'file-down', kind: 'ghost', small: true })}${btn('Export…', { icon: 'file-up', kind: 'ghost', small: true })}</div></div>
<div class="rf-edit">${label('Name', field('Fedora releases'))}<div class="rf-on">${check(true, 'On: download new matches by itself')}</div>${label('Feeds', '<div class="rf-seg"><span>All feeds</span><span class="on">Chosen feeds</span></div>')}<div class="rf-boxes">${check(true, 'DistroWatch torrents')}${check(false, 'Internet Archive films')}${check(false, 'Open Movie series')}${check(false, 'Tracker news')}</div>
${label('Must contain', field('fedora', { mono: true }), 'Words that must all be in the title, any order; * any text, ? one character; | between alternatives.')}${label('Must not contain', field('beta|rc', { mono: true }), 'Skips an item that matches, written the same way: 720p|cam skips either.')}<div class="rf-on">${check(false, 'Use regular expressions')}</div>${label('Episode filter', field('', { ph: '1x2;8-15;5;30-;', mono: true }))}${thumb(0, 279)}</div></div>`;

const rssDialog = (rules: boolean) => over(tablo(), dialog({
  t: 'RSS feeds', sub: 'New releases from feeds, and rules that download them by themselves.', w: 1060, cls: 'rf',
  body: `<div class="rf-two">${feeds}<div class="rf-main"><div class="rf-tabs">${tab(!rules, 'Items', '14')}${tab(rules, 'Rules', '2')}<span class="a-space"></span>${when(!rules, btn('Mark all as read', { icon: 'check-check', small: true }))}</div>${rules ? editor : itemList}</div></div>`,
  foot: `<span class="sum every">Check feeds every ${pick('30 min', 82, 30)}</span>${when(rules, btn('Save rules', { icon: 'save', kind: 'off' }))}${btn('Close')}`,
}));
export const rss = () => rssDialog(false);
export const rules = () => rssDialog(true);
