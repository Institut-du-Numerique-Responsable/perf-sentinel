use super::*;
use crate::detect::{FindingType, Severity};
use crate::event::MAX_SERVICE_LENGTH;
use crate::test_helpers::make_finding;

fn cfg(retained_days: u32, max_signatures_per_day: usize) -> DaemonDetectionsConfig {
    DaemonDetectionsConfig {
        enabled: true,
        retained_days,
        max_signatures_per_day,
    }
}

fn ledger_at(day: u64, io_tracked: bool) -> DetectionLedger {
    DetectionLedger::new(
        &cfg(8, 10_000),
        io_tracked,
        1.0,
        DayThresholds::default(),
        day * DAY_MS,
    )
}

fn finding(signature: &str, io: usize) -> Finding {
    let mut f = make_finding(FindingType::NPlusOneSql, Severity::Warning);
    f.signature = signature.to_string();
    f.green_impact.as_mut().unwrap().estimated_extra_io_ops = io;
    f
}

fn grouped(signature: &str, grouping: &str, io: usize) -> Finding {
    let mut f = finding(signature, io);
    f.grouping = vec![crate::event::GroupingAttribute {
        key: Arc::from("k8s.namespace.name"),
        value: Arc::from(grouping),
    }];
    f
}

fn at(day: u32, signature: &str) -> LedgerCursor {
    LedgerCursor {
        day,
        signature: signature.to_string(),
        grouping: String::new(),
    }
}

fn bucket<R>(ledger: &DetectionLedger, day: u32, read: impl FnOnce(&DayBucket) -> R) -> R {
    read(&ledger.lock().days[&day])
}

#[test]
fn first_day_of_a_ledger_is_a_gap() {
    let ledger = DetectionLedger::new(
        &cfg(8, 10_000),
        true,
        1.0,
        DayThresholds::default(),
        3 * DAY_MS + 5,
    );
    assert_eq!(ledger.status().current_day, 3);
    assert!(bucket(&ledger, 3, |b| b.gap));
}

#[test]
fn record_counts_per_day_and_signature_with_exact_io() {
    let ledger = ledger_at(3, true);
    let overflowed = ledger.record(
        &[finding("a", 5), finding("a", 7), finding("b", 1)],
        3 * DAY_MS + 10,
    );
    assert_eq!(overflowed, 0);
    assert_eq!(ledger.tally(3, "a"), Some((2, Some(12))));
    assert_eq!(ledger.tally(3, "b"), Some((1, Some(1))));
}

#[test]
fn io_is_untracked_when_green_is_off() {
    let ledger = ledger_at(3, false);
    ledger.record(&[finding("a", 5)], 3 * DAY_MS);
    assert_eq!(ledger.tally(3, "a"), Some((1, None)));
}

#[test]
fn empty_signatures_are_skipped() {
    let ledger = ledger_at(3, true);
    assert_eq!(ledger.record(&[finding("", 5)], 3 * DAY_MS), 0);
    assert_eq!(ledger.overflow(3), 0);
    assert!(bucket(&ledger, 3, |b| b.counts.is_empty()));
}

#[test]
fn overflow_takes_new_signatures_past_the_cap() {
    let ledger = DetectionLedger::new(&cfg(8, 2), true, 1.0, DayThresholds::default(), 3 * DAY_MS);
    assert_eq!(
        ledger.record(&[finding("a", 1), finding("b", 1)], 3 * DAY_MS),
        0
    );
    assert_eq!(
        ledger.record(&[finding("c", 4), finding("a", 1)], 3 * DAY_MS),
        1
    );
    assert_eq!(ledger.tally(3, "a"), Some((2, Some(2))));
    assert_eq!(ledger.tally(3, "b"), Some((1, Some(1))));
    assert_eq!(ledger.tally(3, "c"), None);
    assert_eq!(ledger.overflow(3), 1);
    assert_eq!(bucket(&ledger, 3, |b| b.overflow.extra_io_ops), 4);
}

#[test]
fn hostile_signatures_go_to_overflow() {
    let ledger = ledger_at(3, true);
    let long = "s".repeat(MAX_TRACKED_SIGNATURE_BYTES + 1);
    let overflowed = ledger.record(&[finding(&long, 1), finding("x\ny", 1)], 3 * DAY_MS);
    assert_eq!(overflowed, 2);
    assert_eq!(ledger.tally(3, &long), None);
    assert_eq!(ledger.tally(3, "x\ny"), None);
    assert_eq!(ledger.overflow(3), 2);
}

#[test]
fn a_detection_never_reopens_a_sealed_day() {
    let ledger = ledger_at(3, true);
    ledger.record(&[finding("a", 1)], 3 * DAY_MS);
    ledger.tick(4 * DAY_MS, 0, 0);
    assert!(bucket(&ledger, 3, |b| b.sealed));
    ledger.record(&[finding("a", 1)], 3 * DAY_MS + 100);
    assert_eq!(ledger.tally(3, "a"), Some((1, Some(1))));
    assert_eq!(ledger.tally(4, "a"), Some((1, Some(1))));
    assert_eq!(ledger.status().sealed_through, Some(3));
}

#[test]
fn tick_flags_shed_and_rejects_on_both_days_across_midnight() {
    let ledger = ledger_at(3, true);
    ledger.tick(3 * DAY_MS, 0, 0);
    ledger.tick(4 * DAY_MS + 1, 5, 2);
    for day in [3, 4] {
        assert_eq!(
            bucket(&ledger, day, |b| (b.shed_traces, b.ingest_rejected)),
            (5, 2)
        );
    }
    let rev = bucket(&ledger, 4, |b| b.rev);
    ledger.tick(4 * DAY_MS + 2, 5, 2);
    assert_eq!(
        bucket(&ledger, 4, |b| (b.shed_traces, b.ingest_rejected)),
        (5, 2)
    );
    assert_eq!(bucket(&ledger, 4, |b| b.rev), rev);
}

#[test]
fn tick_drops_days_past_retention() {
    let ledger = DetectionLedger::new(&cfg(2, 10_000), true, 1.0, DayThresholds::default(), DAY_MS);
    for day in 2..=4 {
        ledger.record(&[finding("a", 1)], day * DAY_MS);
    }
    assert_eq!(ledger.tick(4 * DAY_MS, 0, 0), 2);
    assert_eq!(
        ledger.lock().days.keys().copied().collect::<Vec<_>>(),
        [3, 4]
    );
    let status = ledger.status();
    assert_eq!((status.oldest_day, status.current_day), (3, 4));
    assert_eq!(status.sealed_through, Some(3));
}

