# Changelog

All notable changes to the perf-sentinel Helm chart are documented in
this file. Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
From version 0.9.0 the chart `version` tracks the perf-sentinel
application version, replacing the earlier independent `0.2.x` chart
line. The two are not locked together: an application release bumps
both, while a chart-only release bumps `version` alone and leaves
`appVersion` on the last application release, as `0.9.16`, `0.9.18`
through `0.9.21`, `0.9.27` and `0.26.3` did. Read `appVersion` in `Chart.yaml`, never
the chart version, to know which daemon image ships.

## [0.58.5]

### Changed

- **`appVersion` moves to `0.58.5`.** The HTML report, the terminal views
  and the example Grafana dashboards are easier to read: figures with the
  right units, the fix before the trace, short panel descriptions. No
  metric, detection, carbon figure, chart value or template changes.

## [0.58.4]

### Changed

- **`appVersion` moves to `0.58.4`.** The `[green.mavir]` grid feed
  (Hungary) is suspended: versions 0.32.0 to 0.58.3 read its intensity too
  low. The section still loads, with a warning. Regions named `hu` or
  `hu-central` take the annual Ember figure, and any other Hungarian region
  name counts 0 g without `[green] hourly_profiles_file` or Electricity
  Maps. No chart value or template changes.

## [0.58.3]

### Changed

- **`appVersion` moves to `0.58.3`.** The cross-trace correlator, off by
  default, counts a burst or a steady flow of findings of one endpoint once
  per lag, whatever order they arrive in. It could publish pairs with no
  link before. With `[daemon.correlation]` on, `source_total_occurrences`
  and `co_occurrence_count` go down for such endpoints. The disclosure PDF
  no longer calls the network coefficient a ceiling. No carbon figure
  changes. No chart value or template changes.

## [0.58.2]

### Changed

- **`appVersion` moves to `0.58.2`.** The PDF written by `disclose-pdf` says
  where the energy of the report comes from, power readings, SPECpower
  tables, the I/O proxy or a mix, and no longer calls an estimate measured.
  The Overview of the HTML dashboard lists a finding seen in several traces
  once. No figure, metric or API changes in the daemon. No chart value or
  template changes.

## [0.58.1]

### Changed

- **`appVersion` moves to `0.58.1`.** Text corrections in the periodic
  disclosures written by `disclose` and `disclose-pdf`: the ESRS E1
  crosswalk follows the 2026 revision of the standard, with the former
  numbers beside the new ones, and the PDF no longer reads as a claim of
  conformity to ISO/IEC 21031. No figure, metric or API changes in the
  daemon. No chart value or template changes.

## [0.58.0]

### Changed

- **`appVersion` moves to `0.58.0`.** The low and high bounds of the
  total CO2 widen for a daemon that keeps the default embodied carbon
  value: that term goes from about ×/÷3 to about ×/÷36, under
  `ghg_lognormal_bounds_v3`. Set
  `[green] embodied_carbon_per_request_gco2` from your own servers and
  traffic to keep ×/÷3. Central values and avoidable figures do not
  change. A disclosure period that mixes windows archived by `0.57.0`
  or earlier with windows of `0.58.0` publishes no bounds, so upgrade at
  the start of a period. The image is built with Rust 1.101.0. No chart
  value or template changes.

## [0.57.0]

### Changed

- **`appVersion` moves to `0.57.0`.** `m8i` and `c8i` hosts are priced on
  Granite Rapids instead of Emerald Rapids: their modeled energy and
  carbon drop by 29% at idle and 44% at full load, with no change in
  workload. `r8i` and `r8a` get a power profile. An instance type on AWS
  Graviton5 or in an AWS `x` family is still not priced, and the daemon
  now says why. A `[green.cloud]` section that lists no service, while no
  declared host sets a `cpu_query`, warns at startup. No chart value or
  template changes.

## [0.56.0]

### Changed

- **`appVersion` moves to `0.56.0`.** The daemon does not change: its
  analysis worker stays on one thread. Batch commands run from the image
  (`analyze`, `diff`, `report`, `tempo`, `jaeger-query`) analyze on one
  thread per core of the CPU limit, or on one thread under
  `--memory-limit-mib`, and `RAYON_NUM_THREADS` sets another count. JSON
  and SARIF reports are written through a buffer. No chart value or
  template changes.

## [0.55.0]

### Changed

- **`appVersion` moves to `0.55.0`.** The carbon bounds move to
  `ghg_lognormal_bounds_v2`: the high bound of a RAPL reading
  (Alumet, Scaphandre, Kepler) now covers the wall energy the counters
  miss, and a measured Alumet database or broker host takes the same
  factor. A disclosure period holding a window archived by an earlier
  daemon publishes no bounds. No chart value or template changes.

## [0.54.0]

### Changed

- **`appVersion` moves to `0.54.0`.** Security hardening from an
  audit. The OTLP gRPC listener takes at most 512 connections, sends
  HTTP/2 keepalive pings and closes a connection after two minutes,
  and exporters reconnect. The daemon refuses an archive, rollup or
  acknowledgment file another user owns: the files it creates on the
  chart's volume are its own, so nothing changes there. URL fragments,
  matrix parameters and userinfo leave the HTTP templates, so the
  findings of such URLs get new signatures and their acknowledgments
  need a new look. No chart value or template changes.

## [0.53.0]

### Changed

- **`appVersion` moves to `0.53.0`.** An N+1 loop longer than
  `window_duration_ms` is now reported: the window bounds the pause
  between two occurrences, and the groups still dropped are counted in
  the new `perf_sentinel_n_plus_one_window_dropped_total` counter.
  Spring Boot services traced through Micrometer get exact URL
  templates, their route as source endpoint, Pulsar, RabbitMQ and JMS
  publishes and listeners, and Hibernate loops read as
  `n_plus_one_sql`. Some finding signatures change, so acknowledgments
  of those findings need a new look. No chart value or template
  changes.

## [0.52.1]

### Changed

- **`appVersion` moves to `0.52.1`.** The embedded grid intensities are
  refreshed from Ember's 2025 data: Belgium (`europe-west1`) rises from
  109.3 to 151.3 gCO2e/kWh, the other national rows move by less than
  3 percent, and the Belgian and Australian hourly profiles are
  renormalized. No chart value or template changes.

## [0.52.0]

### Changed

- **`appVersion` moves to `0.52.0`.** Cross-trace correlations are published
  on the q-value of a stratified coincidence test instead of their
  confidence, set by `[daemon.correlation] fdr_alpha` (default 0.05) and
  `fdr_method` (`"bh"` or `"by"`), and `min_confidence` is deprecated.
  Acknowledgments take an optional kind (`false_positive`, `intentional`,
  `other`).
- The commented `[daemon.correlation]` example documents `fdr_alpha` and
  `fdr_method`. No value or template changes.

## [0.51.1]

### Changed

- **`appVersion` moves to `0.51.1`.** The image is built with `serde_json`
  1.0.157, which fixes RUSTSEC-2026-0649 and RUSTSEC-2026-0650: a crafted
  JSON input could overflow the daemon's stack. The share card says observed
  instead of measured. No chart value or template changes.

## [0.51.0]

### Changed

- **`appVersion` moves to `0.51.0`.** Carbon low and high bounds are derived
  term by term (energy per source, PUE, grid intensity, embodied, transport,
  database and broker hosts) and can be asymmetric, in place of half and
  double the central value. The rows of `/api/detections` and the detection
  push to the Hub carry new per-day fields, disclosures are written as
  schema v1.9 and share cards as format 2. A calibration file written by an
  earlier version keeps pricing the flat proxy until `calibrate` runs again.
  No chart value or template changes.

## [0.50.3]

### Changed

- **`appVersion` moves to `0.50.3`.** The image is built with updated
  dependencies, among them `sha2` and `pin-project-lite`, whose previous
  versions were yanked from crates.io. The daemon behaves as in 0.50.2. No
  chart value or template changes.

## [0.50.2]

### Changed

- **`appVersion` moves to `0.50.2`.** The daemon now groups an HTTP target
  written with an upper-case scheme (`HTTP://Svc/api/x`) with its lower-case
  form, so such calls no longer form a group of their own. No chart value or
  template changes.

## [0.50.1]

### Changed

- **`appVersion` moves to `0.50.1`.** The image is built with Rust 1.100.1
  and updated dependencies. The daemon behaves as in 0.50.0: the memory
  saving of this release is in batch analysis. No chart value or template
  changes.

## [0.50.0]

### Added

- **`appVersion` moves to `0.50.0`.** The daemon's detection ledger counts a
  signature apart in each grouping, serves the split on
  `GET /api/detections?split=grouping` and pushes it to PerfSentinelHub on
  `/api/import/detections/by-grouping`, falling back to the older route on a
  Hub without it. `[daemon.detections] max_signatures_per_day` now caps rows,
  and its default goes from 10000 to 50000. No chart value or template changes.

## [0.49.0]

### Added

- **`appVersion` moves to `0.49.0`.** An incident carries the saturation of
  the resource its alert is about, read from the alert annotation named by
  `[daemon.incidents] saturation_annotation` (default
  `perf_sentinel_saturation`). A config that sets the new key is refused by an
  older daemon. No chart value or template changes.

## [0.48.1]

### Fixed

- **`appVersion` moves to `0.48.1`.** The daemon's avoidable energy and
  carbon no longer charge the waste of spans with no region to the services
  that have one, and the detection ledger sends the region-resolved op counts
  that go with that carbon. No chart value or template changes.

## [0.48.0]

### Added

- **`appVersion` moves to `0.48.0`.** The daemon publishes the avoidable part
  of its scored energy and carbon in
  `perf_sentinel_scored_avoidable_energy_kwh_total` and
  `perf_sentinel_scored_avoidable_carbon_gco2_total`, the operational tier a
  disclosure computes. No chart value or template changes.

## [0.47.0]

### Added

- **`appVersion` moves to `0.47.0`.** The daemon counts the I/O events its
  per-trace `max_events_per_trace` cap drops in
  `perf_sentinel_trace_events_dropped_total`, warns once on the first drop of
  a run, and names the count and the current cap in the `tuning` warnings of
  `/api/export/report`. No chart value or template changes.

## [0.46.0]

### Changed

- **`appVersion` moves to `0.46.0`.** The daemon handles dates with `jiff`
  instead of `chrono`, which RustSec flagged unmaintained, and keeps the
  timestamp form of its ack store, archives, daily rollups and API answers, so
  a daemon upgraded on an existing volume reads its files unchanged. The image
  is built with Rust 1.100.0. No chart value or template changes.

## [0.45.0]

### Fixed

- **`appVersion` moves to `0.45.0`.** The daemon counts a SQL query once when
  two instrumentation layers record it as sibling spans (Laravel + PDO,
  SQLAlchemy + asyncpg) or when its spans reach it in several export requests,
  and Rails prepared statements and attribute-less Active Record spans no
  longer add events. A trace split over export requests is stitched again when
  it leaves the window, so its findings get their real endpoint and framework.
  OTLP conversion on the daemon takes 9 to 20% longer, and a trace keeps up to
  `[daemon] max_events_per_trace` more records. No chart value or template changes.

## [0.44.1]

### Changed

- **`appVersion` moves to `0.44.1`.** `skrifa` moves to 0.50.0 and `lopdf` to
  0.47.0 inside the binary, and the share cards and disclosure PDFs render to the
  same bytes as with 0.44.0. No chart value or template changes.

## [0.44.0]

### Changed

- **`appVersion` moves to `0.44.0`.** The daemon masks upper-case alphanumeric
  codes and hex ids in URL paths as `{id}`, and the ids of a source endpoint
  taken from the raw URL when `http.route` is absent. Findings on such URLs get
  a new signature, so their acknowledgments must be renewed. No chart value or
  template changes.

## [0.43.2]

### Changed

- **`appVersion` moves to `0.43.2`.** `perf-sentinel tempo` says in its report when
  reads failed and it covers fewer traces than its search matched. The daemon does
  not run this path. No chart value or template changes.

## [0.43.1]

### Changed

- **`appVersion` moves to `0.43.1`.** `perf-sentinel tempo` applies its deadlines
  to the response body as well as the headers, and reports `most fetches failed`
  as soon as failed reads outnumber the traces that answered. The daemon does not
  run this path. No chart value or template changes.

## [0.43.0]

### Changed

- **`appVersion` moves to `0.43.0`.** `perf-sentinel tempo` gains
  `--fetch-concurrency` and a `[tempo] fetch_concurrency` key, 16 by default as
  before. The daemon does not use the key, but it validates it at load like
  every subcommand that loads the config, so a value outside 1 to 64 in a shared config stops it from
  starting. No chart value or template changes.

## [0.42.1]

### Changed

- **`appVersion` moves to `0.42.1`.** The daemon now releases its memory guard
  after 60 seconds inside the hysteresis band, or one `trace_ttl_ms` when that
  is longer, so a working set parked below the mark no longer refuses every
  span until a restart. A working set that stays at or above the mark keeps
  ingest rejected.
- `PerfSentinelMemoryPressureRejecting` reads
  `avg_over_time(perf_sentinel_ingest_memory_pressure[15m]) > 0.15
  and present_over_time(perf_sentinel_ingest_memory_pressure[2m])` instead of
  the raw gauge. A daemon cycling against its mark flips the gauge back to `0`
  on each release, and each flip would reset the rule's 5-minute `for`, so the
  alert would never fire while spans were refused. It now fires 8 minutes into
  a continuous rejection instead of 5, on a single rejection of 3 minutes and
  on a cycle that rejects 20% of the time, and resolves about 13 minutes after
  rejection stops, or 2 minutes after the pod is replaced.

## [0.42.0]

### Changed

- **`appVersion` moves to `0.42.0`.** With `[daemon.incidents]` enabled, the
  daemon now acknowledges and drops `deploy` and `restart` alerts by default,
  through the new `[daemon.incidents] ignored_kinds` key: they are counted in
  `perf_sentinel_incidents_ignored_total{kind}` and neither frozen, archived
  nor pushed to PerfSentinelHub. Add `ignored_kinds = []` to the
  `[daemon.incidents]` table in `config:` to record every kind as before. See
  the application `CHANGELOG.md`.

No `values.yaml` key is added or removed, and no template changes.

## [0.41.0]

### Changed

- **`appVersion` moves to `0.41.0`.** The daemon image hardens its HTTP
  listener: a cap of 512 connections, a 15 s idle and header deadline, a
  2 min connection lifetime and a pool of 8 large reads. It adds a
  `[daemon] allowed_hosts` list checked on loopback binds, bounds OTLP
  exports before decoding, and refuses to start when its JSON socket path is
  squatted. The chart binds `0.0.0.0` without `allowed_hosts`, so the Host
  check stays off under the chart. See the application `CHANGELOG.md`.

No `values.yaml` key is added or removed, and no template changes.

## [0.40.0]

### Changed

- **`appVersion` moves to `0.40.0`.** The image's share-card commands take an
  `equivalence_country` (`fr`, `gb` or `us`) in `card.json`, with UK rows from
  the DESNZ conversion factors and a US row from the US EPA calculator. A
  PerfSentinelHub that sends no country keeps the French table. See the
  application `CHANGELOG.md`.

No `values.yaml` key is added or removed, and no template changes.

## [0.39.0]

### Added

- **`appVersion` moves to `0.39.0`.** The image carries the share-card
  commands (`card keygen`, `card render`, `verify-card`) that PerfSentinelHub
  0.10.0 runs to sign cards, and the daemon counts, per day, the runs of the
  signatures the Hub asks it to watch that stayed at or under their threshold.
  An older Hub sends no watch list and ignores the new keys. See the
  application `CHANGELOG.md`.

No `values.yaml` key is added or removed, and no template changes.

## [0.38.0]

### Added

- **`appVersion` moves to `0.38.0`.** Each day of the daemon's detection ledger,
  served on `GET /api/detections` and pushed to PerfSentinelHub, carries the
  day's avoidable CO2 and I/O totals when green scoring is on. PerfSentinelHub
  0.9.0 reads them to show a finding's CO2 as an order of magnitude in its
  review recap. Upgrade the Hub before or with this daemon: an older Hub drops
  the new fields. See the application `CHANGELOG.md`.

No `values.yaml` key is added or removed, and no template changes.

## [0.37.1]

### Fixed

- **`appVersion` moves to `0.37.1`.** On a graceful shutdown, the daemon
  pushes its detection ledger to PerfSentinelHub only after the findings,
  incidents and correlation episodes still pending, so a long ledger no longer
  spends their 10 s drain budget. See the application `CHANGELOG.md`.

No `values.yaml` key is added or removed, and no template changes.

## [0.37.0]

### Changed

- **`appVersion` moves to `0.37.0`.** The daemon counts its detections per
  UTC day and per finding signature in a bounded in-memory ledger, serves it
  on `GET /api/detections` and pushes it to PerfSentinelHub with the findings
  export. The new optional `[daemon.detections]` section has defaults that need
  no change, and a restart starts a new ledger, so the chart's persistence is
  not involved. See the application `CHANGELOG.md`.

No `values.yaml` key is added or removed, and no template changes.

## [0.36.0]

### Changed

- **`appVersion` moves to `0.36.0`.** The SARIF output of `perf-sentinel analyze`
  reads again in Jenkins Warnings NG: a result carries a `location` only when it
  has a source file, and the service and endpoint move to `properties.service`
  and `properties.endpoint`, a breaking change for SARIF consumers. The daemon
  does not emit SARIF, so there are no daemon behavior changes. See the
  application `CHANGELOG.md`.

No `values.yaml` key is added or removed, and no template changes.

## [0.35.0]

### Changed

- **`appVersion` moves to `0.35.0`.** The SARIF output of `perf-sentinel analyze`
  is now valid against the SARIF 2.1.0 schema, a breaking change for SARIF
  consumers, and the GitLab and Jenkins CI templates are updated. The daemon
  does not emit SARIF, so there are no daemon behavior changes. See the
  application `CHANGELOG.md`.

No `values.yaml` key is added or removed, and no template changes.

## [0.34.1]

### Changed

- **`appVersion` moves to `0.34.1`.** Dependency updates only, no
  daemon behavior changes. See the application `CHANGELOG.md`.

No `values.yaml` key is added or removed, and no template changes.

## [0.34.0]

### Changed

- **`appVersion` moves to `0.34.0`.** The daemon config takes
  `[daemon] findings_stdout`, default `true`. Setting it to `false`
  stops the NDJSON copy of every finding on stdout, for a daemon whose
  findings already reach PerfSentinelHub, and the daemon warns at
  startup when no Hub export, archive or query API ring keeps them. A
  config without the key behaves as before. See the application
  `CHANGELOG.md`.

No `values.yaml` key is added or removed, and no template changes.

## [0.33.0]

### Changed

