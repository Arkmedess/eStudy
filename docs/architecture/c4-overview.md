# Arquitetura C4 e Fronteiras do Workspace — eStudy

Este documento descreve como os módulos do **eStudy (`v0.7.0`)** se organizam em um grafo acíclico direcionado (DAG) sem ciclos de dependência, seguindo **Arquitetura Hexagonal (Ports & Adapters)** combinada com **Fatias Verticais MVU** na camada de interface.

---

## 1. Nível 1 — Contexto de Sistema

```mermaid
graph TD
    User["Usuário (Estudante / Pesquisador)"]
    AI["Agente de IA Externo (Planejado v0.8.0)"]
    App["eStudy Desktop (Binário Rust + Iced wgpu)"]
    MCP["estudy-mcp (Servidor stdio · Planejado v0.8.0)"]
    DB[("SQLite Local WAL + FTS5")]
    Audio["Saída de Áudio do SO (cpal -16 LUFS)"]
    Cloud["Pasta de Nuvem do Usuário (Snapshot .db · Planejado v0.9.0)"]

    User -->|"Usa interface Iced, Ctrl+K e Ctrl+M"| App
    App -->|"Lê e grava em transações WAL"| DB
    App -->|"Envia comandos atômicos lock-free"| Audio
    AI -.->|"Invoca Tools/Resources via stdio"| MCP
    MCP -.->|"Compartilha casos de uso de domínio"| DB
    App -.->|"Exporta snapshot limpo e Markdown"| Cloud
```

---

## 2. Nível 2 — Topologia do Cargo Workspace (`v0.7.0`)

Os sete pacotes ativos no workspace (`Cargo.toml`) respeitam estritamente a inversão de dependências em direção ao núcleo puro **`estudy-domain`**:

```mermaid
flowchart TB
    Desktop["apps/estudy-desktop\n(Composition Root, SQLite Sync, Áudio, --screenshot)"]
    Preview["apps/estudy-preview\n(Sandbox de UI Kit + Telas Reais)"]
    McpBin["apps/estudy-mcp [Planejado v0.8.0]\n(Servidor stdio)"]

    UI["crates/estudy-ui\n(Shell, Shared, Fatias Donas com API Interna e Element::map)"]
    UIKit["crates/estudy-ui-kit\n(EstudyTheme, 5 Presets WCAG AA, 9 Fontes, 18 IllustratedIcon, 93 Icon, Canvas)"]

    Domain["crates/estudy-domain\n(Entidades, ClockPort, EventBusPort, FSRS, Cadeia HMAC)"]
    Storage["crates/estudy-storage\n(rusqlite WAL, FTS5, Migrações v1/v2, Repositórios)"]
    Audio["crates/estudy-audio\n(Síntese DSP Procedural + Canal Lock-Free)"]

    Desktop --> UI
    Desktop --> UIKit
    Desktop --> Storage
    Desktop --> Audio
    Desktop --> Domain

    Preview --> UI
    Preview --> UIKit
    Preview --> Domain
    UI --> UIKit
    UI --> Domain

    Storage --> Domain
    Audio --> Domain
    McpBin -.-> Storage
    McpBin -.-> Domain
```

---

## 3. Regras de Fronteira

1. **`estudy-domain` é puro:** zero dependências de `rusqlite`, rede, sistema de arquivos ou `Iced`. Recebe tempo via `ClockPort` e notifica efeitos pós-commit via `EventBusPort`.
2. **`estudy-storage` depende apenas de `estudy-domain`:** encapsula SQLite em modo WAL, `FTS5` e migrações com backup automático sem vazar detalhes SQL para a UI.
3. **`estudy-ui` depende apenas de `estudy-domain` e `estudy-ui-kit`:** toda a interface MVU (`EstudyApp`) roda em memória sem GPU ou banco aberto nos testes de fluxo.
4. **`apps/estudy-desktop` é o único *Composition Root*:** sincroniza lotes pendentes (`take_dirty_*`) da UI para os repositórios SQLite e propaga estado de áudio para o `AudioController`.
