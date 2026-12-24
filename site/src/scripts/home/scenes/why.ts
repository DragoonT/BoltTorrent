// Why is it slow? Something falls on the graph and presses it flat, and it does not say what it is: a plate with a question on it. The question becomes the answer, with a button beside it. Pressed, the plate opens like
// a lid and is gone, and the columns shoot up to where they could have been all the time. The visitor can press the button himself or lift the plate by hand: the download is as fast as he lets it be.
//  .3 it falls · .56 the graph is flat, 1.0 MB/s, 1 h 13 min · .9 the question becomes the answer · 2.6 the button is pressed · 3.1 the graph is full, 11.8 MB/s, 6 min
import { fill } from '../../../app/lazy';
import { lang } from '../../../i18n/t';
import { $, $$, clamp, mover, onScreen, still, wake } from '../../util';
import type { Scene } from '../acts';
import type { Way } from '../pointer';
import { Hand, hover, lerp, out, smooth, spring, tap, thud, type Steps } from '../time';

/** When the plate falls (and from where, if somebody held it), when it speaks, when it is thrown off. NEVER: not this time; AGO: it was so from the start */
interface Plan { falls: number; says: number; off: number; from?: number; was?: [speed: string, left: string] }
interface Column { ink: HTMLElement; gain: HTMLElement; could: number; x: number; dip: number }
const NEVER = 1e9, AGO = -9, FALL = .26, LET = .06, FULL = 11.8, REST = 4393; // the speed without the plate, MB/s, and the megabytes that are still to come
const LIES: Plan = { falls: AGO, says: AGO, off: NEVER }, FREE: Plan = { falls: NEVER, says: NEVER, off: AGO };
const dice = (i: number) => { const x = Math.sin(i * 127.1 + 11.7) * 43758.5453; return x - Math.floor(x); };

