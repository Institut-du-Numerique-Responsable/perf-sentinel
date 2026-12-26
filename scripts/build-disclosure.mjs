// Generates disclosure.html and fr/disclosure.html, the sample disclosure explained step by step:
//   node scripts/build-disclosure.mjs [outDir]
//   node scripts/build-disclosure.mjs --refresh   after a new sample report: thumbnails of the PDF,
//     and the code the engine recomputes on an altered copy (needs perf-sentinel, pdftoppm, cwebp)
// Every figure is read from exemple/disclosure/report.json. The sheets follow the pages of the PDF,
// translated in French, so a change of layout in the engine's pdf/pages.rs is to be followed here.
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { PROFILES, profileCopy, steps } from './disclosure-content.mjs';
import { link, nbsp } from './evaluation-kit.mjs';
import { page } from './site-chrome.mjs';

const SITE = join(dirname(fileURLToPath(import.meta.url)), '..');
const SAMPLE = join(SITE, 'exemple/disclosure');
const FIXTURE = join(SITE, 'scripts/fixtures/disclosure-sample.json');
const ORIGIN = 'https://perf-sentinel.dev';
const readJson = (path) => JSON.parse(readFileSync(path, 'utf8'));
export const report = () => readJson(join(SAMPLE, 'report.json'));

/** Refuses a report the explanations would be wrong about, rather than printing blanks. */
export function checkReport(r) {
  const a = r.aggregate, b = a.carbon_breakdown ?? {};
  const missing = [
    [a.database_waste?.in_totals_windows > 0 && b.database_kgco2eq > 0, 'a database host in the totals'],
    [a.messaging_waste?.in_totals_windows > 0 && b.messaging_kgco2eq > 0, 'a broker host in the totals'],
    [a.database_waste?.models?.join() === 'cloud_specpower', 'a database modeled by cloud_specpower'],
    [a.messaging_waste?.models?.join() === 'broker_specpower', 'a broker declared as broker_specpower'],
    [a.total_carbon_kgco2eq_low && a.total_carbon_kgco2eq_high, 'carbon bounds'],
    [r.applications.map((x) => x.service_name).join() === 'checkout,catalog,billing', 'the applications checkout, catalog and billing'],
    [r.scope_manifest.applications_excluded?.length === 1, 'one excluded application'],
    [r.notes.disclaimers.length === 11, 'eleven disclaimers'],
    [r.methodology.standard_crosswalk?.standard.includes('2026/1563'), 'the 2026 revision of ESRS E1'],
  ].filter(([ok]) => !ok).map(([, what]) => what);
  if (missing.length) throw new Error(`exemple/disclosure/report.json lacks ${missing.join(', ')}: the page explains them`);
}

/** The figures the page prints, written the way each language writes them. */
export function figures(r, lang) {
  const a = r.aggregate, b = a.carbon_breakdown, db = a.database_waste, mq = a.messaging_waste, W = a.canonical_waste, O = a.operational_waste;
  const n = (v, d = 2) => (lang === 'fr' ? v.toFixed(d).replace('.', ',') : v.toFixed(d));
  const int = (v) => String(v).replace(/\B(?=(\d{3})+$)/g, lang === 'fr' ? '\u202f' : ',');
  const trim = (v, d) => n(v, d).replace(/[.,]?0+$/, '');
  const total = a.total_energy_kwh, app = r.applications.reduce((s, x) => s + x.energy_kwh, 0), days = r.period.days_covered;
  const watts = (kwh) => n(kwh / days / 24 * 1000);
  return {
    n, int, org: r.organisation.name, windows: a.runtime_windows_count + a.fallback_windows_count, runtimeWindows: a.runtime_windows_count, fallbackWindows: a.fallback_windows_count,
    kwh: n(total), kg: n(a.total_carbon_kgco2eq), lo: n(a.total_carbon_kgco2eq_low), hi: n(a.total_carbon_kgco2eq_high),
    // Quoted figures round outward, as the engine's cards do.
    kgAbout: n(a.total_carbon_kgco2eq, 1), loAbout: n(Math.floor(a.total_carbon_kgco2eq_low * 10) / 10, 1), hiAbout: n(Math.ceil(a.total_carbon_kgco2eq_high * 10) / 10, 1),
    avoidKg: n(W.carbon_kgco2eq), operationalKg: n(O.carbon_kgco2eq), canonicalKwh: n(W.energy_kwh), operationalKwh: n(O.energy_kwh), canonicalAt: W.n_plus_one_threshold, operationalAt: O.n_plus_one_threshold,
    wastePct: Math.round(W.waste_ratio * 100), operationalPct: Math.round(O.waste_ratio * 100),
    appKwh: n(app), dbKwh: n(db.in_totals_energy_kwh), mqKwh: n(mq.in_totals_energy_kwh), dbPct: Math.round(db.in_totals_energy_kwh / total * 100), dbWatts: watts(db.in_totals_energy_kwh), mqWatts: watts(mq.in_totals_energy_kwh), dbWindows: db.in_totals_windows,
    dbWasteKwh: n(db.canonical_waste_kwh, 3), mqWasteKwh: n(mq.canonical_waste_kwh, 3), dbWastePct: Math.round(db.canonical_waste_kwh / db.energy_kwh * 100),
    opKg: n(b.operational_kgco2eq), opKg3: n(b.operational_kgco2eq, 3), embKg: n(b.embodied_kgco2eq), embKg3: n(b.embodied_kgco2eq, 3), dbKg: n(b.database_kgco2eq), mqKg: n(b.messaging_kgco2eq),
    electricKg: n(b.operational_kgco2eq + b.database_kgco2eq + b.messaging_kgco2eq), gPerKwh: n(b.operational_kgco2eq / app * 1000, 1), mgPerRequest: trim(r.methodology.calibration_inputs.embodied_gco2_per_request * 1000, 4),
    proxyFactor: r.methodology.uncertainty_factors.find((x) => x.term === 'energy_io_proxy').high_factor,
    requests: int(a.total_requests), declaredRequests: int(r.scope_manifest.total_requests_in_period), requestPct: trim(r.scope_manifest.coverage_percentage, 1),
    coverage: n(a.period_coverage), coveragePct: Math.round(a.period_coverage * 100), days: a.temporal_coverage.observed_days, daysTotal: a.temporal_coverage.days_in_period, daysPct: trim(a.temporal_coverage.temporal_coverage * 100, 1), gap: a.temporal_coverage.largest_gap_days,
    score: n(a.aggregate_efficiency_score, 1), defects: a.anti_patterns_detected_count,
    ratios: Object.entries(a.per_service_measured_ratio).map(([k, v]) => `${k} ${v}`).join(', '),
  };
}

