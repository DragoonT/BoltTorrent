// The figures of the Features sheet: which view of the window belongs to which line of the list, and the place in it the marker goes over.
// mark: left, top, width, height in pixels of a 1682 x 1054 picture. The lines are those of features.ts, word for word.
import { w } from '../i18n/t';
import { groups } from './features';

export const figures: Record<string, { t: string; alt: string }> = {
  gate: { t: w('Adding a torrent'), alt: 'The dialog Before you start: the folder, a mask, and nine files with checkboxes' },
  files: { t: w('The files of a torrent'), alt: 'The details of a video torrent at 7 percent, with its files, a button that opens the playlist in a player, and a search field' },
  fixes: { t: w('What to fix'), alt: 'The What to fix panel with five problems, each with buttons that deal with it' },
  downloads: { t: w('Settings, Downloads'), alt: 'Settings open at Downloads: folders, disk space, and the list On this page' },
  classic: { t: w('The Classic look'), alt: 'The Classic look: menus, a toolbar, a sidebar of filters, a table and a details pane' },
  tablo: { t: w('The Tablo look'), alt: 'The Tablo look: speed, upload, queue and today in tiles, eight torrents in rows, details on the right' },
  create: { t: w('Create .torrent'), alt: 'The dialog Create .torrent: what to seed, name, trackers, private, seed it right away' },
  gatevpn: { t: w('Adding, with VPN seeding on'), alt: 'The add dialog asks first: download, or seed your own files through the VPN' },
  access: { t: w('Settings, Access'), alt: 'Settings open at Access: the Web UI is on, with its address and port' },
  remote: { t: w('A remote qBittorrent'), alt: 'The list of a remote qBittorrent called Seedbox, under a violet title bar' },
  search: { t: w('Search'), alt: 'Search results for ubuntu from several engines in one table, sorted by seeders' },
  rss: { t: w('RSS, new items'), alt: 'RSS feeds in folders, and their new items with a Download button each' },
  rules: { t: w('RSS, a rule'), alt: 'A download rule for Fedora releases: words it must and must not contain, feeds, an episode filter' },
  stats: { t: w('Statistics, 30 days'), alt: 'Statistics for 30 days: sent, received, ratio, peak speed, and a chart of traffic by day' },
  year: { t: w('Statistics, a year'), alt: 'Statistics for 12 months with a chart by month, records and the ratio over time' },
  peers: { t: w('Peers of a torrent'), alt: 'The peers of a torrent with their client, country, lock for encryption, progress and speed' },
  table: { t: w('Tablo, as a table'), alt: 'The list as a table grouped by state, with totals' },
  journal: { t: w('The log of a torrent'), alt: 'The log of one torrent, with highlights and the full log' },
  appearance: { t: w('Settings, Appearance'), alt: 'Settings open at Appearance: two looks, seven themes and a live preview' },
  palette: { t: w('The command palette'), alt: 'The command palette with commands and their keys' },
  shortcuts: { t: w('Settings, Shortcuts'), alt: 'Settings open at Shortcuts: a table of commands and keys' },
};

