#!/usr/bin/env python3
"""Check the structure of the scientific sources registry and its French mirror.

Usage: python3 scripts/check_sources_registry.py [ROOT]    # ROOT defaults to the repository root

Reads ROOT/docs/SOURCES.md and ROOT/docs/FR/SOURCES-FR.md, and the Rust files the
"Figures" table names under ROOT/crates/sentinel-core/src/. Standard output, one
line per problem:
  duplicate: <key>                         the same `### <key>` heading twice in one registry
  duplicate: <slug>                        two different headings with one anchor, which the page refuses
  field: <key>: <Field> missing            a required field missing or empty
  field: <key>: <Field> repeated           a field given twice in one entry
  field: <key>: unknown field '<label>'    a bullet whose label is not a field
  field: <key>: unexpected line '<text>'   a line that is neither a heading nor a field
  status: <key>: '<status>' is not in the closed list
  read: <key>: '<line>' is not a read level   the `Read` line does not open with a closed
                                           read level (the line is quoted up to 60 characters)
  registry: no entry found                 a registry without any `### <key>` entry
  mirror: <key>: missing in FR|EN          a key in one registry only
  mirror: <key>: status|read level|domain differs   the two sides disagree (domains by position)
  mirror: <key>: Does not support only in EN|FR
  figure: <ident>: <cell> '<value>' is not in the closed list   Term, Kind or CI
  figure: <ident>: <detail>                a row without 10 cells, a duplicate ident,
                                           a Rests on or Not supported by cell that is not links
  figure-key: <ident>: <anchor>            a cited `#anchor` that is no entry's heading
  corrections: row <n>: 4 cells expected   a row of the "Corrections" table (n counts from 1, past the header)
                                           without 4 cells
  ci: <name>: not readable, mark it 'not checked by CI'   a row marked checked whose
                                           constant is not `const NAME: <num> = <literal>;`,
                                           `Factor { low, high }` or `Factor::symmetric(k)` in its file
  ci: <ident>: readable, mark it 'checked'   a row marked not checked whose constants all read
  figure: <ident>: sourced but rests on nothing
  domain: <anchor>: Used for missing       a domain with entries and no `*Used for:*` line under its heading
  mirror: <anchor>: domain anchor missing in FR   a French domain heading without the English anchor
                                           in an `<a id>` line before it
  claim-key: <anchor>                      a `#anchor` of the "does not claim" section that is no entry's heading
  claim: <title>: no entry link            a "does not claim" item that links to no entry
  mirror: not-claimed: links differ        the two sections do not link the same entries, item by item
  mirror: corrections: row count differs   the two "Corrections" tables have not the same number of rows
  value: <name>: registry <machine>, code <value>   the machine value differs from the code
  value: <ident>: machine '<cell>' gives N value for M constants
  mirror: <ident>: missing in FR|EN
  mirror: <ident>: machine|file|kind|term|CI|rests on|not supported by differs
  field: <key>: Parts read missing         a read level other than full text without the field,
                                           or with it empty (the same for Not read, which
                                           full text may leave out but not leave empty)
  field: <key>: Parts read not allowed with full text
  field: <key>: Parts read holds a link    the field must hold no Markdown link, URL, DOI (bare or
                                           not) or arXiv id: they stay in Read
  passage: <key>: sentence <n> has no passage in an admitted form (see "How to read an entry"): '<text>'
                                           a sentence of Establishes whose parentheses hold no admitted
                                           form, or none at all (it is quoted up to 40 characters)
  passage: <key>: whole text needs a full text reading
  mirror: <key>: passages differ (EN <a>, FR <b>)   not the same number of passages
  mirror: <key>: Not read only in EN|FR
Problems found in the French registry end with ` (FR)`, and use its field names.
Standard error: `error: <reason>` when a registry cannot be read.

scripts/check-sources.sh checks the DOI and arXiv ids, this one the shape.

Exit codes: 0 when the registry is sound, 1 when a problem is found or a file is unreadable.
"""
from __future__ import annotations

import ast
import math
import operator
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

