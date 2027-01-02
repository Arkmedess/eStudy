# Roadmap — eStudy (`v0.0.1` $\rightarrow$ `v1.0.0`)

Plano incremental de entregas do **eStudy**. Cada marco entrega um conjunto funcional testado sem quebrar dados existentes no SQLite local.

---

- **v0.0.1** *(Concluído)*
  - Workspace Cargo (`estudy-domain` e `estudy-storage`) com regras de lint estritas e zero código `unsafe`.
  - Núcleo de domínio com identificadores cronológicos (`UUIDv7`), relógio virtual injetável, barramento de eventos pós-commit e cadeia HMAC-SHA256 da carteira.
  - Resolução XDG de diretórios (`--data-dir` / `ESTUDY_DATA_DIR`), SQLite em modo WAL com teto de cache de 4 MB, backup automático antes de migrações, exportação de snapshot limpo para nuvem e schema v1 completo com `FTS5`.
  - Documentação base (`README.md`, `DESIGN.md`, `ROADMAP.md`, `CHANGELOG.md`, diagramas C4 e ADRs).

- **v0.1.0** *(Concluído)*
  - `crates/estudy-ui-kit` com os 5 presets (incluindo *Oliva Orgânico*), 87 ícones Lucide SVG e `apps/estudy-preview` para testar componentes isolados.
  - Home em 3 colunas (Perfil + "Hoje", Mapa de calor 365 dias + Projetos, Em Foco + Diário de Humor + Quadro personalizável) e estrutura inicial da Barra de Comando (`Ctrl+K`).

- **v0.2.0** *(Concluído)*
  - Visão de projeto com Kanban de 4 colunas (`Backlog`, `A fazer`, `Em andamento`, `Concluído`).
  - Gaveta lateral da tarefa com checklist `0/20`, descrição Markdown (`Escrever/Visualizar`), pin *Em foco* e visões opcionais (*Marcos*, *Eisenhower*, *Foco Semanal*).

- **v0.3.0** *(Concluído)*
  - Calendário (`Ano / Mês / Semana / Dia`) unificando eventos recorrentes/multi-dia e tarefas com prazo.
  - Gaveta "Hoje" com cálculo automático de janelas livres, linha *Agora* em tempo real e busca global via `FTS5` + ações rápidas no `Ctrl+K`.

- **v0.4.0** *(Concluído)*
  - Temporizador em `Canvas` com relógio monotônico, Modo Foco em tela cheia, captura pós-sessão e síntese procedural de áudio (`cpal` + fila lock-free) em `-16 LUFS`.

- **v0.5.0** *(Concluído)*
  - Fontes variáveis OFL embutidas no binário (`Plus Jakarta Sans`, `Lora` e `JetBrains Mono`), 7 cores de categoria (`CategoryColor`) e gráfico de área `SparklineCanvas`.
  - Navegação principal em sidebar fina (`220px`, recolhível com `Ctrl+B`), badges vivos, cartão do Mascote contextual no rodapé e topbar limpa (`44px`) com breadcrumb.
  - Home redesenhada em Painel Bento editorial (Pulso de Foco 14d + Ritmo Anual 365d + Projetos coloridos por categoria) e Gaveta Flutuante "Hoje" com faixa semanal, cápsulas proporcionais e régua `Agora`.
  - Perfil `dev` otimizando dependências de renderização (`tiny-skia` / `cosmic-text`) com `opt-level = 2` para fluidez local.

- **v0.6.0** *(Concluído)*
  - Visão semanal de tarefas por turnos (`Manhã`, `Tarde`, `Noite`), Kanban com cartões tintados, gaveta flutuante da tarefa e disparo direto de foco para o Pomodoro.
  - Módulo de Hábitos (grade semanal, constância mensal em barras e calendário) e Segundo Cérebro (*master-detail* na mesma tela com editor `Visualizar | Escrever`, tipos e tags).
  - Barra lateral recolhível sem deslocamento de ícones (`220px` <-> `64px`), Popups rápidos (`QuickPopup`) sem trocar de tela e otimização de scroll em CPU (`HeatmapGrid` em batch + cache no `SparklineCanvas`).

- **v0.6.1** *(Concluído)*
  - Barra lateral sobreposta (zero reflow) com micro-labels no trilho `72px`, header opinativo (`Hoje`, `Hábitos X/Y`, `Focar`, `Ctrl+K`), barra de status inferior sob demanda, tela de Ajustes e eliminação de rotas *dead-end*.
  - Popups rápidos de Projeto e Tarefa sem sair da Home, contraste tipográfico reforçado e remoção de `crisp` no `tiny-skia` (com medição empírica `tiny-skia` vs `wgpu --features gpu`).
  - Suíte de testes de usabilidade (`usability_flows.rs` com 7 jornadas) e migração SQLite v2 (`0002_habits_and_weekly_turns.sql`) persistindo Hábitos, Segundo Cérebro (`FTS5`) e `weekly_turns`.
  - Especificação completa em [docs/ux-architecture-0.6.1.md](./docs/ux-architecture-0.6.1.md).

