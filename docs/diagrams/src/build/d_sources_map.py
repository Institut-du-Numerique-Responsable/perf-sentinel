"""sources-map: the registry domain behind each stage of the chain.

Follows docs/SOURCES.md: one `##` section per domain, one `- **Status:**` line
per entry. The status drawn for a domain is the one most of its entries carry,
and the build checks it against the registry, so a new entry that shifts the
majority fails the build until the figure follows. Judgement factors are the
judgement rows of the registry's `## Figures` table, the only node in the accent.
"""
import collections
import pathlib
import re

from lib import Fig, fmt

SLUG = "sources-map"
TITLE = "Sources behind each stage of the chain"
DESC = ("Six stages, from ingestion to the statistics of the correlator and the Hub, each tied to the domain of docs/SOURCES.md that "
        "backs it and to the status most of that domain's entries carry. Ingestion and normalization have no "
        "domain. Energy E rests on peer-reviewed work on energy measurement, power models and database energy. "
        "Intensity I and PUE rest on datasets, the PUE values on provider and Uptime Institute reports. "
        "Embodied M rests on standards and guidance, the Boavizta envelope on tool documentation. The "
        "statistics rest on peer-reviewed work, detection quality on peer-reviewed reports of developer "
        "triage and static-analysis use. Judgement factors, Perf Sentinel's own choices, feed detection, E, "
        "I and PUE, M and the Hub incident rules.")
W = 960

TITLE_FR = "Les sources de chaque étape de la chaîne"
DESC_FR = ("Six étapes, de l'ingestion aux statistiques du corrélateur et du Hub, chacune reliée au domaine de docs/SOURCES.md qui "
           "la soutient et au statut que portent la plupart de ses entrées. L'ingestion et la normalisation "
           "n'ont pas de domaine. L'énergie E s'appuie sur des travaux évalués par les pairs : mesure de l'énergie, "
           "modèles de puissance, énergie des bases de données. L'intensité I et le PUE s'appuient sur des jeux "
           "de données, les valeurs de PUE sur des rapports des fournisseurs et de l'Uptime Institute. Le carbone "
           "embarqué M s'appuie sur des normes et des guides, l'enveloppe Boavizta sur une documentation d'outil. "
           "Les statistiques s'appuient sur des travaux évalués par les pairs, la qualité de la détection sur des "
           "travaux évalués par les pairs consacrés au tri des alertes par les développeurs et à l'usage de "
           "l'analyse statique. Les facteurs de jugement, choix propres à Perf Sentinel, alimentent la "
           "détection, E, I et le PUE, M et les règles d'incident du Hub.")

REGISTRY = pathlib.Path(__file__).resolve().parents[3] / "SOURCES.md"
# Status label of the registry -> drawn class. Other labels (preprint, thesis,
# industry report, tool documentation) count toward no drawn class.
CLASS = {
    "peer-reviewed journal": "peer", "peer-reviewed conference": "peer", "peer-reviewed workshop": "peer",
    "standard or specification": "guide", "institutional guidance": "guide", "dataset": "data",
}
ENERGY = "Energy measurement and power models"
DATABASE = "Database and software energy"
GRID = "Grid carbon intensity, PUE and grid data"
LIFE = "Life cycle, embodied carbon and accounting frameworks"
DETECT_Q = "Detection quality and developer feedback"
STATS = "Statistics: correlation, rates and proportions"
# Domain -> drawn class, "none" for a domain with no entry yet. The drawing
# takes its marks and status labels from here, check_registry() holds it to
# the registry.
DRAWN = {ENERGY: "peer", DATABASE: "peer", GRID: "data", LIFE: "guide", DETECT_Q: "peer", STATS: "peer"}
LABEL = {"peer": "Peer-reviewed", "guide": "Standard or guidance", "data": "Dataset", "none": "No entry yet"}
# English domain names too long for one line of the annotation column.
EN_BREAK = {LIFE: "Life cycle, embodied carbon\nand accounting frameworks"}


def registry_statuses() -> dict[str, list[str]]:
    out, domain = {}, None
    for line in REGISTRY.read_text().splitlines():
        if line.startswith("## "):
            domain = line[3:].strip()
            out[domain] = []
        elif domain and (m := re.match(r"- \*\*Status:\*\* (.+)$", line)):
            out[domain].append(m.group(1).strip())
    return out


def check_registry():
    """The drawn class of each domain is the most common status of its entries,
    and no other status ties with it."""
    found = registry_statuses()
    for domain, drawn in DRAWN.items():
        assert domain in found, f"{SLUG}: no `## {domain}` in docs/SOURCES.md"
        counts = collections.Counter(CLASS.get(s, s) for s in found[domain])
        ranked = counts.most_common(2)
        assert len(ranked) < 2 or ranked[0][1] > ranked[1][1], \
            f"{SLUG}: {domain} has no single dominant status ({dict(counts)})"
        top = ranked[0][0] if ranked else "none"
        assert top == drawn, f"{SLUG}: {domain} is drawn {drawn}, its entries are mostly {top} ({dict(counts)})"


