#!/usr/bin/env bash
# Monta em dist/ o pacote publicado: programas, instalador, ícone e SHA256SUMS.
# Compile antes, sem os dados de exemplo:
#   cargo build --release --no-default-features -p estudy-desktop -p estudy-mcp
# Uso: scripts/package_linux.sh [pasta dos programas já compilados] [x86_64 ou i686]
set -euo pipefail

cd "$(dirname "$0")/.."
BIN="${1:-target/release}"
ARCH="${2:-$(uname -m)}"
case "$ARCH" in
    x86_64 | i686) ;;
    *)
        echo "arquitetura sem pacote: $ARCH" >&2
        exit 1
        ;;
esac
NAME="estudy-linux-$ARCH"
STAGE="dist/$NAME"

python3 scripts/check_no_samples.py "$BIN/estudy-desktop"
python3 scripts/check_no_samples.py "$BIN/estudy-mcp"
rm -rf "$STAGE"
mkdir -p "$STAGE"
install -m 755 "$BIN/estudy-desktop" "$BIN/estudy-mcp" packaging/linux/install.sh "$STAGE/"
install -m 644 packaging/linux/estudy.svg packaging/linux/estudy.desktop "$STAGE/"
mkdir -p "$STAGE/icones"
install -m 644 packaging/linux/icones/*.png "$STAGE/icones/"
install -m 644 LICENSE "$STAGE/"
python3 scripts/third_party_licenses.py >"$STAGE/LICENCAS-DE-TERCEIROS.txt"
tar --owner=0 --group=0 --numeric-owner -czf "dist/$NAME.tar.gz" -C dist "$NAME"
install -m 755 packaging/linux/install.sh dist/install.sh
rm -rf "$STAGE"
(cd dist && sha256sum estudy-linux-*.tar.gz install.sh >SHA256SUMS)
ls -l dist
