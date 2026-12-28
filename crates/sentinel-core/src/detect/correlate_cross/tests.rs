use super::*;

fn make_finding(service: &str, finding_type: FindingType, template: &str) -> Finding {
    Finding {
        finding_type,
        severity: crate::detect::Severity::Warning,
        trace_id: format!("trace-{service}"),
        service: service.to_string(),
        grouping: Vec::new(),
        source_endpoint: "POST /api/test".to_string(),
        pattern: crate::detect::Pattern {
            template: template.to_string(),
            occurrences: 5,
            window_ms: 200,
            distinct_params: 5,
            ..Default::default()
        },
        suggestion: "batch".to_string(),
        first_timestamp: "2025-07-10T14:32:01.000Z".to_string(),
        last_timestamp: "2025-07-10T14:32:01.200Z".to_string(),
        green_impact: None,
        confidence: crate::detect::Confidence::default(),
        classification_method: None,
        code_location: None,
        instrumentation_scopes: Vec::new(),
        suggested_fix: None,
        signature: String::new(),
    }
}

/// Stamp `f` with event time `t`.
fn at(mut f: Finding, t: u64) -> Finding {
    f.first_timestamp = crate::time::millis_to_iso8601(t);
    f
}

/// Ingest `findings` at `t` with event time = ingest time.
fn ingest_at(correlator: &mut CrossTraceCorrelator, findings: &[Finding], t: u64) -> usize {
    let stamped: Vec<Finding> = findings.iter().cloned().map(|f| at(f, t)).collect();
    correlator.ingest(&stamped, t)
}

/// A correlator with the permissive thresholds the cap/admission
/// tests share (long lag window, count 1, confidence 0), varying
/// only `max_tracked_pairs`.
fn capped_correlator(max_tracked_pairs: usize) -> CrossTraceCorrelator {
    CrossTraceCorrelator::new(CorrelationConfig {
        max_tracked_pairs,
        lag_threshold_ms: 100_000,
        min_co_occurrences: 1,
        min_confidence: 0.0,
        fdr_alpha: 1.0,
        ..Default::default()
    })
}

/// `n` findings each from a distinct service and template, so every
/// cross-service pair is new (the wide-topology stress shape).
fn wide_batch(n: usize) -> Vec<Finding> {
    (0..n)
        .map(|i| {
            make_finding(
                &format!("svc-{i:03}"),
                FindingType::NPlusOneSql,
                &format!("tpl-{i:03}"),
            )
        })
        .collect()
}

#[test]
fn detects_simple_a_then_b_pattern() {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        min_co_occurrences: 2,
        min_confidence: 0.5,
        fdr_alpha: 1.0,
        lag_threshold_ms: 5_000,
        ..Default::default()
    });

    // Simulate 5 occurrences of A followed by B within lag threshold.
    for i in 0..5 {
        let t = 1_000_000 + i * 10_000;
        let fa = make_finding("order-svc", FindingType::NPlusOneSql, "SELECT * FROM t");
        let _ = ingest_at(&mut correlator, &[fa], t);
        let fb = make_finding("payment-svc", FindingType::PoolSaturation, "payment-svc");
        let _ = ingest_at(&mut correlator, &[fb], t + 2_000);
    }

    let correlations = read_now(&mut correlator);
    assert!(
        !correlations.is_empty(),
        "expected at least one correlation"
    );
    let c = &correlations[0];
    assert_eq!(c.source.service, "order-svc");
    assert_eq!(c.target.service, "payment-svc");
    assert!(c.co_occurrence_count >= 2);
    assert!(c.confidence > 0.0);
    // `make_finding` sets trace_id to "trace-<service>", and the
    // target-side finding drives the trace id recorded on the
    // pair. Every B-ingest was keyed on payment-svc, so the
    // surfaced sample trace must match that.
    assert_eq!(
        c.sample_trace_id.as_deref(),
        Some("trace-payment-svc"),
        "correlator must record the latest target-side trace id on each pair"
    );
    assert_eq!(c.source_sample_trace_id.as_deref(), Some("trace-order-svc"));
}

#[test]
fn sample_trace_id_truncated_to_max_bytes() {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        min_co_occurrences: 1,
        min_confidence: 0.1,
        fdr_alpha: 1.0,
        lag_threshold_ms: 5_000,
        ..Default::default()
    });

    // Build a finding with an oversized trace id. The correlator
    // must cap what it records so exported reports stay bounded.
    let oversized = "a".repeat(MAX_SAMPLE_TRACE_ID_BYTES * 4);
    let mut fa = make_finding("order-svc", FindingType::NPlusOneSql, "SELECT 1");
    fa.trace_id = oversized.clone();
    let _ = ingest_at(&mut correlator, std::slice::from_ref(&fa), 1_000);
    let mut fb = make_finding("payment-svc", FindingType::PoolSaturation, "svc");
    fb.trace_id = oversized.clone();
    let _ = ingest_at(&mut correlator, &[fb], 2_000);
    // Second round so the pair clears the min_co_occurrences floor.
    let _ = ingest_at(&mut correlator, &[fa], 3_000);
    let mut fb2 = make_finding("payment-svc", FindingType::PoolSaturation, "svc");
    fb2.trace_id = oversized;
    let _ = ingest_at(&mut correlator, &[fb2], 4_000);

    let correlations = read_now(&mut correlator);
    let c = correlations.first().expect("expected one correlation");
    let id = c.sample_trace_id.as_deref().expect("sample trace id set");
    assert!(
        id.len() <= MAX_SAMPLE_TRACE_ID_BYTES,
        "sample_trace_id must be truncated to {} bytes, got {}",
        MAX_SAMPLE_TRACE_ID_BYTES,
        id.len()
    );
    let source_id = c
        .source_sample_trace_id
        .as_deref()
        .expect("source sample trace id set");
    assert_eq!(source_id.len(), MAX_SAMPLE_TRACE_ID_BYTES);
}

#[test]
fn same_service_not_correlated() {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        min_co_occurrences: 2,
        min_confidence: 0.1,
        fdr_alpha: 1.0,
        ..Default::default()
    });

    // Findings from the same service should not be correlated.
    for i in 0..5 {
        let t = 1_000_000 + i * 10_000;
        let fa = make_finding("order-svc", FindingType::NPlusOneSql, "SELECT * FROM t");
        let fb = make_finding("order-svc", FindingType::RedundantSql, "SELECT * FROM t");
        let _ = ingest_at(&mut correlator, &[fa, fb], t);
    }

    let correlations = read_now(&mut correlator);
    assert!(
        correlations.is_empty(),
        "same-service findings should not be correlated"
    );
}

#[test]
fn eviction_removes_stale_entries() {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        window_ms: 10_000,
        min_co_occurrences: 1,
        min_confidence: 0.1,
        fdr_alpha: 1.0,
        ..Default::default()
    });

    let fa = make_finding("order-svc", FindingType::NPlusOneSql, "SELECT 1");
    let _ = ingest_at(&mut correlator, &[fa], 1_000);
    let fb = make_finding("payment-svc", FindingType::PoolSaturation, "payment-svc");
    let _ = ingest_at(&mut correlator, &[fb], 2_000);

    // After window expires, occurrences are evicted.
    let fa2 = make_finding("other-svc", FindingType::SlowSql, "SELECT 2");
    let _ = ingest_at(&mut correlator, &[fa2], 100_000);

    assert!(
        correlator.occurrences.len() <= 2,
        "stale entries should be evicted"
    );
}

#[test]
fn max_tracked_pairs_enforced() {
    let mut correlator = capped_correlator(5);

    // Create many distinct pairs, summing the reported evictions.
    let mut evicted_total = 0;
    for i in 0..20 {
        let fa = make_finding(
            &format!("svc-a-{i}"),
            FindingType::NPlusOneSql,
            &format!("tpl-{i}"),
        );
        evicted_total += ingest_at(&mut correlator, &[fa], 1000);
        let fb = make_finding(
            &format!("svc-b-{i}"),
            FindingType::RedundantSql,
            &format!("tpl-{i}"),
        );
        evicted_total += ingest_at(&mut correlator, &[fb], 1001);
    }

    assert!(
        correlator.pair_counts.len() <= 5,
        "pair count should be capped at max_tracked_pairs"
    );
    assert!(
        evicted_total > 0,
        "cap trips should report the evicted pair count"
    );
}

#[test]
fn wide_topology_single_batch_stays_at_cap() {
    // One batch of findings from many distinct services must not
    // insert every cross-service pair before the batch-end eviction
    // runs, which would explode the map (and the process RSS) inside
    // a single ingest call. Admission control bounds it at the cap.
    let mut correlator = capped_correlator(50);
    let findings = wide_batch(200);

    let lost = ingest_at(&mut correlator, &findings, 1_000);

    assert!(
        correlator.pair_counts.len() <= 50,
        "pair map must never exceed the cap inside one batch, got {}",
        correlator.pair_counts.len()
    );
    assert!(
        lost > 0,
        "pairs lost to the cap must be reported for the eviction counter"
    );
}

#[test]
fn admission_pressure_frees_room_for_the_next_batch() {
    // Refused newcomers must trigger a batch-end eviction (lowest
    // co-occurrence first) so the next batch admits new pairs,
    // instead of early-window noise squatting the map until TTL.
    let mut correlator = capped_correlator(50);
    let batch = wide_batch(200);
    let lost = ingest_at(&mut correlator, &batch, 1_000);
    assert!(lost > 0, "the wide batch must hit the cap");
    assert!(
        correlator.pair_counts.len() <= 45,
        "batch-end eviction must leave headroom below the cap, got {}",
        correlator.pair_counts.len()
    );

    // Past the lag threshold so the fresh pair only matches itself,
    // not the 200 occurrences still in the window.
    let before = correlator.pair_counts.len();
    let fa = make_finding("svc-new-a", FindingType::NPlusOneSql, "tpl-new");
    let fb = make_finding("svc-new-b", FindingType::RedundantSql, "tpl-new");
    assert_eq!(ingest_at(&mut correlator, &[fa], 200_000), 0);
    assert_eq!(ingest_at(&mut correlator, &[fb], 200_001), 0);
    assert!(
        correlator.pair_counts.len() > before,
        "a fresh pair must be admitted after the eviction freed room"
    );
}

