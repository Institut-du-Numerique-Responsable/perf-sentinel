//! Report stage: outputs analysis results.
//!
//! # Deserialization invariant (baseline round-trip)
//!
//! The full [`Report`] tree derives `Deserialize` so `perf-sentinel
//! report --before <baseline.json>` can feed a stored baseline back in.
//! Every saved baseline from a past release must keep parsing after a
//! minor version bump, so the following rule is mandatory:
//!
//! **New fields added to `Report`, `Analysis`, `GreenSummary`,
//! `QualityGate`, `Finding`, `Pattern`, `TopOffender`, `CarbonReport`,
//! `CarbonEstimate`, `RegionBreakdown` or any nested type must be
//! either `Option<T>` or carry `#[serde(default)]` with a sensible
//! `Default` impl.** A required field added to any of these types
//! breaks every stored baseline and every downstream consumer that
//! deserializes via the same JSON.
//!
//! Removed fields should stay in the struct for at least one minor
//! version with `#[serde(default)]` so incoming JSON from the previous
//! version does not fail on unknown-field attempts to re-read them.
//!
//! We do NOT add `#[serde(deny_unknown_fields)]`, so a typo like
//! `findigs:` silently deserializes as the default (empty vec).
//! Production pipelines that care should validate baseline shapes
//! upstream.

#[cfg(feature = "card")]
pub mod card;
pub mod embedded;
pub mod html;
pub mod interpret;
pub mod json;
pub mod metrics;
pub mod periodic;
pub mod sarif;
pub mod warnings;

pub use self::embedded::{EmbeddedSpan, EmbeddedTrace};
pub use self::warnings::Warning;

use crate::correlate::Trace;
use crate::detect::Finding;
use crate::detect::correlate_cross::CrossTraceCorrelation;
use crate::report::interpret::InterpretationLevel;
use crate::score::carbon::{CO2_MODEL_CAL_SUFFIX, CarbonReport, RegionBreakdown, ScoringConfig};
use crate::score::host_static::HostPlacement;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// Read `detection_config` without ever failing the enclosing report: a
/// shape this binary cannot parse becomes `None`.
fn lenient_detection_config<'de, D>(
    deserializer: D,
) -> Result<Option<crate::detect::DetectConfig>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).ok())
}

/// A complete analysis report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub analysis: Analysis,
    pub findings: Vec<Finding>,
    pub green_summary: GreenSummary,
    pub quality_gate: QualityGate,
    /// Raw I/O operation count per `(service, endpoint)`. Populated by
    /// the pipeline regardless of `[green] enabled`, so the `diff`
    /// subcommand works even with green scoring off. Sorted by `service`
    /// then `endpoint` for deterministic JSON output. Empty when no
    /// traces were analyzed.
    ///
    /// Lives on `Report` rather than on `GreenSummary` because it is a
    /// raw telemetry counter, not a green metric.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub per_endpoint_io_ops: Vec<PerEndpointIoOps>,
    /// Cross-trace temporal correlations produced by the daemon's
    /// correlator. Always empty in the batch pipeline (the correlator
    /// runs over a rolling window that batch mode does not maintain).
    /// The HTML dashboard's Correlations tab lights up when this field
    /// is non-empty, i.e. when a daemon-produced Report is fed into
    /// `perf-sentinel report --input <daemon.json>`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub correlations: Vec<CrossTraceCorrelation>,
    /// Masked spans for the findings' traces, so a report that travels
    /// without its input still draws a span tree. Populated by the
    /// daemon's `/api/export/report` and by the backend-query subcommands
    /// (`tempo`, `jaeger-query`), whose JSON is rendered later without its
    /// input. Empty on file-input batch runs, where the HTML sink reads the
    /// traces it was handed directly. Additive via `skip_serializing_if`,
    /// so archived reports stay byte-identical.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub embedded_traces: Vec<EmbeddedTrace>,
    /// Snapshot- or analysis-level warnings surfaced to consumers. The
    /// daemon's `/api/export/report` cold-start path populates this with
    /// `"daemon has not yet processed any events"` so consumers can
    /// distinguish "daemon is empty" from "daemon emitted zero findings"
    /// without resorting to a 5xx HTTP status. Empty in CLI batch
    /// output. Additive on pre-0.5.16 baselines via `skip_serializing_if`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    /// Structured snapshot warnings (0.5.19+). Coexists with the legacy
    /// `warnings: Vec<String>` field. Each entry carries a stable
    /// `kind` (suitable for alerting / aggregation) and a
    /// human-readable `message`. Renderers prefer this field when
    /// non-empty, fall back to `warnings` otherwise. Additive on
    /// pre-0.5.19 baselines via `skip_serializing_if`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warning_details: Vec<Warning>,
    /// Findings filtered out by the user's acknowledgments file
    /// (`.perf-sentinel-acknowledgments.toml`), paired with the matching
    /// ack metadata. Cleared from the wire payload by default. The CLI
    /// only retains it when `--show-acknowledged` is set, so audit output
    /// stays opt-in. Additive on pre-0.5.17 baselines via `serde(default)`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acknowledged_findings: Vec<AcknowledgedFinding>,
    /// `CARGO_PKG_VERSION` of the binary that wrote this report. Empty
    /// on reports written by binaries that predate this field.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub binary_version: String,
    /// Avoidable energy/carbon tiers (operator + canonical threshold), set
    /// only by the daemon archive path (the periodic aggregator reads them).
    /// `None` in batch and live outputs. Additive via `serde(default)`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disclosure_waste: Option<DisclosureWaste>,
    /// The `[detection]` thresholds the producing run detected with, so
    /// consumers can state values, not only key names. Absent on
    /// pre-0.9.25 baselines, and on any baseline whose shape this binary
    /// cannot read: the field is informational, so a renamed threshold or
    /// an unknown enum variant degrades to `None` rather than failing the
    /// whole report parse. Half-read thresholds would be worse than none
    /// because consumers display them as the values that produced the
    /// findings.
    #[serde(default, deserialize_with = "lenient_detection_config")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detection_config: Option<crate::detect::DetectConfig>,
}

/// A finding paired with the acknowledgment that suppressed it.
///
/// Surfaced under [`Report::acknowledged_findings`] when the operator
/// asks for `--show-acknowledged`. The CLI clears this vector from the
/// emitted payload otherwise so the default audit trail is opt-in.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcknowledgedFinding {
    pub finding: Finding,
    pub acknowledgment: crate::acknowledgments::Acknowledgment,
}

/// Avoidable energy/carbon at one N+1 threshold, archived per window.
/// `avoidable_kwh`/`avoidable_gco2` are the energy/carbon shares of the
/// avoidable I/O ops. The aggregator sums these and derives ratio/efficiency
/// into the period-aggregate `periodic::schema::WasteTier` (gCO₂ converted
/// to kg there). `avoidable_gco2_low` and `avoidable_gco2_high` bound
/// `avoidable_gco2` under the uncertainty model of the window's carbon
/// report. They are `None` when the window has no such bounds, and on
/// archives that predate them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AvoidableTier {
    pub n_plus_one_threshold: u32,
    pub avoidable_io_ops: usize,
    pub avoidable_kwh: f64,
    pub avoidable_gco2: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avoidable_gco2_low: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avoidable_gco2_high: Option<f64>,
}

/// The two avoidable tiers archived with a daemon window: `canonical` at the
/// binary-pinned threshold (the operator's N+1 threshold cannot lower it),
/// `operational` at the operator's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DisclosureWaste {
    pub canonical: AvoidableTier,
    pub operational: AvoidableTier,
    /// Database waste for the window, both tiers. `None` when the
    /// window produced no [`DatabaseWaste`] figure. Absent on archives
    /// predating the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub database: Option<DisclosureDbWaste>,
    /// Messaging waste for the window, both tiers. `None` when the
    /// window produced no messaging figure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub messaging: Option<DisclosureMsgWaste>,
}

