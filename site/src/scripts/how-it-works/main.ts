// The page's machine: the swarm on its rack, the panel under it, and one line that says what matters now.
import { dice } from '../../draw/iso';
import { $, $$, narrow, onScreen, still } from '../util';
import { FIRST, PIECES, Swarm, begun, type News, type Order, type Peer } from './sim';
import { table, type Table } from './table';

const PACE = { slow: 0.13, fast: 0.04 }, LEAVES = 100; // seconds a tick, when the seed leaves in an experiment
type Try = 'rare' | 'row' | 'none';

export function machine(root: HTMLElement) {
  const fig = $('.sw-fig', root), news = $('.sw-news', root), loud = $('.sw-loud', root), have = $('.sw-have', root), gave = $('.sw-gave', root), only = $('.sw-only', root), word = $('h1 .hl', root);
  const start = $<HTMLButtonElement>('[data-do=start]', root), seedBtn = $<HTMLButtonElement>('[data-do=seed]', root), add = $<HTMLButtonElement>('[data-do=add]', root), spoil = $<HTMLButtonElement>('[data-do=spoil]', root);
  const tries = $$<HTMLButtonElement>('[data-try]', root);
  let swarm!: Swarm, view!: Table, T = 0, running = false, seen = true, pace: keyof typeof PACE = 'slow', leaves = 0, trying: Try | null = null, number = FIRST, aimed = -1, touched = false;
  const order = (): Order => $<HTMLInputElement>('[name=sw-order]:checked', root).value as Order, giving = () => +$<HTMLInputElement>('[name=sw-give]:checked', root).value;

  /* The line of news: what matters more waits for nobody, small talk waits until the last thing can have been read. */
  let weight = 0, until = 0, line = '', mute = 0;
  function say(t: string, w = 0, hold = 1500) {
    const now = performance.now();
    if (w < weight && now < until) return;
    if (w === 0 && now < until) return;
    weight = w; until = now + (w ? hold + 1400 : pace === 'fast' ? 700 : hold); line = t;
    if (w >= 4) mute = now + 2200; // what the visitor has just done goes before what lies under the pointer
    if (aimed < 0 || w >= 4) news.textContent = t;
    if (w) loud.textContent = t;
  }
  const no = (i: number) => `piece ${i + 1}`, many = (n: number, one: string, more = one + 's') => `${n} ${n === 1 ? one : more}`;
  const cap = (s: string) => s[0].toUpperCase() + s.slice(1);
  function tell(n: News) {
    if (n.k === 'got') {
      const { i, from, to } = n.trip;
      if (to.you) say(`You got ${no(i)} from ${from.seed ? 'the seed' : from.name}. It matches its hash.`);
      else if (from.you) say(`${to.name} took ${no(i)} from you.`);
      else if (from.seed && swarm.copies[i] === 2) say(`${to.name} got ${no(i)}. Until now only the seed had it.`);
      else say(`${to.name} got ${no(i)} from ${from.seed ? 'the seed' : from.name}.`);
    } else if (n.k === 'bad') { view.throwAway(n.trip.i); say(`${cap(no(n.trip.i))} from ${n.trip.from.seed ? 'the seed' : n.trip.from.name} does not match its hash. You throw it away and ask again.`, 3, 2600); }
    else if (n.k === 'whole') { if (n.peer.you) say('You have all 80 pieces. Now you are a seed too.', 2); else say(`${n.peer.name} has all 80 pieces, which makes it a seed.`, 1); }
    else if (n.k === 'free') say('Every piece now has a second home. The swarm can do without the seed.', 3, 2400);
    else if (n.k === 'done') say(!n.without ? 'Everybody has the whole file. They are all seeds now.' : !swarm.seed.gave ? 'Everybody has the whole file, and there was never a seed.' : `Everybody has the whole file, though the seed has left.${trying === 'rare' ? ' Now try it from the front.' : ''}`, 5);
    else if (n.k === 'stuck') say(n.why === 'gone' ? `Stuck. ${n.gone} of the 80 pieces ${n.gone === 1 ? 'is' : 'are'} gone from everybody. Only ${swarm.peers.some((p) => !p.on && !p.seed && p.has.some((x, i) => x && !swarm.copies[i])) ? 'somebody who left' : 'the seed'} can bring ${n.gone === 1 ? 'it' : 'them'} back.` : 'Stuck. The missing pieces are only with you, and you give nothing.', 5);
  }

  function show() {
    view.paint();
    const { you, seed, onlySeed, gone } = swarm;
    have.textContent = String(you.n); gave.textContent = many(you.gave, 'piece');
    only.innerHTML = gone || !seed.on ? `Gone from everybody: <b>${gone}</b>` : `Only with the seed: <b>${onlySeed}</b>`;
    only.classList.toggle('lost', gone > 0);
    word.classList.toggle('lit', seed.on);
    start.textContent = running ? 'Pause' : swarm.end ? 'Again' : swarm.t && touched ? 'Go on' : 'Start';
    seedBtn.textContent = seed.on ? 'Take the seed out' : 'Bring the seed back';
    seedBtn.classList.toggle('want', swarm.end === 'stuck' && !seed.on);
    add.disabled = swarm.peers.length >= 9; spoil.disabled = you.n === PIECES;
    if (aimed >= 0) about(aimed);
  }
  function about(i: number) {
    if (performance.now() < mute) return;
    const who = swarm.peers.filter((p) => p.on && p.has[i]).map((p) => (p.you ? 'you' : p.seed ? 'the seed' : p.name)).reverse();
    news.textContent = !who.length ? `${cap(no(i))}: nobody has it.` : who.length === swarm.peers.filter((p) => p.on).length ? `${cap(no(i))}: everybody has it.` : `${cap(no(i))}: ${who.length === 1 ? 'only ' : ''}${who.length > 1 ? who.slice(0, -1).join(', ') + ' and ' + who[who.length - 1] : who[0]}.`;
  }

  /* The clock. It runs only after a press, and only on the screen. */
  let raf = 0, last = 0, slow = 0;
  function frame(t: number) {
    raf = 0;
    const dt = Math.min(0.05, (t - last) / 1000); last = t;
    if (running && seen && !still.matches) { T += dt / PACE[pace]; ticks(Math.floor(T)); }
    const busy = view.move(T, dt);
    if (seen && (running || busy)) go();
  }
  function go() { if (!raf) { if (performance.now() - last > 100) last = performance.now(); raf = requestAnimationFrame(frame); } }
  function ticks(to: number) {
    let some = false;
    while (swarm.t < to && !swarm.end) {
      swarm.step();
      if (leaves && swarm.seed.on && swarm.seed.gave >= leaves) { leaves = 0; seedOut(true, true); }
      for (const n of swarm.news.splice(0)) { tell(n); some = true; }
    }
    if (swarm.end) { running = false; T = swarm.t; some = true; }
    if (some) show();
  }
  function run(on: boolean) {
    if (on && swarm.end) { if (trying) return experiment(trying); fresh(); }
    running = on; if (on) touched = true; clearInterval(slow);
    if (on && still.matches) slow = window.setInterval(() => { if (!seen) return; T = swarm.t + (pace === 'fast' ? 16 : 6); ticks(T); view.move(T, 0); if (!running) clearInterval(slow); }, 700); // without motion: a new picture now and then
    show(); go();
  }

  /** The seed or a peer goes or comes, by a button, a name or a hand. */
  function seedOut(out: boolean, planned = false) {
    const { seed } = swarm; if (seed.on !== out) return view.paint();
    const before = swarm.gone, ended = !!swarm.end; swarm.turn(seed, !out); swarm.news.length = 0;
    const lost = swarm.gone - before;
    if (out) say(`${planned ? `The seed has given ${LEAVES} pieces, a copy and a quarter, and leaves.` : 'The seed has left.'} ${lost ? `${many(lost, 'piece')} left with it: nobody else ${lost === 1 ? 'has it' : 'has them'}.` : 'Between them the others have every piece.'}`, 4, 3000);
    else { say('The seed is back, with all 80 pieces.', 4); leaves = 0; }
    if (ended && !swarm.end) run(true);
    show(); go();
  }
  function name(p: Peer) {
    if (p.you) return say('That is you. The lemon pieces on other rails are the ones you gave.', 4);
    if (p.seed) return seedOut(p.on);
    const before = swarm.gone, ended = !!swarm.end; swarm.turn(p, !p.on); swarm.news.length = 0; const lost = swarm.gone - before;
    say(p.on ? `${p.name} is back.` : `${p.name} has left.${lost > 0 ? ` ${many(lost, 'piece')} left with it.` : ''}`, 4); if (ended && !swarm.end) run(true); show(); go();
  }
  function build() {
    view = table(fig, swarm, narrow.matches, { name, seed: seedOut, wake: go, point(i) { if (i === aimed) return; aimed = i; view.point(i); if (i < 0) news.textContent = line; else about(i); } });
    show(); last = performance.now(); view.move(T, 0);
  }
  /** A new swarm: five peers and you, all with nothing. */
  function fresh(others = 5) { swarm = new Swarm(number, others); swarm.order = order(); swarm.you.slots = giving(); T = 0; leaves = 0; weight = 0; until = 0; if (view) view.swarm = swarm; }
  const pick = (n: string, v: string) => { $<HTMLInputElement>(`[name=${n}][value="${v}"]`, root).checked = true; };
  const mark = (t: Try | null) => { trying = t; for (const b of tries) b.setAttribute('aria-pressed', String(b.dataset.try === t)); };

  function experiment(t: Try) {
    pick('sw-order', t === 'row' ? 'row' : 'rare'); pick('sw-pace', 'fast'); pace = 'fast'; if (!giving()) pick('sw-give', '2');
    number = FIRST; fresh(); mark(t);
    if (t === 'none') {
      const r = dice(number + 40), all = Array.from({ length: PIECES }, (_, i) => i), peers = swarm.peers.filter((p) => !p.you && !p.seed);
      swarm.turn(swarm.seed, false); swarm.news.length = 0;
      for (const i of all) { const a = Math.floor(r() * 5); swarm.give(peers[a], [i]); if (r() < 0.5) swarm.give(peers[(a + 1 + Math.floor(r() * 4)) % 5], [i]); }
      say('There is no seed. Each of the five has a part, and together they have it all.', 4, 2600);
    } else { leaves = LEAVES; say(t === 'rare' ? 'Everybody asks for the rarest piece. The seed will leave after 100 pieces.' : 'The same swarm, but everybody asks from the front. The seed will leave after 100 pieces.', 4, 2600); }
    view.point(-1); aimed = -1; news.textContent = line; run(true);
  }

  for (const b of tries) b.addEventListener('click', () => experiment(b.dataset.try as Try));
  start.addEventListener('click', () => { if (!running && !swarm.t) say('Everybody starts with nothing. Only the seed has the file.', 1); run(!running); });
  $('[data-do=new]', root).addEventListener('click', () => { number++; mark(null); fresh(); say(`Swarm number ${number}. Everybody starts with nothing.`, 4); run(false); });
  seedBtn.addEventListener('click', () => { mark(null); seedOut(swarm.seed.on); });
  add.addEventListener('click', () => { const ended = !!swarm.end, p = swarm.join(); if (p) { say(`${p.name} has come, with nothing yet.`, 4); show(); go(); if (ended) run(true); } });
  spoil.addEventListener('click', () => { const t = swarm.damage(); say(t ? `${cap(no(t.i))} was damaged on its way to you.` : 'The next piece you get will be damaged on its way.', 2); if (!running) run(true); });
  for (const i of $$<HTMLInputElement>('[name=sw-order]', root)) i.addEventListener('change', () => { mark(null); swarm.order = order(); swarm.wake(); say(order() === 'rare' ? 'From now on everybody asks for the piece that the fewest have.' : 'From now on everybody asks for the next piece from the front, as for a film.', 4); show(); });
  for (const i of $$<HTMLInputElement>('[name=sw-pace]', root)) i.addEventListener('change', () => { pace = i.value as keyof typeof PACE; });
  for (const i of $$<HTMLInputElement>('[name=sw-give]', root)) i.addEventListener('change', () => { swarm.you.slots = giving(); const was = swarm.end; swarm.wake(); say(giving() ? `You give ${giving() === 1 ? 'one piece' : 'two pieces'} at a time.` : 'You take, and give nothing back.', 4); if (was === 'stuck' && giving()) run(true); else show(); });

  // At rest it stands in the middle of its work: somebody has begun without you.
  swarm = begun(); swarm.order = order(); swarm.you.slots = giving(); T = swarm.t + 0.45;
  line = news.textContent!; build();
  narrow.addEventListener('change', build);
  onScreen(fig, (v) => { seen = v; if (v) { last = performance.now(); go(); } });
}
