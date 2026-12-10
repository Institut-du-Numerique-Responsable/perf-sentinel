//! Ingestion stage: reads raw events from various sources.

#[cfg(any(feature = "daemon", feature = "tempo", feature = "jaeger-query"))]
pub mod auth_header;
pub mod jaeger;
#[cfg(feature = "jaeger-query")]
pub mod jaeger_query;
pub mod json;
#[cfg(any(feature = "tempo", feature = "jaeger-query"))]
pub mod lookback;
pub mod mysql_stat;
pub mod otlp;
pub mod pg_stat;
#[cfg(any(feature = "daemon", feature = "tempo"))]
pub(crate) mod prometheus_scrape;
#[cfg(feature = "tempo")]
pub mod tempo;
#[cfg(any(feature = "tempo", feature = "jaeger-query"))]
pub(crate) mod url_enc;
pub mod zipkin;

use crate::event::SpanEvent;

/// Upper bound on `--max-traces` for the backend-query subcommands,
/// tempo and jaeger-query alike. Not a backend limit: it is the largest
/// search either client is sized to read back, and it lives here, off
/// every feature gate, so both clap declarations name the same number.
pub const MAX_SEARCH_TRACES: usize = 10_000;

/// Overrun remedies for [`MAX_SEARCH_TRACES`]-bounded clients, written
/// once: the search body shrinks with the flag, a single trace does not.
///
/// Gated with the two clients that read them, unlike `MAX_SEARCH_TRACES`
/// above, which the clap declarations name whether or not either feature is
/// on. Ungated they are dead code in the default core build, which is the one
/// CI checks for crates.io parity.
#[cfg(any(feature = "tempo", feature = "jaeger-query"))]
pub(crate) const SEARCH_OVERRUN_REMEDY: &str = "lower --max-traces";
#[cfg(any(feature = "tempo", feature = "jaeger-query"))]
pub(crate) const TRACE_OVERRUN_REMEDY: &str =
    "this single trace is larger than the cap, --max-traces cannot shrink it";

/// Give route templates the canonical path shape used by findings.
///
/// Some instrumentations emit `http.route` without its leading slash. Keep
/// legacy method-prefixed routes and full URLs intact. URL-like fallback
/// attributes are handled separately by each ingest adapter.
pub(crate) fn canonical_http_route(route: &str) -> String {
    if route.is_empty()
        || route.starts_with('/')
        || route.contains("://")
        || route.chars().any(char::is_whitespace)
    {
        route.to_string()
    } else {
        format!("/{route}")
    }
}

/// Resolve an `http.route`, preferring `url.path` only when the route is a
/// framework name rather than a path. A slash anywhere keeps slashless path
/// templates (for example Django's `api/orders/{id}`) authoritative.
pub(crate) fn http_route_endpoint(
    route: Option<&str>,
    url_path: Option<&str>,
    allow_url_path: bool,
) -> Option<String> {
    let route = route.filter(|route| !route.trim().is_empty())?;
    if allow_url_path
        && !route.contains('/')
        && let Some(path) = url_path.filter(|path| !path.trim().is_empty())
    {
        return Some(crate::event::raw_url_endpoint(path));
    }
    Some(canonical_http_route(route))
}

/// A URL template or Micrometer Observation `uri` tag that names a path.
/// The test on the leading `/` turns away a blank value, Micrometer's `none`
/// (a client call built without a template) and its server placeholders
/// `UNKNOWN`, `NOT_FOUND`, `REDIRECTION` and `root`.
fn path_template(value: Option<&str>) -> Option<&str> {
    value.filter(|v| v.starts_with('/'))
}

/// URL template of an outbound HTTP call: the `OTel` `url.template`, then
/// the Micrometer `uri` tag. Read only on a span already classified as an
/// outbound call through its URL, like the Micrometer `method` and `status`.
pub(crate) fn outbound_url_template(
    url_template: Option<&str>,
    micrometer_uri: Option<&str>,
) -> Option<std::sync::Arc<str>> {
    path_template(url_template)
        .or_else(|| path_template(micrometer_uri))
        .map(std::sync::Arc::from)
}

/// Inbound route a Micrometer server span carries in its `uri` tag. The
/// caller reads it on SERVER and kind-unspecified spans only: on a CLIENT
/// span the tag is the callee's path. Masked like a raw URL, since other
/// instrumentations (tower-http's `TraceLayer`) put the request URI there.
pub(crate) fn micrometer_route_endpoint(micrometer_uri: Option<&str>) -> Option<String> {
    path_template(micrometer_uri).map(crate::event::raw_url_endpoint)
}

/// `db.system` values for datastores whose `db.statement` is not
/// relational SQL and would be mangled by the SQL tokenizer (cache,
/// document, wide-column, graph, search, time-series stores).
///
/// A denylist: only values we are confident are non-SQL are listed, so an
/// unknown or absent `db.system` always stays SQL and no SQL engine
/// (postgresql, mysql, mssql, oracle, clickhouse, ...) is ever dropped by
/// mistake.
const NON_SQL_DB_SYSTEMS: &[&str] = &[
    "redis",
    "memcached",
    "mongodb",
    "cassandra",
    "dynamodb",
    "couchbase",
    "couchdb",
    "elasticsearch",
    "opensearch",
    "neo4j",
    "hbase",
    "geode",
    "influxdb",
];

/// What the tag-based gates (Jaeger, Zipkin) can classify a span as.
///
/// Narrower than [`EventType`]: those gates admit a span on `db.statement`
/// or on an HTTP target, never on `messaging.system`. Matching on this
/// instead of `EventType` makes adding a third case a compile error in every
/// downstream match, rather than a publish silently inheriting the HTTP arm
/// and being labelled `GET`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TagIoKind {
    Sql,
    HttpOut,
}

impl TagIoKind {
    pub(crate) const fn event_type(self) -> crate::event::EventType {
        match self {
            Self::Sql => crate::event::EventType::Sql,
            Self::HttpOut => crate::event::EventType::HttpOut,
        }
    }
}

