# eStudy

Aplicativo de computador para organizar os estudos e o dia: tarefas, agenda, caderno de matérias, leitura, hábitos e foco em um só lugar. Feito em Rust, leve e com os dados guardados só no seu computador.

![Tela Início com tarefas, agenda do dia, relógio de foco, leitura e jardim](docs/images/inicio.webp)

> **Versão publicada:** `v0.11.0`. O que mudou em cada versão está no [CHANGELOG.md](CHANGELOG.md).

## O que tem dentro

| | |
| :--- | :--- |
| **Tarefas**: semana, quadro e mês, com a sua rotina e o tempo livre de cada dia. | **Estudos**: um caderno por matéria, com sumário, anotações, cartões, erros e revisões. |
| ![Tela de Tarefas com a semana e a rotina](docs/images/tarefas.webp) | ![Caderno de Estudos aberto em um assunto](docs/images/estudos.webp) |
| **Leitura**: estante, diário, trechos e ritmo de leitura. | **Hábitos**: metas por semana, mês e constância. |
| ![Estante com os livros em leitura e lidos](docs/images/leitura.webp) | ![Hábitos marcados na semana](docs/images/habitos.webp) |
| **Foco**: relógio em tela cheia, com sons gerados pelo próprio app. | **Jardim**: cada bloco de foco vira uma planta. |
| ![Relógio de foco com a planta crescendo e o pet dormindo](docs/images/foco.webp) | ![Jardim com as plantas do dia](docs/images/jardim.webp) |
| **Conquistas**: medalhas, dias seguidos com proteção e itens para o pet e o Jardim. | **Dias**: uma página por dia, com o que você escreveu e o que o app registrou. |
| ![Medalhas ganhas e as que estão perto](docs/images/conquistas.webp) | ![Página do dia com calendário e registros](docs/images/dias.webp) |
| **Pet**: um gato que acompanha o seu dia, com nome, pelagem e acessórios. | **Temas**: cinco, cada um com claro, escuro e enfeites próprios. |
| ![Ajustes do pet](docs/images/ajustes-pet.webp) | ![Tela Início no modo escuro](docs/images/inicio-escuro.webp) |
| **Loja**: moedas ganhas estudando viram temas, tábuas e pets. Sem dinheiro nem sorteio. | **Rotina**: a semana que se repete, em uma grade. |
| ![Vitrine da Loja com a prévia do item](docs/images/loja.webp) | ![Rotina da semana com faculdade, trabalho e estudo](docs/images/rotina.webp) |

As imagens usam dados de exemplo.

Também tem:

- **Busca geral** com `Ctrl+K`, e atalhos para cada tela em Ajustes › Atalhos.
- **Cópias de segurança** automáticas, exportação e restauração em Ajustes › Seus dados.
- **Agentes de IA** pelo servidor `estudy-mcp`: consultam tarefas, estudos, hábitos e agenda. Criar e mudar itens depende de uma chave que vem desligada. Eles nunca apagam nada.
- **Senha** opcional para abrir o app.

## Instalar

No Linux de 64 bits (x86_64), rode no terminal:

```bash
curl -fsSL https://github.com/Arkmedess/eStudy/releases/latest/download/install.sh | sh
```

O app aparece no menu do sistema. O instalador confere o arquivo baixado, usa só a sua pasta (`~/.local`) e não pede senha de administrador. Funciona em distribuições de 2022 em diante e precisa de uma placa de vídeo com Vulkan ou OpenGL.

Quando sai uma versão nova, o app avisa na barra do topo, e o botão `Atualizar` fica em Ajustes › Seus dados. Para tirar o app sem apagar os dados, rode o mesmo comando terminando em `| sh -s -- --remover`.

Os dados ficam na pasta padrão do sistema (no Linux, `~/.local/share/estudy`). Para usar outra, passe `--data-dir PASTA`.

### Compilar do código

Você precisa do [Rust](https://rustup.rs); a versão certa está em [rust-toolchain.toml](rust-toolchain.toml) e é instalada sozinha. No Linux, instale antes as bibliotecas de janela e som listadas em [ci.yml](.github/workflows/ci.yml).

```bash
git clone https://github.com/Arkmedess/eStudy.git
cd eStudy
cargo run -p estudy-desktop --release
```

### Ligar um agente de IA

Abra Ajustes › Agentes e clique em `Conectar`. O eStudy reconhece Antigravity, Claude Code, Claude Desktop, Codex, Copilot, Cursor, Devin e Gemini CLI. Para outro agente, `Copiar configuração` traz o trecho para colar na parte de servidores MCP dele.

Pelo terminal:

```bash
estudy-mcp conectar               # mostra os agentes deste computador
estudy-mcp conectar antigravity   # liga um deles, ou "todos"
estudy-mcp config                 # trecho para qualquer outro agente
```

Conectado, o agente lê os seus dados. Para ele também criar e mudar itens, ligue a chave em Ajustes › Agentes.

### Pôr uma senha

Crie a senha em Ajustes › Seus dados. O app passa a pedi-la ao abrir, e `Ctrl+L` bloqueia na hora. Ela protege a tela de quem usa o mesmo computador, mas os arquivos não são cifrados. Se esquecer, feche o app e rode `estudy-desktop --remover-senha`: os dados ficam.

## Desenvolvimento

```bash
bash scripts/bench_and_validate.sh --quiet --quick   # formato, lint, regras e testes
bash scripts/bench_and_validate.sh --quiet           # completo: release, benchmark e memória
cargo run -p estudy-preview                          # telas e componentes isolados
git config core.hooksPath .githooks                  # validação antes do commit e do push
```

| Pasta | Papel |
| :--- | :--- |
| `crates/estudy-domain` | Regras puras, sem banco nem tela |
| `crates/estudy-storage` | SQLite: repositórios, migrações e cópias |
| `crates/estudy-audio` | Sons de foco gerados na hora |
| `crates/estudy-app` | Um serviço por módulo, usado pelo servidor MCP |
| `crates/estudy-ui-kit` | Temas, fontes, ícones e desenhos |
| `crates/estudy-ui` | Telas |
| `apps/estudy-desktop` | O aplicativo e a captura de telas |
| `apps/estudy-mcp` | Servidor para agentes de IA |
| `apps/estudy-preview` | Vitrine de telas e componentes |

### Consumo medido

Na `v0.11.0`, compilada em modo release, em um notebook com Linux:

| Medida | Valor |
| :--- | :--- |
| Memória própria (`RssAnon`) | 26,07 MiB (teto do projeto: 45 MiB) |
| Memória com o driver de vídeo (`VmRSS`) | 107,46 MiB |
| Abertura | 24 ms |

## Documentação

- [ROADMAP.md](ROADMAP.md): o que vem em cada versão
- [DESIGN.md](DESIGN.md): guia visual
- [Arquitetura](docs/architecture/c4-overview.md) e [decisões](docs/adr/)

## Licença

[MIT](LICENSE). O pacote traz também as licenças das bibliotecas, fontes e ícones que o app usa.