sys.dont_write_bytecode = True

# The closed lists, in the order of the "How to read an entry" table. The list
# grows only through an amendment of the design spec, so it is not read from the
# registry. The two languages are parallel: the same index is the same status.
STATUSES = {
    "en": ["peer-reviewed journal", "peer-reviewed conference", "peer-reviewed workshop",
           "preprint, not peer-reviewed", "standard or specification", "institutional guidance",
           "dataset", "thesis", "industry report", "tool documentation"],
    "fr": ["revue à comité de lecture", "conférence à comité de lecture", "atelier à comité de lecture",
           "prépublication non relue", "norme ou spécification", "guide institutionnel",
           "jeu de données", "mémoire ou thèse", "rapport d'industrie", "documentation d'outil"],
}
STATUS_PATTERNS = {lang: [re.escape(s) for s in labels] for lang, labels in STATUSES.items()}
# The closed read levels, which open the `Read` line. The same index is the same
# level in both languages, and the English label is the canonical name.
READ_LEVELS = {
    "en": ["full text", "some sections", "abstract only", "via", "page checked"],
    "fr": ["texte intégral", "quelques sections", "résumé seulement", "via", "page consultée"],
}
# (attribute of Entry, label in the registry). The French registry is the
# authority on its own labels.
FIELDS = {
    "en": [("citation", "Citation"), ("status", "Status"), ("read", "Read"), ("parts_read", "Parts read"),
           ("not_read", "Not read"), ("establishes", "Establishes"), ("used_for", "Used in Perf Sentinel for"),
           ("does_not_support", "Does not support")],
    "fr": [("citation", "Référence"), ("status", "Statut"), ("read", "Lecture"), ("parts_read", "Parties lues"),
           ("not_read", "Non lu"), ("establishes", "Établit"), ("used_for", "Utilisée dans Perf Sentinel pour"),
           ("does_not_support", "Ne soutient pas")],
}
# Not required of every entry. check_reading() says when the first two are.
OPTIONAL = {"parts_read", "not_read", "does_not_support"}
# The passage forms admitted in parentheses after a claim of "Establishes".
# Words match in any case, a place is a number, a roman or capital label, or a quoted name.
# "abstract" alone is also a common word, so it counts only as a whole item of the parenthesis.
_NUM = r"(?:\d[\w.:-]*|[IVXLC]+(?:[.-]\w+)*(?!\w)|[A-Z]\d*(?:\.\w+)*(?!\w))"
PASSAGES = {
    "en": [rf"(?i:sections?|chapters?|appendix|annex|part|practice sheets?|criteri(?:on|a)|tables?|figures?|theorems?"
           rf"|definition|equations?|Eqs?\.|figs?\.|pages?|pp?\.) {_NUM}", r"(?:^|(?<=, ))(?i:abstract)(?=[,;]|$)",
           r'(?i:under) ["“][^"“”]+["”]', r"(?i:columns?|fields?|rows?|files?) [`\"“]",
           r"(?i:computed (?:by|from)) [`\[]", r"(?i:whole text)$",
           r"(?i:all parts read)$", r"(?i:passage not located, checked) \d{4}-\d{2}$",
           r"(?i:under review), \d{4}-\d{2}$"],
    "fr": [rf"(?i:sections?|chapitres?|annexe|partie|fiches?|critères?|tableaux?|figures?|théorèmes?|définition"
           rf"|équations?|éq\.|fig\.|pages?|pp?\.) {_NUM}", r"(?:^|(?<=, ))(?i:résumé)(?=[,;]|$)", r"(?i:sous) « [^»]+ »",
           r"(?i:colonnes?|champs?|lignes?|fichiers?) [`«]", r"(?i:calculé (?:par|à partir de)) [`\[]",
           r"(?i:texte entier)$", r"(?i:toutes les parties lues)$",
           r"(?i:passage non retrouvé, vérifié en) \d{4}-\d{2}$", r"(?i:en cours de vérification), \d{4}-\d{2}$"],
}
_PASSAGE = {lang: re.compile(r"(?<![\w-])(?:" + "|".join(forms) + ")") for lang, forms in PASSAGES.items()}
_WHOLE_TEXT = re.compile(r"(?<![\w-])(?:whole text|texte entier)$", re.I)
# A full stop after one of these ends no sentence. A lone capital is not one: "per R." ends a sentence.
_ABBREVIATION = re.compile(r"(?:\bet al|\b[Ee]qs?|\b[Éé]q|\bpp?|\b[Ff]igs?|\bvs|\be\.g|\bi\.e|\bNo)\.$")
_SENTENCE_END = re.compile(r"[.!?](?:\s?[»\"”])?(?=\s+[\"«(]?\s?[A-ZÀ-ÖØ-Þ0-9`])")
_NO_BREAK = str.maketrans("\u00a0\u202f", "  ")  # the French registry's spaces read as plain ones
NO_ENTRY = {"en": "No entry yet.", "fr": "Aucune entrée pour l'instant."}
# The line under a domain heading, and the section of claims, which holds no entry.
USED_FOR = {"en": "Used for", "fr": "Utilisé pour"}
NOT_CLAIMED = {"en": "What Perf Sentinel does not claim to know", "fr": "Ce que Perf Sentinel ne prétend pas savoir"}
# The "Figures" table: its heading, then the closed cells, the same index being
# the same word in both languages and the English one the canonical value.
FIGURES = {"en": "Figures", "fr": "Chiffres"}
# The "Corrections" table (four cells per row) carries the same heading in both languages.
CORRECTIONS = "Corrections"
CORRECTION_CELLS = 4
TERMS = {"en": ["E", "I", "PUE", "M", "network", "detection", "model"],
         "fr": ["E", "I", "PUE", "M", "réseau", "détection", "modèle"]}
