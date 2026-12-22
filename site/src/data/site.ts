// Everything the site says. Facts come from the repository's README, CHANGELOG and the release's own files.
const repo = 'https://github.com/Piwqust/BoltTorrent';
const file = (name: string) => `${repo}/releases/latest/download/${name}`;

export const site = {
  name: 'BoltTorrent',
  title: 'BoltTorrent: a fast torrent client for Windows and Mac',
  description:
    'A free torrent client written in Rust. It brings your qBittorrent list over, has a compatible Web UI, and can seed through your VPN with a kill switch.',
  repo,
  // The version and the sizes are those of the release the buttons lead to. Change them with each release.
  version: '2.6.0',
  released: '2026-12-22',
  license: 'GPL-3.0-or-later',
  links: {
    releases: `${repo}/releases/latest`,
    changelog: `${repo}/blob/main/CHANGELOG.md`,
    issues: `${repo}/issues`,
    licence: `${repo}/blob/main/LICENSE`,
    readme: `${repo}#readme`,
    sums: file('SHA256SUMS.txt'),
  },
};

export type Build = { id: string; os: 'windows' | 'mac'; name: string; label: string; size: string; href: string; note: string };
export const builds: Record<'setup' | 'portable' | 'arm' | 'intel', Build> = {
  setup: { id: 'setup', os: 'windows', name: 'Installer', label: 'Download for Windows', size: '57 MB', href: file('bolttorrent-setup.exe'), note: 'For your user only, no administrator rights' },
  portable: { id: 'portable', os: 'windows', name: 'Portable', label: 'Portable .zip', size: '50 MB', href: `${repo}/releases/download/v2.6.0/bolttorrent-2.6.0-windows-x64.zip`, note: 'Unpack and run. You replace the files yourself when a version comes out' },
  arm: { id: 'arm', os: 'mac', name: 'Apple silicon', label: 'Download for Mac', size: '25 MB', href: file('bolttorrent-macos-arm64.dmg'), note: 'M-series chips' },
  intel: { id: 'intel', os: 'mac', name: 'Intel', label: 'Mac with Intel', size: '29 MB', href: file('bolttorrent-macos-x86_64.dmg'), note: 'Intel processors' },
};

export const nav = [
  { label: 'Features', href: '/features/' },
  { label: 'VPN seeding', href: '/#vpn' },
  { label: 'Download', href: '/download/' },
];

export const home = {
  h1: 'A fast torrent client for Windows and Mac.',
  note: 'Every torrent travels in pieces. So does this page: it has 333 of them, and the bar below shows the ones you have.',
  statement: [
    'You drop in a torrent or paste a magnet link. The pieces come from people who already have them, in whatever order they can.',
    'BoltTorrent checks each one, puts it in its place, and passes it on.',
  ],
  peers: 'Nine peers, and not one of them has the whole file. Together they do.',
  window: {
    title: 'Two looks, one list.',
    tablo: 'Tablo has big figures, a live speed graph and a panel of details.',
    classic: 'Classic has the menus, the sidebar and the dense table that qBittorrent users expect.',
    alt: {
      'tablo-dark': 'BoltTorrent in the Tablo look, dark: download speed 7.5 MB/s with its graph, eight torrents in rows, and the details of one with its map of pieces',
      'tablo-light': 'The same window in the Tablo look, light',
      'classic-dark': 'BoltTorrent in the Classic look, dark: menus, a toolbar, a sidebar of filters, a dense table and a details pane below',
      'classic-light': 'The same window in the Classic look, light',
    },
  },
  vpn: {
    title: 'Seed through your VPN or not at all.',
    text: [
      'BoltTorrent ties the seeding of your own releases to the adapter you pick. Trackers, peers and DNS all leave through it, and the system gets no other route to choose.',
      'The adapter goes away: seeding stops within a second. It comes back: so does the seeding. Downloads run apart from it and never notice.',
    ],
    note: 'It is an extra for people who publish torrents. It stays off, and out of sight, until you want it.',
    regular: 'Regular network',
    regularState: 'Downloads and seeds, as in any client',
    air: 'VPN seeding',
    on: 'Going out through the adapter only',
    off: 'Stopped. No announces, no connections',
  },
  growth: {
    title: 'Share it and it grows.',
    text: 'BoltTorrent counts the whole copies you give away. A torrent starts as a sprout, and its details say what comes next and roughly when.',
    ranks: [
      { name: 'Sprout', at: '1', form: 'sprout' },
      { name: 'Tree', at: '10', form: 'tree' },
      { name: 'Grove', at: '100', form: 'grove' },
      { name: 'Forest', at: '1,000', form: 'forest' },
      { name: 'Taiga', at: '10,000', form: 'taiga' },
    ] as const,
  },
  awards: {
    title: '64 awards, 19 of them secret.',
    text: 'Counted from what the client really did. Each one is drawn and animated for its own reason.',
  },
  facts: [
    { t: 'No telemetry', d: 'It asks GitHub twice a day whether a new version is out. You can switch that off.' },
    { t: 'Rust all the way', d: 'The engine is a fork of rqbit. The window is drawn on the GPU, so a list of thousands stays quick.' },
    { t: 'Signed updates', d: 'A new version goes in when you quit. A file whose signature does not match is never run.' },
    { t: 'Free software', d: 'GPL-3.0-or-later. Read it, build it, change it, share what you changed.' },
    { t: 'No Linux yet', d: 'Tying a socket to one adapter is written for each system by hand. So far that is Windows and macOS.' },
  ],
  end: {
    title: '333 of 333.',
    text: 'That was the whole page. The program is not much longer to fetch.',
  },
};

