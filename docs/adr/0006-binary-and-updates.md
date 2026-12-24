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
* As notas vêm da seção da versão no `CHANGELOG.md`. Sem a seção, ou com a tag diferente da versão do projeto, nada é publicado.
* O app pergunta ao GitHub pela última versão ao abrir. O pedido não leva dados da pessoa e pode ser desligado em Ajustes › Seus dados.
* `Atualizar` baixa o pacote, confere o `SHA256SUMS`, roda os programas novos com `--version` e só então troca os arquivos. Qualquer falha mantém a versão atual.
* Quem compila o projeto, ou instalou em pasta sem permissão de escrita, recebe o aviso e o endereço da página.

## Consequências

* O `SHA256SUMS` detecta download estragado, não uma conta do GitHub invadida. Para isso há o registro de origem do pacote, conferido com `gh attestation verify`.
* Só há pacote para Linux de 64 bits (x86_64). Nos outros sistemas é preciso compilar.
