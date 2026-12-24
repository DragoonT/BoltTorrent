// A window that lives lets a second pass in each second, while somebody can see it. After four minutes without a hand on it, it stands still.
import { $, onScreen } from '../util';

const REST = 240;
export function beat(stage: HTMLElement, second: () => void, wait = 0) {
  let on = false, left = REST, timer = 0;
  // whoever walks it by keys is not talked over
  const set = () => { clearInterval(timer); if (on && !document.hidden) timer = window.setInterval(() => { if (!$(':focus-visible', stage) && left-- > 0) second(); }, 1000); };
  setTimeout(() => onScreen(stage, (v) => { on = v; set(); }), wait); document.addEventListener('visibilitychange', set); stage.addEventListener('pointerdown', () => { left = REST; });
}
