# ADR-0008: Sincronizar pela pasta do app no Google Drive

* **Status:** aceito em 2026-12-31; falta o teste com uma conta de verdade
* **Data:** 2026-12-31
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
* O conteúdo sobe trancado (XChaCha20-Poly1305). A chave nasce no primeiro aparelho e vai para os outros digitada: 24 letras e números. Sem ela, nem o Google nem o eStudy abrem. Quem perder os aparelhos e a chave perde a cópia.
* No computador, o login é pelo navegador, com resposta em `127.0.0.1` e PKCE. No Android, pela tela de autorização do Google Play Services; o app é reconhecido pelo pacote e pela assinatura, sem chave no código.
* O celular troca ao abrir, 15 segundos depois da última mudança, a cada 5 minutos com o app na tela e ao sair. `Só no Wi-Fi` segura as automáticas, não a que a pessoa pede.
* Sem projeto no Google, o botão não aparece. Exportar e trazer uma cópia pelo seletor de arquivos do Android funciona de qualquer jeito, inclusive para uma pasta do Drive.

## O que ainda falta provar

* **Mesma pasta para os dois programas.** O Google documenta que clientes do mesmo projeto dividem a autorização, mas não diz com todas as letras que o cliente Android e o de computador veem a mesma `appDataFolder`. Os testes usam um Drive de mentira.
* **Relógio errado.** Um aparelho com a data adiantada ganha as disputas até o relógio dos outros chegar lá.

## Consequências

* O projeto no Google Cloud precisa estar "em produção"; em teste, a autorização vence em 7 dias.
* O APK cresce com a biblioteca de autorização do Google, e aparelhos sem Play Services ficam só com a cópia por arquivo.
* Tabela nova que deva sincronizar precisa entrar na lista de `estudy-storage`.
