// A drawn window stands in a page that has styles of its own. This tells which class names of the window a sheet's css also speaks of:
//   node scripts/window-names.mjs      (nothing printed = no clash)
import { readdir, readFile } from 'node:fs/promises';
import path from 'node:path';
const files = async (dir, ext) => (await readdir(dir, { recursive: true })).filter((f) => f.endsWith(ext)).map((f) => path.join(dir, f));
const site = new Map();
for (const f of await files('src/styles', '.css')) for (const [, list] of (await readFile(f, 'utf8')).replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/([^{}]+)\{/g))
  for (const one of list.split(',')) { const own = one.trim().split(/[\s>+~]+/).filter(Boolean); for (const c of (own[0] ?? '').matchAll(/^\.([a-z][\w-]*)(?=:|$)/gi)) if (!site.has(c[1])) site.set(c[1], `${path.basename(f)}: ${one.trim().slice(0, 60)}`); }
const used = new Map();
for (const f of await files('src/app', '.ts')) {
  const t = await readFile(f, 'utf8');
  for (const m of t.matchAll(/class="([^"$]*)|cx\(([^)]*)\)/g)) for (const c of (m[1] ?? [...(m[2] ?? '').matchAll(/'([\w -]+)'/g)].map((x) => x[1]).join(' ')).split(/\s+/)) if (/^[a-z][\w-]*$/i.test(c)) used.set(c, path.basename(f));
}
const shared = new Set(['win', 'app']);
let n = 0;
for (const [c, f] of [...used].sort()) if (site.has(c) && !shared.has(c)) { console.log(`.${c}  (${f})  is also in ${site.get(c)}`); n++; }
process.exitCode = n ? 1 : 0;
