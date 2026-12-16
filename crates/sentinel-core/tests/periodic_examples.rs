//! Structural and validator-level checks on the published example
//! reports in `docs/schemas/examples/`. JSON Schema validation itself
//! is exercised by external tooling (CI matrix, future
//! `--features schema-test` job). The Rust tests here guarantee that
//! the canonical examples remain parseable and obey the official-intent
//! validator.

use core::assert_matches;
use std::path::PathBuf;

use sentinel_core::report::periodic::schema::{
    Application, Confidentiality, PeriodicReport, ReportIntent, StandardCrosswalk,
    UncertaintyFactor,
};
use sentinel_core::report::periodic::{compute_content_hash, validate_official};
use sentinel_core::score::uncertainty::UNCERTAINTY_MODEL;

fn workspace_doc(rel: &str) -> PathBuf {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    PathBuf::from(manifest_dir).join("..").join("..").join(rel)
}

fn load_example(rel: &str) -> PeriodicReport {
    let path = workspace_doc(rel);
    let raw =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()))
}

#[test]
fn example_internal_g1_parses_and_validates() {
    let r = load_example("docs/schemas/examples/example-internal-G1.json");
    assert_eq!(r.schema_version, "perf-sentinel-report/v1.2");
    assert_matches!(r.report_metadata.intent, ReportIntent::Internal);
    assert_matches!(
        r.report_metadata.confidentiality_level,
        Confidentiality::Internal
    );
    assert!(
        r.applications
            .iter()
            .all(|a| matches!(a, Application::G1(_)))
    );
    // Internal intent: validator is permissive.
    validate_official(&r).expect("internal intent must pass");
    // Hash recomputation should yield a well-formed value.
    let hash = compute_content_hash(&r).expect("hash succeeds");
    assert!(hash.starts_with("sha256:"));
    assert_eq!(hash.len(), 7 + 64);
}

#[test]
fn example_official_public_g2_parses_and_validates() {
    let r = load_example("docs/schemas/examples/example-official-public-G2.json");
    assert_eq!(r.schema_version, "perf-sentinel-report/v1.9");
    assert_matches!(r.report_metadata.intent, ReportIntent::Official);
    assert_matches!(
        r.report_metadata.confidentiality_level,
        Confidentiality::Public
    );
    assert!(
        r.applications
            .iter()
            .all(|a| matches!(a, Application::G2(_)))
    );
    validate_official(&r).expect("official public example must pass validator");
    let hash = compute_content_hash(&r).expect("hash succeeds");
    // Baked, so disclose-pdf and verify-hash take the example as it is.
    assert_eq!(hash, r.integrity.content_hash);
}

/// The rows `ghg_lognormal_bounds_v2` changed, as `ghg_lognormal_bounds_v1`
/// published them: `(term, low, high, source)`.
const V1_ROWS: [(&str, f64, f64, &str); 3] = [
    (
        "energy_io_proxy",
        10.0,
        10.0,
        "Moawad 2026 (preprint); Spanergy 2026 (preprint)",
    ),
    (
        "energy_rapl",
        1.5,
        1.5,
        "Hackenberg 2015; Jay 2023; McCullough 2011",
    ),
    ("host_measured_alumet", 1.0, 2.0, ""),
];

/// The factor table `model` published: the current one, or the v1 table,
/// which is the current one with the [`V1_ROWS`].
fn factor_table_of(model: &str) -> Vec<UncertaintyFactor> {
    let mut table = UncertaintyFactor::published();
    if model == "ghg_lognormal_bounds_v1" {
        for (term, low, high, source) in V1_ROWS {
            let row = table.iter_mut().find(|r| r.term == term).expect(term);
            (row.low_factor, row.high_factor, row.source) = (low, high, source.to_string());
        }
    } else {
        assert_eq!(model, UNCERTAINTY_MODEL, "unknown model {model}");
    }
    table
}

