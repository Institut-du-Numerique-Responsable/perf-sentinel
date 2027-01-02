"""Tests for scripts/check_sources_registry.py.

Run from the repository root:
    python3 -m unittest scripts/test/test_check_sources_registry.py
"""
import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import check_sources_registry as csr  # noqa: E402

FIXTURES = Path(__file__).resolve().parent / "fixtures" / "sources"


def load(name: str) -> csr.Registry:
    lang = name.rsplit(".", 2)[-2]
    return csr.parse_registry((FIXTURES / name).read_text(encoding="utf-8"), lang)


def problems(en: str = "valid.en.md", fr: str = "valid.fr.md") -> list[str]:
    return csr.check(load(en), load(fr))


class ParseTest(unittest.TestCase):
    def test_entries_domains_and_fields(self):
        en = load("valid.en.md")
        self.assertEqual(list(en.entries), ["Alpha et al. 2020", "Dão, Zeta 2021"])
        self.assertEqual([(d.name, d.keys) for d in en.domains], [
            ("Energy measurement", ["Alpha et al. 2020", "Dão, Zeta 2021"]),
            ("Statistics", []),
        ])
        alpha = en.entries["Alpha et al. 2020"]
        self.assertEqual(alpha.domain, "Energy measurement")
        self.assertEqual(alpha.status, "peer-reviewed journal")
        self.assertEqual(alpha.read_level, "full text")
        self.assertEqual(alpha.read, "full text, author copy, checked 2026-12.")
        self.assertEqual(alpha.does_not_support, "a general claim.")
        self.assertIsNone(en.entries["Dão, Zeta 2021"].does_not_support)
        self.assertEqual(en.entries["Dão, Zeta 2021"].read_level, "via")
        self.assertEqual(en.figures, [])
        self.assertIsNone(alpha.parts_read)
        dao = en.entries["Dão, Zeta 2021"]
        self.assertEqual((dao.parts_read, dao.not_read), ("the `value` column.", "the other columns."))

    def test_french_field_names(self):
        alpha = load("valid.fr.md").entries["Alpha et al. 2020"]
        self.assertEqual(alpha.status, "revue à comité de lecture")
        self.assertEqual(alpha.read_level, "full text")  # canonical, the same value in both languages
        self.assertTrue(alpha.establishes.startswith("Une phrase"))
        self.assertTrue(alpha.used_for.startswith("`K_E_FIXTURE`"))
        self.assertEqual(alpha.does_not_support, "une affirmation générale.")
        dao = load("valid.fr.md").entries["Dão, Zeta 2021"]
        self.assertEqual((dao.parts_read, dao.not_read), ("la colonne `value`.", "les autres colonnes."))