#[test]
fn drain_marks_today_as_a_gap() {
    let ledger = ledger_at(3, true);
    ledger.tick(4 * DAY_MS, 0, 0);
    assert!(!bucket(&ledger, 4, |b| b.gap));
    ledger.mark_drain_gap(4 * DAY_MS + 1);
    assert!(bucket(&ledger, 4, |b| b.gap));
}

#[test]
fn tick_once_carries_metric_losses_and_sets_the_gauge() {
    let ledger = ledger_at(3, true);
    ledger.record(&[finding("a", 1), finding("b", 1)], 3 * DAY_MS);
    let metrics = MetricsState::new();
    metrics.analysis_shed_traces_total.inc_by(4);
    metrics.otlp_rejected_channel_full.inc_by(2);
    metrics.otlp_rejected_memory_pressure.inc();
    tick_once(&ledger, &metrics, 3 * DAY_MS + 1);
    assert_eq!(
        bucket(&ledger, 3, |b| (b.shed_traces, b.ingest_rejected)),
        (4, 3)
    );
    assert_eq!(metrics.detection_ledger_signatures.get(), 2);
}

/// Days 3 and 4, each with signatures `a`, `b`, `c`.
fn two_full_days() -> DetectionLedger {
    let ledger = ledger_at(3, true);
    let batch = [finding("a", 1), finding("b", 2), finding("c", 3)];
    ledger.record(&batch, 3 * DAY_MS);
    ledger.record(&batch, 4 * DAY_MS);
    ledger
}

fn keys(page: &DetectionsPage) -> Vec<String> {
    page.counts
        .iter()
        .map(|r| format!("{}:{}", r.day, r.signature))
        .collect()
}

fn page_days(page: &DetectionsPage) -> Vec<u32> {
    page.days.iter().map(|d| d.day).collect()
}

#[test]
fn page_walks_days_and_signatures_in_order() {
    let ledger = two_full_days();
    let first = ledger.page(None, None, 2, false);
    assert_eq!(first.next_after.as_deref(), Some("3:b"));
    let second = ledger.page(None, Some(&at(3, "b")), 2, false);
    assert_eq!(second.next_after.as_deref(), Some("4:a"));
    let third = ledger.page(None, Some(&at(4, "a")), 2, false);
    assert_eq!(third.next_after, None);
    let all: Vec<String> = [&first, &second, &third]
        .into_iter()
        .flat_map(keys)
        .collect();
    assert_eq!(all, ["3:a", "3:b", "3:c", "4:a", "4:b", "4:c"]);
    assert_eq!(third.counts[0].detections, 1);
    assert_eq!(third.counts[0].extra_io_ops, Some(2));
    assert_eq!((third.oldest_day, third.current_day), (3, 4));
    assert_eq!(third.ledger_id, ledger.status().ledger_id);
}

#[test]
fn day_rows_follow_their_last_count() {
    let ledger = two_full_days();
    assert_eq!(
        page_days(&ledger.page(None, None, 2, false)),
        Vec::<u32>::new()
    );
    let second = ledger.page(None, Some(&at(3, "b")), 2, false);
    assert_eq!(page_days(&second), [3]);
    assert!(second.days[0].gap, "day 3 opened the ledger");
    assert_eq!(
        page_days(&ledger.page(None, Some(&at(4, "a")), 2, false)),
        [4]
    );
    // A page ending on day 3's last row carries day 3, the next one never.
    let ends_on_3 = ledger.page(None, None, 3, false);
    assert_eq!(
        (keys(&ends_on_3).len(), page_days(&ends_on_3)),
        (3, vec![3])
    );
    assert_eq!(
        page_days(&ledger.page(None, Some(&at(3, "c")), 3, false)),
        [4]
    );
}

#[test]
fn an_empty_day_still_gets_its_row() {
    let ledger = ledger_at(3, false);
    ledger.tick(4 * DAY_MS, 7, 0);
    ledger.record(&[finding("a", 1)], 5 * DAY_MS);
    let page = ledger.page(None, None, 10, false);
    assert_eq!(keys(&page), ["5:a"]);
    assert_eq!(page_days(&page), [3, 4, 5]);
    assert_eq!(page.days[1].shed_traces, 7);
    assert!(page.days[0].sealed && !page.days[2].sealed);
    assert_eq!(page.counts[0].extra_io_ops, None, "green off");
    assert_eq!(page.days[2].overflow_extra_io_ops, None);
    assert_eq!(page.sealed_through, Some(3), "day 4 seals on the next tick");
}

#[test]
fn an_empty_day_rides_one_page_only() {
    let ledger = ledger_at(3, true);
    ledger.record(
        &[finding("a", 1), finding("b", 1), finding("c", 1)],
        3 * DAY_MS,
    );
    ledger.tick(4 * DAY_MS, 0, 0);
    ledger.record(&[finding("a", 1)], 5 * DAY_MS);
    let first = ledger.page(None, None, 3, false);
    assert_eq!(first.next_after.as_deref(), Some("3:c"));
    let second = ledger.page(None, Some(&at(3, "c")), 3, false);
    assert_eq!(keys(&second), ["5:a"]);
    let all: Vec<u32> = [&first, &second].into_iter().flat_map(page_days).collect();
    assert_eq!(all, [3, 4, 5]);
}

#[test]
fn page_starts_at_since_day() {
    let ledger = two_full_days();
    let page = ledger.page(Some(4), None, 10, false);
    assert_eq!(keys(&page), ["4:a", "4:b", "4:c"]);
    assert_eq!(page_days(&page), [4]);
    assert_eq!(
        page.oldest_day, 3,
        "the horizon is the ledger's, not the page's"
    );
    assert!(ledger.page(Some(5), None, 10, false).counts.is_empty());
}

#[test]
fn page_stops_at_the_byte_budget() {
    let ledger = ledger_at(3, true);
    let batch: Vec<Finding> = (0..4000)
        .map(|i| finding(&format!("{i:04}{}", "x".repeat(996)), 0))
        .collect();
    ledger.record(&batch, 3 * DAY_MS);
    let page = ledger.page(None, None, 5000, false);
    // The room the day's row will need is kept out of the budget.
    let fits = (MAX_PAGE_BYTES - DAY_ROW_OVERHEAD_BYTES) / (1000 + ROW_OVERHEAD_BYTES);
    assert_eq!(page.counts.len(), fits);
    assert!(page.days.is_empty(), "day 3 has rows left");
    let last = &page.counts[fits - 1].signature;
    assert_eq!(page.next_after, Some(format!("3:{last}")));
}

