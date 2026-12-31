#!/usr/bin/env python3
"""Regras do eStudy que o compilador não vê. Usado pelos hooks de Git e pela CI."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

UNSCALED_SIZE = re.compile(r"\.(?:text_)?size\(\s*(FONT_SIZE_\w+|\d+\.\d+)\s*\)|^\s*FONT_SIZE_\w+,\s*$")
DART_COLOR = re.compile(r"\bColor(?:\.from\w+)?\(|\bColors\.(?!transparent)")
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
    base = root / folder
    for path in [base] if base.is_file() else sorted(base.rglob("*.rs")):
        name = path.relative_to(root).as_posix()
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
    """A CI, a publicação e a máquina precisam do mesmo compilador."""
    pinned = re.search(r'channel\s*=\s*"([^"]+)"', _read(root, "rust-toolchain.toml"))
    problems = []
    for name in (".github/workflows/ci.yml", ".github/workflows/release.yml"):
        used = re.search(r'toolchain:\s*"?([\d.]+)', _read(root, name))
        if not (pinned and used and pinned.group(1) == used.group(1)):
            problems.append(f"rust-toolchain.toml e {name} devem fixar a mesma versão")
    return problems


def font_scale(root: Path) -> list[str]:
    return _scan(root, "crates/estudy-ui/src", UNSCALED_SIZE, "tamanho de texto sem `theme.fs`")


def fixed_colors(root: Path) -> list[str]:
    message = "cor fixa; use um token do tema"
    # No kit, o tema e os desenhos definem as cores; as peças prontas só as usam.
    folders = ("crates/estudy-ui/src", "crates/estudy-ui-kit/src/widgets.rs", "apps/estudy-desktop/src")
    return [problem for folder in folders for problem in _scan(root, folder, FIXED_COLOR, message)]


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
        "crates/estudy-art": ["estudy-storage", "rusqlite", "estudy-ui", "iced"],
        "crates/estudy-app": ["estudy-ui", "iced", "flutter_rust_bridge"],
        "crates/estudy-bridge": ["estudy-storage", "rusqlite", "estudy-ui", "iced"],
    }
    return [
        f"{crate}/Cargo.toml: não pode depender de `{name}`"
        for crate, names in forbidden.items()
        for name in names
        if re.search(rf"^{name}\s*[=.]", _read(root, f"{crate}/Cargo.toml"), re.MULTILINE)
    ]


def phone_colors(root: Path) -> list[str]:
    """No app de celular, cor em número só na pasta do tema."""
    theme = root / "apps/estudy-phone/lib/src/theme"
    return [
        f"{path.relative_to(root).as_posix()}:{number}: cor fixa; use `StudyColors`"
        for path in sorted((root / "apps/estudy-phone/lib").rglob("*.dart"))
        if theme not in path.parents
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1)
        if DART_COLOR.search(line)
    ]


PHONE_PERMISSIONS = {
    "INTERNET",
    "ACCESS_NETWORK_STATE",
    "POST_NOTIFICATIONS",
    "USE_EXACT_ALARM",
    "SCHEDULE_EXACT_ALARM",
    "RECEIVE_BOOT_COMPLETED",
    "FOREGROUND_SERVICE",
    "FOREGROUND_SERVICE_MEDIA_PLAYBACK",
}


def phone_permissions(root: Path) -> list[str]:
    """O app de celular só pede o que a nuvem, o aviso e o som de foco usam."""
    name = "apps/estudy-phone/android/app/src/main/AndroidManifest.xml"
    asked = re.findall(r"<uses-permission[^>]*android:name=\"([^\"]+)\"", _read(root, name))
    return [
        f"{name}: permissão `{permission}` fora da lista; explique o motivo antes de incluir"
        for permission in asked
        if permission.removeprefix("android.permission.") not in PHONE_PERMISSIONS
    ]


def unsafe_code(root: Path) -> list[str]:
    """Todo crate herda a proibição de `unsafe`; só a ponte, com código gerado, tem a sua."""
    return [
        f"{path.relative_to(root).as_posix()}: use `[lints] workspace = true`"
        for folder in ("crates", "apps")
        for path in sorted((root / folder).glob("*/Cargo.toml"))
        if path.parent.name != "estudy-bridge"
        and not re.search(r"^\[lints\]\nworkspace = true", path.read_text(encoding="utf-8"), re.MULTILINE)
    ]


RULES = (
    iced_features,
    toolchain,
    font_scale,
    fixed_colors,
    text_insets,
    layering,
    phone_colors,
    phone_permissions,
    unsafe_code,
)


def check(root: Path) -> list[str]:
    return [problem for rule in RULES for problem in rule(root)]


if __name__ == "__main__":
    found = check(ROOT)
    print("\n".join(found) if found else "regras do projeto: ok", file=sys.stderr if found else sys.stdout)
    sys.exit(1 if found else 0)
