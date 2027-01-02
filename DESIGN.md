# Design System — eStudy

Documento oficial de arquitetura visual, tokens, tipografia estática, iconografia, catálogo de grafos/visualizações, planejamento da tela inicial e auditoria de usabilidade do **eStudy** (`Iced 0.14` com renderização `wgpu` sRGB).

---

## 1. Arquitetura Visual, Janela Limpa e Princípios Permanentes

O eStudy adota uma estética editorial acolhedora e tátil: foco em superfícies calmas do tema, criação direta em 1 linha sem trocar de tela e camadas flutuantes que sempre fecham ao clicar fora. Todas as telas adaptam colunas e barras de filtro para monitores amplos (`1360×840`+) e janelas lado a lado (`950×960`).

### 1.1 Seis Princípios Permanentes de Usabilidade e Densidade

Estas seis regras governam todas as telas atuais e os próximos módulos:

1. **Superfícies calmas do tema:** usar `bg`, `surface_soft`, `panel` e `card` como base, reservando `CategoryColor` para ícones, filetes e indicadores pontuais, sem placas grandes em cores chapadas saturadas nem decorações vazias.
2. **Fechamento externo obrigatório (`click-outside` + `Esc`):** todo modal, gaveta, barra lateral expandida em overlay, paleta `Ctrl+K`, menu de contexto, painel de notificações, popup rápido ou balão deve isolar cliques internos com `iced::widget::opaque` sobre um fundo `mouse_area` e responder ao `Esc` uma camada por vez.
3. **Zero reflow na navegação lateral (`Sidebar Overlay`):** o trilho recolhido (`58px`) permanece fixo na base; ao expandir para `216px` (`Ctrl+B` ou `[◧]`), a barra lateral flutua em camada sobreposta com sombra e fundo esmaecido, mantendo `effective_content_width` constante e evitando quebra ou colisão de cartões.
4. **Captura básica em 1 linha (`inline-first`), detalhes sob demanda:** ações cotidianas têm campo direto de 1 linha (`Enter` salva na hora), deixando modais completos apenas para detalhamento opcional.
5. **Aproveitamento total da janela (`Split-View` sem modais desnecessários):** módulos densos de escrita, leitura, estudo e agenda usam painéis divididos em altura cheia (lista retrátil à esquerda + palco principal amplo à direita), empilhando em coluna única abaixo de `960px`.
6. **Repouso limpo:** não repetir caixas tracejadas vazias (`"Arraste para cá"`) nem selos óbvios de estado padrão; áreas de soltura e ações secundárias aparecem apenas durante a interação.

---

## 2. Tokens Semânticos, Escala Espacial, Tipografia e Iconografia

### 2.1 Escala Espacial e Raios Concêntricos (`crates/estudy-ui-kit/src/theme.rs`)

- **Espaçamentos (grade base de `4px`):** `SPACE_1` (`4px`), `SPACE_2` (`8px`), `SPACE_3` (`12px`), `SPACE_4` (`16px`), `SPACE_5` (`20px`), `SPACE_6` (`24px`), `SPACE_8` (`32px`).
- **Dimensões estruturais:** `SIDEBAR_COMPACT_WIDTH` (`58px`), `SIDEBAR_WIDTH` (`216px`), `TOPBAR_HEIGHT` (`50px`).
- **Raios concêntricos:** `RADIUS_DRAWER` (`20px`), `RADIUS_CARD` (`16px`), `RADIUS_PANEL` (`12px`), `RADIUS_CONTROL` (`10px`), `RADIUS_CHIP` (`6px`), `RADIUS_PILL` (`999px`).
- **Regra de concentricidade:** elementos internos dentro de um cartão (`16px` + `padding: 16px`/`20px`) usam `RADIUS_CONTROL` (`10px`) ou `RADIUS_CHIP` (`6px`), nunca o mesmo raio externo.

#### Folga do texto

Texto nunca encosta na borda nem no limite de um fundo colorido. Use os recuos nomeados (`estudy-ui-kit/src/theme.rs`):

| Onde | Token | Vertical × horizontal |
| :--- | :--- | :--- |
| Bloco (painel, cartão grande) | `INSET_BLOCK` | `16` × `16` |
| Coluna estreita (dia, quadro) | `INSET_COLUMN` | `12` × `8` |
| Cartão de item | `INSET_CARD` | `12` × `14` |
| Compromisso, faixa, campo e botão com texto | `INSET_CHIP` | `10` × `14` |

- Só selos de uma palavra (`agora`, `40%`, contadores) usam menos.
- Se não couber, reduza o texto exibido ou a quantidade de colunas, nunca o recuo.
- Entre linhas do mesmo item, `SPACE_1`; entre itens, `SPACE_2`; entre blocos, `SPACE_3` ou mais.
- Confira em `1366×768`, onde as colunas são mais estreitas.

### 2.2 Tipografia Estática Embutida e Escala Ajustável (`crates/estudy-ui-kit/src/fonts.rs`)

- **9 fontes TrueType estáticas** embarcadas no binário, sempre modeladas com `Shaping::Advanced` via `shaped_text`:
  - **`Newsreader 16pt`** (`Regular`, `Medium`, `Italic` real): títulos editoriais (`FONT_SIZE_XL` `20px` em cabeçalhos de cartão, `FONT_SIZE_2XL` `26px`, `FONT_SIZE_DISPLAY` `36px`) e subtítulos em itálico na mesma linha de base.
  - **`DM Sans`** (`Regular`, `Medium`, `SemiBold`, `Bold`): interface, botões, formulários e leitura (`FONT_SIZE_XS` `12.5px` — piso mínimo legível para metadados e badges, `FONT_SIZE_SM` `13.5px`, `FONT_SIZE_BASE` `14.5px`, `FONT_SIZE_MD` `15.5px`, `FONT_SIZE_LG` `17px`).
  - **`JetBrains Mono`** (`Regular`, `Medium`): cronômetros (`FONT_SIZE_DISPLAY` no `Relógio` da Início, `FONT_SIZE_TIMER` `44px` em popups, `FONT_SIZE_HERO_TIMER` `54px` em tela cheia), contadores, datas, porcentagens e `#tags`.
