#!/bin/sh
# Instala o eStudy na sua conta, sem senha de administrador.
#
#   install.sh             instala (ao lado dos programas) ou baixa a última versão
#   install.sh --remover   tira o app; os seus dados ficam
set -eu

PREFIX="${ESTUDY_PREFIX:-$HOME/.local}"
SITE="${ESTUDY_SITE:-https://github.com/Arkmedess/eStudy/releases/latest/download}"
PACKAGE="estudy-linux-x86_64"
BIN="$PREFIX/bin"
APPS="$PREFIX/share/applications"
ICONS="$PREFIX/share/icons/hicolor/scalable/apps"

fail() {
    echo "eStudy: $1" >&2
    exit 1
}

refresh_menu() {
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$APPS" >/dev/null 2>&1 || true
    fi
}

remove() {
    rm -f "$BIN/estudy-desktop" "$BIN/estudy-mcp" "$APPS/estudy.desktop" "$ICONS/estudy.svg"
    refresh_menu
    echo "eStudy removido. Os seus dados continuam em ${XDG_DATA_HOME:-$HOME/.local/share}/estudy."
}

# Copia ao lado e troca pelo nome: funciona mesmo com o app aberto.
place() {
    cp "$1" "$3.novo"
    chmod "$2" "$3.novo"
    mv -f "$3.novo" "$3"
}

install_from() {
    mkdir -p "$BIN" "$APPS" "$ICONS"
    place "$1/estudy-mcp" 755 "$BIN/estudy-mcp"
    place "$1/estudy-desktop" 755 "$BIN/estudy-desktop"
    place "$1/estudy.svg" 644 "$ICONS/estudy.svg"
    # Caminho inteiro: o menu do sistema nem sempre procura em ~/.local/bin.
    sed "s|^Exec=.*|Exec=\"$BIN/estudy-desktop\"|" "$1/estudy.desktop" >"$APPS/estudy.desktop"
    refresh_menu
    echo "$("$BIN/estudy-desktop" --version) instalado. Abra pelo menu do sistema."
    case ":$PATH:" in
        *":$BIN:"*) ;;
        *) echo "Para usar no terminal, ponha $BIN no seu PATH." ;;
    esac
}

download() {
    [ "$(uname -s)" = Linux ] && [ "$(uname -m)" = x86_64 ] ||
        fail "só há versão pronta para Linux de 64 bits (x86_64)."
    for tool in curl tar sha256sum; do
        command -v "$tool" >/dev/null 2>&1 || fail "falta o programa $tool."
    done
    TEMP="$(mktemp -d)"
    trap 'rm -rf "$TEMP"' EXIT
    echo "Baixando o eStudy…"
    curl -fsSL "$SITE/$PACKAGE.tar.gz" -o "$TEMP/$PACKAGE.tar.gz" || fail "o download falhou."
    curl -fsSL "$SITE/SHA256SUMS" -o "$TEMP/SHA256SUMS" || fail "o download falhou."
    grep -q " [ *]$PACKAGE.tar.gz\$" "$TEMP/SHA256SUMS" || fail "não encontrei o código de conferência."
    (cd "$TEMP" && sha256sum -c --ignore-missing --quiet SHA256SUMS) ||
        fail "o arquivo baixado não confere. Nada foi instalado."
    tar -xzf "$TEMP/$PACKAGE.tar.gz" -C "$TEMP"
    install_from "$TEMP/$PACKAGE"
}

# Dentro de uma função: um download cortado no meio não executa nada pela metade.
main() {
    case "${1:-}" in
        --remover) remove ;;
        "")
            here="$(dirname "$0")"
            if [ -f "$here/estudy-desktop" ] && [ -f "$here/estudy.desktop" ]; then
                install_from "$here"
            else
                download
            fi
            ;;
        *) fail "opção desconhecida: $1 (use --remover para tirar o app)" ;;
    esac
}

main "$@"
