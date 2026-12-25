// A series that comes by itself. The page with what one press needs, the press, and then nobody does anything any more: week by week an episode comes in at the top of the list and the others make room.
//  1.0 the button is pressed · 1.25 the list is there with the first one · 1.75, 2.15, 2.5, 2.8 and 3.05 the others · 3.5 the last of them, the new season, has its tick
import { fill } from '../../../app/lazy';
import { lang } from '../../../i18n/t';
import { $, $$, narrow } from '../../util';
import type { Scene } from '../acts';
import type { Way } from '../pointer';
import { Hand, io, out, spring, tap } from '../time';

const PRESS = 1, COME = [0, 1.75, 2.15, 2.5, 2.8, 3.05], HIGH = 56, LONG = 4.1;
export function episodes(card: HTMLElement): Scene {
  const hand = new Hand(); let built: Promise<void> | undefined, rows: HTMLElement[] = [], page!: HTMLElement, button!: HTMLElement;
  const ready = () => (built ??= (async () => { const win = $('.win', card); await fill(win); if (lang === 'ru') await import('../../../app/russian'); rows = $$('.ser-one', win); page = $('.ser-page', win); button = $('.a-dbtn', page); })());
  const draw = (t: number) => {
    // how many have come by now; the list stands so far above its place as there are some still to come
    const come = COME.reduce((a, T, i) => a + (i ? spring(t - T, 2.3, .82) : 0), 0), up = (rows.length - 1 - come) * HIGH;
    rows.forEach((r, i) => { const n = rows.length - 1 - i, next = COME[n + 1] ?? 3.5; hand.put(r, { y: -up }); hand.cls(r, 'ser-new', false); const lit = $$('.ser-lit', r)[0], k = io(t, next - .06, next + .22); hand.style(lit, 'clip-path', k <= 0 ? 'inset(0)' : k >= 1 ? 'inset(50%)' : `inset(${(16 * k).toFixed(1)}px calc(${(100 * k).toFixed(1)}% - ${(42 * k).toFixed(1)}px) ${(16 * k).toFixed(1)}px ${(18 * k).toFixed(1)}px round ${(12 * k).toFixed(1)}px)`); });
    const off = out(t, PRESS + .08, PRESS + .4); hand.style(page, 'visibility', off < 1 ? 'visible' : 'hidden'); hand.style(page, 'clip-path', `inset(0 0 ${(off * 100).toFixed(1)}% 0)`); hand.put(button, { s: 1 - .06 * tap(t, PRESS) });
  };
  const scene: Scene = ({ point, far, at }) => {
    draw(0); const [x, y] = at(button, .6, .6), way: Way = [[0, ...far(.9, 1.1)], [PRESS - .12, x, y, .8, .14], [PRESS + 1.1, ...far(1.05, 1.1), .8, -.18]];
    return { long: LONG, draw(t) { draw(t); if (!narrow.matches) point(t, way, [PRESS]); }, end: () => hand.back() };
  };
  scene.ready = ready; scene.opens = .6; scene.stays = scene.once = true; scene.until = 3.3; return scene;
}
