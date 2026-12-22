// The home page: the two looks, the list with its screen, the switch of the VPN, the counter of copies, the awards.
import { gsap } from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import type { AnimationItem } from 'lottie-web';
import { onPage, prefersReducedMotion } from '../engine';
import { swarm } from './swarm';

/** A picture uncovered by strips that run in from the left and the right in turns: the clip of the coming picture. */
function strips(p: number, rows = 8) {
  const e = gsap.parseEase('expo.inOut');
  const at = (r: number) => e(gsap.utils.clamp(0, 1, p * 1.6 - (((r * 5) % rows) / rows) * 0.6)) * 100;
  const left: string[] = [], right: string[] = [];
  for (let r = 0; r < rows; r++) {
    const x = at(r), y0 = (r / rows) * 100, y1 = ((r + 1) / rows) * 100;
    // odd rows open from the right, so their left edge moves; even rows from the left
    left.push(`${r % 2 ? 100 - x : 0}% ${y0}%`, `${r % 2 ? 100 - x : 0}% ${y1}%`);
    right.unshift(`${r % 2 ? 100 : x}% ${y1}%`, `${r % 2 ? 100 : x}% ${y0}%`);
  }
  return `polygon(${[...left, ...right].join(',')})`;
}

export function setupHome() {
  // Two looks, two themes: the picture on show follows the choice; with motion the strips change it piece by piece.
  onPage(() => {
    const pick = document.querySelector<HTMLFormElement>('[data-looks]');
    if (!pick) return;
    const shots = new Map([...document.querySelectorAll<HTMLImageElement>('[data-shot]')].map((i) => [i.dataset.shot!, i]));
    const box = pick.parentElement!.querySelector<HTMLElement>('.shot')!;
    let asked = '';
    const show = () => {
      const data = new FormData(pick);
      const name = `${data.get('look')}-${data.get('theme')}`;
      pick.dataset.look = String(data.get('look'));
      asked = name;
      const img = shots.get(name)!;
      const go = () => {
        if (asked !== name) return;
        shots.forEach((i) => i.classList.toggle('is-shown', i === img));
        swarm.show(img);
      };
      if (img.complete && img.naturalWidth) return go();
      img.loading = 'eager';
      img.addEventListener('load', go, { once: true });
    };
    box.classList.add('is-picked');
    pick.addEventListener('change', show);
    show();
    // fetch the other three once the window is near
    ScrollTrigger.create({ trigger: box, start: 'top 150%', once: true, onEnter: () => shots.forEach((i) => { i.loading = 'eager'; }) });
  });

  // The list of the day: the row in the middle of the screen decides which picture stands beside it.
  onPage(() => {
    const rows = [...document.querySelectorAll<HTMLElement>('[data-day]')];
    if (!rows.length) return;
    const screens = new Map([...document.querySelectorAll<HTMLImageElement>('[data-screen]')].map((i) => [i.dataset.screen!, i]));
    let now = rows[0], top = 1;
    const open = (row: HTMLElement) => {
      if (row === now) return;
      now = row;
      rows.forEach((r) => r.classList.toggle('is-on', r === row));
      const img = screens.get(row.dataset.day!)!;
      img.style.zIndex = String(++top);
      if (prefersReducedMotion()) { screens.forEach((i) => i.classList.toggle('is-on', i === img)); return; }
      img.classList.add('is-on');
      const state = { p: 0 };
      gsap.killTweensOf(img);
      gsap.set(img, { clipPath: strips(0) });
      gsap.to(state, { p: 1, duration: 0.95, ease: 'none', onUpdate: () => { img.style.clipPath = strips(state.p); }, onComplete: () => { img.style.clipPath = 'none'; } });
    };
    rows.forEach((row) => {
      ScrollTrigger.create({ trigger: row, start: 'top 52%', end: 'bottom 52%', onToggle: (s) => { if (s.isActive) open(row); } });
    });
  });

  onPage(() => {
    const button = document.querySelector<HTMLButtonElement>('[data-vpn]');
    const state = document.querySelector<HTMLElement>('[data-vpn-state]');
    if (!button || !state) return;
    swarm.vpn = true;
    const stage = button.closest<HTMLElement>('.vpn')!;
    const flip = () => {
      swarm.vpn = !swarm.vpn;
      button.setAttribute('aria-checked', String(swarm.vpn));
      stage.classList.toggle('is-off', !swarm.vpn);
      state.textContent = (swarm.vpn ? state.dataset.on : state.dataset.off) ?? '';
    };
    button.addEventListener('click', flip);
  });

  // 1 to 10,000 copies: the number grows ten times with each shape, and the letters narrow so that it still fits its measure.
  onPage(() => {
    const track = document.querySelector<HTMLElement>('[data-grow]');
    const count = document.querySelector<HTMLElement>('[data-grow-count]');
    const name = document.querySelector<HTMLElement>('[data-grow-name]');
    if (!track || !count || !name || prefersReducedMotion()) return;
    const ranks = [...track.querySelectorAll<HTMLElement>('.grow__ranks li')];
    const steps = [...track.querySelectorAll<HTMLElement>('[data-from][data-to]')].map((e) => [+e.dataset.from!, +e.dataset.to!]);
    const line = count.parentElement!;
    let shown = -1, rank = 0;
    const set = (p: number) => {
      const q = steps.reduce((s, [a, b]) => s + gsap.utils.clamp(0, 1, (p - a) / (b - a)), 0); // 0..4, the power of ten
      const n = Math.round(Math.pow(10, q));
      if (n === shown) return;
      shown = n;
      count.textContent = n.toLocaleString('en-US');
      line.style.setProperty('--wdth', `${(125 - 63 * Math.min(1, q / 3.7)).toFixed(1)}%`);
      const r = Math.min(ranks.length - 1, Math.floor(q + 0.02));
      if (r === rank) return;
      rank = r;
      ranks.forEach((el, i) => el.classList.toggle('is-on', i <= r));
      name.textContent = ranks[r].querySelector('span')!.textContent;
    };
    ScrollTrigger.create({ trigger: track, start: 'top top', end: 'bottom bottom', onUpdate: (s) => set(s.progress), onRefresh: (s) => set(s.progress) });
  });

  // The awards play once when they come into view, and again under the pointer or a tap.
  onPage(() => {
    const cards = [...document.querySelectorAll<HTMLElement>('[data-award]')];
    if (!cards.length || prefersReducedMotion() || !('DecompressionStream' in window)) return;
    const playing = new Map<HTMLElement, AnimationItem>();
    let alive = true;
    const load = async (card: HTMLElement) => {
      const [{ default: lottie }, res] = await Promise.all([
        import('lottie-web/build/player/lottie_light'),
        fetch(`/trophies/${card.dataset.award}.tgs`),
      ]);
      if (!res.ok || !res.body) throw new Error(`award ${card.dataset.award}: ${res.status}`);
      const data = await new Response(res.body.pipeThrough(new DecompressionStream('gzip'))).json();
      if (!alive) return;
      const box = card.querySelector<HTMLElement>('.wall__pic')!;
      const holder = document.createElement('div');
      box.append(holder);
      const anim = lottie.loadAnimation({ container: holder, renderer: 'svg', loop: false, autoplay: false, animationData: data });
      playing.set(card, anim);
      const play = () => { if (anim.isPaused) { anim.goToAndPlay(0, true); } };
      card.addEventListener('pointerenter', play);
      card.addEventListener('click', play);
      await new Promise<void>((ok) => { if (anim.isLoaded) ok(); else anim.addEventListener('DOMLoaded', () => ok()); });
      box.classList.add('is-alive');
      play();
    };
    const seen = new IntersectionObserver((all) => all.forEach((e) => {
      if (!e.isIntersecting) return;
      seen.unobserve(e.target);
      load(e.target as HTMLElement).catch(() => { /* the still picture stays */ });
    }), { threshold: 0.45 });
    cards.forEach((c) => seen.observe(c));
    return () => { alive = false; seen.disconnect(); playing.forEach((a) => a.destroy()); playing.clear(); };
  });
}
