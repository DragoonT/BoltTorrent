// The page Appearance in a window that answers (views/settings/appearance.rs): a press on a theme, an accent, the corners or the height of the rows is there at once in the whole window, in front and behind, and Undo takes it back.
// A theme is nothing but the variables at the top of app.css; the tiles of the page have those of every theme (views/settings.ts). What needs the program itself, such as its fonts, stands there and cannot be pressed.
import { accents, blend, inkOn, pair } from '../../data/accents';
import { still } from '../../scripts/util';
import { bar } from '../doors';
import { ic } from '../kit';
import { get } from '../lazy';

const L = (en: string, ru: string) => (document.documentElement.lang === 'ru' ? ru : en);
type Side = 'dark' | 'light'; type Css = Record<string, string>;
interface Theme { side: Side; name: string; css: Css }
/** Light or dark, or as the system has it ('': as the page has it); which theme is picked for each of them; the accent, if it is not the theme's own */
interface Look { mode: Side | 'auto' | ''; dark: number; light: number; accent: string; density: string; corners: string }
interface Wears { is: Look; before?: Look; themes: Theme[]; classic: boolean; /** Tells the open page what has changed */ told?: () => void }
const all = new WeakMap<HTMLElement, Wears>(), CORNERS: Record<string, number> = { rounded: 1, soft: .55, square: .2 }, system = matchMedia('(prefers-color-scheme: dark)');
const sideOf = ({ mode }: Look): Side => (mode === 'auto' ? (system.matches ? 'dark' : 'light') : mode || (document.documentElement.dataset.theme === 'night' ? 'dark' : 'light')), themeOf = ({ is, themes }: Wears, side = sideOf(is), n = is[side]) => themes.filter((t) => t.side === side)[n];

/** The colours of a theme with an accent on it (theme/palette.rs, accent) */
function dress({ side, css }: Theme, accent: string, classic: boolean): Css {
  if (!accent) return css; const dark = side === 'dark', { k, ink } = pair(accent, dark, { bg: css['--bg'], text: classic ? undefined : css['--text'] });
  return { ...css, '--k': k, '--k-ink': ink, '--select': k, ...(classic ? { '--sel': blend(k, css['--bg'], dark ? .16 : .11) } : { '--green': k }) };
}
const paint = (e: HTMLElement, css: Css, on = true) => Object.entries(css).forEach(([k, v]) => (on ? e.style.setProperty(k, v) : e.style.removeProperty(k)));
function wear(app: HTMLElement, w: Wears) {
  const { is, classic } = w, side = sideOf(is), t = themeOf(w);
  // the first theme of each side is the one that app.css has
  paint(app, dress(t, is.accent, classic), !!(is[side] || is.accent)); if (is.mode) app.dataset.side = side;
  app.style.setProperty('--f', String(CORNERS[is.corners])); app.dataset.corners = is.corners; app.dataset.density = is.density; w.told?.();
}
/** What a window wears. Whoever turns it to its other side from outside (looks.ts, the sheet itself) finds the theme that is picked for that side */
async function wears(app: HTMLElement): Promise<Wears> {
  let w = all.get(app); if (w) return w; const classic = app.classList.contains('classic'), page = await get('appearance'); if ((w = all.get(app))) return w;
  const themes = [...page.querySelectorAll<HTMLElement>(`.${classic ? 'by-classic' : 'by-tablo'} > .g > .sg-theme`)].map((e): Theme => ({ side: e.dataset.themeOf as Side, name: e.querySelector('.n > span')!.textContent!, css: Object.fromEntries(e.querySelector('.pic')!.getAttribute('style')!.split(';').map((d) => [d.slice(0, d.indexOf(':')), d.slice(d.indexOf(':') + 1)])) }));
  const own: Wears = { is: { mode: (app.dataset.side as Side) ?? '', dark: 0, light: 0, accent: '', density: 'normal', corners: 'rounded' }, themes, classic }; all.set(app, own);
  new MutationObserver(() => { const now = app.dataset.side as Side | undefined; if (now && now !== sideOf(own.is)) { own.is = { ...own.is, mode: now }; wear(app, own); } }).observe(app, { attributeFilter: ['data-side'] });
  addEventListener('side', () => { if (!own.is.mode) wear(app, own); }); system.addEventListener('change', () => { if (own.is.mode === 'auto') wear(app, own); });
  return own;
}
/** The command: as the system, dark, light */
export async function cycle(app: HTMLElement) { const w = await wears(app), next = { auto: 'dark', dark: 'light', light: 'auto', '': sideOf(w.is) === 'dark' ? 'light' : 'dark' }[w.is.mode] as Look['mode']; w.is = { ...w.is, mode: next }; wear(app, w); }

