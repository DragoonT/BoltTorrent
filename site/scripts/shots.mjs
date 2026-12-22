// Turns raw pictures of the program's window into the site's: node scripts/shots.mjs <folder with the raw PNGs>
// The raw ones come from the program itself, off screen, on demo data: tools/gpui-shots.ps1 of this repository with
// -Width 1360 -Height 850, text 110 %, each view light and dark, named w-<view>-<light|dark>.png (1684x1055).
import { readdir, mkdir } from 'node:fs/promises';
import path from 'node:path';
import sharp from 'sharp';

const raw = process.argv[2];
if (!raw) { console.error('usage: node scripts/shots.mjs <raw folder>'); process.exit(1); }
const skip = ['logs', 'look']; // the log names an adapter, the first start is drawn elsewhere
const out = path.resolve('public/shots');
await mkdir(out, { recursive: true });
let sum = 0;
for (const f of (await readdir(raw)).filter((n) => /^w-.*\.png$/.test(n))) {
  const name = f.slice(2, -4);
  if (skip.includes(name.replace(/-(light|dark)$/, ''))) continue;
  const img = sharp(path.join(raw, f)), { width, height } = await img.metadata();
  if (width !== 1684 || height !== 1055) console.warn(name, `${width}x${height}`);
  // one pixel of the left, right and lower side is the dark edge of the real window
  const cut = img.extract({ left: 1, top: 0, width: 1682, height: 1054 });
  const full = await cut.clone().webp({ quality: 82, effort: 6, smartSubsample: true }).toFile(path.join(out, `${name}.webp`));
  const small = await cut.clone().resize(1000).webp({ quality: 84, effort: 6, smartSubsample: true }).toFile(path.join(out, `${name}-1000.webp`));
  sum += full.size + small.size;
  // the window lying flat on the cover: a large picture that small shimmers
  if (/^tablo-/.test(name)) sum += (await cut.clone().resize(480).webp({ quality: 84, effort: 6, smartSubsample: true }).toFile(path.join(out, `${name}-480.webp`))).size;
}
console.log(Math.round(sum / 1024), 'KB');
