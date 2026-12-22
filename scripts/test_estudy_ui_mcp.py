"""Testes do servidor MCP de capturas, sem abrir janela nem compilar."""

from __future__ import annotations

import struct
import subprocess
import unittest
from pathlib import Path

import estudy_ui_mcp as mcp


def _png(width: int, height: int) -> bytes:
    return b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR" + struct.pack(">II", width, height)


class CaptureTests(unittest.TestCase):
    def setUp(self) -> None:
        self.commands: list[list[str]] = []

    def _run(self, cmd: list[str], **_: object) -> subprocess.CompletedProcess[str]:
        self.commands.append(cmd)
        if "--screenshot" in cmd:
            Path(cmd[cmd.index("--screenshot") + 1]).write_bytes(_png(1366, 768))
        return subprocess.CompletedProcess(cmd, 0, "", "")

    def test_builds_before_capturing_so_the_image_is_never_stale(self) -> None:
        result = mcp.capture({"route": "home"}, run=self._run)
        self.assertFalse(result.get("isError", False))
        self.assertEqual(self.commands[0][:2], ["cargo", "build"])
        self.assertIn("--screenshot", self.commands[1])

    def test_rejects_unknown_subview_and_preset(self) -> None:
        for args in ({"subview": "nao-existe"}, {"preset": "nao-existe"}):
            with self.subTest(args=args):
                self.assertTrue(mcp.capture(args, run=self._run)["isError"])
        self.assertEqual(len(self.commands), 0)

    def test_fullscreen_preset_passes_flag_and_reports_real_size(self) -> None:
        result = mcp.capture({"preset": "fullscreen"}, run=self._run)
        self.assertIn("--fullscreen", self.commands[-1])
        self.assertIn("1366x768", result["content"][0]["text"])

    def test_responsive_capture_builds_once_and_returns_one_image_per_preset(self) -> None:
        result = mcp.capture_responsive({"route": "focus"}, run=self._run)
        images = [item for item in result["content"] if item["type"] == "image"]
        self.assertEqual(len(images), len(mcp.PRESETS))
        self.assertEqual(sum(cmd[:2] == ["cargo", "build"] for cmd in self.commands), 1)


if __name__ == "__main__":
    unittest.main()
