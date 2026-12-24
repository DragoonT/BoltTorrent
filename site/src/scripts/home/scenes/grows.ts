// What you give away grows. A sprout stands alone in an empty land. Its copies fly out of it, each the same small sprout with its two leaves for a rotor, and where one lands a tree stands up; the wood goes over the
// hills like a wave, the sprout itself becomes a tree, and the awards come to live there. After that it is the visitor's: the trees bend where the pointer goes, a press plants one, and the five steps can be taken by hand.
//  .3 the first copy leaves · .85 it lands · 1.55 ten, a Tree · 2.3 a hundred, a Grove · 3.2 a thousand, a Forest, and the awards from here to 4.6 · then one more now and then, and the awards move in turn
import type { AnimationItem } from 'lottie-web';
import { t as say, w } from '../../../i18n/t';
import { $, $$, clamp, mover, onScreen, still, wake } from '../../util';
import type { Scene } from '../acts';
import { figure, Hand, into, lerp, out, spring, type Steps } from '../time';
import { crown, HIGH, HOME, STIFF, WIDE, Wood, type Copy, type Tree } from './wood';

const RANKS = [w('Sprout'), w('Tree'), w('Grove'), w('Forest'), w('Taiga')], FOREST = 1000, LONG = 4.9;
/** When the copies of the opening land: the first nine one by one, then ten times as many in each part of a second */
const LAND = [0, .85, .98, 1.1, 1.2, 1.29, 1.37, 1.44, 1.5, 1.55], when = (n: number) => (n <= 10 ? LAND[n - 1] : n <= 100 ? 1.55 + .75 * Math.log10(n / 10) : 2.3 + .9 * Math.log10(n / 100));
const landed = (t: number) => { if (t >= 2.3) return Math.min(FOREST, 10 ** (2 + (t - 2.3) / .9)); if (t >= 1.55) return 10 ** (1 + (t - 1.55) / .75); let i = 0; while (i < 9 && t >= LAND[i + 1]) i++; return i ? i + 1 + (t - LAND[i]) / (LAND[i + 1] - LAND[i]) : 1; };

/** An award that lives in the wood: how it comes (q seconds after its moment), and how many copies it needs to be there */
interface One { e: HTMLElement; film: HTMLElement; id: string; least: number; at: number; from: number; till: number; way: [x: number, y: number]; come(q: number): [x: number, y: number, r: number]; reel?: AnimationItem; down: number; put: string }
const COME: Record<string, Pick<One, 'least' | 'at' | 'way' | 'come'>> = {
  // it falls onto its branch and swings there
  copies_1000: { least: 1000, at: 3.2, way: [0, -420], come: (q) => { const f = Math.min(1, q / .36), s = Math.max(0, q - .36); return [0, -420 * (1 - f * f) - 10 * Math.abs(Math.sin(9 * s)) * Math.exp(-5 * s), 26 * Math.exp(-1.5 * s) * Math.sin(6.4 * s)]; } },
  up_100g: { least: 100, at: 3.25, way: [0, 240], come: (q) => [0, 240 * (1 - out(q, 0, 1.9)), 5 * Math.sin(q * 2.2) * Math.exp(-q)] },
  night_owl: { least: 100, at: 3.45, way: [230, -190], come: (q) => { const p = out(q, 0, .8); return [230 * (1 - p), -190 * (1 - p) - 30 * Math.sin(Math.PI * p), 12 * (1 - p)]; } },
  down_10t: { least: 10, at: 3.8, way: [0, 200], come: (q) => [0, 200 * (1 - spring(q, 1.1, .72)), 0] },
  hidden: { least: 1, at: 4.15, way: [0, 116], come: (q) => [0, 116 * (1 - spring(q, 1.4, .66)), 0] },
};
const PERCH = 3, OWL = 'night_owl', MEDAL = 'copies_1000', BALLOON = 'up_100g', HIDES = 'hidden';

