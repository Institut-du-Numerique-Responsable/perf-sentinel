//! Criterion benchmark over the worst-case rebuild of the cross-trace
//! correlation snapshot, the work a reader does under the correlator lock.
//!
//! 142 services fire together once a second for 200 s, so every one of the
//! 10 011 ordered pairs is a candidate with N = K = 200 sources, the largest
//! count the exact tail solves (`EXACT_MAX_SOURCES`). Each candidate then
//! runs the full O(N·K) dynamic programme. Run with
//! `cargo bench -p perf-sentinel-core --bench correlator`.

use std::hint::black_box;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use sentinel_core::detect::correlate_cross::{CorrelationConfig, CrossTraceCorrelator};
use sentinel_core::detect::{Confidence, Finding, FindingType, Pattern, Severity};

/// Aligned on the default 300 s half window, so all rounds share a bucket.
const T0: u64 = 1_800_000_000_000;
/// 142 · 141 / 2 = 10 011 pairs, just over the default pair cap.
const SERVICES: usize = 142;
const ROUNDS: u32 = 200;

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

criterion_group!(benches, bench_rebuild);
criterion_main!(benches);
