// "What to fix" by itself, as somebody has it who seeds nothing through a VPN (views/fixes/): the red number of the title bar, the list that hangs from it, and under every trouble, until it is mended unseen,
// what the program says when that is done: one line for each button.
import { cx, each, ic, when } from '../kit';

interface Act { icon: string; label: string; tone?: 'main' | 'quiet'; done: string }
interface Trouble { icon: string; red?: boolean; t: string; s: string; when: string; acts: Act[] }
const troubles: Trouble[] = [
  { icon: 'hard-drive', red: true, t: 'Kdenlive — editing lessons: no room on disk D:', s: '5.8 GB more needed, 307 MB free', when: '11:05', acts: [
    { icon: 'hard-drive', label: 'Free up space…', tone: 'main', done: '111 GB free on D:' }, { icon: 'folder-input', label: 'Move to another disk…', done: 'Moved to E:\\Downloads' }] },
  { icon: 'triangle-alert', red: true, t: 'Sintel 4K: the files are missing', s: 'The files are not in D:\\Downloads\\Sintel 4K. Put them back and check again, choose the folder they are in, or download them again', when: '10:58', acts: [
    { icon: 'folder-search', label: 'Use existing folder…', done: 'All 9 files are checked by their hashes' }, { icon: 'file-check', label: 'Check again', done: 'All 9 files are checked by their hashes' }] },
  { icon: 'server-off', t: 'bt3.example.org: no answer from the tracker', s: 'On 4 torrents. The other trackers of these torrents answer', when: 'since 06:58', acts: [
    { icon: 'trash', label: 'Remove from all 4', done: 'bt3.example.org removed from 4 torrents' }, { icon: 'refresh-cw', label: 'Ask again', tone: 'quiet', done: 'bt3.example.org replied just now' }] },
];
const line = (x: Trouble) => `<div class="wf-fix"><i ${cx(x.red && 'wf-red')}>${ic(x.icon)}</i><div><div class="wf-words"><span><b>${x.t}</b><span>${x.s}</span></span><small>${x.when}</small></div>
<div class="wf-acts">${each(x.acts, ({ icon, label, tone }) => `<button type="button" ${cx(tone && `wf-${tone}`)}${when(tone === 'main' || icon === 'folder-search', ' data-main')}>${ic(icon)}${label}</button>`)}</div></div>${each(x.acts, ({ done }) => `<b class="wr-done">${done}</b>`)}</div>`;
export const wrong = () => `<div class="wr-hang"><span class="a-wrong wr-number">${ic('triangle-alert', 12, true)}<span>${troubles.length}</span></span>
<div class="wf-panel wf-few wr-list"><div class="wf-head"><b>What to fix</b><span>${troubles.length}</span>${when(true, ic('close', 12))}</div>${each(troubles, line)}</div></div>`;
