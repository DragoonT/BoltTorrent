// Cuts the window's pictures for the site. Run once after new shots:
//   node scripts/media.mjs <folder with the raw PNGs>
// The raw pictures come from the app itself, off screen, in demo mode (tools/gpui-shots.ps1 of this repository):
//   1360x850, text 110 %: tablo-dark, tablo-light, classic-dark, classic-light (scenario=plain&pick=arch)
//   1200x800: files, search, stats, fixes (text 110 %), access (text 125 %)
import sharp from 'sharp';
import path from 'node:path';

const raw = process.argv[2];
if (!raw) { console.error('usage: node scripts/media.mjs <raw folder>'); process.exit(1); }
const out = path.resolve('public/media');
const webp = { quality: 84, effort: 6, smartSubsample: true };

for (const n of ['tablo-dark', 'tablo-light', 'classic-dark', 'classic-light']) {
  const img = sharp(path.join(raw, `${n}.png`));
  const { width, height } = await img.metadata();
  console.log(n, width, height);
  await img.clone().webp(webp).toFile(path.join(out, `${n}.webp`));
  await img.clone().resize({ width: 960 }).webp(webp).toFile(path.join(out, `${n}-960.webp`));
}

// The parts of the daily list, all 6:5. [file, left, top, width]
const crops = {
  watch: ['files.png', 748, 78, 736],
  list: ['classic-dark.png', 0, 0, 1080],
  tools: ['access.png', 306, 40, 1130],
  remote: ['../../remote.png', 48, 46, 744],
  find: ['search.png', 62, 104, 1050],
  fixes: ['fixes.png', 160, 40, 1020],
  stats: ['stats.png', 0, 60, 1110],
};
for (const [name, [file, left, top, width]] of Object.entries(crops)) {
  await sharp(path.join(raw, file)).extract({ left, top, width, height: Math.round(width / 1.2) })
    .resize({ width: 960, withoutEnlargement: true }).webp(webp).toFile(path.join(out, `${name}.webp`));
}
