# The BoltTorrent site

Three pages and a 404, static, built with [Astro](https://astro.build). The idea, the system and the reasons are in
[DESIGN.md](DESIGN.md).

```sh
npm install
npm run dev        # http://localhost:4321
npm run build      # dist/, any static host serves it
npm run offline    # offline/, the same pages as single files that open with a double click
```

The address the site will live at goes into the build, for the canonical links, the sitemap and the link picture:

```sh
SITE_URL=https://example.org npm run build
```

## After a release

`src/data/site.ts` holds the version, its date, the file names and sizes, and all the words of the pages. Change `version`, `released` and the sizes in `builds` there, then build.

## Pictures

* `scripts/media.mjs` cuts the window's pictures out of raw shots of the app in demo mode (`tools/gpui-shots.ps1`); the sizes it expects
  are at its top.
* `scripts/trophies.mjs` copies the awards named in `src/data/awards.ts` out of the app and draws a still of each.
* `scripts/look.mjs` photographs a built page at chosen places, for a check by eye.
* `public/og.png` is the first screen at 1200x630. Take it again when the version in it is old.

## Where things are

```
src/lib/forms.ts       the shapes: each is 333 strips, drawn by the canvas and as a still SVG
src/motion/swarm.ts    the strips that stream from shape to shape
src/motion/pagemap.ts  the 333 pieces of the page and the bar at the bottom
src/motion/home.ts     the looks, the daily list, the VPN switch, the counter, the awards
src/engine/            scrolling, reveals, the change of pages
```
