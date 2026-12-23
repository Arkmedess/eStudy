# ADR-0005: Agentes gravam pelo MCP com permissão no app

* **Status:** aceito
* **Data:** 2026-12-23
* **Estende:** [ADR-0002](./0002-sqlite-wal-single-writer.md)
* **Módulos afetados:** `estudy-storage`, `estudy-app`, `estudy-mcp`, `estudy-desktop`, `estudy-ui`

## Contexto

O `estudy-mcp` só consultava o banco. Para um agente cadastrar tarefas, cartões ou compromissos, ele precisa gravar sem que a pessoa perca o controle dos próprios dados e sem que o app aberto mostre uma lista velha ou grave por cima.

## Opções

1. **Opção `--admin` na linha de comando.** Simples, mas a permissão mora na configuração do agente: revogar exige registrar o servidor de novo, e quem registra é o próprio agente.
2. **Chave em Ajustes, gravada no banco (escolhida).** A pessoa liga e desliga no app, e a mudança vale no pedido seguinte.
3. **Agente fala com o app, que grava.** Um escritor só, mas exige o app aberto e uma porta local.

## Decisão

* A preferência `agent.writes` nasce desligada e é conferida a cada pedido de gravação. As ferramentas aparecem sempre na lista; a recusa explica onde liberar.
* As gravações passam pelos serviços de `estudy-app`, com limites de tamanho. Repetir um pedido de criação devolve o item existente, porque agentes tentam de novo quando não recebem resposta.
* Não há ferramenta para apagar, nem para mexer em blocos de foco ou moedas.
* Todo pedido de gravação, atendido ou não, entra em `mcp_audit_log`, com textos cortados em 120 caracteres e no máximo 500 registros.
* O servidor nunca cria nem migra o banco. Se ele for mais antigo que o programa, pede para abrir o app uma vez.
* O app confere `PRAGMA data_version` a cada segundo em uma linha de execução própria. Havendo gravação de fora, grava o que está pendente e troca só as listas.

## Consequências

* Funciona com o app aberto ou fechado.
* Se a pessoa e o agente mudarem **o mesmo item** no mesmo segundo, vale a última gravação.
* A permissão protege contra um agente que usa o MCP. Um programa com acesso aos arquivos da pessoa ainda pode abrir o banco direto.