/// True when `db.system` names a known non-SQL datastore. Such spans
/// carry a `db.statement` that is not SQL, so they are dropped at
/// ingestion rather than fed to the SQL tokenizer (perf-sentinel does
/// not model non-SQL datastores). Case-insensitive, no allocation.
#[must_use]
pub(crate) fn is_non_sql_db_system(system: &str) -> bool {
    NON_SQL_DB_SYSTEMS
        .iter()
        .any(|s| system.eq_ignore_ascii_case(s))
}

/// Relational SQL systems perf-sentinel tokenizes. The dd-trace resource
/// fallback fires only for these, so an unrecognized `db.type` never has its
/// command string fed to the SQL tokenizer (fail closed against phantom SQL
/// findings and PII leakage from cache or document keys).
const SQL_DB_SYSTEMS: &[&str] = &[
    "postgresql",
    "mysql",
    "mariadb",
    "mssql",
    "oracle",
    "db2",
    "sqlite",
    "h2",
    "hsqldb",
    "derby",
    "cockroachdb",
    "clickhouse",
    "spanner",
    "redshift",
    "snowflake",
    "bigquery",
    "trino",
    "presto",
    "vertica",
    "teradata",
    "hive",
    "sql",
];

/// True when `system` names a relational SQL datastore. Case-insensitive.
#[must_use]
pub(crate) fn is_sql_db_system(system: &str) -> bool {
    SQL_DB_SYSTEMS
        .iter()
        .any(|s| system.eq_ignore_ascii_case(s))
}

/// One canonical token per database engine, so every ingestion path labels and
/// gates the same engine identically regardless of which vocabulary the upstream
/// used: dd-trace `db.type`, the stable `OTel` 1.27+ `db.system.name` (often
/// namespaced, e.g. `aws.dynamodb`), or the older experimental `db.system`.
/// Unknown values pass through unchanged.
#[must_use]
pub(crate) fn canonical_db_system(system: &str) -> &str {
    const ALIASES: &[(&str, &str)] = &[
        ("postgres", "postgresql"),
        ("sqlserver", "mssql"),
        ("sql server", "mssql"),
        ("microsoft.sql_server", "mssql"),
        ("oracle.db", "oracle"),
        ("ibm.db2", "db2"),
        ("gcp.spanner", "spanner"),
        ("aws.redshift", "redshift"),
        ("aws.dynamodb", "dynamodb"),
    ];
    for &(alias, canonical) in ALIASES {
        if system.eq_ignore_ascii_case(alias) {
            return canonical;
        }
    }
    system
}

/// Line the twin candidates of one query template up into rows, one row per
/// real execution.
///
/// `lanes` holds one `(start, id)` list per instrumentation scope, each sorted
/// by start. The longest lane has an entry for every execution and anchors
/// the rows. Each other lane hands its entries, in order, to the
/// nearest-starting anchor still free, so lanes of equal length pair index by
/// index and a lone late twin finds the execution it belongs to.
pub(crate) fn twin_rows(lanes: &[Vec<(u64, usize)>]) -> Vec<Vec<usize>> {
    let Some(anchor_lane) =
        (0..lanes.len()).max_by_key(|&lane| (lanes[lane].len(), std::cmp::Reverse(lane)))
    else {
        return Vec::new();
    };
    let anchors = &lanes[anchor_lane];
    let mut rows: Vec<Vec<usize>> = anchors.iter().map(|&(_, id)| vec![id]).collect();
    for lane in lanes
        .iter()
        .enumerate()
        .filter(|&(index, _)| index != anchor_lane)
        .map(|(_, lane)| lane)
    {
        let mut free = 0;
        for (placed, &(start, id)) in lane.iter().enumerate() {
            // The entries still to place each need an anchor after this one.
            let open = &anchors[free..=anchors.len() - (lane.len() - placed)];
            let row = free + nearest_start(open, start);
            rows[row].push(id);
            free = row + 1;
        }
    }
    rows
}

/// Index of the entry of `sorted` that starts nearest `start`: the earlier
/// one on a tie, the first one among equal starts. A binary search, so
/// anchors sharing a start do not hide a nearer one and a crafted request
/// cannot make the pairing quadratic. `sorted` is not empty.
fn nearest_start(sorted: &[(u64, usize)], start: u64) -> usize {
    let after = sorted.partition_point(|&(anchor, _)| anchor < start);
    let nearest = match (after.checked_sub(1), sorted.get(after)) {
        (Some(before), Some(&(next, _)))
            if next.abs_diff(start) < sorted[before].0.abs_diff(start) =>
        {
            after
        }
        (Some(before), _) => before,
        (None, _) => after,
    };
    sorted.partition_point(|&(anchor, _)| anchor < sorted[nearest].0)
}

/// Maximum parent hops for any ancestor walk, shared by the OTLP, Jaeger and
/// Zipkin paths. Java auto-instrumented stacks chain up to 8 layers (HTTP
/// server, Filter, `DispatcherServlet`, Controller, Service, Repository,
/// Hibernate, JDBC).
pub(crate) const ANCESTOR_WALK_MAX_DEPTH: usize = 8;

/// Qualification separators across the languages `code.*` covers: `.` (Java,
/// Python), `\` (PHP), `::` (Rust, C++), `#` (Ruby, javadoc).
const CODE_FRAME_SEPARATORS: [char; 4] = ['.', '\\', ':', '#'];

/// Namespace half of a fully-qualified `code.function.name`, shared by the
/// OTLP, Jaeger and Zipkin paths so they derive it identically.
///
/// The `\` fallback fires only when no `.` is present: PHP namespaces
/// (`Doctrine\DBAL\Driver\Connection::query`) carry no dot, dot-based
/// languages always do, and Rust `::`-only names have neither, so other
/// languages are unchanged.
#[must_use]
pub(crate) fn namespace_from_qualified_name(fq: &str) -> Option<&str> {
    fq.rsplit_once('.')
        .or_else(|| fq.rsplit_once('\\'))
        .map(|(ns, _)| ns)
}

