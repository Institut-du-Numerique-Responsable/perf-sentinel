"""uncertainty-bounds: bounds derived term by term (ghg_lognormal_bounds_v3)."""
import math

from lib import Fig

SLUG = "uncertainty-bounds"
TITLE = "Carbon bounds, derived term by term"
DESC = ("Inside a term the energy, PUE and intensity factors combine as independent log-normals, their "
        "logarithms adding in quadrature, k = exp(sqrt(sum (ln k_i)^2)); the terms of a window (I/O proxy about "
        "x/10.5, calibrated proxy, RAPL about /1.9 and x3.8 since its high side covers the wall energy the counters "
        "miss, Redfish about x/1.9, embodied x/3 declared and about x/36 by default, transport /40 and x1.475, asymmetric host terms) then add their "
        "low and high bounds side by side, so a window half proxy and half RAPL gets a high bound of about x7.2.")
W = 1040

# Code constants the figure draws, checked against the Rust sources by build.py.
K_E_IO_PROXY, K_E_IO_PROXY_CALIBRATED, K_E_REDFISH_BMC = 10.0, 2.0, 1.5
K_E_RAPL = (1.5, 3.5)  # (low, high)
K_E_CLOUD_SPECPOWER, K_PUE_GENERIC, K_I_ANNUAL_TABLE = 2.0, 1.3, 1.5
K_EMBODIED, K_EMBODIED_DEFAULT_RATE = 3.0, 30.0
HOST_MEASURED, HOST_DECLARED = K_E_RAPL, (2.0, 1.0)  # (low, high)
NET_DEFAULT, NET_LOW, NET_HIGH = 4e-11, 1e-12, 5.9e-11  # kWh per byte
RUST_INPUTS = {
    "crates/sentinel-core/src/score/uncertainty.rs": {
        "K_E_IO_PROXY": K_E_IO_PROXY, "K_E_IO_PROXY_CALIBRATED": K_E_IO_PROXY_CALIBRATED,
        "K_E_RAPL.low": K_E_RAPL[0], "K_E_RAPL.high": K_E_RAPL[1],
        "K_E_REDFISH_BMC": K_E_REDFISH_BMC, "K_E_CLOUD_SPECPOWER": K_E_CLOUD_SPECPOWER,
        "K_PUE_GENERIC": K_PUE_GENERIC, "K_I_ANNUAL_TABLE": K_I_ANNUAL_TABLE, "K_EMBODIED": K_EMBODIED,
        "K_EMBODIED_DEFAULT_RATE": K_EMBODIED_DEFAULT_RATE,
        "HOST_MEASURED.low": HOST_MEASURED[0], "HOST_MEASURED.high": HOST_MEASURED[1],
        "HOST_DECLARED.low": HOST_DECLARED[0], "HOST_DECLARED.high": HOST_DECLARED[1],
    },
    "crates/sentinel-core/src/score/carbon.rs": {
        "DEFAULT_NETWORK_ENERGY_PER_BYTE_KWH": NET_DEFAULT,
        "NETWORK_ENERGY_PER_BYTE_KWH_LOW": NET_LOW, "NETWORK_ENERGY_PER_BYTE_KWH_HIGH": NET_HIGH,
    },
}


def combine(*ks):
    return math.exp(math.sqrt(sum(math.log(k) ** 2 for k in ks)))


def g(v):
    return f"{v:g}"


def gf(v):
    """g() with the French decimal comma, for lines that skip translation."""
    return g(v).replace(".", ",")


