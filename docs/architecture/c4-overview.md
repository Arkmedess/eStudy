# Arquitetura C4 e Fronteiras do Workspace — eStudy

Este documento descreve como os módulos do **eStudy (`v0.13.0`)** se organizam em um grafo acíclico direcionado (DAG) sem ciclos de dependência, seguindo **Arquitetura Hexagonal (Ports & Adapters)** combinada com **Fatias Verticais MVU** na camada de interface.

---

## 1. Nível 1 — Contexto de Sistema

```mermaid
graph TD
    User["Usuário (Estudante / Pesquisador)"]
    AI["Agente de IA Externo"]
    App["eStudy Desktop (Binário Rust + Iced wgpu)"]
    MCP["estudy-mcp (stdio)"]
    DB[("SQLite Local WAL + FTS5")]
    Audio["Saída de Áudio do SO (cpal, -24 LUFS)"]
    Copies["Cópias de Segurança (.db)"]
    GitHub["GitHub Releases"]

    User -->|"Usa interface Iced, Ctrl+K"| App
    App -->|"Lê e grava em transações WAL"| DB
    App -->|"Envia comandos atômicos lock-free"| Audio
    AI -->|"Invoca ferramentas via stdio"| MCP
    MCP -->|"Lê; grava só com a permissão da pessoa"| DB
    App -->|"Copia, exporta e restaura"| Copies
    App -->|"Procura versão nova, sem enviar dados"| GitHub
```

---

## 2. Nível 2 — Topologia do Cargo Workspace (`v0.13.0`)

Os dez pacotes ativos no workspace (`Cargo.toml`) respeitam estritamente a inversão de dependências em direção ao núcleo puro **`estudy-domain`**:

```mermaid
flowchart TB
    Desktop["apps/estudy-desktop\n(Composition Root, SQLite Sync, Áudio, --screenshot)"]
    Preview["apps/estudy-preview\n(Sandbox de UI Kit + Telas Reais)"]
    McpBin["apps/estudy-mcp\n(Servidor stdio, grava com permissão)"]
    Services["crates/estudy-app\n(Um serviço por módulo)"]
    Phone["apps/estudy-phone\n(Flutter, Android)"]
    Bridge["crates/estudy-bridge\n(Converte tipos para o Dart)"]

    UI["crates/estudy-ui\n(Shell, Shared, Fatias Donas com API Interna e Element::map)"]
    UIKit["crates/estudy-ui-kit\n(EstudyTheme, 7 Presets WCAG AA, 9 Fontes, 18 IllustratedIcon, 100 Icon, Canvas)"]

    Domain["crates/estudy-domain\n(Entidades, ClockPort, EventBusPort, FSRS, Cadeia HMAC)"]
    Storage["crates/estudy-storage\n(rusqlite WAL, FTS5, Migrações v1 a v5, Repositórios)"]
    Audio["crates/estudy-audio\n(Síntese DSP Procedural + Canal Lock-Free)"]

    Phone --> Bridge
    Bridge --> Services
    Bridge --> Domain

    Desktop --> UI
    Desktop --> UIKit
    Desktop --> Services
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
    McpBin --> Services
    McpBin --> Domain
    Services --> Storage
    Services --> Domain
```

---

## 3. Regras de Fronteira

1. **`estudy-domain` é puro:** zero dependências de `rusqlite`, rede, sistema de arquivos ou `Iced`. Recebe tempo via `ClockPort` e notifica efeitos pós-commit via `EventBusPort`.
2. **`estudy-storage` depende apenas de `estudy-domain`:** encapsula SQLite em modo WAL, `FTS5` e migrações com backup automático sem vazar detalhes SQL para a UI.
3. **`estudy-ui` depende apenas de `estudy-domain` e `estudy-ui-kit`:** toda a interface MVU (`EstudyApp`) roda em memória sem GPU ou banco aberto nos testes de fluxo.
4. **`estudy-app` expõe um serviço por módulo** sobre `estudy-storage` e devolve os tipos do domínio, para servir também ao app de celular ([ADR-0007](../adr/0007-phone-app-stack.md)); o `estudy-mcp` só chama esses serviços, com o banco em modo somente leitura nas consultas. Gravar exige a preferência `agent.writes`, conferida a cada pedido, e deixa registro em `mcp_audit_log` (veja o [ADR-0005](../adr/0005-agent-writes.md)).
5. **Horário de parede:** `ClockPort::now` entrega a hora local no tipo `DateTime<Utc>`, sem conversão de fuso.
6. **`apps/estudy-desktop` é o *Composition Root* da interface:** sincroniza lotes pendentes (`take_dirty_*`) da UI para os repositórios SQLite e propaga estado de áudio para o `AudioController`.
