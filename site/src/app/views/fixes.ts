// "What to fix" (views/fixes.rs): everything that went wrong, each with the button that mends it, under the red number in the title bar.
import { columns, cx, each, ic, meter, tag, titleBar, when } from '../kit';
import { halfHour, torrents } from '../demo';
import { demo, details, frame, hero, listHead } from '../tablo';

/** The shared parts say what the usual list has; here some of their words are others. A word that is gone stops the build. */
const say = (html: string, words: [string, string][]) => words.reduce((h, [a, b]) => { if (!h.includes(a)) throw new Error(`fixes.ts: "${a}" is not there any more`); return h.replace(a, b); }, html);

interface Line { icon: string; solid?: boolean; name: string; cat?: string; own?: boolean; text: string; bad?: boolean; quiet?: boolean; on?: boolean; v: string; copies?: [part: number, goal: string, ratio: string] }
const lines: Line[] = [
  { icon: 'triangle-alert', solid: true, bad: true, name: 'Kdenlive — editing lessons', cat: 'Video', text: 'error writing to "lesson-02.mkv": There is not enough space on the disk. (os error 112)', v: '—' },
  { icon: 'triangle-alert', solid: true, bad: true, name: 'Shareware games', text: 'the files do not match the torrent: 2.0 GB of 2.4 GB verified', v: '—' },
  { icon: 'circle-arrow-down', solid: true, on: true, name: 'Arch Linux 2026.12.01', cat: 'Linux', text: '861 MB of 1.3 GB · 1 min left · 22 peers', v: '↓ 4.5 MB/s' },
  { icon: 'circle-arrow-down', solid: true, name: 'OpenStreetMap — Europe extract', text: '883 MB of 3.9 GB · 25 min left · 9 peers', v: '↓ 2.0 MB/s' },
  { icon: 'clock', quiet: true, name: 'Fedora Workstation 43 Live', cat: 'Linux', text: 'queued, 1st in line · 2.4 GB', v: '—' },
  { icon: 'circle-pause', quiet: true, name: 'Freesound — nature sounds', text: '378 MB of 922 MB', v: 'paused' },
  { icon: 'scan-search', solid: true, name: 'Live recordings, 2025', cat: 'private', own: true, text: 'checking files · 42%', v: '—' },
  { icon: 'circle-arrow-up', solid: true, name: 'Blender Open Movies 4K', text: '230 GB sent · 5 peers · tracker.opentrackr.org', v: '↑ 1.8 MB/s', copies: [1, '4×', '3.6×'] },
  { icon: 'circle-arrow-up', solid: true, name: 'MIT 18.01 Calculus lectures, 2024', cat: 'private', own: true, text: '32.8 GB sent · 3 peers · bt.example.org', v: '↑ 1.0 MB/s', copies: [.7, '2×', '1.4×'] },
  { icon: 'circle-arrow-up', solid: true, name: 'Photo archive 2019–2023 (RAW)', cat: 'private', own: true, text: '69.2 GB sent · 2 peers', v: '↑ 698 KB/s', copies: [.38, '1×', '0.4×'] },
];
const row = (l: Line) => `<div ${cx('a-row', l.on && 'on', l.quiet && 'is-queued', l.bad && 'wf-bad')}><span class="a-st">${ic(l.icon, 16, l.solid)}</span><span class="n"><span class="nm"><b>${l.name}</b>${when(l.cat, tag(l.cat ?? '', l.own))}</span><span class="l">${l.text}</span></span>${l.copies ? `<span class="copies">${ic('shoot')}${meter(l.copies[0], 5)}<small>${l.copies[1]}</small></span><span class="p">${l.copies[2]}</span>` : ''}<span ${cx('v', l.v.length < 7 && 'off')}>${l.v}</span></div>`;