/// `namespace` joined to `function` with [`frame_separator`], or `function`
/// alone when it already carries the namespace: stable `code.function.name`
/// is qualified and the namespace was derived from it, so joining the two
/// would repeat the prefix. Shared by the endpoint fallback and
/// [`crate::event::CodeLocation::display_string`].
#[must_use]
pub(crate) fn join_code_frame(namespace: &str, function: &str) -> String {
    let carries = function
        .strip_prefix(namespace)
        .is_some_and(|rest| rest.starts_with(CODE_FRAME_SEPARATORS));
    if carries {
        function.to_string()
    } else {
        format!("{namespace}{}{function}", frame_separator(namespace))
    }
}

/// Reject what must not become an endpoint: blanks, and control characters,
/// which `sanitize_span_event` already drops from the `code_*` fields and
/// which `source.endpoint` does not filter on its own.
fn usable_code_frame_part(s: &str) -> Option<&str> {
    let s = s.trim();
    (!s.is_empty() && !s.contains(char::is_control)).then_some(s)
}

/// Framework namespaces that never name an origin: on PHP the outermost
/// `code.*` frame is the framework's HTTP kernel, which collides in the ack
/// signature as `"unknown"` does while looking resolved. Prefix match.
const FRAMEWORK_FRAME_PREFIXES: &[&str] = &[
    // PHP (lab-observed on symfony-svc, laravel-svc and the OTel demo)
    "Symfony\\",
    "Illuminate\\",
    "Laravel\\",
    "Doctrine\\",
    "Slim\\",
    "DI\\",
    "PDO::",
    "PDOStatement::",
    // Java servlet containers and DI/ORM infrastructure
    "org.springframework.",
    "org.apache.",
    "org.hibernate.",
    "org.eclipse.",
    "jakarta.",
    "javax.",
    "java.",
    "io.quarkus.",
    "io.vertx.",
    "io.helidon.",
    "io.netty.",
    "com.zaxxer.",
    // Ruby framework internals
    "ActiveRecord::",
    "ActionController::",
    "ActiveSupport::",
    "Rack::",
];

/// Endpoint fallback for entry points carrying no HTTP attribute: scheduled
/// jobs, message consumers. Without it they all report `"unknown"`, which
/// names no origin and collides in the ack signature.
///
/// `None` when the frame is unusable, is a bare function name, or belongs to
/// a framework kernel ([`FRAMEWORK_FRAME_PREFIXES`]): all collide like
/// `"unknown"`. `#` becomes `.` and `?`/`@` frames are rejected, because
/// `strip_endpoint_secrets` would truncate them into a colliding spelling.
#[must_use]
pub(crate) fn code_frame_endpoint(
    namespace: Option<&str>,
    function: Option<&str>,
) -> Option<String> {
    let frame = match (
        // Spring writes `ANONYMOUS` for a class with no canonical name.
        namespace
            .and_then(usable_code_frame_part)
            .filter(|ns| *ns != "ANONYMOUS"),
        function.and_then(usable_code_frame_part),
    ) {
        // The legacy pair and the stable name spell one origin the same way.
        (Some(ns), Some(f)) => join_code_frame(ns, f),
        (Some(ns), None) => ns.to_string(),
        (None, Some(f)) if f.contains(CODE_FRAME_SEPARATORS) => f.to_string(),
        _ => return None,
    };
    if FRAMEWORK_FRAME_PREFIXES
        .iter()
        .any(|p| frame.starts_with(p))
    {
        return None;
    }
    let frame = if frame.contains('#') {
        frame.replace('#', ".")
    } else {
        frame
    };
    (!frame.contains(['?', '@'])).then_some(frame)
}

/// Separator that attaches a function to this namespace: `::` for PHP and
/// Rust/C++, `.` otherwise. PHP qualifies namespaces with `\` but attaches
/// methods with `::` (`Slim\App::handle`), so a `\` namespace joins with `::`.
fn frame_separator(namespace: &str) -> &'static str {
    if namespace.contains('\\') || namespace.contains("::") {
        "::"
    } else {
        "."
    }
}

/// Resolve the configured grouping attributes against one span, in config
/// order, skipping the absent ones. `keys` empty means the caller never
/// configured any and the built-in default applies. An explicitly empty
/// `[detection] grouping_attributes` turns grouping off instead.
///
/// `lookup` is the per-format attribute reader (OTLP resource + span
/// attributes, Jaeger process + span tags, Zipkin span tags).
pub(crate) fn collect_grouping(
    keys: Option<&[std::sync::Arc<str>]>,
    lookup: impl Fn(&str) -> Option<std::sync::Arc<str>>,
) -> Vec<crate::event::GroupingAttribute> {
    let mut out = Vec::new();
    match keys {
        Some(keys) => {
            for key in keys {
                if let Some(value) = lookup(key) {
                    out.push(crate::event::GroupingAttribute {
                        key: std::sync::Arc::clone(key),
                        value,
                    });
                }
            }
        }
        None => {
            for key in crate::config::DEFAULT_GROUPING_ATTRIBUTES {
                if let Some(value) = lookup(key) {
                    out.push(crate::event::GroupingAttribute {
                        key: std::sync::Arc::from(key),
                        value,
                    });
                }
            }
        }
    }
    out
}

/// Trait for event ingestion sources.
pub trait IngestSource {
    /// Error type for this source.
    type Error: std::error::Error;

    /// Ingest events from the source and return them.
    ///
    /// # Errors
    ///
    /// Returns an error if the raw input cannot be parsed or exceeds size limits.
    fn ingest(&self, raw: &[u8]) -> Result<Vec<SpanEvent>, Self::Error>;
}

/// Server-generated queue names, `amq.gen-<random>` from the broker and
/// `spring.gen-<random>` from Spring AMQP's `AnonymousQueue`: a new name per
/// declaration, so as an endpoint one would mint one signature per consumer
/// restart rather than name an origin.
const GENERATED_DESTINATION_PREFIXES: &[&str] = &["amq.gen-", "spring.gen-"];

