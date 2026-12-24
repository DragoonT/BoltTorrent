// "Why is it slow?" (why.rs, views/details/why_plate.rs): the details of one download with what matters here, its speed, the time left and the last half an hour, and on the graph lies the plate that names the reason.
import { each, ic } from '../kit';
import { readout } from '../tablo';

/** What each minute of the last thirty would have brought, 0 to 1, if nothing held it back */
export const could = [.82, .9, .86, .95, .88, .79, .84, .93, 1, .91, .83, .87, .96, .9, .8, .74, .85, .92, .97, .88, .81, .9, .94, .86, .78, .89, .98, .93, .85, .95];
/** How much of it the limit lets through: 1 MB/s of 11.8 */
export const HELD = 1 / 11.8;
export const slow = () => `<div class="sl-side"><span class="sl-name">Tears of Steel 4K</span>
<div class="sl-now">${readout('1.0', 'MB/s', true)}<span class="sl-left"><b>1 h 13 min</b><span>left</span></span></div>
<div class="sl-graph" style="--held:${HELD.toFixed(4)}">${each(could, (v) => `<i style="--v:${v}"><b></b></i>`)}
<div class="a-why sl-plate">${ic('gauge')}<span>Quiet mode is on: 1 MB/s for all downloads together.</span><button type="button" class="a-dbtn sm">Full speed</button></div></div></div>`;
