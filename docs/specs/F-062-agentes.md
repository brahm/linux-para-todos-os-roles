# F-062: a conferência com os agentes de verdade

Documento de paridade da [F-060](F-060-mcp-e-agentes.md). Diz com que
versão de cada agente o `bora` foi conferido, e o que ficou sem conferir.

## Como foi

Em 2026-12-30, num Ubuntu 24.04 em contêiner, com uma conta comum, o
bubblewrap 0.9.0 e cada programa instalado pelo npm ou pelo PyPI. Nenhum
deles tinha login. No lugar do modelo ficou um servidor local de mentira,
que fala as três formas de API e devolve sempre a mesma resposta: o rolê
com um passo a mais. Ele também anotou as ferramentas que cada agente
ofereceu ao modelo.

| Agente | Versão | O comando do `--configurar` | O agente viu as 4 ferramentas | `--agente` até gravar o rolê | Ferramentas oferecidas ao modelo no `--agente` |
| --- | --- | --- | --- | --- | --- |
| `claude-code` | 2.1.358 | Funcionou | Conectou | Sim | Nenhuma |
| `chatgpt` (Codex) | 0.180.0 | Funcionou | Ligou o servidor ao rodar | Sim | As que o Codex não deixa desligar: recado, imagem, metas e subagentes. Sem terminal, MCP nem busca |
| `opencode` | 1.19.6 | Funcionou | Conectou | Sim | Nenhuma |
| `pi` | 1.12.0 | Funcionou | Sim | Sim | Nenhuma |
| `hermes` | PyPI de 2026-12-30 | Funcionou | Sim | Sim | Nenhuma |
| `claude-desktop` | - | Não conferido | Não conferido | Não se aplica | Não se aplica |

O protocolo também foi conferido com a biblioteca oficial de MCP em
Python, a 2.4.1, que escolheu a versão 2025-11-25. As respostas das duas
eras passaram pelo esquema oficial das versões 2026-07-28 e 2025-11-25.

O OpenCode foi conferido também com uma configuração que libera todas as
ferramentas do agente padrão dele: no `--agente`, nenhuma chegou ao modelo.

## O que ficou sem conferir

- Um modelo de verdade, com o login da pessoa, em qualquer dos agentes. É a
  B-028.
- O Claude Desktop e o aplicativo do ChatGPT. O caminho do arquivo do
  primeiro vem da página
  [Connect to local MCP servers](https://modelcontextprotocol.io/docs/develop/connect-local-servers),
  e a configuração dividida do segundo, da página de
  [MCP da OpenAI](https://learn.chatgpt.com/docs/extend/mcp).
- A renovação do login por um agente de verdade. Um agente de mentira
  confere a volta do arquivo.

## Quando refazer

Quando um agente mudar as opções da linha de comando. O sinal é o
`bora ajustar --agente` falhar com um erro de opção desconhecida, ou o
agente voltar a oferecer ferramentas.
