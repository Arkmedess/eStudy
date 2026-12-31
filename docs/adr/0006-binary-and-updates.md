# ADR-0006: Binário pronto para Linux e atualização pelo app

* **Status:** aceito
* **Data:** 2026-12-23
* **Módulos afetados:** `estudy-desktop`, `packaging/linux`, `.github/workflows/release.yml`

## Contexto

Até a 0.11 era preciso ter o Rust e compilar o projeto para usar o app. Quem não programa ficava de fora, e quem usava não sabia quando saía uma versão.

## Opções

1. **Pacotes de cada distribuição (`.deb`, `.rpm`, AUR).** Bem integrados, mas são vários formatos para manter e nenhum serve a todos.
2. **AppImage ou Flatpak.** Um arquivo só, mas o `estudy-mcp` fica preso dentro do pacote, e os agentes precisam de um caminho fixo para abri-lo.
3. **Pacote `tar.gz` com instalador na pasta da pessoa (escolhida).** Não pede senha de administrador, deixa os dois programas em `~/.local/bin` e permite ao app se trocar sozinho.

## Decisão

* A tag `vX.Y.Z` dispara a compilação em um contêiner Ubuntu 22.04, para abrir também em sistemas com `glibc` a partir da 2.35. A publicação roda em outra etapa, a única com permissão de escrita.
* Dois pacotes por versão: `estudy-linux-x86_64` e `estudy-linux-i686`. O instalador escolhe pelos programas do sistema, não pelo processador, porque há sistemas de 32 bits em computadores de 64.
* O ícone vai em SVG e em PNG, nos tamanhos do tema `hicolor`, porque alguns menus não leem SVG.
* O pacote é compilado com `--no-default-features`, sem os dados de exemplo das capturas. `package_linux.sh` procura os textos deles nos programas e para se achar algum.
* As notas vêm da seção da versão no `CHANGELOG.md`. Sem a seção, ou com a tag diferente da versão do projeto, nada é publicado. A versão do `pubspec.yaml` do celular também precisa bater.
* A versão sai da tag sem ser marcada como a atual. `scripts/publish_android.sh`, rodado no computador que tem a chave de assinatura, anexa os APKs e só então a marca: assim o link da última versão nunca aponta para uma sem o celular.
* O app pergunta ao GitHub pela última versão ao abrir. O pedido não leva dados da pessoa e pode ser desligado em Ajustes › Seus dados.
* `Atualizar` baixa o pacote, confere o `SHA256SUMS`, roda os programas novos com `--version` e só então troca os arquivos. Qualquer falha mantém a versão atual.
* Quem compila o projeto, ou instalou em pasta sem permissão de escrita, recebe o aviso e o endereço da página.

## Consequências

* O `SHA256SUMS` detecta download estragado, não uma conta do GitHub invadida. Para isso há o registro de origem do pacote, conferido com `gh attestation verify`.
* Há pacotes para Linux x86 de 64 e de 32 bits. O de 32 é compilado no mesmo contêiner, com as bibliotecas `i386`, e exige processador com SSE2. Nos outros sistemas é preciso compilar.
