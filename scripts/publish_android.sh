#!/usr/bin/env bash
# Anexa os APKs à versão já publicada pela tag e só então a torna a atual: o README e o app
# apontam para a última versão, que não pode ficar sem os arquivos do celular.
# Antes: scripts/package_android.sh, com o projeto na mesma versão.
#   bash scripts/publish_android.sh v0.14.0
set -euo pipefail

cd "$(dirname "$0")/.."
tag="${1:?diga a versão, como v0.14.0}"
version="$(sed -nE 's/^version: *([0-9.]+).*/\1/p' apps/estudy-phone/pubspec.yaml)"
[[ "$tag" == "v$version" ]] || {
    echo "publish_android: o app está na $version, não na ${tag#v}" >&2
    exit 1
}
python3 scripts/check_android_apk.py dist/estudy-android-*.apk
(cd dist && sha256sum estudy-android-*.apk LICENCAS-DE-TERCEIROS-android.txt >SHA256SUMS-android)
gh release upload "$tag" dist/estudy-android-*.apk dist/LICENCAS-DE-TERCEIROS-android.txt dist/SHA256SUMS-android
gh release edit "$tag" --latest
