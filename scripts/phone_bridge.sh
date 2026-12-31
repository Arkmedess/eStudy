#!/usr/bin/env bash
# Reescreve a ponte entre o Rust e o Dart depois de mudar crates/estudy-bridge/src/api.rs.
# Precisa do `flutter` no PATH e do gerador, na mesma versão da dependência:
#   cargo install flutter_rust_bridge_codegen --version 2.13.0 --locked
set -euo pipefail

cd "$(dirname "$0")/.."
VERSION="$(sed -nE 's/^flutter_rust_bridge = .*"=([0-9.]+)".*/\1/p' crates/estudy-bridge/Cargo.toml)"
FOUND="$(flutter_rust_bridge_codegen --version 2>/dev/null | awk '{print $NF}')" || true
if [[ "$FOUND" != "$VERSION" ]]; then
    echo "flutter_rust_bridge_codegen: preciso da $VERSION, achei '${FOUND:-nenhuma}'." >&2
    exit 1
fi
(cd apps/estudy-phone && flutter pub get && flutter_rust_bridge_codegen generate --config-file flutter_rust_bridge.yaml)
cargo fmt -p estudy-bridge
