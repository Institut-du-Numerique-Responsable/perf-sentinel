// The calculator page: reads the two forms, writes the results. Nothing leaves the browser.
import * as c from './calc.js';

const lang = document.documentElement.lang === 'fr' ? 'fr' : 'en';
const locale = lang === 'fr' ? 'fr-FR' : 'en-GB';
const $ = (id) => document.getElementById(id);
const plain = (v) => v.toFixed(12).replace(/0+$/, '').replace(/\.$/, '');
const num = (v, digits = 2) => Number(v.toPrecision(digits)).toLocaleString(locale, { maximumFractionDigits: 12 });
const day = (iso) => new Date(`${iso}T00:00:00Z`).toLocaleDateString(locale, { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' }).replace(/^1 /, lang === 'fr' ? '1er ' : '1 ');
const list = (items, and) => items.join(', ').replace(/, ([^,]*)$/, ` ${and} $1`);

const T = {
  fr: {
    bad: 'Entrez un nombre plus grand que 0.',
    missing: (l) => `Il manque ${list(l, 'et')}.`,
    label: { servers: 'le nombre de serveurs', vcpu: 'vos vCPU', per: 'les vCPU d’un serveur', traffic: 'le trafic moyen', kg: 'la fabrication', years: 'la durée de vie' },
    assumed: { per: 'vCPU par serveur', kg: 'fabrication', years: 'durée de vie' },
    unit: 'g CO₂e par requête', to: 'à', def: 'Défaut de Perf Sentinel', own: 'Votre valeur',
    isDefault: 'Votre résultat est exactement le défaut. Perf Sentinel ne les distingue pas et garde les bornes larges.',
    guess: (l) => `Hypothèses non vérifiées : ${l.join(', ')}. Vérifiez-les avant de publier : Perf Sentinel applique les bornes étroites sans contrôler vos données.`,
    verified: 'Toutes les données viennent de vous.',
    sampled: 'Avec des traces échantillonnées, le total du rapport ne couvre que les traces retenues. La valeur ne change pas, indiquez le taux à côté du total.',
    above: (x) => `Votre valeur dépasse le défaut (× ${x}). Le carbone affiché augmentera, c’est courant quand le trafic est modeste.`,
    record: (r) => [`Carbone embarqué par requête : ${r.g} g CO₂e`, `Calculé le ${r.date} sur perf-sentinel.dev/fr/calculator`, '',
      r.vcpu ? `vCPU loués : ${r.vcpu}, pour ${r.per} vCPU par serveur physique${r.tag('per')}, soit ${r.servers} serveur(s)` : `Serveurs physiques : ${r.servers}`,
      `Fabrication d’un serveur : ${r.kg} kg CO₂e${r.tag('kg')}`, `Durée de vie : ${r.years} ans${r.tag('years')}`, `Requêtes par an : ${r.perYear}`, `Traces échantillonnées : ${r.sampled ? 'oui' : 'non'}`, '',
      'Formule : serveurs × fabrication (g) / (durée de vie × requêtes par an)'],
    hypothesis: ' (hypothèse)',
    order: 'La publication doit venir après le dernier jour, et le dernier jour après le premier.',
    unknown: (d) => `Vérifiez que l’archive remonte au ${d} au moins. Un jour non archivé ne se rattrape pas après coup.`,
    covered: (d) => `L’archive couvre la période depuis le ${d}.`,
    late: (d) => `L’archive commence le ${d}, après la fin de la période. Aucun rapport n’est possible sur ces dates.`,
    gap: (n, iso) => `Il manque ${n === 1 ? '1 jour' : `${n} jours`} : un rapport officiel sera refusé. Vous pouvez publier ce que l’archive couvre avec <code>--period-type custom --from ${iso}</code>.`,
    kept: (d) => `Les résumés quotidiens sont gardés jusqu’au ${d}, sans rien régler. Ils pèsent quelques Mio par trimestre.`,
    short: (n, d) => `Les ${c.DEFAULT_RETENTION} jours gardés par défaut ne suffisent pas. Il en faut ${n} pour publier le ${d}.`,
    detail: (gib, back) => `Le détail complet demande jusqu’à ${gib} Gio de disque. Par défaut, il ne remonte qu’à ${back} environ. Le rapport n’en a pas besoin, les résumés quotidiens suffisent.`,
    back: (h) => (h < 48 ? `${Math.max(1, Math.round(h))} h` : `${Math.round(h / 24)} jours`),
    copied: 'Copié', refused: 'Copie refusée', marks: { ok: 'Bon', mid: 'Attention', no: 'Problème' },
  },
  en: {
    bad: 'Enter a number greater than 0.',
    missing: (l) => `Still needed: ${list(l, 'and')}.`,
    label: { servers: 'the number of servers', vcpu: 'your vCPUs', per: 'the vCPUs of one server', traffic: 'the average traffic', kg: 'the manufacturing footprint', years: 'the lifetime' },
    assumed: { per: 'vCPUs per server', kg: 'manufacturing footprint', years: 'lifetime' },
    unit: 'g CO₂e per request', to: 'to', def: 'Perf Sentinel default', own: 'Your value',
    isDefault: 'Your result is exactly the default. Perf Sentinel cannot tell them apart and keeps the wide bounds.',
    guess: (l) => `Unchecked assumptions: ${l.join(', ')}. Check them before you publish: Perf Sentinel applies the narrow bounds without checking your data.`,
    verified: 'Every input is your own.',
    sampled: 'With sampled traces, the total of the report covers the kept traces only. The value does not change, state the rate next to the total.',
    above: (x) => `Your value is above the default (× ${x}). The carbon shown will go up, which is common with modest traffic.`,
    record: (r) => [`Embodied carbon per request: ${r.g} g CO₂e`, `Computed on ${r.date} on perf-sentinel.dev/calculator`, '',
      r.vcpu ? `Rented vCPUs: ${r.vcpu}, with ${r.per} vCPUs per physical server${r.tag('per')}, that is ${r.servers} server(s)` : `Physical servers: ${r.servers}`,
      `Manufacturing footprint of one server: ${r.kg} kg CO₂e${r.tag('kg')}`, `Lifetime: ${r.years} years${r.tag('years')}`, `Requests per year: ${r.perYear}`, `Sampled traces: ${r.sampled ? 'yes' : 'no'}`, '',
      'Formula: servers × manufacturing footprint (g) / (lifetime × requests per year)'],
    hypothesis: ' (assumption)',
    order: 'The publication must come after the last day, and the last day after the first.',
    unknown: (d) => `Check that the archive goes back to ${d} at least. A day that was not archived cannot be recovered later.`,
    covered: (d) => `The archive covers the period from ${d}.`,
    late: (d) => `The archive starts on ${d}, after the end of the period. No report is possible for these dates.`,
    gap: (n, iso) => `${n === 1 ? '1 day is' : `${n} days are`} missing: an official report will be refused. You can publish what the archive covers with <code>--period-type custom --from ${iso}</code>.`,
    kept: (d) => `The daily rollups are kept until ${d} without changing anything. They take a few MiB per quarter.`,
    short: (n, d) => `The ${c.DEFAULT_RETENTION} days kept by default are not enough. Publishing on ${d} takes ${n}.`,
    detail: (gib, back) => `The full detail takes up to ${gib} GiB of disk. By default it only goes back about ${back}. The report does not need it, the daily rollups are enough.`,
    back: (h) => (h < 48 ? `${Math.max(1, Math.round(h))} h` : `${Math.round(h / 24)} days`),
    copied: 'Copied', refused: 'Copy refused', marks: { ok: 'Good', mid: 'Warning', no: 'Problem' },
  },
}[lang];

/** French spacing, as the build does for the static text. */
const typo = (s) => lang === 'fr' ? s.replace(/ ([:;?!%])/g, '\u00a0$1').replace(/(\d) (?=(?:Gio|Mio|g|kg|h)(?![\p{L}\d]))/gu, '$1\u00a0') : s;
const ICON = { ok: '<path d="M3 9.5l3.6 3.6L14 5.2"/>', mid: '<path d="M8.5 2.2L15.6 14.6H1.4zM8.5 7v3.4M8.5 12.6v.1"/>', no: '<path d="M4 4l9 9M13 4l-9 9"/>' };
const note = (kind, text) => `<li class="${kind}"><svg viewBox="0 0 17 17" role="img" aria-label="${T.marks[kind]}">${ICON[kind]}</svg><span>${typo(text)}</span></li>`;

function read(id) {
  const v = c.parseNumber($(id).value, lang), wrong = Number.isNaN(v), error = $(`${id}-e`);
  if (error.hidden === wrong) { error.textContent = wrong ? T.bad : ''; error.hidden = !wrong; }
  $(id).closest('.in').classList.toggle('bad', wrong);
  $(id).setAttribute('aria-invalid', String(wrong));
  return v;
}

/** Both intervals on one logarithmic axis, one line per decade. */
function drawBounds(own) {
  const rows = [['def', T.def, c.DEFAULT_G, c.K_DEFAULT]];
  if (own) rows.push(['own', T.own, own, own === c.DEFAULT_G ? c.K_DEFAULT : c.K_OWN]);
  const lo = Math.floor(Math.log10(Math.min(1e-5, ...rows.map(([, , v, k]) => v / k))) + 1e-9);
  const hi = Math.ceil(Math.log10(Math.max(0.1, ...rows.map(([, , v, k]) => v * k))) - 1e-9);
  const x = (v) => ((Math.log10(v) - lo) / (hi - lo)) * 100;
  const step = Math.ceil((hi - lo) / 6);
  let ticks = '';
  for (let p = lo; p <= hi; p += step) ticks += `<i style="left:${x(10 ** p)}%"><span>${num(10 ** p, 1)}</span></i>`;
  $('ax').innerHTML = `<div class="grid" aria-hidden="true">${ticks}</div>` + rows.map(([cls, name, v, k]) =>
    `<div class="iv ${cls}"><em>${name}<span>${num(v / k)} ${T.to} ${num(v * k)}</span></em><div class="tr"><i style="left:${x(v / k)}%;width:${x(v * k) - x(v / k)}%"></i><b style="left:${x(v)}%"></b></div></div>`).join('');
}

function carbon() {
  const mode = document.querySelector('[name=mode]:checked').value;
  document.querySelectorAll('[data-mode]').forEach((el) => { el.hidden = el.dataset.mode !== mode; });
  const ids = [...(mode === 'own' ? ['servers'] : ['vcpu', 'per']), 'traffic', 'kg', 'years'];
  const v = Object.fromEntries(ids.map((id) => [id, read(id)]));
  const missing = ids.filter((id) => !v[id]);
  $('tc').hidden = $('sheet').hidden = missing.length > 0;
  if (missing.length) {
    $('vc').innerHTML = `<p class="wait">${typo(T.missing(missing.map((id) => T.label[id])))}</p>`;
    $('nc').innerHTML = '';
    drawBounds(null);
    return;
  }
  const servers = mode === 'own' ? v.servers : v.vcpu / v.per, requestsPerYear = v.traffic * c.PER_YEAR[$('unit').value];
  const g = c.configValue(c.embodied({ servers, kg: v.kg, years: v.years, requestsPerYear }));
  $('vc').innerHTML = `<div class="val"><b>${lang === 'fr' ? plain(g).replace('.', ',') : plain(g)}</b><span>${T.unit}</span></div>`;
  drawBounds(g);
  $('toml1').textContent = `[green]\nembodied_carbon_per_request_gco2 = ${plain(g)}`;
  const guess = ids.filter((id) => T.assumed[id] && !$(`${id}-ok`).checked), sampled = $('sampled').checked, notes = [];
  if (g === c.DEFAULT_G) notes.push(note('mid', T.isDefault));
  notes.push(guess.length ? note('mid', T.guess(guess.map((id) => T.assumed[id]))) : note('ok', T.verified));
  if (sampled) notes.push(note('mid', T.sampled));
  if (g > 1.2 * c.DEFAULT_G) notes.push(note('ok', T.above(num(g / c.DEFAULT_G))));
  $('nc').innerHTML = notes.join('');
  $('rec').textContent = T.record({ g: plain(g), date: day(today), vcpu: v.vcpu, per: v.per, servers: num(servers, 3), kg: v.kg, years: v.years, perYear: num(requestsPerYear, 3), sampled, tag: (id) => (guess.includes(id) ? T.hypothesis : '') }).join('\n');
}

const today = new Date().toISOString().slice(0, 10);
function fillPeriod() {
  const [y, m] = today.split('-').map(Number), year = document.querySelector('[name=period]:checked').value === 'y';
  const first = year ? 0 : 3 * Math.floor((m - 1) / 3), date = (month, d) => new Date(Date.UTC(y, month, d)).toISOString().slice(0, 10);
  $('from').value = date(first, 1);
  $('to').value = date(first + (year ? 12 : 3), 0);
  $('pub').value = c.addDays($('to').value, 31);
}

function archive() {
  $('wf').hidden = !$('win').checked;
  const from = $('from').value, to = $('to').value, publish = $('pub').value, oldest = $('old').value;
  const valid = from && to && publish && from <= to && to < publish;
  $('ta').hidden = !valid;
  if (!valid) { $('na').innerHTML = note('no', T.order); return; }
  const notes = [];
  if (!oldest) notes.push(note('mid', T.unknown(day(from))));
  else if (oldest <= from) notes.push(note('ok', T.covered(day(from))));
  else if (oldest > to) notes.push(note('no', T.late(day(oldest))));
  else notes.push(note('no', T.gap(c.daysBetween(from, oldest), oldest)));
  const r = c.rollups({ from, publish }), longer = r.retention > c.DEFAULT_RETENTION;
  notes.push(longer ? note('mid', T.short(r.needed, day(publish))) : note('ok', T.kept(day(r.keptUntil))));
  const toml = ['[daemon.archive]', 'path = "/var/lib/perf-sentinel/reports.ndjson"'];
  if (longer) toml.push(`rollup_retention_days = ${r.retention}`);
  if ($('win').checked) {
    const lineKib = read('line'), ttlMs = read('ttl');
    if (lineKib && ttlMs) {
      const w = c.windows({ from, publish, lineKib, ttlMs });
      notes.push(note('mid', T.detail(w.gib < 10 ? num(w.gib) : Math.round(w.gib).toLocaleString(locale), T.back(w.defaultHours))));
      toml.push('max_size_mb = 100', `max_files = ${w.maxFiles}`);
    }
  }
  $('na').innerHTML = notes.join('');
  $('toml2').textContent = toml.join('\n');
}

for (const id of ['fc', 'fa']) $(id).addEventListener('submit', (e) => e.preventDefault());
$('fc').addEventListener('input', (e) => {
  const own = $(`${e.target.id}-ok`); // typing over an assumption makes it the reader's own data
  if (own) own.checked = true;
  carbon();
});
$('fa').addEventListener('input', (e) => { if (e.target.name === 'period') fillPeriod(); archive(); });
$('ex').addEventListener('click', () => { // the two worked examples of the docs
  const cloud = document.querySelector('[name=mode]:checked').value === 'cloud';
  $(cloud ? 'vcpu' : 'servers').value = cloud ? '100' : '4';
  $('traffic').value = cloud ? (700000).toLocaleString(locale) : '50';
  $('unit').value = cloud ? 'd' : 's';
  carbon();
});
document.addEventListener('click', async (e) => {
  const button = e.target.closest('[data-cp]');
  if (!button || button.dataset.busy) return;
  const label = button.textContent;
  button.dataset.busy = '1';
  try { await navigator.clipboard.writeText($(button.dataset.cp).textContent); button.textContent = T.copied; }
  catch { button.textContent = T.refused; }
  setTimeout(() => { button.textContent = label; delete button.dataset.busy; }, 1600);
});
fillPeriod();
carbon();
archive();