type Mark = [number, number, number, number];
/** see: figures of a line, and the place of the mark where the window speaks Russian and its words stand elsewhere. more: words people look for that the line does not use. to: another sheet that says more. */
export type Line = { see?: [fig: string, at: Mark, ru?: Mark][]; more?: string; to?: { href: string; t: string } };
export const lines: Record<string, Line> = {
  'Add by .torrent file, magnet link or http link: drop it, paste it or open the dialog': { see: [['gate', [472, 92, 215, 38], [464, 90, 243, 38]]], more: 'url open import' },
  'Pick files by checkbox or by mask, such as *.mkv or /regex/': { see: [['gate', [472, 428, 736, 40]]], more: 'select wildcard regular expression' },
  'High, normal or no priority for each file': { see: [['files', [1204, 314, 440, 22]]], more: 'skip' },
  'Sequential order, or first and last pieces first': { more: 'in order' },
  'Watch video or listen to audio while it downloads, with an .m3u8 playlist for VLC and others': { see: [['files', [1207, 368, 231, 36], [1207, 391, 209, 35]]], more: 'stream streaming play player preview movie music' },
  'Rename files and folders, even before the start': { see: [['gate', [472, 347, 738, 42]]], more: 'name' },
  'Point a torrent at a folder that already has its files, under any name': { see: [['fixes', [571, 229, 217, 37], [571, 229, 274, 35]]], more: 'existing cross-seed relocate' },
  'Original, subfolder or flat content layout, and file names left out by mask': { see: [['gate', [520, 844, 680, 34]]], more: 'exclude skip' },
  'Watch folders, each with its own category and layout': { see: [['downloads', [1360, 372, 154, 28]]], more: 'monitored auto add' },
  'Categories with their own folder, limits and tags, which take new torrents by name': { see: [['classic', [14, 455, 266, 110]]], more: 'labels automatic management' },
  'Reserve disk space, keep unfinished files in a folder of their own': { more: 'preallocate incomplete temp' },

  'Limits by ratio, by time and by time without upload, for all torrents or for one': { see: [['tablo', [70, 874, 250, 24], [62, 872, 332, 23]]], more: 'share limit seeding goal' },
  'Queues for downloads and for seeds, slow torrents left out of them': { see: [['tablo', [727, 70, 216, 197]]], more: 'queue at once active' },
  'Create a .torrent, v1, v2 or hybrid, and seed it at once': { see: [['create', [484, 727, 422, 22], [484, 725, 440, 24]]], more: 'make new publish' },
  'Delete some files of a torrent and go on seeding the rest': { see: [['files', [1326, 337, 292, 22], [1201, 360, 322, 22]]], more: 'remove partial' },
  'Copies you gave away, from Sprout to Taiga': { see: [['tablo', [690, 722, 226, 34]]], more: 'tree grove forest milestone' },
  '64 awards, 19 of them secret': { more: 'achievements trophies', to: { href: '/awards/', t: 'Awards' } },
  'Quiet mode: one switch caps upload so games and calls keep the network': { see: [['tablo', [1342, 9, 38, 36]]], more: 'throttle turtle slow bandwidth' },
  'Alternative speed limits on a schedule': { more: 'throttle bandwidth timer scheduler' },

  'Every socket tied to the adapter you pick: trackers, peers and DNS': { more: 'bind interface kill switch', to: { href: '/vpn/', t: 'VPN seeding' } },
  'Stops within a second when the adapter goes, returns by itself': { more: 'kill switch killswitch leak' },
  'Files opened read-only, and nothing is ever downloaded there': { see: [['gatevpn', [864, 355, 312, 42], [856, 326, 291, 43]]] },
  'A health page: the adapter, the port, incoming peers, trackers, the last day by the hour': { more: 'status' },

  'Your list comes over from qBittorrent in one go': { see: [['downloads', [1360, 302, 214, 28]]], more: 'import migrate move switch', to: { href: '/from-qbittorrent/', t: 'From qBittorrent' } },
  'Web UI and WebAPI v2 compatible with qBittorrent, with HTTPS and login': { see: [['access', [384, 334, 384, 32], [384, 334, 436, 32]]], more: 'browser remote password' },
  'Works with VueTorrent, Sonarr, Radarr, Prowlarr and phone apps': { see: [['access', [396, 222, 790, 52], [390, 219, 822, 52]]], more: 'lidarr arr android ios mobile' },
  'A remote qBittorrent on a server, a NAS or a seedbox on a page of its own': { see: [['remote', [303, 9, 520, 36], [312, 9, 562, 36]]], more: 'connect' },
  'Run a program when a torrent is added or finishes': { more: 'script command hook' },
  'A local HTTP API with Prometheus metrics': { see: [['access', [1360, 337, 242, 28], [1356, 336, 192, 48]]], more: 'rest scripts grafana' },
  'E-mail when a download finishes': { more: 'mail smtp notification' },

  'Search across Jackett and Prowlarr indexers': { see: [['search', [955, 364, 204, 300]]], more: 'torznab engine find' },
  'Search plugins in qBittorrent’s format': { see: [['search', [1008, 938, 190, 32], [826, 937, 248, 34]]], more: 'python nova engine' },
  'RSS and Atom feeds with download rules, wildcards, regex and episode filters': { see: [['rss', [596, 212, 98, 38], [597, 212, 112, 38]], ['rules', [888, 540, 582, 118]]], more: 'series shows automatic auto download' },
  'Import and export of rules in qBittorrent’s format': { see: [['rules', [592, 457, 250, 58], [587, 457, 294, 58]]] },
  'Filters in the list such as size:>1gb, ratio:<1, added:<7d and tag:linux': { see: [['tablo', [804, 281, 247, 38], [751, 281, 245, 38]]], more: 'search find query' },

  'BitTorrent v2 and hybrid torrents': { see: [['gate', [633, 188, 67, 33], [664, 189, 77, 31]]], more: 'bep 52 btmh merkle' },
  'DHT, peer exchange, local peer discovery, uTP, UPnP and NAT-PMP': { see: [['classic', [436, 1022, 142, 30], [453, 1022, 140, 30]]], more: 'pex lsd port forwarding router' },
  'Protocol encryption: prefer, require, allow or off': { more: 'mse pe obfuscation' },
  'Web seeds and HTTP seeds': { see: [['classic', [800, 688, 180, 36], [834, 688, 208, 36]]], more: 'bep 17 19 sources' },
  'I2P through i2pd or Java I2P': { more: 'anonymous sam' },
  'SOCKS5 proxy that no torrent traffic goes around': { more: 'tor anonymous' },
  'IP blocklists, and bans by peer, address, block or range': { more: 'ipfilter filter emule' },
  'Private torrents without DHT and peer exchange, tracker keys hidden everywhere': { see: [['create', [484, 689, 532, 23], [484, 688, 620, 24]]], more: 'passkey pex' },

  'Statistics by hour, day and month, with records and an export to CSV': { see: [['stats', [1462, 70, 158, 40], [1430, 70, 182, 40]], ['year', [16, 668, 818, 268]]], more: 'graph chart history traffic excel' },
  'Drag across the speed graph to see which torrents moved how much': { see: [['tablo', [26, 194, 444, 66]]], more: 'chart' },
  'A map of pieces and of what your peers have': { see: [['tablo', [1200, 328, 455, 214]]], more: 'availability' },
  'Peers with their client, flags, encryption and, if you like, country': { see: [['peers', [1196, 402, 262, 118]]], more: 'ip geo' },
  'What to fix: one list of problems, a button for each': { see: [['fixes', [515, 64, 140, 32], [514, 64, 147, 32]]], more: 'errors warnings help' },
  'The list says why a torrent stopped: paused, low disk space, limit reached': { see: [['table', [564, 772, 130, 78], [564, 772, 164, 78]]], more: 'status state' },
  'A log for the program, for each torrent and for each peer': { see: [['journal', [1207, 320, 203, 45], [1207, 320, 240, 45]]], more: 'debug journal events' },

  'Two looks, each in light and dark, with your own accent, fonts, density and text size': { see: [['appearance', [364, 294, 782, 113]]], more: 'theme colour color skin night mode customise customize' },
  'English and Russian': { more: 'language translation' },
  'A command palette and a key for every action': { see: [['palette', [489, 211, 703, 57]], ['shortcuts', [364, 233, 938, 50]]], more: 'shortcuts hotkeys', to: { href: '/keyboard/', t: 'Keyboard' } },
  'A mini window that stays on top': { more: 'small widget compact' },
  'Settings that explain themselves, list what you changed and can be undone': { see: [['downloads', [56, 181, 254, 32]]], more: 'options preferences help undo' },
  'A lock with a password': { more: 'security' },
  'On a Mac: the menu bar, Command shortcuts, progress in the Dock': { more: 'macos apple' },
  'Settings, rules and the list in one backup file': { more: 'export import restore move computer' },
};
// A line that was reworded in features.ts must be reworded here too
const known = new Set(groups.flatMap((g) => g.items));
for (const l in lines) if (!known.has(l)) throw new Error(`features-figs.ts: features.ts has no line "${l}"`);

