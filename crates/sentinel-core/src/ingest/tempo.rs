//! Tempo trace ingestion: query Grafana Tempo's HTTP API for traces.
//!
//! Supports two modes:
//! - By trace ID: fetch a single trace via `GET /api/traces/{traceID}`
//! - By service + lookback: search for trace IDs via `GET /api/search`,
//!   then fetch each trace
//!
//! Trace data is returned as OTLP protobuf, decoded via `prost`, and
//! converted to `SpanEvent` using the existing `convert_otlp_request`.

use std::sync::Arc;
use std::time::Duration;

use crate::config::{DEFAULT_FETCH_CONCURRENCY, MAX_FETCH_CONCURRENCY};
use crate::event::SpanEvent;
use crate::http_client::{self, HttpClient};
use crate::ingest::auth_header::AuthHeader;
use crate::ingest::lookback::{SearchWindow, WindowError};
use crate::ingest::otlp::convert_otlp_request_counted_with_grouping;
use crate::ingest::url_enc::{percent_encode_query_value, validate_http_endpoint};
use crate::report::Warning;
use crate::report::warnings::PARTIAL_FETCH;

use opentelemetry_proto::tonic::collector::trace::v1::ExportTraceServiceRequest;
use prost::Message;

// ---------------------------------------------------------------
// Error type
// ---------------------------------------------------------------

/// Errors from Tempo API interactions.
///
/// `#[non_exhaustive]` for SemVer-minor variant additions.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum TempoError {
    #[error("invalid Tempo endpoint: {0}")]
    InvalidEndpoint(String),

    #[error("invalid search window: {0}")]
    InvalidWindow(#[from] WindowError),

    /// Tempo parses the `tags` value as logfmt, so whitespace, `=`, quotes or
    /// backslashes in a service name would add filter terms of their own.
    #[error(
        "invalid service name {0:?}: whitespace, control characters, '=', '\"' and '\\' are not allowed"
    )]
    InvalidServiceName(String),

    #[error("invalid auth header: {0}")]
    InvalidAuthHeader(String),

    #[error("HTTP transport error: {0}")]
    Transport(String),

    #[error("Tempo returned HTTP {status} for {url}")]
    HttpStatus { status: u16, url: String },

    #[error("request timed out")]
    Timeout,

    #[error("failed to read response body: {0}")]
    BodyRead(String),

    /// Kept apart from [`TempoError::BodyRead`] because it is the one body
    /// failure an operator can act on, and because the limit is ours: a
    /// generic wording sends people looking at Tempo or at the network. The
    /// remedy travels with the failing path: a search overrun shrinks with
    /// `--max-traces` while a single trace past the per-trace cap cannot.
    #[error(
        "response body exceeded the {limit} byte cap perf-sentinel applies to it, \
         which is a limit of this client and not of the backend, {remedy}"
    )]
    BodyTooLarge { limit: usize, remedy: &'static str },

    #[error("failed to decode protobuf response: {0}")]
    ProtobufDecode(String),

    #[error("failed to parse JSON response: {0}")]
    JsonParse(String),

    #[error("trace not found: {0}")]
    TraceNotFound(String),

    #[error("no traces found for the given search criteria")]
    NoTracesFound,

    /// Split from [`Self::NoTracesFound`] because the two need opposite
    /// fixes: widen the search, or fix the instrumentation. Conflating
    /// them sends an operator hunting a missing trace that is right there.
    #[error(
        "fetched {traces} trace(s) but no span converted to an I/O event. \
         perf-sentinel keeps outbound calls only: SQL spans need `db.system` \
         and `db.statement`, HTTP spans need a URL, and RPC SERVER spans are \
         dropped so one hop is not counted twice"
    )]
    NoConvertibleSpans { traces: usize },

    /// Split from [`Self::NoTracesFound`] because the search did match:
    /// widening it would only add load to a backend already failing the reads.
    #[error(
        "the search matched {traces} trace(s) but most fetches failed, see the \
         failure counts logged above. If Tempo is running out of memory, lower \
         --fetch-concurrency"
    )]
    FetchesFailed { traces: usize },

    #[error("Tempo fetch was interrupted by Ctrl-C before any trace completed")]
    Interrupted,
}

