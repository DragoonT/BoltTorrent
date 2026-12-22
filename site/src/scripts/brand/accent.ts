// Ten accents, the ones of Settings, Appearance: the drawn windows take the one you pick, by the program's own rule.
import { pair } from '../../data/accents';
import { $, $$ } from '../util';

export function accent() {
  const box = $('#accent'), out = $('output', box);
  $$<HTMLInputElement>('input', box).forEach((i) => i.addEventListener('change', () => {
    $$('.b-bar .win[data-view="tablo"]').forEach((win) => {
      const { k, ink } = pair(i.value, win.dataset.side === 'dark');
      const app = $('.app', win); for (const [n, v] of [['--k', k], ['--k-ink', ink], ['--green', k], ['--select', k]]) app.style.setProperty(n, v);
    });
    out.textContent = i.dataset.name === 'Lime' ? 'Lime, its own' : i.dataset.name!;
  }));
}
