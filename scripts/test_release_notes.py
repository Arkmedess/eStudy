"""Testes das notas de versão."""

import unittest

import release_notes

CHANGELOG = """# Histórico

## [Unreleased]

## [0.2.0] - 2026-12-24

### Adicionado

- Novidade.

## [0.1.0] - 2026-12-01

- Começo.

[Unreleased]: https://exemplo/compare/v0.2.0...HEAD
[0.2.0]: https://exemplo/compare/v0.1.0...v0.2.0
"""


class ReleaseNotesTest(unittest.TestCase):
    """O texto publicado é só o da versão pedida."""

    def test_only_the_asked_version_is_published(self) -> None:
        text = release_notes.notes(CHANGELOG, "0.2.0")
        self.assertIn("- Novidade.", text)
        self.assertNotIn("Começo", text)
        self.assertTrue(text.endswith("compare/v0.1.0...v0.2.0\n"))

    def test_the_last_section_stops_before_the_links(self) -> None:
        self.assertEqual(release_notes.section(CHANGELOG, "0.1.0"), "- Começo.")

    def test_a_missing_or_empty_version_stops_the_release(self) -> None:
        for version in ("0.3.0", "Unreleased"):
            with self.assertRaises(ValueError):
                release_notes.section(CHANGELOG, version)


if __name__ == "__main__":
    unittest.main()
