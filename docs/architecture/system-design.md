# System Design (Projeto de Sistemas) — eStudy

Especificação arquitetural completa do **eStudy (`v0.8.2`)**: fluxo de execução em tempo real, modelo de dados `SQLite WAL + FTS5`, concorrência lock-free de áudio, garantias de integridade e diagnóstico de coesão entre módulos.

> Para tokens visuais, tipografia, catálogo de grafos e usabilidade de interface, consulte [DESIGN.md](../../DESIGN.md).

---

## 1. Arquitetura em Camadas e Fluxo de Dados

O sistema separa **estado puro de interface (`estudy-ui`)**, **regras de negócio puras (`estudy-domain`)** e **adaptadores de I/O (`estudy-storage`, `estudy-audio`)**, orquestrados pelo *Composition Root* `DesktopShell` (`apps/estudy-desktop/src/main.rs`):

```mermaid
flowchart LR
    Event["Entrada (Teclado / Mouse / Tick 1s)"] --> App["EstudyApp::update\n(MVU Puro)"]
    App -->|"dirty_ids / pending_sessions"| Sync["DesktopShell::flush_dirty\n(Write-Behind Transacional)"]
    Sync -->|"BEGIN IMMEDIATE"| DB[("SQLite WAL + FTS5\n(Single-Writer)")]
    App -->|"dsp_track, volume, muted, playing"| AudioBridge["AudioController::apply\n(Atômicos Lock-Free)"]
    AudioBridge --> AudioThread["Thread cpal\n(DspSynthesizer -24 LUFS)"]
    App --> View["EstudyApp::view\n(Iced wgpu sRGB)"]
```

### Garantias de Desempenho e Orçamento de Memória
- **Teto de RAM privada (`RssAnon`):** `<= 45 MiB` (medição contínua em `scripts/bench_and_validate.sh`).
- **Renderização GPU por padrão (`wgpu`):** `9` fontes TrueType estáticas em cache e handles SVG em `LazyLock`. Gráficos pesados (`HeatmapGrid`, `SparklineCanvas`, `SubjectStudyBarsCanvas`) invalidam geometria apenas quando o hash de dados, tema ou dimensões muda.
- **Segurança em tempo de compilação:** `unsafe_code = "forbid"` em todo o workspace; `unwrap_used`, `expect_used` e `panic` sob aviso restrito em `Cargo.toml`.

---

## 2. Pipeline de Execução, Persistência e Concorrência

### 2.1 Persistência `SQLite WAL` e *Dirty-Tracking*
- A UI muta estado em memória de forma síncrona (`0 ms` de bloqueio percebido) e marca apenas os IDs alterados em conjuntos `BTreeSet<EntityId>` (`dirty_*`, `deleted_*`, `pending_sessions`).
- O `DesktopShell` drena esses lotes via `take_dirty_*` e persiste em transações SQLite WAL (`rusqlite`), evitando `SELECT/UPDATE` a cada tecla digitada.
- **Resiliência:** antes de aplicar novas migrações (`schema_migrations`), o `estudy-storage` gera backup automático do `.db`. A busca global (`Ctrl+K`) consulta o índice `FTS5` (`notes_fts` com tokenizador `unicode61 remove_diacritics 2`).

### 2.2 Subsistema de Áudio Procedural (`estudy-audio`)
- O áudio é sintetizado em tempo real em torno de `-24 LUFS` (`Silence`, `Rain`, `Wind`, `Sea`, `Fireplace`, `BrownNoise`) sem arquivos MP3/WAV em disco.
- A comunicação entre a UI e a callback `cpal` ocorre exclusivamente via `AudioCommandState` (`AtomicU8` / `AtomicBool`), garantindo zero alocação e zero mutex no thread de áudio. Caso o sistema não tenha dispositivo de áudio ativo, o controlador degrada silenciosamente (`silent_fallback`).

### 2.3 Cadeia Criptográfica da Carteira (`wallet_ledger`)
- Lançamentos de recompensa (`pomodoro_focus` com mínimo `MINIMUM_REWARDABLE_FOCUS_MINUTES = 15`, `daily_checkin`, etc.) exigem `idempotency_key` única e formam uma cadeia encadeada por `seq`, `prev_hash` e assinatura `hmac_sig` (`HMAC-SHA256`), impedindo edição manual silenciosa do saldo local.

---

## 3. Modelo de Dados e Entidades Principais

