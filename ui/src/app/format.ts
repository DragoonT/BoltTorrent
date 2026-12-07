// Numbers the way a Russian Windows user reads them: decimal comma, binary units like Explorer.

const UNITS = ["Б", "КБ", "МБ", "ГБ", "ТБ", "ПБ"];

function num(v: number, digits: number): string {
  return v.toFixed(digits).replace(".", ",");
}

export function bytes(n: number): string {
  if (!isFinite(n) || n <= 0) return "0 Б";
  let i = 0;
  let v = n;
  while (v >= 1024 && i < UNITS.length - 1) {
    v /= 1024;
    i += 1;
  }
  if (i === 0) return `${Math.round(v)} Б`;
  // 999.6 MB would print as "1000 МБ": move up a unit instead
  if (v >= 999.5 && i < UNITS.length - 1) {
    v /= 1024;
    i += 1;
  }
  return `${num(v, v < 100 ? 1 : 0)} ${UNITS[i]}`;
}

/** Splits "4,2 МБ/с" into the number and the unit, for big displays. */
export function speedParts(bps: number): [string, string] {
  const s = bytes(bps);
  const at = s.lastIndexOf(" ");
  return [s.slice(0, at), s.slice(at + 1) + "/с"];
}

export function speed(bps: number): string {
  return bps > 0 ? `${bytes(bps)}/с` : "—";
}

export function ratio(r: number): string {
  if (!isFinite(r)) return "—";
  if (r > 0 && r < 0.095) return `${num(r, 2)}×`;
  return `${num(r, r < 10 ? 1 : 0)}×`;
}

export function percent(f: number): string {
  const p = Math.max(0, Math.min(1, f)) * 100;
  if (p > 0 && p < 1) return "<1 %";
  if (p > 99 && p < 100) return "99 %";
  return `${Math.floor(p)} %`;
}

export function plural(n: number, one: string, few: string, many: string): string {
  const a = Math.abs(n) % 100;
  const b = a % 10;
  if (a > 10 && a < 20) return many;
  if (b > 1 && b < 5) return few;
  if (b === 1) return one;
  return many;
}

export const count = (n: number, one: string, few: string, many: string) =>
  `${n} ${plural(n, one, few, many)}`;

/** "6 мин", "1 ч 20 мин", "2 дн 3 ч". */
export function duration(secs: number): string {
  const s = Math.max(0, Math.round(secs));
  if (s < 60) return `${s} с`;
  const m = Math.floor(s / 60);
  if (m < 60) return `${m} мин`;
  const h = Math.floor(m / 60);
  if (h < 24) return m % 60 ? `${h} ч ${m % 60} мин` : `${h} ч`;
  const d = Math.floor(h / 24);
  return h % 24 ? `${d} дн ${h % 24} ч` : `${d} дн`;
}

export function clock(unix: number, seconds = false): string {
  const d = new Date(unix * 1000);
  const hh = String(d.getHours()).padStart(2, "0");
  const mm = String(d.getMinutes()).padStart(2, "0");
  if (!seconds) return `${hh}:${mm}`;
  return `${hh}:${mm}:${String(d.getSeconds()).padStart(2, "0")}`;
}

const MONTHS = ["янв", "фев", "мар", "апр", "мая", "июн", "июл", "авг", "сен", "окт", "ноя", "дек"];
const WEEKDAYS = ["вс", "пн", "вт", "ср", "чт", "пт", "сб"];

export function day(date: Date): string {
  return `${WEEKDAYS[date.getDay()]}, ${date.getDate()} ${MONTHS[date.getMonth()]}`;
}

/** "только что", "5 мин назад", "вчера в 14:02", "3 дек". */
export function ago(unix: number, now = Date.now() / 1000): string {
  const s = now - unix;
  if (s < 45) return "только что";
  if (s < 3600) return `${Math.round(s / 60)} мин назад`;
  const d = new Date(unix * 1000);
  const today = new Date(now * 1000);
  const days = Math.round(
    (new Date(today.getFullYear(), today.getMonth(), today.getDate()).getTime() -
      new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime()) /
      86400000,
  );
  if (days === 0) return `сегодня в ${clock(unix)}`;
  if (days === 1) return `вчера в ${clock(unix)}`;
  if (days < 7) return `${WEEKDAYS[d.getDay()]} в ${clock(unix)}`;
  return `${d.getDate()} ${MONTHS[d.getMonth()]}${d.getFullYear() !== today.getFullYear() ? " " + d.getFullYear() : ""}`;
}

/** Short for a table cell: "14:02" today, "вчера", "чт", "3 дек". */
export function when(unix: number, now = Date.now() / 1000): string {
  const d = new Date(unix * 1000);
  const t = new Date(now * 1000);
  const days = Math.round(
    (new Date(t.getFullYear(), t.getMonth(), t.getDate()).getTime() - new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime()) /
      86400000,
  );
  if (days === 0) return clock(unix);
  if (days === 1) return "вчера";
  if (days < 7) return WEEKDAYS[d.getDay()];
  return `${d.getDate()} ${MONTHS[d.getMonth()]}`;
}

export function parseYmd(s: string): Date {
  const [y, m, d] = s.split("-").map(Number);
  return new Date(y, m - 1, d);
}
