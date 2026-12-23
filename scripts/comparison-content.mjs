// The content of the comparison pages, each text in both languages side by side.
// [text](address) is a link, `code` a code span, **bold** a lead. A fact about another tool
// keeps the official page it was read on: check it again there before changing CHECKED.
// Verdicts: full (yes), half (partly, or with a third-party module), none (no).
export const CHECKED = { fr: 'décembre 2026', en: 'December 2026' };

const yes = (fr = 'Oui', en = 'Yes') => ['full', { fr, en }];
const partly = (fr, en) => ['half', { fr, en }];
const no = (fr = 'Non', en = 'No') => ['none', { fr, en }];
const fact = (fr, en) => ['', { fr, en }];
const same = (s) => ({ fr: s, en: s });

export const DISTINCT = [
  { fr: 'L’énergie et le carbone estimés pour chaque gaspillage. Aucun équivalent trouvé en décembre 2026, ce qui n’est pas une preuve.', en: 'Energy and carbon estimated for each piece of waste. No equivalent found in December 2026, which is not a proof.' },
  { fr: 'Une PR bloquée sur les N+1 (SQL, HTTP, messages) et sur la part d’appels évitables, pour tout langage instrumenté avec OpenTelemetry.', en: 'A PR blocked on N+1 calls (SQL, HTTP, messages) and on the share of avoidable calls, for any language instrumented with OpenTelemetry.' },
  { fr: 'La même analyse en production, sur un fichier ou sur d’anciennes traces, sans stocker les traces.', en: 'The same analysis in production, on a file or on past traces, without storing the traces.' },
  { fr: 'Des rapports énergie et carbone vérifiables par un tiers.', en: 'Energy and carbon reports that a third party can verify.' },
];

export const OVERVIEW = {
  columns: [
    { fr: 'Détection fournie', en: 'Detection provided' }, { fr: 'En CI / blocage PR', en: 'In CI / PR gate' }, { fr: 'Auto-hébergée', en: 'Self-hosted' }, same('Open source'),
    { fr: 'Suivi du problème', en: 'Issue tracking' }, { fr: 'Énergie', en: 'Energy' }, { fr: 'Carbone', en: 'Carbon' },
  ],
  rows: [
    { name: same('Perf Sentinel'), us: true, cells: [yes('12 anti-patterns', '12 anti-patterns'), yes('Oui, N+1 et part d’appels évitables', 'Yes, N+1 and share of avoidable calls'), yes(), yes('Oui, AGPL et Apache 2.0', 'Yes, AGPL and Apache 2.0'), yes('Responsable, Jira, verdict, régressions', 'Owner, Jira, verdict, regressions'), yes('Par gaspillage, estimée', 'Per piece of waste, estimated'), yes('Par gaspillage, estimé', 'Per piece of waste, estimated')] },
    { name: { fr: '[Sentry en ligne](https://sentry.io/welcome/)', en: '[Sentry, hosted](https://sentry.io/welcome/)' }, cells: [yes('N+1, appels consécutifs, lenteur', 'N+1, consecutive calls, slowness'), no(), no(), no('Non, code lisible (FSL)', 'No, source available (FSL)'), yes('Statuts, régressions, Jira', 'Statuses, regressions, Jira'), partly('Non, sauf le processeur d’une app mobile profilée', 'No, except the CPU of a profiled mobile app'), no()] },
    { name: { fr: '[Sentry auto-hébergé](https://develop.sentry.dev/self-hosted/)', en: '[Sentry, self-hosted](https://develop.sentry.dev/self-hosted/)' }, cells: [yes('Comme en ligne', 'As hosted'), no(), yes('Oui, 32 Go de RAM conseillés (minimum 16 Go + 16 Go de swap)', 'Yes, 32 GB of RAM recommended (minimum 16 GB + 16 GB of swap)'), no('Non, code lisible (FSL)', 'No, source available (FSL)'), yes('Statuts, régressions, Jira', 'Statuses, regressions, Jira'), partly('Comme en ligne', 'As hosted'), no()] },
    { name: same('[Datadog](https://www.datadoghq.com/)'), cells: [yes('N+1 SQL, API en série', 'SQL N+1, serial API calls'), partly('Oui, mais pas sur les N+1', 'Yes, but not on N+1 calls'), no('Non, sauf le stockage des logs dans votre propre cloud (traces en préversion)', 'No, except log storage in your own cloud (traces in preview)'), no(), yes('Statuts, Jira', 'Statuses, Jira'), partly('Avec une intégration : Kepler, Scaphandre ou MetricsHub', 'With an integration: Kepler, Scaphandre or MetricsHub'), partly('Avec MetricsHub, module tiers payant, par serveur et par site', 'With MetricsHub, a paid third-party module, per server and per site')] },
    { name: same('[Dynatrace](https://www.dynatrace.com/)'), cells: [partly('SQL lent, et N+1 à chercher à la main', 'Slow SQL, and N+1 to look for by hand'), partly('Une livraison, sur des objectifs à définir', 'A release, on objectives you define'), yes('Oui, version Managed', 'Yes, Managed edition'), no(), yes('Statut, Jira', 'Status, Jira'), yes('Par serveur et sur Kubernetes, estimée, version en ligne', 'Per server and on Kubernetes, estimated, hosted edition'), yes('Jusqu’à l’application, version en ligne', 'Down to the application, hosted edition')] },
    { name: same('[New Relic](https://newrelic.com/)'), cells: [yes('N+1, SQL lent, excessif ou en série', 'N+1, slow, excessive or serial SQL'), partly('Un déploiement GitHub, sur une alerte (expérimental)', 'A GitHub deployment, on an alert (experimental)'), no(), no(), partly('Responsable, statut et Jira pour les erreurs, un état pour les N+1', 'Owner, status and Jira for errors, a state for N+1 calls'), partly('Avec un module tiers : Hardware Sentry', 'With a third-party module: Hardware Sentry'), partly('Avec un module tiers : Hardware Sentry', 'With a third-party module: Hardware Sentry')] },
    { name: same('[SigNoz](https://signoz.io/)'), cells: [no(), no(), yes(), yes('Oui, MIT, sauf l’offre Enterprise', 'Yes, MIT, except the Enterprise edition'), yes('Alertes, Jira', 'Alerts, Jira'), no(), no()] },
    { name: same('[Coroot](https://coroot.com/)'), cells: [no(), no(), yes(), yes('Oui, Apache 2.0, plus une offre payante', 'Yes, Apache 2.0, plus a paid edition'), partly('Alertes, à résoudre ou à masquer', 'Alerts, to resolve or silence'), no(), no()] },
    { name: same('[Uptrace](https://uptrace.dev/)'), cells: [partly('En partie : boucles repliées dans la trace', 'Partly: loops folded in the trace'), no(), yes(), yes('Oui, AGPL, plus une offre payante', 'Yes, AGPL, plus a paid edition'), yes('Responsable, statut, GitHub ou Forgejo', 'Owner, status, GitHub or Forgejo'), no(), no()] },
    { name: same('[Elastic](https://www.elastic.co/observability)'), cells: [no(), no(), yes(), partly('En partie : le cœur en AGPL, pas le CO₂', 'Partly: the core under AGPL, not the CO₂'), yes('Statut, et en payant responsable et Jira', 'Status, and in paid tiers owner and Jira'), no('Non affichée', 'Not shown'), yes('CO₂ par fonction, pas par gaspillage', 'CO₂ per function, not per piece of waste')] },
    { name: same('[AppSignal](https://www.appsignal.com/)'), cells: [yes('N+1, même entre services, et SQL lent', 'N+1, across services too, and slow SQL'), no(), no(), no(), partly('Responsable et statut pour les erreurs, des notes pour les N+1', 'Owner and status for errors, notes for N+1 calls'), no(), no()] },
    { name: same('[Bullet](https://github.com/flyerhzm/bullet), [Laravel](https://laravel.com/php/docs/eloquent-relationships#preventing-lazy-loading), [Hypersistence](https://github.com/vladmihalcea/hypersistence-utils)'), cells: [partly('N+1 d’un framework, ou nombre de requêtes vérifié par test', 'N+1 of one framework, or a query count checked per test'), yes('Oui, par les tests', 'Yes, through the tests'), yes('Bibliothèque', 'Library'), yes('Oui, MIT et Apache 2.0', 'Yes, MIT and Apache 2.0'), no(), no(), no()] },
    { name: same('[OTJAE](https://github.com/RETIT/opentelemetry-javaagent-extension)'), cells: [no(), no(), yes(), yes('Oui, Apache 2.0', 'Yes, Apache 2.0'), no(), partly('Par transaction, à calculer dans le backend', 'Per transaction, computed in the backend'), partly('Par transaction, à calculer dans le backend', 'Per transaction, computed in the backend')] },
    { name: same('[Kepler](https://sustainable-computing.io/), [Scaphandre](https://github.com/hubblo-org/scaphandre), [Alumet](https://alumet.dev/)'), cells: [no(), no(), yes(), yes('Oui, Apache 2.0 et EUPL', 'Yes, Apache 2.0 and EUPL'), no(), yes('Par conteneur ou processus', 'Per container or process'), partly('Alumet seulement, par un plugin', 'Alumet only, through a plugin')] },
  ],
  note: { fr: '**Blocage de PR.** Datadog, Dynatrace et New Relic savent bloquer une PR ou un déploiement, mais aucun ne documente de règle sur les N+1 : le seuil est à écrire soi-même. Perf Sentinel fournit des seuils par défaut, que l’on peut changer.', en: '**PR gate.** Datadog, Dynatrace and New Relic can block a PR or a deployment, but none documents a rule on N+1 calls: the threshold is yours to write. Perf Sentinel ships default thresholds, which you can change.' },
};

