"""detection: detector orchestration, from traces to findings and correlations.

Redraw of the former docs/diagrams/mmd/detection.mmd, checked against
crates/sentinel-core/src/detect/ (mod.rs run_full_detection, run_full_detection_parallel and detect_trace,
each detector, correlate_cross.rs) and the daemon event loop: thresholds as
the code compares them, the grouping split, and the opt-in correlator.
"""
from lib import Fig

SLUG = "detection"
TITLE = "Detection orchestration"
DESC = ("Each trace runs seven detectors, N+1 first so redundant skips its templates, batch analysis running the "
        "traces in parallel and keeping their order; with two traces or more a cross-trace pass flags slow templates "
        "by p99; fix hints are added and the findings sorted; batch analyze "
        "stops there, while the daemon can feed them to an opt-in cross-trace correlator.")
W = 1040

TITLE_FR = "Orchestration de la détection"
DESC_FR = ("Chaque trace passe par sept détecteurs, N+1 en premier pour que la redondance ignore ses templates, "
           "l'analyse batch traitant les traces en parallèle sans changer leur ordre ; à "
           "partir de deux traces, une passe entre traces signale les templates lents selon leur p99 ; les findings "
           "reçoivent une piste de correction, puis un tri les ordonne ; l'analyse batch s'arrête là, tandis que le daemon "
           "peut les confier à un corrélateur entre traces, à activer.")
# English label -> French label; identifiers map to themselves.
FR = {
    "`Vec<Trace>`": "`Vec<Trace>`",
    "one per `trace_id`": "une par `trace_id`",
    "Per trace": "Dans chaque trace",
    "most detectors split the spans by grouping, such as `k8s.namespace.name`":
        "la plupart des détecteurs séparent les spans par regroupement, `k8s.namespace.name` par exemple",
    "N+1": "N+1",
    "same template, distinct params,": "même template, paramètres distincts,",
    "`threshold` or more, no pause over `window_ms`": "au moins `threshold` fois, pauses d'au plus `window_ms`",
    "SQL · HTTP · messaging": "SQL · HTTP · messaging",
    "Redundant": "Redondance",
    "same template and same params,": "même template, mêmes paramètres,",
    "twice or more, unless already N+1": "deux fois ou plus, sauf si déjà N+1",
    "SQL · HTTP": "SQL · HTTP",
    "Slow": "Lenteur",
    "above `threshold_ms`, one template": "plus de `threshold_ms`, même template",
    "at least `min_occurrences` times": "au moins `min_occurrences` fois",
    "Fanout": "Fanout",
    "more than `max_fanout` children": "plus de `max_fanout` enfants",
    "under one parent span": "sous un même span parent",
    "needs `parent_span_id`": "exige `parent_span_id`",
    "Chatty service": "Service bavard",
    "more than `min_calls` outbound": "plus de `min_calls` appels sortants",
    "calls per grouping in the trace": "par regroupement dans la trace",
    "HTTP and RPC, both `HttpOut`": "HTTP et RPC, tous deux `HttpOut`",
    "Pool saturation": "Saturation du pool",
    "concurrent SQL spans of one": "spans SQL simultanés d'un même",
    "service at or above the threshold": "service, à partir du seuil",
    "sweep line over the durations": "balayage des durées",
    "Serialized calls": "Appels sérialisés",
    "`min_sequential` siblings or more": "au moins `min_sequential` spans frères",
    "that never overlap": "qui ne se chevauchent jamais",
    "one shared template: left to N+1": "template unique : cas laissé au N+1",
    "With 2 traces or more": "À partir de 2 traces",
    "Cross-trace slow": "Lenteur entre traces",
    "p50 · p95 · p99 per template": "p50 · p95 · p99 par template",
    "in 2 distinct traces or more,": "dans au moins 2 traces distinctes,",
    "p99 above `threshold_ms`": "p99 au-delà de `threshold_ms`",
    "Fix hints, then sort": "Pistes de correction, puis tri",
    "`suggestions::enrich`, `sort_findings`": "`suggestions::enrich`, `sort_findings`",
    "deterministic order: type, severity,": "ordre déterministe : type, sévérité,",
    "trace, endpoint, template, …": "trace, endpoint, template, …",
    "`Vec<Finding>`": "`Vec<Finding>`",
    "then scoring, confidence and signature": "puis score, confiance et signature",
    "batch": "batch",
    "daemon": "daemon",
    "Batch · `analyze`": "Batch · `analyze`",
    "Findings only": "Findings seuls",
    "the correlator never runs,": "le corrélateur ne tourne jamais,",
    "the `correlations` field stays empty": "le champ `correlations` reste vide",
    "Daemon · opt-in": "Daemon · à activer",
    "Cross-trace correlation": "Corrélation entre traces",
    "CrossTraceCorrelator": "CrossTraceCorrelator",
    "`[daemon.correlation] enabled`": "`[daemon.correlation] enabled`",
    "pairs findings of two services": "apparie les findings de deux services",
    "that start at most 5 s apart,": "qui commencent à 5 s d'écart au plus,",
    "over a 10-minute rolling window;": "sur une fenêtre glissante de 10 min ;",
    "publishes a pair seen 5 times or more": "publie une paire vue au moins 5 fois",
    "and a q-value at most 0.05 (defaults);": "dont la q-value vaut au plus 0.05\n(valeurs par défaut) ;",
    "`confidence` is the trigger rate,": "`confidence` : taux de déclenchement,",
    "with no floor by default": "sans plancher par défaut",
    "Findings and correlations": "Findings et corrélations",
    "`Vec<CrossTraceCorrelation>`": "`Vec<CrossTraceCorrelation>`",
    "served on `/api/correlations`": "exposées sur `/api/correlations`",
}
INDEX_NOTE = ("Fanout and serialized calls group by", "parent instead, through the parent and",
              "child indices built once for each trace.")
