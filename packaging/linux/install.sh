#!/bin/sh
# Instala o eStudy na sua conta, sem senha de administrador.
#
#   install.sh             instala (ao lado dos programas) ou baixa a última versão
#   install.sh --remover   tira o app; os seus dados ficam
set -eu

PREFIX="${ESTUDY_PREFIX:-$HOME/.local}"
SITE="${ESTUDY_SITE:-https://github.com/Arkmedess/eStudy/releases/latest/download}"
BIN="$PREFIX/bin"
APPS="$PREFIX/share/applications"
ICONS="$PREFIX/share/icons/hicolor"
SIZES="16 22 24 32 48 64 128 256 512"

fail() {
    echo "eStudy: $1" >&2
    exit 1
}

refresh_menu() {
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$APPS" >/dev/null 2>&1 || true
    fi
    # A lista de ícones guardada pelo GTK só é refeita quando a pasta parece mais nova que ela.
    if [ -d "$ICONS" ]; then
        touch "$ICONS"
        for tool in gtk-update-icon-cache gtk4-update-icon-cache; do
            if command -v "$tool" >/dev/null 2>&1; then
                "$tool" -q -t -f "$ICONS" >/dev/null 2>&1 || true
                break
            fi
        done
    fi
    for tool in kbuildsycoca6 kbuildsycoca5; do
        if command -v "$tool" >/dev/null 2>&1; then
            "$tool" >/dev/null 2>&1 || true
            break
        fi
    done
}

remove() {
    rm -f "$BIN/estudy-desktop" "$BIN/estudy-mcp" "$APPS/estudy.desktop" \
        "$ICONS/scalable/apps/estudy.svg"
    for size in $SIZES; do
        rm -f "$ICONS/${size}x$size/apps/estudy.png"
    done
    refresh_menu
    echo "eStudy removido. Os seus dados continuam em ${XDG_DATA_HOME:-$HOME/.local/share}/estudy."
}

# Copia ao lado e troca pelo nome: funciona mesmo com o app aberto.
place() {
    cp "$1" "$3.novo"
    chmod "$2" "$3.novo"
    mv -f "$3.novo" "$3"
}

# Atalho do menu e ícones. Os PNG servem aos menus que não desenham SVG.
install_menu() {
    mkdir -p "$APPS" "$ICONS/scalable/apps"
    place "$1/estudy.svg" 644 "$ICONS/scalable/apps/estudy.svg"
    for size in $SIZES; do
        mkdir -p "$ICONS/${size}x$size/apps"
        place "$1/icones/$size.png" 644 "$ICONS/${size}x$size/apps/estudy.png"
    done
    # Caminho inteiro: o menu do sistema nem sempre procura em ~/.local/bin.
    sed "s|^Exec=.*|Exec=\"$BIN/estudy-desktop\"|" "$1/estudy.desktop" >"$APPS/estudy.desktop"
    refresh_menu
}

install_from() {
    mkdir -p "$BIN"
    place "$1/estudy-mcp" 755 "$BIN/estudy-mcp"
    place "$1/estudy-desktop" 755 "$BIN/estudy-desktop"
    install_menu "$1"
    echo "$("$BIN/estudy-desktop" --version) instalado. Abra pelo menu do sistema."
    case ":$PATH:" in
        *":$BIN:"*) ;;
        *) echo "Para usar no terminal, ponha $BIN no seu PATH." ;;
    esac
}

# Um sistema de 32 bits pode rodar sobre um processador, e até um núcleo, de 64.
package_name() {
    case "$(uname -s)-$(uname -m)" in
        Linux-x86_64 | Linux-i?86) ;;
        *) return 1 ;;
    esac
    if [ "$(getconf LONG_BIT 2>/dev/null || echo 64)" = 32 ]; then
        echo estudy-linux-i686
    else
        echo estudy-linux-x86_64
    fi
}

download() {
    PACKAGE="$(package_name)" ||
        fail "só há versão pronta para Linux em computadores x86, de 64 ou de 32 bits."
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
        # O app usa ao se atualizar: ele mesmo já trocou os programas.
        --menu) install_menu "$(dirname "$0")" ;;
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
