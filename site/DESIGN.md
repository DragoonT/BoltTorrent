# BoltTorrent site: brief, concept, system

## Brief

* **Subject:** BoltTorrent, a BitTorrent client for Windows and macOS (Rust, GPL-3.0-or-later).
* **Audience:** people who already run a torrent client, mostly qBittorrent, and look for a faster or calmer one.
* **Job:** say what it is in three seconds, show the real window, get the download started.
* **Material:** the mark (`tools/brand/bolt.py`), the real window rendered off screen in demo mode, 64 animated trophies,
  the README. Nothing is invented: every number and claim comes from the README, the changelog or the release.
* **Language:** English, like the release stories.

## Three concepts

| | A. The page is a torrent (material) | B. Head and shank (name) | C. Sprout to Taiga (process) |
|---|---|---|---|
| Idea | The page is cut into 333 pieces; the same 333 keep streaming on and locking into whatever a section is about | A bolt is a lightning and a fastener: the page is plates held by bolts | Every copy you give away plants a tree; scrolling is sharing |
| Anchor | The app's own piece map: "219 of 333 pieces" of the demo's Arch Linux image | The T of the name, a bolt head over a lightning | The ranks of copies in the app: 1, 10, 100, 1,000, 10,000 |
| Signature | One swarm of strips becomes the mark, the window, two networks, a forest, the mark again | Bolts turn and plates come off | A forest grows behind the text |
| Originality / fit / feasibility / portability | 4 / 5 / 4 / 1 | 3 / 3 / 3 / 3 | 4 / 3 / 4 / 2 |

**A.** It is the only one that explains what the program does while it decorates, and it cannot be moved to a program that is not a torrent
client. C lives on inside it as one formation.

## Concept card

```
Idea:        this page is a torrent of 333 pieces, and you download it by reading it
Metaphor:    a piece map: strips that arrive out of order and lock into rows
Signature:   one swarm of 333 strips that streams from section to section (src/motion/swarm.ts)
Emotion:     a rush, then the click of the last piece
Motion verb: stream and lock (fast sideways travel, thin while moving, a dead stop, no bounce)
Screenshot:  the black bolt of 333 strips on lemon, splitting the word Bolt|orrent
```

**Why 333 works:** 333 = 3 x 3 x 37. The mark, the window and the tree are 37 rows of 9, the nine peers hold 37 pieces each, and the
rows of the grove (3 trees), the forest (9) and the taiga (27) add up to 333. No strip is ever added or dropped.

**The bar at the bottom is true.** The page's height is cut into 333 slices, and a slice is yours once it was on your screen. Jump
over a section and the bar keeps a gap. The mark at the end is built from the pieces you have, with holes for the ones you skipped and
a button that takes you to them.

## System

* **Palette** (from `tools/brand/bolt.py`): lemon `#E4F21A` ground of the brand moments, ink `#0A0A0B`, chalk `#F4F4F5` for reading,
  graphite `#5A5A60` secondary text on chalk, ash `#A9A9B0` secondary text on ink. Lemon is a field, not an accent on black.
* **Type:** Archivo variable (width 62 to 125, weight 400 to 900), one file. Display is wide and heavy, text is normal width. The width
  axis has a job: the copy counter fills the same measure from "1×" (widest) to "10,000×" (narrowest).
* **Grid:** 12 columns, gutter 16 to 40 px. Text hangs from columns 1, 5 and 9.
* **Shape:** square corners. Strips are the only ornament.
* **Motion:** `expo.out` for entrances, `expo.inOut` for the curtain, 0.3 to 0.45 s for hovers. Everything travels sideways.
* **Hovers:** buttons flood with five strips that lock into a fill; nav links gather a broken line into a whole one; the underline of a
  link in a sentence rises and floods it; trophies play.
* **Idle:** strips of a shape keep being exchanged, as in a swarm, and never slide under words; along a bar of pieces a check runs from
  the first to the last one. Off under reduced motion.
* **Loader:** none. The pieces arriving in the first 1.6 s are the loader, and the text is readable before them.

## Pages

```
/            hero (lemon) > what a torrent is > the window, two looks (lemon) > daily parts (chalk) > VPN (ink)
             > copies that grow (lemon) > awards and plain facts (chalk) > the last piece, download (lemon)
/download/   Windows and Mac, first start, what the installer changes, checks (ink, an arrow of 333 strips)
/features/   the full list with a filter (chalk)
/404         "Piece 404 of 333"
```

```
HERO 1440                                        HERO 390
+--------------------------------------------+   +------------------+
|                    [ head     ]    nav     |   | nav              |
| note               [__________]   H1 H1    |   | [  head       ]  |
| note                 /####/       H1 H1    |   |    /###/         |
|                     /####/__      H1       |   |   /####/_        |
|                    /_ ####/       [Win]    |   |     /##/         |
|                      /##/         [Mac]    |   | Bolt / orrent    |
|  B o l t            /#/    o r r e n t     |   | H1 H1 H1         |
|=status bar: 34 of 333 =====================|   | [Win] [Mac]      |
+--------------------------------------------+   +=34 of 333========+
```

Every section has a layout of its own: poster, statement, stage with side controls, list with a sticky screen, full-bleed lanes,
full-bleed forest with a counter, wall of trophies, plain facts in columns, poster again.

## Genericness test

* Black with an acid accent was the obvious route for this brand, so the ground is lemon and black is the figure.
* Pixel dissolves are this year's effect. The strips are not pixels: they are rows, they are counted, and they mean something.
* No feature cards, no eyebrow labels, no mono face for small text.
* Two or three sentences a section. The numbers are the release's own.

## Reduced motion, no canvas, no script

Each formation is also drawn on the server as a still SVG from the same geometry (`src/lib/forms.ts`), so the mark, the lanes
and the taiga stand complete without the canvas. The screenshots are plain `<img>`.
