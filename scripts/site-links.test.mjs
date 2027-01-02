// Links from the home page and the guide to /technologies and /references, in both
// languages, on the hydrated pages and in their prerendered copies. Local static
// server, third-party requests aborted, locale pinned.
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { startServer } from './static-server.mjs';
import { chromium, open as openPage } from './page-test-helpers.mjs';

const CONTRIB = 'https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/blob/main/CONTRIBUTING.md#what-to-contribute-by-difficulty';
const L = {
  en: {
    home: '/', guide: '/guide', refs: '/references', tech: '/technologies', ref: 'Reference', who: 'Who uses it', contrib: 'Contribute', newTab: '(opens in a new tab)', src: '/sources', srcText: 'Scientific sources', calc: '/calculator', calcText: 'Calculator', std: '/standards', stdText: 'Standards and frameworks', rgesn: '/rgesn', disc: '/disclosure', discText: 'Reading a report',
    gov: 'Who uses Perf Sentinel', stackGuide: '/docs/INSTRUMENTATION', stackQ: 'Is your technology missing from this grid?', stackL: 'See where it stands and how to add it',
    mat: 'See its stack', pub: 'Get listed among the organisations that use it',
    qsLink: 'technologies table', qsSentence: 'The technologies table says where yours stands.',
    docsT: 'Technologies', docsD: 'What Perf Sentinel supports, technology by technology',
  },
  fr: {
    home: '/fr/', guide: '/fr/guide', refs: '/fr/references', tech: '/fr/technologies', ref: 'Référence', who: 'Qui l’utilise', contrib: 'Contribuer', newTab: '(s’ouvre dans un nouvel onglet)', src: '/fr/sources', srcText: 'Sources scientifiques', calc: '/fr/calculator', calcText: 'Calculateur', std: '/fr/standards', stdText: 'Normes et référentiels', rgesn: '/fr/rgesn', disc: '/fr/disclosure', discText: 'Lire un rapport',
    gov: 'Qui utilise Perf Sentinel', stackGuide: '/docs/fr/INSTRUMENTATION', stackQ: 'Votre technologie n’est pas dans cette grille\u00a0?', stackL: 'Voir où elle en est et comment l’ajouter',
    mat: 'Voir sa pile technique', pub: 'Figurer parmi les organisations qui l’utilisent',
    qsLink: 'tableau des technologies', qsSentence: 'Le tableau des technologies dit où en est la vôtre.',
    docsT: 'Technologies', docsD: 'Ce que Perf Sentinel prend en charge, technologie par technologie',
  },
};
const LANGS = Object.entries(L);

let server;
let browser;
before(async () => {
  server = await startServer();
  // CHROME_PATH runs the suite on another Chromium build than the one Playwright pins.
  browser = await chromium.launch(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {});
});
after(async () => {
  await browser?.close();
  server?.close();
});

async function open(path, { viewport, depth, locale, wait = '#dc-root header' } = {}) {
  const init = [
    // Label of a link without its arrow or its hidden new-tab hint, for the in-page checks.
    () => {
      window.__label = (a) => {
        const c = a.cloneNode(true);
        c.querySelectorAll('.ps-sr').forEach((e) => e.remove());
        return c.textContent.replace(/[→↗▸]/g, '').replace(/\s+/g, ' ').trim();
      };
    },
    // The synoptic's first-visit invitation covers part of the page.
    () => { try { localStorage.setItem('ps-tour-seen', '1'); } catch { /* the invitation shows then */ } },
  ];
  if (depth) init.push([(d) => { try { localStorage.setItem('ps-depth', d); } catch { /* default depth then */ } }, depth]);
  const opened = await openPage(browser, server.url + path, { viewport, init, locale });
  await opened.page.waitForSelector(wait);
  return opened;
}


test('the home header links to the references page and to the contribution guide', async () => {
  for (const [, t] of LANGS) {
    const { page, close } = await open(t.home);
    try {
      const nav = await page.$$eval('#dc-root nav[data-nav] a', (as) => as.map((a) => ({ text: window.__label(a), href: a.getAttribute('href'), target: a.getAttribute('target'), arrow: a.querySelector('[data-arrow]')?.textContent.trim() })));
      const i = nav.findIndex((a) => a.text === t.ref);
      assert.ok(i >= 0, `${t.home}: no ${t.ref} in the nav`);
      assert.deepEqual(nav.slice(i + 1), [
        { text: t.who, href: t.refs, target: '_blank', arrow: undefined },
        { text: 'Sources', href: t.src, target: '_blank', arrow: undefined },
        { text: t.contrib, href: CONTRIB, target: '_blank', arrow: '↗' },
      ], `${t.home}: desktop nav`);
      const mob = await page.$$eval('#dc-root nav[data-mobnav] a', (as) => as.map((a) => ({ text: window.__label(a), href: a.getAttribute('href'), ext: a.textContent.includes('↗') })));
      const j = mob.findIndex((a) => a.text === t.ref);
      assert.ok(j >= 0, `${t.home}: no ${t.ref} in the mobile menu`);
      assert.deepEqual(mob.slice(j + 1), [
        { text: t.who, href: t.refs, ext: false },
        { text: 'Sources', href: t.src, ext: false },
        { text: t.contrib, href: CONTRIB, ext: true },
      ], `${t.home}: mobile menu`);
    } finally { await close(); }
    const m = await open(t.home, { viewport: { width: 390, height: 844 } });
    try {
      await m.page.click('#dc-root [data-burger]');
      assert.ok(await m.page.locator(`#dc-root nav[data-mobnav] a[href="${t.refs}"]`).isVisible(), `${t.home}: who-uses-it in the open menu`);
      assert.ok(await m.page.locator(`#dc-root nav[data-mobnav] a[href="${CONTRIB}"]`).isVisible(), `${t.home}: contribute in the open menu`);
    } finally { await m.close(); }
  }
});

