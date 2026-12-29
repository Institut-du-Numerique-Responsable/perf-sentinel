# Known limitations and trade-offs

## Contents

- [OTLP capture reliability](#otlp-capture-reliability): why Perf Sentinel may miss spans as a passive listener.
- [Instrumentation quality bounds findings](#instrumentation-quality-bounds-findings): why a thin report can mean missing instrumentation, not a clean service.
- [Non-SQL datastores are not analyzed](#non-sql-datastores-are-not-analyzed): why Redis, MongoDB and similar spans are dropped at ingestion.
- [Messaging: producer side only, no consumer analysis](#messaging-producer-side-only-no-consumer-analysis): why consumer spans are dropped and publish loops are flagged eagerly.
- [Messaging: producer and consumer traces are linked, not merged](#messaging-producer-and-consumer-traces-are-linked-not-merged): why the broker hop is navigable but the two traces stay apart.
- [SQL tokenizer](#sql-tokenizer): state-machine normalizer trade-offs.
- [ORM bind parameters and N+1 vs redundant classification](#orm-bind-parameters-and-n1-vs-redundant-classification): how named bind placeholders affect classification.
- [HTTP query-string redaction and N+1 visibility](#http-query-string-redaction-and-n1-visibility): why query-parameter N+1 loops are invisible under instrumentations that redact the query string.
- [N+1 window: long pauses inside a loop](#n1-window-long-pauses-inside-a-loop): which N+1 groups the window still drops, and how to see them.
- [Slow findings and waste ratio](#slow-findings-and-waste-ratio): why slow findings do not contribute to the I/O waste ratio.
- [Score interpretation](#score-interpretation): the healthy / moderate / high / critical bands for `io_intensity_score` and `io_waste_ratio`.
- [Fanout detection requires `parent_span_id`](#fanout-detection-requires-parent_span_id): instrumentation prerequisite.
- [Endpoint resolution is bounded](#endpoint-resolution-is-bounded): how service boundaries, depth, sampling and trace-window caps limit attribution.
- [`rss_peak_bytes` on Windows](#rss_peak_bytes-on-windows): why bench RSS is null on Windows.
- [Upstream sampling and detection accuracy](#upstream-sampling-and-detection-accuracy): why 1-10% head-based sampling hides rare patterns and quiets cross-trace correlation.
- [Sampling in daemon mode](#sampling-in-daemon-mode): consequences of `sampling_rate < 1.0`.
- [Maximum events per trace](#maximum-events-per-trace): per-trace ring-buffer cap.
- [Long-running traces and TTL eviction in daemon mode](#long-running-traces-and-ttl-eviction-in-daemon-mode): why sparse-burst traces undercount in streaming mode.
- [Analysis backpressure and load shedding](#analysis-backpressure-and-load-shedding): why a slow analysis worker sheds whole batches, explicitly metered.
- [Daemon state model: in-memory, single-process, no shared state](#daemon-state-model-in-memory-single-process-no-shared-state): why replicas do not share state and an ungraceful kill drops the in-flight window.
- [Detection ledger: what a count covers](#detection-ledger-what-a-count-covers): the unit counted, the strict mode, the losses no day reports, and several pods behind a Service.
- [Field length limits at ingestion](#field-length-limits-at-ingestion): per-field byte caps applied at the ingestion boundary.
- [Binary size](#binary-size): release-binary target and what contributes to it.
- [HTML dashboard: CSV formula-injection guard](#html-dashboard-csv-formula-injection-guard): OWASP CSV-injection neutralization in exported CSVs.
- [No authentication (TLS available, auth not built-in)](#no-authentication-tls-available-auth-not-built-in): network access policy for ingestion endpoints.
- [Query-API subcommands: endpoint value must be trusted](#query-api-subcommands-endpoint-value-must-be-trusted): SSRF surface on `tempo` and `jaeger-query`.
- [Carbon estimates accuracy](#carbon-estimates-accuracy): I/O to energy to CO₂ proxy methodology and its uncertainty.
- [Chatty service detection](#chatty-service-detection): per-trace HTTP-only scope.
- [Connection pool saturation detection](#connection-pool-saturation-detection): heuristic based on SQL span overlap, not pool metrics.
- [Serialized calls detection](#serialized-calls-detection): info-severity heuristic on sequential sibling spans.
- [Cross-trace correlation](#cross-trace-correlation): statistical co-occurrence, not causality.
- [OTel source code attributes](#otel-source-code-attributes): the `code.*` attributes required for `code_location`.
- [Daemon query API](#daemon-query-api): no built-in auth, gate via network policy or reverse proxy.
- [Automated pg_stat ingestion from Prometheus](#automated-pg_stat-ingestion-from-prometheus): prerequisites for the `--prometheus` flag.
- [Automated mysql-stat ingestion from Prometheus](#automated-mysql-stat-ingestion-from-prometheus): the collector is off by default, and each counter it does not publish leaves its column at zero.
- [Secrets and credentials](#secrets-and-credentials): env-var-preferred pattern for scrapers.
- [Electricity Maps API](#electricity-maps-api): API-key handling and caveats.
- [Tempo ingestion](#tempo-ingestion): protobuf format requirement.
- [gCO2eq energy constant (legacy section)](#gco2eq-energy-constant-legacy-section-kept-for-cross-references): cross-reference to Carbon estimates accuracy.
- [pg_stat_statements ingestion](#pg_stat_statements-ingestion): no trace correlation, complementary hotspot signal.
- [Share cards](#share-cards): what a signed card proves, and what it does not.

## OTLP capture reliability

Perf Sentinel is a passive listener: it receives traces forwarded by OpenTelemetry SDKs or collectors and cannot guarantee that every span is captured. Spans may be lost to network issues, SDK or collector sampling, or application crashes before flush.

For critical CI pipelines, use batch mode (`perf-sentinel analyze`) on pre-collected trace files rather than live capture.

## Instrumentation quality bounds findings

Every finding is derived from a normalized span. Perf Sentinel reads a closed list of carrying attributes (the query text `db.statement` / `db.query.text`, the target URL `http.url` / `url.full`, plus the enrichment attributes listed in [Required span attributes](./INSTRUMENTATION.md#required-span-attributes)). A span that carries none of them is not an I/O operation and is skipped. A SQL span that *is* an I/O operation but ships without query text, or an HTTP span without a URL, is also skipped: there is nothing to normalize, so no finding can be produced. Since 0.11.2 the span kind skips one more case even when the attribute is present. A `SERVER` span's URL describes the request the service answered rather than a call it made, so it yields no outbound HTTP event. It still supplies the inbound endpoint that other findings are attributed to. Detection is bounded by the quality of the upstream instrumentation, the same way any software-only tool is bounded by its measurement source.

The skip emits no per-span warning or error, so a missing attribute does not surface as a problem, it surfaces as the *absence* of a finding. Since 0.8.7 the daemon counts the filtering in aggregate: `perf_sentinel_otlp_spans_received_total` and `perf_sentinel_otlp_spans_filtered_total{reason}` expose the retention ratio on `/metrics` (see [METRICS.md](./METRICS.md#otlp-ingestion-metrics)), so a fleet whose spans all filter out is visible without per-span noise. Since 0.10.0 the batch path counts too: `analyze` and `report` on OTLP input carry the same per-reason tally in `analysis.ingest` of the JSON report (spans received, filtered per reason, and the usable-span ratio), and the text report prints the tally whenever spans were filtered. `diff` is not covered: a `DiffReport` carries only the delta between two runs and has no `analysis` block. An optional `[thresholds] min_usable_span_ratio` turns the ratio into a fifth quality-gate rule, so a CI pipeline can fail on unusable instrumentation instead of passing a false green (see [CONFIGURATION.md](./CONFIGURATION.md#thresholds)). The rule applies to batch runs only. The daemon's equivalent signal is the `/metrics` retention pair described above. Native, Jaeger and Zipkin inputs carry no tally.

The ratio is computed per I/O kind and reports the worst of them, not a pooled share: a service emitting 900 usable HTTP spans and 100 SQL spans that all lack `db.statement` would pool to 0.90 and slip past a 0.9 threshold while every SQL detector is blind. A kind carrying fewer than 20 I/O spans is left unjudged rather than judged badly, since a ratio over a handful of spans is noise and this one blocks builds. Blind spots remain by construction. A statement-less span that carries no `db.system` at all is indistinguishable from an internal span, so it counts as `not_io` and leaves the ratio entirely. And `db.system` without a statement is also what connection, transaction and prepare spans look like, so instrumentations that emit them inflate the denominator. Leave headroom below 1.0 when setting the threshold. Outbound RPC calls (gRPC, Dubbo) are modeled as HTTP but read no URL, so they cannot be missing one. They are kept out of the HTTP ratio entirely rather than inflating its numerator. The tally also has no service dimension: one healthy service raises the ratio of a fleet whose other service is entirely blind, so on a multi-service capture the figure is a fleet average, not a per-service verdict. `tempo` fetches carry no tally at all, so the rule never fires there. The common real-world cause is an instrumentation that omits the statement by default: several libraries redact statements for security unless statement capture is explicitly enabled. See [Required span attributes](./INSTRUMENTATION.md#required-span-attributes) for the per-language settings.

A thin or empty report is therefore not evidence that a service is clean. It can equally mean the spans never carried what Perf Sentinel needs. On OTLP input, check `analysis.ingest` first (a high `filtered_missing_db_statement` or `filtered_missing_http_url` names the gap directly), or set `min_usable_span_ratio` and let the gate check it for you. Audit your own tracing before trusting a low score. Run `perf-sentinel inspect --input <events.json>` (or `query --daemon <URL> inspect` against a live daemon) and confirm that SQL and HTTP spans appear with their query text and URLs. A sparse or empty span tree is the signal that the entry cost is instrumentation work, not a green light.

One statement-quality gap is repaired automatically, within bounds: layered instrumentations that split a query across a statement-bearing ~0 ms span and a statement-less duration span (PHP Doctrine + PDO) are re-joined into one event at OTLP conversion. The stitch applies only on the OTLP path (Jaeger and Zipkin JSON imports keep the split blind spot), never to non-SQL datastores, only to statement-less spans whose name suggests query execution (`execute`, `query`), never to a `PRODUCER` span, and only among spans converted together. On the daemon the first pass sees one `ResourceSpans` block of one export request, and a second pass covers the trace once it is whole (see below). In batch mode (`analyze --input` on a Collector file-exporter dump) the lines of the file are joined per identical resource before conversion, so a pair or a root span written in a later line still resolves. A statement-less span carrying no `db.system` (the Doctrine layer emits the engine only on its pdo child) is stitched only when it has a statement-bearing sibling of its own instrumentation scope, so a wrapper span over its own SQL child does not adopt a descendant's statement. Merged spans are counted under the `merged_db_span` reason.

The same pass merges a query that two instrumentation scopes record as sibling spans with the same parent and statement: Laravel's `sql SELECT` span and the `PDO::prepare` span of the same query, or a SQLAlchemy span and its asyncpg span. It also merges a span that names its operation `PREPARE` with the sibling that executes the same statement (the Ruby `pg` instrumentation, on the first use of a prepared statement).

On the daemon, a trace whose SQL spans arrived over several export requests is stitched a second time when it leaves the window, with the same rules applied to all its spans at once. Slow queries are the usual case: the prepare span ends at once and exports early, the execute span ends with the query and exports in a later request. The second pass gives that execute span its statement, and gives each event the scopes of ancestors exported after it. Three bounds apply. The trace must still be in the window, so a query that outlives `[daemon] trace_ttl_ms` (30 s by default) after the last event of its trace still falls back to `missing_db_statement`: raise `trace_ttl_ms` if such queries matter. The daemon keeps at most `max_events_per_trace` SQL spans and span-ancestry entries per trace for this pass, and a trace that reaches either cap keeps what each request decided. The pass never changes a statement a request gave: a span a request already stitched keeps it, and gives up its event only to an outer span that wraps it, as within one request. A shorter twin a request merged into a twin it does not overlap keeps its event, so the second pass can bring it back if, seen whole, the two belong to different queries. A statement-less span waits for the second pass only where its service has statement-bearing spans in the trace: elsewhere, as under an instrumentation that drops statements, it is filtered as before. Spans of a resource with no service name are not stitched again, since two such resources can be two processes. And the counters follow the first pass: a span stitched late was already counted as `missing_db_statement`, a late merge is not counted under `merged_db_span`, and `perf_sentinel_service_io_ops_total`, counted at ingest, has already counted the events it removes. `perf_sentinel_events_processed_total` and `analysis.events_processed` of `/api/export/report` count events when their trace leaves the window, after this pass.

## Non-SQL datastores are not analyzed

Perf Sentinel models three I/O kinds, relational SQL, outbound calls (HTTP and RPC such as gRPC) and message publishes. A span whose `db.system` names a non-SQL datastore (`redis`, `memcached`, `mongodb`, `cassandra`, `dynamodb`, `couchbase`, `couchdb`, `elasticsearch`, `opensearch`, `neo4j`, `hbase`, `geode`, `influxdb`) is dropped at ingestion. Its `db.statement` is not relational SQL and the SQL tokenizer would mangle it (a Redis `GET user:123` is not a query template). The drop is gated on `db.system` alone, so a non-SQL span is dropped whether or not it carries a statement or a URL, consistently across the OTLP, Jaeger and Zipkin paths. Dropping is the harm-reduction choice: it avoids false N+1 and redundant findings on cache or document traffic. A `db.system` that is absent or names a SQL engine (`postgresql`, `mysql`, `mssql`, `oracle`, `clickhouse`, `cockroachdb`, ...) is always treated as SQL, so no relational traffic is dropped by mistake.

Because the span never enters the pipeline, a dropped non-SQL call is also invisible to the structural detectors (excessive fanout, serialized calls): a request that fans out to many cache or document-store calls will not raise those findings. On the OTLP path the drop is counted under the dedicated `non_sql_datastore` reason in `perf_sentinel_otlp_spans_filtered_total`, kept separate from `not_io` so a cache-only fleet does not trip the daemon zero-retention warning, which counts only instrumentation-gap reasons.

## Messaging: producer side only, no consumer analysis

Broker spans are admitted from the OTel messaging convention (`messaging.system`, `messaging.destination.name`), one convention that in principle covers Kafka, RabbitMQ, Pulsar, SQS, NATS and JMS alike. Only the `PRODUCER` span is admitted, as an outbound call whose target is the destination.

Admission is decided in a fixed order: a SQL statement wins, then an outbound URL (`http.url`, `url.full`) on any span that is not `SERVER`, then an RPC callee on a `CLIENT` span, then messaging, then a `PRODUCER` span that names no messaging system. An emitter that sets `url.full` on its publish span, which some AWS SDK versions do for SQS, therefore lands on the HTTP path instead, where the queue URL goes through the path normalizer and its account id is masked as `{id}`. The messaging path is verified against hand-built spans for the shape the convention describes, not against captures from every broker's agent, so read the list above as the conventions covered rather than a per-agent guarantee. If a broker's spans are not appearing as messaging findings, check whether the agent also sets `url.full` or `db.system` on them. A `CONSUMER` span (`process`) and a `CLIENT` messaging span (`receive`, `settle`) describe work done on a delivered message rather than a call the service made, and a polling consumer would flood the occurrence detectors with publishes it never issued. Those spans are dropped under the `not_io` reason. One exception: a `CLIENT` poll span that also carries `rpc.*`, which the AWS SDK sets on SQS `ReceiveMessage`, matches the RPC branch above and is admitted as an outbound call named after the API method. A consumer-only service therefore reads as having no messaging I/O, but may still show HTTP findings for its polling loop.

A `PRODUCER` span without `messaging.system` is admitted as a publish too, since the Spring observations of `PulsarTemplate`, `RabbitTemplate` and `JmsTemplate` set none ([INSTRUMENTATION.md](./INSTRUMENTATION.md#required-span-attributes) gives the rules). Its system comes from the Spring template key, or from `peer.service = RabbitMQ`, and is `unknown` when neither names the broker, which is the case of JMS through Micrometer. A finding on an `unknown` system gets no broker-specific remediation advice. The span kind is the whole signal, so a hand-made `PRODUCER` span that publishes nothing, around an in-process queue for instance, is counted as a publish. Spring Integration channel sends, marked `PRODUCER` even on in-memory channels, are recognized by their `spring.integration.*` keys and left out, and so are Micrometer mail sends by their `smtp.*` keys. Through `RabbitTemplate` the target is the exchange, so a named exchange merges all its routing keys into one template, while a publish to the default exchange is named after its queue. Unlike the rest of the messaging path, this fallback is checked against a real capture: Spring Boot 4 publishing through Pulsar, RabbitMQ, JMS on Artemis and a Spring Integration channel. The fallback only applies to OTLP input: the Jaeger and Zipkin paths admit no publish, with or without `messaging.system`.

A publish carries no bind parameters, so the N+1 rule for messaging is the occurrence count alone. N publishes to one destination, with no pause longer than the detection window between two of them, are reported as `n_plus_one_messaging` with a distinct-params count of 0, since the variation lives in the payload and payloads are never read. This is more eager than the SQL and HTTP rules, whose parameter variance can separate a loop from a legitimate repeat. A service that batches deliberately at the application level will be flagged, and the suggestion to use the broker's batch API is the intended reading. Raise `n_plus_one_threshold` if the noise outweighs it.

There is no `redundant_messaging` finding type. Redundant detection groups on `(type, template, params)`, and with params always empty that key would collapse to the destination alone, so any two publishes to one destination would be reported as duplicates with a "cache or deduplicate" suggestion. Two messages are never the same message, so publish spans are skipped by that detector entirely. A repeated publish surfaces as `n_plus_one_messaging` or not at all.

One assumption behind both rules does not hold uniformly across brokers. The pipeline counts one span as one network round-trip, which is true for SQS `SendMessage` and for a RabbitMQ `basic_publish`, but not for Kafka. `KafkaProducer.send()` buffers in memory and the client flushes according to `batch.size` and `linger.ms`, so five publish spans can be a single write on the wire. On Kafka the occurrence count, the avoidable-I/O count and the resulting waste ratio are therefore upper bounds, and "send them as one batch" may describe an optimization the client already performs. `slow_messaging` inherits the same caveat: a Kafka producer span often measures enqueueing rather than broker acknowledgment.

Destinations are not normalized. A topic or queue name is already a template, so it is compared verbatim rather than routed through the HTTP path normalizer, which would mask numeric segments as `{id}` and strip the account id out of an SQS queue ARN. The trade-off is the opposite one: a deployment that names a topic per tenant produces one template per tenant, so a publish loop is split across groups and may fall under the threshold. Under-grouping is the safe side of this error, since it never merges two tenants into one finding.

The carbon model gives a publish the unweighted per-operation coefficient. The HTTP payload-size tiers are not reused. Their 10 KB and 1 MB boundaries encode a web payload distribution, and 1 MB is Kafka's default `max.message.bytes`, a protocol ceiling rather than a large message. Applying them would assert a near-constant discount that no measurement supports. `messaging.message.body.size` is still ingested for the day a measured coefficient exists.

A separate path does put a broker energy figure in the report, and it does not go through a coefficient at all. Declaring `[green.alumet.broker]` measures the broker cgroup, and `[green.broker_static]` derives watts from a declared cluster, at its ceiling or from its `cpu_query`. Either way the energy is multiplied by the messaging waste ratio and reported as `messaging_waste`, broker host energy that the daemon counts inside the totals once its carbon converts, with a `model` tag that says where it came from. The bounds below therefore carry into `energy_kwh` and `co2.total`, and on Kafka the messaging ratio is the upper bound described above, so the broker's waste leg in `co2.avoidable` and the waste tiers is an upper bound too, while the host term itself is not. Read that tag before reading the number, because the four sources do not err in the same direction. `alumet_rapl` measures the broker cgroup through Alumet, whose default attribution formula covers CPU only, so it under-counts. `broker_specpower` bounds the declared vCPUs at full load, using a SPECpower table that covers CPU and baseboard and not storage, network or PSU. It is a ceiling on compute rather than on the cluster's wall power, and a storage-bound broker can draw more than it. It also does not move when the application starts batching, and a long idle stretch is truncated to one hour of billing, so it under-counts there. `cloud_specpower` prices the declared hosts from their `cpu_query` on the same table, so it follows the load, still leaves storage, network and PSU out, and carries the CPU-metric lag and query bounds of [Declared database precision bounds](#declared-database-precision-bounds). `estimated` is the application-side share of the publish spans, already inside the totals, with no broker host energy in it. See `docs/CONFIGURATION.md`. Network transport energy is not estimated for messaging at all, because the hostname extraction behind it only understands `http://` and `https://` targets.

Two bounds on the destination itself. On a RabbitMQ **default exchange** `messaging.destination.name` is the empty string, so the target falls back to the span name and every routing key collapses into one template. Twelve publishes across three keys were measured as a single finding named `rabbitmq publish`, with nothing in the template to act on. `messaging.rabbitmq.destination.routing_key` is not read. And when a consumer trace carries several sibling `receive` spans, the producer link attributed to the work is the first one in batch order, which is deterministic but arbitrary, since no span says which message caused which query.

Three of the strongest determinants of real messaging energy are invisible from a `PRODUCER` span, so they are structurally outside what this tool can explain. The first is where the broker cluster sits on its utilisation curve. Measured power rises with throughput only up to roughly 20 % of a Kafka cluster's maximum, then flattens, so the marginal energy of one more publish depends on cluster load rather than on the publish itself. The second is the replication factor, which decides how many physical appends one logical publish becomes. The third is the distribution topology, partitions, brokers and consumer groups. None of the three appears in a producer-side span, and no amount of trace analysis recovers them. Attributing energy per publish is therefore an amortization of mostly fixed infrastructure power, presented as such, not a measurement of the work one message caused. See `docs/design/05-GREENOPS-AND-CARBON.md` for the measurements behind this.

Because publish spans now enter the pipeline, they also count in `total_io_ops`, so the I/O intensity score of an endpoint that mixes SQL and publishes is higher than the same traffic scored by 0.9.22. That is a widening of the measurement perimeter, not an application regression, and it matters when comparing disclosure periods across the upgrade.

## Messaging: producer and consumer traces are linked, not merged

A broker joins a producer to its consumer with an OpenTelemetry span link rather than a parent-child edge, and the consumer usually starts its own trace. Not every instrumentation does so: the Spring Boot 4 listener observations of Pulsar, RabbitMQ and JMS carry no link, each listener span is a child of the publish span in the producer's trace, so their work counts in that trace, under the publishing route when the listener runs in the publishing service, under its destination otherwise. Perf Sentinel reads that link, from the nearest `CONSUMER` ancestor of an I/O span, and carries it as `link_trace_id` on the events of the consuming handler. The `explain` tree renders it as a `triggered by trace <id>` line, in the CLI, in `/api/explain/{trace_id}` and in the TUI. The HTML dashboard does not carry it, because its embedded spans have no such field.

The two traces are **not** merged into one. Merging would put a trace id on the consumer-side findings that does not contain those spans when pasted into Jaeger or Tempo. It would also make `serialized_calls` fire on consumer spans whose ordering belongs to the broker rather than to the caller, and inflate `chatty_service` on every asynchronous chain. In daemon mode the producer's window is also evicted after `trace_ttl_ms` (30 s by default), well under a normal broker lag, so a merge would only ever catch the fastest chains.

The consequence is that the structural detectors stay inside one trace. `excessive_fanout` and `serialized_calls` see the publishes on the producer side, which is where a publish loop is detectable anyway, and see nothing of the consumer side of the same message. Only the first link of a span is read, so a batch consumer that drains many producers names one representative producer trace. A link pointing back into the span's own trace is dropped, so a value in this field always means a trace boundary was crossed.

Producer-link resolution stops at the export request. Unlike endpoint ancestry,
the daemon does not retain `CONSUMER` link context between requests. The
`CONSUMER` ancestor must arrive in the same OTLP request and service index. The
default `BatchSpanProcessor` enqueues a parent span when it ends, after its
children, so a handler whose children end just before a scheduled flush ships
them in one batch and the consumer parent in the next. The link is then absent,
which is why the same handler can show the line on one run and not the next.

Only the OTLP path carries links. Jaeger models them as references and Zipkin v2 has none, so a trace imported from either format never has `link_trace_id` set.

## SQL tokenizer

The SQL normalizer uses a homemade tokenizer, a single-pass state machine, rather than a full SQL parser. A regex only collapses `IN (...)` lists once the scan is done. This trade-off keeps the binary small, avoids heavy deps and lets the tokenizer work across dialects.

- No semantic parsing: literals and UUIDs are replaced positionally, no AST.
- Query length: 64 KB cap, truncated at a character boundary before normalization to bound adversarial input memory.
- CTEs (`WITH ... AS (...)`) supported including nested.
- Quoted identifiers are preserved verbatim and digits inside them are not mistaken for literals: ANSI `"MyTable"` and MySQL `` `table` ``. The scan closes on the first delimiter, so a doubled-delimiter escape (`""`, `` ` `` `` ` ``) is not decoded.
- Dollar-quoted strings (`$$body$$`, `$tag$body$tag$`) collapse to `?`, including in function bodies.
- Numbers cover integers, decimals, exponents (`1e10`, `2.5e-3`) and hexadecimal (`0x1F2A`). A sign stays in the template (`-5` becomes `-?`), and a binary literal such as `0b101` keeps the digits after its `b`.
- A backslash inside a string follows the engine. Engines whose strings follow the standard read it as an ordinary character: PostgreSQL, CockroachDB and Vertica outside `E'...'` strings, SQL Server, Oracle, DB2, SQLite, H2, HSQLDB, Derby, Trino, Presto and Teradata everywhere. Every other engine, MySQL and MariaDB included, escapes with it, and so does an event that names no engine, the privacy-safe side. Three setups are read wrong: a MySQL server in `NO_BACKSLASH_ESCAPES` mode, a PostgreSQL server with `standard_conforming_strings` off, and a string ending on a backslash (`'C:\'`) in an event that names no engine. The string then runs on and masks the rest of the statement, or the content of a later string reaches the template.
- `CALL` statements normalize literal params, SQL expressions like `NOW()` and `INTERVAL '...'` are handled.
- SQL Server `[...]` identifiers are not special-cased (`[` is a normal character). Common ones like `[Order Details]` or `[Col1]` stay intact, while an all-numeric bracketed identifier such as `[123]` has its digits replaced with `?`. Treating `[` as a normal character keeps PostgreSQL array literals and subscripts (`ARRAY['a', 'b']`, `arr[1]`) correctly redacted.

**What stays verbatim in a template.** The template is what reports, the query API, the NDJSON archive and the Hub carry, so anything the normalizers leave in place travels with it:

- Text between double quotes is kept as an identifier, except on MySQL and MariaDB, where `"..."` is a string literal and is masked like `'...'`. The engine comes from the span's `db.system`, so input that does not carry it (native JSON, whose `operation` is a verb) keeps the identifier reading. A MySQL server in `ANSI_QUOTES` mode loses its double-quoted identifiers to `?`.
- SQL comments (`-- ...`, `/* ... */`) are not stripped, so the words they contain stay in the template.
- The HTTP path normalizer masks numeric segments and upper-case alphanumeric codes such as `K7QX2P` (`{id}`) and UUIDs (`{uuid}`), and drops the query string. Hex ids of 16 characters or more become `{id}` too. A code has at least 4 upper-case letters and digits that alternate at least twice or carry a run of 6 digits, so `UTF8` or `H264` stay. Any other segment stays as is, lower-case or mixed-case identifiers included: an email address, a username, a slug or an opaque token in the path reaches the template. A span that carries the URL template its instrumentation recorded (`url.template`, or the Micrometer `uri` tag) is grouped on that template instead, which names the variable.
- The endpoint a finding is attributed to (`source.endpoint`) comes from `http.route` when the instrumentation sets it, then from the Micrometer `uri` tag of a server span. Without either, the raw request path is kept, minus its query string, fragment and credentials, and its id segments are masked as in a template. An `http.route` template and the `source.endpoint` of a native-format input are kept as they are. A `uri` route is masked like the raw path, so a Micrometer pattern such as `/api/users/{name}` comes through unchanged while a literal number in it (`/api/reports/2024`) becomes `{id}`.

If a query normalizes incorrectly, open an issue with the raw SQL anonymized.

**Complementarity with pg_stat_statements.** Perf Sentinel sees per-trace patterns (N+1, redundant) that pg_stat_statements cannot. pg_stat_statements provides aggregate server-side stats (total calls, mean time) that Perf Sentinel does not track. Those stats drive rankings and the cross-reference only, never an energy, carbon or waste figure. Use both for full coverage.

## ORM bind parameters and N+1 vs redundant classification

ORMs that use named bind parameters (Entity Framework Core with `@__param_0`, Hibernate with `?1`) produce SQL spans where the parameter values are not visible in the `db.statement`/`db.query.text` attribute. Perf Sentinel sees the template with the bind placeholders but not the actual values.

This means that N+1 patterns (same query, different values) may be classified as `redundant_sql` (same query, same visible params) instead of `n_plus_one_sql` (same query, different params). Both findings correctly identify the repeated query pattern and the suggestion to batch or cache remains valid. When the placeholders are sanitized, the [sanitizer-aware classification](design/04-DETECTION.md#sanitizer-aware-classification) recovers `n_plus_one_sql` under the default `auto` mode from an ORM scope, from the table aliases of a SELECT Hibernate generated, or from timing variance. `redundant_sql` remains for hand-written SQL with steady latencies, under `never`, and under `strict` when nothing corroborates the ORM signal.

ORMs that inline literal values (SeaORM with raw statements, JDBC without prepared statements) produce spans with visible parameter values, enabling accurate N+1 vs redundant classification.

The same limitation applies to RPC (gRPC, Dubbo). A gRPC request payload lives in the protobuf message body, not in a span attribute, so N distinct calls to one method share a single empty-parameter template and read as `redundant_http` rather than `n_plus_one_http`. RPC spans are also modeled as outbound HTTP calls (they carry no statement or URL), so their findings surface under the `_http` types with HTTP-flavored remediation text. Only the outbound `SpanKind::Client` side is admitted (the inbound handler span carries the same `rpc.*` keys but is inbound work). See [INSTRUMENTATION.md](./INSTRUMENTATION.md#required-span-attributes).

## HTTP query-string redaction and N+1 visibility

N+1 HTTP detection depends on the varying request parameter being visible in the span. An N+1 loop that varies a path segment (`GET /api/orders/1`, `/api/orders/2`, ...) normalizes to `GET /api/orders/{id}` with distinct extracted params, and is detected. An N+1 loop that varies a query parameter (`GET /api/mock?seq=1`, `?seq=2`, ...) is only detected if the query string reaches the span intact.

Some instrumentations redact the query string before export. On .NET, `url.full` carries a redacted query by default: the runtime's own `System.Net.Http` activity redacts it on .NET 9 and later (disable with `DOTNET_SYSTEM_NET_HTTP_DISABLEURIREDACTION=true`), and the `OpenTelemetry.Instrumentation.Http` package redacts it before .NET 9 (disable with `OTEL_DOTNET_EXPERIMENTAL_HTTPCLIENT_DISABLE_URL_QUERY_REDACTION=true`). When the query is redacted, every call in the loop carries a byte-identical `url.full`, so Perf Sentinel sees the pattern as `redundant_http` (same URL repeated), not `n_plus_one_http` (same URL, different parameter). The varying parameter was destroyed upstream, so no trace consumer (Jaeger, Tempo, or any OTLP backend) can recover it, not just Perf Sentinel.

Both verdicts identify the repeated-call pattern and the suggestion to batch remains valid. To get `n_plus_one_http` on .NET specifically, either disable query redaction with the variable that matches the target framework, or model the varying identifier as a path segment rather than a query parameter.

## HTTP host grouping trade-off

The outbound-HTTP template keeps the callee host (`GET user-svc/api/x`), so two calls to the same path on different backend services stay separate groups instead of collapsing into a false `redundant_http`. The reverse cost is that a real N+1 can split when one backend is addressed with inconsistent host spelling within a trace. IPv4/IPv6 literals are dropped (load-balanced pod replicas keep deduping), a trailing DNS root dot is canonicalized (`svc.` == `svc`), and the host is lowercased. But a short name and its fully-qualified form (`user-svc` vs `user-svc.default.svc.cluster.local`) are not reconciled, so a loop that mixes both spellings against one backend can split into sub-threshold groups and go unreported. Likewise a per-item loop that fans out to distinctly-named backends on the same path (`GET shard-1/lookup`, `GET shard-2/lookup`, ...) is treated as distinct operations rather than one N+1, since those calls cannot be batched into a single endpoint. Emitting one consistent host spelling per callee keeps N+1 grouping intact.

## N+1 window: long pauses inside a loop

`[detection] window_duration_ms` (default 500 ms) is the largest pause allowed between two consecutive occurrences of one N+1 group. It keeps the same query repeated by unrelated steps of a long trace, such as a batch job or a long-lived consumer, from reading as a loop. A loop of slow iterations is reported however long it lasts, since its occurrences follow each other with no pause.

A group with one pause longer than the window is still dropped, for instance a loop whose iterations each make a 600 ms remote call between two queries. The whole group goes, even when the occurrences before the pause would form an N+1 on their own. The drop is counted rather than silent. A batch report adds an `n_plus_one_window_dropped` entry to `warning_details` with the count per event type. The daemon increments `perf_sentinel_n_plus_one_window_dropped_total{type}` and adds no warning to `/api/export/report`. A count is either a loop that pauses between iterations or one query repeated by unrelated steps, which the window is there to ignore: open the trace, and raise the knob if it shows a loop. The rationale is in [design 04](design/04-DETECTION.md#why-the-window-measures-pauses).

## Slow findings and waste ratio

Slow findings (`slow_sql`, `slow_http`) represent operations that are necessary but slow, not avoidable I/O. Therefore, slow findings do **not** contribute to the I/O waste ratio or the `avoidable_io_ops` count in the GreenOps summary. They still appear in the findings list with `green_impact.estimated_extra_io_ops: 0`.

The waste ratio measures how much I/O could be eliminated (N+1, redundant), while slow findings highlight operations that need optimization (indexing, caching) rather than elimination. Energy does not read `duration_us` either: a slow query weighs one operation in every energy figure, so a long query's host cost is not modelled.

## Session commands and waste ratio

Connection and session management statements follow the same rule for the same reason. A pooled driver emits one per connection checkout, so a request borrowing N connections shows N identical `COMMIT`, `SET` or `SELECT set_config(?, ?, false)` statements. The repetition detectors skip them (`normalize::sql::is_session_command`), so they never become an `n_plus_one_sql`, a `redundant_sql`, or a link of a `serialized_calls` chain: no batching, caching or parallelization remediation applies to transaction control.

They remain I/O operations and stay in `total_io_ops`, in per-service attribution and in the total carbon figure, because that work does happen. They do leave `avoidable_io_ops`, which is derived from findings. A deployment upgrading into this behavior therefore sees `io_waste_ratio` fall, along with `estimated_optimization_potential_kgco2eq` and the disclosed avoidable energy, with no change in application behavior. A `[thresholds] io_waste_ratio_max` calibrated before the change is looser than intended and should be re-baselined.

The exclusion is narrow by construction: it covers only what a driver emits once per connection checkout. Statements emitted once per row or per entity stay visible, because batching them is a real fix. `SELECT 1` is not treated as a pool ping (it normalizes to the same template as a select of any bare literal). Nor are `SHOW COLUMNS` (schema introspection, one per entity), `SELECT @@IDENTITY` (generated keys, one per insert), or Oracle's `BEGIN pkg.proc(?); END;` anonymous block (a stored-procedure call, and an N+1 of those is real).

## Score interpretation

The CLI renders a `(healthy / moderate / high / critical)` qualifier next to `io_intensity_score` and `io_waste_ratio` and the same classification ships in the JSON report as sibling fields `io_intensity_band` and `io_waste_ratio_band`. Reference tables live in the main README.

### Why these thresholds

| Band              | Anchor |
|-------------------|--------|
| IIS_MODERATE 2.0  | Rule of thumb, typical CRUD endpoint does 1-2 I/O ops |
| IIS_HIGH 5.0      | Equal by choice to the default `n_plus_one_threshold`, but not the same count: the IIS averages every I/O op per request, the detector counts repetitions of one normalized template, so an IIS of 5 does not imply an N+1 finding |
| IIS_CRITICAL 10.0 | The `indices.len() >= 10` severity escalation in `detect::n_plus_one`, same number tags `Severity::Critical` |
| WASTE_HIGH 0.30   | Matches the default `io_waste_ratio_max`. The gate is user policy and the interpretation is a fixed heuristic. They stay independent so a relaxed gate does not silently mute the signal |
| WASTE_CRITICAL 0.50 | At least half of analyzed I/O is avoidable waste |

### Stability contract

Enum values (`healthy`, `moderate`, `high`, `critical`) are stable across versions, so downstream consumers can branch on them. Numeric thresholds are versioned with the binary and may evolve. Consumers needing version-independent classification (e.g. a Grafana alert) should read the raw `io_intensity_score` / `io_waste_ratio` fields and apply their own bands.

### Per-detector severity

`Critical` / `Warning` / `Info` rules per detector live in [`docs/design/04-DETECTION.md`](design/04-DETECTION.md), with the per-detector thresholds (some config-tunable: `max_fanout × 3`, `chatty_service_min_calls × 3`).

## Fanout detection requires `parent_span_id`

Fanout detection (`excessive_fanout`) relies on the `parent_span_id` field to build parent-child relationships between spans. If the tracing instrumentation does not propagate parent span IDs (some older OTel SDKs or custom instrumentations), fanout detection will not produce findings.

Fanout findings, like slow findings, are **not** counted as avoidable I/O in the waste ratio. They represent a structural concern (too many child operations per parent) rather than eliminable I/O.

## Endpoint resolution is bounded

Within one OTLP request, `source.endpoint` is the outermost inbound HTTP route
in the contiguous parent chain of an explicitly named `service.name`. Parent
indexes span every `ResourceSpans` block for that service but are keyed by both
trace id and span id, so they neither collide across traces nor cross into a
caller service. An anonymous resource cannot prove that two blocks belong to
the same service and therefore uses only the nearest route in its own block.

With no route on that chain, the outermost application `code.*` frame names the
entry point. With no frame either, the destination of the nearest CONSUMER span
does, as `<system> <destination>` (`rabbitmq crm.dossiers`),
`messaging.destination.template` before the name and the system spelling
lowercased. A consumer span without `messaging.system`, as the Spring listener
observations of Pulsar, RabbitMQ and JMS emit it, takes its system from a
Spring listener key or `peer.service = RabbitMQ`, else `unknown` once a
destination attribute shows it is messaging, and its destination from the span
name when no attribute holds one and a key names the broker
([INSTRUMENTATION.md](./INSTRUMENTATION.md#required-span-attributes)). A Spring
Integration handler span is `CONSUMER` too but in-process, so it names nothing
and the walk goes on. A listener in the service that published the message is
a child of the publish span, so its work keeps the publishing route, and its
queries share one trace with that request's: Spring Boot 4 listeners on three
destinations running the same SELECT gave one finding of 18 occurrences on
`/batch`. In a service that only consumes, the same listeners name three
endpoints in one trace, and their 18 occurrences still form one finding, named
after the destination with the most occurrences, the first in lexicographic
order on a tie, so that its signature does not depend on span order. What the destination holds depends on the instrumentation. Under
its default messaging conventions, the OpenTelemetry Java agent's
`spring-rabbit` consumer spans carry the routing key, its `amqp-client`
delivery spans only the exchange, so a service reading one exchange through
the latter alone collides again under that name. A destination flagged
temporary or anonymous, a server-named `amq.gen-*` or `spring.gen-*` queue,
a placeholder in angle brackets such as `<default>` (which instrumentations
emit for a default exchange), or one holding `?`, `#` or `@` names no stable
origin and leaves `"unknown"`. An instrumentation may set neither flag (the
OpenTelemetry Java agent among them), which is why the server-generated names
are filtered as well. Jaeger and Zipkin follow the same order.

In daemon mode, valid sampled OTLP span ids, parent links, inbound routes and
consumer destinations from explicitly named services are also retained in the
`TraceWindow`. Anonymous context is not retained across exports. This bounded
context lets a route or a consumer span that arrives in a later export repair
an earlier I/O event, the usual case for a consumer, which ends after the
children it wraps, without creating a synthetic event or incrementing I/O
metrics. The event ring, retained route contexts, retained consumer
destinations and ancestry index are each capped by `max_events_per_trace`, and
all share the trace LRU and TTL. A retained consumer destination only fills
what no route and no resolved ancestor answers. An endpoint an I/O event
carries that no retained route confirmed, a frame or a destination, is cached
unproven: it names what nothing proven does and never outranks a nearer route.
At an ancestry cap of one, a retained destination also stops the sole retained
route from being guessed. Frames on spans without I/O are not retained across
exports, so a trace split across exports may show a destination where a single
export would show a frame. Every ancestor walk stops after exactly eight hops.

Attribution can therefore still degrade to the nearest proven route or
`"unknown"` after invalid identifiers, a missing `service.name`, sampling, the
eight-hop limit, per-trace rotation, LRU eviction or TTL expiry. Batch commands
do not retain context between separate export requests. Increasing caps or
retention can recover more late context, but raises the bounded memory envelope.

## `rss_peak_bytes` on Windows

The `perf-sentinel bench` command reports peak RSS (Resident Set Size) using platform-specific APIs. On Windows, this metric is reported as `null` because the current implementation uses Unix-only `getrusage()`. The throughput and latency metrics work on all platforms.

## Upstream sampling and detection accuracy

Upstream sampling is applied before Perf Sentinel, in the SDK or the collector. It is separate from the daemon's own `sampling_rate` knob, covered below.

Head-based sampling keeps or drops a whole trace at its root. Traces that are kept arrive complete, so the per-trace detectors (`n_plus_one`, `chatty_service`, `excessive_fanout`, `pool_saturation`, `serialized_calls`) stay correct on the traces Perf Sentinel does see: an N+1 inside a kept trace is still fully visible. What aggressive head-based sampling (the common 1% to 10% used in production, for cost) degrades is coverage, not per-trace structure:

- **Rare patterns may never appear.** A pattern that only occurs in a small fraction of traffic can be sampled out entirely and never reach detection.
- **Aggregates are computed over a non-representative subset.** The I/O waste ratio and the Prometheus counters reflect only the sampled traces, so they cannot be read as whole-traffic figures.
- **Cross-trace correlation effectively stops firing.** The [cross-trace correlator](#cross-trace-correlation) needs a finding pair to recur (`min_co_occurrences`, default 5) inside its window. At low sampling rates the repeated co-occurrences rarely survive, so the correlator stays quiet even when the underlying coupling is real.

Perf Sentinel does not inspect the W3C `sampled` flag and cannot tell a complete trace from a head-sampled survivor. It treats whatever arrives as the full trace.

Recommendations:

- For CI quality gates, run batch mode (`perf-sentinel analyze`) on fully captured traces. A gate should not decide on 1% of traffic.
- In the daemon, if you must sample for cost, prefer tail-based sampling at the collector. Tail-based keeps whole traces too, and lets you choose which ones. Slow and error traces are not enough, since a fast N+1 is neither: add a `span_count` policy, as in [INSTRUMENTATION.md](./INSTRUMENTATION.md#sampling-and-filtering).
- Better still, do not sample the branch that feeds Perf Sentinel at all. Sampling bounds what a trace store retains, and Perf Sentinel retains nothing beyond a per-trace in-memory window, so a second collector pipeline exporting to the daemon without the sampler costs storage nothing. See [HELM-DEPLOYMENT.md](HELM-DEPLOYMENT.md#collector-sampling-and-what-reaches-the-daemon) for the layout.
- Tail-based sampling does not fix the aggregates, only the per-trace structure. Worse for interpretation, the `errors`, `slow` and `span_count` policies bias retention toward heavy traces, so the surviving sample is not representative and no single factor corrects it. Do not publish a waste ratio or a carbon figure computed behind a sampler as a whole-traffic number, and treat `disclose` output from a sampled window as an understatement.

## Sampling in daemon mode

This is Perf Sentinel's own sampling knob, applied after ingestion, distinct from the upstream sampling described above. When `sampling_rate` is set below 1.0 in the `[daemon]` configuration, Perf Sentinel randomly drops traces to reduce resource usage. This means:

- Some N+1 or redundant patterns may go undetected
- The waste ratio is computed only over sampled traces and may not represent the full traffic
- Prometheus metrics (`perf_sentinel_traces_analyzed_total`) reflect only sampled traces

For accurate detection, use `sampling_rate = 1.0` (the default) or sample at the collector level where you have more control.

Unlike upstream sampling, this one the daemon can see. Below 1.0 it emits a `tuning` entry in `Report.warning_details` on every `/api/export/report` call, naming the rate and stating which numbers describe a sample. What that covers is narrower than it first looks. The drop is a uniform hash over trace ids with no policy bias, so a ratio built from sampled traces on both sides (the I/O waste ratio in particular) stays a consistent estimate, a ratio of sums over a uniform trace sample. So does the database waste, which is host energy multiplied by such a ratio. The absolute counts are what shrink, along with coverage. Spans an SDK or an exporter loses under load shrink them further, so every count is a lower bound. An aggressive rate is still the wrong setting for a report you intend to publish, because a pattern that never gets sampled contributes nothing to either.

## Maximum events per trace

In streaming mode, each trace holds at most `max_events_per_trace` events (default: 1000) in a ring buffer. If a trace generates more events, the oldest are dropped. This can cause:

- Missed N+1 patterns if the repeated operations fall outside the retained window
- Undercounted occurrences in findings

For traces with very high event counts, increase `max_events_per_trace` or investigate why a single trace generates so many operations.

## Long-running traces and TTL eviction in daemon mode

The streaming detector window evicts a trace when it has been inactive for `trace_ttl_ms` (default 30s). "Inactive" means no span event for that `trace_id` was ingested within the TTL. The active TTL is reset on every span ingest, so a trace that emits a span every <30s stays alive indefinitely.

But a trace that emits sparse, gap-heavy spans (e.g. a long batch job emitting one span every 60s, or a long-polling websocket) will be evicted between bursts. A late span with the same `trace_id` arriving after eviction creates a new trace bucket. The previous events are gone. Threshold-driven detections that rely on co-located spans within one trace (`n_plus_one`, `chatty_service`, `excessive_fanout`, `pool_saturation`, `serialized_calls`) will silently underreport because each fragment falls below the per-trace threshold.

Mitigations, in order of precision:

- **Increase `trace_ttl_ms`** if you know the maximum expected gap between bursts (`[daemon] trace_ttl_ms = 120000` for 2 minutes). Memory grows with `max_active_traces`, not with TTL, so a longer TTL costs nothing as long as your traffic shape does not blow past the LRU cap.
- **Use batch mode** (`perf-sentinel analyze`) on a captured trace dump for off-line investigation. Batch correlation has no TTL boundary. The entire trace is correlated in a single pass.
- **Shorten the upstream trace.** If a trace is conceptually long because it spans multiple user actions, consider splitting it at the application level (one trace per logical request).

This is a property of the streaming window, not a bug. Real-time detection on a bounded ring buffer always trades trace duration against memory. The daemon picks 30s as a default that fits typical request-response shapes (HTTP API, RPC).

## Analysis backpressure and load shedding

detect+score run on a single dedicated analysis worker, decoupled from the ingestion / eviction `select!` loop by a bounded channel (1024 batches). The loop enqueues evicted and expired batches without blocking, so a slow analysis pass cannot stall ingestion or delay TTL eviction. The trade-off is that when analysis cannot keep up with sustained load, the queue fills and whole batches are **shed**. Shedding is explicit and metered, not silent:

- `perf_sentinel_analysis_queue_depth` exposes the current backlog. A sustained nonzero value means the worker is falling behind.
- `perf_sentinel_analysis_shed_batches_total` and `perf_sentinel_analysis_shed_traces_total` count what was dropped. Alert on `rate(perf_sentinel_analysis_shed_batches_total[5m]) > 0`.

A shed batch is dropped from detection entirely: its findings are never emitted and the cross-trace correlator never sees it. Because Perf Sentinel surfaces *recurring* patterns, a shed N+1 or chatty path is normally re-detected on the next request once the worker catches up. If you see sustained shedding, the daemon is undersized for the trace volume: scale out (shard by `trace_id`), raise `sampling_rate` headroom, or reduce per-trace cost upstream.

Shedding is the response to *overload*, not to *failure*. If the analysis worker itself stops (e.g. a detector panics on a pathological trace), the daemon does not stay up analyzing nothing: it exits with an error so a supervisor (Kubernetes, systemd) restarts the process. This is the same fail-loud behavior the older inline-detection design had when a panic crashed the whole daemon. Any batch enqueued in the brief window before exit is counted as shed rather than lost silently.

A graceful shutdown does **not** shed: it drains the window and joins the worker so every in-flight batch is analyzed before exit.

Analysis shedding is separate from archive retention. The per-window disclosure archive (`daemon/archive.rs`, the NDJSON that `disclose` later aggregates) has its own bounded channel with an explicit drop-on-full policy. Under sustained load, or if the writer task falls behind on disk I/O, whole windows are dropped from the archive even when their findings were analyzed and served on the live endpoints. Every drop is logged and counted on `perf_sentinel_archive_windows_dropped_total`, and that counter is the only witness after the fact. The hash chain advances only on successful writes, so a dropped window leaves no hole in `seq` and hash verification cannot reveal it. The counter itself has two blind spots. A writer task that dies discards its queued backlog, up to 256 windows, with no increment. A hard kill (SIGKILL, OOM) that lands before the drain finishes loses windows the same silent way. A graceful shutdown does drain and join the archive channel, exactly as it drains the analysis worker, so the backlog is flushed on a clean exit. What a clean exit cannot restore are the windows already dropped before it, and a write that fails during that final flush is still lost. The archive is best-effort (public transparency, not regulatory-grade), so treat it as a sampled record rather than a complete ledger, and read a nonzero drop rate as an archive that under-reports the period.

## Daemon state model: in-memory, single-process, no shared state

The daemon's correlation state is entirely in memory: a 30s rolling window (`trace_ttl_ms`) over a 10,000-trace LRU (`max_active_traces`), both tunable under `[daemon]`. There is no persistence layer, no write-ahead log, no snapshot, no disk spill. This shapes three operational properties.

**A graceful shutdown drains, an ungraceful kill does not.** On a clean shutdown the daemon drains its window through detection before exiting. Both SIGINT (Ctrl+C) and, on Unix, SIGTERM trigger this drain, so a normal Kubernetes pod termination (rolling update, scale-down) flushes the in-flight window instead of dropping it. An *ungraceful* death still loses it: SIGKILL (the kubelet's forced kill after the termination grace period), an OOM kill, or a process crash skips the drain and drops the in-flight traces, up to one full window, with no recovery.

The practical impact is small. What is in flight at that moment is incomplete traces (they have not hit their TTL, so they may still be receiving spans). Perf Sentinel also surfaces *recurring* patterns: an N+1 or a chatty path that the dropped window would have flagged reappears on the next request and is caught by the new process within seconds. The trace data is not lost either: it lives upstream in your collector or trace store. Runtime acknowledgments are file-backed and survive (see [StatefulSet mode](./HELM-DEPLOYMENT.md#statefulset)). The one place a gap is visible is the opt-in per-window NDJSON archive, which misses the window that was in flight at the kill. If that matters, keep `trace_ttl_ms` short, or run gates in batch mode where there is no window to lose.

**Replicas do not share state.** Each daemon instance is independent: its own window, its own metrics, its own correlator. The Helm chart exposes `workload.replicas`, but there is no leader election and no shared store. Two replicas analyzing the same service compute two partial pictures, never a merged one. Prometheus counters are per-replica and must be aggregated at the PromQL layer.

**Correlation assumes co-located spans.** The per-trace detectors and the [cross-trace correlator](#cross-trace-correlation) are a per-process structure. They assume every span of a given trace, and every related trace, lands in the same daemon. The consequences for scaling out:

- **Per-trace detectors** (`n_plus_one` and friends) are correct under multiple replicas *only* if the collector load-balances by `trace_id` so all spans of a trace reach the same instance. The OTel Collector `loadbalancingexporter` with `routing_key: traceID` does this, and the [sharded topology](./HELM-DEPLOYMENT.md#deployment-default) relies on it.
- **Cross-service correlation** has no distributed answer today. It only sees what one process buffers, so it must run on a single daemon that receives all the relevant services, or you accept partial correlation. Routing by `trace_id` does not help here, because cross-service correlation spans *different* traces.

## Detection ledger: what a count covers

Since 0.37.0 the daemon counts how many times it detected each finding signature per UTC day, served on [`GET /api/detections`](QUERY-API.md#get-apidetections) and pushed by `[daemon.hub_export]`. The count is exact for what the daemon analyzed, and says nothing about what it did not see. Read it with these limits.

**The unit is one emitted finding.** A detection is counted each time detection emits a finding with a signature, before the findings ring, the Hub export and the acknowledgments see it. `max_retained_findings` (even `0`), ring eviction, the one-hour suppression of `[daemon.hub_export]` and acks leave the count unchanged. The `seen_count` of `/api/findings` stays what it was: the detections the ring still retains, not a volume. Consequences:

- An acknowledged finding still counts, as its waste stays in `io_waste_ratio`.
- One trace can yield several findings of one signature, and each counts: `redundant_*` findings with different parameters, `excessive_fanout` and `serialized_calls` once per parent span, one finding per grouping value.
- Slow findings across traces and those of the sliding slow window count, with 0 avoidable I/O.
- A trace fragment analyzed again after [TTL eviction](#long-running-traces-and-ttl-eviction-in-daemon-mode) counts as the detector emitted it.
- `extra_io_ops` is the exact sum of each detection's `green_impact.estimated_extra_io_ops`, not the count times one representative. It is absent when green scoring is off.

**Strict mode, no persistence.** The ledger lives in memory only. Every stop of the daemon, clean or not, is a gap: nothing is analyzed while it is down, and it cannot tell whether the collector replayed spans meanwhile. Each start opens a new ledger with a new `ledger_id`, and its first day carries `gap = true`. A graceful shutdown sets `gap = true` on the current day after the last batch is analyzed. A day the daemon stopped before midnight is never sealed, so it stays incomplete for good. The ledger keeps `[daemon.detections] retained_days` days (8 by default): a reader that does not come back within that span loses the oldest ones.

**No extrapolation.** The counts cover what reached detection. Each day reports the lowest `sampling_rate` in force, the traces the analysis shed (`shed_traces`) and the OTLP requests refused for a full queue or memory pressure (`ingest_rejected`). None of them is added back into the counts. A new signature past `max_signatures_per_day`, or one longer than 1024 bytes or holding a control character, counts in the day's overflow, without its signature.

**Some losses are not reported.** Ingest losses that no metric counts today leave no mark on the day: an OTLP HTTP body refused with `413`, an oversized gRPC message, a line dropped on the JSON socket, the events a trace loses past [`max_events_per_trace`](#maximum-events-per-trace). With one of them, a day can read complete and still be a lower bound.

**Several pods behind one Service.** Each daemon keeps its own ledger. A Hub that polls a Service reaches one pod per request, so it never reads every pod's ledger, and it flags the counts it builds from them as incomplete (`multi_instance`). Two setups give complete counts: one Hub source per pod, each polling that pod's own address, or `[daemon.hub_export]` on every pod, so each pod pushes its own ledger and the Hub adds them up. See [HELM-DEPLOYMENT.md](./HELM-DEPLOYMENT.md#detection-counts-with-several-pods).

**What `below_threshold_passes` covers.** It counts the runs of a watched signature that stayed under its threshold, and it can miss some. A fanout signature built on the dominant child template matches only part of its parents. A serialized parent outside the trace is skipped. The watch list is lost on a daemon restart until the next push reply, and a daemon the Hub only polls gets no list. A cross-trace slow finding takes its service and endpoint from its worst span, so the same template under another endpoint is not counted. All of these give missed passes, never false ones.

**What counting passes costs.** The daemon counts passes only while the Hub's watch list holds signatures, that is while a thresholded fix awaits confirmation. An empty list costs nothing. On the 10k-event synthetic bench corpus, detection takes 5.9 to 6.6 % longer with ten watched signatures across kinds, 5.4 to 6.3 % with ten slow ones, and about 35 % longer with every thresholded signature of the corpus watched. Most of it is the check of each trace's service and endpoint against the list, which every trace pays.

## Field length limits at ingestion

All ingestion boundaries (OTLP, JSON, Jaeger, Zipkin) truncate string fields to prevent unbounded memory growth from oversized attributes. Limits: `service` 256 bytes, `operation` 256 bytes, `target` 64 KB, `url_template` 64 KB, `source.endpoint` 512 bytes, `source.method` 512 bytes, `timestamp` 64 bytes, `trace_id`/`span_id` 128 bytes. Truncation preserves UTF-8 char boundaries. Fields within the limit are untouched (zero-copy fast path).

## Binary size

The release binary targets < 15 MB with `lto = "thin"`, `strip = true` and `panic = "abort"`. The embedded carbon intensity table and OTLP protobuf support contribute to binary size. If you need a smaller binary and do not use OTLP ingestion, building with feature flags (future work) could reduce size.

## HTML dashboard: CSV formula-injection guard

Every cell in the CSVs exported by the HTML dashboard's per-tab **Export CSV** button is checked against OWASP CSV injection. If the first character of a cell is `=`, `+`, `-`, `@`, or a horizontal tab (`\t`), a single apostrophe is prefixed so Excel, LibreOffice Calc and Google Sheets display the literal text rather than evaluate it as a formula on open. The prefix is invisible in the spreadsheet view and does not alter the data for consumers that parse the CSV as plain text. Triggers are only neutralized at position 0, so a legitimate template like `abc=def` still exports unchanged.

## No authentication (TLS available, auth not built-in)

Perf Sentinel does **not** implement authentication on its ingestion endpoints. By default, the daemon binds to `127.0.0.1` (loopback only), which is safe for single-machine deployments.

TLS is supported on the OTLP gRPC and HTTP listeners via the `[daemon] tls_cert_path` and `tls_key_path` configuration fields. When both are set, the daemon serves OTLP and `/metrics` over TLS. The JSON unix socket and Prometheus `/metrics` scraping are not separately configurable: `/metrics` shares the HTTP port and inherits its TLS setting. See [`docs/CONFIGURATION.md`](CONFIGURATION.md) for the full reference.

If you expose Perf Sentinel to a network:

- Enable TLS via `tls_cert_path` and `tls_key_path` to encrypt traffic in transit
- Use network policies (Kubernetes `NetworkPolicy`, Docker network isolation, firewall rules) to restrict access
- For authentication, place Perf Sentinel behind a reverse proxy (nginx, envoy) that handles bearer tokens or mTLS client certificates
- Route traces through an OpenTelemetry Collector with its own auth extensions and forward to Perf Sentinel on a trusted internal network

Never expose Perf Sentinel directly to untrusted networks without at minimum TLS enabled and network-level access controls in place.

### The read gate is one shared key

`[daemon] require_read_key = true` puts every read of the query API behind `[daemon] read_api_key` (or the write key a route already takes), see [QUERY-API.md](QUERY-API.md#read-gate). It is a single shared secret, not an identity: whoever holds it reads every service's findings, traces and reports, and the daemon cannot tell one reader from another or scope one to a team. Per-person or per-team reads belong to a proxy in front, or to PerfSentinelHub. The gate covers the query API alone: OTLP ingest, `/metrics`, `/health` and the JSON socket stay as before. Every reader then needs the key, and a JetBrains plugin release that sends no per-endpoint credential gets `401` on every refresh, so do not turn the switch on for a daemon developers' IDEs read before the plugin installed there can send one.

### JSON socket hardening

The Unix-domain JSON socket (`[daemon] json_socket`) defends against local-user attacks on a multi-tenant host with three mechanisms:

- **Permissions `0o600`** are applied right after `bind()`. Other local users cannot connect to inject events. Setting the umask before `bind()` would need unsafe code, so the socket carries the default mode for the instant between the two calls.
- **Ownership pre-check**: before the daemon unlinks a stale socket at the configured path, it calls `symlink_metadata()` and removes the entry only if it is a socket the daemon's own user owns. A symlink, a regular file or another user's socket stops startup. This prevents a local attacker with write access to the socket's parent directory from pointing `json_socket` at a victim file (e.g., `/etc/passwd`) and having the daemon's startup `remove_file()` delete it, or from planting their own socket at the path before the daemon starts.
- **Fail closed**: an entry the pre-check refuses, a failed `bind()` or a failed `chmod` stops the daemon at startup with `failed to bind JSON socket`, instead of leaving it running without the socket while producers keep writing to whoever holds the path. A missing parent directory is the one exception: the listener is disabled and the daemon starts, the expected case in a `FROM scratch` image with no `/tmp`.

These defenses only matter when `json_socket` lives in a directory writeable by other local users. If you put the socket in a daemon-owned directory (`/var/run/perf-sentinel/` with `0o700`), the surface is already closed at the filesystem level.

### JSON socket per-connection payload budget

`[daemon] max_payload_size` (default 16 MiB) caps individual NDJSON batches submitted through the JSON socket. A single connection may stream multiple batches before closing and the daemon tolerates up to 16× `max_payload_size` per connection before truncating the stream. At the default setting this means one connection can transfer up to 256 MiB of trace data.

The factor accommodates clients that emit many small batches over a single long-lived connection (e.g. a sidecar shipping a buffered queue after a flush), without exposing the daemon to memory exhaustion from an attacker. A client that needs more than 16× the configured batch size should open a new connection. The cap cannot be disabled.

### TLS handshake concurrency cap

The OTLP gRPC listener caps concurrent in-flight TLS handshakes at 128 (`TLS_MAX_INFLIGHT`) and refuses a handshake past the cap. It also holds at most 512 live connections, plain or TLS (`GRPC_MAX_CONNECTIONS`), closing one past the cap at accept, and pings each connection every 30s over HTTP/2, closing it when no answer comes within 10s, so idle or dead peers do not keep their slot. Each connection is also asked to close after 2 minutes and dropped 10s later, which frees the slot of a peer that connects and never speaks HTTP/2. The OTLP HTTP and API listener counts a handshake against its 512 live connections, plain or TLS (`HTTP_MAX_CONNECTIONS`). Handshakes run in dedicated tasks so a single stalled peer cannot block the accept loop. The caps bound fds, rustls buffers and task slots against a handshake flood. A 10s handshake timeout (`TLS_HANDSHAKE_TIMEOUT`) drops peers that complete TCP but never send a `ClientHello`. The caps are not configurable, and the gRPC one mirrors the Unix JSON socket listener budget.

## Query-API subcommands: endpoint value must be trusted

The `tempo` and `jaeger-query` subcommands both make outbound HTTP requests to a user-supplied backend endpoint. One constraint to know:

- **`--endpoint` is trusted input.** The validator rejects non-`http(s)` schemes and credential-embedded URLs (`user:pass@host`), but it accepts loopback, RFC 1918, link-local, and cloud-metadata targets (`169.254.169.254`). In a single-user CLI invocation this is the expected behaviour (dev-local setups, port-forwarded backends, etc.). In CI pipelines where the endpoint could be sourced from an external PR or an untrusted environment variable, sanitize the value upstream before invoking the subcommand.

### Auth headers

Both subcommands support an optional `--auth-header "Name: Value"` flag that attaches a single custom header to every backend request. Use it for Bearer tokens, Basic Auth, or custom API-key headers. The parsed value is marked `sensitive` so hyper redacts it from debug output and HTTP/2 HPACK tables, and the subcommand never logs the value. Examples:

```bash
perf-sentinel jaeger-query --endpoint https://jaeger.prod \
  --service order-svc --lookback 1h \
  --auth-header "Authorization: Bearer ${JAEGER_TOKEN}"

perf-sentinel tempo --endpoint https://tempo.prod \
  --service order-svc --lookback 1h \
  --auth-header "X-API-Key: ${TEMPO_KEY}"
```

Validation (rejected at parse time with a dedicated exit code):

- Raw input must be under 8 KiB.
- Name and value must be non-empty after trimming.
- Value must be valid HTTP per RFC 7230 (no CR, LF, or non-visible ASCII).
- Header name must not be `Host`, `Content-Length`, `Transfer-Encoding`, `Connection`, `Upgrade`, `TE`, or `Proxy-Connection`. These framing and authority headers are blocked to prevent request smuggling and cache poisoning via an untrusted environment variable expansion.

### `--auth-header-env NAME`: ps-safe alternative

Both subcommands also accept `--auth-header-env NAME`, which reads the header line from the named environment variable instead of from `argv`. This avoids `ps`/`/proc/<pid>/cmdline` exposure. The env var value must already be in `Name: Value` curl format. `--auth-header` and `--auth-header-env` are mutually exclusive at the clap level.

```bash
export JAEGER_AUTH="Authorization: Bearer ${JAEGER_TOKEN}"
perf-sentinel jaeger-query --endpoint https://jaeger.prod \
  --service order-svc --lookback 1h \
  --auth-header-env JAEGER_AUTH
```

Caveats shared by both flags:

- Only one header is supported per invocation. If you need Basic Auth and an additional tenant header, compose the flag with the primary auth scheme and set the secondary one at the proxy layer.
- Setting `--auth-header` together with an `http://` endpoint emits a `tracing::warn!` because the credential would travel in cleartext. Prefer `https://` whenever the backend supports it.

## Carbon estimates accuracy

See also [SOURCES.md](SOURCES.md): every source cited in this section, with its status, how much of it was read and what it establishes.

Perf Sentinel uses an I/O → energy → CO₂ proxy model to estimate the carbon footprint of analyzed workloads. The chain has three steps and an inherent margin of error at each:

1. **I/O operations → energy**: each I/O op the emitting service issues (SQL query, HTTP call) is multiplied by a fixed `ENERGY_PER_IO_OP_KWH` constant of `0.0000001 kWh` (~0.1 mWh). This is **not measured**: it is an order-of-magnitude approximation. Every rung of the ladder, the I/O proxy included, prices the emitting service's own host for each operation it issues: CPU, memory and network stack on that host. The callee (database server, broker, downstream service) is never in it. Database and broker host energy enters a report only through a declared or measured source: `[green.alumet.database]`, `[green.database_static]`, `[green.alumet.broker]` or `[green.broker_static]`. SQL verb weights and HTTP tiers rank operation classes. They are relative weights set by judgement, not measured ratios, and they bill no database host.
2. **Energy → CO₂**: energy is multiplied by a per-region grid carbon intensity (gCO₂eq/kWh) taken from Ember yearly data for national grids (generation-based) and from consumption-based zonal sources for subnational rows (North America, Brazil BR-CS), see [docs/METHODOLOGY.md](METHODOLOGY.md#operational-co2), with a per-provider PUE applied (AWS 1.15, GCP 1.09, Azure 1.17, Generic 1.5). The three provider PUEs are not strictly comparable in scope. AWS publishes a global fleet average for calendar year 2024, GCP a global fleet trailing-twelve-month average for 2024, and Azure an FY25 (July 2024 to June 2025) figure for its owned-and-controlled facilities only (leased and colocation are excluded). The cross-window gap is around 12 months and the scope difference is around a few percent of the fleet. Each of the three is a fleet average, and one region can sit further off: AWS Regions went from 1.07 to 1.46 in 2024, beyond the ×/÷1.05 provider PUE factor of the carbon bounds ([design 05](design/05-GREENOPS-AND-CARBON.md#pue-values)).
3. **Embodied carbon (`M` in SCI v1.0)**: hardware manufacturing emissions amortized at a configurable default of `0.001 gCO₂/request`. Region-independent.

### Uncertainty: bounds derived term by term

Every CO₂ estimate is reported as `{ low, mid, high }`. The bounds are derived term by term under the model named in `co2.uncertainty_model`, `ghg_lognormal_bounds_v3`, which follows the lognormal convention of the GHG Protocol guidance *Quantitative Inventory Uncertainty*: each factor `k` reads as an approximate 95% geometric interval, `[mid / k, mid × k]`. Inside a term the factors multiply as independent lognormal variables, and between terms the bounds add. [METHODOLOGY.md](METHODOLOGY.md#carbon-bounds) gives the two rules and the orders of magnitude, and [SCHEMA.md](SCHEMA.md#carbon-bounds-v19) the factor table.

The note printed by the CLI and the TUI points here. The per-term spans are:

- **Operational term**: about ×10 on the uncalibrated I/O proxy. With the annual grid table and a provider or generic PUE, that is ×/÷10.4 to ×/÷10.5, against about ×/÷2.2 to ×/÷2.3 on a calibrated proxy or cloud SPECpower, about ×/÷1.8 to ×/÷1.9 on Redfish, and about ÷1.8 to ÷1.9 below and ×3.7 to ×3.8 above on RAPL, whose high side covers the wall energy the counters miss, up to a gap of ×3.3 (see [What software-only attribution covers](#what-software-only-attribution-covers)).
- **Embodied term**: ×/÷3 on a coefficient you declare, for the server footprint and lifetime. On the `0.001 g/req` default it is about ×/÷36, because the default also assumes about 8 req/sec per server and that rate takes a factor of 30 ([derivation](design/05-GREENOPS-AND-CARBON.md#request-rate-behind-the-default)). This term can make up most of `co2.total`, so set `[green] embodied_carbon_per_request_gco2` from your own servers and traffic ([how to compute it](CONFIGURATION.md#computing-your-embodied-carbon-value)): any value other than the default takes the narrower factor. `co2.avoidable` leaves it out. Up to `ghg_lognormal_bounds_v2`, the default took ×/÷3 too.
- **Transport term**: asymmetric, ÷40 below and ×1.475 above, from the sourced 0.001 to 0.059 kWh/GB range around the fixed 0.04.
- **Database and broker host terms**: about ÷1.9 and ×3.8 for an Alumet measurement (a RAPL reading, as on the operational term), ÷2.3 and ×1.6 for a declared ceiling (an upper bound), ×/÷2.3 for hosts priced on their CPU.

The total band therefore depends on the share of each term, and the bounds can sit asymmetrically around `mid`. A figure dominated by the uncalibrated proxy is trusted to an order of magnitude at best, not to a percent. Refining the grid intensity barely narrows it while the energy comes from the proxy, since the energy factor of 10 dominates.

**These bounds are not a statistical confidence interval.** Most factors are judgement (the `basis` column of the factor table says which), no published study bounds the energy of one I/O operation, and the reference tools publish point estimates. The true value on unusual I/O workloads (mixed SQL + HTTP, cache-heavy paths, custom storage engines) may fall outside `[low, high]`. On light, ordinary work it can also fall below the low bound. In the OpenTelemetry Demo, all services together drew 175 J of CPU energy for 6,410 user requests without tracing, about 27 mJ per request ([Perdigão Batista et al. 2026](SOURCES.md#perdigão-batista-et-al-2026)). With one operation or more per request, an operation there costs less than 36 mJ on average, a tenth of the proxy's 0.36 J. That is CPU energy read by RAPL, and the rest of the server would add to it. No single coefficient fits every kind of operation either: on one server, file system operations took from 4 mJ to 1.9 J each depending on the workload, idle power and disk included ([Sehgal et al. 2010](SOURCES.md#sehgal-et-al-2010)). Those run on the storage machine, so they are not the operations the proxy prices, but their spread is wider than the ×100 between the two bounds. Use the range to gauge *order-of-magnitude* plausibility, not as a probabilistic bound. A bound over many requests and a bound per request also differ: random errors average out over many requests, the bias of a coefficient does not.

Reports written before the model carry no bounds of this kind, and a disclosure omits its period bounds when any window predates the model (see [SCHEMA.md](SCHEMA.md#carbon-bounds-v19)).

### SCI v1.0 semantics: numerator vs intensity

The `co2.total` field holds the **SCI v1.0 numerator** `(E × I) + M`, summed over all analyzed traces (a **footprint**, absolute emissions). The per-functional-unit **intensity** score that the SCI specification calls "SCI" is emitted alongside it on `co2.sci_per_trace`:

```
co2.sci_per_trace.mid = co2.total.mid / analysis.traces_analyzed
```

The functional unit R is declared on `co2.functional_unit` (`"trace"`). Both views are kept because they answer different questions: the footprint sizes the absolute impact, the intensity normalizes it per unit of work. The `methodology` field on each `CarbonEstimate` tags the semantic:

- `co2.total.methodology = "sci_v1_numerator+transport"`: the `(E × I) + M + T` footprint over analyzed traces. `"sci_v1_numerator+transport+hosts"` on a daemon window scored with a database or broker host source configured, whose in-total host carbon joins the footprint. Legacy reports can carry `"sci_v1_numerator"`.
- `co2.sci_per_trace.methodology = "sci_v1_intensity"`: the per-R intensity `((E × I) + M) / R`, R = 1 trace.
- `co2.avoidable.methodology = "sci_v1_operational_ratio"`: `operational × (accounted_avoidable_io_ops / accounted_io_ops)`, a region-blind global ratio that excludes embodied carbon. Both sides leave out the operations whose span resolved no region. `"sci_v1_operational_ratio+hosts"` on the same windows, which add each in-total host term times its own SQL or messaging waste ratio.

### Avoidable is an attributional share, not a saving

`co2.avoidable`, both disclosure waste tiers and the database and broker waste figures assign to the avoidable operations a share of the energy of the window, in proportion to their count. In the terms of the UNEP/SETAC LCA glossary (2011, p. 132-133), that is an attributional allocation, not a consequential estimate of what changes after a fix. Three points separate the two:

- **Idle power stays unless capacity is freed.** A server draws a large share of its full-load power at zero load: about half in 2007 (Barroso and Hölzle 2007), 25.7% on average for the servers released in 2024 in the SPECpower results (Tröpgen et al. 2024). When the energy of a window includes idle power (cloud SPECpower, Redfish, a calibration factor), the avoidable figure tends to overstate the saving of a fix that frees no capacity, as far as the count ratio holds, and it is not a forecast of that saving. Avoidable operations heavier than the mix of the window, or capacity handed back in steps (one replica out of two), can make the saving larger than the figure.
- **Embodied carbon stays unless reservations or hardware shrink.** The SCI specification allocates it by reserved time and reserved resources, so a query fix leaves it unchanged, and the avoidable figures leave it out.
- **Avoided emissions are reported apart.** A claim that a fix avoided emissions compares with a hypothetical scenario, and the WBCSD guidance on avoided emissions (2023) keeps such claims separate from the inventory.

The definitions, quotes and references are in [docs/METHODOLOGY.md](METHODOLOGY.md#avoidable-energy-is-an-attributional-share).

### Positioning: directional waste counter

Perf Sentinel is a **directional waste counter** designed to:

- **Detect performance anti-patterns** (N+1, redundant queries, fanout) and quantify their relative carbon impact.
- **Compare runs** before/after optimization to validate that a fix reduces I/O.
- **Catch carbon regressions** in CI as a guardrail.

It is **NOT a regulatory carbon accounting tool**. Do **NOT** use it for:

- CSRD (Corporate Sustainability Reporting Directive) reporting on its own. It can supply a small part of the data, see the [ESRS E1 crosswalk](REPORTING.md#esrs-e1-crosswalk-v13).
- GHG Protocol Scope 3 disclosures.
- Audit-grade compliance documents.
- Comparing absolute CO₂ values across different infrastructures (the model assumes a uniform, average server profile).
- Replacing real measured energy data (RAPL, Scaphandre, in-process power meters).

### What works

| Use case                              | Reliability                              |
|---------------------------------------|------------------------------------------|
| Detect waste (N+1, fanout, redundant) | ✅ deterministic counting                |
| Compare runs (baseline vs. fix)       | ✅ relative deltas are meaningful        |
| Rank endpoints by relative impact     | ✅ within a single deployment            |
| CI carbon regression guardrails       | ✅ via `[thresholds] io_waste_ratio_max` |
| Absolute CO₂ in compliance reports    | ❌ about ×/÷10 on the proxy path         |
| Cross-infrastructure comparison       | ❌ assumes uniform server profile        |
| Replacing measured energy             | ❌ proxy only                            |

### Multi-region scoring

When OTel spans carry the `cloud.region` resource attribute, Perf Sentinel automatically buckets I/O ops per region and applies the correct grid intensity coefficient. The fallback chain is:

1. `event.cloud_region` from the OTel attribute.
2. `[green.service_regions]` per-service config mapping.
3. `[green] default_region`.

I/O ops with no resolvable region land in a synthetic `"unknown"` bucket and contribute zero operational CO₂ (a `tracing::warn!` is emitted). Embodied carbon is still emitted because hardware emissions are region-independent.

See `docs/design/05-GREENOPS-AND-CARBON.md` for the full methodology, formula and SCI v1.0 alignment notes.

### Hourly carbon profiles

Embedded hourly UTC profiles are available for 22 regions (canonical keys, before the cloud-provider and country aliases listed below) across all major cloud providers and geographies. Four regions (FR, DE, GB, US-East) have **monthly x hourly** profiles (288 values each) that capture seasonal variation. The remaining regions have **flat-year** profiles (24 values, same shape all year).

**Monthly x hourly regions** (12 months x 24 hours):

- **France (`eu-west-3`)**: nuclear baseload with winter gas peaking. Higher intensity in winter, lower in summer.
- **Germany (`eu-central-1`)**: coal + renewables. Strong seasonal variance: winter coal use increases significantly.
- **UK (`eu-west-2`)**: wind + gas. Winter has more gas heating, summer has more wind.
- **US-East (`us-east-1`)**: gas + coal. Summer AC load and winter heating both push intensity above spring/fall.

**Flat-year hourly regions** (24-hour profile, same all year):

- **Europe (ENTSO-E)**: Ireland (`eu-west-1`), Netherlands (`eu-west-4`), Sweden (`eu-north-1`), Belgium (`europe-west1`), Finland (`europe-north1`), Italy (`eu-south-1`), Spain (`europe-southwest1`), Poland (`europe-central2`), Norway (`europe-north2`).
- **Americas (EIA, hand-estimated shapes for Quebec and Brazil)**: US Ohio (`us-east-2`), US N. California (`us-west-1`), US Oregon (`us-west-2`), Canada Quebec (`ca-central-1`), Brazil (`sa-east-1`).
- **Asia-Pacific (best-effort)**: Japan (`ap-northeast-1`), Singapore (`ap-southeast-1`), India (`ap-south-1`), Australia (`ap-southeast-2`).

Country-code aliases (`fr`, `de`, `gb`, `ie`, `se`, `no`, `jp`, `br`, etc.) and cloud-provider synonyms (`westeurope`, `northeurope`, `uksouth`, `francecentral`, `gra11`, `fr-par`, `waw1`, `nl-ams`, `bhs5`, `outscale-eu-west-2`, etc.) are supported and resolve to the same profile. A region with no alias falls back to the flat annual value, which is why every added key needs its own alias line rather than inheriting one from its country.

When `[green] use_hourly_profiles = true` (the default), the scoring stage uses the hour-specific (and month-specific when available) intensity for each span based on the span's UTC timestamp. Regions without a profile always use the flat annual value. Reports are tagged with `model = "io_proxy_v3"` (monthly x hourly), `"io_proxy_v2"` (flat-year hourly) or `"io_proxy_v1"` (annual) and each per-region breakdown row carries an `intensity_source` field (`"annual"`, `"hourly"` or `"monthly_hourly"`).

**What this does and doesn't do.** The hourly path captures time-of-day variance (a 3am N+1 in France costs less than a 7pm N+1). Monthly x hourly profiles also capture seasonal variance for the 4 listed regions. It does **not** capture:

- **Weather-dependent fluctuations**: the embedded values are typical averages, not real-time data. A calm windless day in the UK will produce more carbon than the profile suggests.
- **Real-time grid data**: the embedded profiles are static. For live carbon intensity (reported as `intensity_source = "real_time"`), enable the opt-in `[green.electricity_maps]` integration in daemon mode, see `docs/CONFIGURATION.md`.

**Estimated profiles.** The Japan, Singapore, India, Brazil and Quebec hourly shapes are hand estimates rather than hourly generation data, with no traceable publication or derivation behind them. They are annotated as such in the source code. The diurnal shapes are approximations based on the known fuel mix (e.g. gas-dominated grids are nearly flat, coal-heavy grids have mild evening peaks). The Brazil and Quebec levels come from their hand-maintained annual rows, Cloud Carbon Footprint and Electricity Maps 2023-2024 averages that were not re-derived.

**Timestamp requirements.** Perf Sentinel parses timestamps as UTC and requires the canonical ISO 8601 form `YYYY-MM-DDTHH:MM:SS[.fff]Z` (trailing `Z`) or the space-separated variant. Strings with non-UTC offsets (`+02:00`, `-05:00`) are rejected rather than silently shifted. The carbon table is UTC-anchored, so naive offset handling would systematically skew the estimate. Spans with unparseable timestamps fall back to the flat annual intensity.

**Accuracy improvement.** Miller et al. ([Environ. Res. Lett. 17(4), 2022](https://doi.org/10.1088/1748-9326/ac6147)) find that, against hourly accounting, annual-average accounting "can over- or under-estimate carbon inventories as much as 35%" in certain settings, with "effectively no bias in others" (abstract). On two hydro-only grids of Washington State, left out of its figure 2, the bias goes from -29% to +182%, and no intensity factor covers the high end, where the annual average gives up to ×2.8 the hourly inventory. These biases are measured over a year. Over a single hour the gap can be larger: the intensity of the California grid varies by 31% around its annual mean (coefficient of variation, section 2). The carbon bounds reflect the 35%: an hourly profile takes an intensity factor of ×/÷1.35 against ×/÷1.5 for the annual table. Miller et al. compare annual averages with actual hourly accounting, whereas the embedded profiles are average daily shapes, and the gain of the profiles themselves is not measured. The factor table therefore labels the row `judgement`, informed by Miller et al., since applying their magnitude to the embedded profiles is an analogy. The bound on a proxy-based CO₂ figure barely moves, because the energy-per-op proxy constant remains the dominant source of error (see [Uncertainty: bounds derived term by term](#uncertainty-bounds-derived-term-by-term)).

To pin reports to the flat-annual model (e.g. to compare historical runs without the hourly shift), set `[green] use_hourly_profiles = false` in the config.

#### Germany (`eu-central-1`) hourly profile: divergence resolved in 0.8.7

Up to 0.8.6 the Germany hourly profile carried an arithmetic mean of ~431 g/kWh against an embedded flat annual of 338, a ~28% divergence the docs used to describe as "recent data being higher". Primary sources show the reverse. The German grid got cleaner through 2023-2025 (Electricity Maps consumption-based: 475 in 2022, 379 in 2023, 341 in 2024), so the hourly profile level was the stale side, frozen at the 2022 coal-crisis level, while the annual value 338 was current. As shipped before 0.8.7, enabling hourly profiles inflated Frankfurt CO₂ by ~27% versus current primary data.

Since 0.8.7 the profile is rescaled (shape preserved, level normalized to the Electricity Maps 2024 mean of ~341), so the hourly and flat-annual paths agree within ±5% like every other profiled region.

**What this means for your reports:**

- Reports with `default_region = "eu-central-1"` (or spans carrying `cloud.region = eu-central-1`) and the default `use_hourly_profiles = true` show CO₂ numbers roughly 21% lower than 0.8.6.
- No rule in `[thresholds]` reads a CO₂ figure: the rules count findings, compare the I/O waste ratio or check the share of analyzable spans. A CI quality gate is therefore not affected. Only a threshold you set yourself on a CO₂ value would need recalibrating.

A regression test (`de_flat_annual_numerical_regression`) pins the flat-annual value, and the profile-vs-annual ±5% invariant is now enforced for every region with no exception.

### What software-only attribution covers

Perf Sentinel is a software-only attribution tool. The class includes RAPL readers (`intel-rapl` via Powercap) and model-based estimators that derive energy from CPU utilization (Cloud SPECpower, SPECpower coefficients pinned per SKU). On a typical server, neither kind sees the full wall-plug draw. RAPL reports CPU and DRAM packages and misses the storage controller, SSDs, NICs, fans, BMC, and the PSU conversion losses. Model-based estimators inherit the same scope by construction, since their coefficients are calibrated against CPU and DRAM power.

How much of the wall-plug power RAPL captures depends on the platform and the load, and we know of no peer-reviewed study that pins it down across current server parts. Three sources give data points. WattScope (Guan, Bashir, Irwin, Shenoy, IFIP Performance 2023, [arXiv:2309.12612](https://arxiv.org/abs/2309.12612)) measured RAPL at 30 to 40 % of the wall power on one server. On the raw data the HM Green IT Lab published for an HPE ProLiant DL380 Gen10 ([registry entry](SOURCES.md#hm-green-it-lab-jss2025)), RAPL package power reads 53 % of the wall power at rest and 63 to 66 % under load, and it reads about 78 % of a change at the wall (our analysis of their files, `scripts/analyze-rapl-vs-wall.py`). One day of BMC readings from the ORFEO data center ([registry entry](SOURCES.md#pasianotto-et-al-2026), our analysis with `scripts/analyze-rapl-vs-bmc.py`) adds four node types, Dell servers with Intel Xeon Gold 6126 and 6154 and AMD EPYC 7H12 and 9374F. Against the BMC, RAPL reads 41 to 75 % of the node power on the EPYC 9374F, 60 to 79 % on six EPYC 7H12 and 51 to 64 % on the Xeon Gold nodes, and a change in node power is 1.09 to 1.25 times the change RAPL reads on 16 of the 19 loaded nodes (1.33 on one EPYC 9374F, no fit on another). On the seventh EPYC 7H12, RAPL reads 112 to 144 % of the BMC and the ratio is 0.54. RAPL cannot exceed the node it is part of, so one of the two readings is off there, and AMD models its RAPL values. The share of the total depends on the platform, the share of a change much less. Treat the share as unknown for your own hardware. The gap goes one way only: the wall energy sits above a RAPL reading. The carbon bounds cover it up to WattScope's gap: the RAPL factor is ÷1.5 below, for the error of RAPL within its own scope, and ×3.5 above, which adds a gap of ×3.3 and leaves out the larger gaps of two unusual nodes and of a workstation near rest, see [METHODOLOGY.md](METHODOLOGY.md#carbon-bounds). On such machines, the wall energy can sit above the high bound. A report under `ghg_lognormal_bounds_v1` bounds the error within the scope only. Perf Sentinel is in the same class. For total server energy on a known SKU, pair it with an external power meter (PDU SNMP, smart plug) or a hardware-level reading. For trace-attributable compute and DRAM energy, the precision discussion is in [Scaphandre precision bounds](#scaphandre-precision-bounds) and [Cloud SPECpower precision bounds](#cloud-specpower-precision-bounds) below.

When reading benchmarks that compare these tools to an external meter, keep two quantities separate. First, the periphery that no software-only signal can cover. Second, how well a given tool attributes the fraction it does see to a container, a process, or a span. Only the second is a property of the tool. The first is a property of the signal.

### Alumet precision bounds

Perf Sentinel ships an opt-in integration with [Alumet](https://github.com/alumet-dev/alumet) (INRIA/LIG, EUPL-1.2), scraped through its `prometheus-exporter` output plugin. `alumet_rapl` leads the measured-energy precedence chain.

**Why it outranks Scaphandre.** Both read RAPL. Alumet attributes per cgroup rather than per process, which matches container workloads more closely, and it comes from the authors of [Dissecting the software-based measurement of CPU energy consumption](https://doi.org/10.1109/TPDS.2024.3492336) (Raffin and Trystram, IEEE TPDS 36(1), 2025). That paper documents the pitfalls of software RAPL readers: counter overflow, unreliable sampling loops, inconsistent AMD domains before Linux 6.6. It measures Scaphandre against a minimal reader, not against Alumet, and we know of no published accuracy comparison between the two. The ranking therefore rests on attribution granularity, not on a measured accuracy gap. Being ranked first is a statement about attribution fidelity, not about coverage: like Scaphandre, RAPL only sees CPU and DRAM, a platform-dependent share of wall-plug power. For total server energy, see [Redfish BMC precision bounds](#redfish-bmc-precision-bounds).

**The interval-mismatch failure mode.** Alumet's `prometheus-exporter` publishes every measurement as a Prometheus gauge holding the last flushed value, and `rapl_consumed_energy` is a `CounterDiff`: the joules consumed during one source `poll_interval`. It is neither a cumulative counter (like Kepler) nor a power reading (like Scaphandre). Two consequences:

- Summing raw readings across scrapes is wrong in both directions. Scraping faster than Alumet flushes double-counts the same value, scraping slower drops whole intervals. Perf Sentinel therefore never sums. It divides by `energy_interval_secs` to recover watts and integrates over its own scrape window, exactly as it does for Scaphandre's power gauge.
- **`energy_interval_secs` cannot be verified against the wire.** The interval is nowhere in the exposition. If the declared value drifts from the Alumet-side `poll_interval`, every energy and carbon figure for the mapped services is rescaled linearly and silently. Declaring `1.0` while Alumet polls at `5s` overstates energy 5x, with no warning, no failed scrape, and a `measured` provenance tag that looks authoritative. For a RAPL series, this is the largest correctness risk in the integration. Re-check both files together whenever either changes. The daemon echoes the value it is using in the `Alumet scraper started` log line so the mistake is at least visible at startup.

The stationarity assumption is the same one Scaphandre carries: the sampled interval is taken as representative of the whole scrape window. Alumet's reading is a mean over its `poll_interval` rather than an instantaneous sample, which if anything is the better-behaved of the two.

**The unit-mismatch failure mode.** The scraper takes every value as joules and cannot check it. At v0.9.5 the exporter writes neither a unit suffix nor a `# UNIT` line for a metric that has a unit, and `energy-attribution` declares joules whatever its formula computes. A series in another unit is rescaled just as silently, and further: a millijoule series such as `nvml_energy_consumption` or `grace_energy_consumption` reads 1000x too high, and a power gauge such as the Jetson `input_power` (milliwatts) is not an energy at all. Hence the RAPL-only rule in `docs/CONFIGURATION.md`. The startup warning on known non-RAPL names and non-joules unit suffixes is the only runtime net.

**Attribution requires plugin composition.** `rapl` alone measures the machine, with no notion of workload. `procfs` identifies consumers by PID only, which is useless for a stable service mapping. Per-service attribution needs `rapl` + `k8s` + `energy-attribution`, and the resulting metric is named after an operator-chosen formula. That is why `metric_name` and `label_key` are mandatory config with no default, see `docs/CONFIGURATION.md`.

**A label value shared by services is split.** Several services mapped to one `label_key` value read one energy figure, every service mapped to `package` under `label_key = "domain"` included. It is counted once and split between those services by the ops each emitted in the scrape window, so a host-wide domain reading spreads over the services that did I/O, not over the processes that drew the power.

**Upstream version.** Alumet is pre-1.0 (v0.9.5 at time of writing) and its wire-conformance CI job covers the exporter (procfs) but not RAPL: GitHub runners expose no powercap tree. Metric names and plugin config may change between releases. The runtime net is the zero-sample warn-once, which fires after three consecutive HTTP-200 ticks with no matching samples and names the likely causes. Treat an Alumet upgrade as a reason to re-run `curl <endpoint> | grep -i energy` and compare against `metric_name`.

**Platform requirements.** Linux, and the `rapl` source, which needs Intel or AMD x86_64 with RAPL access (perf-events or a readable `/sys/devices/virtual/powercap/intel-rapl`), so the same bare-metal and RAPL-passthrough constraints as Scaphandre apply. ARM has no RAPL. There, the Alumet sources that read built-in sensors target Nvidia hardware (`nvidia-jetson`, `grace-hopper`), and this integration does not support them: they report power in milli- or microwatts, or energy in millijoules, not joules per interval. **The `alumet_rapl` model tag is applied to every Alumet reading regardless of which source plugin produced it.** Beyond the startup warning on known non-RAPL names, Perf Sentinel cannot tell a RAPL series from another one, since the metric name is operator-chosen. A non-RAPL series would therefore carry `alumet_rapl` into the report, `energy_source_models` and any published disclosure, on top of any unit error.

**Database waste understates its host when measured, is an application-side share when estimated, and uses a count-based ratio.** `green_summary.database_waste` multiplies the database energy by `avoidable_sql_io_ops / total_sql_io_ops`. With `[green.alumet.database]` declared and a live reading, that energy is measured on the database cgroup (`model = "alumet_rapl"`). When no database source is configured (neither `[green.alumet.database]` nor `[green.database_static]`), the figure is the application-side share of the window's SQL spans, their energy exactly as scoring resolved it: measured per-service sources when available, the I/O proxy and its ×/÷10 energy factor otherwise (`model = "estimated"`). It holds no database host energy, and its carbon uses the emitting service's region rather than the database's. Its precision follows the report's energy model rather than the measured bounds below. A measured database with no delivered reading emits nothing. Its energy carries over to the next delivered window. When the Alumet series goes stale, a `[green.database_static]` ceiling, if declared, bills the outage instead, under the bounds of [Declared database precision bounds](#declared-database-precision-bounds). Four bounds to keep in mind. First, on the measured path the energy term is the CPU package share only. Alumet's default attribution formula covers neither DRAM nor disk I/O, and a database is heavy on both, so the figure understates the real consumption (Alumet leaves the package energy of idle CPU time unattributed, while each busy second still carries a slice of the package's idle power). It is still no strict lower bound: a RAPL reading can sit above its reference, as on one EPYC 7H12 of the [ORFEO data](SOURCES.md#pasianotto-et-al-2026), so the carbon bounds give it ÷1.5 below and ×3.5 above, the factor of any RAPL reading. Second, the ratio counts operations without weighting their cost: DBMS energy benchmarks measure up to 60% CPU power difference between operators at equal utilization (Tsirogiannis et al., SIGMOD 2010), so a mix of cheap avoidable point-SELECTs against heavy legitimate writes skews the split. Third, the interval-mismatch risk above applies to this figure too. Fourth, when analysis batches are shed under load, the shed windows' energy carries over and is delivered to the next scored window, multiplied by that window's ratio. Per-window waste is therefore approximate under shedding. The energy total across archived windows is exact except for windows the archive writer itself dropped (channel full, writer dead, or a failed serialization or write, all logged and counted on `perf_sentinel_archive_windows_dropped_total`). For all these reasons read the waste as directional. The measured energy is counted inside `energy_kwh` and `co2.total` as a host term once its carbon converts, so these bounds carry into the totals, where the database term understates its host. The estimated variant is a share already inside them. The disclosure publishes the figure as the separate `aggregate.database_waste` block (schema v1.4), a breakdown never added on top of a total. It also assumes the declared cgroup serves all the SQL traffic the daemon sees. Span ingestion keeps no callee identity, so the SQL ratio blends every SQL span of the window, whichever database it reached. One database declaration per daemon: declare the database that serves your SQL traffic and keep multi-database deployments out of this figure unless the databases are homogeneous.

### Declared database precision bounds

`[green.database_static]` with `placement = "dedicated"`, `nodes` and `instance_type` bills `nodes × P_max` over elapsed time, tagged `database_specpower`. It is an operator statement about provisioned hosts, not a reading, and its error has known directions.

- **`P_max` over-states a lightly loaded database.** The ceiling is the power of every declared vCPU at 100 % CPU. A database running at 10 % draws far less, so the figure, and the database term it adds to `energy_kwh` and `co2.total`, is an upper bound on compute for most of the day. It does not move when an N+1 is fixed, only the SQL ratio does. A gap of more than one hour between two scored batches bills one hour, so a long quiet stretch is under-counted.
- **`nodes` counts readers and provisioned standbys.** Every provisioned host draws power whether or not it serves queries: the writer, each reader, each Multi-AZ standby. The operator declares them, the daemon cannot see them, and a cluster resized without updating `nodes` is billed at its old size.
- **Managed storage, IOPS and network are not counted.** The SPECpower table covers CPU and baseboard. The storage layer behind a managed database, its provisioned IOPS and the network between its hosts draw power the ceiling leaves out, and on a storage-bound database they can outweigh compute.
- **The application readings must not hold the database host.** The ceiling is added to the application energy, so a database host that a `[green.cloud.services]` CPU query also reads counts twice. A service left on its provider's default CPU query reads the first series of the fleet, which can be the database host, and the load warns about it: give each such service a `cpu_query` filtered to its own nodes. A database on an application node is declared `placement = "shared"` instead, which takes its share out of the node's reading, see [What cloud SPECpower does NOT do](#what-cloud-specpower-does-not-do).
- **One daemon declares the database.** Each daemon that declares the section bills the whole cluster for every second it runs, whatever share of the SQL traffic it sees, so sharded daemons that each declare it count the database once per daemon. The SQL ratio blends every SQL span of the window, whichever database it reached, as for the measured figure.

Next to `[green.alumet.database]`, the ceiling bills only the stretches where the Alumet series is stale, so these bounds apply to those stretches and the measured ones to the rest.

With a `cpu_query`, the hosts are priced on their CPU instead, `nodes × (idle + (P_max - idle) × cpu / 100)`, tagged `cloud_specpower`, and the ceiling bills only the stretches where no reading landed for three scrape intervals. That figure follows the load, so the first bound no longer over-states a quiet database, and the others hold. It adds bounds of its own:

- **Managed CPU metrics lag the hosts.** Cloud monitoring publishes CPU utilization one to five minutes after the fact, and an exporter adds its own delay, so each interval is billed at the CPU of a few minutes earlier. Totals over a period are close, a single window is not.
- **The query is the operator's average.** It must return one series, the average CPU of the declared hosts. A query that leaves out a reader or a standby, or averages hosts of other databases, prices the cluster on the wrong CPU, and the daemon cannot see it. A response with several series bills nothing.
- **Hosts of different sizes are separate groups.** One query averaging a large writer and a small reader prices both at the same load and on one class. `[[green.database_static.hosts]]` gives each group its own class and query, and each group falls back to its own ceiling, so a window where one group billed its ceiling carries `database_specpower` for the whole database figure. The SQL ratio still blends every SQL span of the window, so with one group per tenant database the waste split across databases stays a blend.
- **`idle` is the SPECpower idle of the class.** A host at 0 % CPU still bills `nodes × idle`, the provisioned floor, which is the intent, and it is a table value, not the host's measured idle.

### Scaphandre precision bounds

Perf Sentinel ships an opt-in integration with [Scaphandre](https://github.com/hubblo-org/scaphandre) for per-process energy measurement via Intel RAPL counters. When `[green.scaphandre]` is configured, the `watch` daemon scrapes the Scaphandre Prometheus endpoint every few seconds and uses the measured power readings to replace the fixed `ENERGY_PER_IO_OP_KWH` proxy constant for each mapped service.

**Prefer Alumet for new deployments.** [Alumet precision bounds](#alumet-precision-bounds) above explains why `alumet_rapl` outranks `scaphandre_rapl`: same RAPL source and per-cgroup attribution, not a measured accuracy gap. Upstream pace points the same way: the latest Scaphandre release, v1.0.3 (July 2026), came 17 months after v1.0.2 and attaches no binary to its GitHub release, and the ARM tracking issue below has been open since 2020. The Scaphandre integration stays supported for existing deployments.

**Upstream version.** The parser is version-agnostic: it consumes the standard Prometheus exposition for `scaph_process_power_consumption_microwatts` with `exe` and `cmdline` labels, which has been stable across upstream releases. The wire-conformance CI job (`.github/workflows/upstream-wire-conformance.yml`) pins the upstream Scaphandre v1.0.3 container image by digest as the validated reference version. That binary reports itself as 1.0.2, because the v1.0.3 tag kept `version = "1.0.2"` in its `Cargo.toml`. Other recent releases are expected to work. An upstream rename of the metric or labels would trip the zero-sample warn-once net at runtime and the wire-conformance assertion in CI.

**Platform requirements.** Scaphandre works on:

- **Linux, as far as Perf Sentinel validates it.** Upstream also supports Windows through its MsrRAPL sensor and a dedicated driver, but v1.0.3 discontinued the Windows test and package workflows, and Perf Sentinel has never validated that path. No macOS, no BSD.
- **Intel or AMD x86_64 CPUs with RAPL support**: most recent server and desktop chips, but notably **NOT ARM64**. Apple Silicon, Ampere, Graviton and similar cloud ARM instances are outside what upstream has validated.
- **Bare metal or VMs with RAPL passthrough.** Most cloud VMs (AWS EC2, GCP GCE, Azure VMs) do **not** expose RAPL counters to guest OSes. Kubernetes pods running on bare-metal nodes can access RAPL if the host exposes `/sys/class/powercap/intel-rapl/` into the container (requires privileged access or explicit mount).

**Why the Scaphandre branch does not cover ARM64.** Scaphandre upstream has tracked ARM support in [issue #35](https://github.com/hubblo-org/scaphandre/issues/35) since 2020 with no implementation, and its [compatibility table](https://github.com/hubblo-org/scaphandre/blob/v1.0.3/docs_src/compatibility.md) still marks the PowercapRAPL sensor on ARM bare metal as "We don't know yet". RAPL is an Intel interface adopted by AMD from kernel 5.11, and the sensor reads it through `/sys/class/powercap/intel-rapl`. The estimation-based sensor that would cover any architecture is a planned feature tracked in [issue #25](https://github.com/hubblo-org/scaphandre/issues/25), still open and last updated in November 2022, and the latest estimation discussion on issue #35 dates from November 2023. Of the measured-energy sources Perf Sentinel reads, [Redfish BMC precision bounds](#redfish-bmc-precision-bounds) (chassis power read from the BMC of a physical server) is the source that does not depend on the CPU architecture in practice. It sits ahead of `cloud_specpower` in the precedence chain, so ARM workloads on such hosts get a real signal before the stack falls back to the CCF Graviton/Cobalt coefficients, an unmeasured proxy, and then to the I/O proxy. Kepler 0.10 and later read RAPL, or hwmon sensors as an experimental fallback, and publish no arm64 image as of v0.12.0, see [Kepler precision bounds](#kepler-precision-bounds).

On unsupported platforms, the `[green.scaphandre]` section is parsed and the scraper spawns, but it will fail to find the endpoint and silently fall back to the proxy model. A single warn-level log line is emitted at first failure so operators notice the misconfiguration.

**What Scaphandre improves.** The integration replaces the fixed proxy coefficient (0.1 mWh per I/O op) with a service-level measured value derived from the actual power consumption of the mapped process over the scrape window. Formula:

```
energy_per_op_kwh = (process_power_watts × scrape_interval_secs) / ops_in_window / 3_600_000
```

This captures:

- **Actual process power** (not an averaged approximation).
- **Per-service differences**: Java vs .NET vs Node vs Go will have different energy footprints even for similar I/O work.
- **Workload variance over time**: an idle service and a loaded service get different coefficients as the daemon runs.

Reports where at least one service used a measured coefficient are tagged with `model = "scaphandre_rapl"`. Full precedence chain: `electricity_maps_api` > `grid_operator_api` > `alumet_rapl` > `scaphandre_rapl` > `kepler_ebpf` > `redfish_bmc` > `cloud_specpower` > `io_proxy_v3` > `io_proxy_v2` > `io_proxy_v1`. When calibration factors are active on proxy models, the suffix `+cal` is appended (e.g. `io_proxy_v2+cal`). The `+cal` suffix never applies to a measured tag, the calibration multiplier targets the proxy coefficient and has no meaning once a measured reading replaces it.

**What Scaphandre does NOT do.** **Scaphandre gives per-service coefficients, not per-finding attribution**. Specifically:

1. **RAPL is process-level, not span-level.** The metric `scaph_process_power_consumption_microwatts{exe="java"}` reports the total power draw of the `java` process. It cannot distinguish between two concurrent N+1 findings running in the same process at the same time. They share the coefficient by construction.
2. **Scrape interval is not the precision bottleneck.** A 5-second scrape window averages power over 5 seconds. Going to 1 second would not give you per-finding precision because RAPL itself averages at the 2s-Scaphandre-step granularity. The actual precision floor is "one coefficient per (service, scrape_window)".
3. **Services selecting one process split its power.** If your architecture runs multiple logical services in the same JVM, Scaphandre's `exe="java"` reading covers all of them together. When several `process_map` matchers select that one process, its power is counted once and split between those services by the ops each emitted in the scrape window. The split follows op counts, not the CPU each service used inside the process.
4. **OS scheduler noise.** Per-process power attribution via `process_cpu_time / total_cpu_time` is inherently noisy under mixed loads.

**Correct mental model.** Scaphandre gives you a dynamic, measured, service-level per-op coefficient instead of a fixed, proxied, global constant. It improves the energy attribution layer of the carbon estimate stack, but it does not turn Perf Sentinel into a regulatory-grade carbon accounting tool. Its readings take the RAPL energy factor in the carbon bounds, ÷1.5 on the low side and ×3.5 on the high side, and the other terms keep theirs.

**Staleness handling.** The daemon drops entries older than 3× the scrape interval when building the per-tick snapshot. A hung scraper or a service that stops emitting events will silently fall back to the proxy model after ~3 scrape intervals. The `perf_sentinel_scaphandre_last_scrape_age_seconds` Prometheus gauge lets operators set up Grafana alerts on scraper health.

**Batch mode.** `analyze` batch mode never spawns the scraper and never uses Scaphandre data. Even if `[green.scaphandre]` is present in the config, the `analyze` command skips it entirely and always uses the proxy model. Only the `watch` daemon integrates Scaphandre.

### Kepler precision bounds

Perf Sentinel ships an opt-in integration with [Kepler](https://github.com/sustainable-computing-io/kepler) (CNCF sandbox) for per-container or per-process energy measurement. Perf Sentinel reads Kepler 0.10 and later. Since that rewrite, Kepler reads RAPL through sysfs (powercap), with hwmon as an experimental fallback since v0.12.0, and needs only read access to the host `/proc` and `/sys` ([upstream README](https://github.com/sustainable-computing-io/kepler/blob/v0.12.0/README.md)). When `[green.kepler]` is configured, the `watch` daemon scrapes Kepler's Prometheus `/metrics` endpoint, computes a joules delta per service vs the previous scrape, and publishes a measured per-op coefficient with `model = "kepler_ebpf"`.

**`kepler_ebpf` is a historical name.** The tag predates the rewrite: since Kepler 0.10, the only version Perf Sentinel reads, the source is RAPL (sysfs/powercap, hwmon experimental), not eBPF. The tag is kept so that reports, periodic disclosures and dashboards matching it keep working.

**Platform requirements.**

- **Linux with a readable power meter.** As of v0.12.0, Kepler picks the first backend of its `cpu.preferredMeters` list that reports zones, `rapl` then `hwmon` by default, and exits if none does ([configuration reference](https://github.com/sustainable-computing-io/kepler/blob/v0.12.0/docs/user/configuration.md)). A cloud VM without RAPL passthrough therefore gets no reading: upstream's VM power model is still a [draft proposal](https://github.com/sustainable-computing-io/kepler/blob/v0.12.0/docs/developer/proposal/draft-20260417-VM-CPU-Power-Models-Training.md). Bare metal, including cloud `*.metal` instances, is the target.
- **x86_64 in practice.** Kepler v0.12.0 ships a `linux-amd64` tarball and an amd64-only image on quay.io. That release added ARM64 build support, but no arm64 image is published yet. [Issue #1556](https://github.com/sustainable-computing-io/kepler/issues/1556) (ARM support for Graviton), opened in June 2024 before the rewrite, was reopened and is still open in December 2026.
- **Kubernetes is optional.** `--kube.enable` defaults to `false`, and the container and process series are exported without it (`pod_id` stays empty).
- **Kepler installed and exposing `/metrics`.** Production deployments typically run Kepler as a Kubernetes `DaemonSet` per node. This release performs a direct GET, so point at the node-local exporter or at a federation/proxy endpoint that directly exposes aggregated Kepler series. A ClusterIP Service in front of the `DaemonSet` sends each scrape to an arbitrary node. A Prometheus server's own `/metrics` endpoint exposes only Prometheus internals. Native PromQL mode is reserved for a later release.

**What Kepler attributes.** Kepler measures the node's power per zone and gives each workload a share of the active power in proportion to its CPU time, `Workload Power = (Workload CPU Time Δ / Node CPU Time Δ) × Active Power` ([power attribution guide](https://github.com/sustainable-computing-io/kepler/blob/v0.12.0/docs/developer/power-attribution-guide.md)). Idle power is not attributed to workloads. The coefficient therefore rests on the same RAPL counters as Alumet and Scaphandre, with a CPU-time split on top.

**What Kepler improves vs the proxy.** Same shape as Scaphandre: replaces the fixed `ENERGY_PER_IO_OP_KWH` constant with a measured per-service coefficient derived from the Kepler joules counter and the per-service op delta of the current scrape window. The reading flows through the precedence chain as `kepler_ebpf`, between `scaphandre_rapl` and `cloud_specpower`.

**What Kepler does NOT do.**

1. **Container / process granularity, not per-finding attribution.** Two N+1 findings in the same container during the same scrape window share the same coefficient by construction.
2. **Active power only.** Idle power stays with the node, so a service's Kepler coefficient sits below its share of the energy the host draws. Treat Kepler readings as a stronger signal than the proxy, not as a replacement for an external meter.
3. **CPU package only by default.** `zone = "package"` covers the socket, and the `dram` zone sits outside it. Plan for periphery loss on top of the standard caveat that RAPL captures only a platform-dependent share of wall-plug power.
4. **Services on one label value split its joules.** Services mapped to the same `container_name` (or `comm` value under `metric_kind = "process"`) read one counter: its joules delta is counted once and split between them by the ops each emitted in the scrape window. Map each service to its own value when they run in separate containers, so each gets its own reading.

**One zone, not a sum of zones.** Kepler exports one counter per zone, and the zones overlap: `package` already contains `core` and `uncore` ([upstream metrics documentation](https://github.com/sustainable-computing-io/kepler/blob/v0.12.0/docs/user/metrics.md#energy-zones)). Perf Sentinel reads only the zone set by `[green.kepler] zone`, `package` by default, and keeps rows that carry no `zone` label. Earlier releases summed every zone and overstated Kepler-derived energy and carbon, so figures from before and after this fix are not comparable. Restricting Kepler itself with its [`rapl.zones` setting](https://github.com/sustainable-computing-io/kepler/blob/v0.12.0/docs/user/configuration.md#-rapl-zones-configuration) also works, but it changes the series every other consumer of that exporter sees.

**Staleness handling.** Same `3 × scrape_interval` rule as Scaphandre, with a Prometheus gauge `perf_sentinel_kepler_last_scrape_age_seconds` for hung-scraper detection. The gauge is seeded at scraper-start time so a Kepler endpoint broken from boot still climbs the metric, and Grafana alerts on a never-successful scraper fire reliably. A counter-reset (Kepler exporter restart) produces a negative delta which the guard drops (`delta > 0.0 && delta.is_finite()` filter, regular `f64` subtraction since `f64` has no `saturating_sub`). The next scrape produces the next meaningful delta.

**Batch mode.** Same shape as Scaphandre, `analyze` never spawns the Kepler scraper. Only `watch` integrates Kepler.

### Redfish BMC precision bounds

Perf Sentinel ships an opt-in integration with the [Redfish](https://www.dmtf.org/standards/redfish) BMC standard for chassis-level power readings on physical servers. When `[green.redfish]` is configured with one or more chassis endpoints, the `watch` daemon polls each endpoint and reads the chassis wattage its declared schema names: `PowerConsumedWatts` of the chassis `PowerControl` entry on `/Power`, `PowerWatts.Reading` on `/EnvironmentMetrics`, or `Reading` on a chassis power `Sensor`. It then distributes the chassis-level joules across mapped services proportional to their ops, and publishes per-service coefficients with `model = "redfish_bmc"`.

**Platform requirements.**

- **A physical server whose BMC the daemon can reach.** On-premises and colocation servers qualify, whatever the CPU architecture. Cloud VMs expose no BMC and cannot use this integration. Rented bare-metal servers vary: some providers grant BMC access, often time-limited or restricted to an allowlisted address, so check that the daemon can poll it continuously. The firmware must serve one of the three supported resources, see [Which schema to choose](./CONFIGURATION.md#greenredfish-optional-opt-in).
- **HTTPS reachable from the daemon to the BMC.** Most BMCs ship with self-signed certificates by default. **A per-endpoint CA bundle (`ca_bundle_path`) is reserved for a later release.** In this release, setting `ca_bundle_path` causes the scraper to refuse to start with a clear error. A BMC certificate issued by a private CA is trusted once that CA is in the `SSL_CERT_FILE` bundle, see [Outbound proxy and private CA](./CONFIGURATION.md#outbound-proxy-and-private-ca). So is a self-signed one placed there, provided its subject alternative names cover the host name or IP address of the endpoint and it is not a CA certificate, since rustls-webpki refuses a server certificate whose basic constraints say `CA:TRUE`. Otherwise, front that BMC with a reverse proxy that presents a trusted certificate, or use HTTP on a trusted network segment.
- **Basic auth credentials.** Redfish Session-token auth (POST `/SessionService/Sessions`) is not yet supported. The `auth_header` field carries a curl-style Basic line.

**What Redfish improves vs the proxy.** A measured power reading for the whole chassis. Unlike Scaphandre and Kepler (which see CPU + DRAM only, through RAPL), the BMC reading covers fans, drives and network cards. The Redfish schemas do not say where that reading is taken: `PowerConsumedWatts` and `PowerWatts` are defined as the power the chassis consumes, with no mention of the power supply input or output. Power supply conversion losses are included only when your BMC measures at the supply input. Check its documentation, or compare the reading with the input power the same BMC reports for each supply.

**What Redfish does NOT do.** These are the limits of node-level power:

1. **Chassis granularity, not per-service or per-finding.** Every service mapped to the same chassis receives the same coefficient (`chassis_joules / sum_of_ops_deltas`) for a given scrape window. Two services on the same node will never get distinct measured coefficients via Redfish. Each chassis is declared once: two endpoint ids that resolve one chassis (same scheme, host, port and `/redfish/v1/Chassis/<id>` path) are rejected at load. A chassis that lists some services of a cloud CPU query but not all, or a domain under `[green.alumet] label_key = "domain"` that lists some services of a chassis or a CPU query but not all, logs a load-time warning: the services left out keep a share of a node the higher backend bills again.
2. **No process-level attribution.** Idle processes still consume baseline power that gets allocated to the active services. Treat the per-service coefficient as an upper bound on what those services drew.
3. **No per-finding attribution.** Same as every other measured tag in the chain.
4. **Vendor variance in the JSON response.** The DMTF schemas allow `null` for each of the three readings. Perf Sentinel rejects null/zero/negative/NaN values as invalid and keeps the previous coefficient until a healthy reading lands. Vendor OEM properties are not configurable: v0.7.6 typed the schema as an enum and dropped the operator-typed JSON pointer. OEMs that publish wattage only at a non-standard path must front the BMC with a reverse proxy that re-shapes the payload to a standard schema.

**Schema choice and sensor smoothing.** The three schemas resolve to the same downstream `redfish_bmc` model tag, so the choice is wire-shape only. DMTF does not fix how often these readings refresh or how they are smoothed, so that depends on the firmware, and two resources of one BMC may differ. A `Sensor` resource can state its `SensingInterval`. Switching schemas on a chassis can therefore change the variance of the `redfish_bmc` carbon-per-op series. Pick the schema your firmware serves, see [Which schema to choose](./CONFIGURATION.md#greenredfish-optional-opt-in).

**Cumulative energy not yet read.** `EnvironmentMetrics` also exposes `EnergykWh.Reading` (cumulative kWh), which would enable a Kepler-style delta-integration coefficient that is strictly more accurate than `instantaneous_watts × scrape_interval` for long intervals or bursty loads. Today's parser only reads the instantaneous wattage from every schema. A future release may opt in to the cumulative reading once vendor coverage is broad enough to make it the default path.

**Rate-limit defense.** `scrape_interval_secs` is clamped to `[15, 3600]` for Redfish. A BMC is a small management controller that other tools query too, and polling it faster than its readings refresh adds load without adding information. Check your BMC documentation for request limits: a throttled request (HTTP 429) counts as a failed scrape. Default is 60s.

**IPMI is out of scope.** Redfish is the modern standard. The IPMI path would require linking `ipmitool` or `freeipmi` C bindings which falls outside the "no heavyweight deps" rule. Document any IPMI-only fleet as a gap.

**Staleness handling.** Same `3 × scrape_interval` rule as the other measured sources, with `perf_sentinel_redfish_last_scrape_age_seconds` seeded at scraper start so the gauge climbs from boot even when no chassis has ever succeeded. The gauge is aggregate: it resets to zero as soon as any chassis succeeds in a tick. A multi-chassis fleet with one healthy BMC and several failing ones therefore reports `age = 0`. The per-chassis failure signal lives in `perf_sentinel_redfish_scrape_failed_total{reason=...}`. Pair both metrics in Grafana alerts that need per-chassis granularity.

**Batch mode.** Same shape, `analyze` never spawns the Redfish scraper.

### Cloud SPECpower precision bounds

#### Platform requirements.

- A Prometheus-compatible endpoint (Prometheus, VictoriaMetrics, Thanos) that already has CPU utilization metrics from cloud provider exporters (cloudwatch_exporter, stackdriver-exporter, azure-metrics-exporter) or node_exporter.
- Perf Sentinel does NOT query cloud provider APIs directly. It reads from Prometheus.

#### What cloud SPECpower improves.

The proxy model uses a fixed energy constant for all I/O operations. Cloud SPECpower replaces this, on the same perimeter, with a CPU-utilization-aware estimate of the node that runs each service:

```
watts = idle_watts + (max_watts - idle_watts) * (cpu_percent / 100)
energy_per_op_kwh = (watts / 1000) * (elapsed_secs / 3600) / ops_in_window
```

`elapsed_secs` is the time since the previous scrape tick: the scrape interval, or longer when a slow tick delays the next one.

This captures workload-proportional power scaling, which the fixed proxy constant cannot.

#### What cloud SPECpower does NOT do.

1. **Per-finding attribution:** like Scaphandre, this is a per-service coefficient. It covers the emitting service's node, never the database or broker it calls.
2. **Memory or I/O power:** the SPECpower data captures CPU and baseboard, not storage or network.
3. **One node per CPU query:** the services that read one CPU query split its node's watts by operation count when the response holds one series and the services resolve one idle and max envelope. Services with different envelopes keep a figure per service, with a load-time warning. A query returning several series keeps a figure per service, each reading the first series, with a warning. Services on one node read through different queries are not recognised as neighbours, so each is priced as if it owned the node. Untraced tenants of the node are not seen either: the node's full power is attributed to the traced services. A database or broker declared `placement = "shared"` on the node is the exception: its dynamic share is billed to the host and taken out of the node's watts before the split, so the node is counted once. Four limits apply to that share:
   - **Sampling skew.** The host's query and the node's query are two series Prometheus does not sample at the same instant, often over different rate windows, so a burst can land in one before the other and the share skews for that tick. Totals over a period are close, a single tick is not.
   - **A stale shared host bills nothing.** A shared host has no ceiling to fall back on, so a tick without a host reading, or without a single-series reading of the node's query, bills the host nothing, and the node's services keep its watts that tick.
   - **Dynamic share only.** The host bills `(max - idle) × cpu / 100`, never a share of the node's idle, which stays with the services. A host that is most of a quiet node is under-counted by its share of idle.
   - **Joint budget order.** The host shares are capped at the node's dynamic watts, the database billed first and the broker at most what is left. When both are busy on a saturated node, the broker absorbs the shortfall.

#### Single methodology after the 2026-04-24 refresh.

The embedded lookup table follows a single homogeneous methodology: `idle_watts = vCPU * idle_per_vCPU_coefficient` and `max_watts = vCPU * max_per_vCPU_coefficient`, with coefficients sourced per provider from the Cloud Carbon Footprint `ccf-coefficients` 2026-04-24 snapshot. AWS, GCP, and Azure share this approach uniformly. The AWS baseboard overhead column from the 2023-05-01 snapshot is no longer published by CCF, so it is dropped uniformly. Where the previous `SPECpower_ssj 2008` direct compute (2024 Q1 - 2026 Q2) diverged from CCF by more than 5 percent on idle or max watts, the value was aligned to CCF for source-of-truth coherence (Sapphire Rapids, EPYC Genoa, Graviton 3/4). Modern entries whose direct compute stays within 5 percent of CCF, or whose architecture is absent from the provider CSV (Azure Emerald Rapids, Azure Genoa, GCP Turin, GCP Ampere Altra, Azure Cobalt 100), are kept on their existing SPECpower direct value and labelled explicitly in `table.rs`. **Consequence**: AWS legacy instances (`m5`, `c5`, `r5`, `m6i`) read lower than before because the baseboard overhead is no longer added on top. Sapphire Rapids instances (`m7i`, `c7i`, `r7i`, GCP `c3`) read higher because the CCF SPECpower aggregate is more recent than our 2024 Q1 direct sample.

#### Graviton 2/3/4 and Cobalt 100 are estimated, not measured.

AWS does not submit Graviton to SPECpower. Microsoft does not submit Cobalt 100. The table holds Graviton 2 (`m6g`, `c6g`, `r6g`, `t4g`), Graviton 3 (`m7g`, `c7g`, `r7g`) and Graviton 4 (`m8g`, `c8g`, `r8g`) rows, and the 2026-04-24 CCF refresh gives all three its EPYC 2nd Gen coefficient (0.474 idle / 1.693 max W/vCPU) as a conservative proxy in the absence of measured data, so they share the same per-vCPU CPU coefficient, and the memory-optimized `r6g`, `r7g` and `r8g` rows add the memory premium described below. A Graviton `.medium` is 1 vCPU, half a `.large`. Graviton5 (`m9g`, `c9g`, `r9g`) has no CCF coefficient, not even a proxy, so the table prices none of its types: `[green.database_static]` and `[green.broker_static]` refuse them with that reason, `[green.cloud.services]` warns and falls back to the provider default. AWS publicly claims each Graviton generation is more efficient than the previous one, but no SPECpower submission exists yet to differentiate them. Cobalt 100 (Neoverse N2) is absent from the CCF Azure CSV and is kept on a midpoint blend 0.60/2.20 W/vCPU between Ampere Altra Q80-30 (Neoverse N1, SPECpower 2024 Q1, 0.67/1.75 W/vCPU floor) and the Graviton 3 V1 reference, pending direct Cobalt SPECpower data. These ARM values carry an additional layer of uncertainty on top of the model's own unquantified error, since no SPECpower submission backs Graviton, Cobalt 100 or the Ampere Altra-derived entries.

#### Modifier and managed names resolve to their base family.

An AWS family carrying the `d` (instance store), `n` (network) or `b` (block storage) letters, an Azure size carrying the `d` temp-disk feature, and a managed database, cache, broker or search class name are priced at the row of the base VM family, see [Managed service classes](./INSTANCE-TYPES.md#managed-service-classes). The strip is approximate where a modifier changes the CPU generation: `c5n` is a Skylake part while the `c5` rows are Cascade Lake, a gap inside the ×/÷2 energy factor the carbon bounds give cloud SPECpower. Local storage and network adapters draw power the CPU coefficient does not see, like every other row.

#### Mixed-platform series take their highest-drawing published platform.

GCP `n1` runs on Skylake, Broadwell, Haswell, Ivy Bridge or Sandy Bridge hosts, and Azure `Standard_B*` (Bv1) on Ice Lake, Cascade Lake, Skylake, Broadwell or Haswell hosts, and the VM does not choose. Their rows take the architecture with the highest max W/vCPU among those the vendor lists and the provider CSV publishes: Skylake for `n1`, since the GCP CSV publishes only Skylake and Broadwell of the five, and Haswell for `Standard_B*`. `Standard_E*as_v5` (Milan or Genoa hosts) takes EPYC 3rd Gen, the only one of the two in the Azure CSV. The figure is an upper bound for the newer hosts of a series: on a Cascade Lake host, a `Standard_B*` row reads about 1.5 times the Cascade Lake max. Families added before this rule keep their single mapping, for example `Standard_D*s_v5` on Cascade Lake. Azure SQL standard-series (Gen5) objectives follow the same rule: of the seven processors Microsoft lists, the Azure CSV publishes Broadwell, Skylake, Cascade Lake and EPYC 3rd Gen, and they take Skylake through `Standard_D64s_v3`, scaled per vCore.

#### Serverless Azure SQL objectives are priced at their max vCores.

A serverless `GP_S_Gen5_N` or `HS_S_Gen5_N` objective is priced as N provisioned vCores, a ceiling. Auto-pause, the min vCores and the autoscaling between them are not modeled, and neither is the memory a serverless database can grow to beyond the 5.1 GB per vCore of provisioned Gen5, so no DRAM premium applies.

#### Burstable families count their full vCPU.

AWS `t3`, `t3a`, `t4g` and Azure `Standard_B*` are priced as if every vCPU could run at 100 percent, since CCF models no burst credit. A burstable VM held under its baseline never reaches the row's max, and its idle is that of full vCPUs, so it is over-counted at both ends.

#### EPYC 5th Gen Turin is proxied to Genoa pending an upstream CCF correction.

The CCF 2026-04-24 entry for EPYC 5th Gen Turin is 3.682 idle / 8.961 max W/vCPU, roughly five times higher than the neighbouring EPYC 4th Gen Genoa (0.739 / 2.282) on the same row layout. The upstream SPECpower submission that feeds this row likely was measured at chip rather than thread granularity, or reflects a tiny sample that does not generalize. We override Turin (AWS `m8a` / `c8a` / `r8a`) to the Genoa coefficient instead of importing the CCF row verbatim. A silent 4x inflation on m8a customers would damage the directional waste-signal credibility of the tool, while a Genoa proxy is at worst conservative and at best correct, since Zen 5 is supposed to be at least as efficient as Zen 4 per-thread. The override is tracked here for re-evaluation when CCF publishes a revised EPYC 5th Gen row or when independent SPECpower submissions for EPYC 9755 / 9655 land. Treat the Turin rows as less certain than the other EPYC rows until then.

#### Memory-optimized SKUs carry an additive DRAM premium on top of the CPU coefficient.

CCF 2026-04-24 does not publish a memory-class premium so we layer one on top of the per-vCPU CPU coefficient for the memory-optimized families: `r5`, `r5a`, `r6i`, `r7i`, `r7a`, `r8i`, `r8a`, `r6g`, `r7g`, `r8g` on AWS, `n2-highmem-*` on GCP, and `Standard_E*` v3 through v6 on Azure, `Standard_E*as_v5` included. GCP `n1-highmem-*` carries 6.5 GiB per vCPU, below the 8 GiB ratio, and gets no premium. The premium is `0.02 W/GB` idle and `0.05 W/GB` max, a judgement value: no published source giving these per-GB figures was found. The 8 GB/vCPU memory ratio of those families gives a per-vCPU uplift of `+0.16` idle / `+0.40` max. This is one of two methodology departures from the CSV in the 2026-04-24 refresh (Turin override is the other) and is documented inline in `table.rs`. Memory-optimized r-series entries on AMD silicon (`r5a` on EPYC 1st Gen, etc.) get the same uplift as r-series on Intel because DRAM is independent of the CPU architecture. General-purpose families (`m5`, `m6i`, etc.) carry roughly 4 GB/vCPU of DRAM, compute-optimized families (`c5`, `c6i`, etc.) carry roughly 2 GB/vCPU. Neither receives the premium under the current rule, leading to idle under-counts of ~6-8 percent (m-series) and ~3-4 percent (c-series). Both stay inside the ×/÷2 energy factor the carbon bounds give cloud SPECpower, and we do not apply a half-premium to avoid compounding the methodology divergence from CCF.

#### Correct mental model.

No published source gives an accuracy figure for cloud SPECpower. Cloud Carbon Footprint, the source of its coefficients, publishes "point estimates without confidence intervals" and says it "cannot guarantee their accuracy". The model tracks CPU utilization and the instance type, which the I/O proxy (order-of-magnitude estimate) ignores, but its error on a given host is unknown and it ranks below a RAPL reading (direct hardware measurement). This interpolation comes from Etsy's [Cloud Jewels](SOURCES.md#etsy-2020) (2020), which gives no accuracy figure either. The one public comparison we know of points the other way from reassurance: measuring AWS bare-metal instances with RAPL, which the author calls "not as accurate as a power analyzer", Teads wrote in 2021 that "if our measurements are not too wrong it means that using SPECpower data for the c5 would greatly underestimate actual power consumption" ([Davy 2021](SOURCES.md#davy-2021)). On that c5, CPU and memory alone, read by RAPL, drew 187 W at rest, against 66 W for the whole server in our table at the same 96 vCPU: ×2.8. As the article's CPU load test rises, the ratio falls to ×2.1 at 20 % load, ×1.5 at 50 % and ×1.2 at full load. The m5 and the r5 of the article sit at ×3.0 and ×3.8 at rest, and at ×1.0 and ×1.3 at full load in the same test, the r5 on a Xeon 8175M, a Skylake, where our row prices a newer Cascade Lake. Averaged with the article's three other tests at 100 % (AVX-512, memory, worst case), full load is at ×1.4, ×1.3 and ×1.6. The rest of the server comes on top. It is one company article with short tests, so the ×/÷2 energy factor of the [carbon bounds](METHODOLOGY.md#carbon-bounds) keeps its value, and on these instances at low load the real power can sit above the high bound.

#### Batch mode.

Cloud SPECpower is a daemon-only feature (`watch` mode). The `analyze` batch command always uses the proxy model.

### Per-operation energy coefficients

The per-operation energy multipliers (SQL verb weighting, HTTP payload size tiers) are heuristic weights, not measurements. They draw on academic DBMS energy studies and the Cloud Carbon Footprint methodology, but none of these sources measures a per-verb cost. Tsirogiannis et al. (SIGMOD 2010) report that the CPU power of different database operators can differ by as much as 60 % at equal CPU utilization (abstract), and Xu et al. (ICDE 2010) choose query plans by weighing their estimated power against their estimated time (section IV.B). The only per-verb figures in these sources are estimates, those of Lella et al. (EASE 2024, table I of the preprint), from TDP and CPU utilization. On MySQL and PostgreSQL, over two datasets and two machines, they follow the order of our weights in one case of eight only, and an INSERT is estimated at 0.7 to 1.2 times a SELECT, where the weights say 3. The ordering SELECT < DELETE < INSERT/UPDATE is Perf Sentinel's own assumption, and the absolute values are order-of-magnitude estimates. They are relative weights that rank operation classes on the emitting service and bill no database host.

Limitations:

- **No query complexity analysis.** A full table scan SELECT costs more energy than an indexed point lookup, but both get the same 0.5x coefficient. The coefficients capture the average operation class, not the specific query plan. A long-running query also weighs one operation: `duration_us` is never read, so its host cost is not modelled.
- **HTTP payload size requires OTel attributes.** The `http.response.body.size` (or legacy `http.response_content_length`) attribute must be present on HTTP spans. When absent, the coefficient falls back to 1.0x (the base constant). Most HTTP instrumentation libraries do not emit this attribute by default.
- **Not used with measured energy.** When a measured backend provides per-service energy, the per-operation coefficients are ignored: the measured reading replaces the proxy on the same perimeter, the emitting service's host.

Set `per_operation_coefficients = false` to disable this feature and use the flat energy constant for all operations.

### Tracing overhead

Perf Sentinel reads traces, and producing them costs energy its figures do not count: the SDK, the exporter and the collector are outside every term. The one measurement in the registry is large and narrow. Spanergy found that enabling OpenTelemetry tracing raised the energy of the OpenTelemetry Demo by 59.1% under a fixed workload, with every trace kept and energy taken as per-process CPU power from RAPL ([registry entry](SOURCES.md#perdigão-batista-et-al-2026)). No source here measures the overhead under sampling, the usual production setting, or for a whole host.

### Network transport energy

The optional network transport energy term estimates the energy cost of moving bytes between regions. The coefficient (0.04 kWh/GB, fixed since 0.9.25 so every disclosure scales transport identically) is a conservative value below recent whole-network averages (Sustainable Web Design Model v4: 0.059 kWh/GB operational for networks). We take 0.04 as a high value for cross-region server traffic, where inter-datacenter coefficients run as low as 0.001 kWh/GB (Cloud Carbon Footprint), but no source cited here measures that traffic. The disclosure publishes the term with low and high bounds from that sourced 0.001-0.059 range beside the mid value.

Limitations:

- **Wide estimate range.** The sources cited above range from 0.001 to 0.059 kWh/GB depending on the study, year and scope (backbone only vs. full path). Published estimates for 2000 to 2015 vary by up to five orders of magnitude, mostly through system boundary, assumptions and data year rather than method ([Aslan et al. 2018](SOURCES.md#aslan-et-al-2018)). The actual cost depends on the number of hops, distance and infrastructure.
- **The high bound is not a ceiling.** 0.059 kWh/GB is a world average over whole networks. Operators have reported more: 0.07 kWh/GB in 2020 at Telefónica, which has a large mobile network, and 0.3 in 2019 at Sprint, each after a fall of more than 80% in five years ([Mytton et al. 2024](SOURCES.md#mytton-et-al-2024)). Server traffic between cloud regions crosses no access network, so we keep the value. A call between regions that crosses a mobile network, from an edge site on 4G or 5G for example, can sit above the high bound (×1.475).
- **No CDN or compression effects.** Content delivery networks, HTTP compression and connection reuse all reduce the effective transport energy but are not modeled.
- **Cross-region detection is config-based.** The callee region is determined by looking up the target hostname in `[green.service_regions]`. If the hostname is not mapped, Perf Sentinel conservatively assumes same-region (no transport term). This means transport energy is only computed when the user explicitly configures cross-region service mappings.
- **No term for traffic inside a region.** Calls between services of one region, the east-west traffic of a data center and a service's calls to its database included, add no transport energy. The switches and links they cross are not modeled, and no source cited here gives a per-byte figure for them: the 0.001-0.059 kWh/GB range covers backbone and whole-network paths ([registry](SOURCES.md#network-energy-inside-a-data-center)).
- **No last-mile modeling.** The estimate covers backbone transport. The energy cost of the last mile (edge network, client device) is excluded.
- **Linear proportionality assumption.** The kWh/GB model assumes energy scales linearly with data volume. Mytton et al. (2024) find that network energy use is not directly proportional to data volume and that simple kWh/GB calculations "are insufficient": such averages are "useful only for retrospective analysis where total data transfer and total energy consumption are known" ([registry entry](SOURCES.md#mytton-et-al-2024)). In their worked example, a video session adds 0.2 W to the 18 W a fixed line draws regardless of usage. Avoidable transport energy is therefore an attributional share, like the rest of the avoidable figures: on a network that behaves like this one, removing the bytes saves far less than the share attributed to them. The estimate is directional, not precise.
- **Response body only.** Only the response body size (`http.response.body.size`) is counted. The request body (e.g., large POST payloads) is not available in standard OTel HTTP semantic conventions and is excluded. For write-heavy APIs this underestimates transport energy.
- **Caller's grid intensity used for network.** Network infrastructure is distributed across many grids, but Perf Sentinel uses the caller region's carbon intensity as a proxy. This is a known simplification consistent with the directional estimation approach.

The term is computed, displayed and disclosed on every run. `include_network_transport` is deprecated and ignored since 0.9.25: two periods that disagreed on the setting were not comparable, the setting left no trace in the published figures, and a display toggle on a published figure had no remaining justification either.

## Chatty service detection

The chatty service detector only counts HTTP outbound spans (`type: http_out`). A trace with 15 SQL calls to the same database is not "chatty" in the inter-service sense. The threshold is per-trace, not per-endpoint: a trace that fans out across 3 endpoints each making 6 calls (18 total) will trigger at the trace level even though no single endpoint is particularly chatty.

Chatty service findings are NOT counted as avoidable I/O in the waste ratio. They represent an architectural concern (service decomposition granularity), not a batching opportunity.

## Connection pool saturation detection

The pool saturation detector uses a heuristic based on SQL span timestamp overlap, not actual connection pool metrics. It computes peak concurrency by treating each SQL span as an interval `[start, start + duration]` and running a sweep-line algorithm.

Limitations:
- Timestamps from distributed tracing may have clock skew, leading to imprecise overlap detection.
- The detector cannot distinguish between actual pool contention and intentional parallel queries (e.g., scatter-gather patterns).
- The peak is measured within one trace. Many concurrent requests that each hold one connection go undetected, since spans carry no process identity and a sum across traces would add up the pools of every replica. For that contention and for precise monitoring, instrument your application with OTel connection pool metrics (`db.client.connection.pool.usage`, `db.client.connection.pool.wait_time`).

Pool saturation findings are NOT counted as avoidable I/O.

## Serialized calls detection

The serialized calls detector flags sequential sibling spans (same `parent_span_id`) that call different services or endpoints and could potentially be executed in parallel. Severity is `info` to reflect the inherent uncertainty.

False positive considerations:
- Sequential calls to the same service MAY have legitimate data dependencies the tool cannot observe (e.g., "create user" then "send welcome email" where the email needs the user ID).
- The detector skips sequences where all calls share the same normalized template (that pattern is N+1, not serialization).
- The `parent_span_id` field must be present on spans for this detector to work. Traces without parent-child relationships (e.g., flat JSON ingestion without span IDs) will not trigger serialized findings.

The detector reports at most one finding per parent span: the single longest non-overlapping subsequence (found via dynamic programming). If a parent has two disjoint groups of serializable calls separated by overlapping spans, only the longest group is reported.

Serialized call findings are NOT counted as avoidable I/O. They represent a latency optimization opportunity, not an I/O reduction.

## Cross-trace correlation

Cross-trace temporal correlation (`[daemon.correlation]`) requires daemon mode (`perf-sentinel watch`) with sustained, representative traffic. Correlations are statistical: they detect temporal co-occurrences, not causal relationships. A published correlation between an N+1 in service A and pool saturation in service B means they co-occur within the configured time lag more often than independent streams would, not that one causes the other.

A pair is published on its q-value, the p-value of a coincidence test adjusted for the false discovery rate over every eligible pair. The null hypothesis is that, inside each 30 s stratum of the window, source and target findings occur independently and uniformly. This is the event coincidence analysis of [Donges et al. 2016](SOURCES.md#donges-et-al-2016), Eq. 21, applied stratum by stratum, with an edge term for the targets of the next stratum that a source near the end of its own still reaches. [04-DETECTION.md](design/04-DETECTION.md#significance-test-and-publication) gives the formulas.

Limitations:

- **Cold start.** The correlator needs time to accumulate enough observations. With the default `min_co_occurrences` of 5 and a 10-minute window, you need at least 5 co-occurrences within 10 minutes before a correlation surfaces. Low-traffic environments may never reach this threshold. As an order of magnitude, five co-occurrences in five otherwise quiet strata, each holding one source and one target, give a p-value near (1/6)^5, about 1.3·10⁻⁴. Under `fdr_method = "bh"` the q-value is at most the p-value times the number of eligible pairs, so such a pair passes the default `fdr_alpha` of 0.05 while up to about 390 pairs are tested.
- **Shared traffic peak.** A load peak that raises source and target together makes them coincide more often than the null expects, without any coupling. Strata reduce this blind spot, they do not remove it. In the seeded simulation `shared_spike_stratified_fpr_stays_low`, where 60 % of each stream falls inside one shared 60 s spike, the stratified test flags about 0.06 of the independent pairs at 0.05, against about 0.83 for one test over the whole window. A coupling confined to a single 30 s burst cannot be told from a shared burst and is not published (`shared_burst_inside_one_stratum_is_not_published`).
- **False discovery rate per snapshot.** The guarantee holds within one snapshot, not from one snapshot to the next: the daemon tests the same pairs again over overlapping windows. `fdr_method = "bh"`, the default, controls the rate when the tests are positively dependent (PRDS, [Benjamini, Yekutieli 2001](SOURCES.md#benjamini-yekutieli-2001), Theorem 1.2), and no source we found proves that coincidence counts sharing a source meet that condition. `fdr_method = "by"` holds under any dependence (Theorem 1.3) and publishes fewer pairs. Both need p-values that do not err low. A source locked on the end of its strata, more than 200 sources, findings stamped in the future and periodic findings (see below) do not guarantee that, and there neither bounds the rate of false pairs.
- **q depends on the family.** A q-value depends on m, the number of eligible pairs, which moves as endpoints enter and leave the window. A pair close to `fdr_alpha` can appear and disappear from one snapshot to the next with no change in its own counts.
- **Bursts of sources.** Occurrences of one endpoint less than `lag_threshold_ms` from one of its counted sources count once as a source: they stay targets for other pairs but add nothing to `source_total_occurrences` or to the co-occurrences. The trigger rate `confidence` is therefore a rate per burst, not per finding. Without this, the sources of a burst share their targets and the p-value comes out too small. A finding is compared with every source of its endpoint counted over the last `lag_threshold_ms + 2 x trace_ttl_ms` of ingest time, so counted sources lie at least one lag apart whatever the order in which findings arrive. The exception is a finding stamped ahead of the daemon clock: a finding near that stamp, received after that reach has passed, can count too. A finding too late to be compared, for example one from a trace much longer than `trace_ttl_ms` on an endpoint that kept firing meanwhile, stays a target but is not counted as a source, so `confidence` describes the findings that arrive in time.
- **Approximate p-values.** A correlation carries `approximate: true` when a stratum holds more sources than fit `lag_threshold_ms` apart, which only findings stamped in the future produce, when more than 200 source occurrences switch the tail to a normal approximation, which can understate a small p-value, when the null expects no coincidence (`expected_co_occurrences` is 0) although the pair co-occurred, or when `2 × lag_threshold_ms` exceeds the 30 s stratum, a lag the edge term does not model. The first case is a weaker condition than Donges et al. Eq. 17, which asks for sources typically spaced much more widely than the lag. Where that fails, the paper asks for Monte Carlo, and Perf Sentinel relies on an argument of its own: p errs high as long as the counted sources lie at least one lag apart and number at most 200, except for findings stamped in the future and for a source locked on the end of its 30 s strata when the next one holds more targets. The flag changes neither the p-value nor the publication. The config loader warns about a lag too long for the stratum. `approximate: false` does not mean exact: with bursts counted once and these exceptions aside, the model errs toward larger p-values and smaller lifts. Targets that cluster inside a stratum, which the model does not cover, make p larger for bursts much tighter than `lag_threshold_ms`. The effect fades as the gaps inside a burst approach it, and a burst spanning about `lag_threshold_ms` can hit two adjacent source windows, where the direction is not established. [04-DETECTION.md](design/04-DETECTION.md#significance-test-and-publication) gives the seeded rates.
- **Periodic findings.** The null spreads the targets at random inside each stratum. A target that recurs every `lag_threshold_ms` or less follows every source by construction. With one target every 5 s, the null expects 69 % of the sources to coincide and all of them do, so 30 sources give p = 0.692^30, about 1.6·10⁻⁵, without any link. Two unrelated jobs with the same period coincide every time when their phases fall within the lag.
- **Event-time counts.** Counts follow the findings' event time, bounded by the ingest time, so a finding stamped in the future counts at the time the daemon analysed it. The window ends at the latest counted time. A daemon that receives live traffic and, at the same time, a replay of traces older than the window does not count the replayed findings. A wall clock that steps forward and is then corrected leaves counts blank until real time catches up.
- **Recent sources.** Sources from the last `lag_threshold_ms` have not had time to meet their targets yet. They count in the expectation but not yet in the co-occurrences, which makes the test more cautious, not less.
- **Batch mode not supported.** The `analyze` command does not run the correlator. Cross-trace correlation is inherently a streaming concern.
- **Cardinality.** The `max_tracked_pairs` cap (default 10000) prevents unbounded memory growth. If you have many distinct finding types across many services, some pairs may be evicted before reaching the co-occurrence threshold. Eviction drops the lowest-count pairs first, then the stalest.
- **Distinct endpoints.** Every distinct endpoint (finding type, service, grouping, template) seen in the window is kept until the window forgets it, with no cap. A service whose templates do not normalize well (literals left in SQL or URLs) keeps each variant for the whole `window_minutes`.
- **Pairing reach.** The pairing deque spans the findings analysed in the last `lag_threshold_ms + 2 x trace_ttl_ms`, about a minute at the default 30 s TTL, and every incoming finding scans it. Its size and that scan scale with `trace_ttl_ms`, not with `window_minutes`.
- **Long traces.** Findings pair on their own first-span timestamps, but a finding can only meet the ones analysed within about `lag_threshold_ms + 2 x trace_ttl_ms` of it. A trace that stays open longer than about one `trace_ttl_ms` reaches analysis late and may miss pairs with findings from shorter traces.
- **Timestamps.** A finding whose `first_timestamp` is missing or not UTC is placed at the time the daemon analysed it. Clock skew between hosts shifts the measured lag and can swap source and target.

To consume correlations:

- Run a daemon: `perf-sentinel watch --otlp-grpc 0.0.0.0:4317`.
- Query: `perf-sentinel query correlations`.
- Or open the dashboard generated by `perf-sentinel report` from a payload that includes correlations (only daemon-produced reports do).

Batch `analyze` always reports an empty correlations array. This is expected, not a bug.

## OTel source code attributes

Findings include a `code_location` field (with `function`, `filepath`, `lineno`, `namespace`) when the OTel spans carry the corresponding `code.*` attributes: the stable `code.function.name`, `code.file.path` and `code.line.number`, or the legacy `code.namespace`, `code.function`, `code.filepath` and `code.lineno`. Over OTLP, an I/O span without any of them takes the code location of its nearest ancestor that has one, within the same service and up to eight levels up. This enables source-level annotations in SARIF reports (GitHub/GitLab inline annotations).

Limitations:

- **Most OTel auto-instrumentation agents do not emit a line number or a file path.** Manual instrumentation or agent-specific configuration is required, and the Spring Boot starter emits no `code.*` attribute at all by default (see [INSTRUMENTATION.md](./INSTRUMENTATION.md#6-code-location)). Over OTLP, `code.line.number` and `code.lineno` are read only as integers. Without these attributes, findings appear without source location (no noise, graceful degradation).
- **The function name is the most commonly available attribute.** If only `code.function.name` or `code.function` is present, the CLI displays it but SARIF cannot produce a `physicalLocation` (which requires at least a file path).
- **Line numbers may be approximate.** Some agents report the method entry point, not the exact line of the I/O call.
- **Structural findings point at a representative call.** `serialized_calls`, `excessive_fanout`, `chatty_service` and `pool_saturation` span several calls, so their `code_location` is that of one call (the first of the sequence, the first child, the first HTTP call, the first SQL span), not of the whole pattern.
- **Hostile `code.filepath` values are dropped from SARIF.** The OTel `code.filepath` attribute is attacker-controlled. Before emission as a SARIF `artifactLocation.uri`, Perf Sentinel rejects URI-like strings, absolute paths, path traversal (literal and percent-encoded), double-encoded percent sequences, overlong UTF-8 prefixes, control characters and BiDi/invisible Unicode (Trojan Source class). Findings with rejected filepaths still appear in the report, only without a `location`.

## Daemon query API

The `perf-sentinel query` subcommand and the `/api/*` HTTP endpoints expose the daemon's internal state. The query API has no per-identity authentication or authorization: shared keys gate the writes, the acks listing and the incidents, and every read once `[daemon] require_read_key = true` (see [QUERY-API.md](QUERY-API.md#read-gate)). Any other access control must be handled externally via network policies or a reverse proxy, same as the OTLP ingestion endpoints. See "No authentication" above.

- **Kill-switch.** Setting `[daemon] api_enabled = false` disables all `/api/*` routes while keeping OTLP ingestion and `/metrics` active. Use this when the daemon runs in an environment where even loopback exposure of findings is unacceptable. `/metrics` still exposes finding counts via `perf_sentinel_findings_total` and related counters, so the query API flag does not remove all observable output.
- **Memory is not reclaimed by `api_enabled = false` alone.** The `FindingsStore` ring buffer is still populated each tick even when the API is disabled, because detection runs before the API check. To reclaim that memory, set `[daemon] max_retained_findings = 0`. This short-circuits the store's `push_batch` and keeps the daemon's RSS minimal when the query API is off.
- **Response size caps.** `/api/findings` caps at 1000 entries per request (`?limit=` parameter is clamped). `/api/correlations` truncates to the 1000 lowest q-values. These caps protect against expensive large-response requests when the daemon has built up a large memory footprint.
- **Retained findings are bounded.** The `FindingsStore` ring buffer (default 10,000 findings) evicts the oldest entries when full. For high-traffic daemons, increase `max_retained_findings` or accept that older findings will not be queryable.
- **No persistence.** The daemon stores findings in memory only. A restart clears all retained findings and correlation state. For investigating traces older than the 30-second live window (production incidents looked at after the fact), see [RUNBOOK.md](RUNBOOK.md).
- **Hub delivery is bounded, coalesced, and non-durable.** When `[daemon.hub_export]` is enabled, repeated signatures replace their pending value. After Hub acknowledgment they are suppressed for one hour unless severity worsens. `max_pending` caps both pending and recently acknowledged signatures. Capacity eviction is visible through `perf_sentinel_hub_export_dropped_total`. A process restart clears anything not yet acknowledged by the Hub and forgets recent acknowledgments, so active signatures may be sent again harmlessly. The Hub's hourly poll is a recovery safety net, but `/api/findings` returns at most 1000 entries, so sustained production delivery should use the push exporter rather than polling alone.
- **Findings history in Grafana is as deep as the Hub, and day-granular.** The `History (Hub)` row of the findings dashboard reads PerfSentinelHub (0.3.0 and later), not the daemon: without a Hub the dashboard cannot look back, whatever the time picker says. The Hub records the days it observed a finding, on its own clock in UTC, starting the day it was upgraded, keeps them for `Hub:Retention` (180 days by default), and counts detections per day only from the detection ledgers of daemons on 0.37.0 and later (PerfSentinelHub 0.8.6 and later), so the row's `Detections` and `Extra I/O ops` stay blank for older daemons and for the days before their upgrade, and are a lower bound on a day with gaps (restart, sampling, shed traces). The row's acknowledgment columns need daemons from 0.24.0, whose `GET /api/acks?include_toml=true` the Hub mirrors.

## Automated pg_stat ingestion from Prometheus

The `--prometheus` flag on `pg-stat` scrapes metrics exposed by `postgres_exporter`. This requires:

- A running `postgres_exporter` instance configured to collect `pg_stat_statements` metrics.
- The Prometheus endpoint must be reachable from the machine running Perf Sentinel.
- Only the metrics available in the Prometheus exporter are used. Some fields present in the raw `pg_stat_statements` view (e.g. `blk_read_time`, `blk_write_time`) may not be exposed by all exporter versions.

The existing `--input` file path mode is unchanged and remains the recommended approach for CI pipelines.

Both `pg-stat` and `mysql-stat` accept `--metric`, `--query-label` and `--calls-metric` to name the time series, the label carrying the statement text and the call-counter series, because an exporter running a hand-written query or a recording rule names its own. `mysql-stat` adds `--rows-sent-metric` and `--rows-examined-metric` for the two other counter series it joins, plus `--schema-label`, since the schema is part of the identity its queries fold on. An empty value on any counter flag skips that query. Both also take `--unit`: `seconds|milliseconds` on `pg-stat`, and `seconds|milliseconds|picoseconds` on `mysql-stat`, since Performance Schema counts `SUM_TIMER_WAIT` in picoseconds and a recording rule usually forwards that column untouched. Without a label match the ranking falls back to the opaque identifier (`queryid`, `digest`) rather than collapsing every row into one. Both scrapes aggregate a statement across the databases and users the exporter labels it with, so one statement is one ranked row. On MySQL the schema is part of that identity and stays visible. On PostgreSQL `datname` and `user` are folded away since the report does not carry them. `instance` and `job` stay in the identity, so a Prometheus scraping several database servers ranks each server's copy of a statement on its own figures rather than summing them into a row that names no server.

Both also take `--selector`, label matchers every query filters on (`'namespace="shop",db_role="primary"'`), for an exporter that serves several tenants or a primary with its replicas: unfiltered, their rows are ranked together. Two limits stay. The counters are cumulated since the last `pg_stat_statements_reset()` (or server restart on MySQL), so the ranking covers that whole span and not the window an analysis looks at. And the cross-navigation from a finding matches the normalized SQL against the statement text the label carries, so an exporter query that truncates that text leaves long statements unmatched.

## Automated mysql-stat ingestion from Prometheus

The `--prometheus` flag on `mysql-stat` scrapes `mysqld_exporter`'s `perf_schema.eventsstatements` collector, which is **off by default**: the exporter needs `--collect.perf_schema.eventsstatements`.

That series carries cumulated execution time. The collector publishes `COUNT_STAR`, `SUM_ROWS_SENT` and `SUM_ROWS_EXAMINED` as series of their own, so one query each fetches them and joins on the digest identity, which is what fills the four rankings:

- A counter series the exporter does not publish leaves its column at `0` rather than an invented figure, and logs a `WARN` naming it. Without the call count in particular, `mean_exec_time` repeats `total_exec_time` and two rankings lose their signal.
- The identity is `digest` plus the schema label. A recording rule that renames `schema` would merge two schemas into one row with their times summed, so `--schema-label` names it.

A `performance_schema` file export (`--input`) needs no collector enabled on the exporter and carries `AVG_TIMER_WAIT` as measured rather than derived. Prefer it whenever the export is available. The Prometheus path is for fleets where only the exporter is reachable.

## Secrets and credentials

Perf Sentinel never stores secrets in config output. For scrapers that need credentials, the env-var-preferred pattern applies across the board:

- **Electricity Maps API key**: `PERF_SENTINEL_EMAPS_TOKEN` env var. A `[green.electricity_maps] api_key` in the config file works but emits a warning at load time, because checked-in config files are a common source of accidental credential leaks.
- **PostgreSQL connection string** for `pg-stat --connection-string`: `PERF_SENTINEL_PG_CONNECTION` env var. Passing a connection string with a plaintext password on the CLI also works but emits a warning (recommend `.pgpass` for production).
- **Scraper endpoint URLs** (Scaphandre, cloud energy, Electricity Maps, pg-stat Prometheus): credentials in the URL (`http://user:pass@host`) are rejected at config load. Use the scraper's native auth mechanism instead.
- **TLS key file**: `[daemon] tls_key_path` permissions are checked at startup, and a world- or group-readable key emits a warning.

The daemon never writes secrets to stdout/stderr: all scraper error paths use `redact_endpoint` to strip userinfo from any URL before logging.

When the daemon runs with `api_enabled = true`, the query API exposes findings (not secrets) with no per-identity authentication, and with no key at all unless `[daemon] require_read_key = true`. Restrict loopback access via network policies or a reverse proxy or set `api_enabled = false` to disable the API surface entirely.

## Electricity Maps API

- **API key required.** The Electricity Maps integration requires an API key. The free tier is for non-commercial use only, so a production deployment needs a paid plan. The key should be provided via the `PERF_SENTINEL_EMAPS_TOKEN` environment variable rather than in the config file.
- **HTTPS strongly recommended.** When the configured endpoint is `http://` (cleartext) and an auth token is set, Perf Sentinel emits a warning at config load. The Electricity Maps production API is served over HTTPS only, so an `http://` endpoint is almost always a misconfiguration or a local test setup.
- **Rate limits.** Each plan carries its own request quota. One zone costs 8,640 requests a month at the default `poll_interval_secs = 300` and about 720 at 3600, so size the interval to the plan, or use the embedded hourly profiles instead.
- **Daemon only.** The Electricity Maps scraper runs only in `perf-sentinel watch` mode. Batch mode (`analyze`, `tempo`, `calibrate`) uses the embedded profiles.
- **Staleness fallback.** If the API is unreachable for longer than 3x the poll interval, the scraper falls back to embedded hourly or annual profiles.

## Grid operator feeds (RTE éCO2mix, NESO, Fingrid, Energinet, REE e·sios, Open Electricity, MAVIR, em6)

- **One country each, national or bidding-zone values.** Every region mapped to a feed gets the value of its national grid (or of `DK1` / `DK2`, or of an Australian region), which is wrong for a region outside that grid. NESO covers Great Britain, not Northern Ireland, and REE e·sios mainland Spain, not the islands.
- **Not the same basis.** RTE, Fingrid 266, REE e·sios, Open Electricity and em6 count the direct emissions of domestic production. NESO, Fingrid 265 and Energinet count consumption, imports included. None is given as lifecycle, so they read lower than an Electricity Maps `lifecycle` intensity, and a production basis understates a grid that imports a lot. Compare figures across regions with that in mind.
- **Estimates, not settlements.** RTE replaces its real-time values with consolidated ones later, Energinet says its initial values will generally not be corrected, and NESO's `actual` is an estimate from metered generation; Perf Sentinel never revisits a past value. NESO sometimes stops updating `actual` and copies it onto each new window; Perf Sentinel treats an estimate identical on 4 consecutive windows while the forecast moves as frozen and uses the newest forecast instead, which also means a genuinely flat grid with a moving forecast reads the forecast.
- **Computed or inferred figures.** Open Electricity publishes no intensity: Perf Sentinel computes it from emissions and generation per technology, at the newest interval rooftop solar covers, so an Australian value can be an hour and a half old.

- **No live feed for Hungary since 0.58.4.** From 0.32.0 to 0.58.3 the MAVIR feed read an intensity four times too low by the labels of MAVIR's own charts, and the corrected value does not follow the generation mix either. The feed is suspended until MAVIR confirms the unit and what its series counts, and a month of values follows the mix. Regions named `hu` or `hu-central` take the annual figure of Ember.
- **No estimation metadata.** Rows carry no `intensity_estimated` flag, none of these APIs exposes one.
- **Terms of use.** NESO forbids selling or re-hosting access to its API; Energinet asks vendors not to poll from every unit of an application; Fingrid limits each key to 10,000 calls a day and one every 2 seconds. A key shared across many daemons can hit the Fingrid limits, and the free Open Electricity plan allows 500 calls a day. REE e·sios forbids commercial use, Open Electricity's CC BY-NC 4.0 excludes it, and em6 grants no open licence: `docs/CONFIGURATION.md` quotes their terms.
- **Corporate proxies.** Some TLS-inspecting proxies block a whole domain (`opendatasoft.com` for RTE was seen blocked). The scraper then fails and scoring falls back to the embedded profiles, with a warning after 3 consecutive failures.
- **Daemon only.** Batch mode uses the embedded profiles.

## Tempo ingestion

- **Protobuf format.** The `perf-sentinel tempo` subcommand requests traces as OTLP protobuf from Tempo's HTTP API. Tempo must be configured to serve protobuf responses (the default).
- **Parallel fetch concurrency cap.** The search-then-fetch flow (`--service --lookback`) fetches matching trace bodies in parallel via a `tokio::task::JoinSet`, capped at 16 in-flight requests by default through a semaphore. `--fetch-concurrency` or `[tempo] fetch_concurrency` sets the cap from 1 to 64. Per-fetch timeout is 30s (vs. 5s for the search step) to allow a wide fanout trace body to be assembled from ingesters and long-term storage. On a capacity-constrained Tempo deployment with long lookback windows (e.g. 24h), some fetches may still time out. Remedy: lower that cap, or Tempo-side scale `tempo-query-frontend` replicas, tune `max_search_duration` and `max_concurrent_queries`.
- **Memory of a run.** A run holds its traces in memory. Measured on the `0.43.1` Linux binary against a stub with synthetic traces, 16 reads at once: 137 MiB of peak resident memory for 100 traces of 200 spans, 312 MiB for 500 of 200, 446 MiB for 100 of 2,000, 1,751 MiB for 500 of 2,000. `--memory-limit-mib` caps a process's address space on Linux, so a run past the cap aborts on its own, with SIGABRT (exit 134 through a shell, 139 as the first process of a container) rather than one of the exit codes in [CI.md](CI.md#exit-codes). Address space runs above resident memory, so leave a margin: on the arm64 Linux binary of `0.43.2`, 500 traces of 200 spans always passed under 448 MiB and always aborted under 352 MiB, 100 traces of 2,000 spans always passed under 576 MiB and always aborted under 512 MiB. The boundary moves between runs. Each analysis thread reserves its own stack and allocator space, so a capped run analyzes on one thread, as those runs did. `RAYON_NUM_THREADS` sets another count, which needs a higher cap. Commands the process starts inherit the cap: the one `capture` wraps, which a JVM rarely survives, and `cosign` and `gh` under `verify-hash`.
- **Ctrl-C preserves partial results.** Interrupting a long parallel fetch aborts every in-flight task and returns whatever traces had already completed, and the report says so in a `partial_fetch` warning. The CLI surfaces the dedicated `TempoError::Interrupted` error if zero traces completed before the signal, so CI quality-gate paths can distinguish an operator abort from a real empty result (`NoTracesFound`).
- **Search API.** The search mode uses Tempo's `GET /api/search` endpoint which may not be available on all Tempo deployments (requires the search feature to be enabled in Tempo).

## gCO2eq energy constant (legacy section, kept for cross-references)

The carbon estimation uses a fixed energy constant (`0.1 mWh per I/O operation`) as a rough order-of-magnitude approximation. See Carbon estimates accuracy above for the complete methodology and disclaimer.

## pg_stat_statements ingestion

- **No trace correlation.** `pg_stat_statements` data has no `trace_id` or `span_id`. It cannot be used for per-trace anti-pattern detection (N+1, redundant). It provides complementary hotspot analysis and cross-referencing with trace-based findings. Like `performance_schema` digests, it drives rankings only and never feeds energy, carbon or waste: the only database host energy signals are a measured cgroup (`[green.alumet.database]`), a declared cluster (`[green.database_static]`) and the CPU query of the declared hosts (its `cpu_query`, on hosts of their own or on an application node).
- **CSV parsing.** The CSV parser handles RFC 4180 quoting (double-quoted fields, escaped `""`), but assumes UTF-8 input. Non-UTF-8 files will fail to parse.
- **Pre-normalized queries.** PostgreSQL normalizes `pg_stat_statements` queries at the server level. Perf Sentinel applies its own normalization on top for cross-referencing, which may produce slightly different templates.
- **No direct PostgreSQL connection.** In file mode (`--input`), Perf Sentinel reads exported CSV or JSON files. The `--prometheus` flag scrapes `postgres_exporter` metrics instead of connecting to PostgreSQL directly. See "Automated pg_stat ingestion from Prometheus" above for Prometheus-specific limitations.
- **Entry count.** The parser pre-allocates memory based on input size, capped at 100,000 entries. Files exceeding 1,000,000 entries (CSV rows or JSON array elements) are rejected with an error to prevent memory exhaustion.

## Share cards

A share card proves that a key signed these figures and that nobody changed them since, nothing more. See [`SHARE-CARD.md`](./SHARE-CARD.md) for the contract.

- **No third-party timestamp.** The signed day is the signer's own claim. A retired key still vouches for any card dated inside its window, so someone who steals a retired key can date a card there. Revoking the key closes that, at the cost of every card it signed, honest ones included.
- **Social networks strip metadata.** They re-encode images, which drops the PNG `iTXt` chunk, and probably the PDF attachment of a carousel too. Dropping a file on the verify page only works with the original file, so the QR code is the main path.
- **An edited SVG loses its payload.** An editor that opens an SVG card and saves it again usually rewrites or drops its `<metadata>` element, so the file then reads `no_card_payload`. The QR code stays the way to check it.
- **A re-saved JPEG XL loses its payload, and social networks do not take it.** An editor or a converter that writes a JPEG XL card again usually drops its `pscd` box, so the file then reads `no_card_payload` and the QR code stays the way to check it. Social networks do not accept JPEG XL images: post the PNG.
- **The JPEG XL container was checked against two decoders.** A test decodes the card with jxl-rs and jxl-oxide. Chrome and Firefox decode JPEG XL with jxl-rs, and jxl-oxide is a second, independent decoder no browser ships. libjxl (`djxl`) was not checked.
- **The QR code carries less than the file.** The compact payload holds the angle, the period, the large figures, the before-fix period, the domain, the key and the day. It carries neither the free fields, the scope, the equivalence nor the CO2 line: only the original file proves those.
- **A republished image proves its figures, not its pixels.** A social network re-encodes an image and strips its metadata, so only the QR code survives, and it proves the figures, never the pixels around it. `verify-card` prints those figures (`figures`) and the verify page shows them: compare them with the image. On the original file, a second signature (`content_sig`) covers the file itself, so a genuine envelope copied onto an edited image reads `content_modified`.
- **The PNG card chunk's place ahead of the image data is not signed.** The content leaves the card's `iTXt` chunk out, so moving it among the chunks between `IHDR` and the first `IDAT` keeps the same content. That changes nothing visible: the engine's PNG holds no other chunk there, so a file it wrote has one place for it, and in a file with other ancillary chunks a viewer draws from `IHDR`, `PLTE` and `IDAT` only, never from a text chunk. The SVG element and the JPEG XL box, by contrast, must sit where the engine writes them, since a moved SVG element could change what the file draws.
- **Any re-save of an original file reads as modified.** An editor that saves the file again, even without a visible change, gives `content_modified`, `no_card_payload` when it drops the envelope, or `malformed_input` when it compresses the PNG chunk or moves the SVG element or the JPEG XL box.
- **Level 1 proves integrity, not who signed.** Anyone can make a key. Without a key published by the card's domain (level 2), a valid signature only says the card was not edited after signing.
- **The DNS-over-HTTPS resolver sees the lookup.** `verify-card --online` sends the card's domain to the resolver (`cloudflare-dns.com` by default, or `--doh`), along with the caller's IP address, and fetches the domain's `/.well-known/perf-sentinel-key`, which shows that IP to the domain.
- **PNG, SVG and JPEG XL bytes are reproducible per target.** The same input and key give the same PNG, the same SVG and the same JPEG XL on one build target. Floating-point rasterization and outline scaling may differ across architectures, so two machines can produce different bytes for the same card. Both verify.
- **An SVG card's text is outlines.** Its text is drawn as glyph shapes, so it cannot be selected or searched, and a screen reader gets the `<title>` only.
- **A threshold story is narrow.** Its before-fix period is the period of the trace its figure comes from, not a measured period of the whole endpoint. "No longer triggers the alert" means that on a day after the fix, the daemon saw passes below the threshold and no detection, not that every pass stays under it.
- **A curve's earlier bars are checked by the Hub.** The signed `covered_days` and `restart_days` cover the card's period only. The scope line counts the days of every bar, but the completeness of the earlier periods is checked by the Hub when it builds the card, not signed.
- **The curve names no fix.** A curve card prints no "confirmed by measurement" line, since it shows a trend, not a fix.