// ---------------------------------------------------------------
// Tempo search response types
// ---------------------------------------------------------------

#[derive(serde::Deserialize)]
struct SearchResponse {
    #[serde(default)]
    traces: Vec<TraceMeta>,
}

#[derive(serde::Deserialize)]
struct TraceMeta {
    #[serde(rename = "traceID")]
    trace_id: String,
}

// ---------------------------------------------------------------
// HTTP helpers
// ---------------------------------------------------------------

/// Maximum body size for search responses (16 MiB).
///
/// Search responses carry trace-ID summaries, not span payloads, but each
/// summary also holds the root service and name, a duration and a span
/// set. That comes to around 210 bytes per trace. Sized for
/// `MAX_SEARCH_TRACES` of those with room to spare, because the cap has to
/// cover the largest search the flag accepts.
const MAX_SEARCH_BODY_BYTES: usize = 16 * 1024 * 1024;

/// The cap has to read back the largest search the flag accepts, with a
/// wide margin. Measured on realistic Tempo summaries (root service,
/// name, duration, span set): about 212 bytes per trace. The check is a
/// floor, not a fit: a `--max-traces` at the ceiling cannot fail on this
/// cap, and only raising the ceiling well past its current value breaks
/// the build.
const _: () = assert!(crate::ingest::MAX_SEARCH_TRACES * 212 < MAX_SEARCH_BODY_BYTES);

/// Maximum body size for a full trace fetch (64 MiB).
///
/// Tempo traces can legitimately carry hundreds or thousands of spans
/// in a single OTLP protobuf. The 8 MiB cap used for Prometheus /metrics
/// and Electricity Maps JSON is not enough. 64 MiB is large enough to
/// cover production workloads while still bounding the worst case at a
/// level that fits comfortably in daemon RSS (the `<20 MB loaded`
/// target only applies to steady-state, not a one-shot `tempo` CLI
/// invocation that exits after the fetch).
const MAX_TRACE_BODY_BYTES: usize = 64 * 1024 * 1024;

// Timeouts for the search-then-fetch flow. Rationale
// and empirical numbers in `docs/design/06-INGESTION-AND-DAEMON.md`
// § "Tempo ingestion".
const SEARCH_TIMEOUT: Duration = Duration::from_secs(5);
const FETCH_TRACE_TIMEOUT: Duration = Duration::from_secs(30);

/// Fetch raw bytes from a Tempo endpoint with size limit and timeout.
///
/// Shared implementation behind `fetch_bytes` (protobuf) and `fetch_json`.
/// Builds the request, checks the HTTP status and reads the limited body,
/// all under one timeout. When `map_404` is true, 404 responses return
/// `TempoError::TraceNotFound` instead of the generic `HttpStatus`.
#[allow(clippy::too_many_arguments)]
async fn fetch_raw(
    client: &HttpClient,
    uri: hyper::Uri,
    accept: &'static str,
    max_bytes: usize,
    map_404: bool,
    timeout: Duration,
    auth: Option<&AuthHeader>,
    overrun_remedy: &'static str,
) -> Result<bytes::Bytes, TempoError> {
    let mut builder = hyper::Request::builder()
        .method(hyper::Method::GET)
        .uri(&uri)
        .header("Accept", accept)
        .header("User-Agent", "perf-sentinel");
    if let Some(auth) = auth {
        builder = builder.header(&auth.name, &auth.value);
    }
    let req = builder
        .body(http_body_util::Empty::<bytes::Bytes>::new())
        .map_err(|e| TempoError::Transport(e.to_string()))?;

    // One deadline for the headers and the body, as in `http_client` and the
    // Jaeger twin: a querier stalling mid-body must not hang the whole run.
    let exchange = async {
        let resp = client
            .request(req)
            .await
            .map_err(|e| TempoError::Transport(e.to_string()))?;

        let status = resp.status().as_u16();
        if map_404 && status == 404 {
            return Err(TempoError::TraceNotFound(http_client::redact_endpoint(
                &uri,
            )));
        }
        if status != 200 {
            // Include the redacted URL so operators pointing at a wrong Tempo
            // component (e.g. `tempo-querier` instead of `tempo-query-frontend`
            // in a microservices deployment) see which endpoint 404'd without
            // having to re-derive it from the CLI flags.
            return Err(TempoError::HttpStatus {
                status,
                url: http_client::redact_endpoint(&uri),
            });
        }

        let limited = http_body_util::Limited::new(resp.into_body(), max_bytes);
        http_body_util::BodyExt::collect(limited)
            .await
            .map(http_body_util::Collected::to_bytes)
            .map_err(|e| classify_body_error(&*e, max_bytes, overrun_remedy))
    };
    tokio::time::timeout(timeout, exchange)
        .await
        .map_err(|_| TempoError::Timeout)?
}

