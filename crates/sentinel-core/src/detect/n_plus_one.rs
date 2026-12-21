//! N+1 detection for SQL queries and HTTP calls.
//!
//! Detects patterns where the same normalized template is called N times
//! with different parameters within a single trace, with no pause between
//! two consecutive calls longer than a configurable window.

use std::collections::{HashMap, HashSet};

use crate::correlate::Trace;
use crate::event::EventType;
use crate::normalize::{NormalizedEvent, sql};

use super::sanitizer_aware::{self, SanitizerAwareMode, SanitizerVerdict};
use super::{ClassificationMethod, Finding, FindingType, Severity};

/// Occurrence count at which an N+1 finding escalates from
/// `Severity::Warning` to `Severity::Critical`.
///
/// This is the canonical source of truth for the critical threshold.
/// `crate::report::interpret::IIS_CRITICAL` is mechanically anchored on
/// this constant via a drift-guard test, so that raising or lowering it
/// here automatically updates the CLI interpretation band.
pub(crate) const CRITICAL_OCCURRENCE_THRESHOLD: usize = 10;

/// Fixed N+1 threshold for the avoidable energy/carbon archived for periodic
/// disclosure. Not operator-configurable: sourcing it from config would let
/// a loose operational threshold shrink the disclosed waste. Value `2` is the
/// most sensitive defensible threshold, so the figure is an upper bound that
/// the operator's N+1 threshold cannot lower.
pub const DISCLOSURE_N_PLUS_ONE_THRESHOLD: u32 = 2;

type NPlusOneKey<'a> = (&'a EventType, &'a str, Option<(&'a str, &'a str)>);

/// Groups that classified as N+1 but were dropped because two consecutive
/// occurrences sat more than the window apart, per event type.
#[non_exhaustive]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct WindowDrops {
    pub sql: u64,
    pub http_out: u64,
    pub messaging: u64,
}

