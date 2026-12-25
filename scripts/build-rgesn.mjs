// Generates rgesn.html and fr/rgesn.html:
//   node scripts/build-rgesn.mjs [outDir]
// Where Perf Sentinel stands against the RGESN 2024. The criteria and their links follow the
// crosswalk of docs/METHODOLOGY.md in the engine repository, plus 2.6, which is about how a
// team uses the tool and not about a detector. Change both together.
import { pathToFileURL } from 'node:url';
import { contents, intro, link, section, writePages } from './evaluation-kit.mjs';

const PDF = 'https://www.arcep.fr/uploads/tx_gspublication/referentiel_general_ecoconception_des_services_numeriques_version_2024.pdf';
const OFFICIAL = 'https://ecoresponsable.numerique.gouv.fr/publications/referentiel-general-ecoconception/';
const ISSUES = 'https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/issues';

// The discs of the comparison page: full for a direct link, half for an indirect one.
const SIGN = {
  full: '<circle cx="8" cy="8" r="6.2" fill="currentColor"/>',
  half: '<circle cx="8" cy="8" r="6.2"/><path d="M8 1.8a6.2 6.2 0 0 0 0 12.4z" fill="currentColor"/>',
};
const sign = (v) => `<svg viewBox="0 0 16 16" aria-hidden="true">${SIGN[v]}</svg>`;