// The header menu of the home page, the guide and the reference docs: every link opens in a new tab and says so
// in a text that is read out and never drawn (out of the flow, so the menu does not move).
test('the header menu links open in a new tab and say so', async () => {
  for (const [lang, t] of LANGS) {
    const docs = lang === 'fr' ? '/docs/fr/CLI' : '/docs/CLI';
    for (const [path, desktop, mobile, n] of [
      [t.home, '#dc-root nav[data-nav] a', '#dc-root nav[data-mobnav] a[data-plain]', 6],
      [t.guide, '#dc-root nav.ps-hdr-nav a', '#dc-root nav[data-mobnav] a', 4],
      [docs, 'nav.ps-hdr-nav a', 'nav[data-mobnav] a', 4],
    ]) {
      const { page, close } = await open(path, { wait: 'body' });
      try {
        await page.waitForFunction(() => !document.querySelector('x-dc'));
        for (const scope of [desktop, mobile]) {
          const links = await page.$$eval(scope, (as) => as.map((a) => {
            const sr = a.querySelector('.ps-sr');
            const r = sr?.getBoundingClientRect();
            return { href: a.getAttribute('href'), target: a.getAttribute('target'), rel: a.getAttribute('rel'), hint: sr?.textContent.trim(), hidden: !!r && r.width <= 1 && r.height <= 1 && getComputedStyle(sr).position === 'absolute' };
          }));
          assert.equal(links.length, n, `${path}: ${scope}`);
          for (const l of links) {
            assert.equal(l.target, '_blank', `${path}: ${l.href} opens in a new tab`);
            assert.ok(l.rel?.split(/\s+/).includes('noopener'), `${path}: ${l.href} has rel=noopener`);
            assert.equal(l.hint, t.newTab, `${path}: ${l.href} says it opens in a new tab`);
            assert.ok(l.hidden, `${path}: ${l.href} hint is out of the flow and clipped`);
          }
        }
      } finally { await close(); }
    }
  }
});

// The sources page, from the home page (« Why » line, GreenOps row, footer), the guide (metrics section, footer)
// and the header menu of the home page, the guide and the reference docs, on the hydrated pages and in the
// prerendered copies (read with JavaScript off). The menu entry opens a new tab and says so.
test('home, guide and menu link to the sources page', async () => {
  const menuEntry = (as) => as.find((a) => a.text === 'Sources');
  const readMenu = (page, scope) => page.$$eval(scope, (as) => as.map((a) => {
    const c = a.cloneNode(true);
    c.querySelectorAll('.ps-sr').forEach((e) => e.remove());
    return { text: c.textContent.replace(/[→↗]/g, '').replace(/\s+/g, ' ').trim(), href: a.getAttribute('href'), target: a.getAttribute('target'), rel: a.getAttribute('rel'), hint: a.querySelector('.ps-sr')?.textContent.trim() };
  }));
  const expectMenu = (as, t, where) => {
    const e = menuEntry(as);
    assert.ok(e, `${where}: no Sources entry`);
    assert.deepEqual(e, { text: 'Sources', href: t.src, target: '_blank', rel: 'noopener', hint: t.newTab }, where);
  };
  const linksTo = (page, scope, t) => page.$$eval(scope, (as, src) => as.filter((a) => a.getAttribute('href') === src).map((a) => {
    const c = a.cloneNode(true);
    c.querySelectorAll('.ps-sr').forEach((e) => e.remove());
    return c.textContent.replace(/[→↗]/g, '').replace(/\s+/g, ' ').trim();
  }), t.src);
  for (const [lang, t] of LANGS) {
    const docs = lang === 'fr' ? '/docs/fr/CLI' : '/docs/CLI';
    for (const js of [true, false]) {
      const R = js ? '#dc-root' : '#seo-prerender';
      const how = js ? 'hydrated' : 'prerender';
      const home = js ? await open(t.home) : await openPage(browser, server.url + t.home, { javaScriptEnabled: false });
      try {
        // The prerender drops the section ids: there the « Why » line is found by its profile marker.
        for (const scope of js ? ['#why [data-links] a', '#greenops [data-links] a'] : ['[data-links][data-tech-rse] a']) {
          assert.deepEqual(await linksTo(home.page, `${R} ${scope}`, t), [t.srcText], `${t.home} ${how}: ${scope}`);
        }
        assert.deepEqual((await linksTo(home.page, `${R} a`, t)).sort(), ['Sources', 'Sources', t.srcText, t.srcText, t.srcText].sort(), `${t.home} ${how}: why, GreenOps, footer, two menus`);
        const doc = await home.page.$$eval(`${R} footer [data-grid="ftcols"] > div:nth-child(3) a`, (as) => as.map((a) => [a.textContent.trim(), a.getAttribute('href')]));
        assert.deepEqual(doc.slice(-5), [[t.srcText, t.src], [t.calcText, t.calc], [t.stdText, t.std], ['RGESN', t.rgesn], [t.discText, t.disc]], `${t.home} ${how}: footer documentation column`);
        assert.equal(await home.page.locator(`${R} a[href="${t.calc}"]`).count(), 2, `${t.home} ${how}: the calculator in GreenOps and the footer`);
        expectMenu(await readMenu(home.page, `${R} nav[data-nav] a`), t, `${t.home} ${how}: desktop menu`);
        const mob = await readMenu(home.page, `${R} nav[data-mobnav] a[data-plain]`);
        expectMenu(mob, t, `${t.home} ${how}: burger menu`);
        assert.equal(mob[mob.findIndex((a) => a.text === t.who) + 1]?.text, 'Sources', `${t.home} ${how}: Sources right after ${t.who}`);
      } finally { await home.close(); }
      const guide = js ? await open(t.guide) : await openPage(browser, server.url + t.guide, { javaScriptEnabled: false });
      try {
        if (js) assert.deepEqual(await linksTo(guide.page, `${R} #metrics a`, t), [t.srcText], `${t.guide} ${how}: #metrics`);
        assert.deepEqual((await linksTo(guide.page, `${R} a`, t)).sort(), ['Sources', 'Sources', t.srcText, t.srcText].sort(), `${t.guide} ${how}: metrics, footer, two menus`);
        expectMenu(await readMenu(guide.page, `${R} nav.ps-hdr-nav a`), t, `${t.guide} ${how}: desktop menu`);
        expectMenu(await readMenu(guide.page, `${R} nav[data-mobnav] a`), t, `${t.guide} ${how}: burger menu`);
      } finally { await guide.close(); }
    }
    const d = await open(docs, { wait: 'body' });
    try {
      for (const scope of ['nav.ps-hdr-nav a', 'nav[data-mobnav] a']) {
        const as = await readMenu(d.page, scope);
        expectMenu(as, t, `${docs}: ${scope}`);
        assert.equal(as.at(-1).text, 'Sources', `${docs}: ${scope} ends with Sources`);
      }
    } finally { await d.close(); }
  }
});

// The « Why » line backs a claim about figures: shown where the claim is one (tech, RSE), hidden elsewhere.
test('the sources line of the Why section follows the profile', async () => {
  for (const [, t] of LANGS) {
    for (const [profile, depth, shown] of [['tech', 'det', true], ['tech', 'ess', true], ['rse', 'ess', true], ['exec', 'ess', false], ['legal', 'ess', false], ['proc', 'ess', false]]) {
      const { page, close } = await open(`${t.home}?profile=${profile}`, { depth });
      try {
        assert.equal(await page.locator(`#dc-root #why a[href="${t.src}"]`).isVisible(), shown, `${t.home}?profile=${profile} ${depth}`);
      } finally { await close(); }
    }
  }
});