impl WindowDrops {
    /// `(event type, count)` pairs in a fixed order. The names are the
    /// serialized `EventType` values, a bounded set fit for a metric label.
    #[must_use]
    pub const fn by_type(&self) -> [(&'static str, u64); 3] {
        [
            ("sql", self.sql),
            ("http_out", self.http_out),
            ("messaging", self.messaging),
        ]
    }

    pub(super) const fn add(&mut self, other: Self) {
        self.sql += other.sql;
        self.http_out += other.http_out;
        self.messaging += other.messaging;
    }

    fn record(&mut self, event_type: &EventType) {
        let count = match event_type {
            EventType::Sql => &mut self.sql,
            EventType::HttpOut => &mut self.http_out,
            EventType::Messaging => &mut self.messaging,
        };
        *count += 1;
    }
}

/// Detect N+1 patterns in a single trace.
///
/// Groups spans by (`event_type`, template, effective grouping) and emits a finding when the
/// number of occurrences reaches `threshold` and no pause between two
/// consecutive occurrences exceeds `window_limit` ms.
/// The classification of each group is decided in one of two ways:
///
/// - **Direct** (`distinct_params >= threshold`): the standard rule. The
///   resulting finding has `classification_method = None`.
/// - **Sanitizer heuristic** (gated on `mode`, timing spread measured
///   against `min_cv`): the group has fewer distinct param sets than the
///   threshold. On SQL every span must look like the `OTel` sanitizer
///   collapsed its literals to `?`, on HTTP the heuristic runs on timing
///   and trace shape alone. See [`sanitizer_aware`] for the verdict
///   logic. The resulting finding has
///   `classification_method = Some(SanitizerHeuristic)`.
///
/// The two paths are mutually exclusive by construction
/// ([`sanitizer_aware::looks_sanitized`] requires `params.is_empty()` on
/// every span, so a group reaching the direct rule's distinct-params
/// threshold cannot also be sanitized), so a single loop suffices.
#[must_use]
pub fn detect_n_plus_one(
    trace: &Trace,
    threshold: u32,
    window_limit: u64,
    mode: SanitizerAwareMode,
    min_cv: f64,
) -> Vec<Finding> {
    let mut drops = WindowDrops::default();
    detect_n_plus_one_counted(trace, threshold, window_limit, mode, min_cv, &mut drops)
}

/// [`detect_n_plus_one`], adding to `drops` every classified group the
/// gap rule rejects.
pub(crate) fn detect_n_plus_one_counted(
    trace: &Trace,
    threshold: u32,
    window_limit: u64,
    mode: SanitizerAwareMode,
    min_cv: f64,
    drops: &mut WindowDrops,
) -> Vec<Finding> {
    let threshold = threshold as usize;

    let mut groups: HashMap<NPlusOneKey<'_>, Vec<usize>> =
        HashMap::with_capacity(trace.spans.len().min(64));
    for (i, span) in trace.spans.iter().enumerate() {
        // One per connection checkout, not one per row. No batching applies.
        if span.event.event_type == EventType::Sql && sql::is_session_command(&span.template) {
            continue;
        }
        groups
            .entry((
                &span.event.event_type,
                &span.template,
                span.event.grouping_identity(),
            ))
            .or_default()
            .push(i);
    }

    let mut findings = Vec::new();
    for ((event_type, template, _grouping), indices) in &groups {
        let Some((distinct_params, classification_method)) =
            classify_group(trace, event_type, indices, threshold, mode, min_cv)
        else {
            continue;
        };
        if !gaps_within_window(&trace.spans, indices, window_limit) {
            drops.record(event_type);
            continue;
        }
        findings.push(build_finding(
            trace,
            event_type,
            template,
            indices,
            distinct_params,
            classification_method,
        ));
    }
    findings
}

/// Whether no pause between two consecutive occurrences exceeds
/// `window_limit` ms. A pause runs from the latest end seen so far to the
/// next start, so an overlap counts as zero. Spans whose timestamp does
/// not parse are skipped, and with fewer than two left the group is kept.
fn gaps_within_window(spans: &[NormalizedEvent], indices: &[usize], window_limit: u64) -> bool {
    let mut bounds: Vec<(u64, u64)> = indices
        .iter()
        .filter_map(|&i| span_bounds_us(&spans[i]))
        .collect();
    bounds.sort_unstable_by_key(|&(start, _)| start);
    let limit_us = window_limit.saturating_mul(1000);
    let mut bounds = bounds.into_iter();
    let Some((_, mut latest_end)) = bounds.next() else {
        return true;
    };
    bounds.all(|(start, end)| {
        let within = start.saturating_sub(latest_end) <= limit_us;
        latest_end = latest_end.max(end);
        within
    })
}

/// `(start, end)` of a span in microseconds, `None` when its timestamp
/// does not parse.
fn span_bounds_us(span: &NormalizedEvent) -> Option<(u64, u64)> {
    let start_us = parse_timestamp_ms(&span.event.timestamp)?.saturating_mul(1000);
    Some((start_us, start_us.saturating_add(span.event.duration_us)))
}

/// Decide whether an `(event_type, template, effective grouping)` group qualifies as N+1 and
/// under which classification method.
///
/// Returns `Some((distinct_params, classification_method))` to emit a
/// finding, `None` to skip the group. Four emit paths:
/// - direct rule (`distinct_params >= threshold`): returns
///   `(distinct_params, None)`.
/// - messaging (span count alone): returns `(1, None)`, one empty param set.
/// - SQL sanitizer heuristic (gated on `mode` + `looks_sanitized`):
///   returns `(1, Some(ClassificationMethod::SanitizerHeuristic))`.
/// - HTTP heuristic (gated on `mode` + timing variance): returns
///   `(distinct_params, Some(ClassificationMethod::SanitizerHeuristic))`.
fn classify_group(
    trace: &Trace,
    event_type: &EventType,
    indices: &[usize],
    threshold: usize,
    mode: SanitizerAwareMode,
    min_cv: f64,
) -> Option<(usize, Option<ClassificationMethod>)> {
    if indices.len() < threshold {
        return None;
    }
    // Messaging carries no params, so the rules below can never fire. N
    // publishes to one destination are themselves the N+1, over a single
    // (empty) param set.
    if matches!(event_type, EventType::Messaging) {
        return Some((1, None));
    }
    let distinct_params: HashSet<&[String]> = indices
        .iter()
        .map(|&i| trace.spans[i].params.as_slice())
        .collect();
    if distinct_params.len() >= threshold {
        return Some((distinct_params.len(), None));
    }
    if mode == SanitizerAwareMode::Never {
        return None;
    }
    let high_occurrence = indices.len() >= threshold.saturating_mul(3);
    match event_type {
        EventType::Sql => {
            if !sanitizer_aware::looks_sanitized_indexed(&trace.spans, indices) {
                return None;
            }
            if mode == SanitizerAwareMode::Always {
                return Some((1, Some(ClassificationMethod::SanitizerHeuristic)));
            }
            let verdict = sanitizer_aware::classify_sanitized_sql_group_indexed(
                &trace.spans,
                indices,
                mode,
                || sequential_siblings_indexed(&trace.spans, indices),
                high_occurrence,
                min_cv,
            );
            matches!(verdict, SanitizerVerdict::LikelyNPlusOne)
                .then_some((1, Some(ClassificationMethod::SanitizerHeuristic)))
        }
        EventType::HttpOut => {
            if mode == SanitizerAwareMode::Always {
                return Some((
                    distinct_params.len(),
                    Some(ClassificationMethod::SanitizerHeuristic),
                ));
            }
            let verdict = sanitizer_aware::classify_http_group_indexed(
                &trace.spans,
                indices,
                mode,
                || sequential_siblings_indexed(&trace.spans, indices),
                high_occurrence,
                min_cv,
            );
            matches!(verdict, SanitizerVerdict::LikelyNPlusOne).then_some((
                distinct_params.len(),
                Some(ClassificationMethod::SanitizerHeuristic),
            ))
        }
        // Returned above, before the params are even collected.
        EventType::Messaging => None,
    }
}

/// Returns `true` when the indexed group has at least 3 spans, all
/// sharing one non-empty `parent_span_id`, and forming a sequential
/// chain after sort: every consecutive pair satisfies
/// `prev.end_us <= next.start_us`. Strict's bare-driver branch uses
/// this to substitute for the ORM scope marker on stacks like Vert.x
/// reactive PG, pgx, asyncpg and Prisma `queryRaw`.
///
/// Bounds are computed in microseconds (start in ms × 1000 + duration
/// in µs) so two spans sharing the same millisecond timestamp but with
/// sub-millisecond durations are correctly identified as overlapping.
/// A pure-ms check would silently truncate `duration_us / 1000 = 0` and
/// let true concurrent spans pass the sequentiality gate.
#[must_use]
fn sequential_siblings_indexed(spans: &[NormalizedEvent], indices: &[usize]) -> bool {
    if indices.len() < 3 {
        return false;
    }
    let Some(first_parent) = spans[indices[0]]
        .event
        .parent_span_id
        .as_deref()
        .filter(|p| !p.is_empty())
    else {
        return false;
    };
    if indices[1..]
        .iter()
        .any(|&i| spans[i].event.parent_span_id.as_deref() != Some(first_parent))
    {
        return false;
    }
    // Skip spans with unparseable timestamps instead of rejecting the
    // whole group: a single corrupted span (adversarial input or rare
    // ingest glitch) should not silently disable detection for the
    // 99 valid siblings around it. Re-test `bounds.len() >= 3` below
    // so the sequentiality verdict still has a stable variance sample.
    let mut bounds: Vec<(u64, u64)> = indices
        .iter()
        .filter_map(|&i| span_bounds_us(&spans[i]))
        .collect();
    if bounds.len() < 3 {
        return false;
    }
    bounds.sort_unstable_by_key(|(s, _)| *s);
    // `<=` (not `<`) so a zero-gap handoff (`prev.end_us == next.start_us`,
    // same microsecond) counts as sequential. Aligned with the boundary
    // chosen by `serialized.rs::compute_predecessors`, which uses the
    // same `end <= start` rule for its sweep-line.
    bounds.array_windows::<2>().all(|[a, b]| a.1 <= b.0)
}

/// Build a finding for a group that passed the classification and the gap
/// rule. Its `window_ms` is the whole extent, first start to last start.
fn build_finding(
    trace: &Trace,
    event_type: &EventType,
    template: &str,
    indices: &[usize],
    distinct_params: usize,
    classification_method: Option<ClassificationMethod>,
) -> Finding {
    let (window_ms, min_ts, max_ts) = compute_window_and_bounds_iter(
        indices
            .iter()
            .map(|&i| trace.spans[i].event.timestamp.as_str()),
    );

    let first = super::naming_span(trace, indices);
    let severity = if indices.len() >= CRITICAL_OCCURRENCE_THRESHOLD {
        Severity::Critical
    } else {
        Severity::Warning
    };
    let suggestion = match event_type {
        EventType::Sql => format!(
            "Use `WHERE ... IN (?)` to batch {} queries into one",
            indices.len()
        ),
        EventType::HttpOut => format!(
            "Use a batch endpoint with `?ids=...` to batch {} calls into one",
            indices.len()
        ),
        EventType::Messaging => format!(
            "Send {} messages as one batch instead of one publish per item",
            indices.len()
        ),
    };

    super::build_per_trace_finding(super::PerTraceFindingArgs {
        finding_type: FindingType::from_event_type_n_plus_one(event_type),
        severity,
        trace_id: &trace.trace_id,
        first_span: first,
        template,
        occurrences: indices.len(),
        occurrences_by_service: super::occurrences_by_service(trace, indices),
        window_ms,
        distinct_params,
        suggestion,
        first_timestamp: min_ts,
        last_timestamp: max_ts,
        code_location: first.event.code_location(),
        instrumentation_scopes: first.event.scope_names(),
        classification_method,
        span_durations_us: Some(
            indices
                .iter()
                .map(|&i| trace.spans[i].event.duration_us)
                .collect(),
        ),
    })
}

/// Slice-based variant for computing window from a slice of timestamps.
#[cfg(test)]
pub(crate) fn compute_window_and_bounds<'a>(timestamps: &[&'a str]) -> (u64, &'a str, &'a str) {
    compute_window_and_bounds_iter(timestamps.iter().copied())
}