KINDS = {"en": ["sourced", "judgement"], "fr": ["sourcé", "jugement"]}
CI_MARKS = {"en": ["checked", "not checked by CI"], "fr": ["vérifié", "non vérifié par la CI"]}
NONE_CELL = "—"
RUST_SRC = "crates/sentinel-core/src"

HEADING = re.compile(r"(##|###) (.+?)\s*$")
BULLET = re.compile(r"- \*\*(.+?)\s*:\*\*\s*(.*?)\s*$")
ANCHOR = re.compile(r'<a id="([^"]+)"></a>\s*$')  # an alias kept for an old heading
LINK = re.compile(r"\[[^\]]+\]\(#([^)\s]+)\)")
NUM = r"-?[0-9][0-9_]*(?:\.[0-9_]*)?(?:[eE][+-]?[0-9]+)?"
VALUE = rf"\(\s*{NUM}\s*,\s*{NUM}\s*\)|{NUM}"
# A machine cell: numbers or `(low, high)` pairs joined by "; ", one per constant, then an optional unit.
MACHINE = re.compile(rf"(?P<values>(?:{VALUE})(?:; (?:{VALUE}))*)(?: (?P<unit>[^\d\s(]\S*))?")


# noinspection PyClassHasNoInit
@dataclass
class Entry:
    key: str
    domain: str
    domain_index: int = -1  # position of the domain among Registry.domains
    citation: str = ""
    status: str = ""
    read_level: str = ""  # canonical, one of READ_LEVELS["en"], "" when `read` opens with none
    read: str = ""  # the whole line
    parts_read: str | None = None
    not_read: str | None = None
    establishes: str = ""
    used_for: str = ""
    does_not_support: str | None = None


# noinspection PyClassHasNoInit
@dataclass
class Domain:
    name: str
    key: str = ""  # the English heading's slug, kept in French by an `<a id>` before the heading
    keys: list[str] = field(default_factory=list)
    empty: bool = False  # carries the "No entry yet." line
    used_for: str = ""  # the `*Used for:*` line under the heading


# noinspection PyClassHasNoInit
@dataclass
class Claim:
    """An item of the "does not claim" section: its `###` title, and a body that links entries."""
    title: str
    body: str = ""


