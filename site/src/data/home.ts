// What the first page tells about the program: six things, each with a picture of its own from the window.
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
