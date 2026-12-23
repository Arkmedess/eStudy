#!/usr/bin/env python3
"""Servidor MCP (stdio JSON-RPC) para capturar screenshots reais da UI do eStudy."""

from __future__ import annotations

import base64
import json
import struct
import subprocess
import sys
import tempfile
from collections.abc import Callable
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent
DEBUG_BINARY = REPO_ROOT / "target" / "debug" / "estudy-desktop"

ROUTES = [
    "home",
    "projects",
    "habits",
    "second-brain",
    "calendar",
    "studies",
    "bookshelf",
    "finance",
    "focus",
    "garden",
    "achievements",
    "shop",
    "settings",
]
THEMES = ["oliva", "menta", "cyber", "amber", "sakura"]
MODES = ["light", "dark"]
SUBVIEWS = [
    "week", "calendar", "kanban", "list", "task-modal", "day-peek", "note-modal",
    "today-drawer", "focus-drawer", "palette", "focus-running", "flashcards",
    "errors", "analytics",
]
# `None` = tela cheia no monitor atual.
PRESETS: dict[str, tuple[int, int] | None] = {
    "meia-tela": (960, 1080),
    "notebook-hd": (1366, 768),
    "notebook-wxga": (1440, 900),
    "notebook-escalado": (1536, 864),
    "desktop-fhd": (1920, 1080),
    "desktop-qhd": (2560, 1440),
    "fullscreen": None,
}
BUILD_TIMEOUT_S = 600
Runner = Callable[..., "subprocess.CompletedProcess[str]"]


def _send_response(payload: dict[str, Any]) -> None:
    sys.stdout.write(json.dumps(payload, ensure_ascii=False) + "\n")
    sys.stdout.flush()


def _error_response(req_id: Any, code: int, message: str) -> dict[str, Any]:
    return {
        "jsonrpc": "2.0",
        "id": req_id,
        "error": {"code": code, "message": message},
    }


def _error(message: str) -> dict[str, Any]:
    return {"isError": True, "content": [{"type": "text", "text": message}]}


def _invalid_argument(args: dict[str, Any]) -> str | None:
    for key, default, options in (
        ("route", "home", ROUTES),
        ("theme", "oliva", THEMES),
        ("mode", "light", MODES),
        ("subview", None, SUBVIEWS),
        ("preset", None, PRESETS),
    ):
        value = args.get(key, default)
        if value is not None and value not in options:
            return f"Valor inválido em '{key}': '{value}'. Opções: {', '.join(options)}"
    return None


def _build(run: Runner) -> str | None:
    """Recompila antes de capturar; sem mudanças, o cargo termina em cerca de um segundo."""
    proc = run(
        ["cargo", "build", "-q", "-p", "estudy-desktop"],
        cwd=str(REPO_ROOT),
        capture_output=True,
        text=True,
        timeout=BUILD_TIMEOUT_S,
        check=False,
    )
    return None if proc.returncode == 0 else f"Falha ao compilar:\n{proc.stderr[-4000:]}"


def _shoot(args: dict[str, Any], run: Runner) -> dict[str, Any]:
    route = args.get("route", "home")
    theme = args.get("theme", "oliva")
    mode = args.get("mode", "light")
    sidebar = args.get("sidebar", "closed")
    subview = args.get("subview")
    preset = args.get("preset")
    size = PRESETS[preset] if preset else (args.get("width", 1366), args.get("height", 768))
    label = "fullscreen" if size is None else f"{int(size[0])}x{int(size[1])}"

    out_dir = Path(tempfile.gettempdir()) / "estudy-mcp-screenshots"
    out_dir.mkdir(parents=True, exist_ok=True)
    out_path = out_dir / f"{route}_{subview or 'base'}_{theme}_{mode}_{sidebar}_{label}.png"
    out_path.unlink(missing_ok=True)

    cmd = [str(DEBUG_BINARY), "--screenshot", str(out_path), "--route", route]
    cmd += ["--theme", theme, "--mode", mode, "--sidebar", sidebar]
    cmd += ["--fullscreen"] if size is None else ["--size", label]
    if subview:
        cmd += ["--subview", subview]

    proc = run(cmd, cwd=str(REPO_ROOT), capture_output=True, text=True, timeout=60, check=False)
    if proc.returncode != 0 or not out_path.exists():
        detail = proc.stderr.strip() or proc.stdout.strip() or f"exit code {proc.returncode}"
        return _error(f"Falha ao capturar screenshot: {detail}")

    png = out_path.read_bytes()
    real_width, real_height = struct.unpack(">II", png[16:24])
    summary = (
        f"{preset or label}: {out_path} (route={route}, theme={theme}, mode={mode}, "
        f"tamanho real={real_width}x{real_height})"
    )
    image = {"type": "image", "data": base64.b64encode(png).decode("ascii"), "mimeType": "image/png"}
    return {"content": [{"type": "text", "text": summary}, image]}


