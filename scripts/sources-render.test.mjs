// Render tests of the sources page, without a browser: sourcesMain and sourcesPage on
// the registry fixtures (scripts/fixtures/sources), read as the HTML a reader without
// JavaScript gets. The browser behaviour is in sources-page.test.mjs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { escapeHtml, legacySlug, loadRegistry, parseRegistries, slug } from './sources-model.mjs';
import { assertSafe, sourcesMain, sourcesPage } from './build-sources.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const FIXTURES = join(HERE, 'fixtures/sources');
const EN = readFileSync(join(FIXTURES, 'SOURCES.md'), 'utf8');
const FR = readFileSync(join(FIXTURES, 'SOURCES-FR.md'), 'utf8');
const REGISTRY = parseRegistries(EN, FR);
const LANGS = ['en', 'fr'];
const MAIN = Object.fromEntries(LANGS.map((lang) => [lang, sourcesMain(REGISTRY, lang)]));

const occurrences = (html, needle) => html.split(needle).length - 1;
// The HTML of one element, from its opening tag to the next sibling of the same kind.
const block = (html, open, next) => {
  const i = html.indexOf(open);
  assert.ok(i >= 0, `${open} is in the page`);
  const j = html.indexOf(next, i + open.length);
  return html.slice(i, j < 0 ? undefined : j);
};
const panelOf = (html, f) => block(html, `<section class="panel" id="figure-${escapeHtml(slug(f.ident))}"`, '<section class="panel"');
const entryOf = (html, e) => block(html, `<details class="e" id="${escapeHtml(e.key)}"`, '</details>');

test('every entry has its anchor', () => {
  for (const lang of LANGS) {
    for (const e of REGISTRY[lang].entries) {
      assert.equal(occurrences(MAIN[lang], ` id="${escapeHtml(e.key)}"`), 1, `${lang} ${e.key}`);
    }
  }
  assert.ok(MAIN.en.includes(' id="schöne-et-al-2021"'), 'an accented key stays accented, as the docs link it');
});

test('the sections come in the order of the spec, each with its id', () => {
  for (const lang of LANGS) {
    const at = ['overview', 'not-claimed', 'by-figure', 'all-sources', 'figures', 'corrections', 'propose'].map((id) => MAIN[lang].indexOf(`<section id="${id}"`));
    assert.ok(at.every((i) => i >= 0), `${lang}: ${at}`);
    assert.deepEqual([...at].sort((a, b) => a - b), at, `${lang}: in order`);
  }
});

test('no-js shows every figure panel', () => {
  for (const lang of LANGS) {
    const t = lang === 'en' ? 'Sources that do not support this figure' : 'Sources qui ne soutiennent pas ce chiffre';
    for (const f of REGISTRY[lang].figures) {
      const p = panelOf(MAIN[lang], f);
      assert.equal(p.includes(`<div class="nsb"><h4 class="no">${t}</h4>`), f.notSupportedBy.length > 0, `${lang} ${f.ident}`);
      for (const k of f.notSupportedBy) assert.ok(p.includes(`href="#${escapeHtml(k)}"`), `${lang} ${f.ident} names ${k}`);
      for (const k of f.restsOn) assert.ok(p.includes(`href="#${escapeHtml(k)}"`), `${lang} ${f.ident} rests on ${k}`);
    }
    // Nothing hides a panel or an entry in the HTML: only page.css under html.js does.
    assert.ok(!/<section class="panel[^"]*"[^>]* hidden/.test(MAIN[lang]));
    assert.equal((MAIN[lang].match(/<details class="e" [^>]* open>/g) ?? []).length, REGISTRY[lang].entries.length, 'every entry open');
  }
});

test('status is written in text', () => {
  for (const lang of LANGS) {
    for (const e of REGISTRY[lang].entries) {
      const summary = block(entryOf(MAIN[lang], e), '<summary>', '</summary>');
      assert.ok(summary.includes(`<span class="lb">${escapeHtml(e.status)}</span>`), `${lang} ${e.key}: ${e.status}`);
      assert.match(summary, /<svg class="sm sm-\w+"/, 'beside its shape');
    }
  }
});

