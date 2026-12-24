// What to fix. The list hangs from its red number, and every trouble pulls it down: it hangs crooked. The button that helps gets loose, knocks the trouble out of the list and is the tick in its place; the list swings up by
// a third, and what is left moves up. In the end it hangs straight, and the red number is gone. The visitor can press the buttons himself. He can also push the list straight by hand, but it does not stay so.
//  1.05 2.15 3.1 a button is pressed · it hits .38 seconds later · 3.7 the number is gone · a later round begins with the troubles: they fall in from above, one after the other
import { ic } from '../../../app/kit';
import { fill } from '../../../app/lazy';
import { $, $$, clamp, mover, onScreen, still, wake } from '../../util';
import type { Scene } from '../acts';
import type { Way } from '../pointer';
import { give, Hand, hover, into, lerp, out, smooth, spring, tap, thud, type Steps } from '../time';

type P2 = [x: number, y: number];
/** When each trouble came (AGO: it was there from the start), when its button was pressed (NEVER: not yet), and which of them */
interface Plan { came: number[]; gone: number[]; by: number[] }
interface Row { e: HTMLElement; sign: HTMLElement; body: HTMLElement; buttons: HTMLButtonElement[]; said: HTMLElement[]; tick: HTMLElement; fly: HTMLElement; red: boolean; y: number; h: number; at: P2; box: [x: number, y: number, w: number, h: number][] }

const NEVER = 1e9, AGO = -9, HIT = .38, FALL = .27, PULL = 1.5, LOW = 64, DISC = 36, HEAD = 40.6; // PULL: degrees for each trouble; LOW: how high a mended line is; HEAD: how far under the top the list begins
const round = (p: P2, deg: number, [cx, cy]: P2): P2 => { const a = (deg * Math.PI) / 180, c = Math.cos(a), s = Math.sin(a), x = p[0] - cx, y = p[1] - cy; return [cx + x * c - y * s, cy + x * s + y * c]; };
const part = (to: Element, cls: string, html = '') => { const e = document.createElement('sc-part'); e.className = cls; e.innerHTML = html; e.setAttribute('aria-hidden', 'true'); to.append(e); return e; };

