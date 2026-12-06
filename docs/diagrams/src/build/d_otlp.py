"""otlp-conversion: the two-pass conversion of an OTLP request into span events.

Redraw of the former docs/diagrams/mmd/otlp-conversion.mmd (a sequence diagram)
as a two-zone flow, checked against crates/sentinel-core/src/ingest/otlp/mod.rs:
per-service span indexes, the consumer link index, the split SQL span stitch,
the classification ladder and the endpoint resolution order.
"""
from lib import Fig

SLUG = "otlp-conversion"
TITLE = "OTLP span conversion (two-pass)"
DESC = ("Pass 1 indexes the request's spans per service and its linked CONSUMER spans; pass 2 converts each "
        "ResourceSpans block, stitching split SQL spans, classifying each span as dropped, SQL, outbound HTTP, "
        "RPC, message publish or filtered, then filling source endpoint, method, code location, producer link "
        "and region from the index before sanitizing it.")
W = 1040

TITLE_FR = "Conversion des spans OTLP en deux passes"
DESC_FR = ("La passe 1 indexe les spans de la requête par service, ainsi que ses spans CONSUMER porteurs d'un lien ; "
           "la passe 2 convertit chaque bloc ResourceSpans : elle recoud les spans SQL scindés, classe chaque span "
           "(écarté, SQL, HTTP sortant, RPC, publication de message ou filtré), puis complète grâce à l'index "
           "l'endpoint et la méthode source, l'emplacement dans le code, le lien vers le producteur et la région, "
           "avant de nettoyer l'événement.")
