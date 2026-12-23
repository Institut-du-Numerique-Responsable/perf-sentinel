// Generates performance.html and fr/performance.html:
//   node scripts/build-performance.mjs [outDir]
// Every figure is written here with its version and machine. The ClickHouse ones are medians
// of 3 runs, each run being the sum of its queries, measured in December 2026 (the idle CPU was read once), the throughput and the
// production figures come from the engine's README. A figure that changes changes here.
import { pathToFileURL } from 'node:url';
import { CHEVRON, contents, intro, section, writePages } from './evaluation-kit.mjs';

const GO = 1024;
// [ClickHouse 26.11, Perf Sentinel 0.56.0], memory in MiB, CPU and durations in seconds.
const PEAK = { 1: [1626, 423], 10: [2785, 412], 50: [6876, 422] };
const CPU = { 1: [1.84, 1.88], 10: [16.04, 18.35], 50: [84.23, 92.45] };
const FILE_TIME = { 10000: [0.05, 0.014], 100000: [0.102, 0.112], 1000000: [0.515, 1.103] };
const FILE_PEAK = { 10000: [325, 41], 100000: [495, 177], 1000000: [798, 1447] };
const IDLE_RSS = [918, 22.9];
const IDLE_DOCKER = [586.5, 15.1];
const IDLE_CPU = [10.6, 0.003]; // % of one core
const READ_CPU = [38.04, 0.00075];
// [dataset, machine, thousand events per second, p50 / p99 in µs], engine 0.8.5, one thread.
const THROUGHPUT = [['repeated', 'x86 Xeon 8481C', 576, [1.72, 1.88]], ['repeated', 'Apple M4 Pro', 1230, [0.81, 0.89]], ['varied', 'x86 Xeon 8481C', 640, [1.54, 1.69]], ['varied', 'Apple M4 Pro', 1330, [0.75, 0.81]]];