/// Window database waste at both thresholds. The canonical figure uses
/// the same measured or estimated energy with the SQL ratio recomputed
/// at the binary-pinned N+1 threshold, so the published number cannot
/// be shrunk by raising the operator threshold.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DisclosureDbWaste {
    /// Window energy of the database figure: the database host energy on
    /// the measured, modeled and declared paths, the application-side
    /// share of the SQL spans on the estimated path.
    pub energy_kwh: f64,
    /// Provenance tag of that energy: `alumet_rapl` for a reading of the
    /// database cgroup, `cloud_specpower` for declared hosts priced from
    /// their `cpu_query`, `database_specpower` or `broker_specpower` for a
    /// declared ceiling, `estimated` for the application-side share of the
    /// SQL spans, already inside the totals.
    pub model: String,
    pub operational_waste_kwh: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operational_waste_gco2: Option<f64>,
    pub canonical_waste_kwh: f64,
    /// Total carbon of the subsystem for the window, not just its waste.
    /// `None` when the window energy had no carbon conversion. On the
    /// measured path this is host carbon, inside the totals when
    /// `in_totals` is set and beside them otherwise. On the estimated
    /// path it is a share of the services' own carbon, already inside
    /// the totals, so never add it to them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy_gco2: Option<f64>,
    /// Window `energy_gco2` scaled by the canonical SQL ratio. `None`
    /// when the window energy had no carbon conversion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canonical_waste_gco2: Option<f64>,
    /// Copied from the window figure: its host energy and carbon are
    /// inside the report totals. Omitted when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_totals: bool,
    /// Copied from the window figure: where the declared or measured
    /// hosts run. Omitted on the estimated path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<HostPlacement>,
}

/// Window messaging waste at both thresholds. Wire-identical to the
/// database block, so one struct serves both fields and the two can never
/// drift (same reasoning as `MessagingWasteAggregate`).
pub type DisclosureMsgWaste = DisclosureDbWaste;

/// Analysis metadata.
/// `#[non_exhaustive]` so a future field stays a minor bump rather than
/// a breaking change: external crates cannot construct it with a
/// struct literal, only read it or deserialize into it.
#[non_exhaustive]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Analysis {
    pub duration_ms: u64,
    pub events_processed: usize,
    pub traces_analyzed: usize,
    /// Batch OTLP ingest tally: spans received vs filtered before the
    /// pipeline ran. `None` when the input was not OTLP (native, Jaeger,
    /// Zipkin carry no per-reason classification yet) or on reports from
    /// versions predating the field. Without it a thin report cannot be
    /// told apart from unusable instrumentation, see
    /// `docs/LIMITATIONS.md` "Instrumentation quality bounds findings".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ingest: Option<IngestStats>,
}

/// Span-level ingest tally embedded in [`Analysis`], the batch-report
/// mirror of the daemon's `perf_sentinel_otlp_spans_*` Prometheus pair.
/// Field names follow the stable `reason` label values of
/// `perf_sentinel_otlp_spans_filtered_total` (see `docs/METRICS.md`).
/// `#[non_exhaustive]` so a future field stays a minor bump rather than
/// a breaking change: external crates cannot construct it with a
/// struct literal, only read it or deserialize into it.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct IngestStats {
    /// Every span present in the input, before any filtering.
    pub spans_received: u64,
    /// Spans that produced no event at all. Excludes the merged
    /// PHP-style split spans: their statement is kept inside another
    /// event, so counting them as dropped would overstate the loss on
    /// every surface. They stay visible under
    /// `filtered_merged_db_span`.
    pub spans_filtered: u64,
    pub filtered_not_io: u64,
    pub filtered_missing_db_statement: u64,
    pub filtered_missing_http_url: u64,
    pub filtered_non_sql_datastore: u64,
    pub filtered_merged_db_span: u64,
    /// Worst analyzable share across the I/O kinds that were seen, each
    /// computed as retained over retained plus its attribute-gap drops.
    /// `None` when no kind reached
    /// [`crate::ingest::otlp::MIN_RATIO_SAMPLE`] spans, too small a
    /// sample to judge. Semantics owned by
    /// [`crate::ingest::otlp::SpanConversionStats::usable_span_ratio`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usable_span_ratio: Option<f64>,
}

impl From<crate::ingest::otlp::SpanConversionStats> for IngestStats {
    fn from(stats: crate::ingest::otlp::SpanConversionStats) -> Self {
        Self {
            spans_received: stats.received,
            spans_filtered: stats
                .received
                .saturating_sub(stats.retained() + stats.filtered_merged_db_span),
            filtered_not_io: stats.filtered_not_io,
            filtered_missing_db_statement: stats.filtered_missing_db_statement,
            filtered_missing_http_url: stats.filtered_missing_http_url,
            filtered_non_sql_datastore: stats.filtered_non_sql_datastore,
            filtered_merged_db_span: stats.filtered_merged_db_span,
            usable_span_ratio: stats.usable_span_ratio(),
        }
    }
}

