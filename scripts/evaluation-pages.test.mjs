// The comparison and performance pages: both languages say the same thing in the same order,
// the committed files match their build, and the pages hold without JavaScript, on a phone
// and from a deep link.
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { startServer } from './static-server.mjs';
import { chromium, open as openPage } from './page-test-helpers.mjs';
import { SITE } from './evaluation-kit.mjs';
import { comparisonMain } from './build-comparison.mjs';
import { performanceMain } from './build-performance.mjs';
import { calculatorMain } from './build-calculator.mjs';
import { rgesnMain } from './build-rgesn.mjs';
import { standardsMain } from './build-standards.mjs';
import { SOLUTIONS } from './comparison-content.mjs';

const BUILD = { comparison: comparisonMain, performance: performanceMain, calculator: calculatorMain, rgesn: rgesnMain, standards: standardsMain };
const PATHS = Object.keys(BUILD).flatMap((s) => [`/${s}`, `/fr/${s}`]);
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
const open = (path, options) => openPage(browser, server.url + path, options);
const all = (html, re) => [...html.matchAll(re)].map((m) => m[1]);
const words = (html) => html.replace(/<[^>]+>/g, ' ').replace(/[\s\u00a0\u202f]+/g, ' ');

for (const [slug, main] of Object.entries(BUILD)) {
  test(`${slug}: English and French have the same structure`, () => {
    const [en, fr] = [main('en'), main('fr')];
    for (const [what, re] of [['ids', / id="([^"]+)"/g], ['verdicts', /<td class="(full|half|none)"/g], ['tags', /<(li|tr|td|h[1-5]|details|figure)\b/g], ['outgoing links', /href="(https:[^"]+)"/g], ['bars', /width:([\d.]+%)/g]]) {
      assert.deepEqual(all(fr, re), all(en, re), what);
    }
    const inner = (html) => all(html, /href="(\/[^"#]*)/g).map((h) => h.replace(/^\/(docs\/)?fr\//, '/$1').replace('undefined', ''));
    assert.deepEqual(inner(fr), inner(en), 'links within the site');
  });

  test(`${slug}: the committed pages are the ones the script builds`, () => {
    for (const lang of ['en', 'fr']) {
      const file = readFileSync(join(SITE, lang === 'fr' ? 'fr' : '', `${slug}.html`), 'utf8');
      assert.ok(words(file).includes(words(main(lang)).trim()), `${lang}: run node scripts/build-${slug}.mjs`);
    }
  });
}

test('every link within the site leads to a page and an anchor that exist', () => {
  for (const [slug, main] of Object.entries(BUILD)) for (const lang of ['en', 'fr']) {
    const html = main(lang);
    for (const href of all(html, /href="([/#][^"]*)"/g)) {
      const [path, anchor] = href.split('#');
      const file = path ? join(SITE, path.endsWith('/') ? `${path}index.html` : `${path}.html`) : null;
      if (file) assert.ok(existsSync(file), `${slug} ${lang}: ${href}`);
      if (anchor) assert.ok((file ? readFileSync(file, 'utf8') : html).includes(`id="${decodeURIComponent(anchor)}"`), `${slug} ${lang}: no anchor for ${href}`);
    }
  }
});

test('each solution has an entry with both sides', () => {
  assert.equal(SOLUTIONS.length, 14);
  for (const s of SOLUTIONS) assert.ok(s.pros.length && s.cons.length, s.id);
});

test('no page overflows on a phone or logs an error', async () => {
  for (const path of PATHS) for (const theme of ['light', 'dark']) {
    const { page, external, close } = await open(path, { viewport: { width: 390, height: 844 }, theme });
    try {
      const errors = [];
      page.on('pageerror', (e) => errors.push(e.message));
      await page.reload();
      await page.waitForFunction(() => document.documentElement.dataset.spReady === '1');
      await page.evaluate(() => document.querySelectorAll('details').forEach((d) => { d.open = true; }));
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 0, `${path} ${theme}`);
      assert.deepEqual([errors, external], [[], []], path);
    } finally { await close(); }
  }
});

