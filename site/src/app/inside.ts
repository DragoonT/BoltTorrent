// The window that the visitor of the first page stands in: Tablo of 2.9 with the download of the site in its title and the troubles of the page in its status line.
import { each, ic, statusBar, titleBar, when } from './kit';
import { torrents } from './demo';
import { details, hero, listHead } from './tablo';
import { row, table } from './rows';

/** The signs of what can hold a download back (why.rs, icon) */
export const whySigns = { quiet: 'gauge', disk: 'hard-drive', port: 'router', low: 'hard-drive', vpn: 'shield-x' } as const;
/** "Why is it slow?" as a plate on top of the details (views/details/why_plate.rs) */
export const plate = (icon: string, says: string, act = '') => `<div class="a-why">${ic(icon)}<span>${says}${when(act, `<button type="button" class="a-dbtn sm">${act}</button>`)}</span></div>`;
/** One more line for the list, of an episode that has just been found */
export const episodeRow = (id: string, name: string, size: string) => row({ ...torrents[6], id, name, size, state: 'down', part: 0, have: '0 B', left: '2 min', down: 11200, up: 0, ratio: 0, given: 0, sent: '0 B' });
export const insideWindow = (get: string, nav: string) => `${titleBar().replace('<span class="a-caption">', `${get}<span class="a-caption">`)}<div class="a-body"><div class="a-main">${hero()}${listHead()}${table(each(torrents, (t) => row(t, t.id === 'arch')))}</div>${details(torrents[0])}</div>${statusBar().replace('<span class="a-space"></span>', `<span class="a-space"></span>${nav}<span class="a-space"></span>`)}`;