export const RUNTIME = {
  columns: [{ fr: 'Empreinte à l’exécution', en: 'Runtime footprint' }, { fr: 'Langages couverts', en: 'Languages covered' }, { fr: 'Corrélation entre services', en: 'Correlation across services' }, { fr: 'Score GreenOps', en: 'GreenOps score' }],
  rows: [
    { name: same('Perf Sentinel'), us: true, cells: [fact('1 daemon pour toute la flotte, 23 Mo au repos, puis selon les findings gardés', '1 daemon for the whole fleet, 23 MB idle, then sized by the findings it keeps'), fact('Tout langage instrumenté avec OpenTelemetry', 'Any language instrumented with OpenTelemetry'), yes('Oui, par identifiant de trace', 'Yes, by trace ID'), yes('Intégré', 'Built in')] },
    { name: same('Datadog'), cells: [fact('1 agent par hôte, environ 130 Mo, plus un traceur par service', '1 agent per host, about 130 MB, plus a tracer per service'), fact('Un traceur par langage', 'One tracer per language'), yes(), no()] },
    { name: same('New Relic'), cells: [fact('1 agent dans chaque service ou eBPF, mémoire non publiée', '1 agent in each service or eBPF, memory not published'), fact('Un agent par langage, eBPF ou OpenTelemetry', 'One agent per language, eBPF or OpenTelemetry'), yes(), no()] },
    { name: same('Sentry'), cells: [fact('Un SDK par service, plus un serveur si auto-hébergé', 'An SDK per service, plus a server when self-hosted'), fact('La plupart, par SDK', 'Most of them, through SDKs'), yes(), no()] },
    { name: same('Digma'), cells: [fact('Un serveur, Docker ou Kubernetes', 'A server, Docker or Kubernetes'), fact('JVM et .NET', 'JVM and .NET'), partly('En partie', 'Partly'), no()] },
    { name: same('Pyroscope'), cells: [fact('Alloy ou SDK et un serveur, selon le volume de profils', 'Alloy or SDK and a server, sized by the volume of profiles'), fact('eBPF et SDK par langage', 'eBPF and SDKs per language'), partly('De la trace au profil', 'From trace to profile'), no()] },
    { name: same('OTJAE'), cells: [fact('Agent ou bibliothèque JVM, surcoût non publié', 'JVM agent or library, overhead not published'), fact('JVM', 'JVM'), partly('Dans une même JVM', 'Within one JVM'), no()] },
  ],
  note: { fr: 'Ce que chaque outil installe et ce qu’il couvre. Les 130 Mo sont ceux que [Datadog publie pour son Agent 7.34](https://docs.datadoghq.com/agent/basic_agent_usage/). Ils excluent le traceur de chaque service, comme les 23 Mo de Perf Sentinel excluent l’instrumentation OpenTelemetry.', en: 'What each tool installs and what it covers. The 130 MB are the figure [Datadog publishes for its Agent 7.34](https://docs.datadoghq.com/agent/basic_agent_usage/). They leave out the tracer in each service, as the 23 MB of Perf Sentinel leave out the OpenTelemetry instrumentation.' },
};

