// What the buttons of a window that answers open: the other windows of the program. Each is a view of its own (index.ts), fetched when somebody is about to ask for it. A dialog stands over the window and grows out of
// what was pressed, solid from its first frame; a whole window, such as Stats or another computer, is laid over it from the top. Each goes the way it came: by its X, by a press beside it, by Escape. Then the focus is again where it was.
// In them answers what can be done without the program: ticks, Download, the commands (views/palette.live.ts), the look of the window (views/settings.live.ts).
import { clamp, snap, still, wipe } from '../scripts/util';
import { size } from './alive';
import type { Torrent } from './demo';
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

export interface New { name: string; size: string; /** Its files, how much each of them is and whether it is wanted */ files?: [name: string, mb: number, on: boolean][] }
export type Act = 'pause' | 'remove' | 'all' | 'resume';
/** The window that these doors belong to */
export interface House {
  /** A new torrent that downloads at once; answers with its line. lands: after how many ms what brings it lies in its place */ add(t: New, lands?: number): HTMLElement | undefined;
  /** What the commands do with the torrent that is picked, or with all of them */ act(what: Act): void;
  all(): readonly Torrent[]; picked(): Torrent; pick(id: string): void;
}
/** What a command, a setting or a torrent that was found does (views/palette.live.ts) */
export interface Order { view?: string; /** The row of Settings that is looked for */ row?: string; act?: Act; pick?: string; theme?: boolean }
interface Layer { view: string; box: HTMLElement; whole: boolean; /** What opened it, and whether by the keyboard */ by?: HTMLElement; keys?: boolean; way?: Animation; rest?: Animation[]; /** It has come, and stands there by itself */ still?: () => void; /** It is asked for again while it leaves */ again?: () => void }

/** From one end to the other, or back the way it came and faster. Turned round on the way it goes on from where it is. It sets off with the next frame: what has to be laid out in this one would eat its beginning, or set it back */
function play(a: Animation, on: boolean) { a.playbackRate = on ? 1 : -1.8; a.pause(); requestAnimationFrame(() => { if (a.playState === 'paused') a.play(); }); }
/** Lays one thing over another that stands in the same place. The one before stays whole underneath until it is covered, however fast they follow one another */
const under = new WeakMap<Element, Element[]>();
export function lay(old: HTMLElement, next: HTMLElement, { ms = 220, wait = 0 } = {}) {
  if (still.matches || !old.offsetWidth) return old.replaceWith(next);
  const { offsetLeft: left, offsetTop: top, offsetWidth: width, offsetHeight: height } = old, below = [old, ...(under.get(old) ?? [])];
  // it stands behind the new one in the page, so that whoever looks for a part of the window finds the one that counts
  old.replaceWith(next); next.after(old); old.inert = true; old.classList.add('was'); Object.assign(old.style, { left: `${left}px`, top: `${top}px`, width: `${width}px`, height: `${height}px` });
  under.set(next, below); void wipe(next, { ms, wait, tight: true }).then(() => { below.forEach((e) => e.remove()); under.set(next, []); });
}

/** The bar of a list that is longer than its place: the program's own, led by the list. Answers with what measures it again */
export function bar(roll: HTMLElement, thumb: HTMLElement) {
  const set = () => { const { scrollHeight: all, clientHeight: seen, scrollTop: y } = roll, high = Math.max(24, (seen * seen) / all), more = all > seen + 1; thumb.style.visibility = more ? '' : 'hidden'; if (more) Object.assign(thumb.style, { top: `${roll.offsetTop}px`, height: `${high}px`, transform: `translateY(${((y / (all - seen)) * (seen - high)).toFixed(1)}px)` }); };
  roll.addEventListener('scroll', set, { passive: true }); return set;
}

/* One Escape for all the windows of a page: it is for the one that has the focus, else for the one where something was opened last. Whoever types elsewhere on the page keeps it */
interface Room { app: HTMLElement; shut: () => void }
const rooms: Room[] = [], typing = (e: Element | null) => !!e?.closest('input, textarea, select, [contenteditable]');
const listen = () => document.addEventListener('keydown', (e) => {
  if (e.key !== 'Escape' || e.defaultPrevented || !rooms.length) return;
  const at = document.activeElement, own = rooms.find((r) => r.app.contains(at)); if (!own && (typing(at) || document.querySelector('dialog[open]'))) return;
  e.preventDefault(); (own ?? rooms[rooms.length - 1]).shut();
});
let listens = false;

