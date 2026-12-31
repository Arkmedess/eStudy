#!/usr/bin/env python3
"""Reúne as licenças das bibliotecas, fontes e ícones que vão dentro dos programas."""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PACKAGES = {
    "x86_64-unknown-linux-gnu": ("estudy-desktop", "estudy-mcp"),
    # As licenças do Flutter e dos pacotes Dart já vão dentro do APK.
    "aarch64-linux-android": ("estudy-bridge",),
}
ASSETS = {
    "Fontes DM Sans, Newsreader e JetBrains Mono": "crates/estudy-ui-kit/assets/fonts/OFL.txt",
    "Ícones Lucide": "crates/estudy-ui-kit/assets/icons/LUCIDE-LICENSE.txt",
}
NAMES = ("licen[cs]e*", "LICEN[CS]E*", "COPYING*", "NOTICE*")


def shipped(metadata: dict, programs: tuple[str, ...]) -> list[dict]:
    """Bibliotecas de fora que os programas usam para funcionar, em ordem alfabética."""
    packages = {package["id"]: package for package in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    waiting = [key for key, package in packages.items() if package["name"] in programs]
    seen: set[str] = set()
    while waiting:
        key = waiting.pop()
        if key in seen:
            continue
        seen.add(key)
        for dep in nodes[key]["deps"]:
            # `kind` nulo é a dependência normal; testes e scripts de build não vão no programa.
            if any(kind["kind"] is None for kind in dep["dep_kinds"]):
                waiting.append(dep["pkg"])
    # Uma cópia em `third_party/` não tem `source`, mas também é de fora.
    ours = set(metadata["workspace_members"])
    outside = [packages[key] for key in seen - ours]
    return sorted(outside, key=lambda package: (package["name"], package["version"]))


def texts(package: dict) -> list[str]:
    """Textos de licença que vieram junto da biblioteca."""
    folder = Path(package["manifest_path"]).parent
    files = sorted({file for name in NAMES for file in folder.glob(name) if file.is_file()})
    return [file.read_text(encoding="utf-8", errors="replace").strip() for file in files]


def report(packages: list[dict]) -> str:
    """Um texto só, com as licenças iguais agrupadas."""
    by_text: dict[str, list[str]] = {}
    index = []
    for package in packages:
        name = f"{package['name']} {package['version']}"
        index.append(f"- {name}: {package.get('license') or 'ver o texto'}")
        for text in texts(package):
            by_text.setdefault(text, []).append(name)
    parts = ["LICENÇAS DE TERCEIROS\n\nO eStudy inclui:\n\n" + "\n".join(index)]
    for title, path in ASSETS.items():
        parts.append(f"{title}\n\n{(ROOT / path).read_text(encoding='utf-8').strip()}")
    for text, names in by_text.items():
        parts.append(f"{', '.join(names)}\n\n{text}")
    return f"\n\n{'=' * 78}\n\n".join(parts) + "\n"


def main(target: str = "x86_64-unknown-linux-gnu") -> int:
    """Escreve o texto na saída padrão."""
    command = ["cargo", "metadata", "--format-version=1", "--locked"]
    command += ["--filter-platform", target]
    done = subprocess.run(command, cwd=ROOT, check=True, capture_output=True, timeout=300)
    sys.stdout.write(report(shipped(json.loads(done.stdout), PACKAGES[target])))
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
