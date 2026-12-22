// Seven keys that lock each other, as on a tape deck. The pressed one shows its job in the real window. 1 to 7 on the keyboard press them too.
import { $, $$, onScreen, still } from '../util';

export function keys(root: HTMLElement) {
  const all = $$<HTMLButtonElement>('.key', root), panes = $$('.job', root), pics = $$('.job-pic', root);
  let now = 0, here = false;
  function press(i: number, focus = false) {
    if (i !== now) {
      const old = pics[now], pic = pics[i];
      all.forEach((b, k) => { b.setAttribute('aria-selected', String(k === i)); b.tabIndex = k === i ? 0 : -1; });
      panes.forEach((p, k) => { p.hidden = k !== i; });
      pics.forEach((p) => p.classList.remove('under'));
      old.classList.remove('on', 'lit'); old.classList.add('under'); pic.classList.add('on'); now = i;
      const light = () => { if (now === i) pic.classList.add('lit'); };
      const img = $$<HTMLImageElement>('img', pic).find((m) => getComputedStyle(m).display !== 'none');
      $$<HTMLImageElement>('img', pic).forEach((m) => { m.loading = 'eager'; });
      if (still.matches) light();
      else (img?.decode() ?? Promise.resolve()).catch(() => {}).then(() => pic.animate({ clipPath: ['inset(0 0 100% 0)', 'inset(0)'] }, { duration: 260, easing: 'cubic-bezier(.3,0,.1,1)' }).finished.then(light)).catch(light);
    }
    if (focus) all[i].focus();
  }
  all.forEach((b, i) => {
    b.addEventListener('click', () => press(i));
    b.addEventListener('keydown', (e) => { const d = ({ ArrowRight: 1, ArrowLeft: -1 } as Record<string, number>)[e.key]; if (d) { e.preventDefault(); press((i + d + all.length) % all.length, true); } });
  });
  onScreen($('.job-pics', root), (v) => { here = v; if (v) setTimeout(() => pics[now].classList.add('lit'), 300); }, '0px 0px -30% 0px');
  addEventListener('keydown', (e) => {
    if (!here || e.ctrlKey || e.metaKey || e.altKey || (e.target as Element).closest?.('input, textarea, select, dialog')) return;
    const n = +e.key; if (n >= 1 && n <= all.length) { press(n - 1); all[n - 1].classList.add('down'); setTimeout(() => all[n - 1].classList.remove('down'), 160); }
  });
}
