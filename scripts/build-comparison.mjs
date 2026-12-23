// Generates comparison.html and fr/comparison.html from comparison-content.mjs:
//   node scripts/build-comparison.mjs [outDir]
// Exits 1 and writes nothing when a text misses a language, a cell has an unknown verdict or
// an entry has no family.
import { pathToFileURL } from 'node:url';
import { CHEVRON, contents, intro, link, section, writePages } from './evaluation-kit.mjs';
import { CHECKED, DISTINCT, ECOSYSTEM, FAMILIES, NOTES, OVERVIEW, RUNTIME, SOLUTIONS } from './comparison-content.mjs';

// Same drawings as the technologies page: a full, half or empty disc in front of the word.
const SIGN = {
  full: '<circle cx="8" cy="8" r="6.2" fill="currentColor"/>',
  half: '<circle cx="8" cy="8" r="6.2"/><path d="M8 1.8a6.2 6.2 0 0 0 0 12.4z" fill="currentColor"/>',
  none: '<circle cx="8" cy="8" r="6.2"/>',
};
const sign = (verdict) => {
  if (!SIGN[verdict]) throw new Error(`unknown verdict "${verdict}"`);
  return `<svg viewBox="0 0 16 16" aria-hidden="true">${SIGN[verdict]}</svg>`;
};

