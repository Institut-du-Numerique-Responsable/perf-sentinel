// Page tests for /sources and /fr/sources: the committed pages on a local static server
// and Playwright (page-test-helpers.mjs), every third-party request aborted and recorded.
// CHROME_PATH runs them on another Chromium build than the one Playwright pins, for
// example a newer headless shell or the system Chrome.
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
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

const open = (path, options) => openPage(browser, server.url + path, options);
const count = (page) => page.locator('#sp-count').textContent();
const shown = (page) => page.locator('details.e:visible').count();

test('/sources#jay-et-al-2023 opens and scrolls to the entry', async () => {
  const { page, external, close } = await open('/sources#jay-et-al-2023');
  try {
    const entry = page.locator('details#jay-et-al-2023');
    assert.equal(await entry.getAttribute('open'), '');
    await page.waitForFunction(() => {
      const r = document.getElementById('jay-et-al-2023').getBoundingClientRect();
      return r.top >= 0 && r.top < innerHeight / 2;
    });
    assert.equal(await page.locator('details.e[open]').count(), 1, 'the others are folded');
    assert.deepEqual(external, []);
  } finally { await close(); }
});

test('a figure link selects its panel, and the list drives it', async () => {
  const { page, close } = await open('/sources#figure-k_e_rapl');
  try {
    assert.equal(await page.locator('.panel:visible').count(), 1);
    assert.ok(await page.locator('#figure-k_e_rapl').isVisible());
    await page.locator('.fl button[data-p="figure-generic_pue"]').click();
    assert.ok(await page.locator('#figure-generic_pue').isVisible());
    assert.ok(!(await page.locator('#figure-k_e_rapl').isVisible()));
    assert.equal(await page.locator('.fl button[data-p="figure-generic_pue"]').getAttribute('aria-selected'), 'true');
    assert.match(page.url(), /#figure-generic_pue$/);
    // Arrow keys move along the list.
    await page.keyboard.press('ArrowDown');
    assert.equal(await page.locator('.fl button[aria-selected="true"]').count(), 1);
    assert.ok(!(await page.locator('#figure-generic_pue').isVisible()));
  } finally { await close(); }
});

test('an alias of a multi-ident figure selects its panel', async () => {
  const { page, close } = await open('/sources#figure-sql_delete_coeff');
  try {
    const panel = page.locator('#figure-sql_select_coeff-sql_insert_coeff-sql_update_coeff-sql_delete_coeff-sql_other_coeff');
    assert.ok(await panel.isVisible());
    assert.equal(await page.locator('.panel:visible').count(), 1);
    assert.equal(await page.locator('.fl button[aria-selected="true"]').getAttribute('data-p'), await panel.getAttribute('id'));
  } finally { await close(); }
});

test('an id an entry had before "_" stayed in ids opens that entry', async () => {
  for (const [path, entry] of [['/sources#specpowerssj2008-results', 'specpower_ssj2008-results'], ['/fr/sources#specpowerssj2008-results', 'specpower_ssj2008-results']]) {
    const { page, close } = await open(path);
    try {
      assert.equal(await page.locator(`details#${entry}`).getAttribute('open'), '', path);
      await page.waitForFunction((id) => {
        const r = document.getElementById(id).getBoundingClientRect();
        return r.top >= 0 && r.top < innerHeight / 2;
      }, entry);
      assert.equal(await page.locator('details.e[open]').count(), 1, `${path}: the others are folded`);
    } finally { await close(); }
  }
});

test('a malformed hash (#%) neither throws nor stops the page', async () => {
  const { page, close } = await open('/sources');
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  try {
    await page.goto(server.url + '/sources#%');
    await page.reload(); // the hash is read at load too
    await page.waitForFunction(() => document.documentElement.dataset.spReady === '1');
    await page.evaluate(() => { location.hash = '#jay-et-al-2023'; });
    await page.evaluate(() => { location.hash = '#%'; });
    await page.locator('a[href="#jay-et-al-2023"]').first().evaluate((a) => a.click());
    assert.deepEqual(errors, []);
  } finally { await close(); }
});

test('standalone links in the panels and the domain bars are 40 px targets', async () => {
  const { page, close } = await open('/sources#figure-k_e_rapl');
  try {
    await page.evaluate(() => { document.querySelector('.dv').open = true; });
    // A domain name grows its target through an absolute ::after, the line box left alone.
    const heights = await page.evaluate(() => [...document.querySelectorAll('.panel.on .who b a, .dn > a')].map((a) => {
      const after = getComputedStyle(a, '::after');
      const grow = after.position === 'absolute' ? -parseFloat(after.top) - parseFloat(after.bottom) : 0;
      return a.getBoundingClientRect().height + grow;
    }));
    assert.ok(heights.length > 5);
    for (const h of heights) assert.ok(h >= 40, `${h}`);
  } finally { await close(); }
});

test('a search for « doi » narrows the count, a nonsense one shows the empty state', async () => {
  const { page, close } = await open('/sources');
  try {
    const total = await page.locator('details.e').count();
    assert.equal(await count(page), `${total} of ${total} sources shown`);
    await page.fill('#sp-q', 'doi');
    await page.waitForFunction((n) => document.querySelectorAll('details.e:not([hidden])').length < n, total);
    const n = await shown(page);
    assert.ok(n > 0 && n < total, `${n}`);
    assert.equal(await count(page), `${n} of ${total} sources shown`);
    await page.fill('#sp-q', 'zzqx-nothing');
    await page.waitForFunction(() => !document.getElementById('sp-none').hidden);
    assert.equal(await count(page), `0 of ${total} sources shown`);
    await page.click('#sp-clear');
    assert.equal(await page.inputValue('#sp-q'), '');
    assert.equal(await shown(page), total);
    assert.ok(await page.locator('#sp-none').isHidden());
  } finally { await close(); }
});

test('a figure reached by its link shows its button in the list', async () => {
  const { page, close } = await open('/fr/sources#figure-generic_pue');
  try {
    const inside = await page.evaluate(() => {
      const l = document.querySelector('.fl').getBoundingClientRect();
      const b = document.querySelector('.fl button[aria-selected="true"]').getBoundingClientRect();
      return b.top >= l.top && b.bottom <= l.bottom;
    });
    assert.ok(inside);
  } finally { await close(); }
});

test('the French count is singular for 0 and 1 source', async () => {
  const { page, close } = await open('/fr/sources');
  try {
    const total = await page.locator('details.e').count();
    await page.fill('#sp-q', 'zzqx-nothing');
    await page.waitForFunction(() => !document.getElementById('sp-none').hidden);
    assert.equal(await count(page), `0 source sur ${total} affichée`);
    await page.fill('#sp-q', '10.1109/CCGrid57682');
    await page.waitForFunction(() => document.querySelectorAll('details.e:not([hidden])').length === 1);
    assert.equal(await count(page), `1 source sur ${total} affichée`);
  } finally { await close(); }
});

test('the filters work from the keyboard', async () => {
  const { page, close } = await open('/fr/sources');
  try {
    const total = await page.locator('details.e').count();
    const chip = page.locator('.chip[data-f="g"][data-v="preprint"]');
    await chip.focus();
    await page.keyboard.press('Enter');
    assert.equal(await chip.getAttribute('aria-pressed'), 'true');
    const n = await shown(page);
    assert.ok(n > 0 && n < total);
    assert.equal(await count(page), `${n} sources sur ${total} affichées`);
    await page.keyboard.press('Space');
    assert.equal(await chip.getAttribute('aria-pressed'), 'false');
    assert.equal(await shown(page), total);
    // « / » goes to the search field.
    await page.locator('h1').click();
    await page.keyboard.press('/');
    assert.equal(await page.evaluate(() => document.activeElement.id), 'sp-q');
  } finally { await close(); }
});

test('the dark theme recolours the page and the status bar', async () => {
  const colours = async (theme) => {
    const { page, close } = await open('/sources', { theme });
    try {
      return await page.evaluate(() => ({
        theme: document.querySelector('[data-ps-root]').dataset.theme,
        bg: getComputedStyle(document.querySelector('[data-ps-root] > div')).backgroundColor,
        seg: getComputedStyle(document.querySelector('.mix .seg.g-peer')).backgroundColor,
      }));
    } finally { await close(); }
  };
  const [light, dark] = [await colours('light'), await colours('dark')];
  assert.equal(light.theme, 'light');
  assert.equal(dark.theme, 'dark');
  assert.notEqual(light.bg, dark.bg);
  assert.notEqual(light.seg, dark.seg);
});

test('at 390 px, no horizontal scroll and the figure picker is a select', async () => {
  for (const path of ['/sources', '/fr/sources', '/sources#perdigão-batista-et-al-2026']) {
    const { page, close } = await open(path, { viewport: { width: 390, height: 844 } });
    try {
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390, path);
      assert.ok(await page.locator('#sp-pick').isVisible());
      assert.ok(await page.locator('.fl').isHidden());
      await page.selectOption('#sp-pick', 'figure-k_embodied');
      assert.ok(await page.locator('#figure-k_embodied').isVisible());
    } finally { await close(); }
  }
});

test('without JavaScript every entry and every panel is there, open', async () => {
  const { page, close } = await open('/sources', { javaScriptEnabled: false });
  try {
    const { entries, open: opened, panels, visible } = await page.evaluate(() => ({
      entries: document.querySelectorAll('details.e').length,
      open: document.querySelectorAll('details.e[open]').length,
      panels: document.querySelectorAll('.panel').length,
      visible: [...document.querySelectorAll('.panel')].filter((p) => p.offsetHeight > 0).length,
    }));
    assert.ok(entries >= 60);
    assert.equal(opened, entries);
    assert.equal(visible, panels);
    assert.ok(await page.locator('.tools').isHidden(), 'no tool that cannot work');
    assert.ok(await page.locator('.fl').isHidden(), 'no figure list that cannot select');
    assert.ok(await page.locator('#sp-pick').isHidden());
  } finally { await close(); }
});
