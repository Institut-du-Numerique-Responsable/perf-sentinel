"""dd-trace-bridge: dd-trace services into the daemon or a batch run.

Redraw of the former docs/diagrams/mmd/dd-trace-bridge.mmd, checked against
docs/INTEGRATION.md ("Coming from Datadog") and the dd-trace handling of
crates/sentinel-core/src/ingest/ (otlp/mod.rs resolve_sql_statement,
effective_db_system; mod.rs SQL_DB_SYSTEMS): the guarded dd.span.Resource
read, the engine sources and the obfuscation caveat.
"""
from lib import Fig

SLUG = "dd-trace-bridge"
TITLE = "dd-trace bridge: batch and daemon paths"
DESC = ("Services instrumented with dd-trace send to the OpenTelemetry Collector's datadogreceiver, which turns "
        "their spans into OTLP and exports them to the perf-sentinel watch daemon, to an OTLP JSON file for "
        "analyze, or to Tempo or Jaeger for a tempo or jaeger-query pull, with an optional copy to Datadog; the "
        "engine reads the SQL from dd.span.Resource on a SQL engine only.")
W = 1040

TITLE_FR = "Pont dd-trace : chemins batch et daemon"
DESC_FR = ("Les services instrumentés avec dd-trace envoient leurs spans au datadogreceiver de l'OpenTelemetry "
           "Collector. Il les convertit en OTLP et les exporte vers le daemon perf-sentinel watch, vers un fichier "
           "OTLP JSON pour analyze, ou vers Tempo ou Jaeger pour une lecture par tempo ou jaeger-query, avec une "
           "copie optionnelle vers Datadog. Le moteur lit le SQL dans dd.span.Resource sur un moteur SQL seulement.")