/// Spring template and listener keys and the broker each names, for a span
/// without `messaging.system`, which Spring Pulsar and Spring AMQP never set.
const SPRING_BROKER_KEYS: [(&str, &str); 6] = [
    ("spring.kafka.template.name", "kafka"),
    ("spring.kafka.listener.id", "kafka"),
    ("spring.pulsar.template.name", "pulsar"),
    ("spring.pulsar.listener.id", "pulsar"),
    ("spring.rabbit.template.name", "rabbitmq"),
    ("spring.rabbit.listener.id", "rabbitmq"),
];

/// Producer operations a publish span name carries next to its destination.
pub(crate) const PRODUCER_OPERATIONS: [&str; 3] = ["send", "publish", "create"];

/// Consumer operations a delivery span name carries next to its destination.
const CONSUMER_OPERATIONS: [&str; 3] = ["receive", "process", "deliver"];

/// What attribute keys say about a messaging span without `messaging.system`,
/// noted key by key during each format's attribute pass.
#[derive(Clone, Copy, Default)]
pub(crate) struct MessagingHints {
    spring_broker: Option<&'static str>,
    /// A `spring.integration.*` key (in-process channel) or an `smtp.*` key
    /// (Micrometer mail send): no broker on either side of such a span.
    pub(crate) not_a_broker: bool,
}

impl MessagingHints {
    pub(crate) fn note(&mut self, key: &str) {
        if key.starts_with("spring.integration.") || key.starts_with("smtp.") {
            self.not_a_broker = true;
        } else if key.starts_with("spring.")
            && let Some(&(_, broker)) = SPRING_BROKER_KEYS.iter().find(|(k, _)| *k == key)
        {
            self.spring_broker = Some(broker);
        }
    }

    pub(crate) fn from_keys<'k>(keys: impl IntoIterator<Item = &'k str>) -> Self {
        let mut hints = Self::default();
        keys.into_iter().for_each(|key| hints.note(key));
        hints
    }

    /// The broker a Spring template or listener key names, else
    /// `peer.service = RabbitMQ` as Spring AMQP sets it.
    pub(crate) fn broker(self, peer_service: Option<&str>) -> Option<&'static str> {
        self.spring_broker.or_else(|| {
            peer_service
                .filter(|s| s.eq_ignore_ascii_case("RabbitMQ"))
                .map(|_| "rabbitmq")
        })
    }
}

/// Destination in a span name, one of `operations` removed: trailing as
/// Micrometer writes it (`orders send`), else leading as semconv 1.27+ does.
pub(crate) fn destination_from_span_name<'a>(
    span_name: &'a str,
    operations: &[&str],
) -> Option<&'a str> {
    let name = span_name.trim();
    let is_operation = |word: &str| operations.iter().any(|op| word.eq_ignore_ascii_case(op));
    let destination = match (name.rsplit_once(' '), name.split_once(' ')) {
        (Some((rest, last)), _) if is_operation(last) => rest,
        (_, Some((first, rest))) if is_operation(first) => rest,
        _ if is_operation(name) => "",
        _ => name,
    }
    .trim();
    // Rabbit's default exchange is the empty string, so its span reads `/<queue> send`.
    let destination = destination.strip_prefix('/').unwrap_or(destination);
    (!destination.is_empty()).then_some(destination)
}

/// A CONSUMER span as OTLP, Jaeger and Zipkin each read it, so all three
/// resolve one entry endpoint and a finding keeps one signature.
#[derive(Default)]
pub(crate) struct ConsumerSpan<'a> {
    pub(crate) name: &'a str,
    pub(crate) system: Option<&'a str>,
    pub(crate) destination_template: Option<&'a str>,
    pub(crate) destination_name: Option<&'a str>,
    pub(crate) destination: Option<&'a str>,
    pub(crate) temporary: bool,
    pub(crate) anonymous: bool,
    pub(crate) peer_service: Option<&'a str>,
    pub(crate) hints: MessagingHints,
}

/// Endpoint of a message-driven entry point, `<system> <destination>`, read
/// from the nearest CONSUMER span above the I/O. It names traces rooted in a
/// queue or a topic rather than in an HTTP request, which would otherwise
/// report `"unknown"` when no application `code.*` frame sits on the chain.
///
/// `messaging.destination.template` wins over the name: the semantic
/// conventions define it as the low-cardinality form of a name that embeds an
/// id. A temporary, anonymous or server-generated destination names no stable
/// origin and yields `None`, so it cannot mint one signature per queue. So
/// does one holding `?`, `#` or `@`, which `strip_endpoint_secrets` would
/// truncate into a colliding spelling.
#[must_use]
pub(crate) fn consumer_entry_endpoint(span: &ConsumerSpan<'_>) -> Option<String> {
    if span.temporary || span.anonymous {
        return None;
    }
    let attribute_destination = span
        .destination_template
        .and_then(usable_code_frame_part)
        .or_else(|| span.destination_name.and_then(usable_code_frame_part))
        .or_else(|| span.destination.and_then(usable_code_frame_part));
    let (system, destination) = match span.system.and_then(usable_code_frame_part) {
        Some(system) => (system, attribute_destination?),
        None => unnamed_delivery(span, attribute_destination)?,
    };
    // `<default>` is what instrumentations emit for a default exchange,
    // which every direct-to-queue delivery would share.
    if GENERATED_DESTINATION_PREFIXES
        .iter()
        .any(|prefix| destination.starts_with(prefix))
        || (destination.starts_with('<') && destination.ends_with('>'))
        || system.contains(['?', '#', '@'])
        || destination.contains(['?', '#', '@'])
    {
        return None;
    }
    // Well-known `messaging.system` values are lowercase, so a hand-written
    // `RabbitMQ` names the same origin as the agent's `rabbitmq`.
    Some(format!("{} {destination}", system.to_ascii_lowercase()))
}

