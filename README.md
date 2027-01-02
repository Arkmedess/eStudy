# eStudy

Aplicativo de computador para organizar os estudos e o dia: tarefas, agenda, caderno de matérias, leitura, hábitos, finanças e foco em um só lugar. Feito em Rust, leve e com os dados guardados no seu computador.

![Tela Início com tarefas, agenda do dia, relógio de foco, leitura, finanças e jardim](docs/images/inicio.webp)

> **Versão publicada:** `v0.14.0`. O que mudou em cada versão está no [CHANGELOG.md](CHANGELOG.md).

## O que tem dentro

| | |
| :--- | :--- |
| **Tarefas**: semana, quadro e mês, com a sua rotina e o tempo livre de cada dia. | **Estudos**: um caderno por matéria, com sumário, anotações, cartões, erros e revisões. |
| ![Tela de Tarefas com a semana e a rotina](docs/images/tarefas.webp) | ![Caderno de Estudos aberto em um assunto](docs/images/estudos.webp) |
| **Leitura**: estante, diário, trechos e ritmo de leitura. | **Hábitos**: metas por semana, mês e constância. |
| ![Estante com os livros em leitura e lidos](docs/images/leitura.webp) | ![Hábitos marcados na semana](docs/images/habitos.webp) |
| **Foco**: relógio em tela cheia, com sons gerados pelo próprio app. | **Jardim**: cada bloco de foco vira uma planta. |
| ![Relógio de foco com a planta crescendo e o pet dormindo](docs/images/foco.webp) | ![Jardim com as plantas do dia](docs/images/jardim.webp) |
| **Perfil**: seus números, medalhas, dias seguidos com proteção e itens para o pet e o Jardim. | **Diário**: uma página por dia, com o que você escreveu e o que o app registrou. |
| ![Medalhas ganhas e as que estão perto](docs/images/conquistas.webp) | ![Página do dia com calendário e registros](docs/images/dias.webp) |
| **Pet**: um gato que acompanha o seu dia, com nome, pelagem e acessórios. | **Temas**: sete, cada um com claro, escuro e enfeites próprios. |
| ![Ajustes do pet](docs/images/ajustes-pet.webp) | ![Tela Início no modo escuro](docs/images/inicio-escuro.webp) |
| **Loja**: moedas ganhas estudando viram temas, tábuas e pets. Sem dinheiro nem sorteio. | **Rotina**: a semana que se repete, em uma grade. |
| ![Vitrine da Loja com a prévia do item](docs/images/loja.webp) | ![Rotina da semana com faculdade, trabalho e estudo](docs/images/rotina.webp) |
| **Finanças**: quanto dá para gastar até o fim do mês, contas a pagar, parcelas e metas. | **Planejar**: um limite por assunto e o que sobra se você seguir o plano. |
| ![Mês em Finanças com o valor livre, limites e contas](docs/images/financas.webp) | ![Planejamento com limites, contas que se repetem e metas](docs/images/financas-plano.webp) |

As imagens usam dados de exemplo.

Também tem:

- **Busca geral** com `Ctrl+K`, e atalhos para cada tela em Ajustes › Atalhos.
- **Sincronização** opcional entre computador e celular pelo Google Drive: basta entrar na mesma conta nos dois. Continua funcionando sem internet.
- **Cópias de segurança** automáticas e restauração em Ajustes › Seus dados. Dá para exportar tudo em planilhas (CSV) e notas (Markdown).
- **Agentes de IA** pelo servidor `estudy-mcp`: consultam tarefas, estudos, hábitos, agenda e o mês em Finanças. Criar e mudar itens depende de uma chave que vem desligada. Eles nunca apagam nada.
- **Senha** opcional para abrir o app e para mostrar os valores de Finanças.
- **Aviso de versão nova**, com atualização em um clique.

## Instalar

No Linux, rode no terminal:

```bash
curl -fsSL https://github.com/Arkmedess/eStudy/releases/latest/download/install.sh | sh
```

O app aparece no menu do sistema. O instalador escolhe o pacote do seu computador (64 ou 32 bits), confere o arquivo baixado, usa só a sua pasta (`~/.local`) e não pede senha de administrador.

| O que precisa | |
| :--- | :--- |
| Sistema | Linux de 2022 em diante (Ubuntu 22.04, Linux Mint 21, Debian 12, Fedora 36, Arch) |
| Processador | x86 de 64 bits (`x86_64`) ou de 32 bits (`i686`, com SSE2) |
| Vídeo | Vulkan ou OpenGL ES 3. Sem placa de vídeo, o processador desenha: funciona, com animações mais lentas |
| Para instalar | `curl`, `tar` e `sha256sum`, que a maioria dos sistemas já traz |