/// `GreenOps` summary of I/O waste.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GreenSummary {
    pub total_io_ops: usize,
    pub avoidable_io_ops: usize,
    /// SQL share of `total_io_ops`. Together with `avoidable_sql_io_ops`
    /// this lets operators apply the SQL-only waste ratio to a measured
    /// database energy reading (e.g. Alumet on the database cgroup).
    /// `0` on baselines from versions before this field existed.
    #[serde(default)]
    pub total_sql_io_ops: usize,
    /// SQL share of `avoidable_io_ops`, same dedup semantics restricted
    /// to the SQL finding types (`n_plus_one_sql`, `redundant_sql`).
    /// `0` on baselines from versions before this field existed.
    #[serde(default)]
    pub avoidable_sql_io_ops: usize,
    /// Messaging share of `total_io_ops`, same construction as the SQL pair.
    /// `0` on baselines predating the field.
    #[serde(default)]
    pub total_messaging_io_ops: usize,
    /// Messaging share of `avoidable_io_ops`, restricted to
    /// `n_plus_one_messaging`. `0` on baselines predating the field.
    #[serde(default)]
    pub avoidable_messaging_io_ops: usize,
    /// Region-resolved I/O ops (`total_io_ops` minus the unknown bucket): the
    /// denominator behind `co2.avoidable`. In-process only (`serde(skip)`),
    /// read by the daemon to rescale avoidable at the canonical threshold.
    #[serde(skip)]
    pub accounted_io_ops: usize,
    /// The share of `avoidable_io_ops` whose spans resolved a region: the
    /// numerator `co2.avoidable` and [`Self::avoidable_energy_kwh`] pair with
    /// `accounted_io_ops`. `avoidable_io_ops` itself stays a count of every
    /// avoidable call. In-process only, like its denominator.
    #[serde(skip)]
    pub accounted_avoidable_io_ops: usize,
    /// The `(trace, service)` pairs with a span outside every region, so the
    /// canonical disclosure tier leaves their avoidable ops out the same way.
    /// In-process only, empty when every span resolved a region, or none did.
    #[serde(skip)]
    pub unaccounted_spans: crate::score::UnaccountedSpans,
    /// Split of `avoidable_io_ops` per `(service, grouping)`, from the
    /// same dedup pass. The grouping is the finding's effective one
    /// (`""` when its span carried none): a finding whose spans come
    /// from several services charges every service's share under that
    /// one grouping, because `Pattern.occurrences_by_service` carries no
    /// grouping and its shape is pinned by the v1 report schema. The split
    /// is exact: the detectors key their groups on the grouping identity,
    /// so every span of a finding carries it.
    /// In-process only (`serde(skip)`), read by the daemon for
    /// `perf_sentinel_service_avoidable_io_ops_total`. Ordered so cap
    /// admission does not depend on hash order.
    #[serde(skip)]
    pub avoidable_per_service: BTreeMap<(String, String), usize>,
    /// I/O ops of the analysed traces per `(service, grouping)`, from
    /// the same span pass as `total_io_ops` (sums to it). In-process
    /// only, read by the daemon for
    /// `perf_sentinel_service_analyzed_io_ops_total`.
    #[serde(skip)]
    pub analyzed_per_service: BTreeMap<(String, String), usize>,
    pub io_waste_ratio: f64,
    /// Classification band for `io_waste_ratio`
    /// (`healthy` / `moderate` / `high` / `critical`).
    ///
    /// Computed by [`InterpretationLevel::for_waste_ratio`]. The enum
    /// values are stable across versions, the thresholds behind them
    /// are versioned with the binary. See the [`interpret`] module for
    /// the stability contract.
    pub io_waste_ratio_band: InterpretationLevel,
    pub top_offenders: Vec<TopOffender>,
    /// Structured CO₂ report. Includes low and high bounds derived term by
    /// term, SCI v1.0 methodology tags, and operational + embodied terms.
    /// `None` when green scoring is disabled or when no events were analyzed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub co2: Option<CarbonReport>,
    /// Per-region operational CO₂ breakdown sorted by `co2_gco2` descending.
    /// Empty when green scoring is disabled or no events were analyzed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub regions: Vec<RegionBreakdown>,
    /// Network transport CO₂ (gCO₂eq). Present when at least one
    /// cross-region HTTP call carried response size data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transport_gco2: Option<f64>,
    /// Settings that shaped the carbon numbers: the applied coefficients
    /// on every run, plus the Electricity Maps dimensions when that API
    /// is configured (read `electricity_maps` before naming it, presence
    /// alone does not imply it). Surfaced for Scope 2 audit trails so
    /// reporters can verify which model produced the numbers without
    /// reading the operator's TOML config. `None` when green scoring is
    /// off. Additive on pre-0.5.12 baselines via `skip_serializing_if`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scoring_config: Option<ScoringConfig>,
    /// Total energy consumed by the workload during the scoring window
    /// in kWh, runtime-attributed: the sum of the per-service energy
    /// (measured when service-level measurement is available, the
    /// operational proxy `total_io_ops × ENERGY_PER_IO_OP_KWH` when not),
    /// plus the database and broker host energy of the waste figures
    /// flagged `in_totals`. [`GreenSummary::application_energy_kwh`] gives
    /// the per-service part alone. `0.0` on pre-carbon-attribution
    /// baselines via `serde(default)`.
    #[serde(default)]
    pub energy_kwh: f64,
    /// Energy model used to compute `energy_kwh`. One of
    /// `"alumet_rapl"`, `"scaphandre_rapl"`, `"kepler_ebpf"`,
    /// `"redfish_bmc"`, `"cloud_specpower"`, `"io_proxy_v3"`,
    /// `"io_proxy_v2"`, `"io_proxy_v1"`, with optional `+cal` suffix
    /// when per-service calibration factors are active. Reflects the
    /// highest-fidelity model observed in the window (not weighted by
    /// energy consumption). Empty string on pre-carbon-attribution
    /// baselines.
    #[serde(default)]
    pub energy_model: String,
    /// Whether operator calibration factors rescaled the I/O-modeled
    /// energy of any span in the window. Carried apart from the `+cal`
    /// suffix, which `energy_model` drops as soon as a measured or
    /// real-time source is active. Omitted when false, absent on older
    /// reports.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub energy_calibrated: bool,
    /// Operational carbon per service in kgCO2eq. Excludes the embodied
    /// term (which stays in `co2.total` only) and the transport term.
    /// Built at scoring time using the runtime-resolved
    /// `service → region` mapping and the per-region grid intensity
    /// (Electricity Maps real-time when available). Sum is
    /// approximately `co2.operational_gco2 / 1000.0` up to
    /// floating-point rounding. Empty on pre-carbon-attribution baselines.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub per_service_carbon_kgco2eq: BTreeMap<String, f64>,
    /// Operational energy per service in kWh. Built at scoring time
    /// using the runtime-resolved energy entries (Scaphandre per-process
    /// RAPL when available, cloud `SPECpower` interpolation otherwise,
    /// proxy fallback). Holds no database or broker host energy, so its
    /// sum is approximately `energy_kwh` minus the in-total host energy
    /// ([`GreenSummary::application_energy_kwh`]) up to floating-point
    /// rounding. Empty on pre-carbon-attribution baselines.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub per_service_energy_kwh: BTreeMap<String, f64>,
    /// Per-service region attribution snapshot at scoring time. Surfaces
    /// the `service → region` mapping that produced the per-service
    /// carbon, using `"unknown"` for services that could not be resolved
    /// to a region. Empty on pre-carbon-attribution baselines.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub per_service_region: BTreeMap<String, String>,
    /// Per-service energy model tag. Same value set as `energy_model`
    /// (window-level), per-service this time so auditors can verify which
    /// services benefited from Alumet, Scaphandre, Kepler, Redfish, or
    /// cloud `SPECpower` during this window. Presence of any measured tag
    /// (`"alumet_rapl"`, `"scaphandre_rapl"`, `"kepler_ebpf"`,
    /// `"redfish_bmc"`, `"cloud_specpower"`) indicates that at least one span of the
    /// service hit a measured energy source, not that 100% of the
    /// service's spans were measured.
    /// Read together with `per_service_measured_ratio` for the share of
    /// spans that benefited from the measured model. Services without any
    /// measured span inherit the window-level proxy tag. The `+cal` suffix
    /// on that inherited tag reflects window-wide calibration state, not
    /// whether a calibration factor applied to this specific service.
    /// Empty on pre-per-service-model baselines.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub per_service_energy_model: BTreeMap<String, String>,
    /// Fraction of spans whose energy was resolved by a measured backend
    /// (versus proxy fallback) per service, in `[0.0,
    /// 1.0]`. `1.0` means every span had measured energy, `0.0` means
    /// the service fell back to proxy entirely. The measurement covers the
    /// service's own host only, never its database or broker. Pair with
    /// `per_service_energy_model` to assess fidelity. The aggregator
    /// surfaces a simple arithmetic mean of these per-window ratios
    /// under `aggregate.per_service_measured_ratio`, not a span-weighted
    /// average. Empty on pre-per-service-ratio baselines.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub per_service_measured_ratio: BTreeMap<String, f64>,
    /// Database waste figure, on every run, in one of four forms that
    /// `model` names. Measured (`alumet_rapl`): the energy of the declared
    /// `[green.alumet.database]` cgroup when a reading landed (daemon).
    /// Modeled (`cloud_specpower`): the `[green.database_static]` hosts
    /// priced from their `cpu_query` (daemon). Declared
    /// (`database_specpower`): the `[green.database_static]` ceiling
    /// (daemon). All three are host energy counted inside `energy_kwh`
    /// and `co2.total` (as `co2.database_gco2`) once their carbon
    /// converts, which `in_totals` records. Without a carbon conversion
    /// they stay beside them.
    /// Estimated (`estimated`): the application-side share of the
    /// window's SQL spans, the energy the span scoring gave the emitting
    /// services, already inside `energy_kwh`/`co2` and never added to
    /// them again. Published in the disclosure as the separate
    /// `aggregate.database_waste` block (`docs/METHODOLOGY.md`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub database_waste: Option<DatabaseWaste>,
    /// Messaging twin of `database_waste`. Measured (`alumet_rapl`),
    /// modeled (`cloud_specpower`) or declared (`broker_specpower`): broker
    /// host energy inside the
    /// totals (as `co2.messaging_gco2`) once its carbon converts, beside
    /// them otherwise, `in_totals` says which. Estimated: the
    /// application-side share of the window's publish spans, already
    /// inside the totals. `None` when a configured broker source (Alumet
    /// or `[green.broker_static]`) delivered no reading, or when the
    /// window has no publish energy or ops.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub messaging_waste: Option<MessagingWaste>,
}

/// `model` value on the estimated [`DatabaseWaste`] and [`MessagingWaste`]
/// path: the figure is the application-side share of the SQL or publish
/// spans, the energy the span scoring gave the emitting services, already
/// inside the report totals. It is not a reading of the database or the
/// broker host. The host paths carry `alumet_rapl`, `cloud_specpower` or
/// a declared `*_specpower` ceiling tag instead.
pub const DB_WASTE_MODEL_ESTIMATED: &str = "estimated";

