// The /disclosure page: three routes over one report, figures that come from the report, a frame
// that follows its zone at every width, and a page that reads without JavaScript.
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { startServer } from './static-server.mjs';
import { chromium, open as openPage } from './page-test-helpers.mjs';
import { SITE } from './evaluation-kit.mjs';
import { checkReport, disclosureMain, figures, report } from './build-disclosure.mjs';
import { PROFILES, steps } from './disclosure-content.mjs';

const LENGTH = { rse: 10, tech: 19, legal: 11 };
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
const open = async (path, options) => {
  const o = await openPage(browser, server.url + path, options);
  if (options?.javaScriptEnabled !== false) await o.page.waitForFunction(() => document.documentElement.dataset.spReady === '1');
  return o;
};
const all = (html, re) => [...html.matchAll(re)].map((m) => m[1]);
const words = (html) => html.replace(/<[^>]+>/g, ' ').replace(/[\s\u00a0\u202f]+/g, ' ');
const at = (page) => page.evaluate(() => [new URLSearchParams(location.search).get('profile'), location.hash.slice(1)]);

test('both languages have the same structure, and the committed pages are the ones the script builds', () => {
  const [en, fr] = [disclosureMain('en'), disclosureMain('fr')];
  for (const [what, re] of [['ids', / id="([^"]+)"/g], ['zones', /data-zone="([^"]+)"/g], ['steps', /data-step="([^"]+)"/g], ['tags', /<(p|li|tr|td|h[1-5]|article|dl|dt)\b/g], ['bars', /(?:width|left):([\d.]+%)/g]]) assert.deepEqual(all(fr, re), all(en, re), what);
  for (const [lang, html] of [['en', en], ['fr', fr]]) {
    const file = readFileSync(join(SITE, lang === 'fr' ? 'fr' : '', 'disclosure.html'), 'utf8');
    assert.ok(words(file).includes(words(html).trim()), `${lang}: run node scripts/build-disclosure.mjs`);
    for (const href of all(html, /href="(\/[^"]*)"/g)) {
      const [path, anchor] = href.split('#');
      const target = join(SITE, /\.\w+$/.test(path) ? path : `${path}.html`);
      assert.ok(existsSync(target), href);
      if (anchor) assert.ok(readFileSync(target, 'utf8').includes(`id="${decodeURIComponent(anchor)}"`), href);
    }
  }
});

test('each reader has their own route, and every figure of it comes from the report', () => {
  const r = report(), other = structuredClone(r);
  const list = steps((fr) => fr, figures(r, 'fr'));
  for (const p of PROFILES) assert.equal(list.filter((s) => s[p]).length, LENGTH[p], p);
  // Another report changes what the texts say: nothing is typed in.
  const a = other.aggregate;
  a.total_energy_kwh += 1; a.total_carbon_kgco2eq = 2.22; Object.assign(a.database_waste, { energy_kwh: 7.77, modeled_energy_kwh: 7.77, in_totals_energy_kwh: 7.77 });
  const text = disclosureMain('en', other, { content_hash: other.integrity.content_hash, altered_kg: 1.2, altered_hash: other.integrity.content_hash, pages: 12 });
  for (const old of [figures(r, 'en').kg, figures(r, 'en').dbKwh, figures(r, 'en').kwh]) assert.ok(!words(text).includes(` ${old} `), `${old} is typed in the page`);
});

test('the totals the page prints add up', () => {
  const r = report(), a = r.aggregate, b = a.carbon_breakdown, close = (x, y) => assert.ok(Math.abs(x - y) < 1e-3, `${x} vs ${y}`);
  close(r.applications.reduce((s, x) => s + x.energy_kwh, 0) + a.database_waste.in_totals_energy_kwh + a.messaging_waste.in_totals_energy_kwh, a.total_energy_kwh);
  close(b.operational_kgco2eq + b.embodied_kgco2eq + b.database_kgco2eq + b.messaging_kgco2eq, a.total_carbon_kgco2eq);
});

test('a report without a database or a broker is refused, by name', () => {
  const r = report();
  delete r.aggregate.database_waste;
  delete r.aggregate.messaging_waste;
  assert.throws(() => checkReport(r), /a database host in the totals.*a broker host in the totals/);
  assert.throws(() => disclosureMain('en', report(), { content_hash: 'sha256:other' }), /--refresh/);
});

