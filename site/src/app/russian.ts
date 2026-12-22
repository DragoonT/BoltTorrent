// The drawn window in Russian: the program's own words (russian.json, from its t("English", "Русский") pairs) and, for lines with numbers in them,
// the rules by which the program makes such lines (present.rs, format.rs, views/). A name, a path, a version stays as it is.
import exact from './russian.json';

const words = exact as Record<string, string>;
const UNIT: Record<string, string> = { B: 'Б', KB: 'КБ', MB: 'МБ', GB: 'ГБ', TB: 'ТБ', 'KB/s': 'КБ/с', 'MB/s': 'МБ/с', 'GB/s': 'ГБ/с' };
const MONTH: Record<string, string> = { Jan: 'янв', Feb: 'фев', Mar: 'мар', Apr: 'апр', May: 'мая', Jun: 'июн', Jul: 'июл', Aug: 'авг', Sep: 'сен', Oct: 'окт', Nov: 'ноя', Dec: 'дек' };
const DAY: Record<string, string> = { Mon: 'пн', Tue: 'вт', Wed: 'ср', Thu: 'чт', Fri: 'пт', Sat: 'сб', Sun: 'вс' };
const plural = (n: string, one: string, few: string, many: string) => { const x = +n % 100, y = +n % 10; return `${n} ${y === 1 && x !== 11 ? one : y > 1 && y < 5 && (x < 12 || x > 14) ? few : many}`; };
const peers = (n: string) => plural(n, 'пир', 'пира', 'пиров'), files = (n: string) => plural(n, 'файл', 'файла', 'файлов'), days = (n: string) => plural(n, 'день', 'дня', 'дней');
const date = String.raw`\d{1,2} (?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)`;

