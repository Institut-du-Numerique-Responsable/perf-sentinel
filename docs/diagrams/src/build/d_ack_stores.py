"""ack-stores: the two acknowledgment stores, their writers and their readers.

Redraw of the former docs/diagrams/mmd/ack-stores.mmd, checked against
crates/sentinel-core/src/acknowledgments.rs, daemon/ack.rs,
daemon/ack_toml_state.rs, daemon/listeners.rs (TOML reload) and
docs/ACK-WORKFLOW.md: the Hub relay writer, the 409 on a TOML-covered
signature, the TOML reload and the daemon's readers.
"""
from lib import Fig

SLUG = "ack-stores"
TITLE = "The two acknowledgment stores"
DESC = ("The team writes the TOML file through a pull request, and batch commands read it with no daemon; an "
        "operator writes a daemon's JSONL file through the ack CLI, the inspect TUI, the HTML live mode, the Hub "
        "relay or the HTTP route; the daemon reads both and the TOML wins on conflict, so a daemon ack silences "
        "that daemon only.")
W = 1040

# Code constants the figure draws, checked against the Rust sources by build.py.
MAX_ACKS = 10_000
RUST_INPUTS = {"crates/sentinel-core/src/daemon/ack.rs": {"MAX_ACTIVE_ACKS": MAX_ACKS}}
L_ACKS = f"append-only, {MAX_ACKS:,} active"

TITLE_FR = "Les deux magasins d'acquittements"
DESC_FR = ("L'équipe écrit le fichier TOML par une pull request, et les commandes batch le lisent sans daemon. Un "
           "opérateur écrit le fichier JSONL d'un daemon avec la CLI d'ack, la TUI inspect, le mode HTML en direct, "
           "le relais du Hub ou la route HTTP. Le daemon lit les deux et le TOML l'emporte en cas de conflit : un "
           "ack de daemon ne fait taire que ce daemon.")
# English label -> French label; `code` spans are never translated.
FR = {
    "Team decision": "Décision d'équipe",
    "through a pull request": "par une pull request",
    "Generate the entry": "Générer l'entrée",
    "`analyze --format json | jq`": "`analyze --format json | jq`",
    "or write it by hand": "ou l'écrire à la main",
    "Pull request review": "Revue de la pull request",
    ".perf-sentinel-acknowledgments.toml": ".perf-sentinel-acknowledgments.toml",
    "versioned in the repository": "versionné dans le dépôt",
    "a permanent, reviewed decision": "une décision durable et relue",
    "Batch": "Batch",
    "Daemon": "Daemon",
    "Batch readers": "Lecteurs batch",
    "no daemon involved": "aucun daemon en jeu",
    "`analyze --ci`": "`analyze --ci`",
    "quality gate": "quality gate",
    "`report`": "`report`",
    "HTML dashboard": "dashboard HTML",
    "`diff`": "`diff`",
    "baseline": "baseline",
    "`inspect`": "`inspect`",
    "on a file": "sur un fichier",
    "warning `unmatched_acknowledgment`": "avertissement\n`unmatched_acknowledgment`",
    "Operator": "Opérateur",
    "with a running daemon": "avec un daemon en marche",
    "`ack create`, `ack revoke`": "`ack create`, `ack revoke`",
    "`query inspect`": "`query inspect`",
    "key `a` acks, `u` revokes": "touche `a` pour acquitter,\n`u` pour révoquer",
    "HTML live mode": "Mode HTML en direct",
    "`report --daemon-url`": "`report --daemon-url`",
    "the click posts to the daemon": "le clic envoie l'ack au daemon",
    "Hub relay": "Relais du Hub",
    "`report --hub-relay`": "`report --hub-relay`",
    "the Hub posts with the ack key": "le Hub transmet avec la clé d'ack",
    "Any HTTP client": "Tout client HTTP",
    "`POST`, `DELETE` on": "`POST`, `DELETE` sur",
    "`/api/findings/{signature}/ack`": "`/api/findings/{signature}/ack`",
    "`acks.jsonl`": "`acks.jsonl`",
    "on that daemon's disk,": "sur le disque de ce daemon,",
    "one file per daemon": "un fichier par daemon",
    L_ACKS: f"en ajout seul, {MAX_ACKS:_} actifs".replace("_", " "),
    "TOML-covered signature: 409": "signature déjà dans le TOML : 409",
    "Daemon readers": "Lecteurs daemon",
    "live, both stores": "en direct, les deux magasins",
    "`/api/findings`, `/api/export/report`": "`/api/findings`, `/api/export/report`",
    "`/api/acks?include_toml=true`": "`/api/acks?include_toml=true`",
    "Hub export annotations": "annotations de l'export Hub",
    "TOML re-read each minute when": "TOML relu chaque minute si",
    "`[daemon.ack] toml_path` is set": "`[daemon.ack] toml_path` est défini",
    "TOML wins": "TOML prime",
}
NOTE = ("A daemon ack silences that daemon", "only. To unblock CI, put the",
        "signature in the TOML.")
