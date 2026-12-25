// What you give away grows. A sprout stands alone in an empty land. Its copies fly out of it, each the same small sprout with its two leaves for a rotor, and where one lands a tree stands up; the wood goes over the
// hills like a wave, and the sprout itself becomes a tree. After that it is the visitor's: the trees bend where the pointer goes, a press plants one, and the five steps can be taken by hand.
//  .3 the first copy leaves · .85 it lands · 1.55 ten, a Tree · 2.3 a hundred, a Grove · 3.2 a thousand, a Forest · then one more now and then
import { t as say, w } from '../../../i18n/t';
import { $, $$, clamp, mover, onScreen, still, wake } from '../../util';
import type { Scene } from '../acts';
import { figure, Hand, lerp, type Steps } from '../time';
import { crown, HIGH, HOME, STIFF, WIDE, Wood, type Copy, type Tree } from './wood';

const RANKS = [w('Sprout'), w('Tree'), w('Grove'), w('Forest'), w('Taiga')], FOREST = 1000, LONG = 3.7;
/** When the copies of the opening land: the first nine one by one, then ten times as many in each part of a second */
const LAND = [0, .85, .98, 1.1, 1.2, 1.29, 1.37, 1.44, 1.5, 1.55], when = (n: number) => (n <= 10 ? LAND[n - 1] : n <= 100 ? 1.55 + .75 * Math.log10(n / 10) : 2.3 + .9 * Math.log10(n / 100));
const landed = (t: number) => { if (t >= 2.3) return Math.min(FOREST, 10 ** (2 + (t - 2.3) / .9)); if (t >= 1.55) return 10 ** (1 + (t - 1.55) / .75); let i = 0; while (i < 9 && t >= LAND[i + 1]) i++; return i ? i + 1 + (t - LAND[i]) / (LAND[i + 1] - LAND[i]) : 1; };

