//! Calibration mode: tune I/O-to-energy coefficients from real measurements.
//!
//! The `calibrate` subcommand correlates trace I/O ops with measured power or
//! energy readings (e.g. from Scaphandre RAPL exports or cloud monitoring) and
//! produces adjusted energy-per-op coefficients. These are written to a TOML
//! file that can be loaded via `[green] calibration_file`.
//!
//! Readings must cover the service's own host share only. Database or
//! broker power belongs to their `[green]` sections, and folding it into a
//! service's reading counts it twice once a host source is declared.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::event::SpanEvent;
use crate::score::carbon::{ENERGY_PER_IO_OP_KWH, energy_coefficient};

// ---------------------------------------------------------------
// Error type
// ---------------------------------------------------------------

/// Errors that can occur during calibration.
///
/// `#[non_exhaustive]` for SemVer-minor variant additions.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CalibrationError {
    /// A CSV row had the wrong number of columns, unparseable numeric
    /// values or an unknown header layout. `line` is 1-indexed.
    #[error("CSV parse error at line {line}: {reason}")]
    CsvParse { line: usize, reason: String },

    /// An ISO 8601 timestamp column could not be parsed. Covers missing
    /// `Z` suffix, non-UTC offsets and out-of-range date/time fields.
    #[error("failed to parse timestamp '{value}' at line {line}: {reason}")]
    TimestampParse {
        line: usize,
        value: String,
        reason: String,
    },

    /// The CSV parsed successfully but contained zero data rows. At
    /// least one measurement is required to compute a calibration.
    #[error("empty energy CSV: no data rows found")]
    EmptyData,

    /// Underlying filesystem I/O error when reading the CSV or writing
    /// the calibration TOML output.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// The calibration TOML file loaded via `[green] calibration_file`
    /// failed TOML deserialization (malformed syntax, wrong types).
    #[error("TOML parse error: {0}")]
    TomlParse(#[from] toml::de::Error),

    /// A semantic validation check failed on an otherwise well-formed
    /// calibration TOML: negative or non-finite factor, missing base
    /// energy or a service factor outside the accepted range.
    #[error("validation error: {0}")]
    Validation(String),
}

// ---------------------------------------------------------------
// Energy CSV parsing
// ---------------------------------------------------------------

/// Whether the CSV uses power (watts) or direct energy (kWh).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CsvFormat {
    PowerWatts,
    EnergyKwh,
}

/// A single energy measurement reading.
#[derive(Debug, Clone)]
pub struct EnergyReading {
    pub timestamp_ms: u64,
    pub service: String,
    pub energy_kwh: f64,
    /// Start of the interval `energy_kwh` covers. `Some(previous timestamp
    /// of the service)` for `power_watts` rows, `None` for `energy_kwh`
    /// rows, which do not say since when they run.
    pub interval_start_ms: Option<u64>,
}

/// Parse an ISO 8601 UTC timestamp into milliseconds since epoch.
///
/// Thin wrapper around [`crate::time::parse_iso8601_utc_to_ms`], kept
/// module-local for a clearer stack trace on CSV errors ("failed to parse
/// timestamp at row 42").
fn parse_timestamp_ms(s: &str) -> Result<u64, String> {
    crate::time::parse_iso8601_utc_to_ms(s)
}

/// Parse an energy measurement CSV file.
///
/// Two column formats are supported, auto-detected from the header:
/// - `timestamp,service,power_watts`: power measurements converted to energy
///   using intervals between consecutive readings per service.
/// - `timestamp,service,energy_kwh`: direct energy readings.
///
/// Lines starting with `#` are treated as comments and skipped.
///
/// # Errors
///
/// Returns `CalibrationError::EmptyData` if no data rows are found, or
/// `CalibrationError::CsvParse` / `CalibrationError::TimestampParse` for
/// malformed rows.
pub fn parse_energy_csv(content: &str) -> Result<Vec<EnergyReading>, CalibrationError> {
    let mut lines = content.lines().enumerate();
    let format = detect_csv_format(&mut lines)?;
    let raw_rows = collect_csv_data_rows(lines)?;
    match format {
        CsvFormat::EnergyKwh => Ok(raw_rows
            .into_iter()
            .map(|(ts, service, energy_kwh)| EnergyReading {
                timestamp_ms: ts,
                service,
                energy_kwh,
                interval_start_ms: None,
            })
            .collect()),
        CsvFormat::PowerWatts => convert_power_to_energy(raw_rows),
    }
}

/// Advance `lines` until a non-comment, non-blank header row is found
/// and return the detected [`CsvFormat`]. Leaves the iterator positioned
/// just after the header so [`collect_csv_data_rows`] can resume.
fn detect_csv_format(
    lines: &mut std::iter::Enumerate<std::str::Lines<'_>>,
) -> Result<CsvFormat, CalibrationError> {
    loop {
        let (line_num, line) = lines.next().ok_or(CalibrationError::EmptyData)?;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        if lower.contains("power_watts") {
            return Ok(CsvFormat::PowerWatts);
        }
        if lower.contains("energy_kwh") {
            return Ok(CsvFormat::EnergyKwh);
        }
        return Err(CalibrationError::CsvParse {
            line: line_num + 1,
            reason: "header must contain 'power_watts' or 'energy_kwh'".to_string(),
        });
    }
}

/// Consume the remaining `lines` and parse each non-comment row into
/// a `(timestamp_ms, service, value)` tuple. Returns [`CalibrationError::EmptyData`]
/// if no data rows were found.
fn collect_csv_data_rows(
    lines: std::iter::Enumerate<std::str::Lines<'_>>,
) -> Result<Vec<(u64, String, f64)>, CalibrationError> {
    let mut raw_rows: Vec<(u64, String, f64)> = Vec::new();
    for (line_num, line) in lines {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        raw_rows.push(parse_csv_data_row(line_num, line)?);
    }
    if raw_rows.is_empty() {
        return Err(CalibrationError::EmptyData);
    }
    Ok(raw_rows)
}

/// Parse a single non-comment data row: `timestamp,service,value`.
/// Validates the 3-column shape, the timestamp, and the numeric value
/// (must be finite and non-negative). `line_num` is 0-indexed on
/// entry. All emitted errors use 1-indexed line numbers.
fn parse_csv_data_row(line_num: usize, line: &str) -> Result<(u64, String, f64), CalibrationError> {
    let parts: Vec<&str> = line.splitn(3, ',').collect();
    if parts.len() != 3 {
        return Err(CalibrationError::CsvParse {
            line: line_num + 1,
            reason: "expected 3 comma-separated columns".to_string(),
        });
    }
    let ts =
        parse_timestamp_ms(parts[0].trim()).map_err(|reason| CalibrationError::TimestampParse {
            line: line_num + 1,
            value: parts[0].trim().to_string(),
            reason,
        })?;
    let service = parts[1].trim().to_string();
    let value: f64 = parts[2]
        .trim()
        .parse()
        .map_err(|_| CalibrationError::CsvParse {
            line: line_num + 1,
            reason: format!("invalid numeric value '{}'", parts[2].trim()),
        })?;
    if !value.is_finite() || value < 0.0 {
        return Err(CalibrationError::CsvParse {
            line: line_num + 1,
            reason: format!("invalid value: {value} (must be finite and non-negative)"),
        });
    }
    Ok((ts, service, value))
}

