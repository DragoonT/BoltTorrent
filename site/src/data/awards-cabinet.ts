// How the cabinet of /awards/ is filled, and the rulers its trophies stand on in "Put in your numbers".
// Every rule here is the award's own condition (bolttorrent_services::achievements); 1 TB is 1024 GB there too.
import { awards, SECRET, type Award } from './awards';

/** The names of the groups in the program's window. */
export const groupName: Record<string, string> = { Intake: 'Downloads', Master: 'Mastery' };
export const nameOf = (g: string) => groupName[g] ?? g;
export const awardOf = new Map(awards.map((a) => [a.id, a]));
const of = (g: string) => awards.filter((a) => a.group === g);

/** A part of a shelf: `span` places of the ten, `on` how many stand on them. */
export type Bay = { t: string; span: number; on: number; list: (Award | null)[]; more?: boolean };
const bay = (t: string, list: (Award | null)[], span = list.length, more = false): Bay => ({ t, span, on: list.length, list, more });
const covered = (n: number) => Array<null>(n).fill(null);
export const bays: Bay[] = [
  bay('Sharing', of('Sharing').slice(0, 10)),
  bay('Sharing', of('Sharing').slice(10), 4, true), bay('Network', of('Network')),
  bay('Downloads', of('Downloads')), bay('Rarity', of('Rarity')),
  bay('Constancy', of('Constancy')), bay('Night', of('Night')),
  bay('Mastery', of('Mastery')), bay('Secret', covered(5)),
  bay('Secret', covered(SECRET - 5), 10, true),
];

export type Kind = 'n' | 'x' | 'gb' | 'day' | 'night' | 'year';
/** A ruler: trophies stand at [award, value]. a and b are the values at the two ends of its middle part. */
export type Ruler = { id: string; t: string; kind: Kind; a: number; b: number; even?: boolean; at: [string, number][]; start: number; max: number };
const TB = 1024;
export const rulers: Ruler[] = [
  { id: 'copies', t: 'Copies given away, all torrents together', kind: 'n', a: 10, b: 10000, at: [['copies_10', 10], ['copies_100', 100], ['copies_1000', 1000], ['copies_10000', 10000]], start: 34, max: 15000 },
  { id: 'ratio', t: 'Best ratio of one torrent', kind: 'x', a: 1, b: 100, at: [['first_copy', 1], ['ratio_2', 2], ['ratio_5', 5], ['ratio_10', 10], ['ratio_50', 50], ['ratio_100', 100]], start: 6, max: 150 },
  { id: 'up', t: 'Uploaded in all', kind: 'gb', a: 100, b: 100 * TB, at: [['up_100g', 100], ['up_1t', TB], ['up_10t', 10 * TB], ['up_100t', 100 * TB]], start: 420, max: 200 * TB },
  { id: 'downloads', t: 'Torrents downloaded to the end', kind: 'n', a: 1, b: 1000, at: [['first_download', 1], ['downloads_10', 10], ['downloads_100', 100], ['downloads_1000', 1000]], start: 61, max: 1600 },
  { id: 'down', t: 'Downloaded in all', kind: 'gb', a: 20, b: 10 * TB, at: [['down_100g', 100], ['down_1t', TB], ['down_10t', 10 * TB]], start: 380, max: 16 * TB },
  { id: 'crowd', t: 'Most peers connected at once', kind: 'n', a: 5, b: 200, at: [['crowd_25', 25], ['crowd_100', 100]], start: 48, max: 280 },
  { id: 'streak', t: 'Longest run of days with upload', kind: 'day', a: 2, b: 365, at: [['streak_7', 7], ['streak_30', 30], ['streak_100', 100], ['streak_365', 365]], start: 19, max: 550 },
  { id: 'nights', t: 'Nights with upload between 1 and 5 a.m.', kind: 'night', a: 1, b: 200, at: [['night_shift', 1], ['night_owl', 30], ['night_100', 100]], start: 12, max: 320 },
  { id: 'years', t: 'Since the first day in the history', kind: 'year', a: 0, b: 3, even: true, at: [['veteran', 1], ['veteran_2', 2], ['veteran_3', 3]], start: 0.5, max: 3.2 },
];
/** Things that are done or not done: a tick is enough. */
export const deeds: [string, string][] = [
  ['feeds', 'I follow an RSS feed with a rule'], ['seeker', 'I search through an indexer'], ['author', 'I have made a .torrent of my own'],
  ['timetable', 'I keep a speed schedule'], ['order', 'I use categories or tags'],
];
/** What no number here can tell. */
export const apart = ['rescuer', 'rescuer_10', 'last_seed', 'first_incoming', 'air_day', 'air_week', 'air_month'];
export const JUDGED = rulers.reduce((n, r) => n + r.at.length, 0) + deeds.length;