/// Tell a body that outgrew its cap apart from a transfer that broke for
/// any other reason. `Limited` boxes the overrun as a `LengthLimitError`,
/// so `Display` alone cannot separate the two.
fn classify_body_error(
    e: &(dyn std::error::Error + 'static),
    limit: usize,
    remedy: &'static str,
) -> TempoError {
    if http_client::is_body_limit_error(e) {
        return TempoError::BodyTooLarge { limit, remedy };
    }
    TempoError::BodyRead(format!("{e}"))
}

/// Fetch raw bytes from a Tempo endpoint (OTLP protobuf). 404 maps to
/// `TraceNotFound` for graceful handling in search+fetch flows.
async fn fetch_bytes(
    client: &HttpClient,
    uri: hyper::Uri,
    max_bytes: usize,
    auth: Option<&AuthHeader>,
) -> Result<bytes::Bytes, TempoError> {
    fetch_raw(
        client,
        uri,
        "application/protobuf",
        max_bytes,
        true,
        FETCH_TRACE_TIMEOUT,
        auth,
        crate::ingest::TRACE_OVERRUN_REMEDY,
    )
    .await
}

/// Fetch JSON from a Tempo endpoint.
async fn fetch_json(
    client: &HttpClient,
    uri: hyper::Uri,
    max_bytes: usize,
    auth: Option<&AuthHeader>,
) -> Result<String, TempoError> {
    let body = fetch_raw(
        client,
        uri,
        "application/json",
        max_bytes,
        false,
        SEARCH_TIMEOUT,
        auth,
        crate::ingest::SEARCH_OVERRUN_REMEDY,
    )
    .await?;
    String::from_utf8(body.to_vec()).map_err(|e| TempoError::BodyRead(e.to_string()))
}

// ---------------------------------------------------------------
// Core API functions
// ---------------------------------------------------------------

/// Refuses a service name that would add logfmt terms to Tempo's `tags` filter.
fn check_logfmt_service(service: &str) -> Result<(), TempoError> {
    let unsafe_char =
        |c: char| c.is_whitespace() || c.is_control() || matches!(c, '=' | '"' | '\\');
    if service.chars().any(unsafe_char) {
        return Err(TempoError::InvalidServiceName(service.to_string()));
    }
    Ok(())
}

/// Search Tempo for trace IDs matching a service name within a search window.
///
/// # Errors
///
/// Returns `TempoError::InvalidServiceName` or `TempoError::InvalidWindow`
/// before any request is issued when the service name carries logfmt
/// syntax or the window is empty or inverted, then `TempoError` on HTTP errors,
/// timeouts, or JSON parse failures.
pub async fn search_traces(
    client: &HttpClient,
    endpoint: &str,
    service: &str,
    window: SearchWindow,
    limit: usize,
    auth: Option<&AuthHeader>,
) -> Result<Vec<String>, TempoError> {
    // Tempo's search takes explicit bounds either way, so both window kinds
    // collapse to the same query here. It counts in whole seconds, so the
    // millisecond bounds round outwards: a window is never silently narrower
    // than what was asked for.
    let (start_ms, end_ms) = window.resolve()?;
    let start = start_ms / 1000;
    let end = end_ms.div_ceil(1000);

    check_logfmt_service(service)?;
    let encoded_service = percent_encode_query_value(service);
    let uri_str = format!(
        "{endpoint}/api/search?tags=service.name%3D{encoded_service}&start={start}&end={end}&limit={limit}"
    );
    let uri: hyper::Uri = uri_str
        .parse()
        .map_err(|_| TempoError::InvalidEndpoint(endpoint.to_string()))?;

    let json = fetch_json(client, uri, MAX_SEARCH_BODY_BYTES, auth).await?;

    let response: SearchResponse =
        serde_json::from_str(&json).map_err(|e| TempoError::JsonParse(e.to_string()))?;

    // The backend may answer more traces than asked, or one trace twice:
    // fetch each id once and never past `limit`.
    let mut seen = std::collections::HashSet::new();
    let ids: Vec<String> = response
        .traces
        .into_iter()
        .map(|t| t.trace_id)
        .filter(|id| seen.insert(id.clone()))
        .take(limit)
        .collect();
    if ids.is_empty() {
        return Err(TempoError::NoTracesFound);
    }

    Ok(ids)
}

/// Fetch a single trace from Tempo and convert to `SpanEvent`s.
///
/// Requests OTLP protobuf format and decodes via `prost::Message`.
///
/// # Errors
///
/// Returns `TempoError` on HTTP errors, timeouts, or protobuf decode failures.
pub async fn fetch_trace(
    client: &HttpClient,
    endpoint: &str,
    trace_id: &str,
    auth: Option<&AuthHeader>,
) -> Result<Vec<SpanEvent>, TempoError> {
    fetch_trace_with_grouping(client, endpoint, trace_id, auth, None)
        .await
        .map(|(events, _)| events)
}

async fn fetch_trace_with_grouping(
    client: &HttpClient,
    endpoint: &str,
    trace_id: &str,
    auth: Option<&AuthHeader>,
    grouping_attributes: Option<&[Arc<str>]>,
) -> Result<(Vec<SpanEvent>, u64), TempoError> {
    // Validate trace_id is hex-only (OTLP spec: hex-encoded 16/32 bytes).
    if !trace_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(TempoError::InvalidEndpoint(format!(
            "trace ID '{trace_id}' contains non-hex characters"
        )));
    }
    let uri_str = format!("{endpoint}/api/traces/{trace_id}");
    let uri: hyper::Uri = uri_str
        .parse()
        .map_err(|_| TempoError::InvalidEndpoint(endpoint.to_string()))?;

    let body = fetch_bytes(client, uri, MAX_TRACE_BODY_BYTES, auth).await?;

    let mut request = ExportTraceServiceRequest::decode(body)
        .map_err(|e| TempoError::ProtobufDecode(e.to_string()))?;
    super::otlp::join_resource_blocks(&mut request);

    let (events, stats) = convert_otlp_request_counted_with_grouping(&request, grouping_attributes);
    Ok((events, stats.received))
}

