"""diff-classification: how the Diff sorts one finding identity.

Redraw of the former docs/diagrams/mmd/diff-classification.mmd as a
two-by-two matrix plus the leftover pass, checked against
crates/sentinel-core/src/diff.rs (diff_runs, drop_masked_twins,
pair_mutations, build_identity_map) and the CLI callers that apply the
acknowledgments to both sides (sentinel-cli/src/main.rs).
"""
from lib import Fig

SLUG = "diff-classification"
TITLE = "How the Diff classifies a finding"
DESC = ("A finding identity is looked up in the baseline and in the pull request run: on both sides it sits in "
        "neither column unless its worst severity moved, only in the baseline it is Resolved, only in the run it "
        "is New; leftover Resolved and New findings that are one finding before and after the path id masking "
        "drop out, and pairs that differ only by template, matched without ambiguity, become Mutated.")
W = 1040

TITLE_FR = "Classement d'un finding par le Diff"
DESC_FR = ("L'identité d'un finding est cherchée dans la baseline et dans l'exécution de la pull request. Présente "
           "des deux côtés, elle n'entre dans aucune colonne, sauf si sa pire sévérité a changé ; seulement dans la "
           "baseline, elle est classée « Resolved » ; seulement dans l'exécution, « New ». Parmi les « Resolved » "
           "et « New » restants, ceux qui sont un même finding avant et après le masquage des identifiants de "
           "chemin disparaissent, et les paires qui ne diffèrent que par le template, appariées sans ambiguïté, "
           "passent en « Mutated ».")
# English label -> French label; `code` spans are never translated.
FR = {
    "One finding identity": "Une identité de finding",
    "(`type`, `service`, `grouping`, `source_endpoint`, `template`)":
        "(`type`, `service`, `grouping`, `source_endpoint`, `template`)",
    "duplicates fold: worst severity, summed occurrences;":
        "les doublons fusionnent : pire sévérité, occurrences additionnées ;",
    "`grouping` left out when the baseline predates it;":
        "sans `grouping` quand la baseline date d'avant son ajout ;",
    "acknowledged findings are removed from both sides first":
        "les findings acquittés sont d'abord retirés des deux côtés",
    "Where the identity is": "Où se trouve l'identité",
    "the baseline in rows, the pull request run in columns": "la baseline en lignes, l'exécution de la pull request en colonnes",
    "In the run": "Dans l'exécution",
    "Not in the run": "Absente de l'exécution",
    "In `baseline.json`": "Dans `baseline.json`",
    "Not in the baseline": "Absente de la baseline",
    "Neither column": "Aucune colonne",
    "inherited from the trunk;": "héritée du tronc ;",
    "a severity change if the": "un changement de sévérité",
    "worst severity moved": "si la pire sévérité a bougé",
    "Resolved": "Resolved",
    "a fix only if this run": "un correctif seulement si",
    "exercised the endpoint": "cette exécution a sollicité l'endpoint",
    "New": "New",
    "a first observation,": "une première observation,",
    "or a new endpoint": "ou un nouvel endpoint",
    "Nothing to report": "Rien à signaler",
    "Leftovers": "Restes",
    "Resolved and New only": "« Resolved » et « New » seulement",
    "Drop masked twins": "Écarter les doublons\naprès masquage",
    "one finding seen before and": "un même finding vu avant et",
    "after the path id masking:": "après le masquage des identifiants",
    "neither side keeps it": "de chemin : aucun côté ne le garde",
    "Pair template mutations": "Apparier les mutations de template",
    "same type, service, grouping,": "même type, service, regroupement",
    "endpoint, another template;": "et endpoint, autre template ;",
    "one candidate per side, or one": "un candidat par côté, ou un par",
    "per `code_location` anchor": "ancre `code_location`",
    "Mutated": "Mutated",
    "neither new nor resolved:": "ni nouveau ni résolu :",
    "a refactor is no regression": "un refactoring n'est pas une régression",
    "Stays Resolved and New": "Restent dans « Resolved » et « New »",
    "when ambiguous, never guessed:": "si c'est ambigu, sans deviner :",
    "an identity is the ack boundary": "l'identité borne l'acquittement",
}
NOTE = ("A scenario renamed, dropped or not run lands its findings in Resolved with no code change behind it: "
        "the gate is the proof. Per-endpoint",
        "I/O op deltas are listed apart. An acknowledged fix resolves nothing here: the "
        "`unmatched_acknowledgment` warning reports it.")
