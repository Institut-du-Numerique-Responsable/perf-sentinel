"""pipeline: the batch pipeline, from span events to the report.

Redraw of the former docs/diagrams/mmd/pipeline.mmd, checked against
crates/sentinel-core/src/pipeline.rs (normalize_all and run_full_detection_parallel run on
the rayon pool): messaging events keep their destination
as the template, the cross-trace pass needs two traces, scoring follows the
[green] switch, and each finding is stamped before the report.
"""
from lib import Fig

SLUG = "pipeline"
TITLE = "Batch pipeline architecture"
DESC = ("Span events are normalized into templates in parallel, grouped into traces by trace_id, run through seven "
        "per-trace detectors with the traces spread over the cores and a cross-trace slow pass, scored for I/O intensity, waste ratio and carbon unless green "
        "scoring is off, then stamped with confidence and signature and gated into the report.")
W = 1040

TITLE_FR = "Architecture du pipeline en mode batch"
DESC_FR = ("Les événements de span deviennent des templates en parallèle, puis se regroupent en traces selon leur "
           "trace_id. Sept détecteurs examinent chaque trace, les traces réparties sur les cœurs, et une détection de lenteur compare les traces entre elles. "
           "Sauf si le volet green est désactivé, le pipeline calcule ensuite le score d'intensité I/O, le ratio "
           "de gaspillage et le bilan carbone. Chaque finding reçoit enfin sa confiance et sa signature, "
           "avant le rapport et la quality gate.")
