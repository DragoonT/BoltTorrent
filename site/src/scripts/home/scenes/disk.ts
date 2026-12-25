// A drive fills up. The downloads run towards the mark of 2 GB and stop there by themselves; room is made, and by themselves they go on. The button is the visitor's: it fills the drive and makes room again.
//  .2 to 1.2 it fills · 1.2 both stop · 2.3 the button is pressed · 2.4 there is room, and they go on
import { lang, t } from '../../../i18n/t';
import { $, $$, clamp, mover, narrow, still, wake } from '../../util';
import type { Scene } from '../acts';
import type { Way } from '../pointer';
import { figure, lerp, smooth, spring, tap, thud } from '../time';

const ALL = 32, ROOM = 16, STOP = 2, FULL = 1.2, PRESS = 2.3, LONG = 3.9;
export function disk(card: HTMLElement, taken: () => void): Scene {
  const bar = $('.dk-bar', card), used = $('.dk-used', card), free = $('[data-free]', card), button = $<HTMLButtonElement>('.dk-do', card), word = $('span', button), rows = $$('.dk-row', card).map((e) => ({ e, say: figure($('[data-say]', e)), part: $('.dk-part i', e), from: 0 }));
  rows.forEach((r) => { r.from = new DOMMatrix(getComputedStyle(r.part).transform).a; }); let clock = 0, room = ROOM, runs = 0, stopped = false, at = -9;
  const gb = (n: number) => { const s = n.toFixed(1); return lang === 'ru' ? `${s.replace('.', ',')} ГБ` : lang === 'pt' || lang === 'hu' ? `${s.replace('.', ',')} GB` : `${s} GB`; };
  /** left: how much is free; halt: they stand still since that moment */
  function paint(left: number, halt: boolean, now: number) {
    if (halt !== stopped) { stopped = halt; at = now; } room = left; used.style.transform = `scaleX(${(1 - left / ALL).toFixed(4)})`; const s = gb(left); if (free.textContent !== s) free.textContent = s;
    card.classList.toggle('dk-full', halt); bar.style.transform = halt ? `translateX(${thud(now, at, 0, 5).toFixed(2)}px)` : '';
    rows.forEach((r, i) => { const mine = now > at + i * .09 ? halt : !halt; r.e.classList.toggle('dk-off', mine); r.say(mine ? t('paused, the drive is nearly full') : t('downloading'), now, still.matches); r.part.style.transform = `scaleX(${clamp(r.from + runs * (.012 - i * .004)).toFixed(4)})`; });
  }
  /* The visitor's own hand: full is where it goes */
  let mine = false, full = false, from = ROOM, q = 1;
  const label = () => { word.textContent = full ? t('Make room') : t('Fill the drive'); };
  mover((dt) => { if (!mine || (q >= 1 && clock - at > 1.4)) return false; clock += dt; q = still.matches ? 1 : Math.min(1, q + dt / (full ? .8 : .35)); const left = full ? lerp(from, STOP, q) : lerp(from, ROOM, smooth(q)); if (full && q < 1) runs += dt; paint(left, full && q >= 1, clock); return true; });
  button.addEventListener('click', (e) => { if (!e.isTrusted) return; if (!mine) { mine = true; taken(); } full = !full; from = room; q = 0; label(); wake(); });
  const scene: Scene = ({ point, far, at: spot }) => {
    const base = clock + 10, [x, y] = spot(button, .6, .6), way: Way = [[PRESS - 1.1, ...far(.9, 1.1)], [PRESS - .12, x, y, .85, .14], [PRESS + 1.3, ...far(1.05, 1.1), .85, -.18]]; stopped = false; at = -9; runs = 0;
    return { long: LONG, draw(s) {
      clock = base + s; runs = Math.min(s, FULL) + Math.max(0, s - PRESS - .1); const left = s < FULL ? lerp(4.6, STOP, clamp((s - .2) / (FULL - .2))) : s < PRESS + .06 ? STOP : lerp(STOP, ROOM, Math.min(1, spring(s - PRESS - .06, 1.5, 1)));
      paint(left, s >= FULL && s < PRESS + .1, clock); word.textContent = s < PRESS + .5 ? t('Make room') : t('Fill the drive'); button.style.scale = String(1 - .06 * tap(s, PRESS)); if (!narrow.matches) point(s, way, [PRESS]);
    }, end() { button.style.scale = ''; if (!mine) { full = false; label(); paint(ROOM, false, clock); } } };
  };
  scene.opens = .6; scene.stays = scene.once = true; scene.until = 3; return scene;
}