# noinspection PyClassHasNoInit
@dataclass
class Figure:
    """A row of the "Figures" table. `kind`, `term` and the keys are canonical,
    the same in both languages, and `machine` is in the code's own unit."""
    ident: str  # the constant, constants joined by ", ", or a stable name
    shown: str
    machine: str | None
    unit: str | None
    file: str
    term: str
    kind: str
    why: str
    rests_on: list[str] = field(default_factory=list)
    not_supported_by: list[str] = field(default_factory=list)
    ci_checked: bool = False


# noinspection PyClassHasNoInit
@dataclass
class Registry:
    lang: str
    entries: dict[str, Entry] = field(default_factory=dict)
    domains: list[Domain] = field(default_factory=list)
    figures: list[Figure] = field(default_factory=list)
    not_claimed: list[Claim] = field(default_factory=list)
    corrections: int = 0  # the rows of the "Corrections" table, malformed ones included
    problems: list[str] = field(default_factory=list)  # found while parsing


def read_level(read: str, lang: str) -> str:
    """The canonical level the `Read` line opens with, or "" when it opens with none."""
    for level, canonical in zip(READ_LEVELS[lang], READ_LEVELS["en"]):
        # "via" must name its source; the other levels end at a word boundary.
        tail = r" [^\s,;.]" if level == "via" else r"(?![\w-])"
        if re.match(re.escape(level) + tail, read):
            return canonical
    return ""


def parse_registry(text: str, lang: str) -> Registry:
    reg = Registry(lang)
    attrs = {label: attr for attr, label in FIELDS[lang]}
    sections = [Domain("")]  # the first one holds the text before any `##`
    entry: Entry | None = None
    seen: set[str] = set()  # the field labels of the current entry
    tables: dict[str, list[str]] = {FIGURES[lang]: [], CORRECTIONS: []}  # the table lines of these two sections
    used_for = re.compile(rf"\*{re.escape(USED_FOR[lang])}\s*:\*\s*(.*?)\s*$")
    anchor = None  # the `<a id>` of the last non-blank line
    for line in text.split("\n"):
        heading = HEADING.match(line)
        if heading and heading[1] == "##":
            # An English `<a id>` is an alias for an old anchor, a French one carries the English key.
            sections.append(Domain(heading[2], anchor[1] if anchor and lang == "fr" else slug(heading[2])))
            entry = None
        elif sections[-1].name in tables and line.startswith("|"):
            tables[sections[-1].name].append(line)
        elif sections[-1].name == NOT_CLAIMED[lang]:
            if heading:
                reg.not_claimed.append(Claim(heading[2]))
            elif line.strip() and reg.not_claimed:
                reg.not_claimed[-1].body = f"{reg.not_claimed[-1].body} {line.strip()}".strip()
        elif entry is None and (m := used_for.match(line)):
            sections[-1].used_for = m[1]
        elif heading:
            key = heading[2]
            if key in reg.entries:
                reg.problems.append(f"duplicate: {key}")
                entry = Entry(key, sections[-1].name)  # thrown away, so the copy cannot overwrite the first
            else:
                entry = reg.entries[key] = Entry(key, sections[-1].name)
                sections[-1].keys.append(key)
            seen = set()
        elif line.strip() == NO_ENTRY[lang]:
            sections[-1].empty = True
        elif entry is not None and (bullet := BULLET.match(line)):
            if bullet[1] in seen:
                reg.problems.append(f"field: {entry.key}: {bullet[1]} repeated")
            elif bullet[1] in attrs:
                seen.add(bullet[1])
                setattr(entry, attrs[bullet[1]], bullet[2])
            else:
                reg.problems.append(f"field: {entry.key}: unknown field '{bullet[1]}'")
        elif entry is not None and line.strip() and not ANCHOR.match(line):
            reg.problems.append(f"field: {entry.key}: unexpected line '{line.strip()[:40]}'")
        if line.strip():
            anchor = ANCHOR.match(line)
    reg.domains = [d for d in sections if d.keys or d.empty]
    for i, d in enumerate(reg.domains):
        for key in d.keys:
            reg.entries[key].domain_index = i
    for e in reg.entries.values():
        e.read_level = read_level(e.read, lang)
    slugs: dict[str, str] = {}
    for k in reg.entries:
        if slug(k) in slugs:
            reg.problems.append(f"duplicate: {slug(k)}")  # one anchor, two entries
        slugs.setdefault(slug(k), k)
    for row in tables[FIGURES[lang]][2:]:  # past the header and its separator
        _parse_figure(row, lang, slugs, reg)
    reg.corrections = len(tables[CORRECTIONS][2:])
    for n, row in enumerate(tables[CORRECTIONS][2:], 1):
        if len(row.strip().strip("|").split("|")) != CORRECTION_CELLS:
            reg.problems.append(f"corrections: row {n}: {CORRECTION_CELLS} cells expected")
    return reg