- **`appVersion` moves to `0.33.0`.** `[green.database_static]` and
  `[green.broker_static]` take `[[...hosts]]` groups of hosts of
  different sizes, each billed from its own CPU query or ceiling. A
  config without groups loads and bills as before. See the application
  `CHANGELOG.md`.

No `values.yaml` key is added or removed, and no template changes.

## [0.32.0]

### Changed

- **`appVersion` moves to `0.32.0`.** The daemon counts database and
  broker host energy inside the totals, from `[green.database_static]`,
  `[green.broker_static]` or Alumet, splits a node shared by several
  services by their operations, and adds grid operator carbon intensity
  feeds. A config that declares `[green.broker_static]` without
  `placement`, or a database or broker source without an effective
  region, now fails to load. See the application `CHANGELOG.md`.

### Added

- **`PerfSentinelHostCpuProbeStale`**, one rule per host subsystem
  (`database`, `broker`), emitted with `prometheusRule.energyScrapers`
  like the energy scraper rules. It fires when
  `perf_sentinel_<subsystem>_cpu_last_scrape_age_seconds` exceeds
  `scraperStaleSeconds`: a dedicated declaration then bills its
  SPECpower ceiling, a shared one bills no host energy.

No `values.yaml` key is added or removed.

## [0.31.4]

### Changed

- **`appVersion` moves to `0.31.4`.** The release adds a test and moves
  a yanked dependency, no daemon behavior changes.

No `values.yaml` key is added or removed, and no template changes.

## [0.31.3]

### Fixed

- **`appVersion` moves to `0.31.3`.** The daemon masks three literal forms
  its SQL templates used to keep: a backslash-escaped quote, which leaked
  the rest of its string into the template, a hexadecimal number and a
  number with an exponent. Findings on such queries change signature, so
  their acknowledgments stop matching. The image is built with Rust 1.99.1.

No `values.yaml` key is added or removed, and no template changes.

## [0.31.2]

### Added

- **`appVersion` moves to `0.31.2`.** With `[daemon.hub_export]` on, the
  daemon's `tuning` advisor names the findings, incidents and correlation
  episodes the export dropped, which the Hub's long history then lacks,
  and `/api/config` reports `hub_export_enabled` for `query monitor`.
- The `PrometheusRule` gains `PerfSentinelHubExportDropping`, on the
  three `perf_sentinel_hub_export*_dropped_total` counters. It fires on a
  single drop and stays silent while the export is off.

### Fixed

- `PerfSentinelArchiveDropping` never fired on a single dropped window:
  its 15-minute rate fell back to zero before its 15-minute `for`
  elapsed. The rate now spans 30 minutes.

No `values.yaml` key is added or removed.

## [0.31.1]

### Added

- **`appVersion` moves to `0.31.1`.** The HTML report the daemon serves at
  `/api/export/report` names the window's carbon model on its Total CO2
  cards (`model io_proxy_v3`, `model scaphandre_rapl+cal`), the tag the JSON
  report and the terminal's `Est. CO2` line already carry.

No `values.yaml` key is added or removed, and no template changes.

## [0.31.0]

### Added

- **`appVersion` moves to `0.31.0`.** `[daemon.hub_export] request_timeout_secs`,
  from 1 to 60 seconds and 10 by default as before, bounds one push of
  findings, incidents or correlations to PerfSentinelHub. A Hub slowed down
  while catching up no longer makes every push time out, back off up to five
  minutes and drop findings from a full pending table.

### Changed

- The `values.yaml` comment on `[daemon.hub_export]` shows
  `request_timeout_secs`. No `values.yaml` key is added or removed, and no
  template changes.

## [0.30.0]

### Added

- **`appVersion` moves to `0.30.0`.** With `[daemon.hub_export]` and
  `[daemon.correlation]` both enabled, the image pushes its cross-trace
  correlations to PerfSentinelHub's `/api/import/correlations` as episodes,
  each period during which a pair kept co-occurring, so a correlation
  outlives the rolling window. Upgrade the Hub to 0.6.0 first: an older Hub
  with sign-in on answers 401, which the daemon retries and logs. Two
  label-free metrics are new, `perf_sentinel_hub_export_correlations_pending`
  and `perf_sentinel_hub_export_correlations_dropped_total`.

### Changed

- The `values.yaml` comment on `[daemon.hub_export]` says correlation
  episodes travel through the same block. No `values.yaml` key is added or
  removed, and no template changes.

### Fixed

- An `excessive_fanout` whose parent span is outside the trace keeps one
  signature from trace to trace instead of one per trace, which filled a
  Hub's volume and broke its acknowledgments. These findings change
  signature once.

## [0.29.0]

### Added

- **`appVersion` moves to `0.29.0`.** With `[daemon.hub_export]` and
  `[daemon.incidents]` both enabled, the image pushes its incidents to
  PerfSentinelHub's `/api/import/incidents` beside its findings, so an
  incident the ring evicts between two Hub polls still reaches the Hub.
  Upgrade the Hub to 0.5.0 first: an older Hub with sign-in on answers 401,
  which the daemon retries and logs. Two label-free metrics are new,
  `perf_sentinel_hub_export_incidents_pending` and
  `perf_sentinel_hub_export_incidents_dropped_total`.

### Changed

- The `values.yaml` comment on `[daemon.hub_export]` says incidents travel
  through the same block. No `values.yaml` key is added or removed, and no
  template changes.

## [0.28.0]

### Added

- With `[daemon.archive]` configured, the image also writes one
  hash-chained line per UTC day beside the window archive, a few tens of
  KiB per day, kept `rollup_retention_days` (400 by default). `disclose`
  reads them, so a quarterly disclosure fits on the default claim. They
  land on the persistent volume with the archive. `/api/status` and
  `/metrics` gain the rollup horizon.

### Fixed

- **`appVersion` moves to `0.28.0`.** The image's `disclose
  --emit-attestation` now names the report's canonical content hash as the
  in-toto subject, and `verify-hash` checks that the attestation names the
  figures it is verifying. A Sigstore signature therefore no longer vouches
  for figures edited after signing.
- The image's `disclose` refuses an official period the archive no longer
  reaches back to, which the archive defaults allow on a busy daemon within
  a day.

### Changed

- The `persistence.size` comment says the default window archive holds
  less than a day of a busy daemon, and that quarterly disclosures read
  the daily rollups on the same volume. Comment only, the rendered
  manifests do not change.

### Security

- The daemon image picks up `rustls` 0.23.46 against RUSTSEC-2026-0346 to
  RUSTSEC-2026-0349. Of the four, only the unauthenticated ServerHello that
  could steer later connections to classical key exchange applies, to the
  shared outbound HTTP client. Nothing in the chart changes, the fixed
  library ships with the new `appVersion`.

No `values.yaml` key is added or removed, and no template changes.

## [0.27.0]

### Added

- **`appVersion` moves to `0.27.0`.** `[daemon] require_read_key = true`
  puts every `GET` and `HEAD` of the query API behind `[daemon]
  read_api_key` (`PERF_SENTINEL_READ_API_KEY`) or the write key the route
  already accepts. It is off by default, so a release that does not set it
  behaves as before. With it on, every reader must send the key: the Hub
  source (`AuthHeaderName=X-API-Key`, `AuthHeaderValue=<read_api_key>`,
  without which the source shows unreachable), Grafana datasources,
  `perf-sentinel query`, the live HTML report and the JetBrains plugin,
  whose earlier releases send no key. `/metrics`, `/health` and OTLP
  ingest stay outside the gate, so probes and scraping keep working. The
  switch without a read key, or with `[daemon.cors] allowed_origins =
  ["*"]`, fails the config load and the pod does not start.

### Changed

- The `values.yaml` comments on the ingress and on the readers of
  `config.toml` describe `require_read_key`. The second sits inside the
  default `config.toml`, so the rendered ConfigMap, and with it the
  `checksum/config` annotation, changes.

No `values.yaml` key is added or removed, and no template changes.

## [0.26.3]

### Changed

- **The chart and its default image move to the Institut du Numérique
  Responsable namespace.** `image.repository` defaults to
  `ghcr.io/institut-du-numerique-responsable/perf-sentinel`, and the chart
  is published at
  `oci://ghcr.io/institut-du-numerique-responsable/charts/perf-sentinel`.
  Every image and chart version published under `ghcr.io/robintra` was
  copied there with its signature, so a pinned tag or digest resolves at
  both addresses, but only the new one receives new releases. A values
  file that sets `image.repository` keeps pulling from where it points.
- `home`, `sources`, `icon` and the Artifact Hub links point at the
  repository's new home.
- Chart-only release, `appVersion` intentionally unchanged (still
  `0.26.2`).

No `values.yaml` key is added or removed, and no template changes.

## [0.26.2]

### Fixed

- **`appVersion` moves to `0.26.2`.** The daemon's outputs no longer change
  from one restart to the next on the same traffic. The order of
  `/api/findings`, `/api/correlations`, `/api/acks` and the exported
  report, the trace a tied cross-trace slow finding names and with it its
  signature, the pair of calls a chatty suggestion names, and the source
  endpoints kept past `max_events_per_trace` all followed hash maps that
  change at every restart. Avoidable I/O rises on traces that span several
  groupings or repeat one query with several parameter sets, so
  `perf_sentinel_avoidable_io_ops`,
  `perf_sentinel_service_avoidable_io_ops_total` and the periodic
  disclosures are not comparable across the upgrade for such traffic.

### Changed

- A `config` or `fragments` entry whose `[green.service_regions]`, or a
  `[green.electricity_maps] region_map` that a token enables, holds two
  keys that differ only in case and map to different values is rejected
  at load, naming both keys. Keep one of the two before upgrading, or the
  pod fails to start.

No `values.yaml` key is added or removed, and no template changes.

## [0.26.1]

### Changed

- **`appVersion` moves to `0.26.1`.** The daemon's API, its metrics and the
  findings it exports do not change. The image is built with Rust 1.99.0
  and the newest compatible releases of its dependencies, among them hyper
  1.12.0, tokio 1.53.2 and toml 1.1.8.

### Added

- The two example dashboards under `examples/` gain French variants under
  `examples/FR/`, with French titles, descriptions, legends and column
  headers and the same queries, panels, uid and version, so importing one
  replaces its English counterpart. They do not ship in the chart.

No `values.yaml` key is added or removed, and no template changes.

## [0.26.0]

### Fixed

- **`appVersion` moves to `0.26.0`.** Kepler-derived energy and carbon
  drop. The daemon summed every zone Kepler exports for a container or a
  process, and the zones overlap, so it now reads one, set by the new
  `[green.kepler] zone` key, `package` by default, which also leaves DRAM
  out unless `zone` names it. For every service Kepler feeds,
  `perf_sentinel_energy_kwh`, `perf_sentinel_carbon_gco2`, `/api/energy`,
  `query monitor` and the periodic disclosures are not comparable across
  the upgrade. The `Kepler scraper started` log line names the zone. Where
  Kepler reads hwmon, zones are named after the sensors, so `zone` has to
  name one of them, otherwise the zero-sample warning fires and those
  services fall back to the next configured backend or the I/O proxy.
  `PerfSentinelEnergyScraperStale` stays silent then, since each scrape
  still answers. The `perf-sentinel` CLI in the image names the energy
  source in `query monitor` and `query inspect` where it printed the
  window's model tag. Findings, signatures, the daemon's API routes and its
  metric names do not change.
- With `schema = "legacy_power"`, `[green.redfish]` reads the
  `PowerControl` entry whose `PhysicalContext` is `Chassis` and keeps entry
  0 only when no entry says so. A BMC that listed a CPU or memory subsystem
  first reported that subsystem's watts as the chassis power.

### Added

- `[green.redfish]` takes `schema = "sensor"` for a chassis power `Sensor`
  resource, on firmware that serves neither `/Power` nor a `PowerWatts`
  reading. `examples/helm/values-green-redfish.yaml` shows it commented
  out. A 0.25.5 daemon rejects `schema = "sensor"` and `[green.kepler]
  zone` at load, so drop them from `config.toml` or `fragments` before
  rolling back.
- At start the daemon warns once when `[green.alumet] metric_name` names a
  GPU, Grace, Jetson or TDP-estimate series, or a unit other than joules.
  The scraper still reads it.

### Changed

- `examples/helm/values-green-kepler.yaml` points at upstream's Service,
  `kepler.kepler.svc.cluster.local:28282`, where it read `kube-system` on
  port 9102, and sets `zone = "package"`. A ClusterIP Service reaches one
  arbitrary node per scrape. Neither the example nor the overview dashboard
  under `examples/`, whose two energy panel descriptions now point at the
  energy source line of `query monitor` and the HTML report, ships in the
  chart.

No `values.yaml` key is added or removed, and no template changes.

## [0.25.5]

### Fixed

- **`appVersion` moves to `0.25.5`.** The daemon's API and its metrics do
  not change. On MySQL and MariaDB the daemon now masks a double-quoted
  value like a single-quoted one, so a finding whose SQL held one gets a new
  template and signature, its acknowledgment stops matching, PerfSentinelHub
  files it as a new finding, and findings on such queries can appear or
  disappear. The non-loopback listen warning every pod logs changes wording.
  The `perf-sentinel` CLI in the image falls back to the v3 search when
  `jaeger-query --service` meets Jaeger 2.21 or later.

### Added

- The daemon reads `HTTPS_PROXY`, `ALL_PROXY` and `NO_PROXY` for its
  `https://` calls (PerfSentinelHub export, Electricity Maps, Redfish, the
  energy scrapers and the cloud energy Prometheus source) and trusts the PEM
  certificates of `SSL_CERT_FILE` next to its bundled roots. Set them
  through the existing `extraEnv`, `extraVolumes` and `extraVolumeMounts`,
  as `docs/CONFIGURATION.md` shows. A pod that already carries
  `HTTPS_PROXY`, from `extraEnv`, `extraEnvFrom` or an injecting webhook,
  now sends those calls through the proxy, so an in-cluster `https://`
  endpoint belongs in `NO_PROXY`. `http://` calls stay direct.
- `networkPolicy.ingress.otlpGrpc` and `networkPolicy.ingress.http` take
  the same `fromNamespaceSelectors` and `fromPodSelectors` lists and open
  port 4317 or port 4318 alone. Port 4318 also serves `/metrics`, `/health`
  and the query API, so a collector that only sends OTLP gRPC no longer has
  to be allowed on it. The lists directly under `networkPolicy.ingress`
  still open both ports, and a release that only sets them renders the same
  policy as before. The policy stays off by default.

The ingress comment in `values.yaml` and a comment in
`configmap-fragments.yaml` change wording, and neither renders into a
manifest.

## [0.25.4]

### Fixed

- **`appVersion` moves to `0.25.4`.** The daemon's API, its metrics and the
  findings it exports do not change. The `perf-sentinel` CLI in the image
  prints a finding's code location without repeating the namespace of a
  qualified `code.function.name`, and joins a PHP, Rust, C++ or Ruby
  namespace to its function with `::`.

### Added

- The example findings dashboard under `examples/` moves to `version` 13.
  Its `Findings`, `Incident findings` and `Findings history` tables name
  each finding's call site in a `Code` column. `__inputs` is unchanged. It
  does not ship in the chart, re-import it where it is provisioned.

No `values.yaml` key is added or removed, and no template changes.

## [0.25.3]

### Fixed

- **`appVersion` moves to `0.25.3`.** The daemon no longer warns at every
  start that it could not tighten the ack store directory to 0700. The chart
  puts the ack store at the root of its volume, which belongs to root under
  the pod's `fsGroup`, so that chmod always failed with a permission error
  the daemon cannot act on. That case now logs at `debug`, and the ack file
  keeps its 0600 mode.
- Findings from a Spring Boot service traced through Micrometer Observation
  now get the Java suggested fix, and a SELECT that Hibernate generated gets
  the JPA one even when no span names Hibernate. Finding signatures do not
  change, so acknowledgments keep matching.
- The daemon logs each configuration advisory once at start. The chart's
  default `config.toml` listens on `0.0.0.0`, so every pod printed the
  non-loopback listen advisory twice.

### Changed

- The comments of `values.yaml`, the templates and the chart README are
  reworded. The comments of the default `config.toml` are rendered into the
  ConfigMap, so its `checksum/config` annotation changes. The image tag
  changes in the same upgrade, so the rollout happens either way.

No `values.yaml` key is added or removed, and no template logic changes.

## [0.25.2]

### Added

- **`appVersion` moves to `0.25.2`.** Outbound HTTP spans from a Spring Boot
  service traced through Micrometer Observation keep their method and status.
  The `spring-boot-starter-opentelemetry` starter and the Micrometer Zipkin
  bridge tag RestClient, RestTemplate and WebClient calls with `method` and
  `status`, which the daemon now reads after both OpenTelemetry conventions,
  so such a call no longer reads as a `GET` without a status. A finding on a
  call that is not a `GET` gets a new signature, and an acknowledgment of the
  old one stops matching it.

No `values.yaml` key is added or removed, and no template changes.

## [0.25.1]

### Fixed

- **`appVersion` moves to `0.25.1`.** A driver ping no longer counts as a
  `missing_db_statement` gap. `PgConnection.isValid()` runs `execute("")`,
  which a connection pool calls before lending an idle connection, and the
  OpenTelemetry JDBC instrumentation traces it with `db.statement=""`. Such a
  span is now filtered as `not_io`, so a Java service behind a pool no longer
  shows its pings as spans missing their statement, and they no longer lower
  its usable span ratio.
- The example incident alerting rules under `examples/` drop the pods a Job
  owns from the OOM, restart and memory-saturation rules, through
  `kube_pod_owner{owner_kind="Job"}`. A trivy-operator scan Job names its
  container after the container it scans, so a scan pod that restarted could
  post an incident with no finding. They do not ship in the chart, re-apply
  them where they are deployed.

No `values.yaml` key is added or removed, no template changes, and the shipped
alerts are unchanged.

## [0.25.0]

### Added

- **`appVersion` moves to `0.25.0`.** `GET /api/incidents` takes
  `findings=false`, which returns each incident without its frozen findings
  and with `finding_count` in their place, by `id` as well as by page. The
  default response is unchanged, so `perf-sentinel query incidents` and the
  monitor's Incidents tab see no difference.

### Fixed

- An incident carrying a namespace froze the findings of its service in
  every namespace, so a rollout across tenants recorded one incident per
  namespace, each holding every tenant's findings. The freeze now leaves out
  a finding whose `k8s.namespace.name` grouping attribute names another
  namespace, and keeps one that carries no such attribute. It needs
  `k8s.namespace.name` among `[detection] grouping_attributes`, which the
  default list puts first, and the daemon warns at startup when
  `[daemon.incidents]` is enabled without it. Incidents already recorded
  keep what they froze.
