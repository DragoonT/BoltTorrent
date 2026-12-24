// The other tabs of the details beside Tablo's list (details/files.rs, peers.rs, journal.rs, trackers.rs): what is in a torrent, who it talks to, what has happened to it, who told of its peers.
// Files, Peers and Log are views of their own; in a window that answers (live.ts) all four are drawn for the torrent that is picked, as it stands at that moment.
import type { Own } from '../alive';
import { btn, cx, each, esc, ic, meter, tick, when } from '../kit';
import { born, speed, torrents, type Torrent } from '../demo';
import { size } from '../alive';
import { detailFoot, detailHead, details, frame, list } from '../tablo';

const [arch, , kdenlive] = torrents;
/** A body and the panel around it. `long` is how high the whole of a list is: its bar says how much of it is seen */
interface Body { cls: string; html: string; long?: number; thumb?: [top: number, high: number] }
const ROOM = 493, thumbOf = ({ long = 0, thumb }: Body) => thumb ?? (long > ROOM ? [189.5, ROOM * ROOM / long] : undefined);
const panel = (t: Torrent, tab: string, b: Body, live = false) => { const bar = thumbOf(b); return `<div class="a-details"${when(live, ` data-of="${t.id}" data-on="${tab}"`)}>${detailHead(t, tab, live)}<div ${cx('body', b.cls)}>${b.html}</div>${when(bar, `<i class="a-scroll" style="top:${bar?.[0]}px;height:${bar?.[1].toFixed(0)}px"></i>`)}${detailFoot(t, live)}</div>`; };
const alone = (t: Torrent, tab: string, b: Body) => frame(list(t.id), panel(t, tab, b));
const icon = (name: string, cls = '') => `<i ${cx('si-i', cls)}>${ic(name)}</i>`, choice = (label: string, w: number, cls = '') => `<span ${cx('fi-sort', cls)} style="width:${w}px">${label}${ic('chevron-down', 12)}</span>`;
const two = (on: string, off: string) => `<span class="a-seg si-seg"><span class="si-on">${on}</span><span>${off}</span></span>`, note = (t: string) => `<span class="si-note">${t}</span>`;

/** What the program's demo has in its torrents (api/demo/mock.rs): the files in megabytes and their kind, and what each tracker counts: seeding, downloading, and in how many minutes it is asked again */
type Count = [seeding: number, downloading: number, next: number];
const inside: Record<string, { kind?: string; mb?: number[]; told: Count[] }> = {
  arch: { told: [[62, 4, 13], [39, 0, 15], [30, 14, 11]] }, osm: { kind: 'zip', mb: [634.9, 345.8, 595.8, 512.8, 367.2, 391.2, 372.8, 773.2], told: [[7, 2, 12], [42, 6, 4], [41, 9, 1]] },
  kdenlive: { kind: 'mkv', mb: [735.9, 649, 503.7, 810.1, 907.9, 552.6, 549.7, 1639.8], told: [[17, 12, 17], [22, 2, 9], [15, 11, 8]] }, fedora: { told: [[43, 1, 21], [8, 13, 22], [31, 8, 28]] },
  freesound: { kind: 'flac', mb: [78.1, 86.3, 62.6, 86.7, 62.3, 81.5, 46.9, 51.5, 41.5, 41.8, 81.8, 71.6, 88.4, 40.6], told: [[23, 10, 11], [29, 13, 13], [24, 13, 16]] },
  godot: { kind: 'zip', mb: [218.2, 200.5, 286.2, 152.4, 209.3, 168.8, 264.9, 240.5], told: [[9, 2, 22], [25, 11, 3], [4, 5, 15]] }, sintel: { kind: 'mkv', mb: [602.8, 433.4, 716.6, 346.9, 601.5, 749.1, 391.9, 663.6], told: [[61, 17, 27], [30, 7, 24], [50, 7, 1]] },
  bunny: { kind: 'mkv', mb: [144.3, 125.6, 109, 140.8, 74, 90.1, 125.5, 61], told: [[47, 2, 18], [29, 9, 28], [17, 7, 21]] },
};
/** Those of a torrent that somebody added (live.ts), and those that are not wanted */
export interface Held { list?: [name: string, mb: number, on: boolean][] }
type Now = Torrent & Partial<Own> & Held;

