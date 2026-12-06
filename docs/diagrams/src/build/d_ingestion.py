"""ingestion: auto-format detection of a JSON trace file.

Redraw of the former docs/diagrams/mmd/ingestion.mmd, checked against
crates/sentinel-core/src/ingest/json.rs: the depth guard, the sniff on the
root object's own keys, and one sanitizer for every format.
"""
from lib import Fig

SLUG = "ingestion"
TITLE = "Auto-format detection"
DESC = ("Raw bytes from a file or stdin pass three guards (empty input, payload above the size cap, nesting deeper "
        "than 32), then the first matching format among OTLP JSON, Jaeger, Zipkin and native JSON parses them, and "
        "every event goes through sanitize_span_event before the span events, with the span tally for OTLP, "
        "come out.")
W = 1040

TITLE_FR = "Détection automatique du format"
DESC_FR = ("Les octets bruts, lus dans un fichier ou sur l'entrée standard, passent trois contrôles (entrée vide, "
           "taille au-delà du plafond, imbrication au-delà de 32), puis le premier format reconnu parmi OTLP JSON, "
           "Jaeger, Zipkin et le JSON natif les lit, et chaque événement passe par sanitize_span_event avant de "
           "sortir, avec le décompte des spans pour l'OTLP.")
# English label -> French label; identifiers map to themselves.
FR = {
    "Raw bytes": "Octets bruts",
    "a file or stdin": "un fichier ou l'entrée standard",
    "Rejected, in this order": "Rejetés, dans cet ordre",
    "Guards": "Contrôles préalables",
    "empty or whitespace only": "vide, ou rien que des blancs",
    "`Empty`": "`Empty`",
    "above the size cap": "au-delà du plafond",
    "size cap: `MAX_BATCH_INPUT_BYTES` (CLI),": "plafond : `MAX_BATCH_INPUT_BYTES` (CLI),",
    "`max_payload_size` (daemon)": "`max_payload_size` (daemon)",
    "`PayloadTooLarge`": "`PayloadTooLarge`",
    "nested deeper than 32": "imbrication au-delà de 32",
    "`PayloadTooDeep`": "`PayloadTooDeep`",
    "`Empty`: nothing was captured or exported": "`Empty` : aucune capture, aucun export",
    "Detect the format": "Reconnaître le format",
    "first match wins, on the first 1 KiB": "le premier format reconnu l'emporte",
    "if the root object has `resourceSpans`": "si `resourceSpans` est à la racine",
    "OTLP JSON": "OTLP JSON",
    "one request or an NDJSON stream": "une requête ou un flux NDJSON",
    "converted like an OTLP export": "converti comme un export OTLP",
    "invalid `cloud.region` dropped": "`cloud.region` invalide écartée",
    "if the root has `data`, and `spans`": "si `data` est à la racine et que `spans`",
    "appears in the first 4 KiB": "figure dans les 4 premiers Kio",
    "Jaeger JSON": "Jaeger JSON",
    "`JaegerIngest`": "`JaegerIngest`",
    "if a payload opening with `[`": "si un payload qui commence par `[`",
    "has `traceId` and `localEndpoint`": "contient `traceId` et `localEndpoint`",
    "Zipkin JSON v2": "Zipkin JSON v2",
    "`ZipkinIngest`": "`ZipkinIngest`",
    "otherwise": "sinon",
    "Native JSON": "JSON natif",
    "Perf Sentinel's own format": "le format propre à Perf Sentinel",
    "an array of `SpanEvent`": "un tableau de `SpanEvent`",
    "else": "sinon",
    "Every format": "Tous les formats",
    "Sanitize each event": "Nettoyer chaque événement",
    "`sanitize_span_event`": "`sanitize_span_event`",
    "length caps on every field": "chaque champ borné en longueur",
    "blank service becomes `unknown`": "`unknown` pour un service vide",
    "`Vec<SpanEvent>`": "`Vec<SpanEvent>`",
    "with the span tally, OTLP only": "et le décompte des spans\n(OTLP seulement)",
    "`SpanConversionStats`": "`SpanConversionStats`",
}
NOTE = ("Detection reads the first 1 KiB, and 4 KiB", "for Jaeger's `spans`. OTLP and Jaeger are",
        "told apart by the root object's own keys:", "`resourceSpans` in a span name or a tag",
        "value never misroutes a Jaeger export.", "Zipkin is matched by a text search in",
        "a payload that opens with `[`.")
