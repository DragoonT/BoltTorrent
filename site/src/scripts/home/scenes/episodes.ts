// New episodes come by themselves. One press on "Download new episodes": what the page had filled in flies together into a rule, and the button stretches out and is the first episode. Then nobody touches anything any
// more. The leaves of the calendar fall, and each day on which an episode comes out is a lemon leaf that is pulled out of the calendar into the list. The season ends, a whole winter falls, and the next season comes too.
//  .75 the press · 1.0 to 1.6 the first week · 1.7 2.2 2.6 2.95 an episode comes · 3 to 4.4 fourteen weeks without one · 4.5 the next season · from the second time on all of it runs back first
import { fill as draws } from '../../../app/lazy';
import { came, SERIES } from '../../../app/views/serial';
import { lang } from '../../../i18n/t';
import { langs } from '../../../i18n/langs';
import { $, $$, clamp, mover, narrow, still, wake } from '../../util';
import type { Scene } from '../acts';
import type { Way } from '../pointer';
import { give, Hand, hover, into, io, lerp, out, smooth, spring, tap, thud } from '../time';

const PRESS = .75, LONG = 5.7, BACK = .6, H = 56, RULE = 62;
/** The day of each episode, counted from the press, and the moment its leaf is pulled out */
const DAYS = [0, 7, 14, 21, 28, 126], PULLED = [PRESS, 1.7, 2.2, 2.6, 2.95, 4.5], LANDS = .28, FALLS = .42;
const FIRST = Date.UTC(2026, 8, 4), tag = langs[lang].tag, SHORT = 'Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split(' ');
const date = (d: number) => new Date(FIRST + d * 864e5), kept = new Map<number, string[]>();
/** The month, the number and the weekday of a day, in the language of the page */
const leafOf = (d: number) => { let l = kept.get(d); if (!l) { const say = (o: Intl.DateTimeFormatOptions) => date(d).toLocaleDateString(tag, { timeZone: 'UTC', ...o }); kept.set(d, (l = [say({ month: 'long' }), String(date(d).getUTCDate()), say({ weekday: 'long' })])); } return l; };