#[test]
fn page_bytes_count_the_json_escapes() {
    let ledger = ledger_at(3, true);
    let batch: Vec<Finding> = (0..4000)
        .map(|i| finding(&format!("{i:04}{}", "\"".repeat(996)), 0))
        .collect();
    ledger.record(&batch, 3 * DAY_MS);
    let page = ledger.page(None, None, 5000, false);
    assert!(page.next_after.is_some(), "the budget must cut the page");
    let body = serde_json::to_vec(&page).expect("serialize");
    assert!(body.len() <= MAX_PAGE_BYTES, "{} bytes", body.len());
}

fn day_row(ledger: &DetectionLedger, day: u32) -> DayRow {
    ledger
        .page(None, None, 5000, false)
        .days
        .into_iter()
        .find(|row| row.day == day)
        .expect("day")
}

/// A batch whose high bound is twice its mid, the tests of the high bound
/// build theirs with [`with_high`].
fn carbon(mid: f64, low: f64, avoidable: u64, total: u64) -> DayCarbon {
    DayCarbon {
        gco2_mid: mid,
        gco2_low: low,
        gco2_high: mid * 2.0,
        avoidable_io_ops: avoidable,
        total_io_ops: total,
    }
}

fn with_high(high: f64) -> DayCarbon {
    DayCarbon {
        gco2_high: high,
        ..carbon(0.5, 0.25, 1, 4)
    }
}

fn models(tags: &[&str]) -> Vec<String> {
    tags.iter().map(ToString::to_string).collect()
}

#[test]
fn avoidable_carbon_sums_across_the_batches_of_a_day() {
    let ledger = ledger_at(3, true);
    ledger.record_avoidable(carbon(0.5, 0.25, 10, 40), &[], 3 * DAY_MS + 1);
    ledger.record_avoidable(carbon(0.25, 0.125, 5, 20), &[], 3 * DAY_MS + 2);
    let row = day_row(&ledger, 3);
    assert_eq!(row.avoidable_gco2, Some(0.75));
    assert_eq!(row.avoidable_gco2_low, Some(0.375));
    assert_eq!(row.avoidable_gco2_high, Some(1.5));
    assert_eq!(row.avoidable_io_ops, Some(15));
    assert_eq!(row.total_io_ops, Some(60));
}

#[test]
fn avoidable_carbon_is_absent_until_a_batch_brings_it() {
    let ledger = ledger_at(3, true);
    let row = day_row(&ledger, 3);
    assert_eq!(row.avoidable_gco2, None);
    assert_eq!(row.avoidable_gco2_low, None);
    assert_eq!(row.avoidable_gco2_high, None);
    assert_eq!(row.avoidable_io_ops, None);
    assert_eq!(row.total_io_ops, None);
    let json = serde_json::to_value(&row).expect("serialize");
    for key in [
        "avoidable_gco2",
        "avoidable_gco2_low",
        "avoidable_gco2_high",
        "avoidable_io_ops",
        "total_io_ops",
    ] {
        assert!(json.get(key).is_none(), "{key}");
    }
}

#[test]
fn a_batch_without_avoidable_io_still_reports_zero() {
    let ledger = ledger_at(3, true);
    ledger.record_avoidable(carbon(0.0, 0.0, 0, 12), &[], 3 * DAY_MS);
    let row = day_row(&ledger, 3);
    assert_eq!(row.avoidable_gco2, Some(0.0));
    assert_eq!(row.avoidable_gco2_low, Some(0.0));
    assert_eq!(row.avoidable_io_ops, Some(0));
    assert_eq!(row.total_io_ops, Some(12));
}

#[test]
fn avoidable_carbon_never_lands_on_a_sealed_day() {
    let ledger = ledger_at(3, true);
    ledger.record_avoidable(carbon(1.0, 0.5, 2, 8), &[], 3 * DAY_MS);
    ledger.tick(4 * DAY_MS, 0, 0);
    ledger.record_avoidable(carbon(1.0, 0.5, 2, 8), &[], 3 * DAY_MS + 100);
    for day in [3, 4] {
        let row = day_row(&ledger, day);
        assert_eq!(row.avoidable_gco2, Some(1.0), "day {day}");
        assert_eq!(row.total_io_ops, Some(8), "day {day}");
    }
}

#[test]
fn non_finite_or_negative_carbon_is_ignored() {
    let ledger = ledger_at(3, true);
    for bad in [
        carbon(f64::NAN, 0.1, 3, 9),
        carbon(f64::INFINITY, 0.1, 3, 9),
        carbon(-1.0, 0.1, 3, 9),
        carbon(0.1, f64::NAN, 3, 9),
        carbon(0.1, -1.0, 3, 9),
        with_high(f64::NAN),
        with_high(f64::INFINITY),
        with_high(-1.0),
    ] {
        ledger.record_avoidable(bad, &[], 3 * DAY_MS);
    }
    let row = day_row(&ledger, 3);
    assert_eq!(row.avoidable_gco2, None);
    assert_eq!(row.avoidable_gco2_low, None);
    assert_eq!(row.avoidable_io_ops, None);
    assert_eq!(row.total_io_ops, None);
}

#[test]
fn avoidable_carbon_makes_an_acked_day_dirty() {
    let ledger = ledger_at(3, true);
    ledger.record(&[finding("a", 1)], 3 * DAY_MS);
    let snapshot = ledger.dirty_days(false).remove(0);
    ledger.ack_day(3, snapshot.rev);
    assert!(ledger.dirty_days(false).is_empty());
    ledger.record_avoidable(carbon(0.5, 0.25, 1, 4), &[], 3 * DAY_MS);
    let dirty = ledger.dirty_days(false);
    assert_eq!(dirty.len(), 1);
    assert_eq!(dirty[0].day, 3);
    assert!(dirty[0].rows.is_empty());
    assert_eq!(dirty[0].meta.avoidable_gco2, Some(0.5));
}

#[test]
fn a_scored_batch_adds_its_high_bound_and_models_to_the_day() {
    let ledger = ledger_at(3, true);
    ledger.record_avoidable(with_high(2.0), &models(&["io_proxy_v3"]), 3 * DAY_MS + 1);
    ledger.record_avoidable(
        with_high(3.0),
        &models(&["alumet_rapl", "io_proxy_v3"]),
        3 * DAY_MS + 2,
    );
    let row = day_row(&ledger, 3);
    assert_eq!(row.avoidable_gco2_high, Some(5.0));
    assert_eq!(row.energy_models, ["alumet_rapl", "io_proxy_v3"]);
    let json = serde_json::to_value(&row).expect("serialize");
    assert_eq!(json["avoidable_gco2_high"], 5.0);
    assert_eq!(
        json["energy_models"],
        serde_json::json!(["alumet_rapl", "io_proxy_v3"])
    );
}