- **Escala de Fonte Configurável pelo Usuário (`FontScale` em `Ajustes`):** além da base ampliada (`1.0x`), o usuário pode escolher entre `Compacta` (`92%`), `Confortável` (`100%`, padrão), `Grande` (`112%`) e `Ampliada` (`124%`), aplicada via `EstudyTheme::fs(base_px)` em toda a interface.

### 2.3 Iconografia em 2 Camadas (`crates/estudy-ui-kit/src/icons.rs`)

- **`IllustratedIcon` (18 SVGs multi-cor em cache):** módulos da sidebar, Foco/Pomodoro (`IllustratedIcon::Focus`), períodos do dia, prioridades e medalhão do mascote **Mochi**. O helper `illustrated_svg_themed` adapta traços escuros (`#2B241E`) automaticamente no Modo Escuro.
- **`Icon` (93 SVGs monoline `1.75px`):** traços limpos em `12px–24px` (`Timer`, `Headphones`, `Volume2`/`VolumeX`, `TrendingUp`, `Brain`, `PanelLeft`, `LayoutGrid`, etc.).

> Para arquitetura de software, fluxo MVU, SQLite WAL e áudio DSP, consulte [docs/architecture/system-design.md](./docs/architecture/system-design.md).

### 2.4 Os 10 Presets de Tema (20 Variações Verificadas em WCAG 2.2 AA)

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
| **6. Lavanda** *(Loja)* | Light | `#56408a` | `#ffffff` | `#f5f3fa` | `#e4dff0` | `#ffffff` | `6.46:1` |
| **6. Lavanda** | Dark | `#bfa9f0` | `#120e1f` | `#0f0d15` | `#15121e` | `#221e30` | `8.92:1` |
| **7. Barro** *(Loja)* | Light | `#8a3f26` | `#ffffff` | `#f7f1ea` | `#eadccd` | `#fffdfb` | `5.54:1` |
| **7. Barro** | Dark | `#eea383` | `#170d08` | `#130e0b` | `#19130f` | `#271e18` | `8.94:1` |
| **8. Aquário** *(Loja, lendário)* | Light | `#0b5a75` | `#ffffff` | `#e0f3f6` | `#d6eef2` | `#fbfeff` | `6.35:1` |
| **8. Aquário** | Dark | `#6fdfe8` | `#04161f` | `#061a27` | `#091f2c` | `#0f2c3c` | `10.77:1` |
| **9. Carta náutica** *(Loja, lendário)* | Light | `#8c2f20` | `#ffffff` | `#f2e4c3` | `#edddb8` | `#fdf6e3` | `6.15:1` |
| **9. Carta náutica** | Dark | `#e8b76a` | `#1b1207` | `#17110a` | `#1d150d` | `#2c2116` | `9.79:1` |
| **10. Fliperama** *(Loja, lendário)* | Light | `#8a1c78` | `#ffffff` | `#efe9fb` | `#e6ddf8` | `#ffffff` | `6.38:1` |
| **10. Fliperama** | Dark | `#7de8ff` | `#0b0720` | `#0e0924` | `#150e35` | `#20174f` | `12.96:1` |

---

Cada tema também muda as peças abaixo. Nenhuma troca texto, posição ou área de clique.

| Tema | Enfeite (`motif.rs`) | Cena da Início (`scene.rs`) | Relógio (`ClockFace`) |
| :--- | :--- | :--- | :--- |
| Jardim de oliva | Folha | Colinas | Marcas |
| Beira-mar | Onda | Mar com farol e veleiro | Anel liso |
| Noite de estudo | Estrela | Cidade à noite | Órbita |
| Café da tarde | Grão de café | Balcão com janela | Cozinha |
| Cerejeira | Pétala | Cerejeiras em flor | Flor |
| Lavanda | Pétala | Colinas | Anel liso |
| Barro | Folha | Colinas | Marcas |
| Aquário | Bolha | Recife com peixes | Bolhas |
| Carta náutica | Rosa dos ventos | Mapa com navio na rota | Rosa dos ventos |
| Fliperama | Coração de pontos | Cidade de néon | Ficha |

- O enfeite entra no fundo da janela, ao lado dos títulos (`view_garnish`) e na ponta das barras (`progress_track`).
- Também seguem o tema: a forma dos ícones de área (`tile_radius`) e o raio de cartões e botões.
- Os três lendários têm moldura de cartão própria (`card_style`), textura de fundo própria (`shell/backdrop.rs`) e letra de título própria: use `title_font` com `title_size` e `heading_font` com `heading_size`, nunca a fonte direto.
- Aurora e Fliperama são cenas noturnas também no tema claro (`Scene::is_night`). O texto por cima usa `theme.over_scene`; o miolo do relógio, `theme.within_clock` e `clock_core`.
- Cada cena lendária tem um movimento só dela em `motion.rs`: `Curtain`, `Sail` e `Hop`. Parada, nenhuma pede quadros.
- Cena e relógio podem ser trocados à parte em Ajustes › Aparência.
- As tábuas da estante (Início e Leitura) seguem o tema ou uma cor própria (`ShelfWood`), vinda da Loja.
- `ThemePreset::ALL` são os temas do app; `PAID`, os da Loja. O botão de trocar tema só passa pelos primeiros.
- Desenho em SVG com cantos redondos cobre os cantos com a cor de trás (`covered_corners`); recortar deixa um fio escuro na curva.

### 2.5 Componentes de Tela (`crates/estudy-ui-kit/src/layout.rs`)

O kit oferece `section_card`, `action_button` (`Primary`, `Secondary`, `Quiet`), `list_row` e `empty_state`, com a densidade escolhida pela largura (`Density::for_width`). Cartões têm a altura do conteúdo, sem borda e com sombra suave. Na barra lateral estreita há só ícones (o nome aparece na dica) e o fundo é o da janela.

---

## 3. Catálogo Oficial de Grafos e Visualizações de Dados (`Canvas`)

Toda visualização de dados no eStudy é desenhada em `iced::widget::canvas` com cores derivadas exclusivamente do `EstudyTheme` ativo (`accent`, `surface_soft`, `border_subtle`, `card`, `CategoryColor`).

