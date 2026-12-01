# eStudy

Aplicativo desktop local-first de produtividade pessoal em **Rust**, reunindo **Início Pessoal, Tarefas (Semana por Períodos, Calendário e Kanban), Hábitos, Segundo Cérebro, Agenda, Estudos, Estante de Leituras, Foco/Áudio e Gamificação leve** em um único binário nativo com memória privada alvo abaixo de **45 MiB (`RssAnon`)** e aceleração **`wgpu` (`sRGB`)** ativa por padrão.

> **Status atual:** `v0.6.4` — Superfícies calmas, fechamento ao clicar fora em todos os modais/popups (`opaque` + backdrop), captura em 1 linha na `Início` (`7fr / 5fr`), criação inline em `Tarefas`/`Agenda`/`Hábitos`, `Segundo cérebro` em Split-View de altura cheia, persistência **SQLite v2**, binário `--version` e **`RssAnon = 30,51 MiB` (`25 ms` de boot)**.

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
- `crates/estudy-ui`: interface MVU com barra lateral única (`216px` / `58px`), `Ctrl+K`, Home `7fr / 5fr` com captura em 1 linha sem trocar de rota, Tarefas (`Semana` 5 dias úteis | `Calendário` | `Kanban` com criação inline e `Sem dia` retrátil), Hábitos, Segundo Cérebro em Split-View, Agenda em `8fr / 4fr`, Modo Foco e Ajustes.
- `apps/estudy-desktop`: binário principal com aceleração GPU `wgpu` por padrão (`RssAnon = 30,51 MiB`, `--version`), persistência SQLite v2, escrita seletiva (*dirty tracking* + *soft delete*), captura de telas via `--screenshot` / `--subview` (usada por [scripts/estudy_ui_mcp.py](./scripts/estudy_ui_mcp.py)) e logs diários em JSON.
- `apps/estudy-preview`: sandbox visual com dados de exemplo para testar layouts, temas e ícones ilustrados isoladamente.

Os próximos ciclos entregam Estudos e Estante (`v0.7.0`), servidor MCP nativo e Jardim/Pets/Loja (`v0.8.0`). Veja o plano completo em [ROADMAP.md](./ROADMAP.md) e o guia visual em [DESIGN.md](./DESIGN.md).

---

## Benchmarks & Consumo Medido (`v0.6.4`)

Medições coletadas após o build `release` (`wgpu` ativo por padrão) via `scripts/bench_and_validate.sh` e `measure_rss_memory.py` (`--warmup 2 --runs 5`):

| Métrica | Valor Medido | Limite / Referência |
| :--- | :--- | :--- |
| **Memória privada (`RssAnon`)** | **`30,51 MiB`** | Meta `< 45 MiB` |
| **`VmRSS` (c/ driver GPU `wgpu`)** | `133,97 MiB` (`VmHWM: 133,97 MiB`) | Processo + bibliotecas gráficas |
| **Inicialização (`boot_ms`)** | **`25 ms`** | Janela desktop completa |
| **CPU nos 2s iniciais / Threads** | `270 ms` (~`13,5%`) / `38` threads | Estável em repouso |
| **Binário `estudy-desktop` (`release`)** | `21,81 MiB` (`estudy-preview`: `16,85 MiB`) | Strip + `lto = "thin"` |
| **Suíte `cargo test --release` (5×)** | Média **`855,61 ms`** · Mediana `815,26 ms` (σ `102,65 ms`) | **88/88 testes** passando |

---

## Documentação Adicional

- [DESIGN.md](./DESIGN.md) — Sistema visual, tipografia, layout e os 5 presets de tema WCAG 2.2 AA.
- [ROADMAP.md](./ROADMAP.md) — Entregas planejadas da `v0.0.1` à `v1.0.0`.
- [CHANGELOG.md](./CHANGELOG.md) — Histórico de alterações e comparações por versão.
- [docs/architecture/c4-overview.md](./docs/architecture/c4-overview.md) — Visão de contexto, contêineres e fronteiras de dependência.
- [docs/adr/](./docs/adr/) — Registros de decisões arquiteturais (MADR).
