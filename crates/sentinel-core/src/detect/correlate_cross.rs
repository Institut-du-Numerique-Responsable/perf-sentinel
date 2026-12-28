//! Cross-trace temporal correlation engine for daemon mode.
//!
//! Detects recurring co-occurrences between findings from different
//! services/traces within a configurable time window. Findings pair on
//! their own first-span timestamps (event time). Counts run on the event
//! clock bounded by ingest time, retention and eviction on the ingest
//! clock.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use serde::Serialize;

use super::FindingType;
use crate::detect::Finding;

pub mod stats;
pub use stats::FdrMethod;
use stats::{EcaOutcome, STRATUM_MS, Stratum};

/// Configuration for cross-trace correlation.
#[derive(Debug, Clone)]
pub struct CorrelationConfig {
    /// Whether cross-trace correlation runs at all. Opt-in, `false` by
    /// default: the daemon then never builds a `CrossTraceCorrelator`
    /// and the other fields are irrelevant.
    pub enabled: bool,
    /// Rolling window in milliseconds (default 600,000 = 10 min).
    pub window_ms: u64,
    /// Max delay between correlated findings in milliseconds (default 5,000).
    pub lag_threshold_ms: u64,
    /// Minimum co-occurrence count to report a correlation.
    pub min_co_occurrences: u32,
    /// Deprecated since 0.52.0: correlations are gated by their q-value
    /// ([`Self::fdr_alpha`]). Still applies as an extra floor on the trigger
    /// rate (co-occurrences / occurrences of the source); `0` disables it.
    pub min_confidence: f64,
    /// False discovery rate: a pair is reported when its q-value is at most
    /// this. Must be in `(0, 1]` while correlation is enabled.
    pub fdr_alpha: f64,
    /// How the false discovery rate is controlled across the tested pairs.
    pub fdr_method: FdrMethod,
    /// Maximum tracked pairs to prevent unbounded memory growth.
    pub max_tracked_pairs: usize,
    /// Extra ingest-time reach so findings analysed in different ticks
    /// still pair. Derived by the daemon from `trace_ttl_ms`, not a TOML key.
    pub ingest_skew_ms: u64,
}

impl Default for CorrelationConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            window_ms: 600_000,
            lag_threshold_ms: 5_000,
            min_co_occurrences: 5,
            min_confidence: 0.0,
            fdr_alpha: 0.05,
            fdr_method: FdrMethod::Bh,
            max_tracked_pairs: 10_000,
            ingest_skew_ms: 60_000,
        }
    }
}

impl CorrelationConfig {
    /// Ingest time a finding stays on the pairing horizon.
    fn reach_ms(&self) -> u64 {
        self.lag_threshold_ms.saturating_add(self.ingest_skew_ms)
    }
}

/// Counts pairs refused at the `max_tracked_pairs` cap within one batch.
///
/// Each refused pair counts once per batch, however many horizon
/// occurrences matched it, but the set has to be bounded. A batch on a
/// wide topology walks the cross product of the incoming findings and
/// the horizon, which reaches millions of distinct keys and a table far
/// larger than the map they were refused from. Past the ceiling the
/// count degrades to occurrences, which overstates rather than hides.
#[derive(Debug, Default)]
struct RefusedPairs {
    seen: std::collections::HashSet<PairKey>,
    beyond_ceiling: usize,
}

impl RefusedPairs {
    /// Deduplicated up to here, then counted. A `PairKey` is two `Arc`s,
    /// so 8192 of them land in a 16384-bucket table at 17 bytes each,
    /// 272 KiB. Any deployment refusing more than that per batch is past
    /// the point where an exact figure tells the operator anything the
    /// order of magnitude does not.
    const CEILING: usize = 8_192;

    fn record(&mut self, key: PairKey) {
        if self.seen.len() < Self::CEILING {
            self.seen.insert(key);
        } else {
            self.beyond_ceiling += 1;
        }
    }

    fn total(&self) -> usize {
        self.seen.len() + self.beyond_ceiling
    }
}

/// One side of a cross-trace correlation pair.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, serde::Deserialize)]
pub struct CorrelationEndpoint {
    /// Finding type for this correlation side (e.g. `n_plus_one_sql`).
    pub finding_type: FindingType,
    /// Service name that produced the finding.
    pub service: String,
    /// Normalized query or URL template associated with the finding.
    pub template: String,
    /// Attribute name that supplied [`Self::grouping_value`]. Absent on
    /// replayed baselines that predate configurable grouping.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grouping_key: Option<String>,
    /// Effective grouping value, so two deployments never share a pair.
    /// Absent on replayed baselines that predate this field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grouping_value: Option<String>,
}