| Visualização | Struct / Local | Uso | Regras Visuais & Interação |
| :--- | :--- | :--- | :--- |
| **Mapa de ligações** | `LinkMap` (`studies/map.rs`) | Estudos · Caderno | O assunto no centro e, em volta, páginas citadas, cartões, erros e livros. Clicar em um ponto abre o item. |
| **Sparkline de Constância** | `SparklineCanvas` (`estudy-ui-kit/src/sparkline.rs`) | `Estudos` (`Ritmo`) | Curva Bézier cúbica suave com preenchimento em gradiente vertical (`0.14` de opacidade), guias horizontais tracejadas (`0.25 / 0.5 / 0.75`), ponto final destacado e cache de geometria invalidado por hash de valores, cor e dimensões. |
| **Anel de Foco / Pomodoro** | `PomodoroDial` (`focus/dial.rs`) | Mini anel (`78px`) e `Modo Foco` (`34%` da altura da janela, entre `260px` e `420px`) | Anel contínuo com trilha em `text_muted` translúcido; ponteiro visível mesmo em 0%. Foco enche em `accent`, pausado congela em `warning`, pausa curta esvazia em `success`. Uma marca por minuto do bloco (maior a cada 5) quando o diâmetro passa de `240px`. |
| **Onda Sonora DSP** | `DspWaveformProgram` (`focus/view.rs`) | Card `Foco` em rotas secundárias / popup (`22px` altura) | Forma de onda acústica minimalista refletindo a trilha DSP selecionada (`Silêncio`, `Chuva`, `Vento`, `Mar`, `Lareira`, `Ruído marrom`), em `accent` quando tocando e neutra em repouso. |
| **Relógio da Início** | `home/dial.rs`; os ilustrados, `estudy-ui-kit/src/clock_face.rs` | `Início` → `Relógio` (`260px` a `324px`) | Mostrador com 60 marcas, arco de progresso com ponta arredondada e halo enquanto o foco corre. A planta escolhida, o tempo e o alvo ficam no miolo. |
| **Canteiros** | `estudy-ui-kit/src/garden_view.rs`, `garden_art.rs` e `plants.rs` | `Jardim`, cartão da `Início` e relógio do Foco | Cena em perspectiva montada em SVG e guardada em cache por tamanho, luz e plantas. 13 espécies em 4 tamanhos, conforme os minutos do bloco. A luz segue a hora e o mês; no tema escuro é sempre noite. |
| **Papel de parede** | `home/wallpaper.rs` | Faixa superior da `Início` | `Colinas` (`home/hills.rs`) com sol (lua, estrelas e vaga-lumes no escuro), nuvens, pássaros, duas serras, mata, lago, arvoredo e flores, ou `Papel` pautado, só com cores do tema. |
| **Heatmap Anual (365d)** | `HeatmapGrid` (`estudy-ui-kit/src/heatmap.rs`) | Resumo anual de atividade (`53 × 7`) | Grade vetorial em lote com 5 níveis de intensidade (`0..=4`), cantos suaves e `canvas::Cache` por hash de dias, preset, modo e tamanho para manter renderização em 60–144 FPS. |
| **Barras por Matéria** | `SubjectStudyBarsCanvas` (`studies/analytics_canvas.rs`) | `Estudos -> Desempenho` | Barras horizontais proporcionais com trilho `surface_soft`, preenchimento por `CategoryColor` da matéria e rótulos tabulares em `JetBrains Mono`. |

---

## 4. Organização da Tela Inicial (`Início`)

Faixa superior e três colunas, até `1800px` de largura:

1. **Faixa (`192px`):** saudação, um cartão com a data por extenso (`22 de dezembro de 2026, Terça-feira`) sobre os hábitos do dia, captura de `420px` no centro exato da faixa (as laterais têm a mesma largura) e clima. Fundo do tema por padrão, ou `Colinas`, `Mar`, `Cidade`, `Café`, `Cerejeiras`, `Papel` e `Sem fundo`, mais os da Loja. O pet senta na borda de baixo quando sobra espaço (`home/pet_perch.rs`). O clima só é buscado depois que o usuário informa uma cidade.
2. **Colunas (proporção `200/112/104`):**
   - `Tarefas`: kanban `A fazer`, `Fazendo` e `Feito`, com cartões que se arrastam (mão aberta/fechada, cartão erguido e espaço `Solte aqui`). Abaixo, `Leitura` e `Finanças` lado a lado.
   - `Seu dia`: `Ficou para trás` (tarefas vencidas e compromissos de ontem por confirmar) e a agenda de hoje.
   - `Pomodoro` com a planta no centro e `Jardim` com os seis últimos blocos do dia.
3. **Preferências:** a Início não tem botão de personalizar. Fundo, blocos visíveis e ordem das colunas ficam em Ajustes › Aparência; a cidade do clima, em Ajustes › Seu dia. Gravado em `home_prefs.txt`, ao lado do banco. `A fazer` e `Fazendo` têm `Adicionar`, que vira um campo ali mesmo.

Com menos de `1040px` tudo vira uma coluna, sem papel de parede. Em telas baixas a página rola.

