# F-025 e F-026: o bora verifica e instala a versão nova

## Objetivo

O `bora` diz se existe versão nova e, a pedido, troca o próprio binário
por ela, depois das mesmas conferências do [script de
instalação](F-024-instalacao.md): a soma SHA-256 e a atestação de origem,
com o `cosign` fixado pela soma (D-033, D-036, D-047). A parte nova é a
`atualizacao`, que baixa pela `catalogo` e escreve pela `arquivos` (D-038).

## Critérios de aceitação

- AC-1. `bora atualizar --verificar` diz se a versão mais nova publicada
  é mais nova que esta, e o comando para instalar. Não precisa de root. As
  pré-versões não contam.
- AC-2. `sudo bora atualizar` instala a versão mais nova quando ela é mais
  nova; senão, diz que este `bora` já é o mais novo.
- AC-3. `sudo bora atualizar v0.1.0-teste.1` instala a versão pedida,
  mesmo que não seja mais nova: é como se volta para uma versão anterior
  ou se testa uma pré-versão. Uma versão fora do formato das tags é erro de
  uso, com o código 2.
- AC-4. Sem root, a troca para antes de baixar o binário e pede o `sudo`.
- AC-5. Uma soma do binário ou do `cosign` que não confere, ou uma
  atestação recusada, deixa o binário atual como estava.
- AC-6. O que a atualização baixa fica em `/var/lib/bora/atualizacao`,
  só do root, e é apagado no fim, dê certo ou não. O binário entra no
  lugar de uma vez, com o modo `0755`, a partir dos bytes já conferidos na
  memória.

## Como é conferido

- AC-1 a AC-6, com rede e cosign falsos: os testes `f025_*` e `f026_*` de
  `src/atualizacao.rs` e `src/cli.rs`.
- De ponta a ponta: o job "Instalar pelo script" do `versao.yml` roda
  `sudo bora atualizar TAG` com a versão de teste (D-048).
