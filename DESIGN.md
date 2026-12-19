# Design System — eStudy

Documento oficial de arquitetura visual, tokens, tipografia estática, iconografia, catálogo de grafos/visualizações, planejamento da tela inicial e auditoria de usabilidade do **eStudy** (`Iced 0.14` com renderização `wgpu` sRGB por padrão e fallback `cpu`).

---

## 1. Arquitetura Visual, Janela Limpa e Princípios Permanentes

O eStudy adota uma estética editorial acolhedora e tátil: foco em superfícies calmas do tema, criação direta em 1 linha sem trocar de tela e camadas flutuantes que sempre fecham ao clicar fora. Todas as telas adaptam colunas e barras de filtro para monitores amplos (`1360×840`+) e janelas lado a lado (`950×960`).

### 1.1 Seis Princípios Permanentes de Usabilidade e Densidade

Estas seis regras governam todas as telas atuais e os próximos módulos (`Jardim & Pets` e `Loja`):

1. **Superfícies calmas do tema:** usar `bg`, `surface_soft`, `panel` e `card` como base, reservando `CategoryColor` para ícones, filetes e indicadores pontuais, sem placas grandes em cores chapadas saturadas nem decorações vazias.
2. **Fechamento externo obrigatório (`click-outside` + `Esc`):** todo modal, gaveta, barra lateral expandida em overlay, paleta `Ctrl+K`, menu de contexto, painel de notificações, popup rápido ou balão deve isolar cliques internos com `iced::widget::opaque` sobre um fundo `mouse_area` e responder ao `Esc` uma camada por vez.
3. **Zero reflow na navegação lateral (`Sidebar Overlay`):** o trilho recolhido (`58px`) permanece fixo na base; ao expandir para `216px` (`Ctrl+B` ou `[◧]`), a barra lateral flutua em camada sobreposta com sombra e fundo esmaecido, mantendo `effective_content_width` constante e evitando quebra ou colisão de cartões.
4. **Captura básica em 1 linha (`inline-first`), detalhes sob demanda:** ações cotidianas têm campo direto de 1 linha (`Enter` salva na hora), deixando modais completos apenas para detalhamento opcional.
5. **Aproveitamento total da janela (`Split-View` sem modais desnecessários):** módulos densos de escrita, leitura, estudo e agenda usam painéis divididos em altura cheia (lista retrátil à esquerda + palco principal amplo à direita), empilhando em coluna única abaixo de `960px` (`680px` no Segundo Cérebro).
6. **Repouso limpo:** não repetir caixas tracejadas vazias (`"Arraste para cá"`) nem selos óbvios de estado padrão; áreas de soltura e ações secundárias aparecem apenas durante a interação.

---

## 2. Tokens Semânticos, Escala Espacial, Tipografia e Iconografia

### 2.1 Escala Espacial e Raios Concêntricos (`crates/estudy-ui-kit/src/theme.rs`)

- **Espaçamentos (grade base de `4px`):** `SPACE_1` (`4px`), `SPACE_2` (`8px`), `SPACE_3` (`12px`), `SPACE_4` (`16px`), `SPACE_5` (`20px`), `SPACE_6` (`24px`), `SPACE_8` (`32px`).
- **Dimensões estruturais:** `SIDEBAR_COMPACT_WIDTH` (`58px`), `SIDEBAR_WIDTH` (`216px`), `TOPBAR_HEIGHT` (`50px`).
- **Raios concêntricos:** `RADIUS_DRAWER` (`20px`), `RADIUS_CARD` (`16px`), `RADIUS_PANEL` (`12px`), `RADIUS_CONTROL` (`10px`), `RADIUS_CHIP` (`6px`), `RADIUS_PILL` (`999px`).
- **Regra de concentricidade:** elementos internos dentro de um cartão (`16px` + `padding: 16px`/`20px`) usam `RADIUS_CONTROL` (`10px`) ou `RADIUS_CHIP` (`6px`), nunca o mesmo raio externo.

### 2.2 Tipografia Estática Embutida e Escala Ajustável (`crates/estudy-ui-kit/src/fonts.rs`)

