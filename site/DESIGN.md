# The site of BoltTorrent: how it looks and why

**Idea.** The owner's manual of a machine held together by a bolt, marked up in lemon.
It joins two of the styles the owner chose from: the quiet one (warm paper, the window shown large, a marker that reads it)
and the manual (the program taken apart in isometric line drawings, toys that work). And it is as round as the program itself:
the same tiles, the same paper, the same corners, so that the site and the window look like one thing.

**The first page tells one story: this one does what the others put off.** It is for somebody who has a torrent client already, so everything on it is measured against qBittorrent and Transmission. It begins with what it is, one button
and the window, which works. Then wishes that have been open there for years and took hours here; five things that those two leave to their users, each at work, with one calm line on what they do instead; the three side by side in
a table; what a power cut takes from each; the way over from qBittorrent; and that anybody may change it. Facts, answers, the files. It never says how young the program is, or how many versions it had: that makes nobody trust it.
Each part says one thing, shows it at work, and can be taken in hand. The manual and its toys begin on the pages behind it.

**What it says is true.** Every number on the first page is measured or comes from GitHub (`src/data/home.ts`, `src/data/pulse.json`), and the page says how. No word that nobody can check: not
the smallest, the fastest, the first or the only one. What we say about another program was looked up in its menus and its source, with the version and the day
beside it, and it is said without scorn; "nobody else has it" is never said (BiglyBT has most of it), and the last row of the table is one that we lose. Memory is no claim of ours. What is not there yet stands in the list of facts like everything else.

**What people should remember.** The bolt that strikes, and the window, dark on lemon: the same picture as in the README and in its films.

## Colours: three

The numbers are the program's own (`theme.rs`, Paper and Dark); `src/styles/tokens.css` holds them.

| | paper (day) | night print | |
|---|---|---|---|
| `--paper` | `#eeede8` | `#0b0b0c` | the sheet |
| `--card` | `#f7f6f2` | `#141416` | a tile that lies on it |
| `--lift` | `#ffffff` | `#26262a` | what lies on a tile: a key, the chosen half of a switch, a field |
| `--ink` | `#131215` | `#f2f2f0` | text and lines |
| `--grey` | `#5a5955` | `#a19f9a` | captions; still AA on paper |
| `--line`, `--line-2` | `#dbd9d2`, `#c9c6bd` | `#242427`, `#36363a` | the hairline round a tile, the one round a button |
| `--tint` | `#e3e1da` | `#222225` | a sunken track, a hovered button |
| `--lemon` | `#e4f21a` | the same | the marker, the bolt, "yours, live, chosen" |

Lemon is a filled face or a stroke of the marker. Never a thin line, never text on paper (it cannot be read there; `/brand/` makes a joke of it).
Text on lemon is `--on-lemon`, by day and by night. The main button is `.btn.solid`: ink with lemon words by day, lemon with ink words at night.
No other colour is added by the site: colour comes from the window, its accents and its trophies.
A drawing takes its faces from `--f-*` (plain), `--l-*` (lemon), `--p-*` (a piece), `--i-*` (dark).

The sheet is paper unless the visitor turns it over (`N`, or the button in the head). `html[data-theme=night]`; the choice is kept.
The drawn window turns with the sheet.

## Corners

| | | |
|---|---|---|
| `--r1` | 7 px | a keycap, a tag, a tick |
| `--r2` | 11 px | a field, a small button |
| `--r3` | 16 px | a tile inside a page, a drawn key |
| `--r4` | 28 px, 20 on a phone | a large tile, a table, a band of colour |
| `--rr` | round | buttons, switches, labels |

What lies inside a round thing has a smaller radius: the outer one less the gap. A crop of the window has 18 px and a hairline of its own.
No tile, field or button has a sharp corner; edges are sharp only in the isometric drawings.

## Type: Overused Grotesk, 400, 500, 600

h1 5.5rem (-.045em), h2 3.5rem, h3 1.375rem, `.lead` 1.5rem, body 1.0625rem, `.note` .9375rem. Nothing smaller than 14 px.
`.huge` for one enormous word or number on a page. `code` is the system's monospace, only for paths, commands and hashes.
Inside the drawn window stands Inter, as in the program.
Overused Grotesk has the letters of English, Portuguese and Hungarian. The Russian pages are set in Inter at 92%, which gives small letters of the same
height, with Inter Display for the large lines; Chinese is the reader's own system font, with Overused Grotesk for Latin letters and digits. What a
language needs besides, smaller headings or wider lines, stands in `src/styles/langs.css` and nowhere else.
`1rem` is the unit of the sheet: it grows with the window (16 px at 1440 x 900, never more than 19), so drawings and space keep their proportions. On a phone it is 16 px.

## Grid

