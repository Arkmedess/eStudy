# eStudy: plano de produto e design

**Status:** aprovado em 2026-12-22 (padronização primeiro, API na opção A)

Andamento: fase 1 feita na Início e em Estudos; fase 2 feita para matéria, tarefa e hábitos (falta `quando` × `prazo`, que muda quadro, agenda e modal juntos); fase 3 com leitura por `estudy-app` e `estudy-mcp` (a interface ainda lê pelos repositórios). Fases 4 a 7 pendentes.

Base: três pesquisas com Gemini Helium (estudo e projetos; finanças, notas e API; padronização visual). Itens marcados com ✔ foram conferidos no código; os demais vêm dos agentes e devem ser conferidos antes de implementar.

## Ideia central

Um sistema local para o dia a dia de quem estuda, em que os módulos conversam. O que diferencia não é ter muitas telas, é o fluxo: planejar, focar, registrar e revisar sem digitar a mesma coisa duas vezes.

## Onde o fluxo quebra hoje

1. ✔ `Estudar` inicia o Pomodoro sem a matéria (`task_id: None`), e salvar a sessão não soma tempo no ciclo de estudos.
2. ✔ A aderência de hábitos divide pelos dias corridos e ignora a meta semanal: academia 3x por semana parece fracasso.
3. Data de execução e prazo final se misturam nas tarefas.
4. A captura rápida grava texto puro, sem data, hora ou projeto.
5. Não há planejamento da manhã, fechamento do dia nem revisão semanal.

## Padronização visual (primeiro passo)

Componentes no `estudy-ui-kit`, para as telas pararem de montar o próprio estilo:

| Componente | Resolve |
| :--- | :--- |
| `page_frame` (em `estudy-ui/src/shared/page.rs`) | cabeçalho, margens e largura máxima iguais em todas as telas |
| `section_card` | um só cartão, com título, informação e ação |
| `action_button` | hoje o botão principal alterna entre canto de 10px e cápsula |
| `list_row` | tarefas, matérias, notas e livros com a mesma linha |
| `empty_state` compacto | estados vazios escritos à mão |
| densidade (compacta, confortável) | espaçamentos soltos no código |

Regras: nenhuma cor fixa fora do tema; transparências revistas no modo escuro (mudaram sem a feature `web-colors`); texto sempre passa por `theme.fs` (hoje há chamadas que ignoram a escala de fonte); `DESIGN.md` atualizado junto.

Recursos do Iced 0.14 ainda não usados: `responsive` e `grid` (layout), `tooltip` (barra lateral), `Animation`, `table`, `text::Rich`, `markdown` (precisa de feature) e `pane_grid` (painéis redimensionáveis).

## Uso da tela

| Largura | Início |
| :--- | :--- |
| até 1366px | 3 colunas compactas |
| 1920px | 380 · 930 · 480px; o plano do dia se divide em compromissos e ações |
| 2560px | 4 colunas: foco e hábitos · plano · notas e grafo · leitura e revisões |

Cartões com altura pelo conteúdo. O espaço que sobrar recebe informação útil (revisões pendentes, semana, constância), nunca cartão esticado vazio.

## API por módulo

Hoje a regra que cruza módulos mora em `app.rs`. Três caminhos:

| Opção | Prós | Contras |
| :--- | :--- | :--- |
| **A. Crate `estudy-app` com um serviço por módulo (recomendada)** | UI, MCP e uma futura CLI usam os mesmos casos de uso | precisa mover regra para fora da UI, aos poucos |
| B. Um crate por módulo | fronteiras garantidas pelo compilador | muito trabalho e compilação mais complexa agora |
| C. Serviços dentro de `estudy-storage` | menos arquivos | mistura regra com banco |

Na opção A: comandos validados, consultas e eventos (`EventBusPort`) por módulo. Ninguém escreve no SQLite por fora. Primeiro transporte: MCP por `stdio` (v0.8.0), sem porta aberta; escrita liberada por módulo, e finanças começa só com leitura.

## Fases

Cada fase termina com o app usável.

| Fase | Entrega | Pronto quando |
| :--- | :--- | :--- |
| 0 | commitar o trabalho atual | CI verde |
| 1 | componentes padrão, Início e Estudos migrados | capturas nos 7 tamanhos sem vão nem corte |
| 2 | Foco credita a matéria e a tarefa; métrica de hábitos; `quando` separado de `prazo` | um dia de estudo sem redigitar nada |
| 3 | `estudy-app` para estudos, tarefas e hábitos; MCP de leitura | UI e MCP usam o mesmo serviço |
| 4 | notas: markdown, `[[links]]` clicáveis, nota diária, trecho vira flashcard | resumo de aula vira revisão |
| 5 | captura com data e projeto, semana em grade horária, fechamento do dia e revisão semanal | fluxo diário completo |
| 6 | finanças: contas, categorias, lançamentos, orçamento mensal, cartão parcelado, importação CSV/OFX | um mês controlado |
| 7 | personalização: ordem dos módulos, blocos da Início, temas próprios validados por contraste | sem quebrar os tamanhos da fase 1 |

Finanças usa tabelas próprias (`finance_*`) com valores em centavos inteiros. A carteira de moedas do jogo é outra coisa.

## Referências por módulo

| Módulo | Inspiração | O que aproveitar |
| :--- | :--- | :--- |
| Estudos | Anki, RemNote, Estudei | revisão espaçada, cartão a partir da nota, ementa por matéria |
| Tarefas e agenda | Things, Todoist, Sunsama | `quando` × `prazo`, captura em texto, ritual diário |
| Foco | Session, TickTick | intenção antes do bloco, registro automático |
| Notas | Obsidian, Logseq | backlinks, nota diária, modelos |
| Finanças | Monarch, Actual Budget, Organizze | fluxo mensal simples, regras de categoria, parcelas |

## Fora do escopo

- Banco de dados livre no estilo Notion.
- Punição por sair do app.
- Plugins que rodam código dentro do processo.
- Open Finance e sincronização em nuvem.
- Agendamento automático por IA.

## Limites

`RssAnon` até 45 MiB, renderizador só wgpu, tudo local.

## Decisões em aberto

1. Ordem: padronização (fase 1) antes do fluxo de estudo (fase 2)?
2. API: opção A, B ou C?
3. Finanças na fase 6 ou antes?
