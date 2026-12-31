#!/usr/bin/env python3
"""Roda os roteiros de uso (`scripts/flows/*.json`) no app real, sem abrir janela.

Uso: python3 scripts/run_flows.py [roteiro.json | pasta] [--saida PASTA] [--quiet]
Sai com 1 se algum passo falhar, se o app registrar um problema ou se o banco terminar com defeito.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import tempfile
from collections.abc import Callable
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent
FLOWS = REPO_ROOT / "scripts" / "flows"
TIMEOUT_S = 600
Runner = Callable[..., "subprocess.CompletedProcess[str]"]


def run(spec: Path, out: Path, runner: Runner = subprocess.run) -> dict[str, dict[str, Any]]:
    """Compila se preciso, roda e devolve um relatório por roteiro. `RuntimeError` se não rodar."""
    out.mkdir(parents=True, exist_ok=True)
    proc = runner(
        [
            "cargo", "test", "-q", "-p", "estudy-desktop", "--bin", "estudy-desktop",
            "--", "--ignored", "--exact", "flow::run_from_env",
        ],
        cwd=str(REPO_ROOT),
        env={**os.environ, "ESTUDY_FLOW_SPEC": str(spec), "ESTUDY_FLOW_OUT": str(out)},
        capture_output=True,
        text=True,
        timeout=TIMEOUT_S,
        check=False,
    )
    names = [file.stem for file in sorted(spec.glob("*.json"))] if spec.is_dir() else [spec.stem]
    if proc.returncode != 0 or not names:
        detail = (proc.stdout + proc.stderr)[-3000:] or "nenhum roteiro encontrado"
        raise RuntimeError(f"o robô não rodou:\n{detail}")
    reports = {}
    for name in names:
        reports[name] = json.loads((out / name / "report.json").read_text(encoding="utf-8"))
    return reports


def as_text(name: str, report: dict[str, Any], details: bool = False) -> str:
    """Uma linha por roteiro; com `details`, também os passos."""
    lines = [f"[{'OK' if report['ok'] else 'FALHA'}] {name}: {len(report['steps'])} passos"]
    for step in report["steps"]:
        if details or not step["ok"]:
            mark = "ok" if step["ok"] else "FALHOU"
            lines.append(f"  {step['index']}. {step['action']} {mark}: {step['detail']}")
            lines += [f"     registro: {line}" for line in step.get("logs", [])]
    if details or not report["ok"]:
        lines.append(f"  banco: {report['database']}")
        lines.append(f"  registro completo: {report['log']}")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description="Roda os roteiros de uso do eStudy.")
    parser.add_argument("roteiro", nargs="?", type=Path, default=FLOWS)
    parser.add_argument("--saida", type=Path)
    parser.add_argument("--quiet", action="store_true", help="mostra só as falhas e o total")
    args = parser.parse_args()
    out = args.saida or Path(tempfile.mkdtemp(prefix="estudy-roteiros-"))
    try:
        reports = run(args.roteiro.resolve(), out.resolve())
    except (RuntimeError, OSError, subprocess.TimeoutExpired) as error:
        print(error, file=sys.stderr)
        return 1
    failed = [name for name, report in reports.items() if not report["ok"]]
    for name, report in reports.items():
        if not args.quiet or name in failed:
            print(as_text(name, report))
    print(f"{len(reports) - len(failed)} de {len(reports)} roteiros aprovados. Capturas: {out}")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
