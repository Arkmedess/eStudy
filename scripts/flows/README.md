# Roteiros de uso

Cada arquivo `.json` é um uso real do app: o robô clica, digita, fecha, abre de novo e confere. Ele usa as telas, o banco e o registro de verdade, sem abrir janela e com um banco temporário.

```bash
python3 scripts/run_flows.py                              # todos
python3 scripts/run_flows.py scripts/flows/02-foco.json   # um só
python3 scripts/app_logs.py                               # registro do app instalado
```

Agentes usam as mesmas funções pelo MCP `estudy-ui`: `run_ui_flow` e `read_app_logs`. A validação completa roda todos os roteiros; o GitHub não, porque o desenho precisa de placa de vídeo.

## Quando um roteiro falha

- o texto esperado não está na tela, ou o que não devia estar está;
- um clique não faz nada;
- o app registra aviso ou erro que não está em `allowed_logs`;
- o app para;
- o banco termina com defeito ou com registro apontando para algo que não existe.

A saída diz o passo, o motivo, o que estava visível e onde estão a captura e o registro completo (`app.log`).

## Formato

```json
{
  "about": "Criar uma tarefa e conferir depois de reabrir.",
  "size": [1366, 728],
  "dark": false,
  "sample": false,
  "allowed_logs": [],
  "steps": [{"go": "tarefas"}, {"texts": true}]
}
```

Só `steps` é obrigatório. `sample` abre com os dados de exemplo, sem banco.

| Passo | O que faz |
| :--- | :--- |
| `{"click": "Salvar", "nth": 2}` | Clica no texto exato; `nth` escolhe entre iguais |
| `{"click_at": [29, 144]}` | Clica em um ponto, para botões só com ícone |
| `{"drag": "Ler", "to": "Concluído"}` | Segura um texto e solta sobre outro |
| `{"hover": "Ler"}` | Pousa o ponteiro |
| `{"type": "40min cálculo"}`, `{"clear": true}` | Escreve ou limpa o campo em que se clicou |
| `{"key": "ctrl+k"}` | Tecla ou atalho |
| `{"scroll": 300, "over": "Hoje"}` | Rola, em pixels |
| `{"go": "financas"}` | Abre uma tela (mesmos nomes de `--route`) |
| `{"advance": 1500}` | Passa o tempo do Foco, em segundos |
| `{"expect": "Hoje"}`, `{"expect_part": "25 min"}`, `{"expect_absent": "Erro"}` | Confere os textos visíveis |
| `{"texts": true}` | Lista tudo o que está visível; bom para começar um roteiro |
| `{"shot": "nome"}` | Dá nome à captura do passo |
| `{"reopen": true}` | Fecha e abre o app com o mesmo banco |

## Limites

- Som, rede e as tarefas em segundo plano não rodam.
- O app não põe o cursor no campo sozinho aqui: clique nele antes de digitar.
- Texto riscado, como o de tarefa concluída, não aparece em `texts`.
- Animações pulam para o fim.
