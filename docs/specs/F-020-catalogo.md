# F-020 a F-023 e R-004: o catálogo de rolês

## Objetivo

O `bora` "baixa a lista de rolês do repositório oficial, lista os rolês
disponíveis, mostra a descrição resumida ou completa de cada um e baixa o
rolê que a pessoa pedir" (D-004). O repositório oficial é este mesmo, na
pasta `roles/` (D-026), e nada do que vem da rede é usado antes de a soma
SHA-256 conferir (fronteira 5 de [architecture.md](../architecture.md)).

## O catálogo

- `roles/<id>/role.toml`: um rolê por pasta, com o nome da pasta igual ao
  `id` do manifesto.
- `roles/lista.toml`: a lista, gerada dos rolês da pasta. Cada rolê tem
  `id`, `nome`, `resumo` e `sha256`, a soma do `role.toml` em hexadecimal
  minúsculo. Um teste a gera de novo e falha quando a cópia está velha
  (`BORA_ATUALIZAR_LISTA=1 cargo test r004` a reescreve).
- O `bora` baixa os dois de
  `https://raw.githubusercontent.com/brahm/linux-para-todos-os-roles/main/roles/`
  (D-046), pelo `curl` do sistema (D-045).

## Critérios de aceitação

- AC-1. `bora lista` baixa a lista e mostra o id, o nome e o resumo de
  cada rolê. Com a lista vazia, diz que o catálogo ainda não tem rolê.
- AC-2. `bora ver ID` baixa o rolê e mostra a descrição completa, onde
  ele foi validado e, pelo inventário, se serve nesta máquina e por que
  não (F-023). Um id fora da regra é recusado antes de ir à rede, com o
  código 2.
- AC-3. `bora aplicar ID` e `bora conferir ID` usam o rolê do catálogo.
  Um argumento com barra (`./meu-role`, `roles/x`, `/tmp/x`) é uma pasta
  ou um manifesto. Quando o id não existe no catálogo e existe uma pasta
  com esse nome, a mensagem diz para escrever `./ID`.
- AC-4. `bora menu`, sem pasta, lista o catálogo e baixa o rolê escolhido;
  com pasta, continua como na F-016.
- AC-5. O rolê baixado só é interpretado depois de a soma conferir com a
  da lista. Com outra soma, ele é recusado e a mensagem traz as duas. Um
  manifesto com outro id que não o da lista também é recusado.
- AC-6. A lista é recusada quando: é de outra versão do formato; tem
  campo desconhecido; um id foge da regra do id do manifesto ou aparece
  duas vezes; o nome ou o resumo não é uma linha curta sem caractere de
  controle; a soma não tem 64 letras hexadecimais minúsculas; passa de
  1 MiB; não está em UTF-8.
- AC-7. O `curl` roda sem shell, só com HTTPS também nos
  redirecionamentos, TLS 1.2 ou mais novo, parando um download que fica
  abaixo de 1 KB/s por 60 segundos (sem tempo total, #17), sem ler
  o `~/.curlrc` (`-q`), e o `bora` para de ler um byte além do limite
  (1 MiB a lista, 2 MiB o rolê) mesmo quando o servidor não diz o
  tamanho.
- AC-8. Sem o `curl` instalado, como root, o `bora` o instala pelo
  gerenciador da distro, com a mesma conferência de nome exato de um
  passo de pacotes, e segue com o comando (D-045). Sem root, diz para
  instalar o `curl` ou rodar com `sudo`.

## Fora destes itens

- O rolê Pronto para estudar, que entra na lista com R-001 a R-006.
- Uma assinatura da lista: a lista e os rolês vêm do mesmo lugar, por
  HTTPS, e só mudam por pull request com o CI (D-018). A soma pega um
  rolê cortado ou trocado no caminho, ou uma lista velha num cache.
- Guardar o catálogo para usar sem rede.
- Escolher outro catálogo, de um fork ou de outra pessoa.

## Como é conferido

- Os testes `f020_`, `f022_` e `r004_` de `src/catalogo.rs`, com uma rede
  falsa, cobrem AC-5 e AC-6 e conferem a pasta `roles/` do repositório.
- Os testes `f021_` e `f022_` de `src/cli.rs` e `tests/cli.rs` cobrem a
  leitura dos comandos e a separação entre id e pasta (AC-2, AC-3, AC-4).
- Os testes `d045_` de `src/catalogo.rs` rodam um `curl` falso e conferem
  a ordem das travas, o corte um byte depois do limite, a falta do `curl`
  e a falha do download (AC-7, AC-8).
- À mão, em 2026-12-10: o `curl` de verdade baixou um arquivo da `main`,
  recusou um arquivo acima do limite, um 404 e um endereço `http://`; num
  contêiner do Ubuntu 26.04 sem `curl`, `bora lista` como `nobody` pediu
  o `sudo`, e como root instalou o `curl` (AC-7, AC-8).

## O que foi assumido

Nada novo. O Brahm confirmou D-045, com o acréscimo da instalação do
`curl`, e D-046 em 2026-12-10.

## Perguntas para o Brahm

Nenhuma.