/// Provenance tag of a broker figure built from a declared cluster and
/// the embedded `SPECpower` table, distinct from `cloud_specpower`,
/// which means a CPU scrape rather than a declaration.
pub const BROKER_WASTE_MODEL_SPECPOWER: &str = "broker_specpower";

/// Provenance tag of a database figure built from a declared cluster
/// and the embedded `SPECpower` table, the database twin of
/// [`BROKER_WASTE_MODEL_SPECPOWER`].
pub const DB_WASTE_MODEL_SPECPOWER: &str = "database_specpower";

/// Whether a waste model tag names a declared ceiling (database or
/// broker) rather than a reading or the estimated share.
#[must_use]
pub fn is_declared_model(model: &str) -> bool {
    model == DB_WASTE_MODEL_SPECPOWER || model == BROKER_WASTE_MODEL_SPECPOWER
}

/// Where a database or broker waste figure sits against the report
/// totals, for the text report, the monitor and the HTML dashboard
/// (`wasteScope` mirrors it): host energy counted in them, the estimated
/// application-side share already within them, or a host figure left
/// outside (no carbon conversion, or a window archived before host
/// energy entered the totals).
#[must_use]
pub fn waste_scope_label(model: &str, in_totals: bool) -> &'static str {
    if in_totals {
        "host energy, in the report totals"
    } else if model == DB_WASTE_MODEL_ESTIMATED {
        "application-side share, within the report totals"
    } else {
        "outside these totals"
    }
}

/// Why a window has no database waste figure, for the text report and
/// the TUI (the HTML dashboard words its muted card the same way).
pub const DATABASE_WASTE_ABSENT: &str = "not available: no SQL activity this window, or no database reading yet, see [green.database_static] or [green.alumet.database]";

/// Broker twin of [`DATABASE_WASTE_ABSENT`].
pub const MESSAGING_WASTE_ABSENT: &str = "not available: no broker publish spans this window, or no broker reading yet, see [green.broker_static] or [green.alumet.broker]";

/// Database window energy × the SQL-only waste ratio. On the measured,
/// modeled and declared paths the host energy is inside the report totals when
/// `in_totals` is set, beside them otherwise. On the estimated path it
/// is already a share of them, never added again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DatabaseWaste {
    /// Window energy in kWh. Measured path: the database cgroup (CPU
    /// share only). Modeled path: the `SPECpower` envelope at the hosts'
    /// CPU. Declared path: the `nodes × P_max` ceiling. Estimated path:
    /// the application-side share of the window's SQL spans.
    pub energy_kwh: f64,
    /// `energy_kwh × sql_waste_ratio`.
    pub waste_kwh: f64,
    /// `waste_kwh` × declared region intensity × PUE. `None` without a
    /// declared or known region.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waste_gco2: Option<f64>,
    /// gCO₂ of the whole `energy_kwh` (region-resolved population on
    /// the estimated path). Ratio-independent base the disclosure's
    /// canonical tier rescales from, so an operator threshold cannot
    /// zero the canonical carbon figure. `None` without a conversion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy_gco2: Option<f64>,
    /// Effective region of the database host (`GreenConfig::host_region`:
    /// a declared region, else `[green] default_region`). `None` on the
    /// estimated path (no database was declared).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// `avoidable_sql_io_ops / total_sql_io_ops`, in `[0, 1]`. On the
    /// estimated path, the same ratio over the region-resolved SQL spans.
    pub sql_waste_ratio: f64,
    /// Provenance tag: `alumet_rapl` when the energy is measured on the
    /// declared database cgroup, `cloud_specpower` for declared hosts
    /// priced from their `cpu_query`, `database_specpower` for a declared
    /// cluster's ceiling, otherwise `estimated` for the application-side share of
    /// the window's SQL spans. Empty on baselines predating the field.
    #[serde(default)]
    pub model: String,
    /// The host energy and carbon of this figure are inside the report
    /// totals (`energy_kwh`, `co2.total`, `co2.database_gco2`). Never set on
    /// the estimated path, which is already a share of them. Omitted
    /// when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_totals: bool,
    /// Where the hosts behind a measured or declared figure run, from
    /// the operator's declaration. `None` on the estimated path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<HostPlacement>,
}

/// Messaging avoidable energy for the window, the twin of
/// [`DatabaseWaste`], inside the report totals under the same rule
/// (`in_totals`). Which way it errs depends on `model`, since the four
/// sources do not agree: `alumet_rapl` reads CPU only and so
/// under-counts, `cloud_specpower` follows the load on an envelope
/// without storage or network, `broker_specpower` bounds the declared vCPUs at full
/// load without storage or network, `estimated` is the application-side
/// share of the publish spans, already inside the totals, and holds no
/// broker host energy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessagingWaste {
    /// Window energy: the broker host when measured, modeled or declared,
    /// the application-side share of the publish spans when estimated.
    pub energy_kwh: f64,
    /// `energy_kwh` × `messaging_waste_ratio`.
    pub waste_kwh: f64,
    /// `waste_kwh` converted with the declared region intensity × PUE.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waste_gco2: Option<f64>,
    /// gCO₂ of the whole `energy_kwh`, the ratio-independent base the
    /// disclosure's canonical tier rescales from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy_gco2: Option<f64>,
    /// Effective region of the broker hosts (`GreenConfig::host_region`).
    /// `None` on the estimated path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// `avoidable_messaging_io_ops / total_messaging_io_ops`, in `[0, 1]`.
    /// On the estimated path, the same ratio over the region-resolved
    /// publish spans.
    pub messaging_waste_ratio: f64,
    /// Provenance: `alumet_rapl` measured on the declared cgroup,
    /// `cloud_specpower` for declared hosts priced from their `cpu_query`,
    /// `broker_specpower` for a declared cluster's ceiling, `estimated` for the
    /// application-side share of the window's publish spans.
    #[serde(default)]
    pub model: String,
    /// The host energy and carbon of this figure are inside the report
    /// totals (`energy_kwh`, `co2.total`, `co2.messaging_gco2`). Never set on
    /// the estimated path, which is already a share of them. Omitted
    /// when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_totals: bool,
    /// Where the hosts behind a measured or declared figure run, from
    /// the operator's declaration. `None` on the estimated path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<HostPlacement>,
}

/// Raw I/O operation count for a single `(service, endpoint)` pair.
///
/// Stable JSON shape: field names will not be renamed or removed in a
/// minor release. The `(service, endpoint)` pair is the
/// primary key so the same endpoint path served by two different
/// services produces two distinct entries (microservices commonly share
/// generic paths like `/health`, `/metrics`, `/api/users`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerEndpointIoOps {
    pub service: String,
    pub endpoint: String,
    pub io_ops: usize,
}

/// Single-pass per-endpoint I/O op counter. Returns the counts sorted by
/// `(service, endpoint)` for deterministic output. O(N) over the total
/// span count.
///
/// Used by the pipeline to populate `Report.per_endpoint_io_ops` when
/// green scoring is **disabled**. When green scoring is enabled,
/// [`crate::score::score_green`] returns the same data as part of its
/// own single-pass span iteration, so this helper is not called and the
/// hot path stays a single O(N) walk.
#[must_use]
pub fn compute_per_endpoint_io_ops(traces: &[Trace]) -> Vec<PerEndpointIoOps> {
    // BTreeMap so the Vec comes out sorted by key without a sort pass.
    let mut counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for trace in traces {
        for span in &trace.spans {
            let key = (
                span.event.service.as_ref(),
                span.event.source.endpoint.as_str(),
            );
            *counts.entry(key).or_insert(0) += 1;
        }
    }
    counts
        .into_iter()
        .map(|((service, endpoint), io_ops)| PerEndpointIoOps {
            service: service.to_string(),
            endpoint: endpoint.to_string(),
            io_ops,
        })
        .collect()
}

