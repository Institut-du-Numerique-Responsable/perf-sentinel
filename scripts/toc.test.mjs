// The contents column (assets/toc.js) on every page that uses it: scrolling with the wheel
// marks each entry in turn, and a click marks the entry clicked. A tall window is the case
// that breaks it: the page ends before its last headings reach the top.
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { startServer } from './static-server.mjs';
import { chromium, open } from './page-test-helpers.mjs';

let server;
let browser;
before(async () => {
  server = await startServer();
  browser = await chromium.launch(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {});
});
after(async () => {
  await browser?.close();
  server?.close();
});

const current = (page) => page.evaluate(() => document.querySelector('#toc [aria-current]')?.getAttribute('href') ?? null);

for (const path of ['/sources', '/fr/performance', '/fr/comparison']) {
  for (const height of path === '/sources' ? [1800] : [700, 1300, 1800]) {
    test(`${path} at ${height} px: every contents entry gets its turn`, { concurrency: false }, async () => {
      const { page, close } = await open(browser, server.url + path, { viewport: { width: 1500, height } });
      try {
        await page.emulateMedia({ reducedMotion: 'reduce' });
        await page.waitForFunction(() => document.documentElement.dataset.spReady === '1');
        const entries = await page.$$eval('#toc nav a', (l) => l.map((a) => a.getAttribute('href')));
        // The wheel event ends a click's hold; the scroll itself is stepped in the page, one frame a step.
        await page.mouse.move(900, 400);
        await page.mouse.wheel(0, 1);
        const seen = await page.evaluate(async () => {
          const out = [];
          const frame = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
          for (let y = 0; ; y += 60) {
            scrollTo(0, y);
            await frame();
            const c = document.querySelector('#toc [aria-current]')?.getAttribute('href');
            if (c && out[out.length - 1] !== c) out.push(c);
            if (innerHeight + scrollY >= document.documentElement.scrollHeight - 1) return out;
          }
        });
        assert.deepEqual(seen, entries);
        for (const href of [entries[0], entries[entries.length - 2], entries[entries.length - 1]]) {
          await page.click(`#toc nav a[href="${href}"]`);
          await page.waitForTimeout(80);
          assert.equal(await current(page), href);
        }
      } finally { await close(); }
    });
  }
}