export const ECOSYSTEM = {
  pros: [
    { fr: '**Prêt à l’emploi** : 12 anti-patterns détectés, pour tout langage instrumenté avec OpenTelemetry.', en: '**Ready to use**: 12 anti-patterns detected, for any language instrumented with OpenTelemetry.' },
    { fr: '**Partout** : poste, CI, production, fichier, anciennes traces relues depuis Tempo ou Jaeger.', en: '**Everywhere**: workstation, CI, production, file, past traces read back from Tempo or Jaeger.' },
    { fr: '**Compatible avec Datadog** : les traces `dd-trace` passent par un Collector OpenTelemetry, sans toucher au code. Ce pont est encore en alpha.', en: '**Works with Datadog**: `dd-trace` traces go through an OpenTelemetry Collector, without touching the code. That bridge is still in alpha.' },
    { fr: '**Avant la production** : une commande lance les tests et enregistre leurs traces, sans Collector. La PR est bloquée au-delà d’un seuil de N+1 ou d’appels évitables, avec un résultat reproductible et une comparaison de branches. Le résultat s’affiche dans la PR sur GitHub et GitLab, et dans Jenkins, avec des modèles de CI fournis.', en: '**Before production**: one command runs the tests and records their traces, without a Collector. The PR is blocked past a threshold of N+1 or avoidable calls, with a reproducible result and a branch comparison. The result shows in the PR on GitHub and GitLab, and in Jenkins, with CI templates provided.' },
    { fr: '**Sans stockage de traces** : analyse en mémoire, valeurs SQL masquées, à quelques exceptions près.', en: '**No trace storage**: analysis in memory, SQL values masked, with a few exceptions.' },
    { fr: '**Sans télémétrie** : ni le moteur ni le Hub n’envoient de données d’usage. Le Hub demande seulement à GitHub, une fois par jour, s’il existe une nouvelle version, et cela se désactive.', en: '**No telemetry**: neither the engine nor the Hub sends usage data. The Hub only asks GitHub, once a day, whether a new version exists, and that can be turned off.' },
    { fr: '**Léger en mémoire** : [23 Mo au repos](/fr/performance#memory) pour le daemon, environ 1 Go en production avec 100 000 findings gardés. En CI, aucun serveur ne reste allumé.', en: '**Light in memory**: [23 MB idle](/performance#memory) for the daemon, about 1 GB in production with 100,000 findings kept. In CI, no server stays on.' },
    { fr: '**Historique gardé** : problèmes pendant 180 jours, comptes par jour pendant environ trois ans.', en: '**History kept**: problems for 180 days, daily counts for about three years.' },
    { fr: '**Incidents figés** : à chaque alerte reçue, les problèmes trouvés autour de l’incident sont conservés, classés du plus au moins suspect.', en: '**Incidents frozen**: at each alert received, the problems found around the incident are kept, from the most to the least suspect.' },
    { fr: '**Corrélations** : si on l’active, le daemon repère les problèmes qui se suivent régulièrement d’un service à l’autre, avec un test statistique pour écarter le hasard. Le Hub en garde l’historique. Une corrélation n’est pas une preuve de cause.', en: '**Correlations**: when turned on, the daemon spots problems that regularly follow each other from one service to another, with a statistical test to rule out chance. The Hub keeps their history. A correlation does not prove a cause.' },
    { fr: '**Suivi** : responsable, statut, Jira, et verdict quand la correction est livrée. Un problème qui revient est signalé dans le récapitulatif.', en: '**Tracking**: owner, status, Jira, and a verdict once the fix ships. A problem that comes back is flagged in the recap.' },
    { fr: '**Exceptions assumées** : un problème connu peut être mis de côté, avec une raison et, au besoin, une date de fin.', en: '**Accepted exceptions**: a known problem can be set aside, with a reason and, if needed, an end date.' },
    { fr: '**Lisible par tous** : récapitulatif en vue technique ou pilotage, envoyé par webhook ou courriel.', en: '**Readable by everyone**: a recap in a technical or a management view, sent by webhook or email.' },
    { fr: '**Utilisable sans terminal** : le Hub lance une analyse depuis le navigateur, en français ou en anglais, avec un guide intégré.', en: '**Usable without a terminal**: the Hub runs an analysis from the browser, in French or English, with a built-in guide.' },
    { fr: '**Aide à corriger** : conseil par framework, tests et correctifs écrits avec Claude Code, jusqu’à la PR, à valider.', en: '**Help with the fix**: advice per framework, tests and fixes written with Claude Code, up to the PR, for you to approve.' },
    { fr: '**Dans l’outil du développeur** : plugin Claude Code déjà présent, et plugin JetBrains à venir pour passer du problème au code.', en: '**In the developer’s tool**: a Claude Code plugin today, and a JetBrains plugin to come, to go from the problem to the code.' },
    { fr: '**Vue côté base** : requêtes coûteuses lues dans PostgreSQL et MySQL.', en: '**The database side**: costly queries read from PostgreSQL and MySQL.' },
    { fr: '**Énergie et carbone** : estimation par gaspillage, avec borne basse et borne haute. Calcul aligné sur la [norme SCI](https://sci.greensoftware.foundation/) (ISO/IEC 21031:2024), avec l’intensité du réseau électrique en direct et l’énergie mesurée si on les branche.', en: '**Energy and carbon**: an estimate per piece of waste, with a low and a high bound. The calculation is aligned with the [SCI standard](https://sci.greensoftware.foundation/) (ISO/IEC 21031:2024), with live grid intensity and measured energy when you plug them in.' },
    { fr: '**Preuves** : rapports vérifiables, cartes signées, correspondance avec le [RGESN](https://ecoresponsable.numerique.gouv.fr/publications/referentiel-general-ecoconception/) et [ESRS E1](https://www.efrag.org/sites/default/files/sites/webpublishing/SiteAssets/ESRS%20E1%20Delegated-act-2023-5303-annex-1_en.pdf).', en: '**Evidence**: verifiable reports, signed cards, a mapping to the [RGESN](https://ecoresponsable.numerique.gouv.fr/publications/referentiel-general-ecoconception/) and [ESRS E1](https://www.efrag.org/sites/default/files/sites/webpublishing/SiteAssets/ESRS%20E1%20Delegated-act-2023-5303-annex-1_en.pdf).' },
    { fr: '**Libre et complet** : AGPL (Apache 2.0 pour le code du plugin Claude Code), connexion unique et droits inclus, aucune option payante.', en: '**Free and complete**: AGPL (Apache 2.0 for the code of the Claude Code plugin), single sign-on and permissions included, no paid option.' },
    { fr: '**Complémentaire** : métriques Prometheus et trois tableaux Grafana fournis.', en: '**A complement**: Prometheus metrics and three Grafana dashboards provided.' },
  ],
  cons: [
    { fr: '**Sources limitées** : il lit les traces, et la liste des requêtes les plus coûteuses que PostgreSQL et MySQL tiennent eux-mêmes. Il ne lit ni les logs, ni les métriques des applications, ni l’état réel du pool, et ne répond pas à une question libre sur les traces brutes.', en: '**Limited sources**: it reads traces, and the list of the costliest queries that PostgreSQL and MySQL keep themselves. It reads neither logs, nor application metrics, nor the real state of the pool, and does not answer a free-form question on raw traces.' },
    { fr: '**Il peut manquer certaines fonctionnalités** : Redis, MongoDB, Elasticsearch et la réception des messages sont ignorés.', en: '**Some features may be missing**: Redis, MongoDB, Elasticsearch and message consumption are ignored.' },
    { fr: '**Dépendant de l’instrumentation** : un rapport vide ne prouve pas qu’une application est saine, et produire des traces consomme aussi.', en: '**Dependent on the instrumentation**: an empty report does not prove an application healthy, and producing traces has a cost too.' },
    { fr: '**Parfois incertain** : quand l’instrumentation masque les valeurs SQL (`WHERE id = ?`), Perf Sentinel ne voit plus si la même requête est répétée avec des valeurs différentes (N+1) ou identiques (appel redondant). Il le devine alors d’après d’autres indices, comme l’ORM utilisé ou la durée des appels, et peut se tromper.', en: '**Sometimes uncertain**: when the instrumentation masks SQL values (`WHERE id = ?`), Perf Sentinel no longer sees whether the same query repeats with different values (N+1) or identical ones (redundant call). It then infers it from other clues, such as the ORM in use or the duration of the calls, and can be wrong.' },
    { fr: '**Carbone imprécis** : facteur 10 dans les deux sens sans mesure d’énergie, et 23 des 31 chiffres du calcul carbone [fixés par jugement](/fr/sources). « Évitable » ne veut pas dire « économisé » pour [diverses raisons physiques](/docs/fr/METHODOLOGY#lénergie-évitable-est-une-part-attributionnelle).', en: '**Imprecise carbon**: a factor of 10 either way without an energy measurement, and 23 of the 31 figures of the carbon calculation [set by judgement](/sources). “Avoidable” does not mean “saved”, for [several physical reasons](/docs/METHODOLOGY#avoidable-energy-is-an-attributional-share).' },
    { fr: '**À installer et à maintenir** : deux instances séparées, le daemon en `StatefulSet` et le Hub en `Deployment`. Environ 1 Go de mémoire mesuré en production sur le daemon, avec une rétention élevée.', en: '**To install and maintain**: two separate instances, the daemon as a `StatefulSet` and the Hub as a `Deployment`. About 1 GB of memory measured in production on the daemon, with a high retention.' },
    { fr: '**À sécuriser** : lectures ouvertes par défaut.', en: '**To secure**: reads are open by default.' },
    { fr: '**Alertes à brancher** : les métriques et des exemples de règles sont fournis, mais Prometheus et Alertmanager doivent envoyer l’alerte. Le Hub n’envoie pas d’alerte, seulement des récapitulatifs (par jour, semaine ou mois) et l’annonce des rapports publiés.', en: '**Alerts to wire**: the metrics and sample rules are provided, but Prometheus and Alertmanager have to send the alert. The Hub sends no alert, only recaps (daily, weekly or monthly) and the announcement of published reports.' },
  ],
};