export function grows(card: HTMLElement, taken: () => void): Scene {
  const land = $('.gw-land', card), name = $('[data-name]', card), count = $('[data-copies]', card), inputs = $$<HTMLInputElement>('.gw-steps input', card), called = figure(name), counted = figure(count), hand = new Hand(), names = RANKS.map((r) => say(r));
  let wood: Wood | undefined, clock = 0, opens = false, seen = false, copies: Copy[] = [], grown = 1, first = { lean: 0, v: 0 }, stir = 0, more = 2.2, had = -1, aim = -1;

  /** The number of copies at this moment: every tree that stands, and the first one */
  const number = () => { let n = 1; for (const t of wood!.trees) if (t.from <= clock && clock < t.till) n++; return n; }, rankOf = (n: number) => Math.min(4, Math.floor(Math.log10(n) + 1e-9)), many = (n: number) => say('{n} copy | {n} copies', { n });
  const OPENING: Steps = [names[0], [when(10), names[1]], [when(100), names[2]], [when(FOREST), names[3]]];
  /** The name of the step and the number of copies. When one more comes its digits turn; when hundreds do, the number runs */
  function tell(n: number) {
    const rank = rankOf(n), few = !opens && !still.matches && Math.abs(n - had) < 3; if (still.matches) name.textContent = names[rank]; else if (opens) hand.odo(name, OPENING, clock); else called(names[rank], clock);
    if (few) counted(many(n), clock); else if (n !== had) count.textContent = many(n); had = n; if (rank === aim) aim = -1; if (aim < 0 && !inputs[rank].checked) inputs[rank].checked = true;
  }

  /* The wind of the pointer. Whatever it goes through is pushed along, swings back and comes to rest */
  const wind = { x: 0, y: 0, px: 0, py: 0, on: false };
  function blow(dt: number) {
    const vx = wind.on ? clamp((wind.x - wind.px) / dt, -2400, 2400) : 0; wind.px = wind.x; wind.py = wind.y;
    for (const o of wood!.trees) {
      if (o.hill < STIFF || o.from > clock) continue;
      if (vx) { const r = 40 + o.h * .5, dx = o.x - wind.x, dy = (o.y - o.h * .55 - wind.y) * .8, k = 1 - (dx * dx + dy * dy) / (r * r); if (k > 0) o.v += vx * k * dt * .03; }
      if (!o.v && !o.lean) continue; wood!.bends(o.hill); const q = lerp(13, 7.5, o.h / 210); o.v += (-q * q * o.lean - .26 * q * o.v) * dt; o.lean = clamp(o.lean + o.v * dt, -.32, .32); if (Math.abs(o.lean) < 4e-4 && Math.abs(o.v) < 4e-3) o.lean = o.v = 0;
    }
    const y = crown(grown), near = clamp(1 - Math.hypot(wind.x - HOME[0], wind.y - y) / 135); first.v += vx * near * dt * .014; first.v += (-52 * first.lean - 1.7 * first.v) * dt; first.lean = clamp(first.lean + first.v * dt, -.3, .3);
    stir = Math.max(0, stir * Math.exp(-2.6 * dt) - .01 * dt) + Math.abs(vx) * near * dt * .0022;
  }

  /** Everything at the moment t */
  function frame(t: number) {
    const dt = t - clock; clock = t; if (dt > 0 && dt < .1) blow(dt); else { wood!.renew(); if (opens) { first = { lean: 0, v: 0 }; stir = 0; } }
    const n = number(), goal = Math.min(1, Math.log10(opens ? landed(t) : n) / 3); grown = opens ? goal : grown + (goal - grown) * (1 - Math.exp(-dt * 5));
    let shaken = stir; for (const c of copies) { const q = t - c.from; if (q > 0 && q < 1) shaken += .16 * Math.exp(-6 * q); }
    tell(n);
    wood!.paint(t, { grown, lean: first.lean, stir: Math.min(.5, shaken), breeze: still.matches ? 0 : .011, copies }); if (!opens && copies.length) copies = copies.filter((c) => c.tree.from > t);
  }

  /** A copy leaves for its tree; it is there after so many seconds */
  const send = (tree: Tree, wait = 0) => { const long = .46 + Math.hypot(tree.x - HOME[0], tree.y - HOME[1]) / 1900; tree.till = Infinity; tree.from = clock + wait + long; copies.push({ tree, from: clock + wait, low: crown(grown) }); wood!.until(tree.from, tree.hill); };
  /** The visitor takes a step: the wood goes there from where it is */
  function step(goal: number) {
    const all = wood!.trees, was = number(), up = goal > was; aim = rankOf(goal); const long = .45 + .55 * Math.abs(Math.log10(goal / was)); let k = 0;
    for (const o of all) {
      const mine = o.n > 1 && o.n <= goal, stands = o.from <= clock && clock < o.till;
      if (mine && !stands) { o.till = Infinity; const at = clock + (still.matches ? -9 : up ? long * clamp(Math.log(Math.max(o.n, was + 1) / was) / Math.log(goal / was)) : 0) + .05; o.from = at; if (k++ < 26 && !still.matches) { o.from = Math.max(at, clock + .5 + k * .03); copies.push({ tree: o, from: o.from - .5, low: crown(grown) }); } }
      else if (mine) o.till = Infinity; else if (stands) o.till = still.matches ? clock : clock + long * .6 * (1 - clamp(Math.log(Math.max(1, o.n / goal)) / Math.log(Math.max(1.01, was / goal)))); else o.from = Infinity;
    }
    copies = copies.filter((c) => c.tree.from < Infinity); if (still.matches) wood!.renew(); else wood!.until(clock + Math.max(long, .5 + 26 * .03) + .1); more = 3.4;
  }
  function make() {
    if (wood) return; wood = new Wood(land, $('.gw-far', land), $('.gw-back', land), $('.gw-front', land)); wood.prepare(FOREST); card.classList.add('gw-live');
    const redo = () => { wood!.prepare(wood!.trees.some((o) => o.n > FOREST && o.from < Infinity) ? Infinity : FOREST); if (!opens) frame(clock); };
    let size = ''; new ResizeObserver(([r]) => { const s = `${r.contentRect.width} ${r.contentRect.height}`; if (size && s !== size) { wood!.measure(); redo(); } size = s; }).observe(card); addEventListener('side', () => { wood!.colours(); redo(); });
  }
  const whole = () => { clock = LONG; opens = false; grown = 1; copies = []; for (const o of wood!.trees) o.from = o.n <= FOREST ? -99 : Infinity; frame(clock); };

  mover((dt) => { if (!wood || opens || !seen || still.matches) return false; if (!still.matches) { if ((more -= dt) <= 0 && copies.length < 3) { more = 2.4 + Math.random() * 1.6; const o = wood.trees.find((x) => x.from === Infinity); if (o) send(o); } } frame(clock + dt); return true; });
  onScreen(card, (on) => { seen = on; if (on) wake(); });

  const at = (e: PointerEvent | MouseEvent): [number, number] => { const r = land.getBoundingClientRect(), { k, dx, dy, ratio } = wood!; return [((e.clientX - r.left) * ratio - dx) / k, ((e.clientY - r.top) * ratio - dy) / k]; };
  card.addEventListener('pointermove', (e) => { if (!wood || e.pointerType !== 'mouse') return; [wind.x, wind.y] = at(e); if (!wind.on) { wind.on = true; wind.px = wind.x; wind.py = wind.y; } }); card.addEventListener('pointerleave', () => { wind.on = false; });
  /** A press on the land is one more copy, for that place */
  const press = (e: PointerEvent | MouseEvent) => { if (!wood || (e.target as Element).closest('a, .gw-now, .card-say')) return; const [x, y] = at(e); if (x < 0 || x > WIDE || y > HIGH) return; const o = wood.add(x, y); if (!o) return; take(); o.from = still.matches ? clock - 9 : clock; wood.until(clock, o.hill); more = Math.max(more, 2); if (still.matches) { wood.renew(); frame(clock); } };
  land.addEventListener('pointerdown', (e) => { if (e.pointerType === 'mouse' && !e.button) press(e); }); land.addEventListener('click', (e) => { if ((e as PointerEvent).pointerType !== 'mouse') press(e); });
  let mine = false; const take = () => { if (!mine) { mine = true; taken(); } wake(); };
  inputs.forEach((input) => input.addEventListener('change', () => { make(); take(); wood!.prepare(+input.value); step(+input.value); if (still.matches) { clock += 1; grown = Math.min(1, Math.log10(+input.value) / 3); frame(clock); } wake(); }));

  if (still.matches) { const near = onScreen(card, (on) => { if (on) { near.disconnect(); make(); whole(); } }, '600px 0px'); }
  /** The opening is over. The small pictures of all the other trees are made while nobody needs the time, for whoever goes on to ten thousand */
  const done = () => { opens = false; hand.back(); had = number(); called(names[rankOf(had)], clock, true); counted(many(had), clock, true); wake(); (window.requestIdleCallback ?? setTimeout)(() => wood!.prepare(Infinity)); };
  const scene: Scene = () => {
    opens = true; clock = 0; had = aim = -1; for (const o of wood!.trees) { o.from = o.n <= FOREST ? when(o.n) : Infinity; o.till = Infinity; o.lean = o.v = 0; }
    copies = wood!.trees.filter((o) => o.n <= 34).map((tree) => { const from = tree.from - .52 - .12 * (((tree.n * 7) % 5) / 5); return { tree, from, low: crown(Math.log10(landed(from)) / 3) }; }); wood!.until(when(FOREST));
    return { long: LONG, draw(t) { frame(t); if (t >= LONG) done(); }, end: done };
  };
  scene.opens = .42; scene.until = 3.4; scene.once = scene.stays = true; scene.ready = async () => { make(); }; return scene;
}
