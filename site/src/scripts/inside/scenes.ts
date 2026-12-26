// What happens in the window when the visitor makes a trouble. Every scene uses the program's own words, and its sums are right at every moment.
import { episodeRow, plate, whySigns } from '../../app/inside';
import { heads } from '../../app/rows';
import { columns, ic, statusBar } from '../../app/kit';
import { halfHour, torrents } from '../../app/demo';
import { vpnPane } from '../../app/views/vpn';
import { BEGIN, episodes, memory, reasons, SERIES } from '../../data/inside';
import { lang, num, t as say, w } from '../../i18n/t';
import { give, into, io, lerp, out, smooth, spring, thud } from '../home/time';
import { play } from '../home/play';
import { shards } from '../strike';
import { $, $$, clamp, still } from '../util';
import type { Ctx, Make, P, Scene } from './stage';

const three = ['arch', 'osm', 'kdenlive'] as const;
const kbs = (kb: number) => (kb >= 1000 ? `${(kb / 1000).toFixed(1)} MB/s` : `${Math.round(kb)} KB/s`);
const mix = (a: number[], b: number[], q: number) => `rgb(${a.map((v, i) => Math.round(lerp(v, b[i], q))).join()})`;

/** The three that download have so much of their speed, or stand with a word for the reason */
function rows(c: Ctx, part: number, word = '') {
  for (const id of three) { const r = c.row(id), v = $('.v', r), kb = torrents.find((x) => x.id === id)!.down * part, off = kb < 50; c.hand.cls(r, 'waits-net', off); const turned = v.classList.contains('off') !== off; c.hand.cls(v, 'off', off); const now = off ? c.say(word) : c.say(`↓ ${kbs(kb)}`); if (turned || off) c.hand.text(v, now); else if (v.textContent !== now) c.hand.text(v, now); const g = $('.g', r); c.hand.style(g, 'opacity', off ? '0' : '1'); }
}
const total = (c: Ctx, down: number) => { const [d, u] = c.say(kbs(down)).split(/[ \u00a0]/); c.tell(c.$('.speed .a-readout b'), d); c.tell(c.$('.speed .a-readout span'), u); };
/** A plate comes in on top of the details, and what is there makes room */
function reason(c: Ctx, icon: string, says: string, act: string) {
  const body = c.$('.a-details .body > div'), box = document.createElement('div'); box.className = 'sc-plate'; box.innerHTML = plate(icon, says, act); body.prepend(box); const high = box.offsetHeight; box.style.height = '0';
  return { button: $('button', box), show(q: number) { box.style.height = `${(high * q).toFixed(2)}px`; ($('.a-why', box) as HTMLElement).style.transform = `translateY(${((q - 1) * high).toFixed(2)}px)`; }, off: () => box.remove() };
}