- The example findings dashboard under `examples/` moves to `version` 12.
  Its `Incidents` table asks with `findings=false` and reads
  `finding_count`, instead of pulling every frozen finding of 50 incidents
  on each refresh, which Grafana's Infinity backend parser inflated past a
  1 GiB memory limit until Grafana was OOM-killed. It counts the findings
  when a daemon that ignores the parameter still sends them. `__inputs` is
  unchanged. It does not ship in the chart, re-import it where it is
  provisioned.

## [0.24.0]

### Added

- **`appVersion` moves to `0.24.0`.** The incident ring is read back from
  `[daemon.incidents] archive_path` at startup, so `/api/incidents` and the
  Grafana incident panels no longer come back empty after every restart or
  upgrade. The archive was written and never read. The replay is bounded to
  the file's last 256 MiB so an unrotated file cannot hold the daemon past
  its liveness probe, it happens before the API serves, and nothing is
  appended back.
- `GET /api/incidents` takes an `id` and answers with that one incident, or
  `[]` when the ring no longer holds it, so a client that holds an id stops
  paging through incidents that each carry up to 1000 frozen findings.
- `GET /api/acks` takes an `include_toml` that adds the active CI TOML
  baseline entries to the listing, every row naming its `source`, `daemon`
  or `toml`. The default response is unchanged, the same key gates both, and
  the 1000-row cap holds over the two sources together.

### Fixed

- Findings that carried no framework signal now get a `suggested_fix`. An
  OpenTelemetry Java agent scope (`io.opentelemetry.<library>`) identifies
  Java, cross-trace and cross-batch slow findings go through the suggestions
  step, `serialized_calls`, `excessive_fanout`, `chatty_service` and
  `pool_saturation` carry the scopes and `code_location` of one
  representative call, and a framework with no fix for a finding type falls
  back to its language generic. Finding signatures do not depend on either
  field, so existing acknowledgments still match.
- Two changes to one incident could reach the `[daemon.incidents]
  archive_path` file in the opposite order to the one the ring applied them,
  and the last record of an id is the one that counts, so an incident came
  back open or without its settled findings. The record is handed to the
  archive writer before the ring unlocks now.

### Changed

- **`workload.statefulset.persistence.size` defaults to `2Gi`, where it was
  `1Gi`.** At its defaults the per-window archive keeps one active file plus
  `max_files` (12) rotated ones of `max_size_mb` (100) each, about 1.3 GB,
  which a `1Gi` claim could never hold, and the ack store shares the same
  volume. A full volume does not stop the daemon, the archive writer drops
  the windows it cannot write and counts them on
  `perf_sentinel_archive_windows_dropped_total{reason="write_error"}`, so the
  loss was silent unless somebody watched that counter. A StatefulSet's
  `volumeClaimTemplate` is immutable, so an existing release keeps the claim
  it was installed with: resize the PVC itself where the StorageClass allows
  it, or reinstall. The new default leaves nothing for a
  `[daemon.incidents] archive_path` pointed at the same volume, which is
  append-only and never rotates, so raise the claim further for it or keep
  that file off the PVC. Go back below it with
  `persistence.manageDaemonPaths: false` and a smaller `[daemon.archive]`
  in `config.toml` when storage, not the archive, is what you are short of.
- The example findings dashboard under `examples/` moves to `version` 11: a
  `History (Hub)` row reading PerfSentinelHub 0.3.0 and later through a
  second, optional Infinity datasource, an `Ack` column opening the Hub's
  ack page for a signature, an `Incident skip rows` variable reaching past
  the 50 most recent incidents, and `info` severity drawn in a colour a dark
  theme can read. `__inputs` is unchanged, so it still imports without a
  Hub. It does not ship in the chart, re-import it where it is provisioned.
- The example incident alerting rules under `examples/` drop the workloads
  the daemon has not ingested over the last day, through a new
  `perf_sentinel:untraced_services:1d` recording rule. Their container
  selector also matched workloads the daemon does not trace, and each of
  those raised an incident with no finding. Under the VictoriaMetrics
  operator the recording rule needs the VMAlert's `remoteWrite`. Neither
  file ships in the chart.

No `values.yaml` key is added or removed, only the one default above moves,
no template changes, and the shipped alerts are unchanged.

## [0.23.0]

### Added

- **`appVersion` moves to `0.23.0`.** The daemon counts slow occurrences
  across analysis batches. A template slow in `slow_query_min_occurrences`
  separate episodes within `[detection] slow_query_window_minutes` (default
  15, `0` disables, range 0 to 60) yields a slow finding with the same shape
  and signature as a batch one, so a template slow in a few separate
  episodes, none of them enough on its own, now reports where it used to
  stay in the duration histogram only. At most 1024
  templates are tracked, and the new counter
  `perf_sentinel_slow_window_keys_refused_total` counts the slow spans
  refused past that cap.
- `GET /api/correlations` gains `source_sample_trace_id`, the trace of the
  source-side finding of a pair, next to `sample_trace_id`.

### Fixed

- Cross-trace correlation pairs findings on their own timestamps instead of
  the analysis tick that produced them. `median_lag_ms` is no longer always
  0, the earlier finding is the source, and `confidence` is no longer
  inflated by a source that had left the window, so fewer pairs clear
  `min_confidence` than on 0.22.2. Pairing memory no longer grows with
  `window_minutes`, which is now validated between 1 and 10080 at config
  load when correlation is enabled: a `[daemon.correlation]` block outside
  that range stops the daemon at startup instead of running.

### Changed

- Terminal output shows times in the local time zone, and a `TZ` naming a
  zone the `FROM scratch` image lacks resolves against a time zone database
  embedded in the binary instead of falling back to UTC.
- The two example Grafana dashboards under `examples/` move to `version` 10
  for the overview and 9 for the findings one: times in the viewer's browser
  time zone, a `Finding type` variable on the findings table, and `Source
  trace` and `Target trace` columns on the `Correlations` table. Neither
  ships in the chart, re-import them where they are provisioned.

No `values.yaml` key is added or removed, no template changes, and the shipped
alerts are unchanged.

## [0.22.2]

### Fixed

- **`appVersion` moves to `0.22.2`.** A trace rooted in a message consumer
  no longer reports `unknown` as its endpoint when no application code frame
  sits above the I/O, the usual shape of a Spring AMQP or Kafka listener under
  the OpenTelemetry Java agent. The endpoint falls back to the destination of
  the nearest consumer span, `<messaging.system> <destination>`, on OTLP,
  Jaeger and Zipkin, and the daemon retains consumer destinations across
  exports, since a consumer span closes after the children it wraps and
  usually arrives in a later export. Every finding of every listener in a
  service had shared one endpoint, so acking one hid the others.

### Changed

- The two example Grafana dashboards under `examples/` move to `version` 9
  for the overview and 6 for the findings one: a `Correlations` table on
  `GET /api/correlations`, finding types shown by their labels everywhere,
  a `Suggestion` column carrying the technology-specific fix with a `Fix for`
  column naming it, shorter panel descriptions, and a `Compatibility` badge
  on each that says when the daemon feeding it is older than its panels
  need. Neither ships in the chart, re-import them where they are provisioned.

No `values.yaml` key is added or removed, no template changes, and the shipped
alerts are unchanged.

### Security

- The daemon image picks up `rustls` 0.23.45 against RUSTSEC-2026-0285, where a
  TLS 1.3 handshake message that followed a key change inside the same record was
  accepted at the wrong encryption level. It reaches the image through the daemon's
  own TLS listeners and through the shared outbound HTTP client. Nothing in the chart
  changes, the fixed library ships with the new `appVersion`.

## [0.22.1]

### Changed

- **`appVersion` moves to `0.22.1`.** The daemon no longer runs blocking file
  operations on its runtime workers. The two archive writers, for analysis
  windows and for incidents, move to a blocking thread and keep the synchronous
  buffered I/O they deliberately use, so a slow or stalled disk parks a thread
  dedicated to writing instead of a worker that polls every other task. The
  seven remaining calls are one-shot setup and teardown and use the async file
  API. Nothing observable changes: the archive chain hashing, the rotation and
  the recovery after a partial write are byte-identical.

No `values.yaml` key is added or removed, no template changes, and the shipped
alerts are unchanged.

## [0.22.0]

### Changed

- **`appVersion` moves to `0.22.0`.** Every key-gated route of the daemon now
  accepts `Authorization: Bearer <key>` beside `X-API-Key`, either one, the
  same key and the same constant-time comparison. It matters to operators
  because neither Kubernetes operator that generates an Alertmanager receiver
  can send an arbitrary header, so `X-API-Key` was out of reach from a
  generated receiver: `AlertmanagerConfig` has no field for one, and
  `VMAlertmanagerConfig` declares its `http_config` as an open object where the
  operator renders only the fields it knows. Both carry a bearer token.
  Ready-made alert rules and receivers for both operators now ship under
  `examples/`, with the fleet-wide `service` derivation the three labels
  `POST /api/incidents` reads require.

No `values.yaml` key is added or removed, no template changes, and the shipped
alerts are unchanged.

## [0.21.0]

### Added

- **`appVersion` moves to `0.21.0`.** `GET /api/findings` accepts two new
  parameters. `grouping` is an exact match on the finding's effective
  grouping, the value its `grouping` Prometheus label has carried since
  0.19.0, so one Grafana variable now drives both shipped dashboards; and
  `offset` skips folded rows, so a fleet whose distinct signatures outgrow
  the 1000-row cap is readable past its newest thousand instead of only that
  page. An empty filter value now means no filter on all four string filters,
  which is what lets a Grafana `All` option reach an exact-match API: it
  previously matched the empty string and returned nothing, so a collector
  sending `?severity=` gets the whole listing where it used to get none.
- The shipped findings dashboard gains `Grouping`, `Service` and `Skip rows`
  variables and a `Grouping` column, and binds a Prometheus datasource in
  `__inputs` for the two `label_values` queries behind them. The overview
  dashboard names the five finding types that feed its `I/O waste ratio` and
  `Avoidable I/O ops rate` panels, so a reader watching the ratio climb while
  only `slow_sql` fires can tell the two are unrelated. Dashboard `version` 7
  for the overview and 4 for the findings one.

### Fixed

- A `serialized_calls` suggestion names the block instead of carrying it: at
  most three distinct templates, each cut at 120 characters, ending in
  `-> ...` when more follows, with the count, total and parallel estimate
  unchanged. On one measured run of 121 sequential Hibernate selects the
  sentence weighed 480 KB, and three such rows were 72 % of a 5 MB
  `/api/findings` page.
- A page of `GET /api/findings` no longer clones every folded row before
  cutting it, so a one-row read of a ring holding 100 000 instances stops
  paying for 4300 clones under the read lock the write path waits behind.

Nothing in the chart's own surface moves: no `values.yaml` key is added or
removed, no template changes, and the shipped alerts are untouched.

## [0.20.2]

### Fixed

- **`appVersion` moves to `0.20.2`.** A value too long for its card in the
  daemon's HTML report is no longer cut at an ellipsis a reader can neither
  finish nor select. The endpoint, the service and each grouping attribute of a
  finding wrap in their cards instead, and the two rows that keep their single
  line, a `diff` row's endpoint and the overview banner's gate rule, gained the
  tooltip that carries the whole value. This is report rendering alone: no
  daemon behaviour, route, metric or alert changes, and no `values.yaml` key is
  added or removed.

## [0.20.1]

### Fixed

- **`appVersion` moves to `0.20.1`.** The daemon it ships no longer refuses to
  start when the incident archive on a persistent volume comes back with a
  group bit. Mounting a volume under an `fsGroup` adds `g+rw` to the files
  already on it, and this chart's default `podSecurityContext` carries
  `fsGroup: 65534`, so a daemon that had captured incidents met a mode it
  rejected on its next start and stayed in `CrashLoopBackOff` with nothing but
  a manual `chmod` to get it out. It now chmods an archive it owns back to
  `0600` and still refuses one owned by another user. The per-window analysis
  archive and what it rotates into are also created `0600` rather than at the
  container umask, which left them world-readable at `0644`. No `values.yaml`
  key is added or removed, no template changes, no shipped alert changes.

## [0.20.0]

### Changed

- **`appVersion` moves to `0.20.0`.** The daemon it ships accepts Alertmanager
  webhooks on `POST /api/incidents` behind the opt-in `[daemon.incidents]`
  section, freezes the findings of the window before a restart or a memory
  event, and lists them on `GET /api/incidents`, each carrying the alert's
  `namespace` label when it had one and filterable on it, with an NDJSON
  archive under `archive_path` that belongs on the PVC. A new
  `[daemon] read_api_key` opens `GET /api/acks` and `GET /api/incidents`
  without the power to write, the key
  to give Grafana and the Hub, and the daemon refuses it equal to a write key.
  The environment overrides now apply without a mounted config, where a
  container started with its keys in the environment alone used to run with
  its write routes open. The `config.toml` in `values.yaml` gains commented
  guidance for both, and the ingress comment that said the shared key gates
  ack writes alone and leaves every read open is corrected: `GET /api/acks`
  has been gated since 0.9.15. No `values.yaml` key is added or removed, no
  template changes, and the shipped `PrometheusRule` is unchanged.

### Added

- Four metrics: `perf_sentinel_incidents_total{kind}`,
  `perf_sentinel_incidents_rejected_total{reason}`, the only signal that an
  Alertmanager receiver carries the wrong header or a rule the wrong label,
  `perf_sentinel_incidents_archive_failed_total`, and
  `perf_sentinel_service_last_span_timestamp_seconds{service}`, the Unix stamp
  of the last span admitted per service, so `time() - gauge` is an age that
  survives a daemon restart where every counter resets. The overview dashboard
  grows to 30 panels (memory pressure, cardinality caps, energy scrape outcome,
  Hub export, daemon RSS, findings rate by type, service silence) and the
  findings dashboard on the query API gains two incident tables, with a
  `Namespace` column, behind a datasource that carries
  `PERF_SENTINEL_READ_API_KEY`. Three keys come from
  Secrets through `extraEnvFrom`, `PERF_SENTINEL_ACK_API_KEY`,
  `PERF_SENTINEL_INCIDENTS_API_KEY` and `PERF_SENTINEL_READ_API_KEY`, and an
  enabled `[daemon.incidents]` without its key stops the daemon at startup, so
  the Secret exists before the section does. No alert ships on any of them.

## [0.19.0]

### Changed

- **`appVersion` moves to `0.19.0`, and the daemon it ships adds a second label
  to five metrics. Breaking for any alert or recording rule that matches
  `perf_sentinel_findings_total`, `perf_sentinel_slow_duration_seconds`,
  `perf_sentinel_service_io_ops_total`,
  `perf_sentinel_service_avoidable_io_ops_total` or
  `perf_sentinel_service_analyzed_io_ops_total` without aggregating.** All five
  now carry a `grouping` label next to `service`, holding the first attribute
  present from `[detection] grouping_attributes` (`k8s.namespace.name`, then
  `service.namespace`, by default), so on Kubernetes it is the namespace the
  analysed workloads run in, not the one this release installs into. A query
  that returned one series per service returns one per (service, grouping)
  pair. Wrap it in `sum by (service)` to keep the 0.18.0 shape, `sum()` for the
  pre-0.18 one, or set `per_grouping_labels = false` under `[daemon]` in
  `config.toml` to make the label empty on every series, which PromQL treats as
  absent. Cardinality is capped per daemon run on admitted (service, grouping)
  pairs, a second gate after the service caps, 512 on findings and the
  analysis-side I/O counters, 256 on the histogram and 4096 on the ingest
  counter. A pair past its cap keeps its service and folds only its grouping
  into `grouping="_other"`, so a `sum by (service)` still equals the 0.18.0
  series exactly. The label is deliberately not called `namespace`: Prometheus
  Operator attaches a target label by that name, and
  `serviceMonitor.honorLabels: true` from `0.17.1` would let the daemon's win,
  breaking every `namespace` filter on the shipped dashboard. The chart's own
  `PrometheusRule` matches none of the five metrics, so no shipped alert
  changes.

### Added

- The daemon config takes `[daemon] per_grouping_labels`, default `true`, the
  `grouping` twin of `per_service_labels`, reported on `/api/config`. Unlike
  `per_service_labels` it governs the three per-service I/O counters too. Three
  counters keep the caps observable,
  `perf_sentinel_analysis_grouping_overflow_total`,
  `perf_sentinel_slow_duration_grouping_overflow_total` and
  `perf_sentinel_service_io_ops_grouping_overflow_total`, all counting
  attributions folded into `grouping="_other"` rather than data lost. No alert
  ships on any of them, for the same reason as the service overflow counters in
  `0.18.0`, and no `values.yaml` key is added or removed. An install already
  running `per_service_labels = false` needs `per_grouping_labels = false` as
  well to keep the histogram's pre-warmed unlabeled series, which since
  `0.19.0` is minted at startup only when both knobs are off.

## [0.18.0]

### Changed

- **`appVersion` moves to `0.18.0`, and the daemon it ships labels two metrics
  by service. Breaking for any alert or recording rule that matches
  `perf_sentinel_findings_total` or `perf_sentinel_slow_duration_seconds`
  without aggregating.** Both now carry a `service` label, the second next to
  its existing `type`, so a query that returned one series returns one per
  service. Wrap it in `sum()` to keep the old shape, or set
  `per_service_labels = false` under `[daemon]` in `config.toml` to make the
  label empty on every series, which PromQL treats as absent. Cardinality is
  capped per daemon run, 128 services on findings and 64 on the histogram, and
  services past a cap fold into `service="_other"` rather than being dropped,
  so a `sum` over the label still equals the old unlabeled series. The chart's
  own `PrometheusRule` matches neither metric, so no shipped alert changes, and
  `serviceMonitor.honorLabels: true` from `0.17.1` is what keeps these labels
  through the operator's target relabeling.

### Added

- The daemon exposes `perf_sentinel_service_avoidable_io_ops_total{service}`
  and `perf_sentinel_service_analyzed_io_ops_total{service}`, the per-service
  numerator and denominator of the I/O waste ratio, alongside
  `perf_sentinel_analysis_service_overflow_total` and
  `perf_sentinel_slow_duration_service_overflow_total`, which count
  attributions folded into `_other` at the caps above. Both ignore
  `per_service_labels`, per-service being their only shape. No alert ships on
  any of them, for the same reason `PerfSentinelServiceCardinalityOverflow` was
  removed in `0.17.0`, and no `values.yaml` key is added or removed.
- The default `config.toml` in `values.yaml` names the two sanitizer knobs in a
  comment, `sanitizer_aware_classification` and the new
  `sanitizer_aware_min_cv`, both left commented out on their defaults. A
  jittery runtime such as PHP-FPM spreads repeats of one cached query past the
  0.5 variance bar, which reports them as N+1 with a join hint where the fix is
  to memoize, and the knob that settles it was reachable only from
  `docs/CONFIGURATION.md`.

## [0.17.1]

### Fixed