def slug(heading: str) -> str:
    """The anchor GitHub gives a heading: lowercase, punctuation dropped, spaces to hyphens."""
    return re.sub(r"[^\w\- ]", "", heading.lower()).replace(" ", "-")


def _closed(value: str, labels: dict[str, list[str]], lang: str) -> str | None:
    return labels["en"][labels[lang].index(value)] if value in labels[lang] else None


def _parse_figure(row: str, lang: str, slugs: dict[str, str], reg: Registry) -> None:
    cells = [c.strip() for c in row.strip().strip("|").split("|")]
    if len(cells) != 10:
        reg.problems.append(f"figure: '{row.strip()[:40]}': {len(cells)} cells, 10 expected")
        return
    shown, machine, ident, file, term, kind, why, on, no, ci = cells
    ident = ident.replace("`", "")
    fig = Figure(ident, shown, None, None, m[1] if (m := re.fullmatch(r"`([^`]+)`", file)) else file,
                 _closed(term, TERMS, lang) or "", _closed(kind, KINDS, lang) or "", why,
                 ci_checked=_closed(ci, CI_MARKS, lang) == "checked")
    if machine != NONE_CELL:
        m = MACHINE.fullmatch(machine)
        fig.machine, fig.unit = (m["values"], m["unit"]) if m else (machine.replace("`", ""), None)
    for label, value, labels in (("Term", term, TERMS), ("Kind", kind, KINDS), ("CI", ci, CI_MARKS)):
        if _closed(value, labels, lang) is None:
            reg.problems.append(f"figure: {ident}: {label} '{value}' is not in the closed list")
    for label, cell, keys in (("Rests on", on, fig.rests_on), ("Not supported by", no, fig.not_supported_by)):
        if cell == NONE_CELL:
            continue
        anchors = LINK.findall(cell)
        if LINK.sub("", cell).replace(",", "").strip() or not anchors:
            reg.problems.append(f"figure: {ident}: {label} is not a list of entry links or {NONE_CELL}")
        for anchor in anchors:
            if anchor in slugs:
                keys.append(slugs[anchor])
            else:
                reg.problems.append(f"figure-key: {ident}: {anchor}")
    if fig.kind == "sourced" and not fig.rests_on:
        reg.problems.append(f"figure: {ident}: sourced but rests on nothing")
    if any(f.ident == ident for f in reg.figures):
        reg.problems.append(f"figure: {ident}: duplicate")
    reg.figures.append(fig)


NUM_TYPE = r"[iuf](?:8|16|32|64|128|size)"
_OPS = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul}


def _literal(expr: str) -> float | None:
    """A numeric literal or literal arithmetic (`10 * 1024`, `0.000_000_1`), None otherwise."""
    def ev(node):
        if isinstance(node, ast.Constant) and type(node.value) in (int, float):
            return node.value
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
            return -ev(node.operand)
        if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Div):
            a, b = ev(node.left), ev(node.right)
            return a // b if isinstance(a, int) and isinstance(b, int) else a / b  # Rust integer division
        if isinstance(node, ast.BinOp) and type(node.op) in _OPS:
            return _OPS[type(node.op)](ev(node.left), ev(node.right))
        raise ValueError
    try:
        return ev(ast.parse(expr.strip(), mode="eval").body)
    except (SyntaxError, ValueError, ZeroDivisionError):
        return None


