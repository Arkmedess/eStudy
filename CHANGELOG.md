# Changelog

Todas as alterações relevantes do **eStudy** são documentadas neste arquivo seguindo o padrão [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e [SemVer 2.0.0](https://semver.org/lang/pt-BR/).

---

## [Unreleased]

## [0.14.0] - 2027-01-02

### Adicionado

- Celular: abas Início, Tarefas, Foco, Estudos e Mais. O Início traz a paisagem do seu tema, o pet, as moedas, o próximo passo do dia, os hábitos em um toque, a agenda e o jardim.
- Celular: Estudos com cartões, revisões e matérias; Jardim com a semente do próximo bloco; Agenda, Leitura, Finanças e Anotações. Compromissos, tarefas e lançamentos entendem frases como no computador.
- Celular: no Foco a planta cresce com o bloco, dá para escolher uma matéria e contar a pausa. A contagem aparece na barra de avisos, e o fim avisa com o app fechado.
- Celular: uma cópia por dia no aparelho, e botões para levar ou trazer uma cópia pelo Drive, por outro app ou pelo computador.
- Celular: Loja com check-in, temas, fundos, relógios, pets, acessórios e conjuntos. Cada oferta mostra como fica antes da compra, e o app inteiro muda de cor, cantos e letra com o tema.
- Celular: Perfil com nome, pet, números e conquistas: medalhas, sequência das últimas cinco semanas e os itens que elas rendem. Uma medalha nova é avisada na hora.
- Celular: os 17 relógios do computador no Foco e seis sons que continuam com a tela apagada. O fone retirado ou uma ligação param o som.
- Celular: ao fim do bloco, um cartão mostra a planta que cresceu e oferece a pausa.
- Celular: o registro do app sai em um arquivo por Mais › Nuvem e cópias, para investigar defeitos. Não leva nada do que você escreveu.
- Computador e celular: sincronização pelo Google Drive. Basta entrar na mesma conta Google nos dois, sem digitar chave, e o que muda em um aparece no outro em segundos. Os dois continuam funcionando sem internet. Quem tem acesso à sua conta Google consegue abrir a cópia; a política de privacidade explica.
- Estudos: a aba `Hoje` mostra o que fazer agora em três passos: revisar, estudar a matéria da vez e guardar o que ficou. Traz também a fila do dia, as matérias e as revisões da semana.
- Perfil: seu nome, seu pet, seus números, os dias ativos do último ano e as medalhas em uma tela só. Abre pelo rosto do pet, no pé da barra lateral.
- Celular: herbário e Loja separados por raridade, com a silhueta do que falta conquistar.
- Jardim: cada planta do herbário tem a própria paisagem.
- Finanças: dá para dizer quantos dias antes do vencimento a fatura do cartão fecha.
- Registro do app: guarda por onde você passou, o que falhou e o motivo de uma parada inesperada, sem nada do que você escreveu. Ficam os últimos 14 dias.
- Desenvolvimento: robô que usa o app de verdade, sem abrir janela, e 14 roteiros prontos (`scripts/run_flows.py`). O MCP `estudy-ui` ganhou `run_ui_flow` e `read_app_logs`.

### Corrigido

- Se o app não conseguia ler se havia senha, abria sem pedir. Agora ele pede.
- Quando o banco recusava uma tarefa, um hábito, uma nota ou outro item, ele se perdia sem aviso. Agora o app avisa e registra o motivo. O mesmo vale para o que não abre.
- Tarefas: dá para arrastar o cartão segurando pelo título, no Quadro e na Semana. Um clique no título continua abrindo a tarefa.
- Abrir o app com outra pasta de dados (`--data-dir`) apagava capas da sua estante e escrevia no mesmo registro. Agora capas e registro ficam junto daqueles dados.
- Computador: a mudança que o banco recusa volta para a fila e é tentada de novo, em vez de ficar só no aviso.
- Computador: abrir uma anotação já contava como edição e podia passar por cima do que você escreveu em outro aparelho. Agora só uma mudança de verdade grava.
- Sincronização: um plano de Finanças apagado em um aparelho e mexido no outro volta com as parcelas e os meses.
- Sincronização: na primeira vez em que os dois se juntam, o que nunca tinha sido enviado não se perde mais.
- Cópias: o arquivo exportado não leva mais o resumo da senha de abertura, e a limpeza apaga sempre a cópia mais antiga.
- Celular: a anotação é guardada ao sair do app, e a pausa do Foco continua de onde estava ao reabrir.
- Celular: o aviso de fim do bloco volta a ser marcado depois que o aparelho reinicia. Se o Android bloquear os avisos, a tela diz.
- Celular: o Início vira o dia sozinho à meia-noite.
- Celular: o tempo fica no centro em todos os relógios de foco, também na pausa.

### Alterado

- Celular: apagar um compromisso ou lançamento é imediato e tem `Desfazer`, no lugar da pergunta antes.
- Celular: em tela curta, a paisagem do Início ocupa menos espaço.
- O registro deixou de guardar mensagens repetidas das bibliotecas de desenho, que eram quase todo o arquivo.
- Tarefas: Semana, Quadro e Mês viraram um seletor de visão ao lado dos filtros, e a tela lembra a última escolha. No alto ficam só Tarefas, Rotina e Revisão.
- Estudos: Cartões e Erros ficam juntos em `Praticar`, `Dias` virou `Diário` e `Desempenho` virou `Progresso`.
- Jardim: plantas redesenhadas, com contorno, volume e folhas mais definidas. O herbário se divide em lendárias, raras e comuns.
- Loja: pets e peças separados por raridade, com destaques de cada tipo na entrada.
- Finanças: embaixo do valor livre aparece a conta que leva a ele: o que há hoje, o que falta entrar e o que falta pagar.
- Ajustes: os fundos da Início mostram o nome, e Privacidade fica ao lado dos arquivos.
- As etiquetas de Finanças e Ajustes têm o mesmo desenho, e o fundo escurecido das janelas segue o tema.

## [0.13.0] - 2026-12-31

### Adicionado

- Finanças: salário e outras contas de todo mês podem cair em duas partes, com a porcentagem e o dia de cada uma (40% dia 5, 60% dia 20). Dá para mudar o valor só do mês ou dali em diante, e zero pula o mês.
- Finanças: botões `Saiu` e `Entrou`, com ficha própria para cada um. As entradas têm assunto: salário, bolsa, trabalho extra, venda, presente e outros.
- Finanças: a ficha vazia sugere o que você costuma lançar, com o último valor, e o assunto acompanha o nome digitado. `Internet 49,90 dia 26 todo mês` já cria a conta.
- Loja: fundos Floresta e Neve, relógios Folhas e Neve, gato siamês, raposa, bandana, coroa de flores, tábuas Musgo e Ébano, e os conjuntos Floresta e Inverno.
- Finanças: contas à sua escolha (corrente, poupança, dinheiro, vale e cartão), cada uma com nome próprio e saldo. O que está na poupança não entra no `Livre`.
- Finanças: temas de gasto seus, com nome, desenho e cor.
- Finanças: passar dinheiro de uma conta para outra sem contar como gasto nem ganho.
- Finanças: em compra parcelada, dá para digitar o valor de cada parcela ou o da compra toda.
- Finanças › Planejar: `Adicionar` cria ali mesmo o que entra e o que sai todo mês.
- Início: `Adicionar` direto nas colunas `A fazer` e `Fazendo`. Enter grava e já espera a próxima.
- Fechar o dia: botão de lua no `Seu dia` e comando na busca, a qualquer hora. A janela oferece os hábitos que ficaram sem marcar, manda tudo para amanhã com um clique e, depois, a Início resume o dia. Até as 4h ainda vale o dia anterior.
- Loja: clicar em um item mostra a peça grande; o pet aparece vivo, na sua paisagem.
- Hábitos: ficha ao lado com sequência, recorde, 17 semanas dia a dia e os dias em que você mais faz. Nome, detalhe, meta e cor mudam ali mesmo, e `Excluir` tem `Desfazer`.
- Hábitos › Histórico: o mês com o desenho de cada hábito. Clique em um dia passado para marcar o que esqueceu, ou veja um hábito só.
- Hábitos: sugestões prontas para criar com um clique, na tela vazia e no pé da semana.
- Jardim: plantas raras e lendárias, com retrato e movimento próprios. As raras são glicínia, bordo-japonês e flor-da-lua; as lendárias, Árvore de Natal, Guardiã da mata, Flor-coroa, Árvore-constelação e Árvore cósmica. Todas se conquistam estudando.
- Jardim: a Árvore-constelação tem duas formas. Um bloco de 25 minutos dá o chorão e um de 50, a árvore florida. As estrelas acendem com os dias seguidos.
- Loja: raridades. Pinguim, panda, calopsita e leão são raros; axolote, Cometa e Nébula são lendários, cada um com um movimento só dele. A Coroa de vaga-lumes é um acessório raro.
- Loja: três temas lendários, que mudam cores, letra dos títulos, moldura dos cartões, fundo, relógio e paisagem. Aquário tem vidro e bolhas; Carta náutica, papel antigo e um navio na rota; Fliperama, néon e desenho em pontos.
- Loja: dez relógios. Velas, Vinil e Fases da lua são comuns; Bolhas, Rosa dos ventos, Ficha, Trenzinho, Carpas e Ampulheta são raros; Eclipse é lendário.
- Loja: fundo lendário Aurora e fundos raros Recife, Carta náutica e Fliperama, todos com movimento.
- Loja: pingente de lua, gola de marinheiro, tábuas Coral e Violeta néon, e os conjuntos Fundo do mar, Grande viagem, Fase final e Noite boreal.
- Instalador: ícone também em PNG, em vários tamanhos, para menus que não leem SVG.
- Ajustes › Seus dados: exportar tudo em planilhas (CSV) e notas (Markdown), para abrir no Excel, LibreOffice, Obsidian ou qualquer editor. Finanças sai com o que entrou e o que saiu em colunas separadas. Também na busca, em `exportar planilhas`.
- Início: o `Seu dia` abre na hora atual. O que já passou fica recolhido em uma linha, que abre com um clique, e no lugar aparece o começo de amanhã. Em Ajustes › Seu dia dá para trocar por `Próximo` ou `Começo`.
- Celular: primeira versão do app para Android 7.0 em diante, com Hoje, Tarefas, Hábitos e Foco. Guarda tudo no aparelho, não pede permissões e ainda não conversa com o computador.

### Corrigido

- Os avisos no canto da tela não sumiam. Agora somem em 5 segundos, em 10 quando têm `Desfazer` e em 20 no de versão nova.
- Na busca (`Ctrl+K`), o comando de backup na nuvem só abria os Ajustes, e essa nuvem não existe. Agora ele se chama `exportar dados` e grava um arquivo com tudo na pasta Documentos.
- No tema escuro, a neve das montanhas do banner saía preta e a sombra dos canteiros do Jardim clareava a grama.
- Hábitos e Finanças ganhavam uma rolagem pequena em janelas com a barra de tarefas à vista.
- Alguns horários e contagens saíam em outra letra, porque o app não encontrava a fonte certa.
- O cachorro e o coelho dormiam com a língua e os dentes à mostra.
- `estudy-desktop --help` abria o app. Agora mostra a ajuda.
- Ajustes: `Aparência` e `Pet` cabem na tela sem rolar, também em notebook e com a coleção inteira.
- Em notebook, a contagem de páginas encostava no mês (Leitura) e os nomes das sementes, na borda (Jardim).

### Alterado

- Pets: patas e corpo redesenhados. De quatro, cada bicho tem a própria fisionomia: o gato é esguio, o cachorro tem o peito fundo, a raposa é baixa e comprida, o leão é forte na frente e o panda e a capivara são barris. O coelho pula, as aves gingam, a Nébula flutua e o axolote nada dentro da bolha. Barriga, coleira, capa e asas aparecem também em quem dorme, anda ou comemora. As aves dormem em pé, com a cabeça baixa.
- Ajustes › Aparência e Pet: em telas baixas ou com muitos itens, as miniaturas encolhem, o nome aparece com o ponteiro em cima e o tamanho da letra vai para `Comportamento`.
- Hábitos: a semana virou uma lista do dia. Escolha o dia no topo e marque só nele; as letras da semana mostram o que já foi feito.
- Finanças: verde é só o que entra e vermelho só o que sai. Os temas usam outras cores, e Saúde deixou de ser verde.
- Finanças: a meta tem ficha própria: quanto falta, quanto guardar por mês e quando chega lá, sem digitar nada com vírgula.
- Finanças: cada lançamento tem o desenho do que foi (carrinho, ônibus, pizza), o mês mostra em duas faixas o que entra e o que sai, e o saldo dia a dia marca as maiores mudanças. O que ainda falta aparece listrado.
- Finanças › Planejar: o que entra e o que sai todo mês ficam em listas separadas, com a correção ao lado.
- Hábitos: `Mês` e `Ritmo` viraram uma aba só, `Histórico`, e cada hábito tem o desenho do que é. A meta do mês mostra onde o mês anterior terminou.
- Loja: `Tudo` mostra o catálogo inteiro numa rolagem, separado por tipo.
- Início: saiu o `Personalizar`. Fundo, blocos e ordem das colunas ficam em Ajustes › Aparência, e a cidade do clima em Ajustes › Seu dia.
- Loja: as seções viraram abas de texto e saíram os selos repetidos.
- README: a instalação é um comando só, sempre da última versão.
- O resumo que aparece ao passar o mouse ficou mais leve: faixa com a cor e o ícone do assunto, sem contorno, e no `Seu dia` diz quanto falta para começar ou terminar.
- Os compromissos do `Seu dia` usam a cor do próprio assunto.
- Os bichos ganharam contorno mais fino, no tom do pelo, e sombra suave.
- O banner da Início e o fundo do Jardim têm luz e sombra mais suaves. As plantas não mudaram.
- O sol e a lua do banner saíram de trás do cartão do clima.
- O pet que comemora aparece no canto esquerdo, sem cobrir os controles do Pomodoro.

## [0.12.2] - 2026-12-23

### Corrigido

- O app tinha duas barras de título em alguns sistemas, como o Linux Mint. Agora só existe a do próprio app: arraste pelo topo para mover, dois cliques para maximizar e as bordas para mudar o tamanho.
- Se o banco de dados não abria, `Tentar novamente` mostrava um painel de exemplo no lugar dos seus dados. Agora ele tenta abrir o banco de novo.

### Alterado

- O programa publicado não leva mais os dados de exemplo, usados só no desenvolvimento. O empacotamento é recusado se encontrar algum.

## [0.12.1] - 2026-12-23

### Corrigido

- Em computadores sem Vulkan, que desenham com OpenGL, cartões, botões e a paisagem da Início sumiam. Agora a tela sai igual nos dois.

### Adicionado

- Validação completa: compara a tela em OpenGL e em Vulkan e reprova se forem diferentes.

## [0.12.0] - 2026-12-23

### Adicionado

- Finanças: quanto está livre até o fim do mês, limites por assunto, saldo dia a dia, contas a pagar com `Paguei`, onde está o dinheiro e as metas. Os meses anteriores ficam a um clique.
- Finanças: o campo do topo entende `Mercado 84,90 ontem`, `Fone 252 6x cartão` e `Bolsa +1200`. O assunto é sugerido pelo que você já lançou, e a ficha ao lado corrige o resto.
- Finanças › Planejar: limite por assunto com a média dos últimos meses, contas que se repetem, parcelas, metas e quanto sobra se você seguir o plano.
- Finanças: o olho esconde os valores na tela, na Início e para os agentes. Esconder é livre; mostrar pede a senha, se houver uma.
- Início: o bloco `Finanças` mostra o valor livre e as próximas contas.
- `estudy-mcp`: consulta `financas_mes`, só de leitura.
- Validação completa: mede a CPU com o app parado, em foco com som e com a tela refeita a cada quadro, e reprova se passar do teto.
- Pacote pronto para Linux de 64 e de 32 bits, com instalador que não pede senha de administrador, ícone e atalho no menu. Não é mais preciso compilar.
- Aviso de versão nova na barra do topo. Em Ajustes › Seus dados, `Atualizar` baixa, confere e troca o app; seus dados ficam. A procura ao abrir pode ser desligada.
- Ajustes › Agentes: mostra os agentes de IA do computador e conecta cada um com um clique. Funciona com Antigravity, Claude Code, Claude Desktop, Codex, Copilot, Cursor, Devin e Gemini CLI; para os outros, copia a configuração.
- `estudy-mcp conectar` e `desconectar` fazem o mesmo pelo terminal, e `estudy-mcp config` mostra o trecho para colar.
- Senha para abrir o app, em Ajustes › Seus dados. `Ctrl+L` bloqueia na hora. Com senha, liberar gravações de agentes também pede a senha; proibir, não.
- `estudy-desktop --remover-senha`, para quem esqueceu.

### Alterado

- A chave que deixa agentes criarem e mudarem itens passou de `Seus dados` para `Agentes`.

## [0.11.0] - 2026-12-23

### Adicionado

- Loja (`Ctrl+0`): temas `Lavanda` e `Barro`, quatro cores de tábua para a estante, quatro pets e conjuntos que trazem um pet, trocados por moedas. Dá para provar no app inteiro antes de comprar. Tudo o que já era grátis continua grátis.
- Loja: `Inventário` reúne o que está em uso e o que já é seu, e o extrato mostra cada ganho e gasto com o saldo do momento.
- Moedas: saldo na barra do topo. Ajustes › Aparência esconde moedas e Loja sem apagar nada.
- Moedas: check-in diário de 5 moedas, com bônus no 5º, 10º e 20º dia do mês. Faltar não zera a conta e voltar o relógio não rende de novo.
- Pet: gato preto, cachorro, coelho e capivara, à venda na Loja, com as mesmas poses e movimentos. Em Ajustes › Pet, quem ainda não é seu mostra o preço e leva até ele.

### Alterado

- Moedas: o teto de 150 por dia vale para todos os ganhos somados, contado pelo dia do seu computador.
- Foco: o aviso no fim do bloco mostra as moedas que entraram de fato, já com o teto do dia.

### Corrigido

- Fechar com `Alt+F4` (ou pelo sistema) no meio de um bloco de foco guarda o tempo já focado, como o `×` da janela.
- Sem nenhuma tarefa, compromisso ou anotação, as telas abrem vazias. Antes voltavam itens de exemplo, que sumiam quando você criava o primeiro.
- Moedas: a carteira percebe quando os últimos lançamentos são removidos do banco.
- Foco: o bloco deixava de ser registrado quando a carteira não conferia; agora é salvo sem moedas.

## [0.10.0] - 2026-12-23

### Adicionado

- Agentes de IA podem criar e mudar tarefas, marcar hábitos e criar compromissos, revisões, cartões e anotações pelo `estudy-mcp`. Nasce desligado: a chave fica em Ajustes › Seus dados, vale na hora e nunca permite apagar.
- Ajustes › Seus dados mostra os últimos pedidos de agentes, inclusive os recusados.
- O que um agente grava aparece no app aberto em cerca de um segundo, sem mexer no que está sendo digitado.
- `estudy-mcp`: consultas `agenda_dia` e `materias_lista`, identificador nas tarefas e nos hábitos, `--help` e `--version`.
- Anotações: o texto aparece formatado (títulos, listas, tarefas, citações, destaques e fórmulas) e um clique abre a escrita. `[[nome]]` abre a página citada, com sugestões enquanto se digita, e a lateral mostra onde a página é citada.
- Estudos › Dias: uma página por dia para escrever livremente, com calendário, busca, o que você escreveu na mesma data antes e, ao lado, o que o app registrou (foco, tarefas, leitura, revisões e hábitos).
- Tarefas: `Dia de fazer` e `Prazo` são escolhas separadas, também na captura (`Lista 3 quinta, prazo sexta`). A semana mostra `Prazos perto` e marca o dia da entrega, e mudar a tarefa de dia não mexe no prazo.
- Tarefas › Rotina: a semana que se repete em uma grade. Arraste para criar um bloco, puxe a borda para mudar a duração e, ao lado, troque dias, horário e tipo (agora com `Exercício`). Dá para marcar que o horário serve para estudar ou pular só esta semana, e a tela soma o tempo que sobra.
- `Fechar o dia`: mostra o que rendeu, pergunta para onde vai cada tarefa que sobrou, guarda uma linha na página do dia e mostra como fica amanhã. A Início convida na hora marcada (21h30, ajustável em Tarefas › Rotina), e a página de hoje tem o botão.
- Tarefas › Revisão: a semana por matéria, o que você escreveu, tarefas adiadas ou sem dia para decidir, prazos e provas à frente e o tempo livre da próxima semana. Até três prioridades ficam no topo da Início.
- Anotações: `- [ ] Resolver a lista @sexta` cria a tarefa naquele dia.
- Conquistas (`Ctrl+9`): 20 medalhas de foco, estudos, leitura, tarefas, constância e Jardim, com o andamento de cada uma e as que estão mais perto. O que você já fez no app conta desde a primeira abertura.
- Conquistas › Sequência: dias seguidos com qualquer estudo, leitura, tarefa ou hábito. Sete dias ativos guardam uma proteção (até duas), usada sozinha quando um dia passa em branco. Não se compra.
- Conquistas › Itens: nove itens ganhos com medalhas. Cinco vestem o pet em todas as telas e quatro enfeitam o Jardim.

### Alterado

- Tarefas: a aba `Rotina` substitui o botão e o painel `Minha rotina`. Apagar um bloco pode ser desfeito.
- Ajustes: a semana de foco usa as mesmas cores de Tarefas para faculdade, trabalho e estudo.
- Início: em `Seu dia`, a linha do horário atual fica por cima da régua, sem empurrar nem cobrir as horas, e o dia vai até as 22h. Um compromisso de uma hora ocupa exatamente uma hora da régua.
- Início: as setas dos blocos dizem para onde levam (`Abrir Tarefas`, `Abrir Leitura`), em um balão próprio.
- Tarefas: `Cancelar` e `Salvar` ficam sempre à vista no cartão da tarefa, mesmo em telas baixas.
- `estudy-mcp`: `tarefas_abertas` devolve `day` (dia de fazer) e `deadline` (prazo) no lugar de `due_at`.
- `estudy-mcp`: opção desconhecida agora é recusada, em vez de abrir o banco padrão.

## [0.9.0] - 2026-12-23

### Adicionado

- Jardim (`Ctrl+8`): cada bloco de foco vira uma planta, maior conforme os minutos. Mostra o dia, a semana, o mês e o ano, com `Herbário` (13 espécies conquistadas estudando) e `Ritmo` (melhores horários e tempo por assunto).
- Foco: ao fim do tempo, escolha entre continuar, pular a pausa ou parar, com a opção de continuar direto nas próximas vezes.
- Foco: a planta escolhida cresce no meio do relógio durante o bloco.
- Início: `Pomodoro` abre em tela cheia pelo botão do cartão ou clicando no relógio; Tarefas, Seu dia e Leitura ganham o mesmo botão.
- Foco: sons `Mar`, `Lareira` e `Ruído marrom`.
- Pet: um gato que aparece na faixa da Início, na estante, ao lado do relógio do Foco, nas telas vazias e ao concluir tarefas e blocos. Em Ajustes › Pet dá para escolher nome, pelagem, acessório e onde ele aparece.
- Pet: pisca, respira, boceja, lê, comemora e passeia pelo Jardim. Com o ponteiro em cima, abana o rabo, pula ou espia, se estava dormindo.
- Paisagens da Início e do Jardim se mexem ao abrir a tela e com o ponteiro em cima. Ajustes › Aparência desliga todos os movimentos.
- Temas: cada um tem cena na Início, relógio, forma dos ícones e enfeite próprios nos títulos, nas barras e no fundo.
- Ajustes › Aparência: escolha do relógio do foco e oito fundos para a Início.

### Alterado

- Foco: `Chuva` e `Vento` refeitos, mais graves e com volume menor; os sons surgem, trocam e param aos poucos.
- Foco: bloco interrompido registra só os minutos focados, sem contar pausas. Com 5 minutos ou mais, vira uma muda no viveiro do Jardim.
- Início: o cartão do Jardim mostra os canteiros de verdade e abre a tela nova.
- Foco: saem `Drone Quente` e `Alfa 10 Hz`; quem os usava passa a `Ruído marrom`.
- Leitura: `Estante` e `Diário` cabem na janela sem rolagem; quando há mais livros ou registros, setas passam de página.
- Início: a seta que abre cada módulo virou um botão, alinhado à borda do cartão.

### Corrigido

- Foco: estalos ao trocar ou parar o som.
- Leitura: faixa `Lendo agora` puxando para cinza à direita.

## [0.8.3] - 2026-12-23

### Adicionado

- Ajustes redesenhado em `Aparência`, `Seu dia`, `Seus dados` e `Atalhos`, com prévia do tema, modo automático pelo horário, e opções de animação, textura e tela inicial.
- Ajustes: cópias do banco dentro do app (criar, exportar, restaurar com confirmação e cópia automática).
- Foco: tarefa sugerida ao abrir, `A seguir`, passos da tarefa, blocos do dia e minutos da semana ao redor do relógio.
- Hábitos: últimas 8 semanas ao lado de cada hábito e, em janelas altas, os 30 dias um a um.
- Tarefas: `Depois desta semana` lista as próximas com data, e `Sua semana` soma os compromissos.
- Leitura: capas buscadas na Open Library pelo título e autor, várias por vez, e guardadas no computador (cerca de 25 KB cada). `Trocar capa` procura por nome, ISBN, código da Open Library ou número da capa. A busca pode ser desligada em Ajustes › Aparência.
- Leitura: biblioteca em capas ou lista, com ordem e filtros, próximo da fila, trecho para reler, uma linha sobre o dia, previsão de término e meta do ano como prateleira.
- Estudos: folha pautada na anotação ainda vazia; clicar nela começa a escrever.

### Alterado

- Cabeçalho, margens e rolagem iguais em todas as telas.
- Preferências do app passam a morar no banco; os arquivos antigos ainda são lidos na primeira abertura.
- Tarefas: a tarefa em destaque não se repete na lista de hoje e `Sem dia` tem a altura do conteúdo.
- Leitura: estante de lombadas trocada por capas de frente sobre tábuas, com desenho próprio para livro sem capa.
- Leitura: `Sortear outro` só sugere o próximo livro; `Começar` abre.

### Corrigido

- `Ctrl+N` abre a tarefa nova em qualquer tela.
- Desligar a textura mantém a cor de fundo do tema em vez do cinza da janela.
- O hábito `Estudar Inglês` passa a ser marcado pela matéria `Inglês Técnico`.

## [0.8.2] - 2026-12-22

### Adicionado

- Hábitos redesenhados: abas `Semana`, `Mês` e `Ritmo`, hoje em cartões de um clique, próximo passo em destaque, meta por semana e cadastro em uma linha (`Academia 3x`, `Ler — 10 páginas`).
- Hábitos: salvar páginas na Leitura ou registrar um estudo marca o hábito correspondente.
- Estudos e Segundo Cérebro num caderno só: sumário à esquerda, anotação do assunto à direita, `Soltas` para o que ainda não tem assunto e um mapa do que está ligado.
- Caderno: página em branco com começos prontos, trecho selecionado vira cartão e o campo do topo guarda ideias e links.

- Leitura redesenhada: livro aberto, estante de lombadas, calendário, diário, trechos e ritmo. O campo do topo aceita `p. 260`.
- Leitura: um trecho vira nota do Segundo Cérebro ou cartão da matéria, e salvar a página marca o hábito de leitura.
- Estudos: aba **Caderno** com o sumário de cada matéria (assuntos, partes, memória e próxima revisão), assunto digitado direto no sumário com a parte em fichas, ementa colada em uma caixa, anotação por assunto e revisão de um assunto só.
- Estudos: busca de assuntos (no painel e em `Ctrl+K`), renomear, mudar de parte e reordenar.
- Estudos: cartões, erros e notas do Segundo Cérebro ligados a um assunto; nota que cita `[[assunto]]` aparece sozinha.
- Estudos: acertos e erros de questões e de revisões por assunto, no marcador e em `Desempenho`.
- Estudos: registro em uma linha (`40min cálculo`, `12/15 história` ou só o assunto, que volta para revisão no dia seguinte), com o registro detalhado atrás de `Mais detalhes`.
- Estudos: revisão guiada, um item por vez, com `Espaço` para ver a resposta, `1`–`4` para avaliar e `Esc` para sair.
- Estudos: edição de matéria (nome, meta por volta, data da prova) e meta semanal ajustável, inclusive sem meta.
- Ligações: livros e tarefas pertencem a matérias; focar neles conta na matéria, e `#matéria` numa tarefa nova faz a ligação.
- Um erro anotado vira a revisão `Refazer` do dia seguinte.
- Cartões: baralho da matéria com situação de cada um, correção do cartão selecionado e cadastro em lote (`pergunta ; resposta`).
- Erros: anotação com causa e correção de uma vez, filtro por matéria, gráficos por causa e matéria e botão para virar cartão.
- Desempenho: período de 7, 30, 90 dias ou tudo, calendário de 16 semanas, detalhes por matéria, próximos 7 dias e registros recentes.
- Registro detalhado com matéria, assunto e data passada; um registro feito por engano pode ser apagado.

### Alterado

- Estante com mais acabamento: três encadernações, volume nas lombadas, sombra de apoio, veios na madeira e enfeites detalhados.
- Entrada de tela por tipo de mudança: outro módulo sobe e aparece, outra aba só aparece e o Foco aparece devagar.
- Removido o arco de módulos (`Ctrl+M`); a barra lateral e a busca (`Ctrl+K`) fazem o mesmo.
- Resposta visual: o clique ganhou cor própria, trocar de aba anima como trocar de módulo, o livro sobe aos poucos na estante e nuvens e pássaros do banner se movem sob o ponteiro.
- Desenhos: o mapa do Caderno destaca o item sob o ponteiro; o calendário de 16 semanas ganhou cores opacas, nome dos meses e legenda.
- Polimento: nome do autor legível na capa no tema escuro, notas soltas com título inteiro, cabeçalhos com o mesmo ícone, dicas do quadro só ao arrastar e textos de tema em Ajustes.
- A tela separada do Segundo Cérebro (lista, filtros e grafo) saiu; as notas continuam, no caderno dos Estudos.
- Estudos abre no `Caderno`: matérias, `Para hoje` e a semana à esquerda, o sumário no meio e o marcador do assunto à direita. O banner e os quatro indicadores saíram.
- Um assunto registrado de novo antecipa a revisão que já existia, em vez de criar outra igual.
- O cabeçalho de Estudos segue o de Tarefas: ícone, título, visões, registro rápido e `Registrar`.
- O foco de uma matéria pergunta a duração antes de começar, como nas tarefas.
- A barra lateral aberta continua aberta ao trocar de módulo; fecha no `‹`, clicando fora, com `Esc` ou `Ctrl+B`.
- A barra desliza ao abrir e a tela nova sobe alguns pixels; sem quadros extras em repouso.
- Minimizar, maximizar e fechar ficam no mesmo canto em todas as telas, inclusive no foco em tela cheia.

### Corrigido

- Foco: a barra lateral fica disponível, e escolher um módulo, `Sair do foco` ou `Esc` saem de fato.
- A Leitura não mostra mais livros de exemplo a quem ainda não cadastrou nenhum, nem presume 250 páginas em livro novo.
- Abrir e fechar a barra pela marca `e` levava à `Início`.
- A meta semanal somava o histórico inteiro, e não a semana.
- Avaliar uma revisão registrava 15 minutos que ninguém estudou.
- Uma revisão já avaliada nunca mais voltava a contar como pendente.
- Uma revisão para daqui a 3 dias podia mostrar o intervalo, como `Em 14d`.
- Quem não tinha matérias via dados de exemplo, que voltavam ao apagar tudo.
- Não dava para mudar o nome nem a meta de uma matéria.

---

## [0.8.1] - 2026-12-22

### Adicionado

- Contorno ao passar o mouse nos cartões do quadro, da agenda e da leitura; botões com estado de ponteiro e clique.
- Cartão-resumo com ícone, linhas e andamento no quadro, na agenda e na leitura.
- Captura rápida entende data, período e horário no fim da frase (`amanhã à tarde`, `quinta às 15h30`, `dia 5`, `28/12`).
- `Minha rotina`: faculdade, trabalho e estudo cadastrados uma vez, como compromissos semanais.
- Tempo livre de cada dia (07:00–23:00) na `Semana`, com sugestão de tarefa que cabe na janela de hoje.
- `Ficou para trás` em `Tarefas`, com `Trazer para hoje`.
- Na `Semana`: contorno ao passar o mouse, cartão-resumo em tarefas e compromissos, `+ adicionar` no espaço livre de cada dia e bloco `Sua semana`.
- Aba `Mês` em `Tarefas`: grade do mês com compromissos e tarefas, painel do dia com tempo livre, criar, editar e apagar.
- Recuos de texto nomeados (`INSET_*`), mais folga em `Tarefas` e trava nas telas convertidas.

### Alterado

- `Semana` redesenhada: hoje em destaque por período, `Sem dia` na lateral, progresso por projeto e cartões com a faixa do projeto.
- `Tarefas` passa a ter `Semana`, `Quadro` e `Mês`; `Ctrl+5` abre o `Mês`.
- O play de uma tarefa pergunta a duração antes de começar e não abre mais a tela cheia.
- O cronômetro do topo é uma cápsula só, também em andamento: pausar, tarefa e tempo (clicar no tempo expande).
- Na `Semana`, blocos de mesma altura e mais folga entre a borda e o texto.
- A legenda de cores saiu; as horas por tipo ficam em `Sua semana`.
- Data por extenso e hábitos no mesmo cartão do cabeçalho; captura no centro exato da faixa.
- O compromisso atual fica no centro do topo, e os controles de janela perderam o fundo.
- `Painel` e claro/escuro saíram do topo para o rodapé da barra lateral; abrir a barra não move os ícones.
- `Seu dia` com horário e duração em cada bloco, selo `agora` e barra de andamento.
- `Leitura` com a capa numa prateleira, título em serifa e mais largura que `Finanças`.
- O relógio ganhou o título `Pomodoro`.

### Removido

- Tela `Agenda`, com a visão em lista, os filtros por categoria, etiqueta e projeto e o cartão do dia.

### Corrigido

- Em telas de 1366px os vasos do jardim cabem em uma fileira.

---

## [0.8.0] - 2026-12-22

### Adicionado

- Componentes padrão de tela (`page_shell`, `section_card`, `action_button`, `list_row`, `empty_state`), usados em `Estudos`.
- `Início` em três colunas: kanban de tarefas com arrastar, `Seu dia` com o que ficou para trás, relógio com jardim, `Leitura` e um bloco de `Finanças` ainda vazio.
- Modo `Personalizar`: fundo do topo, blocos visíveis, ordem das colunas e cidade.
- Clima na faixa superior (Open-Meteo, sem chave). Desligado até o usuário informar uma cidade; é a única consulta que envia esse dado para fora.
- `estudy-app` (um serviço por módulo) e `estudy-mcp` (MCP somente leitura por stdio).
- Regras do projeto verificadas na CI e em hooks de Git (`.githooks/`).

### Alterado

- `Início` redesenhada: saem o grafo de notas e o som de foco (continuam nos módulos).
- Cartões sem borda; barra lateral estreita só com ícones.
- Barra lateral aberta redesenhada: áreas em grupos (`Hoje`, `Estudar`, `Cuidar`), relógio sempre à vista e botão de recolher; sai o balão com a frase do mascote.
- Ícones de traço na cor de cada área, sobre fundo pastel, na barra lateral (aberta e recolhida) e nos títulos dos blocos da `Início`.
- Cabeçalho da `Início` com nuvens, árvores, lua e estrelas no modo escuro e hábitos em cápsula; jardim com cena própria e progresso por ciclo.
- `Leitura` na `Início` com página atual, percentual e avanço rápido; colunas do kanban com ponto de cor, contagem e aviso quando vazias; `Finanças` mostra o que o módulo vai trazer. O link `Abrir Projetos` saiu do quadro.
- `Seu dia` virou linha do tempo por hora, com compromissos em blocos proporcionais, marcador do horário atual (hora local) e clique no horário vazio para adicionar. A janela de detalhes cobre a tela inteira e fecha no `×`, no `Esc` ou clicando fora.
- Paisagem do cabeçalho com duas serras, mata, lago com reflexo do sol, arvoredo em dois tons e pássaros.
- O clique num horário vazio ou num compromisso do `Seu dia` abre uma janela para criar ou ver detalhes. Cartões do quadro e da agenda mostram um resumo quando o ponteiro fica parado.
- Fundo com folhinhas e brilhos espalhados, céu azul, data em folhinha, barra do topo com o compromisso atual e botões agrupados.
- O tema claro/escuro ficou em um único botão no topo; o ícone de `Ajustes` deixou de parecer um sol.

### Corrigido

- Saudação, datas e registros usam o horário local; antes usavam UTC e o dia virava às 21h em UTC-3.
- O bloco de foco iniciado por `Estudar` credita os minutos na matéria; o iniciado por uma tarefa soma um pomodoro.
- A porcentagem de hábitos passa a ser medida contra a meta semanal.
- Bordas serrilhadas no `Canvas` (feature `web-colors` removida) e textos que ignoravam a escala de fonte.

---

## [0.7.1] - 2026-12-18

### Adicionado

- **Widget compartilhado de capa editorial `2:3` (`estudy-ui-kit::book_cover`):** proporção padronizada `2:3` em toda a interface (`88×132` na `Início`, `40×60` na lista da `Estante` e `80×120` no *Reader Companion*), exibindo a capa em cache com corte limpo (`ContentFit::Cover`) ou capa tipográfica minimalista com cor da categoria.
- **Prévia interativa `Jardim & Enfeites` (`estudy-ui/src/features/home/garden_canvas.rs`):** canteiro estilo Forest em `Canvas` que evolui por estágios conforme os ciclos de foco concluídos hoje (`Semente Plantada` -> `Plântula Ativa` -> `Broto Firme` -> `Cerejeira` -> `Pinheiro` -> `Floresta Mágica`) e alterna enfeites visuais (`Mochi`, `Pedra Zen`, `Lanterna`, `Cogumelos`).
- **Descoberta automática de players MPRIS (`apps/estudy-desktop/src/spotify.rs`):** varredura dinâmica de interfaces `org.mpris.MediaPlayer2.*` ativas no barramento de sessão em vez de depender exclusivamente do nome fixo do Spotify.
- **Grafo de notas, painel de Estudos, controles de janela e ícones (`ui-kit`, `second_brain`, `studies`, `focus`):** grafo estilo Obsidian com preview na `Início`, banner com 4 KPIs em `Estudos`, ícones `StarFilled`, `SkipForward`, `Minus` e `Square`, estrelas preenchidas e capas na `Estante`, células mais altas na `Agenda`, Pomodoro no topo fora da `Início` e botões de janela.
- **Preview conectado às telas reais e smoke tests (`estudy-preview`, `view_smoke.rs`):** alternância `Telas Reais | UI Kit`, seletor de rotas, tema/polaridade e viewports (`Fluido`, `1360×840`, `950×960`), além da suíte `crates/estudy-ui/tests/view_smoke.rs` cobrindo `app.view()` em todas as rotas, estados (`Loading`, `Error`, `Empty`, `Ready`), overlays, presets e escalas `FontScale`.
- **ADR-0004 e System Design:** documentados em `docs/adr/0004-modular-ui-and-wgpu-only.md` e `docs/architecture/system-design.md`, com atualização de `docs/architecture/c4-overview.md` e `crates/estudy-ui/README.md`.

### Arquitetura e Performance

- **Backend único `wgpu`:** removido `"tiny-skia"` de `Cargo.toml` e as features `gpu`/`cpu` dos binários (`estudy-desktop` e `estudy-preview`), mantendo `wgpu` e `image`.
- **Otimizações no hot path (`EntityId`, `image::Handle`, `canvas::Cache`):** `EntityId` passou a derivar `Copy`, capas e arte do Spotify reutilizam `image::Handle` único após carregamento e `NotesGraphProgram`, `FocusRingProgram` e `GardenBedProgram` usam `canvas::Cache` persistente (com cache de posições fora de `CursorMoved`).
- **Modularização por módulos donos (`estudy-ui`):** criado `shared/mod.rs` (eliminando imports cruzados e o ciclo `home <-> projects`), extraídos `shell/` (`sidebar`, `top_bar`, `overlays`), `features/settings/view.rs` e popups de `focus`/`habits`, substituídas flags soltas por `ActiveOverlay` e fatiada `home/view.rs` em `home/cards/` emitindo `HomeDeskEvent` via `Element::map` (sem `Arc<dyn Fn>` por frame).
- **Efeitos explícitos (`AppEffects`):** `EstudyApp::update_with_effects` sinaliza quando `DesktopShell::update` deve sincronizar áudio, persistir mudanças sujas ou drenar tarefas em segundo plano.

### Aprimorado e Corrigido

- **Redesign Fiel à Proposta B na Tela Inicial (`estudy-ui/src/features/home/`):** removida a limitação de largura e integrada a altura útil da janela (`effective_content_height`), expandindo `Plano de Hoje`, `Segundo Cérebro` (`graph_h` adaptativo `>= 222px`), `Leitura` (`6fr`) e `Jardim & Enfeites` (`4fr`) até a base em `1920×1080`, com superfícies internas sem borda dupla (`soft_surface_borderless_style`), marcadores sutis `1` -> `2` -> `3` e pílulas translúcidas (`soft_pill_chip`).
- **Régua horizontal no topo e Plano de Hoje unificado (`home/view.rs`):** faixa superior única combinando `1 Seu dia no tempo` (`08:00–20:00`) e `Hábitos de Hoje`, enquanto a ala esquerda reúne o card `Plano de Hoje` leve (`Matéria` do ciclo, `Compromissos Fixos` limpos sem duplicar tarefas Kanban via `home_fixed_schedule_slots`, janela livre tracejada e `Ações para Fazer`).
- **Pomodoro compacto e áudio unificado (`estudy-ui/src/features/focus/`):** card `2 Bloco de Foco & Som` enxuto com dial `94×94` contínuo em repouso (`is_idle`), botão `Iniciar` agrupado com os presets `25/5 | 50/10 | 15/3 | Pausa` e bandeja `[Som de Foco | Música]` em linha única sem caixa aninhada mesmo a `1360px`.
- **Trilho lateral `58px` limpo, capas e rotas fluidas (`shell/sidebar.rs`, `widgets.rs`, `bookshelf`, `studies`, `habits`, `projects`):** marca `e` no topo da barra recolhida sem botões espremidos nem mascote solto, busca automática de capas enfileirada para todos os livros, jaqueta editorial `2:3` legível sem cortes no título, remoção do teto de `1360px` nas telas secundárias e grade semanal fluida em `Tarefas`.

### Performance & Benchmark

- **Memória e inicialização em `release` (`wgpu`):** `RssAnon` privada medida em **`31,12 MiB`** (abaixo do teto de `45 MiB`), `VmRSS = 134,61 MiB`, boot em **`27 ms`** e `330 ms` (~`16,5%`) de CPU nos 2s iniciais.
- **Binários e suíte de testes:** `estudy-desktop` com **`24,80 MiB`**, `estudy-preview` com **`21,23 MiB`**, `cargo fmt`, `cargo clippy -- -D warnings`, testes de workspace, doctests e `view_smoke` aprovados em `release`.

---

## [0.7.0] - 2026-12-01

### Adicionado

- **Domínio de Estudos Completo (`estudy-domain/src/studies.rs`):** ciclo contínuo de matérias (`current_cycle_subject`, `advance_subject_turn`), revisões espaçadas em modo fixo (`1/7/14/30d`) e adaptativo simplificado (`FSRS` por estabilidade/dificuldade), flashcards (`Active Recall`), caderno de erros e agregadores puros de precisão e tempo diário.
- **Domínio da Estante de Leituras (`estudy-domain/src/bookshelf.rs`):** livros por formato/unidade (`páginas`, `%`, `minutos`, `capítulos`), prateleiras personalizadas, logs de progresso com promoção automática (`Quero ler -> Lendo -> Lido`), avaliação em meias estrelas (`1..=10`), citações, URL de capa `Open Library` sem dependências pesadas de rede e sorteio `TBR` (`pick_tbr_book`).
- **Persistência SQLite e busca FTS5 (`estudy-storage`):** repositórios em lote `SqliteStudiesRepository` e `SqliteBookshelfRepository` (leitura sem consultas `N+1` e gravação incremental de `dirty`/`deleted` no fechamento e saída do app desktop) integrados à busca global (`Ctrl+K`) para matérias e livros.
- **Interfaces `Estudos` e `Estante` em Split-View (`estudy-ui`):** navegação direta pela sidebar (`Ctrl+6` / `Ctrl+7`), captura inline em 1 linha, `Flashcards` e `Caderno de Erros` sem modais extras, gráfico `SubjectStudyBarsCanvas` em `Canvas` cacheado + `SparklineCanvas`, e *Reader Companion* com `+5p/+10p`, `Sortear TBR`, metas anuais e disparo direto do Pomodoro (`▶ Focar agora` / `▶ Ler em Foco`).
- **Suíte de testes automatizados:** novos cenários em `estudy-domain`, `estudy-storage` e `estudy-ui` (`studies_and_bookshelf_flows.rs`) cobrindo ciclo, revisões `Fixed`/`FSRS`, flashcards, erros, estante, sorteio `TBR`, `Ctrl+K` e ação `Desfazer`.

### Corrigido

- **Workflow de CI no GitHub Actions (`.github/workflows/ci.yml`):** informado `toolchain: stable` obrigatório na action `dtolnay/rust-toolchain`, ajustado `timeout-minutes: 25` e sincronizados os modos `--quiet`/`--quick` no `scripts/bench_and_validate.sh`.

### Performance & Benchmark

- **Memória e inicialização em `release` (`wgpu`):** `RssAnon` privada medida em **`30,56 MiB`** (abaixo do teto de `45 MiB`), `VmRSS = 133,91 MiB`, `VmHWM = 133,91 MiB`, boot em **`24 ms`**, `38` threads e `330 ms` (~`16,5%`) de CPU nos primeiros 2 segundos.
- **Binários e suíte de testes:** `estudy-desktop` com **`22,19 MiB`**, `estudy-preview` com **`16,85 MiB`**, **99/99 testes** passando em `cargo test --release --workspace` (média de **`780,67 ms`**, mediana **`780,67 ms`**, σ = `5,46 ms` em 5 execuções após aquecimento).

---

## [0.6.4] - 2026-12-01

### Adicionado

- **Fechamento ao clicar fora em todas as camadas flutuantes (`estudy-ui-kit`, `estudy-ui`):** `drawer_backdrop`, `modal_surface`, `floating_drawer`, menu de contexto, notificações e balão do Mochi agora isolam cliques internos com `iced::widget::opaque` e fecham imediatamente ao clicar fora do painel.
- **Captura rápida inline na `Início` (`QuickCaptureKind`):** barra única com seletor `[ Tarefa | Nota | Compromisso ]` que cria itens direto da tela inicial sem trocar de rota.
- **Criação inline em `Tarefas`, `Agenda` e `Hábitos`:** campo rápido no cabeçalho e `+ Adicionar` direto em cada dia ou coluna do Kanban, painel lateral persistente na `Agenda` com entrada rápida na data selecionada e criação rápida dentro do popup de Hábitos.
- **Botão `Excluir` no modal de edição de tarefa** (`features/projects/modals.rs`) e ação direta `▶` nos cartões de tarefa da `Início` e de `Tarefas` para iniciar o Pomodoro na tarefa sem trocar de fluxo antes.
- **Split-View completo no `Segundo cérebro`:** painel esquerdo retrátil (`[◧]`) com busca, captura rápida e filtros por tipo/tag ao lado do palco de escrita/leitura (`[ Escrever | Ler ]`) ocupando toda a altura da janela.
- **Flag `--version` / `-V` e princípios registrados no `DESIGN.md`:** `estudy-desktop` e `estudy-preview` respondem à versão do manifesto em linha de comando e o guia visual passa a registrar as 6 regras permanentes de usabilidade e densidade na Seção `1.1`.

### Alterado

- **`Início` em `7fr / 5fr`:** layout aberto com pílula viva do Pomodoro no cabeçalho, **Para fazer** + **Notas recentes** à esquerda e **Agenda de hoje**, **Hábitos** (2 colunas) e gráfico leve **Constância · 14 dias** à direita.
- **Popups rápidos de Hábitos e Foco mais completos:** popup de Foco agora oferece predefinições (`15/3`, `25/5`, `50/10`), seleção de trilha (`DspTrack`) e botão `Reiniciar` sem sair da tela atual; ações da `Início` deixam de forçar troca abrupta de rota.
- **Visão `Semana` de `Tarefas` mais limpa:** bandeja **`Sem dia`** retrátil por padrão, `5` dias úteis completos (`206px` por coluna) visíveis em `1360×840`, e pílula de status exibida apenas quando a tarefa está em andamento ou atrasada.
- **`Agenda` dividida em `8fr / 4fr`:** grade mensal compacta (`74px`) à esquerda e painel fixo do dia selecionado à direita, além de calendário mensal enxuto (`38px`) e botão `+ Novo hábito` no cabeçalho em `Hábitos`.

### Removido

- **Poluição visual e blocos pesados:** removidos os cartões sólidos Terracota/Musgo e a paisagem de destaque da `Início`, as 28 caixas tracejadas `"Arraste para cá"` em repouso na visão semanal de `Tarefas` (exibidas agora somente durante o arraste), o modal obrigatório ao editar notas na tela de `Segundo cérebro` e o botão redundante `Timeline Hoje` do rodapé da barra lateral.

### Corrigido

- **Prevenção de cliques acidentais e testes de fluxo (`usability_flows.rs`):** contratos MVU atualizados e novos testes (`uf13`, `uf14`, `uf15`) cobrindo captura inline na `Início`, criação inline por dia/coluna em `Tarefas` e fechamento por backdrop em todos os overlays.
- **Sincronização do editor no `Segundo cérebro` e captura de tela (`main.rs`, `second_brain/state.rs`):** `SecondBrainState::load_notes`, `DeleteNote` e `RestoreNote` agora atualizam `body_editor` junto com a nota ativa, e o modo `--screenshot` encadeia `window::screenshot` sem reconstruir a árvore antes da leitura de GPU, mantendo o conteúdo de `text_editor` intacto.

### Performance & Benchmark

- **Memória e inicialização em `release` (`wgpu`):** `RssAnon` privada medida em **`30,51 MiB`** (abaixo do teto de `45 MiB`), `VmRSS = 133,97 MiB`, `VmHWM = 133,97 MiB`, boot em **`25 ms`**, `38` threads e `270 ms` (~`13,5%`) de CPU nos primeiros 2 segundos.
- **Binários e suíte de testes:** `estudy-desktop` com **`21,81 MiB`**, `estudy-preview` com **`16,85 MiB`**, **88/88 testes** passando em `cargo test --release --workspace` (média de **`855,61 ms`**, mediana **`815,26 ms`**, σ = `102,65 ms` em 5 execuções após aquecimento).

---

## [0.6.3] - 2026-11-28

### Adicionado
- **Captura de Telas via CLI e Servidor MCP Visual** (`apps/estudy-desktop/src/screenshot_cli.rs`, `scripts/estudy_ui_mcp.py`): flags `--screenshot` e `--subview` (`week`, `calendar`, `kanban`, `list`, `task-modal`, `day-peek`, `note-modal`, `today-drawer`, `palette`, `focus-running`) com dimensões fixas sob demanda para inspecionar cada tela e modal em `1360×840` e `950×960`.
- **Ação `Desfazer` para Exclusões e Novos Fluxos Diretos** (`crates/estudy-ui/`): botão `Desfazer` no canto inferior esquerdo após excluir tarefa, hábito, nota ou compromisso; criação de projetos direto na interface (`+ Projeto`); edição do nome de exibição e do bloco Pomodoro padrão em **Ajustes** (`Perfil & Ritmo de Foco`); inclusão de notas e hábitos na busca `Ctrl+K`; e exclusão lógica de eventos da Agenda no SQLite (`soft_delete_event`).

### Aprimorado
- **Polimento Visual, Modo Escuro e Responsividade**: contorno dos 17 `IllustratedIcon` adaptado para Modo Escuro via `illustrated_svg_themed`, paisagem do Hero integrada sem caixa de fundo, gráfico de Constância com curva Bézier e preenchimento em gradiente vertical, `89` ícones monoline (`Icon::Check` e `Icon::Circle` adicionados), círculos de check limpos sem anel duplo (`radio_check_circle`), molduras tracejadas (`dashed_frame`), scrollbars sutis de `5px` e os 3 cartões inferiores da Home alinhados pela base em largura padrão.
- **Tarefário, Agenda, Hábitos, Segundo Cérebro e Foco Sem Cortes**: visão `Semana` com 7 colunas completas roláveis horizontalmente (`248px`), limiar de `6px` antes de iniciar arraste para preservar cliques, pílula flutuante do timer movida para o canto inferior direito (oculta na tela Foco), Card do Dia clicável com edição/exclusão e `Lista` mensal na Agenda, cartões do Segundo Cérebro adaptativos em 2/3/4 colunas com tags removíveis e URL em `Link`, e validação em `usability_flows.rs` ampliada para 12 jornadas (`UF-01..UF-12`).

---

## [0.6.2] - 2026-11-26

### Adicionado
- **Fontes Estáticas OFL + `Shaping::Advanced`** (`crates/estudy-ui-kit/src/fonts.rs`): embutimento de 9 arquivos TrueType estáticos (`Newsreader 16pt` Regular/Medium/Italic real, `DM Sans` Regular/Medium/SemiBold/Bold e `JetBrains Mono` Regular/Medium) com modelagem HarfRust ativa em todos os componentes para eliminar colisão de letras e serrilhado.
- **Iconografia Ilustrada Colorida (`IllustratedIcon`) + Monoline `1.75px`** (`crates/estudy-ui-kit/src/icons.rs`): 17 ícones vetoriais multi-cor sem filtro monocromático para módulos da barra lateral, períodos do dia, prioridades e medalhão do gatinho **Mochi**, acompanhados de 87 ícones de linha limpa (`1.75px`) em tamanhos inteiros.
- **Manipulação Direta e Modais Previsíveis em `Tarefas`** (`crates/estudy-ui/src/features/projects/`): abertura direta em `[ Semana | Calendário | Kanban ]`, bandeja `SEM DIA`, período `Qualquer hora`, conclusão `○ -> ✓` e giro de status em 1 clique no cartão, Drag & Drop entre dias e períodos, menu de contexto no cursor (botão direito), modal de tarefa multi-linha real (`text_editor`), Card do Dia no calendário e exclusão lógica persistida no SQLite (`soft_delete_task`).

### Alterado
- **Motor Gráfico GPU (`wgpu`) por Padrão**: ativado em `estudy-desktop` e `estudy-preview` com correção gama linear nas fontes, sombras suaves em cartões/modais e `RssAnon` medido em `~30.1 MiB` (mantendo a feature `cpu` opcional).
- **Moldura Limpa e Composição Editorial das Rotas** (`crates/estudy-ui/`): remoção da Topbar global e da segunda barra lateral contextual; nova barra lateral única (`216px` expandida ou `58px` apenas com ícones), pílula flutuante de Pomodoro somente quando o timer está rodando, `Home` reestruturada (Hero com `+ações`, 3 cartões contrastantes com Mini-Calendário e 3 colunas acionáveis), `Hábitos` com `+ Novo hábito` integrado, `Segundo Cérebro` em grade ampla com modal multi-linha e `Agenda` enxuta em `[ Calendário | Lista ]` — mantendo intactas todas as cores do tema `Oliva Orgânico`.

---

## [0.6.1] - 2026-11-25

### Adicionado
- **Persistência SQLite v2 (`0002_habits_and_weekly_turns.sql`)**: suporte a `weekly_turns` no `CHECK` de `projects`, novas tabelas `habits` e `habit_logs`, repositórios `SqliteHabitsRepository` e `SqliteSecondBrainRepository` (integrado a `notes` + `FTS5`) e sincronização seletiva (*dirty tracking*) em `apps/estudy-desktop`.
- **Popups de Projeto e Tarefa (`QuickPopup::ProjectOverview`, `QuickPopup::TaskQuick`)**: clicar em um card de Projeto na Home abre visão rápida com tarefas clicáveis e botão `Play` para iniciar o Pomodoro sem sair da tela.
- **Barra de Status Inferior Sob Demanda (`34px`)**: aparece somente quando há Pomodoro ativo ou aviso transitório, liberando 100% da altura quando inativa.
- **Tela funcional de Ajustes (`AppRoute::Settings`)**: seletor direto dos 5 presets de tema, alternância Claro/Escuro e mapa de atalhos (`Ctrl+K`, `Ctrl+B`, `Esc`).
- **Suíte de Testes de Usabilidade (`crates/estudy-ui/tests/usability_flows.rs`)**: 7 jornadas ponta-a-ponta (`UF-01` a `UF-07`) cobrindo ações rápidas sem sair da tela, foco em 1 clique, pilha do `Esc`, regra anti-dupla-sidebar e zero *dead ends*.

### Aprimorado
- **Barra Lateral Sobreposta (Zero Reflow)**: trilho compacto de `72px` com micro-labels legíveis e ícones literais (`CheckSquare` para Projetos, `BookOpen` para Notas); ao expandir (`248px`), sobrepõe o palco via `stack!` com *scrim* clicável, exibindo apenas as 5 rotas ativas + *Ações Rápidas* + *Ajustes*.
- **Header Opinativo (`48px`) e Home Enxuta**: busca centralizada (`Ctrl+K`), 4 utilitários transversais (`Hoje`, `Hábitos X/Y`, `Focar`, `Notificações`) e remoção do cartão decorativo de perfil e do bloco "Hoje" duplicado na Home.
- **Contraste Tipográfico e Fluidez**: aprofundamento de `text_primary`, `text_muted` e bordas sutis em `OlivaOrganico` e `EstudyMenta` (Light/Dark), correção do disparo imediato do timer no botão `Play` de tarefas e remoção da feature `crisp` no `tiny-skia`.

---

## [0.6.0] - 2026-11-25

### Adicionado
- **Módulo de Hábitos** (`estudy-domain/src/habits.rs` e `estudy-ui/src/features/habits/`): grade semanal (`SEG`–`DOM`), criação inline sem sair da tela, resumo "O mês" com percentual global e barras individuais de adesão, além do calendário mensal de constância.
- **Segundo Cérebro** (`estudy-domain/src/second_brain.rs` e `estudy-ui/src/features/second_brain/`): layout *master-detail* na mesma tela (`7fr` grade de notas + `5fr` editor inline `Visualizar | Escrever`), classificação por tipo (*Nota, Ideia, Referência, Link*), pin, tags e exclusão rápida.
- **Projetos — Semana por Turnos**: visão de 5 dias úteis distribuídos em `Manhã`, `Tarde` e `Noite` com criação rápida por turno, cartões Kanban tintados por prioridade e botão direto de foco (`Play`) abrindo o Pomodoro com a tarefa vinculada.
- **Popups de Consulta Rápida (`QuickPopup`)**: leitura de nota, checklist de hábitos do dia e mini-controle de foco acessíveis diretamente da barra superior ou da Home sem trocar de tela (`Esc` fecha).

### Aprimorado
- **Barra Lateral Estável (`220px` <-> `64px`)**: botão de comprimir/expandir fixo no topo esquerdo (`x = 13px`) e ícones alinhados em slots rígidos (`38x36px`) que não se deslocam ao alternar o estado.
- **Alinhamento da Home e Ações na Mesma Tela**: cartões do Hero equalizados (`198px`) e faixa inline de *Hábitos de Hoje* (marcação direta) + *Segundo Cérebro* (abertura em popup).

### Otimizado
- **Fluidez de Scroll em CPU (`tiny-skia`)**: `HeatmapGrid` agrupado em 5 `Path`s retangulares por nível de intensidade (eliminando 1.460 curvas Bézier por frame) e `SparklineCanvas` com `canvas::Cache` por assinatura de dados.
- `scripts/bench_and_validate.sh` ampliado para medir tempo/percentual de CPU em janela de 2s junto de `VmRSS` (`35,06 MiB`, abaixo do teto de `45 MiB`), `VmHWM` e `Threads`.

---

## [0.5.0] - 2026-11-24

### Adicionado
- Tipografia real embutida no binário (`crates/estudy-ui-kit/assets/fonts/`): `Plus Jakarta Sans` (interface), `Lora` (títulos editoriais serifados) e `JetBrains Mono` (horários, timers e métricas numéricas).
- Paleta semântica de 7 categorias (`CategoryColor`: `Sage`, `Terracotta`, `Slate`, `Ochre`, `Lavender`, `Moss`, `Coral`) calibrada para Light e Dark em `estudy-ui-kit`, além do gráfico `SparklineCanvas` e dos primitivos `editorial_heading`, `category_tile`, `category_pill` e `floating_drawer`.
- Nova barra lateral fixa fina (`220px`, recolhível com `Ctrl+B`) com grupos de navegação (*Seu Espaço*, *Aprofundamento*, *Companhia*), badge de tarefas abertas, **cartão do Mascote** com fala contextual e novas rotas no `AppRoute` e `Ctrl+K` (*Hábitos*, *Segundo Cérebro*, *Financeiro*, *Pomodoro*).

### Aprimorado
- Home redesenhada em Painel Bento editorial: saudação serifada, faixa hero assimétrica (`5fr / 7fr`) com cartão tonal **Pulso de Foco 14 dias (`SparklineCanvas`)** e **Ritmo anual 365 dias**, e grade de Projetos com `category_tile` colorido e bolinhas por status.
- Gaveta "Hoje" reconstruída como painel flutuante arredondado (`20px`) com faixa semanal de 7 dias, bloco *Sem horário* tintado, cápsulas proporcionais por duração, divisores `Livre · XhYm` e régua vermelha contínua `Agora · HH:MM`.
- Perfil `dev` do `Cargo.toml` atualizado com `[profile.dev.package."*"] opt-level = 2` para manter a renderização de `tiny-skia` e `cosmic-text` fluida mesmo durante desenvolvimento local.

---

## [0.4.1] - 2026-11-23

### Corrigido e Aprimorado
- Removidas sombras desfocadas (`Shadow`) das superfícies em `estudy-ui-kit` que geravam artefatos visuais e lentidão de redesenho no backend padrão `tiny-skia`, substituindo por hierarquia tonal limpa e borda de `1px`.
- Centralizado e dimensionado dinamicamente o `HeatmapGrid` (365 dias com células arredondadas), respeitando redimensionamento da janela.
- Melhorada a apresentação da Home: removida a saudação duplicada no cartão de perfil, eliminados botões repetidos no cartão "Hoje", colunas equilibradas em largura máxima (`1360px`) e contador regressivo ativo na barra superior (`Focar · MM:SS`).
- Ajustado `apps/estudy-preview` para preencher a largura com equilíbrio e exibir os 87 ícones SVG em grade de 9 colunas sem recortes laterais.

---

## [0.4.0] - 2026-11-23

### Aprimorado
- Polimento visual suave e novos primitivos do `estudy-ui-kit` (cartões com cantos de `16px`, superfícies tonais/macias, divisores finos, seletores segmentados, chips em pílula, barra de progresso, métricas, atalhos `kbd_hint`, `banner_toast` e envelopes padrão de drawer/modal), mantendo contraste WCAG 2.2 AA em todos os 10 temas.

### Adicionado
- Regras de Pomodoro e Modo Foco (`PomodoroTimer`, presets `25/5`, `50/10` e `15/3`, faixas de áudio `DspTrack` e regra de recompensa mínima de `15` minutos) em `crates/estudy-domain`.
- Novo crate `crates/estudy-audio` com motor procedural DSP lock-free (`Silêncio`, `Chuva Marrom`, `Vento Rosa`, `Drone Quente`, `Alfa 10 Hz`) calibrado em `-16 LUFS`, saída via `cpal` e fallback silencioso quando headless.
- Repositório transacional `SqliteFocusRepository` em `crates/estudy-storage` gravando sessão em `study_sessions`, captura rápida em `notes` (`FTS5`) e crédito HMAC-SHA256 respeitando o teto diário de moedas.
- Modo Foco em tela cheia (`Esc` sai mantendo o cronômetro), anel vetorial em `Canvas` (`FocusRingProgram`), dock de áudio DSP, captura pós-sessão e ticker monotônico condicional de 1s em `crates/estudy-ui` e `apps/estudy-desktop`.

---

## [0.3.0] - 2026-11-23

### Adicionado
- Modelo e regras de Calendário Unificado (`CalendarEvent`, recorrência diária/semanal/mensal, eventos multi-dia, prazos de tarefas e cálculo de janelas livres da Timeline "Hoje") em `crates/estudy-domain`.
- Repositórios `SqliteCalendarRepository` e `SqliteSearchRepository` (busca global unificada combinando `notes_fts` via `FTS5` e entidades ativas) em `crates/estudy-storage`.
- Tela de Calendário Unificado (`Ano / Mês / Semana / Dia`) com barra contextual recolhível (`Ctrl+B`), criação rápida de eventos e filtros por projeto/tag, além do Drawer deslizante "Hoje" (seção *Sem horário*, blocos proporcionais, janelas livres `Livre · XhYY` e linha *Agora*).
- Barra de Comando (`Ctrl+K`) completa com busca dinâmica em projetos, tarefas, eventos e notas `FTS5`, além de criação direta via `> nova tarefa <título>`, `> novo evento <título>` e `> focar <N>m`.

### Otimizado e Adicionado (Qualidade, Performance & DevOps)
- Backend `tiny-skia` adotado como padrão no `Iced` (reduzindo o RSS em repouso para ~31 MiB; aceleração GPU `wgpu` disponível via `--features gpu` em `estudy-desktop`), além de `[profile.release]` com `lto = "thin"` e `strip = "symbols"`.
- Cache estático dos 87 handles SVG em `estudy-ui-kit` (coloração via `svg::Style`, zero alocações por frame) e `canvas::Cache` no `HeatmapGrid`.
- Rastreamento seletivo de alterações (*dirty tracking*) em `ProjectsState` e `CalendarState` (zero escritas SQLite durante digitação), cache de entradas ao abrir o `Ctrl+K` e consulta `FTS5` apenas para termos com `>= 2` caracteres.
- Logging estruturado em JSON via `tracing` + `tracing-subscriber` + `tracing-appender` com rotação diária em `cache_dir/logs/` e sem dados sensíveis.
- Script padrão de validação e benchmark [scripts/bench_and_validate.sh](scripts/bench_and_validate.sh) e pipeline CI em `.github/workflows/ci.yml`.

---

## [0.2.0] - 2026-11-22

### Adicionado
- Regras de Projetos, Tarefas multi-projeto, Checklists (`0/20`), Marcos e Matriz de Eisenhower em `crates/estudy-domain`.
- Repositório transacional `SqliteProjectRepository` em `crates/estudy-storage` com carregamento em lote sem consultas N+1, tags, checklists e soft delete.
- Visão de Projetos em `crates/estudy-ui` com barra lateral esquerda contextual recolhível (`Ctrl+B` com mini-calendário mensal e resumo "Hoje"), faixa de próximos eventos, filtros por tag, Kanban 4 colunas, frameworks opcionais (*Marcos & Entregas*, *Matriz Eisenhower*, *Foco Semanal*) e Drawer lateral da tarefa (pin *Em foco* limitado a 5, múltiplos projetos, tags, datas/recorrência, checklist `0/20` e descrição Markdown `Escrever / Visualizar`).

---

## [0.1.1] - 2026-11-22

### Corrigido e Aprimorado
- Barra superior ajustada com atalho de foco, notificações/conquistas e menu compacto de módulos (*Home, Projetos, Calendário, Estudos, Estante, Jardim & Pets, Loja, Configurações*).
- Diário de humor com alternância entre os últimos 7 dias e visão anual, e exibição de todas as 7 molduras no quadro pessoal.
- Barra de comandos (`Ctrl+K`) ampliada com `> +10p <livro>`, Loja e Configurações.
- Leitura e criação do perfil inicial diretamente no banco SQLite local ao abrir o aplicativo.
- Perfil de compilação `dev` ajustado com `debug = "line-tables-only"` para acelerar montagens locais preservando o cache.

---

## [0.1.0] - 2026-11-22

### Adicionado
- Design System `crates/estudy-ui-kit` em `Iced` (`0.14.0`) com os 5 presets oficiais (*Oliva Orgânico, eStudy Menta, Cyber Minimalist, Solar Amber, Velvet Sakura*) em Light/Dark validados em contraste WCAG 2.2 AA (`>= 4.5:1`), catálogo de 87 ícones SVG, 7 molduras de quadro e `HeatmapGrid` anual (365 dias) em `Canvas`.
- Shell MVU `crates/estudy-ui` com Barra Superior (`48px`), Barra de Comando (`Ctrl+K`) e fatia Home em 3 colunas (Perfil + "Hoje", Heatmap 365d + Grade de Projetos em 2 colunas, "Em foco" `X/5` + Diário de Humor + Quadro Personalizável) cobrindo estados Loading, Empty, Error e Ready.
- Binário sandbox `apps/estudy-preview` e ponto de entrada desktop `apps/estudy-desktop` conectando `estudy-storage` + `estudy-domain` + `estudy-ui`.

---

## [0.0.1] - 2026-11-22

### Adicionado
- Estrutura inicial do Cargo Workspace (Edition 2024) com `crates/estudy-domain` e `crates/estudy-storage` e lints estritos (`unsafe_code = "forbid"`, `clippy::pedantic`).
- Núcleo de domínio em `estudy-domain` com identificadores cronológicos `EntityId` (`UUIDv7`), `ClockPort` (`SystemClock` / `FixedClock`), barramento de eventos pós-commit (`EventBusPort`) e cadeia criptográfica HMAC-SHA256 para o razão `wallet_ledger` com teto diário anti-inflação (`150` moedas/dia).
- Camada de persistência `estudy-storage` com resolução XDG (`--data-dir` / `ESTUDY_DATA_DIR`), abertura de conexão SQLite em modo WAL (`cache_size = -4000`), executor transacional de migrações com `PRAGMA quick_check` e `PRAGMA foreign_key_check`, backup automático pré-migração (rotação de 5 arquivos) e exportação de snapshot limpo para nuvem.
- Schema SQLite baseline v1 (`0001_initial_v1.sql`) com as 3 camadas de dados (usuário, economia/gamificação/auditoria e sistema/cache) e busca `notes_fts` (`FTS5`) sincronizada via triggers.
- Documentação fundacional: `README.md`, `DESIGN.md`, `ROADMAP.md`, diagramas C4 e ADRs `0001` a `0003`.

---

[Unreleased]: https://github.com/Arkmedess/eStudy/compare/v0.14.0...HEAD
[0.14.0]: https://github.com/Arkmedess/eStudy/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/Arkmedess/eStudy/compare/v0.12.2...v0.13.0
[0.12.2]: https://github.com/Arkmedess/eStudy/compare/v0.12.1...v0.12.2
[0.12.1]: https://github.com/Arkmedess/eStudy/compare/v0.12.0...v0.12.1
[0.12.0]: https://github.com/Arkmedess/eStudy/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/Arkmedess/eStudy/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/Arkmedess/eStudy/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/Arkmedess/eStudy/compare/v0.8.3...v0.9.0
[0.8.3]: https://github.com/Arkmedess/eStudy/compare/v0.8.2...v0.8.3
[0.8.2]: https://github.com/Arkmedess/eStudy/compare/v0.8.1...v0.8.2
[0.8.1]: https://github.com/Arkmedess/eStudy/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/Arkmedess/eStudy/compare/v0.7.1...v0.8.0
[0.7.1]: https://github.com/Arkmedess/eStudy/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/Arkmedess/eStudy/compare/v0.6.4...v0.7.0
[0.6.4]: https://github.com/Arkmedess/eStudy/compare/v0.6.3...v0.6.4
[0.6.3]: https://github.com/Arkmedess/eStudy/compare/v0.6.2...v0.6.3
[0.6.2]: https://github.com/Arkmedess/eStudy/compare/v0.6.1...v0.6.2
[0.6.1]: https://github.com/Arkmedess/eStudy/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/Arkmedess/eStudy/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/Arkmedess/eStudy/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/Arkmedess/eStudy/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/Arkmedess/eStudy/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Arkmedess/eStudy/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Arkmedess/eStudy/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/Arkmedess/eStudy/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/Arkmedess/eStudy/compare/v0.0.1...v0.1.0
[0.0.1]: https://github.com/Arkmedess/eStudy/releases/tag/v0.0.1