Prefere ler antes de rodar? Baixe o instalador, abra e só então execute:

```bash
curl -fsSLO https://github.com/Arkmedess/eStudy/releases/latest/download/install.sh
less install.sh
sh install.sh
```

Sem o instalador, baixe o pacote na [página de versões](https://github.com/Arkmedess/eStudy/releases/latest), descompacte e rode o `install.sh` que vem dentro.

### No celular (Android)

Início, tarefas, foco, estudos, jardim, agenda, leitura, finanças, anotações e hábitos, com o mesmo pet do computador. Baixe o arquivo no próprio celular e abra; o Android pede para permitir a instalação por esse navegador.

- [Para a maioria dos aparelhos (64 bits)](https://github.com/Arkmedess/eStudy/releases/latest/download/estudy-android-arm64-v8a.apk)
- [Para aparelhos antigos (32 bits)](https://github.com/Arkmedess/eStudy/releases/latest/download/estudy-android-armeabi-v7a.apk)

Funciona do Android 7.0 em diante e sem internet. O app guarda uma cópia por dia no aparelho; em Mais › Nuvem e cópias você leva uma para o Drive ou para o computador. Desinstalar apaga o que está no celular, então guarde uma cópia fora antes.

### Atualizar

Quando sai uma versão nova, o app avisa na barra do topo, e o botão `Atualizar` fica em Ajustes › Seus dados. Rodar o comando de instalação de novo faz o mesmo. Seus dados ficam.

### Remover

```bash
curl -fsSL https://github.com/Arkmedess/eStudy/releases/latest/download/install.sh | sh -s -- --remover
```

O app sai e os seus dados ficam em `~/.local/share/estudy`. Para apagar tudo, remova essa pasta também.

### Onde ficam os dados

Na pasta padrão do sistema (no Linux, `~/.local/share/estudy`). Para usar outra, passe `--data-dir PASTA`. O registro de funcionamento fica em `~/.cache/estudy/logs` e não guarda o que você escreve.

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

Conectado, o agente lê os seus dados, menos os valores de Finanças enquanto estiverem escondidos. Para ele também criar e mudar itens, ligue a chave em Ajustes › Agentes.

### Pôr uma senha

Crie a senha em Ajustes › Seus dados. O app passa a pedi-la ao abrir, e `Ctrl+L` bloqueia na hora. Mostrar os valores de Finanças e liberar gravações de agentes também pedem a senha; esconder e proibir, não. Ela protege a tela de quem usa o mesmo computador, mas os arquivos não são cifrados. Se esquecer, feche o app e rode `estudy-desktop --remover-senha`: os dados ficam.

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
| `crates/estudy-app` | Um serviço por módulo: a porta do servidor MCP e do app de celular |
| `crates/estudy-bridge` | Ponte entre o `estudy-app` e o Flutter |
| `crates/estudy-art` | Pets, plantas, jardim e paisagens em SVG, para o computador e o celular |
| `crates/estudy-ui-kit` | Temas, fontes, ícones e componentes |
| `crates/estudy-ui` | Telas |
| `apps/estudy-desktop` | O aplicativo e a captura de telas |
| `apps/estudy-mcp` | Servidor para agentes de IA |
| `apps/estudy-phone` | App de celular em Flutter ([como compilar](apps/estudy-phone/README.md)) |
| `apps/estudy-preview` | Vitrine de telas e componentes |

### Consumo medido

Na `v0.12.0`, compilada em modo release, em um notebook com Linux:

| Medida | Valor |
| :--- | :--- |
| Memória própria (`RssAnon`) | 26,53 MiB (teto do projeto: 45 MiB) |
| Memória com o driver de vídeo (`VmRSS`) | 108,34 MiB |
| Abertura | 24 ms |
| CPU parado | 0% de um núcleo (teto: 2%) |
| CPU em foco, com som | 1,8% de um núcleo (teto: 6%) |
| CPU com a tela refeita a cada quadro | 9,4% de um núcleo (teto: 25%) |

## Documentação

- [ROADMAP.md](ROADMAP.md): o que vem em cada versão
- [DESIGN.md](DESIGN.md): guia visual
- [Arquitetura](docs/architecture/c4-overview.md) e [decisões](docs/adr/)

## Privacidade

Seus dados ficam nos seus aparelhos. O que o app envia, e para onde, está na [política de privacidade](PRIVACY.md).

## Licença

[MIT](LICENSE). O pacote traz também as licenças das bibliotecas, fontes e ícones que o app usa.
