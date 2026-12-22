// The plate: the real window with numbers to its parts. A number, a line of the list and the part itself all light the same place.
// Three things in the picture work as they do in the program: the sun turns it over, the cross closes it, and DEMO explains itself.
import { H, W, looks, type LookId } from '../../data/features-parts';
import { $, $$, narrow, still } from '../util';

type Print = 'light' | 'dark';
const sheet = (): Print => (document.documentElement.dataset.theme === 'night' ? 'dark' : 'light');
const pc = (v: number, of: number) => `${(v / of) * 100}%`;

export function plate(root: HTMLElement) {
  const fig = $('.fx-plate', root), win = $('.fx-win', root), mark = $('.fx-mark', root), slip = $('.fx-slip', root), shut = $('.fx-shut', root);
  const imgs = $$<HTMLImageElement>('.fx-img', root), lists = $$('.fx-parts', root), calls = $$('.fx-calls', root);
  const of = (set: HTMLElement[], id: string) => set.find((e) => e.dataset.look === id)!;
  let look: LookId = 'tablo', side: Print = sheet(), turn = 0, slipT = 0;
  const at: Record<LookId, number> = { tablo: 0, classic: 0 };

  /* The picture: the new one is laid over the old one from the top */
  async function picture() {
    const me = ++turn, img = imgs.find((i) => i.dataset.look === look && i.dataset.s === side)!;
    if (img.classList.contains('on') && !imgs.some((i) => i !== img && i.classList.contains('on'))) return;
    img.loading = 'eager'; img.classList.add('on', 'over');
    const land = () => { if (me !== turn) return; imgs.forEach((i) => { i.classList.toggle('on', i === img); i.classList.remove('over'); }); fig.dataset.side = side; };
    if (still.matches) return land();
    mark.classList.remove('lit');
    img.style.visibility = 'hidden';
    await img.decode().catch(() => {});
    img.style.visibility = '';
    if (me !== turn) return;
    imgs.forEach((i) => i.classList.toggle('over', i === img));
    fig.dataset.side = side;
    await img.animate({ clipPath: ['inset(0 0 100% 0)', 'inset(0)'] }, { duration: 260, easing: 'cubic-bezier(.3,0,.1,1)' }).finished.catch(() => {});
    land(); if (me === turn) light();
  }

  /* The marker, and on a phone the part of the picture that is shown */
  function light(lit = true) {
    const [x0, y0, x1, y1] = looks.find((l) => l.id === look)!.parts[at[look]].box;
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
    say(''); part(at[l]); picture();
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

  /* What works in the picture */
  function say(t: string) { clearTimeout(slipT); slip.textContent = t; slip.classList.toggle('on', !!t); if (t) slipT = window.setTimeout(() => say(''), 9000); }
  $('.demo', root).addEventListener('click', () => say(slip.textContent ? '' : 'DEMO, because the torrents in it are made up. Start yours with --demo and you get this very list.'));
  $('.sun', root).addEventListener('click', () => print(side === 'light' ? 'dark' : 'light'));
  $('.x', root).addEventListener('click', () => { say(''); fig.classList.add('closed'); shut.hidden = false; $('button', shut).focus({ preventScroll: true }); });
  const open = () => { fig.classList.remove('closed'); shut.hidden = true; light(); };
  $('button', shut).addEventListener('click', () => { open(); $('.x', root).focus({ preventScroll: true }); });
  $('.fx-text', root).addEventListener('click', () => { if (!shut.hidden) open(); }); // whoever asks for a part wants to see the window

  /* The opening: the numbers come, then the marker takes the first part */
  $<HTMLInputElement>(`#fx-side input[value=${side}]`, root).checked = true;
  imgs.forEach((i) => i.classList.toggle('on', i.dataset.look === look && i.dataset.s === side)); fig.dataset.side = side;
  $$('.num', of(calls, look))[0].classList.add('on');
  root.classList.add('ready');
  light(false); setTimeout(light, still.matches ? 0 : 900);
  let w = innerWidth; addEventListener('resize', () => { if (innerWidth !== w) { w = innerWidth; light(); } });
}