#[test]
fn record_avoidable_skips_a_non_finite_high_bound() {
    let ledger = ledger_at(3, true);
    for high in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.5] {
        ledger.record_avoidable(with_high(high), &models(&["io_proxy_v3"]), 3 * DAY_MS);
    }
    let row = day_row(&ledger, 3);
    assert_eq!(row.avoidable_gco2, None);
    assert_eq!(row.avoidable_gco2_high, None);
    assert!(
        row.energy_models.is_empty(),
        "a refused batch brings no model"
    );
}

fn service_traces(entries: &[(&str, u64)]) -> BTreeMap<Arc<str>, u64> {
    entries.iter().map(|&(s, n)| (Arc::from(s), n)).collect()
}

#[test]
fn traces_are_counted_per_day_and_per_service() {
    let ledger = ledger_at(3, true);
    ledger.record_traces(3, &service_traces(&[("a", 3), ("b", 1)]), 3 * DAY_MS + 1);
    ledger.record_traces(2, &service_traces(&[("a", 1)]), 3 * DAY_MS + 2);
    let row = day_row(&ledger, 3);
    assert_eq!(row.traces_analyzed, 5);
    assert_eq!(
        row.traces_by_service,
        BTreeMap::from([("a".to_string(), 4), ("b".to_string(), 1)])
    );
    let json = serde_json::to_value(&row).expect("serialize");
    assert_eq!(json["traces_analyzed"], 5);
    assert_eq!(
        json["traces_by_service"],
        serde_json::json!({"a": 4, "b": 1})
    );
}

#[test]
fn services_past_the_day_cap_count_under_other() {
    assert_eq!(MAX_TRACES_BY_SERVICE, 256, "docs/QUERY-API.md states it");
    let ledger = ledger_at(3, true);
    let names: Vec<String> = (0..=MAX_TRACES_BY_SERVICE)
        .map(|i| format!("svc-{i:05}"))
        .collect();
    let batch: BTreeMap<Arc<str>, u64> = names.iter().map(|n| (Arc::from(&**n), 1)).collect();
    ledger.record_traces(batch.len() as u64, &batch, 3 * DAY_MS);
    let row = day_row(&ledger, 3);
    assert_eq!(row.traces_analyzed, MAX_TRACES_BY_SERVICE as u64 + 1);
    assert_eq!(row.traces_by_service.len(), MAX_TRACES_BY_SERVICE + 1);
    assert_eq!(row.traces_by_service["_other"], 1);
    assert!(
        !row.traces_by_service
            .contains_key(&names[MAX_TRACES_BY_SERVICE])
    );

    // A service already counted keeps its own key, a new one joins `_other`.
    ledger.record_traces(
        2,
        &service_traces(&[("svc-00000", 1), ("zzz-late", 1)]),
        3 * DAY_MS + 1,
    );
    let row = day_row(&ledger, 3);
    assert_eq!(row.traces_by_service["svc-00000"], 2);
    assert_eq!(row.traces_by_service["_other"], 2);
    assert_eq!(row.traces_by_service.len(), MAX_TRACES_BY_SERVICE + 1);
    assert_eq!(
        row.traces_by_service.values().sum::<u64>(),
        MAX_TRACES_BY_SERVICE as u64 + 3,
        "the cap folds names, it never loses a trace"
    );
}

#[test]
fn a_service_name_that_is_not_trackable_counts_under_other() {
    let ledger = ledger_at(3, true);
    let longest = "s".repeat(MAX_SERVICE_LENGTH);
    let too_long = "s".repeat(MAX_SERVICE_LENGTH + 1);
    ledger.record_traces(
        5,
        &service_traces(&[
            ("order-svc", 1),
            (longest.as_str(), 1),
            (too_long.as_str(), 1),
            ("bad\nname", 1),
            ("", 1),
        ]),
        3 * DAY_MS,
    );
    let row = day_row(&ledger, 3);
    assert_eq!(
        row.traces_by_service,
        BTreeMap::from([
            ("_other".to_string(), 3),
            (longest, 1),
            ("order-svc".to_string(), 1),
        ])
    );
    assert_eq!(row.traces_analyzed, 5);
}

/// `count` distinct services of 256 bytes each, one trace apiece.
fn long_services(count: usize) -> BTreeMap<Arc<str>, u64> {
    (0..count)
        .map(|i| (Arc::from(format!("{i:05}{}", "s".repeat(251))), 1))
        .collect()
}

#[test]
fn the_day_row_estimate_never_undercounts_the_serialized_row() {
    let ledger = ledger_at(3, true);
    let mut services = long_services(MAX_TRACES_BY_SERVICE + 1);
    services.insert(Arc::from("quote\"and\\slash"), 7);
    ledger.record_traces(9, &services, 3 * DAY_MS);
    ledger.record_avoidable(
        with_high(1.0),
        &models(&["alumet_rapl", "io_proxy_v3+cal"]),
        3 * DAY_MS,
    );
    let estimate = bucket(&ledger, 3, day_row_bytes);
    let actual = serde_json::to_vec(&day_row(&ledger, 3)).expect("serialize");
    assert!(estimate >= actual.len(), "{estimate} < {}", actual.len());
    // Tight enough to be a budget: within a tenth of the real size.
    assert!(
        estimate * 10 <= actual.len() * 11,
        "{estimate} vs {}",
        actual.len()
    );
}

/// Every page of a walk, each resumed from the cursor of the one before.
fn walk(ledger: &DetectionLedger) -> Vec<DetectionsPage> {
    let mut pages = Vec::new();
    let mut after = None;
    while pages.len() < 100 {
        let page = ledger.page(None, after.as_ref(), 5000, false);
        let next = page.next_after.clone();
        pages.push(page);
        let Some(next) = next else {
            return pages;
        };
        let (day, signature) = next.split_once(':').expect("a <day>:<signature> cursor");
        after = Some(at(day.parse().expect("a day"), signature));
    }
    panic!("the walk did not end");
}

/// A ledger of `days`, each with 257 services of 256 bytes and, when
/// `with_rows` says so, 80 count rows of 1000-byte signatures.
fn ledger_of_big_days(
    days: std::ops::Range<u32>,
    with_rows: impl Fn(u32) -> bool,
) -> DetectionLedger {
    let ledger = DetectionLedger::new(
        &cfg(31, 10_000),
        true,
        1.0,
        DayThresholds::default(),
        u64::from(days.start) * DAY_MS,
    );
    let services = long_services(MAX_TRACES_BY_SERVICE + 1);
    let findings: Vec<Finding> = (0..80)
        .map(|i| finding(&format!("{i:03}{}", "x".repeat(997)), 1))
        .collect();
    for day in days {
        let now_ms = u64::from(day) * DAY_MS;
        if with_rows(day) {
            ledger.record(&findings, now_ms);
        }
        ledger.record_traces(services.len() as u64, &services, now_ms);
    }
    ledger
}

