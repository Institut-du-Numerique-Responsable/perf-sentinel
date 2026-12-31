# Contributing to Perf Sentinel

Thank you for your interest in contributing to Perf Sentinel! This document covers the development setup, coding conventions and how to submit changes.

> **Two-factor authentication (2FA) required.** The INR requires it from all members and collaborators of its repositories, and recommends it to everyone who contributes. Turn it on for your GitHub account: [instructions](https://docs.github.com/en/authentication/securing-your-account-with-two-factor-authentication-2fa/configuring-two-factor-authentication).

## Prerequisites

- **Rust** stable toolchain pinned in `rust-toolchain.toml` (currently 1.101.0, edition 2024)
- **cargo** (comes with Rust)
- Optional: `cargo-llvm-cov` for code coverage

## Development setup

```bash
# Clone the repository
git clone https://github.com/Institut-du-Numerique-Responsable/perf-sentinel.git
cd perf-sentinel

# Build the workspace
cargo build --workspace

# Run all tests
cargo test --workspace

# Run with clippy (must pass with zero warnings)
cargo clippy --workspace --all-targets -- -D warnings

# Check formatting
cargo fmt --all -- --check
```

### Windows notes

`.cargo/config.toml` injects `/STACK:8388608` on windows-msvc because the debug `#[tokio::main]` future overflows the default 1 MiB stack. Leave it in place. Some tests and example binaries have known, pre-existing failures on Windows unrelated to any given change. `cargo check --workspace` is the fast correctness signal there.

### Git hooks

The pre-commit hook runs two checks: gitleaks on staged content for secrets, and `cargo clippy --workspace --features daemon -- -D warnings` when at least one staged file is a `*.rs`. Install once after cloning:

```bash
bash scripts/install-hooks.sh
```

The gitleaks check requires version 8.16+ for the `git --staged` subcommand. Each check is skipped with a warning if its tool is not on PATH (gitleaks not installed, cargo not available), so a fresh checkout never fails `git commit` with a confusing missing-binary error.

Bypass matrix:

| Situation                                   | Command                                         |
|---------------------------------------------|-------------------------------------------------|
| Normal commit                               | `git commit ...` (runs both checks)             |
| WIP commit, clippy noisy on transient state | `SKIP_CLIPPY=1 git commit ...` (keeps gitleaks) |
| Emergency, all checks off                   | `git commit --no-verify` (use sparingly)        |

The clippy check on a Rust-touching commit costs ~5s on a warm cache for modern CPUs, up to ~20s on memory-constrained or slow runners. Commits that only touch docs, CI, or config files skip the clippy step entirely.

If you have set `core.hooksPath` globally to a custom directory (some `dotfiles` setups do), `install-hooks.sh` aborts and prints two ways out. With git 2.54 or later, declare the hook in the repo config (`hook.perf-sentinel.event` and `hook.perf-sentinel.command`), it then runs next to your global hooks. With an older git, point `core.hooksPath` at this repo's `.git/hooks`, your global hooks then stop running in this repo.

CI also runs gitleaks and clippy on every push (`.github/workflows/ci.yml`). The local hook only catches issues earlier. The SonarCloud scan handles cognitive-complexity at threshold 15 on every PR and its quality gate blocks the pipeline (`sonar.qualitygate.wait=true`). The local clippy gate is at threshold 60 (see `clippy.toml` for the rationale).

## Code coverage

```bash
# Install cargo-llvm-cov (once)
cargo install cargo-llvm-cov

# Generate HTML coverage report
cargo llvm-cov --workspace --html --open
```

## Project structure

Perf Sentinel is a Cargo workspace with two crates:

- **sentinel-core** (`crates/sentinel-core/`): library containing all pipeline logic
- **sentinel-cli** (`crates/sentinel-cli/`): binary providing the CLI

The pipeline architecture is: `event -> normalize -> correlate -> detect -> score -> report`. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for details.

## Where to start

Whatever your Rust level, start by running the product, not by reading code:

```bash
cargo run -p perf-sentinel -- demo
cargo run -p perf-sentinel -- analyze --input tests/fixtures/n_plus_one_sql.json
```

Then read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) followed by [docs/design/01-PIPELINE-AND-TYPES.md](docs/design/01-PIPELINE-AND-TYPES.md). That chapter explains the core decision (a pipeline of pure functions, no hexagonal architecture) that shapes every contribution. The [design doc index](docs/design/00-INDEX.md) maps each source file to the chapter explaining its rationale.

