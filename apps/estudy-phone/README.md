# eStudy no celular

App Android (7.0 em diante, 32 e 64 bits) com cinco abas: **Início**, **Tarefas**, **Foco**, **Estudos** e **Mais**. Em Mais ficam o Perfil, com a sequência e as conquistas, o Jardim, a Loja, Agenda, Hábitos, Finanças, Leitura, Anotações e as cópias. As telas são em Flutter; as regras e o banco são os mesmos do computador, em Rust, chamados por [`crates/estudy-bridge`](../../crates/estudy-bridge). O porquê das escolhas está no [ADR-0007](../../docs/adr/0007-phone-app-stack.md).

Os dados ficam inteiros no aparelho. A troca com o computador passa pelo Drive da pessoa ([ADR-0008](../../docs/adr/0008-sync-through-drive.md)): basta entrar na mesma Conta do Google nos dois, sem digitar chave. O botão só aparece no app depois dos passos de [Ligar o Google Drive](#ligar-o-google-drive).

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

Para publicar: a tag `vX.Y.Z` cria a versão com os pacotes de Linux, ainda sem marcá-la como a atual. Depois rode `bash scripts/publish_android.sh vX.Y.Z`, que anexa os APKs e a torna a atual. A chave de assinatura não sai do seu computador.

Ao mudar a versão em `pubspec.yaml`, o número depois do `+` é `major * 10000 + minor * 100 + patch`.

## Ler o registro de um celular

Em Mais › Nuvem e cópias, `Registro do app` salva `estudy-registro.txt`. Cada linha é um JSON, no formato do computador. Renomeado para `estudy.log.AAAA-MM-DD` em uma pasta, `python3 scripts/app_logs.py --pasta <pasta>` o resume. Uma falha de tela traz o tipo do erro e os endereços de onde ela veio. Para virarem arquivo e linha, use `flutter symbolize` com o `dist/estudy-android-symbols.tar.gz` da mesma compilação; guarde-o junto dos APKs.

## Ligar o Google Drive

Uma vez só, por quem publica o app. Em [console.cloud.google.com](https://console.cloud.google.com):

1. Crie um projeto e ative a **Google Drive API**.
2. Em **Google Auth Platform**, escolha público externo, adicione a permissão `drive.appdata` e **publique em produção**. Em teste, a autorização vence em 7 dias.
3. Crie um cliente **App para computador** e baixe o JSON para `~/.config/estudy/google-client.json`. O pacote publicado usa os segredos `ESTUDY_GOOGLE_CLIENT_ID` e `ESTUDY_GOOGLE_CLIENT_SECRET`.
4. No mesmo projeto, crie um cliente **Android** com o pacote `io.github.arkmedess.estudy` e o SHA-1 da assinatura:

   ```bash
   ~/.local/share/android-sdk/build-tools/36.0.0/apksigner verify --print-certs dist/estudy-android-arm64-v8a.apk
   ```

5. Gere os APKs com `ESTUDY_DRIVE=1 bash scripts/package_android.sh`.

## Desenvolver

```bash
cargo build -p estudy-bridge            # para o teste que usa o núcleo de verdade
cd apps/estudy-phone
flutter analyze
flutter test
flutter test --update-goldens test/golden_test.dart test/focus_dial_test.dart   # refaz as imagens de referência
```

Mudou `crates/estudy-bridge/src/api.rs`? Rode `bash scripts/phone_bridge.sh`, que reescreve os arquivos gerados dos dois lados.

- `lib/src/features/<tela>/`: uma pasta por tela, sem imports entre elas; `app.dart` as liga.
- `lib/src/shared/device.dart` e os arquivos Kotlin: tudo o que só o Android faz.
- `test/art/`: desenhos tirados do núcleo, para as imagens de referência.
- `lib/src/theme/`: espaços e tamanhos do [DESIGN.md](../../DESIGN.md), e as cores. É a única pasta com cor em número.
- `lib/src/theme/palettes.dart`: gerado dos temas do computador. Mudou `theme.rs`? Rode `UPDATE_PHONE_PALETTES=1 cargo test -p estudy-ui-kit --test phone_palettes`; sem a variável, o teste acusa a diferença.
- `lib/src/shared/clock_face/`: os relógios de `estudy-ui-kit/src/clock_face.rs` refeitos em Dart. Um relógio novo na Loja precisa ser desenhado nos dois e dizer em `ClockFace.core` até onde o miolo é livre; `test/focus_dial_test.dart` confere que o tempo cabe ali.
- `lib/src/bridge/`: gerado, não edite.
- Regra de negócio não entra aqui nem na ponte: vai para `estudy-app`, com teste.
