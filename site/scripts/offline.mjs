// Packs the built site into files that open from the disk with a double click: node scripts/offline.mjs
// Each page becomes one HTML file in offline/ with its styles, scripts, font, pictures and animations inside.
// Between the pages there is a plain load instead of the animated change: a page from the disk may not fetch another one.
import { build } from 'esbuild';
import { existsSync } from 'node:fs';
import { mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import path from 'node:path';

const dist = path.resolve('dist'), out = path.resolve('offline');
if (!existsSync(path.join(dist, 'index.html'))) { console.error('No dist/ yet: npm run build first'); process.exit(1); }

const pages = { 'index.html': 'index.html', 'features/index.html': 'features.html', 'download/index.html': 'download.html', '404.html': '404.html' };
const types = { '.woff2': 'font/woff2', '.webp': 'image/webp', '.png': 'image/png', '.svg': 'image/svg+xml', '.tgs': 'application/gzip' };
const inside = new Map();
const data = async (url) => {
  if (!inside.has(url)) inside.set(url, `data:${types[path.extname(url)]};base64,${(await readFile(path.join(dist, url))).toString('base64')}`);
  return inside.get(url);
};
const replaceAll = async (text, re, fn) => {
  const parts = await Promise.all([...text.matchAll(re)].map((m) => fn(...m)));
  return text.replace(re, () => parts.shift());
};

/** The page's module scripts with everything they import, as one script without imports. */
const bundle = async (code) => {
  const { outputFiles } = await build({
    stdin: { contents: code, resolveDir: dist, loader: 'js' }, bundle: true, write: false, format: 'iife', minify: true, logLevel: 'error',
    plugins: [{ name: 'dist', setup: (b) => b.onResolve({ filter: /^\// }, (a) => (a.path.startsWith('/_astro/') ? { path: path.join(dist, a.path) } : undefined)) }],
  });
  return outputFiles[0].text;
};
/** Replaces "</script" so that a script can stand inside the page. */
const safe = (js) => js.replace(/<\/script/gi, '<\\/script');

await rm(out, { recursive: true, force: true });
await mkdir(out, { recursive: true });

for (const [from, to] of Object.entries(pages)) {
  let html = await readFile(path.join(dist, from), 'utf8');

  html = await replaceAll(html, /<link rel="stylesheet" href="(\/[^"]+)"[^>]*>/g, async (_m, href) => `<style>${await readFile(path.join(dist, href), 'utf8')}</style>`);
  html = await replaceAll(html, /url\(["']?(\/[^"')]+)["']?\)/g, async (_m, url) => `url(${await data(url)})`);
  html = html.replace(/<link rel="(?:preload|modulepreload|sitemap|canonical)"[^>]*>/g, '');

  const modules = [];
  html = html.replace(/<script type="module"(?: src="([^"]+)")?[^>]*>([\s\S]*?)<\/script>/g, (_m, src, code) => { modules.push(src ? `import ${JSON.stringify(src)};` : code); return ''; });
  const js = await bundle(modules.join('\n'));
  const packed = {};
  for (const [, id] of html.matchAll(/data-award="([^"]+)"/g)) packed[`/trophies/${id}.tgs`] = await data(`/trophies/${id}.tgs`);
  const files = Object.keys(packed).length ? `{const files=${JSON.stringify(packed)},get=window.fetch;window.fetch=(url,...rest)=>get(files[url]||url,...rest)}` : '';

  html = await replaceAll(html, /\ssrcset="[^"]*"/g, async () => '');
  html = await replaceAll(html, /(src|href)="(\/[^"]+\.(?:webp|png|svg))"/g, async (_m, attr, url) => `${attr}="${await data(url)}"`);
  html = html.replace(/href="\/(features|download)\/(#[^"]*)?"/g, 'href="$1.html$2"').replace(/href="\/(#[^"]*)?"/g, 'href="index.html$1"');
  html = html.replace('</body>', () => `<script>${safe(files + js)}</script></body>`);

  const left = [...html.replace(/<script[\s\S]*?<\/script>/g, '').matchAll(/(?:src|href)="(\/[^"]*)"/g)].map((m) => m[1]);
  if (left.length) console.warn(`${to}: still points at ${[...new Set(left)].join(', ')}`);
  await writeFile(path.join(out, to), html);
  console.log(to, `${(Buffer.byteLength(html) / 1048576).toFixed(1)} MB`);
}