// Essentials keeps only the sources link of the GreenOps row.
test('the GreenOps section links to the sources in both reading depths', async () => {
  for (const [, t] of LANGS) {
    for (const [depth, shown] of [['ess', 1], ['det', 6]]) {
      const { page, close } = await open(`${t.home}?profile=tech`, { depth });
      try {
        assert.ok(await page.locator(`#dc-root #greenops [data-links] a[href="${t.src}"]`).isVisible(), `${t.home} ${depth}: sources link`);
        assert.equal(await page.locator('#dc-root #greenops [data-links] a:visible').count(), shown, `${t.home} ${depth}: links shown`);
      } finally { await close(); }
    }
  }
});

test('the contribution entry is for the technical audience only', async () => {
  for (const [, t] of LANGS) {
    const { page, close } = await open(t.home + '?profile=exec');
    try {
      assert.equal(await page.locator(`#dc-root nav[data-nav] a[href="${CONTRIB}"]`).isVisible(), false, `${t.home}: contribute hidden in the nav`);
      assert.ok(await page.locator(`#dc-root nav[data-nav] a[href="${t.refs}"]`).isVisible(), `${t.home}: who-uses-it visible in the nav`);
      assert.ok(await page.locator(`#dc-root #governance a[href="${t.refs}"]`).isVisible(), `${t.home}: who-uses-it visible in #governance`);
    } finally { await close(); }
    const m = await open(t.home + '?profile=exec', { viewport: { width: 390, height: 844 } });
    try {
      await m.page.click('#dc-root [data-burger]');
      assert.equal(await m.page.locator(`#dc-root nav[data-mobnav] a[href="${CONTRIB}"]`).isVisible(), false, `${t.home}: contribute hidden in the menu`);
      assert.ok(await m.page.locator(`#dc-root nav[data-mobnav] a[href="${t.refs}"]`).isVisible(), `${t.home}: who-uses-it visible in the menu`);
    } finally { await m.close(); }
  }
});

test('the home page links to the two pages from its sections', async () => {
  for (const [, t] of LANGS) {
    for (const depth of ['ess', 'det']) {
      const { page, close } = await open(t.home, { depth });
      try {
        const got = await page.evaluate((t) => {
          const R = document.querySelector('#dc-root');
          const link = (a) => a && { text: window.__label(a), href: a.getAttribute('href') };
          const stack = R.querySelector('#stack');
          const guide = stack.querySelector(':scope > a');
          const line = guide.nextElementSibling;
          const mat = [...R.querySelectorAll('p')].find((p) => p.querySelector(`a[href="${t.tech}#production"]`) && p.querySelector('strong'));
          const pub = R.querySelector(`#publier [data-links] a[href="${t.refs}#figurer"]`);
          const gov = R.querySelector('#governance [data-links] a');
          return {
            guide: link(guide),
            question: line?.firstElementChild?.textContent.trim(),
            lineLink: link(line?.querySelector('a')),
            mat: mat && { link: link(mat.querySelector('a')), end: mat.textContent.trim().slice(-(t.mat.length + 1)) },
            pub: link(pub), pubShown: !!pub && pub.getBoundingClientRect().height > 0,
            gov: link(gov),
          };
        }, t);
        const where = `${t.home} ${depth}`;
        assert.equal(got.guide.href, t.stackGuide, `${where}: #stack guide link first`);
        assert.equal(got.question, t.stackQ, `${where}: #stack question`);
        assert.deepEqual(got.lineLink, { text: t.stackL, href: t.tech }, `${where}: #stack link`);
        assert.deepEqual(got.mat?.link, { text: t.mat, href: t.tech + '#production' }, `${where}: maturity link`);
        assert.equal(got.mat.end, t.mat + '.', `${where}: maturity line ends with the link and a full stop`);
        assert.deepEqual(got.pub, { text: t.pub, href: t.refs + '#figurer' }, `${where}: #publier link`);
        assert.equal(got.pubShown, depth === 'det', `${where}: #publier link shown in Detailed only`);
        assert.deepEqual(got.gov, { text: t.gov, href: t.refs }, `${where}: #governance first link`);
      } finally { await close(); }
    }
  }
});

// Essentials leaves zones out: a link to one, or landing on its hash, has to open it.
test('a link to a zone Essentials leaves out opens that zone', async () => {
  for (const [, t] of LANGS) {
    const { page, close } = await open(t.home, { depth: 'ess' });
    try {
      const zone = page.locator('#dc-root #security');
      assert.equal(await zone.isVisible(), false, `${t.home}: #security left out`);
      await page.click('#dc-root [data-drest] a[href="#security"]');
      await zone.waitFor({ state: 'visible', timeout: 5000 });
      assert.equal(await page.locator('#dc-root #license').isVisible(), false, `${t.home}: the other zones stay out`);
    } finally { await close(); }
    const d = await open(t.home + '#license', { depth: 'ess' });
    try { await d.page.locator('#dc-root #license').waitFor({ state: 'visible', timeout: 5000 }); } finally { await d.close(); }
  }
});

// The worked example is a section in Essentials, a fold of #detection in Detailed: a link shared from one has to work in the other.
test('both links to the worked example lead to the one shown', async () => {
  for (const [, t] of LANGS) for (const [depth, shown, hidden] of [['ess', 'exemple', 'detection-example'], ['det', 'detection-example', 'exemple']]) {
    for (const hash of [shown, hidden]) {
      const at = `${t.home}#${hash} in ${depth}`;
      const { page, close } = await open(`${t.home}#${hash}`, { depth });
      try {
        await page.waitForFunction((id) => {
          const e = document.querySelector('#dc-root #' + id);
          const top = e.getBoundingClientRect().top;
          return e.getClientRects().length && top > 0 && top < 120;
        }, shown, { timeout: 5000 }).catch(() => assert.fail(`${at}: #${shown} is not at the top of the window`));
        if (shown === 'detection-example') assert.equal(await page.locator('#dc-root #detection-example').evaluate((e) => e.open), true, `${at}: the fold is open`);
        assert.equal(await page.locator('#dc-root #' + hidden).isVisible(), false, `${at}: #${hidden} stays out`);
      } finally { await close(); }
    }
  }
});

