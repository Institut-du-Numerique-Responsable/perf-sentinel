"""correlator-eca: the stratified event-coincidence test behind cross-trace correlations.

Checked against crates/sentinel-core/src/detect/correlate_cross/stats.rs (strata,
coincidence probability, Poisson-binomial tail, BH and BY q-values) and
correlate_cross.rs (defaults: 5 s lag, `min_co_occurrences` 5, `fdr_alpha` 0.05),
and against the "Significance test and publication" section of
docs/design/04-DETECTION.md. The timeline is a made-up example: counts only, no
p-value is computed from it. Its sources lie at least 5 s apart, so de-clustering
counts every one of them.
"""
from lib import Fig, fmt

SLUG = "correlator-eca"
TITLE = "Stratified coincidence test of a correlation"
DESC = ("Source and target findings sit on an event-time axis, capped at ingest time and cut into 30 s strata. "
        "Each stratum counts its sources and targets and gives the chance that a target falls in a source's lag "
        "window by chance, so a traffic spike shared by both services is expected inside its own stratum. The "
        "observed count K is set against the count independence predicts, E[K], the sum over strata of sources "
        "times that chance. A Poisson-binomial tail that counts a burst of sources once and, for findings that "
        "arrive in order, errs toward larger values gives the p-value, Benjamini-Hochberg turns it "
        "into a q-value over every pair that could pair, and the pair is published when q is at most fdr_alpha "
        "and K at least min_co_occurrences.")
W = 1040

# Code constants the figure draws, checked against the Rust sources by build.py.
STRATUM_MS = 30_000
EXACT_MAX_SOURCES = 200
RUST_INPUTS = {
    "crates/sentinel-core/src/detect/correlate_cross/stats.rs": {
        "STRATUM_MS": STRATUM_MS, "EXACT_MAX_SOURCES": EXACT_MAX_SOURCES,
    },
}
STRATUM_S = STRATUM_MS // 1000
LAG_S = 5  # CorrelationConfig::default().lag_threshold_ms, a struct field build.py cannot read

# The example, in seconds from the start of stratum 0. Stratum 2 holds a spike
# shared by both services.
SOURCES = (6, 38, 50, 62, 68, 73, 79, 85, 104)
TARGETS = (9, 22, 41, 64, 70, 75, 81, 87, 117)
STRATA = 4

TITLE_FR = "Test de coïncidence stratifié d'une corrélation"
DESC_FR = ("Les findings source et cible se placent sur un axe en temps d'événement, plafonné au temps d'ingestion "
           "et découpé en strates de 30 s. Chaque strate compte ses sources et ses cibles et donne la probabilité "
           "qu'une cible tombe par hasard dans la fenêtre de décalage d'une source : un pic de trafic commun aux deux "
           "services est donc attendu dans sa propre strate. Le compte observé K est comparé au compte que prédit "
           "l'indépendance, E[K], la somme sur les strates des sources multipliées par cette probabilité. Une queue "
           "de Poisson-binomiale qui compte une seule fois une rafale de sources et, pour des findings reçus dans "
           "l'ordre, pèche par excès donne la p-value, Benjamini-Hochberg en tire une q-value sur toutes les "
           "paires qui pouvaient s'apparier, et la paire est publiée quand q vaut au plus fdr_alpha et K au moins "
           "min_co_occurrences.")
