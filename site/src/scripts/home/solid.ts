// The plug. The window hangs on a cable that is plugged into the tile with the tests, and whoever pulls it out plays one of them: the window is black at once, the plug goes back, and every percent is where it was. The wheel of names says
// beforehand which test that is. Our pointer does it first; after that the plug is the visitor's. Places are counted in rem from the corner of the part, so a large screen and a phone fall equally fast.
//  0 to 1.4 the names go round once, and each that passes is counted · .8 our pointer comes · 1.95 it pulls, and it is dark · 2.5 the plug is in, and a drop of lemon runs through the cable · 2.7 the window is back · 3.1 ok, and the count is whole
import { mb, pass } from '../../app/alive';
import { speed, torrents, type Torrent } from '../../app/demo';
import { lang, num, t } from '../../i18n/t';
import { $, $$, clamp, mover, narrow, onScreen, still, unit, wake } from '../util';
import type { Scene } from './acts';
import { along, Pointer, type Way } from './pointer';
import { Hand, io, lerp, out, smooth, spring, thud } from './time';

type P = [x: number, y: number];
/** One step of the fall, the weight, what the air takes, and in how many pieces the cable is */
const STEP = 1 / 240, G = 230, KEEP = Math.exp(-2.1 * STEP), N = 24;
/** The plug in rem: from where the cable goes in to its front, and half its height (solid.css) */
const LONG = 7.9, HALF = 3;
/** How long the drop is in the cable, and when the window is there after the plug is in */
const RUN = .15, LIT = .1, ON = .21;
const away = ([a, b]: P, [c, d]: P) => Math.hypot(a - c, b - d);