test('the published sample is signed', () => {
  assert.equal(report().report_metadata.integrity_level, 'signed');
  assert.ok(report().integrity.signature?.bundle_url);
});

for (const [width, height] of [[1440, 900], [1280, 800], [1000, 800], [390, 844]]) {
  test(`at ${width} px every step of every route shows its zone, framed, with no overflow`, async () => {
    const { page, external, close } = await open('/fr/disclosure', { viewport: { width, height }, theme: width === 1280 ? 'dark' : 'light' });
    try {
      const errors = [];
      page.on('pageerror', (e) => errors.push(e.message));
      await page.emulateMedia({ reducedMotion: 'reduce' });
      for (const p of PROFILES) {
        await page.click(`.seg [data-p="${p}"]`);
        await page.click('.thumbs button:not([hidden])');
        for (let i = 1; i <= LENGTH[p]; i++) {
          if (i > 1) await page.click('#next');
          assert.equal(await page.innerText('#count'), `${i} sur ${LENGTH[p]}`);
          const bad = await page.evaluate(() => {
            const box = (e) => e.getBoundingClientRect(), v = box(document.querySelector('#view')), g = document.querySelector('.pg.on'), z = box(g.querySelector('.z.on')), s = box(g.querySelector('.spot'));
            const out = [];
            if (z.left < v.left - 1 || z.right > v.right + 1 || z.top < v.top - 1) out.push('zone out of view');
            if (Math.abs(s.left + s.width / 2 - z.left - z.width / 2) > 2 || Math.abs(s.top + s.height / 2 - z.top - z.height / 2) > 2) out.push('frame off its zone');
            if (box(g.querySelector('.in')).bottom > box(g.querySelector('.ft')).top + 1) out.push('sheet too full');
            for (const e of [...g.querySelectorAll('.in *'), ...document.querySelectorAll('.pan *')]) if (e.clientWidth && e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).display !== 'inline' && !e.matches('.z,.pin,button,.band,.cov,table,tbody,tr,td')) out.push(`wide ${e.className || e.tagName}`);
            if (document.documentElement.scrollWidth > innerWidth) out.push('page overflows');
            return out;
          });
          assert.deepEqual(bad, [], `${p} ${i}`);
        }
      }
      assert.deepEqual([errors, external], [[], []]);
    } finally { await close(); }
  });
}

test('changing reader keeps the step, or takes the nearest on the same sheet', async () => {
  const { page, close } = await open('/fr/disclosure?profile=tech#db');
  try {
    for (const [from, to, step] of [['db', 'rse', 'db'], ['db', 'legal', 'legacy'], ['who', 'rse', 'figs'], ['annex', 'legal', 'annex'], ['annex', 'rse', 'check']]) {
      await page.click('.seg [data-p="tech"]');
      await page.evaluate((s) => document.querySelector(`.pin[data-go="${s}"]`).click(), from);
      await page.click(`.seg [data-p="${to}"]`);
      assert.deepEqual(await at(page), [to, step], `${from} to ${to}`);
    }
  } finally { await close(); }
});

test('the page opens on the profile chosen on the site, never changes it, and survives a bad address', async () => {
  const cases = [['', 'exec', 'rse', 'figs'], ['', 'proc', 'legal', 'who'], ['', null, 'tech', 'who'], ['?profile=legal#esrs', 'tech', 'legal', 'esrs'], ['?profile=nobody#nowhere', null, 'tech', 'who'], ['?profile=constructor', '__proto__', 'tech', 'who'], ['?profile=rse#%E0%A4%A', null, 'rse', 'figs']];
  await Promise.all(cases.map(async ([address, stored, profile, step]) => {
    const { page, close } = await open(`/fr/disclosure${address}`, { init: stored ? [[(v) => localStorage.setItem('ps-persona', v), stored]] : [] });
    try {
      assert.deepEqual(await at(page), [profile, step], address);
      await page.click('.seg [data-p="tech"]');
      assert.equal(await page.evaluate(() => localStorage.getItem('ps-persona')), stored);
    } finally { await close(); }
  }));
});

