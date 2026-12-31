# eStudy

App desktop de estudos em Rust (Edition 2024) com Iced 0.14. Responda em português.

## Validação

```bash
bash scripts/bench_and_validate.sh --quiet --quick   # fmt, clippy e testes
bash scripts/bench_and_validate.sh --quiet           # completo: release, benchmark e RAM
python3 -m unittest discover -s scripts -p 'test_*.py'
```

- O Rust é o de `rust-toolchain.toml` (hoje 1.100.1). Ao atualizar, mude também `ci.yml` e `release.yml` em `.github/workflows/`.
- Não use `rtk` junto de `cargo clippy --message-format=short`: ele mostra "0 errors" mesmo quando falha.
- Tetos medidos pelo script completo: `RssAnon` de 45 MiB e CPU de 2% parado, 6% em foco com som e 25% com a tela refeita a cada quadro.

## Travas

- `python3 scripts/check_project_rules.py` reprova: `web-colors`/`tiny-skia`, toolchain
  divergente entre máquina e CI, texto sem `theme.fs`, cor fixa, recuo digitado nas telas já convertidas e dependência entre camadas.
  Roda no `bench_and_validate.sh` (local e CI).
- Hooks em `.githooks/` (ative com `git config core.hooksPath .githooks`): `pre-commit` roda as
  regras e o `fmt`; `pre-push` roda a validação rápida.

## Arquitetura

- `crates/estudy-domain` (regras puras), `estudy-storage` (SQLite), `estudy-audio` (DSP),
  `estudy-art` (desenhos em SVG, sem Iced, usados também pelo celular), `estudy-ui-kit` (design system) e `estudy-ui` (telas, MVU).
- `crates/estudy-app` tem um serviço por módulo; `apps/estudy-mcp` expõe esses serviços por MCP
  (stdio; grava só com a permissão de Ajustes, sempre por `estudy-app` e com registro em `mcp_audit_log`).
- `estudy-app` devolve tipos do domínio; texto para agente fica em `apps/estudy-mcp/src/views.rs`. O celular o compila
  com `--no-default-features` ([ADR-0007](docs/adr/0007-phone-app-stack.md)).
- `apps/estudy-phone` (Flutter, Android) usa `crates/estudy-bridge`, o único crate com `unsafe`, só no arquivo gerado.
  As telas ligam-se em `lib/src/app.dart`; o que só o Android faz passa por `shared/device.dart`. Permissão nova entra na lista de `check_project_rules.py`.
  Mudou `api.rs` ou `api/`? Rode `scripts/phone_bridge.sh`. APKs: `scripts/package_android.sh`; depois da tag, `scripts/publish_android.sh` os anexa e marca a versão como atual ([README](apps/estudy-phone/README.md)).
- A tag `vX.Y.Z` compila e publica o pacote de Linux (`release.yml`); as notas saem da seção da versão no
  `CHANGELOG.md`. Pacote local: `cargo build --release --no-default-features -p estudy-desktop -p estudy-mcp`
  e `bash scripts/package_linux.sh` ([ADR-0006](docs/adr/0006-binary-and-updates.md)).
- `apps/estudy-desktop` (composição e captura de tela) e `apps/estudy-preview` (sandbox visual).
- Cada tela mora em `crates/estudy-ui/src/features/<modulo>/`, sem imports entre fatias irmãs.
- Renderizador único: **wgpu** ([ADR-0004](docs/adr/0004-modular-ui-and-wgpu-only.md)).
  Não adicione `tiny-skia` nem features `gpu`/`cpu`.
- `third_party/iced_wgpu` é uma cópia corrigida para OpenGL; não a reformate e leia
  [third_party/README.md](third_party/README.md) antes de subir o Iced. Para ver o app em OpenGL: `WGPU_BACKEND=gl`.
- Não reative a feature `web-colors` do Iced: com ela o `Canvas` desenha bordas serrilhadas e
  transparências erradas.
- `estudy-ui` não depende de `estudy-storage`; efeitos saem por `AppEffects`.

## Interface

- Tokens e direção visual em [DESIGN.md](DESIGN.md). Não use cor fixa no código.
- Moldura e cabeçalho vêm de `estudy-ui/src/shared/page.rs` (`page_frame`, `page_title`, `entry_field`,
  `main_action`); blocos, de `section_card`, `action_button`, `list_row` e `empty_state`
  (`estudy-ui-kit/src/layout.rs`). Cartões têm a altura do conteúdo.
- Texto nunca encosta na borda: use `INSET_BLOCK`, `INSET_COLUMN`, `INSET_CARD` ou `INSET_CHIP`
  ([DESIGN.md](DESIGN.md) §2.1). Falta de espaço se resolve com menos texto ou colunas.
- Contorno e cartão-resumo ao passar o mouse vêm de `estudy-ui/src/shared/hover.rs`.
- Toda mudança visual é conferida por captura. O MCP `estudy-ui` (`.mcp.json`) compila antes e tem:
  - `capture_ui_screenshot`: um tamanho (`preset` ou `width`/`height`).
  - `capture_ui_responsive`: meia tela, 1366×768, 1440×900, 1536×864, 1920×1080, 2560×1440 e tela cheia.
  - `run_ui_flow`: usa o app sem janela (clica, digita, reabre) e falha se algo não reage, se o registro acusa problema
    ou se o banco termina com defeito. Mudou um fluxo? Ajuste ou crie um roteiro em [scripts/flows](scripts/flows/README.md).
  - `read_app_logs`: resumo do registro do app instalado. Comece por ele ao investigar um defeito contado pelo usuário.
- Sem o MCP: `target/debug/estudy-desktop --screenshot a.png --route focus --size 1366x768`
  (`--fullscreen`, `--mode dark`, `--subview focus-running`).
- Os dados de exemplo moram nos `samples.rs`, atrás da feature `samples` (ligada só no desenvolvimento). O pacote
  sai com `--no-default-features`, e `scripts/check_no_samples.py` recusa um programa que os contenha.
- Registro: falha de banco passa por `saves::Tally` (avisa e registra), nunca `let _ =` nem `unwrap_or_default` calado.
  Nenhum texto da pessoa vai para o registro. Sem o MCP: `python3 scripts/run_flows.py` e `python3 scripts/app_logs.py`.
- As capturas usam esses dados e abrem uma janela por um instante.

## Estado do projeto

Decisões e pendências ficam no Basic Memory: projeto `main`, nota `estudy/estado-projeto`.