- **9 fontes TrueType estáticas** embarcadas no binário, sempre modeladas com `Shaping::Advanced` via `shaped_text`:
  - **`Newsreader 16pt`** (`Regular`, `Medium`, `Italic` real): títulos editoriais (`FONT_SIZE_XL` `20px` em cabeçalhos de cartão, `FONT_SIZE_2XL` `26px`, `FONT_SIZE_DISPLAY` `36px`) e subtítulos em itálico na mesma linha de base.
  - **`DM Sans`** (`Regular`, `Medium`, `SemiBold`, `Bold`): interface, botões, formulários e leitura (`FONT_SIZE_XS` `12.5px` — piso mínimo legível para metadados e badges, `FONT_SIZE_SM` `13.5px`, `FONT_SIZE_BASE` `14.5px`, `FONT_SIZE_MD` `15.5px`, `FONT_SIZE_LG` `17px`).
  - **`JetBrains Mono`** (`Regular`, `Medium`): cronômetros (`36px` no card `Foco` da Home, `FONT_SIZE_TIMER` `44px` em popups, `FONT_SIZE_HERO_TIMER` `54px` em tela cheia), contadores, datas, porcentagens e `#tags`.
- **Escala de Fonte Configurável pelo Usuário (`FontScale` em `Ajustes`):** além da base ampliada (`1.0x`), o usuário pode escolher entre `Compacta` (`92%`), `Confortável` (`100%`, padrão), `Grande` (`112%`) e `Ampliada` (`124%`), aplicada via `EstudyTheme::fs(base_px)` em toda a interface.

### 2.3 Iconografia em 2 Camadas (`crates/estudy-ui-kit/src/icons.rs`)

- **`IllustratedIcon` (18 SVGs multi-cor em cache):** módulos da sidebar, Foco/Pomodoro (`IllustratedIcon::Focus`), períodos do dia, prioridades e medalhão do mascote **Mochi**. O helper `illustrated_svg_themed` adapta traços escuros (`#2B241E`) automaticamente no Modo Escuro.
- **`Icon` (93 SVGs monoline `1.75px`):** traços limpos em `12px–24px` (`Timer`, `Headphones`, `Volume2`/`VolumeX`, `TrendingUp`, `Brain`, `PanelLeft`, `LayoutGrid`, etc.).

> Para arquitetura de software, fluxo MVU, SQLite WAL e áudio DSP, consulte [docs/architecture/system-design.md](./docs/architecture/system-design.md).

### 2.4 Os 5 Presets de Tema (10 Variações Verificadas em WCAG 2.2 AA)

Todas as combinações preservam contraste mínimo `>= 4.5:1` verificado por `crates/estudy-ui-kit/tests/ui_kit_contracts.rs`.

| Preset | Modo | `accent` | `on_accent` | `bg` | `panel` | `card` | Contraste `accent/panel` |
| :--- | :---: | :--- | :--- | :--- | :--- | :--- | :---: |
| **1. Oliva Orgânico** *(Padrão)* | Light | `#374c3b` | `#ffffff` | `#f6f3ec` | `#e8e3d8` | `#ffffff` | `7.26:1` |
| **1. Oliva Orgânico** | Dark | `#b2c9a8` | `#10120f` | `#10120f` | `#161915` | `#222720` | `9.98:1` |
| **2. eStudy Menta** | Dark | `#86efac` | `#07080a` | `#07080a` | `#0e1016` | `#181b24` | `13.54:1` |
| **2. eStudy Menta** | Light | `#0f612e` | `#ffffff` | `#f4f7fa` | `#e8eff6` | `#ffffff` | `6.54:1` |
| **3. Cyber Minimalist** | Dark | `#4cc9ff` | `#040711` | `#050814` | `#0b1224` | `#141e36` | `9.86:1` |
| **3. Cyber Minimalist** | Light | `#025e91` | `#ffffff` | `#eff6ff` | `#dfedfc` | `#ffffff` | `5.86:1` |
| **4. Solar Amber** | Dark | `#fcc738` | `#0e0b08` | `#0e0b08` | `#17120d` | `#241d15` | `11.84:1` |
| **4. Solar Amber** | Light | `#84380a` | `#ffffff` | `#fef8ec` | `#f9edd1` | `#ffffff` | `7.08:1` |
| **5. Velvet Sakura** | Dark | `#f786c0` | `#0d080b` | `#0d080b` | `#160e13` | `#23171e` | `8.25:1` |
| **5. Velvet Sakura** | Light | `#aa1452` | `#ffffff` | `#faf5f7` | `#f7e2ee` | `#ffffff` | `5.82:1` |

