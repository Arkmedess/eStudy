# Design System — eStudy

Documento oficial de interface, tokens visuais, tipografia estática, iconografia ilustrada e acessibilidade do **eStudy** (`Iced 0.14` com motor gráfico `wgpu` sRGB por padrão).

---

## 1. Arquitetura Visual, Janela Limpa e Responsividade

O eStudy segue uma estética editorial acolhedora e tátil: zero barras horizontais no topo, foco em superfícies calmas do tema, criação direta em 1 linha nas próprias telas e modais, gavetas ou popups que sempre fecham ao clicar fora do painel. Todas as telas adaptam colunas e barras de filtro para monitores amplos (`1360×840`+) e janelas lado a lado (`950×960`).

### 1.1 Princípios Permanentes de Usabilidade e Densidade

Estas seis regras governam todas as telas atuais e os próximos módulos (`Estudos`, `Estante`, `Jardim & Pets` e `Loja`):

1. **Superfícies calmas do tema:** usar `bg`, `panel` e `card` como base, reservando `CategoryColor` para ícones, filetes e indicadores pontuais, sem placas grandes em cores chapadas saturadas nem ilustrações decorativas que ocupem área de trabalho.
2. **Fechamento externo obrigatório (`click-outside` + `Esc`):** todo modal, gaveta, paleta `Ctrl+K`, menu de contexto, painel de notificações, popup rápido ou balão deve isolar cliques internos com `iced::widget::opaque` sobre um fundo `mouse_area` para fechar ao clicar fora e responder ao `Esc` uma camada por vez.
3. **Sem troca forçada de rota em ações rápidas:** atalhos rápidos de criação, consulta ou disparo de foco agem na própria tela (inline ou em camada leve sobre ela); a rota só muda quando o usuário clica em navegação explícita.
4. **Captura básica em 1 linha (`inline-first`), detalhes sob demanda:** ações cotidianas têm campo direto de 1 linha (`Enter` salva na hora), deixando modais ou painéis completos apenas para detalhamento opcional.
5. **Aproveitamento total da janela (`Split-View` sem modais desnecessários):** módulos densos de escrita, leitura, estudo e agenda usam painéis divididos em altura cheia (navegação/lista retrátil à esquerda + área principal ampla à direita), empilhando em coluna única abaixo de `960px`.
6. **Repouso limpo:** não repetir dezenas de caixas tracejadas vazias (`"Arraste para cá"`) nem selos óbvios de estado padrão; áreas de soltura e ações secundárias aparecem apenas durante a interação.

- **Sidebar esquerda única (`216px` expandida $\leftrightarrow$ `58px` em trilho de ícones, `Ctrl+B`):**
  - *Modo expandido (`216px`):* marca nominal **`e`***`Study`*, busca global (`Buscar... Ctrl+K`), seção `SEU ESPAÇO` com as 7 rotas ativas (*Início, Tarefas, Hábitos, Segundo cérebro, Agenda, Estudos, Estante*) marcadas por filete lateral quando ativas (atalhos `Ctrl+1..7`), medalhão do gatinho **Mochi** com dicas contextuais, alternador claro/escuro e `Ajustes`. Os popups rápidos de **Hábitos** (com campo rápido para criar hábito na hora) e **Foco** (com predefinições `15/3`, `25/5`, `50/10`, trilhas de som `DspTrack` e `Reiniciar`) funcionam sem sair da tela atual.
  - *Modo recolhido (`58px`):* apenas os ícones ilustrados coloridos (`22px`, sem textos espremidos) e medalhão do **Mochi** clicável com balão flutuante ao lado.
- **Fechamento ao clicar fora (`opaque` + `mouse_area`):**
  - Modais, paleta de comandos (`Ctrl+K`), gaveta `Hoje`, menus de contexto, notificações, balão do **Mochi** e popups rápidos protegem cliques internos via `iced::widget::opaque` e fecham imediatamente ao clicar na área externa esmaecida.