#[test]
fn cap_zero_refuses_everything_without_panicking() {
    // max_tracked_pairs = 0 passes config validation: every pair is
    // refused, the map stays empty, and the batch-end eviction must
    // not panic on the empty selection.
    let mut correlator = capped_correlator(0);
    let fa = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let fb = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    assert_eq!(ingest_at(&mut correlator, &[fa], 1_000), 0);
    assert_eq!(
        ingest_at(&mut correlator, &[fb], 1_001),
        1,
        "one distinct pair refused"
    );
    assert!(correlator.pair_counts.is_empty());
}

#[test]
fn refused_pairs_count_distinct_keys_not_occurrences() {
    // One source endpoint with several occurrences inside the lag
    // window must count a refused pair once per batch, not once per
    // matching occurrence.
    let mut correlator = capped_correlator(0);
    let fa = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    for i in 0..5 {
        assert_eq!(
            ingest_at(&mut correlator, std::slice::from_ref(&fa), 1_000 + i),
            0
        );
    }
    let fb = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    assert_eq!(
        ingest_at(&mut correlator, &[fb], 1_010),
        1,
        "five matching occurrences of the same refused pair must count once"
    );
}

#[test]
fn refused_pairs_stops_collecting_at_the_ceiling_but_keeps_counting() {
    // A wide topology walks the cross product of the batch and the
    // horizon, so the set has to stop growing while the figure it
    // feeds still counts every refused pair.
    let mut refused = RefusedPairs::default();
    let extra = 500;
    // Distinct keys only up to the ceiling, then the same key again,
    // to cover both the dedup below the ceiling and the documented
    // degradation above it.
    let key_for = |i: usize| PairKey {
        source: Arc::new(CorrelationEndpoint {
            finding_type: FindingType::NPlusOneSql,
            service: format!("svc-{i}"),
            template: "tpl".to_string(),
            grouping_key: None,
            grouping_value: None,
        }),
        target: Arc::new(CorrelationEndpoint {
            finding_type: FindingType::RedundantSql,
            service: "target".to_string(),
            template: "tpl".to_string(),
            grouping_key: None,
            grouping_value: None,
        }),
    };
    // The same pair twice, well under the ceiling: counted once.
    refused.record(key_for(0));
    refused.record(key_for(0));
    assert_eq!(
        refused.total(),
        1,
        "a repeated pair counts once below the ceiling"
    );

    let mut refused = RefusedPairs::default();
    for i in 0..(RefusedPairs::CEILING + extra) {
        refused.record(key_for(i));
    }

    assert_eq!(
        refused.seen.len(),
        RefusedPairs::CEILING,
        "the set must stop growing at the ceiling"
    );
    assert_eq!(
        refused.total(),
        RefusedPairs::CEILING + extra,
        "every refusal must still reach the counter"
    );

    // Past the ceiling the dedup is gone, which the doc calls
    // overstating rather than hiding: a key already in the set
    // counts again.
    let before = refused.total();
    refused.record(key_for(0));
    assert_eq!(
        refused.total(),
        before + 1,
        "above the ceiling a known pair counts again"
    );
}

#[test]
fn confidence_never_exceeds_one_when_targets_outnumber_sources() {
    // Two source occurrences one lag apart, then three targets, the first
    // inside both lag windows. Scoring one co-occurrence per (source, target)
    // couple would push confidence past 100% on this shape ("conf 150%"
    // in a live report).
    let mut correlator = capped_correlator(CorrelationConfig::default().max_tracked_pairs);
    // A closer second occurrence would join the first one's burst.
    let lag = correlator.config.lag_threshold_ms;
    let fa = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    for i in 0..2 {
        assert_eq!(
            ingest_at(&mut correlator, std::slice::from_ref(&fa), 1_000 + i * lag),
            0
        );
    }
    let fb = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    for i in 0..3 {
        assert_eq!(
            ingest_at(&mut correlator, std::slice::from_ref(&fb), 1_000 + lag + i),
            0
        );
    }

    let correlations = read_now(&mut correlator);
    let pair = correlations
        .iter()
        .find(|c| c.source.service == "svc-a" && c.target.service == "svc-b")
        .expect("svc-a -> svc-b pair");
    assert_eq!(
        pair.co_occurrence_count, 2,
        "each source occurrence counts once, not once per following target"
    );
    assert_eq!(pair.source_total_occurrences, 2);
    assert!(
        pair.confidence <= 1.0,
        "confidence must stay in [0, 1], got {}",
        pair.confidence
    );
}

#[test]
fn long_lived_pair_confidence_does_not_saturate_at_one() {
    // Lifetime counting would make every mature pair report exactly
    // 1.0: the count grows forever while the denominator only spans
    // the window. With window-scoped counts, a pair co-occurring on
    // half its source occurrences stays near 0.5 however long it lives.
    let window_ms = CorrelationConfig::default().window_ms;
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        lag_threshold_ms: 1_000,
        min_co_occurrences: 1,
        min_confidence: 0.0,
        fdr_alpha: 1.0,
        ..Default::default()
    });
    let fa = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let fb = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    // Two windows' worth of rounds. Per round, one source inside the
    // target's lag window and one far outside it: half the sources
    // co-occur.
    let round_gap = window_ms / 4;
    for round in 0..8u64 {
        let t = 1_000 + round * round_gap;
        assert_eq!(ingest_at(&mut correlator, std::slice::from_ref(&fa), t), 0);
        assert_eq!(
            ingest_at(&mut correlator, std::slice::from_ref(&fb), t + 20),
            0
        );
        assert_eq!(
            ingest_at(&mut correlator, std::slice::from_ref(&fa), t + 5_000),
            0
        );
    }
    let correlations = read_now(&mut correlator);
    let pair = correlations
        .iter()
        .find(|c| c.source.service == "svc-a")
        .expect("pair");
    assert!(
        pair.confidence < 0.9,
        "a pair co-occurring on half its sources must not read as certain, got {}",
        pair.confidence
    );
}

#[test]
fn quiesced_pair_decays_while_unrelated_traffic_continues() {
    // One window after its last co-occurrence a quiet pair is gone, however busy the daemon.
    let window_ms = CorrelationConfig::default().window_ms;
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        lag_threshold_ms: 1_000,
        min_co_occurrences: 1,
        min_confidence: 0.0,
        fdr_alpha: 1.0,
        ..Default::default()
    });
    let fa = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let fb = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    assert_eq!(
        ingest_at(&mut correlator, std::slice::from_ref(&fa), 1_000),
        0
    );
    assert_eq!(
        ingest_at(&mut correlator, std::slice::from_ref(&fb), 1_020),
        0
    );
    assert_eq!(read_now(&mut correlator).len(), 1);

    // The pair goes quiet, unrelated services keep the daemon busy.
    let fc = make_finding("svc-c", FindingType::SlowSql, "other");
    let t = 1_020 + window_ms + 1;
    assert_eq!(ingest_at(&mut correlator, std::slice::from_ref(&fc), t), 0);
    assert!(
        read_now(&mut correlator).is_empty(),
        "a pair with no co-occurrence in the last window must not survive"
    );
}

#[test]
fn windowed_count_never_covers_more_than_one_window() {
    // The two-bucket sum spans at most one window.
    let window_ms = CorrelationConfig::default().window_ms;
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        lag_threshold_ms: 1_000,
        min_co_occurrences: 1,
        min_confidence: 0.0,
        fdr_alpha: 1.0,
        ..Default::default()
    });
    let fa = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let fb = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    // One co-occurrence every 0.95 half-window: a true window holds
    // at most 3 of them.
    let interval = window_ms / 2 * 95 / 100;
    for round in 0..10u64 {
        let t = 1_000 + round * interval;
        assert_eq!(ingest_at(&mut correlator, std::slice::from_ref(&fa), t), 0);
        assert_eq!(
            ingest_at(&mut correlator, std::slice::from_ref(&fb), t + 20),
            0
        );
    }
    let correlations = read_now(&mut correlator);
    let pair = correlations
        .iter()
        .find(|c| c.source.service == "svc-a")
        .expect("pair");
    assert!(
        pair.co_occurrence_count <= 3,
        "windowed count must not exceed one window's worth, got {}",
        pair.co_occurrence_count
    );
}

#[test]
fn sample_trace_id_tracks_the_most_recent_target() {
    // The once-per-source dedup must not freeze the sample on the first target.
    let mut correlator = capped_correlator(CorrelationConfig::default().max_tracked_pairs);
    let fa = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    assert_eq!(
        ingest_at(&mut correlator, std::slice::from_ref(&fa), 1_000),
        0
    );
    let mut fb1 = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    fb1.trace_id = "trace-old".to_string();
    assert_eq!(
        ingest_at(&mut correlator, std::slice::from_ref(&fb1), 1_010),
        0
    );
    let mut fb2 = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    fb2.trace_id = "trace-new".to_string();
    assert_eq!(
        ingest_at(&mut correlator, std::slice::from_ref(&fb2), 1_020),
        0
    );

    let correlations = read_now(&mut correlator);
    let pair = correlations
        .iter()
        .find(|c| c.source.service == "svc-a")
        .expect("pair");
    assert_eq!(pair.sample_trace_id.as_deref(), Some("trace-new"));
    assert_eq!(pair.source_sample_trace_id.as_deref(), Some("trace-svc-a"));
}

