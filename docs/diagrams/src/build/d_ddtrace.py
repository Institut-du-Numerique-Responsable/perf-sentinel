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
# The engine notes (otlp/mod.rs resolve_sql_statement; INTEGRATION.md, Coming from Datadog;
# detect/sanitizer_aware.rs classify_sanitized_sql_group_strict, high_occurrence).
READS = ("SQL from a non-blank `dd.span.Resource`,\nonly on a SQL engine named by `db.system.name`,\n"
         "`db.system` or `db.type`, with no HTTP signal;\notherwise the resource is ignored")
LITERALS = ("literals arrive already `?`: an N+1 can read as redundant, and\nsetting "
            "`sanitizer_aware_classification` to `\"strict\"` recovers it\nonly from 3× "
            "`n_plus_one_threshold` identical queries, 15 by default")
SCOPE = "a fixed `Datadog` scope and no `code.*`: no framework-specific fix"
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
    "`/metrics`, query API": "`/metrics`, API de requête",
    "Cross-trace correlations": "Corrélations entre traces",
    "opt-in through": "à activer dans",
    "`[daemon.correlation]`": "`[daemon.correlation]`",
    "Batch": "Batch",
    "report or CI gate: text, JSON, SARIF, HTML": "rapport ou gate de CI : texte, JSON, SARIF, HTML",
    "`file` exporter": "exporter `file`",
    "OTLP JSON dump": "Dump OTLP JSON",
    "single object or NDJSON": "un seul objet ou du NDJSON",
    "`analyze --input`": "`analyze --input`",
    "auto-detected since v0.9.5": "détection automatique,\ndepuis la v0.9.5",
    "Tempo or Jaeger": "Tempo ou Jaeger",
    "trace backend": "backend de traces",
    "`perf-sentinel tempo`": "`perf-sentinel tempo`",
    "or `jaeger-query`, `--lookback`": "ou `jaeger-query`, `--lookback`",
    "What the engine reads": "Ce que lit le moteur",
    READS: "le SQL de `dd.span.Resource` s'il n'est pas vide,\nseulement sur un moteur SQL nommé par\n"
           "`db.system.name`, `db.system` ou `db.type`,\net sans signal HTTP ; sinon la ressource est ignorée",
    "What the bridge loses": "Ce que perd le pont",
    LITERALS: "les littéraux arrivent déjà en `?` : un N+1 peut passer pour redondant,\net "
              "`sanitizer_aware_classification` à `\"strict\"` ne le retrouve qu'à partir\nde 3× "
              "`n_plus_one_threshold` requêtes identiques, 15 par défaut",
    SCOPE: "un scope `Datadog` fixe et aucun `code.*` : pas de correctif propre au framework",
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
    live = f.node(c4 + 12, wy, c4w - 32, [("name", "Live findings"), ("body", "`/metrics`, query API")],
                  h=watch[3])
    # Off by default (config [daemon.correlation]), dashed as in the daemon figure.
    corr = f.node(c4 + 12, live[1] + live[3] + 24, c4w - 32, [
        ("name", "Cross-trace correlations"), ("body", "opt-in through"), ("mono", "`[daemon.correlation]`"),
    ], kind="soft")
    f.wire([(live[0] + live[2] / 2, live[1] + live[3]), (corr[0] + corr[2] / 2, corr[1])], dashed=True)
    zbb = corr[1] + corr[3] + 24
    f.zone(c3, zb_y, 1008 - c3, zbb - zb_y, "Daemon", "streaming")

    # Batch paths.
    zc_y = zbb + 32
    by = zc_y + 64
    dump = f.node(c3 + 20, by, c3w - 40, [("tag", "`file` exporter"), ("name", "OTLP JSON dump"),
                                          ("body", "single object or NDJSON")])
    ana = f.node(c4 + 12, by, c4w - 32, [("name", "`analyze --input`"), ("body", "auto-detected since v0.9.5")],
                 h=dump[3])
    by2 = by + dump[3] + 20
    # Both ingest OTLP; the Collector's own jaeger exporter was removed upstream.
    back = f.node(c3 + 20, by2, c3w - 40, [("tag", "`otlp` exporter"), ("name", "Tempo or Jaeger"),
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

    # What the engine reads, then what the bridge strips before it gets there.
    reads_l = [("name", "What the engine reads"), ("body", READS)]
    loses_l = [("name", "What the bridge loses"), ("body", LITERALS), ("gap", 6), ("body", SCOPE)]
    # Pad the shorter text so both headings sit on one line.
    reads_l.append(("gap", max(0, f.content(f.lines(loses_l)) - f.content(f.lines(reads_l)))))
    eh = max(f.height(reads_l), f.height(loses_l))
    f.node(32, zcb + 32, 400, reads_l, h=eh)
    f.node(452, zcb + 32, 556, loses_l, h=eh)
    fig_h = zcb + 32 + eh + 24
    return f.svg(W, fig_h, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