/// A detected temporal correlation between findings across services.
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct CrossTraceCorrelation {
    /// Leading endpoint: the finding with the earlier first-span
    /// timestamp in each co-occurrence.
    pub source: CorrelationEndpoint,
    /// Trailing endpoint: the finding that started after the source
    /// within the lag threshold.
    pub target: CorrelationEndpoint,
    /// Times source and target fired together over roughly the rolling
    /// window (half-window bucket estimate, not a lifetime counter).
    pub co_occurrence_count: u32,
    /// Occurrences of the source endpoint over the same buckets, a burst
    /// within `lag_threshold_ms` counted once since 0.52.0.
    pub source_total_occurrences: u32,
    /// Ratio `co_occurrence_count / source_total_occurrences`, in `[0, 1]`:
    /// the trigger rate, Donges et al. 2016 Eq. 4. Since 0.52.0 both counts
    /// are of de-clustered sources: occurrences of the source endpoint less
    /// than `lag_threshold_ms` from one of its counted sources count once.
    pub confidence: f64,
    /// Co-occurrences expected if source and target were independent,
    /// summed over the event-time strata. Always set by a 0.52.0 or later
    /// daemon, absent from an older producer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_co_occurrences: Option<f64>,
    /// `co_occurrence_count / expected_co_occurrences`. Absent when the
    /// expectation is 0 and from a producer older than 0.52.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lift: Option<f64>,
    /// Probability of at least `co_occurrence_count` co-occurrences under
    /// independence, from the stratified event-coincidence test. Absent
    /// from a producer older than 0.52.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p_value: Option<f64>,
    /// `p_value` adjusted for the false discovery rate over every eligible
    /// pair. The pair is reported when it is at most `fdr_alpha`. Absent
    /// from a producer older than 0.52.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub q_value: Option<f64>,
    /// `true` when `p_value` rests on an approximation beyond the edge
    /// effects of the strata: the normal tail (over 200 sources), a lag over
    /// half a stratum, a null that expects no coincidence although the pair
    /// co-occurred (`expected_co_occurrences` of 0), or a stratum holding more
    /// sources than fit `lag_threshold_ms` apart (findings stamped in the
    /// future). Absent from a producer older than 0.52.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approximate: Option<bool>,
    /// Median event-time lag, in milliseconds, between source and target.
    pub median_lag_ms: f64,
    /// ISO 8601 timestamp of the first observed co-occurrence.
    pub first_seen: String,
    /// ISO 8601 timestamp of the most recent observed co-occurrence.
    pub last_seen: String,
    /// Trace id of the most recent target-side finding that completed
    /// this pair (the trailing finding in the source-to-target order).
    /// Lets the dashboard jump from a correlation row to Explain and
    /// render a representative tree. `None` in batch mode and for
    /// replayed baselines that predate this field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_trace_id: Option<String>,
    /// Trace id of the source-side finding of the most recent
    /// co-occurrence (the leading finding in the source-to-target order).
    /// Lets the dashboard open both sides of the pair in Explain.
    /// `None` in batch mode and for replayed baselines that predate this
    /// field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sample_trace_id: Option<String>,
}

/// Key for a correlation pair in the internal map.
///
/// Both sides are interned `Arc`s from the endpoint registry, so cloning
/// a key is two pointer bumps and equality short-circuits on the pointer.
#[derive(Debug, Clone)]
struct PairKey {
    source: Arc<CorrelationEndpoint>,
    target: Arc<CorrelationEndpoint>,
}

impl PartialEq for PairKey {
    fn eq(&self, other: &Self) -> bool {
        (Arc::ptr_eq(&self.source, &other.source) || self.source == other.source)
            && (Arc::ptr_eq(&self.target, &other.target) || self.target == other.target)
    }
}

impl Eq for PairKey {}

impl std::hash::Hash for PairKey {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // Hash the values, not the pointers, to stay consistent with `eq`.
        self.source.hash(state);
        self.target.hash(state);
    }
}

/// Maximum number of lag samples kept per tracked pair.
///
/// Uses reservoir sampling to bound memory per pair: a hot pair firing
/// thousands of times only keeps `MAX_LAG_SAMPLES` values for median
/// computation. The reservoir is a uniform sample of the observed lags,
/// since every one has equal probability of being in it.
const MAX_LAG_SAMPLES: usize = 64;

/// Defense-in-depth cap on stored trace ids, matching the upstream
/// `sanitize_span_event` trace-id cap. Prevents a hostile or malformed
/// upstream from inflating the daemon's memory and exported report size
/// via an arbitrarily long trace id.
const MAX_SAMPLE_TRACE_ID_BYTES: usize = 128;

/// Minimum reader-clock time between two snapshot rebuilds. The event loop
/// ingests every batch and a rebuild holds the lock about 90 ms at the pair
/// cap (`benches/correlator.rs`), so readers share one snapshot a second.
const SNAPSHOT_MIN_INTERVAL_MS: u64 = 1_000;

/// Count over the last half-to-full window on the shared grid
/// `event_now_ms / (window_ms / 2)`. Counts on the event clock bounded by
/// ingest time, retention and eviction on the ingest clock.
#[derive(Debug, Default)]
struct HalfWindowCount {
    idx: u64,
    cur: u32,
    prev: u32,
}

impl HalfWindowCount {
    fn total(&self, now_idx: u64) -> u32 {
        match now_idx.saturating_sub(self.idx) {
            0 => self.prev.saturating_add(self.cur),
            1 => self.cur,
            _ => 0,
        }
    }

    /// Count one at grid index `idx`. Indices older than the previous bucket are dropped.
    fn add_at(&mut self, idx: u64) {
        if idx + 1 == self.idx {
            self.prev = self.prev.saturating_add(1);
            return;
        }
        if idx < self.idx {
            return;
        }
        if idx != self.idx {
            self.prev = if idx - self.idx == 1 { self.cur } else { 0 };
            self.cur = 0;
            self.idx = idx;
        }
        self.cur = self.cur.saturating_add(1);
    }
}

/// Counts of one endpoint per event-time stratum, non-empty strata only,
/// in ascending order. One 16-byte entry per occupied stratum of the span,
/// older strata are dropped once per grid step.
#[derive(Debug, Default)]
struct StrataCounts {
    slots: VecDeque<(u64, u32)>,
}