/** Makes a page of Settings answer. can: what doors.ts makes pressable things with. row: the row that somebody looked for in the commands */
export async function settings(box: HTMLElement, app: HTMLElement, can: (e: Element | null | undefined, what: 'do', v: string, name?: string) => void, row = '') {
  const pane = box.querySelector<HTMLElement>('.sg-pane:not(.was)')!, $ = <E extends Element = HTMLElement>(q: string) => pane.querySelector<E>(q)!, $$ = (q: string) => [...pane.querySelectorAll<HTMLElement>(q)]; let find = (e: HTMLElement) => { void e; };
  if ($('.sg-mini')) {
    const w = await wears(app), page = $('.sg-page'), roll = document.createElement('div'); roll.className = 'sg-roll'; page.replaceWith(roll); roll.append(page); const thumb = bar(roll, $('.sg-thumb'));
    find = (e) => { roll.scrollTo({ top: Math.max(0, e.offsetTop - 28), behavior: still.matches ? 'instant' : 'smooth' }); };
    answer(pane, app, w, can, find); requestAnimationFrame(thumb);
  }
  if (!row) return; const e = $$('.sg-row, .sg-accent').find((r) => (r.querySelector('.t') ?? r.closest('.sg-group')!.querySelector('.sg-gh')!).textContent === row); if (!e) return;
  requestAnimationFrame(() => { find(e.matches('.sg-accent') ? e.closest<HTMLElement>('.sg-group')! : e); e.classList.add('lit'); setTimeout(() => e.classList.remove('lit'), 1600); });
}