- **Detalhes sob demanda:** o clique abre a janela de detalhes (`home/popup.rs`). O `Seu dia` é uma linha do tempo (`46px` por hora): compromissos em blocos proporcionais com horário e duração, o que está acontecendo com selo `agora` e barra de andamento, e `+ marcar às 10:00` ao passar o mouse num horário vazio.
- **Barra do topo:** o compromisso atual ou o próximo fica no centro, a `12px` do alto; os controles de janela ficam à direita, sem fundo, alinhados à borda da faixa. `Painel` e claro/escuro ficam no rodapé da barra lateral.
- **Moldura da janela:** o app não pede a barra do sistema (`shell/window_frame.rs`). O espaço livre do topo move a janela e maximiza com dois cliques; as bordas (`4px`, cantos de `10px`) mudam o tamanho e somem com a janela maximizada.
- **Fundo:** folhinhas, brilhos e grãos, um por célula de `58px` (`shell/backdrop.rs`); o céu das cenas é azul claro.
- **Abrir o módulo:** botão de `30px` com seta, do tamanho do ícone do título e alinhado à borda direita do cartão; ao passar o mouse, ganha a cor da área.
- **Charme:** cada bloco tem título com ícone de traço (`Icon`) na cor da área, sobre fundo pastel opaco (`CategoryColor::chip`, `icon_tile`, `heading`). Cor identifica área ou item, nunca é só enfeite.
- **Pomodoro e Jardim:** o mostrador acompanha a coluna (`248px` a `296px`) e a planta cresce junto. O cartão do Jardim mostra seis canteiros e abre a tela inteira; abaixo vêm os ciclos, os minutos em foco e um trecho de barra por ciclo da meta.
- **Cores ilustrativas:** céu, colinas, folhas, prateleira e sol vêm de `EstudyTheme::landscape()` e `sun_color()`; são mais vivas que as cores de texto e não servem para texto.
- **Cartões do kanban:** faixa da cor do projeto no topo, barra de progresso em `Fazendo` e título riscado em `Feito`.
- **Leitura:** capa de pé numa prateleira sobre fundo pastel (abre a `Estante`), título em serifa, posição, percentual em selo, barra e os botões `Ler agora` e avanço rápido. Abaixo de `1500px` os rótulos encurtam (`Ler`, `+10`, `Pág.`). Divide o rodapé com `Finanças` em `6/5`.
- **Finanças:** valor livre no mês, o olho que esconde os valores, barra do que já tem destino e as duas próximas contas. Sem lançamentos, convida a começar.

---

### Tarefas · Semana
Cabeçalho em uma linha (ícone da área, título, visão, período, captura rápida, `Nova`). À esquerda, `Ficou para trás` e `Sem dia`; hoje ocupa a coluna larga, por período. Cada dia tem a barra das 07:00 às 23:00 e o total livre. Compromissos aparecem em todos os dias; a sobra de cada coluna é área de `+ adicionar`, visível sob o ponteiro, e `Sua semana` soma as horas livres. Cores da rotina: `Faculdade` lavanda, `Trabalho` ardósia, `Estudo` ocre, `Exercício` terracota, outros compromissos coral, livre sálvia.

### Tarefas · Mês
Grade de segunda a domingo ocupando a altura toda, com compromissos (menos a rotina) e tarefas em etiquetas e `+n` para o excedente. À direita, o dia escolhido: barra de ocupação, tempo livre, `+ Compromisso`, `+ Tarefa` e as listas do dia. Substitui a antiga tela `Agenda`.

**Prazo e dia de fazer.** São dados separados: a tarefa mora no dia de fazer; o dia da entrega ganha uma etiqueta tracejada com bandeira, e `Prazos perto` lista os próximos 14 dias.

**Rotina.** Grade de sete colunas das 7h às 23h (`routine_grid.rs`, em `Canvas`), de meia em meia hora. Bloco cheio ocupa o tempo; bloco só com contorno (`Posso estudar`) deixa o tempo livre. O escolhido ganha contorno de acento em todos os dias, e a edição à direita vale na hora, sem botão de salvar.

**Revisão e Fechar o dia.** A revisão usa três colunas (passado, decidir, próxima semana), duas abaixo de `1180px`. `Fechar o dia` é uma janela em duas partes: hoje à esquerda, amanhã em ardósia à direita, que já mostra as tarefas mandadas para lá. Nada muda antes do botão final, e nenhuma resposta é obrigatória. Na Início, convite e prioridades dividem uma faixa de `48px` sob a paisagem, que só existe quando há o que mostrar. A lua no título de `Seu dia` abre o fechamento a qualquer hora, e até as 4h ele ainda fala do dia anterior. A janela só lista os hábitos que estavam sem marcar; tarefa sem destino continua onde está. Dia fechado vira um resumo na mesma faixa.

O play de uma tarefa só abre a escolha da duração (15, 25 ou 50 min); nada começa antes. O foco começa sem sair da tela.

No topo das telas fora da `Início`, o cronômetro é uma cápsula única: iniciar ou pausar, o nome da tarefa e o tempo, que expande o cartão. Na `Semana`, os blocos das colunas estreitas têm todos a mesma altura.

## 4.1 Padrão de interface

**Janela e movimento.** Minimizar, maximizar e fechar são uma camada única no canto superior direito (faixa de 44px); nenhuma tela desenha os próprios, e painéis da direita começam abaixo dela. A barra lateral aberta só fecha a pedido. Animações duram cerca de 110ms (abrir a barra, trocar de tela) e só existem quadros extras enquanto algo se move.

Vale para toda tela nova ou redesenhada.

### Moldura e cabeçalho
Toda tela usa `shared/page.rs`: emblema e nome (`page_title`), abas ao lado, campo de uma linha (`entry_field`) e uma ação principal (`main_action`) no canto direito. `page_frame` dá as margens e `thin_scroll` a rolagem. Início e Foco são as exceções: a primeira abre com a paisagem e o segundo é só o relógio e o que o cerca.

### Altura que sobra
Janela alta não vira vazio: blocos principais crescem até um limite (linhas de Hábitos até `84px`, estante até `1,85×`) e mostram mais histórico. O que não tem o que mostrar fica do tamanho do conteúdo.

### Telas e visões
As abas da pílula são telas diferentes. Quando os mesmos dados só mudam de arranjo (Semana, Quadro e Mês nas Tarefas), o seletor de visão fica à direita, na linha dos filtros, e a tela lembra a última escolha.

### Estados de um item clicável
| Estado | Aparência | Onde |
| :--- | :--- | :--- |
| Repouso | sem contorno | todos |
| Ponteiro sobre | contorno de `1,5px` em `accent` (cartões) ou fundo `card_hover` (botões) | `shared/hover.rs::lift`, `subtle_button_style` |
| Pressionado | fundo `accent_subtle` | botões |
| Arrasto | cartão erguido, sem sombra, com vaga `Solte aqui` | kanban |

Botão nunca ignora o `status`: estilo que não muda ao passar o mouse é erro.