- **Pílula flutuante de Pomodoro e toast `Desfazer`:**
  - A pílula de foco (`● MM:SS · Em foco [Pausar] [Expandir]`) aparece no **canto inferior direito** somente quando o cronômetro está rodando fora da tela de Foco, sem encobrir cabeçalhos nem botões `+ Nova tarefa`.
  - Exclusões de tarefas, hábitos, notas, compromissos, matérias e livros exibem um aviso discreto no **canto inferior esquerdo** com botão **`Desfazer`** para restaurar na hora.
- **Busca global (`Ctrl+K`):** além de ações rápidas (`> sortear leitura`, `> +10p`), indexa projetos, tarefas, notas do Segundo Cérebro, hábitos, matérias e livros ativos.
- **Cabeçalho editorial unificado (`editorial_page_header`):** micro-breadcrumb acima da linha principal — título em `Newsreader` (`34px`) acompanhado do subtítulo em `Newsreader Italic` na mesma linha de base — com quebra automática de controles quando a janela fica estreita.
- **Home (`Início`) aberta em `7fr / 5fr` (sem blocos sólidos pesados):**
  - *Cabeçalho e captura em 1 linha:* saudação personalizada em `Newsreader` (`36px`), pílula viva do **Foco** no canto direito (tempo restante + iniciar/pausar ou abrir), barra unificada de captura rápida com seletor `[ Tarefa | Nota | Compromisso ]` + campo inline que cria o item sem tirar o usuário da `Início`, e atalho discreto para os popups rápidos.
  - *Coluna esquerda (`7fr`, empilhada em `950×960`):* **Para fazer** (check circular direto e botão `▶` para iniciar o Pomodoro naquela tarefa) e **Notas recentes** (abertura direta no popup rápido ou na nota).
  - *Coluna direita (`5fr`):* **Agenda de hoje** integrada com compromissos e tarefas com horário, bloco compacto de **Hábitos** em 2 colunas com check colorido e gráfico leve **Constância · 14 dias** integrado às cores calmas do tema.
- **Tarefas (`[ Semana | Calendário | Kanban ]`):**
  - Abre na visão **`Semana`**, com campo rápido no cabeçalho (`+ Tarefa rápida... (Enter)` + botão `Detalhada`), bandeja **`Sem dia`** retrátil por padrão no topo e **5 dias úteis completos (`206px` por coluna em `1360×840`)** visíveis sem cortar a sexta-feira.
  - **Superfície limpa em repouso e criação inline:** em repouso, os dias exibem apenas suas tarefas e o botão `+ Adicionar` inline no dia (zero caixas tracejadas `"Arraste para cá"` em repouso; zonas de soltura aparecem apenas enquanto uma tarefa está sendo arrastada). No **Kanban**, cada coluna também traz `+ Adicionar tarefa` inline e marcador colorido de status.
  - **Manipulação direta e modal de edição:** check circular `○ -> ✓` em 1 clique, botão `▶` direto no cartão da tarefa para iniciar o foco, pílula de status apenas quando `Em andamento` ou `Atrasada`, botão **`Excluir`** direto no rodapé do modal de edição e arraste que só ativa após `6px` de movimento para não conflitar com o clique.
  - **Menu de contexto flutuante (clique direito):** posicionado dentro dos limites da janela e com submenus que invertem para a esquerda perto da borda direita.