function answer(pane: HTMLElement, app: HTMLElement, w: Wears, can: (e: Element | null | undefined, what: 'do', v: string, name?: string) => void, find: (e: HTMLElement) => void) {
  const $ = <E extends Element = HTMLElement>(q: string) => pane.querySelector<E>(q)!, $$ = (q: string) => [...pane.querySelectorAll<HTMLElement>(q)], look = w.classic ? '.by-classic' : '.by-tablo', mini = $(`.sg-mini${look}`), now = $('.sg-now'), how = $('.sg-how');
  const sets = new Map<HTMLElement, [name: string, change: (is: Look) => Look]>(), set = (e: HTMLElement, name: string, change: (is: Look) => Look) => { can(e, 'do', 'set'); sets.set(e, [name, change]); };
  // it is drawn in Tablo
  if (w.classic) { const [a, b] = $$('.sg-look'); a.classList.remove('sg-on'); b.classList.add('sg-on'); b.append(a.querySelector('.sg-badge')!); }
  // the drawn page has the choice between light and dark twice, for each of its sides; here it is one
  const mode = $('.sg-row .by-dark > [data-of="mode"]'), modes = [...mode.children] as HTMLElement[]; $('.sg-row .by-light').remove(); mode.parentElement!.replaceWith(mode); const of = (q: string) => [...$(`[data-of="${q}"]`).children] as HTMLElement[], title = (e: Element) => e.closest('.sg-row')!.querySelector('.t')!.textContent!;
  (['auto', 'dark', 'light'] as const).forEach((v, i) => set(modes[i], title(mode), (is) => ({ ...is, mode: v }))); ['compact', 'normal', 'roomy'].forEach((v, i) => set(of('density')[i], title(of('density')[i]), (is) => ({ ...is, density: v }))); ['rounded', 'soft', 'square'].forEach((v, i) => set(of('corners')[i], title(of('corners')[i]), (is) => ({ ...is, corners: v })));
  const tiles = (['dark', 'light'] as const).flatMap((side) => $$(`${look} [data-theme-of="${side}"]`).map((e, n) => { const t = themeOf(w, side, n); set(e, L(`theme “${t.name}”`, `тема «${t.name}»`), (is) => ({ ...is, [side]: n, mode: sideOf(is) === side ? is.mode : side })); return { e, side, n, t }; }));
  const own = $('.sg-own'), dyes = $$('.sg-dye').map((e, i) => { set(e, L(`accent “${accents[i].name}”`, `акцент «${e.title}»`), (is) => ({ ...is, accent: accents[i].hex })); e.setAttribute('aria-label', e.title); return e; }); set(own, L("the theme's own accent", 'акцент из темы'), (is) => ({ ...is, accent: '' }));
  const reset = $('.sg-aside u'), plain: Look = { mode: 'auto', dark: 0, light: 0, accent: '', density: 'normal', corners: 'rounded' }; set(reset, L('the appearance by default', 'оформление по умолчанию'), (is) => ({ ...plain, mode: is.mode }));

  /* a colour of one's own: six digits show at once, a short "#abc" counts once the field is left */
  const hex = $('.sg-hex'), drop = hex.querySelector<HTMLElement>('i')!, field = document.createElement('input'), hint = $('.sg-mix small'), says = hint.innerHTML; field.type = 'text'; field.placeholder = '#RRGGBB'; field.spellcheck = false; field.autocomplete = 'off'; field.setAttribute('aria-label', $('.sg-mix > span').textContent!); hex.querySelector('span')!.replaceWith(field);
  const colour = (s: string) => { const d = s.trim().replace(/^#/, '').toLowerCase(); return /^[0-9a-f]{6}$/.test(d) ? `#${d}` : /^[0-9a-f]{3}$/.test(d) ? `#${[...d].map((c) => c + c).join('')}` : ''; };
  const typed = (done: boolean) => {
    const s = field.value.trim(), d = s.replace(/^#/, ''), c = colour(s), bad = !!s && !c && (done || d.length > 6 || !/^[0-9a-f]*$/i.test(d)); hex.classList.toggle('bad', bad); if (bad) hint.textContent = L('A colour is written #RRGGBB, for example #FF5D8F.', 'Цвет записывается как #RRGGBB, например #FF5D8F.'); else if (hint.innerHTML !== says) hint.innerHTML = says;
    if (c && (d.length === 6 || done) && c !== w.is.accent) change($('.sg-mix > span').textContent!, (is) => ({ ...is, accent: c })); else if (done && !s) sync();
  };
  field.addEventListener('input', () => typed(false)); field.addEventListener('change', () => typed(true)); field.addEventListener('blur', () => typed(true)); hex.addEventListener('click', () => field.focus({ preventScroll: true }));

  const same = (a: Look, b: Look) => (Object.keys(a) as (keyof Look)[]).every((k) => a[k] === b[k]), press = (e: HTMLElement, on: boolean) => { e.classList.toggle('sg-on', on); e.setAttribute('aria-pressed', String(on)); };
  /** What the small window shows: what the pointer rests on, else what the large one wears */
  const show = (is: Look) => { const side = sideOf(is), t = themeOf(w, side, is[side]), tries = !same(is, w.is); paint(mini, dress(t, is.accent, w.classic)); now.textContent = `${w.classic ? 'Classic' : 'Tablo'} · ${t.name}`; now.classList.toggle('sg-tries', tries); how.textContent = tries ? 'How the window would look' : 'How the window looks'; };
  function sync() {
    const { is } = w, side = sideOf(is), t = themeOf(w); modes.forEach((e, i) => press(e, ['auto', 'dark', 'light'][i] === (is.mode || side))); of('density').forEach((e, i) => press(e, ['compact', 'normal', 'roomy'][i] === is.density)); of('corners').forEach((e, i) => press(e, ['rounded', 'soft', 'square'][i] === is.corners));
    for (const { e, side: s, n, t: theme } of tiles) { const on = is[s] === n, badge = e.querySelector('.sg-badge'); press(e, on); if (on && !badge) e.querySelector('.n')!.insertAdjacentHTML('beforeend', `<i class="sg-badge">${ic('check', 12)}</i>`); else if (!on) badge?.remove(); paint(e.querySelector<HTMLElement>('.pic')!, dress(theme, is.accent, w.classic)); }
    press(own, !is.accent); own.style.setProperty('--c', t.css['--k']); dyes.forEach((e, i) => { const on = accents[i].hex === is.accent, dot = e.querySelector('i')!; press(e, on); dot.innerHTML = on ? ic('check') : ''; dot.style.color = on ? inkOn(is.accent) : ''; });
    drop.style.background = is.accent; if (document.activeElement !== field) { field.value = is.accent.toUpperCase(); hex.classList.remove('bad'); if (hint.innerHTML !== says) hint.innerHTML = says; }
    // the rows that somebody has changed have a dot, as in the program
    for (const [e, on] of [[mode, is.mode !== 'auto'], [of('density')[0], is.density !== 'normal'], [of('corners')[0], is.corners !== 'rounded']] as const) { const at = e.closest('.sg-row')!.querySelector('.t')!, dot = at.querySelector(':scope > i'); if (on && !dot) at.append(document.createElement('i')); else if (!on) dot?.remove(); }
    const same_ = same({ ...is, mode: 'auto' }, plain); reset.classList.toggle('sg-idle', same_); if (same_) { reset.removeAttribute('data-do'); reset.removeAttribute('role'); reset.removeAttribute('tabindex'); } else can(reset, 'do', 'set'); show(is);
  }

  /* "Saved", with a way back, for six seconds */
  let toast: { e: HTMLElement; way?: Animation } | undefined, timer = 0;
  const go = () => { const t = toast; toast = undefined; clearTimeout(timer); if (!t) return; if (!t.way || still.matches) return t.e.remove(); t.e.inert = true; t.way.onfinish = () => t.e.remove(); t.way.playbackRate = -1.4; t.way.play(); };
  const saved = (name: string) => {
    clearTimeout(timer); timer = window.setTimeout(go, 6000); const text = L(`Saved: ${name}`, `Сохранено: ${name}`); if (toast) { toast.e.querySelector('span')!.textContent = text; return; }
    const e = document.createElement('div'); e.className = 'sg-toast'; e.setAttribute('role', 'status'); e.innerHTML = `${ic('circle-check')}<span></span><b>${L('Undo', 'Отменить')}</b>`; e.querySelector('span')!.textContent = text; can(e.querySelector('b'), 'do', 'undo'); $('.sg-body').append(e);
    toast = { e, way: still.matches ? undefined : e.animate({ transform: ['translate(-50%, 64px)', 'translate(-50%, 0px)'] }, { duration: 220, easing: 'cubic-bezier(.2,.8,.2,1)', fill: 'backwards' }) };
  };
  function change(name: string, to: (is: Look) => Look) { const next = to(w.is); if (same(next, w.is)) return; w.before = w.is; w.is = next; wear(app, w); saved(name); }

  w.told = sync; sync();
  pane.addEventListener('set', (e) => { const s = sets.get(e.target as HTMLElement); if (s) change(...s); }); pane.addEventListener('undo', () => { if (w.before) { w.is = w.before; wear(app, w); } go(); });
  $$('.sg-often b').forEach((e) => { can(e, 'do', 'jump'); const to = { text: 'text', density: 'density', motion: 'motion' }[e.dataset.jump!]; e.addEventListener('jump', () => find((to ? $(`[data-of="${to}"]`) : $('.sg-font')).closest<HTMLElement>('.sg-group')!)); });
  // resting on a theme or a colour tries it in the small window
  pane.addEventListener('pointerover', (e) => { const at = (e.target as Element).closest<HTMLElement>('.sg-theme, .sg-dye, .sg-own'), s = at && sets.get(at); show(s ? s[1](w.is) : w.is); }); pane.addEventListener('pointerleave', () => show(w.is));
}
