// Pictures of a built page at chosen places, for looking while working: node scripts/look.mjs <url> <out folder> <WxH> <name=y|name=#selector@offset> ...
import { chromium } from 'playwright';
const [url, out, size, ...places] = process.argv.slice(2);
const [width, height] = size.split('x').map(Number);
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1, isMobile: width < 700, hasTouch: width < 700 });
page.on('console', (m) => { if (m.type() === 'error' || m.type() === 'warning') console.log(m.type(), m.text()); });
page.on('pageerror', (e) => console.log('pageerror', e.message));
await page.goto(url, { waitUntil: 'load' });
await page.waitForTimeout(2300);
for (const place of places) {
  const [name, at] = place.split('=');
  const y = await page.evaluate((at) => {
    const [sel, off = '0'] = at.split('@');
    const base = /^\d/.test(sel) ? +sel : document.querySelector(sel).getBoundingClientRect().top + scrollY;
    return Math.round(base + parseFloat(off) * innerHeight);
  }, at);
  const from = await page.evaluate(() => scrollY);
  for (let i = 1; i <= 24; i++) { await page.evaluate((v) => scrollTo(0, v), from + ((y - from) * i) / 24); await page.waitForTimeout(16); }
  await page.waitForTimeout(name.startsWith('mid') ? 60 : 1800);
  await page.screenshot({ path: `${out}/${name}.png` });
}
console.log('height', await page.evaluate(() => document.documentElement.scrollHeight), 'overflow', await page.evaluate(() => document.documentElement.scrollWidth - innerWidth));
await browser.close();