fn walked_days(pages: &[DetectionsPage]) -> Vec<u32> {
    pages
        .iter()
        .flat_map(|p| p.days.iter().map(|d| d.day))
        .collect()
}

#[test]
fn day_rows_count_in_the_page_size_bound() {
    // 31 days of 80 rows (about 2.8 MB) and a day row near 73 KB (about
    // 2.3 MB): the rows alone fit one page, the rows and the day rows do not.
    let ledger = ledger_of_big_days(3..34, |_| true);
    let pages = walk(&ledger);
    assert!(pages.len() >= 2, "the bound must cut the walk");
    for page in &pages {
        let body = serde_json::to_vec(page).expect("serialize");
        assert!(body.len() <= MAX_PAGE_BYTES, "{} bytes", body.len());
    }
    // The cursor resumes with no day and no row lost or repeated.
    assert_eq!(walked_days(&pages), (3..34).collect::<Vec<_>>());
    let rows: Vec<(u32, String)> = pages
        .iter()
        .flat_map(|p| p.counts.iter().map(|r| (r.day, r.signature.clone())))
        .collect();
    let expected: Vec<(u32, String)> = (3..34)
        .flat_map(|day| (0..80).map(move |i| (day, format!("{i:03}{}", "x".repeat(997)))))
        .collect();
    assert_eq!(rows, expected);
    assert!(pages.last().is_some_and(|p| p.next_after.is_none()));
}

#[test]
fn the_retained_days_at_the_service_cap_fit_one_page_without_any_count_row() {
    // No count row means no cursor, so such a page cannot be cut: the day
    // rows alone must stay under the bound.
    let ledger = ledger_of_big_days(3..34, |_| false);
    let pages = walk(&ledger);
    assert_eq!(pages.len(), 1);
    assert!(pages[0].counts.is_empty());
    assert_eq!(walked_days(&pages), (3..34).collect::<Vec<_>>());
    let body = serde_json::to_vec(&pages[0]).expect("serialize");
    assert!(body.len() < MAX_PAGE_BYTES, "{} bytes", body.len());
}

/// The 31 retained days, each with 257 services of 256 bytes that are almost
/// all quotes: the widest JSON for such a name, which doubles the day rows to
/// about 130 KB and makes their estimate (about 4.29 MB for the 31) read above
/// the page bound.
fn ledger_of_escaped_days() -> DetectionLedger {
    let ledger = DetectionLedger::new(
        &cfg(31, 10_000),
        true,
        1.0,
        DayThresholds::default(),
        3 * DAY_MS,
    );
    let services: BTreeMap<Arc<str>, u64> = (0..=MAX_TRACES_BY_SERVICE)
        .map(|i| (Arc::from(format!("{i:03}{}", "\"".repeat(253))), 1))
        .collect();
    for day in 3..34_u64 {
        ledger.record_traces(services.len() as u64, &services, day * DAY_MS);
    }
    ledger
}

#[test]
fn service_names_that_are_all_escapes_still_fit_the_retained_days_in_one_page() {
    let pages = walk(&ledger_of_escaped_days());
    assert_eq!(pages.len(), 1);
    assert_eq!(walked_days(&pages), (3..34).collect::<Vec<_>>());
    let body = serde_json::to_vec(&pages[0]).expect("serialize");
    assert!(body.len() < MAX_PAGE_BYTES, "{} bytes", body.len());
}

#[test]
fn the_first_count_row_of_a_page_is_admitted_whatever_the_reserved_day_rows() {
    // The day rows ahead of the only count row already estimate above the
    // bound. A page cut there would have no cursor and end the walk, losing
    // the row and its day.
    let ledger = ledger_of_escaped_days();
    ledger.record(&[finding("last", 1)], 33 * DAY_MS);
    let pages = walk(&ledger);
    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].counts.len(), 1);
    assert_eq!(pages[0].counts[0].signature, "last");
    assert_eq!(walked_days(&pages), (3..34).collect::<Vec<_>>());
    assert!(pages[0].next_after.is_none());
    let body = serde_json::to_vec(&pages[0]).expect("serialize");
    assert!(body.len() < MAX_PAGE_BYTES, "{} bytes", body.len());
}

#[test]
fn record_traces_bumps_the_revision() {
    let ledger = ledger_at(3, true);
    ledger.record(&[finding("a", 1)], 3 * DAY_MS);
    let snapshot = ledger.dirty_days(false).remove(0);
    ledger.ack_day(3, snapshot.rev);
    assert!(ledger.dirty_days(false).is_empty());

    ledger.record_traces(1, &service_traces(&[("a", 1)]), 3 * DAY_MS + 1);
    let dirty = ledger.dirty_days(false);
    assert_eq!(dirty.len(), 1);
    assert_eq!(dirty[0].day, 3);
    assert!(dirty[0].rev > snapshot.rev);
    assert!(dirty[0].rows.is_empty(), "only the day row travels again");
    assert_eq!(dirty[0].meta.traces_analyzed, 1);
}

#[test]
fn day_rows_carry_the_n_plus_one_threshold_and_window() {
    let defaults = DetectConfig::default();
    let ledger = DetectionLedger::new(
        &cfg(8, 10_000),
        true,
        1.0,
        DayThresholds::from(&DetectConfig {
            n_plus_one_threshold: 9,
            window_ms: 750,
            ..defaults.clone()
        }),
        3 * DAY_MS,
    );
    let thresholds = day_row(&ledger, 3).thresholds;
    assert_eq!(thresholds.n_plus_one_threshold, 9);
    assert_eq!(thresholds.n_plus_one_window_ms, 750);
    let thresholds = day_row(&ledger_at(3, true), 3).thresholds;
    assert_eq!(
        thresholds.n_plus_one_threshold,
        defaults.n_plus_one_threshold
    );
    assert_eq!(thresholds.n_plus_one_window_ms, defaults.window_ms);
}

#[test]
fn a_day_row_serializes_the_contract_keys() {
    let json = serde_json::to_value(day_row(&ledger_at(3, true), 3)).expect("serialize");
    assert_eq!(json["traces_analyzed"], 0);
    for key in ["avoidable_gco2_high", "energy_models", "traces_by_service"] {
        assert!(json.get(key).is_none(), "{key} is absent on a fresh day");
    }
    let thresholds = &json["thresholds"];
    assert_eq!(thresholds["n_plus_one_threshold"], 5);
    assert_eq!(thresholds["n_plus_one_window_ms"], 500);
}