- The `ServiceMonitor` sets `honorLabels: true`, through the new
  `serviceMonitor.honorLabels` knob. Prometheus Operator attaches a target
  label named `service`, taken from the Service name, and with honor labels off
  Prometheus renames a colliding exposed label, so
  `perf_sentinel_service_io_ops_total{service="checkout"}` was stored as
  `{service="<release fullname>", exported_service="checkout"}`. The Grafana
  dashboard's `Service` variable then offered the release name as its only
  value and the per-service I/O panel collapsed every analysed service into a
  single line, which is how this was found on an install running the shipped
  chart. The daemon exposes no `job`, `instance` or `namespace` label, so no
  other label changes hands and the `namespace` the dashboard filters on still
  comes from the scrape. Honor labels settles a collision rather than replacing
  anything, and `perf_sentinel_service_io_ops_total` is the only metric that
  exposes a `service` of its own, so every other series still takes the
  operator's `service` from the target and anything routing on that label is
  untouched. What does move is a query written against the shape the bug
  produced: `perf_sentinel_service_io_ops_total{service="<release fullname>"}`
  comes back empty after the upgrade, with the real service names in its place.
  Series stored before the upgrade keep their `exported_service`, the next
  scrape after it is correct. Set
  `serviceMonitor.honorLabels: false` to go back to the operator's labels
  winning. `appVersion` stays on 0.17.0, this is a chart-only release.

## [0.17.0]

### Changed

- **The `PrometheusRule` drops from seven always-on alerts to five, and three of
  the survivors change shape. Breaking for `prometheusRule.enabled: true`.** The
  shipped set alerted on conditions that were routine, already predicted by
  another rule, or already a Grafana panel, and two of them shipped at
  `severity: info`, which routes to nobody. What is left alerts only on data the
  daemon lost irrecoverably.
- `PerfSentinelDown` becomes `up{job="<fullname>"} == 0`, `for: 15m`, at
  `severity: warning` rather than `critical`. `absent(perf_sentinel_active_traces)`
  is aggregation-blind and label-less: on the sharded topology this repo
  documents in `examples/docker-compose-sharded.yml`, one dead replica out of two
  left the surviving replica publishing the metric, so the alert stayed green
  while half the spans went nowhere. It was equally silent when one Prometheus
  scraped two installs. `up == 0` fires per target and carries `pod` and
  `namespace`, so it names which one died. It does require a scrape job named
  after the release, which is what `serviceMonitor.enabled: true` produces.
- `PerfSentinelIngestRejecting` narrows to `reason="channel_full"` with a
  `> 0.05` floor over `[10m]`, held `for: 15m`. It previously matched
  `reason!="memory_pressure"`, which swept in `parse_error` and
  `unsupported_media_type`, raised by any malformed request reaching `:4318`.
  Nothing the daemon meant to analyse was lost in those cases and the fix lives
  in another team's exporter, so they belong on the `OTLP span intake` panel.
  The effective threshold was roughly three rejected requests in ten minutes.
- `PerfSentinelAnalysisShedding` gains a `> 1` trace per second floor over
  `[10m]`, held `for: 15m`, so it fires past roughly 900 lost traces instead of
  at any single one.

### Added

- `PerfSentinelArchiveDropping`, on
  `rate(perf_sentinel_archive_windows_dropped_total[15m]) > 0`. A dropped
  disclosure window leaves the archive hash chain contiguous, so `verify-hash`
  recomputes clean over a record that is short and this counter is the only
  witness. No floor, unlike the rules above, because the unit is a whole scoring
  window rather than one request. Inert on an install without `[daemon.archive]`,
  where the counter is pre-warmed to zero and never advances.

### Removed

- `PerfSentinelAnalysisQueueSaturated`. It predicted `PerfSentinelAnalysisShedding`
  and is already the `Runtime headroom and shedding` panel under the same
  division, so one incident alerted twice and the first alert had no remedy the
  second did not. A daemon running healthily at sustained throughput also sits
  above eighty percent indefinitely without dropping anything.
- `PerfSentinelCorrelatorEvicting`. `severity: info` routes nowhere, the rule is
  inert unless `[daemon.correlation]` is enabled, and once it is, eviction at the
  cap is the documented steady state. The tuning advisor already names
  `max_tracked_pairs` inside `/api/export/report`.
- `PerfSentinelServiceCardinalityOverflow`. `severity: info`, and its own
  description ended `Expected on very wide topologies`. The 1024-series cap is a
  compile-time constant, so the alert carried no action, and what overflows is
  per-service attribution granularity: every trace is still correlated and every
  finding still produced.

### Upgrade

The three removed alert names never fire again. Grep your Alertmanager
configuration for `PerfSentinelAnalysisQueueSaturated`,
`PerfSentinelCorrelatorEvicting` and `PerfSentinelServiceCardinalityOverflow`
and drop any route, silence or inhibition rule keyed on them, since Alertmanager
does not warn about a route that stops receiving. `PerfSentinelDown` moves from
`critical` to `warning` and now carries `pod` and `namespace`, so severity
routing, grouping and deduplication keys all change for it, and a multi-replica
install now gets one alert per replica where it got at most one in total.
`PerfSentinelMemoryPressureRejecting` and the five
`PerfSentinelEnergyScraperStale` rules are byte-identical, and no `values.yaml`
key is added or removed.

### Fixed

- `appVersion` moves to `0.17.0`. The cross-trace correlator no longer gets the
  daemon OOM-killed under a memory limit on a wide topology. Each batch
  collected every pair refused at the `max_tracked_pairs` cap into a set whose
  size is the batch times the lag window and never the cap, which reached tens
  of MiB inside one call and put a 256Mi pod over the edge. Refusals are now
  deduplicated up to a bounded ceiling and counted past it. Lowering
  `max_tracked_pairs` never helped and made the peak worse, so a deployment
  that worked around this by disabling correlation can turn it back on. The
  chart itself is unchanged: this is an application fix carried by the new
  `appVersion`.

### Added

- `tempo` and `jaeger-query` accept `--sort`, with the same `severity` and
  `impact` keys `analyze` takes.

## [0.16.0]

### Fixed

- `appVersion` moves to `0.16.0`. `jaeger-query --service` no longer searches
  from the Unix epoch against Victoria Traces. It sent the window as
  `lookback`, which that backend reads only on its service-graph endpoint and
  never on `/api/traces`, so the parameter was dropped and the search ran
  unbounded. Both window forms now send explicit `start` and `end`. The chart
  itself is unchanged: this is an application fix carried by the new
  `appVersion`.

### Added

- `tempo` and `jaeger-query` accept `--from` and `--to`, an absolute search
  window in ISO 8601 UTC, alongside the relative `--lookback`.

## [0.15.0]

### Changed

- `appVersion` moves to `0.15.0`. The daemon now counts the per-window
  disclosure archive entries it drops instead of writing, by reason
  (`channel_full`, `writer_exited`, `serialize_error`, `write_error`), on
  `perf_sentinel_archive_windows_dropped_total`, and stamps the running total
  into each archived line so `disclose` can fold it into the period's
  `windows_dropped`. The counter pre-warms to zero for all four reasons, so a
  healthy archive and a missing metric stay distinguishable. No chart-level
  template change, but operators scraping the daemon should alert on
  `rate(perf_sentinel_archive_windows_dropped_total[5m]) > 0`: the archive hash
  chain only advances on a successful write, so a dropped window leaves the
  chain continuous and `disclose verify-hash` cannot see the gap after the
  fact.

### Fixed

- A log rotation that happens while the daemon is writing can no longer
  truncate the disclosure archive to nothing. The writer resynced its byte
  count by stat-ing the archive path, which a rename maps to a file that does
  not exist yet and therefore to zero bytes; it reads the count from the open
  descriptor now. Deployments that rotate the archive with an external tool,
  rather than letting the daemon reach its own cap, were the exposed ones.

## [0.14.0]

### Changed

- `appVersion` moves to `0.14.0`. OVHcloud, Scaleway and 3DS OUTSCALE regions
  now carry a grid intensity and a PUE, so a daemon deployed on any of the
  three scores its I/O instead of dropping it into the `unknown` bucket at
  zero operational CO2. 65 Scaleway instance types also gain an embedded power
  profile, and `[green.cloud]` accepts `provider = "scaleway"` alongside the
  three hyperscalers. No chart-level template change. Operators on those
  clouds should set `[green] default_region` to a key the table now knows,
  and OUTSCALE deployments must use the `outscale-` prefixed keys, since
  OUTSCALE reuses AWS region identifiers for different places.

## [0.13.1]

### Changed

- `appVersion` moves to `0.13.1`. The daemon config gains
  `max_export_findings`, which sizes the `/api/export/report` slice apart from
  the browsing cap on `/api/findings`, so a daemon retaining tens of thousands
  of findings is no longer stuck shipping 1000 of them. Startup warns when that
  knob and `max_retained_traces` together project a snapshot past the 8 MiB body
  limit the query clients read it with, naming both. The snapshot also states
  its own scope in `warning_details`, so the capped finding slice and the
  per-batch green figures cannot be read as one population. No chart-level
  template change. Operators who raise `max_export_findings` through
  `daemon.config` should watch the projected snapshot size the daemon logs at
  startup.

## [0.13.0]

### Changed

- `appVersion` moves to `0.13.0`. The `pg-stat` and `mysql-stat` Prometheus
  scrapes now join every counter the exporters publish as a series of its own,
  so the rankings by calls and by rows examined carry real figures rather than
  zeros, and each query folds on an identity that keeps two database servers
  apart. No chart-level template change.

### Fixed

- The daemon re-reads its TOML acknowledgments file every minute, so an edit to
  a mounted `ConfigMap` applies without restarting the pod, and a `ConfigMap`
  projection is no longer refused as a symlink. Mount the `ConfigMap` as a
  directory rather than with `subPath`: a `subPath` mount freezes the file at
  mount time and defeats that reload. See `docs/HELM-DEPLOYMENT.md`.

## [0.12.1]

### Fixed

- `volumeClaimTemplates` now spells out `apiVersion: v1` and `kind: PersistentVolumeClaim`. A claim template needs neither, but the API server defaults them on the live object, so a GitOps controller diffing the cluster against the rendered chart saw two lines it could never reconcile and held the application `OutOfSync` forever. The rendered manifest is otherwise unchanged, and no `StatefulSet` field is mutated, so the upgrade is a no-op for the running pods.

## [0.12.0]

### Changed

- **`appVersion` 0.12.0 rejects an unknown key in `config.toml` instead of
  ignoring it.** Sixteen config structures used to accept anything serde did
  not recognize, silently, `[thresholds]`, `[detection]`, `[green]`,
  `[daemon]`, `[daemon.correlation]`, `[daemon.ack]`, `[daemon.cors]` and
  every energy-backend section among them. A `values.yaml` carrying a stale or
  misspelled key rendered a ConfigMap the daemon accepted and ran degraded on;
  after this upgrade the same ConfigMap stops the daemon at startup and the
  pod enters `CrashLoopBackOff`. Validate before rolling it out: render the
  ConfigMap with `helm template` and load the result once with
  `perf-sentinel analyze --config <file>`, the error names the offending key.
  Keys removed in 0.6.0 keep their own migration message.
- `appVersion` moves to `0.12.0`. Connection and session management statements
  (`COMMIT`, `SET`, `SELECT set_config(...)`, pool pings) no longer surface as
  `n_plus_one_sql`, `redundant_sql` or links of a `serialized_calls` chain. A
  pooled driver emits one per connection checkout, so a request borrowing N
  connections showed N identical statements behind a remediation that cannot
  apply to a `SET` or a `COMMIT`. The daemon this chart deploys will therefore
  report fewer findings on identical traffic. Those statements keep counting as
  I/O operations, so `total_io_ops` and the carbon figures hold, but they leave
  `avoidable_io_ops`, which lowers `io_waste_ratio`: re-check the
  `io_waste_ratio_max` shipped in `values.yaml` (default 0.30) against a 0.12.0
  run before relying on the gate verdict, since a threshold calibrated on
  0.11.2 is now looser than intended.
- The commented `[daemon.correlation]` block in `values.yaml` gains
  `max_tracked_pairs`, the one key of that section it silently omitted. Pairs
  scale with finding types times services, so enabling correlation on a
  seven-service fleet overruns the cap and `/api/correlations` returns an
  arbitrary subset with nothing on the output saying so. The knob defaults to
  `10000` and, unlike the other daemon limits, gets no comfort-zone warning at
  startup. `perf_sentinel_correlator_pairs_evicted_total` is the signal that
  truncation is happening.

### Added

- `[daemon.hub_export]` in the commented reference, off by default. The live
  daemon can push findings to PerfSentinelHub, sending a signature when first
  discovered or worsened and then at most once per hour while it recurs.
  Requests hold at most 100 findings and retry with bounded backoff and jitter.
  The API key is read from a mounted file, never from the value itself, so
  supply it through an existing Secret rather than in `values.yaml`.
  `perf_sentinel_hub_export_pending` and
  `perf_sentinel_hub_export_dropped_total` expose the backlog and the drops.

No template change beyond the version fields, but upgrading still rolls the
pods: the image tag falls back to `.Chart.AppVersion` and `checksum/config`
moves with the chart version the ConfigMap labels carry.

## [0.11.2]

### Changed

- `appVersion` moves to `0.11.2`. Endpoint attribution follows the outermost
  route in a contiguous same-service parent chain, a framework route name no
  longer wins over a usable `url.path` on the same span, a route missing its
  leading slash gains one, and a SERVER span no longer produces an outbound
  HTTP call. The daemon this chart deploys ingests OTLP directly, so a finding
  that previously carried an inner route or `unknown` can move to another
  endpoint, and on a fleet instrumented in legacy semantic conventions the
  HTTP findings raised on SERVER spans disappear rather than move. Both change
  acknowledgment signatures and persisted baseline identity, so re-capture
  affected acknowledgments and report baselines with `0.11.2`. Those phantom
  inbound calls also counted as I/O operations, so dropping them shrinks the
  waste-ratio denominator and raises `io_waste_ratio` on identical traffic.
  Re-check the `io_waste_ratio_max` shipped in `values.yaml` (default `0.30`)
  against a `0.11.2` run before relying on the gate verdict.
- The daemon holds more per-trace state than `0.11.1` did at the same
  settings. `[daemon] max_events_per_trace` now caps the event ring, the
  retained inbound endpoint contexts and the ancestry index independently, so
  an unchanged `values.yaml` carries a larger memory envelope per trace. Worth
  a look at `resources.limits.memory` before upgrading a pod that already runs
  close to its ceiling. Nothing in the chart itself changes beyond the version
  fields, but the upgrade still rolls the pods: the image tag falls back to
  `.Chart.AppVersion`, and `checksum/config` moves with the chart version the
  ConfigMap labels carry.

## [0.11.1]

### Changed

- `appVersion` moves to `0.11.1`. The findings list in the HTML report names
  the deployment each row belongs to, and the bundled `demo` dataset carries
  `k8s.namespace.name`. No template, value or default changes, but the upgrade
  still rolls the pods: the image tag falls back to `.Chart.AppVersion`, and
  `checksum/config` moves with the chart version the ConfigMap labels carry.
  The daemon this chart deploys is unaffected, both changes are in the report
  the `report` and `demo` subcommands render.

## [0.11.0]

### Fixed

- The `ServiceMonitor` no longer matches the headless Service. It selects
  on the shared selector labels, which the headless Service carries too,
  so every pod of a StatefulSet was scraped twice and reported under two
  jobs (`<release>` and `<release>-headless`). Every panel showed each
  value twice. The headless Service now carries
  `app.kubernetes.io/component: headless` and the ServiceMonitor excludes
  it. Only StatefulSet deployments with `serviceMonitor.enabled` were
  affected.

### Changed

- `appVersion` moves to `0.11.0`. `[detection] grouping_attributes`
  selects the ordered resource or span attributes that separate
  deployments, defaulting to `k8s.namespace.name` then
  `service.namespace`. `SpanEvent` and `Finding` retain every configured
  attribute found, while the first one present supplies the effective
  `key=value` identity for recurrences, daemon coalescing, `diff` and
  cross-trace correlations. The same problem in two deployments no
  longer reads as one row with summed occurrences. `/api/correlations`
  carries both `grouping_key` and `namespace` (the value) on each endpoint.
- Acknowledgment signatures are untouched, so an existing ack still
  covers every grouping and no re-acknowledgment is needed after the
  upgrade.
- The ServiceMonitor and headless Service templates changed for the
  duplicate-scrape fix above. Values and pod templates are unchanged, but
  the upgrade still rolls the pods: the image tag falls back to
  `.Chart.AppVersion`, and `checksum/config` moves with the chart version
  the ConfigMap labels carry. This is a minor rather than a patch bump
  because the published `perf-sentinel-core` public structs grew fields
  again, which a downstream crate pinned to `0.10` cannot absorb on a
  patch number.

## [0.10.0]

### Added

- Optional `Ingress`, off by default. `ingress.enabled=true` renders a
  `networking.k8s.io/v1` Ingress in front of the Service, with `className`,
  per-controller `annotations`, `hosts[].paths[]` and `tls[]` passed through.
  `servicePortName` picks which published port the rules route to,
  `otlp-http` (4318: OTLP HTTP, query API, `/metrics`) by default or
  `otlp-grpc` (4317); anything else fails the render, since the Service
  publishes no other port and the mistake would otherwise surface as a 503 at
  request time. Off by default is a security decision rather than a packaging
  one: perf-sentinel has no embedded IAM, so publishing it exposes OTLP
  ingest, `/api/findings` (SQL templates and endpoint names) and the ack write
  endpoints to whoever reaches the host. `helm install` prints that warning
  when the Ingress is on, and `docs/HELM-DEPLOYMENT.md` documents the two
  supported postures: internal-only, where the boundary is the ingress
  controller's own exposure and the NetworkPolicy, and authenticated via an
  SSO proxy once the host resolves beyond that. Enabling an Ingress does not relax the
  NetworkPolicy: with both on, the controller's pods must be allowed as a
  peer or every request times out.

### Changed

- `appVersion` moves to `0.10.0`. The application release is a minor rather
  than a patch because the published `perf-sentinel-core` library gained
  breaking API changes; the daemon the chart deploys is unaffected, and a
  values file with no `ingress` block renders exactly as it did on 0.9.28,
  `checksum/config` included, so upgrading does not roll pods.

## [0.9.28]

Version bump only, `appVersion` moves to `0.9.28` and no template changes. The
daemon image it now deploys accepts gzip and deflate compressed OTLP exports on
both ports.

**Why it matters for a cluster.** The OTel Collector's OTLP exporter compresses
with gzip by default, and the daemon's gRPC listener answered it with a
non-retryable `Unimplemented`, so a collector left at its defaults had every
batch dropped. Nothing in the cluster said so: the pod stayed ready, `/health`
kept answering and the `/metrics` counters this chart's ServiceMonitor scrapes
stayed at zero, which reads as an idle daemon rather than a rejecting one. The
OTLP HTTP port already accepted gzip and now takes deflate as well, so the two
ports accept the same encodings. `snappy` and `zstd` are still refused on both
and have to be changed back to `gzip` or `none`.

