/** How old the program is, as somebody would say it: "8 days old". It counts from the first version that anybody could download.
 *  Nothing is imported here: the first page also carries this function as text and sets the age before the first paint, so that it is right on the day of the visit. */
export function age(lang: string, born: number, now: number): string {
  const d = Math.max(1, Math.floor((now - born) / 864e5)), [n, unit] = d < 60 ? [d, 'day'] : d < 730 ? [Math.floor(d / 30.44), 'month'] : [Math.floor(d / 365.25), 'year'];
  if (lang === 'hu') return `${n} ${{ day: 'napos', month: 'hónapos', year: 'éves' }[unit as 'day']}`;
  const said = new Intl.NumberFormat(lang, { style: 'unit', unit: unit as string, unitDisplay: 'long' }).format(n as number);
  return lang === 'en' ? `${said} old` : said;
}
