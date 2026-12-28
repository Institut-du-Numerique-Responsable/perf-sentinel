import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { escapeHtml, loadRegistry, parseRegistries, statusFamily } from './sources-model.mjs';

const FIXTURES = join(dirname(fileURLToPath(import.meta.url)), 'fixtures/sources');
const EN = readFileSync(join(FIXTURES, 'SOURCES.md'), 'utf8');
const FR = readFileSync(join(FIXTURES, 'SOURCES-FR.md'), 'utf8');
const load = (en = EN, fr = FR) => parseRegistries(en, fr);
// The text with `from` (which must occur once) replaced, to break one rule at a time.
const edit = (text, from, to) => {
  assert.equal(text.split(from).length, 2, `'${from}' must occur once`);
  return text.replace(from, to);
};

const KEYS = [
  'hackenberg-et-al-2015', 'schöne-et-al-2021', 'raffin-et-al-2025', 'guan-et-al-2023', 'moawad-et-al-2026',
  'perdigão-batista-et-al-2026', 'mytton-et-al-2024', 'ember-2025', 'uptime-institute-2025', 'aws-2024',
  'boavizta', 'unepsetac-2011', 'ghg-protocol-2011', 'tsirogiannis-et-al-2010', 'ruch-2025',
];

test('parses every entry with its exact key', () => {
  const { en, fr } = load();
  assert.deepEqual(en.entries.map((e) => e.key), KEYS);
  assert.deepEqual(fr.entries.map((e) => e.key), KEYS, 'the same anchors in French');
  const schone = en.entries.find((e) => e.key === 'schöne-et-al-2021');
  assert.equal(schone.title, 'Schöne et al. 2021');
  assert.equal(schone.key, schone.key.normalize('NFC'));
  assert.deepEqual([schone.status, schone.readLevel, schone.domain], ['peer-reviewed conference', 'full text', 'Energy measurement and power models']);
  assert.equal(fr.entries.find((e) => e.key === 'schöne-et-al-2021').status, 'conférence à comité de lecture');
});

test('counts by family', () => {
  const { en, fr } = load();
  const family = { peer: 7, data: 1, industry: 3, standards: 2, preprint: 2 };
  assert.deepEqual(en.counts.byFamily, family);
  assert.deepEqual(fr.counts.byFamily, family);
  assert.equal(en.counts.total, 15);
  assert.equal(en.counts.byStatus['peer-reviewed conference'], 3);
  assert.equal(en.counts.byStatus.thesis, 1);
  assert.deepEqual(en.counts.byReadLevel, { 'full text': 6, 'some sections': 3, 'abstract only': 4, via: 1, 'page checked': 1 });
  assert.deepEqual(fr.counts.byReadLevel, en.counts.byReadLevel, 'a read level counts the same in French');
  assert.deepEqual([en.counts.judgement, en.counts.sourced], [10, 4]);
});

test('rejects an unknown status', () => {
  assert.throws(
    () => load(edit(EN, '**Status:** peer-reviewed workshop\n- **Read:** full text, author copy', '**Status:** peer-reviewd workshop\n- **Read:** full text, author copy')),
    /status: Hackenberg et al\. 2015: 'peer-reviewd workshop' is not in the closed list/);
});

test('figure without grounds keeps its not-supported list', () => {
  const { en, fr } = load();
  for (const reg of [en, fr]) {
    const measured = reg.figures.find((f) => f.ident === 'HOST_MEASURED');
    assert.deepEqual(measured.restsOn, []);
    assert.deepEqual(measured.notSupportedBy, ['raffin-et-al-2025', 'guan-et-al-2023']);
    const sql = reg.figures.find((f) => f.ident.startsWith('SQL_SELECT_COEFF'));
    assert.deepEqual([sql.restsOn.length, sql.notSupportedBy], [0, ['tsirogiannis-et-al-2010']]);
  }
});

test('fr and en share keys', () => {
  const ruch = /### Ruch 2025\n[\s\S]*?\n\n(?=<a id=|## )/;
  assert.throws(() => load(EN, FR.replace(ruch, '')), /mirror: Ruch 2025: missing in FR/);
  assert.throws(() => load(EN.replace(ruch, ''), FR), /mirror: Ruch 2025: missing in EN/);
  assert.throws(() => load(EN, edit(FR, '### Ruch 2025', '### Ruch 2026')), /missing in FR[\s\S]*missing in EN/);
});

