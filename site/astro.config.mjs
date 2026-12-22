// @ts-check
import { defineConfig } from 'astro/config';
import sitemap from '@astrojs/sitemap';
import { readdir, readFile, rm, writeFile } from 'node:fs/promises';

// The address the site will live at: canonical links, the sitemap, robots.txt and the social picture depend on it. It may be a folder of a host.
// SITE_URL=https://example.org npm run build
const address = new URL(process.env.SITE_URL ?? 'https://bolttorrent.example'), site = address.origin, base = address.pathname.replace(/\/+$/, '');

/** The styles of every page in one order: the fonts, the drawn window, what all pages share, and the page's own last, so that a page can change what is shared. Astro leaves this to chance: it differed from page to page and from build to build. */
const order = async (/** @type {URL} */ dir) => {
  const css = /<link rel="stylesheet" href="[^"]*\/_astro\/[^>]+>|<style>[^]*?<\/style>/g, kinds = [/^<style>@font-face/, /\/Window\./, /\/Sheet\./];
  const rank = (/** @type {string} */ one) => { const i = kinds.findIndex((k) => k.test(one)); return i < 0 ? kinds.length : i; };
  for (const f of await readdir(dir, { recursive: true })) {
    if (!f.endsWith('.html')) continue;
    const at = new URL(f.replaceAll('\\', '/'), dir), html = await readFile(at, 'utf8'), end = html.indexOf('</head>'), head = html.slice(0, end), now = head.match(css) ?? [], sorted = [...now].sort((a, b) => rank(a) - rank(b)); let i = 0;
    if (!/[\\/]window[\\/]|^window/.test(f) && end > 0 && now.length > 1 && !now.some((one) => kinds[2].test(one))) throw new Error(`${f}: which of its styles are the shared ones?`);
    if (sorted.join() !== now.join()) await writeFile(at, head.replace(css, () => sorted[i++]) + html.slice(end));
  }
};

/** Puts the folder of the host before every address in the finished files that starts at the root. Scripts do it themselves: src/i18n/base.ts. */
const move = async (/** @type {URL} */ dir) => {
  const root = `(?!/|${base.slice(1)}/)`, own = new RegExp(`${site.replaceAll('.', '\\.')}/${root}`, 'g');
  const inHtml = new RegExp(`(\\s(?:href|src|poster|data-reel|data-svg)=")/${root}`, 'g'), inCss = new RegExp(`url\\((["']?)/${root}`, 'g'), left = new RegExp(`\\s(?!data-have=|data-sheet=)[\\w:-]+="(?:[^"]*, *)?/${root}[^"]*"`);
  for (const f of await readdir(dir, { recursive: true })) {
    if (!/\.(html|css|xml|txt)$/.test(f)) continue;
    const at = new URL(f.replaceAll('\\', '/'), dir), was = await readFile(at, 'utf8');
    const now = was.replace(own, `${site}${base}/`).replace(inHtml, `$1${base}/`).replace(inCss, `url($1${base}/`), lost = f.endsWith('.html') && left.exec(now);
    if (lost) throw new Error(`${f}: an address without the folder ${base}:${lost[0].slice(0, 120)}`);
    if (now !== was) await writeFile(at, now);
  }
};

export default defineConfig({
  site,
  trailingSlash: 'always',
  i18n: { defaultLocale: 'en', locales: ['en', 'ru', 'pt', 'zh', 'hu'], fallback: { ru: 'en', pt: 'en', zh: 'en', hu: 'en' }, routing: { prefixDefaultLocale: false, fallbackType: 'rewrite' } },
  integrations: [
    sitemap({ filter: (page) => !/\/(404|window)\//.test(page) }),
    // The program speaks English and Russian, so the drawn windows are needed in these two only.
    { name: 'windows', hooks: { 'astro:build:done': async ({ dir }) => { for (const l of ['pt', 'zh', 'hu']) await rm(new URL(`${l}/window/`, dir), { recursive: true, force: true }); } } },
    { name: 'styles', hooks: { 'astro:build:done': ({ dir }) => order(dir) } },
    ...(base ? [{ name: 'folder', hooks: { 'astro:build:done': (/** @type {{ dir: URL }} */ { dir }) => move(dir) } }] : []),
  ],
  prefetch: { prefetchAll: true, defaultStrategy: 'hover' },
  devToolbar: { enabled: false },
  build: { inlineStylesheets: 'auto', ...(base ? { assetsPrefix: base } : {}) },
  vite: { define: { __BASE__: JSON.stringify(base) } },
});
