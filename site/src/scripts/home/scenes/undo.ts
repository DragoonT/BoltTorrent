// A torrent goes by mistake: its row is struck out of the list and the others close up. Two keys go down, and it strikes back into its place. The keys are the visitor's.
//  .5 it goes · 1.5 the keys go down · 1.6 it is back
import { t as say } from '../../../i18n/t';
import { $, $$, mover, still, wake } from '../../util';
import { shards } from '../../strike';
import type { Scene } from '../acts';
import { into, io, spring, tap, thud } from '../time';

const GONE = .5, KEYS = 1.5, LONG = 2.7;
export function undo(card: HTMLElement, taken: () => void): Scene {
  const rows = $$('.un-row', card), it = $('.un-it', card), told = $('.un-told', card), button = $<HTMLButtonElement>('.un-keys', card), keys = $$('kbd', button), n = rows.indexOf(it); let high = 0, flew = false;
  const measure = () => { high = rows[1].offsetTop - rows[0].offsetTop; }; new ResizeObserver(measure).observe(it); measure();
  /** g: seconds since it went; b: seconds since it was called back, below 0 not yet */
  function paint(g: number, b: number) {
    const away = b > 0 ? 1 - Math.min(1, b / .13) ** 2 : g > 0 ? into(g, 0, .26) : 0, shut = g > 0 ? spring(g - .16, 2.6, .85) : 0, open = b > 0 ? spring(b + .05, 3.4, .9) : 0;
    it.style.transform = away ? `translateX(${(away * 112).toFixed(2)}%)` : `translateX(${(-thud(b, .13, 0, 7)).toFixed(2)}px)`; it.style.visibility = away >= 1 ? 'hidden' : ''; it.classList.toggle('un-lit', b > 0 && b < .62);
    rows.forEach((r, i) => { if (i > n) r.style.transform = `translateY(${(-high * Math.max(0, shut - open)).toFixed(2)}px)`; else if (i < n) r.style.transform = `translateX(${(-thud(b, .13, 1, 4)).toFixed(2)}px)`; });
    const shown = io(g, .2, .4) * (1 - io(b, .05, .25)); told.style.transform = `translateY(${((1 - shown) * 240).toFixed(1)}%)`; if (b > .13 && !flew && !still.matches) { flew = true; const r = it.getBoundingClientRect(); if (r.width) shards(r.left + 3, r.top + r.height / 2, { n: 6, to: 180, wide: 150, far: 34, size: 10 }); } if (b <= 0) flew = false;
  }
  const press = (k: number) => keys.forEach((e, i) => { e.style.setProperty('--down', String(Math.max(0, k - i * .02))); });
  let mine = false, away = false, at = 9; mover((dt) => { if (!mine || at > 1.6) return false; at += dt; if (away) paint(at, -1); else paint(9, at); press(away ? 0 : tap(at, .06)); return true; });
  button.addEventListener('click', () => { if (!mine) { mine = true; taken(); } away = !away; at = still.matches ? 3 : 0; button.setAttribute('aria-label', away ? say('Bring it back') : say('Remove it and bring it back')); if (still.matches) paint(away ? 9 : 9, away ? -1 : 9); wake(); });
  const scene: Scene = () => ({ long: LONG, draw(s) { paint(s - GONE, s - KEYS - .06); press(tap(s, KEYS)); }, end() { if (!mine) { paint(9, 9); press(0); } } });
  scene.opens = .6; scene.stays = scene.once = true; scene.until = 2.1; return scene;
}