/// Compute the time window in milliseconds and the (min, max) timestamps in a single pass.
///
/// Returns `(window_ms, min_timestamp, max_timestamp)`.
/// ISO 8601 timestamps sort correctly lexicographically.
/// Uses an iterator to avoid intermediate Vec allocation.
pub(crate) fn compute_window_and_bounds_iter<'a>(
    mut iter: impl Iterator<Item = &'a str>,
) -> (u64, &'a str, &'a str) {
    let Some(first) = iter.next() else {
        return (0, "", "");
    };
    let mut min_ts = first;
    let mut max_ts = first;
    let mut has_second = false;
    for ts in iter {
        has_second = true;
        if ts < min_ts {
            min_ts = ts;
        }
        if ts > max_ts {
            max_ts = ts;
        }
    }
    if !has_second {
        return (0, min_ts, max_ts);
    }
    let window_ms = match (parse_timestamp_ms(min_ts), parse_timestamp_ms(max_ts)) {
        (Some(a), Some(b)) => b.saturating_sub(a),
        _ => 0,
    };
    (window_ms, min_ts, max_ts)
}

/// Compute the time window in milliseconds between the earliest and latest timestamps.
/// Expects ISO 8601 format: `YYYY-MM-DDTHH:MM:SS.mmmZ`
#[cfg(test)]
pub(crate) fn compute_window_ms(timestamps: &[&str]) -> u64 {
    compute_window_and_bounds(timestamps).0
}

