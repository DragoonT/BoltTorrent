// Global motion: runs once on the client, before the first page. Everything a page needs hooks in through onPage().
import { gsap } from 'gsap';
import { ease, setTransition } from '../engine';
import { setupHome } from './home';
import { setupPage } from './page';
import { setupPagemap } from './pagemap';
import { setupSwarm } from './swarm';

export function setupMotion() {
  // The next page arrives like everything here: in strips, out of order, until the screen is whole.
  const strips = (c: HTMLElement) => gsap.utils.toArray<HTMLElement>('i', c);
  const side = (flip: number) => (i: number) => ((i + flip) % 2 ? '0% 50%' : '100% 50%');
  const say = () => { const s = document.querySelector('[data-map-state]'); if (s) s.textContent = 'Fetching the next page'; };
  setTransition({
    leave: (c) => gsap.timeline()
      .call(say)
      .set(c, { autoAlpha: 1 })
      .set(strips(c), { transformOrigin: side(0) })
      .fromTo(strips(c), { scaleX: 0 }, { scaleX: 1, duration: 0.5, ease: ease.inOut, stagger: { each: 0.014, from: 'random' } }),
    enter: (c) => gsap.timeline()
      .set(strips(c), { transformOrigin: side(1) })
      .to(strips(c), { scaleX: 0, duration: 0.55, ease: ease.inOut, stagger: { each: 0.014, from: 'random' } })
      .set(c, { autoAlpha: 0 }),
  });
  setupPagemap();
  setupHome();
  setupPage();
  setupSwarm(); // last: it reads what the others prepared
}
