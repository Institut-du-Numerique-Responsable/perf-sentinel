// Generates the technologies pages, technologies.html and fr/technologies.html,
// and the references pages, references.html and fr/references.html, from the
// engine's site-data, after checking its lab proofs against the lab:
//   node scripts/build-technologies.mjs <engineDir> <labDir> [outDir]
// outDir defaults to the site root. Exits 1 and writes nothing when a proof is
// missing, a family has no destination on the synoptic or a group's logo has no file. The references page needs no script at all. Every technologies row is in the HTML: the page reads without JavaScript, with
// every detail open. With JavaScript, page.css folds the details under html.js
// and assets/technologies/page.js adds the toggles, the search and the filters.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { COPY } from '../assets/technologies/copy.js';
import { escapeHtml as esc, labErrors, level, loadSiteData, localize, teamsSummary } from './technologies-model.mjs';
import { CONTACT_EMAIL, altLinks, page } from './site-chrome.mjs';

const SITE = join(dirname(fileURLToPath(import.meta.url)), '..');
const CONTRIBUTING = 'https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/blob/main/CONTRIBUTING.md#what-to-contribute-by-difficulty';
const LAB_ROOT = 'https://github.com/Institut-du-Numerique-Responsable/perf-sentinel-simulation-lab';
const LAB = `${LAB_ROOT}/tree/main/`;
const ISSUE_FORM = 'https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/issues/new?template=reference.yml';
// Every link that leaves perf-sentinel.dev ends with it, as on the rest of the site.
const EXT = '<span data-arrow="ext" aria-hidden="true"> ↗</span>';
const fill = (text, values) => text.replace(/\{(\w+)\}/g, (_, k) => values[k]);

// Drawings of the mock-up: level signs at the ink of the text, the ringed ones for production.
const SIGN = {
  full: '<circle cx="8" cy="8" r="6.2" fill="currentColor"/>',
  supported: '<circle cx="8" cy="8" r="6.2" fill="none"/><path d="M8 1.8a6.2 6.2 0 0 0 0 12.4z" fill="currentColor"/>',
  generic: '<circle cx="8" cy="8" r="6.2" fill="none"/>',
  none: '<circle cx="8" cy="8" r="2" fill="currentColor"/>',
};
const RING = {
  full: '<circle cx="8" cy="8" r="3.6" fill="currentColor"/>',
  supported: '<circle cx="8" cy="8" r="3.7" fill="none"/><path d="M8 4.3a3.7 3.7 0 0 0 0 7.4z" fill="currentColor"/>',
  generic: '<circle cx="8" cy="8" r="3.7" fill="none"/>',
  none: '<circle cx="8" cy="8" r="1.3" fill="currentColor"/>',
};
const sign = (k, ringed) => `<svg class="lv${ringed ? ' pr' : ''}" viewBox="0 0 16 16" aria-hidden="true">${ringed ? RING[k] + '<circle cx="8" cy="8" r="7.1" fill="none"/>' : SIGN[k]}</svg>`;
const mark = (v, t) => v
  ? `<svg class="mk y" viewBox="0 0 16 16" aria-hidden="true"><path d="M3.2 8.4l3.1 3.1 6.5-7"/></svg><span class="sr">${t.yes}</span>`
  : `<svg class="mk n" viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 8h7"/></svg><span class="sr">${t.no}</span>`;
const PLUS = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3.5v9M3.5 8h9"/></svg>';
const CHEVRON = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5l4.5 4.5L6 12.5"/></svg>';
const SEARCH = '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.6-3.6"/></svg>';
const DIFFICULTY = { low: 'df-f', medium: 'df-m', high: 'df-e' };

// Where the engine handles each family, on the synoptic (/synoptique/): the hash of the
// deep link and the key of COPY.<lang>.synoptic.stages, null for the deployments map.
const SYNOPTIC = {
  frameworks: ['#niveau=core&mode=cli&etage=4', 'detection'],
  databases: ['#niveau=core&mode=cli&etage=1', 'ingestion'],
  brokers: ['#niveau=core&mode=cli&etage=4', 'detection'],
  traces: ['#niveau=core&mode=daemon&etage=1', 'ingestion'],
  clouds: ['#niveau=core&mode=cli&etage=7', 'carbon'],
  energy: ['#niveau=core&mode=cli&etage=6', 'energy'],
  grids: ['#niveau=core&mode=cli&etage=7', 'carbon'],
  ci: ['#niveau=carte&mode=cli', null],
};

