"""query-api: who calls the daemon's HTTP port, every route, and what it reads.

Redraw of the former docs/diagrams/mmd/query-api.mmd, checked against
crates/sentinel-core/src/daemon/query_api/mod.rs (query_api_router),
daemon/listeners.rs (build_http_router), crates/sentinel-cli/src (query, ack,
monitor, tui_launch) and docs/QUERY-API.md: the full current route list,
the read gate and the large-read pool.
"""
from lib import Fig

SLUG = "query-api"
TITLE = "Daemon query API architecture"
DESC = ("The CLI, the two TUIs, the HTML live mode, a pipe into report, the alert webhook and Prometheus call the "
        "daemon's port 4318; the query API serves eleven reads and three writes from the findings and traces "
        "stores, the trace window, the correlator, the detection ledger, the ack and incident stores and the "
        "metrics, behind optional keys and a pool of eight large reads, beside OTLP ingest, /metrics and /health.")
W = 1040

# Code constants the figure draws, checked against the Rust sources by build.py.
MAX_FINDINGS = 1000
DETECTIONS_PAGE = 1000
DETECTIONS_MAX = 5000
LARGE_READS = 8
MAX_ACKS = 10_000
RUST_INPUTS = {
    "crates/sentinel-core/src/daemon/query_api/mod.rs": {
        "MAX_FINDINGS_LIMIT": MAX_FINDINGS,
        "DEFAULT_DETECTIONS_LIMIT": DETECTIONS_PAGE,
        "MAX_DETECTIONS_LIMIT": DETECTIONS_MAX,
        "MAX_LARGE_READS_IN_FLIGHT": LARGE_READS,
    },
    "crates/sentinel-core/src/daemon/ack.rs": {"MAX_ACTIVE_ACKS": MAX_ACKS},
}
L_FINDINGS = f"`FindingsStore`, {MAX_FINDINGS:,} at most"
L_DETECTIONS = f"ledger, pages of {DETECTIONS_PAGE:,} by default (max {DETECTIONS_MAX:,})"
L_LARGE = f"{LARGE_READS} large reads at once, then 503"
L_ACKS = f"JSONL, {MAX_ACKS:,} active at most"

TITLE_FR = "Architecture de l'API de requête du daemon"
DESC_FR = ("La CLI, les deux TUI, le mode HTML en direct, un pipe vers report, le webhook d'alerte et Prometheus "
           "appellent le port 4318 du daemon. L'API de requête y sert onze lectures et trois écritures, tirées des "
           "stores de findings et de traces, de la fenêtre de traces, du corrélateur, du registre de détections, "
           "des stores d'acks et d'incidents et des métriques, derrière des clés optionnelles et un pool de huit "
           "lectures lourdes, à côté de l'ingestion OTLP, de /metrics et de /health.")