export function mend(card: HTMLElement, taken: () => void): Scene {
  const hand = new Hand(), crop = $('.crop', card), three = (v: number) => [v, v, v], bad = (): Plan => ({ came: three(AGO), gone: three(NEVER), by: three(0) });
  let hang!: HTMLElement, list!: HTMLElement, name!: HTMLElement, number!: HTMLElement, count!: HTMLElement, end!: HTMLElement, mid!: HTMLElement, shade!: HTMLElement, rows: Row[] = [], H = 0, head = 0, nail: P2 = [0, 0], built: Promise<void> | undefined;
  let plan = bad(), now = 9, mine = false, jolt = 0, grip: { from: number; deg: number } | undefined, left: [at: number, deg: number] = [AGO, 0];

  const ready = () => (built ??= (async () => {
    const win = $('.win', card); await fill(win); const app = $('.app', win); hang = $('.wr-hang', app); list = $('.wr-list', app); number = $('.wr-number', app); count = $('.wf-head > span', list);
    // the sheet has a top, a middle and an end of its own, so that it can get shorter and keep its corners
    shade = part(list, 'help-shade'); mid = part(list, 'help-mid'); part(list, 'help-top'); end = part(list, 'help-end'); list.classList.add('help-loose'); app.inert = false; win.setAttribute('role', 'group'); crop.classList.add('help-on'); name = $('.wf-head', list); name.tabIndex = -1;
    rows = $$('.wf-fix', list).map((e) => { const sign = $(':scope > i', e); return { e, sign, body: $(':scope > div', e), buttons: $$<HTMLButtonElement>('button', e), said: $$('.wr-done', e), tick: part(list, 'help-tick', `<sc-part></sc-part><sc-part></sc-part>${ic('check', 24)}`), fly: part(hang, `help-fly ${sign.className}`, sign.innerHTML), red: sign.classList.contains('wf-red'), y: 0, h: 0, at: [0, 0], box: [] }; });
    rows.forEach((r, i) => r.buttons.forEach((b, n) => b.addEventListener('click', (e) => press(i, n, !e.detail)))); list.addEventListener('pointerdown', take_hold);
    list.addEventListener('focusin', (e) => { const b = e.target as Element; if (b !== name) take(); lift(b.matches(':focus-visible') ? b : undefined); }); list.addEventListener('focusout', (e) => { if (!list.contains(e.relatedTarget as Node | null)) lift(); });
    await Promise.all([400, 600].map((w) => document.fonts.load(`${w} 14px "Inter app"`, list.textContent!))).catch(() => {});
    const again = () => { measure(); paint(now); }, o = new ResizeObserver(again); again(); o.observe(card); o.observe(list);
  })());
  /** What is where while the list hangs straight and whole, in the pixels of the window */
  function measure() {
    hand.back(); const L = list.getBoundingClientRect(), k = L.width / list.offsetWidth, of = (e: Element): Row['box'][0] => { const r = e.getBoundingClientRect(); return [(r.left - L.left) / k, (r.top - L.top) / k, r.width / k, r.height / k]; };
    H = L.height / k; nail = [L.width / k - 23.6, -14]; rows.forEach((r) => { const [x, y, w, h] = of(r.sign); [, r.y, , r.h] = of(r.e); r.at = [x + w / 2, y + h / 2 - r.y]; r.box = r.buttons.map(of); }); head = rows[0].y;
  }

  /** How crooked it hangs, in degrees: each trouble has its share, and each that comes or goes lets it swing */
  const pull = (t: number) => (still.matches ? 0 : rows.reduce((a, _, i) => a - PULL * (spring(t - plan.came[i] - FALL, 1.4, .3) - spring(t - plan.gone[i] - HIT, 1.4, .3)), -jolt * Math.exp(-2.4 * t) * Math.cos(6.6 * t)));
  const hangs = (t: number) => (grip ? grip.deg : pull(t) + left[1] * (1 - spring(t - left[0], 1.3, .24)));
  const wrong = (t: number, i: number) => t >= plan.came[i] + FALL && t < plan.gone[i] + HIT;
  const tall = (t: number, i: number) => lerp(LOW, rows[i].h, spring(t - plan.came[i] - FALL, 2.2, .84) - give(t, plan.gone[i] + .22, 0, 2.2, .9)), top = (t: number, i: number) => head + rows.slice(0, i).reduce((a, _, j) => a + tall(t, j), 0);

  function paint(t: number) {
    if (!rows.length) return; const deg = hangs(t); hand.style(list, 'transform-origin', `${nail[0]}px ${nail[1]}px`); hand.style(list, 'transform', `rotate(${deg.toFixed(3)}deg)`);
    const loud = rows.findIndex((r, i) => wrong(t, i) && r.buttons[0].hasAttribute('data-main')); let y = head;
    rows.forEach((r, i) => {
      const { at, tick, fly } = r, a = plan.came[i] + FALL, b = plan.gone[i], by = plan.by[i], h = tall(t, i), Y = y, before = t < a, q = t - b; y += h;
      hand.put(r.e, { y: Y - r.y, clip: `inset(0 -16px ${Math.max(0, r.h - h).toFixed(1)}px -16px)` });
      // what is wrong goes up behind the edge of its line, and what the program says when it is mended comes from below; when a trouble falls in, the other way round
      hand.style(r.sign, 'visibility', wrong(t, i) ? 'visible' : 'hidden'); hand.style(r.body, 'visibility', t >= a + .08 && q < .32 ? 'visible' : 'hidden'); hand.put(r.body, { y: 56 * (1 - out(t, a + .08, a + .42)) - (r.h - 30) * into(t, b + .08, b + .32) });
      r.said.forEach((e, n) => { const on = n === by && (t < a + .08 || q > .35); hand.style(e, 'display', 'flex'); hand.style(e, 'visibility', on ? 'visible' : 'hidden'); if (on) hand.put(e, { y: q > 0 ? 34 * (1 - out(q, .35, .66)) : -52 * into(t, a - .04, a + .08) }); });
      r.buttons.forEach((e, n) => { hand.put(e, { s: n === by ? 1 - .06 * tap(t, b) + .02 * hover(t, b) : 1 }); hand.cls(e, 'wf-main', loud === i && !n); hand.style(e, 'visibility', before || q >= (n === by ? .12 : .32) ? 'hidden' : 'inherit'); });
      // the button fills, lets go of its place, is round, and hits. ready: it is the tick already
      const [bx, byY, bw, bh] = r.box[by], there = before, fills = there ? 1 : clamp(q / .12), s = there ? 1 : smooth((q - .12) / .17), f = there ? 1 : clamp((q - .14) / (HIT - .14)) ** 2, hit = there ? 9 : q - HIT, W = bw + 20, h2 = bh + 20;
      hand.style(tick, 'visibility', there || q >= 0 ? 'visible' : 'hidden');
      if (there || q >= 0) {
        const [ink, word, sign] = tick.children as unknown as HTMLElement[], low = lerp(LOW / 2, at[1], clamp((h - LOW) / (r.h - LOW))), hole = grow(fills, bw); hand.style(tick, 'width', `${W}px`); hand.style(tick, 'height', `${h2}px`);
        hand.put(tick, { x: lerp(bx + bw / 2, at[0], f) - W / 2, y: lerp(Y + byY - r.y + bh / 2, Y + low, f) - h2 / 2 - 14 * Math.sin(Math.PI * f), s: hit > 0 ? 1 + .3 * Math.exp(-11 * hit) * Math.cos(26 * hit) : 1 - .06 * tap(t, b), clip: `inset(${(h2 / 2 - lerp(bh, DISC, s) / 2).toFixed(2)}px ${(W / 2 - lerp(bw, DISC, s) / 2).toFixed(2)}px round ${lerp(8, DISC / 2, s).toFixed(1)}px)` });
        if (!there && word.dataset.by !== String(by)) { word.dataset.by = String(by); word.innerHTML = r.buttons[by].innerHTML; }
        hand.style(ink, 'clip-path', hole); hand.style(word, 'clip-path', hole); hand.put(word, { s: there ? 0 : 1 - smooth((q - .11) / .1) }); hand.style(sign, 'clip-path', `inset(0 ${(100 * (1 - clamp((hit + .04) / .16))).toFixed(0)}% 0 0)`);
      }
      // the trouble itself: out it goes and falls, or it comes from above
      const c = t - plan.came[i], z = q - HIT, falls = c > 0 && c < FALL, goes = z >= 0 && z < .9; hand.style(fly, 'visibility', falls || goes ? 'visible' : 'hidden');
      if (falls) { const [x, to] = round([at[0], Y + LOW / 2], deg, nail); hand.put(fly, { x: x - 14, y: lerp(-70, to + HEAD - 14, (c / FALL) ** 2) }); } else if (goes) { const [x, from] = round([at[0], top(b + HIT, i) + at[1]], pull(b + HIT), nail); hand.put(fly, { x: x - 14 - 250 * z, y: from + HEAD - 14 - 130 * z + 1250 * z * z, r: -400 * z }); }
    });
    const less = head + rows.reduce((a, r) => a + r.h, 0) - y; hand.put(end, { y: -less }); hand.style(mid, 'transform', `scaleY(${((H - less - 76) / (H - 76)).toFixed(4)})`); hand.style(shade, 'transform', `scaleY(${((H - less) / H).toFixed(4)})`);
    // the number counts them. It is amber once nothing red is left, as in the program, and gone with the last one
    const steps = rows.flatMap((_, i): [number, number][] => [[plan.came[i] + FALL, 1], [plan.gone[i] + HIT, -1]]).filter(([T]) => T > AGO + 1 && T < NEVER).sort((a, b) => a[0] - b[0]); let n = plan.came.filter((T) => T === AGO).length; const none = !n;
    const said: Steps = [String(n), ...steps.map(([T, d]): [number, string] => [T, String((n += d))])], open = rows.filter((_, i) => wrong(t, i)), last = steps.filter(([T, d]) => d < 0 && T <= t).pop()?.[0] ?? NEVER, first = none ? steps[0][0] : AGO, seen = (x: string) => (x === '0' ? '1' : x);
    hand.odo(count, said, t); hand.odo(number.lastElementChild as HTMLElement, said.map((x) => (typeof x === 'string' ? seen(x) : [x[0], seen(x[1])])) as Steps, t); hand.cls(number, 'help-amber', open.length ? !open.some((r) => r.red) : !rows[2].red);
    hand.put(number, { s: t < first ? 0 : !open.length && t >= last ? 1 - into(t, last + .1, last + .28) : (none ? spring(t - first, 2.4, .6) : 1) + steps.reduce((a, [T]) => a + thud(t, T, 0, .12), 0) });
  }
  const grow = (k: number, w: number) => (k < 1 ? `circle(${(k * w * .8).toFixed(1)}px at 62% 60%)` : 'none');

  /* The visitor's own hand */
  const take = () => { if (!mine) { mine = true; plan.gone = plan.gone.map((T) => (T > now ? NEVER : T)); plan.came = plan.came.map((T) => Math.min(T, now)); taken(); } wake(); };
  function press(i: number, n: number, keys: boolean) {
    if (mine && plan.gone[i] < NEVER) return; take(); if (plan.gone[i] < NEVER) return; plan.gone[i] = still.matches ? now - 9 : now; plan.by[i] = n; paint(now); if (keys) (rows.find((_, j) => plan.gone[j] === NEVER)?.buttons[0] ?? name).focus({ preventScroll: true });
  }
  /** A button that lies under the edge of the card comes up with the whole list when the keyboard gets to it */
  function lift(b?: Element) {
    const i = rows.findIndex((r) => r.buttons.some((x) => x === b)); let up = 0;
    if (i >= 0) { const r = rows[i], [x, y, , h] = r.box[r.buttons.findIndex((e) => e === b)], c = crop.getBoundingClientRect(), t = now + 9; up = Math.max(0, round([x, y - r.y + top(t, i) + h], pull(t), nail)[1] + HEAD + 12 - (card.getBoundingClientRect().bottom - c.top) * (hang.offsetWidth / c.width)); }
    hang.style.translate = up ? `0 ${(-up).toFixed(1)}px` : '';
  }
  const angle = (e: PointerEvent) => { const r = hang.getBoundingClientRect(), k = r.width / hang.offsetWidth, a = (Math.atan2(e.clientY - r.top - (HEAD + nail[1]) * k, e.clientX - r.left - nail[0] * k) * 180) / Math.PI; return a < -90 ? a + 360 : a; };
  function take_hold(e: PointerEvent) { if (e.button || e.pointerType === 'touch' || still.matches || (e.target as Element).closest('button')) return; take(); grip = { from: angle(e) - hangs(now), deg: hangs(now) }; list.setPointerCapture(e.pointerId); list.classList.add('help-held'); }
  card.addEventListener('pointermove', (e) => { if (!grip) return; const d = angle(e) - grip.from; grip.deg = d > 3 ? 3 + (d - 3) * .3 : d < -13 ? -13 + (d + 13) * .3 : d; wake(); });
  const let_go = () => { if (!grip) return; const deg = grip.deg; grip = undefined; left = [now, deg - pull(now)]; list.classList.remove('help-held'); wake(); }; card.addEventListener('pointerup', let_go); card.addEventListener('pointercancel', let_go);
  mover((dt) => { if (!mine || !rows.length) return false; now += dt; paint(now); return !!grip || now < Math.max(left[0], ...plan.came, ...plan.gone.filter((T) => T < NEVER)) + 3.4; });

  const scene: Scene = ({ point, far, k, times }) => {
    // the first time, and when the card comes back to the screen, the troubles are there; on the screen they fall in
    const there = !times || rows.some((_, i) => wrong(now, i)), FROM = there ? 1.05 : 1.65, P = [FROM, FROM + 1.1, FROM + 2.05]; jolt = times ? 0 : 5; left = [AGO, 0]; plan = { came: there ? three(AGO) : [.1, .3, .5], gone: P, by: three(0) };
    const c = card.getBoundingClientRect(), o = hang.getBoundingClientRect(), spot = (i: number): P2 => { const [x, y, w, h] = rows[i].box[0], [X, Y] = round([x + w * .62, y - rows[i].y + top(P[i], i) + h * .66], pull(P[i]), nail); return [o.left - c.left + X * k, o.top - c.top + (Y + HEAD) * k]; };
    const way: Way = [[FROM - .95, ...far(.7, 1.12)], [P[0] - .13, ...spot(0), .82, -.16], [P[1] - .13, ...spot(1), .62, .2], [P[2] - .13, ...spot(2), .6, -.2], [P[2] + 1.35, ...far(1.04, 1.1), .95, -.2]];
    return { long: P[2] + 1.9, end() { if (!mine) paint(now); }, draw(t) { now = t; paint(t); point(t, way, P); } };
  };
  scene.ready = ready; scene.opens = .6; scene.stays = true; scene.until = 3.9;
  onScreen(card, (on) => { if (on) return void ready(); if (!rows.length || grip) return; plan = bad(); left = [AGO, 0]; jolt = 0; now = 9; paint(now); lift(); }, '60% 0px');
  return scene;
}