#[test]
fn ingest_under_cap_reports_zero_evictions() {
    let mut correlator = capped_correlator(CorrelationConfig::default().max_tracked_pairs);

    let fa = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let fb = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    assert_eq!(ingest_at(&mut correlator, &[fa], 1_000), 0);
    assert_eq!(ingest_at(&mut correlator, &[fb], 1_001), 0);
}

#[test]
fn low_confidence_filtered_out() {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        min_co_occurrences: 1,
        min_confidence: 0.9,
        fdr_alpha: 1.0,
        lag_threshold_ms: 5_000,
        ..Default::default()
    });

    // A occurs 10 times, B follows only 2 times.
    for i in 0..10 {
        let t = 1_000_000 + i * 10_000;
        let fa = make_finding("order-svc", FindingType::NPlusOneSql, "SELECT * FROM t");
        let _ = ingest_at(&mut correlator, &[fa], t);
        if i < 2 {
            let fb = make_finding("payment-svc", FindingType::PoolSaturation, "payment-svc");
            let _ = ingest_at(&mut correlator, &[fb], t + 1_000);
        }
    }

    let correlations = read_now(&mut correlator);
    assert!(
        correlations.is_empty(),
        "low confidence pairs should be filtered"
    );
}

#[test]
fn delay_exceeding_lag_threshold_not_counted() {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        lag_threshold_ms: 1_000,
        min_co_occurrences: 1,
        min_confidence: 0.1,
        fdr_alpha: 1.0,
        ..Default::default()
    });

    // A at t=1000, B at t=10000 (9s later, exceeds 1s threshold).
    let fa = make_finding("order-svc", FindingType::NPlusOneSql, "SELECT 1");
    let _ = ingest_at(&mut correlator, &[fa], 1_000);
    let fb = make_finding("payment-svc", FindingType::PoolSaturation, "payment-svc");
    let _ = ingest_at(&mut correlator, &[fb], 10_000);

    let correlations = read_now(&mut correlator);
    assert!(
        correlations.is_empty(),
        "findings outside lag threshold should not be correlated"
    );
}

#[test]
fn lags_ms_bounded_by_reservoir_cap() {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        min_co_occurrences: 1,
        min_confidence: 0.1,
        fdr_alpha: 1.0,
        lag_threshold_ms: 10_000,
        window_ms: 10_000_000,
        ..Default::default()
    });

    // Fire the same A-then-B pair 10x MAX_LAG_SAMPLES times, one lag
    // apart so each round is a new source. Without the reservoir, lags_ms
    // would grow to ~640 entries.
    let total = MAX_LAG_SAMPLES * 10;
    for i in 0..total {
        let t = 1_000_000 + i as u64 * 10_000;
        let fa = make_finding("order-svc", FindingType::NPlusOneSql, "SELECT 1");
        let _ = ingest_at(&mut correlator, &[fa], t);
        let fb = make_finding("payment-svc", FindingType::PoolSaturation, "payment-svc");
        let _ = ingest_at(&mut correlator, &[fb], t + 1);
    }

    // Directional pairs: A to B, and B to the next round's A (9.999 s
    // later). Both directions should have bounded reservoirs.
    assert!(
        !correlator.pair_counts.is_empty(),
        "expected at least one tracked pair"
    );
    for state in correlator.pair_counts.values() {
        assert!(
            state.lags_ms.len() <= MAX_LAG_SAMPLES,
            "lags_ms must be bounded: got {}",
            state.lags_ms.len()
        );
        // Hot pair total_observations should vastly exceed reservoir size.
        assert!(
            state.total_observations > MAX_LAG_SAMPLES as u64,
            "total_observations should track every hit, got {}",
            state.total_observations
        );
    }
}

#[test]
fn reservoir_continues_to_sample_after_many_observations() {
    // Guards against a draw like
    // `fnv1a(total_observations) % total_observations`, which freezes
    // the reservoir after a few thousand observations (deterministic
    // hash + modulo = biased index).
    //
    // Feeds the reservoir with monotonically increasing lag values
    // and checks two properties:
    //
    // 1. **Mean tracks the population mean** within 20%. For a
    //    population uniform on [0, n), the true mean is (n-1)/2.
    //    Reservoir-size-k sample mean has standard error
    //    sigma_pop / sqrt(k). With n=1280, k=64, sigma_pop ~= 370,
    //    the expected SE ~= 46, so 20% of 639.5 ~= 128 is ~2.8 sigma.
    //    Still generous enough to avoid flakes across different PRNG
    //    seeds.
    //
    // 2. **Variance is non-trivial**. A frozen reservoir would have
    //    all samples from the first MAX_LAG_SAMPLES values, giving
    //    a variance bounded by (MAX_LAG_SAMPLES/2)^2 ~= 1024. A
    //    healthy reservoir covers the full range so variance should
    //    be at least 1/4 of the population variance
    //    (pop_variance = n^2/12 for uniform on [0, n)).
    let mut state = PairState {
        co: HalfWindowCount::default(),
        lags_ms: Vec::new(),
        total_observations: 0,
        rng_state: 0x1234_5678_9ABC_DEF0,
        first_seen_ms: 0,
        last_seen_ms: 0,
        last_trace_id: None,
        last_source_trace_id: None,
    };
    let n = MAX_LAG_SAMPLES * 20;
    for i in 0..n {
        state.record_lag(i as f64);
    }
    let mean: f64 = state.lags_ms.iter().sum::<f64>() / state.lags_ms.len() as f64;
    let expected_mean = (n - 1) as f64 / 2.0;
    let tolerance = expected_mean * 0.20;
    assert!(
        (mean - expected_mean).abs() < tolerance,
        "reservoir mean {mean} should be within {tolerance} of {expected_mean} \
             (a frozen/biased reservoir would produce a much lower mean)"
    );

    // Variance check: a frozen reservoir covers only the first
    // MAX_LAG_SAMPLES samples, giving variance well below the
    // population variance n^2/12.
    let variance: f64 = state
        .lags_ms
        .iter()
        .map(|&x| (x - mean).powi(2))
        .sum::<f64>()
        / state.lags_ms.len() as f64;
    let pop_variance = (n as f64).powi(2) / 12.0;
    assert!(
        variance > pop_variance * 0.25,
        "reservoir variance {variance} should be at least 25% of population \
             variance {pop_variance}; a frozen reservoir would be orders of \
             magnitude below this"
    );
}

/// Permissive thresholds for the event-time tests: count 1,
/// confidence 0, 2 s lag.
fn event_time_correlator() -> CrossTraceCorrelator {
    CrossTraceCorrelator::new(CorrelationConfig {
        lag_threshold_ms: 2_000,
        min_co_occurrences: 1,
        min_confidence: 0.0,
        fdr_alpha: 1.0,
        ..Default::default()
    })
}

/// Read at the correlator's event clock, the latest stamp it counted. The
/// tests stamp findings at ingest time, so a later read after a later
/// ingest is a reader whose clock moved on with the traffic.
fn read_now(correlator: &mut CrossTraceCorrelator) -> Vec<CrossTraceCorrelation> {
    let now_ms = correlator.event_now_ms;
    correlator.active_correlations(now_ms)
}

fn find_pair<'a>(
    correlations: &'a [CrossTraceCorrelation],
    source: &str,
    target: &str,
) -> Option<&'a CrossTraceCorrelation> {
    correlations
        .iter()
        .find(|c| c.source.service == source && c.target.service == target)
}

#[test]
fn endpoints_pruned_after_window_and_horizon() {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        window_ms: 1_000,
        min_co_occurrences: 1,
        min_confidence: 0.1,
        fdr_alpha: 1.0,
        ..Default::default()
    });
    let fa = make_finding("order-svc", FindingType::NPlusOneSql, "SELECT 1");
    let _ = ingest_at(&mut correlator, &[fa], 1_000);
    assert_eq!(correlator.endpoints.len(), 1);

    // Past both the horizon (lag + skew) and the window.
    let fb = make_finding("other-svc", FindingType::NPlusOneSql, "SELECT 2");
    let _ = ingest_at(&mut correlator, &[fb], 100_000);
    assert_eq!(
        correlator.endpoints.len(),
        1,
        "stale endpoint must be pruned"
    );
    assert!(
        correlator
            .endpoints
            .keys()
            .all(|ep| ep.service == "other-svc")
    );
}

#[test]
fn cross_tick_pairs_on_event_time() {
    let mut correlator = event_time_correlator();
    let t = 1_000_000;
    let fa = at(make_finding("svc-a", FindingType::NPlusOneSql, "tpl"), t);
    let fb = at(
        make_finding("svc-b", FindingType::RedundantSql, "tpl"),
        t + 1_000,
    );
    assert_eq!(correlator.ingest(&[fa], t + 15_000), 0);
    assert_eq!(correlator.ingest(&[fb], t + 30_000), 0);

    let correlations = read_now(&mut correlator);
    assert_eq!(correlations.len(), 1);
    let pair = find_pair(&correlations, "svc-a", "svc-b").expect("A -> B");
    assert!((pair.median_lag_ms - 1_000.0).abs() < f64::EPSILON);
}

#[test]
fn incoming_earlier_event_becomes_source() {
    let mut correlator = event_time_correlator();
    let t = 1_000_000;
    let fb = at(
        make_finding("svc-b", FindingType::RedundantSql, "tpl"),
        t + 1_000,
    );
    let fa = at(make_finding("svc-a", FindingType::NPlusOneSql, "tpl"), t);
    assert_eq!(correlator.ingest(&[fb], t + 15_000), 0);
    assert_eq!(correlator.ingest(&[fa], t + 30_000), 0);

    let correlations = read_now(&mut correlator);
    assert_eq!(correlations.len(), 1, "no reverse B -> A pair");
    let pair = find_pair(&correlations, "svc-a", "svc-b").expect("A -> B");
    assert_eq!(pair.sample_trace_id.as_deref(), Some("trace-svc-b"));
    assert_eq!(pair.source_sample_trace_id.as_deref(), Some("trace-svc-a"));
}