# English label -> French label; `code` spans are never translated.
FR = {
    "Your services": "Vos services",
    "dd-trace only,": "dd-trace seul,",
    "no OpenTelemetry": "sans OpenTelemetry",
    "`DD_TRACE_AGENT_URL`": "`DD_TRACE_AGENT_URL`",
    "OTel Collector": "OTel Collector",
    "contrib distribution": "distribution contrib",
    "`datadogreceiver`": "`datadogreceiver`",
    "`:8126`, the Datadog": "`:8126`, l'API de traces",
    "Agent trace intake;": "de l'Agent Datadog ;",
    "dd-trace spans to OTLP": "spans dd-trace vers OTLP",
    "alpha in collector-contrib": "alpha dans\ncollector-contrib",
    "Datadog": "Datadog",
    "optional, in parallel": "optionnel, en parallèle",
    "Daemon": "Daemon",
    "streaming": "en continu",
    "`otlp` exporter": "exporter `otlp`",
    "`perf-sentinel watch`": "`perf-sentinel watch`",
    "OTLP `:4317`, `:4318`": "OTLP `:4317`, `:4318`",
    "Live findings": "Findings en direct",
    "`/metrics`, query API,": "`/metrics`, API de requête,",
    "cross-trace correlations": "corrélations entre traces",
    "Batch": "Batch",
    "report or CI gate: text, JSON, SARIF, HTML": "rapport ou gate de CI : texte, JSON, SARIF, HTML",
    "`file` exporter": "exporter `file`",
    "OTLP JSON dump": "Dump OTLP JSON",
    "one request or NDJSON": "une requête ou du NDJSON",
    "`analyze --input`": "`analyze --input`",
    "auto-detected since v0.9.5": "détection automatique,\ndepuis la v0.9.5",
    "Tempo or Jaeger exporter": "exporter Tempo ou Jaeger",
    "Tempo or Jaeger": "Tempo ou Jaeger",
    "trace backend": "backend de traces",
    "`perf-sentinel tempo`": "`perf-sentinel tempo`",
    "or `jaeger-query`, `--lookback`": "ou `jaeger-query`, `--lookback`",
    "What the engine reads": "Ce que lit le moteur",
    "SQL from `dd.span.Resource`, only on a SQL engine named by `db.system.name`, `db.system` or `db.type`,":
        "le SQL de `dd.span.Resource`, seulement sur un moteur SQL nommé par `db.system.name`, `db.system` ou `db.type`,",
    "non-blank and with no HTTP signal; otherwise the span is never fed to the SQL tokenizer":
        "non vide et sans signal HTTP ; sinon le span ne passe jamais par le tokenizer SQL",
    "literals arrive already `?`: an N+1 can read as redundant, set `sanitizer_aware_classification` to `\"strict\"`":
        "les littéraux arrivent déjà en `?` : un N+1 peut passer pour redondant, réglez `sanitizer_aware_classification` à `\"strict\"`",
    "a fixed `Datadog` scope and no `code.*`: no framework-specific fix":
        "un scope `Datadog` fixe et aucun `code.*` : pas de correctif propre au framework",
}


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    c3, c3w = 512, 256
    c4, c4w = 760, 248

    # Optional Datadog tee (INTEGRATION.md collector config).
    dd = f.node(c3 + 20, 24, c3w - 40, [("name", "Datadog"), ("body", "optional, in parallel")],
                kind="soft")

    # Daemon path.
    zb_y = dd[1] + dd[3] + 32
    wy = zb_y + 64
    watch = f.node(c3 + 20, wy, c3w - 40, [("tag", "`otlp` exporter"), ("name", "`perf-sentinel watch`"),
                                           ("mono", "OTLP `:4317`, `:4318`")])
    live = f.node(c4 + 12, wy, c4w - 32, [("name", "Live findings"), ("body", "`/metrics`, query API,"),
                                          ("body", "cross-trace correlations")], h=watch[3])
    zbb = wy + watch[3] + 24
    f.zone(c3, zb_y, 1008 - c3, zbb - zb_y, "Daemon", "streaming")

    # Batch paths.
    zc_y = zbb + 32
    by = zc_y + 64
    dump = f.node(c3 + 20, by, c3w - 40, [("tag", "`file` exporter"), ("name", "OTLP JSON dump"),
                                          ("body", "one request or NDJSON")])
    ana = f.node(c4 + 12, by, c4w - 32, [("name", "`analyze --input`"), ("body", "auto-detected since v0.9.5")],
                 h=dump[3])
    by2 = by + dump[3] + 20
    back = f.node(c3 + 20, by2, c3w - 40, [("tag", "Tempo or Jaeger exporter"), ("name", "Tempo or Jaeger"),
                                           ("body", "trace backend")])
    pull = f.node(c4 + 12, by2, c4w - 32, [("name", "`perf-sentinel tempo`"),
                                           ("body", "or `jaeger-query`, `--lookback`")], h=back[3])
    zcb = by2 + back[3] + 24
    f.zone(c3, zc_y, 1008 - c3, zcb - zc_y, "Batch", "report or CI gate: text, JSON, SARIF, HTML")

    # The collector and the services.
    wm = watch[1] + watch[3] / 2
    dm = dump[1] + dump[3] / 2
    ry = int(wm - 28) // 4 * 4
    rh = int(dm + 28 - ry) // 4 * 4 + 4
    recv = f.node(252, ry, 216, [
        ("name", "`datadogreceiver`"), ("body", "`:8126`, the Datadog"), ("body", "Agent trace intake;"),
        ("body", "dd-trace spans to OTLP"), ("gap", 4), ("note", "alpha in collector-contrib"),
    ], kind="focal", h=rh)
    f.zone(232, ry - 64, 256, rh + 88, "OTel Collector", "contrib distribution")
    rm = recv[1] + recv[3] / 2
    svc_lines = [("name", "Your services"), ("body", "dd-trace only,"), ("body", "no OpenTelemetry"),
                 ("mono", "`DD_TRACE_AGENT_URL`")]
    svc = f.node(32, int(rm - f.height(svc_lines) / 2) // 4 * 4, 184, svc_lines)

    # Wires.
    f.wire([(svc[0] + svc[2], rm), (252, rm)])
    rr = 468
    f.wire([(rr, recv[1] + 12), (496, recv[1] + 12), (496, dd[1] + dd[3] / 2), (c3 + 20, dd[1] + dd[3] / 2)],
           dashed=True)
    f.wire([(rr, wm), (c3 + 20, wm)])
    f.wire([(rr, dm), (c3 + 20, dm)])
    bm = back[1] + back[3] / 2
    f.wire([(rr, recv[1] + recv[3] - 12), (496, recv[1] + recv[3] - 12), (496, bm), (c3 + 20, bm)])
    for a, b in ((watch, live), (dump, ana), (back, pull)):
        m = a[1] + a[3] / 2
        f.wire([(a[0] + a[2], m), (b[0], m)])

    # What the engine reads (otlp/mod.rs resolve_sql_statement, effective_db_system).
    eng = f.node(32, zcb + 32, 976, [
        ("name", "What the engine reads"),
        ("body", "SQL from `dd.span.Resource`, only on a SQL engine named by `db.system.name`, `db.system` or `db.type`,"),
        ("body", "non-blank and with no HTTP signal; otherwise the span is never fed to the SQL tokenizer"),
        ("body", "literals arrive already `?`: an N+1 can read as redundant, set `sanitizer_aware_classification` to `\"strict\"`"),
        ("body", "a fixed `Datadog` scope and no `code.*`: no framework-specific fix"),
    ])
    H = eng[1] + eng[3] + 24
    return f.svg(W, H, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
