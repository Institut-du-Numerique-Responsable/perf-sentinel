//! Collect-all validator for an `intent = "official"`
//! [`PeriodicReport`]. `internal` is a no-op, `audited` short-circuits.
//! See `docs/design/08-PERIODIC-DISCLOSURE.md` for the rule list and
//! the rationale for collecting every error in one pass.

use crate::detect::DISCLOSURE_N_PLUS_ONE_THRESHOLD;
use crate::score::carbon::METHODOLOGY_SCI_NUMERATOR;

use super::errors::ValidationError;
use super::hasher::compute_content_hash;
use super::schema::{
    Aggregate, Application, ApplicationG1, ApplicationG2, CarbonBreakdown, Confidentiality,
    Conformance, Methodology, Organisation, Period, PeriodicReport, ReportIntent, ScopeManifest,
    TemporalCoverage, WasteTier,
};

/// All pattern names known to perf-sentinel, kept in sync with
/// `FindingType::as_str()`. A schema test asserts the length matches the
/// number of variants in `crate::detect::FindingType`.
const KNOWN_PATTERNS: &[&str] = &[
    "n_plus_one_sql",
    "n_plus_one_http",
    "n_plus_one_messaging",
    "redundant_sql",
    "redundant_http",
    "slow_sql",
    "slow_http",
    "slow_messaging",
    "excessive_fanout",
    "chatty_service",
    "pool_saturation",
    "serialized_calls",
];

/// Values accepted for `methodology.calibration_inputs.carbon_intensity_source`.
pub(crate) const CARBON_SOURCE_VALUES: &[&str] = &[
    "electricity_maps",
    "rte_eco2mix",
    "neso",
    "fingrid",
    "energinet",
    "ree_esios",
    "open_electricity",
    "mavir",
    "em6",
    "static_tables",
    "mixed",
];

/// Minimum runtime-calibration ratio for an `official` intent report.
/// Reports below this threshold are likely produced during a daemon
/// migration or with partial Scaphandre coverage. Publishing them as
/// `official` would silently understate or distort the period total.
pub const MIN_PERIOD_COVERAGE_FOR_OFFICIAL: f64 = 0.75;

/// Informational threshold for the `disclose` CLI temporal-coverage warning.
/// When fewer than this fraction of the declared period's days carry archived
/// windows, the CLI emits a stderr warning and an in-band disclaimer. This is
/// NOT a validation gate: `validate_official` never rejects on
/// `temporal_coverage` because archiving is traffic-gated, so a low value can
/// be a legitimately quiet period rather than a measurement gap.
pub const LOW_TEMPORAL_COVERAGE_WARN_THRESHOLD: f64 = 0.80;