const SETTINGS = ['appearance', 'downloads', 'access', 'shortcuts'], CARD = '.a-dialog, .pa-box, .sg-card', LANDS = 330;
interface Rect { x: number; y: number; w: number; h: number }

export function doors(app: HTMLElement, house: House) {
  const open: Layer[] = [], going = new Set<Layer>(); let turn = 0, smoke: { e: HTMLElement; way?: Animation; on: boolean } | undefined;
  if (!listens) { listens = true; listen(); }
  const can = (e: Element | null | undefined, what: 'open' | 'do', v: string, name = '') => { if (!(e instanceof HTMLElement)) return; e.dataset[what] = v; e.setAttribute('role', 'button'); e.tabIndex = 0; if (name) e.setAttribute('aria-label', name); };
  const mark = (root: Element) => DOORS.forEach(([where, sign, view, name]) => root.querySelectorAll(where).forEach((e) => { if (!sign || icon(e, sign)) can(e, 'open', view, name); }));
  /** Where something stands, in the window's own pixels */
  const at = (r: DOMRect): Rect => { const a = app.getBoundingClientRect(), z = a.width / app.offsetWidth || 1; return { x: (r.left - a.left) / z, y: (r.top - a.top) / z, w: r.width / z, h: r.height / z }; }, place = (e: Element) => at(e.getBoundingClientRect());
  const words = (e: Element) => { const r = document.createRange(); r.selectNodeContents(e); return at(r.getBoundingClientRect()); };

  /* ---- what is open ---- */
  /** The smoke is one for all dialogs, so it stays when one takes the place of another */
  const veil = () => {
    const on = open.length > 0 && !open[open.length - 1].whole; if (on === !!smoke?.on) return;
    if (smoke) smoke.on = on;
    else { const e = document.createElement('i'); e.className = 'a-veil'; app.append(e); smoke = { e, on, way: still.matches ? undefined : e.animate({ opacity: [0, 1] }, { duration: 180, easing: 'ease-out', fill: 'backwards' }) }; if (smoke.way) smoke.way.onfinish = () => { if (smoke && !smoke.on) { smoke.e.remove(); smoke = undefined; } }; return; }
    if (smoke.way && !still.matches) play(smoke.way, on); else if (!on) { smoke.e.remove(); smoke = undefined; }
  };
  /** Only what lies on top can be reached. Settings lights its gear while it is open */
  const behind = () => {
    const top = open[open.length - 1]; for (const c of app.children) (c as HTMLElement).inert = top ? c !== top.box : c.matches('.goes, .a-fold');
    app.querySelectorAll('.a-tool[data-open="appearance"]').forEach((g) => { const on = !!top && SETTINGS.includes(top.view); if (g.classList.contains('on') !== on) { g.classList.toggle('on', on); g.innerHTML = ic('settings', 16, on); } });
    veil(); const i = rooms.findIndex((r) => r.app === app); if (i >= 0) rooms.splice(i, 1); if (top) rooms.push({ app, shut: () => shut() });
  };
  const leave = (l: Layer) => {
    const gone = () => { going.delete(l); l.box.remove(); };
    if (!l.way || still.matches || !(Number(l.way.currentTime) > 0) || l.box.matches('.unseen')) return gone();
    // its size may be another one by now
    if (!l.whole && !l.rest) { l.way = come(l)!; for (const a of [l.way, ...l.rest!]) a.currentTime = Number(a.effect!.getComputedTiming().endTime) - .1; }
    going.add(l); l.box.classList.add('goes'); l.way.onfinish = gone; play(l.way, false); l.rest?.forEach((a) => play(a, false));
  };
  /** The focus goes back to what opened it. Whoever used the mouse does not see a frame around it, and the seconds go on (beat.ts) */
  const home = ({ by, keys }: Layer) => { if (by?.isConnected) by.focus({ preventScroll: true, focusVisible: !!keys } as FocusOptions); };
  function shut(keys = false) { const l = open.pop(); if (!l) return; turn++; const had = l.box.contains(document.activeElement); l.keys ||= keys; leave(l); behind(); if (had) home(l); }

  /** A dialog grows out of what was pressed, as far as that lies beside it from its edge; a whole window comes from the top */
  const come = (l: Layer) => {
    if (still.matches) return;
    // it is painted before it sets off, where nobody sees it: otherwise that would take as long as all of its way
    if (l.whole) { const a = l.box.animate({ clipPath: ['inset(0 0 100% 0)', 'inset(0 0 0 0)'] }, { duration: 240, easing: snap, fill: 'backwards' }); a.pause(); a.currentTime = 240; l.box.classList.add('unseen'); let n = 0, was = 0; const wait = (now: number) => { if (n++ < 3 || (now - was > 30 && n < 24)) { was = now; requestAnimationFrame(wait); return; } l.box.classList.remove('unseen'); if (a.playState === 'paused' && a.playbackRate > 0) { a.currentTime = 0; a.play(); } }; requestAnimationFrame(wait); return a; }
    const card = l.box.querySelector(CARD); if (!card) return; const d = place(card), o = l.by?.isConnected ? place(l.by) : { x: d.x + d.w / 2, y: d.y, w: 0, h: 0 }, px = (v: number, max: number) => `${clamp(v, 0, max).toFixed(1)}px`;
    const from = [o.y - d.y, d.x + d.w - o.x - o.w, d.y + d.h - o.y - o.h, o.x - d.x], how: KeyframeAnimationOptions = { duration: l.view === 'palette' ? 180 : 230, easing: 'cubic-bezier(.3,.6,.2,1)', fill: 'backwards' }, cut = (by: number) => ({ clipPath: [`inset(${from.map((v, i) => px(v - by, i % 2 ? d.w : d.h)).join(' ')} round 13px)`, `inset(${-by}px round 13px)`] });
    // the edge that it has at rest goes with it while it grows, and its shadow comes under it
    const [dark, rim] = ['a-dark', 'a-rim'].map((c) => { const e = document.createElement('i'); e.className = c; Object.assign(e.style, { left: `${d.x}px`, top: `${d.y}px`, width: `${d.w}px`, height: `${d.h}px` }); card.before(e); return e; });
    l.rest = [rim.animate(cut(0), how), dark.animate({ opacity: [0, 0, 1] }, how)]; l.still = () => { rim.remove(); dark.remove(); l.rest = undefined; }; const a = card.animate(cut(-1), how); a.onfinish = l.still; return a;
  };
  function put(l: Layer, { by, keys, hand }: How) {
    // one dialog takes the place of another; whole windows lie on one another
    while (open.length && !open[open.length - 1].whole) leave(open.pop()!);
    l.by = by; l.keys = keys; open.push(l);
    if (going.delete(l)) { l.box.classList.remove('goes'); l.way!.onfinish = l.still ?? null; play(l.way!, true); l.rest?.forEach((a) => play(a, true)); } else { app.append(l.box); l.way = come(l); }
    behind();
    // our own pointer (hero.ts) takes the focus from nobody
    const first = () => ['input', '.df .main[data-do]', '.sg-nav .sg-on[data-do]', '[data-do]'].map((q) => l.box.querySelector<HTMLElement>(q)).find((e) => e) ?? l.box;
    if (keys) first().focus({ preventScroll: true }); else if (hand) (matchMedia('(hover: hover)').matches && l.box.querySelector('input') || l.box).focus({ preventScroll: true });
  }
  interface How { by?: HTMLElement; keys?: boolean; hand?: boolean }

  /** Everything a view needs before it is seen: its page, its pictures (decoded, or they would come in one by one), and what makes it answer */
  const live = { palette: () => import('./views/palette.live'), settings: () => import('./views/settings.live') };
  const warmed = new Set<string>(), warm = (view: string) => { if (warmed.has(view)) return; warmed.add(view); void get(view).then((p) => p.querySelectorAll('img').forEach((i) => { new Image().src = i.src; })).catch(() => {}); if (view === 'palette') void live.palette(); else if (SETTINGS.includes(view)) void live.settings(); };
  const own = (nodes: Iterable<Node>) => { const f = document.createDocumentFragment(); for (const n of nodes) f.append(document.importNode(n, true)); if (!icons.at) f.querySelectorAll('use').forEach((u) => u.setAttribute('href', u.getAttribute('href')!.replace(/^[^#]+/, ''))); return f; };
  async function make(view: string, row?: string): Promise<Layer | undefined> {
    const page = await get(view).catch(() => undefined); if (!page) return;
    const over = page.querySelector('.a-over, .sg-over'), whole = !over, box = document.createElement('div'), $$ = (q: string) => box.querySelectorAll<HTMLElement>(q), l: Layer = { view, box, whole };
    box.className = `a-layer${whole ? ' whole' : ''}`; box.dataset.of = view; box.tabIndex = -1; box.append(own(over ? [over] : page.childNodes));
    if (whole) { mark(box); $$('.a-tab[data-tab="torrents"], .a-seg:has(+ .chips) > :first-child, .rq-face:first-child').forEach((e) => can(e, 'do', 'shut')); }
    else {
      box.setAttribute('role', 'dialog'); box.setAttribute('aria-label', $$('.dh .t, .sg-h')[0]?.textContent ?? 'Commands');
      can($$('.dh > i, .sg-head .x')[0], 'do', 'shut', 'Close'); $$('.df .a-dbtn').forEach((e) => can(e, 'do', view === 'gate' && e.matches('.main') ? 'get' : 'shut'));
      $$('.gt-files > div:not(.dir)').forEach((e) => can(e, 'do', 'tick')); $$('.gt-head > span').forEach((e, i) => can(e, 'do', i ? 'none' : 'every')); $$('.acts > .rf-only').forEach((e) => can(e, 'do', 'take', 'Download this torrent'));
      // what the files weigh together, by the program's own figure: each of them is rounded
      if (view === 'gate') box.dataset.k = String(mb(box.querySelector('.df .sum')!.textContent!.split(',').slice(1).join('.')) / files(box).reduce((a, f) => a + (f.on ? f.mb : 0), 0));
      if (view === 'palette') l.again = (await live.palette()).commands(box, house, (o, keys) => obey(o, { by: l.by, keys, hand: !keys }));
      if (SETTINGS.includes(view)) { $$('.sg-item[data-page]').forEach((e) => can(e, 'do', 'page')); (await live.settings()).settings(box, app, can, row); }
    }
    const pictures = [...box.querySelectorAll('img')]; pictures.forEach((i) => { i.loading = 'eager'; i.decoding = 'sync'; });
    if (pictures.length) await Promise.race([Promise.all(pictures.map((i) => i.decode().catch(() => {}))), new Promise((done) => setTimeout(done, 1500))]);
    return l;
  }
  async function show(view: string, how: How, row?: string) {
    // what is already there, under the commands
    if (open.filter((l) => l.whole).pop()?.view === view) { while (!open[open.length - 1].whole) shut(); return; }
    const me = ++turn, back = [...going].find((l) => l.view === view && !row); if (back) { back.again?.(); return put(back, how); }
    const l = await make(view, row); if (l && me === turn && app.isConnected) put(l, how);
  }
  /** Another page of Settings is laid over the one before */
  async function page(e: HTMLElement, row?: string) {
    const l = open[open.length - 1], view = e.dataset.page!, me = ++turn; if (l.view === view) return; const from = await get(view).catch(() => undefined), next = from && (own([from.querySelector('.sg-pane')!]).firstElementChild as HTMLElement); if (!next || me !== turn) return;
    l.view = view; l.box.querySelectorAll<HTMLElement>('.sg-nav .sg-item').forEach((i) => { const on = i === e, use = i.querySelector('use')!; i.classList.toggle('sg-on', on); use.setAttribute('href', use.getAttribute('href')!.replace(/#[if]-/, on ? '#f-' : '#i-')); });
    can(next.querySelector('.sg-head .x'), 'do', 'shut', 'Close'); lay(l.box.querySelector<HTMLElement>('.sg-pane')!, next); (await live.settings()).settings(l.box, app, can, row);
  }
  /** What a line of the commands does */
  function obey(o: Order, how: How) {
    if (o.view) return void show(o.view, how, o.row);
    shut(); if (o.act) house.act(o.act); if (o.theme) void live.settings().then((s) => s.cycle(app));
    if (o.pick) { while (open.length) shut(); house.pick(o.pick); }
  }

  /* ---- the dialog that adds a torrent ---- */
  /** Its files: what is ticked, and how much that is */
  const files = (box: Element) => [...box.querySelectorAll<HTMLElement>('.gt-files > div:not(.dir)')].map((e) => ({ e, name: e.querySelector('.a-check > :last-child')?.textContent ?? '', on: !!e.querySelector('.a-tick.on'), mb: mb(e.querySelector('small')?.textContent ?? '') }));
  const flip = (row: Element, on: boolean, some = false) => { const t = row.querySelector('.a-tick')!; t.classList.toggle('on', on || some); t.innerHTML = on ? ic('check', 12) : some ? ic('minus', 12) : ''; };
  const count = (box: Element) => {
    const all = files(box), on = all.filter((f) => f.on), sum = on.reduce((a, f) => a + f.mb, 0) * +(box as HTMLElement).dataset.k!, whole = on.length === all.length;
    box.querySelectorAll('.gt-files > .dir').forEach((d) => { flip(d, whole, on.length > 0 && !whole); d.querySelector('small')!.textContent = size(sum); });
    box.querySelector('.df .sum')!.textContent = `${on.length} of ${all.length} files, ${size(sum)}`; const go = box.querySelector<HTMLElement>('.df .main, .df .off')!; go.classList.toggle('main', on.length > 0); go.classList.toggle('off', !on.length); return sum;
  };
  /** Download: the others have made room by now, and the dialog folds into the line that is new. It closes until only its name is left, which comes to lie on the name of the line, and then runs off it */
  function fold(card: HTMLElement, line: HTMLElement) {
    const W = app.offsetWidth, H = app.offsetHeight, d = place(card), r = place(line), t = words(card.querySelector('.dh .t')!), n = words(line.querySelector('.nm b, .nm > span:last-child')!), z = n.h / t.h, wait = 70, ms = LANDS - wait;
    const box = document.createElement('div'), make = (c: string, to: Element) => { const e = document.createElement('div'); e.className = c; to.append(e); return e; }, edge = ({ x, y, w, h }: Rect) => [y, W - x - w, H - y - h, x], a = edge(d), b = edge(r), first = line.matches(':first-child');
    // its lower edge is the quickest, and it gets as wide as the line only at the end
    const cut = (k: number[], by: number, round: string) => `inset(${a.map((v, i) => `${(v + (b[i] - v) * k[i] + by).toFixed(1)}px`).join(' ')} round ${round})`, steps = (by: number) => [{ clipPath: cut([0, 0, 0, 0], by, '14px 14px 14px 14px') }, { clipPath: cut([.5, .15, .82, .5], by * .7, '14px 14px 14px 14px'), offset: .5 }, { clipPath: cut([1, 1, 1, 1], 0, first ? '15px 15px 0px 0px' : '0px 0px 0px 0px') }], how: KeyframeAnimationOptions = { duration: ms, delay: wait, easing: 'cubic-bezier(.45,0,.15,1)', fill: 'both' };
    box.className = 'a-fold'; box.inert = true; const dark = make('a-fold-dark', box), rim = make('a-fold-rim', box), face = make('a-fold-face', box); Object.assign(dark.style, { left: `${d.x}px`, top: `${d.y}px`, width: `${d.w}px`, height: `${d.h}px` }); Object.assign(card.style, { left: `${d.x}px`, top: `${d.y}px`, width: `${d.w}px`, height: `${d.h}px` }); app.append(box); face.append(card);
    dark.animate({ opacity: [1, 0] }, { duration: 110, delay: wait, fill: 'both' }); rim.animate(steps(0), how); face.animate(steps(1), how); face.animate({ backgroundColor: ['var(--surface)', getComputedStyle(line).backgroundColor] }, how); card.querySelector('.dh > i')?.animate({ transform: ['none', 'scale(0)'] }, { duration: 90, delay: wait, fill: 'both' });
    card.animate({ transform: ['none', `translate(${(n.x - d.x - z * (t.x - d.x)).toFixed(2)}px, ${(n.y - d.y - z * (t.y - d.y)).toFixed(2)}px) scale(${z.toFixed(4)})`] }, how);
    line.animate({ visibility: ['hidden', 'hidden'] }, { duration: LANDS }); box.animate({ clipPath: [`inset(0px 0px 0px ${r.x}px)`, `inset(0px 0px 0px ${r.x + r.w}px)`] }, { duration: 170, delay: LANDS, easing: 'cubic-bezier(.35,0,.4,1)', fill: 'forwards' }).onfinish = () => box.remove();
  }
  function take(l: Layer) {
    const sum = count(l.box), had = l.box.contains(document.activeElement); if (!sum) return; const card = l.box.querySelector<HTMLElement>(CARD)!, quick = still.matches, name = card.querySelector('.dh .t')!.textContent!, of = files(l.box).map((f): [string, number, boolean] => [f.name, f.mb, f.on]); l.way?.finish();
    turn++; open.pop(); while (open.length) leave(open.pop()!); const line = house.add({ name, size: size(sum), files: of }, quick ? 0 : LANDS); if (!quick && line) fold(card, line); l.box.remove(); behind(); if (had) home(l);
  }

  function act(e: HTMLElement, keys: boolean) {
    const l = open[open.length - 1], { box } = l, what = e.dataset.do;
    if (what === 'shut') return shut(keys); if (what === 'get') return take(l); if (what === 'page') return void page(e);
    // what the page Appearance has to do with (views/settings.live.ts)
    if (what === 'set' || what === 'undo' || what === 'jump') return void e.dispatchEvent(new CustomEvent(what, { bubbles: true }));
    if (what === 'tick') { flip(e, !e.querySelector('.a-tick.on')); return void count(box); }
    if (what === 'every' || what === 'none') { files(box).forEach((f) => flip(f.e, what === 'every')); return void count(box); }
    if (what === 'take') { const row = e.closest('.rf-table > div, .rf-roll > div')!, name = row.querySelector('b')!; house.add({ name: name.innerHTML.replace(/<br\s*\/?>/g, ' ').replace(/&amp;/g, '&'), size: size(mb(row.children[1].textContent ?? '')) }); e.innerHTML = ic('check'); delete e.dataset.do; e.removeAttribute('role'); e.removeAttribute('tabindex'); }
  }

  mark(app); let down: EventTarget | null = null;
  const press = (t: Element, keys: boolean, hand = true) => { const d = t.closest<HTMLElement>('[data-open]'), a = t.closest<HTMLElement>('[data-do]'); if (d) void show(d.dataset.open!, { by: d, keys, hand }); else if (a) act(a, keys); };
  app.addEventListener('pointerover', (e) => { const d = (e.target as Element).closest<HTMLElement>('[data-open], [data-page]'); if (d) warm(d.dataset.open ?? d.dataset.page!); });
  app.addEventListener('pointerdown', (e) => { down = e.target; });
  app.addEventListener('click', (e) => { const t = e.target as Element; if (t.matches('.a-over, .sg-over')) { if (!e.isTrusted || down === t) shut(); } else press(t, false, e.isTrusted); });
  app.addEventListener('keydown', (e) => {
    const t = e.target as HTMLElement; if (e.key !== 'Enter' && e.key !== ' ') return;
    // Enter in a dialog where nothing is chosen is its main button
    if (t.matches('[data-open], [data-do]')) { e.preventDefault(); press(t, true); } else if (e.key === 'Enter' && t.matches('.a-layer')) { const main = t.querySelector<HTMLElement>('.df .main[data-do]'); if (main) { e.preventDefault(); press(main, true); } }
  });
}
