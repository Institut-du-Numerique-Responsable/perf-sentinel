// Model of the sources page: reads the engine's scientific sources registry
// (docs/SOURCES.md and its French mirror docs/FR/SOURCES-FR.md) into plain data.
// The structure is read line by line, in the way the engine's
// scripts/check_sources_registry.py does, and that script stays the authority:
// a change to the format lands there first, then here. It also checks the
// Rust constants of the "Figures" table, which this model does not read, and
// the passage of each claim, which the page does not check again.
// mdrender.js renders the inline text of the fields (links, code), never the
// structure. Pure: no page markup here.
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

export { escapeHtml } from './technologies-model.mjs';

// mdrender.js is a browser script: load it as build-reference.mjs does.
const SITE = join(dirname(fileURLToPath(import.meta.url)), '..');
const PSMD = new Function('window', 'document', `${readFileSync(join(SITE, 'mdrender.js'), 'utf8')};return window.PSMD;`)(
  {}, { createElement: () => ({}) });

// The closed lists, the same index being the same word in both languages and the
// English one the canonical value. The status list follows the "How to read an
// entry" table, each status with the family the overview groups it in.
const closedList = (en, fr) => en.map((label, i) => ({ en: label, fr: fr[i] }));
const STATUSES = [
  ['peer-reviewed journal', 'revue à comité de lecture', 'peer'],
  ['peer-reviewed conference', 'conférence à comité de lecture', 'peer'],
  ['peer-reviewed workshop', 'atelier à comité de lecture', 'peer'],
  ['preprint, not peer-reviewed', 'prépublication non relue', 'preprint'],
  ['standard or specification', 'norme ou spécification', 'standards'],
  ['institutional guidance', 'guide institutionnel', 'standards'],
  ['dataset', 'jeu de données', 'data'],
  ['thesis', 'mémoire ou thèse', 'preprint'],
  ['industry report', "rapport d'industrie", 'industry'],
  ['tool documentation', "documentation d'outil", 'industry'],
].map(([en, fr, family]) => ({ en, fr, family }));
const FAMILIES = ['peer', 'data', 'industry', 'standards', 'preprint'];
const READ_LEVELS = closedList(
  ['full text', 'some sections', 'abstract only', 'via', 'page checked'],
  ['texte intégral', 'quelques sections', 'résumé seulement', 'via', 'page consultée']);
const TERMS = closedList(['E', 'I', 'PUE', 'M', 'network', 'detection', 'model'], ['E', 'I', 'PUE', 'M', 'réseau', 'détection', 'modèle']);
const KINDS = closedList(['sourced', 'judgement'], ['sourcé', 'jugement']);
const CI_MARKS = closedList(['checked', 'not checked by CI'], ['vérifié', 'non vérifié par la CI']);
const closed = (value, list, lang) => list.find((x) => x[lang] === value)?.en ?? null;

// (attribute of an entry, label in the registry), in the order an entry lists them.
const FIELDS = {
  en: [['citation', 'Citation'], ['status', 'Status'], ['read', 'Read'], ['partsRead', 'Parts read'], ['notRead', 'Not read'],
    ['establishes', 'Establishes'],
    ['usedFor', 'Used in Perf Sentinel for'], ['doesNotSupport', 'Does not support']],
  fr: [['citation', 'Référence'], ['status', 'Statut'], ['read', 'Lecture'], ['partsRead', 'Parties lues'], ['notRead', 'Non lu'],
    ['establishes', 'Établit'],
    ['usedFor', 'Utilisée dans Perf Sentinel pour'], ['doesNotSupport', 'Ne soutient pas']],
};
const OPTIONAL = new Set(['partsRead', 'notRead', 'doesNotSupport']);
const NO_ENTRY = { en: 'No entry yet.', fr: "Aucune entrée pour l'instant." };
const USED_FOR = { en: 'Used for', fr: 'Utilisé pour' };
const NOT_CLAIMED = { en: 'What Perf Sentinel does not claim to know', fr: 'Ce que Perf Sentinel ne prétend pas savoir' };
const FIGURES = { en: 'Figures', fr: 'Chiffres' };
const HOW_TO_ADD = { en: 'How to add a source', fr: 'Ajouter une source' };
const HOW_TO_READ = { en: 'How to read an entry', fr: 'Lire une entrée' };
const CORRECTIONS = 'Corrections';
const NONE_CELL = '—';