/* ---- a thousand torrents ---- */
/** The list gets smaller until all of them can be seen. Those that nobody asks for go to sleep, and now and then one is woken */
const thousand: Make = (c, tl) => {
  const ROW = 55, top = c.LIST + 38, high = c.FOOT - 12 - top, cols = Math.ceil(Math.sqrt(1000 * ROW / high) - .02), deep = high / (ROW / cols), cap = cols * deep;
  const box = c.put('<div class="sc-many"><canvas></canvas><div class="a-list a-tb"></div></div>', { x: 12, y: c.LIST, w: c.M, h: high + 38 }), canvas = $<HTMLCanvasElement>('canvas', box), g = canvas.getContext('2d')!, own = $('.a-list', box), res = Math.min(2, devicePixelRatio || 1) * c.k; box.insertAdjacentHTML('beforeend', `<div class="a-tb sc-heads">${heads()}</div>`);
  canvas.width = Math.round((c.M - 2) * res); canvas.height = Math.round((high + 37) * res); own.setAttribute('style', c.$('.a-main .a-tb').getAttribute('style') ?? ''); own.style.width = `${c.M - 2}px`; own.style.top = '37px'; own.append(...$$('.a-row', c.$('.a-main .a-tb')).map((r) => r.cloneNode(true))); $('.sc-heads', box).setAttribute('style', c.$('.a-main .a-tb').getAttribute('style') ?? ''); if (lang === 'ru') $$('.a-th > *', box).forEach((e) => { e.textContent = c.say(e.textContent!); });
  // the first rows are the list itself; the others come in shells around them, so what is seen is always full
  const cells: { x: number; y: number; born: number; r: number }[] = []; for (let x = 0; x < cols; x++) for (let y = 0; y < deep; y++) cells.push({ x, y, born: -1, r: ((x * 73 + y * 31 + x * y * 7) % 101) / 101 }); cells.sort((a, b) => Math.max((a.x + 1) / cols, (a.y + 1) / deep) - Math.max((b.x + 1) / cols, (b.y + 1) / deep) || a.x - b.x || a.y - b.y); cells.length = Math.min(1000, cells.length);
  const count = $('[data-count]', tl), bars = $$('.tl-mem li', tl), chip = c.$('.a-chip.on small'), up = c.$('[data-tile="upload"] > .s'); let begun = -9;
  const FACE = [[44, 45, 50], [58, 62, 70]], NAME = [[58, 59, 65], [214, 215, 220]], SUB = [[48, 49, 54], [130, 131, 138]], BAR = [[58, 59, 65], [236, 236, 238]], PILL = [[44, 45, 50], [228, 242, 26]], BLUE = [[44, 45, 50], [108, 178, 255]];
  const mb = (i: number, n: number) => { const [a, b, z] = memory.at, v = memory.of[i].mb; return n <= b ? lerp(v[0], v[1], clamp((n - a) / (b - a))) : lerp(v[1], v[2], (n - b) / (z - b)); };
  return {
    long: 4.4, lives: true, press() { begun = c.clock; cells.forEach((x) => { x.born = -1; }); }, done: () => c.clock - begun > 3 && begun >= 0,
    draw(t) {
      const q = still.matches && t >= 0 ? 1 : t < 0 ? 0 : io(t, .12, 2.5), f = (1 / cols) ** (1 - q), n = q >= 1 ? 1000 : q <= 0 ? 8 : Math.min(1000, Math.max(8, Math.round(cap * f * f))), s = Math.min(1, 1 / (cols * f)), w = (c.M - 2) * s, h = ROW * s;
      own.style.transform = `scale(${s.toFixed(5)})`; g.setTransform(res, 0, 0, res, 0, 0); g.clearRect(0, 0, c.M, high + 40); g.translate(0, 37);
      for (let i = 8; i < n; i++) {
        const e = cells[i]; if (!e) break; if (e.born < 0) e.born = c.clock; const age = c.clock - e.born, T = 26 + 60 * e.r, k = (c.clock * 1 + e.r * 977) % T, a = still.matches ? Number(i % 83 === 5) : Math.max(1 - io(age, .5 + e.r * .7, 1.5 + e.r * .8), k < 1.5 && age > 2.4 ? Math.min(io(k, 0, .16), 1 - io(k, .9, 1.5)) : 0), x = e.x * w, y = e.y * h; if (y > high) continue;
        const r = (X: number, Y: number, W: number, H: number, col: string) => { g.fillStyle = col; g.fillRect(x + X * s, y + Y * s, Math.max(.6, W * s), Math.max(.6, H * s)); }, blue = i % 9 === 4, wide = 90 + ((i * 53) % 130);
        r(15, 8, 38, 38, mix(FACE[0], FACE[1], a)); r(66, 13, wide, 10, mix(NAME[0], NAME[1], a)); r(66, 33, wide * .6, 7, mix(SUB[0], SUB[1], a)); r(c.M * .36, 35, c.M * .17 * (.25 + e.r * .75), 6, mix(BAR[0], blue ? BLUE[1] : BAR[1], a)); r(c.M - 152, 15, 100, 25, mix(PILL[0], blue ? BLUE[1] : PILL[1], a));
      }
      count.textContent = num(n); c.tell(chip, num(n)); c.tell(up, c.say(`${n - 6} seeding`)); bars.forEach((e, i) => { const v = mb(i, n); $('b > span', e).textContent = String(Math.round(v)); ($('u', e) as HTMLElement).style.setProperty('--v', (v / memory.most).toFixed(4)); });
    },
  };
};