export type Daily = { id: string; title: string; text: string; alt: string };
export const daily: Daily[] = [
  { id: 'watch', title: 'Watch before it finishes', text: 'Press play on a half-downloaded video. The pieces the player needs come first, and you can seek.', alt: 'The files of a video torrent at 7 percent, with a button that opens the playlist in a player' },
  { id: 'list', title: 'Bring your qBittorrent list', text: 'Folders, trackers, categories, tags, limits and counters move in one go. The files stay where they are, and qBittorrent’s own list is only read.', alt: 'The Classic look with torrents, categories and trackers in the sidebar' },
  { id: 'tools', title: 'Keep the tools you have', text: 'Sonarr, Radarr, Prowlarr, VueTorrent and phone apps connect to it as if it were qBittorrent 5.3.1.', alt: 'Settings, Access: the Web UI switched on, with its address and port' },
  { id: 'remote', title: 'Run the one on your server', text: 'Open the qBittorrent of a NAS or a seedbox on a page of its own, and add, start and stop its torrents from here.', alt: 'A remote qBittorrent called Seedbox with its own list of torrents and a violet title bar' },
  { id: 'find', title: 'Search every indexer at once', text: 'Jackett, Prowlarr and qBittorrent’s search plugins answer in one table. RSS rules fetch the next episode while you are away.', alt: 'Search results for ubuntu from several engines, sorted by seeders' },
  { id: 'fixes', title: 'See what went wrong, and fix it', text: 'A full disk, a dead tracker, a missing folder: every problem stands in one list, each with a button.', alt: 'The What to fix panel with five problems, each with its button' },
  { id: 'stats', title: 'Know your numbers', text: 'Traffic by hour, day and month, records, ratio over time, the torrents that did the most. Export it as CSV.', alt: 'Statistics for 30 days: 203 GB sent, 58.9 GB received, ratio 3.5, and a chart of traffic by day' },
];

export const download = {
  title: 'Download',
  description: 'BoltTorrent 2.6.0 for Windows 10 and 11 and for macOS 13 and later: installer, portable archive, disk images, checksums and what to do at the first start.',
  h1: 'Take the rest of it.',
  lead: 'Version 2.6.0 of 22 December 2026. Free, without ads and without an account.',
  first: {
    windows: ['Windows does not know the file yet, because it has no paid code signature. Press More info, then Run anyway.', 'Allow it in the firewall when Windows asks. Then other peers can connect to you.', 'Pick a look, drop in a torrent.'],
    mac: ['Drag BoltTorrent into Applications and open it.', 'Apple has not notarized the app, so macOS stops the first start. Open System Settings, Privacy & Security, and press Open Anyway.', 'Allow incoming connections and the local network when macOS asks. The second one opens the port on your router.'],
  },
  facts: [
    { t: 'What it needs', d: 'Windows 10 or 11, 64-bit, with Direct3D 11. Or a Mac with macOS 13 or later.' },
    { t: 'What it changes', d: 'A folder for your user, a Start menu shortcut and an entry in Settings, Apps. Opening torrent files and starting with Windows are boxes you tick.' },
    { t: 'What stays', d: 'Your list and settings survive every update, and an uninstall too, unless you ask for them to go.' },
    { t: 'How it updates', d: 'On Windows it fetches a new version, checks its signature and installs it when you quit. A portable copy and the Mac app only tell you.' },
  ],
  check: {
    title: 'Check the file',
    text: 'Each release lists its checksums, and GitHub can confirm that the file was built from this source:',
    command: 'gh attestation verify bolttorrent-setup.exe --repo Piwqust/BoltTorrent',
  },
};

