// What the finder looks through: the sheets, places on them, features, shortcuts, answers and files. Loaded when it is first opened.
import { faq } from './faq';
import { groups } from './features';
import { keyGroups, macKey } from './keys';
import { builds, sheets, site } from './site';

export type Entry = { group: string; t: string; note?: string; href?: string; act?: string; more?: string };
const plain = (html: string) => html.replace(/<[^>]+>/g, ' ').replace(/&amp;/g, '&');
export const entries = (mac: boolean): Entry[] => [
  ...sheets.map((s) => ({ group: 'Sheets', t: s.t, note: s.d, href: s.href })),
  { group: 'Do', t: 'Print this sheet in negative', note: 'N', act: 'night', more: 'dark light theme night mode' },
  { group: 'Do', t: 'Pick up the marker', note: 'M', act: 'pen', more: 'highlight mark' },
  { group: 'Do', t: 'Show what I have marked', act: 'marks', more: 'highlight notes' },
  ...Object.values(builds).map((b) => ({ group: 'Files', t: `${b.label}, ${b.kind}`, note: b.mb, href: b.href, more: `download ${b.name}` })),
  { group: 'Files', t: 'Checksums', note: 'SHA-256', href: '/download/#check' },
  { group: 'Files', t: 'Source code', note: 'GitHub', href: site.repo },
  ...faq.flatMap((c) => c.list.map((q) => ({ group: 'Answers', t: q.q, href: `/help/#${q.id}`, more: plain(q.a) }))),
  ...groups.flatMap((g) => g.items.map((i) => ({ group: 'Features', t: i, href: `/features/#${g.id}`, more: g.t }))),
  ...keyGroups.flatMap((g) => g.keys.map((k) => ({ group: 'Shortcuts of the program', t: k.d, note: mac ? macKey(k.k) : k.k, href: '/keyboard/' }))),
];
