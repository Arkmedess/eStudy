# ADR-0007: App de celular em Flutter sobre o núcleo em Rust

* **Status:** aceito em 2026-12-31
* **Data:** 2026-12-28
* **Módulos afetados:** `estudy-app`, `estudy-bridge`, `estudy-phone`, `estudy-storage`, `estudy-mcp`, `estudy-desktop`

## Contexto

O eStudy terá um app de celular, primeiro no Android e rodando também em aparelhos antigos. As regras, o banco e a carteira já existem em Rust, e reescrevê-los criaria duas versões da mesma conta. O `estudy-app` atendia só o MCP: devolvia textos prontos para agentes e não tinha como apagar, avaliar uma revisão nem gravar um bloco de foco.

## Opções

1. **Flutter com o núcleo em Rust, ligados pelo `flutter_rust_bridge` (escolhida).** Uma tela para Android e, se um dia fizer sentido, iOS. O Flutter 3.50 atende do Android 7.0 (API 24) em diante e ainda gera para processadores de 32 bits (`armeabi-v7a`). O custo é aprender Dart e manter a ponte.
2. **Kotlin com Jetpack Compose e UniFFI.** Integra melhor com widgets e notificações do Android, mas o iOS exigiria outro app. É a troca natural se a ponte do Flutter der trabalho demais.
3. **Iced no celular.** Aproveitaria as telas, mas o Iced não tem suporte oficial a Android, e as telas foram desenhadas para mouse.
4. **Página na web.** Alcança qualquer aparelho, mas pede servidor ou nuvem, contra a proposta de guardar tudo com a pessoa.

## Decisão

* O `estudy-app` é a porta única de quem está fora da interface do computador. Ele devolve os tipos do domínio, com datas e centavos, e cada cliente formata os textos.
* Os textos para agentes ficam no `estudy-mcp` (`views.rs`), e o formato que eles recebem não muda.
* Esconder os valores de Finanças vale para os agentes, não para o app de celular da própria pessoa.
* A ligação com agentes fica na feature `agents`, ligada por padrão. O celular compila o crate com `--no-default-features`.
* O celular abre o banco com `AppPaths::from_sandbox_root` e a pasta que o Android dá ao app.
* A ponte é o crate `estudy-bridge`. Só ele pode ter `unsafe`, liberado apenas no arquivo que o `flutter_rust_bridge` gera; `check_project_rules.py` reprova qualquer outro. Ela só converte tipos: regra que falta entra no `estudy-app`, com teste.
* O Dart informa a hora em todo pedido, do jeito que o relógio do aparelho mostra. O núcleo não depende do fuso que o Android entrega ao código nativo.
* O bloco de foco em andamento fica no banco (`FocusTimer`). O Android fecha apps em segundo plano, e uma contagem na memória se perderia.
* A cópia automática do Android fica desligada, porque mandaria o banco aberto para a nuvem do Google. As permissões são só as da lista em `check_project_rules.py`: a nuvem (internet e tipo de rede), o aviso de foco (notificação, alarme exato e voltar a marcá-lo quando o aparelho reinicia) e o som de foco (serviço em primeiro plano de mídia).
* Os desenhos vêm prontos em SVG do `estudy-art`. O Dart os converte com `vector_graphics` (só Dart, sem outra biblioteca nativa) e transforma cenas paradas em imagem uma vez; o pet pede um quadro por vez e diz quando quer o próximo, então não há trabalho entre piscadas.
* Os sons de foco são os do computador. O núcleo grava uma vez um trecho de 12 s sem emenda, e um serviço do Android o repete de um buffer fixo: nem o Rust nem o Dart trabalham enquanto ele toca. O som e o fundo de Hoje são escolhas do aparelho e não sincronizam; tema, relógio, pet e compras, sim.
* Os temas são gerados dos do computador e conferidos por teste. As madeiras da estante só aparecem no computador, e a Loja diz isso nos conjuntos.
* Nada de pacote de estado, ícones ou pastas: `ChangeNotifier`, traços desenhados e um canal de poucas linhas no `MainActivity` bastam.

## Perfil de compilação

A biblioteca usa o perfil `phone`: `lto = "fat"`, uma unidade de código e sem símbolos. Medido em 2026-12-31. O tamanho é o do arquivo em arm64; o tempo é a mediana de 200 leituras da tela Hoje com 500 tarefas e 10 hábitos, no computador (o celular será mais lento, mas a ordem entre as opções deve ser a mesma).

| `opt-level` | Tamanho com `abort` | Leitura de Hoje |
| :--- | ---: | ---: |
| `z` | 2,04 MiB | 2,4 ms |
| `s` | 2,13 MiB | 1,9 ms |
| `3` | 2,80 MiB | 1,5 ms |

* Fica `s`: 0,09 MiB a mais que `z`, 20% mais rápido.
* `panic = "abort"` pouparia 0,17 MiB, cerca de 1% do APK, e faria uma falha interna fechar o app. Com `unwind`, ela chega ao Dart como erro e a tela oferece tentar de novo.

| APK 0.13.0 | Total | Motor do Flutter | Telas em Dart | Núcleo em Rust |
| :--- | ---: | ---: | ---: | ---: |
| `arm64-v8a` | 17,8 MiB | 10,8 | 3,9 | 2,3 |
| `armeabi-v7a` | 14,9 MiB | 8,1 | 4,3 | 1,9 |

As bibliotecas vão sem compressão, o padrão do Android desde a API 23: o arquivo fica maior, mas o sistema as lê direto do APK, sem guardar uma segunda cópia no aparelho.

## O que ainda falta provar

* **Aparelho antigo de verdade.** Os APKs só rodaram em emulador. Falta abrir em um Android 7 ou 8 de 32 bits e medir abertura, memória e fluidez.
  * Em emulador (2026-12-31): o APK de 32 bits abriu no Android 11 e o de 64 bits, no 14. No Android 7.0, uma variante x86_64 abriu em 0,7 s com 38 MB. O tradutor de ARM do Android 11 não entende uma instrução do APK de 64 bits e fecha o app; isso é do emulador e não se repetiu no 14.
* **Sincronizar computador e celular.** Resolvido no [ADR-0008](0008-sync-through-drive.md), ainda sem teste com uma conta Google de verdade.
* **Fuso.** O app grava a hora do relógio da pessoa como se fosse UTC. Em dois aparelhos com fusos diferentes, isso troca a ordem dos registros. Mudar o relógio durante um bloco de foco também muda o tempo contado.
* **Som em aparelho de verdade.** Em emulador (Android 14, 2026-12-31) ele seguiu com a tela apagada e parou no fim do bloco com o app fechado. Alguns fabricantes encerram serviços por conta própria, e isso só aparece em aparelho.

## Consequências

* O computador continua gravando pelos repositórios, com as mesmas regras do domínio.
* Aparelhos com Android 6 ou anterior ficam de fora em qualquer versão atual do Flutter.
* O gerador, o crate e o pacote Dart do `flutter_rust_bridge` sobem de versão juntos.
