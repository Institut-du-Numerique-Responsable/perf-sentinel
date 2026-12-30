"""disclosure-trust: what the hash, the attestation and the signature of a
periodic disclosure each cover.

Follows POST_SIGN_FIELDS in report/periodic/hasher.rs (the four fields left
out of the content hash) and the verification flow of docs/REPORTING.md.
"""
from lib import Fig

SLUG = "disclosure-trust"
TITLE = "What protects a published disclosure"
TITLE_FR = "Ce qui protège un rapport publié"
DESC = ("The content hash covers the whole report except four fields. The attestation names that hash and the "
        "signature covers the attestation, so the excluded fields can be filled in after signing, while a changed "
        "figure makes verify-hash return UNTRUSTED.")
DESC_FR = ("Le hash de contenu couvre tout le rapport sauf quatre champs. L'attestation cite ce hash et la signature "
           "couvre l'attestation : les champs exclus peuvent être remplis après la signature, alors qu'un chiffre "
           "modifié donne UNTRUSTED avec verify-hash.")
W = 960
FR = {
    "The report": "Le rapport",
    "Covered by the hash": "Couvert par le hash",
    "energy, carbon, waste": "énergie, carbone, gaspillage",
    "organisation, period, method": "organisation, période, méthode",
    "and the rest of the report": "et le reste du rapport",
    "Left out of the hash": "Exclu du hash",
    "can be filled in after signing": "peut être rempli après la signature",
    "the hash itself": "le hash lui-même",
    "The attestation": "L'attestation",
    "holds the `content_hash`": "contient le `content_hash`",
    "of the signed report": "du rapport signé",
    "The signature": "La signature",
    "who signed, and when": "qui a signé, et quand",
    "names": "cite",
    "signs": "signe",
    "If the report changes after signing": "Si le rapport change après la signature",
    "An excluded field is set": "Un champ exclu est rempli",
    "the hash is still the one": "le hash reste celui",
    "named by the attestation": "cité par l'attestation",
    "The signature holds": "La signature tient",
    "A figure is changed": "Un chiffre est modifié",
    "the hash is not the one": "le hash n'est plus celui",
    "even if `content_hash` is redone": "même si `content_hash` est refait",
}


def draw(theme, prefix, lang="en"):
    f = Fig(theme, prefix, lang, FR)
    c1, c1w = 32, 320
    c2, c2w = 440, 224
    c3, c3w = 744, 184
    nx, nw = c1 + 20, c1w - 40

    cov = f.node(nx, 88, nw, [("name", "Covered by the hash"), ("body", "energy, carbon, waste"),
                              ("body", "organisation, period, method"),
                              ("body", "and the rest of the report")], kind="focal", h=92)
    exc = f.node(nx, cov[1] + cov[3] + 24, nw, [
        ("name", "Left out of the hash"), ("body", "can be filled in after signing"),
        ("mono", "`integrity.signature`"), ("mono", "`integrity.binary_attestation`"),
        ("mono", "`report_metadata.integrity_level`"), ("gap", 6),
        ("body", "the hash itself"), ("mono", "`integrity.content_hash`")], kind="soft")
    zb = exc[1] + exc[3] + 20
    f.zone(c1, 24, c1w, zb - 24, "The report", "`report.json`")

    att_l = [("name", "The attestation"), ("mono", "`attestation.intoto.jsonl`"), ("gap", 4),
             ("body", "holds the `content_hash`"), ("body", "of the signed report")]
    sig_l = [("name", "The signature"), ("mono", "`bundle.sig`"), ("gap", 4), ("body", "who signed, and when")]
    h, top = cov[3], cov[1]
    assert f.height(att_l) <= h
    mid = top + h / 2
    f.node(c2, top, c2w, att_l, h=h)
    f.node(c3, top, c3w, sig_l, h=h)
    f.wire([(c2, mid), (nx + nw, mid)], color="accent")
    f.label((c1 + c1w + c2) / 2, mid - 16, "names")
    f.wire([(c3, mid), (c2 + c2w, mid)])
    f.label((c2 + c2w + c3) / 2, mid - 16, "signs")

    # Consequences, level with the excluded fields.
    ey = exc[1] + 12
    f.text(c2, ey, "If the report changes after signing", "eyebrow", layer="top")
    gw = (c3 + c3w - c2 - 16) // 2
    a = [("name", "An excluded field is set"), ("body", "the hash is still the one"),
         ("body", "named by the attestation"), ("gap", 22), ("name", "The signature holds", "accent")]
    b = [("name", "A figure is changed"), ("body", "the hash is not the one"), ("body", "named by the attestation"),
         ("body", "even if `content_hash` is redone"), ("gap", 6), ("value", "`UNTRUSTED`")]
    ch = max(f.height(a), f.height(b))
    f.node(c2, ey + 20, gw, a, h=ch)
    f.node(c2 + gw + 16, ey + 20, gw, b, h=ch)
    return f.svg(W, zb + 24, *((TITLE, DESC) if lang == "en" else (TITLE_FR, DESC_FR)))
