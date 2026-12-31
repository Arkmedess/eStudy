#!/usr/bin/env python3
"""Monta as notas de uma versão a partir do CHANGELOG.md."""

import re
import sys
from pathlib import Path

REPO = "https://github.com/Arkmedess/eStudy"
INSTALL = """## Instalar

No Linux, de 64 ou de 32 bits:

```bash
curl -fsSL {repo}/releases/latest/download/install.sh | sh
```

Quem já instalou assim atualiza pelo próprio app, em Ajustes › Seus dados.

No Android 7.0 em diante, baixe o APK no celular e abra: [64 bits, a maioria dos aparelhos]({repo}/releases/latest/download/estudy-android-arm64-v8a.apk) ou [32 bits, aparelhos antigos]({repo}/releases/latest/download/estudy-android-armeabi-v7a.apk)."""


def section(changelog: str, version: str) -> str:
    """Devolve o texto de uma versão, sem o título; falha se ela não existir."""
    pattern = rf"^## \[{re.escape(version)}\][^\n]*\n(.*?)(?=^## \[|^\[[^\]]+\]: |\Z)"
    found = re.search(pattern, changelog, re.MULTILINE | re.DOTALL)
    if found is None or not found.group(1).strip():
        raise ValueError(f"o CHANGELOG.md não tem a versão {version}")
    return found.group(1).strip()


def notes(changelog: str, version: str) -> str:
    """Notas completas: instalação, mudanças e comparação com a versão anterior."""
    parts = [INSTALL.format(repo=REPO), "## O que mudou", section(changelog, version)]
    link = re.search(rf"^\[{re.escape(version)}\]: (\S+)$", changelog, re.MULTILINE)
    if link:
        parts.append(f"**Full Changelog**: {link.group(1)}")
    return "\n\n".join(parts) + "\n"


def main() -> int:
    """Escreve as notas da versão pedida na saída padrão."""
    if len(sys.argv) != 2:
        print("uso: release_notes.py VERSAO", file=sys.stderr)
        return 2
    changelog = Path(__file__).resolve().parent.parent / "CHANGELOG.md"
    try:
        sys.stdout.write(notes(changelog.read_text(encoding="utf-8"), sys.argv[1].removeprefix("v")))
    except ValueError as problem:
        print(problem, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
