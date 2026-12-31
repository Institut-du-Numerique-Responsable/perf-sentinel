// Page tests for /sources and /fr/sources: the committed pages on a local static server
// and Playwright (page-test-helpers.mjs), every third-party request aborted and recorded.
// CHROME_PATH runs them on another Chromium build than the one Playwright pins, for
// example a newer headless shell or the system Chrome.
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { sourcesPage } from './build-sources.mjs';
import { parseRegistries } from './sources-model.mjs';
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
// The fixtures' page: the committed one only shows the fields the published registry has.
const fixture = (name) => readFileSync(new URL(`./fixtures/sources/${name}`, import.meta.url), 'utf8');
const fixturePage = (lang = 'en', edit = (text) => text) => sourcesPage(parseRegistries(edit(fixture('SOURCES.md')), edit(fixture('SOURCES-FR.md'))), lang);
// The passage forms table of the registry, whose first column holds sentences: the fixtures predate it.
const PASSAGE_FORMS = {
  'An entry follows': '| Source of the claim | Form, with an example |\n|---|---|\n| claim of absence, or about the whole document, at the full text level only | (whole text) |\n| result computed by us | (computed by `scripts/x.py` from columns `X` and `Y`) |',
  'Une entrée suit': "| Origine de l'affirmation | Forme, avec un exemple |\n|---|---|\n| affirmation d'absence ou sur tout le document, au seul niveau « texte intégral » | (texte entier) |\n| résultat calculé par nous | (calculé par `scripts/x.py` à partir des colonnes `X` et `Y`) |",
};
const withPassageForms = (text) => Object.entries(PASSAGE_FORMS).reduce((out, [next, table]) => out.replace(`\n${next}`, `\n${table}\n\n${next}`), text);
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

test('the constant chips of a figures row flow inline, keep 40 px targets and stay in their cell', async () => {
  for (const width of [1440, 1280, 390]) {
    const { page, close } = await open('/sources', { viewport: { width, height: 900 } });
    try {
      const r = await page.evaluate(() => {
        const rows = [...document.querySelectorAll('#figures table.ft tbody tr')].map((tr) => [...tr.querySelectorAll('.idc')]).filter((chips) => chips.length >= 5);
        const wrap = document.querySelector('#figures .tw');
        return {
          rows: rows.map((chips) => ({
            lines: new Set(chips.map((a) => Math.round(a.getBoundingClientRect().top))).size,
            out: chips.filter((a) => { const b = a.getBoundingClientRect(); const c = a.closest('td').getBoundingClientRect(); return b.left < c.left - 0.5 || b.right > c.right + 0.5; }).length,
            targets: chips.map((a) => { const after = getComputedStyle(a, '::after'); return a.getBoundingClientRect().height - parseFloat(after.top) - parseFloat(after.bottom); }),
            gap: getComputedStyle(chips[0].parentElement).gap,
          })),
          fits: wrap.scrollWidth <= wrap.clientWidth && document.documentElement.scrollWidth <= innerWidth,
        };
      });
      assert.equal(r.rows.length, 4, `${width}: HTTP, IIS, SQL and the Hub incident rules`);
      assert.ok(r.fits, `${width}: the table fits its wrapper and the screen`);
      for (const row of r.rows) {
        assert.equal(row.gap, '4px 6px');
        assert.equal(row.out, 0, `${width}: a chip leaves its cell`);
        for (const h of row.targets) assert.ok(h >= 40, `${width}: ${h}`);
      }
      // Pairs of long names do not always fit side by side (the Hub row at 1280 px), but most rows share lines.
      assert.ok(r.rows.filter((row) => row.lines < row.targets.length).length >= 3, `${width}: ${r.rows.map((row) => `${row.lines}/${row.targets.length}`)}`);
    } finally { await close(); }
  }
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
  // What was read shows on the folded row, a long column name included, and leaves it once open.
  const { page, close } = await open('/sources', { viewport: { width: 390, height: 844 }, html: fixturePage() });
  try {
    await page.waitForFunction(() => document.documentElement.dataset.spReady === '1');
    const mention = page.locator('#ember-2025 > summary .lu');
    assert.ok(await mention.isVisible());
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    await page.locator('#ember-2025 > summary > b').click();
    assert.ok(await mention.isHidden(), 'the open entry has the field instead');
  } finally { await close(); }
});

