"""attributed-vs-saved: what Perf Sentinel reports against what a fix saves.

The case drawn is a window whose energy includes idle power (cloud SPECpower,
Redfish, a calibration factor). With package-only RAPL readings (Kepler active
power, Alumet's documented formula, Scaphandre) each busy second carries a slice
of the package's idle power, and the share is, by inference, below the marginal
one at low load and above it at high load (ENERGY.md, what the numbers are not). The I/O proxy is left out: its coefficient does not say
whether it includes idle power. The figure says so at the top.
"""
from lib import Fig, fmt

SLUG = "attributed-vs-saved"
TITLE = "Attributed share against what a fix saves"
DESC = ("Illustrative linear server power model with a 25.7 percent idle floor, for a window whose energy includes "
        "idle power (cloud SPECpower, Redfish, a calibration factor): at 60 percent load with 30 percent of the "
        "operations avoidable, Perf Sentinel reports 30 percent of the power, idle included (21.1 percent of full "
        "load), while a fix saves the dynamic drop of 13.4 percent and the idle share only if freed capacity is "
        "handed back. With package-only RAPL readings (Kepler active power, Alumet's documented formula, "
        "Scaphandre), each busy second carries a slice of the package's idle power, and the reported share is, "
        "by inference, below the marginal one at low load and above it at high load. The coefficient of the I/O "
        "proxy does not say whether it includes idle power.")
W, H = 960, 620

IDLE = 25.7          # percent of full-load power at zero load (SPECpower 2024 mean)
LOAD = 60.0          # current load, percent of capacity
SHARE = 0.30         # avoidable share of the operations


def power(load):
    return IDLE + (100 - IDLE) * load / 100


p_now = power(LOAD)
after = LOAD * (1 - SHARE)
p_after = power(after)
reported = SHARE * p_now
idle_part = SHARE * IDLE
dyn_part = reported - idle_part
assert abs(dyn_part - (p_now - p_after)) < 1e-9  # the fix saves exactly the dynamic part

TITLE_FR = "Part attribuée et économie d'un correctif"
DESC_FR = ("Modèle linéaire illustratif de la puissance d'un serveur, avec une puissance au repos de 25,7 pour cent, "
           "pour une fenêtre dont l'énergie inclut la puissance au repos (cloud SPECpower, Redfish, un facteur de "
           "calibration) : à 60 pour cent de charge, avec 30 pour cent d'opérations évitables, Perf Sentinel "
           "rapporte 30 pour cent de la puissance, repos compris (21,1 pour cent de la pleine charge), alors qu'un "
           "correctif économise la baisse dynamique de 13,4 pour cent, et la part au repos seulement si la capacité "
           "libérée est rendue. Avec une lecture RAPL du seul package (puissance active de Kepler, formule "
           "documentée d'Alumet, Scaphandre), chaque seconde active porte une part de la puissance au repos du "
           "package, et on en déduit une part rapportée sous la part marginale à faible charge et au-dessus à "
           "forte charge. Le "
           "coefficient du proxy I/O ne dit pas s'il inclut la puissance au repos.")