/* ---- Files ---- */
/** A line: its name, how much it is, how much of that is here. `hot` as it is while the pointer rests on it: only then it shows its pencil, its priority and the player */
const file = (name: string, much: string, part: number, { on = true, hot = false, dir = false, deep = false } = {}) => `<div ${cx('fi-file', hot && 'is-hot', dir && 'fi-dir', deep && 'fi-deep')}>${tick(on)}<span class="n"><span class="fi-name">${when(dir, ic('chevron-down', 12) + ic('folder-open'))}<b ${cx(!on && 'fi-off')}>${name}</b>${when(hot, icon('pencil', 'fi-pen') + icon('copy'))}</span><span>${much}</span></span>${
  hot ? `<span class="fi-do">${choice('Normal', 77, 'fi-prio')}${icon('clapperboard', 'fi-play')}</span>` : !on ? '<span class="fi-skip">skipped</span>' : part >= 1 ? `<span class="fi-whole">${ic('check', 12)}</span>` : `${meter(part, 3)}<span class="p">${Math.round(part * 100)}%</span>`}</div>`;
const fileBar = (n: number, all: boolean, media: boolean) => `<span class="fi-bar">${tick(all, !all)}<span class="n">${n} files</span>${choice('Name', 92)}${icon('arrow-up', 'fi-up')}${when(media, icon('clapperboard', 'fi-list'))}</span>`;
/** Not all of them get on equally well */
const share = (t: Torrent, i: number) => (t.part === 1 ? 1 : Math.min(1, t.part * (.6 + (i % 3) * .3))), nameOf = (i: number, kind = '') => `${String(i + 1).padStart(2, '0')} — part ${i + 1}.${kind}`;
const filesOf = (t: Now): Body => {
  const { kind, mb = [] } = inside[t.id] ?? {}, media = t.kind === 'film' || t.kind === 'music', all = t.list?.map(([n, v, on], i) => file(esc(n), size(v), share(t, i), { on })) ?? [...mb.map((v, i) => file(nameOf(i, kind), size(v), share(t, i))), file('readme.txt', '2.3 KB', share(t, mb.length))];
  // sound lies in two folders, every other file in the second
  if (kind === 'flac') all.splice(0, mb.length, ...[0, 1].flatMap((d) => { const of = mb.map((v, i) => [v, i]).filter(([, i]) => i % 2 === d), sum = of.reduce((a, [v]) => a + v, 0); return [file(`CD${d + 1}`, size(sum), of.reduce((a, [v, i]) => a + v * share(t, i), 0) / sum, { dir: true }), ...of.map(([v, i]) => file(nameOf(i, kind), size(v), share(t, i), { deep: true }))]; }));
  return { cls: 'fi-side', html: fileBar(t.files, t.list?.every((f) => f[2]) ?? true, media) + all.join(''), long: 66 + all.length * 57.6 };
};
const parts: [size: string, part: number][] = [['736 MB', 4], ['649 MB', 6], ['504 MB', 8], ['810 MB', 4], ['908 MB', 6], ['553 MB', 8], ['550 MB', 4], ['1.6 GB', 6]];
export const files = () => alone(kdenlive, 'Files', { cls: 'fi-side', html: `${fileBar(9, true, true)}\n${each(parts, ([much, part], i) => file(nameOf(i, 'mkv'), much, part / 100, { hot: i === 1 }))}`, thumb: [189.5, 416] });