/* ---- it is slow, and it says why ---- */
const slow: Make = (c, tl) => {
  type Why = (typeof reasons)[number]['id']; const chart = c.$('.speed .chart > svg'), broad = +chart.getAttribute('viewBox')!.split(' ')[2], state = c.$('.a-details .state > b + span'), foot = c.$('.a-details .a-wide small'), left = c.$('.a-details .sum > span:nth-of-type(2) b'), drawn = chart.innerHTML, buttons = $$('[data-why]', tl), says = $('[data-says]', tl), calm = says.textContent!;
  let why: Why | undefined, plates: ReturnType<typeof reason> | undefined, at = 0, back = -1, shows = -1, first = true, v = 7500, half = [...halfHour], last = 0; const of = () => reasons.find((r) => r.id === why);
  const free = () => { if (!why || back >= 0) return; back = c.clock; c.go(); };
  const start = (id: Why) => { plates?.off(); why = id; back = -1; at = c.clock; const r = of()!; plates = reason(c, whySigns[id], c.say(r.says), r.act && c.say(r.act)); plates.show(0); plates.button?.addEventListener('click', free); buttons.forEach((b) => b.classList.toggle('is-on', b.dataset.why === id)); says.textContent = c.say(r.says); says.animate({ clipPath: ['inset(-5% 100% -5% 0)', 'inset(-5% -2% -5% 0)'] }, { duration: still.matches ? 0 : 520, delay: still.matches ? 0 : 420, easing: 'cubic-bezier(.3,0,.1,1)', fill: 'backwards' }); };
  return {
    long: 1e9, lives: true, press(id) { if (id === why && back < 0) return free(); first = false; start((id ?? 'quiet') as Why); }, leave() { plates?.off(); buttons.forEach((b) => b.classList.remove('is-on')); says.textContent = calm; chart.innerHTML = drawn; }, then: () => [[3.1, plates?.button ?? null]],
    draw(_, dt) {
      const r = of(), held = r && back < 0, goal = held ? r.left.reduce((a, b) => a + b, 0) : 7500, own = held ? r.left[0] : 4400; v += (goal - v) * (still.matches ? 1 : 1 - Math.exp(-dt * 9)); if (Math.abs(goal - v) < 20) v = goal;
      const step = Math.floor((c.clock - at) / .11); if (why && step !== last && (held ? step < 26 : back >= 0 && (c.clock - back) < 1.6)) { last = step; half = [...half.slice(1), clamp(v / 8500 * (.94 + .1 * ((step * 7) % 5) / 5), .03, 1)]; const next = document.createElement('template'); next.innerHTML = columns([...half.slice(0, -1), v / 8500], broad, 38); chart.innerHTML = next.content.firstElementChild!.innerHTML; }
      if (!first) { const kb = Math.round(goal / 100) * 100, one = Math.round(own / 100) * 100; total(c, kb); c.tell(state, c.say(`· ↓ ${kbs(one)}`)); c.tell(foot, c.say(`↓ ${kbs(one)}`)); c.tell(left, c.say(held ? `${Math.round(1.3e3 * .357 / (own / 1000) / 60) || 1} min` : '1 min')); }
      const q = held ? spring(c.clock - at - .55, 1.9, .82) : back >= 0 ? 1 - io(c.clock, back + .05, back + .35) : 0; if (Math.abs(q - shows) > 1e-3) plates?.show(shows = q); if (back >= 0 && c.clock > back + .5 && why) { plates?.off(); plates = undefined; why = undefined; says.textContent = calm; buttons.forEach((b) => b.classList.remove('is-on')); } plates?.button?.classList.toggle('hot', !!held && c.clock - at > 1.3);
    },
  };
};

/* ---- a film that is not here yet ---- */
const early: Make = (c) => {
  const box = document.querySelector('#film-player')!.firstElementChild!.cloneNode(true) as HTMLElement; for (const [n, v] of [['left', 12], ['top', 56], ['width', c.M], ['height', c.FOOT - 12 - 56]] as const) box.style.setProperty(n, `${v}px`); c.layer.append(box); let mine = false; const film = play(box, () => { mine = true; round.end?.(); c.go(); }), round = film({} as never);
  const paint = (q: number) => { const h = c.FOOT - 68, cut = (1 - q) * h / 2; box.style.clipPath = q >= 1 ? '' : `inset(${cut.toFixed(1)}px ${((1 - q) * 60).toFixed(1)}px round 16px)`; }; let open = 0; paint(0);
  return { long: round.long + .6, press() { if (mine) $<HTMLButtonElement>('.play-film button', box).click(); }, draw(t, dt) { if (open < 1) { open = still.matches ? 1 : Math.min(1, open + dt / .42); paint(smooth(open)); c.go(); } if (!mine && t >= 0) round.draw(Math.max(0, t)); else if (!mine) round.draw(0); } };
};

