# eStudy no celular

App Android (7.0 em diante, 32 e 64 bits) com quatro telas: **Hoje**, **Tarefas**, **Hábitos** e **Foco**. As telas são em Flutter; as regras e o banco são os mesmos do computador, em Rust, chamados por [`crates/estudy-bridge`](../../crates/estudy-bridge). O porquê das escolhas está no [ADR-0007](../../docs/adr/0007-phone-app-stack.md).

Os dados ficam só no aparelho e ainda não sincronizam com o computador.

## Preparar

- Flutter 3.50 no `PATH` e JDK 17.
- Android SDK com `platforms;android-36`, `build-tools;36.0.0` e `ndk;28.2.13676358`.
- `rustup target add aarch64-linux-android armv7-linux-androideabi`

## Gerar os APKs

```bash
export JAVA_HOME=~/.local/share/jdk-17 ANDROID_HOME=~/.local/share/android-sdk
bash scripts/package_android.sh
```

Saem em `dist/`: `estudy-android-arm64-v8a.apk` (a maioria dos aparelhos) e `estudy-android-armeabi-v7a.apk` (32 bits). O script já confere identificador, versão mínima, permissões e assinatura.

A assinatura vem de `~/.config/estudy/android-signing.properties`, com `storeFile`, `storePassword`, `keyAlias` e `keyPassword`. **Guarde uma cópia da chave:** sem ela, quem já instalou não consegue atualizar.

Ao mudar a versão em `pubspec.yaml`, o número depois do `+` é `major * 10000 + minor * 100 + patch`.

## Desenvolver

```bash
cargo build -p estudy-bridge            # para o teste que usa o núcleo de verdade
cd apps/estudy-phone
flutter analyze
flutter test
flutter test --update-goldens test/golden_test.dart   # refaz as imagens de referência
```

Mudou `crates/estudy-bridge/src/api.rs`? Rode `bash scripts/phone_bridge.sh`, que reescreve os arquivos gerados dos dois lados.

- `lib/src/features/<tela>/`: uma pasta por tela, sem imports entre elas.
- `lib/src/theme/tokens.dart`: as cores, os espaços e os tamanhos do [DESIGN.md](../../DESIGN.md). É o único arquivo com cor em número.
- `lib/src/bridge/`: gerado, não edite.
- Regra de negócio não entra aqui nem na ponte: vai para `estudy-app`, com teste.
