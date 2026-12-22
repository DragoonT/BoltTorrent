// What every page has: the header that steps aside, the download buttons that know the system, copying, the feature filter.
import { onPage, onScroll } from '../engine';

function system(): 'windows' | 'mac' | 'any' {
  const nav = navigator as Navigator & { userAgentData?: { platform?: string; mobile?: boolean } };
  const p = `${nav.userAgentData?.platform ?? ''} ${nav.platform} ${nav.userAgent}`;
  if (nav.userAgentData?.mobile || /iPhone|iPad|Android|Mobile/i.test(p) || (/Mac/i.test(p) && nav.maxTouchPoints > 1)) return 'any';
  if (/Win/i.test(p)) return 'windows';
  if (/Mac/i.test(p)) return 'mac';
  return 'any';
}

export function setupPage() {
  onPage(() => {
    const head = document.querySelector<HTMLElement>('.head');
    if (!head) return;
    let last = scrollY, away = 0;
    const step = (y: number) => {
      const d = y - last;
      last = y;
      away = d > 0 ? Math.max(0, away) + d : Math.min(0, away) + d;
      head.classList.toggle('is-top', y < 40);
      if (y < 40) head.classList.remove('is-away');
      else if (away > 24) head.classList.add('is-away');
      else if (away < -24) head.classList.remove('is-away');
    };
    step(scrollY);
    const back = () => head.classList.remove('is-away');
    head.addEventListener('focusin', back);
    const off = onScroll(({ y }) => step(y));
    return () => { off(); head.removeEventListener('focusin', back); };
  });

  // The visitor's own system first; a phone is sent to the list of files.
  onPage(() => {
    const os = system();
    document.querySelectorAll<HTMLElement>('[data-get]').forEach((box) => {
      const all = [...box.querySelectorAll<HTMLElement>('[data-os]')];
      const mine = all.find((a) => a.dataset.os === os);
      if (!mine) return;
      if (os === 'any') all.forEach((a) => { a.hidden = a !== mine; });
      else all.forEach((a) => a.classList.toggle('btn--line', a !== mine));
      box.prepend(mine);
    });
    document.querySelectorAll<HTMLElement>('[data-system]').forEach((s) => { if (s.dataset.system === os) s.parentElement?.prepend(s); });
  });

  onPage(() => {
    const button = document.querySelector<HTMLButtonElement>('[data-copy]');
    const source = document.querySelector<HTMLElement>('[data-copy-text]');
    const label = button?.querySelector('span');
    if (!button || !source || !label) return;
    let timer = 0;
    const copy = async () => {
      try { await navigator.clipboard.writeText(source.textContent ?? ''); label.textContent = 'Copied'; }
      catch { getSelection()?.selectAllChildren(source); label.textContent = 'Selected'; }
      clearTimeout(timer);
      timer = window.setTimeout(() => { label.textContent = 'Copy'; }, 1800);
    };
    button.addEventListener('click', copy);
    return () => clearTimeout(timer);
  });

  onPage(() => {
    const input = document.querySelector<HTMLInputElement>('[data-filter-input]');
    if (!input) return;
    const groups = [...document.querySelectorAll<HTMLElement>('[data-filter-group]')].map((el) => ({
      el, title: el.querySelector('h2')!.textContent!.toLowerCase(), lines: [...el.querySelectorAll('li')].map((li) => ({ li, text: li.textContent! })),
    }));
    const count = document.querySelector<HTMLElement>('[data-filter-count]')!;
    const none = document.querySelector<HTMLElement>('[data-filter-none]')!;
    const total = groups.reduce((n, g) => n + g.lines.length, 0);
    const run = () => {
      const words = input.value.toLowerCase().split(/\s+/).filter(Boolean);
      let shown = 0;
      for (const g of groups) {
        let here = 0;
        for (const { li, text } of g.lines) {
          const low = text.toLowerCase();
          const hit = words.every((w) => low.includes(w) || g.title.includes(w));
          li.hidden = !hit;
          if (!hit) continue;
          here++;
          // mark the words that were found
          const spots = words.map((w) => [low.indexOf(w), w.length] as const).filter(([at]) => at >= 0).sort((a, b) => a[0] - b[0]);
          li.replaceChildren();
          let at = 0;
          for (const [from, len] of spots) {
            if (from < at) continue;
            li.append(text.slice(at, from));
            const m = document.createElement('mark');
            m.textContent = text.slice(from, from + len);
            li.append(m);
            at = from + len;
          }
          li.append(text.slice(at));
        }
        g.el.hidden = !here;
        shown += here;
      }
      count.textContent = words.length ? `${shown} of ${total} lines` : `${total} lines`;
      none.hidden = shown > 0;
    };
    input.addEventListener('input', run);
    if (input.value) run();
  });
}