test('every entry shows its verbatim Read line next to its level', () => {
  for (const lang of LANGS) {
    for (const e of REGISTRY[lang].entries) {
      const read = block(entryOf(MAIN[lang], e), '<div class="f-read">', '</div>');
      assert.match(read, /<span class="lvl">/);
      assert.ok(read.includes('<span class="rd">'), `${lang} ${e.key}`);
    }
  }
});

test('figure without grounds says so', () => {
  for (const [lang, words] of [['en', 'No source'], ['fr', 'Aucune source']]) {
    const bare = REGISTRY[lang].figures.filter((f) => !f.restsOn.length);
    assert.ok(bare.length, 'the fixture has figures with no ground');
    for (const f of bare) {
      const p = panelOf(MAIN[lang], f);
      assert.ok(p.includes(`<p class="empty">${words}`), `${lang} ${f.ident}`);
      assert.ok(!p.includes('<h4>'), 'no empty "rests on" list');
    }
    // SQL_*_COEFF: no source, yet sources that do not support it.
    const sql = REGISTRY[lang].figures.find((f) => f.ident.startsWith('SQL_SELECT_COEFF'));
    assert.ok(panelOf(MAIN[lang], sql).includes('<div class="nsb">'));
  }
});

test('not checked by CI is shown', () => {
  for (const [lang, words] of [['en', 'not checked by CI'], ['fr', 'non vérifié par la CI']]) {
    const unchecked = REGISTRY[lang].figures.filter((f) => !f.ciChecked);
    assert.ok(unchecked.length, 'the fixture has unchecked figures');
    for (const f of REGISTRY[lang].figures) {
      assert.equal(panelOf(MAIN[lang], f).includes(`<span class="lb">${words}</span>`), !f.ciChecked, `${lang} ${f.ident}`);
    }
  }
});

test('canonical and hreflang', () => {
  const en = sourcesPage(REGISTRY, 'en');
  const fr = sourcesPage(REGISTRY, 'fr');
  assert.ok(en.includes('<link rel="canonical" href="https://perf-sentinel.dev/sources">'));
  assert.ok(fr.includes('<link rel="canonical" href="https://perf-sentinel.dev/fr/sources">'));
  for (const html of [en, fr]) {
    assert.ok(html.includes('<link rel="alternate" hreflang="fr" href="https://perf-sentinel.dev/fr/sources">'));
    assert.ok(html.includes('<link rel="alternate" hreflang="en" href="https://perf-sentinel.dev/sources">'));
  }
  assert.match(en, /<html lang="en">/);
  assert.match(fr, /<html lang="fr">/);
  assert.ok(en.includes("location.replace('/fr/sources'+location.hash)"), 'the English page follows a French reader');
  assert.ok(!fr.includes('location.replace('), 'the French page never redirects');
});

