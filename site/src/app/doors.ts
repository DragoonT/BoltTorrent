// What the buttons of a window that answers open: the other windows of the program. Each is a view of its own (index.ts), fetched when somebody is about to ask for it. A dialog stands over the window;
// a whole window, such as Stats or another computer, covers it until somebody goes back. In them answers what can be done without the program: ticks, Download, the commands.
import { size } from './alive';
import { ic, icons } from './kit';
import { get } from './lazy';

/** What can be pressed, by its class and its icon, which view it opens, and what it is called where it is only an icon */
const DOORS: [where: string, icon: string, view: string, name?: string][] = [
  ['.a-tab[data-tab="stats"]', '', 'stats'], ['.a-commands', '', 'palette'], ['.a-tool', 'satellite-dish', 'remote', 'Another computer'], ['.a-tool', 'settings', 'appearance', 'Settings'],
  ['.a-seg.glyphs > *', 'table-2', 'table', 'Table'], ['.a-find', '', 'search', 'Find torrents'], ['.a-quiet', 'rss', 'rss', 'RSS feeds'], ['.a-add', '', 'gate'],
  ['.c-add', '', 'gate'], ['.c-tool', 'telescope', 'search', 'Find torrents'], ['.c-tool', 'rss', 'rss', 'RSS feeds'], ['.c-tool', 'settings', 'appearance', 'Settings'],
];
const icon = (e: Element, name: string) => !!e.querySelector('use')?.getAttribute('href')?.endsWith(`-${name}`);
/** "982 MB" and "982 МБ" in megabytes */
const mb = (s = '') => { const [, n = '0', u = ''] = /([\d.,]+)\s*(\S*)/.exec(s) ?? []; return parseFloat(n.replace(',', '.')) * ({ K: 1 / 1024, К: 1 / 1024, M: 1, М: 1, G: 1024, Г: 1024 }[u[0]] ?? 1 / 1048576); };