class CheckTest(unittest.TestCase):
    def test_valid_fixture_passes(self):
        self.assertEqual(problems(), [])

    def test_each_broken_fixture_has_one_defect(self):
        for name, expected in {
            "unknown-status.en.md": ["status: Alpha et al. 2020: 'peer reviewed' is not in the closed list"],
            "unknown-read-level.en.md": ["read: Dão, Zeta 2021: 'skimmed' is not a read level"],
            "duplicate-heading.en.md": ["duplicate: Alpha et al. 2020"],
            "missing-establishes.en.md": ["field: Alpha et al. 2020: Establishes missing",
                                          "mirror: Alpha et al. 2020: passages differ (EN 0, FR 1)"],
        }.items():
            with self.subTest(name=name):
                self.assertEqual(problems(en=name), expected)
        self.assertEqual(sorted(problems(fr="missing-key.fr.md")),
                         ["mirror: Dão, Zeta 2021: missing in FR", "mirror: Dão, Zeta 2022: missing in EN"])

    def test_parts_read_is_required(self):
        en = (FIXTURES / "valid.en.md").read_text(encoding="utf-8")
        line = "- **Parts read:** the `value` column.\n"
        self.assertEqual(en.count(line), 1)
        self.assertIn("field: Dão, Zeta 2021: Parts read missing",
                      csr.check(csr.parse_registry(en.replace(line, ""), "en"), load("valid.fr.md")))

    def test_unknown_status_is_reported(self):
        self.assertIn("status: Alpha et al. 2020: 'peer reviewed' is not in the closed list",
                      problems(en="unknown-status.en.md"))

    def test_missing_field_is_reported(self):
        self.assertIn("field: Alpha et al. 2020: Establishes missing",
                      problems(en="missing-establishes.en.md"))

    def test_duplicate_heading_is_reported(self):
        self.assertIn("duplicate: Alpha et al. 2020", problems(en="duplicate-heading.en.md"))

    def test_read_level_must_be_closed(self):
        self.assertIn("read: Dão, Zeta 2021: 'skimmed' is not a read level",
                      problems(en="unknown-read-level.en.md"))

    def test_read_error_quotes_the_line_up_to_60_characters(self):
        en = (FIXTURES / "valid.en.md").read_text(encoding="utf-8")
        line = "abstract, introduction, section 6 and figure 9 of the journal version, checked 2026-12."
        found = csr.check(csr.parse_registry(en.replace("full text, author copy, checked 2026-12.", line), "en"),
                          load("valid.fr.md"))
        self.assertIn(f"read: Alpha et al. 2020: '{line[:60]}' is not a read level", found)

    def test_fr_mirror_has_same_keys(self):
        found = problems(fr="missing-key.fr.md")
        self.assertIn("mirror: Dão, Zeta 2021: missing in FR", found)
        self.assertIn("mirror: Dão, Zeta 2022: missing in EN", found)

    def test_french_problems_are_tagged_and_use_french_names(self):
        fr = (FIXTURES / "valid.fr.md").read_text(encoding="utf-8")
        broken = csr.parse_registry(fr.replace("- **Établit :** Une phrase fidèle à la source (section 2, p. 4).\n", "")
                                    .replace("revue à comité de lecture\n- **Lecture", "peer-reviewed journal\n- **Lecture"),
                                    "fr")
        found = csr.check(load("valid.en.md"), broken)
        self.assertIn("field: Alpha et al. 2020: Établit missing (FR)", found)
        self.assertIn("status: Alpha et al. 2020: 'peer-reviewed journal' is not in the closed list (FR)", found)

    def test_mirror_must_agree_on_status_and_read_level(self):
        fr = (FIXTURES / "valid.fr.md").read_text(encoding="utf-8")
        swapped = fr.replace("revue à comité de lecture\n- **Lecture :** texte intégral",
                             "jeu de données\n- **Lecture :** résumé seulement")
        found = csr.check(load("valid.en.md"), csr.parse_registry(swapped, "fr"))
        self.assertIn("mirror: Alpha et al. 2020: status differs", found)
        self.assertIn("mirror: Alpha et al. 2020: read level differs", found)

    def test_mirror_must_agree_on_does_not_support(self):
        fr = (FIXTURES / "valid.fr.md").read_text(encoding="utf-8")
        found = csr.check(load("valid.en.md"),
                          csr.parse_registry(fr.replace("- **Ne soutient pas :** une affirmation générale.\n", ""), "fr"))
        self.assertIn("mirror: Alpha et al. 2020: Does not support only in EN", found)
        en = (FIXTURES / "valid.en.md").read_text(encoding="utf-8")
        found = csr.check(csr.parse_registry(en.replace("- **Does not support:** a general claim.\n", ""), "en"),
                          load("valid.fr.md"))
        self.assertIn("mirror: Alpha et al. 2020: Does not support only in FR", found)

    def test_mirror_must_agree_on_domain(self):
        fr = (FIXTURES / "valid.fr.md").read_text(encoding="utf-8")
        # Dão moves to the second domain in FR only.
        moved = fr.replace("\n### Dão, Zeta 2021", "\n## Statistiques bis\n\n### Dão, Zeta 2021", 1)
        found = csr.check(load("valid.en.md"), csr.parse_registry(moved, "fr"))
        self.assertIn("mirror: Dão, Zeta 2021: domain differs", found)
        self.assertNotIn("mirror: Alpha et al. 2020: domain differs", found)

    def test_repeated_field_is_reported(self):
        en = (FIXTURES / "valid.en.md").read_text(encoding="utf-8")
        twice = en.replace("- **Status:** peer-reviewed journal\n",
                           "- **Status:** peer-reviewed journal\n- **Status:** dataset\n")
        found = csr.check(csr.parse_registry(twice, "en"), load("valid.fr.md"))
        self.assertIn("field: Alpha et al. 2020: Status repeated", found)

    def test_only_a_newline_ends_a_line(self):
        # str.splitlines() would also break at U+2028 and leave a stray line.
        en = (FIXTURES / "valid.en.md").read_text(encoding="utf-8")
        found = csr.check(csr.parse_registry(en.replace("author copy", "author\u2028copy"), "en"),
                          load("valid.fr.md"))
        self.assertEqual(found, [])

    def test_unknown_field_and_stray_line_are_reported(self):
        en = (FIXTURES / "valid.en.md").read_text(encoding="utf-8")
        bad = csr.parse_registry(en.replace("- **Does not support:**", "- **Does not suport:**")
                                 .replace("- **Establishes:**", "A stray line.\n- **Establishes:**"), "en")
        found = csr.check(bad, load("valid.fr.md"))
        self.assertIn("field: Alpha et al. 2020: unknown field 'Does not suport'", found)
        self.assertIn("field: Alpha et al. 2020: unexpected line 'A stray line.'", found)

    def test_domain_used_for_required(self):
        en = load("valid.en.md")
        self.assertEqual([(d.key, d.used_for) for d in en.domains],
                         [("energy-measurement", "Energy E"), ("statistics", "")])
        bare = (FIXTURES / "valid.en.md").read_text(encoding="utf-8").replace("*Used for:* Energy E\n", "")
        found = csr.check(csr.parse_registry(bare, "en"), load("valid.fr.md"))
        self.assertIn("domain: energy-measurement: Used for missing", found)
        self.assertNotIn("domain: statistics: Used for missing", found)  # no entry yet, the line is optional
        fr = (FIXTURES / "valid.fr.md").read_text(encoding="utf-8").replace("*Utilisé pour :* l'énergie E\n", "")
        self.assertIn("domain: energy-measurement: Utilisé pour missing (FR)",
                      csr.check(load("valid.en.md"), csr.parse_registry(fr, "fr")))

    def test_fr_domain_keeps_the_english_anchor(self):
        self.assertEqual([d.key for d in load("valid.fr.md").domains], ["energy-measurement", "statistics"])
        fr = (FIXTURES / "valid.fr.md").read_text(encoding="utf-8").replace('<a id="statistics"></a>\n', "")
        self.assertIn("mirror: statistics: domain anchor missing in FR",
                      csr.check(load("valid.en.md"), csr.parse_registry(fr, "fr")))

    def test_not_claimed_links_resolve(self):
        claims = load("valid.en.md").not_claimed
        self.assertEqual([c.title for c in claims], ["A general claim"])
        self.assertEqual(claims[0].body, "[Alpha et al. 2020](#alpha-et-al-2020) does not support a general claim.")
        self.assertEqual(load("valid.en.md").entries.keys(), load("valid.fr.md").entries.keys())  # the section holds no entry
        en = (FIXTURES / "valid.en.md").read_text(encoding="utf-8")
        found = csr.check(csr.parse_registry(en.replace("(#alpha-et-al-2020) does", "(#x) does"), "en"),
                          load("valid.fr.md"))
        self.assertIn("claim-key: x", found)
        self.assertIn("mirror: not-claimed: links differ", found)
        unlinked = en.replace("[Alpha et al. 2020](#alpha-et-al-2020) does", "Alpha does")
        self.assertIn("claim: A general claim: no entry link",
                      csr.check(csr.parse_registry(unlinked, "en"), load("valid.fr.md")))

    def test_a_registry_without_entries_is_not_vacuously_valid(self):
        empty = csr.parse_registry("# Scientific sources\n", "en")
        self.assertIn("registry: no entry found", csr.check(empty, load("valid.fr.md")))

    def test_two_headings_with_one_anchor_are_a_duplicate(self):
        # The page keys its entries by anchor, so "2018." and "2018" cannot both exist.
        en = (FIXTURES / "valid.en.md").read_text(encoding="utf-8")
        twin = en.replace("\n## Statistics", "\n### Alpha et al 2020\n\n## Statistics")
        self.assertIn("duplicate: alpha-et-al-2020", csr.check(csr.parse_registry(twin, "en"), load("valid.fr.md")))
        fr = (FIXTURES / "valid.fr.md").read_text(encoding="utf-8")
        twin_fr = fr.replace("\n## Statistiques", "\n### Alpha et al 2020\n\n## Statistiques")
        self.assertIn("duplicate: alpha-et-al-2020 (FR)", csr.check(load("valid.en.md"), csr.parse_registry(twin_fr, "fr")))
        # The same heading twice stays reported by its text, once.
        self.assertEqual([p for p in problems(en="duplicate-heading.en.md") if p.startswith("duplicate")],
                         ["duplicate: Alpha et al. 2020"])