impl StrataCounts {
    /// Count one in `stratum`, unless it lies below `floor`.
    fn record(&mut self, stratum: u64, floor: u64) {
        if stratum < floor {
            return;
        }
        match self.slots.binary_search_by_key(&stratum, |&(s, _)| s) {
            Ok(i) => self.slots[i].1 = self.slots[i].1.saturating_add(1),
            Err(i) => self.slots.insert(i, (stratum, 1)),
        }
    }

    fn get(&self, stratum: u64) -> u32 {
        self.slots
            .binary_search_by_key(&stratum, |&(s, _)| s)
            .map_or(0, |i| self.slots[i].1)
    }

    fn total_from(&self, first: u64) -> u32 {
        self.iter_from(first)
            .fold(0, |acc, (_, n)| acc.saturating_add(n))
    }

    fn drop_before(&mut self, first: u64) {
        while self.slots.front().is_some_and(|&(s, _)| s < first) {
            self.slots.pop_front();
        }
    }

    fn iter_from(&self, first: u64) -> impl Iterator<Item = (u64, u32)> + '_ {
        let start = self.slots.partition_point(|&(s, _)| s < first);
        self.slots.range(start..).copied()
    }

    fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
}

/// What the correlator counts of one endpoint. An occurrence less than
/// `lag_threshold_ms` from a counted source of the endpoint is part of the
/// same burst: it stays a target for other endpoints but is not a new
/// source. Without this a burst of sources would share its targets and
/// make the p-value too small.
#[derive(Debug, Default)]
struct EndpointCounts {
    /// Every occurrence, the target side of the test.
    occurrences: StrataCounts,
    /// De-clustered occurrences, the source side and the source total.
    sources: StrataCounts,
    /// `(event, ingest)` times of the sources counted within the pairing
    /// horizon, in arrival order. The daemon hands over each tick sorted by
    /// trace id, so the latest source alone would let a burst count twice.
    /// About 26 at the default lag and skew. An idle endpoint keeps them
    /// until the next grid step.
    recent_sources: VecDeque<(u64, u64)>,
    /// Event times before this may be under one lag from a source that left
    /// `recent_sources`.
    comparable_from_ms: u64,
}

impl EndpointCounts {
    /// Count one occurrence at `event_ms` in `stratum`, and return whether
    /// it is a new source, at least one lag from every other in any arrival
    /// order. A stamp ahead of the clock is only compared on the horizon.
    fn record(
        &mut self,
        stratum: u64,
        floor: u64,
        event_ms: u64,
        now_ms: u64,
        config: &CorrelationConfig,
    ) -> bool {
        self.occurrences.record(stratum, floor);
        self.forget_sources(now_ms, config);
        let lag_ms = config.lag_threshold_ms;
        // Too old to be compared with every source: not counted as one.
        if event_ms < self.comparable_from_ms
            || self
                .recent_sources
                .iter()
                .any(|&(source_ms, _)| source_ms.abs_diff(event_ms) < lag_ms)
        {
            return false;
        }
        self.recent_sources.push_back((event_ms, now_ms));
        self.sources.record(stratum, floor);
        true
    }

    /// Drop the sources that left the pairing horizon.
    fn forget_sources(&mut self, now_ms: u64, config: &CorrelationConfig) {
        while let Some(&(source_ms, ingest_ms)) = self.recent_sources.front()
            && ingest_ms.saturating_add(config.reach_ms()) < now_ms
        {
            self.recent_sources.pop_front();
            // A stamp from the future would refuse every on-time finding.
            if source_ms <= ingest_ms {
                self.comparable_from_ms = self
                    .comparable_from_ms
                    .max(source_ms.saturating_add(config.lag_threshold_ms));
            }
        }
    }
}

/// Internal state for a correlation pair.
struct PairState {
    /// Co-occurrences on the global half-window grid.
    co: HalfWindowCount,
    /// Bounded reservoir of event-time lag samples (max `MAX_LAG_SAMPLES`).
    lags_ms: Vec<f64>,
    /// Total number of lag observations seen (independent of reservoir size).
    /// Used by Algorithm R to decide replacement probability.
    total_observations: u64,
    /// `SplitMix64` PRNG state used to drive reservoir sampling.
    rng_state: u64,
    /// Ingest time of the pair's creation.
    first_seen_ms: u64,
    /// Ingest time of the latest match. Drives the window TTL.
    last_seen_ms: u64,
    /// Trace id of the most recent target-side finding that completed
    /// this pair. Capped at [`MAX_SAMPLE_TRACE_ID_BYTES`].
    last_trace_id: Option<String>,
    /// Trace id of the source-side finding of the same match. Capped at
    /// [`MAX_SAMPLE_TRACE_ID_BYTES`].
    last_source_trace_id: Option<String>,
}

impl PairState {
    fn new(now_ms: u64, source: &CorrelationEndpoint, target: &CorrelationEndpoint) -> Self {
        Self {
            co: HalfWindowCount::default(),
            lags_ms: Vec::new(),
            total_observations: 0,
            // Mix the endpoints in so pairs created on the same tick
            // evolve independent sample streams.
            rng_state: now_ms ^ (hash_endpoint(source) << 17) ^ hash_endpoint(target),
            first_seen_ms: now_ms,
            last_seen_ms: now_ms,
            last_trace_id: None,
            last_source_trace_id: None,
        }
    }

