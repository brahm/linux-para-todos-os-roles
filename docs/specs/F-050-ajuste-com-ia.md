# F-050 a F-054: o ajuste e a criação de rolês com IA

## Objetivo

Quando um rolê não foi validado para a máquina da pessoa, o `bora` monta
um prompt com o contexto, e a resposta de uma IA ajusta o rolê antes da
execução (D-005). A pessoa copia o prompt para um chat e salva a resposta
num arquivo (D-006). O mesmo caminho cria um rolê novo a partir do esquema
(D-031, D-037). A resposta é dado não confiável (D-025).

## Os comandos

| Comando | O que faz |
| --- | --- |
| `bora ajustar ROLÊ` | Mostra o prompt do ajuste |
| `bora ajustar ROLÊ --resposta ARQUIVO` | Valida a resposta, mostra a diferença para o original, pede a confirmação e grava |
| `bora criar PEDIDO` | Mostra o prompt de um rolê novo |
| `bora criar --resposta ARQUIVO` | Valida a resposta, mostra o rolê inteiro, pede a confirmação e grava |

Nenhum deles precisa de root nem aplica nada. O rolê gravado em
`./<id>/role.toml` é um rolê como outro qualquer: `sudo bora aplicar ./<id>`
mostra o plano, com o aviso de que ninguém o validou, e pede outra
confirmação.

A marca de não validado é o campo `adaptado_para` do manifesto, com as
distros para as quais a IA fez o rolê (D-062, D-063). Quem o escreve é o
`bora`, e não a resposta. O `distros` continua com as do rolê original. A
[F-055](F-055-promover-role.md) diz como a marca sai.

## Critérios de aceitação

- AC-1. O prompt do ajuste traz o que impede o rolê nesta máquina, o resumo
  do inventário (F-046), todos os campos do rolê original (os comentários
  do arquivo ficam de fora), o esquema, as regras que o esquema não diz e a
  forma da resposta.
- AC-2. O prompt não traz nada que o resumo deixa de fora (D-059). O que o
  inventário não conseguiu ler vira aviso para a pessoa, fora do prompt.
- AC-3. O prompt vai sozinho para a saída. As instruções para a pessoa e o
  andamento da instalação do `curl` vão para a saída de erro. Ele diz com que gerenciador o `bora` instala
  pacotes na máquina ou, sem um conhecido, manda usar passos `comando`.
- AC-4. A resposta pode ser só o TOML ou um texto com um bloco de código.
  Com vários blocos, vale o único marcado como `toml`. A quebra de linha do
  Windows e a marca do começo do arquivo são aceitas. O recuo de um bloco
  dentro de uma lista sai, e não entra nos arquivos do rolê.
- AC-5. Uma resposta vazia, cortada, sem rolê ou com mais de um rolê é
  recusada com o motivo, e nada é gravado. A mensagem diz para levar o
  motivo de volta ao chat.
- AC-6. O rolê da resposta passa pela mesma validação de qualquer outro
  (F-011): campo desconhecido e valor fora das regras são recusados. O
  limite é o do manifesto, 2 MiB.
- AC-7. Um ajuste mantém o `id`, precisa servir nesta máquina (F-017) e ter
  ao menos um passo que vale na distro dela. Senão, é recusado com todos
  os motivos de uma vez.
- AC-8. A diferença mostra toda linha que saiu e toda linha que entrou, com
  o conteúdo dos arquivos. Um passo que mudou aparece inteiro. Os
  caracteres que a tela esconderia aparecem como código, e o conteúdo de
  um arquivo não consegue se passar por outro passo. O texto mostrado,
  lido de volta, dá o mesmo rolê.
- AC-9. Só `s` ou `sim` gravam. Enter e o fim da entrada não gravam. Não
  existe `--sim` nestes comandos.
- AC-10. O rolê gravado é lido pelo `bora`, e o arquivo começa com um
  comentário que diz que veio de uma IA e não foi validado. Com `sudo`, o
  dono é quem chamou o `sudo`.
- AC-11. Uma pasta que já existe com o nome do rolê fica como está, e o
  comando falha antes de perguntar. Se ela aparece durante a pergunta,
  gravar falha: a pasta do rolê é sempre criada pelo `bora`.
- AC-12. Uma resposta igual a um original que já serve aqui diz que nada
  muda e não grava.
- AC-13. O prompt da criação traz o pedido da pessoa, o resumo da máquina,
  o esquema, as regras e a forma da resposta.
- AC-14. A criação mostra o rolê novo inteiro antes de perguntar. Se ele
  não serve nesta máquina, avisa e deixa gravar: ele pode ser para outra.
- AC-15. Numa distro não validada, `aplicar` recusa o rolê, a não ser que
  a marca cite a distro. Um rolê marcado só roda nas distros da marca.
- AC-16. O ajuste grava a marca com a distro da máquina e mantém o
  `distros` e o `responsavel` do original, diga a resposta o que disser.
  Quando o original não serve só por causa da distro, uma resposta igual
  a ele ainda é gravada, com a marca.
- AC-17. O rolê criado sai sem distro validada, com a marca nas distros
  que a resposta citou.
- AC-18. `aplicar` e `menu` dizem que o rolê marcado não foi validado. O catálogo não tem rolê marcado.

## Fora deste item

- Levar o prompt e a resposta sozinho até um agente: é o MCP, na P6.
- Impedir que alguém escreva a marca, ou uma distro, à mão. O arquivo é da
  pessoa, e o `bora` não assina rolês.
- Conferir se os pacotes que a IA citou existem. Quem descobre é o
  gerenciador, ao aplicar.
- O ajuste pelo `bora menu`.

## Como é conferido

Os testes `f050_` a `f054_` de `src/ajuste.rs`, `src/role.rs` e
`tests/cli.rs`, que citam cada critério.

## O que foi assumido

- Os dois comandos, a resposta com o rolê inteiro e a falta do `--sim`
  (D-060).
- Onde o rolê é gravado, e que gravar e aplicar são passos separados
  (D-061).
- Como a marca funciona, e que ela vale para o rolê criado (D-063).

## Perguntas para o Brahm

Nenhuma.