test('it works with storage blocked, and the other language keeps the step', async () => {
  const { page, close } = await open('/fr/disclosure#band', { init: [() => Object.defineProperty(window, 'localStorage', { get() { throw new Error('blocked'); } })] });
  try {
    assert.deepEqual(await at(page), ['tech', 'band']);
    assert.ok((await page.getAttribute('[data-lang-switch]', 'href')).endsWith('/disclosure?profile=tech#band'));
  } finally { await close(); }
  const fr = await openPage(browser, `${server.url}/disclosure?profile=rse#mq`, { init: [() => localStorage.setItem('ps-lang', 'fr')] });
  try { await fr.page.waitForURL('**/fr/disclosure?profile=rse#mq'); } finally { await fr.close(); }
});

test('the frame follows a resize and larger text', async () => {
  const { page, close } = await open('/disclosure?profile=tech#cover');
  try {
    await page.emulateMedia({ reducedMotion: 'reduce' });
    const off = () => page.evaluate(() => { const [z, s] = ['.pg.on .z.on', '.pg.on .spot'].map((q) => document.querySelector(q).getBoundingClientRect()); return Math.abs(s.top + s.height / 2 - z.top - z.height / 2) + Math.abs(s.width - z.width) > 40; });
    for (const size of [{ width: 1000, height: 700 }, { width: 390, height: 844 }, { width: 1440, height: 900 }]) {
      await page.setViewportSize(size);
      await page.waitForTimeout(80);
      assert.equal(await off(), false, `${size.width}`);
    }
    await page.addStyleTag({ content: '.pan{font-size:200%}#say p{font-size:30px!important}' });
    assert.ok(await page.locator('#next').isVisible());
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth), 0);
  } finally { await close(); }
});

test('the keyboard walks the route, and a forged figure changes the code', async () => {
  const { page, close } = await open('/disclosure?profile=rse');
  try {
    await page.keyboard.press('ArrowLeft');
    assert.deepEqual(await at(page), ['rse', 'figs']);
    for (let i = 1; i < LENGTH.rse; i++) await page.keyboard.press('ArrowRight');
    assert.deepEqual(await at(page), ['rse', 'check']);
    const real = await page.innerText('#again');
    await page.click('#alter');
    assert.notEqual(await page.innerText('#again'), real);
    assert.match(await page.innerText('#verdict'), /differ/);
    await page.click('#alter');
    assert.equal(await page.innerText('#again'), real);
  } finally { await close(); }
});

test('the keyboard keeps its place when the sheet under it changes', async () => {
  const { page, close } = await open('/disclosure?profile=tech#sign');
  try {
    const inside = () => page.evaluate(() => document.querySelector('#tour').contains(document.activeElement));
    await page.focus('.pin[data-go="sign"]');
    await page.keyboard.press('ArrowRight');
    assert.deepEqual([await at(page), await inside()], [['tech', 'perim'], true]);
    await page.goto(`${server.url}/disclosure?profile=tech#figs`);
    await page.focus('#prev');
    await page.keyboard.press('Enter');
    assert.deepEqual([await at(page), await inside()], [['tech', 'who'], true]);
    await page.focus('header a');
    await page.keyboard.press('ArrowRight');
    assert.deepEqual(await at(page), ['tech', 'who'], 'the arrows belong to the tour');
  } finally { await close(); }
});

test('no route quotes the carbon without its range', () => {
  for (const lang of ['fr', 'en']) {
    const f = figures(report(), lang);
    for (const s of steps((fr, en) => (lang === 'fr' ? fr : en), f)) if (s.rse?.box?.includes(f.kgAbout)) assert.ok(s.rse.box.includes(f.hiAbout), `${lang} ${s.id}`);
  }
});

test('without JavaScript every sheet and every explanation is there', async () => {
  const { page, close } = await open('/fr/disclosure', { javaScriptEnabled: false, viewport: { width: 390, height: 844 } });
  try {
    assert.equal(await page.locator('.pg:visible').count(), 6);
    assert.equal(await page.locator('#texts article:visible').count(), LENGTH.rse + LENGTH.tech + LENGTH.legal);
    assert.equal(await page.locator('.pan:visible, .thumbs:visible').count(), 0);
  } finally { await close(); }
});