/// System and destination of a delivery without `messaging.system`, `unknown`
/// when only a destination attribute shows it is messaging.
fn unnamed_delivery<'a>(
    span: &ConsumerSpan<'a>,
    attribute_destination: Option<&'a str>,
) -> Option<(&'a str, &'a str)> {
    if span.hints.not_a_broker {
        return None;
    }
    let broker = span.hints.broker(span.peer_service);
    let destination = match (attribute_destination, broker) {
        (Some(destination), _) => destination,
        // Under a named broker only, so no span name, ids included, mints an endpoint.
        (None, Some(broker)) => span_name_destination(span.name, broker)?,
        (None, None) => return None,
    };
    Some((broker.unwrap_or("unknown"), destination))
}

/// Destination in a listener span name. Spring Pulsar names the partition a
/// message came from, so its `-partition-<n>` suffix is dropped.
fn span_name_destination<'a>(span_name: &'a str, broker: &str) -> Option<&'a str> {
    let destination = destination_from_span_name(span_name, &CONSUMER_OPERATIONS)?;
    let destination = match destination.rsplit_once("-partition-") {
        Some((topic, n))
            if broker == "pulsar" && !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) =>
        {
            topic
        }
        _ => destination,
    };
    usable_code_frame_part(destination)
}

/// `messaging.system`, else `messaging.system.name`, its semantic conventions
/// 1.45 spelling, when the former is absent or blank.
#[must_use]
pub(crate) fn messaging_system<'a>(
    system: Option<&'a str>,
    renamed: Option<&'a str>,
) -> Option<&'a str> {
    system
        .filter(|s| !s.trim().is_empty())
        .or(renamed)
        .or(system)
}

#[cfg(test)]
mod tests {
    use super::{
        CONSUMER_OPERATIONS, ConsumerSpan, MessagingHints, NON_SQL_DB_SYSTEMS, PRODUCER_OPERATIONS,
        SQL_DB_SYSTEMS, canonical_db_system, canonical_http_route, code_frame_endpoint,
        consumer_entry_endpoint, destination_from_span_name, http_route_endpoint,
        is_non_sql_db_system, is_sql_db_system, messaging_system, micrometer_route_endpoint,
        outbound_url_template,
    };
    use crate::test_helpers::{row_id, site_data_rows};

    #[test]
    fn micrometer_uri_placeholders_are_no_template() {
        for uri in [
            "",
            " ",
            "none",
            "UNKNOWN",
            "NOT_FOUND",
            "REDIRECTION",
            "root",
        ] {
            assert_eq!(micrometer_route_endpoint(Some(uri)), None, "{uri}");
            assert_eq!(outbound_url_template(None, Some(uri)), None, "{uri}");
        }
        // The static resource handler's pattern is a real route.
        assert_eq!(
            micrometer_route_endpoint(Some("/**")).as_deref(),
            Some("/**")
        );
        assert_eq!(
            micrometer_route_endpoint(Some("/api/users/{name}/access")).as_deref(),
            Some("/api/users/{name}/access")
        );
    }

    #[test]
    fn raw_request_uri_in_the_uri_tag_is_masked() {
        // tower-http's default span records the request URI, ids and query included.
        assert_eq!(
            micrometer_route_endpoint(Some("/users/42?page=2")).as_deref(),
            Some("/users/{id}")
        );
        // A literal number in a route pattern is masked the same way.
        assert_eq!(
            micrometer_route_endpoint(Some("/api/reports/2024")).as_deref(),
            Some("/api/reports/{id}")
        );
    }

    #[test]
    fn url_template_wins_over_the_micrometer_uri() {
        let template = |t, uri| outbound_url_template(t, uri).map(|t| t.to_string());
        assert_eq!(
            template(Some("/users/{id}"), Some("/users/{name}")).as_deref(),
            Some("/users/{id}")
        );
        assert_eq!(
            template(Some(""), Some("/users/{name}")).as_deref(),
            Some("/users/{name}")
        );
        assert_eq!(template(None, None), None);
    }

    #[test]
    fn consumer_entry_endpoint_names_stable_destinations_only() {
        let rabbitmq = Some("rabbitmq");
        let endpoint = |system, template, name, legacy, temporary, anonymous| {
            consumer_entry_endpoint(&ConsumerSpan {
                system,
                destination_template: template,
                destination_name: name,
                destination: legacy,
                temporary,
                anonymous,
                ..ConsumerSpan::default()
            })
        };
        assert_eq!(
            endpoint(rabbitmq, None, Some("crm.dossiers"), None, false, false).as_deref(),
            Some("rabbitmq crm.dossiers")
        );
        assert_eq!(
            endpoint(
                Some("RabbitMQ"),
                None,
                Some("crm.dossiers"),
                None,
                false,
                false
            )
            .as_deref(),
            Some("rabbitmq crm.dossiers"),
            "the system spelling is lowercased"
        );
        assert_eq!(
            endpoint(
                Some("kafka"),
                Some("orders.{tenant}"),
                Some("orders.acme"),
                None,
                false,
                false
            )
            .as_deref(),
            Some("kafka orders.{tenant}"),
            "the template is the low-cardinality form"
        );
        assert_eq!(
            endpoint(
                rabbitmq,
                None,
                Some(" "),
                Some("legacy.queue"),
                false,
                false
            )
            .as_deref(),
            Some("rabbitmq legacy.queue"),
            "a blank name falls through to the legacy spelling"
        );
        for (system, name, temporary, anonymous, why) in [
            (rabbitmq, "reply.queue", true, false, "temporary"),
            (rabbitmq, "crm.dossiers", false, true, "anonymous"),
            (
                rabbitmq,
                "amq.gen-JzTY20BRgKO-HjmUJj0wLg",
                false,
                false,
                "server-generated",
            ),
            (
                rabbitmq,
                "<default>",
                false,
                false,
                "default exchange placeholder",
            ),
            (
                rabbitmq,
                "orders?v2",
                false,
                false,
                "truncated by the sanitizer",
            ),
            (
                rabbitmq,
                "ops@orders",
                false,
                false,
                "userinfo stripped by the sanitizer",
            ),
            (
                Some(" "),
                "amq.gen-JzTY20BRgKO",
                false,
                false,
                "generated, blank system",
            ),
        ] {
            assert_eq!(
                endpoint(system, None, Some(name), None, temporary, anonymous),
                None,
                "{why}"
            );
        }
    }