def capture(args: dict[str, Any], run: Runner = subprocess.run) -> dict[str, Any]:
    """Captura uma tela em um tamanho (preset ou largura e altura)."""
    problem = _invalid_argument(args) or _build(run)
    return _error(problem) if problem else _shoot(args, run)


def capture_responsive(args: dict[str, Any], run: Runner = subprocess.run) -> dict[str, Any]:
    """Captura a mesma tela em todos os presets de notebook, PC e tela cheia."""
    problem = _invalid_argument(args) or _build(run)
    if problem:
        return _error(problem)

    content: list[dict[str, Any]] = []
    failed = False
    for preset in PRESETS:
        result = _shoot({**args, "preset": preset}, run)
        failed = failed or result.get("isError", False)
        content.extend(result["content"])
    return {"isError": failed, "content": content}


def _handle_tools_list() -> dict[str, Any]:
    screen = {
        "route": {"type": "string", "enum": ROUTES, "default": "home"},
        "theme": {"type": "string", "enum": THEMES, "default": "oliva"},
        "mode": {"type": "string", "enum": MODES, "default": "light"},
        "sidebar": {"type": "string", "enum": ["open", "closed"], "default": "closed"},
        "subview": {"type": "string", "enum": SUBVIEWS},
    }
    size = {
        "preset": {"type": "string", "enum": list(PRESETS)},
        "width": {"type": "integer", "default": 1366, "minimum": 320},
        "height": {"type": "integer", "default": 768, "minimum": 240},
    }
    return {
        "tools": [
            {
                "name": "capture_ui_screenshot",
                "description": "Compila e renderiza uma tela real do eStudy e retorna o PNG.",
                "inputSchema": {"type": "object", "properties": {**screen, **size}},
            },
            {
                "name": "capture_ui_responsive",
                "description": (
                    "Captura uma tela em todos os tamanhos de notebook, PC e tela cheia, "
                    "para revisar responsividade."
                ),
                "inputSchema": {"type": "object", "properties": screen},
            },
        ]
    }


def main() -> int:
    for raw_line in sys.stdin:
        line = raw_line.strip()
        if not line:
            continue
        try:
            req = json.loads(line)
        except json.JSONDecodeError as exc:
            _send_response(_error_response(None, -32700, f"JSON inválido: {exc}"))
            continue

        req_id = req.get("id")
        method = req.get("method", "")
        params = req.get("params") or {}

        if method == "notifications/initialized":
            continue

        if method == "initialize":
            _send_response(
                {
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "result": {
                        "protocolVersion": "2024-11-05",
                        "capabilities": {"tools": {}},
                        "serverInfo": {"name": "estudy-ui", "version": "0.1.0"},
                    },
                }
            )
        elif method == "tools/list":
            _send_response({"jsonrpc": "2.0", "id": req_id, "result": _handle_tools_list()})
        elif method == "tools/call":
            name = params.get("name")
            args = params.get("arguments") or {}
            if name == "capture_ui_screenshot":
                result = capture(args)
            elif name == "capture_ui_responsive":
                result = capture_responsive(args)
            else:
                _send_response(_error_response(req_id, -32601, f"Tool desconhecida: {name}"))
                continue
            _send_response({"jsonrpc": "2.0", "id": req_id, "result": result})
        else:
            if req_id is not None:
                _send_response(_error_response(req_id, -32601, f"Método não suportado: {method}"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