const groups = (hash) => hash.replace('sha256:', '').match(/.{4}/g);
const short = (hash) => { const g = groups(hash); return `${g[0]} ${g[1]} … ${g.at(-2)} ${g.at(-1)}`; };

/** [title, thumbnail page, html] of each sheet, in the order of the PDF. */
export function sheets(lang, r, f, pages) {
  const t = (fr, en) => (lang === 'fr' ? fr : en);
  const a = r.aggregate, m = r.methodology;
  const z = (id, html, cls = '') => `<div class="z ${cls}" data-zone="${id}">${html}</div>`;
  const pct = (v) => (lang === 'fr' ? `${v} %` : `${v}%`);
  const scale = (v) => Math.min(100, Math.max(0, Math.log(v / (a.total_carbon_kgco2eq_low / 1.7)) / Math.log((a.total_carbon_kgco2eq_high * 1.7) / (a.total_carbon_kgco2eq_low / 1.7)) * 100)).toFixed(1);
  const eye = (text) => `<p class="eye"><span>${text}</span></p>`;
  const kv = (rows) => `<dl class="kv">${rows.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join('')}</dl>`;
  const row = (name, requests, kwh, kg, score, defects) => {
    const share = kwh / a.total_energy_kwh * 100;
    return `<tr><th scope="row">${name}</th><td class="nm">${requests}</td><td class="sh"><span aria-hidden="true"><i style="width:${share.toFixed(1)}%"></i></span>${pct(f.n(share, 1))}</td><td>${f.n(kwh)}</td><td>${f.n(kg)}</td><td class="nm">${score}</td><td class="nm">${defects}</td></tr>`;
  };
  const body = (id, rows) => `<tbody class="z" data-zone="${id}">${rows}</tbody>`;
  const fig = (label, value, unit, note) => `<div><span>${label}</span><b>${value}<i>${unit}</i></b><small>${note}</small></div>`;
  const energy = t('Énergie, usage', 'Energy, operational'), carbon = t('Carbone, réseau local', 'Carbon, location-based');
  const signed = r.report_metadata.integrity_level.startsWith('signed');
  const excluded = r.scope_manifest.applications_excluded[0].service_name;
  const patterns = m.enabled_patterns, core = m.core_patterns_required;
  return [
    [t('Couverture', 'Cover'), 1, `<div class="cov">${z('who', `<div class="top"><img src="/assets/logo-h-light.svg" alt="Perf Sentinel" height="38"><div class="org"><b>${f.org}</b><span>SIREN ${r.organisation.identifiers.siren} · ${t('TVA', 'VAT')} ${r.organisation.identifiers.vat} · ${r.organisation.country} · NACE ${r.organisation.sector} · ${r.organisation.identifiers.domain}</span></div></div><p class="kind">${t('Divulgation énergie et carbone · officielle · publique', 'Energy and carbon disclosure · official · public')}</p><p class="ttl">${t('Ce que nos logiciels ont consommé, janvier à mars 2026', 'What our software consumed, January to March 2026')}</p><p class="sub">${t(`Trimestre civil, du 1er janvier au 31 mars 2026, ${f.daysTotal} jours. Calculé par Perf Sentinel ${m.perf_sentinel_version}.`, `Calendar quarter, 1 January to 31 March 2026, ${f.daysTotal} days. Computed by Perf Sentinel ${m.perf_sentinel_version}.`)}</p>`)}
${z('figs', `<div class="figs">${fig(energy, f.kwh, 'kWh', t(`${f.requests} requêtes mesurées, ${f.requestPct} % de celles déclarées`, `${f.requests} requests measured, ${f.requestPct}% of those declared`))}${fig(carbon, f.kg, 'kgCO₂eq', t(`estimation directionnelle, bornes calculées ${f.lo} à ${f.hi}`, `a directional estimate, derived bounds ${f.lo} to ${f.hi}`))}${fig(t('Évitable par des corrections connues', 'Avoidable with known fixes'), f.avoidKg, 'kgCO₂eq', t(`${f.wastePct} % des échanges mesurés, au seuil canonique fixe`, `${f.wastePct}% of measured I/O, at the fixed canonical threshold`))}</div>`)}<hr>
${z('sign', `<p class="tag">${signed ? t('Déclaré : signé', 'Declared: signed') : t('Déclaré : empreinte seule, non signé', 'Declared: hash only, not signed')}</p><p class="pt nar">${t(`Ce document contient le rapport lisible par une machine dont il est tiré, en pièce jointe${signed ? `, avec la signature que la chaîne de ${f.org} a posée dessus dans un journal public` : ''}. Le code imprimé ne prouve rien à lui seul. La page 5 montre comment vérifier, en cinq minutes.`, `This document carries the machine-readable report it was rendered from, as an attachment${signed ? `, with the signature ${f.org}’s pipeline placed on it in a public log` : ''}. The printed code alone proves nothing. Page 5 shows how to check, in five minutes.`)}</p><p class="lab">${t('code du document', 'document code')}</p><p class="mono nar">sha256: ${groups(r.integrity.content_hash).join(' ')}</p><p class="mono">${t('rapport', 'report')} ${r.report_metadata.report_uuid}</p>`)}</div>`],

    [t('En bref', 'At a glance'), 2, `${eye(t('En bref', 'At a glance'))}<p class="h">${t('Trois chiffres, et leur degré de certitude', 'Three numbers, and how sure we are of them')}</p>
${z('perim', `<p class="ld">${t(`L’énergie n’est pas mesurée mais modélisée à partir de tables de puissance des serveurs (SPECpower) et du nombre d’appels à la base, d’appels HTTP et de messages. Les totaux comprennent les serveurs de base de données (${f.dbKwh} kWh) et de broker (${f.mqKwh} kWh). Le carbone applique à cette énergie l’intensité carbone du réseau électrique. L’évitable est ce que des appels répétés ont gaspillé.`, `Energy is not measured but modeled from server power tables (SPECpower) and counts of database, HTTP and message calls. The totals include the database hosts (${f.dbKwh} kWh) and broker hosts (${f.mqKwh} kWh). Carbon applies the grid’s carbon intensity to that energy. Avoidable is what repeated calls wasted.`)}</p>`)}
<div class="figs">${fig(energy, f.kwh, 'kWh', t(`sur ${f.daysTotal} jours, ${f.requests} requêtes`, `over ${f.daysTotal} days, ${f.requests} requests`))}${fig(carbon, f.kg, 'kgCO₂eq', t('estimation directionnelle, voir la marge ci-dessous', 'a directional estimate, see the band below'))}${fig(t('Score d’efficacité', 'Efficiency score'), f.score, '/ 100', t('plus haut, c’est mieux, calculé par le moteur', 'higher is better, computed by the engine'))}</div>
${z('band', `<p class="hh">${t('Le carbone et son incertitude', 'The carbon figure and its uncertainty')}</p><p class="pt">${t('La bande va de la borne basse à la borne haute, calculées terme par terme puis additionnées. Sa largeur vient surtout de l’estimation par les échanges quand l’énergie n’est pas mesurée.', 'The band runs from the low to the high bound, derived term by term and summed. Its width comes mostly from the I/O proxy when energy is not measured.')}</p><div class="band" role="img" aria-label="${t(`De ${f.lo} à ${f.hi} kg, valeur centrale ${f.kg} kg`, `From ${f.lo} to ${f.hi} kg, central value ${f.kg} kg`)}"><i style="left:${scale(a.total_carbon_kgco2eq_low)}%;right:${(100 - scale(a.total_carbon_kgco2eq_high)).toFixed(1)}%"></i><u style="left:${scale(a.total_carbon_kgco2eq)}%"></u><em style="left:${scale(a.total_carbon_kgco2eq_low)}%">${f.lo}</em><em class="c" style="left:${scale(a.total_carbon_kgco2eq)}%">${f.kg} kgCO₂eq</em><em style="left:${scale(a.total_carbon_kgco2eq_high)}%">${f.hi}</em></div>`)}
${z('terms', `<p class="pt">${t(`Dont usage ${f.opKg} kg, fabrication ${f.embKg} kg, serveurs de base de données ${f.dbKg} kg, serveurs de broker ${f.mqKg} kg.`, `Made of operational ${f.opKg} kg, embodied ${f.embKg} kg, database hosts ${f.dbKg} kg, broker hosts ${f.mqKg} kg.`)}</p>`, 'tight')}
${z('avoid', `<p class="hh">${t('Le gaspillage évitable, deux lectures des mêmes données', 'Avoidable waste, two readings of the same data')}</p><dl class="bars"><dt>${t(`Canonique, N+1 dès ${f.canonicalAt}`, `Canonical, N+1 from ${f.canonicalAt}`)}</dt><dd><i style="width:${f.wastePct}%"></i></dd><dd class="v">${f.avoidKg} kg · ${f.canonicalKwh} kWh · ${pct(f.wastePct)}</dd><dt>${t(`Opérationnel, N+1 dès ${f.operationalAt}`, `Operational, N+1 from ${f.operationalAt}`)}</dt><dd><i class="b" style="width:${f.operationalPct}%"></i></dd><dd class="v">${f.operationalKg} kg · ${f.operationalKwh} kWh · ${pct(f.operationalPct)}</dd></dl><p class="pt">${t('Le seuil canonique est figé dans l’outil de mesure. Le seuil opérationnel est celui de l’entreprise. Les deux sont publiés pour comparaison.', 'The canonical threshold is fixed in the measuring binary. The operational one is the operator’s own. Both are published for comparison.')}</p>`)}
${z('cover', `<p class="hh">${t('La part du trimestre que couvrent les données', 'How much of the quarter the data covers')}</p><div class="gauge"><i style="width:${f.coveragePct}%"></i><u style="left:75%"></u></div><p class="need">${t('un rapport officiel demande 75 %', 'an official report needs 75%')}</p><div class="two"><div><b>${t(`Couverture d’attribution ${f.coveragePct} %`, `Runtime coverage ${f.coveragePct}%`)}</b><p>${t(`${f.runtimeWindows} fenêtres sur ${f.windows} portent une énergie attribuée par service. Les ${f.fallbackWindows} autres suivent la part des échanges.`, `${f.runtimeWindows} of ${f.windows} scoring windows carried per-service energy attribution. The other ${f.fallbackWindows} fell back to a share of I/O operations.`)}</p></div><div><b>${t(`Couverture des jours ${f.daysPct} %`, `Temporal coverage ${f.daysPct}%`)}</b><p>${t(`${f.days} jours sur ${f.daysTotal} ont porté du trafic mesuré, le plus long trou a duré ${f.gap} jours. C’est un plancher d’activité.`, `${f.days} of ${f.daysTotal} days carried measured traffic, the largest gap was ${f.gap} days. It is a floor on activity.`)}</p></div></div>`)}
${z('esrs', `<p class="hh">${t('Où vont ces chiffres dans le reporting climatique européen', 'Where these numbers go in European climate reporting')}</p><p class="pt">${t('ESRS E1 (règlement délégué (UE) 2023/2772, révisé par le (UE) 2026/1563), une aide à la correspondance et non une certification. L’énergie totale alimente E1-7 (E1-5 avant la révision de 2026). Le carbone d’usage, de base et de broker alimente E1-8 (ancien E1-6), Scope 2 fondé sur la localisation. La fabrication alimente E1-8 (ancien E1-6), Scope 3, catégories 1 et 2. L’ESRS demande aussi un chiffre fondé sur le marché, que la méthode SCI exclut. Le périmètre est l’informatique seule.', 'ESRS E1 (Delegated Regulation (EU) 2023/2772, revised by (EU) 2026/1563), a mapping aid and not a certification. Total energy feeds E1-7 (E1-5 before the 2026 revision). The operational, database and broker carbon feeds E1-8 (formerly E1-6), location-based Scope 2. Embodied carbon feeds E1-8 (formerly E1-6), Scope 3, categories 1 and 2. ESRS also requires a market-based figure, which SCI excludes. The scope is IT compute only.')}</p>`)}`],

    [t('Applications', 'Applications'), 3, `${eye('Applications')}<p class="h">${t('Quels services ont consommé quoi', 'Which services consumed what')}</p><p class="ld">${t(`Trois des quatre applications déclarées par ${f.org} ont été mesurées. Le carbone par service ne compte que l’usage. Le nombre de défauts est publié, leur détail ne l’est pas, par choix de granularité.`, `Three of the four applications ${f.org} declared were measured. Per-service carbon is operational only. The count of anti-patterns is published, their detail is not, by choice of granularity.`)}</p>
<table class="ap"><thead><tr><th scope="col">Application</th><th scope="col" class="nm">${t('Requêtes', 'Requests')}</th><th scope="col">${t('Part de l’énergie', 'Share of energy')}</th><th scope="col">kWh</th><th scope="col">kgCO₂eq</th><th scope="col" class="nm">${t('Efficacité', 'Efficiency')}</th><th scope="col" class="nm">${t('Défauts', 'Defects')}</th></tr></thead>
${body('apps', r.applications.map((x) => row(x.service_name[0].toUpperCase() + x.service_name.slice(1), f.int(x.total_requests), x.energy_kwh, x.carbon_kgco2eq, f.n(x.efficiency_score, 1), x.anti_patterns_detected_count)).join(''))}
${body('legacy', `<tr><th scope="row" class="mut">${excluded}</th><td colspan="6" class="ex">${t('Exclue par l’entreprise : instrumentation OTel prévue au T2. Déclarée, non mesurée.', 'Excluded by the operator: OTel instrumentation pending, scheduled Q2. Declared, not measured.')}</td></tr>`)}
${body('db', row(t('Serveurs de base', 'Database hosts'), '-', a.database_waste.in_totals_energy_kwh, a.carbon_breakdown.database_kgco2eq, '-', '-'))}
${body('mq', row(t('Serveurs de broker', 'Broker hosts'), '-', a.messaging_waste.in_totals_energy_kwh, a.carbon_breakdown.messaging_kgco2eq, '-', '-'))}
<tbody><tr class="tot"><th scope="row">Total</th><td class="nm">${f.requests}</td><td></td><td>${f.kwh}</td><td>${f.electricKg}</td><td class="nm">${f.score}</td><td class="nm">${f.defects}</td></tr></tbody></table>
${z('scope', `<p class="hh">${t('Le périmètre, déclaré puis mesuré', 'Scope, as declared and as measured')}</p>${kv([[t('Déclaré par l’entreprise', 'Declared by the operator'), t(`${r.scope_manifest.total_applications_declared} applications · 1 environnement (prod) · ${f.declaredRequests} requêtes`, `${r.scope_manifest.total_applications_declared} applications · 1 environment (prod) · ${f.declaredRequests} requests`)], [t('Calculé par le moteur', 'Derived by the engine'), t(`${r.scope_manifest.applications_measured} applications mesurées · ${f.requests} requêtes · couverture ${f.requestPct} %`, `${r.scope_manifest.applications_measured} applications measured · ${f.requests} requests · ${f.requestPct}% coverage`)], [t('Région', 'Region'), t(`${m.calibration_inputs.cloud_regions.join(', ')} · intensité carbone d’Electricity Maps`, `${m.calibration_inputs.cloud_regions.join(', ')} · carbon intensity from Electricity Maps`)]])}`)}
<div class="note or"><b>${t('Lire le score d’efficacité', 'Reading the efficiency score')}</b><p>${t('Le score récompense les services dont les échanges sont utiles plutôt que répétés. Un score plus bas ne veut pas dire une empreinte plus grande.', 'The score rewards services whose I/O is useful work rather than repetition. A lower score does not mean a larger footprint.')}</p></div>`],

    [t('Méthode', 'Method'), 4, `${eye(t('Méthode et limites', 'Methodology and limits'))}<p class="h">${t('Comment les chiffres sont produits, et ce qu’ils ne sont pas', 'How the figures were produced, and what they are not')}</p>
${z('method', kv([[t('Spécification', 'Specification'), t(`méthode de ${m.sci_specification}, non vérifiée de façon indépendante`, `method of ${m.sci_specification}, not independently verified`)], [t('Outil de mesure', 'Measuring binary'), `perf-sentinel ${m.perf_sentinel_version} · ${t('table', 'table')} SPECpower ${m.calibration_inputs.specpower_table_version} · ${t('modèles d’énergie', 'energy models')} ${m.calibration_inputs.energy_source_models.join(', ')} · sha256 ${short(r.integrity.binary_hash)}`], [t('Détecteurs actifs', 'Detectors enabled'), `${core.join(', ')} (${t('socle requis', 'core, required')}) · ${patterns.filter((x) => !core.includes(x)).join(', ')}`], [t('Détecteurs inactifs', 'Detectors disabled'), t('aucun', 'none')], ['Archive', t(`${f.windows} fenêtres vérifiées, chaînées par empreinte · ${r.integrity.trace_integrity_chain.breaks} rupture`, `${f.windows} scoring windows verified, hash-chained · ${r.integrity.trace_integrity_chain.breaks} breaks`)]]))}
${z('limits', `<p class="hh">${t('Les réserves du rapport, abrégées', 'The report’s disclaimers, shortened')}</p><ol class="dis">${t([
    'Estimation directionnelle, pas de niveau réglementaire.', 'Les bornes suivent la convention log-normale du GHG Protocol dans chaque terme, puis s’additionnent. L’estimation par les échanges domine quand l’énergie n’est pas mesurée.', 'Le potentiel d’optimisation exclut la fabrication. C’est une part de l’énergie de la période, pas une prévision de ce qu’une correction fait gagner.', 'Le carbone par service ne compte que l’usage. La fabrication est dans le total seulement.', 'L’attribution par service vient de la mesure quand elle existe, sinon de la part des échanges.', 'Ne convient pas au reporting CSRD ni au Scope 3 du GHG Protocol.', 'Méthode : ISO/IEC 21031:2024 (SCI).', 'La correspondance ESRS E1 est une aide. Elle ne remplace pas un rapport CSRD, qui doit être vérifié par un tiers.', `Couverture des jours : ${f.days} sur ${f.daysTotal}. Un jour calme fait baisser ce chiffre.`, `L’énergie des serveurs de base est dans les totaux, sur les ${f.dbWindows} fenêtres qui la portent (modèle cloud_specpower, hôtes dédiés), et dans aucune application.`, `L’énergie des serveurs de broker est dans les totaux, sur les ${a.messaging_waste.in_totals_windows} fenêtres qui la portent (modèle broker_specpower, hôtes dédiés), et dans aucune application.`,
  ], [
    'Directional estimate, not regulatory-grade.', 'Bounds follow the GHG Protocol lognormal convention inside each term, then are summed. The I/O proxy dominates when energy is not measured.', 'Optimization potential excludes embodied emissions. It is a share of the period’s energy, not a forecast of what a fix saves.', 'Per-service carbon is operational only. Embodied carbon is in the total alone.', 'Attribution per service comes from the measurement when there is one, else from the share of I/O.', 'Not suitable for CSRD or GHG Protocol Scope 3 reporting.', 'Methodology: ISO/IEC 21031:2024 (SCI).', 'The ESRS E1 crosswalk is a mapping aid, not a substitute for a CSRD report, which requires third-party assurance.', `Temporal coverage: ${f.days} of ${f.daysTotal} days. A quiet day lowers this figure.`, `Database host energy is inside the totals in all ${f.dbWindows} windows that carried it (model cloud_specpower, dedicated hosts), and in no application.`, `Broker host energy is inside the totals in all ${a.messaging_waste.in_totals_windows} windows that carried it (model broker_specpower, dedicated hosts), and in no application.`,
  ]).map((x) => `<li>${x}</li>`).join('')}</ol>`)}
<div><p class="hh">${t('Ce qu’est ce document', 'What this document is')}</p><p class="pt">${t(`Un rapport de transparence publique, produit par un outil open source et publié par ${f.org} sous sa responsabilité. Ce n’est ni un inventaire audité, ni une déclaration CSRD. Ni terminaux des utilisateurs, ni bâtiments.`, `A public transparency report produced by an open-source tool, published by ${f.org} on its own responsibility. It is not an audited inventory and does not make a CSRD submission. No end-user devices, no buildings.`)}</p></div>`],

    [t('Vérification', 'Verify'), 5, `${eye(t('Vérifier ce document', 'Verify this document'))}<p class="h">${t('Cinq minutes pour savoir s’il a été modifié', 'Five minutes to know it was not altered')}</p><p class="ld">${t('La vérification porte sur le rapport joint à ce PDF, pas sur sa mise en page.', 'The check is on the report attached inside this PDF, not on its layout.')}</p>
${z('claims', `<table class="chk"><thead><tr><th scope="col">${t('Affirmation', 'Claim')}</th><th scope="col">${t('Vérifiée par', 'Checked by')}</th></tr></thead><tbody>${t([['Les chiffres correspondent au code du document', 'perf-sentinel au moment du rendu, et vous'], ['L’attestation signée nomme ce même code', 'perf-sentinel au moment du rendu, et vous'], [`La chaîne de ${f.org} l’a signée, dans le journal public Sigstore`, 'vous, avec la commande'], ['L’outil de mesure est une version officielle', 'vous, avec la commande'], ['Un auditeur a revu les chiffres', 'personne, ce rapport n’est pas audité']], [['The figures match the document code', 'perf-sentinel when the PDF was rendered, and you'], ['The signed attestation names that same code', 'perf-sentinel when the PDF was rendered, and you'], [`${f.org}’s pipeline signed it, in the public Sigstore log`, 'you, with the command below'], ['The measuring binary is an official release', 'you, with the command below'], ['An auditor reviewed the figures', 'nobody, this report is not audited']]).map(([x, y]) => `<tr><th scope="row">${x}</th><td>${y}</td></tr>`).join('')}</tbody></table>`)}
<div><p class="hh">${t('Joints à ce PDF', 'Attached to this PDF')}</p>${kv([['report.json', t('le rapport source', 'the source report')], ['attestation.intoto.jsonl', t('nomme le code du document', 'names the document code')], ['bundle.sig', t('la signature Sigstore', 'the Sigstore signature')]])}</div>
${z('check', `<p class="hh">${t('Si vous ne lancez pas de commande', 'If you do not run commands')}</p><ol class="stp">${t([`Demandez à ${f.org} la page où elle publie ses rapports. Elle doit donner le code de chacun.`, 'Comparez ce code avec celui de la page 1, groupe par groupe. Un code différent veut dire un autre rapport.', 'Pour une preuve, confiez ce PDF à quelqu’un qui a un terminal.'], [`Ask ${f.org} for the page where it publishes its reports. It should list the code of each one.`, 'Compare that code with the one on page 1, every group. A different code means a different report.', 'For proof, hand this PDF to anyone with a terminal.']).map((x) => `<li>${x}</li>`).join('')}</ol><p class="hh">${t('Sinon', 'If you do')}</p><p class="cmdb">perf-sentinel verify-hash --report report.pdf \\<br>&nbsp;&nbsp;--verify-binary &lt;${t('binaire perf-sentinel', 'perf-sentinel binary')}&gt; \\<br>&nbsp;&nbsp;--expected-issuer &lt;${t(`émetteur annoncé par ${f.org}`, `issuer ${f.org} announced`)}&gt; \\<br>&nbsp;&nbsp;--expected-identity &lt;${t(`identité annoncée par ${f.org}`, `identity ${f.org} announced`)}&gt;</p>`)}
<div class="note gr"><b>${t('À quoi ressemble une copie falsifiée', 'What a tampered copy looks like')}</b><p>${t('Un chiffre changé dans le rapport joint change le code du document. Un éditeur de PDF peut changer les chiffres imprimés sans toucher au code : comparez-les avec le rapport joint.', 'A changed figure in the attached report changes the document code. A PDF editor can change the printed figures without changing it, so compare them with the attached report.')}</p></div>`],

    [t('Annexe', 'Annex'), 6, `${eye(t('Annexe', 'Annex'))}<p class="h">${t('Chaque champ du rapport, tel qu’il le porte', 'Every field of the report, as it carries it')}</p><p class="ld">${t('Les noms de champs restent en anglais. « not reported » signifie que le rapport ne porte pas le champ, ou le porte vide.', '“not reported” means the report does not carry the field, or carries it empty.')}</p>
${z('annex', ['database_waste', 'messaging_waste'].map((k) => `<p class="hh">aggregate.${k}</p><dl class="fx" lang="en">${['energy_kwh', 'measured_energy_kwh', 'modeled_energy_kwh', 'declared_energy_kwh', 'in_totals_energy_kwh', 'models', 'placements', 'windows_with_figure', 'in_totals_windows', 'operational_waste_kwh', 'canonical_waste_kwh', 'canonical_waste_kgco2eq'].map((x) => `<dt>${k}.${x}</dt><dd>${a[k][x] === undefined ? '<s>not reported</s>' : [].concat(a[k][x]).join(', ')}</dd>`).join('')}</dl>`).join(''))}<p class="pt">${t(`Extrait : deux blocs, sur les pages 6 à ${pages} du PDF.`, `Excerpt: two blocks, from pages 6 to ${pages} of the PDF.`)}</p>`],
  ];
}