/** The figures are numbered in the order the list first needs them. */
export const figNo = new Map<string, number>();
for (const g of groups) for (const i of g.items) for (const [f] of lines[i]?.see ?? []) if (!figNo.has(f)) figNo.set(f, figNo.size + 1);

/** The part of the picture that is shown for a mark: left, top, width. The frame is 1.6 to 1. */
const middle: Record<string, number> = { gate: 841, gatevpn: 841, create: 840, palette: 841, fixes: 798 }; // a dialog is shown whole in its width
export const cropOf = (fig: string, [x, y, w, h]: Mark): [number, number, number] => {
  const cw = Math.min(1682, Math.max(940, w * 1.45, h * 1.6 * 1.35)), ch = cw / 1.6;
  const inside = (v: number, hi: number) => Math.round(Math.min(Math.max(v, 0), hi));
  return [inside((middle[fig] ?? x + w / 2) - cw / 2, 1682 - cw), inside(y + h / 2 - ch / 2, Math.max(0, 1054 - ch)), Math.round(cw)];
};

/** What to say when somebody looks for a thing that is not in the list because it is not in the program. Every answer is from the README. */
export const answers: { words: string; a: string }[] = [
  { words: w('ads ad advert adverts advertising banner'), a: w('There are no ads, so there is no line about them.') },
  { words: w('telemetry analytics tracking spyware'), a: w('There is no telemetry. What it does talk to is written down in Help.') },
  { words: w('price premium pro paid pay cost subscription licence license'), a: w('It costs nothing, and there is no bigger version to buy. It is free software under the GPL.') },
  { words: w('account sign-up signup register registration'), a: w('You do not need an account.') },
];