/// Parse an ISO 8601 UTC timestamp to milliseconds since Unix epoch.
///
/// Thin adapter over the canonical [`crate::time::parse_iso8601_utc_to_ms`]
/// so the detect pipeline keeps its `Option<u64>` shape while the
/// civil-date arithmetic stays in `time.rs` (single source of truth).
pub(crate) fn parse_timestamp_ms(ts: &str) -> Option<u64> {
    crate::time::parse_iso8601_utc_to_ms(ts).ok()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::detect::sanitizer_aware::DEFAULT_MIN_CV;
    use crate::event::SpanEvent;
    use crate::test_helpers::{
        make_http_event, make_http_event_with_duration, make_sql_event, make_trace,
    };

    #[test]
    fn detects_n_plus_one_sql() {
        let events = crate::test_helpers::make_n_plus_one_events();

        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].finding_type, FindingType::NPlusOneSql);
        assert_eq!(findings[0].severity, Severity::Warning);
        assert_eq!(findings[0].pattern.occurrences, 6);
        assert_eq!(findings[0].pattern.distinct_params, 6);
        assert!(findings[0].suggestion.contains("batch"));
        assert!(findings[0].pattern.occurrences_by_service.is_empty());
    }

    /// The group key carries no service, so two services issuing the
    /// same template in one trace form one finding. The finding names
    /// the first span's service and records how many spans each issued.
    #[test]
    fn n_plus_one_across_services_splits_occurrences() {
        let mut events = crate::test_helpers::make_n_plus_one_events();
        for (i, event) in events.iter_mut().enumerate() {
            event.service = Arc::from(if i < 3 { "order-svc" } else { "inventory-svc" });
        }
        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);

        assert_eq!(findings.len(), 1);
        let finding = &findings[0];
        assert_eq!(finding.service, "order-svc");
        assert_eq!(finding.pattern.occurrences, 6);
        assert_eq!(
            finding.pattern.occurrences_by_service,
            std::collections::BTreeMap::from([
                ("inventory-svc".to_string(), 3),
                ("order-svc".to_string(), 3),
            ])
        );
        let credit: Vec<_> = finding.avoidable_by_service().collect();
        assert_eq!(credit, [("order-svc", 2), ("inventory-svc", 3)]);
    }

    /// Listeners on several destinations can share a trace: the most
    /// frequent endpoint of the owning service names the finding, the
    /// smallest on a tie.
    #[test]
    fn n_plus_one_across_endpoints_takes_no_name_from_span_order() {
        for (endpoints, other_service, expected) in [
            (["a", "b", "b", "c", "b", "a"], 0, "b"),
            (["c", "b", "a", "b", "a", "c"], 0, "a"),
            (["z", "z", "a", "a", "a", "a"], 4, "z"),
            // A resolved route wins over an unresolved majority.
            (
                ["unknown", "unknown", "/o", "unknown", "/o", "unknown"],
                0,
                "/o",
            ),
            (["unknown"; 6], 0, "unknown"),
        ] {
            let mut events = crate::test_helpers::make_n_plus_one_events();
            for (i, (event, endpoint)) in events.iter_mut().zip(endpoints).enumerate() {
                event.source.endpoint = endpoint.to_string();
                if i >= 6 - other_service {
                    event.service = Arc::from("inventory-svc");
                }
            }
            let trace = make_trace(events);
            let findings =
                detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
            assert_eq!(findings[0].source_endpoint, expected, "{endpoints:?}");
        }
    }

    #[test]
    fn session_commands_never_form_an_n_plus_one() {
        let mut events: Vec<SpanEvent> = (1..=10)
            .map(|i| {
                make_sql_event(
                    "trace-1",
                    &format!("span-{i}"),
                    "SELECT set_config(?, ?, false)",
                    &format!("2025-07-10T14:32:01.{:03}Z", i * 10),
                )
            })
            .collect();
        // Positive control: the order_item N+1 next to the checkouts must
        // still be reported, so the skip cannot pass by silencing everything.
        events.extend((1..=5).map(|i| {
            make_sql_event(
                "trace-1",
                &format!("order-{i}"),
                &format!("SELECT * FROM order_item WHERE order_id = {i}"),
                &format!("2025-07-10T14:32:01.{:03}Z", 200 + i * 10),
            )
        }));
        let trace = make_trace(events);

        // `Always` forces the sanitizer path, the one that fires in production
        // on a pooled driver: identical template, no params.
        let findings =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Always, DEFAULT_MIN_CV);

        assert_eq!(findings.len(), 1, "{findings:#?}");
        assert!(
            findings[0].pattern.template.contains("order_item"),
            "ten connection checkouts are not an N+1: {findings:?}"
        );
    }

    #[test]
    fn finding_carries_every_grouping_attribute_of_the_representative_span() {
        let mut events = crate::test_helpers::make_n_plus_one_events();
        for event in &mut events {
            event.grouping = vec![
                crate::event::GroupingAttribute {
                    key: Arc::from("tenant.id"),
                    value: Arc::from("acme"),
                },
                crate::event::GroupingAttribute {
                    key: Arc::from("k8s.namespace.name"),
                    value: Arc::from("shared-cluster"),
                },
            ];
        }
        let trace = make_trace(events);

        let findings = detect_n_plus_one(
            &trace,
            5,
            500,
            SanitizerAwareMode::default(),
            DEFAULT_MIN_CV,
        );

        assert_eq!(findings[0].grouping_value(), Some("acme"));
        assert_eq!(
            findings[0].grouping.len(),
            2,
            "the namespace is kept even though the tenant decided the identity"
        );
    }

    #[test]
    fn equal_grouping_values_from_different_keys_do_not_form_one_n_plus_one() {
        let mut events = crate::test_helpers::make_sql_series_events(6);
        crate::test_helpers::split_grouping_keys_same_value(&mut events);
        let trace = make_trace(events);

        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);

        assert!(
            findings.is_empty(),
            "each grouping has only three occurrences: {findings:#?}"
        );
    }

    #[test]
    fn detects_n_plus_one_http() {
        let events: Vec<SpanEvent> = (101..=106)
            .map(|i| {
                make_http_event(
                    "trace-1",
                    &format!("span-{i}"),
                    &format!("http://user-svc:5000/api/users/{i}"),
                    &format!("2025-07-10T14:32:01.{:03}Z", (i - 100) * 50),
                )
            })
            .collect();

        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].finding_type, FindingType::NPlusOneHttp);
        assert_eq!(findings[0].pattern.occurrences, 6);
        assert!(findings[0].suggestion.contains("batch endpoint"));
    }

    #[test]
    fn below_threshold_no_finding() {
        let events = crate::test_helpers::make_sql_series_events(4);

        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
        assert_eq!(findings, []);
    }

    #[test]
    fn mixed_templates_no_finding() {
        let events = vec![
            make_sql_event(
                "trace-1",
                "span-1",
                "SELECT * FROM users WHERE id = 1",
                "2025-07-10T14:32:01.000Z",
            ),
            make_sql_event(
                "trace-1",
                "span-2",
                "SELECT * FROM orders WHERE id = 2",
                "2025-07-10T14:32:01.050Z",
            ),
            make_sql_event(
                "trace-1",
                "span-3",
                "INSERT INTO logs (msg) VALUES ('hello')",
                "2025-07-10T14:32:01.100Z",
            ),
        ];

        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
        assert_eq!(findings, []);
    }

    #[test]
    fn critical_severity_for_10_or_more() {
        let events = crate::test_helpers::make_sql_series_events_with_stride(12, 10);

        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::Critical);
        assert_eq!(findings[0].pattern.occurrences, 12);
    }

    #[test]
    fn same_params_not_n_plus_one() {
        // 6 events with same template AND same params are not N+1 (that's redundant)
        let events: Vec<SpanEvent> = (1..=6)
            .map(|i| {
                make_sql_event(
                    "trace-1",
                    &format!("span-{i}"),
                    "SELECT * FROM order_item WHERE order_id = 42",
                    &format!("2025-07-10T14:32:01.{:03}Z", i * 50),
                )
            })
            .collect();

        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
        // Only 1 distinct param set, below threshold of 5
        assert_eq!(findings, []);
    }

    #[test]
    fn window_exceeded_no_finding() {
        // 6 events spread over 10 seconds: exceeds 500ms window limit
        let events: Vec<SpanEvent> = (1..=6)
            .map(|i| {
                make_sql_event(
                    "trace-1",
                    &format!("span-{i}"),
                    &format!("SELECT * FROM order_item WHERE order_id = {i}"),
                    &format!("2025-07-10T14:32:{:02}.000Z", i * 2),
                )
            })
            .collect();

        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
        assert_eq!(findings, []);
    }

    #[test]
    fn compute_window_ms_basic() {
        let timestamps = vec![
            "2025-07-10T14:32:01.000Z",
            "2025-07-10T14:32:01.250Z",
            "2025-07-10T14:32:01.100Z",
        ];
        assert_eq!(compute_window_ms(&timestamps), 250);
    }

    /// Helper: `days_from_civil(2025, 7, 10) * 86_400_000`
    const JUL10_2025_MS: u64 = 20_279 * 86_400_000;

    #[test]
    fn parse_timestamp_ms_basic() {
        assert_eq!(
            parse_timestamp_ms("2025-07-10T14:32:01.123Z"),
            Some(JUL10_2025_MS + 14 * 3_600_000 + 32 * 60_000 + 1_000 + 123)
        );
    }

    #[test]
    fn parse_timestamp_ms_single_frac_digit() {
        // "01.1Z" should be 100ms
        assert_eq!(
            parse_timestamp_ms("2025-07-10T00:00:01.1Z"),
            Some(JUL10_2025_MS + 1_100)
        );
    }

    #[test]
    fn parse_timestamp_ms_two_frac_digits() {
        // "01.12Z" should be 120ms
        assert_eq!(
            parse_timestamp_ms("2025-07-10T00:00:01.12Z"),
            Some(JUL10_2025_MS + 1_120)
        );
    }

    #[test]
    fn window_at_exact_limit_still_detected() {
        // 5 events spanning exactly 500ms: the reported window is the
        // extent from the first start to the last one.
        let events: Vec<SpanEvent> = (0..5)
            .map(|i| {
                make_sql_event(
                    "trace-1",
                    &format!("span-{i}"),
                    &format!("SELECT * FROM order_item WHERE order_id = {}", i + 1),
                    &format!("2025-07-10T14:32:01.{:03}Z", i * 125),
                )
            })
            .collect();

        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].pattern.window_ms, 500);
    }

    #[test]
    fn window_zero_limit_filters_all() {
        let events = crate::test_helpers::make_sql_series_events(5);

        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 0, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
        assert_eq!(findings, []);
    }

    #[test]
    fn severity_boundary_9_is_warning() {
        let events = crate::test_helpers::make_sql_series_events_with_stride(9, 10);

        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::Warning);
        assert_eq!(findings[0].pattern.occurrences, 9);
    }

    #[test]
    fn severity_boundary_10_is_critical() {
        let events: Vec<SpanEvent> = (1..=10)
            .map(|i| {
                make_sql_event(
                    "trace-1",
                    &format!("span-{i}"),
                    &format!("SELECT * FROM order_item WHERE order_id = {i}"),
                    &format!("2025-07-10T14:32:01.{:03}Z", i * 10),
                )
            })
            .collect();

        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::Critical);
        assert_eq!(findings[0].pattern.occurrences, 10);
    }

    #[test]
    fn compute_window_ms_single_timestamp() {
        let timestamps = vec!["2025-07-10T14:32:01.000Z"];
        assert_eq!(compute_window_ms(&timestamps), 0);
    }

    #[test]
    fn compute_window_ms_empty() {
        let timestamps: Vec<&str> = vec![];
        assert_eq!(compute_window_ms(&timestamps), 0);
    }

    #[test]
    fn parse_timestamp_ms_no_fractional() {
        // No fractional part gives millis = 0
        assert_eq!(
            parse_timestamp_ms("2025-07-10T14:32:01Z"),
            Some(JUL10_2025_MS + 14 * 3_600_000 + 32 * 60_000 + 1_000)
        );
    }

    #[test]
    fn compute_window_ms_across_midnight() {
        let timestamps = vec!["2025-07-10T23:59:59.900Z", "2025-07-11T00:00:00.100Z"];
        assert_eq!(compute_window_ms(&timestamps), 200);
    }

    #[test]
    fn parse_timestamp_ms_invalid_returns_none() {
        assert_eq!(parse_timestamp_ms("not-a-timestamp"), None);
    }

    #[test]
    fn parse_timestamp_ms_missing_parts() {
        // Only 2 colon-separated parts (HH:MM, no seconds) give None
        assert_eq!(parse_timestamp_ms("2025-07-10T14:32Z"), None);
    }

    #[test]
    fn n_plus_one_finding_has_first_last_timestamps() {
        let events = crate::test_helpers::make_n_plus_one_events();

        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].first_timestamp, "2025-07-10T14:32:01.050Z");
        assert_eq!(findings[0].last_timestamp, "2025-07-10T14:32:01.300Z");
    }

    // --- Gap rule ---

    /// One SQL template with distinct ids, a span per `(start_ms, duration_us)`.
    fn sql_at(spans: &[(usize, u64)]) -> Vec<SpanEvent> {
        spans
            .iter()
            .enumerate()
            .map(|(i, &(start_ms, duration_us))| {
                crate::test_helpers::make_sql_event_with_duration(
                    "trace-1",
                    &format!("span-{i}"),
                    &format!("SELECT * FROM order_item WHERE order_id = {}", i + 1),
                    &crate::test_helpers::ts_at(start_ms),
                    duration_us,
                )
            })
            .collect()
    }

    /// `count` back-to-back spans of `duration_ms` each.
    fn back_to_back(count: usize, duration_ms: usize) -> Vec<(usize, u64)> {
        (0..count)
            .map(|i| (i * duration_ms, duration_ms as u64 * 1000))
            .collect()
    }

    fn detect_counting_drops(events: Vec<SpanEvent>) -> (Vec<Finding>, WindowDrops) {
        let mut drops = WindowDrops::default();
        let findings = detect_n_plus_one_counted(
            &make_trace(events),
            5,
            500,
            SanitizerAwareMode::Auto,
            DEFAULT_MIN_CV,
            &mut drops,
        );
        (findings, drops)
    }

    /// The slower each iteration, the longer the loop: 16 back-to-back
    /// 50 ms calls start over 750 ms, past the window, yet never pause.
    #[test]
    fn slow_http_loop_longer_than_the_window_is_reported() {
        let events: Vec<SpanEvent> = back_to_back(16, 50)
            .into_iter()
            .enumerate()
            .map(|(i, (start_ms, duration_us))| {
                make_http_event_with_duration(
                    "trace-1",
                    &format!("span-{i}"),
                    &format!("http://user-svc:5000/api/users/{}", i + 1),
                    &crate::test_helpers::ts_at(start_ms),
                    duration_us,
                )
            })
            .collect();

        let (findings, drops) = detect_counting_drops(events);

        assert_eq!(findings.len(), 1, "{findings:#?}");
        assert_eq!(findings[0].finding_type, FindingType::NPlusOneHttp);
        assert_eq!(findings[0].pattern.occurrences, 16);
        assert_eq!(findings[0].pattern.window_ms, 750);
        assert_eq!(drops, WindowDrops::default());
    }

    #[test]
    fn slow_sql_loop_longer_than_the_window_is_reported() {
        let (findings, _) = detect_counting_drops(sql_at(&back_to_back(10, 60)));

        assert_eq!(findings.len(), 1, "{findings:#?}");
        assert_eq!(findings[0].finding_type, FindingType::NPlusOneSql);
        assert_eq!(findings[0].pattern.occurrences, 10);
        assert_eq!(findings[0].pattern.window_ms, 540);
    }

    /// Five quick occurrences, then a sixth after a 550 ms pause, for each
    /// event type: every group is dropped and counted under its own type.
    #[test]
    fn a_pause_longer_than_the_window_drops_and_counts_the_group() {
        let starts = [0, 10, 20, 30, 40, 600];
        let mut events = sql_at(&starts.map(|start_ms| (start_ms, 10_000)));
        events.extend(starts.iter().enumerate().map(|(i, &start_ms)| {
            make_http_event_with_duration(
                "trace-1",
                &format!("http-{i}"),
                &format!("http://user-svc:5000/api/users/{}", i + 1),
                &crate::test_helpers::ts_at(start_ms),
                10_000,
            )
        }));
        events.extend(starts.iter().enumerate().map(|(i, &start_ms)| {
            let mut event = crate::test_helpers::make_sql_event_with_duration(
                "trace-1",
                &format!("publish-{i}"),
                "orders",
                &crate::test_helpers::ts_at(start_ms),
                10_000,
            );
            event.event_type = EventType::Messaging;
            event.operation = "publish".to_string();
            event
        }));

        let (findings, drops) = detect_counting_drops(events);

        assert_eq!(findings, []);
        assert_eq!(
            drops,
            WindowDrops {
                sql: 1,
                http_out: 1,
                messaging: 1
            }
        );
    }

    /// A pause runs from the latest end seen so far: the long first span
    /// covers the short ones and the late one, so nothing pauses.
    #[test]
    fn overlapping_occurrences_are_kept() {
        let spans = [
            (0, 2_000_000),
            (100, 1_000),
            (200, 1_000),
            (300, 1_000),
            (1_500, 1_000),
        ];

        let (findings, drops) = detect_counting_drops(sql_at(&spans));

        assert_eq!(findings.len(), 1, "{findings:#?}");
        assert_eq!(findings[0].pattern.window_ms, 1_500);
        assert_eq!(drops, WindowDrops::default());
    }

    #[test]
    fn a_pause_of_exactly_the_window_is_kept_and_one_microsecond_more_is_not() {
        // The first span ends at `first_us`, the second starts at 501 ms.
        let group = |first_us| {
            sql_at(&[
                (0, first_us),
                (501, 800),
                (502, 800),
                (503, 800),
                (504, 800),
            ])
        };

        let (kept, _) = detect_counting_drops(group(1_000));
        let (dropped, drops) = detect_counting_drops(group(999));

        assert_eq!(kept.len(), 1, "a 500 ms pause is within the window");
        assert_eq!(dropped, []);
        assert_eq!(drops.sql, 1);
    }

    #[test]
    fn unparseable_timestamps_leave_no_pause_to_measure() {
        let mut none_parse = sql_at(&back_to_back(5, 10));
        for event in &mut none_parse {
            event.timestamp = "not-a-timestamp".to_string();
        }
        // A bad span between two good ones is skipped, not read as a start
        // at the epoch, which would open a pause of decades.
        let mut one_bad = sql_at(&back_to_back(5, 100));
        one_bad[2].timestamp = "not-a-timestamp".to_string();

        assert_eq!(detect_counting_drops(none_parse).0.len(), 1);
        assert_eq!(detect_counting_drops(one_bad).0.len(), 1);
    }

    // --- Sanitizer-aware reclassification ---

    #[test]
    fn reclassifies_n_plus_one_when_sanitizer_on_with_orm_scope() {
        let events = crate::test_helpers::make_sanitized_n_plus_one_events(
            10,
            Some("io.opentelemetry.spring-data-jpa-3.0"),
            None,
        );
        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].finding_type, FindingType::NPlusOneSql);
        assert_eq!(
            findings[0].classification_method,
            Some(ClassificationMethod::SanitizerHeuristic)
        );
        assert_eq!(findings[0].pattern.occurrences, 10);
        // distinct_params reflects the on-wire reality: the sanitizer
        // erased every literal, so there is one distinct (empty) params
        // slice in the group.
        assert_eq!(findings[0].pattern.distinct_params, 1);
    }

    #[test]
    fn reclassifies_n_plus_one_when_sanitizer_on_with_high_variance_timing() {
        let durations = [100u64, 50, 200, 60, 250, 80, 300, 70, 150, 400];
        let events =
            crate::test_helpers::make_sanitized_n_plus_one_events(10, None, Some(&durations));
        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].finding_type, FindingType::NPlusOneSql);
        assert_eq!(
            findings[0].classification_method,
            Some(ClassificationMethod::SanitizerHeuristic)
        );
        // distinct_params reflects the on-wire reality on a sanitized
        // group: every span has the same empty params slice.
        assert_eq!(findings[0].pattern.distinct_params, 1);
    }

    #[test]
    fn does_not_reclassify_when_sanitizer_on_but_low_variance() {
        let durations = [100u64, 102, 98, 101, 99, 100, 101, 99, 100, 102];
        let events =
            crate::test_helpers::make_sanitized_n_plus_one_events(10, None, Some(&durations));
        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
        // Inconclusive verdict: heuristic stays silent, leaves the group
        // for the redundant detector.
        assert_eq!(findings, []);
    }

    #[test]
    fn reclassifies_hibernate_n_plus_one_under_the_spring_boot_scope() {
        // No ORM scope and steady latencies: only Hibernate's aliases name the ORM.
        let hibernate_loop = |target: &str| {
            let mut events = crate::test_helpers::make_sanitized_n_plus_one_events(
                6,
                Some("org.springframework.boot"),
                Some(&[400; 6]),
            );
            for event in &mut events {
                event.target = target.to_string();
            }
            make_trace(events)
        };
        let trace = hibernate_loop(
            "select b1_0.author_id,b1_0.id,b1_0.title from book b1_0 where b1_0.author_id=?",
        );
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].finding_type, FindingType::NPlusOneSql);
        assert_eq!(
            findings[0].classification_method,
            Some(ClassificationMethod::SanitizerHeuristic)
        );
        assert_eq!(findings[0].pattern.occurrences, 6);
        assert_eq!(
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Never, DEFAULT_MIN_CV),
            []
        );

        // The same loop written by hand stays with the redundant detector.
        let trace =
            hibernate_loop("select b.author_id,b.id,b.title from book b where b.author_id=?");
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
        assert_eq!(findings, []);
        let redundant = crate::detect::redundant::detect_redundant(&trace, &findings);
        assert_eq!(redundant.len(), 1);
        assert_eq!(redundant[0].finding_type, FindingType::RedundantSql);
    }

    #[test]
    fn mode_never_disables_reclassification_entirely() {
        let events = crate::test_helpers::make_sanitized_n_plus_one_events(
            10,
            Some("io.opentelemetry.spring-data-jpa-3.0"),
            None,
        );
        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Never, DEFAULT_MIN_CV);
        assert_eq!(findings, []);
    }

    #[test]
    fn mode_always_reclassifies_regardless_of_signals() {
        let durations = [100u64, 102, 98, 101, 99, 100, 101, 99, 100, 102];
        let events =
            crate::test_helpers::make_sanitized_n_plus_one_events(10, None, Some(&durations));
        let trace = make_trace(events);
        let n_plus_one =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Always, DEFAULT_MIN_CV);
        assert_eq!(n_plus_one.len(), 1);
        assert_eq!(n_plus_one[0].finding_type, FindingType::NPlusOneSql);
        assert_eq!(
            n_plus_one[0].classification_method,
            Some(ClassificationMethod::SanitizerHeuristic)
        );
        // The cross-detector skip must prevent the redundant detector
        // from emitting the same template twice.
        let redundant_findings = crate::detect::redundant::detect_redundant(&trace, &n_plus_one);
        assert!(
            redundant_findings.is_empty(),
            "redundant detector should skip a template already classified as n+1, got: {:?}",
            redundant_findings
                .iter()
                .map(|f| &f.finding_type)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn strict_mode_keeps_redundant_for_orm_scope_with_low_variance() {
        // Legacy polling loop preserved as redundant_sql: 7 identical
        // queries via Spring Data JPA, all served from the same cached
        // row. ORM scope present but timing tight, occurrence count
        // under the `3 * threshold` cache-warm bar so high_occurrence
        // does not fire. Strict must let the redundant detector pick
        // it up. Counts above 3*threshold (15 for the default
        // threshold of 5) flip to n_plus_one_sql. See
        // `strict_mode_reclassifies_orm_high_occurrence_cache_warm`.
        let durations = [100u64; 7];
        let events = crate::test_helpers::make_sanitized_n_plus_one_events(
            7,
            Some("io.opentelemetry.hibernate-6.0"),
            Some(&durations),
        );
        let trace = make_trace(events);
        let n_plus_one =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert!(
            n_plus_one.is_empty(),
            "Strict must not reclassify when timing variance is flat and \
             occurrence count is below the cache-warm bar: got {:?}",
            n_plus_one
                .iter()
                .map(|f| &f.finding_type)
                .collect::<Vec<_>>()
        );
        let redundant = crate::detect::redundant::detect_redundant(&trace, &n_plus_one);
        assert_eq!(redundant.len(), 1);
        assert_eq!(redundant[0].finding_type, FindingType::RedundantSql);
        assert_eq!(redundant[0].pattern.occurrences, 7);
        // The redundant detector must not stamp the heuristic marker on
        // its own findings, even when Strict declined to reclassify.
        assert_eq!(redundant[0].classification_method, None);
    }

    #[test]
    fn strict_mode_reclassifies_orm_high_occurrence_cache_warm() {
        // Lab dotnet-svc shape: 15 LINQ-by-PK queries on EF Core hitting
        // a warm Npgsql pool. ORM scope present, per-span timings cluster
        // tight (no variance), but the occurrence count clears the
        // `3 * threshold` cache-warm bar. Strict must reclassify rather
        // than miss a real n+1 just because the rows happen to be in
        // memory. Quarkus + Hibernate would land on the same path.
        let durations = [100u64; 15];
        let events = crate::test_helpers::make_sanitized_n_plus_one_events(
            15,
            Some("OpenTelemetry.Instrumentation.EntityFrameworkCore"),
            Some(&durations),
        );
        let trace = make_trace(events);
        let n_plus_one =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert_eq!(n_plus_one.len(), 1);
        assert_eq!(n_plus_one[0].finding_type, FindingType::NPlusOneSql);
        assert_eq!(
            n_plus_one[0].classification_method,
            Some(ClassificationMethod::SanitizerHeuristic)
        );
        assert_eq!(n_plus_one[0].pattern.occurrences, 15);
    }

    #[test]
    fn strict_mode_still_flags_n_plus_one_when_variance_high() {
        // Real ORM-induced N+1: 10 lookups against different rows, the
        // cache hit/miss spread the durations enough to clear CV > 0.5.
        // Strict emits because both signals (ORM scope + variance) fire.
        let durations = [100u64, 50, 200, 60, 250, 80, 300, 70, 150, 400];
        let events = crate::test_helpers::make_sanitized_n_plus_one_events(
            10,
            Some("io.opentelemetry.spring-data-jpa-3.0"),
            Some(&durations),
        );
        let trace = make_trace(events);
        let n_plus_one =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert_eq!(n_plus_one.len(), 1);
        assert_eq!(n_plus_one[0].finding_type, FindingType::NPlusOneSql);
        assert_eq!(
            n_plus_one[0].classification_method,
            Some(ClassificationMethod::SanitizerHeuristic)
        );
    }

    #[test]
    fn strict_mode_variance_threshold_keeps_redundant_on_noisy_runtime() {
        // Simulation-lab PHP shape: 10 identical Doctrine lookups for the
        // same customer, served from cache, on a PHP-FPM runtime whose
        // scheduling jitter spreads the durations to CV ~ 0.75. Under the
        // 0.5 default the ORM scope plus the variance reclassify the
        // group to N+1 and the redundant finding vanishes. Raising the
        // threshold keeps the redundant verdict.
        let durations = [400u64, 2600, 500, 3100, 450, 2900, 380, 3300, 420, 2700];
        let events = crate::test_helpers::make_sanitized_n_plus_one_events(
            10,
            Some("io.opentelemetry.contrib.php.doctrine"),
            Some(&durations),
        );
        let trace = make_trace(events);

        let default_cv = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, 0.5);
        assert_eq!(default_cv.len(), 1);
        assert_eq!(default_cv[0].finding_type, FindingType::NPlusOneSql);

        let raised_cv = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, 1.0);
        assert!(
            raised_cv.is_empty(),
            "a CV of 0.75 must stay under a 1.0 threshold: got {:?}",
            raised_cv
                .iter()
                .map(|f| &f.finding_type)
                .collect::<Vec<_>>()
        );
        let redundant = crate::detect::redundant::detect_redundant(&trace, &raised_cv);
        assert_eq!(redundant.len(), 1);
        assert_eq!(redundant[0].finding_type, FindingType::RedundantSql);
        assert_eq!(redundant[0].pattern.occurrences, 10);
    }

    /// Build a bare-driver-shaped sanitized N+1: no ORM scope, every
    /// span under a common parent, timestamps strictly increasing with
    /// the supplied stride (ms). Used by the Strict bare-driver tests.
    /// Timestamps roll over to the seconds field when `count * stride_ms`
    /// exceeds 999, so callers don't silently produce 4-digit fractional
    /// (invalid ISO 8601) timestamps.
    fn make_bare_driver_sanitized_events(
        count: usize,
        parent_id: &str,
        stride_ms: usize,
        durations_us: &[u64],
    ) -> Vec<SpanEvent> {
        (0..count)
            .map(|i| {
                let duration = durations_us.get(i).copied().unwrap_or(800);
                let total_ms = i * stride_ms;
                let secs = 1 + total_ms / 1000;
                let ms = total_ms % 1000;
                assert!(secs < 60, "make_bare_driver_sanitized_events: count*stride exceeds one minute, extend the helper to roll minutes");
                let mut event = crate::test_helpers::make_sql_event_with_duration(
                    "trace-1",
                    &format!("span-{i}"),
                    "SELECT * FROM order_items WHERE order_id = ?",
                    &format!("2025-07-10T14:32:{secs:02}.{ms:03}Z"),
                    duration,
                );
                event.parent_span_id = Some(parent_id.to_string());
                event
            })
            .collect()
    }

    #[test]
    fn strict_bare_driver_reclassifies_when_sequential() {
        // Mutiny / Vert.x reactive PG shape: no ORM scope, 10 sanitized
        // SQL spans under one parent, 30ms stride, dispersed durations
        // (CV ~ 0.68). Strict's bare-driver branch must reclassify.
        let durations = [100u64, 50, 200, 60, 250, 80, 300, 70, 150, 400];
        let events = make_bare_driver_sanitized_events(10, "reactive-root-span", 30, &durations);
        let trace = make_trace(events);
        let findings =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].finding_type, FindingType::NPlusOneSql);
        assert_eq!(
            findings[0].classification_method,
            Some(ClassificationMethod::SanitizerHeuristic)
        );
        assert_eq!(findings[0].pattern.occurrences, 10);
        assert_eq!(findings[0].pattern.distinct_params, 1);
    }

    #[test]
    fn strict_bare_driver_10_overlapping_stays_redundant() {
        // 10 concurrent overlapping spans (below the 15-span
        // high_occurrence bar). No ORM scope, no sequentiality, no
        // variance. Strict declines, redundant picks it up.
        let durations = [100_000u64; 10];
        let events = make_bare_driver_sanitized_events(10, "fanout-root-span", 30, &durations);
        let trace = make_trace(events);
        let n_plus_one =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert!(
            n_plus_one.is_empty(),
            "Strict must not reclassify overlapping bare-driver spans below threshold, got: {:?}",
            n_plus_one
                .iter()
                .map(|f| &f.finding_type)
                .collect::<Vec<_>>()
        );
        let redundant = crate::detect::redundant::detect_redundant(&trace, &n_plus_one);
        assert_eq!(redundant.len(), 1);
        assert_eq!(redundant[0].finding_type, FindingType::RedundantSql);
    }

    #[test]
    fn strict_bare_driver_15_overlapping_reclassifies_via_high_occurrence() {
        // 15 concurrent overlapping spans (at the high_occurrence bar).
        // high_occurrence fires as both primary and corroborator, so
        // even concurrent fan-out is reclassified as n+1. Under the
        // looks_sanitized guard, 15 identical parameterized queries in
        // one request is structurally n+1.
        let durations = [100_000u64; 15];
        let events = make_bare_driver_sanitized_events(15, "fanout-root-span", 30, &durations);
        let trace = make_trace(events);
        let n_plus_one =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert_eq!(n_plus_one.len(), 1);
        assert_eq!(n_plus_one[0].finding_type, FindingType::NPlusOneSql);
        assert_eq!(
            n_plus_one[0].classification_method,
            Some(ClassificationMethod::SanitizerHeuristic)
        );
    }

    #[test]
    fn strict_bare_driver_detects_sub_ms_overlap() {
        // Two adjacent spans share start_ms = 10 but the first runs 800µs:
        // a ms-precision check would report `10 <= 10` (sequential), the
        // µs-precision check correctly rejects the group as overlapping.
        // Regression test for the silent truncation in
        // `sequential_siblings_indexed`.
        let events: Vec<SpanEvent> = (0..10)
            .map(|i| {
                let mut event = crate::test_helpers::make_sql_event_with_duration(
                    "trace-1",
                    &format!("span-{i}"),
                    "SELECT * FROM order_items WHERE order_id = ?",
                    "2025-07-10T14:32:01.010Z",
                    800,
                );
                event.parent_span_id = Some("overlap-root-span".to_string());
                event
            })
            .collect();
        let trace = make_trace(events);
        let n_plus_one =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert!(
            n_plus_one.is_empty(),
            "sub-ms overlap must not pass the sequentiality gate, got: {:?}",
            n_plus_one
                .iter()
                .map(|f| &f.finding_type)
                .collect::<Vec<_>>()
        );
        // Sequentiality gate rejected the group, but the spans are still
        // identical sanitized calls: the redundant detector must emit so
        // the operator still sees the duplicate work.
        let redundant = crate::detect::redundant::detect_redundant(&trace, &n_plus_one);
        assert_eq!(redundant.len(), 1);
        assert_eq!(redundant[0].finding_type, FindingType::RedundantSql);
    }

    #[test]
    fn strict_bare_driver_rejects_cross_parent() {
        // Half the spans under parent A, half under parent B. Both halves
        // are individually sequential but the group spans two parents so
        // the gate must reject.
        let durations = [100u64, 50, 200, 60, 250, 80, 300, 70, 150, 400];
        let mut events = make_bare_driver_sanitized_events(10, "parent-a", 30, &durations);
        for event in events.iter_mut().skip(5) {
            event.parent_span_id = Some("parent-b".to_string());
        }
        let trace = make_trace(events);
        let n_plus_one =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert_eq!(n_plus_one, []);
    }

    #[test]
    fn strict_bare_driver_rejects_missing_parent_span_id() {
        let durations = [100u64, 50, 200, 60, 250, 80, 300, 70, 150, 400];
        let mut events = make_bare_driver_sanitized_events(10, "any-parent", 30, &durations);
        events[0].parent_span_id = None;
        let trace = make_trace(events);
        let n_plus_one =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert_eq!(n_plus_one, []);
    }

    #[test]
    fn strict_bare_driver_rejects_empty_parent_span_id() {
        let durations = [100u64, 50, 200, 60, 250, 80, 300, 70, 150, 400];
        let events = make_bare_driver_sanitized_events(10, "", 30, &durations);
        let trace = make_trace(events);
        let n_plus_one =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert_eq!(n_plus_one, []);
    }

    #[test]
    fn strict_bare_driver_tolerates_single_unparseable_timestamp() {
        // A single corrupted timestamp inside a 10-span group must not
        // wholesale-disable detection on the 9 valid siblings around it.
        // `sequential_siblings_indexed` skips the bad span and re-checks
        // `bounds.len() >= 3` so the variance gate still has a stable
        // sample. The finding still reports occurrences=10 (every span
        // matched the template) so the operator sees the full call count.
        let durations = [100u64, 50, 200, 60, 250, 80, 300, 70, 150, 400];
        let mut events = make_bare_driver_sanitized_events(10, "ts-root-span", 30, &durations);
        events[3].timestamp = "not-a-timestamp".to_string();
        let trace = make_trace(events);
        let n_plus_one =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert_eq!(n_plus_one.len(), 1);
        assert_eq!(n_plus_one[0].finding_type, FindingType::NPlusOneSql);
        assert_eq!(
            n_plus_one[0].classification_method,
            Some(ClassificationMethod::SanitizerHeuristic)
        );
    }

    #[test]
    fn strict_bare_driver_rejects_when_too_few_valid_timestamps() {
        // If corruption knocks bounds.len() below the 3-span variance
        // threshold, the gate must reject because no stable signal is possible.
        let durations = [100u64, 50, 200, 60, 250, 80, 300, 70, 150, 400];
        let mut events = make_bare_driver_sanitized_events(10, "ts-root-span", 30, &durations);
        for event in events.iter_mut().take(8) {
            event.timestamp = "bad".to_string();
        }
        let trace = make_trace(events);
        let n_plus_one =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert_eq!(n_plus_one, []);
    }

    #[test]
    fn first_pass_findings_carry_no_classification_method() {
        // Non-regression: the standard distinct-params path should not
        // stamp the heuristic marker.
        let events = crate::test_helpers::make_n_plus_one_events();
        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].classification_method, None);
    }

    #[test]
    fn n_plus_one_timestamps_unsorted_input() {
        // Timestamps out of order: should still find correct min/max
        let timestamps = [
            "2025-07-10T14:32:01.200Z",
            "2025-07-10T14:32:01.050Z",
            "2025-07-10T14:32:01.300Z",
            "2025-07-10T14:32:01.100Z",
            "2025-07-10T14:32:01.150Z",
        ];
        let events: Vec<SpanEvent> = timestamps
            .iter()
            .enumerate()
            .map(|(i, ts)| {
                make_sql_event(
                    "trace-1",
                    &format!("span-{i}"),
                    &format!("SELECT * FROM order_item WHERE order_id = {}", i + 1),
                    ts,
                )
            })
            .collect();

        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].first_timestamp, "2025-07-10T14:32:01.050Z");
        assert_eq!(findings[0].last_timestamp, "2025-07-10T14:32:01.300Z");
    }

    // ── HTTP heuristic path ─────────────────────────────────────

    fn http_same_id_events(durations: &[u64]) -> Vec<SpanEvent> {
        durations
            .iter()
            .enumerate()
            .map(|(i, d)| {
                make_http_event_with_duration(
                    "trace-1",
                    &format!("span-{i}"),
                    "http://user-svc:5000/api/users/42",
                    &format!("2025-07-10T14:32:01.{:03}Z", i * 30),
                    *d,
                )
            })
            .collect()
    }

    #[test]
    fn http_heuristic_auto_reclassifies_on_high_variance() {
        let events = http_same_id_events(&[100, 50, 200, 60, 250, 80, 300]);
        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].finding_type, FindingType::NPlusOneHttp);
        assert_eq!(
            findings[0].classification_method,
            Some(ClassificationMethod::SanitizerHeuristic)
        );
    }

    #[test]
    fn http_heuristic_auto_low_variance_no_finding() {
        let events = http_same_id_events(&[100, 100, 100, 100, 100, 100, 100]);
        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Auto, DEFAULT_MIN_CV);
        assert_eq!(findings, []);
    }

    #[test]
    fn http_heuristic_never_mode_no_finding() {
        let events = http_same_id_events(&[100, 50, 200, 60, 250, 80, 300]);
        let trace = make_trace(events);
        let findings = detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Never, DEFAULT_MIN_CV);
        assert_eq!(findings, []);
    }

    #[test]
    fn http_heuristic_always_mode_reclassifies_unconditionally() {
        let events = http_same_id_events(&[100, 100, 100, 100, 100, 100, 100]);
        let trace = make_trace(events);
        let findings =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Always, DEFAULT_MIN_CV);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].finding_type, FindingType::NPlusOneHttp);
        assert_eq!(
            findings[0].classification_method,
            Some(ClassificationMethod::SanitizerHeuristic)
        );
    }

    #[test]
    fn http_heuristic_strict_placeholder_plus_variance() {
        let events = http_same_id_events(&[100, 50, 200, 60, 250, 80, 300]);
        let trace = make_trace(events);
        let findings =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].finding_type, FindingType::NPlusOneHttp);
    }

    #[test]
    fn http_heuristic_strict_no_placeholder_no_variance_no_finding() {
        let events: Vec<SpanEvent> = (0..7)
            .map(|i| {
                make_http_event_with_duration(
                    "trace-1",
                    &format!("span-{i}"),
                    "http://svc:5000/api/health",
                    &format!("2025-07-10T14:32:01.{:03}Z", i * 30),
                    100,
                )
            })
            .collect();
        let trace = make_trace(events);
        let findings =
            detect_n_plus_one(&trace, 5, 500, SanitizerAwareMode::Strict, DEFAULT_MIN_CV);
        assert_eq!(findings, []);
    }
}