test('the guide links to the technologies page', async () => {
  for (const [, t] of LANGS) {
    const { page, close } = await open(t.guide);
    try {
      const got = await page.evaluate((t) => {
        const R = document.querySelector('#dc-root');
        const intro = R.querySelector('#quickstart > p');
        const a = intro.querySelector(`a[href="${t.tech}"]`);
        const first = R.querySelector('#docs > div > a');
        return { end: intro.textContent.trim().slice(-t.qsSentence.length), link: a && window.__label(a), first: { href: first.getAttribute('href'), text: first.textContent.replace(/\s+/g, ' ').trim() } };
      }, t);
      assert.equal(got.end, t.qsSentence, `${t.guide}: #quickstart sentence`);
      assert.equal(got.link, t.qsLink, `${t.guide}: #quickstart link`);
      assert.deepEqual(got.first, { href: t.tech, text: `${t.docsT} ${t.docsD}` }, `${t.guide}: first #docs entry`);
    } finally { await close(); }
  }
});

// The header bar of the home page (tech profile: every link), the guide and the reference docs never wraps where
// it is shown: one line, no link on two lines, clear of the buttons, no horizontal scroll. Below the width where it
// would, the burger takes over. The widths frame each page's switch (home and guide 1040/1041, the pages of
// site-chrome.mjs 1120/1121, docs 1200/1201).
test('the header bar never wraps where it is shown', async () => {
  const BAR_WIDTHS = [1440, 1280, 1201, 1200, 1121, 1120, 1100, 1041, 1040, 1024, 1000, 930];
  for (const [lang, t] of LANGS) {
    const docs = lang === 'fr' ? '/docs/fr/CLI' : '/docs/CLI';
    for (const [path, desk, minBar] of [[t.home, '#dc-root nav[data-nav]', 1041], [t.guide, '#dc-root nav.ps-hdr-nav', 1041], [docs, 'nav.ps-hdr-nav', 1201], [t.refs, 'nav[data-nav]', 1121], [t.src, 'nav[data-nav]', 1121]]) {
      const { page, close } = await open(path, { wait: 'body' });
      try {
        await page.waitForFunction(() => !document.querySelector('x-dc'));
        for (const w of BAR_WIDTHS) {
          await page.setViewportSize({ width: w, height: 900 });
          const m = await page.evaluate((desk) => {
            const nav = document.querySelector(desk);
            const burger = [...document.querySelectorAll('[data-burger]')].find((b) => b.getBoundingClientRect().width > 0);
            const shown = getComputedStyle(nav).display !== 'none';
            const as = [...nav.querySelectorAll('a')].filter((a) => a.getBoundingClientRect().width > 0).map((a) => a.getBoundingClientRect());
            const right = nav.parentElement.querySelector(':scope > div[style*="margin-left:auto"], :scope > div[style*="margin-left: auto"]').getBoundingClientRect();
            return { shown, burger: !!burger, n: as.length, tops: new Set(as.map((r) => Math.round(r.top))).size, tallest: Math.max(0, ...as.map((r) => r.height)), lastRight: as.at(-1)?.right, rightLeft: right.left, scrollW: document.documentElement.scrollWidth, clientW: document.documentElement.clientWidth };
          }, desk);
          const where = `${path} at ${w}px`;
          assert.equal(m.shown, w >= minBar, `${where}: bar shown from ${minBar}px`);
          assert.equal(m.burger, !m.shown, `${where}: the burger when the bar is hidden, never both`);
          assert.ok(m.scrollW <= m.clientW, `${where}: no horizontal scroll (${m.scrollW} > ${m.clientW})`);
          if (!m.shown) continue;
          assert.equal(m.tops, 1, `${where}: one line`);
          assert.ok(m.tallest < 30, `${where}: no link wraps (${m.tallest}px)`);
          assert.ok(m.lastRight < m.rightLeft, `${where}: bar clear of the buttons`);
        }
      } finally { await close(); }
    }
  }
});

// The home header carries the live star count: a third digit widens its button, and the bar must still hold.
test('the home bar holds at 1041px with a three-digit star count', async () => {
  for (const [, t] of LANGS) {
    const { page, close } = await openPage(browser, server.url + t.home, {
      viewport: { width: 1041, height: 900 },
      init: [() => { try { localStorage.setItem('ps-tour-seen', '1'); localStorage.setItem('ps-stars-psStars', JSON.stringify({ t: Date.now(), v: 999 })); } catch { /* the fallback count then */ } }],
    });
    try {
      await page.waitForSelector('#dc-root header');
      const m = await page.evaluate(() => {
        const nav = document.querySelector('#dc-root nav[data-nav]');
        const as = [...nav.querySelectorAll('a')].filter((a) => a.getBoundingClientRect().width > 0).map((a) => a.getBoundingClientRect());
        const right = nav.parentElement.querySelector(':scope > div[style*="margin-left:auto"], :scope > div[style*="margin-left: auto"]').getBoundingClientRect();
        return { stars: document.querySelector('#dc-root header [data-stars]').textContent.trim(), shown: getComputedStyle(nav).display !== 'none', tops: new Set(as.map((r) => Math.round(r.top))).size, tallest: Math.max(...as.map((r) => r.height)), lastRight: as.at(-1).right, rightLeft: right.left, scrollW: document.documentElement.scrollWidth, clientW: document.documentElement.clientWidth };
      });
      assert.equal(m.stars, '999', `${t.home}: the header shows the injected count`);
      assert.ok(m.shown, `${t.home}: bar shown at 1041px`);
      assert.equal(m.tops, 1, `${t.home}: one line`);
      assert.ok(m.tallest < 30, `${t.home}: no link wraps (${m.tallest}px)`);
      assert.ok(m.lastRight < m.rightLeft, `${t.home}: bar clear of the buttons`);
      assert.ok(m.scrollW <= m.clientW, `${t.home}: no horizontal scroll (${m.scrollW} > ${m.clientW})`);
    } finally { await close(); }
  }
});

test('no horizontal scroll at 390px on the home page and the guide', async () => {
  for (const [, t] of LANGS) {
    for (const path of [t.home, t.guide]) {
      const { page, close } = await open(path, { viewport: { width: 390, height: 844 } });
      try {
        const [sw, cw] = await page.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
        assert.ok(sw <= cw, `${path}: ${sw} > ${cw}`);
      } finally { await close(); }
    }
  }
});

test('on a phone the chosen profile is in view, and French signs never start a line', async () => {
  for (const home of ['/', '/fr/']) {
    for (const profile of ['tech', 'legal', 'proc']) {
      const { page, close } = await open(`${home}?profile=${profile}`, { viewport: { width: 360, height: 844 } });
      try {
        const pill = page.locator('#dc-root [data-persona-bar] [data-active="true"]');
        await page.waitForFunction(() => {
          const r = document.querySelector('#dc-root [data-persona-bar] [data-active="true"]')?.getBoundingClientRect();
          return r && r.width > 0 && r.left >= 0 && r.right <= innerWidth - 20;
        }, null, { timeout: 5000 }).catch(() => {});
        const box = await pill.boundingBox();
        assert.ok(box.x >= 0 && box.x + box.width <= 340, `${home} ${profile}: pill at ${box.x}, ${box.width} wide`);
        if (home === '/fr/' && profile === 'legal') {
          assert.doesNotMatch(await page.locator('#dc-root #why').innerText(), / [:?!;](\s|$)/m);
        }
      } finally { await close(); }
    }
  }
});

