#!/usr/bin/env python3
"""Reprova um programa compilado que leve os dados de exemplo do desenvolvimento.

Uso: python3 scripts/check_no_samples.py target/release/estudy-desktop
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LITERAL = re.compile(r'"((?:[^"\\]|\\.)*)"')
# Textos curtos aparecem no programa por acaso.
MIN_LENGTH = 14


def sample_texts(sources: dict[str, str]) -> set[str]:
    """Textos que só existem nos arquivos `samples.rs`."""
    samples, others = set(), []
    for path, code in sources.items():
        if Path(path).name == "samples.rs":
            samples.update(LITERAL.findall(code))
        else:
            others.append(code)
    rest = "\n".join(others)
    return {
        text
        for text in samples
        if len(text) >= MIN_LENGTH
        and " " in text
        and not set(text) & set("\\{}")
        and text not in rest
    }


def found_in(binary: bytes, texts: set[str]) -> list[str]:
    """Quais dos textos estão no programa."""
    return sorted(text for text in texts if text.encode() in binary)


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    files = [path for folder in ("apps", "crates") for path in (ROOT / folder).rglob("*.rs")]
    texts = sample_texts({str(path): path.read_text(encoding="utf-8") for path in files})
    if not texts:
        print("ERRO: nenhum texto de exemplo encontrado nos `samples.rs`.", file=sys.stderr)
        return 1
    found = found_in(Path(sys.argv[1]).read_bytes(), texts)
    if found:
        print(f"ERRO: {len(found)} textos de exemplo no programa, como {found[:3]}.", file=sys.stderr)
        print("Compile com `--no-default-features`.", file=sys.stderr)
        return 1
    print(f"Sem dados de exemplo ({len(texts)} textos procurados).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