/* ---- Peers ---- */
type Peer = [client: string, locked: boolean, country: string, from: string, has: string, gives: string, all: string];
const peer = ([client, locked, country, from, has, gives, all]: Peer) => `<div class="pe-peer"><span class="n"><span ${cx(!client && 'none')}>${client || 'no name'}</span><small><i>${when(locked, ic('lock-keyhole', 12))}</i><b>${country}</b>${from}</small></span><span class="has">${has}</span><span class="v">${gives}<small>${all}</small></span></div>`;
const table = (met: Peer[], gives: string) => `<span class="pe-head"><span class="n">Peer</span><span class="has">Has</span><span class="v">${gives}</span></span>\n${each(met, peer)}`, top = (n: number, all: number) => `<span class="si-top">${all > n ? two(`Connected ${n}`, `All ${all}`) : `<span class="pe-none">Connected ${n}</span>`}${icon('user-plus')}</span>`;
const clients = ['qBittorrent 5.0.3', 'Transmission 4.0.6', 'µTorrent 3.6.0', 'libtorrent 2.0.10', 'Deluge 2.1.1', 'rqbit 9.1.0', ''], nets: [number, string][] = [[185, 'NL'], [94, 'DE'], [46, 'RU'], [79, 'FR'], [213, 'GB'], [2, 'SE']];
/** Who a torrent is connected to, as the demo makes them up (api/demo/peers.rs): always the same ones for the same torrent, and what they give adds up to its speed */
const metBy = (t: Now): [met: Peer[], known: number] => {
  let s = parseInt(t.hash.slice(0, 6), 16); const roll = () => { s = (s + 0x6d2b79f5) >>> 0; let v = Math.imul(s ^ (s >>> 15), 1 | s); v = (v + Math.imul(v ^ (v >>> 7), 61 | v)) ^ v; return ((v ^ (v >>> 14)) >>> 0) / 4294967296; }, below = (n: number) => Math.floor(roll() * n);
  const n = t.peers, known = n + below(6) + 2, comes = t.part < 1, all = Array.from({ length: n }, (_, i): [number, Peer] => {
    const [net, country] = nets[i % 6], from = `${net}.${below(255)}.${below(255)}.${below(254) + 1}`; below(1); const client = clients[below(7)]; roll(); const locked = roll() < .6, has = roll(), got = below(400), gave = below(900), down = (t.down / n) * (.6 + roll() * .8), up = (t.up / n) * (.6 + roll() * .8), v = comes ? down : up;
    return [v, [client, locked, country, from, `${Math.round(has * 100)}%`, v >= .5 ? speed(Math.round(v)) : '', size((comes ? got : gave) + ((t.since ?? 0) * v) / 1000)]];
  });
  return [all.sort((a, b) => b[0] - a[0]).map((p) => p[1]), known];
};
const peersOf = (t: Now): Body => {
  if (!t.peers) return { cls: 'pe-side', html: top(0, 0) + note(t.state === 'down' ? 'Nobody is connected yet.' : t.state === 'up' ? 'No one has connected yet. The trackers share our address: peers come when someone starts downloading.' : "The torrent isn't running.") };
  const [met, known] = metBy(t); return { cls: 'pe-side', html: `${top(t.peers, known)}\n${table(met, t.part < 1 ? 'Gives ↓' : 'We send ↑')}`, long: 123 + met.length * 48 };
};
const met: Peer[] = [
  ['Transmission 4.0.6', false, 'FR', '79.116.56.91', '59%', '308 KB/s', '191 MB'], ['', true, 'SE', '2.59.217.60', '56%', '303 KB/s', '145 MB'], ['qBittorrent 5.0.3', true, 'NL', '185.10.16.208', '69%', '291 KB/s', '15.2 MB'],
  ['qBittorrent 5.0.3', true, 'GB', '213.31.170.240', '27%', '286 KB/s', '190 MB'], ['libtorrent 2.0.10', true, 'FR', '79.119.180.178', '82%', '267 KB/s', '264 MB'], ['rqbit 9.1.0', true, 'RU', '46.136.73.80', '6%', '260 KB/s', '7.8 MB'],
  ['Deluge 2.1.1', false, 'NL', '185.248.204.250', '67%', '259 KB/s', '140 MB'], ['µTorrent 3.6.0', false, 'RU', '46.23.48.194', '94%', '255 KB/s', '302 MB'], ['µTorrent 3.6.0', true, 'GB', '213.80.115.229', '6%', '248 KB/s', '186 MB'],
];
export const peers = () => alone(arch, 'Peers', { cls: 'pe-side', html: `${top(23, 29)}\n${table(met, 'Gives ↓')}`, thumb: [189.5, 198] });