# English label -> French label; identifiers map to themselves.
FR = {
    "`ExportTraceServiceRequest`": "`ExportTraceServiceRequest`",
    "OTLP gRPC or HTTP, OTLP JSON files,": "OTLP gRPC ou HTTP, fichiers OTLP JSON,",
    "Tempo, the Jaeger v3 search": "Tempo, la recherche Jaeger v3",
    "`capture` skips this flow and writes": "`capture` contourne cette conversion :",
    "the request as it was received": "elle écrit la requête telle quelle",
    "Pass 1 · Index": "Passe 1 · Indexer",
    "a parent can come after its child in the request": "un parent peut suivre son enfant dans la requête",
    "Span index": "Index des spans",
    "(`trace_id`, `span_id`)": "(`trace_id`, `span_id`)",
    "one per `service.name`, across": "un par `service.name`, sur tous",
    "its blocks; an unnamed block": "ses blocs ; un bloc sans nom",
    "keeps an index of its own": "garde son propre index",
    "100,000 spans per service at most": "au plus 100 000 spans par service",
    "Consumer link index": "Index des liens CONSUMER",
    "CONSUMER spans that hold a link,": "spans CONSUMER porteurs d'un lien,",
    "keyed by their parent": "rangés sous leur parent",
    "built only if the request has one": "construit seulement si la requête en a",
    "Pass 2 · Convert": "Passe 2 · Convertir",
    "one `ResourceSpans` block at a time; first match wins":
        "un bloc `ResourceSpans` à la fois ; le premier cas l'emporte",
    "each span": "chaque span",
    "lookups": "consultations",
    "Per block, before the spans": "Pour chaque bloc, avant les spans",
    "Stitch split SQL spans": "Recoudre les spans SQL scindés",
    "a statement-less execute span takes": "un span d'exécution sans requête prend",
    "the statement of its layered twin": "la requête de son jumeau de l'autre couche",
    "the twin counts as `merged_db_span`": "le jumeau compte comme `merged_db_span`",
    "Non-SQL datastore": "Base non SQL",
    "dropped": "écarté",
    "Redis, MongoDB, … by `db.system`": "Redis, MongoDB, … selon `db.system`",
    "SQL statement": "Requête SQL",
    "`Sql`": "`Sql`",
    "`db.statement`, `db.query.text`, else `dd.span.Resource`\non a SQL engine, non-blank, with no HTTP signal":
        "`db.statement`, `db.query.text`, sinon `dd.span.Resource`\nsur un moteur SQL, non vide, sans signal HTTP",
    "Outbound URL, not SERVER": "URL sortante, hors SERVER",
    "`HttpOut`": "`HttpOut`",
    "`http.url` or `url.full`, status, response size": "`http.url` ou `url.full`, statut, taille de la réponse",
    "RPC, CLIENT only": "RPC, CLIENT seulement",
    "target `rpc.service`/`rpc.method`, else the span name": "cible `rpc.service`/`rpc.method`, sinon le nom du span",
    "Message publish, PRODUCER only": "Publication de messages, PRODUCER seulement",
    "`Messaging`": "`Messaging`",
    "target the destination, else the span name": "cible la destination, sinon le nom du span",
    "None of these": "Aucun de ces cas",
    "filtered": "filtré",
    "`missing_db_statement`, `missing_http_url`, `not_io`": "`missing_db_statement`, `missing_http_url`, `not_io`",
    "else": "sinon",
    "Fill the event from the index": "Compléter l'événement grâce à l'index",
    "`source.endpoint`": "`source.endpoint`",
    "outermost inbound route, else outermost": "route entrante la plus externe, sinon la frame",
    "`code.*` frame, else nearest consumer, else `unknown`":
        "`code.*` la plus externe, sinon le CONSUMER\nle plus proche, sinon `unknown`",
    "`source.method`": "`source.method`",
    "the parent's `code.function`, else its name": "`code.function` du parent, sinon son nom",
    "`code.*`": "`code.*`",
    "its own attributes, else the nearest parent's": "attributs du span, sinon ceux du parent le plus proche",
    "`link_trace_id`": "`link_trace_id`",
    "linked CONSUMER sibling, else an ancestor": "CONSUMER frère porteur du lien, sinon un ancêtre",
    "`cloud.region`": "`cloud.region`",
    "resource attribute, else span attribute": "attribut de la ressource, sinon celui du span",
    "ancestor walks stop after 8 parents": "la remontée s'arrête au huitième ancêtre",
    "`Vec<SpanEvent>`": "`Vec<SpanEvent>`",
    "each one through `sanitize_span_event`,": "chacun nettoyé par `sanitize_span_event`,",
    "plus the span tally by reason": "et le décompte des spans par motif",
    "`SpanConversionStats`": "`SpanConversionStats`",
}
NOTE = (
    "Both semantic conventions are read: legacy",
    "`db.statement`, `http.url`, `http.method`, `db.system`,",
    "and stable `db.query.text`, `url.full`,",
    "`http.request.method`, `db.system.name`. dd-trace",
    "through the `datadogreceiver`: SQL from",
    "`dd.span.Resource` on SQL engines only,",
    "engine from `db.type`. Engine names take",
    "one canonical form in every format.",
)
NOTE_FR = (
    "Perf Sentinel lit les deux conventions :",
    "l'ancienne (`db.statement`, `http.url`, `http.method`,",
    "`db.system`) et la stable (`db.query.text`, `url.full`,",
    "`http.request.method`, `db.system.name`). dd-trace",
    "via le `datadogreceiver` : le SQL vient de",
    "`dd.span.Resource` (moteurs SQL seulement),",
    "le moteur de `db.type`. Les noms de moteur",
    "prennent une forme canonique partout.",
)


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    # The request.
    req = f.node(32, 88, 320, [
        ("name", "`ExportTraceServiceRequest`"),
        ("body", "OTLP gRPC or HTTP, OTLP JSON files,"),
        ("body", "Tempo, the Jaeger v3 search"),
        ("gap", 4),
        ("note", "`capture` skips this flow and writes"),
        ("note", "the request as it was received"),
    ])

    # Pass 1: indexes (mod.rs:776-813, consumer links mod.rs:576-645).
    z1x = 384
    idx = f.node(z1x + 20, 88, 284, [
        ("name", "Span index"), ("mono", "(`trace_id`, `span_id`)"),
        ("body", "one per `service.name`, across"), ("body", "its blocks; an unnamed block"),
        ("body", "keeps an index of its own"), ("body", "100,000 spans per service at most"),
    ])
    lnk = f.node(z1x + 320, 88, 284, [
        ("name", "Consumer link index"), ("body", "CONSUMER spans that hold a link,"),
        ("body", "keyed by their parent"), ("body", "built only if the request has one"),
    ])
    z1b = max(idx[1] + idx[3], lnk[1] + lnk[3]) + 24
    f.zone(z1x, 24, 1008 - z1x, z1b - 24, "Pass 1 · Index", "a parent can come after its child in the request")

    # Pass 2: stitch, ladder, fill (mod.rs:1986-2100, 2462-2752).
    z2 = max(z1b, req[1] + req[3]) + 32
    lx, lw = 52, 456
    st = f.node(lx, z2 + 64, lw, [
        ("tag", "Per block, before the spans"), ("name", "Stitch split SQL spans"),
        ("body", "a statement-less execute span takes"), ("body", "the statement of its layered twin"),
        ("body", "the twin counts as `merged_db_span`"),
    ])
    rungs = [
        ("Non-SQL datastore", "dropped", "Redis, MongoDB, … by `db.system`"),
        ("SQL statement", "`Sql`",
         "`db.statement`, `db.query.text`, else `dd.span.Resource`\non a SQL engine, non-blank, with no HTTP signal"),
        ("Outbound URL, not SERVER", "`HttpOut`", "`http.url` or `url.full`, status, response size"),
        ("RPC, CLIENT only", "`HttpOut`", "target `rpc.service`/`rpc.method`, else the span name"),
        ("Message publish, PRODUCER only", "`Messaging`", "target the destination, else the span name"),
        ("None of these", "filtered", "`missing_db_statement`, `missing_http_url`, `not_io`"),
    ]
    y = st[1] + st[3] + 28
    nodes = []
    for cond, out, detail in rungs:
        # Identifier-only details in mono, mixed wording in sans.
        style = "monom" if out == "filtered" else "body"
        nodes.append(f.node(lx, y, lw, [("row", "bodyink", cond, "mono", out), (style, detail)]))
        y = nodes[-1][1] + nodes[-1][3] + 28
    lcx = lx + lw / 2
    f.wire([(lcx, st[1] + st[3]), (lcx, nodes[0][1])])
    f.label(lcx + 10, (st[1] + st[3] + nodes[0][1]) / 2, "each span", anchor="start", bg="zone")
    for top, nxt in zip(nodes, nodes[1:]):
        f.wire([(lcx, top[1] + top[3]), (lcx, nxt[1])])
        f.label(lcx + 10, (top[1] + top[3] + nxt[1]) / 2, "else", anchor="start", bg="zone")

    # The four rungs that become an event, bracketed, feed the fill step.
    bx = lx + lw + 12
    b0, b1 = nodes[1][1], nodes[4][1] + nodes[4][3]
    bmid = (b0 + b1) / 2
    f.raw(f'<path d="M{lx + lw + 4},{b0} H{bx} V{b1} H{lx + lw + 4}" fill="none" '
          f'stroke="{f.c("conn")}" stroke-width="1.2"/>', layer="wires")
    rx, rw = 556, 432
    fill_lines = [
        ("name", "Fill the event from the index"), ("gap", 2),
        ("mono", "`source.endpoint`"),
        ("body", "outermost inbound route, else outermost"),
        ("body", "`code.*` frame, else nearest consumer, else `unknown`"),
        ("mono", "`source.method`"), ("body", "the parent's `code.function`, else its name"),
        ("mono", "`code.*`"), ("body", "its own attributes, else the nearest parent's"),
        ("mono", "`link_trace_id`"), ("body", "linked CONSUMER sibling, else an ancestor"),
        ("mono", "`cloud.region`"), ("body", "resource attribute, else span attribute"),
        ("gap", 2), ("body", "ancestor walks stop after 8 parents"),
    ]
    fh = f.height(fill_lines)
    fy = int(bmid - fh / 2) // 4 * 4
    fill = f.node(rx, fy, rw, fill_lines, kind="focal")
    f.wire([(bx, bmid), (rx, bmid)])

    last = nodes[-1]
    out_lines = [("name", "`Vec<SpanEvent>`"), ("body", "each one through `sanitize_span_event`,"),
                 ("body", "plus the span tally by reason"), ("monom", "`SpanConversionStats`")]
    oy = max(fill[1] + fill[3] + 32, last[1] + last[3] / 2 - f.height(out_lines) / 2)
    out = f.node(rx, int(oy) // 4 * 4, rw, out_lines)
    rcx = rx + rw / 2
    f.wire([(rcx, fill[1] + fill[3]), (rcx, out[1])])

    z2b = max(last[1] + last[3], out[1] + out[3]) + 24
    f.zone(32, z2, 976, z2b - z2, "Pass 2 · Convert", "one `ResourceSpans` block at a time; first match wins")
    f.wire([(192, req[1] + req[3]), (192, z2 - 16), (480, z2 - 16), (480, st[1])])
    f.wire([(352, 124), (idx[0], 124)])
    # The fill step reads the pass-1 indexes: a dashed lookup wire, clear of the note.
    f.wire([(960, z1b), (960, fill[1])], dashed=True)
    f.label(950, (z2 + 64 + fill[1]) / 2, "lookups", anchor="end", bg="zone")

    for i, s in enumerate(NOTE if lang == "en" else NOTE_FR):
        f.text(rx, st[1] + 12 + 16 * i, s, "note", translated=True)
    H = z2b + 24
    return f.svg(W, H, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
