// A series that comes by itself (rss/more_like.rs, rules.rs, items.rs): the page "Download new episodes" with what it has filled in, and what that one press left behind, a rule with its switch and everything it has
// brought since, the newest first. The page lies over the rest and is seen only in the scene of the first page (scripts/home/scenes/episodes.ts).
import { btn, cx, each, field, ic, select, toggle } from '../kit';

/** What has come: the episode, its day and its size. The first of them is the one that was pressed */
export const came: readonly [episode: string, day: string, size: string][] = [['S02E06', '4 Sep', '1.6 GB'], ['S02E07', '11 Sep', '1.5 GB'], ['S02E08', '18 Sep', '1.6 GB'], ['S02E09', '25 Sep', '1.7 GB'], ['S02E10', '2 Oct', '1.9 GB'], ['S03E01', '8 Jan', '1.8 GB']];
export const SERIES = 'Paper Boats';
const words = (sign: string, episode: string, line: string) => `<i>${sign}</i><span><b>${SERIES} ${episode} 1080p</b><small>${line}</small></span>`;
/** One episode: as it is in the list, and over that the same in the accent, which is all there is of it while it is new */
export const episode = ([name, day, size]: (typeof came)[number], newest = false) => `<div ${cx('ser-one', newest && 'ser-new')}><span class="ser-in">${words(ic('circle-check', 24, true), name, `${day} · ${size}`)}</span><span class="ser-in ser-lit" aria-hidden="true">${words(ic('check', 24), name, `${day} · ${size}`)}</span></div>`;
const label = (t: string, body: string) => `<div class="ser-f"><span>${t}</span>${body}</div>`, chip = (t: string, on = false) => `<span ${cx('ser-chip', on && 'on')}>${ic(on ? 'check' : 'plus', 12)}${t}</span>`;
export const serial = () => `<div class="ser">
<div class="ser-rule">${toggle(true)}<span><b>${SERIES}</b><small>${SERIES} · 1080p · from S02E06</small></span></div>
<div class="ser-list">${each([...came].reverse(), (x, i) => episode(x, !i))}</div>
<div class="ser-page" aria-hidden="true"><b class="ser-t">Download new episodes</b>${label('Series', field(SERIES))}${label('Which episodes', select('From this one, S02E06'))}${label('Only in this quality', `<div class="ser-chips">${chip('1080p', true)}${chip('WEB-DL')}</div>`)}${btn('Download new episodes', { kind: 'main', big: true })}</div></div>`;
