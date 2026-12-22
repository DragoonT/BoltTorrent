// The page as a torrent: its height is cut into 333 pieces, and a piece is yours once it stood on your screen.
// Jump over a part of the page and its pieces stay missing. The bar at the bottom, the row of 333 ticks and the mark at the end
// all read this map.
import { gsap } from 'gsap';
import { onPage, scrollState, scrollToTarget } from '../engine';
import { N } from '../lib/forms';

export const own = new Uint8Array(N);
let count = 0;
export const owned = () => count;

/** Faster than this (pixels a frame) nobody has seen the piece. */
const TOO_FAST = 170;

export function setupPagemap() {
  onPage(() => {
    own.fill(0);
    count = 0;
    const bar = document.querySelector<HTMLCanvasElement>('[data-map]');
    const status = document.querySelector<HTMLElement>('.status');
    const number = document.querySelector<HTMLElement>('[data-map-count]');
    const state = document.querySelector<HTMLElement>('[data-map-state]');
    const meter = document.querySelector<HTMLElement>('[data-map-meter]');
    const title = document.querySelector<HTMLElement>('[data-map-title]');
    const text = document.querySelector<HTMLElement>('[data-map-text]');
    const fetch = document.querySelector<HTMLButtonElement>('[data-map-fetch]');
    if (!bar || !status) return;
    const ctx = bar.getContext('2d')!;
    const fullText = text?.textContent ?? '';
    let height = 1, view = 1, stale = true, lastY = -1, landed = false;

    const measure = () => {
      // the footer is not a part of the torrent: the last piece lies at the end of [data-last]
      const last = document.querySelector<HTMLElement>('[data-last]');
      const footer = status.offsetHeight;
      height = last ? last.getBoundingClientRect().bottom + scrollY - footer * 1.5 : document.documentElement.scrollHeight - footer;
      view = innerHeight - status.offsetHeight;
      const dpr = Math.min(2, devicePixelRatio || 1);
      bar.width = Math.max(1, Math.round(bar.clientWidth * dpr));
      bar.height = Math.max(1, Math.round(bar.clientHeight * dpr));
      stale = true;
    };

    const paint = (y: number) => {
      const w = bar.width / N, h = bar.height;
      ctx.clearRect(0, 0, bar.width, h);
      ctx.fillStyle = '#3b3b41';
      for (let i = 0; i < N; i++) if (!own[i]) ctx.fillRect(i * w, h * 0.36, Math.max(0.6, w * 0.7), h * 0.28);
      ctx.fillStyle = '#E4F21A';
      for (let i = 0; i < N; ) {
        if (!own[i]) { i++; continue; }
        let j = i;
        while (j < N && own[j]) j++;
        ctx.fillRect(i * w, h * 0.2, (j - i) * w - w * 0.3, h * 0.6);
        i = j;
      }
      // where the screen stands now
      ctx.fillStyle = '#F4F4F5';
      ctx.fillRect(Math.min(1, y / height) * bar.width, 0, Math.max(2, (view / height) * bar.width), Math.max(1, h * 0.1));
    };

    const say = () => {
      const missing = N - count;
      if (number) number.textContent = String(count);
      meter?.setAttribute('aria-valuenow', String(count));
      meter?.setAttribute('aria-valuetext', `${count} of ${N} pieces`);
      if (state) state.textContent = missing ? 'Downloading this page' : 'Page complete';
      status.classList.toggle('is-complete', !missing);
      if (title) title.textContent = missing ? `${count} of ${N}.` : '333 of 333.';
      // pieces above the screen were skipped, those below are still to come
      const seenTo = own.lastIndexOf(1);
      let skipped = 0;
      for (let i = 0; i < seenTo; i++) if (!own[i]) skipped++;
      if (text) text.textContent = !missing ? fullText : skipped ? 'You skipped a part of the page, and its pieces are missing from the mark.' : 'Almost. The last pieces are just below.';
      if (fetch) {
        fetch.hidden = !skipped;
        const label = fetch.querySelector('span');
        if (label) label.textContent = skipped === 1 ? 'Fetch the missing piece' : `Fetch the missing ${skipped}`;
      }
    };

    const tick = () => {
      const { velocity } = scrollState();
      const y = window.scrollY;
      if (y === lastY && !stale && !landed) return;
      const before = count;
      if (Math.abs(velocity) < TOO_FAST || Math.abs(y - lastY) < TOO_FAST) {
        const from = Math.max(0, Math.ceil((y / height) * N - 0.5));
        const to = Math.min(N - 1, Math.floor(((y + view + 2) / height) * N + 0.5));
        for (let i = from; i <= to; i++) if (!own[i]) { own[i] = 1; count++; }
        // a gap of a few pieces is narrower than the screen: it was seen in passing
        let gap = from - 1;
        while (gap >= 0 && !own[gap] && from - gap <= 5) gap--;
        if (gap >= 0 && own[gap]) for (let i = gap + 1; i < from; i++) { own[i] = 1; count++; }
        landed = false;
      } else landed = true; // flew past: where it comes to rest still counts
      lastY = y;
      if (count !== before || stale) say();
      stale = false;
      paint(y);
    };

    const jump = () => {
      const first = own.indexOf(0);
      if (first >= 0) scrollToTarget(Math.max(0, (first / N) * height - view * 0.3));
    };

    measure();
    const seen = new ResizeObserver(measure);
    seen.observe(document.body);
    addEventListener('resize', measure);
    fetch?.addEventListener('click', jump);
    gsap.ticker.add(tick);
    return () => {
      seen.disconnect();
      removeEventListener('resize', measure);
      gsap.ticker.remove(tick);
    };
  });
}