/// Convert power (watts) readings to energy (kWh) by computing intervals
/// between consecutive readings per service.
fn convert_power_to_energy(
    mut rows: Vec<(u64, String, f64)>,
) -> Result<Vec<EnergyReading>, CalibrationError> {
    // Sort by service then timestamp for sequential processing
    rows.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));

    let mut readings = Vec::new();
    let mut prev: Option<(u64, &str, f64)> = None;

    for (ts, service, watts) in &rows {
        if let Some((prev_ts, prev_svc, prev_watts)) = prev
            && prev_svc == service.as_str()
        {
            let interval_secs = ts.saturating_sub(prev_ts) as f64 / 1000.0;
            if interval_secs > 0.0 {
                // Average power over the interval, converted to kWh
                let avg_watts = (prev_watts + watts) / 2.0;
                let energy_kwh = avg_watts * interval_secs / 3_600_000.0;
                readings.push(EnergyReading {
                    timestamp_ms: *ts,
                    service: service.clone(),
                    energy_kwh,
                    interval_start_ms: Some(prev_ts),
                });
            }
        }
        prev = Some((*ts, service, *watts));
    }

    if readings.is_empty() {
        return Err(CalibrationError::EmptyData);
    }

    Ok(readings)
}

// ---------------------------------------------------------------
// Calibration computation
// ---------------------------------------------------------------

/// Result of calibrating a single service.
#[derive(Debug, Clone)]
pub struct CalibrationResult {
    pub service: String,
    pub total_ops: u64,
    pub total_energy_kwh: f64,
    pub energy_per_op_kwh: f64,
    /// The flat proxy energy per op, `ENERGY_PER_IO_OP_KWH`. `factor` is
    /// relative to this value times `mean_weight` when per-verb weights were
    /// on for the run, and to this value alone otherwise.
    pub default_energy_per_op_kwh: f64,
    pub factor: f64,
    /// Mean per-verb weight of the counted ops. Recorded whether or not the
    /// weights drive `factor`, so a file can be priced under either setting.
    pub mean_weight: f64,
}

/// Fewest ops a service should be calibrated on. A judgement threshold, not
/// a statistical bound: below it the per-op figure rests on too few ops to
/// trust.
pub const MIN_CALIBRATION_OPS: u64 = 1_000;

/// Factor above which a calibration is flagged as a likely measurement error
/// (ten times the default proxy). A judgement threshold, like the one below.
pub const MAX_PLAUSIBLE_FACTOR: f64 = 10.0;

/// Positive factor under which a calibration is flagged as a likely
/// measurement error (a tenth of the default proxy).
pub const MIN_PLAUSIBLE_FACTOR: f64 = 0.1;

/// One service's observation window, the energy counted over it and the
/// ops (with their summed weights) counted inside it.
struct ServiceWindow {
    start_ms: u64,
    end_ms: u64,
    energy_kwh: f64,
    ops: u64,
    weight_sum: f64,
}

impl ServiceWindow {
    fn into_result(self, service: &str, per_operation_coefficients: bool) -> CalibrationResult {
        let ops = self.ops as f64;
        let energy_per_op_kwh = self.energy_kwh / ops;
        let factor = if per_operation_coefficients {
            self.energy_kwh / (ENERGY_PER_IO_OP_KWH * self.weight_sum)
        } else {
            energy_per_op_kwh / ENERGY_PER_IO_OP_KWH
        };
        CalibrationResult {
            service: service.to_string(),
            total_ops: self.ops,
            total_energy_kwh: self.energy_kwh,
            energy_per_op_kwh,
            default_energy_per_op_kwh: ENERGY_PER_IO_OP_KWH,
            factor,
            mean_weight: self.weight_sum / ops,
        }
    }
}

/// Build one window per service from its readings, so the energy and the
/// ops are counted over the same interval. A service left with no energy
/// to count is dropped with a warning.
fn service_windows(readings: &[EnergyReading]) -> BTreeMap<&str, ServiceWindow> {
    let mut rows_by_service: BTreeMap<&str, Vec<&EnergyReading>> = BTreeMap::new();
    for reading in readings {
        rows_by_service
            .entry(&reading.service)
            .or_default()
            .push(reading);
    }
    let mut windows = BTreeMap::new();
    for (service, mut rows) in rows_by_service {
        rows.sort_by_key(|r| r.timestamp_ms);
        if let Some(window) = window_from_rows(service, &rows) {
            windows.insert(service, window);
        }
    }
    windows
}

/// Window of one service from its readings sorted by timestamp. An
/// `energy_kwh` row does not say since when it runs, so the first one opens
/// the window and its energy is not counted. A `power_watts` row carries its
/// interval start, so every row counts.
fn window_from_rows(service: &str, rows: &[&EnergyReading]) -> Option<ServiceWindow> {
    let (first, last) = (rows.first()?, rows.last()?);
    let counted = if first.interval_start_ms.is_some() {
        rows
    } else {
        &rows[1..]
    };
    if counted.is_empty() {
        tracing::warn!(
            service = %crate::text_safety::sanitize_for_terminal(service),
            "a service needs at least two energy readings to open a window and count energy, skipping"
        );
        return None;
    }
    Some(ServiceWindow {
        start_ms: first.interval_start_ms.unwrap_or(first.timestamp_ms),
        end_ms: last.timestamp_ms,
        energy_kwh: counted.iter().map(|r| r.energy_kwh).sum(),
        ops: 0,
        weight_sum: 0.0,
    })
}

/// Count each event inside its own service's window, with its per-verb weight.
fn count_ops_in_windows(events: &[SpanEvent], windows: &mut BTreeMap<&str, ServiceWindow>) {
    let mut skipped = 0usize;
    for event in events {
        let Some(window) = windows.get_mut(&*event.service) else {
            continue;
        };
        let Ok(ts) = parse_timestamp_ms(&event.timestamp) else {
            skipped += 1;
            continue;
        };
        // Half-open (start, end]: no counted energy covers the opening instant.
        if ts > window.start_ms && ts <= window.end_ms {
            window.ops += 1;
            window.weight_sum += energy_coefficient(event);
        }
    }
    if skipped > 0 {
        tracing::debug!(
            skipped,
            "skipped events with unparsable timestamps during calibration"
        );
    }
}

/// Run calibration: correlate trace I/O ops with energy measurements.
///
/// For each service that appears in both traces and energy readings, over
/// that service's own window (see [`EnergyReading::interval_start_ms`]):
/// - total I/O ops and their summed per-verb weights from the traces
/// - total energy from the readings
/// - energy per op = total energy / total ops
/// - calibration factor: with `per_operation_coefficients`, total energy over
///   the proxy energy of the same ops (`ENERGY_PER_IO_OP_KWH` times the summed
///   weights), so the service is billed its measured energy once weights
///   apply. Without, energy per op over the flat proxy energy.
///
/// Services with zero ops in their window are skipped.
///
/// # Errors
///
/// Returns `CalibrationError::EmptyData` if the readings slice is empty.
pub fn calibrate(
    events: &[SpanEvent],
    readings: &[EnergyReading],
    per_operation_coefficients: bool,
) -> Result<Vec<CalibrationResult>, CalibrationError> {
    if readings.is_empty() {
        return Err(CalibrationError::EmptyData);
    }
    let mut windows = service_windows(readings);
    count_ops_in_windows(events, &mut windows);

    // BTreeMap iteration is sorted by service name: deterministic output.
    let mut results = Vec::with_capacity(windows.len());
    for (service, window) in windows {
        if window.ops == 0 {
            tracing::warn!(
                service = %crate::text_safety::sanitize_for_terminal(service),
                "no I/O ops found for service in the observation window, skipping"
            );
            continue;
        }
        results.push(window.into_result(service, per_operation_coefficients));
    }
    Ok(results)
}

