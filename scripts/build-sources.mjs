// Generates the scientific sources pages, sources.html and fr/sources.html, from
// the engine's registry (docs/SOURCES.md and docs/FR/SOURCES-FR.md):
//   node scripts/build-sources.mjs <engineDir> [outDir]
// outDir defaults to the site root. Exits 1 and writes nothing when the registry
// has a problem (sources-model.mjs lists them all) or a field renders to markup
// outside the few tags the registry can produce. The page says nothing the
// registry does not: every claim is a field, a cell or a paragraph of it, and the
// site only adds labels, counts and the status families. Every entry and every
// figure panel is in the HTML: the page reads without JavaScript, every entry
// open and every panel in sequence. With JavaScript, page.css folds the entries
// under html.js and assets/sources/page.js adds the figure picker, the search
// and the filters.
import { mkdirSync, renameSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { escapeHtml as esc, legacySlug, loadRegistry, slug, statusFamily } from './sources-model.mjs';
import { EXT, page } from './site-chrome.mjs';

const SITE = join(dirname(fileURLToPath(import.meta.url)), '..');
const ORIGIN = 'https://perf-sentinel.dev';
const REPO = 'https://github.com/Institut-du-Numerique-Responsable/perf-sentinel';
const PATH = { en: '/sources', fr: '/fr/sources' };
const REGISTRY_FILE = { en: 'docs/SOURCES.md', fr: 'docs/FR/SOURCES-FR.md' };
const fill = (text, values) => text.replace(/\{(\w+)\}/g, (_, k) => values[k]);
const NB = ' '; // before « : » and inside guillemets
const NN = ' '; // before « ; ? ! »

// The status families, in the order the palette was validated in (dataviz, light and dark).
const FAMILIES = ['peer', 'data', 'industry', 'standards', 'preprint'];
const STATUS_ORDER = ['peer-reviewed journal', 'peer-reviewed conference', 'peer-reviewed workshop', 'dataset', 'industry report', 'tool documentation',
  'standard or specification', 'institutional guidance', 'preprint, not peer-reviewed', 'thesis'];
// The read levels of the registry's closed list, with the short key the filters use.
const LEVELS = [['full text', 'full'], ['some sections', 'part'], ['abstract only', 'abs'], ['via', 'via'], ['page checked', 'page']];
const LEVEL_KEY = Object.fromEntries(LEVELS);
const TERMS = ['E', 'network', 'I', 'PUE', 'M', 'model', 'detection'];

const COPY = {
  en: {
    title: 'Scientific sources',
    desc: 'Every figure of Perf Sentinel with the sources behind it, what each source establishes and what it does not support.',
    h1: 'Scientific sources',
    overview: 'Overview',
    band: (c, domains) => [
      [c.total, `sources in ${domains} domains`],
      [c.byFamily.peer, 'peer-reviewed'],
      [c.judgement + c.sourced, 'figures of the engine'],
      [c.judgement, 'set by judgement'],
      [c.sourced, 'taken from a source'],
    ],
    statusOf: 'Status of the {n} sources',
    families: { peer: 'Peer-reviewed', data: 'Datasets', industry: 'Industry and tool documentation', standards: 'Standards and guidance', preprint: 'Preprints and theses' },
    ofTotal: '{label}: {n} of {total}',
    showTable: 'Show the counts as a table',
    family: 'Status group', status: 'Status', sources: 'Sources', domain: 'Domain', total: 'Total',
    read: 'How much was read',
    readShort: 'Read',
    readNote: 'The level each entry’s Read line opens with, as the registry states it. Under a partial level, the entry says which parts were read.',
    levels: { full: 'Full text', part: 'Some sections', abs: 'Abstract only', via: 'Via a script or another source', page: 'Page checked' },
    byDomain: 'View by domain',
    byDomainNote: 'Each bar counts sources, not how strong they are.',
    usedFor: 'Used for',
    noEntry: 'No entry yet.',
    byFigure: 'By figure',
    byFigureLead: 'Pick a figure of the engine: read what it rests on and, as plainly, what its sources do not support.',
    figuresOf: '{n} figures of the engine',
    figureList: 'Figures of the engine',
    pick: 'Figure',
    terms: { E: 'Energy E', network: 'Network transport', I: 'Intensity I', PUE: 'PUE', M: 'Embodied M', model: 'Model', detection: 'Detection' },
    kinds: { judgement: 'Judgement', sourced: 'Sourced value' },
    nSources: (n) => (n ? `${n} source${n > 1 ? 's' : ''}` : 'no source'),
    ciChecked: 'checked by CI against the code',
    ciNot: 'not checked by CI',
    restsOn: 'Rests on',
    noSource: 'No source gives this figure. The registry records it as Perf Sentinel’s own judgement.',
    notSupported: 'Sources that do not support this figure',
    allSources: 'All {n} sources',
    placeholder: 'Author, DOI or constant',
    searchLabel: 'Search the sources',
    filterDomain: 'Domain', filterRead: 'How much was read', filterStatus: 'Status',
    shown: '{n} of {total} sources shown',
    shownOne: '{n} of {total} sources shown',
    noneTitle: 'No source matches',
    noneText: 'Check the spelling, or search an author, a DOI or a constant such as <code>K_E_RAPL</code>. If the source you expect is missing, you can <a href="#propose">propose it</a>.',
    clear: 'Clear the search and filters',
    fields: { citation: 'Citation', status: 'Status', read: 'Read', partsRead: 'Parts read', notRead: 'Not read', establishes: 'Establishes', usedFor: 'Used in Perf Sentinel for', doesNotSupport: 'Does not support' },
    report: 'Report an error in this entry',
    permalink: 'Link to this entry',
    figures: 'Figures',
    cols: ['Value', 'Figure', 'Kind and term', 'Why', 'Grounding'],
    engine: 'engine',
    cites: (n) => (n ? `Cites ${n === 1 ? 'an entry' : `${n} entries`}` : 'Cites no entry'),
    corrections: 'Corrections',
    corrCols: ['Date or version', 'What was published', 'What is corrected', 'Commit or version'],
    howToAdd: 'How to add a source',
    howToRead: 'How to read an entry',
    reportGithub: 'Report an error on GitHub',
    readRegistry: 'Read the registry on GitHub',
    otherRegistry: 'Sources scientifiques',
    judgementAlias: 'judgement-factors',
    onThisPage: 'On this page',
    toc: { overview: 'Overview', notClaimed: 'What Perf Sentinel does not claim to know', byFigure: 'By figure', all: 'All sources', figures: 'All figures', corrections: 'Corrections', propose: 'Read and propose a source' },
    backToTop: 'Back to top',
    tplCaption: 'Markdown template for an entry, to copy into {file}',
    copy: 'Copy', copied: 'Copied',
    copyDone: 'Template copied to the clipboard.',
    copyFail: 'Copy failed. The template is selected: copy it by hand.',
  },
  fr: {
    title: 'Sources scientifiques',
    desc: 'Chaque chiffre de Perf Sentinel avec les sources qui le fondent, ce que chacune établit et ce qu’elle ne soutient pas.',
    h1: 'Sources scientifiques',
    overview: 'Vue d’ensemble',
    band: (c, domains) => [
      [c.total, `sources dans ${domains} domaines`],
      [c.byFamily.peer, 'évaluées par des pairs'],
      [c.judgement + c.sourced, 'chiffres du moteur'],
      [c.judgement, 'fixés par jugement'],
      [c.sourced, 'tirés d’une source'],
    ],
    statusOf: 'Statut des {n} sources',
    families: { peer: 'Évalué par des pairs', data: 'Jeux de données', industry: 'Documentation industrielle et d’outils', standards: 'Normes et guides', preprint: 'Préprints et thèses' },
    ofTotal: `{label}${NB}: {n} sur {total}`,
    showTable: 'Afficher les nombres en tableau',
    family: 'Famille de statut', status: 'Statut', sources: 'Sources', domain: 'Domaine', total: 'Total',
    read: 'Quelle part a été lue',
    readShort: 'Lu',
    readNote: 'Le niveau par lequel s’ouvre la ligne « Lecture » de chaque entrée, tel que le registre le déclare. Sous un niveau partiel, l’entrée dit quelles parties ont été lues.'.replace(/« /g, `«${NB}`).replace(/ »/g, `${NB}»`),
    levels: { full: 'Texte intégral', part: 'Quelques sections', abs: 'Résumé seulement', via: 'Via un script ou une autre source', page: 'Page consultée' },
    byDomain: 'Vue par domaine',
    byDomainNote: 'Chaque barre compte des sources, pas leur solidité.',
    usedFor: 'Utilisé pour',
    noEntry: 'Aucune entrée pour l’instant.',
    byFigure: 'Par chiffre',
    byFigureLead: `Choisissez un chiffre du moteur${NB}: lisez ce qui le fonde et, tout aussi nettement, ce que ses sources ne soutiennent pas.`,
    figuresOf: '{n} chiffres du moteur',
    figureList: 'Chiffres du moteur',
    pick: 'Chiffre',
    terms: { E: 'Énergie E', network: 'Transport réseau', I: 'Intensité I', PUE: 'PUE', M: 'Embarqué M', model: 'Modèle', detection: 'Détection' },
    kinds: { judgement: 'Jugement', sourced: 'Valeur sourcée' },
    nSources: (n) => (n ? `${n} source${n > 1 ? 's' : ''}` : 'aucune source'),
    ciChecked: 'vérifié par la CI contre le code',
    ciNot: 'non vérifié par la CI',
    restsOn: 'Repose sur',
    noSource: 'Aucune source ne donne ce chiffre. Le registre le note comme un jugement propre à Perf Sentinel.',
    notSupported: 'Sources qui ne soutiennent pas ce chiffre',
    allSources: 'Les {n} sources',
    placeholder: 'Auteur, DOI ou constante',
    searchLabel: 'Chercher dans les sources',
    filterDomain: 'Domaine', filterRead: 'Quelle part a été lue', filterStatus: 'Statut',
    shown: '{n} sources sur {total} affichées',
    // French counts 0 and 1 in the singular.
    shownOne: '{n} source sur {total} affichée',
    noneTitle: 'Aucune source ne correspond',
    noneText: 'Vérifiez l’orthographe, ou cherchez un auteur, un DOI ou une constante comme <code>K_E_RAPL</code>. Si la source attendue manque, vous pouvez <a href="#propose">la proposer</a>.',
    clear: 'Effacer la recherche et les filtres',
    fields: { citation: 'Référence', status: 'Statut', read: 'Lecture', partsRead: 'Parties lues', notRead: 'Non lu', establishes: 'Établit', usedFor: 'Utilisée dans Perf Sentinel pour', doesNotSupport: 'Ne soutient pas' },
    report: 'Signaler une erreur dans cette entrée',
    permalink: 'Lien vers cette entrée',
    figures: 'Chiffres',
    cols: ['Valeur', 'Chiffre', 'Nature et terme', 'Pourquoi', 'Fondement'],
    engine: 'moteur',
    cites: (n) => (n ? `Cite ${n === 1 ? 'une entrée' : `${n} entrées`}` : 'N’en cite aucune'),
    corrections: 'Corrections',
    corrCols: ['Date ou version', 'Ce qui était publié', 'Ce qui est corrigé', 'Commit ou version'],
    howToAdd: 'Ajouter une source',
    howToRead: 'Lire une entrée',
    reportGithub: 'Signaler une erreur sur GitHub',
    readRegistry: 'Lire le registre sur GitHub',
    otherRegistry: 'Scientific sources',
    judgementAlias: 'facteurs-de-jugement',
    onThisPage: 'Sur cette page',
    toc: { overview: 'Vue d’ensemble', notClaimed: 'Ce que Perf Sentinel ne prétend pas savoir', byFigure: 'Par chiffre', all: 'Toutes les sources', figures: 'Tous les chiffres', corrections: 'Corrections', propose: 'Lire et proposer une source' },
    backToTop: 'Retour en haut',
    tplCaption: 'Modèle d’entrée en Markdown, à recopier dans {file}',
    copy: 'Copier', copied: 'Copié',
    copyDone: 'Modèle copié dans le presse-papiers.',
    copyFail: `La copie a échoué. Le modèle est sélectionné${NB}: copiez-le à la main.`,
  },
};
const NOT_CLAIMED = { en: 'What Perf Sentinel does not claim to know', fr: 'Ce que Perf Sentinel ne prétend pas savoir' };

// ---- the registry's markup, made safe and local to the page ----

// The tags a registry field can render to (mdrender.js, then the rewrites below). Anything
// else, an href with a quote or a scheme other than https, http or a local path included
// ("//" and "/\", which browsers read alike, are not local), stops the build: the page
// never builds HTML from registry text it did not escape.
const SAFE_TAG = /^<(?:\/?(?:code|em|strong|span)|code class="ps-ic"|span data-arrow="ext" aria-hidden="true"|a href="(?:#|\/(?![\/\\])|https?:\/\/)[^"<>\s]*"(?: target="_blank" rel="noopener")?)>$/;
export function assertSafe(html, where) {
  for (const [tag] of html.matchAll(/<[^>]*>?/g)) {
    if (tag !== '</a>' && !SAFE_TAG.test(tag)) throw new Error(`${where}: unexpected markup ${tag.slice(0, 80)}`);
  }
  return html;
}

// mdrender's in-docs links (href="#/ID" data-doc data-anchor) become page links: an
// anchor of the registry stays on this page, another doc goes to /docs. The registry
// links to itself without an anchor only to name its twin in the other language.
function rewriteLinks(html, lang) {
  const other = lang === 'en' ? 'fr' : 'en';
  return html
    .replace(/<a href="#\/([^"]*)" data-doc="[^"]*"(?: data-anchor="([^"]*)")?>([\s\S]*?)<\/a>/g, (_m, id, anchor, text) => {
      if (id === 'SOURCES') {
        return anchor ? `<a href="#${anchor}">${text}</a>` : `<a href="${PATH[other]}">${/SOURCES(-FR)?\.md$/.test(text) ? COPY[lang].otherRegistry : text}</a>`;
      }
      return `<a href="/docs/${lang === 'fr' ? 'fr/' : ''}${id}${anchor ? `#${anchor}` : ''}">${text}</a>`;
    })
    .replace(/(<a href="[^"]*" target="_blank" rel="noopener") class="ps-ext">([\s\S]*?)<\/a>/g, (_m, open, text) => `${open}>${text}${EXT}</a>`);
}