# Widest PUE (generic) and intensity (annual table).
PROXY = combine(K_E_IO_PROXY, K_PUE_GENERIC, K_I_ANNUAL_TABLE)
CAL = combine(K_E_IO_PROXY_CALIBRATED, K_PUE_GENERIC, K_I_ANNUAL_TABLE)
RAPL = tuple(combine(k, K_PUE_GENERIC, K_I_ANNUAL_TABLE) for k in K_E_RAPL)
BMC = combine(K_E_REDFISH_BMC, K_PUE_GENERIC, K_I_ANNUAL_TABLE)
SPEC = combine(K_E_CLOUD_SPECPOWER, K_PUE_GENERIC, K_I_ANNUAL_TABLE)
HOST_DECL = tuple(combine(k, K_PUE_GENERIC, K_I_ANNUAL_TABLE) for k in HOST_DECLARED)
HOST_ALUMET = tuple(combine(k, K_PUE_GENERIC, K_I_ANNUAL_TABLE) for k in HOST_MEASURED)
EX_HIGH = 0.5 * PROXY + 0.5 * RAPL[1]
EX_LOW = 1 / (0.5 / PROXY + 0.5 / RAPL[0])
T_LOW, T_HIGH = NET_DEFAULT / NET_LOW, NET_HIGH / NET_DEFAULT
GB = 1e9
assert f"{PROXY:.1f}" == "10.5" and f"{RAPL[0]:.1f}/{RAPL[1]:.1f}" == "1.9/3.8" and f"{CAL:.1f}" == "2.3"
assert f"{BMC:.1f}" == "1.9" and HOST_ALUMET == RAPL
assert f"{EX_HIGH:.1f}" == "7.2" and f"{EX_LOW:.1f}" == "3.2"
assert f"{HOST_DECL[0]:.1f}/{HOST_DECL[1]:.1f}" == "2.3/1.6"
assert (g(T_LOW), g(T_HIGH)) == ("40", "1.475")

L_PROXY_SUB = f"E ×/÷{g(K_E_IO_PROXY)}, PUE ×/÷{g(K_PUE_GENERIC)}, I ×/÷{g(K_I_ANNUAL_TABLE)}"
L_CAL_SUB = f"E ×/÷{g(K_E_IO_PROXY_CALIBRATED)}, same PUE and I"
L_RAPL = f"RAPL ÷{RAPL[0]:.1f} / ×{RAPL[1]:.1f}, E ÷{g(K_E_RAPL[0])} / ×{g(K_E_RAPL[1])}"
L_RAPL_WHY = f"×{g(K_E_RAPL[1])} adds the wall energy RAPL misses"
L_BMC_SPEC = f"Redfish ×/÷{BMC:.1f}, SPECpower ×/÷{SPEC:.1f}"
EMB_DEFAULT = combine(K_EMBODIED, K_EMBODIED_DEFAULT_RATE)
L_EMB_DECL = f"declared value ×/÷{g(K_EMBODIED)}"
L_EMB_DEF = f"default ×/÷{EMB_DEFAULT:.1f}, rate ×/÷{g(K_EMBODIED_DEFAULT_RATE)}"
L_TRANS = f"÷{g(T_LOW)} / ×{g(T_HIGH)}"
L_TRANS_SUB = f"sourced, {g(NET_LOW * GB)} to {g(NET_HIGH * GB)} kWh/GB"
L_DECL = f"declared ceiling ÷{HOST_DECL[0]:.1f} / ×{HOST_DECL[1]:.1f}"
L_ALUMET = f"Alumet, as RAPL ÷{HOST_ALUMET[0]:.1f} / ×{HOST_ALUMET[1]:.1f}"
L_MODEL = f"SPECpower model ×/÷{SPEC:.1f}"

TITLE_FR = "Bornes de carbone, dérivées terme par terme"
DESC_FR = ("Dans un terme, les facteurs d'énergie, de PUE et d'intensité se combinent comme des lognormales "
           "indépendantes, leurs logarithmes s'ajoutant en quadrature, k = exp(sqrt(somme des (ln k_i)^2)) ; les "
           "termes d'une fenêtre (proxy I/O environ x/10,5, proxy calibré, RAPL environ /1,9 et x3,8 car son côté "
           "haut couvre l'énergie à la prise que les compteurs ne voient pas, Redfish environ x/1,9, embarqué x/3 "
           "si déclaré et environ x/36 par défaut, transport /40 et x1,475, termes d'hôte asymétriques) additionnent ensuite leurs bornes basses entre "
           "elles et leurs bornes hautes entre elles, si bien qu'une fenêtre pour moitié proxy et pour moitié RAPL "
           "obtient une borne haute d'environ x7,2.")
