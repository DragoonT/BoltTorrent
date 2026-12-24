// Three lines of the program's code, one of its translation, and the window they make. A value stands in what it means: a colour in that colour, a radius in a box as round, a height in a box as high, a word in the
// button. Whoever takes it plugs it in: its box runs out to the window, and as it is pulled the change goes over into the window from that side, the nearest part first. Let go, and the rest of the box runs in after it.
//  .75 the colour is pulled · 2 the corners, to square and then to round · 3.3 the rows · 4.3 the word is typed · 6 it stays. The second time it goes on to another window that somebody might like, the third time Undo is pressed
import { accents, pair } from '../../data/accents';
import { lang, t as say } from '../../i18n/t';
import { $, $$, clamp, Glide, mover, narrow, still, wake } from '../util';
import type { Round, Scene, Stage } from './acts';
import { along, type Way } from './pointer';
import { into, io, lerp, out, smooth, tap, thud } from './time';

type Key = 'accent' | 'round' | 'high'; type Any = Key | 'word';
interface Look extends Record<Key, number> { word: string }
/** When a line was taken and when it was let go */
type Hold = Record<Any, [from: number, to: number]>;
/** What a value was so many seconds ago */
type Was = (k: Key, ago: number) => number;
const KEYS: Key[] = ['accent', 'round', 'high'], ALL: Any[] = [...KEYS, 'word'], EVER = 1e9;
const HOME: Look = { accent: 0, round: 1, high: 52, word: '' }, LOOKS: Look[] = [{ accent: 6, round: 2.2, high: 76, word: 'Hinzufügen' }, { accent: 12, round: 0, high: 46, word: 'Ajouter' }];
/** How far a value goes, how much of it a pixel is, and what a key adds. Rows of more than 76 would push the next line of the code */
const RANGE: Record<Key, { min: number; max: number; per: number; step: number }> = { accent: { min: -EVER, max: EVER, per: 1 / 32, step: 1 }, round: { min: 0, max: 2.5, per: .012, step: .1 }, high: { min: 44, max: 76, per: .2, step: 2 } };
const idle = (): Hold => ({ accent: [-9, -8], round: [-9, -8], high: [-9, -8], word: [-9, -8] });

/* The accents of Settings one after the other in a ring (silver, the last, is no colour to go through). Between two of them the colour is mixed as the eye sees it (OKLab) */
type C = [number, number, number];
const RING = accents.slice(0, 9), N = RING.length, FINE = 40, tones = new Map<number, { k: string; ink: string }>(), turn = (p: number) => ((p % N) + N) % N;
const lin = (v: number) => (v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4), gam = (v: number) => (v <= .0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - .055);
const lab = (h: string): C => {
  const [r, g, b] = [1, 3, 5].map((i) => lin(parseInt(h.slice(i, i + 2), 16) / 255)), l = Math.cbrt(.4122214708 * r + .5363325363 * g + .0514459929 * b), m = Math.cbrt(.2119034982 * r + .6806995451 * g + .1073969566 * b), s = Math.cbrt(.0883024619 * r + .2817188376 * g + .6299787005 * b);
  return [.2104542553 * l + .793617785 * m - .0040720468 * s, 1.9779984951 * l - 2.428592205 * m + .4505937099 * s, .0259040371 * l + .7827717662 * m - .808675766 * s];
};
const hex = ([L, a, b]: C) => {
  const l = (L + .3963377774 * a + .2158037573 * b) ** 3, m = (L - .1055613458 * a - .0638541728 * b) ** 3, s = (L - .0894841775 * a - 1.291485548 * b) ** 3;
  return '#' + [4.0767416621 * l - 3.3077115913 * m + .2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - .3413193965 * s, -.0041960863 * l - .7034186147 * m + 1.707614701 * s].map((v) => Math.round(clamp(gam(clamp(v))) * 255).toString(16).padStart(2, '0')).join('');
};
/** The accent at a place on the ring, and the ink that the program puts on it (theme/palette.rs, ink_for) */
function tone(p: number) {
  const i = Math.round(turn(p) * FINE) % (N * FINE); let c = tones.get(i);
  if (!c) { const a = Math.floor(i / FINE), f = (i % FINE) / FINE, x = lab(RING[a].hex), y = lab(RING[(a + 1) % N].hex), k = lerp(f, smooth(f), .6); tones.set(i, (c = pair(f ? hex(x.map((v, j) => lerp(v, y[j], k)) as C) : RING[a].hex, true))); }
  return c;
}

