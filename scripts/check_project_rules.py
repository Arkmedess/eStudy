#!/usr/bin/env python3
"""Regras do eStudy que o compilador não vê. Usado pelos hooks de Git e pela CI."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Arte com paleta própria: não muda com o tema.
ILLUSTRATIONS = {"crates/estudy-ui/src/features/home/plant_pot_canvas.rs"}

UNSCALED_SIZE = re.compile(r"\.(?:text_)?size\(\s*(FONT_SIZE_\w+|\d+\.\d+)\s*\)|^\s*FONT_SIZE_\w+,\s*$")
FIXED_COLOR = re.compile(r"Color::from_rgb|Color::BLACK|Color::WHITE|Color\s*\{\s*r:")


# Telas já convertidas para os recuos nomeados; acrescente as demais ao redesenhá-las.
INSET_SCREENS = (
    "crates/estudy-ui/src/features/home",
    "crates/estudy-ui/src/features/habits",
    "crates/estudy-ui/src/features/projects/week.rs",
    "crates/estudy-ui/src/features/projects/month.rs",
    "crates/estudy-ui/src/features/projects/routine.rs",
)
# Os dois valores digitados; selos com um valor literal e outro token passam.
LITERAL_INSET = re.compile(r"\.padding\(\[\s*\d[\d.]*\s*,\s*\d")


def _read(root: Path, name: str) -> str:
    path = root / name
    return path.read_text(encoding="utf-8") if path.is_file() else ""


def _scan(root: Path, folder: str, pattern: re.Pattern, message: str) -> list[str]:
    problems = []
    for path in sorted((root / folder).rglob("*.rs")):
        name = path.relative_to(root).as_posix()
        if name in ILLUSTRATIONS:
            continue
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if pattern.search(line):
                problems.append(f"{name}:{number}: {message}")
    return problems


def iced_features(root: Path) -> list[str]:
    """`web-colors` serrilha o Canvas; `tiny-skia` duplica o renderizador (ADR-0004)."""
    problems = []
    for line in _read(root, "Cargo.toml").splitlines():
        if line.startswith("iced"):
            problems += [
                f"Cargo.toml: a feature `{name}` do Iced é proibida"
                for name in ("web-colors", "tiny-skia")
                if f'"{name}"' in line
            ]
    return problems


def toolchain(root: Path) -> list[str]:
    """A CI e a máquina precisam do mesmo compilador, senão o lint só falha lá."""
    pinned = re.search(r'channel\s*=\s*"([^"]+)"', _read(root, "rust-toolchain.toml"))
    ci = re.search(r'toolchain:\s*"?([\d.]+)', _read(root, ".github/workflows/ci.yml"))
    if pinned and ci and pinned.group(1) == ci.group(1):
        return []
    return ["rust-toolchain.toml e .github/workflows/ci.yml devem fixar a mesma versão"]


def font_scale(root: Path) -> list[str]:
    return _scan(root, "crates/estudy-ui/src", UNSCALED_SIZE, "tamanho de texto sem `theme.fs`")


def fixed_colors(root: Path) -> list[str]:
    message = "cor fixa; use um token do tema"
    return _scan(root, "crates/estudy-ui/src", FIXED_COLOR, message) + _scan(
        root, "apps/estudy-desktop/src", FIXED_COLOR, message
    )


def text_insets(root: Path) -> list[str]:
    """Texto colado na borda costuma vir de recuo digitado à mão."""
    message = "recuo digitado; use `INSET_*` ou `SPACE_*` (DESIGN.md §2.1)"
    problems = []
    for screen in INSET_SCREENS:
        base = root / screen
        files = [base] if base.is_file() else sorted(base.rglob("*.rs"))
        for path in files:
            for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
                if LITERAL_INSET.search(line):
                    problems.append(f"{path.relative_to(root).as_posix()}:{number}: {message}")
    return problems


def layering(root: Path) -> list[str]:
    """Dependências que atravessam camadas."""
    forbidden = {
        "crates/estudy-ui": ["estudy-storage", "rusqlite", "estudy-app"],
        "crates/estudy-domain": ["estudy-storage", "rusqlite", "iced"],
        "crates/estudy-app": ["estudy-ui", "iced"],
    }
    return [
        f"{crate}/Cargo.toml: não pode depender de `{name}`"
        for crate, names in forbidden.items()
        for name in names
        if re.search(rf"^{name}\s*[=.]", _read(root, f"{crate}/Cargo.toml"), re.MULTILINE)
    ]


RULES = (iced_features, toolchain, font_scale, fixed_colors, text_insets, layering)


def check(root: Path) -> list[str]:
    return [problem for rule in RULES for problem in rule(root)]


if __name__ == "__main__":
    found = check(ROOT)
    print("\n".join(found) if found else "regras do projeto: ok", file=sys.stderr if found else sys.stdout)
    sys.exit(1 if found else 0)
