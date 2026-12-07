#!/usr/bin/env python3
"""Check the structure of the scientific sources registry and its French mirror.

Usage: python3 scripts/check_sources_registry.py [ROOT]    # ROOT defaults to the repository root

Reads ROOT/docs/SOURCES.md and ROOT/docs/FR/SOURCES-FR.md. Standard output, one
line per problem:
  duplicate: <key>                         the same `### <key>` heading twice in one registry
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
Problems found in the French registry end with ` (FR)`, and use its field names.
Standard error: `error: <reason>` when a registry cannot be read.

scripts/check-sources.sh checks the DOI and arXiv ids, this one the shape.

Exit codes: 0 when the registry is sound, 1 when a problem is found or a file is unreadable.
"""
from __future__ import annotations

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
# authority on its own labels. The last field is the only optional one.
FIELDS = {
    "en": [("citation", "Citation"), ("status", "Status"), ("read", "Read"), ("establishes", "Establishes"),
           ("used_for", "Used in Perf Sentinel for"), ("does_not_support", "Does not support")],
    "fr": [("citation", "Référence"), ("status", "Statut"), ("read", "Lecture"), ("establishes", "Établit"),
           ("used_for", "Utilisée dans Perf Sentinel pour"), ("does_not_support", "Ne soutient pas")],
}
NO_ENTRY = {"en": "No entry yet.", "fr": "Aucune entrée pour l'instant."}

HEADING = re.compile(r"(##|###) (.+?)\s*$")
BULLET = re.compile(r"- \*\*(.+?)\s*:\*\*\s*(.*?)\s*$")


@dataclass
class Entry:
    key: str
    domain: str
    citation: str = ""
    status: str = ""
    read_level: str = ""  # canonical, one of READ_LEVELS["en"], "" when `read` opens with none
    read: str = ""  # the whole line
    establishes: str = ""
    used_for: str = ""
    does_not_support: str | None = None


@dataclass
class Domain:
    name: str
    keys: list[str] = field(default_factory=list)
    empty: bool = False  # carries the "No entry yet." line


@dataclass
class Figure:
    """A figure of the "Figures" table: the constant and the keys of its sources."""
    name: str
    source_keys: list[str] = field(default_factory=list)


@dataclass
class Registry:
    lang: str
    entries: dict[str, Entry] = field(default_factory=dict)
    domains: list[Domain] = field(default_factory=list)
    figures: list[Figure] = field(default_factory=list)  # stays empty until the table exists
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
    for line in text.split("\n"):
        heading = HEADING.match(line)
        if heading and heading[1] == "##":
            sections.append(Domain(heading[2]))
            entry = None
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
        elif entry is not None and line.strip():
            reg.problems.append(f"field: {entry.key}: unexpected line '{line.strip()[:40]}'")
    reg.domains = [d for d in sections if d.keys or d.empty]
    for e in reg.entries.values():
        e.read_level = read_level(e.read, lang)
    return reg


def _index(value: str, patterns: list[str]) -> int | None:
    return next((i for i, p in enumerate(patterns) if re.fullmatch(p, value)), None)


def _check_registry(reg: Registry) -> list[str]:
    out = list(reg.problems)
    if not reg.entries:
        out.append("registry: no entry found")
    for e in reg.entries.values():
        for attr, label in FIELDS[reg.lang][:-1]:
            if not getattr(e, attr):
                out.append(f"field: {e.key}: {label} missing")
        if e.status and _index(e.status, STATUS_PATTERNS[reg.lang]) is None:
            out.append(f"status: {e.key}: '{e.status}' is not in the closed list")
        if e.read and not e.read_level:
            out.append(f"read: {e.key}: '{e.read[:60]}' is not a read level")
    return out


def _kinds(e: Entry, lang: str, reg: Registry) -> dict[str, object]:
    """What must match between the two languages, None when one side is invalid."""
    return {"status": _index(e.status, STATUS_PATTERNS[lang]),
            "read level": e.read_level or None,
            "domain": next(i for i, d in enumerate(reg.domains) if d.name == e.domain)}


def check(en: Registry, fr: Registry) -> list[str]:
    out = _check_registry(en) + [f"{line} (FR)" for line in _check_registry(fr)]
    out += [f"mirror: {k}: missing in FR" for k in en.entries if k not in fr.entries]
    out += [f"mirror: {k}: missing in EN" for k in fr.entries if k not in en.entries]
    for key in (k for k in en.entries if k in fr.entries):
        a, b = _kinds(en.entries[key], "en", en), _kinds(fr.entries[key], "fr", fr)
        # The same index is the same word, so a pair is compared only when both sides are valid.
        out += [f"mirror: {key}: {what} differs"
                for what in a if None not in (a[what], b[what]) and a[what] != b[what]]
        en_dns, fr_dns = en.entries[key].does_not_support is not None, fr.entries[key].does_not_support is not None
        if en_dns != fr_dns:
            out.append(f"mirror: {key}: Does not support only in {'EN' if en_dns else 'FR'}")
    return out


def main(root: str | Path) -> int:
    root = Path(root)
    try:
        en = parse_registry((root / "docs/SOURCES.md").read_text(encoding="utf-8"), "en")
        fr = parse_registry((root / "docs/FR/SOURCES-FR.md").read_text(encoding="utf-8"), "fr")
    except OSError as err:
        print(f"error: {err}", file=sys.stderr)
        return 1
    found = check(en, fr)
    for line in found:
        print(line)
    if not found:
        print(f"sources registry ok: {len(en.entries)} entries in {len(en.domains)} domains, mirrored in French")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent))