impl GreenSummary {
    /// Create a `GreenSummary` with only `total_io_ops` set (green scoring disabled).
    #[must_use]
    pub fn disabled(total_io_ops: usize) -> Self {
        Self {
            total_io_ops,
            avoidable_io_ops: 0,
            total_sql_io_ops: 0,
            avoidable_sql_io_ops: 0,
            total_messaging_io_ops: 0,
            avoidable_messaging_io_ops: 0,
            accounted_io_ops: total_io_ops,
            accounted_avoidable_io_ops: 0,
            unaccounted_spans: crate::score::UnaccountedSpans::new(),
            avoidable_per_service: BTreeMap::new(),
            analyzed_per_service: BTreeMap::new(),
            io_waste_ratio: 0.0,
            io_waste_ratio_band: InterpretationLevel::Healthy,
            top_offenders: vec![],
            co2: None,
            regions: vec![],
            transport_gco2: None,
            scoring_config: None,
            energy_kwh: 0.0,
            energy_model: String::new(),
            energy_calibrated: false,
            per_service_carbon_kgco2eq: BTreeMap::new(),
            per_service_energy_kwh: BTreeMap::new(),
            per_service_region: BTreeMap::new(),
            per_service_energy_model: BTreeMap::new(),
            per_service_measured_ratio: BTreeMap::new(),
            database_waste: None,
            messaging_waste: None,
        }
    }

    /// The database figure when its host energy is inside the totals.
    #[must_use]
    pub fn database_in_totals(&self) -> Option<&DatabaseWaste> {
        self.database_waste.as_ref().filter(|w| w.in_totals)
    }

    /// The broker figure when its host energy is inside the totals.
    #[must_use]
    pub fn messaging_in_totals(&self) -> Option<&MessagingWaste> {
        self.messaging_waste.as_ref().filter(|w| w.in_totals)
    }

    /// Database and broker host kWh counted inside `energy_kwh`.
    #[must_use]
    pub fn host_energy_in_totals_kwh(&self) -> f64 {
        self.database_in_totals().map_or(0.0, |w| w.energy_kwh)
            + self.messaging_in_totals().map_or(0.0, |w| w.energy_kwh)
    }

    /// `energy_kwh` without the in-total host energy: the applications'
    /// own share, floored at 0 against rounding.
    #[must_use]
    pub fn application_energy_kwh(&self) -> f64 {
        (self.energy_kwh - self.host_energy_in_totals_kwh()).max(0.0)
    }

    /// Avoidable energy: the application energy priced at the avoidable
    /// share of the accounted I/O ops, plus the waste of the in-total
    /// database and broker hosts. The operational tier of a disclosure, and
    /// what `perf_sentinel_scored_avoidable_energy_kwh_total` sums.
    #[must_use]
    pub fn avoidable_energy_kwh(&self) -> f64 {
        crate::score::avoidable_share(
            self.application_energy_kwh(),
            self.accounted_avoidable_io_ops,
            self.accounted_io_ops,
        ) + self.database_in_totals().map_or(0.0, |w| w.waste_kwh)
            + self.messaging_in_totals().map_or(0.0, |w| w.waste_kwh)
    }

    /// Scored carbon: the regions' operational gCO₂ plus the in-total
    /// database and broker host terms. Embodied and transport stay out.
    /// Reads the host terms without their `in_totals` flag: it relies on
    /// the producer setting `co2.database_gco2` and `co2.messaging_gco2`
    /// exactly when the matching figure is in the totals.
    #[must_use]
    pub fn scored_carbon_gco2(&self) -> f64 {
        let operational: f64 = self.regions.iter().map(|r| r.co2_gco2).sum();
        let hosts = self.co2.as_ref().map_or(0.0, |c| {
            c.database_gco2.unwrap_or(0.0) + c.messaging_gco2.unwrap_or(0.0)
        });
        operational + hosts
    }

    /// Plain-text source of `energy_kwh` for display: `"source <tags>"`,
    /// `"modeled from I/O counts"`, ... `None` when no energy was computed.
    ///
    /// A service counts as covered once its measured ratio is above zero.
    /// Never reads `energy_model` as the source: on Electricity Maps
    /// daemons it holds an intensity tag, and `io_proxy_vN` names the
    /// intensity tier. The HTML dashboard's `energySourceLabel` mirrors
    /// these rules and strings.
    ///
    /// Each subsystem whose host energy is inside `energy_kwh` adds a
    /// `" · plus database hosts, <tag>"` (or broker) suffix.
    #[must_use]
    pub fn energy_source_label(&self) -> Option<String> {
        if self.energy_kwh.is_nan() || self.energy_kwh <= 0.0 {
            return None;
        }
        let mut label = self.application_source_label();
        for (noun, model, _) in self.hosts_in_totals() {
            let tag = display_tag(model).unwrap_or("unknown");
            let _ = write!(label, " \u{b7} plus {noun}, {tag}");
        }
        Some(label)
    }

    /// `energy_kwh` split into its terms, `"applications A kWh + database
    /// hosts D kWh + broker hosts B kWh"`, the host terms only when inside
    /// the totals. `None` when no host energy is in them. The HTML
    /// dashboard's `energySplitLabel` mirrors it.
    #[must_use]
    pub fn energy_split_label(&self) -> Option<String> {
        let hosts = self.hosts_in_totals();
        if hosts.is_empty() {
            return None;
        }
        let mut label = format!(
            "applications {} kWh",
            fmt_kwh(self.application_energy_kwh())
        );
        for (noun, _, kwh) in hosts {
            let _ = write!(label, " + {noun} {} kWh", fmt_kwh(kwh));
        }
        Some(label)
    }

    /// The host models inside the total, `" + database hosts <tag>"` then
    /// `" + broker hosts <tag>"`, to append after `co2.total.model`, which
    /// names the application part only. Empty when no host is in the
    /// totals. Tags pass [`display_tag`] (else `unknown`), so the result is
    /// safe on a terminal and in HTML.
    #[must_use]
    pub fn host_model_suffix(&self) -> String {
        let mut suffix = String::new();
        for (noun, model, _) in self.hosts_in_totals() {
            let tag = display_tag(model).unwrap_or("unknown");
            let _ = write!(suffix, " + {noun} {tag}");
        }
        suffix
    }

    /// `(noun, model, kWh)` of each host figure inside the totals, database
    /// first.
    fn hosts_in_totals(&self) -> Vec<(&'static str, &str, f64)> {
        let db = self
            .database_in_totals()
            .map(|w| ("database hosts", w.model.as_str(), w.energy_kwh));
        let mw = self
            .messaging_in_totals()
            .map(|w| ("broker hosts", w.model.as_str(), w.energy_kwh));
        db.into_iter().chain(mw).collect()
    }

    /// The application part of [`Self::energy_source_label`], for a
    /// window with energy.
    fn application_source_label(&self) -> String {
        let ratios = &self.per_service_measured_ratio;
        let covered: Vec<&String> = ratios
            .iter()
            .filter(|(_, r)| **r > 0.0)
            .map(|(svc, _)| svc)
            .collect();
        // Calibration rescales the I/O model, so it qualifies the modeled
        // part of the label. The flag survives a measured window tag, the
        // `+cal` suffix covers reports written before it existed.
        let calibrated = self.energy_calibrated
            || std::iter::once(&self.energy_model)
                .chain(self.per_service_energy_model.values())
                .any(|m| m.ends_with(CO2_MODEL_CAL_SUFFIX));
        let calibrated = if calibrated { " \u{b7} calibrated" } else { "" };
        if covered.is_empty() {
            return format!("modeled from I/O counts{calibrated}");
        }
        let tags: BTreeSet<&str> = covered
            .iter()
            .filter_map(|svc| self.per_service_energy_model.get(*svc))
            .filter_map(|tag| display_tag(tag))
            .collect();
        let tags = if tags.is_empty() {
            "unknown".to_string()
        } else {
            tags.into_iter().collect::<Vec<_>>().join(", ")
        };
        if ratios.values().all(|r| *r >= 1.0) {
            return format!("source {tags}");
        }
        format!(
            "source {tags} on {} of {} services \u{b7} rest modeled from I/O counts{calibrated}",
            covered.len(),
            ratios.len()
        )
    }