    /// Append a lag sample using Algorithm R reservoir sampling:
    /// append while the reservoir has space, then replace slot `r`
    /// when a uniform draw `r` in `[0, n)` lands below
    /// `MAX_LAG_SAMPLES`. Driven by `SplitMix64` (no `rand`
    /// dependency). A biased draw freezes the reservoir (see the
    /// `reservoir_continues_to_sample_after_many_observations` test).
    fn record_lag(&mut self, lag_ms: f64) {
        self.total_observations = self.total_observations.saturating_add(1);
        if self.lags_ms.len() < MAX_LAG_SAMPLES {
            self.lags_ms.push(lag_ms);
            return;
        }
        // Algorithm R: draw r uniform in `[0, n)`. When `r < k`, use r
        // itself as the slot index. This is a uniform pick because, conditional
        // on `r < k`, `r` is uniform in `[0, k)`, the uniform slot we
        // need. Saves a second PRNG draw versus sampling the slot
        // independently.
        let r = splitmix64(&mut self.rng_state) % self.total_observations;
        if r < MAX_LAG_SAMPLES as u64 {
            self.lags_ms[r as usize] = lag_ms;
        }
    }

    /// Record the source and target trace ids of the latest match.
    fn update_sample_trace_ids(&mut self, source_trace_id: &str, target_trace_id: &str) {
        update_sample_trace_id(&mut self.last_source_trace_id, source_trace_id);
        update_sample_trace_id(&mut self.last_trace_id, target_trace_id);
    }
}

/// Store `trace_id` in `slot` unless it is empty or already stored.
/// Trace ids longer than [`MAX_SAMPLE_TRACE_ID_BYTES`] are truncated on
/// a UTF-8 boundary.
fn update_sample_trace_id(slot: &mut Option<String>, trace_id: &str) {
    if trace_id.is_empty() || slot.as_deref() == Some(trace_id) {
        return;
    }
    let capped = truncate_to_utf8_boundary(trace_id, MAX_SAMPLE_TRACE_ID_BYTES);
    *slot = Some(capped.to_string());
}

/// Truncate `s` to at most `max_bytes`, moving the cut backwards to the
/// nearest UTF-8 character boundary. Trace ids are ASCII in every known
/// emitter but the correlator cannot assume so when ingesting from
/// replay files, so the boundary walk guards against slicing inside a
/// multibyte codepoint.
fn truncate_to_utf8_boundary(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// `SplitMix64` PRNG. Excellent distribution for Algorithm R, 10 lines,
/// zero dependencies. Advances state in place and returns a fresh u64.
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Cheap 64-bit hash of a `CorrelationEndpoint`, used only to diversify
/// `PairState` PRNG seeds. FNV-1a rather than `DefaultHasher` because
/// the latter's per-process `RandomState` would make reservoir samples
/// (and median lags) differ across runs on the same replayed input.
/// Users rely on that determinism when debugging by replay.
fn hash_endpoint(ep: &CorrelationEndpoint) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x100_0000_01b3;
    let mut h: u64 = FNV_OFFSET;
    // Mix in the enum discriminant via its `as_str()` label so different
    // finding types do not collide.
    for b in ep.finding_type.as_str().bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV_PRIME);
    }
    h ^= 0xFF; // domain separator between finding_type and service
    for b in ep.service.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV_PRIME);
    }
    h ^= 0xFE; // domain separator between service and template
    for b in ep.template.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

/// Whether two endpoints may form a pair: different services in the
/// same grouping. Pairing across namespaces invents a causal link
/// between two deployments.
fn pairable(a: &Arc<CorrelationEndpoint>, b: &Arc<CorrelationEndpoint>) -> bool {
    !Arc::ptr_eq(a, b)
        && a.service != b.service
        && a.grouping_key == b.grouping_key
        && a.grouping_value == b.grouping_value
}

/// A recent finding occurrence, kept for the pairing horizon only.
struct FindingOccurrence {
    /// Interned endpoint shared with the registry and the pair keys.
    endpoint: Arc<CorrelationEndpoint>,
    /// First-span timestamp of the finding, the pairing clock.
    event_ms: u64,
    /// Daemon time at ingest, the eviction clock.
    ingest_ms: u64,
    /// Grid index of the counting time, the bucket its pairs are credited
    /// to as a source.
    count_idx: u64,
    /// Capped trace id, the sample when this occurrence is a target.
    trace_id: Box<str>,
    /// Whether it counted as a source, see [`EndpointCounts`]. Only a
    /// source opens a pairing window.
    is_source: bool,
    /// Targets this occurrence already counted for as a source.
    counted_targets: Vec<Arc<CorrelationEndpoint>>,
}