### Cartão-resumo (ponteiro parado por `400ms`)
`272px`, com uma faixa na cor do item (ícone e título) e, abaixo, linhas de ícone + texto (vazias somem), barra quando há andamento e o que o clique faz. Sem contorno: só a sombra. No `Seu dia`, o compromisso ganha contorno e véu na própria cor (`lift_in`), e o resumo diz quanto falta para começar ou terminar. Use `hover::hover_card` com `hover::Summary`.

### Bloco
`RADIUS_CARD`, sem borda, sombra suave, `SPACE_4` de recuo. Todo bloco tem título com ícone pastel da área (`heading`), inclusive o `Pomodoro`.

### Barra lateral
Aberta e recolhida usam as mesmas alturas (marca `42px`, item `40px`, grupo `18px`, intervalo `4px`) e o mesmo eixo de ícone (`29px`): abrir não move nenhum ícone. Rodapé: `Painel`, claro/escuro, `Ajustes` e, por último, o rosto do pet, que abre o `Perfil`.

---

## 4.2 Estudos

- **Hoje**, a aba que abre: três passos lado a lado (`1. Relembrar`, `2. Estudar`, `3. Guardar`), com o próximo em `accent`. Abaixo, a fila única do dia, do mais atrasado ao de hoje, e as matérias. A semana e as revisões dos próximos 7 dias ficam ao lado (`320px`). O tempo da fila é estimado: 2 min por assunto, meio por cartão.
- **Caderno**, o módulo que reúne Estudos e Segundo Cérebro: estante de matérias e `Soltas`
  (`210px`); o caderno aberto, com o sumário na folha esquerda (`300px`) e a
  anotação do assunto na direita; ação, assunto, placar, mapa e últimas anotações (`248px`).
  Cada coluna rola sozinha. Abaixo de `1080px` as folhas empilham e o lado desce.
- O campo do topo guarda em `Soltas` o que não tiver tempo, questões nem nome de matéria.
  Uma anotação solta vai para um assunto em `Guardar em`.
- A anotação abre formatada e um clique nela vira escrita; `Pronto` ou `Esc` volta à leitura. Citação tem barra na lateral, não fundo.
- **Diário**, aba dos Estudos: calendário e últimos dias (`276px`), a folha do dia no meio e, a partir de `1080px`, `O que aconteceu` e `Notas mexidas` ao lado (`330px`); em telas menores esses blocos descem para a coluna do calendário. A folha é uma anotação com data: não aparece em `Soltas` e só é gravada quando tem texto.
- A rota `Segundo Cérebro` (`Ctrl+4`) abre o caderno em `Soltas`.
- Mesmas peças das outras telas: cada cartão lateral tem ícone em quadrado pastel, título e contador; a próxima ação é um destaque em `accent`, como o `Focar` das Tarefas.
- A página é um índice de livro: título serifado centrado, partes, e em cada linha o nome, o pontilhado, cinco pontos de memória e a próxima revisão. A cor da matéria marca as partes, os pontos e a linha escolhida, sempre em tom pastel; `hoje` é uma etiqueta terracota.
- Os pontos seguem o intervalo da revisão: menos de 7 dias `1`, depois 7, 14, 30 e 60. Assunto sem revisão é `não visto`.
- Cadastro no alto do sumário: campo `Novo assunto` (Enter adiciona e o campo segue aberto) e
  as fichas `Entra em`, que escolhem a parte (`+ parte` cria uma). Sem escolha, o assunto entra
  na última parte.
- `Colar ementa`: um assunto por linha; uma linha como `Grafos:` abre a parte Grafos.
- A coluna direita leva a ação do assunto (`Revisar` quando vence, `▶ Estudar` nos demais), a anotação com `↑` `↓` `Renomear`, o placar, o que está ligado e o material da matéria.
- Nada solta direto sobre o fundo texturizado: cada grupo ao lado da página é um cartão.
- Placar é uma barra dividida: `success` para acerto, `danger` para erro, sempre com os números escritos ao lado.
- Registro em uma linha, com a frase abaixo do campo dizendo o que o `Enter` vai gravar. Detalhes só sob pedido.
- A revisão ocupa a aba sozinha, um item por vez, e cada avaliação mostra quando o item volta.
- **Praticar** reúne `Cartões` e `Erros`, com um seletor no alto. As duas e `Progresso` usam duas colunas `7:5`: à esquerda o trabalho da aba, à direita números e cadastro.
- Sem matérias, a aba mostra só a pergunta `O que você está estudando?`.
- Nenhum tempo de estudo é presumido: só conta o que a pessoa registrou ou o que o foco mediu.

---

## 4.3 Leitura

- Cabeçalho padrão com as abas `Estante`, `Diário`, `Trechos` e `Ritmo`; o campo aceita `p. 260` (onde parou) ou `Título — Autor` (livro novo).
- `Estante`: livro aberto em cima (capa, números, trilha com fita, duas semanas e um trecho), com o desenho da capa esmaecido no fundo. Abaixo, a `Biblioteca`: capas de frente sobre tábuas, ou em lista, com situação, prateleira, ordem e busca. À direita: hoje, mês, próximo da fila, trecho para reler e a reação do dia.
- Lendo e fila na primeira tábua, lidos depois. Fita dourada em quem está sendo lido, selo em quem foi lido, e uma vaga tracejada para cadastrar. A planta e o pet só ocupam o que sobrou da tábua.
- `Diário`: dia a dia ao lado do mês, com uma faixa por livro. `Trechos`: parede de cartões com a borda na cor do livro. `Ritmo`: ano em quadrinhos, previsão de término em linha do tempo, meta como prateleira a preencher e páginas por mês.
- O animal da estante é o pet do app (`estudy-ui-kit/src/pet.rs`), lendo.
- Capa desenhada: `book_cover` (`estudy-ui-kit/src/book_art.rs`), com oito desenhos escolhidos pelo título e cores de `EstudyTheme::book_palette`; barras e faixas usam `book_cloth`. A capa real (Open Library) substitui a desenhada e fica guardada em `2:3`, até `240px` de largura.
- `Frame::with_clip` do Iced não combina com `scale`: o que passa da borda é resolvido no próprio desenho.
- `Estante` e `Diário` cabem na janela sem rolagem a partir de `1180×700`: a biblioteca e o diário passam de página (`‹ 1 de 3 ›`), ficha e troca de capa tomam o lugar da biblioteca, e a coluna da direita mostra só os cartões que cabem.
- Nada presumido: livro novo não tem total de páginas, e a previsão só aparece com total e histórico.
- A meta anual é opcional e vive em `Ritmo`.

