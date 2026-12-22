// The dialogs a torrent comes in through (views/dialogs/create.rs, gate.rs): Create .torrent and Before you start,
// the second one also as it is while seeding through a VPN is switched on.
import { btn, check, cx, dialog, each, field, ic, over, tick, titleBar, when } from '../kit';
import { torrents } from '../demo';
import { details, frame, list, tablo } from '../tablo';

/** A label over a control */
const under = (label: string, control: string) => `<div class="gt-f"><span>${label}</span>${control}</div>`;
const hint = (t: string) => `<div class="gt-hint">${t}</div>`;
/** The line that opens the rare fields, and what they are set to */
const more = (said: string) => `<div class="gt-more">${ic('chevron-right', 12)}<b>More options</b><span>${said}</span></div>`;
/** The box of a folder: its name, a small line, buttons on the right */
const folder = (line: string, small: string, right: string) => `<div class="gt-folder">${ic('folder', 20)}<span><b>${line}</b>${when(small, `<small>${small}</small>`)}</span>${right}</div>`;

export const create = () => over(tablo(), dialog({
  t: 'Create .torrent', sub: 'From your own file or folder, for example for a new release on a tracker.', w: 620, cls: 'gt create',
  body: under('What to seed', folder('Nothing chosen', '', btn('Folder…', { small: true }) + btn('File…', { small: true })))
    + under('Name', field('', { ph: 'same as the folder' }))
    + under('Trackers, one per line; an empty line starts the next tier', field('', { ph: 'https://tracker.example.org/announce', mono: true, tall: 63.6 }))
    + hint("For a private tracker, use the announce URL from its rules. After posting, still download the .torrent from your post's page: it holds your personal key.")
    + `<div class="gt-checks">${check(false, 'Private torrent: no DHT or peer exchange, tracker only')}${check(true, 'Seed it right away from where the files are')}</div>`
    + more('v1 · automatic piece size'),
  foot: btn('Cancel') + btn('Create .torrent', { icon: 'file-plus', kind: 'main', big: true }),
}));

const files: [string, string, string?][] = [['01 — part 1.iso', '982 MB'], ['02 — part 2.iso', '607 MB'], ['03 — part 3.iso', '824 MB'], ['04 — part 4.iso', '968 MB'], ['05 — part 5.iso', '1.0 GB'], ['06 — part 6.iso', '760 MB'], ['07 — part 7.iso', '723 MB'], ['08 — part 8.iso', '1.4 GB'], ['readme.txt', '2.3 KB', 'excluded by name']];
const step = (n: string, t: string, aside = '') => `<div class="gt-step">${when(n, `<i>${n}</i>`)}<b>${t}</b>${aside}</div>`;
const pencil = `<i class="gt-pen">${ic('pencil', 12)}</i>`;
/** What is coming, where it goes and which of its files */
const what = (n = '') => step(n, 'Files', '<span>9 files, 7.1 GB</span><span class="gt-chip">v1 + v2</span>')
  + folder('D:\\Downloads', '412 GB free — enough', check(true, 'Remember folder') + btn('Change…', { small: true }))
  + `<div class="gt-root">${under('Folder name', field('Fedora-Workstation-Live-43'))}${hint('Files go to D:\\Downloads\\Fedora-Workstation-Live-43')}</div>`
  + `<div class="gt-mask">${ic('funnel')}${field('', { ph: 'mask: *.mkv, episode 0?, or /regex/', h: 28 })}${btn('Select', { small: true, kind: 'dim' })}${btn('All', { small: true, kind: 'ghost' })}${btn('None', { small: true, kind: 'ghost' })}</div>`
  + `<div class="gt-files"><div class="top"><i>${ic('chevron-down', 12)}</i><span class="a-check">${tick(false, true)}<span>${ic('folder-open')}Fedora-Workstation-Live-43${pencil}</span></span><small>7.1 GB</small></div>${each(files, ([name, size, out]) => `<div><span class="a-check">${tick(!out)}<span ${cx(out && 'out')}>${name}${pencil}</span></span>${when(out, `<em>${out}</em>`)}<small>${size}</small></div>`)}</div>`
  + more('start now · no category · seed to 2.0×');

const way = (on: boolean, icon: string, t: string, s: string) => `<div ${cx(on && 'on')}><span class="ring"><i>${ic(icon, 16, on)}</i>${when(on, ic('circle-check', 16, true))}</span><b>${t}</b><span>${s}</span></div>`;
/** With a VPN to seed through there is something to choose first */
const ways = step('1', 'What to do')
  + `<div class="gt-ways">${way(true, 'inbox', 'Download', "you don't have the files yet — download them, then seed up to the ratio limit")}${way(false, 'radio-tower', 'Seed your own files through the VPN', "Air: only what's already on disk; nothing is written")}</div>`
  + step('2', 'Network')
  + `<div class="gt-net">${ic('globe')}<span>Regular internet connection, not the VPN · keeps working when the adapter is gone</span></div>`;

const before = (under: string, body: string, bar = '') => over(under, dialog({
  t: 'Before you start', sub: 'Fedora-Workstation-Live-43', w: 640, cls: 'gt', body: body + bar,
  foot: `<span class="sum">Will download 8 files, 7.1 GB</span>${btn('Cancel')}${btn('Download', { icon: 'inbox', kind: 'main', big: true })}`,
}));
export const gate = () => before(tablo(), what());
export const gatevpn = () => before(frame(list(), details(torrents[0]), titleBar({ count: 10, net: 'Regular network', wrong: 1 })), ways + what('3'), '<i class="a-thumb" style="top:0;height:422px"></i>');