### What to contribute, by difficulty

Pick a row by what you want to add or change. The level reflects how many files move and what you need to know, not how useful the change is.

- **Low**: one or two files, no knowledge of the pipeline. The Rust involved, if any, is copying an existing entry.
- **Medium**: several files in one module, with pinned tests to update.
- **High**: crosses modules, or touches a public contract or the carbon methodology. Open an issue first, so the design is agreed before you write code.

| You want to                                                | Where                                                                                      | What you need to know                                          | Level  |
|------------------------------------------------------------|--------------------------------------------------------------------------------------------|----------------------------------------------------------------|--------|
| Report a trace from your stack that Perf Sentinel misreads | An issue with the capture attached, see [docs/INSTRUMENTATION.md](docs/INSTRUMENTATION.md) | Your stack                                                     | Low    |
| Fix or clarify documentation                               | `docs/`, mirrored in `docs/FR/`                                                            | Markdown                                                       | Low    |
| Write advice for a framework already detected              | `detect/suggestions/fixes.rs`                                                              | The framework                                                  | Low    |
| Add a fixture from a real application                      | `tests/fixtures/`, `crates/sentinel-core/tests/e2e.rs`                                     | An instrumented application in that stack                      | Low    |
| Add a CI template                                          | `docs/ci-templates/`, `docs/CI.md`                                                         | The CI system                                                  | Low    |
| Get a new framework detected                               | `detect/suggestions/mod.rs`, `detect/suggestions/fixes.rs`                                 | The OpenTelemetry scope or namespace its instrumentation emits | Medium |
| Get a new language detected                                | Same files                                                                                 | The same, plus its database and HTTP clients                   | Medium |
| Write advice for a message broker                          | Same files (`MessagingSystem`, `MESSAGING_FIXES`)                                          | The batching API of the broker client                          | Medium |
| Add a cloud provider or a region                           | `scripts/refresh-carbon-data.py`, `score/carbon.rs`                                        | A published PUE and the datacenter locations, with sources     | Medium |
| Change the HTML dashboard                                  | `report/html/html_template.html`, `crates/sentinel-cli/tests/browser/`                     | HTML, CSS, JavaScript, Playwright                              | Medium |
| Change the Helm chart                                      | `charts/perf-sentinel/`                                                                    | Helm. Every change bumps the chart version                     | Medium |
| Teach the SQL tokenizer a dialect construct                | `normalize/sql.rs`, `normalize/metamorphic.rs`                                             | Rust, the grammar of the dialect                               | High   |
| Add a database engine                                      | `normalize/sql.rs`, `ingest/mod.rs`                                                        | Rust, the SQL dialect of the engine                            | High   |
| Support a new trace format                                 | `ingest/`, `fuzz/`                                                                         | Rust, the specification of the format                          | High   |
| Add a detector                                             | `detect/`, then every report sink                                                          | Rust, the pipeline. About a dozen files name each finding type | High   |
| Add a grid-operator feed for a country                     | `score/grid_feed/`, `config/`, `report/periodic/`                                          | Rust, the API of the operator and its licence                  | High   |
| Add an energy backend                                      | `score/`, one submodule per backend                                                        | Rust, the export format of the power source                    | High   |
| Change the daemon, the streaming correlator or the TUI     | `daemon/`, `correlate/window.rs`, `crates/sentinel-cli/src/tui/`                           | Rust, async, memory budgets                                    | High   |
| Change a share card or the disclosure schema               | `report/card/`, `report/periodic/`                                                         | Rust. Both are public contracts                                | High   |

