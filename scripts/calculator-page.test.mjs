// The calculator page: the calculations match the engine and the examples of its docs, and both
// languages read a number their own way, warn where they must and send nothing.
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import * as c from '../assets/calculator/calc.js';
import { startServer } from './static-server.mjs';
import { chromium, open as openPage } from './page-test-helpers.mjs';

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
const near = (a, b) => assert.ok(Math.abs(a - b) < 1e-12, `${a}, expected ${b}`);

test('the embodied value matches the examples of CONFIGURATION.md', () => {
  near(c.configValue(c.embodied({ servers: 4, kg: 1000, years: 4, requestsPerYear: 50 * c.PER_YEAR.s })), 0.00063);
  for (const [perDay, value] of [[5e6, 0.00014], [7e5, 0.00102], [2e5, 0.0036]]) {
    near(c.configValue(c.embodied({ servers: 100 / 96, kg: 1000, years: 4, requestsPerYear: perDay * c.PER_YEAR.d })), value);
  }
});

test('the default bounds are those of the engine, and no other value rounds onto the default', () => {
  assert.equal(c.K_DEFAULT.toFixed(1), '35.7');
  for (const g of [0.00102, 0.000996, 0.00100001]) assert.notEqual(c.configValue(g), c.DEFAULT_G);
  assert.equal(c.configValue(0.001), c.DEFAULT_G);
});

test('the daily rollups last as long as the engine keeps them', () => {
  assert.deepEqual(c.rollups({ from: '2026-01-01', publish: '2027-01-31' }), { needed: 365, retention: 400, keptUntil: '2027-03-07' });
  assert.equal(c.rollups({ from: '2026-01-01', publish: '2027-04-30' }).retention, 454);
  assert.equal(c.rollups({ from: '2028-02-10', publish: '2028-03-01' }).needed, 1, 'leap year');
});

test('the window archive matches the 6 to 16 hours of REPORTING.md', () => {
  const at = (lineKib) => c.windows({ from: '2026-10-01', publish: '2026-10-02', lineKib, ttlMs: 30000 });
  assert.equal(Math.round(at(900).defaultHours), 6);
  assert.ok(at(350).defaultHours > 14 && at(350).defaultHours < 16.5);
  assert.deepEqual([at(100).count, at(100).maxFiles], [5760, 6]);
});

test('each language reads its own numbers, and refuses what it could misread', () => {
  const cases = [['fr', '0,5', 0.5], ['fr', '700 000', 700000], ['fr', '700\u202f000', 700000], ['en', '700,000', 700000], ['en', '1,234.5', 1234.5], ['en', '0.5', 0.5], ['en', '1.5e9', 1.5e9], ['fr', '', null], ['en', ' ', null]];
  for (const [lang, text, value] of cases) assert.equal(c.parseNumber(text, lang), value, `${lang} "${text}"`);
  for (const [lang, text] of [['en', '0,5'], ['en', '12,34'], ['fr', '1,2,3'], ['fr', '0'], ['en', '-4'], ['en', 'abc'], ['fr', '1e999']]) assert.ok(Number.isNaN(c.parseNumber(text, lang)), `${lang} "${text}"`);
});