// The parts of a rendered field that are plain text: not a tag, a link or a code span.
const textParts = (html, fn) => html.split(/(<a\b[\s\S]*?<\/a>|<code\b[\s\S]*?<\/code>|<[^>]+>)/).map((part, i) => (i % 2 ? part : fn(part))).join('');
const ext = (href, text) => `<a href="${href}" target="_blank" rel="noopener">${text}${EXT}</a>`;
// A DOI or an arXiv id written in a citation becomes its resolver link, a bare URL a link
// to itself. One pass, so that a link just made is never matched again.
const ID = /\bdoi:(10\.\d{4,9}\/[^\s<"]+?)(?=[.,;)]*(?:\s|$))|\barXiv:(\d{4}\.\d{4,5}(?:v\d+)?)|\b(https?:\/\/[^\s<"]+?)(?=[.,;)]*(?:\s|$))/g;
const linkIds = (html) => textParts(html, (t) => t.replace(ID, (_m, doi, arxiv, url) => {
  if (doi) return ext(`https://doi.org/${doi}`, `doi:${doi}`);
  if (arxiv) return ext(`https://arxiv.org/abs/${arxiv}`, `arXiv:${arxiv}`);
  return ext(url, url.replace(/^https?:\/\//, ''));
}));
// French typography the registry does not carry yet: a non-breaking space before « : »,
// a narrow one before « ; ? ! », and inside guillemets.
const frenchSpaces = (html) => textParts(html, (t) => t
  .replace(/ ([:»])/g, `${NB}$1`).replace(/« /g, `«${NB}`).replace(/ ([;?!])/g, `${NN}$1`));

/** Raw registry text (a heading, a domain name), escaped, with the French spaces in French. */
const txt = (raw, lang) => (lang === 'fr' ? frenchSpaces(esc(raw)) : esc(raw));

/** A rendered field of the registry, as the page writes it. */
function field(html, lang, where) {
  if (html == null) return '';
  let out = linkIds(rewriteLinks(html, lang));
  if (lang === 'fr') out = frenchSpaces(out);
  return assertSafe(out, where);
}

// ---- small drawings: status marks, read glyphs, kind marks ----

const STATUS_SHAPE = {
  peer: '<circle cx="6" cy="6" r="4.6"/>',
  data: '<path d="M6 .9l5.1 5.1L6 11.1.9 6z"/>',
  industry: '<path d="M6 1.2l5.2 9.4H.8z"/>',
  standards: '<rect x="1.6" y="1.6" width="8.8" height="8.8" rx="1"/>',
  preprint: '<circle cx="6" cy="6" r="4.4"/>',
};
const statusMark = (family) => `<svg class="sm sm-${family}" viewBox="0 0 12 12" aria-hidden="true">${STATUS_SHAPE[family]}</svg>`;
// Same circle vocabulary as /technologies: fuller means more of the text was seen.
const GLYPH = {
  full: '<circle cx="8" cy="8" r="6.2" fill="currentColor"/>',
  part: '<circle cx="8" cy="8" r="6.2" fill="none"/><path d="M8 1.8a6.2 6.2 0 0 0 0 12.4z" fill="currentColor"/>',
  abs: '<circle cx="8" cy="8" r="6.2" fill="none"/><path d="M8 1.8a6.2 6.2 0 0 0-6.2 6.2H8z" fill="currentColor"/>',
  via: '<circle cx="8" cy="8" r="6.2" fill="none" stroke-dasharray="2.2 1.8"/><circle cx="8" cy="8" r="2" fill="currentColor"/>',
  page: '<circle cx="8" cy="8" r="6.2" fill="none"/>',
};
const glyph = (level) => `<svg class="lv" viewBox="0 0 16 16" aria-hidden="true">${GLYPH[level]}</svg>`;
const KIND_MARK = {
  judgement: '<svg class="km" viewBox="0 0 12 12" aria-hidden="true"><circle cx="6" cy="6" r="4.6" fill="none" stroke="currentColor" stroke-width="1.6"/></svg>',
  sourced: '<svg class="km" viewBox="0 0 12 12" aria-hidden="true"><circle cx="6" cy="6" r="4.8" fill="currentColor"/></svg>',
};
const CI_MARK = {
  true: '<svg class="ci" viewBox="0 0 16 16" aria-hidden="true"><path d="M3.2 8.4l3.1 3.1 6.5-7"/></svg>',
  false: '<svg class="ci" viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 8h7"/></svg>',
};
const INFO = '<svg class="ni" viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="6.4"/><path d="M8 7.3v4.1"/><circle cx="8" cy="4.9" r=".95" fill="currentColor" stroke="none"/></svg>';
const NOTE_LABEL = { en: 'Note', fr: 'À noter' };
const CHEVRON = '<svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5l4.5 4.5L6 12.5"/></svg>';
const COPY_ICON = '<svg viewBox="0 0 16 16" aria-hidden="true"><rect x="5.2" y="5.2" width="8" height="8.6" rx="1.6"/><path d="M10.8 5.2V3.8a1.6 1.6 0 0 0-1.6-1.6H4.4a1.6 1.6 0 0 0-1.6 1.6v5.6a1.6 1.6 0 0 0 1.6 1.6h.8"/></svg>';
const SEARCH = '<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.6-3.6"/></svg>';

// The registry's lowercase label, shown with its first letter raised by CSS: the text stays exact.
const label = (text) => `<span class="lb">${esc(text)}</span>`;
const figureId = (f) => `figure-${slug(f.ident)}`;
// A row of several constants also answers to each of them: `figure-sql_delete_coeff`.
const figureAliases = (f) => (f.ident.includes(', ') ? f.ident.split(', ').map((i) => `figure-${slug(i)}`) : []);
function checkFigureAnchors(figures) {
  const seen = new Set();
  for (const id of figures.flatMap((f) => [figureId(f), ...figureAliases(f)])) {
    if (seen.has(id)) throw new Error(`duplicate figure anchor ${id}`);
    seen.add(id);
  }
}
// The file of a figure: the repository, then the path. The registry writes "Hub, <link>" for a
// file of the Hub and the bare path for one of the engine. The path and its arrow never part.
function fileOf(f, t, lang) {
  const html = field(f.html.file, lang, `${f.ident}: file`);
  const m = /^([A-Z][\w ]*), ([\s\S]+)$/.exec(html);
  return `<span class="fp"><span class="repo">${m ? m[1] : t.engine}</span> <span class="path">${m ? m[2] : html}</span></span>`;
}
// A number keeps its unit on its line: "0.04 kWh/GB", "95 %".
const keepUnits = (html) => textParts(html, (x) => x.replace(/(\d) (?=%|k?Wh|W\/|gCO2|[KM]B\b)/g, '$1\u00a0'));
const issueHref = (key) => esc(`${REPO}/issues/new?title=Sources:%20${encodeURIComponent(key)}`);

// The title of a source, out of its citation: the quoted or italic title, else what follows the authors.
function sourceTitle(cited) {
  const citation = cited.replace(/\[([^\]]+)\]\([^)]+\)/g, '$1'); // a link keeps its text, the open entry has the link
  const m = /"([^"]+)"/.exec(citation) ?? /\*([^*]+)\*/.exec(citation);
  if (m) return m[1].replaceAll('`', '');
  const plain = citation.replace(/https?:\/\/\S+/g, '').trim().replace(/\.$/, '');
  return (plain.split(', ').slice(1).join(', ') || plain).replaceAll('`', '');
}
// The engine constants an entry is used for, as written in its "Used in" line.
const constants = (usedFor) => [...usedFor.matchAll(/`([^`]+)`/g)].map((m) => m[1]).filter((c) => /^[A-Z][A-Z0-9_]{2,}$|^\w+::\w+$/.test(c));

// ---- sections ----

// A section's heading in the left rail, its prose beside it at a reading measure (one column under 960 px).
const head = (h, body) => `<div class="hd">${h}<div class="hb">${body}</div></div>`;

function intro(reg, t, lang) {
  return `<section class="intro">${head(`<h1 id="${esc(slug(t.h1))}">${t.h1}</h1>`, reg.prose.intro.map((b) => `<p>${field(b.html, lang, 'intro')}</p>`).join(''))}</section>`;
}

// The page's own contents: a sticky column on wide screens, a folded block under the intro on
// narrow ones. It ships open, so without JavaScript it is a plain list of links.
function toc(reg, t, lang) {
  const c = t.toc;
  const li = (href, text, sub = '') => `<li><a href="#${esc(href)}">${text}</a>${sub}</li>`;
  const doms = `<ol>${reg.domains.map((d) => li(d.key, txt(d.name, lang))).join('')}</ol>`;
  const items = [li('overview', c.overview), li('not-claimed', c.notClaimed), li('by-figure', c.byFigure), li('all-sources', c.all, doms),
    li('figures', c.figures), li('corrections', c.corrections), li('propose', c.propose)].join('');
  return `<details class="toc" id="toc" open><summary>${CHEVRON}${t.onThisPage}</summary><nav aria-label="${t.onThisPage}"><ol>${items}</ol></nav></details>`;
}
const UP = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 13V3.5M3.8 7.5L8 3.3l4.2 4.2"/></svg>';
// To the heading, not "#top": the fragment then also moves the keyboard's starting point.
const toTop = (t) => `<a class="totop" href="#${esc(slug(t.h1))}" data-plain>${UP}<span class="sr">${t.backToTop}</span></a>`;

function statusBar(reg, t) {
  const c = reg.counts;
  const parts = FAMILIES.map((f) => [f, c.byFamily[f]]).filter(([, n]) => n);
  const aria = `${fill(t.statusOf, { n: c.total })}: ${parts.map(([f, n]) => `${n} ${t.families[f].toLowerCase()}`).join(', ')}`;
  const segs = parts.map(([f, n]) => `<span class="seg g-${f}${n < 3 ? ' narrow' : n < 6 ? ' narrow-sm' : ''}" style="flex:${n}"><span class="in">${n}</span>` +
    `<span class="tip" aria-hidden="true">${esc(fill(t.ofTotal, { label: t.families[f], n, total: c.total }))}</span></span>`).join('');
  const legend = FAMILIES.map((f) => `<li>${statusMark(f)}${t.families[f]}<span class="num">${c.byFamily[f]}</span></li>`).join('');
  const rows = FAMILIES.flatMap((f) => STATUS_ORDER.filter((s) => statusFamily(s) === f)
    .map((s, i, all) => `<tr>${i === 0 ? `<th scope="rowgroup" rowspan="${all.length}">${statusMark(f)}${t.families[f]}</th>` : ''}<td>${label(statusLabel(reg, s))}</td><td class="n">${c.byStatus[s]}</td></tr>`)).join('');
  return `<figure class="mix"><figcaption>${fill(t.statusOf, { n: c.total })}</figcaption>` +
    `<div class="bar" role="img" aria-label="${esc(aria)}">${segs}</div><ul class="legend">${legend}</ul>` +
    `<details class="tv"><summary>${t.showTable}</summary><table><thead><tr><th scope="col">${t.family}</th><th scope="col">${t.status}</th><th scope="col" class="n">${t.sources}</th></tr></thead><tbody>${rows}</tbody></table></details></figure>`;
}
// The label of a status in the registry's language, read off an entry that carries it.
const statusLabel = (reg, key) => reg.entries.find((e) => e.statusKey === key)?.status ?? key;

function readLevels(reg, t) {
  const items = LEVELS.map(([level, k]) => `<li>${glyph(k)}${t.levels[k]}<span class="num">${reg.counts.byReadLevel[level]}</span></li>`).join('');
  return `<div class="rl"><h3>${t.read}</h3><ul>${items}</ul><p>${t.readNote}</p></div>`;
}

function domainBars(reg, t, lang) {
  const max = Math.max(...reg.domains.map((d) => d.keys.length));
  const familyCount = (d, f) => d.keys.filter((k) => reg.entries.find((e) => e.key === k).family === f).length;
  const lis = reg.domains.map((d) => {
    const name = `<a href="#${esc(d.key)}">${txt(d.name, lang)}</a>`;
    const used = d.usedFor ? `<small>${t.usedFor}${lang === 'fr' ? NB : ''}: ${field(d.html.usedFor, lang, `${d.name}: used for`)}</small>` : '';
    if (!d.keys.length) return `<li><span class="dn">${name}${used}</span><span class="emptybar">${t.noEntry}</span><span class="tot">0</span></li>`;
    const segs = FAMILIES.map((f) => [f, familyCount(d, f)]).filter(([, n]) => n).map(([f, n]) =>
      `<span class="seg g-${f}${n < 2 ? ' narrow' : ''}" style="width:calc(${(100 * n / max).toFixed(3)}% - 2px)"><span class="in">${n}</span>` +
      `<span class="tip" aria-hidden="true">${esc(fill(t.ofTotal, { label: t.families[f], n, total: d.keys.length }))}</span></span>`).join('');
    const aria = `${d.name}: ${FAMILIES.map((f) => [f, familyCount(d, f)]).filter(([, n]) => n).map(([f, n]) => `${n} ${t.families[f].toLowerCase()}`).join(', ')}`;
    return `<li><span class="dn">${name}${used}</span><span class="bar" role="img" aria-label="${esc(aria)}">${segs}</span><span class="tot">${d.keys.length}</span></li>`;
  }).join('');
  const table = `<details class="tv"><summary>${t.showTable}</summary><div class="tw"><table><thead><tr><th scope="col">${t.domain}</th>${FAMILIES.map((f) => `<th scope="col" class="n">${t.families[f]}</th>`).join('')}<th scope="col" class="n">${t.total}</th></tr></thead>` +
    `<tbody>${reg.domains.map((d) => `<tr><th scope="row">${txt(d.name, lang)}</th>${FAMILIES.map((f) => `<td class="n">${familyCount(d, f)}</td>`).join('')}<td class="n">${d.keys.length}</td></tr>`).join('')}</tbody></table></div></details>`;
  // A one-source segment shows no count: the legend names each family by its shape, in text.
  const legend = `<ul class="legend">${FAMILIES.map((f) => `<li>${statusMark(f)}${t.families[f]}</li>`).join('')}</ul>`;
  return `<details class="dv"><summary>${CHEVRON}${t.byDomain}</summary><p class="note">${t.byDomainNote}</p>${legend}<ul class="dbars">${lis}</ul>${table}</details>`;
}

function overview(reg, t, lang) {
  const band = t.band(reg.counts, reg.domains.length).map(([n, what]) => `<li><b class="num">${n}</b><span>${what}</span></li>`).join('');
  return `<section id="overview" class="ov" aria-labelledby="h-overview"><h2 id="h-overview" class="sr">${t.overview}</h2><ul class="band">${band}</ul>` +
    `<div class="ov-grid">${statusBar(reg, t)}${readLevels(reg, t)}</div>${domainBars(reg, t, lang)}</section>`;
}

function notClaimed(reg, t, lang) {
  const alias = slug(NOT_CLAIMED[lang]);
  const items = reg.notClaimed.map((c) => `<li><h3 id="${esc(slug(c.title))}">${txt(c.title, lang)}</h3><p>${field(c.html.body, lang, c.title)}</p></li>`).join('');
  return `<section id="not-claimed" class="nc" aria-labelledby="h-not-claimed"><div class="nc-h"><span id="${esc(alias)}" class="alias"></span>` +
    `<h2 id="h-not-claimed">${NOT_CLAIMED[lang]}</h2>${reg.prose.notClaimed.map((b) => (b.note !== undefined
      ? `<aside class="note" role="note"><p class="nt">${INFO}${NOTE_LABEL[lang]}</p><p>${field(b.note, lang, 'not claimed')}</p></aside>`
      : `<p class="lead">${field(b.html, lang, 'not claimed')}</p>`)).join('')}</div><ul>${items}</ul></section>`;
}

// What was read, under the level: nothing without a Parts read line, or when the level says it.
function readShort(e, t, lang) {
  if (e.partsRead === null || e.readLevel === 'abstract only') return '';
  return `<span class="lu"><b>${t.readShort}${lang === 'fr' ? NB : ''}:</b> ${field(e.html.partsRead, lang, `${e.key}: parts read`)}</span>`;
}

// A source under a figure: who, with its status and read level, then one of its fields.
function sourceRow(e, t, lang, body, cls = '') {
  const read = cls ? '' : `<span>${glyph(LEVEL_KEY[e.readLevel])}${t.levels[LEVEL_KEY[e.readLevel]]}</span>${readShort(e, t, lang)}`;
  return `<div class="src${cls}"><div class="who"><b><a href="#${esc(e.key)}">${esc(e.title)}</a></b><span>${statusMark(e.family)}${label(e.status)}</span>${read}</div><div class="est">${body}</div></div>`;
}

const figuresByTerm = (reg) => TERMS.map((term) => [term, reg.figures.filter((f) => f.term === term)]).filter(([, figs]) => figs.length);

function panel(f, reg, t, lang) {
  const byKey = (k) => reg.entries.find((e) => e.key === k);
  const id = figureId(f);
  const idents = f.ident.split(', ').map((i) => `<code>${esc(i)}</code>`).join('<span class="sep">, </span>');
  const ci = `<span class="cik ${f.ciChecked ? 'y' : 'n'}">${CI_MARK[f.ciChecked]}${label(f.ciChecked ? t.ciChecked : t.ciNot)}</span>`;
  const out = [`<div class="ph"><h3 id="h-${esc(id)}">${idents}</h3><span class="val">${field(f.html.shown, lang, `${f.ident}: shown`)}</span></div>`,
    `<p class="meta"><span class="kind ${f.kind}">${KIND_MARK[f.kind]}${t.kinds[f.kind]}</span><span>${t.terms[f.term]}</span>${fileOf(f, t, lang)}${ci}</p>`,
    `<p class="why">${field(f.html.why, lang, `${f.ident}: why`)}</p>`];
  if (f.restsOn.length) {
    out.push(`<h4>${t.restsOn} <span class="num">${f.restsOn.length}</span></h4>`);
    for (const k of f.restsOn) out.push(sourceRow(byKey(k), t, lang, field(byKey(k).html.establishes, lang, `${k}: establishes`)));
  } else if (f.kind === 'judgement') {
    out.push(`<p class="empty">${t.noSource}</p>`);
  } else {
    throw new Error(`figure ${f.ident}: sourced but rests on no entry`);
  }
  if (f.notSupportedBy.length) {
    const rows = f.notSupportedBy.map((k) => {
      const e = byKey(k);
      if (e.doesNotSupport === null) throw new Error(`figure ${f.ident}: ${k} is listed as not supporting it but has no ${t.fields.doesNotSupport} line`);
      return sourceRow(e, t, lang, `<b>${t.fields.doesNotSupport}${lang === 'fr' ? NB : ''}:</b> ${field(e.html.doesNotSupport, lang, `${k}: does not support`)}`, ' nos');
    }).join('');
    out.push(`<div class="nsb"><h4 class="no">${t.notSupported}</h4>${rows}</div>`);
  }
  const aliases = figureAliases(f).map((a) => `<span id="${esc(a)}" class="alias"></span>`).join('');
  return `<section class="panel" id="${esc(id)}" aria-labelledby="h-${esc(id)}">${aliases}${out.join('')}</section>`;
}

function formula(reg) {
  const f = reg.figures.find((x) => x.ident === 'carbon formula');
  if (!f) return '';
  // The formula's own text, its operators set lighter.
  return `<p class="eq">${esc(f.shown).replace(/ ([=×+]) /g, ' <i>$1</i> ')}</p>`;
}

function byFigure(reg, t, lang) {
  const groups = figuresByTerm(reg);
  const pills = groups.map(([term, figs]) => `<a href="#${esc(figureId(figs[0]))}" data-plain><b>${t.terms[term]}</b><span class="num">${figs.length}</span></a>`).join('');
  const list = groups.map(([term, figs]) => `<p class="gl" role="presentation">${t.terms[term]}</p>` + figs.map((f) => {
    const id = figureId(f);
    return `<button type="button" id="tab-${esc(id)}" data-p="${esc(id)}"><code>${esc(f.ident)}</code>` +
      `<span class="kd">${KIND_MARK[f.kind]}<span class="v">${field(f.html.shown, lang, `${f.ident}: shown`)}</span><span class="kk">${t.kinds[f.kind]} · ${t.nSources(f.restsOn.length)}</span></span></button>`;
  }).join('')).join('');
  const options = groups.map(([term, figs]) => `<optgroup label="${esc(t.terms[term])}">${figs.map((f) => `<option value="${esc(figureId(f))}">${esc(f.ident)}${lang === 'fr' ? NB : ''}: ${txt(f.shown.replaceAll('`', ''), lang)}</option>`).join('')}</optgroup>`).join('');
  return `<section id="by-figure" class="bf" aria-labelledby="h-by-figure"><div class="bf-head">${head(`<h2 id="h-by-figure">${t.byFigure}</h2>`, `<p class="lead">${t.byFigureLead}</p>`)}` +
    `<div class="formula">${formula(reg)}<nav class="terms" aria-label="${t.figureList}">${pills}</nav><small>${fill(t.figuresOf, { n: reg.figures.length })}</small></div></div>` +
    `<div class="split"><div class="fl" aria-label="${t.figureList}">${list}</div>` +
    `<label class="sel pick">${t.pick}<select id="sp-pick">${options}</select></label>` +
    `<div class="panels">${groups.flatMap(([, figs]) => figs).map((f) => panel(f, reg, t, lang)).join('')}</div></div></section>`;
}

function entryHtml(e, d, t, lang) {
  const level = LEVEL_KEY[e.readLevel];
  const consts = constants(e.usedFor);
  const cs = consts.length ? `<span class="cs">${consts.slice(0, 3).map((c) => `<code>${esc(c)}</code>`).join('')}${consts.length > 3 ? `<code>+${consts.length - 3}</code>` : ''}</span>` : '';
  const f = t.fields;
  const row = (cls, name, html) => `<div${cls ? ` class="${cls}"` : ''}><dt>${name}</dt><dd>${html}</dd></div>`;
  const where = (x) => `${e.key}: ${x}`;
  // Optional fields, listed after the Read line they detail.
  const parts = ['partsRead', 'notRead'].filter((a) => e[a] !== null).map((a) => row('', f[a], field(e.html[a], lang, where(f[a]))));
  const dl = [row('f-cit', f.citation, field(e.html.citation, lang, where('citation'))),
    row('', f.status, `${statusMark(e.family)}${label(e.status)}`),
    // The level, then the verbatim line: a "full text" may leave a part out, and the line says which.
    row('f-read', f.read, `<span class="lvl">${glyph(level)}${t.levels[level]}</span><span class="rd">${field(e.html.read, lang, where('read'))}</span>`),
    ...parts,
    row('f-est', f.establishes, field(e.html.establishes, lang, where('establishes'))),
    row('', f.usedFor, field(e.html.usedFor, lang, where('used for')))];
  if (e.doesNotSupport !== null) dl.push(row('f-dns', f.doesNotSupport, field(e.html.doesNotSupport, lang, where('does not support'))));
  // The id the heading had before "_" stayed in ids, which old links carry.
  const old = legacySlug(e.title);
  const legacy = old === e.key ? '' : `<span id="${esc(old)}" class="alias"></span>`;
  return `<details class="e" id="${esc(e.key)}" data-d="${esc(d.key)}" data-g="${e.family}" data-r="${level}" open>` +
    `<summary><b>${esc(e.title)}</b><span class="t"><span class="tt">${esc(sourceTitle(e.citation))}</span>${cs}</span>` +
    `<span class="s">${statusMark(e.family)}${label(e.status)}</span><span class="r">${glyph(level)}${t.levels[level]}${readShort(e, t, lang)}</span>${CHEVRON}</summary>` +
    `<div class="body">${legacy}<dl class="flds">${dl.join('')}</dl><p class="acts"><a class="perma" href="#${esc(e.key)}" aria-label="${t.permalink} #${esc(e.key)}">#${esc(e.key)}</a>` +
    `<a href="${issueHref(e.key)}" target="_blank" rel="noopener">${t.report}${EXT}</a></p></div></details>`;
}

function chips(group, name, items) {
  return `<div class="chips" role="group" aria-labelledby="fl-${group}"><span id="fl-${group}">${name}</span><span class="cl">` +
    items.map(([value, text, n, mark]) => `<button type="button" class="chip" data-f="${group}" data-v="${esc(value)}" aria-pressed="false">${mark}${text} <span class="num">${n}</span></button>`).join('') + '</span></div>';
}

function allSources(reg, t, lang) {
  const c = reg.counts;
  const entriesOf = (d) => d.keys.map((k) => reg.entries.find((e) => e.key === k));
  const tools = `<div class="tools" role="search"><div class="search">${SEARCH}<input id="sp-q" type="search" placeholder="${t.placeholder}" aria-label="${t.searchLabel}" autocomplete="off"><kbd aria-hidden="true">/</kbd></div>` +
    chips('d', t.filterDomain, reg.domains.filter((d) => d.keys.length).map((d) => [d.key, txt(d.name, lang), d.keys.length, ''])) +
    chips('r', t.filterRead, LEVELS.map(([level, k]) => [k, t.levels[k], c.byReadLevel[level], glyph(k)])) +
    chips('g', t.filterStatus, FAMILIES.map((f) => [f, t.families[f], c.byFamily[f], statusMark(f)])) +
    `<p class="count" id="sp-count" role="status" aria-live="polite" data-text="${esc(t.shown)}" data-one="${esc(t.shownOne)}">${fill(t.shown, { n: c.total, total: c.total })}</p></div>`;
  // A French domain also keeps the anchor of its French heading, which the docs page carried.
  const doms = reg.domains.map((d) => `<div class="dom" id="${esc(d.key)}">${slug(d.name) === d.key ? '' : `<span id="${esc(slug(d.name))}" class="alias"></span>`}<h3 class="dh">${txt(d.name, lang)} <span class="num">${d.keys.length}</span></h3>` +
    (d.keys.length ? entriesOf(d).map((e) => entryHtml(e, d, t, lang)).join('') : `<p class="noent">${t.noEntry}</p>`) + '</div>').join('');
  const none = `<div class="none" id="sp-none" hidden><h3>${t.noneTitle}</h3><p>${t.noneText}</p><button type="button" class="btn" id="sp-clear">${t.clear}</button></div>`;
  return `<section id="all-sources" class="all" aria-labelledby="h-all"><div class="head"><h2 id="h-all">${fill(t.allSources, { n: c.total })}</h2>${tools}</div>${doms}${none}</section>`;
}

// The figures and propose headings reuse the contents labels (t.toc), so the two read the same; t.figures
// stays the registry's own heading, kept for the French alias and the empty-section message.
function figuresTable(reg, t, lang) {
  const alias = slug(t.figures) === 'figures' ? '' : `<span id="${esc(slug(t.figures))}" class="alias"></span>`;
  const prose = reg.prose.figures.map((b) => (b.items
    ? `<ul class="notes">${b.items.map((i) => `<li>${field(i, lang, 'figures')}</li>`).join('')}</ul>`
    : `<p class="lead">${field(b.html, lang, 'figures')}</p>`)).join('');
  // Each constant links to its own anchor in the panel: a row of several answers to each of them.
  const idents = (f) => f.ident.split(', ').map((i) => `<a class="idc" href="#figure-${esc(slug(i))}" data-plain><code>${esc(i)}</code></a>`).join('');
  const rows = reg.figures.map((f) => `<tr><td class="val">${keepUnits(field(f.html.shown, lang, `${f.ident}: shown`))}</td>` +
    `<td class="fg"><span class="ids">${idents(f)}</span>${fileOf(f, t, lang)}</td>` +
    `<td class="kt"><span class="kind ${f.kind}">${KIND_MARK[f.kind]}${t.kinds[f.kind]}</span><span class="tm">${t.terms[f.term]}</span></td><td class="w">${field(f.html.why, lang, `${f.ident}: why`)}</td>` +
    `<td class="gr"><span>${t.cites(f.restsOn.length)}</span><span class="cik ${f.ciChecked ? 'y' : 'n'}">${CI_MARK[f.ciChecked]}${label(f.ciChecked ? t.ciChecked : t.ciNot)}</span></td></tr>`).join('');
  return `<section id="figures" class="bsec" aria-labelledby="h-figures"><span id="${t.judgementAlias}" class="alias"></span>${alias}${head(`<h2 id="h-figures">${t.toc.figures}</h2>`, prose)}` +
    `<div class="tw"><table class="ft"><thead><tr>${t.cols.map((x) => `<th scope="col">${x}</th>`).join('')}</tr></thead><tbody>${rows}</tbody></table></div></section>`;
}

function corrections(reg, t, lang) {
  const rows = reg.corrections.map((c) => `<tr><td class="v">${esc(c.when)}</td><td>${field(c.html.published, lang, 'correction')}</td><td>${field(c.html.corrected, lang, 'correction')}</td><td class="v">${field(c.html.ref, lang, 'correction')}</td></tr>`).join('');
  return `<section id="corrections" class="bsec" aria-labelledby="h-corrections">${head(`<h2 id="h-corrections">${t.corrections}</h2>`, reg.prose.corrections.map((b) => `<p class="lead">${field(b.html, lang, 'corrections')}</p>`).join(''))}` +
    `<div class="tw"><table class="ft"><thead><tr>${t.corrCols.map((x) => `<th scope="col">${x}</th>`).join('')}</tr></thead><tbody>${rows}</tbody></table></div></section>`;
}

// The registry's prose blocks: paragraphs, lists, tables and the entry template.
function blocks(list, lang, where) {
  return list.map((b) => {
    if (b.table) {
      const cells = (row, tag) => row.map((c) => `<${tag}${tag === 'th' ? ' scope="col"' : ''}>${field(c, lang, where)}</${tag}>`).join('');
      return `<div class="tw"><table class="ft rt"><thead><tr>${cells(b.table.head, 'th')}</tr></thead><tbody>${b.table.rows.map((r) => `<tr>${cells(r, 'td')}</tr>`).join('')}</tbody></table></div>`;
    }
    if (b.code !== undefined) return `<pre class="tpl"><code>${esc(b.code)}</code></pre>`;
    if (b.items) return `<${b.ordered ? 'ol class="steps"' : 'ul class="notes"'}>${b.items.map((i) => `<li>${field(i, lang, where)}</li>`).join('')}</${b.ordered ? 'ol' : 'ul'}>`;
    return `<p class="lead">${field(b.html, lang, where)}</p>`;
  }).join('');
}

// How to read an entry beside the section heading. The entry template, with the sentence that
// introduces it, then how to add a source: one column in the registry's order, side by side on
// wide screens (the steps left, the template right). The copy button needs JavaScript.
function propose(reg, t, lang) {
  const read = reg.prose.howToRead;
  const at = read.findIndex((b) => b.code !== undefined);
  const lead = at > 0 && read[at - 1].html !== undefined ? at - 1 : at; // the sentence before the template
  const tpl = at < 0 ? '' : `<div class="tplc">${blocks(read.slice(lead, at), lang, 'how to read')}<figure class="tplf">` +
    `<figcaption><span id="tpl-cap">${fill(t.tplCaption, { file: `<code>${REGISTRY_FILE[lang]}</code>` })}</span>` +
    `<button type="button" class="copy" id="tpl-copy" aria-describedby="tpl-cap" data-done="${esc(t.copyDone)}" data-fail="${esc(t.copyFail)}" data-copied="${esc(t.copied)}" hidden>${COPY_ICON}<span>${t.copy}</span></button></figcaption>` +
    `${blocks(read.slice(at, at + 1), lang, 'how to read')}<p class="sr" id="tpl-msg" role="status"></p></figure></div>`;
  return `<section id="propose" class="bsec" aria-labelledby="h-propose">` +
    head(`<h2 id="h-propose">${t.toc.propose}</h2>`, `<h3 id="${esc(slug(t.howToRead))}">${t.howToRead}</h3>${blocks(at < 0 ? read : read.slice(0, lead), lang, 'how to read')}`) +
    `<div class="add">${tpl}<div class="addc"><h3 id="${esc(slug(t.howToAdd))}">${t.howToAdd}</h3>${blocks(reg.prose.howToAdd, lang, 'how to add')}</div></div>` +
    `<p class="btns"><a class="btn" href="${REPO}/issues/new?title=Sources%3A%20" target="_blank" rel="noopener" data-plain>${t.reportGithub}${EXT}</a>` +
    `<a class="btn" href="${REPO}/blob/main/${REGISTRY_FILE[lang]}" target="_blank" rel="noopener" data-plain>${t.readRegistry}${EXT}</a></p></section>`;
}

// The registry text each section of the page quotes: with none, the section would be a bare heading.
const QUOTED = ['intro', 'howToRead', 'howToAdd', 'notClaimed', 'figures', 'corrections'];
function checkProse(reg, lang) {
  const heading = { intro: COPY[lang].h1, howToRead: COPY[lang].howToRead, howToAdd: COPY[lang].howToAdd, notClaimed: NOT_CLAIMED[lang], figures: COPY[lang].figures, corrections: COPY[lang].corrections };
  for (const key of QUOTED) {
    if (!reg.prose[key]?.length) throw new Error(`${REGISTRY_FILE[lang]}: no text under "${heading[key]}", the page would show an empty section`);
  }
}

/** The HTML of <main>: registry is loadRegistry's result ({ en, fr }), lang 'en' or 'fr'. */
export function sourcesMain(registry, lang) {
  const reg = registry[lang];
  const t = COPY[lang];
  checkProse(reg, lang);
  checkFigureAnchors(reg.figures);
  return intro(reg, t, lang) + toc(reg, t, lang) + overview(reg, t, lang) + notClaimed(reg, t, lang) + byFigure(reg, t, lang) +
    allSources(reg, t, lang) + figuresTable(reg, t, lang) + corrections(reg, t, lang) + propose(reg, t, lang) + toTop(t) +
    // When the module cannot run, html.js goes and every entry and panel stays open. A parse error is caught by HEAD on load.
    `<script type="module" src="/assets/sources/page.js" onerror="document.documentElement.classList.remove('js')"></script>` +
    `<script nomodule>document.documentElement.classList.remove('js')</script>`;
}

// The js class lands before the body paints, so page.css folds the entries without a flash.
// It goes on load unless page.js set spReady: a module that fails to parse fires no onerror.
const HEAD = '<link rel="stylesheet" href="/assets/sources/page.css"><script>(function(h){h.classList.add(\'js\');addEventListener(\'load\',function(){if(!h.dataset.spReady)h.classList.remove(\'js\')})})(document.documentElement)</script>';
const links = (lang) => `<link rel="canonical" href="${ORIGIN}${PATH[lang]}"><link rel="alternate" hreflang="en" href="${ORIGIN}${PATH.en}">` +
  `<link rel="alternate" hreflang="fr" href="${ORIGIN}${PATH.fr}"><link rel="alternate" hreflang="x-default" href="${ORIGIN}${PATH.en}">`;
// The English page follows the stored choice, else the browser language; the French one never redirects.
const REDIRECT = `<script>(function(){var l=null;try{l=localStorage.getItem('ps-lang')}catch(e){}if(l!=='fr'&&l!=='en')l=(navigator.language||'').toLowerCase().indexOf('fr')===0?'fr':'en';if(l==='fr')location.replace('${PATH.fr}'+location.hash);})();</script>`;

/** The whole page, as written by the build. */
export function sourcesPage(registry, lang) {
  const other = lang === 'en' ? 'fr' : 'en';
  return page(lang, PATH[other], COPY[lang].title, COPY[lang].desc, sourcesMain(registry, lang),
    { head: links(lang) + HEAD + (lang === 'en' ? REDIRECT : ''), mainClass: 'sp' });
}

function main([engineDir, outDir = SITE]) {
  if (!engineDir) {
    console.error('usage: node scripts/build-sources.mjs <engineDir> [outDir]');
    process.exit(2);
  }
  // Both pages exist before the first write: a registry problem leaves nothing written.
  let pages;
  try {
    const registry = loadRegistry(engineDir);
    pages = { 'sources.html': sourcesPage(registry, 'en'), 'fr/sources.html': sourcesPage(registry, 'fr') };
  } catch (e) {
    console.error(`build-sources: no page written\n${e.message}`);
    process.exit(1);
  }
  mkdirSync(join(outDir, 'fr'), { recursive: true });
  // Each page lands whole: written beside, then renamed over the old one.
  for (const [path, html] of Object.entries(pages)) {
    writeFileSync(join(outDir, `${path}.tmp`), html);
    renameSync(join(outDir, `${path}.tmp`), join(outDir, path));
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2));
