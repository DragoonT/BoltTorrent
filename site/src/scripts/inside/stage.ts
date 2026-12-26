// The page opens the program, and the visitor stands in it. The window comes up as fast as the page is scrolled and fills the screen; a lightning opens a tile in it, through which the lemon ground is seen, and on the tile stands a trouble
// that the visitor may make. The tile goes to another place in the window for each of them, and at the end it is the ground again, with the download on it.
// Where the page is scrolled to says which trouble it is and where the window and the tile stand. What a trouble does is a scene (scenes.ts), and that runs by the clock: nobody has to scroll to see it end.
import { fit, lay } from '../../app/rows';
import { hero } from '../../app/tablo';
import { parse } from '../../app/morph';
import { troubles, type Slot } from '../../data/inside';
import { lang } from '../../i18n/t';
import { Hand, lerp, out, smooth, type Steps } from '../home/time';
import { along, Pointer, type Way } from '../home/pointer';
import { shards } from '../strike';
import { $, $$, clamp, Glide, mover, narrow, still, wake } from '../util';
import { scenes } from './scenes';

export type P = [x: number, y: number];
export interface Rect { x: number; y: number; w: number; h: number }
/** What a scene gets: the window in the program's own pixels, a hand that takes everything back, and a clock */
export interface Ctx {
  app: HTMLElement; tile: HTMLElement; layer: HTMLElement; hand: Hand; /** How large the window is, and how wide its list */ W: number; H: number; M: number; k: number;
  /** Seconds since the tile came to this trouble */ clock: number;
  /** Where the list begins, its headings too, and where the status line does */ LIST: number; FOOT: number;
  $<T extends Element = HTMLElement>(q: string): T; row(id: string): HTMLElement;
  /** The program's words in the language of the page */ say(s: string): string;
  /** An element says this from now on; what changes in it turns */ tell(e: HTMLElement, s: string): void;
  put(html: string, r?: Partial<Rect>, to?: HTMLElement): HTMLElement;
  /** A place of the screen in the window's pixels */ inside(x: number, y: number): P; at(e: Element): Rect;
  /** Everything that moves by itself may ask for another frame */ go(): void;
}
/** t: seconds since the visitor, or our pointer, did it; before that it is -1. lives: it goes on after `long` */
export interface Scene {
  long: number; lives?: boolean; draw(t: number, dt: number): void; press(what?: string): void; leave?(): void; key?(e: KeyboardEvent): boolean;
  /** What is dragged: places in the window's pixels */ grab?(p: P): void; drag?(p: P): void; drop?(): void;
  /** How our pointer does it: a press on what can be pressed, or a way that it drags along */ pull?: () => { from: P; way: [at: number, to: P, long: number][] };
  /** What it presses after that, and when */ then?: () => [at: number, e: Element | null][];
  /** Whether it is over and could be done again */ done?(): boolean;
}
export type Make = (c: Ctx, tl: HTMLElement) => Scene;

const N = troubles.length, BAR = 44, FOOT = 28, PAD = 12, SIDE = 384;
/** The edge of a lightning: a zigzag from the top of a plate to its foot, `at` of its width, or over it, `at` of its height */
const bolt = (at: number, down = false) => { const z = [0, 6, -4, 7, -6, 3, -3, 5, 0], p = z.map((d, i) => [i / (z.length - 1) * 100, at * 114 - 7 + d] as P); return `polygon(${(down ? [[0, -9], ...p, [100, -9]] : [[-9, 0], ...p.map(([a, b]): P => [b, a]), [-9, 100]]).map(([x, y]) => `${x.toFixed(1)}% ${y.toFixed(1)}%`).join(',')})`; };