export interface House {
  /** A new torrent that downloads at once */ add(name: string, size: string): void;
  /** What the commands do with the torrent that is picked, or with all of them */ act(what: 'pause' | 'remove' | 'all'): void;
  /** The one that is picked, for the commands: its name, and whether it stands still */ now(): { name: string; still: boolean };
}
export function doors(app: HTMLElement, { add, act, now }: House) {
  const open: { box: HTMLElement; whole: boolean; by?: HTMLElement }[] = []; let turn = 0;
  const can = (e: Element | null | undefined, what: 'open' | 'do', v: string, name = '') => { if (!(e instanceof HTMLElement)) return; e.dataset[what] = v; e.setAttribute('role', 'button'); e.tabIndex = 0; if (name) e.setAttribute('aria-label', name); };
  const mark = (root: Element) => DOORS.forEach(([where, sign, view, name]) => root.querySelectorAll(where).forEach((e) => { if (!sign || icon(e, sign)) can(e, 'open', view, name); }));
  const behind = () => { const top = open[open.length - 1]?.box; for (const c of app.children) (c as HTMLElement).inert = !!top && c !== top; };
  const shut = () => { const { box, by } = open.pop() ?? {}; if (!box) return; const had = box.contains(document.activeElement); box.remove(); behind(); if (had && by?.isConnected) by.focus({ preventScroll: true }); };
  const shutAll = () => { while (open.length) shut(); };

  async function show(view: string, by?: HTMLElement) {
    const me = ++turn, page = await get(view).catch(() => undefined); if (!page || me !== turn || !app.isConnected) return;
    const over = page.querySelector('.a-over'), whole = !over, box = document.createElement('div'), $$ = (q: string) => box.querySelectorAll(q); box.className = `a-layer${whole ? ' whole' : ''}`; box.dataset.of = view;
    box.append(...(over ? [over] : [...page.childNodes]).map((n) => document.importNode(n, true))); if (!icons.at) $$('use').forEach((u) => u.setAttribute('href', u.getAttribute('href')!.replace(/^[^#]+/, '')));
    // another whole window takes the place of the one before, and only one dialog is open
    while (open.length && (whole || !open[open.length - 1].whole)) shut();
    if (whole) { mark(box); $$('.a-tab[data-tab="torrents"], .a-seg:has(+ .chips) > :first-child, .rq-face:first-child').forEach((e) => can(e, 'do', 'shut')); }
    else {
      can($$('.dh > i')[0], 'do', 'shut', 'Close'); $$('.df .a-dbtn').forEach((e) => can(e, 'do', view === 'gate' && e.matches('.main') ? 'get' : 'shut'));
      $$('.gt-files > div:not(.dir)').forEach((e) => can(e, 'do', 'tick')); $$('.gt-head > span').forEach((e, i) => can(e, 'do', i ? 'none' : 'every')); $$('.acts > .rf-only').forEach((e) => can(e, 'do', 'take', 'Download this torrent')); $$('.pa-item').forEach((e) => can(e, 'do', 'run'));
      // what the files weigh together, by the program's own figure: each of them is rounded
      if (view === 'gate') box.dataset.k = String(mb(box.querySelector('.df .sum')!.textContent!.split(',').slice(1).join('.')) / files(box).reduce((a, f) => a + (f.on ? f.mb : 0), 0));
      if (view === 'palette') { const { name, still } = now(), first = $$('.pa-item')[0]; $$('.pa-group')[0].textContent = name; if (still) { first.querySelector('span')!.textContent = 'Resume'; first.querySelector('use')!.setAttribute('href', `${icons.at}#f-play`); } }
    }
    app.append(box); open.push({ box, whole, by }); behind(); if (by?.matches(':focus-visible')) box.querySelector<HTMLElement>('[data-do]')?.focus({ preventScroll: true });
  }

  /** The files of the dialog that adds a torrent: what is ticked, and how much that is */
  const files = (box: Element) => [...box.querySelectorAll<HTMLElement>('.gt-files > div:not(.dir)')].map((e) => ({ e, on: !!e.querySelector('.a-tick.on'), mb: mb(e.querySelector('small')?.textContent ?? '') }));
  const flip = (row: Element, on: boolean, some = false) => { const t = row.querySelector('.a-tick')!; t.classList.toggle('on', on || some); t.innerHTML = on ? ic('check', 12) : some ? ic('minus', 12) : ''; };
  const count = (box: Element) => {
    const all = files(box), on = all.filter((f) => f.on), sum = on.reduce((a, f) => a + f.mb, 0) * +(box as HTMLElement).dataset.k!, whole = on.length === all.length;
    box.querySelectorAll('.gt-files > .dir').forEach((d) => { flip(d, whole, on.length > 0 && !whole); d.querySelector('small')!.textContent = size(sum); });
    box.querySelector('.df .sum')!.textContent = `${on.length} of ${all.length} files, ${size(sum)}`; const go = box.querySelector<HTMLElement>('.df .main, .df .off')!; go.classList.toggle('main', on.length > 0); go.classList.toggle('off', !on.length); return sum;
  };
  function act1(e: HTMLElement) {
    const { box } = open[open.length - 1], what = e.dataset.do;
    if (what === 'shut') return shut();
    if (what === 'tick') { flip(e, !e.querySelector('.a-tick.on')); return void count(box); }
    if (what === 'every' || what === 'none') { files(box).forEach((f) => flip(f.e, what === 'every')); return void count(box); }
    if (what === 'get') { const sum = count(box); if (!sum) return; const name = box.querySelector('.dh .t')!.textContent!; shutAll(); return add(name, size(sum)); }
    if (what === 'take') { const row = e.closest('.rf-table > div, .rf-roll > div')!, name = row.querySelector('b')!; add(name.innerHTML.replace(/<br\s*\/?>/g, ' ').replace(/&amp;/g, '&'), size(mb(row.children[1].textContent ?? ''))); e.innerHTML = ic('check'); delete e.dataset.do; return; }
    if (what === 'run') {
      const n = [...box.querySelectorAll('.pa-item')].indexOf(e), next = { 3: 'gate', 4: 'search', 7: 'appearance' }[n], by = open[open.length - 1].by; shut();
      if (next) void show(next, by); else if (n === 0) act('pause'); else if (n === 2) act('remove'); else if (n === 5) act('all');
    }
  }

  mark(app);
  app.addEventListener('pointerover', (e) => { const d = (e.target as Element).closest<HTMLElement>('[data-open]'); if (d) void get(d.dataset.open!).catch(() => {}); const p = (e.target as Element).closest('.pa-item'); if (p) p.parentElement!.querySelectorAll('.pa-item').forEach((x) => x.classList.toggle('pa-at', x === p)); });
  app.addEventListener('click', (e) => {
    const t = e.target as Element, d = t.closest<HTMLElement>('[data-open]'), a = t.closest<HTMLElement>('[data-do]');
    if (d) void show(d.dataset.open!, d); else if (a) act1(a); else if (t.matches('.a-over')) shut();
  });
  // whoever opened it with the mouse has the focus elsewhere
  document.addEventListener('keydown', (e) => { if (e.key !== 'Escape' || !open.length || e.defaultPrevented || (document.activeElement !== document.body && !app.contains(document.activeElement))) return; e.preventDefault(); shut(); });
  app.addEventListener('keydown', (e) => {
    const t = e.target as HTMLElement;
    if ((e.key === 'Enter' || e.key === ' ') && t.matches('[data-open], [data-do]')) { e.preventDefault(); return t.click(); }
    const step = t.matches('.pa-item') && { ArrowDown: 1, ArrowUp: -1 }[e.key]; if (step) { e.preventDefault(); const all = [...t.parentElement!.querySelectorAll<HTMLElement>('.pa-item')], to = all[all.indexOf(t) + step]; if (to) { all.forEach((x) => x.classList.toggle('pa-at', x === to)); to.focus({ preventScroll: true }); } }
  });
}
