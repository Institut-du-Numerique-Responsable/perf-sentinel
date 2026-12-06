//! In-memory per-day ledger of the finding signatures the daemon detected.
//!
//! Counts are keyed by UTC epoch day then (signature, grouping), the grouping
//! being the finding's effective grouping value, empty when it has none.
//! Below-threshold passes stay per signature, on its ungrouped row. A
//! periodic tick seals past days, carries the shed and reject deltas, and
//! drops days past retention. A restart starts a new ledger (`ledger_id`), so the first day
//! is always a gap. The lock is never held across an `.await`.

use std::borrow::Borrow;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Bound;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::{Serialize, Serializer};

use crate::config::DaemonDetectionsConfig;
use crate::detect::below_threshold::WatchIndex;
use crate::detect::{DetectConfig, Finding};
use crate::event::MAX_SERVICE_LENGTH;
use crate::report::metrics::MetricsState;

use super::event_loop::SERVICE_OVERFLOW_LABEL;

pub(crate) const DAY_MS: u64 = 86_400_000;
/// Longer signatures are counted in the day's overflow, never tracked.
pub(crate) const MAX_TRACKED_SIGNATURE_BYTES: usize = 1024;
/// Estimated JSON bytes one page may carry.
pub(crate) const MAX_PAGE_BYTES: usize = 4 * 1024 * 1024;
/// Estimated JSON bytes of a `CountRow` beside its signature.
/// Room for `below_threshold_passes` and a split row's `"grouping":"",` key.
const ROW_OVERHEAD_BYTES: usize = 144;
/// Service names a day's `traces_by_service` keeps apart, the traces of the
/// others adding up under `_other`. Lower than the 1024 of the service metrics
/// on purpose: 256 names of at most 256 bytes keep a day row near 75 KB, so
/// the 31 days a ledger can retain take about 2.3 MB and fit one page of
/// [`MAX_PAGE_BYTES`] even when no count row lets that page be cut. Names
/// made of JSON escapes double that, about 4.1 MB for the 31 days, which
/// still fits although its estimate reads above the bound: a page therefore
/// never refuses its first count row on an estimate.
pub(crate) const MAX_TRACES_BY_SERVICE: usize = 256;
/// Estimated JSON bytes of a `DayRow` beside its models and services: the
/// fixed keys with every number at its widest.
const DAY_ROW_OVERHEAD_BYTES: usize = 1024;
/// Estimated JSON bytes of a `traces_by_service` entry beside its name: the
/// quotes, the colon, the comma and a `u64` at its widest.
const SERVICE_ENTRY_OVERHEAD_BYTES: usize = 24;

/// The JSON length of a tracked signature or service name. Control characters
/// never reach a key (they go to the overflow), so `"` and `\` are the only
/// escapes.
fn json_string_len(s: &str) -> usize {
    s.len() + s.bytes().filter(|b| matches!(b, b'"' | b'\\')).count()
}

/// Estimated JSON bytes of `bucket`'s `DayRow`, never below its real size.
fn day_row_bytes(bucket: &DayBucket) -> usize {
    let models = bucket.energy_models.iter().map(|m| json_string_len(m) + 3);
    let services = bucket
        .traces_by_service
        .keys()
        .map(|s| json_string_len(s) + SERVICE_ENTRY_OVERHEAD_BYTES);
    DAY_ROW_OVERHEAD_BYTES + models.chain(services).sum::<usize>()
}

/// A count row's key, `(signature, grouping)`, looked up by borrowed parts so
/// a lookup never allocates.
pub(crate) trait RowKey {
    fn parts(&self) -> (&str, &str);
}

impl RowKey for (Arc<str>, Arc<str>) {
    fn parts(&self) -> (&str, &str) {
        (&self.0, &self.1)
    }
}

impl RowKey for (&str, &str) {
    fn parts(&self) -> (&str, &str) {
        *self
    }
}

impl<'a> Borrow<dyn RowKey + 'a> for (Arc<str>, Arc<str>) {
    fn borrow(&self) -> &(dyn RowKey + 'a) {
        self
    }
}

impl PartialEq for dyn RowKey + '_ {
    fn eq(&self, other: &Self) -> bool {
        self.parts() == other.parts()
    }
}

impl Eq for dyn RowKey + '_ {}

impl PartialOrd for dyn RowKey + '_ {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The tuple order, so a borrowed probe walks the map like its keys.
impl Ord for dyn RowKey + '_ {
    fn cmp(&self, other: &Self) -> Ordering {
        self.parts().cmp(&other.parts())
    }
}

fn row_key<'a>(key: &'a (&'a str, &'a str)) -> &'a (dyn RowKey + 'a) {
    key
}