// ---------------------------------------------------------------
// Calibration output (TOML file)
// ---------------------------------------------------------------

/// Generate a calibration TOML file from calibration results.
/// `per_operation_coefficients` records the weighting setting the factors
/// were computed under.
#[must_use]
pub fn write_calibration_toml(
    results: &[CalibrationResult],
    traces_path: &str,
    energy_path: &str,
    per_operation_coefficients: bool,
) -> String {
    let now = chrono_like_now();
    let mut out = String::new();
    out.push_str("# Auto-generated by perf-sentinel calibrate\n");
    let _ = writeln!(out, "# Based on: {traces_path} + {energy_path}");
    let _ = writeln!(out, "# Date: {now}");
    out.push('\n');
    out.push_str("[calibration]\n");
    let _ = writeln!(out, "base_energy_per_io_op_kwh = {ENERGY_PER_IO_OP_KWH}");
    let _ = writeln!(
        out,
        "per_operation_coefficients = {per_operation_coefficients}"
    );
    out.push('\n');
    out.push_str("[calibration.services]\n");
    for r in results {
        // Escape service name for TOML double-quoted string to prevent
        // injection via service names containing quotes or newlines.
        let escaped = r
            .service
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r");
        let _ = writeln!(
            out,
            "\"{escaped}\" = {{ factor = {:.2}, measured_energy_per_op_kwh = {:.6e}, \
             total_ops = {}, total_energy_kwh = {:.6e}, mean_weight = {:.6} }}",
            r.factor, r.energy_per_op_kwh, r.total_ops, r.total_energy_kwh, r.mean_weight
        );
    }
    out
}

/// Simple UTC timestamp for the calibration file header.
fn chrono_like_now() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    crate::time::nanos_to_iso8601(now.as_nanos() as u64)
}

// ---------------------------------------------------------------
// Calibration data loading (for config integration)
// ---------------------------------------------------------------

/// Per-service calibration entry loaded from a calibration TOML file. The
/// last three fields are absent from files written before per-verb
/// weighting.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceCalibration {
    pub factor: f64,
    pub measured_energy_per_op_kwh: f64,
    /// Ops the service was calibrated on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_ops: Option<u64>,
    /// Energy counted over the calibration window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_energy_kwh: Option<f64>,
    /// Mean per-verb weight of the calibrated ops.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mean_weight: Option<f64>,
}

/// Calibration data loaded from a `.perf-sentinel-calibration.toml` file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalibrationData {
    pub calibration: CalibrationSection,
}

/// The `[calibration]` section in the calibration TOML file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalibrationSection {
    pub base_energy_per_io_op_kwh: f64,
    /// Weighting setting the factors were computed under.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_operation_coefficients: Option<bool>,
    #[serde(default)]
    pub services: HashMap<String, ServiceCalibration>,
}

impl CalibrationData {
    /// Proxy energy (kWh) of one op of `service` whose per-verb weight is
    /// `weight`, or `None` if the service has no calibration entry.
    ///
    /// An entry with a mean weight bills the measured energy per op: scaled
    /// by `weight / mean_weight` when `weights_active`, so the service's
    /// total stays its measurement, flat otherwise. An entry without one
    /// (a file written before per-verb weighting) prices the flat proxy by
    /// its factor and ignores the weights.
    #[must_use]
    pub fn proxy_energy_kwh(
        &self,
        service: &str,
        weight: f64,
        weights_active: bool,
    ) -> Option<f64> {
        let entry = self.calibration.services.get(service)?;
        Some(match entry.mean_weight {
            Some(mean) if weights_active && mean > 0.0 => {
                entry.measured_energy_per_op_kwh * weight / mean
            }
            Some(_) => entry.measured_energy_per_op_kwh,
            None => ENERGY_PER_IO_OP_KWH * entry.factor,
        })
    }
}

/// Load and validate a calibration TOML file.
///
/// # Errors
///
/// Returns `CalibrationError::Io` if the file cannot be read,
/// `CalibrationError::TomlParse` if parsing fails, or
/// `CalibrationError::Validation` for invalid factor, energy or weight values.
pub fn load_calibration_file(path: &str) -> Result<CalibrationData, CalibrationError> {
    let content = std::fs::read_to_string(path)?;
    let data: CalibrationData = toml::from_str(&content)?;

    for (service, cal) in &data.calibration.services {
        validate_service_calibration(service, cal)?;
        warn_on_extreme_factor(service, cal);
    }
    if data
        .calibration
        .services
        .values()
        .any(|cal| cal.mean_weight.is_none())
    {
        tracing::warn!(
            "calibration file predates per-verb weighting: its factors price the flat proxy of \
             the calibrated services, re-run `perf-sentinel calibrate`"
        );
    }

    Ok(data)
}

fn validate_service_calibration(
    service: &str,
    cal: &ServiceCalibration,
) -> Result<(), CalibrationError> {
    if !cal.factor.is_finite() || cal.factor < 0.0 {
        return Err(CalibrationError::Validation(format!(
            "service '{service}' has invalid calibration factor: {}",
            cal.factor
        )));
    }
    if !cal.measured_energy_per_op_kwh.is_finite() || cal.measured_energy_per_op_kwh < 0.0 {
        return Err(CalibrationError::Validation(format!(
            "service '{service}' has invalid measured_energy_per_op_kwh: {}",
            cal.measured_energy_per_op_kwh
        )));
    }
    if let Some(energy) = cal.total_energy_kwh
        && (!energy.is_finite() || energy < 0.0)
    {
        return Err(CalibrationError::Validation(format!(
            "service '{service}' has invalid total_energy_kwh: {energy}"
        )));
    }
    if let Some(mean) = cal.mean_weight
        && (!mean.is_finite() || mean <= 0.0)
    {
        return Err(CalibrationError::Validation(format!(
            "service '{service}' has invalid mean_weight: {mean} (must be finite and positive)"
        )));
    }
    Ok(())
}

fn warn_on_extreme_factor(service: &str, cal: &ServiceCalibration) {
    // An entry with `mean_weight` bills its measured energy, not its 2-decimal factor.
    let billed_zero = match cal.mean_weight {
        Some(_) => cal.measured_energy_per_op_kwh == 0.0,
        None => cal.factor == 0.0,
    };
    if billed_zero {
        tracing::warn!(
            service = %service,
            "calibration prices the service at zero energy, it will have zero carbon impact"
        );
    }
    if cal.factor > MAX_PLAUSIBLE_FACTOR {
        tracing::warn!(
            service = %service,
            factor = cal.factor,
            "calibration factor > {MAX_PLAUSIBLE_FACTOR}x default, possible measurement error"
        );
    }
    if cal.factor > 0.0 && cal.factor < MIN_PLAUSIBLE_FACTOR {
        tracing::warn!(
            service = %service,
            factor = cal.factor,
            "calibration factor < {MIN_PLAUSIBLE_FACTOR}x default, possible measurement error"
        );
    }
}