**One sizing note.** `[daemon] max_payload_size` now caps what a compressed
export expands to rather than what a client uploaded, so on a pod with a memory
limit, raise `[daemon] memory_high_water_pct` off its default before accepting
compressed ingest. On a chart pinned to an earlier `appVersion`, set
`compression: none` on the collector's exporter.

## [0.9.27]

Chart-only release, `appVersion` stays on `0.9.26`. The daemon has loaded
ordered TOML fragments from `.perf-sentinel.d/` since application 0.9.25; the
chart had no way to fill that directory, so the `examples/*.toml` energy
backends could only reach a cluster pasted into one large `config.toml`.

**`config.fragments` mounts ordered TOML documents.** A map of
`NN-name.toml` keys renders into a second ConfigMap, mounted as a directory at
`/etc/perf-sentinel/.perf-sentinel.d/`. The daemon merges them in ascending
priority, then applies `config.toml` last as the override. The directory is
mounted whole rather than per key, so adding or removing a fragment reaches a
running pod, and the `checksum/config` annotation now covers both ConfigMaps so
editing either rolls the pods. Additive: at equal chart version, a values file
with no `config.fragments` renders identically to 0.9.26, `checksum/config`
included, with no second ConfigMap and no extra volume. The checksum only folds
in the fragments template once it renders something, so upgrading does not roll
pods over a config that did not change.

**Two render-time guards, because the daemon fails at startup and the image
has no shell.** Fragment names must be `NN-lowercase-name.toml` with two-digit
`NN`, a `[a-z0-9-]` slug and no shared priority, exactly what the loader
accepts. And `listen_port_*` and turning `[green]` off are rejected in a
fragment, as are `[daemon.ack]` / `[daemon.archive]` when persistence has the
chart writing them itself: the chart cross-checks those against
`service.ports.*`, the probes and the PVC reading `config.toml` alone, so a
fragment redefining one would pass a green check and still produce a pod
listening where nothing routes, or a TOML with a table opened twice. The
fragment is normalised before matching (comments dropped, header whitespace and
key quoting folded away), so a spaced `[ green ]`, a quoted `"listen_port_http"`
and an inline `green = { enabled = false }` are caught like the plain spelling,
while a reserved key merely named in a comment is not. Without persistence, or
with `manageDaemonPaths=false`, the operator owns the ack and archive paths and
a fragment carrying them renders. Twenty-two scenarios in
`scripts/test/chart-render-guards-test.sh` pin the whole surface.

**One values overlay per energy backend in `examples/helm/`.** `alumet`,
`cloud`, `scaphandre`, `kepler`, `redfish` and `electricity-maps`, each the
Kubernetes port of the `examples/` file of the same number, stackable on the
base values with a second `-f`. Endpoints resolve through in-cluster DNS rather
than `localhost`, credentials move to a Secret, and each names its Kubernetes
prerequisite. `values-perf-sentinel.yaml` itself stays backend-free and regains
`n_plus_one_messaging_warning_max`, which the bundled `config.toml` has carried
since 0.9.23 and the example had drifted from.

**`scripts/test/examples-helm-load-test.sh`.** Renders every example, projects
both ConfigMaps the way kubelet does (real files under a timestamped directory,
a `..data` symlink, one relative symlink per key) and loads the result with a
real binary. `helm template` proving a values file renders says nothing about
whether the daemon accepts what came out, and a fragment that parses but does
not validate renders fine and CrashLoopBackOffs. It also plants an unparseable
fragment in that directory and requires the binary to reject it by name, since
every other assertion in the script is satisfied by `config.toml` alone and
would stay green if the fragments were never read.

## [0.9.26]

`appVersion` moves to `0.9.26`. No template change, no values change and no
new `config.toml` key: this release is entirely on the HTML report that
`perf-sentinel report` produces, which the daemon this chart deploys does
not render.

**The trace tree names the spans behind a finding.** A `serialized_calls`
or `excessive_fanout` finding now highlights the calls it reports rather
than the parent span that contains them. Both take their template from
that parent, and a serialized chain cannot be reconstructed in a browser
since an embedded span carries no timestamp, so the report ships the span
ids the detectors selected. The findings list also sorts by descending
severity, and the help icon on every finding type, data tab and carbon
card becomes reachable by keyboard.

Nothing here changes what the daemon exports, stores or alerts on. An
upgrade rolls one new image and needs no values change.

## [0.9.25]

`appVersion` moves to `0.9.25`. No template changes and no new `config.toml`
key, but two changes do reach the daemon this chart deploys.

**Archived windows are now hash-chained.** When `[daemon.archive]` is
configured, each NDJSON line carries the hash of its own content, the hash of
the previous line and its position in the file, so a window edited, removed or
reordered after the fact becomes detectable. A clean truncation of the file's
tail stays invisible to the chain alone, it needs an anchor kept outside the
file. `disclose` walks that chain while aggregating and publishes the verdict.
Existing archives stay readable and are reported as unchained rather than
broken, since they predate the format. Operators running `StatefulSet` with
persistence keep their archive across restarts as before, and each window is
now written unbuffered, so an ungraceful pod kill no longer leaves a
half-written line.

**The disclosure schema moves to `perf-sentinel-report/v1.6`.** Reports gain
the carbon parameters that scale their own figures (the SCI methodology tags
observed and the embodied term, as a period total and a per-request mean), a
split of the carbon total into its operational, embodied and transport terms,
and the source-chain verdict above. Every term of that split is omitted rather
than published as zero when nothing measured it, and the transport term also
ships under a sourced 0.001-0.059 kWh/GB coefficient bracket. Older reports
keep their `content_hash` when re-hashed on this binary.

**Three `[green]` keys tighten** in a mounted `config.toml`:
`network_energy_per_byte_kwh` is deprecated and ignored (the transport
coefficient is fixed at 0.04 kWh/GB so every disclosure scales it
identically), `include_network_transport` is deprecated and ignored too
(the term is always computed, displayed and disclosed), both still parse
with a warning, and `embodied_carbon_per_request_gco2 = 0.0` warns and
falls back to the default, since a zeroed coefficient erased the embodied
term from the disclosure. No key in this release turns an upgrade into a
boot failure.

`perf-sentinel capture` also creates the directory of `--output` when it is
missing, which is what the documented CI recipe needs on a clean workspace.
That one is a CLI surface for CI jobs and changes nothing in this chart.

## [0.9.24]

`appVersion` moves to `0.9.24`. The application gains the `capture` subcommand,
which receives OTLP and writes the trace file `analyze --ci` gates on, so a CI
job no longer needs an OpenTelemetry Collector to produce one. That is a CLI
surface for CI pipelines and it changes nothing in this chart: no template, no
value, no `config.toml` key. The daemon deployment installs and behaves exactly
as it did under `0.9.23`.

Two ingest fixes in the same release do reach the deployed daemon, since both
paths are shared: an OTLP attribute carrying no value no longer fails the whole
request, and an empty trace file is rejected with a message that names the cause.

## [0.9.23]

`appVersion` moves to `0.9.23`. The application gains OpenTelemetry messaging
ingestion and broker energy attribution, so two chart-visible surfaces change:
`config.toml` accepts the new `[green.alumet.broker]` and `[green.broker_static]`
sections, and the bundled Grafana dashboard gains a messaging p95 series, an OTLP
intake panel, the two missing energy backends on the freshness panel, and batch
shedding on the headroom panel. No template changes, but the default
`config.toml` gains the fourth quality-gate rule `n_plus_one_messaging_warning_max
= 3`, so a values file that keeps the bundled default now fails the gate on a
service carrying four or more warning-or-higher N+1 messaging findings. Override
the threshold under `config.toml` to keep the previous behaviour.

## [0.9.22]

`appVersion` moves to `0.9.22`, realigning with the chart `version` after the
chart-only `0.9.18` through `0.9.21` releases.

### Changed

- The embedded `config.toml` documents why `sampling_rate` stays at its
  `1.0` default, and where collector sampling belongs relative to the
  daemon. Below 1.0 the finding counts and the Prometheus totals
  describe a sample of the traffic rather than a measure of it, and a
  rare pattern can be missed entirely. The same holds for a collector
  running `tail_sampling` in
  front of the daemon, except perf-sentinel cannot detect that one at
  all, since a kept trace is indistinguishable from a complete one.
  Sampling exists to bound what a trace store retains and the daemon
  retains nothing beyond an in-memory per-trace window, so the
  recommended layout is a second collector pipeline exporting to
  perf-sentinel without the sampler, described in
  `docs/HELM-DEPLOYMENT.md`. Comment-only change to the rendered
  ConfigMap, no behavior change.

### Changed (breaking for `workload.kind: DaemonSet`)

- `workload.kind: DaemonSet` now **fails the render** unless
  `workload.daemonset.spanRoutingByTraceId` is set to `true`. A values
  file that installed under 0.9.21 stops installing under 0.9.22, so a
  CD pipeline tracking the chart with a `~0.9` or `^0.9` constraint
  fails its next reconcile until the value is set. Everything else is
  unaffected.
  Correlation is per-trace and in-memory, so spans of one trace landing
  on different pods are analyzed in pieces: N+1 groups fall under their
  threshold and the findings never appear. Nothing reports it, there is
  no error and no metric that moves, so the mode reads as working while
  detection is degraded. A plain Service in front of a DaemonSet
  round-robins and does split traces, which makes the naive setup the
  broken one. The values file already carried the warning as a comment
  and `docs/HELM-DEPLOYMENT.md` spelled it out, but neither stops a
  render, and a comment is not read by whoever copies a values file.
  The opt-in is the operator asserting that an upstream collector routes
  by trace ID to these pods, for example the OTel `loadbalancing`
  exporter with `routing_key: traceID` pointing at the DaemonSet rather
  than at a ClusterIP. `Deployment` with `replicas: 1` stays the
  default and recommended topology, and is unaffected.

## [0.9.21]

### Added

- A post-install note fires on every install that is not `StatefulSet`
  with `persistence.enabled`, the only topology that can persist runtime
  acknowledgments. The daemon resolves its ack store under a home
  directory the scratch image does not provide, so it logs a WARN at
  startup and `POST` / `DELETE /api/findings/{sig}/ack` answer 503,
  while `GET /api/acks` stays `200` with an empty list (it is auth-only
  by design, so it is not a probe for this condition). Ingestion,
  detection, `/metrics` and the rest of the query API are unaffected.
  The committed CI ack baseline is read independently of the JSONL
  store, but the chart does not mount it: pass it in through
  `extraVolumes` / `extraVolumeMounts` and point `[daemon.ack]
  toml_path` at it, otherwise the daemon falls back to a default path
  the scratch image does not have and the baseline stays empty. The
  mismatch previously surfaced only as an unexplained 503 hours later,
  since `[daemon.ack] enabled` defaults to `true` in the daemon while
  the chart's default topology cannot serve it. The
  note names the two values to set and warns that the mode needs a
  usable StorageClass. It keys on the workload topology rather than on
  the rendered `[daemon.ack]` table, so it stays silent when
  `persistence.manageDaemonPaths` is `false` and `storage_path` was
  never written. `Deployment` stays the default so the chart still
  installs on a cluster with no default StorageClass, and so that
  changing `workload.kind` is never forced on an existing release, which
  `helm upgrade` cannot do in place.

## [0.9.20]

### Fixed

- `[daemon.archive]` is no longer injected when `config.toml` sets
  `[green] enabled = false`. The daemon refuses to start on that pairing
  (an archive of windows with no energy or carbon would make `disclose`
  meaningless), and since the chart always passes `--config` explicitly,
  the rejection was fatal rather than a fallback to defaults. Asking for
  detection without GreenOps plus persistence gave a CrashLoopBackOff.
  Declaring the archive yourself alongside `[green] enabled = false` now
  fails the render in every workload mode, since the daemon refuses that
  config whether or not a PVC is mounted.
- A `service.ports.*.port` moved without moving the matching `[daemon]
  listen_port_*` in `config.toml` now fails the render. The
  `containerPort`, the probes, the Service, the NetworkPolicy and the
  `helm test` pod all follow the Service value while the daemon binds
  the config value, so the pod listened where nothing looked and the
  probes killed it. An omitted `listen_port_*` is checked against the
  daemon's own default (4318 and 4317) rather than skipped, since that
  default is what the process will bind.
- `workload.statefulset.persistence.enabled` on a `Deployment` or
  `DaemonSet` fails the render instead of doing nothing. Persistence
  renders a `volumeClaimTemplate`, which only a StatefulSet has, so the
  operator got no volume, no durable ack path, and a 503 from the ack
  routes with no indication why.
- The `helm test` pod's `app.kubernetes.io/name` label is truncated to
  63 characters. `perf-sentinel.name` is already truncated at 63 and the
  `-test` suffix pushed past the DNS label limit under a long
  `nameOverride`, which the API server rejects.
- A `config.toml` that declares `[daemon.ack]` or `[daemon.archive]` no
  longer renders a ConfigMap the daemon cannot parse. With persistence
  enabled the chart appended both tables unconditionally, so an operator
  setting `[daemon.ack] api_key` or `toml_path`, or `[daemon.archive]
  max_size_mb`, got the same table twice in the rendered TOML. The
  parser rejects a table defined twice and the daemon crash-loops on it.
  Ownership is now explicit through the new
  `workload.statefulset.persistence.manageDaemonPaths` value, `true` by
  default: the chart writes both paths and refuses to render as soon as
  `config.toml` mentions either table, whether it is opened by a header,
  a dotted key (`ack.storage_path` under `[daemon]`) or an inline table.
  Set it to `false` to own both tables yourself. The guard errs on the
  side of refusing, since the alternative is an unparseable config found
  only at CrashLoopBackOff. Deployment and DaemonSet installs are
  unaffected, neither table is injected there.

### Changed

- `values.schema.json` accepts `resources.claims`, a standard Kubernetes
  field since 1.26 that the schema rejected while the chart advertises
  `kubeVersion: ">=1.24.0-0"`.
- `serviceMonitor.interval` and `scrapeTimeout` accept the full
  Prometheus Operator duration grammar. The previous pattern rejected
  composed durations such as `1m30s`, plus `1d`, `1w` and `1y`.

## [0.9.19]

### Added

- `workload.kind=StatefulSet` renders the headless Service it requires.
  `spec.serviceName` pointed at the regular ClusterIP Service, which
  provides no per-pod DNS identity, so the StatefulSet mode only ever
  delivered its PVC. The chart now renders `<fullname>-headless`
  (`clusterIP: None`, `publishNotReadyAddresses: true`) and points
  `spec.serviceName` at it, and renders none when
  `workload.statefulset.serviceName` names a Service you manage.
  **Migration:** `spec.serviceName` is immutable, so an existing
  StatefulSet release must be deleted before upgrading
  (`kubectl delete statefulset <name> --cascade=orphan` keeps the pods
  and the PVCs). Deployment and DaemonSet installs are unaffected.

### Fixed

- The `helm test` pod no longer carries the workload selector labels, so
  the PodDisruptionBudget stops counting it and the Service stops
  selecting it for the duration of a test run. It now carries
  `app.kubernetes.io/name: <name>-test` and
  `app.kubernetes.io/component: test`. The Service never actually routed
  traffic to it, a named `targetPort` cannot resolve against a pod that
  declares no ports, but the overlap was accidental rather than intended.
- The pod template carries the standard labels every other rendered
  object already had (`helm.sh/chart`, `app.kubernetes.io/version`,
  `app.kubernetes.io/managed-by`), matching the Helm chart best practices
  and the `helm create` scaffold. Selector labels are untouched, so
  `spec.selector` stays immutable and no migration is needed, but the pod
  template hash changes and `helm upgrade` rolls the pod.

### Removed

- The `artifacthub.io/official` annotation. It is not among the 16 Helm
  annotations Artifact Hub documents and reads, so it never did anything,
  and an inert self-declaration of official status is misleading. That
  status is requested through a GitHub issue once the repository holds
  the verified-publisher badge.

### Changed

- Two deliberate scope decisions are now documented, neither changes a
  template. The NetworkPolicy stays ingress-only: the daemon's outbound
  destinations (Tempo, Jaeger, Electricity Maps, the energy scrapers) are
  declared in the operator's `config.toml` and are not knowable by the
  chart, so a generic egress block would either be too permissive to
  protect anything or strict enough to break the default install, and
  NetworkPolicies are additive so an egress policy belongs alongside.
  The chart ships no Helm `.prov` file, so `helm install --verify` is
  unavailable by design: Helm's native provenance requires a long-lived
  PGP key held as a CI secret, while cosign keyless signing plus the SLSA
  attestation answer the same question with no static signing key.
- A post-install note now fires when `networkPolicy.enabled` is set with
  no ingress selector. That fail-closed case also blocks the
  ServiceMonitor scrape and `helm test`, while rendering and validating
  cleanly, so nothing else would surface it before the cluster does. The
  note and `values.yaml` both spell out the failure mode: the pod keeps
  reporting Ready, because Kubernetes always allows traffic from the node
  a pod runs on and the kubelet probes therefore cross any policy, so a
  misconfigured selector leaves a green pod that receives nothing.
  Verified on k3s/kube-router 1.35 with a deny-all policy in place.
- `docs/HELM-DEPLOYMENT.md` no longer advises around `PodSecurityPolicy`,
  removed in Kubernetes 1.25 while the chart floor is 1.24. The passage
  now names a mutating admission policy, which is what can actually
  rewrite `fsGroup` or `runAsUser` on the pod (Pod Security Admission
  validates, it never mutates).

`appVersion` stays `0.9.17`, no application change. Chart-only `0.9.20`
and `0.9.21` have since taken those numbers, so the next application
release is `0.9.22`.

## [0.9.18]

### Fixed

- `workload.strategy.type=Recreate` no longer renders an invalid
  `Deployment`. Overriding only the type left the default
  `rollingUpdate` block in the merged values, and the API rejects it
  (`spec.strategy.rollingUpdate: Forbidden: may not be specified when
  strategy type is 'Recreate'`), so the install failed outright. The
  template now renders `type: Recreate` alone in that case.
- `service.type` no longer accepts `ExternalName` in
  `values.schema.json`. The chart always renders a selector and ports
  and never `spec.externalName`, so the value could only ever produce a
  Service the API rejects.
- `commonLabels` now reach the pod template. They were applied to every
  rendered object except the podTemplate, so pod-level selectors built
  on a common label (chargeback, policy, log routing) matched nothing.
  Selector labels are unchanged, so upgrading is a pod-template rollout,
  not a selector migration.
- `artifacthub-repo.yml` drops a stale comment describing the
  `repositoryID` as an unregistered placeholder.
