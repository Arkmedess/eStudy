"""Testes da reunião de licenças."""

import tempfile
import unittest
from pathlib import Path

import third_party_licenses as licenses


def package(name: str, source: str | None, folder: Path) -> dict:
    """Pacote no formato do `cargo metadata`."""
    home = folder / name
    home.mkdir()
    (home / "LICENSE").write_text("Texto MIT", encoding="utf-8")
    return {
        "id": name,
        "name": name,
        "version": "1.0.0",
        "source": source,
        "license": "MIT",
        "manifest_path": str(home / "Cargo.toml"),
    }


class ThirdPartyLicensesTest(unittest.TestCase):
    """Só entra o que vai dentro do programa."""

    def test_only_shipped_libraries_are_listed_and_equal_texts_are_grouped(self) -> None:
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            packages = [
                package("app", None, folder),
                package("usada", "registry", folder),
                package("indireta", "registry", folder),
                package("copiada", None, folder),
                package("de-teste", "registry", folder),
            ]
            dep = lambda name, kind: {"pkg": name, "dep_kinds": [{"kind": kind}]}  # noqa: E731
            nodes = [
                {"id": "app", "deps": [dep("usada", None), dep("copiada", None), dep("de-teste", "dev")]},
                {"id": "usada", "deps": [dep("indireta", None)]},
                {"id": "indireta", "deps": []},
                {"id": "copiada", "deps": []},
                {"id": "de-teste", "deps": []},
            ]
            metadata = {
                "packages": packages,
                "resolve": {"nodes": nodes},
                "workspace_members": ["app"],
            }
            found = licenses.shipped(metadata, ("app",))
            self.assertEqual([item["name"] for item in found], ["copiada", "indireta", "usada"])
            text = licenses.report(found)
            self.assertEqual(text.count("Texto MIT"), 1)
            self.assertIn("SIL OPEN FONT LICENSE", text)


if __name__ == "__main__":
    unittest.main()