const SLOW: &str = "slow_sql:svc:GET__a:0123456789abcdef0123456789abcdef";
const CHATTY: &str = "chatty_service:svc:GET__b:0123456789abcdef0123456789abcdef";

fn passes(entries: &[(&str, u64)]) -> HashMap<Arc<str>, u64> {
    entries.iter().map(|&(s, n)| (Arc::from(s), n)).collect()
}

fn row(ledger: &DetectionLedger, day: u32, signature: &str) -> Option<CountRow> {
    ledger
        .page(None, None, 5000, false)
        .counts
        .into_iter()
        .find(|r| r.day == day && r.signature == signature)
}

#[test]
fn set_watch_keeps_trackable_thresholded_signatures_up_to_the_cap() {
    let ledger = DetectionLedger::new(&cfg(8, 2), true, 1.0, DayThresholds::default(), 3 * DAY_MS);
    let hex = "0123456789abcdef0123456789abcdef";
    let head = "slow_sql:svc:";
    let long = format!(
        "{head}{}:{hex}",
        "e".repeat(MAX_TRACKED_SIGNATURE_BYTES + 1 - head.len() - 1 - hex.len())
    );
    assert_eq!(long.len(), MAX_TRACKED_SIGNATURE_BYTES + 1);
    let control = format!("slow_sql:s\nvc:GET__a:{hex}");
    let serialized = format!("serialized_calls:svc:GET__c:{hex}");
    ledger.set_watch(&[
        long,
        control,
        SLOW.to_string(),
        CHATTY.to_string(),
        serialized,
    ]);
    let watch = ledger.watch();
    assert_eq!(watch.len(), 2);
    assert!(watch.watches(&FindingType::SlowSql));
    assert!(watch.watches(&FindingType::ChattyService));
    assert!(!watch.watches(&FindingType::SerializedCalls));
    ledger.set_watch(&[]);
    assert!(ledger.watch().is_empty());
}

#[test]
fn below_passes_open_a_row_without_detections() {
    let ledger = ledger_at(3, true);
    ledger.record_below(&passes(&[(SLOW, 3)]), 3 * DAY_MS);
    let row = row(&ledger, 3, SLOW).expect("row");
    assert_eq!(row.detections, 0);
    assert_eq!(row.below_threshold_passes, Some(3));
    let json = serde_json::to_value(&row).expect("serialize");
    assert_eq!(json["below_threshold_passes"], 3);
}

#[test]
fn below_passes_add_to_a_detected_row() {
    let ledger = ledger_at(3, true);
    ledger.record(&[finding(SLOW, 0)], 3 * DAY_MS);
    ledger.record_below(&passes(&[(SLOW, 2)]), 3 * DAY_MS);
    let row = row(&ledger, 3, SLOW).expect("row");
    assert_eq!(row.detections, 1);
    assert_eq!(row.below_threshold_passes, Some(2));
}

#[test]
fn a_row_without_passes_has_no_below_key() {
    let ledger = ledger_at(3, true);
    ledger.record(&[finding("a", 1)], 3 * DAY_MS);
    let json = serde_json::to_value(row(&ledger, 3, "a").expect("row")).expect("serialize");
    assert!(json.get("below_threshold_passes").is_none());
}

#[test]
fn below_passes_never_land_on_a_sealed_day() {
    let ledger = ledger_at(3, true);
    ledger.tick(4 * DAY_MS, 0, 0);
    ledger.record_below(&passes(&[(SLOW, 1)]), 3 * DAY_MS + 5);
    assert!(row(&ledger, 3, SLOW).is_none());
    assert_eq!(
        row(&ledger, 4, SLOW).expect("row").below_threshold_passes,
        Some(1)
    );
}

#[test]
fn below_passes_respect_the_watch_row_cap() {
    let ledger = DetectionLedger::new(&cfg(8, 1), true, 1.0, DayThresholds::default(), 3 * DAY_MS);
    ledger.record_below(&passes(&[(SLOW, 4)]), 3 * DAY_MS);
    ledger.record_below(&passes(&[(CHATTY, 2)]), 3 * DAY_MS);
    assert!(row(&ledger, 3, SLOW).is_some());
    assert!(row(&ledger, 3, CHATTY).is_none());
    assert_eq!(ledger.overflow(3), 0);
}

#[test]
fn a_watch_row_never_pushes_a_detection_into_overflow() {
    let ledger = DetectionLedger::new(&cfg(8, 1), true, 1.0, DayThresholds::default(), 3 * DAY_MS);
    ledger.record_below(&passes(&[(SLOW, 4)]), 3 * DAY_MS);
    ledger.record(&[finding("a", 1)], 3 * DAY_MS);
    assert_eq!(row(&ledger, 3, "a").expect("row").detections, 1);
    assert_eq!(ledger.overflow(3), 0);
    assert_eq!(
        row(&ledger, 3, SLOW).expect("row").below_threshold_passes,
        Some(4)
    );
    ledger.record(&[finding("b", 1)], 3 * DAY_MS);
    assert_eq!(ledger.overflow(3), 1, "the detection cap still holds");
}

#[test]
fn a_detection_on_a_watch_row_frees_its_watch_slot() {
    let ledger = DetectionLedger::new(&cfg(8, 1), true, 1.0, DayThresholds::default(), 3 * DAY_MS);
    ledger.record_below(&passes(&[(SLOW, 1)]), 3 * DAY_MS);
    ledger.record(&[finding(SLOW, 0)], 3 * DAY_MS);
    ledger.record_below(&passes(&[(CHATTY, 1)]), 3 * DAY_MS);
    assert!(row(&ledger, 3, CHATTY).is_some());
}

#[test]
fn a_day_never_holds_more_than_twice_the_cap() {
    let ledger = DetectionLedger::new(&cfg(8, 1), true, 1.0, DayThresholds::default(), 3 * DAY_MS);
    ledger.record(&[finding("a", 1)], 3 * DAY_MS);
    ledger.record_below(&passes(&[(SLOW, 1)]), 3 * DAY_MS);
    ledger.record(&[finding(SLOW, 0)], 3 * DAY_MS);
    ledger.record_below(&passes(&[(CHATTY, 1)]), 3 * DAY_MS);
    assert!(row(&ledger, 3, CHATTY).is_none());
    assert_eq!(ledger.overflow(3), 0);
}

