"""uncertainty-bounds: bounds derived term by term (ghg_lognormal_bounds_v1)."""
import math

from lib import Fig

SLUG = "uncertainty-bounds"
TITLE = "Carbon bounds, derived term by term"
DESC = ("Inside a term the energy, PUE and intensity factors combine as independent log-normals, "
        "k = exp(sqrt(sum (ln k_i)^2)); the terms of a window (I/O proxy about x/10.5, calibrated proxy, "
        "measured about x/1.9, embodied x/3, transport /40 and x1.475, asymmetric host terms) then add "
        "their low and high bounds side by side, so a window half proxy and half RAPL gets a high bound "
        "of about x6.2.")
W, H = 1040, 600


def combine(*ks):
    return math.exp(math.sqrt(sum(math.log(k) ** 2 for k in ks)))


# uncertainty.rs constants, widest PUE (generic) and intensity (annual table).
K_PUE, K_I = 1.3, 1.5
PROXY = combine(10, K_PUE, K_I)
CAL = combine(2, K_PUE, K_I)
RAPL = combine(1.5, K_PUE, K_I)
SPEC = combine(2, K_PUE, K_I)
HOST_DECL = (combine(2, K_PUE, K_I), combine(1, K_PUE, K_I))
HOST_ALUMET = (combine(1, K_PUE, K_I), combine(2, K_PUE, K_I))
EX_HIGH = 0.5 * PROXY + 0.5 * RAPL
EX_LOW = 1 / (0.5 / PROXY + 0.5 / RAPL)
assert f"{PROXY:.1f}" == "10.5" and f"{RAPL:.1f}" == "1.9" and f"{CAL:.1f}" == "2.3"
assert f"{EX_HIGH:.1f}" == "6.2" and f"{EX_LOW:.1f}" == "3.2"
assert f"{HOST_DECL[0]:.1f}/{HOST_DECL[1]:.1f}" == "2.3/1.6"
assert 0.04 / 0.001 == 40 and abs(0.059 / 0.04 - 1.475) < 1e-12


TITLE_FR = "Bornes de carbone, dérivées terme par terme"
DESC_FR = ("Dans un terme, les facteurs d'énergie, de PUE et d'intensité se combinent comme des lognormales "
           "indépendantes, k = exp(sqrt(somme des (ln k_i)^2)) ; les termes d'une fenêtre (proxy I/O environ "
           "x/10,5, proxy calibré, mesuré environ x/1,9, embarqué x/3, transport /40 et x1,475, termes d'hôte "
           "asymétriques) additionnent ensuite leurs bornes basses et hautes côté par côté, si bien qu'une "
           "fenêtre pour moitié proxy et pour moitié RAPL obtient une borne haute d'environ x6,2.")
