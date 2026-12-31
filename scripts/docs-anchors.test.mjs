// Links to the sources registry, read in the generated pages, without a browser: every
// /sources#x of the docs and of the site lands on an id of the page, nothing links to
// /docs/SOURCES any more, the docs menu opens Sources like its other entries, and the
// old page redirects to the new one keeping the hash.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import vm from 'node:vm';
import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const SITE = join(dirname(fileURLToPath(import.meta.url)), '..');
const read = (path) => readFileSync(join(SITE, path), 'utf8');

const htmlFiles = (dir) => readdirSync(join(SITE, dir), { withFileTypes: true }).flatMap((e) => {
  const path = join(dir, e.name);
  if (e.isDirectory()) return e.name === 'node_modules' || e.name.startsWith('.') ? [] : htmlFiles(path);
  return e.name.endsWith('.html') ? [path] : [];
});
const FILES = htmlFiles('.');
const isFr = (file) => file.startsWith('docs/fr/') || file.startsWith('fr/');
const REDIRECTS = { 'docs/SOURCES.html': ['en', '/sources', 'This page moved to /sources'], 'docs/fr/SOURCES.html': ['fr', '/fr/sources', 'Cette page a été déplacée vers /fr/sources'] };

const ids = (html) => new Set([...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]));
const PAGE_IDS = { '/sources': ids(read('sources.html')), '/fr/sources': ids(read('fr/sources.html')) };
const ORIGIN = '(?:https://perf-sentinel\\.dev)?';

test('every /sources anchor in the docs exists on the page', () => {
  const found = { '/sources': 0, '/fr/sources': 0 };
  for (const file of FILES) {
    for (const [, page, anchor] of read(file).matchAll(new RegExp(`href="${ORIGIN}(/(?:fr/)?sources)#([^"]*)"`, 'g'))) {
      found[page]++;
      assert.equal(page, isFr(file) ? '/fr/sources' : '/sources', `${file}: #${anchor} links the other language`);
      // The same characters on both sides, accents and hyphens included, as the browser compares them.
      assert.ok(PAGE_IDS[page].has(anchor), `${file}: ${page}#${anchor} has no id on the page`);
      assert.equal(anchor, anchor.normalize('NFC'), `${file}: #${anchor} is not in normalized form`);
    }
  }
  assert.ok(found['/sources'] > 10 && found['/fr/sources'] > 10, `links found: ${JSON.stringify(found)}`);
  assert.ok(read('docs/METHODOLOGY.html').includes('href="/sources#schöne-et-al-2021"'), 'an accented key stays accented');
});

test('no link targets /docs/SOURCES, except the redirect pages themselves', () => {
  const old = new RegExp(`(?:href="|<loc>|"u":")${ORIGIN}/docs/(?:fr/)?SOURCES(?:\\.html)?(?:[#?"<])`);
  for (const file of [...FILES, 'sitemap.xml', 'docs/search.json', 'docs/fr/search.json']) {
    if (file in REDIRECTS) continue;
    assert.doesNotMatch(read(file), old, file);
  }
});

test('the docs menu opens Sources like its other entries', () => {
  const docs = FILES.filter((f) => f.startsWith('docs/') && !(f in REDIRECTS));
  assert.ok(docs.length > 50);
  for (const file of docs) {
    const [fr, base, page] = isFr(file) ? ['fr/', '/docs/fr/', '/fr/sources'] : ['', '/docs/', '/sources'];
    // Same attributes as its neighbours, and in the place the entry always had: after Methodology.
    const entry = `<a href="${base}METHODOLOGY" data-active="(?:true|false)">[^<]*</a><a href="${page}" data-active="false">Sources</a><a href="${base}INSTANCE-TYPES" data-active="(?:true|false)">`;
    assert.match(read(file), new RegExp(entry), `${file}: the ${fr ? 'French ' : ''}menu`);
  }
});

test('the old page redirects to the new one and keeps the hash', () => {
  for (const [file, [lang, to, moved]] of Object.entries(REDIRECTS)) {
    const html = read(file);
    assert.ok(html.includes(`<html lang="${lang}">`), file);
    assert.ok(html.includes('<meta name="robots" content="noindex">'), `${file}: noindex`);
    assert.ok(html.includes(`<link rel="canonical" href="${to}">`), `${file}: canonical`);
    // Without JavaScript, a visible link.
    assert.ok(html.includes(`<a href="${to}">${moved}</a>`), `${file}: the link`);
    const [script] = [...html.matchAll(/<script>([^<]*)<\/script>/g)].map((m) => m[1]);
    assert.equal(script, `location.replace('${to}' + location.hash)`, `${file}: one line`);
    // The hash is carried over byte for byte, an accented one and an empty one included.
    for (const hash of ['#schöne-et-al-2021', '#lire-une-entrée', '#jay-et-al-2023', '']) {
      const location = { hash, replace(url) { this.to = url; } };
      vm.runInNewContext(script, { location });
      assert.equal(location.to, to + hash, `${file}: ${hash}`);
    }
  }
});

