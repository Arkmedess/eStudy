#!/usr/bin/env python3
"""Resume o registro do eStudy: aberturas, falhas agrupadas e as últimas linhas.

Uso: python3 scripts/app_logs.py [--dias 3] [--nivel WARN] [--pasta PASTA] [--json]
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
from collections.abc import Iterable
from pathlib import Path
from typing import Any

LEVELS = ["DEBUG", "INFO", "WARN", "ERROR"]
RECENT_LINES = 15
# Endereços e códigos mudam a cada vez; sem eles, a mesma falha se agrupa.
CHANGING = re.compile(r"[0-9a-f]{8}-[0-9a-f-]{27}|0x[0-9a-f]+|\d+")


def default_folder() -> Path:
    """Pasta do registro de quem usa o app neste computador."""
    cache = os.environ.get("XDG_CACHE_HOME") or str(Path.home() / ".cache")
    return Path(cache) / "estudy" / "logs"


def read_entries(folder: Path, days: int) -> list[dict[str, Any]]:
    """Linhas dos `days` arquivos mais recentes, da mais antiga para a mais nova."""
    files = sorted(folder.glob("estudy.log.*"))[-days:]
    entries = []
    for file in files:
        for line in file.read_text(encoding="utf-8", errors="replace").splitlines():
            try:
                entry = json.loads(line)
            except json.JSONDecodeError:
                continue
            if isinstance(entry, dict) and isinstance(entry.get("fields"), dict):
                entries.append(entry)
    return entries


def describe(entry: dict[str, Any]) -> str:
    """Mensagem com os campos, sem a pasta pessoal."""
    fields = entry["fields"]
    details = [
        f"{name}={value}"
        for name, value in fields.items()
        if name != "message" and not name.startswith("log.")
    ]
    text = str(fields.get("message", ""))
    if details:
        text += f" ({', '.join(details)})"
    return text.replace(str(Path.home()), "~")


def summarize(entries: Iterable[dict[str, Any]], level: str) -> dict[str, Any]:
    """Junta as falhas iguais e separa as aberturas do app."""
    wanted = LEVELS[LEVELS.index(level) :]
    opened: list[dict[str, Any]] = []
    groups: dict[tuple[str, str, str], dict[str, Any]] = {}
    recent: list[str] = []
    for entry in entries:
        when = str(entry.get("timestamp", ""))[:19]
        fields = entry["fields"]
        if "service_version" in fields:
            opened.append(
                {"quando": when, "versao": fields["service_version"], "ms": fields.get("boot_ms")}
            )
        if str(entry.get("target", "")).startswith("estudy"):
            recent.append(f"{when} {entry.get('level')} {describe(entry)}")
        if entry.get("level") not in wanted:
            continue
        text = describe(entry)
        key = (entry["level"], str(entry.get("target", "")), CHANGING.sub("#", text))
        group = groups.setdefault(
            key,
            {"nivel": key[0], "origem": key[1], "vezes": 0, "primeira": when, "exemplo": text},
        )
        group["vezes"] += 1
        group["ultima"] = when
    # Do app antes das bibliotecas; erro antes de aviso; o mais repetido primeiro.
    problems = sorted(
        groups.values(),
        key=lambda g: (
            not g["origem"].startswith("estudy"),
            -LEVELS.index(g["nivel"]),
            -g["vezes"],
        ),
    )
    return {
        "aberturas": len(opened),
        "ultima_abertura": opened[-1] if opened else None,
        "problemas": problems,
        "ultimas_linhas": recent[-RECENT_LINES:],
    }


def as_text(summary: dict[str, Any]) -> str:
    """O resumo em linhas curtas; as horas são UTC, como no arquivo."""
    last = summary["ultima_abertura"]
    lines = [f"Aberturas: {summary['aberturas']}"]
    if last:
        lines[0] += f"; a última em {last['quando']} UTC, versão {last['versao']}, {last['ms']} ms"
    lines.append("" if summary["problemas"] else "Nenhum problema registrado.")
    for item in summary["problemas"]:
        lines.append(f"{item['vezes']}x {item['nivel']} [{item['origem']}] {item['exemplo']}")
        lines.append(f"    de {item['primeira']} a {item['ultima']}")
    lines += ["", "Últimas linhas do app:", *summary["ultimas_linhas"]]
    return "\n".join(lines)


def report(days: int = 3, level: str = "WARN", folder: Path | None = None) -> dict[str, Any]:
    """Lê a pasta e resume; levanta `FileNotFoundError` se ela não existir."""
    place = folder or default_folder()
    if not place.is_dir():
        raise FileNotFoundError(f"pasta de registro não encontrada: {place}")
    return summarize(read_entries(place, max(days, 1)), level)


def main() -> int:
    parser = argparse.ArgumentParser(description="Resume o registro do eStudy.")
    parser.add_argument("--dias", type=int, default=3)
    parser.add_argument("--nivel", choices=LEVELS, default="WARN")
    parser.add_argument("--pasta", type=Path)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    try:
        summary = report(args.dias, args.nivel, args.pasta)
    except FileNotFoundError as error:
        print(error, file=sys.stderr)
        return 1
    print(json.dumps(summary, ensure_ascii=False, indent=2) if args.json else as_text(summary))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