/* ---- the disk fills up ---- */
const disk: Make = (c, tl) => {
  const box = $('.tl-disk', tl), bar = $('.tl-bar', tl), room = $('[data-room]', tl), free = c.$('.a-status > span:nth-last-child(2)'), MARK = .86; let f = .1, to = .1, v = 0, held = false, over = 0, stops = -9, goes = -9, stands = false, off = 0, plates: ReturnType<typeof reason> | undefined, shows = 0, drops = -1; const was = free.innerHTML, details = c.$('.a-details .state > b + span'), foot = c.$('.a-details .a-wide small');
  const gb = (x: number) => (x >= MARK ? 2 : lerp(48, 2, clamp((x - .1) / (MARK - .1)))), at = (p: P) => { const r = c.at(bar); return (p[0] - r.x - off - 27) / (r.w - 54); };
  const says = statusBar({ short: true, disk: '~' }).match(/<span class="short">(.*?<\/svg>)/)![1];
  const scene: Scene = {
    long: 1e9, lives: true, press() { if (!held && drops < 0) { to = MARK; drops = c.clock + 3.4; } }, grab(p) { held = true; off = 0; off = (at(p) - f) * (c.at(bar).w - 54); drops = -1; }, drag(p) { const x = at(p); over = Math.max(0, x - MARK); to = f = clamp(x, 0, MARK) + .012 * (1 - Math.exp(-over * 22)); }, drop() { held = false; if (to > MARK) to = MARK; if (stands) drops = c.clock + 1.9; },
    pull: () => { const r = c.at($('.tl-hold', tl)), b = c.at(bar); return { from: [r.x + 27, r.y + 32], way: [[.05, [b.x + MARK * (b.w - 54) + 27 + 14, r.y + 32], 1.25]] }; },
    leave() { plates?.off(); free.innerHTML = was; free.classList.remove('short'); box.style.removeProperty('--f'); room.textContent = '48'; },
    draw(t, dt) {
      if (!held && drops > 0 && c.clock > drops) { to = .34; drops = -1; } if (!held) { if (still.matches) f = to; else { v += ((to - f) * 90 - 17 * v) * dt; f += v * dt; if (Math.abs(to - f) < 4e-4 && Math.abs(v) < .003) { f = to; v = 0; } } } box.style.setProperty('--f', f.toFixed(4));
      const g = gb(f), low = f >= MARK - .004; if (low && !stands) { stands = true; stops = c.clock; plates?.off(); plates = reason(c, whySigns.low, c.say('Less than 2 GB is free on disk D:. It goes on by itself once there is room.'), c.say('Move files…')); } if (stands && g > 4) { stands = false; goes = c.clock; }
      room.textContent = num(g, g < 10 ? 1 : 0); const said = c.say(`${g.toFixed(g < 10 ? 1 : 0)} GB free on D:`); if (t >= 0 || held) { const s = stands ? `${says}${said}` : said; if (free.innerHTML !== s) free.innerHTML = s; free.classList.toggle('short', stands); }
      bar.style.transform = `translateX(${(thud(c.clock, stops, 0, 5)).toFixed(2)}px)`; if (t < 0 && !held && stops < 0) return; rows(c, stands ? 0 : 1, 'Low disk space'); c.tell(details, stands ? '' : c.say('· ↓ 4.4 MB/s')); c.tell(foot, stands ? '' : c.say('↓ 4.4 MB/s')); c.tell(c.$('.a-details .state > b'), c.say(stands ? 'Low disk space' : 'Downloading')); c.hand.cls(c.$('.a-details .state'), 'still', stands); c.tell(c.$('.a-details .sum > span:nth-of-type(2) b'), stands ? '∞' : c.say('1 min'));
      const q = stands ? spring(c.clock - stops - .1, 1.9, .82) : goes > 0 ? 1 - io(c.clock, goes, goes + .3) : 0; if (Math.abs(q - shows) > 1e-3) plates?.show(shows = q);
    },
  };
  return scene;
};