- The chart `README.md` carries the Artifact Hub badge it referred to,
  and its cross-links to `docs/` and `examples/` are absolute so they
  resolve when the README is rendered on artifacthub.io.

### Changed

- The default liveness probe budget moves to `timeoutSeconds: 5` and
  `failureThreshold: 5`, the value `docs/RUNBOOK.md` has recommended
  since appVersion `0.8.7`. Under sustained saturation the cgroup is
  throttled in quanta, and the previous 2s / 3-failure budget restarted
  a functional daemon that was merely backpressuring. The readiness
  probe stays tight on purpose, dropping the pod from the Service
  endpoints is the wanted response to saturation, a restart is not.

`appVersion` stays `0.9.17`, no application change.

## [0.9.17]

### Changed

- `appVersion` bumped to `0.9.17`, realigning the chart `version` and
  `appVersion` after the chart-only `0.9.16` fix (so `0.9.16` is skipped
  for the application). The batch subcommands now exit `75` for a runtime
  tooling failure (missing or malformed input, config, acknowledgments or
  baseline file, a `tempo`/`jaeger-query` fetch failure, an `explain`
  trace-not-found, or a report-write failure) instead of the `1` reserved
  for a genuine quality-gate breach on `analyze --ci` / `tempo --ci` /
  `jaeger-query --ci`. Usage errors exit `2`. No chart template change,
  this bump tracks the new appVersion. See the application CHANGELOG and
  `docs/CI.md` "Exit codes".

## [0.9.16]

### Fixed

- `values.schema.json` now declares a top-level `global` object. Helm
  injects `global` into every subchart's values when a chart is used
  as a dependency of an umbrella chart, and the schema's root
  `additionalProperties: false` rejected it outright with `additional
  properties 'global' not allowed`, failing the install for anyone
  composing this chart into a parent chart (or any values file that
  sets `global` by habit). This chart has no subcharts and reads
  nothing from `global`. The key is now merely allowed, not consumed.
- Chart-only fix, `appVersion` intentionally unchanged (still
  `0.9.15`) because the underlying binary did not change. This breaks
  the chart/appVersion lockstep for one release. The next `appVersion`
  bump jumps straight to `0.9.17` (skipping `0.9.16`) to realign the
  two version numbers going forward.

## [0.9.15]

### Changed

- `appVersion` bumped to `0.9.15`. This release is an application security
  hardening pass. `source_endpoint` is stripped of URL query strings, fragments
  and userinfo at ingestion, so secrets in request URLs no longer reach stored
  findings, the query API, the archive or the ack signature. `GET /api/acks` is
  gated by `[daemon.ack] api_key` when set, `/api/export/report` evaluates the
  real quality gate instead of hardcoding a pass, and `verify-hash` verifies
  binary provenance via `gh attestation verify`. See the application CHANGELOG
  for the full list and the migration notes (ack signatures change for
  query-bearing endpoints, verify-hash caps attested reports at PARTIAL without
  `--verify-binary`).
- The chart documents how to restrict who may acknowledge findings on the
  pod-network bind. Front the API with an SSO proxy for per-group control, or
  set a shared `[daemon.ack] api_key` sourced from a Secret via
  `PERF_SENTINEL_ACK_API_KEY`. A non-loopback bind logs a startup advisory and
  the daemon has no embedded IAM by design. No chart template change beyond
  values comments and post-install notes.

## [0.9.14]

### Changed

- `appVersion` bumped to `0.9.14`. `green_summary.database_waste` now exists
  on every run: when no Alumet measurement of the database cgroup is available
  (batch runs, managed databases, no `[green.alumet.database]`), the figure is
  estimated from the modeled energy of the window's SQL spans and tagged
  `model = "estimated"`, so the database-side waste is surfaced even without a
  measured backend. A declared database with no delivered reading emits nothing
  (its energy carries over, no double count). The figure now appears on the
  batch text report and the HTML dashboard's Green panel, not only the daemon.
  Periodic disclosure schema v1.4 publishes `aggregate.database_waste` at both
  thresholds with its provenance split, still kept out of every energy and
  carbon total. No chart template change, this bump tracks the new appVersion.

## [0.9.13]

### Changed

- `appVersion` bumped to `0.9.13`. The binary adds `[green.alumet.database]`,
  which declares the database cgroup measured by Alumet (`label_value`,
  optional `region`). The `watch` daemon multiplies that cgroup's measured
  window energy by the SQL-only waste ratio and reports
  `green_summary.database_waste`, a CPU-only lower bound excluded from
  `energy_kwh`, `co2` and the public disclosure. `green_summary` also gains
  `total_sql_io_ops` and `avoidable_sql_io_ops`, and the `query monitor`
  Energy tab shows a database waste line. Unknown keys and subsection names
  under `[green.alumet]` are now rejected at config load instead of being
  silently ignored (a config compat break: remove any stray key). No chart
  template change, this bump tracks the new `appVersion`.

## [0.9.12]

### Added

- The `prometheusRule.energyScrapers` staleness alerts cover the new Alumet
  backend (`perf_sentinel_alumet_last_scrape_age_seconds`) alongside
  Scaphandre, Kepler, Redfish and cloud_energy.

### Changed

- `appVersion` bumped to `0.9.12`. The binary adds Alumet as a sixth opt-in
  measured-energy backend (`[green.alumet]`, scraping Alumet's
  prometheus-exporter plugin), at the top of the measured precedence chain
  (`alumet_rapl` above `scaphandre_rapl`). `GET /api/energy` returns six
  backend rows instead of five, reordered with `alumet` first: consumers
  indexing rows by position must switch to reading the `backend` name.
  Kepler cumulative counters sharing a `service_mappings` label value are
  summed before the per-window delta, and both the Kepler and Alumet
  scrapers emit a distinct warn-once when samples flow but no
  `service_mappings` value matches the wire. The workspace toolchain moves
  to Rust 1.97.1.

## [0.9.11]

### Changed

- `appVersion` bumped to `0.9.11`. The dashboard consolidates its five
  per-tab search inputs into one global search box in the top bar that
  filters every searchable tab at once (Findings, pg_stat, mysql_stat,
  Diff, Correlations), with per-tab match counts in the sidebar badges
  and a query that survives tab switches. No chart template change, this
  bump tracks the new appVersion.

### Fixed

- `appVersion` bumped to `0.9.11`. Cross-trace correlation clicks now
  open a coherent target-side detail with a highlighted span, the
  live-mode findings count and sidebar badge match the visible rows
  (excluding acknowledged findings), wide tables scroll instead of
  clipping on narrow viewports, and the Diff and Correlations tabs gain
  empty-state messages and honest header counts. No chart template
  change, this bump tracks the new appVersion.

## [0.9.10]

### Changed

- `appVersion` bumped to `0.9.10`. The self-contained HTML dashboard is
  reskinned to the hi-fi design handoff: DM Sans and JetBrains Mono
  replace Geist as the embedded brand fonts (OFL-1.1, latin subsets),
  flat pastel fills replace every gradient, and the sidebar nav, buttons,
  cards, modals and daemon status dots move onto the theme tokens.
  Overview KPI cards become semantic and clickable, the Findings card
  taking a solid color driven by the highest severity present. No chart
  template change, this bump tracks the new appVersion.

### Added

- `appVersion` bumped to `0.9.10`. The dashboard gains sortable tables
  (shareable through the `tsort` hash key), a comfort/compact density
  toggle persisted in the browser, search-match highlighting, and an
  `Undo` button on the acknowledgment toast. No chart template change,
  this bump tracks the new appVersion.

### Fixed

- `appVersion` bumped to `0.9.10`. The Acknowledgments tab badge no
  longer shows a stale `0` next to the live count, the trace tree tints
  its highlight by finding severity instead of always red, and in live
  mode only the Ack button swallows row clicks. No chart template change,
  this bump tracks the new appVersion.

## [0.9.9]

### Fixed

- `appVersion` bumped to `0.9.9`. `slow_sql` now fires for services
  instrumented by the PHP OTel contrib packages (Symfony + Doctrine +
  PDO), which split each query across a statement-bearing `SELECT orders`
  span (`db.query.text`, ~0 ms) and its statement-less `Doctrine::execute`
  sibling (the real duration), with `db.system.name` only on the pdo
  child. OTLP conversion previously dropped every duration-bearing span as
  `missing_db_statement`, so those services never produced a slow SQL
  event. A stitch pass now re-joins each query into one event carrying the
  statement and the real duration; merged spans count under the new
  `merged_db_span` reason of `perf_sentinel_otlp_spans_filtered_total`.
  Single-layer emitters (Laravel, Django, Rails) are unchanged. No chart
  template change, this bump tracks the new appVersion.

## [0.9.8]

### Added

- `appVersion` bumped to `0.9.8`. OTLP ingest now admits RPC spans (OTel
  RPC semconv `rpc.system`, `rpc.service`, `rpc.method`, the standard
  gRPC shape). These carried neither `db.statement`/`db.query.text` nor
  `http.url`/`url.full`, so the I/O filter dropped every one as non-I/O
  and the topological and occurrence detectors were blind on gRPC-heavy
  fleets. RPC spans are keyed on `rpc.system` and modeled as outbound
  calls (target `rpc.service/rpc.method`, span-name fallback), admitting
  only `SpanKind::Client` so the inbound handler span is not
  double-counted. Findings surface under the `_http` types. No chart
  template change, this bump tracks the new appVersion.

### Changed

- **Breaking (HTTP acknowledgment signatures reset).** The HTTP
  normalizer keeps the callee host in the grouping template for
  DNS-addressed calls (`GET user-svc/api/users/{id}` instead of
  `GET /api/users/{id}`), so two calls to the same path on different
  backend services no longer collapse into a false `redundant_http`.
  IP-literal authorities keep deduping load-balanced replicas, the port
  and userinfo are dropped, a trailing DNS root dot is canonicalized,
  and the host is lowercased. Because the finding signature hashes
  `pattern.template`, every outbound-HTTP finding's signature changes, so
  existing HTTP acknowledgments must be re-created (SQL and RPC findings
  are unaffected). No chart template change.
- `artifacthub.io/images` annotation bumped to
  `ghcr.io/robintra/perf-sentinel:0.9.8` to keep the Artifact Hub
  display metadata in lockstep with `appVersion`.

## [0.9.7]

### Fixed

- `appVersion` bumped to `0.9.7`. Batch `analyze --input` now accepts
  OTLP/JSON list attributes serialized the canonical protobuf JSON way,
  with the empty repeated field omitted (`"arrayValue":{}` or
  `"kvlistValue":{}`). Previously one such attribute failed the whole
  file with a `missing field values` error and a non-zero exit, so
  nothing was analyzed. No chart template change, this bump tracks the
  new appVersion.
- `artifacthub.io/images` annotation bumped to
  `ghcr.io/robintra/perf-sentinel:0.9.7` to keep the Artifact Hub
  display metadata in lockstep with `appVersion`.

## [0.9.6]

### Changed

- `appVersion` bumped to `0.9.6`. The embedded carbon-intensity table
  switches its nationally-gridded rows from Electricity Maps
  consumption-based 2023-2024 means to Ember yearly generation-based
  national data (latest year per country), regenerated semiannually by
  the new `refresh-datasets` workflow through a reviewed PR. Low-carbon
  grids move the most (Sweden 8 to 35.4, Finland 8 to 57.5, Norway 7 to
  28.1 gCO2eq/kWh), the generation-vs-consumption accounting difference
  documented in `docs/METHODOLOGY.md`. Hourly profiles are renormalized
  to the new annual levels, shapes unchanged. The SPECpower instance
  table is now generated from the CCF coefficient CSVs (the m6a/c6a
  families align to the CCF EPYC 3rd Gen coefficient, 26 rows lose
  hand-rounding slips of at most 0.1 W). Carbon outputs shift for the
  affected regions. `SPECPOWER_VINTAGE` is unchanged, so operator TOMLs
  pinning `specpower_table_version` are unaffected. No chart template
  change, this bump tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to
  `ghcr.io/robintra/perf-sentinel:0.9.6` to keep the Artifact Hub
  display metadata in lockstep with `appVersion`.

## [0.9.5]

### Added

- New `PerfSentinelMemoryPressureRejecting` alert in the opt-in
  `PrometheusRule`, state-based on `perf_sentinel_ingest_memory_pressure == 1`,
  so it keeps firing while the daemon holds ingest to protect RSS even
  after exporters stop retrying. Its remediation points at
  `resources.limits.memory` or more replicas, not the ingest queue. Pairs
  with the new daemon `[daemon] memory_high_water_pct` knob.

### Changed

- `PerfSentinelIngestRejecting` scoped to `reason!="memory_pressure"`, so it
  still alerts on `channel_full`, `parse_error`, and `unsupported_media_type`
  while memory-pressure rejections are owned by the new dedicated alert.
- appVersion 0.9.5. The binary adds OTLP JSON auto-detection to batch
  `analyze --input` (single object or Collector `file` exporter NDJSON)
  and a new `mysql-stat` subcommand ranking MySQL hotspots from
  `performance_schema.events_statements_summary_by_digest` exports, with
  a matching `mysql_stat` tab in the self-contained HTML dashboard. An
  opt-in daemon memory-pressure guard (`[daemon] memory_high_water_pct`,
  default off) rejects OTLP ingest when cgroup v2 memory crosses the
  configured high-water mark, bounding RSS against OOM. The toolchain
  moves to Rust 1.96.1.

## [0.9.4]

### Changed

- `appVersion` bumped to `0.9.4`. The daemon binary adds PHP framework-aware `suggested_fix`: findings on Laravel/Eloquent and Symfony/Doctrine stacks (detected via the native `io.opentelemetry.contrib.php.*` instrumentation scopes or a `.php` source path) carry framework-specific remediation, with a PHP generic fallback across all ten anti-patterns. The sanitizer-aware N+1 classifier now treats the Laravel and Doctrine scopes as ORM markers, so an obfuscated Eloquent/Doctrine N+1 classifies as `n_plus_one_sql` under the default `auto` mode. dd-trace-php bridged through the Collector `datadogreceiver` carries no framework signal. No chart template change, this bump tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.9.4` to keep the Artifact Hub display metadata in lockstep with `appVersion`.

## [0.9.3]

### Changed

- `appVersion` bumped to `0.9.3`. The daemon binary adds a Datadog / dd-trace ingestion path: teams with no OpenTelemetry SDK can bridge dd-trace through an OTel Collector running the `datadogreceiver`, and perf-sentinel reads the SQL from `dd.span.Resource` natively. It also recognizes the stable OTel 1.27+ `db.system.name` attribute across the OTLP, Jaeger and Zipkin ingest paths, with consistent engine-label canonicalization. No chart template change, this bump tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.9.3` to keep the Artifact Hub display metadata in lockstep with `appVersion`.

## [0.9.2]

### Changed

- `appVersion` bumped to `0.9.2`. The daemon binary adds Ruby/Active Record framework-aware suggestions, drops non-SQL datastore spans (Redis, MongoDB and similar) at ingestion under a dedicated `non_sql_datastore` OTLP filter reason, tokenizes MySQL backtick identifiers, and stops embedding the raw `db.statement` in the self-contained HTML report. No chart template change, this bump tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.9.2` to keep the Artifact Hub display metadata in lockstep with `appVersion`.

## [0.9.1]

### Changed

- `appVersion` bumped to `0.9.1`. The daemon binary updates `opentelemetry_sdk` to 0.32.1, resolving CVE-2026-48504 (unbounded memory allocation in W3C Baggage propagation). No chart template change, this bump tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.9.1` to keep the Artifact Hub display metadata in lockstep with `appVersion`.

## [0.9.0]

### Changed

- Chart version realigned to track the perf-sentinel application version. From this release the chart `version` and `appVersion` move in lockstep (both `0.9.0`), replacing the previously independent `0.2.x` chart line.
- `appVersion` bumped to `0.9.0`. The self-contained HTML dashboard is rebuilt as an application shell (sidebar navigation, Overview landing page, Findings master/detail with the Explain trace tree inline, severity-tinted KPI cards, syntax highlighting, embedded Geist fonts). No chart template change, this bump tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.9.0` to keep the Artifact Hub display metadata in lockstep with `appVersion`.

## [0.2.63]

### Changed

- `appVersion` bumped to `0.8.14`. The HTML dashboard dark theme darkens its secondary panel background from `#2c2c2c` to `#212121`, giving metric cards, rows and the topbar more contrast against the primary background. Cosmetic, dark theme only. No chart template change, this bump only tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.14` to keep the Artifact Hub display metadata in lockstep with `appVersion`.

## [0.2.62]

### Removed

- Dropped the `PerfSentinelFindingsStoreNearCap` alert from the `PrometheusRule`. The findings store is a bounded ring buffer that evicts the oldest entry by design, and `perf_sentinel_findings_total` keeps the authoritative cumulative count, so reaching the cap is normal operation rather than data loss. On a busy daemon the gauge pins at its cap and the alert fired continuously, which is noise. The eviction signal that does matter, `PerfSentinelCorrelatorEvicting` (cross-trace correlations actually dropped), is kept. No `appVersion` change.

## [0.2.61]

### Changed

- `appVersion` bumped to `0.8.13`. The daemon's carbon report now emits the SCI per-functional-unit intensity (`co2.sci_per_trace`) alongside the numerator footprint, each detector maps to the RGESN 2024 criteria it relates to, and the periodic disclosure schema (`perf-sentinel-report/v1.3`) gains an interpretive ESRS E1 datapoint crosswalk and per-pattern RGESN criteria. All additions are backward compatible. No chart template change, this bump only tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.13` to keep the Artifact Hub display metadata in lockstep with `appVersion`.

## [0.2.60]

### Added

- Opt-in `PrometheusRule` (`prometheusRule.enabled`, off by default) packaging the daemon's loss and saturation alerts so "alerts the moment a problem appears" works out of the box instead of being a build-it-yourself wiring exercise. The `perf-sentinel.rules` group covers the daemon being unreachable (`absent(perf_sentinel_active_traces)`), OTLP rejection, analysis shedding, analysis-queue saturation, the findings store nearing its cap, correlator-pair eviction, and service-cardinality overflow, with each alert's `description` naming the `[daemon]` knob to raise. Per-backend energy-scraper staleness alerts are gated behind `prometheusRule.energyScrapers` (off by default, only meaningful when an energy backend is configured), and `prometheusRule.additionalRules` appends custom rules verbatim. No application change, `appVersion` stays `0.8.12`.
- Opt-in `PodDisruptionBudget` (`podDisruptionBudget.enabled`, off by default) for voluntary-disruption protection during node drains and cluster upgrades. The default is `maxUnavailable: 1` rather than `minAvailable: 1`, since the daemon runs single-replica and a `minAvailable: 1` PDB would block every drain and wedge node maintenance. Set `minAvailable` only for a trace-aware sharded topology.