// A new family in the data must get an explicit destination: the build stops without one.
function synopticOf(id) {
  if (!Object.hasOwn(SYNOPTIC, id)) throw new Error(`family ${id}: no destination on the synoptic, add it to SYNOPTIC in scripts/build-technologies.mjs`);
  return SYNOPTIC[id];
}

// A group's logo names a file of assets/logos: the build stops on a name that is not a
// plain file name, or with no file behind it.
function logoErrors(families) {
  return families.flatMap((f) => (f.groups ?? []).filter((g) => g.logo).flatMap((g) => {
    if (!/^[a-z0-9-]+$/.test(g.logo)) return [`family ${f.id}, group ${g.id}: logo ${g.logo} is not a file name of assets/logos (a-z, 0-9, -)`];
    if (!existsSync(join(SITE, 'assets', 'logos', `${g.logo}.svg`))) return [`family ${f.id}, group ${g.id}: logo file assets/logos/${g.logo}.svg does not exist`];
    return [];
  }));
}

// A language logo, with its dark twin when assets/logos has one. Decorative: the title follows.
function logo(name) {
  if (!name) return '';
  const src = (n) => `/assets/logos/${esc(n)}.svg`;
  if (!existsSync(join(SITE, 'assets', 'logos', `${name}-dark.svg`))) return `<img src="${src(name)}" alt="">`;
  return `<img data-logo="light" src="${src(name)}" alt=""><img data-logo="dark" src="${src(name + '-dark')}" alt="">`;
}

const month = (yyyyMm, t) => {
  const [y, m] = yyyyMm.split('-');
  return `${t.months[Number(m) - 1]} ${y}`;
};

function since(row, teams) {
  return row.production.map((id) => {
    const team = teams.find((x) => x.id === id);
    if (!team) throw new Error(`row ${row.id}: production team ${id} is not in teams`);
    return team.since;
  }).sort()[0];
}

function rowHtml(family, row, group, teams, t) {
  const k = level(row);
  const prod = row.production?.length > 0;
  const cols = family.criteria.length + 3 + (family.extra_column ? 1 : 0);
  const id = esc(`d-${family.id}-${row.id}`);
  // The family title too: a search for « broker » or « energy » finds the family it names.
  const haystack = [row.name, row.detail, ...(row.aliases ?? []), group?.title, family.title].filter(Boolean).join(' ').toLowerCase();
  const crit = `<div class="crit">${family.criteria.map((c, i) => `<span>${mark(row.criteria[i], t)}${esc(c)}</span>`).join('')}</div>`;
  const note = k === 'full'
    ? fill(t.allMet, { n: family.criteria.length }) + (row.note ? ' ' + esc(row.note) : '')
    : esc(row.note ?? '');
  // A complete row has nothing left to contribute. An unproven row of a family that
  // has a lab criterion points at the lab itself, where its proof would go.
  const labHref = row.lab.length ? LAB + esc(row.lab[0]) : k !== 'full' && family.lab_criterion != null ? LAB_ROOT : null;
  const links = (k !== 'full' ? `<a href="${CONTRIBUTING}">${t.contribute}${EXT}</a>` : '') +
    (labHref ? `<a href="${labHref}">${t.lab}${EXT}</a>` : '') +
    `<a href="${t.referencesHref}">${t.report}</a>`;
  const used = prod
    ? `<p class="pp">${sign(k, true)}${fill(t.usedSince, { since: month(since(row, teams), t), teams: t.teams(row.production.length) })}</p>`
    : '';
  return `<tr class="row" data-h="${esc(haystack)}"${prod ? ' data-prod' : ''}>` +
    `<th scope="row" class="name"><button type="button" aria-controls="${id}"><span class="n">${esc(row.name)}</span>${row.detail && !family.extra_column ? `<small>${esc(row.detail)}</small>` : ''}</button></th>` +
    (family.extra_column ? `<td class="x">${esc(row.detail ?? '')}</td>` : '') +
    `<td class="lvc">${sign(k, prod)}${t.levels[k][0]}${prod ? `<span class="sr">${t.inProduction}</span>` : ''}</td>` +
    row.criteria.map((v) => `<td class="c">${mark(v, t)}</td>`).join('') +
    `<td class="chev">${CHEVRON}</td></tr>` +
    `<tr class="det" id="${id}"><td colspan="${cols}">${crit}<p class="note">${note}</p>${used}<p class="lk">${links}</p></td></tr>`;
}