const HEADING = /^(##|###) (.+?)\s*$/s;
const BULLET = /^- \*\*(.+?)\s*:\*\*\s*(.*?)\s*$/s;
const ANCHOR = /^<a id="([^"]+)"><\/a>\s*$/s; // an alias kept for an old heading
const LINK = /\[[^\]]+\]\(#([^)\s]+)\)/g;
const NUM = '-?[0-9][0-9_]*(?:\\.[0-9_]*)?(?:[eE][+-]?[0-9]+)?';
const VALUE = `\\(\\s*${NUM}\\s*,\\s*${NUM}\\s*\\)|${NUM}`;
// A machine cell: numbers or `(low, high)` pairs joined by "; ", one per constant, then an optional unit.
const MACHINE = new RegExp(`^(?<values>(?:${VALUE})(?:; (?:${VALUE}))*)(?: (?<unit>[^\\d\\s(]\\S*))?$`);

const links = (text) => [...text.matchAll(LINK)].map((m) => m[1]);
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

// The anchor mdrender.js gives a heading, GitHub's rule that the docs link
// against, so that an entry key is byte for byte the anchor of its heading.
const headingIds = (heading) => /^<h3 id="([^"]*)"(?: data-id0="([^"]*)")?/.exec(PSMD.render(`### ${heading}`, { id: 'SOURCES', lang: 'en' }).html);
export const slug = (heading) => headingIds(heading)[1];
// The anchor the same heading had before "_" stayed in ids (mdrender.js, slug0): links published then still use it.
export const legacySlug = (heading) => headingIds(heading)[2] ?? slug(heading);

// The inline markup of a field through mdrender.js, without its paragraph. Links
// come out as mdrender writes them (href="#/ID" data-doc data-anchor), for the
// page to rewrite. A text that opens a block there (a list, a heading) is refused:
// `where` names it in the problem list ('<title>: <Field>'), and it renders as ''.
function inline(text, lang, problems, where) {
  if (!text.trim()) return '';
  const m = /^<p class="ps-p">([\s\S]*)<\/p>$/.exec(PSMD.render(text, { id: 'SOURCES', lang }).html);
  // A word joiner after the slash keeps a ×/÷ factor on one line: browsers may break after a slash.
  if (m && !m[1].includes('<p class="ps-p">')) return m[1].replaceAll('×/÷', '×/\u2060÷'); // one paragraph, not two glued
  problems.push(`field: ${where} is not an inline text`);
  return '';
}

// The prose of a section, its raw lines cut into paragraphs, bullet lists and numbered lists. Headings
// and HTML blocks (the sources map) stay out. Tables and the indented template stay out
// too, unless `rich`: then a table is { table: { head, rows } } and the template { code }.
function proseBlocks(lines, lang, problems, section, rich = false) {
  const blocks = [];
  let open = null; // the paragraph, list, table or code block being read
  let skip = false; // inside an HTML block, which runs to the next blank line
  for (const line of lines) {
    if (open?.code !== undefined && (!line.trim() || line.startsWith('    '))) { open.code += `\n${line.slice(4)}`; continue; }
    if (!line.trim()) { open = null; skip = false; continue; }
    if (rich && line.startsWith('|')) {
      if (!open?.cells) blocks.push(open = { cells: [] });
      open.cells.push(line.trim().replace(/^\||\|$/g, '').split('|').map((c) => c.trim()));
      continue;
    }
    if (rich && !open && line.startsWith('    ')) { blocks.push(open = { code: line.slice(4) }); continue; }
    const quoted = /^> ?(.*)$/.exec(line); // a GitHub alert: "> [!NOTE]", then its text on "> " lines
    if (quoted) {
      if (/^\[!NOTE\]$/.test(quoted[1].trim())) { blocks.push(open = { note: '' }); continue; }
      if (open?.note !== undefined) { open.note += open.note ? `\n${quoted[1]}` : quoted[1]; continue; }
    }
    if (skip || (!open && /^(#|\||\s*<|    )/.test(line))) { open = null; skip = /^\s*</.test(line) || skip; continue; }
    const item = /^(?:- |(\d+)\. )(.*)$/.exec(line);
    if (item) {
      const ordered = item[1] !== undefined; // "1. " opens a numbered list, "- " a bullet list
      if (!open?.items || open.ordered !== ordered) blocks.push(open = { items: [], ordered });
      open.items.push(item[2]);
    } else if (open?.text !== undefined) open.text += `\n${line}`;
    else blocks.push(open = { text: line });
  }
  const cell = (t) => inline(t, lang, problems, `${section}: table cell`);
  return blocks.map((b) => {
    if (b.cells) return { table: { head: b.cells[0].map(cell), rows: b.cells.slice(2).map((r) => r.map(cell)) } }; // past the separator
    if (b.code !== undefined) return { code: b.code.replace(/\n+$/, '') };
    if (b.note !== undefined) return { note: inline(b.note, lang, problems, `${section}: note`) };
    if (b.items) return { items: b.items.map((t) => inline(t, lang, problems, `${section}: list item`)), ...(b.ordered && { ordered: true }) };
    return { html: inline(b.text, lang, problems, `${section}: paragraph`) };
  });
}

// The canonical level the `Read` line opens with, '' when it opens with none.
// "via" must name its source, the other levels end at a word boundary.
const opens = (read, level, lang) => read.startsWith(level[lang])
  && (level.en === 'via' ? /^ [^\s,;.]/ : /^(?![\p{L}\p{N}_-])/u).test(read.slice(level[lang].length));
const readLevel = (read, lang) => READ_LEVELS.find((level) => opens(read, level, lang))?.en ?? '';

const newDomain = (name, key = '') => ({ name, key, keys: [], empty: false, usedFor: '' });

export function parseRegistry(text, lang) {
  const reg = { lang, entries: new Map(), domains: [], figures: [], notClaimed: [], corrections: [], problems: [] };
  // The raw lines of the sections whose prose the page quotes, by section name ('' is the text before any `##`).
  const proseOf = { '': 'intro', [HOW_TO_READ[lang]]: 'howToRead', [HOW_TO_ADD[lang]]: 'howToAdd', [NOT_CLAIMED[lang]]: 'notClaimed', [FIGURES[lang]]: 'figures', [CORRECTIONS]: 'corrections' };
  const prose = { intro: [], howToRead: [], howToAdd: [], notClaimed: [], figures: [], corrections: [] };
  const attrs = new Map(FIELDS[lang].map(([attr, label]) => [label, attr]));
  const usedFor = new RegExp(`^\\*${USED_FOR[lang]}\\s*:\\*\\s*(.*?)\\s*$`, 's');
  const sections = [newDomain('')]; // the first one holds the text before any `##`
  const tables = new Map([[FIGURES[lang], []], [CORRECTIONS, []]]); // the table lines of the two sections
  let entry = null;
  let seen = new Set(); // the field labels of the current entry
  let anchor = null; // the `<a id>` of the last non-blank line
  for (const line of text.split('\n')) {
    const heading = HEADING.exec(line);
    const here = sections.at(-1);
    let m;
    // The not-claimed section's prose ends at its first item.
    if (!heading && Object.hasOwn(proseOf, here.name) && !(here.name === NOT_CLAIMED[lang] && reg.notClaimed.length)) prose[proseOf[here.name]].push(line);
    if (heading?.[1] === '##') {
      // An English `<a id>` is an alias for an old anchor, a French one carries the English key.
      sections.push(newDomain(heading[2], lang === 'fr' && anchor ? anchor[1] : slug(heading[2])));
      entry = null;
    } else if (tables.has(here.name) && line.startsWith('|')) {
      tables.get(here.name).push(line);
    } else if (here.name === NOT_CLAIMED[lang]) {
      if (heading) reg.notClaimed.push({ title: heading[2], body: '' });
      else if (line.trim() && !ANCHOR.test(line) && reg.notClaimed.length) reg.notClaimed.at(-1).body = `${reg.notClaimed.at(-1).body} ${line.trim()}`.trim();
    } else if (entry === null && (m = usedFor.exec(line))) {
      here.usedFor = m[1];
    } else if (heading) {
      const key = slug(heading[2]);
      entry = { key, title: heading[2], domain: here.name, domainIndex: -1, citation: '', status: '', read: '', readLevel: '', partsRead: null, notRead: null, establishes: '', usedFor: '', doesNotSupport: null };
      if (reg.entries.has(key)) {
        reg.problems.push(`duplicate: ${heading[2]}`); // the copy is thrown away, so it cannot overwrite the first
      } else {
        reg.entries.set(key, entry);
        here.keys.push(key);
      }
      seen = new Set();
    } else if (line.trim() === NO_ENTRY[lang]) {
      here.empty = true;
    } else if (entry && (m = BULLET.exec(line))) {
      if (seen.has(m[1])) reg.problems.push(`field: ${entry.title}: ${m[1]} repeated`);
      else if (attrs.has(m[1])) { seen.add(m[1]); entry[attrs.get(m[1])] = m[2]; }
      else reg.problems.push(`field: ${entry.title}: unknown field '${m[1]}'`);
    } else if (entry && line.trim() && !ANCHOR.test(line)) {
      reg.problems.push(`field: ${entry.title}: unexpected line '${line.trim().slice(0, 40)}'`);
    }
    if (line.trim()) anchor = ANCHOR.exec(line);
  }
  reg.domains = sections.filter((d) => d.keys.length || d.empty);
  reg.domains.forEach((d, i) => d.keys.forEach((k) => { reg.entries.get(k).domainIndex = i; }));
  const p = reg.problems;
  for (const d of reg.domains) d.html = { usedFor: inline(d.usedFor, lang, p, `${d.name}: ${USED_FOR[lang]}`) };
  for (const e of reg.entries.values()) finishEntry(e, lang, p);
  for (const row of tables.get(FIGURES[lang]).slice(2)) parseFigure(row, lang, reg); // past the header and its separator
  for (const row of tables.get(CORRECTIONS).slice(2)) parseCorrection(row, lang, reg);
  for (const c of reg.notClaimed) {
    c.links = links(c.body);
    c.html = { body: inline(c.body, lang, p, `${c.title}: text`) };
  }
  reg.prose = Object.fromEntries(Object.entries(prose).map(([k, lines]) => [k, proseBlocks(lines, lang, p, k, k === 'howToRead')]));
  return reg;
}

function finishEntry(e, lang, problems) {
  const status = STATUSES.find((s) => s[lang] === e.status);
  const label = Object.fromEntries(FIELDS[lang]);
  e.readLevel = readLevel(e.read, lang);
  e.statusKey = status?.en ?? '';
  e.family = status?.family ?? '';
  e.html = Object.fromEntries(['citation', 'read', 'partsRead', 'notRead', 'establishes', 'usedFor', 'doesNotSupport']
    .map((f) => [f, e[f] === null ? null : inline(e[f], lang, problems, `${e.title}: ${label[f]}`)]));
}

const cellsOf = (row) => row.trim().replace(/^\|+|\|+$/g, '').split('|').map((c) => c.trim());

function parseFigure(row, lang, reg) {
  const cells = cellsOf(row);
  if (cells.length !== 10) {
    reg.problems.push(`figure: '${row.trim().slice(0, 40)}': ${cells.length} cells, 10 expected`);
    return;
  }
  const [shown, machine, rawIdent, file, term, kind, why, restsOn, notSupportedBy, ci] = cells;
  const ident = rawIdent.replaceAll('`', '');
  const fig = {
    ident, shown, machine: null, unit: null, file: /^`([^`]+)`$/.exec(file)?.[1] ?? file,
    term: closed(term, TERMS, lang) ?? '', kind: closed(kind, KINDS, lang) ?? '', why,
    restsOn: [], notSupportedBy: [], ciChecked: closed(ci, CI_MARKS, lang) === 'checked',
    html: { shown: inline(shown, lang, reg.problems, `${ident}: Shown`), file: inline(file, lang, reg.problems, `${ident}: File`), why: inline(why, lang, reg.problems, `${ident}: Why`) },
  };
  if (machine !== NONE_CELL) {
    const m = MACHINE.exec(machine);
    [fig.machine, fig.unit] = m ? [m.groups.values, m.groups.unit ?? null] : [machine.replaceAll('`', ''), null];
  }
  for (const [label, value, list] of [['Term', term, TERMS], ['Kind', kind, KINDS], ['CI', ci, CI_MARKS]]) {
    if (closed(value, list, lang) === null) reg.problems.push(`figure: ${ident}: ${label} '${value}' is not in the closed list`);
  }
  for (const [label, cell, keys] of [['Rests on', restsOn, fig.restsOn], ['Not supported by', notSupportedBy, fig.notSupportedBy]]) {
    if (cell === NONE_CELL) continue;
    const anchors = links(cell);
    if (cell.replace(LINK, '').replaceAll(',', '').trim() || !anchors.length) {
      reg.problems.push(`figure: ${ident}: ${label} is not a list of entry links or ${NONE_CELL}`);
    }
    for (const a of anchors) {
      if (reg.entries.has(a)) keys.push(a);
      else reg.problems.push(`figure-key: ${ident}: ${a}`);
    }
  }
  if (fig.kind === 'sourced' && !fig.restsOn.length) reg.problems.push(`figure: ${ident}: sourced but rests on nothing`);
  if (reg.figures.some((f) => f.ident === ident)) reg.problems.push(`figure: ${ident}: duplicate`);
  reg.figures.push(fig);
}

// A row of the "Corrections" table, which the engine checker does not read.
function parseCorrection(row, lang, reg) {
  const cells = cellsOf(row);
  if (cells.length !== 4) {
    reg.problems.push(`correction: '${row.trim().slice(0, 40)}': ${cells.length} cells, 4 expected`);
    return;
  }
  const [when, published, corrected, ref] = cells;
  const cell = (text, column) => inline(text, lang, reg.problems, `correction ${when}: ${column}`);
  reg.corrections.push({ when, published, corrected, ref, html: { published: cell(published, 'published'), corrected: cell(corrected, 'corrected'), ref: cell(ref, 'ref') } });
}

function registryProblems(reg) {
  const out = [...reg.problems];
  if (!reg.entries.size) out.push('registry: no entry found');
  for (const e of reg.entries.values()) {
    for (const [attr, label] of FIELDS[reg.lang]) {
      if (!OPTIONAL.has(attr) && !e[attr]) out.push(`field: ${e.title}: ${label} missing`);
    }
    // Parts read and not read say what a partial reading covers: a full text has no parts.
    const label = Object.fromEntries(FIELDS[reg.lang]);
    if (e.readLevel !== 'full text') {
      for (const a of ['partsRead', 'notRead']) if (!e[a]) out.push(`field: ${e.title}: ${label[a]} missing`);
    } else if (e.partsRead !== null) out.push(`field: ${e.title}: ${label.partsRead} not allowed with full text`);
    if (e.status && !e.statusKey) out.push(`status: ${e.title}: '${e.status}' is not in the closed list`);
    if (e.read && !e.readLevel) out.push(`read: ${e.title}: '${e.read.slice(0, 60)}' is not a read level`);
  }
  for (const d of reg.domains) {
    if (d.keys.length && !d.usedFor) out.push(`domain: ${d.key}: ${USED_FOR[reg.lang]} missing`);
  }
  for (const c of reg.notClaimed) {
    out.push(...c.links.filter((a) => !reg.entries.has(a)).map((a) => `claim-key: ${a}`));
    if (!c.links.length) out.push(`claim: ${c.title}: no entry link`);
  }
  return out;
}

function mirrorFigures(en, fr) {
  const frFigures = new Map(fr.figures.map((f) => [f.ident, f]));
  const enIdents = new Set(en.figures.map((f) => f.ident));
  const out = en.figures.filter((f) => !frFigures.has(f.ident)).map((f) => `mirror: ${f.ident}: missing in FR`);
  out.push(...fr.figures.filter((f) => !enIdents.has(f.ident)).map((f) => `mirror: ${f.ident}: missing in EN`));
  for (const a of en.figures.filter((f) => frFigures.has(f.ident))) {
    const b = frFigures.get(a.ident);
    const pairs = {
      machine: [[a.machine, a.unit], [b.machine, b.unit]], file: [a.file, b.file], kind: [a.kind, b.kind],
      term: [a.term, b.term], CI: [a.ciChecked, b.ciChecked], 'rests on': [a.restsOn, b.restsOn],
      'not supported by': [a.notSupportedBy, b.notSupportedBy],
    };
    out.push(...Object.entries(pairs).filter(([, [x, y]]) => !same(x, y)).map(([what]) => `mirror: ${a.ident}: ${what} differs`));
  }
  return out;
}

// What must match between the two languages, null when one side is invalid.
const kinds = (e) => ({ status: e.statusKey || null, 'read level': e.readLevel || null, domain: e.domainIndex });

// Every structural problem of the two registries, in the engine checker's wording.
function problemsOf(en, fr) {
  const out = [...registryProblems(en), ...registryProblems(fr).map((line) => `${line} (FR)`)];
  // The twin of an entry is the entry of the same heading, as in the engine checker.
  const [enTitles, frTitles] = [en, fr].map((reg) => new Map([...reg.entries.values()].map((e) => [e.title, e])));
  out.push(...[...enTitles.keys()].filter((t) => !frTitles.has(t)).map((t) => `mirror: ${t}: missing in FR`));
  out.push(...[...frTitles.keys()].filter((t) => !enTitles.has(t)).map((t) => `mirror: ${t}: missing in EN`));
  for (const [title, a] of enTitles) {
    const b = frTitles.get(title);
    if (!b) continue;
    // The same index is the same word, so a pair is compared only when both sides are valid.
    const [ka, kb] = [kinds(a), kinds(b)];
    out.push(...Object.keys(ka).filter((what) => ka[what] !== null && kb[what] !== null && ka[what] !== kb[what]).map((what) => `mirror: ${a.title}: ${what} differs`));
    if ((a.doesNotSupport !== null) !== (b.doesNotSupport !== null)) {
      out.push(`mirror: ${a.title}: Does not support only in ${a.doesNotSupport !== null ? 'EN' : 'FR'}`);
    }
  }
  const frDomains = new Set(fr.domains.map((d) => d.key));
  out.push(...en.domains.filter((d) => !frDomains.has(d.key)).map((d) => `mirror: ${d.key}: domain anchor missing in FR`));
  if (!same(en.notClaimed.map((c) => c.links), fr.notClaimed.map((c) => c.links))) out.push('mirror: not-claimed: links differ');
  return [...out, ...mirrorFigures(en, fr)];
}

const tally = (names, values) => Object.fromEntries(names.map((n) => [n, values.filter((v) => v === n).length]));

function publicRegistry(reg) {
  const entries = [...reg.entries.values()];
  const { lang, domains, figures, notClaimed, corrections, prose } = reg;
  const counts = {
    total: entries.length,
    byStatus: tally(STATUSES.map((s) => s.en), entries.map((e) => e.statusKey)),
    byFamily: tally(FAMILIES, entries.map((e) => e.family)),
    byReadLevel: tally(READ_LEVELS.map((l) => l.en), entries.map((e) => e.readLevel)),
    judgement: figures.filter((f) => f.kind === 'judgement').length,
    sourced: figures.filter((f) => f.kind === 'sourced').length,
  };
  return { lang, entries, domains, figures, notClaimed, corrections, prose, counts };
}

// Both registries from their texts. Throws one Error listing every problem.
export function parseRegistries(enText, frText) {
  const en = parseRegistry(enText, 'en');
  const fr = parseRegistry(frText, 'fr');
  const problems = problemsOf(en, fr);
  if (problems.length) throw new Error(`the sources registry has ${problems.length} problem${problems.length > 1 ? 's' : ''}:\n${problems.join('\n')}`);
  return { en: publicRegistry(en), fr: publicRegistry(fr) };
}

const readText = (path) => {
  try {
    return readFileSync(path, 'utf8');
  } catch (e) {
    throw new Error(`cannot read ${path}: ${e.message}`);
  }
};

export function loadRegistry(engineDir) {
  return parseRegistries(readText(join(engineDir, 'docs/SOURCES.md')), readText(join(engineDir, 'docs/FR/SOURCES-FR.md')));
}

// The family the overview groups a status in. The status is the label of either language.
export function statusFamily(status) {
  const found = STATUSES.find((s) => s.en === status || s.fr === status);
  if (!found) throw new Error(`'${status}' is not in the closed list`);
  return found.family;
}