    /// Entry endpoint of a CONSUMER span without `messaging.system`.
    fn unnamed_endpoint(
        name: &str,
        keys: &[&str],
        destination_name: Option<&str>,
        peer_service: Option<&str>,
    ) -> Option<String> {
        consumer_entry_endpoint(&ConsumerSpan {
            name,
            destination_name,
            peer_service,
            hints: MessagingHints::from_keys(keys.iter().copied()),
            ..ConsumerSpan::default()
        })
    }

    #[test]
    fn spring_listeners_without_messaging_system_name_their_destination() {
        // The listener spans of a Spring Boot 4.1 capture, and the handler
        // span Spring Integration nests under an in-memory channel send.
        let rabbit_keys = [
            "messaging.destination.name",
            "messaging.rabbitmq.message.delivery_tag",
            "peer.service",
            "spring.rabbit.listener.id",
        ];
        let jms_keys = [
            "exception",
            "messaging.destination.name",
            "messaging.destination.temporary",
            "messaging.message.conversation_id",
            "messaging.message.id",
            "messaging.operation",
        ];
        assert_eq!(
            unnamed_endpoint(
                "persistent://public/default/orders receive",
                &["spring.pulsar.listener.id"],
                None,
                None
            )
            .as_deref(),
            Some("pulsar persistent://public/default/orders")
        );
        assert_eq!(
            unnamed_endpoint(
                "orders-q receive",
                &rabbit_keys,
                Some("orders-q"),
                Some("RabbitMQ")
            )
            .as_deref(),
            Some("rabbitmq orders-q")
        );
        assert_eq!(
            unnamed_endpoint("orders-jms process", &jms_keys, Some("orders-jms"), None).as_deref(),
            Some("unknown orders-jms")
        );
        assert_eq!(
            unnamed_endpoint(
                "app.OrdersHandler.handle.serviceActivator receive",
                &["spring.integration.name", "spring.integration.type"],
                None,
                None
            ),
            None
        );
    }