function familyHtml(family, teams, t) {
  const cols = family.criteria.length + 3 + (family.extra_column ? 1 : 0);
  const head = `<thead><tr><th scope="col">${esc(family.row_header)}</th>` +
    (family.extra_column ? `<th scope="col" class="x">${esc(family.extra_column)}</th>` : '') +
    `<th scope="col" class="lvh">${t.level}</th>` +
    family.criteria.map((c) => `<th scope="col" class="c">${esc(c)}</th>`).join('') +
    `<td></td></tr></thead>`;
  const body = family.groups
    ? family.groups.map((g) => `<tbody><tr class="grp"><th colspan="${cols}" scope="rowgroup"><span>${logo(g.logo)}${esc(g.title)}</span></th></tr>` +
      family.rows.filter((r) => r.group === g.id).map((r) => rowHtml(family, r, g, teams, t)).join('') + '</tbody>').join('')
    : '<tbody>' + family.rows.map((r) => rowHtml(family, r, null, teams, t)).join('') + '</tbody>';
  const [hash, stage] = synopticOf(family.id);
  const syn = `<p class="syn">${t.synoptic.question} <a href="${esc(t.synopticHref + hash)}">${stage ? fill(t.synoptic.stage, { stage: t.synoptic.stages[stage] }) : t.synoptic.map}</a></p>`;
  const add = family.add.map((a) => `<span class="ai"><a href="${CONTRIBUTING}">${PLUS}${esc(a.label)}${EXT}</a><span>${t.difficulty} <b class="${DIFFICULTY[a.difficulty]}">${t.difficulties[a.difficulty]}</b></span></span>`).join('');
  return `<section class="fam" id="${esc(family.id)}"><h2 id="h-${esc(family.id)}"><span class="sw" aria-hidden="true"></span>${esc(family.title)}</h2>${syn}` +
    `<table class="${family.groups ? '' : 'flat'}${family.extra_column ? ' tx' : ''}" aria-labelledby="h-${esc(family.id)}">${head}${body}</table>` +
    (family.after ? `<p class="after">${esc(family.after)}</p>` : '') +
    (add ? `<p class="add">${add}</p>` : '') + '</section>';
}

/** The HTML of <main>: data is loadSiteData's result, provenance { engine, lab, built: Date }. */
export function technologiesMain(data, lang, provenance) {
  const t = COPY[lang];
  const { teams, families } = localize(data.technologies, data.french, lang);
  const d = provenance.built;
  const legend = Object.keys(SIGN).map((k) => `<div><b>${sign(k)}${t.levels[k][0]}</b><span>${t.levels[k][1]}</span></div>`).join('') +
    `<p>${sign('full', true)}<span>${t.ringed}</span></p>`;
  return `<section class="intro"><h1>${t.h1}</h1><p>${t.intro}</p>` +
    `<div class="tools"><div class="search">${SEARCH}<input id="tp-q" type="search" placeholder="${t.placeholder}" aria-label="${t.searchLabel}" autocomplete="off"><kbd aria-hidden="true">/</kbd></div>` +
    `<button id="tp-prod" type="button" aria-pressed="false">${sign('full', true)}${t.production}</button></div>` +
    // Filled by page.js after each search or filter change: hiding rows is not announced.
    `<p class="sr" id="tp-status" role="status" aria-live="polite"></p></section>` +
    `<section class="legend" aria-label="${t.legendLabel}">${legend}</section>` +
    `<nav class="tp-rail" aria-label="${t.railLabel}">${families.map((f) => `<a href="#${esc(f.id)}"><span class="sw"></span><b>${esc(f.title)}</b></a>`).join('')}</nav>` +
    `<div class="fams">${families.map((f) => familyHtml(f, teams, t)).join('')}` +
    `<section class="none" id="tp-none" hidden><h2></h2><p>${t.notFoundText}</p><a href="${CONTRIBUTING}">${t.contribute}${EXT}</a></section>` +
    `<p class="none-prod" id="tp-none-prod" hidden>${t.noneInProduction}</p></div>` +
    `<p class="foot">${fill(t.provenance, { engine: esc(provenance.engine), lab: esc(provenance.lab), date: `${d.getDate()} ${t.months[d.getMonth()]} ${d.getFullYear()}` })}</p>` +
    // When the module cannot run (no module support, or it failed to load), html.js goes and every detail stays open. A parse error is caught by HEAD on load.
    `<script type="module" src="/assets/technologies/page.js" onerror="document.documentElement.classList.remove('js')"></script>` +
    `<script nomodule>document.documentElement.classList.remove('js')</script>`;
}