#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Tally {
    pub(crate) detections: u64,
    pub(crate) extra_io_ops: u64,
    pub(crate) below_threshold_passes: u64,
    /// The day's `rev` at this row's last change.
    pub(crate) rev: u64,
}

impl Tally {
    fn add(&mut self, extra_io_ops: u64, rev: u64) {
        self.detections += 1;
        self.extra_io_ops += extra_io_ops;
        self.rev = rev;
    }

    fn merge(&mut self, other: &Tally) {
        self.detections += other.detections;
        self.extra_io_ops += other.extra_io_ops;
        self.below_threshold_passes += other.below_threshold_passes;
        self.rev = self.rev.max(other.rev);
    }
}

/// `(signature, grouping, tally)` per row when `split`, else per signature
/// summed over its contiguous grouping rows, with `none` as the grouping.
fn merged_rows<'a>(
    rows: impl Iterator<Item = (&'a (Arc<str>, Arc<str>), &'a Tally)>,
    split: bool,
    none: &'a Arc<str>,
) -> impl Iterator<Item = (&'a Arc<str>, &'a Arc<str>, Tally)> {
    let mut rows = rows.peekable();
    std::iter::from_fn(move || {
        let ((signature, grouping), tally) = rows.next()?;
        let mut sum = *tally;
        if split {
            return Some((signature, grouping, sum));
        }
        while let Some((_, tally)) = rows.next_if(|((s, _), _)| s == signature) {
            sum.merge(tally);
        }
        Some((signature, none, sum))
    })
}

/// One batch's (or one day's summed) operational avoidable carbon and I/O.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct DayCarbon {
    pub(crate) gco2_mid: f64,
    pub(crate) gco2_low: f64,
    pub(crate) gco2_high: f64,
    pub(crate) avoidable_io_ops: u64,
    pub(crate) total_io_ops: u64,
}

#[derive(Debug)]
pub(crate) struct DayBucket {
    /// One row per (signature, grouping), a signature's rows contiguous.
    pub(crate) counts: BTreeMap<(Arc<str>, Arc<str>), Tally>,
    /// Rows opened by below-passes alone (`detections == 0`), capped apart
    /// so they never take a detection slot.
    pub(crate) watch_rows: usize,
    pub(crate) overflow: Tally,
    pub(crate) gap: bool,
    pub(crate) sealed: bool,
    pub(crate) shed_traces: u64,
    pub(crate) ingest_rejected: u64,
    pub(crate) sampling_rate: f64,
    /// The day's sums, `None` until a scored batch brings them.
    pub(crate) avoidable: Option<DayCarbon>,
    /// The energy model tags of the batches summed in `avoidable`, kept
    /// apart from [`DayCarbon`] so that stays `Copy`.
    pub(crate) energy_models: BTreeSet<String>,
    /// Traces scored this day, after sampling, with or without carbon.
    pub(crate) traces_analyzed: u64,
    /// Traces each service appears in, at most [`MAX_TRACES_BY_SERVICE`]
    /// names and the [`SERVICE_OVERFLOW_LABEL`] key for the rest.
    pub(crate) traces_by_service: BTreeMap<String, u64>,
    /// Bumped on every mutation, compared to `acked_rev` by the Hub push,
    /// which sends only the rows whose own `rev` passed `acked_rev`.
    pub(crate) rev: u64,
    pub(crate) acked_rev: u64,
}

impl DayBucket {
    fn new(sampling_rate: f64) -> Self {
        Self {
            counts: BTreeMap::new(),
            watch_rows: 0,
            overflow: Tally::default(),
            gap: false,
            sealed: false,
            shed_traces: 0,
            ingest_rejected: 0,
            sampling_rate,
            avoidable: None,
            energy_models: BTreeSet::new(),
            traces_analyzed: 0,
            traces_by_service: BTreeMap::new(),
            // A new day is unsent, so it starts ahead of `acked_rev`.
            rev: 1,
            acked_rev: 0,
        }
    }

    /// Adds `traces` to `service`, or to the overflow key when the name is
    /// not trackable or the day already holds [`MAX_TRACES_BY_SERVICE`]
    /// other names, so the sum over the keys stays exact while the map and
    /// its keys stay bounded. A service really named `_other` shares the
    /// overflow key, as in the service metrics.
    fn add_service_traces(&mut self, service: &str, traces: u64) {
        let names = self.traces_by_service.len()
            - usize::from(self.traces_by_service.contains_key(SERVICE_OVERFLOW_LABEL));
        let admitted = is_trackable_service(service)
            && (names < MAX_TRACES_BY_SERVICE || self.traces_by_service.contains_key(service));
        let key = if admitted {
            service
        } else {
            SERVICE_OVERFLOW_LABEL
        };
        if let Some(sum) = self.traces_by_service.get_mut(key) {
            *sum += traces;
        } else {
            self.traces_by_service.insert(key.to_string(), traces);
        }
    }
}