/* ---- Log ---- */
/** What happened to a torrent, the newest first, by days. `mile` is a milestone of its copies */
type Event = [at: string, icon: string, what: string, mile?: boolean]; type Day = [day: string, of: Event[]];
const added: Event = ['09:13', 'circle-plus', 'Added'], got = (at: string): Event => [at, 'package-check', 'Downloaded'];
const story: Record<string, Day[]> = {
  freesound: [['Yesterday', [added]]], godot: [['Today', [got('10:08'), added]]], sintel: [['Yesterday', [got('14:13')]], ['Mon, 21 Dec', [added]]],
  bunny: [['Today', [['10:11', 'medal', 'Limit reached: ratio', true]]], ['Yesterday', [['01:53', 'flag', '2 full copies given away', true]]], ['Sun, 20 Dec', [['17:33', 'shoot', 'First full copy given away: a Sprout now', true], got('12:13')]], ['Sat, 19 Dec', [added]]],
};
const log = (days: Day[]) => `<span class="si-top">${two('Highlights', 'Full log')}${icon('trash')}</span>
${each(days, ([day, of]) => `<span class="jo-day">${day}</span>${each(of, ([at, sign, what, mile]) => `<div class="jo-line"><span class="at">${at}</span><i ${cx(mile && 'jo-mile')}>${ic(sign, 16, sign === 'shoot')}</i><span>${what}</span></div>`)}`)}${when(days.length === 1 && days[0][1].length === 1, `
<span class="jo-note">Milestones, spells of uploading and problems will show<br />up here as they happen.</span>`)}`;
// one that has come to its end while somebody looked on
const logOf = (t: Now): Body => ({ cls: 'jo-side', html: log(story[t.id] ?? [['Today', t.part === 1 && born(t.id).part < 1 ? [got('10:15'), added] : [added]]]) });
export const journal = () => alone(arch, 'Log', { cls: 'jo-side', html: log([['Today', [added]]]) });

/* ---- Trackers ---- */
const hosts = ['tracker.opentrackr.org', 'open.stealth.si', 'tracker.torrent.eu.org'];
const trackersOf = (t: Now): Body => {
  const runs = t.state === 'down' || t.state === 'up', told = inside[t.id]?.told ?? [[88, 9, 29], [61, 4, 17], [65, 6, 23]];
  return { cls: 'tk-side', html: `<span class="tk-say"><b>${runs ? 'All 3 trackers respond.' : t.state === 'paused' ? 'Not contacted while paused.' : 'Not contacted now.'}</b>${btn('Announce now', { icon: 'megaphone', small: true })}</span><div class="tk-list">${each(told, ([up, down, next], i) => `<div>${ic('circle-check')}<span class="n"><span>${hosts[i]}</span><small><span>${up} seeding · ${down} downloading</span>${when(runs, `<span>in ${next} min</span>`)}</small></span>${icon('trash')}</div>`)}</div>
<span class="tk-ways">${btn('Add trackers…', { icon: 'plus', small: true })}${when(t.id !== 'arch' && t.id !== 'fedora', btn('Add an HTTP source…', { icon: 'plus', kind: 'ghost', small: true }))}</span>` };
};

const pages: Record<string, (t: Now) => Body> = { Files: filesOf, Log: logOf, Peers: peersOf, Trackers: trackersOf };
/** The details of a torrent open on one of its tabs. A tab that it has not got, such as the files of a single one, gives way to the first */
export const side = (t: Now, tab: string) => { const has = tab in pages && (tab !== 'Files' || t.files > 1); return has ? panel(t, tab, pages[tab](t), true) : details(t, true); };