check_registry()

FR = {
    "Ingestion and normalization": "Ingestion et normalisation",
    "Detection": "Détection",
    "Energy E": "Énergie E",
    "Intensity I and PUE": "Intensité I et PUE",
    "Embodied M": "Carbone embarqué M",
    "Statistics": "Statistiques",
    "Judgement factors": "Facteurs de jugement",
    "Perf Sentinel's own choices,": "Choix propres à Perf Sentinel,",
    "no source sets their value": "aucune source n'en fixe la valeur",
    "detection thresholds": "seuils de détection",
    "E factors and operation weights": "facteurs et poids de E",
    "I and PUE factors": "facteurs de I et du PUE",
    "M factor and allocation": "facteur et allocation de M",
    "incident link rules\n(heuristics)": "règles de liaison d'incidents\n(heuristiques)",
    "No registry domain": "Aucun domaine au registre",
    "formats parsed, nothing estimated": "des formats lus, aucune estimation",
    "No entry yet": "Pas encore d'entrée",
    "Peer-reviewed": "Évalué par les pairs",
    "Dataset": "Jeu de données",
    "Standard or guidance": "Norme ou guide",
    "Judgement": "Jugement",
    ENERGY: "Mesure de l'énergie et modèles de puissance",
    DATABASE: "Énergie des bases de données et du logiciel",
    GRID: "Intensité carbone du réseau, PUE\net données du réseau électrique",
    LIFE: "Cycle de vie, carbone embarqué\net cadres comptables",
    DETECT_Q: "Qualité de la détection\net retours des développeurs",
    STATS: "Statistiques : corrélation,\ntaux et proportions",
    "PUE values: provider and Uptime reports": "PUE : rapports des fournisseurs et d'Uptime",
    "Boavizta envelope: tool documentation": "Enveloppe Boavizta : documentation d'outil",
    "Dominant status of the domain": "Statut dominant du domaine",
    "chain": "chaîne",
    "feeds": "alimente",
}
HEAD = {
    "en": ("Each stage, the domain of the sources registry behind it, and the status most of that domain's "
           "entries carry.",),
    "fr": ("Chaque étape, le domaine du registre des sources qui la soutient, et le statut que portent la "
           "plupart des entrées de ce domaine.",),
}
FOOT = {
    "en": ("A status gives the standing of a domain's sources, not proof of the figures Perf Sentinel draws "
           "from them.",
           "The domains also hold preprints, theses, industry reports and tool documentation.",
           "Reference frameworks (RGESN crosswalk, share-card equivalences) sit outside this chain.",
           "Every entry and every judgement factor is listed below."),
    "fr": ("Un statut dit le niveau de relecture des sources d'un domaine, il ne prouve pas les chiffres que "
           "Perf Sentinel en tire.",
           "Les domaines comptent aussi des prépublications, des thèses, des rapports d'industrie et des "
           "documentations d'outil.",
           "Les référentiels (correspondance RGESN, équivalences des cartes à partager) restent hors de cette "
           "chaîne.",
           "Chaque entrée et chaque facteur de jugement sont détaillés plus bas."),
}

# Stage, its registry domains, a note under them, and the judgement values it
# holds (None when the judgement table has none for it).
STAGES = [
    ("Ingestion and normalization", [], "formats parsed, nothing estimated", None),
    ("Detection", [DETECT_Q], None, "detection thresholds"),
    ("Energy E", [ENERGY, DATABASE], None, "E factors and operation weights"),
    ("Intensity I and PUE", [GRID], "PUE values: provider and Uptime reports", "I and PUE factors"),
    ("Embodied M", [LIFE], "Boavizta envelope: tool documentation", "M factor and allocation"),
    ("Statistics", [STATS], None, "incident link rules\n(heuristics)"),
]


def stage_kind(domains):
    """The drawn class of a stage, from its domains, which must agree; None
    for a stage with no registry domain."""
    kinds = {DRAWN[d] for d in domains}
    assert len(kinds) <= 1, f"{SLUG}: the domains {domains} of one stage disagree on their status ({kinds})"
    return kinds.pop() if kinds else None


