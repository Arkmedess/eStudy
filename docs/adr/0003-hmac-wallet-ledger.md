# ADR-0003: Razão Contábil Append-Only com Cadeia HMAC-SHA256 na Carteira

* **Status:** aceito
* **Data:** 2026-11-22 (revisto em 2026-12-23)
* **Decisores:** Equipe eStudy
* **Módulos Afetados:** `estudy-domain`, `estudy-storage`

## 1. Contexto e Declaração do Problema
Como o banco SQLite fica no disco do próprio usuário, guardar o saldo de moedas em uma coluna simples tornaria trivial alterar o valor manualmente. Por outro lado, implementar criptografia pesada com infraestrutura externa seria desproporcional para um aplicativo local-first.

## 2. Direcionadores de Decisão (Drivers)
* Impedir adulteração casual direta no arquivo `.db` sem penalizar o desempenho de inicialização (< 1 ms).
* Garantir que **nenhum dado de estudo, projeto ou leitura** seja perdido mesmo se a cadeia da carteira for quebrada.
* Evitar inflação econômica por cliques repetidos usando teto diário e chaves de idempotência.

## 3. Opções Consideradas
* **Opção 1:** Razão append-only (`wallet_ledger`) com cadeia encadeada HMAC-SHA256 (`seq`, `prev_hash`, `hmac_sig`)
* **Opção 2:** Coluna numérica simples `coins` no perfil do usuário
* **Opção 3:** Validação de saldo em servidor remoto

## 4. Decisão Escolhida
Escolhida a **Opção 1 (cadeia HMAC-SHA256 encadeada)**, porque mantém o aplicativo 100% local e gratuito e detecta alteração, inserção ou remoção avulsa de lançamentos no banco. A cadeia sozinha não percebia a retirada dos **últimos** lançamentos (o que sobra continua encadeado); isso passou a ser conferido por um ponto de controle, descrito na seção 7.

## 5. Prós e Contras das Opções

### Cadeia HMAC-SHA256 no `wallet_ledger`
* Boa, porque torna o saldo derivado do histórico auditável, verifica milhares de linhas em menos de 1 ms e aceita lançamentos legítimos via `--admin` (`admin_grant`).
* Ruim, porque a chave derivada fica embarcada no binário local (proteção contra edição direta no SQLite, não contra engenharia reversa avançada).

### Coluna simples `coins`
* Boa, porque exige menos código.
* Ruim, porque perde histórico de transações, idempotência e qualquer resistência contra alteração manual.

### Servidor remoto
* Boa, porque oferece autoridade externa.
* Ruim, porque quebra o princípio local-first e gera custo de infraestrutura.

## 6. Consequências e Trade-offs
* **Impacto Positivo:** Rastreabilidade completa de ganhos/gastos, teto por dia **local** (`150` moedas/dia somando todos os ganhos recorrentes, não só o foco) e proteção contra lançamentos duplicados via `idempotency_key`.
* **Impacto Negativo / Débito Aceito:** Em caso de quebra da cadeia, ganhos e gastos ficam travados e a tela explica o motivo, até o usuário restaurar uma cópia íntegra. Nada é apagado, e o bloco de foco continua sendo registrado, só que sem moedas.
* **Ações Mitigatórias:** Testes automatizados garantem detecção imediata de adulteração de valores e lacunas de sequência.

## 7. Ponto de controle (revisão de 2026-12-23)
* A tabela `wallet_checkpoints` guarda, por perfil, o `seq` e a assinatura do último lançamento, gravados na mesma transação dele. Se a cadeia termina antes desse ponto, ou se o ponto some com lançamentos ainda na tabela, a carteira não confere.
* A migração 3 cria o ponto de controle das carteiras que já existiam, a partir do último lançamento de cada uma. Elas continuam válidas.
* Restaurar uma cópia pelo próprio app é uso legítimo: a cópia leva junto a cadeia e o ponto de controle dela, e os dois conferem.
* O dia de cada lançamento é o dia local, porque o relógio do app grava a hora local.

## 8. Check-in diário
* `+5` por dia local e bônus de 20, 30 e 40 no 5º, 10º e 20º dia **do mês**. Dias, contagem e bônus são lidos dos lançamentos assinados (`checkin:AAAA-MM-DD`, `bonus:AAAA-MM:N`); não há contador à parte.
* O check-in só vale do último lançamento em diante. Voltar o relógio não rende de novo. O preço disso: com o relógio adiantado por engano, novos check-ins esperam até aquela data.
* Conta no teto de 150. As 5 moedas do dia ficam reservadas até o check-in, para um dia de muito foco não o impedir.

## 9. Loja
* Saldo, posse e lançamentos de uma compra são conferidos e gravados na mesma transação. A posse vem só dos lançamentos `shop_purchase` assinados; a tabela `inventory_items`, sem assinatura, não é consultada.
* Cada peça gera um lançamento com a chave `compra:<perfil>:<item>`. Repetir a compra não cobra de novo.
* O catálogo é uma constante do domínio (`cosmetics.rs`). Item fora de venda vira `Retired` e continua com quem comprou.

## 10. O que esta decisão não impede

**Limite honesto.** Isto dificulta a burla casual, não a impede. A chave está no binário e o banco é do usuário: quem apaga lançamentos e ajusta o ponto de controle junto, troca o arquivo por uma cópia antiga ou recalcula a cadeia com a chave consegue enganar a carteira. As moedas não valem dinheiro nem dão acesso a função de estudo, então o custo de proteger mais do que isso não se justifica.