#[derive(Debug)]
pub(crate) struct LedgerState {
    pub(crate) days: BTreeMap<u32, DayBucket>,
    last_shed: u64,
    last_rejected: u64,
    last_tick_day: u32,
    /// The signatures the Hub asked to watch, replaced on each reply.
    watch: Arc<WatchIndex>,
    /// The grouping of rows without one, shared by all of them.
    no_grouping: Arc<str>,
    /// The other groupings the rows hold, so rows share one `Arc` each.
    groupings: BTreeSet<Arc<str>>,
}

impl LedgerState {
    /// `max(day(now), first unsealed day)`: a late batch or a clock step
    /// back never reopens a sealed day.
    fn effective_day(&self, now_ms: u64) -> u32 {
        let floor = self
            .days
            .iter()
            .find(|(_, b)| !b.sealed)
            .map(|(d, _)| *d)
            .or_else(|| self.sealed_through().map(|d| d.saturating_add(1)))
            .unwrap_or(0);
        day_of(now_ms).max(floor)
    }

    fn sealed_through(&self) -> Option<u32> {
        self.days
            .iter()
            .rev()
            .find(|(_, b)| b.sealed)
            .map(|(d, _)| *d)
    }

    fn bucket(&mut self, day: u32, sampling_rate: f64) -> &mut DayBucket {
        self.days
            .entry(day)
            .or_insert_with(|| DayBucket::new(sampling_rate))
    }

    /// Adds shed traces and ingest rejects to `day` unless it is sealed.
    fn add_losses(&mut self, day: u32, shed: u64, rejected: u64) {
        if shed == 0 && rejected == 0 {
            return;
        }
        if let Some(b) = self.days.get_mut(&day).filter(|b| !b.sealed) {
            b.shed_traces += shed;
            b.ingest_rejected += rejected;
            b.rev += 1;
        }
    }

    /// Reuses the signature any day already holds and the interned
    /// grouping, so rows and days share one `Arc` per string.
    fn shared_key(&mut self, signature: &str, grouping: &str) -> (Arc<str>, Arc<str>) {
        let probe = (signature, "");
        let from = (Bound::Included(row_key(&probe)), Bound::Unbounded);
        let shared = self
            .days
            .values()
            .find_map(|b| {
                b.counts
                    .range::<dyn RowKey, _>(from)
                    .next()
                    .map(|((s, _), _)| s)
                    .filter(|s| ***s == *signature)
            })
            .map_or_else(|| Arc::from(signature), Arc::clone);
        (shared, self.shared_grouping(grouping))
    }

    fn shared_grouping(&mut self, grouping: &str) -> Arc<str> {
        if grouping.is_empty() {
            return Arc::clone(&self.no_grouping);
        }
        if let Some(shared) = self.groupings.get(grouping) {
            return Arc::clone(shared);
        }
        let shared: Arc<str> = Arc::from(grouping);
        self.groupings.insert(Arc::clone(&shared));
        shared
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct DetectionLedgerStatus {
    pub(crate) ledger_id: String,
    pub(crate) started_ms: u64,
    pub(crate) retained_days: u32,
    pub(crate) oldest_day: u32,
    pub(crate) current_day: u32,
    pub(crate) sealed_through: Option<u32>,
}

/// The last row a reader holds: `<day>:<signature>`, plus its grouping on a
/// split walk (ignored on an unsplit one).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LedgerCursor {
    pub(crate) day: u32,
    pub(crate) signature: String,
    pub(crate) grouping: String,
}

/// One page of `GET /api/detections`, the body of a Hub push page too.
#[derive(Debug, Serialize)]
pub(crate) struct DetectionsPage {
    pub(crate) ledger_id: String,
    pub(crate) started_ms: u64,
    pub(crate) current_day: u32,
    pub(crate) oldest_day: u32,
    pub(crate) sealed_through: Option<u32>,
    pub(crate) counts: Vec<CountRow>,
    pub(crate) days: Vec<DayRow>,
    pub(crate) next_after: Option<String>,
    /// The grouping of the cursor row, on a split page only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) next_after_grouping: Option<String>,
    /// Rows per (signature, grouping), answered as `"split": "grouping"`.
    #[serde(
        skip_serializing_if = "std::ops::Not::not",
        serialize_with = "split_name"
    )]
    pub(crate) split: bool,
}

pub(super) fn split_name<S: Serializer>(_: &bool, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str("grouping")
}

