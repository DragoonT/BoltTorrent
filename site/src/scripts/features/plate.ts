// The plate: the window with numbers to its parts. A number and a line of the list light the same place. The window itself answers (app/live.ts):
// while the pointer is in it, the marker steps aside. The cross closes it, as in the program, and leaves a way back.
import { H, W, looks, placed, type LookId } from '../../data/features-parts';
import { fill } from '../../app/lazy';
import { lang } from '../../i18n/t';
import { $, $$, narrow, still } from '../util';

type Print = 'light' | 'dark';
const sheet = (): Print => (document.documentElement.dataset.theme === 'night' ? 'dark' : 'light');
const pc = (v: number, of: number) => `${(v / of) * 100}%`;

export function plate(root: HTMLElement) {
  const fig = $('.fx-plate', root), win = $('.fx-win', root), mark = $('.fx-mark', root), shut = $('.fx-shut', root);
  const wins = $$('.fx-pics .win', root), lists = $$('.fx-parts', root), calls = $$('.fx-calls', root);
  const of = (set: HTMLElement[], id: string) => set.find((e) => e.dataset.look === id)!;
  let look: LookId = 'tablo', side: Print = sheet(), turn = 0;
  const at: Record<LookId, number> = { tablo: 0, classic: 0 };

  /* The window: the new one is laid over the old one from the top. Light and dark are the same window, so a copy of it stays below for a moment. */
  async function picture() {
    const me = ++turn, next = wins.find((w) => w.dataset.view === look)!, old = wins.find((w) => w.classList.contains('on'))!;
    await fill(next).catch(() => {}); if (me !== turn) return;
    const app = $('.app', next), below = next === old ? (old.cloneNode(true) as HTMLElement) : old;
    const land = () => { if (below !== old) below.remove(); if (me !== turn) return; wins.forEach((w) => { w.classList.toggle('on', w === next); w.classList.remove('over'); w.inert = w !== next; }); };
    if (next === old && app.dataset.side === side) { below.remove(); return land(); }
    if (still.matches) { app.dataset.side = side; fig.dataset.side = side; return land(); }
    mark.classList.remove('lit'); if (below !== old) { below.setAttribute('aria-hidden', 'true'); below.inert = true; next.before(below); }
    app.dataset.side = side; fig.dataset.side = side; next.classList.add('on', 'over');
    await next.animate({ clipPath: ['inset(0 0 100% 0)', 'inset(0)'] }, { duration: 260, easing: 'cubic-bezier(.3,0,.1,1)' }).finished.catch(() => {});
    land(); if (me === turn && !win.matches(':hover')) light();
  }

  /* The marker, and on a phone the part of the picture that is shown */
  function light(lit = true) {
    const [x0, y0, x1, y1] = placed(looks.find((l) => l.id === look)!.parts[at[look]], lang === 'ru').box;
    mark.classList.remove('lit');
    mark.style.left = pc(x0, W); mark.style.top = pc(y0, H); mark.style.width = pc(x1 - x0, W); mark.style.height = pc(y1 - y0, H);
    void mark.offsetWidth; if (lit) mark.classList.add('lit');
    // the part fills most of a small frame, but the picture never leaves it
    const fw = fig.clientWidth || 1, fh = fig.clientHeight || 1, base = fw / W, tall = fh / (H * base);
    const s = Math.min(2.6, Math.max(tall, Math.min(0.86 / ((x1 - x0) / W), (0.86 * tall) / ((y1 - y0) / H))));
    const hold = (mid: number, view: number) => Math.min(Math.max(mid * s - view / 2, 0), s - view);
    win.style.setProperty('--s', String(s)); win.style.setProperty('--x', `${-hold((x0 + x1) / 2 / W, 1) * 100}%`); win.style.setProperty('--y', `${-hold((y0 + y1) / 2 / H, tall) * 100}%`);
  }
  function part(k: number, focus = false) {
    const rows = $$('li', of(lists, look)), same = k === at[look] && mark.classList.contains('lit');
    at[look] = k;
    rows.forEach((r, i) => { const b = $('button', r); r.classList.toggle('on', i === k); b.setAttribute('aria-expanded', String(i === k)); b.tabIndex = i === k ? 0 : -1; if (focus && i === k) b.focus(); });
    $$('.num', of(calls, look)).forEach((n, i) => n.classList.toggle('on', i === k));
    if (!same) light();
    // on a phone the picture stays at the top: the chosen line must not hide under it
    if (!same && narrow.matches) { const top = rows[k].getBoundingClientRect().top - fig.getBoundingClientRect().bottom; if (top < 12) scrollBy({ top: top - 12, behavior: 'instant' }); }
  }
  function show(l: LookId) {
    look = l; root.dataset.look = l;
    [lists, calls].forEach((set) => set.forEach((e) => e.classList.toggle('on', e.dataset.look === l)));
    if (still.matches) mark.classList.remove('lit'); // nothing lights it again after the picture then
    part(at[l]); picture();
  }
  function print(s: Print) { side = s; $<HTMLInputElement>(`#fx-side input[value=${s}]`, root).checked = true; picture(); }

  /* Pointing. A pointer that only passes over a part does not light it. */
  let wait = 0;
  const hear = (e: HTMLElement, k: number) => {
    e.addEventListener('pointerenter', (v) => { if (v.pointerType === 'mouse') { clearTimeout(wait); wait = window.setTimeout(() => part(k), 70); } });
    e.addEventListener('pointerleave', () => clearTimeout(wait));
    e.addEventListener('click', () => { clearTimeout(wait); part(k); });
  };
  for (const set of calls) $$('[data-k]', set).forEach((e) => hear(e, +e.dataset.k!));
  for (const set of lists) {
    const rows = $$('li', set);
    rows.forEach((r, i) => {
      hear(r, i);
      $('button', r).addEventListener('focus', () => part(i));
      $('button', r).addEventListener('keydown', (e) => {
        const d = ({ ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 } as Record<string, number>)[e.key];
        const to = d ? (i + d + rows.length) % rows.length : e.key === 'Home' ? 0 : e.key === 'End' ? rows.length - 1 : -1;
        if (to >= 0) { e.preventDefault(); part(to, true); }
      });
    });
  }
  $('#fx-look', root).addEventListener('change', (e) => show((e.target as HTMLInputElement).value as LookId));
  $('#fx-side', root).addEventListener('change', (e) => print((e.target as HTMLInputElement).value as Print));
  addEventListener('side', () => print(sheet()));
  // the window has a button for its own light, and the switch above follows it
  for (const w of wins) new MutationObserver(() => { const s = $('.app', w)?.dataset.side as Print | undefined; if (s && s !== side && w.classList.contains('on')) { side = s; fig.dataset.side = s; $<HTMLInputElement>(`#fx-side input[value=${s}]`, root).checked = true; } }).observe(w, { subtree: true, attributes: true, attributeFilter: ['data-side'] });
  win.addEventListener('pointerenter', (e) => { if (e.pointerType === 'mouse') { clearTimeout(wait); mark.classList.remove('lit'); } });

  /* The cross */
  $('.x', root).addEventListener('click', () => { fig.classList.add('closed'); shut.hidden = false; $('button', shut).focus({ preventScroll: true }); });
  const open = () => { fig.classList.remove('closed'); shut.hidden = true; light(); };
  $('button', shut).addEventListener('click', () => { open(); $('.x', root).focus({ preventScroll: true }); });
  $('.fx-text', root).addEventListener('click', () => { if (!shut.hidden) open(); }); // whoever asks for a part wants to see the window

  /* The opening: the numbers come, then the marker takes the first part */
  $<HTMLInputElement>(`#fx-side input[value=${side}]`, root).checked = true;
  $('.app', wins[0]).dataset.side = side; fig.dataset.side = side;
  $$('.num', of(calls, look))[0].classList.add('on');
  root.classList.add('ready');
  light(false); setTimeout(light, still.matches ? 0 : 900);
  let w = innerWidth; addEventListener('resize', () => { if (innerWidth !== w) { w = innerWidth; light(); } });
}