def rust_value(root: str | Path, file: str, ident: str, alias: bool = True) -> float | tuple[float, float] | None:
    """The value of `const IDENT: <num> = <literal>;` or of
    `const IDENT: Factor = Factor { low: <literal>, high: <literal> }` in
    ROOT/crates/sentinel-core/src/FILE, `Factor::symmetric(<literal or numeric
    const of FILE>)` as (k, k), and `const IDENT: Factor = OTHER;` as the value of
    the Factor OTHER of FILE, one level deep. None for any other form."""
    try:
        src = (Path(root) / RUST_SRC / file).read_text(encoding="utf-8")
    except (OSError, ValueError):
        return None
    name = re.escape(ident)
    if m := re.search(rf"\bconst\s+{name}\s*:\s*{NUM_TYPE}\s*=\s*([^;]+);", src):
        return _literal(m[1])
    if m := re.search(rf"\bconst\s+{name}\s*:\s*Factor\s*=\s*Factor::symmetric\(\s*([^()]+?)\s*\)\s*;", src):
        # A literal, or a numeric constant of the same file (never another Factor, so no recursion).
        k = _literal(m[1])
        if k is None and (c := re.search(rf"\bconst\s+{re.escape(m[1])}\s*:\s*{NUM_TYPE}\s*=\s*([^;]+);", src)):
            k = _literal(c[1])
        return None if k is None else (k, k)
    if m := re.search(rf"\bconst\s+{name}\s*:\s*Factor\s*=\s*Factor\s*\{{\s*low:\s*([^,}}]+),"
                      rf"\s*high:\s*([^,}}]+),?\s*\}}", src):
        low, high = _literal(m[1]), _literal(m[2])
        return None if low is None or high is None else (low, high)
    if alias and (m := re.search(rf"\bconst\s+{name}\s*:\s*Factor\s*=\s*([A-Z][A-Z0-9_]*)\s*;", src)):
        value = rust_value(root, file, m[1], alias=False)
        return value if isinstance(value, tuple) else None
    return None


def _index(value: str, patterns: list[str]) -> int | None:
    return next((i for i, p in enumerate(patterns) if re.fullmatch(p, value)), None)


def _check_registry(reg: Registry) -> list[str]:
    out = list(reg.problems)
    if not reg.entries:
        out.append("registry: no entry found")
    for e in reg.entries.values():
        for attr, label in FIELDS[reg.lang]:
            if attr not in OPTIONAL and not getattr(e, attr):
                out.append(f"field: {e.key}: {label} missing")
        if e.status and _index(e.status, STATUS_PATTERNS[reg.lang]) is None:
            out.append(f"status: {e.key}: '{e.status}' is not in the closed list")
        if e.read and not e.read_level:
            out.append(f"read: {e.key}: '{e.read[:60]}' is not a read level")
    out += [f"domain: {d.key}: {USED_FOR[reg.lang]} missing" for d in reg.domains if d.keys and not d.used_for]
    slugs = {slug(k) for k in reg.entries}
    for c in reg.not_claimed:
        links = LINK.findall(c.body)
        out += [f"claim-key: {a}" for a in links if a not in slugs]
        if not links:
            out.append(f"claim: {c.title}: no entry link")
    return out


def _parentheses(text: str) -> list[tuple[int, int]]:
    """The (opening, closing) positions of the top-level parentheses."""
    spans, depth, start = [], 0, 0
    for m in re.finditer(r"[()]", text):
        if m[0] == "(":
            if not depth:
                start = m.start()
            depth += 1
        elif depth:
            depth -= 1
            if not depth:
                spans.append((start, m.start()))
    return spans


def sentences(text: str) -> list[str]:
    text = text.translate(_NO_BREAK).strip()
    spans = _parentheses(text)
    out, start = [], 0
    for m in _SENTENCE_END.finditer(text):
        if any(a < m.start() < b for a, b in spans) or _ABBREVIATION.search(text[:m.start() + 1]):
            continue
        out.append(text[start:m.end()].strip())
        start = m.end()
    return out + [text[start:].strip()] if text[start:].strip() else out