export function performanceMain(lang) {
  const t = (fr, en) => (lang === 'fr' ? fr : en);
  const num = (v, d = 0) => {
    const [i, f] = v.toFixed(d).split('.');
    const whole = i.replace(/\B(?=(\d{3})+$)/g, t(' ', ','));
    return f ? whole + t(',', '.') + f : whole;
  };
  const mb = t('Mo', 'MB'), gb = t('Go', 'GB');
  const memory = (mib) => mib >= 1000 ? `${num(mib / GO, 1)} ${gb}` : `${num(mib)} ${mb}`;
  const load = (mib) => mib >= 1000 ? memory(mib) : `${num(mib / GO, 2)} ${gb}`; // 0.40 against 0.41: the unit of the other bars
  const seconds = (s) => s < 0.01 ? `&lt; ${num(0.01, 2)} s` : `${num(s, s < 10 ? 1 : 0)} s`;
  const spans = (n) => n >= 1e6 ? t(`${n / 1e6} million${n > 1e6 ? 's' : ''} de spans`, `${n / 1e6} million spans`) : `${num(n)} spans`;

  // One row per tool, the value always written beside the bar.
  const chart = (title, unit, groups, write, caption) => {
    const max = Math.max(...groups.flatMap(([, v]) => v));
    const row = (cls, name, v) => `<div class="br"><span>${name}</span><span class="tr"><i class="${cls}" style="width:${(v / max * 100).toFixed(2)}%"></i></span><b>${write(v)}</b></div>`;
    return `<figure class="vz"><figcaption><b>${title}</b><span>${unit}</span></figcaption>` +
      groups.map(([name, [ch, ps]]) => `<div class="grp">${name ? `<em>${name}</em>` : ''}${row('ch', 'ClickHouse', ch)}${row('ps', 'Perf Sentinel', ps)}</div>`).join('') + `<p class="cap">${caption}</p></figure>`;
  };
  const byVolume = (data, unit = 1) => Object.entries(data).map(([n, v]) => [spans(n * unit), v]);
  const part = (id, title, lead, charts) => `<h3 class="sub" id="${id}">${title}</h3><p>${lead}</p><div class="charts">${charts.join('')}</div>`;
  const fold = (title, body) => `<details class="more"><summary>${CHEVRON}${title}</summary><p>${body}</p></details>`;

  const dataset = { repeated: t('Motif répété', 'Repeated pattern'), varied: t('SQL varié', 'Varied SQL') };
  const throughput = `<table class="dt"><thead><tr><th scope="col">${t('Données', 'Dataset')}</th><th scope="col">${t('Machine', 'Machine')}</th><th scope="col">${t('Débit (évènements/s)', 'Throughput (events/s)')}</th><th scope="col"><span class="sr">${t('Valeur', 'Value')}</span></th><th scope="col">${t('Par évènement, p50 / p99', 'Per event, p50 / p99')}</th></tr></thead><tbody>` +
    THROUGHPUT.map(([d, m, k, [p50, p99]]) => `<tr><th scope="row">${dataset[d]}</th><td>${m}</td><td class="bar1"><div class="rng"><i style="width:${(k / 13.3).toFixed(1)}%"></i></div></td><td class="q">${k >= 1000 ? `${num(k / 1000, 2)} M/s` : `${k} k/s`}</td><td class="q mut" data-l="p50 / p99">${num(p50, 2)} / ${num(p99, 2)} µs</td></tr>`).join('') + '</tbody></table>';

  const docker = 'M4 Pro, Docker';
  const prod = t('En production', 'In production'), rest = t('Au repos', 'Idle');
  // [situation, detail, bar in MiB, top of the range, value, version, origin, more]
  const memoryRows = [
    [rest, t('Processus entier, sans données', 'Whole process, no data'), 23, 0, `23 ${mb}`, '0.56.0', docker],
    [rest, t('Vu par <code>docker stats</code>', 'As <code>docker stats</code> reports it'), 15, 0, `15 ${mb}`, '0.56.0', docker],
    [t('En essai', 'Under test'), t('De 1 à 50 millions de spans, réglages par défaut', '1 to 50 million spans, default settings'), 432, 0, t('0,42 Go au plus', '0.42 GB at most'), '0.56.0', docker],
    [prod, t('100 000 findings gardés, sur 7 jours', '100,000 findings kept, over 7 days'), 980, 1.8 * GO, t('980 Mo en médiane', '980 MB median'), '0.19.0', t('Kubernetes, publié en septembre 2026', 'Kubernetes, published in September 2026'), t('1,2 Go au 90<sup>e</sup> centile, 1,8 Go au plus haut', '1.2 GB at the 90th percentile, 1.8 GB at the highest')],
    [prod, t('20 fois les paires de findings par défaut, 3 jours de détections', '20 times the default finding pairs, 3 days of detections'), 1.26 * GO, 0, t('1,26 Go au plus haut', '1.26 GB at the highest'), '0.44.1', t('Publié en novembre 2026', 'Published in November 2026')],
  ];
  const width = (mib) => `${(mib / (1.8 * GO) * 100).toFixed(1)}%`;
  const memoryTable = `<table class="dt"><thead><tr><th scope="col">${t('Situation', 'Situation')}</th><th scope="col">${t('Mémoire', 'Memory')}</th><th scope="col"><span class="sr">${t('Valeur', 'Value')}</span></th><th scope="col">${t('Version et origine', 'Version and origin')}</th></tr></thead><tbody>` +
    memoryRows.map(([a, b, v, top, value, version, origin, more]) => `<tr><th scope="row">${a}<small>${b}</small></th><td class="bar1"><div class="rng">${top ? `<i class="max" style="width:${width(top)}"></i>` : ''}<i style="width:${width(v)}"></i></div></td><td><span class="q">${value}</span>${more ? `<small>${more}</small>` : ''}</td><td><span class="q">${version}</span><small>${origin}</small></td></tr>`).join('') + '</tbody></table>';

  const NOTE = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 8.5v5M12 17v.01"/><circle cx="12" cy="12" r="9"/></svg>';
  const clickhouse =
    `<div class="warn">${NOTE}<div><h3>${t('Les deux outils ne font pas le même travail', 'The two tools do not do the same work')}</h3><p>${t(
      'ClickHouse cherche ici 3 anti-patterns, avec des requêtes écrites pour cet essai. Perf Sentinel en cherche 12 et calcule le carbone. Tout a tourné dans Docker, sur un seul Mac M4 Pro, avec ClickHouse 26.11 et Perf Sentinel 0.56.0. Sauf mention contraire, chaque valeur est la médiane de 3 passages. Ce ne sont pas des chiffres de production.',
      'Here ClickHouse looks for 3 anti-patterns, with queries written for this test. Perf Sentinel looks for 12 and computes the carbon. Everything ran in Docker, on a single M4 Pro Mac, with ClickHouse 26.11 and Perf Sentinel 0.56.0. Unless stated otherwise, each value is the median of 3 runs. These are not production figures.')}</p></div></div>` +
    `<ul class="key"><li><i class="ch"></i>${t('ClickHouse 26.11, 3 anti-patterns', 'ClickHouse 26.11, 3 anti-patterns')}</li><li><i class="ps"></i>${t('Perf Sentinel 0.56.0, 12 anti-patterns et le carbone', 'Perf Sentinel 0.56.0, 12 anti-patterns and the carbon')}</li></ul>` +
    part('under-load', t('Pendant la charge', 'Under load'), t('Le daemon reçoit les spans au fil de l’eau. ClickHouse les écrit, puis les relit pour chercher.', 'The daemon receives the spans as they come. ClickHouse writes them, then reads them back to search.'), [
      chart(t('Mémoire au plus haut', 'Peak memory'), t('Pic des deux programmes entiers', 'Peak of both whole programs'), byVolume(PEAK, 1e6), load, t(
        'Le daemon garde au plus 10 000 traces à la fois, donc sa mémoire ne suit pas le volume. Chaque requête ClickHouse relit toutes les traces stockées. Chercher par tranches de temps en prendrait moins.',
        'The daemon keeps at most 10,000 traces at a time, so its memory does not follow the volume. Each ClickHouse query reads every stored trace. Searching by time slices would take less.')),
      chart(t('Temps processeur', 'CPU time'), t('Tout le travail, cœurs additionnés', 'All the work, cores added up'), byVolume(CPU, 1e6), seconds, t(
        'Les deux sont du même ordre, et ClickHouse en prend un peu moins. Pour lui : écrire les spans, les ranger, puis 3 recherches. Pour Perf Sentinel : tout le daemon, dont environ 1 % pour le carbone à 50 millions de spans.',
        'Both are of the same order, and ClickHouse takes a little less. For ClickHouse: writing the spans, merging them, then 3 searches. For Perf Sentinel: the whole daemon, about 1% of it for the carbon at 50 million spans.')),
    ]) +
    part('on-a-file', t('Sur un fichier, comme en CI', 'On a file, as in CI'), t('Le même fichier, sans serveur : <code>clickhouse local</code> d’un côté, <code>perf-sentinel analyze</code> de l’autre.', 'The same file, without a server: <code>clickhouse local</code> on one side, <code>perf-sentinel analyze</code> on the other.'), [
      chart(t('Temps d’analyse', 'Analysis time'), t('Du lancement à la réponse', 'From launch to answer'), byVolume(FILE_TIME), (v) => `${num(v, 2)} s`, t(
        'Perf Sentinel répond plus vite sur un petit fichier, ClickHouse sur un gros : deux fois plus vite à 1 million de spans.',
        'Perf Sentinel answers faster on a small file, ClickHouse on a large one: twice as fast at 1 million spans.')),
      chart(t('Mémoire au plus haut', 'Peak memory'), t('Pendant l’analyse', 'During the analysis'), byVolume(FILE_PEAK), memory, t(
        'Même bascule : Perf Sentinel charge tout le fichier en mémoire, ce qui lui coûte plus qu’à ClickHouse à 1 million de spans.',
        'Same turning point: Perf Sentinel loads the whole file in memory, which costs it more than ClickHouse at 1 million spans.')),
    ]) +
    part('idle', t('Au repos et à la lecture', 'Idle, and when read'), t('Ce que chacun consomme quand personne ne s’en sert, puis à chaque lecture des résultats.', 'What each one uses when nobody needs it, then each time its results are read.'), [
      chart(t('Mémoire au repos', 'Idle memory'), t('60 secondes après le démarrage, sans données', '60 seconds after start, no data'), [[t('Processus entier (VmRSS)', 'Whole process (VmRSS)'), IDLE_RSS], [t('Vu par docker stats', 'As docker stats reports it'), IDLE_DOCKER]], memory, t(
        'Deux lectures de la même situation. <code>docker stats</code> laisse de côté les fichiers chargés depuis le disque, dont le programme lui-même.',
        'Two readings of the same situation. <code>docker stats</code> leaves out the files loaded from disk, the program itself included.')),
      chart(t('Processeur au repos', 'Idle CPU'), t('Part d’un cœur occupée, relevée une seule fois pendant 10 minutes', 'Share of one core in use, read only once, over 10 minutes'), [['', IDLE_CPU]], (v) => v < 0.1 ? t('&lt; 0,1 %', '&lt; 0.1%') : t(`${num(v)} %`, `${num(v)}%`), t(
        'ClickHouse écrit en continu ses propres journaux et ses propres mesures. Le daemon attend.',
        'ClickHouse keeps writing its own logs and metrics. The daemon waits.')),
      chart(t('Relire les résultats', 'Reading the results'), t('Processeur à chaque lecture, avec 50 millions de spans', 'CPU for each read, with 50 million spans'), [['', READ_CPU]], seconds, t(
        'ClickHouse refait ses 3 recherches, soit 3,7 s d’attente sur 12 cœurs. Le daemon a déjà compté les problèmes à l’arrivée des traces. Une tâche planifiée qui enregistre les résultats de ClickHouse éviterait ce travail. Elle n’est pas mesurée ici.',
        'ClickHouse runs its 3 searches again, a 3.7 s wait on 12 cores. The daemon already counted the problems as the traces came in. A scheduled job that stores the ClickHouse results would avoid this work. It is not measured here.')),
    ]);

  const limits = [
    t('<strong>Données synthétiques</strong> et régulières, plus faciles à compresser que de vraies traces.', '<strong>Synthetic data</strong>, regular, and easier to compress than real traces.'),
    t('<strong>Table ClickHouse réduite</strong> aux colonnes utiles, ce qui l’avantage.', '<strong>A ClickHouse table reduced</strong> to the useful columns, which works in its favour.'),
    t('<strong>Collector non compté</strong> : ClickHouse a besoin d’un Collector OpenTelemetry en amont, absent de ces mesures.', '<strong>Collector not counted</strong>: ClickHouse needs an OpenTelemetry Collector upstream, absent from these measurements.'),
    t('<strong>Mémoire du client ClickHouse non comptée</strong>, alors que la lecture du JSON l’est pour Perf Sentinel.', '<strong>Memory of the ClickHouse client not counted</strong>, while reading the JSON is for Perf Sentinel.'),
    t('<strong>Hub non compté</strong> : cette page mesure le moteur seul.', '<strong>Hub not counted</strong>: this page measures the engine alone.'),
  ];

  return intro(t('Performances', 'Performance'), [
    t('Ce que coûte le moteur de Perf Sentinel : son débit, sa mémoire, et ce qu’il consomme face à une base de traces, ClickHouse.', 'What the Perf Sentinel engine costs: its throughput, its memory, and what it uses compared with a trace database, ClickHouse.'),
    t('Chaque chiffre porte sa version, et sa machine quand elle est connue. La mémoire suit la convention 1 Go = 1 024 Mo.', 'Every figure carries its version, and its machine when it is known. For memory, 1 GB is 1,024 MB.')]) +
    contents(lang, [['throughput', t('Débit du pipeline', 'Pipeline throughput')], ['memory', t('Mémoire du daemon', 'Daemon memory')],
      ['clickhouse', t('Face à ClickHouse', 'Compared with ClickHouse'), [['under-load', t('Pendant la charge', 'Under load')], ['on-a-file', t('Sur un fichier', 'On a file')], ['idle', t('Au repos et à la lecture', 'Idle, and when read')]]], ['limits', t('Limites', 'Limits')]]) +
    section('throughput', t('Débit du pipeline', 'Pipeline throughput'), [
      t('Le temps du pipeline d’analyse seul, sans la lecture du fichier ni le décodage du JSON. <strong>Mesuré en juin 2026 sur la version 0.8.5, sur un seul fil</strong>, avec 44 043 évènements synthétiques.', 'The time of the analysis pipeline alone, without reading the file or decoding the JSON. <strong>Measured in June 2026 on version 0.8.5, on one thread</strong>, with 44,043 synthetic events.'),
      t('Depuis la 0.56.0, l’analyse batch se répartit sur les cœurs disponibles. Ce gain n’est pas chiffré ici.', 'Since 0.56.0, batch analysis spreads over the available cores. That gain is not measured here.')],
    throughput + `<div class="folds">${fold(t('Ce que le chrono mesure', 'What the clock covers'), t(
      'Normalisation, corrélation, détection et score. La lecture, le décodage et l’ingestion ont lieu avant le départ du chrono. Les deux jeux dupliquent les données de la démo : l’un répète le même motif, l’autre tire du SQL au hasard. Ils isolent le coût du pipeline, sans refléter la diversité d’une production. La commande <code>perf-sentinel bench</code> refait cette mesure sur votre machine.',
      'Normalization, correlation, detection and scoring. Reading, decoding and ingestion happen before the clock starts. Both datasets duplicate the demo data: one repeats the same pattern, the other draws random SQL. They isolate the cost of the pipeline without reflecting the diversity of a production. The <code>perf-sentinel bench</code> command runs this measurement on your machine.'))}${fold(t('Machines et allocateurs', 'Machines and allocators'), t(
      'x86 : GCP c3-standard-8, 8 vCPU, binaire musl avec mimalloc. M4 Pro : Mac mini, 12 cœurs, 24 Go, binaire macOS avec l’allocateur du système. Sur le même M4 Pro, le binaire musl va environ 13 % plus vite.',
      'x86: GCP c3-standard-8, 8 vCPUs, musl binary with mimalloc. M4 Pro: Mac mini, 12 cores, 24 GB, macOS binary with the system allocator. On the same M4 Pro, the musl binary runs about 13% faster.'))}</div>`) +
    section('memory', t('Mémoire du daemon', 'Daemon memory'), [t('Au repos, le daemon tient dans quelques dizaines de Mo. En production, ce sont les findings gardés qui fixent sa mémoire, bien plus que le débit reçu : comptez 3 à 6 Ko pour chacun.', 'Idle, the daemon fits in a few tens of MB. In production, the findings it keeps set its memory, far more than the traffic it receives: allow 3 to 6 KB for each.')],
      memoryTable + `<p class="cap">${t('Pour les deux productions, la date de mesure n’a pas été notée : le mois indiqué est celui de la publication.', 'For the two productions, the date of the measurement was not recorded: the month given is that of publication.')}</p><h3 class="sub">${t('Dimensionner un pod', 'Sizing a pod')}</h3><p>${t('Partez de <code>max_retained_findings</code> : quelques centaines de Mo avec la valeur par défaut (10 000), 1 à 2 Go avec 100 000. Au-delà des valeurs par défaut, <code>max_tracked_pairs</code> et l’historique des détections comptent aussi.', 'Start from <code>max_retained_findings</code>: a few hundred MB with the default (10,000), 1 to 2 GB with 100,000. Past the defaults, <code>max_tracked_pairs</code> and the detection history count too.')}</p>`) +
    section('clickhouse', t('Face à ClickHouse', 'Compared with ClickHouse'), [t('ClickHouse est une base de données où l’on peut stocker des traces, puis y chercher des N+1 en SQL. Les deux outils ont reçu les mêmes traces synthétiques et <strong>ont trouvé exactement les mêmes problèmes</strong> parmi ceux que les deux cherchaient.', 'ClickHouse is a database that can store traces, which SQL then searches for N+1 calls. Both tools received the same synthetic traces and <strong>found exactly the same problems</strong> among those both looked for.')], clickhouse) +
    section('limits', t('Limites', 'Limits'), [t('Ce que ces chiffres ne disent pas.', 'What these figures do not say.')], `<ul class="pts">${limits.map((l) => `<li>${l}</li>`).join('')}</ul>`);
}

const COPY = {
  en: { title: 'Performance', desc: 'Throughput and memory of the Perf Sentinel engine, and its CPU and memory compared with ClickHouse on the same traces.' },
  fr: { title: 'Performances', desc: 'Débit et mémoire du moteur de Perf Sentinel, et sa consommation face à ClickHouse sur les mêmes traces.' },
};
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) writePages('performance', COPY, performanceMain, process.argv[2]);
