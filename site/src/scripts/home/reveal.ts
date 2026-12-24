// What comes when the visitor gets to it for the first time (home-motion.css says how). Only what lay below the screen when the page was loaded waits, so nothing that can be read goes away again;
// and it only waits once this script is here, so without it everything is there. What somebody has jumped over is simply there too.
import { t } from '../../i18n/t';
import { $, $$, still } from '../util';

const there = (e: Element) => e.classList.remove('waits');
export function reveal() {
  const sign = $('#sign svg'), index = $('.foot-index'); if (still.matches) return;
  const watch = (part: number) => { const o = new IntersectionObserver((r) => { for (const e of r) if (e.isIntersecting) { o.unobserve(e.target); if (e.boundingClientRect.bottom < 0) there(e.target); else e.target.classList.replace('waits', 'comes'); } }, { rootMargin: `1000000px 0px -${part}% 0px` }); return o; };
  // now: a card, or there would be a hole where it stands
  const at: Record<string, IntersectionObserver> = { '': watch(10), late: watch(14), now: watch(2) }; index.setAttribute('data-come', '');
  $$<HTMLElement>('[data-come]').forEach((e) => { if (e.getBoundingClientRect().top < innerHeight) return; e.classList.add('waits'); at[e.dataset.come!].observe(e); });
  // whoever is taken to a place by a link finds it whole
  document.addEventListener('click', (e) => { const a = (e.target as Element).closest<HTMLAnchorElement>('a[href*="#"]'), to = a && a.pathname === location.pathname && a.hash.length > 1 && document.getElementById(a.hash.slice(1)); if (to) [to, ...$$('.waits', to)].forEach(there); });
  if (sign.getBoundingClientRect().top >= innerHeight) { sign.classList.add('waits'); const o = new IntersectionObserver((r) => { if (!r[r.length - 1].isIntersecting) return; o.disconnect(); strike(sign); }, { threshold: .7 }); o.observe(sign); }
}

/** The name at the foot: its letters come up, the bolt strikes in between them, and they feel it, the near ones first */
function strike(sign: HTMLElement) {
  const HIT = 780, pull = $<SVGGElement>('.pull', sign), bolt = $<SVGPathElement>('path', pull), all: Animation[] = []; there(sign); sign.classList.add('struck');
  const play = (e: Element, k: Keyframe[], o: KeyframeAnimationOptions) => all.push(e.animate(k, { fill: 'backwards', ...o }));
  $$<SVGPathElement>('.letter', sign).forEach((l, i) => {
    const near = Math.abs(i - 3.5), way = i < 4 ? -1 : 1, push = Math.max(0, 7 - near * 1.15);
    play(l, [{ transform: 'translateY(125%)' }, { transform: 'none' }], { duration: 640, delay: i * 14, easing: 'cubic-bezier(.16,1,.3,1)' });
    l.animate([{ transform: 'none' }, { transform: `translate(${(way * push).toFixed(1)}px, ${(-push * .55).toFixed(1)}px) rotate(${(way * push * .32).toFixed(2)}deg)`, easing: 'cubic-bezier(.3,0,.2,1)' }, { transform: `translate(${(way * -push * .16).toFixed(1)}px, 0px)` }, { transform: 'none' }], { duration: 560, delay: HIT + near * 26, easing: 'cubic-bezier(.1,.7,.3,1)' });
  });
  play(pull, [{ opacity: 0 }, { opacity: 0, offset: .999 }, { opacity: 1 }], { duration: HIT - 260 }); play(pull, [{ transform: 'translateY(-420%)' }, { transform: 'none' }], { duration: 260, delay: HIT - 260, easing: 'cubic-bezier(.55,0,1,.6)' });
  play(bolt, [{ fill: '#e4f21a' }, { fill: '#e4f21a', offset: .45 }, { fill: getComputedStyle(bolt).fill }], { duration: 620, delay: HIT - 260 });
  Promise.all(all.map((a) => a.finished)).then(() => sign.classList.remove('struck')).catch(() => {});
  // from the first touch on the letters are the visitor's (core.ts)
  sign.addEventListener('pointerdown', () => all.forEach((a) => a.cancel()), { capture: true, once: true });
}

/** What to do with the file, in a line at the foot of the screen: the first start is where people get stuck */
const next: Record<string, () => [say: string, more: string]> = {
  windows: () => [t('It is on its way. If Windows stops it, press More info, then Run anyway.'), t('See it drawn')],
  mac: () => [t('It is on its way. macOS stops the first start: press Open Anyway in System Settings, Privacy & Security.'), t('See it drawn')],
  linux: () => [t('It is on its way. Allow it to run in its properties, and leave it in a folder where it can stay.'), t('See it drawn')],
};
let tip: HTMLElement | undefined, timer = 0;
const leave = () => { const gone = tip; tip = undefined; clearTimeout(timer); if (gone) { gone.classList.add('leaving'); setTimeout(() => gone.remove(), still.matches ? 0 : 240); } };
function guide(os: string, more: string) {
  leave(); const [say, see] = next[os](), box = document.createElement('div'); box.className = 'tip'; box.setAttribute('role', 'status'); box.innerHTML = '<span></span><a></a><button type="button"></button>';
  const [a, b, c] = box.children as unknown as [HTMLElement, HTMLAnchorElement, HTMLButtonElement]; a.textContent = say; b.textContent = see; b.href = more; c.textContent = t('Close'); c.addEventListener('click', leave); document.body.append(box); tip = box; timer = window.setTimeout(leave, 20000);
}

/** A solid button fills from where the pointer came in and empties to where it left. A press on a download lets its sign fall, as the file does, a line runs through the button, and what comes next is said below */
export function buttons(root: ParentNode = document) {
  $$('.btn.solid, .files > li > .btn', root).forEach((b) => {
    const at = (e: PointerEvent) => { const r = b.getBoundingClientRect(); b.style.setProperty('--x', `${e.clientX - r.left}px`); b.style.setProperty('--y', `${e.clientY - r.top}px`); };
    b.addEventListener('pointerenter', at); b.addEventListener('pointerleave', at);
  });
  const more = $<HTMLAnchorElement>('.head-get').href;
  $$('.get [data-for], .files > li', root).forEach((e) => {
    const sign = $('svg', e), a = e.matches('a') ? e : $('.btn', e), word = $('span', a), was = word.textContent!; let back = 0;
    a.addEventListener('click', () => {
      guide(e.dataset.for!, `${more}#start`); clearTimeout(back); word.textContent = t('On its way'); a.classList.add('sent'); back = window.setTimeout(() => { word.textContent = was; a.classList.remove('sent'); }, 3600); if (still.matches) return;
      sign.animate({ transform: ['none', 'translateY(260%)', 'translateY(-260%)', 'none'], offset: [0, .42, .421, 1], easing: ['cubic-bezier(.6,0,.9,.4)', 'step-end', 'cubic-bezier(.1,.7,.2,1.15)'] }, 720);
      const run = document.createElement('i'); run.className = 'btn-run'; run.setAttribute('aria-hidden', 'true'); a.append(run); run.animate({ transform: ['scaleX(0)', 'scaleX(1)'] }, { duration: 1000, easing: 'cubic-bezier(.3,0,.2,1)', fill: 'forwards' }).finished.then(() => run.animate({ opacity: [1, 0] }, { duration: 260, fill: 'forwards' }).finished).then(() => run.remove()).catch(() => run.remove());
    });
  });
}