/** Where a value stands on its ruler, 0 to 1: nothing is at the left end, the first mark at 8%, the last at 92%. */
export const placeOf = (r: Ruler, v: number) => {
  const k = r.even ? (v - r.a) / (r.b - r.a) : Math.log(Math.max(v, 1e-9) / r.a) / Math.log(r.b / r.a);
  return v <= 0 ? 0 : v < r.a ? 0.08 * (v / r.a) : Math.min(1, 0.08 + 0.84 * k);
};
export const valueAt = (r: Ruler, x: number) => {
  if (x <= 0) return 0;
  if (x < 0.08) return (x / 0.08) * r.a;
  const k = (x - 0.08) / 0.84;
  return Math.min(r.max, r.even ? r.a + k * (r.b - r.a) : r.a * (r.b / r.a) ** k);
};
/** Two honest digits are enough. */
export const round = (r: Ruler, v: number) => {
  if (r.kind === 'year') return Math.round(v * 10) / 10;
  if (r.kind === 'x') return v < 10 ? Math.round(v * 10) / 10 : Math.round(v);
  if (v < 10) return Math.round(v);
  const p = 10 ** (Math.floor(Math.log10(v)) - 1), tb = r.kind === 'gb' && v >= TB;
  return tb ? Math.round((v / TB) * 10) / 10 * TB : Math.round(v / p) * p;
};
const num = (n: number) => n.toLocaleString('en-US', { maximumFractionDigits: 1 });
const many = (n: number, one: string) => `${num(n)} ${one}${n === 1 ? '' : 's'}`;
export const words = (r: Ruler, v: number) =>
  r.kind === 'gb' ? (v >= TB ? `${num(v / TB)} TB` : `${num(v)} GB`) : r.kind === 'n' || r.kind === 'x' ? num(v) : many(v, r.kind);
/** What stands next on a ruler: said in words where the names do not fit. */
export const ahead = (r: Ruler, v: number) => { const n = r.at.find(([, x]) => v < x * 0.9995); return n ? `Next: ${awardOf.get(n[0])!.name}` : 'All of these are yours'; };
/** Reads what was typed: "1.5 tb", "800", "2,400". */
export const parse = (r: Ruler, t: string): number | null => {
  const m = /(\d[\d,\s]*(?:\.\d+)?|\.\d+)\s*([a-z]*)/i.exec(t.trim());
  if (!m) return null;
  let v = parseFloat(m[1].replace(/[,\s]/g, ''));
  const u = m[2].toLowerCase();
  if (r.kind === 'gb') v *= /^p/.test(u) ? TB * TB : /^t/.test(u) ? TB : /^m/.test(u) ? 1 / TB : 1;
  if (r.kind === 'year') v = /^d/.test(u) ? v / 365 : /^m/.test(u) ? v / 12 : v;
  if (r.kind === 'n' && /^k/.test(u)) v *= 1000;
  return Number.isFinite(v) ? Math.min(v, r.max) : null;
};
/** Ticks printed on the ruler between its ends. */
export const ticks = (r: Ruler): { x: number; long: boolean }[] => {
  if (r.even) return Array.from({ length: 31 }, (_, i) => ({ x: placeOf(r, i / 10 || 1e-9), long: i % 10 === 0 }));
  const out: { x: number; long: boolean }[] = [];
  for (let d = 10 ** Math.floor(Math.log10(r.a)); d <= r.max; d *= 10) for (let n = 1; n < 10; n++) {
    const v = n * d * (r.kind === 'gb' && d * n >= 1000 ? TB / 1000 : 1);
    if (v >= r.a * 0.999 && v <= r.max && placeOf(r, v) < 0.995) out.push({ x: placeOf(r, v), long: n === 1 });
  }
  return out;
};
/** The refusals of the cloth. They speak of the cloth only. */
export const refusals = [
  'The cloth stays on.', 'No.', 'It is sewn to the base.', 'That corner is sewn on as well.', 'Looking is free. Lifting is not offered.', 'Pull harder. It changes nothing.',
  'The rope is new. The answer is the old one.', 'Please put the corner back.', 'We could tell you. We will not.', 'A question mark is an answer too.', 'It is not in the source of this page either.',
  'The sign is for you.', 'The other 18 say the same.', 'You found the cloth. That part is done.', 'It has only just been ironed.', 'Purple suits it. That is all we have to say.',
  'This page has nothing under it but paper.', 'The rest of it is in the client.', 'Nineteen tries, one for each. Nineteen times no.',
  'Still no.', 'The cloth has started to count you.', 'You may sit down between two tries.', 'There is no key for this. We looked in the sheet with the keys.', 'No, thank you.',
];
export const ROPE = 6, SIGN = 11, ALL = 19;