const LANGS = {
  en: { path: '/calculator', half: '0.5', missing: 'Still needed: the number of servers and the average traffic.', value: '0.00063', cloud: '0.00102', tag: '(assumption)', gap: '18 days are missing' },
  fr: { path: '/fr/calculator', half: '0,5', missing: 'Il manque le nombre de serveurs et le trafic moyen.', value: '0,00063', cloud: '0,00102', tag: '(hypothèse)', gap: 'Il manque 18 jours' },
};
for (const [lang, t] of Object.entries(LANGS)) {
  const open = (options = {}) => openPage(browser, server.url + t.path, { init: [[(l) => localStorage.setItem('ps-lang', l), lang]], ...options });

  test(`${lang}: from an empty form to a value to paste`, async () => {
    const { page, external, close } = await open();
    try {
      await page.waitForFunction(() => document.querySelector('#vc').textContent);
      assert.equal((await page.textContent('#vc')).replaceAll('\u00a0', ' '), t.missing);
      assert.ok(await page.locator('#tc').isHidden());
      assert.ok(await page.locator('#ax .own').count() === 0);
      await page.fill('#servers', 'abc');
      assert.ok(await page.locator('#servers-e').isVisible());
      assert.equal(await page.getAttribute('#servers', 'aria-invalid'), 'true');
      await page.click('#ex');
      assert.ok(await page.locator('#servers-e').isHidden());
      assert.equal(await page.textContent('#vc b'), t.value);
      assert.equal(await page.textContent('#toml1'), '[green]\nembodied_carbon_per_request_gco2 = 0.00063');
      assert.equal((await page.textContent('#rec')).split(t.tag).length, 3, 'two assumptions in the record');
      await page.fill('#kg', '1300');
      await page.check('#years-ok');
      assert.equal((await page.textContent('#rec')).split(t.tag).length, 1, 'none once checked or typed over');
      assert.equal(await page.locator('#nc .ok').count(), 1);
      await page.fill('#servers', t.half);
      assert.equal(await page.getAttribute('#servers', 'aria-invalid'), 'false');
      assert.deepEqual(external, []);
    } finally { await close(); }
  });

  test(`${lang}: the cloud example`, async () => {
    const { page, close } = await open();
    try {
      await page.check('[name=mode][value=cloud]', { force: true });
      await page.click('#ex');
      assert.equal(await page.textContent('#vc b'), t.cloud);
      assert.ok(await page.locator('#servers').isHidden());
    } finally { await close(); }
  });

  test(`${lang}: the archive verdicts`, async () => {
    const { page, close } = await open();
    try {
      const verdicts = () => page.locator('#na li').evaluateAll((l) => l.map((e) => e.className));
      for (const [id, v] of [['from', '2026-10-01'], ['to', '2026-12-31'], ['pub', '2027-01-31']]) await page.fill(`#${id}`, v);
      assert.deepEqual(await verdicts(), ['mid', 'ok'], 'unknown first day');
      await page.fill('#old', '2026-10-01');
      assert.deepEqual(await verdicts(), ['ok', 'ok']);
      assert.doesNotMatch(await page.textContent('#toml2'), /retention/);
      await page.fill('#old', '2026-10-19');
      assert.ok((await page.textContent('#na')).replaceAll('\u00a0', ' ').includes(t.gap));
      assert.equal(await page.textContent('#na code'), '--period-type custom --from 2026-10-19');
      await page.fill('#old', '2027-01-02');
      assert.deepEqual(await verdicts(), ['no', 'ok'], 'after the period');
      await page.fill('#pub', '2028-06-30');
      assert.match(await page.textContent('#toml2'), /rollup_retention_days = 608/);
      await page.check('#win');
      await page.fill('#line', '500');
      assert.match(await page.textContent('#toml2'), /max_files = \d+/);
      await page.fill('#pub', '2026-12-31');
      assert.deepEqual(await verdicts(), ['no']);
      assert.ok(await page.locator('#ta').isHidden(), 'no setting for an impossible period');
    } finally { await close(); }
  });

  test(`${lang}: every control has a name and the keyboard reaches the choice of mode`, async () => {
    const { page, close } = await open();
    try {
      const unnamed = await page.locator('main :is(input,select,button)').evaluateAll((l) => l.filter((e) => !(e.labels?.length || e.getAttribute('aria-label') || e.textContent.trim())).map((e) => e.id));
      assert.deepEqual(unnamed, []);
      await page.focus('[name=mode][value=own]');
      await page.keyboard.press('ArrowRight');
      assert.ok(await page.locator('#vcpu').isVisible());
    } finally { await close(); }
  });

  test(`${lang}: without JavaScript the page points to the formula`, async () => {
    const { page, close } = await open({ javaScriptEnabled: false });
    try {
      assert.ok(await page.locator('#fc').isHidden());
      assert.match(await page.locator('#embodied').innerText(), /JavaScript/);
    } finally { await close(); }
  });
}

test('the guide leads to the calculator, in its language', async () => {
  for (const [fr, lang] of [['', 'en'], ['/fr', 'fr']]) {
    const { page, close } = await openPage(browser, `${server.url}${fr}/guide`, { init: [[(l) => localStorage.setItem('ps-lang', l), lang]] });
    try {
      await page.waitForFunction(() => !document.querySelector('x-dc'));
      const hrefs = await page.locator('#dc-root #metrics a').evaluateAll((l) => l.map((a) => a.getAttribute('href')));
      assert.ok(hrefs.includes(`${fr}/calculator`), String(hrefs));
    } finally { await close(); }
  }
});