- **Hábitos:** botão `+ Novo hábito` no cabeçalho editorial, formulário inline compacto aberto no topo do cartão `Semana` quando solicitado, barra de progresso mensal e calendário com células enxutas (`38px`) e cabeçalho `DOM..SÁB`.
- **Segundo Cérebro em Split-View (`view_second_brain`):** tela dividida ocupando toda a altura útil, com painel esquerdo retrátil (`[◧]`) trazendo busca, captura rápida de nota, filtros por tipo/tag e lista de notas, e palco direito em altura cheia com tags editáveis e alternância **`[ Escrever | Ler ]`** — sem abrir janela modal ao navegar ou criar nota na rota; o popup modal rápido continua disponível ao abrir notas pela `Início`.
- **Agenda (`[ Calendário | Lista ]`) em `8fr / 4fr`:** no modo **`Calendário`**, a grade mensal (`74px` por célula) fica à esquerda e o painel fixo do **dia selecionado** permanece aberto à direita (empilhando abaixo de `900px`) com a agenda daquele dia e campo rápido para criar compromissos direto na data; a aba **`Lista`** exibe toda a agenda do mês em sequência rolável.
- **Estudos (`4fr / 8fr` em Split-View):** à esquerda ficam o destaque **Matéria da vez** (`▶ Focar agora`, `+25m`, `Passar vez`) e a lista ordenada do ciclo com criação inline em 1 linha (`+ Nova matéria no ciclo...`); à direita alternam as abas **`[ Ciclo & Revisões | Flashcards | Caderno de Erros | Desempenho ]`** com registro rápido de sessões (`Teoria`, `Questões`, `Revisão`), agendamento `1/7/14/30d` e `FSRS`, palco *Active Recall* inline sem modais, caderno lista + detalhe e gráficos em `Canvas` (`Tempo por Matéria` + `Ritmo dos Últimos 14 Dias`).
- **Estante (`7fr / 5fr` em Split-View):** cabeçalho com **Meta anual** (`-`/`+`) e **`Sortear TBR`**; à esquerda, busca, filtros de status (`Tudo | Lendo | Quero ler | Concluídos | Pausados`), prateleiras personalizadas com captura em 1 linha (`+ Adicionar livro (Título — Autor)...`) e botões `+5p` / `+10p` nos livros em curso; à direita, o **Reader Companion** com `▶ Ler em Foco`, progresso rápido, avaliação em meias estrelas (`0.5..=5.0★`), chave `Open Library / ISBN` opcional e registro inline de citações.
- **Modo Foco e Ajustes:** anel de progresso em `Canvas` com marcações horárias e brilho suave, cronômetro em `JetBrains Mono`, trilhas sonoras integradas com barra de volume estilizada, além de **Ajustes** com amostras visuais nos 5 temas e cartão **`Perfil & Ritmo de Foco`** para personalizar seu nome e o bloco Pomodoro padrão.

---

## 2. Tipografia Estática, Iconografia em 2 Camadas e Geometria

- **Motor gráfico padrão (`wgpu`):** `estudy-desktop` e `estudy-preview` usam renderização acelerada por `wgpu` para suavidade nas fontes, gradientes e animações a 60–144 FPS, mantendo o consumo privado de memória (`RssAnon`, memória alocada só do processo) dentro do limite de `45 MiB` (também há modo por CPU com `--no-default-features --features cpu`).
- **9 fontes TrueType estáticas embutidas (`crates/estudy-ui-kit/assets/fonts/`):**
  - `Newsreader 16pt` (`Regular`, `Medium`, `Italic` real) — títulos editoriais, subtítulos em itálico na mesma linha de base e números grandes.
  - `DM Sans` (`Regular`, `Medium`, `SemiBold`, `Bold`) — textos da interface, cartões, botões e formulários.
  - `JetBrains Mono` (`Regular`, `Medium`) — relógios, datas e contadores tabulares alinhados.
  - Todos os helpers de texto aplicam `Shaping::Advanced` (motor de modelagem tipográfica HarfRust) para kerning correto também em strings ASCII.
- **Iconografia em duas camadas (`crates/estudy-ui-kit/src/icons.rs`):**
  - **`IllustratedIcon` (17 SVGs multi-cor em cache):** ícones com preenchimento próprio para módulos da sidebar, períodos do dia, prioridades e medalhão do **Mochi**. O helper `illustrated_svg_themed` adapta os traços escuros (`#2B241E`) para creme suave automaticamente no Modo Escuro.
  - **`Icon` (89 SVGs monoline `1.75px`):** traços limpos em `14px / 16px / 20px / 24px`, incluindo `Check` e `Circle`.
- **Primitivos visuais (`estudy-ui-kit`):** `radio_check_circle`, `dashed_frame`, `strikethrough_text`, `interactive_card_style`, `gradient_card_style`, `slider_style`, `subtle_scrollbar_style`, bordas suaves em `8%–16%` de opacidade e `SparklineCanvas` com curvas Bézier suaves e gradiente vertical.

---

## 3. Os 5 Presets de Tema (10 Variações Verificadas em WCAG 2.2 AA)

As cores centrais do **Oliva Orgânico** e dos demais 4 presets preservam contraste mínimo `4.5:1` validado por testes automáticos antes de cada entrega.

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