/// Cross-trace correlator. Owned by the daemon event loop.
///
/// Keeps the findings of the last `lag_threshold_ms + ingest_skew_ms` of
/// ingest time for pairing, and window-scoped counters for reporting,
/// so memory grows with distinct endpoints in `window_ms` × occupied
/// strata, not occurrences.
pub struct CrossTraceCorrelator {
    occurrences: VecDeque<FindingOccurrence>,
    pair_counts: HashMap<PairKey, PairState>,
    // Uncapped, bounded by distinct endpoints seen per window; cap like pairs if it ever dominates RSS.
    // Each holds two counts of up to window / 30 s strata of 16 B (occurrences and de-clustered
    // sources), about 90 KiB a day of window and 630 KiB at the 7-day maximum, plus its recent sources.
    endpoints: HashMap<Arc<CorrelationEndpoint>, EndpointCounts>,
    /// Latest counting time seen, never decreasing nor past ingest time.
    event_now_ms: u64,
    /// `window_ms / 2`, at least 1.
    half_window_ms: u64,
    /// Stratum width, a divisor of `half_window_ms`.
    stratum_ms: u64,
    /// Grid index of `event_now_ms`, never decreasing.
    now_idx: u64,
    /// Grid index of the last endpoint prune.
    pruned_idx: u64,
    config: CorrelationConfig,
    /// Last published correlations, built on demand.
    snapshot: Option<Vec<CrossTraceCorrelation>>,
    /// An `ingest` ran since the snapshot was built.
    snapshot_stale: bool,
    /// Reader's clock when the snapshot was built.
    snapshot_built_ms: u64,
    #[cfg(test)]
    snapshot_builds: u32,
}

impl CrossTraceCorrelator {
    #[must_use]
    pub fn new(config: CorrelationConfig) -> Self {
        let half_window_ms = (config.window_ms / 2).max(1);
        // A TOML window is whole minutes, so the fallback only serves
        // programmatic windows in tests.
        let stratum_ms = if half_window_ms.is_multiple_of(STRATUM_MS) {
            STRATUM_MS
        } else {
            half_window_ms
        };
        Self {
            occurrences: VecDeque::new(),
            pair_counts: HashMap::new(),
            endpoints: HashMap::new(),
            event_now_ms: 0,
            half_window_ms,
            stratum_ms,
            now_idx: 0,
            pruned_idx: 0,
            config,
            snapshot: None,
            snapshot_stale: false,
            snapshot_built_ms: 0,
            #[cfg(test)]
            snapshot_builds: 0,
        }
    }

    /// Ingest a batch of findings from `process_traces`.
    ///
    /// Evicts stale state, then pairs each new finding with every
    /// horizon occurrence whose first-span timestamp lies within
    /// `lag_threshold_ms` of its own. Returns the number of pairs lost
    /// to the `max_tracked_pairs` cap in this batch (refusals + incumbents
    /// evicted at batch end). One pair matched by several occurrences
    /// counts once while the refused set is under its ceiling and once
    /// per occurrence above it. A pair refused again on a later batch
    /// counts again, so the lifetime counter reads as "pair-batches lost".
    #[must_use = "the eviction count feeds perf_sentinel_correlator_pairs_evicted_total"]
    pub fn ingest(&mut self, findings: &[Finding], now_ms: u64) -> usize {
        // Even an empty batch moves the ingest clock, which drops pairs.
        self.snapshot_stale = true;
        self.evict_stale(now_ms);
        let cutoff = now_ms.saturating_sub(self.config.window_ms);
        self.pair_counts
            .retain(|_, state| state.last_seen_ms >= cutoff);

        let mut refused = RefusedPairs::default();
        for finding in findings {
            let event_ms =
                crate::time::parse_iso8601_utc_to_ms(&finding.first_timestamp).unwrap_or(now_ms);
            // Pairing keeps the raw event time. Counting clamps a future stamp to
            // ingest time: a clock let past it would start the span after on-time findings.
            let count_ms = event_ms.min(now_ms);
            self.advance_event_clock(count_ms, now_ms);
            let (endpoint, is_source) = self.intern(finding, event_ms, count_ms, now_ms);
            let mut incoming = FindingOccurrence {
                endpoint,
                is_source,
                event_ms,
                ingest_ms: now_ms,
                count_idx: count_ms / self.half_window_ms,
                trace_id: truncate_to_utf8_boundary(&finding.trace_id, MAX_SAMPLE_TRACE_ID_BYTES)
                    .into(),
                counted_targets: Vec::new(),
            };
            self.record_co_occurrences(&mut incoming, now_ms, &mut refused);
            self.occurrences.push_back(incoming);
        }
        let not_admitted = refused.total();

        // Under admission pressure, free room at batch end so refused
        // newcomers are admitted on the next batch instead of letting
        // early-window noise squat the map for a full window.
        let evicted = if not_admitted > 0 {
            self.enforce_pair_cap()
        } else {
            0
        };
        evicted + not_admitted
    }

    /// Move the event clock to `count_ms` if later, and prune on a grid step.
    fn advance_event_clock(&mut self, count_ms: u64, now_ms: u64) {
        self.event_now_ms = self.event_now_ms.max(count_ms);
        self.now_idx = self.event_now_ms / self.half_window_ms;
        self.prune_endpoints(now_ms);
    }

    /// First stratum of K's span, the two half-window buckets ending at `now_idx`.
    fn span_first_stratum(&self) -> u64 {
        self.now_idx.saturating_sub(1) * (self.half_window_ms / self.stratum_ms)
    }

    /// Stratum holding `event_now_ms`, the last of the span.
    fn head_stratum(&self) -> u64 {
        self.event_now_ms / self.stratum_ms
    }

    /// Width of `stratum` in milliseconds: the head ends at `event_now_ms`.
    fn stratum_width(&self, stratum: u64) -> u64 {
        let head = self.head_stratum();
        if stratum == head {
            self.event_now_ms - head * self.stratum_ms + 1
        } else {
            self.stratum_ms
        }
    }