#[test]
fn same_batch_far_apart_events_do_not_pair() {
    let mut correlator = event_time_correlator();
    let t = 1_000_000;
    let fa = at(make_finding("svc-a", FindingType::NPlusOneSql, "tpl"), t);
    let fb = at(
        make_finding("svc-b", FindingType::RedundantSql, "tpl"),
        t + 10_000,
    );
    assert_eq!(correlator.ingest(&[fa, fb], t + 20_000), 0);
    assert!(correlator.pair_counts.is_empty());
}

#[test]
fn one_source_counts_once_per_pair_regardless_of_arrival_order() {
    let t = 1_000_000;
    let source = at(make_finding("svc-a", FindingType::NPlusOneSql, "tpl"), t);
    let targets: Vec<Finding> = (1..=3)
        .map(|i| {
            at(
                make_finding("svc-b", FindingType::RedundantSql, "tpl"),
                t + i * 100,
            )
        })
        .collect();
    for source_first in [true, false] {
        let mut correlator = event_time_correlator();
        let mut arrivals = targets.clone();
        if source_first {
            arrivals.insert(0, source.clone());
        } else {
            arrivals.push(source.clone());
        }
        for (i, finding) in arrivals.into_iter().enumerate() {
            let _ = correlator.ingest(&[finding], t + 10_000 + i as u64 * 1_000);
        }
        let correlations = read_now(&mut correlator);
        let pair = find_pair(&correlations, "svc-a", "svc-b").expect("A -> B");
        assert_eq!(pair.co_occurrence_count, 1, "source_first = {source_first}");
        assert_eq!(correlations.len(), 1, "no reverse pair");
    }
}

#[test]
fn occurrence_deque_bounded_by_horizon_not_window() {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        window_ms: 1_440 * 60_000,
        // Below the 1 440 ms between two A, so each A is a new source.
        lag_threshold_ms: 1_000,
        min_co_occurrences: 1,
        min_confidence: 0.0,
        fdr_alpha: 1.0,
        ..Default::default()
    });
    let reach = correlator.config.lag_threshold_ms + correlator.config.ingest_skew_ms;
    let fa = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let fb = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    // 10,000 findings, alternating A and B every 720 ms: 2 h of ingest.
    let mut now = 0;
    for i in 0..10_000u64 {
        now = 1_000_000 + i * 720;
        let f = if i % 2 == 0 { &fa } else { &fb };
        let _ = ingest_at(&mut correlator, std::slice::from_ref(f), now);
    }
    let oldest = correlator
        .occurrences
        .front()
        .expect("occurrences")
        .ingest_ms;
    assert!(now - oldest <= reach, "deque must span the horizon only");
    assert!(correlator.occurrences.len() <= (reach / 720 + 1) as usize);

    let correlations = read_now(&mut correlator);
    let pair = find_pair(&correlations, "svc-a", "svc-b").expect("A -> B");
    assert_eq!(
        pair.source_total_occurrences, 5_000,
        "totals span the window"
    );
    assert_eq!(pair.co_occurrence_count, 5_000);
}

#[test]
fn numerator_and_denominator_share_the_grid() {
    // Half window 5 s on the event grid. The pair is created mid-bucket
    // at 7 s, then counts across two grid steps.
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        window_ms: 10_000,
        lag_threshold_ms: 1_000,
        min_co_occurrences: 1,
        min_confidence: 0.0,
        fdr_alpha: 1.0,
        ..Default::default()
    });
    let fa = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let fb = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    for t in [7_000, 12_000, 17_000] {
        let _ = ingest_at(&mut correlator, std::slice::from_ref(&fa), t);
        let _ = ingest_at(&mut correlator, std::slice::from_ref(&fb), t + 500);
    }
    // One more source without a target, in the last bucket.
    let _ = ingest_at(&mut correlator, std::slice::from_ref(&fa), 18_000);

    let correlations = read_now(&mut correlator);
    let pair = find_pair(&correlations, "svc-a", "svc-b").expect("A -> B");
    assert_eq!(pair.co_occurrence_count, 2, "idx 2 + idx 3");
    assert_eq!(pair.source_total_occurrences, 3, "same buckets");
    let expected = f64::from(pair.co_occurrence_count) / f64::from(pair.source_total_occurrences);
    assert!(pair.confidence <= 1.0);
    assert!((pair.confidence - expected).abs() < f64::EPSILON);
}

#[test]
fn endpoints_are_interned() {
    // Window 1 s, reach 55 s: a pair can outlive its source's count.
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        window_ms: 1_000,
        lag_threshold_ms: 5_000,
        min_co_occurrences: 1,
        min_confidence: 0.0,
        fdr_alpha: 1.0,
        ingest_skew_ms: 50_000,
        ..Default::default()
    });
    let fa = at(
        make_finding("svc-a", FindingType::NPlusOneSql, "tpl"),
        1_000,
    );
    let fb = at(
        make_finding("svc-b", FindingType::RedundantSql, "tpl"),
        1_500,
    );
    let _ = correlator.ingest(&[fa.clone(), fa], 1_000);
    assert!(Arc::ptr_eq(
        &correlator.occurrences[0].endpoint,
        &correlator.occurrences[1].endpoint
    ));
    let _ = correlator.ingest(&[fb], 55_900);
    let key = correlator.pair_counts.keys().next().expect("pair").clone();
    assert!(Arc::ptr_eq(
        &correlator.occurrences[0].endpoint,
        &key.source
    ));

    // A's occurrences leave the horizon and its count the window, but
    // the pair still pins the endpoint.
    let fc = make_finding("svc-c", FindingType::SlowSql, "other");
    let _ = ingest_at(&mut correlator, std::slice::from_ref(&fc), 56_500);
    assert!(
        correlator
            .occurrences
            .iter()
            .all(|o| o.endpoint.service != "svc-a")
    );
    let (interned, count) = correlator
        .endpoints
        .get_key_value(key.source.as_ref())
        .expect("pinned endpoint survives the prune");
    assert!(Arc::ptr_eq(interned, &key.source));
    let first = correlator.span_first_stratum();
    assert_eq!(count.occurrences.total_from(first), 0);
}

#[test]
fn missing_or_zero_source_total_drops_correlation() {
    // The pair counts in A's bucket, so it leaves the 1 s window with A's
    // total once a later finding moves the event clock past it.
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        window_ms: 1_000,
        lag_threshold_ms: 5_000,
        min_co_occurrences: 1,
        min_confidence: 0.0,
        fdr_alpha: 1.0,
        ingest_skew_ms: 50_000,
        ..Default::default()
    });
    let fa = at(
        make_finding("svc-a", FindingType::NPlusOneSql, "tpl"),
        1_000,
    );
    let fb = at(
        make_finding("svc-b", FindingType::RedundantSql, "tpl"),
        1_500,
    );
    let later = at(make_finding("svc-c", FindingType::SlowSql, "other"), 55_900);
    let _ = correlator.ingest(&[fa], 1_000);
    let _ = correlator.ingest(&[fb, later], 55_900);
    let state = correlator.pair_counts.values().next().expect("pair");
    assert_eq!(state.co.total(correlator.now_idx), 0);
    assert!(read_now(&mut correlator).is_empty());

    // Zero, then missing: reported until the source's count or entry goes.
    let mut correlator = event_time_correlator();
    let fa = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let fb = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    let _ = ingest_at(&mut correlator, &[fa], 1_000);
    let _ = ingest_at(&mut correlator, &[fb], 1_500);
    assert_eq!(read_now(&mut correlator).len(), 1);
    for (ep, count) in &mut correlator.endpoints {
        if ep.service == "svc-a" {
            *count = EndpointCounts::default();
        }
    }
    // Direct state edits bypass `ingest`, so drop the snapshot by hand.
    correlator.drop_snapshot();
    assert!(read_now(&mut correlator).is_empty());
    correlator.endpoints.retain(|ep, _| ep.service != "svc-a");
    correlator.drop_snapshot();
    assert!(read_now(&mut correlator).is_empty());
}

#[test]
fn pair_counts_in_the_source_bucket_across_a_grid_step() {
    // window_minutes = 1: 30 s buckets, reach 5 s + 2 x 30 s TTL.
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        window_ms: 60_000,
        lag_threshold_ms: 5_000,
        min_co_occurrences: 1,
        min_confidence: 0.0,
        fdr_alpha: 1.0,
        ingest_skew_ms: 60_000,
        ..Default::default()
    });
    let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let b = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    let noise = make_finding("svc-c", FindingType::SlowSql, "other");
    // (finding, event ms, ingest ms): A1 in event bucket 1, its target B1
    // ingested 50 s later, while the event clock is in bucket 2.
    let arrivals = [
        (&a, 34_000, 35_000),
        (&a, 64_000, 65_000),
        (&b, 65_000, 66_000),
        (&a, 75_000, 76_000),
        (&b, 36_000, 85_000),
        (&noise, 90_000, 90_000),
    ];
    for (f, event, ingest) in arrivals {
        let _ = correlator.ingest(&[at(f.clone(), event)], ingest);
    }
    assert_eq!(correlator.now_idx, 3);

    // Bucket 2 only: sources A2 and A3, of which A2 paired.
    let correlations = read_now(&mut correlator);
    let pair = find_pair(&correlations, "svc-a", "svc-b").expect("A -> B");
    assert_eq!(pair.co_occurrence_count, 1);
    assert_eq!(pair.source_total_occurrences, 2);
    let expected = f64::from(pair.co_occurrence_count) / f64::from(pair.source_total_occurrences);
    assert!((pair.confidence - expected).abs() < f64::EPSILON);
    assert!((pair.confidence - 0.5).abs() < f64::EPSILON);
}