/// Validate a report for the given intent.
///
/// `internal` always returns `Ok(())`.
/// `audited` returns `Err(vec![AuditedNotImplemented])`.
/// `official` collects every rule violation it can find.
///
/// # Errors
///
/// Returns the full list of [`ValidationError`] entries when validation
/// fails. The list is never empty when this function returns `Err`.
pub fn validate_official(report: &PeriodicReport) -> Result<(), Vec<ValidationError>> {
    match report.report_metadata.intent {
        ReportIntent::Internal => return Ok(()),
        ReportIntent::Audited => return Err(vec![ValidationError::AuditedNotImplemented]),
        ReportIntent::Official => {}
    }

    let mut errors = Vec::new();
    validate_organisation(&report.organisation, &mut errors);
    validate_period(&report.period, &mut errors);
    validate_scope_manifest(&report.scope_manifest, &mut errors);
    validate_methodology(&report.methodology, &mut errors);
    validate_aggregate(&report.aggregate, &mut errors);
    validate_carbon_bounds(report, &mut errors);
    validate_host_perimeter(report, &mut errors);
    validate_temporal_coverage(
        &report.aggregate.temporal_coverage,
        &report.period,
        &mut errors,
    );
    validate_applications(
        &report.applications,
        report.report_metadata.confidentiality_level,
        &mut errors,
    );
    validate_scope_application_consistency(
        &report.scope_manifest,
        &report.applications,
        &mut errors,
    );

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Verify that `integrity.content_hash` matches a freshly computed hash.
///
/// # Errors
///
/// Returns [`ValidationError::HashMismatch`] when the stored hash differs
/// from the recomputed value, or [`ValidationError::Aggregate`] (re-used
/// as a generic carrier) if the report cannot be serialised for hashing.
pub fn validate_content_hash(report: &PeriodicReport) -> Result<(), ValidationError> {
    let expected = compute_content_hash(report).map_err(|e| ValidationError::Aggregate {
        field: "content_hash",
        reason: e.to_string(),
    })?;
    if expected == report.integrity.content_hash {
        Ok(())
    } else {
        Err(ValidationError::HashMismatch {
            expected,
            actual: report.integrity.content_hash.clone(),
        })
    }
}

fn validate_organisation(org: &Organisation, errors: &mut Vec<ValidationError>) {
    if org.name.trim().is_empty() {
        errors.push(ValidationError::Organisation {
            field: "name",
            reason: "must not be empty".to_string(),
        });
    }
    if !is_iso_3166_alpha2(&org.country) {
        errors.push(ValidationError::Organisation {
            field: "country",
            reason: format!(
                "must be a 2-letter ISO 3166-1 alpha-2 code in upper case, got {:?}",
                org.country
            ),
        });
    }
}

fn is_iso_3166_alpha2(s: &str) -> bool {
    s.len() == 2 && s.chars().all(|c| c.is_ascii_uppercase())
}

fn validate_period(period: &Period, errors: &mut Vec<ValidationError>) {
    if period.to_date < period.from_date {
        errors.push(ValidationError::Period(format!(
            "to_date {} precedes from_date {}",
            period.to_date, period.from_date
        )));
    } else {
        // `days_covered` is derived from the dates by `disclose`, so a
        // disclose-produced report always satisfies this. A mismatch means a
        // hand-edited or forged report.
        let expected = i64::from((period.to_date - period.from_date).get_days()) + 1;
        if i64::from(period.days_covered) != expected {
            errors.push(ValidationError::Period(format!(
                "days_covered {} does not equal (to_date - from_date) + 1 = {expected}",
                period.days_covered
            )));
        }
    }
    if period.days_covered < 30 {
        errors.push(ValidationError::Period(format!(
            "days_covered must be >= 30 for an official disclosure, got {}",
            period.days_covered
        )));
    }
}

fn validate_scope_manifest(scope: &ScopeManifest, errors: &mut Vec<ValidationError>) {
    for (idx, excluded) in scope.applications_excluded.iter().enumerate() {
        if excluded.reason.trim().is_empty() {
            errors.push(ValidationError::ScopeManifest {
                field: "applications_excluded",
                reason: format!("entry {idx} has empty reason"),
            });
        }
    }
    if scope.applications_measured > scope.total_applications_declared {
        errors.push(ValidationError::ScopeManifest {
            field: "applications_measured",
            reason: format!(
                "{} measured exceeds {} declared",
                scope.applications_measured, scope.total_applications_declared
            ),
        });
    }
    if let Some(pct) = scope.coverage_percentage
        && (!(0.0..=100.0).contains(&pct) || !pct.is_finite())
    {
        errors.push(ValidationError::ScopeManifest {
            field: "coverage_percentage",
            reason: format!("must be a finite value in [0, 100], got {pct}"),
        });
    }
    // A machine-derived numerator above an operator-declared denominator is an
    // inconsistency (it also implies coverage_percentage > 100).
    if let Some(total) = scope.total_requests_in_period
        && scope.requests_measured > total
    {
        errors.push(ValidationError::ScopeManifest {
            field: "requests_measured",
            reason: format!(
                "{} measured exceeds {total} declared in total_requests_in_period",
                scope.requests_measured
            ),
        });
    }
}

fn validate_methodology(meth: &Methodology, errors: &mut Vec<ValidationError>) {
    validate_enabled_patterns(meth, errors);
    validate_core_patterns(meth, errors);
    validate_disabled_patterns(meth, errors);
    validate_conformance(meth, errors);
    validate_calibration_inputs(meth, errors);
}

fn validate_enabled_patterns(meth: &Methodology, errors: &mut Vec<ValidationError>) {
    for name in &meth.enabled_patterns {
        if !KNOWN_PATTERNS.contains(&name.as_str()) {
            errors.push(ValidationError::Methodology {
                field: "enabled_patterns",
                reason: format!("unknown pattern {name:?}"),
            });
        }
    }
}

fn validate_core_patterns(meth: &Methodology, errors: &mut Vec<ValidationError>) {
    for name in &meth.core_patterns_required {
        if !KNOWN_PATTERNS.contains(&name.as_str()) {
            errors.push(ValidationError::Methodology {
                field: "core_patterns_required",
                reason: format!("unknown pattern {name:?}"),
            });
        }
        if !meth.enabled_patterns.contains(name) {
            errors.push(ValidationError::Methodology {
                field: "core_patterns_required",
                reason: format!("core pattern {name:?} is not in enabled_patterns"),
            });
        }
    }
    // The declared core set must match `core_patterns_required()` exactly.
    // Extra entries or reordering would otherwise pass the per-name checks
    // above without invalidating the canonical-set claim.
    let canonical = super::schema::core_patterns_required();
    for declared in &meth.core_patterns_required {
        if !canonical.contains(declared) {
            errors.push(ValidationError::Methodology {
                field: "core_patterns_required",
                reason: format!("{declared:?} is not in the canonical core set"),
            });
        }
    }
    for canon in &canonical {
        if !meth.core_patterns_required.contains(canon) {
            errors.push(ValidationError::Methodology {
                field: "core_patterns_required",
                reason: format!("canonical core pattern {canon:?} is missing"),
            });
        }
    }
}

fn validate_disabled_patterns(meth: &Methodology, errors: &mut Vec<ValidationError>) {
    for disabled in &meth.disabled_patterns {
        if !KNOWN_PATTERNS.contains(&disabled.name.as_str()) {
            errors.push(ValidationError::Methodology {
                field: "disabled_patterns",
                reason: format!("unknown pattern {:?}", disabled.name),
            });
        }
        if meth.core_patterns_required.contains(&disabled.name) {
            errors.push(ValidationError::Methodology {
                field: "disabled_patterns",
                reason: format!(
                    "pattern {:?} is core-required and cannot be disabled",
                    disabled.name
                ),
            });
        }
    }
}

fn validate_conformance(meth: &Methodology, errors: &mut Vec<ValidationError>) {
    // `partial` is informational only, not a publishable conformance level.
    if matches!(meth.conformance, Conformance::Partial) {
        errors.push(ValidationError::Methodology {
            field: "conformance",
            reason: "official disclosure requires conformance \"core-required\" or \"extended\""
                .to_string(),
        });
    }
}

fn validate_calibration_inputs(meth: &Methodology, errors: &mut Vec<ValidationError>) {
    let src = meth.calibration_inputs.carbon_intensity_source.trim();
    if src.is_empty() {
        errors.push(ValidationError::Methodology {
            field: "calibration_inputs.carbon_intensity_source",
            reason: "must not be empty".to_string(),
        });
    } else if !CARBON_SOURCE_VALUES.contains(&src) {
        errors.push(ValidationError::Methodology {
            field: "calibration_inputs.carbon_intensity_source",
            reason: format!(
                "must be one of {CARBON_SOURCE_VALUES:?}, got {:?}",
                meth.calibration_inputs.carbon_intensity_source
            ),
        });
    }
    let declared_vintage = meth.calibration_inputs.specpower_table_version.trim();
    if declared_vintage.is_empty() {
        errors.push(ValidationError::Methodology {
            field: "calibration_inputs.specpower_table_version",
            reason: "must not be empty".to_string(),
        });
    } else if let Some(binary_vintage) = meth.calibration_inputs.binary_specpower_vintage.as_deref()
    {
        // For Official intent, the operator-declared vintage must equal
        // the first whitespace-delimited token of the binary vintage.
        // The binary may carry an annotated suffix (e.g.
        // "2026-04-24 (CCF aligned)") but the operator declares the bare
        // date string. Substring match would accept "2026" or "CCF" and
        // miss the drift this check is meant to catch.
        let binary_date_prefix = binary_vintage.split_whitespace().next().unwrap_or("");
        if declared_vintage != binary_date_prefix {
            errors.push(ValidationError::Methodology {
                field: "calibration_inputs.specpower_table_version",
                reason: format!(
                    "declared vintage {declared_vintage:?} does not match the running binary {binary_vintage:?}; update the org config to align, or downgrade intent to 'internal' for this report window"
                ),
            });
        }
    }
}

fn validate_aggregate(agg: &Aggregate, errors: &mut Vec<ValidationError>) {
    let checks: [(&'static str, f64); 5] = [
        ("total_energy_kwh", agg.total_energy_kwh),
        ("total_carbon_kgco2eq", agg.total_carbon_kgco2eq),
        ("aggregate_efficiency_score", agg.aggregate_efficiency_score),
        ("aggregate_waste_ratio", agg.aggregate_waste_ratio),
        (
            "estimated_optimization_potential_kgco2eq",
            agg.estimated_optimization_potential_kgco2eq,
        ),
    ];
    let mut tainted: std::collections::BTreeSet<&'static str> = std::collections::BTreeSet::new();
    for (field, value) in checks {
        if !value.is_finite() {
            errors.push(ValidationError::Aggregate {
                field,
                reason: format!("must be a finite number, got {value}"),
            });
            tainted.insert(field);
        } else if value < 0.0 {
            errors.push(ValidationError::Aggregate {
                field,
                reason: format!("must be >= 0, got {value}"),
            });
            tainted.insert(field);
        }
    }
    // Bounded-range checks skipped when the field already failed the
    // finite + non-negative gate, otherwise a single bad value emits
    // two errors with conflicting bounds.
    if !tainted.contains("aggregate_waste_ratio")
        && !(0.0..=1.0).contains(&agg.aggregate_waste_ratio)
    {
        errors.push(ValidationError::Aggregate {
            field: "aggregate_waste_ratio",
            reason: format!("must be in [0, 1], got {}", agg.aggregate_waste_ratio),
        });
    }
    if !tainted.contains("aggregate_efficiency_score")
        && !(0.0..=100.0).contains(&agg.aggregate_efficiency_score)
    {
        errors.push(ValidationError::Aggregate {
            field: "aggregate_efficiency_score",
            reason: format!(
                "must be in [0, 100], got {}",
                agg.aggregate_efficiency_score
            ),
        });
    }
    if !agg.period_coverage.is_finite() || !(0.0..=1.0).contains(&agg.period_coverage) {
        errors.push(ValidationError::Aggregate {
            field: "period_coverage",
            reason: format!("must be in [0, 1], got {}", agg.period_coverage),
        });
    } else if agg.period_coverage < MIN_PERIOD_COVERAGE_FOR_OFFICIAL {
        errors.push(ValidationError::Aggregate {
            field: "period_coverage",
            reason: format!(
                "{:.1}% is below the {:.0}% threshold required for official intent. \
                 Likely cause: daemon migration mid-period or partial Scaphandre \
                 coverage. Either regenerate the report over a shorter period that \
                 excludes non-calibrated windows, or set intent=internal.",
                agg.period_coverage * 100.0,
                MIN_PERIOD_COVERAGE_FOR_OFFICIAL * 100.0,
            ),
        });
    }
    validate_waste_tiers(agg, errors);
    validate_database_waste(agg, errors);
    validate_messaging_waste(agg, errors);
}

/// The v1.9 carbon bounds: each published bound is a finite number >= 0 on
/// its side of the figure it bounds, and the model that derived them is
/// published with them, never without them and never alone. Only a
/// hand-edited or forged report trips these.
fn validate_carbon_bounds(report: &PeriodicReport, errors: &mut Vec<ValidationError>) {
    let agg = &report.aggregate;
    let total = agg.total_carbon_kgco2eq;
    let potential = agg.estimated_optimization_potential_kgco2eq;
    let bounds = [
        (
            "total_carbon_kgco2eq_low",
            agg.total_carbon_kgco2eq_low,
            total,
            true,
        ),
        (
            "total_carbon_kgco2eq_high",
            agg.total_carbon_kgco2eq_high,
            total,
            false,
        ),
        (
            "estimated_optimization_potential_kgco2eq_low",
            agg.estimated_optimization_potential_kgco2eq_low,
            potential,
            true,
        ),
        (
            "estimated_optimization_potential_kgco2eq_high",
            agg.estimated_optimization_potential_kgco2eq_high,
            potential,
            false,
        ),
    ];
    let mut present = 0;
    for (field, bound, mid, is_low) in bounds {
        if let Some(bound) = bound {
            present += 1;
            validate_carbon_bound(field, bound, mid, is_low, errors);
        }
    }
    // The four bounds come together: a period sums every window's pairs or
    // publishes none, so a partial set is a forged or hand-edited report.
    if present > 0 {
        errors.extend(
            bounds
                .iter()
                .filter(|(_, bound, ..)| bound.is_none())
                .map(|(field, ..)| ValidationError::Aggregate {
                    field,
                    reason:
                        "is required when another carbon bound is published, the four come together"
                            .to_string(),
                }),
        );
    }
    validate_uncertainty_model(&report.methodology, present > 0, errors);
}

/// The model and its factor table come with the bounds they derived, never
/// without them and never alone: the six v1.9 fields are all present or all
/// absent.
fn validate_uncertainty_model(
    meth: &Methodology,
    bounds_published: bool,
    errors: &mut Vec<ValidationError>,
) {
    let model = meth.uncertainty_model.is_some();
    let factors = !meth.uncertainty_factors.is_empty();
    let found = [
        (
            bounds_published && !model,
            "uncertainty_model",
            "is required when the aggregate publishes carbon bounds",
        ),
        (
            model && !bounds_published,
            "uncertainty_model",
            "is set but the aggregate publishes no carbon bounds",
        ),
        (
            model && !factors,
            "uncertainty_factors",
            "must list the factors of the model when uncertainty_model is set",
        ),
        (
            factors && !model,
            "uncertainty_factors",
            "is set but uncertainty_model is absent",
        ),
    ];
    errors.extend(
        found
            .into_iter()
            .filter(|(wrong, ..)| *wrong)
            .map(|(_, field, reason)| ValidationError::Methodology {
                field,
                reason: reason.to_string(),
            }),
    );
}

/// One bound against `mid`, the published figure it frames. A `mid` that is
/// not finite is reported by [`validate_aggregate`], not here.
fn validate_carbon_bound(
    field: &'static str,
    bound: f64,
    mid: f64,
    is_low: bool,
    errors: &mut Vec<ValidationError>,
) {
    let reason = if !bound.is_finite() || bound < 0.0 {
        format!("must be a finite number >= 0, got {bound}")
    } else if is_low && bound > mid {
        format!("must not exceed the figure it bounds ({mid}), got {bound}")
    } else if !is_low && bound < mid {
        format!("must not fall below the figure it bounds ({mid}), got {bound}")
    } else {
        return;
    };
    errors.push(ValidationError::Aggregate { field, reason });
}

/// Field-name literals for one waste block, `&'static str` because
/// `ValidationError::Aggregate` carries one.
struct WasteBlockFields {
    energy_kwh: &'static str,
    measured_energy_kwh: &'static str,
    declared_energy_kwh: &'static str,
    modeled_energy_kwh: &'static str,
    in_totals_energy_kwh: &'static str,
    operational_waste_kwh: &'static str,
    operational_waste_kgco2eq: &'static str,
    canonical_waste_kwh: &'static str,
    canonical_waste_kgco2eq: &'static str,
    models: &'static str,
    windows_with_figure: &'static str,
    measured_windows: &'static str,
    in_totals_windows: &'static str,
    placements: &'static str,
    windows_with_carbon: &'static str,
}

const DB_WASTE_FIELDS: WasteBlockFields = WasteBlockFields {
    energy_kwh: "database_waste.energy_kwh",
    measured_energy_kwh: "database_waste.measured_energy_kwh",
    declared_energy_kwh: "database_waste.declared_energy_kwh",
    modeled_energy_kwh: "database_waste.modeled_energy_kwh",
    in_totals_energy_kwh: "database_waste.in_totals_energy_kwh",
    operational_waste_kwh: "database_waste.operational_waste_kwh",
    operational_waste_kgco2eq: "database_waste.operational_waste_kgco2eq",
    canonical_waste_kwh: "database_waste.canonical_waste_kwh",
    canonical_waste_kgco2eq: "database_waste.canonical_waste_kgco2eq",
    models: "database_waste.models",
    windows_with_figure: "database_waste.windows_with_figure",
    measured_windows: "database_waste.measured_windows",
    in_totals_windows: "database_waste.in_totals_windows",
    placements: "database_waste.placements",
    windows_with_carbon: "database_waste.windows_with_carbon",
};

const MSG_WASTE_FIELDS: WasteBlockFields = WasteBlockFields {
    energy_kwh: "messaging_waste.energy_kwh",
    measured_energy_kwh: "messaging_waste.measured_energy_kwh",
    declared_energy_kwh: "messaging_waste.declared_energy_kwh",
    modeled_energy_kwh: "messaging_waste.modeled_energy_kwh",
    in_totals_energy_kwh: "messaging_waste.in_totals_energy_kwh",
    operational_waste_kwh: "messaging_waste.operational_waste_kwh",
    operational_waste_kgco2eq: "messaging_waste.operational_waste_kgco2eq",
    canonical_waste_kwh: "messaging_waste.canonical_waste_kwh",
    canonical_waste_kgco2eq: "messaging_waste.canonical_waste_kgco2eq",
    models: "messaging_waste.models",
    windows_with_figure: "messaging_waste.windows_with_figure",
    measured_windows: "messaging_waste.measured_windows",
    in_totals_windows: "messaging_waste.in_totals_windows",
    placements: "messaging_waste.placements",
    windows_with_carbon: "messaging_waste.windows_with_carbon",
};

fn validate_database_waste(agg: &Aggregate, errors: &mut Vec<ValidationError>) {
    if let Some(db) = &agg.database_waste {
        validate_waste_block(db, &DB_WASTE_FIELDS, errors);
    }
}

fn validate_messaging_waste(agg: &Aggregate, errors: &mut Vec<ValidationError>) {
    if let Some(mw) = &agg.messaging_waste {
        validate_waste_block(mw, &MSG_WASTE_FIELDS, errors);
    }
}

/// One waste block, either twin: finite non-negative figures, bounded
/// charset-clean model tags and placements, the provenance-split
/// invariants and the in-total share. The zero split is accepted as-is
/// because it marks a report predating the fields.
fn validate_waste_block(
    block: &super::schema::DatabaseWasteAggregate,
    f: &WasteBlockFields,
    errors: &mut Vec<ValidationError>,
) {
    validate_waste_figures(block, f, errors);
    validate_waste_labels(block, f, errors);
    validate_waste_windows(block, f, errors);
    validate_waste_in_totals(block, f, errors);
}

fn validate_waste_figures(
    block: &super::schema::DatabaseWasteAggregate,
    f: &WasteBlockFields,
    errors: &mut Vec<ValidationError>,
) {
    let figures: [(&'static str, f64); 9] = [
        (f.energy_kwh, block.energy_kwh),
        (f.measured_energy_kwh, block.measured_energy_kwh),
        (f.modeled_energy_kwh, block.modeled_energy_kwh),
        (f.declared_energy_kwh, block.declared_energy_kwh),
        (f.in_totals_energy_kwh, block.in_totals_energy_kwh),
        (f.operational_waste_kwh, block.operational_waste_kwh),
        (
            f.operational_waste_kgco2eq,
            block.operational_waste_kgco2eq.unwrap_or(0.0),
        ),
        (f.canonical_waste_kwh, block.canonical_waste_kwh),
        (
            f.canonical_waste_kgco2eq,
            block.canonical_waste_kgco2eq.unwrap_or(0.0),
        ),
    ];
    for (field, value) in figures {
        if !value.is_finite() {
            errors.push(ValidationError::Aggregate {
                field,
                reason: format!("must be a finite number, got {value}"),
            });
        } else if value < 0.0 {
            errors.push(ValidationError::Aggregate {
                field,
                reason: format!("must be >= 0, got {value}"),
            });
        }
    }
}

fn validate_waste_labels(
    block: &super::schema::DatabaseWasteAggregate,
    f: &WasteBlockFields,
    errors: &mut Vec<ValidationError>,
) {
    for model in &block.models {
        if !super::schema::is_valid_model_tag(model) {
            errors.push(ValidationError::Aggregate {
                field: f.models,
                reason: format!(
                    "model tag must be 1-{} chars of [A-Za-z0-9_+], got {} chars",
                    super::schema::MODEL_TAG_MAX_LEN,
                    model.len()
                ),
            });
        }
    }
    if block
        .placements
        .iter()
        .any(|p| !super::schema::is_known_placement(p))
    {
        errors.push(ValidationError::Aggregate {
            field: f.placements,
            reason: "placements must be 'dedicated' or 'shared'".to_string(),
        });
    }
}

fn validate_waste_windows(
    block: &super::schema::DatabaseWasteAggregate,
    f: &WasteBlockFields,
    errors: &mut Vec<ValidationError>,
) {
    if block.windows_with_figure == 0 {
        errors.push(ValidationError::Aggregate {
            field: f.windows_with_figure,
            reason: "block present with zero windows".to_string(),
        });
    }
    let split = host_windows(block).saturating_add(block.estimated_windows);
    if split > 0 && split != block.windows_with_figure {
        errors.push(ValidationError::Aggregate {
            field: f.measured_windows,
            reason: format!(
                "measured + modeled + declared + estimated windows ({split}) != \
                 windows_with_figure ({})",
                block.windows_with_figure
            ),
        });
    }
    if block.windows_with_carbon > block.windows_with_figure {
        errors.push(ValidationError::Aggregate {
            field: f.windows_with_carbon,
            reason: format!(
                "exceeds windows_with_figure ({} > {})",
                block.windows_with_carbon, block.windows_with_figure
            ),
        });
    }
}

/// Windows whose figure a host source billed: measured, modeled or
/// declared.
fn host_windows(block: &super::schema::DatabaseWasteAggregate) -> u64 {
    block
        .measured_windows
        .saturating_add(block.modeled_windows)
        .saturating_add(block.declared_windows)
}

/// The in-total share is part of the block: no more energy than the block
/// covers, no more windows than carried a host figure.
fn validate_waste_in_totals(
    block: &super::schema::DatabaseWasteAggregate,
    f: &WasteBlockFields,
    errors: &mut Vec<ValidationError>,
) {
    // Relative slack for the summation order, absolute for near-zero sums.
    if block.in_totals_energy_kwh > block.energy_kwh * (1.0 + 1e-9) + 1e-12 {
        errors.push(ValidationError::Aggregate {
            field: f.in_totals_energy_kwh,
            reason: format!(
                "exceeds energy_kwh ({} > {})",
                block.in_totals_energy_kwh, block.energy_kwh
            ),
        });
    }
    // An in-total window may bill zero, but in-total energy needs a window.
    if block.in_totals_energy_kwh > 0.0 && block.in_totals_windows == 0 {
        errors.push(ValidationError::Aggregate {
            field: f.in_totals_windows,
            reason: format!(
                "is 0 while in_totals_energy_kwh is {}",
                block.in_totals_energy_kwh
            ),
        });
    }
    let bound = block.windows_with_figure.min(host_windows(block));
    if block.in_totals_windows > bound {
        errors.push(ValidationError::Aggregate {
            field: f.in_totals_windows,
            reason: format!(
                "exceeds windows_with_figure or measured + modeled + declared windows \
                 ({} > {bound})",
                block.in_totals_windows
            ),
        });
    }
}

/// The v1.8 host perimeter: the database and broker carbon terms are
/// sane, each one has an in-total block behind it, the five breakdown
/// terms add up to the published total, and the in-total host energy
/// leaves room for the applications inside `total_energy_kwh`. Only a
/// hand-edited or forged report trips these.
fn validate_host_perimeter(report: &PeriodicReport, errors: &mut Vec<ValidationError>) {
    let agg = &report.aggregate;
    if let Some(breakdown) = &agg.carbon_breakdown {
        let legacy = report
            .methodology
            .calibration_inputs
            .carbon_methodologies
            .contains(METHODOLOGY_SCI_NUMERATOR);
        validate_host_carbon_terms(breakdown, agg.total_carbon_kgco2eq, legacy, errors);
        validate_host_carbon_blocks(agg, breakdown, errors);
    }
    validate_host_energy_room(agg, &report.applications, errors);
}

/// A host carbon term is the carbon of in-total host windows: no such
/// window in the matching waste block, no carbon in the term.
fn validate_host_carbon_blocks(
    agg: &Aggregate,
    b: &CarbonBreakdown,
    errors: &mut Vec<ValidationError>,
) {
    let terms = [
        (
            "carbon_breakdown.database_kgco2eq",
            b.database_kgco2eq,
            &agg.database_waste,
            "database_waste",
        ),
        (
            "carbon_breakdown.messaging_kgco2eq",
            b.messaging_kgco2eq,
            &agg.messaging_waste,
            "messaging_waste",
        ),
    ];
    for (field, value, block, name) in terms {
        let in_totals = block.as_ref().is_some_and(|b| b.in_totals_windows > 0);
        if value.is_some_and(|v| v > 0.0) && !in_totals {
            errors.push(ValidationError::Aggregate {
                field,
                reason: format!("is non-zero while {name} has no in-total window"),
            });
        }
    }
}

fn validate_host_carbon_terms(
    b: &CarbonBreakdown,
    total: f64,
    legacy: bool,
    errors: &mut Vec<ValidationError>,
) {
    let hosts = [
        ("carbon_breakdown.database_kgco2eq", b.database_kgco2eq),
        ("carbon_breakdown.messaging_kgco2eq", b.messaging_kgco2eq),
    ];
    let mut sane = true;
    for (field, value) in hosts {
        let Some(value) = value else { continue };
        if !value.is_finite() || value < 0.0 {
            sane = false;
            errors.push(ValidationError::Aggregate {
                field,
                reason: format!("must be a finite number >= 0, got {value}"),
            });
        }
    }
    // A legacy window may carry transport outside its total, so the
    // terms of a period holding one need not add up.
    let present = hosts.iter().any(|(_, v)| v.is_some());
    if !present || !sane || legacy || !total.is_finite() {
        return;
    }
    let sum: f64 = [
        b.operational_kgco2eq,
        b.embodied_kgco2eq,
        b.transport_kgco2eq,
        b.database_kgco2eq,
        b.messaging_kgco2eq,
    ]
    .into_iter()
    .map(|v| v.unwrap_or(0.0))
    .sum();
    if (sum - total).abs() > 1e-6 * total.abs().max(sum.abs()) + 1e-12 {
        errors.push(ValidationError::Aggregate {
            field: "carbon_breakdown",
            reason: format!(
                "operational + embodied + transport + database + messaging ({sum}) != \
                 total_carbon_kgco2eq ({total})"
            ),
        });
    }
}

/// Host energy inside the totals is never an application's: the
/// applications plus both in-total shares fit in `total_energy_kwh`.
fn validate_host_energy_room(
    agg: &Aggregate,
    apps: &[Application],
    errors: &mut Vec<ValidationError>,
) {
    let in_totals = [&agg.database_waste, &agg.messaging_waste]
        .into_iter()
        .flatten()
        .map(|block| block.in_totals_energy_kwh)
        .sum::<f64>();
    if in_totals <= 0.0 {
        return;
    }
    let applications: f64 = apps
        .iter()
        .map(|app| match app {
            Application::G1(g1) => g1.energy_kwh,
            Application::G2(g2) => g2.energy_kwh,
        })
        .sum();
    let used = applications + in_totals;
    if used > agg.total_energy_kwh * (1.0 + 1e-6) + 1e-12 {
        errors.push(ValidationError::Aggregate {
            field: "total_energy_kwh",
            reason: format!(
                "applications energy plus in-total database and broker host energy \
                 ({used}) exceeds total_energy_kwh ({})",
                agg.total_energy_kwh
            ),
        });
    }
}

/// Validate the v1.2 temporal-coverage block. The float ratio is always
/// range-checked, with NO official-intent gate: archiving is traffic-gated, so
/// a low value can be a legitimately quiet period and only triggers a CLI
/// warning. The integer sub-fields are cross-checked only when the block is
/// populated, so a pre-v1.2 / default (all-zero) block still validates. These
/// mirror the `days_covered` and `requests_measured` consistency rules: a
/// disclose-produced report satisfies them by construction, so only a
/// hand-edited or forged report trips them.
fn validate_temporal_coverage(
    tc: &TemporalCoverage,
    period: &Period,
    errors: &mut Vec<ValidationError>,
) {
    let ratio = tc.temporal_coverage;
    if !ratio.is_finite() || !(0.0..=1.0).contains(&ratio) {
        errors.push(ValidationError::Aggregate {
            field: "temporal_coverage",
            reason: format!("must be in [0, 1], got {ratio}"),
        });
    }
    if tc.is_default() {
        return;
    }
    if tc.observed_days > tc.days_in_period {
        errors.push(ValidationError::Aggregate {
            field: "temporal_coverage.observed_days",
            reason: format!(
                "{} observed exceeds {} days_in_period",
                tc.observed_days, tc.days_in_period
            ),
        });
    }
    if tc.days_in_period != period.days_covered {
        errors.push(ValidationError::Aggregate {
            field: "temporal_coverage.days_in_period",
            reason: format!(
                "{} does not equal period.days_covered {}",
                tc.days_in_period, period.days_covered
            ),
        });
    }
    if tc.largest_gap_days > tc.days_in_period {
        errors.push(ValidationError::Aggregate {
            field: "temporal_coverage.largest_gap_days",
            reason: format!(
                "{} exceeds {} days_in_period",
                tc.largest_gap_days, tc.days_in_period
            ),
        });
    }
}

/// Validate the canonical/operational avoidable tiers. The canonical tier
/// must carry the binary-pinned threshold, else the figure was not computed
/// at the non-manipulable threshold. The operational threshold is the
/// operator's recorded choice and is not range-checked, because this tier
/// exists to surface a loose operator threshold.
fn validate_waste_tiers(agg: &Aggregate, errors: &mut Vec<ValidationError>) {
    validate_waste_tier("canonical_waste", &agg.canonical_waste, errors);
    validate_waste_tier("operational_waste", &agg.operational_waste, errors);

    let canonical = agg.canonical_waste.n_plus_one_threshold;
    if canonical != DISCLOSURE_N_PLUS_ONE_THRESHOLD {
        let reason = if canonical == 0 {
            "n_plus_one_threshold is 0: the period contains only archives that predate \
             canonical disclosure. Regenerate over post-upgrade windows or use intent=internal."
                .to_string()
        } else {
            format!(
                "n_plus_one_threshold must equal the canonical {DISCLOSURE_N_PLUS_ONE_THRESHOLD}, got {canonical}"
            )
        };
        errors.push(ValidationError::Aggregate {
            field: "canonical_waste",
            reason,
        });
    }
}

fn validate_waste_tier(name: &'static str, tier: &WasteTier, errors: &mut Vec<ValidationError>) {
    for (sub, value) in [
        ("energy_kwh", tier.energy_kwh),
        ("carbon_kgco2eq", tier.carbon_kgco2eq),
    ] {
        if !value.is_finite() || value < 0.0 {
            errors.push(ValidationError::Aggregate {
                field: name,
                reason: format!("{sub} must be a finite number >= 0, got {value}"),
            });
        }
    }
    if !tier.waste_ratio.is_finite() || !(0.0..=1.0).contains(&tier.waste_ratio) {
        errors.push(ValidationError::Aggregate {
            field: name,
            reason: format!("waste_ratio must be in [0, 1], got {}", tier.waste_ratio),
        });
    }
    if !tier.efficiency_score.is_finite() || !(0.0..=100.0).contains(&tier.efficiency_score) {
        errors.push(ValidationError::Aggregate {
            field: name,
            reason: format!(
                "efficiency_score must be in [0, 100], got {}",
                tier.efficiency_score
            ),
        });
    }
}

fn validate_scope_application_consistency(
    scope: &ScopeManifest,
    apps: &[Application],
    errors: &mut Vec<ValidationError>,
) {
    if !apps.is_empty() && scope.applications_measured == 0 {
        errors.push(ValidationError::ScopeManifest {
            field: "applications_measured",
            reason: format!(
                "must be > 0 when applications carries {} entries",
                apps.len()
            ),
        });
    }
}

fn validate_applications(
    apps: &[Application],
    confidentiality: Confidentiality,
    errors: &mut Vec<ValidationError>,
) {
    if apps.is_empty() {
        errors.push(ValidationError::Applications(
            "must list at least one measured application".to_string(),
        ));
        return;
    }

    let first_is_g1 = matches!(apps[0], Application::G1(_));
    let homogeneous = apps
        .iter()
        .all(|a| matches!(a, Application::G1(_)) == first_is_g1);
    if !homogeneous {
        errors.push(ValidationError::Applications(
            "all entries must share the same granularity (G1 or G2)".to_string(),
        ));
    }

    if confidentiality == Confidentiality::Public && first_is_g1 {
        errors.push(ValidationError::Applications(
            "confidentiality=public requires G2 granularity (no per-anti-pattern detail)"
                .to_string(),
        ));
    }

    for (idx, app) in apps.iter().enumerate() {
        match app {
            Application::G1(g1) => validate_app_g1(idx, g1, errors),
            Application::G2(g2) => validate_app_g2(idx, g2, errors),
        }
    }
}

fn validate_app_g1(idx: usize, app: &ApplicationG1, errors: &mut Vec<ValidationError>) {
    if app.service_name.trim().is_empty() {
        errors.push(ValidationError::Applications(format!(
            "applications[{idx}].service_name must not be empty"
        )));
    }
    for (i, ap) in app.anti_patterns.iter().enumerate() {
        if !KNOWN_PATTERNS.contains(&ap.kind.as_str()) {
            errors.push(ValidationError::Applications(format!(
                "applications[{idx}].anti_patterns[{i}].type: unknown pattern {:?}",
                ap.kind
            )));
        }
        if ap.last_seen < ap.first_seen {
            errors.push(ValidationError::Applications(format!(
                "applications[{idx}].anti_patterns[{i}]: last_seen precedes first_seen"
            )));
        }
    }
}

fn validate_app_g2(idx: usize, app: &ApplicationG2, errors: &mut Vec<ValidationError>) {
    if app.service_name.trim().is_empty() {
        errors.push(ValidationError::Applications(format!(
            "applications[{idx}].service_name must not be empty"
        )));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::FindingType;
    use crate::report::periodic::schema::{
        Application, ApplicationG2, Confidentiality, DisabledPattern, ExcludedApp, PeriodicReport,
        ReportIntent, TemporalCoverage,
    };
    use crate::report::periodic::test_fixtures;
    use core::assert_matches;

    fn good_report(intent: ReportIntent, confidentiality: Confidentiality) -> PeriodicReport {
        let applications = match confidentiality {
            Confidentiality::Internal => {
                vec![Application::G1(test_fixtures::sample_g1_application())]
            }
            Confidentiality::Public => vec![Application::G2(ApplicationG2 {
                service_name: "svc".to_string(),
                display_name: None,
                service_version: None,
                endpoints_observed: 1,
                total_requests: 1000,
                energy_kwh: 0.5,
                carbon_kgco2eq: 0.05,
                efficiency_score: 90.0,
                anti_patterns_detected_count: 3,
            })],
        };
        let mut r = test_fixtures::sample_report(intent, confidentiality, applications);
        // The validator-specific report keeps a wider set of enabled
        // patterns and a populated coverage_percentage so each rejection
        // path has a non-empty starting point to mutate.
        r.methodology.enabled_patterns = vec![
            "n_plus_one_sql".to_string(),
            "n_plus_one_http".to_string(),
            "redundant_sql".to_string(),
            "redundant_http".to_string(),
            "slow_sql".to_string(),
        ];
        r.scope_manifest.coverage_percentage = Some(100.0);
        r
    }

    #[test]
    fn internal_intent_always_ok() {
        let mut r = good_report(ReportIntent::Internal, Confidentiality::Internal);
        r.organisation.name = String::new();
        r.organisation.country = "fr".to_string();
        r.period.days_covered = 1;
        r.applications.clear();
        assert!(validate_official(&r).is_ok());
    }

    #[test]
    fn audited_intent_short_circuits() {
        let r = good_report(ReportIntent::Audited, Confidentiality::Internal);
        let errors = validate_official(&r).unwrap_err();
        assert_eq!(errors.len(), 1);
        assert_matches!(errors[0], ValidationError::AuditedNotImplemented);
    }

    #[test]
    fn official_happy_path_internal_confidentiality() {
        let r = good_report(ReportIntent::Official, Confidentiality::Internal);
        validate_official(&r).expect("happy path should pass");
    }

    #[test]
    fn official_happy_path_public_confidentiality() {
        let r = good_report(ReportIntent::Official, Confidentiality::Public);
        validate_official(&r).expect("happy path should pass");
    }

    #[test]
    fn official_collects_all_errors() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.organisation.name = String::new();
        r.organisation.country = "fr".to_string();
        r.period.days_covered = 10;
        r.applications.clear();
        let errors = validate_official(&r).unwrap_err();
        // Expect at least: organisation.name, organisation.country, period, applications.
        assert!(errors.len() >= 4, "expected >= 4 errors, got {errors:?}");
    }

    #[test]
    fn unknown_pattern_in_enabled_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.methodology
            .enabled_patterns
            .push("n_plus_one_redis".to_string());
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors.iter().any(
                |e| matches!(e, ValidationError::Methodology { field, reason }
                    if *field == "enabled_patterns" && reason.contains("n_plus_one_redis"))
            ),
            "got {errors:?}"
        );
    }

    #[test]
    fn core_pattern_disabled_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.methodology.disabled_patterns.push(DisabledPattern {
            name: "n_plus_one_sql".to_string(),
            reason: "noisy".to_string(),
        });
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Methodology { field, .. }
                    if *field == "disabled_patterns")),
            "got {errors:?}"
        );
    }

    #[test]
    fn core_pattern_missing_from_enabled_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.methodology
            .enabled_patterns
            .retain(|p| p != "n_plus_one_sql");
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Methodology { field, .. }
                    if *field == "core_patterns_required")),
            "got {errors:?}"
        );
    }

    #[test]
    fn unknown_carbon_source_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.methodology.calibration_inputs.carbon_intensity_source = "guesswork".to_string();
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Methodology { field, .. }
                    if *field == "calibration_inputs.carbon_intensity_source")),
            "got {errors:?}"
        );
    }

    #[test]
    fn declared_specpower_vintage_drift_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.methodology.calibration_inputs.specpower_table_version = "2023-05-01".to_string();
        r.methodology.calibration_inputs.binary_specpower_vintage =
            Some("2026-04-24 (CCF aligned)".to_string());
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors.iter().any(
                |e| matches!(e, ValidationError::Methodology { field, reason }
                    if *field == "calibration_inputs.specpower_table_version"
                        && reason.contains("does not match the running binary"))
            ),
            "got {errors:?}"
        );
    }

    #[test]
    fn declared_specpower_vintage_date_prefix_match_accepted() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.methodology.calibration_inputs.specpower_table_version = "2026-04-24".to_string();
        r.methodology.calibration_inputs.binary_specpower_vintage =
            Some("2026-04-24 (CCF aligned)".to_string());
        // Operator declares the bare date prefix. The binary annotates it.
        validate_official(&r).expect("date prefix vintage must validate");
    }

    #[test]
    fn declared_specpower_vintage_trivial_substring_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        // Operator declares a permissive substring that a contains-based
        // rule would accept ("2026" sits inside "2026-04-24"). Prefix exact
        // match must reject it as drift.
        r.methodology.calibration_inputs.specpower_table_version = "2026".to_string();
        r.methodology.calibration_inputs.binary_specpower_vintage =
            Some("2026-04-24 (CCF aligned)".to_string());
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Methodology { field, .. }
                    if *field == "calibration_inputs.specpower_table_version")),
            "trivial substring should be rejected, got {errors:?}"
        );
    }

    #[test]
    fn declared_specpower_vintage_without_binary_field_accepted() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        // When the binary vintage field is absent (older binary, or left
        // out), the drift rule cannot fire and the operator's declaration
        // is accepted as-is.
        r.methodology.calibration_inputs.specpower_table_version = "anything-2099".to_string();
        r.methodology.calibration_inputs.binary_specpower_vintage = None;
        validate_official(&r).expect("absent binary vintage must not gate the validator");
    }

    #[test]
    fn heterogeneous_applications_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.applications.push(Application::G2(ApplicationG2 {
            service_name: "other".to_string(),
            display_name: None,
            service_version: None,
            endpoints_observed: 1,
            total_requests: 1,
            energy_kwh: 0.0,
            carbon_kgco2eq: 0.0,
            efficiency_score: 100.0,
            anti_patterns_detected_count: 0,
        }));
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Applications(msg)
                    if msg.contains("same granularity"))),
            "got {errors:?}"
        );
    }

    #[test]
    fn public_with_g1_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Public);
        r.applications = vec![Application::G1(ApplicationG1 {
            service_name: "svc".to_string(),
            display_name: None,
            service_version: None,
            endpoints_observed: 1,
            total_requests: 1,
            energy_kwh: 0.0,
            carbon_kgco2eq: 0.0,
            efficiency_score: 100.0,
            anti_patterns: vec![],
        })];
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Applications(msg)
                if msg.contains("G2 granularity"))),
            "got {errors:?}"
        );
    }

    #[test]
    fn period_under_30_days_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.period.days_covered = 10;
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Period(_))),
            "got {errors:?}"
        );
    }

    #[test]
    fn waste_ratio_out_of_range_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.aggregate.aggregate_waste_ratio = 1.5;
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Aggregate { field, .. }
                    if *field == "aggregate_waste_ratio")),
            "got {errors:?}"
        );
    }

    #[test]
    fn canonical_waste_threshold_mismatch_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.aggregate.canonical_waste.n_plus_one_threshold = DISCLOSURE_N_PLUS_ONE_THRESHOLD + 1;
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Aggregate { field, reason }
                    if *field == "canonical_waste" && reason.contains("canonical"))),
            "got {errors:?}"
        );
    }

    #[test]
    fn high_operational_threshold_accepted() {
        // The operator's threshold is recorded, not range-checked, because
        // the operational tier exists to surface a loose threshold.
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.aggregate.operational_waste.n_plus_one_threshold = 5_000;
        validate_official(&r).expect("a high operator threshold must not fail validation");
    }

    #[test]
    fn period_coverage_below_threshold_rejected_for_official() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.aggregate.period_coverage = 0.6;
        let errors = validate_official(&r).unwrap_err();
        let threshold_text = format!("{:.0}%", MIN_PERIOD_COVERAGE_FOR_OFFICIAL * 100.0);
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Aggregate { field, reason }
                    if *field == "period_coverage" && reason.contains(&threshold_text))),
            "got {errors:?}"
        );
    }

    #[test]
    fn period_coverage_at_threshold_accepted_for_official() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.aggregate.period_coverage = MIN_PERIOD_COVERAGE_FOR_OFFICIAL;
        validate_official(&r).expect("0.75 should clear the official gate");
    }

    #[test]
    fn period_coverage_out_of_range_rejected_for_official() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.aggregate.period_coverage = 1.5;
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Aggregate { field, reason }
                    if *field == "period_coverage" && reason.contains("[0, 1]"))),
            "got {errors:?}"
        );
    }

    #[test]
    fn period_coverage_below_threshold_skipped_for_internal() {
        let mut r = good_report(ReportIntent::Internal, Confidentiality::Internal);
        r.aggregate.period_coverage = 0.2;
        validate_official(&r).expect("internal intent must not gate on coverage");
    }

    #[test]
    fn applications_excluded_without_reason_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.scope_manifest.applications_excluded.push(ExcludedApp {
            service_name: "legacy".to_string(),
            reason: String::new(),
        });
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::ScopeManifest { field, .. }
                    if *field == "applications_excluded")),
            "got {errors:?}"
        );
    }

    #[test]
    fn validate_content_hash_round_trip() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        let hash = compute_content_hash(&r).unwrap();
        r.integrity.content_hash = hash;
        validate_content_hash(&r).expect("recomputed hash should match");
    }

    #[test]
    fn validate_content_hash_detects_tamper() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.integrity.content_hash = compute_content_hash(&r).unwrap();
        r.aggregate.total_energy_kwh += 1.0;
        let err = validate_content_hash(&r).unwrap_err();
        assert_matches!(err, ValidationError::HashMismatch { .. });
    }

    #[test]
    fn days_covered_inconsistent_with_dates_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.period.days_covered = 999;
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Period(msg)
                if msg.contains("does not equal"))),
            "got {errors:?}"
        );
    }

    #[test]
    fn temporal_coverage_out_of_range_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        // Consistent block except the out-of-range ratio.
        r.aggregate.temporal_coverage = TemporalCoverage {
            temporal_coverage: 1.5,
            observed_days: 80,
            days_in_period: r.period.days_covered,
            largest_gap_days: 2,
        };
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Aggregate { field, .. }
                    if *field == "temporal_coverage")),
            "got {errors:?}"
        );
    }

    #[test]
    fn low_temporal_coverage_accepted_for_official() {
        // No gate: a quiet period must still publish as official. Only the CLI
        // warns. The validator stays silent. Block is internally consistent.
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.aggregate.temporal_coverage = TemporalCoverage {
            temporal_coverage: 0.05,
            observed_days: 5,
            days_in_period: r.period.days_covered,
            largest_gap_days: 60,
        };
        validate_official(&r).expect("low temporal coverage must not gate official");
    }

    #[test]
    fn inconsistent_temporal_subfields_rejected() {
        // A populated but self-inconsistent block (observed > days_in_period,
        // and days_in_period != period.days_covered) is a forged-report signal.
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.aggregate.temporal_coverage = TemporalCoverage {
            temporal_coverage: 0.5,
            observed_days: 999,
            days_in_period: 30,
            largest_gap_days: 0,
        };
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Aggregate { field, .. }
                    if *field == "temporal_coverage.observed_days")),
            "got {errors:?}"
        );
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::Aggregate { field, .. }
                    if *field == "temporal_coverage.days_in_period")),
            "got {errors:?}"
        );
    }

    #[test]
    fn default_temporal_coverage_accepted_for_official() {
        // A pre-v1.2 / absent (all-zero) block must still validate: the integer
        // cross-checks are skipped when the block is default.
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.aggregate.temporal_coverage = TemporalCoverage::default();
        validate_official(&r).expect("default temporal_coverage must not gate official");
    }

    #[test]
    fn requests_measured_exceeds_declared_rejected() {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.scope_manifest.total_requests_in_period = Some(100);
        r.scope_manifest.requests_measured = 500;
        let errors = validate_official(&r).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ValidationError::ScopeManifest { field, .. }
                    if *field == "requests_measured")),
            "got {errors:?}"
        );
    }

    #[test]
    fn known_patterns_matches_finding_type_count() {
        // Match-exhaustiveness ensures any future FindingType variant
        // forces this test to be updated alongside KNOWN_PATTERNS.
        let count = match FindingType::NPlusOneSql {
            FindingType::NPlusOneSql
            | FindingType::NPlusOneHttp
            | FindingType::NPlusOneMessaging
            | FindingType::RedundantSql
            | FindingType::RedundantHttp
            | FindingType::SlowSql
            | FindingType::SlowHttp
            | FindingType::SlowMessaging
            | FindingType::ExcessiveFanout
            | FindingType::ChattyService
            | FindingType::PoolSaturation
            | FindingType::SerializedCalls => 12,
        };
        assert_eq!(count, KNOWN_PATTERNS.len());
    }

    fn valid_db_waste() -> crate::report::periodic::schema::DatabaseWasteAggregate {
        crate::report::periodic::schema::DatabaseWasteAggregate {
            energy_kwh: 1.0,
            measured_energy_kwh: 0.4,
            declared_energy_kwh: 0.0,
            models: ["alumet_rapl".to_string(), "estimated".to_string()]
                .into_iter()
                .collect(),
            windows_with_figure: 3,
            measured_windows: 1,
            declared_windows: 0,
            estimated_windows: 2,
            windows_with_carbon: 2,
            operational_waste_kwh: 0.5,
            operational_waste_kgco2eq: Some(0.05),
            canonical_waste_kwh: 0.8,
            canonical_waste_kgco2eq: Some(0.08),
            ..Default::default()
        }
    }

    fn db_errors(
        db: crate::report::periodic::schema::DatabaseWasteAggregate,
    ) -> Vec<ValidationError> {
        let mut agg = good_report(ReportIntent::Official, Confidentiality::Public).aggregate;
        agg.database_waste = Some(db);
        let mut errors = Vec::new();
        validate_database_waste(&agg, &mut errors);
        errors
    }

    #[test]
    fn a_declared_only_block_satisfies_the_three_term_split() {
        // The shape every [green.broker_static]-only deployment produces.
        // A two-term (measured + estimated) invariant would reject it.
        let mut block = valid_db_waste();
        block.measured_energy_kwh = 0.0;
        block.measured_windows = 0;
        block.declared_energy_kwh = 1.0;
        block.declared_windows = 3;
        block.estimated_windows = 0;
        block.windows_with_figure = 3;
        block.models = ["broker_specpower".to_string()].into_iter().collect();
        assert!(
            db_errors(block).is_empty(),
            "a declared-only block must validate"
        );
    }

    #[test]
    fn a_declared_count_outside_the_split_is_rejected() {
        let mut block = valid_db_waste();
        // measured 1 + declared 1 + estimated 2 = 4, one too many.
        block.declared_windows = 1;
        let errors = db_errors(block);
        assert!(
            errors.iter().any(|e| matches!(
                e,
                ValidationError::Aggregate { field, .. }
                    if *field == "database_waste.measured_windows"
            )),
            "got: {errors:?}"
        );
    }

    #[test]
    fn database_waste_absent_is_ok() {
        let mut agg = good_report(ReportIntent::Official, Confidentiality::Public).aggregate;
        agg.database_waste = None;
        let mut errors = Vec::new();
        validate_database_waste(&agg, &mut errors);
        assert!(errors.is_empty());
    }

    #[test]
    fn database_waste_valid_block_passes() {
        assert!(db_errors(valid_db_waste()).is_empty());
    }

    #[test]
    fn database_waste_non_finite_figure_rejected() {
        let mut db = valid_db_waste();
        db.energy_kwh = f64::NAN;
        let errors = db_errors(db);
        assert!(errors.iter().any(|e| matches!(
            e,
            ValidationError::Aggregate { field: "database_waste.energy_kwh", reason } if reason.contains("finite")
        )));
    }

    #[test]
    fn database_waste_negative_figure_rejected() {
        let mut db = valid_db_waste();
        db.canonical_waste_kgco2eq = Some(-1.0);
        let errors = db_errors(db);
        assert!(errors.iter().any(|e| matches!(
            e,
            ValidationError::Aggregate { field: "database_waste.canonical_waste_kgco2eq", reason } if reason.contains(">= 0")
        )));
    }

    #[test]
    fn database_waste_bad_model_tag_rejected() {
        let mut db = valid_db_waste();
        db.models = ["bad tag!".to_string()].into_iter().collect();
        let errors = db_errors(db);
        assert!(errors.iter().any(|e| matches!(
            e,
            ValidationError::Aggregate {
                field: "database_waste.models",
                ..
            }
        )));
    }

    #[test]
    fn database_waste_zero_windows_rejected() {
        let mut db = valid_db_waste();
        db.windows_with_figure = 0;
        db.measured_windows = 0;
        db.estimated_windows = 0;
        db.windows_with_carbon = 0;
        let errors = db_errors(db);
        assert!(errors.iter().any(|e| matches!(
            e,
            ValidationError::Aggregate {
                field: "database_waste.windows_with_figure",
                ..
            }
        )));
    }

    #[test]
    fn database_waste_split_mismatch_rejected() {
        let mut db = valid_db_waste();
        db.measured_windows = 1;
        db.estimated_windows = 1; // 1 + 1 != windows_with_figure (3)
        let errors = db_errors(db);
        assert!(errors.iter().any(|e| matches!(
            e,
            ValidationError::Aggregate {
                field: "database_waste.measured_windows",
                ..
            }
        )));
    }

    #[test]
    fn database_waste_carbon_exceeds_figure_rejected() {
        let mut db = valid_db_waste();
        db.windows_with_carbon = db.windows_with_figure + 1;
        let errors = db_errors(db);
        assert!(errors.iter().any(|e| matches!(
            e,
            ValidationError::Aggregate {
                field: "database_waste.windows_with_carbon",
                ..
            }
        )));
    }

    /// One measured, one modeled and one declared window, all in the
    /// totals, the shape a period with three host sources produces.
    fn in_total_db_waste() -> crate::report::periodic::schema::DatabaseWasteAggregate {
        crate::report::periodic::schema::DatabaseWasteAggregate {
            measured_energy_kwh: 0.2,
            modeled_energy_kwh: 0.3,
            declared_energy_kwh: 0.5,
            in_totals_energy_kwh: 1.0,
            models: ["alumet_rapl", "cloud_specpower", "database_specpower"]
                .into_iter()
                .map(String::from)
                .collect(),
            placements: ["dedicated", "shared"]
                .into_iter()
                .map(String::from)
                .collect(),
            windows_with_figure: 3,
            measured_windows: 1,
            modeled_windows: 1,
            declared_windows: 1,
            estimated_windows: 0,
            in_totals_windows: 3,
            ..valid_db_waste()
        }
    }

    fn rejects(db: crate::report::periodic::schema::DatabaseWasteAggregate, at: &str) -> bool {
        db_errors(db)
            .iter()
            .any(|e| matches!(e, ValidationError::Aggregate { field, .. } if *field == at))
    }

    #[test]
    fn an_in_total_block_with_four_buckets_passes() {
        let errors = db_errors(in_total_db_waste());
        assert!(errors.is_empty(), "got: {errors:?}");
    }

    #[test]
    fn in_total_and_modeled_energy_must_be_finite_and_non_negative() {
        for (at, value) in [
            ("database_waste.in_totals_energy_kwh", f64::INFINITY),
            ("database_waste.in_totals_energy_kwh", -0.1),
            ("database_waste.modeled_energy_kwh", f64::NAN),
            ("database_waste.modeled_energy_kwh", -0.1),
        ] {
            let mut db = in_total_db_waste();
            if at.ends_with("in_totals_energy_kwh") {
                db.in_totals_energy_kwh = value;
            } else {
                db.modeled_energy_kwh = value;
            }
            assert!(rejects(db, at), "{at} = {value}");
        }
    }

    #[test]
    fn in_total_energy_cannot_exceed_the_block_energy() {
        let mut db = in_total_db_waste();
        // Summation-order noise stays inside the tolerance.
        db.in_totals_energy_kwh = db.energy_kwh * (1.0 + 1e-12);
        assert!(!rejects(db.clone(), "database_waste.in_totals_energy_kwh"));
        db.in_totals_energy_kwh = db.energy_kwh * 1.01;
        assert!(rejects(db, "database_waste.in_totals_energy_kwh"));
    }

    #[test]
    fn in_total_windows_are_bounded_by_the_host_windows() {
        let mut db = in_total_db_waste();
        db.in_totals_windows = 4;
        assert!(rejects(db, "database_waste.in_totals_windows"));
        // An estimated window is the application-side share, never in the
        // totals as a host term.
        let mut db = in_total_db_waste();
        db.declared_windows = 0;
        db.estimated_windows = 1;
        assert!(rejects(db.clone(), "database_waste.in_totals_windows"));
        db.in_totals_windows = 2;
        assert!(!rejects(db, "database_waste.in_totals_windows"));
    }

    #[test]
    fn placements_are_dedicated_or_shared() {
        let mut db = in_total_db_waste();
        db.placements.insert("colocated".to_string());
        assert!(rejects(db, "database_waste.placements"));
    }

    #[test]
    fn the_four_bucket_split_must_match_the_windows() {
        let mut db = in_total_db_waste();
        db.modeled_windows = 2;
        assert!(rejects(db, "database_waste.measured_windows"));
    }

    /// An official report whose carbon total is operational 0.03 +
    /// embodied 0.005 + transport 0.001 + database 0.01 + broker 0.004.
    fn host_perimeter_report() -> PeriodicReport {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Public);
        r.aggregate.total_carbon_kgco2eq = 0.05;
        r.aggregate.carbon_breakdown = Some(CarbonBreakdown {
            operational_kgco2eq: Some(0.03),
            embodied_kgco2eq: Some(0.005),
            transport_kgco2eq: Some(0.001),
            database_kgco2eq: Some(0.01),
            messaging_kgco2eq: Some(0.004),
            ..Default::default()
        });
        r.methodology.calibration_inputs.carbon_methodologies =
            ["sci_v1_numerator+transport".to_string()].into();
        // The G2 application holds 0.5 kWh, each host block 1.0 kWh.
        r.aggregate.database_waste = Some(in_total_db_waste());
        r.aggregate.messaging_waste = Some(in_total_db_waste());
        r.aggregate.total_energy_kwh = 2.5;
        r
    }

    fn perimeter_errors(report: &PeriodicReport) -> Vec<ValidationError> {
        let mut errors = Vec::new();
        validate_host_perimeter(report, &mut errors);
        errors
    }

    fn rejects_at(report: &PeriodicReport, at: &str) -> bool {
        perimeter_errors(report)
            .iter()
            .any(|e| matches!(e, ValidationError::Aggregate { field, .. } if *field == at))
    }

    #[test]
    fn a_consistent_host_breakdown_passes() {
        let report = host_perimeter_report();
        assert!(perimeter_errors(&report).is_empty());
        assert!(validate_official(&report).is_ok());
    }

    #[test]
    fn a_forged_host_breakdown_is_rejected() {
        let mut report = host_perimeter_report();
        if let Some(b) = report.aggregate.carbon_breakdown.as_mut() {
            b.database_kgco2eq = Some(0.02);
        }
        assert!(rejects_at(&report, "carbon_breakdown"));
        for bad in [f64::NAN, -0.01] {
            let mut report = host_perimeter_report();
            if let Some(b) = report.aggregate.carbon_breakdown.as_mut() {
                b.messaging_kgco2eq = Some(bad);
            }
            assert!(rejects_at(&report, "carbon_breakdown.messaging_kgco2eq"));
            assert!(!rejects_at(&report, "carbon_breakdown"));
        }
    }

    #[test]
    fn the_sum_check_is_skipped_on_a_legacy_period_or_without_host_terms() {
        let mut report = host_perimeter_report();
        report.aggregate.total_carbon_kgco2eq = 0.06;
        assert!(rejects_at(&report, "carbon_breakdown"));
        report
            .methodology
            .calibration_inputs
            .carbon_methodologies
            .insert(METHODOLOGY_SCI_NUMERATOR.to_string());
        assert!(perimeter_errors(&report).is_empty());
        let mut report = host_perimeter_report();
        report.aggregate.total_carbon_kgco2eq = 0.06;
        if let Some(b) = report.aggregate.carbon_breakdown.as_mut() {
            b.database_kgco2eq = None;
            b.messaging_kgco2eq = None;
        }
        assert!(perimeter_errors(&report).is_empty());
    }

    #[test]
    fn a_host_carbon_term_needs_an_in_total_block() {
        // Carbon moved from operational into the database term keeps the
        // sum, but no in-total database window stands behind it.
        let mut report = host_perimeter_report();
        report.aggregate.database_waste = None;
        report.aggregate.total_energy_kwh = 1.5;
        assert!(rejects_at(&report, "carbon_breakdown.database_kgco2eq"));
        if let Some(db) = report.aggregate.messaging_waste.as_mut() {
            db.in_totals_windows = 0;
            db.in_totals_energy_kwh = 0.0;
        }
        assert!(rejects_at(&report, "carbon_breakdown.messaging_kgco2eq"));
        assert!(validate_official(&report).is_err());
    }

    #[test]
    fn in_total_energy_needs_an_in_total_window() {
        let mut db = in_total_db_waste();
        db.in_totals_windows = 0;
        assert!(rejects(db.clone(), "database_waste.in_totals_windows"));
        // An in-total window that billed nothing is legitimate.
        db.in_totals_windows = 1;
        db.in_totals_energy_kwh = 0.0;
        assert!(!rejects(db, "database_waste.in_totals_windows"));
    }

    #[test]
    fn in_total_host_energy_leaves_room_for_the_applications() {
        // The G2 application holds 0.5 kWh, the database block 0.3 kWh.
        let mut report = host_perimeter_report();
        report.aggregate.messaging_waste = None;
        if let Some(b) = report.aggregate.carbon_breakdown.as_mut() {
            b.messaging_kgco2eq = None;
            b.operational_kgco2eq = Some(0.034);
        }
        report.aggregate.database_waste =
            Some(crate::report::periodic::schema::DatabaseWasteAggregate {
                energy_kwh: 0.3,
                in_totals_energy_kwh: 0.3,
                ..in_total_db_waste()
            });
        report.aggregate.total_energy_kwh = 0.8;
        assert!(!rejects_at(&report, "total_energy_kwh"));
        report.aggregate.total_energy_kwh = 0.7;
        assert!(rejects_at(&report, "total_energy_kwh"));
        // Without an in-total share the bound is not checked.
        if let Some(db) = report.aggregate.database_waste.as_mut() {
            db.in_totals_energy_kwh = 0.0;
        }
        report.aggregate.total_energy_kwh = 0.1;
        assert!(!rejects_at(&report, "total_energy_kwh"));
    }

    /// An official report carrying all four period bounds and the model
    /// behind them. The sample total is 0.05 kg and its potential 0.01 kg.
    fn bounded_report() -> PeriodicReport {
        let mut r = good_report(ReportIntent::Official, Confidentiality::Internal);
        r.aggregate.total_carbon_kgco2eq_low = Some(0.01);
        r.aggregate.total_carbon_kgco2eq_high = Some(0.4);
        r.aggregate.estimated_optimization_potential_kgco2eq_low = Some(0.002);
        r.aggregate.estimated_optimization_potential_kgco2eq_high = Some(0.08);
        r.methodology.uncertainty_model = Some("ghg_lognormal_bounds_v1".to_string());
        r.methodology.uncertainty_factors =
            crate::report::periodic::schema::UncertaintyFactor::published();
        r
    }

    fn bounds_errors(report: &PeriodicReport) -> Vec<ValidationError> {
        let mut errors = Vec::new();
        validate_carbon_bounds(report, &mut errors);
        errors
    }

    fn rejected_fields(report: &PeriodicReport) -> Vec<&'static str> {
        bounds_errors(report)
            .iter()
            .filter_map(|e| match e {
                ValidationError::Aggregate { field, .. }
                | ValidationError::Methodology { field, .. } => Some(*field),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_report_with_ordered_bounds_and_their_model_validates() {
        let r = bounded_report();
        assert!(bounds_errors(&r).is_empty());
        validate_official(&r).expect("bounded official report");
        // A bound equal to its mid is legitimate, a window of exact zeros.
        let mut tight = bounded_report();
        tight.aggregate.total_carbon_kgco2eq_low = Some(tight.aggregate.total_carbon_kgco2eq);
        tight.aggregate.total_carbon_kgco2eq_high = Some(tight.aggregate.total_carbon_kgco2eq);
        assert!(bounds_errors(&tight).is_empty());
    }

    #[test]
    fn a_report_without_bounds_validates_without_the_model() {
        let mut r = bounded_report();
        r.aggregate.total_carbon_kgco2eq_low = None;
        r.aggregate.total_carbon_kgco2eq_high = None;
        r.aggregate.estimated_optimization_potential_kgco2eq_low = None;
        r.aggregate.estimated_optimization_potential_kgco2eq_high = None;
        r.methodology.uncertainty_model = None;
        r.methodology.uncertainty_factors.clear();
        assert!(bounds_errors(&r).is_empty());
        validate_official(&r).expect("a v1.8 shaped report");
    }

    #[test]
    fn bounds_outside_low_mid_high_are_rejected() {
        let mut r = bounded_report();
        r.aggregate.total_carbon_kgco2eq_low = Some(0.06);
        assert_eq!(rejected_fields(&r), ["total_carbon_kgco2eq_low"]);
        let mut r = bounded_report();
        r.aggregate.total_carbon_kgco2eq_high = Some(0.04);
        assert_eq!(rejected_fields(&r), ["total_carbon_kgco2eq_high"]);
        let mut r = bounded_report();
        r.aggregate.estimated_optimization_potential_kgco2eq_low = Some(0.011);
        assert_eq!(
            rejected_fields(&r),
            ["estimated_optimization_potential_kgco2eq_low"]
        );
        let mut r = bounded_report();
        r.aggregate.estimated_optimization_potential_kgco2eq_high = Some(0.009);
        assert_eq!(
            rejected_fields(&r),
            ["estimated_optimization_potential_kgco2eq_high"]
        );
        // The same rule reaches the official gate.
        let mut r = bounded_report();
        r.aggregate.total_carbon_kgco2eq_low = Some(0.06);
        assert!(validate_official(&r).is_err());
    }

    #[test]
    fn a_non_finite_or_negative_bound_is_rejected_once() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.001] {
            let mut r = bounded_report();
            r.aggregate.total_carbon_kgco2eq_high = Some(bad);
            r.aggregate.estimated_optimization_potential_kgco2eq_low = Some(bad);
            assert_eq!(
                rejected_fields(&r),
                [
                    "total_carbon_kgco2eq_high",
                    "estimated_optimization_potential_kgco2eq_low"
                ],
                "{bad}"
            );
        }
    }

    fn without_bounds(r: &mut PeriodicReport) {
        r.aggregate.total_carbon_kgco2eq_low = None;
        r.aggregate.total_carbon_kgco2eq_high = None;
        r.aggregate.estimated_optimization_potential_kgco2eq_low = None;
        r.aggregate.estimated_optimization_potential_kgco2eq_high = None;
    }

    #[test]
    fn bounds_and_their_model_come_together() {
        // Bounds without the model, and the factor table left without it.
        let mut r = bounded_report();
        r.methodology.uncertainty_model = None;
        assert_eq!(
            rejected_fields(&r),
            ["uncertainty_model", "uncertainty_factors"]
        );
        // The model and its table without any bound.
        let mut r = bounded_report();
        without_bounds(&mut r);
        assert_eq!(rejected_fields(&r), ["uncertainty_model"]);
        // A single bound is enough to demand the model, and the other three.
        let mut r = bounded_report();
        r.aggregate.total_carbon_kgco2eq_high = None;
        r.aggregate.estimated_optimization_potential_kgco2eq_low = None;
        r.aggregate.estimated_optimization_potential_kgco2eq_high = None;
        r.methodology.uncertainty_model = None;
        r.methodology.uncertainty_factors.clear();
        assert_eq!(
            rejected_fields(&r),
            [
                "total_carbon_kgco2eq_high",
                "estimated_optimization_potential_kgco2eq_low",
                "estimated_optimization_potential_kgco2eq_high",
                "uncertainty_model",
            ]
        );
    }

    #[test]
    fn a_partial_set_of_bounds_is_rejected_even_with_the_model() {
        // One of four.
        let mut r = bounded_report();
        r.aggregate.total_carbon_kgco2eq_high = None;
        r.aggregate.estimated_optimization_potential_kgco2eq_low = None;
        r.aggregate.estimated_optimization_potential_kgco2eq_high = None;
        assert_eq!(
            rejected_fields(&r),
            [
                "total_carbon_kgco2eq_high",
                "estimated_optimization_potential_kgco2eq_low",
                "estimated_optimization_potential_kgco2eq_high",
            ]
        );
        // Three of four, each one missing in turn.
        for missing in [
            "total_carbon_kgco2eq_low",
            "total_carbon_kgco2eq_high",
            "estimated_optimization_potential_kgco2eq_low",
            "estimated_optimization_potential_kgco2eq_high",
        ] {
            let mut r = bounded_report();
            let a = &mut r.aggregate;
            match missing {
                "total_carbon_kgco2eq_low" => a.total_carbon_kgco2eq_low = None,
                "total_carbon_kgco2eq_high" => a.total_carbon_kgco2eq_high = None,
                "estimated_optimization_potential_kgco2eq_low" => {
                    a.estimated_optimization_potential_kgco2eq_low = None;
                }
                _ => a.estimated_optimization_potential_kgco2eq_high = None,
            }
            assert_eq!(rejected_fields(&r), [missing]);
            assert!(validate_official(&r).is_err(), "{missing}");
        }
    }

    #[test]
    fn the_factor_table_comes_with_the_model() {
        let mut r = bounded_report();
        r.methodology.uncertainty_factors.clear();
        assert_eq!(rejected_fields(&r), ["uncertainty_factors"]);
        assert!(validate_official(&r).is_err());
        // A table left behind once the model and the bounds are gone.
        let mut r = bounded_report();
        without_bounds(&mut r);
        r.methodology.uncertainty_model = None;
        assert_eq!(rejected_fields(&r), ["uncertainty_factors"]);
    }
}