---

## 3. Catálogo Oficial de Grafos e Visualizações de Dados (`Canvas`)

Toda visualização de dados no eStudy é desenhada em `iced::widget::canvas` com cores derivadas exclusivamente do `EstudyTheme` ativo (`accent`, `surface_soft`, `border_subtle`, `card`, `CategoryColor`).

| Visualização | Struct / Local | Uso | Regras Visuais & Interação |
| :--- | :--- | :--- | :--- |
| **Grafo de Conhecimento** | `NotesGraphProgram` (`second_brain/view.rs`) | Segundo Cérebro (`Grafo`) e card direto na `Início` | Layout `layout_graph_nodes_for` por atração ao longo de arestas (`[[wikilink]]` e `#tags`) + repulsão entre nós e gravidade central proporcional ao grau. Suporta **pan natural arrastando com o mouse**, **zoom no scroll** e clique direito/meio para centralizar; no hover em um nó específico, destaca exclusivamente o nó e suas conexões, esmaecendo os demais (`0.18`) e ocultando rótulos não conectados ao estilo Obsidian. |
| **Sparkline de Constância** | `SparklineCanvas` (`estudy-ui-kit/src/sparkline.rs`) | `Início` (`Constância · 14 dias`) e `Estudos` (`Ritmo`) | Curva Bézier cúbica suave com preenchimento em gradiente vertical (`0.14` de opacidade), guias horizontais tracejadas (`0.25 / 0.5 / 0.75`), ponto final destacado e cache de geometria invalidado por hash de valores, cor e dimensões. |
| **Anel de Foco / Pomodoro** | `FocusRingProgram` (`focus/view.rs`) | Card `Bloco de Foco & Som` (`94px`) e `Modo Foco` (`276px`) | Trilha circular em `surface_soft`, anel contínuo sutil em `Idle` (`is_idle`), arco proporcional em execução e marcações horárias exibidas quando `dim > 116px`. |
| **Onda Sonora DSP** | `DspWaveformProgram` (`focus/view.rs`) | Card `Foco` em rotas secundárias / popup (`22px` altura) | Forma de onda acústica minimalista refletindo a trilha DSP selecionada (`Silêncio`, `Chuva Marrom`, `Vento Rosa`, `Drone Quente`, `Alfa 10 Hz`), em `accent` quando tocando e neutra em repouso. |
| **Terrário Botânico** | `GardenBedProgram` (`home/garden_canvas.rs`) | `Início` -> `Jardim & Enfeites` (`88..106px` altura) | Canteiro estilo Forest com halo atmosférico, grama em camadas, 5 estágios visuais ligados aos ciclos focados (`Semente Plantada` a `Floresta Mágica`) e enfeites alternáveis (`Mochi` ilustrado, `Pedra Zen`, `Lanterna`, `Cogumelos`). |
| **Seletor Radial de Módulos** | `RadialArcProgram` (`radial_launcher.rs`) | Overlay global (`Ctrl+M` ou trilho lateral) | Anel circular em 7 setores anulares (`76px..194px`) com `IllustratedIcon`s ao redor de um núcleo central informativo e atalhos `Ctrl+1..7`. |
| **Heatmap Anual (365d)** | `HeatmapGrid` (`estudy-ui-kit/src/heatmap.rs`) | Resumo anual de atividade (`53 × 7`) | Grade vetorial em lote com 5 níveis de intensidade (`0..=4`), cantos suaves e `canvas::Cache` por hash de dias, preset, modo e tamanho para manter renderização em 60–144 FPS. |
| **Barras por Matéria** | `SubjectStudyBarsCanvas` (`studies/analytics_canvas.rs`) | `Estudos -> Desempenho` | Barras horizontais proporcionais com trilho `surface_soft`, preenchimento por `CategoryColor` da matéria e rótulos tabulares em `JetBrains Mono`. |

