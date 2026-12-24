# Ajuste com IA

> O `bora ajustar` e o `bora criar` mostram um prompt para a pessoa levar a um chat; com `--resposta`, validam o que a IA escreveu, mostram a mudança e gravam o rolê numa pasta, sem aplicar.

Tags: ajuste, IA, prompt, resposta, criar, diferença
Updated: 2026-12-24

## What we know

- O prompt, a leitura da resposta e a diferença ficam em
  `src/ajuste.rs`. O `cli` pergunta e grava. A especificação é a
  [F-050](../specs/F-050-ajuste-com-ia.md).
- O `em_toml` de `src/role.rs` escreve o rolê do prompt, da diferença e do
  arquivo gravado. Um campo novo no formato precisa passar por ele, e o
  compilador cobra. O teste `f053_o_toml_escrito_volta_igual` confere que
  ler o texto dá o mesmo rolê.
- Uma regra nova do formato que o esquema não diz entra também em
  `REGRAS`, no `src/ajuste.rs`, ou a IA não fica sabendo dela.
- O recuo de um bloco de código dentro de uma lista sai na leitura. Sem
  isso, ele entrava nos arquivos que o rolê escreve.
- A saída do `bora` pode ser o prompt. O que um programa chamado por ele
  escreve vai para a saída de erro (`SistemaReal::mudar`).
- A máquina de 4 GB mostra menos de 4096 MiB, porque o kernel e o vídeo
  reservam uma parte. Um rolê para ela pede 3584.
- Um rolê marcado (`adaptado_para`) só roda nas distros da marca. O
  `distros`, a marca e o `responsavel` saem sempre do `bora`
  (`Role::com_situacao`), e o que a resposta diz neles é jogado fora.
- O `bora promover` compara a `Role::soma` do arquivo com a do registro.
  Mudar o texto que o `em_toml` escreve muda a soma, e um rolê aplicado por
  um `bora` antigo precisa ser aplicado de novo para ser promovido.
- A P6 (o MCP) pode usar as mesmas funções: elas recebem e devolvem dados.

## Why it is so

A resposta é o rolê inteiro, e não um remendo, porque assim passa pela
validação que já existia (D-060). O rolê é gravado, e não aplicado direto,
para a leitura do texto da IA não rodar como root e para o `conferir`
funcionar depois com a mesma pasta (D-061).

## Related

- [Motor de rolês](motor.md)
- [Manual do bora](manual.md)
