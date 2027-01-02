#!/usr/bin/env node
// Regenerate the reference/** documentation pages + search indexes from the
// Markdown source in the main repo. This is the source of truth: editing a
// docs/*.md and re-running this reproduces the static Reference, with every
// chrome fix baked in (no postprocess step needed) and heading slugs deduped.
//
//   node scripts/build-reference.mjs
//
// Inputs:
//   - Markdown:   <MAIN_REPO>/docs/{id}.md (EN), docs/FR/{id}-FR.md (FR)
//   - Renderer:   ./mdrender.js  (window.PSMD.render)
//   - Frame:      ./reference/00-INDEX.html  (the <style> and inline <script>
//                 blocks are lifted verbatim, so all 6 chrome fixes ride along)
// Outputs: reference/{flat}.html, reference/fr/{flat}.html, and the two search.json.
import { readFileSync, writeFileSync, existsSync, mkdirSync, rmSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { altLinks } from './site-chrome.mjs';

const SITE = join(dirname(fileURLToPath(import.meta.url)), '..');
const MAIN = process.env.SITE_MAIN_REPO || '/Users/robintrassard/RustroverProjects/perf-sentinel';
const REF = join(SITE, 'docs');
const SITE_DOCS = join(SITE, 'docs-site');

// --- doc registry + labels (mirrors Docs.dc.html registry()/groupLabel()/docLabel()) ---
const REGISTRY = [
  { key: 'overview', items: ['00-INDEX'] },
  { key: 'start', items: ['ARCHITECTURE', 'INSTRUMENTATION', 'CI'] },
  { key: 'deploy', items: ['INTEGRATION', 'HELM-DEPLOYMENT'] },
  { key: 'reference', items: ['CONFIGURATION', 'CLI', 'METRICS', 'QUERY-API', 'SARIF', 'SCHEMA'] },
  { key: 'features', items: ['HTML-REPORT', 'INSPECT', 'ACKNOWLEDGMENTS', 'ACK-WORKFLOW', 'REPORTING', 'SHARE-CARD'] },
  { key: 'ops', items: ['RUNBOOK', 'ENERGY', 'METHODOLOGY', 'INSTANCE-TYPES', 'LIMITATIONS'] },
  { key: 'supply', items: ['SECURITY-OVERVIEW', 'SUPPLY-CHAIN', 'RELEASE-PROCEDURE'] },
  { key: 'design', items: ['design/00-INDEX', 'design/01-PIPELINE-AND-TYPES', 'design/02-NORMALIZATION', 'design/03-CORRELATION-AND-STREAMING', 'design/04-DETECTION', 'design/05-GREENOPS-AND-CARBON', 'design/06-INGESTION-AND-DAEMON', 'design/07-CLI-CONFIG-RELEASE', 'design/08-PERIODIC-DISCLOSURE', 'design/09-CARBON-ATTRIBUTION', 'design/10-SIGSTORE-ATTESTATION'] },
];
// Docs that moved to a page of their own: no page is generated, the menu entry (after `after`)
// and every link to them go to the new page, and the old URL is a redirect that keeps the hash.
const MOVED = {
  SOURCES: {
    after: 'METHODOLOGY',
    href: { en: '/sources', fr: '/fr/sources' },
    text: { en: 'This page moved to /sources', fr: 'Cette page a été déplacée vers /fr/sources' },
  },
};
const GROUP_LABEL = {
  en: { overview: 'Overview', start: 'Getting started', deploy: 'Deployment', reference: 'Reference', features: 'Features', ops: 'Operations', supply: 'Security & supply chain', design: 'Design (contributors)' },
  fr: { overview: 'Général', start: 'Prise en main', deploy: 'Déploiement', reference: 'Référence', features: 'Fonctionnalités', ops: 'Exploitation', supply: 'Sécurité & chaîne', design: 'Design (contributeurs)' },
};
const DOC_LABEL_EN = {
  '00-INDEX': 'Overview', 'ARCHITECTURE': 'Architecture', 'INTEGRATION': 'Integration', 'INSTRUMENTATION': 'Instrumentation', 'CI': 'CI',
  'CONFIGURATION': 'Configuration', 'CLI': 'CLI reference', 'METRICS': 'Metrics', 'QUERY-API': 'Query API', 'SARIF': 'SARIF', 'SCHEMA': 'Schema',
  'HTML-REPORT': 'HTML report', 'INSPECT': 'Inspect (TUI)', 'ACKNOWLEDGMENTS': 'Acknowledgments', 'ACK-WORKFLOW': 'Ack workflow', 'REPORTING': 'Reporting',
  'HELM-DEPLOYMENT': 'Helm deployment', 'RUNBOOK': 'Runbook', 'ENERGY': 'Energy & carbon', 'METHODOLOGY': 'Methodology', 'SOURCES': 'Sources', 'SHARE-CARD': 'Share cards', 'INSTANCE-TYPES': 'Instance types', 'LIMITATIONS': 'Limitations',
  'SECURITY-OVERVIEW': 'Security overview', 'SUPPLY-CHAIN': 'Supply chain', 'RELEASE-PROCEDURE': 'Release procedure',
  'design/00-INDEX': 'Design index', 'design/01-PIPELINE-AND-TYPES': '01 · Pipeline & types', 'design/02-NORMALIZATION': '02 · Normalization', 'design/03-CORRELATION-AND-STREAMING': '03 · Correlation & streaming', 'design/04-DETECTION': '04 · Detection', 'design/05-GREENOPS-AND-CARBON': '05 · GreenOps & carbon', 'design/06-INGESTION-AND-DAEMON': '06 · Ingestion & daemon', 'design/07-CLI-CONFIG-RELEASE': '07 · CLI, config & release', 'design/08-PERIODIC-DISCLOSURE': '08 · Periodic disclosure', 'design/09-CARBON-ATTRIBUTION': '09 · Carbon attribution', 'design/10-SIGSTORE-ATTESTATION': '10 · Sigstore & SLSA',
};
const DOC_LABEL_FR = {
  'design/09-CARBON-ATTRIBUTION': '09 · Attribution carbone',
  '00-INDEX': 'Vue d’ensemble', 'INTEGRATION': 'Intégration', 'CLI': 'Référence CLI', 'METRICS': 'Métriques', 'QUERY-API': 'API de query', 'SCHEMA': 'Schéma',
  'HTML-REPORT': 'Rapport HTML', 'ACKNOWLEDGMENTS': 'Acquittements', 'ACK-WORKFLOW': 'Flux d’acquittement', 'REPORTING': 'Divulgation',
  'HELM-DEPLOYMENT': 'Déploiement Helm', 'ENERGY': 'Énergie & carbone', 'METHODOLOGY': 'Méthodologie', 'SOURCES': 'Sources', 'SHARE-CARD': 'Cartes à partager', 'INSTANCE-TYPES': "Types d'instance", 'LIMITATIONS': 'Limites', 'SECURITY-OVERVIEW': 'Vue d’ensemble sécurité', 'SUPPLY-CHAIN': 'Chaîne d’appro.', 'RELEASE-PROCEDURE': 'Procédure de release',
  'design/00-INDEX': 'Index design', 'design/02-NORMALIZATION': '02 · Normalisation', 'design/04-DETECTION': '04 · Détection', 'design/08-PERIODIC-DISCLOSURE': '08 · Divulgation périodique',
};
const docLabel = (id, lang) => (lang === 'fr' && DOC_LABEL_FR[id]) || DOC_LABEL_EN[id] || id;
const groupLabel = (key, lang) => GROUP_LABEL[lang][key] || key;
const flat = (id) => id;
const hrefFor = (id, lang) => {
  if (MOVED[id]) return MOVED[id].href[lang];
  const base = '/docs/' + (lang === 'fr' ? 'fr/' : '');
  if (id === '00-INDEX') return base;
  if (id === 'design/00-INDEX') return base + 'design/';
  return base + id;
};
// A group's menu entries in order: its pages, with each moved doc back after the page it follows.
const menuIds = (g) => g.items.flatMap((id) => [id, ...Object.keys(MOVED).filter((m) => MOVED[m].after === id)]);
const groupOf = (id) => (REGISTRY.find((g) => g.items.includes(id)) || REGISTRY[0]).key;
const ALL_IDS = REGISTRY.flatMap((g) => g.items);
const ID_SET = new Set([...ALL_IDS, ...Object.keys(MOVED)]);
const DESIGN_BASENAME = new Map(ALL_IDS.filter((id) => id.startsWith('design/')).map((id) => [id.slice('design/'.length), id]));

// Markdown source for a page: a curated site override (docs-site/) wins over the
// repo doc, so the directory-index pages can read as website copy without
// editing the repo (where the directory description is legitimate).
const mdSource = (id, lang) => {
  const override = join(SITE_DOCS, lang === 'fr' ? `${id}-FR.md` : `${id}.md`);
  return existsSync(override) ? override : (lang === 'fr' ? join(MAIN, 'docs/FR', `${id}-FR.md`) : join(MAIN, 'docs', `${id}.md`));
};

// Map a repo doc path to a registry id, or null for non-doc paths (code dirs,
// schemas/, .rs files, README.md, ...). Only fires on strings containing ".md".
function pathToId(p) {
  if (!/\.md(?:#|$)/.test(p)) return null;
  const s = p.replace(/#.*$/, '').replace(/^(\.\.?\/)+/, '')
    .replace(/^docs\/FR\//, '').replace(/^docs\//, '').replace(/^FR\//, '')
    .replace(/\.md$/, '').replace(/-FR$/, '');
  if (ID_SET.has(s)) return s;
  if (DESIGN_BASENAME.has(s)) return `design/${s}`;
  return null;
}

// per-language UI strings baked into the static chrome
const UI = {
  en: { navHome: 'Overview', navGuide: 'Guide', navSyn: 'Synoptic', navSources: 'Sources', newTab: '(opens in a new tab)', search: 'Search…', searchLabel: 'Search the docs', allPages: 'All docs pages', onPage: 'On this page', switchLabel: 'FR',
    ft: { tagline: 'Protocol-level I/O anti-pattern detector, self-hostable and carbon-aware.', product: 'Product', docs: 'Documentation', project: 'Project', detection: 'Detection', execution: 'Deploy', perf: 'Performance', greenops: 'GreenOps', comparison: 'Comparison', tech: 'Supported technologies', quickstart: 'Quickstart', cli: 'CLI reference', config: 'Configuration', method: 'GreenOps methodology', sources: 'Scientific sources', calculator: 'Calculator', standards: 'Standards and frameworks', disclosure: 'Reading a report', license: 'AGPL-3.0 license', security: 'Security', who: 'Who uses it', contrib: 'Contribute', copyright: '© 2026-2027 Robin Trassard and contributors · Institut du Numérique Responsable · AGPL-3.0 · Eco-designed page, no tracking script', legal: 'Legal notice', privacy: 'Privacy', credit: 'Logo & banner, ' } },
  fr: { navHome: 'Vue d’ensemble', navGuide: 'Guide', navSyn: 'Synoptique', navSources: 'Sources', newTab: '(s’ouvre dans un nouvel onglet)', search: 'Rechercher…', searchLabel: 'Rechercher dans la doc', allPages: 'Toutes les pages de la doc', onPage: 'Sur cette page', switchLabel: 'EN',
    ft: { tagline: 'Détecteur d’anti-patterns d’I/O au niveau protocole, auto-hébergeable et carbon-aware.', product: 'Produit', docs: 'Documentation', project: 'Projet', detection: 'Détection', execution: 'Déploiement', perf: 'Performance', greenops: 'GreenOps', comparison: 'Comparatif', tech: 'Technologies prises en charge', quickstart: 'Démarrage rapide', cli: 'Référence CLI', config: 'Configuration', method: 'Méthodologie GreenOps', sources: 'Sources scientifiques', calculator: 'Calculateur', standards: 'Normes et référentiels', disclosure: 'Lire un rapport', license: 'Licence AGPL-3.0', security: 'Sécurité', who: 'Qui l’utilise', contrib: 'Contribuer', copyright: '© 2026-2027 Robin Trassard et contributeurs · Institut du Numérique Responsable · AGPL-3.0 · Page éco-conçue, sans script de tracking', legal: 'Mentions légales', privacy: 'Confidentialité', credit: 'Logo & bannière, ' } },
};

// pages that have a counterpart in the engine synoptic: a banner under their title links to it at the right level
const SYN = {
  'ARCHITECTURE': ['#niveau=vue&mode=cli', 'see the engine in the synoptic', 'voir le moteur dans le synoptique'],
  'CLI': ['#niveau=cli&mode=cli', 'see the CLI level in the synoptic', 'voir le niveau CLI dans le synoptique'],
  'INTEGRATION': ['#niveau=carte&mode=cli', 'see the deployments on the synoptic map', 'voir les déploiements sur la carte du synoptique'],
  'HELM-DEPLOYMENT': ['#niveau=carte&mode=cli', 'see the deployments on the synoptic map', 'voir les déploiements sur la carte du synoptique'],
  'ENERGY': ['#niveau=core&mode=cli&etage=6', 'see the energy stage in the synoptic', 'voir l’étage Énergie dans le synoptique'],
  'METHODOLOGY': ['#niveau=core&mode=cli&etage=6', 'see the energy stage in the synoptic', 'voir l’étage Énergie dans le synoptique'],
  'HTML-REPORT': ['#niveau=core&mode=cli&etage=8', 'see the report stage in the synoptic', 'voir l’étage Rapport dans le synoptique'],
  'SARIF': ['#niveau=core&mode=cli&etage=8', 'see the report stage in the synoptic', 'voir l’étage Rapport dans le synoptique'],
  'ACKNOWLEDGMENTS': ['#niveau=core&mode=cli&etage=8', 'see the report stage in the synoptic', 'voir l’étage Rapport dans le synoptique'],
  'design/01-PIPELINE-AND-TYPES': ['#niveau=core&mode=cli', 'see the eight stages in the synoptic', 'voir les huit étages dans le synoptique'],
  'design/02-NORMALIZATION': ['#niveau=core&mode=cli&etage=2', 'see the normalization stage in the synoptic', 'voir l’étage Normalisation dans le synoptique'],
  'design/03-CORRELATION-AND-STREAMING': ['#niveau=core&mode=cli&etage=3', 'see the correlation stage in the synoptic', 'voir l’étage Corrélation dans le synoptique'],
  'design/04-DETECTION': ['#niveau=core&mode=cli&etage=4', 'see the detection stage in the synoptic', 'voir l’étage Détection dans le synoptique'],
  'design/05-GREENOPS-AND-CARBON': ['#niveau=core&mode=cli&etage=5', 'see the waste, energy and carbon stages in the synoptic', 'voir les étages Gaspillage, Énergie et Carbone dans le synoptique'],
  'design/06-INGESTION-AND-DAEMON': ['#niveau=core&mode=daemon&etage=1', 'see the ingestion stage in the synoptic', 'voir l’étage Ingestion dans le synoptique'],
  'design/09-CARBON-ATTRIBUTION': ['#niveau=core&mode=cli&etage=7', 'see the carbon stage in the synoptic', 'voir l’étage Carbone dans le synoptique'],
};
const SYN_ICON = '<svg viewBox="0 0 24 24" width="17" height="17" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round" aria-hidden="true"><path d="M3 6.5l6-2.5 6 2.5 6-2.5v13.5l-6 2.5-6-2.5-6 2.5z"/><path d="M9 4v13.5M15 6.5V20"/></svg>';
const synBanner = (id, lang) => {
  const e = SYN[id];
  if (!e) return '';
  const fr = lang === 'fr';
  return `<a class="ps-syn" href="/synoptique/?lang=${lang}${e[0]}" style="display:flex;align-items:center;gap:10px;margin:6px 0 22px;padding:10px 14px;border:1px solid var(--border);border-radius:10px;text-decoration:none;font-size:14px;color:var(--text-2)"><span style="color:var(--accent-strong);flex:none;display:flex">${SYN_ICON}</span><span>${fr ? 'Ce sujet existe en version animée :' : 'This topic exists in an animated version:'} <b style="color:var(--accent-strong);font-weight:600">${fr ? e[2] : e[1]}</b></span></a>`;
};

// Renamed headings keep their old anchor, so the links baked into reports
// generated before the rename still land on the section. Throws when the
// target heading is gone, so an engine rename cannot silently drop the alias.
const ANCHOR_ALIASES = {
  METHODOLOGY: { en: { 'uncertainty-bracket': 'carbon-bounds' }, fr: { 'intervalle-dincertitude': 'bornes-de-carbone' } },
};
function anchorAliases(html, id, lang) {
  for (const [old, cur] of Object.entries(ANCHOR_ALIASES[id]?.[lang] || {})) {
    const heading = new RegExp(`(<h[1-6] id="${cur}"[^>]*>)`);
    if (!heading.test(html)) throw new Error(`anchor alias #${old}: no heading #${cur} in ${id} (${lang})`);
    // the heading's 88px scroll margin plus its 8px top padding
    html = html.replace(heading, `$1<span id="${old}" style="scroll-margin-top:96px"></span>`);
  }
  return html;
}

// Headings slugged before the renderer kept "_" (see slug0 in mdrender.js)
// keep their earlier id as an alias, for links already published. An id the
// page already holds wins, so a duplicate never appears.
function legacyIds(html) {
  const ids = new Set([...html.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1]));
  return html.replace(/(<h[1-6] id="[^"]*") data-id0="([^"]*)"([^>]*>)/g, (_m, head, old, tail) => {
    if (ids.has(old)) return head + tail;
    ids.add(old);
    return `${head}${tail}<span id="${old}" style="scroll-margin-top:96px"></span>`;
  });
}

// --- renderer ---
const PSMD = new Function('window', 'document', readFileSync(join(SITE, 'mdrender.js'), 'utf8') + ';return window.PSMD;')({}, { createElement: () => ({}) });

// --- lift the verbatim frame blocks (carry the 6 chrome fixes) from current pages.
// The <style> is shared; the inline <script> is localized (the search "No results"
// string), so lift it per language from an EN and an FR page. ---
const grab = (file, re) => readFileSync(join(REF, file), 'utf8').match(re)[0];
// The frame style predates the globe language button: drop the old pill's
// aria-label hover rules and inject the .ps-lang-btn block (idempotent, so
// re-runs that grab an already-updated frame stay a no-op).
const LANG_CSS = ".ps-lang-btn{display:inline-flex;align-items:center;gap:6px;height:34px;box-sizing:border-box;padding:0 12px;border-radius:999px;border:1px solid var(--border);background:var(--surface);color:var(--text-2);text-decoration:none;cursor:pointer;font-family:inherit;font-size:11.5px;font-weight:600;line-height:1;transition:border-color .25s ease}.ps-lang-btn:hover,.ps-lang-btn:focus-visible{border-color:var(--accent)}.ps-lang-btn .ps-lang-ico{display:flex;color:var(--accent);transition:transform .45s cubic-bezier(.34,1.4,.5,1)}.ps-lang-btn:hover .ps-lang-ico,.ps-lang-btn:focus-visible .ps-lang-ico{transform:rotate(18deg)}.ps-lang-win{position:relative;display:block;width:19px;height:15px;overflow:hidden}.ps-lang-track{display:flex;width:38px;transition:transform .34s cubic-bezier(.5,0,.15,1)}.ps-lang-btn:hover .ps-lang-track,.ps-lang-btn:focus-visible .ps-lang-track{transform:translateX(-19px)}.ps-lang-cell{flex:0 0 19px;width:19px;height:15px;display:flex;align-items:center;justify-content:flex-start}.ps-lang-cur{color:var(--text-2)}.ps-lang-next{color:var(--text)}";
const FRAME_STYLE = grab('00-INDEX.html', /<style>[\s\S]*?<\/style>/)
  .replace('header [aria-label="Language"],header [aria-label="Theme"]{', 'header [aria-label="Theme"]{')
  .replace('header [aria-label="Language"]:hover,header [aria-label="Theme"]:hover{', 'header [aria-label="Theme"]:hover{')
  // Align the dark-mode accent to the vitrine (#0BA671); the frame drifted to
  // the brighter terminal green (#26CD94). --term-accent stays untouched.
  .replace('--accent:#26CD94; --accent-strong:#26CD94;', '--accent:#0BA671; --accent-strong:#0BA671;')
  // Header buttons follow the text face, mono is for code.
  .replace(/(\.ps-(?:th|lang)-btn\{[^}]*?)font-family:'JetBrains Mono',monospace/g, '$1font-family:inherit')
  // Square the left corners so the active item's accent border stays straight.
  .replace('.ps-docnav a{display:block;padding:6px 12px;border-radius:8px;', '.ps-docnav a{display:block;padding:6px 12px;border-radius:0 8px 8px 0;');
// Shrink the logo on the narrowest phones so the menu button stays on screen.
// The frame style is lifted from an already-built page, so inject only once.
const LOGO_380 = '@media(max-width:380px){.ps-chrome img[data-logo]{height:30px!important}}';
const RAW_STYLE = FRAME_STYLE.includes(LOGO_380) ? FRAME_STYLE : FRAME_STYLE.replace(/<\/style>$/, LOGO_380 + '</style>');
const LANG_STYLE = RAW_STYLE.includes('.ps-lang-btn{') ? RAW_STYLE : RAW_STYLE.replace('</style>', LANG_CSS + '</style>');
// Search hits: the query words are wrapped in <mark> in titles and snippets.
const MARK_CSS = '.psr mark{background:color-mix(in srgb,var(--accent) 28%,transparent);color:var(--text);border-radius:3px;padding:0 1px}';
const MARK_STYLE = LANG_STYLE.includes('.psr mark{') ? LANG_STYLE : LANG_STYLE.replace('</style>', MARK_CSS + '</style>');
// Text read out for a link that opens a new tab, never drawn: out of the flow, so the header menu does not move.
const SR_CSS = '.ps-sr{position:absolute;width:1px;height:1px;margin:-1px;padding:0;border:0;overflow:hidden;clip:rect(0 0 0 0);clip-path:inset(50%);white-space:nowrap}';
const SR_STYLE = MARK_STYLE.includes('.ps-sr{') ? MARK_STYLE : MARK_STYLE.replace('</style>', SR_CSS + '</style>');
// The docs menu: always open beside the page, folded above it once the columns stack (880px, the frame's own
// breakpoint), so a phone shows the title first. Without JavaScript it stays open.
// data-side: the frame script is lifted below as the first bare <script> of a built page.
const SIDE_CSS = '.ps-side>summary{display:none}@media(max-width:880px){.ps-aside{padding:6px 28px!important}.ps-side>summary{display:list-item;padding:11px 0;font-size:14.5px;font-weight:600;color:var(--text);cursor:pointer}.ps-side[open]{padding-bottom:18px}}';
const SIDE_STYLE = SR_STYLE.includes('.ps-side>summary{') ? SR_STYLE : SR_STYLE.replace('</style>', SIDE_CSS + '</style>');
const SIDE_SCRIPT = "<script data-side>(function(d,m){(m.onchange=function(){d.open=!m.matches})()})(document.currentScript.previousElementSibling,matchMedia('(max-width:880px)'))</script>";
// The header menu gives way to the burger up to this width, where its links would wrap or push the buttons out (measured in EN and FR).
const NAV_BURGER_MAX = 1200;
const STYLE = SIDE_STYLE.replace(/@media\(max-width:\d+px\)\{\n\.ps-hdr-nav\{display:none!important\}/, `@media(max-width:${NAV_BURGER_MAX}px){\n.ps-hdr-nav{display:none!important}`)
  // The theme button turns into its icon at the same width, as its label hides there.
  .replace(/@media\(max-width:\d+px\)\{\.ps-th-btn\{width:34px;padding:0\}\}/, `@media(max-width:${NAV_BURGER_MAX}px){.ps-th-btn{width:34px;padding:0}}`);
// Inject hl() next to esc() and route the result title and snippet through it.
// Idempotent, since the frame script is lifted from an already-built page.
function highlightSearch(script) {
  if (script.includes('function hl(')) return script;
  const HL = String.raw`function hl(s,tk){var re=new RegExp('('+tk.map(function(t){return t.replace(/[.*+?^\${}()|[\]\\]/g,'\\$&')}).join('|')+')','gi');return s.split(re).map(function(p,i){return i%2?'<mark>'+esc(p)+'</mark>':esc(p)}).join('')}`;
  const OLD_ROW = `<div class="psr-t">'+esc(d.t)+'</div><div class="psr-x">…'+esc(sn)+'…</div>`;
  const NEW_ROW = `<div class="psr-t">'+hl(d.t,tk)+'</div><div class="psr-x">…'+hl(sn,tk)+'…</div>`;
  if (!script.includes(OLD_ROW) || !script.includes('function load(')) throw new Error('search script changed, update highlightSearch()');
  // Function replacers: HL holds "$&", which a string replacement would expand.
  return script.replace('function load(', () => HL + 'function load(').replace(OLD_ROW, () => NEW_ROW);
}
// The EN and FR inline scripts differ only in the search "No results" string,
// so derive FR from EN (avoids reading our own output for the FR frame).
const SCRIPT_EN = highlightSearch(grab('00-INDEX.html', /<script>[\s\S]*?<\/script>/));
const SCRIPT = { en: SCRIPT_EN, fr: SCRIPT_EN.replace('No results', 'Aucun résultat') };

// Static default for the theme pill: system mode (the inline script re-syncs at load).
const ICON_SYSTEM = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="13" rx="2"></rect><path d="M8 21h8M12 17v4"></path></svg>';
const GLOBE = '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9"></circle><path d="M3 12h18"></path><path d="M12 3c2.5 2.4 4 5.6 4 9s-1.5 6.6-4 9c-2.5-2.4-4-5.6-4-9s1.5-6.6 4-9z"></path></svg>';
// Language control: globe + horizontal-slide reveal, an <a> navigating to the
// same doc in the other language (active label at rest, target on hover).
const langCtl = (href, fr, target) => {
  const active = fr ? 'FR' : 'EN', aria = fr ? 'Changer de langue' : 'Switch language';
  return `<a data-plain data-lang-switch href="${href}" class="ps-lang-btn" aria-label="${aria}" title="${aria}"><span class="ps-lang-ico">${GLOBE}</span><span class="ps-lang-win"><span class="ps-lang-track"><span class="ps-lang-cell ps-lang-cur">${active}</span><span class="ps-lang-cell ps-lang-next">${target}</span></span></span></a>`;
};

// --- helpers ---
const plaintext = (html) =>
  html.replace(/<[^>]+>/g, ' ')
    .replace(/&amp;/g, '&').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&#39;/g, "'").replace(/&quot;/g, '"')
    .replace(/\s+/g, ' ').trim();

// PSMD emits cross-doc links as href="#/{ID}" data-doc="{ID}" data-anchor="{A}".
// Static pages use href="{flat}#{A}" (or "{flat}", or "/reference/[fr/]" for the index)
// with data-* dropped. Files stay X.html (GitHub Pages serves them at the extensionless path).
function rewriteContentLinks(html, lang) {
  return html.replace(/<a href="#\/([^"]*)" data-doc="[^"]*"(?: data-anchor="([^"]*)")?>/g,
    (_m, id, anchor) => `<a href="${hrefFor(id, lang)}${anchor ? '#' + anchor : ''}">`);
}

// Repo doc paths leak into the prose as visible text: a markdown link whose text
// is the path, an inline-code path, or a bare path. Replace the visible path with
// the doc's label (and a working link); leave non-doc paths (code dirs, schemas).
function relabelDocPaths(html, lang) {
  // links whose visible text is a repo doc path -> show the doc label instead
  html = html.replace(/<a href="([^"]*)">([^<]*\.md(?:#[^<]*)?)<\/a>/g, (m, href, text) => {
    const id = pathToId(text.trim());
    return id ? `<a href="${href}">${docLabel(id, lang)}</a>` : m;
  });
  // inline-code or bare path text -> link to the doc, labelled. The code tags carry the
  // .ps-ic class; matching a bare <code> left the opening in place but consumed the real
  // </code>, leaving the span open so everything after it rendered mono. Match the real
  // opening, and never strip just one tag of the pair. The anchor class is
  // unicode-aware: slug() keeps accented letters, so an ASCII-only \w stopped at
  // the first accent, pushed the </code> out of the match and (open XOR close)
  // then declined every FR section reference.
  // Inside an existing link (a text like "SCHEMA.md, carbon bounds") the path
  // only takes the label: a second <a> there would nest links.
  const PATH = /(<code class="ps-ic">)?((?:\.{0,2}\/)?(?:docs\/)?(?:FR\/)?(?:design\/)?[A-Za-z0-9_.-]+\.md(?:#[\p{L}\p{N}_.-]+)?)(<\/code>)?/gu;
  const relabel = (text, inLink) => text.replace(PATH, (m, open, p, close) => {
    const id = pathToId(p);
    if (!id) return m;
    if (Boolean(open) !== Boolean(close)) return m;
    if (inLink) return docLabel(id, lang);
    const anchor = (p.match(/#([\p{L}\p{N}_.-]+)/u) || [])[1];
    return `<a href="${hrefFor(id, lang)}${anchor ? '#' + anchor : ''}">${docLabel(id, lang)}</a>`;
  });
  return html.split(/(<a\b[^>]*>[\s\S]*?<\/a>)/).map((part, i) => {
    if (i % 2 === 0) return relabel(part, false);
    const open = part.indexOf('>') + 1;
    return part.slice(0, open) + relabel(part.slice(open, -4), true) + '</a>';
  }).join('');
}

// The mdrender slug() does not dedupe, so repeated headings emit duplicate ids.
// Suffix the 2nd+ occurrence (-2, -3, ...) in the content, and follow the rename
// through the toc entries and any in-content #anchor that targeted it (in order).
function dedupeSlugs(html, toc) {
  const seen = new Map();
  // rename heading ids in document order
  html = html.replace(/(<h[1-6] id=")([^"]*)(")/g, (m, pre, id, post) => {
    const n = (seen.get(id) || 0) + 1;
    seen.set(id, n);
    return n === 1 ? m : pre + id + '-' + n + post;
  });
  if ([...seen.values()].every((n) => n === 1)) return { html, toc }; // nothing duplicated
  // for each duplicated base id, the in-content anchor links and toc entries that
  // point at it must take the suffixed form for their 2nd+ occurrence, in order.
  const used = new Map();
  const next = (id) => { const n = (used.get(id) || 0) + 1; used.set(id, n); return n === 1 ? id : id + '-' + n; };
  // toc: data-anchor="{id}" / href="#{id}"
  const newToc = toc.map((t) => {
    if ((seen.get(t.id) || 0) <= 1) return t;
    return { ...t, id: next(t.id) };
  });
  // rebuild used counters for the html anchor pass (toc consumed them above only for dup ids)
  used.clear();
  html = html.replace(/(<a href="#)([^"]*)(" data-anchor=")([^"]*)(">)/g, (m, a, href, b, anchor, c) => {
    if ((seen.get(href) || 0) <= 1) return m;
    const r = next(href);
    return a + r + b + r + c;
  });
  return { html, toc: newToc };
}

const description = (html) => {
  const m = html.match(/<p class="ps-p">([\s\S]*?)<\/p>/);
  const t = m ? plaintext(m[1]) : '';
  return t.length > 152 ? t.slice(0, 152) + '…' : t;
};

// Match the original generator: attribute values escape only the quote that
// would close the attribute; &, <, > are left raw (HTML5-valid in "..." attrs).
const attr = (s) => s.replace(/"/g, '&quot;');

function sidebar(activeId, lang) {
  return REGISTRY.map((g) => {
    const open = groupOf(activeId) === g.key ? 'true' : 'false';
    const items = menuIds(g).map((id) =>
      `<a href="${hrefFor(id, lang)}" data-active="${id === activeId ? 'true' : 'false'}">${docLabel(id, lang)}</a>`).join('');
    return `<button type="button" class="ps-group-btn" data-open="${open}"><span>${groupLabel(g.key, lang)}</span><span class="ps-chev">&#8250;</span></button><nav class="ps-docnav" data-open="${open}">${items}</nav>`;
  }).join('');
}

const tocHtml = (toc) =>
  toc.map((t) => `<a href="#${t.id}" data-anchor="${t.id}" data-lvl="${t.lvl}">${t.txt}</a>`).join('');

// The renderer bakes one _dark diagram variant (rendered with theme:'dark').
// Emit both and let the [data-theme] CSS that swaps the logo pick the right one.
function diagramThemePair(html) {
  return html.replace(
    /<img class="ps-diagram" src="([^"]+?)_dark\.svg"([^>]*)>/g,
    (_m, base, rest) =>
      // A diagram drawn once for both themes has no _dark twin.
      !existsSync(join(MAIN, 'docs/diagrams/svg', `${base.split('/').pop()}_dark.svg`))
        ? `<img class="ps-diagram" src="${base}.svg"${rest}>`
        : `<img class="ps-diagram" data-diagram="light" src="${base}.svg"${rest}>` +
      `<img class="ps-diagram" data-diagram="dark" src="${base}_dark.svg"${rest}>`,
  );
}

function buildPage(id, lang) {
  const fr = lang === 'fr';
  const r = PSMD.render(readFileSync(mdSource(id, lang), 'utf8'), { id, lang, theme: 'dark', label: (x) => docLabel(x, lang) });
  const dd = dedupeSlugs(rewriteContentLinks(r.html, lang), r.toc);
  const content = legacyIds(anchorAliases(diagramThemePair(relabelDocPaths(dd.html, lang)).replace('</h1>', '</h1>' + synBanner(id, lang)), id, lang));
  const toc = dd.toc;

  const label = docLabel(id, lang);
  const title = `${label} · Perf Sentinel docs`;
  const desc = description(content);
  const f = flat(id);
  const enHref = hrefFor(id, 'en');
  const frHref = hrefFor(id, 'fr');
  const switchHref = hrefFor(id, fr ? 'en' : 'fr');
  const ui = UI[lang];
  const home = fr ? '/fr/' : '/', guide = fr ? '/fr/guide' : '/guide', syn = `/synoptique/?lang=${lang}`, src = fr ? '/fr/sources' : '/sources';
  const hasToc = toc.length > 1;

  const head =
    `<!DOCTYPE html><html lang="${lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">` +
    `<title>${title}</title><meta name="description" content="${attr(desc)}">` +
    altLinks(lang, { en: enHref, fr: frHref }) +
    `<meta property="og:type" content="article"><meta property="og:title" content="${attr(title)}"><meta property="og:description" content="${attr(desc)}">` +
    `<meta property="og:image" content="https://perf-sentinel.dev/assets/og-banner.png"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="427"><meta property="og:image:alt" content="Perf Sentinel"><meta name="theme-color" content="#0BA671">` +
    `<meta name="twitter:card" content="summary_large_image"><meta name="twitter:image" content="https://perf-sentinel.dev/assets/og-banner.png"><link rel="icon" type="image/svg+xml" href="/assets/favicon.svg"><link rel="stylesheet" href="/fonts/fonts.css">${STYLE}</head>`;

  // The header menu opens each page in a new tab, and says so to screen readers.
  const menu = [[home, ui.navHome], [guide, ui.navGuide], [syn, ui.navSyn], [src, ui.navSources]]
    .map(([href, label]) => `<a href="${href}" target="_blank" rel="noopener">${label} <span class="ps-sr">${ui.newTab}</span></a>`).join('');
  const header =
    `<header class="ps-chrome" style="position:sticky;top:0;z-index:50;background:color-mix(in srgb,var(--bg) 85%,transparent);backdrop-filter:blur(10px);border-bottom:1px solid var(--border)"><div style="max-width:1320px;margin:0 auto;padding:14px 28px;display:flex;align-items:center;gap:20px;position:relative"><input id="ps-navtoggle" type="checkbox" aria-hidden="true" style="display:none">` +
    `<a href="${home}" style="display:flex;align-items:center;flex:none"><img data-logo="light" src="/assets/logo-h-light.svg" alt="perf sentinel" style="height:38px;width:auto"><img data-logo="dark" src="/assets/logo-h-dark.svg" alt="perf sentinel" style="height:38px;width:auto"></a>` +
    `<span class="ps-hdr-badge" style="font-size:12px;color:var(--text-2);border:1px solid var(--border);border-radius:6px;padding:3px 9px">docs</span>` +
    `<nav class="ps-hdr-nav" style="display:flex;gap:20px;margin-left:6px;font-size:14.5px;font-weight:500;color:var(--text-2)">${menu}</nav>` +
    `<div style="margin-left:auto;display:flex;align-items:center;gap:12px;font-size:12px">` +
    `<div id="psSearchWrap" style="position:relative"><input id="psSearch" type="search" placeholder="${ui.search}" aria-label="${ui.searchLabel}" autocomplete="off"><div id="psResults" class="psr" style="display:none"></div></div>` +
    langCtl(switchHref, fr, ui.switchLabel) +
    `<button id="themeBtn" class="ps-th-btn" aria-label="Theme"><span class="ps-th-ico">${ICON_SYSTEM}</span><span class="ps-th-lbl">${fr ? 'Système' : 'System'}</span></button>` +
    `<a href="https://github.com/Institut-du-Numerique-Responsable/perf-sentinel" aria-label="Perf Sentinel on GitHub" style="display:flex;align-items:center;gap:8px;height:34px;box-sizing:border-box;font-size:13px;font-weight:600;color:#fff;background:#24292F;border:1px solid rgba(240,246,252,.18);border-radius:8px;padding:0 12px"><svg viewBox="0 0 24 24" width="17" height="17" fill="currentColor" aria-hidden="true"><path d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12"></path></svg><span class="gh-txt">GitHub</span></a>` +
    `<label for="ps-navtoggle" data-burger="" aria-label="Menu"><i></i></label>` +
    `</div>` +
    `<nav data-mobnav="" aria-label="Menu">${menu}</nav>` +
    `</div></header>`;

  const main =
    `<main class="ps-content" style="min-width:0;padding:40px 44px 96px"><div style="font-size:12.5px;color:var(--accent);letter-spacing:.03em;margin-bottom:18px">Documentation / ${label}</div><div class="ps-md">${content}</div></main>`;

  const tocCol = hasToc
    ? `<aside class="ps-toc-col ps-chrome" style="position:sticky;top:65px;align-self:start;height:calc(100vh - 65px);overflow-y:auto;padding:40px 28px 40px 8px"><div style="font-size:11px;letter-spacing:.07em;text-transform:uppercase;color:var(--text-2);padding:0 0 12px 12px">${ui.onPage}</div><nav class="ps-toc">${tocHtml(toc)}</nav></aside>`
    : '';

  const asideSidebar = `<aside class="ps-aside ps-chrome" style="position:sticky;top:65px;align-self:start;height:calc(100vh - 65px);overflow-y:auto;border-right:1px solid var(--border);padding:26px 16px 40px 28px"><details class="ps-side" open><summary>${ui.allPages}</summary>${sidebar(id, lang)}</details>${SIDE_SCRIPT}</aside>`;

  const L = ui.ft;
  // The outgoing-link arrow of site-chrome.mjs: inside the link, skipped by screen readers.
  const EXT = '<span data-arrow="ext" aria-hidden="true"> ↗</span>';
  const ftCol = (t, links) => `<div><div style="font-size:13px;font-weight:600;color:var(--text);margin-bottom:13px">${t}</div><div style="display:flex;flex-direction:column;gap:9px;font-size:14px;color:var(--text-2)">${links.map(([h, x]) => `<a href="${h}">${x}${h.startsWith('https://') ? EXT : ''}</a>`).join('')}</div></div>`;
  const footer =
    `<footer style="border-top:1px solid var(--border);background:var(--surface-2)"><div style="max-width:1320px;margin:0 auto;padding:48px 28px 36px">` +
    `<div data-grid="ftcols" style="display:grid;grid-template-columns:1.5fr 1fr 1fr 1fr;gap:32px">` +
    `<div><img data-logo="light" src="/assets/logo-h-light.svg" alt="perf sentinel" style="height:40px;width:auto"><img data-logo="dark" src="/assets/logo-h-dark.svg" alt="perf sentinel" style="height:40px;width:auto"><p style="margin:16px 0 0;font-size:13.5px;color:var(--text-2);max-width:240px;line-height:1.55">${L.tagline}</p></div>` +
    ftCol(L.product, [[home + '#detection', L.detection], [home + '#modes', L.execution], [fr ? '/fr/performance' : '/performance', L.perf], [home + '#greenops', L.greenops], [fr ? '/fr/comparison' : '/comparison', L.comparison], [fr ? '/fr/technologies' : '/technologies', L.tech]]) +
    ftCol(L.docs, [[guide + '#quickstart', L.quickstart], [guide + '#cli', L.cli], [guide + '#config', L.config], [guide + '#metrics', L.method], [src, L.sources], [fr ? '/fr/calculator' : '/calculator', L.calculator], [fr ? '/fr/standards' : '/standards', L.standards], [fr ? '/fr/rgesn' : '/rgesn', 'RGESN'], [fr ? '/fr/disclosure' : '/disclosure', L.disclosure]]) +
    ftCol(L.project, [['https://github.com/Institut-du-Numerique-Responsable/perf-sentinel', 'GitHub'], ['https://crates.io/crates/perf-sentinel', 'crates.io'], ['https://docs.rs/perf-sentinel-core', 'docs.rs'], [home + '#license', L.license], [home + '#security', L.security], [fr ? '/fr/references' : '/references', L.who], ['https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/blob/main/CONTRIBUTING.md#what-to-contribute-by-difficulty', L.contrib]]) +
    `</div>` +
    `<div style="display:flex;justify-content:space-between;gap:18px;margin-top:26px;flex-wrap:wrap;font-size:12.5px;color:var(--text-2)">` +
    `<div style="display:flex;flex-direction:column;gap:6px"><span>${L.copyright}</span><span style="display:flex;gap:14px"><a href="${lang === 'fr' ? '/mentions-legales' : '/legal-notice'}">${L.legal}</a><a href="${lang === 'fr' ? '/confidentialite' : '/privacy-policy'}">${L.privacy}</a></span></div>` +
    `<span>${L.credit}<a href="https://www.linkedin.com/in/gwendoline-meignen-b0224873/" target="_blank" rel="noopener" id="ftCredit">Gwendoline Meignen${EXT}</a></span>` +
    `</div></div></footer>`;

  return head +
    `<body><div data-ps-root data-theme="light"><div style="min-height:100vh;background-color:var(--bg);color:var(--text)">` +
    header +
    `<div class="ps-layout" style="max-width:1320px;margin:0 auto;display:grid;grid-template-columns:248px 1fr 232px;gap:0;align-items:start">` +
    asideSidebar + main + tocCol +
    `</div>` + footer + `</div></div>${SCRIPT[lang]}</body></html>`;
}

function searchIndex(lang) {
  return REGISTRY.flatMap(menuIds).map((id) => {
    const r = PSMD.render(readFileSync(mdSource(id, lang), 'utf8'), { id, lang, theme: 'dark', label: (x) => docLabel(x, lang) });
    const html = relabelDocPaths(rewriteContentLinks(r.html, lang), lang);
    const t = docLabel(id, lang);
    return { t, u: hrefFor(id, lang), x: (t + ' ' + plaintext(html)).slice(0, 2600) };
  });
}

// The old URL of a moved doc: a page that sends on to the new one with the same #hash, and a
// visible link for a browser without scripts. Not indexed.
function redirectPage(id, lang) {
  const to = MOVED[id].href[lang];
  return `<!DOCTYPE html><html lang="${lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">` +
    `<title>${docLabel(id, lang)} · Perf Sentinel docs</title><meta name="robots" content="noindex"><link rel="canonical" href="${to}">` +
    `<script>location.replace('${to}' + location.hash)</script></head><body><p><a href="${to}">${MOVED[id].text[lang]}</a></p></body></html>`;
}

// --- run ---
mkdirSync(join(REF, 'design'), { recursive: true });
mkdirSync(join(REF, 'fr', 'design'), { recursive: true });
for (const dir of [REF, join(REF, 'fr')]) for (const f of readdirSync(dir)) if (f.startsWith('design__')) rmSync(join(dir, f));
let n = 0;
for (const id of REGISTRY.flatMap((g) => g.items)) {
  writeFileSync(join(REF, `${flat(id)}.html`), buildPage(id, 'en')); n++;
  writeFileSync(join(REF, 'fr', `${flat(id)}.html`), buildPage(id, 'fr')); n++;
}
for (const id of Object.keys(MOVED)) {
  writeFileSync(join(REF, `${id}.html`), redirectPage(id, 'en'));
  writeFileSync(join(REF, 'fr', `${id}.html`), redirectPage(id, 'fr')); n += 2;
}
writeFileSync(join(REF, 'index.html'), buildPage('00-INDEX', 'en'));
writeFileSync(join(REF, 'fr', 'index.html'), buildPage('00-INDEX', 'fr'));
writeFileSync(join(REF, 'design', 'index.html'), buildPage('design/00-INDEX', 'en'));
writeFileSync(join(REF, 'fr', 'design', 'index.html'), buildPage('design/00-INDEX', 'fr'));
writeFileSync(join(REF, 'search.json'), JSON.stringify(searchIndex('en')));
writeFileSync(join(REF, 'fr', 'search.json'), JSON.stringify(searchIndex('fr')));
console.log(`wrote ${n} pages + 2 search indexes`);
