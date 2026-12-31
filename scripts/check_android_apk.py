#!/usr/bin/env python3
"""Confere os APKs prontos: identidade, versão mínima, permissões, processador e assinatura."""

import os
import re
import subprocess
import sys
import zipfile
from pathlib import Path

from check_project_rules import PHONE_PERMISSIONS

APP_ID = "io.github.arkmedess.estudy"
MIN_SDK = "24"
CORE = "libestudy_bridge.so"


def _run(command: list[str]) -> str:
    done = subprocess.run(command, check=True, capture_output=True, text=True, timeout=60)
    return done.stdout


def problems_in(badging: str, libraries: list[str], abi: str) -> list[str]:
    """O que está errado no `aapt2 dump badging` e na lista de bibliotecas do APK."""
    found = []
    if f"name='{APP_ID}'" not in badging:
        found.append(f"o identificador não é {APP_ID}")
    minimum = re.search(r"^(?:minSdkVersion|sdkVersion):'(\d+)'", badging, re.MULTILINE)
    if not minimum or minimum.group(1) != MIN_SDK:
        found.append(f"a versão mínima não é a API {MIN_SDK}")
    if "application-debuggable" in badging:
        found.append("está em modo de depuração")
    # Esta o próprio AndroidX declara para uso interno do app; não dá acesso a nada.
    internal = f"{APP_ID}.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"
    asked = set(re.findall(r"^uses-permission: name='([^']+)'", badging, re.MULTILINE)) - {internal}
    asked -= {f"android.permission.{name}" for name in PHONE_PERMISSIONS}
    if asked:
        found.append(f"pede permissões fora da lista: {', '.join(sorted(asked))}")
    if {Path(name).parent.name for name in libraries} != {abi}:
        found.append(f"traz bibliotecas de outro processador além de {abi}")
    if f"lib/{abi}/{CORE}" not in libraries:
        found.append(f"falta {CORE}")
    return found


def leaked_home(content: bytes, home: str) -> bool:
    """Se o programa leva o caminho da pasta pessoal de quem compilou."""
    return f"{home}/".encode() in content


def check(apk: Path, tools: Path) -> list[str]:
    """Problemas de um APK `estudy-android-<abi>.apk`."""
    abi = apk.stem.removeprefix("estudy-android-")
    with zipfile.ZipFile(apk) as package:
        libraries = [name for name in package.namelist() if name.startswith("lib/")]
        leaked = [name for name in libraries if leaked_home(package.read(name), str(Path.home()))]
    found = problems_in(_run([str(tools / "aapt2"), "dump", "badging", str(apk)]), libraries, abi)
    found += [f"{name} mostra a pasta pessoal" for name in leaked]
    signer = _run([str(tools / "apksigner"), "verify", "--print-certs", str(apk)])
    if "CN=Android Debug" in signer:
        found.append("assinado com a chave de depuração")
    return found


def main(names: list[str]) -> int:
    """Confere cada APK e mostra o tamanho."""
    tools = max((Path(os.environ["ANDROID_HOME"]) / "build-tools").iterdir())
    failed = False
    for apk in map(Path, names):
        found = check(apk, tools)
        failed = failed or bool(found)
        size = apk.stat().st_size / 1024 / 1024
        print(f"{apk.name}: {size:.1f} MiB, {'; '.join(found) or 'ok'}")
    return int(failed)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
