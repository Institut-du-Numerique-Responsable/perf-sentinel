"""calibration-workflow: measure, calibrate, use.

Redraw of the former docs/diagrams/mmd/calibration-workflow.mmd, same three columns, with
the factor against the weighted proxy, the shared interval, the 1000-op
judgement warning, the file fields and the old-file rule.
"""
from lib import Fig

SLUG = "calibration-workflow"
TITLE = "Calibration workflow"
DESC = ("Measure a reference workload's traces and energy, then perf-sentinel calibrate counts each service's "
        "ops and energy over the same interval, sets factor = measured energy over the weighted proxy energy, "
        "validates it and writes the TOML file; the config loads it and prices each op of a calibrated service "
        "at measured x w / mean_weight, old files falling back to the flat proxy, with a +cal model tag.")
W = 1040

# Code constants the figure draws, checked against the Rust sources by build.py.
PROXY_KWH = "1e-7"
MIN_CALIBRATION_OPS = 1000
MAX_FACTOR = 10
MIN_FACTOR = 0.1
RUST_INPUTS = {
    "crates/sentinel-core/src/score/carbon.rs": {"ENERGY_PER_IO_OP_KWH": float(PROXY_KWH)},
    "crates/sentinel-core/src/calibrate.rs": {
        "MIN_CALIBRATION_OPS": MIN_CALIBRATION_OPS,
        "MAX_PLAUSIBLE_FACTOR": MAX_FACTOR,
        "MIN_PLAUSIBLE_FACTOR": MIN_FACTOR,
    },
}
L_WEIGHTED = f"weighted proxy energy (Σ {PROXY_KWH} × w)"
L_FLAT = f"{PROXY_KWH} kWh × `factor`"
L_MIN = f"warn under {MIN_CALIBRATION_OPS} ops (judgement)"
L_FACTOR = f"warn above {MAX_FACTOR}× or below {MIN_FACTOR}×"

TITLE_FR = "Workflow de calibration"
DESC_FR = ("Mesurer les traces et l'énergie d'une charge de référence, puis perf-sentinel calibrate compte les "
           "opérations et l'énergie de chaque service sur le même intervalle, fixe factor = énergie mesurée sur "
           "énergie proxy pondérée, le valide et écrit le fichier TOML ; la configuration le charge et chiffre chaque "
           "opération d'un service calibré à mesuré x w / mean_weight, les anciens fichiers revenant au proxy fixe, "
           "avec un suffixe de modèle +cal.")
