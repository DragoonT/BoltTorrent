// What the first page tells. Its thread is time: programs of twenty years and one of a few days, a wish of fourteen years and one of a day, four seconds for the whole download.
// Every number here is measured or comes from GitHub (pulse.json, written by scripts/pulse.mjs), and the page says how it was measured.
import pulse from './pulse.json';
import { builds, type Build } from './site';

const hours = (a: string, b: string) => (Date.parse(b) - Date.parse(a)) / 36e5;
const out = (v: string) => pulse.versions.find((x) => x.v === v)!.at;

/* ---- how old ---- */
/** The hour of the first version that anybody could download: the age of the program counts from it (age.ts) */
export const born = Date.parse(pulse.versions[0].at);
/** Those that most people use, and the years they came out: 15 and 18 September 2005, 16 May and 25 September 2006. They are the twenty years of the headline */
export const elders = [{ year: 2005, names: 'Transmission, µTorrent' }, { year: 2006, names: 'qBittorrent, Deluge' }];

/* ---- how light ---- */
/** Memory of the window as Task Manager on Windows 11 shows it (private working set), after minutes at rest: version 2.8.1, 24 December 2026. All torrents were seeding and nobody was connected.
 *  A Mac counts the surfaces the window is drawn on in as well: 143 MB in Activity Monitor. page: this first page as a tab of Chrome, counted the same way on the same computer */
export const memory = { laptop: 16, none: 25, some: { torrents: 100, mb: 39 }, many: { torrents: 1000, mb: 99 }, mac: 140, page: 90 };
/** How long each file takes on a line of 100 Mbit/s, in seconds */
export const fetched: (Build & { long: number })[] = [builds.setup, builds.arm, builds.appimage].map((b) => ({ ...b, long: Math.round((b.size * 8) / 1e7) / 10 }));

/* ---- how alive ---- */
const last = pulse.versions[pulse.versions.length - 1], asks = pulse.asks.map((a) => ({ ...a, long: hours(a.asked, out(a.v)) })), sorted = asks.map((a) => a.long).sort((a, b) => a - b);
export const alive = {
  versions: pulse.versions, asks, count: pulse.versions.length, days: Math.round(hours(pulse.versions[0].at, last.at) / 24),
  half: Math.ceil(sorted[sorted.length >> 1]), day: sorted.filter((h) => h <= 24).length, longest: Math.round(sorted[sorted.length - 1]),
};
/** What each version brought, in the words of the first page: one line for each */
export const brought: Record<string, string> = {
  '2.1.0': 'The first one', '2.2.0': 'Your list comes over from qBittorrent', '2.3.0': 'It runs on a Mac', '2.4.0': 'Torrents grow with their copies', '2.4.1': 'Safer parts inside', '2.5.0': 'A long list is awake in seconds',
  '2.6.0': 'It opens a client on another computer', '2.7.0': 'It says why a download is slow', '2.8.0': 'Linux, and a server without a window', '2.8.1': 'Italian, and a Flatpak for Linux',
};
/** Two requests are told by name on the chart */
export const told: Record<number, string> = { 13: 'Make it run on Linux', 35: 'Make it run on a home server' };
/** The same wish in two places: its number here and at qBittorrent. One that is no longer open there is no longer told */
export const wishes = [
  { ours: 42, theirs: 257, t: 'Check one file, not the whole torrent' },
  { ours: 16, theirs: 5191, t: 'See the client on another computer in this window' },
  { ours: 34, theirs: 18168, t: 'Delete some files and go on seeding the rest' },
].flatMap((w) => { const a = asks.find((x) => x.n === w.ours)!, b = pulse.elsewhere.find((x) => x.n === w.theirs)!; return b.open ? [{ ...w, long: a.long, v: a.v, since: b.asked }] : []; });

/* ---- how solid ---- */
export const tests = { ...pulse.tests, all: pulse.tests.windows + pulse.tests.linux + pulse.tests.mac };

/* ---- what it does, each with a picture of its own from the window ---- */
// at: left, top and width of what is shown, in the window's own pixels (components/Crop.astro).
export type Card = { id: string; t: string; d: string; href: string; view: string; alt: string; at: [number, number, number] };

/** The first stands alone over the others: its picture is a player (scripts/home/play.ts) */
export const watch = { t: 'Watch before it finishes', d: 'Press play on a half-downloaded video, and it opens in the player you already have. The pieces it needs come first, and you can seek.', href: '/features/#adding', more: { t: 'How a torrent works', href: '/how-it-works/' } };
export const cards: Card[] = [
  { id: 'pick', t: 'Pick only the files you want', d: 'See what is inside before it starts, and untick the rest.', href: '/features/#adding', view: 'gate', at: [353, 290, 638], alt: 'The files of a new torrent, each with a tick and its size, and the button Download below them' },
  { id: 'search', t: 'Search without a browser', d: 'The Internet Archive is built in. Add Jackett, Prowlarr or a search plugin, and all results stand in one table.', href: '/features/#finding', view: 'search', at: [122, 77, 800], alt: 'The search window: six results for ubuntu with their size, seeds and where they were found' },
  { id: 'episodes', t: 'Let new episodes come by themselves', d: 'Press once on an episode in a feed. The next ones download as they come out, while you are away.', href: '/features/#finding', view: 'rss', at: [122, 79, 800], alt: 'The RSS window: feeds on the left, the newest episodes and releases on the right' },
  { id: 'mend', t: 'See what went wrong, and fix it', d: 'A full disk, a dead tracker, a missing folder: every problem stands in one list, each with a button.', href: '/features/#seeing', view: 'mend', at: [452, 42, 464.8], alt: 'The list What to fix: no room on a disk, with buttons to free up space or to move to another one, and two trackers that do not answer' },
];
export const numbers = { t: 'Know your numbers', d: 'Traffic by hour, day and month, your records and your ratio. And 64 awards for what you really did, 19 of them secret.', href: '/features/#seeing', more: { t: 'All the awards', href: '/awards/' }, view: 'stats', at: [0, 44, 1346] as [number, number, number], alt: 'Statistics for 30 days: 206 GB sent, 112 GB received, ratio 1.8, a chart of traffic by day, and the latest awards below it' };

/** For those who come from qBittorrent */
export const moving = [
  { t: 'Your list, in one go', d: 'Folders, trackers, categories, tags, limits and counters move in one go. The files stay where they are, and qBittorrent’s own list is only read.' },
  { t: 'A window you know', d: 'Classic has the menus, the sidebar and the dense table. Tablo has big figures and a live graph. Both come light and dark.' },
  { t: 'The tools you have', d: 'Sonarr, Radarr, Prowlarr, VueTorrent and phone apps connect to it as if it were qBittorrent 5.3.1.' },
];

/** The answers that are asked for before a download. They live in faq.ts */
export const asked = ['cost', 'legal', 'need-vpn', 'fork', 'smartscreen', 'gatekeeper'];

/** The film of the player: how long it is, where it stands, and which of its pieces are here. 1.9 GB, a third still to come */
const have = '11111111111110110100111001011000101100110111011011'.split('').map(Number);
export const film = { long: 150, time: 18, size: 1.9, have, at: Math.floor((18 / 150) * have.length) };