NOTE_FR = ("La détection lit le premier Kio, et 4 Kio", "pour la clé `spans` de Jaeger. OTLP et",
           "Jaeger se distinguent par les clés propres", "de l'objet racine : un `resourceSpans` dans",
           "un nom de span ou une valeur de tag ne", "fait jamais prendre un export Jaeger",
           "pour de l'OTLP. Zipkin se reconnaît par", "une recherche de texte dans un payload",
           "qui commence par `[`.")


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    # Column 1: input and guards (json.rs:194-221).
    raw = f.node(32, 24, 320, [("name", "Raw bytes"), ("body", "a file or stdin")])
    grd = f.node(32, raw[1] + raw[3] + 32, 320, [
        ("tag", "Rejected, in this order"),
        ("name", "Guards"),
        ("gap", 2),
        ("row", "body", "empty or whitespace only", "mono", "`Empty`"),
        ("row", "body", "above the size cap", "mono", "`PayloadTooLarge`"),
        ("row", "body", "nested deeper than 32", "mono", "`PayloadTooDeep`"),
        ("gap", 2),
        ("body", "`Empty`: nothing was captured or exported"),
        ("body", "size cap: `MAX_BATCH_INPUT_BYTES` (CLI),"),
        ("body", "`max_payload_size` (daemon)"),
    ])
    ny = grd[1] + grd[3] + 40
    note = NOTE if lang == "en" else NOTE_FR
    for i, s in enumerate(note):
        f.text(32, ny + 16 * i, s, "note", translated=True)

    # Column 2: format ladder, first match wins (json.rs:454-490).
    zx, zw = 384, 328
    rx, rw = zx + 20, zw - 40
    rungs = [
        [("name", "OTLP JSON"), ("bodyink", "if the root object has `resourceSpans`"),
         ("body", "one request or an NDJSON stream"), ("body", "converted like an OTLP export"),
         ("body", "invalid `cloud.region` dropped")],
        [("name", "Jaeger JSON"), ("bodyink", "if the root has `data`, and `spans`"),
         ("bodyink", "appears in the first 4 KiB"), ("monom", "`JaegerIngest`")],
        [("name", "Zipkin JSON v2"), ("bodyink", "if a payload opening with `[`"),
         ("bodyink", "has `traceId` and `localEndpoint`"), ("monom", "`ZipkinIngest`")],
        [("name", "Native JSON"), ("bodyink", "otherwise"),
         ("body", "Perf Sentinel's own format"), ("body", "an array of `SpanEvent`"),
         ("body", "invalid `cloud.region` dropped")],
    ]
    y = 88
    nodes = []
    for lines in rungs:
        nodes.append(f.node(rx, y, rw, lines))
        y = nodes[-1][1] + nodes[-1][3] + 36
    zb = nodes[-1][1] + nodes[-1][3] + 24
    f.zone(zx, 24, zw, zb - 24, "Detect the format", "first match wins, on the first 1 KiB")
    for top, nxt in zip(nodes, nodes[1:]):
        x = rx + rw / 2
        f.wire([(x, top[1] + top[3]), (x, nxt[1])])
        f.label(x + 10, (top[1] + top[3] + nxt[1]) / 2, "else", anchor="start", bg="zone")

    # Column 3: one sanitizer for every format (event.rs:242), then the output.
    sx, sw = zx + zw + 32, 1008 - (zx + zw + 32)
    san = f.node(sx, 232, sw, [
        ("tag", "Every format"),
        ("name", "Sanitize each event"),
        ("mono", "`sanitize_span_event`"),
        ("body", "length caps on every field"),
        ("body", "blank service becomes `unknown`"),
    ], kind="focal")
    out = f.node(sx, san[1] + san[3] + 32, sw, [
        ("name", "`Vec<SpanEvent>`"), ("body", "with the span tally, OTLP only"), ("monom", "`SpanConversionStats`")])

    f.wire([(192, raw[1] + raw[3]), (192, grd[1])])
    gy = nodes[0][1] + 44
    f.wire([(32 + 320, gy), (rx, gy)])
    smid = san[1] + san[3] / 2
    f.wire([(zx + zw, smid), (sx, smid)])
    scx = sx + sw / 2
    f.wire([(scx, san[1] + san[3]), (scx, out[1])])

    H = max(zb, out[1] + out[3], ny + 16 * (len(note) - 1)) + 24
    return f.svg(W, H, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