export const features = {
  title: 'Features',
  description: 'The full list of what BoltTorrent does: downloading, seeding, the qBittorrent-compatible Web UI, search, RSS, statistics, seeding through a VPN, and what is left out.',
  h1: 'All of it, line by line.',
  lead: 'BoltTorrent follows qBittorrent 5.3.1 feature by feature. If you look for something of its own, start typing.',
  groups: [
    { t: 'Adding and downloading', items: [
      'Add by .torrent file, magnet link or http link, by drop, paste or dialog',
      'Pick files by checkbox or by mask, such as *.mkv or /regex/',
      'High, normal or no priority for each file',
      'Sequential order, or first and last pieces first',
      'Watch video or listen to audio while it downloads, with an .m3u8 playlist for VLC and others',
      'Rename files and folders, even before the start',
      'Original, subfolder or flat content layout, and file names left out by mask',
      'Reserve disk space, keep unfinished files in a folder of their own',
      'Watch folders, each with its own category and layout',
      'Merge the trackers of a torrent that is already in the list',
    ] },
    { t: 'Seeding and sharing', items: [
      'Limits by ratio, by time and by time without upload, for all torrents or for one',
      'What happens at the limit: stop, remove, or super seeding',
      'Queues for downloads and for seeds, slow torrents left out of them',
      'Create a .torrent, v1, v2 or hybrid, and seed it at once',
      'Copies you gave away, from Sprout to Taiga',
      '64 awards, 19 of them secret',
      'Quiet mode: one switch caps upload so games and calls keep the network',
      'Alternative speed limits on a schedule',
    ] },
    { t: 'Seeding through a VPN', items: [
      'Every socket tied to the adapter you pick: trackers, peers and DNS',
      'Stops within a second when the adapter goes, returns by itself',
      'Files opened read-only, and nothing is ever downloaded there',
      'Works with WireGuard, OpenVPN, Tailscale and any other adapter with an address',
      'A health page: the adapter, the port, incoming peers, trackers, the last day by the hour',
      'Off until you turn it on',
    ] },
    { t: 'With other programs', items: [
      'Your list comes over from qBittorrent in one go',
      'Web UI and WebAPI v2 compatible with qBittorrent, with HTTPS and login',
      'Works with VueTorrent, Sonarr, Radarr, Prowlarr and phone apps',
      'A remote qBittorrent on a server, a NAS or a seedbox in a window of its own',
      'Run a program when a torrent is added or finishes',
      'A local HTTP API with Prometheus metrics',
      'E-mail when a download finishes',
    ] },
    { t: 'Finding', items: [
      'Search across Jackett and Prowlarr indexers',
      'Search plugins in qBittorrent’s format',
      'RSS and Atom feeds with download rules, wildcards, regex and episode filters',
      'Import and export of rules in qBittorrent’s format',
      'Filters in the list such as size:>1gb, ratio:<1, added:<7d and tag:linux',
    ] },
    { t: 'Network and protocol', items: [
      'BitTorrent v2 and hybrid torrents',
      'DHT, peer exchange, local peer discovery, uTP, UPnP and NAT-PMP',
      'Protocol encryption: prefer, require, allow or off',
      'Web seeds and HTTP seeds',
      'I2P through i2pd or Java I2P',
      'SOCKS5 proxy that no torrent traffic goes around',
      'IP blocklists, and bans by peer, address, block or range',
      'Private torrents without DHT and peer exchange, tracker keys hidden everywhere',
    ] },
    { t: 'Seeing what happens', items: [
      'Statistics by hour, day and month, with records and an export to CSV',
      'Drag across the speed graph to see which torrents moved how much',
      'A map of pieces and of what your peers have',
      'Peers with their client, flags, encryption and, if you like, country',
      'What to fix: one list of problems, a button for each',
      'A log for the program, for each torrent and for each peer',
    ] },
    { t: 'Window and keyboard', items: [
      'Two looks, each in light and dark, with your own accent, fonts, density and text size',
      'English and Russian',
      'A command palette and a key for every action',
      'A mini window that stays on top',
      'Settings that explain themselves, list what you changed and can be undone',
      'A lock with a password',
      'On a Mac: the menu bar, Command shortcuts, progress in the Dock',
      'Settings, rules and the list in one backup file',
    ] },
    { t: 'Left out', items: [
      'WebTorrent',
      'A DLNA media server',
      'The fast extension, BEP 6',
      'Linux, for now',
    ] },
  ],
};