def glyph(f, kind, x, y):
    """A status mark centred on (x, y)."""
    ink, acc, mut = f.c("ink"), f.c("accent"), f.c("muted")
    if kind == "peer":
        return f'<circle cx="{fmt(x)}" cy="{fmt(y)}" r="5" fill="{ink}"/>'
    if kind == "guide":
        return f'<rect x="{fmt(x - 4.5)}" y="{fmt(y - 4.5)}" width="9" height="9" fill="{ink}"/>'
    if kind == "data":
        return f'<polygon points="{fmt(x)},{fmt(y - 5.5)} {fmt(x + 5.5)},{fmt(y + 4.5)} {fmt(x - 5.5)},{fmt(y + 4.5)}" fill="{ink}"/>'
    if kind == "judgement":
        return f'<polygon points="{fmt(x)},{fmt(y - 6)} {fmt(x + 6)},{fmt(y)} {fmt(x)},{fmt(y + 6)} {fmt(x - 6)},{fmt(y)}" fill="{acc}"/>'
    # none: a domain with no entry yet.
    return (f'<circle cx="{fmt(x)}" cy="{fmt(y)}" r="4.5" fill="{f.c("paper")}" stroke="{mut}" '
            f'stroke-width="1.2" stroke-dasharray="2,2"/>')


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    f.text_lines(40, 40, HEAD[lang], "body", layer="top")

    sx, sw, sh, pitch, top = 328, 224, 44, 88, 84
    gx, tx = 600, 614
    centres = []
    for i, (name, domains, note, _) in enumerate(STAGES):
        kind = stage_kind(domains)
        status = LABEL[kind] if kind else "No registry domain"
        lines = [EN_BREAK.get(d, d) if lang == "en" else f.t(d) for d in domains]
        y = top + i * pitch
        cy = y + sh / 2
        centres.append(cy)
        f.node(sx, y, sw, [("name", name)], h=sh, align="middle")
        if i:
            f.wire([(sx + sw / 2, y - pitch + sh), (sx + sw / 2, y)])
        # Domain annotation: status mark on the wire, status, domain, note.
        # Nothing backs ingestion: no wire, no mark.
        if kind:
            f.wire([(gx - 10, cy), (sx + sw, cy)], dashed=True)
            f.raw(glyph(f, kind, gx, cy), "nodes")
        f.text(tx, cy + 3.5, status, "tag", fill="ink")
        body = [part for s in lines for part in s.split("\n")]
        yb = f.text_lines(tx, cy + 21, body, "bodyink")
        if note:
            f.text(tx, yb + 16 if body else yb, note, "body")

    # Judgement factors: the accent node, one line per stage that holds a value
    # of the registry's judgement table, level with its wire.
    jx, jw = 40, 248
    # The last item takes two lines: the node runs 16 px past the chain for it.
    jy, jh = top, centres[-1] + sh / 2 + 16 - top
    # Accent border on the node fill: a tinted slab this tall outweighs the chain.
    f.raw(f'<rect x="{jx}" y="{jy}" width="{jw}" height="{fmt(jh)}" rx="6" fill="{f.c("node")}" '
          f'stroke="{f.c("accent")}" stroke-width="1.4"/>', "nodes")
    f.text(jx + 16, jy + 28, "Judgement factors", "name")
    f.raw(glyph(f, "judgement", jx + jw - 22, jy + 23), "nodes")
    f.text_lines(jx + 16, jy + 48, [f.t("Perf Sentinel's own choices,"), f.t("no source sets their value")], "body")
    for (*_, judged), cy in zip(STAGES, centres):
        if judged:
            f.text_lines(jx + 16, cy + 4, f.t(judged).split("\n"), "bodyink")
            f.wire([(jx + jw, cy), (sx, cy)], dashed=True)

    # Legend.
    ly = centres[-1] + 88
    f.raw(f'<line x1="40" y1="{ly - 24}" x2="920" y2="{ly - 24}" stroke="{f.c("grid")}" stroke-width="1"/>', "top")
    f.text(40, ly, "Dominant status of the domain", "eyebrow", layer="top")
    lx = 40
    row = ly + 24
    # The empty-domain mark appears only while some domain has no entry.
    empty = [("none", LABEL["none"])] if "none" in DRAWN.values() else []
    for kind, label in [(k, LABEL[k]) for k in ("peer", "guide", "data")] + [("judgement", "Judgement")] + empty:
        f.raw(glyph(f, kind, lx + 6, row - 4), "top")
        f.text(lx + 18, row, label, "tag", fill="ink", layer="top")
        lx += 18 + len(f.t(label)) * 10 * 0.70 + 28
    lx = 40
    row += 24
    for dashed, label in ((False, "chain"), (True, "feeds")):
        f.wire([(lx, row - 4), (lx + 32, row - 4)], dashed=dashed, layer="top")
        f.text(lx + 42, row, label, "tag", fill="ink", layer="top")
        lx += 42 + len(f.t(label)) * 10 * 0.70 + 32
    fy = f.text_lines(40, row + 32, FOOT[lang], "body", layer="top")
    return f.svg(W, int(fy + 24), *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