export function disclosureMain(lang, r = report(), sample = readJson(FIXTURE)) {
  checkReport(r);
  if (sample.content_hash !== r.integrity.content_hash) throw new Error('the sample report changed: run node scripts/build-disclosure.mjs --refresh');
  const t = (fr, en) => (lang === 'fr' ? fr : en);
  const f = figures(r, lang), profiles = profileCopy(t), list = steps(t, f), pagesOf = sheets(lang, r, f, sample.pages);
  const where = (id) => pagesOf.findIndex(([, , html]) => html.includes(`data-zone="${id}"`));
  for (const s of list) if (where(s.id) < 0) throw new Error(`step ${s.id} has no zone on a sheet`);
  const foot = (i) => `<p class="ft"><span>${f.org} · ${t('2026 T1', '2026 Q1')} · ${r.schema_version}</span><span>sha256:${groups(r.integrity.content_hash)[0]}…${groups(r.integrity.content_hash).at(-1)} · page ${i + 1} ${t('sur', 'of')} ${sample.pages}</span></p>`;
  const arrow = '<span data-arrow="ext" aria-hidden="true"> ↗</span>';
  const parts = [['app', 'Applications'], ['old', r.scope_manifest.applications_excluded[0].service_name], ['db', t('Base de données', 'Database')], ['mq', 'Broker']];
  const wrong = lang === 'fr' ? String(sample.altered_kg.toFixed(2)).replace('.', ',') : sample.altered_kg.toFixed(2);
  return `<section class="intro"><h1 id="top-title">${t('Lire un rapport énergie et carbone', 'Reading an energy and carbon report')}</h1><p>${t('Le rapport d’une entreprise fictive, page par page, expliqué pour votre métier.', 'The report of a fictional company, page by page, explained for your job.')} <a href="/exemple/disclosure/report.pdf" target="_blank" rel="noopener">${t('Ouvrir le PDF signé, en anglais', 'Open the signed PDF')}${arrow}</a></p></section>
<div class="tour" id="tour" data-page-label="${t('Étape', 'Step')}" data-whole="${t('Page entière', 'Whole page')}" data-detail="${t('Revenir au détail', 'Back to the detail')}" data-next="${t('Suivant', 'Next')}" data-again="${t('Revoir', 'Start again')}" data-of="${t('sur', 'of')}" data-map="${t('Plan du système. En évidence :', 'Map of the system. Highlighted:')}"><div class="thumbs" role="group" aria-label="${t('Pages du rapport', 'Pages of the report')}">${pagesOf.map(([title, n], i) => `<button type="button" data-page="${i}"><img src="/exemple/disclosure/pages/${n}.webp" alt="" width="116" height="164" decoding="async"><span>${n === 6 ? t(`6 à ${sample.pages}`, `6 to ${sample.pages}`) : n}<em> ${title}</em></span></button>`).join('')}</div>
<div class="view" id="view">${pagesOf.map(([title, , html], i) => `<div class="pg" data-sheet="${i}" role="group" aria-label="Page ${i + 1}, ${title}"><div class="in">${html}</div>${foot(i)}<div class="spot" aria-hidden="true"></div></div>`).join('')}<button type="button" class="btn2 whole" id="whole">${t('Page entière', 'Whole page')}</button></div>
<div class="pan" role="group" aria-label="${t('Explications', 'Explanations')}"><div class="for"><span id="for">${t('Expliqué pour', 'Explained for')}</span><div class="seg" role="group" aria-labelledby="for">${PROFILES.map((k) => `<button type="button" data-p="${k}" aria-pressed="false">${profiles[k].name}</button>`).join('')}</div></div>
<div class="body" tabindex="-1"><div id="say" aria-live="polite"></div>
<div class="map" id="map" role="img" hidden><div class="mrow"><span data-m="user">${t('Postes des utilisateurs', 'Users’ devices')}</span><b></b><div class="srv">${parts.map(([k, v]) => `<span data-m="${k}">${v}</span>`).join('')}</div></div><span data-m="fab">${t('Fabrication des serveurs', 'Making the servers')}</span></div>
<div id="write" aria-live="polite"></div>
<div class="fake" id="fake" hidden data-real="${short(r.integrity.content_hash)}" data-false="${short(sample.altered_hash)}" data-same="${t('Les codes sont identiques.', 'The codes match.')}" data-differ="${t('Les codes diffèrent : le rapport a été modifié.', 'The codes differ: the report was altered.')}" data-alter="${t(`Falsifier le carbone : ${f.kg} → ${wrong} kg`, `Forge the carbon: ${f.kg} → ${wrong} kg`)}" data-restore="${t(`Remettre le vrai chiffre : ${f.kg} kg`, `Restore the real figure: ${f.kg} kg`)}"><button type="button" class="btn2" id="alter"></button><dl><dt>${t('Code publié', 'Published code')}</dt><dd>${short(r.integrity.content_hash)}</dd><dt>${t('Code recalculé', 'Recomputed code')}</dt><dd id="again"></dd></dl><p id="verdict" role="status"></p></div></div>
<div class="nav" role="group" aria-label="${t('Étapes', 'Steps')}"><button type="button" class="btn2" id="prev">${t('Précédent', 'Previous')}</button><span id="count"></span><button type="button" class="btn1" id="next">${t('Suivant', 'Next')}</button></div></div></div>
<p class="fine near">${t('Les pages ci-dessus sont abrégées et traduites : seul le PDF fait foi.', 'The pages above are shortened: only the PDF is authoritative.')}</p>
<div class="texts" id="texts">${PROFILES.map((k) => `<section data-profile="${k}"><h2>${t('Expliqué pour', 'Explained for')} : ${profiles[k].name}</h2>${list.filter((s) => s[k]).map((s) => `<article data-step="${s.id}" data-map="${s.map ?? ''}"><h3>${s.title}</h3>${s[k].p.map((x) => `<p>${x}</p>`).join('')}${s[k].box ? `<div class="box"><h4>${s[k].head ?? profiles[k].box}</h4><p>${s[k].box}</p></div>` : ''}</article>`).join('')}<div class="keep"><h2>${t('À retenir', 'Remember')}</h2><ul>${profiles[k].keep.map((x) => `<li>${x}</li>`).join('')}</ul>${link(...profiles[k].next)}</div></section>`).join('')}</div>
<p class="fine">${t('Cette page explique le rapport. Ce n’est pas un conseil juridique.', 'This page explains the report. It is not legal advice.')}</p>`
    .replace(/ : (?=RSE|Tech|Juridique|Sustainability|Legal)/g, t(' : ', ': '))
    // A figure never parts from its unit at the end of a line.
    .replace(/(\d) (?=(?:kWh|kgCO₂eq|kg|mg|g|W)(?![\w]))/g, '$1\u00a0');
}

