// What the finder looks through: the sheets, places on them, features, shortcuts, answers and files. Loaded when it is first opened.
import { faq } from './faq';
import { groups } from './features';
import { keyGroups, macKey } from './keys';
import { builds, sheets, site } from './site';

export type Entry = { group: string; t: string; note?: string; href?: string; act?: string; more?: string };
const places: [string, string, string, string?][] = [ // on which sheet, what, its anchor, other words for it
  ['/how-it-works/', 'A swarm to play with', 'swarm', 'simulation seed peers rarest'], ['/how-it-works/', 'How long the seed is needed', 'hundred', 'availability'], ['/how-it-works/', 'What BoltTorrent does with a torrent', 'steps', 'magnet dht check hash'], ['/how-it-works/', 'The words of torrents, explained', 'words', 'glossary dictionary ratio tracker'],
  ['/vpn/', 'What happens when the VPN drops', 'second', 'kill switch leak'], ['/vpn/', 'What is kept to the adapter, and what is not', 'kept', 'leak dns'], ['/vpn/', 'Set up seeding through a VPN', 'set-up', 'wireguard openvpn'],
  ['/from-qbittorrent/', 'Move from qBittorrent, step by step', 'how', 'import migrate switch'], ['/from-qbittorrent/', 'Connect Sonarr, Radarr or a phone', 'tools', 'web ui api prowlarr vuetorrent'], ['/from-qbittorrent/', 'A qBittorrent on a server', 'remote', 'nas seedbox'],
  ['/keyboard/', 'The shortcut drill', 'board', 'game practice'], ['/features/', 'What BoltTorrent does not have', 'out', 'missing linux'],
  ['/awards/', 'Which awards would you hold?', 'yours', 'trophies achievements numbers'], ['/awards/', 'How awards are counted', 'counting', 'trophies achievements'],
  ['/help/', 'Follow the line to the cure', 'ask', 'slow does not download problem trouble'], ['/help/', 'Everything it talks to', 'talks', 'privacy telemetry connections calls home'], ['/help/', 'Where your list and settings are', 'folder', 'backup data appdata'], ['/help/', 'How to report a problem well', 'report', 'bug log issue'],
  ['/brand/', 'Logo files', 'files', 'svg png icon press'], ['/brand/', 'The colours', 'colours', 'hex lemon palette'], ['/download/', 'The first start', 'start', 'smartscreen gatekeeper warning'], ['/download/', 'Where it is installed', 'where', 'uninstall remove folder'], ['/download/', 'Build it yourself', 'build', 'source cargo rust'],
];
const plain = (html: string) => html.replace(/<[^>]+>/g, ' ').replace(/&amp;/g, '&');
export const entries = (mac: boolean): Entry[] => [
  ...sheets.map((s) => ({ group: 'Sheets', t: s.t, note: s.d, href: s.href })),
  ...places.map(([page, t, id, more]) => ({ group: 'Places', t, note: sheets.find((x) => x.href === page)!.t, href: `${page}#${id}`, more })),
  { group: 'Do', t: 'Print this sheet in negative', note: 'N', act: 'night', more: 'dark light theme night mode' },
  { group: 'Do', t: 'Pick up the marker', note: 'M', act: 'pen', more: 'highlight mark' },
  { group: 'Do', t: 'Show what I have marked', act: 'marks', more: 'highlight notes' },
  ...Object.values(builds).map((b) => ({ group: 'Files', t: `${b.label}, ${b.kind}`, note: b.mb, href: b.href, more: `download ${b.name}` })),
  { group: 'Files', t: 'Checksums', note: 'SHA-256', href: '/download/#check' },
  { group: 'Files', t: 'Source code', note: 'GitHub', href: site.repo },
  ...faq.flatMap((c) => c.list.map((q) => ({ group: 'Answers', t: q.q, href: `/help/#${q.id}`, more: plain(q.a) }))),
  ...groups.flatMap((g) => g.items.map((i) => ({ group: 'Features', t: i, href: `/features/#${g.id}`, more: g.t }))),
  ...keyGroups.flatMap((g) => g.keys).map((k, i) => ({ group: 'Shortcuts of the program', t: k.d, note: mac ? macKey(k.k) : k.k, href: `/keyboard/#k${i}` })),
];