# English label -> French label; identifiers and formulas map to themselves.
# Numbers take decimal commas on the way out.
FR = {
    "Rule 1 · inside a term": "Règle 1 · dans un terme",
    "factors multiply as log-normals": "facteurs lognormaux multipliés",
    "One operational group": "Un groupe d'énergie",
    "E × PUE × I": "E × PUE × I",
    "energy": "énergie", "k_E": "k_E",
    "data center overhead": "centre de données", "k_PUE": "k_PUE",
    "grid intensity": "intensité du réseau", "k_I": "k_I",
    "each k reads value ÷ k": "k se lit de valeur ÷ k",
    "to value × k, about 95 %": "à valeur × k, environ 95 %",
    "Combined factor": "Facteur combiné",
    "k = exp(√Σ (ln k_i)²)": "k = exp(√Σ (ln k_i)²)",
    "low and high sides apart": "côtés bas et haut séparés",
    "A group is the spans that share": "Un groupe réunit les spans qui",
    "an energy coefficient, with the": "partagent un coefficient d'énergie,",
    "widest PUE and I seen among them.": "avec les PUE et I les plus larges.",
    "The terms of a window": "Les termes d'une fenêtre",
    "combined factor of each term": "facteur combiné de chaque terme",
    "I/O proxy group": "Groupe du proxy I/O",
    "E ×/÷10, PUE ×/÷1.3, I ×/÷1.5": "E ×/÷10, PUE ×/÷1.3, I ×/÷1.5",
    "Calibrated proxy group": "Groupe du proxy calibré",
    "E ×/÷2, same PUE and I": "E ×/÷2, mêmes PUE et I",
    "Measured groups": "Groupes mesurés",
    "RAPL or Redfish, E ×/÷1.5": "RAPL ou Redfish, E ×/÷1.5",
    f"one per model; SPECpower ×/÷{SPEC:.1f}": f"un par modèle ; SPECpower ×/÷{SPEC:.1f}",
    "Embodied, M": "Embarqué, M",
    "sourced, Boavizta envelope": "sourcé, enveloppe Boavizta",
    "Transport, T": "Transport, T",
    "sourced, 0.001 to 0.059 kWh/GB": "sourcé, de 0.001 à 0.059 kWh/Go",
    "Database and broker hosts": "Hôtes de base et de broker",
    f"declared ceiling ÷{HOST_DECL[0]:.1f} / ×{HOST_DECL[1]:.1f}":
        f"plafond déclaré ÷{HOST_DECL[0]:.1f} / ×{HOST_DECL[1]:.1f}",
    f"Alumet, CPU only ÷{HOST_ALUMET[0]:.1f} / ×{HOST_ALUMET[1]:.1f}":
        f"Alumet, CPU seul ÷{HOST_ALUMET[0]:.1f} / ×{HOST_ALUMET[1]:.1f}",
    f"SPECpower model ×/÷{SPEC:.1f}": f"modèle SPECpower ×/÷{SPEC:.1f}",
    "Rule 2 · between terms": "Règle 2 · entre les termes",
    "bounds add, side by side": "les bornes s'additionnent, côté par côté",
    "low  = Σ low_j": "low  = Σ low_j",
    "high = Σ high_j": "high = Σ high_j",
    "The errors of the terms may all go": "Les erreurs des termes peuvent\ntoutes aller dans le même sens :",
    "the same way: the band never": "la bande ne se resserre jamais",
    "narrows when a term is added.": "quand un terme s'ajoute.",
    "Published bounds": "Bornes publiées",
    "co2.total, co2.avoidable": "co2.total, co2.avoidable",
    "ghg_lognormal_bounds_v1": "ghg_lognormal_bounds_v1",
    "avoidable: operational bounds": "évitable : bornes opérationnelles",
    "× ratio, plus the host shares": "× ratio, plus les parts d'hôte",
    "Example, arithmetic only": "Exemple, simple arithmétique",
    "Operational carbon half I/O proxy,": "Carbone opérationnel pour moitié",
    "half RAPL:": "proxy I/O, pour moitié RAPL :",
    "high = (10.5 + 1.9) / 2 =": "high = (10.5 + 1.9) / 2 =",
    "low =": "low =",
}
FOOT = {
    "en": ["Combined factors with the generic PUE (×/÷1.3) and the annual grid table (×/÷1.5), "
           "the widest. Arithmetic on the factor table, not a published result.",
           "Factors: FACTOR_TABLE in score/uncertainty.rs. The embodied and transport rows are "
           "sourced, every other row is judgement."],
    "fr": ["Facteurs combinés avec le PUE générique (×/÷1,3) et la table annuelle du réseau (×/÷1,5), "
           "les plus larges.",
           "Arithmétique sur la table des facteurs, pas un résultat publié. Facteurs : FACTOR_TABLE "
           "dans score/uncertainty.rs.",
           "Les lignes du terme embarqué et du transport sont sourcées, toutes les autres sont des jugements."],
}


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    zy, zh = 32, 496
    # Zone 1, rule 1.
    f.zone(32, zy, 264, zh, "Rule 1 · inside a term", "factors multiply as log-normals")
    a = f.node(52, 88, 224, [
        ("name", "One operational group"),
        ("big", "E × PUE × I"),
        ("gap", 4),
        ("row", "body", "energy", "monom", "k_E"),
        ("row", "body", "data center overhead", "monom", "k_PUE"),
        ("row", "body", "grid intensity", "monom", "k_I"),
        ("body", "each k reads value ÷ k"),
        ("body", "to value × k, about 95 %"),
    ])
    b = f.node(52, a[1] + a[3] + 32, 224, [
        ("name", "Combined factor"),
        ("value", "k = exp(√Σ (ln k_i)²)"),
        ("body", "low and high sides apart"),
    ])
    f.wire([(164, a[1] + a[3]), (164, b[1])])
    ny = b[1] + b[3] + 28
    for i, s in enumerate(("A group is the spans that share",
                           "an energy coefficient, with the",
                           "widest PUE and I seen among them.")):
        f.text(52, ny + 16 * i, s, "note", layer="nodes")

    # Zone 2, the terms.
    f.zone(336, zy, 336, zh, "The terms of a window", "combined factor of each term")
    terms = [
        ("focal", "I/O proxy group", f"×/÷{PROXY:.1f}", ["E ×/÷10, PUE ×/÷1.3, I ×/÷1.5"]),
        ("step", "Calibrated proxy group", f"×/÷{CAL:.1f}", ["E ×/÷2, same PUE and I"]),
        ("step", "Measured groups", f"×/÷{RAPL:.1f}", ["RAPL or Redfish, E ×/÷1.5",
                                                       f"one per model; SPECpower ×/÷{SPEC:.1f}"]),
        ("step", "Embodied, M", "×/÷3", ["sourced, Boavizta envelope"]),
        ("step", "Transport, T", "÷40 / ×1.475", ["sourced, 0.001 to 0.059 kWh/GB"]),
        ("step", "Database and broker hosts", None, [
            f"declared ceiling ÷{HOST_DECL[0]:.1f} / ×{HOST_DECL[1]:.1f}",
            f"Alumet, CPU only ÷{HOST_ALUMET[0]:.1f} / ×{HOST_ALUMET[1]:.1f}",
            f"SPECpower model ×/÷{SPEC:.1f}"]),
    ]
    y = 88
    boxes = []
    for kind, name, value, subs in terms:
        head = ("row", "name", name, "value", value) if value else ("name", name)
        lines = [head] + [("body", s) for s in subs]
        box = f.node(356, y, 296, lines, kind=kind)
        boxes.append(box)
        y += box[3] + 8
    # The dominant term: its value in the accent.
    f.layers["nodes"] = [
        t.replace(f'fill="{f.c("ink")}"', f'fill="{f.c("accent")}"') if f"{f.t(f'×/÷{PROXY:.1f}')}</text>" in t else t
        for t in f.layers["nodes"]
    ]
    top3, bot3 = boxes[0][1], boxes[2][1] + boxes[2][3]
    top6, bot6 = boxes[0][1], boxes[5][1] + boxes[5][3]
    # Brackets: rule 1 on the operational groups, rule 2 on every term.
    f.raw(f'<path d="M354,{top3} H346 V{bot3} H354" fill="none" stroke="{f.c("conn")}" stroke-width="1.2"/>', "nodes")
    f.raw(f'<path d="M654,{top6} H662 V{bot6} H654" fill="none" stroke="{f.c("conn")}" stroke-width="1.2"/>', "nodes")
    mid3 = (top3 + bot3) / 2
    bmid = b[1] + b[3] / 2
    f.wire([(276, bmid), (312, bmid), (312, mid3), (344, mid3)])

    # Zone 3, rule 2.
    f.zone(704, zy, 304, zh, "Rule 2 · between terms", "bounds add, side by side")
    d = f.node(724, 88, 264, [
        ("value", "low  = Σ low_j"),
        ("value", "high = Σ high_j"),
        ("gap", 6),
        ("body", "The errors of the terms may all go"),
        ("body", "the same way: the band never"),
        ("body", "narrows when a term is added."),
    ])
    mid6 = (top6 + bot6) / 2
    dmid = d[1] + d[3] / 2
    f.wire([(662, mid6), (684, mid6), (684, dmid), (724, dmid)])
    o = f.node(724, d[1] + d[3] + 32, 264, [
        ("name", "Published bounds"),
        ("mono", "co2.total, co2.avoidable"),
        ("monom", "ghg_lognormal_bounds_v1"),
        ("body", "avoidable: operational bounds"),
        ("body", "× ratio, plus the host shares"),
    ])
    f.wire([(856, d[1] + d[3]), (856, o[1])])
    e = f.node(724, o[1] + o[3] + 24, 264, [
        ("tag", "Example, arithmetic only"),
        ("bodyink", "Operational carbon half I/O proxy,"),
        ("bodyink", "half RAPL:"),
        ("row", "mono", "high = (10.5 + 1.9) / 2 =", "value", f"×{EX_HIGH:.1f}"),
        ("row", "mono", "low =", "value", f"÷{EX_LOW:.1f}"),
    ], kind="soft")
    f.layers["nodes"] = [
        t.replace(f'fill="{f.c("ink")}"', f'fill="{f.c("accent")}"') if f"{f.t(f'×{EX_HIGH:.1f}')}</text>" in t else t
        for t in f.layers["nodes"]
    ]

    # Source lines, three in French where the sentences run longer.
    sy = zy + zh + 28
    for i, s in enumerate(FOOT[lang]):
        f.text(32, sy + 16 * i, s, "body", layer="top", translated=True)
    return f.svg(W, H, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