/// Validate calibration results for sanity.
#[must_use]
pub fn validate_results(results: &[CalibrationResult]) -> Vec<String> {
    let mut warnings = Vec::new();
    for r in results {
        if r.factor > MAX_PLAUSIBLE_FACTOR {
            warnings.push(format!(
                "{}: factor {:.1}x is > {MAX_PLAUSIBLE_FACTOR}x default, possible measurement error",
                r.service, r.factor
            ));
        }
        if r.factor > 0.0 && r.factor < MIN_PLAUSIBLE_FACTOR {
            warnings.push(format!(
                "{}: factor {:.1}x is < {MIN_PLAUSIBLE_FACTOR}x default, possible measurement error",
                r.service, r.factor
            ));
        }
        if r.total_ops < MIN_CALIBRATION_OPS {
            warnings.push(format!(
                "service '{}' was calibrated on {} ops, under {MIN_CALIBRATION_OPS} \
                 (judgement threshold): its factor is noisy",
                r.service, r.total_ops
            ));
        }
    }
    warnings
}

/// One warning per set of services carrying an identical energy series
/// (same timestamps and values, at least two rows each). Each factor
/// prices the whole reading, so that host is counted once per service.
#[must_use]
pub fn shared_series_warnings(readings: &[EnergyReading]) -> Vec<String> {
    let mut series: BTreeMap<&str, Vec<(u64, u64)>> = BTreeMap::new();
    for r in readings {
        series
            .entry(&r.service)
            .or_default()
            .push((r.timestamp_ms, r.energy_kwh.to_bits()));
    }
    let mut services_by_series: BTreeMap<Vec<(u64, u64)>, Vec<&str>> = BTreeMap::new();
    for (service, mut rows) in series {
        if rows.len() >= 2 {
            rows.sort_unstable();
            services_by_series.entry(rows).or_default().push(service);
        }
    }
    services_by_series
        .into_values()
        .filter(|services| services.len() > 1)
        .map(|services| {
            format!(
                "{} carry an identical energy series: each factor prices the whole \
                 reading, so that host is counted once per service. Keep the series on \
                 one service or split it before calibrating",
                services.join(", ")
            )
        })
        .collect()
}

