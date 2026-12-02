# eStudy

Aplicativo desktop local-first de produtividade pessoal em **Rust**, reunindo **Início Pessoal, Tarefas (Semana por Períodos, Calendário e Kanban), Hábitos, Segundo Cérebro, Agenda, Estudos, Estante de Leituras, Foco/Áudio e Gamificação leve** em um único binário nativo com memória privada alvo abaixo de **45 MiB (`RssAnon`)** e aceleração **`wgpu` (`sRGB`)** ativa por padrão.

> **Status atual:** `v0.7.0` — Módulos completos de **Estudos** (ciclo contínuo, revisões `1/7/14/30d` e `FSRS`, flashcards, caderno de erros e gráficos em `Canvas`) e **Estante de Leituras** (*Reader Companion*, prateleiras, citações e sorteio `TBR`), integrados ao Split-View com superfícies calmas, `SQLite` e **`RssAnon = 30,56 MiB` (`24 ms` de boot)**.

---

## Como começar (Desenvolvimento)

### Pré-requisitos
- **Rust** `1.89+` (Edition 2024) com `rustfmt` e `clippy`

### Comandos principais

```bash
# Executar o aplicativo desktop (aceleração GPU wgpu sRGB ativa por padrão, 60–144 FPS)
cargo run -p estudy-desktop

# Executar em modo somente CPU opcional (tiny-skia)
cargo run -p estudy-desktop --no-default-features --features cpu

# Executar a sandbox visual para inspecionar temas e componentes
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
- `crates/estudy-ui-kit`: Design System em `Iced` (`0.14.0`) com 9 fontes estáticas OFL (`Shaping::Advanced`), 5 presets em modo Claro/Escuro validados em contraste WCAG 2.2 AA, 17 ícones ilustrados multi-cor com variante para Modo Escuro (`illustrated_svg_themed`) + 89 ícones de linha `1.75px`, curva Bézier no `SparklineCanvas`, `HeatmapGrid` anual e primitivos suaves.
- `crates/estudy-ui`: interface MVU com barra lateral única (`216px` / `58px`), `Ctrl+K`, Home `7fr / 5fr`, Tarefas (`Semana` | `Calendário` | `Kanban`), Hábitos, Segundo Cérebro, Agenda (`8fr / 4fr`), **Estudos** (`4fr / 8fr`, `Ctrl+6`), **Estante** (`7fr / 5fr`, `Ctrl+7`), Modo Foco e Ajustes.
- `apps/estudy-desktop`: binário principal com aceleração GPU `wgpu` por padrão (`RssAnon = 30,56 MiB`, `--version`), persistência SQLite v2 em lote, escrita seletiva (*dirty tracking* + *soft delete*), captura de telas via `--screenshot` / `--subview` (usada por [scripts/estudy_ui_mcp.py](./scripts/estudy_ui_mcp.py)) e logs diários em JSON.
- `apps/estudy-preview`: sandbox visual com dados de exemplo para testar layouts, temas e ícones ilustrados isoladamente.

Os próximos ciclos entregam servidor MCP nativo e Jardim/Pets/Loja (`v0.8.0`), seguidos de backup na nuvem (`v0.9.0`). Veja o plano completo em [ROADMAP.md](./ROADMAP.md) e o guia visual em [DESIGN.md](./DESIGN.md).

---

## Benchmarks & Consumo Medido (`v0.7.0`)

Medições coletadas após o build `release` (`wgpu` ativo por padrão) via `scripts/bench_and_validate.sh` e `measure_rss_memory.py` (`--warmup 2 --runs 5`):

| Métrica | Valor Medido | Limite / Referência |
| :--- | :--- | :--- |
| **Memória privada (`RssAnon`)** | **`30,56 MiB`** | Meta `< 45 MiB` |
| **`VmRSS` (c/ driver GPU `wgpu`)** | `133,91 MiB` (`VmHWM: 133,91 MiB`) | Processo + bibliotecas gráficas |
| **Inicialização (`boot_ms`)** | **`24 ms`** | Janela desktop completa |
| **CPU nos 2s iniciais / Threads** | `330 ms` (~`16,5%`) / `38` threads | Estável em repouso |
| **Binário `estudy-desktop` (`release`)** | `22,19 MiB` (`estudy-preview`: `16,85 MiB`) | Strip + `lto = "thin"` |
| **Suíte `cargo test --release` (5×)** | Média **`780,67 ms`** · Mediana `780,67 ms` (σ `5,46 ms`) | **99/99 testes** passando |

---

## Documentação Adicional

- [DESIGN.md](./DESIGN.md) — Sistema visual, tipografia, layout e os 5 presets de tema WCAG 2.2 AA.
- [ROADMAP.md](./ROADMAP.md) — Entregas planejadas da `v0.0.1` à `v1.0.0`.
- [CHANGELOG.md](./CHANGELOG.md) — Histórico de alterações e comparações por versão.
- [docs/architecture/c4-overview.md](./docs/architecture/c4-overview.md) — Visão de contexto, contêineres e fronteiras de dependência.
- [docs/adr/](./docs/adr/) — Registros de decisões arquiteturais (MADR).