export const FAMILIES = [
  { id: 'apm', name: { fr: 'APM et suivi d’erreurs', en: 'APM and error tracking' }, solutions: ['sentry', 'sentry-self-hosted', 'datadog', 'dynatrace', 'new-relic', 'appsignal'] },
  { id: 'self-hosted-observability', name: { fr: 'Observabilité auto-hébergée', en: 'Self-hosted observability' }, solutions: ['signoz-coroot-uptrace-elastic'] },
  { id: 'developer-tools', name: { fr: 'Outils du développeur', en: 'Developer tools' }, solutions: ['digma', 'bullet-laravel-hypersistence', 'pyroscope'] },
  { id: 'energy-and-carbon', name: { fr: 'Énergie et carbone', en: 'Energy and carbon' }, solutions: ['otjae', 'kepler-scaphandre-alumet', 'green-metrics-tool', 'cloud-carbon-footprint'] },
];

const CORRELATIONS = { fr: 'Les corrélations de Perf Sentinel montrent seulement que deux problèmes se suivent.', en: 'The correlations of Perf Sentinel only show that two problems follow each other.' };
export const SOLUTIONS = [
  {
    id: 'sentry', name: { fr: 'Sentry en ligne', en: 'Sentry, hosted' },
    gist: { fr: 'Erreurs, navigateur et mobile en plus des N+1. Ne bloque pas de PR.', en: 'Errors, browser and mobile on top of N+1 calls. Blocks no PR.' },
    notes: [{ fr: '**À égalité** : suivi, régressions, Jira et correctif par IA. Sentry [ouvre la PR](https://docs.sentry.io/product/ai-in-sentry/seer/) depuis son produit. Perf Sentinel le fait avec Claude Code, et on valide chaque étape.', en: '**On par**: tracking, regressions, Jira and an AI fix. Sentry [opens the PR](https://docs.sentry.io/product/ai-in-sentry/seer/) from its product. Perf Sentinel does it with Claude Code, and you approve each step.' }],
    pros: [
      { fr: 'Couvre aussi les erreurs, le navigateur et le mobile.', en: 'Also covers errors, the browser and mobile.' },
      { fr: 'Change seul le statut des [régressions](https://docs.sentry.io/product/issues/states-triage/). Dans Perf Sentinel, le récapitulatif les signale, puis une personne rouvre la correction.', en: 'Changes the status of [regressions](https://docs.sentry.io/product/issues/states-triage/) by itself. In Perf Sentinel, the recap flags them, then a person reopens the fix.' },
      { fr: `Son IA [cherche la cause](https://docs.sentry.io/product/ai-in-sentry/seer/autofix/) d’un problème, y compris dans un autre service. ${CORRELATIONS.fr}`, en: `Its AI [looks for the cause](https://docs.sentry.io/product/ai-in-sentry/seer/autofix/) of a problem, in another service too. ${CORRELATIONS.en}` },
      { fr: 'Aucun serveur à installer ni à maintenir, produit mûr.', en: 'No server to install or maintain, a mature product.' },
    ],
    cons: [
      { fr: 'Données hébergées chez Sentry, avec une [région européenne](https://docs.sentry.io/organization/data-storage-location/). [Facturation](https://sentry.io/pricing/) au volume, spans compris.', en: 'Data hosted by Sentry, with a [European region](https://docs.sentry.io/organization/data-storage-location/). [Billing](https://sentry.io/pricing/) by volume, spans included.' },
      { fr: 'Ne bloque pas une PR sur un anti-pattern.', en: 'Does not block a PR on an anti-pattern.' },
      { fr: 'Requêtes SQL en série détectées seulement pour des [`SELECT` sans `WHERE` ni paramètre](https://docs.sentry.io/product/issues/issue-details/performance-issues/consecutive-db-queries/).', en: 'Serial SQL queries detected only for [`SELECT` without `WHERE` or parameter](https://docs.sentry.io/product/issues/issue-details/performance-issues/consecutive-db-queries/).' },
      { fr: 'Détection sur des traces OTLP [désactivée par défaut dans son code](https://github.com/getsentry/sentry/blob/master/src/sentry/options/defaults.py). Perf Sentinel est conçu pour OpenTelemetry.', en: 'Detection on OTLP traces [off by default in its code](https://github.com/getsentry/sentry/blob/master/src/sentry/options/defaults.py). Perf Sentinel is built for OpenTelemetry.' },
      { fr: 'Ni énergie côté serveur, ni carbone.', en: 'No server-side energy, no carbon.' },
    ],
  },
  {
    id: 'sentry-self-hosted', name: { fr: 'Sentry auto-hébergé', en: 'Sentry, self-hosted' },
    gist: { fr: 'Le même, chez soi, avec 32 Go de RAM conseillés et sans son IA.', en: 'The same on your own servers, with 32 GB of RAM recommended and without its AI.' },
    notes: [{ fr: '**À égalité** : données chez soi, connexion unique, suivi, régressions, Jira, et pas de support dédié.', en: '**On par**: data on your own servers, single sign-on, tracking, regressions, Jira, and no dedicated support.' }],
    pros: [
      { fr: 'Couvre aussi les erreurs, le navigateur et le mobile.', en: 'Also covers errors, the browser and mobile.' },
      { fr: 'Beaucoup plus éprouvé.', en: 'Far more battle-tested.' },
    ],
    cons: [
      { fr: 'Lourd : [au moins 16 Go de RAM et 16 Go de swap](https://develop.sentry.dev/self-hosted/), 32 Go de RAM conseillés.', en: 'Heavy: [at least 16 GB of RAM and 16 GB of swap](https://develop.sentry.dev/self-hosted/), 32 GB of RAM recommended.' },
      { fr: 'Sentry ne maintient que [Docker Compose](https://develop.sentry.dev/self-hosted/support/). Perf Sentinel fournit un chart Helm.', en: 'Sentry only maintains [Docker Compose](https://develop.sentry.dev/self-hosted/support/). Perf Sentinel provides a Helm chart.' },
      { fr: '[Licence FSL](https://github.com/getsentry/sentry/blob/master/LICENSE.md), qui interdit d’en faire un produit concurrent. Chaque version passe sous Apache 2.0 après deux ans. Perf Sentinel est sous AGPL.', en: '[FSL licence](https://github.com/getsentry/sentry/blob/master/LICENSE.md), which forbids making a competing product. Each version turns Apache 2.0 after two years. Perf Sentinel is under AGPL.' },
      { fr: 'Comme en ligne : aucune PR bloquée sur un anti-pattern, moins de requêtes SQL en série détectées, ni énergie côté serveur ni carbone.', en: 'As hosted: no PR blocked on an anti-pattern, fewer serial SQL queries detected, no server-side energy and no carbon.' },
      { fr: 'IA de recherche de cause et de correction [non fournie en auto-hébergé](https://develop.sentry.dev/self-hosted/).', en: 'The AI that looks for causes and fixes is [not provided when self-hosted](https://develop.sentry.dev/self-hosted/).' },
    ],
  },
  {
    id: 'datadog', name: same('Datadog'),
    gist: { fr: 'Supervision complète. N+1 SQL et appels d’API en série, sans blocage de PR sur eux.', en: 'Full monitoring. SQL N+1 and serial API calls, without a PR gate on them.' },
    notes: [{ fr: '**À égalité** : statut, ticket Jira et correctif par IA. Datadog les intègre à ses [recommandations](https://docs.datadoghq.com/tracing/recommendations/). Perf Sentinel les a avec son Hub et Claude Code.', en: '**On par**: status, Jira ticket and an AI fix. Datadog builds them into its [recommendations](https://docs.datadoghq.com/tracing/recommendations/). Perf Sentinel has them with its Hub and Claude Code.' }],
    pros: [
      { fr: 'Supervision complète.', en: 'Full monitoring.' },
      { fr: `[Cherche la cause](https://docs.datadoghq.com/watchdog/rca/) d’une anomalie parmi quatre types, dont un déploiement ou un pic de trafic. ${CORRELATIONS.fr}`, en: `[Looks for the cause](https://docs.datadoghq.com/watchdog/rca/) of an anomaly among four types, including a deployment or a traffic spike. ${CORRELATIONS.en}` },
      { fr: 'Aucun serveur à installer ni à maintenir, support commercial.', en: 'No server to install or maintain, commercial support.' },
      { fr: 'Affiche l’énergie par serveur, conteneur ou processus avec une intégration ([Kepler](https://docs.datadoghq.com/integrations/kepler/), [Scaphandre](https://docs.datadoghq.com/integrations/scaphandre/) ou MetricsHub).', en: 'Shows energy per server, container or process with an integration ([Kepler](https://docs.datadoghq.com/integrations/kepler/), [Scaphandre](https://docs.datadoghq.com/integrations/scaphandre/) or MetricsHub).' },
    ],
    cons: [
      { fr: 'Interface et pilotage toujours chez Datadog, sur ses [sites cloud](https://docs.datadoghq.com/getting_started/site/). [Stocker les données dans votre propre cloud](https://docs.datadoghq.com/byoc/) est possible pour les logs, et en préversion pour les traces.', en: 'Interface and control always at Datadog, on its [cloud sites](https://docs.datadoghq.com/getting_started/site/). [Storing the data in your own cloud](https://docs.datadoghq.com/byoc/) is possible for logs, and in preview for traces.' },
      { fr: '[Prix](https://www.datadoghq.com/pricing/list/) par hôte, plus le volume de traces reçu et indexé.', en: '[Price](https://www.datadoghq.com/pricing/list/) per host, plus the volume of traces received and indexed.' },
      { fr: 'Ses [contrôles de PR](https://docs.datadoghq.com/pr_gates/) ne citent pas les N+1.', en: 'Its [PR gates](https://docs.datadoghq.com/pr_gates/) do not mention N+1 calls.' },
      { fr: 'Aucune recommandation prête à l’emploi pour la messagerie (envois répétés vers un message broker comme Kafka ou Pulsar), le fanout ou la redondance. Une alerte sur mesure reste possible.', en: 'No ready-made recommendation for messaging (repeated sends to a message broker such as Kafka or Pulsar), fanout or redundancy. A custom alert remains possible.' },
      { fr: 'Carbone par serveur et par site seulement, avec le module tiers payant [MetricsHub](https://docs.datadoghq.com/integrations/metricshub/). Rien par gaspillage.', en: 'Carbon per server and per site only, with the paid third-party module [MetricsHub](https://docs.datadoghq.com/integrations/metricshub/). Nothing per piece of waste.' },
    ],
  },
  {
    id: 'dynatrace', name: same('Dynatrace'),
    gist: { fr: 'Supervision complète. Énergie et carbone jusqu’à l’application, N+1 à chercher à la main.', en: 'Full monitoring. Energy and carbon down to the application, N+1 calls to look for by hand.' },
    notes: [{ fr: '**À égalité** : auto-hébergement, avec sa [version Managed](https://docs.dynatrace.com/managed). Statut et ticket Jira pour chaque problème.', en: '**On par**: self-hosting, with its [Managed edition](https://docs.dynatrace.com/managed). Status and Jira ticket for each problem.' }],
    pros: [
      { fr: '[Chiffre l’énergie et le carbone](https://docs.dynatrace.com/latest/observe/cost-and-carbon-optimization/concepts-concepts-cost-and-carbon-optimization) de toute l’infrastructure. Sa documentation ne les décrit que pour la version en ligne.', en: '[Puts a figure on the energy and carbon](https://docs.dynatrace.com/latest/observe/cost-and-carbon-optimization/concepts-concepts-cost-and-carbon-optimization) of the whole infrastructure. Its documentation only describes them for the hosted edition.' },
      { fr: `[Cherche la cause](https://docs.dynatrace.com/latest/intelligence/root-cause-analysis-concepts) d’un incident en suivant les dépendances entre services. ${CORRELATIONS.fr}`, en: `[Looks for the cause](https://docs.dynatrace.com/latest/intelligence/root-cause-analysis-concepts) of an incident by following the dependencies between services. ${CORRELATIONS.en}` },
      { fr: 'Repère seul les [requêtes lentes](https://docs.dynatrace.com/latest/observe/databases) et les bases qui ralentissent.', en: 'Spots [slow queries](https://docs.dynatrace.com/latest/observe/databases) and slowing databases by itself.' },
      { fr: 'Supervision complète, avec support.', en: 'Full monitoring, with support.' },
    ],
    cons: [
      { fr: 'Carbone arrêté [à l’hôte, à Kubernetes et à l’application](https://www.dynatrace.com/hub/detail/carbon-impact/), sans lien avec une requête évitable.', en: 'Carbon stops [at the host, Kubernetes and the application](https://www.dynatrace.com/hub/detail/carbon-impact/), with no link to an avoidable request.' },
      { fr: 'Cite le N+1 parmi ses usages, mais sa documentation ne décrit aucun détecteur automatique : on le [cherche à la main](https://docs.dynatrace.com/latest/observe/distributed-tracing/use-cases/use-traces-and-dql-to-spot-patterns) dans les traces.', en: 'Names the N+1 among its use cases, but its documentation describes no automatic detector: you [look for it by hand](https://docs.dynatrace.com/latest/observe/distributed-tracing/use-cases/use-traces-and-dql-to-spot-patterns) in the traces.' },
      { fr: 'Sait [bloquer une livraison](https://docs.dynatrace.com/latest/operate/quality-gates) sur des objectifs à définir, pas une PR sur un anti-pattern.', en: 'Can [block a release](https://docs.dynatrace.com/latest/operate/quality-gates) on objectives you define, not a PR on an anti-pattern.' },
      { fr: 'Logiciel propriétaire.', en: 'Proprietary software.' },
    ],
  },
  {
    id: 'new-relic', name: same('New Relic'),
    gist: { fr: 'Supervision complète. N+1 et SQL lent ou en série.', en: 'Full monitoring. N+1 and slow or serial SQL.' },
    notes: [{ fr: '**À égalité** : détection des N+1 et du SQL lent ou en série, en version finale chez New Relic [depuis octobre 2026](https://docs.newrelic.com/whats-new/2026/10/whats-new-10-08-performance-risks-inbox/).', en: '**On par**: detection of N+1 and slow or serial SQL, generally available in New Relic [since October 2026](https://docs.newrelic.com/whats-new/2026/10/whats-new-10-08-performance-risks-inbox/).' }],
    pros: [
      { fr: 'Supervision complète, support, aucun serveur à installer ni à maintenir.', en: 'Full monitoring, support, no server to install or maintain.' },
      { fr: '[Regroupe les alertes liées](https://docs.newrelic.com/docs/alerts/organize-alerts/change-applied-intelligence-correlation-logic-decisions/), selon le temps, le contexte et les dépendances entre services. Perf Sentinel corrèle des anti-patterns, pas des alertes.', en: '[Groups related alerts](https://docs.newrelic.com/docs/alerts/organize-alerts/change-applied-intelligence-correlation-logic-decisions/) by time, context and dependencies between services. Perf Sentinel correlates anti-patterns, not alerts.' },
    ],
    cons: [
      { fr: 'Ne bloque pas une PR sur un anti-pattern. Son [application GitHub](https://docs.newrelic.com/whats-new/2023/04/whats-new-04-20-github-integration/), expérimentale, bloque un déploiement sur une alerte.', en: 'Does not block a PR on an anti-pattern. Its [GitHub app](https://docs.newrelic.com/whats-new/2023/04/whats-new-04-20-github-integration/), experimental, blocks a deployment on an alert.' },
      { fr: 'Responsable, statut et ticket Jira documentés [pour les erreurs](https://docs.newrelic.com/docs/triage-inbox/errors-inbox/). Pour les N+1, seul un [état](https://docs.newrelic.com/docs/triage-inbox/performance-risks/access-and-use/) l’est.', en: 'Owner, status and Jira ticket documented [for errors](https://docs.newrelic.com/docs/triage-inbox/errors-inbox/). For N+1 calls, only a [state](https://docs.newrelic.com/docs/triage-inbox/performance-risks/access-and-use/) is.' },
      { fr: 'Les N+1 ne sont cherchés [que dans les requêtes de base de données](https://docs.newrelic.com/docs/triage-inbox/performance-risks/introduction/).', en: 'N+1 calls are looked for [in database queries only](https://docs.newrelic.com/docs/triage-inbox/performance-risks/introduction/).' },
      { fr: 'Données hébergées dans les [régions de New Relic](https://docs.newrelic.com/docs/accounts/accounts-billing/account-setup/choose-your-data-center/) uniquement.', en: 'Data hosted in the [New Relic regions](https://docs.newrelic.com/docs/accounts/accounts-billing/account-setup/choose-your-data-center/) only.' },
      { fr: 'Énergie et carbone par serveur physique seulement, avec le module [Hardware Sentry](https://docs.newrelic.com/whats-new/2024/02/whats-new-02-27-hardware-sentry-integration/), et pas par gaspillage.', en: 'Energy and carbon per physical server only, with the [Hardware Sentry](https://docs.newrelic.com/whats-new/2024/02/whats-new-02-27-hardware-sentry-integration/) module, and not per piece of waste.' },
    ],
  },
  {
    id: 'appsignal', name: same('AppSignal'),
    gist: { fr: 'N+1 et SQL lent, en ligne seulement.', en: 'N+1 and slow SQL, hosted only.' },
    notes: [{ fr: '**À égalité** : N+1 repéré [dans la trace](https://docs.appsignal.com/trace-page), même entre services.', en: '**On par**: N+1 calls spotted [in the trace](https://docs.appsignal.com/trace-page), across services too.' }],
    pros: [
      { fr: 'Aucun serveur à installer ni à maintenir.', en: 'No server to install or maintain.' },
      { fr: 'Couvre aussi les erreurs, avec responsable et statut.', en: 'Also covers errors, with an owner and a status.' },
    ],
    cons: [
      { fr: 'Deux motifs, le N+1 et le [SQL lent](https://docs.appsignal.com/guides/slow-queries), contre 12.', en: 'Two patterns, the N+1 and [slow SQL](https://docs.appsignal.com/guides/slow-queries), against 12.' },
      { fr: 'Responsable et statut [pour les erreurs](https://docs.appsignal.com/appsignal/terminology), pas pour les N+1.', en: 'Owner and status [for errors](https://docs.appsignal.com/appsignal/terminology), not for N+1 calls.' },
      { fr: 'Données hébergées chez AppSignal, qui n’existe qu’en ligne.', en: 'Data hosted by AppSignal, which only exists as a hosted service.' },
      { fr: 'Ni PR bloquée, ni carbone, ni rapport périodique ou signé.', en: 'No PR gate, no carbon, no periodic or signed report.' },
    ],
  },
  {
    id: 'signoz-coroot-uptrace-elastic', name: { fr: 'SigNoz, Coroot, Uptrace et Elastic', en: 'SigNoz, Coroot, Uptrace and Elastic' },
    gist: { fr: 'Traces et métriques réunies, chez soi. À vous de chercher les anti-patterns.', en: 'Traces and metrics together, on your own servers. Finding the anti-patterns is up to you.' },
    notes: [{ fr: '**À égalité** : auto-hébergement et tableaux de bord. Responsable et statut chez Uptrace et Elastic, ticket Jira chez [SigNoz](https://signoz.io/docs/alerts-management/notification-channel/jira/) et Elastic.', en: '**On par**: self-hosting and dashboards. Owner and status in Uptrace and Elastic, Jira ticket in [SigNoz](https://signoz.io/docs/alerts-management/notification-channel/jira/) and Elastic.' }],
    pros: [
      { fr: 'Réunissent traces et métriques, avec recherche libre.', en: 'Bring traces and metrics together, with free-form search.' },
      { fr: '[Coroot](https://github.com/coroot/coroot) collecte sans instrumenter le code.', en: '[Coroot](https://github.com/coroot/coroot) collects without instrumenting the code.' },
      { fr: 'Servent aussi de base de traces. Perf Sentinel n’en a pas, mais relit celles de Tempo ou de Jaeger.', en: 'Also act as a trace store. Perf Sentinel has none, but reads those of Tempo or Jaeger.' },
      { fr: 'Elastic chiffre le CO₂ de tout le code qui consomme du processeur, pas seulement des accès aux données. Il part du temps CPU réellement échantillonné, alors que Perf Sentinel compte par défaut des opérations.', en: 'Elastic puts a figure on the CO₂ of all the code that uses the CPU, not only data access. It starts from sampled CPU time, while Perf Sentinel counts operations by default.' },
      { fr: 'Alertes intégrées. Celles de Perf Sentinel passent par Prometheus et Alertmanager.', en: 'Built-in alerts. Those of Perf Sentinel go through Prometheus and Alertmanager.' },
      { fr: `Coroot [cherche la cause](https://docs.coroot.com/ai/overview/) d’une anomalie en suivant les dépendances entre services, dans son offre payante ou avec 10 analyses gratuites par mois. ${CORRELATIONS.fr}`, en: `Coroot [looks for the cause](https://docs.coroot.com/ai/overview/) of an anomaly by following the dependencies between services, in its paid edition or with 10 free analyses a month. ${CORRELATIONS.en}` },
      { fr: 'Les trois autres font une partie du chemin. Uptrace [regroupe les alertes](https://uptrace.dev/features/alerting) en incidents, à la main, ou automatiquement si on branche une IA. SigNoz relie des alertes avec une IA : [la vôtre](https://signoz.io/docs/ai/use-cases/alert-correlation-analysis/), ou [son assistant](https://signoz.io/docs/ai/noz/), réservé à son offre en ligne. Elastic [relie une lenteur ou un échec](https://www.elastic.co/docs/solutions/observability/apm/find-transaction-latency-failure-correlations) à des attributs, comme l’hôte ou la région, et peut [lancer un agent IA](https://www.elastic.co/docs/explore-analyze/workflows/use-cases/observability/root-cause-analysis) sur une alerte.', en: 'The other three go part of the way. Uptrace [groups alerts](https://uptrace.dev/features/alerting) into incidents, by hand, or automatically when an AI is plugged in. SigNoz connects alerts with an AI: [yours](https://signoz.io/docs/ai/use-cases/alert-correlation-analysis/), or [its assistant](https://signoz.io/docs/ai/noz/), kept for its hosted service. Elastic [ties slowness or a failure](https://www.elastic.co/docs/solutions/observability/apm/find-transaction-latency-failure-correlations) to attributes, such as the host or the region, and can [start an AI agent](https://www.elastic.co/docs/explore-analyze/workflows/use-cases/observability/root-cause-analysis) on an alert.' },
    ],
    cons: [
      { fr: 'Aucun anti-pattern signalé d’office chez SigNoz, Coroot et Elastic. [Uptrace](https://uptrace.dev/features/traces) replie les boucles dans la trace, sans ouvrir de problème, et fournit [une requête pour chercher les N+1](https://uptrace.dev/features/traces/querying-traces).', en: 'No anti-pattern flagged out of the box in SigNoz, Coroot and Elastic. [Uptrace](https://uptrace.dev/features/traces) folds loops in the trace, without opening a problem, and provides [a query to look for N+1 calls](https://uptrace.dev/features/traces/querying-traces).' },
      { fr: 'Aucune PR bloquée sur un anti-pattern, aucun rapport énergie et carbone vérifiable.', en: 'No PR blocked on an anti-pattern, no verifiable energy and carbon report.' },
      { fr: 'Aucun carbone par gaspillage. [Elastic](https://www.elastic.co/docs/solutions/observability/infra-and-hosts/analyze-compare-hosts) l’estime par fonction, mais ne détecte ni N+1 ni redondance : il ne peut pas dire quelle part est évitable. Les trois autres ne l’estiment pas.', en: 'No carbon per piece of waste. [Elastic](https://www.elastic.co/docs/solutions/observability/infra-and-hosts/analyze-compare-hosts) estimates it per function, but detects neither N+1 calls nor redundancy: it cannot say which part is avoidable. The other three do not estimate it.' },
      { fr: 'Elastic donne un seul chiffre de carbone, avec une [puissance par cœur supposée](https://github.com/elastic/elasticsearch/blob/main/x-pack/plugin/profiling/src/main/java/org/elasticsearch/xpack/profiling/action/CO2Calculator.java), non mesurée : 7 W en x86 et 2,8 W en ARM par défaut, [réglables](https://www.elastic.co/docs/reference/kibana/advanced-settings). Perf Sentinel donne une borne basse et une borne haute, à partir d’une puissance mesurée si elle existe.', en: 'Elastic gives a single carbon figure, with an [assumed power per core](https://github.com/elastic/elasticsearch/blob/main/x-pack/plugin/profiling/src/main/java/org/elasticsearch/xpack/profiling/action/CO2Calculator.java), not measured: 7 W on x86 and 2.8 W on ARM by default, [adjustable](https://www.elastic.co/docs/reference/kibana/advanced-settings). Perf Sentinel gives a low and a high bound, from a measured power when there is one.' },
      { fr: '[Options payantes](https://www.elastic.co/subscriptions) chez Elastic : CO₂, corrélations, responsable d’un dossier et connecteur Jira. [Droits fins](https://signoz.io/docs/manage/administrator-guide/iam/roles/) chez SigNoz.', en: '[Paid options](https://www.elastic.co/subscriptions) in Elastic: CO₂, correlations, case owner and Jira connector. [Fine-grained permissions](https://signoz.io/docs/manage/administrator-guide/iam/roles/) in SigNoz.' },
      { fr: 'Base de traces à installer et à maintenir, ClickHouse pour SigNoz, Coroot et Uptrace. SigNoz demande [au moins 4 Go de mémoire](https://signoz.io/docs/install/docker/).', en: 'A trace store to install and maintain, ClickHouse for SigNoz, Coroot and Uptrace. SigNoz asks for [at least 4 GB of memory](https://signoz.io/docs/install/docker/).' },
    ],
  },
  {
    id: 'digma', name: same('Digma'),
    gist: { fr: 'Suivi des problèmes dans l’éditeur. Son plugin est marqué obsolète.', en: 'Problems tracked in the editor. Its plugin is marked deprecated.' },
    notes: [{ fr: '**À égalité** : liste des problèmes, dont les [N+1](https://docs.digma.ai/digma-developer-guide/digma-features/insights), et données de [plusieurs environnements](https://docs.digma.ai/digma-developer-guide/digma-core-concepts/environments), dont la CI et la production.', en: '**On par**: a list of problems, [N+1 calls](https://docs.digma.ai/digma-developer-guide/digma-features/insights) included, and data from [several environments](https://docs.digma.ai/digma-developer-guide/digma-core-concepts/environments), CI and production included.' }],
    pros: [
      { fr: 'Né dans l’éditeur. Perf Sentinel passe aujourd’hui par Claude Code, et son plugin JetBrains est à venir.', en: 'Born in the editor. Perf Sentinel goes through Claude Code today, and its JetBrains plugin is to come.' },
      { fr: 'Une [action GitHub](https://github.com/digma-ai/digma-actions/tree/main/assert-no-issues) fait échouer la CI s’il reste des problèmes. Elle est en bêta, sans mise à jour depuis avril 2025.', en: 'A [GitHub Action](https://github.com/digma-ai/digma-actions/tree/main/assert-no-issues) fails the CI while problems remain. It is in beta, without an update since April 2025.' },
    ],
    cons: [
      { fr: 'Digma [a rejoint la plateforme IA de JetBrains](https://digma.ai/). Son [plugin](https://plugins.jetbrains.com/plugin/19470-digma-continuous-feedback), marqué obsolète, n’a plus de version depuis juin 2025.', en: 'Digma [joined the JetBrains AI platform](https://digma.ai/). Its [plugin](https://plugins.jetbrains.com/plugin/19470-digma-continuous-feedback), marked deprecated, has had no release since June 2025.' },
      { fr: 'Limité à la JVM et à .NET.', en: 'Limited to the JVM and .NET.' },
      { fr: 'Pas de carbone.', en: 'No carbon.' },
    ],
  },
  {
    id: 'bullet-laravel-hypersistence', name: { fr: 'Bullet, preventLazyLoading et Hypersistence Utils', en: 'Bullet, preventLazyLoading and Hypersistence Utils' },
    gist: { fr: 'Une bibliothèque dans les tests, pour un seul framework.', en: 'A library in the tests, for a single framework.' },
    notes: [{ fr: '**À égalité** : peuvent faire échouer un test, donc bloquer une PR.', en: '**On par**: they can fail a test, and so block a PR.' }],
    pros: [
      { fr: 'Une bibliothèque suffit (deux pour Hypersistence Utils), sans traces ni serveur.', en: 'One library is enough (two for Hypersistence Utils), without traces or a server.' },
      { fr: '[Bullet](https://github.com/flyerhzm/bullet) et [Laravel](https://laravel.com/php/docs/eloquent-relationships#preventing-lazy-loading) voient l’ORM de l’intérieur, sans déduction.', en: '[Bullet](https://github.com/flyerhzm/bullet) and [Laravel](https://laravel.com/php/docs/eloquent-relationships#preventing-lazy-loading) see the ORM from the inside, without inferring.' },
    ],
    cons: [
      { fr: 'Limitées à Rails, Laravel ou Hibernate.', en: 'Limited to Rails, Laravel or Hibernate.' },
      { fr: '[Hypersistence Utils](https://github.com/vladmihalcea/hypersistence-utils) compte les requêtes SQL : le nombre attendu s’écrit dans chaque test.', en: '[Hypersistence Utils](https://github.com/vladmihalcea/hypersistence-utils) counts SQL statements: the expected number is written in each test.' },
      { fr: 'Ne voient ni HTTP, ni message brokers, ni appels entre services.', en: 'They see neither HTTP, nor message brokers, nor calls between services.' },
      { fr: 'Ni historique, ni carbone.', en: 'No history, no carbon.' },
    ],
  },
  {
    id: 'pyroscope', name: same('Pyroscope'),
    gist: { fr: 'Processeur et mémoire jusqu’à la ligne de code.', en: 'CPU and memory down to the line of code.' },
    pros: [{ fr: '[Pyroscope](https://github.com/grafana/pyroscope) montre le processeur et la mémoire jusqu’à la ligne de code. Perf Sentinel n’y voit rien.', en: '[Pyroscope](https://github.com/grafana/pyroscope) shows CPU and memory down to the line of code. Perf Sentinel sees nothing there.' }],
    cons: [
      { fr: 'Ne nomme pas les anti-patterns d’accès aux données.', en: 'Does not name data access anti-patterns.' },
      { fr: 'Ni carbone, ni PR bloquée, ni suivi.', en: 'No carbon, no PR gate, no tracking.' },
    ],
  },
  {
    id: 'otjae', name: same('OTJAE'),
    gist: { fr: 'Ressources par span, énergie et carbone par transaction, sur la JVM.', en: 'Resources per span, energy and carbon per transaction, on the JVM.' },
    pros: [
      { fr: '[OTJAE](https://github.com/RETIT/opentelemetry-javaagent-extension) relève le processeur et la mémoire par span et, sur Linux, en option, le disque et le réseau. Par défaut, Perf Sentinel compte des opérations.', en: '[OTJAE](https://github.com/RETIT/opentelemetry-javaagent-extension) reads CPU and memory per span and, on Linux, optionally, disk and network. By default, Perf Sentinel counts operations.' },
      { fr: 'Fournit des tableaux Grafana d’exemple, qui en tirent l’énergie et le carbone par transaction.', en: 'Provides sample Grafana dashboards, which derive the energy and carbon per transaction.' },
    ],
    cons: [
      { fr: 'Limité à la JVM, sans détection du gaspillage.', en: 'Limited to the JVM, without waste detection.' },
      { fr: 'Ni PR bloquée, ni suivi.', en: 'No PR gate, no tracking.' },
    ],
  },
  {
    id: 'kepler-scaphandre-alumet', name: { fr: 'Kepler, Scaphandre et Alumet', en: 'Kepler, Scaphandre and Alumet' },
    gist: { fr: 'Mesurent l’énergie. Perf Sentinel sait les lire.', en: 'They measure energy. Perf Sentinel can read them.' },
    notes: [{ fr: '**À retenir** : Perf Sentinel les utilise comme sources d’énergie.', en: '**Worth knowing**: Perf Sentinel uses them as energy sources.' }],
    pros: [
      { fr: 'S’appuient surtout sur les compteurs du processeur. Sans eux, Perf Sentinel estime l’énergie.', en: 'They mostly rely on the counters of the processor. Without them, Perf Sentinel estimates the energy.' },
      { fr: 'Alumet sait aussi en tirer le carbone, avec un [plugin](https://github.com/alumet-dev/alumet/tree/main/plugins/energy-to-carbon).', en: 'Alumet can also derive the carbon, with a [plugin](https://github.com/alumet-dev/alumet/tree/main/plugins/energy-to-carbon).' },
    ],
    cons: [
      { fr: 'Ne désignent pas la requête à corriger.', en: 'They do not point to the request to fix.' },
      { fr: 'Demandent en général un accès au matériel. Perf Sentinel donne une estimation sans.', en: 'They usually need access to the hardware. Perf Sentinel gives an estimate without it.' },
    ],
  },
  {
    id: 'green-metrics-tool', name: same('Green Metrics Tool'),
    gist: { fr: 'Mesure l’énergie d’un scénario rejoué.', en: 'Measures the energy of a replayed scenario.' },
    pros: [{ fr: '[Green Metrics Tool](https://www.green-coding.io/products/green-metrics-tool/) mesure l’énergie de toute l’application, et [l’estime par conteneur](https://docs.green-coding.io/docs/measuring/measuring-containers/).', en: '[Green Metrics Tool](https://www.green-coding.io/products/green-metrics-tool/) measures the energy of the whole application, and [estimates it per container](https://docs.green-coding.io/docs/measuring/measuring-containers/).' }],
    cons: [
      { fr: 'Mesure un scénario, pas le trafic réel.', en: 'Measures a scenario, not the real traffic.' },
      { fr: 'Ne désigne pas la requête à corriger.', en: 'Does not point to the request to fix.' },
    ],
  },
  {
    id: 'cloud-carbon-footprint', name: same('Cloud Carbon Footprint'),
    gist: { fr: 'Carbone estimé depuis la facture du cloud.', en: 'Carbon estimated from the cloud bill.' },
    pros: [{ fr: '[Cloud Carbon Footprint](https://www.cloudcarbonfootprint.org/docs/methodology/) part de la facture et de l’usage du cloud, sans instrumenter les applications.', en: '[Cloud Carbon Footprint](https://www.cloudcarbonfootprint.org/docs/methodology/) starts from the cloud bill and usage, without instrumenting the applications.' }],
    cons: [{ fr: 'S’arrête aux services, aux comptes et aux [étiquettes](https://www.cloudcarbonfootprint.org/docs/tagging/) du cloud, sans descendre jusqu’au code.', en: 'Stops at the services, accounts and [tags](https://www.cloudcarbonfootprint.org/docs/tagging/) of the cloud, without going down to the code.' }],
  },
];