- **v0.6.2** *(Concluído)*
  - 9 fontes TrueType estáticas OFL (`Newsreader 16pt` Regular/Medium/Italic real, `DM Sans` Regular/Medium/SemiBold/Bold e `JetBrains Mono` Regular/Medium) com `Shaping::Advanced`, 17 ícones vetoriais multi-cor (`IllustratedIcon` + medalhão do Mochi) e traços limpos de `1.75px`.
  - Aceleração GPU `wgpu` (`sRGB`) por padrão (`RssAnon ~30,1 MiB`, mantendo feature `cpu` opcional), remoção da Topbar global e da segunda barra lateral contextual, e pílula flutuante de Pomodoro visível só com o timer rodando.
  - `Tarefas` direto em `[ Semana | Calendário | Kanban ]` com bandeja `SEM DIA`, período `Qualquer hora`, check e giro de status em 1 clique no cartão, Drag & Drop entre dias/períodos, menu de contexto no cursor, modais multi-linha reais (`text_editor`) em Tarefas e Segundo Cérebro, Card do Dia e `soft_delete_task` no SQLite.

- **v0.6.3** *(Concluído)*
  - Captura de telas por linha de comando (`--screenshot` / `--subview`) e servidor MCP visual (`scripts/estudy_ui_mcp.py`) para validar janelas amplas (`1360×840`), estreitas (`950×960`) e modais sem recorte do compositor.
  - Adaptação automática dos ícones ilustrados e do hero ao Modo Escuro, gráfico de Constância com curva Bézier suave, círculo de check limpo sem anel duplo, pílula flutuante no canto inferior direito e toast `Desfazer` para exclusões.
  - Grade semanal de 7 colunas roláveis em Tarefas, criação de projetos e arraste acima de `6px`, Card do Dia clicável com edição/exclusão e `Lista` mensal na Agenda, além de edição de perfil/Pomodoro padrão em Ajustes e busca global `Ctrl+K` cobrindo notas e hábitos.

- **v0.6.4** *(Concluído)*
  - Registro dos 6 princípios permanentes no `DESIGN.md`, isolamento de cliques internos (`opaque` + backdrop) em modais/gavetas/menus/popups e captura em 1 linha sem troca forçada de rota.
  - `Início` redesenhada em `7fr / 5fr`, criação inline direta em `Tarefas` (bandeja `Sem dia` retrátil e 5 dias úteis visíveis sem caixas tracejadas em repouso), `Agenda` em `8fr / 4fr`, `Hábitos` mais compacto e `Segundo cérebro` em Split-View de altura total.
  - Atualização do script `bench_and_validate.sh`, verificação de `--version` e tabela de benchmarks empíricos (`RssAnon = 30,51 MiB`, boot em `25 ms`).

- **v0.7.0** *(Concluído)*
  - Ciclo contínuo de matérias com "Matéria da Vez", revisões espaçadas (`1/7/14/30/60d` e FSRS), flashcards *Active Recall*, Caderno de Erros e gráficos analíticos em `Canvas`.
  - Estante de Leituras com prateleiras customizáveis, sorteio *TBR Picker*, *Reader Companion* (`+5`/`+10` páginas, citações, estrelas) e capas da Open Library.