#[test]
fn below_passes_make_an_acked_day_dirty() {
    let ledger = ledger_at(3, true);
    ledger.record(&[finding("a", 1)], 3 * DAY_MS);
    ledger.ack_day(3, ledger.dirty_days(false)[0].rev);
    ledger.record_below(&passes(&[(SLOW, 1)]), 3 * DAY_MS);
    let dirty = ledger.dirty_days(false);
    assert_eq!(dirty.len(), 1);
    assert_eq!(dirty[0].day, 3);
    let rows: Vec<&str> = dirty[0].rows.iter().map(|r| r.signature.as_str()).collect();
    assert_eq!(rows, [SLOW]);
}

#[test]
fn every_day_row_carries_the_ledger_thresholds() {
    let ledger = ledger_at(3, true);
    let json = serde_json::to_value(day_row(&ledger, 3)).expect("serialize");
    assert_eq!(
        json["thresholds"],
        serde_json::json!({
            "slow_query_threshold_ms": 500,
            "slow_http_threshold_ms": 500,
            "max_fanout": 20,
            "chatty_threshold": 15,
            "pool_saturation_threshold": 10,
            "serialized_min_calls": 3,
            "n_plus_one_threshold": 5,
            "n_plus_one_window_ms": 500
        })
    );
}

/// `(signature, grouping, detections)` of a split page.
fn split_rows(ledger: &DetectionLedger) -> Vec<(String, String, u64)> {
    ledger
        .page(None, None, 5000, true)
        .counts
        .into_iter()
        .map(|r| (r.signature, r.grouping.to_string(), r.detections))
        .collect()
}

fn owned(rows: &[(&str, &str, u64)]) -> Vec<(String, String, u64)> {
    rows.iter()
        .map(|&(s, g, n)| (s.to_string(), g.to_string(), n))
        .collect()
}

#[test]
fn a_signature_counts_apart_in_each_grouping() {
    let ledger = ledger_at(3, true);
    let overflowed = ledger.record(
        &[
            grouped("a", "ns-a", 1),
            grouped("a", "ns-b", 2),
            finding("a", 3),
        ],
        3 * DAY_MS,
    );
    assert_eq!(overflowed, 0);
    assert_eq!(
        split_rows(&ledger),
        owned(&[("a", "", 1), ("a", "ns-a", 1), ("a", "ns-b", 1)])
    );
    let page = ledger.page(None, None, 5000, true);
    let json = serde_json::to_value(&page).expect("serialize");
    assert_eq!(json["split"], "grouping");
    assert!(
        json["counts"][0].get("grouping").is_none(),
        "empty is omitted"
    );
    assert_eq!(json["counts"][1]["grouping"], "ns-a");
    assert_eq!(json["counts"][2]["extra_io_ops"], 2);
}

#[test]
fn the_cap_counts_rows_not_signatures() {
    let ledger = DetectionLedger::new(&cfg(8, 2), true, 1.0, DayThresholds::default(), 3 * DAY_MS);
    let overflowed = ledger.record(
        &[
            grouped("a", "ns-a", 1),
            grouped("a", "ns-b", 1),
            grouped("b", "ns-a", 1),
            grouped("a", "ns-c", 1),
        ],
        3 * DAY_MS,
    );
    assert_eq!(
        overflowed, 1,
        "a signature without a row that day overflows"
    );
    assert_eq!(ledger.overflow(3), 1);
    assert_eq!(
        split_rows(&ledger),
        owned(&[("a", "", 1), ("a", "ns-a", 1), ("a", "ns-b", 1)])
    );
}

#[test]
fn a_watched_signature_at_the_cap_counts_a_new_grouping_on_its_ungrouped_row() {
    let ledger = DetectionLedger::new(&cfg(8, 2), true, 1.0, DayThresholds::default(), 3 * DAY_MS);
    ledger.record_below(&passes(&[(SLOW, 3)]), 3 * DAY_MS);
    ledger.record(&[finding("a", 1), finding("b", 1)], 3 * DAY_MS);
    let overflowed = ledger.record(&[grouped(SLOW, "ns-a", 2)], 3 * DAY_MS);
    assert_eq!(overflowed, 0);
    assert_eq!(ledger.overflow(3), 0);
    assert_eq!(ledger.tally(3, SLOW), Some((1, Some(2))));
    let slow = row(&ledger, 3, SLOW).expect("row");
    assert_eq!(slow.below_threshold_passes, Some(3));
}

#[test]
fn below_threshold_passes_land_on_the_ungrouped_row() {
    let ledger = ledger_at(3, true);
    ledger.record(&[grouped(SLOW, "ns-a", 0)], 3 * DAY_MS);
    ledger.record_below(&passes(&[(SLOW, 2)]), 3 * DAY_MS);
    let page = ledger.page(None, None, 5000, true);
    let rows: Vec<_> = page
        .counts
        .iter()
        .map(|r| (&*r.grouping, r.detections, r.below_threshold_passes))
        .collect();
    assert_eq!(rows, [("", 0, Some(2)), ("ns-a", 1, None)]);
}

#[test]
fn an_unsplit_page_sums_a_signature_over_its_groupings() {
    let ledger = ledger_at(3, true);
    ledger.record(
        &[
            grouped(SLOW, "ns-a", 1),
            grouped(SLOW, "ns-b", 2),
            finding(SLOW, 4),
        ],
        3 * DAY_MS,
    );
    ledger.record_below(&passes(&[(SLOW, 3)]), 3 * DAY_MS);
    let page = ledger.page(None, None, 5000, false);
    assert_eq!(page.counts.len(), 1);
    let row = &page.counts[0];
    assert_eq!(row.signature, SLOW);
    assert_eq!(row.detections, 3);
    assert_eq!(row.extra_io_ops, Some(7));
    assert_eq!(row.below_threshold_passes, Some(3));
    let json = serde_json::to_value(&page).expect("serialize");
    assert!(json["counts"][0].get("grouping").is_none());
    assert!(json.get("split").is_none());
    assert!(json.get("next_after_grouping").is_none());
}

#[test]
fn an_unsplit_cursor_skips_every_grouping_of_its_signature() {
    let ledger = ledger_at(3, true);
    ledger.record(
        &[
            grouped("a", "ns-a", 1),
            grouped("a", "ns-b", 1),
            grouped("b", "ns-a", 1),
        ],
        3 * DAY_MS,
    );
    let first = ledger.page(None, None, 1, false);
    assert_eq!(keys(&first), ["3:a"]);
    assert_eq!(first.counts[0].detections, 2);
    assert_eq!(first.next_after.as_deref(), Some("3:a"));
    assert_eq!(first.next_after_grouping, None);
    let second = ledger.page(None, Some(&at(3, "a")), 1, false);
    assert_eq!(keys(&second), ["3:b"]);
    assert_eq!(second.next_after, None);
}

