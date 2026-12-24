// The two calculations of the page, without any DOM. Constants mirror the engine:
// score/uncertainty.rs (K_EMBODIED, K_EMBODIED_DEFAULT_RATE), daemon/archive.rs, daemon/rollup_writer.rs.
export const DEFAULT_G = 0.001;
export const K_OWN = 3;
export const K_DEFAULT = Math.exp(Math.hypot(Math.log(3), Math.log(30)));
const YEAR_S = 365 * 86400;
export const PER_YEAR = { s: YEAR_S, d: 365, y: 1 };

/** Grams per request. servers: physical servers used, kg: manufacturing footprint of one, years: lifetime. */
export const embodied = ({ servers, kg, years, requestsPerYear }) => (servers * kg * 1000) / (years * requestsPerYear);

/** Two significant digits, more when two would read as the default: the engine tells a declared
    value from its default by comparing the numbers, so 0.0010 would get the wide bounds back. */
export function configValue(g) {
  for (let digits = 2; digits <= 6; digits++) {
    const v = Number(g.toPrecision(digits));
    if (v !== DEFAULT_G) return v;
  }
  return DEFAULT_G;
}

const DAY = 86400000;
const at = (iso) => Date.parse(`${iso}T00:00:00Z`);
const iso = (ms) => new Date(ms).toISOString().slice(0, 10);
export const addDays = (day, n) => iso(at(day) + n * DAY);
export const daysBetween = (a, b) => Math.round((at(b) - at(a)) / DAY);
const lastOfMonth = (day) => { const d = new Date(at(day)); return iso(Date.UTC(d.getUTCFullYear(), d.getUTCMonth() + 1, 0)); };

export const DEFAULT_RETENTION = 400;
/** A month of daily rollups goes once its last day is more than `retention` days before the day just closed. */
export function rollups({ from, publish, retention = DEFAULT_RETENTION }) {
  const month = lastOfMonth(from);
  const needed = Math.max(1, daysBetween(month, publish));
  return { needed, retention: Math.max(retention, needed), keptUntil: addDays(month, Math.max(retention, needed)) };
}

const FILE_KIB = 100 * 1024;
/** Window lines from the first day to the publication: one window every ttl/2, at most, in 100 MiB files. */
export function windows({ from, publish, lineKib, ttlMs }) {
  const count = Math.ceil((daysBetween(from, publish) * DAY) / (ttlMs / 2));
  const maxFiles = Math.max(1, Math.ceil((count * lineKib) / FILE_KIB));
  // The file being written comes on top of the max_files rotated ones.
  return { count, maxFiles, gib: ((maxFiles + 1) * 100) / 1024, defaultHours: (12 * FILE_KIB / lineKib) * (ttlMs / 2) / 3600000 };
}

/** null when empty, NaN when wrong. French reads the comma as the decimal sign. English accepts it
    between thousands only: "0,5" typed there is refused, never read as 5. */
export function parseNumber(text, lang) {
  let raw = text.replace(/[\s\u00a0\u202f]/g, '');
  if (raw === '') return null;
  if (lang === 'fr') raw = raw.replace(',', '.');
  else if (/^\d{1,3}(,\d{3})+(\.\d+)?$/.test(raw)) raw = raw.replaceAll(',', '');
  const v = /^\d*\.?\d+(e\d+)?$/i.test(raw) ? Number(raw) : NaN;
  return v > 0 && Number.isFinite(v) ? v : NaN;
}