interface Fix { icon: string; red?: boolean; t: string; s: string; when: string; acts: [icon: string, label: string, tone?: 'main' | 'quiet'][] }
const groups: [string, Fix[]][] = [
  ['Air · VPN seeding', [
    { icon: 'triangle-alert', red: true, t: 'Shareware games: the files do not match', s: '2.0 GB of 2.4 GB verified. Choose the folder with the\ncomplete original files', when: '09:55', acts: [['folder-search', 'Use existing folder…', 'main'], ['file-check', 'Check again']] },
    { icon: 'router', t: 'Nobody connects to Air', s: '47 min without an incoming connection. Port 51413\nwas busy, and Air listens on 50122. If the VPN\nforwards 51413, go back to it', when: 'since 09:26', acts: [['rotate-ccw', 'Go back to port 51413', 'main']] },
    { icon: 'server-off', t: "bt3.example.org: the tracker's address was\nnot found", s: 'On 4 torrents. The other trackers of these torrents\nanswer', when: 'since 05:55', acts: [['trash', 'Remove from all 4'], ['refresh-cw', 'Ask again', 'quiet']] },
    { icon: 'server-off', t: 'bt2.example.org: the tracker did not answer\nin time', s: 'On 2 torrents. The other trackers of these torrents\nanswer', when: 'since 09:38', acts: [['trash', 'Remove from all 2'], ['refresh-cw', 'Ask again', 'quiet']] },
  ]],
  ['Regular network', [
    { icon: 'hard-drive', red: true, t: 'Kdenlive — editing lessons: no room on disk D:', s: '5.8 GB more needed, 307 MB free', when: '10:02', acts: [['folder-input', 'Move to another disk…', 'main'], ['folder-open', 'Open folder']] },
  ]],
];
const fix = (x: Fix) => `<div class="wf-fix"><i ${cx(x.red && 'wf-red')}>${ic(x.icon)}</i><div><div class="wf-words"><span><b>${x.t}</b><span>${x.s}</span></span><span class="wf-side"><small>${x.when}</small><span>${ic('eye-off')}Hide</span></span></div>
<div class="wf-acts">${each(x.acts, ([icon, label, tone]) => `<span ${cx(tone && `wf-${tone}`)}>${ic(icon)}${label}</span>`)}</div></div></div>`;
const panel = `<div class="wf-panel"><div class="wf-head"><b>What to fix</b><span>5</span>${ic('close', 12)}</div>${each(groups, ([t, of]) => `<div class="wf-caps">${t.toUpperCase()} <span>${of.length}</span></div>${each(of, fix)}`)}</div>`;

const top = () => say(hero({ ...demo, down: '6.5', up: '5.2', peers: 51 }, { v: [...halfHour.slice(1, 53), .97, 1], w: 344, marks: [283, 317] }), [
  ['peak 8.5', 'peak 7.1'],
  ['</span><span class="chart">', `<span class="a-space"></span><span class="wf-nets"><i>${ic('inbox', 16, true)}</i><i>${ic('radio-tower')}</i></span></span><span class="chart"><i class="wf-x">${ic('close', 12)}</i>`],
]);
const list = () => `${top()}${say(listHead(), [['All <small>8<', 'All <small>16<'], ['Active <small>3<', 'Active <small>9<']])}<div class="a-list wf-list">${each(lines, row)}<i class="a-scroll" style="top:2px;height:296px"></i></div>`;
/** The window was opened a minute ago: one column in the half an hour */
const side = () => say(details({ ...torrents[0], have: '861 MB', down: 4500 }), [['Coming in at 4.5 MB/s now', '4.5 MB in 1 min, since the window opened']]).replace(/<span class="pace">.*?<\/svg>/s, `<span class="pace wf-empty">${columns([...Array<number>(29).fill(0), 1], 350.4, 84, { gap: 2 })}`);
export const fixes = () => `${say(frame(list(), side(), titleBar({ count: 9, wrong: 5, net: 'Regular network' })), [['>7.5 MB/s<', '>6.5 MB/s<'], ['>1.3 MB/s<', '>5.2 MB/s<'], ['>42<', '>51<'], ['412 GB free', '307 MB free']])}${panel}`;