class PassageTest(unittest.TestCase):
    def test_splits_on_sentence_ends_only(self):
        for text, n in [
            ("Power follows load (Eq. 3). It is linear (p. 9:8).", 2),
            ("Gu et al. 2008 find 1.5 W (table 2).", 1),
            ('It "cannot be confirmed" (section 4). "Another quote" (section 5).', 2),
            ("Une phrase (p.\u00a09). « Une citation\u00a0» (résumé).", 2),
            ("SCI = (O + M) per R. For the grid intensity it is another matter (p. 4).", 2),
            ("SCI = (O + M) par R. Pour l'intensité du réseau, c'est autre chose (p. 4).", 2),
            ("The idle draw is 1.5 W. The model is linear (p. 4).", 2),
            ("It is linear (fitted per host. Table 3) overall.", 1),
        ]:
            with self.subTest(text=text):
                self.assertEqual(len(csr.sentences(text)), n)

    def test_reads_every_admitted_form(self):
        for lang, forms in {
            "en": ["section 5.1, p. 9:8", "table 3", "abstract", "Theorem 1.2", 'under "Fleet-wide PUE"', "column `value`",
                   'row "Total generation"', "computed by `scripts/x.py` from columns `a` and `b`", "whole text",
                   "all parts read", "passage not located, checked 2026-12", "under review, 2026-12",
                   "relative overhead 0.591, section V-F",
                   "section V.A.2", "section V-F", "Appendix B", "table S4",
                   "section 4, abstract", "abstract; section 4", "computed from [the table](#x)",
                   "page 3", "pages 3-4", "Fig. 2", "fig. 2", "figs. 2 and 3", "under “Results”", "row “Total generation”"],
            "fr": ["section 5.1, p.\u00a09:8", "tableau 3", "résumé", "théorème 1.2", "sous «\u00a0Fleet-wide PUE\u00a0»",
                   "colonne `value`", "ligne «\u00a0Total generation\u00a0»", "calculé par `scripts/x.py`", "texte entier",
                   "toutes les parties lues", "passage non retrouvé, vérifié en 2026-12", "en cours de vérification, 2026-12",
                   "section 4, résumé", "calculé à partir de [ce tableau](#x)",
                   "page 3", "pages 3-4", "fig. 2", "pp.\u00a03-4"],
        }.items():
            for form in forms:
                with self.subTest(form=form):
                    self.assertEqual(len(csr.passages(f"A claim ({form}).", lang)), 1)

    def test_a_calculation_or_plain_words_are_no_passage(self):
        for lang, texts in {
            "en": ["Lift is P(A, B) / (P(A) P(B)).", "The mean is 1.56 (n = 526).", "No fit (R² 0.05).",
                   "Said early (Introduction).", "A claim (part of the total).", "A claim (table of contents).",
                   "A claim (rows of data).", "A claim (section heading).", "A claim (abstract syntax tree).",
                   "A claim (computed from n = 526).", "A claim (pages of results)."],
            "fr": ["Une affirmation (partie du total).", "Une affirmation (en résumé, rien).",
                   "Une affirmation (résumé des résultats).", "Une affirmation (calculé à partir de n = 526).",
                   "Une affirmation (calculé par nos soins)."],
        }.items():
            for text in texts:
                with self.subTest(text=text):
                    self.assertEqual(csr.passages(text, lang), [])