/// Summary bucket of a `TraceNotFound` fetch, the one failure that does not
/// point at a failing backend.
const NOT_FOUND: &str = "not_found";

/// Classify a per-trace fetch failure into a short category tag used for the
/// aggregate summary counts. Returning `&'static str` keeps the hashmap key
/// allocation-free. `TraceNotFound` is handled separately by the caller
/// because it carries its own category and severity.
fn classify_fetch_error(error: &TempoError) -> &'static str {
    match error {
        TempoError::Timeout => "timeout",
        TempoError::Transport(_) => "transport",
        TempoError::HttpStatus { .. } => "http_status",
        TempoError::ProtobufDecode(_) => "protobuf_decode",
        TempoError::BodyRead(_) => "body_read",
        TempoError::BodyTooLarge { .. } => "body_too_large",
        TempoError::JsonParse(_) => "json_parse",
        _ => "other",
    }
}

/// Emit the end-of-loop aggregate summary for a parallel Tempo fetch.
///
/// Picks the severity based on the mix of failures seen:
/// - nothing logged when `fail_counts` is empty and the run was not
///   interrupted (the ambient `info!` lines from `search_traces` and the
///   per-trace `debug!` lines already describe the run)
/// - `warn` when the only failures are `TraceNotFound` skips (an expected
///   occasional condition: a trace rolled out of Tempo's retention between
///   the search and the fetch)
/// - `error` when any hard failure (timeout, transport, HTTP 5xx, decode,
///   panic) occurred
/// - an additional `warn` line on Ctrl-C so the operator sees explicitly
///   that the report is based on partial results
fn emit_fetch_summary(
    fail_counts: &std::collections::HashMap<&'static str, usize>,
    total_attempted: usize,
    interrupted: bool,
    collected_events: usize,
) {
    if !fail_counts.is_empty() {
        let total_failures: usize = fail_counts.values().sum();
        let only_not_found = fail_counts.keys().all(|k| *k == NOT_FOUND);
        if only_not_found {
            tracing::warn!(
                total_failures,
                total_attempted,
                counts = ?fail_counts,
                "Tempo fetch completed with skipped traces"
            );
        } else {
            tracing::error!(
                total_failures,
                total_attempted,
                counts = ?fail_counts,
                "Tempo fetch completed with failures"
            );
        }
    }

    if interrupted {
        tracing::warn!(
            collected = collected_events,
            total_attempted,
            "Tempo fetch interrupted by Ctrl-C, proceeding with partial results"
        );
    }
}