test('the prerendered copies carry the new links', async () => {
  for (const [, t] of LANGS) {
    const raw = async (path) => {
      const html = await (await fetch(server.url + path)).text();
      return html.slice(html.indexOf('<div id="seo-prerender"'), html.indexOf('<x-dc')).replaceAll('&nbsp;', '\u00a0');
    };
    const home = await raw(t.home);
    for (const s of [`href="${t.refs}"`, `href="${t.refs}#figurer"`, `href="${t.tech}"`, `href="${CONTRIB}"`, t.who, t.contrib, t.gov, t.stackQ, t.stackL, t.mat, t.pub]) {
      assert.ok(home.includes(s), `${t.home} prerender: ${s}`);
    }
    const guide = await raw(t.guide);
    for (const s of [`href="${t.tech}"`, t.qsLink, t.docsD]) {
      assert.ok(guide.includes(s), `${t.guide} prerender: ${s}`);
    }
  }
});

// The site footer exists in four copies (home template, guide template, site-chrome.mjs
// for the generated pages, build-reference.mjs for the reference docs): their three link
// columns must match, with the three new links in place.
const FT = {
  en: { tech: 'Supported technologies', after: 'Comparison', legal: '/legal-notice', doc: '/docs/CLI', docs: '/guide' },
  fr: { tech: 'Technologies prises en charge', after: 'Comparatif', legal: '/mentions-legales', doc: '/docs/fr/CLI', docs: '/fr/guide' },
};
async function footerCols(path) {
  // Static pages have no <x-dc>; a dc-runtime page is read once hydrated, from #dc-root.
  const { page, close } = await open(path, { wait: 'body' });
  try {
    await page.waitForFunction(() => !document.querySelector('x-dc'));
    return await page.evaluate(() => [...(document.querySelector('#dc-root footer') || document.querySelector('footer')).querySelectorAll('[data-grid="ftcols"] > div')].slice(1).map((c) =>
      [...c.querySelectorAll('a')].map((a) => ({ text: a.textContent.replace(/\s+/g, ' ').trim(), href: a.getAttribute('href') }))));
  } finally { await close(); }
}
function expectNewLinks(cols, t, f, where) {
  const [product, , project] = cols;
  const i = product.findIndex((a) => a.text === f.after);
  assert.ok(i >= 0, `${where}: no ${f.after} in the product column`);
  assert.deepEqual(product[i + 1], { text: f.tech, href: t.tech }, `${where}: technologies after ${f.after}`);
  assert.deepEqual(project.slice(-2), [{ text: t.who, href: t.refs }, { text: `${t.contrib} ↗`, href: CONTRIB }], `${where}: project column ends with who-uses-it then contribute`);
}

test('the four footers carry the same three new links, in both languages', async () => {
  for (const [lang, t] of LANGS) {
    const f = FT[lang];
    const home = await footerCols(t.home);
    expectNewLinks(home, t, f, t.home);
    for (const path of [t.guide, f.legal, t.tech]) {
      assert.deepEqual(await footerCols(path), home, `${path}: footer columns match the home page`);
    }
  }
});

test('the reference docs footer matches the home footer', async () => {
  for (const [lang, t] of LANGS) {
    assert.deepEqual(await footerCols(FT[lang].doc), await footerCols(t.home), `${FT[lang].doc}: footer columns match the home page`);
  }
});

// The arrow convention: a link that leaves perf-sentinel.dev ends with « ↗ », an internal one never does.
// Text links only: a logo, an image or the header's GitHub badge (logo and star count) carries no arrow.
const linksOf = (page, scope) => page.evaluate((scope) => {
  const root = document.querySelector('#dc-root') || document;
  return [...root.querySelectorAll(scope)].filter((a) => a.hasAttribute('href') && !a.querySelector('img,svg,[role="img"]')).map((a) => ({
    href: a.href, text: a.textContent.replace(/\s+/g, ' ').trim(),
    outgoing: /^https?:$/.test(a.protocol) && a.hostname !== 'perf-sentinel.dev' && a.host !== location.host,
    arrow: !!a.querySelector('[data-arrow="ext"][aria-hidden="true"]'),
  }));
}, scope);
// element: the arrow is the aria-hidden span. some: the scope has at least one outgoing link.
// internal: no internal link carries « ↗ » (the bodies keep it on the demos that open in a new tab).
// The bodies: the text is what counts, the home's earlier arrows are spans screen readers still read.
function expectArrows(links, where, { element = true, some = true, internal = true } = {}) {
  if (some) assert.ok(links.some((a) => a.outgoing), `${where}: no outgoing link`);
  for (const a of links) {
    if (a.outgoing) assert.ok(a.text.endsWith('↗') && (a.arrow || !element), `${where}: ${a.text} → ${a.href}`);
    else if (internal) assert.ok(!a.text.includes('↗'), `${where}: internal ${a.text} → ${a.href}`);
  }
}
const CHROME_PATHS = ['/', '/fr/', '/guide', '/fr/guide', '/legal-notice', '/mentions-legales', '/verifier', '/fr/verifier', '/docs/CLI', '/docs/fr/CLI', '/technologies', '/references'];

test('every outgoing text link of the header and footer ends with the arrow, and no internal one does', async () => {
  for (const path of CHROME_PATHS) {
    const { page, close } = await open(path, { wait: 'body' });
    try {
      await page.waitForFunction(() => !document.querySelector('x-dc'));
      // The home's menus write their arrow as a plain span: the text is what counts there.
      expectArrows(await linksOf(page, 'header a'), `${path} header`, { element: false, some: false });
      expectArrows(await linksOf(page, 'footer a'), `${path} footer`);
    } finally { await close(); }
  }
});

// The bodies of the hand-written pages. Left out on purpose: the badges of the home page, its
// license pill and its two release versions (pills, like the star buttons), and the mailto links.
const BODY_EXEMPT = (a) => a.href.startsWith('mailto:') || a.href.includes('/releases/tag/') || (a.href === 'https://www.gnu.org/licenses/agpl-3.0.html' && a.text === 'open source');
test('every outgoing text link in the bodies carries the arrow', async () => {
  for (const path of ['/', '/fr/', '/guide', '/fr/guide', '/legal-notice', '/mentions-legales', '/privacy-policy', '/confidentialite', '/verifier', '/fr/verifier']) {
    const { page, close } = await open(path, { wait: 'body' });
    try {
      await page.waitForFunction(() => !document.querySelector('x-dc'));
      expectArrows((await linksOf(page, 'main a')).filter((a) => !BODY_EXEMPT(a)), `${path} body`, { internal: false, element: false });
    } finally { await close(); }
  }
});

