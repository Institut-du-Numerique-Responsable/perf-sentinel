"""carbon-scoring: energy and intensity resolution, then the carbon report.

Redraw of the former docs/diagrams/mmd/carbon-scoring.mmd with three changes (GENERIC_PUE
1.5, calibration priced at measured x w / mean_weight, an uncertainty bounds
step feeding total and avoidable) and the code's current wording elsewhere.
"""
from lib import Fig, width

SLUG = "carbon-scoring"
TITLE = "Carbon scoring: energy and intensity resolution"
DESC = ("Each span takes the first available energy per operation (a measured backend reading, a calibrated "
        "proxy priced at measured times w over mean_weight, or the I/O proxy) and the first available grid "
        "intensity (live feed, hourly profile, annual table); energy times intensity times PUE gives the "
        "per-op carbon, summed with embodied and transport into the total and scaled by the avoidable ratio, "
        "and the ghg_lognormal_bounds_v1 step bounds both.")
W = 1040

TITLE_FR = "Calcul du carbone : résolution de l'énergie et de l'intensité"
DESC_FR = ("Chaque span prend la première énergie par opération disponible (une lecture de backend mesuré, un proxy "
           "calibré chiffré à mesuré fois w sur mean_weight, ou le proxy I/O) et la première intensité du réseau "
           "disponible (flux en direct, profil horaire, table annuelle) ; énergie fois intensité fois PUE donne le "
           "carbone par opération, additionné avec l'embarqué et le transport dans le total et multiplié par le "
           "ratio évitable, et l'étape ghg_lognormal_bounds_v1 borne les deux.")