# English label -> French label; formulas map to themselves, `code` spans are
# never translated. Numbers take decimal commas on the way out.
FR = {
    "Event-time strata": "Strates en temps d'événement",
    "event time capped at ingest time, cut into 30 s strata":
        "temps d'événement plafonné au temps d'ingestion, en strates de 30 s",
    "source": "source",
    "target": "cible",
    "b = 0": "b = 0", "b = 1": "b = 1", "b = 2": "b = 2", "b = 3": "b = 3",
    "shared spike": "pic commun",
    "0 s": "0 s", "30 s": "30 s", "60 s": "60 s", "90 s": "90 s", "120 s": "120 s",
    "N_b sources": "N_b sources",
    "n_b targets": "n_b cibles",
    "lag window after a source, `lag_threshold_ms`, 5 s by default":
        "fenêtre de décalage après une source,\n`lag_threshold_ms`, 5 s par défaut",
    "target in a lag window: a coincidence": "cible dans une fenêtre : une coïncidence",
    "target outside every lag window": "cible hors de toute fenêtre",
    "For each stratum": "Pour chaque strate",
    "Chance of a coincidence": "Probabilité d'une coïncidence",
    "p_b: a target falls in a source's lag": "p_b : une cible tombe par hasard dans",
    "window by chance, the n_b targets": "la fenêtre d'une source, les n_b cibles",
    "spread evenly over the stratum": "réparties uniformément dans la strate",
    "Observed against expected": "Observé contre attendu",
    "K: sources followed by a target": "K : sources suivies d'une cible",
    "within the lag window": "dans la fenêtre de décalage",
    "E[K] = sum over b of N_b · p_b": "E[K] = somme sur b de N_b · p_b",
    "the count independence predicts": "le compte que prédit l'indépendance",
    "p-value": "p-value",
    "p = P(X >= K)": "p = P(X >= K)",
    "X: Poisson-binomial, one trial per source": "X : Poisson-binomiale, un essai par source",
    "a burst within the lag is one source": "une rafale dans le délai vaut une source",
    "errs high where the model simplifies": "pèche par excès là où le modèle simplifie",
    f"normal approximation above {EXACT_MAX_SOURCES} sources":
        f"loi normale au-delà de {EXACT_MAX_SOURCES} sources",
    "Over the whole family": "Sur toute la famille",
    "Benjamini-Hochberg q-value": "q-value de Benjamini-Hochberg",
    "m: every ordered pair of endpoints": "m : toutes les paires ordonnées",
    "that could pair in the window": "d'endpoints qui pouvaient s'apparier",
    "`fdr_method = \"by\"` for any dependence": "`fdr_method = \"by\"` pour toute dépendance",
    "Published": "Publiée",
    "q at most `fdr_alpha`, 0.05 by default,": "q au plus `fdr_alpha`, 0.05 par défaut,",
    "and K at least `min_co_occurrences`, 5": "et K au moins `min_co_occurrences`, 5",
    "served on `/api/correlations`": "exposée sur `/api/correlations`",
}
NOTE = {
    "en": ("Stratum 2 holds a spike shared by both services. Its many",
           "targets raise p_b there, so the coincidences it brings are",
           "expected: a burst weighs on its own stratum only."),
    "fr": ("La strate 2 porte un pic commun aux deux services. Ses",
           "nombreuses cibles y élèvent p_b : les coïncidences qu'il",
           "apporte sont attendues, un pic ne pèse que sur sa strate."),
}


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)

    # Right column first: the zone on the left takes its height.
    rx, rw = 704, 304
    rcx = rx + rw / 2
    chain = [
        ("step", [("tag", "For each stratum"), ("name", "Chance of a coincidence"),
                  ("body", "p_b: a target falls in a source's lag"), ("body", "window by chance, the n_b targets"),
                  ("body", "spread evenly over the stratum")]),
        ("focal", [("name", "Observed against expected"), ("body", "K: sources followed by a target"),
                   ("body", "within the lag window"), ("mono", "E[K] = sum over b of N_b · p_b"),
                   ("body", "the count independence predicts")]),
        ("step", [("name", "p-value"), ("mono", "p = P(X >= K)"),
                  ("body", "X: Poisson-binomial, one trial per source"),
                  ("body", "a burst within the lag is one source"),
                  ("body", "errs high where the model simplifies"),
                  ("body", f"normal approximation above {EXACT_MAX_SOURCES} sources")]),
        ("step", [("tag", "Over the whole family"), ("name", "Benjamini-Hochberg q-value"),
                  ("body", "m: every ordered pair of endpoints"), ("body", "that could pair in the window"),
                  ("body", "`fdr_method = \"by\"` for any dependence")]),
        ("step", [("name", "Published"), ("body", "q at most `fdr_alpha`, 0.05 by default,"),
                  ("body", "and K at least `min_co_occurrences`, 5"),
                  ("body", "served on `/api/correlations`")]),
    ]
    y = 32
    boxes = []
    for kind, lines in chain:
        boxes.append(f.node(rx, y, rw, lines, kind=kind))
        y += boxes[-1][3] + 24
    for a, b in zip(boxes, boxes[1:]):
        f.wire([(rcx, a[1] + a[3]), (rcx, b[1])])
    bottom = boxes[-1][1] + boxes[-1][3]

    # Left zone: the timeline.
    zx, zy, zw = 32, 32, 640
    zh = bottom - zy
    f.zone(zx, zy, zw, zh, "Event-time strata", "event time capped at ingest time, cut into 30 s strata")
    x0, sw = 148, 120
    px = lambda sec: x0 + sw * sec / STRATUM_S
    lag_px = sw * LAG_S / STRATUM_S
    head, ys, yt, axis = 100, 168, 256, 300

    # Spike stratum and strata boundaries, under the lanes.
    f.raw(f'<rect x="{px(2 * STRATUM_S)}" y="{head - 18}" width="{sw}" height="{axis - head + 18}" '
          f'fill="{f.c("band")}"/>', "under")
    for b in range(STRATA + 1):
        x = px(b * STRATUM_S)
        f.raw(f'<line x1="{fmt(x)}" y1="{head - 18}" x2="{fmt(x)}" y2="{axis}" stroke="{f.c("band_stroke")}" '
              f'stroke-width="1" stroke-dasharray="3,3"/>', "under")
        f.text(x, axis + 18, f"{b * STRATUM_S} s", "monom", anchor="middle", layer="under")
    for b in range(STRATA):
        f.text(px((b + 0.5) * STRATUM_S), head, f"b = {b}", "mono", anchor="middle", layer="under")
    f.text(px(2.5 * STRATUM_S), head + 16, "shared spike", "tag", anchor="middle", layer="under")

    # Lanes and axis.
    for yl, name in ((ys, "source"), (yt, "target")):
        f.raw(f'<line x1="{x0}" y1="{yl}" x2="{fmt(px(STRATA * STRATUM_S))}" y2="{yl}" stroke="{f.c("grid")}" '
              f'stroke-width="1.4"/>', "under")
        f.text(52, yl + 4, name, "tag", fill="ink", layer="under")
    f.raw(f'<line x1="{x0}" y1="{axis}" x2="{fmt(px(STRATA * STRATUM_S))}" y2="{axis}" stroke="{f.c("muted")}" '
          f'stroke-width="1"/>', "under")

    # Lag window after each source, on the target lane.
    for s in SOURCES:
        f.raw(f'<line x1="{fmt(px(s))}" y1="{ys}" x2="{fmt(px(s))}" y2="{yt - 8}" stroke="{f.c("band_stroke")}" '
              f'stroke-width="1" stroke-dasharray="2,2"/>', "wires")
        f.raw(f'<rect x="{fmt(px(s))}" y="{yt - 8}" width="{fmt(lag_px)}" height="16" '
              f'fill="{f.c("node")}" fill-opacity="0.7" stroke="{f.c("band_stroke")}" stroke-width="1"/>', "wires")
    for s in SOURCES:
        f.raw(f'<circle cx="{fmt(px(s))}" cy="{ys}" r="4" fill="{f.c("ink")}"/>', "nodes")
    for t in TARGETS:
        hit = any(s <= t <= s + LAG_S for s in SOURCES)
        fill = f.c("ink") if hit else f.c("paper")
        f.raw(f'<circle cx="{fmt(px(t))}" cy="{yt}" r="4" fill="{fill}" stroke="{f.c("ink")}" stroke-width="1.4"/>',
              "nodes")

    # Per-stratum counts.
    yc = axis + 52
    for i, (label, events) in enumerate((("N_b sources", SOURCES), ("n_b targets", TARGETS))):
        yy = yc + 24 * i
        f.text(52, yy, label, "monom", layer="under")
        for b in range(STRATA):
            n = sum(b * STRATUM_S <= e < (b + 1) * STRATUM_S for e in events)
            f.text(px((b + 0.5) * STRATUM_S), yy, str(n), "value", anchor="middle", layer="under")

    # Legend, halfway between the counts and the note on the zone floor.
    note_y = bottom - 28 - 16 * (len(NOTE[lang]) - 1)
    legend_lag = f.t("lag window after a source, `lag_threshold_ms`, 5 s by default").split("\n")
    legend_h = 16 * (len(legend_lag) - 1) + 24 + 24
    yl = (yc + 24 + note_y - legend_h) // 2
    f.raw(f'<rect x="52" y="{yl - 9}" width="{fmt(lag_px)}" height="12" fill="{f.c("node")}" '
          f'stroke="{f.c("band_stroke")}" stroke-width="1"/>', "nodes")
    f.text_lines(84, yl, legend_lag, "body")
    yl += 16 * (len(legend_lag) - 1) + 24
    f.raw(f'<circle cx="62" cy="{yl - 4}" r="4" fill="{f.c("ink")}" stroke="{f.c("ink")}" stroke-width="1.4"/>', "nodes")
    f.text(84, yl, "target in a lag window: a coincidence", "body")
    yl += 24
    f.raw(f'<circle cx="62" cy="{yl - 4}" r="4" fill="{f.c("paper")}" stroke="{f.c("ink")}" stroke-width="1.4"/>',
          "nodes")
    f.text(84, yl, "target outside every lag window", "body")

    f.text_lines(52, note_y, NOTE[lang], "note")
    f.wire([(zx + zw, boxes[0][1] + boxes[0][3] / 2), (rx, boxes[0][1] + boxes[0][3] / 2)])
    return f.svg(W, bottom + 32, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