test('the outgoing links of the synoptic contribution dialog carry the arrow', async () => {
  for (const lang of ['fr', 'en']) {
    const { page, close } = await openStage(lang, 4);
    try {
      await page.click('#csrc .csrc-c');
      await page.waitForSelector('#contrib[open]');
      const links = await linksOf(page, '#contrib a');
      expectArrows(links, `${lang} synoptic dialog`);
      assert.equal(links.filter((a) => a.outgoing).length, 5, `${lang}: five outgoing links`);
    } finally { await close(); }
  }
});

test('the footer links are visible to every audience', async () => {
  for (const [, t] of LANGS) {
    const { page, close } = await open(t.home + '?profile=exec');
    try {
      for (const href of [t.tech, t.refs, CONTRIB]) {
        assert.ok(await page.locator(`#dc-root footer a[href="${href}"]`).isVisible(), `${t.home}?profile=exec: footer ${href} visible`);
      }
    } finally { await close(); }
  }
});

test('the sitemap lists the four new addresses', async () => {
  const xml = await (await fetch(server.url + '/sitemap.xml')).text();
  for (const p of ['/technologies', '/fr/technologies', '/references', '/fr/references']) {
    assert.ok(xml.includes(`<url><loc>https://perf-sentinel.dev${p}</loc></url>`), `sitemap: ${p}`);
  }
});

test('the guide says its list also leads to the technologies table', async () => {
  const intro = {
    en: 'Every topic above is covered in full in the reference. Direct access to a page, and to the table of supported technologies:',
    fr: 'Chaque sujet ci-dessus est couvert en intégralité dans la référence. Accès direct à une page, et au tableau des technologies prises en charge :',
  };
  for (const [lang, t] of LANGS) {
    const { page, close } = await open(t.guide);
    try {
      assert.equal(await page.evaluate(() => document.querySelector('#dc-root #docs > p').textContent.trim()), intro[lang], `${t.guide}: #docs intro`);
    } finally { await close(); }
  }
});

// The synoptic: a stage of the core level lists its technology families under « Dans le code ».
const SY = {
  fr: { label: 'Technologies prises en charge à cet étage :', base: '/fr/technologies', dialog: 'Les technologies prises en charge, et celles à ajouter', guide: 'Le guide de contribution',
    fam: { traces: 'Sources de traces', databases: 'Bases de données', frameworks: 'Frameworks et ORM', brokers: 'Brokers', energy: 'Mesure d’énergie', clouds: 'Clouds', grids: 'Réseaux électriques' } },
  en: { label: 'Technologies supported at this stage:', base: '/technologies', dialog: 'Supported technologies, and the ones to add', guide: 'The contribution guide',
    fam: { traces: 'Trace sources', databases: 'Databases', frameworks: 'Frameworks and ORMs', brokers: 'Brokers', energy: 'Energy measurement', clouds: 'Clouds', grids: 'Electricity grids' } },
};
const STAGE_FAMS = { 1: ['traces', 'databases'], 4: ['frameworks', 'brokers'], 6: ['energy'], 7: ['clouds', 'grids'] };

const waitStage = (page, n) => page.waitForFunction((n) => document.querySelector('#cn')?.textContent.includes(`0${n} /`) && document.querySelector('#csrc a'), n);
async function openStage(lang, n, viewport) {
  const s = await open(`/synoptique/?lang=${lang}#niveau=core&mode=cli&etage=${n}`, { viewport, wait: '#csrc a' });
  await waitStage(s.page, n);
  return s;
}
// The element right after the « Dans le code » line, null when there is none.
const techLine = (page) => page.evaluate(() => {
  const p = document.querySelector('#csrc').nextElementSibling;
  if (!p) return null;
  const a0 = p.querySelector('a');
  return {
    text: p.textContent.replace(/\s+/g, ' ').trim(),
    links: [...p.querySelectorAll('a')].map((a) => ({ text: a.textContent.trim(), href: a.getAttribute('href'), target: a.getAttribute('target') })),
    underline: a0 && getComputedStyle(a0).textDecorationLine,
    height: p.getBoundingClientRect().height,
  };
});
const expectLine = (got, lang, n, where) => {
  const t = SY[lang], fams = STAGE_FAMS[n];
  assert.ok(got, `${where}: no technologies line`);
  assert.deepEqual(got.links, fams.map((f) => ({ text: t.fam[f], href: `${t.base}#${f}`, target: null })), `${where}: links`);
  assert.equal(got.text, `${t.label} ${fams.map((f) => t.fam[f]).join(' · ')}`, `${where}: line text`);
};

test('a stage of the synoptic links to its technology families', async () => {
  for (const lang of ['fr', 'en']) {
    for (const n of Object.keys(STAGE_FAMS).map(Number)) {
      const { page, close } = await openStage(lang, n);
      try {
        const got = await techLine(page);
        expectLine(got, lang, n, `${lang} stage ${n}`);
        assert.equal(got.underline, 'underline', `${lang} stage ${n}: links underlined`);
        assert.ok(got.height < 30, `${lang} stage ${n}: one line at 1280px (${got.height}px)`);
      } finally { await close(); }
    }
  }
});

// The synoptic copies the family titles (TECH in French, its dictionary in English): they must not drift.
test('the synoptic names each family as the technologies page does', async () => {
  const titles = {};
  const titleOf = async (href) => {
    const [path, id] = href.split('#');
    if (!titles[path]) {
      const { page, close } = await open(path, { wait: 'section.fam' });
      try { titles[path] = Object.fromEntries(await page.$$eval('section.fam', (els) => els.map((s) => [s.id, s.querySelector('h2').textContent.trim()]))); }
      finally { await close(); }
    }
    return titles[path][id];
  };
  for (const lang of ['fr', 'en']) {
    for (const n of Object.keys(STAGE_FAMS).map(Number)) {
      const { page, close } = await openStage(lang, n);
      try {
        const { links } = await techLine(page);
        assert.ok(links.length > 0, `${lang} stage ${n}: no link`);
        for (const { text, href } of links) assert.equal(text, await titleOf(href), `${lang} stage ${n}: ${href}`);
      } finally { await close(); }
    }
  }
});

test('a stage without a family shows no technologies line', async () => {
  for (const lang of ['fr', 'en']) {
    for (const n of [2, 3, 5, 8]) {
      const { page, close } = await openStage(lang, n);
      try {
        assert.equal(await techLine(page), null, `${lang} stage ${n}`);
      } finally { await close(); }
    }
  }
});