def passages(sentence: str, lang: str) -> list[str]:
    """The content of each top-level parenthesis that carries an admitted passage."""
    text = sentence.translate(_NO_BREAK)
    return [text[a + 1:b] for a, b in _parentheses(text) if _PASSAGE[lang].search(text[a + 1:b])]


# What "Parts read" must not hold: a Markdown link, a URL, a DOI (bare or not) or an arXiv id.
_LINKED = re.compile(r"\]\(|://|\b10\.\d{4,9}/|\b(?:doi|arxiv):", re.I)


def _check_parts(e: Entry, lang: str) -> list[str]:
    labels = dict(FIELDS[lang])
    if e.read_level != "full text":
        out = [f"field: {e.key}: {labels[a]} missing" for a in ("parts_read", "not_read") if not getattr(e, a)]
    else:
        out = [] if e.parts_read is None else [f"field: {e.key}: {labels['parts_read']} not allowed with full text"]
        if e.not_read == "":  # optional here, but an empty field says nothing
            out.append(f"field: {e.key}: {labels['not_read']} missing")
    if _LINKED.search(e.parts_read or ""):
        out.append(f"field: {e.key}: {labels['parts_read']} holds a link")
    return out


def _check_passages(e: Entry, lang: str) -> list[str]:
    out = [f"passage: {e.key}: sentence {n} has no passage in an admitted form "
           f"(see \"How to read an entry\"): '{s[:40]}'"
           for n, s in enumerate(sentences(e.establishes), 1) if not passages(s, lang)]
    if e.read_level != "full text" and any(_WHOLE_TEXT.search(p) for p in passages(e.establishes, lang)):
        out.append(f"passage: {e.key}: whole text needs a full text reading")
    return out


def check_reading(en: Registry, fr: Registry) -> list[str]:
    """The parts read and the passage of each claim."""
    out = []
    for reg, tag in ((en, ""), (fr, " (FR)")):
        for e in reg.entries.values():
            out += [p + tag for p in _check_parts(e, reg.lang) + _check_passages(e, reg.lang)]
    for k, a in en.entries.items():
        if not (b := fr.entries.get(k)):
            continue  # check() reports the missing side
        n_en, n_fr = len(passages(a.establishes, "en")), len(passages(b.establishes, "fr"))
        if n_en != n_fr:
            out.append(f"mirror: {k}: passages differ (EN {n_en}, FR {n_fr})")
        if (a.not_read is None) != (b.not_read is None):
            out.append(f"mirror: {k}: Not read only in {'FR' if a.not_read is None else 'EN'}")
    return out


def _kinds(e: Entry, lang: str) -> dict[str, object]:
    """What must match between the two languages, None when one side is invalid."""
    return {"status": _index(e.status, STATUS_PATTERNS[lang]),
            "read level": e.read_level or None,
            "domain": e.domain_index}


def _machine_values(machine: str) -> list[float | tuple[float, float]]:
    return [tuple(float(x.replace("_", "")) for x in v.strip("() ").split(",")) if v.startswith("(")
            else float(v.replace("_", "")) for v in machine.split("; ")]


def _same(a, b) -> bool:
    pair = lambda v: v if isinstance(v, tuple) else (v,)  # noqa: E731
    return len(pair(a)) == len(pair(b)) and all(math.isclose(x, y, rel_tol=1e-12) for x, y in zip(pair(a), pair(b)))


def _show(v) -> str:
    return f"({_show(v[0])}, {_show(v[1])})" if isinstance(v, tuple) else format(v, ".12g")