Paths that start with `crates/`, `docs/`, `tests/`, `scripts/`, `charts/` or `fuzz/` are relative to the repository root. The others, such as `detect/` or `score/`, are under `crates/sentinel-core/src/`. The Low rows need no Rust beyond a copied entry. The [framework coverage](#framework-coverage) and [cloud provider coverage](#cloud-provider-coverage) sections show what is missing today.

The technologies page shows the same levels. They already live in `site-data/technologies.json`, and a test keeps that file and this table in step.

### New to Rust

The batch pipeline is the approachable half of the codebase: plain ownership, no async, no elaborate trait bounds. A good reading path is `pipeline.rs` (short, wires the stages together), then one detector such as `detect/slow.rs` or `detect/redundant.rs`. Each detector is a small pure function from `Trace` to `Vec<Finding>` with its tests next to the code, so one file gives you a complete pipeline stage. [docs/design/04-DETECTION.md](docs/design/04-DETECTION.md) explains each algorithm.

Leave `daemon/` (async, backpressure), `tui/` (mutable TUI state) and `score/carbon*` (carbon methodology) for later.

Good first contributions: a new fixture plus a test case for an existing detector, or a polyglot N+1 fixture exercising the language-aware `SuggestedFix` table. Both are isolated, well-tested extension points (see the fixtures section below).

### Experienced with Rust

The parts that reward expertise: the hand-written SQL tokenizer (`normalize/sql.rs`, design doc 02), the streaming correlator (`correlate/window.rs`, LRU + TTL ring buffer with a memory budget, doc 03), and the daemon (`daemon/`, tokio, OTLP gRPC + HTTP, sampling, security hardening, doc 06).

Read the conventions below before your first PR: this project rejects speculative abstraction (three duplicated lines beat a premature helper, traits only at the pipeline borders), and the CI gates are strict (`clippy -D warnings`, `cognitive_complexity` denied, bounded Prometheus label sets, no outbound network calls). A PR that introduces an unneeded trait or an unbounded label value will be rejected regardless of code quality.

### Framework coverage

The [technologies page](https://perf-sentinel.dev/technologies#frameworks), built from `site-data/technologies.json`, is the living version of this table, but only this table gives the detail per finding type.

A finding always carries a generic `suggestion` line. It also carries a `suggested_fix` when the trace reveals the framework or at least the language. The table shows what ships today for the SQL and pool findings:

- **specific**: advice written for that framework.
- **generic**: the language-level fallback.
- **none**: no `suggested_fix`, only the generic `suggestion` line.

| Detected framework                                | N+1 SQL  | Redundant SQL | Slow SQL | Pool saturation | Lab     |
|---------------------------------------------------|----------|---------------|----------|-----------------|---------|
| JPA (Spring Data, Hibernate)                      | specific | specific      | specific | generic         | yes     |
| Quarkus                                           | specific | specific      | specific | specific        | yes     |
| Quarkus reactive (Mutiny)                         | specific | specific      | generic  | generic         | yes     |
| WebFlux                                           | generic  | generic       | generic  | generic         | no      |
| Helidon SE, Helidon MP                            | specific | generic       | generic  | generic         | yes     |
| EF Core                                           | specific | specific      | specific | specific        | yes     |
| Django                                            | specific | specific      | specific | generic         | yes     |
| SQLAlchemy                                        | specific | specific      | specific | generic         | yes     |
| Diesel                                            | specific | specific      | specific | generic         | yes     |
| SeaORM                                            | specific | specific      | specific | generic         | yes     |
| GORM                                              | specific | specific      | specific | generic         | no      |
| Prisma                                            | specific | specific      | specific | generic         | yes     |
| Active Record                                     | specific | specific      | specific | generic         | yes     |
| Laravel (Eloquent)                                | specific | specific      | specific | specific        | yes     |
| Doctrine                                          | specific | specific      | specific | generic         | yes     |
| None detected, in Java, Go, Node.js, Ruby or PHP  | generic  | generic       | generic  | generic         | n/a     |
| None detected, in C#, Python or Rust              | none     | none          | generic  | generic         | n/a     |

Reading notes:

- The two **none** cells cover code that talks to the database without a recognized ORM, for example `sqlx`, Dapper, `psycopg` or `asyncpg`.
- WebFlux falls back to the Java generic advice for SQL, which names JDBC helpers and not R2DBC.
- The HTTP, fanout, chatty and serialized findings have a generic entry in every language.
- **Lab** means the [simulation lab](https://github.com/Institut-du-Numerique-Responsable/perf-sentinel-simulation-lab) runs a real application on that stack and checks its findings. The `n_plus_one_sql_*` fixtures in `tests/fixtures/` are hand-written and do not count.

To fill a cell, add an entry to `FIXES` in `detect/suggestions/fixes.rs` and a test in `detect/suggestions/tests.rs`, then update this table and the row's "Dedicated advice" criterion in `site-data/technologies.json` in the same change. Knowing the framework matters more than knowing Rust. A framework or a language that is not in the table needs a detection rule too: see the [extension path](docs/design/04-DETECTION.md#extension-path-for-contributors).

### Cloud provider coverage

The carbon estimate reads three kinds of reference data per cloud provider. All of it ships embedded, each value with its source. The [technologies page](https://perf-sentinel.dev/technologies#clouds) shows which of the three each provider has. Its data lives in `site-data/technologies.json`.

Reading notes:

- The page's "Published PUE" criterion means the fleet figure from the provider's sustainability report. A provider that publishes none gets `GENERIC_PUE` from `score/carbon.rs`.
- A provider the page does not list is configured with a country code such as `fr` or `de`, see [docs/CONFIGURATION.md](docs/CONFIGURATION.md).
- [docs/INSTANCE-TYPES.md](docs/INSTANCE-TYPES.md) explains why OVHcloud and OUTSCALE have no instance power rows.

To add a provider or a region, every value needs a source a reader can check: a sustainability report for the PUE, a public list of datacenter locations for the regions. Regions on a national grid go through `scripts/refresh-carbon-data.py`, the others through `MANUAL_CARBON_ROWS` in `score/carbon.rs`. Update `site-data/technologies.json` in the same change.

### Listing who uses Perf Sentinel

The [references page](https://perf-sentinel.dev/references#figurer) names an organisation only after its request passed the listing check. The request is opened through the `Reference request` issue form. A maintainer then adds the organisation to `site-data/references.json`.

- A team that prefers not to be named sends the same signed proof in private. A maintainer checks it without publishing it, then adds an entry to `teams` in `site-data/technologies.json` and the team id to the `production` list of each row of its stack.
- A maintainer may also add their own team, which they know first-hand.
- Nothing else adds a "used in production" mark.

## Coding conventions

### Language

- All code, comments, doc comments, error messages and CLI output must be in **English**.
- French is used only in `README-FR.md`, `site-data/technologies-fr.json`, the `docs/FR/` mirror, the `examples/FR/` dashboards with the translation table of `scripts/translate-dashboards-fr.py` that generates them, the `FR` wording table of the share cards in `crates/sentinel-core/src/report/card/copy.rs`, and the French diagrams: the `_fr` sources and SVGs under `docs/diagrams/`, with the `FR` label tables of `docs/diagrams/src/build/` that generate them.

### Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org/) format, entirely in **English**:

```
feat: add slow query detection for HTTP calls
fix: correct window computation for cross-midnight traces
docs: add CONFIGURATION.md reference
test: add e2e test for redundant SQL detection
refactor: extract normalization into separate module
```

Keep the message to the subject line: no body, no `Co-Authored-By` or other trailers.

### Architecture

- **Pipeline stages, not hexagonal architecture.** Each stage is a pure function that takes data and returns data.
- **Traits only at borders:** `IngestSource` for input, `ReportSink` for output. No trait abstractions between pipeline stages.
- **No unnecessary abstractions.** If three similar lines of code work, prefer them over a premature abstraction.

### Dependencies

- Do **not** use the `sqlparser` crate, use the existing homemade tokenizer.
- Do **not** vendor `.proto` files, use the `opentelemetry-proto` crate.
- Do **not** make outbound network calls, all data (including carbon intensity tables) must be embedded.

### Generated data files

- `score/carbon_data.rs` and `score/cloud_energy/table_data.rs` carry a `GENERATED FILE` header: never edit them by hand. Regenerate with `python3 scripts/refresh-carbon-data.py` and `python3 scripts/refresh-instance-power.py` (stdlib only, no pip install), then run `cargo fmt -p perf-sentinel-core`. The semiannual `refresh-datasets` workflow runs all of it and opens a PR when upstream data moved.
- The curated companions (`carbon.rs` `MANUAL_CARBON_ROWS`, `table.rs` `MANUAL_INSTANCE_ROWS`) stay hand-maintained. `refresh-instance-power.py` warns when a CCF snapshot starts covering a manual family. The manual carbon rows are subnational grids that the national-only Ember source can never cover.

### Prometheus metrics

- Label values must always come from a **bounded, compile-time-known set** (enum variants, not user-controlled strings). This prevents label cardinality explosions that could crash the metrics endpoint.
- The one sanctioned exception is the `service` label, which comes with a per-run cardinality cap and an overflow counter (`ServiceMeter` on the ingest side, `AnalysisServiceMeter` on the analysis side, overflow folded into `service="_other"` so sums stay exact). A new `service`-labeled metric written from the daemon must go through one of those meters.
- `grouping` (since 0.19.0) is the second sanctioned exception, on the same terms. Its value is the span's first `[detection] grouping_attributes` value, and it goes through its own per-run caps and overflow counters (`CappedPairs` on admitted (service, grouping) pairs in the same two meters, a pair past the cap folding only its grouping into `grouping="_other"`). A family's series count is bounded by the pair cap plus two extra groupings (`_other` and the empty value) per admitted service. The cap counts pairs, so what folds follows services x groupings: 11 services in 20 namespaces is 220 pairs and never folds, 100 services in 10 namespaces is 1000 pairs and folds every pair past the 512th. It is not named `namespace` because Prometheus Operator attaches a `namespace` target label, and the chart's `honorLabels: true` would let the daemon's win and break every namespace filter on the shipped dashboard. A new `grouping`-labeled metric written from the daemon must go through those meters. Any other unbounded label value stays rejected.
- The rule binds the daemon, which owns a long-lived registry. `MetricsState`'s library entry points (`record_batch`, `record_exemplars`) take a caller-supplied `Report` and label it verbatim: a batch run carries a bounded service set and exits, so the cap would buy nothing. An embedder holding one `MetricsState` across an unbounded service stream caps its own input, and the doc comments say so.

## Test strategy

### Unit tests

Each module has its own unit tests in a `#[cfg(test)] mod tests` block. Large modules keep that block in a sibling `tests.rs` file (folder module + `#[cfg(test)] mod tests;` declaration, e.g. `config/`, `score/`, `ingest/otlp/`, `report/html/`). Follow that pattern when a test module grows past a few hundred lines. Tests should cover:

- Happy path with representative input
- Edge cases (empty input, boundary values, malformed data)
- Regression cases for bugs found in the past

### End-to-end tests

Integration tests live in:

- `crates/sentinel-core/tests/e2e.rs`: tests the full pipeline with JSON fixtures
- `crates/sentinel-cli/tests/e2e/`: tests the CLI binary behavior (one test target: `helpers.rs` plus one module per subcommand topic)
- `crates/sentinel-cli/tests/`: three additional flat targets, `cli_ack.rs`, `hash_bake_e2e.rs` and `verify_hash_e2e.rs`

### Fixtures

Test fixtures live in `tests/fixtures/`. Group by purpose:

- **Per-detector**: `n_plus_one_sql.json`, `n_plus_one_http.json`, `slow_queries.json`, `fanout.json`, `mixed.json`, `clean_traces.json`.
- **Polyglot N+1 SQL** (one per ORM, used by the language-aware `SuggestedFix` tests): `n_plus_one_sql_java_jpa.json`, `n_plus_one_sql_java_quarkus.json`, `n_plus_one_sql_java_mutiny_reactive.json`, `n_plus_one_sql_csharp_ef_core.json`, `n_plus_one_sql_rust_diesel.json`, `n_plus_one_sql_php_laravel.json`.
- **End-to-end demo**: `demo.json` (10 findings across all detectors, drives `tapes/demo.tape`), `report_realistic.json` (5 findings, drives `crates/sentinel-cli/tests/browser/` Playwright stills), `report_minimal.json`, `report_three_estimation_states.json`.
- **Synoptic running example**: `running_example.json` (3 traces, 4 findings, the quality gate fails) and its fixed variants, `running_example_n1_fixed.json` (the N+1 loop becomes one `IN` query), `running_example_redundant_fixed.json` (one `customers` read instead of three) and `running_example_fixed.json` (both fixes). `crates/sentinel-cli/tests/e2e/running_example.rs` pins every report figure that the [engine synoptic](https://perf-sentinel.dev/synoptique/) shows for each file. A change that moves one of them updates the test tables, and the synoptic is then republished with the new figure. Like `demo.json`, they are synthetic teaching data. A new ingest regression fixture should come from a real capture of the emitter.
- **External formats**: `jaeger_export.json`, `zipkin_export.json`, `otlp_export.json`, `otlp_export.ndjson` (all auto-detected by `analyze --input`).
- **Diff baseline**: `baseline_report.json` (consumed by `analyze --before`).
- **Hub answers**: `hub_findings.json`, `hub_incidents.json`, `hub_incident.json` (PerfSentinelHub envelopes served by the mock Hub of `crates/sentinel-cli/tests/e2e/hub.rs`).
- **`pg_stat`**: `pg_stat_statements.csv`, `pg_stat_statements.json`.
- **`mysql_stat`**: `mysql_perf_schema.csv`, `mysql_perf_schema.json` (consumed by `perf-sentinel mysql-stat`).
- **Carbon calibration**: `demo-energy.csv` (consumed by `perf-sentinel calibrate`).

The CLI `demo` subcommand bundles its own dataset, embedded at `crates/sentinel-cli/src/demo_data.json`.

## Documentation assets

Some changes require regenerating committed image assets so the README, the docs and the dashboard stills stay in sync with the code. The pipelines are scripted, so no manual screen-recording is needed.

### French dashboards

`examples/FR/grafana-dashboard-FR.json` and `examples/FR/grafana-findings-dashboard-FR.json` are generated from the two English dashboards and never edited by hand. After changing either English file, run `python3 scripts/translate-dashboards-fr.py` and commit its output with the change. The script fails on a visible string its table does not know, a column a transformation no longer finds, or an override that matches no legend: add the missing entry rather than forcing it through. `--check` verifies the committed files without writing.

### Terminal and TUI (VHS)

Terminal-side GIFs and PNGs under `docs/img/{analyze,inspect,explain,calibrate,disclose,monitor,pg-stat,ack,...}/` are generated by [VHS](https://github.com/charmbracelet/vhs) tapes living in `tapes/*.tape`. Each tape carries a header comment explaining what it captures, the source fixture, and the ffmpeg post-processing (if any). Install once (macOS shown, see the [VHS install docs](https://github.com/charmbracelet/vhs#installation) for other platforms):

```bash
brew install vhs ffmpeg
```

Run a tape from the repo root after building the release binary:

```bash
cargo build --release
vhs tapes/demo.tape                # analyze GIF + four still frames
vhs tapes/demo-ack-cli.tape        # ack subcommand (create/list/revoke)
python3 scripts/trim-bottom-png.py docs/img/<dir>/*.png  # crop empty bottoms
```

Regenerate the relevant tape(s) when you change:
- The colored CLI output of any subcommand (`render.rs`, `score/`, `quality_gate.rs`, `acknowledgments.rs`).
- The TUI layout, key bindings, or panel rendering (`tui/`).
- The `inspect`, `explain`, `calibrate`, `disclose`, `pg-stat` or `query monitor` subcommands' user-facing surface.

### HTML dashboard (Playwright)

The dashboard tour GIFs and per-tab PNGs under `docs/img/report/` are generated by a Playwright suite at `crates/sentinel-cli/tests/browser/`:

```bash
cd crates/sentinel-cli/tests/browser
npm install                # once
npm run demo               # produces 2 GIFs + 20 PNGs (light + dark pairs)
```

The fixture `dashboard-demo.html` is regenerated by `global-setup.ts`, which also patches `window.fetch` so the live-mode UI (Ack/Revoke buttons, Acknowledgments panel) renders without a real daemon. Mock data lives in `injectDemoAckMock`. Regenerate when you change:
- The HTML template (`crates/sentinel-core/src/report/html/html_template.html`).
- The dashboard JS bundle, CSS, or per-tab layout.
- The set of tabs or the live-mode endpoints (`/api/status`, `/api/acks`, `/api/findings/{sig}/ack`).

When changing the underlying fixture (`tests/fixtures/report_realistic.json`), the Playwright stills update on the next `npm run demo` run, but check `demo/tour.spec.ts` and `demo/stills.spec.ts` for selectors that depend on specific finding signatures (e.g. the mock acks in `global-setup.ts` are pinned to real signatures). The regression suite itself lives in `tests/dashboard.spec.ts`.

### Architecture diagrams

The diagrams with a source in `docs/diagrams/src/` are generated: edit the figure's module under `docs/diagrams/src/build/` and rebuild the sources and the SVGs, English and French, with `build.py`, as [docs/diagrams/src/build/README.md](docs/diagrams/src/build/README.md) explains. The one exception is `docs/diagrams/svg/cli-commands.svg`, drawn by hand in Figma from the outline in `docs/diagrams/mmd/cli-commands.mmd`, the only file left in that folder: update both by hand when the commands change.

### Running tests

```bash
# All tests
cargo test --workspace

# Tests for a specific crate (package names: perf-sentinel-core, perf-sentinel)
cargo test -p perf-sentinel-core

# A specific test
cargo test -p perf-sentinel-core -- detect::slow::tests::test_slow_sql
```

## Submitting changes

1. Fork the repository and create a feature branch from `main`.
2. Make your changes, ensuring all tests pass and clippy is clean.
3. Write or update tests for any new functionality.
4. Submit a pull request with a clear description of the change and its motivation.

### Pull request checklist

- [ ] `cargo test --workspace` passes
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [ ] `cargo fmt --all -- --check` passes
- [ ] New functionality has tests
- [ ] Commit messages follow conventional commits format in English

## Use of AI

Did you use an AI tool to prepare an issue, a pull request or an analysis (audit, report, scan result)? State in the description:

- the tool and the model, with its version, for example "Claude Code, Claude Opus 5.6" or "Ollama, qwen3-coder 30B";
- its role: research, writing, code, translation or analysis;
- what you reviewed or tested yourself.

If you used no AI, write "none". You remain responsible for the content you submit. Name the tool in the description, and do not list it as an author or co-author of the commits.

## Release process

Releases fire on a `v*` git tag push. The `.github/workflows/release.yml` workflow builds binaries for four targets, generates SHA256 checksums, publishes both crates to crates.io, and pushes a multi-arch Docker image to GHCR and Docker Hub.

Before tagging, bump `workspace.package.version` in the root `Cargo.toml` and run the local pre-flight script:

```bash
# Bump the workspace version (manually or via cargo-edit)
# cargo set-version --workspace 0.5.4

# Verify the tag you're about to push matches every Cargo.toml
./scripts/check-tag-version.sh v0.5.4

# Tag and push
git tag v0.5.4
git push origin v0.5.4
```

The same check runs as the first job of the release workflow (`check-versions`). If the tag and any `Cargo.toml` in the workspace disagree, the workflow aborts before any artifact is built or published, saving you from deleting a broken release post-hoc.

Bump targets beyond `Cargo.toml`:
- `PERF_SENTINEL_VERSION` in the CI templates under `docs/ci-templates/` and their referenced examples in `docs/CI.md` and `docs/FR/CI-FR.md`.
- `CHANGELOG.md`: add a new `[x.y.z]` section at the top.
- `CLAUDE.md`: update the "Version" status line after the tag is pushed.
- `charts/perf-sentinel/Chart.yaml`: bump `version` and `appVersion` in lockstep. The chart itself is published by a separate `chart-v*` tag (`.github/workflows/helm-release.yml`, guarded by `scripts/check-helm-tag-version.sh`).
- Intra-workspace dependency pins: any `[dependencies]` block that pins a sibling workspace crate by literal version (e.g. `perf-sentinel-core = { version = "0.5.24", path = "../sentinel-core" }` in `crates/sentinel-cli/Cargo.toml`) must be bumped in lockstep. `scripts/check-tag-version.sh` validates these pins and aborts the release on mismatch. List them with:

  ```bash
  grep -rn 'perf-sentinel-core[[:space:]]*=[[:space:]]*{' crates/*/Cargo.toml
  ```

## License

By contributing, you agree that your contributions will be licensed under the [AGPL-3.0-only](LICENSE) license.