NOTE_FR = ("Un scénario renommé, retiré ou non exécuté envoie ses findings dans Resolved sans aucun changement de "
           "code : le gate fait foi. Les écarts",
           "d'opérations I/O par endpoint sont listés à part. Le correctif d'un finding acquitté ne résout rien ici : "
           "l'avertissement `unmatched_acknowledgment` le signale.")


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)

    # The identity (diff.rs identity_of, build_identity_map; main.rs applies acks to both sides).
    key = f.node(212, 24, 616, [
        ("name", "One finding identity"),
        ("mono", "(`type`, `service`, `grouping`, `source_endpoint`, `template`)"),
        ("body", "duplicates fold: worst severity, summed occurrences;"),
        ("body", "`grouping` left out when the baseline predates it;"),
        ("body", "acknowledged findings are removed from both sides first"),
    ], align="middle")

    # The matrix (diff.rs diff_runs).
    mz = key[1] + key[3] + 32
    hx, cw = 232, 360
    c1, c2 = hx, hx + cw + 24
    hy = mz + 76
    f.text(c1 + cw / 2, hy, "In the run", "tag", anchor="middle", layer="under")
    f.text(c2 + cw / 2, hy, "Not in the run", "tag", anchor="middle", layer="under")
    row1 = mz + 92
    neither_l = [("name", "Neither column"), ("body", "inherited from the trunk;"),
                 ("body", "a severity change if the"), ("body", "worst severity moved")]
    resolved_l = [("name", "Resolved"), ("body", "a fix only if this run"), ("body", "exercised the endpoint")]
    h1 = max(f.height(neither_l), f.height(resolved_l))
    neither = f.node(c1, row1, cw, neither_l, h=h1)
    resolved = f.node(c2, row1, cw, resolved_l, h=h1)
    row2 = row1 + h1 + 20
    new_l = [("name", "New"), ("body", "a first observation,"), ("body", "or a new endpoint")]
    nothing_l = [("name", "Nothing to report")]
    h2 = max(f.height(new_l), f.height(nothing_l))
    new = f.node(c1, row2, cw, new_l, h=h2, kind="focal")
    f.node(c2, row2, cw, nothing_l, h=h2, kind="soft")
    f.text(52, row1 + h1 / 2 + 4, "In `baseline.json`", "tag", layer="under")
    f.text(52, row2 + h2 / 2 + 4, "Not in the baseline", "tag", layer="under")
    mzb = row2 + h2 + 24
    f.zone(32, mz, 976, mzb - mz, "Where the identity is", "the baseline in rows, the pull request run in columns")

    # The leftover pass (diff.rs drop_masked_twins, pair_mutations, pairs_for_key, code_anchor).
    lz = mzb + 48
    ly = lz + 64
    twins = f.node(52, ly, 264, [
        ("name", "Drop masked twins"), ("body", "one finding seen before and"),
        ("body", "after the path id masking:"), ("body", "neither side keeps it"),
    ])
    pair = f.node(340, ly, 296, [
        ("name", "Pair template mutations"), ("body", "same type, service, grouping,"),
        ("body", "endpoint, another template;"), ("body", "one candidate per side, or one"),
        ("body", "per `code_location` anchor"),
    ])
    mut = f.node(692, ly - 24, 296, [
        ("name", "Mutated"), ("body", "neither new nor resolved:"), ("body", "a refactor is no regression"),
    ])
    stay = f.node(692, mut[1] + mut[3] + 24, 296, [
        ("name", "Stays Resolved and New"), ("body", "when ambiguous, never guessed:"),
        ("body", "an identity is the ack boundary"),
    ], kind="soft")
    lzb = max(pair[1] + pair[3], stay[1] + stay[3]) + 24
    f.zone(32, lz - 24, 976, lzb - lz + 24, "Leftovers", "Resolved and New only")

    # Wires.
    f.wire([(520, key[1] + key[3]), (520, mz)])
    f.wire([(c1 + cw / 2, new[1] + new[3]), (c1 + cw / 2, lz - 24)])
    rr = resolved[0] + resolved[2]
    f.wire([(rr, row1 + h1 / 2), (998, row1 + h1 / 2), (998, lz - 24)])
    tm = twins[1] + twins[3] / 2
    f.wire([(316, tm), (340, tm)])
    pr = pair[0] + pair[2]
    mm = mut[1] + mut[3] / 2
    sm = stay[1] + stay[3] / 2
    f.wire([(pr, pair[1] + 24), (664, pair[1] + 24), (664, mm), (692, mm)])
    f.wire([(pr, pair[1] + pair[3] - 24), (664 + 12, pair[1] + pair[3] - 24), (676, sm), (692, sm)])

    ny = lzb + 32
    f.text_lines(32, ny, NOTE if lang == "en" else NOTE_FR, "note")
    H = ny + 16 + 24
    return f.svg(W, H, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
