import { capital, count, join, t } from '../../i18n/t';
import { $, $$, lightMarks, onMac } from '../util';
import { rows } from '../../data/from-qbittorrent';
import { racks } from './racks';
import { parts } from './parts';

export function fromQbittorrent(root: HTMLElement) {
  const says = $('#fq-says', root), n = rows.length;
  const button = (k: string) => $<HTMLButtonElement>(`[data-do="${k}"]`, root), say = (words: string) => { if (says.textContent !== words) says.textContent = words; };
  let taken = 0; // how many the last press took
  const look = () => {
    const here = r.here(), full = here === n, stopped = r.anyStopped();
    button('over').hidden = button('stopped').hidden = full; button('start').hidden = !full || !stopped; button('again').hidden = !full;
    if (!full) say(here ? t('{count} came over. “Bring over” takes only what is not here yet.', { n: here, count: capital(count(here)) }) : t('Pull a row across, or bring the whole list.'));
    else say(join(taken > 0 && taken < n && t('It took the other {count}.', { n: taken, count: count(taken) }), stopped ? t('They are here and stopped, so you can look first.') : t('All six go on from where they stood.'), t('The left list has not noticed.')));
  };
  const r = racks($('.fq-fig', root), rows, (what, row) => { if (what === 'here') say(t('{name} is here already, so it is not added twice.', { name: row.name })); else look(); });
  const press = (k: string, fn: () => void, next: string) => button(k).addEventListener('click', () => { const had = document.activeElement === button(k); fn(); look(); if (had && button(k).hidden) button(next).focus({ preventScroll: true }); });
  press('over', () => { taken = n - r.here(); r.all(false); }, 'again');
  press('stopped', () => { taken = n - r.here(); r.all(true); }, 'start');
  press('start', () => { taken = 0; r.start(); }, 'again');
  press('again', () => { taken = 0; r.clear(); }, 'over');
  const chosen = () => $<HTMLInputElement>('[name=thing]:checked', root).value as Parameters<typeof r.mark>[0];
  $$('[name=thing]', root).forEach((i) => i.addEventListener('change', () => r.mark(chosen()))); r.mark(chosen());
  setTimeout(() => $('#fq-old').classList.add('lit'), 700);

  parts($('.fq-parts', root), $$('.fq-comes > div', root));
  if (onMac) $$('.fq-mod', root).forEach((k) => { k.textContent = '⌘'; });

  /* ---- the Classic window: a line of the list lights its place in the picture ---- */
  const same = $$<HTMLButtonElement>('.fq-same button', root), marks = $$('.fq-classic .mark', root);
  const show = (i: number) => { same.forEach((b, k) => b.setAttribute('aria-pressed', String(k === i))); marks.forEach((m, k) => m.classList.toggle('lit', k === i)); };
  same.forEach((b, i) => { b.addEventListener('click', () => show(i)); b.addEventListener('pointerenter', (e) => { if (e.pointerType === 'mouse') show(i); }); });

  /* ---- what to type into the other program ---- */
  const host = $('#fq-host', root), note = $('#fq-note', root), spots = $$('.fq-access .mark', root);
  const where = () => {
    const here = $<HTMLInputElement>('[name=where]:checked', root).value;
    host.innerHTML = here === 'here' ? '<code>127.0.0.1</code>' : t('The address of the computer BoltTorrent runs on, such as <code>192.168.1.20</code>');
    note.innerHTML = here === 'here' ? t('For this alone you can set <b>Listen on</b> to 127.0.0.1. Then no other computer can reach it.') : t('Leave <b>Listen on</b> at All addresses. Without <b>Use HTTPS</b> the password crosses your network in plain text, so keep it to a network you trust.');
    spots.forEach((m) => m.classList.toggle('lit', m.dataset.on!.split(' ').includes(here)));
  };
  $$('[name=where]', root).forEach((i) => i.addEventListener('change', where)); where();

  const o = new IntersectionObserver((r) => { for (const e of r) if (e.isIntersecting) { o.unobserve(e.target); setTimeout(() => $('.mark', e.target).classList.add('lit'), 400); } }, { threshold: 0.3 });
  o.observe($('.fq-server', root));
  lightMarks(root);
}