## [0.2.59]

### Changed

- The post-install notes now warn when `workload.replicas` exceeds 1 on a non-DaemonSet workload. perf-sentinel keeps per-trace and correlation state in memory, per pod, with no shared state, so a round-robin Service splits one trace's spans across pods and silently degrades N+1 and correlation detection. The note points operators at `replicas=1` or trace-aware routing (consistent hashing by `trace_id` via the OTel Collector `loadbalancingexporter`).
- The default resource requests and limits are raised to match the measured daemon footprint (requests `50m`/`64Mi`, limits `500m`/`256Mi`). The daemon idles near 17Mi but holds 150-190Mi RSS under sustained ingestion, so the previous `64Mi` limit risked an OOMKill under load. The raw-manifest baseline in `docs/INSTRUMENTATION.md` is mirrored. No application change, `appVersion` stays `0.8.12`.

## [0.2.58]

### Changed

- `appVersion` bumped to `0.8.12` to track the `query monitor` Trends tab fix. The Energy, Carbon and headroom charts now plot in a fixed-width time window instead of compressing the curves as history accumulates, so each new sample scrolls them leftward at a constant rate and the time-span axis labels stay put. Before the window fills, its left part stays empty rather than zooming in on the few points collected so far. CLI/TUI-only change, no daemon behavior change. No chart template change, this bump only tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.12` to keep the Artifact Hub display metadata in lockstep with `appVersion`.

## [0.2.57]

### Fixed

- Enabling StatefulSet persistence now wires the daemon's durable state to the mounted PVC. The ConfigMap points `[daemon.ack] storage_path` at `/var/lib/perf-sentinel/acks.jsonl` and `[daemon.archive] path` at `/var/lib/perf-sentinel/archive.ndjson` whenever `workload.kind` is `StatefulSet` and `workload.statefulset.persistence.enabled` is true, so runtime acknowledgments and the public-disclosure archive survive pod restarts and rescheduling. Previously the volume mounted at `/var/lib/perf-sentinel` but no config pointed at it, so the PVC stayed empty, the ack store fell back to a non-writable default under `readOnlyRootFilesystem`, and disclose archiving was off. The injection is gated on the volume actually being mounted, since an unwritable `[daemon.archive]` path is a fatal startup error. No application change, `appVersion` stays `0.8.11`.

## [0.2.56]

### Changed

- `appVersion` bumped to `0.8.11` to track mouse-drag-resizable panels in the interactive TUIs: the `inspect` drill-down (Traces, Findings, Correlations, Detail) and the `query monitor` Trends tab let you drag panel borders to redistribute space, `m` toggles mouse capture (opt-in, so native terminal copy-paste stays available when off), `r` resets the layout, and hovering a border highlights it with a handle glyph (the in-app stand-in for a resize cursor, since a terminal cannot change the OS mouse pointer). Panel sizes are per-session. CLI/TUI-only change, no daemon behavior change. No chart template change, this bump only tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.11` to keep the Artifact Hub display metadata in lockstep with `appVersion`.

## [0.2.55]

### Changed

- `appVersion` bumped to `0.8.10` to track `perf-sentinel demo --tui` and `--html`: the bundled demo can now open the interactive TUI report or write the self-contained HTML dashboard in addition to the colored terminal report. The `--html` output is a full showcase with every dashboard tab populated from embedded fixtures (findings across all detector types, Explain span trees, GreenOps, a pg_stat ranking, a Diff against an embedded baseline run, and synthesized cross-trace correlations), and the embedded demo dataset now exercises all ten detector types across the three severity levels. CLI-only change, no daemon behavior change. No chart template change, this bump only tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.10` to keep the Artifact Hub display metadata in lockstep with `appVersion`.

## [0.2.54]

### Changed

- `appVersion` bumped to `0.8.9` to track the demo quality-gate annotation: `perf-sentinel demo` now marks its failed gate verdict as informational ("Quality gate: FAILED (informational in demo, would exit 1 under analyze --ci)"), since the demo never enforces the gate and always exits 0. The annotation is console-only and demo-only, `analyze --ci` exit behavior and every machine export (JSON, SARIF, HTML, NDJSON) are unchanged. The documented crates.io install command now recommends `cargo install perf-sentinel --locked` for reproducible installs. CLI-only change, no daemon behavior change. No chart template change, this bump only tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.9` to keep the Artifact Hub display metadata in lockstep with `appVersion`.

## [0.2.53]

### Changed

- `appVersion` bumped to `0.8.8` to track `query monitor`, a new read-only live operator TUI (`perf-sentinel query --daemon <URL> monitor`) with five Tab-cycled tabs (settings-advisor hints, the effective energy/carbon mix per service and per region, live Trends charts for energy, carbon and runtime headroom, per-backend energy-scraper health, and every `[daemon]` parameter with its default and an explanation), and the daemon surface behind it: two new read-only endpoints (`GET /api/config`, an explicit allowlist that summarizes TLS and ack secrets to booleans and never echoes paths or keys, and `GET /api/energy`, per-backend scraper health), an extended `GET /api/status` (runtime caps and live queue, window and findings depths), and six new scalar `/metrics` gauges (`perf_sentinel_energy_kwh`, `perf_sentinel_carbon_gco2`, `perf_sentinel_max_active_traces`, `perf_sentinel_analysis_queue_capacity`, `perf_sentinel_max_retained_findings`, `perf_sentinel_stored_findings`) with three matching Grafana panels (energy and carbon per scoring window, runtime headroom against a 90% threshold). Terminal-output sanitization now also strips BiDi reordering and invisible characters, and the self-contained HTML dashboard embed is lighter (about 6.4 MB down to 5.0 MB on a 15k-finding report). All additions are backward compatible, older daemons degrade gracefully. No chart template change, this bump only tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.8` to keep the Artifact Hub display metadata in lockstep with `appVersion`.

## [0.2.52]

### Changed

- `appVersion` bumped to `0.8.7` to track four new daemon loss-observability counters (`perf_sentinel_otlp_spans_received_total`, `perf_sentinel_otlp_spans_filtered_total{reason}`, `perf_sentinel_service_io_ops_overflow_total`, `perf_sentinel_correlator_pairs_evicted_total`), a primary-source refresh of the embedded carbon data (Paris 56 to 41 gCO2eq/kWh, Sao Paulo 62 to 96, Belgium 187 to 165, the eu-central-1 hourly profile rescaled to current grid levels, generic PUE 1.2 to 1.5), and the high-scale hardening from the new limit-testing campaign: the cross-trace correlator admission-controls pairs inside a batch (a 1500-service topology used to OOM the 256Mi pod in about a minute, now flat at ~57 MiB), and the OTLP routes bound concurrent decode so `/health` stays responsive under saturation floods (excess requests wait on an in-process semaphore on both the HTTP and gRPC paths, and the ingest enqueue rejects after a 2-second bounded wait, so senders get fast retryable rejections (HTTP 503, gRPC UNAVAILABLE) instead of the kubelet restarting a functional daemon). The daemon also gains a settings advisor: `/api/export/report` emits `tuning` entries in `Report.warning_details` when lifetime counters show a config knob undersized for the observed load, naming the knob, its current value and the suggested adjustment. Carbon outputs shift for the affected regions. Deployments under sustained saturation should give the liveness probe headroom (`timeoutSeconds: 5`, `failureThreshold: 5`). No chart template change, this bump only tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.7` to keep the Artifact Hub display metadata in lockstep with `appVersion`.

## [0.2.51]

### Changed

- `appVersion` bumped to `0.8.6` to track configurable daemon queue depths (`[daemon] ingest_queue_capacity` and `analysis_queue_capacity`, both default 1024, range 1 to 1,048,576) and an `Arc`-shared carbon context that drops a per-batch clone on the streaming hot path. No chart template change, this bump only tracks the new appVersion.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.6` to keep the Artifact Hub display metadata in lockstep with `appVersion`. Runtime image selection is unaffected (templates already resolve to `.Chart.AppVersion` when `values.yaml` `image.tag` is empty).

## [0.2.50]

### Changed

- `appVersion` bumped to `0.8.5` to track graceful in-flight window drain on `SIGTERM`: a normal Kubernetes pod termination (rolling update, scale-down) now flushes the daemon's streaming window through detection instead of dropping it, matching the existing `SIGINT` (Ctrl+C) behavior. Only an ungraceful kill (`SIGKILL` after the grace period, OOM) still loses it, so keep `terminationGracePeriodSeconds` above the configured window duration to benefit. The Windows daemon binary and core test suite also build and run now. Template surface is unchanged, no migration needed beyond the chart bump. No config or daemon wire change.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.5` to keep the Artifact Hub display metadata in lockstep with `appVersion`. Runtime image selection is unaffected (templates already resolve to `.Chart.AppVersion` when `values.yaml` `image.tag` is empty).

## [0.2.49]

### Changed

- `appVersion` bumped to `0.8.4` to track the new `man` subcommand (renders the manual page to stdout) and the usage-example blocks added to every user-facing command's `--help`. Template surface is unchanged, no migration needed beyond the chart bump. No config or daemon wire change.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.4` to keep the Artifact Hub display metadata in lockstep with `appVersion`. Runtime image selection is unaffected (templates already resolve to `.Chart.AppVersion` when `values.yaml` `image.tag` is empty).

## [0.2.48]

### Changed

- `appVersion` bumped to `0.8.3` to track the temporal-coverage continuity signal added to the periodic public disclosure (`aggregate.temporal_coverage`, schema `perf-sentinel-report/v1.2`), the in-band `coverage_basis` provenance marker, and the reserved `integrity.cross_period_log` hook. The schema change is additive, v1.1 and v1.0 consumers are unaffected. Template surface is unchanged, no migration needed beyond the chart bump. No config or daemon wire change.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.3` to keep the Artifact Hub display metadata in lockstep with `appVersion`. Runtime image selection is unaffected (templates already resolve to `.Chart.AppVersion` when `values.yaml` `image.tag` is empty).

## [0.2.47]

### Changed

- `appVersion` bumped to `0.8.2` to track the two-tier avoidable energy and carbon breakdown added to the periodic public disclosure (a canonical N+1 threshold pinned in the binary that the operator cannot configure, next to the operational threshold, schema v1.1) and the ratatui 0.30.1 TUI backend bump. Template surface is unchanged, no migration needed beyond the chart bump. The report JSON schema gains the additive v1.1 waste tiers, v1.0 consumers are unaffected. No config or daemon wire change.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.2` to keep the Artifact Hub display metadata in lockstep with `appVersion`. Runtime image selection is unaffected (templates already resolve to `.Chart.AppVersion` when `values.yaml` `image.tag` is empty).

## [0.2.46]

### Changed

- `appVersion` bumped to `0.8.1` to track a patch release with no daemon-facing change. The SQL tokenizer slice path gains a debug-only char-boundary assertion (compiled out in release) as a refactor guard, disclose state initialization is simplified, and the release tooling and docs are extended (Helm chart release automation script, a design note on why the release profile omits `overflow-checks`). Template surface is unchanged, no migration needed beyond the chart bump. All changes are additive, no config, default CLI output, daemon wire, or report JSON change.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.1` to keep the Artifact Hub display metadata in lockstep with `appVersion`. Runtime image selection is unaffected (templates already resolve to `.Chart.AppVersion` when `values.yaml` `image.tag` is empty).

## [0.2.45]

### Changed

- `appVersion` bumped to `0.8.0` to track the unified multi-view inspect TUI: two new views (Analyze, the GreenOps summary, and Explain, the full-screen annotated span tree) join the existing Inspect browser with an Enter/Esc drill-down, plus `analyze --tui` / `explain --tui` launch flags and a live Analyze view fed from `/api/export/report`. Template surface is unchanged, no migration needed beyond the chart bump. All changes are additive, no config, default CLI output, daemon wire, or report JSON change.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.8.0` to keep the Artifact Hub display metadata in lockstep with `appVersion`. Runtime image selection is unaffected (templates already resolve to `.Chart.AppVersion` when `values.yaml` `image.tag` is empty).

## [0.2.44]

### Changed

- `appVersion` bumped to `0.7.8` to track the daemon's `suggested_fix` coverage improvements (vendor-specific OTel scope recognition for .NET EF Core and Quarkus, service-name fallback) and the HTTP N+1 sanitizer-aware classification. Template surface is unchanged, no migration needed beyond the chart bump. All changes are additive, no config, CLI, daemon wire, or report JSON change.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.7.8` to keep the Artifact Hub display metadata in lockstep with `appVersion`. Runtime image selection is unaffected (templates already resolve to `.Chart.AppVersion` when `values.yaml` `image.tag` is empty).

## [0.2.43]

### Changed

- `appVersion` bumped to `0.7.7` to track the daemon's bare-driver n+1 sql fix in strict sanitizer-aware mode and the µs-precision fix applied to the `serialized_calls` and `pool_saturation` detectors. Template surface is unchanged, no migration needed beyond the chart bump. Operators with strict `quality_gate` rules should review the upgrade notes in the daemon `CHANGELOG.md` for the recommended re-baseline step on `n_plus_one_sql_critical_max`, `serialized_calls_critical_max` and `pool_saturation_critical_max`.
- `artifacthub.io/images` annotation bumped to `ghcr.io/robintra/perf-sentinel:0.7.7` to keep the Artifact Hub display metadata in lockstep with `appVersion`. Runtime image selection is unaffected (templates already resolve to `.Chart.AppVersion` when `values.yaml` `image.tag` is empty).

## [0.2.42]

### Changed

