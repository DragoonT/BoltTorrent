// What comes when the visitor gets to it for the first time (home-motion.css says how). Only what lay below the screen when the page was loaded waits, so nothing that can be read goes away again;
// and it only waits once this script is here, so without it everything is there.
import { $, $$, still } from '../util';

export function reveal() {
  const sign = $('#sign svg'); sign.setAttribute('data-come', 'now'); if (still.matches) return;
  const watch = (part: number) => { const o = new IntersectionObserver((r) => { for (const e of r) if (e.isIntersecting) { o.unobserve(e.target); e.target.classList.replace('waits', 'comes'); } }, { rootMargin: `0px 0px -${part}% 0px` }); return o; };
  // late: it is large and comes from below, so it has to be seen to a good part first. now: a card, or there would be a hole where it stands; and what is at the very end cannot come any higher
  const at: Record<string, IntersectionObserver> = { '': watch(12), late: watch(38), now: watch(2) };
  $$<HTMLElement>('[data-come]').forEach((e) => { if (e.getBoundingClientRect().top < innerHeight) return; e.classList.add('waits'); at[e.dataset.come!].observe(e); });
  // the mark of the bolt is the last thing: once it is in, the letters are the visitor's (core.ts)
  sign.addEventListener('pointerdown', () => sign.classList.remove('comes'), { capture: true });
}

/** A solid button fills from where the pointer came in and empties to where it left. A press on a download lets its sign fall, as the file does. */
export function buttons(root: ParentNode = document) {
  $$('.btn.solid, .files > li > .btn', root).forEach((b) => {
    const at = (e: PointerEvent) => { const r = b.getBoundingClientRect(); b.style.setProperty('--x', `${e.clientX - r.left}px`); b.style.setProperty('--y', `${e.clientY - r.top}px`); };
    b.addEventListener('pointerenter', at); b.addEventListener('pointerleave', at);
  });
  $$('.get [data-for], .files > li', root).forEach((e) => { const sign = $('svg', e), a = e.matches('a') ? e : $('.btn', e); a.addEventListener('click', () => { if (!still.matches) sign.animate({ transform: ['none', 'translateY(260%)', 'translateY(-260%)', 'none'], offset: [0, .42, .421, 1], easing: ['cubic-bezier(.6,0,.9,.4)', 'step-end', 'cubic-bezier(.1,.7,.2,1.15)'] }, 720); }); });
}