    /// Energy source of one service for display: its tag, through the
    /// same gate as [`Self::energy_source_label`], once any of its
    /// operations is measured (`unknown` when the tag fails the gate),
    /// `None` when it is modeled from I/O counts.
    #[must_use]
    pub fn service_energy_source(&self, service: &str) -> Option<&str> {
        let covered = self
            .per_service_measured_ratio
            .get(service)
            .is_some_and(|r| *r > 0.0);
        if !covered {
            return None;
        }
        Some(
            self.per_service_energy_model
                .get(service)
                .and_then(|tag| display_tag(tag))
                .unwrap_or("unknown"),
        )
    }
}

/// kWh for a label: six decimals, scientific below 1e-5 so a tiny host
/// term never reads as zero (the CLI's `fmt_tiny` rule).
fn fmt_kwh(v: f64) -> String {
    // Normalize negative zero so a floored term never renders "-0.000000".
    let v = if v == 0.0 { 0.0 } else { v };
    if v == 0.0 || v >= 1e-5 {
        format!("{v:.6}")
    } else {
        format!("{v:.3e}")
    }
}

/// A per-service energy tag without its `+cal` suffix, or `None` when it
/// is not a short `[A-Za-z0-9_+-]` token (hostile `--input`, bidi bytes).
#[must_use]
pub fn display_tag(tag: &str) -> Option<&str> {
    let tag = tag.strip_suffix(CO2_MODEL_CAL_SUFFIX).unwrap_or(tag);
    let valid = (1..=64).contains(&tag.len())
        && tag
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'+' | b'-'));
    valid.then_some(tag)
}

/// A top offender endpoint ranked by I/O Intensity Score.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TopOffender {
    pub endpoint: String,
    pub service: String,
    pub io_intensity_score: f64,
    /// Classification band for `io_intensity_score`. Stable enum values
    /// across versions, thresholds versioned with the binary. See the
    /// [`interpret`] module for the stability contract.
    pub io_intensity_band: InterpretationLevel,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub co2_grams: Option<f64>,
}

/// Quality gate result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityGate {
    pub passed: bool,
    pub rules: Vec<QualityRule>,
}

/// A single quality gate rule check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityRule {
    pub rule: String,
    pub threshold: f64,
    pub actual: f64,
    pub passed: bool,
}

/// Trait for report output sinks.
pub trait ReportSink {
    type Error: std::error::Error;

    /// # Errors
    ///
    /// Returns an error if the report cannot be written to the output sink.
    fn emit(&self, report: &Report) -> Result<(), Self::Error>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score::carbon::CarbonEstimate;

    #[test]
    fn an_archived_tier_from_before_the_bounds_reads_none() {
        let tier: AvoidableTier = serde_json::from_str(
            r#"{"n_plus_one_threshold":5,"avoidable_io_ops":3,"avoidable_kwh":0.1,"avoidable_gco2":2.0}"#,
        )
        .unwrap();
        assert_eq!(
            (tier.avoidable_gco2_low, tier.avoidable_gco2_high),
            (None, None)
        );
        // None is not written back, so an old archive round-trips unchanged.
        let json = serde_json::to_string(&tier).unwrap();
        assert!(!json.contains("avoidable_gco2_low"), "{json}");
        assert!(!json.contains("avoidable_gco2_high"), "{json}");
    }