```mermaid
erDiagram
    local_profiles ||--o{ wallet_ledger : "possui cadeia HMAC"
    local_profiles ||--o{ daily_checkins : "registra streak"
    projects_v2 ||--o{ project_tasks : "agrupa"
    tasks ||--o{ project_tasks : "vincula"
    tasks ||--o{ task_checklist_items : "contem"
    habits ||--o{ habit_logs : "marca dias"
    study_subjects ||--o{ spaced_reviews : "agenda 1/7/14/30d ou FSRS"
    study_subjects ||--o{ flashcards : "pratica Active Recall"
    study_subjects ||--o{ error_notebook : "registra erros"
    study_subjects ||--o{ study_sessions : "acumula minutos"
    books ||--o{ book_reading_logs : "avanca paginas"
    books ||--o{ book_quotes : "salva citacoes"
    bookshelves ||--o{ bookshelf_items : "organiza"
    notes ||--o{ note_revisions : "versiona"
```

---

## 4. Fluxos Críticos do Sistema

### 4.1 Sessão Pomodoro + Áudio + Captura Pós-Sessão
```mermaid
sequenceDiagram
    participant U as Usuário
    participant UI as FocusState (MVU)
    participant DSP as AudioController
    participant DB as SQLite WAL

    U->>UI: Seleciona preset (15/3, 25/5, 50/10, Custom) e trilha DSP
    U->>UI: Clica Iniciar (FocusMessage::Start)
    UI->>DSP: apply(track, volume, muted=false, playing=true)
    loop A cada 1 segundo (TickSeconds)
        UI->>UI: Decrementa PomodoroTimer monotônico
    end
    UI->>UI: Ao zerar, abre PostSessionCaptureDraft e pausa áudio
    U->>UI: Salva modalidade/questões/nota (SavePostSession)
    UI->>DB: Grava FocusSessionDraft + StudySessionRecord + recompensa HMAC (se >= 15m)
```

### 4.2 Segundo Cérebro e Grafo de Conexões
- Conexões entre notas são derivadas dinamicamente por `compute_note_connections` e `connected_notes_for`:
  1. Referência explícita `[[Título da Nota]]` no corpo Markdown (`NoteLinkReason::Wikilink`).
  2. Tags compartilhadas sem distinção de maiúsculas (`NoteLinkReason::SharedTag`).
- O posicionamento visual (`layout_graph_nodes_for`) executa 32 iterações determinísticas de força (atração em arestas, repulsão entre pares, gravidade central ponderada pelo grau do nó e contenção dentro das margens seguras do `Canvas`).

---

## 5. Auditoria de Coesão Arquitetural (Estado Atual e Próximos Passos)

1. **Fonte Única de Verdade na Home (`HomeViewProps` + `home_desk_layout_plan`):** a tela `Início` consome os estados reais das 7 fatias (`projects`, `habits`, `brain`, `calendar`, `focus`, `studies`, `bookshelf`) em três colunas sob a faixa superior (`200/112/104`), com `home_fixed_schedule_slots` filtrando tarefas Kanban da agenda fixa e o widget compartilhado `book_cover` (`2:3`) reutilizado entre `Início` e `Estante`.
   - *Dívida mapeada:* `HomeDashboardData` ainda mantém 5 campos legados da `v0.1.0` (`today_items`, `projects`, `focus_items`, `mood_week`, `pinboard`) para preservar testes históricos (`home_and_palette.rs`). Recomenda-se deprecar e remover esses campos em uma milestone de limpeza dedicada antes da `v1.0.0`.
2. **Barra Superior nas Rotas Secundárias (`view_top_shell_bar`):** fora da `Início`, a barra superior exibe apenas uma pílula compacta antes dos controles de janela (`25:00 · Focar · Expandir`), abrindo o card completo sob demanda ou exibindo a pílula flutuante durante blocos em execução.
3. **Descoberta MPRIS e Busca de Capas (`estudy-desktop`):** o módulo `spotify.rs` varre destinos ativos `org.mpris.MediaPlayer2.*` no barramento D-Bus e `EstudyApp::take_pending_book_cover_fetch` enfileira automaticamente a busca de capas para todos os livros sem imagem em cache.
4. **Escrita por agentes (`estudy-mcp`):** passa pelos serviços de `estudy-app`, exige a permissão de Ajustes e fica no `mcp_audit_log`. O app confere `PRAGMA data_version` uma vez por segundo em uma linha de execução própria e só recarrega as listas quando outro programa gravou ([ADR-0005](../adr/0005-agent-writes.md)).
5. **Senha (`PasswordLock` em `estudy-app`):** só o resumo Argon2id fica no banco. Ela protege a tela, não os arquivos: o banco não é cifrado, e um agente já conectado continua lendo. Restaurar uma cópia mantém a senha atual. Quem esquece roda `estudy-desktop --remover-senha`.
6. **Atualização (`updates.rs`):** o app confere e troca os próprios programas ([ADR-0006](../adr/0006-binary-and-updates.md)).