#[derive(Debug, Serialize)]
pub(crate) struct CountRow {
    pub(crate) day: u32,
    pub(crate) signature: String,
    #[serde(skip_serializing_if = "str::is_empty")]
    pub(crate) grouping: Arc<str>,
    pub(crate) detections: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) extra_io_ops: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) below_threshold_passes: Option<u64>,
}

#[derive(Debug, Serialize)]
pub(crate) struct DayRow {
    pub(crate) day: u32,
    pub(crate) sealed: bool,
    pub(crate) gap: bool,
    pub(crate) overflow_detections: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) overflow_extra_io_ops: Option<u64>,
    pub(crate) shed_traces: u64,
    pub(crate) ingest_rejected: u64,
    pub(crate) sampling_rate: f64,
    pub(crate) thresholds: DayThresholds,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) avoidable_gco2: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) avoidable_gco2_low: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) avoidable_gco2_high: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) avoidable_io_ops: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) total_io_ops: Option<u64>,
    /// Sorted and without duplicates, absent until a scored batch brings one.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) energy_models: Vec<String>,
    pub(crate) traces_analyzed: u64,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) traces_by_service: BTreeMap<String, u64>,
}

/// The detection thresholds the daemon applies, sent with every day so the
/// Hub reads a pass against the threshold it was measured under.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) struct DayThresholds {
    pub(crate) slow_query_threshold_ms: u64,
    pub(crate) slow_http_threshold_ms: u64,
    pub(crate) max_fanout: u32,
    pub(crate) chatty_threshold: u32,
    pub(crate) pool_saturation_threshold: u32,
    pub(crate) serialized_min_calls: u32,
    pub(crate) n_plus_one_threshold: u32,
    pub(crate) n_plus_one_window_ms: u64,
}

impl From<&DetectConfig> for DayThresholds {
    fn from(cfg: &DetectConfig) -> Self {
        Self {
            // The engine has one slow knob, both slow keys carry it.
            slow_query_threshold_ms: cfg.slow_threshold_ms,
            slow_http_threshold_ms: cfg.slow_threshold_ms,
            max_fanout: cfg.max_fanout,
            chatty_threshold: cfg.chatty_service_min_calls,
            pool_saturation_threshold: cfg.pool_saturation_concurrent_threshold,
            serialized_min_calls: cfg.serialized_min_sequential,
            n_plus_one_threshold: cfg.n_plus_one_threshold,
            n_plus_one_window_ms: cfg.window_ms,
        }
    }
}

impl Default for DayThresholds {
    fn default() -> Self {
        Self::from(&DetectConfig::default())
    }
}

/// One day as the Hub push sends it, copied under the lock.
#[derive(Debug)]
pub(crate) struct DaySnapshot {
    pub(crate) day: u32,
    pub(crate) rev: u64,
    pub(crate) rows: Vec<CountRow>,
    pub(crate) meta: DayRow,
}

#[derive(Debug)]
pub(crate) struct DetectionLedger {
    ledger_id: String,
    started_ms: u64,
    retained_days: u32,
    max_signatures_per_day: usize,
    io_tracked: bool,
    sampling_rate: f64,
    thresholds: DayThresholds,
    state: Mutex<LedgerState>,
}

/// Ends `page` at its last count row, which becomes the cursor of the next
/// one. A page with no count row has no cursor to give and is left whole.
fn cut_after_last_row(page: &mut DetectionsPage, split: bool) {
    if let Some(last) = page.counts.last() {
        // Empty days past the cursor ride the next page, not both.
        let last_day = last.day;
        page.days.retain(|d| d.day <= last_day);
        page.next_after = Some(format!("{}:{}", last.day, last.signature));
        page.next_after_grouping = split.then(|| last.grouping.to_string());
    }
}

fn day_of(now_ms: u64) -> u32 {
    u32::try_from(now_ms / DAY_MS).unwrap_or(u32::MAX)
}

/// Whether `bucket` holds a row of `signature` in any grouping.
fn holds_signature(bucket: &DayBucket, signature: &str) -> bool {
    let probe = (signature, "");
    bucket
        .counts
        .range::<dyn RowKey, _>((Bound::Included(row_key(&probe)), Bound::Unbounded))
        .next()
        .is_some_and(|((s, _), _)| **s == *signature)
}

fn is_trackable(signature: &str) -> bool {
    is_trackable_within(signature, MAX_TRACKED_SIGNATURE_BYTES)
}

fn is_trackable_within(key: &str, max_bytes: usize) -> bool {
    key.len() <= max_bytes && !key.chars().any(char::is_control)
}

/// A service name that keeps its own key in `traces_by_service`: not empty,
/// at most the ingest limit and free of control characters.
fn is_trackable_service(service: &str) -> bool {
    !service.is_empty() && is_trackable_within(service, MAX_SERVICE_LENGTH)
}

