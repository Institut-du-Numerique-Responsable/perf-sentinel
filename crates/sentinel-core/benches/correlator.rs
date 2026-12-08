//! Criterion benchmarks over the rebuild of the cross-trace correlation
//! snapshot, the work a reader does under the correlator lock.
//!
//! In the default 10 min window, 142 services fire together once a second
//! for 200 s, so every one of the 10 011 ordered pairs is a candidate with
//! N = K = 200 sources, the largest count the exact tail solves
//! (`EXACT_MAX_SOURCES`). Each candidate then runs the full O(N·K) dynamic
//! programme. In a 1-day window, the same services fire together once per
//! 30 s stratum for the whole day, so each candidate walks 2 880 occupied
//! strata. Run with `cargo bench -p perf-sentinel-core --bench correlator`.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, SamplingMode, criterion_group, criterion_main};
use sentinel_core::detect::correlate_cross::{CorrelationConfig, CrossTraceCorrelator};
use sentinel_core::detect::{Confidence, Finding, FindingType, Pattern, Severity};

/// Aligned on the default 300 s half window, so all rounds share a bucket.
const T0: u64 = 1_800_000_000_000;
/// 142 · 141 / 2 = 10 011 pairs, just over the default pair cap.
const SERVICES: usize = 142;
const ROUNDS: u32 = 200;
/// A 1-day window, aligned on its 12 h half window.
const DAY_MS: u64 = 86_400_000;
const T0_DAY: u64 = 41_667 * (DAY_MS / 2);
/// One round per 30 s stratum of the day.
const DAY_ROUNDS: u32 = 2_880;

fn finding(service: usize) -> Finding {
    Finding {
        finding_type: FindingType::NPlusOneSql,
        severity: Severity::Warning,
        trace_id: format!("trace-{service}"),
        service: format!("svc-{service:03}"),
        grouping: Vec::new(),
        source_endpoint: "POST /api/test".to_string(),
        pattern: Pattern {
            template: "SELECT * FROM t WHERE id = ?".to_string(),
            occurrences: 5,
            window_ms: 200,
            distinct_params: 5,
            ..Default::default()
        },
        suggestion: "batch".to_string(),
        // Unparsable on purpose: the correlator then stamps it at ingest time.
        first_timestamp: String::new(),
        last_timestamp: String::new(),
        green_impact: None,
        confidence: Confidence::default(),
        classification_method: None,
        code_location: None,
        instrumentation_scopes: Vec::new(),
        suggested_fix: None,
        signature: String::new(),
    }
}

/// A correlator holding the worst case, its snapshot not yet built.
fn saturated() -> CrossTraceCorrelator {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        enabled: true,
        // A short lag and no skew keep only the current round on the horizon.
        lag_threshold_ms: 10,
        ingest_skew_ms: 0,
        max_tracked_pairs: 20_000,
        ..Default::default()
    });
    for round in 0..ROUNDS {
        let t = T0 + u64::from(round) * 1_000;
        let batch: Vec<Finding> = (0..SERVICES).map(finding).collect();
        let _ = correlator.ingest(&batch, t);
    }
    correlator
}

/// A correlator whose 10 011 candidates each have a source in every
/// stratum of a 1-day window, its snapshot not yet built.
fn day_long() -> CrossTraceCorrelator {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        enabled: true,
        window_ms: DAY_MS,
        lag_threshold_ms: 10,
        ingest_skew_ms: 0,
        max_tracked_pairs: 20_000,
        ..Default::default()
    });
    let batch: Vec<Finding> = (0..SERVICES).map(finding).collect();
    for round in 0..DAY_ROUNDS {
        let _ = correlator.ingest(&batch, T0_DAY + u64::from(round) * 30_000);
    }
    correlator
}

fn bench_long_window(c: &mut Criterion) {
    let end = T0_DAY + u64::from(DAY_ROUNDS) * 30_000;
    let published = day_long().active_correlations(end);
    assert_eq!(published.len(), SERVICES * (SERVICES - 1) / 2);
    assert!(
        published
            .iter()
            .all(|p| p.co_occurrence_count == DAY_ROUNDS)
    );
    let mut group = c.benchmark_group("correlator");
    group.sample_size(10);
    // Building the state takes longer than the rebuild: one build per sample.
    group.sampling_mode(SamplingMode::Flat);
    group.bench_function("snapshot_rebuild_10k_pairs_1d_window", |b| {
        b.iter_batched_ref(
            day_long,
            |correlator| black_box(correlator.active_correlations(end)),
            BatchSize::PerIteration,
        );
    });
    group.finish();
}

fn bench_rebuild(c: &mut Criterion) {
    // Guard the shape: every pair is a published candidate at N = K = 200.
    let published = saturated().active_correlations(T0 + 200_000);
    assert_eq!(published.len(), SERVICES * (SERVICES - 1) / 2);
    assert!(
        published
            .iter()
            .all(|p| p.co_occurrence_count == ROUNDS && p.source_total_occurrences == ROUNDS)
    );
    let mut group = c.benchmark_group("correlator");
    group.sample_size(10);
    group.bench_function("snapshot_rebuild_10k_pairs_n200_k200", |b| {
        b.iter_batched_ref(
            saturated,
            |correlator| black_box(correlator.active_correlations(T0 + 200_000)),
            BatchSize::PerIteration,
        );
    });
    group.finish();
}

criterion_group!(benches, bench_rebuild, bench_long_window);
criterion_main!(benches);