NOTE_FR = ("Un ack de daemon ne fait taire que ce", "daemon. Pour débloquer la CI, mettez",
           "la signature dans le TOML.")


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    c1, c1w = 32, 320
    c2, c2w = 376, 296
    c3, c3w = 704, 304
    nx, nw = c1 + 20, c1w - 40

    # Team decision through a PR (ACK-WORKFLOW.md "Writing a TOML entry").
    gen = f.node(nx, 88, nw, [("name", "Generate the entry"), ("mono", "`analyze --format json | jq`"),
                              ("body", "or write it by hand")])
    pr = f.node(nx, gen[1] + gen[3] + 20, nw, [("name", "Pull request review")])
    zab = pr[1] + pr[3] + 24
    f.zone(c1, 24, c1w, zab - 24, "Team decision", "through a pull request")
    prm = pr[1] + pr[3] / 2
    # Plain mono, no chip: the 35-character name outgrows the checker's chip budget.
    toml = f.node(c2, int(prm - 48), c2w, [
        ("mono", ".perf-sentinel-acknowledgments.toml"), ("body", "versioned in the repository"),
        ("body", "a permanent, reviewed decision"),
    ], kind="focal")

    # Batch readers (sentinel-cli main.rs: analyze, report, diff, inspect).
    batch = f.node(c3 + 20, 88, c3w - 40, [
        ("name", "Batch readers"), ("gap", 2),
        ("row", "body", "`analyze --ci`", "body", "quality gate"),
        ("row", "body", "`report`", "body", "HTML dashboard"),
        ("row", "body", "`diff`", "body", "baseline"),
        ("row", "body", "`inspect`", "body", "on a file"),
        ("body", "warning `unmatched_acknowledgment`"),
    ])
    zcb = batch[1] + batch[3] + 24
    f.zone(c3, 24, c3w, zcb - 24, "Batch", "no daemon involved")

    # Operator writers (ack.rs CLI, TUI, HTML live mode, Hub relay, HTTP).
    z2 = zab + 32
    y = z2 + 64
    writers = [
        [("name", "`ack create`, `ack revoke`")],
        [("name", "`query inspect`"), ("body", "key `a` acks, `u` revokes")],
        [("name", "HTML live mode"), ("mono", "`report --daemon-url`"), ("body", "the click posts to the daemon")],
        [("name", "Hub relay"), ("mono", "`report --hub-relay`"), ("body", "the Hub posts with the ack key")],
        [("name", "Any HTTP client"), ("mono", "`POST`, `DELETE` on"), ("mono", "`/api/findings/{signature}/ack`")],
    ]
    for lines in writers:
        n = f.node(nx, y, nw, lines)
        y = n[1] + n[3] + 16
    zbb = y - 16 + 24
    f.zone(c1, z2, c1w, zbb - z2, "Operator", "with a running daemon")
    bmid = (z2 + zbb) / 2
    jsonl_lines = [("name", "`acks.jsonl`"), ("body", "on that daemon's disk,"), ("body", "one file per daemon"),
                   ("body", L_ACKS), ("body", "TOML-covered signature: 409")]
    jh = f.height(jsonl_lines)
    jsonl = f.node(c2, int(bmid - jh / 2) // 4 * 4, c2w, jsonl_lines)
    jm = jsonl[1] + jsonl[3] / 2

    # Daemon readers (query_api handlers, hub_export, listeners.rs spawn_ack_toml_reload).
    dr_lines = [("name", "Daemon readers"), ("body", "live, both stores"),
                ("body", "`/api/findings`, `/api/export/report`"), ("body", "`/api/acks?include_toml=true`"),
                ("body", "Hub export annotations"), ("body", "TOML re-read each minute when"),
                ("body", "`[daemon.ack] toml_path` is set")]
    dh = f.height(dr_lines)
    dtop = int(jm + 40 - dh) // 4 * 4
    dr = f.node(c3 + 20, dtop, c3w - 40, dr_lines)
    f.zone(c3, dtop - 64, c3w, dh + 88, "Daemon", None)

    # Wires.
    f.wire([(c1 + c1w / 2, gen[1] + gen[3]), (c1 + c1w / 2, pr[1])])
    f.wire([(nx + nw, prm), (c2, prm)])
    tb = toml[1] + 28
    f.wire([(c2 + c2w, tb), (c3 + 20, tb)])
    ty2 = toml[1] + toml[3] - 16
    dy1 = dr[1] + 24
    f.wire([(c2 + c2w, ty2), (688, ty2), (688, dy1), (c3 + 20, dy1)], color="accent")
    f.label(698, (zcb + dtop - 64) / 2, "TOML wins", anchor="start")
    f.wire([(c1 + c1w, jm), (c2, jm)])
    f.wire([(c2 + c2w, jm), (c3 + 20, jm)])

    ny = jsonl[1] + jsonl[3] + 32
    for i, s in enumerate(NOTE if lang == "en" else NOTE_FR):
        f.text(c2, ny + 16 * i, s, "note", translated=True)

    H = max(zbb, dr[1] + dr[3] + 24, ny + 32) + 24
    return f.svg(W, H, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