test('the line follows the stage and the language', async () => {
  const { page, close } = await openStage('fr', 4);
  // A port leads to the next or previous stage; the new ports arrive once the panel has faded in.
  const go = async (side, n) => {
    await page.click(`#cab .cport.${side}.nav`);
    await waitStage(page, n);
    await page.waitForFunction((n) => document.querySelector('#cab .cport.r')?.textContent.includes(`0${n + 1}`), n);
  };
  try {
    expectLine(await techLine(page), 'fr', 4, 'fr stage 4');
    await go('r', 5);
    assert.equal(await techLine(page), null, 'fr stage 5 after stage 4: no stale line');
    await go('r', 6);
    expectLine(await techLine(page), 'fr', 6, 'fr stage 6 after stage 5');
    for (const n of [5, 4, 3, 2]) await go('l', n);
    assert.equal(await techLine(page), null, 'fr stage 2 after stage 3: no stale line');
    await go('l', 1);
    expectLine(await techLine(page), 'fr', 1, 'fr stage 1 after stage 2');
    await Promise.all([page.waitForNavigation(), page.click('#langB')]);
    await waitStage(page, 1);
    expectLine(await techLine(page), 'en', 1, 'stage 1 after switching to English');
  } finally { await close(); }
});

test('the contribution dialog of the synoptic links to the technologies page', async () => {
  for (const lang of ['fr', 'en']) {
    const { page, close } = await openStage(lang, 4);
    try {
      await page.click('#csrc .csrc-c');
      await page.waitForSelector('#contrib[open]');
      const items = await page.$$eval('#contrib li a', (as) => as.map((a) => ({ text: a.textContent.replace(/↗$/, '').trim(), href: a.getAttribute('href'), target: a.getAttribute('target') })));
      const i = items.findIndex((a) => a.text === SY[lang].guide);
      assert.ok(i >= 0, `${lang}: no contribution guide in the dialog`);
      assert.deepEqual(items[i + 1], { text: SY[lang].dialog, href: SY[lang].base, target: null }, `${lang}: technologies link after the guide`);
      assert.ok(await page.locator(`#contrib a[href="${SY[lang].base}"]`).isVisible(), `${lang}: link visible`);
    } finally { await close(); }
  }
});

test('the verifier page links to the references page', async () => {
  const V = {
    '/verifier': { text: 'Who else uses Perf Sentinel →', href: '/references' },
    '/fr/verifier': { text: 'Qui d’autre utilise Perf Sentinel →', href: '/fr/references' },
  };
  for (const [path, v] of Object.entries(V)) {
    const html = await (await fetch(server.url + path + '.html')).text();
    assert.ok(html.includes(`</details><p class="vf-refs"><a href="${v.href}">${v.text}</a></p>`), `${path} raw: own line right after the limits`);
    const { page, close } = await open(path, { wait: '#verifier-limits' });
    try {
      assert.equal(await page.evaluate(() => document.querySelector('#verifier-limits').open), false, `${path}: limits closed`);
      const a = page.locator(`.vf-refs a[href="${v.href}"]`);
      assert.ok(await a.isVisible(), `${path}: link visible with the limits closed`);
      assert.equal((await a.textContent()).trim(), v.text, `${path}: link text`);
      assert.equal(await page.locator(`#verifier-limits a[href="${v.href}"]`).count(), 0, `${path}: not inside the limits`);
      await page.click('#verifier-limits > summary');
      const [meth, refs] = await page.evaluate(() => [document.querySelector('#verifier-limits .vf-meth'), document.querySelector('.vf-refs a')].map((a) => {
        const c = getComputedStyle(a);
        return { size: c.fontSize, color: c.color, line: c.textDecorationLine };
      }));
      assert.deepEqual(refs, meth, `${path}: same style as the method link`);
    } finally { await close(); }
  }
});

test('no horizontal scroll at 390px on an open stage of the synoptic', async () => {
  for (const lang of ['fr', 'en']) {
    for (const n of Object.keys(STAGE_FAMS).map(Number)) {
      const { page, close } = await openStage(lang, n, { width: 390, height: 844 });
      try {
        assert.ok(await techLine(page), `${lang} stage ${n}: line at 390px`);
        const [sw, cw, right] = await page.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth,
          Math.max(...[...document.querySelector('#csrc').nextElementSibling.querySelectorAll('*')].map((e) => e.getBoundingClientRect().right))]);
        assert.ok(sw <= cw, `${lang} stage ${n}: ${sw} > ${cw}`);
        assert.ok(right <= cw, `${lang} stage ${n}: line overflows (${right} > ${cw})`);
      } finally { await close(); }
    }
  }
});

test('a French browser with no stored choice stays in English from the home page to its pages', async () => {
  const { page, close } = await open('/', { locale: 'fr-FR' });
  try {
    assert.equal(await page.getAttribute('html', 'lang'), 'en', 'the home page');
    for (const path of ['/sources', '/technologies', '/references', '/comparison', '/performance', '/calculator', '/standards', '/rgesn', '/disclosure']) {
      await page.goto(server.url + path);
      assert.equal(new URL(page.url()).pathname, path);
      assert.equal(await page.getAttribute('html', 'lang'), 'en', path);
    }
    // A stored French choice is still followed.
    await page.evaluate(() => localStorage.setItem('ps-lang', 'fr'));
    for (const path of ['/sources', '/technologies', '/references', '/comparison', '/disclosure']) {
      await page.goto(server.url + path);
      await page.waitForURL(`**/fr${path}**`);
    }
  } finally { await close(); }
});

test('no section shares its background with the one before it, from Measurement to Security', async () => {
  const grounds = (page) => page.evaluate(() => ['greenops', 'mesure', 'comparatif', 'publier', 'license', 'security'].map((id) => document.getElementById(id))
    .filter((e) => e?.checkVisibility()).map((e) => [e.id, getComputedStyle(e).backgroundColor]));
  for (const [home, depth, count] of [['/', 'det', 6], ['/fr/', 'det', 6], ['/#comparatif', 'ess', 2], ['/#publier', 'ess', 2], ['/#license', 'ess', 2], ['/#security', 'ess', 2]]) {
    const { page, close } = await open(home, { depth });
    try {
      await page.waitForFunction((n) => ['greenops', 'mesure', 'comparatif', 'publier', 'license', 'security'].filter((id) => document.getElementById(id)?.checkVisibility()).length === n, count);
      const list = await grounds(page);
      list.slice(1).forEach(([id, color], i) => assert.notEqual(color, list[i][1], `${home} (${depth}): ${id} after ${list[i][0]}`));
    } finally { await close(); }
  }
});