// ---------------------------------------------------------------
// Tests
// ---------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::{EventSource, EventType};
    use core::assert_matches;
    use std::sync::Arc;

    fn make_event(service: &str, timestamp: &str) -> SpanEvent {
        SpanEvent {
            timestamp: timestamp.to_string(),
            trace_id: "trace-1".to_string(),
            span_id: "span-1".to_string(),
            parent_span_id: None,
            link_trace_id: None,
            service: Arc::from(service),
            grouping: Vec::new(),
            cloud_region: None,
            event_type: EventType::Sql,
            operation: "SELECT".to_string(),
            target: "SELECT * FROM t".to_string(),
            url_template: None,
            duration_us: 100,
            status_code: None,
            response_size_bytes: None,
            source: EventSource {
                endpoint: "GET /api/test".to_string(),
                method: "test".to_string(),
            },
            code_function: None,
            code_filepath: None,
            code_lineno: None,
            code_namespace: None,
            instrumentation_scopes: Vec::new(),
        }
    }

    // --- Timestamp parsing ---

    #[test]
    fn parse_timestamp_basic() {
        let ms = parse_timestamp_ms("2025-07-10T14:32:01.123Z").unwrap();
        assert!(ms > 0);
    }

    #[test]
    fn parse_timestamp_no_fraction() {
        let ms = parse_timestamp_ms("2025-07-10T14:32:01Z").unwrap();
        assert!(ms > 0);
    }

    #[test]
    fn parse_timestamp_rejects_non_utc() {
        assert!(parse_timestamp_ms("2025-07-10T14:32:01+02:00").is_err());
    }

    #[test]
    fn parse_timestamp_rejects_invalid() {
        assert!(parse_timestamp_ms("not-a-timestamp").is_err());
        assert!(parse_timestamp_ms("").is_err());
    }

    // --- CSV parsing: energy_kwh format ---

    #[test]
    fn parse_csv_energy_format() {
        let csv = "timestamp,service,energy_kwh\n\
                   2025-07-10T14:00:00Z,order-svc,0.0001\n\
                   2025-07-10T14:05:00Z,order-svc,0.0002\n";
        let readings = parse_energy_csv(csv).unwrap();
        assert_eq!(readings.len(), 2);
        assert_eq!(readings[0].service, "order-svc");
        assert!((readings[0].energy_kwh - 0.0001).abs() < 1e-10);
    }

    #[test]
    fn parse_csv_power_format() {
        let csv = "timestamp,service,power_watts\n\
                   2025-07-10T14:00:00Z,svc-a,10.0\n\
                   2025-07-10T14:00:05Z,svc-a,12.0\n";
        let readings = parse_energy_csv(csv).unwrap();
        assert_eq!(readings.len(), 1);
        assert_eq!(readings[0].service, "svc-a");
        // Average power = (10+12)/2 = 11W, interval = 5s
        // Energy = 11 * 5 / 3_600_000 kWh
        let expected = 11.0 * 5.0 / 3_600_000.0;
        assert!((readings[0].energy_kwh - expected).abs() < 1e-15);
    }

    #[test]
    fn parse_csv_with_comments() {
        let csv = "# Energy measurements\n\
                   timestamp,service,energy_kwh\n\
                   # First reading\n\
                   2025-07-10T14:00:00Z,svc-a,0.001\n";
        let readings = parse_energy_csv(csv).unwrap();
        assert_eq!(readings.len(), 1);
    }

    #[test]
    fn parse_csv_empty_data() {
        let csv = "timestamp,service,energy_kwh\n";
        assert_matches!(parse_energy_csv(csv), Err(CalibrationError::EmptyData));
    }

    #[test]
    fn parse_csv_rejects_negative() {
        let csv = "timestamp,service,energy_kwh\n\
                   2025-07-10T14:00:00Z,svc-a,-0.001\n";
        assert_matches!(
            parse_energy_csv(csv),
            Err(CalibrationError::CsvParse { .. })
        );
    }

    #[test]
    fn parse_csv_rejects_bad_header() {
        let csv = "timestamp,service,something\n\
                   2025-07-10T14:00:00Z,svc-a,0.001\n";
        assert_matches!(
            parse_energy_csv(csv),
            Err(CalibrationError::CsvParse { .. })
        );
    }

    #[test]
    fn parse_csv_rejects_malformed_row() {
        let csv = "timestamp,service,energy_kwh\n\
                   2025-07-10T14:00:00Z,svc-a\n";
        assert_matches!(
            parse_energy_csv(csv),
            Err(CalibrationError::CsvParse { .. })
        );
    }

    // --- Calibration computation ---

    #[test]
    fn calibrate_basic() {
        let events = vec![
            // At the opening reading: no counted energy covers it.
            make_event("svc-a", "2025-07-10T14:00:00Z"),
            make_event("svc-a", "2025-07-10T14:00:01Z"),
            make_event("svc-a", "2025-07-10T14:00:02Z"),
            make_event("svc-a", "2025-07-10T14:00:03Z"),
            // At the closing reading: counted.
            make_event("svc-a", "2025-07-10T14:00:05Z"),
        ];
        let readings = vec![
            EnergyReading {
                timestamp_ms: parse_timestamp_ms("2025-07-10T14:00:00Z").unwrap(),
                service: "svc-a".to_string(),
                energy_kwh: 0.000_000_2, // 2e-7
                interval_start_ms: None,
            },
            EnergyReading {
                timestamp_ms: parse_timestamp_ms("2025-07-10T14:00:05Z").unwrap(),
                service: "svc-a".to_string(),
                energy_kwh: 0.000_000_2,
                interval_start_ms: None,
            },
        ];

        let results = calibrate(&events, &readings, false).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].service, "svc-a");
        assert_eq!(results[0].total_ops, 4);
        // The first energy_kwh row opens the window and is not counted.
        let expected_energy = 0.000_000_2;
        assert!((results[0].total_energy_kwh - expected_energy).abs() < 1e-15);
        let expected_per_op = expected_energy / 4.0;
        assert!((results[0].energy_per_op_kwh - expected_per_op).abs() < 1e-15);
        assert!((results[0].factor - (expected_per_op / ENERGY_PER_IO_OP_KWH)).abs() < 1e-10);
    }

    #[test]
    fn calibrate_multiple_services() {
        let events = vec![
            make_event("svc-a", "2025-07-10T14:00:01Z"),
            make_event("svc-a", "2025-07-10T14:00:02Z"),
            make_event("svc-b", "2025-07-10T14:00:01Z"),
        ];
        let t0 = parse_timestamp_ms("2025-07-10T14:00:00Z").unwrap();
        let t5 = parse_timestamp_ms("2025-07-10T14:00:05Z").unwrap();
        let readings = vec![
            reading("svc-a", t0, 0.000_001),
            reading("svc-a", t5, 0.000_001),
            reading("svc-b", t0, 0.000_000_5),
            reading("svc-b", t5, 0.000_000_5),
        ];

        let results = calibrate(&events, &readings, false).unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].service, "svc-a");
        assert_eq!(results[0].total_ops, 2);
        assert_eq!(results[1].service, "svc-b");
        assert_eq!(results[1].total_ops, 1);
    }

    #[test]
    fn calibrate_skips_zero_ops_service() {
        let events = vec![make_event("svc-a", "2025-07-10T14:00:01Z")];
        let t0 = parse_timestamp_ms("2025-07-10T14:00:00Z").unwrap();
        let t5 = parse_timestamp_ms("2025-07-10T14:00:05Z").unwrap();
        // svc-b has readings but no ops in its window.
        let readings = vec![
            reading("svc-a", t0, 0.0001),
            reading("svc-a", t5, 0.0001),
            reading("svc-b", t0, 0.0001),
            reading("svc-b", t5, 0.0001),
        ];

        let results = calibrate(&events, &readings, false).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].service, "svc-a");
    }

    // --- TOML output ---

    #[test]
    fn write_toml_round_trip() {
        let results = vec![CalibrationResult {
            service: "svc-a".to_string(),
            total_ops: 100,
            total_energy_kwh: 0.00001,
            energy_per_op_kwh: 0.000_000_1,
            default_energy_per_op_kwh: ENERGY_PER_IO_OP_KWH,
            factor: 1.0,
            mean_weight: 0.5,
        }];

        let toml_str = write_calibration_toml(&results, "traces.json", "energy.csv", false);
        assert!(toml_str.contains("[calibration]"));
        assert!(toml_str.contains("[calibration.services]"));
        assert!(toml_str.contains("svc-a"));

        // Round-trip: parse the generated TOML back
        let data: CalibrationData = toml::from_str(&toml_str).unwrap();
        assert!(data.calibration.services.contains_key("svc-a"));
        let cal = &data.calibration.services["svc-a"];
        assert!((cal.factor - 1.0).abs() < 0.01);
    }

    // --- Calibration file loading ---

    #[test]
    fn load_calibration_validates_negative_factor() {
        let toml_str = r#"
[calibration]
base_energy_per_io_op_kwh = 0.000_000_1

[calibration.services]
"svc-a" = { factor = -1.0, measured_energy_per_op_kwh = 0.000_000_1 }
"#;
        let tmp = std::env::temp_dir().join("test-cal-negative.toml");
        std::fs::write(&tmp, toml_str).unwrap();
        let result = load_calibration_file(tmp.to_str().unwrap());
        assert_matches!(result, Err(CalibrationError::Validation(_)));
        let _ = std::fs::remove_file(tmp);
    }

    // --- Validation ---

    #[test]
    fn validate_warns_extreme_factors() {
        let results = vec![
            CalibrationResult {
                service: "normal".to_string(),
                total_ops: MIN_CALIBRATION_OPS,
                total_energy_kwh: 0.00001,
                energy_per_op_kwh: ENERGY_PER_IO_OP_KWH,
                default_energy_per_op_kwh: ENERGY_PER_IO_OP_KWH,
                factor: 1.0,
                mean_weight: 0.5,
            },
            CalibrationResult {
                service: "too-high".to_string(),
                total_ops: MIN_CALIBRATION_OPS,
                total_energy_kwh: 0.001,
                energy_per_op_kwh: ENERGY_PER_IO_OP_KWH * 15.0,
                default_energy_per_op_kwh: ENERGY_PER_IO_OP_KWH,
                factor: 15.0,
                mean_weight: 0.5,
            },
            CalibrationResult {
                service: "too-low".to_string(),
                total_ops: MIN_CALIBRATION_OPS,
                total_energy_kwh: 0.000_000_1,
                energy_per_op_kwh: ENERGY_PER_IO_OP_KWH * 0.05,
                default_energy_per_op_kwh: ENERGY_PER_IO_OP_KWH,
                factor: 0.05,
                mean_weight: 0.5,
            },
        ];
        let warnings = validate_results(&results);
        assert_eq!(warnings.len(), 2);
        assert!(warnings[0].contains("too-high"));
        assert!(warnings[1].contains("too-low"));
    }

    fn reading(service: &str, timestamp_ms: u64, energy_kwh: f64) -> EnergyReading {
        EnergyReading {
            timestamp_ms,
            service: service.to_string(),
            energy_kwh,
            interval_start_ms: None,
        }
    }

    #[test]
    fn shared_series_flags_services_with_identical_rows() {
        let readings = vec![
            reading("b", 2000, 0.2),
            reading("a", 1000, 0.1),
            reading("a", 2000, 0.2),
            reading("b", 1000, 0.1),
            reading("c", 1000, 0.1),
            reading("c", 2000, 0.3),
        ];
        let warnings = shared_series_warnings(&readings);
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].starts_with("a, b carry"), "{}", warnings[0]);
    }

    #[test]
    fn shared_series_ignores_a_one_row_coincidence_and_distinct_series() {
        let one_row = vec![reading("a", 1000, 0.1), reading("b", 1000, 0.1)];
        assert_eq!(shared_series_warnings(&one_row), Vec::<String>::new());
        let distinct = vec![
            reading("a", 1000, 0.1),
            reading("a", 2000, 0.2),
            reading("b", 1000, 0.1),
            reading("b", 3000, 0.2),
        ];
        assert_eq!(shared_series_warnings(&distinct), Vec::<String>::new());
    }

    // --- parse_timestamp_ms error branches ---

    #[test]
    fn parse_timestamp_accepts_space_between_date_and_time() {
        // Exercises the space-separator branch of parse_timestamp_ms.
        let ms = parse_timestamp_ms("2025-07-10 14:32:01Z").unwrap();
        let t_form = parse_timestamp_ms("2025-07-10T14:32:01Z").unwrap();
        assert_eq!(ms, t_form);
    }

    #[test]
    fn parse_timestamp_rejects_missing_t_and_space() {
        let err = parse_timestamp_ms("2025-07-1014:32:01Z").unwrap_err();
        assert!(err.contains("'T' or space"));
    }

    #[test]
    fn parse_timestamp_rejects_wrong_date_format() {
        let err = parse_timestamp_ms("2025-07T14:32:01Z").unwrap_err();
        assert!(err.contains("YYYY-MM-DD"));
    }

    #[test]
    fn parse_timestamp_rejects_non_numeric_year_month_day() {
        assert!(
            parse_timestamp_ms("abcd-07-10T14:32:01Z")
                .unwrap_err()
                .contains("year")
        );
        assert!(
            parse_timestamp_ms("2025-ab-10T14:32:01Z")
                .unwrap_err()
                .contains("month")
        );
        assert!(
            parse_timestamp_ms("2025-07-abT14:32:01Z")
                .unwrap_err()
                .contains("day")
        );
    }

    #[test]
    fn parse_timestamp_rejects_pre_1970_year() {
        let err = parse_timestamp_ms("1969-12-31T23:59:59Z").unwrap_err();
        assert!(err.contains("1970"));
    }

    #[test]
    fn parse_timestamp_rejects_month_day_out_of_range() {
        assert!(
            parse_timestamp_ms("2025-13-01T00:00:00Z")
                .unwrap_err()
                .contains("out of range")
        );
        assert!(
            parse_timestamp_ms("2025-07-32T00:00:00Z")
                .unwrap_err()
                .contains("out of range")
        );
    }

    #[test]
    fn parse_timestamp_rejects_wrong_time_format() {
        let err = parse_timestamp_ms("2025-07-10T14:32Z").unwrap_err();
        assert!(err.contains("HH:MM:SS"));
    }

    #[test]
    fn parse_timestamp_rejects_non_numeric_hours_minutes_seconds() {
        assert!(
            parse_timestamp_ms("2025-07-10Tab:32:01Z")
                .unwrap_err()
                .contains("hours")
        );
        assert!(
            parse_timestamp_ms("2025-07-10T14:ab:01Z")
                .unwrap_err()
                .contains("minutes")
        );
        assert!(
            parse_timestamp_ms("2025-07-10T14:32:abZ")
                .unwrap_err()
                .contains("seconds")
        );
    }

    #[test]
    fn parse_timestamp_rejects_time_out_of_range() {
        let err = parse_timestamp_ms("2025-07-10T25:00:00Z").unwrap_err();
        assert!(err.contains("out of range"));
    }

    #[test]
    fn parse_timestamp_accepts_1_digit_fractional_seconds() {
        // Exercises the `1 => ... * 100` branch of the fractional parser.
        let ms_1 = parse_timestamp_ms("2025-07-10T14:32:01.5Z").unwrap();
        let ms_base = parse_timestamp_ms("2025-07-10T14:32:01Z").unwrap();
        assert_eq!(ms_1 - ms_base, 500);
    }

    #[test]
    fn parse_timestamp_accepts_2_digit_fractional_seconds() {
        // Exercises the `2 => ... * 10` branch.
        let ms_2 = parse_timestamp_ms("2025-07-10T14:32:01.25Z").unwrap();
        let ms_base = parse_timestamp_ms("2025-07-10T14:32:01Z").unwrap();
        assert_eq!(ms_2 - ms_base, 250);
    }

    #[test]
    fn parse_timestamp_truncates_sub_millisecond_fractional_seconds() {
        // Exercises the `_ => frac[..3].parse()` branch for 4+ digits.
        let ms = parse_timestamp_ms("2025-07-10T14:32:01.123456Z").unwrap();
        let ms_base = parse_timestamp_ms("2025-07-10T14:32:01Z").unwrap();
        assert_eq!(ms - ms_base, 123);
    }

    #[test]
    fn parse_timestamp_rejects_non_numeric_fractional_seconds() {
        let err = parse_timestamp_ms("2025-07-10T14:32:01.abZ").unwrap_err();
        assert!(err.contains("fractional"));
    }

    // --- parse_energy_csv error branches ---

    #[test]
    fn parse_energy_csv_reports_invalid_timestamp_with_line_number() {
        let csv = "timestamp,service,energy_kwh\n\
                   not-a-timestamp,svc-a,0.001\n";
        let err = parse_energy_csv(csv).unwrap_err();
        match err {
            CalibrationError::TimestampParse { line, value, .. } => {
                assert_eq!(line, 2);
                assert_eq!(value, "not-a-timestamp");
            }
            other => panic!("expected TimestampParse, got {other:?}"),
        }
    }

    #[test]
    fn parse_energy_csv_reports_invalid_numeric_value_with_line_number() {
        let csv = "timestamp,service,energy_kwh\n\
                   2025-07-10T14:00:00Z,svc-a,not-a-number\n";
        let err = parse_energy_csv(csv).unwrap_err();
        match err {
            CalibrationError::CsvParse { line, reason } => {
                assert_eq!(line, 2);
                assert!(reason.contains("not-a-number"));
            }
            other => panic!("expected CsvParse, got {other:?}"),
        }
    }

    #[test]
    fn parse_energy_csv_power_watts_empty_after_conversion_returns_empty_data() {
        // A single power reading cannot be converted (needs a pair).
        // After conversion, the result is empty, so parsing returns EmptyData.
        let csv = "timestamp,service,power_watts\n\
                   2025-07-10T14:00:00Z,svc-a,12.5\n";
        let err = parse_energy_csv(csv).unwrap_err();
        assert_matches!(err, CalibrationError::EmptyData);
    }

    // --- calibrate() error branches ---

    #[test]
    fn calibrate_rejects_empty_readings() {
        let events = vec![make_event("svc-a", "2025-07-10T14:00:00Z")];
        let err = calibrate(&events, &[], false).unwrap_err();
        assert_matches!(err, CalibrationError::EmptyData);
    }

    #[test]
    fn calibrate_skips_events_with_unparsable_timestamp() {
        // The trace event has a garbage timestamp, so calibrate() must skip
        // it silently via the `let Ok(ts) = ... else continue` path and
        // still produce a valid result for the other events.
        let mut bad_event = make_event("svc-a", "2025-07-10T14:00:05Z");
        bad_event.timestamp = "not-a-timestamp".to_string();
        let events = vec![bad_event, make_event("svc-a", "2025-07-10T14:00:05Z")];
        let readings = vec![
            EnergyReading {
                timestamp_ms: parse_timestamp_ms("2025-07-10T14:00:00Z").unwrap(),
                service: "svc-a".to_string(),
                energy_kwh: 0.000_000_2,
                interval_start_ms: None,
            },
            EnergyReading {
                timestamp_ms: parse_timestamp_ms("2025-07-10T14:00:10Z").unwrap(),
                service: "svc-a".to_string(),
                energy_kwh: 0.000_000_2,
                interval_start_ms: None,
            },
        ];
        let results = calibrate(&events, &readings, false).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].total_ops, 1, "bad-timestamp event was skipped");
    }

    // --- load_calibration_file error branches ---

    #[test]
    fn load_calibration_file_rejects_missing_file() {
        let err = load_calibration_file("/tmp/does-not-exist-abc123.toml").unwrap_err();
        assert_matches!(err, CalibrationError::Io(_));
    }

    /// Write `contents` to a fresh file inside a `tempfile::TempDir` and
    /// return the owned dir + path. The dir is auto-cleaned on drop, and
    /// the path is unique per test invocation, avoiding symlink TOCTOU
    /// and parallel-run collisions from predictable `/tmp/...` names.
    fn write_temp_toml(filename: &str, contents: &str) -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().expect("tempdir creation");
        let path = dir.path().join(filename);
        std::fs::write(&path, contents).unwrap();
        (dir, path)
    }

    #[test]
    fn load_calibration_file_rejects_malformed_toml() {
        let (_dir, path) = write_temp_toml("malformed.toml", "not = valid [toml");
        let err = load_calibration_file(path.to_str().unwrap()).unwrap_err();
        assert_matches!(err, CalibrationError::TomlParse(_));
    }

    #[test]
    fn load_calibration_file_rejects_negative_factor() {
        let (_dir, path) = write_temp_toml(
            "neg.toml",
            r#"
[calibration]
base_energy_per_io_op_kwh = 0.0000001

[calibration.services]
"svc-a" = { factor = -1.0, measured_energy_per_op_kwh = 0.0000001 }
"#,
        );
        let err = load_calibration_file(path.to_str().unwrap()).unwrap_err();
        assert_matches!(err, CalibrationError::Validation(_));
    }

    #[test]
    fn load_calibration_file_rejects_nonfinite_measured_energy() {
        let (_dir, path) = write_temp_toml(
            "inf.toml",
            r#"
[calibration]
base_energy_per_io_op_kwh = 0.0000001

[calibration.services]
"svc-a" = { factor = 1.0, measured_energy_per_op_kwh = nan }
"#,
        );
        let err = load_calibration_file(path.to_str().unwrap()).unwrap_err();
        assert_matches!(err, CalibrationError::Validation(_));
    }

    #[test]
    fn load_calibration_file_accepts_extreme_factors_with_warning() {
        // Factors 0.0, > 10, < 0.1 all emit warnings but load successfully.
        // This exercises the three `tracing::warn!` branches in load_calibration_file.
        let (_dir, path) = write_temp_toml(
            "warn.toml",
            r#"
[calibration]
base_energy_per_io_op_kwh = 0.0000001

[calibration.services]
"zero" = { factor = 0.0, measured_energy_per_op_kwh = 0.0 }
"too-high" = { factor = 15.0, measured_energy_per_op_kwh = 0.0000015 }
"too-low" = { factor = 0.05, measured_energy_per_op_kwh = 0.000000005 }
"normal" = { factor = 1.0, measured_energy_per_op_kwh = 0.0000001 }
"#,
        );
        let data = load_calibration_file(path.to_str().unwrap()).unwrap();
        assert_eq!(data.calibration.services.len(), 4);
    }

    // --- Weighted calibration over the same interval ---

    #[test]
    fn calibration_counts_ops_over_the_same_interval_as_the_energy() {
        let csv = "timestamp,service,power_watts\n\
                   2026-01-01T00:00:00Z,svc,100\n\
                   2026-01-01T00:00:10Z,svc,100\n\
                   2026-01-01T00:00:20Z,svc,100\n";
        let readings = parse_energy_csv(csv).unwrap();
        let events: Vec<_> = (0..20)
            .map(|i| make_event("svc", &format!("2026-01-01T00:00:{i:02}.500Z")))
            .collect();
        let r = &calibrate(&events, &readings, false).unwrap()[0];
        assert_eq!(r.total_ops, 20); // the old global window started at 10 s and kept 10
        assert!((r.total_energy_kwh - 100.0 * 20.0 / 3_600_000.0).abs() < 1e-15);
    }

    #[test]
    fn energy_rows_open_the_window_with_their_first_row() {
        let csv = "timestamp,service,energy_kwh\n\
                   2026-01-01T00:00:00Z,svc,0.001\n\
                   2026-01-01T00:00:10Z,svc,0.001\n\
                   2026-01-01T00:00:20Z,svc,0.001\n";
        let readings = parse_energy_csv(csv).unwrap();
        let events: Vec<_> = (0..20)
            .map(|i| make_event("svc", &format!("2026-01-01T00:00:{i:02}.500Z")))
            .collect();
        let r = &calibrate(&events, &readings, false).unwrap()[0];
        assert!((r.total_energy_kwh - 0.002).abs() < 1e-15);
        assert_eq!(r.total_ops, 20);
    }

    #[test]
    fn a_single_energy_row_leaves_no_energy_to_count() {
        let readings = vec![reading("svc", 1_000, 0.001)];
        let events = vec![make_event("svc", "1970-01-01T00:00:01Z")];
        assert!(calibrate(&events, &readings, false).unwrap().is_empty());
    }

    #[test]
    fn each_service_keeps_its_own_window() {
        let t = |s: &str| parse_timestamp_ms(s).unwrap();
        let readings = vec![
            reading("early", t("2026-01-01T00:00:00Z"), 0.001),
            reading("early", t("2026-01-01T00:00:10Z"), 0.001),
            reading("late", t("2026-01-01T00:01:00Z"), 0.001),
            reading("late", t("2026-01-01T00:01:10Z"), 0.001),
        ];
        let events = vec![
            make_event("early", "2026-01-01T00:00:05Z"),
            make_event("early", "2026-01-01T00:01:05Z"), // outside early's window
            make_event("late", "2026-01-01T00:00:05Z"),  // outside late's window
            make_event("late", "2026-01-01T00:01:05Z"),
        ];
        let results = calibrate(&events, &readings, false).unwrap();
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|r| r.total_ops == 1));
    }

    /// 1000 SELECT ops (weight 0.5) between two `power_watts` rows framing
    /// 2e-4 kWh, calibrated with weights on or off.
    fn select_only_result(weights: bool) -> CalibrationResult {
        let csv = "timestamp,service,power_watts\n\
                   2026-01-01T00:00:00Z,svc,72\n\
                   2026-01-01T00:00:10Z,svc,72\n";
        let readings = parse_energy_csv(csv).unwrap();
        let events: Vec<_> = (0..1000)
            .map(|_| make_event("svc", "2026-01-01T00:00:05Z"))
            .collect();
        calibrate(&events, &readings, weights).unwrap().remove(0)
    }

    fn calibration_data(
        service: &str,
        factor: f64,
        measured: f64,
        mean_weight: Option<f64>,
    ) -> CalibrationData {
        let entry = ServiceCalibration {
            factor,
            measured_energy_per_op_kwh: measured,
            total_ops: None,
            total_energy_kwh: None,
            mean_weight,
        };
        CalibrationData {
            calibration: CalibrationSection {
                base_energy_per_io_op_kwh: ENERGY_PER_IO_OP_KWH,
                per_operation_coefficients: None,
                services: HashMap::from([(service.to_string(), entry)]),
            },
        }
    }

    #[test]
    fn weighted_factor_restores_the_measured_energy_of_a_select_only_service() {
        // 1000 SELECT ops (weight 0.5) over a 2e-4 kWh reading: 2e-7 kWh per op.
        let r = select_only_result(true);
        assert_eq!(r.total_ops, 1000);
        assert!((r.mean_weight - 0.5).abs() < 1e-12);
        assert!((r.factor - 4.0).abs() < 1e-9); // 2e-7 / (1e-7 × 0.5)
    }

    #[test]
    fn flat_factor_when_weights_are_off() {
        let r = select_only_result(false);
        assert!((r.factor - 2.0).abs() < 1e-9);
        assert!((r.mean_weight - 0.5).abs() < 1e-12); // recorded either way
    }

    #[test]
    fn validate_warns_under_the_minimum_ops() {
        let mut r = select_only_result(true);
        r.total_ops = 999;
        let warnings = validate_results(&[r]);
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("999") && w.contains("1000"))
        );
    }

    #[test]
    fn validate_is_quiet_at_the_minimum_ops() {
        assert_eq!(
            validate_results(&[select_only_result(true)]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn calibration_toml_round_trips_the_new_fields() {
        let toml = write_calibration_toml(&[select_only_result(true)], "t.json", "e.csv", true);
        let data: CalibrationData = toml::from_str(&toml).unwrap();
        assert_eq!(data.calibration.per_operation_coefficients, Some(true));
        let s = &data.calibration.services["svc"];
        assert_eq!(s.total_ops, Some(1000));
        assert!((s.total_energy_kwh.unwrap() - 2e-4).abs() < 1e-9);
        assert!((s.mean_weight.unwrap() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn old_file_without_mean_weight_prices_the_flat_proxy() {
        // Deliberately inconsistent pair (measured 5e-7 is not 2.0 x the
        // base 1e-7): the rule is ENERGY_PER_IO_OP_KWH x factor, with weights
        // on or off, and the measured figure is not read.
        let data = calibration_data("svc", 2.0, 5e-7, None);
        let flat = Some(ENERGY_PER_IO_OP_KWH * 2.0);
        assert_eq!(data.proxy_energy_kwh("svc", 0.5, true), flat);
        assert_eq!(data.proxy_energy_kwh("svc", 1.5, false), flat);
        assert_eq!(data.proxy_energy_kwh("other", 0.5, true), None);
    }

    #[test]
    fn a_shuffled_energy_csv_opens_its_window_with_the_earliest_row() {
        // Rows out of file order: the 00:00:00 row opens the window and is
        // not counted, whichever line it sits on.
        let csv = "timestamp,service,energy_kwh\n\
                   2026-01-01T00:00:20Z,svc,0.004\n\
                   2026-01-01T00:00:00Z,svc,0.001\n\
                   2026-01-01T00:00:10Z,svc,0.002\n";
        let readings = parse_energy_csv(csv).unwrap();
        let events: Vec<_> = (0..20)
            .map(|i| make_event("svc", &format!("2026-01-01T00:00:{i:02}.500Z")))
            .collect();
        let r = &calibrate(&events, &readings, false).unwrap()[0];
        assert!((r.total_energy_kwh - 0.006).abs() < 1e-15);
        assert_eq!(r.total_ops, 20);
    }

    #[test]
    fn small_per_op_energies_keep_their_significant_digits_in_the_file() {
        let mut r = select_only_result(true);
        r.energy_per_op_kwh = 3.141_593e-9;
        r.total_energy_kwh = 3.141_593e-6;
        let toml = write_calibration_toml(&[r], "t.json", "e.csv", true);
        let (_dir, path) = write_temp_toml("digits.toml", &toml);
        let data = load_calibration_file(path.to_str().unwrap()).unwrap();
        let s = &data.calibration.services["svc"];
        assert!((s.measured_energy_per_op_kwh / 3.141_593e-9 - 1.0).abs() < 1e-6);
        assert!((s.total_energy_kwh.unwrap() / 3.141_593e-6 - 1.0).abs() < 1e-6);
    }

    #[test]
    fn new_file_restores_the_measured_energy_with_weights() {
        let data = calibration_data("svc", 4.0, 2e-7, Some(0.5));
        assert!((data.proxy_energy_kwh("svc", 0.5, true).unwrap() - 2e-7).abs() < 1e-18);
        assert!((data.proxy_energy_kwh("svc", 1.5, true).unwrap() - 6e-7).abs() < 1e-18);
        assert!((data.proxy_energy_kwh("svc", 1.5, false).unwrap() - 2e-7).abs() < 1e-18);
    }

    #[test]
    fn load_calibration_file_rejects_a_non_positive_mean_weight() {
        for bad in ["0.0", "-1.0", "nan"] {
            let (_dir, path) = write_temp_toml(
                "mw.toml",
                &format!(
                    "[calibration]\n\
                     base_energy_per_io_op_kwh = 0.0000001\n\
                     \n\
                     [calibration.services]\n\
                     \"svc\" = {{ factor = 1.0, measured_energy_per_op_kwh = 0.0000001, \
                     mean_weight = {bad} }}\n"
                ),
            );
            let err = load_calibration_file(path.to_str().unwrap()).unwrap_err();
            assert_matches!(err, CalibrationError::Validation(_), "mean_weight = {bad}");
        }
    }

    #[test]
    fn load_calibration_file_rejects_an_invalid_total_energy() {
        for bad in ["-0.5", "nan"] {
            let (_dir, path) = write_temp_toml(
                "te.toml",
                &format!(
                    "[calibration]\n\
                     base_energy_per_io_op_kwh = 0.0000001\n\
                     \n\
                     [calibration.services]\n\
                     \"svc\" = {{ factor = 1.0, measured_energy_per_op_kwh = 0.0000001, \
                     total_energy_kwh = {bad} }}\n"
                ),
            );
            let err = load_calibration_file(path.to_str().unwrap()).unwrap_err();
            assert_matches!(
                err,
                CalibrationError::Validation(_),
                "total_energy_kwh = {bad}"
            );
        }
    }

    #[test]
    fn load_calibration_file_reads_the_new_fields() {
        let (_dir, path) = write_temp_toml(
            "new.toml",
            "[calibration]\n\
             base_energy_per_io_op_kwh = 0.0000001\n\
             per_operation_coefficients = true\n\
             \n\
             [calibration.services]\n\
             \"svc\" = { factor = 4.0, measured_energy_per_op_kwh = 0.0000002, \
             total_ops = 1000, total_energy_kwh = 0.0002, mean_weight = 0.5 }\n",
        );
        let data = load_calibration_file(path.to_str().unwrap()).unwrap();
        assert_eq!(data.calibration.per_operation_coefficients, Some(true));
        assert_eq!(data.calibration.services["svc"].mean_weight, Some(0.5));
    }
}