// A proof's period in months: « septembre 2026 », « juillet à décembre 2026 ».
function months(from, to, t) {
  const [fy, fm] = from.split('-');
  const [ty, tm] = to.split('-');
  const name = (m) => t.months[Number(m) - 1];
  if (fy !== ty) return `${name(fm)} ${fy} ${t.ref.to} ${name(tm)} ${ty}`;
  return fm === tm ? `${name(fm)} ${fy}` : `${name(fm)} ${t.ref.to} ${name(tm)} ${ty}`;
}
const and = (list, word) => (list.length > 1 ? `${list.slice(0, -1).join(', ')} ${word} ${list.at(-1)}` : list[0]);

function referenceHtml(r, t) {
  const { card, report } = r.proofs;
  const lines = [];
  if (card) lines.push(`${t.ref.cardDetail(months(card.period_from, card.period_to, t), esc(r.domain))} <a href="${esc(card.verify_url)}">${t.ref.verify}</a>`);
  if (report) {
    const environments = report.environments ?? [];
    const envs = environments.length ? and(environments.map(esc), t.ref.and) : '';
    lines.push(`${t.ref.reportDetail(months(report.period_from, report.period_to, t), envs, environments.length, report.signed ? t.ref.signed : t.ref.hashed)} <a href="${esc(report.url)}">${t.ref.read}${EXT}</a>`);
  }
  return `<tr class="row"><th scope="row"><b>${esc(r.name)}</b><small>${esc(r.domain)}</small></th><td class="d">${month(r.since, t)}</td>` +
    `<td class="c">${mark(!!card, t)}</td><td class="c">${mark(!!report, t)}</td></tr>` +
    `<tr class="det"><td colspan="4">${lines.map((l) => `<p>${l}</p>`).join('')}</td></tr>`;
}

// The address is written once, in site-chrome.mjs. The message is the one to complete, CRLF line breaks as mail clients expect.
const mailto = (r) => esc(`mailto:${CONTACT_EMAIL}?subject=${encodeURIComponent(r.mailSubject)}&body=${encodeURIComponent(r.mailBody.replaceAll('\n', '\r\n'))}`);

// Proof links become hrefs: only https://, whatever the engine's own data tests let through.
// A proof present without its link would render href="undefined": refused too.
function checkProofLinks(references) {
  for (const r of references) {
    for (const [proof, field] of [['card', 'verify_url'], ['report', 'url']]) {
      if (!r.proofs?.[proof]) continue;
      const href = r.proofs[proof][field];
      if (!String(href ?? '').startsWith('https://')) {
        throw new Error(`reference ${r.id}: proofs.${proof}.${field} is ${href == null ? 'missing' : 'not an https:// address'}`);
      }
    }
  }
}

/** The HTML of <main> of the references page: references is site-data/references.json's list, teams the anonymous teams of technologies.json. */
export function referencesMain(references, teams, lang) {
  checkProofLinks(references);
  const t = COPY[lang];
  const r = t.ref;
  const list = references.length
    ? `<table><thead><tr><th scope="col">${r.org}</th><th scope="col" class="d">${r.since}</th><th scope="col" class="c">${r.card}</th><th scope="col" class="c">${r.report}</th></tr></thead>` +
      `<tbody>${references.map((x) => referenceHtml(x, t)).join('')}</tbody></table>`
    : `<div class="empty"><p>${r.empty}</p><p>${r.emptyText}</p><a class="btn" data-plain href="#figurer">${r.ask}</a></div>`;
  const { count, since } = teamsSummary({ teams });
  const anon = count
    ? `<p class="anon">${sign('full', true)}<span>${r.anon(count, month(since, t))} <a href="${r.technologiesHref}">${r.anonLink(count)}</a></span></p>`
    : '';
  return `<section class="intro"><h1>${r.h1}</h1><p>${r.intro}</p></section>` +
    `<section id="liste"><h2>${r.orgs}</h2>${list}${anon}</section>` +
    `<section id="figurer"><h2>${r.join}</h2><ol class="steps">${r.steps.map(([b, s]) => `<li><b>${b}</b><span>${s}</span></li>`).join('')}</ol>` +
    `<a class="btn" data-plain href="${ISSUE_FORM}">${r.ask}${EXT}</a><p class="limit">${r.anonymous(mailto(r))}</p></section>` +
    `<section><h2>${r.proofs}</h2><dl class="proofs"><div><dt>${r.card}</dt><dd>${r.cardProof}</dd></div><div><dt>${r.report}</dt><dd>${r.reportProof}</dd></div><div><dt>${r.unnamed}</dt><dd>${r.unnamedProof}</dd></div></dl>` +
    `<p class="limit">${r.limit}</p></section>`;
}

