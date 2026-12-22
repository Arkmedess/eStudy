# eStudy

Aplicativo desktop local-first de produtividade pessoal em **Rust**, reunindo **Início Pessoal, Tarefas (Semana por Períodos, Calendário e Kanban), Hábitos, Segundo Cérebro, Agenda, Estudos, Estante de Leituras, Foco/Áudio e Gamificação leve** em um único binário nativo com memória privada alvo abaixo de **45 MiB (`RssAnon`)** e aceleração **`wgpu` (`sRGB`)** ativa por padrão.

> **Status atual:** `v0.8.0` — `Início` em três colunas (quadro de tarefas, dia em linha do tempo, relógio com jardim) sobre uma paisagem, com modo `Personalizar` e clima opcional; serviços por módulo em `estudy-app` expostos pelo MCP somente leitura `estudy-mcp`; renderizador único **`wgpu`** ([ADR-0004](./docs/adr/0004-modular-ui-and-wgpu-only.md)).

---

## Como começar (Desenvolvimento)

### Pré-requisitos
- **Rust** na versão de [rust-toolchain.toml](./rust-toolchain.toml) (Edition 2024), com `rustfmt` e `clippy`

### Comandos principais

```bash
# Executar o aplicativo desktop (backend único wgpu sRGB, 60–144 FPS)
cargo run -p estudy-desktop

# Executar a sandbox visual (Telas Reais de estudy-ui | UI Kit)
cargo run -p estudy-preview

# Verificar formatação e análise estática sem warnings
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# Executar todos os testes unitários e de integração
cargo test --workspace

# Validação completa, build release e benchmark de RAM/logs
bash scripts/bench_and_validate.sh
```

---

## Organização do Workspace

- `crates/estudy-domain`: regras puras de negócio (projetos, tarefas, calendário recorrente, janelas livres), identificadores cronológicos (`UUIDv7`), relógio virtual (`ClockPort`), eventos pós-commit e cadeia HMAC-SHA256 da carteira.
- `crates/estudy-storage`: diretórios padrão do sistema (`XDG`/`directories` com `--data-dir` e `ESTUDY_DATA_DIR`), SQLite em modo WAL, schema relacional v1 com `FTS5`, backup pré-migração, repositórios e snapshot limpo para nuvem.
- `crates/estudy-audio`: motor procedural DSP lock-free (`cpal` com fallback silencioso) sintetizando 5 faixas de foco em `-16 LUFS` sem buffers em RAM.
- `crates/estudy-app`: casos de uso por módulo sobre o SQLite.
- `apps/estudy-mcp`: servidor MCP somente leitura (`cargo run -p estudy-mcp`), com `estudos_resumo`, `tarefas_abertas` e `habitos_hoje`. Registrar em um agente dá a ele acesso de leitura aos seus dados.
- `crates/estudy-ui-kit`: Design System em `Iced` (`0.14.0`) com 9 fontes estáticas OFL (`Shaping::Advanced`), 5 presets em modo Claro/Escuro validados em contraste WCAG 2.2 AA, 17 ícones ilustrados multi-cor com variante para Modo Escuro (`illustrated_svg_themed`) + 89 ícones de linha `1.75px`, curva Bézier no `SparklineCanvas`, `HeatmapGrid` anual e primitivos suaves.
- `crates/estudy-ui`: interface MVU com barra lateral única (`216px` / `58px` com micro-rótulos), `Ctrl+K`, Início em três colunas personalizáveis (kanban, `Seu dia`, relógio e jardim), Tarefas (`Semana` | `Calendário` | `Kanban` fluido), Hábitos, Segundo Cérebro, Agenda (`8fr / 4fr`), **Estudos** (`4fr / 8fr`, `Ctrl+6`), **Estante** (`7fr / 5fr`, `Ctrl+7`), Modo Foco e Ajustes.
- `apps/estudy-desktop`: binário principal com backend único `wgpu` (`--version`), persistência SQLite v2 em lote, escrita seletiva (*dirty tracking* + *soft delete*), descoberta automática de players MPRIS (`org.mpris.MediaPlayer2.*`), captura de telas via `--screenshot` / `--subview` (usada por [scripts/estudy_ui_mcp.py](./scripts/estudy_ui_mcp.py)) e logs diários em JSON.
- `apps/estudy-preview`: sandbox visual conectado diretamente às telas reais de `estudy-ui` (alternância `Telas Reais | UI Kit`, rotas, temas e viewports `Fluido`, `1360×840` e `950×960`).

O próximo ciclo (`v0.9.0`) traz Jardim/Pets/Loja e escrita pelo MCP, seguido de backup na nuvem (`v0.10.0`). Veja o plano completo em [ROADMAP.md](./ROADMAP.md) e o guia visual em [DESIGN.md](./DESIGN.md).

---

## Benchmarks & Consumo Medido (`v0.8.0`)

Medições coletadas após o build `release` (`wgpu` ativo por padrão) via `scripts/bench_and_validate.sh --quiet`:

| Métrica | Valor Medido | Limite / Referência |
| :--- | :--- | :--- |
| **Memória privada (`RssAnon`)** | **`24,52 MiB`** | Meta `< 45 MiB` |
| **`VmRSS` (c/ driver GPU `wgpu`)** | `100,79 MiB` | Processo + bibliotecas gráficas |
| **Inicialização (`boot_ms`)** | **`27 ms`** | Janela desktop completa |
| **CPU nos 2s iniciais** | `260 ms` (~`13%`) | Estável em repouso |
| **Binário `estudy-desktop` (`release`)** | `25,04 MiB` (`estudy-preview`: `21,43 MiB`) | Strip + `lto = "thin"` |
| **Suíte `cargo test --release`** | **`0,99 s`** (40 suítes) | **171/171 testes** passando |

---

## Documentação Adicional

- [DESIGN.md](./DESIGN.md) — Sistema visual, tipografia, layout e os 5 presets de tema WCAG 2.2 AA.
- [ROADMAP.md](./ROADMAP.md) — Entregas planejadas da `v0.0.1` à `v1.0.0`.
- [CHANGELOG.md](./CHANGELOG.md) — Histórico de alterações e comparações por versão.
- [docs/architecture/c4-overview.md](./docs/architecture/c4-overview.md) — Visão de contexto, contêineres e fronteiras de dependência.
- [docs/adr/](./docs/adr/) — Registros de decisões arquiteturais (MADR).
