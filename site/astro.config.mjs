// @ts-check
import { defineConfig } from 'astro/config';
import sitemap from '@astrojs/sitemap';
import { readdir, readFile, rm, writeFile } from 'node:fs/promises';

// The address the site will live at: canonical links, the sitemap, robots.txt and the social picture depend on it.
// SITE_URL=https://example.org npm run build
const site = process.env.SITE_URL ?? 'https://bolttorrent.example';

/** The styles of every page in one order: the fonts, the drawn window, what all pages share, and the page's own last, so that a page can change what is shared. Astro leaves this to chance: it differed from page to page and from build to build. */
const order = async (/** @type {URL} */ dir) => {
  const css = /<link rel="stylesheet" href="\/_astro\/[^>]+>|<style>[^]*?<\/style>/g, kinds = [/^<style>@font-face/, /\/Window\./, /\/Sheet\./];
  const rank = (/** @type {string} */ one) => { const i = kinds.findIndex((k) => k.test(one)); return i < 0 ? kinds.length : i; };
  for (const f of await readdir(dir, { recursive: true })) {
    if (!f.endsWith('.html')) continue;
    const at = new URL(f.replaceAll('\\', '/'), dir), html = await readFile(at, 'utf8'), end = html.indexOf('</head>'), head = html.slice(0, end), now = head.match(css) ?? [], sorted = [...now].sort((a, b) => rank(a) - rank(b)); let i = 0;
    if (!/[\\/]window[\\/]|^window/.test(f) && end > 0 && now.length > 1 && !now.some((one) => kinds[2].test(one))) throw new Error(`${f}: which of its styles are the shared ones?`);
    if (sorted.join() !== now.join()) await writeFile(at, head.replace(css, () => sorted[i++]) + html.slice(end));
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
  ],
  prefetch: { prefetchAll: true, defaultStrategy: 'hover' },
  devToolbar: { enabled: false },
  build: { inlineStylesheets: 'auto' },
});
