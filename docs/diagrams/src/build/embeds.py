#!/usr/bin/env python3
"""One-shot: insert the <picture> embeds of attributed-vs-saved and uncertainty-bounds
into docs/ENERGY.md, docs/METHODOLOGY.md and their FR mirrors, and point the FR docs
that already embedded carbon-scoring and calibration-workflow at the French SVGs.

Already applied. It refuses to run twice (each doc must not name the figure yet), so
it is kept as the record of where the figures sit, not as a step of the build.
"""
import pathlib

DOCS = pathlib.Path(__file__).resolve().parents[3]  # docs/diagrams/src/build/embeds.py -> docs/
BASE = "https://raw.githubusercontent.com/Institut-du-Numerique-Responsable/perf-sentinel/main/docs/diagrams/svg"
SUFFIX = {"en": "", "fr": "_fr"}

ALT = {
    ("attributed-vs-saved", "en"): "Illustrative server power model, for a window whose energy includes idle power (cloud SPECpower, Redfish, a calibration factor): the avoidable share Perf Sentinel reports includes idle power, and a fix saves only the dynamic drop unless freed capacity is handed back. With package-only RAPL readings (Kepler active power, Alumet's usual attribution, Scaphandre), the share is, by inference, close to the marginal one",
    ("attributed-vs-saved", "fr"): "Modèle illustratif de la puissance d'un serveur, pour une fenêtre dont l'énergie inclut la puissance au repos (cloud SPECpower, Redfish, un facteur de calibration) : la part évitable rapportée par Perf Sentinel inclut la puissance au repos, et un correctif n'économise que la baisse dynamique sauf si la capacité libérée est rendue. Avec une lecture RAPL du seul package (puissance active de Kepler, attribution habituelle d'Alumet, Scaphandre), on en déduit une part proche de la part marginale",
    ("uncertainty-bounds", "en"): "Carbon bounds derived term by term: factors combine inside a term, bounds add between terms",
    ("uncertainty-bounds", "fr"): "Bornes de carbone dérivées terme par terme : les facteurs se combinent dans un terme, les bornes s'additionnent entre les termes",
}


def pic(figure, language):
    file = figure + SUFFIX[language]
    return (f'<picture>\n'
            f'  <source media="(prefers-color-scheme: dark)" srcset="{BASE}/{file}_dark.svg">\n'
            f'  <img alt="{ALT[(figure, language)]}" src="{BASE}/{file}.svg">\n'
            f'</picture>\n')


def insert_before(text, anchor, block):
    assert text.count(anchor) == 1, anchor
    return text.replace(anchor, block + anchor, 1)


# ENERGY: end of "What the numbers are not", before "## Sources".
for lang, rel in (("en", "ENERGY.md"), ("fr", "FR/ENERGY-FR.md")):
    p = DOCS / rel
    s = p.read_text()
    assert "attributed-vs-saved" not in s, f"{rel} already embeds the figure"
    p.write_text(insert_before(s, "\n## Sources\n", "\n" + pic("attributed-vs-saved", lang).rstrip("\n") + "\n"))

# METHODOLOGY: uncertainty-bounds before the "Factors" paragraph of "Carbon bounds",
# attributed-vs-saved at the end of the attributional section.
for lang, rel, factors, nxt in (
    ("en", "METHODOLOGY.md", "**Factors.** ", "## Verifying a disclosure"),
    ("fr", "FR/METHODOLOGY-FR.md", "**Facteurs.** ", "## Vérifier un rapport"),
):
    p = DOCS / rel
    s = p.read_text()
    assert "uncertainty-bounds" not in s and "attributed-vs-saved" not in s, f"{rel} already embeds the figures"
    s = insert_before(s, "\n" + factors, "\n" + pic("uncertainty-bounds", lang))
    s = insert_before(s, "\n" + nxt + "\n", "\n" + pic("attributed-vs-saved", lang))
    p.write_text(s)

# FR docs embedding the two redrawn figures take their French SVGs.
for rel, name in (("FR/design/05-GREENOPS-AND-CARBON-FR.md", "carbon-scoring"),
                  ("FR/INTEGRATION-FR.md", "calibration-workflow")):
    p = DOCS / rel
    s = p.read_text()
    for old in (f"/{name}_dark.svg", f"/{name}.svg"):
        assert s.count(old) == 1, (rel, old)
        s = s.replace(old, old.replace(name, name + "_fr"))
    p.write_text(s)
print("ok")