test('the redirect pages are not in the sitemap, the new pages are', () => {
  const sitemap = read('sitemap.xml');
  for (const loc of ['/sources', '/fr/sources']) assert.ok(sitemap.includes(`<loc>https://perf-sentinel.dev${loc}</loc>`), loc);
  assert.ok(!sitemap.includes('/docs/SOURCES') && !sitemap.includes('/docs/fr/SOURCES'));
  const search = JSON.parse(read('docs/search.json')).find((d) => d.t === 'Sources');
  assert.equal(search?.u, '/sources', 'the docs search still finds the registry');
  assert.equal(JSON.parse(read('docs/fr/search.json')).find((d) => d.t === 'Sources')?.u, '/fr/sources');
});

test('every docs diagram keeps its alternative text and has the variants it names', () => {
  const docs = FILES.filter((f) => /^docs[\\/]/.test(f));
  let seen = 0;
  for (const file of docs) {
    const html = read(file);
    assert.doesNotMatch(html, /&lt;(?:img|picture)\s[^<]*diagrams\/svg/, `${file}: an image tag shown as text`);
    for (const [figure] of html.matchAll(/<figure class="ps-fig">.*?<\/figure>/g)) {
      seen++;
      for (const [img] of figure.matchAll(/<img[^>]*>/g)) assert.match(img, /\salt="[^"]+"/, `${file}: ${img}`);
      // Both themes, or one image for the two.
      const themes = [...figure.matchAll(/data-diagram="(light|dark)"/g)].map((m) => m[1]).join();
      assert.ok(themes === 'light,dark' || (themes === '' && figure.split('<img').length === 2), `${file}: ${figure}`);
      if (figure.includes('/cli-commands')) assert.ok(!figure.includes('_dark.svg'), `${file}: cli-commands has no dark variant`);
    }
  }
  assert.ok(seen > 30, `diagrams found: ${seen}`);
});

test('every page of the sitemap names its own address and its two languages', () => {
  const paths = [...read('sitemap.xml').matchAll(/<loc>https:\/\/perf-sentinel\.dev([^<]*)<\/loc>/g)].map((m) => m[1]);
  assert.ok(paths.length > 90, `pages found: ${paths.length}`);
  const file = (p) => (p.endsWith('/') ? `${p}index.html` : `${p}.html`);
  const alternates = (html) => Object.fromEntries([...html.matchAll(/<link rel="alternate" hreflang="([^"]+)" href="https:\/\/perf-sentinel\.dev([^"]*)">/g)].map((m) => [m[1], m[2]]));
  for (const path of paths) {
    const html = read(file(path));
    const alt = alternates(html);
    assert.deepEqual(Object.keys(alt).sort(), ['en', 'fr', 'x-default'], path);
    // The synoptic serves both languages from one file: ?lang= tells them apart, a canonical would fold them.
    if (path === '/synoptique/') { assert.ok(!html.includes('rel="canonical"'), path); continue; }
    assert.ok(html.includes(`<link rel="canonical" href="https://perf-sentinel.dev${path}">`), `${path}: canonical`);
    assert.equal(alt[html.match(/<html lang="(..)"/)[1]], path, `${path}: its own language`);
    for (const l of ['en', 'fr']) assert.deepEqual(alternates(read(file(alt[l]))), alt, `${path}: the ${l} page answers with the same set`);
  }
});

test('no logo weighs more than 50 KB', () => {
  for (const f of readdirSync(join(SITE, 'assets/logos'))) assert.ok(readFileSync(join(SITE, 'assets/logos', f)).length < 50_000, f);
});

test('the docs search is named, and the docs menu folds without catching the frame script', () => {
  for (const file of FILES.filter((f) => /^docs[\\/]/.test(f) && read(f).includes('id="psSearch"'))) {
    const html = read(file);
    assert.match(html, /<input id="psSearch"[^>]* aria-label="(Search the docs|Rechercher dans la doc)"/, file);
    assert.ok(html.match(/<script>[\s\S]*?<\/script>/)[0].includes('function load('), `${file}: the build lifts its first bare script`);
  }
});