A sheet is never wider than `--sheet`, 90rem: on a large screen it lies in the middle. The first page is narrower still, 81rem, and the head stays the same on all of them.
Eight columns with a margin (`--m`) of 2.5rem; four on a phone (860 px and narrower). `.cols` is the grid, and it is not drawn.
A block of text inside it gets `.ink`: it stands `--pad` in, level with the text inside the tiles.
Sections are divided by space alone. What belongs together lies in one tile (`--card`, a hairline of `--line`, `--r4`), its rows divided by hairlines.
Compositions differ from section to section: something large and cropped, something small beside it. No rows of equal cards with an icon,
no label above a heading, no decorative numbers, no gradients, no glass. Two shadows: `--low` under a key or a chosen half,
`--high` under what floats (the finder, a window).

## The window

The pages show no screenshot of the window. `src/app` draws it in HTML and CSS from the program's own numbers, twenty-four views of it:
`<Window view="files" alt="…" lazy />`. It is sharp at any size, turns with the sheet, takes an accent (`/brand/`) and, where it is `live`, answers.
Its rules are in [src/app/README.md](src/app/README.md). The pictures inside the stories on `/releases/`, and the covers and the installer
on `/brand/`, are what was published and stay as they are.

On the first page the whole window stands on `.stage`, a lemon ground, and answers. A card there shows a part of it: `<Crop view="gate" at={[353, 290, 638]} alt="…" />`, left, top and width
in the window's own pixels. A crop begins at an edge that the window really has (a dialog, a panel) and is cut off by the edge of the card. It shows one thing, large enough to be read,
in the words of somebody who has just installed the program: no VPN, no Air.

## Drawings

`src/draw/iso.ts`: isometric, light from above. An edge with one visible face is thick, an edge between two faces is thin; joins are round.
`box`, `bar`, `body`, `prism` give faces, `draw(parent, shape, 'lemon' | 'dark' | '')` puts them in and redraws them in place. `at()` moves a group.
`src/draw/bolt.ts` is the bolt of the logo as a solid, `plates.ts` the plates of the page 404 and a `tree`, `forest.ts` the forest of `/awards/` on a canvas.
Painter's order: far things first (larger b, smaller a), low things first.
The logo itself is never redrawn: `src/data/letters.ts` and `public/favicon.svg` come from `tools/brand/make.py`.

## The marker

`.hl` is a phrase the marker can go over, `.hl.lit` one it has gone over; `lightMarks()` lights every `.hl[data-lit]` that is scrolled to.
One or two on a screen. It means "this is the point", or "you chose this".
The visitor has the marker too (`M`): what they mark is kept in their browser, for every sheet. Text that a script changes stands in `[data-live]`, otherwise marks would shift.

## A part of the window

The marker is for words. A place in the drawn window is never painted over: the part itself comes out of the window (`src/app/part.ts`), as a plate with an ink line around it
and a lemon edge below. A small part grows, the rest of the window goes quiet under a veil of its own ground. It works the same by day, at night and in Classic.
A part is named by a CSS selector inside the window (`part:` in `src/data/*`), never by pixels: so it is right in every language and after every change of the window, and it takes the shape and
the corners of the real element. `lift` takes parts out, `drop` puts them back, `show` draws the window first, `showSeen` waits until it is scrolled to, `find` and `boxOf` tell where a part is.
The window must not be turned while it is measured. What lies further down in a panel is rolled into sight first.
A selector has to find something in the English and in the Russian window; one part at a time, two only when they are one thought.

## Motion

Mechanical and short: things slide on their axis, keys sink, a lever swings, drums turn, the marker runs. 120 to 420 ms; `--snap`; `Glide` and `run` in `src/scripts/util.ts`.
Nothing loops for decoration and nothing moves before the visitor scrolls, points or presses, except one opening per page at most. The first page has more: see "The first page" below.
A running simulation is the visitor's own (they started it), and stops off the screen. The page itself never takes over scrolling.
`prefers-reduced-motion`: everything stands in its end state, all of the text included.

What a motion says is the same on every page. `src/styles/motion.css` holds what the pages share, and a new page takes it from there:

- **Another one of the same kind is chosen.** The marker slides from the old place to the new one: `.pair` for a switch, the class `slides` for any other row or list of choices.
  Between words that stand far apart it runs out of the one and into the other instead.
- **Something takes the place of something else** (a view, a dialog, the words beside a key, the next steps). The new one is laid on from the top, `wipe` in `util.ts`, 200 to 280 ms. A switch between two looks goes back the way it came.
  Whatever is large stays whole underneath until it is covered, so there is never an empty frame. A picture is changed only when the new one is ready.
- **More of the same is shown.** A fold opens to its height: the class `folds` on the list, `unfold` when a script opens it. "Open all" opens at once.
- **Something comes over the page** (the finder, the languages, a tip). It comes a few pixels from where it was called, and leaves faster than it came.
- **A value changes.** The bar, the gauge or the block goes to its new size; it does not start from nothing again.
- **Another sheet.** It comes in from the side on which it lies in the head, and the marker of the head runs to it. A link that is pointed at is drawn ahead, so nothing is waited for.
  Read whatever the visitor may have changed meanwhile (day or night, the marks) once more on `prerenderingchange`: `late` in `core.ts`.

### The first page

It shows what the program is by letting it work, and what it says by letting it happen.

