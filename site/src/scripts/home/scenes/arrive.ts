// Bring everything. The program somebody comes from stands there, whole and grey, with eight torrents in it. Then it comes off them: its menus, its tools, its filters, the pane below. The torrents stay where they are, and for a moment they hang
// there alone. Ours closes in around them from the same sides, and they feel each part of it that lands. At last they get their colours. Once, when the window is seen for the first time.
//  .5 the title goes, then the rest from above, the side, what is below · 1.22 all of it is gone · 1.55 ours comes · 1.79 it lands above, 1.95 at the side, 2.1 below · 2.16 the colours run from the first row to the last · 2.82 the window as it is drawn
import { caption, each, ic } from '../../../app/kit';
import { lang } from '../../../i18n/t';
import { $, $$, clamp } from '../../util';
import type { Scene } from '../acts';
import { drawn } from '../looks';
import { into, io, thud } from '../time';

/** The words of that program as it says them itself, the Russian ones out of its own translation. They are part of a picture, so they stand here and not in the books of the page */
const L = (en: string, ru: string) => (lang === 'ru' ? ru : en);

/** It is nobody's portrait: grey blocks one can take off, drawn at the pixels of our window. The rows are ours, in a frame that puts them where ours are, so that they lie exactly over them */
const old = (say: (s: string) => string, rows: string, done: string) => {
  const box = (cls: string, html: string) => `<sc-part class="was-${cls}">${html}</sc-part>`, tool = (i: string) => `<i>${ic(i, 20)}</i>`, gap = '<u></u>';
  const group = (head: string, list: [string, string, number][], on = -1) => `<b>${ic('chevron-down', 12)}${head}</b>${each(list, ([i, t, n], k) => `<span${k === on ? ' class="on"' : ''}>${ic(i)}${t} (${n})</span>`)}`;
  const facts = (list: [string, string][]) => `<div>${each(list, ([a, b]) => `<span><em>${a}</em>${b}</span>`)}</div>`;
  return `<div class="app classic">
${box('list', '')}
<div class="c-title"></div><div class="c-tools"></div><div class="c-body"><div class="c-side"></div><div class="c-main"><div class="c-table"><div class="c-head"></div>${rows}</div><div class="c-pane"></div></div></div><div class="c-status"></div>
${box('side', group(L('Status', 'Состояние'), [['layers', L('All', 'Все'), 8], ['arrow-down', L('Downloading', 'Загружаются'), 3], ['arrow-up', L('Seeding', 'Раздаются'), 2], ['check', L('Completed', 'Завершены'), 3], ['play', L('Running', 'Запущены'), 6], ['pause', L('Stopped', 'Остановлены'), 2], ['arrow-up-down', L('Active', 'Активны'), 5], ['minus', L('Inactive', 'Неактивны'), 3]], 0) + group(L('Categories', 'Категории'), [['folder', L('All', 'Все'), 8], ['folder', L('Uncategorized', 'Без категории'), 2], ['folder', 'Linux', 3], ['folder', say('Video'), 3]]) + group(L('Trackers', 'Трекеры'), [['globe', L('All', 'Все'), 8], ['globe', 'eu.org', 8], ['globe', 'opentrackr.org', 8], ['globe', 'stealth.si', 8]]))}
${box('pane', `<div class="was-bar"><em>${L('Progress:', 'Прогресс:')}</em>${done}<span>${say('64.3%')}</span></div><div class="was-bar"><em>${L('Availability:', 'Доступно:')}</em><i></i><span>${say('10.27')}</span></div>
<div class="was-box"><b>${L('Transfer', 'Торрент')}</b>${facts([[L('ETA:', 'Осталось времени:'), say('1 min')], [L('Downloaded:', 'Загружено:'), say('856 MB')], [L('Download Speed:', 'Загрузка:'), say('4.4 MB/s')]])}${facts([[L('Connections:', 'Соединения:'), L('22 (128 max)', '22 (128 макс.)')], [L('Uploaded:', 'Отдано:'), say('42.8 MB')], [L('Upload Speed:', 'Отдача:'), say('188 KB/s')]])}${facts([[L('Seeds:', 'Сиды:'), L('0 (409 total)', '0 (всего 409)')], [L('Peers:', 'Пиры:'), L('22 (25 total)', '22 (всего 25)')], [L('Share Ratio:', 'Рейтинг:'), say('0.03')]])}</div>
<div class="was-box"><b>${L('Information', 'Информация')}</b>${facts([[L('Total Size:', 'Общий размер:'), say('1.3 GB')], [L('Save Path:', 'Путь сохранения:'), 'D:\\Downloads']])}${facts([[L('Pieces:', 'Части:'), L('333 x 4.0 MB (have 219)', '333 × 4,0 МБ (есть 219)')], [L('Reannounce In:', 'Следующий анонс:'), say('13 min')]])}</div>
<div class="was-tabs"><span class="on">${L('General', 'Главное')}</span><span>${L('Trackers', 'Трекеры')}</span><span>${L('Peers', 'Пиры')}</span><span>${L('HTTP Sources', 'Веб-сиды')}</span><span>${L('Content', 'Файлы')}</span><span>${L('Speed', 'Скорость')}</span></div>`)}
${box('status', `<span>${L('DHT: 312 nodes', 'Узлы DHT: 312')}</span><span>${ic('arrow-down', 12)}${say('7.5 MB/s')} (${say('9.8 GB')})</span><span>${ic('arrow-up', 12)}${say('1.3 MB/s')} (${say('6.2 GB')})</span>`)}
${box('head c-table', `<div class="c-head">${each([['#', 'no'], [L('Name', 'Имя'), 'nm'], [L('Size', 'Размер'), 'sz'], [L('Progress', 'Прогресс'), 'pr'], [L('Status', 'Состояние'), 'c-st'], [L('Seeds', 'Сиды'), 'c-se'], [L('Peers', 'Пиры'), 'pe'], [L('Down Speed', 'Загрузка'), 'dn'], [L('Up Speed', 'Отдача'), 'up'], [L('ETA', 'Ост. время'), 'et'], [L('Ratio', 'Рейтинг'), 'ra']], ([t, c]) => `<span class="${c}">${t}</span>`)}</div>`)}
${box('tools', `${tool('link')}${tool('file-plus')}${gap}${tool('trash')}${gap}${tool('play')}${tool('pause')}${gap}${tool('arrow-up')}${tool('arrow-down')}${gap}${tool('settings')}<span>${ic('search')}${L('Filter torrents...', 'Фильтр торрентов…')}</span>`)}
${box('menu', each([L('File', 'Файл'), L('Edit', 'Правка'), L('View', 'Вид'), L('Tools', 'Сервис'), L('Help', 'Справка')], (m) => `<span>${m}</span>`))}
${box('title', `<b>qBittorrent</b>${caption()}`)}</div>`;
};
/** What it calls the state of a torrent: the values are the torrent's own, this word is the program's */
const STATE: Record<string, string> = { down: L('Downloading', 'Загружается'), queued: L('Queued', 'В очереди'), paused: L('Stopped', 'Остановлено'), up: L('Seeding', 'Раздаётся'), done: L('Completed', 'Завершён') };

