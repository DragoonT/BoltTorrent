// Three more tabs of the details beside Tablo's list (details/files.rs, peers.rs, journal.rs): what is in a torrent, who it talks to, what has happened to it.
import { cx, each, field, ic, meter, tick, when } from '../kit';
import { torrents, type Torrent } from '../demo';
import { detailFoot, detailHead, detailTabs, frame, list } from '../tablo';

const [arch, , kdenlive] = torrents;
/** The panel with another body: `thumb` is where the bar of a long list stands and how high it is */
const panel = (cls: string, t: Torrent, tabs: string, body: string, { thumb = [0, 0], second = 'file-check' } = {}) =>
  frame(list(t.id), `<div ${cx('a-details', cls)}>${detailHead(t, tabs)}<div class="body">${body}</div>${when(thumb[1], `<i class="a-scroll" style="top:${thumb[0]}px;height:${thumb[1]}px"></i>`)}${detailFoot(t, false, second)}</div>`);
const ghost = (label: string, icon = '') => `<span class="si-btn">${when(icon, ic(icon))}${label}</span>`;

const nine = 'Files<small>9</small>';
const parts: [name: string, size: string, part: number][] = [['01 — part 1.mkv', '736 MB', 4], ['02 — part 2.mkv', '649 MB', 6], ['03 — part 3.mkv', '504 MB', 8], ['04 — part 4.mkv', '810 MB', 4], ['05 — part 5.mkv', '908 MB', 6], ['06 — part 6.mkv', '553 MB', 8]];
export const files = () => panel('fi-side', kdenlive, detailTabs(nine, ['Overview', 'Log', 'Peers', 'Trackers', nine, 'Options']), `<span class="fi-hint">Untick what you don't need. Point at a file for its priority,<br /><i>▶</i> and renaming, right-click to delete it from the disk.</span>
${ghost('Open playlist in player', 'clapperboard')}${field('', { ph: 'Find a file', cls: 'fi-find' })}
<span class="fi-bar"><span class="n">9 files</span><span class="fi-sort">Name${ic('chevron-down', 12)}</span><i>${ic('arrow-up', 12)}</i>${ghost('Tick all')}${ghost('Untick all')}</span>
${each(parts, ([name, size, part]) => `<div class="fi-file">${tick()}<span class="n"><b>${name}</b><span>${size}</span></span>${meter(part / 100, 3)}<span class="p">${part}%</span></div>`)}`, { thumb: [189.5, 346], second: 'play' });

type Peer = [client: string, locked: boolean, country: string, from: string, has: string, gives: string, all: string];
const met: Peer[] = [
  ['Transmission 4.0.6', false, 'FR', '79-116-56-91.pool.ex…', '59%', '308 KB/s', '191 MB'], ['', true, 'SE', '2-59-217-60.pool.exa…', '56%', '303 KB/s', '145 MB'], ['qBittorrent 5.0.3', true, 'NL', '185-10-16-208.pool.e…', '69%', '291 KB/s', '15.2 MB'],
  ['qBittorrent 5.0.3', true, 'GB', '213-31-170-240.pool…', '27%', '286 KB/s', '190 MB'], ['libtorrent 2.0.10', true, 'FR', '79-119-180-178.pool…', '82%', '267 KB/s', '264 MB'], ['rqbit 9.1.0', true, 'RU', '46-136-73-80.pool.ex…', '6%', '260 KB/s', '7.8 MB'],
  ['Deluge 2.1.1', false, 'NL', '185-248-204-250.pool…', '67%', '259 KB/s', '140 MB'], ['µTorrent 3.6.0', false, 'RU', '46-23-48-194.pool.ex…', '94%', '255 KB/s', '302 MB'], ['µTorrent 3.6.0', true, 'GB', '213-80-115-229.pool…', '6%', '248 KB/s', '186 MB'],
];
export const peers = () => panel('pe-side', arch, detailTabs('Peers'), `<span class="pe-sum"><span>23 of 29 connected</span><b>Show all</b><i>${ic('user-plus')}</i></span>
<span class="pe-head"><span class="n">Peer</span><span class="has">Has</span><span class="v">Gives ↓</span><i></i></span>
${each(met, ([client, locked, country, from, has, gives, all]) => `<div class="pe-peer"><span class="n"><span ${cx(!client && 'none')}>${client || "client didn't say"}</span><small><i>${when(locked, ic('lock-keyhole', 12))}</i><b>${country}</b>${from}</small></span><span class="has">${has}</span><span class="v">${gives}<small>${all}</small></span><i></i></div>`)}`, { thumb: [189.5, 199] });

export const journal = () => panel('jo-side', arch, detailTabs('Log'), `<span class="a-seg jo-seg"><span class="jo-on">Highlights</span><span>Full log</span></span><span class="jo-clear">${ic('trash')}Clear all</span>
<span class="jo-day">Today</span><div class="jo-line"><span class="at">09:13</span><i>${ic('circle-plus')}</i><span>Added</span></div>
<span class="jo-note">Milestones, spells of uploading and problems will show<br />up here as they happen.</span>`);