export function comparisonMain(lang) {
  const t = (fr, en) => (lang === 'fr' ? fr : en);
  // [text](address) becomes a link, `code` a code span; {fr, en} addresses follow the page.
  const text = (pair) => {
    const s = typeof pair === 'string' ? pair : pair[lang];
    if (!s) throw new Error(`no ${lang} text for ${JSON.stringify(pair)}`);
    return s.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, label, href) => link(href, label)).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  };
  const list = (items, cls = '') => `<ul${cls ? ` class="${cls}"` : ''}>${items.map((i) => `<li>${text(i)}</li>`).join('')}</ul>`;

  const table = (id, label, { columns, rows }) => {
    const heads = columns.map(text);
    const body = rows.map(({ name, us, cells }) => {
      if (cells.length !== heads.length) throw new Error(`${id}: ${cells.length} cells for ${heads.length} columns in ${JSON.stringify(name)}`);
      return `<tr${us ? ' class="us"' : ''}><th scope="row">${text(name)}</th>${cells.map(([verdict, pair], i) => verdict
        ? `<td class="${verdict}" data-l="${heads[i]}"><span class="c">${sign(verdict)}<span>${text(pair)}</span></span></td>` : `<td data-l="${heads[i]}">${text(pair)}</td>`).join('')}</tr>`;
    }).join('');
    return `<div class="mw" tabindex="0" role="region" aria-label="${label}"><table class="mx" id="${id}"><thead><tr><th scope="col">${t('Solution', 'Tool')}</th>${heads.map((h) => `<th scope="col">${h}</th>`).join('')}</tr></thead><tbody>${body}</tbody></table></div>`;
  };

  const entry = ({ id, name, gist, notes = [], pros, cons }) =>
    `<details class="sol" id="${id}"><summary><h4>${text(name)}</h4><span>${text(gist)}</span>${CHEVRON}</summary><div class="solb">${notes.map((n) => `<p>${text(n)}</p>`).join('')}` +
    `<div class="duo"><div class="plus-side"><h5>${t('Ses avantages', 'Its strengths')}</h5>${list(pros, 'plus')}</div><div class="minus-side"><h5>${t('Ses désavantages', 'Its drawbacks')}</h5>${list(cons, 'minus')}</div></div></div></details>`;
  const placed = FAMILIES.flatMap((f) => f.solutions);
  const lost = SOLUTIONS.filter((s) => !placed.includes(s.id)).map((s) => s.id);
  if (lost.length || placed.length !== SOLUTIONS.length) throw new Error(`entries and families disagree: ${lost.join(', ') || placed.join(', ')}`);

  const performance = t('/fr/performance#memory', '/performance#memory');
  return intro(t('Comparatif', 'Comparison'), [
    t('Face aux autres solutions, en quoi Perf Sentinel est-il avantageux, ou non ?', 'Compared with the other tools, where does Perf Sentinel do better, and where does it not?'),
    t('Perf Sentinel désigne ici tout son écosystème : le moteur, le Hub, les tableaux Grafana fournis et le plugin Claude Code. Un plugin JetBrains est à venir.', 'Perf Sentinel here means its whole ecosystem: the engine, the Hub, the Grafana dashboards it ships and the Claude Code plugin. A JetBrains plugin is coming.')]) +
    contents(lang, [['distinct', t('Ce qui le distingue', 'What sets it apart')], ['overview', t('Vue d’ensemble', 'Overview')], ['runtime', t('À l’exécution', 'At runtime')],
      ['ecosystem', t('Avantages et désavantages', 'Strengths and drawbacks')], ['solutions', t('Face à chaque solution', 'Tool by tool'), FAMILIES.map((f) => [f.id, text(f.name)])], ['sources', t('Sources et limites', 'Sources and limits')]]) +
    section('distinct', t('Ce qui le distingue', 'What sets it apart'), `<ol class="four">${DISTINCT.map((d) => `<li>${text(d)}</li>`).join('')}</ol><p>${t(
      'Détecter les N+1, garder les données chez soi, suivre un problème avec Jira ou être open source : c’est vrai aussi, mais d’autres le font.', 'Detecting N+1 calls, keeping the data on your own servers, tracking a problem with Jira or being open source: true as well, but others do it.')}</p>`) +
    section('overview', t('Vue d’ensemble', 'Overview'), [
      t(`« Non » veut seulement dire : absent de la documentation officielle en ${CHECKED.fr}.`, `“No” only means: absent from the official documentation in ${CHECKED.en}.`),
      t('Perf Sentinel ne remplace pas une suite d’observabilité. Il s’ajoute à côté, et se branche à Grafana.', 'Perf Sentinel does not replace an observability suite. It runs next to one, and plugs into Grafana.')],
    `<ul class="signs"><li class="full">${sign('full')}${t('Oui', 'Yes')}</li><li class="half">${sign('half')}${t('En partie, ou avec un module tiers', 'Partly, or with a third-party module')}</li><li class="none">${sign('none')}${t('Non', 'No')}</li></ul>` +
      table('overview-table', t('Vue d’ensemble des solutions', 'Overview of the tools'), OVERVIEW) + `<p class="cap">${text(OVERVIEW.note)}</p>`) +
    section('runtime', t('À l’exécution', 'At runtime'), [text(RUNTIME.note), t(`Le détail de la mémoire est sur la page ${link(performance, 'Performances')}.`, `The memory figures are detailed on the ${link(performance, 'Performance')} page.`)],
      table('runtime-table', t('À l’exécution', 'At runtime'), RUNTIME)) +
    section('ecosystem', t('Avantages et désavantages', 'Strengths and drawbacks'), [t('Ceux de Perf Sentinel, sans comparaison aux autres outils.', 'Those of Perf Sentinel, without comparing it to the other tools.')],
      `<h3 class="sub">${t('Avantages', 'Strengths')}</h3><div class="pbox plus">${list(ECOSYSTEM.pros, 'pts plus')}</div><h3 class="sub">${t('Désavantages', 'Drawbacks')}</h3><div class="pbox minus">${list(ECOSYSTEM.cons, 'pts minus')}</div>`) +
    section('solutions', t('Face à chaque solution', 'Tool by tool'), [t('Les avantages et les désavantages sont ceux de la solution citée, face à Perf Sentinel et à tout son écosystème.', 'The strengths and drawbacks are those of the tool named, compared with Perf Sentinel and its whole ecosystem.')],
      FAMILIES.map((f) => `<h3 class="fam" id="${f.id}">${text(f.name)}</h3>${f.solutions.map((id) => entry(SOLUTIONS.find((s) => s.id === id))).join('')}`).join('')) +
    section('sources', t('Sources et limites', 'Sources and limits'), [t(
      `Les faits sur Perf Sentinel viennent de la version 0.56.0 du moteur et de la 0.29.0 du Hub. Ceux sur les autres outils viennent de leurs pages officielles et de leurs dépôts publics, relus en ${CHECKED.fr}.`,
      `The facts about Perf Sentinel come from version 0.56.0 of the engine and 0.29.0 of the Hub. Those about the other tools come from their official pages and public repositories, read again in ${CHECKED.en}.`)], list(NOTES, 'pts'));
}

const COPY = {
  en: { title: 'Comparison', desc: 'Perf Sentinel compared with Sentry, Datadog, Dynatrace, New Relic, Elastic and others: detection, PR gate, tracking, energy and carbon, with the sources.' },
  fr: { title: 'Comparatif', desc: 'Perf Sentinel face à Sentry, Datadog, Dynatrace, New Relic, Elastic et d’autres : détection, blocage de PR, suivi, énergie et carbone, avec les sources.' },
};
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) writePages('comparison', COPY, comparisonMain, process.argv[2]);
