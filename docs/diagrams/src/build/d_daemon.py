"""daemon: the streaming daemon, from the listeners to the stores.

Redraw of the former docs/diagrams/mmd/daemon.mmd, checked against
crates/sentinel-core/src/daemon/ (mod.rs run, event_loop.rs, listeners.rs,
mem_pressure.rs, sampling.rs, findings_store.rs, traces_store.rs,
detection_ledger.rs, archive.rs, hub_export.rs): configurable queues, the
memory guard, the four select! arms, the worker's steps and every output.
"""
from lib import Fig

SLUG = "daemon"
TITLE = "Daemon streaming architecture"
DESC = ("Three listeners feed an ingest queue; one tokio select! loop samples, normalizes and windows the spans, "
        "then hands evicted or expired traces to a single analysis worker without waiting, shedding a batch when "
        "the queue is full; the worker detects, scores and stamps, then writes to stdout, the findings and traces "
        "stores, the metrics, the detection ledger and the opt-in correlator, Hub export and archive, which the "
        "HTTP port serves back.")
W = 1040

# Code constants the figure draws, checked against the Rust sources by build.py.
GRPC_STREAMS = 256
GRPC_REQUESTS = 32
RUST_INPUTS = {
    "crates/sentinel-core/src/daemon/listeners.rs": {
        "GRPC_MAX_CONCURRENT_STREAMS": GRPC_STREAMS,
        "GRPC_MAX_CONCURRENT_REQUESTS": GRPC_REQUESTS,
    },
}
L_GRPC = (f"{GRPC_STREAMS} streams,", f"{GRPC_REQUESTS} requests at once")

TITLE_FR = "Architecture du daemon en streaming"
DESC_FR = ("Trois listeners alimentent une file d'ingestion. Une seule boucle tokio select! échantillonne, normalise "
           "et range les spans dans la fenêtre, puis confie les traces évincées ou expirées à un worker d'analyse "
           "unique sans l'attendre, et déleste un lot quand la file est pleine. Le worker détecte, calcule les "
           "scores et estampille les findings, puis écrit sur stdout, dans les stores de findings et de traces, les "
           "métriques, le registre de détections et, sur option, le corrélateur, l'export vers le Hub et l'archive, "
           "que le port HTTP sert ensuite.")
