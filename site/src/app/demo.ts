// The eight torrents of the program's own demo (bolttorrent.exe --demo): all of them free to share.
export type State = 'down' | 'queued' | 'paused' | 'up' | 'done';
export interface Torrent {
  id: string; name: string; cat?: 'Linux' | 'Video'; kind: 'disc' | 'archive' | 'film' | 'music' | 'code'; state: State; part: number; pct: string; size: string; have: string; line: string;
  down: number; up: number; peers: number; left: string; ratio: number; swarm: [number, number]; pieces: number; pieceSize: string; avail: string; conn: string;
}
export const torrents: readonly Torrent[] = [
  { id: 'arch', name: 'Arch Linux 2026.12.01', cat: 'Linux', kind: 'disc', state: 'down', part: .643, pct: '64.3%', size: '1.3 GB', have: '856 MB', line: '856 MB of 1.3 GB · 1 min left · 22 peers', down: 4400, up: 188, peers: 22, left: '1 min', ratio: .03, swarm: [409, 25], pieces: 333, pieceSize: '4.0 MB', avail: '10.27', conn: '22 (25)' },
  { id: 'osm', name: 'OpenStreetMap — Europe extract', kind: 'archive', state: 'down', part: .22, pct: '22.0%', size: '3.9 GB', have: '880 MB', line: '880 MB of 3.9 GB · 28 min left · 9 peers', down: 1800, up: 44.5, peers: 9, left: '28 min', ratio: .01, swarm: [72, 11], pieces: 999, pieceSize: '4.0 MB', avail: '4.81', conn: '9 (11)' },
  { id: 'kdenlive', name: 'Kdenlive — editing lessons', cat: 'Video', kind: 'film', state: 'down', part: .07, pct: '7.0%', size: '6.2 GB', have: '446 MB', line: '446 MB of 6.2 GB · 1 h 16 min left · 6 peers', down: 1300, up: 0, peers: 6, left: '1 h 16 min', ratio: 0, swarm: [418, 15], pieces: 794, pieceSize: '8.0 MB', avail: '5.36', conn: '6 (15)' },
  { id: 'fedora', name: 'Fedora Workstation 43 Live', cat: 'Linux', kind: 'disc', state: 'queued', part: 0, pct: '0%', size: '2.4 GB', have: '0 B', line: 'queued, 1st in line · 2.4 GB', down: 0, up: 0, peers: 0, left: '∞', ratio: 0, swarm: [0, 0], pieces: 614, pieceSize: '4.0 MB', avail: '0', conn: '—' },
  { id: 'freesound', name: 'Freesound — nature sounds', kind: 'music', state: 'paused', part: .41, pct: '41.0%', size: '922 MB', have: '378 MB', line: '378 MB of 922 MB', down: 0, up: 0, peers: 0, left: '∞', ratio: .02, swarm: [0, 0], pieces: 461, pieceSize: '2.0 MB', avail: '0', conn: '—' },
  { id: 'godot', name: 'Godot 4.5 — demo projects', cat: 'Linux', kind: 'code', state: 'up', part: 1, pct: '100%', size: '1.7 GB', have: '1.7 GB', line: 'downloaded · seeding to 2.0× · 2 peers', down: 0, up: 270, peers: 2, left: '—', ratio: .08, swarm: [308, 17], pieces: 435, pieceSize: '4.0 MB', avail: '12.4', conn: '2 (17)' },
  { id: 'sintel', name: 'Sintel 4K', cat: 'Video', kind: 'film', state: 'up', part: 1, pct: '100%', size: '4.4 GB', have: '4.4 GB', line: 'downloaded · seeding to 2.0× · 3 peers', down: 0, up: 802, peers: 3, left: '—', ratio: .71, swarm: [66, 1], pieces: 563, pieceSize: '8.0 MB', avail: '3.9', conn: '3 (1)' },
  { id: 'bunny', name: 'Big Buck Bunny 60fps', cat: 'Video', kind: 'film', state: 'done', part: 1, pct: '100%', size: '870 MB', have: '870 MB', line: 'limit reached · ratio 2.00 of 2.00', down: 0, up: 0, peers: 0, left: '—', ratio: 2, swarm: [0, 0], pieces: 435, pieceSize: '2.0 MB', avail: '0', conn: '—' },
];
export const speed = (kb: number) => (kb >= 1000 ? `${(kb / 1000).toFixed(1)} MB/s` : `${kb} KB/s`);
export const stateIcon: Record<State, [string, boolean]> = { down: ['circle-arrow-down', true], queued: ['clock', false], paused: ['circle-pause', false], up: ['circle-arrow-up', true], done: ['circle-check', false] };
/** The last half an hour of the download speed, as the big tile shows it: 54 columns, 0 to 1 */
export const halfHour = [.15, .15, .19, .17, .17, .16, .13, .12, .2, .63, .64, .63, .62, .44, .42, .38, .42, .46, .62, .74, .75, .69, .68, .69, .72, .9, .83, .7, .6, .56, .61, .8, .88, .99, .94, .9, .73, .62, .78, .9, .86, .74, .55, .6, .67, .74, .82, .88, .75, .6, .54, .64, .84, .97];
halfHour[53] = 1;
