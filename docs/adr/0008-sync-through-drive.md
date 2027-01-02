# ADR-0008: Sincronizar pela pasta do app no Google Drive

* **Status:** aceito em 2026-12-31; falta o teste com uma conta de verdade
* **Data:** 2026-12-31; chave e ritmo revistos em 2027-01-02
* **Módulos afetados:** `estudy-storage`, `estudy-app`, `estudy-bridge`, `estudy-desktop`, `estudy-phone`

## Contexto

A pessoa usa o eStudy no computador e no celular, sem internet boa parte do tempo, e não quer perder os dados se um dos dois quebrar. Não há servidor do eStudy e não haverá: manter um custaria dinheiro e obrigaria a guardar dados dos outros.

## Opções

1. **Um arquivo por aparelho na pasta escondida do Drive da pessoa (escolhida).** Usa o espaço dela, não custa nada e a permissão `drive.appdata` só enxerga o que o próprio app criou. Exige um projeto no Google Cloud.
2. **Um banco único no Drive.** Mais simples, mas quem gravasse por último apagaria o que o outro fez sem internet.
3. **Rede local.** Sem nuvem, mas os dois precisam estar ligados ao mesmo tempo, e não serve de cópia de segurança.
4. **Servidor próprio.** Descartado pelo custo e pela proposta de guardar tudo com a pessoa.

## Decisão

* Cada aparelho tem o banco completo e funciona sozinho. A nuvem é só o ponto de encontro.
* Cada aparelho escreve um arquivo só dele, `estudy-<aparelho>.bin`, e lê os dos outros. Ninguém grava no arquivo de ninguém, então não há disputa.
* Ao juntar, vale a mudança mais nova de cada linha, pela hora em UTC. O que foi apagado deixa um aviso, para não voltar. As moedas de cada aparelho são uma corrente própria, e a carteira soma as correntes.
* O conteúdo sobe trancado (XChaCha20-Poly1305). A chave fica na mesma pasta, em `chave-da-conta.json`: entrar na conta basta, sem digitar nada. Ver [A chave na conta](#a-chave-na-conta).
* No computador, o login é pelo navegador, com resposta em `127.0.0.1` e PKCE. No Android, pela tela de autorização do Google Play Services; o app é reconhecido pelo pacote e pela assinatura, sem chave no código.
* Os dois lados seguem o mesmo ritmo, decidido por `SyncPace` em `estudy-app`: a mudança sai 3 segundos depois da última gravação; com a pessoa usando o app, a pasta é consultada a cada 8 segundos; depois de 3 minutos parado ou fora de foco, a cada 30; depois de meia hora, a cada 2 minutos. Com erro, a espera dobra de 16 segundos até 5 minutos.
* A consulta é uma listagem de nomes e versões; só baixa o que mudou. O acesso do Google é reaproveitado enquanto vale, e a tela não muda numa consulta sem novidade. No celular em segundo plano não há consulta: ele manda o que falta ao sair e confere ao voltar.
* `Só no Wi-Fi` segura as trocas automáticas, não a que a pessoa pede.
* Sem projeto no Google, o botão não aparece. Exportar e trazer uma cópia pelo seletor de arquivos do Android funciona de qualquer jeito, inclusive para uma pasta do Drive.

## A chave na conta

Na primeira versão a chave era digitada: 24 letras e números copiados de um aparelho para o outro. Dava mais proteção, porque nem o Google abriria a cópia, mas quase ninguém guarda uma chave dessas, e quem a perdesse com os aparelhos perdia tudo. A pessoa pediu para ser reconhecida pela conta.

* **Descartado:** tirar a chave do e-mail. Exigiria pedir mais uma permissão ao Google, e o e-mail não é segredo: a cifra seria enfeite.
* **Escolhido:** um arquivo de chave na pasta do app. Não pede permissão nova.

As regras estão em `SyncService::key_step`, usada pelo computador e pelo celular:

1. Com arquivo de chave na conta, o aparelho passa a usar aquela chave.
2. Sem arquivo, quem já está vinculado publica a dele. É assim que as contas antigas passam para o jeito novo.
3. Sem arquivo e com a pasta vazia, o aparelho cria e publica uma chave.
4. Sem arquivo e com dados de outro aparelho, ele espera: basta abrir o eStudy atualizado no outro. Digitar a chave continua como segunda saída.

Dois aparelhos podem criar a chave ao mesmo tempo. Por isso quem cria lista a pasta de novo e lê; havendo mais de um arquivo, vale o mais antigo pela data do Drive e, no empate, o de menor identificador. Quem perdeu a corrida troca de chave e envia o arquivo dele outra vez.

O custo é dito na tela e na [política de privacidade](../../PRIVACY.md): quem entra na conta abre a cópia, e o Google, em tese, também.

## O que ainda falta provar

* **Mesma pasta para os dois programas.** O Google documenta que clientes do mesmo projeto dividem a autorização, mas não diz com todas as letras que o cliente Android e o de computador veem a mesma `appDataFolder`. Os testes usam um Drive de mentira.
* **Relógio errado.** Um aparelho com a data adiantada ganha as disputas até o relógio dos outros chegar lá.

## Consequências

* O projeto no Google Cloud precisa estar "em produção"; em teste, a autorização vence em 7 dias.
* O APK cresce com a biblioteca de autorização do Google, e aparelhos sem Play Services ficam só com a cópia por arquivo.
* A cifra deixou de proteger contra quem tem acesso à conta. Ela ainda evita que um arquivo da pasta, copiado sozinho, seja lido.
* Um aparelho com o eStudy antigo tenta ler o arquivo da chave, não o entende, anota isso no registro e segue trocando com a chave dele. Enquanto não for atualizado, os novos esperam ou pedem a chave digitada.
* Tabela nova que deva sincronizar precisa entrar na lista de `estudy-storage`.