def reading(lang: str, old: str, new: str) -> list[str]:
    """check_reading on the valid fixtures, one replacement made in the `lang` one."""
    texts = {side: (FIXTURES / f"valid.{side}.md").read_text(encoding="utf-8") for side in ("en", "fr")}
    assert texts[lang].count(old) == 1, old  # a replacement that matches nothing would test nothing
    texts[lang] = texts[lang].replace(old, new)
    return csr.check_reading(csr.parse_registry(texts["en"], "en"), csr.parse_registry(texts["fr"], "fr"))


class ReadingTest(unittest.TestCase):
    def test_valid_fixtures_pass(self):
        self.assertEqual(csr.check_reading(load("valid.en.md"), load("valid.fr.md")), [])

    def test_partial_reading_needs_parts_read(self):
        self.assertEqual(reading("en", "- **Parts read:** the `value` column.\n", ""),
                         ["field: Dão, Zeta 2021: Parts read missing"])

    def test_empty_not_read_is_missing(self):
        self.assertEqual(reading("en", "- **Not read:** the other columns.", "- **Not read:**"),
                         ["field: Dão, Zeta 2021: Not read missing"])

    def test_french_problems_are_tagged_and_use_french_names(self):
        self.assertEqual(reading("fr", "- **Parties lues :** la colonne `value`.\n", ""),
                         ["field: Dão, Zeta 2021: Parties lues missing (FR)"])

    def test_full_text_forbids_parts_read(self):
        self.assertEqual(reading("en", "author copy, checked 2026-12.\n",
                                 "author copy, checked 2026-12.\n- **Parts read:** all of it.\n"),
                         ["field: Alpha et al. 2020: Parts read not allowed with full text"])

    def test_full_text_allows_not_read_in_both_languages(self):
        self.assertEqual(reading("en", "author copy, checked 2026-12.\n",
                                 "author copy, checked 2026-12.\n- **Not read:** the publisher version.\n"),
                         ["mirror: Alpha et al. 2020: Not read only in EN"])
        self.assertEqual(reading("fr", "copie des auteurs, vérifié en 2026-12.\n",
                                 "copie des auteurs, vérifié en 2026-12.\n- **Non lu :** la version de l'éditeur.\n"),
                         ["mirror: Alpha et al. 2020: Not read only in FR"])

    def test_empty_not_read_on_full_text_is_missing(self):
        self.assertEqual(reading("en", "author copy, checked 2026-12.\n",
                                 "author copy, checked 2026-12.\n- **Not read:**\n"),
                         ["field: Alpha et al. 2020: Not read missing", "mirror: Alpha et al. 2020: Not read only in EN"])
        self.assertEqual(reading("fr", "copie des auteurs, vérifié en 2026-12.\n",
                                 "copie des auteurs, vérifié en 2026-12.\n- **Non lu :**\n"),
                         ["field: Alpha et al. 2020: Non lu missing (FR)", "mirror: Alpha et al. 2020: Not read only in FR"])

    def test_parts_read_holds_no_link(self):
        for link in ["[the column](#x)", "https://example.org/data", "section 2 of 10.1145/3177754",
                     "doi:10.1145/3177754", "see DOI: 10.1145/3177754", "arXiv:2401.15985v2"]:
            with self.subTest(link=link):
                self.assertEqual(reading("en", "the `value` column.", link),
                                 ["field: Dão, Zeta 2021: Parts read holds a link"])

    def test_pages_and_versions_are_no_link(self):
        for text in ["pp. 10-14, section 10.1234.", "the arXiv v2 preprint.", "tables 1000/2000."]:
            with self.subTest(text=text):
                self.assertEqual(reading("en", "the `value` column.", text), [])

    def test_every_sentence_needs_a_passage(self):
        self.assertEqual(
            reading("en", "(section 2, p. 4).", "(section 2, p. 4). A second sentence that nobody can locate in it."),
            ["passage: Alpha et al. 2020: sentence 2 has no passage in an admitted form "
             "(see \"How to read an entry\"): 'A second sentence that nobody can locate'"])
        self.assertEqual(reading("fr", "à la source (section 2, p. 4).", "à la source."),
                         ["passage: Alpha et al. 2020: sentence 1 has no passage in an admitted form "
                          "(see \"How to read an entry\"): 'Une phrase fidèle à la source.' (FR)",
                          "mirror: Alpha et al. 2020: passages differ (EN 1, FR 0)"])

    def test_whole_text_needs_a_full_text_reading(self):
        self.assertEqual(reading("en", "(column `value`)", "(whole text)"),
                         ["passage: Dão, Zeta 2021: whole text needs a full text reading"])
        self.assertEqual(reading("fr", "(colonne `value`)", "(texte entier)"),
                         ["passage: Dão, Zeta 2021: whole text needs a full text reading (FR)"])
        self.assertEqual(reading("en", "(section 2, p. 4)", "(whole text)"), [])

    def test_both_languages_carry_the_same_number_of_passages(self):
        self.assertEqual(reading("en", "(column `value`)", "(column `value`) (table 1)"),
                         ["mirror: Dão, Zeta 2021: passages differ (EN 2, FR 1)"])