    /// Return the shared endpoint `Arc` for `finding`, count one occurrence
    /// of it in the stratum of `count_ms`, and say whether it is a new
    /// source, de-clustered on the event time `event_ms`.
    fn intern(
        &mut self,
        finding: &Finding,
        event_ms: u64,
        count_ms: u64,
        now_ms: u64,
    ) -> (Arc<CorrelationEndpoint>, bool) {
        let grouping = finding.effective_grouping();
        let ep = CorrelationEndpoint {
            finding_type: finding.finding_type.clone(),
            service: finding.service.clone(),
            template: finding.pattern.template.clone(),
            grouping_key: grouping.map(|g| g.key.to_string()),
            grouping_value: grouping.map(|g| g.value.to_string()),
        };
        let endpoint = match self.endpoints.get_key_value(&ep) {
            Some((interned, _)) => Arc::clone(interned),
            None => Arc::new(ep),
        };
        let first = self.span_first_stratum();
        let is_source = self
            .endpoints
            .entry(Arc::clone(&endpoint))
            .or_default()
            .record(
                count_ms / self.stratum_ms,
                first,
                event_ms,
                now_ms,
                &self.config,
            );
        (endpoint, is_source)
    }

    /// Drop strata before K's span, then endpoints with none left and no
    /// pair or horizon occurrence pinning them. Runs once per grid step.
    fn prune_endpoints(&mut self, now_ms: u64) {
        if self.now_idx == self.pruned_idx {
            return;
        }
        self.pruned_idx = self.now_idx;
        let first = self.span_first_stratum();
        self.endpoints.retain(|ep, counts| {
            counts.occurrences.drop_before(first);
            counts.sources.drop_before(first);
            counts.forget_sources(now_ms, &self.config);
            counts.recent_sources.shrink_to_fit();
            // Every source is also an occurrence of its stratum.
            !counts.occurrences.is_empty() || Arc::strong_count(ep) > 1
        });
    }

    /// Drop occurrences past the pairing horizon, in ingest order.
    fn evict_stale(&mut self, now_ms: u64) {
        let reach = self.config.reach_ms();
        while self
            .occurrences
            .front()
            .is_some_and(|front| front.ingest_ms.saturating_add(reach) < now_ms)
        {
            self.occurrences.pop_front();
        }
    }

    /// Pair `incoming` with every horizon occurrence within
    /// `lag_threshold_ms` of event time and count the matches.
    ///
    /// The earlier event is the source (ties keep arrival order), and it
    /// pairs only if it counted as a source. One source occurrence counts
    /// once per pair, tracked on the source's `counted_targets`, so the
    /// count does not depend on arrival order.
    /// Pairs refused at the `max_tracked_pairs` cap go to `refused`
    /// instead of being stored. This admission control bounds
    /// intra-batch growth on wide topologies.
    fn record_co_occurrences(
        &mut self,
        incoming: &mut FindingOccurrence,
        now_ms: u64,
        refused: &mut RefusedPairs,
    ) {
        let lag_threshold_ms = self.config.lag_threshold_ms;
        let max_tracked_pairs = self.config.max_tracked_pairs;
        // Linear scan over the horizon; index by event-time slot if trace_ttl_ms reaches tens of minutes
        for occ in &mut self.occurrences {
            let delta = occ.event_ms.abs_diff(incoming.event_ms);
            if delta > lag_threshold_ms || !pairable(&occ.endpoint, &incoming.endpoint) {
                continue;
            }
            let (source, target) = if incoming.event_ms < occ.event_ms {
                (&mut *incoming, &*occ)
            } else {
                (occ, &*incoming)
            };
            if !source.is_source {
                continue;
            }
            let Some(state) = admit_pair(
                &mut self.pair_counts,
                max_tracked_pairs,
                now_ms,
                (&source.endpoint, &target.endpoint),
                refused,
            ) else {
                continue;
            };
            state.last_seen_ms = now_ms;
            state.update_sample_trace_ids(&source.trace_id, &target.trace_id);
            if source
                .counted_targets
                .iter()
                .any(|t| Arc::ptr_eq(t, &target.endpoint))
            {
                continue;
            }
            source.counted_targets.push(Arc::clone(&target.endpoint));
            // Same bucket as the source's total, so confidence compares like with like.
            state.co.add_at(source.count_idx);
            // Exact below 2^53 ms, far beyond any lag threshold.
            #[allow(clippy::cast_precision_loss)]
            let lag = delta as f64;
            state.record_lag(lag);
        }
    }

