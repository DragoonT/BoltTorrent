# The site of BoltTorrent: how it looks and why

**Idea.** The owner's manual of a machine held together by a bolt, marked up in lemon.
It joins two of the styles the owner chose from: the quiet one (warm paper, the real window shown large, a marker that reads it)
and the manual (a grid of eight printed columns, the program taken apart in isometric line drawings, toys that work).

**What people should remember.** On the cover the program stands taken apart. You scroll, the plates close, the bolt of the logo
drops through them, the whole thing turns to face you and is the real window, and the head of the bolt becomes the first stroke of the marker.

## Colours: three

| | paper (day) | night print | |
|---|---|---|---|
| `--paper` | `#eeece8` | `#111113` | the sheet |
| `--card` | `#faf9f5` | `#1a1a1d` | a face that lies on it |
| `--ink` | `#131215` | `#f1efea` | text and lines |
| `--grey` | `#5c5a55` | `#a5a29b` | captions; still AA on paper |
| `--line` | `#d5d2ca` | `#29282c` | the printed columns |
| `--tint` | `#dedbd3` | `#2b2a2f` | the shaded side, a hovered button |
| `--lemon` | `#e4f21a` | the same | the marker, the bolt, "yours, live, chosen" |

Lemon is a filled face with an ink outline or a stroke of the marker. Never a thin line, never text on paper (it cannot be read there).
Text on lemon is `--on-lemon`, by day and by night. The main button is `.btn.solid`: ink with lemon words by day, lemon with ink words at night.
No other colour is added by the site: colour comes from the pictures of the program and from its trophies.
A drawing takes its faces from `--f-*` (plain), `--l-*` (lemon), `--p-*` (a piece), `--i-*` (dark).

The sheet is paper unless the visitor turns it over (`N`, or the button in the head). `html[data-theme=night]`; the choice is kept.
Every picture of the window is a pair: `<Shot name="files" alt="…" />` shows the light one on paper and the dark one at night.

## Type: Overused Grotesk, 400, 500, 600

h1 5.5rem (-.045em), h2 3.5rem, h3 1.375rem, `.lead` 1.5rem, body 1.0625rem, `.note` .9375rem. Nothing smaller than 14 px.
`.huge` for one enormous word or number on a page. `code` is the system's monospace, only for paths, commands and hashes.
`1rem` is the unit of the sheet: it grows with the window (16 px at 1440 x 900), so drawings and space keep their proportions. On a phone it is 16 px.

## Grid

Eight printed columns with a margin (`--m`) of 2.5rem; four on a phone (860 px and narrower). `.cols` is the grid.
A block of text inside it gets `.ink`: it stands `--pad` away from the line and covers the printed lines behind its words.
Sections are divided by a full ink line (`.next`). Buttons, fields, cells are square; only the program's own window and the marker are round.
Compositions differ from section to section: something large and cropped, something small beside it. No rows of equal cards with an icon,
no label above a heading, no decorative numbers, no gradients, no glass, no shadows except the hard one under the finder.

## Drawings

`src/draw/iso.ts`: isometric, light from above. An edge with one visible face is thick, an edge between two faces is thin.
`box`, `bar`, `body`, `prism` give faces, `draw(parent, shape, 'lemon' | 'dark' | '')` puts them in and redraws them in place. `at()` moves a group.
`src/draw/bolt.ts` is the bolt of the logo as a solid, `plates.ts` the five plates of the cover and a `tree`, `forest.ts` the forest on a canvas.
Painter's order: far things first (larger b, smaller a), low things first.
The logo itself is never redrawn: `src/data/letters.ts` and `public/favicon.svg` come from `tools/brand/make.py`.

## The marker

`.hl` is a phrase the marker can go over, `.hl.lit` one it has gone over; `lightMarks()` lights every `.hl[data-lit]` that is scrolled to.
`.mark` is the same over a picture (it multiplies by day and turns the place to its negative at night); `.lit` on it or its parent shows it.
One or two on a screen. It means "this is the point", or "you chose this".
The visitor has the marker too (`M`): what they mark is kept in their browser, for every sheet. Text that a script changes stands in `[data-live]`, otherwise marks would shift.

## Motion

Mechanical and short: things slide on their axis, keys sink, a lever swings, drums turn, the marker runs. 120 to 420 ms; `--snap`; `Glide` and `run` in `src/scripts/util.ts`.
Nothing loops for decoration and nothing moves before the visitor scrolls, points or presses, except one opening per page at most.
A running simulation is the visitor's own (they started it), and stops off the screen. The page itself never takes over scrolling.
`prefers-reduced-motion`: everything stands in its end state. Between sheets the browser's own view transition moves the lemon of the current cell.

## Words

Plain English, sentence case, no em or en dashes, short sentences, curly apostrophes. Say what it does, not how wonderful it is.
Every fact and number comes from README, CHANGELOG, `docs/releases` or the program's source. VPN seeding is an extra and is introduced as one.
The 19 secret awards are never named, described or shown, only the covered cup. A joke is welcome when it is dry and true.

## Works for everybody

One h1 a page, real links and buttons, a label on every control, focus always visible, tap targets of 24 px and more, AA contrast on both prints,
all content readable without scripts and with reduced motion. No request leaves the site. Nothing is sent anywhere: the checksum page reads the file in the browser.