#[test]
fn unparsable_first_timestamp_falls_back_to_now_ms() {
    let mut correlator = event_time_correlator();
    let mut fa = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    fa.first_timestamp = "not a timestamp".to_string();
    let fb = at(
        make_finding("svc-b", FindingType::RedundantSql, "tpl"),
        1_000_500,
    );
    let _ = correlator.ingest(&[fa], 1_000_000);
    let _ = correlator.ingest(&[fb], 1_000_500);
    let correlations = read_now(&mut correlator);
    let pair = find_pair(&correlations, "svc-a", "svc-b").expect("A -> B");
    assert!((pair.median_lag_ms - 500.0).abs() < f64::EPSILON);
}

#[test]
fn cap_eviction_prefers_low_count_then_stale_pairs() {
    let mut correlator = capped_correlator(20);
    correlator.now_idx = 10;
    let endpoint = |name: &str| {
        Arc::new(CorrelationEndpoint {
            finding_type: FindingType::NPlusOneSql,
            service: name.to_string(),
            template: "tpl".to_string(),
            grouping_key: None,
            grouping_value: None,
        })
    };
    let target = endpoint("target");
    let mut insert = |name: &str, count: u32, last_seen_ms: u64| {
        let source = endpoint(name);
        let mut state = PairState::new(0, &source, &target);
        for _ in 0..count {
            state.co.add_at(10);
        }
        state.last_seen_ms = last_seen_ms;
        correlator.pair_counts.insert(
            PairKey {
                source,
                target: Arc::clone(&target),
            },
            state,
        );
    };
    insert("low-fresh", 1, 900);
    insert("mid-stale", 3, 100);
    insert("high-stalest", 5, 50);
    for i in 0..17 {
        insert(&format!("mid-{i}"), 3, 500);
    }

    // Cap 20, down to 18: two pairs go.
    assert_eq!(correlator.enforce_pair_cap(), 2);
    let survivors: Vec<&str> = correlator
        .pair_counts
        .keys()
        .map(|k| k.source.service.as_str())
        .collect();
    assert!(!survivors.contains(&"low-fresh"), "lowest count goes first");
    assert!(!survivors.contains(&"mid-stale"), "then the stalest");
    assert!(
        survivors.contains(&"high-stalest"),
        "a high count outranks staleness"
    );
}

/// Same A-then-B shape as `detects_simple_a_then_b_pattern`, with a
/// grouping attribute on each side.
fn grouped_pairs(source: (&str, &str), target: (&str, &str)) -> Vec<CrossTraceCorrelation> {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        min_co_occurrences: 2,
        min_confidence: 0.5,
        fdr_alpha: 1.0,
        lag_threshold_ms: 5_000,
        ..Default::default()
    });
    for i in 0..5 {
        let t = 1_000_000 + i * 10_000;
        let mut fa = make_finding("order-svc", FindingType::NPlusOneSql, "SELECT * FROM t");
        fa.grouping = crate::test_helpers::grouping(source.0, source.1);
        let _ = ingest_at(&mut correlator, &[fa], t);
        let mut fb = make_finding("payment-svc", FindingType::PoolSaturation, "payment-svc");
        fb.grouping = crate::test_helpers::grouping(target.0, target.1);
        let _ = ingest_at(&mut correlator, &[fb], t + 2_000);
    }
    read_now(&mut correlator)
}

#[test]
fn findings_in_different_namespaces_never_pair() {
    assert!(
        grouped_pairs(
            ("k8s.namespace.name", "prod-eu"),
            ("k8s.namespace.name", "staging")
        )
        .is_empty()
    );
}

#[test]
fn findings_in_the_same_namespace_still_pair() {
    let correlations = grouped_pairs(
        ("k8s.namespace.name", "prod-eu"),
        ("k8s.namespace.name", "prod-eu"),
    );
    assert_eq!(correlations.len(), 1);
    assert_eq!(
        correlations[0].source.grouping_value.as_deref(),
        Some("prod-eu")
    );
    assert_eq!(
        correlations[0].target.grouping_value.as_deref(),
        Some("prod-eu")
    );
}

#[test]
fn equal_values_from_different_grouping_keys_never_pair() {
    assert!(grouped_pairs(("tenant.id", "prod"), ("k8s.namespace.name", "prod")).is_empty());
}

#[test]
fn correlation_serde_roundtrip() {
    // Field present: serialize + deserialize must preserve it.
    let c = CrossTraceCorrelation {
        source: CorrelationEndpoint {
            finding_type: FindingType::NPlusOneSql,
            service: "order-svc".to_string(),
            template: "SELECT * FROM t".to_string(),
            grouping_key: Some("k8s.namespace.name".to_string()),
            grouping_value: Some("prod-eu".to_string()),
        },
        target: CorrelationEndpoint {
            finding_type: FindingType::PoolSaturation,
            service: "payment-svc".to_string(),
            template: "payment-svc".to_string(),
            grouping_key: Some("k8s.namespace.name".to_string()),
            grouping_value: Some("prod-eu".to_string()),
        },
        co_occurrence_count: 12,
        source_total_occurrences: 15,
        confidence: 0.8,
        expected_co_occurrences: Some(2.5),
        lift: Some(4.8),
        p_value: Some(1e-6),
        q_value: Some(3e-6),
        approximate: Some(false),
        median_lag_ms: 1200.0,
        first_seen: "2025-07-10T14:32:00.000Z".to_string(),
        last_seen: "2025-07-10T14:42:00.000Z".to_string(),
        sample_trace_id: Some("trace-abc".to_string()),
        source_sample_trace_id: Some("trace-src".to_string()),
    };
    let json = serde_json::to_string(&c).unwrap();
    let back: CrossTraceCorrelation = serde_json::from_str(&json).unwrap();
    assert_eq!(back.co_occurrence_count, 12);
    assert_eq!(back.source.service, "order-svc");
    assert_eq!(back.target.service, "payment-svc");
    assert!((back.confidence - 0.8).abs() < f64::EPSILON);
    assert_eq!(back.sample_trace_id.as_deref(), Some("trace-abc"));
    assert_eq!(back.source_sample_trace_id.as_deref(), Some("trace-src"));
    assert_eq!(back.expected_co_occurrences, Some(2.5));
    assert_eq!(back.lift, Some(4.8));
    assert_eq!(back.p_value, Some(1e-6));
    assert_eq!(back.q_value, Some(3e-6));
    assert_eq!(back.approximate, Some(false));
    assert!(
        json.contains("\"sample_trace_id\":\"trace-abc\""),
        "field must be present in JSON when populated"
    );

    // Field absent on the wire (legacy baseline): `serde(default)`
    // restores it as `None`, preserving forward-compat.
    let legacy_json = r#"{
            "source": {"finding_type": "n_plus_one_sql", "service": "a", "template": "t"},
            "target": {"finding_type": "pool_saturation", "service": "b", "template": "t"},
            "co_occurrence_count": 1,
            "source_total_occurrences": 1,
            "confidence": 1.0,
            "median_lag_ms": 0.0,
            "first_seen": "2025-01-01T00:00:00Z",
            "last_seen": "2025-01-01T00:00:00Z"
        }"#;
    let legacy: CrossTraceCorrelation = serde_json::from_str(legacy_json).unwrap();
    assert!(legacy.sample_trace_id.is_none());
    assert!(legacy.source_sample_trace_id.is_none());

    // `None` must skip the field so batch-mode reports stay
    // byte-identical to legacy outputs.
    let none_variant = CrossTraceCorrelation {
        sample_trace_id: None,
        source_sample_trace_id: None,
        ..c
    };
    let none_json = serde_json::to_string(&none_variant).unwrap();
    assert!(!none_json.contains("sample_trace_id"));
}

/// Each correlator draws fresh hash keys, so an order leaked from the pair
/// map would differ across these runs.
const RUNS: usize = 32;

fn pair_names(correlations: &[CrossTraceCorrelation]) -> Vec<(String, String)> {
    correlations
        .iter()
        .map(|c| (c.source.service.clone(), c.target.service.clone()))
        .collect()
}

#[test]
fn tied_correlations_come_out_in_pair_order() {
    for _ in 0..RUNS {
        let mut correlator = capped_correlator(10_000);
        ingest_at(&mut correlator, &wide_batch(4), 1_000);
        let pairs = pair_names(&read_now(&mut correlator));
        let mut sorted = pairs.clone();
        sorted.sort();
        assert_eq!(pairs.len(), 6);
        assert_eq!(pairs, sorted);
    }
}

#[test]
fn the_cap_evicts_the_same_tied_pairs_on_every_run() {
    let survivors = || {
        let mut correlator = capped_correlator(10);
        ingest_at(&mut correlator, &wide_batch(6), 1_000);
        pair_names(&read_now(&mut correlator))
    };
    let first = survivors();
    assert!(first.len() < 15, "the cap must have evicted: {first:?}");
    for _ in 1..RUNS {
        assert_eq!(survivors(), first);
    }
}

/// Event time aligned on 30 s and on the default 300 s half window.
const T0: u64 = 1_800_000_000_000;

#[test]
fn strata_counts_keep_order_and_drop_old() {
    let mut strata = StrataCounts::default();
    for stratum in [5, 3, 5, 7] {
        strata.record(stratum, 0);
    }
    assert_eq!(strata.get(5), 2);
    assert_eq!(strata.total_from(5), 3);
    assert_eq!(strata.total_from(0), 4);
    assert_eq!(
        strata.iter_from(4).collect::<Vec<_>>(),
        vec![(5, 2), (7, 1)],
        "non-empty strata only, in order"
    );
    strata.drop_before(5);
    assert_eq!(strata.total_from(0), 3);
    strata.record(4, 5);
    assert_eq!(strata.get(4), 0, "a stratum below the floor is ignored");
    assert!(!strata.is_empty());
}