---

## 4. Planejamento de Organização da Tela Inicial (`Início` — "Fluxo Guiado")

### 4.1 Grade Responsiva em Largura Total (`top_strip` + Duas Alas `5fr / 7fr`)

Em larguras desktop (`>= 1180px`), a tela `Início` ocupa **100% da largura disponível** (sem teto fixo de `1420px`) para equilibrar captura rápida, execução de foco e conhecimento:

```text
+---------------------------------------------------------------------------------------+
| [58px] | SÁBADO, 12 DE DEZEMBRO        [Ctrl+K] [Mód] [Tarefa|Nota|Comp] [_____] [+] |
| [ e ]  | Boa noite, Estudante                                                         |
|        |------------------------------------------------------------------------------|
| Início | (1) Seu dia no tempo [08:00..20:00]       | HÁBITOS DE HOJE (4/4)            |
| Estud. | [Livre 1h][09:00][Livre 4h][14:00...][L.] | [✓ Leitura · 5d] [✓ Acad. · 1d]  |
| Taref. |-------------------------------------------+----------------------------------|
| Agend. | [5fr] (2) Bloco de Foco & Som             | [7fr] (3) Segundo Cérebro        |
| Céreb. |  ╭────╮ Em foco: ...                      | [Grafo 226..268px] | [Nota + Ed.]|
| Estan. |  │25:00│ [25/5 | 50/10 | 15/3]     Pausa   |                    |            |
| Hábit. |  ╰────╯ [     ▶ Iniciar agora     ] [↻]   |--------------------+-------------|
|        |  [Som de Foco | Música]        -16 LUFS   | LEITURA (6fr)      | JARDIM (4fr) |
|        |  [Silêncio][Chuva][Vento][Drone][Alfa]    | +----+ [LENDO]     | [Terrário]   |
|        |-------------------------------------------| |2:3 | Título      | Nível Forest |
|        | PLANO DE HOJE                             | |84-  | Autor  [▶] | [Mochi][Ped] |
|        | [Matéria da vez · ▶ Estudar]              | |94px|            | [Lant.][Cog] |
|        | COMPROMISSOS FIXOS / JANELA LIVRE         | +----+             |              |
| Tema   | AÇÕES PARA FAZER (checklist + ▶ foco)     |                    |              |
| Ajust. +-------------------------------------------+--------------------+--------------+
```

### 4.2 Diretrizes dos Cartões Principais (`Foco`, `Plano de Hoje`, `Leitura`, `Jardim` e Mesa)

- **Faixa Superior (`DayTimeline` + `Habits`):** card horizontal único unindo a régua `1 Seu dia no tempo` (`08:00..20:00`, `FillPortion(16)`) sem bordas internas com divisor fino e as pílulas translúcidas de `Hábitos` (`FillPortion(10)`).
- **Card Foco (`view_home_pomodoro_card_with_audio`):** layout horizontal enxuto e leve (`94×94` no anel contínuo em repouso, `22px` no relógio, ação `▶ Iniciar` na mesma linha de `25/5 | 50/10 | 15/3 | Pausa`) e controle `[Som de Foco | Música]` direto abaixo de um divisor fino, sem caixas aninhadas.
- **Card Plano de Hoje (`view_home_daily_plan_card`):** integra a faixa sem borda da `Matéria` do ciclo, os compromissos de horário fixo em linhas abertas (`home_fixed_schedule_slots`, filtrando tarefas Kanban), janela livre tracejada, ações executáveis e resumo de projetos em telas altas, acompanhando a altura útil da janela (`content_height`).
- **Card Segundo Cérebro (`view_home_brain_card`):** ocupa o topo da ala direita (`7fr`, ~56% da altura útil das alas, `graph_h >= 222px`), usando painéis sem borda dupla (`soft_surface_borderless_style`) para o grafo e o resumo da nota.
- **Card Leitura (`view_home_last_book_card`):** ocupa `6fr` na base direita acompanhando a altura inferior da ala, com `book_cover` em proporção `2:3` (`84..112px` na Home, `40×60` na lista da Estante e `80×120` no Companion).
- **Card Jardim & Enfeites (`view_home_garden_card`):** ocupa `4fr` na base direita com prévia em `Canvas` expansível (`88..210px`) que avança de `Semente Plantada` a `Floresta Mágica` e alterna `Mochi`, `Pedra Zen`, `Lanterna` e `Cogumelos`.