---

## 4.4 Práticas de desenho no Iced 0.14

- **Altura em rolagem:** `Length::Fill` dentro de um `scrollable` colapsa. Cada coluna rola por conta própria.
- **Canvas:** desenho parado vai em `canvas::Cache`, que só redesenha quando o tamanho muda ou o cache é limpo. Só o que se mexe é redesenhado a cada quadro.
- **Animação:** quadros extras só enquanto algo se mexe. Em repouso, nenhum temporizador. Entradas de tela ficam em `shell/motion.rs`: outro módulo sobe e aparece, outra aba só aparece e o Foco aparece devagar; um desenho que se move sozinho pede o próximo quadro pelo próprio `Canvas` (`request_redraw_at`), como o livro da estante, o pet e a brisa das paisagens.
- **Desligar animações** (Ajustes › Aparência) para também o pet e as paisagens.
- **Clique:** o estado pressionado tem cor própria, diferente do ponteiro parado em cima.
- **Estilos:** funções reaproveitáveis que tratam todos os estados do botão (ativo, ponteiro, pressionado, desabilitado) e recebem o tema.
- **Texto:** todo tamanho passa por `theme.fs`, inclusive `text_size` de campos e listas.
- **Ícones de cabeçalho:** `shared::hover::icon_tile`, sem copiar o bloco em cada tela.
- **Captura:** um `text_editor` pode sair vazio em `--screenshot`, porque a ferramenta força um novo layout antes de fotografar. Confirme no app antes de tratar como erro.

---

## 4.5 Hábitos

- Duas abas: `Marcar` e `Histórico`, com o cadastro numa linha no cabeçalho (`Academia 3x`, `Ler — 10 páginas`).
- `Marcar`: uma lista só, do dia escolhido. No topo, os sete dias da semana; o círculo da linha marca aquele dia e as letras à direita só mostram o que já foi feito. Sobrando altura, entram sugestões e a meta do mês.
- Ficha sempre ao lado: clicar no hábito mostra sequência, recorde, 17 semanas dia a dia e os dias da semana em que mais se faz. Nome, detalhe, meta e cor mudam ali e são gravados na hora; `Excluir` tem `Desfazer`. Nome vazio não é gravado.
- `Histórico`: o mês com o desenho de cada hábito feito, um filtro por hábito e o dia aberto ao lado para marcar o que ficou esquecido. Na meta do mês, o traço marca onde o mês anterior terminou.
- O desenho de cada hábito sai do nome (`features/habits/ideas.rs`); sem palavra conhecida, um broto.
- Sem hábitos, a tela oferece oito prontos.
- Meta por semana; a sequência conta dias no hábito diário e semanas na meta nos demais.
- `Estudar Inglês` acompanha a matéria `Inglês Técnico`: basta uma palavra em comum.
- O jardim fica fora de Hábitos.

---

## 4.6 Ajustes

- Seis abas: `Aparência`, `Pet`, `Seu dia`, `Agentes`, `Seus dados` e `Atalhos`. Toda mudança vale na hora, sem botão de salvar.
- `Aparência`: temas em miniatura, claro, escuro ou automático pelo horário, tamanho do texto, animações e textura, com prévia ao lado.
- `Pet`: nome, bicho (17 opções, dos gatos aos lendários; o que ainda não é da pessoa mostra o preço e abre a Loja), acessório, lugares em que aparece e o laço, que só cresce (`1` por tarefa, `3` por bloco de foco).
- `Seus dados`: cópias locais, exportação e restauração. Restaurar sempre pede confirmação. `Privacidade` cria, troca e tira a senha; `Versão` mostra a atual, a nova e o botão de atualizar.
- `Agentes`: os agentes encontrados no computador, cada um com `Conectar` ou `Desconectar`, a configuração para os outros, a chave que libera gravações (desligada de fábrica) e os três últimos pedidos.
- Senha: fechar uma proteção é sempre livre; abrir pede a senha. Bloqueado, o app mostra só o cartão da senha e os botões da janela.
- `Moedas e Loja`: esconde a Loja, o saldo e o aviso de moedas. Nada é apagado.
- Versão nova: aviso discreto ao lado das moedas, que leva ao cartão `Versão`. Nunca abre janela sozinho.
- Preferências ficam no banco (tabela chave e valor), então entram nas cópias.

---

## 4.7 Foco

- Parado: `Agora` e `A seguir` à esquerda, relógio no centro, `Hoje`, `Som` e `Semana` à direita. Abaixo de `1020px` as colunas empilham.
- Rodando: só o relógio, o nome da tarefa e o pet dormindo ao lado.
- Ao abrir sem tarefa, a primeira em aberto já vem sugerida, e dá para soltá-la.
- No miolo do relógio cresce a planta da próxima semente.
- Bloco interrompido registra só os minutos focados; pausas não contam.
- Ao terminar o tempo: `Continuar`, `Pular a pausa` ou `Parar por aqui`, com a opção de continuar direto nas próximas vezes. Depois de quatro blocos seguidos sem resposta, volta a perguntar.

---

## 4.8 Jardim

