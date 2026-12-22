# `estudy-ui`

## Propósito
Implementa a interface MVU do **eStudy** desacoplada de janela (`EstudyApp`), com moldura limpa sem Topbar global nem segunda sidebar, barra lateral esquerda (`58px` fixo $\leftrightarrow$ `216px` em overlay sem reflow), Barra de Comando (`Ctrl+K`) e módulos fluidos com manipulação direta.

## Contrato Público
- `EstudyApp`, `AppMessage`, `AppEffects`, `ActiveOverlay`, `AppRoute`: shell raiz testável sem abrir janela gráfica, com `ClockPort` injetado (`effective_content_width`), `update_with_effects` declarativo para evitar I/O em eventos de cursor, overlays exclusivos via `ActiveOverlay` e pilha previsível da tecla `Esc`.
- `shell/` (`sidebar.rs`, `top_bar.rs`, `overlays.rs`) & `shared/`: trilho compacto (`58px` com marca `e`) $\leftrightarrow$ barra sobreposta (`216px`) com os ícones nas mesmas posições e `Painel`, tema e `Ajustes` no rodapé, com badges fornecidos pelas fatias donas (`nav_badge`), pílula discreta do Pomodoro em rotas secundárias e utilitários transversais compartilhados sem imports cruzados entre fatias.
- `features::home` (`view.rs`, `layout.rs`, `dial.rs`, `wallpaper.rs`, `hills.rs`, `hover.rs`, `popup.rs` + `cards/{banner,kanban,day,reading,side}.rs`): faixa superior e três colunas, compostas via `HomeDeskEvent` + `Element::map`. As preferências (`HomePrefs`) e o clima (`WeatherSnapshot`) são só dados aqui; ler o arquivo e consultar a rede fica no desktop.
- `features::projects` (`Tarefas`), `features::habits` (incl. `popup.rs`), `features::second_brain` (`NotesGraphProgram` com `canvas::Cache` e layout em cache), `features::calendar` (estado dos compromissos, formulário e gaveta `Hoje`; a grade do mês fica em `projects/month.rs`), `features::studies`, `features::bookshelf` (dona do cache de `image::Handle` de capas `2:3`), `features::focus` (`popup.rs` + `dial.rs` com o relógio `PomodoroDial`) e `features::settings`.

## Testes
```bash
cargo test -p estudy-ui
```
Inclui *smoke tests* em `tests/view_smoke.rs` cobrindo `app.view()` em todas as rotas, estados de carga, overlays, presets e escalas `FontScale`.

## Folga do texto

Recuos vêm de `INSET_*` e `SPACE_*`, conforme [DESIGN.md](../../DESIGN.md) §2.1.