# English label -> French label; `code` spans are never translated.
FR = {
    "Ingest": "Ingestion",
    "each request capped by `max_payload_size`; dashed: off by default":
        "chaque requête plafonnée par `max_payload_size` ; en pointillé : désactivé par défaut",
    "OTLP gRPC": "OTLP gRPC",
    L_GRPC[0]: f"{GRPC_STREAMS} flux,",
    L_GRPC[1]: f"{GRPC_REQUESTS} requêtes à la fois",
    "OTLP HTTP": "OTLP HTTP",
    "`POST /v1/traces` on `:4318`": "`POST /v1/traces` sur `:4318`",
    "same port as `/metrics`,": "même port que `/metrics`,",
    "`/health` and `/api/*`": "`/health` et `/api/*`",
    "JSON socket": "Socket JSON",
    "NDJSON lines, Unix only": "lignes NDJSON, Unix seulement",
    "Memory guard": "Garde-fou mémoire",
    "above the cgroup v2 mark,": "au-delà du seuil cgroup v2,",
    "the listeners refuse work": "les listeners refusent\nles requêtes",
    "Event loop": "Boucle d'événements",
    "one `tokio::select!`, four arms": "un seul `tokio::select!`, quatre branches",
    "Receive a batch": "Recevoir un lot",
    "events, source context": "événements, contexte source",
    "and stitch records": "et relevés de recousage",
    "Sample, normalize": "Échantillonner,\nnormaliser",
    "one verdict per `trace_id`": "un verdict par `trace_id`",
    "against `sampling_rate`;": "selon `sampling_rate` ;",
    "normalized outside the lock": "normalisés hors du verrou",
    "`TraceWindow`": "`TraceWindow`",
    "LRU": "LRU",
    "cap": "max",
    "TTL": "TTL",
    "swept every TTL/2": "balayée toutes les TTL/2",
    "(100 ms at least)": "(100 ms au moins)",
    "Hand off": "Passage au worker",
    "`try_reserve`: never waits;": "`try_reserve` : n'attend jamais ;",
    "an accepted batch leaves": "un lot accepté part avec",
    "with the carbon context": "le contexte carbone",
    "of that moment;": "du moment ;",
    "queue full or worker gone:": "si la file est pleine ou\nle worker arrêté, le lot",
    "the batch is shed, counted": "est délesté et compté",
    "Shutdown": "Arrêt",
    "SIGINT or SIGTERM: stop the listeners and scrapers,": "SIGINT ou SIGTERM : arrêt des listeners et des scrapers,",
    "drain the queue and the window, wait for the worker": "vidage de la file et de la fenêtre, attente du worker",
    "Energy and intensity": "Énergie et intensité",
    "`[green.*]` scrapers, background": "scrapers `[green.*]`,\nen tâche de fond",
    "Energy, first that answers": "Énergie, par priorité",
    "Alumet, Scaphandre, Kepler,": "Alumet, Scaphandre, Kepler,",
    "Redfish, cloud SPECpower": "Redfish, cloud SPECpower",
    "Grid intensity": "Intensité du réseau\nélectrique",
    "8 grid operator feeds,": "8 flux de gestionnaires\nde réseau,",
    "then Electricity Maps": "puis Electricity Maps",
    "Sources": "Sources",
    "Analysis worker": "Worker d'analyse",
    "one tokio task, off the loop": "une seule tâche tokio, hors de la boucle",
    "`analysis_queue_capacity`, FIFO": "`analysis_queue_capacity`, FIFO",
    "`process_traces`": "`process_traces`",
    "1 · detect: the seven detectors, cross-trace slow, passes below threshold":
        "1 · détecter : sept détecteurs, lenteur entre traces, passages sous le seuil",
    "2 · cross-batch slow window, when `slow_query_window_minutes` is set":
        "2 · fenêtre de lenteur entre lots, si `slow_query_window_minutes` est défini",
    "3 · score, unless `[green] enabled = false`": "3 · calculer les scores, sauf avec `[green] enabled = false`",
    "4 · stamp confidence and signature, then write out": "4 · estampiller confiance et signature, puis écrire",
    "Fail loud": "Échec visible",
    "the worker stops: the loop exits": "le worker s'arrête : la boucle se termine",
    "`AnalysisWorkerStopped`": "`AnalysisWorkerStopped`",
    "for the supervisor to restart": "pour que le superviseur relance le daemon",
    "Outputs": "Sorties",
    "each analyzed batch": "chaque lot analysé",
    "stdout": "stdout",
    "NDJSON findings": "findings en NDJSON",
    "`findings_stdout`": "`findings_stdout`",
    "`FindingsStore`": "`FindingsStore`",
    "ring, oldest out first": "buffer circulaire :\nle plus ancien sort",
    "`max_retained_findings`": "`max_retained_findings`",
    "`TracesStore`": "`TracesStore`",
    "masked span trees": "arbres de spans masqués",
    "`max_retained_traces`": "`max_retained_traces`",
    "`MetricsState`": "`MetricsState`",
    "counters and gauges": "compteurs et jauges",
    "`GET /metrics`": "`GET /metrics`",
    "Detection ledger": "Registre de détections",
    "per-day counts per signature": "comptes par jour\net par signature",
    "`[daemon.detections]`": "`[daemon.detections]`",
    "Cross-trace correlator": "Corrélateur entre traces",
    "pairs across services": "paires entre services",
    "`[daemon.correlation]`": "`[daemon.correlation]`",
    "Hub export": "Export vers le Hub",
    "findings, detections,": "findings, détections,",
    "correlations, incidents": "corrélations, incidents",
    "`[daemon.hub_export]`": "`[daemon.hub_export]`",
    "Report archive": "Archive des rapports",
    "one NDJSON report per window": "un rapport NDJSON par fenêtre",
    "`[daemon.archive]`": "`[daemon.archive]`",
    "reads": "lectures",
    "HTTP reads on `:4318`": "Lectures HTTP sur `:4318`",
    "`/metrics` reads `MetricsState`; `/api/*` reads the stores, the window, the correlator and the ledger,":
        "`/metrics` lit `MetricsState` ; `/api/*` lit les stores, la fenêtre, le corrélateur et le registre,",
    "plus the acks (JSONL and TOML) and the incidents: see the query API figure":
        "ainsi que les acks (JSONL et TOML) et les incidents : voir la figure de l'API de requête",
}


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    xs = (52, 292, 532, 772)

    # Ingest: three listeners and the memory guard (listeners.rs, mem_pressure.rs).
    ingest = [
        ([("name", "OTLP gRPC"), ("mono", "`:4317`"), ("body", L_GRPC[0]), ("body", L_GRPC[1])], "step"),
        ([("name", "OTLP HTTP"), ("mono", "`POST /v1/traces` on `:4318`"),
          ("body", "same port as `/metrics`,"), ("body", "`/health` and `/api/*`")], "step"),
        ([("name", "JSON socket"), ("mono", "`/tmp/perf-sentinel.sock`"), ("body", "NDJSON lines, Unix only")], "step"),
        ([("name", "Memory guard"), ("mono", "`memory_high_water_pct`"),
          ("body", "above the cgroup v2 mark,"), ("body", "the listeners refuse work")], "soft"),
    ]
    ih = max(f.height(lines) for lines, _ in ingest)
    for x, (lines, kind) in zip(xs, ingest):
        f.node(x, 88, 216, lines, kind=kind, h=ih)
    z1b = 88 + ih + 24
    f.zone(32, 24, 976, z1b - 24, "Ingest", "each request capped by `max_payload_size`; dashed: off by default")

    # Event loop (event_loop.rs drive_event_loop, ingest_event_batch, enqueue_for_analysis).
    z2 = z1b + 32
    ly = z2 + 64
    lw = 200
    lx = (52, 276, 500)
    row1 = [
        [("name", "Receive a batch"), ("mono", "`ingest_queue_capacity`"),
         ("body", "events, source context"), ("body", "and stitch records")],
        [("name", "Sample, normalize"), ("body", "one verdict per `trace_id`"),
         ("body", "against `sampling_rate`;"), ("body", "normalized outside the lock")],
        [("name", "`TraceWindow`"), ("gap", 2),
         ("row", "body", "`max_active_traces`", "body", "LRU"),
         ("row", "body", "`max_events_per_trace`", "body", "cap"),
         ("row", "body", "`trace_ttl_ms`", "body", "TTL"),
         ("body", "swept every TTL/2"), ("body", "(100 ms at least)")],
    ]
    rh = max(f.height(lines) for lines in row1)
    a, b, c = (f.node(x, ly, lw, lines, h=rh) for x, lines in zip(lx, row1))
    hy = ly + rh + 28
    hand = f.node(lx[2], hy, lw, [
        ("name", "Hand off"), ("body", "`try_reserve`: never waits;"),
        ("body", "an accepted batch leaves"), ("body", "with the carbon context"),
        ("body", "of that moment;"),
        ("body", "queue full or worker gone:"), ("body", "the batch is shed, counted"),
    ])
    stop = f.node(lx[0], hy, lx[2] - 24 - lx[0], [
        ("name", "Shutdown"),
        ("body", "SIGINT or SIGTERM: stop the listeners and scrapers,"),
        ("body", "drain the queue and the window, wait for the worker"),
    ])
    z2b = max(hand[1] + hand[3], stop[1] + stop[3]) + 24
    f.zone(32, z2, 688, z2b - z2, "Event loop", "one `tokio::select!`, four arms")
    mid = ly + rh / 2
    f.wire([(a[0] + lw, mid), (b[0], mid)])
    f.wire([(b[0] + lw, mid), (c[0], mid)])
    f.wire([(c[0] + lw / 2, c[1] + rh), (c[0] + lw / 2, hand[1])])
    f.wire([(152, z1b), (152, z2)])

    # Energy and intensity sources (mod.rs setup_*_scraper, event_loop.rs build_tick_ctx).
    ex = 752
    en = f.node(ex + 20, ly, 216, [
        ("name", "Energy and intensity"), ("body", "`[green.*]` scrapers, background"),
        ("gap", 4), ("tag", "Energy, first that answers"),
        ("bodyink", "Alumet, Scaphandre, Kepler,"), ("bodyink", "Redfish, cloud SPECpower"),
        ("gap", 4), ("tag", "Grid intensity"),
        ("bodyink", "8 grid operator feeds,"), ("bodyink", "then Electricity Maps"),
    ], kind="soft")
    f.zone(ex, z2, 1008 - ex, z2b - z2, "Sources", None)
    hmid = hand[1] + hand[3] / 2
    f.wire([(en[0], en[1] + en[3] - 20), (en[0] - 16, en[1] + en[3] - 20), (en[0] - 16, hmid),
            (hand[0] + lw, hmid)])

    # Analysis worker (event_loop.rs run_analysis_worker, process_traces).
    z3 = z2b + 32
    py = z3 + 64
    proc_ = f.node(52, py, 600, [
        ("tag", "`analysis_queue_capacity`, FIFO"), ("name", "`process_traces`"), ("gap", 2),
        ("bodyink", "1 · detect: the seven detectors, cross-trace slow, passes below threshold"),
        ("bodyink", "2 · cross-batch slow window, when `slow_query_window_minutes` is set"),
        ("bodyink", "3 · score, unless `[green] enabled = false`"),
        ("bodyink", "4 · stamp confidence and signature, then write out"),
    ], kind="focal")
    fail = f.node(676, py, 312, [
        ("name", "Fail loud"), ("body", "the worker stops: the loop exits"),
        ("mono", "`AnalysisWorkerStopped`"), ("body", "for the supervisor to restart"),
    ])
    z3b = max(proc_[1] + proc_[3], fail[1] + fail[3]) + 24
    f.zone(32, z3, 976, z3b - z3, "Analysis worker", "one tokio task, off the loop")
    f.wire([(c[0] + lw / 2, hand[1] + hand[3]), (c[0] + lw / 2, py)])
    f.wire([(652, py + 36), (676, py + 36)], dashed=True)

    # Outputs (process_traces, event_loop.rs:1893-1980).
    z4 = z3b + 32
    oy = z4 + 64
    outs = [
        [([("name", "stdout"), ("body", "NDJSON findings"), ("mono", "`findings_stdout`")], "step"),
         ([("name", "`FindingsStore`"), ("body", "ring, oldest out first"), ("mono", "`max_retained_findings`")], "step"),
         ([("name", "`TracesStore`"), ("body", "masked span trees"), ("mono", "`max_retained_traces`")], "step"),
         ([("name", "`MetricsState`"), ("body", "counters and gauges"), ("mono", "`GET /metrics`")], "step")],
        [([("name", "Detection ledger"), ("body", "per-day counts per signature"),
           ("mono", "`[daemon.detections]`")], "step"),
         ([("name", "Cross-trace correlator"), ("body", "pairs across services"),
           ("mono", "`[daemon.correlation]`")], "soft"),
         ([("name", "Hub export"), ("body", "findings, detections,"), ("body", "correlations, incidents"),
           ("mono", "`[daemon.hub_export]`")], "soft"),
         ([("name", "Report archive"), ("body", "one NDJSON report per window"),
           ("mono", "`[daemon.archive]`")], "soft")],
    ]
    y = oy
    for row in outs:
        h = max(f.height(lines) for lines, _ in row)
        for x, (lines, kind) in zip(xs, row):
            f.node(x, y, 216, lines, kind=kind, h=h)
        y += h + 20
    z4b = y - 20 + 24
    f.zone(32, z4, 976, z4b - z4, "Outputs", "each analyzed batch")
    f.wire([(352, proc_[1] + proc_[3]), (352, z4)])

    # HTTP reads (listeners.rs build_http_router, query_api/mod.rs).
    api = f.node(52, z4b + 32, 936, [
        ("name", "HTTP reads on `:4318`"),
        ("body", "`/metrics` reads `MetricsState`; `/api/*` reads the stores, the window, the correlator and the ledger,"),
        ("body", "plus the acks (JSONL and TOML) and the incidents: see the query API figure"),
    ])
    f.wire([(880, z4b), (880, api[1])])
    f.label(870, (z4b + api[1]) / 2, "reads", anchor="end")

    fig_h = api[1] + api[3] + 24
    return f.svg(W, fig_h, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