/// What a Tempo run collected, and how many of its traces it could not read.
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct TempoIngest {
    pub events: Vec<SpanEvent>,
    /// Traces the run set out to read.
    pub attempted: usize,
    /// Reads that failed, 404s aside.
    pub failed: usize,
    /// Reads that answered 404: traces gone from retention since the search.
    pub not_found: usize,
    /// Reads a shutdown signal cancelled before they finished.
    pub cancelled: usize,
}

impl TempoIngest {
    /// The caveat a report over these events must carry, or `None` when every
    /// trace was read. Counters only, so [`Warning::new`] applies.
    #[must_use]
    pub fn partial_warning(&self) -> Option<Warning> {
        let (attempted, failed, not_found) = (self.attempted, self.failed, self.not_found);
        let cancelled = self.cancelled;
        let message = match (failed, not_found) {
            _ if cancelled > 0 => format!(
                "A shutdown signal cancelled {cancelled} of {attempted} trace reads before they \
                 finished ({failed} failed, {not_found} were gone from Tempo), so this report \
                 only covers the traces that answered."
            ),
            (0, 0) => return None,
            (0, _) => format!(
                "{not_found} of {attempted} traces were gone from Tempo by the time they were \
                 read, so this report only covers the others."
            ),
            (_, 0) => format!(
                "{failed} of {attempted} trace reads failed, so this report only covers the \
                 traces that answered. If Tempo is running out of memory, lower \
                 `--fetch-concurrency`."
            ),
            _ => format!(
                "{failed} of {attempted} trace reads failed and {not_found} more traces were \
                 gone from Tempo, so this report only covers the traces that answered. If \
                 Tempo is running out of memory, lower `--fetch-concurrency`."
            ),
        };
        Some(Warning::new(PARTIAL_FETCH, message))
    }
}

/// Ingest traces from Tempo: either a single trace by ID or a search-then-fetch flow.
///
/// # Errors
///
/// Returns `TempoError` on API failures.
pub async fn ingest_from_tempo(
    endpoint: &str,
    service: Option<&str>,
    trace_id: Option<&str>,
    window: SearchWindow,
    max_traces: usize,
    auth_header: Option<&str>,
) -> Result<Vec<SpanEvent>, TempoError> {
    ingest_from_tempo_impl(
        endpoint,
        service,
        trace_id,
        window,
        max_traces,
        auth_header,
        None,
        DEFAULT_FETCH_CONCURRENCY,
    )
    .await
    .map(|ingest| ingest.events)
}

