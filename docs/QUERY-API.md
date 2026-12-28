# Daemon query API

The Perf Sentinel daemon exposes an HTTP query API that lets external
systems pull findings, trace explanations, cross-trace correlations, and
daemon liveness. Use it to feed Prometheus alerts, Grafana dashboards,
on-call runbooks or custom CI gate scripts without parsing NDJSON logs.

The API shipped in v0.4.0 and has a stability contract.

## Contents

- [Endpoint overview](#endpoint-overview): one-line description per endpoint.
- [Read gate](#read-gate): `[daemon] require_read_key` puts every read behind a key.
- [Restricting writes in production](#restricting-writes-in-production-reverse-proxy): reserve acks and report export to a group with a reverse proxy.
- [Endpoints](#endpoints): full per-endpoint reference with request, response and worked examples.
- [Error responses](#error-responses): status codes and body shapes.
- [Use cases](#use-cases): Prometheus alerting, custom Grafana panels, SRE runbooks.
- [Stability contract](#stability-contract): the v0.4.1+ stability guarantees.
- [See also](#see-also): cross-references to related docs.

## Endpoint overview

| Method | Path                            | Purpose                                                                              |
|--------|---------------------------------|--------------------------------------------------------------------------------------|
| GET    | `/api/status`                   | Daemon liveness, version, uptime, in-flight counts                                   |
| GET    | `/api/config`                   | Effective `[daemon]` configuration, read-only, secrets summarized (since 0.8.8)      |
| GET    | `/api/energy`                   | Live health of the energy/intensity backends (since 0.8.8)                           |
| GET    | `/api/findings`                 | Recent findings from the ring buffer, with service, type and severity filters        |
| GET    | `/api/findings/{trace_id}`      | All findings for one trace                                                           |
| GET    | `/api/explain/{trace_id}`       | Span tree for a trace still in daemon memory, findings annotated inline              |
| GET    | `/api/correlations`             | Active cross-trace temporal correlations                                             |
| GET    | `/api/export/report`            | Snapshot the live state as a Report JSON, pipe-compatible with `report --input -`    |
| POST   | `/api/findings/{signature}/ack` | Acknowledge a finding at runtime (since 0.5.20)                                      |
| DELETE | `/api/findings/{signature}/ack` | Revoke a runtime ack                                                                 |
| GET    | `/api/acks`                     | List active runtime acks                                                             |
| POST   | `/api/incidents`                | Record an incident from an Alertmanager webhook and freeze its window (since 0.20.0) |
| GET    | `/api/incidents`                | List the recorded incidents with their frozen findings (since 0.20.0)                |
| GET    | `/api/detections`               | Detections per UTC day and signature, paged by cursor (since 0.37.0)                 |

All endpoints return `application/json`. There is no identity layer, only
three optional shared secrets. `[daemon.ack] api_key` and
`[daemon.incidents] api_key` gate their writes and the `GET` beside them.
`[daemon] read_api_key` opens those two `GET`s without the power to
write, so a dashboard never holds a key that can ack or fabricate an
incident. The Hub reads with that key too. Only a Hub configured to
relay acks (Hub 0.3.0 and later, one ack credential per source) also
holds `[daemon.ack] api_key` for that daemon, and sends it on those
writes alone. `[daemon] require_read_key = true` puts every other `GET`
behind these keys too, see [Read gate](#read-gate). The daemon listens on `127.0.0.1` by default (see
`[daemon] listen_address`
in `docs/CONFIGURATION.md`), so the API is reachable only from the host
running the daemon unless you explicitly widen the bind address. Widening
it to a non-loopback address logs a startup advisory (the endpoints have
no app-layer auth, so the daemon expects a reverse proxy or network policy
in front, the Kubernetes model where the pod binds `0.0.0.0` behind a
Service and NetworkPolicy). To let developers read findings while reserving
writes (acks) and the official report export to architects or DevOps, see
[Restricting writes in production](#restricting-writes-in-production-reverse-proxy).

### Deployment notes

- The query API shares the same HTTP port as OTLP HTTP ingestion
  (`[daemon] listen_port_http`, default `4318`), the `/metrics`
  Prometheus scrape endpoint and the `GET /health` liveness probe.
- The query API can be disabled at startup by setting
  `[daemon] api_enabled = false`. Useful when the daemon runs in a
  hostile multi-tenant host and you only want OTLP ingestion. In that
  mode, `/metrics` and `/health` stay exposed: they are infrastructure
  surfaces, not part of the query API.
- For Kubernetes or load-balancer probes, prefer `GET /health` over
  `GET /api/status`: `/health` is always on, holds no locks and stays
  responsive under any ingestion load.
- The HTTP port serves at most 512 connections at once, plain or TLS,
  and closes a connection past that cap at once. A connection with no
  request in flight for 15 s (before its first request or between two)
  is closed, and every connection is closed after 2 minutes (after its
  in-flight request, with a 10 s grace). Exporters reconnect on their own.
- `/api/findings`, `/api/detections`, `/api/correlations` and
  `/api/export/report` share a pool of 8 responses in flight. A
  response counts until the client has read its body, and a ninth
  caller gets `503` until one is done. A body still unread after 30 s
  is cut and its connection closed.
- On a loopback bind, the HTTP port answers only `Host` names it knows,
  against DNS rebinding: `localhost`, IP literals and
  `[daemon] allowed_hosts`. Any other name gets `421`. On another bind
  the check runs once `allowed_hosts` is set. See
  [CONFIGURATION.md](CONFIGURATION.md).
- The findings **ring buffer** (a fixed-size circular store that evicts oldest entries when full) is bounded by
  `[daemon] max_retained_findings` (default `10000`). Older findings are
  evicted FIFO.

## Read gate

By default the reads are open to whoever reaches the port, except
`GET /api/acks` and `GET /api/incidents`, which follow their write key,
and `[daemon] read_api_key` never adds a gate. `[daemon] require_read_key
= true` puts every `GET` (and `HEAD`) of the query API behind a key. Off,
nothing on this page changes.

| Route                                                                                                                                                                      | Accepted keys                                                                |
|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------|
| `GET /api/findings`, `/api/findings/{trace_id}`, `/api/explain/{trace_id}`, `/api/correlations`, `/api/export/report`, `/api/acks`, `/api/status`, `/api/config`, `/api/energy`, `/api/detections` | `[daemon] read_api_key` or `[daemon.ack] api_key`                            |
| `GET /api/incidents`                                                                                                                                                       | `[daemon] read_api_key` or `[daemon.incidents] api_key`, never the ack key   |
| `POST` and `DELETE`                                                                                                                                                        | unchanged: their own write key, never the read key                           |

- Each route accepts what its handler accepts, so no key gets through the
  gate only to be refused behind it.
- The key travels as `X-API-Key` or `Authorization: Bearer <key>`.
- A key the daemon does not have configured opens nothing.
- A refused read answers `401` with `{"error": "missing or invalid X-API-Key or Authorization: Bearer"}`,
  and only a refused `GET /api/incidents` is counted, in
  `perf_sentinel_incidents_rejected_total{reason="unauthorized"}`, as its
  handler already counts it.
- An unknown path stays `404`, and the CORS layer answers preflight
  requests before the gate.
- `/metrics`, `/health`, OTLP ingest and the JSON socket are not part of
  the query API and stay open.
- The switch needs `read_api_key` (or `PERF_SENTINEL_READ_API_KEY`), and
  refuses `[daemon.cors] allowed_origins = ["*"]`.

```bash
curl -H "X-API-Key: $PERF_SENTINEL_READ_API_KEY" "http://localhost:4318/api/findings?limit=10"
curl -H "Authorization: Bearer $PERF_SENTINEL_READ_API_KEY" http://localhost:4318/api/status
curl -s -H "X-API-Key: $PERF_SENTINEL_READ_API_KEY" http://localhost:4318/api/export/report \
    | perf-sentinel report --input - --output report.html
```

Once the switch is on, every reader needs the key:

- **PerfSentinelHub.** The source carries `AuthHeaderName=X-API-Key` and
  `AuthHeaderValue=<read_api_key>`. Without them the poll gets `401` and
  the source shows unreachable, and acks and incident reads show
  `unauthorized`.
- **Grafana datasources** on the daemon.
  `examples/grafana-infinity-datasource.yaml` already sends the read key
  on every request.
- **`perf-sentinel query`**, every subcommand, `monitor` and `inspect`
  included: `--api-key-file <PATH>` or `PERF_SENTINEL_DAEMON_API_KEY`.
- **`curl …/api/export/report | perf-sentinel report`** and any script on
  the API.
- **The live HTML report** (`report --daemon-url`), which asks for the key
  once per tab, see [HTML-REPORT.md](HTML-REPORT.md).
- **The JetBrains plugin.** Do not turn the switch on for a daemon
  developers' IDEs read until the plugin installed there sends a
  per-endpoint credential (`Authorization: Bearer`). Earlier releases
  send none, and every refresh gets `401`.

## Restricting writes in production (reverse proxy)

A common production requirement is to let any developer read findings
while reserving the write paths (acknowledge and revoke) and the
official report export to architects or DevOps. This stops a finding
from being acked without sign-off from the people accountable for the
production posture.

The daemon does not carry an identity provider or a role model. The
optional `[daemon.ack] api_key` (see
[POST /api/findings/{signature}/ack](#post-apifindingssignatureack)) is a
single shared secret: it gates writes coarsely, but it cannot tell one
user from another and cannot express "this group may, that group may
not". For per-identity authorization, put a reverse proxy in front of the
daemon. The proxy authenticates every caller against your SSO, then
authorizes by HTTP method and path. The daemon stays a pure analysis
engine, which matches its design (no implicit network surface, no
embedded IAM).

The rule the proxy enforces:

| Path                                                                                                    | GET                    | POST / DELETE         |
|---------------------------------------------------------------------------------------------------------|------------------------|-----------------------|
| `/api/findings`, `/api/explain/...`, `/api/correlations`, `/api/status`, `/api/config`, `/api/energy`, `/api/detections` | any authenticated user | not applicable        |
| `/api/acks`                                                                                             | privileged group only  | not applicable        |
| `/api/incidents`                                                                                        | privileged group only  | privileged group only |
| `/api/findings/{signature}/ack`                                                                         | not applicable         | privileged group only |
| `/api/export/report`                                                                                    | privileged group only  | not applicable        |

`/api/export/report` sits in the privileged column because it
materializes the full report snapshot that feeds the official
HTML dashboard. Producing an official report is itself a privileged
action, see [`docs/REPORTING.md`](./REPORTING.md#restricting-who-can-publish-an-official-disclosure)
for the CI-side counterpart (who may run `disclose --intent official`).

`/api/acks` sits there because it exposes the ack audit trail (reviewer
identities, reasons, finding signatures). It is also gated by the daemon
itself when `[daemon.ack] api_key` is set, so a proxy in front must
forward an `X-API-Key` for authenticated users, the ack key or `[daemon]
read_api_key`, or the daemon returns 401.

### oauth2-proxy + nginx

[oauth2-proxy](https://oauth2-proxy.github.io/oauth2-proxy/) handles the
OIDC authentication and surfaces the authenticated identity as response
headers. Its `/oauth2/auth` endpoint also enforces group membership
per request through the `allowed_groups` query parameter, so the
authorization decision is made by oauth2-proxy, not by fragile nginx
`if` logic. nginx routes privileged paths to a group-checked auth
subrequest and everything else to a plain one.

`oauth2-proxy.cfg` (auth-only mode, nginx does the proxying):

```ini
provider          = "oidc"
oidc_issuer_url   = "https://sso.example.com/realms/prod"
client_id         = "perf-sentinel"
client_secret     = "${OAUTH2_PROXY_CLIENT_SECRET}"   # from your secret manager, never committed
cookie_secret     = "${OAUTH2_PROXY_COOKIE_SECRET}"   # 32-byte base64
email_domains     = ["example.com"]
upstreams         = ["static://202"]   # auth-only: return 202 on success, nginx proxies the daemon
reverse_proxy     = true
set_xauthrequest  = true               # emit X-Auth-Request-User / -Email / -Groups
oidc_groups_claim = "groups"           # so the group claim reaches nginx
scope             = "openid email groups"
```

`nginx.conf` (relevant server block):

```nginx
upstream perf_sentinel { server 127.0.0.1:4318; }   # daemon, loopback-only
upstream oauth2_proxy  { server 127.0.0.1:4180; }

server {
    listen 443 ssl;
    server_name perf-sentinel.internal;
    # ssl_certificate / ssl_certificate_key ...

    # oauth2-proxy sign-in and callback routes.
    location /oauth2/ {
        proxy_pass        http://oauth2_proxy;
        proxy_set_header  Host                     $host;
        proxy_set_header  X-Real-IP                $remote_addr;
        proxy_set_header  X-Forwarded-Proto        $scheme;
        proxy_set_header  X-Auth-Request-Redirect  $request_uri;
    }

    # Plain authentication: any valid SSO session.
    location = /oauth2/auth {
        internal;
        proxy_pass               http://oauth2_proxy;
        proxy_pass_request_body  off;
        proxy_set_header         Content-Length "";
        proxy_set_header         X-Original-URI $request_uri;
    }

    # Group-checked authentication: oauth2-proxy returns 403 when the
    # caller is not in the group, which auth_request propagates as 403.
    location = /oauth2/auth-admin {
        internal;
        proxy_pass               http://oauth2_proxy/oauth2/auth?allowed_groups=perf-sentinel-admins;
        proxy_pass_request_body  off;
        proxy_set_header         Content-Length "";
        proxy_set_header         X-Original-URI $request_uri;
    }

    # Privileged routes: ack create/revoke and the official report export.
    # A regex location wins over the /api/ prefix, so these never fall
    # through to the open rule below.
    location ~ ^/api/(findings/[^/]+/ack|export/report)$ {
        auth_request /oauth2/auth-admin;
        error_page 401 = /oauth2/sign_in;
        auth_request_set $auth_user $upstream_http_x_auth_request_user;
        proxy_set_header X-User-Id $auth_user;   # overwrites any client-supplied value
        proxy_pass       http://perf_sentinel;
        proxy_set_header Host $host;
    }

    # Everything else under /api/: read access for any authenticated user.
    location /api/ {
        auth_request /oauth2/auth;
        error_page 401 = /oauth2/sign_in;
        auth_request_set $auth_user $upstream_http_x_auth_request_user;
        proxy_set_header X-User-Id $auth_user;
        proxy_pass       http://perf_sentinel;
        proxy_set_header Host $host;
    }
}
```

### Why this is safe

- **Bind the daemon to loopback** (`[daemon] listen_address = "127.0.0.1"`)
  or an internal interface the proxy alone can reach. The proxy is the
  only front door.
- **Keep `[daemon.ack] api_key` set** as a second factor. If someone
  reaches the daemon port directly, bypassing the proxy, they still
  cannot write without the key.
- **Give dashboards and the Hub `[daemon] read_api_key`**, never a write
  key. A leak of their configuration can then list acks and incidents,
  not ack a finding or fabricate an incident.
- **The daemon trusts `X-User-Id`** for the audit `by` field. It is
  self-attested, not an authenticated principal: without a proxy, any
  caller can set it to any value, so treat `by` as an advisory label
  rather than a non-repudiable record. The nginx block sets it from the
  authenticated subrequest (`$auth_user`) and so overwrites any value a
  client supplies, which closes the spoofing gap. The authenticated
  identity then lands in the JSONL ack store, giving you an audit trail
  of who acked what.
- `perf-sentinel-admins` is illustrative. Use whatever group your IdP
  exposes in the `groups` claim.

## Endpoints

### GET /api/status

Returns a compact liveness object. Use this as a readiness probe or as the
cheapest way to verify the daemon is up.

**Query parameters:** none.

**Response shape:**

| Field                     | Type   | Description                                                                                 |
|---------------------------|--------|---------------------------------------------------------------------------------------------|
| `version`                 | string | Daemon binary version (Cargo package version)                                               |
| `uptime_seconds`          | number | Seconds since the daemon process started                                                    |
| `active_traces`           | number | Traces currently held in the correlation window                                             |
| `max_active_traces`       | number | Configured cap of the correlation window (since 0.8.8)                                      |
| `analysis_queue_depth`    | number | Batches waiting in the analysis worker queue (since 0.8.8)                                  |
| `analysis_queue_capacity` | number | Configured cap of that queue (since 0.8.8)                                                  |
| `stored_findings`         | number | Findings currently retained in the query ring buffer                                        |
| `max_retained_findings`   | number | Configured cap of that ring buffer (since 0.8.8)                                            |
| `oldest_finding_ms`       | number | Detection time of the oldest retained finding, absent when the ring is empty (since 0.20.0) |
| `findings_stored_total`   | number | Findings pushed into the ring since the daemon started, evicted ones included, reset by a restart (since 0.31.2) |
| `disclosure_archive`      | object | Days held by the daily rollups, `{ oldest_day, days, last_closed_day }` (since 0.28.0)      |
| `detection_ledger`        | object | Horizon of the detection ledger, `{ ledger_id, started_ms, retained_days, oldest_day, current_day, sealed_through }` (since 0.37.0) |

The three gauge/capacity pairs back the Headroom chart of
`perf-sentinel query monitor`'s Trends tab: each pair reads as "how
close is this runtime gauge to its configured cap". The settings
advisor starts hinting at 90% of `max_active_traces`. The fields are
additive, so clients written against older daemons keep parsing.

`disclosure_archive` describes the daily rollups that `[daemon.archive]`
writes for `perf-sentinel disclose`. `oldest_day` and `last_closed_day`
are UTC dates, and `days` counts the distinct days held. A period that
starts before `oldest_day` reaches past the rollups, and
`disclose --intent official` refuses it unless the window lines it
reads reach that far back. The field is absent without
`[daemon.archive]` and while no day has closed yet. `/metrics` carries
the same three values as `perf_sentinel_archive_oldest_day_timestamp_seconds`,
`perf_sentinel_archive_rollup_days` and
`perf_sentinel_archive_last_closed_day_timestamp_seconds`. See
[REPORTING.md](REPORTING.md#daily-rollups-hold-a-period-0280).

`detection_ledger` carries the same fields as the head of a
[`GET /api/detections`](#get-apidetections) page, plus `retained_days`.
Days are UTC epoch days, and `sealed_through` is `null` until a day has
sealed. The object is absent with `[daemon.detections] enabled = false`.

**Example:**

```bash
curl -sS http://127.0.0.1:4318/api/status
```

```json
{
  "version": "0.8.8",
  "uptime_seconds": 48,
  "active_traces": 12,
  "max_active_traces": 10000,
  "analysis_queue_depth": 0,
  "analysis_queue_capacity": 1024,
  "stored_findings": 5,
  "max_retained_findings": 10000,
  "oldest_finding_ms": 1757000400000,
  "findings_stored_total": 5,
  "disclosure_archive": {
    "oldest_day": "2025-07-01",
    "days": 65,
    "last_closed_day": "2025-09-03"
  },
  "detection_ledger": {
    "ledger_id": "6f1c2a9e-3b4d-4e8f-9a7b-1c2d3e4f5a6b",
    "started_ms": 1793092440000,
    "retained_days": 8,
    "oldest_day": 20753,
    "current_day": 20754,
    "sealed_through": 20753
  }
}
```

### GET /api/config

The daemon's effective `[daemon]` configuration, read-only (since
0.8.8). Backs the Config tab of `perf-sentinel query monitor`. Built as
an explicit allowlist, never a blanket serialization of the internal
config, so no secret is exposed: TLS cert/key paths and the API keys
are summarized to booleans (`tls_configured`, `ack_api_key_set`,
`read_api_key_set`) and never echoed. The values are frozen at daemon
startup.

**Query parameters:** none.

**Response shape:** an object with the `[daemon]` scalars
(`listen_addr`, `listen_port`, `listen_port_grpc`, `json_socket`,
`max_active_traces`, `trace_ttl_ms`, `sampling_rate`,
`max_events_per_trace`, `max_payload_size`, `environment`,
`max_retained_findings`, `max_export_findings`,
`max_retained_traces`, `memory_high_water_pct`, `ingest_queue_capacity`,
`analysis_queue_capacity`, `per_service_labels`, `per_grouping_labels`, `findings_stdout`, `api_enabled`), the summarized sub-systems
(`tls_configured`, `ack_enabled`, `ack_api_key_set`, `read_api_key_set`,
`incidents_enabled`, `hub_export_enabled`, `cors_allowed_origins`, `archive_configured`), and the correlation
block (`correlation_enabled`, `correlation_window_ms`,
`correlation_lag_threshold_ms`, `correlation_min_co_occurrences`,
`correlation_min_confidence`, `correlation_fdr_alpha`, `correlation_fdr_method`,
`correlation_max_tracked_pairs`). The two `correlation_fdr_*` fields are absent from a
daemon older than 0.52.0.

**Example:**

```bash
curl -sS http://127.0.0.1:4318/api/config
```

```json
{
  "listen_addr": "127.0.0.1",
  "listen_port": 4318,
  "max_active_traces": 10000,
  "trace_ttl_ms": 30000,
  "sampling_rate": 1.0,
  "environment": "staging",
  "api_enabled": true,
  "tls_configured": false,
  "ack_enabled": true,
  "ack_api_key_set": false,
  "read_api_key_set": false,
  "incidents_enabled": false,
  "hub_export_enabled": false,
  "cors_allowed_origins": [],
  "archive_configured": false,
  "correlation_enabled": false,
  "correlation_max_tracked_pairs": 10000
}
```

(Fields elided above for brevity. The live response carries the full
set listed under **Response shape**.)

### GET /api/energy

Live health of the sixteen energy/intensity backends (since 0.8.8):
the five scraped energy sources (Alumet, Scaphandre, Kepler,
Redfish, cloud SPECpower), the two host CPU queries (`database_cpu`,
`broker_cpu`) and the nine real-time intensity APIs,
Electricity Maps and the grid operator feeds (RTE éCO2mix, NESO,
Fingrid, Energinet, REE e·sios, Open Electricity, MAVIR, em6).
Backs the Scrapers tab of `perf-sentinel query monitor`. The effective
mix itself (which source won the precedence chain per service, grid
intensity per region) lives on `/api/export/report` under
`green_summary`. This endpoint only answers "is each backend
configured, fresh, and succeeding".

**Query parameters:** none.

**Response shape:** an object with a `backends` array of sixteen entries in
a fixed order following the measured-energy precedence chain (`alumet`,
`scaphandre`, `kepler`, `redfish`, `cloud_energy`, `database_cpu`,
`broker_cpu`, `electricity_maps`,
`rte_eco2mix`, `neso`, `fingrid`, `energinet`, `ree_esios`,
`open_electricity`, `mavir`, `em6`), each:

| Field                     | Type    | Description                                                                                                                                                                                            |
|---------------------------|---------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `backend`                 | string  | Stable backend name                                                                                                                                                                                    |
| `configured`              | boolean | Whether the backend is configured, from the `[green]` config frozen at daemon startup                                                                                                                  |
| `last_scrape_age_seconds` | number  | Seconds since the last successful scrape, as of the backend's most recent scrape tick (same semantics as the `/metrics` gauge). Omitted when not configured or when the backend has no freshness gauge |
| `scrapes_ok`              | number  | Successful scrapes since daemon start. Omitted when not configured or not scraped (`cloud_energy`, `database_cpu`, `broker_cpu`, `electricity_maps`, grid feeds)                                       |
| `scrapes_failed`          | number  | Failed scrapes since daemon start. Same omission rules as `scrapes_ok`                                                                                                                                 |

The optional fields are omitted rather than zeroed for unconfigured
backends: the underlying Prometheus gauges are pre-registered at 0, and
a literal `0` would read as a fresh scrape. `electricity_maps` and the
grid operator feeds carry no freshness gauge. Its liveness shows as
`intensity_source = "real_time"` entries on the report's region
breakdown.

`database_cpu` and `broker_cpu` are the host CPU queries of
`[green.database_static]` and `[green.broker_static]`. Each is
configured when its section sets `cpu_query`, and its age is the
`perf_sentinel_database_cpu_last_scrape_age_seconds` or
`perf_sentinel_broker_cpu_last_scrape_age_seconds` gauge.

Two age-reading caveats. A configured backend still reads
`last_scrape_age_seconds = 0.0` during its first scrape interval after
daemon start, before anything has been scraped: read it
together with `scrapes_ok = 0` to tell "not scraped yet" from "fresh".
And for `cloud_energy` the age tracks the reachability of the
configured Prometheus endpoint, not per-service coverage: a tick counts
as successful as soon as one service yields a reading.

**Example:**

```bash
curl -sS http://127.0.0.1:4318/api/energy
```

```json
{
  "backends": [
    { "backend": "alumet", "configured": false },
    {
      "backend": "scaphandre",
      "configured": true,
      "last_scrape_age_seconds": 3.0,
      "scrapes_ok": 120,
      "scrapes_failed": 2
    },
    { "backend": "kepler", "configured": false },
    { "backend": "redfish", "configured": false },
    { "backend": "cloud_energy", "configured": false },
    { "backend": "database_cpu", "configured": false },
    { "backend": "broker_cpu", "configured": false },
    { "backend": "electricity_maps", "configured": true },
    { "backend": "rte_eco2mix", "configured": false },
    { "backend": "neso", "configured": false },
    { "backend": "fingrid", "configured": false },
    { "backend": "energinet", "configured": false },
    { "backend": "ree_esios", "configured": false },
    { "backend": "open_electricity", "configured": false },
    { "backend": "mavir", "configured": false },
    { "backend": "em6", "configured": false }
  ]
}
```

### GET /api/findings

Returns a JSON array of recent findings, newest first. Each element wraps
the finding itself plus daemon-side occurrence metadata. Detection is
per trace, so a recurring pattern is detected once per trace that
exhibits it. The buffer keeps those instances, and this listing folds
them by canonical signature (the same key acknowledgments use) so one
distinct problem is one row (since 0.10.0). The fold happens at read
time: `/api/findings/{trace_id}` still answers with the raw per-trace
detections, and the quality gate still counts them individually.
`limit` applies to the folded rows, so a pattern recurring on 100 traces
cannot consume the page.

**Query parameters:**

| Name            | Type    | Default | Description                                                                                            |
|-----------------|---------|---------|--------------------------------------------------------------------------------------------------------|
| `service`       | string  | none    | Exact match on the `finding.service` field                                                             |
| `type`          | string  | none    | Exact match on `finding.type` in snake_case (e.g. `n_plus_one_sql`, `redundant_sql`)                   |
| `severity`      | string  | none    | Exact match on `finding.severity` in snake_case (`critical`, `warning`, `info`)                        |
| `grouping`      | string  | none    | Exact match on the finding's effective grouping value, the one its `grouping` Prometheus label carries |
| `since_ms`      | integer | none    | Lower bound on `stored_at_ms`, in Unix epoch milliseconds, inclusive                                   |
| `until_ms`      | integer | none    | Upper bound on `stored_at_ms`, in Unix epoch milliseconds, inclusive                                   |
| `offset`        | integer | `0`     | Folded rows to skip before `limit` applies, the pages before this one                                  |
| `limit`         | integer | `100`   | Maximum number of entries to return, capped server-side at `1000` (higher values are silently clamped) |
| `include_acked` | boolean | `false` | Return acknowledged findings too, each annotated with `acknowledged_by`. With `[daemon.ack] api_key` set, `true` needs that key or `[daemon] read_api_key`, as `GET /api/acks` does, and answers `401` without one |

Unknown parameters are ignored. Malformed values (e.g. `limit=abc`) return
HTTP 400 with an axum-generated error body. An empty or blank value is
an absent one: `?grouping=&service=%20` lists everything, which is what
a Grafana variable needs, since Grafana ignores an empty `allValue` and
the shipped dashboard sends a single space for `All`.

`grouping` matches the finding's effective grouping value: the first
`[detection] grouping_attributes` captured on its spans, and the value
the `grouping` label carries on `perf_sentinel_findings_total`, so a
Grafana variable fed by `label_values(..., grouping)` drives this API
without conversion. It screens during the buffer pass, like `service`.

`offset` skips folded rows, after the severity screen and the delta
bound, on the newest-first order, so a listing past the 1000 cap is read
page by page: `?limit=1000`, then `?limit=1000&offset=1000`. The ring
keeps evicting and inserting between two pages, so a row can cross a
page boundary. A reader that needs a stable set narrows with `grouping`
and `service` first, which is also what makes most pages fit under the
cap.

`since_ms` is how a poller asks for a delta instead of re-reading the
whole buffer. It applies after the fold, against the row's most recent
detection, so `first_seen_ms` and `seen_count` keep reporting the whole
retained history rather than the slice inside the window. It does not
undo eviction: a signature the buffer already dropped is gone at any
bound, which is what `max_retained_findings` governs.

`until_ms` makes the listing a window, `[since_ms, until_ms]` with
`since_ms` defaulting to the start of the buffer, and the fold then runs
over the detections inside the window alone, so `first_seen_ms` and
`seen_count` describe the window. Without that, a chronic pattern running
all week would match every incident window ever asked for, because after
the fold its lifetime envelope overlaps all of them. `since_ms` alone
is a delta poll: applied after the fold, against each row's most recent
detection, so the row keeps reporting its whole retained history however
the bound moves.

An empty answer to a window query has two causes, and `/api/status`
tells them apart: compare the window's lower bound with
`oldest_finding_ms`. At or after it, nothing fired. Before it, the ring
no longer reaches that far back and the NDJSON archive is the remaining
route, see [RUNBOOK.md](RUNBOOK.md).

A short page is not proof that the window is drained. Acknowledged rows
are dropped after `limit` has already truncated, so with the default
`include_acked=false` a full window can come back with fewer rows than
the limit. A collector that pages on the row count should send
`include_acked=true` and read `acknowledged_by` itself.

**Response shape:** array of `StoredFinding`. Each `StoredFinding` has:

- `finding`: the WORST-severity detection of this signature, whole.
  Severity is derived per trace (12 repeats is critical, 6 is a
  warning), so the row carries the `trace_id` and the
  `pattern.occurrences` that earned its severity, and following that
  `trace_id` reproduces the finding. See
  [`Finding` schema](#finding-schema) below. The `severity` filter
  applies to that worst severity, so a problem that is critical
  somewhere does not also appear under `?severity=warning`, and
  `seen_count` counts every detection of the signature whatever
  severity each one carried.
- `stored_at_ms`: integer Unix timestamp in milliseconds of the most
  recent detection folded into this entry.
- `first_seen_ms`: integer Unix timestamp in milliseconds of the oldest
  retained detection of this signature (since 0.10.0). On an endpoint
  that does not fold (`/api/findings/{trace_id}`), it equals
  `stored_at_ms`.
- `seen_count`: how many per-trace detections this entry folds, `1` on
  the non-folding endpoints (since 0.10.0). It counts the detections
  still held in the ring buffer, not every one ever made, so it falls as
  older detections age out past `max_retained_findings` and it resets
  when the daemon restarts. Read it as "how present is this problem in
  the retained window", never as a lifetime total.

**Example:**

```bash
curl -sS "http://127.0.0.1:4318/api/findings?severity=warning&limit=2"
```

```json
[
  {
    "finding": {
      "type": "n_plus_one_sql",
      "severity": "warning",
      "trace_id": "trace-n1-sql",
      "service": "order-svc",
      "source_endpoint": "POST /api/orders/42/submit",
      "pattern": {
        "template": "SELECT * FROM order_item WHERE order_id = ?",
        "occurrences": 6,
        "window_ms": 250,
        "distinct_params": 6
      },
      "suggestion": "Use WHERE ... IN (?) to batch 6 queries into one",
      "first_timestamp": "2025-07-10T14:32:01.000Z",
      "last_timestamp": "2025-07-10T14:32:01.250Z",
      "green_impact": {
        "estimated_extra_io_ops": 5,
        "io_intensity_score": 6.0,
        "io_intensity_band": "high"
      },
      "confidence": "daemon_staging"
    },
    "stored_at_ms": 1776350162450
  },
  {
    "finding": {
      "type": "n_plus_one_http",
      "severity": "warning",
      "trace_id": "trace-n1-http",
      "service": "order-svc",
      "source_endpoint": "POST /api/orders/42/submit",
      "pattern": {
        "template": "GET /api/users/{id}",
        "occurrences": 6,
        "window_ms": 200,
        "distinct_params": 6
      },
      "suggestion": "Use batch endpoint with ?ids=... to batch 6 calls into one",
      "first_timestamp": "2025-07-10T14:32:01.000Z",
      "last_timestamp": "2025-07-10T14:32:01.200Z",
      "green_impact": {
        "estimated_extra_io_ops": 5,
        "io_intensity_score": 6.0,
        "io_intensity_band": "high"
      },
      "confidence": "daemon_staging"
    },
    "stored_at_ms": 1776350162450
  }
]
```

#### Finding schema

The `finding` object exposed by `/api/findings` and
`/api/findings/{trace_id}` is identical to the JSON emitted by
`perf-sentinel analyze --format json`. Stable fields as of v0.4.1:

| Field             | Type              | Description                                                                                                                                                                                                                                                      |
|-------------------|-------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `type`            | string (enum)     | `n_plus_one_sql`, `n_plus_one_http`, `n_plus_one_messaging`, `redundant_sql`, `redundant_http`, `slow_sql`, `slow_http`, `slow_messaging`, `excessive_fanout`, `chatty_service`, `pool_saturation`, `serialized_calls`                                           |
| `severity`        | string (enum)     | `critical`, `warning`, `info`                                                                                                                                                                                                                                    |
| `trace_id`        | string            | Trace ID where the pattern was detected                                                                                                                                                                                                                          |
| `service`         | string            | Service that emitted the anti-pattern                                                                                                                                                                                                                            |
| `source_endpoint` | string            | Normalized inbound endpoint hosting the pattern, or the code frame (`com.foo.PurgeJob.execute`) when the entry point carries no HTTP attribute                                                                                                                   |
| `pattern`         | object            | `{ template, occurrences, window_ms, distinct_params }`, plus `occurrences_by_service` (`{ service: count }`, since 0.18.0) only when the matched spans come from more than one service, `service` always among its keys and the counts summing to `occurrences` |
| `suggestion`      | string            | Human-readable remediation hint                                                                                                                                                                                                                                  |
| `first_timestamp` | string (ISO 8601) | Earliest span in the detected group                                                                                                                                                                                                                              |
| `last_timestamp`  | string (ISO 8601) | Latest span in the detected group                                                                                                                                                                                                                                |
| `confidence`      | string (enum)     | `local_batch`, `ci_batch`, `daemon_staging`, `daemon_production`                                                                                                                                                                                                 |
| `green_impact`    | object (optional) | `{ estimated_extra_io_ops, io_intensity_score, io_intensity_band }` when green scoring is enabled                                                                                                                                                                |
| `code_location`   | object (optional) | `{ function?, filepath?, lineno?, namespace? }` when OTel `code.*` attributes are present                                                                                                                                                                        |
| `suggested_fix`   | object (optional) | `{ pattern, framework, recommendation, reference_url? }` when the framework can be inferred (Java/JPA in v1)                                                                                                                                                     |

### GET /api/findings/{trace_id}

Returns all findings whose `trace_id` matches the path segment, as a
JSON array. Same element shape as `/api/findings`. Hard cap of 1000
entries applies (pathological traces with hundreds of N+1 clusters).
Unlike `/api/findings` this endpoint does NOT fold by signature: it is
the triage path for a trace whose spans have already aged out of the
window, so it answers with every retained detection of that trace and
each entry carries `seen_count: 1`.

**Path parameter:** `trace_id` (string, exact match). The path segment is
URL-decoded by axum before comparison.

**Response shape:** same `Vec<StoredFinding>` as `/api/findings`. An
empty array `[]` is returned when the trace ID is unknown (the
endpoint does not return 404).

**Example:**

```bash
curl -sS "http://127.0.0.1:4318/api/findings/trace-n1-sql"
```

```json
[
  {
    "finding": {
      "type": "n_plus_one_sql",
      "severity": "warning",
      "trace_id": "trace-n1-sql",
      "service": "order-svc",
      "source_endpoint": "POST /api/orders/42/submit",
      "pattern": {
        "template": "SELECT * FROM order_item WHERE order_id = ?",
        "occurrences": 6,
        "window_ms": 250,
        "distinct_params": 6
      },
      "suggestion": "Use WHERE ... IN (?) to batch 6 queries into one",
      "first_timestamp": "2025-07-10T14:32:01.000Z",
      "last_timestamp": "2025-07-10T14:32:01.250Z",
      "green_impact": {
        "estimated_extra_io_ops": 5,
        "io_intensity_score": 6.0,
        "io_intensity_band": "high"
      },
      "confidence": "daemon_staging"
    },
    "stored_at_ms": 1776350162450
  }
]
```

### GET /api/explain/{trace_id}

Returns the span tree for a trace still held in the daemon correlation
window (default TTL: 30 seconds after the last span of the trace
arrived). Useful for debugging a live trace right after it is emitted.

**Important:** findings are retained in the ring buffer long after the
trace itself evicts from the window. That means
`/api/findings/{trace_id}` keeps working for hours after the trace is
gone, but `/api/explain/{trace_id}` only works within the TTL window.

**Path parameter:** `trace_id` (string, exact match).

**Response shape (trace in memory):** object with a `roots` array. Each
node describes a span with:

| Field            | Type           | Description                                                                        |
|------------------|----------------|------------------------------------------------------------------------------------|
| `span_id`        | string         | Span identifier                                                                    |
| `parent_span_id` | string \| null | Parent span identifier, `null` for root spans                                      |
| `service`        | string         | Service that emitted the span                                                      |
| `operation`      | string         | Operation name (e.g. `SELECT`, `GET`, `POST`)                                      |
| `template`       | string         | Normalized SQL query or HTTP route                                                 |
| `timestamp`      | string         | ISO 8601 start timestamp                                                           |
| `duration_us`    | number         | Duration in microseconds                                                           |
| `findings`       | array          | Findings attached to this span, each `{ type, severity, suggestion, occurrences }` |
| `children`       | array          | Child span nodes, recursive                                                        |

**Response shape (trace unknown or evicted):** an object with a single
`error` field.

**Examples:**

```bash
# Trace still in memory
curl -sS "http://127.0.0.1:4318/api/explain/trace-n1-sql"
```

```json
{
  "roots": [
    {
      "children": [],
      "duration_us": 800,
      "findings": [
        {
          "occurrences": 6,
          "severity": "warning",
          "suggestion": "Use WHERE ... IN (?) to batch 6 queries into one",
          "type": "n_plus_one_sql"
        }
      ],
      "operation": "SELECT",
      "parent_span_id": null,
      "service": "order-svc",
      "span_id": "span-1",
      "template": "SELECT * FROM order_item WHERE order_id = ?",
      "timestamp": "2025-07-10T14:32:01.000Z"
    }
  ]
}
```

```bash
# Trace not in memory (evicted or never seen)
curl -sS "http://127.0.0.1:4318/api/explain/trace-does-not-exist"
```

```json
{
  "error": "trace not found in daemon memory"
}
```

### GET /api/correlations

Returns the cross-trace temporal correlations whose q-value is at most
`[daemon.correlation] fdr_alpha`, sorted by q-value ascending, then lift
descending, then co-occurrence count descending, then source and target,
so the same state always lists in the same order. Empty array when
`[daemon.correlation] enabled = false` (default). Capped at 1000 entries.

The list comes from a snapshot rebuilt at most once a second of the
reader's clock, so it may lag the latest batch by up to 1 s.
`/api/export/report` reads the same snapshot.
[04-DETECTION.md](design/04-DETECTION.md#significance-test-and-publication)
describes the test behind `p_value` and `q_value`.

**Query parameters:** none.

**Response shape:** array of `CrossTraceCorrelation`. Each entry has:

| Field                      | Type   | Description                                                                                                |
|----------------------------|--------|------------------------------------------------------------------------------------------------------------|
| `source`                   | object | Leading endpoint, the finding with the earlier first-span timestamp: `{ finding_type, service, template }` |
| `target`                   | object | Trailing endpoint, whose first span started after `source` within `lag_threshold_ms`                       |
| `co_occurrence_count`      | number | Number of co-occurrences within the rolling window                                                         |
| `source_total_occurrences` | number | Occurrences of `source` over the same window buckets as `co_occurrence_count`, a burst less than `lag_threshold_ms` apart counted once |
| `confidence`               | number | Trigger rate ([Donges et al. 2016](SOURCES.md#donges-et-al-2016) Eq. 4): `co_occurrence_count / source_total_occurrences`, per burst of sources |
| `expected_co_occurrences`  | number | Co-occurrences expected if source and target were independent, summed over the 30 s strata. Absent from a daemon older than 0.52.0 |
| `lift`                     | number | `co_occurrence_count / expected_co_occurrences`. Absent when the expectation is 0 and from a daemon older than 0.52.0 |
| `p_value`                  | number | Probability of at least `co_occurrence_count` co-occurrences under independence, from the stratified coincidence test. Absent from a daemon older than 0.52.0 |
| `q_value`                  | number | `p_value` adjusted for the false discovery rate over every eligible pair (`fdr_method`). Absent from a daemon older than 0.52.0. Bursts or a steady flow of sources can make it too small, see [LIMITATIONS.md](LIMITATIONS.md#cross-trace-correlation) |
| `approximate`              | bool   | `true` when the p-value rests on an approximation, see below. Absent from a daemon older than 0.52.0 |
| `median_lag_ms`            | number | Median event-time lag between `source` and `target` first-span timestamps                                  |
| `first_seen`               | string | ISO 8601 timestamp of the first co-occurrence, on the daemon's analysis clock                              |
| `last_seen`                | string | ISO 8601 timestamp of the most recent co-occurrence, on the daemon's analysis clock                        |
| `sample_trace_id`          | string | Optional: last target-side trace id, absent in batch mode and replayed baselines                           |
| `source_sample_trace_id`   | string | Optional: source-side trace id of the same co-occurrence, absent in batch mode and replayed baselines      |

**Example:**

```bash
curl -sS "http://127.0.0.1:4318/api/correlations"
```

```json
[
  {
    "source": {
      "finding_type": "redundant_sql",
      "service": "cache-svc",
      "template": "SELECT * FROM settings WHERE key = ?",
      "grouping_key": "k8s.namespace.name",
      "grouping_value": "prod-eu"
    },
    "target": {
      "finding_type": "n_plus_one_sql",
      "service": "order-svc",
      "template": "SELECT * FROM order_item WHERE order_id = ?",
      "grouping_key": "k8s.namespace.name",
      "grouping_value": "prod-eu"
    },
    "co_occurrence_count": 6,
    "source_total_occurrences": 8,
    "confidence": 0.75,
    "expected_co_occurrences": 1.4259259259259256,
    "lift": 4.207792207792209,
    "p_value": 0.0006448945351262023,
    "q_value": 0.007738734421514427,
    "approximate": false,
    "median_lag_ms": 1250.0,
    "first_seen": "2026-04-16T14:31:40.120Z",
    "last_seen": "2026-04-16T14:36:02.450Z",
    "sample_trace_id": "4bf92f3577b34da6a3ce929d0e0e4736",
    "source_sample_trace_id": "a3ce929d0e0e47364bf92f3577b34da6"
  }
]
```

The figures of the example follow from eight consecutive full 30 s strata, each holding one source occurrence and one target occurrence, then a ninth full stratum holding one target, at the default `lag_threshold_ms` of 5000. A source then coincides by chance with probability 77/432, about 0.178, so 1.43 co-occurrences are expected out of 8 and 6 give a lift of 4.2. The pair is the only candidate in a family of 12 eligible pairs, the other eleven counting with p = 1, so its q-value is 12 times its p-value.

`approximate` is `true` when a stratum holds more sources than fit `lag_threshold_ms` apart, which only findings that arrive out of order or stamped in the future produce, when more than 200 source occurrences switch the tail to a normal approximation, when `expected_co_occurrences` is 0 although the pair co-occurred, or when `2 × lag_threshold_ms` exceeds the 30 s stratum. `false` does not make the p-value exact: for findings that arrive in order, with a burst of sources counted once, the model leans toward larger p-values, and out of order, which happens inside each eviction tick of the daemon, sources less than `lag_threshold_ms` apart can each count and make it too small, see [04-DETECTION.md](design/04-DETECTION.md#significance-test-and-publication).

`grouping_key` and `grouping_value` carry the effective grouping attribute and value for that side. Both are omitted when the spans carry no configured grouping attribute. Two findings with different grouping keys or values are never paired: a correlation always describes one deployment.

### GET /api/export/report

Snapshot the daemon's current in-memory state as a `Report` JSON, identical in shape to `perf-sentinel analyze --format json`. The post-mortem `perf-sentinel report` HTML dashboard can ingest this snapshot of the live daemon over HTTP via standard shell composition.

The `analysis` section reflects daemon-lifetime counters (cumulative since daemon start). The `green_summary` field is refreshed by the event loop after each batch (regions, top offenders, avoidable I/O ratio, CO2 numbers, scoring config). The snapshot carries a live CO2 picture of that batch (see **Scope of the snapshot** below for what it does and does not cover). The chip banner and the GreenOps tab in the HTML dashboard appear on Electricity-Maps-configured daemons. The quality gate is evaluated on the snapshot, against the live findings and the thresholds frozen at daemon startup, so `quality_gate.passed` carries the same verdict the batch pipeline would give on that state. See `docs/design/05-GREENOPS-AND-CARBON.md` for the full audit-trail story.

**Scope of the snapshot.** Two populations coexist in the payload, and a reader who takes them for one gets the carbon figures wrong by orders of magnitude. `findings` is capped by `[daemon] max_export_findings` (default 1000, `watch --max-export-findings` overrides it per run), the most recent ones, so a daemon retaining 46 000 findings exports 2% of its store, covering the last few minutes rather than its uptime. `green_summary` is not an aggregate over those findings: it is the latest per-batch summary the event loop wrote, so its absolute numbers (`total_io_ops`, `co2`, `energy_kwh`) describe one batch, while its ratios stay representative. `quality_gate` therefore counts finding-based rules on the exported slice and reads `io_waste_ratio` from that batch. The endpoint states both facts in `warning_details` under the `snapshot_scope` kind, which the HTML dashboard renders in its banner. Batch output carries neither warning: there every number comes from the same pass over the input.

**Cold-start behavior.** When the daemon has not yet processed any event, the endpoint returns `200 OK` with an empty Report envelope: `findings: []`, `green_summary: GreenSummary::disabled(0)`, and `warnings: ["daemon has not yet processed any events"]`. Pre-0.5.16 this path returned `503 Service Unavailable`, which tripped Kubernetes probes and confused CI scripts that treated 5xx as a daemon health issue. The empty envelope lets clients distinguish "cold start" from "events seen, zero findings" (the latter returns `200` with no warning string and `analysis.events_processed > 0`) without a status code mismatch. The double-counter guard (`events_processed_total > 0` AND `traces_analyzed_total > 0`) is preserved internally so the snapshot stays self-consistent during the `trace_ttl_ms / 2` window between the first event ingest and the first eviction tick.

**Span trees.** The snapshot carries the masked spans of the traces its findings point at, under `embedded_traces`, so `perf-sentinel report --input <snapshot>` still draws the Explain tab's trace tree. They come from a separate ring buffer sized by `[daemon] max_retained_traces` (default 50), not from the correlation window, which drops a trace's spans seconds after it completes. That is why `/api/explain/{trace_id}` only answers on a live trace while an exported report keeps working. A finding whose trace has aged out of the buffer is exported as usual, and the dashboard then reports the tree as absent. Only masked fields travel: the normalized template, never the raw statement. Set `max_retained_traces = 0` to export findings alone.

**Prometheus metric.** Each request bumps `perf_sentinel_export_report_requests_total` so operators can dashboard or alert on Report snapshot frequency.

Example:

```bash
# Materialize a live daemon snapshot as an HTML dashboard
curl -s http://daemon.internal:4318/api/export/report \
    | perf-sentinel report --input - --output report.html
```

The `report` subcommand auto-detects the JSON shape: a top-level array is treated as trace events (pipelined through normalize + detect + score), a top-level object is treated as a pre-computed Report (taken as-is). The Correlations tab in the HTML dashboard lights up automatically when the daemon-produced Report carries non-empty `correlations`.

### POST /api/findings/{signature}/ack

Acknowledge a finding at runtime. The signature is the canonical
`<finding_type>:<service>:<sanitized_endpoint>:<sha256-prefix>` produced
by the same hashing logic as the CI TOML workflow (see
`docs/ACKNOWLEDGMENTS.md`). Available since 0.5.20.

The daemon maintains a JSONL append-only store at
`~/.local/share/perf-sentinel/acks.jsonl` by default (configurable via
`[daemon.ack] storage_path`). The store is replayed and compacted at
every daemon restart, so an ack/unack churn loop cannot accumulate
forever.

**Headers:**

- `Content-Type: application/json` (required, even with an empty body).
- `X-User-Id: <identifier>` (optional, populates the audit `by` field
  with priority over the JSON body, falling back to `"anonymous"`).
- `X-API-Key: <secret>`, or `Authorization: Bearer <secret>` carrying
  the same key (required only when `[daemon.ack] api_key` is set in the
  daemon config, constant-time compared, `[daemon] read_api_key` is
  refused here).

**Body (all fields optional):**

```json
{
  "by": "alice@example.com",
  "reason": "deferred to next quarter, see TICKET-1234",
  "kind": "other",
  "expires_at": "2026-08-01T00:00:00Z"
}
```

`kind` says why the finding is acknowledged: `false_positive`,
`intentional` or `other`, see [ack kinds](ACKNOWLEDGMENTS.md#ack-kinds).
It is stored with the ack and listed by `GET /api/acks`. The CLI
spelling `false-positive` is accepted and stored as `false_positive`.
Any other value answers `422`, and the plain-text body names the value
and the accepted ones. Without `kind` the ack is untyped, as before. A
daemon older than 0.52.0 ignores the field.

**Responses:**

| Status | Condition                                                        |
|--------|------------------------------------------------------------------|
| 201    | Ack created                                                      |
| 400    | Malformed JSON body, or a signature outside the canonical format |
| 401    | `[daemon.ack] api_key` is set, header is missing or wrong        |
| 409    | Already acked, at the daemon or by the CI TOML baseline (below)  |
| 415    | `Content-Type: application/json` is missing                      |
| 422    | Valid JSON, but a field does not parse, `expires_at` or `kind`   |
| 500    | The store write failed, `ack store write failed` in the body     |
| 503    | `[daemon.ack] enabled = false`, the runtime ack store is offline |
| 507    | A store cap is reached, the body names which one (see below)     |

The `415`, the `422` and the malformed-body `400` come from the JSON
extractor, before the API key and the store are ever checked, so their
body is plain text and not the `{"error": ...}` shape of every other
row here.

A `409` names its cause. `already acked` is lifted by a `DELETE`. A
signature held by an active CI TOML baseline answers `signature is
acked by the CI TOML baseline, edit the file via PR review` instead,
and a `DELETE` answers `404` on it. Only a PR against the file lifts
that one. See "TOML and JSONL interop" below.

A `507` names its cap in the error body, and the three caps live in
`crates/sentinel-core/src/daemon/ack.rs`. `active ack limit reached` is
`MAX_ACTIVE_ACKS`, 10,000 simultaneous acks held in memory, freed by
revoking acks that no longer apply and, at a restart, by dropping the
expired ones that still count against it. `GET /api/acks` serves at
most 1000 rows and hides those expired entries, so at the cap the
restart is the dependable way out. `ack file size cap reached` is
`MAX_ACKS_FILE_BYTES`, 64 MiB of `acks.jsonl`, which only the restart
compaction described above clears. `ack entry size cap reached` is
`MAX_ACK_ENTRY_BYTES`, 4 KiB per serialized JSONL line. `by` and
`reason` are truncated to their own caps first, so an over-long field
is accepted and shortened rather than refused, and the line cap only
fires when JSON escaping expands what is left past 4 KiB.

A `500` is the catch-all for a store write the daemon could not
complete, a filesystem error for instance. The response body stays
`ack store write failed` and the daemon logs the underlying error.

**Example:**

```bash
SIG="n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
curl -fsS -X POST "http://127.0.0.1:4318/api/findings/${SIG}/ack" \
  -H "Content-Type: application/json" \
  -H "X-User-Id: alice@example.com" \
  -d '{"reason":"deferred to next quarter","expires_at":"2026-08-01T00:00:00Z"}'
# 201 Created
```

After a successful ack, `GET /api/findings` filters the entry out by
default. Pass `?include_acked=true` to see it back with an
`acknowledged_by` annotation.

### DELETE /api/findings/{signature}/ack

Revoke a previously created daemon ack. Same auth headers as `POST`.
The matching finding reappears on `GET /api/findings` immediately.

**Responses:**

| Status | Condition                                              |
|--------|--------------------------------------------------------|
| 204    | Ack revoked                                            |
| 400    | Signature does not match the canonical format          |
| 401    | API key required and missing or wrong                  |
| 404    | The signature is not currently acked at the daemon     |
| 500    | The store write failed, `ack store write failed`       |
| 503    | Runtime ack store offline                              |

A revoke never answers `507`. It appends its own line, so at
`MAX_ACKS_FILE_BYTES` that append fails and the answer here is `500`,
see the caps under `POST` above.

This endpoint only revokes daemon-side acks. CI TOML acks are
read-only at runtime and require a PR against the
`.perf-sentinel-acknowledgments.toml` file to remove.

### GET /api/acks

Returns the array of active runtime acks (post-replay, post-expiry
filter), sorted by signature. Read-only, but gated when the ack writes are: when
`[daemon.ack] api_key` is set, this endpoint requires a matching
`X-API-Key` header or `Authorization: Bearer`, carrying the ack key or,
since 0.20.0, `[daemon] read_api_key`, and returns `401` without it. The ack audit trail
exposes reviewer identities, reasons, and finding signatures, so the
configured key governs reads too.

**Query parameters:**

- `include_toml` (since 0.24.0): `true` also lists the active acks of
  the CI TOML baseline, and every row then carries a `source`, `daemon`
  or `toml`. Default `false`, which leaves the response below as it
  always was. A value that is not a boolean answers `400`, after the key
  check. A daemon older than 0.24.0 ignores the parameter.

**Response:** array of objects, one per active ack:

```json
[
  {
    "action": "ack",
    "signature": "n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "by": "alice@example.com",
    "reason": "kept on purpose, see ADR-0042",
    "at": "2026-05-04T13:30:00Z",
    "expires_at": "2026-08-01T00:00:00Z",
    "kind": "intentional"
  }
]
```

`kind` is there only when the ack has one: acks written before 0.52.0
and acks posted without it carry no `kind` key.

With `include_toml=true`:

```json
[
  {
    "action": "ack",
    "signature": "n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    "by": "alice@example.com",
    "reason": "kept on purpose, see ADR-0042",
    "at": "2026-05-04T13:30:00Z",
    "expires_at": "2026-08-01T00:00:00Z",
    "kind": "intentional",
    "source": "daemon"
  },
  {
    "action": "ack",
    "signature": "slow_sql:billing-svc:GET__invoices:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    "by": "ci-bot",
    "reason": "detector misreads the batched call",
    "at": "2026-05-04",
    "expires_at": "2026-12-31T23:59:59Z",
    "kind": "false_positive",
    "source": "toml"
  }
]
```

A `toml` row maps the baseline entry onto the same fields. `by` is its
`acknowledged_by`. `at` is its `acknowledged_at` exactly as the file
writes it, which may not be a timestamp. `expires_at` is the end of its
expiry day in UTC. `kind` is its `kind`, as `false_positive`,
`intentional` or `other`, and absent when the entry has none. Its
`service` and `source_endpoint` are not served,
and an expired entry is left out. The listing holds at most 1000 rows,
the daemon acks first, then the baseline sorted by signature, so a
baseline that passes the cap loses its tail.

The baseline rows expose the reviewers and the reasons of the whole
file, not only of the findings this daemon has seen. The same key gates
them, and a daemon with no key serves them like the rest of its API.

Without the parameter this endpoint surfaces only the daemon-side JSONL
acks. The parameter serves a reader that mirrors the ack state, such as
the Hub. `perf-sentinel ack list`, the live panel of the HTML report and
the Grafana table keep the daemon-only listing, because a baseline ack
cannot be revoked through the API. Per finding,
`GET /api/findings?include_acked=true` and its `acknowledged_by.source`
field still show both sources unified.

### POST /api/incidents

Hand the daemon the moment an observed service crashed or saturated, so
it freezes the findings of the window that preceded it (since 0.20.0).
Opt-in through `[daemon.incidents]`, `503` when the section is absent.

**Why this exists.** Perf Sentinel does not detect a crash and cannot
see an observed service's memory: it has no OTLP metrics path, and a
service that saturates usually keeps emitting spans, more slowly. Your
alerting owns the moment. Perf Sentinel owns the findings of a period
and is the only thing that can capture them before the ring evicts
them, which on a busy fleet takes minutes.

**Body:** the Alertmanager webhook envelope, and only that one. It is
the only shape an operator cannot produce otherwise, `webhook_config`
having no body template, whereas any script can emit it with `curl`.
Point a receiver at this URL and nothing else is needed:

```yaml
receivers:
  - name: perf-sentinel
    webhook_configs:
      - url: http://perf-sentinel:4318/api/incidents
        http_config:
          http_headers:
            X-API-Key:
              secrets: [ "<the [daemon.incidents] api_key>" ]
```

Authentication is the `X-API-Key` header or `Authorization: Bearer`
carrying the same key, either one, compared in constant time. The write
key satisfies both verbs and `[daemon] read_api_key` satisfies the `GET`
alone, so Grafana and the Hub never hold the key that can `POST`.
`http_headers` needs Alertmanager 0.27 or later. Below it, the same raw
configuration carries the key as `http_config.authorization` instead,
which this route accepts.

Bearer is for server-to-server callers. The CORS layer advertises
`x-api-key` but not `authorization`, so a cross-origin browser client
is refused at preflight and keeps using the header.

Bearer exists for the two Kubernetes operators that generate a receiver,
because neither can send an arbitrary header. prometheus-operator's
`AlertmanagerConfig` has none as of 0.86. The VictoriaMetrics
operator's `VMAlertmanagerConfig` names none either: its `http_config` is an
open object, so the API server takes whatever is written there and the
operator renders only the fields it knows. A webhook then goes out with
no credential, and the delivery 401s where nothing says why. Both
CRDs carry a bearer token. Ready-made rules and receivers for both are in
[`examples/incident-alerts-prometheus-operator.yaml`](../examples/incident-alerts-prometheus-operator.yaml)
and [`examples/incident-alerts-victoriametrics-operator.yaml`](../examples/incident-alerts-victoriametrics-operator.yaml),
with the fleet-wide `service` derivation these three labels need.

Three labels are read, all configurable:

| Label                                | Default              | Meaning                                                                                                                                                                                                                                |
|--------------------------------------|----------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `[daemon.incidents] service_label`   | `service`            | The Perf Sentinel service name. This is the join key to the findings, so an alert without it is refused                                                                                                                                |
| `[daemon.incidents] kind_label`      | `perf_sentinel_kind` | One of `oom_kill`, `memory_saturation`, `restart`, `deploy`, `other`. Anything else is `other`                                                                                                                                         |
| `[daemon.incidents] namespace_label` | `namespace`          | Optional. Its value is carried on the incident as `namespace`, narrows the freeze to that namespace's findings (see below) and is what the `namespace` parameter of `GET /api/incidents` filters on. Never a reason to refuse an alert |
| `[daemon.incidents] saturation_annotation` | `perf_sentinel_saturation` | Annotation read as the incident's `saturation`, a bare number read as a ratio or a number ending in `%` read as a percentage, capped at 1. Anything else is dropped |
| `[daemon.incidents] ignored_kinds`   | `["deploy", "restart"]` | Not a label: the kinds whose alerts are acknowledged and dropped, never frozen nor kept. `[]` records every kind |

**An incident with a namespace freezes that namespace's findings.** A
rollout of one service across tenants fires one alert per namespace, and
each incident holds its own tenant's findings, not every tenant's. The
freeze leaves out a finding whose grouping names another
`k8s.namespace.name`, wherever that attribute sits in `[detection]
grouping_attributes`, and keeps one that carries no such attribute,
since nothing places it elsewhere. It therefore narrows only with
`k8s.namespace.name` among `grouping_attributes`, which the default
list puts first: grouped by another attribute alone, an incident
freezes the service's findings as it would without a namespace, and
the daemon warns of it at startup. An alert without a namespace
freezes the service's findings in every namespace.

A deploy is posted for the same reason as a restart: to freeze what was
already firing before the rollout, and so a restart the rollout causes
is not read as a crash. The kind is read, never guessed. Deriving it
from `alertname` by keyword would be a heuristic nobody can see failing,
so an operator who wants a precise kind writes the label on the alerting
rule:

```yaml
- alert: PodOOMKilled
  expr: increase(kube_pod_container_status_restarts_total[5m]) > 0
        and on(pod) kube_pod_container_status_last_terminated_reason{reason="OOMKilled"} == 1
  labels:
    service: cart-svc
    perf_sentinel_kind: oom_kill
```

**Response:** what the delivery did, so a misconfigured `service_label`
shows up as a body rather than as silence.

```json
{ "recorded": 1, "repeated": 0, "ignored": 0, "rejected_no_service": 0,
  "rejected_unparsable_time": 0, "rejected_overflow": 0 }
```

`recorded` counts new incidents, `repeated` deliveries of an incident
already held, whether they closed it or changed nothing. `ignored` counts
the alerts of a kind `[daemon.incidents] ignored_kinds` drops, `deploy` and
`restart` by default, firing or resolved: nothing is frozen or kept for
them, and `perf_sentinel_incidents_ignored_total{kind}` counts them too. One delivery
carries several alerts and one bad alert must not lose the others, so
each is counted rather than failing the request. The status is `200` even
when every alert was refused, which is also what Alertmanager needs to
stop retrying. `startsAt` is RFC 3339 with any offset, the way Go
serializes it, and anything else counts as `rejected_unparsable_time`. A
delivery carries at most 1000 alerts, and the rest count as
`rejected_overflow`. Every alert-level rejection is logged. Every
rejection, the 401 included, is counted in
`perf_sentinel_incidents_rejected_total{reason}`, because Alertmanager
discards this body and never retries a 4xx. A group still firing is
re-sent at the next `group_interval`, so the 401 repeats until the
header is fixed, and the capture is then whatever the ring still holds.
Label values are trimmed, so a quoted YAML value with a trailing space
still joins.

**The window closes after the incident, not at it.** A finding is stamped
when its trace is analysed, which happens once the trace has aged out of
the live window, one `trace_ttl_ms` after its last span. The traces live
at the moment of the crash, the ones a post-mortem wants most, are
therefore stamped after `startsAt`, so the window is
`[at_ms - lookback_ms, at_ms + 2 * trace_ttl_ms]`. The first freeze runs
at reception, usually before those traces have been analysed. A settle
pass then re-resolves the same window one TTL after it closes, once the
analysis that stamps those traces has caught up, and merges the result
by signature: rows can be added and counts raised, never removed.
The upper bound is on the analysis clock, so for a `restart` or an
`oom_kill` whose replacement is serving within `trace_ttl_ms` of
`startsAt`, its first traces fold into the same rows. A pre-crash
signature keeps its `first_seen_ms` and gains their count, and a row
with `first_seen_ms` past `at_ms` fired only after the restart.

Reposting is idempotent and never degrades. The id is `sha2` over
`service|kind|at_ms`, then `|namespace` when the alert carried one, so a
record without a namespace keeps its id. Alertmanager repeating a firing
alert every `repeat_interval` re-resolves a fixed window against a ring
that only evicts, so the first capture is kept and a repeat can only add
an end. A `resolved` delivery sets `ended_at_ms`, provided `endsAt` is
not before `startsAt`. `perf_sentinel_incidents_total{kind}` counts
incidents, not deliveries. Two deliveries of one new alert racing each
other record it once and archive it once.

### GET /api/incidents

The recorded incidents, newest first, each with its findings, frozen
at reception and merged once by the settle pass (their count alone with
`findings=false`). The `POST` key or `[daemon] read_api_key`. Backs the
Incidents tab of `perf-sentinel query monitor` and the `perf-sentinel
query incidents` subcommand.

**Query parameters:** `service` and `namespace` (exact match), `offset`
(default 0), `limit` (default 50, capped at 100, each incident carrying
up to 1000 findings). Page with `offset` to reach older incidents.
`id` (since 0.24.0) returns that one incident as a one-element array, or
`[]` when the ring does not hold it, and `service`, `namespace`,
`offset` and `limit` are then ignored.
`findings=false` returns each incident without its `findings` array and
with `finding_count` in its place, by `id` as well as by page, for a
listing that needs the count and not the findings a page of incidents
froze. Absent or `true`, the full record. Any other value answers 400,
and only once the key is accepted, so a caller without it still gets
401.

**Response shape:** array of objects:

| Field               | Type   | Description                                                                                    |
|---------------------|--------|------------------------------------------------------------------------------------------------|
| `id`                | string | 32 hex characters over `service\|kind\|at_ms`, then `\|namespace` when the alert carried one   |
| `service`           | string | The service the incident is about                                                              |
| `namespace`         | string | The alert's `namespace_label` value, absent when the alert had none                            |
| `kind`              | string | One of the five kinds                                                                          |
| `at_ms`             | number | When it started, Unix epoch milliseconds                                                       |
| `ended_at_ms`       | number | When it ended, absent while firing                                                             |
| `detail`            | string | The alert's `summary` or `description`, sanitized and capped at 512 bytes, absent when neither |
| `saturation`        | number | Saturation of the resource, a ratio in `[0, 1]`, absent when the alert carried none or it was unreadable |
| `window_from_ms`    | number | `at_ms` minus `[daemon.incidents] lookback_ms`                                                 |
| `window_to_ms`      | number | `at_ms` plus two `trace_ttl_ms`, see above                                                     |
| `oldest_finding_ms` | number | Oldest finding the ring held at capture time, absent when it was empty                         |
| `findings`          | array  | `StoredFinding` objects, folded over the window alone, merged once by the settle pass          |
| `finding_count`     | number | Number of frozen findings, in place of `findings` when `findings=false`                        |

**Read `oldest_finding_ms` before trusting a short `findings` array.**
Below `window_from_ms` the capture is complete. Above it, the ring had
already evicted part of the window and the array is short of what fired,
which the NDJSON archive may still answer. See [RUNBOOK.md](RUNBOOK.md).

**The ring is in memory.** A node-level memory event that kills the
observed service often takes a co-located daemon with it, so the
incident that would explain the outage can be destroyed by the outage.
Set `[daemon.incidents] archive_path` to append every new incident,
close and settle to a newline-delimited JSON file, opened at startup and
written by one task so records never interleave. The daemon reads it
back at startup, before serving, and reloads the last record of each id
into the ring, up to `max_retained` incidents, so the listing survives a
restart. Without an archive the ring dies with the daemon: scrape this
endpoint if the record has to outlive the node.

### GET /api/detections

How many times each finding signature was detected, per UTC day (since
0.37.0). `/api/findings` folds a signature into one row, this route
counts every detection the daemon made of it. The counts live in the
daemon's in-memory detection ledger, configured by
`[daemon.detections]` (on by default, see
[CONFIGURATION.md](CONFIGURATION.md#daemondetections-optional-since-0370)). Behind the same read key as
`/api/findings`. With `[daemon.detections] enabled = false` the route
answers `503` with `{"error": "detection ledger disabled"}`.

A day is a UTC epoch day, Unix milliseconds divided by `86400000`, read
on the daemon clock when the batch is analyzed. The ledger keeps
`retained_days` days, today included, and drops older ones. A restart
starts a new ledger with a new `ledger_id`, whose first day is a `gap`.

**Query parameters:**

- `since_day`: first day of the walk, the ledger's `oldest_day` when
  absent.
- `after`: the `next_after` of the previous page, `<day>:<signature>`.
  The page starts strictly after that row. The daemon splits it at its
  first `:`, since a signature carries colons of its own. Percent-encode
  it: a service or endpoint name may hold a character the query string
  reserves, such as `&`, `#`, `+` or `%`. Without a `:` or with a day
  that is not a number, `400`.
- `split`: `grouping` answers one row per (day, signature, grouping)
  instead of one per (day, signature), see below. Any other value
  answers `400` with `{"error": "split must be grouping"}`.
- `after_grouping`: the `next_after_grouping` of the previous page, read
  only with `split=grouping` and `after`, empty when absent. Percent-encode
  it like `after`.
- `limit`: rows per page, default 1000. No page carries more than 5000
  rows, and a `limit` of 0 or above 5000 answers `400`. A page also
  stops near 4 MiB of JSON, before `limit` when signatures are long or the
  day objects are large.

**Response shape:** an object:

| Field            | Type           | Description                                                                        |
|------------------|----------------|------------------------------------------------------------------------------------|
| `ledger_id`      | string         | UUID of this ledger, new on every daemon start                                     |
| `started_ms`     | number         | When this ledger started, Unix epoch milliseconds                                  |
| `current_day`    | number         | Newest day the ledger holds                                                        |
| `oldest_day`     | number         | Oldest day the ledger holds                                                        |
| `sealed_through` | number or null | Last sealed day when the page was read, `null` before the first one                |
| `counts`         | array          | `{ day, signature, detections, extra_io_ops, below_threshold_passes }`, in ascending (day, signature) order |
| `days`           | array          | One object per day, see below                                                      |
| `next_after`     | string or null | Cursor of the next page, `null` on the last one                                    |

`extra_io_ops` sums the avoidable I/O operations of the counted
detections. It is absent when green scoring is off, which says the I/O
is unknown, not zero.

`below_threshold_passes` counts, for a signature PerfSentinelHub asked
the daemon to watch (see the detection push in
[CONFIGURATION.md](CONFIGURATION.md#daemonhub_export-optional)), the
runs seen that day at or under the threshold: a span for `slow_*`, a
parent's children for `excessive_fanout`, a trace's outbound calls for
`chatty_service`, a service's concurrent queries in a trace for
`pool_saturation`, a parent's longest chain for `serialized_calls`.
Absent when 0. A watched signature can have a row with `detections: 0`;
such rows are capped apart, at `max_signatures_per_day` a day, and never
take the place of a detected signature, so a day can list up to twice
that many rows, plus the ungrouped row of each signature already counted
in a grouping. Only threshold types are watched. Limits: a fanout or a
serialized parent outside the trace matches less often, and a passes
count never proves the absence of a detection on another daemon.

**Split by grouping:** a row counts a signature in one grouping, the
finding's effective grouping value (for example a Kubernetes namespace),
empty when it has none. Without `split`, a signature's groupings are
summed into one row, the shape above. With `split=grouping`, the
response gains `"split": "grouping"`, each row with a grouping carries a
`grouping` field (omitted for the ungrouped row), rows come in ascending
(day, signature, grouping) order, and `next_after_grouping` rides beside
`next_after`, the grouping of the cursor row (`""` for the ungrouped
row). Pass both back as `after` and `after_grouping`, so a page boundary
between two groupings of one signature neither skips nor repeats a row.
`below_threshold_passes` stays per signature, on its ungrouped row.
`[daemon.detections] max_signatures_per_day` caps rows, a row being one
signature in one grouping, so a fleet with many groupings needs a higher
cap. Past it, a detection in a new grouping of a signature that already
has a row that day counts on that signature's ungrouped row, and only a
signature without a row that day goes to the overflow. A grouping longer than 1024 bytes or holding a control character
counts on the signature's ungrouped row.

Each `days` object:

| Field                   | Type    | Description                                                                                    |
|-------------------------|---------|------------------------------------------------------------------------------------------------|
| `day`                   | number  | The UTC epoch day                                                                              |
| `sealed`                | boolean | The day is over and its counts no longer change                                                |
| `gap`                   | boolean | The daemon did not run the whole day, so the counts are a lower bound                          |
| `overflow_detections`   | number  | Detections counted without their signature, see below                                          |
| `overflow_extra_io_ops` | number  | Avoidable I/O of those detections, absent when green scoring is off                            |
| `shed_traces`           | number  | Traces the analysis shed that day, never analyzed                                              |
| `ingest_rejected`       | number  | OTLP requests refused at ingest that day, queue full or memory pressure                        |
| `sampling_rate`         | number  | `[daemon] sampling_rate`: the counts cover that share of the traces                            |
| `thresholds`            | object  | The thresholds the daemon applied, constant for a `ledger_id`, see below                       |
| `avoidable_gco2`        | number  | Avoidable CO₂ of the day's analyzed batches, in gCO₂eq: the operational estimate of `green_summary.co2.avoidable.mid`. Absent when green scoring is off, no batch resolved a region or no batch brought it |
| `avoidable_gco2_low`    | number  | The low bound of the derived range of the same estimate (`green_summary.co2.avoidable.low`), not a proven minimum |
| `avoidable_gco2_high`   | number  | The high bound of the same range (`green_summary.co2.avoidable.high`), summed over the day's batches like the two others. Absent with them |
| `avoidable_io_ops`      | number  | Avoidable I/O of the same batches, deduplicated per batch like `green_summary.avoidable_io_ops` |
| `total_io_ops`          | number  | Total I/O of the same batches (`green_summary.total_io_ops`). `avoidable_io_ops / total_io_ops` is the day's waste ratio, which does not move with traffic the way an absolute volume does |
| `energy_models`         | array   | The energy model tags of the day's batches (`green_summary.co2.energy_models`: `io_proxy_v1`, `io_proxy_v2`, `io_proxy_v3`, `io_proxy_v3+cal`, `alumet_rapl`, `scaphandre_rapl`, `kepler_ebpf`, `redfish_bmc`, `cloud_specpower`), sorted and without duplicates. A new tag inside a trend marks a change of method. Absent until a batch brings carbon |
| `traces_analyzed`       | number  | Traces the analysis scored that day, after sampling, whether or not a batch brought carbon. Always present, `0` on a day with none. Dividing a day's figures by it normalizes a trend by traffic |
| `traces_by_service`     | object  | Traces each service appears in that day, as `{"service": count}`, a service counted once per trace. A day keeps at most 256 service names, fewer than the metrics do, so a day object stays small, and the traces of the later ones add up under the key `_other`, as do those of a name that is empty, longer than 256 bytes or holding a control character. Absent while empty |

The five carbon fields are present together or absent together. Their
ratio, `avoidable_gco2 / avoidable_io_ops`, is the day's grams per
avoidable I/O operation, averaged over every avoidable op: one whose span
resolved no region carries no application carbon in `avoidable_gco2`, so a
day with such ops reads lower per op. Applied to a signature's `extra_io_ops` it gives
an order of magnitude only, since `extra_io_ops` is not deduplicated
across findings the way a batch's `avoidable_io_ops` is. Like the counts,
the five sums and `traces_analyzed` cover the `sampling_rate` share of
the traces: the ratios hold as they are, an absolute figure needs dividing
by `sampling_rate`.

The `thresholds` keys, their `[detection]` knob, and when a run counts
as below:

| Key                         | Knob                                   | Below                                                 |
|-----------------------------|----------------------------------------|-------------------------------------------------------|
| `slow_query_threshold_ms`   | `slow_query_threshold_ms`              | At most that many ms                                  |
| `slow_http_threshold_ms`    | `slow_query_threshold_ms`              | At most that many ms                                  |
| `max_fanout`                | `max_fanout`                           | At most that many children                            |
| `chatty_threshold`          | `chatty_service_min_calls`             | At most that many calls                               |
| `pool_saturation_threshold` | `pool_saturation_concurrent_threshold` | Fewer than that many concurrent queries               |
| `serialized_min_calls`      | `serialized_min_sequential`            | A chain shorter than that                             |
| `n_plus_one_threshold`      | `n_plus_one_min_occurrences`           | Not watched, see below                                |
| `n_plus_one_window_ms`      | `window_duration_ms`                   | Not a threshold, see below                            |

The engine has one slow knob, so both slow keys carry it, and
`slow_messaging` compares against `slow_query_threshold_ms`. The
redundant detectors flag from 2 occurrences, a fixed value, so they have no
key. N+1 is not a watched type, so no pass is counted below
`n_plus_one_threshold`. `n_plus_one_window_ms` is the largest pause
allowed between two consecutive N+1 occurrences, not a threshold. A
change of either N+1 key between two days of a trend means the
detections of those days were measured under different settings. The
reverse does not hold across the upgrade that made the window bound
pauses: the key kept its name and its value, so a trend that straddles
that release can step up with neither key changed, as N+1 loops longer
than the window start to count and replace some redundant detections.

A detection goes to its day's overflow when its signature is new past
`[daemon.detections] max_signatures_per_day`, longer than 1024 bytes, or
carries a control character. Losses seen by the tick that crosses
midnight are counted on both days, since they may belong to either.

A day's object rides on the page that carries the day's last `counts`
row, or, for a day with no row, on the page whose walk passes it. A
day's counts are final only when that day is at or below the
`sealed_through` your walk read on its first page. A day the ledger
seals while you walk it can gain rows behind your cursor, and a later
day, today included, keeps changing: read both again on the next walk.

**Example:** two days of three signatures, read two rows at a time.

```bash
curl -sS -G http://127.0.0.1:4318/api/detections --data-urlencode limit=2
```

```json
{
  "ledger_id": "6f1c2a9e-3b4d-4e8f-9a7b-1c2d3e4f5a6b",
  "started_ms": 1793092440000,
  "current_day": 20754,
  "oldest_day": 20753,
  "sealed_through": 20753,
  "counts": [
    {"day": 20753, "signature": "n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "detections": 14, "extra_io_ops": 52},
    {"day": 20753, "signature": "redundant_sql:order-svc:_api_v1_orders:cccccccccccccccccccccccccccccccc", "detections": 3, "extra_io_ops": 6}
  ],
  "days": [],
  "next_after": "20753:redundant_sql:order-svc:_api_v1_orders:cccccccccccccccccccccccccccccccc"
}
```

Split by grouping, each row names its grouping and the cursor carries it:

```bash
curl -sS -G http://127.0.0.1:4318/api/detections --data-urlencode split=grouping \
  --data-urlencode limit=1
```

```json
{
  "split": "grouping",
  "counts": [
    {"day": 20753, "signature": "n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "grouping": "prod-eu", "detections": 9, "extra_io_ops": 33}
  ],
  "next_after": "20753:n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "next_after_grouping": "prod-eu"
}
```

The other fields are those of the unsplit page. The next page passes
`after` and `after_grouping`.

The second page passes that cursor back, percent-encoded by `curl`:

```bash
curl -sS -G http://127.0.0.1:4318/api/detections --data-urlencode limit=2 \
  --data-urlencode "after=20753:redundant_sql:order-svc:_api_v1_orders:cccccccccccccccccccccccccccccccc"
```

```json
{
  "ledger_id": "6f1c2a9e-3b4d-4e8f-9a7b-1c2d3e4f5a6b",
  "started_ms": 1793092440000,
  "current_day": 20754,
  "oldest_day": 20753,
  "sealed_through": 20753,
  "counts": [
    {"day": 20753, "signature": "slow_sql:billing-svc:GET__invoices:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "detections": 2, "extra_io_ops": 0},
    {"day": 20754, "signature": "n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "detections": 9, "extra_io_ops": 31}
  ],
  "days": [
    {
      "day": 20753,
      "sealed": true,
      "gap": true,
      "overflow_detections": 0,
      "overflow_extra_io_ops": 0,
      "shed_traces": 0,
      "ingest_rejected": 0,
      "sampling_rate": 1.0,
      "thresholds": {"slow_query_threshold_ms": 500, "slow_http_threshold_ms": 500, "max_fanout": 20, "chatty_threshold": 15, "pool_saturation_threshold": 10, "serialized_min_calls": 3, "n_plus_one_threshold": 5, "n_plus_one_window_ms": 500},
      "avoidable_gco2": 0.0042,
      "avoidable_gco2_low": 0.0021,
      "avoidable_gco2_high": 0.0105,
      "avoidable_io_ops": 55,
      "total_io_ops": 610,
      "energy_models": ["io_proxy_v3"],
      "traces_analyzed": 1840,
      "traces_by_service": {"billing-svc": 610, "order-svc": 1230}
    }
  ],
  "next_after": "20754:n_plus_one_sql:order-svc:_api_v1_orders:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
}
```

The third page ends the walk, `next_after` is `null`:

```json
{
  "ledger_id": "6f1c2a9e-3b4d-4e8f-9a7b-1c2d3e4f5a6b",
  "started_ms": 1793092440000,
  "current_day": 20754,
  "oldest_day": 20753,
  "sealed_through": 20753,
  "counts": [
    {"day": 20754, "signature": "redundant_sql:order-svc:_api_v1_orders:cccccccccccccccccccccccccccccccc", "detections": 1, "extra_io_ops": 2},
    {"day": 20754, "signature": "slow_sql:billing-svc:GET__invoices:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "detections": 5, "extra_io_ops": 0, "below_threshold_passes": 212}
  ],
  "days": [
    {
      "day": 20754,
      "sealed": false,
      "gap": false,
      "overflow_detections": 0,
      "overflow_extra_io_ops": 0,
      "shed_traces": 0,
      "ingest_rejected": 0,
      "sampling_rate": 1.0,
      "thresholds": {"slow_query_threshold_ms": 500, "slow_http_threshold_ms": 500, "max_fanout": 20, "chatty_threshold": 15, "pool_saturation_threshold": 10, "serialized_min_calls": 3, "n_plus_one_threshold": 5, "n_plus_one_window_ms": 500},
      "avoidable_gco2": 0.0025,
      "avoidable_gco2_low": 0.0012,
      "avoidable_gco2_high": 0.0062,
      "avoidable_io_ops": 31,
      "total_io_ops": 402,
      "energy_models": ["io_proxy_v3"],
      "traces_analyzed": 960,
      "traces_by_service": {"billing-svc": 310, "order-svc": 650}
    }
  ],
  "next_after": null
}
```

### TOML and JSONL interop

The daemon reads `.perf-sentinel-acknowledgments.toml` (path
configurable via `[daemon.ack] toml_path`) at startup and unions its
entries with the JSONL store at query time. TOML wins on conflict:
when a signature is acked in both, the response carries the TOML
metadata (`source: "toml"`). This keeps the CI baseline immutable from
the daemon side, so an SRE cannot accidentally override what the team
agreed to in PR review.

| Source | Persistence          | Audit                     | Mutable at runtime |
|--------|----------------------|---------------------------|--------------------|
| TOML   | Repo file            | `git log`                 | No (PR-only)       |
| Daemon | `acks.jsonl` on disk | JSONL append + compaction | Yes (POST/DELETE)  |

### Behavior change in 0.5.20: `/api/findings` default filter

`GET /api/findings` (and the `?service=` / `?type=` / `?severity=`
filters) now omits acked findings by default. Pass
`?include_acked=true` to restore the pre-0.5.20 behavior. The opt-in
default mirrors the CLI 0.5.17 `--acknowledgments` semantics: an
operator looking at "what is currently broken" should not be drowned
in entries the team has already triaged.

The `/api/findings/{trace_id}` and `/api/export/report` endpoints keep
their previous shape because the per-trace and full-report views are
diagnostic and may need to surface acked findings even in the default
path.

## Error responses

| Condition                                        | Status | Body                                                                                                 |
|--------------------------------------------------|--------|------------------------------------------------------------------------------------------------------|
| Unknown `trace_id` on `/api/findings/{trace_id}` | 200    | `[]`                                                                                                 |
| Unknown `trace_id` on `/api/explain/{trace_id}`  | 200    | `{"error": "trace not found in daemon memory"}`                                                      |
| Correlations disabled or correlator idle         | 200    | `[]`                                                                                                 |
| `/api/export/report` on cold-start daemon        | 200    | empty Report envelope with `warnings: ["daemon has not yet processed any events"]` (pre-0.5.16: 503) |
| Malformed query parameter (e.g. `limit=abc`)     | 400    | axum-generated plain-text error                                                                      |
| `limit` of 0 or above 5000 on `/api/detections`  | 400    | `{"error": "limit must be between 1 and 5000"}`                                                      |
| `after` not `<day>:<signature>` on `/api/detections` | 400 | `{"error": "after must be <day>:<signature>"}`                                                     |
| `split` other than `grouping` on `/api/detections` | 400 | `{"error": "split must be grouping"}`                                                                  |
| `/api/detections` with `[daemon.detections] enabled = false` | 503 | `{"error": "detection ledger disabled"}`                                                   |
| 8 responses of `/api/findings`, `/api/detections`, `/api/correlations` or `/api/export/report` still being read | 503 | `{"error": "too many large reads in flight, retry shortly"}` |
| Unknown path (e.g. `/api/does-not-exist`)        | 404    | empty body                                                                                           |
| `Host` outside the allow-list (any route)        | 421    | `{"error": "unknown Host, add it to [daemon] allowed_hosts"}`                                        |
| Missing or wrong key on a gated route            | 401    | `{"error": "missing or invalid X-API-Key or Authorization: Bearer"}`                                 |
| Method other than GET                            | 405    | axum-generated plain-text error                                                                      |

Apart from the `503` on a disabled detection ledger or a full pool of
large reads, the API does not emit 5xx on normal operation. A process crash returns
whatever the TCP stack emits (connection reset).

## Use cases

### Prometheus alerting on critical findings

Run a Prometheus Blackbox exporter that scrapes
`/api/findings?severity=critical&limit=1` and alerts when the response
array is non-empty. Example AlertManager rule on the
`perf_sentinel_findings_total` counter:

```yaml
groups:
  - name: perf-sentinel
    rules:
      - alert: PerfSentinelCriticalFinding
        # The second half catches a new series: it starts at 1, not 0,
        # so increase() alone misses its first finding.
        expr: |
          sum(increase(perf_sentinel_findings_total{severity="critical"}[10m])) > 0
          or
          sum(perf_sentinel_findings_total{severity="critical"}
            unless perf_sentinel_findings_total{severity="critical"} offset 10m) > 0
        for: 2m
        labels:
          severity: page
        annotations:
          summary: "perf-sentinel detected a critical performance anti-pattern"
          description: |
            At least one new critical finding in the last 10 minutes.
            Query `/api/findings?severity=critical` on the daemon for details.
```

The built-in Prometheus scrape endpoint at `/metrics` already exposes
`perf_sentinel_findings_total{type,severity,service,grouping}` as a counter, so you
do not need the query API for counting alerts. Never compare the raw counter with 0:
it only goes up, so the alert would fire until the daemon restarts. Wrap it in
`sum()` as above: since 0.18.0 the counter carries a `service` label and since
0.19.0 a `grouping` label, and an unaggregated alert fires once per pair. Use the query API to fetch the
payload (template, trace ID, suggestion) that the alert handler
includes in the notification.

### Custom Grafana dashboard via the JSON datasource

Install the Grafana JSON API datasource plugin, point it at the daemon,
and build per-service tables. Example panel query returning the 20 most
recent findings for `order-svc`:

```
URL:     http://perf-sentinel.internal:4318/api/findings
Method:  GET
Params:  service=order-svc
         limit=20
Fields:  $.finding.type,
         $.finding.severity,
         $.finding.pattern.template,
         $.finding.pattern.occurrences,
         $.finding.source_endpoint,
         $.stored_at_ms
```

Pair this with the Prometheus `/metrics` endpoint already exposed by the
daemon for time-series trends and use the query API for the list of
concrete findings the user can click into.

### SRE runbook: page on a stuck scraper

If your daemon has any opt-in scraper configured (`[green.scaphandre]`,
`[green.cloud]`, `[green.electricity_maps]`, `[pg_stat]`), a staleness in
`active_traces` or `stored_findings` growth is a strong signal that
ingestion has stalled. A bash snippet to embed in an on-call runbook:

```bash
#!/usr/bin/env bash
set -euo pipefail

DAEMON="${DAEMON:-http://127.0.0.1:4318}"
response=$(curl -sSf --max-time 3 "${DAEMON}/api/status")
uptime=$(echo "$response" | jq -r '.uptime_seconds')
traces=$(echo "$response" | jq -r '.active_traces')
findings=$(echo "$response" | jq -r '.stored_findings')

if [ "$uptime" -gt 300 ] && [ "$traces" -eq 0 ] && [ "$findings" -eq 0 ]; then
  echo "perf-sentinel daemon has been idle for ${uptime}s with no traces or findings"
  echo "Check ingestion path: OTLP endpoint, collector config, Java agent env vars"
  exit 1
fi
```

Wire this to PagerDuty or OpsGenie via the on-call escalation tool of
your choice.

## Stability contract

The query API carries a stability promise starting at v0.4.1.

**What is stable:**

- All paths listed in [Endpoint overview](#endpoint-overview).
- All fields listed in the endpoint sections above. Field names and
  shapes will not be renamed, removed or retyped in a minor release.
- Enum values (`finding.type`, `finding.severity`, `finding.confidence`,
  `io_intensity_band` and so on): existing variants remain. New
  variants may be added in minor releases. Clients must tolerate
  unknown enum values and not crash on them.
- The behavior of the error responses in
  [Error responses](#error-responses).

**What may change in a minor release:**

- New optional fields may be added to any JSON object.
- New enum variants may be added.
- New endpoints under `/api/...` may be introduced.
- Default values (e.g. `limit=100`) may be tuned if profiling shows a
  better default, but the hard cap (`1000`) will not shrink.

**What requires a major release:**

- Removing or renaming any field.
- Retyping a field (e.g. turning a number into a string).
- Shrinking the hard cap on `/api/findings?limit=`.
- Changing the authentication surface (the current contract is
  unauthenticated loopback-only by default).

**Client guidance:**

- Always tolerate unknown fields in JSON objects.
- Never parse enum variants exhaustively without a fallback branch.
- Pin the daemon version in your CI/CD manifests and review the
  `CHANGELOG.md` before bumping.

## See also

- [`docs/INTEGRATION.md`](./INTEGRATION.md) for the overall deployment
  topology.
- [`docs/CONFIGURATION.md`](./CONFIGURATION.md) for `[daemon]` and
  `[daemon.correlation]` settings.
- [`docs/design/06-INGESTION-AND-DAEMON.md`](./design/06-INGESTION-AND-DAEMON.md)
  for the daemon's internal design.