/// The website signs this example as-is, so it must carry what the binary it
/// names wrote: the bounds around each central figure, the factor table and
/// crosswalk of its model, and no flat x2 band. It is frozen at 0.51.1, which
/// wrote `ghg_lognormal_bounds_v1`, until a release re-baselines it.
#[test]
fn example_official_public_g2_publishes_the_carbon_bounds_of_its_model() {
    let r = load_example("docs/schemas/examples/example-official-public-G2.json");
    let a = &r.aggregate;
    let bracket = |low: Option<f64>, mid: f64, high: Option<f64>| {
        let (low, high) = (low.expect("low bound"), high.expect("high bound"));
        assert!(low < mid && mid < high, "{low} < {mid} < {high}");
    };
    bracket(
        a.total_carbon_kgco2eq_low,
        a.total_carbon_kgco2eq,
        a.total_carbon_kgco2eq_high,
    );
    bracket(
        a.estimated_optimization_potential_kgco2eq_low,
        a.estimated_optimization_potential_kgco2eq,
        a.estimated_optimization_potential_kgco2eq_high,
    );
    let m = &r.methodology;
    let model = m.uncertainty_model.as_deref().expect("uncertainty model");
    assert_eq!(m.uncertainty_factors, factor_table_of(model));
    let crosswalk = m.standard_crosswalk.as_ref().expect("crosswalk");
    let current_caveats: Vec<String> = StandardCrosswalk::esrs_e1()
        .caveats
        .iter()
        .map(|c| c.replace(UNCERTAINTY_MODEL, model))
        .collect();
    assert_eq!(crosswalk.caveats, current_caveats);
    for text in r.notes.disclaimers.iter().chain(&crosswalk.caveats) {
        assert!(!text.contains("2x"), "{text}");
    }
}

#[test]
fn example_hashes_are_deterministic() {
    let g1 = load_example("docs/schemas/examples/example-internal-G1.json");
    let g2 = load_example("docs/schemas/examples/example-official-public-G2.json");
    let h1a = compute_content_hash(&g1).unwrap();
    let h1b = compute_content_hash(&g1).unwrap();
    let h2a = compute_content_hash(&g2).unwrap();
    let h2b = compute_content_hash(&g2).unwrap();
    assert_eq!(h1a, h1b);
    assert_eq!(h2a, h2b);
    assert_ne!(h1a, h2a, "different examples should hash differently");
}

#[test]
fn example_internal_g1_has_all_quality_signal_fields() {
    let r = load_example("docs/schemas/examples/example-internal-G1.json");
    assert!(r.aggregate.period_coverage > 0.0);
    assert!(r.aggregate.runtime_windows_count > 0);
    assert!(!r.aggregate.binary_versions.is_empty());
    assert!(!r.aggregate.per_service_energy_models.is_empty());
    assert!(!r.aggregate.per_service_measured_ratio.is_empty());
    assert!(!r.report_metadata.binary_version.is_empty());
    assert!(r.methodology.calibration_inputs.calibration_applied);
}

#[test]
fn example_official_public_g2_has_all_quality_signal_fields() {
    let r = load_example("docs/schemas/examples/example-official-public-G2.json");
    assert!(r.aggregate.period_coverage >= 0.75);
    assert!(r.aggregate.runtime_windows_count > 0);
    assert!(!r.aggregate.binary_versions.is_empty());
    assert!(!r.aggregate.per_service_energy_models.is_empty());
    assert!(!r.aggregate.per_service_measured_ratio.is_empty());
}

#[test]
fn example_disclaimers_include_quality_signals() {
    let r = load_example("docs/schemas/examples/example-internal-G1.json");
    let combined = r.notes.disclaimers.join(" ");
    assert!(combined.contains("Calibration applied"));
    assert!(combined.contains("multiple perf-sentinel binary versions"));
    assert!(combined.contains("Temporal coverage"));
}

#[test]
fn examples_carry_v1_2_continuity_and_provenance_fields() {
    for rel in [
        "docs/schemas/examples/example-internal-G1.json",
        "docs/schemas/examples/example-official-public-G2.json",
    ] {
        let r = load_example(rel);
        let tc = &r.aggregate.temporal_coverage;
        assert!(
            !tc.is_default(),
            "{rel}: temporal_coverage must be populated"
        );
        assert!((0.0..=1.0).contains(&tc.temporal_coverage));
        assert_eq!(tc.days_in_period, r.period.days_covered);
        assert!(tc.observed_days <= tc.days_in_period);
        let basis = r
            .scope_manifest
            .coverage_basis
            .as_ref()
            .unwrap_or_else(|| panic!("{rel}: coverage_basis must be present"));
        assert!(
            basis
                .machine_derived
                .iter()
                .any(|f| f == "coverage_percentage")
        );
    }
}

#[test]
fn nested_carbon_and_chain_objects_require_their_core_fields() {
    let path = workspace_doc("docs/schemas/perf-sentinel-report-v1.json");
    let schema: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    // Every carbon_breakdown term is optional since 0.9.25: absent when
    // zero, so unmeasured never reads as measured at zero.
    assert_eq!(
        schema["$defs"]["Aggregate"]["properties"]["carbon_breakdown"]["required"],
        serde_json::Value::Null
    );
    assert_eq!(
        schema["$defs"]["Integrity"]["properties"]["trace_integrity_chain"]["required"],
        serde_json::json!([
            "windows_verified",
            "windows_unchained",
            "breaks",
            "breaks_outside_period"
        ])
    );
}
