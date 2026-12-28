<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/.github/main/profile/assets/inr-logo-horizontal-blanc.svg">
    <img src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/.github/main/profile/assets/inr-logo-horizontal-couleur.svg" alt="Institut du Numérique Responsable" width="300">
  </picture>
</p>

🇫🇷 [Lire en français](README-FR.md)

🌐 **To discover Perf Sentinel, we recommend the website over this README:** [perf-sentinel.dev](https://perf-sentinel.dev), with a live demo, a [guide](https://perf-sentinel.dev/guide), an [animated synoptic](https://perf-sentinel.dev/synoptique/?lang=en) and the [documentation](https://perf-sentinel.dev/docs/).

<p align="center">
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2FInstitut-du-Numerique-Responsable%2Fperf-sentinel%2Fmain%2FCargo.toml&query=%24.workspace.package.rust-version&suffix=%20stable&label=rust%202024&color=D34516&logo=rust" alt="Rust" /></a>
    <a href="https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/actions/workflows/ci.yml"><img src="https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
    <a href="https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/actions/workflows/security-audit.yml"><img src="https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/actions/workflows/security-audit.yml/badge.svg" alt="Security Audit" /></a>
    <a href="https://sonarcloud.io/summary/overall?id=robintrassard_perf-sentinel"><img src="https://sonarcloud.io/api/project_badges/measure?project=robintrassard_perf-sentinel&metric=coverage" alt="Coverage" /></a>
    <a href="https://sonarcloud.io/summary/overall?id=robintrassard_perf-sentinel"><img src="https://sonarcloud.io/api/project_badges/measure?project=robintrassard_perf-sentinel&metric=alert_status" alt="Quality Gate" /></a>
    <a href="https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/actions/workflows/release.yml"><img src="https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/actions/workflows/release.yml/badge.svg" alt="Release" /></a>
    <a href="https://crates.io/crates/perf-sentinel"><img src="https://img.shields.io/crates/v/perf-sentinel?logo=rust&label=crates.io&color=D34516" alt="crates.io" /></a>
    <a href="https://docs.rs/perf-sentinel-core"><img src="https://img.shields.io/badge/docs.rs-perf--sentinel--core-66c2a5?logo=docsdotrs&logoColor=white" alt="docs.rs" /></a>
    <a href="https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/pkgs/container/perf-sentinel"><img src="https://img.shields.io/badge/ghcr.io-perf--sentinel-2496ED?logo=docker&logoColor=white" alt="Container image" /></a>
    <a href="https://hub.docker.com/r/robintrassard/perf-sentinel"><img src="https://img.shields.io/badge/docker%20hub-perf--sentinel-2496ED?logo=docker&logoColor=white" alt="Docker Hub" /></a>
    <a href="https://artifacthub.io/packages/helm/perf-sentinel/perf-sentinel"><img src="https://img.shields.io/endpoint?url=https://artifacthub.io/badge/repository/perf-sentinel" alt="Artifact Hub" /></a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/logo/logo-dark-horizontal.svg">
  <img alt="perf-sentinel" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/logo/logo-horizontal.svg">
</picture>

**Self-hosted single binary (23 MB idle, RSS then set by `max_retained_findings`) that detects I/O anti-patterns (N+1, redundant calls, slow SQL/HTTP, fanout) in your services' OpenTelemetry traces and turns that exact I/O into an energy and carbon estimate. Run it as a CI quality gate on captured traces (or for local exploration and post-mortems), or as a long-running OTLP daemon (live dashboard, Prometheus metrics, query API).**

> **Read this first**
> - **Prerequisite:** your services must emit OpenTelemetry traces (SQL queries, outbound HTTP and RPC calls, message publishes), or dd-trace bridged through a Collector, and those spans must carry the query text (`db.statement` / `db.query.text`) and the target URL (`http.url` / `url.full`). Non-SQL datastores (Redis, MongoDB, Elasticsearch) and the consumer side of messaging are skipped. Language-specific setup (Java / C# / Rust / Go / Node.js / Python / Ruby / PHP): [docs/INSTRUMENTATION.md](docs/INSTRUMENTATION.md). Without an OpenTelemetry SDK, teams on Datadog can bridge dd-trace through the OTel Collector `datadogreceiver` instead, see [Coming from Datadog](docs/INTEGRATION.md#coming-from-datadog-dd-trace-no-opentelemetry).
> - **Audit your own tracing first:** spans that lack those attributes are dropped. On OTLP input the report counts them (spans received, spans filtered, and the daemon exports the count on `/metrics`), but a thin or empty report can still mean *no problems found* or *no usable instrumentation*. `perf-sentinel inspect` shows what was extracted from your traces. An empty span tree means those attributes are missing upstream. For what instrumentation quality caps: [Instrumentation quality bounds findings](docs/LIMITATIONS.md#instrumentation-quality-bounds-findings).
> - **What it is *not*:** a full APM, a continuous profiler, or a standalone regulatory carbon accounting platform (yet). See [What Perf Sentinel is not](#what-perf-sentinel-is-not).
> - **Maturity:** beta, pre-1.0. In production with one team since June 2026, on a Kubernetes cluster. The CLI surface, config keys and on-disk formats may still change between releases before 1.0, with breaking changes called out in the [release notes](https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/releases). The JSON output enums are the one part under an explicit stability contract (see [Input and output formats](#input-and-output-formats)).

**Is your stack supported?** See the [technologies page](https://perf-sentinel.dev/technologies): frameworks, databases, brokers, trace sources, clouds, energy probes, grid feeds and CI, with what each one still lacks.

---

## Quick look

HTML dashboard (single offline file):

```bash
perf-sentinel report --input traces.json --output report.html
```

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/dashboard_dark.gif">
  <img alt="dashboard tour" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/dashboard_light.gif">
</picture>

...or, if you prefer your terminal, an interactive TUI to drill down through Analyze, Inspect and Explain in a single session:

```bash
perf-sentinel analyze --tui --input traces.json
```

![all-in-one TUI: Analyze drills into Inspect then Explain, Esc walks back up](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/tui/demo.gif)

For frozen frames you can zoom into panel by panel, jump to [Still frames](#still-frames). The per-command animated demos are collapsed just below.

**Grafana**, when you run the daemon: [`examples/grafana-dashboard.json`](examples/grafana-dashboard.json) over Prometheus `/metrics`, [`examples/grafana-findings-dashboard.json`](examples/grafana-findings-dashboard.json) over the query API through the Infinity plugin. Neither ships in the Helm chart. Import them into the Grafana you already run. A `Compatibility` badge on each says when the daemon feeding it is older than its panels need. French variants of both, with every title and description translated, sit under [`examples/FR/`](examples/FR).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/grafana/overview-dark.png">
  <img alt="Grafana overview dashboard: the Compatibility badge ending the first panel line, I/O rates by service, finding types by severity and the waste ratio gauge" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/grafana/overview.png">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/grafana/energy-dark.png">
  <img alt="Grafana overview dashboard, energy and carbon section: average power and carbon per hour with their avoidable part, and the energy and carbon over the selected range, total and avoidable" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/grafana/energy.png">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/grafana/findings-dark.png">
  <img alt="Grafana findings dashboard: the daemon status line with its Compatibility badge, the findings table naming operation, endpoint and call site, and the cross-service correlations" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/grafana/findings.png">
</picture>

<details>
<summary>More demos (analyze, explain, inspect, monitor, pg-stat, calibrate, disclose)</summary>

Terminal report (`perf-sentinel analyze`):

![analyze terminal report](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/analyze/demo.gif)

Inspect, the standalone four-panel TUI (`perf-sentinel inspect`):

![inspect demo: severity colors and the scrollable detail panel](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/inspect/demo.gif)

Explain a single trace (`perf-sentinel explain --trace-id <id>`):

![explain demo: annotated span tree and trace-level findings](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/explain/demo.gif)

pg_stat_statements hotspots (`perf-sentinel pg-stat`):

![pg-stat demo: SQL ranked by total time, calls and mean latency](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/pg-stat/demo.gif)

Calibrate energy factors (`perf-sentinel calibrate`):

![calibrate demo: per-service factors from measured energy](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/calibrate/demo.gif)

Periodic disclosure preview (`perf-sentinel disclose --tui`):

![disclose preview: calendar stepper, aggregated summary, official-validator verdict](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/disclose/demo.gif)

</details>

## Why Perf Sentinel?

Performance anti-patterns like N+1 queries exist in any application that does I/O, monoliths and microservices alike. In distributed architectures, a single user request cascades across multiple services, each with its own I/O, so the waste only shows up when you look at the whole trace.

Existing tools each solve part of the problem. Hypersistence Utils covers JPA only. Datadog and New Relic are heavy proprietary agents you may not want in every pipeline. Sentry's detectors are solid but tied to its SDK and backend. None of them gives you a protocol-level anti-pattern detector you can self-host. Perf Sentinel runs either as a CI quality gate on captured traces (exit 1 on threshold breach, SARIF for code scanning) or as a long-running OTLP daemon (gRPC + HTTP ingestion, Prometheus `/metrics`, live HTML dashboard, query API, runtime ack workflow) that you place alongside or in front of your existing tracing backend.

Perf Sentinel observes the traces your application already emits (SQL queries, HTTP calls, broker publishes) regardless of language or ORM. It reads the queries that JPA, EF Core or SeaORM generate, with no ORM-specific integration.

Beyond detection, each avoidable I/O is translated into energy then CO₂ on a recognized method (SCI-aligned), which puts a number on the waste and makes it attributable to the code. Current carbon tools estimate a global footprint top-down, from the cloud bill or sector ratios. Perf Sentinel estimates bottom-up, query by query, so each hotspot points at code you can fix.

## What it detects

Twelve finding types, plus cross-trace correlations in daemon mode:

| Pattern          | Trigger                                                                                |
|------------------|----------------------------------------------------------------------------------------|
| N+1 SQL          | Same query template, different params, 5+ times in one trace                           |
| N+1 HTTP         | Same URL template, different params, 5+ times in one trace                             |
| N+1 messaging    | Same destination published to 5+ times in one trace                                    |
| Redundant SQL    | Identical query with identical params, same trace                                      |
| Redundant HTTP   | Identical call with identical params, same trace                                       |
| Slow SQL         | Same query over 500 ms, 3+ times in one trace                                          |
| Slow HTTP        | Same request over 500 ms, 3+ times in one trace                                        |
| Slow messaging   | Same publish over 500 ms, 3+ times in one trace                                        |
| Excessive fanout | One span has more than 20 child calls, parallel or not                                 |
| Chatty service   | More than 15 outbound HTTP calls in one user request                                   |
| Pool saturation  | At least 10 concurrent SQL queries from one service in one trace                       |
| Serialized calls | 3+ sibling I/O calls in sequence, with different templates, that could run in parallel |

Each finding carries: type, severity, normalized template, occurrences, source endpoint, suggestion, source location (when OTel spans carry `code.*` attributes), and GreenOps impact (see below). For per-detector severity rules and tunable thresholds, see [docs/design/04-DETECTION.md](docs/design/04-DETECTION.md).

## Install

```bash
# from crates.io
cargo install perf-sentinel --locked

# or download a prebuilt binary (Linux amd64/arm64, macOS arm64, Windows amd64)
curl -LO https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/releases/latest/download/perf-sentinel-linux-amd64
chmod +x perf-sentinel-linux-amd64 && sudo mv perf-sentinel-linux-amd64 /usr/local/bin/perf-sentinel

# or run via Docker
docker run --rm -p 4317:4317 -p 4318:4318 \
  ghcr.io/institut-du-numerique-responsable/perf-sentinel:latest watch --listen-address 0.0.0.0
```

Linux binaries target musl (fully static, run on any distro and `FROM scratch` images). A Helm chart is available under [`charts/perf-sentinel/`](charts/perf-sentinel/). See [docs/HELM-DEPLOYMENT.md](docs/HELM-DEPLOYMENT.md).

In a CI pipeline, pin an exact version and read the [CHANGELOG](CHANGELOG.md) before each bump: finding identities and quality gate figures can move between versions.

## Quickstart

```bash
# 1. Try the bundled demo (no setup required)
perf-sentinel demo                       # colored terminal report
perf-sentinel demo --tui                 # interactive TUI report
perf-sentinel demo --html demo.html      # HTML dashboard

# 2. Capture traces from your own test suite, no Collector required
perf-sentinel capture --output traces.json -- mvn verify   # or pytest, npm test, go test ./...

# 3. Analyze a captured trace file
perf-sentinel analyze --input traces.json

# 4. Use as a CI quality gate (exits 1 on threshold breach)
perf-sentinel analyze --input traces.json --ci --config .perf-sentinel.toml

# 5. Stream traces from your apps (daemon mode)
perf-sentinel watch
```

`demo --html` fills every dashboard tab (Overview, Findings with inline Explain, Carbon, pg_stat, mysql_stat, Diff and synthesized cross-trace correlations). Live ack/revoke is daemon-only, see `watch` plus `query --daemon <URL> monitor`.

On dd-trace, bridge via the Collector `datadogreceiver`: `watch` for the daemon, a Collector `file` exporter dump for step 3 (`analyze` auto-detects OTLP JSON since 0.9.5), or a Tempo/Jaeger backend with `tempo`/`jaeger-query`. See [Coming from Datadog](docs/INTEGRATION.md#coming-from-datadog-dd-trace-no-opentelemetry).

Minimal `.perf-sentinel.toml` at the repo root:

```toml
[thresholds]
n_plus_one_sql_critical_max = 0    # zero tolerance for N+1 SQL
io_waste_ratio_max = 0.30          # max 30% avoidable I/O

[detection]
n_plus_one_min_occurrences = 5
slow_query_threshold_ms = 500
```

For modular configuration, place numbered fragments such as
`30-green-alumet.toml` in `.perf-sentinel.d/`. They load by their unique
two-digit priority, then `.perf-sentinel.toml` overrides them. Ready-to-copy
GreenOps fragments live in [`examples/`](examples/). See the
[configuration reference](docs/CONFIGURATION.md#configuration-fragments).

Full subcommand reference: `perf-sentinel <cmd> --help`, or [docs/CLI.md](docs/CLI.md).

<details>
<summary>Map of the Perf Sentinel subcommands and the artifacts they consume or produce</summary>

<img alt="CLI commands overview" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/diagrams/svg/cli-commands.svg">

</details>

<details>
<summary>One-liner cheat sheet for the rest of the surface</summary>

```bash
perf-sentinel explain --input traces.json --trace-id abc123        # tree view of one trace
perf-sentinel inspect --input traces.json                          # interactive TUI
perf-sentinel diff --before base.json --after head.json            # PR regression diff
perf-sentinel pg-stat --input pg_stat.csv --traces traces.json     # PostgreSQL hotspots
perf-sentinel mysql-stat --input digests.csv --traces traces.json  # MySQL hotspots
perf-sentinel tempo --endpoint http://tempo:3200 --trace-id <id>   # pull from Grafana Tempo
perf-sentinel jaeger-query --endpoint http://jaeger:16686 --service order-svc
perf-sentinel calibrate --traces traces.json --measured-energy rapl.csv
perf-sentinel completions zsh > ~/.zfunc/_perf-sentinel            # shell completions
perf-sentinel man > perf-sentinel.1                                # man page
perf-sentinel query findings --service order-svc                   # talk to a running daemon
perf-sentinel verify-card card.png                                 # check a share card's signature
perf-sentinel verify-hash --report report.json                     # recompute a disclosure's hash
perf-sentinel login --hub https://hub.example.com                  # sign this terminal in to a Hub
perf-sentinel hub findings --status active                         # findings through the Hub
```

</details>

### With Claude Code

The [Perf Sentinel plugin for Claude Code](https://github.com/Institut-du-Numerique-Responsable/perf-sentinel-claude) adds two skills. `/perf-sentinel:perf-tests` writes performance integration tests for your current change, runs them under Perf Sentinel and can wire the CI step. `/perf-sentinel:prod-findings` reads production findings from the Hub through a CLI signed in with `perf-sentinel login --hub <url>`, ranks them by avoidable I/O and fixes them in small batches, each proved by a non-regression test. Both ask before every change. `prod-findings` needs Python 3, and CLI 0.37.0 with Hub 0.8.6 or later for the volumes.

```
/plugin marketplace add Institut-du-Numerique-Responsable/perf-sentinel-claude
/plugin install perf-sentinel@perf-sentinel
```

## Hub, optional but recommended

A `watch` daemon holds its findings in memory. The ring buffer forgets, and `/api/findings` pages through it 1,000 rows at a time. That covers the current state but not the history. [PerfSentinelHub](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub) is a separate service that collects from every daemon and records when each finding was first seen, which the daemons cannot reconstruct.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher_dark.gif">
  <img alt="the Hub launcher: pick a source, shape a run, read the fleet" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher_light.gif">
</picture>

<details>
<summary>What it adds on top of a daemon</summary>

- **A durable timeline.** `first_seen` per signature, kept 180 days by default, so "this regressed last Tuesday" survives a restart.
- **History in Grafana.** A `History (Hub)` row on the findings dashboard and an `Ack` link on every finding, see [docs/HELM-DEPLOYMENT.md](docs/HELM-DEPLOYMENT.md).
- **Push, with poll as a fallback.** Daemons with `[daemon.hub_export]` push findings, incidents, correlations and daily detection counts, and the Hub polls them back.
- **Incidents and correlations, kept.** Each opens an analysis on its window, see [incidents](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/LAUNCHER.md#the-incidents-screen) and [correlations](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/LAUNCHER.md#the-correlations-screen).
- **Analyses from a browser.** Against a daemon, Tempo or Jaeger, rendered as the dashboard `report` builds, in English or French with a built-in guide.
- **A review recap.** What to fix first, what moved and what the teams did, by day, week or month, in an Engineering and a Management view, written without a language model and sent by webhook or e-mail, see [the recap screen](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/LAUNCHER.md#the-recap-screen).
- **Follow-up of fixes.** An owner and a status per finding, an optional Jira link, and a fix marked done is confirmed only once the pattern has clearly stopped against the week before.
- **Share cards.** A closed period's measured result as an image or a PDF, figures rounded toward the safe side (a low bound down, a high bound up, to two significant digits), CO2 as a range with an everyday equivalent, signed with Ed25519 and checked at [perf-sentinel.dev/verifier](https://perf-sentinel.dev/verifier), see [docs/SHARE-CARD.md](docs/SHARE-CARD.md).
- **Periodic disclosures.** The report `perf-sentinel disclose` builds, its hash checked, its PDF/A-3b kept and shared by links that expire within 30 days, see [the disclosures screen](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/LAUNCHER.md#the-disclosures-screen).
- **Access control, off by default.** OAuth2 single sign-on, projects, roles and grants per team, read-only machine tokens, see [AUTHENTICATION.md](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/AUTHENTICATION.md) and [ACCESS-CONTROL.md](https://github.com/Institut-du-Numerique-Responsable/PerfSentinelHub/blob/main/docs/ACCESS-CONTROL.md).
- **One read API for tooling.** `/api/findings` for IDE plugins and CI jobs, and `perf-sentinel login` then `perf-sentinel hub` from a terminal, see [docs/CLI.md](docs/CLI.md#hub-login-logout-hub).

</details>

It never replaces this engine. Every analysis, PDF and card runs this binary as a subprocess, and every daemon is read over its own query API. The Hub's records never live in Perf Sentinel, and a daemon knows a Hub exists only once `[daemon.hub_export]` points it there.

<details>
<summary>The Hub's screens</summary>

Starting a run against a trace backend, which is the form that takes a service, a window and a trace cap. A daemon source takes no parameters at all:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-new-dark.png">
  <img alt="run an analysis: sources grouped by kind, the full backend form" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-new.png">
</picture>

Fleet health, one row per source, unfolded onto the gauges and tuning hints a daemon publishes about itself:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-sources-dark.png">
  <img alt="fleet health: daemons and trace backends, one row unfolded" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-sources.png">
</picture>

Recent runs, in the states they ended in:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-recent-dark.png">
  <img alt="recent analyses in mixed terminal states" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-recent.png">
</picture>

One run, with the quality gate leading its result strip:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-run-dark.png">
  <img alt="a single run: event log, result strip and request parameters" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-run.png">
</picture>

The rendered dashboard, served from the Hub's own origin:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-report-dark.png">
  <img alt="the engine's HTML dashboard embedded in the Hub" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-report.png">
</picture>

The incidents the daemons recorded, one row unfolded on the findings it froze:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-incidents-dark.png">
  <img alt="the incidents screen, one row unfolded on its frozen findings" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-incidents.png">
</picture>

The recap of a week, the findings to fix first leading:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-recap-dark.png">
  <img alt="the recap screen: the period, four tiles, then the findings to fix first with their trend and their action" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-recap.png">
</picture>

A share card made from a closed period, previewed before download:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-card-dark.png">
  <img alt="the card section: what to tell, the closed period and what it holds, the card's language and format, then the preview with the attachment check" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-card.png">
</picture>

The periodic disclosures a scheduled job published, newest period first:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-disclosures-dark.png">
  <img alt="the disclosures screen: the rail of quarters, then one card per disclosure, one of them withdrawn" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-disclosures.png">
</picture>

What a signed-in member reaches once access control is on:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-access-dark.png">
  <img alt="the access page of a member of two team groups, with their terminal token" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/PerfSentinelHub/main/docs/img/hub/launcher-access.png">
</picture>

</details>

## Input and output formats

<details>
<summary><b>Input formats</b></summary>

- **Trace files** (auto-detected): native Perf Sentinel JSON, OTLP JSON (single object or Collector `file` exporter NDJSON), Jaeger JSON export, Zipkin JSON v2. No `--format` flag needed. The shape is sniffed from the first bytes. Passed via `--input` on `analyze`, `diff`, `explain`, `inspect`, `report`, `calibrate` (or read from stdin by `analyze`). See [docs/INTEGRATION.md#ingestion-formats](docs/INTEGRATION.md#ingestion-formats).
- **OTLP live**: gRPC on `:4317` and HTTP on `:4318`, ingested by the `watch` daemon from your OTel Collector or SDK. See [docs/INTEGRATION.md](docs/INTEGRATION.md).
- **Datadog / dd-trace** (no OpenTelemetry SDK): bridge dd-trace traffic through an OTel Collector running the `datadogreceiver`, which re-exports OTLP to the `watch` daemon, to a `file` exporter dump readable by `analyze --input`, or to a Tempo or Jaeger backend for the `tempo`/`jaeger-query` pull paths below. Perf Sentinel reads the SQL from the Datadog resource natively, no application change. See [docs/INTEGRATION.md#coming-from-datadog-dd-trace-no-opentelemetry](docs/INTEGRATION.md#coming-from-datadog-dd-trace-no-opentelemetry).
- **Grafana Tempo**: pull traces straight from a Tempo backend with `perf-sentinel tempo`. See [docs/INTEGRATION.md#tempo-integration](docs/INTEGRATION.md#tempo-integration).
- **Jaeger Query API**: pull from Jaeger upstream or Victoria Traces with `perf-sentinel jaeger-query`. On Jaeger 2.21 and later, which removed the v1 search, the service search goes through the v3 API. See [docs/INTEGRATION.md#jaeger-query-api-integration-jaeger-and-victoria-traces](docs/INTEGRATION.md#jaeger-query-api-integration-jaeger-and-victoria-traces).
- **`pg_stat_statements`**: rank PostgreSQL hotspots from the catalog view with `perf-sentinel pg-stat`. See [docs/INTEGRATION.md](docs/INTEGRATION.md).
- **MySQL Performance Schema**: rank MySQL hotspots from an `events_statements_summary_by_digest` export with `perf-sentinel mysql-stat` (timer columns convert from picoseconds to milliseconds). Export with `mysqlsh --result-format=csv` or any client CSV/JSON export. `SELECT ... INTO OUTFILE` produces unsupported TSV. See [docs/INTEGRATION.md](docs/INTEGRATION.md).

</details>

<details>
<summary><b>Output formats</b></summary>

- **`text`** (default): severity-grouped colored terminal output. Available on `analyze`, `tempo`, `jaeger-query`, `diff`, `pg-stat`, `mysql-stat`, `query`, `explain`, `ack`, `hub`.
- **`json`**: structured report. Available on `analyze`, `tempo`, `jaeger-query`, `diff`, `pg-stat`, `mysql-stat`, `query`, `explain`, `ack`, `hub`. On `tempo` and `jaeger-query` the JSON also carries the findings' masked span trees, so a later `report --input` draws them. Full schema in [docs/SCHEMA.md](docs/SCHEMA.md), example fixtures in [docs/schemas/examples/](docs/schemas/examples/).
- **`sarif`** (SARIF v2.1.0): GitHub/GitLab code scanning with inline PR annotations via `physicalLocation`. Available on `analyze`, `tempo`, `jaeger-query` and `diff`. See [docs/SARIF.md](docs/SARIF.md).
- **HTML dashboard**: single-file offline report from `perf-sentinel report`, click-through trace trees, dark/light theme, CSV export from Findings / pg_stat / mysql_stat / Diff / Correlations tabs. See [docs/HTML-REPORT.md](docs/HTML-REPORT.md).
- **Interactive TUI**: three keyboard-driven views in one drill-down (Analyze, Inspect, Explain) from `perf-sentinel analyze --tui`, `inspect`, or `explain --tui` (or `query inspect` for live daemon data). See [docs/INSPECT.md](docs/INSPECT.md).
- **Live daemon**: NDJSON findings on stdout, Prometheus `/metrics` with Grafana Exemplars, `/health` probe, HTTP query API. See [docs/METRICS.md](docs/METRICS.md) and [docs/QUERY-API.md](docs/QUERY-API.md).
- **Periodic disclosure (optional)**: hash-verifiable `perf-sentinel-report` JSON from `perf-sentinel disclose`, signable via Sigstore, rendered by `disclose-pdf` as a PDF/A-3b that carries its source files, and checked by `verify-hash`. See [docs/REPORTING.md](docs/REPORTING.md), or [a signed sample explained page by page](https://perf-sentinel.dev/disclosure).
- **Share card (optional)**: a signed PNG, SVG, JPEG XL or PDF carousel from `perf-sentinel card render`, over the `card.json` the Hub builds, with a key from `card keygen`. `perf-sentinel verify-card` checks it. See [docs/SHARE-CARD.md](docs/SHARE-CARD.md).

The JSON `io_intensity_band` / `io_waste_ratio_band` enum values (`healthy` / `moderate` / `high` / `critical`) are stable across versions. The numeric thresholds behind them may evolve. Reference table and rationale in [docs/LIMITATIONS.md#score-interpretation](docs/LIMITATIONS.md#score-interpretation).

</details>

Output is deterministic: the same input yields byte-identical JSON and SARIF (findings are sorted on a stable key, not `HashMap` iteration order), so a CI quality gate gives the same verdict on every run and two identical runs produce no spurious PR diff.

## Deployment

Full setup in [docs/INTEGRATION.md](docs/INTEGRATION.md), CI recipes in [docs/CI.md](docs/CI.md), Prometheus metrics in [docs/METRICS.md](docs/METRICS.md), sidecar example in [`examples/docker-compose-sidecar.yml`](examples/docker-compose-sidecar.yml).

Models: **CI batch** (`analyze --ci` on captured traces, exits 1 on threshold breach), **central collector** (OTel Collector forwards to `watch` daemon, Prometheus metrics and query API), **sidecar** (one daemon per service for isolated debugging). The central collector is a single stateful daemon: horizontal replicas need trace-id-aware load balancing and do not share correlation state, see [Daemon state model](docs/LIMITATIONS.md#daemon-state-model-in-memory-single-process-no-shared-state).

Two behaviours to know before sizing. Upstream trace sampling (head-based vs tail-based) and the daemon's own `[daemon] sampling_rate` both undercount the repetition-based detectors. Under sustained overload, the daemon sheds whole analysis batches rather than blocking ingestion. Every shed batch is counted in the metrics. Details and bounded-queue sizing: [Upstream sampling and detection accuracy](docs/LIMITATIONS.md#upstream-sampling-and-detection-accuracy), [Sampling in daemon mode](docs/LIMITATIONS.md#sampling-in-daemon-mode) and [Analysis backpressure and load shedding](docs/LIMITATIONS.md#analysis-backpressure-and-load-shedding).

On a shared CI runner, `RAYON_NUM_THREADS` sets how many threads an analysis uses (one per core by default) and `--memory-limit-mib` caps its memory on Linux, see [Threads and memory of a run](docs/CI.md#threads-and-memory-of-a-run).

<details>
<summary><b>Local dev</b></summary>

![Local dev zoom-in: batch on captured trace, local daemon at 127.0.0.1, inspect TUI, report HTML](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel-simulation-lab/main/docs/diagrams/svg/perf-sentinel-local-dev.svg)

</details>

<details>
<summary><b>CI/CD</b></summary>

![CI zoom-in: perf integration tests + analyze --ci quality gate, SARIF for code scanning, optional Tempo / jaeger-query nightly](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel-simulation-lab/main/docs/diagrams/svg/perf-sentinel-CI.svg)

</details>

<details>
<summary><b>Staging</b></summary>

![Staging zoom-in: focus-service pod with sidecar daemon, /api/findings polled by QA / SRE](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel-simulation-lab/main/docs/diagrams/svg/perf-sentinel-staging.svg)

</details>

<details>
<summary><b>Production</b></summary>

![Production zoom-in: centralized daemon ingesting via OTel Collector and direct OTLP, /api/* + /metrics + NDJSON](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel-simulation-lab/main/docs/diagrams/svg/perf-sentinel-production.svg)

</details>

<details>
<summary><b>GreenOps (cross-cutting)</b></summary>

![GreenOps integration: external real-time sources (Scaphandre RAPL kWh on x86, Kepler RAPL kWh per container or process, Redfish BMC watts for bare-metal, Electricity Maps gCO₂/kWh) plus internal cold sources (Cloud SPECpower kWh, embodied carbon gCO₂e/req (judgement default), network transport kWh/GB (Cloud Carbon Footprint and Sustainable Web Design v4 bracket)) feeding Perf Sentinel in batch or daemon mode, emitting energy and carbon alongside traces](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel-simulation-lab/main/docs/diagrams/svg/perf-sentinel-GreenOps.svg)

</details>

<details>
<summary>End-to-end view: how the four environments fit together</summary>

![Global Perf Sentinel integration across local dev, CI, staging and prod](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel-simulation-lab/main/docs/diagrams/svg/global-integration.svg)

</details>

Live operator monitor over a running daemon, for DevOps / SRE, six Tab-cycled tabs (Advisor hints, Energy/carbon mix, Trends charts, Scrapers health, Config, Incidents) via `perf-sentinel query --daemon <URL> monitor`:

![query monitor: six live tabs cycled with Tab over a running daemon](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/monitor/demo.gif)

### Data handling

Perf Sentinel processes traces in place. It makes no silent outbound calls and ships no usage telemetry. Raw span content (literal SQL values, full URLs) lives **in memory only**, inside the streaming window: a 30 s TTL with a 10,000 active-trace LRU cap by default, both tunable under `[daemon]`. The daemon never writes raw spans to disk. Everything it emits (JSON / SARIF / HTML reports, the query API including `/api/explain`, Prometheus metrics, the opt-in per-window NDJSON archive) carries the **normalized template** only. SQL literals become `?`, numeric segments, hex ids and upper-case alphanumeric codes in a path become `{id}`, UUIDs `{uuid}`, the query string is dropped, and the values are reduced to a distinct-params *count*. SQL comments, other path segments and, outside MySQL and MariaDB, text in double quotes stay as they are, see [docs/LIMITATIONS.md](docs/LIMITATIONS.md#sql-tokenizer).

The daemon binds to `127.0.0.1` by default, and the Helm chart binds `0.0.0.0` inside the pod. TLS, CORS and the ack API key are all opt-in. The read-only `GET` endpoints (unless `[daemon] require_read_key = true` puts them behind a key) **and the OTLP ingestion listeners** (gRPC `:4317`, HTTP `:4318`) are unauthenticated and trust their senders, so keep ingestion on a trusted network and put a reverse proxy or network policy in front before exposing anything beyond localhost. Retention and listener knobs in [docs/CONFIGURATION.md](docs/CONFIGURATION.md), API surface in [docs/QUERY-API.md](docs/QUERY-API.md), and a consolidated view for a security review in [docs/SECURITY-OVERVIEW.md](docs/SECURITY-OVERVIEW.md).

## Performance

`perf-sentinel bench` times the analysis pipeline only (`normalize -> correlate -> detect -> score`) on synthetic datasets: these figures are the pure pipeline cost, not an end-to-end or daemon-under-load benchmark. The exact clock scope and dataset construction are folded below the table. Every figure, with a comparison against ClickHouse, is on the [performance page](https://perf-sentinel.dev/performance).

| Dataset (44,043 synthetic events) | Platform       | Pipeline throughput  | p50 / p99 per event |
|-----------------------------------|----------------|----------------------|---------------------|
| Repeated pattern                  | x86 Xeon 8481C | ~576 k events / sec  | 1.72 / 1.88 µs      |
| Repeated pattern                  | Apple M4 Pro   | ~1.23 M events / sec | 0.81 / 0.89 µs      |
| Varied SQL                        | x86 Xeon 8481C | ~640 k events / sec  | 1.54 / 1.69 µs      |
| Varied SQL                        | Apple M4 Pro   | ~1.33 M events / sec | 0.75 / 0.81 µs      |

- **x86**, measured June 2026: GCP c3-standard-8 (Intel Xeon Platinum 8481C @ 2.70 GHz, 8 vCPU), official release 0.8.5 `x86_64-unknown-linux-musl` (mimalloc allocator).
- **M4**, measured 2026-06-08: Mac mini M4 Pro (12 cores, 24 GB unified memory, macOS 26.5.1), official release 0.8.5 `aarch64-apple-darwin` (system allocator), run natively on the host.

With the per-platform native artifacts the M4 Pro sustains about 2.1x the throughput of one 8481C vCPU (2.14x repeated, 2.08x varied). p50 / p99 are per-event latency (one iteration's wall time divided by the event count), over 10 iterations. Reproduce with `perf-sentinel bench --help`. Rust 2024 edition, rustc 1.96.0 stable.

<details>
<summary><b>Bench methodology (clock scope, datasets)</b></summary>

File reads, JSON parsing and ingestion all happen before the clock starts, and each iteration clones its input batch before its own timer starts. These figures come from 0.8.5, whose pipeline ran on one thread. Normalization and per-trace detection run on a rayon pool since 0.56.0, sized to the available cores, so the throughput grows with the core count, and `RAYON_NUM_THREADS=1` brings back the single-threaded run. Both datasets hold 44,043 synthetic events built by duplicating the demo fixture (`crates/sentinel-cli/src/demo_data.json`), one repeating the same pattern and one with randomized SQL per statement. That isolates pipeline throughput well but does not reflect real production diversity.

</details>

<details>
<summary><b>Same-chip allocator breakdown (native macOS vs Docker musl)</b></summary>

The x86 musl artifact links mimalloc while the macOS arm64 artifact uses the system allocator, so the cross-platform binaries differ by allocator as well as by ISA. To isolate that, the musl + mimalloc release (the `linux/arm64` artifact) was also benched on the same M4 Pro inside a Docker `linux/arm64` container, over the same datasets:

| Build on the same M4 Pro             | Repeated pattern     | Varied SQL           |
|--------------------------------------|----------------------|----------------------|
| Native macOS arm64, system allocator | ~1.23 M events / sec | ~1.33 M events / sec |
| Docker linux/arm64, musl + mimalloc  | ~1.39 M events / sec | ~1.51 M events / sec |

Same chip, same datasets: the musl + mimalloc build runs about 13% faster than the native macOS allocator, which confirms the allocator as the main reason the Docker numbers run higher. Compared like for like (both musl + mimalloc), the M4 Pro is then about 2.4x the x86 8481C (2.41x repeated, 2.36x varied).

</details>

<details>
<summary><b>Memory: lab idle vs a production daemon</b></summary>

`bench` also prints `rss_peak_bytes`, but that value includes the input copies the harness holds (two copies of the 44,043 events since 0.8.7, one per iteration on the 0.8.5 runs above), so it is not the daemon's memory footprint. It is also not comparable across operating systems: `rss_peak_bytes` reads the current RSS from `/proc` on Linux but the peak RSS via `getrusage` on macOS.

Separately, the long-running daemon's memory was profiled on the same M4 Pro using the musl + mimalloc build inside a Docker Desktop `linux/arm64` VM (15.6 GB). On 0.56.0 it idles at **~23 MB** of process RSS (`docker stats` reports ~15 MB), and peaks at **~0.42 GB** with the default settings while receiving 1 to 50 million spans.

A production daemon is a different shape, and the idle figure is the wrong one to size a pod from. On a Kubernetes StatefulSet running 0.19.0 with `max_retained_findings = 100000`, `process_resident_memory_bytes` starts near 88 MB, climbs while the ring fills, then holds. Over 7 days it shows a **980 MB median** and a **1.2 GB p90** that is the day-to-day ceiling, with one excursion to 1.8 GB that decayed back over the following day. No restart and no OOM, under a 2 GiB limit with a 1 GiB request. Ingestion throughput did not drive it (30 evt/s median, 520 evt/s p95, 2.1k evt/s peak). The retained findings did, at roughly 3 to 6 KB of RSS each depending on how much evidence a finding carries.

Another production daemon, on 0.44.1 with the default findings retention, 20 times the default finding pairs (`max_tracked_pairs = 200000`) and 3 days of detection history (`[daemon.detections] retained_days = 3`), climbs in steps and peaks at 1.26 GiB: the step at UTC midnight comes from the detection history opening a new day.

Size the pod from `max_retained_findings`: a few hundred MB at the 10000 default, 1 to 2 GB at 100000, and `0` hands the whole store back when the query API is off. Past the defaults, `max_tracked_pairs` and `[daemon.detections]` count too.

</details>

## GreenOps: I/O intensity score (directional)

Every finding carries an **I/O intensity score (IIS)**, total I/O ops for an endpoint divided by invocations, and an **I/O waste ratio** (avoidable ops / total ops). Reducing N+1 queries and redundant calls improves response times *and* energy use.

`co2.total` is reported as the [Software Carbon Intensity v1.0 / ISO/IEC 21031:2024](https://github.com/Green-Software-Foundation/sci) numerator `(E × I) + M`, summed over analyzed traces. Multi-region scoring is automatic when OTel spans carry `cloud.region`. In daemon mode, energy can be refined via measured sources (Alumet or Scaphandre RAPL on x86, Kepler RAPL per container or process, Redfish BMC for chassis power on physical servers) or modelled from CPU% + SPECpower on cloud VMs, and grid intensity pulled live from Electricity Maps or from eight grid-operator feeds (RTE éCO2mix, NESO, Fingrid, Energinet, REE e·sios, Open Electricity, MAVIR, em6).

No infrastructure prerequisite: the I/O proxy model and the embedded grid tables produce estimates from the first trace, measured sources refine them where the infrastructure allows. When several sources cover one service, the most precise wins, per service.

| Your infrastructure                                                 | Energy refinement                                                                    | Precision                                               |
|---------------------------------------------------------------------|--------------------------------------------------------------------------------------|---------------------------------------------------------|
| Any, zero setup                                                     | I/O proxy model (default)                                                            | directional, energy bounds ×/÷10                        |
| Cloud VMs (AWS, GCP, Azure)                                         | Cloud SPECpower (CPU% + instance type)                                               | energy bounds ×/÷2                                      |
| Linux x86 hosts with RAPL, on Kubernetes or not                     | Kepler (RAPL, per container or process)                                              | energy bounds ÷1.5 to ×3.5, CPU package only by default |
| Bare metal x86 (incl. AWS `*.metal`, OVH, Hetzner, Scaleway)        | Alumet (recommended) or Scaphandre (RAPL)                                            | energy bounds ÷1.5 to ×3.5, highest tier                |
| Physical servers with a reachable BMC                               | Redfish (chassis power read from the BMC)                                            | energy bounds ×/÷1.5, node-level, periphery included    |
| Databases and brokers, self-hosted or managed (RDS, Aurora, MSK...) | Alumet on their host, or the declared cluster priced from SPECpower (ceiling or CPU) | host energy, counted in the totals                      |
| Anywhere, on top of any row above                                   | Electricity Maps (real-time grid intensity)                                          | refines the I axis, not E                               |
| FR, GB, FI, DK, ES, AU, HU, NZ, on top of any row above             | Grid operator feeds, free                                                            | refines the I axis, direct emissions                    |

> The carbon side of Perf Sentinel prices the detected I/O with an activity-based methodology: region-hourly grid intensity (embedded profiles from ENTSO-E, EIA and more, or live from Electricity Maps or a grid operator), embodied carbon per request (a judgement default bounded at about ×/÷36, or ×/÷3 on a value you declare, see the [calculator](https://perf-sentinel.dev/calculator)) and Sigstore-signed, hash-verifiable disclosures.
>
> It is suitable as a primary data source for a horizontal carbon accounting platform, or as an internal controlling tool for software-emissions KPIs and RGESN work.
>
> It is **not yet third-party verified**, and does not make a CSRD report or a GHG Protocol inventory by itself. Both cover far more than IT, and CSRD also requires limited assurance by a third party. CO₂ totals carry low and high bounds derived term by term. The operational term spans about ×/÷10 in the default proxy mode, about ×/÷2 with a calibration or cloud SPECpower, under ×/÷2 once a BMC measures the energy (Redfish), and about ÷1.9 to ×3.8 on a RAPL reading (Alumet, Scaphandre, Kepler), whose high side covers the power RAPL does not see. Methodology, sources and bounds: [docs/LIMITATIONS.md#carbon-estimates-accuracy](docs/LIMITATIONS.md#carbon-estimates-accuracy) and [docs/METHODOLOGY.md](docs/METHODOLOGY.md).
>
> For a plain-language walk-through of how counts become kWh and gCO₂ per configured option, see [docs/ENERGY.md](docs/ENERGY.md).

Concrete pairings: pass the I/O counts and per-region energy estimates to Watershed, Sweep, Greenly or Persefoni as activity data, or use Perf Sentinel directly to support RGESN (Référentiel Général d'Écoconception de Services Numériques, Arcep, Arcom and ADEME, 2024) work on software optimization. The detectors relate to some of its 78 criteria, as an interpretive reading and not a compliance claim. How it relates to each framework: [standards page](https://perf-sentinel.dev/standards).

For organisations who still want to publish a *non-regulatory* periodic efficiency disclosure (quarterly/yearly JSON, optional Sigstore signature, a PDF for readers without tools), the optional `perf-sentinel disclose` workflow is documented in [docs/REPORTING.md](docs/REPORTING.md). It stays off the main quickstart path.

## How does it compare?

Perf Sentinel is built to be lightweight, protocol-agnostic, CI/CD-native and carbon-aware. It runs next to a full observability suite and does not replace one. More tools, with sources and drawbacks, are on the [comparison page](https://perf-sentinel.dev/comparison).

| Capability                          | [Hypersistence Optimizer](https://vladmihalcea.com/hypersistence-optimizer/) | [Datadog APM](https://www.datadoghq.com/product/apm/)       | [New Relic APM](https://newrelic.com/platform/application-monitoring) | [Sentry](https://sentry.io/solutions/application-performance-monitoring/) | [Digma](https://digma.ai/) (now JetBrains)       | [Grafana Pyroscope](https://grafana.com/oss/pyroscope/) | [OTJAE](https://github.com/RETIT/opentelemetry-javaagent-extension)                              | **Perf Sentinel**                                                                   |
|-------------------------------------|------------------------------------------------------------------------------|-------------------------------------------------------------|-----------------------------------------------------------------------|---------------------------------------------------------------------------|--------------------------------------------------|---------------------------------------------------------|--------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------|
| N+1 SQL detection                   | JPA only, test-time                                                          | Yes, automatic (APM recommendations)                        | Yes, automatic                                                        | Yes, automatic OOTB                                                       | Yes, IDE-centric (JVM/.NET)                      | No (CPU/memory profiler, not a query analyzer)          | No                                                                                               | Yes, protocol-level, any OTel runtime                                               |
| N+1 HTTP detection                  | No                                                                           | Yes, sequential API calls (APM recommendations)             | Partial, identical calls collapsed in a trace                         | Yes, N+1 API Calls in the browser, Consecutive HTTP on the backend        | Partial                                          | No                                                      | No                                                                                               | Yes                                                                                 |
| Polyglot support                    | Java only                                                                    | Per-language agents                                         | Per-language agents, eBPF or OpenTelemetry                            | Per-SDK, most languages                                                   | JVM + .NET (Rider beta)                          | eBPF host-wide + per-language SDKs                      | JVM (OTel Java agent extension or CDI library)                                                   | Any OTel-instrumented runtime                                                       |
| Cross-service correlation           | No                                                                           | Yes                                                         | Yes                                                                   | Yes                                                                       | Partial (API chatter between services)           | Trace-to-profile via Span Profiles                      | In-JVM only, no cross-service attribution documented                                             | Via trace ID                                                                        |
| Per-span carbon/energy attribution  | No                                                                           | No                                                          | No                                                                    | No                                                                        | No                                               | No                                                      | Resources per span, energy and carbon per transaction, computed in the backend (CCF methodology) | Yes, per span (SCI-aligned, directional)                                            |
| GreenOps scoring (IIS, waste ratio) | No                                                                           | No                                                          | No                                                                    | No                                                                        | No                                               | No                                                      | No                                                                                               | Built-in (directional)                                                              |
| Runtime footprint                   | Library (overhead not published)                                             | Agent per host (~130 MB RSS) + tracer in each service       | In-process agent or eBPF (RSS not published)                          | SDK + backend                                                             | Local (Docker) or Kubernetes backend             | Alloy or SDK + backend (scales with profile volume)     | JVM agent (overhead not published)                                                               | One daemon for the whole fleet, 23 MB idle, RSS then set by `max_retained_findings` |
| Native CI/CD quality gate           | Manual test assertions                                                       | PR and deployment gates, none on N+1                        | Deployment gate on alerts (experimental), none on N+1                 | Checks on app size and snapshots, none on N+1                             | GitHub Action (beta, no update since April 2025) | No                                                      | No                                                                                               | Yes (exit 1 on threshold breach)                                                    |
| License                             | Commercial (Optimizer)                                                       | Proprietary SaaS                                            | Proprietary SaaS                                                      | FSL (converts to Apache-2 after 2y)                                       | Freemium, proprietary (plugin deprecated)        | AGPL-3.0                                                | Apache-2.0                                                                                       | AGPL-3.0                                                                            |
| Pricing / self-hostable             | Yearly subscription                                                          | Usage-based SaaS (no self-host, own-cloud storage for logs) | Usage-based SaaS (no self-host)                                       | Free tier + SaaS plans, self-hostable                                     | Self-hostable, license key for a central install | Free, fully self-hostable                               | Free, fully self-hostable                                                                        | Free, fully self-hostable                                                           |

The Datadog figure is the one Datadog publishes for its Agent 7.34 on a c5.xlarge instance ([Agent overhead](https://docs.datadoghq.com/agent/)), excluding the tracer loaded in each service. New Relic publishes no RSS figure for its APM agents, and Grafana sizes Alloy by profile volume ([resource usage](https://grafana.com/docs/alloy/latest/set-up/estimate-resource-usage/)). The Perf Sentinel figure likewise excludes the OpenTelemetry instrumentation it reads. Actual overhead depends on instrumentation scope.

### What Perf Sentinel is not

- **Not a full APM replacement.** No RUM, no log aggregation, no distributed profiling. It does render dashboards of its own (a self-contained HTML report, a trace-browsing TUI and a live operator TUI, plus a Grafana dashboard over `/metrics`), but it has no alerting UI. Alerting is delegated to Prometheus and Alertmanager, with operational rules shipped in the Helm chart. If you need the rest, Datadog, New Relic and Sentry remain the right tools.
- **Not a continuous profiler.** It observes I/O patterns at the protocol level and does not sample on-CPU time, allocations or stack traces. For flame graphs and language-aware CPU/memory profiling, [Grafana Pyroscope](https://grafana.com/oss/pyroscope/) is the open-source counterpart and pairs well. Pyroscope shows where compute time goes, and Perf Sentinel shows which I/O patterns drive that time.
- **Not a monitoring platform.** Daemon mode does analyze live and serves findings, metrics and correlations over HTTP, but it retains a bounded ring of recent findings (10,000 by default) rather than a queryable history, which the [Hub](#hub-optional-but-recommended) adds. It neither builds custom dashboards nor routes alerts. Its main use remains CI quality gates and post-hoc trace analysis.
- **Not a standalone regulatory carbon accounting platform.** A CSRD report requires limited assurance by a third party and, like a GHG Protocol inventory, covers far more than IT. Exact scope, pairings (Watershed, Sweep, Greenly, Persefoni) and the RGESN case: see [GreenOps](#greenops-io-intensity-score-directional).
- **Not a replacement for measured energy.** The I/O-to-energy model is a directional estimate, not a measurement. For more accurate measured power, plug in Alumet (x86 RAPL, top of the precedence chain), Scaphandre (x86 RAPL), Kepler (RAPL, Kubernetes-native) or Redfish (chassis power from the BMC of a physical server), all four supported as inputs, or use cloud provider energy APIs. For what software-only attribution can and cannot cover on a typical server, see [docs/LIMITATIONS.md § What software-only attribution covers](docs/LIMITATIONS.md#what-software-only-attribution-covers).
- **Not zero-config.** Protocol-level detection requires OTel instrumentation in your apps. If your stack does not emit traces, Perf Sentinel has nothing to analyze.
- **Not an IDE plugin.** Perf Sentinel itself runs in CI and as a daemon, not inside the editor. A first-party JetBrains plugin is in development: it reads findings from a running daemon and navigates to the code they point at, and it will be announced here once published. From Claude Code, the plugin in [With Claude Code](#with-claude-code) drives the CLI.

## Acknowledging known findings

Drop `.perf-sentinel-acknowledgments.toml` at your repo root to suppress findings the team has accepted. They are filtered from `analyze` / `report` / `inspect` / `diff` and do not count toward the quality gate. An ack can say why: false positive, intentional or other ([ack kinds](docs/ACKNOWLEDGMENTS.md#ack-kinds)). Runtime acks against a live daemon are exposed via the `ack` CLI, the live HTML dashboard, and the TUI. Full reference: [docs/ACKNOWLEDGMENTS.md](docs/ACKNOWLEDGMENTS.md) and [docs/ACK-WORKFLOW.md](docs/ACK-WORKFLOW.md).

## Still frames

The [Quick look](#quick-look) GIFs as still images, to zoom in on one panel at a time.

<details>
<summary>Still frames (TUI, analyze, explain, inspect, pg-stat, calibrate, disclose, report)</summary>

**Configuration** (`.perf-sentinel.toml`):

![config](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/analyze/config.png)

**All-in-one TUI** (`perf-sentinel analyze --tui`). One session drills down Analyze, Inspect and Explain via Enter, Esc walks back up, the tab bar tracks the active view:

![Analyze view: the GreenOps summary dashboard under the view tab bar](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/tui/analyze.png)

![Inspect view: the four-panel browser, traces, findings, correlations and detail](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/tui/inspect.png)

![Explain view: a trace's full-screen annotated span tree](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/tui/explain.png)

**Analysis report** (`perf-sentinel analyze`) page by page, with a small overlap so every finding appears fully on at least one page:

![page 1: N+1 SQL, N+1 HTTP, redundant SQL](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/analyze/report-1.png)

![page 2: redundant HTTP, slow SQL, slow HTTP](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/analyze/report-2.png)

![page 3: excessive fanout, chatty service, pool saturation](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/analyze/report-3.png)

![page 4: serialized calls, GreenOps summary, quality gate](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/analyze/report-4.png)

**Explain mode** (`perf-sentinel explain --trace-id <id>`). Span-anchored findings (N+1, redundant, slow, fanout) are rendered inline next to the offending spans. Trace-level findings (chatty service, pool saturation, serialized calls) are surfaced in a dedicated header above the tree:

![explain tree view with excessive fanout annotation on the parent span](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/explain/tree.png)

![explain trace-level header with chatty service warning](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/explain/trace-level.png)

**Inspect mode** (`perf-sentinel inspect`). The findings panel header colors findings by severity. Below are four frames walking the demo fixture across the three severity levels, including a detail-panel view with its scroll feature:

![inspect TUI, initial view: the highest-impact trace first, N+1 SQL critical (red) with 10 occurrences and a batch suggestion](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/inspect/main.png)

![inspect TUI, detail panel active: top of the excessive fanout span tree](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/inspect/detail.png)

![inspect TUI, detail panel scrolled down: bottom half of the fanout tree](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/inspect/detail-scrolled.png)

![inspect TUI, redundant HTTP info (cyan): 3 identical token validations](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/inspect/info.png)

`inspect --input` also auto-detects a pre-computed Report JSON (e.g. a daemon snapshot from `/api/export/report`, or `tempo`/`jaeger-query --format json`). Findings and Correlations panels light up fully, and the Detail panel draws the masked span trees the report carries, stubbing only a trace whose spans the input does not hold:

![inspect TUI, Report-mode input: 4 panels with cross-trace correlations and the span tree the report carries](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/inspect/report-mode.png)

**Live operator monitor** (`perf-sentinel query --daemon <URL> monitor`). Read-only, daemon-backed, six Tab-cycled tabs (the Incidents tab alone takes an API key, the read-only one suffices). The data it surfaces (config hints, source provenance, per-region intensities) is categorical and high-cardinality, so the bounded-label rule keeps it off Prometheus `/metrics`:

![Advisor tab: the daemon's settings-advisor hints, here a trace window nearing its cap](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/monitor/advisor.png)

![Energy tab: the effective energy/carbon mix per service and per region, cold vs hot intensity sources](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/monitor/energy.png)

![Trends tab: energy and carbon curves over the poll history, runtime gauges as a share of their caps under the advisor threshold](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/monitor/trends.png)

![Scrapers tab: live health of the energy backends from /api/energy](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/monitor/scrapers.png)

**pg-stat mode** (`perf-sentinel pg-stat --input <pg_stat_statements.csv>`): ranks SQL queries by total execution time, by call count, by mean latency. Cross-reference with your traces via `--traces` to spot queries that dominate the DB without showing up in instrumentation. The MySQL twin is `perf-sentinel mysql-stat --input <digests.csv>` over `performance_schema.events_statements_summary_by_digest` (fourth ranking: rows examined). Digests longer than `performance_schema_max_digest_length` (default 1024) arrive truncated and silently miss the trace cross-reference. Raise the setting for long queries:

![pg-stat: top hotspots by total time, calls and mean latency](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/pg-stat/hotspots.png)

**Calibrate mode** (`perf-sentinel calibrate --traces <traces.json> --measured-energy <energy.csv>`):

![calibrate input: CSV with per-service power readings](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/calibrate/csv.png)

![calibrate run: warnings and per-service factors printed](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/calibrate/run.png)

![calibrate output: generated TOML with calibration factors](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/calibrate/output.png)

**Disclose preview** (`perf-sentinel disclose --tui`). A read-only preview of the periodic disclosure: a calendar stepper over the period, live intent and confidentiality toggles, and the equivalent command to copy. It never writes or hashes a report:

![disclose preview, month view: settings header, aggregated summary, equivalent command](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/disclose/preview.png)

![disclose preview, quarter view: the g stepper widens the period to the whole quarter](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/disclose/quarter.png)

![disclose preview, official intent: the validator reports why the report is not yet publishable](https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/disclose/official.png)

**Report dashboard** (`perf-sentinel report`), one still per tab. Each `<picture>` serves the dark variant when your browser advertises `prefers-color-scheme: dark`:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/findings-dark.png">
  <img alt="report dashboard: Findings narrowed by the Warning severity and the Service menu" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/findings.png">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/explain-dark.png">
  <img alt="report dashboard: Explain trace tree with five highlighted N+1 SELECTs and a Java JPA suggested fix" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/explain.png">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/pg-stat-dark.png">
  <img alt="report dashboard: pg_stat Calls ranking, 15 rows" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/pg-stat.png">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/diff-dark.png">
  <img alt="report dashboard: Diff tab, one new finding flagged as a regression" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/diff.png">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/correlations-dark.png">
  <img alt="report dashboard: Correlations tab, three cross-trace pairs with lift, q-value and median lag" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/correlations.png">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/greenops-dark.png">
  <img alt="report dashboard: GreenOps tab with multi-region CO₂ breakdown across eu-west-3, us-east-1 and eu-central-1" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/greenops.png">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/cheatsheet-dark.png">
  <img alt="report dashboard: cheatsheet modal listing the full keyboard shortcut table" src="https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/img/report/cheatsheet.png">
</picture>

</details>

## Documentation

| Topic                                        | Document                                                                               |
|----------------------------------------------|----------------------------------------------------------------------------------------|
| Table of contents                            | [docs](docs/00-INDEX.md)                                                               |
| CLI subcommand reference                     | [docs/CLI.md](docs/CLI.md)                                                             |
| Architecture and pipeline                    | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)                                           |
| Integration topologies (CI / prod / sidecar) | [docs/INTEGRATION.md](docs/INTEGRATION.md)                                             |
| OTel instrumentation per language            | [docs/INSTRUMENTATION.md](docs/INSTRUMENTATION.md)                                     |
| CI recipes and PR regression diff            | [docs/CI.md](docs/CI.md)                                                               |
| Full configuration reference                 | [docs/CONFIGURATION.md](docs/CONFIGURATION.md)                                         |
| JSON report schema                           | [docs/SCHEMA.md](docs/SCHEMA.md)                                                       |
| SARIF output                                 | [docs/SARIF.md](docs/SARIF.md)                                                         |
| HTML dashboard                               | [docs/HTML-REPORT.md](docs/HTML-REPORT.md)                                             |
| Interactive TUI                              | [docs/INSPECT.md](docs/INSPECT.md)                                                     |
| Daemon HTTP query API                        | [docs/QUERY-API.md](docs/QUERY-API.md)                                                 |
| Prometheus metrics                           | [docs/METRICS.md](docs/METRICS.md)                                                     |
| Acknowledgments workflow                     | [docs/ACKNOWLEDGMENTS.md](docs/ACKNOWLEDGMENTS.md)                                     |
| Energy and carbon, in plain language         | [docs/ENERGY.md](docs/ENERGY.md)                                                       |
| GreenOps methodology and limitations         | [docs/METHODOLOGY.md](docs/METHODOLOGY.md), [docs/LIMITATIONS.md](docs/LIMITATIONS.md) |
| Scientific sources                           | [docs/SOURCES.md](docs/SOURCES.md)                                                     |
| Periodic efficiency disclosures (optional)   | [docs/REPORTING.md](docs/REPORTING.md)                                                 |
| Share cards (signed, optional)               | [docs/SHARE-CARD.md](docs/SHARE-CARD.md)                                               |
| Helm deployment                              | [docs/HELM-DEPLOYMENT.md](docs/HELM-DEPLOYMENT.md)                                     |
| Operational runbook                          | [docs/RUNBOOK.md](docs/RUNBOOK.md)                                                     |
| Supply-chain provenance (SLSA, Sigstore)     | [docs/SUPPLY-CHAIN.md](docs/SUPPLY-CHAIN.md)                                           |
| Security review overview                     | [docs/SECURITY-OVERVIEW.md](docs/SECURITY-OVERVIEW.md)                                 |
| Design notes (deep dive)                     | [docs/design/](docs/design/00-INDEX.md)                                                |

## Supply chain

Every GitHub Action is pinned to a 40-character commit SHA, the production image is `FROM scratch`, `Cargo.lock` is committed and audited daily by `cargo audit`, and workflow `GITHUB_TOKEN` permissions default to `contents: read`. Dependabot opens weekly grouped PRs. Release tags are signed. Release binaries ship SLSA build provenance (Build Level 2, GitHub attestations, Sigstore + Rekor) and embedded `cargo-auditable` dependency data (`cargo audit bin`), and every release ships an SPDX SBOM attested under the SPDX predicate. Full policy and verification commands: [docs/SUPPLY-CHAIN.md](docs/SUPPLY-CHAIN.md).

## Releasing

Releases follow a documented procedure. The companion repo [perf-sentinel-simulation-lab](https://github.com/Institut-du-Numerique-Responsable/perf-sentinel-simulation-lab/blob/main/docs/SCENARIOS.md) is the mandatory pre-tag release gate: end-to-end scenarios on a local Kubernetes (k3d) cluster, covering nine deployment modes plus CI templates, failure modes and load limits. Each scenario ships a Mermaid diagram, the exact inputs/outputs, and the gotchas hit during validation. Step-by-step in [docs/RELEASE-PROCEDURE.md](docs/RELEASE-PROCEDURE.md).

## Support

Support is best-effort, with no commercial offer and no service-level agreement. Questions, bugs and feature requests go to [GitHub issues](https://github.com/Institut-du-Numerique-Responsable/perf-sentinel/issues), which offer bug and feature templates. Vulnerabilities go through private reporting instead, acknowledged within 72 hours on a best-effort basis, see [SECURITY.md](SECURITY.md). Only the latest minor release receives security fixes. The software comes without warranty and with limited liability (AGPL-3.0, sections 15 and 16).

## License

[GNU Affero General Public License v3.0](LICENSE).

Running Perf Sentinel does not place your own services under the AGPL. It is a standalone process: your applications only send it OpenTelemetry traces over the network (OTLP), which is arm's-length communication, not linking, so it creates no derivative work and imposes no license obligation on your code. The AGPL covers Perf Sentinel's own source. If you modify it and offer the modified version to others over a network, section 13 requires you to make that modified source available to those users. Using the official, unmodified binaries or image carries no such obligation. This is a practical summary, not legal advice. Check with your own counsel if in doubt.

## Credits

Logo and banner by [Gwendoline MEIGNEN](https://www.linkedin.com/in/gwendoline-meignen-b0224873/).