- Cada bloco de foco vira uma planta; os minutos definem o tamanho (`Broto` até 14, `Jovem` até 24, `Formada` até 49, `Plena` de 50 em diante).
- Bloco interrompido com 5 minutos ou mais fica no viveiro. O próximo bloco concluído leva a muda para o canteiro. Nada murcha nem se perde.
- `Jardim`: cena por dia, semana, mês e ano, a planta escolhida à direita e, embaixo, hoje, últimos 7 dias, próxima semente e a conquista mais perto.
- `Herbário`: 21 espécies em três prateleiras (`Lendárias`, `Raras` e `Comuns`), com filtro e a contagem de cada uma. Quanto mais rara, mais alto o cartão. Cada espécie tem a própria paisagem (`estudy-art/src/portrait.rs`) e é conquistada por uma regra de estudo. Semente não se compra.
- **Traço das plantas (`estudy-art/src/plants.rs`):** contorno escuro tirado da cor da própria peça, copa em camadas de luz e sombra. Peça dentro de um grupo ampliado não leva contorno: ele engrossa junto.
- **Raras e lendárias (`flora.rs`):** retrato próprio, com um fundo parado e camadas que se mexem por cima (`assets/flora`). No canteiro, a versão pequena vem de `rare_plants.rs`. A Árvore-constelação tem duas formas, pelo estágio (`Species::form`); clicar em uma na ficha troca o retrato. O cartão mostra tudo aceso e a ficha, a contagem real.
- `Ritmo`: melhores horários, tempo por assunto, o ano dia a dia, as mais plantadas e a maior.
- Abaixo de `1060px` as colunas empilham com rolagem. Nome que não cabe termina em reticências (`garden/parts.rs::one_line`).

---

## 4.9 Perfil e conquistas

- **Resumo:** a paisagem com o nome e o pet, quatro números, o mapa dos dias, as últimas medalhas e o que está em uso. `Medalhas`, `Sequência` e `Itens` são as outras abas. Abre pelo rosto do pet, no pé da barra lateral.
- **Medalha (`estudy-ui-kit/src/medal.rs`):** anel de andamento na cor da área, flor de doze pétalas e o ícone. Cinza enquanto falta, colorida quando ganha. O desenho leva a cor do cartão no fundo, senão a borda suavizada escurece; por isso o cartão não muda de cor sob o ponteiro.
- **Cores por área:** foco `Slate`, estudos `Ochre`, leitura `Lavender`, tarefas `Terracotta`, constância `Coral`, Jardim `Sage`.
- **Sequência:** dia ativo em `Sage` com broto, dia protegido em `Slate` com escudo, hoje com contorno. Dia protegido não soma nem quebra. O recorde nunca some.
- **Itens:** o do pet é um chapéu desenhado sobre o crânio (`pet/hats.rs`), com a altura própria de cada bicho (`Build::crown`); o do Jardim tem um lugar só na cena (`ornaments.rs`). Item não ganho aparece esmaecido, com o que falta.
- **Aviso:** quem conta a medalha nova é o pet; com ele desligado, o aviso comum.
- **O que é gravado:** só as medalhas ganhas, os itens em uso e as datas que nenhum outro módulo guarda. O andamento é recalculado do histórico.

---

## 4.10 Movimento do pet e das paisagens

- **Pet (`estudy-ui-kit/src/pet_motion.rs`):** uma linha do tempo por pose, igual para qualquer bicho. O tempo vira um `Moment` (passo, pálpebras, rabo, olhar, orelhas, lado) e o pet só sabe se desenhar nele; um pet novo ganha todos os movimentos de graça. Entre dois momentos nada é redesenhado.
- **Bichos (`estudy-ui-kit/src/pet/`):** cada um é um molde (`parts::Build`): corpo, crânio, focinho, rabo e onde assentam óculos e acessório. As poses (`poses.rs`) são uma só para todos. Quem quase não tem rabo abana as orelhas; o coelho é desenhado menor para as orelhas caberem no quadro, com folga para o pulo. De quatro patas (`parts::Stance`), o corpo e as patas de cá são um contorno só, as de lá ficam na sombra e a cara vira para a frente do caminho; o coelho pula em vez de andar, as aves gingam, a Nébula flutua e o axolote nada na bolha. Cada espécie tem o próprio tronco. As patas ficam em `pet/legs.rs`, por jeito de sentar (`Seat`). Capa, asas e a barriga estrelada são o `over` do molde; cachecol do pinguim e colar do Cometa são o `outfit`, que dá lugar ao acessório escolhido.
- **Sozinho:** pisca, respira dormindo, boceja, lê de um lado para o outro, comemora com as patas e anda até a planta escolhida no Jardim.
- **Com o ponteiro:** abana o rabo, levanta as orelhas, dá um pulinho, vira a folha do livro, espia de olho entreaberto se estava dormindo e olha para o ponteiro quando ele passa perto.
- **Paisagens (`estudy-ui-kit/src/motion.rs`):** a brisa sopra por `5s` ao abrir a tela e volta com o ponteiro em cima, a 30 quadros por segundo; parada, não pede quadros. Nuvens, pássaros, ondas, barco, estrelas, janelas, luminárias, fumaça, pétalas e borboletas são peças (`Actor`) sobre um fundo fixo.
- **Peça de uma cor só usa `tint`:** sem ela, a borda clara escurece na mistura com o fundo.
- **Só lugar, giro e opacidade mudam.** Mudar o tamanho faria o SVG ser desenhado de novo a cada quadro.
- **Janela sem foco:** o pet espera.

---

## 4.11 Loja

- Três abas: `Vitrine`, `Inventário` e `Extrato e check-in`. Saldo e check-in ficam no cabeçalho.
- `Vitrine`: em `Tudo`, o catálogo inteiro numa rolagem, por tipo, com uma amostra de cada e `Ver os N`. Dentro do tipo, as peças se separam por raridade, com o que está à venda na frente. Ao lado, a prévia do item clicado: tema e conjunto na janela inteira, as demais peças grandes e o pet vivo na paisagem da pessoa.
- Gastar sempre pede confirmação e mostra quanto sobra. Quando falta, diz quanto falta e em quantos dias chega no ritmo atual, sem contagem regressiva nem oferta por tempo.
- `Provar no app` veste a tela inteira e não grava nada. Uma faixa embaixo diz o que está sendo provado e traz o caminho de volta. Fechar o app ou mexer na aparência encerra a prova.
- As seções são abas de texto com um traço embaixo da atual, sem cápsulas: os cartões já trazem cor.
- Conjunto custa 25% menos no que falta comprar.
- **Raridade:** comum, rara e lendária (`estudy_domain::Rarity`). Só a raridade muda a moldura e o rótulo do cartão; rara e lendária têm movimento próprio.
- Cada conjunto traz tema, fundo, relógio, tábua e um pet; o cartão mostra o fundo, o relógio e o pet.
- Carteira que não confere: nada é apagado, os itens continuam em uso, compras e check-in param e a tela explica o que fazer.
- Saldo fora da Loja: moeda e número na barra do topo, com um ponto quando o check-in está disponível. Some no Foco em tela cheia.
- Abaixo de `1100px` as colunas empilham com rolagem. O pet não entra na barra lateral.