/** A part of a window: how far it is out, when it sets out, and how long it is on its way */
type Part = [e: HTMLElement, x: number, y: number, T: number, d: number];
const HIGH = 844, OFF = .5, ON = 1.55, ABOVE = ON + .24, BESIDE = ON + .4, BELOW = ON + .55, INK = ON + .61;
export const arrive: Scene = ({ card, app, hand, say }) => {
  const win = app.parentElement!, my = (s: string) => $(s, app), rows = $$('.c-row', app), was = hand.make(card, 'win on sc-was', old(say, rows.map((r) => r.outerHTML).join(''), my('.c-facts .done').innerHTML)), it = $('.app', was), its = (s: string) => $(`.was-${s}`, it), greys = $$('.c-row', it);
  was.inert = true; was.setAttribute('translate', 'no'); greys.forEach((r) => { $('.c-st', r).lastChild!.textContent = STATE[/is-(\w+)/.exec(r.className)![1]]; });
  // the window leaves a sunken place in the ground, like the one of the switches above it. Its shadow is a layer of its own, and the empty part of the list a sheet that slides in under the rows
  const shade = hand.make(card, 'sc-shade'), sheet = hand.make(app, 'sc-sheet'); card.prepend(shade); hand.style(win, 'box-shadow', '0 0 0 1px #13121526'); hand.style(win, 'background', '#1312151a'); hand.style(my('.c-table'), 'overflow', 'visible');
  const go: Part[] = [[its('title'), 0, -32, OFF, .16], [its('menu'), 0, -56, OFF + .05, .2], [its('tools'), 0, -92, OFF + .1, .24], [its('head'), 0, -120, OFF + .15, .27], [its('side'), -236, 0, OFF + .24, .3], [its('status'), 0, 30, OFF + .36, .14], [its('pane'), 0, HIGH - 540, OFF + .38, .28], [its('list'), 0, HIGH - 120, OFF + .42, .3]];
  const come: Part[] = [[my('.c-head'), 0, -122, ON, .24], [my('.c-tools'), 0, -90, ON + .06, .22], [my('.c-title'), 0, -42, ON + .13, .18], [my('.c-side'), -236, 0, ON + .14, .26], [sheet, 0, HIGH - 120, ON + .26, .28], [my('.c-pane'), 0, HIGH - 546, ON + .32, .26], [my('.c-status'), 0, 30, ON + .5, .12]];
  come.forEach(([e]) => hand.style(e, 'will-change', 'transform')); for (const s of ['.c-head', '.c-pane']) hand.style(my(s), 'background', 'var(--bg)');
  return { long: 2.85, until: 2.5, draw(t) {
    if (it.dataset.side !== app.dataset.side) it.dataset.side = app.dataset.side; hand.style(app, 'background', t < BELOW + .1 ? 'none' : ''); hand.style(shade, 'opacity', (1 - io(t, OFF + .1, OFF + .55) + io(t, ON + .1, ON + .6)).toFixed(3));
    for (const [e, x, y, T, d] of go) { const k = into(t, T, T + d); hand.put(e, { x: x * k, y: y * k }); hand.style(e, 'visibility', k < 1 ? 'visible' : 'hidden'); }
    // these still have speed when they arrive
    for (const [e, x, y, T, d] of come) { const k = (1 - clamp((t - T) / d)) ** 1.5; hand.put(e, { x: x * k, y: y * k }); }
    const loose = io(t, OFF + .3, OFF + .6) * (1 - io(t, BELOW - .1, BELOW + .1)), px = (v: number) => `${(v * loose).toFixed(2)}px`;
    rows.forEach((r, i) => {
      const x = thud(t, BESIDE, 0, 2.2), y = thud(t, ABOVE, i, 2.2) - thud(t, BELOW, 7 - i, 2), T = INK + i * .045, k = io(t, T, T + .34);
      hand.put(greys[i], { x, y, clip: `inset(${px(2)} ${px(8)} ${px(3)} ${k ? `${(k * 100).toFixed(2)}%` : px(6)} round ${px(7)})` }); hand.put(r, { x, y, clip: k ? 'none' : 'inset(0 0 100%)' });
    });
  } };
};
arrive.once = true; arrive.opens = .42; arrive.ready = drawn;