export function why(card: HTMLElement, taken: () => void): Scene {
  const hand = new Hand(), crop = $('.crop', card); let plan = LIES, now = 0, mine = false, held = 0, G = 0, W = 0, PW = 0, PH = 0, PX = 0, k = 1, say = (s: string) => s, built: Promise<void> | undefined;
  let head!: HTMLElement[], graph!: HTMLElement, plate!: HTMLElement, sign!: SVGElement, asks!: HTMLElement, words!: HTMLElement[], button!: HTMLButtonElement, press!: HTMLElement, speed!: HTMLElement, left!: HTMLElement, columns: Column[] = [];
  /** Where the visitor points in the graph, and how he holds the plate: how high, and where he took it */
  let at: [x: number, y: number] | undefined, grip: { y: number; from: number; side: number; last: number; fast: number } | undefined;

  const part = (to: Element, cls: string, text = '') => { const e = document.createElement('sc-part'); e.className = cls; e.textContent = text; e.setAttribute('aria-hidden', 'true'); to.prepend(e); return e; };
  const ready = () => (built ??= (async () => {
    const win = $('.win', card); if (lang === 'ru') { const { say: russian } = await import('../../../app/russian'); say = (s) => russian(s) ?? s; } await fill(win); const app = $('.app', win); graph = $('.sl-graph', app); plate = $('.sl-plate', graph); await document.fonts.load('400 14px "Inter app"', plate.textContent!).catch(() => {});
    sign = $<SVGElement>('.i', plate); button = $<HTMLButtonElement>('button', plate); speed = $('.sl-now b', app); left = $('.sl-left b', app); head = [$('.sl-now', app), $('.sl-name', app)]; held = +graph.style.getPropertyValue('--held');
    const says = $(':scope > span', plate); says.innerHTML = says.textContent!.trim().split(' ').map((w) => `<i>${w}</i>`).join(' '); words = $$('i', says); asks = part(plate, 'help-asks', '?'); press = part(button, 'help-ink');
    columns = $$(':scope > i', graph).map((e) => ({ ink: $('b', e), gain: part(e, 'help-gain'), could: +e.style.getPropertyValue('--v'), x: 0, dip: 0 }));
    app.inert = false; win.setAttribute('role', 'group'); crop.classList.add('help-on'); crop.tabIndex = -1;
    // by the keyboard: the button that has the focus is not pressed by the scene, and when it is gone the focus stays in the picture
    button.addEventListener('click', (e) => { off(); if (!e.detail) crop.focus({ preventScroll: true }); }); button.addEventListener('focus', () => { take(); if (plan.off > now) plan = { ...plan, off: NEVER }; });
    const measure = () => { G = graph.clientHeight; W = graph.clientWidth; PW = plate.offsetWidth; PH = plate.offsetHeight; PX = plate.offsetLeft + PW / 2; k = graph.getBoundingClientRect().width / W || 1; columns.forEach((c) => { const e = c.ink.parentElement!; c.x = e.offsetLeft + e.offsetWidth / 2; }); paint(now); };
    measure(); const o = new ResizeObserver(measure); o.observe(graph); o.observe(plate);
  })());

  /** The plate: how high its lower edge is over the ground, how far to the side, how it is turned. Nothing if it is not there */
  function lies(t: number): { y: number; x: number; r: number } | undefined {
    const low = held * G; if (grip) return { y: grip.y, x: 0, r: -4 * grip.side * clamp((grip.y - low) / 40) };
    const b = t - plan.off - LET, a = t - plan.falls; if (b > .7 || (a < 0 && t > plan.off) || (a < 0 && plan.off === AGO)) return;
    const high = plan.from ?? G + PH + 130, fall = plan.from === undefined ? FALL : Math.max(.08, FALL * Math.sqrt(clamp((high - low) / (G + PH + 130)))), f = clamp(a / fall), q = a - fall;
    let y = plan.off < NEVER && plan.from !== undefined ? high : f < 1 ? lerp(high, low, f * f) : low - 7 * Math.exp(-13 * q) * Math.sin(30 * q); const r = f < 1 && plan.from === undefined ? -5 * (1 - f * f) : 0;
    if (b <= 0) return { y: y - 3 * tap(t, plan.off) + 2 * hover(t, plan.off), x: 0, r };
    // the hand that pressed still holds its end, so it opens on the other one like a lid; then it goes
    const turned = 46 * smooth(b / .42), up = Math.max(0, b - .07); y += (PW / 2) * Math.sin((Math.min(turned, 30) * Math.PI) / 180) * .9 + 5200 * up * up; return { y, x: 260 * b + 1900 * up * up, r: turned };
  }
  const minutes = (m: number) => say(m < 60 ? `${Math.max(1, Math.floor(m))} min` : `${Math.floor(m / 60)} h ${Math.floor(m % 60)} min`), figures = (v: number): [string, string] => [say(v.toFixed(1)), minutes(REST / v / 60)];

  function paint(t: number) {
    if (!columns.length) return; const p = lies(t), low = held * G, b = t - plan.off - LET, base = plan.from ?? low, tan = p ? Math.tan((p.r * Math.PI) / 180) : 0;
    columns.forEach((c, i) => {
      // each wavers a little, as speeds do; and what is over it holds it down, the plate or the visitor's own pointer
      const could = clamp(c.could + (Math.sin(t * (1.7 + dice(i) * 1.6) + i * 1.9) - Math.sin(i * 1.9)) * .035, .3, 1) * G, s = c.x / W; let h = could, ink = could;
      if (p) h = Math.min(h, Math.max(0, p.y - (c.x - PX - p.x) * tan)); if (b > -LET && b < 2) h = Math.min(h, base + (could - base) * Math.max(0, spring(b - .02 - s * .13, 2.3, .55)));
      h -= c.dip; if (b > -LET && b < 2) ink = Math.min(h, lerp(base, h, smooth((b - .62 - s * .45) / .5))); else ink = h;
      hand.style(c.ink, 'transform', `translateY(${(G - ink).toFixed(2)}px)`); hand.style(c.gain, 'transform', `translateY(${(G - (ink < h - .5 ? h : 0)).toFixed(2)}px)`);
    });
    hand.style(plate, 'visibility', p ? 'visible' : 'hidden'); if (p) hand.style(plate, 'transform', `translate(${p.x.toFixed(2)}px, ${(low - p.y).toFixed(2)}px)${p.r ? ` rotate(${p.r.toFixed(2)}deg)` : ''}`);
    // the question goes to the place of the sign and is the sign, and out of it comes the sentence, as somebody says it
    const s = t - plan.says, go = smooth(s / .22), T = (i: number) => .2 + i * .045 + (i > 3 ? .09 : 0), end = T(words.length) + .05;
    hand.style(asks, 'visibility', s < .22 ? 'inherit' : 'hidden'); hand.put(asks, { x: lerp(PW / 2 - 21, -1, go), s: lerp(1, .5, go), sx: lerp(1, .5, go) * (1 - smooth((s - .12) / .1)) }); hand.style(sign, 'visibility', s < .22 ? 'hidden' : 'inherit'); hand.put(sign, { sx: out(s, .22, .34) });
    words.forEach((w, i) => { const f = out(s, T(i), T(i) + .2); hand.style(w, 'visibility', s < T(i) ? 'hidden' : 'inherit'); hand.put(w, { y: 9 * (1 - f) }); });
    hand.style(button, 'visibility', s < end ? 'hidden' : 'inherit'); hand.style(button, 'color', t > plan.off + .03 ? '#131215' : ''); hand.put(button, { s: Math.max(0, spring(s - end, 2.4, .62)) * (1 - .07 * tap(t, plan.off)) }); hand.put(press, { s: plan.off === AGO ? 0 : out(t, plan.off - .02, plan.off + .16) });
    // the figures turn when it lands and when it is off; in the hand of the visitor they are what he lets through
    if (grip) { const [v, m] = figures(clamp((grip.y / G) * FULL, held * FULL, FULL)); hand.text(speed, v); hand.text(left, m); } else {
      const slow = figures(held * FULL), fast = figures(FULL), first = plan.was ?? (plan.falls > AGO ? fast : slow), v: Steps = [first[0]], m: Steps = [first[1]], add = (T: number, [a, c]: [string, string]) => { v.push([T, a]); m.push([T + .05, c]); };
      if (plan.falls > AGO && plan.falls < NEVER && plan.off - plan.falls > .1) add(plan.falls + FALL - .06, slow); if (plan.off === AGO) { v[0] = fast[0]; m[0] = fast[1]; } else if (plan.off < NEVER) add(plan.off + LET + .08, fast); hand.odo(speed, v, t); hand.odo(left, m, t);
    }
    const hit = plan.falls + FALL; head.forEach((e, i) => hand.put(e, { y: plan.falls > AGO && plan.from === undefined ? thud(t, hit, i * 1.4, 2.6) : 0 }));
  }

  /* The visitor's own hand */
  const mix = (v: number, to: number, dt: number, w: number) => v + (to - v) * (1 - Math.exp(-dt * w));
  mover((dt) => {
    if (!columns.length) return false; let busy = false;
    columns.forEach((c) => { const d = at ? Math.abs(c.x - at[0]) / 26 : 9, to = at && d < 2 ? Math.max(0, c.could * G - at[1] - d * d * 34) : 0; c.dip = mix(c.dip, to, dt, 17); if (Math.abs(c.dip - to) > .2) busy = true; else c.dip = to; });
    if (mine) { now += dt; busy ||= !!grip || now < Math.max(plan.off < NEVER ? plan.off : AGO, plan.falls < NEVER ? plan.falls : AGO) + 2.6; } if (grip) grip.fast = mix(grip.fast, 0, dt, 12);
    if (busy) paint(now); return busy;
  });
  const take = () => { if (mine) return; mine = true; taken(); };
  /** What stands there now goes on from here */
  const go = (next: Plan) => { plan = still.matches ? (next.off < NEVER ? FREE : LIES) : next; paint(now); wake(); };
  function off() { take(); if (plan.off === NEVER || plan.off > now) go({ falls: AGO, says: AGO, off: now }); }
  const place = (e: MouseEvent): [number, number] => { const r = graph.getBoundingClientRect(); return [(e.clientX - r.left) / k, (r.bottom - e.clientY) / k]; }, there = () => !!lies(now) && plan.off === NEVER;
  crop.addEventListener('pointermove', (e) => {
    if (!columns.length) return; const [x, y] = place(e);
    if (grip) { const v = clamp(y - grip.from, held * G, G + 40); grip.fast += (v - grip.last) * 9; grip.y = grip.last = v; at = undefined; } else at = e.pointerType === 'mouse' && !lies(now) && y > 0 && y < G ? [x, y - 8] : undefined; wake();
  });
  crop.addEventListener('pointerleave', () => { at = undefined; wake(); });
  crop.addEventListener('pointerdown', (e) => {
    if (!columns.length || e.button || e.pointerType === 'touch' || still.matches || (e.target as Element).closest('button')) return; const [x, y] = place(e);
    if ((e.target as Element).closest('.sl-plate') && (there() || plan.off > now)) { take(); const p = lies(now); if (!p) return; plan = LIES; grip = { y: p.y, from: y - p.y, side: clamp((x - PX) / (PW / 2), -1, 1), last: p.y, fast: 0 }; crop.setPointerCapture(e.pointerId); crop.classList.add('help-held'); wake(); }
  });
  crop.addEventListener('click', (e) => { if (mine && plan.off < now - .8 && place(e)[1] < G && !(e.target as Element).closest('button')) { at = undefined; go({ falls: now, says: now + .5, off: NEVER }); } });
  const drop = () => { if (!grip) return; const { y, fast } = grip, was = figures(clamp((y / G) * FULL, held * FULL, FULL)), gone = y > G * .8 || fast > 260; grip = undefined; crop.classList.remove('help-held'); go(gone ? { falls: AGO, says: AGO, off: now, from: y, was } : { falls: now, says: AGO, off: NEVER, from: y, was }); };
  crop.addEventListener('pointerup', drop); crop.addEventListener('pointercancel', drop);

  const scene: Scene = ({ point, far, at: spot, times }) => {
    // it lies there already when the card comes back to the screen; on the screen, and the first time, it falls
    const lay = times > 0 && plan.off === NEVER, says = .9, PRESS = lay ? 1.3 : 2.6; plan = LIES; paint(9); const [bx, by] = spot(button, .55, .62), way: Way = [[PRESS - 1.05, ...far(1.02, 1.1)], [PRESS - .13, bx, by, .9, .16], [PRESS + 1.4, ...far(1.04, 1.12), .95, -.2]];
    plan = lay ? { ...LIES, off: PRESS } : { falls: .3, says, off: PRESS };
    return { long: PRESS + 2.4, end() { if (!mine) paint(now); }, draw(t) { now = t; paint(t); point(t, way, [PRESS]); } };
  };
  scene.ready = ready; scene.opens = .75; scene.stays = true; scene.until = 3.3;
  onScreen(card, (on) => { if (on) return void ready(); if (!columns.length || grip) return; plan = LIES; now = 9; paint(now); }, '60% 0px');
  return scene;
}