export function yours(card: HTMLElement, taken: () => void): Scene {
  const show = $('.yours-show', card), win = $('.yours-in', show), app = $('.app', show), button = $('.a-add', app), said = $('.yours-said', app), plain = said.textContent!, head = $('.a-listhead', app), find = $('.a-search > span', app), finds = find.textContent!, list = $('.a-list', app), rows = $$('.a-row', list);
  const parts = (k: Any) => { const e = $(`[data-of="${k}"]`, card); return { e, face: $('.yours-v', e), band: $('.yours-band', e) }; }, lines = { accent: parts('accent'), round: parts('round'), high: parts('high'), word: parts('word') };
  const field = $<HTMLInputElement>('input', card), size = $('.yours-size', card), undo = $<HTMLButtonElement>('.yours-undo', card), digits = { accent: $('span', lines.accent.face), round: $('span', lines.round.face), high: $('span', lines.high.face) };

  /* What takes the accent and what has corners, each with how far it is from the code, 0 to 1. On a phone the window lies over its code */
  const lit = $$('.a-name, .a-tab.on, .a-row.on', app), bent = $$('.a-tile, .a-tabs, .a-tab.on, .a-commands, .a-key, .span, .a-seg, .a-seg > .on, .a-chip.on, .a-search, .a-list, .a-details, .a-tag', app); let litAt: number[] = [], bentAt: number[] = [], addAt = [0, 0], wide = 1;
  const measure = () => {
    const s = show.getBoundingClientRect(), a = app.getBoundingClientRect(), b = button.getBoundingClientRect(), x = (v: number) => clamp((v - a.left) / s.width), at = (e: Element) => { const r = e.getBoundingClientRect(); return narrow.matches ? clamp(1 - (r.bottom - a.top) / s.height) : x(r.left); };
    litAt = lit.map(at); bentAt = bent.map(at); addAt = [x(b.left), x(b.right)]; wide = narrow.matches ? .8 : card.offsetWidth / 1216;
  };
  const set = (e: HTMLElement, name: string, v: string) => { if (e.style.getPropertyValue(name) !== v) e.style.setProperty(name, v); }, write = (e: Element, s: string) => { if (e.textContent !== s) e.textContent = s; };
  /** The line over the list makes room for a longer word as it does in the program: the search gets narrow, then "More" goes and its arrow stands at the last filter (list/header.rs, fit) */
  const fit = () => { head.classList.remove('yours-tight'); head.classList.toggle('yours-tight', head.scrollWidth > head.clientWidth); find.textContent = finds; if (lang !== 'ru' && find.scrollWidth > find.clientWidth) find.textContent = 'Find'; };
  /** The word stands on the button. Where there is none the program says its own, and so does the empty field */
  function put(word: string) { if (size.textContent === word) return; size.textContent = word; size.dataset.own = word ? '' : plain; if (field.value !== word) field.value = word; said.textContent = word || plain; fit(); }

  /** Everything as it is at t. warm: how much a line is pointed at */
  function paint(t: number, was: Was, hold: Hold, word: string, warm?: Record<Any, number>) {
    const now = tone(was('accent', 0)), r = was('round', 0), h = was('high', 0), quick = still.matches, lag = quick ? 0 : 1; let push = 0;
    // the code
    set(card, '--k', now.k); set(card, '--k-ink', now.ink); set(card, '--r', r.toFixed(3)); set(card, '--h', h.toFixed(2)); write(digits.accent, `0x${now.k.slice(1)}ff`); write(digits.round, r.toFixed(1)); write(digits.high, `${Math.round(h)}.`); put(word);
    const other: Record<Any, boolean> = { accent: Math.abs(turn(was('accent', 0) + .5) - .5) > .04, round: Math.abs(r - 1) > .04, high: Math.abs(h - 52) > .5, word: word !== '' }, some = ALL.some((k) => other[k]); undo.classList.toggle('on', some); undo.disabled = !some;
    for (const k of ALL) {
      const [a, b] = hold[k], { e, band } = lines[k], q = warm?.[k] ?? 0, held = t >= a && t < b, run = quick ? +held : out(t, a, a + .2), gone = quick ? +!held : into(t, b, b + .24);
      set(e, '--on', Math.max(q, quick ? +held : io(t, a - .07, a + .03) * (1 - io(t, b + .05, b + .24))).toFixed(3)); e.classList.toggle('held', held || q > .5 || (!quick && t >= b && t < b + .1)); e.classList.toggle('yours-new', other[k]);
      // the box starts under its value: pointed at it looks out, held it reaches the window, let go its end runs after it
      set(band, 'clip-path', (gone >= 1 || run <= 0) && !q ? 'inset(0 100% 0 0)' : gone > 0 && gone < 1 ? `inset(0 0 0 calc(1.25rem + (100% - 1.25rem) * ${gone.toFixed(4)}))` : `inset(0 calc((100% - 1.25rem - ${(q * .75).toFixed(3)}rem) * ${(1 - (gone < 1 ? run : 0)).toFixed(4)}) 0 0)`);
      if (!quick) push += thud(t, a + .15, 0, 1.8) + (b < EVER ? thud(t, b + .22, 0, 3) : 0); // the window feels it come and go
    }
    if (!quick) set(lines.accent.band, 'background-image', `linear-gradient(90deg, ${[0, .02, .04, .06].map((d) => tone(was('accent', d)).k).join()})`);
    // the window: whatever is nearer to the code is there first. The lines of what is being changed light up
    const glow = (k: Key, d: number) => { const [a, b] = hold[k]; return Math.max(quick ? +(t >= a && t < b) : io(t, a + d, a + d + .14) * (1 - io(t, b + .12 + d, b + .5 + d)), .6 * (warm?.[k] ?? 0)); };
    lit.forEach((e, i) => set(e, '--k', tone(was('accent', lag * (.02 + .08 * litAt[i]))).k));
    const [p, q] = addAt, [a, m, b] = [p, (p + q) / 2, q].map((x) => tone(was('accent', lag * (.02 + .1 * x)))); set(button, 'background', `linear-gradient(90deg, ${a.k}, ${m.k}, ${b.k})`); set(button, 'color', m.ink);
    bent.forEach((e, i) => { const d = lag * (.015 + .09 * bentAt[i]); set(e, '--f', was('round', d).toFixed(3)); set(e, '--on', glow('round', d).toFixed(3)); });
    rows.forEach((e, i) => { const d = lag * (.01 + .025 * i); set(e, 'height', `${was('high', d).toFixed(2)}px`); set(e, '--on', glow('high', d).toFixed(3)); });
    push = 3.5 * Math.tanh(push / 3.5) * wide; set(win, 'transform', Math.abs(push) < .01 ? 'none' : narrow.matches ? `translateY(${(-push).toFixed(2)}px)` : `translateX(${push.toFixed(2)}px)`);
  }

  /* The visitor's own hand. trail: what the values were in the last half second */
  let mine = false, clock = 0, quiet = 0, word = '', over: Any | undefined, trail: [number, Record<Key, number>][] = []; const here: Look = { ...HOME }, hold = idle(), now = { accent: new Glide(0, 20), round: new Glide(1, 20), high: new Glide(52, 20) }, warm: Record<Any, number> = { accent: 0, round: 0, high: 0, word: 0 };
  const past: Was = (k, ago) => { for (let i = trail.length - 1; i >= 0; i--) { const [t, v] = trail[i], n = trail[i + 1]; if (t <= clock - ago) return n ? lerp(v[k], n[1][k], clamp((clock - ago - t) / (n[0] - t))) : v[k]; } return trail.length ? trail[0][1][k] : now[k].v; };
  /** The values for those who hear the page */
  const tell = () => { for (const k of KEYS) { const { face } = lines[k], v = mine ? now[k].to : here[k], p = turn(v), near = Math.round(p) % N; face.setAttribute('aria-valuenow', String(k === 'accent' ? near : +v.toFixed(k === 'round' ? 1 : 0))); if (k === 'accent') face.setAttribute('aria-valuetext', `${Math.abs(p - Math.round(p)) < .08 ? `${say(RING[near].name)}, ` : ''}0x${tone(p).k.slice(1)}ff`); } };
  const go = () => { quiet = clock + .9; tell(); wake(); }, home = (k: Key) => { now[k].to = k === 'accent' ? Math.round(now.accent.v / N) * N : HOME[k]; };
  /** From here on it is the visitor's: the scene plays no more, and what it has done so far stays */
  const mineNow = () => { if (mine) return; mine = true; measure(); taken(); KEYS.forEach((k) => now[k].jump(here[k])); word = here.word; trail = [[clock, { accent: here.accent, round: here.round, high: here.high }]]; };
  mover((dt) => {
    if (!mine) return false; clock += dt; let busy = false;
    for (const k of KEYS) busy = now[k].step(dt, k === 'high' ? .01 : 1e-3) || busy; trail.push([clock, { accent: now.accent.v, round: now.round.v, high: now.high.v }]); while (trail.length > 2 && trail[1][0] < clock - .5) trail.shift();
    for (const k of ALL) { const to = over === k ? 1 : 0; warm[k] = Math.abs(to - warm[k]) < .01 || still.matches ? to : warm[k] + (to - warm[k]) * Math.min(1, dt * 18); busy ||= warm[k] !== to; }
    paint(clock, past, hold, word, warm); if (busy) quiet = Math.max(quiet, clock + .7); return clock < quiet;
  });
  const pull = (k: Key, v: number) => { now[k].jump(clamp(v, RANGE[k].min, RANGE[k].max)); go(); }, look = (k: Any | undefined) => { if (over === k) return; over = k; if (mine) go(); };

  for (const k of KEYS) {
    const { e, face } = lines[k], row = $('code', e), { min, max, per, step } = RANGE[k], ring = k === 'accent'; let from: [x: number, v: number] | undefined;
    for (const [n, v] of [['role', 'slider'], ['tabindex', '0'], ['aria-labelledby', `yours-${k}`], ['aria-valuemin', ring ? 0 : min], ['aria-valuemax', ring ? N - 1 : max]]) face.setAttribute(String(n), String(v));
    const drop = () => { if (!from) return; from = undefined; hold[k][1] = clock; go(); };
    row.addEventListener('pointerenter', (ev) => { if (ev.pointerType === 'mouse') look(k); }); row.addEventListener('pointerleave', () => { if (over === k) look(undefined); });
    // a mouse that lies still while the page moves under it takes nothing
    row.addEventListener('pointermove', (ev) => { if (ev.pointerType === 'mouse' && !mine && (ev.movementX || ev.movementY)) { mineNow(); go(); } if (from) pull(k, from[1] + ((ev.clientX - from[0]) * per) / wide); });
    row.addEventListener('pointerdown', (ev) => { if (ev.button) return; mineNow(); from = [ev.clientX, now[k].v]; row.setPointerCapture(ev.pointerId); hold[k] = [clock, EVER]; go(); }); for (const n of ['pointerup', 'pointercancel', 'lostpointercapture']) row.addEventListener(n, drop);
    row.addEventListener('dblclick', () => { home(k); hold[k] = [clock, clock + .3]; go(); });
    face.addEventListener('focus', () => { mineNow(); go(); });
    face.addEventListener('keydown', (ev) => {
      const by = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1, PageUp: 5, PageDown: -5 }[ev.key], end = { Home: ring ? 0 : min, End: ring ? N - 1 : max }[ev.key]; if (by === undefined && end === undefined) return; ev.preventDefault();
      now[k].to = by === undefined ? end! : clamp((ring ? Math.round(now.accent.to) : now[k].to) + by * step, min, max); hold[k] = [hold[k][1] > clock ? hold[k][0] : clock, clock + .32]; go();
    });
  }
  // a word that the scene has typed is marked whole, so that the visitor's own takes its place
  let his = false; field.addEventListener('focus', () => { mineNow(); hold.word = [clock, EVER]; if (!his) setTimeout(() => field.select()); go(); }); field.addEventListener('blur', () => { hold.word[1] = clock; go(); });
  field.addEventListener('input', () => { his = true; word = field.value; go(); }); field.addEventListener('keydown', (ev) => { if (ev.key === 'Enter' || ev.key === 'Escape') field.blur(); });
  const erase = () => { word = still.matches ? '' : word.slice(0, -1); go(); if (word) setTimeout(erase, 26); };
  undo.addEventListener('click', () => { mineNow(); his = false; KEYS.forEach(home); ALL.forEach((k, i) => { hold[k] = [clock + i * .05, clock + i * .05 + .3]; }); erase(); lines.accent.face.focus({ preventScroll: true }); });

  /* The window answers too: its corners and its colour are pulled sideways, its rows down and up (with a finger sideways as well, down and up it scrolls), and a click on the button goes to its word.
     The line that makes a part comes forward as soon as somebody points at the part */
  const tiles = $('.a-hero', app), title = $('.a-title', app), inside = (e: Element, { clientX: x, clientY: y }: PointerEvent) => { const r = e.getBoundingClientRect(); return x > r.left && x < r.right && y > r.top && y < r.bottom; };
  const under = (ev: PointerEvent): Any | undefined => (inside(button, ev) ? 'word' : inside(list, ev) ? 'high' : inside(tiles, ev) ? 'round' : inside(title, ev) ? 'accent' : undefined); let grip: { of: Any; k: Key; x: number; y: number; v?: number; rows: number } | undefined;
  show.addEventListener('pointerdown', (ev) => {
    const of = under(ev), mouse = ev.pointerType === 'mouse'; if (ev.button || !of) return; const z = app.getBoundingClientRect().width / app.offsetWidth;
    // the place that is taken stays under the pointer: so many rows lie between it and the top of the list
    grip = { of, k: of === 'word' ? 'accent' : of, x: ev.clientX, y: ev.clientY, rows: mouse && of === 'high' ? Math.max(.6, (ev.clientY - list.getBoundingClientRect().top) / rows[0].getBoundingClientRect().height) * z : 0 }; show.setPointerCapture(ev.pointerId); ev.preventDefault(); // else the press takes the focus from the field again
  });
  show.addEventListener('pointermove', (ev) => {
    if (!grip) { if (ev.pointerType !== 'mouse') return; const of = under(ev); show.style.cursor = of === 'high' ? 'ns-resize' : of === 'word' ? 'pointer' : of ? 'ew-resize' : ''; return look(of); }
    const { k, x, y, rows: n } = grip, dx = ev.clientX - x, dy = ev.clientY - y; if (grip.v === undefined) { if (Math.hypot(dx, n ? dy : 0) < 4) return; mineNow(); grip.v = now[k].v; hold[k] = [clock, EVER]; }
    pull(k, grip.v + (n ? dy / n : (dx * RANGE[k].per) / wide));
  });
  const letGo = (ev: PointerEvent) => { const g = grip; if (!g) return; grip = undefined; if (g.v !== undefined) hold[g.k][1] = clock; else if (g.of === 'word' && ev.type === 'pointerup') field.focus({ preventScroll: ev.pointerType === 'mouse' }); if (mine) go(); };
  for (const n of ['pointerup', 'pointercancel', 'lostpointercapture'] as const) show.addEventListener(n, letGo); show.addEventListener('pointerleave', () => { if (!grip) look(undefined); });

  field.disabled = false; field.placeholder = size.dataset.own = plain; undo.disabled = true; new ResizeObserver(() => { fit(); measure(); }).observe(card); fit(); measure(); tell();
  // The window comes out from behind its code as soon as the first of the tile is on the screen, so nobody who scrolls slowly finds an empty place there. Whoever has seen it already does not see it go, and on a phone it is there
  if (!still.matches && !narrow.matches && card.getBoundingClientRect().top > innerHeight) { show.classList.add('yours-behind'); const o = new IntersectionObserver((r) => { if (!r[r.length - 1].isIntersecting) return; o.disconnect(); show.classList.remove('yours-behind'); }, { rootMargin: '0px 0px -24px 0px' }); o.observe(card); }

  /* The scene. It goes on from what is there */
  let n = 0; const settle = (to: Look) => { lines.word.face.classList.remove('yours-types'); if (mine) return; Object.assign(here, to); paint(9, (k) => to[k], idle(), to.word); tell(); };
  const scene: Scene = (s) => { measure(); const first = !n, to = LOOKS[n++ % (LOOKS.length + 1)]; return to ? change(s, { ...here }, to, first) : back(s, { ...here }); };
  function change({ point, at, far }: Stage, from: Look, to: Look, first: boolean): Round {
    // rounder than they are they get by way of square, so that both ends are seen
    const via = to.round > from.round, a = first ? .75 : .5, r = a + 1.22, h = r + (via ? 1.3 : 1), W = h + 1, LETTER = .06, typed = to.word, TYPED = W + .12 + typed.length * LETTER, END = TYPED + 1, G: Record<Key, [number, number]> = { accent: [a, a + .78], round: [r, h - .4], high: [h, h + .56] };
    const grab = (k: Key) => at(lines[k].face, .58, .82), start = { accent: grab('accent'), round: grab('round'), high: grab('high') }, goal = (k: Key, v: number): [number, number] => [start[k][0] + ((v - from[k]) / RANGE[k].per) * wide, start[k][1]], [wx, wy] = at(lines.word.face, .5, .8);
    const way: Way = [[a - .52, ...far(.2, 1.1)], [a - .05, ...start.accent, .48, .14], [a + .74, ...goal('accent', to.accent), .72, 0], [r - .05, ...start.round, .38, -.2], ...(via ? ([[r + .32, ...goal('round', 0), .34, 0]] as Way) : []), [h - .44, ...goal('round', to.round), .5, 0],
      [h - .05, ...start.high, .34, -.2], [h + .52, ...goal('high', to.high), .5, 0], [W - .08, wx, wy, .36, -.2], [W + .45, wx + 34 * wide, wy + 26 * wide, .38, 0], [END - .15, ...far(.34, 1.12), .7, .1]];
    // the value goes with the pointer
    const val = (k: Key, t: number) => (t <= G[k][0] ? from[k] : clamp(from[k] + ((along(way, Math.min(t, G[k][1]))[0] - start[k][0]) * RANGE[k].per) / wide, RANGE[k].min, RANGE[k].max)), held: Hold = { ...G, word: [W, TYPED + .3] };
    return { long: END, end: () => settle(to), draw(t) {
      const text = t < W ? from.word : typed.slice(0, clamp(Math.floor((t - W - .12) / LETTER) + 1, 0, typed.length)); Object.assign(here, { accent: val('accent', t), round: val('round', t), high: val('high', t), word: text });
      paint(t, (k, ago) => val(k, t - ago), held, text); lines.word.face.classList.toggle('yours-types', t > W + .04 && t < TYPED + .3); point(t, way, [...KEYS.map((k) => clamp(t, ...G[k])), W]); if (t >= END) settle(to);
    } };
  }
  /** Undo is pressed, and all four go back at once */
  function back({ point, at, far }: Stage, from: Look): Round {
    const T = .95, zero = Math.round(from.accent / N) * N, val = (k: Key, t: number) => lerp(from[k], k === 'accent' ? zero : HOME[k], smooth((t - T - .06 - KEYS.indexOf(k) * .05) / .5)), held = Object.fromEntries(ALL.map((k, i) => [k, [T + .03 + i * .05, T + .5 + i * .05]])) as Hold;
    const way: Way = [[.05, ...far(.5, 1.12)], [T - .15, ...at(undo, .55, .62), .72, -.14], [T + 1.35, ...far(.42, 1.14), .8, .16]], END = T + 1.5;
    return { long: END, end: () => { undo.style.removeProperty('scale'); settle(HOME); }, draw(t) {
      const text = from.word.slice(0, clamp(from.word.length - Math.floor((t - T - .08) / .04), 0, from.word.length)); Object.assign(here, { accent: val('accent', t), round: val('round', t), high: val('high', t), word: text });
      paint(t, (k, ago) => val(k, t - ago), held, text); set(undo, 'scale', (1 - .08 * tap(t, T)).toFixed(3)); point(t, way, [T]); if (t >= END) settle(HOME);
    } };
  }
  scene.stays = true; return scene;
}