test('without JavaScript the contents and every entry stay readable', async () => {
  const { page, close } = await open('/fr/comparison', { javaScriptEnabled: false });
  try {
    assert.ok(await page.locator('#toc nav').isVisible());
    assert.equal(await page.locator('details.sol > summary:visible').count(), 14);
    await page.locator('#datadog > summary').click();
    assert.ok(await page.locator('#datadog .solb').isVisible());
  } finally { await close(); }
});

test('a link to an entry opens it', async () => {
  const { page, close } = await open('/fr/comparison#datadog');
  try {
    await page.waitForFunction(() => {
      const d = document.getElementById('datadog');
      const top = d.getBoundingClientRect().top;
      return d.open && top >= document.querySelector('header').getBoundingClientRect().bottom && top < innerHeight / 2;
    });
    assert.equal(await page.locator('details.sol[open]').count(), 1);
  } finally { await close(); }
});

test('a reader who chose French lands on the French page, anchor kept', async () => {
  const { page, close } = await open('/comparison#datadog', { init: [() => localStorage.setItem('ps-lang', 'fr')] });
  try {
    await page.waitForURL('**/fr/comparison#datadog');
  } finally { await close(); }
});

test('a heading is never smaller than the points under it', async () => {
  const { page, close } = await open('/fr/comparison#datadog');
  try {
    const size = (sel) => page.locator(sel).first().evaluate((e) => parseFloat(getComputedStyle(e).fontSize));
    assert.ok(await size('#datadog h5') > await size('#datadog li'));
    assert.ok(await size('.fam') > await size('#datadog summary h4'));
    assert.ok(await size('table.mx thead th') >= await size('table.mx td'));
  } finally { await close(); }
});

test('a round button stays round under the pointer', async () => {
  for (const path of ['/fr/references', '/fr/sources']) {
    const { page, close } = await open(path);
    try {
      const button = page.locator('main a.btn').first();
      const radius = () => button.evaluate((e) => getComputedStyle(e).borderRadius);
      const at = await radius();
      await button.hover();
      assert.equal(await radius(), at, path);
    } finally { await close(); }
  }
});

test('the home page and the guide lead to both pages, in their language', async () => {
  for (const fr of ['', '/fr']) {
    for (const [path, sections] of [[`${fr}/`, { '#perf': 'performance', '#comparatif': 'comparison' }], [`${fr}/guide`, { '#perf': 'performance', '#compare': 'comparison' }]]) {
      const { page, close } = await open(path, { init: fr ? [() => localStorage.setItem('ps-lang', 'fr')] : [() => localStorage.setItem('ps-lang', 'en')] });
      try {
        await page.waitForFunction(() => !document.querySelector('x-dc'));
        for (const [id, slug] of Object.entries(sections)) {
          const hrefs = await page.locator(`#dc-root ${id} a`).evaluateAll((l) => l.map((a) => a.getAttribute('href')));
          assert.ok(hrefs.includes(`${fr}/${slug}`), `${path}${id}: ${hrefs}`);
        }
      } finally { await close(); }
    }
  }
});

test('no page of the site still shows the old idle memory', () => {
  for (const file of ['index.html', 'guide.html', 'fr/index.html', 'fr/guide.html']) {
    assert.doesNotMatch(words(readFileSync(join(SITE, file), 'utf8')).replaceAll('\\u00a0', ' '), /\b17 (MB|Mo)\b|\b190 (MB|Mo)\b/, file);
  }
});

test('no text leaves its table cell, at any width', async () => {
  for (const path of ['/comparison', '/fr/comparison']) {
    const { page, close } = await open(path, { init: path.startsWith('/fr') ? [] : [() => localStorage.setItem('ps-lang', 'en')] });
    try {
      for (const width of [1440, 1280, 1000, 700, 390]) {
        await page.setViewportSize({ width, height: 900 });
        const out = await page.locator('table.mx td').evaluateAll((cells) => cells.filter((td) => {
          const range = document.createRange();
          range.selectNodeContents(td);
          return range.getBoundingClientRect().right > td.getBoundingClientRect().right + 0.5;
        }).map((td) => td.textContent));
        assert.deepEqual(out, [], `${path} at ${width} px`);
      }
    } finally { await close(); }
  }
});