# English label -> French label; `code` spans are never translated.
FR = {
    "Clients": "Clients",
    "every call goes to `:4318`": "tous les appels vont sur `:4318`",
    "`perf-sentinel query`": "`perf-sentinel query`",
    "`findings`, `explain`,": "`findings`, `explain`,",
    "`correlations`, `status`,": "`correlations`, `status`,",
    "`incidents`: text or JSON": "`incidents` : texte ou JSON",
    "`query inspect`": "`query inspect`",
    "TUI on `/api/findings`, then": "TUI sur `/api/findings`, puis",
    "`/api/explain/{trace_id}`,": "`/api/explain/{trace_id}`,",
    "`/api/correlations` and": "`/api/correlations` et",
    "`/api/export/report`;": "`/api/export/report` ;",
    "key `a` acks, `u` revokes": "touche `a` pour acquitter,\n`u` pour révoquer",
    "`query monitor`": "`query monitor`",
    "TUI on the export, energy,": "TUI sur l'export, l'énergie,",
    "status, config, incidents": "le statut, la config,\nles incidents",
    "`ack create`, `revoke`, `list`": "`ack create`, `revoke`, `list`",
    "CLI on the ack routes": "CLI sur les routes d'ack",
    "HTML live mode": "Mode HTML en direct",
    "`report --daemon-url`": "`report --daemon-url`",
    "Ack and Revoke buttons": "boutons Ack et Revoke",
    "Snapshot to HTML": "Instantané en HTML",
    "`report --input -`": "`report --input -`",
    "fed by `/api/export/report`": "nourri par `/api/export/report`",
    "Alert webhook": "Webhook d'alerte",
    "`POST /api/incidents`": "`POST /api/incidents`",
    "freezes a window of findings": "fige une fenêtre de findings",
    "Prometheus, probes": "Prometheus, sondes",
    "`GET /metrics`": "`GET /metrics`",
    "`GET /health`": "`GET /health`",
    "HTTP server on `:4318`": "Serveur HTTP sur `:4318`",
    "a `Host` check on a loopback bind or with `allowed_hosts`, one-minute timeout":
        "une vérification de `Host` en loopback ou avec `allowed_hosts`, délai d'une minute",
    "Reads": "Lectures",
    "`GET /api/findings`": "`GET /api/findings`",
    L_FINDINGS: f"`FindingsStore`, {MAX_FINDINGS:_} au plus".replace("_", " "),
    "`GET /api/findings/{trace_id}`": "`GET /api/findings/{trace_id}`",
    "`FindingsStore`": "`FindingsStore`",
    "`GET /api/explain/{trace_id}`": "`GET /api/explain/{trace_id}`",
    "`TraceWindow`, live traces": "`TraceWindow`, traces en cours",
    "`GET /api/correlations`": "`GET /api/correlations`",
    "correlator": "corrélateur",
    "`GET /api/detections`": "`GET /api/detections`",
    L_DETECTIONS: f"registre, pages de {DETECTIONS_PAGE:_} par défaut ({DETECTIONS_MAX:_} au plus)".replace("_", " "),
    "`GET /api/export/report`": "`GET /api/export/report`",
    "every store; empty report until a batch": "tous les stores ; rapport vide avant le premier lot",
    "`GET /api/status`": "`GET /api/status`",
    "`MetricsState`": "`MetricsState`",
    "`GET /api/config`": "`GET /api/config`",
    "effective `[daemon]`": "`[daemon]` effectif",
    "`GET /api/energy`": "`GET /api/energy`",
    "energy backends, health": "sources d'énergie, santé",
    "`GET /api/acks`": "`GET /api/acks`",
    "`AckStore`, TOML on request": "`AckStore`, TOML sur demande",
    "`GET /api/incidents`": "`GET /api/incidents`",
    "`IncidentStore`": "`IncidentStore`",
    "Writes": "Écritures",
    "`AckStore`": "`AckStore`",
    "Always on": "Toujours actifs",
    "outside the query API": "hors de l'API de requête",
    "`POST /v1/traces`": "`POST /v1/traces`",
    "OTLP ingest": "ingestion OTLP",
    "Prometheus": "Prometheus",
    "liveness": "vivacité",
    "Gates": "Contrôles d'accès",
    "`api_enabled = false` drops `/api/*`": "`api_enabled = false` retire `/api/*`",
    "write keys: `[daemon.ack] api_key`,": "clés d'écriture : `[daemon.ack] api_key`,",
    "`[daemon.incidents] api_key`": "`[daemon.incidents] api_key`",
    "`read_api_key` opens the two GETs they gate:": "`read_api_key` ouvre les deux GET qu'elles gardent :",
    "`/api/acks`, `/api/incidents`, no writes": "`/api/acks`, `/api/incidents`, sans écriture",
    "`require_read_key`: every GET keyed": "`require_read_key` : clé pour chaque GET",
    L_LARGE: f"{LARGE_READS} lectures lourdes à la fois, puis 503",
    "large: findings, detections,": "lourdes : findings, détections,",
    "correlations, export": "corrélations, export",
    "reads, writes": "lit, écrit",
    "Daemon state": "État du daemon",
    "the worker fills the stores, the event loop `TraceWindow`; the listeners feed `MetricsState` too; acks and incidents come over HTTP":
        "le worker remplit les stores, la boucle `TraceWindow` ; les listeners alimentent aussi `MetricsState` ; acks et incidents arrivent par HTTP",
    "ring, `max_retained_findings`": "buffer circulaire,\n`max_retained_findings`",
    "`TracesStore`": "`TracesStore`",
    "masked span trees": "arbres de spans masqués",
    "live traces, LRU and TTL": "traces en cours, LRU et TTL",
    "`CrossTraceCorrelator`": "`CrossTraceCorrelator`",
    "`[daemon.correlation]`": "`[daemon.correlation]`",
    "Detection ledger": "Registre de détections",
    "`[daemon.detections]`": "`[daemon.detections]`",
    L_ACKS: f"JSONL, {MAX_ACKS:_} actifs au plus".replace("_", " "),
    "plus the TOML acks, TOML wins": "et les acks TOML,\nqui priment",
    "`[daemon.incidents]`": "`[daemon.incidents]`",
    "counters, gauges, uptime": "compteurs, jauges, uptime",
}


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    xs = (52, 292, 532, 772)

    # Clients (sentinel-cli query.rs, monitor.rs, tui_launch.rs, ack.rs; report --daemon-url).
    clients = [
        [[("name", "`perf-sentinel query`"), ("body", "`findings`, `explain`,"),
          ("body", "`correlations`, `status`,"), ("body", "`incidents`: text or JSON")],
         [("name", "`query inspect`"), ("body", "TUI on `/api/findings`, then"),
          ("body", "`/api/explain/{trace_id}`,"), ("body", "`/api/correlations` and"),
          ("body", "`/api/export/report`;"), ("body", "key `a` acks, `u` revokes")],
         [("name", "`query monitor`"), ("body", "TUI on the export, energy,"),
          ("body", "status, config, incidents")],
         [("name", "`ack create`, `revoke`, `list`"), ("body", "CLI on the ack routes")]],
        [[("name", "HTML live mode"), ("mono", "`report --daemon-url`"), ("body", "Ack and Revoke buttons")],
         [("name", "Snapshot to HTML"), ("mono", "`report --input -`"), ("body", "fed by `/api/export/report`")],
         [("name", "Alert webhook"), ("mono", "`POST /api/incidents`"), ("body", "freezes a window of findings")],
         [("name", "Prometheus, probes"), ("mono", "`GET /metrics`"), ("mono", "`GET /health`")]],
    ]
    y = 88
    for row in clients:
        h = max(f.height(lines) for lines in row)
        for x, lines in zip(xs, row):
            f.node(x, y, 216, lines, h=h)
        y += h + 20
    z1b = y - 20 + 24
    f.zone(32, 24, 976, z1b - 24, "Clients", "every call goes to `:4318`")

    # HTTP server (listeners.rs build_http_router, query_api_router).
    z2 = z1b + 32
    sy = z2 + 64
    reads = f.node(52, sy, 560, [
        ("name", "Reads"), ("gap", 2),
        ("row", "body", "`GET /api/findings`", "body", L_FINDINGS),
        ("row", "body", "`GET /api/findings/{trace_id}`", "body", "`FindingsStore`"),
        ("row", "body", "`GET /api/explain/{trace_id}`", "body", "`TraceWindow`, live traces"),
        ("row", "body", "`GET /api/correlations`", "body", "correlator"),
        ("row", "body", "`GET /api/detections`", "body", L_DETECTIONS),
        ("row", "body", "`GET /api/export/report`", "body", "every store; empty report until a batch"),
        ("row", "body", "`GET /api/status`", "body", "`MetricsState`"),
        ("row", "body", "`GET /api/config`", "body", "effective `[daemon]`"),
        ("row", "body", "`GET /api/energy`", "body", "energy backends, health"),
        ("row", "body", "`GET /api/acks`", "body", "`AckStore`, TOML on request"),
        ("row", "body", "`GET /api/incidents`", "body", "`IncidentStore`"),
    ], kind="focal")
    outside = f.node(52, reads[1] + reads[3] + 20, 560, [
        ("name", "Always on"), ("body", "outside the query API"), ("gap", 2),
        ("row", "body", "`POST /v1/traces`", "body", "OTLP ingest"),
        ("row", "body", "`GET /metrics`", "body", "Prometheus"),
        ("row", "body", "`GET /health`", "body", "liveness"),
    ])
    writes = f.node(636, sy, 352, [
        ("name", "Writes"), ("gap", 2),
        ("mono", "`POST`, `DELETE`"),
        ("mono", "`/api/findings/{signature}/ack`"),
        ("body", "`AckStore`"),
        ("gap", 4),
        ("mono", "`POST /api/incidents`"),
        ("body", "`IncidentStore`"),
    ])
    gates = f.node(636, writes[1] + writes[3] + 20, 352, [
        ("name", "Gates"),
        ("body", "`api_enabled = false` drops `/api/*`"),
        ("body", "write keys: `[daemon.ack] api_key`,"),
        ("body", "`[daemon.incidents] api_key`"),
        ("body", "`read_api_key` opens the two GETs they gate:"),
        ("body", "`/api/acks`, `/api/incidents`, no writes"),
        ("body", "`require_read_key`: every GET keyed"),
        ("body", L_LARGE),
        ("body", "large: findings, detections,"),
        ("body", "correlations, export"),
    ])
    z2b = max(outside[1] + outside[3], gates[1] + gates[3]) + 24
    f.zone(32, z2, 976, z2b - z2, "HTTP server on `:4318`",
           "a `Host` check on a loopback bind or with `allowed_hosts`, one-minute timeout")
    f.wire([(860, z1b), (860, z2)])

    # Daemon state (mod.rs run, query_api/mod.rs QueryApiState).
    z3 = z2b + 32
    ty = z3 + 64
    state = [
        [([("name", "`FindingsStore`"), ("body", "ring, `max_retained_findings`")], "step"),
         ([("name", "`TracesStore`"), ("body", "masked span trees")], "step"),
         ([("name", "`TraceWindow`"), ("body", "live traces, LRU and TTL")], "step"),
         ([("name", "`CrossTraceCorrelator`"), ("body", "`[daemon.correlation]`")], "soft")],
        [([("name", "Detection ledger"), ("body", "`[daemon.detections]`")], "step"),
         ([("name", "`AckStore`"), ("body", L_ACKS), ("body", "plus the TOML acks, TOML wins")], "step"),
         ([("name", "`IncidentStore`"), ("body", "`[daemon.incidents]`")], "soft"),
         ([("name", "`MetricsState`"), ("body", "counters, gauges, uptime")], "step")],
    ]
    y = ty
    for row in state:
        h = max(f.height(lines) for lines, _ in row)
        for x, (lines, kind) in zip(xs, row):
            f.node(x, y, 216, lines, kind=kind, h=h)
        y += h + 20
    z3b = y - 20 + 24
    f.zone(32, z3, 976, z3b - z3, "Daemon state", "the worker fills the stores, the event loop `TraceWindow`; the listeners feed `MetricsState` too; acks and incidents come over HTTP")
    f.wire([(860, z2b), (860, z3)])
    f.label(850, (z2b + z3) / 2, "reads, writes", anchor="end")

    H = z3b + 24
    return f.svg(W, H, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
