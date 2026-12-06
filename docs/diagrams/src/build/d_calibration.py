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

TITLE_FR = "Processus de calibration"
DESC_FR = ("Mesurer les traces et l'énergie d'une charge de référence, puis perf-sentinel calibrate compte les "
           "opérations et l'énergie de chaque service sur le même intervalle, fixe factor = énergie mesurée sur "
           "énergie proxy pondérée, le valide et écrit le fichier TOML ; la configuration le charge et chiffre chaque "
           "opération d'un service calibré à mesuré x w / mean_weight, les anciens fichiers revenant au proxy fixe, "
           "avec un suffixe de modèle +cal.")
# English label -> French label; identifiers map to themselves.
# Numbers take decimal commas on the way out.
FR = {
    "1 · Measure": "1 · Mesurer",
    "one reference run": "une exécution de référence",
    "2 · Calibrate": "2 · Calibrer",
    "perf-sentinel calibrate": "perf-sentinel calibrate",
    "3 · Use": "3 · Utiliser",
    "while the file is configured": "tant que le fichier est configuré",
    "Run a workload": "Lancer une charge",
    "reference traffic": "trafic de référence",
    "Collect traces": "Recueillir les traces",
    "perf-sentinel analyze": "perf-sentinel analyze",
    "or an OTLP export": "ou un export OTLP",
    "Collect energy": "Recueillir l'énergie",
    "Scaphandre CSV export": "export CSV de Scaphandre",
    "or cloud monitoring": "ou supervision cloud",
    "Parse traces": "Analyser les traces",
    "I/O ops per service, each with": "opérations I/O par service,",
    "its per-verb weight w": "avec leur poids par verbe w",
    "Parse the energy CSV": "Analyser le CSV d'énergie",
    "power_watts or energy_kwh": "power_watts ou energy_kwh",
    "format read from the header": "format lu dans l'en-tête",
    "Count over the same interval": "Compter sur le même intervalle",
    "ops and energy per service, same window;": "opérations et énergie par service,\nsur la même fenêtre ;",
    "the first energy_kwh row opens the window": "la première ligne energy_kwh\nouvre la fenêtre",
    "Compute the factor": "Calculer le facteur",
    "factor = measured energy /": "factor = énergie mesurée /",
    "weighted proxy energy (Σ 1e-7 × w)": "énergie proxy pondérée (Σ 1e-7 × w)",
    "w = 1 when per_operation_coefficients off": "w = 1 sans per_operation_coefficients",
    "Validate": "Valider",
    "reject negative values": "rejeter les valeurs négatives",
    "warn above 10× or below 0.1×": "avertir au-dessus de 10× ou sous 0.1×",
    "warn under 1000 ops (judgement)": "avertir sous 1 000 opérations (jugement)",
    "Write the TOML": "Écrire le TOML",
    ".perf-sentinel-calibration.toml": ".perf-sentinel-calibration.toml",
    "per service:": "par service :",
    "factor, measured_energy_per_op_kwh,": "factor, measured_energy_per_op_kwh,",
    "total_ops, total_energy_kwh, mean_weight": "total_ops, total_energy_kwh, mean_weight",
    "and per_operation_coefficients": "et per_operation_coefficients",
    "Point the config at it": "Déclarer le fichier",
    "[green]": "[green]",
    "calibration_file = path": "calibration_file = chemin",
    "Load at startup": "Charger au démarrage",
    "a file without mean_weight": "un fichier sans mean_weight",
    "loads with one warning": "se charge avec un avertissement",
    "Price each op of the service": "Chiffrer chaque opération",
    "measured × w / mean_weight": "mesuré × w / mean_weight",
    "weights off: measured per op": "sans poids : mesure par opération",
    "old files: flat proxy,": "anciens fichiers : proxy fixe,",
    "1e-7 kWh × factor": "1e-7 kWh × factor",
    "Tag the model": "Marquer le modèle",
    "+cal, e.g. io_proxy_v2+cal": "+cal, p. ex. io_proxy_v2+cal",
    "measured backends still win": "les sources mesurées priment",
    "Readings cover the": "Les lectures couvrent le",
    "service's own host only:": "seul hôte du service :",
    "database and broker": "la puissance de la base",
    "power belongs to their": "et du broker relève de",
    "own [green] sections.": "leurs sections [green].",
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
        ("name", "Collect traces"), ("mono", "perf-sentinel analyze"), ("body", "or an OTLP export")])
    c = f.node(b1x, b[1] + b[3] + 32, b1w, [
        ("name", "Collect energy"), ("body", "Scaphandre CSV export"), ("body", "or cloud monitoring")])

    # 2. Calibrate
    pt = f.node(b2x, b[1], pw, [
        ("name", "Parse traces"), ("body", "I/O ops per service, each with"), ("body", "its per-verb weight w")])
    pc = f.node(b2x, c[1], pw, [
        ("name", "Parse the energy CSV"), ("mono", "power_watts or energy_kwh"), ("body", "format read from the header")])
    d = f.node(b2x, max(pc[1] + pc[3], c[1] + c[3]) + 32, b2w, [
        ("name", "Count over the same interval"),
        ("body", "ops and energy per service, same window;"),
        ("body", "the first energy_kwh row opens the window"),
    ])
    e = f.node(b2x, d[1] + d[3] + 28, b2w, [
        ("name", "Compute the factor"),
        ("mono", "factor = measured energy /"),
        ("mono", "weighted proxy energy (Σ 1e-7 × w)"),
        ("body", "w = 1 when per_operation_coefficients off"),
    ], kind="focal")
    v = f.node(b2x, e[1] + e[3] + 28, b2w, [
        ("name", "Validate"),
        ("body", "reject negative values"),
        ("body", "warn above 10× or below 0.1×"),
        ("body", "warn under 1000 ops (judgement)"),
    ])
    t = f.node(b2x, v[1] + v[3] + 28, b2w, [
        ("name", "Write the TOML"),
        ("mono", ".perf-sentinel-calibration.toml"),
        ("body", "per service:"),
        ("monom", "factor, measured_energy_per_op_kwh,"),
        ("monom", "total_ops, total_energy_kwh, mean_weight"),
        ("body", "and per_operation_coefficients"),
    ])

    # 3. Use
    cfg = f.node(b3x, d[1], b3w, [
        ("name", "Point the config at it"), ("mono", "[green]"), ("mono", "calibration_file = path")])
    ld = f.node(b3x, cfg[1] + cfg[3] + 28, b3w, [
        ("name", "Load at startup"), ("body", "a file without mean_weight"), ("body", "loads with one warning")])
    pr = f.node(b3x, ld[1] + ld[3] + 28, b3w, [
        ("name", "Price each op of the service"),
        ("mono", "measured × w / mean_weight"),
        ("body", "weights off: measured per op"),
        ("body", "old files: flat proxy,"),
        ("mono", "1e-7 kWh × factor"),
    ], kind="focal")
    tg = f.node(b3x, pr[1] + pr[3] + 28, b3w, [
        ("name", "Tag the model"), ("mono", "+cal, e.g. io_proxy_v2+cal"), ("body", "measured backends still win")])

    bottom = max(t[1] + t[3], tg[1] + tg[3]) + 24
    zh = bottom - zy
    f.zone(z1x, zy, z1w, zh, "1 · Measure", "one reference run")
    f.zone(z2x, zy, z2w, zh, "2 · Calibrate", "perf-sentinel calibrate", sub_style="monom")
    f.zone(z3x, zy, z3w, zh, "3 · Use", "while the file is configured")
    ny = c[1] + c[3] + 44
    for i, s in enumerate(("Readings cover the", "service's own host only:",
                           "database and broker", "power belongs to their",
                           "own [green] sections.")):
        f.text(b1x, ny + 16 * i, s, "note")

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
