#!/usr/bin/env bash
# Compila o núcleo em Rust e monta em dist/ um APK por tipo de processador.
#
# Precisa de: Flutter no PATH, JAVA_HOME (JDK 17), ANDROID_HOME com o NDK abaixo e
#   rustup target add aarch64-linux-android armv7-linux-androideabi
# A assinatura vem de ~/.config/estudy/android-signing.properties, fora do repositório, com
# storeFile, storePassword, keyAlias e keyPassword. O conteúdo nunca é mostrado nem copiado.
set -euo pipefail

cd "$(dirname "$0")/.."
NDK_VERSION="28.2.13676358"
MIN_SDK=24
SIGNING="$HOME/.config/estudy/android-signing.properties"
PHONE="apps/estudy-phone"
JNI="$PHONE/android/app/src/main/jniLibs"

fail() {
    echo "package_android: $1" >&2
    exit 1
}

[[ -f "$SIGNING" ]] || fail "falta a assinatura em $SIGNING"
[[ -d "${JAVA_HOME:-}" ]] || fail "defina JAVA_HOME com o JDK 17"
[[ -d "${ANDROID_HOME:-}/ndk/$NDK_VERSION" ]] || fail "defina ANDROID_HOME com o NDK $NDK_VERSION"
command -v flutter >/dev/null || fail "ponha o flutter no PATH"
BIN="$ANDROID_HOME/ndk/$NDK_VERSION/toolchains/llvm/prebuilt/linux-x86_64/bin"

# O Android só aceita atualizar um app para um número maior; aqui ele sai do próprio SemVer.
full="$(sed -nE 's/^version: *//p' "$PHONE/pubspec.yaml")"
IFS=.+ read -r major minor patch code <<<"$full"
expected=$((major * 10000 + minor * 100 + patch))
[[ "$code" == "$expected" ]] || fail "em pubspec.yaml use ${full%+*}+$expected"

# compila <alvo do Rust> <pasta do Android> <prefixo do clang>
build_core() {
    local target="$1" abi="$2" clang="$BIN/$3$MIN_SDK-clang" name upper
    name="${target//-/_}"
    upper="${name^^}"
    # Sem o remap, as mensagens de erro levariam o caminho da pasta de quem compilou.
    env "CC_$name=$clang" "AR_$name=$BIN/llvm-ar" "CARGO_TARGET_${upper}_LINKER=$clang" \
        "CARGO_TARGET_${upper}_RUSTFLAGS=--remap-path-prefix=$HOME=/estudy" \
        cargo build --locked --profile phone --lib -p estudy-bridge --target "$target"
    install -Dm644 "target/$target/phone/libestudy_bridge.so" "$JNI/$abi/libestudy_bridge.so"
}

rm -rf "$JNI"
build_core armv7-linux-androideabi armeabi-v7a armv7a-linux-androideabi
build_core aarch64-linux-android arm64-v8a aarch64-linux-android

# O login do Google só funciona depois de criar o projeto no Google Cloud (apps/estudy-phone/README.md).
drive=false
[[ "${ESTUDY_DRIVE:-}" == 1 ]] && drive=true
(cd "$PHONE" && flutter build apk --release --split-per-abi --dart-define=ESTUDY_DRIVE=$drive \
    --target-platform android-arm,android-arm64 --split-debug-info=build/symbols)

mkdir -p dist
for abi in armeabi-v7a arm64-v8a; do
    install -m 644 "$PHONE/build/app/outputs/flutter-apk/app-$abi-release.apk" "dist/estudy-android-$abi.apk"
done
# Traduzem os endereços do registro do celular; ficam com quem compilou, não vão para a Release.
tar -czf dist/estudy-android-symbols.tar.gz -C "$PHONE/build" symbols
python3 scripts/third_party_licenses.py aarch64-linux-android >dist/LICENCAS-DE-TERCEIROS-android.txt
python3 scripts/check_android_apk.py dist/estudy-android-*.apk