- **It opens once in a visit** (`src/styles/home-motion.css`, `home/hero.css`, about two seconds). The words come up line by line; the bolt of the name falls and strikes, the lemon ground bursts out of the place with the edges of a lightning, and the
  window is thrown up onto it; in it the tiles, the columns and the rows take their places. The class `opens` is set in the head of the page before anything is painted, and `hero.ts` takes it away; whoever comes back from another sheet
  finds the page as it was.
- **Its window lives and works** (`src/app/alive.ts`, `doors.ts`). Each second the speeds waver and bytes come in, and the percent, the time left, the tiles and the queue follow by the program's own rules. Its buttons open its other
  windows. If nobody touches it, our pointer uses it once, by real presses, and goes as soon as the visitor's own comes.
- **A part tells its sentence by one thing that happens.** A line of a day and a line of fourteen years stand on one scale, and the scale has to be opened until the short one can be seen. The plug is pulled in the middle of a download, and out of
  three bars falls what each program had not written down. A number is pulled out of the code and the window changes with it.
- **Every card plays a scene of its own** (`src/scripts/home/scenes/`, the first card in `play.ts`), and `acts.ts` gives all of them their turns. For these:

- **A scene is one simple thing that says what the card is about.** The play button is the sun of the film; a question lies on the graph and presses it flat, and is the answer once it has been asked; a drive fills up to a mark and everything stops
  there; episodes come in at the top of a list; a row is gone and two keys strike it back; one sprout is a wood. Nothing in it that has to be explained, and never two ideas in one picture.
- **It is a function of time.** `draw(t)` puts everything where it is at that moment, so any moment can be looked at: `acts.hold('do-why', 2.5)` in the console, `acts.go()` to go on. It begins and ends with something that is true and can stand:
  without scripts, with `prefers-reduced-motion` and at rest the card is that picture. `Hand` puts places, styles and words on the parts of a window and takes all of it off again. What is not there at first is taken away before the card is seen (`opens`).
- **The window stays true.** Its own words (`say` gives them in Russian), sums that are right at every moment, and nothing the program would not do.
- **What moves, moves whole:** by `transform` and `clip-path`, never by a crossfade. Whoever lands is felt by the neighbours (`thud`), rows make room first (`give`), a press is the button itself getting smaller (`tap`), figures turn digit by digit (`odo`).
- **The pointer is our own** (`pointer.ts`, the one of the films in the README), and it is there only where somebody has to press something.
- **One has the word at a time, and then it is quiet.** A round begins when half of the card is seen and the one before has said what it has to say (`until`), so there is never more than one pointer. After its round the picture stands: nobody can read
  one that begins again. It plays again only for whoever comes back to it. What stands there before the round must not look as if it had not loaded. A part that the visitor has taken into their own hands plays no scene any more, and does what they do.
- **What lies further down comes when it is got to**, once (`reveal.ts`, the rest of `home-motion.css`), and each part in a way that means something: the marker writes "No ads. No account. No telemetry.", the facts come up into their rows, the
  questions roll down, the ground of the download fills from below and the files come up out of it, and at the very end the bolt strikes into the name. Text comes up from behind its own lower edge, it does not fade. Whoever is taken somewhere by a link,
  or scrolls past, finds everything in its place. Nothing that could already be read goes away again.
- **The bolt is what this site moves with** (`scripts/strike.ts`, `styles/strike.css`, on every page). A button that is pointed at is split by a lightning from where the pointer comes in: it flickers once, its jagged edges run apart, and the button
  jolts. The bolt of the name at the foot strikes into its place and throws the letters aside. Shards fly only where something has struck. A press on a download lets its sign fall, as the file does, runs a line through the button, and says
  below what the system will ask at the first start.
- **The first time counts.** Chrome compiles every new kind of gradient when it is first seen, and whatever moves stands still for 50 to 130 ms meanwhile. A stroke of one colour is an element or `--stroke` (`motion.css`), never a `linear-gradient`. What stays as it is lies on a canvas of its own and is not painted again (`wood.ts`).

The other openings: the rails of the swarm run in, the piles of the releases grow. Before the scripts come a picture is
whole (the window, the keyboard, the bolt) or its place is empty and of the right size (the swarm); never a half of it. An opening starts from what stands there. Motion that a script starts must hold when it is pressed ten times in a second.

## Words

Plain English, sentence case, no em or en dashes, short sentences, curly apostrophes. Say what it does, not how wonderful it is.
Every fact and number comes from README, CHANGELOG, `docs/releases` or the program's source. VPN seeding is an extra and is introduced as one.
The 19 secret awards are never named, described or shown, only the covered cup. A joke is welcome when it is dry and true.

In the other languages the same voice, written anew and not word by word. The Russian pages call everything on the program's screen by the program's own
Russian names. Portuguese, Chinese and Hungarian leave those names in English, because the reader sees them in English.
Nobody is sent to another language by himself: the globe in the head says once, quietly, that the page exists in the language of the browser.

## Works for everybody

One h1 a page, real links and buttons, a label on every control, focus always visible, tap targets of 24 px and more, AA contrast on both prints,
all text readable without scripts and with reduced motion. No request leaves the site. Nothing is sent anywhere: the checksum page reads the file in the browser.