# English label -> French label; formulas map to themselves, `code` spans are
# never translated. Numbers take decimal commas on the way out.
FR = {
    "Rule 1 · inside a term": "Règle 1 · dans un terme",
    "logarithms add in quadrature": "logarithmes combinés en quadrature",
    "One operational group": "Un groupe du terme\nopérationnel",
    "E × PUE × I": "E × PUE × I",
    "energy": "énergie", "k_E": "k_E",
    "data center overhead": "surcoût du centre\nde données", "k_PUE": "k_PUE",
    "grid intensity": "intensité du réseau", "k_I": "k_I",
    "each k reads value ÷ k": "k définit l'intervalle de\nvaleur ÷ k à valeur × k,",
    "to value × k, about 95 %": "à 95 % environ",
    "Combined factor": "Facteur combiné",
    "k = exp(√Σ (ln k_i)²)": "k = exp(√Σ (ln k_i)²)",
    "low and high sides apart": "chaque côté calculé à part",
    "The terms of a window": "Les termes d'une fenêtre",
    "combined factor of each term": "facteur combiné de chaque terme",
    "I/O proxy group": "Groupe du proxy I/O",
    L_PROXY_SUB: L_PROXY_SUB,
    "Calibrated proxy group": "Groupe du proxy calibré",
    L_CAL_SUB: f"E ×/÷{g(K_E_IO_PROXY_CALIBRATED)}, mêmes PUE et I",
    "Measured groups": "Groupes mesurés",
    L_RAPL: L_RAPL,
    L_RAPL_WHY: f"×{gf(K_E_RAPL[1])} ajoute l'énergie à la prise\nque RAPL ne voit pas",
    L_BMC_SPEC: L_BMC_SPEC,
    "Embodied, M": "Embarqué, M",
    L_EMB_DECL: f"valeur déclarée ×/÷{g(K_EMBODIED)}",
    L_EMB_DEF: f"défaut ×/÷{EMB_DEFAULT:.1f}, débit ×/÷{g(K_EMBODIED_DEFAULT_RATE)}",
    "Transport, T": "Transport, T",
    L_TRANS_SUB: f"sourcé, de {g(NET_LOW * GB)} à {g(NET_HIGH * GB)} kWh/Go",
    "Database and broker hosts": "Hôtes de base de données\net de broker",
    L_DECL: f"plafond déclaré ÷{HOST_DECL[0]:.1f} / ×{HOST_DECL[1]:.1f}",
    L_ALUMET: f"Alumet, comme RAPL ÷{HOST_ALUMET[0]:.1f} / ×{HOST_ALUMET[1]:.1f}",
    L_MODEL: f"modèle SPECpower ×/÷{SPEC:.1f}",
    "Rule 2 · between terms": "Règle 2 · entre les termes",
    "bounds add, side by side": "chaque côté s'additionne à part",
    "low  = Σ low_j": "low  = Σ low_j",
    "high = Σ high_j": "high = Σ high_j",
    "The errors of the terms may all go": "Les erreurs des termes peuvent\ntoutes aller dans le même sens :",
    "the same way: the band never": "la bande ne se resserre jamais",
    "narrows when a term is added.": "quand on ajoute un terme.",
    "Published bounds": "Bornes publiées",
    "avoidable: operational bounds": "évitable : bornes opérationnelles",
    "× ratio, plus the host shares": "× ratio, + parts d'hôte",
    "Example, arithmetic only": "Exemple, calcul seul",
    "Operational carbon half I/O proxy,": "Carbone opérationnel pour moitié",
    "half RAPL:": "proxy I/O, pour moitié RAPL :",
    "low =": "low =",
    f"high = ({PROXY:.1f} + {RAPL[1]:.1f}) / 2 =": f"high = ({PROXY:.1f} + {RAPL[1]:.1f}) / 2 =",
}
NOTE = {
    "en": ("A group is the spans that share",
           "an energy coefficient, with the",
           "widest PUE and I seen among them."),
    "fr": ("Un groupe réunit les spans qui",
           "partagent un coefficient d'énergie,",
           "avec les facteurs de PUE et",
           "d'intensité les plus larges."),
}
FOOT = {
    "en": (f"Combined factors with the generic PUE (×/÷{g(K_PUE_GENERIC)}) and the annual grid table (×/÷{g(K_I_ANNUAL_TABLE)}), "
           "the widest. Arithmetic on the factor table, not a published result.",
           "Factors: `FACTOR_TABLE` in `score/uncertainty.rs`. The transport row is "
           "sourced, every other row is judgement."),
    "fr": (f"Facteurs combinés avec le PUE générique (×/÷{gf(K_PUE_GENERIC)}) et la table annuelle du réseau (×/÷{gf(K_I_ANNUAL_TABLE)}), "
           "les plus larges.",
           "Simple calcul sur la table des facteurs, pas un résultat publié. Facteurs : `FACTOR_TABLE` "
           "dans `score/uncertainty.rs`.",
           "La ligne du transport est sourcée, toutes les autres relèvent du jugement."),
}


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    zy = 32
    # Zone 1, rule 1.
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
    f.text_lines(52, ny, NOTE[lang], "note", layer="nodes")

    # Zone 2, the terms.
    terms = [
        ("focal", "I/O proxy group", f"×/÷{PROXY:.1f}", [L_PROXY_SUB]),
        ("step", "Calibrated proxy group", f"×/÷{CAL:.1f}", [L_CAL_SUB]),
        ("step", "Measured groups", None, [L_RAPL, L_RAPL_WHY, L_BMC_SPEC]),
        ("step", "Embodied, M", None, [L_EMB_DECL, L_EMB_DEF]),
        ("step", "Transport, T", L_TRANS, [L_TRANS_SUB]),
        ("step", "Database and broker hosts", None, [L_DECL, L_ALUMET, L_MODEL]),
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
        ("mono", "`co2.total`, `co2.avoidable`"),
        ("mono", "`ghg_lognormal_bounds_v3`"),
        ("body", "avoidable: operational bounds"),
        ("body", "× ratio, plus the host shares"),
    ])
    f.wire([(856, d[1] + d[3]), (856, o[1])])
    f.node(724, o[1] + o[3] + 24, 264, [
        ("tag", "Example, arithmetic only"),
        ("bodyink", "Operational carbon half I/O proxy,"),
        ("bodyink", "half RAPL:"),
        ("row", "mono", f"high = ({PROXY:.1f} + {RAPL[1]:.1f}) / 2 =", "value", f"×{EX_HIGH:.1f}"),
        ("row", "mono", "low =", "value", f"÷{EX_LOW:.1f}"),
    ], kind="soft")
    f.layers["nodes"] = [
        t.replace(f'fill="{f.c("ink")}"', f'fill="{f.c("accent")}"') if f"{f.t(f'×{EX_HIGH:.1f}')}</text>" in t else t
        for t in f.layers["nodes"]
    ]

    # The zones fit the tallest column (the French terms run longer).
    zh = max(496, bot6 + 24 - zy)
    f.zone(32, zy, 264, zh, "Rule 1 · inside a term", "logarithms add in quadrature")
    f.zone(336, zy, 336, zh, "The terms of a window", "combined factor of each term")
    f.zone(704, zy, 304, zh, "Rule 2 · between terms", "bounds add, side by side")

    # Source lines, three in French where the sentences run longer.
    sy = zy + zh + 28
    f.text_lines(32, sy, FOOT[lang], "body", layer="top")
    fig_h = sy + 16 * (len(FOOT[lang]) - 1) + 28
    return f.svg(W, fig_h, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