test('every in-page link has its target', () => {
  for (const lang of LANGS) {
    const ids = new Set([...MAIN[lang].matchAll(/ id="([^"]+)"/g)].map((m) => m[1]));
    for (const [, href] of MAIN[lang].matchAll(/href="#([^"]*)"/g)) assert.ok(ids.has(href), `${lang} #${href}`);
  }
});

// Every anchor the old /docs/SOURCES page carried: the slug of each heading of the
// registry (outside the indented template), the one it had before "_" stayed in ids, and
// each <a id>.
const registryAnchors = (text) => [
  ...[...text.matchAll(/^#{1,3} (.+?)\s*$/gm)].flatMap((m) => [slug(m[1]), legacySlug(m[1])]),
  ...[...text.matchAll(/<a id="([^"]+)"><\/a>/g)].map((m) => m[1]),
];
const pageIds = (html) => new Set([...html.matchAll(/ id="([^"]+)"/g)].map((m) => escapeHtml(m[1]) && m[1]));
function assertAnchors(texts, registry) {
  for (const lang of LANGS) {
    const ids = pageIds(sourcesMain(registry, lang));
    const anchors = registryAnchors(texts[lang]);
    assert.ok(anchors.length > 20, `${lang}: ${anchors.length} anchors read`);
    const missing = anchors.filter((a) => !ids.has(a));
    assert.deepEqual(missing, [], `${lang}: anchors of the registry missing on the page`);
  }
}

test('every heading and anchor of the registry lands on the page', () => {
  assertAnchors({ en: EN, fr: FR }, REGISTRY);
});

test('every heading and anchor of the real registry lands on the page', { skip: !process.env.ENGINE_DIR && 'ENGINE_DIR is not set' }, () => {
  const dir = process.env.ENGINE_DIR;
  assertAnchors({ en: readFileSync(join(dir, 'docs/SOURCES.md'), 'utf8'), fr: readFileSync(join(dir, 'docs/FR/SOURCES-FR.md'), 'utf8') }, loadRegistry(dir));
});

test('an entry keeps the id its heading had before "_" stayed in ids', () => {
  assert.equal(legacySlug('SPECpower_ssj2008 results'), 'specpowerssj2008-results');
  assert.equal(slug('SPECpower_ssj2008 results'), 'specpower_ssj2008-results');
  assert.equal(legacySlug('Khan et al. 2018'), 'khan-et-al-2018', 'the same when no "_" is dropped');
  const renamed = parseRegistries(edit(EN, '### Ruch 2025', '### SPECpower_ssj2008 results'), edit(FR, '### Ruch 2025', '### SPECpower_ssj2008 results'));
  for (const lang of LANGS) {
    const html = sourcesMain(renamed, lang);
    assert.equal(occurrences(html, ' id="specpowerssj2008-results"'), 1, lang);
    assert.ok(block(html, '<details class="e" id="specpower_ssj2008-results"', '</details>').includes(' id="specpowerssj2008-results"'), `${lang} inside its entry`);
    assert.ok(!MAIN[lang].includes('class="alias"></span><dl'), 'an entry that lost nothing has no alias');
  }
});

test('every id of the page is unique', () => {
  for (const lang of LANGS) {
    const all = [...MAIN[lang].matchAll(/ id="([^"]+)"/g)].map((m) => m[1]);
    assert.deepEqual(all.filter((id, i) => all.indexOf(id) !== i), [], lang);
  }
});

test('every id of the real page is unique', { skip: !process.env.ENGINE_DIR && 'ENGINE_DIR is not set' }, () => {
  const registry = loadRegistry(process.env.ENGINE_DIR);
  for (const lang of LANGS) {
    const all = [...sourcesMain(registry, lang).matchAll(/ id="([^"]+)"/g)].map((m) => m[1]);
    assert.deepEqual(all.filter((id, i) => all.indexOf(id) !== i), [], lang);
  }
});

test('how to read an entry is shown, its tables and its template verbatim', () => {
  for (const [lang, id, template] of [['en', 'how-to-read-an-entry', '- **Citation:** &lt;authors&gt;'], ['fr', 'lire-une-entrée', '- **Référence :** &lt;auteurs&gt;']]) {
    const sec = block(MAIN[lang], `<h3 id="${id}">`, '<h3 ');
    for (const e of REGISTRY[lang].entries) assert.ok(sec.replaceAll('&#39;', "'").includes(`<td>${e.status}</td>`), `${lang} status ${e.status}`);
    assert.equal(occurrences(sec, '<table'), 2, 'the status table and the read-level table');
    assert.ok(sec.includes('<pre class="tpl"><code>### Khan et al. 2018'), `${lang} template`);
    assert.ok(sec.includes(template), `${lang} template line`);
    assert.ok(MAIN[lang].indexOf(`<h3 id="${id}">`) < MAIN[lang].indexOf(`<h3 id="${lang === 'en' ? 'how-to-add-a-source' : 'ajouter-une-source'}">`), 'before how to add');
  }
});

test('a multi-ident figure answers to each of its idents', () => {
  for (const lang of LANGS) {
    const multi = REGISTRY[lang].figures.filter((f) => f.ident.includes(', '));
    assert.ok(multi.length);
    for (const f of multi) {
      const p = panelOf(MAIN[lang], f);
      for (const ident of f.ident.split(', ')) assert.equal(occurrences(MAIN[lang], ` id="figure-${escapeHtml(slug(ident))}"`), 1, `${lang} ${ident}`);
      for (const ident of f.ident.split(', ')) assert.ok(p.includes(` id="figure-${escapeHtml(slug(ident))}"`), `${lang} ${ident} inside its panel`);
    }
  }
});

test('the no-source note is for judgements only, and a sourced figure must rest on an entry', () => {
  const clone = structuredClone(REGISTRY);
  const sourced = clone.en.figures.find((f) => f.kind === 'sourced');
  sourced.restsOn = [];
  assert.throws(() => sourcesMain(clone, 'en'), new RegExp(`figure ${sourced.ident.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}: sourced but rests on no entry`));
  for (const f of REGISTRY.en.figures) assert.equal(panelOf(MAIN.en, f).includes('<p class="empty">'), !f.restsOn.length && f.kind === 'judgement', f.ident);
});

test('figure anchors are unique, aliases included', () => {
  const clone = structuredClone(REGISTRY);
  clone.en.figures.push({ ...clone.en.figures.find((f) => f.ident === 'K_E_RAPL'), ident: 'k_e_rapl' });
  assert.throws(() => sourcesMain(clone, 'en'), /duplicate figure anchor figure-k_e_rapl/);
});

test('a bare URL in a citation becomes an outgoing link', () => {
  const ember = entryOf(MAIN.en, REGISTRY.en.entries.find((e) => e.key === 'ember-2025'));
  assert.match(ember, /<a href="https:\/\/ember-energy\.org\/data\/" target="_blank" rel="noopener">ember-energy\.org\/data\/<span data-arrow="ext"/);
});

test('the markup whitelist refuses a protocol-relative link', () => {
  assert.throws(() => assertSafe('<a href="//evil.example/x">x</a>', 'test'), /unexpected markup/);
  // Browsers read "/\\" as "//": it too would leave the site.
  assert.throws(() => assertSafe('<a href="/\\evil.example/x">x</a>', 'test'), /unexpected markup/);
  assert.equal(assertSafe('<a href="/docs/ENERGY#x">x</a>', 'test'), '<a href="/docs/ENERGY#x">x</a>');
});

test('links leave the docs form: other docs to /docs, external ones marked', () => {
  for (const lang of LANGS) {
    assert.ok(!MAIN[lang].includes('data-doc='), 'no mdrender in-docs link left');
    assert.ok(MAIN[lang].includes(`href="/docs/${lang === 'fr' ? 'fr/' : ''}ENERGY#sources"`));
    for (const [a] of MAIN[lang].matchAll(/<a href="https?:[^>]*>[\s\S]*?<\/a>/g)) {
      assert.match(a, /target="_blank" rel="noopener"/, a);
      assert.ok(a.includes('data-arrow="ext"'), a);
    }
  }
  assert.ok(MAIN.en.includes('<a href="https://doi.org/10.1109/'), 'a DOI links to its resolver');
});

test('each entry reports an error with its key', () => {
  for (const lang of LANGS) {
    for (const e of REGISTRY[lang].entries) {
      const href = `https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/issues/new?title=Sources:%20${encodeURIComponent(e.key)}`;
      const entry = entryOf(MAIN[lang], e);
      assert.ok(entry.includes(`href="${escapeHtml(href)}"`), `${lang} ${e.key}`);
      assert.ok(entry.includes(`<a class="perma" href="#${escapeHtml(e.key)}"`));
    }
  }
  assert.ok(MAIN.en.includes('Report an error in this entry'));
  assert.ok(MAIN.fr.includes('Signaler une erreur dans cette entrée'));
});

test('the domain bars say they count sources, with a table view', () => {
  const dv = (html) => block(html, '<details class="dv">', '<section id="not-claimed"');
  assert.ok(dv(MAIN.en).includes('counts sources, not how strong they are'));
  assert.ok(dv(MAIN.fr).includes('compte des sources, pas leur solidité'));
  for (const lang of LANGS) {
    assert.ok(dv(MAIN[lang]).includes('<details class="tv">'), `${lang} table view`);
    assert.equal(occurrences(dv(MAIN[lang]), '<tr><th scope="row">'), REGISTRY[lang].domains.length);
  }
  assert.ok(MAIN.en.includes('<summary><svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5l4.5 4.5L6 12.5"/></svg>View by domain</summary>'));
  // A one-source segment shows no count: a visible legend names each family by its shape.
  for (const [lang, names] of [['en', ['Peer-reviewed', 'Datasets', 'Industry and tool documentation', 'Standards and guidance', 'Preprints and theses']], ['fr', ['Évalué par des pairs', 'Jeux de données', 'Documentation industrielle et d’outils', 'Normes et guides', 'Préprints et thèses']]]) {
    const legend = block(dv(MAIN[lang]), '<ul class="legend">', '</ul>');
    for (const n of names) assert.ok(legend.includes(n), `${lang} ${n}`);
    assert.equal(occurrences(legend, '<svg class="sm sm-'), 5);
  }
  assert.ok(MAIN.fr.includes('Vue par domaine</summary>'));
});

test('the count, the empty state and its clear button are written', () => {
  assert.ok(MAIN.en.includes('data-text="{n} of {total} sources shown"'));
  assert.ok(MAIN.fr.includes('data-text="{n} sources sur {total} affichées"'));
  assert.ok(MAIN.en.includes('>Clear the search and filters</button>'));
  assert.ok(MAIN.fr.includes('>Effacer la recherche et les filtres</button>'));
  for (const lang of LANGS) assert.equal(occurrences(MAIN[lang], 'aria-pressed="false"'), REGISTRY[lang].domains.filter((d) => d.keys.length).length + 5 + 5);
});

test('raw registry text is escaped, and markup outside the few registry tags stops the build', () => {
  const evil = edit(EN, '- **Establishes:** Performance and energy', '- **Establishes:** [x](https://a"onmouseover="alert(1)) Performance and energy');
  assert.throws(() => sourcesMain(parseRegistries(evil, FR), 'en'), /unexpected markup/);
  const title = edit(EN, '### Ruch 2025', '### Ruch <b>2025</b>');
  const html = sourcesMain(parseRegistries(title, FR.replace('### Ruch 2025', '### Ruch <b>2025</b>')), 'en');
  assert.ok(!html.includes('<b>2025</b>'));
  assert.ok(html.includes('Ruch &lt;b&gt;2025&lt;/b&gt;'));
});

test('a registry section the page quotes cannot come back empty', () => {
  const quoted = { intro: 'Scientific sources', howToRead: 'How to read an entry', howToAdd: 'How to add a source', notClaimed: 'What Perf Sentinel does not claim to know', figures: 'Figures', corrections: 'Corrections' };
  const quotedFr = { intro: 'Sources scientifiques', howToRead: 'Lire une entrée', howToAdd: 'Ajouter une source', notClaimed: 'Ce que Perf Sentinel ne prétend pas savoir', figures: 'Chiffres', corrections: 'Corrections' };
  for (const [lang, names, file] of [['en', quoted, 'docs/SOURCES.md'], ['fr', quotedFr, 'docs/FR/SOURCES-FR.md']]) {
    for (const [key, heading] of Object.entries(names)) {
      const clone = structuredClone(REGISTRY);
      clone[lang].prose[key] = [];
      assert.throws(() => sourcesMain(clone, lang), (e) => e.message.includes(file) && e.message.includes(`no text under "${heading}"`), `${lang} ${key}`);
      assert.throws(() => sourcesPage(clone, lang), /no text under/, `${lang} ${key}: the whole page too`);
    }
  }
});

test('the build writes both pages, or nothing on a registry problem', (t) => {
  const root = mkdtempSync(join(tmpdir(), 'sources-build-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const engine = join(root, 'engine');
  const out = join(root, 'out');
  mkdirSync(join(engine, 'docs/FR'), { recursive: true });
  mkdirSync(out);
  writeFileSync(join(engine, 'docs/SOURCES.md'), EN);
  writeFileSync(join(engine, 'docs/FR/SOURCES-FR.md'), FR.replace('**Statut :** atelier à comité de lecture', '**Statut :** atelier relu'));
  const run = () => spawnSync(process.execPath, [join(HERE, 'build-sources.mjs'), engine, out], { encoding: 'utf8' });
  const bad = run();
  assert.equal(bad.status, 1);
  assert.match(bad.stderr, /no page written[\s\S]*'atelier relu' is not in the closed list \(FR\)/);
  assert.ok(!existsSync(join(out, 'sources.html')) && !existsSync(join(out, 'fr/sources.html')));
  writeFileSync(join(engine, 'docs/FR/SOURCES-FR.md'), FR);
  assert.equal(run().status, 0);
  assert.ok(readFileSync(join(out, 'sources.html'), 'utf8').includes('<main class="sp"'));
  assert.ok(readFileSync(join(out, 'fr/sources.html'), 'utf8').includes('<html lang="fr">'));
});

test('a registry with an empty prose section writes no page', (t) => {
  const root = mkdtempSync(join(tmpdir(), 'sources-build-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const engine = join(root, 'engine');
  const out = join(root, 'out');
  mkdirSync(join(engine, 'docs/FR'), { recursive: true });
  mkdirSync(out);
  const steps = /^1\. Add the entry under its domain[\s\S]*?(?=\n## )/m.exec(EN)[0];
  writeFileSync(join(engine, 'docs/SOURCES.md'), edit(EN, steps, ''));
  writeFileSync(join(engine, 'docs/FR/SOURCES-FR.md'), FR);
  const run = spawnSync(process.execPath, [join(HERE, 'build-sources.mjs'), engine, out], { encoding: 'utf8' });
  assert.equal(run.status, 1);
  assert.match(run.stderr, /no page written[\s\S]*docs\/SOURCES\.md: no text under "How to add a source"/);
  assert.ok(!existsSync(join(out, 'sources.html')) && !existsSync(join(out, 'fr/sources.html')));
});

function edit(text, from, to) {
  assert.equal(text.split(from).length, 2, `'${from}' must occur once`);
  return text.replace(from, to);
}

test('the contents list ships open, every link resolving to an id of the page', () => {
  for (const [lang, label] of [['en', 'On this page'], ['fr', 'Sur cette page']]) {
    const toc = block(MAIN[lang], '<details class="toc" id="toc" open>', '</details>');
    assert.ok(toc.includes(`<nav aria-label="${label}"><ol>`), `${lang}: a plain list of links without JavaScript`);
    const hrefs = [...toc.matchAll(/<a href="#([^"]+)"/g)].map((m) => m[1]);
    assert.equal(hrefs.length, 7 + REGISTRY[lang].domains.length, `${lang}: the seven sections and the domains`);
    for (const id of hrefs) assert.equal(occurrences(MAIN[lang], ` id="${id}"`), 1, `${lang} #${id}`);
    assert.ok(MAIN[lang].indexOf('<section class="intro">') < MAIN[lang].indexOf('<details class="toc"'), `${lang}: under the intro`);
  }
});

test('the figures and propose headings read as their contents labels, every id and alias staying put', () => {
  const labels = { en: { figures: 'All figures', propose: 'Read and propose a source' }, fr: { figures: 'Tous les chiffres', propose: 'Lire et proposer une source' } };
  const aliases = { en: ['judgement-factors', 'how-to-read-an-entry'], fr: ['facteurs-de-jugement', 'chiffres', 'lire-une-entrée'] };
  for (const lang of LANGS) {
    const toc = block(MAIN[lang], '<details class="toc" id="toc" open>', '</details>');
    for (const id of ['figures', 'propose']) {
      assert.ok(toc.includes(`<a href="#${id}">${labels[lang][id]}</a>`), `${lang} #${id}: the contents label`);
      assert.ok(MAIN[lang].includes(`<section id="${id}" class="bsec" aria-labelledby="h-${id}">`), `${lang} #${id}: the section id`);
      assert.equal(occurrences(MAIN[lang], `<h2 id="h-${id}">${labels[lang][id]}</h2>`), 1, `${lang} #${id}: the same words as its heading`);
    }
    for (const alias of aliases[lang]) assert.equal(occurrences(MAIN[lang], ` id="${alias}"`), 1, `${lang} #${alias}`);
  }
});

test('the template has its caption and a labelled copy button, the figures table one link per constant', () => {
  for (const [lang, caption, label] of [['en', 'Markdown template for an entry, to copy into <code>docs/SOURCES.md</code>', 'Copy'],
    ['fr', 'Modèle d’entrée en Markdown, à recopier dans <code>docs/FR/SOURCES-FR.md</code>', 'Copier']]) {
    const fig = block(MAIN[lang], '<figure class="tplf">', '</figure>');
    assert.ok(fig.includes(`<span id="tpl-cap">${caption}</span>`), `${lang} caption`);
    assert.match(fig, new RegExp(`<button type="button" class="copy" id="tpl-copy" aria-describedby="tpl-cap"[^>]* hidden><svg[^>]*>.*?</svg><span>${label}</span></button>`), `${lang} button`);
    assert.ok(fig.includes('<p class="sr" id="tpl-msg" role="status"></p>'), `${lang} live message`);
    const sql = REGISTRY[lang].figures.find((f) => f.ident.startsWith('SQL_SELECT_COEFF'));
    const row = block(MAIN[lang], `href="#figure-${escapeHtml(slug(sql.ident.split(', ')[0]))}"`, '</tr>');
    for (const ident of sql.ident.split(', ').slice(1)) assert.ok(row.includes(`<a class="idc" href="#figure-${escapeHtml(slug(ident))}" data-plain><code>${ident}</code></a>`), `${lang} ${ident}`);
  }
});

test('a folded entry shows no raw Markdown link in its title', () => {
  const e = REGISTRY.en.entries[0];
  const citation = 'Public figures, 2010 to 2026. Each operator: [design 05, rates](design/05-X.md#rates).';
  const html = sourcesMain({ ...REGISTRY, en: { ...REGISTRY.en, entries: [{ ...e, citation }, ...REGISTRY.en.entries.slice(1)] } }, 'en');
  assert.ok(entryOf(html, e).includes('<span class="tt">2010 to 2026. Each operator: design 05, rates</span>'));
});

test('a folded entry says what was read under its level, unless the level already does', () => {
  const summary = (lang, key) => new RegExp(`<details class="e" id="${key}"[\\s\\S]*?</summary>`).exec(sourcesMain(REGISTRY, lang))[0];
  assert.match(summary('fr', 'guan-et-al-2023'), /<span class="r">[\s\S]*Quelques sections<span class="lu"><b>Lu\u00a0:<\/b> section 2 et figure 1\.<\/span>/);
  assert.match(summary('en', 'guan-et-al-2023'), /<span class="lu"><b>Read:<\/b> section 2 and figure 1\./);
  assert.doesNotMatch(summary('en', 'raffin-et-al-2025'), /class="lu"/); // "Abstract only" says it
  assert.doesNotMatch(summary('en', 'hackenberg-et-al-2015'), /class="lu"/); // full text has no Parts read line
});

test('an open entry lists the parts read and not read after its Read line', () => {
  const html = sourcesMain(REGISTRY, 'en');
  const entry = /<details class="e" id="guan-et-al-2023"[\s\S]*?<\/details>/.exec(html)[0];
  assert.ok(entry.indexOf('<dt>Read</dt>') < entry.indexOf('<dt>Parts read</dt>'));
  assert.ok(entry.indexOf('<dt>Parts read</dt>') < entry.indexOf('<dt>Not read</dt>'));
  assert.ok(entry.indexOf('<dt>Not read</dt>') < entry.indexOf('<dt>Establishes</dt>'));
});

test('a figure panel repeats what was read of the source it rests on', () => {
  const f = REGISTRY.en.figures.find((x) => x.ident === 'CARBON_TABLE_VINTAGE');
  assert.match(panelOf(MAIN.en, f), /<a href="#ember-2025">[\s\S]*?<span class="lu"><b>Read:<\/b> the <code[^>]*>emissions_intensity_/);
});