test('the pages behind the home menu carry it, in the bar and behind the burger', async () => {
  const slugs = ['sources', 'technologies', 'references', 'comparison', 'performance', 'calculator', 'standards', 'rgesn', 'disclosure', 'verifier'];
  const read = (as) => as.map((a) => ({ text: window.__label(a), href: a.getAttribute('href'), target: a.getAttribute('target'), current: a.getAttribute('aria-current'), hint: a.querySelector('.ps-sr')?.textContent }));
  for (const [lang, t] of LANGS) {
    const home = await open(t.home);
    const menu = await home.page.$$eval('#dc-root nav[data-nav] a', read);
    await home.close();
    for (const path of [...slugs.map((s) => (lang === 'fr' ? '/fr/' : '/') + s), lang === 'fr' ? '/mentions-legales' : '/legal-notice', lang === 'fr' ? '/fr/404' : '/404']) {
      const { page, close } = await open(path, { wait: 'header', viewport: { width: 390, height: 844 } });
      try {
        // The home menu link for link; the page being read is marked and stays in its tab.
        const expected = [{ text: lang === 'fr' ? 'Accueil' : 'Home', href: t.home, target: null, current: null, hint: undefined },
          ...menu.map((l) => (l.href === path ? { ...l, target: null, current: 'page', hint: undefined } : l))];
        for (const nav of ['nav[data-nav] a', 'nav[data-mobnav] a']) assert.deepEqual(await page.$$eval(nav, read), expected, `${path}: ${nav}`);
        const shown = () => page.locator('#ps-mobnav').isVisible();
        assert.equal(await shown(), false, `${path}: closed at first`);
        await page.click('[data-burger]');
        assert.equal(await shown(), true, `${path}: the burger opens the menu`);
        const box = await page.locator('#ps-mobnav').boundingBox();
        const bar = await page.locator('header').boundingBox();
        assert.ok(box.x >= 0 && box.x + box.width <= 390 && box.y + box.height <= 844, `${path}: the whole menu is on screen`);
        assert.ok(Math.abs(box.y - (bar.y + bar.height)) < 10, `${path}: right under the header (${box.y} / ${bar.y + bar.height})`);
        await page.keyboard.press('Escape');
        assert.equal(await shown(), false, `${path}: Escape closes it`);
        assert.ok(await page.evaluate(() => document.activeElement.matches('[data-burger]')), `${path}: the focus is back on the burger`);
        await page.click('[data-burger]');
        await page.mouse.click(40, 700);
        assert.equal(await shown(), false, `${path}: a click outside closes it`);
      } finally { await close(); }
    }
  }
});

test('no horizontal scroll on a phone on the home page in Detailed', async () => {
  for (const [, t] of LANGS) {
    const { page, close } = await open(t.home, { depth: 'det', viewport: { width: 390, height: 844 } });
    try {
      await page.waitForFunction(() => document.getElementById('publier')?.checkVisibility());
      for (const width of [390, 375, 360]) {
        await page.setViewportSize({ width, height: 844 });
        const [sw, cw] = await page.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.clientWidth]);
        assert.ok(sw <= cw, `${t.home} at ${width}px: ${sw} > ${cw}`);
      }
    } finally { await close(); }
  }
});

test('on a phone the docs open on their title, the menu folded above it; beside the page it is always open', async () => {
  for (const path of ['/docs/CONFIGURATION', '/docs/fr/CONFIGURATION']) {
    const { page, close } = await open(path, { wait: 'main h1', viewport: { width: 390, height: 844 } });
    const link = page.locator('.ps-aside a[data-active="true"]');
    try {
      assert.ok((await page.locator('main h1').boundingBox()).y < 300, `${path}: the title is in the first screen`);
      assert.equal(await link.isVisible(), false, `${path}: folded`);
      await page.click('.ps-side > summary');
      assert.equal(await link.isVisible(), true, `${path}: opens on a tap`);
      await page.click('.ps-side > summary');
      await page.setViewportSize({ width: 1280, height: 800 });
      await page.waitForFunction(() => document.querySelector('.ps-side').open);
      assert.equal(await link.isVisible(), true, `${path}: open beside the page`);
      assert.equal(await page.locator('.ps-side > summary').isVisible(), false, `${path}: no fold button there`);
    } finally { await close(); }
  }
});

test('the synoptic names itself in the language of the page, whatever the version', async () => {
  for (const [lang, name] of [['en', 'PERF SENTINEL SYNOPTIC'], ['fr', 'SYNOPTIQUE DE PERF SENTINEL']]) {
    const { page, close } = await open(`/synoptique/?lang=${lang}`, { wait: '.kicker' });
    try {
      assert.match((await page.textContent('.kicker')).trim(), new RegExp(`^${name} · PERF-SENTINEL-CORE \\d+\\.\\d+\\.\\d+$`), lang);
    } finally { await close(); }
  }
});

// The home page has its section dots in the left margin: its footer, like its content, stays clear of them.
test('the logo, the header and the footer keep their place from one page to the next', async () => {
  const { page, close } = await open('/', { viewport: { width: 1440, height: 900 } });
  const edges = () => page.evaluate(() => {
    const root = document.querySelector('#dc-root') || document;
    const box = (e) => { const r = e.getBoundingClientRect(); return [Math.round(r.left), Math.round(r.right)]; };
    const header = root.querySelector('header');
    return { logo: Math.round([...header.querySelectorAll('img')].find((i) => i.getBoundingClientRect().width).getBoundingClientRect().left), header: box(header.firstElementChild), footer: box(root.querySelector('footer').firstElementChild) };
  });
  try {
    const home = await edges();
    await page.evaluate(() => scrollTo({ top: document.documentElement.scrollHeight, behavior: 'instant' }));
    const [dots, foot] = await page.evaluate(() => [Math.max(...[...document.querySelectorAll('#ps-dots a, #ps-dots span')].map((e) => e.getBoundingClientRect().right)), document.querySelector('#dc-root footer img').getBoundingClientRect().left]);
    assert.ok(dots > 0 && dots < foot, `the dots (${dots}) stop before the footer (${foot})`);
    let footer;
    for (const path of ['/fr/', '/guide', '/docs/CLI', '/sources', '/comparison', '/disclosure', '/technologies', '/references', '/verifier', '/legal-notice', '/404']) {
      await page.goto(server.url + path);
      await page.waitForFunction(() => !document.querySelector('x-dc') && [...document.querySelectorAll('header img')].some((i) => i.getBoundingClientRect().width));
      const e = await edges();
      assert.deepEqual([e.logo, e.header], [home.logo, home.header], path);
      if (path === '/fr/') assert.deepEqual(e.footer, home.footer, path);
      else assert.deepEqual(e.footer, footer ??= e.header, `${path}: footer`);
    }
  } finally { await close(); }
});
