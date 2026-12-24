// What a second does to the torrents of a window that lives: the speeds waver, bytes come in and go out, and everything the program works out of them goes along
// (format.rs has the same rules for sizes and times). One that is complete seeds.
import { torrents, type Torrent } from './demo';

const born = (t: Torrent) => torrents.find((x) => x.id === t.id)!;
export const mb = (s: string) => parseFloat(s) * ({ B: 1 / 1048576, KB: 1 / 1024, GB: 1024 }[s.split(' ')[1]] ?? 1);
export const size = (v: number) => { const [n, u] = v >= 999.5 ? [v / 1024, 'GB'] : v >= 1 ? [v, 'MB'] : v > 0 ? [v * 1024, 'KB'] : [0, 'B']; return `${v > 0 ? n.toFixed(n < 100 ? 1 : 0) : 0} ${u}`; };
export const duration = (s: number) => { const m = Math.floor(s / 60), h = Math.floor(m / 60); return s < 60 ? `${Math.max(1, Math.floor(s))} s` : m < 60 ? `${m} min` : m % 60 ? `${h} h ${m % 60} min` : `${h} h`; };
/** What it has and what it gave in megabytes, and the speeds it wavers around */
export interface Own { got: number; gave: number; pace: [down: number, up: number]; since: number }
const own = (t: Torrent & Partial<Own>): Own => ({ got: t.got ?? t.part * mb(t.size), gave: t.gave ?? mb(t.sent), pace: t.pace ?? [t.down, t.up], since: t.since ?? 0 });

/** Says everything about a torrent that follows from what it has */
function tell(t: Torrent & Own): Torrent & Own {
  const all = mb(t.size), was = born(t), part = Math.min(1, t.got / all), whole = part === 1, left = whole ? '—' : t.pace[0] ? duration((all - t.got) / (t.pace[0] / 1000)) : '∞', peers = `${t.peers} peer${t.peers === 1 ? '' : 's'}`;
  return { ...t, part, pct: whole ? '100%' : `${(part * 100).toFixed(1)}%`, have: whole ? t.size : size(t.got), left, sent: size(t.gave), ratio: t.gave / all, given: t.gave / all / 2, done: whole ? t.pieces : Math.min(t.pieces, was.done + Math.floor((t.got - was.part * all) / 4)),
    line: whole ? `downloaded · sent ${size(t.gave)} of ${size(2 * all)} · ${peers}` : `${size(t.got)} of ${t.size} · ${left} left · ${peers}` };
}
/** One second for one torrent. n: which second it is */
export function pass(t: Torrent & Partial<Own>, n: number): Torrent {
  if (t.state !== 'down' && t.state !== 'up') return t;
  const o = own(t), k = t.id.charCodeAt(0) + t.id.length * 7, waver = .055 * Math.sin(n * .83 + k) + .04 * Math.sin(n * 2.1 + k * 1.7), all = mb(t.size);
  const down = o.pace[0] && Math.round(o.pace[0] * (1 + waver) / 100) * 100, up = o.pace[1] && (o.pace[1] < 100 ? +(o.pace[1] * (1 - waver)).toFixed(1) : Math.round(o.pace[1] * (1 - waver))), got = Math.min(all, o.got + down / 1000), gave = o.gave + up / 1000, since = o.since + 1;
  if (t.state === 'down' && got >= all) return tell({ ...t, state: 'up', got, gave, pace: [0, 240], down: 0, up: 240, peers: 3, seeding: '1 min', since: 0, swarm: [t.swarm[0] + 1, t.swarm[1] - 1], past: [[1], '14 MB in 1 min, 240 KB/s on average'] });
  // a new column of its chart after each minute
  const past = t.state === 'down' && since % 60 === 0 && t.past ? ((c, m) => [[...c, down / o.pace[0]].slice(-30), `${size(got)} in ${m} min, ${(got / m / 60 < 1 ? `${Math.round(got / m * 1000 / 60)} KB/s` : `${(got / m / 60).toFixed(1)} MB/s`)} on average`] as NonNullable<Torrent['past']>)(t.past[0], t.past[0].length + 1) : t.past;
  return tell({ ...t, ...o, got, gave, down, up, since, past });
}
/** It goes on from where it stood, not from where the demo began */
export const keep = (t: Torrent & Partial<Own>, next: Torrent): Torrent => { if (t.got === undefined) return next; const { got, gave } = own(t); return tell({ ...next, got, gave, pace: [next.down, next.up], since: 0, past: t.past }); };
