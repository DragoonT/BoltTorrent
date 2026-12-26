// The first page lets the visitor break the program, and shows how it copes. Each trouble has a line on what the other two do in the same place: looked up in the menus and the source of qBittorrent 5.3.2 and
// Transmission 4.1.5, as they come, without plugins (data/home.ts, others). BiglyBT and some small clients have parts of it too, so never write that nobody else does.
/** Memory with so many torrents in the list, in megabytes: what Task Manager calls "Memory", the window open, five minutes after a start, on Windows 11 on 26 December 2026. A torrent of the test has 12 files, 1500 pieces and four trackers
 *  that do not answer; 8 and 100 are short lists: there Transmission takes less than we do, and the page says so. qBittorrent holds 123 MB for the first two minutes and then lets go of a part, so all three are read after five */
export const memory = {
  at: [8, 100, 1000] as const,
  of: [{ name: 'BoltTorrent', mb: [21, 31, 56] }, { name: 'Transmission', mb: [13, 29, 86] }, { name: 'qBittorrent', mb: [17, 35, 101] }],
  most: 108, versions: { us: '2.9.0', tr: '4.1.4', qb: '5.3.0' },
};

/** slot: where the lemon tile stands in the window while it is this one's turn: over the details (side), over the list (list), or over the tiles on top (top) */
export type Slot = 'side' | 'list' | 'top';
export interface Trouble { id: string; nav: string; slot: Slot; t: string; d: string; press: string; again?: string; qb: string; tr: string }
export const troubles: readonly Trouble[] = [
  { id: 'thousand', nav: 'A thousand torrents', slot: 'side', t: 'Give it a thousand torrents', d: 'A torrent is awake while somebody asks for it. The others sleep and cost next to nothing.', press: 'Add 992 more', qb: '', tr: '' },
  { id: 'slow', nav: 'Slow', slot: 'list', t: 'Slow it down', d: 'Pick a way. It tells you in one sentence what is wrong, with a button beside it if one can help.', press: 'Quiet mode', qb: '', tr: '' },
  { id: 'film', nav: 'Too early', slot: 'side', t: 'Press play too early', d: 'Jump to any place. The pieces for it come first, and the film opens in the player you already have.', press: 'Play it now', qb: 'Opens what has come in so far. A request to play it properly is open since 2012.', tr: 'Has no button for it. People ask for one since 2023.' },
  { id: 'disk', nav: 'Full disk', slot: 'top', t: 'Fill up the disk', d: 'At 2 GB left the downloads pause. Make room, and they go on by themselves.', press: 'Fill it', qb: 'Asked for in 2019, still open.', tr: 'Asked for in 2021, still open.' },
  { id: 'vpn', nav: 'No VPN', slot: 'side', t: 'Cut the VPN', d: 'Give it the WireGuard file of your VPN and it connects by itself: no driver, no administrator, no second program. When the VPN goes, the torrents wait, and nothing goes around it.', press: 'Cut the connection', qb: 'Leaves that to another program. A VPN inside is asked for since 2025.', tr: 'Leaves that to another program. A VPN inside was asked for in 2023 and declined.' },
  { id: 'week', nav: 'A week alone', slot: 'top', t: 'Leave it alone for a week', d: 'New episodes come by themselves, and so does the next season. One press on the first one was all.', press: 'Skip a week', qb: 'Can do it once you have written the rule.', tr: 'Has no feeds.' },
  { id: 'undo', nav: 'Wrong one', slot: 'side', t: 'Remove the wrong one', d: 'For ten minutes one key brings it back, with its progress and its settings, as long as you kept the files.', press: 'Remove Sintel', qb: 'Has no undo. You add it again.', tr: 'Has no undo. You add it again.' },
  { id: 'power', nav: 'Power cut', slot: 'side', t: 'Pull the plug', d: 'It writes its progress down after every 16 MB, so it goes on from where it was. The others go by the clock.', press: 'Pull the plug', qb: '', tr: '' },
];

/** What the other two write beside a download that is slow (transferlistmodel.cpp, TorrentDelegate.cc) */
export const theySay = { qb: 'Downloading', tr: 'Downloading from 9 of 22 connected peers' };
/** What a power cut leaves of the last hour of a download, at worst, in the order of `lost` (data/home.ts) */
export const kept = ['all but 16 MB', 'all but 6 minutes', 'nothing'] as const;
/** What holds a download back, in the program's own words (why.rs): the speed that is left of it, in KB/s for each of the three that download */
export const reasons = [
  { id: 'quiet', b: 'Turn on Quiet mode', icon: 'gauge', says: 'Quiet mode is on: 1 MB/s for all downloads together.', act: 'Full speed', left: [600, 240, 160] },
  { id: 'disk', b: 'Take a tired old disk', icon: 'hard-drive', says: "The disk can't keep up: each write waits 1.8 s.", act: '', left: [900, 400, 300] },
  { id: 'port', b: 'Close the port', icon: 'router', says: 'No peer has connected to you in 25 min. Check that port 42171 is open in the router.', act: 'Network settings', left: [1200, 500, 300] },
] as const;

/** What comes while nobody looks: the episode, the day on which it is there, its size */
export const SERIES = 'Paper Boats', BEGIN = Date.UTC(2026, 11, 26);
export const episodes = [{ e: 'S02E09', days: 7, size: '1.5 GB' }, { e: 'S02E10', days: 14, size: '1.6 GB' }, { e: 'S03E01', days: 107, size: '1.8 GB' }] as const;