export function grows(card: HTMLElement, taken: () => void): Scene {
  const land = $('.gw-land', card), name = $('[data-name]', card), count = $('[data-copies]', card), inputs = $$<HTMLInputElement>('.gw-steps input', card), called = figure(name), counted = figure(count), hand = new Hand(), names = RANKS.map((r) => say(r));
  const ones: One[] = $$('.gw-one', land).map((e) => ({ e, film: $('.gw-film', e), id: e.dataset.id!, from: Infinity, till: Infinity, down: 0, put: '', ...COME[e.dataset.id!] }));
  let wood: Wood | undefined, perch: Tree, clock = 0, opens = false, seen = false, copies: Copy[] = [], grown = 1, first = { lean: 0, v: 0 }, stir = 0, more = 2.2, had = -1, aim = -1;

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

  /* The awards */
  let now = -1, over = -1, left = 1.1, turn = 1;
  const there = (o: One) => clock >= o.from && clock < o.till;
  const show = (i: number) => { if (now === i) return; if (now >= 0) ones[now].e.classList.remove('gw-on'); now = i; if (i < 0) return; ones[i].e.classList.add('gw-on'); ones[i].reel?.goToAndPlay(0, true); };
  /** One moves at a time, and says what it is for. The one under the pointer goes first */
  function tour(dt: number) {
    if (over >= 0) return; if ((left -= dt) > 0) return; if (now < 0 && had < 100) return; if (now >= 0) { show(-1); left = .7; return; }
    for (let q = 0; q < ones.length; q++) { turn = (turn + 1) % ones.length; if (there(ones[turn])) { show(turn); left = 3.1; return; } } left = 1;
  }
  function place(dt: number) {
    const { k, ratio } = wood!, u = k / ratio;
    for (const o of ones) {
      const q = clock - o.from, gone = clock - o.till, on = q > 0 && gone < .5; o.e.style.visibility = on ? 'visible' : 'hidden'; if (!on) continue;
      let [x, y, r] = q > 5 ? [0, 0, 0] : o.come(q); if (gone > 0) { const g = into(gone, 0, .5); x += o.way[0] * g; y += o.way[1] * g; }
      // each goes with what it sits on; the covered one goes down when somebody comes near
      if (o.id === OWL) x += perch.lean * perch.h; else if (o.id === MEDAL) { x += first.lean * 130; r += first.lean * 70 - first.v * 9; } else if (o.id === BALLOON && !still.matches) { x += 9 * Math.sin(clock * .5); y += 6 * Math.sin(clock * .37 + 1); }
      if (o.id === HIDES) { const goal = over >= 0 && ones[over] === o ? 1 : 0; o.down += (goal - o.down) * (1 - Math.exp(-dt * (goal ? 20 : 5))); y += 82 * o.down; }
      const put = `translate(${(x * u).toFixed(2)}px, ${(y * u).toFixed(2)}px)${Math.abs(r) > .02 ? ` rotate(${r.toFixed(2)}deg)` : ''}`; if (put !== o.put) o.film.style.transform = o.put = put;
    }
  }
  const large = (o: One) => Math.round(o.e.offsetWidth * wood!.ratio);
  async function reels() {
    const { trophy } = await import('../../trophy-canvas');
    for (const o of ones) { const box = document.createElement('canvas'), reel = await trophy(box, o.id, large(o)); reel.goToAndStop(0, true); o.film.replaceChildren(box); o.reel = reel; reel.addEventListener('complete', () => { if (over >= 0 && ones[over] === o) reel.goToAndPlay(0, true); }); }
  }
  ones.forEach((o, i) => {
    const enter = () => { over = i; show(i); wake(); }, leave = () => { if (over !== i) return; over = -1; left = .35; };
    o.e.addEventListener('pointerenter', (e) => { if (e.pointerType === 'mouse') enter(); }); o.e.addEventListener('pointerleave', leave); o.e.addEventListener('focus', () => { if (o.e.matches(':focus-visible')) enter(); }); o.e.addEventListener('blur', leave);
  });

  /** Everything at the moment t */
  function frame(t: number) {
    const dt = t - clock; clock = t; if (dt > 0 && dt < .1) blow(dt); else { wood!.renew(); if (opens) { first = { lean: 0, v: 0 }; stir = 0; } }
    const n = number(), goal = Math.min(1, Math.log10(opens ? landed(t) : n) / 3); grown = opens ? goal : grown + (goal - grown) * (1 - Math.exp(-dt * 5));
    let shaken = stir; for (const c of copies) { const q = t - c.from; if (q > 0 && q < 1) shaken += .16 * Math.exp(-6 * q); }
    tell(n);
    wood!.paint(t, { grown, lean: first.lean, stir: Math.min(.5, shaken), breeze: still.matches ? 0 : .011, copies }); place(clamp(dt, 0, .1)); if (!opens && copies.length) copies = copies.filter((c) => c.tree.from > t);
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
    copies = copies.filter((c) => c.tree.from < Infinity); if (still.matches) wood!.renew(); else wood!.until(clock + Math.max(long, .5 + 26 * .03) + .1); guests(goal, long); more = 3.4;
  }
  /** The awards that so many copies allow come, the others go */
  function guests(n: number, long: number) { let i = 0; for (const o of ones) { const here = o.from <= clock && clock < o.till; if (n >= o.least && !here) { o.from = still.matches ? -99 : clock + long + .12 * i++; o.till = Infinity; } else if (n < o.least && here) o.till = still.matches ? clock - 9 : clock + .1 * i++; else if (n < o.least) o.from = Infinity; } if (now >= 0 && over < 0 && n < Math.max(100, ones[now].least)) show(-1); }

  function make() {
    if (wood) return; wood = new Wood(land, $('.gw-far', land), $('.gw-back', land), $('.gw-front', land)); perch = wood.trees.find((o) => o.n === PERCH)!; wood.prepare(FOREST); card.classList.add('gw-live');
    const redo = () => { wood!.prepare(wood!.trees.some((o) => o.n > FOREST && o.from < Infinity) ? Infinity : FOREST); if (!opens) frame(clock); };
    let size = ''; new ResizeObserver(([r]) => { const s = `${r.contentRect.width} ${r.contentRect.height}`; if (size && s !== size) { wood!.measure(); ones.forEach((o) => o.reel?.resize(large(o), large(o))); redo(); } size = s; }).observe(card); addEventListener('side', () => { wood!.colours(); redo(); });
  }
  const whole = () => { clock = LONG; opens = false; grown = 1; copies = []; for (const o of wood!.trees) o.from = o.n <= FOREST ? -99 : Infinity; for (const o of ones) o.from = -99; frame(clock); };

  mover((dt) => { if (!wood || opens || !seen || still.matches) return false; if (!still.matches) { tour(dt); if ((more -= dt) <= 0 && copies.length < 3) { more = 2.4 + Math.random() * 1.6; const o = wood.trees.find((x) => x.from === Infinity); if (o) send(o); } } frame(clock + dt); return true; });
  onScreen(card, (on) => { seen = on; if (on) wake(); else { show(-1); ones.forEach((o) => o.reel?.goToAndStop(0, true)); } });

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
    opens = true; clock = 0; had = aim = -1; for (const o of wood!.trees) { o.from = o.n <= FOREST ? when(o.n) : Infinity; o.till = Infinity; o.lean = o.v = 0; } for (const o of ones) o.from = o.at;
    copies = wood!.trees.filter((o) => o.n <= 34).map((tree) => { const from = tree.from - .52 - .12 * (((tree.n * 7) % 5) / 5); return { tree, from, low: crown(Math.log10(landed(from)) / 3) }; }); wood!.until(when(FOREST));
    return { long: LONG, draw(t) { frame(t); if (t >= LONG) done(); }, end: done };
  };
  scene.opens = .42; scene.until = 3.4; scene.once = scene.stays = true; scene.ready = async () => { make(); void reels().catch(() => {}); }; return scene;
}