    /// Evict pairs down to 90% of `max_tracked_pairs`, lowest windowed
    /// co-occurrence count first, then stalest, and return how many were
    /// removed. Called when a batch hit admission refusals at the cap.
    ///
    /// Evicting down to 90% in one pass amortizes the O(n) work over
    /// 10% of churn, and the threshold comes from `select_nth_unstable`
    /// on a `Vec<(u32, u64)>` so only the ~10% of keys that are removed
    /// pay the `PairKey` clone cost.
    fn enforce_pair_cap(&mut self) -> usize {
        // The emptiness guard matters for `max_tracked_pairs = 0`
        // (admitted by config): the map stays empty while admission
        // refuses everything, and `select_nth_unstable` below would
        // panic on an empty slice.
        if self.pair_counts.is_empty() || self.pair_counts.len() < self.config.max_tracked_pairs {
            return 0;
        }
        let cap = self.config.max_tracked_pairs;
        let target = cap - cap / 10;
        let to_remove = self.pair_counts.len().saturating_sub(target).max(1);

        let now_idx = self.now_idx;
        let rank = |state: &PairState| (state.co.total(now_idx), state.last_seen_ms);
        let mut ranks: Vec<(u32, u64)> = self.pair_counts.values().map(rank).collect();
        // The (to_remove - 1)-th smallest: at least `to_remove` pairs
        // rank at or below it.
        let threshold = *ranks.select_nth_unstable(to_remove - 1).1;

        // Everything strictly below the threshold, then threshold ties
        // up to exactly `to_remove`. Only these keys pay the clone cost.
        let mut doomed: Vec<PairKey> = self
            .pair_counts
            .iter()
            .filter(|(_, v)| rank(v) < threshold)
            .map(|(k, _)| k.clone())
            .collect();
        if doomed.len() < to_remove {
            let extra_needed = to_remove - doomed.len();
            // The first threshold ties in pair order, so the same pairs go
            // whatever the map's iteration order. Only those are cloned.
            let mut tied: Vec<&PairKey> = self
                .pair_counts
                .iter()
                .filter(|(_, v)| rank(v) == threshold)
                .map(|(k, _)| k)
                .collect();
            if tied.len() > extra_needed {
                tied.select_nth_unstable_by(extra_needed - 1, |a, b| {
                    a.source
                        .cmp(&b.source)
                        .then_with(|| a.target.cmp(&b.target))
                });
                tied.truncate(extra_needed);
            }
            doomed.extend(tied.into_iter().cloned());
        }
        let mut removed = 0;
        for key in doomed {
            if self.pair_counts.remove(&key).is_some() {
                removed += 1;
            }
        }
        removed
    }

    /// Return the correlations that pass the false-discovery-rate gate, by
    /// q-value ascending, then lift and co-occurrence count descending,
    /// then source and target, so truncations keep the most significant.
    /// Rebuilt after an `ingest` at most once per
    /// [`SNAPSHOT_MIN_INTERVAL_MS`] of the reader's clock `now_ms`, otherwise
    /// cloned, so a read may lag the latest batch by up to that interval.
    /// A clock that steps back counts as elapsed, so it never freezes.
    #[must_use]
    pub fn active_correlations(&mut self, now_ms: u64) -> Vec<CrossTraceCorrelation> {
        let due = self.snapshot_stale
            && now_ms.abs_diff(self.snapshot_built_ms) >= SNAPSHOT_MIN_INTERVAL_MS;
        if self.snapshot.is_none() || due {
            #[cfg(test)]
            {
                self.snapshot_builds += 1;
            }
            self.snapshot = Some(self.compute_correlations());
            self.snapshot_stale = false;
            self.snapshot_built_ms = now_ms;
        }
        self.snapshot.clone().unwrap_or_default()
    }

    /// Drop the snapshot so the next read rebuilds whatever its clock, for
    /// tests whose reader runs on wall time.
    #[cfg(test)]
    pub(crate) fn drop_snapshot(&mut self) {
        self.snapshot = None;
    }

    /// Test every candidate pair, adjust over the whole family, publish.
    fn compute_correlations(&self) -> Vec<CrossTraceCorrelation> {
        let candidates = self.candidates();
        let p_values: Vec<f64> = candidates.iter().map(|c| c.outcome.p_value).collect();
        let q_values = stats::q_values(&p_values, self.family_size(), self.config.fdr_method);
        let mut correlations: Vec<CrossTraceCorrelation> = candidates
            .iter()
            .zip(q_values)
            .filter_map(|(candidate, q)| self.publish(candidate, q))
            .collect();
        correlations.sort_unstable_by(publication_order);
        correlations
    }