/// Ingest traces using the operator-configured grouping attributes.
///
/// `fetch_concurrency` caps the trace bodies fetched at once, clamped to
/// `1..=MAX_FETCH_CONCURRENCY`.
///
/// # Errors
///
/// Returns `TempoError` on API failures.
#[allow(clippy::too_many_arguments)]
pub async fn ingest_from_tempo_with_grouping(
    endpoint: &str,
    service: Option<&str>,
    trace_id: Option<&str>,
    window: SearchWindow,
    max_traces: usize,
    auth_header: Option<&str>,
    grouping_attributes: Vec<Arc<str>>,
    fetch_concurrency: usize,
) -> Result<Vec<SpanEvent>, TempoError> {
    ingest_from_tempo_counted(
        endpoint,
        service,
        trace_id,
        window,
        max_traces,
        auth_header,
        grouping_attributes,
        fetch_concurrency,
    )
    .await
    .map(|ingest| ingest.events)
}

/// [`ingest_from_tempo_with_grouping`], with the count of traces it could not
/// read, for a caller whose report must say so.
///
/// # Errors
///
/// Returns `TempoError` on API failures.
#[allow(clippy::too_many_arguments)]
pub async fn ingest_from_tempo_counted(
    endpoint: &str,
    service: Option<&str>,
    trace_id: Option<&str>,
    window: SearchWindow,
    max_traces: usize,
    auth_header: Option<&str>,
    grouping_attributes: Vec<Arc<str>>,
    fetch_concurrency: usize,
) -> Result<TempoIngest, TempoError> {
    ingest_from_tempo_impl(
        endpoint,
        service,
        trace_id,
        window,
        max_traces,
        auth_header,
        Some(grouping_attributes.into()),
        fetch_concurrency,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn ingest_from_tempo_impl(
    endpoint: &str,
    service: Option<&str>,
    trace_id: Option<&str>,
    window: SearchWindow,
    max_traces: usize,
    auth_header: Option<&str>,
    grouping_attributes: Option<Arc<[Arc<str>]>>,
    fetch_concurrency: usize,
) -> Result<TempoIngest, TempoError> {
    // Endpoint validation (http(s) scheme, no credentials in the
    // authority) lives in `crate::ingest::url_enc` and is shared with
    // `jaeger_query`. We wrap the `&'static str` into the local
    // error variant so callers keep a single error type.
    validate_http_endpoint(endpoint)
        .map_err(|msg| TempoError::InvalidEndpoint(format!("{msg}, got '{endpoint}'")))?;

    // Parse the optional auth header once, clone it into each fetch
    // task. AuthHeader marks its value as `sensitive`, so hyper never
    // prints it in debug output or HPACK tables.
    let parsed_auth = auth_header
        .map(AuthHeader::parse)
        .transpose()
        .map_err(|msg| TempoError::InvalidAuthHeader(msg.to_string()))?;
    if let Some(auth) = parsed_auth.as_ref() {
        tracing::info!(header_name = %auth.name, "Using auth header for Tempo requests");
        if endpoint.starts_with("http://") {
            tracing::warn!(
                "Sending auth header over cleartext HTTP, prefer https:// to avoid credential leak"
            );
        }
    }

    let client = http_client::build_client();

    if let Some(tid) = trace_id {
        tracing::info!(trace_id = tid, "Fetching single trace from Tempo");
        return fetch_single_trace(
            &client,
            endpoint,
            tid,
            parsed_auth.as_ref(),
            grouping_attributes.as_deref(),
        )
        .await
        .map(|events| TempoIngest {
            events,
            attempted: 1,
            ..TempoIngest::default()
        });
    }

    let svc = service.ok_or_else(|| {
        TempoError::InvalidEndpoint("either --trace-id or --service is required".to_string())
    })?;

    tracing::info!(
        service = svc,
        ?window,
        max_traces,
        "Searching Tempo for traces"
    );

    let trace_ids = search_traces(
        &client,
        endpoint,
        svc,
        window,
        max_traces,
        parsed_auth.as_ref(),
    )
    .await?;
    let total = trace_ids.len();
    tracing::info!(count = total, "Found traces, fetching...");

    // Parallelize per-trace fetches via a `JoinSet`, capped at
    // `fetch_concurrency` in-flight requests to avoid flooding Tempo's
    // query-frontend. Each fetch by ID costs the querier memory, so a
    // small querier needs a lower cap than the default. Mirrors the pattern used by
    // `score::cloud_energy::scraper` for per-service Prometheus CPU queries.
    // The hyper client holds an `Arc` internally, so `.clone()` is cheap.
    // The endpoint and the parsed auth header are cloned per task so
    // each owned future is `'static` as required by `spawn`.
    let semaphore = Arc::new(tokio::sync::Semaphore::new(
        fetch_concurrency.clamp(1, MAX_FETCH_CONCURRENCY),
    ));
    let mut set: tokio::task::JoinSet<FetchOutcome> = tokio::task::JoinSet::new();
    for tid in trace_ids {
        let client_clone = client.clone();
        let endpoint_owned = endpoint.to_string();
        let auth_clone = parsed_auth.clone();
        let grouping_clone = grouping_attributes.clone();
        let sem = Arc::clone(&semaphore);
        set.spawn(async move {
            let Ok(_permit) = sem.acquire_owned().await else {
                return (
                    tid,
                    Err(TempoError::Transport("semaphore closed".to_string())),
                );
            };
            let result = fetch_trace_with_grouping(
                &client_clone,
                &endpoint_owned,
                &tid,
                auth_clone.as_ref(),
                grouping_clone.as_deref(),
            )
            .await;
            (tid, result)
        });
    }

    let drained = drain_fetch_set(set, total).await;
    emit_fetch_summary(
        &drained.fail_counts,
        total,
        drained.interrupted,
        drained.events.len(),
    );

    if drained.events.is_empty() {
        return Err(empty_run_error(&drained, total));
    }

    let (failed, not_found) = drained.failed_and_not_found();
    Ok(TempoIngest {
        events: drained.events,
        attempted: total,
        failed,
        not_found,
        cancelled: drained.cancelled,
    })
}

/// Why a search-then-fetch run collected no event.
fn empty_run_error(drained: &FetchLoopOutcome, total: usize) -> TempoError {
    // Differentiate "Tempo returned nothing and we were not interrupted"
    // (an empty result) from "the user Ctrl-C'd before anything
    // completed" (operator action, not a data condition). Surfacing a
    // generic `NoTracesFound` in the interrupted case would be
    // misleading, especially in a CI quality-gate context where it
    // maps to a hard failure.
    if drained.interrupted {
        return TempoError::Interrupted;
    }
    let (failed, not_found) = drained.failed_and_not_found();
    let failures = failed + not_found;
    // A failing backend outweighs what the traces that did answer say: one
    // span-less trace among 99 failures must not blame the instrumentation,
    // nor one empty answer read as an empty search. 404s are traces gone from
    // retention, not a failing backend.
    if failed > total.saturating_sub(failures) {
        return TempoError::FetchesFailed { traces: total };
    }
    // Keyed on the spans Tempo returned: a batch whose traces came back empty
    // is not an instrumentation problem and must not read like one.
    if drained.received > 0 {
        return TempoError::NoConvertibleSpans {
            traces: total.saturating_sub(failures).max(1),
        };
    }
    TempoError::NoTracesFound
}

/// The `--trace-id` path. An empty result is split here, never inside
/// `fetch_trace`, whose empty batches the search loop legitimately folds.
async fn fetch_single_trace(
    client: &HttpClient,
    endpoint: &str,
    trace_id: &str,
    auth: Option<&AuthHeader>,
    grouping_attributes: Option<&[Arc<str>]>,
) -> Result<Vec<SpanEvent>, TempoError> {
    let (events, received) =
        fetch_trace_with_grouping(client, endpoint, trace_id, auth, grouping_attributes).await?;
    if events.is_empty() {
        return Err(if received > 0 {
            TempoError::NoConvertibleSpans { traces: 1 }
        } else {
            TempoError::NoTracesFound
        });
    }
    Ok(events)
}

/// One fetch outcome: the converted events plus the spans Tempo returned,
/// keyed by trace id for the progress log.
type FetchOutcome = (String, Result<(Vec<SpanEvent>, u64), TempoError>);

/// Aggregate result of draining the per-trace fetch `JoinSet`.
struct FetchLoopOutcome {
    events: Vec<SpanEvent>,
    /// Spans Tempo returned, so an empty trace is not reported as
    /// a trace whose spans all filtered out.
    received: u64,
    fail_counts: std::collections::HashMap<&'static str, usize>,
    interrupted: bool,
    /// Tasks the shutdown branch aborted before they finished.
    cancelled: usize,
}

impl FetchLoopOutcome {
    /// Reads that failed, 404s aside, then reads that answered 404.
    fn failed_and_not_found(&self) -> (usize, usize) {
        let failures: usize = self.fail_counts.values().sum();
        let not_found = self.fail_counts.get(NOT_FOUND).copied().unwrap_or(0);
        (failures - not_found, not_found)
    }
}

/// Drive the per-trace fetch `JoinSet` to completion, handle shutdown
/// signals (SIGINT, plus SIGTERM on Unix), and aggregate failure counts for
/// the summary emitted by the caller. Design rationale in
/// `docs/design/06-INGESTION-AND-DAEMON.md` § "Tempo ingestion".
///
/// Intended for one-shot CLI use. Calling it from a long-running component
/// that already owns a shutdown-signal handler is not buggy but will fire
/// two cleanups on the same signal. Revisit before reusing.
async fn drain_fetch_set(
    mut set: tokio::task::JoinSet<FetchOutcome>,
    total: usize,
) -> FetchLoopOutcome {
    let shutdown = crate::shutdown::shutdown_signal();
    tokio::pin!(shutdown);

    let mut events = Vec::new();
    let mut received: u64 = 0;
    let mut done: usize = 0;
    let mut fail_counts: std::collections::HashMap<&'static str, usize> =
        std::collections::HashMap::new();
    let mut interrupted = false;
    let mut cancelled: usize = 0;

    loop {
        tokio::select! {
            // `biased` checks the shutdown branch first so a pending signal
            // is not starved by a flood of task completions.
            biased;
            () = &mut shutdown, if !interrupted => {
                tracing::warn!(
                    completed = done,
                    pending = set.len(),
                    "Received shutdown signal, aborting in-flight Tempo fetches"
                );
                set.abort_all();
                interrupted = true;
            }
            maybe_result = set.join_next() => {
                match maybe_result {
                    None => break,
                    Some(Ok((tid, Ok((batch, batch_received))))) => {
                        done += 1;
                        received = received.saturating_add(batch_received);
                        tracing::debug!(
                            trace_id = %tid,
                            events = batch.len(),
                            spans_received = batch_received,
                            progress = format!("{done}/{total}"),
                            "Fetched trace"
                        );
                        events.extend(batch);
                    }
                    Some(Ok((tid, Err(TempoError::TraceNotFound(_))))) => {
                        done += 1;
                        *fail_counts.entry(NOT_FOUND).or_insert(0) += 1;
                        tracing::debug!(trace_id = %tid, "Trace not found, skipping");
                    }
                    Some(Ok((tid, Err(e)))) => {
                        done += 1;
                        *fail_counts.entry(classify_fetch_error(&e)).or_insert(0) += 1;
                        tracing::debug!(
                            trace_id = %tid,
                            error = %e,
                            "Failed to fetch trace, skipping"
                        );
                    }
                    Some(Err(e)) if e.is_cancelled() => {
                        // Aborted after Ctrl-C. The shutdown branch above
                        // already emitted the user-facing warn.
                        cancelled += 1;
                    }
                    Some(Err(e)) => {
                        done += 1;
                        *fail_counts.entry("task_panic").or_insert(0) += 1;
                        tracing::error!(error = %e, "Trace fetch task panicked");
                    }
                }
            }
        }
    }

    FetchLoopOutcome {
        events,
        received,
        fail_counts,
        interrupted,
        cancelled,
    }
}

// ---------------------------------------------------------------
// Tests
// ---------------------------------------------------------------

#[cfg(test)]
mod tests;