# English label -> French label; identifiers map to themselves.
FR = {
    "`Vec<SpanEvent>`": "`Vec<SpanEvent>`",
    "SQL · HTTP · messaging": "SQL · HTTP · messaging",
    "1 · Normalize": "1 · Normaliser",
    "one template and its parameters per event, in parallel":
        "un template et ses paramètres pour chaque événement, en parallèle",
    "SQL tokenizer": "Tokenizer SQL",
    "SELECT * FROM t WHERE id = 42": "SELECT * FROM t WHERE id = 42",
    "SELECT * FROM t WHERE id = ?": "SELECT * FROM t WHERE id = ?",
    "HTTP normalizer": "Normaliseur HTTP",
    "GET /api/orders/42/submit": "GET /api/orders/42/submit",
    "GET /api/orders/{id}/submit": "GET /api/orders/{id}/submit",
    "Messaging": "Messaging",
    "operation and destination,": "opération et destination,",
    "kept as they are": "reprises telles quelles",
    "2 · Correlate": "2 · Corréler",
    "Group by `trace_id`": "Regrouper par `trace_id`",
    "`Vec<Trace>`": "`Vec<Trace>`",
    "3 · Detect": "3 · Détecter",
    "per trace, then across traces": "par trace, puis entre les traces",
    "In parallel, one task per trace": "En parallèle, une tâche par trace",
    "Detection inside each trace": "Détection dans chaque trace",
    "1+N": "1+N",
    "Redundant": "Redondance",
    "SQL · HTTP": "SQL · HTTP",
    "Slow": "Lenteur",
    "Fanout": "Fanout",
    "children per parent": "enfants d'un même parent",
    "Chatty service": "Service bavard",
    "outbound HTTP calls": "appels HTTP sortants",
    "Pool saturation": "Saturation du pool",
    "concurrent SQL": "requêtes SQL simultanées",
    "Serialized calls": "Appels sérialisés",
    "parallelizable siblings": "spans frères parallélisables",
    "With 2 traces or more": "À partir de 2 traces",
    "Cross-trace slow": "Lenteur entre traces",
    "p50 · p95 · p99": "p50 · p95 · p99",
    "per template, across traces": "pour chaque template, toutes traces confondues",
    "findings": "findings",
    "4 · Score": "4 · Calculer les scores",
    "skipped when `[green] enabled = false`": "étape sautée si `[green] enabled = false`",
    "I/O intensity score": "Score d'intensité I/O",
    "IIS = I/O ops / call": "IIS = opérations I/O / appel",
    "per service and endpoint": "pour chaque service et endpoint",
    "Waste ratio": "Ratio de gaspillage",
    "avoidable / total I/O ops": "opérations I/O évitables / totales",
    "the avoidable share of all I/O": "la part évitable de toutes les I/O",
    "Carbon": "Carbone",
    "gCO2eq · SCI v1.0": "gCO2eq · SCI v1.0",
    "with low and high bounds": "avec bornes basse et haute",
    "5 · Report": "5 · Rapport",
    "Report": "Rapport",
    "`findings` · `green_summary` · `quality_gate`": "`findings` · `green_summary` · `quality_gate`",
    "every finding stamped with its confidence and signature": "chaque finding reçoit sa confiance et sa signature",
    "interpretation bands on IIS and waste ratio": "bandes d'interprétation de l'IIS et du ratio de gaspillage",
    "text · JSON · SARIF · HTML (`report`)": "texte · JSON · SARIF · HTML (`report`)",
}


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    cx = 520
    inp = f.node(400, 24, 240, [("name", "`Vec<SpanEvent>`"), ("monom", "SQL · HTTP · messaging")], align="middle")

    # 1. Normalize: one node per event type (normalize/mod.rs:40-67).
    z1 = inp[1] + inp[3] + 32
    ny = z1 + 64
    trio = [
        [("name", "SQL tokenizer"), ("monom", "SELECT * FROM t WHERE id = 42"), ("mono", "SELECT * FROM t WHERE id = ?")],
        [("name", "HTTP normalizer"), ("monom", "GET /api/orders/42/submit"), ("mono", "GET /api/orders/{id}/submit")],
        [("name", "Messaging"), ("body", "operation and destination,"), ("body", "kept as they are")],
    ]
    nh = max(f.height(t) for t in trio)
    for i, lines in enumerate(trio):
        f.node(52 + 320 * i, ny, 296, lines, h=nh)
    z1b = ny + nh + 24
    f.zone(32, z1, 976, z1b - z1, "1 · Normalize", "one template and its parameters per event, in parallel")

    # 2. Correlate.
    cor = f.node(380, z1b + 32, 280, [("tag", "2 · Correlate"), ("name", "Group by `trace_id`"), ("monom", "`Vec<Trace>`")])
    cor_b = cor[1] + cor[3]

    # 3. Detect: per trace, then across traces (detect/mod.rs:749-791).
    z3 = cor_b + 32
    dy = z3 + 64
    per = f.node(52, dy, 456, [
        ("tag", "In parallel, one task per trace"),
        ("name", "Detection inside each trace"),
        ("gap", 4),
        ("row", "bodyink", "1+N", "body", "SQL · HTTP · messaging"),
        ("row", "bodyink", "Redundant", "body", "SQL · HTTP"),
        ("row", "bodyink", "Slow", "body", "SQL · HTTP · messaging"),
        ("row", "bodyink", "Fanout", "body", "children per parent"),
        ("row", "bodyink", "Chatty service", "body", "outbound HTTP calls"),
        ("row", "bodyink", "Pool saturation", "body", "concurrent SQL"),
        ("row", "bodyink", "Serialized calls", "body", "parallelizable siblings"),
    ], kind="focal")
    crs = f.node(540, dy, 448, [
        ("tag", "With 2 traces or more"), ("name", "Cross-trace slow"),
        ("mono", "p50 · p95 · p99"), ("body", "per template, across traces"),
    ])
    z3b = per[1] + per[3] + 24
    f.zone(32, z3, 976, z3b - z3, "3 · Detect", "per trace, then across traces")

    # 4. Score, unless [green] enabled = false (pipeline.rs:44-58).
    z4 = z3b + 32
    sy = z4 + 64
    scores = [
        [("name", "I/O intensity score"), ("mono", "IIS = I/O ops / call"), ("body", "per service and endpoint")],
        [("name", "Waste ratio"), ("mono", "avoidable / total I/O ops"), ("body", "the avoidable share of all I/O")],
        [("name", "Carbon"), ("mono", "gCO2eq · SCI v1.0"), ("body", "with low and high bounds")],
    ]
    sh = max(f.height(s) for s in scores)
    for i, lines in enumerate(scores):
        f.node(52 + 320 * i, sy, 296, lines, h=sh)
    z4b = sy + sh + 24
    f.zone(32, z4, 976, z4b - z4, "4 · Score", "skipped when `[green] enabled = false`")

    # 5. Report: stamps, gate, sinks (pipeline.rs:67-112).
    rep = f.node(300, z4b + 32, 440, [
        ("tag", "5 · Report"), ("name", "Report"),
        ("mono", "`findings` · `green_summary` · `quality_gate`"),
        ("body", "every finding stamped with its confidence and signature"),
        ("body", "interpretation bands on IIS and waste ratio"),
        ("monom", "text · JSON · SARIF · HTML (`report`)"),
    ])

    f.wire([(cx, inp[1] + inp[3]), (cx, z1)])
    f.wire([(cx, z1b), (cx, cor[1])])
    pcx, ccx = per[0] + per[2] / 2, crs[0] + crs[2] / 2
    f.wire([(472, cor_b), (472, cor_b + 16), (pcx, cor_b + 16), (pcx, dy)])
    f.wire([(568, cor_b), (568, cor_b + 16), (ccx, cor_b + 16), (ccx, dy)])
    f.wire([(pcx, per[1] + per[3]), (pcx, z4)])
    f.wire([(ccx, crs[1] + crs[3]), (ccx, z4)])
    f.label(pcx + 10, (z3b + z4) / 2, "findings", anchor="start")
    f.wire([(cx, z4b), (cx, rep[1])])

    fig_h = rep[1] + rep[3] + 24
    return f.svg(W, fig_h, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