---

## 5. Pilha de Camadas (`Z-Index`) e Os 5 Estados de UI

### 5.1 Ordem de Sobreposição em `EstudyApp::view`

1. **Base (`row![trilho 58px, palco]`):** nunca sofre reflow.
2. **Toast `Desfazer`:** canto inferior esquerdo com margem fixa a partir do trilho `58px`.
3. **Barra lateral expandida (`216px`):** renderizada em overlay com fundo esmaecido (`0.16` alpha); fecha ao clicar fora, ao pressionar `Esc` ou ao navegar para qualquer rota.
4. **Balão contextual do Mochi:** canto inferior esquerdo quando a barra lateral está recolhida.
5. **Gaveta `Hoje`:** painel direito com foco em agenda do dia.
6. **Popups rápidos (`QuickPopup`):** Nota rápida da Home, Hábitos ou Foco rápido.
7. **Seletor Radial de Módulos (`Ctrl+M`):** anel circular em overlay com fechamento externo.
8. **Notificações** e **Paleta de Comandos (`Ctrl+K`)** no topo absoluto.

### 5.2 Cobertura dos 5 Estados Obrigatórios

- **Loading / Empty / Error:** tratados explicitamente em `view_home`, `view_notes_list_pane`, `view_note_workspace_stage` e `view_notes_graph_workspace` com ações de recuperação ou criação imediata.
- **Overflow / Partial:** empilhamento responsivo abaixo de `900px` (`Início`) e `680px` (`Segundo Cérebro`), truncamento controlado nos nós do grafo (`22` chars) e `wrap()` em filtros/chips de som/tags.
- **Success / Populated:** feedback visual imediato em seleção, conclusão de tarefas e áudio DSP.

---

## 6. Auditoria de Usabilidade e Coesão do Sistema

### Pontos Coesos Validados
- **Fluxo direto entre módulos:** tarefas, matérias do ciclo e livros na Estante possuem disparo `▶` direto para o Pomodoro sem troca manual de contexto.
- **Captura sem fricção:** barra unificada na `Início`, adição inline em `Tarefas` e captura rápida em `Segundo Cérebro` obedecem à regra *inline-first*.
- **Segundo Cérebro integrado:** a escrita em papel limpo (`card`), leitura Markdown, faixa clicável de conexões (`[[wikilink]]` e `#tag`) e o grafo em altura cheia conectam captura e revisão sem modais extras.

### Pontos de Atenção e Evolução Concluída / Planejada
1. **Barra superior em repouso nas rotas secundárias (`view_top_shell_bar`):** entregue na `v0.7.1` como gatilho discreto no topo direito (`25:00 · Focar · Expandir`) com abertura sob demanda e ativação automática da pílula flutuante durante ciclos em andamento.
2. **Autocomplete de `[[wikilink]]`:** ao digitar `[[` no editor do Segundo Cérebro, oferecer sugestão inline dos títulos existentes para acelerar a criação do grafo de conhecimento.
3. **Limpeza dos campos legados em `HomeDashboardData`:** remover os 5 campos herdados da `v0.1.0` (`today_items`, `projects`, `focus_items`, `mood_week`, `pinboard`) em uma entrega dedicada após atualizar os testes legados.
4. **Economia e Loja do `Jardim & Enfeites` (`v0.8.0`):** conectar a prévia visual da `Início` à persistência real de inventário, moedas HMAC e pets no SQLite.