test('an error lists every problem, not the first', () => {
  const en = edit(edit(EN, '- **Status:** thesis', '- **Status:** essay'), '- **Read:** abstract only, through the OST', '- **Read:** skimmed, through the OST');
  assert.throws(() => load(en), (e) => {
    assert.match(e.message, /^the sources registry has 2 problems:/);
    assert.match(e.message, /status: Ruch 2025: 'essay' is not in the closed list/);
    assert.match(e.message, /read: Ruch 2025: 'skimmed, through the OST/);
    assert.doesNotMatch(e.message, /differs/, 'a side that is invalid is not compared with its twin');
    return true;
  });
});

test('rejects a missing, repeated or unknown field and a stray line', () => {
  const field = '- **Establishes:** Performance and energy';
  const fieldLine = EN.split('\n').find((l) => l.startsWith(field));
  assert.throws(() => load(edit(EN, `${fieldLine}\n`, '')), /field: Ruch 2025: Establishes missing/);
  assert.throws(() => load(edit(EN, fieldLine, `${fieldLine}\n${fieldLine}`)), /field: Ruch 2025: Establishes repeated/);
  assert.throws(() => load(edit(EN, field, '- **Reviewed:** yes\n' + field)), /field: Ruch 2025: unknown field 'Reviewed'/);
  assert.throws(() => load(edit(EN, field, 'a stray line\n' + field)), /field: Ruch 2025: unexpected line 'a stray line'/);
});

test('rejects a duplicate heading', () => {
  assert.throws(() => load(edit(EN, '### Ruch 2025', '### Boavizta')), /duplicate: Boavizta/);
});

test('rejects a read level that is not closed, and via without a source', () => {
  assert.throws(() => load(edit(EN, '- **Read:** abstract only, through the OST', '- **Read:** full texts, through the OST')), /read: Ruch 2025: 'full texts/);
  assert.throws(() => load(edit(EN, '- **Read:** abstract only, through the OST', '- **Read:** via, through the OST')), /read: Ruch 2025: 'via, through/);
});

test('reads the read level in French as the English one', () => {
  const { en, fr } = load();
  assert.deepEqual(fr.entries.map((e) => e.readLevel), en.entries.map((e) => e.readLevel));
  assert.ok(en.entries.some((e) => e.readLevel === 'via' && e.read.startsWith('via ')));
  assert.ok(fr.entries.some((e) => e.read.startsWith('via ') && e.readLevel === 'via'));
  assert.ok(fr.entries.some((e) => e.read.startsWith('texte intégral') && e.readLevel === 'full text'));
});

test('a figure citing no entry is refused, with the anchor named', () => {
  assert.throws(() => load(edit(EN, '| [Ember 2025](#ember-2025) | [Ember 2025](#ember-2025) |', '| [Ember 2025](#ember-2025) | [Ember](#ember-2024) |')), /figure-key: CARBON_TABLE_VINTAGE: ember-2024/);
  assert.throws(() => load(edit(EN, '| [Uptime Institute 2025](#uptime-institute-2025) | — | checked |', '| — | — | checked |')), /figure: GENERIC_PUE: sourced but rests on nothing/);
  assert.throws(() => load(edit(EN, '| [Boavizta](#boavizta) | [Boavizta](#boavizta) | checked |', '| Boavizta | [Boavizta](#boavizta) | checked |')), /figure: K_EMBODIED: Rests on is not a list of entry links or —/);
});

test('rejects a figure cell outside the closed lists and a short row', () => {
  assert.throws(() => load(edit(EN, '| E | judgement | The calibration', '| E | opinion | The calibration')), /figure: K_E_IO_PROXY_CALIBRATED: Kind 'opinion' is not in the closed list/);
  assert.throws(() => load(edit(EN, '`score/carbon_data.rs` | I | sourced', '`score/carbon_data.rs` | X | sourced')), /figure: CARBON_TABLE_VINTAGE: Term 'X' is not in the closed list/);
  assert.throws(() => load(edit(EN, '| ×/÷3 | 3 |', '| 3 |')), /figure: '\| 3 \| `K_EMBODIED`.*: 9 cells, 10 expected/);
});

test('rejects a figure the other language lacks or words differently', () => {
  assert.throws(() => load(EN, FR.replace(/^\| ×\/÷3 \| 3 .*\n/m, '')), /mirror: K_EMBODIED: missing in FR/);
  assert.throws(() => load(edit(EN, '| ×/÷3 | 3 |', '| ×/÷3 | 4 |'), FR), /mirror: K_EMBODIED: machine differs/);
  assert.throws(() => load(edit(EN, '| [Boavizta](#boavizta) | [Boavizta](#boavizta) | checked |', '| [Boavizta](#boavizta) | — | checked |'), FR), /mirror: K_EMBODIED: not supported by differs/);
  assert.throws(() => load(edit(EN, '| [Boavizta](#boavizta) | [Boavizta](#boavizta) | checked |', '| [Boavizta](#boavizta) | [Boavizta](#boavizta) | not checked by CI |'), FR), /mirror: K_EMBODIED: CI differs/);
});

test('reads the cells of a figure, whatever its idents and values', () => {
  const { en, fr } = load();
  const figure = (reg, ident) => reg.figures.find((f) => f.ident === ident);
  assert.equal(en.figures.length, 14);
  const pair = figure(en, 'K_E_CLOUD_SPECPOWER, HOST_MODELED');
  assert.deepEqual([pair.machine, pair.unit, pair.term, pair.kind, pair.ciChecked], ['2; (2, 2)', null, 'E', 'judgement', true]);
  const io = figure(en, 'ENERGY_PER_IO_OP_KWH');
  assert.deepEqual([io.machine, io.unit, io.shown], ['1e-7', 'kWh', '1e-7 kWh per operation']);
  assert.deepEqual([figure(en, 'FLAT_YEAR_PROFILES').machine, figure(en, 'FLAT_YEAR_PROFILES').unit], [null, null]);
  const vintage = figure(en, 'CARBON_TABLE_VINTAGE');
  assert.deepEqual([vintage.machine, vintage.ciChecked, vintage.restsOn, vintage.notSupportedBy], ['ember-2025', false, ['ember-2025'], ['ember-2025']]);
  assert.equal(figure(en, 'Provider::pue').machine, '1.15; 1.09; 1.17; 1.24; 1.375');
  assert.equal(figure(en, 'K_E_RAPL').file, 'score/uncertainty.rs');
  const hub = en.figures.find((f) => f.ident.startsWith('HighIntensityRatio'));
  assert.ok(hub.file.startsWith('Hub, ['), 'a file that is not one code span stays as written');
  assert.match(hub.html.file, /<a href="https:\/\/github\.com\/[^"]+IncidentLinkRules\.cs"[^>]*><code class="ps-ic">Links\/IncidentLinkRules\.cs<\/code><\/a>/);
  // the closed words are canonical in both languages
  const french = figure(fr, 'K_E_CLOUD_SPECPOWER, HOST_MODELED');
  assert.deepEqual([french.term, french.kind, french.ciChecked, french.machine], ['E', 'judgement', true, '2; (2, 2)']);
  assert.equal(figure(fr, 'FLAT_YEAR_PROFILES').ciChecked, false);
  assert.equal(figure(fr, 'ENERGY_PER_IO_OP_KWH').shown, '1e-7 kWh par opération', 'what is shown is the language\'s own text');
});

test('domains carry the English anchor, a used-for line and the empty ones', () => {
  const { en, fr } = load();
  assert.deepEqual(fr.domains.map((d) => d.key), en.domains.map((d) => d.key));
  assert.deepEqual(en.domains.map((d) => d.key), [
    'energy-measurement-and-power-models', 'grid-carbon-intensity-pue-and-grid-data',
    'life-cycle-embodied-carbon-and-accounting-frameworks', 'database-and-software-energy',
    'statistics-correlation-rates-and-proportions']);
  assert.equal(fr.domains[0].name, "Mesure de l'énergie et modèles de puissance");
  assert.deepEqual(en.domains.map((d) => d.keys.length), [7, 3, 3, 2, 0]);
  assert.deepEqual(en.domains.map((d) => d.empty), [false, false, false, false, true]);
  assert.match(en.domains[0].usedFor, /^the energy term E/);
  assert.match(fr.domains[0].usedFor, /^le terme d'énergie E/);
  assert.deepEqual(en.entries.map((e) => e.domainIndex), [0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3]);
  assert.throws(() => load(edit(EN, '*Used for:* the premise', 'the premise')), /domain: database-and-software-energy: Used for missing/);
  assert.throws(() => load(EN, edit(FR, '<a id="database-and-software-energy"></a>\n\n', '')), /mirror: database-and-software-energy: domain anchor missing in FR/);
});

test('the not-claimed items link their entries, the same in both languages', () => {
  const { en, fr } = load();
  assert.deepEqual(en.notClaimed.map((c) => c.title), [
    'A measured energy cost per I/O operation', 'A cost per SQL verb', 'Embodied carbon per request', 'What a fix saves']);
  assert.deepEqual(en.notClaimed.map((c) => c.links), [['perdigão-batista-et-al-2026'], ['tsirogiannis-et-al-2010'], ['boavizta'], ['unepsetac-2011']]);
  assert.deepEqual(fr.notClaimed.map((c) => c.links), en.notClaimed.map((c) => c.links));
  assert.match(en.notClaimed[0].html.body, /<code class="ps-ic">ENERGY_PER_IO_OP_KWH<\/code>/);
  assert.throws(() => load(edit(EN, '[Boavizta](#boavizta) does not support it', '[Boavizta](#boavista) does not support it')), /claim-key: boavista/);
  assert.throws(() => load(edit(EN, '[Boavizta](#boavizta) does not support it', 'Boavizta does not support it')), /claim: Embodied carbon per request: no entry link/);
  assert.throws(() => load(EN, edit(FR, 'et [Boavizta](#boavizta) ne la soutient pas', 'et [Boavizta](#boavizta) et [Ruch 2025](#ruch-2025) ne la soutiennent pas')), /mirror: not-claimed: links differ/);
});

test('reads the corrections table', () => {
  const { en, fr } = load();
  assert.equal(en.corrections.length, 3);
  assert.deepEqual(en.corrections[2], {
    when: '0.51.0 (2026-12-06)', published: 'A fixed x2 bracket around every carbon figure', corrected: 'Bounds derived term by term', ref: '`5054561b`',
    html: { published: 'A fixed x2 bracket around every carbon figure', corrected: 'Bounds derived term by term', ref: '<code class="ps-ic">5054561b</code>' },
  });
  assert.equal(fr.corrections.length, 3);
  assert.throws(() => load(edit(EN, '| Bounds derived term by term | `5054561b` |', '| Bounds derived term by term |')), /correction: .*: 3 cells, 4 expected/);
});

test('renders the inline text of a field, links and code included', () => {
  const { en, fr } = load();
  const hackenberg = en.entries[0];
  assert.match(hackenberg.html.usedFor, /^<code class="ps-ic">K_E_RAPL<\/code> in <code class="ps-ic">score\/uncertainty\.rs<\/code>, <a href="#\/ENERGY" data-doc="ENERGY" data-anchor="sources">ENERGY\.md, sources<\/a>/);
  assert.match(fr.entries[0].html.usedFor, /<a href="#\/ENERGY" data-doc="ENERGY" data-anchor="sources">ENERGY-FR\.md, sources<\/a>/);
  assert.match(en.figures[0].html.why, /<a href="#\/SOURCES" data-doc="SOURCES" data-anchor="moawad-et-al-2026">Moawad et al\. 2026<\/a>/);
  assert.match(en.entries.find((e) => e.key === 'schöne-et-al-2021').html.doesNotSupport, /^an error percentage/);
  assert.match(en.entries.find((e) => e.key === 'ruch-2025').html.citation, /<em>Towards Greener Software[^<]*<\/em>/);
});

test('a field that reads as a block joins the problem list', () => {
  const en = edit(EN, '- **Establishes:** Performance and energy', '- **Establishes:** - Performance and energy');
  const fr = edit(FR, '- **Établit :** Sur un serveur Haswell', '- **Établit :** # Sur un serveur Haswell');
  assert.throws(() => load(en, fr), (e) => {
    assert.match(e.message, /^the sources registry has 2 problems:/);
    assert.match(e.message, /^field: Ruch 2025: Establishes is not an inline text$/m);
    assert.match(e.message, /^field: Hackenberg et al\. 2015: Établit is not an inline text \(FR\)$/m);
    return true;
  });
});

test('reads how to read an entry: its paragraphs, its two tables and its template', () => {
  const { en, fr } = load();
  for (const reg of [en, fr]) {
    const kinds = reg.prose.howToRead.map((b) => (b.table ? 'table' : b.code !== undefined ? 'code' : b.items ? 'list' : 'p'));
    assert.deepEqual(kinds, ['p', 'table', 'p', 'table', 'p', 'code'], reg.lang);
    const [status, level] = reg.prose.howToRead.filter((b) => b.table).map((b) => b.table);
    assert.equal(status.rows.length, 10, 'the ten statuses');
    assert.equal(level.rows.length, 5, 'the five read levels');
    assert.ok(status.rows.every((r) => r.length === 2) && status.head.length === 2);
    assert.match(reg.prose.howToRead.at(-1).code, /^### Khan et al\. 2018\n\n- \*\*/);
  }
  assert.equal(en.prose.howToRead[1].table.rows[0][0], 'peer-reviewed journal');
  assert.equal(fr.prose.howToRead[1].table.rows[0][0], 'revue à comité de lecture');
  assert.equal(en.prose.howToRead[3].table.rows[3][0], '<code class="ps-ic">via &lt;source&gt;</code>');
});

test('reads a GitHub note in the prose as a note block, its marker dropped', () => {
  const lead = { en: 'table says.\n', fr: '[Chiffres](#chiffres).\n' };
  const note = (text) => `\n> [!NOTE]\n> ${text}\n> on two lines, [with a link](#figures).\n`;
  const { en, fr } = load(edit(EN, lead.en, lead.en + note('One factor outweighs the others')),
    edit(FR, lead.fr, lead.fr + note('Un facteur pèse plus que les autres')));
  for (const reg of [en, fr]) {
    const [first, second] = reg.prose.notClaimed;
    assert.equal(first.note, undefined, `${reg.lang}: the lead stays a paragraph`);
    assert.match(second.note, /^(One factor|Un facteur)/, reg.lang);
    assert.doesNotMatch(second.note, /\[!NOTE\]|^>/, `${reg.lang}: no marker, no quote sign`);
    assert.match(second.note, /<a [^>]*>with a link<\/a>/, `${reg.lang}: inline markup is rendered`);
    assert.match(second.note, /two lines/, `${reg.lang}: every quoted line is kept`);
  }
});

test('keeps a ×/÷ factor on one line', () => {
  const { en } = load(edit(EN, 'residuals below 3 W)', 'residuals below 3 W, a factor of ×/÷10)'));
  const { establishes } = en.entries.find((e) => e.key === 'hackenberg-et-al-2015').html;
  assert.match(establishes, /×\/\u2060÷10/);
  assert.doesNotMatch(establishes, /×\/÷/, 'no breakable slash is left');
});

test('reads the prose the page quotes, in both languages', () => {
  const { en, fr } = load();
  assert.match(en.prose.intro[0].html, /^Fixture, cut from the real registry/);
  // Numbered steps, then what each check script refuses as a bullet list under its lead-in.
  for (const reg of [en, fr]) {
    const kinds = reg.prose.howToAdd.map((b) => (b.items ? (b.ordered ? 'steps' : 'list') : 'p'));
    assert.deepEqual(kinds, ['steps', 'p', 'list', 'p', 'list'], reg.lang);
    assert.equal(reg.prose.howToAdd[0].items.length, 5);
  }
  assert.match(en.prose.howToAdd[0].items[0], /^Add the entry under its domain/);
  assert.match(fr.prose.howToAdd[0].items[0], /^Ajoutez l'entrée sous son domaine/);
  assert.equal(en.prose.figures[1].ordered, undefined, 'a bullet list is not numbered');
  assert.match(en.prose.notClaimed[0].html, /^No entry of this registry grounds/);
  assert.equal(en.prose.notClaimed.length, 1, 'the prose stops at the first item');
  assert.deepEqual(en.prose.figures.map((b) => (b.items ? 'list' : 'p')), ['p', 'list'], 'the text above the table, not the table');
  assert.equal(en.prose.figures[1].items.length, 4);
  assert.match(en.prose.corrections[0].html, /found and corrected/);
  assert.ok(fr.notClaimed.every((c) => !c.body.includes('<a id')), 'the anchor of the next heading is not part of the last item');
});

test('an entry with no Does not support line keeps it null', () => {
  const noLine = EN.split('\n').filter((l) => !l.startsWith('- **Does not support:** generalization')).join('\n');
  assert.throws(() => load(noLine), /mirror: Ruch 2025: Does not support only in FR/);
  assert.throws(() => load(EN, FR.split('\n').filter((l) => !l.startsWith('- **Ne soutient pas :** une généralisation')).join('\n')), /mirror: Ruch 2025: Does not support only in EN/);
});

test('statusFamily groups the closed list in both languages', () => {
  const expected = {
    'peer-reviewed journal': 'peer', 'peer-reviewed conference': 'peer', 'peer-reviewed workshop': 'peer',
    'preprint, not peer-reviewed': 'preprint', thesis: 'preprint', dataset: 'data',
    'industry report': 'industry', 'tool documentation': 'industry',
    'standard or specification': 'standards', 'institutional guidance': 'standards',
    'revue à comité de lecture': 'peer', 'jeu de données': 'data', 'mémoire ou thèse': 'preprint',
    "rapport d'industrie": 'industry', 'guide institutionnel': 'standards',
  };
  for (const [status, family] of Object.entries(expected)) assert.equal(statusFamily(status), family, status);
  assert.throws(() => statusFamily('essay'), /'essay' is not in the closed list/);
});

test('escapeHtml neutralises markup', () => {
  assert.equal(escapeHtml('<b>&"'), '&lt;b&gt;&amp;&quot;');
});

test('loadRegistry reads docs/SOURCES.md and docs/FR/SOURCES-FR.md of an engine checkout', (t) => {
  const root = mkdtempSync(join(tmpdir(), 'sources-model-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  assert.throws(() => loadRegistry(root), /cannot read .*docs\/SOURCES\.md/);
  mkdirSync(join(root, 'docs/FR'), { recursive: true });
  writeFileSync(join(root, 'docs/SOURCES.md'), EN);
  assert.throws(() => loadRegistry(root), /cannot read .*SOURCES-FR\.md/);
  writeFileSync(join(root, 'docs/FR/SOURCES-FR.md'), FR);
  assert.deepEqual(loadRegistry(root).en.entries.map((e) => e.key), KEYS);
});

const { ENGINE_DIR } = process.env;
test('real registry loads', { skip: !ENGINE_DIR && 'ENGINE_DIR is not set' }, () => {
  const { en, fr } = loadRegistry(ENGINE_DIR);
  assert.ok(en.counts.total >= 60, `${en.counts.total} entries`);
  assert.deepEqual(fr.entries.map((e) => e.key), en.entries.map((e) => e.key));
  assert.equal(new Set(en.entries.map((e) => e.key)).size, en.entries.length, 'one anchor per entry');
  assert.ok(en.entries.some((e) => e.key === 'schöne-et-al-2021') && en.entries.some((e) => e.key === 'perdigão-batista-et-al-2026'));
  for (const reg of [en, fr]) {
    const sum = (counts) => Object.values(counts).reduce((a, b) => a + b, 0);
    assert.deepEqual([sum(reg.counts.byStatus), sum(reg.counts.byFamily), sum(reg.counts.byReadLevel)], [reg.counts.total, reg.counts.total, reg.counts.total]);
    assert.equal(reg.counts.judgement + reg.counts.sourced, reg.figures.length);
  }
  assert.ok(en.figures.some((f) => f.restsOn.length === 0 && f.notSupportedBy.length > 0), 'a figure without grounds and with a not-supported list');
});

test('reads the parts read and not read, null when the entry has none', () => {
  const { en, fr } = load();
  const get = (reg, title) => reg.entries.find((e) => e.title === title);
  assert.equal(get(en, 'Guan et al. 2023').partsRead, 'section 2 and figure 1.');
  assert.equal(get(fr, 'Guan et al. 2023').notRead, "le reste de l'article.");
  assert.equal(get(en, 'Hackenberg et al. 2015').partsRead, null);
});

test('requires the parts read and not read at every level but full text, where Parts read is refused', () => {
  assert.throws(() => load(edit(EN, '- **Parts read:** section 2 and figure 1.\n', '')), /^field: Guan et al. 2023: Parts read missing$/m);
  assert.throws(() => load(edit(EN, '- **Not read:** the rest of the article.\n', '')), /^field: Guan et al. 2023: Not read missing$/m);
  assert.throws(() => load(EN, edit(FR, '- **Parties lues :** section 2 et figure 1.\n', '')), /^field: Guan et al. 2023: Parties lues missing \(FR\)$/m);
  const full = '- **Read:** full text, author copy, checked 2026-12.';
  assert.throws(() => load(edit(EN, full, `${full}\n- **Parts read:** all of it.`)), /^field: Hackenberg et al. 2015: Parts read not allowed with full text$/m);
  assert.doesNotThrow(() => load(edit(EN, full, `${full}\n- **Not read:** the IEEE version.`)));
});
