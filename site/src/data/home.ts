// What the first page tells. Its thread is what the others put off: wishes that are years old there and took hours here, what qBittorrent and Transmission leave to their users, and what is left of a download after a power cut.
// Every number comes from GitHub (pulse.json, written by scripts/pulse.mjs) or from the source of the program it is about, and the page says which version that was.
import pulse from './pulse.json';

const hours = (a: string, b: string) => (Date.parse(b) - Date.parse(a)) / 36e5;
const out = (v: string) => pulse.versions.find((x) => x.v === v)!.at;
const asks = pulse.asks.map((a) => ({ ...a, long: hours(a.asked, out(a.v)) }));

/* ---- old wishes ---- */
/** The same wish in two places: its number here and at qBittorrent. One that is no longer open there is no longer told */
export const wishes = [
  { ours: 42, theirs: 257, t: 'Check one file, not the whole torrent' },
  { ours: 16, theirs: 5191, t: 'See the client on another computer in this window' },
  { ours: 19, theirs: 5779, t: 'Choose the category by the name of the torrent' },
  { ours: 29, theirs: 13556, t: 'Call a torrent complete without checking it' },
  { ours: 34, theirs: 18168, t: 'Delete some files and go on seeding the rest' },
].flatMap((w) => { const a = asks.find((x) => x.n === w.ours)!, b = pulse.elsewhere.find((x) => x.n === w.theirs)!; return b.open ? [{ ...w, long: a.long, v: a.v, since: b.asked, votes: b.votes }] : []; });

/* ---- what the others leave to you ---- */
/** Looked up on 25 December 2026 in the menus and the source of qBittorrent 5.3.2 and Transmission 4.1.5, as they come, without plugins. BiglyBT has most of it too, so never write that nobody else does */
export const others = { qb: '5.3.2', tr: '4.1.5', on: '26 December 2026' };
interface Card { t: string; d: string; href: string; qb: string; tr: string }
export const cards: Record<'watch' | 'why' | 'disk' | 'episodes' | 'undo', Card> = {
  watch: { t: 'Watch it before it is done', d: 'Press play when a film is half here, and jump to any place. The pieces for that place come first, and it opens in the player you already have.', href: '/features/#adding', qb: 'Opens what has come in so far. A request to play it properly is open since 2012.', tr: 'Has no button for it. People ask for one since 2023.' },
  why: { t: 'It says why it is slow', d: 'A limit, a full disk, no seeds: one sentence tells you, with a button beside it if one can help.', href: '/features/#seeing', qb: 'Says “Stalled”. You find out the rest.', tr: 'Shows the speed. You find out the rest.' },
  disk: { t: 'It stops before the disk is full', d: 'At 2 GB left the downloads pause. Make room, and they go on by themselves.', href: '/features/#adding', qb: 'Asked for in 2019, still open.', tr: 'Asked for in 2021, still open.' },
  episodes: { t: 'New episodes, and no rules to write', d: 'Find one in your feeds and press Download new episodes. The rest of the season comes by itself, and so does the next one.', href: '/features/#finding', qb: 'Can do it once you have written the rule.', tr: 'Has no feeds.' },
  undo: { t: 'Removed the wrong one?', d: 'For ten minutes one key brings it back, with its progress and its settings, as long as you kept the files.', href: '/features/#seeing', qb: 'Has no undo. You add it again.', tr: 'Has no undo. You add it again.' },
};
/** true and false are a tick and a dash. The last row is one that we lose */
type Cell = boolean | string;
export const table: { t: string; us: Cell; qb: Cell; tr: Cell }[] = [
  { t: 'Memory with a thousand torrents', us: '56 MB', qb: '101 MB', tr: '86 MB' },
  { t: 'Connect your VPN by itself, from its file', us: true, qb: false, tr: false },
  { t: 'Wait when the VPN is gone, and tell you', us: true, qb: 'Stops, if you tied it to the adapter', tr: false },
  { t: 'Play a film before it is done, from any place', us: true, qb: 'What is there so far', tr: false },
  { t: 'Say in words why a download is slow', us: true, qb: false, tr: false },
  { t: 'Pause when the disk is nearly full, and go on', us: true, qb: false, tr: false },
  { t: 'Check one file, not the whole torrent', us: true, qb: false, tr: false },
  { t: 'Delete some files and go on seeding the rest', us: true, qb: false, tr: false },
  { t: 'Take back a removal', us: 'For ten minutes', qb: false, tr: false },
  { t: 'Fetch new episodes', us: 'With one press', qb: 'With rules you write', tr: false },
  { t: 'Write progress down, in case the power goes', us: 'Every 16 MB', qb: 'Every hour', tr: 'Every 6 minutes' },
  { t: 'Install new versions by itself', us: true, qb: 'Opens the web page', tr: 'On a Mac' },
  { t: 'Show the client on another computer in its window', us: true, qb: 'In the browser', tr: true },
  { t: 'Share with browsers over WebTorrent', us: false, qb: true, tr: false },
];

/* ---- after a power cut ---- */
/** How much of the last hour of a download may have to come again, in minutes. Ours is written down after every 16 MB (librqbit, FLUSH_BITV_EVERY_BYTES): 1.6 seconds at 10 MB/s. The others by the clock: Transmission's
 *  SaveInterval is 360 s (libtransmission/session.cc), qBittorrent's SaveResumeDataInterval 60 minutes (sessionimpl.cpp). Both also save at some events, so this is the most, not the usual */
export const lost = [{ name: 'BoltTorrent', again: '16 MB', min: 1.6 / 60 }, { name: 'Transmission', again: 'up to 6 minutes', min: 6 }, { name: 'qBittorrent', again: 'up to an hour', min: 60 }];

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