# English label -> French label; `code` spans are never translated.
# Numbers take decimal commas on the way out.
FR = {
    "1 · Measure": "1 · Mesurer",
    "one reference run": "une exécution de référence",
    "2 · Calibrate": "2 · Calibrer",
    "3 · Use": "3 · Utiliser",
    "while the file is configured": "tant que le fichier est configuré",
    "Run a workload": "Lancer une charge",
    "reference traffic": "trafic de référence",
    "Collect traces": "Recueillir les traces",
    "or an OTLP export": "ou un export OTLP",
    "Collect energy": "Recueillir l'énergie",
    "Scaphandre CSV export": "export CSV de Scaphandre",
    "or cloud monitoring": "ou supervision du cloud",
    "Parse traces": "Analyser les traces",
    "I/O ops per service, each with": "opérations I/O par service,",
    "its per-verb weight w": "avec leur poids par verbe w",
    "Parse the energy CSV": "Analyser le CSV d'énergie",
    "`power_watts` or `energy_kwh`": "`power_watts` ou `energy_kwh`",
    "format read from the header": "format lu dans l'en-tête",
    "Count over the same interval": "Compter sur le même intervalle",
    "ops and energy per service, same window;": "opérations et énergie par service,\nsur la même fenêtre ;",
    "the first `energy_kwh` row opens the window": "la première ligne `energy_kwh`\nouvre la fenêtre",
    "Compute the factor": "Calculer le facteur",
    "`factor` = measured energy /": "`factor` = énergie mesurée /",
    L_WEIGHTED: f"énergie proxy pondérée (Σ {PROXY_KWH} × w)",
    "w = 1 with `per_operation_coefficients` off": "w = 1 si `per_operation_coefficients`\nest désactivé",
    "Validate": "Valider",
    "reject negative values": "rejeter les valeurs négatives",
    L_FACTOR: f"avertir au-dessus de {MAX_FACTOR}× ou sous {MIN_FACTOR}×",
    L_MIN: f"avertir sous {MIN_CALIBRATION_OPS:,} opérations (jugement)".replace(",", " "),
    "Write the TOML file": "Écrire le fichier TOML",
    "in `[calibration]`:": "dans `[calibration]` :",
    "per service, in `[calibration.services]`:": "par service, dans `[calibration.services]` :",
    "Point the config at the file": "Déclarer le fichier",
    "`calibration_file` = its path": "`calibration_file` = son chemin",
    "Load at startup": "Charger au démarrage",
    "a file without `mean_weight`": "un fichier sans `mean_weight`",
    "loads with one warning": "se charge avec un avertissement",
    "Price each op of the service": "Chiffrer chaque opération",
    "measured × w / `mean_weight`": "mesuré × w / `mean_weight`",
    "weights off: measured per op": "poids désactivés :\nmesure par opération",
    "old files: flat proxy,": "anciens fichiers : proxy fixe,",
    L_FLAT: L_FLAT,
    "Tag the model": "Marquer le modèle",
    "`+cal`, e.g. `io_proxy_v2+cal`": "`+cal`, p. ex. `io_proxy_v2+cal`",
    "measured backends still win": "les sources mesurées priment",
}
NOTE = {
    "en": ("Readings cover the", "service's own host only:", "database and broker",
           "power belongs to their", "own `[green]` sections."),
    "fr": ("Les lectures couvrent le", "seul hôte du service :", "la puissance de la base",
           "et du broker relève de", "leurs sections `[green]`."),
}


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    zy, y0 = 32, 88
    z1x, z1w = 32, 248
    z2x, z2w = 312, 360
    z3x, z3w = 704, 304
    b1x, b1w = z1x + 20, 208
    b2x, b2w, pw = z2x + 20, 320, 256
    b3x, b3w = z3x + 20, 264

    # 1. Measure
    a = f.node(b1x, y0, b1w, [("name", "Run a workload"), ("body", "reference traffic")])
    b = f.node(b1x, a[1] + a[3] + 32, b1w, [
        ("name", "Collect traces"), ("mono", "`perf-sentinel analyze`"), ("body", "or an OTLP export")])
    c = f.node(b1x, b[1] + b[3] + 32, b1w, [
        ("name", "Collect energy"), ("body", "Scaphandre CSV export"), ("body", "or cloud monitoring")])

    # 2. Calibrate
    pt = f.node(b2x, b[1], pw, [
        ("name", "Parse traces"), ("body", "I/O ops per service, each with"), ("body", "its per-verb weight w")])
    pc = f.node(b2x, c[1], pw, [
        ("name", "Parse the energy CSV"), ("mono", "`power_watts` or `energy_kwh`"),
        ("body", "format read from the header")])
    d = f.node(b2x, max(pc[1] + pc[3], c[1] + c[3]) + 32, b2w, [
        ("name", "Count over the same interval"),
        ("body", "ops and energy per service, same window;"),
        ("body", "the first `energy_kwh` row opens the window"),
    ])
    e = f.node(b2x, d[1] + d[3] + 28, b2w, [
        ("name", "Compute the factor"),
        ("mono", "`factor` = measured energy /"),
        ("mono", L_WEIGHTED),
        ("body", "w = 1 with `per_operation_coefficients` off"),
    ], kind="focal")
    v = f.node(b2x, e[1] + e[3] + 28, b2w, [
        ("name", "Validate"),
        ("body", "reject negative values"),
        ("body", L_FACTOR),
        ("body", L_MIN),
    ])
    # per_operation_coefficients and base_energy_per_io_op_kwh are keys of the
    # [calibration] table, the five fields repeat per service (calibrate.rs).
    t = f.node(b2x, v[1] + v[3] + 28, b2w, [
        ("name", "Write the TOML file"),
        ("mono", "`.perf-sentinel-calibration.toml`"),
        ("body", "in `[calibration]`:"),
        ("mono", "`base_energy_per_io_op_kwh`,"),
        ("mono", "`per_operation_coefficients`"),
        ("body", "per service, in `[calibration.services]`:"),
        ("mono", "`factor`, `measured_energy_per_op_kwh`,"),
        ("mono", "`total_ops`, `total_energy_kwh`,"),
        ("mono", "`mean_weight`"),
    ])

    # 3. Use
    cfg = f.node(b3x, d[1], b3w, [
        ("name", "Point the config at the file"), ("mono", "`[green]`"), ("mono", "`calibration_file` = its path")])
    ld = f.node(b3x, cfg[1] + cfg[3] + 28, b3w, [
        ("name", "Load at startup"), ("body", "a file without `mean_weight`"), ("body", "loads with one warning")])
    pr = f.node(b3x, ld[1] + ld[3] + 28, b3w, [
        ("name", "Price each op of the service"),
        ("mono", "measured × w / `mean_weight`"),
        ("body", "weights off: measured per op"),
        ("body", "old files: flat proxy,"),
        ("mono", L_FLAT),
    ], kind="focal")
    tg = f.node(b3x, pr[1] + pr[3] + 28, b3w, [
        ("name", "Tag the model"), ("mono", "`+cal`, e.g. `io_proxy_v2+cal`"), ("body", "measured backends still win")])

    bottom = max(t[1] + t[3], tg[1] + tg[3]) + 24
    zh = bottom - zy
    f.zone(z1x, zy, z1w, zh, "1 · Measure", "one reference run")
    f.zone(z2x, zy, z2w, zh, "2 · Calibrate", "`perf-sentinel calibrate`")
    f.zone(z3x, zy, z3w, zh, "3 · Use", "while the file is configured")
    ny = c[1] + c[3] + 44
    for i, s in enumerate(NOTE[lang]):
        f.text(b1x, ny + 16 * i, s, "note", translated=True)

    mid = lambda n: n[1] + n[3] / 2
    cx = lambda n: n[0] + n[2] / 2
    # Measure
    f.wire([(cx(a), a[1] + a[3]), (cx(a), b[1])])
    f.wire([(b1x, mid(a)), (b1x - 12, mid(a)), (b1x - 12, mid(c)), (b1x, mid(c))])
    # Into calibrate
    f.wire([(b1x + b1w, b[1] + 26), (b2x, b[1] + 26)])
    f.wire([(b1x + b1w, c[1] + 26), (b2x, c[1] + 26)])
    f.wire([(b2x + pw, mid(pt)), (b2x + pw + 32, mid(pt)), (b2x + pw + 32, d[1])])
    f.wire([(cx(pc), pc[1] + pc[3]), (cx(pc), d[1])])
    for up, dn in ((d, e), (e, v), (v, t)):
        f.wire([(cx(up), up[1] + up[3]), (cx(up), dn[1])])
    # Into use
    f.wire([(b2x + b2w, mid(t)), (z2x + z2w + 16, mid(t)), (z2x + z2w + 16, mid(cfg)), (b3x, mid(cfg))])
    for up, dn in ((cfg, ld), (ld, pr), (pr, tg)):
        f.wire([(cx(up), up[1] + up[3]), (cx(up), dn[1])])

    H = bottom + 24
    return f.svg(W, H, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
