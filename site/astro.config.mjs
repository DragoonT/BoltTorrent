// @ts-check
import { defineConfig } from 'astro/config';
import sitemap from '@astrojs/sitemap';

// The address the site will live at: canonical links, the sitemap, robots.txt and the social picture depend on it.
// SITE_URL=https://example.org npm run build
const site = process.env.SITE_URL ?? 'https://bolttorrent.example';

export default defineConfig({
  site,
  trailingSlash: 'always',
  integrations: [sitemap({ filter: (page) => !/\/(404|window)\//.test(page) })],
  prefetch: { prefetchAll: true, defaultStrategy: 'hover' },
  devToolbar: { enabled: false },
  build: { inlineStylesheets: 'auto' },
});