INDEX_NOTE_FR = ("Fanout et appels sérialisés regroupent", "plutôt par parent, grâce aux index",
                 "parent-enfant construits une fois", "pour chaque trace.")
MODE_NOTE = ("Batch and daemon share these", "detectors. Batch spreads the traces",
             "over a rayon pool and keeps their", "order, the daemon runs on one thread.",
             "Only the daemon keeps findings long", "enough to pair them across traces.")
MODE_NOTE_FR = ("Le batch et le daemon partagent ces", "détecteurs. Le batch répartit les traces",
                "sur un pool rayon en gardant leur ordre,", "le daemon tourne sur un seul fil.",
                "Seul le daemon garde les findings assez", "longtemps pour les apparier d'une trace",
                "à l'autre.")


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    trc = f.node(420, 24, 200, [("name", "`Vec<Trace>`"), ("body", "one per `trace_id`")], align="middle")

    # Per-trace detectors (detect/mod.rs:816-874), a 2-column grid.
    zx, zy, zw = 32, 112, 640
    c1, c2, cw = 52, 368, 284
    grid = [
        ([("name", "N+1"), ("body", "same template, distinct params,"),
          ("body", "`threshold` or more, no pause over `window_ms`"), ("monom", "SQL · HTTP · messaging")],
         [("name", "Redundant"), ("body", "same template and same params,"),
          ("body", "twice or more, unless already N+1"), ("monom", "SQL · HTTP")]),
        ([("name", "Slow"), ("body", "above `threshold_ms`, one template"),
          ("body", "at least `min_occurrences` times"), ("monom", "SQL · HTTP · messaging")],
         [("name", "Fanout"), ("body", "more than `max_fanout` children"),
          ("body", "under one parent span"), ("monom", "needs `parent_span_id`")]),
        ([("name", "Chatty service"), ("body", "more than `min_calls` outbound"),
          ("body", "calls per grouping in the trace"), ("monom", "HTTP and RPC, both `HttpOut`")],
         [("name", "Pool saturation"), ("body", "concurrent SQL spans of one"),
          ("body", "service at or above the threshold"), ("body", "sweep line over the durations")]),
        ([("name", "Serialized calls"), ("body", "`min_sequential` siblings or more"),
          ("body", "that never overlap"), ("body", "one shared template: left to N+1")],
         None),
    ]
    y = zy + 64
    placed = []
    for left, right in grid:
        h = max(f.height(left), f.height(right) if right else 0)
        a = f.node(c1, y, cw, left, h=h)
        b = f.node(c2, y, cw, right, h=h) if right else None
        placed.append((a, b))
        y += h + 20
    npo, red = placed[0]
    ser = placed[3][0]
    f.text_lines(c2, ser[1] + 20, INDEX_NOTE if lang == "en" else INDEX_NOTE_FR, "note")
    zb = ser[1] + ser[3] + 24
    f.zone(zx, zy, zw, zb - zy, "Per trace", "most detectors split the spans by grouping, such as `k8s.namespace.name`")
    ny = npo[1] + npo[3] / 2
    f.wire([(c1 + cw, ny), (c2, ny)])

    # Right column: cross-trace slow, then sort (detect/mod.rs:749-808).
    rx, rw = 704, 304
    crs = f.node(rx, zy + 64, rw, [
        ("tag", "With 2 traces or more"), ("name", "Cross-trace slow"),
        ("mono", "p50 · p95 · p99 per template"), ("body", "in 2 distinct traces or more,"),
        ("body", "p99 above `threshold_ms`"),
    ])
    srt = f.node(rx, placed[2][0][1], rw, [
        ("name", "Fix hints, then sort"), ("mono", "`suggestions::enrich`, `sort_findings`"),
        ("body", "deterministic order: type, severity,"), ("body", "trace, endpoint, template, …"),
    ])
    fnd = f.node(rx, zb - 56, rw, [("name", "`Vec<Finding>`"), ("body", "then scoring, confidence and signature")],
                 kind="focal")
    rcx = rx + rw / 2
    f.wire([(rcx, crs[1] + crs[3]), (rcx, srt[1])])
    f.wire([(zx + zw, srt[1] + srt[3] / 2), (rx, srt[1] + srt[3] / 2)])
    f.wire([(rcx, srt[1] + srt[3]), (rcx, fnd[1])])

    # Batch and daemon (pipeline.rs:96-98, daemon/event_loop.rs:1921-1924).
    by = zb + 56
    bat = f.node(c2, by, cw, [
        ("tag", "Batch · `analyze`"), ("name", "Findings only"),
        ("body", "the correlator never runs,"), ("body", "the `correlations` field stays empty"),
    ])
    cor = f.node(rx, by, rw, [
        ("tag", "Daemon · opt-in"), ("name", "Cross-trace correlation"),
        ("mono", "`[daemon.correlation] enabled`"),
        ("body", "pairs findings of two services"), ("body", "that start at most 5 s apart,"),
        ("body", "over a 10-minute rolling window;"), ("body", "publishes a pair seen 5 times or more"),
        ("body", "and a q-value at most 0.05 (defaults);"), ("body", "`confidence` is the trigger rate,"),
        ("body", "with no floor by default"),
    ])
    dout = f.node(rx, cor[1] + cor[3] + 32, rw, [
        ("name", "Findings and correlations"), ("mono", "`Vec<CrossTraceCorrelation>`"),
        ("body", "served on `/api/correlations`"),
    ])
    f.text_lines(c1, by + 16, MODE_NOTE if lang == "en" else MODE_NOTE_FR, "note")

    fb = fnd[1] + fnd[3]
    ax, dx = rx + 100, rx + 204
    yh = fb + 28
    f.wire([(ax, fb), (ax, yh), (c2 + cw / 2, yh), (c2 + cw / 2, by)])
    f.wire([(dx, fb), (dx, by)])
    f.label((ax + c2 + cw / 2) / 2, yh - 14, "batch")
    f.label(dx + 10, (fb + by) / 2, "daemon", anchor="start")
    f.wire([(rcx, cor[1] + cor[3]), (rcx, dout[1])])
    f.wire([(488, trc[1] + trc[3]), (488, 96), (zx + zw / 2, 96), (zx + zw / 2, zy)])
    f.wire([(552, trc[1] + trc[3]), (552, 96), (rcx, 96), (rcx, crs[1])])

    fig_h = max(dout[1] + dout[3], bat[1] + bat[3]) + 24
    return f.svg(W, fig_h, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
