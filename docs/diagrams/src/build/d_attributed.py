"""attributed-vs-saved: what Perf Sentinel reports against what a fix saves."""
from lib import Fig, fmt, STYLES

SLUG = "attributed-vs-saved"
TITLE = "Attributed share against what a fix saves"
DESC = ("Illustrative linear server power model with a 25.7 percent idle floor: at 60 percent load with "
        "30 percent of the operations avoidable, Perf Sentinel reports 30 percent of the power, idle included "
        "(21.1 percent of full load), while a fix saves only the dynamic drop of 13.4 percent unless freed "
        "capacity is handed back.")
W, H = 960, 572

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
DESC_FR = ("Modèle linéaire illustratif de la puissance d'un serveur avec une puissance au repos de 25,7 pour cent : "
           "à 60 pour cent de charge et 30 pour cent d'opérations évitables, Perf Sentinel rapporte 30 pour cent de "
           "la puissance, repos compris (21,1 pour cent de la pleine charge), alors qu'un correctif n'économise que "
           "la baisse dynamique de 13,4 pour cent, sauf si la capacité libérée est rendue.")
# English label -> French label. Numbers take decimal commas on the way out.
FR = {
    "Illustrative, not a measurement": "Illustratif, pas une mesure",
    "Server power, % of full-load power": "Puissance du serveur, % de la puissance à pleine charge",
    "Server load, % of capacity": "Charge du serveur, % de la capacité",
    "Idle floor": "Puissance au repos",
    "25.7 % of full-load power, drawn at zero load": "25,7 % de la puissance à pleine charge, tirée à charge nulle",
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
    f"The dynamic drop, {dyn_part:.1f} %, always.": f"La baisse dynamique, {dyn_part:.1f} %, toujours.",
    f"The idle share, {idle_part:.1f} %, only if freed":
        f"La part au repos, {idle_part:.1f} %, seulement si\nla capacité libérée est rendue :",
    "capacity is handed back (fewer replicas).": "moins de répliques, par exemple.",
    "Linear power model after Fan, Weber & Barroso (2007), illustrative. "
    "Example: 30 % of the operations avoidable, load 60 % down to 42 %.":
        "Modèle linéaire de puissance d'après Fan, Weber et Barroso (2007), illustratif. "
        "Exemple : 30 % des opérations évitables, charge de 60 % à 42 %.",
    "Idle floor: mean active-idle draw of the 2024 SPECpower results, "
    "25.7 % of full-load power (Tröpgen et al. 2024).":
        "Puissance au repos : 25,7 % de la puissance à pleine charge, en moyenne sur les "
        "résultats SPECpower de 2024 (Tröpgen et al. 2024).",
}


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    x0, x1, base, top = 96, 536, 464, 104
    px = lambda load: x0 + (x1 - x0) * load / 100
    py = lambda p: base - (base - top) * p / 100

    # Header line, inside the figure so the export keeps it.
    f.text(40, 36, "Illustrative, not a measurement", "eyebrow", fill="ink", layer="top")
    f.text(40, 80, "Server power, % of full-load power", "tag", layer="top")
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
    b_lines = [part for s in (f"The dynamic drop, {dyn_part:.1f} %, always.",
                              f"The idle share, {idle_part:.1f} %, only if freed",
                              "capacity is handed back (fewer replicas).") for part in f.t(s).split("\n")]
    # Anchored on the last line, which keeps clear of the column total below.
    yb = 347 - 19 - 16 * (len(b_lines) - 1)
    ya = yb - 84 - 16 * (len(a_lines) - 3)
    f.raw(f'<rect x="{rx}" y="{ya - 10}" width="12" height="12" rx="2" fill="{f.c("accent")}"/>', "nodes")
    f.text(rx + 20, ya, "Reported as avoidable", "name")
    for i, s in enumerate(a_lines):
        f.text(rx + 20, ya + 19 + 16 * i, s, "body", translated=True)
    f.raw(f'<rect x="{rx}" y="{yb - 10}" width="12" height="12" rx="2" fill="{f.c("muted")}"/>', "nodes")
    f.text(rx + 20, yb, "Saved by the fix", "name")
    for i, s in enumerate(b_lines):
        f.text(rx + 20, yb + 19 + 16 * i, s, "body", translated=True)

    # Source line.
    f.raw(f'<line x1="40" y1="{base + 60}" x2="920" y2="{base + 60}" stroke="{f.c("grid")}" stroke-width="1"/>', "top")
    # Fan, Weber, Barroso (ISCA 2007) for the power-versus-utilisation model, Tröpgen
    # et al. 2024 for the idle value. Barroso and Hölzle 2007 stays in the prose.
    f.text(40, base + 78, "Linear power model after Fan, Weber & Barroso (2007), illustrative. "
                    "Example: 30 % of the operations avoidable, load 60 % down to 42 %.", "body", layer="top")
    f.text(40, base + 94, "Idle floor: mean active-idle draw of the 2024 SPECpower results, "
                    "25.7 % of full-load power (Tröpgen et al. 2024).", "body", layer="top")
    return f.svg(W, H, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