/** Sizes, speeds, times and dates inside a line */
const small = (s: string) => s
  .replace(/(\d+)\.(\d+)(?= ?(?:[KMGT]?B\b|×|%))/g, '$1,$2')
  .replace(/(\d) ((?:[KMGT]B\/s)|[KMGT]?B)\b/g, (_, n, u) => `${n}\u00a0${UNIT[u]}`)
  .replace(/(\d) h (\d+) min\b/g, '$1 ч $2 мин').replace(/(\d) min\b/g, '$1 мин').replace(/(\d) h\b/g, '$1 ч')
  .replace(/\b(\d{1,2}) (Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\b/g, (_, n, m) => `${n} ${MONTH[m]}`)
  .replace(/\b(\d{1,2})–(\d{1,2}) (Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)\b/g, (_, a, b, m) => `${a}–${b} ${MONTH[m]}`)
  .replace(/\b(Mon|Tue|Wed|Thu|Fri|Sat|Sun)(?=,|$)/g, (d) => DAY[d]);

const rules: [RegExp, (...m: string[]) => string][] = [
  [/^(\d+)\.(\d+)$/, (a, b) => `${a},${b}`], [/^(.+) of (.+?) verified$/, (a, b) => `сверено ${small(a)} из ${small(b)}`],
  [/^queued, (\d+)(?:st|nd|rd|th) in line$/, (n) => `в очереди, ${n}-я`], [/^queued #(\d+)$/, (n) => `в очереди, ${n}-я`],
  [/^(\d+) at once$/, (n) => `по ${n}`], [/^(\d+) waiting$/, (n) => `${n} ${+n === 1 ? 'ждёт' : 'ждут'}`], [/^connecting (\d+)$/, (n) => `подключаются ${n}`],
  [/^(\d+) seeding$/, (n) => plural(n, 'раздаётся', 'раздаются', 'раздаются')], [/^(\d+) downloading$/, (n) => plural(n, 'качает', 'качают', 'качают')],
  [/^(\d+) peers?$/, peers], [/^(\d+) files?(?:, (.+))?$/, (n, s) => files(n) + (s ? `, ${small(s)}` : '')], [/^(\d+) days$/, days], [/^(\d+) results$/, (n) => plural(n, 'результат', 'результата', 'результатов')],
  [/^(\d+) feeds?$/, (n) => plural(n, 'лента', 'ленты', 'лент')], [/^(\d+) items?$/, (n) => plural(n, 'запись', 'записи', 'записей')], [/^(\d+) new$/, (n) => plural(n, 'новая', 'новые', 'новых')],
  [/^([\d.]+ (?:[KMGT]?B)) of ([\d.]+ [KMGT]?B)$/, (a, b) => `${small(a)} из ${small(b)}`], [/^(\d+) of (\d+)$/, (a, b) => `${a} из ${b}`], [/^(\d+) \(of (\d+)\)$/, (a, b) => `${a} (из ${b})`], [/^of (.+)$/, (a) => `из ${small(a)}`],
  [/^(\d+) of (\d+) pieces$/, (a, b) => `${a} из ${b} кусков`], [/^(\d+) of (\d+) connected$/, (a, b) => `на связи ${a} из ${b}`],
  [/^((?:\d+ h )?\d+ min) left$/, (d) => `ещё ${small(d)}`], [/^in (\d+ min)$/, (d) => `через ${small(d)}`], [/^replied (.+) ago$/, (d) => `ответил ${small(d)} назад`], [/^refreshed (.+) ago$/, (d) => `обновлена ${small(d)} назад`],
  [/^seeding to (.+)$/, (r) => `раздаём до ${r.replace('.', ',')}`], [/^seed to (.+)$/, (r) => `раздать до ${r.replace('.', ',')}`], [/^ratio ([\d.]+)(?: of ([\d.]+))?$/, (a, b) => (b ? `роздано ${a.replace('.', ',')} из ${b.replace('.', ',')}` : `роздано ${a.replace('.', ',')}×`)],
  [/^([\d.]+) → goal ([\d.]+)$/, (a, b) => `${a.replace('.', ',')} → цель ${b.replace('.', ',')}`],
  [/^peak (.+)$/, (s) => `пик ${small(s)}`], [/^session (↓.+)$/, (s) => `за сессию ${small(s)}`], [/^Coming in at (.+) now$/, (s) => `Сейчас приходит ${small(s)}`],
  [/^(.+) free on (\w:)$/, (n, d) => `свободно на ${d} ${small(n)}`], [/^(.+) free there$/, (n) => `там свободно ${small(n)}`],
  [/^(.+) sent$/, (n) => `отдано ${small(n)}`], [/^Sent (.+)$/, (n) => `Отдано ${small(n)}`], [/^received (.+)$/, (n) => `принято ${small(n)}`],
  [/^checking files$/, () => 'проверка файлов'], [/^Files go to (.+)$/, (f) => `Файлы лягут в ${f}`], [/^Will download (\d+) files, (.+)$/, (n, s) => `Скачаем ${files(n)}, ${small(s)}`],
  [/^Listening on (.+)\. Address: (.+)$/, (a, b) => `Слушает ${a}. Адрес: ${b}`], [/^(today|yesterday) at ([\d:]+)$/, (d, h) => `${d === 'today' ? 'сегодня' : 'вчера'} в ${h}`], [/^since (.+)$/, (d) => `с ${small(d)}`],
  [/^(.+) since (.+)$/, (a, b) => `${a.replace('.', ',')} с ${small(b)}`], [/^busiest (.+)$/, (d) => `чаще всего ${small(d)}`], [/^≈ (.+) a day$/, (s) => `≈ ${small(s)} в день`], [/^(.+), the record$/, (d) => `${small(d)}, рекорд`],
  [/^(Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)( ’26)?$/, (m, y = '') => (m === 'May' ? 'май' : MONTH[m]) + y], [/^Aug 2026$/, () => 'авг 2026'], [new RegExp(`^${date}(?: – ${date})?(?: \\d{4})?$`), () => ''],
];

/** One text of the window in Russian. undefined: it stays as it is. */
export function say(text: string): string | undefined {
  const t = text.trim(); if (!t) return undefined;
  const one = (s: string): string => {
    if (words[s] !== undefined) return words[s];
    for (const [re, to] of rules) { const m = re.exec(s); if (m) return to(...m.slice(1)) || small(s); }
    return small(s);
  };
  const out = words[t] ?? (t.includes('·') ? t.split(/(\s*·\s*)/).map((p) => (/^\s*·?\s*$/.test(p) ? p : one(p))).join('') : one(t));
  return out === t ? undefined : text.replace(t, () => out);
}
/** Words that depend on where they stand. In a button a word is what it does, "Download" is not a speed there; and one torrent is spoken of in the singular. */
const places: [classes: RegExp, Record<string, string>][] = [
  [/(^| )(a-dbtn|si-btn|gt-ways|rf-get)( |$)/, { Download: 'Скачать', Search: 'Найти' }],
  [/(^| )(c-row|rq-row|a-row|a-details)( |$)/, { Downloading: 'Качается', Seeding: 'Раздаётся' }],
];
/** What an element of these classes calls the things in it */
export const own = (classes: string) => places.find(([c]) => c.test(classes))?.[1];

/** The same on a page that lives: whatever live.ts writes is turned before it is painted. */
export function keep(app: HTMLElement) {
  const said = (t: Text) => { const w = t.data.trim(); for (let e = t.parentElement; e && e !== app; e = e.parentElement) { const s = own(e.getAttribute('class') ?? '')?.[w]; if (s) return s; } return say(t.data); };
  const turn = (n: Node) => {
    if (n.nodeType === 3) { const s = said(n as Text); if (s !== undefined && s !== (n as Text).data) (n as Text).data = s; return; }
    if (n.nodeType !== 1) return;
    for (const a of ['title', 'aria-label', 'placeholder']) { const v = (n as Element).getAttribute(a), s = v && say(v); if (s) (n as Element).setAttribute(a, s); }
    n.childNodes.forEach(turn);
  };
  new MutationObserver((all) => all.forEach((m) => (m.type === 'characterData' ? turn(m.target) : m.addedNodes.forEach(turn)))).observe(app, { childList: true, characterData: true, subtree: true });
}
