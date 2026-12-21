# How our trophies are drawn and how they act

The bar is Telegram's collectible gifts. We measured 125 of them against our own (`measure.py`): the still
pictures were level, the acting was not. A gift plays a small scene; ours hopped a little and shone. So a
trophy here is **a three-second scene with one event of its own**, and it says what the award is for.

Everything is drawn by us. Look at gifts for timing and staging, never for shapes: no contour, frame or
character is taken from them.

## The picture

* One whole thing on a transparent ground, its longer side 84 to 94 % of the canvas at rest.
* An outline of the thing's own hue, much darker (never black), 8 px inside a 15 px dark stroke; a light rim
  just inside it; three to five colours of one material; one or two white gleams. `Mat`, `enamel`, `body`,
  `relief`, `jewel` in `kit.py` and `parts.py` give all that: use them, do not mix paints by hand.
* Readable at 48 px: one silhouette, few big shapes, text only on the thing itself.
* `glow`/`halo` is light, not a disc: it must not show an edge on dark or on white.
* No comic rays, speed lines, flat arcs hanging in the air, or grey smoke rings. Air is shown by what it
  carries: dust, leaves, drops, sparks.

## The scene

| frames | what happens |
|---|---|
| 0 to 10 | rest. Frame 0 is the picture that stands on the card (`t.poster` if another one is) |
| 8 to 26 | it gathers itself: crouches, leans away, breathes in, looks up. Opposite to what follows |
| 26 to 70 | the event, fast. One clear idea, large enough to see at 96 px |
| 70 to 130 | what comes of it: things fly and fall, it lands, sways past the mark, less and less |
| 130 to 180 | it is itself again, but alive: a blink, a gleam, two or three sparks |

* **One event, its own.** Two trophies must not share one. A generic hop is not an event. Say it in the
  docstring in one sentence; if the sentence would fit another trophy, find a better one.
* **The silhouette acts**, not only details inside it: `story` in `check.py` is how much of the outline
  leaves its place (gifts: 0.31 to 0.6). The whole thing bends, turns, opens, flies apart, comes back.
* **Weight.** Anticipation, then speed, then overshoot, then two or three smaller swings. A thing that lands
  is flattened and throws dust; a thing that is thrown is drawn out along its way.
* **Nothing moves alone.** Loose parts (tails, tags, leaves, flames, ribbons, hats) follow one to four frames
  late and swing longer. Use `f - 3` in their functions, or a `settle` of their own.
* **Faces act first.** Eyes go to where the thing will happen, then the body follows; a blink on the hit.
* **It closes.** Frame 180 is frame 0: every function is back at its start with nothing still falling.

## The moves (`acting.py`)

`pose` is the null a whole body hangs on: offset, turn, scale, `squash` with its volume kept, and `lean`, where
the foot stays planted and the top goes: this one makes stiff things alive. `leap` gives a jump (offset and
squash), `spin` a wound-up turn, `settle` the ringing after a hit, `during` and `calm` switch things on and
off softly, `keyed` draws any curve through points. `burst` throws `coins`, `stars`, `hearts`, `drops`,
`confetti` or your own drawer; `dust` puffs where something lands; `splash` is water; `wink` lights parts one
after another; `shadow_of` is the floor shadow under something that jumps. `art/cups.py` and `art/medals.py`
are written this way from end to end: read them first.

Worth knowing before you lose an hour:

* In `K` and `keyed` the ease belongs to the key the move **starts** from. `"in"` speeds up (a fall), `"out"`
  slows down (a throw), `"go"` starts at speed and runs down (a spin), default `"io"` does both.
* The canvas is almost full, so a real jump leaves it. Make room: squash or shrink first, jump 10 to 30 px,
  or lower the `fit`. Throwing something up pushes the thrower down, which gives room at the top.
* `burst` drawn before the body comes out from behind it and is usually prettier; after the body only for things
  that leave an opening, and then draw the near lip again over them (`lip` in cups.py).
* Things that appear, vanish or change places do it at an exact frame: `ip`/`op`, or an opacity with
  `B(..., 1)`. With a coarser step they ghost for a frame or two. Hide the change in a fast move.
* A tremble faster than `math.sin(f * 0.72)` flickers. Slower than `f * 0.3` it is a sway.
* `Morph` needs the same number of vertices on every frame.
* `step` costs bytes. 2 for fast turns and squashes, 3 or 4 for most, 6 for slow life. A file is at most 64 KB,
  and a frame at most about 300 paints (the window's player draws them on the CPU).
* The player knows: shape and null layers with parents, transforms without skew, one mask on a layer, groups, static
  or morphing paths, flat and gradient paint with fixed stops (their ends may move), trim. Nothing else: no mattes,
  no even-odd, no blend modes, no trim offset. Lean is made of two turned scales for that reason: use `pose`.

## Looking and checking

    py -3.12 -B -X utf8 check.py --out DIR key            the gates, and DIR\key.png: 24 frames in reading order
    py -3.12 -B -X utf8 sheet.py --film OUT.png key @40 @64   every frame of one move
    py -3.12 -B -X utf8 sheet.py --big OUT.png key @0 @60     large, to see the drawing

Gates of `check.py`: nothing cut off by the canvas, no holes, jumps or flashes, the loop closes, 64 KB, `story`
0.30, `fill` 0.82, `move` 1.6. They catch the breakage; whether it is beautiful is seen only in the pictures, so
look at every one: the film first, then the event frame by frame, then two or three frames large.
`build.py key ...` writes the file for the window.