/* ---- the VPN is gone ---- */
const vpn: Make = (c) => {
  const box = c.put(vpnPane(), { x: 12, y: 56, w: c.M, h: c.FOOT - 12 - 56 }); box.style.right = box.style.bottom = 'auto'; if (lang === 'ru') { const walk = document.createTreeWalker(box, 4); while (walk.nextNode()) { const n = walk.currentNode as Text, s = c.say(n.data); if (s !== n.data) n.data = s; } }
  const [here, lost] = $$('.vp-block', box), days = $$('.vp-days i', box), last = days[days.length - 1], when = $('.vp-when', box), said = $('.vp-said', box), first = $('.vp-line em', box), rest = $('.vp-line span', box), net = c.$('.a-net'), kept = net.innerHTML, name = 'nl-ams'; net.innerHTML = `${ic('shield-check', 12, true)}<span>${c.say(`Through ${name}`)}</span>`; const words = $('span', net); lost.style.visibility = 'visible'; let gone = -9, back = -9, open = 0;
  const cut = (e: HTMLElement, a: number, b: number) => { const z = (x: number, i: number) => `${(x + (i % 2 ? 2.2 : -1.4)).toFixed(2)}%`; const L = Array.from({ length: 7 }, (_, i) => `${z(a, i)} ${(i / 6 * 100).toFixed(1)}%`), R = Array.from({ length: 7 }, (_, i) => `${z(b, 6 - i)} ${((6 - i) / 6 * 100).toFixed(1)}%`); e.style.clipPath = `polygon(${[...L, ...R].join()})`; };
  return {
    long: 6, press() { gone = c.clock; back = c.clock + 3.1; }, leave() { net.innerHTML = kept; net.style.color = ''; }, done: () => gone > 0 && c.clock > back + .8,
    draw(_, dt) {
      if (open < 1) { open = still.matches ? 1 : Math.min(1, open + dt / .5); const e = out(open, 0, 1); box.style.transform = `translateY(${((1 - e) * 46).toFixed(2)}px)`; box.style.clipPath = open < 1 ? `inset(0 0 ${((1 - e) * 100).toFixed(2)}% round 14px)` : ''; c.go(); }
      const t = c.clock, a = gone < 0 ? 0 : io(t, gone, gone + .34), b = gone < 0 ? 0 : io(t, back, back + .4), off = gone > 0 && t > gone + .12 && t < back + .16; cut(lost, -6 + b * 114, -6 + a * 114); here.style.visibility = 'visible';
      box.classList.toggle('is-lost', off); for (const [e, s] of [[first, off ? 'Doesn’t answer' : 'Connected inside BoltTorrent'], [rest, off ? 'BoltTorrent keeps trying by itself' : 'WireGuard file'], [words, off ? `${name} is not connected · torrents wait` : `Through ${name}`]] as const) { const now = c.say(s); if (e.textContent !== now) e.textContent = now; } net.style.color = off ? 'var(--red)' : '';
      const had = gone > 0 && t > gone + .2; last.classList.toggle('gone', had); last.style.transform = had ? `scaleY(${spring(t - gone - .2, 2.4, .5).toFixed(3)})` : ''; c.tell(said, c.say(had ? 'Gone 3 times, for 4 h 25 min in all' : 'Gone 2 times, for 4 h 24 min in all')); c.tell(when, gone < 0 ? '' : off ? c.say('Gone since 14:20, for 1 min: the torrents wait') : had ? c.say('Sat, 26 Dec, 14:20–14:21 · gone for 1 min, the torrents waited') : '');
    },
  };
};

