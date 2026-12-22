# The BoltTorrent site

Twelve pages and a 404, static, built with [Astro](https://astro.build), plain TypeScript and no UI or animation library. The idea and
the rules of the look are in [DESIGN.md](DESIGN.md): read it before changing a page.

```sh
npm install
npm run dev        # http://localhost:4321
npm run check      # types
npm run build      # dist/, any static host serves it
npm run offline    # offline/, the same pages as single files that open with a double click
```

The address the site will live at goes into the build, for the canonical links, the sitemap and the link picture:

```sh
SITE_URL=https://example.org npm run build
```

## After a release

```sh
node scripts/release.mjs     # version, date, file sizes and checksums into src/data/release.json
node scripts/releases.mjs    # the stories of all versions and their pictures, from docs/releases and CHANGELOG.md
```

Then look at `src/data/features.ts`, `faq.ts` and `keys.ts`: they are written by hand from the README and the program's page Settings, Shortcuts.
If the program's window has changed, change it in `src/app` too (below).

## Where things are

```
src/data/       every fact the pages show
src/layouts/    Sheet.astro: head, foot, finder, marker, night print
src/app/        the program's window, drawn in HTML and CSS: see src/app/README.md
src/draw/       isometric drawings: the camera and boxes, the bolt, the plates of the cover, the forest
src/scripts/    core.ts is on every page; one file or folder for each page's own toy
src/styles/     tokens.css and base.css for all, one file for each page
```

## Pictures

* The pages show no screenshot of the window: `<Window view="files" />` draws it. `scripts/shots.mjs` turns raw pictures of the real window (demo data, taken
  off screen by `tools/gpui-shots.ps1`) into the ones `scripts/window-check.mjs` lays the drawing over, to see where they part. They stay outside the site.
* `scripts/window-names.mjs` looks for class names that the window and the pages both use.
* `scripts/trophies.mjs` copies the awards that are no secret out of the program and draws a still of each.
* `scripts/og.mjs` takes `public/og.png`, the picture a link to the site shows.
* `scripts/look.mjs` photographs a page at chosen places, for a check by eye.

## What is not ours

| | where | licence |
|---|---|---|
| Overused Grotesk | `public/fonts/overused-grotesk-*.woff2` | SIL Open Font License 1.1, `public/fonts/OFL.txt` |
| Inter and Inter Display, only the letters the drawn window needs | `public/fonts/inter-*.woff2` | SIL Open Font License 1.1, `public/fonts/OFL-Inter.txt` |
| with icons, as the program has them | the sprite `/window/icons.svg` | MIT, `public/licences/with-icons.txt` |
| lottie-web, plays the awards | bundled into the scripts | MIT, `public/licences/lottie-web.txt` |