COR_HEAD_EN = ("\n## Corrections\n\nErrors found and corrected.\n\n"
               "| Date or version | What was published | What is corrected | Commit or version |\n|---|---|---|---|\n")
COR_HEAD_FR = ("\n## Corrections\n\nErreurs trouvées puis corrigées.\n\n"
               "| Date ou version | Ce qui était publié | Ce qui est corrigé | Commit ou version |\n|---|---|---|---|\n")
COR_ROW = "| 0.8.7 | A wrong figure | The right one, [Alpha et al. 2020](#alpha-et-al-2020) | `5aeb5124` |\n"
COR_ROW_FR = "| 0.8.7 | Un chiffre faux | Le bon, [Alpha et al. 2020](#alpha-et-al-2020) | `5aeb5124` |\n"


def corrections(en_rows: list[str], fr_rows: list[str]) -> tuple[csr.Registry, csr.Registry]:
    """The valid fixtures plus a Corrections table, in both languages."""
    en = (FIXTURES / "valid.en.md").read_text(encoding="utf-8") + COR_HEAD_EN + "".join(en_rows)
    fr = (FIXTURES / "valid.fr.md").read_text(encoding="utf-8") + COR_HEAD_FR + "".join(fr_rows)
    return csr.parse_registry(en, "en"), csr.parse_registry(fr, "fr")