    /// Pairs over the co-occurrence floor whose source counted in the
    /// span, each with its event-coincidence test.
    fn candidates(&self) -> Vec<Candidate<'_>> {
        let first = self.span_first_stratum();
        let lag_ms = self.config.lag_threshold_ms;
        // The test only models a lag reaching into the next stratum.
        let lag_over_half_stratum = lag_ms.saturating_mul(2) > self.stratum_ms;
        self.pair_counts
            .iter()
            .filter_map(|(key, state)| {
                let co_occurrences = state.co.total(self.now_idx);
                if co_occurrences < self.config.min_co_occurrences {
                    return None;
                }
                let source = &self.endpoints.get(key.source.as_ref())?.sources;
                // A source with no count in the window has nothing to
                // measure the pair against.
                let source_total = source.total_from(first);
                if source_total == 0 {
                    return None;
                }
                let target = &self.endpoints.get(key.target.as_ref())?.occurrences;
                let mut outcome =
                    stats::eca_test(&self.pair_strata(source, target), lag_ms, co_occurrences);
                outcome.approximate |= lag_over_half_stratum;
                Some(Candidate {
                    key,
                    state,
                    co_occurrences,
                    source_total,
                    outcome,
                })
            })
            .collect()
    }

    /// The source's de-clustered strata of K's span, each with the target
    /// occurrences of the same and the next stratum.
    fn pair_strata(&self, source: &StrataCounts, target: &StrataCounts) -> Vec<Stratum> {
        let head = self.head_stratum();
        source
            .iter_from(self.span_first_stratum())
            .map(|(stratum, sources)| {
                let has_next = stratum < head;
                Stratum {
                    sources,
                    targets: target.get(stratum),
                    width_ms: self.stratum_width(stratum),
                    next_targets: if has_next { target.get(stratum + 1) } else { 0 },
                    next_width_ms: if has_next {
                        self.stratum_width(stratum + 1)
                    } else {
                        0
                    },
                }
            })
            .collect()
    }

    /// Ordered pairs of endpoints counted in the span that could pair:
    /// per grouping, `n² − Σ c_s²` with `n` endpoints and `c_s` of them
    /// on service `s`. Untested pairs count with p = 1.
    fn family_size(&self) -> u64 {
        let first = self.span_first_stratum();
        let mut per_grouping: HashMap<_, u64> = HashMap::new();
        let mut per_service: HashMap<_, u64> = HashMap::new();
        for (endpoint, counts) in &self.endpoints {
            if counts.occurrences.total_from(first) == 0 {
                continue;
            }
            let grouping = (
                endpoint.grouping_key.as_deref(),
                endpoint.grouping_value.as_deref(),
            );
            *per_grouping.entry(grouping).or_default() += 1;
            *per_service
                .entry((grouping, endpoint.service.as_str()))
                .or_default() += 1;
        }
        // Σ c_s² ≤ n² per grouping, so the difference never underflows.
        per_grouping.values().map(|n| n * n).sum::<u64>()
            - per_service.values().map(|c| c * c).sum::<u64>()
    }

    /// The published correlation for `candidate`, or `None` above the
    /// FDR threshold or under the `min_confidence` floor.
    fn publish(&self, candidate: &Candidate<'_>, q_value: f64) -> Option<CrossTraceCorrelation> {
        let Candidate {
            key,
            state,
            co_occurrences,
            source_total,
            outcome,
        } = *candidate;
        // Defensive: per bucket a pair never outcounts its source.
        let confidence = (f64::from(co_occurrences) / f64::from(source_total)).min(1.0);
        // Written so a NaN q-value is not published.
        let significant = q_value <= self.config.fdr_alpha;
        if !significant || confidence < self.config.min_confidence {
            return None;
        }
        Some(CrossTraceCorrelation {
            source: (*key.source).clone(),
            target: (*key.target).clone(),
            co_occurrence_count: co_occurrences,
            source_total_occurrences: source_total,
            confidence,
            expected_co_occurrences: Some(outcome.expected),
            lift: (outcome.expected > 0.0).then(|| f64::from(co_occurrences) / outcome.expected),
            p_value: Some(outcome.p_value),
            q_value: Some(q_value),
            approximate: Some(outcome.approximate),
            median_lag_ms: median(&state.lags_ms),
            first_seen: crate::time::millis_to_iso8601(state.first_seen_ms),
            last_seen: crate::time::millis_to_iso8601(state.last_seen_ms),
            sample_trace_id: state.last_trace_id.clone(),
            source_sample_trace_id: state.last_source_trace_id.clone(),
        })
    }
}

/// The state of the pair `source -> target`, created if the map is under
/// `max_tracked_pairs`, otherwise `None` and the key goes to `refused`.
fn admit_pair<'a>(
    pair_counts: &'a mut HashMap<PairKey, PairState>,
    max_tracked_pairs: usize,
    now_ms: u64,
    (source, target): (&Arc<CorrelationEndpoint>, &Arc<CorrelationEndpoint>),
    refused: &mut RefusedPairs,
) -> Option<&'a mut PairState> {
    let key = PairKey {
        source: Arc::clone(source),
        target: Arc::clone(target),
    };
    // Single-hash admission: read the length before `entry` so the vacant
    // arm can refuse without a second lookup.
    let len = pair_counts.len();
    match pair_counts.entry(key) {
        std::collections::hash_map::Entry::Occupied(e) => Some(e.into_mut()),
        std::collections::hash_map::Entry::Vacant(v) => {
            if len >= max_tracked_pairs {
                refused.record(v.into_key());
                return None;
            }
            Some(v.insert(PairState::new(now_ms, source, target)))
        }
    }
}

/// A pair over the count floors, with its significance test.
#[derive(Clone, Copy)]
struct Candidate<'a> {
    key: &'a PairKey,
    state: &'a PairState,
    co_occurrences: u32,
    source_total: u32,
    outcome: EcaOutcome,
}

/// q-value ascending, lift descending with `None` last, co-occurrences
/// descending, then source and target, so the order never follows the
/// pair map. `total_cmp` orders a NaN deterministically.
fn publication_order(a: &CrossTraceCorrelation, b: &CrossTraceCorrelation) -> std::cmp::Ordering {
    let q = |c: &CrossTraceCorrelation| c.q_value.unwrap_or(f64::INFINITY);
    let lift = |c: &CrossTraceCorrelation| c.lift.unwrap_or(f64::NEG_INFINITY);
    q(a).total_cmp(&q(b))
        .then_with(|| lift(b).total_cmp(&lift(a)))
        .then_with(|| b.co_occurrence_count.cmp(&a.co_occurrence_count))
        .then_with(|| a.source.cmp(&b.source))
        .then_with(|| a.target.cmp(&b.target))
}

/// Compute the median of a slice of lag values.
///
/// Clones the slice into a fresh `Vec` before sorting so the caller's
/// reservoir is preserved (other `active_correlations()` calls would
/// otherwise see a permuted reservoir). The clone is bounded by
/// `MAX_LAG_SAMPLES = 64` f64 (512 B per call), which is acceptable
/// for the query API path (not called per-event).
fn median(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mid = sorted.len() / 2;
    if sorted.len().is_multiple_of(2) {
        f64::midpoint(sorted[mid - 1], sorted[mid])
    } else {
        sorted[mid]
    }
}

#[cfg(test)]
mod tests;