export function rgesnMain(lang) {
  const t = (fr, en) => (lang === 'fr' ? fr : en);
  const list = (items, cls) => `<ul class="${cls}">${items.map((i) => `<li>${i}</li>`).join('')}</ul>`;
  const method = link(t('/docs/fr/METHODOLOGY#correspondance-rgesn-2024', '/docs/METHODOLOGY#rgesn-2024-crosswalk'), t('la table technique', 'the technical table'));
  const reading = link(t('/fr/sources#arcep-arcom-ademe-2024', '/sources#arcep-arcom-ademe-2024'), t('notre fiche de lecture', 'our reading record'));

  const direct = t('Direct', 'Direct'), indirect = t('Indirect', 'Indirect');
  // [criterion, what its sheet asks, what Perf Sentinel shows, verdict, link]
  const rows = [
    ['2.6', t('Une revue de conception et une revue de code qui cherchent à réduire l’impact environnemental.', 'A design review and a code review that aim to reduce the environmental impact.'),
      t('Les appels inutiles qu’une modification ajoute, avant sa mise en production. La revue de conception reste à faire.', 'The needless calls a change adds, before it goes to production. The design review is still yours to do.'), 'full', t('Direct, pour la revue de code', 'Direct, for the code review')],
    ['7.1', t('Un cache côté serveur pour les données les plus utilisées.', 'A server-side cache for the most-used data.'),
      t('La même requête envoyée plusieurs fois à l’identique : une candidate au cache.', 'The same request sent several times, unchanged: a candidate for the cache.'), 'full', direct],
    ['6.1', t('Un nombre maximum de requêtes par écran, ou par réponse pour une API.', 'A maximum number of requests per screen, or per response for an API.'),
      t('Le nombre d’appels faits derrière une réponse. Le critère compte ceux du navigateur vers le serveur.', 'The number of calls made behind one response. The criterion counts those from the browser to the server.'), 'half', indirect],
    ['4.9', t('Moins de requêtes au serveur pendant la saisie, et pas de requêtes redondantes.', 'Fewer server requests while the user types, and no redundant requests.'),
      t('Les échanges trop nombreux entre services. Le critère vise ceux de l’interface.', 'Too many exchanges between services. The criterion is about those of the interface.'), 'half', indirect],
    ['6.5', t('Ne charger que ce qui sert vraiment à la fonctionnalité.', 'Load only what the feature really uses.'),
      t('Les appels redondants côté serveur. Le critère vise les fichiers envoyés au terminal.', 'Redundant calls on the server. The criterion is about the files sent to the device.'), 'half', indirect],
    ['3.2', t('Une architecture qui adapte ses ressources à la demande.', 'An architecture that adapts its resources to demand.'),
      t('Les rafales d’appels et les connexions saturées. Ce sont des indices, pas une mesure de l’adaptation.', 'Bursts of calls and saturated connections. These are clues, not a measure of the adaptation.'), 'half', indirect],
  ];
  const heads = [t('Ce que demande la fiche', 'What the sheet asks'), t('Ce que montre Perf Sentinel', 'What Perf Sentinel shows'), t('Lien', 'Link')];
  const label = t('Les six critères concernés', 'The six criteria concerned');
  const table = `<div class="mw" tabindex="0" role="region" aria-label="${label}"><table class="mx rg" id="criteria-table"><thead><tr><th scope="col">${t('Critère', 'Criterion')}</th>${heads.map((h) => `<th scope="col">${h}</th>`).join('')}</tr></thead><tbody>` +
    rows.map(([id, asks, shows, v, text]) => `<tr><th scope="row">${id}</th><td data-l="${heads[0]}">${asks}</td><td data-l="${heads[1]}">${shows}</td><td class="${v}" data-l="${heads[2]}"><span class="c">${sign(v)}<span>${text}</span></span></td></tr>`).join('') + '</tbody></table></div>';

  const does = [
    t('<strong>Éclairer la revue de code</strong> : il montre les appels répétés ou redondants, et peut bloquer une modification qui en ajoute trop.', '<strong>Inform the code review</strong>: it shows repeated or redundant calls, and can block a change that adds too many.'),
    t('<strong>Suivre une tendance</strong> : la part d’appels évitables, d’une version à l’autre.', '<strong>Follow a trend</strong>: the share of avoidable calls, from one version to the next.'),
    t('<strong>Donner un ordre de grandeur</strong> : l’énergie et le carbone de ces appels, avec une borne basse et une borne haute.', '<strong>Give an order of magnitude</strong>: the energy and carbon of these calls, with a low and a high bound.'),
    t('<strong>Laisser une trace</strong> : un rapport périodique que chacun peut vérifier.', '<strong>Leave a record</strong>: a periodic report that anyone can verify.'),
  ];
  const doesNot = [
    t('<strong>Calculer votre score</strong> : le score d’avancement se calcule avec l’outil d’autoévaluation officiel.', '<strong>Compute your score</strong>: the progress score is computed with the official self-assessment tool.'),
    t('<strong>Prouver une conformité</strong> : corriger un problème signalé ne valide aucun critère à lui seul.', '<strong>Prove compliance</strong>: fixing a reported problem does not validate any criterion on its own.'),
    t('<strong>Voir les terminaux</strong> : selon le RGESN, ils portent la majeure partie de l’empreinte du numérique. Perf Sentinel n’observe que les serveurs.', '<strong>See user devices</strong>: according to the RGESN, they carry most of the footprint of digital services. Perf Sentinel only observes servers.'),
    t('<strong>Mesurer l’eau et les métaux</strong> : le RGESN demande de les suivre aussi, avec l’énergie et le carbone.', '<strong>Measure water and metals</strong>: the RGESN asks to track them too, along with energy and carbon.'),
  ];
  const steps = [
    t('<strong>Analysez chaque modification</strong> avant sa fusion, avec un seuil choisi par l’équipe.', '<strong>Analyze every change</strong> before it is merged, with a threshold the team chose.'),
    t('<strong>Décrivez cette revue</strong> dans la déclaration, au critère 2.6 : ce qui est vérifié, et ce qui a été corrigé.', '<strong>Describe that review</strong> in the declaration, under criterion 2.6: what is checked, and what was fixed.'),
    t('<strong>Joignez les chiffres avec leurs bornes</strong>, en disant qu’il s’agit d’estimations.', '<strong>Attach the figures with their bounds</strong>, and say they are estimates.'),
    t('<strong>Évaluez les autres critères</strong> avec l’outil officiel : Perf Sentinel n’en éclaire que six.', '<strong>Assess the other criteria</strong> with the official tool: Perf Sentinel only sheds light on six.'),
  ];
  const limits = [
    t(`<strong>C’est notre lecture.</strong> Ni l’Arcep, ni l’Arcom, ni l’ADEME ne l’ont validée. Le détail par détecteur est dans ${method}.`, `<strong>This is our reading.</strong> Neither Arcep, Arcom nor ADEME has endorsed it. The detail per detector is in ${method}.`),
    t(`<strong>Ce que nous avons lu</strong> : l’introduction, la liste des critères et les fiches citées, pas les 131 pages. Voir ${reading}.`, `<strong>What we read</strong>: the introduction, the list of criteria and the sheets cited, not all 131 pages. See ${reading}.`),
    t('<strong>Deux rapprochements retirés</strong> : jusqu’à la version 0.58.0, les rapports internes citent aussi les critères 4.10 et 8.10. Leurs fiches parlent d’autre chose.', '<strong>Two links withdrawn</strong>: up to version 0.58.0, internal reports also cite criteria 4.10 and 8.10. Their sheets are about something else.'),
    t('<strong>Un lien à connaître</strong> : l’Institut du Numérique Responsable porte Perf Sentinel, et a participé à des travaux dont le RGESN s’est inspiré.', '<strong>A tie to know about</strong>: the Institut du Numérique Responsable stewards Perf Sentinel, and took part in earlier work the RGESN draws on.'),
    t(`<strong>Une erreur ?</strong> ${link(ISSUES, 'Signalez-la dans une issue')}`, `<strong>A mistake?</strong> ${link(ISSUES, 'Report it in an issue')}`),
  ];

  return intro(t('Perf\u00a0Sentinel et le\u00a0RGESN', 'Perf\u00a0Sentinel and the\u00a0RGESN'), [
    t(`Le ${link(OFFICIAL, 'RGESN')} est le référentiel français d’écoconception des services numériques : 78 critères publiés en 2024 par l’Arcep et l’Arcom, avec l’ADEME. Il n’est pas obligatoire.`, `The ${link(OFFICIAL, 'RGESN')} is the French framework for the eco-design of digital services: 78 criteria published in 2024 by Arcep and Arcom, with ADEME. It is not mandatory.`),
    t('<strong>Perf Sentinel en éclaire six, et n’en valide aucun à lui seul.</strong> Il repère les appels inutiles côté serveur, une petite partie du sujet.', '<strong>Perf Sentinel sheds light on six of them, and validates none on its own.</strong> It finds needless calls on the server, a small part of the subject.')]) +
    contents(lang, [['role', t('Ce qu’il fait, et ne fait pas', 'What it does, and does not')], ['criteria', t('Les six critères', 'The six criteria')], ['declaration', t('Dans votre déclaration', 'In your declaration')], ['limits', t('Sources et limites', 'Sources and limits')]]) +
    section('role', t('Ce qu’il fait, et ne fait pas', 'What it does, and does not'), [t('Pour une équipe qui suit le RGESN, Perf Sentinel est un outil de travail, pas un juge.', 'For a team that follows the RGESN, Perf Sentinel is a working tool, not a judge.')],
      `<h3 class="sub">${t('Il aide à', 'It helps to')}</h3><div class="pbox plus">${list(does, 'pts plus')}</div><h3 class="sub">${t('Il ne permet pas de', 'It does not')}</h3><div class="pbox minus">${list(doesNot, 'pts minus')}</div>`) +
    section('criteria', t('Les six critères', 'The six criteria'), [
      t('Un lien est <strong>direct</strong> quand la fiche officielle demande ce que Perf Sentinel vérifie. Il est <strong>indirect</strong> quand l’intention est la même, mais pas le périmètre.', 'A link is <strong>direct</strong> when the official sheet asks for what Perf Sentinel checks. It is <strong>indirect</strong> when the intent is the same but the scope is not.')],
    table + `<p class="cap">${t('Le critère 2.6 tient à la façon d’utiliser l’outil : il n’apparaît pas dans les rapports. Aucun de ces six critères n’est classé « Prioritaire » par le RGESN : cinq sont « Recommandés », et le 4.9 est « Modéré ».', 'Criterion 2.6 depends on how the tool is used: reports do not cite it. The RGESN ranks none of these six criteria as “Prioritaire” (priority): five are “Recommandé” (recommended), and 4.9 is “Modéré” (moderate).')}</p>`) +
    section('declaration', t('Dans votre déclaration', 'In your declaration'), `<ol class="four">${steps.map((s) => `<li>${s}</li>`).join('')}</ol><p>${t(
      `Pour se prévaloir du RGESN, il faut publier une déclaration d’écoconception. Le ${link(PDF, 'texte officiel')} en donne le contenu, et rappelle que toute communication doit être fiable, transparente et vérifiable.`,
      `Claiming to apply the RGESN requires publishing an eco-design declaration. The ${link(PDF, 'official text')} (in French) says what goes in it, and recalls that any communication must be reliable, transparent and verifiable.`)}</p>`) +
    section('limits', t('Sources et limites', 'Sources and limits'), [t('Fiches relues en décembre 2026, version 2024 du RGESN.', 'Sheets read again in December 2026, 2024 version of the RGESN.')], list(limits, 'pts'));
}

const COPY = {
  en: { title: 'Perf Sentinel and the RGESN', desc: 'What Perf Sentinel brings to an RGESN eco-design effort, the six criteria it sheds light on, and what it does not do: no score, no proof of compliance.' },
  fr: { title: 'Perf Sentinel et le RGESN', desc: 'Ce que Perf Sentinel apporte à une démarche RGESN, les six critères qu’il éclaire, et ce qu’il ne fait pas : ni score, ni preuve de conformité.' },
};
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) writePages('rgesn', COPY, rgesnMain, process.argv[2]);