#[test]
fn source_total_counts_on_event_time() {
    let mut correlator = event_time_correlator();
    let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let b = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    let _ = correlator.ingest(&[at(a.clone(), T0), at(a, T0 + 800_000)], T0 + 800_000);
    let _ = correlator.ingest(&[at(b, T0 + 801_000)], T0 + 801_000);

    let correlations = read_now(&mut correlator);
    let pair = find_pair(&correlations, "svc-a", "svc-b").expect("A -> B");
    assert_eq!(
        pair.source_total_occurrences, 1,
        "the occurrence stamped T0 lies outside K's span"
    );
}

#[test]
fn far_future_first_timestamp_does_not_jump_the_span() {
    // A naive event clock would jump ten days and read K as 0.
    let mut correlator = event_time_correlator();
    let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let b = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    let _ = ingest_at(&mut correlator, &[a], T0);
    let _ = ingest_at(&mut correlator, &[b], T0 + 1_000);
    let mut z = at(
        make_finding("svc-z", FindingType::SlowSql, "other"),
        T0 + 10 * 86_400_000,
    );
    z.grouping = crate::test_helpers::k8s_grouping("elsewhere");
    let _ = correlator.ingest(&[z], T0 + 2_000);

    let correlations = read_now(&mut correlator);
    let pair = find_pair(&correlations, "svc-a", "svc-b").expect("A -> B");
    assert_eq!(pair.source_total_occurrences, 1);
}

#[test]
fn head_stratum_ends_at_the_event_clock() {
    let mut correlator = event_time_correlator();
    let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let _ = ingest_at(&mut correlator, &[a], T0 + 801_000);
    let head = correlator.head_stratum();
    assert_eq!(head, (T0 + 780_000) / STRATUM_MS);
    assert_eq!(correlator.stratum_width(head), 21_001);
    assert_eq!(correlator.stratum_width(head - 1), STRATUM_MS);
    assert_eq!(correlator.span_first_stratum(), (T0 + 300_000) / STRATUM_MS);
}

#[test]
fn span_stamped_at_ingest_plus_skew_does_not_blank_on_time_counts() {
    // window_minutes = 1 (H = 30 s) with the default 60 s skew: a clock
    // allowed to reach now + skew would start the span past every
    // on-time finding for about a minute.
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        window_ms: 60_000,
        lag_threshold_ms: 2_000,
        min_co_occurrences: 1,
        min_confidence: 0.0,
        fdr_alpha: 1.0,
        ..Default::default()
    });
    let skew = correlator.config.ingest_skew_ms;
    let mut z = at(
        make_finding("svc-z", FindingType::SlowSql, "other"),
        T0 + skew,
    );
    z.grouping = crate::test_helpers::k8s_grouping("elsewhere");
    let _ = correlator.ingest(&[z], T0);
    let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let b = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    let _ = ingest_at(&mut correlator, &[a], T0 + 1_000);
    let _ = ingest_at(&mut correlator, &[b], T0 + 2_000);

    let correlations = read_now(&mut correlator);
    let pair = find_pair(&correlations, "svc-a", "svc-b").expect("A -> B still counted");
    assert_eq!(pair.co_occurrence_count, 1);
    assert_eq!(pair.source_total_occurrences, 1);
}

/// a at T0 + i·30 s + 1 s and b one second later, i in 0..10, ingest = event.
fn coupled_ab(correlator: &mut CrossTraceCorrelator) {
    let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let b = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    for i in 0..10 {
        let t = T0 + i * STRATUM_MS + 1_000;
        let _ = ingest_at(correlator, std::slice::from_ref(&a), t);
        let _ = ingest_at(correlator, std::slice::from_ref(&b), t + 1_000);
    }
}

/// The coupled pair's test fields under `config`.
fn coupled_pair(config: CorrelationConfig) -> CrossTraceCorrelation {
    let mut correlator = CrossTraceCorrelator::new(config);
    coupled_ab(&mut correlator);
    find_pair(&read_now(&mut correlator), "svc-a", "svc-b")
        .expect("A -> B")
        .clone()
}

#[test]
fn coupled_pair_is_published_with_a_small_q_value() {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig::default());
    coupled_ab(&mut correlator);
    let all = read_now(&mut correlator);
    let c = find_pair(&all, "svc-a", "svc-b").expect("A -> B");
    assert_eq!(c.co_occurrence_count, 10);
    // One source and one target per stratum. Strata 0-7: p = 1 − (5/6)(71/72)
    // = 77/432. Stratum 8 reaches into the 2001 ms head:
    // p = 1 − (5/6)(1 − 5²/(2 · 30 · 2.001)). The head itself: p = 1.
    // P(all 10) = (77/432)^8 · p₈ · 1, q = 2p for a family of two.
    assert!((c.p_value.unwrap() - 3.465_601_848_828_504e-7).abs() < 1e-15);
    assert!((c.q_value.unwrap() - 6.931_203_697_657_008e-7).abs() < 1e-15);
    assert!((c.expected_co_occurrences.unwrap() - 2.766_116_941_529_235_3).abs() < 1e-12);
    assert!((c.lift.unwrap() - 3.615_176_151_761_518).abs() < 1e-9);
    assert_eq!(c.approximate, Some(false));
    assert!(find_pair(&all, "svc-b", "svc-a").is_none());
}

#[test]
fn shared_burst_inside_one_stratum_is_not_published() {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig::default());
    let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let b = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    // Six sources one lag apart, so de-clustering keeps all six, inside
    // the first stratum.
    for i in 0..6 {
        let t = T0 + 1_000 + 5_000 * i;
        let _ = ingest_at(&mut correlator, std::slice::from_ref(&a), t);
        let _ = ingest_at(&mut correlator, std::slice::from_ref(&b), t + 500);
    }
    let c = make_finding("svc-c", FindingType::SlowSql, "other");
    let _ = ingest_at(&mut correlator, &[c], T0 + 200_000);
    let published = pair_names(&read_now(&mut correlator));
    assert!(published.is_empty(), "{published:?}");
    // Tested and refused, not filtered by the count floor.
    let tested = correlator.candidates();
    let ab = tested.iter().find(|c| c.key.source.service == "svc-a");
    assert_eq!(ab.map(|c| c.co_occurrences), Some(6));
    // The same counts under the global test would pass.
    let global = Stratum {
        sources: 6,
        targets: 6,
        width_ms: 600_000,
        next_targets: 0,
        next_width_ms: 0,
    };
    assert!(stats::eca_test(&[global], 5_000, 6).p_value < 1e-7);
}

#[test]
fn family_size_counts_eligible_ordered_pairs() {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig::default());
    let grouped = |service: &str, template: &str, group: &str| {
        let mut f = make_finding(service, FindingType::NPlusOneSql, template);
        f.grouping = crate::test_helpers::grouping("tenant.id", group);
        f
    };
    let findings = [
        grouped("svc-a", "tpl-1", "g1"),
        grouped("svc-a", "tpl-2", "g1"),
        grouped("svc-b", "tpl-1", "g1"),
        grouped("svc-c", "tpl-1", "g2"),
        grouped("svc-d", "tpl-1", "g2"),
    ];
    let _ = ingest_at(&mut correlator, &findings, T0);
    // g1: 3² − (2² + 1²) = 4, g2: 2² − (1² + 1²) = 2.
    assert_eq!(correlator.family_size(), 6);
}

#[test]
fn q_value_grows_with_the_family() {
    let alone = coupled_pair(CorrelationConfig::default());

    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig::default());
    for j in 0..10u8 {
        let service = format!("svc-{}", char::from(b'c' + j));
        let t = T0 + 100 + u64::from(j) * 6_000;
        let f = make_finding(&service, FindingType::SlowSql, "other");
        let _ = ingest_at(&mut correlator, &[f], t);
    }
    coupled_ab(&mut correlator);
    let all = read_now(&mut correlator);
    let extra = find_pair(&all, "svc-a", "svc-b").expect("A -> B");

    assert_eq!(extra.p_value, alone.p_value);
    // m: 2 → 12² − 12 = 132.
    assert!((extra.q_value.unwrap() / alone.q_value.unwrap() - 66.0).abs() < 1e-9);
}

#[test]
fn by_method_is_stricter_than_bh() {
    let bh = coupled_pair(CorrelationConfig::default());
    let by = coupled_pair(CorrelationConfig {
        fdr_method: FdrMethod::By,
        ..Default::default()
    });
    // H(2) for a family of two.
    assert!((by.q_value.unwrap() / bh.q_value.unwrap() - 1.5).abs() < 1e-12);
}

#[test]
fn min_confidence_stays_an_extra_floor() {
    let published = |min_confidence: f64| {
        let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
            min_confidence,
            ..Default::default()
        });
        coupled_ab(&mut correlator);
        // One more source with no follower: confidence 10/11.
        let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
        let _ = ingest_at(&mut correlator, &[a], T0 + 285_000);
        find_pair(&read_now(&mut correlator), "svc-a", "svc-b").is_some()
    };
    assert!(published(0.0));
    assert!(!published(1.0));
}

#[test]
fn lag_over_half_a_stratum_marks_every_pair_approximate() {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig {
        lag_threshold_ms: 20_000,
        fdr_alpha: 1.0,
        ..Default::default()
    });
    coupled_ab(&mut correlator);
    let all = read_now(&mut correlator);
    assert!(!all.is_empty());
    assert!(all.iter().all(|c| c.approximate == Some(true)));
}

/// Time of the last `coupled_ab` ingest, and of the first read below.
const COUPLED_END: u64 = T0 + 272_000;

