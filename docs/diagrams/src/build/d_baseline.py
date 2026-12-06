"""baseline-flow: where the baseline and the gate sit in CI.

Redraw of the former docs/diagrams/mmd/baseline-flow.mmd, checked against
docs/CI.md and docs/ci-templates/ (github-actions.yml,
github-actions-baseline.yml, gitlab-ci.yml, jenkinsfile.groovy): the test
stage under capture, the publish before the trunk gate, the 404-tolerant
fetch, and the Jenkins route through the Copy Artifact plugin.
"""
from lib import Fig

SLUG = "baseline-flow"
TITLE = "Baseline and gate placement in CI"
DESC = ("On every push to the default branch, the integration tests run, analyze writes baseline.json, the job "
        "publishes it, then gates the merged state; on every push to a pull request, the tests run, the job "
        "fetches the trunk baseline for the Diff tab of report, which only informs, and analyze --ci gates on "
        "absolute thresholds and blocks the merge.")
W = 1040

TITLE_FR = "Baseline et place du gate en CI"
DESC_FR = ("À chaque push sur la branche par défaut, les tests d'intégration tournent, analyze écrit baseline.json, "
           "le job la publie, puis passe le gate sur l'état fusionné. À chaque push d'une pull request, les tests "
           "tournent, le job récupère la baseline du tronc pour l'onglet Diff de report, qui informe seulement, et "
           "analyze --ci applique des seuils absolus et bloque la fusion.")
# English label -> French label; `code` spans are never translated.
FR = {
    "Default branch": "Branche par défaut",
    "every push": "à chaque push",
    "Integration tests": "Tests d'intégration",
    "the suite present on `main`,": "la suite présente sur `main`,",
    "run under `capture`": "lancée sous `capture`",
    "`analyze --format json`": "`analyze --format json`",
    "writes `baseline.json`": "écrit `baseline.json`",
    "Publish the baseline": "Publier la baseline",
    "gh-pages or GitLab Pages,": "gh-pages ou GitLab Pages,",
    "overwritten each push": "écrasée à chaque push",
    "`analyze --ci`": "`analyze --ci`",
    "runs after the publish:": "après la publication :",
    "a red trunk keeps": "un tronc rouge garde",
    "the baseline fresh": "la baseline à jour",
    "`baseline.json`": "`baseline.json`",
    "a report JSON, 10 to 50 KB": "rapport JSON de 10 à 50 Ko",
    "Jenkins: the last successful build,": "Jenkins : le dernier build réussi,",
    "through the Copy Artifact plugin": "par le plugin Copy Artifact",
    "Pull request": "Pull request",
    "Fetch the baseline": "Récupérer la baseline",
    "404 tolerated: no Diff tab": "404 toléré :\nsans onglet Diff",
    "the branch's own suite,": "la suite de la branche,",
    "`report`": "`report`",
    "`--before baseline.json`": "`--before baseline.json`",
    "Diff tab, informational": "onglet Diff, indicatif",
    "absolute thresholds,": "seuils absolus,",
    "no baseline": "sans baseline",
    "Blocks the merge": "Bloque la fusion",
}
NOTE = ("A new scenario reads as New until it", "merges and the next trunk run puts it",
        "in the baseline. Nothing carries over", "between two pushes of one pull request:",
        "the Diff shows its whole delta.")
NOTE_FR = ("Un nouveau scénario apparaît comme New", "jusqu'à sa fusion et au passage suivant",
           "du tronc. Rien ne passe d'un push à", "l'autre d'une pull request : le Diff",
           "montre tout son écart.")


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    cols = (52, 292, 532, 772)
    cw = 216

    # Trunk (github-actions-baseline.yml, CI.md "Baseline").
    trunk_l = [
        ([("name", "Integration tests"), ("body", "the suite present on `main`,"), ("body", "run under `capture`")],
         "step"),
        ([("name", "`analyze --format json`"), ("body", "writes `baseline.json`")], "step"),
        ([("name", "Publish the baseline"), ("body", "gh-pages or GitLab Pages,"), ("body", "overwritten each push")],
         "step"),
        ([("name", "`analyze --ci`"), ("body", "runs after the publish:"), ("body", "a red trunk keeps"),
          ("body", "the baseline fresh")], "focal"),
    ]
    th = max(f.height(lines) for lines, _ in trunk_l)
    trunk = [f.node(x, 88, cw, lines, kind=kind, h=th) for x, (lines, kind) in zip(cols, trunk_l)]
    tzb = 88 + th + 24
    f.zone(32, 24, 976, tzb - 24, "Default branch", "every push")

    # The stored baseline (CI.md "Storage footprint" and the Jenkins section).
    store = f.node(500, tzb + 32, 280, [
        ("name", "`baseline.json`"), ("body", "a report JSON, 10 to 50 KB"), ("gap", 4),
        ("note", "Jenkins: the last successful build,"), ("note", "through the Copy Artifact plugin"),
    ])

    # Pull request (github-actions.yml): diff path above, gate path below.
    pz = store[1] + store[3] + 32
    r1 = pz + 64
    fetch = f.node(cols[2], r1, cw, [("name", "Fetch the baseline"), ("mono", "`curl`"),
                                     ("body", "404 tolerated: no Diff tab")])
    rep = f.node(cols[3], r1, cw, [("name", "`report`"), ("mono", "`--before baseline.json`"),
                                   ("body", "Diff tab, informational")], h=fetch[3])
    r2 = r1 + fetch[3] + 48
    tests = f.node(cols[0], r2, cw, [("name", "Integration tests"), ("body", "the branch's own suite,"),
                                     ("body", "run under `capture`")])
    gate = f.node(cols[1], r2, cw, [("name", "`analyze --ci`"), ("body", "absolute thresholds,"),
                                    ("body", "no baseline")], kind="focal", h=tests[3])
    block = f.node(cols[2], r2, cw, [("name", "Blocks the merge")], h=tests[3])
    pzb = r2 + tests[3] + 24
    f.zone(32, pz, 976, pzb - pz, "Pull request", "every push")
    for i, s in enumerate(NOTE if lang == "en" else NOTE_FR):
        f.text(cols[0], r1 + 12 + 16 * i, s, "note", translated=True)

    # Wires.
    for a, b in zip(trunk, trunk[1:]):
        m = a[1] + a[3] / 2
        f.wire([(a[0] + cw, m), (b[0], m)])
    sx = cols[2] + cw / 2
    f.wire([(sx, trunk[2][1] + th), (sx, store[1])], dashed=True)
    f.wire([(sx, store[1] + store[3]), (sx, fetch[1])], dashed=True)
    fm = fetch[1] + fetch[3] / 2
    f.wire([(cols[2] + cw, fm), (cols[3], fm)])
    gy = r1 + fetch[3] + 24
    f.wire([(cols[0] + cw / 2, tests[1]), (cols[0] + cw / 2, gy), (cols[3] + cw / 2, gy),
            (cols[3] + cw / 2, rep[1] + rep[3])])
    tm = tests[1] + tests[3] / 2
    f.wire([(cols[0] + cw, tm), (cols[1], tm)])
    f.wire([(cols[1] + cw, tm), (cols[2], tm)])

    H = pzb + 24
    return f.svg(W, H, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