- **v0.7.1** *(Concluído)*
  - `Início` aproveitando 100% da largura e da altura da janela seguindo a Proposta B (`5fr / 7fr` acima de `1140px`, adaptado a `1360×840` e `1920×1080`), cabeçalho limpo com barra de captura + atalho `Ctrl+K`, superfícies internas leves sem dupla borda e faixa superior única (`1 Seu dia no tempo` em régua `08:00–20:00` + pílulas suaves de `Hábitos`).
  - `Plano de Hoje` unificando `Matéria` do ciclo, `Compromissos Fixos` limpos (sem duplicar tarefas Kanban via `home_fixed_schedule_slots`), janela livre tracejada e `Ações para Fazer`; `2 Bloco de Foco & Som` reduzido (`94×94` com anel contínuo em repouso, botões alinhados com `25/5 | 50/10 | 15/3 | Pausa` e bandeja `[Som de Foco | Música]`) + descoberta genérica de players MPRIS (`org.mpris.MediaPlayer2.*`).
  - Critério editorial compartilhado `book_cover` em proporção `2:3` (`Estante` + `Início`) com busca automática de capas para todos os livros, prévia `Jardim & Enfeites` em `Canvas` ligada aos ciclos de foco (`Semente` -> `Floresta Mágica` + Mochi e enfeites alternáveis), trilho recolhido limpo com marca `e` (`58px`), pílula discreta do timer nas rotas secundárias e colunas fluidas em `Tarefas`.
  - Arquitetura **ADR-0004**: backend único `wgpu` (remoção de `tiny-skia` e features `gpu`/`cpu`), `EntityId: Copy`, cache de `image::Handle` e `canvas::Cache`, extração de `shell/`, `shared/`, `settings/`, popups de `focus`/`habits`, `home/cards/` com `Element::map` e `AppEffects`, `ActiveOverlay`, `estudy-preview` conectado às telas reais e smoke tests `view_smoke.rs`.

- **v0.8.0** *(Concluído)*
  - `Início` em três colunas com paisagem, linha do tempo do dia e modo `Personalizar`; `estudy-app` e `estudy-mcp` (stdio, somente leitura); regras do projeto na CI e em hooks; horário local.

- **v0.8.x** *(Concluído)*
  - Cada módulo sai num incremento da linha `0.8`. `v0.8.1`: `Tarefas` com `Semana`, `Mês` (antiga `Agenda`), tempo livre, rotina e escolha da duração antes do foco. `v0.8.2`: caderno de Estudos com o Segundo Cérebro, estante da Leitura, Hábitos redesenhado, animações e saída do Foco corrigida. `v0.8.3`: Ajustes e Foco redesenhados, cabeçalho e moldura iguais em todas as telas e Leitura com capas guardadas no computador. Finanças ficou para a `v0.12.0`.

- **v0.9.0** *(Concluído)*
  - Jardim interativo em desenho vetorial, que cresce com o uso, e o pet do app com vida própria.

- **v0.10.0** *(Concluído)*
  - Agentes criam e mudam tarefas, hábitos, compromissos, revisões, cartões e anotações, sem apagar nada. A permissão é uma chave em Ajustes › Seus dados (no lugar da opção `--admin`), cada pedido fica no `mcp_audit_log` e a tela se atualiza via `PRAGMA data_version`.
  - Anotações com texto formatado, `[[links]]` clicáveis e página do dia.
  - Dia de fazer separado do prazo, rotina em grade da semana, fechamento do dia e revisão da semana.
  - Conquistas em módulo próprio, proteção de sequência e os primeiros itens ganhos por medalha.

- **v0.11.0** *(Concluído)*
  - Moedas ganhas ao usar o app, check-in diário e Loja com temas, tábuas, conjuntos e quatro pets novos. O catálogo mora no código; um `manifest.toml` só fará sentido se houver item de terceiros.

- **v0.12.0** *(Concluído)*
  - Agentes ligados por um clique em Ajustes ou por `estudy-mcp conectar`.
  - Senha para abrir o app e para liberar o que ela protege.
  - Pacotes de Linux de 64 e de 32 bits, montados e publicados pela tag, com instalador, aviso de versão nova e atualização pelo app.
  - Finanças: quanto está livre no mês, lançamentos em uma linha, limites, contas que se repetem, parcelas e metas, com os valores escondidos por um botão.
  - `v0.12.1`: tela correta em computadores que só têm OpenGL.
  - `v0.12.2`: barra de título única e pacote sem dados de exemplo.

- **v0.13.0** *(Concluído)*
  - Primeiro app de celular, para Android 7.0 em diante: Hoje, Tarefas, Hábitos e Foco.
  - Finanças com contas próprias, salário em partes e lançamento por `Saiu` e `Entrou`.
  - Plantas, pets, temas e relógios raros e lendários.
  - Fechar o dia, `Seu dia` na hora atual e exportação em planilhas e notas.

- **v0.14.0** *(Concluído)*
  - Computador e celular ligados pela conta Google, sem digitar chave.
  - Celular com Início, Estudos, Jardim, Agenda, Leitura, Finanças, Anotações, Loja, Perfil e sons no Foco.
  - Aba Hoje em Estudos, Perfil com conquistas, Loja e herbário por raridade e plantas redesenhadas.
  - Registro do app e roteiros que o usam sem abrir janela.

- **Sem versão definida**
  - Importação de planilhas e notas.
  - Pacotes para Windows e macOS.

- **v1.0.0**
  - Estabilização de contratos públicos, tag `v1.0.0` e `sbom.json`.