/// `coupled_ab`, a read at [`COUPLED_END`], an unfollowed svc-a source
/// ingested 4 s later (5 s after the last A, so not in its burst) and
/// nothing after it, then a second read at `read_ms`: the A -> B source
/// total and build count that read sees.
fn second_read(read_ms: u64) -> (u32, u32) {
    let mut correlator = CrossTraceCorrelator::new(CorrelationConfig::default());
    coupled_ab(&mut correlator);
    let first = correlator.active_correlations(COUPLED_END);
    let pair = find_pair(&first, "svc-a", "svc-b").expect("A -> B");
    assert_eq!(pair.source_total_occurrences, 10);
    assert_eq!(correlator.snapshot_builds, 1);
    let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let _ = ingest_at(&mut correlator, &[a], COUPLED_END + 4_000);
    let second = correlator.active_correlations(read_ms);
    let pair = find_pair(&second, "svc-a", "svc-b").expect("A -> B");
    (pair.source_total_occurrences, correlator.snapshot_builds)
}

#[test]
fn snapshot_is_reused_within_a_second_of_the_last_build() {
    assert_eq!(
        second_read(COUPLED_END + 999),
        (10, 1),
        "the second read serves the previous snapshot"
    );
}

#[test]
fn snapshot_is_rebuilt_a_second_later_without_further_ingest() {
    // The reader's clock moves on although traffic stopped at +4 s.
    assert_eq!(second_read(COUPLED_END + 1_000), (11, 2));
}

#[test]
fn a_reader_clock_stepping_back_rebuilds_the_snapshot() {
    assert_eq!(second_read(COUPLED_END - 3_600_000), (11, 2));
}

#[test]
fn correlation_from_an_older_producer_has_no_test_fields() {
    // A pre-0.52 daemon wrote none of the five test fields.
    let older = r#"{
            "source": {"finding_type": "n_plus_one_sql", "service": "a", "template": "t"},
            "target": {"finding_type": "pool_saturation", "service": "b", "template": "t"},
            "co_occurrence_count": 6,
            "source_total_occurrences": 8,
            "confidence": 0.75,
            "median_lag_ms": 120.0,
            "first_seen": "2025-01-01T00:00:00Z",
            "last_seen": "2025-01-01T00:05:00Z"
        }"#;
    let c: CrossTraceCorrelation = serde_json::from_str(older).unwrap();
    assert!(c.expected_co_occurrences.is_none());
    assert!(c.lift.is_none());
    assert!(c.p_value.is_none());
    assert!(c.q_value.is_none());
    assert!(c.approximate.is_none());
    let json = serde_json::to_string(&c).unwrap();
    for key in [
        "expected_co_occurrences",
        "lift",
        "p_value",
        "q_value",
        "approximate",
    ] {
        assert!(!json.contains(key), "{key} must be omitted: {json}");
    }
}

/// Default lag (5 s), count floor 1, every tested pair published.
fn declustering_correlator() -> CrossTraceCorrelator {
    CrossTraceCorrelator::new(CorrelationConfig {
        min_co_occurrences: 1,
        fdr_alpha: 1.0,
        ..Default::default()
    })
}

#[test]
fn a_burst_of_one_endpoint_counts_as_one_source() {
    let mut correlator = declustering_correlator();
    let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let b = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    // +1 s and +4.999 s fall inside the first source's 5 s, +5 s does not.
    for t in [1_000, 2_000, 5_999, 6_000] {
        let _ = ingest_at(&mut correlator, std::slice::from_ref(&a), T0 + t);
    }
    let _ = ingest_at(&mut correlator, &[b], T0 + 6_500);
    let correlations = read_now(&mut correlator);
    let pair = find_pair(&correlations, "svc-a", "svc-b").expect("A -> B");
    assert_eq!(pair.source_total_occurrences, 2, "sources at +1 s and +6 s");
    assert_eq!(
        pair.co_occurrence_count, 1,
        "only the +6 s source reaches B"
    );
}

#[test]
fn a_clustered_occurrence_opens_no_window() {
    // A at +2 s reaches B at +6.5 s, but belongs to the burst of +1 s.
    let mut correlator = declustering_correlator();
    let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let b = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    for t in [1_000, 2_000] {
        let _ = ingest_at(&mut correlator, std::slice::from_ref(&a), T0 + t);
    }
    let _ = ingest_at(&mut correlator, &[b], T0 + 6_500);
    assert!(find_pair(&read_now(&mut correlator), "svc-a", "svc-b").is_none());
}

#[test]
fn a_clustered_occurrence_still_counts_as_a_target() {
    let mut correlator = declustering_correlator();
    let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let b = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    let _ = ingest_at(&mut correlator, std::slice::from_ref(&b), T0 + 1_000);
    let _ = ingest_at(&mut correlator, &[a], T0 + 1_200);
    let _ = ingest_at(&mut correlator, &[b], T0 + 1_500);
    let correlations = read_now(&mut correlator);
    let ab = find_pair(&correlations, "svc-a", "svc-b").expect("A -> second B");
    assert_eq!(ab.co_occurrence_count, 1);
    // Both B occurrences are targets of the stratum, one of them a source.
    let b_counts = correlator
        .endpoints
        .iter()
        .find(|(ep, _)| ep.service == "svc-b")
        .map(|(_, counts)| counts)
        .expect("svc-b counted");
    assert_eq!(b_counts.occurrences.total_from(0), 2);
    assert_eq!(b_counts.sources.total_from(0), 1);
    let ba = find_pair(&correlations, "svc-b", "svc-a").expect("first B -> A");
    assert_eq!(ba.source_total_occurrences, 1);
}

/// Seconds of a 12 s stream in the order random trace ids give it.
const TRACE_ID_ORDER: [u64; 12] = [11, 5, 0, 3, 8, 1, 10, 6, 2, 9, 4, 7];

/// `(sources, co-occurrences)` of A -> B for one batch of A findings at
/// `seconds`, in that order, then B at +11.5 s.
fn counts_of_batch(seconds: &[u64]) -> (u32, u32) {
    let mut correlator = declustering_correlator();
    let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let b = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    let batch: Vec<Finding> = seconds
        .iter()
        .map(|s| at(a.clone(), T0 + s * 1_000))
        .chain([at(b, T0 + 11_500)])
        .collect();
    let _ = correlator.ingest(&batch, T0 + 45_000);
    let correlations = read_now(&mut correlator);
    let pair = find_pair(&correlations, "svc-a", "svc-b").expect("A -> B");
    (pair.source_total_occurrences, pair.co_occurrence_count)
}

#[test]
fn a_tick_sorted_by_trace_id_counts_the_sources_of_time_order() {
    let in_time: Vec<u64> = (0..12).collect();
    assert_eq!(counts_of_batch(&in_time), (3, 1), "+0, +5 and +10 s");
    assert_eq!(counts_of_batch(&TRACE_ID_ORDER), (3, 1), "+11, +5 and +0 s");
}

/// Ingest one svc-a finding at `event`, received at `ingest`, and return
/// whether it counted as a source.
fn counts_as_source(correlator: &mut CrossTraceCorrelator, event: u64, ingest: u64) -> bool {
    let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
    let _ = correlator.ingest(&[at(a, event)], ingest);
    correlator
        .occurrences
        .back()
        .expect("just pushed")
        .is_source
}

#[test]
fn counted_sources_stay_a_lag_apart_in_any_arrival_order() {
    let mut rng = 20_261_228_u64;
    let mut below = |n: u64| splitmix64(&mut rng) % n;
    // Lateness up to the skew, then up to three times the skew.
    let cases = [1, 3].map(|late| [1_000, 5_000, 20_000].map(|lag| (lag, late)));
    for (lag, late) in cases.concat().repeat(60) {
        let config = CorrelationConfig {
            lag_threshold_ms: lag,
            ..Default::default()
        };
        let skew = config.ingest_skew_ms;
        let mut correlator = CrossTraceCorrelator::new(config);
        // 1 finding/s on average over 2 min.
        let mut arrivals: Vec<(u64, u64)> = (0..120)
            .map(|_| {
                let event = T0 + below(120) * 1_000 + below(2) * 500;
                (event + below(late * skew + 1), event)
            })
            .collect();
        arrivals.sort_unstable();
        let mut sources: Vec<u64> = arrivals
            .iter()
            .filter(|&&(ingest, event)| counts_as_source(&mut correlator, event, ingest))
            .map(|&(_, event)| event)
            .collect();
        sources.sort_unstable();
        assert!(
            sources.windows(2).all(|w| w[1] - w[0] >= lag),
            "sources under one lag apart: {sources:?}"
        );
        // Within the skew, no finding is dropped that no source covers.
        for (_, event) in arrivals.into_iter().filter(|_| late == 1) {
            assert!(
                sources.iter().any(|s| s.abs_diff(event) < lag),
                "+{} ms is covered by no source",
                event - T0
            );
        }
    }
}

#[test]
fn a_finding_too_late_to_be_compared_is_not_a_source() {
    let mut correlator = declustering_correlator();
    // Default horizon: 5 s of lag + 60 s of skew.
    assert!(counts_as_source(
        &mut correlator,
        T0 + 100_000,
        T0 + 100_000
    ));
    // The horizon's last millisecond: +90 s is 10 s before the source.
    assert!(counts_as_source(&mut correlator, T0 + 90_000, T0 + 165_000));
    // The +100 s source is forgotten: nothing before +105 s can be compared.
    let gone = T0 + 165_001;
    assert!(!counts_as_source(&mut correlator, T0 + 104_999, gone));
    assert!(!counts_as_source(&mut correlator, T0 + 80_000, gone));
    assert!(counts_as_source(&mut correlator, T0 + 105_000, gone));
}

#[test]
fn one_stamp_ahead_of_the_clock_escapes_the_comparison_after_the_horizon() {
    let mut correlator = declustering_correlator();
    let ahead = T0 + 40_000;
    assert!(counts_as_source(&mut correlator, ahead, T0));
    // Still on the horizon: compared.
    assert!(!counts_as_source(
        &mut correlator,
        ahead + 1_000,
        T0 + 65_000
    ));
    // Forgotten without a trace, so an on-time finding 1 s away counts too.
    assert!(counts_as_source(
        &mut correlator,
        ahead + 1_000,
        T0 + 81_000
    ));
}