    #[test]
    fn green_summary_pre_0512_baseline_loads_without_scoring_config() {
        // Hand-crafted JSON shaped like a pre-0.5.12 baseline (no
        // scoring_config field). The Option must default to None so
        // `report --before <old.json>` still works.
        let json = r#"{
            "total_io_ops": 0,
            "avoidable_io_ops": 0,
            "io_waste_ratio": 0.0,
            "io_waste_ratio_band": "healthy",
            "top_offenders": []
        }"#;
        let summary: GreenSummary = serde_json::from_str(json).expect("backward-compat parse");
        assert!(summary.scoring_config.is_none());
    }

    #[test]
    fn green_summary_disabled_factory_has_no_scoring_config() {
        let summary = GreenSummary::disabled(0);
        assert!(summary.scoring_config.is_none());
    }

    #[test]
    fn green_summary_skips_scoring_config_when_none() {
        let summary = GreenSummary::disabled(42);
        let json = serde_json::to_string(&summary).unwrap();
        assert!(
            !json.contains("scoring_config"),
            "scoring_config should be skipped when None, got: {json}"
        );
    }

    fn minimal_report_json_without_warning_details() -> String {
        // Shaped like a 0.5.18 Report (no warning_details key): the field
        // must default to empty so a pre-0.5.19 baseline replayed via
        // `report --before <old.json>` still parses cleanly.
        r#"{
            "analysis": {"duration_ms": 0, "events_processed": 0, "traces_analyzed": 0},
            "findings": [],
            "green_summary": {
                "total_io_ops": 0,
                "avoidable_io_ops": 0,
                "io_waste_ratio": 0.0,
                "io_waste_ratio_band": "healthy",
                "top_offenders": []
            },
            "quality_gate": {"passed": true, "rules": []},
            "warnings": ["legacy warning text"]
        }"#
        .to_string()
    }

    #[test]
    fn report_warning_details_default_empty_when_absent() {
        let report: Report =
            serde_json::from_str(&minimal_report_json_without_warning_details()).expect("parse");
        assert_eq!(report.warning_details, []);
    }

    #[test]
    fn report_legacy_warnings_field_still_parses() {
        let report: Report =
            serde_json::from_str(&minimal_report_json_without_warning_details()).expect("parse");
        assert_eq!(report.warnings, vec!["legacy warning text".to_string()]);
        assert_eq!(report.warning_details, []);
    }

    #[test]
    fn report_warning_details_skipped_in_serialize_when_empty() {
        let report = crate::test_helpers::empty_report();
        let json = serde_json::to_string(&report).expect("serialize");
        assert!(
            !json.contains("warning_details"),
            "warning_details should be skipped when empty, got: {json}"
        );
    }

    #[test]
    fn report_warning_details_serialized_when_present() {
        let mut report = crate::test_helpers::empty_report();
        report.warning_details = vec![
            Warning::new("cold_start", "msg one"),
            Warning::new("ingestion_drops", "msg two"),
        ];
        let json = serde_json::to_string(&report).expect("serialize");
        let parsed: serde_json::Value = serde_json::from_str(&json).expect("parse");
        let array = parsed
            .get("warning_details")
            .and_then(|v| v.as_array())
            .expect("warning_details array");
        assert_eq!(array.len(), 2);
        assert_eq!(array[0]["kind"], "cold_start");
        assert_eq!(array[1]["kind"], "ingestion_drops");
    }

    #[test]
    fn green_summary_roundtrip_with_new_carbon_attribution_fields() {
        let mut per_service_carbon = BTreeMap::new();
        per_service_carbon.insert("checkout".to_string(), 0.42);
        per_service_carbon.insert("catalog".to_string(), 0.11);
        let mut per_service_energy = BTreeMap::new();
        per_service_energy.insert("checkout".to_string(), 0.0021);
        per_service_energy.insert("catalog".to_string(), 0.0005);
        let mut per_service_region = BTreeMap::new();
        per_service_region.insert("checkout".to_string(), "eu-west-3".to_string());
        per_service_region.insert("catalog".to_string(), "unknown".to_string());
        let mut per_service_energy_model = BTreeMap::new();
        per_service_energy_model.insert("checkout".to_string(), "scaphandre_rapl".to_string());
        per_service_energy_model.insert("catalog".to_string(), "io_proxy_v3+cal".to_string());
        let mut per_service_measured_ratio = BTreeMap::new();
        per_service_measured_ratio.insert("checkout".to_string(), 0.75);
        per_service_measured_ratio.insert("catalog".to_string(), 0.0);

        let summary = GreenSummary {
            energy_kwh: 0.0026,
            energy_model: "scaphandre_rapl+cal".to_string(),
            energy_calibrated: true,
            per_service_carbon_kgco2eq: per_service_carbon.clone(),
            per_service_energy_kwh: per_service_energy.clone(),
            per_service_region: per_service_region.clone(),
            per_service_energy_model: per_service_energy_model.clone(),
            per_service_measured_ratio: per_service_measured_ratio.clone(),
            ..GreenSummary::disabled(0)
        };
        let json = serde_json::to_string(&summary).expect("serialize");
        let parsed: GreenSummary = serde_json::from_str(&json).expect("deserialize");

        assert!((parsed.energy_kwh - 0.0026).abs() < 1e-12);
        assert_eq!(parsed.energy_model, "scaphandre_rapl+cal");
        assert!(parsed.energy_calibrated);
        assert_eq!(parsed.per_service_carbon_kgco2eq, per_service_carbon);
        assert_eq!(parsed.per_service_energy_kwh, per_service_energy);
        assert_eq!(parsed.per_service_region, per_service_region);
        assert_eq!(parsed.per_service_energy_model, per_service_energy_model);
        assert_eq!(
            parsed.per_service_measured_ratio,
            per_service_measured_ratio
        );
    }

    #[test]
    fn green_summary_legacy_baseline_deserializes_with_default_carbon_attribution() {
        // A pre-carbon-attribution archive line carries `GreenSummary`
        // without `energy_kwh`, `energy_model`, or the per_service_*
        // maps. Deserialization must fill them with the documented
        // defaults so the aggregator can detect the absence and fall
        // back to the proxy path.
        let legacy = serde_json::json!({
            "total_io_ops": 100,
            "avoidable_io_ops": 5,
            "io_waste_ratio": 0.05,
            "io_waste_ratio_band": "healthy",
            "top_offenders": []
        });
        let parsed: GreenSummary = serde_json::from_value(legacy).expect("deserialize legacy");
        assert!(parsed.energy_kwh.abs() < f64::EPSILON);
        assert_eq!(parsed.energy_model, "");
        assert!(parsed.per_service_carbon_kgco2eq.is_empty());
        assert!(parsed.per_service_energy_kwh.is_empty());
        assert!(parsed.per_service_region.is_empty());
        assert!(parsed.per_service_energy_model.is_empty());
        assert!(parsed.per_service_measured_ratio.is_empty());
        assert!(!parsed.energy_calibrated);
    }

    /// `energy_kwh` 1.0 with the given window tag and `(service, tag, ratio)` rows.
    fn energy_summary(window: &str, rows: &[(&str, &str, f64)]) -> GreenSummary {
        let mut gs = GreenSummary::disabled(0);
        gs.energy_kwh = 1.0;
        gs.energy_model = window.to_string();
        for (svc, tag, ratio) in rows {
            gs.per_service_energy_model
                .insert((*svc).to_string(), (*tag).to_string());
            gs.per_service_measured_ratio
                .insert((*svc).to_string(), *ratio);
        }
        gs
    }

    #[test]
    fn energy_source_label_none_without_energy() {
        let mut gs = energy_summary("io_proxy_v3", &[("a", "io_proxy_v3", 0.0)]);
        gs.energy_kwh = 0.0;
        assert_eq!(gs.energy_source_label(), None);
        gs.energy_kwh = f64::NAN;
        assert_eq!(gs.energy_source_label(), None);
    }

    #[test]
    fn energy_source_label_modeled_without_coverage() {
        let modeled = Some("modeled from I/O counts".to_string());
        assert_eq!(energy_summary("", &[]).energy_source_label(), modeled);
        let proxy = energy_summary(
            "io_proxy_v3",
            &[("a", "io_proxy_v3", 0.0), ("b", "io_proxy_v3", f64::NAN)],
        );
        assert_eq!(proxy.energy_source_label(), modeled);
        let emaps = energy_summary(
            "electricity_maps_api",
            &[("a", "electricity_maps_api", 0.0)],
        );
        let label = emaps.energy_source_label().unwrap();
        assert_eq!(label, "modeled from I/O counts");
        assert!(!label.contains("electricity_maps_api"));
    }

    #[test]
    fn energy_source_label_flags_calibration() {
        let window = energy_summary("io_proxy_v3+cal", &[("a", "io_proxy_v3", 0.0)]);
        let per_service = energy_summary("io_proxy_v3", &[("a", "io_proxy_v3+cal", 0.0)]);
        for gs in [window, per_service] {
            assert_eq!(
                gs.energy_source_label().as_deref(),
                Some("modeled from I/O counts \u{b7} calibrated")
            );
        }
    }

    #[test]
    fn energy_source_label_flags_calibration_behind_a_measured_tag() {
        // A measured window tag drops `+cal` from every tag, only the
        // flag says the modeled rest was calibrated.
        let mut mixed = energy_summary(
            "scaphandre_rapl",
            &[("a", "scaphandre_rapl", 1.0), ("b", "scaphandre_rapl", 0.0)],
        );
        mixed.energy_calibrated = true;
        assert_eq!(
            mixed.energy_source_label().as_deref(),
            Some(
                "source scaphandre_rapl on 1 of 2 services \u{b7} rest modeled from I/O counts \u{b7} calibrated"
            )
        );
        let mut emaps = energy_summary(
            "electricity_maps_api",
            &[("a", "electricity_maps_api", 0.0)],
        );
        emaps.energy_calibrated = true;
        assert_eq!(
            emaps.energy_source_label().as_deref(),
            Some("modeled from I/O counts \u{b7} calibrated")
        );
        let mut full = energy_summary("redfish_bmc", &[("a", "redfish_bmc", 1.0)]);
        full.energy_calibrated = true;
        assert_eq!(
            full.energy_source_label().as_deref(),
            Some("source redfish_bmc")
        );
    }

    #[test]
    fn energy_source_label_partial_coverage() {
        let gs = energy_summary(
            "scaphandre_rapl",
            &[
                ("a", "scaphandre_rapl", 0.5),
                ("b", "io_proxy_v3", 0.0),
                ("c", "io_proxy_v3", 0.0),
            ],
        );
        assert_eq!(
            gs.energy_source_label().as_deref(),
            Some("source scaphandre_rapl on 1 of 3 services \u{b7} rest modeled from I/O counts")
        );
    }

    #[test]
    fn energy_source_label_full_coverage_sorts_and_dedupes() {
        let gs = energy_summary(
            "scaphandre_rapl",
            &[
                ("a", "scaphandre_rapl+cal", 1.0),
                ("b", "kepler_ebpf", 1.0),
                ("c", "scaphandre_rapl", 1.0),
            ],
        );
        assert_eq!(
            gs.energy_source_label().as_deref(),
            Some("source kepler_ebpf, scaphandre_rapl")
        );
    }

    #[test]
    fn service_energy_source_gates_like_the_label() {
        let long = "a".repeat(65);
        let gs = energy_summary(
            "x",
            &[
                ("measured", "scaphandre_rapl", 0.5),
                ("modeled", "electricity_maps_api", 0.0),
                ("hostile", &long, 1.0),
            ],
        );
        assert_eq!(
            gs.service_energy_source("measured"),
            Some("scaphandre_rapl")
        );
        assert_eq!(gs.service_energy_source("modeled"), None);
        assert_eq!(gs.service_energy_source("hostile"), Some("unknown"));
        assert_eq!(gs.service_energy_source("absent"), None);
    }

    #[test]
    fn energy_source_label_drops_hostile_tags() {
        let long = "a".repeat(65);
        let gs = energy_summary(
            "x",
            &[
                ("a", &long, 1.0),
                ("b", "kepler\u{202e}_ebpf", 1.0),
                ("c", "redfish_bmc", 1.0),
            ],
        );
        assert_eq!(
            gs.energy_source_label().as_deref(),
            Some("source redfish_bmc")
        );
        let only_hostile = energy_summary("x", &[("a", &long, 1.0), ("b", "io_proxy_v3", 0.0)]);
        assert_eq!(
            only_hostile.energy_source_label().as_deref(),
            Some("source unknown on 1 of 2 services \u{b7} rest modeled from I/O counts")
        );
    }

    /// A database or broker figure as a pre-in-totals window wrote it.
    const LEGACY_WASTE: &str =
        r#"{"energy_kwh":2.0,"waste_kwh":1.0,"sql_waste_ratio":0.5,"model":"alumet_rapl"}"#;

    fn waste_summary(db_in_totals: bool, msg_in_totals: bool) -> GreenSummary {
        let mut db: DatabaseWaste = serde_json::from_str(LEGACY_WASTE).expect("db figure");
        db.in_totals = db_in_totals;
        db.placement = Some(HostPlacement::Dedicated);
        let mut mw: MessagingWaste = serde_json::from_str(
            r#"{"energy_kwh":0.5,"waste_kwh":0.1,"messaging_waste_ratio":0.2,"model":"broker_specpower"}"#,
        )
        .expect("broker figure");
        mw.in_totals = msg_in_totals;
        let mut gs = GreenSummary::disabled(10);
        gs.energy_kwh = 3.0;
        gs.database_waste = Some(db);
        gs.messaging_waste = Some(mw);
        gs.regions = serde_json::from_value(serde_json::json!([{
            "status": "known", "region": "eu-west-3", "grid_intensity_gco2_kwh": 50.0,
            "pue": 1.1, "io_ops": 10, "co2_gco2": 4.0
        }]))
        .expect("region row");
        gs
    }

    #[test]
    fn window_written_before_the_host_fields_deserializes_with_defaults() {
        let db: DatabaseWaste = serde_json::from_str(LEGACY_WASTE).expect("legacy db");
        assert!(!db.in_totals);
        assert_eq!(db.placement, None);
        let block: DisclosureDbWaste = serde_json::from_str(
            r#"{"energy_kwh":1.0,"model":"estimated","operational_waste_kwh":0.0,"canonical_waste_kwh":0.0}"#,
        )
        .expect("legacy block");
        assert!(!block.in_totals);
        assert_eq!(block.placement, None);
        let co2: CarbonReport = serde_json::from_value(serde_json::json!({
            "total": CarbonEstimate::sci_numerator(1.0),
            "avoidable": CarbonEstimate::operational_ratio(0.0),
            "operational_gco2": 1.0,
            "embodied_gco2": 0.0
        }))
        .expect("legacy co2");
        assert_eq!((co2.database_gco2, co2.messaging_gco2), (None, None));
    }

    #[test]
    fn host_fields_are_skipped_at_their_defaults_and_round_trip_when_set() {
        let db: DatabaseWaste = serde_json::from_str(LEGACY_WASTE).expect("db");
        let json = serde_json::to_value(&db).expect("serialize");
        assert!(json.get("in_totals").is_none() && json.get("placement").is_none());
        let json = serde_json::to_value(DisclosureDbWaste::default()).expect("serialize");
        assert!(json.get("in_totals").is_none() && json.get("placement").is_none());

        let set = waste_summary(true, true);
        let json = serde_json::to_value(&set).expect("serialize");
        assert_eq!(json["database_waste"]["in_totals"], true);
        assert_eq!(json["database_waste"]["placement"], "dedicated");
        let back: GreenSummary = serde_json::from_value(json).expect("round trip");
        assert_eq!(back.database_waste, set.database_waste);
        assert_eq!(back.messaging_waste, set.messaging_waste);

        let mut co2: CarbonReport = serde_json::from_value(serde_json::json!({
            "total": CarbonEstimate::sci_numerator(1.0),
            "avoidable": CarbonEstimate::operational_ratio(0.0),
            "operational_gco2": 1.0,
            "embodied_gco2": 0.0
        }))
        .expect("co2");
        assert!(
            serde_json::to_value(&co2)
                .unwrap()
                .get("database_gco2")
                .is_none()
        );
        co2.database_gco2 = Some(2.5);
        co2.messaging_gco2 = Some(0.5);
        let back: CarbonReport =
            serde_json::from_value(serde_json::to_value(&co2).unwrap()).expect("round trip");
        assert_eq!(back, co2);
    }

    #[test]
    fn in_total_helpers_count_only_flagged_host_figures() {
        let none = waste_summary(false, false);
        assert!(none.database_in_totals().is_none() && none.messaging_in_totals().is_none());
        assert!(none.host_energy_in_totals_kwh().abs() < 1e-12);
        assert!((none.application_energy_kwh() - 3.0).abs() < 1e-12);

        let both = waste_summary(true, true);
        assert!(both.database_in_totals().is_some() && both.messaging_in_totals().is_some());
        assert!((both.host_energy_in_totals_kwh() - 2.5).abs() < 1e-12);
        assert!((both.application_energy_kwh() - 0.5).abs() < 1e-12);

        let db_only = waste_summary(true, false);
        assert!((db_only.application_energy_kwh() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn host_model_suffix_names_each_in_total_host() {
        assert_eq!(waste_summary(false, false).host_model_suffix(), "");
        assert_eq!(
            waste_summary(true, false).host_model_suffix(),
            " + database hosts alumet_rapl"
        );
        assert_eq!(
            waste_summary(true, true).host_model_suffix(),
            " + database hosts alumet_rapl + broker hosts broker_specpower"
        );
        let mut forged = waste_summary(true, false);
        if let Some(w) = forged.database_waste.as_mut() {
            w.model = "x\u{1b}[2J".to_string();
        }
        assert_eq!(forged.host_model_suffix(), " + database hosts unknown");
    }

    #[test]
    fn application_energy_floors_at_zero() {
        let mut gs = waste_summary(true, true);
        gs.energy_kwh = 2.0;
        assert!(gs.application_energy_kwh().abs() < f64::EPSILON);
    }

    #[test]
    fn energy_labels_name_only_in_total_host_terms() {
        // Legacy or carbon-less host figures stay outside: no suffix, no split.
        let none = waste_summary(false, false);
        assert_eq!(
            none.energy_source_label().as_deref(),
            Some("modeled from I/O counts")
        );
        assert_eq!(none.energy_split_label(), None);

        let db_only = waste_summary(true, false);
        assert_eq!(
            db_only.energy_source_label().as_deref(),
            Some("modeled from I/O counts \u{b7} plus database hosts, alumet_rapl")
        );
        assert_eq!(
            db_only.energy_split_label().as_deref(),
            Some("applications 1.000000 kWh + database hosts 2.000000 kWh")
        );

        let mut both = waste_summary(true, true);
        both.messaging_waste.as_mut().unwrap().model = "broker\u{1b}[2J".to_string();
        assert_eq!(
            both.energy_source_label().as_deref(),
            Some(
                "modeled from I/O counts \u{b7} plus database hosts, alumet_rapl \u{b7} plus broker hosts, unknown"
            )
        );
        assert_eq!(
            both.energy_split_label().as_deref(),
            Some(
                "applications 0.500000 kWh + database hosts 2.000000 kWh + broker hosts 0.500000 kWh"
            )
        );

        let broker_only = waste_summary(false, true);
        let split = broker_only.energy_split_label().unwrap();
        assert!(split.starts_with("applications 2.500000 kWh + broker hosts"));
        assert!(!split.contains("database"), "{split}");
    }

    #[test]
    fn split_label_keeps_a_tiny_host_term_visible() {
        let mut gs = waste_summary(true, false);
        gs.database_waste.as_mut().unwrap().energy_kwh = 3e-7;
        assert!(
            gs.energy_split_label()
                .unwrap()
                .ends_with("database hosts 3.000e-7 kWh")
        );
    }

    #[test]
    fn scored_carbon_sums_regions_and_host_terms() {
        let mut gs = waste_summary(true, true);
        assert!(
            (gs.scored_carbon_gco2() - 4.0).abs() < 1e-12,
            "no co2: regions only"
        );
        gs.co2 = Some(
            serde_json::from_value(serde_json::json!({
                "total": CarbonEstimate::sci_numerator(9.0),
                "avoidable": CarbonEstimate::operational_ratio(0.0),
                "operational_gco2": 4.0,
                "embodied_gco2": 3.0,
                "transport_gco2": 1.0,
                "database_gco2": 1.5,
                "messaging_gco2": 0.25
            }))
            .expect("co2"),
        );
        // Embodied and transport stay out.
        assert!((gs.scored_carbon_gco2() - 5.75).abs() < 1e-12);
    }
}
