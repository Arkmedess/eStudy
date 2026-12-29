# ADR-0007: App de celular em Flutter sobre o núcleo em Rust

* **Status:** proposto
* **Data:** 2026-12-28
* **Módulos afetados:** `estudy-app`, `estudy-storage`, `estudy-mcp`, `estudy-desktop`

## Contexto

O eStudy terá um app de celular, primeiro no Android e rodando também em aparelhos antigos. As regras, o banco e a carteira já existem em Rust, e reescrevê-los criaria duas versões da mesma conta. O `estudy-app` atendia só o MCP: devolvia textos prontos para agentes e não tinha como apagar, avaliar uma revisão nem gravar um bloco de foco.

## Opções

1. **Flutter com o núcleo em Rust, ligados pelo `flutter_rust_bridge` (recomendada).** Uma tela para Android e, se um dia fizer sentido, iOS. O Flutter 3.50 atende do Android 7.0 (API 24) em diante e ainda gera para processadores de 32 bits (`armeabi-v7a`). O custo é aprender Dart e manter a ponte.
2. **Kotlin com Jetpack Compose e UniFFI.** Integra melhor com widgets e notificações do Android, mas o iOS exigiria outro app. É a troca natural se a ponte do Flutter der trabalho demais.
3. **Iced no celular.** Aproveitaria as telas, mas o Iced não tem suporte oficial a Android, e as telas foram desenhadas para mouse.
4. **Página na web.** Alcança qualquer aparelho, mas pede servidor ou nuvem, contra a proposta de guardar tudo com a pessoa.

## Decisão proposta

* O `estudy-app` é a porta única de quem está fora da interface do computador. Ele devolve os tipos do domínio, com datas e centavos, e cada cliente formata os textos.
* Os textos para agentes ficam no `estudy-mcp` (`views.rs`), e o formato que eles recebem não muda.
* Esconder os valores de Finanças vale para os agentes, não para o app de celular da própria pessoa.
* A ligação com agentes fica na feature `agents`, ligada por padrão. O celular compila o crate com `--no-default-features`.
* O celular abre o banco com `AppPaths::from_sandbox_root` e a pasta que o Android dá ao app.
* A ponte será um crate à parte, porque o código gerado usa `unsafe`, proibido no resto do projeto.

## O que ainda falta decidir ou provar

* **Sincronizar computador e celular.** Copiar o banco inteiro perderia mudanças feitas nos dois lados. As moedas são uma corrente assinada em ordem, então dois aparelhos não podem emendar na mesma: cada um precisa da sua.
* **Fuso.** O app grava a hora do relógio da pessoa como se fosse UTC. Em dois aparelhos com fusos diferentes, isso troca a ordem dos registros.
* **Aparelho antigo de verdade.** Antes de aceitar esta decisão, um protótipo com uma tela e o banco precisa rodar em um Android 7 ou 8 de 32 bits.

## Consequências

* O computador continua gravando pelos repositórios, com as mesmas regras do domínio.
* Aparelhos com Android 6 ou anterior ficam de fora em qualquer versão atual do Flutter.