- Re-publication of chart-v0.2.41 to recover the supply-chain attestations
  that were skipped on the original release. `appVersion` stays at `0.7.6`,
  template surface is byte-for-byte identical to chart-v0.2.41, the only
  diff is this `version:` bump and this CHANGELOG entry. The chart-v0.2.41
  helm-release workflow run succeeded the `helm push` step but tripped on
  an empty digest returned by `crane digest` immediately after, which
  stopped the job and skipped the downstream Cosign keyless signature,
  SPDX SBOM, and SLSA Build L3 provenance attestation jobs. The chart
  binary was already on GHCR, but operators verifying provenance with
  `cosign verify` against chart-v0.2.41 fail. chart-v0.2.42 runs the full
  pipeline against the same template content so the attestations exist
  for installs going forward. Operators on chart-v0.2.41 can upgrade
  to chart-v0.2.42 in place, the rendered manifests are identical, no
  `helm upgrade` migration is needed beyond the chart bump. The
  workflow regression is fixed in [#33](https://github.com/robintra/perf-sentinel/pull/33),
  the digest is now parsed from `helm push` output directly instead of
  a separate `crane digest` call that races against GHCR's
  eventually-consistent tag index.

## [0.2.41]

### Changed

- `appVersion` bumped to `0.7.6`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.7.6`. The
  `artifacthub.io/images` annotation is updated in lockstep. The 0.7.6
  binary ships two breaking changes on the Scaphandre and Redfish
  energy sources. `[green.scaphandre].process_map` becomes a typed
  table per service with `exe_contains` plus optional
  `cmdline_contains` substrings, replacing the previous flat
  `"service" = "exe"` form. Substring matching on both labels
  disambiguates co-located JVMs or .NET assemblies sharing a runtime.
  `[green.redfish].endpoints` becomes a typed table per chassis with
  `url` plus `schema` enum (`legacy_power` or `environment_metrics`),
  the top-level `power_path` field is removed. EnvironmentMetrics
  (`PowerWatts.Reading`) is now natively supported alongside the
  legacy `/Power` resource. Both new struct shapes deny unknown TOML
  fields, so a typo or a stale legacy field fails at config load
  rather than degrading silently. Operators upgrading from 0.7.5 must
  rewrite the affected sections (only operators who explicitly
  configured `[green.scaphandre]` or `[green.redfish]` are
  impacted, default configs are unaffected). The Scaphandre scraper
  also gains a zero-sample warn-once net mirroring the Kepler net
  delivered in 0.7.5, and the staleness gauge now climbs from boot on
  failure for parity with Kepler. No chart-level template diff,
  `values.yaml` schema is byte-for-byte identical to chart-v0.2.40.

## [0.2.40]

### Fixed

- `appVersion` bumped to `0.7.5`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.7.5`. The
  `artifacthub.io/images` annotation is updated in lockstep. The 0.7.5
  binary aligns the Kepler scraper to the Kepler v2 upstream metric
  names: the container variant now reads
  `kepler_container_cpu_joules_total` (was
  `kepler_container_joules_total`), and the `metric_kind = "process"`
  value replaces the previous `process_package` / `process_dram`
  values that targeted metrics Kepler never published. The Process
  variant reads `kepler_process_cpu_joules_total` keyed by the `comm`
  label. Operators with `metric_kind = "process_package"` or
  `metric_kind = "process_dram"` in their config get a clear error at
  startup pointing at `metric_kind = "process"`. The Redfish BMC
  integration is unchanged. No chart-level template diff,
  `values.yaml` schema is byte-for-byte identical to chart-v0.2.39.

## [0.2.39]

### Added

- `appVersion` bumped to `0.7.4`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.7.4`. The
  `artifacthub.io/images` annotation is updated in lockstep. The
  0.7.4 binary adds two opt-in measured-energy sources that extend
  the carbon attribution stack on ARM64 and bare-metal hosts. Kepler
  (`kepler_ebpf`) reads eBPF per-container or per-process joule
  counters, either directly from a Kepler exporter or through
  Prometheus when Kepler runs as a DaemonSet. Redfish BMC
  (`redfish_bmc`) reads chassis wall-plug watts from the baseboard
  management controller and attributes them per service
  proportionally to ops-deltas, with operator-supplied CA bundle
  support (`ca_bundle_path`) for self-signed certificates. The
  carbon precedence chain becomes `electricity_maps_api >
  scaphandre_rapl > kepler_ebpf > redfish_bmc > cloud_specpower >
  io_proxy_v3 > io_proxy_v2 > io_proxy_v1`. Two new Prometheus
  gauges are exposed,
  `perf_sentinel_kepler_last_scrape_age_seconds` and
  `perf_sentinel_redfish_last_scrape_age_seconds`. Both sources are
  off by default, the `+cal` calibration suffix continues to apply
  to proxy models only.

## [0.2.38]

### Changed

- `appVersion` bumped to `0.7.3`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.7.3`. The
  `artifacthub.io/images` annotation is updated in lockstep. The
  0.7.3 binary refreshes the GreenOps reference data shipped with
  the chart: per-provider PUE constants aligned with the latest
  sustainability reports (AWS 1.135 to 1.15, GCP 1.10 to 1.09,
  Azure 1.185 to 1.17, generic unchanged at 1.2), and cloud instance
  coefficients aligned with the `ccf-coefficients` 2026-04-24
  snapshot across AWS, GCP, and Azure (about 390 instance types).
  New AWS families covered: `m8a` / `c8a` (EPYC Turin, proxied to
  Genoa pending an upstream CCF correction), `m8i` / `c8i` (Emerald
  Rapids), `r7a` (Genoa memory-optimized). New GCP family: `c4a`
  (Axion ARM). Memory-optimized SKUs now carry an additive DRAM
  premium (0.02 W/GB idle, 0.05 W/GB max). The binary `SPECpower`
  vintage is surfaced in periodic disclosure reports under
  `methodology.calibration_inputs.binary_specpower_vintage` and
  cross-checked against the operator-declared
  `specpower_table_version` for Official intent reports.

## [0.2.37]

### Added

- `appVersion` bumped to `0.7.2`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.7.2`. The
  `artifacthub.io/images` annotation is updated in lockstep. The
  0.7.2 binary adds the `hash-bake` subcommand: it reads a periodic
  disclosure report, computes the canonical `content_hash` applying
  the `POST_SIGN_FIELDS` blanching, writes the hash into
  `integrity.content_hash`, and saves the result via an atomic
  temp+rename. Intended for test fixture generation and debugging
  workflows where a report needs a hash matching what perf-sentinel
  itself would write. Signed reports (those carrying
  `integrity.signature`) are rejected by default with exit 1, opt-in
  via `--allow-signed`. Exit codes: 0 success, 1 refused, 3 input
  error.

## [0.2.36]

### Changed

- `appVersion` bumped to `0.7.1`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.7.1`. The
  `artifacthub.io/images` annotation is updated in lockstep. The
  0.7.1 binary migrates the SLSA build provenance tooling from
  `slsa-framework/slsa-github-generator@v2.1.0` (in de-facto
  maintenance since 2025-02, internal actions stuck on Node.js 20
  while GitHub-hosted runners switch to Node 24 default on
  2 June 2026) to GitHub-native `actions/attest-build-provenance`.
  The new pipeline stores the attestation in the GitHub attestations
  API instead of the previous release asset
  `multiple.intoto.jsonl`, and the SLSA level claim moves from L2 to
  L3 because the new action produces a level-3 attestation by
  construction. The daemon advisory warning on
  `[reporting] disclose_output_path` is now emitted exactly once at
  startup, fixing the double-emit observed on 0.7.0 when CLI listen
  overrides re-ran `Config::validate()`.

### Breaking

- **Consumer-side SLSA verification changes**. A script that did
  `curl ... multiple.intoto.jsonl && slsa-verifier verify-artifact --provenance-path multiple.intoto.jsonl ...`
  no longer works on 0.7.1+ binaries (the release asset is gone).
  Migration: `gh attestation verify <binary> --owner robintra --repo perf-sentinel`
  (requires `gh` CLI 2.49+). The v0.7.0 release retains its legacy
  attestation asset, the breaking change applies only to v0.7.1+.

## [0.2.35]

### Changed

- `appVersion` bumped to `0.7.0`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.7.0`. The
  `artifacthub.io/images` annotation is updated in lockstep. The
  0.7.0 binary ships the public periodic disclosure pipeline: a new
  `disclose` subcommand produces a single JSON report from archived
  NDJSON windows with an in-toto v1 attestation sidecar, and a new
  `verify-hash` subcommand validates content hash, Sigstore
  signature and SLSA binary provenance with five distinct exit
  codes (TRUSTED, UNTRUSTED, PARTIAL, INPUT_ERROR, NETWORK_ERROR).
  Breaking change: `verify-hash` now refuses to invoke cosign
  without `--expected-identity` / `--expected-issuer` (or explicit
  `--no-identity-check`), closing the autosigning gap where any
  GitHub or Google account holder could forge a bundle claiming an
  identity. Cosign commands migrated from `attest-blob` to
  `sign-blob --new-bundle-format`, requires cosign 2.4+ in the
  signing pipeline. A new `[reporting] disclose_output_path`
  configuration field is reserved for 0.8.0 daemon-triggered
  disclosures and logs an advisory at startup when set today.

## [0.2.33]

### Changed

- `appVersion` bumped to `0.6.1`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.6.1`. The
  `artifacthub.io/images` annotation is updated in lockstep. The
  0.6.1 binary ships an internal-audit-driven hardening pass: CORS
  `["*"]` combined with `[daemon.ack] api_key` is now rejected at
  config load (was a startup `WARN`), the CI ack TOML loader
  refuses to follow symlinks, the SARIF result body strips BiDi
  and invisible-format characters, and the OTLP gRPC listener
  caps HTTP/2 stream multiplexing at 256 per connection. Plus
  hot-path tightening across the detection and scoring stages
  (single-pass chatty, unstable sort in serialized, pre-sized
  HTTP query-param vec, right-sized avoidable-finding dedup).
  Dependency bumps: `opentelemetry-proto` 0.31 to 0.32, `tonic`
  0.14.5 to 0.14.6, `tokio` 1.52.2 to 1.52.3. No chart-level
  template change.

## [0.2.32]

### Changed

- `appVersion` bumped to `0.6.0`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.6.0`. The 0.6.0
  binary removes the eight legacy top-level config keys deprecated
  in 0.5.26 and restructures the `Config` type around the
  `[thresholds]`, `[detection]`, `[green]` and `[daemon]`
  sections. Operators still on the flat form (a startup `WARN`
  has been firing since 0.5.26) must migrate before upgrade,
  config load now errors out instead of warning. No chart-level
  template change.

## [0.2.31]

### Changed

- `appVersion` bumped to `0.5.28`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.28`. The
  `artifacthub.io/images` annotation is updated in lockstep.
- **Breaking change in 0.5.28**: the finding signature format moves
  from a 16-hex SHA-256 prefix (~64 bits) to a 32-hex prefix (~128
  bits). Existing `.perf-sentinel-acknowledgments.toml` files with
  16-hex signatures stop matching after upgrade, the daemon JSONL
  ack store contains entries that no longer match either. Operators
  should flush the JSONL store at upgrade time and re-ack the
  surviving findings under the new format. See the upstream
  CHANGELOG for the full migration note. No chart-level template
  change beyond the image tag.

## [0.2.30]

### Changed

- `appVersion` bumped to `0.5.27`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.27`. The
  `artifacthub.io/images` annotation is updated in lockstep. The
  0.5.27 binary lands a hardening pass on the CLI output paths and
  the daemon ack flow, plus a TUI refactor that eliminates the UI
  freeze during ack/revoke (`a` / `u` keys in `query inspect`).
  Operator-visible new behaviors include a startup `WARN` when
  `[daemon.cors] allowed_origins = ["*"]` is combined with
  `[daemon.ack] api_key`, a render-time `WARN` for
  `--daemon-url http://...` on a non-loopback host, a
  `ps`-visibility `WARN` for `--auth-header` on the `tempo` and
  `jaeger-query` subcommands, and 1 KiB caps on the `ack create`
  stdin signature read and the interactive API-key prompt. CLI
  write paths (HTML report, calibration TOML, diff `--output`) now
  use `O_NOFOLLOW` on Unix. No chart-level template change. See
  `docs/HTML-REPORT.md`, `docs/CONFIGURATION.md` and `docs/CLI.md`.

## [0.2.29]

### Changed

- `appVersion` bumped to `0.5.26`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.26`. The
  `artifacthub.io/images` annotation is updated in lockstep. The
  0.5.26 binary adds soft-deprecation warnings for 8 legacy top-level
  config keys (`n_plus_one_threshold`, `window_duration_ms`,
  `listen_addr`, `listen_port`, `max_active_traces`, `trace_ttl_ms`,
  `max_events_per_trace`, `max_payload_size`). Operators see a
  `WARN`-level event with structured fields `legacy_key` and
  `replacement` at daemon startup if the mounted `.perf-sentinel.toml`
  still uses the flat form. Behavior is preserved bit-for-bit, the
  sectioned form takes precedence when both are set. No chart-level
  template change. Migration table in `docs/CONFIGURATION.md`.

## [0.2.28]

### Changed

- `appVersion` bumped to `0.5.25`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.25`. The
  `artifacthub.io/images` annotation is updated in lockstep. The
  0.5.25 binary adds two Prometheus counters on the daemon
  Scaphandre scraper (`perf_sentinel_scaphandre_scrape_total{status}`
  and `perf_sentinel_scaphandre_scrape_failed_total{reason}`)
  pre-warmed at startup so dashboards build with `rate()` queries
  without `absent()` guards. No chart-level template change. See
  `docs/METRICS.md` Scaphandre scrape counters section for the label
  values and sample PromQL queries.

## [0.2.27]

### Changed

- `appVersion` bumped to `0.5.24`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.24`. The
  `artifacthub.io/images` annotation is updated in lockstep. The
  0.5.24 binary adds interactive ack/revoke from the TUI
  (`perf-sentinel query inspect`, with `a` and `u` keybindings on
  the selected finding) and a new `--api-key-file` flag on
  `query inspect`. The daemon HTTP surface is unchanged, the TUI
  consumes the existing ack endpoints. No chart-level config
  change. This release closes the three-axis UX marathon over the
  daemon ack API (CLI 0.5.22, HTML 0.5.23, TUI 0.5.24). See
  `docs/INSPECT.md` and `docs/ACK-WORKFLOW.md` for the user-facing
  reference.

## [0.2.26]

### Changed

- `appVersion` bumped to `0.5.23`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.23`. The
  `artifacthub.io/images` annotation is updated in lockstep. The
  0.5.23 binary adds an opt-in HTML report live mode (the new
  `perf-sentinel report --daemon-url <URL>` flag) and an opt-in
  daemon CORS layer (`[daemon.cors] allowed_origins`). The daemon
  HTTP surface is otherwise unchanged. The static HTML report
  generated without `--daemon-url` is fully byte-equivalent to the
  0.5.22 output. No chart-level config change. See `docs/HTML-REPORT.md`
  and the `[daemon.cors]` section in `docs/CONFIGURATION.md` for the
  user-facing reference.

## [0.2.25]

### Changed

- `appVersion` bumped to `0.5.22`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.22`. The
  `artifacthub.io/images` annotation is updated in lockstep. The
  0.5.22 binary ships a new `perf-sentinel ack` CLI subcommand for
  the daemon ack API, with `create`, `revoke`, `list` actions and
  flexible auth / duration parsing. The daemon HTTP surface is
  unchanged, the new CLI consumes the existing endpoints. No
  chart-level config change. See `docs/CLI.md` and
  `docs/ACK-WORKFLOW.md` for the user-facing reference.

## [0.2.24]

### Changed

- `appVersion` bumped to `0.5.21`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.21`. The
  `artifacthub.io/images` annotation is updated in lockstep. The
  0.5.21 daemon adds two Prometheus counters on `/metrics` for
  observability of operator-driven activity on the ack endpoints
  (`perf_sentinel_ack_operations_total` and
  `perf_sentinel_ack_operations_failed_total`). No chart-level config
  change, scrapers pick up the new series automatically. See
  `docs/METRICS.md` for the label set and pre-warmed combinations.

## [0.2.23]

### Changed

- `appVersion` bumped to `0.5.20`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.20`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.19` if you pin. The 0.5.20 daemon adds the runtime ack API
  (`POST` / `DELETE` / `GET /api/findings/{sig}/ack` and
  `GET /api/acks`); operators wiring the new endpoints from outside
  the cluster should review the loopback-by-default posture and the
  optional `[daemon.ack] api_key` setting (see `docs/QUERY-API.md`).

## [0.2.22]

### Changed

- `appVersion` bumped to `0.5.19`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.19`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.18` if you pin.

## [0.2.21]

### Changed

- `appVersion` bumped to `0.5.18`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.18`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.17` if you pin.

## [0.2.20]

### Changed

- `appVersion` bumped to `0.5.17`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.17`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.16` if you pin.

## [0.2.19]

### Changed

- `appVersion` bumped to `0.5.16`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.16`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.15` if you pin.

## [0.2.18]

### Changed

- `appVersion` bumped to `0.5.15`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.15`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.14` if you pin.

## [0.2.17]

### Changed

- `appVersion` bumped to `0.5.14`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.14`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.13` if you pin.

## [0.2.16]

### Changed

- `appVersion` bumped to `0.5.13`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.13`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.12` if you pin.

## [0.2.15]

### Changed

- `appVersion` bumped to `0.5.12`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.12`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.11` if you pin.

## [0.2.14]

### Changed

- `appVersion` bumped to `0.5.11`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.11`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.10` if you pin.

## [0.2.13]

### Changed

- `appVersion` bumped to `0.5.10`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.10`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.9` if you pin.

## [0.2.12]

### Changed

- `appVersion` bumped to `0.5.9`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.9`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.8` if you pin.

## [0.2.11]

### Changed

- `appVersion` bumped to `0.5.8`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.8`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.7` if you pin.

## [0.2.10]

### Changed

- `appVersion` bumped to `0.5.7`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.7`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.6` if you pin.

## [0.2.9]

### Changed

- `appVersion` bumped to `0.5.6`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.6`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.5` if you pin.

## [0.2.8]

### Changed

- `appVersion` bumped to `0.5.5`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.5`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.4` if you pin.

## [0.2.7]

### Changed

- `appVersion` bumped to `0.5.4`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.4`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.3` if you pin.

## [0.2.6]

### Changed

- Artifact Hub-facing `README.md` refreshed: the "Install from a local
  checkout" section no longer claims an OCI-published chart is pending,
  since OCI publication has been live since 0.2.0. The section now
  frames local-checkout install as the path for iterating on values or
  templates, and points to `docs/HELM-DEPLOYMENT.md` and the Artifact
  Hub badge for the OCI install. No `appVersion` or image tag change,
  the chart keeps pointing at `ghcr.io/robintra/perf-sentinel:0.5.3`.

## [0.2.5]

### Added

- `artifacthub.io/official: "true"` annotation on `Chart.yaml` so the
  chart can claim the Artifact Hub "Official" badge. The annotation
  alone does not flip the badge, Artifact Hub staff validate ownership
  before it activates.

## [0.2.4]

### Changed

- Chart `description` and Artifact Hub-facing `README.md` intro now
  read "distributed traces" instead of "OpenTelemetry traces",
  reflecting that perf-sentinel also ingests Jaeger, Zipkin, Tempo and
  pg_stat_statements feeds, not only OTLP.
- `[daemon] environment` row in the "Chart at a glance" table rewords
  the `confidence` tag description: consumed by downstream tooling,
  with perf-lint called out as a planned companion IDE integration
  (not yet published, dead GitHub link removed).
- No `appVersion` or image tag change, the chart keeps pointing at
  `ghcr.io/robintra/perf-sentinel:0.5.3`.

## [0.2.3]

### Changed

- `appVersion` bumped to `0.5.3`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.3`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.2` if you pin.

## [0.2.2]

### Changed

- `appVersion` bumped to `0.5.2`, the default daemon image tag now
  points at `ghcr.io/robintra/perf-sentinel:0.5.2`. The
  `artifacthub.io/images` annotation is updated in lockstep so the
  Artifact Hub listing advertises the matching image. Pickup the new
  binary with `helm upgrade` or override `image.tag` to stay on
  `0.5.1` if you pin.

## [0.2.1]

### Changed

- `artifacthub-repo.yml` now carries the Artifact Hub
  `repositoryID` (`70c507ff-c75e-4808-9c3b-87fb5696dce8`) and
  maintainer email. Artifact Hub re-scrapes the `:artifacthub.io`
  OCI tag on the next cycle after this tag is published and marks
  the repository as "Verified publisher".

## [0.2.0]

### Added

- Artifact Hub listing. The chart is now discoverable on
  artifacthub.io. `charts/perf-sentinel/artifacthub-repo.yml`
  documents the repository ownership and is pushed to the OCI
  registry under the special `artifacthub.io` tag on every release.
  `Chart.yaml` now carries `artifacthub.io/*` annotations
  (category, license, links, images).
- SPDX SBOM per release. Every chart release ships a Syft-generated
  SPDX SBOM as a GitHub Release asset, attested via
  `actions/attest` with the SBOM predicate and verifiable through
  `gh attestation verify --predicate-type https://spdx.dev/Document/v2.3`.

### Changed

- `docs/HELM-DEPLOYMENT.md` (and its French parity) gains an
  Artifact Hub section, an SBOM verification subsection, and an
  OCI-based `gh attestation verify oci://...` recipe alongside the
  existing tarball-based one.

## [0.1.2]

### Fixed

- SLSA build provenance is now reliably attached to each published
  chart release via `actions/attest-build-provenance`, replacing the
  previous `slsa-framework/slsa-github-generator` reusable workflow
  whose draft-release integration diverged onto ephemeral
  `untagged-*` drafts under the `helm-release.yml` release flow. The
  provenance is now queryable via `gh attestation verify` without
  requiring a separate `.intoto.jsonl` asset on the GitHub Release.
  Cosign signatures on the OCI artifact are unchanged.

### Changed

- `scripts/check-chart-version-bumped.sh` now also requires that
  `charts/perf-sentinel/CHANGELOG.md` contain a matching
  `## [NEW_VERSION]` section on HEAD that was not present on the PR
  base. A PR that bumps the chart version without a corresponding
  changelog entry now fails CI rather than merging silently.

## [0.1.1]

### Fixed

- `helm test` no longer races with CoreDNS warm-up on a freshly started
  cluster. The test Job's wget now retries up to 5 times over 15 seconds
  instead of giving up on the first `bad address` error when the Service
  DNS record has not yet propagated. Observed against minikube when
  chaining `minikube start + helm install + helm test` back to back.

## [0.1.0-rc.1]

First release candidate for the 0.1.0 chart. Chart content is identical
to the upcoming 0.1.0. The RC exists to dry-run the release pipeline:
OCI push to `ghcr.io/robintra/charts/perf-sentinel`, Cosign keyless
signing via the GitHub OIDC token, SLSA level 3 provenance on the
tarball, draft GitHub Release with both the `.tgz` and the
`.intoto.jsonl` as assets.

Promote to 0.1.0 once the RC's OCI artifact verifies clean via
`cosign verify` and `slsa-verifier verify-artifact`.

## [0.1.0]

Initial release of the perf-sentinel Helm chart.

### Added

- Helm chart deployable as Deployment (default), DaemonSet or
  StatefulSet via `workload.kind`.
- ConfigMap-backed `.perf-sentinel.toml` with rolling update on
  content change via `checksum/config` pod annotation.
- ClusterIP Service exposing OTLP gRPC (4317) and OTLP HTTP (4318).
- Optional ServiceMonitor for Prometheus Operator users
  (`serviceMonitor.enabled`).
- Optional NetworkPolicy (`networkPolicy.enabled`), fail-closed by
  default when enabled.
- Liveness and readiness probes wired to the lock-free `/health`
  endpoint.
- Extension hooks: `extraEnv`, `extraEnvFrom`, `extraVolumes`,
  `extraVolumeMounts`, `extraArgs`.
- Values schema (`values.schema.json`) validating the `workload.kind`
  enum and shape of the main keys.