# English label -> French label; identifiers and formulas map to themselves.
# Numbers take decimal commas on the way out.
FR = {
    "SpanEvent": "SpanEvent",
    "service · region · operation": "service · région · opération",
    "If the energy snapshot has the service": "Si l'instantané d'énergie a le service",
    "Measured energy per op": "Énergie mesurée par opération",
    "Alumet, RAPL per cgroup": "Alumet, RAPL par cgroup", "alumet_rapl": "alumet_rapl",
    "Scaphandre, RAPL per process": "Scaphandre, RAPL par processus", "scaphandre_rapl": "scaphandre_rapl",
    "Kepler, RAPL, active power only": "Kepler, RAPL, puissance active", "kepler_ebpf": "kepler_ebpf",
    "Redfish, BMC chassis power": "Redfish, châssis lu par le BMC", "redfish_bmc": "redfish_bmc",
    "Cloud SPECpower table": "Table cloud SPECpower", "cloud_specpower": "cloud_specpower",
    "RAPL readers: x86 · Redfish: physical servers": "RAPL : x86 · Redfish : serveurs physiques",
    "If the service is calibrated": "Si le service est calibré",
    "Calibrated proxy": "Proxy calibré",
    "measured × w / mean_weight": "mesuré × w / mean_weight",
    "weights off: measured per op": "sans poids : mesure par opération",
    "file without mean_weight: 1e-7 kWh × factor": "fichier sans mean_weight : 1e-7 kWh × factor",
    "model tag suffix +cal": "suffixe +cal sur le modèle",
    "Otherwise": "Sinon",
    "I/O proxy": "Proxy I/O",
    "1e-7 kWh × w": "1e-7 kWh × w",
    "ENERGY_PER_IO_OP_KWH": "ENERGY_PER_IO_OP_KWH",
    "If a live feed covers the region": "Si un flux en direct couvre la région",
    "Real-time intensity": "Intensité en temps réel",
    "Electricity Maps or a grid operator feed": "Electricity Maps ou un gestionnaire de réseau",
    "source: real_time": "source : real_time",
    "If an hourly profile and a UTC hour": "Si un profil horaire et une heure UTC",
    "Hourly profile": "Profil horaire",
    "custom first, then embedded": "personnalisé d'abord, puis embarqué",
    "monthly variant, 288 values": "variante mensuelle, 288 valeurs", "monthly_hourly": "monthly_hourly",
    "otherwise, 24 values": "sinon, 24 valeurs", "hourly": "hourly",
    "Annual table": "Table annuelle",
    "flat gCO2/kWh per region": "gCO2/kWh fixe par région",
    "source: annual": "source : annual",
    "Energy per op · E": "Énergie par opération · E",
    "Grid intensity · I": "Intensité du réseau · I",
    "first match wins, per span": "première source disponible, par span",
    "w: per-verb weight (SELECT 0.5×, INSERT 1.5×, HTTP": "w : poids par verbe (SELECT 0.5×, INSERT 1.5×, paliers",
    "size tiers), 1 when per_operation_coefficients is off": "HTTP), 1 si per_operation_coefficients est inactif",
    "else": "sinon",
    "Per span": "Par span",
    "Per-op carbon": "Carbone par opération",
    "gCO2 = E × I × PUE": "gCO2 = E × I × PUE",
    "PUE": "PUE",
    "provider table,": "par fournisseur",
    "by region; else": "et région, sinon",
    "GENERIC_PUE 1.5": "GENERIC_PUE 1.5",
    "by service": "par service",
    "by region": "par région",
    "E, kWh per op": "E, kWh par opération",
    "I, gCO2/kWh": "I, gCO2/kWh",
    "Avoidable": "Évitable",
    "co2.avoidable": "co2.avoidable",
    "operational × ratio, with ratio =": "opérationnel × ratio, où ratio =",
    "avoidable ops / accounted ops": "opérations évitables / comptées",
    "sci_v1_operational_ratio": "sci_v1_operational_ratio",
    "Operational": "Opérationnel",
    "operational_gco2": "operational_gco2",
    "sum over the ops with a region": "somme, opérations avec région",
    "Total": "Total",
    "co2.total": "co2.total",
    "operational + embodied + transport": "opérationnel + embarqué\n+ transport",
    "sci_v1_numerator+transport": "sci_v1_numerator+transport",
    "+hosts when a host source is set": "+hosts avec une source d'hôte",
    "Embodied, M": "Embarqué, M",
    "embodied_gco2": "embodied_gco2",
    "traces × M per request": "traces × M par requête",
    "Transport, T": "Transport, T",
    "transport_gco2": "transport_gco2",
    "response bytes × 0.04 kWh/GB,": "réponse (octets) × 0.04 kWh/Go,",
    "cross-region HTTP only": "HTTP entre régions seulement",
    "Low and high": "Borne basse et haute",
    "Uncertainty bounds": "Bornes d'incertitude",
    "ghg_lognormal_bounds_v1": "ghg_lognormal_bounds_v1",
    "per term: each energy group,": "par terme : chaque groupe",
    "M, T and the host terms,": "d'énergie, M, T et les termes",
    "summed into the total;": "d'hôte, additionnés dans le",
    "avoidable takes the": "total ; l'évitable prend les",
    "operational bounds × ratio": "bornes opérationnelles × ratio",
    "Carbon report · SCI v1.0": "Rapport carbone · SCI v1.0",
}


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    # Span at the top.
    span = f.node(420, 24, 200, [("name", "SpanEvent"), ("monom", "service · region · operation")],
                  align="middle")
    s_bot = span[1] + span[3]

    # Energy zone, first match wins.
    ex, ix, zy = 32, 616, 116
    bx_e, bx_i, bw = ex + 20, ix + 20, 352
    r1 = f.node(bx_e, zy + 100, bw, [
        ("tag", "If the energy snapshot has the service"),
        ("name", "Measured energy per op"),
        ("gap", 2),
        ("row", "body", "Alumet, RAPL per cgroup", "monom", "alumet_rapl"),
        ("row", "body", "Scaphandre, RAPL per process", "monom", "scaphandre_rapl"),
        ("row", "body", "Kepler, RAPL, active power only", "monom", "kepler_ebpf"),
        ("row", "body", "Redfish, BMC chassis power", "monom", "redfish_bmc"),
        ("row", "body", "Cloud SPECpower table", "monom", "cloud_specpower"),
        ("gap", 2),
        ("body", "RAPL readers: x86 · Redfish: physical servers"),
    ])
    r2 = f.node(bx_e, r1[1] + r1[3] + 36, bw, [
        ("tag", "If the service is calibrated"),
        ("name", "Calibrated proxy"),
        ("mono", "measured × w / mean_weight"),
        ("body", "weights off: measured per op"),
        ("body", "file without mean_weight: 1e-7 kWh × factor"),
        ("monom", "model tag suffix +cal"),
    ])
    r3 = f.node(bx_e, r2[1] + r2[3] + 36, bw, [
        ("tag", "Otherwise"),
        ("name", "I/O proxy"),
        ("mono", "1e-7 kWh × w"),
        ("monom", "ENERGY_PER_IO_OP_KWH"),
    ])
    e_bottom = r3[1] + r3[3] + 24

    # Intensity zone, first match wins.
    i1 = f.node(bx_i, zy + 100, bw, [
        ("tag", "If a live feed covers the region"),
        ("name", "Real-time intensity"),
        ("body", "Electricity Maps or a grid operator feed"),
        ("monom", "source: real_time"),
    ])
    i2 = f.node(bx_i, i1[1] + i1[3] + 36, bw, [
        ("tag", "If an hourly profile and a UTC hour"),
        ("name", "Hourly profile"),
        ("body", "custom first, then embedded"),
        ("gap", 2),
        ("row", "body", "monthly variant, 288 values", "monom", "monthly_hourly"),
        ("row", "body", "otherwise, 24 values", "monom", "hourly"),
    ])
    i3 = f.node(bx_i, i2[1] + i2[3] + 36, bw, [
        ("tag", "Otherwise"),
        ("name", "Annual table"),
        ("body", "flat gCO2/kWh per region"),
        ("monom", "source: annual"),
    ])
    zh = e_bottom - zy
    f.zone(ex, zy, 392, zh, "Energy per op · E", "first match wins, per span")
    i_bottom = i3[1] + i3[3] + 24
    f.zone(ix, zy, 392, i_bottom - zy, "Grid intensity · I", "first match wins, per span")
    f.text(bx_e, zy + 66, "w: per-verb weight (SELECT 0.5×, INSERT 1.5×, HTTP", "note")
    f.text(bx_e, zy + 82, "size tiers), 1 when per_operation_coefficients is off", "note")

    # ELSE links inside each ladder.
    for top, nxt, bg in ((r1, r2, "zone"), (r2, r3, "zone"), (i1, i2, "zone"), (i2, i3, "zone")):
        cx = top[0] + top[2] / 2
        y0, y1 = top[1] + top[3], nxt[1]
        f.wire([(cx, y0), (cx, y1)])
        f.label(cx + 10, (y0 + y1) / 2, "else", anchor="start", bg=bg)

    # PUE and the per-op formula.
    fy = e_bottom + 24
    form = f.node(392, fy, 256, [
        ("tag", "Per span"),
        ("name", "Per-op carbon"),
        ("mono", "gCO2 = E × I × PUE"),
    ], kind="focal")
    pue_lines = [("name", "PUE"), ("body", "provider table,"), ("body", "by region; else"),
                 ("mono", "GENERIC_PUE 1.5")]
    pue = f.node(436, fy - 40 - f.height(pue_lines), 168, pue_lines)
    f_mid = fy + form[3] / 2

    # Wires from the span.
    f.wire([(470, s_bot), (470, s_bot + 20), (ex + 196, s_bot + 20), (ex + 196, zy)])
    f.wire([(570, s_bot), (570, s_bot + 20), (ix + 196, s_bot + 20), (ix + 196, zy)])
    f.wire([(520, s_bot), (520, pue[1])])
    f.label((ex + 196 + 470) / 2, s_bot + 8, "by service")
    f.label((ix + 196 + 570) / 2, s_bot + 8, "by region")
    f.label(530, (s_bot + 40 + pue[1]) / 2, "by region", anchor="start")
    # Into the formula.
    f.wire([(ex + 196, e_bottom), (ex + 196, f_mid), (392, f_mid)])
    f.wire([(ix + 196, i_bottom), (ix + 196, f_mid), (648, f_mid)])
    f.wire([(520, pue[1] + pue[3]), (520, fy)])
    f.label((ex + 196 + 392) / 2 + 4, f_mid - 16, "E, kWh per op")
    f.label((ix + 196 + 648) / 2 - 4, f_mid - 16, "I, gCO2/kWh")

    # Carbon report.
    f_bot = fy + form[3]
    ry = f_bot + 36
    lx, mx, rx = 72, 392, 728
    t1 = ry + 56
    avoid = f.node(mx, t1, 256, [
        ("name", "Avoidable"),
        ("mono", "co2.avoidable"),
        ("body", "operational × ratio, with ratio ="),
        ("body", "avoidable ops / accounted ops"),
        ("monom", "sci_v1_operational_ratio"),
    ])
    oper = f.node(lx, t1 + 12, 240, [
        ("name", "Operational"),
        ("mono", "operational_gco2"),
        ("body", "sum over the ops with a region"),
    ])
    total = f.node(mx, avoid[1] + avoid[3] + 24, 256, [
        ("name", "Total"),
        ("mono", "co2.total"),
        ("body", "operational + embodied + transport"),
        ("monom", "sci_v1_numerator+transport"),
        ("body", "+hosts when a host source is set"),
    ])
    tmid = total[1] + total[3] / 2
    emb_lines = [("name", "Embodied, M"), ("mono", "embodied_gco2"), ("body", "traces × M per request")]
    emb = f.node(lx, int(tmid - f.height(emb_lines) / 2), 240, emb_lines)
    trans = f.node(lx, emb[1] + emb[3] + 24, 240, [
        ("name", "Transport, T"),
        ("mono", "transport_gco2"),
        ("body", "response bytes × 0.04 kWh/GB,"),
        ("body", "cross-region HTTP only"),
    ])
    amid = avoid[1] + avoid[3] / 2
    bnd_top = amid - 40
    bnd_h = int(tmid + 40 - bnd_top)
    bnd = f.node(rx, bnd_top, 240, [
        ("tag", "Low and high"),
        ("name", "Uncertainty bounds"),
        ("mono", "ghg_lognormal_bounds_v1"),
        ("gap", 4),
        ("body", "per term: each energy group,"),
        ("body", "M, T and the host terms,"),
        ("body", "summed into the total;"),
        ("body", "avoidable takes the"),
        ("body", "operational bounds × ratio"),
    ], kind="focal", h=bnd_h)
    zone_bot = max(trans[1] + trans[3], bnd[1] + bnd[3]) + 28
    f.zone(32, ry, 976, zone_bot - ry, "Carbon report · SCI v1.0")

    # Report wires.
    f.wire([(520, f_bot), (520, f_bot + 18), (lx + 216, f_bot + 18), (lx + 216, oper[1])])
    ya = oper[1] + 22
    f.wire([(lx + 240, ya), (mx, ya)])
    f.wire([(lx + 240, oper[1] + oper[3] - 16), (352, oper[1] + oper[3] - 16), (352, total[1] + 20), (mx, total[1] + 20)])
    f.wire([(lx + 240, tmid), (mx, tmid)])
    f.wire([(lx + 240, trans[1] + trans[3] / 2), (364, trans[1] + trans[3] / 2), (364, total[1] + total[3] - 20), (mx, total[1] + total[3] - 20)])
    f.wire([(rx, amid), (mx + 256, amid)], color="accent")
    f.wire([(rx, tmid), (mx + 256, tmid)], color="accent")

    H = zone_bot + 24
    return f.svg(W, H, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