impl DetectionLedger {
    pub(crate) fn new(
        cfg: &DaemonDetectionsConfig,
        io_tracked: bool,
        sampling_rate: f64,
        thresholds: DayThresholds,
        now_ms: u64,
    ) -> Self {
        let today = day_of(now_ms);
        let mut first = DayBucket::new(sampling_rate);
        // The daemon was not running since midnight.
        first.gap = true;
        Self {
            ledger_id: uuid::Uuid::new_v4().hyphenated().to_string(),
            started_ms: now_ms,
            retained_days: cfg.retained_days,
            max_signatures_per_day: cfg.max_signatures_per_day,
            io_tracked,
            sampling_rate,
            thresholds,
            state: Mutex::new(LedgerState {
                days: BTreeMap::from([(today, first)]),
                last_shed: 0,
                last_rejected: 0,
                last_tick_day: today,
                watch: Arc::default(),
                no_grouping: Arc::from(""),
                groupings: BTreeSet::new(),
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, LedgerState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Counts one batch of findings, returns how many went to overflow.
    pub(crate) fn record(&self, findings: &[Finding], now_ms: u64) -> u64 {
        let mut state = self.lock();
        let day = state.effective_day(now_ms);
        let rev = state.bucket(day, self.sampling_rate).rev + 1;
        let mut overflowed = 0;
        let mut changed = false;
        for finding in findings.iter().filter(|f| !f.signature.is_empty()) {
            let io = if self.io_tracked {
                finding
                    .green_impact
                    .as_ref()
                    .map_or(0, |g| g.estimated_extra_io_ops as u64)
            } else {
                0
            };
            let grouping = finding.grouping_value().unwrap_or("");
            if !self.count(&mut state, day, &finding.signature, grouping, io, rev) {
                overflowed += 1;
            }
            changed = true;
        }
        if changed {
            state.bucket(day, self.sampling_rate).rev = rev;
        }
        overflowed
    }

    /// Replaces the watch list, keeping the trackable thresholded
    /// signatures up to `max_signatures_per_day`.
    pub(crate) fn set_watch(&self, signatures: &[String]) {
        let watch = WatchIndex::from_signatures(
            signatures
                .iter()
                .map(String::as_str)
                .filter(|s| is_trackable(s)),
            self.max_signatures_per_day,
        );
        self.lock().watch = Arc::new(watch);
    }

    pub(crate) fn watch(&self) -> Arc<WatchIndex> {
        Arc::clone(&self.lock().watch)
    }

    /// Adds one batch's below-threshold passes to their day, on each
    /// signature's ungrouped row. A signature without that row gets one only
    /// while the day has watch-row room, else its passes are dropped, never
    /// sent to overflow.
    pub(crate) fn record_below(&self, passes: &HashMap<Arc<str>, u64>, now_ms: u64) {
        // Sorted so the rows kept at the cap do not depend on hash order.
        let mut passes: Vec<_> = passes.iter().filter(|(_, n)| **n > 0).collect();
        passes.sort_unstable_by(|a, b| a.0.cmp(b.0));
        let cap = self.max_signatures_per_day;
        let mut state = self.lock();
        let day = state.effective_day(now_ms);
        let none = Arc::clone(&state.no_grouping);
        let bucket = state.bucket(day, self.sampling_rate);
        let rev = bucket.rev + 1;
        let mut changed = false;
        for (signature, &n) in passes {
            if let Some(tally) = bucket.counts.get_mut(row_key(&(signature, ""))) {
                tally.below_threshold_passes += n;
                tally.rev = rev;
            } else if holds_signature(bucket, signature)
                || (bucket.watch_rows < cap && bucket.counts.len() < cap.saturating_mul(2))
            {
                // A signature already counted in a grouping takes its ungrouped
                // row freely, so the unsplit passes do not depend on groupings.
                let tally = Tally {
                    below_threshold_passes: n,
                    rev,
                    ..Tally::default()
                };
                bucket
                    .counts
                    .insert((Arc::clone(signature), Arc::clone(&none)), tally);
                bucket.watch_rows += 1;
            } else {
                continue;
            }
            changed = true;
        }
        if changed {
            bucket.rev = rev;
        }
    }

    /// Adds one scored batch's avoidable carbon and energy model tags to its
    /// day, which the push then resends.
    pub(crate) fn record_avoidable(&self, batch: DayCarbon, models: &[String], now_ms: u64) {
        // NaN serializes as JSON `null` and the sums must only grow.
        if ![batch.gco2_mid, batch.gco2_low, batch.gco2_high]
            .iter()
            .all(|g| g.is_finite() && *g >= 0.0)
        {
            return;
        }
        let mut state = self.lock();
        let day = state.effective_day(now_ms);
        let bucket = state.bucket(day, self.sampling_rate);
        let sum = bucket.avoidable.unwrap_or_default();
        bucket.avoidable = Some(DayCarbon {
            gco2_mid: sum.gco2_mid + batch.gco2_mid,
            gco2_low: sum.gco2_low + batch.gco2_low,
            gco2_high: sum.gco2_high + batch.gco2_high,
            avoidable_io_ops: sum.avoidable_io_ops + batch.avoidable_io_ops,
            total_io_ops: sum.total_io_ops + batch.total_io_ops,
        });
        bucket.energy_models.extend(models.iter().cloned());
        bucket.rev += 1;
    }

    /// Adds one scored batch's traces to its day, in total and per service
    /// (`by_service`, each service once per trace it appears in), which the
    /// push then resends.
    pub(crate) fn record_traces(
        &self,
        traces: u64,
        by_service: &BTreeMap<Arc<str>, u64>,
        now_ms: u64,
    ) {
        let mut state = self.lock();
        let day = state.effective_day(now_ms);
        let bucket = state.bucket(day, self.sampling_rate);
        bucket.traces_analyzed += traces;
        for (service, &n) in by_service {
            bucket.add_service_traces(service, n);
        }
        bucket.rev += 1;
    }

    /// Adds one detection to `day`, `false` when it went to overflow.
    fn count(
        &self,
        state: &mut LedgerState,
        day: u32,
        signature: &str,
        grouping: &str,
        io: u64,
        rev: u64,
    ) -> bool {
        // An untrackable grouping counts on the ungrouped row, the total stays.
        let grouping = if is_trackable(grouping) { grouping } else { "" };
        let bucket = state.bucket(day, self.sampling_rate);
        // Watch rows never take a detection slot. The cap counts rows.
        let at_cap = bucket.counts.len() - bucket.watch_rows >= self.max_signatures_per_day;
        // At the cap, a signature that holds a row that day counts on its
        // ungrouped row, opened past the cap if need be, so its total never
        // leaves its rows: one such row per signature at most.
        let beyond_cap = at_cap
            && !bucket.counts.contains_key(row_key(&(signature, grouping)))
            && holds_signature(bucket, signature);
        let grouping = if beyond_cap { "" } else { grouping };
        if let Some(tally) = bucket.counts.get_mut(row_key(&(signature, grouping))) {
            if tally.detections == 0 {
                bucket.watch_rows -= 1;
            }
            tally.add(io, rev);
            return true;
        }
        if (at_cap && !beyond_cap) || !is_trackable(signature) {
            bucket.overflow.add(io, rev);
            return false;
        }
        let key = state.shared_key(signature, grouping);
        state
            .bucket(day, self.sampling_rate)
            .counts
            .entry(key)
            .or_default()
            .add(io, rev);
        true
    }

    /// Periodic pass: carries the shed and reject deltas, seals past days,
    /// drops days past retention. Returns the tracked rows left.
    pub(crate) fn tick(&self, now_ms: u64, shed_total: u64, rejected_total: u64) -> usize {
        let mut state = self.lock();
        let today = state.effective_day(now_ms);
        state.bucket(today, self.sampling_rate);
        let shed = shed_total.saturating_sub(state.last_shed);
        let rejected = rejected_total.saturating_sub(state.last_rejected);
        state.last_shed = shed_total;
        state.last_rejected = rejected_total;
        state.add_losses(today, shed, rejected);
        // A delta spanning midnight may belong to either day: flag both.
        let previous = std::mem::replace(&mut state.last_tick_day, today);
        if previous != today {
            state.add_losses(previous, shed, rejected);
        }
        for bucket in state.days.range_mut(..today).map(|(_, b)| b) {
            if !bucket.sealed {
                bucket.sealed = true;
                bucket.rev += 1;
            }
        }
        let oldest = today.saturating_add(1).saturating_sub(self.retained_days);
        state.days = state.days.split_off(&oldest);
        state.groupings.retain(|g| Arc::strong_count(g) > 1);
        state.days.values().map(|b| b.counts.len()).sum()
    }

    /// Shutdown drain: today's counts stop before midnight.
    pub(crate) fn mark_drain_gap(&self, now_ms: u64) {
        let mut state = self.lock();
        let today = state.effective_day(now_ms);
        let bucket = state.bucket(today, self.sampling_rate);
        if !bucket.gap {
            bucket.gap = true;
            bucket.rev += 1;
        }
    }

    pub(crate) fn status(&self) -> DetectionLedgerStatus {
        self.status_of(&self.lock())
    }

    fn status_of(&self, state: &LedgerState) -> DetectionLedgerStatus {
        let oldest_day = state.days.keys().next().copied();
        let current_day = state.days.keys().next_back().copied();
        DetectionLedgerStatus {
            ledger_id: self.ledger_id.clone(),
            started_ms: self.started_ms,
            retained_days: self.retained_days,
            oldest_day: oldest_day.unwrap_or(state.last_tick_day),
            current_day: current_day.unwrap_or(state.last_tick_day),
            sealed_through: state.sealed_through(),
        }
    }

    /// Rows strictly after `after`, from `since_day` on, in (day, signature,
    /// grouping) order, one per (day, signature) summed over its groupings
    /// unless `split`. A day's `DayRow` rides with its last count row, or
    /// with the page that passes it when it has none.
    pub(crate) fn page(
        &self,
        since_day: Option<u32>,
        after: Option<&LedgerCursor>,
        limit: usize,
        split: bool,
    ) -> DetectionsPage {
        let state = self.lock();
        let status = self.status_of(&state);
        let start = since_day.unwrap_or(0).max(after.map_or(0, |c| c.day));
        let mut page = DetectionsPage {
            ledger_id: status.ledger_id,
            started_ms: status.started_ms,
            current_day: status.current_day,
            oldest_day: status.oldest_day,
            sealed_through: status.sealed_through,
            counts: Vec::new(),
            days: Vec::new(),
            next_after: None,
            next_after_grouping: None,
            split,
        };
        let mut bytes = 0;
        for (&day, bucket) in state.days.range(start..) {
            // The day's row is held back until its last count row is in, so its
            // room is reserved from the first one. A page with no count row yet
            // keeps the day whatever its size: only a count row can be a cursor.
            let day_bytes = day_row_bytes(bucket);
            if bytes + day_bytes > MAX_PAGE_BYTES && !page.counts.is_empty() {
                cut_after_last_row(&mut page, split);
                return page;
            }
            bytes += day_bytes;
            let cursor = after.filter(|c| c.day == day);
            // Unsplit, the walk resumes past every grouping of the signature.
            let probe =
                cursor.map(|c| (c.signature.as_str(), if split { &*c.grouping } else { "" }));
            let from = match &probe {
                Some(probe) if split => Bound::Excluded(row_key(probe)),
                Some(probe) => Bound::Included(row_key(probe)),
                None => Bound::Unbounded,
            };
            let rows = bucket
                .counts
                .range::<dyn RowKey, _>((from, Bound::Unbounded))
                .skip_while(|((s, _), _)| !split && cursor.is_some_and(|c| **s == *c.signature));
            let before = page.counts.len();
            for (signature, grouping, tally) in merged_rows(rows, split, &state.no_grouping) {
                let size =
                    json_string_len(signature) + json_string_len(grouping) + ROW_OVERHEAD_BYTES;
                // The first row always gets in: the day rows reserved ahead of it
                // may already read above the bound, and a page with no count row
                // cannot be cut, it would end the walk without a cursor.
                if page.counts.len() >= limit
                    || (bytes + size > MAX_PAGE_BYTES && !page.counts.is_empty())
                {
                    cut_after_last_row(&mut page, split);
                    return page;
                }
                bytes += size;
                page.counts
                    .push(self.count_row(day, signature, grouping, &tally));
            }
            // The cursor's own day went out with the page holding its last row.
            if cursor.is_none() || page.counts.len() > before {
                page.days.push(self.day_row(day, bucket));
            }
        }
        page
    }

    /// Every day whose `rev` moved past `acked_rev`, with only the rows
    /// that changed since then: the Hub keeps the larger count per row, so
    /// the others need not travel again. A row is one (signature, grouping)
    /// when `split`, else a signature summed over its groupings, sent whole
    /// when any of them changed.
    pub(crate) fn dirty_days(&self, split: bool) -> Vec<DaySnapshot> {
        let state = self.lock();
        state
            .days
            .iter()
            .filter(|(_, bucket)| bucket.rev > bucket.acked_rev)
            .map(|(&day, bucket)| DaySnapshot {
                day,
                rev: bucket.rev,
                rows: merged_rows(bucket.counts.iter(), split, &state.no_grouping)
                    .filter(|(_, _, tally)| tally.rev > bucket.acked_rev)
                    .map(|(signature, grouping, tally)| {
                        self.count_row(day, signature, grouping, &tally)
                    })
                    .collect(),
                meta: self.day_row(day, bucket),
            })
            .collect()
    }

    /// The first `rows` rows of `day` unsplit, whatever was acked, or of the
    /// oldest day held once `day` left the ledger. `None` when it holds no day.
    pub(crate) fn day_or_oldest(&self, day: u32, rows: usize) -> Option<DaySnapshot> {
        let state = self.lock();
        let (&day, bucket) = state
            .days
            .get_key_value(&day)
            .or_else(|| state.days.iter().next())?;
        Some(DaySnapshot {
            day,
            rev: bucket.rev,
            rows: merged_rows(bucket.counts.iter(), false, &state.no_grouping)
                .take(rows)
                .map(|(signature, grouping, tally)| {
                    self.count_row(day, signature, grouping, &tally)
                })
                .collect(),
            meta: self.day_row(day, bucket),
        })
    }

    /// Every retained day unsent again, for a Hub that may hold none of it.
    pub(crate) fn forget_acks(&self) {
        for bucket in self.lock().days.values_mut() {
            bucket.acked_rev = 0;
        }
    }

    /// The Hub holds `day` as of `rev`.
    pub(crate) fn ack_day(&self, day: u32, rev: u64) {
        if let Some(bucket) = self.lock().days.get_mut(&day) {
            bucket.acked_rev = bucket.acked_rev.max(rev);
        }
    }

    /// Flags `day` incomplete without making it dirty, so a page the Hub
    /// refused is not sent again and again.
    pub(crate) fn mark_gap_quiet(&self, day: u32) {
        if let Some(bucket) = self.lock().days.get_mut(&day) {
            bucket.gap = true;
        }
    }

    fn count_row(&self, day: u32, signature: &str, grouping: &Arc<str>, tally: &Tally) -> CountRow {
        CountRow {
            day,
            signature: signature.to_string(),
            grouping: Arc::clone(grouping),
            detections: tally.detections,
            extra_io_ops: self.io_tracked.then_some(tally.extra_io_ops),
            below_threshold_passes: (tally.below_threshold_passes > 0)
                .then_some(tally.below_threshold_passes),
        }
    }

    fn day_row(&self, day: u32, bucket: &DayBucket) -> DayRow {
        DayRow {
            day,
            sealed: bucket.sealed,
            gap: bucket.gap,
            overflow_detections: bucket.overflow.detections,
            overflow_extra_io_ops: self.io_tracked.then_some(bucket.overflow.extra_io_ops),
            shed_traces: bucket.shed_traces,
            ingest_rejected: bucket.ingest_rejected,
            sampling_rate: bucket.sampling_rate,
            thresholds: self.thresholds,
            avoidable_gco2: bucket.avoidable.map(|c| c.gco2_mid),
            avoidable_gco2_low: bucket.avoidable.map(|c| c.gco2_low),
            avoidable_gco2_high: bucket.avoidable.map(|c| c.gco2_high),
            avoidable_io_ops: bucket.avoidable.map(|c| c.avoidable_io_ops),
            total_io_ops: bucket.avoidable.map(|c| c.total_io_ops),
            energy_models: bucket.energy_models.iter().cloned().collect(),
            traces_analyzed: bucket.traces_analyzed,
            traces_by_service: bucket.traces_by_service.clone(),
        }
    }

    #[cfg(test)]
    pub(crate) fn tally(&self, day: u32, signature: &str) -> Option<(u64, Option<u64>)> {
        let state = self.lock();
        let tally = state
            .days
            .get(&day)?
            .counts
            .get(row_key(&(signature, "")))?;
        Some((
            tally.detections,
            self.io_tracked.then_some(tally.extra_io_ops),
        ))
    }

    #[cfg(test)]
    pub(crate) fn overflow(&self, day: u32) -> u64 {
        self.lock()
            .days
            .get(&day)
            .map_or(0, |b| b.overflow.detections)
    }
}

/// Ticks the ledger once a minute and publishes the tracked-key gauge.
pub(super) fn spawn_ticker(
    ledger: Arc<DetectionLedger>,
    metrics: Arc<MetricsState>,
) -> super::task_guard::AbortOnDrop {
    super::task_guard::AbortOnDrop(tokio::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_mins(1));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        ticker.tick().await; // the first tick fires immediately, skip it
        loop {
            ticker.tick().await;
            tick_once(&ledger, &metrics, super::event_loop::current_time_ms());
        }
    }))
}

fn tick_once(ledger: &DetectionLedger, metrics: &MetricsState, now_ms: u64) {
    let rejected =
        metrics.otlp_rejected_channel_full.get() + metrics.otlp_rejected_memory_pressure.get();
    let tracked = ledger.tick(now_ms, metrics.analysis_shed_traces_total.get(), rejected);
    metrics
        .detection_ledger_signatures
        .set(i64::try_from(tracked).unwrap_or(i64::MAX));
}

#[cfg(test)]
mod tests;
