// Generates calculator.html and fr/calculator.html:
//   node scripts/build-calculator.mjs [outDir]
// The calculations live in assets/calculator/calc.js and mirror the engine: a constant that
// changes there (k_M, the default rate, the archive defaults) changes in that file.
import { pathToFileURL } from 'node:url';
import { contents, intro, link, section, writePages } from './evaluation-kit.mjs';

export function calculatorMain(lang) {
  const t = (fr, en) => (lang === 'fr' ? fr : en);
  const docs = t('/docs/fr', '/docs');
  const embodied = `${docs}/CONFIGURATION#${t('calculer-votre-valeur-de-carbone-embarqué', 'computing-your-embodied-carbon-value')}`;

  const field = (id, label, hint, { unit, select, value = '', assumed = false }) => `<div class="f"><div class="row"><label for="${id}">${label}</label>${assumed ? `<label class="chk"><input type="checkbox" id="${id}-ok"><span>${t('donnée vérifiée', 'checked')}<span class="sr"> : ${label}</span></span></label>` : ''}</div>` +
    `<div class="in"><input id="${id}" type="text" inputmode="decimal" autocomplete="off" value="${value}" aria-describedby="${id}-h ${id}-e">${select || `<span class="u">${unit}</span>`}</div><p class="hint" id="${id}-h">${hint}</p><p class="err" id="${id}-e" role="alert" hidden></p></div>`;
  const date = (id, label, hint = '') => `<div class="f"><label for="${id}">${label}</label><div class="in"><input type="date" id="${id}"${hint ? ` aria-describedby="${id}-h"` : ''}></div>${hint ? `<p class="hint" id="${id}-h">${hint}</p>` : ''}</div>`;
  const pick = (name, legend, options) => `<fieldset><legend>${legend}</legend><div class="pick">${options.map(([v, text], i) => `<label><input type="radio" name="${name}" value="${v}"${i ? '' : ' checked'}>${text}</label>`).join('')}</div></fieldset>`;
  const check = (id, text) => `<div class="f"><label class="chk"><input type="checkbox" id="${id}">${text}</label></div>`;
  const snippet = (id, pre) => `<div id="${id}" hidden><div class="term"><pre id="${pre}"></pre><button class="copy" type="button" data-cp="${pre}">${t('Copier', 'Copy')}</button></div></div>`;
  const noscript = `<noscript><p class="cap">${t('Ce calcul a besoin de JavaScript. La formule est aussi dans', 'This calculation needs JavaScript. The formula is also in')} ${link(embodied, t('la documentation', 'the documentation'))}.</p></noscript>`;

  const carbon = `<div class="tool"><form id="fc" novalidate>` +
    pick('mode', t('Où tourne votre application ?', 'Where does your application run?'), [['own', t('Mes serveurs', 'My servers')], ['cloud', t('Dans le cloud', 'In the cloud')]]) +
    `<div data-mode="own">${field('servers', t('Serveurs physiques', 'Physical servers'), t('Application, bases de données et caches. S’ils sont partagés, comptez votre part.', 'Application, databases and caches. If they are shared, count your part.'), { unit: t('serveurs', 'servers') })}</div>` +
    `<div data-mode="cloud" hidden>${field('vcpu', t('vCPU loués en production', 'vCPUs rented in production'), t('Bases de données et caches compris. Avec de l’autoscaling, la moyenne facturée.', 'Databases and caches included. With autoscaling, the billed average.'), { unit: 'vCPU' })}` +
    `${field('per', t('vCPU d’un serveur physique entier', 'vCPUs of a whole physical server'), t('Environ 96 si vous ne le connaissez pas.', 'About 96 if you do not know it.'), { unit: 'vCPU', value: '96', assumed: true })}</div>` +
    field('traffic', t('Trafic moyen', 'Average traffic'), t('Requêtes entrantes, nuits et week-ends compris, jamais au pic. Ne comptez pas les appels internes.', 'Incoming requests, nights and weekends included, never the peak. Do not count internal calls.'),
      { select: `<select id="unit" aria-label="${t('Unité du trafic', 'Traffic unit')}"><option value="s">${t('par seconde', 'per second')}</option><option value="d">${t('par jour', 'per day')}</option><option value="y">${t('par an', 'per year')}</option></select>` }) +
    field('kg', t('Fabrication d’un serveur', 'Manufacturing of one server'), t(`La fiche carbone du constructeur, ou ${link('https://doc.api.boavizta.org/', 'Boavizta')}.`, `The manufacturer’s carbon footprint sheet, or ${link('https://doc.api.boavizta.org/', 'Boavizta')}.`), { unit: 'kg CO₂e', value: '1000', assumed: true }) +
    field('years', t('Durée de vie', 'Lifetime'), t('Votre durée d’amortissement.', 'Your depreciation period.'), { unit: t('ans', 'years'), value: '4', assumed: true }) +
    check('sampled', t('Mes traces sont échantillonnées', 'My traces are sampled')) +
    `<div class="f"><button class="lnk" type="button" id="ex">${t('Remplir avec un exemple', 'Fill in an example')}</button></div></form>` +
    `<div class="out"><h3>${t('Votre valeur', 'Your value')}</h3><div aria-live="polite" id="vc"></div>` +
    `<figure class="cmp"><figcaption>${t('Bornes de la part fabrication, en g CO₂e par requête', 'Bounds of the manufacturing part, in g CO₂e per request')}</figcaption><div class="axis" id="ax"></div></figure>` +
    `${snippet('tc', 'toml1')}<ul class="notes2" id="nc"></ul>` +
    `<div class="foot" id="sheet" hidden><button class="copy" type="button" data-cp="rec">${t('Copier la fiche justificative', 'Copy the supporting record')}</button><pre id="rec" hidden></pre></div></div></div>`;

  const archives = `<div class="tool"><form id="fa" novalidate>` +
    pick('period', t('Période du rapport', 'Report period'), [['q', t('Trimestre', 'Quarter')], ['y', t('Année', 'Year')]]) +
    `<div class="two">${date('from', t('Premier jour', 'First day'))}${date('to', t('Dernier jour', 'Last day'))}</div>` +
    date('pub', t('Publication prévue', 'Planned publication')) +
    date('old', t('Premier jour archivé', 'First archived day'), t('Champ <code>oldest_day</code> de <code>/api/status</code>, dans <code>disclosure_archive</code>. Laissez vide si vous ne le connaissez pas.', 'Field <code>oldest_day</code> of <code>/api/status</code>, under <code>disclosure_archive</code>. Leave it empty if you do not know it.')) +
    check('win', t('Garder aussi le détail fenêtre par fenêtre jusqu’à la publication', 'Also keep the window by window detail until the publication')) +
    `<div id="wf" hidden>${field('line', t('Taille moyenne d’une ligne d’archive', 'Average size of an archive line'), t('À mesurer chez vous, elle dépend du trafic. Sous charge de test : 350 à 900 Kio.', 'Measure your own, it depends on the traffic. Under test load: 350 to 900 KiB.'), { unit: t('Kio', 'KiB') })}` +
    `${field('ttl', t('Réglage trace_ttl_ms', 'Setting trace_ttl_ms'), t('Une ligne toutes les 15 secondes au plus par défaut.', 'One line every 15 seconds at most by default.'), { unit: 'ms', value: '30000' })}</div></form>` +
    `<div class="out"><h3>${t('Résultat pour cette période', 'Result for this period')}</h3><ul class="notes2 first" id="na" aria-live="polite"></ul>${snippet('ta', 'toml2')}</div></div>`;

  const limits = [
    [t('Le serverless, le stockage objet et les files managées.', 'Serverless, object storage and managed queues.'), t('Sans vCPU visible, leur fabrication reste hors du calcul. Dites-le à côté du chiffre.', 'Without visible vCPUs, their manufacturing stays out of the calculation. Say so next to the figure.')],
    [t('L’énergie de vos bases de données.', 'The energy of your databases.'), t('Perf Sentinel la calcule déjà à partir du type d’instance.', 'Perf Sentinel already computes it from the instance type.')],
    [t('La mémoire du daemon.', 'The memory of the daemon.'), t('Elle dépend du trafic, mieux vaut la mesurer que la prédire.', 'It depends on the traffic, measure it rather than predict it.')],
    [t('L’exactitude de vos données.', 'Whether your data is right.'), t('Perf Sentinel ne vérifie pas la valeur déclarée. Une valeur au hasard afficherait une précision que vous n’avez pas.', 'Perf Sentinel does not check the declared value. A random one would show a precision you do not have.')],
  ];

  return contents(lang, [['embodied', t('Carbone embarqué', 'Embodied carbon')], ['archive', t('Archives du rapport', 'Report archive')], ['limits', t('Ce que la page ne calcule pas', 'What this page leaves out')]]) +
    intro(t('Calculateur', 'Calculator'), [t('Deux réglages à fixer avant votre premier rapport : le carbone de fabrication de vos serveurs, et la durée des archives. Tout se calcule dans votre navigateur, rien n’est envoyé ni enregistré. Les valeurs demandées sont connues de l’équipe qui exploite vos serveurs : remplissez la page avec elle.', 'Two settings to fix before your first report: the manufacturing carbon of your servers, and how long the archive lasts. Everything is computed in your browser, nothing is sent or stored. The values asked for are known to the team that runs your servers: fill in the page with them.')]) +
    section('embodied', t('Carbone embarqué', 'Embodied carbon'), [t('La part de fabrication de vos serveurs, ramenée à une requête. Le défaut de Perf Sentinel suppose environ 8 requêtes par seconde et par serveur. Votre propre valeur resserre les bornes du rapport.', 'The manufacturing of your servers, brought down to one request. The Perf Sentinel default assumes about 8 requests per second and per server. Your own value narrows the bounds of the report.')], noscript + carbon) +
    section('archive', t('Archives du rapport', 'Report archive'), [t('Un rapport officiel est refusé si les archives ne remontent pas au premier jour de la période. Vérifiez la vôtre avant la fin du trimestre ou de l’année.', 'An official report is refused when the archive does not go back to the first day of the period. Check yours before the quarter or the year ends.')], archives) +
    section('limits', t('Ce que la page ne calcule pas', 'What this page leaves out'), '', `<ul class="pts">${limits.map(([a, b]) => `<li><strong>${a}</strong> ${b}</li>`).join('')}</ul>` +
      `<p class="cap">${t('Le détail des calculs :', 'How it is computed:')} ${link(embodied, t('carbone embarqué', 'embodied carbon'))} ${t('et', 'and')} ${link(`${docs}/REPORTING`, t('archives et rapport périodique', 'archive and periodic report'))}.</p>`);
}

const COPY = {
  en: { title: 'Calculator', desc: 'Compute your embodied carbon value and check that your archive covers the report period. Everything stays in your browser.' },
  fr: { title: 'Calculateur', desc: 'Calculez votre valeur de carbone embarqué et vérifiez que vos archives couvrent la période du rapport. Tout reste dans votre navigateur.' },
};
const HEAD = '<link rel="stylesheet" href="/assets/calculator/page.css"><script type="module" src="/assets/calculator/page.js"></script>';

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  writePages('calculator', COPY, calculatorMain, process.argv[2], HEAD);
}