const COPY = {
  fr: { title: 'Lire un rapport énergie et carbone', desc: 'Un rapport de divulgation énergie et carbone expliqué page par page, avec un parcours pour la RSE, la technique et le juridique.' },
  en: { title: 'Reading an energy and carbon report', desc: 'An energy and carbon disclosure report explained page by page, with a route for sustainability, technical and legal readers.' },
};

export function build(outDir = SITE) {
  const path = { en: '/disclosure', fr: '/fr/disclosure' };
  const alternates = `<link rel="alternate" hreflang="en" href="${ORIGIN}${path.en}"><link rel="alternate" hreflang="fr" href="${ORIGIN}${path.fr}"><link rel="alternate" hreflang="x-default" href="${ORIGIN}${path.en}">`;
  const assets = "<link rel=\"stylesheet\" href=\"/assets/disclosure/page.css\"><script>(function(h){h.classList.add('js');addEventListener('load',function(){if(!h.dataset.spReady)h.classList.remove('js')})})(document.documentElement)</script>";
  const redirect = `<script>(function(){var l=null;try{l=localStorage.getItem('ps-lang')}catch(e){}if(l!=='fr'&&l!=='en')l=(navigator.language||'').toLowerCase().indexOf('fr')===0?'fr':'en';if(l==='fr')location.replace('${path.fr}'+location.search+location.hash);})();</script>`;
  const out = ['en', 'fr'].map((lang) => {
    let html = disclosureMain(lang) + '<script type="module" src="/assets/disclosure/page.js"></script>';
    const bad = html.replace(/<[^>]+>/g, ' ').match(/—|undefined|\bNaN\b|\[object/);
    if (bad) throw new Error(`${path[lang]}: "${bad[0]}" must not appear on the page`);
    if (lang === 'fr') html = nbsp(html);
    return [lang === 'fr' ? 'fr/disclosure.html' : 'disclosure.html', page(lang, path[lang === 'fr' ? 'en' : 'fr'], COPY[lang].title, COPY[lang].desc, html, { head: `<link rel="canonical" href="${ORIGIN}${path[lang]}">${alternates}${assets}${lang === 'en' ? redirect : ''}`, mainClass: 'dr' })];
  });
  mkdirSync(join(outDir, 'fr'), { recursive: true });
  for (const [file, html] of out) { writeFileSync(join(outDir, `${file}.tmp`), html); renameSync(join(outDir, `${file}.tmp`), join(outDir, file)); }
}

/** What only the engine and the PDF can say about a new sample: its altered code, page count, thumbnails. */
function refresh() {
  const engine = process.env.PERF_SENTINEL || join(SITE, '../perf-sentinel/target/release/perf-sentinel');
  const r = report(), dir = mkdtempSync(join(tmpdir(), 'disclosure-')), pdf = join(SAMPLE, 'report.pdf');
  try {
    const altered_kg = 1.2, copy = join(dir, 'altered.json');
    writeFileSync(copy, JSON.stringify({ ...r, aggregate: { ...r.aggregate, total_carbon_kgco2eq: altered_kg } }));
    const altered_hash = spawnSync(engine, ['verify-hash', '--report', copy], { encoding: 'utf8' }).stdout?.match(/recomputed (sha256:[0-9a-f]{64})/)?.[1];
    if (!altered_hash) throw new Error(`${engine} did not recompute the altered report`);
    const pages = Number(execFileSync('pdfinfo', [pdf], { encoding: 'utf8' }).match(/Pages:\s+(\d+)/)[1]);
    mkdirSync(join(SAMPLE, 'pages'), { recursive: true });
    for (let p = 1; p <= 6; p++) {
      execFileSync('pdftoppm', ['-r', '28', '-f', p, '-l', p, '-singlefile', '-png', pdf, join(dir, `${p}`)].map(String));
      execFileSync('cwebp', ['-quiet', '-q', '80', join(dir, `${p}.png`), '-o', join(SAMPLE, `pages/${p}.webp`)]);
    }
    writeFileSync(FIXTURE, `${JSON.stringify({ content_hash: r.integrity.content_hash, altered_kg, altered_hash, pages }, null, 2)}\n`);
  } finally { rmSync(dir, { recursive: true, force: true }); }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const args = process.argv.slice(2);
  if (args[0] === '--refresh') { refresh(); args.shift(); }
  build(args[0]);
}
