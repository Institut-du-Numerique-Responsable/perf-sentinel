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
        self.assertEqual(en.entries["Dão, Zeta 2021"].read_level, "via `scripts/refresh-fixture.py`")
        self.assertEqual(en.figures, [])

    def test_french_field_names(self):
        alpha = load("valid.fr.md").entries["Alpha et al. 2020"]
        self.assertEqual(alpha.status, "revue à comité de lecture")
        self.assertEqual(alpha.read_level, "texte intégral")
        self.assertTrue(alpha.establishes.startswith("Une phrase"))
        self.assertTrue(alpha.used_for.startswith("`K_E_FIXTURE`"))
        self.assertEqual(alpha.does_not_support, "une affirmation générale.")


class CheckTest(unittest.TestCase):
    def test_valid_fixture_passes(self):
        self.assertEqual(problems(), [])

    def test_unknown_status_is_reported(self):
        self.assertIn("status: Alpha et al. 2020: 'peer reviewed' is not in the closed list",
                      problems(en="unknown-status.en.md"))

    def test_missing_field_is_reported(self):
        self.assertIn("field: Alpha et al. 2020: Establishes missing",
                      problems(en="missing-establishes.en.md"))

    def test_duplicate_heading_is_reported(self):
        self.assertIn("duplicate: Alpha et al. 2020", problems(en="duplicate-heading.en.md"))

    def test_read_level_must_be_closed(self):
        self.assertIn("read: Alpha et al. 2020: 'skimmed' is not a read level",
                      problems(en="unknown-read-level.en.md"))

    def test_fr_mirror_has_same_keys(self):
        found = problems(fr="missing-key.fr.md")
        self.assertIn("mirror: Dão, Zeta 2021 missing in FR", found)
        self.assertIn("mirror: Dão, Zeta 2022 missing in EN", found)

    def test_french_problems_are_tagged_and_use_french_names(self):
        fr = (FIXTURES / "valid.fr.md").read_text(encoding="utf-8")
        broken = csr.parse_registry(fr.replace("- **Établit :** Une phrase fidèle à la source.\n", "")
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
        self.assertIn("mirror: Alpha et al. 2020 status differs between EN and FR", found)
        self.assertIn("mirror: Alpha et al. 2020 read level differs between EN and FR", found)

    def test_unknown_field_and_stray_line_are_reported(self):
        en = (FIXTURES / "valid.en.md").read_text(encoding="utf-8")
        bad = csr.parse_registry(en.replace("- **Does not support:**", "- **Does not suport:**")
                                 .replace("- **Establishes:**", "A stray line.\n- **Establishes:**"), "en")
        found = csr.check(bad, load("valid.fr.md"))
        self.assertIn("field: Alpha et al. 2020: unknown field 'Does not suport'", found)
        self.assertIn("field: Alpha et al. 2020: unexpected line 'A stray line.'", found)

    def test_a_registry_without_entries_is_not_vacuously_valid(self):
        empty = csr.parse_registry("# Scientific sources\n", "en")
        self.assertIn("registry: no entry found", csr.check(empty, load("valid.fr.md")))


class MainTest(unittest.TestCase):
    def run_main(self, en: str, fr: str) -> tuple[int, str]:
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
        self.assertIn("mirror: Dão, Zeta 2021 missing in FR\n", out)

    def test_one_when_a_registry_is_missing(self):
        with tempfile.TemporaryDirectory() as tmp, contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(csr.main(tmp), 1)


if __name__ == "__main__":
    unittest.main()