class CorrectionsTest(unittest.TestCase):
    def test_valid_table_passes(self):
        en, fr = corrections([COR_ROW, COR_ROW], [COR_ROW_FR, COR_ROW_FR])
        self.assertEqual((en.corrections, fr.corrections), (2, 2))
        self.assertEqual(csr.check(en, fr), [])

    def test_row_needs_four_cells(self):
        three = "| 0.8.7 | A wrong figure | The right one |\n"
        five = "| 0.8.7 | A wrong figure | The right one | `5aeb5124` | extra |\n"
        en, fr = corrections([COR_ROW, three, five], [COR_ROW_FR, COR_ROW_FR, COR_ROW_FR])
        found = csr.check(en, fr)
        self.assertIn("corrections: row 2: 4 cells expected", found)
        self.assertIn("corrections: row 3: 4 cells expected", found)
        self.assertNotIn("corrections: row 1: 4 cells expected", found)
        en, fr = corrections([COR_ROW], [three])
        self.assertIn("corrections: row 1: 4 cells expected (FR)", csr.check(en, fr))

    def test_both_languages_carry_the_same_number_of_rows(self):
        en, fr = corrections([COR_ROW, COR_ROW], [COR_ROW_FR])
        self.assertIn("mirror: corrections: row count differs", csr.check(en, fr))
        en, fr = corrections([COR_ROW], [COR_ROW_FR])
        self.assertNotIn("mirror: corrections: row count differs", csr.check(en, fr))


FIG_EN = ("\n<a id=\"judgement-factors\"></a>\n\n## Figures\n\nIntro.\n\n"
          "| Shown | Machine | Ident | File | Term | Kind | Why | Rests on | Not supported by | CI |\n"
          "|---|---|---|---|---|---|---|---|---|---|\n")
FIG_FR = ("\n<a id=\"facteurs-de-jugement\"></a>\n\n## Chiffres\n\nIntro.\n\n"
          "| Valeur affichée | Valeur machine | Identifiant | Fichier | Terme | Nature | Pourquoi | Repose sur | Ne soutiennent pas | CI |\n"
          "|---|---|---|---|---|---|---|---|---|---|\n")
ROW_EN = "| ×/÷1.5 | {machine} | `{ident}` | `{file}` | E | {kind} | No source. | {on} | {no} | {ci} |\n"
ROW_FR = "| ×/÷1,5 | {machine} | `{ident}` | `{file}` | E | {kind} | Sans source. | {on} | {no} | {ci} |\n"


def figures(machine="1.5", ident="K", on="—", no="—", ci="checked", fr_machine=None, fr_rows=True,
            kind="judgement", fr_file="score/k.rs"):
    """The valid fixtures plus a Figures table of one row, in both languages."""
    en = (FIXTURES / "valid.en.md").read_text(encoding="utf-8") + FIG_EN + ROW_EN.format(
        machine=machine, ident=ident, file="score/k.rs", kind=kind, on=on, no=no, ci=ci)
    fr_ci = {"checked": "vérifié", "not checked by CI": "non vérifié par la CI"}.get(ci, ci)
    fr_kind = {"judgement": "jugement", "sourced": "sourcé"}[kind]
    fr = (FIXTURES / "valid.fr.md").read_text(encoding="utf-8") + FIG_FR + (ROW_FR.format(
        machine=machine if fr_machine is None else fr_machine, ident=ident, file=fr_file, kind=fr_kind,
        on=on, no=no, ci=fr_ci) if fr_rows else "")
    return csr.parse_registry(en, "en"), csr.parse_registry(fr, "fr")


