// The command palette over Tablo (views/palette.rs): one line to type in, everything the program can do under it.
import { cx, each, ic, over } from '../kit';
import { tablo } from '../tablo';

const actions: [icon: string, words: string, keys?: string][] = [
  ['arrow-up-down', 'Switch to Torrents', 'Ctrl+1'], ['chart-column', 'Open Stats', 'Ctrl+2'], ['chart-column', 'Statistics: only what was sent'], ['chart-column', 'Statistics: only what was received'],
  ['chart-column', 'Statistics: sent and received'], ['trophy', 'Open awards'], ['plus', 'Add torrent or magnet link…', 'Ctrl+O'], ['file-plus', 'Create .torrent from folder…', 'Ctrl+Shift+N'],
];
export const palette = () => over(tablo(), `<div class="pa-box"><div class="pa-ask">${ic('search')}<span>Type a command, setting, or torrent…</span><kbd>Esc</kbd></div>
<div class="pa-list"><span class="pa-group">ACTIONS</span>${each(actions, ([icon, words, keys], i) => `<div ${cx('pa-item', !i && 'pa-at')}><i>${ic(icon, 16, !i)}</i><span>${words}</span>${keys ? `<kbd>${keys}</kbd>` : ''}</div>`)}<i class="pa-thumb"></i></div>
<div class="pa-end"><span>↑↓ Navigate · <svg viewBox="0 0 10 8" aria-hidden="true"><path d="M9.5.5v4H.8M3.6 1.6L.8 4.5l2.8 2.9"/></svg> Run · Esc Close</span><span>50 results</span></div></div>`, 'pa-over');