# English label -> French label. Numbers take decimal commas on the way out.
FR = {
    "Illustrative, not a measurement": "Illustratif, pas une mesure",
    "Server power, % of full-load power": "Puissance du serveur, en % de la puissance à pleine charge",
    "Server load, % of capacity": "Charge du serveur, en % de la capacité",
    "Idle floor": "Puissance au repos",
    "25.7 % of full-load power, drawn at zero load": "consommée à charge nulle : 25,7 % de la pleine charge",
    "Dynamic drop": "Baisse dynamique",
    f"{dyn_part:.1f} % of full load": f"{dyn_part:.1f} % de la pleine charge",
    f"Current load, {LOAD:.0f} %": f"Charge actuelle, {LOAD:.0f} %",
    f"power {p_now:.1f} %": f"puissance {p_now:.1f} %",
    f"After the fix, {after:.0f} %": f"Après le correctif, {after:.0f} %",
    f"power {p_after:.1f} %": f"puissance {p_after:.1f} %",
    "if freed": "si libérée",
    "Reported": "Rapporté",
    "as avoidable": "comme évitable",
    "Saved": "Économisé",
    "by the fix": "par le correctif",
    "Reported as avoidable": "Rapporté comme évitable",
    f"{SHARE * 100:.0f} % of the power at the current load,": f"{SHARE * 100:.0f} % de la puissance à la charge actuelle,",
    f"idle included: {reported:.1f} % of full load.": f"repos compris : {reported:.1f} % de la pleine charge.",
    "An attributional share of the energy.": "Une part attributionnelle de l'énergie.",
    "Saved by the fix": "Économisé par le correctif",
    f"The dynamic drop, {dyn_part:.1f} %.": f"La baisse dynamique, {dyn_part:.1f} %.",
    f"The idle share, {idle_part:.1f} %, only if freed":
        f"La part au repos, {idle_part:.1f} %, seulement si la\ncapacité libérée est rendue, par exemple",
    "capacity is handed back (fewer replicas).": "en retirant des répliques.",
}
# Free-standing lines, one tuple per language.
SCOPE = {
    "en": ("Case shown: the energy of the window includes idle power, as with cloud SPECpower, Redfish "
           "or a calibration factor.",
           "With package-only RAPL readings (Kepler, Alumet, Scaphandre), the share is, by inference, "
           "below the marginal one at low load, above it at high load."),
    "fr": ("Cas illustré : l'énergie de la fenêtre inclut la puissance au repos, comme avec cloud SPECpower, "
           "Redfish ou un facteur de calibration.",
           "Avec une lecture RAPL du seul package (Kepler, Alumet, Scaphandre), on en déduit une part "
           "sous la part marginale à faible charge, au-dessus à forte charge."),
}
# Fan, Weber, Barroso (ISCA 2007) for the utilization model, Tröpgen et al. 2024
# for the idle value. Barroso and Hölzle 2007 stays in the prose of the docs.
FOOT = {
    "en": ("Linear simplification of the utilization model of Fan, Weber & Barroso (2007), illustrative.",
           "Idle floor: mean active-idle draw of the 2024 SPECpower results, 25.7 % of full-load power "
           "(Tröpgen et al. 2024).",
           "Example: 30 % of the operations avoidable, load 60 % down to 42 %."),
    "fr": ("Simplification linéaire du modèle d'utilisation de Fan, Weber et Barroso (2007), à titre d'illustration.",
           "Puissance au repos : 25,7 % de la puissance à pleine charge, en moyenne sur les résultats SPECpower "
           "de 2024 (Tröpgen et al. 2024).",
           "Exemple : 30 % des opérations sont évitables, la charge passe de 60 % à 42 %."),
}


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    x0, x1, base, top = 96, 536, 496, 136
    px = lambda pct: x0 + (x1 - x0) * pct / 100
    py = lambda pct: base - (base - top) * pct / 100

    # Header and scope, inside the figure so the export keeps them.
    f.text(40, 36, "Illustrative, not a measurement", "eyebrow", fill="ink", layer="top")
    f.text_lines(40, 60, SCOPE[lang], "body", layer="top")
    f.text(40, 112, "Server power, % of full-load power", "tag", layer="top")
    f.text(x1, base + 40, "Server load, % of capacity", "tag", anchor="end", layer="top")

    # Grid and idle floor, under everything.
    cols_right = 900
    for p in (50, 75, 100):
        f.raw(f'<line x1="{x0}" y1="{fmt(py(p))}" x2="{x1}" y2="{fmt(py(p))}" '
              f'stroke="{f.c("grid")}" stroke-width="1"/>', "under")
    f.raw(f'<rect x="{x0}" y="{fmt(py(IDLE))}" width="{x1 - x0}" height="{fmt(base - py(IDLE))}" '
          f'fill="{f.c("band")}"/>', "under")
    f.raw(f'<line x1="{x0}" y1="{fmt(py(IDLE))}" x2="{x1}" y2="{fmt(py(IDLE))}" stroke="{f.c("band_stroke")}" '
          f'stroke-width="1" stroke-dasharray="4,3"/>', "under")
    f.text(x0 + 12, py(IDLE) + 22, "Idle floor", "name", layer="under")
    f.text(x0 + 12, py(IDLE) + 38, "25.7 % of full-load power, drawn at zero load", "body", layer="under")
    # Axes
    f.raw(f'<line x1="{x0}" y1="{base}" x2="{cols_right}" y2="{base}" stroke="{f.c("muted")}" stroke-width="1"/>', "under")
    f.raw(f'<line x1="{x0}" y1="{top}" x2="{x0}" y2="{base}" stroke="{f.c("muted")}" stroke-width="1"/>', "under")
    for p, lab in ((0, "0 %"), (IDLE, "25.7 %"), (50, "50 %"), (75, "75 %"), (100, "100 %")):
        f.text(x0 - 8, py(p) + 3.5, lab, "monom", anchor="end", layer="under")
    for load in (0, 20, 40, 60, 80, 100):
        f.text(px(load), base + 18, f"{load} %", "monom", anchor="middle", layer="under")

    # Power line (linear model).
    f.raw(f'<line x1="{x0}" y1="{fmt(py(IDLE))}" x2="{x1}" y2="{fmt(py(100))}" stroke="{f.c("ink")}" '
          f'stroke-width="2" stroke-linecap="round"/>', "wires")

    # Dynamic drop bracket between the two operating points.
    bx = px(LOAD) + 20
    f.raw(f'<line x1="{fmt(px(after))}" y1="{fmt(py(p_after))}" x2="{fmt(bx)}" y2="{fmt(py(p_after))}" '
          f'stroke="{f.c("soft")}" stroke-width="1" stroke-dasharray="2,3"/>', "under")
    f.raw(f'<line x1="{fmt(px(LOAD))}" y1="{fmt(py(p_now))}" x2="{fmt(bx)}" y2="{fmt(py(p_now))}" '
          f'stroke="{f.c("soft")}" stroke-width="1" stroke-dasharray="2,3"/>', "under")
    f.raw(f'<path d="M{fmt(bx - 5)},{fmt(py(p_now))} H{fmt(bx)} V{fmt(py(p_after))} H{fmt(bx - 5)}" '
          f'fill="none" stroke="{f.c("muted")}" stroke-width="1.6"/>', "nodes")
    mid = (py(p_now) + py(p_after)) / 2
    f.text(bx + 10, mid - 2, "Dynamic drop", "name")
    f.text(bx + 10, mid + 14, f"{dyn_part:.1f} % of full load", "monom")

    # Operating points.
    f.raw(f'<circle cx="{fmt(px(LOAD))}" cy="{fmt(py(p_now))}" r="5" fill="{f.c("ink")}"/>', "nodes")
    f.raw(f'<circle cx="{fmt(px(after))}" cy="{fmt(py(p_after))}" r="5" fill="{f.c("paper")}" '
          f'stroke="{f.c("ink")}" stroke-width="1.6"/>', "nodes")
    f.text(px(LOAD) - 14, py(p_now) - 24, f"Current load, {LOAD:.0f} %", "name", anchor="end")
    f.text(px(LOAD) - 14, py(p_now) - 9, f"power {p_now:.1f} %", "monom", anchor="end")
    f.text(px(after) + 14, py(p_after) + 24, f"After the fix, {after:.0f} %", "name")
    f.text(px(after) + 14, py(p_after) + 39, f"power {p_after:.1f} %", "monom")

    # Two stacked columns on the same power scale, idle share at the bottom
    # as in the chart.
    cw = 64
    ax, bxx = 616, 760
    y_idle_top = py(idle_part)
    y_top = py(reported)
    # Column A: reported, all of it.
    f.raw(f'<rect x="{ax}" y="{fmt(y_idle_top)}" width="{cw}" height="{fmt(base - y_idle_top)}" '
          f'fill="{f.c("tint")}" stroke="{f.c("accent")}" stroke-width="1.2"/>', "nodes")
    f.raw(f'<rect x="{ax}" y="{fmt(y_top)}" width="{cw}" height="{fmt(y_idle_top - y_top)}" '
          f'fill="{f.c("accent")}" stroke="{f.c("accent")}" stroke-width="1.2"/>', "nodes")
    # Column B: saved, dynamic part sure, idle share only if capacity is freed.
    f.raw(f'<rect x="{bxx}" y="{fmt(y_idle_top)}" width="{cw}" height="{fmt(base - y_idle_top)}" '
          f'fill="none" stroke="{f.c("muted")}" stroke-width="1.2" stroke-dasharray="4,3"/>', "nodes")
    f.raw(f'<rect x="{bxx}" y="{fmt(y_top)}" width="{cw}" height="{fmt(y_idle_top - y_top)}" '
          f'fill="{f.c("muted")}" stroke="{f.c("muted")}" stroke-width="1.2"/>', "nodes")
    mid_dyn = (y_top + y_idle_top) / 2
    mid_idle = (y_idle_top + base) / 2
    f.text(ax + cw / 2, y_top - 8, f"{reported:.1f} %", "value", anchor="middle", fill="accent")
    f.text(ax + cw + 8, mid_dyn + 4, f"{dyn_part:.1f} %", "monom")
    f.text(ax + cw + 8, mid_idle + 4, f"{idle_part:.1f} %", "monom")
    f.text(bxx + cw + 8, mid_dyn + 4, f"{dyn_part:.1f} %", "monom")
    f.text(bxx + cw + 8, mid_idle - 3, f"{idle_part:.1f} %", "monom")
    f.text(bxx + cw + 8, mid_idle + 11, "if freed", "monom")
    for cx, l1, l2 in ((ax + cw / 2, "Reported", "as avoidable"), (bxx + cw / 2, "Saved", "by the fix")):
        f.text(cx, base + 18, l1, "tag", anchor="middle", fill="ink")
        f.text(cx, base + 32, l2, "tag", anchor="middle")

    # Two short readings above the columns.
    rx = 600
    a_lines = [part for s in (f"{SHARE * 100:.0f} % of the power at the current load,",
                              f"idle included: {reported:.1f} % of full load.",
                              "An attributional share of the energy.") for part in f.t(s).split("\n")]
    b_lines = [part for s in (f"The dynamic drop, {dyn_part:.1f} %.",
                              f"The idle share, {idle_part:.1f} %, only if freed",
                              "capacity is handed back (fewer replicas).") for part in f.t(s).split("\n")]
    # Anchored on the last line, which keeps clear of the column total below.
    yb = base - 117 - 19 - 16 * (len(b_lines) - 1)
    ya = yb - 84 - 16 * (len(a_lines) - 3)
    f.raw(f'<rect x="{rx}" y="{ya - 10}" width="12" height="12" rx="2" fill="{f.c("accent")}"/>', "nodes")
    f.text(rx + 20, ya, "Reported as avoidable", "name")
    f.text_lines(rx + 20, ya + 19, a_lines, "body")
    f.raw(f'<rect x="{rx}" y="{yb - 10}" width="12" height="12" rx="2" fill="{f.c("muted")}"/>', "nodes")
    f.text(rx + 20, yb, "Saved by the fix", "name")
    f.text_lines(rx + 20, yb + 19, b_lines, "body")

    # Sources and example.
    f.raw(f'<line x1="40" y1="{base + 60}" x2="920" y2="{base + 60}" stroke="{f.c("grid")}" stroke-width="1"/>', "top")
    f.text_lines(40, base + 78, FOOT[lang], "body", layer="top")
    return f.svg(W, H, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