#[test]
fn a_clock_stepping_back_keeps_known_endpoints_counting() {
    let mut correlator = declustering_correlator();
    for t in [190_000, 200_000] {
        assert!(counts_as_source(&mut correlator, T0 + t, T0 + t));
    }
    // Daemon and emitters step back 100 s, over the 65 s horizon, and time
    // runs again over the counted sources.
    let counted: Vec<u64> = (100..=300)
        .step_by(5)
        .map(|s| s * 1_000)
        .filter(|&t| counts_as_source(&mut correlator, T0 + t, T0 + t))
        .collect();
    let expected: Vec<u64> = (100..=300)
        .step_by(5)
        .map(|s| s * 1_000)
        .filter(|t| ![190_000, 200_000].contains(t))
        .collect();
    assert_eq!(counted, expected);
}

#[test]
fn an_idle_endpoint_drops_its_recent_sources_on_a_grid_step() {
    let mut correlator = declustering_correlator();
    for i in 0..100 {
        // Stamps far apart in the future: each finding is a source.
        let ahead = T0 + 86_400_000 + i * 10_000;
        assert!(counts_as_source(&mut correlator, ahead, T0 + i));
    }
    let b = make_finding("svc-b", FindingType::RedundantSql, "tpl");
    let half_window = correlator.half_window_ms;
    let _ = ingest_at(&mut correlator, &[b], T0 + half_window);
    let (_, idle) = correlator
        .endpoints
        .iter()
        .find(|(ep, _)| ep.service == "svc-a")
        .expect("svc-a still counts in the span");
    assert_eq!(idle.recent_sources.capacity(), 0);
}

#[test]
fn recent_sources_stay_bounded_per_endpoint() {
    let mut rng = 20_261_228_u64;
    let mut correlator = declustering_correlator();
    let mut longest = |max_late: u64, max_ahead: u64| {
        let start = correlator.event_now_ms.max(T0) + 200_000;
        let mut longest = 0;
        for i in 0..5_000 {
            let now = start + i * 100;
            let event = now - splitmix64(&mut rng) % (max_late + 1)
                + splitmix64(&mut rng) % (max_ahead + 1);
            let _ = counts_as_source(&mut correlator, event, now);
            let counts = correlator.endpoints.values().next().expect("svc-a");
            assert!(counts.recent_sources.len() <= correlator.occurrences.len());
            longest = longest.max(counts.recent_sources.len());
        }
        longest
    };
    // 10 findings/s, up to the skew late: at most 2 x 60 / 5 + 2 sources.
    assert!((14..=26).contains(&longest(60_000, 0)));
    // Stamps all over the next year: every finding of the 65 s horizon.
    assert!((600..=651).contains(&longest(0, 365 * 86_400_000)));
}

#[test]
fn a_clock_ahead_does_not_silence_the_other_sources() {
    let mut correlator = declustering_correlator();
    let mut on_time = 0;
    // One pod stamps ten days ahead, the other is on time, for 5 min.
    for i in 0..30 {
        let now = T0 + i * 10_000;
        let ahead = now + 10 * 86_400_000;
        assert!(counts_as_source(&mut correlator, ahead, now));
        assert!(!counts_as_source(&mut correlator, ahead + 1_000, now));
        on_time += u32::from(counts_as_source(&mut correlator, now, now));
        assert!(!counts_as_source(&mut correlator, now - 1_000, now));
    }
    assert_eq!(on_time, 30);
}

/// Seeded runs of the whole correlator on synthetic streams, so the
/// counting path, de-clustering included, feeds the test. A failure means
/// a counting bug or a miscalibrated null, not a threshold to relax.
// Simulated times stay far below 2^53 ms and counts below u32::MAX.
#[allow(clippy::cast_precision_loss)]
mod simulation {
    use super::*;
    use crate::detect::correlate_cross::stats::rejection_rate as rate;

    const SEED: u64 = 20_261_208;
    /// The default window. `T0` aligns it on the half-window grid, so K's
    /// span covers every draw.
    const WINDOW_MS: u64 = 600_000;

    struct Rng(u64);

    impl Rng {
        fn below(&mut self, n: u64) -> u64 {
            splitmix64(&mut self.0) % n
        }
    }

    fn uniform(rng: &mut Rng, n: usize) -> Vec<u64> {
        (0..n).map(|_| rng.below(WINDOW_MS)).collect()
    }

    /// `bursts` bursts of 2 or 3 occurrences 0.5 to 1.5 s apart, each
    /// starting uniformly in the window.
    fn bursty(rng: &mut Rng, bursts: usize) -> Vec<u64> {
        let mut times = Vec::new();
        for _ in 0..bursts {
            let mut t = rng.below(WINDOW_MS - 3_000);
            for _ in 0..2 + rng.below(2) {
                times.push(t);
                t += 500 + rng.below(1_001);
            }
        }
        times
    }

    /// The findings of one draw with their event times, in time order.
    fn stream(sources: &[u64], targets: &[u64]) -> Vec<(u64, Finding)> {
        let a = make_finding("svc-a", FindingType::NPlusOneSql, "tpl");
        let b = make_finding("svc-b", FindingType::RedundantSql, "tpl");
        let mut stream: Vec<(u64, &Finding)> = sources
            .iter()
            .map(|&t| (t, &a))
            .chain(targets.iter().map(|&t| (t, &b)))
            .collect();
        stream.sort_by_key(|&(t, _)| t);
        stream
            .iter()
            .map(|&(t, f)| (t, at(f.clone(), T0 + t)))
            .collect()
    }

    /// The A -> B p-value the correlator publishes, 1 when no source
    /// co-occurred.
    fn published_p(correlator: &mut CrossTraceCorrelator) -> f64 {
        find_pair(&read_now(correlator), "svc-a", "svc-b")
            .map_or(1.0, |c| c.p_value.expect("p-value"))
    }

    /// One draw, delivered as one batch in time order.
    fn p_value(sources: &[u64], targets: &[u64]) -> f64 {
        let batch: Vec<Finding> = stream(sources, targets)
            .into_iter()
            .map(|(_, f)| f)
            .collect();
        let mut correlator = declustering_correlator();
        let _ = correlator.ingest(&batch, T0 + WINDOW_MS);
        published_p(&mut correlator)
    }

    /// One draw, delivered as the daemon does: a batch per 15 s eviction
    /// tick, one 30 s TTL late, in an order unrelated to time.
    fn p_value_by_tick(rng: &mut Rng, sources: &[u64], targets: &[u64]) -> f64 {
        const TICK_MS: u64 = 15_000;
        let mut correlator = declustering_correlator();
        for tick in stream(sources, targets).chunk_by(|a, b| a.0 / TICK_MS == b.0 / TICK_MS) {
            let mut batch: Vec<(u64, Finding)> = tick
                .iter()
                .map(|(_, f)| (splitmix64(&mut rng.0), f.clone()))
                .collect();
            batch.sort_unstable_by_key(|&(id, _)| id);
            let batch: Vec<Finding> = batch.into_iter().map(|(_, f)| f).collect();
            let end = (tick[0].0 / TICK_MS + 1) * TICK_MS;
            let _ = correlator.ingest(&batch, T0 + end + 30_000);
        }
        published_p(&mut correlator)
    }

    fn p_values(reps: usize, mut draw: impl FnMut(&mut Rng) -> (Vec<u64>, Vec<u64>)) -> Vec<f64> {
        let mut rng = Rng(SEED);
        (0..reps)
            .map(|_| {
                let (sources, targets) = draw(&mut rng);
                p_value(&sources, &targets)
            })
            .collect()
    }

    /// alpha + 3 standard errors of 2000 draws, as for the H0 test.
    fn assert_calibrated(p: &[f64]) {
        for (alpha, bound) in [
            (1e-4, 0.00077),
            (1e-3, 0.0031),
            (0.01, 0.0167),
            (0.05, 0.065),
        ] {
            let fpr = rate(p, alpha);
            assert!(fpr <= bound, "FPR {fpr} at {alpha} above {bound}");
        }
    }

    #[test]
    fn clustered_sources_stay_calibrated() {
        // 10 bursts of 2 or 3 sources against 30 independent uniform targets.
        let p = p_values(2_000, |r| (bursty(r, 10), uniform(r, 30)));
        // Without de-clustering 0.05 passes (0.0635) and the tail fails:
        // 0.026 at 1e-2, 0.0075 at 1e-3, 0.0025 at 1e-4.
        assert_calibrated(&p);
    }

    #[test]
    fn clustered_sources_stay_calibrated_in_the_daemon_order() {
        // 20 bursts of 8 sources in 1 s against 30 independent uniform targets.
        let mut rng = Rng(SEED);
        let p: Vec<f64> = (0..2_000)
            .map(|_| {
                let sources: Vec<u64> = (0..20)
                    .flat_map(|_| {
                        let start = rng.below(WINDOW_MS - 1_000);
                        [(); 8].map(|()| start + rng.below(1_000))
                    })
                    .collect();
                let targets = uniform(&mut rng, 30);
                p_value_by_tick(&mut rng, &sources, &targets)
            })
            .collect();
        assert_calibrated(&p);
    }

    #[test]
    fn clustered_targets_err_toward_larger_p() {
        // A burst of targets covers about one lag window where the null
        // spreads them apart, so the null expects more coincidences.
        let baseline = p_values(2_000, |r| (uniform(r, 20), uniform(r, 30)));
        let clustered = p_values(2_000, |r| (uniform(r, 20), bursty(r, 12)));
        for alpha in [0.01, 0.05, 0.10] {
            let (b, c) = (rate(&baseline, alpha), rate(&clustered, alpha));
            assert!(c <= b, "clustered FPR {c} above uniform {b} at {alpha}");
        }
    }
}