test('no table of how to read an entry is cut in its wrapper at 390 px', async () => {
  for (const [path, lang] of [['/sources', 'en'], ['/fr/sources', 'fr']]) {
    for (const html of [undefined, fixturePage(lang, withPassageForms)]) {
      const { page, close } = await open(path, { viewport: { width: 390, height: 844 }, html });
      try {
        const cut = await page.evaluate(() => [...document.querySelectorAll('#propose .tw')].map((w) => w.scrollWidth - w.clientWidth));
        assert.equal(cut.length, 3, `${path}: every table is there`);
        assert.deepEqual(cut.filter((px) => px > 0), [], `${path}: ${cut}`);
      } finally { await close(); }
    }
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

// Scrolls the element's top to y px under the viewport top, without smooth scrolling.
const scrollTop = (page, sel, y = 100) => page.evaluate(([s, off]) => {
  scrollTo({ top: document.querySelector(s).getBoundingClientRect().top + scrollY - off, behavior: 'instant' });
}, [sel, y]);
const current = (page) => page.locator('.toc a[aria-current="location"]').evaluateAll((as) => as.map((a) => a.getAttribute('href')));

test('the contents column marks the section in view, and its links reach their sections', async () => {
  const { page, close } = await open('/sources', { viewport: { width: 1440, height: 900 } });
  try {
    assert.ok(await page.locator('.toc nav').isVisible());
    assert.ok(await page.locator('.toc > summary').isHidden(), 'nothing to fold on a wide screen');
    const hrefs = await page.locator('.toc a').evaluateAll((as) => as.map((a) => a.getAttribute('href')));
    for (const h of hrefs) assert.equal(await page.locator(h).count(), 1, h);
    await scrollTop(page, '#corrections');
    await page.waitForFunction(() => document.querySelector('.toc a[aria-current]')?.getAttribute('href') === '#corrections');
    // A domain is the deeper match: it is current, "All sources" holds it.
    await scrollTop(page, '#all-sources .dom:nth-of-type(2)');
    await page.waitForFunction(() => document.querySelector('.toc ol ol a[aria-current]'));
    assert.equal((await current(page)).length, 1);
    assert.ok(await page.locator('.toc li.in > a[href="#all-sources"]').count());
    await page.locator('.toc a[href="#propose"]').click();
    await page.waitForFunction(() => document.querySelector('.toc a[aria-current]')?.getAttribute('href') === '#propose');
    assert.match(page.url(), /#propose$/);
    // The column stays clear of the header and of the figure list.
    const [toc, header] = await page.evaluate(() => [document.querySelector('.toc').getBoundingClientRect().top, document.querySelector('header').getBoundingClientRect().bottom]);
    assert.ok(toc >= header - 1, `${toc} under ${header}`);
    await scrollTop(page, '#by-figure .split');
    const [tocRight, listLeft] = await page.evaluate(() => [document.querySelector('.toc').getBoundingClientRect().right, document.querySelector('.fl').getBoundingClientRect().left]);
    assert.ok(tocRight < listLeft, `${tocRight} < ${listLeft}`);
  } finally { await close(); }
});

test('at 390 px the contents fold under the intro and a back-to-top link appears past them', async () => {
  const { page, close } = await open('/fr/sources', { viewport: { width: 390, height: 844 } });
  try {
    const toc = page.locator('#toc');
    assert.equal(await toc.getAttribute('open'), null, 'folded');
    assert.equal(await page.locator('#toc > summary').textContent(), 'Sur cette page');
    await page.locator('#toc > summary').click();
    assert.ok(await page.locator('.toc a[href="#figures"]').isVisible());
    const up = page.locator('.totop');
    assert.ok(!(await up.isVisible()));
    await scrollTop(page, '#corrections');
    await page.waitForFunction(() => getComputedStyle(document.querySelector('.totop')).visibility === 'visible');
    assert.equal(await up.getAttribute('href'), '#sources-scientifiques');
    assert.equal(await up.locator('.sr').textContent(), 'Retour en haut');
  } finally { await close(); }
});

test('without JavaScript the contents are a plain list of links, wide or narrow', async () => {
  for (const viewport of [{ width: 1440, height: 900 }, { width: 390, height: 844 }]) {
    const { page, close } = await open('/sources', { javaScriptEnabled: false, viewport });
    try {
      assert.ok(await page.locator('.toc a[href="#overview"]').isVisible(), `${viewport.width}`);
      assert.ok(await page.locator('.toc a[href="#propose"]').isVisible(), `${viewport.width}`);
      assert.ok(await page.locator('.totop').isHidden());
      assert.ok(await page.locator('#tpl-copy').isHidden(), 'no copy button that cannot copy');
    } finally { await close(); }
  }
});

test('the copy button copies the template and says so', async () => {
  const stub = () => { window.copied = []; Object.defineProperty(navigator, 'clipboard', { value: { writeText: async (t) => { window.copied.push(t); } } }); };
  const { page, close } = await open('/sources', { init: [stub] });
  try {
    const btn = page.locator('#tpl-copy');
    assert.ok(await page.getByRole('button', { name: 'Copy', exact: true }).isVisible(), 'named by its label');
    assert.equal(await btn.getAttribute('aria-describedby'), 'tpl-cap');
    await btn.click();
    await page.waitForFunction(() => document.getElementById('tpl-msg').textContent !== '');
    assert.equal(await page.locator('#tpl-msg').textContent(), 'Template copied to the clipboard.');
    assert.equal(await page.locator('#tpl-copy span').textContent(), 'Copied');
    assert.match((await page.evaluate(() => window.copied))[0], /^### Khan et al\. 2018\n\n- \*\*Citation:\*\*/);
  } finally { await close(); }
});

test('a double click on a toggle selects none of its label', async () => {
  const { page, close } = await open('/fr/sources');
  try {
    for (const sel of ['details.tv > summary', 'details.dv > summary', 'details.e > summary']) {
      await page.locator(sel).first().dblclick();
      assert.equal(await page.evaluate(() => getSelection().toString()), '', sel);
    }
    // The text of an entry stays selectable.
    assert.equal(await page.locator('details.e dd').first().evaluate((d) => getComputedStyle(d).userSelect), 'auto');
  } finally { await close(); }
});

test('no source title is cut in the list', async () => {
  for (const width of [1440, 390]) {
    const { page, close } = await openPage(browser, server.url + '/sources', { viewport: { width, height: 900 } });
    try {
      const cut = await page.$$eval('details.e > summary .tt', (es) => es.filter((e) => e.scrollWidth > e.clientWidth + 1 || getComputedStyle(e).textOverflow === 'ellipsis').map((e) => e.textContent));
      assert.deepEqual(cut, [], `${width}px`);
    } finally { await close(); }
  }
});