---

## 4.12 Finanças

- Cabeçalho padrão com o olho ao lado do nome, as abas `O mês`, `Lançamentos` e `Planejar`, o mês com setas, o campo `Mercado 84,90 ontem` e os botões `Saiu` (vermelho) e `Entrou` (verde).
- **Verde é só o que entra e vermelho só o que sai** (`success` e `danger`). Temas de gasto usam as outras cores, nunca verde; o mesmo vale para os que a pessoa cria.
- **Contas e temas próprios:** a lista é da pessoa. Poupança fica fora do `Livre`; passar de uma conta para outra não é gasto nem ganho.
- **O mês:** valor livre em serifa, com a conta que leva a ele embaixo (hoje, a receber, a pagar), e duas faixas de ícones na mesma escala, `Entra` e `Sai`. O que ainda falta é listrado; o que veio do mês anterior, cinza. À direita, `Próximos dias` com `Paguei` ou `Recebi` (vencido usa `danger`), os lugares do dinheiro e os últimos lançamentos, na quantidade que couber.
- A partir de `560px` de corpo os cartões preenchem a altura, sem rolagem; abaixo disso a página rola.
- **Saldo dia a dia** (`flow.rs`, em `Canvas`): degraus, porque o saldo só muda quando algo acontece. Cheio até hoje, tracejado e claro no que está previsto, com o ícone das quatro maiores mudanças.
- **Lançamentos:** agrupados por dia, com a soma quando há mais de um, e a ficha sempre ao lado. Assuntos são uma grade de quatro ícones; escolhas curtas usam `wide_switch` na largura toda.
- **Planejar:** três colunas. O que entra, o que sai e as metas; quanto gastar e o que sobra; a conta escolhida com valor, alcance, dias e partes. `Adicionar` em cada lista cria na própria coluna. A meta mostra quanto falta, quanto guardar por mês e quando chega.
- Cada assunto tem uma cor só, em `parts.rs`. O ícone sai do nome (`icon_for`) e, sem palavra conhecida, do assunto. Limite estourado usa `danger` e mostra os dois valores, nunca só a cor.
- Valor escondido vira `R$ ••••`; barras e gráfico ficam, porque mostram proporção. Esconder é livre, mostrar pede a senha.
- Coluna lateral de `330px` (`400px` a partir de `1350px`); abaixo de `900px` ela desce.

---

## 5. Pilha de Camadas (`Z-Index`) e Os 5 Estados de UI

### 5.1 Ordem de Sobreposição em `EstudyApp::view`

1. **Base (`row![trilho 58px, palco]`):** nunca sofre reflow.
2. **Toast `Desfazer`:** canto inferior esquerdo com margem fixa a partir do trilho `58px`. Some sozinho: `5s`, `10s` com `Desfazer`, `20s` no de versão nova.
3. **Barra lateral expandida (`216px`):** abre por cima da tela, com fundo esmaecido (`0.16` alpha), sem empurrar o conteúdo. Traz marca e botão de recolher, busca, áreas em três grupos (`Hoje`, `Estudar`, `Cuidar`) com ícone na cor de cada uma e contadores, o cartão do relógio (abre o `Foco`), `Painel`, claro/escuro e `Ajustes`. Fecha ao clicar fora, com `Esc` ou ao navegar. O trilho recolhido usa a mesma ordem.
4. **Comemoração do pet:** canto inferior direito por `4s`, ao concluir tarefa ou bloco de foco.
5. **Gaveta `Hoje`:** painel direito com foco em agenda do dia.
6. **Popups rápidos (`QuickPopup`):** Nota rápida da Home, Hábitos ou Foco rápido.
7. **Notificações** e **Paleta de Comandos (`Ctrl+K`)** no topo absoluto.

### 5.2 Cobertura dos 5 Estados Obrigatórios

- **Loading / Empty / Error:** tratados explicitamente em `view_home`, `view_note_page` e na página em branco do caderno com ações de recuperação ou criação imediata.
- **Overflow / Partial:** empilhamento responsivo abaixo de `1040px` (`Início`) e `1080px` (caderno dos Estudos), nomes curtos no mapa de ligações e `wrap()` em filtros/chips de som/tags.
- **Success / Populated:** feedback visual imediato em seleção, conclusão de tarefas e áudio DSP.

---

## 6. Auditoria de Usabilidade e Coesão do Sistema

### Pontos Coesos Validados
- **Fluxo direto entre módulos:** tarefas, matérias do ciclo e livros na Estante possuem disparo `▶` direto para o Pomodoro sem troca manual de contexto.
- **Captura sem fricção:** barra unificada na `Início`, adição inline em `Tarefas` e captura no campo do topo dos `Estudos` obedecem à regra *inline-first*.
- **Segundo Cérebro integrado:** a anotação é a página do assunto, no caderno dos Estudos; `[[assunto]]` liga páginas e o mapa mostra o que está em volta.

### Pontos de Atenção e Evolução Concluída / Planejada
1. **Barra superior em repouso nas rotas secundárias (`view_top_shell_bar`):** entregue na `v0.7.1` como gatilho discreto à esquerda dos controles de janela (`25:00 · Focar · Expandir`) com abertura sob demanda e ativação automática da pílula flutuante durante ciclos em andamento.
2. **Sugestão de `[[página]]`:** entregue; ao digitar `[[` a escrita oferece os títulos existentes, e a página citada mostra quem a cita.
3. **Limpeza dos campos legados em `HomeDashboardData`:** remover os 5 campos herdados da `v0.1.0` (`today_items`, `projects`, `focus_items`, `mood_week`, `pinboard`) em uma entrega dedicada após atualizar os testes legados.
4. **Economia da Loja (`v0.11.0`):** Loja, extrato e check-in entregues (§4.11), com gato preto, cachorro, coelho e capivara à venda; faltam as moedas por conquista.