#[test]
fn a_split_cursor_resumes_inside_a_signature() {
    let ledger = ledger_at(3, true);
    ledger.record(
        &[
            grouped("a", "ns-a", 1),
            grouped("a", "ns-b", 1),
            finding("b", 1),
        ],
        3 * DAY_MS,
    );
    let first = ledger.page(None, None, 1, true);
    assert_eq!(first.next_after.as_deref(), Some("3:a"));
    assert_eq!(first.next_after_grouping.as_deref(), Some("ns-a"));
    let cursor = LedgerCursor {
        grouping: "ns-a".to_string(),
        ..at(3, "a")
    };
    let second = ledger.page(None, Some(&cursor), 5000, true);
    let rest: Vec<_> = second
        .counts
        .iter()
        .map(|r| (r.signature.as_str(), &*r.grouping))
        .collect();
    assert_eq!(rest, [("a", "ns-b"), ("b", "")]);
}

#[test]
fn a_split_page_budget_counts_the_grouping() {
    let ledger = ledger_at(3, true);
    let grouping = "g".repeat(500);
    let batch: Vec<Finding> = (0..8000)
        .map(|i| grouped(&format!("{i:04}{}", "x".repeat(496)), &grouping, 0))
        .collect();
    ledger.record(&batch, 3 * DAY_MS);
    let page = ledger.page(None, None, 5000, true);
    assert_eq!(
        page.counts.len(),
        (MAX_PAGE_BYTES - DAY_ROW_OVERHEAD_BYTES) / (1000 + ROW_OVERHEAD_BYTES)
    );
    // Without the grouping a row fits twice, so the limit cuts first.
    assert_eq!(ledger.page(None, None, 5000, false).counts.len(), 5000);
}

#[test]
fn dirty_days_send_a_signature_summed_over_its_groupings() {
    let ledger = ledger_at(3, true);
    ledger.record(&[grouped("a", "ns-a", 1)], 3 * DAY_MS);
    ledger.ack_day(3, ledger.dirty_days(false)[0].rev);
    ledger.record(&[grouped("a", "ns-b", 1), finding("b", 1)], 3 * DAY_MS);
    let dirty = ledger.dirty_days(false);
    let rows: Vec<_> = dirty[0]
        .rows
        .iter()
        .map(|r| (r.signature.as_str(), &*r.grouping, r.detections))
        .collect();
    assert_eq!(rows, [("a", "", 2), ("b", "", 1)], "the Hub keeps the max");
}

#[test]
fn split_dirty_days_send_only_the_changed_grouping_rows() {
    let ledger = ledger_at(3, true);
    ledger.record(&[grouped("a", "ns-a", 1)], 3 * DAY_MS);
    ledger.ack_day(3, ledger.dirty_days(true)[0].rev);
    ledger.record(&[grouped("a", "ns-b", 1), finding("b", 1)], 3 * DAY_MS);
    let dirty = ledger.dirty_days(true);
    let rows: Vec<_> = dirty[0]
        .rows
        .iter()
        .map(|r| (r.signature.as_str(), &*r.grouping, r.detections))
        .collect();
    assert_eq!(rows, [("a", "ns-b", 1), ("b", "", 1)]);
}

#[test]
fn forgetting_the_acks_makes_every_day_dirty_again() {
    let ledger = ledger_at(3, true);
    ledger.record(&[grouped("a", "ns-a", 1), finding("b", 1)], 3 * DAY_MS);
    for day in ledger.dirty_days(true) {
        ledger.ack_day(day.day, day.rev);
    }
    assert!(ledger.dirty_days(false).is_empty());
    ledger.forget_acks();
    let dirty = ledger.dirty_days(false);
    assert_eq!(dirty.len(), 1);
    let rows: Vec<&str> = dirty[0].rows.iter().map(|r| r.signature.as_str()).collect();
    assert_eq!(
        rows,
        ["a", "b"],
        "the whole day, so an unsplit Hub gets full totals"
    );
}

#[test]
fn the_signatures_gauge_counts_rows() {
    let ledger = ledger_at(3, true);
    ledger.record(
        &[
            grouped("a", "ns-a", 1),
            grouped("a", "ns-b", 1),
            finding("a", 1),
        ],
        3 * DAY_MS,
    );
    let metrics = MetricsState::new();
    tick_once(&ledger, &metrics, 3 * DAY_MS + 1);
    assert_eq!(metrics.detection_ledger_signatures.get(), 3);
}

#[test]
fn passes_of_a_signature_held_in_a_grouping_ignore_the_watch_cap() {
    let ledger = DetectionLedger::new(&cfg(8, 1), true, 1.0, DayThresholds::default(), 3 * DAY_MS);
    ledger.record(&[grouped(SLOW, "ns-a", 0)], 3 * DAY_MS);
    ledger.record_below(&passes(&[(SLOW, 2), (CHATTY, 5)]), 3 * DAY_MS);
    ledger.record_below(&passes(&[(SLOW, 3)]), 3 * DAY_MS);
    let slow = row(&ledger, 3, SLOW).expect("summed row");
    assert_eq!(slow.below_threshold_passes, Some(5));
    assert_eq!(slow.detections, 1);
}

#[test]
fn an_untrackable_grouping_counts_on_the_ungrouped_row() {
    let ledger = ledger_at(3, true);
    let long = "g".repeat(MAX_TRACKED_SIGNATURE_BYTES + 1);
    let overflowed = ledger.record(&[grouped("a", &long, 1), finding("a", 1)], 3 * DAY_MS);
    assert_eq!(overflowed, 0);
    assert_eq!(split_rows(&ledger), owned(&[("a", "", 2)]));
}

#[test]
fn the_row_estimate_covers_the_grouping_key() {
    assert!(ROW_OVERHEAD_BYTES >= 128 + "\"grouping\":\"\",".len());
}

#[test]
fn day_or_oldest_copies_at_most_the_rows_asked_unsplit() {
    let ledger = ledger_at(3, true);
    ledger.record(
        &[
            grouped("a", "ns-a", 1),
            grouped("a", "ns-b", 1),
            finding("b", 1),
            finding("c", 1),
        ],
        3 * DAY_MS,
    );
    let snapshot = ledger.day_or_oldest(3, 2).expect("day");
    let rows: Vec<_> = snapshot
        .rows
        .iter()
        .map(|r| (r.signature.as_str(), r.detections))
        .collect();
    assert_eq!(rows, [("a", 2), ("b", 1)]);
}