class FigureTest(unittest.TestCase):
    # noinspection PyPep8Naming
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.rust("const K: f64 = 1.5;\n")

    # noinspection PyPep8Naming
    def tearDown(self):
        self.tmp.cleanup()

    def rust(self, source: str):
        path = self.root / "crates" / "sentinel-core" / "src" / "score" / "k.rs"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(source, encoding="utf-8")

    def check(self, **kw) -> list[str]:
        return csr.check(*figures(**kw), root=self.root)

    def test_figure_is_parsed(self):
        en, fr = figures(machine="4e-11 kWh/B", on="[Alpha et al. 2020](#alpha-et-al-2020)",
                         no="[Alpha et al. 2020](#alpha-et-al-2020), [Dão, Zeta 2021](#dão-zeta-2021)")
        self.assertEqual(en.figures, [csr.Figure(
            ident="K", shown="×/÷1.5", machine="4e-11", unit="kWh/B", file="score/k.rs", term="E",
            kind="judgement", why="No source.", rests_on=["Alpha et al. 2020"],
            not_supported_by=["Alpha et al. 2020", "Dão, Zeta 2021"], ci_checked=True)])
        self.assertEqual((fr.figures[0].kind, fr.figures[0].shown), ("judgement", "×/÷1,5"))

    def test_figure_value_matches_rust(self):
        self.assertEqual(self.check(machine="1.5"), [])
        self.assertIn("value: K: registry 2, code 1.5", self.check(machine="2"))

    def test_figure_arithmetic_literal(self):
        self.rust("const T: u64 = 10 * 1024;\n")
        self.assertEqual(self.check(ident="T", machine="10240"), [])

    def test_rust_value_forms(self):
        self.rust("pub const A: f64 = 0.000_000_000_059;\npub(crate) const B: u64 = 1_000;\n"
                  "pub const F: Factor = Factor {\n    low: 1.0,\n    high: 2.0,\n};\n"
                  "pub const S: Factor = Factor::symmetric(A);\npub const N: &str = \"x\";\n")
        value = lambda name: csr.rust_value(self.root, "score/k.rs", name)  # noqa: E731
        self.assertAlmostEqual(value("A"), 5.9e-11)
        self.assertEqual(value("B"), 1000)
        self.assertEqual(value("F"), (1.0, 2.0))
        self.assertAlmostEqual(value("S")[1], 5.9e-11)
        self.assertIsNone(value("N"))
        self.assertIsNone(value("ABSENT"))
        self.assertIsNone(csr.rust_value(self.root, "score/absent.rs", "A"))

    def test_several_constants_take_one_value_each(self):
        self.rust("const K: f64 = 1.5;\nconst F: Factor = Factor { low: 2.0, high: 1.0 };\n")
        self.assertEqual(self.check(ident="K`, `F", machine="1.5; (2, 1)"), [])
        self.assertIn("value: F: registry (1, 2), code (2, 1)", self.check(ident="K`, `F", machine="1.5; (1, 2)"))
        self.assertIn("value: K, F: machine '1.5' gives 1 value for 2 constants",
                      self.check(ident="K`, `F", machine="1.5"))

    def test_factor_symmetric_reads_a_literal_or_a_constant_of_the_file(self):
        self.rust("const K: f64 = 2.0;\nconst A: Factor = Factor::symmetric(K);\n"
                  "const B: Factor = Factor::symmetric(1.5);\nconst C: Factor = Factor::symmetric(C);\n"
                  "const D: Factor = Factor::symmetric(ABSENT);\n")
        value = lambda name: csr.rust_value(self.root, "score/k.rs", name)  # noqa: E731
        self.assertEqual((value("A"), value("B")), ((2.0, 2.0), (1.5, 1.5)))
        self.assertIsNone(value("C"))
        self.assertIsNone(value("D"))
        self.assertEqual(self.check(ident="K`, `A", machine="2; (2, 2)"), [])

    def test_factor_alias_reads_the_factor_it_names_one_level_deep(self):
        self.rust("const K: f64 = 2.0;\nconst F: Factor = Factor { low: 1.5, high: 3.5 };\n"
                  "const A: Factor = F;\nconst B: Factor = A;\nconst C: Factor = C;\nconst D: Factor = K;\n")
        value = lambda name: csr.rust_value(self.root, "score/k.rs", name)  # noqa: E731
        self.assertEqual(value("A"), (1.5, 3.5))
        self.assertIsNone(value("B"))
        self.assertIsNone(value("C"))
        self.assertIsNone(value("D"))

    def test_readable_row_must_be_marked_checked(self):
        self.assertIn("ci: K: readable, mark it 'checked'", self.check(ci="not checked by CI"))

    def test_sourced_row_must_rest_on_an_entry(self):
        self.assertIn("figure: K: sourced but rests on nothing", self.check(kind="sourced"))
        self.assertEqual(self.check(kind="sourced", on="[Alpha et al. 2020](#alpha-et-al-2020)"), [])

    def test_mirror_compares_the_file(self):
        self.assertIn("mirror: K: file differs", self.check(fr_file="score/other.rs"))

    def test_unreadable_form_must_be_marked(self):
        self.rust("fn pue(self) -> f64 { match self { Self::A => 1.15 } }\n")
        self.assertIn("ci: Provider::pue: not readable, mark it 'not checked by CI'",
                      self.check(ident="Provider::pue", machine="1.15"))
        self.assertEqual(self.check(ident="Provider::pue", machine="1.15", ci="not checked by CI"), [])

    def test_cited_key_must_exist(self):
        self.assertIn("figure-key: K: absent", self.check(on="[X](#absent)"))
        self.assertIn("figure-key: K: absent (FR)", self.check(no="[X](#absent)"))

    def test_no_grounds_with_not_supported_is_valid(self):
        self.assertEqual(self.check(no="[Alpha et al. 2020](#alpha-et-al-2020)"), [])

    def test_closed_cells_are_checked(self):
        en, fr = figures(ci="maybe")
        self.assertIn("figure: K: CI 'maybe' is not in the closed list", csr.check(en, fr))
        bad = csr.parse_registry((FIXTURES / "valid.en.md").read_text(encoding="utf-8") + FIG_EN
                                 + "| 1 | 1 | `K` | `score/k.rs` | energy | sourced | Why. | — | — | checked |\n", "en")
        self.assertIn("figure: K: Term 'energy' is not in the closed list", csr.check(bad, fr))

    def test_fr_figures_mirror_machine_values(self):
        self.assertIn("mirror: K: machine differs", self.check(fr_machine="1.6"))
        self.assertIn("mirror: K: missing in FR", self.check(fr_rows=False))

    def test_anchor_alias_is_not_a_stray_line(self):
        en = (FIXTURES / "valid.en.md").read_text(encoding="utf-8").replace(
            "\n## Statistics", '\n<a id="statistics-old"></a>\n## Statistics')
        self.assertEqual(csr.check(csr.parse_registry(en, "en"), load("valid.fr.md")), [])


