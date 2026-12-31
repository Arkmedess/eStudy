"""Testes do resumo do registro."""

from __future__ import annotations

import json
import tempfile
import unittest
from pathlib import Path

import app_logs


def _line(level: str, target: str, when: str, **fields: object) -> str:
    return json.dumps(
        {"timestamp": when, "level": level, "target": target, "fields": fields}, ensure_ascii=False
    )


class AppLogsTests(unittest.TestCase):
    def setUp(self) -> None:
        holder = tempfile.TemporaryDirectory()
        self.addCleanup(holder.cleanup)
        self.folder = Path(holder.name)

    def _write(self, day: str, *lines: str) -> None:
        (self.folder / f"estudy.log.{day}").write_text("\n".join(lines), encoding="utf-8")

    def test_same_failure_is_grouped_and_the_app_comes_before_libraries(self) -> None:
        self._write(
            "2026-12-30",
            _line("WARN", "wgpu_hal", "2026-12-30T10:00:00Z", message="extensão"),
            _line("INFO", "estudy.desktop", "2026-12-30T10:00:01Z", message="aberto",
                  service_version="0.13.0", boot_ms=20),
            _line("ERROR", "estudy.desktop", "2026-12-30T10:00:02Z", message="não gravado 1"),
            "linha cortada {",
        )
        self._write(
            "2026-12-31",
            _line("ERROR", "estudy.desktop", "2026-12-31T10:00:00Z", message="não gravado 22"),
        )
        summary = app_logs.report(days=2, folder=self.folder)
        first = summary["problemas"][0]
        self.assertEqual((first["vezes"], first["origem"]), (2, "estudy.desktop"))
        self.assertEqual(first["primeira"], "2026-12-30T10:00:02")
        self.assertEqual(first["ultima"], "2026-12-31T10:00:00")
        self.assertEqual(summary["aberturas"], 1)
        self.assertEqual(len(summary["problemas"]), 2)

    def test_reads_only_the_newest_days(self) -> None:
        for day in ("2026-12-29", "2026-12-30"):
            self._write(day, _line("ERROR", "estudy.desktop", f"{day}T10:00:00Z", message=day))
        summary = app_logs.report(days=1, folder=self.folder)
        self.assertEqual([item["exemplo"] for item in summary["problemas"]], ["2026-12-30"])

    def test_home_folder_does_not_leak(self) -> None:
        self._write(
            "2026-12-31",
            _line("ERROR", "estudy.desktop", "2026-12-31T10:00:00Z", message="falha",
                  error=f"{Path.home()}/dados"),
        )
        text = app_logs.as_text(app_logs.report(folder=self.folder))
        self.assertIn("~/dados", text)
        self.assertNotIn(str(Path.home()), text)


if __name__ == "__main__":
    unittest.main()
