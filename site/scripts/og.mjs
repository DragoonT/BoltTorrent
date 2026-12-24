// The picture a link to the site shows (public/og.png, 1200x630): the name, what the program is, and its window, made of the first page itself.
//   node scripts/og.mjs http://127.0.0.1:4321/
import { chromium } from 'playwright';
import sharp from 'sharp';
const browser = await chromium.launch(), page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 2, reducedMotion: 'reduce' });
await page.goto(process.argv[2] ?? 'http://127.0.0.1:4321/', { waitUntil: 'networkidle' });
await page.addStyleTag({ content: `
  html { font-size: 16px !important; overflow: hidden !important; background: #e4f21a !important; }
  .head, .foot, .skip, main > :not(.hero), .hero .lead, .get, .stage-note { display: none !important; }
  .hero-say { position: absolute; left: 56px; top: 56px; width: 520px; height: 514px; padding: 0 !important; align-items: flex-start !important; justify-content: space-between; text-align: left !important; }
  .hero-say svg { width: 236px; fill: #131215; } .hero h1 { font-size: 67px !important; line-height: .98 !important; } .hero h1 .hl { color: #e4f21a !important; } .hero h1 .hl::before { background: #131215 !important; }
  .stage { position: absolute; left: 588px; top: 64px; width: 1010px; margin: 0 !important; padding: 0 !important; } .stage .win { border-radius: 16px !important; box-shadow: 0 20px 48px #13121559 !important; }` });
await page.evaluate(() => {
  document.querySelector('.hero-say').prepend(document.querySelector('.head-logo svg').cloneNode(true)); document.querySelector('#fast').classList.add('lit');
  const h1 = document.querySelector('h1'); h1.querySelector('br').replaceWith(' '); h1.lastChild.textContent = 'for Windows, Mac and\u00a0Linux';
});
await page.waitForTimeout(1200);
await sharp(await page.screenshot()).resize(1200, 630, { kernel: 'lanczos3' }).png({ palette: true, quality: 95 }).toFile('public/og.png');
await browser.close();