class ReadLevelTest(unittest.TestCase):
    CASES = [
        ("en", "full text, author copy, checked 2026-12.", "full text"),
        ("en", "full text; the appendix too, checked 2026-12.", "full text"),
        ("en", "full text. The IEEE version was not read.", "full text"),
        ("en", "full text of version 1.1.0 on the GSF site, checked 2026-12.", "full text"),
        ("en", "some sections (p. 12), checked 2026-12.", "some sections"),
        ("en", "some sections: the PUE section (p. 7 and 8, figure 2), checked 2026-12.", "some sections"),
        ("en", "abstract only, through the HAL record, checked 2026-12.", "abstract only"),
        ("en", "page checked 2026-12.", "page checked"),
        ("en", "page checked in 2026-12.", "page checked"),
        ("en", "via X (v3), checked 2026-12.", "via"),
        ("en", "via `scripts/refresh-carbon-data.py`, checked 2026-12.", "via"),
        ("fr", "texte intégral de la v2 arXiv, vérifié en 2026-12.", "full text"),
        ("fr", "quelques sections : section 2 et figure 1, vérifié en 2026-12.", "some sections"),
        ("fr", "résumé seulement, par la notice HAL, vérifié en 2026-12.", "abstract only"),
        ("fr", "page consultée en 2026-12.", "page checked"),
        ("fr", "via le client de `score/electricity_maps/`, vérifié en 2026-12.", "via"),
        # Not a level: an unknown word, a level cut short or run on, a source missing after "via".
        ("en", "skimmed", ""),
        ("en", "abstract, introduction, section 6 and figure 9, checked 2026-12.", ""),
        ("en", "full textual reading", ""),
        ("en", "via", ""),
        ("en", "via , checked 2026-12.", ""),
        ("en", "texte intégral, vérifié en 2026-12.", ""),
        ("fr", "résumé seul, vérifié en 2026-12.", ""),
        ("fr", "full text, checked 2026-12.", ""),
    ]

    def test_cases(self):
        for lang, line, level in self.CASES:
            with self.subTest(line=line):
                self.assertEqual(csr.read_level(line, lang), level)


class MainTest(unittest.TestCase):
    @staticmethod
    def run_main(en: str, fr: str) -> tuple[int, str]:
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "docs" / "FR").mkdir(parents=True)
            (Path(tmp) / "docs" / "SOURCES.md").write_text((FIXTURES / en).read_text(encoding="utf-8"), encoding="utf-8")
            (Path(tmp) / "docs" / "FR" / "SOURCES-FR.md").write_text((FIXTURES / fr).read_text(encoding="utf-8"), encoding="utf-8")
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                code = csr.main(tmp)
        return code, out.getvalue()

    def test_zero_when_valid(self):
        code, out = self.run_main("valid.en.md", "valid.fr.md")
        self.assertEqual(code, 0)
        self.assertIn("2 entries", out)

    def test_one_and_the_lines_when_broken(self):
        code, out = self.run_main("valid.en.md", "missing-key.fr.md")
        self.assertEqual(code, 1)
        self.assertIn("mirror: Dão, Zeta 2021: missing in FR\n", out)

    def test_one_when_a_registry_is_missing(self):
        with tempfile.TemporaryDirectory() as tmp, contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(csr.main(tmp), 1)


if __name__ == "__main__":
    unittest.main()