/* ---- a week without anybody ---- */
const week: Make = (c, tl) => {
  const date = $('[data-date]', tl), dots = $('.tl-days', tl), list = c.$('.a-main .a-tb'), old = $$('.a-row', list), button = $('.tl-go span', tl), label = button.textContent!, day = (n: number) => new Date(BEGIN + n * 864e5).toLocaleDateString({ en: 'en-GB', ru: 'ru-RU', pt: 'pt-BR', zh: 'zh-CN', hu: 'hu-HU' }[lang], { day: 'numeric', month: 'long', timeZone: 'UTC' }); let hop = 0, came: { at: number; e: HTMLElement; n: number }[] = [], from = 0, to = 0, at = -9; const EACH = 2.35;
  const add = (n: number) => { const x = episodes[n], e = document.createElement('template'); e.innerHTML = episodeRow(`ep${n}`, `${SERIES} ${x.e} 1080p`, x.size); const r = e.content.firstElementChild as HTMLElement; if (lang === 'ru') { const walk = document.createTreeWalker(r, 4); while (walk.nextNode()) { const m = walk.currentNode as Text; if (!m.parentElement!.closest('.nm')) m.data = c.say(m.data); } } $('.a-th', list).after(r); came.unshift({ at: c.clock, e: r, n }); };
  const next = () => { if (hop >= episodes.length) { came.forEach((x) => x.e.remove()); came = []; hop = 0; from = to = 0; } from = to; to = episodes[hop].days; at = c.clock; hop++; };
  date.textContent = day(0);
  return {
    long: 1e9, lives: true, press: next, leave() { came.forEach((x) => x.e.remove()); old.forEach((r) => { r.style.transform = ''; }); date.textContent = day(0); dots.style.setProperty('--d', '0'); button.textContent = label; },
    draw() {
      const q = c.clock - at; if (at > 0) { const k = io(q, .05, .95), n = Math.round(lerp(from, to, k)); date.textContent = day(n); dots.style.setProperty('--d', String(clamp(n > 14 ? 1 : n / 14))); if (came.length < hop && q > .8) add(hop - 1); if (q > EACH && hop < episodes.length && hop > 0) next(); }
      button.textContent = hop === 2 && q > 1 ? say(w('New season')) : hop >= 3 && q > 2.6 ? say(w('Start over')) : label;
      came.forEach((x) => {
        const t = c.clock - x.at, g = still.matches ? 1 : give(t, 0, 0), p = clamp(io(t, .35, 1.7)), whole = p >= 1; x.e.style.height = `${(55 * Math.min(1, g)).toFixed(2)}px`; x.e.style.overflow = 'hidden'; x.e.style.background = t < 1.2 ? `color-mix(in srgb, var(--k) ${(26 * (1 - out(t, .1, 1.2))).toFixed(1)}%, transparent)` : '';
        x.e.classList.toggle('comes', !whole); x.e.classList.toggle('is-down', !whole); x.e.classList.toggle('gives', whole); x.e.classList.toggle('is-up', whole); const mb = +episodes[x.n].size.split(' ')[0]; ($('.strip i', x.e) as HTMLElement).style.width = `${(whole ? 1 : p * 100).toFixed(1)}%`; $('.p b', x.e).textContent = whole ? num(0, 1) : String(Math.floor(p * 100)); $('.p small', x.e).textContent = whole ? '×' : '%';
        c.tell($('.v', x.e), c.say(whole ? '↑ 240 KB/s' : '↓ 11.2 MB/s')); c.tell($('.g', x.e), c.say(whole ? 'limit 2×' : ((s) => (s >= 60 ? `${Math.floor(s / 60)} min left` : `${s} s left`))(Math.max(1, Math.round(135 * (1 - p)))))); $('.s b', x.e).textContent = whole ? '4' : mb * p < 1 ? String(Math.round(mb * p * 1000)) : num(mb * p, 1); $('.s small', x.e).textContent = c.say(whole || mb * p < 1 ? 'MB' : 'GB'); $('.s use', x.e).setAttribute('href', $('.s use', x.e).getAttribute('href')!.replace(/arrow-(up|down)$/, `arrow-${whole ? 'up' : 'down'}`));
      });
    },
  };
};