    #[test]
    fn unnamed_delivery_needs_a_broker_or_a_destination_attribute() {
        type Case<'a> = (
            &'a str,
            &'a [&'a str],
            Option<&'a str>,
            Option<&'a str>,
            Option<&'a str>,
        );
        let cases: [Case<'_>; 15] = [
            (
                "orders receive",
                &["spring.kafka.listener.id"],
                None,
                None,
                Some("kafka orders"),
            ),
            (
                "orders-q receive",
                &[],
                None,
                Some("RabbitMQ"),
                Some("rabbitmq orders-q"),
            ),
            // A bare operation key would let any span name mint an endpoint.
            (
                "deliver orders",
                &["messaging.operation.type"],
                None,
                None,
                None,
            ),
            (
                "deliver orders",
                &["messaging.operation.type"],
                Some("orders"),
                None,
                Some("unknown orders"),
            ),
            (
                "persistent://public/default/orders-partition-3 receive",
                &["spring.pulsar.listener.id"],
                None,
                None,
                Some("pulsar persistent://public/default/orders"),
            ),
            (
                "persistent://public/default/orders-partition-x receive",
                &["spring.pulsar.listener.id"],
                None,
                None,
                Some("pulsar persistent://public/default/orders-partition-x"),
            ),
            (
                "orders-partition-3 receive",
                &[],
                None,
                Some("RabbitMQ"),
                Some("rabbitmq orders-partition-3"),
            ),
            (
                "orders\u{1b}[31m\nFAKE receive",
                &["spring.rabbit.listener.id"],
                None,
                None,
                None,
            ),
            (
                "crm process",
                &[],
                Some("crm.dossiers"),
                None,
                Some("unknown crm.dossiers"),
            ),
            ("orders receive", &[], Some(" "), None, None),
            ("orders receive", &[], None, Some("LAB"), None),
            ("receive", &["spring.pulsar.listener.id"], None, None, None),
            ("spring.gen-4f2 receive", &[], None, Some("RabbitMQ"), None),
            (
                "orders receive",
                &["smtp.host"],
                None,
                Some("RabbitMQ"),
                None,
            ),
            (
                "orders receive",
                &["spring.integration.type"],
                Some("orders"),
                Some("RabbitMQ"),
                None,
            ),
        ];
        for (name, keys, destination_name, peer_service, expected) in cases {
            assert_eq!(
                unnamed_endpoint(name, keys, destination_name, peer_service).as_deref(),
                expected,
                "{name:?} {keys:?}"
            );
        }
    }

    #[test]
    fn messaging_system_keeps_its_path_whatever_the_hints() {
        // The span name and the Spring Integration key only serve the fallback.
        let span = ConsumerSpan {
            name: "orders receive",
            system: Some("kafka"),
            hints: MessagingHints::from_keys(["spring.integration.name"]),
            ..ConsumerSpan::default()
        };
        assert_eq!(consumer_entry_endpoint(&span), None);
        let span = ConsumerSpan {
            destination_name: Some("orders"),
            ..span
        };
        assert_eq!(
            consumer_entry_endpoint(&span).as_deref(),
            Some("kafka orders")
        );
    }

    #[test]
    fn destination_from_span_name_strips_one_operation() {
        for (name, expected) in [
            ("orders send", Some("orders")),
            ("orders publish", Some("orders")),
            ("orders create", Some("orders")),
            ("send orders", Some("orders")),
            ("  orders  SEND ", Some("orders")),
            (
                "persistent://public/default/orders send",
                Some("persistent://public/default/orders"),
            ),
            ("/orders send", Some("orders")),
            (
                "orders.exchange/order.created send",
                Some("orders.exchange/order.created"),
            ),
            ("orders", Some("orders")),
            ("orders topic", Some("orders topic")),
            ("orders receive", Some("orders receive")),
            ("send", None),
            ("/ send", None),
            ("", None),
        ] {
            assert_eq!(
                destination_from_span_name(name, &PRODUCER_OPERATIONS),
                expected,
                "{name:?}"
            );
        }
        for (name, expected) in [
            ("orders-q receive", Some("orders-q")),
            ("orders-jms process", Some("orders-jms")),
            ("deliver orders", Some("orders")),
            ("orders send", Some("orders send")),
            ("process", None),
        ] {
            assert_eq!(
                destination_from_span_name(name, &CONSUMER_OPERATIONS),
                expected,
                "{name:?}"
            );
        }
    }

    #[test]
    fn messaging_system_falls_back_to_its_renamed_key() {
        assert_eq!(
            messaging_system(Some("kafka"), Some("pulsar")),
            Some("kafka")
        );
        assert_eq!(messaging_system(None, Some("pulsar")), Some("pulsar"));
        assert_eq!(messaging_system(Some(" "), Some("pulsar")), Some("pulsar"));
        assert_eq!(messaging_system(Some(" "), None), Some(" "));
        assert_eq!(messaging_system(None, None), None);
    }

    #[test]
    fn canonical_http_route_only_prefixes_slashless_templates() {
        assert_eq!(canonical_http_route("api/orders/{id}"), "/api/orders/{id}");
        for route in [
            "/api/orders/{id}",
            "POST /api/orders/{id}",
            "https://example.test/api/orders/{id}",
        ] {
            assert_eq!(canonical_http_route(route), route);
        }
    }

    #[test]
    fn named_http_route_uses_url_path_without_reclassifying_path_routes() {
        assert_eq!(
            http_route_endpoint(
                Some("app_fault_nplusonesql"),
                Some("/api/fault/n-plus-one-sql"),
                true,
            )
            .as_deref(),
            Some("/api/fault/n-plus-one-sql")
        );
        for route in [
            "api/fault/n-plus-one-sql",
            "/api/fault/{kind}",
            "POST /api/fault/{kind}",
            "https://example.test/api/fault/{kind}",
        ] {
            assert_eq!(
                http_route_endpoint(Some(route), Some("/wrong"), true),
                Some(canonical_http_route(route))
            );
        }
        assert_eq!(
            http_route_endpoint(Some("app_fault_nplusonesql"), None, true).as_deref(),
            Some("/app_fault_nplusonesql")
        );
        assert_eq!(
            http_route_endpoint(Some("outbound_payment"), Some("/v1/pay"), false,).as_deref(),
            Some("/outbound_payment")
        );
    }

    #[test]
    fn namespace_derivation_matches_each_language() {
        use super::namespace_from_qualified_name as ns;
        // Dot wins wherever one exists, `\` only serves PHP, and a name that
        // qualifies with neither has no namespace to derive. The PHP result is
        // a prefix of the qualified name, which `code_frame_endpoint` then
        // keeps whole rather than concatenating.
        assert_eq!(ns("com.foo.PurgeJob.execute"), Some("com.foo.PurgeJob"));
        assert_eq!(ns("Slim\\App::handle"), Some("Slim"));
        assert_eq!(
            code_frame_endpoint(ns("Slim\\App::handle"), Some("Slim\\App::handle")),
            None,
            "framework frame, denied whichever way the namespace derives"
        );
        assert_eq!(ns("myapp::worker::run"), None);
        assert_eq!(ns("execute"), None);
    }

    #[test]
    fn code_frame_endpoint_joins_legacy_pair() {
        assert_eq!(
            code_frame_endpoint(Some("com.foo.PurgeJob"), Some("execute")).as_deref(),
            Some("com.foo.PurgeJob.execute")
        );
    }

    #[test]
    fn code_frame_endpoint_does_not_repeat_a_qualified_name() {
        // The namespace is derived from the stable `code.function.name`, so it
        // is a prefix of it. Concatenating would print it twice. Covers every
        // separator, not just the dot: `::` and `#` reach here too.
        for (ns, f) in [
            ("com.foo.OrderService", "com.foo.OrderService.findItems"),
            ("App\\Jobs\\PurgeJob", "App\\Jobs\\PurgeJob::handle"),
            ("myapp::worker", "myapp::worker::run"),
        ] {
            assert_eq!(code_frame_endpoint(Some(ns), Some(f)).as_deref(), Some(f));
        }
    }

    #[test]
    fn code_frame_endpoint_joins_with_the_namespace_separator() {
        // The legacy pair and the stable qualified name describe one origin.
        // PHP attaches methods with `::`, never `\` (lab-refuted spelling).
        for (ns, f, expected) in [
            (
                "App\\Jobs\\PurgeJob",
                "handle",
                "App\\Jobs\\PurgeJob::handle",
            ),
            ("myapp::worker", "run", "myapp::worker::run"),
            ("com.foo.PurgeJob", "execute", "com.foo.PurgeJob.execute"),
        ] {
            assert_eq!(
                code_frame_endpoint(Some(ns), Some(f)).as_deref(),
                Some(expected)
            );
        }
    }

    #[test]
    fn code_frame_endpoint_rejects_framework_kernel_frames() {
        // Real frames from the lab run: the outermost PHP frame is the HTTP
        // kernel, which collides like "unknown" while looking resolved.
        let cases = [
            (
                None,
                Some("Symfony\\Component\\HttpKernel\\HttpKernel::handle"),
            ),
            (None, Some("Illuminate\\Foundation\\Http\\Kernel::handle")),
            (None, Some("PDOStatement::execute")),
            (Some("Slim\\App"), Some("handle")),
            (
                Some("org.apache.catalina.core.StandardWrapper"),
                Some("invoke"),
            ),
            // Spring's `@Scheduled` namespace for an anonymous or local class.
            (Some("ANONYMOUS"), Some("run")),
        ];
        for (ns, f) in cases {
            assert_eq!(code_frame_endpoint(ns, f), None, "{ns:?} {f:?}");
        }
        // An application frame in the same languages still resolves.
        assert_eq!(
            code_frame_endpoint(Some("App\\Jobs\\PurgeJob"), Some("handle")).as_deref(),
            Some("App\\Jobs\\PurgeJob::handle")
        );
    }

    #[test]
    fn code_frame_endpoint_rejects_what_the_sanitizer_would_truncate() {
        // `strip_endpoint_secrets` truncates at '?' and strips userinfo before
        // the first '/', so these would reach the ack signature mangled and
        // collide with the plain spelling.
        for (ns, f) in [
            (Some("Order"), Some("valid?")),
            (Some("App\\Jobs"), Some("class@anonymous")),
        ] {
            assert_eq!(code_frame_endpoint(ns, f), None, "{ns:?} {f:?}");
        }
    }

    #[test]
    fn code_frame_endpoint_rewrites_hash_to_dot() {
        // `strip_endpoint_secrets` truncates at '#', which would drop the
        // method half of a Ruby-style or javadoc-style name.
        assert_eq!(
            code_frame_endpoint(None, Some("MyClass#method")).as_deref(),
            Some("MyClass.method")
        );
    }

    #[test]
    fn code_frame_endpoint_rejects_unusable_input() {
        // Each of these would yield a misleading endpoint that collides in
        // the ack signature as `"unknown"` does, or a malformed one.
        let cases = [
            (None, None, "nothing at all"),
            (Some(""), None, "blank namespace"),
            (Some(""), Some("execute"), "blank namespace, leading dot"),
            (Some("  "), Some(""), "whitespace only"),
            (None, Some("execute"), "bare function name, too generic"),
            (None, Some("run\u{1b}[2J"), "control characters"),
            (
                Some("com.foo\u{7}"),
                Some("run"),
                "control char in namespace",
            ),
        ];
        for (ns, f, desc) in cases {
            assert_eq!(code_frame_endpoint(ns, f), None, "{desc}");
        }
    }

    #[test]
    fn sql_and_non_sql_lists_are_disjoint() {
        // A db system cannot be both relational and non-relational. Overlap
        // would make classification order-dependent.
        for s in SQL_DB_SYSTEMS {
            assert!(!is_non_sql_db_system(s), "{s} is in both lists");
        }
        for s in NON_SQL_DB_SYSTEMS {
            assert!(!is_sql_db_system(s), "{s} is in both lists");
        }
    }

    #[test]
    fn canonical_aliases_resolve_to_a_classified_system() {
        // Every alias target must land in exactly one membership list, or the
        // alias silently breaks classification (zero findings, or a non-SQL
        // command tokenized as SQL with its key embedded in a finding).
        let alias_inputs = [
            "postgres",
            "sqlserver",
            "sql server",
            "microsoft.sql_server",
            "oracle.db",
            "ibm.db2",
            "gcp.spanner",
            "aws.redshift",
            "aws.dynamodb",
        ];
        for input in alias_inputs {
            let canonical = canonical_db_system(input);
            let sql = is_sql_db_system(canonical);
            let non_sql = is_non_sql_db_system(canonical);
            assert!(
                sql ^ non_sql,
                "{input} -> {canonical} classified as neither or both (sql={sql}, non_sql={non_sql})"
            );
        }
    }

    #[test]
    fn twin_rows_pairs_equal_lanes_index_by_index() {
        // The second lane starts each query a little before the first one.
        let lanes = vec![
            vec![(100, 0), (200, 1), (300, 2)],
            vec![(90, 3), (190, 4), (290, 5)],
        ];
        assert_eq!(
            super::twin_rows(&lanes),
            vec![vec![0, 3], vec![1, 4], vec![2, 5]]
        );
    }

    #[test]
    fn twin_rows_sends_a_lone_twin_to_the_nearest_execution() {
        let lanes = vec![vec![(295, 9)], vec![(100, 0), (200, 1), (300, 2)]];
        assert_eq!(super::twin_rows(&lanes), vec![vec![0], vec![1], vec![2, 9]]);
    }

    #[test]
    fn twin_rows_keeps_an_anchor_free_for_each_later_entry() {
        // Both entries start nearest the last anchor. The first one must
        // leave it to the second.
        let lanes = vec![vec![(100, 0), (200, 1), (300, 2)], vec![(290, 7), (295, 8)]];
        assert_eq!(
            super::twin_rows(&lanes),
            vec![vec![0], vec![1, 7], vec![2, 8]]
        );
    }

    #[test]
    fn twin_rows_looks_past_anchors_that_share_a_start() {
        // The fast queries of a loop can share one start. The late twin
        // belongs to the last one.
        let lanes = vec![vec![(100, 0), (100, 1), (250, 2)], vec![(250, 9)]];
        assert_eq!(super::twin_rows(&lanes), vec![vec![0], vec![1], vec![2, 9]]);
        // Among equal starts the first free anchor takes the entry.
        let lanes = vec![vec![(100, 0), (100, 1), (250, 2)], vec![(120, 9)]];
        assert_eq!(super::twin_rows(&lanes), vec![vec![0, 9], vec![1], vec![2]]);
    }

    #[test]
    fn twin_rows_of_nothing_is_empty() {
        assert_eq!(super::twin_rows(&[]), Vec::<Vec<usize>>::new());
    }

    #[test]
    fn database_rows_name_a_known_sql_system() {
        // The row without an `engine` ("other SQL databases") and the
        // unsupported rows are skipped.
        for row in site_data_rows("databases") {
            let Some(engine) = row["engine"].as_str() else {
                continue;
            };
            assert!(
                SQL_DB_SYSTEMS.contains(&engine),
                "row `{}`: engine `{engine}` is not in SQL_DB_SYSTEMS",
                row_id(&row)
            );
        }
    }

    #[test]
    fn unsupported_database_rows_name_a_dropped_system() {
        for row in site_data_rows("databases") {
            if row["unsupported"] != true {
                continue;
            }
            let dropped = row["dropped"].as_str().unwrap_or_else(|| {
                panic!(
                    "row `{}`: an unsupported row needs a `dropped` system",
                    row_id(&row)
                )
            });
            assert!(
                NON_SQL_DB_SYSTEMS.contains(&dropped),
                "row `{}`: dropped system `{dropped}` is not in NON_SQL_DB_SYSTEMS",
                row_id(&row)
            );
        }
    }
}