export function episodes(card: HTMLElement, taken: () => void): Scene {
  const stage = $('.ep-stage', card), pad = $<HTMLButtonElement>('.ep-pad', card), top = $('.ep-leaf', pad), heap = $$('.ep-heap .ep-leaf', card), h = new Hand(), heaped = new Set(heap.map((e) => +e.dataset.day!));
  const make = (cls: string, html = '') => { const e = document.createElement('span'); e.className = cls; e.innerHTML = html; e.setAttribute('aria-hidden', 'true'); e.style.visibility = 'hidden'; stage.append(e); return e; };
  const paper = '<b></b><i></i><small></small>', falling = Array.from({ length: 16 }, () => make('ep-leaf ep-falls', paper)), plates = [0, 1, 2].map(() => { const e = make('ep-plate', `<span class="ep-leaf">${paper}</span>`); return { e, leaf: e.firstElementChild as HTMLElement }; });
  const write = (e: HTMLElement, d: number) => { if (e.dataset.day === String(d) && e.dataset.said) return; e.dataset.day = String(d); e.dataset.said = '1'; leafOf(d).forEach((s, i) => { e.children[i].textContent = s; }); };

  /** When each leaf leaves the calendar, and which of them are seen on their way: when a winter falls, one in a few is enough */
  const torn: number[] = [], seen: number[] = [], outs = DAYS.map((d, i) => ({ d, name: came[i][0], at: PULLED[i], lands: PULLED[i] + (i ? LANDS : .36), e: undefined as HTMLElement | undefined }));
  function fill(from: number, to: number, a: number, b: number) { const n = to - from; for (let i = 0; i < n; i++) { const p = n > 1 ? i / (n - 1) : 1, T = lerp(a, b, n > 20 ? Math.asin(2 * p - 1) / Math.PI + .5 : p); torn[from + i] = T; if (!seen.length || T - torn[seen[seen.length - 1]] > .036 || heaped.has(from + i)) seen.push(from + i); } }
  fill(0, 7, 1, 1.56); for (let r = 1; r < outs.length; r++) { torn[outs[r].d] = outs[r].at; if (r + 1 < outs.length) fill(outs[r].d + 1, outs[r + 1].d, outs[r].at + .06, outs[r + 1].at - (r < 4 ? .1 : .16)); }

  let app: HTMLElement | undefined, clock = LONG, until = LONG, calm = 0, mine = false, box = { P: [0, 0, 0, 0], R: [0, 0, 0, 0], w: 0, h: 0, k: 1, wide: 430 }, list: HTMLElement, page: Record<string, HTMLElement> = {}, flies: { e: HTMLElement; from: number[]; to?: number[] }[] = [], filled: HTMLElement[] = [], button = [0, 0, 0, 0];
  /** Where the calendar and the first line of the list are, as [left, top, right, bottom] on the stage */
  function measure() {
    const b = stage.getBoundingClientRect(), ser = $('.ser', stage), a = ser.getBoundingClientRect(), k = a.width / ser.offsetWidth, y = a.top - b.top + RULE * k, { offsetLeft: x, offsetTop: over, offsetWidth: w, offsetHeight: high } = pad;
    box = { P: [x, over + parseFloat(getComputedStyle(pad).paddingTop), x + w, over + high], R: [a.left - b.left, y, x + 2, y + H * k], w: b.width, h: b.height, k, wide: ser.offsetWidth }; rests.clear();
  }
  function begin(win: HTMLElement) {
    if (app) return; app = win; list = $('.ser-list', app); $$('.ser-one', app).reverse().forEach((e, i) => { outs[i].e = e; });
    page = { all: $('.ser-page', app), rule: $('.ser-rule', app), knob: $('.ser-rule .a-switch', app), said: $('.ser-rule > span:last-child', app), go: $('.ser-page .a-dbtn', app) };
    // the three things that were filled in, and their places in the rule
    const ser = $('.ser', app), text = (e: Element, word: string) => { const r = document.createRange(), n = [...e.childNodes].find((x) => x.nodeType === 3 && x.textContent!.includes(word))!, at = n.textContent!.lastIndexOf(word); r.setStart(n, at); r.setEnd(n, at + word.length); const o = ser.getBoundingClientRect(), q = r.getBoundingClientRect(), k = o.width / ser.offsetWidth; return [(q.left - o.left) / k, (q.top - o.top) / k, q.height / k]; };
    const line = $('small', page.rule), which = $('.a-select > span', page.all), before = which.textContent!.replace('S02E06', '').trim(), fields: [Element, string, Element?][] = [[$('.a-field > span', page.all), SERIES, $('b', page.rule)], [which, 'S02E06', line], [$('.ser-chip.on', page.all), '1080p', line], [which, before]];
    flies = fields.map(([a, word, b]) => { const e = document.createElement('sc-part'); e.className = 'ser-fly'; e.textContent = word; e.setAttribute('aria-hidden', 'true'); ser.append(e); return { e, from: text(a, word), to: b && text(b, word) }; }); filled = fields.map(([a]) => a as HTMLElement);
    const o = ser.getBoundingClientRect(), b = page.go.getBoundingClientRect(), k = o.width / ser.offsetWidth; button = [(b.left - o.left) / k, (b.top - o.top) / k, (b.right - o.left) / k, (b.bottom - o.top) / k];
  }

  /** Everything at the moment t */
  function draw(t: number) {
    const { P, R, k, w, h: high } = box, wide = P[2] - P[0], tall = P[3] - P[1]; let day = 0; while (day < torn.length && torn[day] <= t) day++;
    // the calendar: the leaf on top, and the pad feels each of them go
    write(top, day); h.cls(top, 'ep-lemon', outs.some((o) => o.d > 0 && o.d === day)); const last = day ? t - torn[day - 1] : 9; h.put(pad, { x: narrow.matches ? (w - P[0] + 12) * (1 - out(t, PRESS + .02, PRESS + .4)) : 0, y: 2.5 * Math.exp(-14 * last) * Math.sin(40 * last) });
    const whirl = (d: number) => { const r = Math.sin(d * 12.9898) * 43758.5453; return (r - Math.floor(r)) * 2 - 1; };
    heap.forEach((e) => {
      const q = t - torn[+e.dataset.day!]; h.style(e, 'visibility', q > 0 ? 'visible' : 'hidden'); if (q <= 0) return;
      const f = clamp(q / FALLS), z = Math.max(0, q - FALLS), [x, y, r] = rest(e); h.put(e, { x: lerp(P[0], x, out(f, 0, 1)), y: lerp(P[1], y, f * f) - 7 * Math.abs(Math.sin(15 * z)) * Math.exp(-9 * z), r: r * smooth(f) });
    });
    let n = 0; for (const d of seen) { const q = t - torn[d]; if (q <= 0) break; if (q > .5 || heaped.has(d)) continue; const e = falling[n++], u = whirl(d), lift = smooth(q / .08); if (!e) break; write(e, d); h.style(e, 'visibility', 'visible'); h.put(e, { x: P[0] + (u * wide * 1.1 - 26) * q, y: P[1] - 7 * lift + 2.5 * high * q * q, r: -4 * lift + u * 130 * q }); } for (; n < falling.length; n++) h.style(falling[n], 'visibility', 'hidden');

    // the list: whoever lands pushes the others down, and its lemon goes into its tick when the next one comes
    const count = outs.length; outs.forEach((o, i) => {
      const e = o.e; if (!e) return; const q = t - o.lands, lit = e.lastElementChild as HTMLElement, y = outs.reduce((a, x, j) => (j > i ? a + give(t, x.lands - .14, 0, 2.2, .86) : a), 0) * H, next = outs[i + 1], c = next ? io(t, next.lands - .1, next.lands + .22) : 0;
      h.style(e, 'visibility', q >= 0 && y < 460 ? 'visible' : 'hidden'); if (q < 0 || y >= 460) return; h.put(e, { y: y - (count - 1 - i) * H + outs.reduce((a, x, j) => (j > i ? a + thud(t, x.lands + .05, j - i - 1, 2) : a), 0) });
      // the band comes out on the other side of the calendar
      const past = box.wide - (R[2] - R[0]) / k, right = q < .16 ? past * (1 - out(q, 0, .16)) : 0; h.style(lit, 'clip-path', c > 0 ? `inset(${lerp(0, 16, c).toFixed(1)}px ${lerp(0, box.wide - 42, c).toFixed(1)}px ${lerp(0, 16, c).toFixed(1)}px ${lerp(0, 18, c).toFixed(1)}px round ${(12 * c).toFixed(1)}px)` : right > .1 ? `inset(0 ${right.toFixed(1)}px 0 0)` : 'none');
      const inside = lit.children; h.put(inside[1] as HTMLElement, { x: -14 * (1 - out(q, 0, .2)), o: out(q, -.02, .12) }); h.put(inside[0] as HTMLElement, { s: q < .7 ? Math.max(0, spring(q - .05, 2.6, .55)) : 1 });
    });
    // what is on its way: out of the button, or out of the calendar
    let p = 0; for (const o of outs) {
      const q = t - o.at, long = o.lands - o.at; const leafy = o.d > 0; if (q < (leafy ? 0 : .02) || q >= long || p > 2) continue; const { e, leaf } = plates[p++], A = leafy ? P : button.map((v, j) => v * k + (j % 2 ? box.R[1] - RULE * k : R[0])), f = q / long, l = out(f, 0, 1), m = smooth(f), a = [lerp(A[0], R[0], l), lerp(A[1], R[1], m), lerp(A[2], R[2], leafy ? smooth(f * 1.15 - .15) : out(f, 0, 1)), lerp(A[3], R[3], m)];
      h.style(e, 'visibility', 'visible'); h.style(e, 'clip-path', `inset(${a[1].toFixed(1)}px ${(w - a[2]).toFixed(1)}px ${(high - a[3]).toFixed(1)}px ${a[0].toFixed(1)}px round ${lerp(leafy ? 14 : 8 * k, 0, smooth(f * 1.4 - .4)).toFixed(1)}px)`);
      h.style(leaf, 'visibility', leafy ? 'visible' : 'hidden'); if (leafy) { write(leaf, o.d); h.put(leaf, { x: lerp(P[0], R[0] + 56 * k - wide * .42, l), y: lerp(P[1], (R[1] + R[3]) / 2 - tall * .5 + 12 * k, m), s: lerp(1, .14, m), o: 1 - smooth((f - .7) / .3) }); }
    } for (; p < plates.length; p++) { h.style(plates[p].e, 'visibility', 'hidden'); h.style(plates[p].leaf, 'visibility', 'hidden'); }

    // the page folds up into the rule
    const q = t - PRESS, fold = io(q, .06, .36), there = q > .4; h.style(page.all, 'visibility', fold < 1 ? 'visible' : 'hidden'); if (fold < 1) { h.style(page.all, 'clip-path', `inset(0 0 ${((844 - lerp(307, RULE, fold))).toFixed(1)}px)`); [...page.all.children].forEach((e, i) => { if (e !== page.go) h.put(e as HTMLElement, { y: -26 * into(q, .02, .26), o: 1 - smooth((q - .02 - i * .015) / .14) }); }); }
    h.style(page.go, 'visibility', q > .02 ? 'hidden' : fold < 1 ? 'visible' : 'hidden'); h.put(page.go, { s: 1 - .06 * tap(t, PRESS) + .02 * hover(t, PRESS) }); h.style(page.said, 'visibility', there ? 'visible' : 'hidden'); h.put(page.knob, { s: 1.12 * Math.max(0, spring(q - .2, 2.1, .6)) });
    flies.forEach(({ e, from, to }, i) => { const f = smooth((q - .05 - i * .02) / .3), on = q > .02 && !there; h.style(e, 'visibility', on ? 'visible' : 'hidden'); if (on) h.put(e, to ? { x: lerp(from[0], to[0], f), y: lerp(from[1], to[1], f) - 10 * Math.sin(Math.PI * f), s: lerp(1, to[2] / from[2], f) } : { x: from[0], y: from[1], o: 1 - q / .12 }); }); filled.forEach((e) => h.style(e, 'visibility', q > .02 ? 'hidden' : 'inherit'));
  }
  /** Where a leaf of the heap lies: the page says it in rem from the right lower corner, and on a phone they lie closer */
  const rests = new Map<HTMLElement, number[]>(), rest = (e: HTMLElement) => { let r = rests.get(e); if (!r) { const u = parseFloat(getComputedStyle(document.documentElement).fontSize) * (parseFloat(getComputedStyle(e).getPropertyValue('--near')) || 1), v = (n: string) => parseFloat(e.style.getPropertyValue(n)); rests.set(e, (r = [box.w - v('--x') * u - e.offsetWidth / 2, box.h - v('--y') * u - e.offsetHeight / 2, v('--r')])); } return r; };

  /** The visitor lets a week go by: seven more leaves, and the next episode. After the tenth it takes until the next season. Whoever presses while the scene still plays does not wait for it: what is left of it runs by first */
  async function week() {
    await draws($('.win', stage)); const say = lang === 'ru' ? (await import('../../../app/russian')).say : undefined; begin($('.app', stage)); const first = !mine; if (first) { mine = true; taken(); measure(); }
    const last = outs[outs.length - 1], [, season, n] = /S(\d+)E(\d+)/.exec(last.name)!, over = +n === 10, two = (v: number) => String(v).padStart(2, '0'), name = over ? `S${two(+season + 1)}E01` : `S${season}E${two(+n + 1)}`, d = last.d + (over ? 98 : 7);
    const from = Math.max(clock + .01, last.at + .06); if (first) calm = from; const long = (over ? 1.1 : .42) * (from - clock > .3 ? .55 : 1), at = from + long + .1, e = last.e!.cloneNode(true) as HTMLElement, line = `${date(d).getUTCDate()} ${SHORT[date(d).getUTCMonth()]} · ${came[d % came.length][2]}`;
    e.classList.remove('ser-new'); e.removeAttribute('style'); $$('[style]', e).forEach((x) => x.removeAttribute('style')); $$('b', e).forEach((x) => { x.textContent = `${SERIES} ${name} 1080p`; }); $$('small', e).forEach((x) => { x.textContent = say?.(line) ?? line; }); list.prepend(e);
    fill(torn.length, d, from, from + long); torn[d] = at; outs.push({ d, name, at, lands: at + LANDS, e }); if (outs.length > 14) outs.shift()!.e!.remove(); until = at + LANDS + 1; $('[role=status]', stage).textContent = `${SERIES} ${name}`; if (still.matches) draw((clock = until)); else wake();
  }
  pad.addEventListener('click', () => void week()); mover((dt) => { if (!mine || clock >= until) return false; clock += dt * (clock < calm ? clamp((calm - clock) * 6 + 1, 1, 12) : 1); draw(clock); return true; });
  new ResizeObserver(() => { if (!app) return; measure(); draw(clock); }).observe(stage);

  const scene: Scene = (stageOf) => {
    begin(stageOf.app); measure(); const again = stageOf.times > 0 ? BACK : 0, { point, far, at } = stageOf, [bx, by] = at(page.go, .5, .62), way: Way = [[.02, ...far(.86, 1.1)], [PRESS - .13, bx, by, .6, .16], [PRESS + 1.15, ...far(-.12, 1.04), .9, -.18]];
    return { long: LONG + again, draw(q) { const t = q - again; clock = t < 0 ? LONG * (1 - smooth(q / again)) : t; draw(clock); point(t, narrow.matches ? [[0, 0, 0], [0, 0, 0]] : way, [PRESS]); }, end() { if (!mine) draw((clock = LONG)); } };
  };
  scene.opens = .5; scene.stays = true; scene.until = 3.1; return scene;
}