/** The cable: a chain of points that falls, swings and is a little stiff. 0 is at the window, N where it goes into the plug, N + 1 the middle of the plug's front */
class Cable {
  private x = new Float64Array(N + 2); private y = new Float64Array(N + 2); private ox = new Float64Array(N + 2); private oy = new Float64Array(N + 2);
  from: P = [0, 0]; seg = 1; floor = 0; wall = 0;
  /** Roughly where it hangs. The rest it finds by itself */
  lay(to: P) { for (let i = 0; i < N + 2; i++) { const q = Math.min(1, i / N); this.x[i] = this.ox[i] = lerp(this.from[0], to[0], q); this.y[i] = this.oy[i] = Math.min(this.floor, lerp(this.from[1], to[1], q) + 9 * q * (1 - q)); } }
  take(c: Cable) { for (const n of ['x', 'y', 'ox', 'oy'] as const) this[n].set(c[n]); this.from = c.from; this.seg = c.seg; this.floor = c.floor; this.wall = c.wall; }
  /** Two points at a distance d. a, b: how easily each gives way */
  private tie(i: number, j: number, d: number, a: number, b: number, k = 1) { const { x, y } = this, dx = x[j] - x[i], dy = y[j] - y[i], l = Math.hypot(dx, dy) || 1e-6, m = ((l - d) / l / (a + b)) * k; x[i] += dx * m * a; y[i] += dy * m * a; x[j] -= dx * m * b; y[j] -= dy * m * b; }
  private lean(i: number, tx: number, ty: number, k: number) { this.x[i] += (tx - this.x[i]) * k; this.y[i] += (ty - this.y[i]) * k; }
  /** held: somebody has the plug, a hand or the socket. Without that it falls like everything else */
  step(held?: { front: P; turn: number }) {
    const { x, y, ox, oy, from } = this, own = held ? N : N + 2, w = held ? 0 : .09, seg = held ? this.seg * Math.max(1, away([held.front[0] - Math.cos(held.turn) * LONG, held.front[1] - Math.sin(held.turn) * LONG], from) / this.long) : this.seg;
    for (let i = 1; i < own; i++) { const vx = (x[i] - ox[i]) * KEEP, vy = (y[i] - oy[i]) * KEEP; ox[i] = x[i]; oy[i] = y[i]; x[i] += vx; y[i] += vy + G * STEP * STEP; }
    if (held) { const { front: [fx, fy], turn } = held; for (const i of [N, N + 1]) { ox[i] = x[i]; oy[i] = y[i]; } x[N + 1] = fx; y[N + 1] = fy; x[N] = fx - Math.cos(turn) * LONG; y[N] = fy - Math.sin(turn) * LONG; }
    x[0] = from[0]; y[0] = from[1];
    for (let n = 0; n < 14; n++) {
      // it comes out of the window straight down, and goes into the plug along the plug's own axis
      const l = Math.hypot(x[N + 1] - x[N], y[N + 1] - y[N]) || 1, dx = ((x[N + 1] - x[N]) / l) * seg, dy = ((y[N + 1] - y[N]) / l) * seg; this.lean(1, from[0], from[1] + seg, .45); this.lean(N - 1, x[N] - dx, y[N] - dy, .45); this.lean(N - 2, x[N] - 2 * dx, y[N] - 2 * dy, .08);
      for (let i = 0; i < N; i++) this.tie(i, i + 1, seg, i ? 1 : 0, i + 1 === N ? w : 1);
      for (let i = 0; i < N - 1; i++) if (Math.hypot(x[i + 2] - x[i], y[i + 2] - y[i]) < 1.94 * seg) this.tie(i, i + 2, 1.94 * seg, i ? 1 : 0, i + 2 === N ? w : 1, .22);
      if (!held) this.tie(N, N + 1, LONG, 1, 1);
    }
    for (let i = 1; i < own; i++) { const low = this.floor - (i < N ? 0 : HALF - .4); if (y[i] > low) { y[i] = low; ox[i] += (x[i] - ox[i]) * .35; } if (i >= N) { x[i] = clamp(x[i], 1.5, this.wall); const v = Math.hypot(x[i] - ox[i], y[i] - oy[i]) / STEP; if (v > 60) { ox[i] = lerp(x[i], ox[i], 60 / v); oy[i] = lerp(y[i], oy[i], 60 / v); } } }
  }
  /** Whatever loops it has thrown, it finds back to where it rested */
  settle(c: Cable, k: number) { for (let i = 1; i < N; i++) { const mx = (c.x[i] - this.x[i]) * k, my = (c.y[i] - this.y[i]) * k; this.x[i] += mx; this.y[i] += my; this.ox[i] += mx * .8; this.oy[i] += my * .8; } }
  /** How far it is from there at the worst place; and straight there, past all its laws: a loop that has drawn itself tight does not come undone by falling */
  far(c: Cable) { let m = 0; for (let i = 1; i < N; i++) m = Math.max(m, Math.hypot(c.x[i] - this.x[i], c.y[i] - this.y[i])); return m; }
  ease(c: Cable, k: number) { for (let i = 1; i < N + 2; i++) { this.ox[i] = this.x[i] += (c.x[i] - this.x[i]) * k; this.oy[i] = this.y[i] += (c.y[i] - this.y[i]) * k; } }
  /** Throws the plug: its front and its end, in rem a second */
  push(front: P, end: P) { [end, front].forEach(([vx, vy], i) => { this.ox[N + i] = this.x[N + i] - vx * STEP; this.oy[N + i] = this.y[N + i] - vy * STEP; }); }
  /** The page has jerked, and it comes after */
  sway(v: number) { for (let i = 1; i < N; i++) this.oy[i] -= v * STEP * Math.sin((Math.PI * i) / N); }
  get long() { return this.seg * N; }
  get speed() { let v = 0; for (let i = 1; i < N; i++) v = Math.max(v, Math.hypot(this.x[i] - this.ox[i], this.y[i] - this.oy[i])); return v / STEP; }
  get front(): P { return [this.x[N + 1], this.y[N + 1]]; }
  get turn() { return Math.atan2(this.y[N + 1] - this.y[N], this.x[N + 1] - this.x[N]); }
  path(k: number) { const at = (i: number, j = i) => `${(((this.x[i] + this.x[j]) / 2) * k).toFixed(1)} ${(((this.y[i] + this.y[j]) / 2) * k).toFixed(1)}`; let d = `M${at(0)}L${at(0, 1)}`; for (let i = 1; i < N; i++) d += `Q${at(i)} ${at(i, i + 1)}`; return `${d}L${at(N)}`; }
}

