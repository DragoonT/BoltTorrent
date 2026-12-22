// The parts of the two looks, for the plate at the top of the Features sheet. Pixels of a 1682 x 1054 picture; both prints have the same places.
// box: left, top, right, bottom. from: the side of the window its number stands on. to: where the leader ends. ru: the same where the window speaks Russian and its words stand elsewhere.
export type Side = 'top' | 'left' | 'right' | 'bottom';
export type Part = { t: string; d: string; box: [number, number, number, number]; from: Side; to: [number, number]; ru?: { box?: [number, number, number, number]; to?: [number, number] } };
export const placed = (p: Part, russian: boolean): Part => (russian && p.ru ? { ...p, ...p.ru } : p);
export type LookId = 'tablo' | 'classic';
export const W = 1682, H = 1054;

export const looks: { id: LookId; t: string; alt: { light: string; dark: string }; parts: Part[] }[] = [
  { id: 'tablo', t: 'Tablo', alt: {
    light: 'BoltTorrent in the Tablo look, light: download speed with its graph, the queue, eight torrents in rows, and the details of one with its map of pieces',
    dark: 'The same window in the Tablo look, dark',
  }, parts: [
    { t: 'Download speed', d: 'The big figure is now, the graph is the last 30 minutes or any span up to a month. Drag across it to see which torrents moved how much.', box: [16, 70, 484, 266], from: 'top', to: [236, 122] },
    { t: 'Commands', d: 'Type what you want: a command, a setting or the name of a torrent. If a command has a key, it stands beside it, so you learn it on the way.', box: [527, 9, 737, 44], from: 'top', to: [632, 14] },
    { t: 'The queue', d: 'When everything will be done, and what the computer does then. It can go to sleep or shut down, with a minute for you to say no.', box: [727, 70, 942, 266], from: 'top', to: [835, 84] },
    { t: 'Details of one torrent', d: 'What it does now, its log, peers, trackers, sources and options. The arrow at the top takes the panel out into a window of its own.', box: [1188, 70, 1666, 1003], from: 'top', to: [1447, 84] },
    { t: 'The map of pieces', d: 'Black is what you have, in the order of the file. The line below it shows how many copies there are among your peers.', box: [1200, 354, 1655, 478], from: 'right', to: [1651, 402] },
    { t: 'A download', d: 'Size, time left and peers in one line, then how far it is and how fast. Right-click it for everything else.', box: [16, 382, 1171, 446], from: 'left', to: [28, 414] },
    { t: 'A seed', d: 'Its bar is the way to the next milestone. This one has a sprout and is on its way to the first whole copy given away.', box: [690, 720, 1019, 758], from: 'bottom', to: [945, 741] },
    { t: 'The bottom line', d: 'Speed both ways, peers, what this session has moved so far and how much room is left on the disk.', box: [0, 1020, 1682, 1054], from: 'bottom', to: [472, 1037], ru: { to: [494, 1037] } },
  ] },
  { id: 'classic', t: 'Classic', alt: {
    light: 'BoltTorrent in the Classic look, light: menus, a toolbar, a sidebar of filters, a dense table and a details pane below',
    dark: 'The same window in the Classic look, dark',
  }, parts: [
    { t: 'Menus', d: 'Where your hand looks for them. File, Remote qBittorrent opens the one on your server or NAS.', box: [166, 8, 550, 42], from: 'top', to: [358, 14], ru: { box: [166, 8, 712, 42], to: [415, 14] } },
    { t: 'Speed limits', d: 'Down and up, two presses away. Quiet mode, which caps upload while you play or call, is in the same menu and has its own feather in the toolbar.', box: [1506, 58, 1620, 99], from: 'top', to: [1563, 64] },
    { t: 'The table', d: 'As dense as you like it. Rows can stand in groups by status, category, tracker, folder or day, and a wide table scrolls sideways.', box: [293, 111, 1682, 486], from: 'right', to: [1674, 275] },
    { t: 'Tabs of details', d: 'General, log, trackers, peers, HTTP sources, files, speed, options. The pane goes below, to the right or into its own window.', box: [293, 684, 1675, 729], from: 'right', to: [1672, 700] },
    { t: 'The map of pieces', d: 'Blue is done. The green line under it shows how many copies there are among your peers, 10.27 in this case.', box: [305, 742, 1675, 774], from: 'right', to: [1672, 760] },
    { t: 'Filters', d: 'By state, category and tracker. Drag a torrent onto a category to put it there, right-click a line to act on all of it.', box: [4, 118, 287, 722], from: 'left', to: [16, 420] },
    { t: 'Speed over time', d: 'Down and up over the last minutes, at the foot of the sidebar. A press on it opens Statistics.', box: [0, 923, 291, 1018], from: 'left', to: [16, 990] },
    { t: 'The status bar', d: 'The port, DHT nodes, speed both ways with the totals of this session, and the room left on the disk.', box: [0, 1020, 1682, 1054], from: 'bottom', to: [424, 1037], ru: { to: [436, 1037] } },
  ] },
];
