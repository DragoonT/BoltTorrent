// Numbers, sizes, speeds and times in the reader's language. Sizes use binary units, like
// Windows Explorer.

import { L, lang } from "./i18n";

const UNITS = { en: ["B", "KB", "MB", "GB", "TB", "PB"], ru: ["Б", "КБ", "МБ", "ГБ", "ТБ", "ПБ"] };

function num(v: number, digits: number): string {
  const s = v.toFixed(digits);
  return lang() === "ru" ? s.replace(".", ",") : s;
}

export function bytes(n: number): string {
  const units = UNITS[lang()];
  if (!isFinite(n) || n <= 0) return `0 ${units[0]}`;
  let i = 0;
  let v = n;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i += 1;
  }
  if (i === 0) return `${Math.round(v)} ${units[0]}`;
  // 999.6 MB would print as "1000 MB": move up a unit instead
  if (v >= 999.5 && i < units.length - 1) {
    v /= 1024;
    i += 1;
  }
  return `${num(v, v < 100 ? 1 : 0)} ${units[i]}`;
}

const perSecond = () => L("/s", "/с");

/** Splits "4.2 MB/s" into the number and the unit, for big displays. */
export function speedParts(bps: number): [string, string] {
  const s = bytes(bps);
  const at = s.lastIndexOf(" ");
  return [s.slice(0, at), s.slice(at + 1) + perSecond()];
}

export function speed(bps: number): string {
  return bps > 0 ? `${bytes(bps)}${perSecond()}` : "—";
}

export function ratio(r: number): string {
  if (!isFinite(r)) return "—";
  if (r > 0 && r < 0.095) return `${num(r, 2)}×`;
  return `${num(r, r < 10 ? 1 : 0)}×`;
}

export function percent(f: number): string {
  const p = Math.max(0, Math.min(1, f)) * 100;
  // English writes "65%", Russian puts a space before the sign
  const sign = lang() === "ru" ? " %" : "%";
  if (p > 0 && p < 1) return `<1${sign}`;
  if (p > 99 && p < 100) return `99${sign}`;
  return `${Math.floor(p)}${sign}`;
}

/** "6 min", "1 h 20 min", "2 d 3 h". */
export function duration(secs: number): string {
  const [s_, m_, h_, d_] = lang() === "ru" ? ["с", "мин", "ч", "дн"] : ["s", "min", "h", "d"];
  const s = Math.max(0, Math.round(secs));
  if (s < 60) return `${s} ${s_}`;
  const m = Math.floor(s / 60);
  if (m < 60) return `${m} ${m_}`;
  const h = Math.floor(m / 60);
  if (h < 24) return m % 60 ? `${h} ${h_} ${m % 60} ${m_}` : `${h} ${h_}`;
  const d = Math.floor(h / 24);
  return h % 24 ? `${d} ${d_} ${h % 24} ${h_}` : `${d} ${d_}`;
}

export function clock(unix: number, seconds = false): string {
  const d = new Date(unix * 1000);
  const hh = String(d.getHours()).padStart(2, "0");
  const mm = String(d.getMinutes()).padStart(2, "0");
  if (!seconds) return `${hh}:${mm}`;
  return `${hh}:${mm}:${String(d.getSeconds()).padStart(2, "0")}`;
}

const MONTHS = {
  en: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
  ru: ["янв", "фев", "мар", "апр", "мая", "июн", "июл", "авг", "сен", "окт", "ноя", "дек"],
};
const WEEKDAYS = {
  en: ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
  ru: ["вс", "пн", "вт", "ср", "чт", "пт", "сб"],
};

/** "Tue, 3 Dec" / "вт, 3 дек". */
export function day(date: Date): string {
  const l = lang();
  return `${WEEKDAYS[l][date.getDay()]}, ${date.getDate()} ${MONTHS[l][date.getMonth()]}`;
}

export const weekdayShort = (i: number) => WEEKDAYS[lang()][i];

function daysBetween(unix: number, now: number): number {
  const d = new Date(unix * 1000);
  const t = new Date(now * 1000);
  return Math.round(
    (new Date(t.getFullYear(), t.getMonth(), t.getDate()).getTime() - new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime()) /
      86400000,
  );
}

/** "just now", "5 min ago", "yesterday at 14:02", "3 Dec". */
export function ago(unix: number, now = Date.now() / 1000): string {
  const s = now - unix;
  if (s < 45) return L("just now", "только что");
  if (s < 3600) return L(`${Math.round(s / 60)} min ago`, `${Math.round(s / 60)} мин назад`);
  const d = new Date(unix * 1000);
  const days = daysBetween(unix, now);
  if (days === 0) return L(`today at ${clock(unix)}`, `сегодня в ${clock(unix)}`);
  if (days === 1) return L(`yesterday at ${clock(unix)}`, `вчера в ${clock(unix)}`);
  if (days < 7) return L(`${WEEKDAYS.en[d.getDay()]} at ${clock(unix)}`, `${WEEKDAYS.ru[d.getDay()]} в ${clock(unix)}`);
  const year = d.getFullYear() !== new Date(now * 1000).getFullYear() ? ` ${d.getFullYear()}` : "";
  return `${d.getDate()} ${MONTHS[lang()][d.getMonth()]}${year}`;
}

/** Short for a table cell: "14:02" today, "yesterday", "Thu", "3 Dec". */
export function when(unix: number, now = Date.now() / 1000): string {
  const d = new Date(unix * 1000);
  const days = daysBetween(unix, now);
  if (days === 0) return clock(unix);
  if (days === 1) return L("yesterday", "вчера");
  if (days < 7) return WEEKDAYS[lang()][d.getDay()];
  return `${d.getDate()} ${MONTHS[lang()][d.getMonth()]}`;
}

export function parseYmd(s: string): Date {
  const [y, m, d] = s.split("-").map(Number);
  return new Date(y, m - 1, d);
}

export { count, plural } from "./i18n";
