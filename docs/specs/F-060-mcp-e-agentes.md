# F-060 a F-063: o MCP e os agentes locais

## Objetivo

Quem tem um agente de IA no computador ajusta ou cria um rolê sem copiar e
colar o prompt e a resposta (D-006). A conversa pode começar no agente,
que usa o servidor MCP do `bora`, ou no `bora`, que chama o agente numa
caixa de areia (D-066, D-010). A resposta continua sendo dado não
confiável, e só a pessoa confirma (D-025).

## Os comandos

| Comando | O que faz |
| --- | --- |
| `bora mcp` | O servidor MCP, pela entrada e pela saída. Quem o abre é o agente |
| `bora mcp --configurar NOME` | Mostra como ligar o servidor a um agente |
| `bora ajustar ROLÊ --agente NOME` | Manda o prompt ao agente, lê a resposta, mostra a diferença, pede a confirmação e grava |
| `bora criar PEDIDO --agente NOME` | O mesmo para um rolê novo |

Os nomes são `claude-code`, `claude-desktop`, `chatgpt`, `opencode`, `pi`
e `hermes`. O `chatgpt` é o Codex, que divide a configuração com o
aplicativo do ChatGPT. O `claude-desktop` só vale no `--configurar`
(D-069).

As ferramentas do servidor:

| Ferramenta | O que recebe | O que devolve |
| --- | --- | --- |
| `pedir_ajuste` | `role`: o id do catálogo ou a pasta | O prompt do ajuste |
| `entregar_ajuste` | `role` e `resposta` | O comando que a pessoa roda, ou o motivo da recusa |
| `pedir_criacao` | `pedido` | O prompt da criação |
| `entregar_criacao` | `resposta` | O comando que a pessoa roda, ou o motivo da recusa |

## Critérios de aceitação

O servidor (F-060):

- AC-1. Fala a versão 2026-07-28 do MCP, sem sessão, e as versões com
  `initialize` de 2024-11-05 a 2025-11-25. Uma versão desconhecida recebe
  o erro -32022 com a lista das que ele fala.
- AC-2. A saída só tem mensagens do protocolo, uma por linha. Os avisos
  vão para a saída de erro. O servidor termina quando a entrada fecha.
- AC-3. Uma linha que não é JSON, um método desconhecido e um argumento
  errado recebem um erro, e o servidor continua. Uma notificação não
  recebe resposta. Uma linha com mais de 16 MiB encerra o servidor.
- AC-4. Nenhuma ferramenta aplica, desfaz, promove nem grava um rolê na
  pasta da pessoa. A resposta aceita fica em
  `~/.local/state/bora/respostas`, só para a conta da pessoa.
- AC-5. Um rolê do disco é uma pasta com o caminho inteiro, e o servidor só
  abre o `role.toml` dela, se não for um link. Assim um agente não lê outro
  arquivo da pessoa pela mensagem de erro.

O caminho sem copiar e colar (F-061):

- AC-6. O prompt do MCP e o do `--agente` são os mesmos do `bora ajustar` e
  do `bora criar`, sem dado sensível (D-059).
- AC-7. A entrega passa pela mesma validação da
  [F-050](F-050-ajuste-com-ia.md). A recusa volta ao agente com o motivo,
  e nada é guardado.
- AC-8. A entrega aceita diz o comando inteiro, que mostra a mudança e pede
  a confirmação no terminal.
- AC-9. Com `--agente`, a resposta segue o caminho do `--resposta`: valida,
  mostra, pergunta e grava. Uma falha do agente mostra o que ele disse, e
  nada é gravado.

A configuração (F-062):

- AC-10. `bora mcp --configurar NOME` mostra o comando do próprio agente,
  ou o trecho do arquivo, com o caminho deste `bora`. Não muda arquivo
  nenhum.
- AC-11. Um nome desconhecido lista os que existem. O `claude-desktop` com
  `--agente` explica que ele só funciona pelo MCP.

A caixa de areia (F-063):

- AC-12. O agente não vê os arquivos da pasta pessoal, fora o login e a
  configuração dele e as pastas de programas, que são só para leitura. O
  que ele escreve some no fim.
- AC-13. O agente recebe um ambiente limpo, só com o caminho dos
  programas, o idioma, o proxy e as chaves do próprio agente. O nome da
  máquina e os processos de fora não aparecem.
- AC-14. As ferramentas do agente ficam desligadas pelas opções dele, seja
  qual for a configuração da pessoa.
- AC-15. Um login que o agente renovou volta para o arquivo dele, se for um
  JSON e o original não tiver mudado enquanto isso.
- AC-16. Sem o bubblewrap, ou quando o sistema não deixa criar a caixa, o
  comando falha e diz o que fazer. O agente nunca roda solto.
- AC-17. Como root, `bora mcp` e `--agente` recusam.

## Fora deste item

- Isolar o agente que a pessoa abriu. Quem o isola é ela ou ele mesmo, e o
  servidor MCP não dá a ele nada que rode comandos.
- Filtrar a rede da caixa. O agente precisa dela para falar com o modelo, e
  então enxerga também os serviços da própria máquina e da rede local.
- Um agente instalado por Snap ou numa pasta que a caixa não conhece. O
  `bora` recusa e diz onde o achou.
- Tentar de novo sozinho quando a resposta do `--agente` é recusada.

## Como é conferido

Os testes `f060_` a `f063_` de `src/mcp.rs`, `src/agente.rs`, `src/cli.rs`
e `tests/cli.rs`. A lista de conferência com os programas de verdade fica
em [F-062-agentes.md](F-062-agentes.md).

## O que foi assumido

- O que o servidor pode fazer, e onde a resposta espera (D-067).
- O bubblewrap, o que entra na caixa e a recusa sem ele (D-068).
- Que o `bora` só mostra a configuração, e os nomes dos agentes (D-069).

## Perguntas para o Brahm

Nenhuma. A D-066 respondeu a única.