// The js class lands before the body paints, so page.css folds the details without a flash.
// It goes on load unless page.js set tpReady: a module that fails to parse fires no onerror.
const HEAD = '<link rel="stylesheet" href="/assets/technologies/page.css"><script>(function(h){h.classList.add(\'js\');addEventListener(\'load\',function(){if(!h.dataset.tpReady)h.classList.remove(\'js\')})})(document.documentElement)</script>';
// The English page follows a stored French choice, never the browser language, as the home page does; the French one never redirects.
const redirect = (fr) => `<script>(function(){var l=null;try{l=localStorage.getItem('ps-lang')}catch(e){}if(l==='fr')location.replace('${fr}'+location.hash);})();</script>`;
const TECH_PATH = { en: '/technologies', fr: '/fr/technologies' };
const REF_HEAD = '<link rel="stylesheet" href="/assets/technologies/page.css">';

/** The whole references page, as written by the build. */
export function referencesPage(references, teams, lang) {
  const [other, head] = lang === 'en' ? ['/fr/references', REF_HEAD + redirect('/fr/references')] : ['/references', REF_HEAD];
  return page(lang, other, COPY[lang].ref.title, COPY[lang].ref.desc, referencesMain(references, teams, lang), { head: altLinks(lang, { en: '/references', fr: '/fr/references' }) + head, mainClass: 'rp' });
}

function main([engineDir, labDir, outDir = SITE]) {
  if (!engineDir || !labDir) {
    console.error('usage: node scripts/build-technologies.mjs <engineDir> <labDir> [outDir]');
    process.exit(2);
  }
  const data = loadSiteData(engineDir);
  const errors = labErrors(data.technologies, labDir);
  try {
    for (const { id } of data.technologies.families) synopticOf(id);
  } catch (e) {
    errors.push(e.message);
  }
  errors.push(...logoErrors(data.technologies.families));
  if (errors.length) {
    console.error(`build-technologies: no page written\n${errors.join('\n')}`);
    process.exit(1);
  }
  // Built before anything is written: a bad proof link stops the build like a missing lab proof.
  let references;
  try {
    references = ['en', 'fr'].map((lang) => referencesPage(data.references.references, data.technologies.teams, lang));
  } catch (e) {
    console.error(`build-technologies: no page written\n${e.message}`);
    process.exit(1);
  }
  const engine = readFileSync(join(engineDir, 'Cargo.toml'), 'utf8').match(/\[workspace\.package\][^[]*?^version\s*=\s*"([^"]+)"/m)?.[1];
  if (!engine) throw new Error(`no [workspace.package].version in ${join(engineDir, 'Cargo.toml')}`);
  const lab = execFileSync('git', ['-C', labDir, 'rev-parse', '--short', 'HEAD'], { encoding: 'utf8' }).trim();
  const provenance = { engine, lab, built: new Date() };
  // All four pages exist before the first write: a page that throws leaves nothing written.
  const pages = {
    'technologies.html': page('en', '/fr/technologies', COPY.en.title, COPY.en.desc, technologiesMain(data, 'en', provenance), { head: altLinks('en', TECH_PATH) + HEAD + redirect('/fr/technologies'), mainClass: 'tp' }),
    'fr/technologies.html': page('fr', '/technologies', COPY.fr.title, COPY.fr.desc, technologiesMain(data, 'fr', provenance), { head: altLinks('fr', TECH_PATH) + HEAD, mainClass: 'tp' }),
    'references.html': references[0],
    'fr/references.html': references[1],
  };
  mkdirSync(join(outDir, 'fr'), { recursive: true });
  for (const [path, html] of Object.entries(pages)) writeFileSync(join(outDir, path), html);
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2));