export const NOTES = [
  { fr: '**Dynatrace** : sa documentation publique, en ligne et Managed, a été parcourue sans y trouver de détecteur automatique de N+1. Cela ne prouve pas son absence du produit.', en: '**Dynatrace**: its public documentation, hosted and Managed, was searched without finding an automatic N+1 detector. That does not prove it is absent from the product.' },
  { fr: '**Aucun équivalent trouvé** pour le carbone par gaspillage : c’est le résultat d’une recherche, pas une preuve. Les plus proches sont Elastic, qui estime le CO₂ par fonction, et OTJAE, par transaction.', en: '**No equivalent found** for carbon per piece of waste: this is the result of a search, not a proof. The closest are Elastic, which estimates CO₂ per function, and OTJAE, per transaction.' },
  { fr: '**Sentry** : son code sait chercher des problèmes dans des traces OTLP, mais cette détection est désactivée par défaut. Sa documentation ne dit pas si elle est active en ligne.', en: '**Sentry**: its code can look for problems in OTLP traces, but that detection is off by default. Its documentation does not say whether it is on in the hosted service.' },
  { fr: '**Elastic** : sa méthode carbone et sa licence viennent de la lecture de son code source, sans essai.', en: '**Elastic**: its carbon method and its licence come from reading its source code, without a trial.' },
  { fr: '**Une erreur ?** [Signalez-la dans une issue](https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/issues).', en: '**Spotted a mistake?** [Report it in an issue](https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/issues).' },
];