def _check_values(fig: Figure, root: Path) -> list[str]:
    """A row marked checked: each constant readable, and equal to its machine value.
    A row marked not checked: at least one constant the script cannot read."""
    names = fig.ident.split(", ")
    code = {n: rust_value(root, fig.file, n) for n in names}
    if not fig.ci_checked:
        return [] if None in code.values() else [f"ci: {fig.ident}: readable, mark it 'checked'"]
    out = [f"ci: {n}: not readable, mark it 'not checked by CI'" for n, v in code.items() if v is None]
    if out:
        return out
    written = fig.machine.split("; ") if fig.machine and MACHINE.fullmatch(fig.machine) else []
    if len(written) != len(names):
        return [f"value: {fig.ident}: machine '{fig.machine}' gives {len(written)} value for {len(names)} constants"]
    return [f"value: {n}: registry {w}, code {_show(code[n])}"
            for n, w, v in zip(names, written, _machine_values(fig.machine)) if not _same(v, code[n])]


def _mirror_figures(en: Registry, fr: Registry) -> list[str]:
    fr_figs = {f.ident: f for f in fr.figures}
    en_idents = {f.ident for f in en.figures}
    out = [f"mirror: {f.ident}: missing in FR" for f in en.figures if f.ident not in fr_figs]
    out += [f"mirror: {f.ident}: missing in EN" for f in fr.figures if f.ident not in en_idents]
    for a in (f for f in en.figures if f.ident in fr_figs):
        b = fr_figs[a.ident]
        pairs = {"machine": ((a.machine, a.unit), (b.machine, b.unit)), "file": (a.file, b.file), "kind": (a.kind, b.kind),
                 "term": (a.term, b.term), "CI": (a.ci_checked, b.ci_checked),
                 "rests on": (a.rests_on, b.rests_on), "not supported by": (a.not_supported_by, b.not_supported_by)}
        out += [f"mirror: {a.ident}: {what} differs" for what, (x, y) in pairs.items() if x != y]
    return out


def check(en: Registry, fr: Registry, root: str | Path | None = None) -> list[str]:
    """Every problem of the two registries. With ROOT, each figure is read against
    the Rust sources: a checked one must match, an unchecked one must not be readable.
    The French figures follow through the mirror."""
    out = _check_registry(en) + [f"{line} (FR)" for line in _check_registry(fr)]
    if root is not None:
        out += [line for f in en.figures for line in _check_values(f, Path(root))]
    out += [f"mirror: {k}: missing in FR" for k in en.entries if k not in fr.entries]
    out += [f"mirror: {k}: missing in EN" for k in fr.entries if k not in en.entries]
    for key in (k for k in en.entries if k in fr.entries):
        a, b = _kinds(en.entries[key], "en"), _kinds(fr.entries[key], "fr")
        # The same index is the same word, so a pair is compared only when both sides are valid.
        out += [f"mirror: {key}: {what} differs"
                for what in a if None not in (a[what], b[what]) and a[what] != b[what]]
        en_dns, fr_dns = en.entries[key].does_not_support is not None, fr.entries[key].does_not_support is not None
        if en_dns != fr_dns:
            out.append(f"mirror: {key}: Does not support only in {'EN' if en_dns else 'FR'}")
    fr_domains = {d.key for d in fr.domains}
    out += [f"mirror: {d.key}: domain anchor missing in FR" for d in en.domains if d.key not in fr_domains]
    if [LINK.findall(c.body) for c in en.not_claimed] != [LINK.findall(c.body) for c in fr.not_claimed]:
        out.append("mirror: not-claimed: links differ")
    if en.corrections != fr.corrections:
        out.append("mirror: corrections: row count differs")
    return out + _mirror_figures(en, fr) + check_reading(en, fr)


def main(root: str | Path) -> int:
    root = Path(root)
    try:
        en = parse_registry((root / "docs/SOURCES.md").read_text(encoding="utf-8"), "en")
        fr = parse_registry((root / "docs/FR/SOURCES-FR.md").read_text(encoding="utf-8"), "fr")
    except OSError as err:
        print(f"error: {err}", file=sys.stderr)
        return 1
    found = check(en, fr, root)
    for line in found:
        print(line)
    if not found:
        checked = sum(f.ci_checked for f in en.figures)
        print(f"sources registry ok: {len(en.entries)} entries in {len(en.domains)} domains, "
              f"{len(en.figures)} figures ({checked} checked against the code), mirrored in French")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent))
