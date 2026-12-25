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

/// The website signs this example as-is, so it must carry what the current
/// binary writes: the bounds around each central figure, the factor table
/// and crosswalk of this version, and no flat x2 band.
#[test]
fn example_official_public_g2_publishes_the_current_carbon_bounds() {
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
    assert_eq!(m.uncertainty_model.as_deref(), Some(UNCERTAINTY_MODEL));
    assert_eq!(m.uncertainty_factors, UncertaintyFactor::published());
    let crosswalk = m.standard_crosswalk.as_ref().expect("crosswalk");
    assert_eq!(crosswalk.caveats, StandardCrosswalk::esrs_e1().caveats);
    for text in r.notes.disclaimers.iter().chain(&crosswalk.caveats) {
        assert!(!text.contains("2x"), "{text}");
    }
}

/// A reader adds these up: the parts must match what the notes say of them.
#[test]
fn example_figures_agree_with_each_other() {
    for rel in [
        "docs/schemas/examples/example-internal-G1.json",
        "docs/schemas/examples/example-official-public-G2.json",
    ] {
        let r = load_example(rel);
        let a = &r.aggregate;
        let (kwh, kg) = r
            .applications
            .iter()
            .map(|app| match app {
                Application::G1(x) => (x.energy_kwh, x.carbon_kgco2eq),
                Application::G2(x) => (x.energy_kwh, x.carbon_kgco2eq),
            })
            .fold((0.0, 0.0), |(e, c), (x, y)| (e + x, c + y));
        let close = |x: f64, y: f64| assert!((x - y).abs() < 1e-3, "{rel}: {x} vs {y}");
        // Database and broker hosts are in the total and in no application.
        let hosts: f64 = [&a.database_waste, &a.messaging_waste]
            .into_iter()
            .flatten()
            .map(|block| block.in_totals_energy_kwh)
            .sum();
        close(kwh + hosts, a.total_energy_kwh);
        // Per-service carbon is operational only, so is the avoidable share. A
        // host in the totals is priced at the same intensity here.
        for tier in [&a.canonical_waste, &a.operational_waste] {
            close(tier.carbon_kgco2eq, tier.energy_kwh * kg / kwh);
        }
        let Some(breakdown) = &a.carbon_breakdown else {
            assert!(kg < a.total_carbon_kgco2eq, "{rel}: {kg}");
            continue;
        };
        close(kg, breakdown.operational_kgco2eq.expect("operational term"));
        let inputs = &r.methodology.calibration_inputs;
        let per_request = inputs.embodied_gco2_per_request.expect("coefficient");
        close(
            breakdown.embodied_kgco2eq.expect("embodied term"),
            per_request * a.total_requests as f64 / 1000.0,
        );
        // The official example shows both hosts, priced like the applications.
        for (block, term) in [
            (&a.database_waste, breakdown.database_kgco2eq),
            (&a.messaging_waste, breakdown.messaging_kgco2eq),
        ] {
            let block = block.as_ref().expect("host block");
            close(
                term.expect("host term"),
                block.in_totals_energy_kwh * kg / kwh,
            );
        }
        let terms = [
            breakdown.operational_kgco2eq,
            breakdown.embodied_kgco2eq,
            breakdown.database_kgco2eq,
            breakdown.messaging_kgco2eq,
        ];
        close(terms.into_iter().flatten().sum(), a.total_carbon_kgco2eq);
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

/// The official example publishes what the engine would derive from its own
/// figures: hosts in both waste tiers, and bounds from the published factors.
#[test]
fn the_official_example_carries_the_bounds_the_engine_derives() {
    use sentinel_core::score::carbon::IntensitySource;
    use sentinel_core::score::uncertainty::{
        Bounds, combine, embodied_factor, energy_factor, host_factor, intensity_factor, pue_factor,
    };

    const AWS_PUE: f64 = 1.15;
    let close = |x: f64, y: f64| assert!((x - y).abs() < 2e-3, "{x} vs {y}");
    let r = load_example("docs/schemas/examples/example-official-public-G2.json");
    let a = &r.aggregate;
    let breakdown = a.carbon_breakdown.as_ref().expect("breakdown");
    let hosts: Vec<_> = [
        (&a.database_waste, breakdown.database_kgco2eq),
        (&a.messaging_waste, breakdown.messaging_kgco2eq),
    ]
    .into_iter()
    .map(|(block, kg)| {
        let block = block.as_ref().expect("host block");
        let model = block.models.first().expect("model");
        (block, kg.expect("host carbon"), host_factor(model))
    })
    .collect();

    // Applications: the measured services and the proxy ones are two groups.
    let mut applications = Bounds::default();
    for app in &r.applications {
        let Application::G2(app) = app else {
            panic!("a G2 example")
        };
        let measured = a.per_service_measured_ratio[&app.service_name] > 0.5;
        let factor = combine(&[
            energy_factor(measured.then_some("cloud_specpower"), false),
            pue_factor(AWS_PUE),
            intensity_factor(IntensitySource::RealTime),
        ]);
        applications = applications.plus(Bounds::of(app.carbon_kgco2eq, factor));
    }
    let per_request = r
        .methodology
        .calibration_inputs
        .embodied_gco2_per_request
        .expect("coefficient");
    let embodied = Bounds::of(
        breakdown.embodied_kgco2eq.expect("embodied term"),
        embodied_factor(per_request),
    );
    let total = hosts
        .iter()
        .fold(applications.plus(embodied), |sum, (_, kg, factor)| {
            sum.plus(Bounds::of(*kg, *factor))
        });
    close(total.mid, a.total_carbon_kgco2eq);
    close(total.low, a.total_carbon_kgco2eq_low.expect("low"));
    close(total.high, a.total_carbon_kgco2eq_high.expect("high"));

    // Avoidable: the applications' share, plus the waste of each host.
    let waste_kg = |x: &sentinel_core::report::periodic::schema::DatabaseWasteAggregate| -> f64 {
        x.canonical_waste_kgco2eq.expect("host waste")
    };
    let app_kg = a.canonical_waste.carbon_kgco2eq
        - hosts.iter().map(|(block, ..)| waste_kg(block)).sum::<f64>();
    let app_kwh = a.canonical_waste.energy_kwh
        - hosts
            .iter()
            .map(|(block, ..)| block.canonical_waste_kwh)
            .sum::<f64>();
    let share = app_kg / applications.mid;
    close(
        app_kwh / (a.total_energy_kwh - hosts.iter().map(|(b, ..)| b.energy_kwh).sum::<f64>()),
        share,
    );
    assert!(
        (share - a.canonical_waste.waste_ratio).abs() < 5e-3,
        "{share}"
    );
    let potential = hosts
        .iter()
        .fold(applications.scaled(share), |sum, (block, _, factor)| {
            sum.plus(Bounds::of(waste_kg(block), *factor))
        });
    close(potential.mid, a.estimated_optimization_potential_kgco2eq);
    close(
        potential.low,
        a.estimated_optimization_potential_kgco2eq_low.expect("low"),
    );
    close(
        potential.high,
        a.estimated_optimization_potential_kgco2eq_high
            .expect("high"),
    );
}
