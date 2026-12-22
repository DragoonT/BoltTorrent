// The Stats tab (views/stats.rs, stats/): the switches, four figures, the traffic by day or by month, records, the ratio, the hours and the torrents.
import { cx, each, ic, statusBar, titleBar, when } from '../kit';

/** A figure: its title, the number, its unit, and a line under it that may open with how much it changed */
type Figure = [t: string, n: string, unit: string, foot: string, more?: string];
interface Period {
  on: string; dates: string; figures: Figure[]; by: string;
  /** Sent and received by day or month in GB, the names under them, and one name in how many columns */
  up: number[]; down: number[]; names: string[]; step: number; top: string; low: string;
  /** The ratio day by day as points of a line 714 x 166, and its marks */
  line: string; since: string; high: string; from: string;
  /** Mondays by hour, 1 to 4 */
  hours: string; over: string; busiest: string;
}
const month: Period = {
  on: '30 days', dates: '23 Nov – 22 Dec 2026', by: 'day', step: 2, top: '36.0 GB', low: '18.7 GB',
  figures: [['Sent', '203', 'GB', 'than in the previous 30 days', '18% more'], ['Received', '58.9', 'GB', 'than in the previous 30 days', '33% more'], ['Ratio', '3.5', '×', '0.4× lower than in the previous 30 days'], ['Peak speed', '18.3', 'MB/s', '15 Dec 21:40, the record']],
  up: [0, 5.4, 8.6, 8.8, 36, 9.2, 0, 7, 3.2, 4.3, 8.3, 3.4, 10.5, 3.4, 5.4, 7, 6.7, 4.5, 6.5, 4.5, 7, 8.5, 6.1, 2.3, 8.3, 3.6, 5.2, 3.2, 3.4, 18.6],
  down: [0, 2.1, 1.1, 2.7, 4.9, 3.4, 0, 2.5, .5, 1.6, 2.5, .5, 2.5, 1.1, .7, 1.2, 1.9, 1.4, 2.1, .7, 1.4, 2.5, 1.8, .5, 1.6, 1.6, 1.8, 1.4, 1.1, 18.7],
  names: Array.from({ length: 30 }, (_, i) => (i < 8 ? `${i + 23} Nov` : `${i - 7} Dec`)),
  line: '0,69.5 25,69.5 49,71.5 74,68.5 98,70 119,58 144,62 172,62.5 197,65 222,63.5 246,65 263,66.5 288,65 337,65 385,61 435,62 459,63 502,59.5 551,62.5 575,61.5 599,59.5 650,63 690,64.5 714,108.5',
  since: '−0.1× since 23 Nov', high: '4.6×', from: '23 Nov', hours: '121111111111111111222322', over: '30 days', busiest: 'Tue, 01:00–02:00',
};
const twelve: Period = {
  on: '12 months', dates: '1 Jan – 22 Dec 2026', by: 'month', step: 1, top: '207 GB', low: '49.3 GB',
  figures: [['Sent', '2.0', 'TB', '≈ 5.7 GB a day'], ['Received', '471', 'GB', '≈ 1.3 GB a day'], ['Ratio', '4.3', '×', 'sent ÷ received'], ['Peak speed', '18.3', 'MB/s', '15 Dec 21:40, the record']],
  up: [159, 133, 147, 170, 164, 171, 179, 207, 191, 165, 197, 128], down: [32.6, 31.8, 28.6, 36, 42.1, 43.1, 44.2, 49.3, 42.2, 39, 47.2, 44.2],
  names: ['Jan ’26', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
  line: '0,75 2,110 4,122 9,102 11,100 14,81 16,87 17,86 19,72 20,59 22,40 28,64 31,58 33,64 36,47 37,58 39,74 41,79 45,71 49,72 51,77 53,86 54,90 58,81 63,38 65,30 67,28 72,37 74,32 76,38 80,31 82,41 86,50 90,67 92,72 97,68 106,71 110,75 114,80 119,86 126,83 128,92 131,92 135,81 138,76 144,79 150,63 157,58 169,60 173,54 180,59 185,52 188,54 195,48 198,52 202,49 212,36 217,44 224,46 226,50 229,48 232,53 237,57 242,58 246,50 252,60 262,66 284,74 288,71 292,76 294,73 301,85 306,90 310,87 314,93 317,91 323,93 329,101 339,99 343,106 345,104 352,106 356,102 373,108 381,105 395,110 399,108 404,111 411,108 421,111 432,118 455,117 467,120 469,122 487,120 494,121 501,117 505,120 510,120 523,114 529,116 533,113 537,115 549,117 559,115 565,117 573,114 585,116 591,112 597,116 601,114 610,117 627,115 633,119 657,123 661,122 664,118 675,120 704,118 712,119 714,138.5',
  since: '−0.5× since 1 Jan', high: '5.3×', from: '1 Jan', hours: '233222111111222222334443', over: '356 days', busiest: 'Sat, 20:00–21:00',
};

const seg = (of: string[], on: string, small = false) => `<span ${cx('sts-seg', small && 'small')}>${each(of, (t) => `<span ${cx(t === on && 'sts-on')}>${t}</span>`)}</span>`;
const head = (t: string, note = '', right = '') => `<div class="sts-head"><b>${t}</b>${when(note, `<span>${note}</span>`)}<span class="a-space"></span>${right}</div>`;
const mark = (c: string, t: string) => `<span class="sts-mark ${c}"><i></i>${t}</span>`;
const records = [['Best day', '40.7 GB', 'Fri, 27 Nov'], ['Best week', '80.4 GB', '23–29 Nov'], ['Best month', '256 GB', 'Aug 2026'], ['Seeding streak now', '23 days', 'in a row'], ['Longest streak', '24 days', '10 Aug – 2 Sep'], ['Most peers at once', '187', 'Thu, 17 Dec']];

/** The columns: what was sent over the line, what was received under it, 1530 x 245 pixels of the screen */
const traffic = ({ up, down, names, step, top, low }: Period) => {
  const slot = 1530 / up.length, w = slot * (up.length > 12 ? .6 : .41), high = Math.max(...up), px = 245 / (high + Math.max(...down)), zero = high * px;
  const col = (v: number, i: number, y: number, dir: number) => { const h = v * px - 1, r = Math.min(3, h), x = slot * i + (slot - w) / 2; return h > 0 ? `M${x.toFixed(1)} ${y.toFixed(1)}v${(-dir * (h - r)).toFixed(1)}q0 ${-dir * r} ${r} ${-dir * r}h${(w - 2 * r).toFixed(1)}q${r} 0 ${r} ${dir * r}v${(dir * (h - r)).toFixed(1)}z` : ''; };
  const at = `top:${(zero / 1.25).toFixed(1)}px`;
  return `<div class="sts-chart"><span class="y" style="top:0">↑ ${top}</span><span class="y" style="${at}">0</span><span class="y" style="top:196px">↓ ${low}</span><i style="top:0"></i><i style="${at}"></i><i style="top:196px"></i>
<svg viewBox="0 0 1530 245" aria-hidden="true"><path class="sent" d="${up.map((v, i) => col(v, i, zero - .5, 1)).join('')}"/><path class="got" d="${down.map((v, i) => col(v, i, zero + 1.5, -1)).join('')}"/></svg>
${each(names, (n, i) => when((i + 1) % step === 0, `<span class="x" style="left:${((slot * (i + .5)) / 1.25).toFixed(1)}px">${n}</span>`))}</div>`;
};
const ratio = ({ line, high, from }: Period) => { const y = Number(line.split(',').pop()); return `<div class="sts-ratio"><svg viewBox="0 0 714 166" aria-hidden="true"><path class="area" d="M0 166L${line.replaceAll(' ', 'L')}V166z"/><path class="base" d="M0 166.5H714"/><path class="line" d="M${line.replaceAll(' ', 'L')}"/><circle cx="714" cy="${y}" r="4.5"/></svg>
<span style="top:0">${high}</span><b style="top:${y / 1.25}px">4.3×</b><span style="top:132.8px">4.1×</span><span class="from">${from}</span><span class="to">today</span></div>`; };

const draw = (p: Period) => `${titleBar({ tab: 'stats' })}<div class="sts-view"><div class="sts-page">
<div class="sts-bar">${seg(['Today', '7 days', '30 days', '12 months', 'All time'], p.on)}${seg(['All', 'Sent', 'Received'], 'All')}<span class="dates">${p.dates}</span><span class="a-space"></span><span class="csv">${ic('file-up')}Export CSV</span>${ic('external-link')}</div>
<div class="sts-row sts-figures">${each(p.figures, ([t, n, unit, foot, more]) => `<div class="sts-card">${head(t)}<div class="n"><b>${n}</b><span ${cx(unit === '×' && 'x')}>${unit}</span></div><div class="f">${when(more, `<b ${cx(t === 'Sent' && 'good')}>${more}</b> `)}${foot}</div></div>`)}</div>
<div class="sts-card sts-traffic">${head(`Traffic by ${p.by}`, '', mark('sent', 'Sent') + mark('got', 'Received'))}${traffic(p)}</div>
<div class="sts-row sts-two"><div class="sts-card">${head('Records', 'all time · sent + received')}<div class="sts-records">${each(records, ([t, v, at]) => `<div><span>${t}</span><b>${v}</b><span>${at}</span></div>`)}</div></div><div class="sts-card">${head('Ratio over time', 'since the first day', `<span class="r">${p.since}</span>`)}${ratio(p)}</div></div>
<div class="sts-row sts-last"><div class="sts-card">${head('When it moves', `an average day · ${p.over}`, `<span class="r">busiest ${p.busiest}</span>`)}<div class="sts-hours"><span>Mon</span>${each([...p.hours], (h) => `<i class="h${h}"></i>`)}</div></div><div class="sts-card">${head('Torrents', 'all time', seg(['Sent', 'Received', 'Ratio', 'Time'], 'Sent', true))}<div class="sts-top"><span>Sintel 4K</span><i></i><b>3.1 GB</b></div></div></div>
</div><i class="sts-thumb"></i></div>${statusBar()}`;
export const stats = () => draw(month);
export const year = () => draw(twelve);