export function stage(root: HTMLElement) {
  // on a phone the window stands still, and the troubles are told in words
  if (narrow.matches) { document.documentElement.classList.remove('opens'); addEventListener('scroll', () => document.documentElement.classList.toggle('is-past', scrollY > $('.ins-pin', root).offsetHeight - 60), { passive: true }); return () => {}; }
  const html = document.documentElement, pin = $('.ins-pin', root), win = $('.ins-win', root), app = $('.ins-app', root), tile = $('.ins-tile', root), words = $('.ins-say', root), acts = $$('.tl', tile), layer = $('.ins-scene', root), links = $$<HTMLAnchorElement>('.ins-nav a', root);
  let vw = 1, vh = 1, k = 1, W = 1346, H = 844, M = 926, x0 = 0, y0 = 0, s0 = 1, step = 1, end = 1, top = 0;
  let program: ((s: string) => string | undefined) | undefined;

  /* ---- how large everything is ---- */
  const slots = (): Record<Slot | 'all', Rect> => ({ side: { x: W - PAD - SIDE, y: BAR + PAD, w: SIDE, h: H - BAR - 2 * PAD - FOOT }, list: { x: PAD, y: 222, w: M, h: H - 222 - PAD - FOOT }, top: { x: PAD, y: BAR + PAD, w: M, h: 201 }, all: { x: 0, y: 0, w: W, h: H } });
  function measure() {
    vw = pin.clientWidth; vh = innerHeight; k = Math.min(vw / 1346, vh / 800); W = vw / k; H = vh / k; M = W - 2 * PAD - 12 - SIDE;
    for (const [n, v] of [['--W', W], ['--H', H], ['--z', k]] as const) app.style.setProperty(n, v.toFixed(4)); $('.a-tb', app).setAttribute('style', lay(fit(M - 2, { name: 228, now: lang === 'ru' ? 128 : 104 })));
    const w = Math.floor(M - 3 * 184 - 30), tiles = $('.a-hero', app); if (tiles.dataset.w !== String(w)) { const next = parse(hero(undefined, { w, marks: [w * .823, w * .921] }))[0] as HTMLElement; next.dataset.w = String(w); tiles.replaceWith(next); }
    const all = slots(); acts.forEach((e, i) => { const r = all[troubles[i]?.slot ?? 'all']; e.style.setProperty('--tw', `${r.w}px`); e.style.setProperty('--th', `${r.h}px`); });
    const pad = parseFloat(getComputedStyle(words).paddingLeft), last = $('.ins-do', words); x0 = pad; s0 = (vw - 2 * pad) / vw; y0 = Math.min(vh * .82, last.offsetTop + last.offsetHeight + vh * .042); root.style.setProperty('--G', (y0 / vh * 100).toFixed(3)); root.style.setProperty('--Y', `${y0.toFixed(1)}px`);
    step = 1.25 * vh; end = .95 * vh; top = root.getBoundingClientRect().top + scrollY;
  }

  /* ---- a scene and its hand ---- */
  let act = -1, scene: Scene | undefined, t = -1, hand = new Hand(), said = new Map<HTMLElement, Steps>(), rest = 0, own = false, clock = 0, played = false;
  const ctx: Ctx = {
    app, tile, layer, get hand() { return hand; }, get W() { return W; }, get H() { return H; }, get M() { return M; }, get k() { return k; }, get clock() { return clock; }, LIST: 265, get FOOT() { return H - FOOT; },
    $: (q) => $(q, app) as never, row: (id) => $(`.a-tb [data-id="${id}"]`, app), say: (s) => program?.(s) ?? s,
    tell(e, s) { let l = said.get(e); if (!l) said.set(e, (l = [e.textContent!])); const last = l[l.length - 1]; if ((typeof last === 'string' ? last : last[1]) !== s) { if (still.matches) l.splice(0, l.length, s as never); else l.push([clock, s]); } if (l.length > 3) l = [typeof l[1] === 'string' ? l[1] : l[1][1], ...(l.slice(2) as [number, string][])]; said.set(e, l); hand.odo(e, l, clock); },
    put(code, r, to = layer) { const e = parse(code)[0] as HTMLElement; to.append(e); if (r) for (const [n, v] of Object.entries({ left: r.x, top: r.y, width: r.w, height: r.h })) if (v !== undefined) e.style.setProperty(n, `${v}px`); return e; },
    inside: (x, y) => { const r = app.getBoundingClientRect(); return [(x - r.left) / r.width * W, (y - r.top) / r.height * H]; },
    at: (e) => { const r = e.getBoundingClientRect(), [x, y] = ctx.inside(r.left, r.top), z = app.getBoundingClientRect().width / W; return { x, y, w: r.width / z, h: r.height / z }; },
    go: () => { busy = 1; wake(); },
  };
  const quit = () => { if (scene) { scene.leave?.(); hand.back(); layer.replaceChildren(); } scene = undefined; said = new Map(); hand = new Hand(); t = -1; pointer.hide(); auto = undefined; const now = acts[act]; now?.classList.remove('gone', 'done'); };
  const begin = () => { const make = scenes[troubles[act]?.id]; if (!make) return; clock = 0; scene = make(ctx, acts[act]); scene.draw(-1, 0); };
  /** The visitor does it, or our pointer in their place */
  const press = (what?: string) => { if (!scene) begin(); if (!scene) return; t = 0; scene.press(what); busy = 1; wake(); };

  /* ---- our pointer ---- */
  const pointer = new Pointer(pin); let auto: { t: number; way: Way; press: number[]; does: [at: number, fn: () => void, till?: number][]; end: number } | undefined;
  const middle = (e: Element): P => { const a = pin.getBoundingClientRect(), b = e.getBoundingClientRect(); return [b.left - a.left + b.width * .56, b.top - a.top + b.height * .62]; };
  function guide() {
    if (!scene) return; const button = $('[data-press]', acts[act]); if (!button) return; const from: P = [vw * .52, vh * 1.09], pull = scene.pull?.(), out_ = (p: P): P => [p[0] * k, p[1] * k]; played = true;
    if (pull) { const a = out_(pull.from), way: Way = [[0, ...from], [.95, ...a, .85, .13]], T = 1.05; let e = T; for (const [at, to, long] of pull.way) { way.push([T + at + long, ...out_(to), long, .04]); e = Math.max(e, T + at + long); } way.push([e + 1.1, ...from, .85, -.1]); auto = { t: 0, way, press: [T], does: [[T, () => { press(); scene?.grab?.(pull.from); }], [e + .12, () => scene?.drop?.()]], end: e + 1.1 }; auto.does.push([T + .01, () => {}, e]); }
    else {
      const a = middle(button), way: Way = [[0, ...from], [.9, ...a, .8, .13]], more = scene.then?.() ?? []; auto = { t: 0, way, press: [1], does: [[1, () => { button.classList.add('press'); setTimeout(() => button.classList.remove('press'), 130); press(button.dataset.why); }]], end: 1.9 };
      if (!more.length) way.push([1.95, ...from, .8, -.1]); else for (const [at] of more) auto.does.push([1 + at - .85, () => { const e = scene?.then?.().find((x) => x[0] === at)?.[1]; if (!auto || !e) return; way.push([1 + at - .08, ...middle(e), .75, .12]); auto.press.push(1 + at); auto.does.push([1 + at, () => (e as HTMLElement).click()]); way.push([1 + at + 1, ...from, .8, -.1]); auto.end = 1 + at + 1; }]);
      if (more.length) auto.end = 99;
    }
  }
  function lead(dt: number) {
    if (!auto) return; const was = auto.t; auto.t += dt; const a = auto;
    for (const [at, fn, till] of [...a.does]) { if (was < at && a.t >= at) fn(); if (till && a.t > at && a.t < till + .1) { const [x, y] = along(a.way, a.t); scene?.drag?.([x / k, y / k]); } }
    if (a.t >= a.end) { pointer.hide(); auto = undefined; return; } pointer.draw(a.t, a.way, { s: clamp(k * 1.35, 1.15, 2), press: a.press });
  }
  /** The visitor has it in hand: ours goes */
  const mine = () => { own = true; if (auto) { auto = undefined; pointer.hide(); } };

  /* ---- where the page is ---- */
  const rect = { x: new Glide(0, 13), y: new Glide(0, 13), w: new Glide(SIDE, 13), h: new Glide(700, 13) }; let shown = false, struck = -9, now = 0, wipe: { e: HTMLElement; from: HTMLElement | undefined; t: number } | undefined, busy = 1, landed = 0, pace = 0;
  function turn(to: number) {
    const from = acts[act]; if (to === act) return; quit(); act = to; rest = 0; own = played = false; landed = 0; if (to < 0) return; const e = acts[to];
    links.forEach((a, i) => (i === to ? a.setAttribute('aria-current', 'step') : a.removeAttribute('aria-current')));
    acts.forEach((x) => { x.classList.toggle('on', x === from && shown); x.classList.remove('comes'); x.style.clipPath = ''; x.inert = x !== e; }); wipe = { e, from: shown ? from : undefined, t: 0 }; e.classList.add('comes');
  }
  function place(jump: boolean) {
    const p = Math.max(0, scrollY - top), g = clamp(p / y0), wide = smooth(clamp((g - .15) / .85)), a = (p - y0) / step, i = g < .86 ? -1 : clamp(Math.floor(a), 0, N), e = clamp((a - N) * step / end), s = lerp(s0, 1, wide);
    win.style.transform = g < 1 ? `translate3d(${(x0 * (1 - wide)).toFixed(2)}px, ${(y0 - Math.min(p, y0)).toFixed(2)}px, 0) scale(${s.toFixed(5)})` : 'none'; win.style.borderRadius = g < 1 ? `${(20 * (1 - wide) / s).toFixed(2)}px` : '0'; win.style.boxShadow = g < 1 ? '' : 'none';
    words.style.transform = `translate3d(0, ${-Math.min(p, y0)}px, 0)`; words.style.visibility = g < 1 ? '' : 'hidden'; html.classList.toggle('is-in', g > .4 && p < y0 + N * step + end + vh * .9); html.classList.toggle('is-past', p >= y0 + N * step + end + vh * .9); root.classList.toggle('is-open', i >= 0);
    const see = i >= 0; if (see !== shown) { shown = see; struck = now; tile.style.visibility = see ? 'visible' : ''; if (see) landed = 0; }
    if (see) turn(i); else if (act >= 0) turn(-1);
    const all = slots(), slot = all[troubles[Math.min(i, N - 1)]?.slot ?? 'side'], to = i < N ? slot : ((q) => ({ x: lerp(slot.x, 0, q), y: lerp(slot.y, 0, q), w: lerp(slot.w, W, q), h: lerp(slot.h, H, q) }))(smooth(clamp(e * 1.25)));
    for (const n of ['x', 'y', 'w', 'h'] as const) { if (jump || i >= N || (!see && !shown)) rect[n].jump(to[n]); else rect[n].to = to[n]; } tile.style.borderRadius = `${(18 * (1 - (i >= N ? smooth(clamp(e * 1.25)) : 0))).toFixed(1)}px`;
  }

  /* ---- a frame ---- */
  let y = -1; const off = mover((dt) => {
    now += dt; const moved = y !== scrollY; if (moved) { y = scrollY; place(false); pace = .16; } else pace = Math.max(0, pace - dt);
    let on = false; for (const n of ['x', 'y', 'w', 'h'] as const) on = rect[n].step(dt, .05) || on;
    tile.style.transform = `translate3d(${rect.x.v.toFixed(2)}px, ${rect.y.v.toFixed(2)}px, 0)`; tile.style.width = `${rect.w.v.toFixed(2)}px`; tile.style.height = `${rect.h.v.toFixed(2)}px`;
    // the lightning that opens it: a crack, a flicker, and then all of it
    const q = now - struck; if (shown) { const f = still.matches ? 1 : q < .05 ? .06 : q < .1 ? 0 : q < .13 ? .08 : .08 + .92 * out(q, .13, .5); tile.style.clipPath = f >= 1 ? 'none' : bolt(f); if (q < .7) on = true; if (!landed && q > .13) { landed = 1; const r = tile.getBoundingClientRect(); if (act === 0 && !still.matches) shards(r.left, r.top + r.height * .3, { n: 9, to: 180, wide: 150, far: 90 * k, size: 17 * k }); } } else tile.style.clipPath = bolt(0);
    if (wipe) { wipe.t += dt; const f = still.matches || !wipe.from ? 1 : out(wipe.t, .04, .46); wipe.e.style.clipPath = f >= 1 ? '' : bolt(f, true); if (f >= 1) { acts.forEach((x) => x.classList.toggle('on', x === wipe!.e)); wipe.e.classList.remove('comes'); wipe = undefined; } on = true; }
    if (shown && act < N) {
      rest += dt; if (!scene && rest > .14 && (pace <= 0 || rest > .5)) begin();
      if (scene) { clock += dt; if (t >= 0) t += dt; const runs = t >= 0 && (t < scene.long + .1 || !!scene.lives); if (runs || busy > 0) { scene.draw(t, dt); on ||= runs; } busy = Math.max(0, busy - dt); on ||= busy > 0; acts[act].classList.toggle('done', !!scene.done?.()); }
      if (!own && !played && !auto && scene && t < 0 && rest > 1.15 && pace <= 0 && !still.matches && !document.hidden) guide(); if (auto) { lead(dt); on = true; } if (!played && !own) on = true;
    }
    return on || pace > 0;
  });
  /** The window has another size: the visitor stays at the trouble where they are */
  const again = () => { const had = act, was = (scrollY - top - y0) / step, room = step; measure(); if (was > 0 && was < N + 1 && Math.abs(room - step) > 1 && room > 1) scrollTo({ top: top + y0 + was * step, behavior: 'instant' }); y = -1; quit(); act = -1; place(true); if (had >= 0) rest = 0; wake(); };
  addEventListener('scroll', () => wake(), { passive: true }); let size = ''; addEventListener('resize', () => { const s = `${innerWidth} ${innerHeight}`; if (s !== size) { size = s; again(); } });

  /* ---- the visitor's hand ---- */
  tile.addEventListener('click', (e) => { const b = (e.target as Element).closest<HTMLElement>('[data-press], [data-undo]'); if (!b || (e.isTrusted && b.matches('.tl-hold, .tl-plug') && scene?.grab && (e as MouseEvent).detail)) return; if (e.isTrusted) mine(); if (b.hasAttribute('data-undo')) { scene?.press('undo'); busy = 1; wake(); } else press(b.dataset.why); });
  tile.addEventListener('pointerdown', (e) => { const b = (e.target as Element).closest<HTMLElement>('.tl-hold, .tl-plug'); if (!b || e.button) return; mine(); if (!scene) begin(); if (!scene?.grab) return; b.setPointerCapture(e.pointerId); if (t < 0) t = 0; scene.grab(ctx.inside(e.clientX, e.clientY)); let far = 0; const move = (m: PointerEvent) => { far = Math.max(far, Math.hypot(m.clientX - e.clientX, m.clientY - e.clientY)); scene?.drag?.(ctx.inside(m.clientX, m.clientY)); busy = 1; wake(); }, up = () => { b.removeEventListener('pointermove', move); scene?.drop?.(); if (far < 4) press(); /* a press that did not drag it does it all the same */ busy = 1; wake(); }; b.addEventListener('pointermove', move); b.addEventListener('pointerup', up, { once: true }); b.addEventListener('pointercancel', up, { once: true }); busy = 1; wake(); });
  addEventListener('keydown', (e) => { if (scene?.key && shown && scene.key(e)) { e.preventDefault(); mine(); busy = 1; wake(); } });
  layer.addEventListener('pointerdown', mine); layer.addEventListener('click', (e) => { if (e.isTrusted) mine(); });

  measure(); size = `${innerWidth} ${innerHeight}`; place(true);
  // the bolt has struck: shards, and after the opening nothing of it is left
  if (html.classList.contains('opens')) { if (scrollY < 40 && !still.matches) { const b = $('.ins-bolt', root), a = b.getAnimations()[0]; setTimeout(() => { if (scrollY > 200) return; const r = pin.getBoundingClientRect(), o = parseFloat(getComputedStyle(b).right) + b.clientWidth / 2; shards(vw - o, r.top + y0, { n: 13, far: vh * .17, size: vh * .032, wide: 176, fill: '#131215' }); }, a ? Math.max(0, 920 - Number(a.currentTime ?? 0)) : 300); } setTimeout(() => html.classList.remove('opens'), 2400); } void document.fonts.ready.then(again); wake();
  if (lang === 'ru') void import('../../app/russian').then((r) => { program = r.say; r.keep(app); $('.a-hero', app).dataset.w = ''; again(); });
  /** For a look at one moment: inside.hold(3, 1.5) shows the fourth trouble a second and a half after it was made */
  Object.assign(window, { inside: { press, state: () => ({ act, t, clock, k, W, H, M, y0, step }), to: (i: number, f = .3) => scrollTo({ top: top + y0 + (i + f) * step, behavior: 'instant' }) } });
  return off;
}