/* ---- the wrong one is removed ---- */
const undo: Make = (c, tl) => {
  const list = c.$('.a-main .a-tb'), gone = c.row('sintel'), all = $$('.a-row', list), i = all.indexOf(gone), below = all.slice(i + 1), left = $('[data-left]', tl), keys = $$<HTMLElement>('.tl-key', tl), toast = c.put(`<div class="sc-toast"><span>${c.say('Removed: Sintel 4K')}</span><button type="button" class="a-dbtn sm">${c.say('Bring back')}</button></div>`, {}), wide = toast.offsetWidth; toast.style.left = `${12 + c.M / 2 - wide / 2}px`; toast.style.top = `${c.FOOT - 72}px`; let off = -9, back = -9, auto = -1;
  const bring = () => { if (off < 0 || back > 0) return; back = c.clock; auto = -1; c.go(); const r = gone.getBoundingClientRect(); if (!still.matches) setTimeout(() => shards(r.left + r.width * .5, r.top + 26 * c.k, { n: 9, far: 100 * c.k, size: 16 * c.k, wide: 340 }), 150); }; $('button', toast).addEventListener('click', bring);
  const list0 = list.style.cssText, chips = ['all', 'completed'].map((f) => c.$(`.a-chip[data-filter="${f}"] small`)), up = c.$('[data-tile="upload"] .a-readout b'), unit = c.$('[data-tile="upload"] .a-readout span'), many = c.$('[data-tile="upload"] > .s');
  return {
    long: 1e9, lives: true, press(what) { if (what === 'undo') return bring(); if (off > 0 && back < 0) return bring(); off = c.clock; back = -9; auto = c.clock + 3; }, key(e) { if (!(e.ctrlKey || e.metaKey) || (e.code !== 'KeyZ' && e.key.toLowerCase() !== 'z') || off < 0 || back > 0) return false; bring(); return true; },
    leave() { tl.classList.remove('gone'); gone.style.cssText = ''; list.style.cssText = list0; below.forEach((r) => { r.style.transform = ''; }); keys.forEach((k) => k.classList.remove('down')); left.textContent = '9:59'; },
    draw() {
      if (auto > 0 && c.clock > auto) bring(); const t = c.clock, a = off < 0 ? 0 : t - off, b = back < 0 ? -1 : t - back, out_ = off < 0 ? 0 : into(a, .04, .26), q = b >= 0 ? 1 - give(b, .16, 0, 2.4, .72) : off < 0 ? 0 : give(a, .24, 0, 2.1, .84); tl.classList.toggle('gone', off > 0 && b < .3);
      gone.style.height = `${(55 * clamp(1 - q)).toFixed(2)}px`; gone.style.overflow = 'hidden'; gone.style.transform = b >= 0 ? `translateX(${thud(b, .16, 0, 7).toFixed(2)}px)` : `translateX(${(out_ * -c.M).toFixed(1)}px)`; const lit = b >= .1 ? 1 - out(b, .16, 1.1) : 0; gone.style.background = lit > .01 ? `color-mix(in srgb, var(--k) ${(b < .2 ? 100 : 70 * lit).toFixed(0)}%, transparent)` : '';
      const s = Math.max(0, 599 - Math.floor(Math.max(0, off < 0 ? 0 : (b >= 0 ? back - off : a)))); left.textContent = `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; keys.forEach((k, n) => k.classList.toggle('down', b >= 0 ? b < .24 : auto > 0 && t > auto - .26 + n * .1));
      if (off > 0) { const less = b < .3, [v, u] = c.say(less ? '270 KB/s' : '1.3 MB/s').split(/[ \u00a0]/); chips.forEach((e, n) => c.tell(e, String([8, 3][n] - (less ? 1 : 0)))); c.tell(up, v); c.tell(unit, u); c.tell(many, c.say(`${less ? 1 : 2} seeding`)); }
      const show = off < 0 ? 0 : b >= 0 ? 1 - into(b, .1, .3) : spring(a - .34, 2, .74); toast.style.transform = `translateY(${((1 - show) * 90).toFixed(2)}px)`; toast.style.visibility = show > .001 ? 'visible' : 'hidden';
    },
  };
};

/* ---- the power goes ---- */
const power: Make = (c, tl) => {
  const plug = $('.tl-plug', tl), svg = $('svg', plug) as unknown as SVGElement, bars = $$('.tl-lost u', tl), dark = c.put('<div class="sc-dark"></div>'), NS = 'http://www.w3.org/2000/svg', cord = document.createElementNS(NS, 'svg'); cord.setAttribute('class', 'sc-cable'); cord.setAttribute('aria-hidden', 'true'); const paths = ['c1', 'c2', 'c3'].map((n) => { const p = document.createElementNS(NS, 'path'); p.setAttribute('class', n); p.setAttribute('pathLength', '100'); cord.append(p); return p; }); c.layer.append(cord); c.tile.classList.add('over'); dark.style.visibility = 'hidden';
  // the cable hangs from the foot of the window, and its end is the plug: x and y are how far that is out of its socket
  let x = 0, y = 0, vx = 0, vy = 0, r = 0, vr = 0, held = false, off: P = [0, 0], cut = -9, back = -9, seat = -9, sag = 60, vs = 0, trip = -1, part = -1; const home = (): P => { const a = c.at(plug); return [a.x, a.y]; }; let S = home();
  const pull = () => { if (cut > back) return; cut = c.clock; seat = -9; dark.style.visibility = 'visible'; vs -= 500; };
  return {
    long: 1e9, lives: true, press() { if (!held && trip < 0) trip = c.clock; }, grab(p) { S = home(); held = true; trip = -1; off = [p[0] - S[0] - x, p[1] - S[1] - y]; }, drag(p) { const dx = p[0] - off[0] - S[0], dy = p[1] - off[1] - S[1]; if (cut <= back) { const d = Math.min(0, dx); if (d < -46 || Math.abs(dy) > 70) { pull(); x = dx; y = dy; } else { x = d * .28; y = 0; } } else { x = clamp(dx, -c.M * .82, 20); y = clamp(dy, -420, c.FOOT - S[1] - 50); } }, drop() { held = false; },
    pull: () => { const a = home(); return { from: [a[0] - 40, a[1] + 8], way: [[.08, [a[0] - 250, a[1] + 66], .5], [.75, [a[0] - 230, a[1] + 40], .5]] }; },
    leave() { c.tile.classList.remove('over'); bars.forEach((b) => b.style.removeProperty('--gone')); svg.style.transform = ''; }, done: () => seat > 0 && c.clock > seat + 1.5,
    draw(_, dt) {
      const t = c.clock; if (Math.abs(x) < 1) S = home(); if (trip > 0 && !held) { const q = t - trip; if (q < .3) x = -8 * io(q, 0, .3); else { pull(); vx = -900; vy = 260; trip = -1; } }
      if (!held && cut > back) { const free = t - cut; if (free > .55 || still.matches) { const goal = Math.hypot(x, y) < 26 && Math.abs(y) < 8 ? 0 : 0; vx += ((goal - x) * 150 - 18 * vx) * dt; vy += ((goal - y) * 260 - 27 * vy) * dt; x += vx * dt; y += vy * dt; if (x > -7 && Math.abs(y) < 9 && free > .7) { back = seat = t; x = y = 0; vx = vy = 0; vs += 420; dark.style.visibility = 'hidden'; if (!still.matches) { const p = c.app.getBoundingClientRect(), z = p.width / c.W; shards(p.left + S[0] * z, p.top + S[1] * z, { n: 8, to: 180, wide: 200, far: 84 * z, size: 15 * z }); } } } else { vy += 900 * dt; x += vx * dt; y += vy * dt; vx *= Math.exp(-3 * dt); } }
      const lean = clamp(y * .0016 - x * .0003 + (held && cut > back ? .06 : 0), -.5, .7); vr += ((lean - r) * 170 - 14 * vr) * dt; r += vr * dt; if (cut <= back) r = vr = 0; const hit = seat > 0 ? thud(t, seat, 0, 5) : 0; svg.style.transform = `translate(${(x + hit).toFixed(2)}px, ${y.toFixed(2)}px) rotate(${r.toFixed(4)}rad)`; svg.style.transformOrigin = '100% 50%';
      const a: P = [c.M * .2, c.FOOT + 30], b: P = [S[0] + x - 106 * Math.cos(r), S[1] + y - 106 * Math.sin(r)], want = 40 + (cut > back ? 40 : 0); vs += ((want - sag) * 90 - 7 * vs) * dt; sag += vs * dt; const low = Math.min(c.FOOT + 20, Math.max(a[1], b[1]) + 0), d = `M${a[0].toFixed(1)} ${a[1]}C${(a[0] + 40).toFixed(1)} ${(low - 150 - sag).toFixed(1)} ${(lerp(a[0], b[0], .55)).toFixed(1)} ${(b[1] + sag * 1.4).toFixed(1)} ${b[0].toFixed(1)} ${b[1].toFixed(1)}`; paths.forEach((p) => p.setAttribute('d', d)); const run = seat > 0 ? (t - seat) / .3 : 2; paths[2].style.strokeDasharray = '12 200'; paths[2].style.strokeDashoffset = String(run < 1.15 ? -100 + 112 * run : 200); paths[2].style.visibility = run < 1.15 ? 'visible' : 'hidden';
      const g = cut < 0 ? 0 : into(t, cut + .06, cut + .42); bars.forEach((e) => e.style.setProperty('--gone', g.toFixed(3)));
      // the peers have to be called again, and then all is as it was
      if (seat > 0) { const w = still.matches ? 1 : io(t, seat + .35, seat + 1.7), n = Math.round(w * 9) / 9; if (n !== part) { part = n; rows(c, n, 'No peers yet'); } total(c, Math.round(7500 * n / 100) * 100); const lit = still.matches ? 0 : 1 - out(t, seat + .3, seat + 1.7); three.forEach((id) => { ($('.strip', c.row(id)) as HTMLElement).style.boxShadow = lit > .01 ? `0 0 0 ${(4 * lit).toFixed(2)}px color-mix(in srgb, var(--k) ${(100 * lit).toFixed(0)}%, transparent)` : ''; }); }
      // it comes back as a screen does: a flicker, and then all of it
      if (seat > 0 && t < seat + .3) { const q = t - seat; dark.style.visibility = q < .06 || (q > .1 && q < .15) ? 'visible' : 'hidden'; }
    },
  };
};

export const scenes: Record<string, Make> = { thousand, slow, film: early, disk, vpn, week, undo, power };