const NS = 'http://www.w3.org/2000/svg';
export function solid(card: HTMLElement, taken: () => void): Scene {
  const win = $('.solid-win', card), tile = $('.solid-tile', card), plug = $('.solid-plug', card), boot = $('.solid-boot', card), what = $('.solid-what', card), count = $('[data-n]', card), whole = +count.textContent!.replace(/\D/g, '');
  const layer = (cls: string, parts: string[]) => { const svg = document.createElementNS(NS, 'svg'); svg.setAttribute('class', cls); svg.setAttribute('aria-hidden', 'true'); card.append(svg); return parts.map((c) => { const p = document.createElementNS(NS, 'path'); p.setAttribute('class', c); p.setAttribute('pathLength', '100'); svg.append(p); return p; }); };
  const cords = layer('solid-cable', ['solid-under', 'solid-line', 'solid-lump', 'solid-drop']), sparks = layer('solid-spark', Array<string>(8).fill('solid-shard'));

  /* Where everything rests */
  const cable = new Cable(), calm = new Cable(); let k = 16, S: P = [0, 0], base = 0, D: P = [1, 0];
  const measure = () => {
    const at = (e: HTMLElement): P => { let x = 0, y = 0; for (let n: HTMLElement | null = e; n && n !== card; n = n.offsetParent as HTMLElement | null) { x += n.offsetLeft; y += n.offsetTop; } return [x / k, y / k]; };
    k = unit() * 16; base = ((parseFloat(getComputedStyle(plug).getPropertyValue('--base')) || 0) * Math.PI) / 180; D = [Math.cos(base), Math.sin(base)]; const p = at(plug), b = at(boot), down = base > 0; S = [p[0] + LONG, p[1] + HALF];
    calm.from = [b[0] + boot.offsetWidth / 2 / k, b[1] + boot.offsetHeight / k]; calm.floor = (down ? S[1] : card.offsetHeight / k) - .45; calm.wall = down ? card.offsetWidth / k - HALF : S[0] - 2.2; const end: P = [S[0] - D[0] * LONG, S[1] - D[1] * LONG];
    calm.seg = (away(end, calm.from) * (down ? 1.45 : 1.2)) / N; calm.lay(end); for (let i = 0; i < 600; i++) calm.step({ front: S, turn: base }); cable.take(calm);
  };

  /* The plug: in the socket, in a hand, on its own, or on its way home. stuck: its pins are still in */
  let clock = 0, where: 'in' | 'held' | 'free' | 'home' = 'in', since = 0, front: P = S, was: P = S, turn = 0, spin = 0, stuck = true, loose = 0, looseV = 0, loosen = 0, small = 0, smallV = 0, fall = .3, hand: P | undefined, hold: P = [0, 0], power = true, knot = false, cutAt = -99, backAt = -99, onAt = -99;
  let left: { front: P; turn: number; v: P } = { front: S, turn: 0, v: [0, 0] };
  const go = (to: typeof where) => { where = to; since = clock; };
  const cut = () => { stuck = false; if (!power) return; power = false; cutAt = clock; noted = [now()]; win.classList.add('solid-dark'); };
  const grab = (at: P) => { const c = Math.cos(turn), s = Math.sin(turn), x = at[0] - front[0], y = at[1] - front[1]; hand = at; hold = [x * c + y * s, y * c - x * s]; stuck = where === 'in'; go('held'); };
  /** The hand opens. The plug falls for a moment, then something draws it home */
  const drop = (time = .3) => { hand = undefined; fall = time; if (where === 'held') go(stuck ? 'in' : 'free'); };
  const kick = () => { cut(); fall = .3; go('free'); cable.push([-D[0] * 36 - D[1] * 22, -D[1] * 34 - 17 * D[0]], [-D[0] * 34 - D[1] * 12, -D[1] * 26 - 5 * D[0]]); };
  const home = () => { left = { front, turn: base + Math.atan2(Math.sin(turn - base), Math.cos(turn - base)), v: [(front[0] - was[0]) / STEP, (front[1] - was[1]) / STEP] }; go('home'); };
  function step() {
    clock += STEP; const old = front; smallV += (((hand && stuck ? 1 : 0) - small) * 2600 - 46 * smallV) * STEP; small += smallV * STEP;
    if (where === 'in') {
      // pointed at, it comes loose a little
      looseV += ((loosen - loose) * 680 - 27 * looseV) * STEP; loose = Math.max(0, loose + looseV * STEP); front = [S[0] - D[0] * loose, S[1] - D[1] * loose]; turn = base; spin = 0; if (!power && clock - backAt > ON) { power = true; onAt = clock; noted[1] = now(); win.classList.remove('solid-dark'); }
    } else if (where === 'held' && hand) {
      const c = Math.cos(turn), s = Math.sin(turn), to: P = [hand[0] - hold[0] * c + hold[1] * s, hand[1] - hold[0] * s - hold[1] * c], ex = to[0] - S[0], ey = to[1] - S[1], pull = -(ex * D[0] + ey * D[1]), side = ey * D[0] - ex * D[1];
      if (stuck && (pull > 1.5 || Math.hypot(pull, side) > 3)) cut();
      if (stuck) { const o = Math.max(0, pull) * .34; front = [lerp(front[0], S[0] - D[0] * o, .2), lerp(front[1], S[1] - D[1] * o, .2)]; turn = lerp(turn, base + clamp(side * .02, -.05, .05), .15); }
      else {
        // the cable gives a little when it is tight, and then the plug slips out of the hand
        const m = 1 - Math.exp(-48 * STEP), end: P = [to[0] - c * LONG, to[1] - s * LONG], d = away(end, cable.from), over = Math.max(0, d - cable.long), q = over ? (over - 4 * (1 - Math.exp(-over / 5))) / d : 0, tight = smooth((d / cable.long - .88) / .12); if (over > 13) { drop(.4); return void cable.step(); }
        front = [lerp(front[0], to[0] - (end[0] - cable.from[0]) * q, m), lerp(front[1], to[1] - (end[1] - cable.from[1]) * q, m)];
        const near = away(front, S), vx = (front[0] - was[0]) / STEP, vy = (front[1] - was[1]) / STEP, free = base - .26 * clamp(near / 7) - clamp(vy * .006, -.4, .4) + clamp(vx * .004, -.3, .3), taut = Math.atan2(front[1] - cable.from[1], front[0] - cable.from[0]), aim = free + Math.atan2(Math.sin(taut - free), Math.cos(taut - free)) * tight;
        spin += ((aim - turn) * 190 - 13 * spin) * STEP; turn += spin * STEP; if (clock - cutAt > .25 && near < 1.8) { hand = undefined; home(); }
      }
    } else if (where === 'home') {
      const T = clamp(.15 + away(left.front, S) / 120, .1, .36), q = clamp((clock - since) / T), e = q ** 1.8, n = 1 - e; turn = lerp(left.turn, base, smooth(q / .62));
      front = [0, 1].map((i) => n * n * n * left.front[i] + 3 * n * n * e * (left.front[i] + left.v[i] * T * .3) + 3 * n * e * e * (S[i] - D[i] * 6.5) + e * e * e * S[i]) as P; if (q >= 1) { go('in'); stuck = true; loose = looseV = 0; backAt = clock; }
    }
    if (where === 'free') { cable.step(); front = cable.front; turn = cable.turn; if (clock - since > fall) home(); } else if (where === 'in' && !loosen && clock - backAt > .9 && cable.far(calm) > (knot ? .04 : 1.2)) { knot = true; cable.ease(calm, .02); } else { knot = false; cable.step({ front, turn }); if (where === 'in') cable.settle(calm, .035 * smooth((clock - backAt - .45) / 1.1)); }
    was = old; if (!done && power && noted.length === 2 && clock - Math.max(onAt, began + lasts) > .3) { done = true; okAt = clock; }
  }

  /* The wheel. It stands at one of the stops, and each name that goes by is run and counted once more */
  const list = $$('.solid-list li', card), R = list.length, names = list.map((e) => $('span', e)), oks = list.map((e) => $('b', e)), stops = list.flatMap((e, i) => (e.classList.contains('solid-stop') ? [i] : [])), says = $$('p', what); let less = .7, roof = 9, fits: number[] = [], shown: number[] = [];
  let stop = 0, from = stops[0], to = from, began = -99, lasts = 1, okAt = -99, done = true;
  const roll = (n: number, time: number) => { stop = (stop + n) % stops.length; from = to; to += ((stops[stop] - to) % R + R) % R || R; began = clock; lasts = time; done = false; noted = []; };
  const stood = () => clock > began + lasts;
  function wheel() {
    // it runs a little too far and falls back
    const over = Math.min(.36, (to - from) * .03), at = stood() ? to : from + (to + over - from) * (1 - (1 - clamp((clock - began) / lasts / .9)) ** 3.1) - over * io(clock, began + lasts * .76, began + lasts), near = Math.round(at), here: number[] = [];
    for (let i = near - roof - 1; i <= near + 5; i++) {
      const j = ((i % R) + R) % R, d = i - at, big = smooth(1 - Math.abs(d)), own = i === to, ok = own ? done : d < -.35, y = d * 1.95 + clamp(d, -1, 1) * .7; here.push(j); if (!shown.includes(j)) list[j].style.visibility = 'visible';
      list[j].style.transform = `translateY(${(y * k).toFixed(1)}px)`; names[j].style.transform = `scale(${lerp(Math.min(less, fits[j]), fits[j], big).toFixed(4)})`; names[j].style.opacity = lerp(d > 0 ? .4 : Math.max(.24, .52 - .022 * -d), 1, big).toFixed(3);
      put(oks[j], own && !done ? '…' : 'ok'); oks[j].style.opacity = own ? (done || stood() ? '1' : '0') : ok ? '.62' : '0'; oks[j].style.transform = `scale(${(lerp(less, 1, big) * (own && done ? lerp(1.9, 1, spring(clock - okAt, 3.4, .5)) : 1)).toFixed(4)})`;
    }
    for (const j of shown) if (!here.includes(j)) list[j].style.visibility = 'hidden'; shown = here; return at;
  }

  /* The window lives a second in each second, as long as there is power. After a start the peers have to be called first */
  const lines = $$('.solid-mini-list > div', card).map((e) => ({ name: $('span', e), bar: $('.a-meter i', e), n: $('b', e).firstChild as Text })), speeds = $$('.solid-mini-speeds .a-readout', card).map((e) => [$('b', e), $('span', e)]), [eta, many] = $$('.solid-mini-all span', card), cells = $$('dl > div', what).map((r) => $$('dd span', r));
  let all: Torrent[] = [...torrents], n = 0, part = 1, noted: string[][] = [cells[0].map((e) => e.textContent!), cells[1].map((e) => e.textContent!)]; const down = () => all.filter((x) => x.state === 'down').sort((a, b) => b.down - a.down).slice(0, lines.length), now = () => down().map((x) => `${Math.floor(x.part * 100 + 1e-4)}%`);
  const put = (e: Element, s: string) => { if (e.textContent !== s) e.textContent = s; };
  if (lang === 'ru') void import('../../app/russian').then((r) => r.keep($('.app', card)));
  function tell() {
    [all.reduce((a, x) => a + x.down, 0), all.reduce((a, x) => a + x.up, 0)].forEach((kb, i) => { const v = Math.round(kb * part); (v ? speed(v) : '0 B/s').split(' ').forEach((s, j) => put(speeds[i][j], s)); }); eta.style.opacity = part ? '' : '0';
    const list = down(), figures = now(); put(eta, `≈ ${list.reduce((a, x) => ((1 - x.part) * mb(x.size) / x.down > (1 - a.part) * mb(a.size) / a.down ? x : a)).left}`); put(many, `${list.length} downloading`); list.forEach((x, i) => { const l = lines[i]; put(l.name, x.name); if (`${l.n.data}%` !== figures[i]) l.n.data = figures[i].slice(0, -1); l.bar.style.width = `${(x.part * 100).toFixed(2)}%`; });
  }
  const second = () => { if (!power) return; n++; all = all.map((x) => pass(x, n)); if (down().length < lines.length) all = all.map((x) => (x.state === 'queued' ? { ...x, state: 'down', down: 2200, peers: 12, left: '18 min' } : x)); tell(); };

  /* Everything where it is at this moment */
  const digits = new Hand(); let told = -99;
  function paint() {
    const x = (v: number) => (v * k).toFixed(2), back = clock - backAt, gone = thud(clock, cutAt, 0, 2.2), hit = thud(clock, backAt, 0, 5) - gone, squash = back < 0 ? 0 : Math.exp(-13 * back) * Math.cos(30 * back); plug.style.transform = `translate(${x(front[0] - S[0])}px, ${x(front[1] - S[1])}px) rotate(${turn.toFixed(4)}rad) scale(${(1 - .07 * small - .1 * squash).toFixed(4)}, ${(1 - .07 * small + .05 * squash).toFixed(4)})`; tile.style.transform = Math.abs(hit) > .02 ? `translate(${(hit * D[0]).toFixed(2)}px, ${(hit * D[1]).toFixed(2)}px)` : '';
    const d = cable.path(k), q = back / RUN, run = q > 0 && q < 1.12; cords.forEach((p, i) => { if (i < 2) p.setAttribute('d', d); else { p.setAttribute('d', run ? d : ''); p.style.strokeDashoffset = String(109 * q - 100); } }); win.style.setProperty('--lit', String(cutAt > backAt ? 0 : clamp((back - RUN) / LIT)));
    // the sparks fly from the two corners where the plug strikes the edge
    sparks.forEach((p, i) => { const f = back / .36; if (f <= 0 || f >= 1) return p.setAttribute('d', ''); const up = i < 4 ? -1 : 1, a = base + up * (.62 + (i % 4) * .64), r = lerp(.4, 2.2 + 1.9 * ((i * .618) % 1), out(f, 0, .9)), l = 2.6 * (1 - f * f) + .1, w = .55 * (1 - f) + .02, c = Math.cos(a), s = Math.sin(a), ox = S[0] - D[1] * up * HALF, oy = S[1] + D[0] * up * HALF, at = (r: number, o: number) => `${x(ox + c * r - s * o)} ${x(oy + s * r + c * o)}`; p.setAttribute('d', `M${at(r, -w)}L${at(r + l, 0)}L${at(r, w)}z`); });
    const at = wheel(); if (done && mine && told !== okAt) { told = okAt; said.textContent = t('The window went black and came back. The downloads stand where they were: {list}.', { list: noted[1].join(', ') }); }
    if (done) digits.odo(count, [num(whole - 1), [okAt, num(whole)]], clock); else digits.text(count, num(whole - Math.max(1, Math.ceil(to - at - .35))));
    // the words below the name are laid on over the names that are still to come
    const open = out(clock, began + lasts * .8, began + lasts * .8 + .3) + (1 - io(clock, began, began + .12)); what.style.clipPath = open < 1 ? `inset(0 0 ${((1 - open) * 100).toFixed(1)}% 0)` : ''; if (clock > began + .12) says.forEach((p, i) => { p.hidden = i !== stop; });
    cells.forEach((r, i) => r.forEach((e, j) => { const v = noted[i]?.[j], o = out(clock, (i ? onAt + .1 : cutAt) + j * .05, (i ? onAt + .1 : cutAt) + j * .05 + .26); if (v) put(e, v); e.style.transform = `translateY(${v ? ((1 - o) * 110).toFixed(1) : 110}%)`; }));
    const p = power ? Math.round(out(clock, onAt + .12, onAt + 1.4) * 12) / 12 : 0; if (power && p !== part) { part = p; tell(); }
  }

  /* From here on the script has it */
  const said = $('[data-solid-said]'), pointer = new Pointer(card); let auto = false, mine = false, ready = false, seen = false, rest = 0, size = '', laid = () => {}; const lies = new Promise<void>((r) => { laid = r; });
  const lay = () => { card.classList.add('solid-drawn'); size = `${card.offsetWidth} ${card.offsetHeight} ${unit()}`; measure(); front = was = S; turn = base; less = narrow.matches ? .82 : .7; const box = list[0].parentElement!, high = box.clientHeight / k - parseFloat(getComputedStyle(card).getPropertyValue('--axis')) - .7; roof = Math.floor(high / 1.95 - .5); box.style.clipPath = `inset(${(high - (roof + .5) * 1.95).toFixed(2)}rem 0 0)`; const room = list[0].clientWidth - 2.6 * parseFloat(getComputedStyle(names[0]).fontSize), low = less * .85; fits = names.map((e) => { e.style.maxWidth = ''; const f = Math.min(1, room / e.offsetWidth); if (f < low) e.style.maxWidth = `${room / low}px`; return Math.max(f, low); }); ready = true; paint(); laid(); };
  const fit = () => { if (where === 'in' && power && size !== `${card.offsetWidth} ${card.offsetHeight} ${unit()}`) lay(); };
  const near = onScreen(card, (on) => { if (on) { near.disconnect(); void document.fonts.ready.then(() => { lay(); new ResizeObserver(fit).observe(card); }); } }, '90% 0px');
  let timer = 0; onScreen(card, (on) => { seen = on; clearInterval(timer); if (on && !still.matches) timer = window.setInterval(second, 1000); });
  const busy = () => where !== 'in' || !power || !done || clock - Math.max(okAt, onAt) < 1.6 || Math.abs(loosen - loose) > .002 || cable.speed > .3;
  mover((dt) => { if (auto || !ready || still.matches) return false; for (rest += dt; rest >= STEP; rest -= STEP) step(); paint(); if (busy()) return true; fit(); return false; });
  let top = scrollY, pace = 0; addEventListener('scroll', () => { const v = scrollY - top; top = scrollY; if (seen && ready && !still.matches) { cable.sway(clamp((v - pace) / k * 5, -22, 22)); if (!auto) wake(); } pace = v; }, { passive: true });

  /* The visitor's own hand */
  const place = (e: PointerEvent): P => { const r = card.getBoundingClientRect(); return [(e.clientX - r.left) / k, (e.clientY - r.top) / k]; };
  const own = () => { if (!mine) { mine = true; loosen = 0; taken(); } if (done) roll(1, .85); };
  /** Without motion: the plug is out, it is dark, and a moment later all is as it was */
  const plain = () => { if (!power) return; roll(1, .1); clock += 9; cut(); front = [S[0] - D[0] * 5, S[1] - D[1] * 5 + 1.5]; turn = base - .2; cable.lay([front[0] - Math.cos(turn) * LONG, front[1] - Math.sin(turn) * LONG]); for (let i = 0; i < 600; i++) cable.step({ front, turn }); clock += 9; paint(); setTimeout(() => { front = S; turn = base; stuck = true; cable.take(calm); backAt = clock; for (let i = 0; i < 2; i++) { clock += 9; step(); } clock += 9; paint(); }, 900); };
  plug.addEventListener('pointermove', (e) => { if (hand && mine) hand = place(e); else if (e.pointerType === 'mouse' && (e.movementX || e.movementY) && !still.matches) { loosen = .42; if (!auto) wake(); } });
  plug.addEventListener('pointerleave', () => { loosen = 0; if (!auto) wake(); });
  plug.addEventListener('pointerdown', (e) => { if (e.button || still.matches) return; own(); plug.setPointerCapture(e.pointerId); grab(place(e)); wake(); });
  // a press that did not pull it out does it all the same
  const open = () => { if (!hand || !mine) return; const pressed = stuck; drop(); loosen = 0; if (pressed) kick(); wake(); }; plug.addEventListener('pointerup', open); plug.addEventListener('pointercancel', open);
  plug.addEventListener('click', (e) => { if (still.matches) { mine = true; return plain(); } if (e.detail || where !== 'in') return; own(); kick(); wake(); });

  /* Ours comes first */
  const scene: Scene = ({ far, times }) => {
    const opening = !times, T0 = opening ? 1.95 : 1.75, T1 = T0 + .19, long = T1 + 5.4, c0 = clock, was0 = stop, to0 = to, large = clamp(card.clientWidth / 1000 * 1.75, 1.3, 2.4), [x, y]: P = [(S[0] - 2.6) * k, (S[1] + .9) * k];
    const way: Way = [[T0 - 1.2, ...far(.5, 1.12)], [T0 - .1, x, y, 1, .14], [T0 + .27, x - 10 * k, y + 2.4 * k, .3, .12], [T1 + .95, ...far(.28, 1.16), .75, .1]]; let t = -1, lost = 0, met = false;
    // our pointer waits for the plug to be on the screen, and all that time the wheel stands with the whole count
    const there = () => { const r = plug.getBoundingClientRect(); return r.top > 60 && r.bottom < innerHeight - 6; };
    const begin = () => { clock = c0; stop = was0; to = to0; where = 'in'; hand = undefined; stuck = power = done = true; win.classList.remove('solid-dark'); cutAt = backAt = onAt = okAt = began = c0 - 99; loose = looseV = loosen = small = smallV = spin = 0; front = was = S; turn = base; cable.take(calm); t = 0; };
    return { get long() { return long + lost; }, get until() { return met ? T1 + 1.2 + lost : 0; }, end() { auto = false; pointer.hide(); if (hand) drop(.16); if (!mine && !done && cutAt < began) { noted = [now(), now()]; done = true; okAt = Math.max(clock, began + lasts); } wake(); }, draw(time) {
      auto = true; if (t < 0 || time - lost < t - STEP) { lost = 0; begin(); if (opening) roll(0, 1.4); } // the count begins low before anybody sees it, or it would jump
      const over = time - lost - (T0 - 1.25); if (!met && over > 0) { if (there()) met = true; else { lost += over; for (let q = over; q > 0; q -= STEP) step(); } } const at = time - lost;
      while (t < at) { if (!t && !opening) roll(1, 1.25); t += STEP; if (!narrow.matches) { if (!hand && t >= T0 && t < T0 + STEP) grab([x / k, y / k]); if (hand) { if (t >= T1) drop(.09); else { const p = along(way, t); hand = [p[0] / k, p[1] / k]; } } } else if (t >= T0 && t < T0 + STEP) kick(); if (opening) loosen = t > T1 + 3 && t < T1 + 3.16 ? 1.1 : 0; step(); }
      paint(); if (at >= long - STEP) auto = false; const press = io(at, T0 - .09, T0) * (1 - spring(at - T1, 3.2, .45)); if (!narrow.matches) pointer.draw(at, way, { s: large * (1 - .26 * clamp(press, -.2, 1)), to: way[way.length - 1][0] });
    } };
  };
  scene.ready = () => lies; scene.stays = true; scene.opens = .5;
  return scene;
}
